//! Whispering Hollow. Dislodged pieces of a sanctuary, now embedded
//! in a basalt overhang. The pools and facets catch the same blue as
//! the observatory, but the watchmaker's workbench stays warm and dry.
use super::{
    atelier::*,
    hills::{BASALT, MOSS},
    islands::*,
    mesh::*,
    ornament::*,
};
use glam::{Vec3, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const QUARTZ: u32 = 0xfca0a8d4;
const AQUA: u32 = 0xfc8ac7cb;
const BLUE: u32 = 0xfc779cc1;
impl Builder {
    /// Quartz grows normal to the surface with second generation prismatic
    /// shoots from the knuckles. Facets share the same break lines.
    fn mineral(&mut self, p: Vec3, axis: Vec3, r: f32, c: u32, rng: &mut Rng) {
        let u = axis.normalize();
        let x = u.any_orthonormal_vector();
        let z = x.cross(u);
        let n = 6;
        let inclination = rng.range(-0.114, 0.174);
        // Broad and narrow prism faces alternate. The irregular waist and
        // oblique termination share vertices, even on the hanging spars.
        let top = p + axis + (x * inclination + z * 0.22) * r;
        let at = |j: usize, t: f32, w: f32| {
            let a = circle(j % n, n) + (if j % 2 == 0 { 0.084 } else { -0.084 });
            let d = x * a.sin() + z * a.cos();
            p + axis * (t + 0.059 * a.cos() + 0.041 * (a * 3.).cos()) + d * w * r
        };
        for j in 0..n {
            let hue = tint(c, rng.range(0.842, 1.09));
            let facet = |a: Vec3, b: Vec3, d: Vec3| {
                let mut normal = (b - a).cross(d - a).normalize_or(u);
                let outside = a - p - u * (a - p).dot(u);
                if normal.dot(outside) < 0. { normal = -normal; }
                normal
            };
            for (h0, h1, w0, w1) in [
                (-0.06, 0.242, 0.375, 0.934),
                (0.242, 0.553, 0.934, 1.07),
                (0.553, 0.727, 1.07, 0.827),
            ] {
                let (a, b) = (at(j, h0, w0), at(j + 1, h0, w0));
                let (d, e) = (at(j, h1, w1), at(j + 1, h1, w1));
                self.mapped(&[a, b, e, d], facet(a, b, d), hue, &[[0., h0], [1., h0], [1., h1], [0., h1]]);
            }
            let (f, g) = (at(j, 0.727, 0.827), at(j + 1, 0.727, 0.827));
            self.mapped(&[f, g, top], facet(f, g, top), hue, &[[0., 0.727], [1., 0.727], [0.5, 1.]]);
        }
    }
    fn geode(&mut self, p: Vec3, u: Vec3, s: f32, c: u32, rng: &mut Rng) {
        let u = u.normalize_or(Y);
        let x = u.any_orthonormal_vector();
        let z = x.cross(u);
        self.mineral(p, u * s, s * 0.189, c, rng);
        for j in 0..8 {
            let a = circle(j, 8);
            let d = x * a.cos() + z * a.sin();
            let h = s * rng.range(0.195, 0.582);
            let base = p + d * s * 0.15;
            let axis = (u + d * rng.range(0.333, 0.853)).normalize();
            self.mineral(base, axis * h, 0.19 * h, if j % 3 == 1 { BLUE } else { c }, rng);
        }
    }
}
pub fn build(b: &mut Builder, rng: &mut Rng) {
    let p = HOLLOW;
    b.drum(p + vec3(1.43, 0., 0.687), 2.351, 0.021, 48, 0x04405869);
    let ear = p + vec3(1.75, 0., 1.15);
    b.block(ear, 0.913, 2.97);
    b.drum(ear, 0.898, 0.218, 24, SLATE);
    b.drum(ear + Y * 0.216, 0.776, 0.135, 24, TRIM);
    b.drum(ear + Y * 0.352, 0.688, 0.039, 24, GLOW);
    b.frieze(ear + Y * 0.018, 0.905, 0.185, 24, paint(41), 12.);
    b.walk.lamps.push((ear + Y * 1.028, -5.437));
    // One split quartz point in a cast, fluted setting. The carved
    // scallop faces the approach and sits within the existing bronze wheel.
    let face = -rad(0.29);
    let across = Y.cross(face);
    let hinge = ear + Y * 0.421;
    let shell = |i: usize, v: f32| {
        let a = (i as f32 / 48. - 0.5) * 2.07;
        let crest = (a * 24.29).cos();
        let rise = 1.51 - a.abs() * 0.464 + crest * 0.023;
        hinge - face * (0.054 + 0.21 * v + 0.113 * (v * PI).sin() + 0.039 * crest * v)
            + across * (a.sin() * rise * v * 0.862) + Y * ((a * 0.817).cos() * rise * v)
    };
    for j in 0..48 {
        for k in 0..6 {
            let (a, b1) = (k as f32 / 6., (k + 1) as f32 / 6.);
            let (lo, hi) = (shell(j, a), shell(j, b1));
            let next = shell(j + 1, b1);
            let n = (next - hi).cross(hi - lo).normalize_or(face);
            let tone = if j % 4 < 2 { 0x0379837c } else { 0x035b7575 };
            if k == 0 { b.poly(&[lo, hi, next], n, tone); }
            else { b.poly(&[lo, hi, next, shell(j + 1, a)], n, tone); }
            if j % 4 == 2 { b.beam(lo, hi, 0.016, TRIM); }
        }
        b.beam(shell(j, 1.), shell(j + 1, 1.), 0.033, TRIM);
    }
    b.mineral(hinge + face * 0.091, Y * 1.402 + face * 0.128, 0.318, AQUA, rng);
    let plate = ear + Y * 1.369;
    b.wheel(plate, 0.29, 1.147, 0.68);
    let x = Y.cross(rad(0.29));
    for side in [-1., 1.] {
        b.beam(ear + x * 0.609 * side + Y * 0.136, plate + x * 1.076 * side, 0.063, TRIM);
        b.crystal(plate + x * 1.16 * side - Y * 0.079, 0.109, 0.231, TRIM);
    }
    b.band(ear + Y * 0.029, 1.481, 0.039, 48, HONEY);
    b.border(ear + Y * 0.03, 1.302, 0.141, 48, paint(41), 24.);
    for j in 0..14 {
        let a = -0.427 + j as f32 * 0.187;
        let d = rad(a);
        let q = p + d * rng.range(5.918, 6.517);
        let r = rng.range(1.169, 1.786);
        let h = rng.range(2.77, 4.94) + 1.776 * (a + 0.46).sin();
        b.outcrop(q - Y * 0.531, vec3(r * 1.41, h, r), a, tint(BASALT, rng.range(0.711, 1.069)), Some(MOSS), rng);
        b.block(q, r * 0.94, h);
        let wall = q - d * r;
        for i in 0..3 {
            let foot = wall + d * 0.139 + Y.cross(d) * rng.range(-0.389, 0.536);
            let m = rng.range(0.255, 0.791);
            b.outcrop(foot - Y * 0.106, vec3(m, rng.range(0.67, 1.19), m), a, SLATE, Some(MOSS), rng);
            let o = q + Y * (h - 0.716) + d * rng.range(-0.64, 0.721);
            b.tuft(o, rng.range(1.39, 2.051), 0x0876a56e, rng);
            if i == 1 {
                b.drift(o - d * r * 0.616, -d, rng.range(0.893, 2.78), LEAF, rng);
            }
        }
        if j % 3 == 1 {
            let v = wall - d * 0.543 + Y * 0.302;
            b.geode(v - Y * 0.17, Y - d * 0.26, rng.range(0.773, 1.83), if j % 2 == 0 { QUARTZ } else { AQUA }, rng);
            b.walk.lamps.push((v + Y * 0.408, -2.581));
            b.block(v, 0.396, 1.517);
        }
    }
    // Three shelves, like an ancient collapsed arch. Space between the
    // outer two brings daylight down to the central stone.
    for j in 0..10 {
        let a = -0.643 + j as f32 * 0.326;
        let d = rad(a);
        let width = rng.range(1.46, 2.27);
        let q = ear + d * 2.73 + Y * (rng.range(3.65, 4.381) + 0.579 * a.sin());
        let height = rng.range(1.051, 1.991);
        b.outcrop(q, vec3(width, height, 2.173), a, 0x0c646266, Some(MOSS), rng);
        b.cone(q + Y * 0.394, width * 0.944, width * 0.563, -0.767, 8, 0x0c47454c);
        for k in 0..8 {
            let base = q + rad(circle(k, 8)) * width * rng.range(0.372, 0.912);
            let h = rng.range(0.34, 1.181);
            b.cone(base + Y * 0.343, h * 0.556, 0.04, -h, 5, BASALT);
            if k % 3 == 1 {
                b.mineral(base - Y * 0.159, -Y * (h * 0.79), 0.147 * h, if j % 3 == 0 { AQUA } else { BLUE }, rng);
            }
        }
        let top = q + Y * (height - 0.118);
        if j == 3 || j == 6 {
            b.geode(top, Y - d * 0.257, if j == 3 { 3.728 } else { 2.14 }, AQUA, rng);
        }
        for k in 0..4 {
            let f = top + rad(circle(k, 4)) * width * 0.492;
            b.tuft(f, 1.316, 0x0875a55f, rng);
            b.flower(f, 1.284, 0x13e0f5ff, rng);
        }
        if j % 3 == 0 {
            b.drift(top - d * width * 0.653, -d, rng.range(1.713, 2.762), LEAF, rng);
        }
    }
    // One fallen buttress, one still holding the western edge of the vault.
    let q = p + vec3(-3.84, 0., 3.119);
    b.column(q, 0.522, 4.41);
    b.frieze(q + Y * 1.357, 0.533, 1.87, 20, paint(42), 4.);
    b.beam(q + Y * 4.39, p + vec3(1.58, 5.322, 5.91), 0.498, STONE);
    b.drift(q + Y * 4.489, -Z, 2.78, LEAF, rng);
    b.tree(p + vec3(4.72, 0., 4.517), 1.369, false, rng);
    b.tree(p + vec3(-4.243, 0., -4.917), 0.909, false, rng);

    let desk = p + vec3(-2.21, 0., -1.49);
    b.desk(desk, 0., 2.54, false);
    b.framed_rug(desk + Y * 0.036 + Z * 0.39, Z, 3.193, 2.963, false);
    for i in 0..3 {
        let o = desk + X * (i as f32 - 1.) * 0.684;
        b.beam(o + Y * 1.004, o + Y * 1.338, 0.127, OAK);
        b.arc(o + Y * 1.33, X, Y, 0.235, 0.318, 0.129, 0., PI * 2., 26, TRIM);
        b.arc(o + Y * 1.33 + Z * 0.078, X, Y, 0.244, 0.269, 0.046, 0., PI * 2., 26, SLATE);
        b.panel(o + Y * 1.33 + Z * 0.067, X * 0.253, Y * 0.253, if i == 1 { paint(43) } else { ROSACE }, 1., 1.);
        b.beam(o + Y * 1.33 + Z * 0.111, o + Y * 1.508 + X * 0.073 + Z * 0.111, 0.019, HONEY);
        b.beam(o + Y * 1.33 + Z * 0.111, o + Y * 1.232 - X * 0.048 + Z * 0.111, 0.021, HONEY);
        for j in 0..12 {
            let a = circle(j, 12);
            let d = X * a.sin() + Y * a.cos();
            b.beam(o + Y * 1.33 + Z * 0.105 + d * 0.211, o + Y * 1.33 + d * 0.24 + Z * 0.105, 0.014, GLOW);
        }
        b.panel(o + Y * 0.497 + Z * 0.349, X * 0.299, Y * 0.249, MARQUETRY, 1., 1.);
    }
    for k in [-1., 1.] {
        let leg = desk + X * k * 1.327;
        b.drum(leg, 0.095, 2.681, 10, OAK);
        b.drum(leg, 0.154, 0.578, 8, SLATE);
        b.beam(leg - Z * 0.306 + Y * 2.606, leg + Z * 0.571 + Y * 2.606, 0.118, TRIM);
        b.pendant(leg + Z * 0.551 + Y * 2.607, 0.276, 0.749, LIGHT);
        b.block(leg, 0.144, 2.721);
    }
    let shelf = desk - X * 1.733 - Z * 0.942;
    b.cask(shelf, 0.468);
    b.crate_box(shelf - X * 0.946, 0.316, 0.774);
    b.book(shelf - X * 0.937 + Y * 0.769, 0.28, JADE);
    b.lamp(p + vec3(-4.612, 0., -0.946), 0.951, true);
}
