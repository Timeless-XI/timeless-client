//! Water leaves the bronze sockets on the spring wall, passes through the
//! gaps between the stones, and feeds two of the five existing falls.
use super::{islands::GREEN, mesh::*};
use glam::{Vec3, vec3};
const Y: Vec3 = Vec3::Y;
const GILT: u32 = 0x03bb8f57;
const GRATE: u32 = 0x04595343;
const STONEWARE: u32 = 0x019e9277;
const IRON: u32 = 0x043e4544;
const SALT: u32 = 0x02ccc1aa;
const VERDIGRIS: u32 = 0x03457564;
const BASE: f32 = 0.056;
const LENGTHS: usize = 9;
fn spline(t: f32, side: f32) -> Vec3 {
    let end = rad(0.82) * 19.029;
    let controls = [
        vec3(0.947, 0., 1.64),
        vec3(1.594, 0., 2.761),
        vec3(2.134, 0., 3.691),
        vec3(2.939, 0., 5.049),
        vec3(4.157, 0., 6.881),
        vec3(5.703, 0., 8.115),
        vec3(7.267, 0., 9.415),
        vec3(8.356, 0., 12.148),
        vec3(10.638, 0., 13.514),
        vec3(12.541, 0., 13.267),
        end,
        end + rad(0.82) * 1.23,
    ];
    let t = t.clamp(0., 1.);
    let u = t * LENGTHS as f32;
    let j = (u as usize).min(LENGTHS - 1);
    let a = controls[j];
    let b = controls[j + 1];
    let c = controls[j + 2];
    let d = controls[j + 3];
    let f = u - j as f32;
    let path = b + f * 0.5 * (c - a + f * (2. * a - 5. * b + 4. * c - d + f * (3. * (b - c) + d - a)));
    GREEN + path * vec3(side, 1., 1.) + Y * (BASE + 0.056 * (1. - t))
}
fn segment(t: f32, s: f32) -> (Vec3, Vec3, f32) {
    let p = spline(t, s);
    let d = (spline(t + 0.001, s) - spline(t - 0.001, s)).with_y(0.).normalize();
    let width = 0.212 + 0.047 * t + 0.164 * t * t + 1.113 * ((t - 0.863) / 0.137).clamp(0., 1.);
    (p, Y.cross(d), width)
}
fn outlet(b: &mut Builder, side: f32) {
    let angle = side * std::f32::consts::PI / 6.;
    let d = rad(angle);
    let x = Y.cross(d);
    let mouth = GREEN + d * 3.112 + Y * 0.42;
    b.bx(mouth - d * 0.064, vec3(0.707, 0.41, 0.231), angle, IRON);
    b.bx(mouth - d * 0.013, vec3(0.613, 0.349, 0.187), angle, GILT);
    b.bx(mouth + d * 0.069, vec3(0.471, 0.211, 0.072), angle, 0x04222e31);
    b.bx(mouth + d * 0.184 - Y * 0.051, vec3(0.601, 0.063, 0.339), angle, VERDIGRIS);
    for sign in [-1., 1.] {
        let wing = mouth + x * 0.26 * sign;
        b.bx(wing + d * 0.161, vec3(0.092, 0.167, 0.411), angle, SALT);
        b.pin(wing + d * 0.361, d * 0.041, 0.046, GILT);
    }
    let begin = mouth + d * 0.354;
    b.cascade(begin, d, 0.416, 0.323, 0.249, 0.026);
    for j in 0..21 {
        let seed = (j as f32 * 0.618034).fract();
        let q = mouth + d * (0.392 + seed * 0.232) + x * (-0.23 + 0.45 * (2.61 * seed).fract()) - Y * 0.301;
        let k = 0.014 + seed * 0.013;
        b.mapped(&[q - x * k, q + Y * k, q + x * k, q - Y * k], d, 0xf8bbe0e1, &[[seed, 0.157]; 4]);
    }
}

