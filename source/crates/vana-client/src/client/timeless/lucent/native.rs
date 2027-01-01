use super::{RaceFace, Settings};
pub(super) struct Patch {
    index: usize,
    layer: usize,
    base: [u8; 3],
    strength: f32,
    detail: [u8; 3],
    shade: f32,
}
fn ramp(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
// Distances in half-resolution atlas coordinates. Keep the source's light
// rim, diamond openings and studs separate from the recolorable pigment.
fn stroke(x: f32, y: f32, path: &[(f32, f32)]) -> f32 {
    path.windows(2)
        .map(|pair| {
            let (a, b) = pair[0];
            let (dx, dy) = (pair[1].0 - a, pair[1].1 - b);
            let t = (((x - a) * dx + (y - b) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
            (x - a - t * dx).hypot(y - b - t * dy)
        })
        .fold(f32::INFINITY, f32::min)
}
fn pigment(x: f32, y: f32, layer: usize) -> f32 {
    if layer == 1 {
        let x = if x > 490. { x - 512. } else { x };
        let d = stroke(
            x,
            y,
            &[
                (-13., 172.),
                (4., 155.),
                (20., 172.),
                (4., 190.),
                (20., 207.),
                (4., 225.),
                (-13., 207.),
                (4., 190.),
                (-13., 172.),
            ],
        );
        let stud = (x - 25.).hypot((y - 172.).abs().min((y - 207.).abs()));
        ramp((8. - d) / 4.) * ramp((stud - 2.) / 2.)
    } else {
        let d = stroke(
            x,
            y,
            &[
                (54., 290.),
                (86., 290.),
                (98., 301.),
                (114., 286.),
                (123., 286.),
                (138., 271.),
                (154., 289.),
                (138., 305.),
                (121., 289.),
            ],
        );
        let width = 6. - 3.8 * ramp((y - 294.) / 11.) * ramp((x - 114.) / 12.);
        ramp((width + 2. - d) / 4.) * ramp((x - 50.) / 3.)
    }
}
// Scalp and cheek islands in the local HD atlas. Keep the original as the
// default, including the exact texture of the original ink and all alpha.
pub(super) fn prepare(f: &RaceFace, w: u32, h: u32, tex: &[u8]) -> Vec<Patch> {
    let mut patches = Vec::new();
    if f.race != 1 || !matches!(f.style, 5 | 6) || w != 1024 || h != 1024 {
        return patches;
    }
    // Read a small neighborhood on the clean side of the paint boundary.
    let sample = |x: f32, y: f32| -> [f32; 3] {
        let mut rgb = [0.; 3];
        for d in -4..=4 {
            let a = ((x * 2.) as i32 + d).clamp(0, 1023) as usize;
            let offset = (a + (y * 2.) as usize * 1024) * 4;
            for c in 0..3 {
                rgb[c] += tex[offset + c] as f32 / 9.;
            }
        }
        rgb
    };
    // Clean control points on Hume M 5, away from ink and its compressed
    // outline. The brow, temple and rear have different warmth and falloff.
    let crown = sample(201., 96.);
    let front = sample(25., 206.);
    let side = sample(152., 164.);
    let rear = sample(446., 180.);
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] { std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t) };
    for iy in 0..700usize {
        for ix in 0..1024usize {
            let i = iy * 1024 + ix;
            let x = ix as f32 * 0.5;
            let y = iy as f32 * 0.5;
            let src = &tex[i * 4..i * 4 + 4];
            if src[3] < 77 {
                continue;
            }
            let (r, g, b) = (src[0] as f32, src[1] as f32, src[2] as f32);
            let (layer, skin, mask, ink) = if f.style == 5 {
                if y > 251. || x > 491. || x > 428. + 0.41 * y {
                    continue;
                }
                // Feather perpendicular to the clean skin band. The former
                // two straight cuts met in a visible step above the temple.
                let forehead = ramp((x - 96.) / 74.);
                let back = ramp((x - 320.) / 160.);
                let margin = (231. - 0.87 * x) * (1. - forehead) + 85. * forehead + 83. * back;
                let temple = ramp((x - 66.) / 117.) * (1. - ramp((x - 297.) / 76.));
                let margin = margin + 38. * temple;
                // Carry the gradient through the low-contrast colour bands
                // over the temple. Stop above the painted brow and socket.
                let stop = 251. - 62. * ramp(x / 77.) + 24. * ramp((x - 128.) / 98.) + 31. * temple;
                let width = (23. + 103. * ramp((x - 13.) / 139.) - 72. * back).min(stop - margin);
                let fade = (1. - ramp((y - margin) / width)) * ramp((491. - x) / 6.);
                if fade <= 0. {
                    continue;
                }
                let m = ramp((78. - (r - b)) / 60.);
                let base = mix(mix(front, side, ramp((x - 73.) / 121.)), rear, ramp((x - 225.) / 206.));
                let falloff = ramp((y - 79.) / (98. + 17. * back));
                let light = 1.7 * (1. - ramp(y / 112.))
                    + 0.9 * (0.066 * x + 0.12 * y).sin()
                    + 0.7 * (0.17 * x - 0.053 * y).cos();
                // Dither at the same scale as the untreated cheek to avoid
                // a smooth oval where the exposed scalp meets the temple.
                let seed = (i as u32).wrapping_mul(0x947a35f3);
                let grain = ((seed ^ (seed >> 13)).wrapping_mul(0x436941ad) >> 24) as f32 / 255.;
                let skin = mix(crown, base, falloff).map(|v| v + light + 2.75 * (grain - 0.5));
                (0, skin, fade, m)
            } else if x >= 33. && x < 181. && y >= 248. && y < 335. {
                // Follow the stripe and its pale border, dipping below the eye socket.
                let outer = ramp((x - 88.) / 41.);
                let upper = 270. - 17. * outer;
                let lower = 310. + 17. * ramp((x - 65.) / 65.);
                let m =
                    ramp((x - 33.) / 11.) * ramp((179. - x) / 12.) * ramp((y - upper) / 8.) * ramp((lower - y) / 9.);
                let u = sample(x, upper);
                let v = sample(x, lower);
                let t = ((y - upper) / (lower - upper)).clamp(0., 1.);
                let upper_weight = (1. - t) * (1. - 0.71 * ramp(t / 0.36));
                let cheek = std::array::from_fn(|c| u[c] * upper_weight + v[c] * (1. - upper_weight));
                (2, cheek, m, 0.)
            } else if (x < 36. || x > 494.) && y >= 158. && y < 250. {
                let dx = x.min(512. - x);
                let m = ramp((36. - dx) / 5.) * ramp((y - 156.) / 5.) * ramp((250. - y) / 10.);
                let light = 0.78 + 0.21 * ramp((y - 158.) / 12.)
                    - 0.27 * ramp((y - 191.) / 44.)
                    - 0.1 * ramp((dx - 10.) / 21.) * ramp((y - 199.) / 32.);
                (
                    1,
                    {
                        let flank = sample(35., y.clamp(161., 210.));
                        let blend = 0.56 * ramp((y - 159.) / 10.) * (1. - ramp((y - 200.) / 22.));
                        std::array::from_fn(|c| [183., 126., 91.][c] * light * (1. - blend) + flank[c] * blend)
                    },
                    m,
                    0.,
                )
            } else {
                continue;
            };
            if mask < 0.001 {
                continue;
            }
            let grain = (((i as u32).wrapping_mul(2654435761) >> 24) as f32 / 255. - 0.5) * 2.;
            let base = std::array::from_fn(|k| (src[k] as f32 * (1. - mask) + (skin[k] + grain) * mask).round() as u8);
            let mut detail = base;
            let mut shade = 1.;
            let mut strength = ink * mask;
            if layer != 0 {
                let coverage = pigment(x, y, layer);
                // Red paint has a smaller green-blue gap than bare skin.
                // Use it only near the traced motif to avoid tinting shadows.
                let red = ramp((26. - (g - b)) / 18.) * ramp((r - g - 29.) / 25.);
                strength = mask * coverage * (0.72 + 0.28 * red);
                shade = (0.80 + (g - 32.) * 0.006).clamp(0.77, 1.18);
                detail =
                    std::array::from_fn(|c| (base[c] as f32 + (src[c] as f32 - base[c] as f32) * mask).round() as u8);
            }
            patches.push(Patch { index: i, layer, base, strength, detail, shade });
        }
    }
    patches
}
pub(super) fn apply(patches: &[Patch], s: &Settings, out: &mut [u8]) {
    if s.native_ink == [0; 3] {
        return;
    }
    for patch in patches {
        let k = patch.layer;
        let mode = s.native_ink[k];
        if mode == 0 {
            continue;
        }
        let weight = selected_pigment(s, k);
        for channel in 0..3 {
            let clean = patch.base[channel] as f32;
            let source = patch.detail[channel] as f32;
            let dye = source + ((s.mark_colour[channel] as f32 * patch.shade).min(255.) - source) * patch.strength;
            out[patch.index * 4 + channel] = (clean + (dye - clean) * weight).round() as u8;
        }
    }
}

// The HD skin repair uses mode 1 to remove embedded paint. Only mode 2
// carries an enabled pigment. Emission and the colour pass must agree.
fn selected_pigment(s: &Settings, layer: usize) -> f32 {
    if s.native_ink[layer] == 2 { s.mark_strength.clamp(0., 1.) } else { 0. }
}

pub(super) fn ink_light(patches: &[Patch], s: &Settings, energy: &mut [u8]) {
    for p in patches {
        let gain = selected_pigment(s, p.layer);
        if gain > 0. {
            energy[4 * p.index + 3] = (255. * gain * p.strength).round() as u8;
        }
    }
}
