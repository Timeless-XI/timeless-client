//! Floor chart for the Twelve Sands. The brightest star in each route
//! catches the visitor's light. Nothing here awards or simulates mastery.
use super::{islands::OBS, mesh::*};
use glam::Vec3;
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const SILVER: u32 = 0xf3a1b6d1;
const NIGHT: u32 = 0x04102049;
const ETCH: u32 = 0xf9afb4a7;
const PIN: u32 = 0xf9a0daf5;
const ROOT: u32 = 0xf9f3cb7a;

// Follow the sequence in town::SANDS. Each polyline begins at the gold pin.
pub(super) const CHART: [&[(i8, i8)]; 12] = [
    &[(0, 6), (-3, 1), (-6, 4), (-4, -4), (4, -4), (6, 4), (3, 1), (0, 6)], // crown
    &[(0, 7), (4, 0), (0, -7), (-4, 0), (0, 7), (0, -7)],                   // ancient obelisk
    &[(-1, 1), (0, 4), (4, 5), (5, 1), (2, -2), (-1, 1), (-4, 1), (-6, -3), (-3, -5), (1, -4), (2, -2)], // links
    &[(0, 7), (1, 3), (5, 0), (4, -2), (6, -5), (-6, -5), (-4, -2), (-5, 0), (-1, 3), (0, 7)], // dome
    &[(5, 5), (-1, 3), (-4, -2), (-1, -4), (4, 1), (5, 5), (-6, -5)],       // relic
    &[(0, 6), (-4, 3), (-5, -4), (-2, -4), (-2, 2), (2, 2), (2, -4), (5, -4), (4, 3), (0, 6)], // threshold
    &[(2, 6), (-4, 4), (-6, -1), (-3, -5), (3, -5), (6, -1), (0, -2), (-2, 2), (2, 6)], // dream
    &[(0, 7), (-2, 1), (-7, 0), (-2, -2), (0, -7), (2, -2), (7, 0), (2, 1), (0, 7)], // heavens
    &[(-5, 5), (3, 5), (6, 2), (1, 2), (1, -6), (-1, -6), (-1, 2), (-5, 2), (-5, 5)], // hammer
    &[(6, 0), (1, 3), (-3, 1), (-6, -3), (-6, 3), (-3, -1), (1, -3), (6, 0)], // fish
    &[(0, 5), (-5, 0), (-7, -3), (-2, -3), (0, 5), (2, -3), (7, -3), (5, 0), (0, 5)], // chart
    &[(0, 0), (-3, -3), (-6, 0), (-5, 3), (-2, 3), (0, 0), (3, -3), (6, 0), (5, 3), (2, 3), (0, 0)], // bond
];
fn gem(b: &mut Builder, p: Vec3, r: f32, c: u32) {
    for i in 0..4 {
        let d = rad(circle(i, 4));
        let side = Y.cross(d) * r * 0.263;
        b.poly(&[p, p + d * r * 0.326 - side, p + d * r, p + d * r * 0.326 + side], Y, c);
    }
}
pub fn inlay(b: &mut Builder, i: usize) {
    let angle = circle(i, 12) + PI / 12.;
    let f = rad(angle);
    let x = Y.cross(f);
    let centre = OBS + f * 8.929 + Y * 0.043;
    let sphere = OBS + f * 11.6;
    b.drum(centre, 0.758, 0.008, 48, NIGHT);
    for (r, w, c) in [(0.745, 0.027, SILVER), (0.701, 0.015, ETCH), (0.661, 0.008, ETCH)] {
        b.band(centre + Y * 0.011, r, w, 48, c);
    }
    for j in 0..24 {
        let d = rad(angle + circle(j, 24));
        let u = Y.cross(d);
        let q = centre + d * 0.713 + Y * 0.014;
        let h = if j % 6 == 0 { 0.098 } else { 0.023 };
        b.poly(&[q - u * 0.016, q - d * h, q + u * 0.016, q + d * h], Y, if j % 6 == 0 { PIN } else { ETCH });
    }
    let steps = CHART[i];
    let point = |(a, z): (i8, i8)| centre + (x * a as f32 + f * z as f32) * 0.081 + Y * 0.016;
    for pair in steps.windows(2) {
        let (p, q) = (point(pair[0]), point(pair[1]));
        let d = Y.cross(q - p).normalize() * 0.009;
        b.poly(&[p - d, p + d, q + d, q - d], Y, ETCH);
    }
    for (j, &coords) in steps.iter().enumerate() {
        if steps[..j].contains(&coords) {
            continue;
        }
        let p = point(coords) + Y * 0.003;
        let r = if j == 0 { 0.109 } else { 0.069 };
        let c = if j == 0 { ROOT } else { PIN };
        gem(b, p, r, c);
        b.drum(p, r * 0.319, 0.001, 8, c);
    }
    let v = OBS + f * 4.16;
    for a in [-1., 1.] {
        for j in 0..30 {
            let line = |h: f32| {
                let t = h / 30.;
                let spread = 0.683 * (PI * t).sin() * (1. - t * 0.613);
                v.lerp(centre - f * 0.81, t) + x * a * (0.051 + spread) + Y * (0.027 - 0.006 * t)
            };
            let p = line(j as f32);
            let q = line(j as f32 + 1.);
            b.poly(&[p, q, q + x * 0.027, p + x * 0.027], Y, ETCH);
        }
    }
    for j in 0..7 {
        let t = j as f32 / 7.;
        gem(b, v + Y * 0.037 + f * (0.301 + 3.37 * t), if j == 3 { 0.093 } else { 0.047 }, ETCH);
    }
    // The base catches the same colour as its constellation.
    for j in 0..12 {
        let a = circle(j, 12) + angle;
        let d = rad(a);
        let h = Y.cross(d);
        let q = sphere + d * 0.556 + Y * 0.482;
        let y = Y - d * 0.348;
        b.box_axes(q, (y * 0.134 - h * 0.054) * 0.56, (y * 0.134 + h * 0.054) * 0.56, d * 0.017, SILVER);
        b.poly(
            &[
                q - y * 0.096 + d * 0.021,
                q - h * 0.038 + d * 0.021,
                q + y * 0.096 + d * 0.021,
                q + h * 0.038 + d * 0.021,
            ],
            d,
            PIN,
        );
    }
}

