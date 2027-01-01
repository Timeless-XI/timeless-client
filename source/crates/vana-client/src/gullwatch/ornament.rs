//! Hand-drawn profiles shared by the conservatory, small drum houses,
//! observatory annexes and the Sunfall belfry. All bearings are in radians.
use super::{atelier::*, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
pub const VERMILION: u32 = 0x0fa04d39;
pub const JADE: u32 = 0x0f337678;
pub const LAPIS: u32 = 0x0f3a5866;
pub const OAK: u32 = 0x0e6d4630;
pub const HONEY: u32 = 0x03d09d58;
pub const MARL: u32 = 0x02e4cca4;
pub const CYAN: u32 = 0x1238b7c4;
impl Builder {
    pub fn pendant(&mut self, p: Vec3, length: f32, s: f32, c: u32) {
        let q = p - Y * length;
        self.beam(p, q, 0.024 * s, SLATE);
        self.walk.lamps.push((q - Y * 0.42 * s, 2.98 * s));
        self.cone(q, 0.045 * s, 0.29 * s, -0.18 * s, 8, TRIM);
        self.drum(q - Y * 0.21 * s, 0.297 * s, 0.047 * s, 8, SLATE);
        // Recessed mica shades with a darker painted lip at each end.
        let gilt = 0x03dbb76e;
        let wire = 0x03715539;
        for j in 0..8 {
            let d = rad(circle(j, 8));
            let e = rad(circle(j + 1, 8));
            let u = (d + e).normalize();
            let base = q + (d * 0.246 - Y * 0.19) * s;
            let sole = q + (d * 0.201 - Y * 0.669) * s;
            self.mapped(
                &[
                    q + (d * 0.24 - Y * 0.19) * s,
                    q + (e * 0.24 - Y * 0.19) * s,
                    q + (e * 0.193 - Y * 0.665) * s,
                    q + (d * 0.193 - Y * 0.665) * s,
                ],
                (u - Y * 0.098).normalize(),
                c,
                &[[73., 0.], [74., 0.], [74., 1.], [73., 1.]],
            );
            self.beam(base, sole, 0.026 * s, wire);
            self.beam(q + (d * 0.035 + Y * 0.007) * s, q + (d * 0.298 - Y * 0.172) * s, 0.019 * s, gilt);
            self.beam(q + (d * 0.225 - Y * 0.683) * s, q + (d * 0.049 - Y * 0.814) * s, 0.016 * s, wire);
            let crown = q + (u * 0.226 - Y * 0.351) * s;
            let toe = q + (u * 0.199 - Y * 0.536) * s;
            self.beam(base - Y * 0.042 * s, crown, 0.009 * s, gilt);
            self.beam(q + (e * 0.244 - Y * 0.232) * s, crown, 0.009 * s, gilt);
            self.beam(q + (d * 0.204 - Y * 0.619) * s, toe, 0.009 * s, gilt);
            self.beam(q + (e * 0.204 - Y * 0.619) * s, toe, 0.009 * s, gilt);
            if s > 0.797 {
                self.pin(crown, u * s * 0.014, s * 0.016, if j % 2 == 0 { LAPIS } else { TRIM });
                self.beam(crown, q + (u * 0.233 - Y * 0.191) * s, 0.008 * s, wire);
                self.beam(toe, q + (u * 0.195 - Y * 0.651) * s, 0.008 * s, wire);
            }
        }
        for (r, y, w, metal) in [
            (0.049, 0.002, 0.028, wire),
            (0.303, 0.171, 0.011, gilt),
            (0.286, 0.21, 0.012, wire),
            (0.233, 0.634, 0.011, gilt),
            (0.231, 0.69, 0.01, gilt),
            (0.058, 0.814, 0.018, gilt),
        ] {
            self.ring(q - Y * y * s, s * r, s * 0.021, s * w, 8, metal);
        }
        if length > s * 0.385 {
            self.cone(p - Y * 0.092 * s, 0.039 * s, 0.12 * s, 0.091 * s, 10, TRIM);
            self.drum(q + Y * 0.064 * s, s * 0.062, s * 0.052, 10, wire);
            self.crystal(q + Y * 0.094 * s, 0.038 * s, 0.118 * s, gilt);
        }
        self.drum(q - Y * 0.69 * s, 0.235 * s, 0.057 * s, 8, SLATE);
        self.cone(q - Y * 0.69 * s, 0.213 * s, 0.046 * s, -0.12 * s, 8, TRIM);
        self.crystal(q - Y * 1.014 * s, 0.069 * s, 0.198 * s, HONEY);
    }
    // Lobed intrados with a second, raised copper edge. The spandrel fills
    // the space up to the flat beam, including its underside.
    pub fn arcade(&mut self, p: Vec3, x: Vec3, r: f32, h: f32, depth: f32, c: u32) {
        let f = x.cross(Y).normalize();
        let at = |t: f32| {
            let j = t * PI * 0.5;
            let scallop = 1. - 0.056 * (j * 7.).cos().abs().powi(4);
            let climb = 0.82 * j.cos() + 0.18 * (1. - t.abs()).powi(3);
            p + (x * (r * (0.942 * j.sin() + 0.058 * t)) + Y * h * climb) * scallop
        };
        let mut last = at(-1.);
        for j in 1..=42 {
            let q = at(2. * j as f32 / 42. - 1.);
            let a = last;
            let b = q;
            let aa = a.with_y(p.y + h + 0.166);
            let bb = b.with_y(p.y + h + 0.166);
            let dx = f * depth * 0.5;
            let edge = (b - a).cross(f).normalize_or(-Y);
            self.poly(&[a - dx, b - dx, b + dx, a + dx], edge, TRIM);
            for k in [-1., 1.] {
                let d = dx * k;
                self.poly(&[a + d, b + d, bb + d, aa + d], f * k, c);
                let out = d + f * k * 0.012;
                self.poly(&[a + out, b + out, b + out + Y * 0.067, a + out + Y * 0.067], f * k, HONEY);
            }
            last = q;
        }
        for k in [-1., 1.] {
            let d = f * (0.5 * depth + 0.021) * k;
            for j in [-1., 1.] {
                let span = 0.132 * r.min(h);
                let q = p + x * r * 0.73 * j + Y * (h * 0.866) + d;
                self.panel(q, x * span, Y * span, ROSACE, 1., 1.);
            }
            let d = d + Y * (h + 0.17);
            self.panel(p + d, x * r, Y * 0.089, BRAID, (r * 3.8).round(), 1.);
        }
    }
    pub fn grille(&mut self, p: Vec3, x: Vec3, y: Vec3, light: bool) {
        if light {
            self.lodging(p, x, y);
            return;
        }
        let (w, h) = (x.length(), y.length());
        self.panel(
            p,
            x,
            y,
            if light { CASEMENT } else { SCREEN },
            (w * 2.1).max(1.).round(),
            (h * 2.1).max(1.).round(),
        );
        for k in [-1., 1.] {
            self.beam(p + x * k - y, p + x * k + y, 0.076, OAK);
            self.beam(p - x + y * k, p + x + y * k, 0.089, OAK);
        }
    }
    pub fn tiled_roof(&mut self, p: Vec3, r: f32, h: f32, n: usize, c: u32, dome: bool) {
        let dome_shape = [
            (1.04, 0.),
            (0.946, 0.097),
            (0.934, 0.208),
            (0.905, 0.38),
            (0.823, 0.565),
            (0.681, 0.73),
            (0.495, 0.843),
            (0.292, 0.921),
            (0.089, 1.),
        ];
        let bell_shape = [
            (1.04, 0.),
            (1.008, 0.052),
            (0.875, 0.119),
            (0.716, 0.225),
            (0.53, 0.387),
            (0.372, 0.568),
            (0.235, 0.767),
            (0.104, 1.),
        ];
        let shape = if dome { &dome_shape[..] } else { &bell_shape[..] };
        let panel = |j: usize, k: usize| p + rad(circle(j, n)) * r * shape[k].0 + Y * h * shape[k].1;
        let thick = (r * 0.015).clamp(0.038, 0.112);
        self.drum(p - Y * thick * 2., r * 1.036, thick * 1.98, n, OAK);
        self.drum(p - Y * thick * 1.14, r * 1.058, thick * 0.79, n, HONEY);
        self.frieze(p - Y * thick * 4.46, r * 0.925, thick * 2.54, n, BRAID, n as f32);
        for j in 0..n {
            let tinting = if j % 4 == 1 {
                1.077
            } else if j % 4 == 2 {
                0.962
            } else {
                1.
            };
            for k in 0..shape.len() - 1 {
                let (a, b, d, e) = (panel(j, k), panel(j + 1, k), panel(j, k + 1), panel(j + 1, k + 1));
                let normal = (b - a).cross(d - a).normalize_or(Y);
                self.poly(&[a, b, e, d], normal, tint(c, tinting));
                if j % 2 == 0 {
                    self.beam(a, d, thick * 0.811, TRIM);
                }
            }
            if j % 2 == 0 {
                let q = panel(j, 0);
                let side = rad(circle(j, n));
                let left = Y.cross(side);
                let tail = q + side * thick * 1.91 + Y * thick * 1.62;
                self.beam(q, tail, thick, HONEY);
                self.crystal(tail - Y * thick * 0.47, thick * 0.73, thick * 2.41, TRIM);
                self.box_axes(
                    q - Y * thick * 2.5 - side * thick * 2.01,
                    left * thick,
                    Y * thick * 1.31,
                    side * thick * 2.,
                    OAK,
                );
            }
        }
        let q = p + Y * h;
        self.cone(q - Y * thick, r * 0.125, r * 0.081, thick * 3.17, n, TRIM);
        self.drum(q + Y * thick * 2.13, r * 0.096, thick, n, SLATE);
        self.cone(q + Y * thick * 3., r * 0.085, thick * 0.36, r * 0.115, 12, HONEY);
        self.crystal(q + Y * (r * 0.108 + thick * 3.), r * 0.038, r * 0.171, TRIM);
    }
    pub fn framed_rug(&mut self, p: Vec3, f: Vec3, w: f32, h: f32, red: bool) {
        let x = Y.cross(f);
        let edge = if red { CANOPY } else { BRAID };
        self.panel(
            p,
            x * (w * 0.5),
            -f * (h * 0.5),
            if red { paint(22) } else { paint(21) },
            (w / 1.28).round().max(1.),
            (h / 1.28).round().max(1.),
        );
        for k in [-1., 1.] {
            self.panel(p + Y * 0.004 + x * (w * 0.5 - 0.077) * k, f * h * 0.5, x * 0.089, edge, (h * 1.64).round(), 1.);
            self.panel(
                p + Y * 0.005 + f * (h * 0.5 - 0.077) * k,
                x * w * 0.5,
                -f * 0.088,
                edge,
                (w * 1.64).round(),
                1.,
            );
            for j in 0..(w * 13.) as usize {
                let q = p + f * h * 0.5 * k + x * (j as f32 / 13. - w * 0.5 + 0.04);
                self.poly(&[q - x * 0.016, q + x * 0.016, q + f * 0.108 * k], Y, MARL);
            }
        }
    }
    pub fn baluster(&mut self, p: Vec3, s: f32) {
        for (y, a, b, h, c) in [
            (0., 0.18, 0.16, 0.1, SLATE),
            (0.1, 0.15, 0.071, 0.16, MARL),
            (0.26, 0.075, 0.144, 0.207, MARL),
            (0.467, 0.15, 0.145, 0.061, TRIM),
            (0.528, 0.144, 0.064, 0.193, MARL),
            (0.721, 0.068, 0.158, 0.116, MARL),
        ] {
            self.cone(p + Y * y * s, a * s, b * s, h * s, 8, c);
        }
    }
    pub fn scallop(&mut self, p: Vec3, f: Vec3, s: f32) {
        let x = Y.cross(f);
        self.arc(p, x, Y, 0.96 * s, 1.1 * s, 0.12 * s, 0., TAU, 40, HONEY);
        self.panel(p + f * 0.062 * s, x * s, Y * s, ROSACE, 1., 1.);
        self.panel(p - f * 0.062 * s, -x * s, Y * s, ROSACE, 1., 1.);
    }
    pub fn porch_light(&mut self, p: Vec3, a: f32, s: f32) {
        let z = rad(a);
        let x = Y.cross(z);
        self.bx(p, vec3(0.126, 0.58, 0.13) * s, a, TRIM);
        let tip = p + (z * 0.617 + Y * 0.224) * s;
        self.beam(p + Y * 0.23 * s, tip, 0.067 * s, OAK);
        self.beam(tip - z * 0.051 * s, p - Y * 0.179 * s, 0.061 * s, HONEY);
        self.arc(p + z * s * 0.184, x, Y, 0.082 * s, 0.108 * s, 0.018 * s, 0., TAU, 10, TRIM);
        self.pendant(tip, 0.131 * s, s * 0.88, LIGHT);
    }
}
