//! Gathered drapery for the star window and a few of Cira's sewn cushions.
//! The same dyed fabric is folded on the bolt at her stall.
use super::{mesh::*, refuge::at};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const ROSE: u32 = 0x14843332;
const NAVY: u32 = 0x14224f66;
const LEAF: u32 = 0x142c635d;
const HONEY: u32 = 0x14bc924a;
const CREAM: u32 = 0x14f3dbab;
const GOLD: u32 = 0x03e5b663;
const BEECH: u32 = 0x0e634029;
const BRASS: u32 = 0x03886239;

fn pillow(b: &mut Builder, p: Vec3, axis: Vec3, up: Vec3, colour: u32, scale: f32, hour: bool) {
    let front = axis.cross(up).normalize();
    let m = 14;
    let surface = |u: f32, v: f32, k: f32| {
        let fold = (1. - u * u) * (1. - v * v);
        let seam = (u * u).max(v * v);
        let crown = 0.017 + 0.091 * fold.abs().powf(0.71);
        let pinch = 0.033 * (-(u * u + v * v) * 23.).exp();
        let wrinkle = 0.011 * (26.73 * u + 2.41 * v).sin() * (v.abs().powf(3.4)) * fold.abs().powf(0.361)
            + 0.014 * (21.31 * v + 4.51 * u).cos() * u.abs().powf(3.1) * (1. - seam);
        let breadth = 0.249 * (1. - 0.073 * v * v);
        let length = 0.237 * (1. - 0.069 * u * u);
        p + scale * (axis * u * breadth + up * v * length + front * ((crown - pinch + wrinkle) * k))
    };
    let uv = if hour { 38. } else { 36. };
    let coords = |j: usize| 2. * j as f32 / m as f32 - 1.;
    for k in [-1., 1.] {
        let at = |a: usize, z: usize| {
            let u = coords(a);
            let v = coords(z);
            let p = surface(u, v, k);
            let x = surface((u + 0.017).min(1.), v, k) - surface((u - 0.017).max(-1.), v, k);
            let y = surface(u, (v + 0.017).min(1.), k) - surface(u, (v - 0.017).max(-1.), k);
            let n = x.cross(y).normalize_or(front) * k;
            (p, n, [uv + (u + 1.) * 0.5, 0.5 - v * 0.5])
        };
        for i in 0..m {
            for j in 0..m {
                let v = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                b.smooth(&v.map(|z| z.0), &v.map(|z| z.1), colour, &v.map(|z| z.2));
            }
        }
        for i in 0..m {
            for side in [false, true] {
                let q = |i: usize, s: f32| {
                    let u = coords(i);
                    if side { surface(u, k, s) } else { surface(k, u, s) }
                };
                b.poly(
                    &[q(i, -1.), q(i, 1.), q(i + 1, 1.), q(i + 1, -1.)],
                    if side { up * k } else { axis * k },
                    tint(colour, 0.694),
                );
                b.beam(q(i, 0.), q(i + 1, 0.), scale * 0.008, HONEY);
            }
        }
        for sign in [-1., 1.] {
            let at = surface(k, sign, 0.);
            let mid = at + axis * 0.032 * k - Y * 0.027;
            b.beam(at, mid, 0.0051, HONEY);
            b.drum(mid - Y * 0.004, 0.012, 0.016, 8, HONEY);
            b.cone(mid - Y * 0.051, 0.021, 0.009, 0.047, 9, CREAM);
        }
    }
    b.pin(surface(0., 0., 1.) - front * 0.009, front * 0.016 * scale, scale * 0.013, HONEY);
}

pub(super) fn pillows(b: &mut Builder, p: Vec3, f: Vec3, w: f32) {
    let x = Y.cross(f);
    let home = p.y > 2.7;
    let count = if home { 2 } else { 1 };
    for i in 0..count {
        let k = if i == 0 { -1. } else { 1. };
        let base = p + x * k * (w * 0.5 - 0.451) - f * 0.029 + Y * 0.819;
        let theta = k * if home { 0.129_f32 } else { 0.084 };
        let up = Y * 0.956 - f * 0.294;
        let vertical = up * theta.cos() - x * theta.sin();
        let axis = x * theta.cos() + up * theta.sin();
        let cloth = if home { if i == 0 { LEAF } else { ROSE } } else { NAVY };
        pillow(b, base, axis, vertical, cloth, if home { 0.971 } else { 0.904 }, i == 1);
    }
    for k in [-1., 1.] {
        let ledge = p + f * k * 0.27;
        let stem = ledge + Y * 0.586;
        let slope = x * (w * 0.5 - 0.222);
        b.beam(stem + slope, stem - slope, 0.011, HONEY);
    }
}

