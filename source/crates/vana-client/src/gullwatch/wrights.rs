//! Railing, shutter and lamp details for the town streets. The bronze curves
//! in the ironwork follow the neck of the Everglass. Keep the story glass
//! on the three lights below the beacon free of additional fittings.
use super::{atelier::*, mesh::*, town::Id};
use glam::Vec3;
const Y: Vec3 = Vec3::Y;
const CAST: u32 = 0x04304149;
const GILT: u32 = 0x03d3ab67;
const VERDIGRIS: u32 = 0x03457573;
impl Builder {
    pub(super) fn brass_lantern(&mut self, p: Vec3, s: f32, lit: bool, story: bool) {
        let at = |y: f32| p + Y * y * s;
        self.drum(at(0.557), 0.171 * s, 0.041 * s, 8, TRIM);
        self.drum(at(1.523), 0.179 * s, 0.039 * s, 8, TRIM);
        self.frieze(at(0.704), 0.166 * s, 0.188 * s, 8, INLAY, 4.);
        self.frieze(at(1.662), 0.251 * s, 0.092 * s, 8, BRAID, 8.);
        self.cone(at(1.701), 0.227 * s, 0.384 * s, 0.084 * s, 8, TRIM);
        self.cone(at(2.425), 0.263 * s, 0.379 * s, 0.061 * s, 8, CAST);
        self.drum(at(2.517), 0.451 * s, 0.028 * s, 8, GILT);
        self.cone(at(2.532), 0.471 * s, 0.337 * s, 0.102 * s, 8, TILE);
        self.drum(at(2.824), 0.169 * s, 0.031 * s, 8, TRIM);
        self.drum(at(2.907), 0.096 * s, 0.033 * s, 8, CAST);
        for i in 0..8 {
            let a = rad(circle(i, 8));
            let c = rad(circle(i + 1, 8));
            let f = (a + c).normalize();
            let x = Y.cross(f);
            let rib = at(2.546) + a * 0.465 * s;
            self.beam(rib, at(2.923) + a * 0.073 * s, 0.019 * s, TRIM);
            let bottom = at(1.831);
            let top = at(2.451);
            // Eight drawn glass lights share the warm flecked panes used in
            // the archive's watch lamps. Frame only a single diamond on each.
            let k = 0.271 * s;
            self.mapped(
                &[bottom + a * k, bottom + c * k, top + c * k, top + a * k],
                f,
                if lit { LIGHT } else { 0x18ffd8a1 },
                &[[73., 1.], [74., 1.], [74., 0.], [73., 0.]],
            );
            self.beam(bottom + a * 0.273 * s, top + a * 0.273 * s, 0.019 * s, CAST);
            if !story {
                let mid = at(2.141) + f * 0.257 * s;
                let v = x * 0.101 * s;
                let u = Y * 0.193 * s;
                for k in [-1., 1.] {
                    self.beam(mid + u, mid + v * k, 0.011 * s, TRIM);
                    self.beam(mid - u, mid + v * k, 0.011 * s, TRIM);
                }
                self.poly(&[mid + u * 0.36, mid + v * 0.311, mid - u * 0.36, mid - v * 0.311], f, GILT);
            }
        }
    }
    pub(super) fn parapet(&mut self, o: Vec3, along: Vec3, k: f32) {
        let f = along.normalize();
        let x = Y.cross(f).normalize() * k;
        let up = f.cross(x) * k;
        let corner = o + Y * 0.481;
        for j in [-1., 1.] {
            let point = corner + along * 0.342 * j;
            self.beam(point - up * 0.326, point + up * 0.47, 0.037, CAST);
            self.beam(point + up * 0.23, corner + along * 0.241 * j + up * 0.449, 0.023, TRIM);
            self.beam(point + up * 0.248, corner + along * 0.428 * j + up * 0.461, 0.023, TRIM);
            let outside = corner + along * 0.211 * j;
            for h in [-1., 1.] {
                let inside = corner + along * 0.101 * j + up * 0.14 * h;
                self.beam(outside + up * (if h > 0. { 0.458 } else { -0.318 }), inside, 0.034, TRIM);
                self.beam(inside, corner + up * 0.019 * h, 0.023, VERDIGRIS);
            }
        }
        self.beam(o + Y * 0.996 - along * 0.502, o + Y * 0.996 + along * 0.502, 0.092, CAST);
        self.beam(o + Y * 1.044 - along * 0.501, o + Y * 1.044 + along * 0.501, 0.029, GILT);
        // Diamond boss set close to the rail so it is flush on either side.
        let v = o + Y * 0.511;
        for j in [-1., 1.] {
            let d = v + x * 0.094 * j;
            self.panel(d, (f + up) * 0.091, (up - f) * 0.091 * k * j, INLAY, 1., 1.);
        }
    }
    pub(super) fn shutter(&mut self, centre: Vec3, f: Vec3, w: f32, tint: u32, id: Id) {
        let x = Y.cross(f);
        let at = |u: f32, h: f32, d: f32| centre + x * u + Y * h + f * d;
        let half = w * 0.5 - 0.187;
        let wood = 0x0e744534;
        let slats = 12;
        let width = 2. * half / slats as f32;
        for j in 0..slats {
            let p = at((j as f32 + 0.5) * width - half, 1.083, 0.019);
            self.box_axes(p, x * (width * 0.484), Y * 1.076, f * 0.018, if j % 2 == 1 { 0x0e6b4639 } else { wood });
        }
        for h in [0.173, 0.68, 1.931, 2.166] {
            self.box_axes(at(0., h, 0.078), x * (half + 0.07), Y * 0.058, f * 0.041, wood);
            self.beam(at(-half, h - 0.041, 0.127), at(half, h - 0.041, 0.127), 0.022, TRIM);
        }
        self.panel(at(0., 0.457, 0.061), x * (half - 0.02), Y * 0.173, MARQUETRY, 7., 1.);
        self.panel(at(0., 2.05, 0.061), x * half, Y * 0.071, BRAID, 11., 1.);
        for k in [-1., 1.] {
            for j in [0.69, half - 0.029] {
                self.box_axes(at(k * j, 1.071, 0.065), x * 0.051, Y * 1.113, f * 0.059, wood);
                for h in [0.17, 0.68, 1.935, 2.166] {
                    self.box_axes(at(k * j, h, 0.131), x * 0.089, Y * 0.068, f * 0.011, CAST);
                    self.crystal(at(k * j, h - 0.043, 0.154), 0.041, 0.091, GILT);
                }
            }
            let u = (half + 0.66) * 0.5;
            self.panel(at(k * u, 1.329, 0.061), x * (half - 0.788) * 0.5, Y * 0.55, SCREEN, 1., 2.);
            self.beam(at(k * (half - 0.088), 0.731, 0.076), at(k * 0.74, 1.881, 0.076), 0.081, wood);
            self.panel(at(k * u, 1.314, 0.127), x * 0.123, Y * 0.123, ROSACE, 1., 1.);
        }
        self.panel(at(0., 1.312, 0.059), x * 0.641, Y * 0.553, tint, 1., 1.);
        self.panel(at(0., 1.312, 0.061), x * 0.527, Y * 0.527, ROSACE, 1., 1.);
        let n = at(0., 1.312, 0.121);
        self.arc(n, x, Y, 0.477, 0.505, 0.046, 0., std::f32::consts::TAU, 32, GILT);
        // Shop carving is taken from the same design as the hanging sign.
        super::stock::stamp(self, n, f, id, tint);
    }
}
