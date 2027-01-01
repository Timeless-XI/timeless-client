//! Scroll pigeonholes, calf-bound registers, climbing rails and the loose
//! inserts left on working desks. Reused in the village's letter office.
use super::mesh::*;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const CHESTNUT: u32 = 0x0e825137;
const OAK: u32 = 0x0e5e382a;
const WALNUT: u32 = 0x0e40261f;
const DARK: u32 = 0x041b1619;
const BRASS: u32 = 0x03c49c56;
const BRONZE: u32 = 0x03845d37;
const PAPER: u32 = 0x02e0c486;
const INK: u32 = 0x04332f29;
const TOP: u32 = 0x0e936242;

impl Builder {
    // Spine facing f, to be visible in the shelf. Tilt is a rotation about
    // its bottom corner, so the book block and shoulders never come apart.
    fn codex(&mut self, foot: Vec3, f: Vec3, height: f32, w: f32, depth: f32, lean: f32, n: usize, light: f32) {
        let dir = Y.cross(f);
        let u = Y * lean.cos() + dir * lean.sin();
        let x = dir * lean.cos() - Y * lean.sin();
        let p = foot + Y * lean.sin().abs() * w * 0.5;
        let lo = 0.125 * (n % 8) as f32;
        let v0 = if n >= 8 { 0.5 } else { 0. };
        let half = w * 0.47;
        let side = 0x0e573628;
        let shoulder = p + u * height;
        let t = tint(relief(63), light);
        for k in 0..4 {
            let rib = |j: usize| {
                let s = j as f32 / 4.;
                let pos = p + x * half * (2. * s - 1.) + f * (PI * s).sin() * w * 0.139;
                (pos, lo + 0.003 + 0.119 * s)
            };
            let (a, s) = rib(k);
            let (b, t1) = rib(k + 1);
            self.mapped(
                &[a, b, b + u * height, a + u * height],
                (b - a).cross(u).normalize(),
                t,
                &[[s, v0 + 0.49], [t1, v0 + 0.49], [t1, v0 + 0.01], [s, v0 + 0.01]],
            );
        }
        for sign in [-1., 1.] {
            let end = x * half * sign;
            self.poly(&[p + end, p + end - f * depth, shoulder + end - f * depth, shoulder + end], x * sign, side);
        }
        self.poly(
            &[
                shoulder - x * half,
                shoulder + x * half,
                shoulder + x * half - f * depth,
                shoulder - x * half - f * depth,
            ],
            u,
            tint(PAPER, 0.52 + light * 0.38),
        );
    }
    pub fn roll(&mut self, centre: Vec3, f: Vec3, len: f32, r: f32, dyed: bool) {
        let x = Y.cross(f);
        let tip = centre + f * len * 0.5;
        for j in 0..9 {
            let beam = |an: f32| x * an.cos() + Y * an.sin();
            let a = beam(circle(j, 9));
            let d = beam(circle(j + 1, 9));
            let dir = (a + d).normalize();
            let q = centre + a * r;
            let k = centre + d * r;
            let side = f * len * 0.5;
            self.poly(&[q - side, k - side, k + side, q + side], dir, if dyed { 0x02af946d } else { PAPER });
            let a = centre + a * r * 1.041;
            let d = centre + d * r * 1.041;
            self.poly(
                &[a - f * 0.019, d - f * 0.019, d + f * 0.019, a + f * 0.019],
                dir,
                if dyed { 0x04802b29 } else { BRONZE },
            );
        }
        for side in [-1., 1.] {
            let pos = if side > 0. { tip } else { centre - f * len * 0.5 };
            self.arc(pos, x, Y, r * 0.21, r, r * 0.089, 0., TAU, 9, tint(PAPER, 0.911));
            self.pin(pos - f * side * r * 0.169, f * side * r * 0.17, r * 0.214, INK);
            // Exposed edge of wound parchment, with a folded identification tab.
            let spiral = |i: usize| {
                let k = i as f32 / 22.;
                let w = (1. - 0.729 * k) * r;
                pos + f * side * 0.006 + (x * (10.7 * k).cos() + Y * (10.7 * k).sin()) * w
            };
            for i in 0..22 {
                let p = spiral(i);
                let q = spiral(i + 1);
                let off = (q - p).cross(f).normalize() * r * 0.031;
                self.poly(&[p - off, p + off, q + off, q - off], f * side, 0x0e8d6b47);
            }
            let at = pos + x * r * 0.61 - Y * 0.296 * r;
            self.poly(
                &[at, at + x * 0.026, at + x * 0.021 + f * 0.047 * side, at + f * 0.042 * side],
                -x,
                if dyed { 0x0487251f } else { 0x04355652 },
            );
        }
    }
    // Centres face the aisle, clear of the public walkway. Units are 1.64
    // wide and carry eight or ten rows. The drawers are below the bindings.
    pub fn bookpress(&mut self, p: Vec3, a: f32, levels: usize, seed: u32) {
        let f = rad(a);
        let x = Y.cross(f);
        let mut rng = Rng(seed.wrapping_mul(15485863));
        let h = 0.794 + 0.475 * levels as f32;
        self.wall(p, 1.586, 0.594, h + 0.27, a);
        self.bx(p - f * 0.241 + Y * h * 0.5, vec3(1.571, h, 0.097), a, DARK);
        self.bx(p + Y * 0.386, vec3(1.63, 0.77, 0.518), a, WALNUT);
        for sign in [-1., 1.] {
            let knee = p + x * sign * 0.759;
            self.bx(knee + Y * h * 0.5, vec3(0.114, h, 0.574), a, OAK);
            self.bx(knee + Y * h * 0.5 + f * 0.306, vec3(0.079, h, 0.065), a, CHESTNUT);
            for v in [0.17, 0.682, h - 0.19, h + 0.071] {
                self.course(knee + Y * v + f * 0.253, a, 0.078, 0.131, 0.207, 0.031, BRONZE);
            }
            for z in [0.292, 0.513] {
                let open = z > 0.45 && seed % 3 == 0 && sign > 0.;
                let k = p + x * sign * 0.351 + Y * z + f * (if open { 0.618 } else { 0.284 });
                if open {
                    self.bx(k - Y * 0.077 - f * 0.198, vec3(0.613, 0.031, 0.389), a, WALNUT);
                    for s in [-1., 1.] {
                        self.bx(k + x * 0.291 * s - f * 0.191, vec3(0.018, 0.134, 0.351), a, OAK);
                        self.bx(k + x * 0.147 * s - f * 0.173 - Y * 0.038, vec3(0.219, 0.057, 0.261), a, PAPER);
                    }
                }
                self.bx(k, vec3(0.651, 0.193, 0.042), a, tint(CHESTNUT, rng.range(0.837, 1.09)));
                self.bx(k + f * 0.024, vec3(0.216, 0.089, 0.021), a, BRONZE);
                self.bx(k + f * 0.037, vec3(0.147, 0.059, 0.018), a, PAPER);
                self.pin(k + f * 0.038 - Y * 0.059, f * 0.057, 0.037, BRASS);
            }
        }
        for (y, w, h, d, c) in [
            (0.03, 1.638, 0.126, 0.669, OAK),
            (0.161, 1.633, 0.043, 0.638, CHESTNUT),
            (0.674, 1.643, 0.1, 0.733, OAK),
            (0.76, 1.647, 0.047, 0.776, TOP),
            (h, 1.633, 0.137, 0.693, CHESTNUT),
            (h + 0.131, 1.644, 0.079, 0.731, WALNUT),
            (h + 0.209, 1.644, 0.046, 0.791, BRONZE),
        ] {
            self.bx(p + Y * y, vec3(w, h, d), a, c);
        }
        self.panel(p + Y * h + f * 0.351, x * 0.741, Y * 0.063, relief(51), 2., 1.);
        for j in 0..levels {
            let at = p + Y * (0.801 + j as f32 * 0.475);
            self.bx(at, vec3(1.436, 0.051, 0.532), a, OAK);
            self.bx(at + f * 0.282, vec3(1.44, 0.037, 0.035), a, CHESTNUT);
            let base = at + Y * 0.026;
            if (seed as usize + 2 * j) % 13 == 0 {
                for side in [-1., 1.] {
                    let mass = base + x * side * 0.357;
                    for k in 0..4 {
                        self.book(
                            mass + Y * (k as f32 * 0.1) + x * rng.range(-0.04, 0.04),
                            a + PI * 0.5 + rng.range(-0.1, 0.1),
                            if k % 2 == 0 { 0x0e673324 } else { 0x0e28524b },
                        );
                    }
                }
                continue;
            }
            if (seed as usize * 13 + 31 * j) % 19 == 1 {
                for k in 0..4 {
                    let bay = base + x * (k as f32 - 1.5) * 0.351;
                    for v in 0..3 {
                        if v == 2 && rng.next() > 0.34 {
                            continue;
                        }
                        let c = bay
                            + Y * (if v < 2 { 0.091 } else { 0.212 })
                            + x * (if v < 2 { 0.171 * v as f32 - 0.086 } else { 0. });
                        self.roll(
                            c + f * rng.range(-0.012, 0.096),
                            f,
                            rng.range(0.372, 0.472),
                            rng.range(0.061, 0.081),
                            k % 2 == 0,
                        );
                    }
                    if k > 0 {
                        self.bx(bay - x * 0.174 + Y * 0.208, vec3(0.021, 0.417, 0.439), a, OAK);
                    }
                }
                continue;
            }
            let mut pos = -0.696;
            let family = (seed as usize * 7 + j * 11) % 16;
            let side_height = rng.range(0.31, 0.397);
            let mut idx = 0;
            while pos < 0.625 {
                let w = rng.range(0.057, 0.128);
                if pos + w > 0.697 {
                    break;
                }
                let tilt = if pos > 0.34 && rng.next() > 0.691 {
                    rng.range(0.061, 0.331).min((0.685 - pos - w) * 2.51).max(0.)
                } else {
                    0.
                };
                let ht = if idx < 5 { side_height + rng.range(-0.009, 0.004) } else { rng.range(0.249, 0.401) };
                let n = if idx < 5 { family } else { (rng.next() * 16.) as usize };
                let q = base + x * (pos + w * 0.5) + f * rng.range(0.167, 0.254);
                self.codex(q, f, ht, w, 0.353, tilt, n, rng.range(0.73, 1.));
                pos += w + 0.002 + tilt * ht;
                idx += 1;
            }
        }
    }
}

