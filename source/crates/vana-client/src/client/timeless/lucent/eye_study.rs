use super::{Tone, tone, unit};
fn ease(a: f32, b: f32, t: f32) -> f32 {
    let f = ((t - a) / (b - a)).clamp(0., 1.);
    f * f * (3. - 2. * f)
}
pub(super) fn supported(race: u8, style: u8, w: usize, h: usize) -> bool {
    w == h
        && (1..=8).contains(&race)
        && (1..=8).contains(&style)
        && MAP.iter().any(|m| m.0 == race * 10 + style && m.1 == w)
}
// Sparse per-style atlas. Low 20 bits are the UV cell, upper byte
// measures distance from lid margin. RG encode the projected eye
// plane, B identifies globe or lash, A carries the orbital crease.
pub(super) fn paint(out: &mut [u8], w: usize, race: u8, style: u8, color: [u8; 3], sockets: bool) {
    lucent(out, w, race, style, color, sockets, &mut [], 0);
}
pub(super) fn lucent(
    out: &mut [u8],
    w: usize,
    race: u8,
    style: u8,
    color: [u8; 3],
    sockets: bool,
    energy: &mut [u8],
    variant: u8,
) {
    let refined = sockets && matches!((race, style), (1, 1) | (3, 1) | (7, 5) | (8, 1));
    let mut tint = tone(unit(color), Tone::Eyes);
    let lum = tint[0] * 0.299 + tint[1] * 0.587 + tint[2] * 0.114;
    // Dark stock Tarutaru eyes need a visible lower iris in portrait light.
    let lift = if matches!(race, 5 | 6) { (0.253 - lum).max(0.) * 0.47 } else { (0.24 - lum).max(0.) * 0.34 };
    if matches!(race, 5 | 6) {
        // Keep the character's seed hue as the dark iris is lifted.
        // Even very dark brown and blue eyes should remain distinct.
        for c in &mut tint {
            *c += (*c - lum) * (1. - ease(0.10, 0.25, lum)) * 0.94;
        }
    }
    for c in &mut tint {
        *c = (*c + lift + 0.18 * (*c - lum)).max(0.025)
    }
    let h = out.len() / 4 / w;
    if !supported(race, style, w, h) {
        return;
    }
    let mut data = &include_bytes!("orbit.bin")[..];
    let word = |b: &[u8]| u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    for _ in 0..(race as usize - 1) * 8 + style as usize - 1 {
        data = &data[4 + 8 * word(data)..];
    }
    let rows = &data[4..4 + 8 * word(data)];
    let mut field = vec![[128u8, 128, 0, 128, 0]; 512 * 512];
    for rec in rows.chunks_exact(8) {
        field[word(rec) & 0xfffff] = [rec[4], rec[5], rec[6], rec[7], (word(rec) >> 20) as u8];
    }
    let step = w / 512;
    let taru = matches!(race, 5 | 6);
    let cat = race == 7;

    for rec in rows.chunks_exact(8) {
        // The standalone legacy Mithra preview shares the eyeball UVs,
        // but its face and marking layers do not use the HD socket atlas.
        if !sockets && rec[6] != 255 {
            continue;
        }
        let n = word(rec) & 0xfffff;
        for j in n / 512 * step..(n / 512 + 1) * step {
            for i in n % 512 * step..(n % 512 + 1) * step {
                let p = &mut out[4 * (j * w + i)..][..4];
                if p[3] < 77 || p[3] == 238 {
                    continue;
                }
                let u = ((i as f32 + 0.5) / step as f32 - 0.5).max(0.);
                let v = ((j as f32 + 0.5) / step as f32 - 0.5).max(0.);
                let at = |ch: usize| {
                    let row = |y: usize| {
                        let a = field[y * 512 + u as usize][ch] as f32;
                        a + (field[y * 512 + (u as usize + 1).min(511)][ch] as f32 - a) * u.fract()
                    };
                    let a = row(v as usize);
                    a + (row((v as usize + 1).min(511)) - a) * v.fract()
                };
                if rec[6] != 255 {
                    let gain = (at(3) - 128.) / 700.;
                    for k in 0..3 {
                        let warmth = if k == 0 { gain.abs() * 0.16 } else { 0. };
                        let base = p[k] as f32 * (1. + gain + warmth);
                        let lash = (at(2) / 180.).min(1.);
                        let lash = if refined { lash * if race == 1 { 0.66 } else { 0.86 } } else { lash };
                        p[k] = (base + ([22., 16., 17.][k] + base * 0.10 - base) * lash * 0.94).round() as u8;
                    }
                    continue;
                }
                let x = (at(0) - 128.) / 38.;
                let y = (at(1) - 128.) / 38.;
                let socket = (x, y);
                let (x, y) = registration(race, style, x, y);
                let border = at(4) / 255.;
                let phase = style as f32 * 1.91 + race as f32 * 0.37;
                let r = x.hypot(y) * (1. + 0.017 * phase.cos());
                let a = y.atan2(x);
                let fiber = (a * 63. + (a * 19.).sin() * 2. + r * 5.).sin() * 0.054
                    + (a * 107. + (a * 23. + r * 3.).cos() * 3.).cos() * 0.035
                    + (a * 28. + r * 2.).sin() * 0.055;
                let edge = if cat { 0.176 * (1. - (y / 0.665).powi(2)).max(0.).powf(0.78) } else { 0. };
                let iris = if cat {
                    ease(-0.018, 0.028, x.abs() - edge).max(ease(0.60, 0.68, y.abs()))
                } else {
                    let pupil = if refined && race == 1 {
                        0.506
                    } else if race == 4 && style == 4 {
                        0.453
                    } else if taru {
                        0.551 + 0.018 * (style as f32 * 2.2).sin()
                    } else {
                        (if race == 8 && style == 1 { 0.50 } else { 0.463 }) + 0.021 * (style as f32 * 1.87).cos()
                    };
                    let feather = if taru { 0.047 } else { 0.025 };
                    ease(pupil - feather, pupil + feather, r)
                };
                // Fade the fine fibers before the broad Tarutaru limbal transition.
                let detail = if taru { 1. - ease(0.71, 0.91, r) } else { 1. };
                let fiber = fiber * detail;
                let rim = if taru { 1. - 0.72 * ease(0.73, 0.98, r) } else { 1. - 0.82 * ease(0.73, 0.96, r) };
                let light = (0.83 + 0.33 * y + 0.165 * (-((r - 0.68) * 5.).powi(2)).exp() + fiber) * rim;
                let gloss = (if taru { 0.033 } else { 0.065 })
                    * (-((x + 0.03) * 1.7).powi(2) - ((y + 0.45) * 3.8).powi(2)).exp();
                let seed = phase;
                let crypt = (a * 8. + seed + 0.82 * (a * 5. + r * 7.).sin()).cos();
                let grain =
                    0.073 * crypt + (a * 13. + seed + 2. * r).sin() * 0.08 + (a * 41. - r * 9. + seed).cos() * 0.05;
                let freckles = (a * 37. + (r * 18.).sin() + seed).cos().max(0.).powi(8) * ease(0.55, 0.68, r);
                let ring = (-((r - 0.62 - 0.026 * (a * 11. + seed).sin()) * 15.).powi(2)).exp();
                let lid = if race == 3 || race == 4 { ease(-0.05, -0.68, y) } else { 0. };
                let bounce = 0.049 * (-((x - 0.29) / 0.32).powi(2) - ((y - 0.65) / 0.15).powi(2)).exp();
                // Border is the measured distance to the eyelid in iris radii.
                // Keep the wet edge below the iris and fade the lash at the nose.
                let upper_side = ease(0.16, -0.28, y);
                let taper = ease(-1.65, -0.55, x);
                let occlusion = (1. - ease(0.01, 0.48, border)) * upper_side * taper;
                let line = (1. - ease(0.025, 0.16, border)) * upper_side * taper;
                let wet = (-((border - 0.088) / 0.074).powi(2)).exp() * (1. - upper_side);
                let duct_x = match race {
                    1 => 1.51,
                    3 => 1.47,
                    7 => 1.21,
                    _ => 1.55,
                };
                let duct = (-((x + duct_x) / 0.29).powi(2) - ((y - 0.18) / 0.34).powi(2)).exp();
                let iris_weight = 1. - ease(0.927, 1.084, r);
                let outer = if taru { 1.18 } else { 2.33 };
                let lid_y = y + 0.09 * x;
                let shade = 0.44 + 0.56 * ease(-0.93, 0.26, lid_y);
                let corner = 1. - ease(0.97, outer, r);
                let white = if taru { 0.315 + 0.075 * corner } else { 0.238 + 0.315 * corner };
                let contact = 0.29 + 0.71 * ease(-0.04, if taru { 0.28 } else { 0.37 }, border);
                let upper = 0.47 + 0.53 * ease(-0.93, 0.26, lid_y);
                let curve = 1.
                    - ease(
                        0.86,
                        1.22,
                        (x / if taru { 1.02 } else { 2.22 }).hypot((y - 0.045) / if taru { 1.23 } else { 1.035 }),
                    );
                let edge = if taru { 1. - ease(1.35, 1.65, r) } else { 1. - ease(1.75, 2.58, r) };
                // The orbital map, pupil and eyelid all share this coordinate system.
                // A narrow interrupted corona surrounds the pupil. The upper lid shades it.
                let margin = if taru {
                    let (u, v) = socket;
                    ease(
                        0.025,
                        0.22,
                        (v + 0.925 - 0.207 * u * u + 0.055 * u).min(0.847 - 0.249 * u * u - 0.072 * u - v),
                    )
                } else {
                    ease(0.01, 0.265, border)
                };
                let clear = iris * margin * (1. - ease(0.79, 0.978, r)) * ease(0.08, 0.91, upper);
                let ring_radius = if taru {
                    0.654
                } else if race == 4 && style == 4 {
                    0.529
                } else {
                    0.572
                };
                let crown = if cat {
                    (x.abs() - 0.27 + 0.13 * y * y) * 22.6
                } else {
                    (r - ring_radius - 0.010 * (a * 11. + phase).sin() - 0.006 * (a * 17. + r * 8.).sin()) * 25.73
                };
                let amber = clear
                    * if taru { 0.825 * (-1.38 * crown * crown).exp() } else { (-crown * crown).exp() }
                    * (0.88 + 0.12 * (a * 29. + phase).cos());
                let dust = clear
                    * ((-(x - 0.43).powi(2) * 390. - (y - 0.56).powi(2) * 270.).exp()
                        + 0.54 * (-(x + 0.42).powi(2) * 530. - (y - 0.54).powi(2) * 490.).exp());
                if variant != 0 {
                    energy[(j * w + i) * 4 + 2] = (if taru { 220. } else { 255. }
                        * if variant == 2 { 0.69 } else { 1. }
                        * clear
                        * ((if taru { 0.218 } else { 0.333 })
                            + 0.304 * grain
                            + 0.766 * fiber
                            + 0.14 * ease(-0.3, 0.57, y)))
                    .round() as u8;
                }
                for k in 0..3 {
                    let old = p[k] as f32 / 255.;
                    let base = (0.021 + 0.005 * k as f32) * (1. - iris) + iris * (tint[k] * light + 0.012);
                    let organic = if iris > 0. {
                        iris * detail * ((grain * 1.12 - 0.17 * freckles) * tint[k] + ring * [0.068, 0.035, 0.009][k])
                    } else {
                        0.
                    };
                    let pigment = (base * (if taru { 0.86 } else { 1.0 }) + organic) * (1. - 0.31 * lid)
                        + gloss * (0.88 + 0.09 * k as f32)
                        + bounce * iris;
                    let sclera = white * shade * [1.03, 0.963, 0.93][k];
                    let sclera = (0.034 * old + 0.966 * sclera) * (0.81 + 0.19 * corner);
                    let border_light = if taru { 1. } else { 0.54 + 0.46 * curve };
                    let sheen = (if taru { 0.084 } else { 0.043 })
                        * (-((y + 0.44 - 0.20 * x * x) * 4.6).powi(2) - (x * 1.55).powi(4)).exp();
                    let mut value = (sheen * iris_weight + sclera + (pigment * upper - sclera) * iris_weight)
                        * contact
                        * border_light;
                    if refined {
                        value *= 1. - occlusion * if race == 1 { 0.18 } else { 0.28 };
                        value += ([0.065, 0.046, 0.041][k] - value) * line * 0.78;
                        value += ([0.46, 0.24, 0.19][k] - value) * duct * 0.74;
                        value += wet * [0.132, 0.087, 0.069][k];
                        if race == 1 {
                            value *= 1. - 0.085 * iris_weight;
                        }
                    }
                    if taru {
                        // The full circular limbal ring used to show through
                        // to the very top of the eye. Let the upper lid rest
                        // over it. The lower arc stays open and reflects a
                        // little warm light from the cheek.
                        let (u, v) = socket;
                        // A higher arch with a slight temporal lift. Keep the lower lid
                        // close to the iris so the gaze remains level.
                        let top = v + 0.925 - 0.207 * u * u + 0.055 * u;
                        let bottom = 0.847 - 0.249 * u * u - 0.072 * u - v;
                        // Preserve an oval iris with a lit crescent and a warm lower lid.
                        // Keep all of this diffuse so the room light still controls it.
                        let crescent = ease(-0.16, 0.62, y) * iris_weight * iris;
                        value *= 1. - 0.29 * iris_weight * iris * (1. - ease(-0.28, 0.62, y));
                        value += [0.074, 0.041, 0.017][k] * crescent;
                        value *= 0.74 + 0.26 * ease(-0.03, 0.40, top);
                        let shadow = [0.088, 0.056, 0.046][k];
                        let fold = [0.256, 0.149, 0.091][k];
                        let lid = shadow + (fold - shadow) * ease(0.042, 0.44, -top);
                        value += (lid - value) * (1. - ease(-0.095, 0.095, top));
                        let cheek = [0.224, 0.131, 0.083][k];
                        value += (cheek - value) * (1. - ease(-0.24, 0.04, bottom)) * 0.86;
                        value += (shadow - value) * (1. - ease(0.0, 0.15, bottom.abs())) * 0.64;
                        // Feather the dark square corners into the skin, without
                        // moving the pupil or its animated catchlight.
                        let arc = ((u / 1.13).powi(2) + ((v + 0.05) / 1.17).powi(2)).sqrt();
                        let corners = ease(0.931, 1.119, arc) * (0.35 + 0.65 * ease(0.18, 0.74, u.abs()));
                        let surround = fold * (1.32 + 0.28 * ease(-0.82, 0.93, v));
                        value += (surround - value) * 0.97 * corners;
                    }
                    if variant != 0 {
                        let palette = match variant {
                            1 => [0.219, 0.503, 0.551],
                            2 => [0.049, 0.088, 0.334],
                            _ => [0.064, 0.21, 0.339],
                        };
                        if variant == 2 {
                            value *= 1. - 0.31 * clear;
                        }
                        let frost = palette[k] * (0.8 + fiber * 1.6 + grain * 0.76);
                        if taru {
                            value *= 1. - 0.439 * clear;
                        }
                        value += clear * frost * (1. - value).max(0.);
                        if variant == 3 {
                            value += amber * ([0.934, 0.622, 0.181][k] - value) * 0.793;
                        }
                        // Corneal highlight straddles the iris; the pupil is never part of emission.
                        let high = (-((x + 0.241) * 8.42).powi(2) - ((y + 0.299) * 10.52).powi(2)).exp();
                        let low = (-((x - 0.314) * 13.7).powi(2) - ((y - 0.49) * 18.3).powi(2)).exp();
                        let arc = (-(r - 0.805).powi(2) * 115. - (x + 0.03).powi(2) * 3.18).exp() * ease(0.4, 0.74, y);
                        value += ((1. - value) * high * 0.256 + 0.146 * low + arc * [0.056, 0.12, 0.13][k]) * margin;
                        if variant == 2 {
                            value += dust * [0.88, 0.83, 0.69][k];
                        }
                    }
                    let extent = if taru {
                        1. - ease(1.35, 1.65, socket.0.hypot(socket.1))
                    } else if variant == 0 {
                        0.587
                    } else {
                        edge
                    };
                    p[k] = ((old + (value - old) * extent) * 255.).round().clamp(0., 255.) as u8;
                }
            }
        }
    }
}
include!("eye_map.rs");

