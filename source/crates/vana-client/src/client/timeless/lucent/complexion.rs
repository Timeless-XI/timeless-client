//! One texture pass on HD faces, before pigments and ornaments. Work in the
//! source palette and keep the nose, freckles, ears and jaw responsive to light.
use super::{RaceFace, smoothstep};

// Base of the nose in each 1024-pixel half face, in half-resolution units.
// Do not place a universal highlight on a race-independent UV coordinate.
const BRIDGE: [[usize; 8]; 8] = [
    [363, 345, 392, 397, 364, 348, 365, 377],
    [376, 352, 346, 376, 384, 311, 380, 347],
    [365, 353, 349, 387, 354, 386, 359, 356],
    [359, 356, 371, 375, 357, 351, 363, 375],
    [372, 371, 372, 373, 372, 372, 372, 373],
    [373, 373, 374, 373, 373, 374, 373, 374],
    [342, 342, 342, 352, 344, 342, 353, 342],
    [312, 314, 313, 313, 315, 314, 315, 314],
];

fn value(rgb: &[u8]) -> f32 {
    rgb[0] as f32 * 0.28 + rgb[1] as f32 * 0.59 + rgb[2] as f32 * 0.13
}

pub(super) fn prepare(f: &RaceFace, w: usize, tex: &mut [u8], a: &[[u8; 4]]) {
    if !matches!(w, 1024 | 2048) || a.len() != w * w || !(1..=8).contains(&f.race) || !(1..=8).contains(&f.style) {
        return;
    }
    let y0 = BRIDGE[f.race as usize - 1][f.style as usize - 1] as f32;
    let taru = matches!(f.race, 5 | 6);
    let beast = f.race >= 7;
    let pixels = tex.to_vec();
    let read = |i: usize| &pixels[i * 4..i * 4 + 4];
    let usable = |i: usize| a[i][0] < 10 && a[i][2] == 0 && a[i][3] < 12 && pixels[i * 4 + 3] >= 240;
    for y in 12..w.min(1012) {
        for x in 0..w {
            let i = y * w + x;
            if !usable(i) {
                continue;
            }
            let src = read(i);
            let r = src[0] as f32;
            let g = src[1] as f32;
            let b = src[2] as f32;
            let u = (x % 1024) as f32 * 0.5;
            let v = y as f32 * 0.5;
            let dv = v - y0;
            // Native ink stays unmodified until its own optional layer.
            if (f.race, f.style) == (1, 5) && v < 237. && u < 427. + 0.41 * v {
                continue;
            }
            if (f.race, f.style) == (1, 6) && (v < 249. || (v < 334. && u < 184.)) {
                continue;
            }
            // These HD faces use two UV islands for each eye. The lid
            // sits over a dark rectangular patch on the cheek island.
            let orbit = taru && (40.0..116.0).contains(&u) && (248.0..347.0).contains(&v);
            // Retain the native Tarutaru nose silhouette and pigment on both
            // halves, including the small underside UV island.
            if taru && u < 31. && (321.0..398.0).contains(&v) {
                // Retain the broad base. Ease only the rim at the cheek UV cut
                // and the hard black line where the underside meets the lip.
                let cheek = read(i + 76);
                let width = 8.5 + 13.3 * smoothstep(333., 367., v) - 4.6 * smoothstep(370., 386., v);
                let edge = smoothstep(width - 4.1, width + 3.1, u);
                let under = smoothstep(382. - u * u * 0.013, 389. - u * u * 0.013, v);
                let region =
                    smoothstep(328., 347., v) * (1. - smoothstep(388., 398., v)) * (1. - smoothstep(25., 31., u));
                let mix = (edge + (1. - edge) * under) * region;
                for k in 0..3 {
                    let original = src[k] as f32;
                    let warm = cheek[k] as f32;
                    // Bring the dark leather down to a curved base. Compress the
                    // old white spot to a broad, muted reflection in the tip.
                    let rolloff = smoothstep(361., 383., v);
                    let core = 1. - smoothstep(7., 21., u);
                    let soft = original * (0.77 - 0.22 * rolloff) + warm * (0.038 + 0.035 * core * (1. - rolloff));
                    let roll = 0.78 + 0.20 * smoothstep(17., 26., u).max(under);
                    let value = original + (soft - original) * region + (warm * roll - soft) * mix;
                    tex[4 * i + k] = value.round().clamp(0., 255.) as u8;
                }
                continue;
            }
            let nose = !taru && u < 59. && dv > -95. && dv < 26.;
            let muzzle = f.race == 8 && u < 151. && v > 160. && v < 389.;
            let mouth = (taru && v > 405. && v < 472. && u < 67.) || (muzzle && v > 333.);
            // Exclude equipment, the painted whites, and deep ink. Keep
            // Mithra nose leather within the smoothing pass.
            let skin = r - b > 17. && r >= g && g + 3. >= b && g > 29.;
            if !(orbit || skin || muzzle || mouth || nose) {
                continue;
            }
            let lum = value(src);
            let mut lo = [0.; 3];
            let mut hi = [0.; 3];
            let mut sum = [0.; 2];
            let left = x - (x % 1024);
            for (k, d) in [(0, 3usize), (1, 10)] {
                let xl = left + (x % 1024).abs_diff(d);
                let xr = (x + d).min(left + 1023);
                for j in [
                    y * w + xl,
                    y * w + xr,
                    i - w * d,
                    i + w * d,
                    (y - d) * w + xl,
                    (y + d) * w + xr,
                    (y + d) * w + xl,
                    (y - d) * w + xr,
                ] {
                    if !usable(j) {
                        continue;
                    }
                    let q = read(j);
                    let dc = (value(q) - lum) / if k == 0 { 28. } else { 20. };
                    let hue = ((q[0] as f32 - q[2] as f32) - (r - b)) / 23.;
                    let ww = 1. / (1. + dc * dc + 0.67 * hue * hue);
                    sum[k] += ww;
                    for n in 0..3 {
                        let diff = (q[n] as f32 - src[n] as f32) * ww;
                        if k == 0 {
                            hi[n] += diff;
                        } else {
                            lo[n] += diff;
                        }
                    }
                }
            }
            // Pigment transitions stay sharper than the compressed
            // plateaus on the cheeks. Restore a little fine surface variation.
            let mut key = (i as u32).wrapping_mul(0x86fa3f4d);
            key = (key ^ (key >> 13)).wrapping_mul(0x931e8875);
            let grain = ((key >> 24) as f32 / 255. - 0.5) * 3.4;
            let mut lift = 0.;
            if nose {
                let oval = |x: f32, y: f32, s: f32, t: f32| (-((u - x) / s).powi(2) - ((dv - y) / t).powi(2)).exp();
                let crease;
                if beast {
                    lift = 4.1 * oval(0., -12., 11., 7.) + 2.1 * oval(0., -38., 14., 26.);
                    crease = 2.7 * oval(23., -1., 9., 5.);
                } else {
                    let width = if f.race == 2 || f.race == 4 { 21. } else { 24. };
                    lift =
                        4.9 * oval(0., -12., 13., 9.) + 3.1 * oval(0., -43., 11., 30.) + 2.4 * oval(width, -9., 8., 6.)
                            - 2.2 * oval(17., -29., 10., 25.);
                    crease = 3.3 * oval(width - 5., 0., 8., 4.);
                }
                lift -= crease;
            }
            for k in 0..3 {
                let fine = hi[k] / (sum[0] + 1.35);
                let broad = lo[k] / (sum[1] + 1.65);
                let weight = if mouth {
                    0.34
                } else if nose {
                    0.60
                } else {
                    0.51
                };
                let filtered = (weight * fine + 0.33 * broad).clamp(-8., 8.);
                let keep = if skin && v < 212. { 0.45 } else { 1. };
                let detail = (grain * (0.22 + 0.78 * smoothstep(24., 112., lum)) + filtered) * keep;
                let mut val = src[k] as f32 + detail + lift;
                if orbit {
                    let dx = (u - 77.) / 21.;
                    let dy = (v - 297.) / 25.;
                    let distance = (dx * dx + dy * dy).sqrt();
                    // Use neighbouring skin on both sides of the socket.
                    // Retain a thin occlusion line under the upper lid.
                    let inner = read(y * w + 74);
                    let outer = read(y * w + 222);
                    let across = smoothstep(45., 108., u);
                    let tone = inner[k] as f32 * (1. - across) + outer[k] as f32 * across;
                    let lower = smoothstep(-0.84, 0.82, dy);
                    let contact = 0.54 + lower * 0.08 + 0.39 * smoothstep(0.43, 1.10, distance);
                    let weight = (1. - smoothstep(1.08, 1.56, distance)) * 0.95;
                    val += (tone * contact - val).max(0.) * weight;
                }
                tex[4 * i + k] = val.round().clamp(0., 255.) as u8;
            }
        }
    }
}
