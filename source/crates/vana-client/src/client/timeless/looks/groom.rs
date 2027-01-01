use super::RaceFace;
// Atlas islands traced on the creation stage. Only existing hair-mask pixels
// can opt in. Index 0 remains linked to the head hair.
static REGIONS: &[u8] = include_bytes!("regions.bin");
fn table(r: u8, s: u8) -> &'static [u8] {
    if !(1..=8).contains(&r) || !(1..=8).contains(&s) {
        return &[];
    }
    let base = (r as usize * 9 + s as usize) * 65536;
    &REGIONS[base..base + 65536]
}
pub fn available(r: u8, s: u8) -> (bool, bool) {
    let m = table(r, s);
    // All 64 styles now have a brow card or mapped strands. The old
    // region mask alone misses the brows integrated into Galka 8's mane.
    (!m.is_empty(), m.contains(&2) && (r != 8 || s == 6))
}
pub(super) fn prepare(
    f: &RaceFace,
    w: u32,
    h: u32,
    tex: &mut [u8],
    a: &mut [[u8; 4]],
    g: &mut [u8],
) -> Vec<u8> {
    let mut parts = vec![0u8; g.len()];
    let map = table(f.race, f.style);
    if map.is_empty() || w < 8 || h < 8 {
        return parts;
    }
    let (w, h) = (w as usize, h as usize);
    if (f.race, f.style, w, h) == (2, 5, 1024, 1024) {
        // A skin-coloured rectangle in the sideburn card. The ear below
        // already has its own surface and shading.
        for y in 80..90 {
            for x in 225..249 {
                let i = y*w+x;
                if a[i][0] < 210 && a[i][2] == 0 && a[i][3] == 0 {
                    tex[4*i+3] = 0;
                }
            }
        }
    }
    if (f.race, f.style, w, h) == (2, 8, 1024, 1024) {
        // Stranded skin-coloured texels in the cut-out bang card. There
        // is an opaque temple directly below the gap, so stop at its rim.
        for y in 284..305 {
            for x in 399..432 {
                let i = y*w+x;
                if tex[i*4+3] >= 77 && a[i][2] == 0 && a[i][3] == 0 &&
                    (a[i][0]<248 || tex[i*4]>tex[i*4+2].saturating_add(30)) {
                    a[i][0]=255;
                    g[i]=g[(y-14)*w+23+x].clamp(108,143);
                }
            }
        }
    }
    // Restore neutral HD strand pixels at mask boundaries. Never expand
    // from eyebrows, beards, iris, lips or transparent texture padding.
    if matches!(w, 1024 | 2048) && w == h && !(f.race == 1 && f.style == 5) {
        let step = w / 512;
        let mut recovered = Vec::new();
        for i in 0..g.len() {
            let [r, b, c, alpha] = <[u8; 4]>::try_from(&tex[i * 4..i * 4 + 4]).unwrap();
            if alpha < 77 || a[i][0] == 255 || a[i][2] != 0 || a[i][3] != 0 {
                continue;
            }
            let x = i % w;
            let y = i / w;
            let u = x / step;
            let v = y / step;
            if map[(v / 2) * 256 + u / 2] != 0 {
                continue;
            }
            let neutral = r.max(b).max(c) - r.min(b).min(c) <= 15 && b > 55;
            let traced = match (f.race, f.style, w) {
                (1, 6, 1024) => y >= 215 && y < 285 && x < 180 && y < 264 + x / 6,
                (4, 3, 1024) => x >= 509 && x <= 611 && y >= 78 && y <= 104,
                (7, 6, 1024) => y >= 230 && y < 259 && x < 206 && b >= 46 && r.abs_diff(c) < 30,
                _ => false,
            };
            if traced {
                recovered.push((i, 255, 125));
                continue;
            }
            if f.race == 6 && matches!(f.style, 2 | 4 | 6 | 8) {
                continue;
            }
            if !neutral || x < 3 * step || y < 3 * step || x + 3 * step >= w || y + 3 * step >= h {
                continue;
            }
            let mut parent = None;
            for d in 1..=3 * step {
                if a[i][0] == 0 && d > step + 1 {
                    break;
                }
                for j in [i - d, i + d, i - d * w, i + d * w] {
                    if a[j][0] >= 230
                        && tex[j * 4 + 3] >= 77
                        && map[(j / w * 256 / h) * 256 + (j % w) * 256 / w] == 0
                        && tex[j * 4].abs_diff(tex[j * 4 + 2]) < 22
                    {
                        parent = Some(j);
                        break;
                    }
                }
                if parent.is_some() {
                    break;
                }
            }
            if let Some(j) = parent {
                recovered.push((i, 255, g[j]));
            }
        }
        for (i, m, l) in recovered {
            if a[i][0] == 0 {
                g[i] = l;
            }
            a[i][0] = m;
        }
    }
    // The HD skin has a painted brow underneath a separate polygon brow.
    // Restore the socket shading from clean strips on either side of the ink.
    if matches!(
        (f.race, f.style, w, h),
        (1, 6, 1024, 1024) | (4, 6, 1024, 1024) | (2, 6, 2048, 2048)
    ) {
        let (left, right, top, bot, fade) = match f.race {
            1 => (62, 230, 414, 456, 8),
            4 => (91, 319, 379, 424, 8),
            _ => (187, 232, 233, 265, 6),
        };
        for x in left..right {
            let low = if f.race == 1 && x < 147 {
                489 - ((x as i32 - 94).max(0) * 33 / 53) as usize
            } else {
                bot
            };
            for y in top..low {
                let i = y * w + x;
                if a[i][2] > 0 || a[i][3] > 0 {
                    continue;
                }
                let t = (y - top) as f32 / (low - top) as f32;
                let m = ((x - left).min(right - x).min(y - top).min(low - y) as f32 / fade as f32)
                    .min(1.);
                for c in 0..3 {
                    let hi = tex[(top * w + x) * 4 + c] as f32;
                    let lo = tex[(low * w + x) * 4 + c] as f32;
                    let target = hi + (lo - hi) * t;
                    tex[4 * i + c] = (tex[4 * i + c] as f32 * (1. - m) + target * m).round() as u8;
                }
                a[i][0] = 0;
            }
        }
    }
    if (f.race, f.style, w, h) == (3, 4, 2048, 2048) {
        for y in 686..762 {
            for x in 1693..2048 {
                let i = y * w + x;
                if tex[4 * i].abs_diff(tex[4 * i + 2]) < 26 {
                    a[i][0] = 255;
                    g[i] = 128;
                }
            }
        }
    }

    // Reconstruct colour on the last few texels of cut-out locks.
    // A transparent neighbour plus a solid hair sample on the opposite
    // side distinguishes a tip from the hairline over opaque skin. Never
    // walk through the cutout or into the eyes, lips or facial hair.
    if w == h && matches!(w, 1024 | 2048) && (f.race, f.style) != (1,5) {
        repair_tips(w, tex, a, g, map);
        // UV-traced islands which cross painted skin-colour padding. Use
        // an existing strand from that card. Never fill a transparent hole.
        for &(i,j) in super::tip_texels::pairs(f.race, f.style, w) {
            let scalp = |k: usize| map[(k/w*256/w)*256 + (k%w)*256/w] == 0;
            if tex[4*i+3]<77 || tex[4*j+3]<77 || a[i][2]!=0 || a[i][3]!=0 ||
                !scalp(i) || !scalp(j) || a[j][0]<210 || a[i][0]>=248 {continue;}
            a[i][0]=255;
            g[i]=g[j].clamp(89,167);
        }
    }
    if (f.race, f.style, w, h) == (1,6,1024,1024) {
        temple_strap(tex,a,g);
    }
    if (f.race, f.style, w, h) == (5,5,1024,1024) {
        // The seam at the crown uses the same small wedge on both
        // sides. Continue the colour of the adjoining strand across it.
        for y in 216..241 {
            for x in 357..368 {
                let i=y*w+x;
                if a[i][0]<250 && a[i][2]==0 && a[i][3]==0 && tex[4*i+3]>200 {
                    a[i][0]=255;
                    g[i]=g[i+11];
                }
            }
        }
    }
    if (f.race, f.style, w, h) == (7, 5, 1024, 1024) {
        // The centre of the part reaches (8,304) on the crown. The
        // forehead starts at row 304 on another face. Never cross it.
        for y in 293..304 {
            for x in 6..17 {
                let i = y*w+x;
                if a[i][0] == 255 || a[i][2] != 0 || a[i][3] != 0 ||
                    tex[4*i+3] < 77 || x*3 + y*5 > 1549 { continue; }
                let donor = i - 14*w;
                if a[donor][0] < 240 { continue; }
                a[i][0] = 255;
                g[i] = g[donor].clamp(110, 146);
            }
        }
    }
    // A few highlights on fittings and on the rim of an ear are neutral
    // enough to pass the hair classifier. Use the traced face islands.
    // Keep cutout alpha, dye travel and the other customization channels.
    if (w, h) == (1024, 1024) {
        match (f.race, f.style) {
            (1, 6) => {
                // Both silver caps of the earring lie on the same triangle.
                // The nearest hair triangle starts beyond the diagonal.
                for y in 0..206 {
                    for x in 0..(206 - y) {
                        a[y*w+x][0] = 0;
                    }
                }
            }
            (3, 8) => {
                // The dark ponytail wrap shares its left edge with the tie.
                for y in 85..177 {
                    let left = 807 + (y - 85) * 16 / 88;
                    for x in left..921 {
                        let i = y*w+x;
                        if a[i][0] == 0 { continue; }
                        a[i][0] = 0;
                    }
                }
            }
            (1, 4) | (6, 1) => {
                // A small part of a strand is baked into the adjacent ear
                // panel. Continue the existing rim across those texels only.
                let (x0,x1,y0,y1,step) = if f.race == 1 {
                    (432, 470, 498, 544, 18 + 13*w)
                } else { (388, 415, 904, 968, 20) };
                for y in y0..y1 {
                    for x in x0..x1 {
                        if f.race == 1 && (x*7+y*2 > 4255 || x*8 + 785 < y*8) { continue; }
                        if f.race == 6 && (x*12+y > 5830 || x*4+y < 2510) { continue; }
                        let i = y*w+x;
                        if a[i][0] == 0 || a[i][2] != 0 || a[i][3] != 0 { continue; }
                        let j = i-step;
                        if a[j][0] > 32 || tex[4*j+3] < 128 { continue; }
                        tex.copy_within(4*j..4*j+3,4*i);
                        a[i][0] = 0;
                    }
                }
            }
            (6, 6) => {
                for y in 66..198 {
                    for x in 1002..1012 {
                        a[y*w+x][0] = 0;
                    }
                }
            }
            _ => {}
        }
    }
    let mut histogram = [0usize; 256];
    let mut total = 0;
    for (i, m) in a.iter_mut().enumerate() {
        if w == 1024
            && h == 1024
            && map[(i / w / 4) * 256 + (i % w) / 4] == 1
            && matches!(
                (f.race, f.style),
                (1, 2..=4 | 6 | 8) | (2, 3..=5 | 8) | (3, 1..=3 | 5..=8) | (4, 1 | 2 | 4..=8) | (5, 7)
            )
        {
            m[0] = 255;
            g[i] = 128;
        }
        if matches!((f.race,f.style),(1,1)|(2,1|2|6)) && w==2048 && h==2048 && map[(i/w/8)*256+(i%w)/8]==1{
            m[0]=255;
            g[i]=128;
        }
        if m[0] == 0 {
            continue;
        }
        // Do not tint the lip, iris or a low-confidence fringe of the mask.
        if m[2] > 0 || m[3] > 0 || m[0] < 12 {
            m[0] = 0;
            continue;
        }
        let x = i % w;
        let y = i / w;
        let slot = map[(y * 256 / h) * 256 + x * 256 / w];
        // Galka fur shares one tone distribution, including the optional
        // face 6 whiskers. Keep old region data for coverage recovery.
        parts[i] = if f.race == 8 && slot == 2 { 0 } else { slot };
        if slot == 0 && m[0] > 180 && tex[i * 4 + 3] >= 120 {
            histogram[g[i] as usize] += 1;
            total += 1;
        }
    }
    if total < 32 {
        return parts;
    }
    let mut count = 0;
    let mid = histogram
        .iter()
        .position(|n| {
            count += n;
            count * 2 >= total
        })
        .unwrap_or(128) as f32;
    let step = (w / 512).clamp(1, 4);
    // Atlas-space travel from the part or tie, in style order. Sample
    // between texel centres to preserve the gradient on 2K heads.
    static FLOW: &[u8; 64*512*512] = include_bytes!("roots.bin");
    let base = ((f.race as usize - 1)*8 + f.style as usize - 1)*512*512;
    let style=&FLOW[base..base+512*512];
    // Preserve the original lighting field. Front curtains and facial
    // fur need length measured down the lock rather than across the scalp.
    static FIELD: &[u8; 64*512*512] = include_bytes!("style_dye.bin");
    let tips = &FIELD[base..base+512*512];
    let distance = |map:&[u8],x:usize,y:usize| {
        let u = ((x as f32+0.5)*512./w as f32-0.5).clamp(0.,511.);
        let v = ((y as f32+0.5)*512./h as f32-0.5).clamp(0.,511.);
        let line = |row: usize| {
            let at = row*512;
            let a = map[at + u as usize] as f32;
            a + u.fract()*(map[at + (u as usize+1).min(511)] as f32-a)
        };
        let a = line(v as usize);
        (a + v.fract()*(line((v as usize+1).min(511))-a))/255.
    };
    // Hair-only relief. Each style uses its own atlas, baked by following
    // the local doubled-angle field in both directions. Two signed samples
    // per byte. The bald head and the fitted Mithra part use separate art.
    let plate = if f.race <= 7 && w == h && matches!(w, 1024 | 2048)
        && !matches!((f.race, f.style), (1, 5) | (7, 5)) {
        const LEN: usize = 1024 * 512;
        static THREADS: &[u8; 54 * LEN] = include_bytes!("thread.bin");
        let index = (f.race as usize - 1) * 8 + f.style as usize - 1;
        let offset = (index - usize::from(index > 4) - usize::from(index > 52)) * LEN;
        Some(&THREADS[offset..offset + LEN])
    } else {
        None
    };
    let bob=(f.race,f.style,w,h)==(2,8,1024,1024) && crate::render::hf8_study()>=2;
    if (f.race,f.style,w,h)==(1,4,1024,1024) {
        hume_fringe(tex,a,g,&mut parts);
    }
    let original = g.to_vec();
    for i in 0..g.len() {
        if a[i][0] == 0 || parts[i] == 1 {
            continue;
        }
        let x = i % w;
        let y = i / w;
        let v = original[i] as f32;
        // Preserve the painted light direction. Sample the same hair region
        // at two scales so fine strands retain separation inside broad locks.
        // Reject transparent padding, skin, and neighbouring brow/beard tiles.
        let mean = |d: usize| {
            if x < d || x + d >= w || y < d || y + d >= h {
                return v;
            }
            let near = |j: usize| {
                if a[j][0] >= 160 && parts[j] == 0 && tex[j * 4 + 3] >= 128 {
                    original[j] as f32
                } else { v }
            };
            (near(i-d) + near(i+d) + near(i-w*d) + near(i+w*d)) * 0.25
        };
        let fine = mean(step);
        let lock = mean(6 * step);
        let strand = (v - fine).clamp(-10., 10.);
        let separation = (fine - lock).clamp(-12., 12.);
        let travel = distance(style,x,y);
        // M2 has overlapping cards, with mirrored atlas coordinates.
        // Match adjacent layers by height along the fall.
        let travel = if (f.race,f.style)==(5,2) {
            distance(include_bytes!("taru52.bin"),x,y)
        } else {travel};
        // The second colour follows the overlapping fringe, sides and
        // nape together. The separate root map still drives single-tone light.
        let mut dye = distance(tips,x,y);
        let mut travel = travel;
        if (f.race, f.style, w) == (2, 2, 2048) {
            // Meet the crown along the duplicate edge of the temple lock.
            // The upper and lower UV islands have different root distances.
            let u=(x as f32+0.5)*0.25;
            let v=(y as f32+0.5)*0.25;
            let patch = |du:f32,dv:f32| {
                let t=((dv*36.-du*4.)/1312.).clamp(0.,1.);
                let d=(du+4.*t).hypot(dv-36.*t);
                let q=(1.-d/23.).clamp(0.,1.);
                (q*q*(3.-2.*q), t)
            };
            let (k,t) = if u>275. {patch(u-392.,v-38.)} else {patch(u-180.,v-6.)};
            let tie = (103.-11.*t)/255.;
            let down = (392.-u-(v-38.)/9.).max(0.);
            if u>275. {
                dye += k*(tie+0.0043*down-dye);
            }
            travel += k*(0.63-0.19*t-travel);
            // The shorter opposite bang has a separate edge, and a
            // second wrap 256 texels to the right in the same atlas.
            let ds = if u>300. {u-432.} else {u-176.};
            let tv = ((v-30.)/26.).clamp(0.,1.);
            let edge = (ds+2.*tv).hypot(v-(30.+26.*tv));
            let lock = (1.-edge/15.).clamp(0.,1.);
            let weight = lock*lock*(3.-2.*lock);
            if u>300. {
                let tie = (93.+11.*tv+1.17*(-ds-2.*tv).max(0.))/255.;
                dye += weight*(tie-dye);
            }
            travel += weight*(0.44-travel);
        }
        // Vary the edge along the painted fibres. Fade variation near both
        // endpoints, keeping solid roots and the very last tips intact.
        let offset = if f.race==8 {0.} else {
            (strand * 0.002 + separation * 0.003).clamp(-0.038,0.038)
        };

        let fade = ((0.55-travel)/0.46).clamp(0.,1.);
        let root = fade*fade*(3.-2.*fade);
        let shade = if f.race == 8 {
            // Base colour and occlusion only. The physical coat projection
            // supplies the fine strands in the actor shader.
            let contrast = match f.style { 1 => 0.10, 3 => 0.075, 5|6 => 0.14, _ => 0.11 };
            let arch = (1.-((travel-0.54)/0.33).powi(2)).max(0.);
            (0.45*v + 0.55*lock-mid)*contrast + 2.*arch - 2.*root
        } else { (v - mid) * 0.88 + strand * 0.34 + separation * 0.25 };
        a[i][1] = ((dye + offset * 4. * dye * (1.-dye))*255.).round() as u8;
        // Smooth shoulder at the brightest and darkest painted strands.
        let magnitude = shade.abs();
        let knee = if shade < 0. { 34. } else { 37. };
        let soft = if magnitude > knee {
            knee + 9. * (magnitude-knee) / (9. + magnitude-knee)
        } else { magnitude };
        let value = 128.5 + soft.copysign(shade) - root * 8.0 + 1.5 * ((travel-0.66)/0.34).clamp(0.,1.);
        let value = if let Some(sheet) = plate {
            if a[i][0] > 0 && a[i][2] == 0 && a[i][3] == 0 && tex[4*i+3] >= 77
                && (parts[i] == 0 || parts[i] == 2) {
                let at = |j: usize| {
                    let tone = (sheet[j / 2] >> (4 * (j & 1))) & 15;
                    (tone as f32 - 8.) * 2.5
                };
                let fibre = if w == 1024 {
                    at(i)
                } else {
                    // Pixel-centre bilinear sampling for the five 2K heads.
                    let u = (x as f32 * 0.5 - 0.25).clamp(0., 1023.);
                    let v = (y as f32 * 0.5 - 0.25).clamp(0., 1023.);
                    let row = |line: usize| {
                        let lo = at(line * 1024 + u as usize);
                        let hi = at(line * 1024 + (u as usize + 1).min(1023));
                        lo + (hi - lo) * u.fract()
                    };
                    let lo = row(v as usize);
                    lo + (row((v as usize + 1).min(1023)) - lo) * v.fract()
                };
                let cover = a[i][0] as f32 / 255.;
                let beard = parts[i] == 2;
                // The short folded caps pack more strokes into a portrait
                // pixel than the long cuts. Calibrate their fibre contrast
                // independently from the broad painted shading.
                let grain = if beard { 1.03 } else {
                    match 10*f.race+f.style {
                        66 | 67 | 68 => 0.88,
                        62 | 63 | 64 | 54 | 58 | 71 => 1.01,
                        13 | 25 | 36 | 72 => 1.08,
                        14 | 16 | 27 | 31 | 43 | 46 => 1.23,
                        _ => 1.17,
                    }
                };
                let taper = ((travel - 0.75) * 4.).clamp(0., 1.);
                let crest = (1. - ((travel - 0.49) / 0.34).powi(2)).max(0.);
                // Retain the value of the underlying lock. Its outer surface
                // catches a shallower highlight than an inner clump at the tie.
                let base = 126.4 + 0.71 * (value - 128.) + 1.68 * crest
                    - (if beard { 2.5 } else { 7.4 }) * root - 2.6 * taper;
                let detail = fibre * grain * (1. - 0.15 * root + 0.07 * crest - 0.065 * taper);
                value + cover * ((base + detail).clamp(80., 164.) - value)
            } else { value }
        } else { value };
        // Studio 90 relief stays in place. The small extra contrast comes
        // from the HD texture itself, with no painted band of light.
        let value = if bob && parts[i]==0 {
            let body=1.-super::smoothstep(0.80,1.,travel);
            value + 0.23*strand + 0.31*separation - 3.6*root - 1.2*(1.-body)
        } else {value};
        g[i] = value.round() as u8;
    }
    if (f.race, f.style, w, h) == (2, 2, 2048, 2048) {
        join_temple(a,g);
    }
    if bob {
        hf8_hairline(tex, a, g, &parts);
    }
    // Mithra 5 only. The same hair islands serve the three HD palettes.
    // Preserve native alpha, all coverage, the dye map and non-hair regions.
    if (f.race, f.style, w, h) == (7, 5, 1024, 1024) {
        static RELIEF: &[u8; 1024 * 1024] = include_bytes!("m5_relief.bin");
        for (i, level) in g.iter_mut().enumerate() {
            if RELIEF[i] == 0 || parts[i] != 0 || a[i][0] == 0 || a[i][2] > 0 || a[i][3] > 0 || tex[4*i+3] < 77 { continue; }
            let detail=RELIEF[i] as f32-128.;
            let value=129.4+0.49*(*level as f32-128.)+0.94*detail;
            let coverage=a[i][0] as f32/255.;
            *level=(*level as f32+coverage*(value.clamp(87.,162.)-*level as f32)).round() as u8;
        }
    }
    // Galka 6. Store the custom tint weight in the spare region range
    // after the whole mane has passed through the same strand shading.
    if f.race == 8 && f.style == 6 {
        for (i, part) in parts.iter_mut().enumerate() {
            if a[i][0] == 0 { continue; }
            let u = (i % w) as f32 * 256. / w as f32;
            let v = (i / w) as f32 * 256. / h as f32;
            if map[v as usize * 256 + u as usize] != 2 { continue; }
            let t = if u >= 185. && v < 224. { 1. } else {
                ((64. - u) / 37.).clamp(0., 1.)
            };
            if t > 0. {
                *part = 3 + (252. * t * t * (3. - 2. * t)).round() as u8;
            }
        }
    }
    // Face 8 has a single mirrored face atlas. Its beard runs to u=0,
    // where the sides meet. The back hair and ponytail are separate islands.
    if f.race == 3 && f.style == 8 && w == 1024 && h == 1024 {
        for i in 0..g.len() {
            let x = (i % w) as f32 * 0.5;
            let y = (i / w) as f32 * 0.5;
            if parts[i] == 2 {
                parts[i] = 0;
            }
            // A stray opaque hair tag near the collar dyes two white
            // patches even with all jewellery removed. Blend to clean skin
            // above and below this tiny island before applying either dye.
            if (273.0..=281.).contains(&x) && (433.0..=442.).contains(&y) {
                let col=i%w;
                let t=(y-432.)/11.;
                let k=4*i;
                for ch in 0..3 {
                    let top=tex[4*(864*w+col)+ch] as f32;
                    let bottom=tex[4*(886*w+col)+ch] as f32;
                    tex[k+ch]=(top+(bottom-top)*t).round() as u8;
                }
                tex[k+3]=255;
                a[i][0]=0;
                parts[i]=0;
                continue;
            }
            // A narrow strip to the rear of the sideburns is neck, not beard.
            // Trace the jaw past the ear and continue under the chin so there
            // is no horizontal cutoff where the neck wraps to the underside.
            let cut =
                247. - 0.29 * (y - 304.) - 0.50 * (y - 407.).max(0.) - 0.92 * (y - 443.).max(0.);
            if x >= cut - 3. && x < 268. && y >= 304. && a[i][0] != 0 {
                a[i][0] = (a[i][0] as f32 * ((cut - x) / 3.).clamp(0., 1.)) as u8;
                if tex[4 * i].abs_diff(tex[4 * i + 2]) < 26 {
                    let level = (0.81 + 0.19 * ((y - 304.) / 118.)).clamp(0.8, 1.);
                    for k in 0..3 {
                        tex[i * 4 + k] = ([115., 83., 64.][k] * level) as u8;
                    }
                }
            }
            if x < 268. && y >= 304. && a[i][0] > 0 {
                parts[i] = 2;
                let own = tex[4 * i] as f32;
                // The painted beard is darker than the scalp at the
                // top of the sideburn. Carry the same strand field across
                // the join before rolling into the deeper jaw texture.
                let jaw = (125. + (own - 160.) * 0.23).clamp(91., 162.);
                let t = ((y - 304.) / 41.).clamp(0., 1.);
                let root = g[i] as f32;
                g[i] = (root + (jaw - root) * t*t*(3. - 2.*t)).round() as u8;
            }
            if x < 104. && (364.0..409.).contains(&y) {
                let t = (x / 100.).min(1.);
                let line = 380. - 5. * (t * 3.14159).sin() + 21. * t.powi(4);
                let thick = 5.3 + 3.1 * (t * 3.14159).sin() + 0.48 * (x * 0.61).sin();
                let cover = ((thick - (y - line).abs()) * 0.65 + 0.5).clamp(0., 1.)
                    * ((99. - x) / 6.).clamp(0., 1.)
                    * ((x - 3.) / 8.).clamp(0., 1.);
                if a[i][0] > 0
                    || (x >= 23.
                        && y > 367.
                        && y < 391.
                        && tex[4 * i] as i32 - (tex[4 * i + 2] as i32) < 24)
                {
                    let level = 0.84 + 0.14 * (x / 100.);
                    for k in 0..3 {
                        tex[4 * i + k] = ([109., 78., 59.][k] * level) as u8;
                    }
                }
                a[i][0] = (cover * 255.) as u8;
                if cover > 0. {
                    parts[i] = 2;
                    // This replaces the original moustache outline. Newly covered
                    // texels were skin when the gradient ran and still had zero
                    // length. Carry the jaw's dye level across the whole arch.
                    let across = ((y - line) / thick).clamp(-1., 1.);
                    let length = 0.868 + 0.064 * t + 0.024 * across;
                    a[i][1] = (length * 255.).round() as u8;
                    let phase = (y - line) * 4.6 + 0.045 * x;
                    g[i] = (127. + (phase.sin() * 8. + (phase * 1.75).cos() * 2.)
                        - 6. * (y - line).abs() / thick) as u8;
                }
            }
        }
    }
    if (f.race, f.style, w, h) == (1, 7, 1024, 1024) {
        // The painted facial hair on this atlas is silver even under the lip.
        // Its color mask ends a few texels early. Sample only from the same
        // facial-hair island, never from the newly recovered edge.
        let mut edge = Vec::new();
        for y in 675..910usize {
            for x in 0..344usize {
                let i = y*w+x;
                if map[y/4*256+x/4]!=2 || a[i][0]==255 || a[i][2]!=0 || tex[4*i+3]<224 {
                    continue;
                }
                let [r,g0,b]=[tex[i*4],tex[i*4+1],tex[i*4+2]];
                if r.max(g0).max(b)-r.min(g0).min(b)>16 || g0<61 {continue}
                // Cross the texture's symmetry axis by staying at the first column.
                let mut parent=None;
                for d in 1..=12 {
                    let row = y*w;
                    for j in [i-d*w, i+d*w,row+x.saturating_sub(d),i+d] {
                        if parts[j]==2 && a[j][0]>235 && a[j][3]==0 &&
                            tex[j*4].abs_diff(tex[j*4+2])<19 && tex[j*4+3]>=224 {
                            parent=Some(j);
                            break;
                        }
                    }
                    if parent.is_some(){break;}
                }
                if let Some(j)=parent {
                    let detail=(g0 as f32-tex[j*4+1] as f32).clamp(-45.,45.)*0.30;
                    let shade=(g[j] as f32+detail).clamp(78.,163.) as u8;
                    edge.push((i,a[j][1],shade));
                }
            }
        }
        for (i,flow,shade) in edge {
            parts[i]=2;
            a[i]=[255,flow,0,0];
            g[i]=shade;
        }
        // The silver strip includes the neutral upper lip. Follow the actual
        // mouth opening on this half-face, including its upward bow. Leave
        // a narrow contact shadow between the moustache and the lip so a
        // light beard and a dark lip remain separate after mip filtering.
        for x in 0..124usize {
            let u = x as f32;
            let roll = ((u-56.).max(0.)/68.).powi(2);
            let cleft = (1. - u/23.).max(0.).powi(2);
            let rim = 816. + 8.*roll;
            let thickness = (10. - 0.06*(u-35.).max(0.) - 2.6*cleft)
                * ((124.-u)/24.).clamp(0.,1.);
            for y in 797..825usize {
                let i = y*w+x;
                let d = rim - y as f32;
                if d < 0. || tex[i*4+3] < 224 { continue; }
                let t = d-thickness;
                if t > 4. {
                    if a[i][0]>190 { a[i][3]=0; }
                    continue;
                }
                let wrap = (t/3.8).clamp(0.,1.);
                let arc = (d/thickness.max(1.)).clamp(0.,1.);
                let base = 0.62 + 0.44*(arc*std::f32::consts::PI).sin();
                let grain = (tex[i*4+1] as f32-124.).clamp(-32.,32.)*0.09;
                for (k,v) in [84.,52.,41.].iter().enumerate() {
                    tex[4*i+k] = (v*base + grain) as u8;
                }
                let j = (y-20)*w+x;
                g[i]=g[j].clamp(82,163);
                parts[i]=2;
                let lip = ((-t-0.8)/3.).clamp(0.,1.) * (d/2.5).clamp(0.,1.);
                a[i]=[(255.*wrap*wrap*(3.-2.*wrap)) as u8,a[j][1],0,(228.*lip) as u8];
            }
        }
    }
    if f.race==8 && w==1024 && h==1024 {
        feather_mane(f.style,tex,a,g,&mut parts);
    }
    parts
}

