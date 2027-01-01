//! A shallow silver lotus catches the light of the crystal. The six
//! bronze spouts feed the wider bowl. Their splash centres are aligned
//! with the ring waves in the water shader.
use super::{atelier::*, mesh::*, ornament::*};
use glam::Vec3;
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const AZURE: u32 = 0x0447647c;
const SILVER: u32 = 0xf3c9dbdc;
const GILT: u32 = 0x03c3934a;

fn petal(b: &mut Builder, p: Vec3, a: f32) {
    let f = rad(a);
    let x = Y.cross(f);
    let curve = |t: f32, v: f32| {
        let radius = 0.676 + t * 0.97;
        let span = 0.444 * (PI * t * 0.88 + 0.273).sin().max(0.044);
        let lip = 0.916 + 0.79 * t + 0.171 * t * t;
        let depth = 0.138 * (1. - v.abs()) * (PI * t).sin();
        p + f * (radius + depth) + x * (v * span) + Y * (lip - 0.118 * v * v)
    };
    for k in [-1., 1.] {
        for j in 0..11 {
            let t = j as f32 / 11.;
            let v = t + 1. / 11.;
            b.beam(curve(t, k), curve(v, k), 0.045, TRIM);
            for l in 0..3 {
                let s = l as f32 / 3. * k;
                let u = (l + 1) as f32 / 3. * k;
                let c = if l == 0 { PALE } else { if l == 2 { GILT } else { SILVER } };
                let edge = (curve(t, u) - curve(t, s)) * k;
                let axis = curve(v, s) - curve(t, s);
                let n = edge.cross(axis).normalize_or(f);
                b.poly(&[curve(t, s), curve(t, u), curve(v, u), curve(v, s)], n, c);
            }
        }
    }
    let tip = curve(1., 0.);
    b.crystal(tip - Y * 0.137, 0.069, 0.223, GLASS);
    b.beam(p + f * 1.429 + Y * 1.452, tip - Y * 0.025, 0.085, TRIM);
}
fn jet(b: &mut Builder, p: Vec3, a: f32, rng: &mut Rng) {
    let f = rad(a);
    let x = Y.cross(f);
    let q = p + f * 1.641 + Y * 1.716;
    let at = |t: f32, u: f32| {
        let flute = (t * 8.3 + u * 13.39).sin();
        let taper = 0.146 - 0.071 * t + 0.034 * t * t;
        let groove = flute * (0.006 + 0.031 * t) * t;
        q + f * (0.508 * t + groove) + x * (u * taper) - Y * 1.209 * t * t + Y * (0.01 * (1. - u * u))
    };
    let lip = p + f * 1.531 + Y * 1.595;
    b.box_axes(lip, x * 0.203, Y * 0.054, f * 0.209, TRIM);
    // Let the water in the inner cup run into the neck of each spout.
    for k in [-1., 1.] {
        let r = lip + x * k * 0.173;
        b.box_axes(r + Y * 0.064, x * 0.036, Y * 0.097, f * 0.197, AZURE);
        b.beam(r + Y * 0.163 - f * 0.197, r + Y * 0.163 + f * 0.188, 0.037, HONEY);
        let jaw = r + f * 0.179;
        b.arc(jaw + Y * 0.079, x, Y, 0.041, 0.061, 0.026, 0., 2. * PI, 14, GILT);
        b.crystal(jaw + f * 0.035 + Y * 0.047, 0.027, 0.071, SILVER);
        b.beam(r - Y * 0.017 + f * 0.192, r - Y * 0.219 - f * 0.072, 0.049, TRIM);
        b.beam(r + f * 0.137 - Y * 0.023, r + f * 0.162 + Y * 0.184, 0.027, GILT);
    }
    for j in 0..10 {
        let u = j as f32 / 5. - 1.;
        let v = u + 0.2;
        let feed = |x0: f32| p + f * 1.209 + x * (0.157 * x0) + Y * 1.661;
        b.mapped(&[feed(u), feed(v), at(0., v), at(0., u)], Y, FALL, &[[u, -0.32], [v, -0.32], [v, 0.], [u, 0.]]);
        for i in 0..22 {
            let st = |k: usize, x0: f32| {
                let q = k as f32 / 22.;
                let norm =
                    (f * (q * 2.418) + Y * 0.507 + x * (x0 * 0.141 - 0.041 * (x0 * 8.13 + q * 3.15).sin())).normalize();
                (at(q, x0), norm, [x0, q])
            };
            let strip = [st(i, u), st(i, v), st(i + 1, v), st(i + 1, u)];
            b.smooth(&strip.map(|a| a.0), &strip.map(|a| a.1), FALL, &strip.map(|a| a.2));
        }
    }
    for _ in 0..24 {
        let grain = rng.range(0.003, 0.0116);
        let origin = p + f * rng.range(2.059, 2.16) + Y * 0.555 + x * rng.range(-0.107, 0.107);
        let seed = [rng.next(), rng.range(0.096, 0.286)];
        b.mapped(
            &[origin - Y * grain, origin + x * grain, origin + Y * grain * 1.37, origin - x * grain],
            f,
            0xf8cfe9ed,
            &[seed; 4],
        );
    }
}
pub fn trim(b: &mut Builder, p: Vec3) {
    let mut rng = Rng(73333);
    for (h, r, w, t, c) in [
        (0.214, 3.084, 0.111, 0.06, TRIM),
        (0.436, 3.076, 0.071, 0.046, TRIM),
        (0.537, 3.149, 0.041, 0.069, AZURE),
        (0.578, 3.153, 0.056, 0.027, GILT),
        (0.717, 3.137, 0.044, 0.052, TRIM),
        (0.698, 2.801, 0.052, 0.023, SILVER),
        (0.578, 0.853, 0.073, 0.09, AZURE),
        (0.646, 0.816, 0.061, 0.078, GILT),
        (1.046, 0.791, 0.099, 0.087, TRIM),
        (1.122, 0.823, 0.15, 0.058, SILVER),
        (1.429, 1.533, 0.062, 0.047, TRIM),
        (1.483, 1.576, 0.066, 0.024, SILVER),
        (1.563, 1.614, 0.049, 0.152, AZURE),
        (1.643, 1.625, 0.043, 0.039, TRIM),
    ] {
        b.ring(p + Y * h, r, w, t, 72, c);
    }
    b.frieze(p + Y * 0.657, 0.762, 0.386, 36, paint(41), 12.);
    b.frieze(p + Y * 1.503, 1.644, 0.118, 72, BRAID, 36.);
    b.border(p + Y * 1.685, 1.324, 0.266, 72, paint(41), 36.);
    b.ring(p + Y * 1.687, 1.316, 0.038, 0.037, 72, SILVER);
    for i in 0..6 {
        let a = circle(i, 6);
        petal(b, p, a);
        jet(b, p, a + PI / 6., &mut rng);
    }
    for i in 0..12 {
        let a = circle(i, 12);
        let f = rad(a);
        let x = Y.cross(f);
        let foot = p + f * 3.047;
        b.box_axes(foot + Y * 0.366, x * 0.091, Y * 0.19, f * 0.109, SLATE);
        b.box_axes(foot + f * 0.117 + Y * 0.347, (x + Y) * 0.069, (Y - x) * 0.069, f * 0.03, GILT);
        b.box_axes(foot + f * 0.151 + Y * 0.347, (x + Y) * 0.04, (Y - x) * 0.04, f * 0.017, GLASS);
        let q = p + f * 3.334 + Y * 0.018;
        for k in [-1., 1.] {
            b.poly(
                &[q, q + f * 0.631 + x * k * 0.137, q + f * 0.987, q + f * 0.477],
                Y,
                if k < 0. { TRIM } else { AZURE },
            );
        }
    }
    // An alternating dark and pale sunburst supports the centre of the
    // spring. When chosen as home, the water reflects a point of blue light.
    b.band(p + Y * 0.023, 4.343, 0.031, 108, GILT);
    b.border(p + Y * 0.024, 4.381, 0.202, 108, INLAY, 72.);
    b.band(p + Y * 0.023, 4.586, 0.052, 108, SLATE);
}
