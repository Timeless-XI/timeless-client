//! At the meridian: an older observatory, adapted to carry the Everglass.
//! Masonry loads go to the broad outer abutments. A later brass instrument
//! hangs clear of the early structure. Two sightlines stay entirely open.
use super::{islands::OBS, mesh::*};
use glam::{Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const BASALT: u32 = 0x04606469;
const IRON: u32 = 0x04343134;
const OXIDE: u32 = 0x03456962;
const GREY: u32 = 0x01a79d88;
const MARL: u32 = 0x02bdaf97;
const BISQUE: u32 = 0x01ded0af;
const BRASS: u32 = 0x03cb9957;
const GOLD: u32 = 0x03e4bf72;
const BRONZE: u32 = 0x03825739;
const MAHOGANY: u32 = 0x0e5a3c2f;

fn pier(b: &mut Builder, i: usize, a: f32) {
    let d = rad(a);
    let x = Y.cross(d);
    let q = OBS + d * 16.37;
    b.wall(q, 1.54, 1.95, 10.77, a);
    for (y, z, h, w, off, c) in [
        (0., 0., 0.21, 1.89, 0.19, BASALT),
        (0.21, 0., 0.37, 1.73, 0.18, GREY),
        (0.58, 0., 0.063, 1.81, 0.15, BRONZE),
        (0.643, 0., 0.129, 1.78, 0.172, MARL),
        (0.772, 0., 0.193, 1.55, 0.189, BASALT),
        (0.965, 0., 0.22, 1.529, 0.145, GREY),
        (1.185, 0., 0.083, 1.64, 0.166, MARL),
        (1.268, 0., 0.046, 1.51, 0.131, IRON),
        (4.54, 0., 0.141, 1.41, 0.143, BASALT),
        (4.681, 0., 0.07, 1.447, 0.129, BRASS),
        (4.751, 0., 0.261, 1.62, 0.172, GREY),
        (5.012, 0., 0.138, 1.693, 0.141, BISQUE),
        (5.15, 0., 0.067, 1.811, 0.14, IRON),
        (5.217, 0., 0.091, 1.69, 0.159, BRONZE),
        (9.53, 0., 0.271, 1.644, 0.13, BASALT),
        (9.8, 0., 0.071, 1.71, 0.12, BRASS),
        (9.871, 0., 0.39, 1.87, 0.14, MARL),
        (10.26, 0., 0.178, 2.04, 0.145, BASALT),
        (10.438, 0., 0.088, 2.22, 0.169, BRONZE),
    ] {
        b.course(q + Y * y + d * z, a, h, w, w + 0.35, off, c);
    }
    let mut rng = Rng(9415 + i as u32);
    for j in 0..10 {
        let start = 1.314 + j as f32 * 0.3226;
        let w = rng.range(1.258, 1.289);
        b.course(q + Y * start, a, 0.319, w, w + 0.374, 0.117, tint(GREY, rng.range(0.83, 1.16)));
    }
    b.hewn(q + Y * 5.303, a, vec2(1.45, 1.71), vec2(1.301, 1.35), 4.23, 0.169, GREY);
    for side in [-1., 1.] {
        let knee = q + x * side * 0.504 - d * 0.765;
        b.drum(knee + Y * 1.28, 0.164, 3.27, 10, MARL);
        for (height, r, h, c) in [
            (1.314, 0.218, 0.139, BISQUE),
            (1.46, 0.19, 0.123, BRONZE),
            (1.59, 0.171, 0.031, GOLD),
            (4.297, 0.172, 0.043, BRONZE),
            (4.34, 0.193, 0.113, MARL),
            (4.45, 0.202, 0.092, BISQUE),
        ] {
            b.drum(knee + Y * height, r, h, 10, c);
        }
        let f = q + x * side * 0.409 - d * 0.653;
        b.beam(f + Y * 5.28, f + Y * 9.565, 0.219, BASALT);
        b.beam(f + Y * 5.28 - d * 0.12, f + Y * 9.59 - d * 0.12, 0.034, BRASS);
        for y in [5.553, 8.89, 9.172] {
            b.course(f + Y * y, a, 0.13, 0.311, 0.309, 0.037, BRONZE);
        }
    }
    b.panel(q - d * 0.854 + Y * 2.959, -x * 0.345, Y * 1.573, relief(55), 1., 3.);
    // Face of the second course is 1.040 from the axis. The old plaque
    // was buried 5 mm inside that stone. A shallow brass frame holds its
    // face clear of the masonry, including at the far side of the dome.
    let centre = q - d * 1.064 + Y * 0.395;
    b.panel(centre, -x * 0.614, Y * 0.142, relief(52), 1., 1.);
    for s in [-1., 1.] {
        b.box_axes(centre + d * 0.011 + Y * (0.149 * s), x * 0.626, Y * 0.008, d * 0.019, BRONZE);
        b.box_axes(centre + d * 0.010 + x * (0.620 * s), x * 0.008, Y * 0.142, d * 0.019, BRASS);
    }
    // Iron shoe, brass sight and a plumb suspended over the ancient datum.
    b.course(q + Y * 5.374 - d * 0.858, a, 0.205, 0.613, 0.463, 0.065, BASALT);
    b.bx(q + Y * 7.44 - d * 0.882, vec3(0.495, 3.739, 0.236), a, IRON);
    for k in 0..28 {
        let len = if k % 4 == 0 { 0.189 } else { 0.088 };
        b.bx(
            q + Y * (5.777 + k as f32 * 0.119) - d * 1.009 + x * (0.223 - len * 0.5),
            vec3(len, 0.023, 0.026),
            a,
            BRASS,
        );
    }
    let at = q - d * 1.048;
    b.pin(at + Y * 9.32, -d * 0.129, 0.316, OXIDE);
    b.pin(at + Y * 9.32 - d * 0.125, -d * 0.072, 0.21, GOLD);
    let end = 5.7 + (i * 5 % 12) as f32 * 0.153;
    b.beam(at + Y * 9.343 - d * 0.19, at + Y * (end + 0.45) - d * 0.19, 0.023, BRONZE);
    b.crystal(at + Y * end - d * 0.19, 0.16, 0.486, BRASS);
    b.drum(at + Y * (end + 0.254) - d * 0.19, 0.161, 0.059, 8, GOLD);
    super::quartz::shard(b, i);
}

fn span(b: &mut Builder, i: usize) {
    let a = circle(i, 12);
    let d = rad(a);
    let x = Y.cross(d);
    let mid = OBS + d * 15.813;
    // Broadest gap at the telescope's view of the planet.
    let high = matches!(i, 0 | 6 | 10);
    let sill = if high { 6.411 } else { 5.281 };
    let r = 3.633;
    let ecc = if high { 0.528 } else { 0.891 };
    let thickness = if high { 0.409 } else { 0.588 };
    b.ogive(mid + Y * sill, a, r, ecc, thickness, 0.817, 13, MARL, i);
    for side in [-1., 1.] {
        let q = mid + x * side * 3.937;
        if high {
            b.bx(q + Y * 5.797, vec3(0.55, 1.31, 0.78), a, BASALT);
            b.bx(q + Y * 6.291, vec3(0.64, 0.221, 0.887), a, BRONZE);
        }
        let rr = r + ecc + thickness;
        let h = (rr * rr - ecc * ecc).sqrt();
        if !high {
            for j in 0..13 {
                let path = |k: usize| {
                    let phi = (ecc / rr).acos() * k as f32 / 13.;
                    mid + x * side * (rr * phi.cos() - ecc) + Y * (sill + rr * phi.sin())
                };
                let v = path(j);
                let w = path(j + 1);
                b.ashlar(
                    [v, w, w.with_y(10.541), v.with_y(10.541)],
                    d * 0.302,
                    tint(GREY, 0.773 + ((i + j * 3) % 7) as f32 * 0.043),
                );
            }
            let branch = mid + x * side * 3.29 + Y * 9.196 - d * 0.312;
            b.arc(branch, x, Y, 0.441, 0.567, 0.095, 0., TAU, 24, BASALT);
            b.arc(branch - d * 0.048, x, Y, 0.42, 0.458, 0.056, 0., TAU, 24, BRASS);
            b.pin(branch, -d * 0.126, 0.303, OXIDE);
            b.pin(branch - d * 0.113, -d * 0.092, 0.171, GOLD);
        }
        if i == 0 || i == 6 {
            let start = mid + x * side * 1.491 + Y * (sill + h - 0.773);
            b.beam(start, start + Y * 1.493, 0.069, BRONZE);
        }
    }
    for (y, h, w, c) in [
        (10.421, 0.117, 0.743, IRON),
        (10.547, 0.16, 1., MARL),
        (10.731, 0.233, 0.875, BASALT),
        (10.911, 0.112, 1.039, BRONZE),
    ] {
        if !high {
            b.bx(mid + Y * y, vec3(8.353, h, w), a, c);
        }
    }
    if !high {
        b.panel(mid - d * 0.451 + Y * 10.732, -x * 3.625, Y * 0.11, relief(51), 6., 1.);
    }
}

fn rib(b: &mut Builder, i: usize, a: f32) {
    let d = rad(a);
    let x = Y.cross(d);
    // The brass tie descends at the inner edge of a fork, clear of the shard.
    let root = OBS + d * 15.74 + Y * 10.36;
    let arc = |t: f32| {
        let phi = 1.57 * t;
        OBS + d * (2.819 + 12.941 * phi.cos()) + Y * (10.373 + 6.813 * phi.sin())
    };
    for side in [-1., 1.] {
        let fat = if i % 3 == 1 { 0.109 } else { 0.144 };
        let chain = |k: usize| {
            let t = k as f32 / 26.;
            arc(t) + x * side * (0.623 * (1. - t) + 0.17 * t)
        };
        for k in 0..26 {
            let from = chain(k);
            let to = chain(k + 1);
            let delta = (to - from).normalize();
            let r = x.cross(delta).normalize();
            let n = delta.cross(r).normalize();
            let p = (from + to) * 0.5;
            let rod = delta * (from.distance(to) * 0.501 + 0.005);
            b.box_axes(p, n * fat, r * 0.215, rod, if k % 6 == 0 { BRONZE } else { MAHOGANY });
            b.box_axes(p + r * 0.192, n * fat * 1.16, r * 0.039, rod, BRASS);
            b.box_axes(p - r * 0.201, n * fat * 1.21, r * 0.042, rod, BASALT);
            if k % 4 == 1 {
                b.beam(from, from - x * side * (from.distance(arc(k as f32 / 26.))) * 2., 0.137, OXIDE);
            }
        }
    }
    b.course(root, a, 0.718, 1.712, 0.933, 0.149, BASALT);
    b.course(root + Y * 0.607, a, 0.16, 1.798, 0.98, 0.093, BRASS);
    let sky = OBS + d * 5.794;
    b.beam(sky + Y * 11.773, sky + Y * 16.99, 0.077, BRONZE);
    let seat = sky + Y * 11.621;
    b.course(seat, a, 0.421, 0.354, 0.377, 0.026, BASALT);
    b.course(seat + Y * 0.187, a, 0.08, 0.413, 0.437, 0.023, GOLD);
    b.beam(sky + Y * 15.02, OBS + Y * 16.95 + d * 3.038, 0.068, BRONZE);
}
fn clockwork(b: &mut Builder) {
    // Matched brass teeth and the minute ring move with their own arbor.
    let p = OBS + Y * 11.59;
    let c = 30 + 4 * b.walk.wheels.len() as u32;
    b.wheel(p, 0., 5.27, 1.54);
    let bias = c << 24;
    let y = Y * 1.54f32.cos() + Z * 1.54f32.sin();
    for j in 0..144 {
        let a = circle(j, 144);
        let dir = y * a.cos() + X * a.sin();
        let tangent = y * (-a.sin()) + X * a.cos();
        let axial = tangent.cross(dir);
        b.box_axes(p + dir * 5.37, tangent * 0.069, dir * 0.115, axial * 0.113, BRASS + bias);
        if j % 3 == 0 {
            b.box_axes(p + dir * 4.532, tangent * 0.039, dir * 0.081, axial * 0.134, 0x02f1d298 + bias);
        }
    }
    // Thin engraved parallels keep the room airy around the crown.
    b.wheel(p + Y * 0.47, 0.68, 4.3, -1.52);
    for (y, r, w, h, c) in [
        (11.79, 5.715, 0.083, 0.33, BASALT),
        (11.593, 5.723, 0.124, 0.071, BRASS),
        (11.966, 5.723, 0.108, 0.084, BRONZE),
        (12.574, 15.115, 0.183, 0.22, OXIDE),
        (12.703, 15.126, 0.213, 0.048, BRASS),
        (14.759, 12.738, 0.097, 0.112, BRONZE),
        (16.91, 2.734, 0.673, 0.146, BRASS),
        (17.219, 2.77, 0.568, 0.483, BASALT),
        (17.524, 2.815, 0.79, 0.115, OXIDE),
        (17.611, 2.817, 0.918, 0.069, BRASS),
        (17.726, 2.867, 0.803, 0.174, IRON),
        (17.901, 2.867, 0.449, 0.183, BRONZE),
    ] {
        b.ring(OBS + Y * y, r, w, h, 96, c);
    }
    b.frieze(OBS + Y * 17.014, 2.476, 0.384, 96, relief(51), 12.);
    for j in 0..48 {
        let a = circle(j, 48);
        let k = OBS + rad(a) * 2.713 + Y * 16.82;
        b.drum(k, 0.086, 0.064, 6, BRONZE);
        if j % 4 == 0 {
            b.bx(k - rad(a) * 0.241 + Y * 0.438, vec3(0.113, 0.65, 0.193), a, BRASS);
        }
    }
}

pub fn armillary(b: &mut Builder) {
    clockwork(b);
    for i in 0..12 {
        let a = circle(i, 12) + PI / 12.;
        pier(b, i, a);
        span(b, i);
        rib(b, i, a);
    }
}
