//! A Gullwatch mail cutter. Its proudest feature is the postal badge,
//! suspended in a brass frame around the gas bag. The blue sea grass
//! pattern is set in the cream silk. The foredeck is still free to walk.
use super::{atelier::*, mail::ink, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BRIGHT: u32 = 0x43d9ac65;
const BRASS: u32 = 0x439e6d37;
const COPPER: u32 = 0x43c77847;
const TAR: u32 = 0x4e352420;
const NAVY: u32 = 0x44264155;
const LAMP: u32 = 0x51fede8a;
const BLUE: u32 = 0x4f235967;
const VANE: u32 = 0x42f5e7bd;

// Distend each of the 24 gores between the sewn seams. Separate the
// inlaid gilt filaments from the painted skin for glints in profile.
fn skin(p: Vec3, x: f32, a: f32, pad: f32) -> (Vec3, Vec3) {
    let scale = (1. - x * x).max(0.).sqrt();
    let billow = 0.029 * (1. - (a * 24.).cos()) * scale;
    let l = vec3(x / 12.1, a.cos() * scale / 3.27, a.sin() * scale / 3.4).normalize_or(X);
    let f = vec3(0., -a.sin(), a.cos());
    let pt = p + vec3(x * 12.1 - 0.97, 10.3 + (3.27 * scale + billow) * a.cos(), (3.4 * scale + billow) * a.sin());
    let n = (l - f * (0.141 * scale * (24. * a).sin())).normalize_or(l);
    (pt + l * pad, n)
}

pub(super) fn envelope(b: &mut Builder, p: Vec3) {
    let m = 96;
    let n = 84;
    let node = |i: usize, j: usize| {
        let u = i as f32 / n as f32;
        let v = j as f32 / m as f32;
        let x = -(PI * u).cos();
        let (q, n) = skin(p, x, v * TAU, 0.);
        (q, n, [-124. + x, v])
    };
    for i in 0..n {
        for j in 0..m {
            let quad = [node(i, j), node(i + 1, j), node(i + 1, j + 1), node(i, j + 1)];
            b.smooth(&quad.map(|d| d.0), &quad.map(|d| d.1), VANE, &quad.map(|d| d.2));
        }
    }
    for (x, w) in [
        (-0.893, 0.069),
        (-0.857, 0.076),
        (-0.737, 0.027),
        (-0.57143, 0.048),
        (-0.28571, 0.055),
        (0.28571, 0.055),
        (0.57143, 0.048),
        (0.737, 0.027),
        (0.857, 0.076),
        (0.893, 0.069),
    ] {
        for i in 0..48 {
            let k = |j| skin(p, x, circle(j, 48), 0.066).0;
            b.beam(k(i), k(i + 1), w, if i % 4 == 1 { BRIGHT } else { BRASS });
            if i % 4 == 0 && x.abs() < 0.8 {
                let q = k(i);
                b.crystal(q - Y * 0.052, 0.06, 0.111, BRIGHT);
            }
        }
    }
    for side in [-1., 1.] {
        let nose = p + vec3(11.55 * side - 0.97, 10.3, 0.);
        for (d, r, width, thick, c) in [
            (0., 1.011, 0.08, 0.11, BRASS),
            (0.18, 0.819, 0.119, 0.073, BRIGHT),
            (0.464, 0.531, 0.148, 0.144, COPPER),
            (0.51, 0.487, 0.04, 0.15, BRIGHT),
            (0.613, 0.196, 0.194, 0.11, NAVY),
        ] {
            b.arc(nose + X * side * d, Z, Y, r - width, r + width, thick, 0., TAU, 36, c);
        }
        for i in 0..12 {
            let a = circle(i, 12);
            let d = Z * a.sin() + Y * a.cos();
            let x = nose + X * side * 0.534 + d * 0.487;
            b.beam(x, nose + X * side * 0.189 + d * 0.873, 0.052, BRASS);
            b.crystal(x - Y * 0.049, 0.047, 0.104, BRIGHT);
        }
        let tip = nose + X * side * 0.691;
        b.crystal(tip - Y * 0.319, 0.278, 0.64, LAMP);
        // The emblems stand clear of the scallops. Their bindings extend
        // down into the equatorial strakes immediately below them.
        let point = |i: usize, j: usize| {
            let x = (i as f32 / 20. - 0.5) * 0.432;
            let a = (0.125 + 0.25 * j as f32 / 20.) * TAU * side;
            let (q, n) = skin(p, x, a, 0.107);
            let u = i as f32 / 20.;
            (q, n, [if side > 0. { u } else { 1. - u }, j as f32 / 20.])
        };
        for i in 0..20 {
            for j in 0..20 {
                let f = [point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)];
                b.smooth(&f.map(|t| t.0), &f.map(|t| t.1), ink(paint(47)), &f.map(|t| t.2));
            }
            for j in [0, 20] {
                for (a, z) in [(point(i, j).0, point(i + 1, j).0), (point(j, i).0, point(j, i + 1).0)] {
                    b.beam(a, z, 0.057, BRASS);
                    if i % 2 == 0 {
                        let c = a + Z * (side * 0.019);
                        b.crystal(c - Y * 0.047, 0.047, 0.097, BRIGHT);
                    }
                }
            }
        }
    }
    // A pair of longitudinal battens next to the lower suspension points.
    for side in [-1., 1.] {
        let a = PI - side * 0.86;
        for j in 0..54 {
            let x = j as f32 / 31.5 - 6. / 7.;
            let along = |x| skin(p, x, a, 0.061).0;
            b.beam(along(x), along(x + 1. / 31.5), 0.081, BRASS);
        }
        for k in 1..6 {
            let x = (k as f32 - 3.) * 2. / 7.;
            let pos = skin(p, x, a, 0.061).0;
            let n = (Z * side - Y).normalize();
            b.arc(pos + n * 0.051, X, n, 0.127, 0.162, 0.081, 0., TAU, 14, BRIGHT);
            b.beam(pos + X * 0.141, pos - X * 0.141, 0.121, TAR);
            let toward = (p + vec3(x * 9.7, 0., side * 2.) - pos).normalize();
            b.beam(pos, pos + toward * 0.378, 0.082, BRIGHT);
        }
    }
}

