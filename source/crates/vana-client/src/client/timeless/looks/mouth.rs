//! HD mouth pigment, following the model's own upper and lower contours.
use super::{smoothstep, RaceFace};

pub(super) struct Lip {
    index: usize,
    amount: f32,
    value: f32,
    sheen: f32,
}

fn luma(p: &[u8]) -> f32 {
    0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32
}

pub(super) fn prepare(f: &RaceFace, w: usize, tex: &mut [u8], mask: &mut [[u8; 4]]) -> Vec<Lip> {
    let mut result = Vec::new();
    if !matches!(w, 1024 | 2048) || mask.len() != w * w || tex.len() != 4 * w * w {
        return result;
    }
    interior(f, w, tex, mask);
    if !f.has.lips || !matches!(f.race, 1..=4 | 7) {
        return result;
    }
    // A single half-face is mirrored on most heads. Two-sided atlases
    // have a second independent lip island at the 1024-pixel boundary.
    let median = f.med[2].max(40.);
    let reference = mask.iter().map(|m| m[3]).collect::<Vec<_>>();
    for base in (0..w).step_by(1024) {
        let idx = |x: usize, y: usize| y * w + base + x;
        let mut bounds = Vec::new();
        for x in 0..219 {
            let mut top = 940usize;
            let mut bottom = 0;
            for y in 664..930 {
                if reference[idx(x, y)] > 92 {
                    top = top.min(y);
                    bottom = y;
                }
            }
            bounds.push((top, bottom));
        }
        let Some(end) = (0..211).rfind(|&i| bounds[i].1 > bounds[i].0 + 3 && bounds[i + 1].1 > 0)
        else {
            continue;
        };
        if end < 68 {
            continue;
        }
        let edge = |x: usize| -> Option<(f32, f32)> {
            let (mut sum, mut hi, mut lo) = (0., 0., 0.);
            for j in x.saturating_sub(9)..=(x + 9).min(end + 1) {
                let (u, v) = bounds[j];
                if v <= u + 1 {
                    continue;
                }
                let weight = (10 - x.abs_diff(j)) as f32;
                sum += weight;
                hi += u as f32 * weight;
                lo += v as f32 * weight;
            }
            if sum > 0. {
                Some((hi / sum, lo / sum))
            } else {
                None
            }
        };
        for x in 0..=end + 5 {
            let Some((hi, lo)) = edge(x) else { continue };
            let depth = lo - hi;
            if !(3.0..=107.).contains(&depth) {
                continue;
            }
            let side = x as f32 / end as f32;
            let taper = 1. - smoothstep(0.87, 1.03, side);
            let length = (depth * 0.145).clamp(2.4, 6.);
            let weight = if matches!(f.race, 1 | 3) { 0.84 } else { 0.90 };
            for y in hi as usize - 7..=lo as usize + 7 {
                let i = idx(x, y);
                let m = mask[i];
                if m[0] > 55 || m[2] > 0 || tex[i * 4 + 3] < 77 {
                    continue;
                }
                if matches!((f.race, f.style), (1, 7) | (3, 8)) {
                    // Hold the pigment clear of the moustache filter footprint.
                    // The centre of Hume M 7's lower lip touches the beard
                    // in the next mip level. Reserve the wider filter footprint
                    // only along this boundary, keeping the upper lip intact.
                    let lower = if f.race == 1 && x < 49 { 12 } else { 3 };
                    if [-3isize, 0, 3, lower / 2, lower].iter().any(|dy| {
                        let row = (y as isize + dy) as usize;
                        [x.saturating_sub(3), x, x + 3]
                            .iter()
                            .any(|&col| mask[idx(col, row)][0] > 24)
                    }) {
                        continue;
                    }
                }
                let u = y as f32;
                let v = ((u - hi) / depth).clamp(0., 1.);
                let outline = smoothstep(-length, length + 0.5, (u - hi).min(lo - u));
                let amt = taper * outline;
                if amt < 0.005 {
                    continue;
                }
                let sample = |j: usize| luma(&tex[j * 4..j * 4 + 3]);
                let l = sample(i);
                let across = (sample(idx(x.saturating_sub(4), y)) + sample(idx(x + 4, y))) * 0.5;
                let vertical = (sample(i - 2 * w) + sample(i + 2 * w)) * 0.5;
                let local = 0.46 * l + 0.34 * across + 0.20 * vertical;
                let source = (local / median).clamp(0., 1.8);
                // Leave the native mouth opening and corners dark. Roll the
                // lower plane through a soft highlight without clipping it.
                let seam = 1. - smoothstep(0.33, 0.73, source);
                let lower = smoothstep(0.37, 0.65, v);
                let roll = 1. - smoothstep(0., 0.34, (v - 0.715).abs());
                let centre = 1. - smoothstep(0.23, 1.0, side);
                let ridges = (x as f32 * 0.84 + 0.98 * v).sin() * 0.011
                    + (x as f32 * 0.425 - 2.7 * v).cos() * 0.012;
                let value = 0.782
                    + lower * 0.111
                    + (source - 0.92) * 0.345
                    + roll * centre * 0.078
                    + ridges * centre
                    - 0.15 * side.powi(3);
                let coverage = amt * weight * (1. - 0.87 * seam);
                if coverage < 0.005 {
                    continue;
                }
                result.push(Lip {
                    index: i,
                    amount: coverage,
                    value: value.clamp(0.26, 1.16),
                    sheen: centre * roll * (0.047 + 0.028 * (source - 0.90).clamp(0., 0.8)),
                });
                mask[i][3] = (coverage * 255.).round() as u8;
            }
            // Control the dark compression steps below the lower lip.
            // Sample clean chin skin on that side and retain contact shade.
            if matches!((f.race, f.style), (1, 7) | (3, 8)) {
                continue;
            }
            let clean = lo as usize + 54;
            let good = |j: usize| {
                mask[j][0] < 24 && mask[j][2] == 0 && reference[j] < 8 && tex[4 * j + 3] >= 230
            };
            let donors = [
                idx(x, clean),
                idx(x.saturating_sub(11), clean - 3),
                idx(x + 11, clean + 3),
            ];
            let donors = if donors.iter().copied().all(good) {
                donors
            } else {
                // Hume 5's chin beard starts immediately below its lip.
                // Read the uncovered skin just to the side of the tuft.
                let lateral = idx(x + 87, lo as usize + 28);
                [lateral, lateral - 7, lateral + 7]
            };
            if !donors.iter().copied().all(good) {
                continue;
            }
            let shade: [f32; 3] = std::array::from_fn(|k| {
                donors.iter().map(|j| tex[4 * j + k] as f32).sum::<f32>() / 3.
            });
            let light = shade[1];
            for delta in 1..49usize {
                let i = idx(x, lo as usize + delta);
                if mask[i][0] >= 24 || mask[i][2] != 0 || reference[i] >= 15 || tex[4 * i + 3] < 230
                {
                    continue;
                }
                let shade_mask =
                    smoothstep(0., 12., delta as f32) * (1. - smoothstep(22., 49., delta as f32));
                let contrast = smoothstep(5., 34., light - tex[4 * i + 1] as f32);
                let mix = 0.78 * taper * shade_mask * contrast;
                for k in 0..3 {
                    let src = tex[i * 4 + k] as f32;
                    tex[i * 4 + k] = (src + (shade[k] * 0.94 - src) * mix).round() as u8;
                }
            }
        }
    }
    result
}

