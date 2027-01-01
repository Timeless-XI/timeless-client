//! The wardens' pins. Drafted on the posed coat, then bound back to its
//! upper-spine joint. Each rim, fret, setting and crystal has real relief.
use super::*;
use dat::{
    character::{self, BoneXf, Character, Corner, Group, Influence, MeshPart},
    zone::Texture,
};
use std::f32::consts::TAU;
const GOLD: usize = 0;
const SILVER: usize = 1;
const GLASS: usize = 2;
const LAPIS: usize = 3;
const BRASS: usize = 4;
const PEARL: usize = 5;
const PALETTE: [[u8; 3]; 6] =
    [[223, 170, 89], [191, 201, 214], [39, 131, 211], [22, 41, 68], [122, 76, 42], [221, 231, 237]];
struct Smith {
    piece: MeshPart,
    bone: usize,
    pose: BoneXf,
    centre: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
}
impl Smith {
    fn vector(&self, p: Vec3) -> Vec3 {
        self.u * p.x + self.v * p.y + self.w * p.z
    }
    fn tri(&mut self, mat: usize, a: Vec3, b: Vec3, c: Vec3) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        if n == Vec3::ZERO {
            return;
        }
        let xf = self.pose;
        let normal = xf.q.conjugate() * self.vector(n).normalize();
        let corners = [a, b, c].map(|p| {
            let pos = (xf.q.conjugate() * (self.centre + self.vector(p) - xf.t)) / xf.s;
            let vertex = u16::try_from(self.piece.vertices.len()).expect("fitting limit");
            self.piece.vertices.push(vec![Influence { bone: self.bone, pos, normal, weight: 1. }]);
            Corner { vertex, uv: [0.5 + p.x * 0.298, 0.5 - p.y * 0.298] }
        });
        self.piece.groups[mat].triangles.push(corners);
    }
    fn tube(&mut self, mat: usize, a: Vec3, b: Vec3, r: f32, s: f32, sides: usize) {
        let d = (b - a).normalize_or_zero();
        if d == Vec3::ZERO {
            return;
        }
        let u = d.any_orthonormal_vector();
        let v = d.cross(u);
        let ring = |j: usize| {
            let angle = TAU * j as f32 / sides as f32;
            u * angle.cos() + v * angle.sin()
        };
        for j in 0..sides {
            let (q, k) = (ring(j), ring(j + 1));
            self.tri(mat, a + q * r, a + k * r, b + q * s);
            self.tri(mat, b + q * s, a + k * r, b + k * s);
        }
    }
    fn line(&mut self, mat: usize, a: Vec3, b: Vec3, r: f32) {
        self.tube(mat, a, b, r, r, 6);
    }
    fn gem(&mut self, mat: usize, c: Vec3, w: f32, h: f32, z: f32, n: usize) {
        let p = |i: usize| {
            let t = TAU * i as f32 / n as f32;
            c + vec3(w * t.cos(), h * t.sin(), 0.)
        };
        for i in 0..n {
            self.tri(mat, p(i), p(i + 1), c + Vec3::Z * z);
            self.tri(mat, p(i + 1), p(i), c - Vec3::Z * z * 0.47);
        }
    }
    // Sweep one shared cross-section through the entire curve. Adjacent
    // spans have the same tangent and normal at their shared boundary.
    fn facet(&mut self, mat: usize, p: [Vec3; 3], ns: [Vec3; 3]) {
        let xf = self.pose;
        let mut index = 0usize;
        let corners = p.map(|v| {
            let pos = (xf.q.conjugate() * (self.centre + self.vector(v) - xf.t)) / xf.s;
            let normal = xf.q.conjugate() * self.vector(ns[index]).normalize();
            index += 1;
            let vertex = u16::try_from(self.piece.vertices.len()).expect("jewellery budget");
            self.piece.vertices.push(vec![Influence { bone: self.bone, pos, normal, weight: 1. }]);
            Corner { vertex, uv: [0.5 + v.x * 0.298, 0.5 - v.y * 0.298] }
        });
        self.piece.groups[mat].triangles.push(corners);
    }
    fn wire(&mut self, mat: usize, points: &[(Vec3, Vec3, f32)], sides: usize) {
        let vertex = |i: usize, j: usize| {
            let (p, d, r) = points[i];
            let t = TAU * (j % sides) as f32 / sides as f32;
            let n = d.cross(Vec3::Z).normalize() * t.cos() + Vec3::Z * t.sin();
            (p + n * r, n)
        };
        for i in 0..points.len() - 1 {
            for j in 0..sides {
                let (a, u) = vertex(i, j);
                let (b, v) = vertex(i + 1, j);
                let (c, w) = vertex(i + 1, j + 1);
                let (d, x) = vertex(i, j + 1);
                self.facet(mat, [a, b, c], [u, v, w]);
                self.facet(mat, [a, c, d], [u, w, x]);
            }
        }
    }
    fn arc(&mut self, mat: usize, c: Vec3, x: f32, y: f32, a: f32, b: f32, r: f32, n: usize) {
        let count = if x > 0.5 { n.max(20) } else { n };
        let points = (0..=count)
            .map(|j| {
                let t = a + (b - a) * j as f32 / count as f32;
                (c + vec3(x * t.cos(), y * t.sin(), 0.), vec3(-x * t.sin(), y * t.cos(), 0.), r)
            })
            .collect::<Vec<_>>();
        self.wire(mat, &points, 8);
    }
    // Stepped collet with a separate crown, girdle and table.
    fn cut(&mut self, mat: usize, c: Vec3, x: f32, y: f32, h: f32, n: usize) {
        let at = |j: usize, r: f32, k: f32, offset: f32| {
            let t = TAU * (j as f32 + offset) / n as f32;
            c + vec3(x * r * t.cos(), y * r * t.sin(), h * k)
        };
        for j in 0..n {
            let p = at(j, 1., 0., 0.);
            let q = at(j + 1, 1., 0., 0.);
            let a = at(j, 0.696, 0.69, 0.5);
            let b = at(j + 1, 0.696, 0.69, 0.5);
            let u = at(j, 0.397, 1., 0.);
            let v = at(j + 1, 0.397, 1., 0.);
            self.tri(mat, p, q, a);
            self.tri(mat, q, b, a);
            self.tri(mat, u, a, v);
            self.tri(mat, v, a, b);
            self.tri(mat, c + Vec3::Z * h, u, v);
        }
    }
    fn base(&mut self, role: usize) {
        let edge = if matches!(role, 2 | 5 | 8) { SILVER } else { GOLD };
        let contrast = if edge == GOLD { SILVER } else { GOLD };
        // Recessed midnight dial, full metal back, turned outer rim.
        self.tube(BRASS, vec3(0., 0., -0.144), vec3(0., 0., 0.016), 0.682, 0.728, 48);
        self.gem(BRASS, vec3(0., 0., -0.066), 0.843, 1.038, 0.116, 64);
        self.gem(LAPIS, vec3(0., 0., 0.035), 0.795, 0.981, 0.036, 64);
        for (m, w, h, z, r, n) in [
            (BRASS, 0.782, 0.963, 0.035, 0.067, 64),
            (edge, 0.813, 0.999, 0.086, 0.028, 72),
            (GOLD, 0.753, 0.934, 0.096, 0.022, 68),
            (contrast, 0.697, 0.877, 0.068, 0.011, 60),
        ] {
            self.arc(m, Vec3::Z * z, w, h, 0., TAU, r, n);
        }
        for j in 0..60 {
            let t = TAU * j as f32 / 60.;
            let d = vec3(0.779 * t.cos(), 0.964 * t.sin(), 0.113);
            let axis = vec3(t.cos(), t.sin(), 0.);
            if j % 5 == 0 {
                let size = if j % 15 == 0 { 0.076 } else { 0.054 };
                self.gem(BRASS, d, size * 1.2, size * 1.2, 0.036, 10);
                self.arc(contrast, d + Vec3::Z * 0.024, size * 0.85, size * 0.85, 0., TAU, 0.011, 10);
                self.cut(
                    if j % 15 == 0 { GLASS } else { PEARL },
                    d + Vec3::Z * 0.019,
                    size * 0.76,
                    size * 0.76,
                    size * 0.57,
                    8,
                );
            } else {
                self.line(edge, d - axis * 0.024, d + axis * 0.022, 0.009);
            }
        }
        // Hourglass profile, softly bowed shoulders and a fine throat.
        for sign in [-1., 1.] {
            let at = |u: f32| vec3(sign * (0.422 + 0.062 * (1. - u * u)), u * 0.586, 0.146);
            let rail = (0..=18)
                .map(|j| {
                    let u = j as f32 / 9. - 1.;
                    (at(u), vec3(-0.124 * sign * u, 0.586, 0.), 0.019 + 0.009 * u * u)
                })
                .collect::<Vec<_>>();
            self.wire(GOLD, &rail, 8);
            for v in [-1., 1.] {
                let little = vec3(0.424 * sign, 0.606 * v, 0.151);
                self.cut(edge, little, 0.059, 0.061, 0.051, 8);
                self.gem(BRASS, at(0.83 * v), 0.043, 0.071, 0.041, 8);
                self.gem(GOLD, at(0.788 * v) + Vec3::Z * 0.019, 0.037, 0.041, 0.032, 8);
                let bulb = (0..=22)
                    .map(|j| {
                        let u = j as f32 / 22.;
                        let k = u * u * (3. - 2. * u);
                        (
                            vec3(sign * (0.037 + 0.313 * k), v * 0.562 * u, 0.163),
                            vec3(sign * 1.878 * u * (1. - u), v * 0.562, 0.),
                            0.016 + 0.009 * u,
                        )
                    })
                    .collect::<Vec<_>>();
                self.wire(SILVER, &bulb, 8);
            }
            for (y, w, r, mat) in
                [(0.575, 0.464, 0.038, GOLD), (0.628, 0.422, 0.018, edge), (0.657, 0.329, 0.016, contrast)]
            {
                self.line(mat, vec3(-w, y * sign, 0.149), vec3(w, y * sign, 0.149), r);
            }
        }
        // A miniature double-terminated suspension stone in a gold cradle.
        let c = vec3(0., 0.342, 0.181);
        self.gem(GOLD, c, 0.169, 0.236, 0.056, 4);
        self.cut(GLASS, c + Vec3::Z * 0.032, 0.139, 0.205, 0.089, 4);
        self.gem(PEARL, c + vec3(-0.052, 0.073, 0.107), 0.013, 0.028, 0.008, 4);
        for j in 0..6 {
            self.gem(
                if j == 2 { GOLD } else { PEARL },
                vec3(0., 0.091 - j as f32 * 0.073, 0.159),
                0.011,
                0.021,
                0.016,
                6,
            );
        }
        // Rounded granulated bed. Each facet lies below the glass rim.
        for j in 0..16 {
            let at = |i: usize| {
                let u = i as f32 / 8. - 1.;
                vec3(u * 0.271, -0.355 - 0.147 * u.abs().powf(1.43), 0.162 - 0.045 * u * u)
            };
            let a = at(j);
            let b = at(j + 1);
            let u = vec3(a.x, -0.549, 0.125);
            let v = vec3(b.x, -0.549, 0.125);
            self.tri(GLASS, u, v, b);
            self.tri(GLASS, u, b, a);
            self.line(PEARL, a, b, 0.009);
        }
        for j in 1..22 {
            let w = (j as f32 * 0.618034).fract();
            let u = (j as f32 * 1.27639).fract() * 2. - 1.;
            self.gem(
                if j % 6 == 0 { GOLD } else { PEARL },
                vec3(u * 0.186, -0.526 + (0.157 - 0.125 * u.abs()) * w, 0.168),
                0.008,
                0.009,
                0.005,
                4,
            );
        }
    }

    fn insignia(&mut self, role: usize) {
        for s in [-1., 1.] {
            match role {
                1 | 7 | 9 => {
                    // paired pinions
                    for j in 0..3 {
                        let h = j as f32;
                        let a = vec3(0.68 * s, 0.322 - 0.264 * h, 0.021);
                        let b = vec3((1.59 - 0.129 * h) * s, 0.797 - 0.416 * h, -0.122);
                        self.tube(if role == 7 { GOLD } else { SILVER }, a, b, 0.133, 0.009, 5);
                        let spine = a + Vec3::Z * 0.136;
                        self.line(GOLD, spine, b, 0.018);
                        let axis = (b - a).normalize();
                        for k in 1..5 {
                            let t = k as f32 / 6.;
                            let base = spine.lerp(b, t);
                            for side in [-1., 1.] {
                                let end = base + axis * 0.107 + vec3(0., side * 0.109 * (1. - t), -0.059 * (1. - t));
                                self.line(if k == 1 { GOLD } else { BRASS }, base, end, 0.008 * (1. - t) + 0.003);
                            }
                        }
                        self.cut(GLASS, spine + axis * 0.174, 0.083, 0.042, 0.03, 6);
                    }
                }
                2 | 3 => {
                    // meridian instrument, two crossing arcs
                    self.arc(
                        GOLD,
                        vec3(0., 0., 0.012),
                        1.133,
                        0.751,
                        if s > 0. { -0.679 } else { 2.463 },
                        if s > 0. { 0.679 } else { 3.82 },
                        0.032,
                        12,
                    );
                    self.gem(SILVER, vec3(s * 1.082, 0., 0.052), 0.293, 0.087, 0.087, 4);
                    let meridian = vec3(s * 1.082, 0., 0.115);
                    self.gem(GOLD, meridian, 0.111, 0.181, 0.073, 4);
                    self.cut(GLASS, meridian + Vec3::Z * 0.029, 0.086, 0.156, 0.078, 4);
                    for sign in [-1., 1.] {
                        let end = vec3(0.882 * s, 0.472 * sign, 0.012);
                        self.gem(BRASS, end, 0.054, 0.054, 0.052, 10);
                        self.cut(PEARL, end + Vec3::Z * 0.024, 0.047, 0.046, 0.034, 8);
                        let link = vec3(0.672 * s, 0.408 * sign, 0.004);
                        self.tube(GOLD, link, end, 0.039, 0.017, 8);
                    }
                }
                4 => {
                    // little bronze chimes
                    self.arc(GOLD, vec3(s * 0.886, -0.471, 0.), 0.181, 0.197, 0., TAU, 0.035, 10);
                    self.tube(GOLD, vec3(s * 0.881, -0.646, 0.), vec3(s * 0.881, -1.04, 0.013), 0.067, 0.152, 8);
                    for (y, r) in [(-0.782, 0.097), (-0.965, 0.137), (-1.04, 0.152)] {
                        let d = vec3(s * 0.881, y, 0.013);
                        self.tube(
                            if y > -1. { BRASS } else { SILVER },
                            d - Vec3::Y * 0.019,
                            d + Vec3::Y * 0.019,
                            r + 0.009,
                            r,
                            16,
                        );
                    }
                    self.cut(GLASS, vec3(s * 0.881, -1.08, 0.013), 0.073, 0.095, 0.068, 8);
                }
                5 | 8 => {
                    // three water leaves
                    for j in 0..3 {
                        let h = j as f32;
                        let c = vec3(s * (1.016 - 0.133 * h), 0.033 + h * 0.364, 0.024);
                        self.arc(if j == 1 { SILVER } else { GOLD }, c, 0.257, 0.166, 0., TAU, 0.014, 14);
                        self.cut(if j == 1 { GLASS } else { PEARL }, c + Vec3::Z * 0.038, 0.162, 0.087, 0.065, 6);
                        self.gem(
                            if j == 1 { GLASS } else { GOLD },
                            vec3(s * (1.016 - 0.133 * h), 0.033 + h * 0.364, -0.02),
                            0.271,
                            0.173,
                            0.096,
                            6,
                        );
                    }
                }
                _ => {
                    self.line(SILVER, vec3(s * 0.706, -0.498, 0.06), vec3(s * 0.888, 0.664, 0.027), 0.031);
                    self.gem(GOLD, vec3(s * 0.891, 0.726, 0.038), 0.162, 0.338, 0.048, 4);
                    self.cut(GLASS, vec3(s * 0.891, 0.726, 0.076), 0.107, 0.242, 0.056, 4);
                    self.line(GOLD, vec3(0.779 * s, -0.224, 0.044), vec3(0.898 * s, 0.526, 0.036), 0.015);
                }
            }
        }
        if matches!(role, 2 | 6 | 8) {
            self.arc(GOLD, vec3(0., -1.124, 0.119), 0.112, 0.127, 0., TAU, 0.024, 24);
            let drop = vec3(0., -1.399, 0.138);
            self.gem(GOLD, drop, 0.154, 0.266, 0.093, 8);
            self.cut(GLASS, drop + Vec3::Z * 0.032, 0.133, 0.244, 0.102, 8);
            self.gem(PEARL, drop - Vec3::Y * 0.247, 0.026, 0.028, 0.019, 8);
        }
    }
}
pub(super) fn mount(i: usize) -> (f32, f32, f32, f32, f32, usize) {
    // forward, height, width unit, fall of cloth, yaw, spine. Measured on
    // the wearer in the first neutral frame, never on a shared display rig.
    match i {
        1 => (0.103, 1.277, 0.047, 0.48, 0.04, 38),
        2 => (0.129, 1.507, 0.056, 0.57, 0.147, 55),
        3 => (0.14, 0.495, 0.033, 0.36, 0.119, 5),
        4 => (0.281, 1.742, 0.078, 0.266, 0.024, 38),
        5 => (0.14, 0.492, 0.032, 0.36, 0.119, 5),
        6 => (0.142, 1.303, 0.044, 0.51, 0.294, 28),
        7 => (0.145, 1.677, 0.059, 0.471, -0.364, 28),
        8 => (0.161, 1.377, 0.05, 0.361, -0.34, 50),
        _ => (0.108, 1.549, 0.05, 0.57, 0.158, 55),
    }
}
pub(super) fn lateral(i: usize) -> f32 {
    match i {
        // Midpoint of the two chased mounts on Copper Palm's collar.
        4 => -0.0184,
        6 => -0.057,
        7 => -0.025,
        8 => -0.032,
        _ => 0.,
    }
}
pub fn pin(ch: &mut Character, i: usize) {
    let (f, h, size, fall, yaw, bone) = mount(i);
    let idle: Vec<_> = ch.find_animations("idl").into_iter().map(|a| (a, 0.)).collect();
    let bones = character::pose(&ch.skeleton, &idle);
    let Some(&pose) = bones.get(bone) else { return };
    let groups = PALETTE
        .iter()
        .enumerate()
        .map(|(j, _)| Group { texture: format!("Lucent/{}", 10 + j), triangles: vec![], light: 1., part: 0 })
        .collect();
    let piece = MeshPart {
        name: "Keeper seal".into(),
        mirrored: false,
        vertices: vec![],
        groups,
        cloth: false,
        sim: None,
        hides: 0,
    };
    let u = vec3(yaw, 0., 1.).normalize();
    let w = vec3(1., -fall, -yaw).normalize();
    let v = w.cross(u);
    let mut smith = Smith { piece, bone, pose, centre: vec3(f, -h, lateral(i)), u: u * size, v: v * size, w: w * size };
    smith.base(i);
    smith.insignia(i);
    token(&mut smith, &bones, i);
    ch.parts.push(smith.piece);
    for (j, &[r, g, b]) in PALETTE.iter().enumerate() {
        ch.textures.push(Texture::new(format!("Lucent/{}", 10 + j), 0, 4, 4, [r, g, b, 255].repeat(16)));
    }
}