// A folding library ladder, with brass wall rollers and worn rungs.
impl Builder {
    pub fn rail_ladder(&mut self, top: Vec3, a: f32, h: f32) {
        let f = rad(a);
        let x = Y.cross(f);
        let at = |t: f32| top - Y * (h * t) + f * (h * 0.237 * t);
        let end = at(1.);
        self.wall(end - f * (0.11 * h), 0.691, h * 0.229, h, a);
        for side in [-1., 1.] {
            let u = x * 0.311 * side;
            self.beam(top + u, end + u, 0.093, TOP);
            self.beam(end + u, at(0.96) + u, 0.105, BRONZE);
            self.pin(top + u - f * 0.059, f * 0.171, 0.108, BRONZE);
            self.pin(top + u + f * 0.111, f * 0.021, 0.038, BRASS);
        }
        let n = (h / 0.31) as usize;
        for i in 1..n {
            let p = at(i as f32 / n as f32);
            self.bx(p, vec3(0.651, 0.051, 0.119), a, tint(CHESTNUT, 1.172));
            self.beam(p + f * 0.063 - x * 0.267, p + f * 0.063 + x * 0.267, 0.016, BRONZE);
        }
    }
    pub fn stool(&mut self, p: Vec3, a: f32, tall: bool) {
        let f = rad(a);
        let x = Y.cross(f);
        self.wall(p, 0.489, 0.463, if tall { 1.117 } else { 0.539 }, a);
        for sign in [-1., 1.] {
            for leg in [-1., 1.] {
                let side = f * sign + x * leg;
                let bottom = p + side * 0.252;
                self.beam(bottom, p + side * 0.167 + Y * 0.488, 0.073, OAK);
                self.drum(bottom, 0.064, 0.044, 8, BRONZE);
            }
            self.beam(
                p + x * 0.21 * sign - f * 0.212 + Y * 0.233,
                p + x * 0.21 * sign + f * 0.212 + Y * 0.233,
                0.046,
                CHESTNUT,
            );
            if tall {
                self.beam(
                    p + x * 0.191 * sign - f * 0.211 + Y * 0.487,
                    p + x * 0.243 * sign - f * 0.311 + Y * 1.161,
                    0.071,
                    OAK,
                );
            }
        }
        self.course(p + Y * 0.457, a, 0.107, 0.63, 0.57, 0.046, CHESTNUT);
        self.course(p + Y * 0.563, a, 0.042, 0.56, 0.504, 0.036, 0x0e804337);
        if tall {
            self.bx(p - f * 0.29 + Y * 1.054, vec3(0.48, 0.196, 0.042), a, CHESTNUT);
            self.bx(p - f * 0.318 + Y * 1.171, vec3(0.609, 0.079, 0.084), a, TOP);
            self.panel(p - f * 0.314 + Y * 1.045, -x * 0.194, Y * 0.073, relief(51), 1., 1.);
            let crest = p - f * 0.318 + Y * 1.217;
            self.beam(crest - x * 0.284, crest + x * 0.284, 0.023, BRASS);
            for side in [-1., 1.] {
                let post = crest + x * side * 0.241;
                self.drum(post, 0.057, 0.022, 10, BRONZE);
                self.crystal(post + Y * 0.018, 0.05, 0.101, BRASS);
                self.beam(
                    p + x * side * 0.194 - f * 0.204 + Y * 0.621,
                    p + x * side * 0.225 - f * 0.27 + Y * 0.965,
                    0.053,
                    WALNUT,
                );
                self.beam(
                    p + x * side * 0.179 - f * 0.309 + Y * 1.139,
                    p + x * side * 0.179 - f * 0.223 + Y * 0.626,
                    0.016,
                    BRASS,
                );
                let low = p - f * 0.22 + Y * 0.612;
                let peak = low + x * side * 0.127 - f * 0.037 + Y * 0.181;
                self.beam(low, peak, 0.029, CHESTNUT);
                self.beam(peak, low - f * 0.06 + Y * 0.354, 0.029, CHESTNUT);
                self.beam(
                    p + x * side * 0.276 - f * 0.238 + Y * 0.578,
                    p + x * side * 0.276 + f * 0.238 + Y * 0.578,
                    0.011,
                    BRASS,
                );
            }
            let badge = p - f * 0.279 + Y * 0.793;
            self.arc(badge, x, Y, 0.053, 0.068, 0.014, 0., TAU, 19, BRASS);
            self.pin(badge + f * 0.033, -f * 0.042, 0.027, 0x03c3d9b5);
            self.beam(badge - x * 0.123, badge + x * 0.123, 0.011, BRONZE);
        }
    }
    pub fn folio(&mut self, p: Vec3, a: f32, scale: f32) {
        let f = rad(a);
        let x = Y.cross(f);
        let plane = |u: f32, v: f32| {
            p + scale * (x * u + f * v + Y * (0.067 + 0.041 * (u.abs() * 13.4).sin() + 0.014 * u.abs()))
        };
        self.bx(p + Y * 0.018 * scale, vec3(0.61, 0.036, 0.419) * scale, a, 0x0e713628);
        for side in [-1., 1.] {
            for j in 0..12 {
                let l = side * j as f32 * 0.0238;
                let r = l + side * 0.0238;
                let a = plane(l, -0.191);
                let b = plane(r, -0.191);
                let c = plane(r, 0.191);
                let d = plane(l, 0.191);
                let normal = ((b - a).normalize() * side).cross(-f);
                if p.z < -300. {
                    let ul = 0.5 + l / 0.5712;
                    let ur = 0.5 + r / 0.5712;
                    self.mapped(
                        &[a, b, c, d],
                        normal,
                        super::atelier::MARQUETRY,
                        &[[ul, 212.], [ur, 212.], [ur, 211.], [ul, 211.]],
                    );
                } else {
                    self.poly(&[a, b, c, d], normal, tint(PAPER, 1.249));
                }
                for k in [-1., 1.] {
                    let x = plane(l, k * 0.191);
                    let y = plane(r, k * 0.191);
                    self.poly(&[x, y, y.with_y(p.y + 0.032 * scale), x.with_y(p.y + 0.032 * scale)], f * k, PAPER);
                }
                if j == 11 {
                    self.poly(&[b, c, c.with_y(p.y + 0.032 * scale), b.with_y(p.y + 0.032 * scale)], x * side, PAPER);
                }
            }
            if p.z < -300. {
                continue;
            }
            for line in 0..15 {
                let pos = 0.146 - 0.021 * line as f32;
                let h = if line == 0 { 0.008 } else { 0.0046 };
                let length = if line % 6 == 0 { 7 } else { 9 };
                for j in 0..length {
                    let u = side * (0.033 + 0.023 * j as f32);
                    let l = plane(u, pos) + Y * 0.003 * scale;
                    let r = plane(u + side * 0.021, pos) + Y * 0.003 * scale;
                    let off = f * h * scale;
                    self.poly(&[l, r, r + off, l + off], Y, if line == 0 { 0x04903019 } else { INK });
                }
            }
        }
        let start = plane(-0.018, 0.049);
        let end = plane(-0.018, -0.251);
        self.beam(start, end, 0.019 * scale, 0x04772720);
        self.beam(end, end - Y * 0.067 * scale, 0.019 * scale, 0x04772720);
    }
    // A dark well and an ivory quill made of overlapping vanes.
    pub fn stylus(&mut self, p: Vec3, a: f32) {
        let x = Y.cross(rad(a));
        let f = rad(a);
        self.drum(p, 0.101, 0.031, 10, BRASS);
        self.cone(p + Y * 0.031, 0.084, 0.058, 0.085, 10, 0x04222d37);
        self.ring(p + Y * 0.116, 0.051, 0.024, 0.017, 10, BRASS);
        let base = p + Y * 0.09;
        let t = Y * 0.413 + x * 0.193;
        self.beam(base, base + t, 0.008, TOP);
        for j in 0..19 {
            let v = j as f32 / 19.;
            let at = base + t * (0.233 + 0.767 * v);
            for s in [-1., 1.] {
                let w = (PI * v).sin() * s;
                let tip = at + t * 0.169 + (x - Y * 0.411) * w * (if s > 0. { 0.071 } else { 0.043 });
                self.poly(&[at, tip, tip + t * 0.043, at + t * 0.041], f, tint(PAPER, 1.129 + v * 0.137));
            }
        }
    }
}