fn registration(race: u8, style: u8, x: f32, y: f32) -> (f32, f32) {
    // Reproject the iris for the four reshaped sockets. X points
    // toward the temple on either side. Preserve the original
    // lid contact map, which is in texture space.
    match (race, style) {
        (1, 1) => (x * 0.96 + 0.02, y * 0.97 + 0.045 * x + 0.03),
        (4, 4) => (x * 0.916 + 0.019, y * 0.928 + 0.003 * x + 0.039),
        (3, 1) => (x * 0.99 + 0.04, y * 1.10 + 0.09 * x + 0.13),
        // Both halves use positive X toward the temple. Move
        // the pigment on the globe, leaving the lid and corneal
        // reflection anchored to the original head.
        (5 | 6, _) => ((x - 0.076) * 1.136, (y + 0.169) * 0.852),
        (7, 5) => (x * 1.03 + 0.035, y * 0.89 - 0.08 * x + 0.055),
        (8, 1) => (x * 0.84 + 0.055, y * 0.74 + 0.10 * x + 0.09),
        _ => (x, y),
    }
}

// Linear material channels, independent of painted colours and emission.
// Store the registered coordinate times its confidence. When a sample
// straddles the lid, division by B retrieves a point on the actual eye,
// rather than pulling the reflection toward UV (0,0). A is the original
// character's measured lip mask, including any asymmetric corner.
pub(super) fn anatomy(race: u8, style: u8, width: usize, masks: &[[u8; 4]]) -> Vec<u8> {
    let mut result = vec![0u8; 4 * 512 * 512];
    if !supported(race, style, width, width) || masks.len() != width * width {
        return result;
    }
    let mut data = &include_bytes!("orbit.bin")[..];
    let word = |b: &[u8]| u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    for _ in 0..(race as usize - 1) * 8 + style as usize - 1 {
        data = &data[4 + 8 * word(data)..];
    }
    for row in data[4..4 + 8 * word(data)].chunks_exact(8).filter(|r| r[6] == 255) {
        let i = (word(row) & 0xfffff) * 4;
        let raw = |v: u8| (v as f32 - 128.) / 38.;
        let (x, y) = registration(race, style, raw(row[4]), raw(row[5]));
        let encode = |v: f32| (v * 40. + 128.).round().clamp(0., 255.) as u8;
        result[i..i + 3].copy_from_slice(&[encode(x), encode(y), 255]);
    }
    let step = width / 512;
    let count = step * step;
    for (id, s) in result.chunks_exact_mut(4).enumerate() {
        let start = (id / 512 * width + id % 512) * step;
        let mut sum = 0;
        for u in 0..step {
            let at = start + u * width;
            sum += masks[at..at + step].iter().map(|v| v[3] as usize).sum::<usize>();
        }
        s[3] = ((sum + count / 2) / count) as u8;
    }
    result
}