// A pair of geared, counter-rotating wooden sculls under the aft wing.
// Local motion is applied before the common circuit transform. Hub, cage
// and outriggers remain fixed relative to the cabin.
fn prop(b: &mut Builder, p: Vec3, side: f32) {
    let root = p + vec3(-6.301, 0.31, side * 4.566);
    let center = root - X * 0.523;
    let arm = p + vec3(-4.911, 0.08, side * 1.731);
    b.beam(arm, root, 0.217, BLUE);
    b.beam(arm + Y * 0.69, root, 0.088, BRASS);
    b.beam(arm - X * 1.726, root - X * 0.211, 0.114, BRASS);
    b.beam(p + vec3(-4.171, 0.617, side * 4.52), root + X * 0.283, 0.283, NAVY);
    for (x, w, c) in [(0.431, 0.137, BRASS), (0.773, 0.224, NAVY), (0.967, 0.078, BRIGHT), (1.296, 0.103, BRASS)] {
        b.arc(center + X * x, Z, Y, 0.152, 0.269, w, 0., TAU, 14, c);
    }
    b.arc(center, Z, Y, 1.174, 1.243, 0.271, 0., TAU, 44, NAVY);
    for k in [-1., 1.] {
        b.arc(center + X * k * 0.121, Z, Y, 1.17, 1.251, 0.047, 0., TAU, 44, BRIGHT);
    }
    for j in 0..6 {
        let a = circle(j, 6);
        let d = Z * a.sin() + Y * a.cos();
        let pos = center + d * 1.209;
        b.beam(pos + X * 0.111, root + X * 0.094 + d * 0.13, 0.059, BRASS);
        b.crystal(pos - X * 0.139 - Y * 0.057, 0.049, 0.12, BRIGHT);
    }
    b.arc(center, Z, Y, 0.001, 0.252, 0.492, 0., TAU, 20, BRASS);
    b.arc(center - X * 0.21, Z, Y, 0.017, 0.173, 0.12, 0., TAU, 20, BRIGHT);
    b.crystal(center - X * 0.271 - Y * 0.107, 0.117, 0.218, LAMP);
    for j in 0..4 {
        let basis = circle(j, 4);
        let d = Z * basis.sin() + Y * basis.cos();
        let u = d.cross(X);
        let curve = [
            (0.164, 0., 0.068),
            (0.32, 0.014, 0.113),
            (0.61, 0.081, 0.129),
            (0.88, 0.141, 0.129),
            (0.973, 0.163, 0.107),
            (1.076, 0.178, 0.056),
            (1.081, 0.18, 0.011),
        ];
        for i in 1..curve.len() {
            let at = |i: usize, k: f32| {
                let (a, c, w) = curve[i];
                let v = center + d * a + u * side * (c + k * w) + X * 0.043 * k;
                (v, [-153.0 + 0.34 * k, side + a * 0.111])
            };
            let quad = [at(i - 1, -1.), at(i - 1, 1.), at(i, 1.), at(i, -1.)];
            b.mapped(
                &quad.map(|r| r.0),
                (-X + u * side * 0.391).normalize(),
                if i > 4 { BRIGHT } else { 0x43a06534 },
                &quad.map(|r| r.1),
            );
        }
    }
}
pub(super) fn fin(b: &mut Builder, p: Vec3, side: f32) {
    let edge = |a: f32, t: f32| {
        let x = (2.52 - a * 6.8) * (1. - t) + (-3.48 - a * 2.) * t;
        let y = 1.54 * t + 0.36 * (t * PI).sin() * (0.54 + 0.37 * (a * PI).sin());
        p + vec3(x, y, (1.8 + 6.2 * t) * side)
    };
    for j in 0..9 {
        let l = j as f32 / 9.;
        let r = (j + 1) as f32 / 9.;
        for k in 0..14 {
            let a = k as f32 / 14.;
            let t = (k + 1) as f32 / 14.;
            let color = if j == 0 || j == 8 || k > 11 { BLUE } else { 0x42e9d7b1 };
            let v = [edge(l, a), edge(r, a), edge(r, t), edge(l, t)];
            let n = (v[1] - v[0]).cross(v[3] - v[0]).normalize_or(Y) * side;
            b.mapped(&v, n, color, &[[-84. + l, a], [-84. + r, a], [-84. + r, t], [-84. + l, t]]);
            if j == 0 || j == 1 || j == 8 {
                b.beam(edge(l, a), edge(l, t), if j == 0 { 0.132 } else { 0.061 }, BRIGHT);
            }
            if j == 8 {
                b.beam(edge(r, a), edge(r, t), 0.107, TAR);
            }
            if j == 3 || j == 6 {
                b.beam(edge(l, a), edge(l, t), 0.047, BRASS);
            }
            if k == 11 || k == 13 {
                b.beam(edge(l, t), edge(r, t), 0.072, BRASS);
            }
        }
    }
    let end = edge(0.371, 0.951);
    b.crystal(end - 0.116 * Y, 0.126, 0.338, LAMP);
    b.beam(edge(0., 0.733), p + vec3(2.891, -0.987, 1.62 * side), 0.094, BRASS);
    b.beam(edge(1., 0.814), p + vec3(-4.83, -1.19, 1.73 * side), 0.118, BLUE);
    prop(b, p, side);
}
