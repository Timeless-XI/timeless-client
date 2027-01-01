//! Two older pieces of the instrument, visible below the parapet and across
//! the opposite reach of the sky. No duplicate entry or walkable collision.
use super::{islands::OBS, mesh::*, remains::shard};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const ASH: u32 = 0x016a717b;
const IVORY: u32 = 0x02bebeb6;
const BASALT: u32 = 0x043a4756;
const GOLD: u32 = 0x03c1a363;
const WEATHERED: u32 = 0x03678381;
const STAR: u32 = 0x12a4e1ff;

fn meridian(b: &mut Builder) {
    let a = circle(4, 12) - 0.068;
    let face = -rad(a + 0.391);
    let x = face.cross(Y);
    let p = OBS + rad(a) * 104.28 - Y * 3.97;
    let mut rng = Rng(15188);
    // Detached, pitched stone slabs. The lost stair returns to the foot
    // of an instrument which repeats the twelve divisions of the hall.
    for j in 0..27 {
        let f = (j as f32 - 13.) / 13.;
        let width = rng.range(2.6, 3.9);
        let y = -2.419 * f * f;
        let point = p + x * f * 15.61 + Y * y + face * (1.87 * f * f + f);
        if matches!(j, 2 | 4 | 23 | 24) {
            continue;
        }
        let c = tint(IVORY, rng.range(0.51, 0.794));
        b.box_axes(point - Y * 0.691, x * 0.599, Y * 0.648, face * width, c);
        b.box_axes(point - Y * 1.63, x * 0.566, Y * 0.362, face * (width - 0.229), BASALT);
        let lip = point + face * (width + 0.071);
        b.beam(lip - x * 0.609 - Y * 0.317, lip + x * 0.609 - Y * 0.317, 0.149, GOLD);
        for k in 0..3 {
            let v = point + face * rng.range(-1.803, 1.232) - Y * 2.851;
            let radius = rng.range(0.89, 1.98) * (1.73 - 0.814 * f.abs());
            shard(b, v, radius, 2146 + j * 7 + k);
        }
    }
    for j in 0..23 {
        if matches!(j, 5 | 14 | 18 | 19 | 21) {
            continue;
        }
        let t = j as f32;
        let step = p + face * (3.236 + 1.567 * t) - Y * (0.678 * t + 0.019 * t * t) - x * (0.0411 * t * t + 0.469 * t);
        let tipped = x - Y * (0.008 * t) + face * 0.021 * t;
        b.box_axes(
            step,
            tipped * (3.27 - 0.033 * t),
            Y * 0.272,
            face * 0.697,
            if j % 5 == 0 { WEATHERED } else { ASH },
        );
        b.beam(
            step + face * 0.664 + Y * 0.293 - tipped * 2.971,
            step + face * 0.664 + Y * 0.293 + tipped * 2.971,
            0.107,
            IVORY,
        );
    }
    let y = (Y + 0.291 * x - face * 0.137).normalize();
    let axis = y.cross(face).normalize();
    let z = axis.cross(y).normalize();
    let centre = p + Y * 12.86;
    for j in 0..48 {
        if matches!(j,3..=6|16|27..=30|41..=42) {
            continue;
        }
        let q = circle(j, 48);
        let n = y * q.cos() + axis * q.sin();
        let step = if j == 1 || j == 7 || j == 32 { 1.11 } else { 0. };
        let root = centre + n * step + z * step;
        let c = tint(ASH, rng.range(0.689, 1.271));
        b.arc(root, axis, y, 11.176, 12.641, 1.512, q, 0.129, 3, c);
        b.arc(root + z * 0.773, axis, y, 12.356, 12.891, 0.208, q, 0.13, 3, IVORY);
        b.arc(root + z * 0.793, axis, y, 11.364, 11.489, 0.216, q, 0.131, 3, GOLD);
        b.arc(root + z * 0.812, axis, y, 10.703, 10.911, 0.116, q, 0.131, 3, WEATHERED);
        if j % 3 == 0 {
            b.pin(root + z * 0.768 + n * 11.964, z * 0.212, 0.183, 0x125ca2bc);
        }
        let long = j % 4 == 0;
        b.beam(root + n * 11.336, root + n * if long { 9.941 } else { 10.463 }, if long { 0.196 } else { 0.109 }, GOLD);
    }
    for s in [-1., 1.] {
        let foot = p + s * x * 10.003;
        let h = if s > 0. { 12.918 } else { 6.126 };
        b.box_axes(foot + Y * (h * 0.5), x * 1.248, Y * (h * 0.5), face * 1.173, ASH);
        for t in [0.69, 1.341, h - 0.91, h] {
            b.box_axes(foot + Y * t, x * 1.484, Y * 0.236, face * 1.443, IVORY);
            b.box_axes(foot + Y * (t + 0.351), x * 1.598, Y * 0.114, face * 1.517, GOLD);
        }
        b.beam(foot + Y * 0.661 + face * 1.179, foot + Y * (h - 0.71) + face * 1.179, 0.48, BASALT);
    }
    // The hour hand is still on the arbor. Two smaller bearing planets
    // have been lost, leaving only the arms and the pale pin at the hub.
    let origin = centre + z * 1.198;
    b.beam(origin - y * 12.11, origin + y * 9.591 + x * 0.481, 0.181, WEATHERED);
    b.beam(origin - axis * 10.741, origin + axis * 11.614, 0.158, WEATHERED);
    for r in [1.374, 4.656, 7.275] {
        b.arc(origin, axis, y, r - 0.168, r, 0.191, 0., if r > 7. { 5.611 } else { TAU }, 48, GOLD);
    }
    let hand = axis * 0.817 + y * 0.574;
    b.beam(origin - hand * 4.66 + z * 0.148, origin + hand * 8.641 + z * 0.148, 0.344, IVORY);
    b.pin(origin, z * 0.346, 0.96, GOLD);
    b.pin(origin + z * 0.348, z * 0.162, 0.533, STAR);
    for i in 0..33 {
        let trail = p + face * rng.range(-11., 14.) + x * rng.range(-26., 22.) + Y * rng.range(-10., 4.2);
        shard(b, trail, rng.range(0.187, 1.278), 5461 + i);
    }
}