pub(super) fn casement(b: &mut Builder) {
    let p = at(-0.759, 2.937, -2.133);
    let f = rad(0.49);
    let x = Y.cross(f);
    b.pin(p - x * 1.739, x * 3.478, 0.026, BEECH);
    for k in [-1., 1.] {
        let side = x * k;
        let rod = p + side * 1.671;
        b.pin(rod - f * 0.267, f * 0.279, 0.019, BRASS);
        b.pin(rod, side * 0.081, 0.039, GOLD);
        b.pin(rod + side * 0.066, side * 0.04, 0.062, BRASS);
        b.pin(rod + side * 0.103, side * 0.036, 0.036, GOLD);
        for i in 0..10 {
            let q = p + side * (0.633 + 0.105 * i as f32);
            b.arc(q, f, Y, 0.033, 0.046, 0.017, 0., TAU, 16, BRASS);
        }
        let panel = |u: f32, y: f32| {
            let bias = (1. - y * 1.563).abs().powf(1.41);
            let width = 0.222 + 0.767 * bias;
            let gathered = 0.113 * (0.127 + 0.873 * bias).sqrt();
            let t = TAU * (4.51 * u + 0.127 * y * (5.23 * u).sin());
            let ripple = gathered * (0.773 * t.sin() + 0.21 * (2. * t + 0.923 * y).sin());
            let lateral = 1.327 - bias * 0.214 + (u - 0.5) * width;
            let drop = y * (1.923 + 0.081 * (3.1 * u).sin() + 0.011 * (16. * u).sin());
            p + side * lateral - Y * (0.04 + drop) + f * (ripple + 0.064 * (PI * y).sin())
        };
        let sample = |j: usize, h: usize| {
            let a = j as f32 / 46.;
            let y = h as f32 / 17.;
            let p = panel(a, y);
            let u = panel(a + 0.003, y) - panel(a - 0.003, y);
            let v = panel(a, y + 0.001) - panel(a, y - 0.001);
            let n = v.cross(u).normalize_or(f) * k;
            (p, n, [40. + a, y])
        };
        for i in 0..46 {
            for j in 0..17 {
                let a = [sample(i, j), sample(i + 1, j), sample(i + 1, j + 1), sample(i, j + 1)];
                b.smooth(&a.map(|v| v.0), &a.map(|v| v.1), NAVY, &a.map(|v| v.2));
            }
            let a = i as f32 / 46.;
            let z = (i + 1) as f32 / 46.;
            b.beam(panel(a, 1.), panel(z, 1.), 0.014, HONEY);
            if i % 2 == 1 {
                let q = panel(a, 1.);
                b.beam(q, q - Y * 0.039 + f * 0.013, 0.008, CREAM);
            }
        }
        // Front braid rests on the raised ridges. The returning loop
        // sits behind the lining, and the two ends hang at different heights.
        let sash = p + side * 1.327 - Y * 1.327 + f * 0.071;
        for h in [-0.014, 0., 0.014] {
            b.ring(sash + Y * h, 0.113, 0.013, 0.014, 25, HONEY);
        }
        let foot = sash + f * 0.107;
        b.pin(foot, f * 0.043, 0.046, GOLD);
        b.pin(foot + f * 0.041, f * 0.013, 0.032, LEAF);
        for j in [-1., 1.] {
            let end = foot - Y * (0.214 + 0.031 * j) + side * j * 0.046;
            b.beam(foot, end, 0.013, HONEY);
            b.drum(end, 0.021, 0.034, 10, BRASS);
            b.cone(end - Y * 0.124, 0.033, 0.014, 0.124, 12, HONEY);
        }
    }
}
