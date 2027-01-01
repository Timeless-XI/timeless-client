//! Sorting pigeonholes, counterweights and a letter on the point of departure.
use super::mesh::*;
use glam::{Vec3, vec3};
use std::f32::consts::TAU;
const Y: Vec3 = Vec3::Y;
const WAX: u32 = 0x02953624;
const POST: u32 = 0x0e405953;
const GOLD: u32 = 0x03d5a652;
const HIDE: u32 = 0x0e613425;
const BLACK: u32 = 0x042a3736;
const MAIL: u32 = 0x02dfcca3;
impl Builder {
    pub fn envelope(&mut self, p: Vec3, f: Vec3, s: f32, c: u32) {
        let x = Y.cross(f);
        self.box_axes(p + Y * 0.009 * s, x * 0.163 * s, Y * 0.009 * s, f * 0.096 * s, c);
        let z = p + Y * 0.019 * s;
        for k in [-1., 1.] {
            self.beam(z + x * 0.159 * k * s - f * 0.092 * s, z + f * 0.013 * s, 0.0041 * s, 0x02987753);
        }
        self.drum(z + f * 0.011 * s, 0.021 * s, 0.007 * s, 8, WAX);
    }
    pub fn parcelshelf(&mut self, p: Vec3, f: Vec3) {
        let x = Y.cross(f);
        let a = f.x.atan2(f.z);
        let mut rng = Rng(79395741);
        self.wall(p, 2.383, 0.701, 2.763, a);
        self.box_axes(p + Y * 1.221 - f * 0.276, x * 1.181, Y * 1.221, f * 0.045, HIDE);
        for sign in [-1., 1.] {
            let t = p + x * 1.143 * sign;
            self.box_axes(t + Y * 1.279, x * 0.072, Y * 1.279, f * 0.287, HIDE);
            self.box_axes(t + Y * 1.221 + f * 0.267, x * 0.046, Y * 1.191, f * 0.063, POST);
            for h in [0.072, 0.727, 2.299, 2.524] {
                self.course(t + Y * h + f * 0.263, a, 0.089, 0.163, 0.179, 0.019, TRIM);
            }
            self.herbpot(t - x * 0.151 * sign + Y * 2.551, 0.131, 4, &mut rng);
        }
        for h in [0.131, 0.443, 0.76, 2.48] {
            self.box_axes(p + Y * h, x * 1.221, Y * 0.056, f * 0.313, POST);
            self.box_axes(p + Y * h + f * 0.321, x * 1.211, Y * 0.016, f * 0.014, TRIM);
        }
        for i in 0..3 {
            for j in 0..2 {
                let q = p + x * (i as f32 - 1.) * 0.718 + Y * (0.292 + j as f32 * 0.315);
                self.box_axes(q, x * 0.343, Y * 0.117, f * 0.311, HIDE);
                self.box_axes(q + f * 0.317, x * 0.301, Y * 0.093, f * 0.014, WOOD);
                self.box_axes(q + f * 0.337, x * 0.091, Y * 0.039, f * 0.019, TRIM);
                self.box_axes(q + f * 0.356, x * 0.077, Y * 0.024, f * 0.003, MAIL);
                self.arc(q - Y * 0.043 + f * 0.382, x, Y, 0.044, 0.061, 0.017, 0., TAU, 9, TRIM);
            }
        }
        for i in 0..6 {
            let at = p + x * (i as f32 - 2.5) * 0.427;
            self.box_axes(at + Y * 1.631, x * 0.022, Y * 0.851, f * 0.276, RUSSET_WOOD);
        }
        for r in 0..5 {
            let base = p + Y * (0.907 + 0.311 * r as f32);
            self.box_axes(base, x * 1.109, Y * 0.027, f * 0.286, WOOD);
            for j in 0..5 {
                let t = base + x * (j as f32 - 2.) * 0.427;
                self.box_axes(t + f * 0.293, x * 0.078, Y * 0.032, f * 0.014, TRIM);
                self.box_axes(t + f * 0.308, x * 0.062, Y * 0.018, f * 0.003, MAIL);
                if rng.next() < 0.196 {
                    continue;
                }
                let count = rng.range(1.2, 7.97) as usize;
                for m in 0..count {
                    let loc = t + Y * (0.038 + m as f32 * 0.026) + f * rng.range(0.127, 0.211);
                    let rot = a + rng.range(-0.083, 0.081);
                    self.envelope(loc, rad(rot), 0.927, tint(MAIL, rng.range(0.697, 1.077)));
                }
                if count > 4 {
                    let mid = t + f * 0.182 + Y * (0.037 + count as f32 * 0.013);
                    self.box_axes(
                        mid,
                        x * 0.034,
                        Y * (0.009 + count as f32 * 0.013),
                        f * 0.143,
                        if j % 2 == 0 { WAX } else { POST },
                    );
                }
            }
        }
        self.panel(p + Y * 2.469 + f * 0.347, x * 1.166, Y * 0.081, super::atelier::BRAID, 7., 1.);
        self.star_clock(p + Y * 2.606 + f * 0.353, f, 0.276);
    }
    pub fn balance(&mut self, p: Vec3, a: f32, s: f32) {
        let f = rad(a);
        let x = Y.cross(f);
        self.course(p, a, 0.068 * s, 0.524 * s, 0.276 * s, 0.037 * s, HIDE);
        self.course(p + Y * 0.065 * s, a, 0.031 * s, 0.49 * s, 0.259 * s, 0.026 * s, GOLD);
        for (h, r, t, k, c) in [
            (0.09, 0.124, 0.047, 0.084, TRIM),
            (0.174, 0.036, 0.029, 0.524, BLACK),
            (0.226, 0.055, 0.053, 0.049, TRIM),
            (0.619, 0.079, 0.061, 0.064, GOLD),
            (0.683, 0.053, 0.024, 0.089, TRIM),
        ] {
            self.cone(p + Y * h * s, r * s, t * s, k * s, 11, c);
        }
        let top = p + Y * 0.669 * s;
        let o = top + f * 0.087 * s;
        self.pin(top, f * 0.119 * s, 0.045 * s, TRIM);
        self.arc(o, x, Y, 0.091 * s, 0.104 * s, 0.027 * s, 0., TAU, 18, GOLD);
        self.beam(o - Y * s * 0.136, o + Y * s * 0.122, 0.013 * s, GOLD);
        for k in [-1., 1.] {
            let tip = o + x * k * 0.342 * s + Y * k * 0.049 * s;
            let pan = tip - Y * 0.367 * s;
            self.beam(tip, o, 0.024 * s, TRIM);
            self.beam(tip, o + Y * 0.061 * s, 0.017 * s, TRIM);
            self.cone(pan, 0.071 * s, 0.139 * s, 0.041 * s, 16, TRIM);
            self.ring(pan + Y * 0.039 * s, 0.139 * s, 0.009 * s, 0.012 * s, 16, GOLD);
            for j in 0..3 {
                self.beam(tip, pan + rad(circle(j, 3)) * 0.138 * s + Y * 0.051 * s, 0.007 * s, GOLD);
            }
            if k < 0. {
                self.cone(pan + Y * 0.042 * s, 0.061 * s, 0.047 * s, 0.078 * s, 10, BLACK);
                self.drum(pan + Y * 0.119 * s, 0.036 * s, 0.021 * s, 9, TRIM);
            } else {
                self.envelope(pan + Y * 0.047 * s, f, s * 0.569, MAIL);
            }
        }
    }
}
const RUSSET_WOOD: u32 = 0x0e75472e;

pub fn delivery(b: &mut Builder, centre: Vec3, desk: Vec3) {
    for j in 0..3 {
        let a = std::f32::consts::FRAC_PI_2 + (j as f32 - 1.) * 0.62831853;
        let f = rad(a);
        let q = centre + f * 3.582;
        if j == 1 {
            b.parcelshelf(q, -f);
        } else {
            b.bookpress(q, a + std::f32::consts::PI, if j == 0 { 3 } else { 4 }, j + 2147);
            let up = q + Y * (0.794 + 0.475 * if j == 0 { 3. } else { 4. } + 0.156);
            b.roll(up - Vec3::Z * 0.143, f, 0.681, 0.073, true);
        }
    }
    let at = desk + Y * 1.005;
    b.balance(at - Vec3::Z * 0.917, 4.61, 0.931);
    super::keepsakes::letter(b, at + Vec3::Z * 0.65 - Vec3::X * 0.149, rad(-1.791), 2);
    b.folio(at - Vec3::X * 0.163, 1.411, 0.613);
    b.drum(at + vec3(-0.247, 0., -0.464), 0.059, 0.066, 9, WAX);
    b.cone(at + vec3(-0.246, 0.066, -0.464), 0.037, 0.053, 0.113, 9, GOLD);
}