fn channel(b: &mut Builder, side: f32) {
    let n = 96;
    let mut rng = Rng(if side > 0. { 279432 } else { 376315 });
    let mut length = 0.;
    for j in 0..n {
        let t = j as f32 / n as f32;
        let u = (j + 1) as f32 / n as f32;
        let (p, x, r) = segment(t, side);
        let (q, z, w) = segment(u, side);
        let reach = q.distance(p);
        let a = length;
        let l = length + reach;
        length = l;
        // Use a normalised across coordinate and continuous travel in yalms
        // to curl the eddies with the masonry. Negative U reserves a rill.
        b.mapped(
            &[p - x * r, p + x * r, q + z * w, q - z * w],
            Y,
            WATER,
            &[[-91., a], [-89., a], [-89., l], [-91., l]],
        );
        for k in [-1., 1.] {
            let a = p + x * r * k;
            let b0 = q + z * w * k;
            let width = if t > 0.86 { 0.17 } else { 0.111 };
            let wall = x * k * width;
            let next = z * k * width;
            let lift = Y * 0.074;
            let y = if j % 4 == 0 { 0.716 } else { 0.916 + 0.16 * rng.next() };
            let c = if j % 4 == 0 { VERDIGRIS } else { tint(STONEWARE, y) };
            b.poly(&[a + lift, a + wall + lift, b0 + next + lift, b0 + lift], Y, c);
            b.poly(&[a - Y * 0.013, a + lift, b0 + lift, b0 - Y * 0.013], -x * k, IRON);
            b.poly(&[a + wall - Y * 0.151, a + wall + lift, b0 + next + lift, b0 + next - Y * 0.151], x * k, c);
            let a = a + lift;
            let b0 = b0 + lift;
            b.poly(
                &[a + Y * 0.004, a + wall * 0.153 + Y * 0.004, b0 + next * 0.153 + Y * 0.004, b0 + Y * 0.004],
                Y,
                GILT,
            );
            if j % 4 == 0 {
                let at = (a + b0) * 0.5 + (wall + next) * 0.243;
                b.pin(at, Y * 0.021, 0.031, GILT);
            }
        }
    }
    // Two latticed crossovers in each lane. Flush with the crest.
    for centre in [0.324, 0.582] {
        let (p, x, w) = segment(centre, side);
        let d = x.cross(Y);
        let width = w + 0.164;
        let ang = d.x.atan2(d.z);
        for k in [-1., 1.] {
            let end = p + d * k * 0.513 + Y * 0.074;
            b.box_axes(end, x * width, Y * 0.038, d * 0.047, IRON);
            let m = p + x * k * (width - 0.096) + Y * 0.09;
            b.box_axes(m, d * 0.512, Y * 0.031, x * 0.047, IRON);
            b.box_axes(m + Y * 0.033, d * 0.478, Y * 0.013, x * 0.028, GILT);
            b.bx(m + x * k * 0.121 - Y * 0.119, vec3(0.197, 0.208, 1.136), ang, STONEWARE);
            b.bx(m + x * k * 0.127 - Y * 0.061, vec3(0.18, 0.124, 1.19), ang, SALT);
        }
        for j in 0..10 {
            let s = j as f32 * 0.102 - 0.459;
            let pos = p + d * s + Y * 0.068;
            b.box_axes(pos, x * (width - 0.056), d * 0.026, Y * 0.016, VERDIGRIS);
            if j % 3 == 0 {
                b.box_axes(pos + Y * 0.017, x * (width - 0.092), d * 0.012, Y * 0.004, GILT);
            }
        }
        b.box_axes(p + Y * 0.073, d * 0.491, x * 0.031, Y * 0.019, GRATE);
    }
    // Reeds and wild ginger on the wet side of the wall, away from boots.
    for j in 0..11 {
        let t = 0.642 + j as f32 * 0.0261;
        let (p, x, r) = segment(t, side);
        let at = p + x * (r + 0.249) * side - Y * 0.092;
        if j % 4 == 1 {
            continue;
        }
        for k in 0..7 {
            let v = rad(rng.angle());
            let width = rng.range(0.048, 0.129);
            let stem = Y * rng.range(0.163, 0.584) + v * rng.range(0.087, 0.307);
            let l = at + v * 0.137;
            let w = Y.cross(v) * width;
            let top = l + stem * 0.845 + v * 0.148;
            let mid = l + stem * 0.678;
            let leaf = tint(if k % 2 == 0 { 0x084f7632 } else { 0x08608b3a }, rng.range(0.8, 1.27));
            for k in [-1., 1.] {
                let dir = Y.cross(stem).normalize() * k;
                b.poly(&[l, mid + dir * width, top, mid + Y * 0.042], (Y + dir * 0.41).normalize(), leaf);
            }
            if j % 3 == 0 && k % 4 == 1 {
                let base = l + Y * 0.379;
                b.beam(l, base, 0.019, 0x08678239);
                b.poly(
                    &[base, base + w * 0.35 + Y * 0.101, base + Y * 0.189, base - w * 0.35 + Y * 0.101],
                    v,
                    0x02e6c793,
                );
            }
        }
    }
    outlet(b, side);
}
pub fn build(b: &mut Builder) {
    for s in [-1., 1.] {
        channel(b, s);
    }
}
