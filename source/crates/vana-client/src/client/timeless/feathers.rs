use super::*;
include!("feather_table.rs");
const DATA: &[u8] = include_bytes!("feather.bin");
pub(super) fn paint(p: &Prep, s: &Settings, out: &mut [u8]) {
    let code = p.f.race * 10 + p.f.style;
    let Some(&(_, size, x, y, w, h, start, end)) = CARDS
        .iter()
        .find(|e| e.0 == code && e.1 == p.w as usize && e.1 == p.h as usize)
    else {
        return;
    };
    let data = &DATA[start..end];
    let mut tint = tone(unit(s.brows.unwrap_or(s.hair)), Tone::Hair);
    if s.brows.is_none() && p.heritage.as_ref().and_then(|g|g.brush(s)).is_some() {
        let amount=match code {
            15 | 17 | 18 => 0.96, 21..=28 => 0.73,
            11..=14 | 16 => 0.61,
            31..=37 | 41..=48 => 0.38,
            51..=68 => 0.76, 71..=78 => 0.54, _=>0.,
        };
        let pigment=if matches!(code,17|52|55|62|64|66|68) {
            [0.051,0.035,0.031]
        } else {[0.118,0.076,0.061]};
        tint=mix(tint,pigment,amount);
    }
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
            if px[3] < 200 || px[3] == 238 {
                continue;
            }
            let strand = hair_shade(g, tint);
            for k in 0..3 {
                let old = px[k] as f32;
                let col = if s.brows.is_some() {
                    strand[k] * 255.
                } else {
                    old * (0.025 + 0.98 * g * g)
                };
                let weight = if s.brows.is_some() {
                    0.84
                } else if code >= 80 {
                    1.0
                } else {
                    0.96
                };
                px[k] = (old + (col - old) * density * weight).round() as u8;
            }
        }
    } else {
        for (i, pair) in data.chunks_exact(2).enumerate() {
            let at = ((y + i / w) * size + x + i % w) * 4;
            let g = pair[0] as f32 / 255.;
            let strand = hair_shade(g, tint);
            for k in 0..3 {
                let detail=if s.brows.is_some(){0.145} else {match code {
                    15|17|18|22|27|51..=68 => 0.041,
                    11..=48|71..=78 => 0.093,
                    _=>0.145,
                }};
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
