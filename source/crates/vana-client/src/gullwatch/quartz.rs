//! Silver and blue quartz on the Observatory's twelve bearings. Each
//! stone is a pair of slightly offset pyramids, with a clear outer rim
//! and a separately lit cut near its core. Two smaller stones frame the way home.
use super::{atelier::*, islands::OBS, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const SILVER: u32 = 0xf3cadaed;
const STEEL: u32 = 0xf36b8ab2;
const DARK: u32 = 0x04172943;
const PIN: u32 = 0x159bdef9;
const GILT: u32 = 0xf3ffe2a3;
pub const CROSSING: Vec3 = vec3(0., 0., -617.);
pub fn socket(i: usize) -> (Vec3, f32, f32) {
    if i < 12 {
        (OBS + rad(circle(i, 12) + PI / 12.) * 16.37 + Y * 10.526, 0.527, 3.773)
    } else {
        (CROSSING + Vec3::X * (if i == 12 { -2.81 } else { 2.81 }) + Y * 0.468, 0.424, 3.193)
    }
}
pub fn shard(b: &mut Builder, i: usize) {
    let (p, r, h) = socket(i);
    let s = p + Y * (h * 0.577);
    let outline = |j: usize, y: f32| {
        let shift = if j % 2 == 0 { 0.018 } else { -0.018 };
        let a = circle(j, 8) + i as f32 * 0.18 + (y - 0.55) * 0.271;
        p + Y * h * (y + shift) + rad(a) * r * (1.0 - 0.82 * (y - 0.5).abs())
    };
    for j in 0..8 {
        let v = outline(j, 0.445);
        let w = outline(j + 1, 0.445);
        let d = outline(j, 0.645);
        let e = outline(j + 1, 0.645);
        let crown = p + Y * h;
        let facet = |b: &mut Builder, pts: [Vec3; 3], uv: [[f32; 2]; 3]| {
            let mut n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or(Y);
            if n.dot((pts[0] + pts[1] + pts[2]) / 3. - s) < 0. {
                n = -n;
            }
            b.mapped(&pts, n, GLASS, &uv);
        };
        facet(b, [p, v, w], [[0.5, 0.], [0., 0.445], [1., 0.445]]);
        facet(b, [v, w, e], [[0., 0.445], [1., 0.445], [1., 0.645]]);
        facet(b, [v, e, d], [[0., 0.445], [1., 0.645], [0., 0.645]]);
        facet(b, [d, e, crown], [[0., 0.645], [1., 0.645], [0.5, 1.]]);
    }
    // Each lance rests between two halves of a silver calyx. Follow the
    // convex hull for the first third so the light remains exposed.
    for j in 0..4 {
        let a = circle(j, 4) + PI / 4.;
        let d = rad(a);
        let x = Y.cross(d);
        let bowl = |t: f32| p + d * (r * (0.54 + 0.73 * t.sin())) + Y * (h * (t * 0.394 - 0.03));
        for k in 0..8 {
            let (v, w) = (k as f32 / 8., (k + 1) as f32 / 8.);
            let width = |s: f32| r * (0.132 * (s * PI).sin() + 0.028);
            let a = bowl(v);
            let z = bowl(w);
            b.poly(&[a - x * width(v), a + x * width(v), z + x * width(w), z - x * width(w)], d, STEEL);
            b.beam(a + d * 0.017, z + d * 0.017, 0.022, SILVER);
        }
        b.crystal(bowl(1.) - Y * 0.031, 0.042, 0.167, PIN);
    }
    b.ring(p + Y * 0.103, r * 0.729, 0.104, 0.081, 24, SILVER);
    b.ring(p + Y * 0.211, r * 0.926, 0.066, 0.033, 24, GILT);
}
pub fn threshold(b: &mut Builder) {
    for (i, k) in [-1., 1.].into_iter().enumerate() {
        let q = CROSSING + Vec3::X * k * 2.81;
        b.block(q, 0.579, 4.);
        b.cone(q, 0.57, 0.392, 0.43, 8, DARK);
        b.frieze(q + Y * 0.04, 0.569, 0.156, 24, paint(41), 16.);
        b.ring(q + Y * 0.212, 0.557, 0.047, 0.051, 32, SILVER);
        b.ring(q + Y * 0.391, 0.449, 0.114, 0.062, 24, STEEL);
        shard(b, 12 + i);
        for j in 0..2 {
            let o = q + Y * (1.16 + j as f32 * 0.316);
            let a = 0.412 * k * (if j == 1 { 1. } else { -1. });
            let x = Vec3::X * a.cos() + Y * a.sin();
            b.arc(o, x, Vec3::Z, 0.516, 0.545, 0.044, 0., 2. * PI, 40, SILVER);
            for n in 0..8 {
                let theta = circle(n, 8);
                b.crystal(o + (x * theta.cos() + Vec3::Z * theta.sin()) * 0.532 - Y * 0.041, 0.027, 0.08, GILT);
            }
        }
    }
    let p = CROSSING + Y * 0.023;
    b.drum(p, 1.861, 0.013, 72, DARK);
    b.border(p + Y * 0.017, 1.633, 0.356, 72, paint(41), 24.);
    b.border(p + Y * 0.019, 1.312, 0.196, 72, paint(40), 36.);
    for r in [1.206, 1.424, 1.851] {
        b.band(p + Y * 0.023, r, 0.038, 72, SILVER);
    }
    b.band(p + Y * 0.024, 1.049, 0.016, 72, PIN);
    // Twelve points face back towards the glass. The silver hourglass
    // within the inner ring is just below the soles of a passing guest.
    for j in 0..12 {
        let d = rad(circle(j, 12));
        let x = Y.cross(d);
        let q = p + Y * 0.029 + d * 1.112;
        b.poly(&[q - d * 0.074, q - x * 0.031, q + d * 0.087, q + x * 0.031], Y, GILT);
    }
    b.panel(p + Y * 0.033, -Vec3::X * 0.744, Vec3::Z * 0.711, paint(43), 1., 1.);
}