// The orbital field is authored per face, including asymmetric sockets.
// Measure height from the actual upper and lower boundaries at each column.
// Keep this separate from the iris colour so the entire eye can close.
pub(crate) fn aperture(dst: &mut [u8], n: usize, race: u8, style: u8) {
    if n < 512 || dst.len() != 4 * n * n || race == 0 || race > 8 || style == 0 || style > 8 {
        return;
    }
    let word = |b: &[u8]| u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    let mut data = &include_bytes!("orbit.bin")[..];
    for _ in 0..(race as usize - 1) * 8 + style as usize - 1 {
        data = &data[4 + 8 * word(data)..];
    }
    let rows = &data[4..4 + 8 * word(data)];
    let mut lo = [255u8; 256];
    let mut hi = [0u8; 256];
    for row in rows.chunks_exact(8).filter(|r| r[6] == 255) {
        let k = row[4] as usize;
        for l in k.saturating_sub(4)..=(k + 4).min(255) {
            lo[l] = lo[l].min(row[5]);
            hi[l] = hi[l].max(row[5]);
        }
    }
    let scale = n / 512;
    let mut mask = vec![[0., 0., 0.]; 512 * 512];
    for row in rows.chunks_exact(8).filter(|r| r[6] == 255) {
        let id = word(row) & 0xfffff;
        let k = row[4] as usize;
        let span = (hi[k] as f32 - lo[k] as f32).max(6.);
        let v = ((row[5] as f32 - lo[k] as f32) / span).clamp(0., 1.);
        let r = ((k as f32 - 128.) / 38.).abs();
        let edge = ((word(row) >> 20) & 255) as f32 / 255.;
        let cover = if matches!(race, 5 | 6) {
            let t = (row[5] as f32 - 128.) / 38.;
            ease(1.01, 0.79, t.abs() + 0.172 * r * r) * ease(1.26, 1.005, r)
        } else {
            ease(0.001, 0.097, edge)
        };
        mask[id] = [v, cover, 1.];
    }
    for row in rows.chunks_exact(8).filter(|r| r[6] == 255) {
        let id = word(row) & 0xfffff;
        for b in 0..scale {
            for a in 0..scale {
                let x = id % 512;
                let y = id / 512;
                let at = 4 * ((y * scale + b) * n + x * scale + a);
                if dst[at] > 8 {
                    continue;
                }
                let mut sum = [0f32; 3];
                let u = (a as f32 + 0.5) / scale as f32 - 0.5;
                let v = (b as f32 + 0.5) / scale as f32 - 0.5;
                for j in 0..2 {
                    for i in 0..2 {
                        let xx = (x as i32 + i + u.floor() as i32).clamp(0, 511) as usize;
                        let yy = (y as i32 + j + v.floor() as i32).clamp(0, 511) as usize;
                        let wt = (1. - (x as f32 + u - xx as f32).abs()) * (1. - (y as f32 + v - yy as f32).abs());
                        for k in 0..3 {
                            sum[k] += wt * mask[yy * 512 + xx][k];
                        }
                    }
                }
                // At hair texels tip energy is bounded by strand coverage. The
                // disjoint interval G > 1.86 R carries the lid only. B stays iris
                // intensity, A stays player ink, including for the Galka atlas.
                let t = sum[0] / sum[2].max(0.001);
                let m = sum[1] / sum[2].max(0.001);
                dst[at] = (t * m * 127.).round() as u8;
                dst[at + 1] = (m * 255.).round() as u8;
            }
        }
    }
}

