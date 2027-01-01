//! Resident-specific repairs to the clear surface of the eye. The atlas,
//! original jaw, cheek and all animation joints stay in place. All measured
//! coordinates are in millimetres in the local frame of these HD heads.
use crate::dat::character::{self, BoneXf, Character, Corner, Influence, MeshPart};
use glam::{Vec3, vec3};

fn between(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
fn patch(i: usize, p: Vec3, n: Vec3, s: Vec3) -> Vec<Influence> {
    vec![Influence { bone: i, weight: 1., pos: p * 0.001 / s, normal: n.normalize_or_zero() }]
}
fn split(parts: &mut MeshPart, edge: &[(usize, usize, Vec<Corner>)]) {
    for group in &mut parts.groups {
        let mut attach = vec![];
        group.triangles.retain(|tri| {
            for j in 0..3 {
                let a = tri[j];
                let b = tri[(j + 1) % 3];
                let c = tri[(j + 2) % 3];
                let x = a.vertex as usize;
                let y = b.vertex as usize;
                if let Some((left, _, nodes)) =
                    edge.iter().find(|(v, w, _)| (*v == x && *w == y) || (*w == x && *v == y))
                {
                    let n = nodes.len();
                    for i in 0..n - 1 {
                        let point = |k: usize| Corner {
                            vertex: nodes[if *left == x { k } else { n - 1 - k }].vertex,
                            uv: between(a.uv, b.uv, k as f32 / (n - 1) as f32),
                        };
                        attach.push([point(i), point(i + 1), c]);
                    }
                    return false;
                }
            }
            true
        });
        group.triangles.extend(attach);
    }
}

// Elliptical lens passing through the socket's true margin. Keep the
// upper rim a little fuller than the lower, as on the canvas.
fn small(part: &mut MeshPart, bones: &[BoneXf], girl: bool) -> bool {
    let (centre, outer, layer) = if girl {
        (78, [79, 263, 233, 264, 77, 260, 261, 262], 6)
    } else {
        (162, [164, 244, 230, 245, 163, 241, 242, 243], 4)
    };
    if part.vertices.len() <= *outer.iter().max().unwrap()
        || part.groups.get(layer).is_none_or(|g| g.triangles.len() != 40)
    {
        return false;
    }
    let joints = character::skin(part, bones);
    let h = bones[7];
    let frame = |id: usize| h.q.conjugate() * (joints[id].0 - h.t) * 1000.;
    if frame(centre).abs().distance(vec3(111.1, 114.4, if girl { 59.6 } else { 60.6 })) > 0.34 {
        return false;
    }
    let side = frame(outer[0]).z.signum();
    let (zcentre, hr, wr) = if girl { (61.73, 15.97, 14.52) } else { (63.22, 16.63, 14.06) };
    let mid = vec3(100.31, -139.62, side * zcentre);
    let (u, v) = if girl { (440.2, 880.) } else { (438., 882.4) };
    let uv = |x: f32, y: f32| [(u + 66.17 * x - 1.1 * y) / 1024., (v - 8.84 - 103.14 * y + 1.27 * x) / 1024.];
    const N: usize = 8;
    const CNT: usize = N * 8;
    let mut margin = [Corner { vertex: 0, uv: [0.; 2] }; CNT];
    let mut case = margin;
    let mut orb = [Vec3::ZERO; CNT];
    let mut samples = Vec::new();
    let mut splits = Vec::new();
    for i in 0..8 {
        let a = outer[i];
        let b = outer[(i + 1) % 8];
        let mut source = None;
        for (l, g) in part.groups.iter().enumerate() {
            for t in &g.triangles {
                if t.iter().any(|c| c.vertex as usize == centre) {
                    if let (Some(x), Some(y)) =
                        (t.iter().find(|c| c.vertex as usize == a), t.iter().find(|c| c.vertex as usize == b))
                    {
                        source = Some((l, *x, *y));
                    }
                }
            }
        }
        let Some(info) = source else {
            return false;
        };
        samples.push(info);
    }
    if part.groups.iter().flat_map(|g| &g.triangles).filter(|t| t.iter().any(|c| c.vertex as usize == centre)).count()
        != 8
    {
        return false;
    }
    let tri = |a, b, c| if side < 0. { [a, b, c] } else { [a, c, b] };
    for g in &mut part.groups {
        g.triangles.retain(|t| t.iter().all(|c| c.vertex as usize != centre));
    }
    part.groups[layer].triangles.clear();
    let zero = [152. / 1024., 584. / 1024.];
    for (j, &(_, a, b)) in samples.iter().enumerate() {
        let mut row = vec![];
        let p = a.vertex as usize;
        let q = b.vertex as usize;
        for k in 0..N {
            let id = j * N + k;
            let t = k as f32 / N as f32;
            let actual = frame(p).lerp(frame(q), t);
            let dir = actual - mid;
            let theta = (dir.z * side / wr).atan2(dir.x / hr);
            let (x, y) = (theta.sin(), theta.cos());
            let edge = between(a.uv, b.uv, t);
            let r = (dir.z / wr).hypot(dir.x / hr);
            let index = if k == 0 {
                a.vertex
            } else {
                let index = part.vertices.len() as u16;
                let normal = h.q.conjugate() * joints[p].1.lerp(joints[q].1, t);
                part.vertices.push(patch(7, actual, normal, h.s));
                index
            };
            row.push(Corner { vertex: index, uv: edge });
            // Round each of the eight corners without shifting the original
            // edge or exposing a seam where the lower cheek changes material.
            let dz = wr * x;
            let dh = hr * y;
            let offset = 1. / r.max(1.008);
            let dep = actual.y - 0.16 - 3.1 * (r - 1.).max(0.);
            orb[id] = vec3(mid.x + dh, dep, mid.z + side * dz);
            let norm = vec3(0.263 * y - 0.023, -1., side * (0.403 + 0.197 * x));
            let index = part.vertices.len() as u16;
            part.vertices.push(patch(7, orb[id], norm, h.s));
            case[id] = Corner { vertex: index, uv: between(zero, edge, offset) };
            margin[id] = Corner { vertex: index, uv: uv(x, y) };
        }
        row.push(b);
        splits.push((p, q, row));
    }
    split(part, &splits);
    for (j, &(layer, _, _)) in samples.iter().enumerate() {
        let row = &splits[j].2;
        for k in 0..N {
            let a = j * N + k;
            let b = (a + 1) % CNT;
            part.groups[layer].triangles.extend([tri(row[k], row[k + 1], case[a]), tri(case[a], row[k + 1], case[b])]);
        }
    }
    let pupil = Corner { vertex: part.vertices.len() as u16, uv: uv(0., 0.) };
    part.vertices.push(patch(7, mid, vec3(-0.06, -1., side * 0.29), h.s));
    let mut inner = [pupil; CNT];
    let surface = &mut part.groups[layer].triangles;
    for step in 1..=10 {
        let s = step as f32 / 10.;
        let mut ring = margin;
        if step < 10 {
            for j in 0..CNT {
                let mut p = mid.lerp(orb[j], s);
                let x = (p.z - mid.z) * side / wr;
                let y = (p.x - mid.x) / hr;
                let tangent = wr * x * 0.327 + hr * y * 0.04;
                p.y = mid.y + tangent + (p.y - mid.y - tangent) * s;
                let normal = vec3(0.315 * y - 0.06, -1., side * (0.29 + 0.352 * x));
                ring[j] = Corner { vertex: part.vertices.len() as u16, uv: uv(x, y) };
                part.vertices.push(patch(7, p, normal, h.s));
            }
        }
        for j in 0..CNT {
            let k = (j + 1) % CNT;
            surface.push(tri(inner[j], ring[j], ring[k]));
            if step > 1 {
                surface.push(tri(inner[j], ring[k], inner[k]));
            }
        }
        inner = ring;
    }
    true
}

// The inner canthus of a Mithra is set lower. Preserve the slanted
// pupil, and ease the upper lash towards the outer corner of the eye.
fn mariner(part: &mut MeshPart, bones: &[BoneXf]) -> bool {
    const E: [usize; 6] = [134, 121, 120, 116, 132, 96];
    const F: [usize; 6] = [135, 123, 119, 115, 133, 97];
    const L: [usize; 6] = [54, 117, 118, 122, 124, 125];
    const N: usize = 9;
    const M: usize = N * 6;
    if part.vertices.len() < 141
        || part.groups.get(4).is_none_or(|g| {
            g.triangles.len() != 4 || g.triangles.iter().flatten().any(|c| !E.contains(&(c.vertex as usize)))
        })
    {
        return false;
    }
    if part.groups[1].triangles.iter().filter(|t| t.iter().all(|c| L.contains(&(c.vertex as usize)))).count() != 4 {
        return false;
    }
    let h = bones[40];
    let local = character::skin(part, bones);
    let point = |i: usize| h.q.conjugate() * (local[i].0 - h.t) * 1000.;
    let side = point(134).z.signum();
    if point(120).abs().distance(vec3(48.344, 97.644, 32.285)) > 0.18 {
        return false;
    }
    let reflect = vec3(1., 1., side);
    let arc = [
        (vec3(35.17, -98.08, 15.98), vec3(5.36, -1.86, 3.63), vec3(2.99, -0.34, -9.62)),
        (vec3(44.49, -99.13, 22.53), vec3(5.93, 0.38, 8.94), vec3(4.89, 0.26, 7.24)),
        (vec3(47.67, -98.13, 32.32), vec3(-0.33, 2.73, 12.44), vec3(-0.21, 2.19, 10.71)),
        (vec3(44.13, -91.73, 45.28), vec3(-9.31, -1.23, -2.94), vec3(-5.01, 7.57, 12.31)),
        (vec3(36.36, -93.57, 40.88), vec3(-4.11, -2.35, -7.31), vec3(-4.98, -2.87, -8.72)),
        (vec3(32.53, -96.38, 31.73), vec3(-1.03, -2.26, -14.63), vec3(-0.762, -1.44, -9.36)),
    ];
    let center = vec3(39.91, -101.29, 28.72);
    let normal = |p: Vec3| vec3((p.x - center.x) * 0.054, -1., 0.182 + (p.z - center.z) * 0.022) * reflect;
    let uv = |p: Vec3| {
        [
            (652.4 + 8.19 * (p.z - center.z) + 0.109 * (p.x - center.x)) / 1024.,
            (247.1 - 8.59 * (p.x - center.x) + 0.22 * (p.z - center.z)) / 1024.,
        ]
    };
    let mut splits = Vec::new();
    let mut contour = vec![];
    let mut lens = vec![];
    let mut projection = [[0.; 2]; 6];
    for (j, id) in E.iter().enumerate() {
        let Some(c) = part.groups[4].triangles.iter().flatten().find(|c| c.vertex as usize == *id) else {
            return false;
        };
        projection[j] = c.uv;
    }
    part.groups[1].triangles.retain(|t| !t.iter().all(|c| L.contains(&(c.vertex as usize))));
    for (j, &(p, v, _)) in arc.iter().enumerate() {
        let k = (j + 1) % 6;
        let (q, _, w) = arc[k];
        let mut row = vec![];
        for b in 0..N {
            let t = b as f32 / N as f32;
            let s = 1. - t;
            let x = p.lerp(q, t * t * (3. - 2. * t)) + s * t * (v * s - w * t);
            contour.push(x);
            let n = h.q.conjugate() * local[F[j]].1.lerp(local[F[k]].1, t);
            let pt = patch(40, x * reflect, n, h.s);
            let index = if b == 0 {
                part.vertices[F[j]] = pt;
                F[j]
            } else {
                let i = part.vertices.len();
                part.vertices.push(pt);
                i
            };
            row.push(Corner { vertex: index as u16, uv: [0.; 2] });
            let painted = between(projection[j], projection[k], t);
            let nose = ((x.z - 16.) / 7.).clamp(0., 1.);
            let mut lookup = between(painted, uv(x), 0.744 * nose * nose * (3. - 2. * nose));
            lookup[1] = lookup[1].clamp(172. / 1024., 305. / 1024.);
            lens.push(Corner { vertex: part.vertices.len() as u16, uv: lookup });
            part.vertices.push(patch(40, x * reflect, normal(x), h.s));
        }
        row.push(Corner { vertex: F[k] as u16, uv: [0.; 2] });
        splits.push((F[j], F[k], row));
    }
    split(part, &splits);
    let tri = |a, b, c| if side < 0. { [a, b, c] } else { [a, c, b] };
    let globe = &mut part.groups[4].triangles;
    globe.clear();
    let hub = Corner { vertex: part.vertices.len() as u16, uv: uv(center) };
    part.vertices.push(patch(40, center * reflect, normal(center), h.s));
    let mut behind = vec![hub; M];
    for k in 1..=11 {
        let t = k as f32 / 11.;
        let l = ((t - 0.718) / 0.282).clamp(0., 1.);
        let mut ring = lens.clone();
        if k < 11 {
            for j in 0..M {
                let mut p = center.lerp(contour[j], t);
                let slide = 0.187 * (p.z - center.z) - 0.089 * (p.x - center.x);
                p.y = center.y + slide + (p.y - center.y - slide) * t;
                ring[j] = Corner {
                    vertex: part.vertices.len() as u16,
                    uv: between(uv(p), lens[j].uv, l * l * (3. - 2. * l)),
                };
                part.vertices.push(patch(40, p * reflect, normal(p), h.s));
            }
        }
        for j in 0..M {
            let n = (j + 1) % M;
            globe.push(tri(behind[j], ring[j], ring[n]));
            if k > 1 {
                globe.push(tri(behind[j], ring[n], behind[n]));
            }
        }
        behind = ring;
    }
    let mut previous: Option<[Corner; 2]> = None;
    for j in 2..=3 * N {
        let t = j as f32 / (N * 3) as f32;
        let wave = (t * std::f32::consts::PI).sin();
        let p = contour[j];
        let q =
            p + vec3(0.21 + wave * 0.27, -0.39 - 2.36 * wave, 0.73 * t + t * t * t * 2.72) * ((t - 0.04) * 7.).min(1.);
        let mut row = [hub; 2];
        for (a, pos) in [p, q].into_iter().enumerate() {
            row[a] = Corner { vertex: part.vertices.len() as u16, uv: [194. / 1024., 491. / 1024.] };
            part.vertices.push(patch(40, reflect * pos, vec3(-0.74, -0.35, 0.04 * side), h.s));
        }
        if let Some([a, b]) = previous {
            part.groups[1].triangles.extend([tri(b, a, row[0]), tri(row[0], row[1], b)]);
        }
        previous = Some(row);
    }
    true
}

// Catch the last texels of the painted socket just outside the lifted
// lash, preserving the separate eyebrow and the animal's nose leather.
fn soften(ch: &mut Character) {
    let Some(f) = ch.face_texture.as_ref() else { return };
    let Some(tex) = ch.textures.iter_mut().find(|t| &t.name == f) else { return };
    if (tex.width, tex.height) != (1024, 1024) {
        return;
    }
    let p = tex.rgba_mut();
    for x in 123usize..300 {
        let w = x as f32;
        let lo = |y: f32| ((y - 124.) / 15.).clamp(0., 1.) * ((300. - y) / 21.).clamp(0., 1.);
        let ridge = 518.8 - (w - 190.).max(0.) * 0.101;
        for y in 498usize..552 {
            let at = (y * 1024 + x) * 4;
            let f = (y as f32 - ridge) / 13.;
            let coverage = lo(w) * ((f + 0.47) * 2.31).clamp(0., 1.) * (2.116 - f).clamp(0., 1.);
            let value = 0.841 + 0.083 * (f * 0.582).clamp(0., 1.) - 0.198 * (-2.46 * (f + 0.21).powi(2)).exp();
            for k in 0..3 {
                let base = p[at + k] as f32;
                let from = p[(561 * 1024 + x) * 4 + k] as f32;
                p[at + k] = (base + (from * value - base).max(0.) * coverage).round().clamp(0., 255.) as u8;
            }
        }
    }
    // Lift the last wisp of painted shadow under the outer corner.
    for x in 261usize..321 {
        for y in 461usize..534 {
            let m = 1. - (((x as f32 - 286.) / 27.).powi(2) + ((y as f32 - 492.) / 37.).powi(2)).min(1.);
            let at = (y * 1024 + x) * 4;
            for c in 0..3 {
                let ceiling = p[(549 * 1024 + x) * 4 + c] as f32 * 0.746;
                let v = p[at + c] as f32;
                p[at + c] = (v + (ceiling - v).max(0.) * (m * 1.34).min(1.)).round() as u8;
            }
        }
    }
    tex.dxt = None;
}

pub(super) fn shape(ch: &mut Character, role: usize) {
    let Some(face) = ch.face_texture.as_deref() else { return };
    let (indices, atlas) = match role {
        1 => ([0usize, 1], "tl_h04hd"),
        3 => ([1usize, 2], "tl_h81_1"),
        5 => ([0, 1], "tl_h61_1"),
        _ => return,
    };
    if !face.ends_with(atlas)
        || ch.skeleton.bones.len() <= (if role == 1 { 40 } else { 7 })
        || indices[1] >= ch.parts.len()
    {
        return;
    }
    let bones = character::pose(&ch.skeleton, &[]);
    for i in indices {
        let ok = if role == 1 { mariner(&mut ch.parts[i], &bones) } else { small(&mut ch.parts[i], &bones, role == 5) };
        if !ok {
            return;
        }
    }
    if role == 1 {
        soften(ch);
    }
    println!("Orbital rim ready on Keeper {role}");
}
