//! The western stained glass workshop made one rose light for the beacon.
//! The three lamps form an outdoor reading room around it.
use super::{atelier::*, islands::*, mesh::*, ornament::*};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const X: Vec3 = Vec3::X;
const MILK: u32 = 0x02e2e2d8;
const INDIGO: u32 = 0x04244151;

fn rose(b: &mut Builder, p: Vec3) {
    let s = 1.432;
    b.panel(p, -X * s, Y * s, paint(45), 1., 1.);
    for (r, d, h, c) in
        [(1.34, 1.39, 0.11, TRIM), (1.39, 1.48, 0.22, INDIGO), (1.47, 1.58, 0.32, MILK), (1.57, 1.61, 0.35, TRIM)]
    {
        b.arc(p, X, Y, r, d, h, 0., TAU, 72, c);
    }
    for i in 0..12 {
        let a = circle(i, 12);
        let f = X * a.sin() + Y * a.cos();
        let x = X * a.cos() - Y * a.sin();
        let q = p - Z * 0.051 + f * 1.303;
        b.beam(q, q - f * 0.658, 0.032, INDIGO);
        let top = p + f * 1.55 - Z * 0.18;
        b.box_axes(top, f * 0.108, x * 0.062, Z * 0.071, TRIM);
        b.box_axes(top - Z * 0.072, f * 0.061, x * 0.037, Z * 0.027, GLASS);
        b.beam(q - f * 0.652, q - f * 0.589 + x * 0.196, 0.038, TRIM);
        b.beam(q - f * 0.652, q - f * 0.589 - x * 0.196, 0.038, TRIM);
    }
    b.arc(p - Z * 0.06, X, Y, 0.648, 0.686, 0.078, 0., TAU, 48, TRIM);
    b.walk.lamps.push((p - Z * 0.33, 3.28));
}
fn portal(b: &mut Builder, base: Vec3) {
    let p = base - Z * 4.8;
    b.bx(p + Z * 1.09 + Y * 4.363, vec3(3.767, 6.879, 2.07), 0., STONE);
    let cap = p + Y * 7.823;
    b.bx(cap + Z * 1.06, vec3(4.27, 0.268, 2.533), 0., MILK);
    b.bx(cap + Z * 1.06 + Y * 0.179, vec3(4.41, 0.103, 2.738), 0., TRIM);
    b.panel(cap - Z * 0.226, -X * 2.103, Y * 0.134, BRAID, 8., 1.);
    let o = p + Y * 3.134;
    b.bx(p + Y * 2.063, vec3(2.386, 2.176, 0.221), 0., 0x0e482a23);
    for i in 0..24 {
        let a = PI * (i as f32 / 24. - 0.5);
        let c = a + PI / 24.;
        b.poly(
            &[
                o - Z * 0.11,
                o - Z * 0.11 + (X * a.sin() + Y * a.cos()) * 1.21,
                o - Z * 0.11 + (X * c.sin() + Y * c.cos()) * 1.21,
            ],
            -Z,
            OAK,
        );
    }
    for (r, w, d, c) in
        [(1.06, 1.15, 0.31, TRIM), (1.143, 1.22, 0.45, SLATE), (1.212, 1.438, 0.37, MILK), (1.426, 1.471, 0.392, TRIM)]
    {
        b.arc(o, X, Y, r, w, d, -PI * 0.5, PI, 48, c);
        for k in [-1., 1.] {
            b.bx(p + Y * 2.056 + X * (r + w) * 0.5 * k, vec3(w - r, 2.166, d), 0., c);
        }
    }
    for i in 0..15 {
        let a = PI * (i as f32 / 14. - 0.5);
        let f = X * a.sin() + Y * a.cos();
        let x = X * a.cos() - Y * a.sin();
        b.box_axes(o + f * 1.326 - Z * 0.205, f * 0.107, x * 0.024, Z * 0.027, TRIM);
        let x = X * (a.sin() * 0.989);
        b.beam(o + x - Z * 0.152, o + x + Y * (a.cos() * 1.05) - Z * 0.152, 0.028, INDIGO);
    }
    for i in 0..24 {
        let a = PI * (i as f32 / 24. - 0.5);
        let u = a + PI / 24.;
        let point = |v: f32| X * v.sin() + Y * v.cos();
        let edge = |v: f32| [0.5 - 0.493 * v.sin(), 0.5 - 0.493 * v.cos()];
        let mid = o - Z * 0.179;
        b.mapped(&[mid, mid + point(a) * 1.072, mid + point(u) * 1.072], -Z, ROSACE, &[[0.5, 0.5], edge(a), edge(u)]);
    }
    b.bx(o - Z * 0.213, vec3(2.141, 0.04, 0.055), 0., TRIM);
    rose(b, p + Y * 6.041 - Z * 0.235);
    for k in [-1., 1.] {
        let x = X * k;
        let q = p + x * 0.519 + Y * 2.062 - Z * 0.124;
        for j in [-1., 1.] {
            b.panel(q + Y * j * 0.508, -X * 0.386, Y * 0.363, MARQUETRY, 1., 1.);
            b.bx(q + Y * j * 0.934, vec3(0.976, 0.09, 0.079), 0., TRIM);
            b.bx(q + x * j * 0.453, vec3(0.052, 1.851, 0.07), 0., TRIM);
        }
        b.bx(q, vec3(0.95, 0.099, 0.08), 0., INDIGO);
        let knob = q - x * 0.277 - Z * 0.099;
        b.arc(knob, X, Y, 0.093, 0.121, 0.029, 0., TAU, 16, TRIM);
        b.beam(knob + Y * 0.104, knob + Y * 0.104 + Z * 0.108, 0.063, HONEY);
        let r = p + x * 1.691;
        b.column(r + Y * 0.876, 0.23, 6.859);
        b.spire(r + Y * 8.026, 0.265, 2.176);
        b.frieze(r + Y * 2.865, 0.218, 0.34, 12, BRAID, 4.);
        b.beam(r + Y * 4.033, r + Y * 4.033 - Z * 0.707, 0.059, TRIM);
        b.beam(r + Y * 3.584, r + Y * 4.033 - Z * 0.621, 0.058, TRIM);
        b.pendant(r + Y * 4.033 - Z * 0.633, 0.193, 0.86, LIGHT);
    }
    b.bx(p + Y * 0.965 - Z * 0.12, vec3(2.73, 0.171, 0.517), 0., MILK);
    b.bx(p + Y * 0.762 - Z * 0.41, vec3(3.09, 0.19, 0.398), 0., TRIM);
    b.wall(p, 3.761, 0.68, 7.39, 0.);
}
fn seal(b: &mut Builder, at: Vec3, i: i32) {
    b.border(at, 0.598, 0.223, 36, INLAY, 16.);
    for (radius, c) in [(0.56, TRIM), (0.811, INDIGO), (0.875, TRIM)] {
        b.band(at, radius, 0.056, 40, c);
    }
    let a = RISE + Y * 0.024 - Z * 9.68;
    let d = at - a;
    let x = Y.cross(d).normalize();
    for k in [-1., 1.] {
        let u = a + d * 0.34 + x * 0.133 * k;
        let v = at - d.normalize() * 0.97 + x * 0.133 * k;
        b.poly(&[u, v, v + x * 0.042 * k, u + x * 0.042 * k], Y, TRIM);
    }
    let p = a + d * 0.34;
    let q = at - d.normalize() * 0.98;
    b.panel((q + p) * 0.5, -x * 0.131, (q - p) * 0.5, BRAID, 1., if i == 0 { 3. } else { 6. });
}
pub fn dress(b: &mut Builder, rng: &mut Rng) {
    let base = RISE + Z * 3.;
    portal(b, base);
    for (y, r, w, idx, n) in
        [(1.32, 4.501, 0.67, 41, 40.), (7.779, 4.033, 0.476, 32, 44.), (14.053, 3.215, 0.404, 42, 32.)]
    {
        b.frieze(base + Y * y, r, w, 16, paint(idx), n);
    }
    for i in 0..8 {
        let a = circle(i, 8);
        let d = rad(a);
        if i != 4 {
            let q = base + d * 4.25;
            b.frieze(q + Y * 3.507, 0.575, 0.341, 10, INLAY, 6.);
            b.frieze(q + Y * 3.841, 0.563, 0.321, 10, BRAID, 6.);
            if i == 3 || i == 5 {
                let h = q + d * 0.553 + Y * 6.131;
                b.beam(h, h - d * 0.48, 0.085, TRIM);
                b.pendant(h, 0.839, 1.08, LIGHT);
            }
        }
    }
    b.compass(RISE - Z * 9.68 + Y * 0.024, 1.257);
    for i in -1..=1 {
        seal(b, RISE + vec3(3.8 * i as f32, 0.026, -6.25), i);
    }
    b.border(base + Y * 0.013, 5.65, 0.52, 88, BRAID, 58.);
    b.band(base + Y * 0.013, 6.17, 0.04, 88, TRIM);
    for k in [-1., 1.] {
        b.planter(base + vec3(7.52 * k, 0., 0.266), 1.386, true, false, rng);
        b.bench(base + vec3(6.411 * k, 0., 3.751), -k * 1.99);
        b.planter(base + vec3(3.724 * k, 0., 7.863), 1.546, true, true, rng);
        b.planter(base + vec3(6.74 * k, 0., -3.49), 0.848, false, true, rng);
        let u = RISE + vec3(k * 9.1, 0., -2.);
        b.frieze(u + Y * 2.508, 1.271, 0.624, 10, BRAID, 12.);
        b.frieze(u + Y * 3.116, 1.232, 0.153, 10, INLAY, 12.);
        b.frieze(u + Y * 6.412, 1.061, 0.542, 10, BRAID, 12.);
    }
}
