//! Carved postal cabin. Coordinates on the courier are model-local before
//! the rigid passage transform, including all sheet-mapped panels.
use super::{atelier::*, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
pub const fn ink(c: u32) -> u32 {
    c - (128 << 24)
}
const COPPER: u32 = 0x43c5935a;
const BRONZE: u32 = 0x43785238;
const JADE: u32 = 0x4f287578;
const TEAK: u32 = 0x4e75452a;
const TAR: u32 = 0x4e44291b;
const BLUE: u32 = 0x44253b47;
const LIGHT: u32 = 0x51ffdb8a;

fn disc(b: &mut Builder, p: Vec3, f: Vec3, x: Vec3, r: f32) {
    for i in 0..16 {
        let pt = |i| p + (Y * circle(i, 16).cos() + x * circle(i, 16).sin()) * r;
        b.poly(&[p, pt(i), pt(i + 1)], f, LIGHT);
    }
    b.arc(p + f * 0.017, x, Y, 0.94 * r, 1.23 * r, 0.062, 0., TAU, 16, BRONZE);
    b.arc(p + f * 0.051, x, Y, 0.88 * r, 1.02 * r, 0.032, 0., TAU, 16, COPPER);
    let q = p + f * 0.052;
    for v in [x, Y] {
        b.beam(q - v * r, q + v * r, 0.021, TAR);
    }
    for j in 0..6 {
        let a = circle(j, 6);
        b.crystal(q + (Y * a.cos() + x * a.sin()) * (r * 1.113), 0.016, 0.031, COPPER);
    }
}
pub fn cabin(b: &mut Builder, hull: Vec3) {
    let p = hull - X * 1.44;
    b.bx(p + Y * 1.051, vec3(6.1, 2.102, 2.6), 0., TEAK);
    for (h, lip, w, c) in [
        (0.123, 0.091, 0.206, BLUE),
        (0.25, 0.077, 0.049, COPPER),
        (0.904, 0.078, 0.064, TAR),
        (0.989, 0.089, 0.061, COPPER),
        (1.924, 0.114, 0.117, TAR),
        (2.063, 0.13, 0.206, JADE),
        (2.19, 0.21, 0.072, BRONZE),
        (2.256, 0.217, 0.04, COPPER),
    ] {
        b.bx(p + Y * h, vec3(6.1 + lip * 2., w, 2.6 + lip * 2.), 0., c);
    }
    for s in [-1., 1.] {
        let f = Z * s;
        let side = p + f * 1.303;
        for k in -3..=3 {
            let post = side + X * k as f32;
            b.beam(post, post + Y * 2.241, 0.123, TAR);
            b.beam(post + Y * 1.29, post + Y * 1.96 + f * 0.236, 0.079, BRONZE);
            if k == 3 {
                continue;
            }
            let at = post + X * 0.5;
            disc(b, at + Y * 1.448, f, X * s, 0.311);
            b.panel(at + Y * 0.579, X * s * 0.319, Y * 0.312, ink(MARQUETRY), 1., 1.);
        }
        let q = p + X * s * 3.056;
        for z in [-1.22, -0.588, 0.588, 1.22] {
            b.beam(q + Z * z, q + Z * z + Y * 2.103, 0.152, TAR);
            b.beam(q + Z * z + Y * 1.77, q + Z * z + X * s * 0.22 + Y * 2.17, 0.09, BRONZE);
        }
        for z in [-0.92, 0.92] {
            disc(b, q + Z * z + Y * 1.477, X * s, -Z * s, 0.19);
            b.panel(q + Z * z + Y * 0.57, -Z * s * 0.218, Y * 0.228, ink(MARQUETRY), 1., 1.);
        }
        let door = q + X * s * 0.143;
        b.bx(door + Y * 0.981, vec3(0.155, 1.928, 1.073), 0., BLUE);
        let face = door + X * s * 0.079;
        b.panel(face + Y * 1.321, -Z * s * 0.356, Y * 0.487, ink(paint(43)), 1., 1.);
        for z in [-0.364, 0., 0.364] {
            b.panel(face + Y * 0.441 + Z * z, -Z * s * 0.156, Y * 0.17, ink(MARQUETRY), 1., 1.);
        }
        for h in [0.16, 0.7, 1.884] {
            b.beam(face + Y * h - Z * 0.513, face + Y * h + Z * 0.513, 0.052, COPPER);
        }
        b.arc(face + Z * 0.42 + Y * 1.023 + X * s * 0.04, Y, Z, 0.056, 0.083, 0.05, 0., TAU, 12, COPPER);
        b.panel(p + Z * 1.448 * s + Y * 2.058, X * 3.07 * s, Y * 0.094, ink(BRAID), 19., 1.);
        let lo = p + Y * 2.284 + Z * s * 1.52;
        let hi = p + Y * 2.994 + Z * s * 0.463;
        b.poly(&[lo - X * 3.29, lo + X * 3.29, hi + X * 2.24, hi - X * 2.24], (Y + Z * 0.68 * s).normalize(), JADE);
        let a = p + Y * 2.284 + X * 3.29 * s;
        let c = p + Y * 2.994 + X * 2.24 * s;
        b.poly(&[a - Z * 1.52, a + Z * 1.52, c + Z * 0.463, c - Z * 0.463], (Y + X * 0.68 * s).normalize(), JADE);
        for j in -3..=3 {
            let t = j as f32 / 3.;
            b.beam(lo + X * 3.29 * t, hi + X * 2.24 * t, 0.05, BRONZE);
        }
        b.beam(hi - X * 2.24, hi + X * 2.24, 0.085, COPPER);
        for j in [-1., 1.] {
            let pt = p + X * 3.226 * j + Z * s * 1.453;
            b.beam(pt + Y * 2.24, pt + Y * 1.856, 0.046, BLUE);
            b.drum(pt + Y * 1.52, 0.122, 0.34, 6, LIGHT);
            for y in [1.48, 1.85] {
                b.drum(pt + Y * y, 0.146, 0.05, 6, BRONZE);
            }
            b.crystal(pt + Y * 1.401, 0.065, 0.173, COPPER);
        }
    }
    b.bx(p + Y * 2.977, vec3(4.5, 0.051, 0.932), 0., BLUE);
    for k in [-1., 1.] {
        let v = p + X * 1.74 * k + Y * 2.98;
        b.cone(v, 0.371, 0.293, 0.581, 12, BLUE);
        b.cone(v + Y * 0.584, 0.295, 0.411, 0.205, 12, BRONZE);
        b.drum(v + Y * 0.758, 0.419, 0.069, 12, COPPER);
        b.drum(v + Y * 0.826, 0.342, 0.013, 12, TAR);
        for j in 0..3 {
            b.ring(v + Y * (0.181 * j as f32 + 0.106), 0.365 - 0.024 * j as f32, 0.047, 0.05, 12, COPPER);
        }
    }
    // Inlaid strips follow the camber of the deck. Keep Tallis's passengers'
    // full walkable area between the cabin and the bow clear.
    let deck = |x: f32, z: f32| hull + vec3(x, 1.67 * (x / 9.7).powi(4) + 0.023, z * (1. - (x / 9.7).powi(2)).sqrt());
    for i in 0..14 {
        let x = 2.0 + i as f32 * 0.414;
        for s in [-1., 1.] {
            let a = deck(x, 1.62 * s);
            let d = deck(x + 0.414, 1.62 * s);
            b.beam(a, d, 0.037, BRONZE);
            b.beam(a + Z * 0.09 * s, d + Z * 0.09 * s, 0.021, COPPER);
            let peg = deck(x, 1.938 * s);
            b.drum(peg, 0.076, 0.075, 8, BLUE);
        }
        if i % 2 == 1 {
            b.beam(deck(x, -1.83), deck(x, 1.83), 0.012, TAR);
        }
    }
    let prow = deck(8.352, 0.);
    b.cone(prow, 0.246, 0.123, 0.87, 10, TEAK);
    let hub = prow + Y * 0.977;
    b.arc(hub, Z, Y, 0.412, 0.503, 0.104, 0., TAU, 24, TEAK);
    b.arc(hub, Z, Y, 0.433, 0.463, 0.125, 0., TAU, 24, COPPER);
    b.crystal(hub, 0.183, 0.345, COPPER);
    for j in 0..8 {
        let a = circle(j, 8);
        let v = Z * a.cos() + Y * a.sin();
        b.beam(hub, hub + v * 0.671, 0.067, TAR);
        b.beam(hub + v * 0.551, hub + v * 0.634, 0.084, COPPER);
    }
    let flag = hull - X * 8.214;
    b.beam(flag + Y * 4.31, flag + Y * 4.31 + Z * 1.001, 0.061, COPPER);
    b.panel(flag + Y * 3.412 + Z * 0.468, -Z * 0.492, Y * 0.881, ink(PENNANT), 1., 1.);
}
