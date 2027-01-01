//! Bearings for the original silver Everglass. The large annulus turns
//! behind twelve fixed shoes. It is not part of the glass mesh.
use super::{islands::OBS, mesh::*};
use glam::{Vec3, vec2, vec3};

const Y: Vec3 = Vec3::Y;
const BRONZE: u32 = 0x038c5934;
const OXIDE: u32 = 0x034b7266;
const BRASS: u32 = 0x03c69b5a;
const GILT: u32 = 0x03e8bd79;
const IRON: u32 = 0x04273138;
const STONEWARE: u32 = 0x019f937f;
const MARL: u32 = 0x02c1b9a6;
const BASALT: u32 = 0x04444f54;
const GALAXY: u32 = 0x042f4653;

fn rotator(b: &mut Builder) {
    let p = OBS + Y * 0.455;
    let bias = (30 + 4 * b.walk.wheels.len() as u32) << 24;
    b.walk.wheels.push((game(p), game(Y), super::clockwork::power()));
    for (h, r, w, c) in [
        (0., 2.487, 0.287, BRONZE),
        (0.074, 2.579, 0.086, BRASS),
        (-0.074, 2.558, 0.091, BRASS),
        (0.109, 2.507, 0.091, GILT),
    ] {
        b.ring(p + Y * h, r, w, if h == 0. { 0.12 } else { 0.049 }, 96, c + bias);
    }
    super::clockwork::rim(b, p, bias);
}
// Cast brass bezels and leaf-shaped openings softened by the blue inlay.
// Most of the bronze is tarnished but the edge nearest the bowl stays polished.
fn handwork(b: &mut Builder, q: Vec3, t: Vec3, d: Vec3, x: Vec3) {
    let top = q + Y * 0.865;
    let stone = super::silversmith::sapphire;
    let frame = top - d * 0.326;
    b.bx(frame, vec3(0.138, 0.016, 0.363), d.x.atan2(d.z), 0x041b3448);
    for side in [-1., 1.] {
        let s = x * side;
        let rim = |u: f32| {
            frame + d * 0.184 * (u * 2. - 1.) + s * (0.048 * (u * std::f32::consts::PI).sin() + 0.005) + Y * 0.011
        };
        for j in 0..10 {
            b.beam(rim(j as f32 / 10.), rim((j + 1) as f32 / 10.), 0.008, 0x03f9cf83);
        }
        let strip = top + s * 0.142;
        b.beam(strip + d * 0.062 - Y * 0.023, strip - d * 0.829 - Y * 0.023, 0.016, 0x03e9bc7d);
        let lip = q + Y * 0.731 + s * 0.162;
        b.beam(lip - d * 0.199, lip - d * 0.848, 0.012, 0x03a87a49);
        let ind = top - Y * 0.058 + s * 0.167;
        for j in 0..9 {
            let a = ind - d * (0.875 * j as f32 / 9.);
            b.beam(a - Y * 0.024, a - d * 0.048 + Y * 0.008, 0.009, 0x03ecd19a);
            b.beam(a - d * 0.048 + Y * 0.008, a - d * 0.097 - Y * 0.024, 0.009, 0x03ecd19a);
        }
        for j in 0..=2 {
            let h = t + Y * (0.033 * j as f32 + 0.153) + s * (0.149 - 0.0094 * j as f32);
            b.beam(h - d * 0.078, h + d * 0.078, 0.011, 0x03dcac78);
        }
    }
    stone(b, frame + Y * 0.014, x * 0.041, d * 0.076, Y * 0.032);
    let mount = t + d * 0.179 + Y * 0.176;
    stone(b, mount, x * 0.062, Y * 0.063, d * 0.036);
    let hinge = q + d * 0.232 + Y * 0.507;
    b.arc(hinge, x, Y, 0.039, 0.049, 0.016, 0., std::f32::consts::TAU, 16, BRASS);
    b.beam(hinge - x * 0.023 + Y * 0.021, hinge + x * 0.023 - Y * 0.021, 0.012, GILT);
}