// The gilded line is drawn from the same profile as the great glass.
// The tiny blue star is a cut engraving, not another device.
pub fn seal(b: &mut Builder, p: Vec3, n: Vec3, right: Vec3, up: Vec3, h: f32) {
    let scale = h / 88.5;
    let gilt = 0x03e4bf72;
    for sign in [-1., 1.] {
        let y = up * sign;
        for (r, v) in [(54., 80.), (46., 84.5), (32., 88.5)] {
            let q = p + y * (v * scale);
            b.beam(q - right * r * scale, q + right * r * scale, h * 0.051, gilt);
        }
        for hand in [-1., 1.] {
            let at = |i: usize| {
                let (r, v) = super::everglass::profile(i as f32 / 14.);
                p + (right * hand * r + y * v) * scale
            };
            for j in 0..14 {
                b.beam(at(j), at(j + 1), 0.042 * h, 0xf3e6f7ff);
            }
        }
    }
    let tip = p + up * h * 0.552 + n * 0.006;
    let twinkle = 0x15a3e7fb;
    b.beam(tip - up * h * 0.32, tip + up * h * 0.173, h * 0.034, twinkle);
    for k in [-1., 1.] {
        b.beam(
            tip - right * h * 0.17 - up * h * 0.11 * k,
            tip + right * h * 0.17 + up * h * 0.11 * k,
            h * 0.041,
            twinkle,
        );
    }
    let pin = p - up * h * 0.713 + n * 0.004;
    b.poly(&[pin - right * h * 0.261, pin + up * h * 0.191, pin + right * h * 0.261], n, 0xf3bce1f1);
}
pub fn cartouche(b: &mut Builder, p: Vec3, d: Vec3, s: f32, i: usize) {
    let x = Y.cross(d);
    let at = |(a, z): (i8, i8)| p + (x * a as f32 + d * z as f32) * 0.081 * s;
    let nodes = CHART[i];
    for pair in nodes.windows(2) {
        b.beam(at(pair[0]), at(pair[1]), 0.024 * s, 0x03d5b470);
    }
    for (j, &v) in nodes.iter().enumerate() {
        if !nodes[..j].contains(&v) {
            gem(
                b,
                at(v) + Y * 0.008,
                s * if j == 0 { 0.119 } else { 0.071 },
                if j == 0 { 0x11ffcc81 } else { 0xf3c5e4ed },
            );
        }
    }
}