fn choir(b: &mut Builder) {
    let a = circle(8, 12) + 0.082;
    let d = rad(a);
    let p = OBS + d * 133.2 - Y * 0.391;
    let x = Y.cross(d);
    let mut rng = Rng(4331);
    for j in 0..10 {
        let t = j as f32 - 5.;
        let step = x * (6.13 * t) + d * (0.34 * t * t);
        let q = p + step + Y * (1.452 * t);
        if j == 3 || j == 8 {
            continue;
        }
        b.box_axes(q, x * 3.171, Y * 0.843, d * 2.764, ASH);
        for k in 0..4 {
            let slot = q + x * rng.range(-2.29, 2.93) + d * rng.range(-1.687, 1.811);
            shard(b, slot - Y * 2.227, rng.range(1.274, 3.618), 6037 + j * 5 + k);
        }
        let h = if j == 2 || j == 7 { 5.61 } else { 10.79 };
        b.box_axes(q + Y * h * 0.5, x * 0.67, Y * h * 0.5, d * 0.797, ASH);
        for r in [1.419, h - 1.113, h] {
            b.box_axes(q + Y * r, x * 0.998, Y * 0.321, d * 1.058, IVORY);
        }
        if j == 2 || j == 7 {
            continue;
        }
        let centre = q + x * 3.061 + Y * 10.731;
        let span = if j == 1 || j == 6 || j == 9 { 1.03 } else { PI };
        let tilt = (x + Y * 0.221 + d * (0.112 * t + 0.048)).normalize();
        b.arc(centre, tilt, Y, 2.37, 3.397, 1.342, -PI * 0.5, span, 16, ASH);
        b.arc(centre - d * 0.681, tilt, Y, 2.317, 2.521, 0.188, -PI * 0.5, span, 16, IVORY);
        b.arc(centre - d * 0.719, tilt, Y, 3.224, 3.611, 0.391, -PI * 0.5, span, 16, GOLD);
        if j == 4 || j == 5 {
            b.beam(centre + Y * 3.321, centre + Y * 0.417, 0.071, WEATHERED);
            b.crystal(centre - Y * 0.643, 0.284, 1.291, STAR);
        }
    }
}
pub fn build(b: &mut Builder) {
    meridian(b);
    choir(b);
}
