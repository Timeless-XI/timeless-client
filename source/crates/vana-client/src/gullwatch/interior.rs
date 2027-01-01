//! The Returning Tide and the Last Letter. Local materials, different
//! trades. Both of these rooms are open to anyone on the public walk.
use super::{atelier::*, islands::*, mesh::*, ornament::*};
use glam::{Vec3, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const DARK: u32 = 0x0e4f342b;
const BEESWAX: u32 = 0x02fce5af;
const BRASS: u32 = 0x03b7894e;
const CLAY: u32 = 0x02a05e3f;
const COBALT: u32 = 0x0f285572;
impl Builder {
    pub fn taper_light(&mut self, p: Vec3, s: f32) {
        self.drum(p, s * 0.123, s * 0.016, 12, BRASS);
        self.cone(p + Y * 0.016 * s, 0.092 * s, 0.049 * s, 0.061 * s, 12, BRASS);
        self.drum(p + Y * s * 0.075, s * 0.043, s * 0.18, 12, BEESWAX);
        self.drum(p + Y * s * 0.252, s * 0.008, s * 0.028, 5, DARK);
        self.ring(p + Y * s * 0.015, 0.116 * s, 0.008 * s, 0.016 * s, 20, 0x03deac65);
        self.ring(p + Y * s * 0.081, 0.051 * s, 0.011 * s, 0.016 * s, 16, 0x03996e3e);
        self.cone(p + Y * s * 0.253, 0.043 * s, 0.037 * s, 0.011 * s, 12, BEESWAX);
        self.cone(p + Y * s * 0.261, 0.028 * s, 0.033 * s, 0.004 * s, 12, 0x02c89155);
        for j in 0..6 {
            let t = circle(j, 6) + 0.11 * (j as f32).cos();
            let a = p + rad(t) * s * 0.042;
            let drop = 0.017 + 0.062 * ((t * 3.17 + 1.52).cos() * 0.5 + 0.5);
            self.cone(a + Y * s * (0.257 - drop), 0.002 * s, s * 0.006, drop * s, 6, BEESWAX);
            self.cone(a + Y * s * (0.251 - drop), 0.002 * s, s * 0.0041, 0.011 * s, 6, BEESWAX);
        }
        let stub = p + Y * s * 0.267;
        for j in 0..9 {
            let d = rad(circle(j, 9));
            let e = rad(circle(j + 1, 9));
            let n = (d + e).normalize();
            for (h, h2, r, r2) in [
                (0., 0.171, 0.004, 0.015),
                (0.171, 0.348, 0.015, 0.014),
                (0.348, 0.591, 0.014, 0.008),
                (0.591, 1., 0.008, 0.0007),
            ] {
                let a = stub + Y * s * 0.082 * h;
                let f = stub + Y * s * 0.082 * h2;
                self.mapped(
                    &[a + d * s * r, a + e * s * r, f + e * s * r2, f + d * s * r2],
                    n,
                    FLAME,
                    &[[-17., h], [-17., h], [-17., h2], [-17., h2]],
                );
            }
        }
        self.walk.lamps.push((p + Y * 0.307 * s, 1.24 * s));
    }
    fn kettle(&mut self, p: Vec3, d: Vec3, s: f32) {
        super::kiln::kettle(self, p, d, s, true);
    }
    pub fn hearth(&mut self, p: Vec3, f: Vec3, w: f32) {
        let x = Y.cross(f);
        let span = w * 0.395;
        self.wall(p + f * 0.461, span * 2., 0.991, 3.49, f.x.atan2(f.z));
        self.box_axes(p + f * 0.139 + Y * 1.61, x * span, f * 0.181, Y * 1.68, 0x014b4035);
        self.box_axes(p + f * 0.571 + Y * 0.138, x * (span + 0.114), f * 0.546, Y * 0.166, SLATE);
        self.box_axes(p + f * 0.876 + Y * 1.916, x * (span + 0.182), f * 0.244, Y * 0.074, TRIM);
        self.box_axes(p + f * 0.487 + Y * 2.031, x * (span + 0.186), f * 0.649, Y * 0.094, 0x014d4841);
        self.panel(p + f * 1.149 + Y * 2.032, x * (span + 0.189), Y * 0.083, CANOPY, 7., 1.);
        for k in [-1., 1.] {
            for j in 0..5 {
                let q = p + x * (span - 0.209) * k + f * 0.534 + Y * (0.441 + j as f32 * 0.318);
                self.box_axes(q, x * 0.274, Y * 0.151, f * 0.413, tint(STONE, 0.85 + 0.039 * j as f32));
            }
            self.drum(p + x * 0.51 * k + Y * 0.266 + f * 0.844, 0.036, 0.38, 8, DARK);
            let end = p + x * 0.67 * k + Y * 2.156 + f * 0.86;
            self.taper_light(end, 1.02);
            self.jar(end + x * 0.237 * k, 0.092, COBALT);
        }
        let crown = p + Y * 1.875 + f * 0.738;
        super::ingleside::surround(self, p, f, span);
        self.box_axes(p + Y * 3.361 + f * 0.273, x * (span * 0.659), Y * 1.267, f * 0.483, MARL);
        self.scallop(crown + Y * 1.178 + f * 0.121, f, 0.437);
        let coals = p + f * 0.677 + Y * 0.337;
        // Split logs on the two dogs. Offset each bank of flame and
        // expose a bed of coals through the gap in the front grate.
        let mut rng = Rng(412579);
        for i in 0..47 {
            let a = rng.range(-0.473, 0.473);
            let z = rng.range(-0.22, 0.217);
            let t = coals + x * a + f * z + Y * rng.range(0.008, 0.048);
            let r = rng.range(0.026, 0.067);
            self.cone(t, r, r * 0.43, r * 0.696, 5, if i % 4 == 0 { 0x04322b27 } else { 0x06dc4717 });
        }
        for k in [-1., 1.] {
            let z = coals + x * k * 0.323;
            self.beam(z + f * 0.207 + Y * 0.54, z + f * 0.207 - Y * 0.049, 0.046, DARK);
            self.beam(z + f * 0.216 + Y * 0.121, z - f * 0.246 + Y * 0.121, 0.049, DARK);
            self.drum(z + f * 0.21 + Y * 0.542, 0.041, 0.043, 8, TRIM);
            for j in [0., 1., 2.] {
                let t = coals + x * k * (0.049 + j * 0.094) + Y * 0.013;
                self.beam(t + f * 0.256, t + f * 0.222 + Y * 0.309, 0.016, DARK);
            }
        }
        for h in [0.06, 0.281] {
            self.beam(coals - x * 0.511 + Y * h + f * 0.245, coals + x * 0.511 + Y * h + f * 0.245, 0.034, DARK);
        }
        for i in 0..4 {
            let q = coals + Y * (0.149 + 0.089 * (i / 2) as f32) + f * ((i % 2) as f32 - 0.5) * 0.248;
            let l = q - x * 0.421 + Y * rng.range(-0.041, 0.041) - f * 0.04;
            let r = q + x * 0.421 + Y * rng.range(-0.041, 0.041) + f * 0.07;
            self.beam(l, r, 0.119, 0x0e39221b);
            for j in 0..9 {
                let start = l.lerp(r, rng.range(0.013, 0.904)) + Y * rng.range(-0.046, 0.056);
                self.beam(
                    start + f * 0.06,
                    start + x * rng.range(0.028, 0.079) + f * 0.061,
                    0.011,
                    if j % 3 == 0 { 0x06e46124 } else { 0x04383533 },
                );
            }
        }
        for (i, (offset, height, width)) in
            [(-0.241, 0.92, 0.508), (-0.062, 0.819, 0.442), (0.059, 0.714, 0.459), (0.153, 0.574, 0.436)]
                .into_iter()
                .enumerate()
        {
            let pos = coals + f * offset + Y * 0.039;
            let side = x * width;
            let h = Y * height;
            let lo = 2. * i as f32;
            self.mapped(
                &[pos - side, pos + side, pos + side + h, pos - side + h],
                f,
                0xfbc9752c,
                &[[lo, 0.], [lo + 1., 0.], [lo + 1., 1.], [lo, 1.]],
            );
        }
        for j in 0..21 {
            let u = rng.range(-0.392, 0.384);
            let dz = rng.range(-0.178, 0.083);
            let v = coals + x * u + f * dz + Y * 0.223;
            let seed = 21. + j as f32;
            let st = [[seed, 0.]; 3];
            self.mapped(&[v - x * 0.008, v + x * 0.008, v + Y * 0.024], f, 0xfbdc6722, &st);
        }
        self.walk.lamps.push((coals + Y * 0.233, 4.73));
        self.kettle(p + f * 0.928 + Y * 2.126, x, 0.964);
    }
}

impl Builder {
    // Half-height wood paneling, ceramic dado and glazed transoms.
    pub fn wall_panel(&mut self, o: Vec3, u: Vec3, w: f32, i: usize, tavern: bool, rng: &mut Rng) {
        let f = -u;
        let x = Y.cross(f);
        let stop = if tavern { CANOPY } else { BRAID };
        let wood = if tavern { DARK } else { 0x0e375058 };
        let inside = o + f * 0.151;
        for k in [-1., 1.] {
            let face = o + f * k * 0.146;
            self.box_axes(face + Y * 0.627, x * w * 0.503, Y * 0.631, f * 0.06, wood);
            for j in 0..4 {
                let span = w - 1.126;
                let at = face + f * 0.086 * k + Y * 0.607 + x * span * ((j as f32 + 0.5) / 4. - 0.5);
                self.panel(at, x * span * 0.117, Y * 0.321, MARQUETRY, 1., 1.);
            }
            for y in [0.137, 1.147, 4.209] {
                self.box_axes(face + Y * y, x * w * 0.507, Y * 0.077, f * 0.111, if y == 1.147 { BRASS } else { wood });
            }
            self.panel(face + f * 0.092 * k + Y * 1.31, x * (w * 0.5 - 0.409), Y * 0.103, stop, 6., 1.);
            self.panel(face + f * 0.095 * k + Y * 4.012, x * w * 0.497, Y * 0.13, stop, 6., 1.);
        }
        if tavern && i == 4 {
            self.hearth(o, f, w);
            return;
        }
        let dark = if tavern { 0x0e66462c } else { 0x0e354b51 };
        for k in [-1., 1.] {
            let face = o + f * k * 0.208;
            let top = face + Y * 3.421;
            let arc = |j: f32| top + x * w * 0.306 * j.sin() + Y * 0.453 * j.cos();
            for j in 0..20 {
                let a = PI * (j as f32 / 20. - 0.5);
                let b = a + PI / 20.;
                self.poly(
                    &[top, arc(a), arc(b)],
                    f * k,
                    if j % 4 < 2 {
                        0x83dba454
                    } else if tavern {
                        0x838d3d27
                    } else {
                        0x832e616d
                    },
                );
                self.beam(arc(a), arc(b), 0.072, dark);
                if j % 4 == 0 {
                    self.beam(top + f * k * 0.051, arc(a) + f * k * 0.051, 0.032, TRIM);
                }
            }
            let boss = top + f * k * 0.119 + Y * 0.083;
            self.pin(boss - f * k * 0.064, f * k * 0.079, 0.19, TRIM);
            self.panel(boss + f * k * 0.026, x * k * 0.168, Y * 0.168, ROSACE, 1., 1.);
            for j in [-1., 1.] {
                self.box_axes(face + Y * 2.422 + x * w * 0.302 * j, x * 0.066, Y * 1.061, f * 0.089, dark);
                self.box_axes(face + Y * (2.448 + 0.977 * j), x * w * 0.329, Y * 0.054, f * 0.083, dark);
            }
        }
        if (tavern || i % 3 != 0) && i % 2 == 1 {
            self.sill(o + u * 0.383 + Y * 1.379, u, w * 0.659, rng);
        }
        // Folded linen. Narrow panels leave a view of the leaded glass.
        for k in [-1., 1.] {
            let c = if tavern { 0x149a493a } else { 0x14417076 };
            let at = |t: f32, j: f32| {
                let fold = 0.08 * (j * 15.231).cos();
                let knot = (t * PI * 0.739).sin().powi(3);
                inside
                    + Y * (3.78 - 2.32 * t)
                    + x * k * (w * 0.301 + 0.281 * knot + (j - 0.5) * (0.538 - knot * 0.418))
                    + f * (0.341 + fold * (1. - knot * 0.739))
            };
            for j in 0..9 {
                for s in 0..10 {
                    let a = s as f32 / 10.;
                    let v = j as f32 / 9.;
                    let q = at(a, v);
                    let b = at(a, v + 1. / 9.);
                    let d = at(a + 0.1, v);
                    let e = at(a + 0.1, v + 1. / 9.);
                    let n = (b - q).cross(d - q).normalize_or(f);
                    self.poly(
                        &[q, b, e, d],
                        n * n.dot(f).signum(),
                        if s == 6 || s == 9 || j == 0 { TRIM } else { tint(c, 0.769 + 0.183 * (j % 2) as f32) },
                    );
                }
            }
            self.crystal(at(0.65, 0.486) + f * 0.075 - Y * 0.261, 0.053, 0.231, HONEY);
        }
        self.beam(
            inside + Y * 3.79 - x * w * 0.482 + f * 0.367,
            inside + Y * 3.79 + x * w * 0.482 + f * 0.367,
            0.071,
            TRIM,
        );
        if tavern && (i == 6 || i == 8) || !tavern && i == 3 {
            for j in 0..5 {
                let q = inside + Y * 1.534 + x * (j as f32 - 2.) * 0.247 + f * 0.107;
                if j == 0 || j == 4 {
                    self.taper_light(q, 0.863);
                } else {
                    self.jar(q, rng.range(0.081, 0.109), [COBALT, TILE, PALE, CLAY, TILE][j]);
                }
            }
        }
    }
    pub fn chandelier(&mut self, cap: Vec3, r: f32, a: f32, tavern: bool) {
        let cloth = if tavern { CANOPY } else { BRAID };
        let o = cap - Y * 1.147;
        let brass = if tavern { HONEY } else { TRIM };
        self.pendant(cap, 1.076, 1.36, LIGHT);
        self.drum(cap - Y * 0.094, 0.463, 0.107, 18, brass);
        self.ring(o, 0.812, 0.119, 0.134, 36, brass);
        self.frieze(o - Y * 0.047, 0.883, 0.094, 36, cloth, 24.);
        for j in 0..6 {
            let d = rad(circle(j, 6));
            self.beam(cap - Y * 0.191, o + d * 0.824, 0.037, DARK);
            self.beam(o + d * 0.562, o + d * 1.146, 0.038, BRASS);
            self.pendant(o + d * 1.086, 0.121, 0.553, LIGHT);
        }
        for j in [9, 0, 1] {
            let u = rad(a + circle(j, 10));
            self.arcade(
                cap + u * (r * 0.9) - Y * 1.361,
                Y.cross(u),
                r * 0.298,
                1.19,
                0.303,
                if tavern { 0x02e8c291 } else { MARL },
            );
        }
        // The posts inside the entrance are deliberately absent. A pair
        // of chained lamp cups marks where full pillars would obstruct it.
        for k in [-1., 1.] {
            let d = rad(a + PI * 0.1 * k);
            self.pendant(cap + d * r * 0.931, 0.921, 0.868, LIGHT);
        }
    }
}

pub fn dress(b: &mut Builder, rng: &mut Rng) {
    let tavern = TIDE - X * 2.1;
    let post = LETTER + X * 2.41;
    // Broad worn carpets with a separate runner up to each counter.
    for (o, r, f, red) in [(tavern, 3.801, X, true), (post, 3.291, -X, false)] {
        b.framed_rug(o + Y * 0.037, f, 2.38, r * 1.719, red);
        for k in [-1., 1.] {
            let q = o + Y.cross(f) * k * 1.88;
            b.framed_rug(q + Y * 0.029, f, 1.19, r * 1.031, red);
        }
        b.border(o + Y * 0.021, r, 0.391, 64, if red { CANOPY } else { BRAID }, 32.);
    }
    // The spare guest's place is still free for a meal. Put the tray,
    // folded towels and honey jar at the bar, clear of that place.
    let bar = TIDE + vec3(-1.39, 1.016, -0.761);
    b.box_axes(bar, X * 0.253, Y * 0.018, Z * 0.563, DARK);
    b.kettle(bar + Y * 0.019 - Z * 0.243, Z, 0.876);
    for k in [-1., 1.] {
        let p = bar + Y * 0.022 + Z * 0.221 + X * 0.116 * k;
        super::kiln::dish(b, p, 0.556, 1);
        super::kiln::cup(b, p + Y * 0.011, 0.971, Z, k < 0.);
    }
    b.taper_light(bar - Z * 0.791, 1.197);
    let l = LETTER + vec3(-0.067, 1.019, -1.191);
    b.taper_light(l - X * 0.157 + Z * 1.29, 1.27);
    // Wound twine and postal seals on the working desk.
    for i in 0..4 {
        let p = l + Z * (0.298 + i as f32 * 0.026) + Y * 0.062 * i as f32;
        b.bx(p + Y * 0.029, vec3(0.386, 0.057, 0.236), -0.112, 0x02f4d8a9);
    }
    b.box_axes(l + Y * 0.248 + Z * 0.327, X * 0.201, Y * 0.012, Z * 0.011, DARK);
    b.box_axes(l + Y * 0.249 + Z * 0.322, X * 0.012, Y * 0.012, Z * 0.139, DARK);
    b.drum(l + Y * 0.262 + Z * 0.337, 0.067, 0.025, 8, CLAY);
    for j in 0..3 {
        let p = l + Z * (0.829 + 0.02 * j as f32) + X * j as f32 * 0.027;
        let end = p + Y * rng.range(0.412, 0.574) + Z * rng.range(-0.186, 0.289);
        b.beam(p, end, 0.016, DARK);
        let side = (end - p).cross(X).normalize() * 0.058;
        let q = p.lerp(end, 0.794);
        b.poly(&[p.lerp(end, 0.56), q + side, end + Y * 0.071, q - side], -X, PALE);
    }
    // Brass rails along the kitchen pass and carved panels under both desks.
    for (p, f, n) in [(TIDE + vec3(-1.45, 0., -1.52), X, 5), (LETTER + vec3(-0.1, 0., -1.16), -X, 5)] {
        let side = Y.cross(f);
        for j in 0..n {
            let q = p + f * 0.35 + side * ((j as f32 - 2.) * 0.586);
            b.panel(q + Y * 0.453, side * 0.263, Y * 0.263, MARQUETRY, 1., 1.);
        }
    }
}