// Per-style exposure calibration from the same pale swatch on the creation
// stage. Limited compensation keeps the material responsive to world light.
// Separate from exposure so the colour-match calibration never moves
// eyebrows. The same adjustment is sent with projected two-tone draws.
pub(super) fn hair_gain(f: &RaceFace) -> f32 {
    const MATERIAL: [[f32; 8]; 8] = [
        [0.841, 1.018, 0.895, 1.040, 1.105, 1.040, 0.909, 1.035],
        [1.019, 0.866, 0.882, 0.951, 0.903, 0.979, 1.040, 1.007],
        [0.884, 0.922, 1.040, 1.040, 0.990, 0.899, 1.007, 0.889],
        [0.930, 1.002, 1.011, 0.923, 0.894, 0.919, 1.040, 0.918],
        [1.040, 1.040, 1.032, 0.890, 1.011, 1.040, 1.033, 0.910],
        [1.040, 0.894, 1.014, 0.931, 1.035, 0.870, 1.019, 0.923],
        [0.964, 0.959, 0.961, 1.024, 1.000, 0.901, 0.939, 1.027],
        [1.000, 1.000, 1.000, 1.000, 1.000, 1.000, 1.000, 1.000],
    ];
    MATERIAL.get(f.race.wrapping_sub(1) as usize)
        .and_then(|row| row.get(f.style.wrapping_sub(1) as usize))
        .copied().unwrap_or(1.)
}