impl Builder {
    pub fn writing_table(&mut self, p: Vec3, a: f32, w: f32) {
        let d = rad(a);
        let x = Y.cross(d);
        self.wall(p, w, 0.827, 1.061, a);
        let top = p + Y;
        self.course(p + Y * 0.878, a, 0.081, w, 0.91, 0.066, OAK);
        self.course(p + Y * 0.945, a, 0.023, w + 0.064, 0.967, 0.067, BRONZE);
        self.course(p + Y * 0.968, a, 0.032, w + 0.073, 0.969, 0.067, TOP);
        self.bx(top - Y * 0.16, vec3(w - 0.341, 0.149, 0.771), a, WALNUT);
        self.bx(top + Y * 0.004, vec3(1.411, 0.008, 0.667), a, 0x044c3128);
        let plane = |b: &mut Builder, q: Vec3, l: f32, h: f32, uv: f32| {
            let u = x * l;
            let v = d * h;
            b.mapped(
                &[q - u - v, q + u - v, q + u + v, q - u + v],
                Y,
                super::atelier::MARQUETRY,
                &[[uv, 0.], [uv + 1., 0.], [uv + 1., 1.], [uv, 1.]],
            );
        };
        // A sawn elm top fitted around four brass protectors. At its centre
        // ink has run into the minute cracks of the leather writing pad.
        plane(self, top + Y * 0.001, w * 0.5 - 0.032, 0.473, -81.);
        let pad = top + Y * 0.00885;
        plane(self, pad, 0.701, 0.33, -77.);
        for hand in [-1., 1.] {
            let q = pad + x * 0.658 * hand;
            self.ring(q + Y * 0.001, 0.029, 0.0017, 0.0016, 24, BRASS);
            super::asterism::seal(self, q + Y * 0.0017, Y, x, d, 0.021);
            for corner in [-1., 1.] {
                let q = pad + x * 0.701 * hand + d * 0.33 * corner + Y * 0.0014;
                self.poly(&[q, q - x * 0.097 * hand, q - d * 0.097 * corner], Y, BRONZE);
                self.beam(q - x * 0.097 * hand, q - d * 0.097 * corner, 0.0026, BRASS);
                self.pin(q - x * 0.025 * hand - d * 0.025 * corner, Y * 0.0016, 0.0044, BRASS);
            }
        }
        for side in [-1., 1.] {
            let off = x * side * (w * 0.5 - 0.264);
            let base = p + off;
            let wh = 0.519;
            self.bx(base + Y * 0.473, vec3(wh, 0.811, 0.671), a, OAK);
            self.course(base + Y * 0.048, a, 0.099, 0.644, 0.779, 0.043, WALNUT);
            self.course(base + Y * 0.138, a, 0.046, 0.59, 0.77, 0.038, BRONZE);
            self.course(base + Y * 0.829, a, 0.083, 0.621, 0.767, 0.039, CHESTNUT);
            for sign in [-1., 1.] {
                let q = base + d * sign * 0.352;
                for k in 0..2 {
                    let j = q + Y * (0.348 + 0.309 * k as f32);
                    self.bx(j, vec3(0.461, 0.277, 0.041), a, CHESTNUT);
                    self.bx(j + d * sign * 0.022, vec3(0.423, 0.239, 0.039), a, OAK);
                    let back = j + d * 0.044 * sign;
                    self.pin(back, d * 0.016 * sign, 0.063, BRONZE);
                    self.pin(back + d * 0.015 * sign, d * 0.041 * sign, 0.034, BRASS);
                    self.arc(back + d * 0.057 * sign - Y * 0.058, x, Y, 0.048, 0.058, 0.016, 0., TAU, 16, BRASS);
                    for dir in [-1., 1.] {
                        let trim = back + Y * 0.098 * dir;
                        self.beam(trim - x * 0.188, trim + x * 0.188, 0.009, BRONZE);
                        let end = back + x * 0.188 * dir;
                        self.beam(end - Y * 0.098, end + Y * 0.098, 0.009, BRONZE);
                        for flank in [-1., 1.] {
                            self.pin(end + Y * 0.098 * flank, d * sign * 0.007, 0.013, BRASS);
                        }
                    }
                }
                self.bx(q + x * side * 0.237 + Y * 0.51, vec3(0.067, 0.759, 0.096), a, WALNUT);
                for k in [0.19, 0.761] {
                    self.bx(q + x * side * 0.237 + Y * k, vec3(0.079, 0.05, 0.106), a, BRONZE);
                }
            }
            let panel = top - Y * 0.154 + d * side * 0.389;
            self.panel(panel, x * side * (w * 0.5 - 0.589), Y * 0.073, relief(51), 3., 1.);
            self.beam(
                top + x * side * 0.649 + d * 0.278 + Y * 0.014,
                top + x * side * 0.649 - d * 0.278 + Y * 0.014,
                0.011,
                BRASS,
            );
            for back in [-1., 1.] {
                let q = top + off + d * back * 0.394 + x * side * 0.179;
                self.pin(q, Y * 0.016, 0.053, BRONZE);
            }
        }
    }
}
