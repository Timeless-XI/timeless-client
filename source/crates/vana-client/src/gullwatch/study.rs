//! The two ends of the meridian. A bronze transit telescope and an inclined
//! star desk take their bearings from the same twelve constellations as the floor.
use super::{asterism::CHART, atelier::*, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const BRASS: u32 = 0xf3ffbb56;
const GILT: u32 = 0xf3ffe3a6;
const SILVER: u32 = 0xf3bfd6f5;
const METAL: u32 = 0xf33b465d;
const BLUE: u32 = 0x04122b4b;
const WOOD: u32 = 0x0e956044;
const LENS: u32 = 0xffb8dafa;
const ILLUME: u32 = 0x15b8dfff;
const INK: u32 = 0x04323341;
const PAPER: u32 = 0x02ffdfaa;
pub const TRANSIT: Vec3 = vec3(-14.66, 0., -630.46);
pub const TABLE: Vec3 = vec3(14.66, 0., -630.39);
#[derive(Clone, Copy)]
struct Axis {
    p: Vec3,
    x: Vec3,
    y: Vec3,
    z: Vec3,
}
impl Axis {
    fn dial(self, a: f32) -> Vec3 {
        self.x * a.cos() + self.y * a.sin()
    }
    fn place(self, s: f32) -> Vec3 {
        self.p + self.z * s
    }
    fn collar(self, b: &mut Builder, z: f32, r: f32, w: f32, h: f32, c: u32) {
        b.arc(self.place(z), self.x, self.y, r - w * 0.5, r + w * 0.5, h, 0., TAU, 32, c);
    }
    fn bore(self, b: &mut Builder, a: f32, l: f32, r: f32, t: f32, c: u32) {
        for j in 0..32 {
            let u = self.dial(circle(j, 32));
            let v = self.dial(circle(j + 1, 32));
            let p = self.place(a);
            let q = self.place(a + l);
            let n = ((u + v).normalize() * l + self.z * (r - t)).normalize();
            let pts = [p + u * r, p + v * r, q + v * t, q + u * t];
            if c >> 24 >= 192 && c >> 24 < 240 {
                let steps = if c == paint(42) { 4. } else { 10. };
                let i = j as f32 * steps / 32.;
                let k = (j + 1) as f32 * steps / 32.;
                b.mapped(&pts, n, c, &[[i, 1.], [k, 1.], [k, 0.], [i, 0.]]);
            } else {
                b.poly(&pts, n, c);
            }
        }
    }
    fn close(self, b: &mut Builder, s: f32, r: f32, c: u32) {
        let p = self.place(s);
        for j in 0..32 {
            let u = circle(j, 32);
            let v = circle(j + 1, 32);
            b.mapped(
                &[p, p + self.dial(u) * r, p + self.dial(v) * r],
                self.z,
                c,
                &[[0., 0.], [u.cos(), u.sin()], [v.cos(), v.sin()]],
            );
        }
    }
}
// Sight along the barrel to the same celestial body as the unassisted
// eye. The long sight distance places the near focus past the ruins.
pub fn orbit() -> (Vec3, Vec3) {
    let dir = vec3(-0.86, 0.47, 0.59).normalize();
    let eye = TRANSIT + Y * 2.041 + dir * 162.;
    (eye, eye + dir * 24.)
}
fn instrument(b: &mut Builder) {
    let base = TRANSIT;
    let (eye, aim) = orbit();
    let sight = (aim - eye).normalize();
    let angle = sight.x.atan2(sight.z);
    let f = rad(angle);
    let x = Y.cross(f);
    let up = sight.cross(x);
    let axis = Axis { p: base + Y * 2.041, x, y: up, z: sight };
    b.block(base, 0.891, 2.39);
    b.wall(base + f * 0.34, 0.65, 3.741, 2.17, angle);
    b.drum(base, 1.332, 0.061, 60, BLUE);
    b.border(base + Y * 0.062, 1.146, 0.299, 60, paint(41), 24.);
    b.ring(base + Y * 0.065, 1.329, 0.047, 0.046, 60, SILVER);
    b.cone(base + Y * 0.06, 0.847, 0.68, 0.312, 24, METAL);
    b.cone(base + Y * 0.37, 0.604, 0.379, 0.708, 24, BLUE);
    for (h, r, c) in [
        (0.124, 0.821, BRASS),
        (0.345, 0.708, GILT),
        (0.429, 0.621, METAL),
        (0.854, 0.47, SILVER),
        (1.036, 0.426, GILT),
        (1.137, 0.682, BRASS),
        (1.24, 0.751, SILVER),
    ] {
        b.ring(base + Y * h, r, 0.085, 0.05, 32, c);
    }
    for j in 0..12 {
        let d = rad(circle(j, 12));
        b.beam(base + d * 0.618 + Y * 0.4, base + d * 0.403 + Y * 1.033, 0.071, SILVER);
        b.crystal(base + d * 0.582 + Y * 0.468, 0.053, 0.18, ILLUME);
    }
    b.cone(base + Y * 1.062, 0.413, 0.781, 0.241, 32, BLUE);
    b.drum(base + Y * 1.302, 0.742, 0.077, 32, METAL);
    b.border(base + Y * 1.384, 0.625, 0.153, 32, paint(40), 32.);
    for k in [-1., 1.] {
        let pivot = axis.p + x * 0.496 * k;
        let side = Axis { p: pivot, x: f, y: Y, z: x * k };
        b.box_axes(pivot - Y * 0.337, x * 0.077, Y * 0.362, f * 0.168, METAL);
        b.beam(pivot - Y * 0.662 - f * 0.436, pivot + f * 0.108, 0.077, BRASS);
        b.beam(pivot - Y * 0.662 + f * 0.436, pivot - f * 0.108, 0.077, BRASS);
        side.bore(b, -0.293, 0.417, 0.113, 0.141, BRASS);
        side.collar(b, 0.048, 0.456, 0.059, 0.076, BRASS);
        side.collar(b, 0.019, 0.373, 0.033, 0.081, GILT);
        side.collar(b, 0.11, 0.189, 0.119, 0.097, METAL);
        side.close(b, 0.165, 0.161, LENS);
        for j in 0..32 {
            let d = side.dial(circle(j, 32));
            let q = side.place(0.063);
            b.beam(
                q + d * (if j % 4 == 0 { 0.194 } else { 0.416 }),
                q + d * 0.497,
                if j % 4 == 0 { 0.037 } else { 0.019 },
                if j % 4 == 0 { SILVER } else { BRASS },
            );
        }
        let knob = side.place(0.231) + f * 0.283 - Y * 0.281;
        b.beam(knob, knob - x * k * 0.274, 0.046, GILT);
        b.crystal(knob - Y * 0.071, 0.057, 0.132, SILVER);
    }
    for &(a, l, r, t, c) in &[
        (-1.657, 0.191, 0.112, 0.091, METAL),
        (-1.466, 0.431, 0.074, 0.111, BRASS),
        (-1.035, 0.183, 0.109, 0.181, GILT),
        (-0.852, 0.412, 0.18, 0.227, BLUE),
        (-0.44, 0.86, 0.226, 0.283, METAL),
        (0.42, 0.353, 0.285, 0.352, BRASS),
        (0.772, 0.572, 0.349, 0.373, BLUE),
        (1.344, 0.28, 0.373, 0.401, METAL),
        (1.624, 0.537, 0.404, 0.511, BLUE),
        (2.158, 0.244, 0.511, 0.514, BRASS),
        (2.389, 0.193, 0.512, 0.576, METAL),
    ] {
        axis.bore(b, a, l, r, t, c);
    }
    axis.bore(b, 0.785, 0.55, 0.352, 0.381, paint(42));
    axis.bore(b, 2.177, 0.197, 0.521, 0.525, paint(41));
    for (s, r, w) in [
        (-1.661, 0.111, 0.047),
        (-1.421, 0.091, 0.058),
        (-1.231, 0.101, 0.052),
        (-1.051, 0.116, 0.069),
        (-0.823, 0.192, 0.046),
        (-0.461, 0.226, 0.041),
        (-0.369, 0.234, 0.066),
        (0.362, 0.285, 0.086),
        (0.771, 0.356, 0.05),
        (1.346, 0.384, 0.069),
        (1.536, 0.41, 0.108),
        (1.632, 0.418, 0.047),
        (2.167, 0.52, 0.063),
        (2.382, 0.517, 0.056),
        (2.571, 0.572, 0.037),
    ] {
        axis.collar(b, s, r, 0.038, w, GILT);
    }
    for j in 0..10 {
        let d = axis.dial(circle(j, 10));
        b.beam(axis.place(1.641) + d * 0.41, axis.place(2.16) + d * 0.52, 0.024, BRASS);
        b.beam(axis.place(-0.367) + d * 0.24, axis.place(0.373) + d * 0.282, 0.031, BRASS);
    }
    chased_barrel(b, axis);
    axis.close(b, 2.478, 0.556, LENS);
    axis.close(b, -1.657, 0.112, LENS);
    axis.collar(b, 2.523, 0.535, 0.047, 0.117, BLUE);
    let finder = Axis { p: axis.p + up * 0.502, ..axis };
    finder.bore(b, -0.627, 1.517, 0.042, 0.069, METAL);
    for (s, r) in [(-0.636, 0.048), (-0.41, 0.068), (0.421, 0.083), (0.919, 0.093)] {
        finder.collar(b, s, r, 0.032, 0.093, BRASS);
        if s.abs() < 0.5 {
            b.beam(finder.place(s), axis.place(s), 0.056, BRASS);
        }
    }
    finder.close(b, 0.923, 0.073, LENS);
}
// The later register is set crosswise to the archivist. The two margins
// carry a month's phases and an etched scale for the dividers.
fn ephemeris(b: &mut Builder, desk: Axis, k: f32) {
    let lift = desk.y;
    let n = desk.z;
    let pos = |u: f32, v: f32, h: f32| desk.place(h) + desk.x * (u * k) + lift * v;
    let line = |b: &mut Builder, u: f32, v: f32, w: f32, z: f32, paint: u32| {
        b.beam(pos(u, v, 0.027), pos(w, z, 0.027), 0.0036, paint);
    };
    for h in [0.6215, 0.649] {
        line(b, 0., h * k, 0.976, h * k, BRASS);
        line(b, 0., -h * k, 0.976, -h * k, BRASS);
        line(b, h + 0.326, -0.64, h + 0.326, 0.64, BRASS);
    }
    for j in 0..=20 {
        let v = (j as f32 - 10.) * 0.0566;
        let length = if j % 5 == 0 {
            0.084
        } else if j % 2 == 0 {
            0.046
        } else {
            0.024
        };
        line(b, 0.93, v, 0.93 - length, v, if j % 5 == 0 { GILT } else { BRASS });
    }
    line(b, 0.93, -0.57, 0.93, 0.57, BRASS);
    // A silver aperture in each margin reads the live 84-day calendar.
    // The smaller fixed engravings below still teach the sequence.
    let live = pos(0.746, 0.551, 0.032);
    let dx = desk.x * 0.052;
    let dy = lift * 0.052;
    // Follow the inner edge of the brass bezel. A square UV card would
    // leave four bright corners on the dark parchment at full moon.
    let rim: [(f32, f32); 28] =
        std::array::from_fn(|i| (TAU * i as f32 / 28.).sin_cos());
    b.mapped(
        &rim.map(|(s, c)| live + dx * c + dy * s),
        n,
        super::atelier::paint(38),
        &rim.map(|(s, c)| [212.5 + c * 0.5, 0.5 + s * 0.5]),
    );
    b.arc(live, desk.x, lift, 0.052, 0.058, 0.003, 0., TAU, 28, GILT);
    for j in 0..7 {
        let v = 0.434 - j as f32 * 0.1446;
        let center = pos(0.746, v, 0.03);
        let phase = (j as f32 + 1.) * PI / 8.;
        b.arc(center, desk.x, lift, 0.056, 0.060, 0.002, 0., TAU, 20, BRASS);
        let edge = |i: usize, fraction: f32| {
            let t = (i as f32 / 14. - 0.5) * PI;
            center + 0.046 * (lift * t.sin() + desk.x * k * (fraction * t.cos()))
        };
        for i in 0..14 {
            let q = [edge(i, 1.), edge(i + 1, 1.), edge(i + 1, phase.cos()), edge(i, phase.cos())];
            if i == 0 {
                b.poly(&q[..3], n, 0xf3ffe4b1);
            } else if i == 13 {
                b.poly(&[q[0], q[1], q[3]], n, 0xf3ffe4b1);
            } else {
                b.poly(&q, n, 0xf3ffe4b1);
            }
        }
        for s in [-1., 1.] {
            let mid = pos(0.746 + 0.083 * s, v, 0.031);
            b.poly(&[mid - desk.x * 0.013, mid + lift * 0.005, mid + desk.x * 0.013, mid - lift * 0.005], n, GILT);
        }
    }
    for s in [-1.] {
        let tip = pos(0.745, 0.551 * s, 0.031);
        b.arc(tip, desk.x, lift, 0.031, 0.034, 0.002, 0., TAU, 20, SILVER);
        for j in 0..8 {
            let a = circle(j, 8);
            let ray = desk.dial(a);
            let tangent = desk.dial(a + PI * 0.5);
            b.poly(
                &[tip + tangent * 0.006, tip + ray * (if j % 2 == 0 { 0.057 } else { 0.026 }), tip - tangent * 0.006],
                n,
                BRASS,
            );
        }
    }
}

fn dial_lamp(b: &mut Builder, lamp: Vec3, h: f32) {
    let shaft = lamp + Y * (h - 0.04);
    let center = shaft + Y * 0.184;
    b.cone(lamp, 0.154, 0.134, 0.046, 20, METAL);
    b.cone(lamp + Y * 0.045, 0.134, 0.062, 0.061, 20, BRASS);
    b.cone(lamp + Y * 0.096, 0.046, 0.019, h - 0.133, 16, METAL);
    for (y, r, w, t, c) in [
        (0.042, 0.142, 0.018, 0.016, GILT),
        (0.097, 0.078, 0.037, 0.017, BRASS),
        (0.14, 0.051, 0.021, 0.036, GILT),
        (h - 0.083, 0.042, 0.021, 0.024, BRASS),
        (h - 0.04, 0.047, 0.053, 0.035, BRASS),
        (h - 0.006, 0.078, 0.032, 0.012, GILT),
    ] {
        b.ring(lamp + Y * y, r, w, t, 20, c);
    }
    for j in 0..6 {
        let a = circle(j, 6);
        let d = rad(a);
        b.beam(lamp + Y * 0.103 + d * 0.042, shaft + d * 0.021, 0.011, BRASS);
    }
    b.arc(center, Z, Y, 0.162, 0.178, 0.027, 0., TAU, 36, BRASS);
    b.arc(center, Z, Y, 0.147, 0.152, 0.029, 0., TAU, 36, GILT);
    let e = Y * 0.87 - Z * 0.493;
    let f = Y * 0.493 + Z * 0.87;
    b.arc(center, X, e, 0.128, 0.143, 0.019, 0., TAU, 32, BRASS);
    b.arc(center, X, f, 0.119, 0.127, 0.021, 0., TAU, 32, BLUE);
    for i in 0..24 {
        let a = circle(i, 24);
        let d = Z * a.cos() + Y * a.sin();
        let start = 0.153;
        let ext = if i % 6 == 0 { 0.198 } else { 0.169 };
        b.beam(center + d * start, center + d * ext, 0.011, GILT);
    }
    for k in [-1., 1.] {
        b.pin(center + k * f * 0.109, k * f * 0.052, 0.022, GILT);
    }
    // An amber lozenge held between the pivots of a miniature armillary.
    b.cone(center - Y * 0.098, 0.012, 0.079, 0.085, 10, 0x11ffbd67);
    b.cone(center - Y * 0.014, 0.079, 0.067, 0.061, 10, 0x11ffe9ad);
    b.cone(center + Y * 0.046, 0.067, 0.004, 0.066, 10, 0x11ffd289);
    b.ring(center - Y * 0.014, 0.076, 0.013, 0.012, 16, BRASS);
    b.walk.lamps.push((center, 1.687));
}

fn chased_barrel(b: &mut Builder, axis: Axis) {
    for i in 0..12 {
        let t = i as f32 / 12.;
        axis.collar(b, -1.418 + t * 0.361, 0.086 + t * 0.034, 0.009, 0.011, if i % 3 == 0 { GILT } else { BRASS });
    }
    for (a, r) in [(-1.63, 0.108), (-0.713, 0.199), (0.624, 0.324), (1.456, 0.409), (2.452, 0.552)] {
        axis.collar(b, a, r, 0.018, 0.019, BRASS);
        axis.collar(b, a + 0.032, r + 0.0034, 0.014, 0.008, SILVER);
    }
    for j in 0..10 {
        let d = axis.dial(circle(j, 10) + PI / 10.);
        for k in [-1., 1.] {
            let p = axis.place(1.922) + d * 0.469;
            let q = axis.place(1.925 + 0.219 * k) + d * (0.469 + 0.043 * k);
            let x = axis.z.cross(d);
            b.poly(&[q, p + x * 0.033, p - x * 0.033], d, BRASS);
            b.beam(q, p, 0.011, GILT);
        }
        b.pin(axis.place(1.922) + d * 0.461, d * 0.032, 0.034, GILT);
        b.pin(axis.place(1.922) + d * 0.488, d * 0.011, 0.021, 0x0464a5c1);
    }
    for j in 0..36 {
        let d = axis.dial(circle(j, 36));
        let p = axis.place(0.611) + d * 0.331;
        b.beam(p, p + axis.z * (if j % 3 == 0 { 0.116 } else { 0.051 }) + d * 0.011, 0.01, METAL);
        if j % 3 == 0 {
            b.pin(axis.place(2.575) + d * 0.552, axis.z * 0.022, 0.024, GILT);
        }
    }
}

fn desk(b: &mut Builder) {
    let p = TABLE;
    b.wall(p, 1.46, 3.18, 1.176, 0.);
    for k in [-1., 1.] {
        let base = p + Z * k * 1.32;
        b.bx(base + Y * 0.122, vec3(1.09, 0.24, 0.312), 0., METAL);
        for s in [-1., 1.] {
            let q = base + X * s * 0.43;
            b.cone(q + Y * 0.209, 0.147, 0.091, 0.604, 8, BLUE);
            b.drum(q + Y * 0.813, 0.181, 0.144, 8, BRASS);
            b.ring(q + Y * 0.306, 0.153, 0.03, 0.047, 12, SILVER);
        }
        b.panel(base - X * 0.418 + Y * 0.561, Z * 0.147, Y * 0.327, paint(42), 1., 1.);
        b.beam(base - X * 0.43 + Y * 0.29, base + X * 0.43 + Y * 0.804, 0.051, SILVER);
        b.beam(base + X * 0.43 + Y * 0.29, base - X * 0.43 + Y * 0.804, 0.051, SILVER);
    }
    let q = p + Y * 1.067;
    b.bx(q - Y * 0.119, vec3(1.453, 0.217, 3.52), 0., WOOD);
    b.bx(q - Y * 0.025, vec3(1.526, 0.05, 3.603), 0., BLUE);
    b.panel(q - X * 0.739 - Y * 0.152, Z * 1.753, Y * 0.066, paint(41), 19., 1.);
    for k in [-1., 1.] {
        b.beam(q + X * k * 0.746 - Z * 1.76, q + X * k * 0.746 + Z * 1.76, 0.039, BRASS);
        b.beam(q + X * 0.746 - Z * 1.76 * k, q - X * 0.746 - Z * 1.76 * k, 0.039, BRASS);
    }
    // A blue print under clear glass. The pattern is reprojected from
    // the actual twelve routes, with The Crown on the far northern edge.
    let lift = vec3(0.963, 0.269, 0.);
    let n = lift.cross(-Z);
    let desk = Axis { p: q + Y * 0.218, x: Z, y: lift, z: n };
    b.box_axes(desk.p, Z * 1.051, lift * 0.703, n * 0.023, WOOD);
    b.panel(desk.place(0.024), Z * 0.998, lift * 0.668, BLUE, 1., 1.);
    for k in [-1., 1.] {
        b.beam(q - X * 0.644 + Z * 0.981 * k, q + X * 0.644 + Z * 0.981 * k, 0.039, BRASS);
        b.beam(q + X * 0.54 + Z * 0.905 * k, q + (X * 0.54 + Y * 0.326) + Z * 0.905 * k, 0.046, BRASS);
        let axis = Axis { p: desk.place(0.061) + Z * k * 1.037, x: Z, y: n, z: lift };
        axis.bore(b, -0.699, 1.398, 0.056, 0.056, PAPER);
        for s in [-1., 1.] {
            axis.collar(b, 0.663 * s, 0.061, 0.02, 0.054, BRASS);
            axis.close(b, 0.723 * s, 0.051, BRASS);
        }
        ephemeris(b, desk, k);
    }
    for r in [0.105, 0.169, 0.32, 0.532, 0.591, 0.609] {
        desk.collar(b, 0.028, r, 0.006, 0.002, BRASS);
    }
    for j in 0..72 {
        let d = desk.dial(circle(j, 72));
        let p = desk.place(0.033);
        b.beam(p + d * (if j % 6 == 0 { 0.532 } else { 0.571 }), p + d * 0.591, 0.007, SILVER);
    }
    for (i, stars) in CHART.iter().enumerate() {
        let a = circle(i, 12) + PI / 12.;
        let r = desk.dial(a);
        let t = desk.dial(a + PI * 0.5);
        let pt = |(x, y): (i8, i8)| desk.place(0.043) + r * (0.422 + y as f32 * 0.0134) + t * x as f32 * 0.0134;
        for win in stars.windows(2) {
            b.beam(pt(win[0]), pt(win[1]), 0.0057, SILVER);
        }
        for (j, &node) in stars.iter().enumerate() {
            let r = if j == 0 { 0.010 } else { 0.0056 };
            b.box_axes(
                pt(node),
                r * (lift + Z),
                r * (lift - Z),
                n * 0.005,
                if j == 0 { 0x11ffd171 } else { 0x12bddffe },
            );
        }
    }
    b.panel(desk.place(0.034), Z * 0.079, lift * 0.092, paint(43), 1., 1.);
    // A sprung pair of dividers propped against the rim.
    let pivot = desk.place(0.072) + Z * 0.64 - lift * 0.163;
    for k in [-1., 1.] {
        let foot = pivot - Z * 0.273 + lift * (0.027 + k * 0.123);
        b.beam(pivot, foot, 0.026, BRASS);
        b.beam(foot, foot + (foot - pivot) * 0.29, 0.012, SILVER);
    }
    b.arc(pivot, Z, lift, 0.026, 0.049, 0.033, 0., TAU, 16, BRASS);
    b.book(q + Z * 1.388 - X * 0.239, -1.461, 0x0e591b32);
    b.book(q + Z * 1.373 - X * 0.248 + Y * 0.103, -1.214, 0x0e384a69);
    let ink = q - Z * 1.36 - X * 0.109;
    b.jar(ink, 0.107, INK);
    let nib = ink + Y * 0.117;
    let stem = Y * 0.432 - Z * 0.127 + X * 0.142;
    b.beam(nib, nib + stem, 0.014, BRASS);
    for j in 1..10 {
        let t = j as f32 / 10.;
        let a = nib + stem * (0.28 + 0.664 * t);
        let l = 0.049 * (PI * t).sin();
        for k in [-1., 1.] {
            b.poly(&[a, a + Z * l * k + stem * 0.121, a + stem * 0.17], -X, if j % 2 == 0 { SILVER } else { PAPER });
        }
    }
    for (z, h) in [(-1.51, 0.543), (1.459, 0.432)] {
        let lamp = q + Z * z + X * 0.429;
        dial_lamp(b, lamp, h);
    }
}
pub fn furnish(b: &mut Builder) {
    instrument(b);
    desk(b);
}