pub fn exposure(f: &RaceFace) -> f32 {
    const REFERENCE: [[f32; 8]; 8] = [
        [102., 79., 65., 90., 85., 92., 62., 82.],
        [81., 89., 66., 70., 63., 78., 85., 79.],
        [108., 111., 88., 96., 77., 64., 95., 64.],
        [99., 79., 124., 98., 94., 114., 99., 69.],
        [165., 87., 91., 101., 83., 89., 91., 103.],
        [83., 67., 77., 92., 123., 59., 75., 76.],
        [71., 72., 90., 96., 84., 72., 85., 80.],
        [68., 69., 63., 67., 68., 61., 66., 66.],
    ];
    let Some(row) = REFERENCE.get(f.race.wrapping_sub(1) as usize) else {
        return 1.;
    };
    let Some(level) = row.get(f.style.wrapping_sub(1) as usize) else {
        return 1.;
    };
    (88.0 / level).clamp(0.54, 1.4)
}

fn repair_tips(w: usize, tex: &[u8], a: &mut [[u8;4]], g: &mut [u8], map: &[u8]) {
    let reach = w / 256;
    let slot = |i: usize| map[(i / w / reach) * 256 + i % w / reach];
    let alpha = |i: usize| tex[i*4+3];
    let mut found = Vec::new();
    let row = w as isize;
    let steps = [1,-1,row,-row,row+1,row-1,-row+1,-row-1];
    for i in 0..a.len() {
        let m = a[i];
        if alpha(i) < 77 || m[2] != 0 || m[3] != 0 || (m[0] == 255 && (74..=187).contains(&g[i])) { continue; }
        let x = i % w;
        let y = i / w;
        if x < reach || x+reach >= w || y < reach || y+reach >= w || slot(i) != 0 { continue; }
        let [r,b,c] = [tex[4*i], tex[4*i+1], tex[4*i+2]];
        if m[0] < 110 && (r.max(b).max(c)-r.min(b).min(c) > 24 || b < 38) { continue; }
        let mut donor = None;
        for step in steps {
            let outside = (i as isize - step) as usize;
            if alpha(outside) >= 77 && (alpha(i) >= 235 || alpha(outside) >= alpha(i)) { continue; }
            for distance in 1..=reach {
                let j = (i as isize + step * distance as isize) as usize;
                if alpha(j) < 77 || a[j][2] != 0 || a[j][3] != 0 || slot(j) != 0 { break; }
                if a[j][0] >= 242 && alpha(j) >= 210 && (76..=179).contains(&g[j]) {
                    if donor.is_none_or(|(dist, _)| distance < dist) { donor = Some((distance,j)); }
                    break;
                }
            }
        }
        if let Some((_,j)) = donor {
            let grey = if m[0] < 150 { g[j] } else { g[i].clamp(g[j].saturating_sub(27),g[j].saturating_add(29)) };
            found.push((i,grey,a[j][1]));
        }
    }
    for (i,grey,depth) in found {
        a[i][0] = 255;
        a[i][1] = depth;
        g[i] = grey;
    }
}