pub fn pedestal(b: &mut Builder) {
    b.block(OBS, 3.147, 10.733);
    // The twelve ashlars sit on a dark raft, not stacked rings. Their
    // exposed edges receive a narrow chamfer and a stone mason's stamp.
    b.drum(OBS, 3.14, 0.075, 24, BASALT);
    for i in 0..24 {
        let a = circle(i, 24);
        let d = rad(a);
        let x = Y.cross(d);
        let p = OBS + Y * 0.073;
        let c = tint(STONEWARE, 0.919 + ((i * 17) % 11) as f32 * 0.026);
        let r = if i % 2 == 0 { 3.147 } else { 3.069 };
        let v = [
            p + d * 2.413 - x * 0.31,
            p + d * 2.413 + x * 0.31,
            p + d * r + x * (r * 0.1299),
            p + d * r - x * (r * 0.1299),
        ];
        b.ashlar(v.map(|s| s + Y * 0.093), Y * 0.093, c);
        let rim = v.map(|s| s + Y * 0.186);
        let top =
            [rim[0] + Y * 0.039, rim[1] + Y * 0.039, rim[2] + Y * 0.039 - d * 0.041, rim[3] + Y * 0.039 - d * 0.041];
        b.poly(&top, Y, c);
        b.poly(&[rim[3], rim[2], top[2], top[3]], (d + Y).normalize(), tint(c, 1.19));
        if i % 2 == 0 {
            let foot = OBS + d * (r + 0.005) + Y * 0.166;
            b.panel(foot, x * 0.392, Y * 0.081, relief(51), 1., 1.);
        }
    }
    b.drum(OBS + Y * 0.196, 2.44, 0.511, 48, IRON);
    b.drum(OBS + Y * 0.646, 2.219, 0.231, 24, GALAXY);
    b.frieze(OBS + Y * 0.632, 2.228, 0.257, 24, relief(52), 12.);
    b.ring(OBS + Y * 0.657, 2.29, 0.167, 0.141, 48, BRONZE);
    b.ring(OBS + Y * 0.863, 2.193, 0.123, 0.045, 48, BRASS);
    b.border(OBS + Y * 0.879, 1.289, 0.833, 72, relief(48), 12.);
    b.ring(OBS + Y * 0.901, 1.389, 0.061, 0.041, 48, GILT);
    rotator(b);
    // Gilt keeper plates, patinated pawls and two small dowels per shoe.
    for i in 0..12 {
        let a = circle(i, 12);
        let d = rad(a);
        let x = Y.cross(d);
        let q = OBS + d * 2.938;
        b.hewn(q + Y * 0.297, a, vec2(0.484, 0.363), vec2(0.326, 0.212), 0.359, 0.056, BASALT);
        b.course(q + Y * 0.319, a, 0.093, 0.473, 0.367, 0.049, OXIDE);
        b.course(q + Y * 0.631, a, 0.078, 0.36, 0.295, 0.052, BRONZE);
        b.course(q + Y * 0.719 - d * 0.39, a, 0.124, 0.329, 1.01, 0.044, OXIDE);
        b.beam(q - d * 0.053 + Y * 0.638, q - d * 0.55 + Y * 0.763, 0.132, BRONZE);
        b.bx(q - d * 0.407 + Y * 0.84, vec3(0.174, 0.04, 0.913), a, BRASS);
        b.pin(q + Y * 0.511 + d * 0.152, d * 0.062, 0.107, GILT);
        b.pin(q + Y * 0.507 + d * 0.211, d * 0.022, 0.049, IRON);
        for k in [0.04, 0.581] {
            b.pin(q + Y * 0.857 - d * k, Y * 0.049, 0.069, BASALT);
            b.pin(q + Y * 0.901 - d * k, Y * 0.027, 0.038, GILT);
        }
        // The train is revealed in the dark space behind the gilt shoe.
        let t = OBS + d * 2.079 + Y * 0.883;
        b.course(t, a, 0.104, 0.352, 0.34, 0.067, BRONZE);
        b.hewn(t + Y * 0.104, a, vec2(0.324, 0.299), vec2(0.203, 0.231), 0.213, 0.048, OXIDE);
        b.course(t + Y * 0.309, a, 0.088, 0.257, 0.298, 0.027, BRASS);
        for side in [-1., 1.] {
            b.beam(t + x * side * 0.105 + Y * 0.057, t - d * 0.579 + x * side * 0.279 + Y * 0.122, 0.055, GILT);
        }
        b.pin(t + d * 0.136 + Y * 0.176, d * 0.041, 0.068, GILT);
        handwork(b, q, t, d, x);
        let nail = OBS + d * 3.369 + Y * 0.008;
        b.pin(nail, Y * 0.037, 0.169, IRON);
        b.pin(nail + Y * 0.029, Y * 0.024, 0.105, BRASS);
        let length = 0.374;
        b.poly(&[nail - x * 0.027 + Y * 0.005, nail + d * length + Y * 0.005, nail + x * 0.027 + Y * 0.005], Y, BRONZE);
    }
    // Minute incisions set into the stone between the shoes.
    for i in 0..144 {
        let a = circle(i, 144);
        if i % 12 == 0 {
            continue;
        }
        let d = rad(a);
        let x = Y.cross(d);
        let len = if i % 6 == 0 {
            0.225
        } else if i % 3 == 0 {
            0.164
        } else {
            0.081
        };
        let at = OBS + d * 2.992 + Y * 0.301;
        b.poly(&[at - x * 0.012, at + x * 0.012, at - d * len + x * 0.007, at - d * len - x * 0.007], Y, IRON);
    }
}
// Small lecterns retain the inclined constellation jewels, on independently
// cut shafts which echo the original pier bases and the mechanism.
pub fn lectern(b: &mut Builder, q: Vec3, a: f32, index: usize) {
    b.wall(q, 1.264, 1.216, 2.541, a);
    b.course(q, a, 0.112, 1.573, 1.43, 0.253, BASALT);
    b.hewn(
        q + Y * 0.112,
        a,
        vec2(1.484, 1.389),
        vec2(1.332, 1.237),
        0.106,
        0.189,
        tint(MARL, 0.856 + 0.02 * (index % 7) as f32),
    );
    b.course(q + Y * 0.218, a, 0.043, 1.361, 1.245, 0.203, BRONZE);
    b.cone(q + Y * 0.254, 0.621, 0.461, 0.46, 12, GALAXY);
    b.drum(q + Y * 0.708, 0.464, 0.082, 12, BRASS);
    b.cone(q + Y * 0.79, 0.457, 0.651, 0.113, 12, BASALT);
    b.course(q + Y * 0.897, a, 0.068, 1.37, 1.26, 0.227, OXIDE);
    b.course(q + Y * 0.965, a, 0.046, 1.39, 1.282, 0.239, BRASS);
    b.border(q + Y * 1.013, 0.48, 0.139, 36, relief(52), 12.);
    let x = Y.cross(rad(a));
    let d = rad(a);
    for side in [-1., 1.] {
        let f = q + x * 0.563 * side;
        b.beam(f - d * 0.373 + Y * 0.259, f - d * 0.321 + Y * 0.884, 0.053, BRONZE);
        b.beam(f + d * 0.373 + Y * 0.259, f + d * 0.321 + Y * 0.884, 0.053, BRONZE);
        for back in [-1., 1.] {
            b.pin(f + d * 0.379 * back + Y * 0.991, Y * 0.077, 0.04, GILT);
        }
    }
    let p = q - d * 0.639 + Y * 0.188;
    b.panel(p - d * 0.021, -x * 0.321, Y * 0.071, relief(51), 1., 1.);
    // Small engraved marks never touch the optically active part.
    for k in 0..36 {
        let angle = circle(k, 36);
        let pos = q + rad(angle) * 0.547 + Y * 1.0141;
        let w = Y.cross(rad(angle)) * 0.01;
        b.poly(&[pos - w, pos + w, pos + rad(angle) * 0.044], Y, BRASS);
    }
}
