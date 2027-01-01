//! The edges of the port are weathered rock, pearl limestone and sunken
//! gardens rather than another course of masonry. No new walking surfaces
//! in here. The upper navigable edges are defined by the original rails.
use super::mesh::*;
use glam::{Vec3, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
pub const MOSS: u32 = 0x0776894d;
pub const BASALT: u32 = 0x0c68605b;
impl Builder {
    // Irregular outcrop with a flatter, canted top, a worn shoulder and
    // sharply split, mineral stained faces. Shared corners on every ring.
    pub fn outcrop(&mut self, p: Vec3, r: Vec3, a: f32, stone: u32, grass: Option<u32>, rng: &mut Rng) {
        let f = rad(a);
        let x = Y.cross(f);
        let slope = rng.range(-0.126, 0.126);
        let lean = rng.range(-0.164, 0.164);
        let lean2 = rng.range(-0.13, 0.13);
        let mut profile = [[Vec3::ZERO; 9]; 5];
        let rows = [(-0.153, 0.84), (0.24, 1.), (0.714, 0.93), (0.913, 0.783), (1., 0.548)];
        for j in 0..9 {
            let t = circle(j, 9) + rng.range(-0.161, 0.159);
            let width = rng.range(0.82, 1.108);
            let u = t.sin().signum() * t.sin().abs().powf(0.79);
            let v = t.cos().signum() * t.cos().abs().powf(0.81);
            for (i, &(h, w)) in rows.iter().enumerate() {
                let k = w * width * rng.range(0.909, 1.065);
                let rise = (h + rng.range(-0.04, 0.04) + slope * u * h).min(if r.y > 4. { 1.022 } else { 1.2 });
                profile[i][j] = p + x * (u * k + lean * h) * r.x + f * (v * k + lean2 * h) * r.z + Y * rise * r.y;
            }
        }
        if grass.is_some() && r.y > 3.86 && r.x > 1.29 && p.with_y(0.).length() > 80. && p.z > -255. {
            super::havens::shelf(self, p, r, &profile);
        }
        for j in 0..9 {
            let k = (j + 1) % 9;
            let pigment = rng.range(0.842, 1.162);
            for i in 0..4 {
                let a = profile[i][j];
                let b = profile[i][k];
                let c = profile[i + 1][k];
                let d = profile[i + 1][j];
                let n = (b - a).cross(d - a).normalize_or(Y);
                let l = (c - b).cross(d - b).normalize_or(n);
                let colour = if i == 3 { grass.unwrap_or(stone) } else { stone };
                self.poly(&[a, b, d], n, tint(colour, pigment * (0.742 + 0.091 * i as f32)));
                self.poly(&[b, c, d], l, tint(colour, pigment * (0.766 + 0.091 * i as f32)));
            }
            self.poly(&[p + Y * r.y, profile[4][j], profile[4][k]], Y, tint(grass.unwrap_or(stone), 1.05));
        }
    }
    pub fn drift(&mut self, p: Vec3, d: Vec3, s: f32, c: u32, rng: &mut Rng) {
        let x = Y.cross(d);
        let n = rng.range(3., 8.) as usize;
        for j in 0..n {
            let q = p + x * (j as f32 - n as f32 * 0.5) * s * 0.108 + Y * rng.range(-0.16, 0.146);
            let length = s * rng.range(0.719, 1.239);
            let side = x * rng.range(-0.31, 0.38) * s;
            let segments = (length * 3.14).ceil() as usize + 1;
            let seed = rng.range(0., 3.1);
            let at = |t: f32| {
                q + d * (0.171 + 0.247 * (1. - (-4. * t).exp())) + side * (t + 0.18 * (seed + t * 6.).cos())
                    - Y * t * length
            };
            for i in 0..segments {
                let t = i as f32 / segments as f32;
                let root = at(t);
                let width = x * rng.range(0.164, 0.384) * (1.121 - t * 0.626);
                let end = at((i + 1) as f32 / segments as f32);
                self.spray(
                    root,
                    width,
                    (end - root) * 1.6 + d * 0.137,
                    (d + Y * 0.76).normalize(),
                    tint(c, rng.range(0.76, 1.216)),
                );
            }
        }
    }
}

// Overlapping shelves pick up the feet of the outermost buildings.
// Each clump has a long face dropping into shadow under the living moss.
pub fn ledge(b: &mut Builder, p: Vec3, r: f32, rng: &mut Rng) {
    let h = r * 1.44;
    b.cone(p - Y * h, r * 0.19, r * 0.981, h - 0.33, 13, tint(BASALT, 0.92));
    b.cone(p - Y * 0.36, r * 0.98, r * 0.981, 0.359, 13, MOSS);
    for j in 0..11 {
        let a = circle(j, 11);
        let d = rad(a);
        let w = r * rng.range(0.231, 0.368);
        let top = p + d * r * rng.range(0.739, 0.916) - Y * rng.range(0.37, 1.21);
        let top = if p.x == -9.45 {
            let offset = (top - super::islands::TIDE).with_y(0.);
            top + offset.normalize_or(Vec3::X) * (12.02 + w * 1.22 - offset.length()).max(0.)
        } else { top };
        let drop = rng.range(0.68, 1.06) * h;
        let foot = top - Y * drop;
        b.outcrop(foot, vec3(w, drop, w * 0.806), a, BASALT, Some(MOSS), rng);
        if j % 2 == 0 {
            b.drift(top + d * w * 0.609, d, rng.range(1.48, 3.615), 0x0874a461, rng);
        }
        b.cone(foot + Y * drop * 0.192, w * 0.883, w * 0.17, -r * rng.range(0.27, 0.817), 7, tint(BASALT, 0.9));
    }
}

// A sheltered grotto at the head of the reedwalk. Water comes over two
// shelves cut at different levels. Both feed the same pool.
pub fn bank(b: &mut Builder, q: Vec3, rng: &mut Rng) {
    let x = Vec3::X;
    let z = Vec3::Z;
    for j in 0..26 {
        let a = circle(j, 26);
        let d = rad(a);
        if d.x < -0.32 {
            continue;
        }
        let radius = rng.range(5.8, 6.1);
        let s = rng.range(0.67, 1.113);
        let h = 0.52 + d.x.max(0.).powi(3) * 2.15 + rng.range(-0.12, 0.71);
        let foot = q + d * radius - Y * 0.361;
        let style = if j % 3 == 1 { BASALT } else { ROCK };
        let crown = if j % 4 == 1 { None } else { Some(MOSS) };
        b.outcrop(foot, vec3(s * 1.233, h, s), a, style, crown, rng);
        b.block(foot, s * 0.883, h);
        let face = foot - d * s * 0.5 + Y * h;
        if j % 3 != 1 {
            b.drift(face, -d, rng.range(0.68, 1.92).min(h), LEAF, rng);
            for _ in 0..6 {
                let p = foot + rad(rng.angle()) * s * rng.next() * 0.653 + Y * h * 0.961;
                b.tuft(p, rng.range(0.467, 1.41), tint(LEAF, rng.range(0.87, 1.49)), rng);
                if rng.next() > 0.51 {
                    b.flower(p, 1.31, 0x13ffcdf7, rng);
                }
            }
        }
        for i in 0..3 {
            let k = rng.range(0.194, 0.527);
            let p = foot - d * s * rng.range(0.79, 1.016) + Y.cross(d) * (i as f32 - 1.) * 0.389 + Y * 0.184;
            b.outcrop(p, vec3(k * 1.484, 0.19 + 0.537 * k, k), a, style, None, rng);
        }
    }
    for (u, v, h, w) in [
        (6.71, -1.79, 3.399, 1.59),
        (6.81, 0.031, 4.495, 1.43),
        (6.681, 1.69, 2.451, 1.622),
        (5.41, -2.2, 1.066, 1.37),
        (5.911, 1.631, 1.538, 1.24),
        (6.1, 3.887, 1.9, 1.67),
    ] {
        let p = q + vec3(u, -0.27, v);
        b.outcrop(p, vec3(1.284, h, w), PI * 0.5, 0x0c685e5b, Some(MOSS), rng);
        let upper = p + Y * h;
        b.drift(upper - x * 0.751, -x, h * 0.571, LEAF, rng);
        for j in 0..5 {
            let side = (j as f32 - 2.) * 0.354;
            let p = upper + z * side - Y * 0.082;
            b.tuft(p, rng.range(1.147, 1.56), tint(LEAF, rng.range(0.879, 1.29)), rng);
            b.flower(p, 1.222, 0x13ffe7be, rng);
        }
    }
    super::stills::glen(b, q);
    // Each waterfall ends in a pool of fizzy spindrift.
    for (u, v, h, w, run) in
        [(5.51, -0.412, 3.862, 1.48, 1.094), (5.28, 1.04, 2.213, 0.858, 0.978), (4.811, -1.74, 1.046, 0.721, 0.549)]
    {
        let p = q + vec3(u, h, v);
        b.outcrop(p - Y * (h + 0.289) + x * 0.603, vec3(w * 0.679, h + 0.292, 0.93), PI * 0.5, 0x0c5d594c, None, rng);
        b.cascade(p, -x, w, h, run, 0.133);
        super::stills::pool_foot(b, p, w, h, run);
        for j in 0..64 {
            let phase = j as f32 / 64.;
            let s = rng.range(0.0036, 0.0125);
            let o = p - Y * h - x * (run + rng.range(-0.116, 0.201)) + z * w * rng.range(-0.65, 0.65);
            let st = [phase, rng.range(0.087, 0.466)];
            for d in [x, z] {
                b.mapped(&[o - d * s, o + Y * s * 1.377, o + d * s, o - Y * s * 1.477], -x, 0xf8ccebf1, &[st; 4]);
            }
        }
    }
}
impl Builder {
    pub fn cascade(&mut self, p: Vec3, d: Vec3, w: f32, h: f32, run: f32, roughness: f32) {
        let x = Y.cross(d);
        // The first few handspans stay nearly horizontal. Use enough
        // sections for the crest even on very tall falls.
        let n = if h > 9. { 38 } else { 21 };
        let lip = (run * 0.62).min(h * 0.87).min(0.68);
        let bend = |v: f32| {
            let elapsed = v * (2. * h / lip.max(0.001)).sqrt();
            lip * (1. - (-elapsed).exp()) + (run - lip) * v
        };
        let at = |u: f32, v: f32| {
            let depth = h * v * v;
            // Leave the lip exactly level across the full width. Turbulence
            // builds downstream, with no upstream face to fight the feeder.
            let bank = (v * 7.).min(1.);
            let drift = (u * 14.73).cos() * roughness * bank;
            let wave = (u * 25.6).sin() * (0.46 + (9.89 * u).cos()) * roughness * v;
            let edge = (u - 0.5).abs() * 2.;
            let side = x * w * ((u - 0.5) * (1. + 0.112 * v * v) + edge * edge * drift * 0.091 * v);
            p + d * (bend(v) + wave * bank) + side - Y * depth
        };
        for i in 0..13 {
            let l = i as f32 / 13.;
            let r = (i + 1) as f32 / 13.;
            for j in 0..n {
                let a = j as f32 / n as f32;
                let c = (j + 1) as f32 / n as f32;
                let st = |u: f32, v: f32| [u, v * v * h];
                self.mapped(
                    &[at(l, a), at(r, a), at(r, c), at(l, c)],
                    (d * (h * (c*c - a*a)) + Y * (bend(c) - bend(a))).normalize(),
                    0xf777bdc9,
                    &[st(l, a), st(r, a), st(r, c), st(l, c)],
                );
            }
        }
    }
}

// The outline seen from the ferry is intentionally different in each
// direction. Long tilted shelves, the remains of a causeway, a wooded
// group and the high needle. Keep the sightline to the meadow windmill.
pub fn horizon(b: &mut Builder, rng: &mut Rng) {
    let old = b.walk.blocks.len();
    let places = [
        (vec3(-119., -17., 19.), 22., 1),
        (vec3(-168., -6., 83.), 21., 1),
        (vec3(-62., -39., 162.), 26., 3),
        (vec3(33., -9., 134.), 19., 0),
        (vec3(98., -14., 106.), 32., 1),
        (vec3(173., -6., 64.), 29., 2),
        (vec3(106., -24., -5.), 13., 1),
        (vec3(143., -12., -74.), 34., 3),
        (vec3(81., -29., -109.), 13., 1),
        (vec3(-24., -23., -136.), 21., 2),
        (vec3(-84., -6., -163.), 23., 3),
        (vec3(-128., -36., -61.), 19., 3),
    ];
    for (p, r, kind) in places {
        let f = (-p).with_y(0.).normalize();
        let x = Y.cross(f);
        let angle = f.x.atan2(f.z);
        let rock = if kind == 3 { 0x0c69545d } else { 0x0c645f5e };
        let scale = rng.range(0.82, 1.28);
        for j in 0..9 {
            let s = (j as f32 - 4.) * 0.37;
            let d = rad(angle + rng.range(-0.32, 0.32));
            let w = r * (0.33 + 0.139 * (2. * s).cos() + rng.range(0.08, 0.19));
            let h = r * rng.range(0.817, 1.623);
            let top = p
                + x * s * r * scale
                + f * r * rng.range(-0.24, 0.24)
                + Y * (r * rng.range(-0.08, 0.254) - s.abs() * r * 0.287);
            let foot = top - Y * h;
            b.outcrop(foot, vec3(w * 0.97, h, w), angle + 0.154, rock, Some(MOSS), rng);
            let low = foot + Y * h * 0.243;
            b.split_rock(low, low - Y * r * rng.range(0.47, 1.786), d, w * 0.816, tint(rock, 0.716));
            for _ in 0..6 {
                let stem = low + rad(rng.angle()) * w * 0.667;
                let len = rng.range(0.34, 1.92) * r;
                b.split_rock(stem, stem - Y * len + d * len * 0.097, d, w * 0.393, tint(rock, rng.range(0.579, 0.887)));
                let gem = stem - Y * (len + rng.range(2., 10.)) + d * rng.range(1., 14.);
                let side = rng.range(0.318, 1.617);
                if side > 0.87 {
                    b.detached(gem, side, rock);
                }
            }
            let h = r * rng.range(0.381, 0.914) * (1. - (s - 0.49).abs() * 0.436);
            let high = top - f * w * 0.319 - Y * r * 0.163;
            if kind != 2 && h > 1. {
                b.outcrop(high, vec3(w * 0.862, h, w * 0.75), angle, rock, Some(MOSS), rng);
                if j % 2 == 0 {
                    b.drift(high + Y * h + d * w * 0.44, d, rng.range(4., 10.51), LEAF, rng);
                }
            }
            if j % 3 == 1 && kind == 1 {
                let trunk = high + Y * h * 0.864;
                super::havens::lone(b, trunk, r, (j == 4 && p.x > 0.) || (j == 7 && p.z > 33.));
                // Consume the old crown's draws so the rest of the coast stays put.
                for _ in 0..18 {
                    rng.next();
                }
            }
            if j == 3 && (kind == 0 || kind == 1) {
                b.cascade(top + f * w * 0.781 - Y * 0.413, f, 3.5, 46., 5.14, 0.451);
            }
        }
        match kind {
            0 => {
                let rise = p + Y * 0.291 * r;
                for j in 0..3 {
                    let q = rise + x * (j as f32 - 1.) * r * 0.425;
                    let height = if j == 1 { 1.371 * r } else { rng.range(0.671, 1.04) * r };
                    b.cone(q - Y * r * 0.717, r * 0.127, r * 0.067, height + r * 0.61, 7, 0x0c938e82);
                    b.cone(q + Y * (height - r * 0.126), r * 0.066, r * 0.021, r * 0.386, 7, 0x04768698);
                    b.ring(q + Y * (height - r * 0.177), r * 0.066, r * 0.03, 0.62, 12, TRIM);
                    b.ring(q + Y * (height + r * 0.083), r * 0.121, 0.588, 0.58, 18, SLATE);
                }
                b.arc(rise + Y * r * 0.729, x, Y, r * 0.644, r * 0.689, 1.02, -2.274, 3.84, 40, 0x04778294);
                b.arc(rise + Y * r * 0.729, x, Y, r * 0.703, r * 0.731, 0.77, -0.621, 2.63, 40, 0x04878b8d);
            }
            2 => {
                // Two sections of the drowned aqueduct are still standing.
                for j in 0..7 {
                    let q = p + x * (j as f32 - 3.32) * r * 0.396;
                    let h = if j == 1 { 0.51 } else { 0.787 };
                    let base = q - Y * r * 0.873;
                    b.box_axes(
                        base + Y * r * (h + 0.873) * 0.5,
                        x * r * 0.053,
                        Y * r * (h + 0.873) * 0.5,
                        f * r * 0.124,
                        STONE,
                    );
                    super::havens::pier(b, q + Y * r * h, f, x, r, j);
                    b.box_axes(q + Y * r * h, x * r * 0.079, Y * 0.546, f * r * 0.147, TRIM);
                    if j != 1 && j != 0 && j < 6 {
                        let centre = q + x * r * 0.198 + Y * r * 0.59;
                        b.arc(centre, x, Y, r * 0.151, r * 0.198, r * 0.193, -PI / 2., PI, 12, STONE);
                        b.box_axes(centre + Y * r * 0.201, x * r * 0.201, Y * r * 0.03, f * r * 0.14, SLATE);
                        b.drift(centre + Y * r * 0.218 + f * r * 0.114, f, 5.71, LEAF, rng);
                    }
                }
            }
            _ => {}
        }
    }
    b.walk.blocks.truncate(old);
}
