//! Outer combs on the resident Timekeepers. All directions are drafted in the
//! neutral head frame. Fit the real head joint once, so the tapered tips
//! have parallax as she turns and can pass in front of the ear naturally.
use crate::dat::{
    character::{self, Character, Corner, Group, Influence, MeshPart},
    zone::Texture,
};
use glam::{Vec3, vec3};

const PAINT: &str = "Lucent/16";

fn curve(p: &[Vec3; 5], t: f32) -> Vec3 {
    let at = t.clamp(0., 1.) * 4.;
    let i = (at as usize).min(3);
    let f = at - i as f32;
    let [a, b, c, d] = [p[i.saturating_sub(1)], p[i], p[i + 1], p[(i + 2).min(4)]];
    let f2 = f * f;
    let f3 = f2 * f;
    b * (2. * f3 - 3. * f2 + 1.)
        + c * (3. * f2 - 2. * f3)
        + (c - a) * 0.5 * (f3 - 2. * f2 + f)
        + (d - b) * 0.5 * (f3 - f2)
}

fn fit(m: &mut MeshPart, head: usize, scale: Vec3, row: &[f32]) {
    let seed = row[0];
    let width = row[1];
    let [start, stop] = [row[2], row[3]];
    let at = |i: usize| vec3(row[i], -row[i + 1], row[i + 2]);
    let ns = [at(4), at(7)];
    let control = [at(10), at(13), at(16), at(19), at(22)];
    let cols = if width < 1.1 {
        2
    } else if width < 3. {
        3
    } else {
        5
    };
    let rows = if width < 1.1 { 16 } else { 28 };
    if m.vertices.len() + (rows + 1) * cols >= 65535 {
        return;
    }
    let offset = m.vertices.len();
    let step = 1. / rows as f32;
    let mut prev = Vec3::ZERO;
    let mut corners = Vec::with_capacity((rows + 1) * cols);
    for i in 0..=rows {
        let t = i as f32 * step;
        let o = curve(&control, t);
        let dir = (curve(&control, t + step * 0.21) - curve(&control, t - step * 0.21)).normalize_or_zero();
        let normal = ns[0].lerp(ns[1], t).normalize_or_zero();
        let mut right = dir.cross(normal).normalize_or_zero();
        if right.dot(prev) < 0. {
            right = -right;
        }
        prev = right;
        let up = right.cross(dir).normalize_or_zero();
        let s = (t - 0.39).max(0.) / 0.61;
        // First pierce the surface as a single fine strand. Broaden after
        // the root has cleared the cap, then taper the free end.
        let j = if start < 0.40 && width > 1.2 {
            ((t - 0.236 - 0.064 * (seed * 0.72).sin()) / 0.423).clamp(0., 1.)
        } else {
            (t * 2.76).min(1.)
        };
        let r = width * (0.129 + 0.871 * j * j * (3. - 2. * j)) * (1. - 0.989 * s.powf(1.94));
        let root = 0.003 * (seed * 2.18).cos();
        for j in 0..cols {
            let u = j as f32 / (cols - 1) as f32;
            let across = u - 0.5;
            let bend = 0.117 * (1. - 4. * across * across);
            let p = o + right * (across * r) + up * (bend * r);
            let normal = (up + right * across * 0.91).normalize_or_zero();
            let vertex = m.vertices.len() as u16;
            // Pack the guide tangent as azimuth and elevation in the
            // integer UV channels. Interpolate in world space after
            // decoding on the vertex, before evaluating the highlight.
            let yaw = ((dir.z.atan2(dir.y) / std::f32::consts::TAU + 0.5) * 191.).round();
            let pitch = ((dir.x * 0.5 + 0.5) * 511.).round();
            let uv = [
                (yaw + 1.) * 256. + seed + 0.06 + 0.88 * u,
                pitch + (start + (stop - start) * t + root).clamp(0.001, 0.999),
            ];
            m.vertices.push(vec![Influence { bone: head, weight: 1., pos: p * 0.001 / scale, normal }]);
            corners.push(Corner { vertex, uv });
        }
    }
    debug_assert_eq!(m.vertices.len(), offset + corners.len());
    for i in 0..rows {
        for j in 0..cols - 1 {
            let k = i * cols + j;
            let [a, b, c, d] = [corners[k], corners[k + 1], corners[k + cols + 1], corners[k + cols]];
            m.groups[0].triangles.extend([[a, b, c], [c, d, a]]);
        }
    }
}

pub fn comb(ch: &mut Character, role: usize) {
    let (head, texture, label, guides) = match role {
        1 => (40, "tl_h04hd", "Maera", include_str!("comb-maera.txt")),
        2 => (57, "ef_h81_1", "Oriel", include_str!("comb.txt")),
        3 => (7, "tl_h81_1", "Iorin", include_str!("comb-iorin.txt")),
        4 => (40, "gl_hed_4", "Copper Palm", include_str!("comb-copper.txt")),
        5 => (7, "tl_h61_1", "Kekeli", include_str!("comb-kekeli.txt")),
        6 => (30, "hf_h21_1", "Nara", include_str!("comb-nara.txt")),
        7 => (30, "em_h31_2", "Avelain", include_str!("comb-avelain.txt")),
        8 => (52, "hm_h71_2", "Tem", include_str!("comb-tem.txt")),
        _ => return,
    };
    if !ch.face_texture.as_deref().is_some_and(|name| name.ends_with(texture)) || ch.skeleton.bones.len() <= head {
        return;
    }
    let bones = character::pose(&ch.skeleton, &[]);
    let mut m = MeshPart {
        name: format!("{label} • silver comb"),
        mirrored: false,
        vertices: vec![],
        groups: vec![Group { texture: PAINT.into(), triangles: vec![], light: 1., part: 0 }],
        cloth: false,
        sim: None,
        hides: 0,
    };
    let data = guides;
    for line in data.lines().filter(|s| !s.is_empty() && !s.starts_with('#')) {
        let v: Vec<f32> = line.split_whitespace().filter_map(|f| f.parse().ok()).collect();
        if v.len() != 25 || !v.iter().all(|x| x.is_finite() && x.abs() < 500.) || v[0] >= 255. || v[1] <= 0. {
            continue;
        }
        fit(&mut m, head, bones[head].s, &v);
    }
    if m.vertices.is_empty() {
        return;
    }
    println!("Silver comb of {label}, {} vertices, {} faces", m.vertices.len(), m.groups[0].triangles.len());
    ch.parts.push(m);
    ch.textures.push(Texture::new(PAINT.into(), 0, 4, 4, [139, 164, 207, 255].repeat(16)));
}
