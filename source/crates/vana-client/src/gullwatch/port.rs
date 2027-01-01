//! The working port. Casks, crab pots, a cargo winch and the painted
//! balance on the exchange keep the village legible without name labels.
use super::{islands::*, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::FRAC_PI_2;
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const TAR: u32 = 0x0e47382f;
const SALT: u32 = 0x0e9f7856;
const IRON: u32 = 0x04353736;
const ROPE: u32 = 0x029f844e;
const ROOF: u32 = 0x0f784b38;
const LIME: u32 = 0x01d0bc95;
const LINEN: u32 = 0x02b09971;
impl Builder {
    pub fn rope(&mut self, a: Vec3, b: Vec3, sag: f32, w: f32) {
        let at = |t: f32| a.lerp(b, t) - Y * (4. * sag * t * (1. - t));
        for i in 0..10 {
            self.beam(at(i as f32 * 0.1), at((i + 1) as f32 * 0.1), w, ROPE)
        }
    }
    pub fn auction_eaves(&mut self, p: Vec3, a: f32) {
        let f = rad(a);
        let x = Y.cross(f);
        let q = p - f * 0.55;
        self.wall(q - f * 1.62, 5.17, 1.68, 5.12, a);
        self.bx(q - f * 1.62 + Y * 2.54, vec3(5.17, 5.08, 1.68), a, LIME);
        self.bx(q - f * 1.41 + Y * 0.66, vec3(5.29, 1.31, 2.23), a, STONE);
        let g = q - f * 0.763 + Y * 5.08;
        for k in [-1., 1.] {
            let leg = q + x * k * 2.48;
            self.wall(leg, 0.31, 0.31, 4.93, a);
            self.bx(leg + Y * 2.51, vec3(0.32, 5.02, 0.32), a, TAR);
            self.drum(leg, 0.34, 0.57, 8, SLATE);
            self.beam(leg + Y * 2.36, leg + Y * 3.29 + f * 1.65, 0.17, TAR);
            self.bx(leg + Y * 3.18 + f * 0.48, vec3(0.29, 0.29, 3.24), a, TAR);
            self.bx(leg - f * 0.81 + Y * 4.31, vec3(0.23, 1.74, 0.31), a, TAR);
            self.bx(g + x * k * 1.29 - Y * 0.58, vec3(1., 1.14, 0.14), a, TAR);
            self.bx(g + x * k * 1.29 - Y * 0.58 + f * 0.09, vec3(0.83, 1., 0.06), a, 0x119f7844);
            for v in [-1., 0., 1.] {
                self.bx(g + x * (k * 1.29 + v * 0.24) - Y * 0.58 + f * 0.13, vec3(0.048, 1.02, 0.07), a, TAR);
            }
            self.bx(g + x * k * 1.29 - Y * 0.67 + f * 0.15, vec3(0.89, 0.046, 0.07), a, TAR);
            self.poly(&[g, g + x * k * 2.64, g + Y * 1.56], f, LIME);
            let ridge = q + Y * 6.67 - f * 1.42;
            let slope = x * k * 3.16 - Y * 1.93;
            for i in 0..10 {
                let v = ridge + slope * (i as f32 + 0.5) * 0.1;
                self.box_axes(v, f * 1.84, Y * 0.091, slope * 0.054, tint(ROOF, 0.93 + 0.11 * ((i % 3) as f32)));
            }
            self.beam(ridge + f * 1.85, ridge + slope + f * 1.85, 0.18, TAR);
            self.beam(g + Y * 1.43 + f * 0.052, g + x * k * 2.29 + f * 0.052, 0.14, TAR);
        }
        self.bx(g + f * 0.02, vec3(5.38, 0.21, 0.24), a, TAR);
        self.bx(g + Y * 0.51 + f * 0.03, vec3(0.24, 2.27, 0.19), a, TAR);
        self.bx(q + Y * 3.33 + f * 1.95, vec3(5.64, 0.28, 0.29), a, TAR);
        let along = f * 2.68 - Y * 0.59;
        for k in 0..6 {
            self.box_axes(
                q + Y * 3.97 - f * 0.38 + along * ((k as f32 + 0.5) / 6.),
                x * 2.93,
                Y * 0.055,
                along * 0.09,
                tint(SALT, 0.89 + 0.048 * (k % 3) as f32),
            );
        }
        let mark = q + Y * 3.39 + f * 2.38;
        self.bx(mark, vec3(1.77, 0.98, 0.13), a, 0x0e503729);
        let mark = mark + f * 0.08;
        self.beam(mark - Y * 0.33, mark + Y * 0.32, 0.062, TRIM);
        self.beam(mark + Y * 0.21 - x * 0.62, mark + Y * 0.21 + x * 0.62, 0.048, TRIM);
        for s in [-1., 1.] {
            let pin = mark + x * 0.49 * s + Y * 0.2;
            for k in [-1., 1.] {
                self.beam(pin, pin + x * 0.19 * k - Y * 0.35, 0.023, TRIM);
            }
            self.poly(&[pin - x * 0.23 - Y * 0.34, pin + x * 0.23 - Y * 0.34, pin - Y * 0.51], f, TRIM);
        }
    }
    fn creel(&mut self, p: Vec3, r: f32) {
        self.block(p, r, 0.73);
        self.drum(p, r, 0.05, 16, TAR);
        const WILLOW: u32 = 0x0eb68953;
        // Warp stays proud at alternate crossings. A dark twill lining
        // keeps the spaces between the withies in shade at foot level.
        self.cone(p, r * 0.933, r * 0.757, 0.665, 16, 0x0e55382c);
        let direction = |k: usize| rad(circle(k % 32, 32));
        for i in 0..16 {
            let d = direction(i * 2);
            self.beam(p + d * r, p + d * r * 0.83 + Y * 0.695, 0.023, SALT);
        }
        for j in 0..15 {
            let x = j as f32 / 14.;
            let rr = r * (1. - x * 0.177);
            let q = p + Y * (0.047 + x * 0.594);
            let at = |k: usize| {
                let twist = if k % 2 != 0 {
                    0.
                } else if (k / 2 + j) % 2 == 0 {
                    0.019
                } else {
                    -0.014
                };
                q + direction(k) * (rr + twist)
            };
            let straw = tint(
                WILLOW,
                if j % 4 == 1 {
                    0.798
                } else if j % 5 == 0 {
                    1.107
                } else {
                    0.96
                },
            );
            for i in 0..32 {
                let (a, b) = (at(i), at(i + 1));
                let n = Y.cross(b - a).normalize() * -1.;
                self.poly(&[a - Y * 0.021, b - Y * 0.021, b + Y * 0.019, a + Y * 0.019], n, straw);
                self.poly(
                    &[a + Y * 0.019, b + Y * 0.019, b + Y * 0.02 - n * 0.009, a + Y * 0.02 - n * 0.009],
                    Y,
                    tint(straw, 1.13),
                );
            }
        }
        for (y, rr) in [(0.02, 1.), (0.655, 0.832), (0.681, 0.835)] {
            self.ring(p + Y * y, rr * r, 0.032, 0.029, 32, WILLOW);
        }
        // A morning catch. Silver flanks, indigo dorsal stripes, forked
        // tails, near and far eyes, some laid on their sides in the creel.
        for i in 0..5 {
            let j = i as f32 - 2.;
            let s = if j.abs() > 1.1 { r * 0.67 } else { r * 0.836 };
            let x = rad(1.377 + j * 0.059 + if i % 2 == 0 { std::f32::consts::PI } else { 0. });
            let up = Y;
            let roll = 0.897 + 0.377 * (j * 7.31).sin();
            let side = up.cross(x);
            let y = up * roll.cos() + side * roll.sin();
            let z = up * roll.sin() - side * roll.cos();
            let q = p + Y * (0.718 + j.cos() * 0.036) + rad(-0.185) * (j * r * 0.283) - x * s * 0.053;
            let at = |a: f32, b: f32, c: f32| q + (x * a + y * b + z * c) * s;
            let colors = [0x03365662, 0x035b8793, 0x03b1bfb6, 0x03deceb0];
            let rings = [
                (-0.985, 0.014),
                (-0.78, 0.161),
                (-0.56, 0.21),
                (-0.221, 0.238),
                (0.29, 0.178),
                (0.58, 0.103),
                (0.776, 0.061),
            ];
            for pair in rings.windows(2) {
                let slice = |k: usize, m: usize| {
                    let v = rad(circle(m % 12, 12));
                    let (l, w) = pair[k];
                    at(l, v.z * w, v.x * w * 0.6)
                };
                for k in 0..12 {
                    let v = rad(circle(k, 12) + std::f32::consts::PI / 12.);
                    let n = (y * v.z + z * v.x * 1.6667).normalize();
                    let color = colors[((1. - v.z) * 2.) as usize];
                    self.poly(&[slice(0, k), slice(0, k + 1), slice(1, k + 1), slice(1, k)], n, color);
                }
            }
            for d in [-1., 1.] {
                let q = at(-0.751, 0.046, d * 0.093);
                self.pin(q, z * d * s * 0.024, 0.05 * s, 0x03e6bc76);
                self.pin(q + z * d * s * 0.021, z * d * s * 0.013, 0.033 * s, 0x041f2534);
                self.poly(
                    &[at(0.725, d * 0.067, 0.), at(1.061, d * 0.219, 0.), at(0.92, 0., 0.), at(0.73, -d * 0.053, 0.)],
                    z * d,
                    0x03556b78,
                );
                self.poly(
                    &[at(-0.525, 0.034, d * 0.118), at(-0.169, -0.083, d * 0.177), at(-0.398, -0.075, d * 0.135)],
                    z * d,
                    0x0388968e,
                );
            }
            self.poly(&[at(-0.36, 0.214, 0.), at(-0.128, 0.343, 0.), at(0.113, 0.178, 0.)], z, 0x03436171);
        }
    }
    // A left lay on a round cable. The strands share a single skin, so
    // the coil reads as one hawser apiece even across the square.
    fn lay(&mut self, span: usize, radius: f32, up: Vec3, ink: u32, f: impl Fn(f32) -> Vec3) {
        let mut last = [(Vec3::ZERO, Vec3::Y); 9];
        let (mut length, mut prev) = (0., f(0.));
        for k in 0..=span {
            let t = k as f32 / span as f32;
            let p = f(t);
            length += p.distance(prev);
            prev = p;
            let along = (f((t + 0.0001).min(1.)) - f((t - 0.0001).max(0.))).normalize_or(X);
            let side = up.cross(along).normalize_or(Z);
            let top = along.cross(side);
            let mut points = last;
            for (i, vertex) in points.iter_mut().enumerate() {
                let a = circle(i, 9);
                let thread = 3. * a + length * 1.374 / radius;
                let outward = side * a.sin() + top * a.cos();
                let ridge = side * a.cos() - top * a.sin();
                let n = (outward + ridge * (0.503 * thread.sin()) + along * 0.237 * thread.sin()).normalize();
                *vertex = (p + outward * radius * (0.977 + 0.089 * thread.cos()), n);
            }
            if k > 0 {
                for i in 0..9 {
                    let j = (i + 1) % 9;
                    let v = [last[i], last[j], points[j], points[i]];
                    self.smooth(&v.map(|s| s.0), &v.map(|s| s.1), ink, &v.map(|s| [s.0.x * 0.125, s.0.z * 0.125]));
                }
            }
            last = points;
        }
        self.poly(&last.map(|v| v.0), (f(1.) - f(0.9999)).normalize_or(Y), ink);
    }
    fn coil(&mut self, p: Vec3) {
        // Flaked flat on deck beside the mast. The tail trails back to
        // starboard, with a light-coloured whipping against unravelling.
        let at = |t: f32| {
            let a = std::f32::consts::TAU * t * 4.25;
            let d = rad(a);
            let r = 0.131 + 0.319 * t;
            p + Y * (0.035 + 0.0018 * (a * 3.).sin()) + d * r * (0.99 + 0.021 * a.cos()) + Z * (0.043 * a.cos())
        };
        self.lay(368, 0.035, Y, 0x02cfab73, at);
        let start = at(1.);
        let tail = |t: f32| start - Z * 0.724 * t + X * (0.161 * (t * 5.4).sin() * t + 0.077 * t);
        self.lay(43, 0.035, Y, 0x02c6a56f, tail);
        self.lay(6, 0.039, Y, 0x0248352a, |t| tail(0.914 + t * 0.078));
    }
    fn winch(&mut self, p: Vec3) {
        self.block(p, 0.67, 4.95);
        self.drum(p, 0.72, 0.48, 10, SLATE);
        self.drum(p + Y * 0.47, 0.44, 0.14, 10, IRON);
        self.drum(p, 0.25, 4.82, 10, TAR);
        for j in 0..4 {
            self.drum(p + Y * (0.69 + 0.97 * j as f32), 0.28, 0.14, 10, IRON)
        }
        let top = p + Y * 4.39;
        let out = top - X * 3.56;
        self.beam(top + X * 0.75, out, 0.28, SALT);
        self.beam(p + Y * 2.25, top - X * 2.51, 0.23, WOOD);
        self.rope(top + X * 0.61, top + Y * 0.42, 0.05, 0.053);
        self.rope(top + Y * 0.42, out + Y * 0.13, 0.06, 0.057);
        self.beam(out, out - Y * 2.26, 0.054, ROPE);
        self.beam(out + X * 0.22, out + X * 0.22 - Y * 2.26, 0.054, ROPE);
        self.bx(out + X * 0.11 - Y * 2.2, vec3(0.39, 0.42, 0.21), 0., TAR);
        for i in 0..7 {
            let at = |k: f32| out - Y * 2.58 + X * 0.22 + vec3(0.147 * (0.66 * k).cos(), 0.18 * (0.66 * k).sin(), 0.);
            self.beam(at(i as f32), at((i + 1) as f32), 0.048, IRON);
        }
        self.lay(324, 0.031, Y, 0x02a48053, |t| {
            p + Y * (0.965 + t * 0.368) + rad(t * std::f32::consts::TAU * 5.93) * 0.275
        });
        for j in 0..8 {
            let d = rad(circle(j, 8));
            let q = p + d * 0.559 + Y * 0.459;
            self.pin(q, Y * 0.054, 0.047, 0x03614e3f);
            self.pin(q + Y * 0.047, Y * 0.033, 0.031, IRON);
        }
        // Upper and lower sheaves and the cheeks of the hook block.
        for (q, r) in [(out + X * 0.109, 0.163), (out + X * 0.11 - Y * 2.18, 0.145)] {
            for k in [-1., 1.] {
                self.arc(q + Z * k * 0.146, X, Y, r * 0.703, r, 0.049, 0., std::f32::consts::TAU, 18, IRON);
                self.pin(q + Z * k * 0.142, Z * k * 0.049, r * 0.704, 0x03836549);
                self.pin(q + Z * k * 0.177, Z * k * 0.064, r * 0.34, IRON);
            }
        }
    }
}
pub fn build(b: &mut Builder, rng: &mut Rng) {
    // The plank landing is flush with the original stone on the inner quay.
    for k in -12..=12 {
        let z = k as f32 * 0.42;
        let end = (11.45f32.powi(2) - z * z).sqrt();
        let width = end - 5.5;
        b.bx(
            QUAY + vec3(-(end + 5.5) * 0.5, 0.006, z),
            vec3(width, 0.03, 0.409),
            0.,
            tint(SALT, rng.range(0.79, 1.09)),
        );
        for x in [5.73, end - 0.24] {
            b.drum(QUAY + vec3(-x, 0.019, z), 0.021, 0.005, 6, IRON);
        }
    }
    b.winch(QUAY + vec3(-10.43, 0., 0.29));
    b.coil(QUAY + vec3(-8.66, 0.022, 0.76));
    for (x, z, w) in [(-4.58, 3.22, 0.81), (-5.4, 3.67, 0.72), (-4.61, 4.21, 0.86)] {
        b.crate_box(QUAY + vec3(x, 0., z), 0.21, w)
    }
    b.crate_box(QUAY + vec3(-4.62, 0.81, 3.24), -0.07, 0.66);
    b.cask(QUAY + vec3(-3.63, 0., 3.44), 0.41);
    b.cask(QUAY + vec3(-4.37, 0., 2.47), 0.31);
    // Keep the diagonal to the post office clear. The catch belongs beside
    // the drying rack on the seaward side of the quay.
    b.creel(QUAY + vec3(5.17, 0., -3.58), 0.42);
    b.creel(QUAY + vec3(6.04, 0., -3.31), 0.37);
    b.creel(QUAY + vec3(7.29, 0., -2.41), 0.33);
    b.cask(QUAY + vec3(5.55, 0., -2.47), 0.47);
    let rack = QUAY + vec3(8.3, 0., -4.47);
    let f = rad(-0.91);
    let x = Y.cross(f);
    b.wall(rack, 3.28, 0.3, 2.49, -0.91);
    for k in [-1., 1.] {
        let q = rack + x * 1.61 * k;
        b.beam(q, q + Y * 2.73, 0.17, TAR);
    }
    b.beam(rack + Y * 2.5 - x * 1.73, rack + Y * 2.5 + x * 1.73, 0.12, SALT);
    for i in 0..=17 {
        let anchor = rack + x * (i as f32 - 8.5) * 0.18 + Y * 2.46;
        b.rope(anchor, anchor - Y * 1.67 + f * 0.13, 0.03, 0.015);
    }
    for j in 0..=9 {
        let c = rack + Y * (2.45 - j as f32 * 0.182) + f * (0.013 * j as f32);
        b.rope(c - x * 1.53, c + x * 1.53, 0.12, 0.019);
        if j == 1 {
            for k in -4..=4 {
                b.drum(c + x * (k as f32 * 0.33) - Y * 0.11, 0.061, 0.115, 6, LINEN);
            }
        }
    }
    // Mooring bollards along the slip.
    for s in [-1., 1.] {
        let p = QUAY + vec3(-10.41, 0., s * 3.11);
        b.drum(p, 0.24, 1.12, 9, TAR);
        b.drum(p + Y * 1.13, 0.32, 0.12, 9, IRON);
        b.lay(284, 0.032, Y, 0x02bf9962, |t| {
            p + rad(t * std::f32::consts::TAU * 4.11) * 0.269 + Y * (0.683 + t * 0.26)
        });
        b.drum(p + Y * 0.139, 0.266, 0.071, 16, IRON);
        b.drum(p + Y * 1.121, 0.271, 0.034, 16, 0x03746549);
        for k in 0..6 {
            let d = rad(circle(k, 6));
            b.pin(p + d * 0.192 + Y * 1.238, Y * 0.026, 0.027, 0x03645544);
        }
        b.block(p, 0.25, 1.18);
        b.rope(p + Y * 0.92, p - X * 1.72 + Z * s * 3.8 - Y * 2.56, 0.35, 0.061);
    }
    // Brass and enamel double-sided sign by the pilot. A miniature of the
    // badge sewn into the mail boat's envelope and printed on the post bags.
    let p = QUAY + vec3(-5.72, 0., -3.77);
    b.block(p, 0.19, 3.01);
    b.bx(p + Y * 1.43, vec3(0.16, 2.86, 0.16), 0., TAR);
    b.drum(p, 0.139, 0.28, 8, IRON);
    for h in [0.27, 0.34, 2.19, 2.65, 2.85] {
        b.drum(p + Y * h, 0.143, 0.038, 8, TRIM);
    }
    b.cone(p + Y * 2.874, 0.116, 0.047, 0.107, 8, TRIM);
    b.crystal(p + Y * 2.955, 0.114, 0.27, GLOW);
    let rail = p + Y * 2.66;
    b.beam(rail - Z * 0.17, rail + Z * 1.59, 0.103, TAR);
    b.beam(rail + Y * 0.06, rail + Z * 1.59 + Y * 0.06, 0.027, TRIM);
    b.beam(rail - Y * 0.49, rail + Z * 0.487, 0.074, TRIM);
    b.crystal(rail + Z * 1.59, 0.096, 0.173, TRIM);
    let s = p + Y * 1.969 + Z * 0.83;
    for j in [-1., 1.] {
        let root = s + Z * 0.412 * j + Y * 0.465;
        b.arc(root + Y * 0.077, Z, Y, 0.057, 0.083, 0.04, 0., std::f32::consts::TAU, 12, TRIM);
        b.beam(root + Y * 0.131, root + Y * 0.22, 0.036, IRON);
        b.beam(s + Y * 0.463 * j - Z * 0.608, s + Y * 0.463 * j + Z * 0.608, 0.043, TRIM);
        b.beam(s + Z * 0.594 * j - Y * 0.461, s + Z * 0.594 * j + Y * 0.461, 0.039, TRIM);
        b.panel(s + X * 0.071 * j, -Z * 0.582 * j, Y * 0.457, super::atelier::paint(47), 1., 1.);
    }
    b.bx(s, vec3(1.18, 0.91, 0.125), FRAC_PI_2, 0x0e44322a);
    pasture(b, rng);
}

// House and mill on one continuous shelf of soil. Wind scours the lip,
// exposing short bands of pale bedrock. Only seen through the glass or
// from a seat on the courier. No collision in this distant courtyard.
fn pasture(b: &mut Builder, rng: &mut Rng) {
    use super::{atelier::*, hills::MOSS, ornament::*};
    let p = PASTURE;
    let solids = b.walk.blocks.len();
    let lamps = b.walk.lamps.len();
    super::hills::ledge(b, p, 18.41, rng);
    for j in 0..13 {
        let t = circle(j, 13);
        let d = rad(t);
        let q = p + d * rng.range(14., 17.3) - Y * 4.;
        let h = if d.z > 0.2 { rng.range(6., 11.) } else { rng.range(3.74, 4.21) };
        b.outcrop(q, vec3(rng.range(4.31, 6.35), h, rng.range(2.87, 4.11)), t, 0x0c978771, Some(MOSS), rng);
        if d.z < 0. {
            for k in [-1., 1.] {
                b.drift(q + Y * (h - 0.081) + d * 2.087 + Y.cross(d) * k, d, rng.range(1.224, 3.57), LEAF, rng);
            }
        }
    }
    for at in [
        (-11., -3., 1.4),
        (-6., 8., 1.32),
        (10., 8., 1.61),
        (12.8, -4., 1.31),
        (-13.2, 2.9, 1.08),
        (8.4, 4.2, 1.49),
        (-10., 4.2, 1.47),
    ] {
        b.tree(p + vec3(at.0, 0., at.1), at.2, at.0 < -10., rng);
    }
    let tower = p + X * 4.;
    let pathway = |t: f32| p + X * (3.957 - 4.283 * t + 0.914 * (5.94 * t).sin()) - Z * (2.911 + 14.39 * t) + Y * 0.027;
    for j in 0..19 {
        let a = j as f32 / 19.;
        let q = pathway(a);
        let next = pathway(a + 1. / 19.);
        let w = X * rng.range(0.741, 1.13);
        b.poly(&[q - w, q + w, next + w, next - w], Y, 0x0dba9971);
    }
    for i in 0..12 {
        let q = p + vec3(-12. + i as f32 * 2.17, 0., -7.91);
        b.bx(q + Y * 0.722, vec3(0.149, 1.49, 0.171), 0., TAR);
        b.drum(q + Y * 1.43, 0.15, 0.097, 6, MARL);
        if i != 6 && i != 11 {
            for h in [0.57, 1.147] {
                b.beam(q + Y * h, q + X * 2.17 + Y * h, 0.132, SALT);
            }
        }
    }
    // Alternating rows of barley, white strawberries and indigo flowers.
    for i in 0..11 {
        for j in 0..15 {
            let o = p + vec3(-10. + i as f32 * 0.883 + rng.range(-0.174, 0.137), 0., -12. + j as f32 * 0.543);
            if o.distance(p) > 14.9 || o.x > p.x - 1.1 {
                continue;
            }
            let c = match i % 4 {
                0 | 1 => 0x13f9d373,
                2 => 0x13a397e5,
                _ => 0x13fff6dc,
            };
            b.tuft(o, rng.range(1.281, 2.13), 0x088b9e4d, rng);
            b.flower(o, rng.range(1.127, 2.39), c, rng);
        }
    }
    for _ in 0..96 {
        let o = p + rad(rng.angle()) * rng.range(12.6, 17.8);
        b.tuft(o, rng.range(0.681, 1.916), 0x0879913b, rng);
        b.flower(o, rng.range(0.931, 1.935), 0x13f4dd9c, rng);
    }
    let barn = p + vec3(-3.91, 0., 1.);
    b.bx(barn + Y * 1.89, vec3(6.305, 3.78, 4.67), 0., MARL);
    b.hip(barn + Y * 3.87, -Z, 3.784, 2.963, 2.861, VERMILION);
    for j in [-1., 1.] {
        b.window_bay(barn + Y * 1.611 + X * j * 1.506 - Z * 2.353, -Z, 1.317, 1.3, 1, rng);
        b.bx(barn + Y * 1.341 + X * 3.13 * j - Z * 2.256, vec3(0.233, 2.82, 0.236), 0., OAK);
    }
    b.bx(barn + Y * 5.461 + X * 2.061, vec3(0.611, 3.147, 0.671), 0., STONE);
    b.bx(barn + Y * 7.092 + X * 2.061, vec3(0.85, 0.117, 0.892), 0., OAK);
    b.cone(tower, 3.09, 2.05, 10.51, 18, LIME);
    b.tiled_roof(tower + Y * 10.57, 2.861, 3.48, 18, VERMILION, true);
    b.drum(tower + Y * 10.34, 2.76, 0.18, 18, TAR);
    b.drum(tower + Y * 3.59, 2.96, 0.29, 18, TAR);
    b.frieze(tower + Y * 3.647, 2.976, 0.196, 36, BRAID, 24.);
    b.bx(tower + Y * 1.48 - Z * 2.96, vec3(1.4, 2.97, 0.22), 0., TAR);
    for i in 0..12 {
        let d = rad(circle(i, 12));
        b.beam(tower + d * 2.82 + Y * 3.71, tower + d * 2.193 + Y * 10.39, 0.144, OAK);
        if i % 2 == 0 {
            b.grille(tower + d * 2.582 + Y * 6.17, Y.cross(d) * 0.438, Y * 0.767, true);
        }
    }
    let hub = tower + Y * 8.3 - Z * 3.07;
    b.beam(hub, hub + Z * 1.55, 0.49, TAR);
    for i in 0..4 {
        let a = circle(i, 4) + 0.57;
        let v = X * a.cos() + Y * a.sin();
        let n = Z.cross(v);
        b.beam(hub, hub + v * 6.91, 0.193, 0x1e523e2b);
        b.beam(hub + v * 1.531 + n * 1.194, hub + v * 6.849 + n * 1.194, 0.081, 0x1e714d30);
        for j in 0..7 {
            let u = hub + v * (1.54 + 0.77 * j as f32);
            b.beam(u, u + n * 1.19, 0.11, 0x1e714d30);
            b.poly(
                &[u, u + n * 1.09, u + n * 1.09 + v * 0.72, u + v * 0.72],
                -Z,
                if j == 5 { 0x1fcb733f } else { 0x1feadbbd },
            );
        }
    }
    b.arc(hub - Z * 0.151, X, Y, 0.391, 0.537, 0.43, 0., 6.283185, 24, TRIM);
    b.panel(hub - Z * 0.37, X * 0.424, Y * 0.424, ROSACE, 1., 1.);
    b.walk.blocks.truncate(solids);
    b.walk.lamps.truncate(lamps);
}
