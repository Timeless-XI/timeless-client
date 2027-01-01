//! Paired arcades at the foot of the beacon stair. Later bronze bells
//! straddle the old cut stone. The empty bays preserve cross-traffic.
use super::{atelier::*, islands::GREEN, mesh::*};
use glam::{Vec3, vec2, vec3};
use std::f32::consts::FRAC_PI_2;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BONE: u32 = 0x01dccfb6;
const LIME: u32 = 0x02d9cdb2;
const BRONZE: u32 = 0x03ad8859;
const DUSK: u32 = 0x04556869;
const MOSS: u32 = 0x03658378;
const GILT: u32 = 0x03c39960;
const COBALT: u32 = 0x0f2d5765;
const ASH: u32 = 0x0ec39865;
const BARK: u32 = 0x0e473026;
const SILL: f32 = 2.961;
const VAULT: f32 = 4.823;
fn pier(b: &mut Builder, p: Vec3, id: usize) {
    let foot = id == 0 || id == 3;
    let k = if foot { 1. } else { 0.866 };
    b.wall(p, 1.331 * k, 1.193 * k, VAULT + 0.279, 0.);
    for (y, h, w, d, c) in [
        (0., 0.179, 1.514, 1.368, DUSK),
        (0.179, 0.143, 1.431, 1.313, STONE),
        (0.323, 0.068, 1.334, 1.223, TRIM),
        (0.391, 0.329, 1.211, 1.068, BONE),
        (0.715, 0.091, 1.262, 1.123, DUSK),
        (0.806, 0.043, 1.141, 1.042, GILT),
        (2.626, 0.041, 0.931, 0.781, BRONZE),
        (2.676, 0.211, 1.019, 0.918, BONE),
        (2.88, 0.091, 1.179, 1.014, DUSK),
        (2.97, 0.043, 1.167, 1.032, BRONZE),
    ] {
        b.course(p + Y * y, 0., h, w * k, d * k, k * 0.103, c);
    }
    b.hewn(p + Y * 0.846, 0., vec2(1.009, 0.832) * k, vec2(0.867, 0.741) * k, 1.846, 0.086, STONE);
    b.course(p + Y * 2.991, 0., VAULT - 2.984, 0.869 * k, 0.761 * k, 0.057, LIME);
    for side in [-1., 1.] {
        let x = X * side;
        let z = Z * side;
        for d in [x, z] {
            let right = Y.cross(d);
            let dist = if d.x == 0. { 0.419 } else { 0.507 };
            let mid = p + d * dist * k + Y * 1.711;
            b.box_axes(mid - d * 0.033, right * 0.182 * k, Y * 0.857, d * 0.043, DUSK);
            b.panel(mid + d * 0.016, right * 0.112 * k, Y * 0.844, relief(55), 1., 3.);
            let t = mid + d * 0.037;
            b.box_axes(t, right * 0.151 * k, Y * 0.173, d * 0.037, SLATE);
            b.panel(t + d * 0.041, right * 0.137 * k, Y * 0.139, if foot { ROSACE } else { MARQUETRY }, 1., 1.);
            for end in [-1., 1.] {
                let q = mid + right * 0.163 * k * end;
                b.beam(q - Y * 0.859, q + Y * 0.866, 0.026, TRIM);
            }
        }
        // Slender attached shafts carry the outer archivolt.
        for s in [-1., 1.] {
            let q = p + (x * 0.453 + z * 0.373 * s) * k;
            b.drum(q + Y * 0.743, 0.087 * k, 2.069, 9, BONE);
            for y in [0.863, 0.971, 2.553, 2.661] {
                b.drum(q + Y * y, 0.107 * k, 0.069, 9, if y > 2.6 || y < 0.93 { SLATE } else { BRONZE });
            }
        }
        if foot {
            b.box_axes(p + x * 0.463 + Y * 3.773, x * 0.057, Y * 0.832, Z * 0.143, STONE);
            b.box_axes(p + x * 0.527 + Y * 4.021, x * 0.033, Y * 0.518, Z * 0.092, MOSS);
        }
    }
    for (y, w, c) in [(VAULT - 0.312, 1.183, DUSK), (VAULT - 0.137, 1.279, BONE), (VAULT + 0.036, 1.37, SLATE)] {
        b.course(p + Y * y, 0., 0.181, w, w * 0.82, 0.113, c);
    }
}
fn ring_bell(b: &mut Builder, p: Vec3, r: f32, h: f32) {
    for (y, rad, small, dh, c) in [
        (0., 1., 1.033, 0.071, BRONZE),
        (0.071, 1.042, 1.028, 0.054, GILT),
        (0.125, 1.028, 0.851, 0.159, BRONZE),
        (0.284, 0.851, 0.702, 0.23, MOSS),
        (0.514, 0.702, 0.574, 0.219, MOSS),
        (0.733, 0.574, 0.517, 0.143, TRIM),
        (0.876, 0.517, 0.271, 0.083, BRONZE),
        (0.958, 0.201, 0.217, 0.146, DUSK),
    ] {
        b.cone(p + Y * y * h, r * rad, r * small, h * dh, 16, c);
    }
    for (y, t) in [(0.188, 0.981), (0.304, 0.883), (0.737, 0.613)] {
        b.ring(p + Y * h * y, t * r, r * 0.098, 0.034 * h, 16, GILT);
    }
    b.drum(p - Y * h * 0.231, r * 0.081, h * 0.344, 8, SLATE);
    b.crystal(p - Y * h * 0.241, r * 0.214, h * 0.267, BRONZE);
    b.cone(p + Y * h * 0.021, r * 0.856, r * 0.81, -h * 0.039, 16, 0x042f3738);
}
fn belfry(b: &mut Builder, p: Vec3, sign: f32) {
    let q = p + Y * (VAULT + 0.16);
    b.course(q, 0., 0.12, 1.389, 1.31, 0.139, BONE);
    b.course(q + Y * 0.12, 0., 0.139, 1.317, 1.211, 0.119, TRIM);
    for k in [-1., 1.] {
        for t in [-1., 1.] {
            let v = q + X * 0.492 * k + Z * 0.463 * t;
            b.course(v + Y * 0.23, 0., 1.697, 0.161, 0.161, 0.039, BARK);
            for y in [0.247, 0.491, 1.617, 1.81] {
                b.course(v + Y * y, 0., 0.103, 0.192, 0.192, 0.031, if y < 0.3 || y > 1.73 { MOSS } else { GILT });
            }
            b.beam(v + Y * 1.227, v + Y * 1.826 - X * k * 0.377, 0.069, BRONZE);
            b.beam(v + Y * 1.257, v + Y * 1.826 - Z * t * 0.341, 0.071, BRONZE);
        }
    }
    let top = q + Y * 1.891;
    b.course(top - Y * 0.127, 0., 0.178, 1.337, 1.203, 0.108, BARK);
    b.beam(top - Y * 0.139 - X * 0.47, top - Y * 0.139 + X * 0.47, 0.171, ASH);
    ring_bell(b, q + Y * 0.784, 0.387, 0.846);
    b.tiled_roof(top, 1.077, 1.236, 8, COBALT, false);
    b.drum(top + Y * 1.169, 0.107, 0.213, 9, TRIM);
    b.crystal(top + Y * 1.383, 0.083, 0.371, GILT);
    let tip = top + X * 0.894 * sign - Y * 0.034;
    b.beam(top, tip, 0.077, TRIM);
    b.pendant(tip, 0.461, 0.451, LIGHT);
}
fn arch(b: &mut Builder, mid: Vec3, hand: f32, index: usize) {
    let yz = mid + Y * SILL;
    let f = X * hand;
    let x = Y.cross(f);
    let a = hand * FRAC_PI_2;
    b.ogive(yz, a, 1.102, 0.223, 0.312, 0.681, 9, BONE, 2 * index + 11);
    for k in [-1., 1.] {
        let curve = |j: usize| {
            let angle = (0.223f32 / 1.611).acos() * j as f32 / 11.;
            yz + x * k * (1.611 * angle.cos() - 0.223) + Y * (1.611 * angle.sin())
        };
        let top = mid + Y * (VAULT - 0.066);
        for j in 0..11 {
            let q = curve(j);
            let r = curve(j + 1);
            b.ashlar(
                [q, q.with_y(top.y), r.with_y(top.y), r],
                X * 0.294,
                tint(STONE, 0.831 + 0.019 * ((j + 4 * index) % 9) as f32),
            );
        }
        let outward = f * k;
        let o = mid + outward * 0.332;
        b.box_axes(o + Y * (VAULT - 0.074), outward * 0.093, x * 1.512, Y * 0.161, DUSK);
        b.panel(
            o + outward * 0.098 + Y * (VAULT - 0.067),
            x * 1.491,
            Y * 0.114,
            if index == 1 { CANOPY } else { BRAID },
            7.,
            1.,
        );
        b.box_axes(o + Y * (VAULT - 0.211) + outward * 0.123, outward * 0.034, x * 1.514, Y * 0.031, BRONZE);
        let knee = o + Y * 4.313;
        b.box_axes(knee, outward * 0.087, x * 0.083, Y * 0.268, BONE);
        b.pin(knee + outward * 0.074, outward * 0.162, 0.109, BRONZE);
    }
    b.box_axes(mid + Y * VAULT, X * 0.499, Y * 0.077, Z * 1.514, STONE);
    for j in 0..5 {
        let v = mid + Y * (VAULT + 0.066) + x * 0.599 * (j as f32 - 2.);
        b.course(v, a, 0.131, 0.589, 1.006, 0.024, tint(SLATE, 1.081 - 0.049 * ((j + index) % 4) as f32));
    }
    if index != 1 {
        b.pendant(yz + Y * 1.436, 0.206, 0.603, LIGHT);
    }
}