// Join the wrap on F2's temple through the same shade and colour
// on each side of the seam. Restrict the correction to a narrow strip
// so the painted root shading and cutouts further down survive.
fn join_temple(mask:&mut [[u8;4]], grey:&mut [u8]) {
    let sample = |x:f32,y:f32| (y*4.) as usize*2048+(x*4.) as usize;
    for iy in 112..232 {
        let v=(iy as f32+0.5)/4.;
        let t=((v-30.)/26.).clamp(0.,1.);
        let u=176.-2.*t;
        let upper=sample(u+0.875,v);
        let lower=sample(256.+u-0.875,v);
        if mask[upper][0]<224 || mask[lower][0]<224 {continue;}
        let tint=0.5*(mask[upper][1] as f32+mask[lower][1] as f32);
        let value=0.5*(grey[upper] as f32+grey[lower] as f32);
        for (start,dir) in [(u,1.),(u+256.,-1.)] {
            for j in -5..44 {
                let dist=j as f32*0.25;
                let i=sample(start+dir*dist,v);
                if mask[i][0]<200 {continue;}
                let w=(1.-(dist-0.6).max(0.)/10.4).clamp(0.,1.);
                let reach=(1.-(v-30.-26.*t).abs()/2.).clamp(0.,1.);
                let amount=w*w*(3.-2.*w)*reach;
                let dye=mask[i][1] as f32;
                mask[i][1]=(dye+amount*(tint-1.25*dir*dist.max(0.)-dye)).round() as u8;
                let lum=grey[i] as f32;
                grey[i]=(lum+0.83*amount*(value-lum)).round() as u8;
            }
        }
    }
}


