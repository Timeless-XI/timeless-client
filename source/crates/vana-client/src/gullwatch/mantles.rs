//! Stitched sailcloth, the awning cleats and a little of the trade beneath.
use super::{atelier::*, mesh::*};
use glam::Vec3;
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const ECRU: u32 = 0x14e2cca1;
const EDGE: u32 = 0x14ceb274;
const GILT: u32 = 0x03d9954c;
const LACQUER: u32 = 0x0e693927;
const INK: u32 = 0x042a3239;
const BRONZE: u32 = 0x03875832;
const WOOD: u32 = 0x0eaa6d41;
const RIM: u32 = 0x0e89552f;
const CORD: u32 = 0x14aa7246;

pub(super) fn striped(b: &mut Builder, p: Vec3, f: Vec3, w: f32, c: u32, warm: bool) {
    let x = Y.cross(f);
    let root = |v: f32| p + Y * (2.74 + 0.74 * (PI * v).sin().powi(2)) + f * (v * 3.4 - 1.59);
    let tab = w / 9.;
    let pattern = if warm { CANOPY } else { BRAID };
    for j in 0..9 {
        let dye = if j % 2 == 0 { c } else { ECRU };
        let turn = if j % 2 == 0 { ECRU } else { c };
        let off = tab * (j as f32 - 4.5);
        let fade = 0.927 + 0.043 * (57.612 * j as f32 + p.z).sin();
        let cloth = tint(dye, fade);
        let shade = |u: f32, v: f32| {
            let t = (u * PI).sin();
            let l = (v * PI).cos();
            let sag = 0.028 * t * t * (0.541 + l * l) + 0.009 * (6. * PI * u + v * 4.21).sin() * t * l;
            root(v) + x * (off + tab * u) - Y * sag
        };
        let top = |i: usize, k: usize| {
            let u = i as f32 / 6.;
            let v = k as f32 / 24.;
            let width = shade(u + 0.003, v) - shade(u - 0.003, v);
            let fall = shade(u, v + 0.002) - shade(u, v - 0.002);
            let n = fall.cross(width).normalize_or(Y);
            (shade(u, v), n, [u * 0.053 + 0.087 * j as f32, v * 0.451])
        };
        for i in 0..6 {
            for k in 0..24 {
                let pts = [top(i, k), top(i, k + 1), top(i + 1, k + 1), top(i + 1, k)];
                b.smooth(&pts.map(|a| a.0), &pts.map(|a| a.1), cloth, &pts.map(|a| a.2));
            }
        }
        for k in 0..24 {
            let seam = |h: usize| shade(0., h as f32 / 24.) + Y * 0.001;
            b.beam(seam(k), seam(k + 1), 0.009, EDGE);
            if j == 0 || j == 8 {
                let side = |l: usize| shade(if j == 0 { 0. } else { 1. }, l as f32 / 24.) - Y * 0.024;
                b.beam(side(k), side(k + 1), 0.046, LACQUER);
            }
        }
        // The hem falls from the bowed cloth, with a second contrasting
        // cut edge and running stitches visible above the scallop.
        for side in [-1., 1.] {
            let v = 0.5 + side * 0.5;
            let lip = |u: f32, h: f32| {
                let lift = (u * PI).sin();
                let l = 0.196 + 0.114 * lift + 0.013 * lift * (5. * PI * u).sin();
                let swing = 0.016 * (u * PI * 3.).sin() + 0.011 * (u * PI * 6.).cos();
                shade(u, v) - Y * (h * l) + f * side * (swing * h + 0.023 * h * h)
            };
            for k in 0..12 {
                let u = k as f32 / 12.;
                let t = (k + 1) as f32 / 12.;
                let n = (lip(t, 1.) - lip(u, 1.)).cross(Y).normalize_or(f) * side;
                let a = lip(u, 0.);
                let d = lip(t, 0.);
                let lo = lip(u, 1.);
                let hi = lip(t, 1.);
                b.poly(&[a, d, hi, lo], n, cloth);
                b.poly(
                    &[lip(u, 0.916) + n * 0.003, lip(t, 0.916) + n * 0.003, hi + n * 0.004, lo + n * 0.004],
                    n,
                    turn,
                );
                b.beam(lo, hi, 0.009, EDGE);
                let at = a + n * 0.014 - Y * 0.081;
                let z = d + n * 0.014 - Y * 0.081;
                let o = Y * 0.054;
                b.mapped(&[at - o, z - o, z + o, at + o], n, pattern, &[[u, 1.], [t, 1.], [t, 0.], [u, 0.]]);
                let peg = at - o - Y * 0.016;
                b.beam(peg, peg + x * 0.013, 0.0034, EDGE);
            }
            let at = lip(0.5, 1.);
            b.pin(at, -Y * 0.051, 0.012, GILT);
            b.cone(at - Y * 0.03, 0.031, 0.013, 0.024, 8, BRONZE);
            b.drum(at - Y * 0.046, 0.026, 0.024, 8, GILT);
            for k in 0..6 {
                let u = rad(circle(k, 6));
                let e = at - Y * (0.105 + (k % 3) as f32 * 0.009) + u * 0.024 + side * f * 0.018;
                b.beam(at - Y * 0.039 + u * 0.012, e, 0.01, if k % 2 == 0 { turn } else { EDGE });
            }
        }
    }
    // Ebonised wood brackets, the pulley axle and lengths of tied cord.
    for side in [-1., 1.] {
        let shaft = p + x * (w * 0.5 - 0.19) * side;
        for end in [-1., 1.] {
            let foot = shaft + f * if end > 0. { 1.33 } else { -1.12 };
            let q = foot + Y * 2.648;
            b.beam(q - f * 0.06 * end - Y * 0.387, q - f * 0.611 * end + Y * 0.161, 0.066, LACQUER);
            b.pin(q - f * 0.367 * end, x * 0.247 * side, 0.124, BRONZE);
            b.pin(q - f * 0.367 * end + x * 0.23 * side, x * 0.036 * side, 0.073, INK);
            let nub = q - f * 0.367 * end + x * 0.277 * side;
            b.pin(nub, x * side * 0.021, 0.033, GILT);
            let cleat = foot + Y * 1.667 + x * 0.132 * side;
            b.beam(cleat - f * 0.117, cleat + f * 0.117, 0.043, BRONZE);
            for k in [-1., 1.] {
                let end = cleat + f * k * 0.123;
                b.pin(end, x * 0.039 * side, 0.031, GILT);
                b.beam(end, nub - Y * 0.092 - x * 0.066 * side + f * 0.031 * k, 0.012, CORD);
            }
            for j in 0..4 {
                b.ring(foot + Y * (1.582 + j as f32 * 0.023), 0.117, 0.02, 0.019, 14, CORD);
            }
        }
    }
}

