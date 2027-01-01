use super::mesh::*;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
impl Builder {
    // The same star appears as a lamp mount, a clock hand and the crest of the beacon.
    pub fn wheel(&mut self, p: Vec3, a: f32, r: f32, tilt: f32) {
        let x = rad(a + PI * 0.5);
        let y = Y * tilt.cos() + rad(a) * tilt.sin();
        // A single rigid axis per dial keeps the minute marks on the rim.
        let rotating = p.x.abs() < 0.01 && p.z >= -630.1 && p.z <= 50. && self.walk.wheels.len() < 8;
        let bias = if rotating {
            let i = self.walk.wheels.len();
            let speed = if tilt < 0. {
                -0.036
            } else if r < 2.5 {
                0.089
            } else {
                0.057
            };
            self.walk.wheels.push((game(p), game(x).cross(game(y)).normalize(), speed));
            (30 + 4 * i as u32) << 24
        } else {
            0
        };
        for (r0, r1, w, c) in [
            (0.84, 0.88, 0.036, TRIM),
            (0.89, 0.97, 0.065, SLATE),
            (0.97, 0.981, 0.075, GLOW),
            (0.982, 1., 0.092, TRIM),
        ] {
            self.arc(p, x, y, r0 * r, r1 * r, w * r, 0., TAU, 80, c + bias);
        }
        for i in 0..60 {
            let theta = circle(i, 60);
            let out = y * theta.cos() + x * theta.sin();
            let side = x * theta.cos() - y * theta.sin();
            let c = (if i % 5 == 0 { GLOW } else { TRIM }) + bias;
            let k = if i % 5 == 0 { 0.072 } else { 0.037 };
            self.box_axes(p + out * r * 0.928, side * r * 0.009, out * r * k, side.cross(out) * r * 0.039, c);
            if i % 5 == 0 {
                let q = p + out * r;
                self.poly(
                    &[q - side * r * 0.049, q + out * r * if i % 15 == 0 { 0.26 } else { 0.1 }, q + side * r * 0.049],
                    side.cross(out),
                    TRIM + bias,
                )
            }
        }
    }
    pub fn spire(&mut self, p: Vec3, r: f32, h: f32) {
        self.cone(p, r, 0.72 * r, 0.55 * h, 10, STONE);
        let o = p + Y * h * 0.55;
        self.cone(o, 0.72 * r, 0.24 * r, 0.28 * h, 10, PALE);
        self.cone(o + Y * 0.28 * h, 0.24 * r, 0., 0.19 * h, 10, TRIM);
        for i in 0..5 {
            let a = circle(i, 5);
            let a0 = rad(a) * r;
            self.beam(p + a0, o + a0 * 0.72, 0.13 * r, SLATE);
            self.beam(o + a0 * 0.72, o + a0 * 0.24 + Y * 0.28 * h, 0.11 * r, TRIM);
        }
        for (k, w, s, c) in [
            (0., 1.18, 0.062, SLATE),
            (0.061, 1.12, 0.015, TRIM),
            (0.42, 0.96, 0.026, SLATE),
            (0.446, 0.93, 0.009, GLOW),
            (0.455, 0.93, 0.008, TRIM),
            (0.55, 0.83, 0.043, SLATE),
            (0.593, 0.72, 0.009, GLOW),
        ] {
            self.drum(p + Y * h * k, w * r, s * h, 10, c)
        }
    }
    pub fn beacon(&mut self, p: Vec3) {
        self.block(p, 5.5, 42.);
        for i in 0..5 {
            self.drum(p + Y * i as f32 * 0.2, 5.58 - 0.3 * i as f32, 0.205, 40, if i == 3 { TRIM } else { PALE });
        }
        self.cone(p + Y, 4.4, 2.65, 15., 16, STONE);
        for (k, r, h, c) in [
            (1., 4.46, 1.23, SLATE),
            (2.23, 4.6, 0.18, TRIM),
            (2.42, 4.39, 0.09, GLOW),
            (7.7, 4., 0.65, SLATE),
            (8.35, 4.08, 0.17, TRIM),
            (8.53, 3.97, 0.14, GLOW),
            (14., 3.18, 0.53, SLATE),
            (14.5, 3.3, 0.27, TRIM),
            (14.74, 3.23, 0.17, GLOW),
            (16., 4.4, 0.42, SLATE),
            (16.42, 4.48, 0.17, TRIM),
            (16.59, 4.59, 0.37, PALE),
            (16.96, 4.4, 0.15, GLOW),
        ] {
            self.drum(p + Y * k, r, h, 16, c)
        }
        self.cone(p + Y * 14.9, 3.15, 4.46, 1.12, 16, PALE);
        for i in 0..8 {
            let a = circle(i, 8);
            let d = rad(a);
            let q = p + d * 4.25;
            if i != 4 {
                self.beam(q + Y * 2.5, p + d * 3.0 + Y * 14., 0.58, PALE);
                self.spire(q + Y * 1., 0.67, 9.);
            }
            self.beam(p + d * 3.0 + Y * 15., p + d * 4.2 + Y * 16., 0.38, TRIM);
            let v = rad(a + PI / 8.);
            self.beam(p + v * 3.94 + Y * 3., p + v * 3.45 + Y * 7.55, 0.39, LIGHT);
            self.beam(p + v * 3.36 + Y * 8.65, p + v * 2.82 + Y * 13.75, 0.26, GLOW);
        }
        let lantern = p + Y * 17.1;
        self.drum(lantern, 2.76, 0.4, 16, TRIM);
        // One real lighthouse above town. The Mothercrystal is the only
        // large blue stone on the axis from the landing.
        self.drum(lantern + Y * 0.43, 1.46, 0.85, 12, SLATE);
        self.cone(lantern + Y * 1.28, 1.46, 1.84, 0.43, 12, TRIM);
        self.drum(lantern + Y * 1.71, 1.53, 3.34, 12, LIGHT);
        for i in 0..12 {
            let at = lantern + rad(circle(i, 12)) * 1.55;
            self.beam(at + Y * 1.66, at + Y * 5.18, 0.098, SLATE);
        }
        for h in [1.74, 3.38, 5.04] {
            self.drum(lantern + Y * h, 1.63, 0.10, 12, TRIM);
        }
        self.cone(lantern + Y * 5.14, 1.97, 0.77, 1.12, 12, TILE);
        self.drum(lantern + Y * 6.26, 0.77, 0.84, 12, SLATE);
        self.wheel(lantern + Y * 3.26, -0.22, 3.78, 0.19);
        for i in 0..4 {
            let d = rad(circle(i, 4) + PI * 0.25);
            self.spire(lantern + d * 3.67, 0.57, 9.4);
        }
        let crown = lantern + Y * 7.1;
        self.cone(crown, 2.9, 3.45, 0.82, 16, SLATE);
        self.drum(crown + 0.82 * Y, 3.48, 0.26, 16, TRIM);
        self.cone(crown + 1.08 * Y, 3.33, 1.62, 3.89, 16, TILE);
        self.spire(crown + Y * 4.85, 1.55, 8.52);
        self.wheel(p + Y * 21., -0.28, 7.4, 0.16);
    }
    pub fn gate(&mut self, p: Vec3, a: f32) {
        self.arch(p, a, 2.94, 3.22, 1.19);
        self.wheel(p + Y * 2.86, a, 2.19, 0.);
        self.wall(p, 3.76, 0.27, 5.1, a);
        let f = rad(a);
        let side = Y.cross(f);
        // Hourglass on the exit is recognisable all the way across the quay.
        let dial = p + Y * 2.86;
        self.arc(dial, side, Y, 1.648, 1.706, 0.102, 0., TAU, 64, TRIM);
        self.arc(dial, side, Y, 1.726, 1.771, 0.054, 0., TAU, 64, 0xf396d1de);
        self.panel(dial, side * 1.697, Y * 1.697, super::atelier::paint(43), 1., 1.);
        for i in 0..12 {
            let t = circle(i, 12);
            let d = Y * t.cos() + side * t.sin();
            let k = side * t.cos() - Y * t.sin();
            self.box_axes(dial + d * 1.727, d * 0.128, k * 0.043, f * 0.083, TRIM);
        }
        self.compass(p + Y * 0.02, 2.1);
        for k in [-1., 1.] {
            let q = p + rad(a + PI * 0.5) * k * 2.95;
            self.spire(q + Y * 3.2, 0.6, 4.5);
            self.crystal(p + Y * 0.14 + rad(a + PI * 0.5) * k * 1.37, 0.16, 0.64, GLOW)
        }
    }
    pub fn fountain(&mut self, p: Vec3, r: f32) {
        self.block(p, r, 1.1);
        self.drum(p, r, 0.21, 36, SLATE);
        self.drum(p + Y * 0.22, r * 0.94, 0.29, 36, STONE);
        self.ring(p + Y * 0.5, r * 0.91, 0.31, 0.19, 36, TRIM);
        self.ring(p + Y * 0.62, r * 0.91, 0.41, 0.17, 36, PALE);
        self.drum(p + Y * 0.51, r * 0.89, 0.04, 36, WATER);
        self.drum(p + Y * 0.55, r * 0.23, 0.57, 12, PALE);
        self.cone(p + Y * 1.12, r * 0.23, r * 0.49, 0.37, 12, TRIM);
        self.drum(p + Y * 1.49, r * 0.5, 0.13, 36, PALE);
        self.drum(p + Y * 1.62, r * 0.49, 0.05, 36, WATER);
        super::basin::trim(self, p);
        self.frieze(p + Y * 0.23, r * 0.945, 0.2, 72, super::atelier::BRAID, 36.);
        self.border(p + Y * 0.708, r * 0.91 - 0.17, 0.34, 72, super::atelier::INLAY, 48.);
        self.walk.lamps.push((p + Y * 2.62, -8.15));
    }
    pub fn spill(&mut self, p: Vec3, a: f32, w: f32) {
        let x = rad(a + PI * 0.5);
        let d = rad(a);
        // A single open spillway. The water and the falling sheet share
        // one edge. Only the masonry has vertical sides.
        let lip = 0.314;
        let front = p + d * 0.326 + Y * lip;
        let rear = p - d * 1.78 + Y * lip;
        let edge = x * (0.5 * w);
        self.bx(p - d * 0.744 + Y * 0.019, vec3(w + 0.16, 0.402, 2.124), a, SLATE);
        self.mapped(&[rear - edge, rear + edge, front + edge, front - edge], Y, WATER,
                    &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]]);
        self.cascade(front, d, w, 53., 2.1, 0.19);
        let back = p - d * 1.912;
        self.bx(back + Y * 0.32, vec3(w + 0.77, 0.812, 0.34), a, STONE);
        self.bx(back + Y * 0.756, vec3(w + 0.83, 0.084, 0.451), a, SLATE);
        self.bx(back + Y * 0.686, vec3(w + 0.774, 0.044, 0.361), a, TRIM);
        for j in -2..=2 {
            let slot = back + x * (j as f32 * w * 0.18) + d * 0.179;
            self.bx(slot + Y * 0.407, vec3(w * 0.148, 0.203, 0.021), a, 0x04162329);
            self.bx(slot + Y * 0.524, vec3(w * 0.157, 0.034, 0.067), a, TRIM);
            for k in [-1., 0., 1.] {
                self.bx(slot + x * k * 0.109 + Y * 0.404, vec3(0.022, 0.211, 0.067), a, TRIM);
            }
        }
        for k in [-1., 1.] {
            let q = p + x * k * (w * 0.5 + 0.169);
            self.bx(q - d * 0.736 + Y * 0.232, vec3(0.36, 0.72, 2.234), a, PALE);
            self.bx(q - d * 0.736 + Y * 0.621, vec3(0.396, 0.074, 2.248), a, SLATE);
            self.pier(q, 1.28)
        }
        self.wall(p - d * 0.872, w + 0.73, 2.45, 0.81, a)
    }
}
