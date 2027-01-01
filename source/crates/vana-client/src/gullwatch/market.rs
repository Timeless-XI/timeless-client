//! Market and household props. Counters and their routes originate at the
//! same desk locations as the people in the service register.
use super::{
    islands::*,
    mesh::*,
    town::{self, Id},
};
use glam::{Vec3, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const TEAL: u32 = 0x14446766;
const RED: u32 = 0x148d473a;
const INDIGO: u32 = 0x14374c61;
const OCHRE: u32 = 0x14ad7233;
const CANVAS: u32 = 0x14c8b584;
const PARCHMENT: u32 = 0x02f0d49b;
const CLAY: u32 = 0x02b96249;
const FIG: u32 = 0x028c4c53;
const PLANK: u32 = 0x0e784834;
const DARK: u32 = 0x0e512f28;

impl Builder {
    pub fn book(&mut self, p: Vec3, a: f32, c: u32) {
        // A closed copy. The page block is recessed to leave the two
        // leather boards proud. Keep the old stack pitch at every desk.
        let z = rad(a);
        let x = Y.cross(z);
        let id = ((p.x * 173. + p.z * 293. + (p.y * 7.53).round()).abs() * 13.) as usize % 16;
        let hide = 0xe6000000 | (c & 0xffffff);
        let cover = 0x0e000000 | (c & 0xffffff);
        for y in [0.0095, 0.088] {
            self.bx(p + Y * y, vec3(0.344, 0.018, 0.423), a, cover);
        }
        let q = p + Y * 0.0982;
        let lay = |u: f32, v: f32| q + x * ((u - 0.5) * 0.343) + z * ((v - 0.5) * 0.421);
        let ink = if id % 3 == 0 { -95. } else { -93. };
        self.mapped(
            &[lay(0., 0.), lay(1., 0.), lay(1., 1.), lay(0., 1.)],
            Y,
            hide,
            &[[ink, 0.], [ink + 1., 0.], [ink + 1., 1.], [ink, 1.]],
        );
        let edge = p + Y * 0.049;
        for (f, t) in [(x * 0.157, z * 0.198), (z * 0.198, x * 0.157), (-z * 0.198, x * 0.157)] {
            let c = edge + f;
            let y = Y * 0.032;
            self.mapped(
                &[c - t - y, c + t - y, c + t + y, c - t + y],
                f.normalize(),
                0xe6f9dab3,
                &[[-91., 0.], [-90., 0.], [-90., 1.], [-91., 1.]],
            );
        }
        // Round the spine over the sewn gatherings. Use the same binder's
        // dies for the gold ornaments here as on the shelved books.
        let spine = edge - x * 0.157;
        let row = |v: f32, u: f32| {
            let h = 0.046 * (v * 2. - 1.);
            let def = 0.026 * (v * PI).sin();
            (
                spine + Y * h - x * def + z * ((u - 0.5) * 0.423),
                (Y * (v - 0.5) * 1.813 - x).normalize(),
                [((id % 8) as f32 + v * 0.964 + 0.018) / 8., ((id / 8) as f32 + u * 0.988 + 0.006) / 2.],
            )
        };
        for j in 0..6 {
            let v = j as f32 / 6.;
            let w = (j + 1) as f32 / 6.;
            let four = [row(v, 0.), row(v, 1.), row(w, 1.), row(w, 0.)];
            self.smooth(&four.map(|s| s.0), &four.map(|s| s.1), 0x7fffffff, &four.map(|s| s.2));
        }
        for side in [-1., 1.] {
            let end = spine + z * 0.2115 * side;
            let cap = |j| row(j as f32 / 6., if side > 0. { 1. } else { 0. }).0;
            for j in 0..6 {
                self.poly(&[end, cap(j), cap(j + 1)], z * side, cover);
            }
            let plate = q + z * 0.206 * side + x * 0.166;
            let s = plate + Y * 0.0005;
            self.poly(&[s, s - x * 0.038, s - z * 0.038 * side], Y, 0x03bd9051);
        }
        if id % 4 == 0 {
            let line = q - Y * 0.04 + z * 0.191 + x * 0.045;
            let tip = line + z * 0.076 + x * 0.013 - Y * 0.026;
            let w = x * 0.009;
            self.poly(&[line - w, tip - w, tip + w, line + w], Y, 0x14722534);
        }
    }
    pub fn jar(&mut self, p: Vec3, r: f32, c: u32) {
        super::kiln::jar(self, p, r, c);
    }
    pub fn crate_box(&mut self, p: Vec3, a: f32, w: f32) {
        let f = rad(a);
        let x = Y.cross(f);
        self.bx(p + Y * w * 0.5, Vec3::splat(w * 0.96), a, PLANK);
        for k in [-1., 1.] {
            for t in [-1., 1.] {
                let q = p + (f * k + x * t) * w * 0.46;
                self.bx(q + Y * w * 0.5, vec3(0.09, 1., 0.09) * w, a, tint(WOOD, 1.21));
            }
            self.bx(p + Y * w * (0.5 + 0.414 * k), vec3(1.02, 0.071, 1.02) * w, a, TRIM);
            self.beam(
                p + Y * w * 0.16 + x * w * 0.39 + f * w * 0.496 * k,
                p + Y * w * 0.84 - x * w * 0.39 + f * w * 0.496 * k,
                w * 0.075,
                WOOD,
            );
        }
        self.wall(p, w, w, w, a);
    }
    // A cooper would steam the staves, then drive the iron hoops over the
    // belly. Keep the former collision cylinder, even at the narrow foot.
    pub fn cask(&mut self, p: Vec3, r: f32) {
        self.block(p, r, r * 2.61);
        let mut seed = Rng((437. * p.x.abs() + 1077. * p.z.abs()) as u32 + 83);
        let phase = seed.angle();
        let plank = if seed.next() < 0.5 { 0x0e946546 } else { 0x0e775039 };
        let stave = |h: f32| 0.996 - 0.091 * (h - 1.3).powi(2);
        let pt = |dir: Vec3, y: f32, w: f32| p + (Y * y + dir * w) * r;
        let mut top = vec![];
        for j in 0..20 {
            let a = phase + circle(j, 20);
            let z = phase + circle(j + 1, 20);
            let n = rad(0.5 * (a + z));
            let width = seed.range(-0.006, 0.003);
            let c = tint(plank, seed.range(0.78, 1.21));
            let at = |t: f32, y: f32, s: f32| pt(rad(t), y, stave(y) + s + width);
            let rise = [0., 0.44, 0.926, 1.3, 1.674, 2.16, 2.6];
            for h in rise.windows(2) {
                let (l, u) = (h[0], h[1]);
                let m = (n + Y * (0.091 * (l + u - 2.6))).normalize();
                let v = [at(a, l, 0.), at(z - 0.015, l, 0.), at(z - 0.015, u, 0.), at(a, u, 0.)];
                self.poly(&v, m, c);
                self.poly(&[v[1], at(z, l, -0.009), at(z, u, -0.009), v[2]], m, tint(c, 0.47));
            }
            self.poly(
                &[at(a, 2.6, 0.), at(z, 2.6, 0.), pt(rad(z), 2.6, 0.784), pt(rad(a), 2.6, 0.784)],
                Y,
                tint(c, 1.066),
            );
            self.poly(
                &[pt(rad(z), 2.6, 0.784), pt(rad(a), 2.6, 0.784), pt(rad(a), 2.53, 0.784), pt(rad(z), 2.53, 0.784)],
                -n,
                tint(c, 0.67),
            );
            top.push(pt(rad(a), 2.553, 0.786));
        }
        let lid = 0x0ea27551;
        self.poly(&top, Y, lid);
        let axis = rad(phase + 1.);
        let side = Y.cross(axis);
        for j in -2..=2 {
            let dist = (j as f32 + 0.13) * 0.267;
            let q = pt(side, 2.555, dist);
            let h = axis * (0.77f32.powi(2) - dist * dist).sqrt() * r;
            let l = side * 0.009 * r;
            self.poly(&[q - h - l, q - h + l, q + h + l, q + h - l], Y, DARK);
        }
        let cork = pt(axis, 2.554, 0.45);
        self.drum(cork, 0.116 * r, 0.017 * r, 10, 0x044e4033);
        self.drum(cork + Y * 0.015 * r, 0.092 * r, 0.023 * r, 10, lid);
        for (j, h) in [0.16, 0.73, 1.87, 2.44].iter().copied().enumerate() {
            let (a, z) = (h - 0.064, h + 0.064);
            let (l, k) = (stave(a), stave(z));
            let iron = 0x043c4247;
            super::kiln::wheel(
                self,
                p,
                r,
                &[(a, l - 0.023), (a, l + 0.021), (z, k + 0.021), (z, k - 0.022)],
                24,
                iron,
                0.,
            );
            for side in [-1., 1.] {
                let dir = rad(phase + j as f32 * 2.7 + side * 0.093);
                self.pin(pt(dir, h, stave(h) + 0.003), dir * 0.044 * r, 0.032 * r, 0x037d6d58);
            }
        }
    }
    pub fn desk(&mut self, p: Vec3, a: f32, w: f32, letters: bool) {
        let f = rad(a);
        let x = Y.cross(f);
        self.wall(p, w, 0.74, 1., a);
        self.bx(p + Y * 0.47, vec3(w, 0.9, 0.62), a, PLANK);
        self.bx(p + Y * 0.94, vec3(w + 0.15, 0.12, 0.83), a, DARK);
        self.bx(p + Y * 0.87, vec3(w + 0.063, 0.045, 0.72), a, TRIM);
        self.bx(p + Y * 0.12, vec3(w + 0.05, 0.15, 0.7), a, SLATE);
        let count = w.ceil() as usize + 1;
        for i in 0..count {
            let q = p + x * ((i as f32 + 0.5) / count as f32 - 0.5) * w + f * 0.314;
            self.bx(q + Y * 0.51, vec3(w / count as f32 * 0.88, 0.53, 0.03), a, WOOD);
            if letters {
                self.bx(q + Y * 0.57 + f * 0.021, vec3(0.26, 0.087, 0.04), a, TRIM);
                self.bx(q + Y * 0.57 + f * 0.042, vec3(0.23, 0.053, 0.04), a, PARCHMENT);
            }
        }
    }
    pub fn pennant(&mut self, p: Vec3, a: f32, c: u32, s: f32) {
        let x = Y.cross(rad(a)) * s;
        let f = rad(a) * s;
        self.beam(p - x * 0.71, p + x * 0.71, s * 0.086, TRIM);
        for k in [-1., 1.] {
            self.crystal(p + k * x * 0.72 - Y * s * 0.16, 0.08 * s, 0.32 * s, GLOW);
        }
        let weave = match c {
            INDIGO => 0xffffff,
            TEAL => 0xe1fff7,
            OCHRE => 0xfff6e0,
            _ => 0xffedf0,
        };
        let cloth = super::atelier::PENNANT & 0xff000000 | weave;
        // Cantilever out beyond the stone capital. Both the drape and
        // its wind deflection have to clear the lip over the whole span.
        for k in [-1., 1.] {
            let seat = p + x * k * 0.403;
            self.beam(seat + f * 0.031, seat - f * 0.873, 0.052 * s, 0x03574939);
            self.beam(seat - f * 0.111, seat - f * 0.791 - Y * s * 0.39, 0.041 * s, 0x03806042);
        }
        // The same hanging as the archive, in a longer outdoor cut. Hard
        // folds under the fastenings open into a single loose water pleat.
        let face = rad(a);
        let cross = Y.cross(face);
        let point = |u: f32, v: f32| {
            let w = u * 2. - 1.;
            let roll = 0.031 * (PI * (w * 4.4 + 0.373 * v)).cos() * (1. - v * 0.562);
            let loose = 0.067 * v * (PI * (1.51 * w + v * 0.91)).sin() + 0.021 * v;
            let depth = roll * (0.412 + w * w * 0.871) + loose;
            let sag = 0.027 * (1. - w * w) + 0.019 * (1. + (9.42 * w).cos()) * v;
            p + x * w * 0.574 + f * (0.039 + depth + v * 0.078) - Y * s * (0.069 + 2.288 * v + sag)
        };
        let at = |j: usize, k: usize| {
            let u = j as f32 / 36.;
            let v = k as f32 / 12.;
            let q = point(u, v);
            let dx = point(u + 0.002, v) - point(u - 0.002, v);
            let dv = point(u, v + 0.003) - point(u, v - 0.003);
            (q, dv.cross(dx).normalize_or(face), [u, v])
        };
        for j in 0..36 {
            for k in 0..12 {
                let quad = [at(j, k), at(j + 1, k), at(j + 1, k + 1), at(j, k + 1)];
                self.smooth(&quad.map(|v| v.0), &quad.map(|v| v.1), cloth, &quad.map(|v| v.2));
            }
        }
        for k in -2..=2 {
            let pos = k as f32 * 0.234;
            let hub = p + x * pos * 1.148;
            self.arc(hub, face, Y, 0.049 * s, 0.064 * s, 0.029 * s, 0., PI * 2., 10, TRIM);
            let q = point(0.5 + pos, 0.);
            self.beam(hub - Y * 0.037 * s, q - Y * 0.056 * s, 0.037 * s, TRIM);
            self.pin(q - Y * 0.038 * s - face * 0.012 * s, f * 0.029, 0.025 * s, 0x03dbbd86);
        }
        for k in [-1., 1.] {
            self.pin(p + x * k * 0.607, cross * k * s * 0.102, 0.073 * s, 0x03755631);
        }
    }
    fn canopy(&mut self, p: Vec3, a: f32, c: u32, w: f32) {
        let f = rad(a);
        let x = Y.cross(f);
        for t in [-1., 1.] {
            for z in [-1.12, 1.33] {
                let q = p + f * z + x * (w * 0.5 - 0.19) * t;
                self.drum(q, 0.109, 2.9, 8, PLANK);
                for h in [0.13, 0.52, 2.43, 2.67] {
                    self.drum(q + Y * h, 0.136, 0.091, 8, TRIM)
                }
                self.block(q, 0.12, 2.86);
            }
        }
        let strip = |v: f32| p + Y * (2.74 + 0.74 * (v * PI).sin().powi(2)) + f * (v * 3.4 - 1.59);
        super::mantles::striped(self, p, f, w, c, c == RED || c == OCHRE);
        self.beam(strip(0.5) - x * w * 0.54, strip(0.5) + x * w * 0.54, 0.09, TRIM);
        self.beam(p + Y * 2.66 - x * w * 0.49 + f * 1.37, p + Y * 2.66 + x * w * 0.49 + f * 1.37, 0.08, DARK);
        for t in [-1., 1.] {
            let l = p + x * w * 0.362 * t + f * 1.35 + Y * 2.29;
            self.pendant(l + Y * 0.371, 0.082, 0.536, LIGHT);
            if let Some((_, power)) = self.walk.lamps.last_mut() {
                *power = 3.9;
            }
        }
    }
    fn stall(&mut self, p: Vec3, a: f32, color: u32, id: Id, rng: &mut Rng) {
        let f = rad(a);
        let x = Y.cross(f);
        let w = if id == Id::Exchange { 5.14 } else { 3.51 };
        if id != Id::Exchange {
            self.canopy(p, a, color, w)
        } else {
            self.auction_eaves(p, a);
            for k in [-1., 1.] {
                self.lamp(p + x * k * 2.35 + f * 1.22, 0.94, true)
            }
        }
        self.desk(p + f * 0.83, a, w - 0.48, id == Id::Mog);
        if matches!(id, Id::Mog | Id::Goods) {
            self.bx(p + Y * 0.305 - f * 0.19, vec3(w - 0.75, 0.61, 1.27), a, PLANK);
            self.wall(p - f * 0.19, w - 0.75, 1.27, 0.61, a);
        }
        self.wall(p - f * 1.04, w - 0.21, 0.4, 2.14, a);
        self.bx(p - f * 1.21 + Y * 1.09, vec3(w - 0.36, 2.18, 0.061), a, DARK);
        if id != Id::Exchange {
            self.shutter(p - f * 1.244, -f, w, color, id);
        }
        for h in [0.51, 1.28, 2.08] {
            let q = p - f * 1.03 + Y * h;
            self.bx(q, vec3(w - 0.42, 0.097, 0.39), a, WOOD);
            for j in 0..7 {
                let o = q + x * (j as f32 - 3.) * (w - 0.88) / 7. + Y * 0.049;
                if id == Id::Exchange || id == Id::Mog {
                    self.bx(o + Y * 0.19, vec3(0.31, 0.37, 0.286), a, if j % 2 == 0 { PLANK } else { WOOD });
                    self.bx(o + Y * 0.19 + f * 0.151, vec3(0.17, 0.061, 0.041), a, PARCHMENT);
                } else {
                    self.jar(o, rng.range(0.083, 0.157), [CLAY, PALE, TILE, FIG][j % 4]);
                }
            }
        }
        let q = p + f * 0.83 + Y * 1.006;
        match id {
            Id::Goods => {
                super::mantles::groceries(self, q, f);
            }
            Id::Tools => {
                for i in 0..6 {
                    let v = q + x * (i as f32 * 0.164 - 1.06);
                    self.drum(v, 0.071, 0.28, 8, SLATE);
                    self.crystal(v + Y * 0.28, 0.055, 0.12, TRIM)
                }
                for i in 0..4 {
                    let v = p + x * 1.11 + f * 0.55;
                    self.beam(v, v + Y * 2.47 + x * (i as f32 * 0.14 - 0.07), 0.052, WOOD)
                }
                self.jar(q + x * 0.58, 0.221, CLAY);
            }
            Id::Mender => {
                for i in 0..4 {
                    let v = q + x * (i as f32 * 0.58 - 0.89);
                    self.bx(v + Y * 0.066, vec3(0.53, 0.12, 0.56), a, [RED, TEAL, INDIGO, OCHRE][i]);
                    self.bx(v + Y * 0.15, vec3(0.5, 0.059, 0.44), a, CANVAS);
                }
            }
            _ => {
                for k in 0..4 {
                    self.book(
                        q - x * 0.97 + Y * k as f32 * 0.096,
                        a + k as f32 * 0.081,
                        if k % 2 == 0 { TEAL } else { RED },
                    );
                }
                self.book(q, a, SLATE);
                self.jar(q + x * 0.92, 0.1, INDIGO);
                self.beam(q + x * 0.92 + Y * 0.17, q + x * 1.07 + Y * 0.53, 0.017, PALE);
                if id == Id::Exchange {
                    self.drum(q + x * 1.55, 0.176, 0.068, 12, TRIM);
                    self.cone(q + x * 1.55 + Y * 0.067, 0.15, 0.078, 0.143, 12, TRIM);
                    self.drum(q + x * 1.55 + Y * 0.21, 0.049, 0.061, 8, GLOW);
                }
            }
        }
    }
    pub fn notice(&mut self, p: Vec3, a: f32) {
        let f = rad(a);
        let x = Y.cross(f);
        self.wall(p, 2.76, 0.37, 2.31, a);
        self.bx(p + Y * 1.44, vec3(2.55, 1.42, 0.17), a, DARK);
        for k in [-1., 1.] {
            self.bx(p + Y * 1.17 + x * 1.27 * k, vec3(0.16, 2.34, 0.3), a, WOOD);
            self.drum(p + x * 1.27 * k, 0.24, 0.4, 8, SLATE);
            self.crystal(p + x * 1.27 * k + Y * 2.29, 0.13, 0.41, TRIM);
        }
        self.bx(p + Y * 2.23, vec3(2.95, 0.18, 0.47), a, SLATE);
        self.bx(p + Y * 2.31, vec3(2.99, 0.039, 0.53), a, TRIM);
        for i in 0..6 {
            let v = p + Y * (1.11 + (i / 3) as f32 * 0.64) + f * 0.11 + x * ((i % 3) as f32 - 1.) * 0.69;
            self.bx(v, vec3(0.56, 0.54, 0.028), a, tint(PARCHMENT, 1. - i as f32 * 0.047));
            self.bx(v + Y * 0.2 + f * 0.025, vec3(0.046, 0.046, 0.037), a, RED);
            for j in 0..4 {
                self.bx(
                    v + f * 0.017 + Y * (0.09 - j as f32 * 0.05),
                    vec3(0.37 - j as f32 * 0.039, 0.012, 0.019),
                    a,
                    WOOD,
                );
            }
        }
    }
}
pub fn build(b: &mut Builder, rng: &mut Rng) {
    for pt in town::points() {
        let Some((a, _, _, _)) = pt.person else { continue };
        let color = match pt.id {
            Id::Exchange => INDIGO,
            Id::Goods => OCHRE,
            Id::Tools => TEAL,
            Id::Mender => RED,
            Id::Mog => INDIGO,
            _ => continue,
        };
        b.stall(pt.p, a, color, pt.id, rng);
    }
    let stand = GREEN + vec3(9.18, 0., -3.69);
    let f = rad(-1.25);
    let x = Y.cross(f);
    b.canopy(stand, -1.25, 0x14b3a27c, 3.34);
    b.desk(stand + f * 0.83, -1.25, 2.46, false);
    for i in 0..9 {
        let p = stand + f * 0.87 + x * (i as f32 - 4.) * 0.224 + Y * 1.075;
        let f = rad(-0.72 + 0.06 * i as f32);
        let side = Y.cross(f);
        let fish = |j: usize, a: f32| {
            p + f * (j as f32 * 0.068 - 0.244)
                + (Y * a.cos() * 0.059 + side * a.sin() * 0.086) * [0.17, 0.57, 0.81, 0.94, 1., 0.94, 0.71, 0.22][j]
        };
        for j in 0..7 {
            for k in 0..8 {
                let (a, h) = (circle(k, 8), circle(k + 1, 8));
                b.poly(
                    &[fish(j, a), fish(j, h), fish(j + 1, h), fish(j + 1, a)],
                    Y * a.cos() + side * a.sin(),
                    if k == 0 || k == 7 {
                        0x0237474e
                    } else if k == 1 || k == 6 {
                        0x02718a83
                    } else {
                        0x02c1c5bf
                    },
                );
            }
        }
        b.poly(&[p - f * 0.21 + Y * 0.011, p - f * 0.36 + side * 0.087, p - f * 0.33 - side * 0.074], Y, 0x02566864);
        b.drum(p + f * 0.15 + Y * 0.044 + side * 0.025, 0.018, 0.009, 6, DARK);
    }
    b.cask(stand - x * 2.04, 0.35);
    b.crate_box(stand - x * 1.97 + f * 0.99, -1.04, 0.78);
    b.band(MARKET + Y * 0.018, 3.23, 0.23, 40, SLATE);
    b.band(MARKET + Y * 0.019, 3.39, 0.04, 40, TRIM);
    for k in [-1., 1.] {
        b.cask(MARKET + vec3(-10.16, 0., k * 3.2), 0.53);
        b.planter(MARKET + vec3(7.66, 0., k * 5.1), 1.76, true, k < 0., rng);
        b.pennant(GREEN + vec3(-16.581, 4.44, k * 3.26), PI * 0.5, TEAL, 1.13);
        b.pennant(GREEN + vec3(16.581, 4.44, k * 3.26), -PI * 0.5, OCHRE, 1.13);
        b.pennant(QUAY + vec3(k * 4.01, 5., 7.321), PI, INDIGO, 1.16);
        b.pennant(GREEN + vec3(k * 4.36, 4.56, 8.54), PI, INDIGO, 0.89);
    }
    for i in 0..3 {
        let p = MARKET + vec3(6.1 + i as f32 * 0.78, 0., -7.97);
        b.crate_box(p, i as f32 * 0.24, 0.71);
        if i == 0 {
            b.crate_box(p + Y * 0.73, 0.44, 0.54)
        }
        b.cask(MARKET + vec3(7.4 + i as f32 * 0.68, 0., 7.94), 0.32);
    }
    b.notice(GREEN + vec3(-7.7, 0., -6.8), 2.49);
    let ob = GREEN + vec3(7.7, 0., 6.8);
    b.block(ob, 1., 2.65);
    b.drum(ob, 1., 0.16, 10, SLATE);
    b.drum(ob + Y * 0.16, 0.84, 0.15, 10, TRIM);
    b.bx(ob + Y * 1.26, vec3(1.26, 1.93, 0.48), -2.36, STONE);
    b.bx(ob + Y * 1.45 + rad(-2.36) * 0.25, vec3(0.88, 1.12, 0.08), -2.36, SLATE);
    for i in 0..7 {
        b.bx(
            ob + Y * (1.8 - i as f32 * 0.11) + rad(-2.36) * 0.31,
            vec3(0.61 - 0.021 * i as f32, 0.024, 0.023),
            -2.36,
            TRIM,
        );
    }
    b.wheel(ob + Y * 2.81, 0.747, 0.77, 0.);
    b.crystal(ob + Y * 2.28, 0.18, 0.99, GLASS);
    for i in 0..3 {
        let p = RISE + vec3((i as f32 - 1.) * 3.8, 0., -6.25);
        b.lamp(p, 1.14, i != 2);
    }
}
