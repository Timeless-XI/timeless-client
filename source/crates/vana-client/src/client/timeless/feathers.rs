use super::*;
include!("feather_table.rs");
const DATA: &[u8] = include_bytes!("feather.bin");
// Reserve the final brow coordinates, after the HD mesh remap. The
// projected gradient samples the GPU coverage map after CPU painting.
pub(super) fn isolate(code: u8, size: usize, mask: &mut [[u8; 4]], region: &mut [u8]) {
    let Some(&(_, _, x, y, w, h, start, end)) = CARDS.iter()
        .find(|e| e.0 == code && e.1 == size) else { return };
    if w != 0 {
        for v in y..y + h {
            let at = v * size + x;
            region[at..at + w].fill(1);
        }
    } else {
        // Fur-integrated brows have individual coverage records. Keep
        // the surrounding mane, bangs and whiskers on their own masks.
        for rec in DATA[start..end].chunks_exact(8) {
            let u = u16::from_le_bytes([rec[0],rec[1]]) as usize;
            let v = u16::from_le_bytes([rec[2],rec[3]]) as usize;
            let i = v * size + u;
            // The last two Galka brows share the mane's dye and alpha
            // tags. Limit the override to their mapped strand coverage.
            if rec[6] != 0 && (mask[i][0] <= 20 || (matches!(code, 87 | 88) && rec[6] >= 84)) {
                region[i] = 1;
                mask[i][0] = 0;
            }
        }
    }
}

pub(super) fn paint(p: &Prep, s: &Settings, out: &mut [u8]) {
    let code = p.f.race * 10 + p.f.style;
    let Some(&(_, size, x, y, w, h, start, end)) = CARDS
        .iter()
        .find(|e| e.0 == code && e.1 == p.w as usize && e.1 == p.h as usize)
    else {
        return;
    };
    let data = &DATA[start..end];
    let tint = tone(unit(s.brows.unwrap_or(s.hair)), Tone::Hair);
    if w == 0 {
        // The brow flows into the surrounding fur on these heads.
        for rec in data.chunks_exact(8) {
            let u = u16::from_le_bytes([rec[0], rec[1]]) as usize;
            let v = u16::from_le_bytes([rec[2], rec[3]]) as usize;
            let g = rec[4] as f32 / 255.;
            let density = rec[6] as f32 / 255.;
            let i = v * size + u;
            if p.a[i][0] > 20 {
                continue;
            }
            let px = &mut out[4 * i..][..4];
            let mane = matches!(code, 87 | 88) && rec[6] >= 84;
            if (px[3] < 200 || px[3] == 238) && !mane {
                continue;
            }
            let strand = hair_shade(g, tint);
            for k in 0..3 {
                let old = px[k] as f32;
                let col = strand[k] * 255.;
                let weight = if mane { 0.54 + density * 0.40 } else { density * 0.84 };
                px[k] = (old + (col - old) * weight).round() as u8;
            }
        }
    } else {
        for (i, pair) in data.chunks_exact(2).enumerate() {
            let at = ((y + i / w) * size + x + i % w) * 4;
            let g = pair[0] as f32 / 255.;
            let strand = hair_shade(g, tint);
            for k in 0..3 {
                let detail=match code {
                    15|17|18|22|27|51..=68 => 0.041,
                    11..=48|71..=78 => 0.093,
                    _=>0.145,
                };
                let hair = ((0.59 + 0.21 * g) * strand[k] + detail * g * g + 0.013).min(1.);
                let mut coverage = pair[1] as f32 / 255.;
                if code == 16 {
                    let u = (i%w) as f32 / w as f32;
                    let v = (i/w) as f32 / h as f32;
                    let envelope = smoothstep(0.0,0.16,u.min(1.-u))
                        * smoothstep(0.,0.23,v.min(1.-v));
                    coverage *= 0.42 + 0.58 * envelope;
                }
                let edge = 0.32 * hair + 0.68 * [0.39, 0.27, 0.20][k];
                out[at + k] = (255. * (edge + (hair - edge) * coverage)).round() as u8;
            }
            // Keep the original opaque alpha and the face-wide mip coverage.
        }
    }
}

// Deliberately use opposing dyes so an accidental link is visible in
// both the final texture and the projected gradient's coverage.
#[cfg(test)]
#[test]
fn primary_and_custom_brows_ignore_the_tip() {
    assert_eq!(CARDS.len(), 64);
    for &(code, n, x, y, w, h, start, end) in CARDS {
        assert!(groom::available(code / 10, code % 10).0);
        let mut mask = vec![[255, 255, 0, 0]; n*n];
        let mut region = vec![0; n*n];
        let mut samples = Vec::new();
        if w == 0 {
            for rec in DATA[start..end].chunks_exact(8) {
                let u = u16::from_le_bytes([rec[0],rec[1]]) as usize;
                let v = u16::from_le_bytes([rec[2],rec[3]]) as usize;
                if rec[6] > 0 {
                    let i = v*n + u;
                    mask[i][0] = if matches!(code,87|88) && rec[6]>=84 { 255 } else { 18 };
                    samples.push(i);
                }
            }
        } else {
            for v in y..y+h { samples.extend(v*n+x..v*n+x+w); }
        }
        assert!(!samples.is_empty(), "empty brow on {code}");
        isolate(code, n, &mut mask, &mut region);
        assert!(samples.iter().all(|&i| region[i]==1), "projected brow on {code}");
        assert!(region.iter().any(|&v|v==0));
    }
    // A mesh brow and a brow integrated into the face texture.
    for (race, style) in [(1, 1), (6, 6), (7, 5), (8, 7), (8, 8)] {
        let face = 2 * (style as u16 - 1);
        let f = race_face(race, face).unwrap();
        let rl = race_layers(race, style).unwrap();
        let n = CARDS.iter().find(|v|v.0 == 10*race+style).unwrap().1;
        let p = Prep::new(rl, f, vec![255;n*n*4], n as u32, n as u32);
        let render = |s:&Settings| {
            let mut out = vec![255;n*n*4];
            paint(&p,s,&mut out);
            out
        };
        let mut s = Settings {hair:[197,37,13], tip:[34,235,212], ..Settings::default()};
        let red = render(&s);
        s.two_tone = true;
        assert!(render(&s) == red);
        s.brows = Some([40,232,49]);
        let green = render(&s);
        assert!(red != green);
        s.tip = [100,36,230];
        s.hair = [65,31,56];
        assert!(render(&s) == green);
        s.brows = None;
        assert!(render(&s) != green);
    }
}