// Keep the narrow leather strap on Hume M 6 intact. The HD upsample
// scattered isolated bright hair pixels *inside* it at the temples.
fn temple_strap(tex:&mut [u8],mask:&mut [[u8;4]],g:&mut [u8]) {
    let path=[(185,307.),(212,308.),(231,310.),(257,316.),
        (294,334.),(332,355.),(379,378.),(419,400.),(461,424.),(497,444.)];
    for pair in path.windows(2) {
        let [(x0,y0),(x1,y1)]=[pair[0],pair[1]];
        for x in x0..x1 {
            let t=(x-x0) as f32/(x1-x0) as f32;
            let y=y0+(y1-y0)*t;
            let fade=super::smoothstep(185.,214.,x as f32)*(1.-super::smoothstep(478.,497.,x as f32));
            for iy in (y as usize-18)..=(y as usize+14) {
                let i=iy*1024+x;
                let dy=iy as f32-y;
                let env=fade*(1.-super::smoothstep(8.8,14.2,dy));
                if dy < -5.6 {
                    let draw=env*super::smoothstep(-18.,-11.,dy);
                    let target=g[i-26*1024];
                    if mask[i-26*1024][0]<212 {continue;}
                    let mix=(1.-(mask[i][0] as f32/255.))*draw;
                    g[i]=(g[i] as f32*(1.-mix)+target as f32*mix).round() as u8;
                    mask[i][0]=(mask[i][0] as f32+255.*mix).round() as u8;
                } else {
                    let fade_in=super::smoothstep(-5.6,-3.2,dy)*env;
                    let strap=1.+0.17*(x as f32*0.099).sin()
                        +0.27*(-((dy-1.6)/2.8).powi(2)).exp()
                        -0.32*(-((dy+3.7)/2.3).powi(2)).exp();
                    let contact=super::smoothstep(3.4,11.,dy);
                    mask[i][0]=(mask[i][0] as f32*(1.-fade_in)).round() as u8;
                    for k in 0..3 {
                        let q=&mut tex[4*i+k];
                        let colour=[67.,44.,32.][k]*strap*(1.-contact)+[118.,78.,56.][k]*contact;
                        *q=(*q as f32+(colour-*q as f32)*fade_in).round() as u8;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn elvaan_m8_new_moustache_has_continuous_dye() {
    let face = super::race_face(3,14).unwrap();
    let mut tex = vec![145; 1024*1024*4];
    let mut mask = vec![[0;4]; 1024*1024];
    mask[..4096].fill([255,0,0,0]);
    let mut grey = vec![127; 1024*1024];
    let parts = prepare(face,1024,1024,&mut tex,&mut mask,&mut grey);
    let mut covered = 0;
    for y in 728..818 {
        for x in 0..208 {
            let i = y*1024+x;
            if mask[i][0] == 0 {continue;}
            covered += 1;
            assert_eq!(parts[i],2);
            assert!((214..=245).contains(&mask[i][1]));
        }
    }
    assert!(covered > 3000);
}


// The two beards share mirrored jaw layouts. Preserve a little of
// the original painted strand travel through the lower edge.
pub(super) fn beard_fall(race: u8, y: f32, flow: f32) -> f32 {
    let (start, end, lip, chin) = if race == 1 {
        (0.69, 0.938, 0.36, 0.69)
    } else {
        (0.706, 0.954, 0.40, 0.75)
    };
    let t = ((y - start) / (end - start)).clamp(0., 1.);
    let fall = lip + (chin - lip) * t * t * (3. - 2. * t);
    // Blend from the original sideburn length just below the ear.
    let j = ((y - 0.595) / 0.108).clamp(0., 1.);
    let lower = fall + (flow - 0.86).clamp(-0.24, 0.14) * 0.12;
    flow + (lower - flow) * j * j * (3. - 2. * j)
}

#[test]
fn matched_beards_keep_roots_and_fade_to_chin() {
    for race in [1, 3] {
        assert_eq!(beard_fall(race, 0.56, 0.66), 0.66);
        let upper = beard_fall(race, 0.74, 0.91);
        let lower = beard_fall(race, 0.935, 0.91);
        assert!(upper < 0.47 && lower > 0.65 && lower < 0.80);
        assert!((745..944).all(|i| beard_fall(race,i as f32/1000.,0.91)
            <= beard_fall(race,(i+1) as f32/1000.,0.91) + 1e-6));
    }
}

// The edge hairs inherit the local dye travel and, on 6, the independent
// beard pigment. Leave face details and transparent pixels alone.
fn feather_mane(style:u8,tex:&[u8],mask:&mut [[u8;4]],grey:&mut [u8],parts:&mut [u8]){
    let mut data=&include_bytes!("galka_edges.bin")[..];
    let word=|p:&[u8]|u32::from_le_bytes(p[..4].try_into().unwrap()) as usize;
    for _ in 1..style { data=&data[4+word(data)..]; }
    for row in data[4..4+word(data)].chunks_exact(8){
        let i=word(row);
        let j=(i as isize+i16::from_le_bytes([row[4],row[5]]) as isize) as usize;
        if i>=mask.len() || j>=mask.len() || mask[j][0]<190 || parts[j]==1
            || mask[i][2]!=0 || mask[i][3]!=0 || parts[i]==1 || mask[i][0]>=row[6]
            || tex[i*4+3]<224 {continue;}
        mask[i][0]=row[6];
        mask[i][1]=mask[j][1];
        grey[i]=(grey[j] as i16+row[7] as i16-132).clamp(78,167) as u8;
        parts[i]=parts[j];
    }
}


// Hume F8, 1024 px HD atlas. Work after the tone histogram so that
// recovering a few cool silver fibres cannot shift the entire hairstyle.
fn hf8_hairline(tex: &mut [u8], mask: &mut [[u8; 4]], grey: &mut [u8], parts: &[u8]) {
    const W: usize = 1024;
    let mut changes = Vec::new();
    // Stay on the skin-facing side of the swept temple island. At y=404
    // it turns almost horizontally before descending towards the ear.
    for y in 320usize..=566 {
        let (start, end) = match y {
            320..=350 => (269, 341),
            351..=399 => (327, 375),
            400..=408 => (348, 449),
            409..=437 => (422, 484),
            438..=473 => (466, 518),
            _ => (496, 542),
        };
        for x in start..=end {
            let i = y * W + x;
            let [old, _, eye, lip] = mask[i];
            if old == 255 || eye != 0 || lip != 0 || parts[i] != 0 || tex[4*i+3] != 255 {
                continue;
            }
            let warmth = tex[4*i] as i16 - tex[4*i+2] as i16;
            // The pale source fibres can be blue-grey. Warm skin must
            // never inherit the solid coverage or lighting tag of a root.
            if warmth >= 49 {
                if old != 0 && old < 208 {
                    changes.push((i, 0, i));
                }
                continue;
            }
            if tex[4*i+1] < 74 || (old == 0 && warmth > 16) {
                continue;
            }
            // Read the unmodified map. A repair must never seed another.
            // Borrow depth and tone from a nearby strand, never from skin.
            let mut parent = None;
            'near: for d in 1..=6 {
                for j in [i+d, i-W*d, i+d-W*d, i-d, i+W*d] {
                    if mask[j][0] >= 248 && mask[j][2] == 0 && mask[j][3] == 0
                        && parts[j] == 0 && tex[4*j+3] == 255
                        && tex[4*j].abs_diff(tex[4*j+2]) <= 24
                    {
                        parent = Some(j);
                        break 'near;
                    }
                }
            }
            if let Some(j) = parent {
                let weight = 1. - super::smoothstep(32., 49., warmth as f32);
                let coverage = (weight * 255.).round() as u8;
                if coverage != old {
                    changes.push((i, coverage, j));
                }
            }
        }
    }
    for (i, coverage, j) in changes {
        if coverage > mask[i][0] {
            mask[i][1] = mask[j][1];
            grey[i] = grey[j];
        }
        mask[i][0] = coverage;
    }

    // The texture includes a fine, separated fibre on the skin side
    // of the temple. Its pixels already contain some skin. Remove the
    // silver matte before mixing dye back in at fractional coverage.
    // Only follow traced runs with a nearby solid hair sample.
    for y in 408usize..=551 {
        let (lo, hi) = match y {
            408..=439 => (425, 478),
            440..=472 => (475, 507),
            _ => (500, 514),
        };
        for x in lo..=hi {
            let i = W*y + x;
            if mask[i][0] >= 208 || mask[i][2] != 0 || mask[i][3] != 0
                || tex[4*i+3] != 255 || parts[i] != 0
            {
                continue;
            }
            let red = tex[4*i] as i16;
            let warmth = red - tex[4*i+2] as i16;
            if warmth >= 49 || tex[4*i+1] < 100 { continue; }
            let fibre = (492..=533).contains(&y) && (505..=508).contains(&x);
            let span = if fibre { 6 } else { 4 };
            let Some(hair) = (1..=span).map(|d| i+d).find(|&j|
                mask[j][0] == 255 && parts[j] == 0 && tex[4*j+3] == 255
            ) else { continue; };
            let Some(skin) = (1..=8).map(|d| i-d).find(|&j|
                mask[j][0] == 0 && tex[4*j+3] == 255 &&
                tex[4*j].saturating_sub(tex[4*j+2]) >= 55
            ) else { continue; };
            // Derive subpixel coverage from the local change in warmth.
            // Keep genuine skin gaps between the fibre and main lock.
            let bottom = (tex[4*skin] - tex[4*skin+2]) as f32;
            let alpha = ((bottom - warmth as f32) / bottom).clamp(0., 0.8);
            let cover = (alpha*255.).round() as u8;
            if mask[i][0] == 0 && !fibre && warmth > 37 {
                // Weak neutral fringe beyond the dyed part of the lock.
                // Its original skin sample should stay free of dye.
                tex.copy_within(4*skin..4*skin+3,4*i);
                continue;
            }
            tex.copy_within(4*skin..4*skin+3,4*i);
            mask[i][0] = mask[i][0].max(cover);
            mask[i][1] = mask[hair][1];
            grey[i] = grey[hair];
        }
    }

    // Two disconnected patches below the tip are skin, not strands.
    for (first, last, left, right) in [(567,575,528,533),(582,592,513,521)] {
        for y in first..=last {
            let row = y * W;
            for x in left+1..right {
                let i = row + x;
                if mask[i][0] != 0 || mask[i][2] != 0 || mask[i][3] != 0
                    || tex[4*i+3] != 255 || tex[4*i].saturating_sub(tex[4*i+2]) >= 57
                {
                    continue;
                }
                for k in 0..3 {
                    let a = tex[4*(row+left)+k] as usize;
                    let b = tex[4*(row+right)+k] as usize;
                    tex[4*i+k] = ((a*(right-x) + b*(x-left) + (right-left)/2)/(right-left)) as u8;
                }
            }
        }
    }
}

// Clean the pigment before deriving the strand normals and two-tone map.
// Restrict to the measured fringe and sideburn islands, preserving cutouts.
fn hume_fringe(tex:&mut [u8],a:&mut [[u8;4]],g:&mut [u8],parts:&mut [u8]) {
    // DXT3 uses 238 on this island. The decoded layer arrives here
    // with solid alpha. Use its measured UV footprint, not that tag.
    for x in 609usize..650 {
        let center=830.+0.0125*((x as f32)-637.).powi(2);
        let lo=center as usize-8;
        let hi=center as usize+8;
        let value=|row:usize| {
            let j=row*1024+x;
            if a[j][0]>180 {g[j].clamp(82,208)}else{g[row*1024+x.clamp(620,631)].clamp(82,208)}
        };
        let s=value(lo) as f32;
        let e=value(hi) as f32;
        for y in lo+1..hi {
            let i=1024*y+x;
            if a[i][0]<96 || tex[i*4+3]<77 {continue;}
            let t=super::smoothstep(lo as f32,hi as f32,y as f32);
            let w=1.-super::smoothstep(4.,8.,(y as f32-center).abs());
            let tone=g[i] as f32;
            g[i]=(tone+w*(s+(e-s)*t-tone)).round() as u8;
            tex[i*4..i*4+3].fill(g[i]);
            a[i][0]=255;
            parts[i]=0;
        }
    }
}