fn planted(b: &mut Builder, p: Vec3, f: Vec3, rng: &mut Rng) {
    // A herb originally sown between repairs to the parapet. Keep the
    // hanging strands close to the wall over the passage underneath.
    let x = Y.cross(f);
    let a = f.x.atan2(f.z);
    b.course(p, a, 0.117, 2.247, 0.729, 0.015, 0x0159563e);
    for i in 0..14 {
        let q = p + x * rng.range(-1.142, 1.142) + f * rng.range(-0.267, 0.267) + Y * 0.061;
        let s = rng.range(0.39, 0.796);
        b.tuft(q, s, 0x08879f57, rng);
        if i % 3 == 0 {
            b.flower(q, s * 1.083, if i % 2 == 0 { 0x13ebd1dd } else { 0x13f0d59e }, rng);
        }
    }
    for i in 0..3 {
        let h = rng.range(0.886, 2.736);
        let v = p + x * 0.722 * (i as f32 - 1.) + f * 0.521;
        b.hanging_ivy(v, f, rng.range(0.614, 1.231), h, rng);
    }
}

pub fn arcade(b: &mut Builder, sign: f32) {
    let start = GREEN + vec3(sign * 4.35, 0., 9.3);
    let mut rng = Rng(if sign > 0. { 10197 } else { 701685 });
    for j in 0..4 {
        let p = start + Z * 3. * j as f32;
        pier(b, p, j);
        if j < 3 {
            let q = p + Z * 1.5;
            arch(b, q, sign, j);
            if j != 1 {
                planted(b, q + Y * 5.02, if (sign > 0.) == (j == 2) { X } else { -X }, &mut rng);
            }
        }
        if j == 3 {
            belfry(b, p, sign);
        } else if j == 0 {
            let cap = p + Y * (VAULT + 0.18);
            b.course(cap, 0., 0.247, 1.159, 1.051, 0.069, BONE);
            b.course(cap + Y * 0.247, 0., 0.078, 1.173, 1.1, 0.067, BRONZE);
            b.hewn(cap + Y * 0.324, 0., vec2(1.198, 1.141), vec2(0.461, 0.39), 0.413, 0.087, DUSK);
            b.ring(cap + Y * 0.747, 0.291, 0.121, 0.069, 8, BRONZE);
            b.crystal(cap + Y * 0.923, 0.122, 0.531, BRONZE);
            // The woven crest in market::build hangs on these two brackets.
            for k in [-1., 1.] {
                let q = p + X * k * 0.372 + Y * 4.551;
                b.beam(q - Z * 0.092, q - Z * 0.77, 0.069, BRONZE);
                b.beam(q - Z * 0.676, q - Y * 0.517 - Z * 0.113, 0.071, MOSS);
            }
            let q = p + Z * 0.041 - X * sign * 0.651;
            for k in [-1., 1.] {
                b.tuft(q + Z * k * 0.194, 0.594, LEAF, &mut rng);
            }
        } else {
            b.course(p + Y * 5.021, 0., 0.103, 1.27, 0.911, 0.061, STONE);
            b.course(p + Y * 5.124, 0., 0.071, 1.141, 0.827, 0.048, MOSS);
        }
    }
    // Copper inlaid in the old processional road, with the inlay worn
    // through in a few places. Nothing projects above the walking surface.
    for i in 0..20 {
        let pt = GREEN + Z * (8.746 + 0.496 * i as f32) + X * sign * 2.363;
        b.box_axes(pt + Y * 0.013, X * 0.127, Z * 0.247, Y * 0.014, if i % 4 == 0 { SLATE } else { STONE });
        for k in [-1., 1.] {
            b.box_axes(pt + X * k * 0.117 + Y * 0.029, X * 0.018, Y * 0.003, Z * 0.248, BRONZE);
        }
        if i % 4 == 0 {
            b.panel(pt + Y * 0.031, X * 0.112, -Z * 0.229, BRAID, 1., 2.);
        } else if i % 5 != 0 {
            b.box_axes(pt + Y * 0.029, X * 0.019, Y * 0.002, Z * 0.247, MOSS);
        }
    }
    let base = GREEN + Z * 13.797 + X * sign * 2.367 + Y * 0.038;
    // Six time marks each side recall the twelve stones below.
    for j in 0..6 {
        let mid = base + Z * ((j as f32 - 2.5) * 1.521);
        b.band(mid, 0.212, 0.041, 14, TRIM);
        for k in [-1., 1.] {
            let q = mid + X * 0.269 * k;
            b.poly(&[mid + Z * 0.081 + X * k * 0.203, q + X * k * 0.181, mid - Z * 0.081 + X * k * 0.203], Y, BRONZE);
        }
    }
}
