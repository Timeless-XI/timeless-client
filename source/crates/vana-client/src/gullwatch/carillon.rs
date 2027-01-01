//! The chimes at Sunfall Court. Each has its own bore and pitch, with a
//! cast lip, raised bands, machined ribs, a clapper and a coloured star
//! that identifies the matching arc on the wheel.
use super::{atelier::*, festivals::BELL, kiln::wheel, mesh::*, ornament::LAPIS};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const CAST: u32 = 0x03986c47;
const WIRE: u32 = 0x03d2ad68;
const DARK: u32 = 0x03463126;
const FIR: u32 = 0x0e653521;
const BRASS: u32 = 0x03c47c43;

fn bell(b: &mut Builder, mouth: Vec3, scale: f32, c: u32, ceiling: f32) {
    let p = mouth;
    let s = scale;
    let y = Y * s;
    // The inside of the sound bow is deeper and nearly black.
    wheel(
        b,
        p,
        s,
        &[(0.641, 0.004), (0.617, 0.166), (0.523, 0.202), (0.286, 0.243), (0.093, 0.333), (0.021, 0.408)],
        28,
        DARK,
        0.,
    );
    wheel(
        b,
        p,
        s,
        &[
            (0.021, 0.407),
            (0.016, 0.459),
            (0.027, 0.489),
            (0.049, 0.485),
            (0.072, 0.452),
            (0.103, 0.434),
            (0.121, 0.403),
            (0.172, 0.369),
            (0.22, 0.354),
            (0.32, 0.323),
            (0.423, 0.304),
            (0.577, 0.285),
            (0.628, 0.27),
            (0.684, 0.227),
            (0.711, 0.156),
            (0.724, 0.04),
        ],
        32,
        CAST,
        0.,
    );
    for (h, r, w) in [
        (0.021, 0.476, 0.022),
        (0.11, 0.423, 0.018),
        (0.158, 0.38, 0.012),
        (0.214, 0.359, 0.012),
        (0.514, 0.294, 0.016),
        (0.555, 0.291, 0.011),
        (0.604, 0.278, 0.011),
    ] {
        b.ring(p + y * h, r * s, 0.018 * s, w * s, 32, WIRE);
    }
    b.drum(p + y * 0.713, 0.153 * s, 0.042 * s, 20, BRASS);
    for j in 0..12 {
        let d = rad(circle(j, 12));
        let u = d.cross(Y);
        let e = p + y * 0.362 + d * (0.323 * s);
        for k in [-1., 1.] {
            let left = e + u * (0.047 * s * k);
            b.poly(&[e + 0.134 * y - d * (0.028 * s), left, e + d * (0.021 * s)], d, WIRE);
            b.poly(&[e - 0.128 * y + d * (0.028 * s), left, e + d * (0.021 * s)], d, BRASS);
        }
        if j % 3 == 0 {
            b.crystal(e + d * (0.028 * s) - 0.054 * y, 0.029 * s, 0.111 * s, c);
        }
    }
    b.drum(p - 0.093 * y, 0.036 * s, 0.813 * s, 12, DARK);
    wheel(
        b,
        p,
        s,
        &[(-0.131, 0.014), (-0.111, 0.06), (-0.075, 0.082), (-0.019, 0.087), (0.029, 0.058), (0.062, 0.03)],
        16,
        BRASS,
        0.,
    );
    b.ring(p - 0.057 * y, 0.083 * s, 0.012 * s, 0.013 * s, 18, WIRE);
    b.arc(p + y * 0.756, Z, Y, 0.065 * s, 0.101 * s, 0.044 * s, -PI * 0.58, PI * 1.16, 18, BRASS);
    let l = p + 0.877 * y;
    let r = p.with_y(ceiling);
    let n = ((r.y - l.y) / (0.122 * s)).round().max(1.) as usize;
    let h = (r.y - l.y) / n as f32;
    for k in 0..n {
        let ctr = l + Y * h * (k as f32 + 0.46);
        b.arc(
            ctr,
            if k % 2 == 0 { X } else { Z },
            Y,
            0.619 * h,
            0.803 * h,
            0.029 * s,
            0.,
            TAU,
            10,
            if k % 2 == 0 { WIRE } else { DARK },
        );
    }
    b.drum(r - 0.036 * y, 0.115 * s, 0.125 * s, 12, WIRE);
}

pub(super) fn build(b: &mut Builder, center: Vec3) {
    let crown = center + Y * 6.051;
    let high = BELL + vec3(0.27, 2.591, 0.);
    b.beam(crown - X * 1.07 - Z * 3.777, crown - X * 1.07 + Z * 3.777, 0.126, FIR);
    bell(b, high, 0.662, LIGHT, crown.y - 0.012);
    for (side, s, tone) in [(-1., 1.299, FLAME), (1., 1.093, COLD)] {
        bell(b, BELL + vec3(0.279, 0.184 * side, 3.186 * side), s, tone, crown.y - 0.051);
    }
    for j in 0..12 {
        let angle = circle(j, 12) + PI / 12.;
        let d = rad(angle);
        b.beam(crown + d * 0.391, crown + d * 5.931, 0.13, FIR);
        b.beam(crown + d * 1.03 - Y * 0.072, crown + d * 5.141 - Y * 0.072, 0.034, WIRE);
        for r in [1.14, 2.31, 4.742] {
            b.drum(crown + d * r - Y * 0.116, 0.084, 0.112, 8, BRASS);
        }
    }
    for (r, w, h, c) in [
        (0.611, 0.28, 0.237, FIR),
        (0.906, 0.072, 0.141, WIRE),
        (2.31, 0.117, 0.182, FIR),
        (2.31, 0.028, 0.201, BRASS),
        (4.742, 0.115, 0.17, FIR),
    ] {
        b.ring(crown, r, w, h, 72, c);
    }
    b.drum(crown - Y * 0.164, 0.519, 0.19, 12, LAPIS);
    b.panel(crown - Y * 0.169, X * 0.36, Z * 0.36, ROSACE, 1., 1.);
    // Studs echo the small hour marks on the Everglass without introducing
    // another full-size dial on the floor.
    for j in 0..48 {
        let d = rad(circle(j, 48));
        let u = d.cross(Y);
        let m = center + d * 2.456 + Y * 0.061;
        b.box_axes(m, u * 0.016, Y * 0.004, d * (if j % 4 == 0 { 0.19 } else { 0.058 }), WIRE);
        if j % 4 == 0 {
            let tip = m - d * 0.396;
            for s in [-1., 1.] {
                b.poly(&[m - d * 0.061, tip + u * 0.082 * s, tip - d * 0.113], Y, if s > 0. { CAST } else { WIRE });
            }
        }
    }
}