// Small fittings use the face's own joint, including when it looks up or
// nods. Coordinates below are millimetres in that particular head frame.
// A Keeper's pin can be worn on an ear, a hair knot or a temple lock.
fn token(s: &mut Smith, bones: &[BoneXf], i: usize) {
    let (joint, x, y, z, size) = match i {
        1 => (40, 144., -26., 71., 0.0125),
        2 => (57, 48., 6., 111., 0.0117),
        3 => (7, 74., -20., 195., 0.0131),
        4 => (40, 92., -26., 168., 0.0153),
        5 => (7, 74., -34., 190., 0.012),
        6 => (30, 68., -87., 61., 0.0111),
        7 => (30, 31., -8., 106., 0.0098),
        8 => (52, 30., -28., 74., 0.0094),
        _ => (57, 51., 5., 110., 0.0092),
    };
    let Some(&xf) = bones.get(joint) else { return };
    s.pose = xf;
    s.bone = joint;
    s.u = xf.q * Vec3::Z * size;
    s.v = xf.q * Vec3::X * size;
    s.w = xf.q * Vec3::NEG_Y * size;
    for side in [-1., 1.] {
        if side < 0. && !matches!(i, 2 | 4 | 5 | 9) {
            continue;
        }
        s.centre = xf.at(vec3(x, y, side * z) * 0.001);
        let origin = Vec3::ZERO;
        s.tube(BRASS, Vec3::NEG_Z * 0.76, Vec3::Z * 0.19, 0.20, 0.21, 8);
        s.gem(if i == 8 { SILVER } else { GOLD }, origin, 0.707, 0.699, 0.272, 12);
        s.arc(GOLD, Vec3::Z * 0.206, 0.463, 0.469, 0., TAU, 0.057, 18);
        s.cut(GLASS, Vec3::Z * 0.207, 0.444, 0.453, 0.329, 8);
        s.gem(PEARL, vec3(-0.11, 0.098, 0.536), 0.09, 0.117, 0.042, 6);
        match i {
            1 => {
                // a brass harbour hoop
                s.arc(GOLD, vec3(0., -1.02, 0.131), 0.737, 0.899, 0., TAU, 0.113, 16);
                s.gem(PEARL, vec3(0., -1.935, 0.141), 0.239, 0.284, 0.141, 7);
            }
            2 | 9 => {
                // twin drops on the rim of the ear
                s.arc(GOLD, origin, 0.689, 0.699, 0., TAU, 0.064, 16);
                s.arc(GOLD, vec3(0., -0.838, 0.), 0.183, 0.228, 0., TAU, 0.061, 8);
                let length = if i == 2 { 3.93 } else { 2.41 };
                let top = vec3(0., -1.06, 0.002);
                let shoulder = vec3(0., -1.628, 0.048);
                let tip = vec3(0., -length, 0.287);
                let jumps = s.piece.groups.iter().map(|g| g.triangles.len()).collect::<Vec<_>>();
                s.tube(SILVER, top, shoulder, 0.053, 0.381, 10);
                s.tube(GLASS, shoulder, tip, 0.381, 0.024, 6);
                s.line(GOLD, shoulder + Vec3::Z * 0.381, tip, 0.031);
                s.gem(PEARL, tip, 0.137, 0.177, 0.126, 9);
                if i == 2 {
                    for (g, k) in s.piece.groups.iter_mut().zip(jumps) {
                        for c in g.triangles[k..].iter_mut().flatten() {
                            c.uv[0] -= 36.;
                        }
                    }
                }
            }
            3 => {
                // the compass rose on a watchman's cap
                for j in 0..8 {
                    let a = TAU * (j as f32) / 8.;
                    let d = vec3(a.cos(), a.sin(), 0.);
                    s.tube(
                        if j % 2 == 0 { GOLD } else { SILVER },
                        d * 0.52,
                        d * if j % 2 == 0 { 1.51 } else { 0.972 },
                        0.182,
                        0.017,
                        4,
                    );
                }
            }
            4 => {
                for j in 0..3 {
                    let x = (j as f32 - 1.) * 0.441;
                    let h = 1.497 - 0.714 * x.abs();
                    s.tube(GOLD, vec3(x, -0.324, 0.), vec3(x, -h, 0.), 0.076, 0.197, 7);
                    s.gem(BRASS, vec3(x, -h - 0.172, 0.), 0.121, 0.165, 0.14, 6);
                }
            }
            5 => {
                for j in 0..5 {
                    let a = TAU * (j as f32) / 5.;
                    let d = vec3(a.cos(), a.sin(), 0.);
                    s.gem(PEARL, d * 0.822, 0.376, 0.339, 0.185, 6);
                }
            }
            6 => {
                // bound quill across the dark ribbon
                let d = vec3(0.537, 0.805, 0.131);
                s.line(GOLD, -d * 1.88, d * 2.61, 0.066);
                for j in 0..6 {
                    let v = d * (0.472 + j as f32 * 0.272);
                    s.tube(SILVER, v, v + vec3(-0.236, 0.857, 0.066), 0.135, 0.016, 4);
                    s.tube(GOLD, v, v + vec3(0.609, 0.242, 0.086), 0.136, 0.018, 4);
                }
            }
            7 => {
                s.line(GOLD, vec3(-0.877, 0., 0.186), vec3(0.887, 0., 0.186), 0.064);
                s.gem(SILVER, vec3(0., -0.889, 0.129), 0.244, 0.671, 0.171, 4);
            }
            _ => {
                s.gem(GLASS, vec3(0., -1.095, 0.194), 0.37, 0.871, 0.31, 6);
            }
        }
    }
}
