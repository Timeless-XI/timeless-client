//! The way back to Gullwatch. An old navigational quadrant, not a door.
//! Its two halves rise behind the quartz. A silver gull watches the level
//! of the sea on an azimuth rod. The threshold and approach are unchanged.
use super::{mesh::*, quartz::CROSSING};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const GILT: u32 = 0x03deb271;
const COPPER: u32 = 0x03896845;
const SKY: u32 = 0x0493aec3;
const EDGE: u32 = 0xf3cee3f3;
const BLUE: u32 = 0x041d3a57;
const OLD: u32 = 0x03476867;
const PIN: u32 = 0x128cd7e3;

fn wing(b: &mut Builder, p: Vec3, x: Vec3) {
    for j in 0..24 {
        let w = |t: f32| {
            let v = (t * PI).sin();
            let plume = (t * PI * 2.).sin();
            let a = p + x * (t * 0.531) + Y * (0.204 * v - 0.032 * plume + 0.064 * t);
            let mid = a + Y * (0.061 * v + 0.034 * (1. - t)) - Z * (0.047 * v + 0.023);
            let edge = a + Y * (0.083 * v + 0.076 * (1. - t)) - Z * (0.019 * v);
            (a, mid, edge)
        };
        let (a, c, d) = w(j as f32 / 24.);
        let (e, f, g) = w((j + 1) as f32 / 24.);
        b.poly(&[a, c, f, e], -Z, if j % 3 == 0 { SKY } else { 0xf3a4c8e6 });
        b.poly(&[c, d, g, f], -Z, EDGE);
        b.beam(d, g, 0.011, GILT);
    }
}
pub fn quadrant(b: &mut Builder) {
    let o = CROSSING + Z * 1.517 + Y * 2.336;
    for side in [-1., 1.] {
        let x = X * side;
        let foot = o + x * 2.746 - Y * 2.336;
        b.block(foot, 0.258, 2.518);
        for (h, r, t, l, c) in [
            (0., 0.304, 0.304, 0.146, OLD),
            (0.146, 0.297, 0.178, 0.26, BLUE),
            (0.403, 0.141, 0.111, 1.813, OLD),
            (2.21, 0.119, 0.164, 0.217, COPPER),
        ] {
            b.cone(foot + Y * h, r, t, l, 12, c);
        }
        for (h, r) in [(0.135, 0.312), (0.332, 0.219), (0.421, 0.15), (1.973, 0.142), (2.205, 0.136)] {
            b.ring(foot + Y * h, r, 0.05, 0.055, 12, GILT);
        }
        for k in [-1., 1.] {
            let start = foot - k * Z * 0.075;
            b.beam(start + Y * 0.301 + x * 0.119, start + Y * 2.306 + x * 0.08, 0.046, GILT);
        }
        b.mechanism(8, |b| {
            let curve = |u: f32, w: f32, z: f32| {
                let t = u * FRAC_PI_2;
                let r = 2.748 + w;
                o + x * (r * t.cos()) + Y * (r * t.sin() + 0.942 * u * u * u) - Z * z
            };
            for j in 0..48 {
                let t = j as f32 / 48.;
                let u = (j + 1) as f32 / 48.;
                for (w, z, size, c) in [
                    (0., 0., 0.126, BLUE),
                    (-0.064, 0.041, 0.043, GILT),
                    (0.071, 0.041, 0.046, COPPER),
                    (0.229, 0.03, 0.034, GILT),
                    (0.269, 0.006, 0.046, OLD),
                    (-0.273, 0.018, 0.037, GILT),
                ] {
                    b.beam(curve(t, w, z), curve(u, w, z), size, c);
                }
                let s = if j % 4 == 0 { 0.241 } else { 0.177 };
                b.beam(curve(t, 0.064, 0.04), curve(t, s, 0.04), 0.022, if j % 4 == 0 { EDGE } else { COPPER });
                let l = if j % 2 == 0 { -0.257 } else { -0.099 };
                b.beam(curve(t, l, 0.012), curve(u, -0.356 - l, 0.012), 0.016, COPPER);
                if j % 4 == 0 {
                    let socket = curve(t, 0., 0.059);
                    b.pin(socket, -Z * 0.041, 0.068, GILT);
                    b.pin(socket - Z * 0.039, -Z * 0.027, 0.047, if j % 12 == 0 { PIN } else { OLD });
                }
            }
        });
        let root = o + x * 2.748 - Z * 0.02;
        for (r, z, c) in [(0.237, 0.131, COPPER), (0.183, 0.152, GILT), (0.148, 0.17, BLUE), (0.074, 0.211, EDGE)] {
            b.pin(root, -Z * z, r, c);
        }
        // Openwork scroll returns towards the capital.
        let curl = |t: f32| {
            let a = t * TAU * 1.07;
            let r = 0.511 * (1. - t) + 0.033;
            root - x * 0.553 + x * (r * a.cos()) + Y * (r * a.sin() + 0.035) - Z * 0.032
        };
        for j in 0..32 {
            b.beam(curl(j as f32 / 32.), curl((j + 1) as f32 / 32.), 0.029, COPPER);
        }
        b.pin(curl(1.), -Z * 0.021, 0.068, GILT);
    }
    b.mechanism(8, |b| {
        let p = o + Y * 2.551;
        b.arc(p, X, Y, 0.596, 0.632, 0.044, 0., TAU, 48, GILT);
        b.arc(p, X, Y, 0.643, 0.691, 0.057, 0., TAU, 48, BLUE);
        b.arc(p, X, Y, 0.693, 0.719, 0.064, 0., TAU, 48, COPPER);
        for j in 0..24 {
            let a = circle(j, 24);
            let d = Y * a.cos() + X * a.sin();
            let e = Y * (-a.sin()) + X * a.cos();
            let q = p - Z * 0.046;
            b.poly(
                &[
                    q + d * 0.632 - e * 0.028,
                    q + d * 0.632 + e * 0.028,
                    q + d * (if j % 6 == 0 { 0.533 } else { 0.574 }),
                ],
                -Z,
                GILT,
            );
            if j % 3 == 0 {
                b.pin(q + d * 0.674, -Z * 0.031, 0.033, EDGE);
            }
        }
        for side in [-1., 1.] {
            wing(b, p - Y * 0.094 - Z * 0.024, X * side);
            b.beam(p + X * side * 0.483 + Y * 0.084, p + X * side * 0.636 + Y * 0.092, 0.02, COPPER);
            b.beam(p + Y * 0.621, p + X * side * 0.339 + Y * 0.902, 0.031, GILT);
        }
        let tip = p - Y * 0.113;
        b.crystal(tip - Y * 0.216 - Z * 0.046, 0.063, 0.263, PIN);
        b.beam(tip - Y * 0.202, p - Y * 0.745, 0.019, GILT);
        b.beam(p + Y * 0.617, p + Y * 1.321, 0.061, GILT);
        b.crystal(p + Y * 0.986, 0.132, 0.451, GILT);
        b.crystal(p - Y * 1.021, 0.077, 0.317, EDGE);
        b.pin(p + Y * 1.123, -Z * 0.105, 0.087, BLUE);
    });
}
