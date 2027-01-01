//! The two local gulls share their bill and body profile with the wide
//! spirals over town. Coordinates run stern to bill along local +Z.
use super::{islands::QUAY, mesh::*};
use glam::{Vec3, vec3};
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const WHITE: u32 = 0xf4ede1;
const GRAY: u32 = 0x96a4b4;
const INK: u32 = 0x252e3f;
const BEAK: u32 = 0xe29738;
const RUST: u32 = 0xa34824;
pub fn perch(i: usize) -> (Vec3, f32, f32) {
    if i == 0 {
        (QUAY + vec3(-5.72, 2.754, -2.911), 1.016, 0.869)
    } else {
        (QUAY + vec3(8.3, 2.565, -4.47) + Y.cross(rad(-0.91)) * 0.794, -1.493, 1.071)
    }
}
pub fn neck(i: usize) -> Vec3 {
    let (p, a, s) = perch(i);
    p + (Y * 0.384 + rad(a) * 0.169) * s
}
struct Bird {
    p: Vec3,
    f: Vec3,
    x: Vec3,
    y: Vec3,
    body: u32,
    head: u32,
    rest: bool,
}
impl Bird {
    fn q(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.p + self.x * x + self.y * y + self.f * z
    }
    fn shape(&self, b: &mut Builder, profile: &[(f32, f32, f32, f32)], c: u32, side: f32) {
        let count = if self.rest { 16 } else { 9 };
        for pair in profile.windows(2) {
            let at = |k: (f32, f32, f32, f32), i: usize| {
                let a = circle(i, count);
                self.q(side + a.cos() * k.2, k.1 + a.sin() * k.3, k.0)
            };
            for i in 0..count {
                let (a, d) = (at(pair[0], i), at(pair[0], i + 1));
                let (v, w) = (at(pair[1], i), at(pair[1], i + 1));
                let n = (d - a).cross(v - a).normalize_or(Y);
                let col = if n.dot(Y) < -0.49 { tint(c, 0.821) } else { c };
                b.poly(&[a, d, w, v], n, col);
            }
        }
    }
    fn geometry(&self, b: &mut Builder) {
        let body = self.body;
        let head = self.head;
        let flying = if self.rest { 0. } else { 1. };
        let bill = 0.378 - 0.054 * flying;
        self.shape(
            b,
            &[
                (-0.34, 0.296, 0.016, 0.011),
                (-0.189, 0.263, 0.069, 0.065),
                (-0.047, 0.251, 0.116, 0.1),
                (0.068, 0.25, 0.129, 0.119),
                (0.173, 0.279, 0.082, 0.103),
                (0.227, 0.329, 0.055, 0.054),
                (0.245, 0.339, 0.002, 0.003),
            ],
            body | WHITE,
            0.,
        );
        self.shape(
            b,
            &[
                (0.078, bill - 0.033, 0.003, 0.006),
                (0.118, bill - 0.014, 0.068, 0.082),
                (0.169, bill + 0.012, 0.086, 0.093),
                (0.222, bill + 0.017, 0.079, 0.091),
                (0.277, bill + 0.014, 0.059, 0.052),
                (0.292, bill, 0.007, 0.009),
            ],
            head | WHITE,
            0.,
        );
        self.shape(
            b,
            &[
                (0.249, bill + 0.008, 0.042, 0.034),
                (0.318, bill + 0.003, 0.024, 0.024),
                (0.391, bill - 0.008, 0.012, 0.021),
                (0.404, bill - 0.025, 0.002, 0.002),
            ],
            head | BEAK,
            0.,
        );
        for s in [-1., 1.] {
            if self.rest {
                let eye = self.q(0.076 * s, bill + 0.032, 0.231);
                for (r, k, c) in [(0.021, 0.001, 0xc28d46), (0.016, 0.006, 0x211818), (0.005, 0.012, WHITE)] {
                    let q =
                        eye + self.x * k * s + if c == WHITE { self.y * 0.005 + self.f * 0.005 } else { Vec3::ZERO };
                    for j in 0..10 {
                        let end = |i| q + (self.y * circle(i, 10).sin() + self.f * circle(i, 10).cos()) * r;
                        b.poly(&[q, end(j), end(j + 1)], self.x.normalize() * s, head | c);
                    }
                }
                let q = self.q(0.022 * s, bill, 0.339);
                b.beam(q - self.f * 0.05, q + self.f * 0.046 - self.y * 0.009, 0.004, head | RUST);
                b.crystal(self.q(0.013 * s, bill - 0.029, 0.37), 0.007, 0.017, head | RUST);
                let toe = self.q(0.049 * s, 0.009, 0.019);
                let knee = toe + self.y * 0.061 - self.f * 0.036;
                b.beam(toe, knee, 0.017, body | BEAK);
                b.beam(knee, self.q(0.053 * s, 0.175, 0.029), 0.019, body | BEAK);
                for j in -1..=1 {
                    let end = toe + self.f * 0.057 + self.x * 0.039 * j as f32;
                    b.beam(toe, end, 0.012, body | BEAK);
                    b.beam(end, end - self.y * 0.023 + self.f * 0.005, 0.011, body | RUST);
                }
                self.shape(
                    b,
                    &[
                        (-0.341, 0.311, 0.006, 0.006),
                        (-0.215, 0.293, 0.022, 0.042),
                        (-0.018, 0.289, 0.044, 0.069),
                        (0.064, 0.29, 0.041, 0.062),
                        (0.126, 0.302, 0.008, 0.006),
                    ],
                    body | GRAY,
                    s * 0.09,
                );
                for i in 0..6 {
                    let t = i as f32 / 5.;
                    let q = self.q(0.134 * s, 0.244 + 0.087 * t, 0.04);
                    let e = self.q(s * (0.111 - 0.037 * t), 0.259 + 0.073 * t, -0.258 - 0.092 * t);
                    let w = self.y * 0.011;
                    b.poly(
                        &[q, e - w, e + w],
                        self.x.normalize() * s,
                        body | if i % 2 == 0 { 0x85939f } else { 0x9cacb9 },
                    );
                    b.poly(&[e + w, e - w, e - self.f * 0.109 + w * 0.453], self.x.normalize() * s, body | INK);
                }
            } else {
                let wing = body + (1 << 24);
                // Taper from the cambered inner wing through the wrist.
                // The flight feathers fan out from a shared trailing edge.
                let section = |span: f32, chord: f32| {
                    let t = span;
                    let u = (span - 0.421).max(0.) * 1.724;
                    let high = 0.293 + 0.144 * (t * 2.81).sin() - 0.062 * u;
                    let lead = 0.137 + 0.071 * (t * 3.97).sin() - 0.261 * u * u;
                    let width = (0.289 - 0.097 * t + 0.047 * (t * 5.897).sin()) * (1. - 0.913 * u * u);
                    let camber = 0.027 * (chord * std::f32::consts::PI).sin();
                    self.q(s * (0.068 + 0.937 * span), high + camber - 0.024 * chord, lead - chord * width)
                };
                for j in 0..16 {
                    let a = j as f32 / 16.;
                    let e = a + 1. / 16.;
                    let c = if j >= 13 {
                        INK
                    } else if j >= 11 {
                        0x4d5c74
                    } else if j <= 4 {
                        0xc8d2da
                    } else {
                        GRAY
                    };
                    for k in 0..3 {
                        let u = k as f32 / 3.;
                        let v = u + 1. / 3.;
                        let face = [section(a, u), section(e, u), section(e, v), section(a, v)];
                        let n = (face[1] - face[0]).cross(face[3] - face[0]).normalize_or(Y) * s;
                        let col = if k == 0 && j < 11 { 0xe2e8ed } else { c };
                        b.poly(&face, n, wing | col);
                    }
                    let base = section(a, 0.657);
                    let q = section(e, 0.657);
                    let centre = section(a + 0.037, 0.961);
                    let len = 0.041 + 0.061 * a;
                    let dh = self.x * s * len * a;
                    let edge = centre - self.f * len + dh;
                    let front = section(a, 0.933) + dh - self.f * len * 0.641;
                    let aft = section(e, 0.933) + dh - self.f * len * 0.691;
                    let col = if j > 8 {
                        INK
                    } else if j % 2 == 0 {
                        0xece7d7
                    } else {
                        0xd1d9d7
                    };
                    b.poly(&[base, q, aft, front], Y, wing | col);
                    b.poly(&[front, aft, edge], Y, wing | if j == 10 || j == 14 { WHITE } else { col });
                }
                let eye = self.q(0.077 * s, bill + 0.036, 0.226);
                b.crystal(eye, 0.014, 0.029, head | 0x281e19);
            }
        }
        let tail = self.q(0., 0.298, -0.176);
        for j in -3..=3 {
            let t = j as f32 / 3.;
            let v = self.q(t * 0.123, 0.302 - 0.021 * t * t, -0.416 + 0.033 * t * t);
            b.poly(
                &[tail, v - self.x * 0.023, v + self.x * 0.023],
                Y,
                body | if j % 2 == 0 { WHITE } else { 0xc6cfd6 },
            );
        }
    }
}
pub fn build(b: &mut Builder, rng: &mut Rng) {
    for i in 0..2 {
        let (p, a, s) = perch(i);
        Bird {
            p,
            f: rad(a) * s,
            x: Y.cross(rad(a)) * s,
            y: Y * s,
            body: 128 << 24,
            head: (129 + i as u32) << 24,
            rest: true,
        }
        .geometry(b);
    }
    for seed in 0..19 {
        let size = rng.range(0.52, 0.83);
        let body = (132 + seed * 3) << 24;
        Bird { p: vec3(0., 0., -66.), f: Z * size, x: X * size, y: Y * size, body, head: body, rest: false }
            .geometry(b);
    }
}