pub(super) fn paint(lips: &[Lip], out: &mut [u8], pigment: [f32; 3]) {
    for lip in lips {
        for k in 0..3 {
            let i = lip.index * 4 + k;
            let old = out[i] as f32;
            let target = (pigment[k] * lip.value + lip.sheen).min(1.) * 255.;
            out[i] = (old + (target - old) * lip.amount).round() as u8;
        }
    }
}

// The recessed surfaces sit on a separate UV island from the outer lips.
// Bright pixels there can become a broken white line even with a closed
// mouth. Compress only the highlights inside those triangles. Keep the
// shaded gum colours, alpha, natural seam and lip tint independent.
fn interior(f: &RaceFace, w: usize, tex: &mut [u8], mask: &[[u8; 4]]) {
    let triangles = super::inner_uv::patches(f.race, f.style, w);
    if triangles.is_empty() {
        return;
    }
    let mut indices = Vec::new();
    for corners in triangles {
        let [[ax, ay], [bx, by], [cx, cy]] = corners.map(|v| v.map(|x| i32::from(x) * 4));
        let det = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        if det == 0 {
            continue;
        }
        let left = ax.min(bx).min(cx) / 2;
        let top = ay.min(by).min(cy) / 2;
        for y in top..ay.max(by).max(cy) / 2 {
            for x in left..ax.max(bx).max(cx) / 2 {
                let (px, py) = (2 * x + 1 - ax, 2 * y + 1 - ay);
                let u = px * (cy - ay) - py * (cx - ax);
                let v = py * (bx - ax) - px * (by - ay);
                let inside = if det > 0 {
                    u >= 0 && v >= 0 && u + v <= det
                } else {
                    u <= 0 && v <= 0 && u + v >= det
                };
                if !inside {
                    continue;
                }
                // The last row on Hume M8 also belongs to the chin.
                if f.race == 1 && f.style == 8 && y >= 623 {
                    continue;
                }
                let i = y as usize * w + x as usize;
                if mask[i][0] < 12 && mask[i][2] == 0 && mask[i][3] == 0 && tex[4 * i + 3] > 200 {
                    indices.push(i);
                }
            }
        }
    }
    indices.sort_unstable();
    indices.dedup();
    for i in indices {
        let px = &mut tex[4 * i..4 * i + 3];
        let l = luma(px);
        let knee = if f.race == 8 { 37. } else { 29. };
        let excess = (l - knee).max(0.);
        let gain = 1. - 0.86 * excess / (32. + excess);
        for v in px {
            *v = (*v as f32 * gain).round() as u8;
        }
    }
}