fn tray(b: &mut Builder, p: Vec3, f: Vec3, w: f32, depth: f32) {
    let x = Y.cross(f);
    b.box_axes(p + Y * 0.028, x * w, Y * 0.027, f * depth, RIM);
    for k in 0..6 {
        let q = p + x * w * (2. * (k as f32 + 0.5) / 6. - 1.) + Y * 0.054;
        b.box_axes(q, x * w * 0.161, Y * 0.01, f * depth, tint(WOOD, 0.916 + k as f32 * 0.023));
    }
    for s in [-1., 1.] {
        b.box_axes(p + Y * 0.073 + f * depth * s, x * w, Y * 0.041, f * 0.011, WOOD);
        let side = p + Y * 0.074 + x * w * s;
        b.box_axes(side, x * 0.011, Y * 0.06, f * depth, RIM);
        b.box_axes(side + Y * 0.058, x * 0.013, Y * 0.009, f * depth, BRONZE);
        for k in [-1., 1.] {
            let end = p + f * (depth + 0.013) * k + x * s * (w - 0.019);
            b.box_axes(end + Y * 0.072, x * 0.023, Y * 0.059, f * 0.009, BRONZE);
            for h in [0.041, 0.096] {
                b.pin(end + Y * h, f * k * 0.019, 0.01, GILT);
            }
        }
    }
    b.box_axes(p + f * (depth + 0.024) + Y * 0.081, x * 0.138, Y * 0.044, f * 0.009, INK);
    for i in [-1., 1.] {
        b.pin(p + f * (depth + 0.033) + x * i * 0.108 + Y * 0.081, f * 0.011, 0.009, GILT);
    }
    b.pin(p + f * (depth + 0.033) + Y * 0.081, f * 0.007, 0.026, BRONZE);
    b.ring(p + Y * 0.062, 0.01, 0.008, 0.002, 8, WOOD);
}
pub(super) fn groceries(b: &mut Builder, p: Vec3, f: Vec3) {
    let x = Y.cross(f);
    for k in 0..3 {
        let at = p + x * ((k as f32 - 1.) * 0.783 + 0.109);
        tray(b, at, f, 0.348, 0.271);
        let top = at + Y * 0.066;
        if k == 0 {
            for j in 0..4 {
                let row = top + f * 0.153 * (j as f32 - 1.5) + Y * (if j % 2 == 0 { 0. } else { 0.004 });
                super::bakehouse::loaf(b, row, (x + f * 0.019 * (j as f32 - 1.5)).normalize(), 1.079, true, j);
            }
            for j in 0..2 {
                super::bakehouse::loaf(
                    b,
                    top + Y * 0.106 + f * 0.157 * (j as f32 - 0.5),
                    (x + f * 0.064).normalize(),
                    1.085,
                    true,
                    j + 2,
                );
            }
        } else if k == 1 {
            for j in 0..9 {
                let q = top + x * ((j % 3) as f32 - 1.) * 0.213 + f * ((j / 3) as f32 - 1.) * 0.172;
                super::bakehouse::loaf(b, q, (x + f * (0.125 * (j as f32 * 3.751).cos())).normalize(), 0.807, false, j);
            }
        } else {
            for j in 0..12 {
                let q = top + x * ((j % 4) as f32 - 1.5) * 0.156 + f * ((j / 4) as f32 - 1.) * 0.168;
                super::kiln::pear(b, q, 0.946, j + 2);
            }
        }
    }
}
