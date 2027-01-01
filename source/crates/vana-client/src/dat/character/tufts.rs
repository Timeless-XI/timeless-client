//! A lock is a curved strip with four cross sections in the local frame
//! of bone 40. Its root sits on one specific face triangle. Carry that
//! triangle's weights, lighting, dye and visibility slot through the strip.
use super::{Character, Corner, Influence, MeshPart, pose};
use glam::Vec3;

const SIZE: usize = 64;
fn word(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[2 * i], b[2 * i + 1]])
}
fn layer(data: &[u8], i: usize) -> &[u8] {
    let start = u32::from_le_bytes(data[4 * i..4 * i + 4].try_into().unwrap()) as usize;
    let end = u32::from_le_bytes(data[4 * i + 4..4 * i + 8].try_into().unwrap()) as usize;
    &data[start..end]
}

pub(super) fn attach(ch: &Character, parts: &mut [MeshPart], style: usize, texture: &str) {
    if style >= 8 || ch.skeleton.bones.len() <= 44 || parts.len() != 2 {
        return;
    }
    let data: &[u8] = include_bytes!("galka_tufts.bin");
    let rest = pose(&ch.skeleton, &[]);
    let head = rest[40];
    for part in parts {
        if part.sim.is_some() {
            continue;
        }
        let rows = layer(data, 2 * style + usize::from(part.mirrored));
        let count = part.vertices.len();
        if count + rows.len() / SIZE * 8 > u16::MAX as usize {
            continue;
        }
        let mut source = std::collections::HashMap::new();
        for (gi, g) in part.groups.iter().enumerate() {
            if g.texture != texture {
                continue;
            }
            for t in &g.triangles {
                let mut key = t.map(|c| c.vertex);
                key.sort_unstable();
                source.insert(key, gi);
            }
        }
        // Tuck only the existing projecting corners of the HD coat.
        // Model indices can be shared by variants, so confirm both the
        // material and the rest position before changing a vertex.
        // Keep the collar seam fixed. Attached strips inherit the new roots.
        let contours: &[(u16, [f32; 3], [f32; 3])] = match style {
            0 => &[(84, [-71., -139., 74.], [6., 1., -3.])],
            1 => &[
                (71, [23., 155., 0.], [2., -20., 0.]),
                (72, [23., 155., 0.], [2., -20., 0.]),
                (73, [46., 131., 42.], [0., -4., 0.]),
            ],
            2 => &[(109, [-6., 97., 161.], [8., 2., -12.])],
            4 => &[
                (126, [-42., 31., 153.], [14., 7., -21.]),
                (124, [10., 107., 155.], [2., 0., -6.]),
            ],
            5 => &[
                (78, [-36., 130., 124.], [7., 1., -9.]),
                (130, [-38., 59., 155.], [15., 5., -21.]),
            ],
            _ => &[],
        };
        let mirror = Vec3::new(1., 1., if part.mirrored { 1. } else { -1. });
        for &(id, target, delta) in contours {
            if !source.keys().any(|tri| tri.contains(&id)) {
                continue;
            }
            let Some(vertex) = part.vertices.get_mut(id as usize) else {
                continue;
            };
            let pos = vertex.iter().fold(Vec3::ZERO, |p, inf| {
                let xf = rest[inf.bone];
                p + xf.q * (xf.s * inf.pos) + xf.t * inf.weight
            });
            let local = head.q.conjugate() * (pos - head.t) / head.s.max(Vec3::splat(1e-5));
            if (local * 1000. - Vec3::from_array(target) * mirror).length() > 8. {
                continue;
            }
            let shift = head.q * (head.s * Vec3::from_array(delta) * mirror * 0.001);
            for inf in vertex {
                let xf = rest[inf.bone];
                inf.pos += xf.q.conjugate() * shift * inf.weight / xf.s.max(Vec3::splat(1e-5));
            }
        }
        for row in rows.chunks_exact(SIZE) {
            let ids = [word(row, 0), word(row, 1), word(row, 2)];
            let mut key = ids;
            key.sort_unstable();
            let Some(&gi) = source.get(&key) else {
                continue;
            };
            if key[2] as usize >= count {
                continue;
            }
            let a = word(row, 3) as f32 / 65535.;
            let b = word(row, 4) as f32 / 65535.;
            let mut anchor = Vec3::ZERO;
            let mut normal = Vec3::ZERO;
            let mut blend: Vec<(usize, f32)> = Vec::with_capacity(4);
            for (id, k) in ids.into_iter().zip([a, b, 1. - a - b]) {
                for inf in &part.vertices[id as usize] {
                    let Some(bone) = rest.get(inf.bone) else {
                        continue;
                    };
                    anchor += (bone.q * (bone.s * inf.pos) + bone.t * inf.weight) * k;
                    normal += (bone.q * inf.normal) * k;
                    if let Some(w) = blend.iter_mut().find(|v| v.0 == inf.bone) {
                        w.1 += inf.weight * k;
                    } else {
                        blend.push((inf.bone, inf.weight * k));
                    }
                }
            }
            blend.sort_by(|a, b| b.1.total_cmp(&a.1));
            blend.truncate(2);
            blend.retain(|v| v.1 > 0.001);
            let total = blend.iter().map(|v| v.1).sum::<f32>();
            if total < 0.5 {
                continue;
            }
            let n = normal.normalize_or_zero();
            // Preserve the retail taper. The wide fan on 1 splits into
            // side points, 2 and 5 meet under the chin, 4/7/8 sit above
            // the gorget. Keep each existing attachment and its weights.
            let local=(head.q.conjugate()*(anchor-head.t)/head.s.max(Vec3::splat(1e-5)))*1000.;
            let across=local.z.abs();
            let u=(across/74.).clamp(0.,1.);
            let ramp=|x:f32| { let a=x.clamp(0.,1.);a*a*(3.-2.*a) };
            let chin=ramp((-local.y-51.)/46.)*ramp((38.-local.x)/33.);
            let point=match style {
                0 => 0.26+0.53*ramp((across-26.)/20.)*ramp((66.-across)/18.),
                1 => 0.26+0.52*(1.-u).powi(2),
                2 => 0.36+0.29*(1.-u),
                3 => 0.28+0.12*(1.-u),
                4 => 0.27+0.56*(1.-u).powi(2),
                5 => 0.28+0.47*(1.-u).powi(2),
                6 => 0.30+0.18*(1.-u),
                _ => 0.26+0.32*(1.-u),
            };
            let side=ramp((across-61.)/28.)*ramp((-local.y-8.)/72.);
            let taper=(1.-(1.-point)*chin)*(1.-0.17*side);
            // Zero-based style 2 is Galka 3. Region 10 is the row
            // above the collar. Keep the other regions at a single layer.
            let cheek = style == 2 && row[15] == 10;
            for layer_id in 0..if cheek { 2 } else { 1 } {
                let under = layer_id == 1;
                let offset = |j: usize| {
                    let f = |i| word(row, i) as i16 as f32 / 100000.;
                    let i = 8 + 3 * j;
                    let v=Vec3::new(f(i),f(i+1),f(i+2));
                    // Scale both corners around their shared midline. Keep a
                    // little breadth at the tip so the shorter locks stay soft.
                    let k=8+3*(j^1);
                    let other=Vec3::new(f(k),f(k+1),f(k+2));
                    let width=0.5*(v-other);
                    let along=v-width;
                    let delta = if cheek {
                        // The forward lower fringe is a short row of individual
                        // strips. Let the outer hairs drift with the jawline.
                        // Offset a softer lower layer along the same surface,
                        // sharing the dye sample, skin weights and attachment.
                        let t = [0., 0.29, 0.66, 1.][j / 2];
                        let fan = (local.y * 0.081 + row[14] as f32 * 1.73).sin();
                        let (length, spread, rake, drop) = if under {
                            (0.79 + 0.12 * fan, 1.92, -0.010 + 0.002 * fan, -0.0026)
                        } else {
                            (1.03 - 0.10 * fan, 1.19, 0.002 + 0.003 * fan, 0.0004)
                        };
                        let drift=Vec3::new(along.x * (length - 1.),
                            t * rake, local.z.signum() * drop * (0.24 + 0.76 * t));
                        (along + drift) * taper + width * (taper.sqrt() * spread)
                    } else {
                        along * taper + width * taper.sqrt()
                    };
                    head.q*(head.s*delta)
                };
                let base = part.vertices.len() as u16;
                let mut corners = [Corner {
                    vertex: 0,
                    uv: [0.; 2],
                }; 8];
                for (j, c) in corners.iter_mut().enumerate() {
                    let off = offset(j);
                    let axis = (off - offset(j ^ 1)).normalize_or_zero();
                    let norm = (n + axis * 0.145).normalize_or_zero();
                    let mut infs = Vec::with_capacity(blend.len());
                    for &(bone, w) in &blend {
                        let xf = rest[bone];
                        let inv = xf.q.conjugate();
                        let weight = w / total;
                        let pos = (inv * (anchor + off - xf.t)) / xf.s.max(Vec3::splat(1e-5));
                        infs.push(Influence {
                            bone,
                            weight,
                            pos: pos * weight,
                            normal: (inv * norm) * weight,
                        });
                    }
                    part.vertices.push(infs);
                    // Integer UV tiles encode cross section, edge and variation.
                    // Repeat sampling in secondary passes sees the original dye.
                    let u = (word(row, 5) as f32 + 0.5) / 1024.;
                    let v = (word(row, 6) as f32 + 0.5) / 1024.;
                    *c = Corner {
                        vertex: base + j as u16,
                        uv: [
                            u + 8. + (j % 2) as f32 + 2. * (row[14] % 32) as f32,
                            v + 8. + (j / 2) as f32,
                        ],
                    };
                }
                for k in [0, 2, 4] {
                    for idx in [[k, k + 1, k + 2], [k + 1, k + 3, k + 2]] {
                        part.groups[gi].triangles.push(idx.map(|i| corners[i]));
                    }
                }
            }
        }
    }
}