#[test]
fn all_eye_maps_are_bounded_and_recolorable() {
    let mut data = &include_bytes!("orbit.bin")[..];
    for race in 1..=8 {
        for style in 1..=8 {
            let size = MAP.iter().find(|v| v.0 == race * 10 + style).unwrap().1;
            assert!(supported(race, style, size, size));
            let count = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
            let (rows, next) = data[4..].split_at(count * 8);
            data = next;
            let mut globe = vec![false; 512 * 512];
            let mut previous = None;
            for row in rows.chunks_exact(8) {
                let id = u32::from_le_bytes(row[..4].try_into().unwrap()) & 0xfffff;
                assert!(id < 512 * 512 && previous.is_none_or(|p| id > p));
                globe[id as usize] = row[6] == 255;
                previous = Some(id);
            }
            let mut a = vec![132; size * size * 4];
            let mut b = a.clone();
            paint(&mut a, size, race, style, [160, 88, 38], true);
            paint(&mut b, size, race, style, [68, 101, 166], true);
            let mut changed = 0;
            for (i, (x, y)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
                assert_eq!(x[3], 132);
                if x != y {
                    changed += 1;
                    let uv = ((i / size) * 512 / size) * 512 + (i % size) * 512 / size;
                    assert!(globe[uv]);
                }
            }
            assert!(changed > 100);
        }
    }
    assert!(data.is_empty());
}
