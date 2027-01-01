//! A private uniform fitting. Use the local garment's UVs and weave a new
//! surface in memory. Neither the installed equipment nor the guest's mesh
//! is a target. Six thread repeats fit one of the older brocade panels.
use super::*;
use dat::{character::Character, zone::Texture};
use glam::Vec4;
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0., 1.);
    k * k * (3. - 2. * k)
}
fn colour(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
fn noise(x: u32, y: u32) -> f32 {
    let mut n = x.wrapping_mul(2654435761) ^ y.wrapping_mul(747796405);
    n = (n ^ (n >> 16)).wrapping_mul(2246822519);
    ((n ^ (n >> 13)) & 4095) as f32 / 4095.
}
fn curve(x: Vec4, a: Vec4, b: Vec4, c: Vec4, t: f32) -> Vec4 {
    a + 0.5 * t * ((b - x) + t * ((2. * x - 5. * a + 4. * b - c) + t * (3. * (a - b) + c - x)))
}
#[derive(Clone, Copy)]
struct Weave {
    face: Vec3,
    lining: Vec3,
    cord: Vec3,
    pearl: Vec3,
}
impl Weave {
    fn dye(i: usize) -> Self {
        let (a, b, c, d) = match i {
            1 => (0x21747c, 0x152c47, 0xbb8343, 0xcac4a9), // weathered harbour teal
            2 => (0x293b79, 0x151935, 0xc28c48, 0xc1cce2), // violet blue of the vault
            3 => (0x304779, 0x242541, 0xbe8841, 0xe3d2b1),
            4 => (0x376460, 0x203335, 0xac6738, 0xc49967),
            5 => (0x387f67, 0x223f48, 0xb68655, 0xe3baae),
            6 => (0x7a3249, 0x301e34, 0xb27f49, 0xe0c9ac),
            7 => (0x6e2638, 0x202238, 0xb87c48, 0xcbb898),
            8 => (0x254f53, 0x172c39, 0x987c54, 0xc0c4c7),
            _ => (0x465e83, 0x252745, 0xbc9050, 0xdbcbb6),
        };
        Self { face: colour(a), lining: colour(b), cord: colour(c), pearl: colour(d) }
    }
}
// A twin bell, a suspended crystal and two couched threads. All distances
// are in the unscaled atlas so the lines follow the original seam exactly.
fn figure(dx: f32, dy: f32) -> f32 {
    let x = dx.abs();
    let y = dy.abs();
    let cup = (x - 0.079 - 0.369 * y - 0.91 * y * y).abs();
    let foot = (y - 0.759).abs() + 1.6 * (x - 0.809).max(0.);
    let gem = (x * 1.2 + (y - 0.468).abs() - 0.198).abs();
    1. - ease(0.022, 0.095, foot.min(gem).min(cup + 2. * (y - 0.73).max(0.)))
}
fn panel(x: f32, y: f32, x0: f32, y0: f32, w: f32, h: f32, n: f32) -> (f32, f32) {
    let q = x - x0;
    let r = y - y0;
    let edge = q.min(w - q).min(r.min(h - r));
    if edge < 0.0 {
        return (0., 0.);
    }
    let cord = (edge - 1.23).abs().min((edge - 2.53).abs() * 1.85);
    let line = 1. - ease(0.107, 0.41, cord);
    let pitch = (w - 5.) / n;
    let local = ((q - 2.5) / pitch).fract() - 0.5;
    let size = (pitch * 0.49).min((h - 5.) * 0.48);
    let mark = figure(local * pitch / size, (r - 0.5 * h) / size) * ease(2.53, 2.93, edge);
    (line, mark)
}
fn reweave(tex: &mut Texture, role: usize, slot: usize, sw: Weave) {
    let scale = if slot == 1 { 8 } else { 5 };
    let (w, h) = (tex.width, tex.height);
    let swatch: Vec<_> = tex
        .rgba()
        .chunks_exact(4)
        .map(|p| Vec4::new(p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32) / 255.)
        .collect();
    let at = |x: i32, y: i32| swatch[(y.clamp(0, h as i32 - 1) * w as i32 + x.clamp(0, w as i32 - 1)) as usize];
    let (ww, hh) = (w * scale, h * scale);
    let mut result = vec![0u8; ww as usize * hh as usize * 4];
    let cs = 1. / scale as f32;
    for j in 0..hh {
        let y = (j as f32 + 0.5) * cs;
        let ay = (y - 0.5).floor() as i32;
        let fy = y - 0.5 - ay as f32;
        let column = |x| curve(at(x, ay - 1), at(x, ay), at(x, ay + 1), at(x, ay + 2), fy);
        let cols: Vec<_> = (-2..w as i32 + 2).map(column).collect();
        for i in 0..ww {
            let x = (i as f32 + 0.5) * cs;
            let ax = (x - 0.5).floor() as i32;
            let fx = x - 0.5 - ax as f32;
            let k = (ax + 1) as usize;
            let raw = curve(cols[k], cols[k + 1], cols[k + 2], cols[k + 3], fx).clamp(Vec4::ZERO, Vec4::ONE);
            let old = raw.truncate();
            let l = old.dot(vec3(0.299, 0.587, 0.114));
            let red = old.x - old.y;
            let sepia = old.x - old.z;
            let jade = old.y - old.x;
            let neutral = 1. - ease(0.06, 0.129, sepia.abs());
            let rim = ease(0.126, 0.266, sepia) * ease(0.27, 0.449, l);
            let d = sw
                .lining
                .lerp(sw.face, (0.158 + 0.49 * ease(0.081, 0.291, l) + 0.286 * ease(0.031, 0.123, sepia)).min(1.));
            let mut dye = d;
            let mut metal = rim;
            let mut ivory = neutral * ease(0.31, 0.527, l);
            let mut stitch = 0.;
            let mut seal = 0.;
            if slot == 1 {
                match role {
                    1 | 8 | 9 => {
                        let inset = if role == 8 { ease(0.021, 0.086, jade) } else { ease(0.015, 0.089, sepia) };
                        dye = sw.lining.lerp(sw.face, 0.294 + 0.706 * inset);
                        ivory = ivory.max(ease(0.337, 0.511, l) * 0.714);
                        metal *= 1. - ivory;
                        if role != 8 && (15.1..106.).contains(&x) && (83.6..155.4).contains(&y) {
                            let col = (x - 15.1) / 18.13;
                            let edge = (col.fract() - 0.5).abs();
                            let band = (y - 141.45).abs();
                            stitch = (1. - ease(0.009, 0.025, (edge - 0.374).abs())) * (0.63 + 0.37 * (y * 5.71).cos())
                                + (1. - ease(0.13, 0.41, (band - 7.53).abs())) * 0.91;
                            seal = figure((col.fract() - 0.5) * 3.14, (y - 141.45) / 7.62);
                        }
                    }
                    2 => {
                        // A tall folded collar, doublet, skirt, sleeve cuff.
                        dye = sw.lining.lerp(sw.face, ease(0.063, 0.19, red) * 0.989);
                        metal = ease(0.089, 0.223, sepia) * ease(0.27, 0.428, l) * (1. - ease(0.139, 0.242, red));
                        if y < 63.6 && x < 85. {
                            dye = sw.lining;
                        } else if y >= 129. && y < 165. && x > 43. {
                            (stitch, seal) = panel(x, y, 43.1, 129.3, 83.5, 35.6, 5.);
                        } else if (23.7..68.4).contains(&x) && y >= 173. && y < 246. {
                            let edge = (x - 24.4).min(67.71 - x);
                            stitch = 1. - ease(0.133, 0.41, (edge - 1.66).abs());
                            seal = figure((x - 45.99) / 6.1, (y - 231.) / 8.31);
                        }
                    }
                    3 | 5 => {
                        let insert = ease(0.048, 0.107, red);
                        dye = sw.lining.lerp(sw.face, 0.55 + 0.45 * insert);
                        ivory = ivory.max(ease(0.338, 0.58, l) * (1. - insert));
                        metal *= 1. - 0.56 * ivory;
                        if x < 32. && y > 78. && y < 118. {
                            (stitch, seal) = panel(x, y, 0., 78., 30., 40., 1.);
                        }
                    }
                    4 => {
                        let scales = ease(0.026, 0.102, sepia);
                        dye = sw.lining.lerp(sw.face, 0.81 - 0.696 * scales);
                        metal = (0.583 * scales + rim * 0.416).min(1.);
                        stitch = (1. - ease(0.131, 0.294, (x - 0.98).abs())) * scales;
                    }
                    6 | 7 => {
                        dye = sw.lining.lerp(sw.face, ease(0.036, 0.13, red));
                        metal *= 1. - ease(0.15, 0.208, red);
                        ivory = ivory.max(neutral * ease(0.215, 0.371, l));
                        if role == 7 && y > 86. && y < 155. && x > 38. && x < 105. {
                            let hem = (y - 144.31).abs();
                            stitch = 1. - ease(0.077, 0.37, (hem - 4.1).abs());
                            seal = figure((x - 69.16) / 5.7, (y - 120.) / 8.11);
                        }
                    }
                    _ => {}
                }
            } else {
                dye = sw.lining.lerp(d, 0.46);
                if slot == 2 {
                    ivory = ivory.max(ease(0.288, 0.441, l) * 0.67);
                }
            }
            let linen = 0.5 + 0.5 * ((x + y) * 8.11).cos();
            let nap = (noise(i, j) - 0.5) * 0.123 + 0.043 * linen + 0.026 * ((x - y) * 13.1).sin();
            let half_x = ((x + 0.019 * y) / 7.16).fract() - 0.5;
            let half_y = (y / 11.74).fract() - 0.5;
            let jacquard = 1. - ease(0.011, 0.067, (half_x.abs() + half_y.abs() - 0.449).abs());
            let patina = 0.944 + 0.081 * noise(i / 9, j / 7);
            let cloth = dye * (l * 2.221 + 0.021) * (0.974 + nap + 0.19 * jacquard);
            let filigree = sw.cord * (l * 1.84 + 0.077) * (patina + nap);
            let edge = (metal * (1. - ivory * 0.92)).clamp(0., 1.);
            let frost = sw.pearl * (l * 1.347 + 0.022) * (0.939 + nap);
            let mut out = cloth.lerp(filigree, edge).lerp(frost, ivory);
            out = out.lerp(old * vec3(0.84, 0.876, 0.94), 0.136);
            let ink = sw.cord * (0.616 + 0.187 * linen + 0.121 * patina);
            let brocade = sw.pearl * (0.483 + 0.12 * linen);
            out = out.lerp(ink, stitch.min(1.) * 0.834).lerp(brocade, seal * 0.859);
            // Nara's shoulder caps, chest insert, gloves and stocking panels
            // follow the actual pattern pieces. A colour threshold alone cuts
            // holes in the softly shaded skin and turns the highlights brass.
            if role == 6 {
                let uncovered = match slot {
                    1 => y > 173.1 && y < 227. && x < 71.,
                    3 => y >= 58. && y <= 107.1,
                    _ => false,
                };
                if slot == 1 && x < 17.6 && (52.0..129.0).contains(&y) {
                    let z = (x - 5.263).abs();
                    let r = ((y + 1.49) / 9.06).fract();
                    let band = ((r - 0.5).abs() - z * 0.086).abs();
                    let lace = 1. - ease(0.024, 0.074, band);
                    let hue = sw.lining.lerp(sw.face, 0.272) * (0.763 + nap + 0.118 * jacquard);
                    out = hue.lerp(sw.cord * (0.783 + 0.111 * linen), lace * (1. - ease(4.617, 5.1, z)));
                }
                if uncovered {
                    // These atlas islands are skin. Match the cheek's cooler
                    // midtone and shadow floor even below the sleeve.
                    let v = (l * 0.793 + 0.143).clamp(0.154, 0.772);
                    out = vec3(v * 0.987, v * 0.992, v * 1.078);
                }
                if slot == 2 {
                    out = sw.lining.lerp(sw.face, 0.373) * (l * 1.738 + 0.041) * (0.949 + nap);
                }
            }
            if role == 7 && slot == 3 {
                out = if y < 14.7 && l > 0.42 {
                    sw.cord * (0.119 + 0.729 * l)
                } else {
                    sw.lining * (l * 1.648 + 0.302) * (0.983 + nap)
                };
            }
            if role == 2 && slot == 1 && y <= 63.9 && x < 85.1 {
                // Two halves of the turned collar. Float a fine continuous
                // chain over a lapis silk ground, with small seed pearls.
                let z = (y - 0.248).rem_euclid(32.);
                let u = x - 2.04;
                let a = z.min(31.14 - z);
                let end = u.min(78.52 - u);
                let d = a.min(end);
                let border = (d - 1.642).abs().min((d - 4.027).abs() * 1.613);
                let braid = 1. - ease(0.077, 0.352, border);
                let k = (u + 3.).rem_euclid(10.) - 5.;
                let seed = 1. - ease(0.24, 0.69, k.hypot(a - 2.84));
                let pick = (z - 15.7) / 9.87;
                let repeat = (x / 12.683).fract() - 0.5;
                let rhombus = repeat.abs() * 2. + pick.abs();
                let leaf = (1. - ease(0.012, 0.061, (rhombus - 0.937).abs())) * ease(4.1, 5.56, d);
                let drop = 1. - ease(0.0, 0.28, rhombus);
                let body = sw.lining.lerp(sw.face, 0.531)
                    * (0.84 + 0.079 * linen + nap + 0.165 * jacquard + 0.077 * (x * 0.27).sin());
                let wire = sw.cord * (0.707 + nap + 0.081 * linen);
                out = body.lerp(wire, braid.max(leaf * 0.727));
                out = out.lerp(sw.pearl * (0.669 + nap), seed.max(drop * 0.812));
            }
            // The yokes on the quay, garden and stair use the same cut.
            // Follow the collar's V on each half, inlaid with twin lines
            // and a braided running stitch. No redrawing on player coats.
            if matches!(role, 1 | 8 | 9) && slot == 1 && y < 42. && x < 109. {
                let a = (x - 63.13).abs();
                let r = (y - 11.34 - 0.324 * a).abs();
                let fall = 1. - ease(29., 41., y);
                let fade = ease(0.745, 4.13, a) * fall;
                let diamond = 1. - ease(0.089, 0.65, (a * 0.831 + (y - 9.85).abs() - 9.763).abs());
                let border = 1. - ease(0.127, 0.526, (r - 4.91).abs());
                let edge = 1. - ease(0.047, 0.33, (r - 2.991).abs());
                let stitch = (1. - ease(0.095, 0.357, (r - 1.424).abs())) * ease(-0.63, 0.04, (x * 3.1).sin());
                let emboss = (border * 0.871).max(edge * 0.67).max(diamond).max(stitch * 0.679);
                let silk = sw.face.lerp(sw.lining, 0.371) * (0.739 + nap + 0.144 * jacquard + 0.318 * l);
                out = out.lerp(silk.lerp(sw.cord * (0.682 + nap), emboss), fade * 0.867);
            }
            if role == 2 && slot == 1 {
                if y >= 168.1 && y <= 190.31 && x >= 71.6 && x < 104.3 {
                    let p = (x - 72.12).min(104.1 - x);
                    let r = (y - 169.).min(187. - y);
                    let border = (r.min(p) - 1.526).abs();
                    let band = 1. - ease(0.203, 0.55, border);
                    let bell = figure((x - 81.973) / 4.792, (y - 177.967) / 6.07);
                    out = (sw.face * (0.577 + 0.121 * linen + nap + 0.081 * jacquard))
                        .lerp(sw.cord * (0.723 + nap), band)
                        .lerp(sw.pearl * (0.649 + nap), bell * 0.82);
                }
                if x < 76.84 && y >= 64. && y < 98. {
                    let q = (x - 42.2) / 16.992;
                    let dist = (q * q * 0.983 + ((y - 69.26) / 9.214).powi(2)).sqrt();
                    let k = ease(0.141, 2.72, (y - 63.32).min(98. - y)) * (1. - ease(66.3, 76.84, x));
                    let ribbon = sw.face * (0.58 + 0.196 * linen + 0.149 * jacquard + nap + 0.09 * (x * 0.309).cos());
                    let run = (x - 42.2) * 0.091;
                    let b = 76.82 + 2.16 * run.cos();
                    let thread = ((y - b).abs() - 2.19).abs();
                    let gold = (1. - ease(0.044, 0.323, thread)) * ease(0.174, 0.47, q.abs());
                    let grain = (1. - ease(0.139, 0.74, ((x + 1.21).rem_euclid(3.15) - 1.567).hypot(y - b)))
                        * ease(0.17, 0.57, q.abs());
                    let cord = (1. - ease(0.008, 0.051, (dist - 1.).abs())) * 0.836;
                    out = out.lerp(
                        ribbon.lerp(sw.cord * (0.684 + 0.063 * linen), gold.max(cord)).lerp(sw.pearl * 0.707, grain),
                        k,
                    );
                }
            }
            if slot == 2 && matches!(role, 1 | 2 | 4 | 7 | 8 | 9) {
                let mid = if role == 2 { 0.185 } else { 0.087 };
                out = out + sw.pearl * mid * ease(0.079, 0.432, l);
            }
            let bytes = (out.extend(raw.w) * 255.).round().to_array().map(|v| v.clamp(0., 255.) as u8);
            let base = ((j * ww + i) * 4) as usize;
            result[base..base + 4].copy_from_slice(&bytes);
        }
    }
    *tex = Texture::new(format!("Lucent/{slot}"), 0, ww, hh, result);
}
pub fn tailor(ch: &mut Character, role: usize) {
    let face = &ch.face_texture;
    let sw = Weave::dye(role);
    let mut changes = Vec::new();
    // No accessory or face is classified by its colour. Only the four
    // body equipment atlases loaded for this particular resident are dyed.
    // Called on the character worker. Do not fan out four simultaneous
    // atlas jobs for every new resident while the new map streams in.
    {
        for (slot, tex) in ch.textures.iter_mut().enumerate() {
            if slot == 0 || slot > 4 || Some(&tex.name) == face.as_ref() {
                continue;
            }
            changes.push((tex.name.clone(), format!("Lucent/{slot}")));
            reweave(tex, role, slot, sw);
        }
    }
    for part in &mut ch.parts {
        for group in &mut part.groups {
            if let Some((_, renamed)) = changes.iter().find(|(old, _)| *old == group.texture) {
                group.texture = renamed.clone();
            }
        }
    }
}
