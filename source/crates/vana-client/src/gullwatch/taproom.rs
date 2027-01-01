//! The two old roundhouses use the same local stone. Most of their sash
//! windows have been taken out for the summer. The leaded borders survive.
use super::mesh::*;
use glam::Vec3;
use std::f32::consts::TAU;
const Y: Vec3 = Vec3::Y;
const RUSSET: u32 = 0x0e6b4231;
const BEAM: u32 = 0x0e462f21;
const DARK: u32 = 0x04323d44;
const BRONZE: u32 = 0x03af824c;
const WHEAT: u32 = 0x83f4bf68;
const WISTERIA: u32 = 0x835b87a0;
const SEA: u32 = 0x83295e66;
const FIRE: u32 = 0x83af5438;
const MILK: u32 = 0x83f3e6c2;
impl Builder {
    pub fn sash(&mut self, p: Vec3, f: Vec3, w: f32, id: usize, tavern: bool) {
        let x = Y.cross(f);
        let wood = if tavern { RUSSET } else { 0x0e3e5452 };
        let thick = 0.125;
        let ash = if tavern { 0x02be8965 } else { STONE };
        let wide = w * 0.283;
        let head = p + Y * 3.391;
        let sill = p + Y * 1.46;
        let height = head.y - sill.y;
        let ctr = (sill + head) * 0.5;
        let blank = tavern && id == 4;
        if blank {
            self.box_axes(p + Y * 2.261, x * w * 0.503, Y * 2.261, f * thick, ash);
            return;
        }
        self.box_axes(p + Y * 0.73, x * w * 0.503, Y * 0.731, f * thick, ash);
        self.box_axes(head + Y * 0.579, x * w * 0.503, Y * 0.579, f * thick, ash);
        let border = w * 0.5 - wide;
        for k in [-1., 1.] {
            self.box_axes(
                ctr + x * k * (wide + border * 0.5),
                x * (border * 0.5 + 0.007),
                Y * height * 0.501,
                f * thick,
                ash,
            );
            self.box_axes(ctr + x * k * (wide - 0.008), x * 0.071, Y * height * 0.516, f * 0.169, BEAM);
            let pos = ctr + x * wide * k * 0.331;
            self.box_axes(pos, x * 0.028, Y * height * 0.501, f * 0.127, wood);
            for side in [-1., 1.] {
                self.box_axes(pos + f * 0.128 * side, x * 0.011, Y * height * 0.489, f * 0.009, TRIM);
            }
        }
        self.box_axes(sill, x * w * 0.349, Y * 0.079, f * 0.413, STONE);
        for k in [-1., 1.] {
            self.box_axes(sill + f * 0.397 * k, x * w * 0.341, Y * 0.067, f * 0.031, wood);
            self.box_axes(sill + f * 0.428 * k + Y * 0.031, x * w * 0.341, Y * 0.014, f * 0.013, TRIM);
        }
        let petal = if tavern { FIRE } else { SEA };
        let lens = if tavern { WHEAT } else { WISTERIA };
        let dx = wide / 3.;
        for j in 0..3 {
            let o = ctr + x * dx * 2. * (j as f32 - 1.);
            for k in [-1., 1.] {
                let y = Y * k;
                let mid = o + y * if k > 0. { 0.773 } else { 0.777 };
                // A border in coloured lozenges with a clear band at eye level.
                let y0 = y * 0.146;
                for i in [-1., 1.] {
                    let q = mid + x * i * dx * 0.497;
                    let x0 = x * dx * 0.477;
                    let corners = [q - y0, q + x0, q + y0, q - x0];
                    self.poly(&corners, f, if i * k > 0. { petal } else { lens });
                    for m in 0..4 {
                        let u = corners[m];
                        let v = corners[(m + 1) % 4];
                        self.poly(&[u, v, u + v - q], f, if m % 2 == 0 { MILK } else { lens });
                        self.beam(u, v, 0.013, DARK);
                    }
                }
                self.box_axes(mid - y0 * 1.056, x * dx, Y * 0.028, f * 0.064, wood);
                self.box_axes(mid + y0 * 1.03, x * dx, Y * 0.044, f * 0.079, wood);
                self.pin(mid + f * 0.021, f * 0.024, 0.022, TRIM);
            }
            // A few of the end lights still have their amber or pale-blue
            // inserts, to break up the symmetry at the two sides.
            let closed = if tavern {
                id == 5 || id == 3 && j == 0 || id == 8 && j == 2
            } else {
                id == 5 || (id == 2 || id == 8) && j != 1
            };
            if closed {
                for m in [-1., 1.] {
                    let c = o + Y * m * 0.311;
                    self.poly(
                        &[
                            c - x * dx - Y * 0.312,
                            c + x * dx - Y * 0.312,
                            c + x * dx + Y * 0.312,
                            c - x * dx + Y * 0.312,
                        ],
                        f,
                        if j == 1 { MILK } else { lens },
                    );
                }
                self.box_axes(o, x * dx, Y * 0.021, f * 0.051, BEAM);
            }
        }
        // The lower shutters were left on the sheltered side of the inn.
        if tavern && (id == 2 || id == 6) {
            let mut rng = Rng(id as u32 + 19278);
            self.hanging_ivy(p + Y * 4.331 - f * 0.273 + x * w * 0.23, -f, 1.46, 1.714, &mut rng);
        }
    }
    pub fn breakfast(&mut self, p: Vec3, s: f32) {
        super::kiln::bowl(self, p, s);
    }
    pub fn settle(&mut self, p: Vec3, a: f32, w: f32) {
        let f = rad(a);
        let x = Y.cross(f);
        self.wall(p, w, 0.741, 1.25, a);
        for k in [-1., 1.] {
            let q = p + x * (w * 0.5 - 0.087) * k;
            for t in [-1., 1.] {
                let pt = q + f * 0.252 * t;
                self.course(pt, a, if t > 0. { 0.735 } else { 1.148 }, 0.126, 0.126, 0.019, BEAM);
                self.course(pt + Y * 0.122, a, 0.094, 0.138, 0.138, 0.019, BRONZE);
            }
            self.box_axes(q + Y * 0.71, x * 0.102, Y * 0.051, f * 0.388, WOOD);
        }
        self.box_axes(p + Y * 0.444, x * w * 0.5, Y * 0.069, f * 0.347, RUSSET);
        for v in [0.569, 1.102] {
            self.box_axes(p + Y * v - f * 0.277, x * w * 0.5, Y * 0.069, f * 0.041, BEAM);
        }
        self.box_axes(p + Y * 0.819 - f * 0.291, x * w * 0.431, Y * 0.227, f * 0.032, RUSSET);
        self.panel(p + Y * 0.819 - f * 0.244, x * w * 0.411, Y * 0.174, super::atelier::MARQUETRY, 4., 1.);
        self.course(p + Y * 0.503, a, 0.096, w - 0.306, 0.552, 0.083, 0x14773532);
        super::haberdashery::pillows(self, p, f, w);
    }
    pub fn barrel_rack(&mut self, p: Vec3, f: Vec3, w: f32) {
        let x = Y.cross(f);
        let a = f.x.atan2(f.z);
        let dark = 0x0e54311f;
        let mut rng = Rng(235309);
        self.wall(p, w, 0.533, 2.53, a);
        for k in [-1., 1.] {
            self.box_axes(p + x * k * (w * 0.5 - 0.058) + Y * 1.197, x * 0.068, Y * 1.197, f * 0.229, dark);
        }
        for h in [0.133, 0.73, 1.197, 1.912, 2.341] {
            self.box_axes(p + Y * h, x * w * 0.52, Y * 0.047, f * 0.271, RUSSET);
            self.box_axes(p + Y * h + f * 0.273, x * w * 0.52, Y * 0.021, f * 0.021, TRIM);
        }
        for i in 0..3 {
            let z = p + x * (i as f32 - 1.) * w * 0.274 + Y * 1.532;
            // Horizontal firkins, each with an individual tap.
            self.pin(z - f * 0.211, f * 0.401, 0.281, dark);
            self.pin(z + f * 0.171, f * 0.059, 0.239, WOOD);
            self.arc(z + f * 0.245, x, Y, 0.21, 0.246, 0.041, 0., TAU, 13, DARK);
            let tap = z + f * 0.241 - Y * 0.106;
            self.pin(tap, f * 0.151, 0.044, BRONZE);
            self.drum(tap + f * 0.125 - Y * 0.053, 0.021, 0.098, 7, TRIM);
            self.beam(tap + f * 0.089, tap + f * 0.027 + Y * 0.141, 0.021, TRIM);
        }
        for (k, y) in [0.181, 0.779, 1.958].into_iter().enumerate() {
            for j in 0..8 {
                let q = p + x * w * ((j as f32 - 3.5) * 0.101) + Y * y + f * rng.range(-0.061, 0.059);
                let c = [0x0f3a5343, 0x02764235, 0x0f5b8b89, 0x02b78552][(k + j) % 4];
                if k == 1 && j % 3 == 0 {
                    for n in 0..5 {
                        self.cone(q + Y * n as f32 * 0.047, 0.077, 0.118, 0.046, 10, PALE);
                    }
                } else {
                    let scale = if k == 0 { 1.173 } else { 0.894 };
                    self.jar(q, rng.range(0.079, 0.107) * scale, c);
                    self.drum(q + Y * 0.128 * scale, 0.039 * scale, 0.152 * scale, 8, c);
                    self.drum(q + Y * 0.264 * scale, 0.05 * scale, 0.031 * scale, 8, TRIM);
                }
            }
        }
        self.panel(p + f * 0.283 + Y * 2.339, x * w * 0.514, Y * 0.089, super::atelier::CANOPY, 5., 1.);
    }
}
