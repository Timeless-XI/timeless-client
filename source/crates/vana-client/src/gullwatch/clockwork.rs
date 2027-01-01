//! The ring at the foot of the Everglass drives four countershafts. A
//! quarter turn is 27 teeth, so the pinions share one phase and one uniform.
use super::{islands::OBS, mesh::*};
use glam::Vec3;
use std::f32::consts::FRAC_PI_4;
const Y: Vec3 = Vec3::Y;
const OAK: u32 = 0x04313643;
const SAPPHIRE: u32 = 0x041d3142;
const OXIDE: u32 = 0x03565d50;
const BRASS: u32 = 0x03c69353;
const GILT: u32 = 0x03e7bf84;
const STEEL: u32 = 0x03a4a8ac;
const DARK: u32 = 0x03694a36;
const GRIP: u32 = 0x03567b70;
const RATE: f32 = -0.076;
const RING: usize = 108;
const LEAVES: usize = 10;
const MODULE: f32 = 0.04968;
const DISTANCE: f32 = MODULE * (RING + LEAVES) as f32 * 0.5 + 0.003;
const ROTOR_Y: f32 = 0.455;

pub(super) fn power() -> f32 {
    RATE
}

fn tooth(b: &mut Builder, p: Vec3, a: f32, bias: u32, small: bool) {
    let d = rad(a);
    let x = Y.cross(d);
    let ink = if small { STEEL } else { BRASS };
    let pitch = MODULE * 0.5 * if small { LEAVES as f32 } else { RING as f32 };
    let flank = if small {
        [(-0.061, 0.043), (-0.016, 0.036), (0.018, 0.029), (0.038, 0.016)]
    } else {
        [(-0.061, 0.051), (-0.025, 0.042), (0.026, 0.024), (0.044, 0.014)]
    };
    let half = if small { 0.041 } else { 0.053 };
    let v = |i: usize, sign: f32| p + d * (pitch + flank[i].0) + x * (flank[i].1 * sign);
    for i in 0..3 {
        let j = i + 1;
        for sign in [-1., 1.] {
            let u = Y * half * sign;
            let f = v(i, sign);
            let g = v(j, sign);
            let n = Y.cross(g - f).normalize() * sign;
            b.poly(&[f + u, g + u, g - u, f - u], n, tint(ink, 0.81) + bias);
            b.poly(
                &[v(i, -1.) + u, v(i, 1.) + u, v(j, 1.) + u, v(j, -1.) + u],
                Y * sign,
                tint(ink, 0.918 + i as f32 * 0.109) + bias,
            );
        }
    }
    let (l, h) = (v(3, -1.), v(3, 1.));
    b.poly(&[l - Y * half, h - Y * half, h + Y * half, l + Y * half], d, tint(ink, 1.098) + bias);
}

pub(super) fn rim(b: &mut Builder, p: Vec3, bias: u32) {
    for j in 0..RING {
        let a = circle(j, RING);
        tooth(b, p, a, bias, false);
        if j % 3 == 0 {
            let q = p + rad(a) * 2.548 + Y * 0.119;
            b.pin(q, Y * 0.025, 0.038, OXIDE + bias);
            b.pin(q + Y * 0.023, Y * 0.024, 0.028, GILT + bias);
        }
    }
}

fn arbor(b: &mut Builder, p: Vec3, a: f32, bias: u32) {
    // The openings in the wheel are real. Darkened silver on the faces,
    // cut through to the stone bed beneath. The small sun is fixed.
    let d = rad(a);
    let x = Y.cross(d);
    for j in 0..LEAVES {
        // Take up most of the play on the driving side, leaving enough
        // clearance at the tips for the quantisation of the mesh.
        let angle = a + circle(j, LEAVES) + 0.029;
        tooth(b, p, angle, bias, true);
        if j % 2 == 0 {
            let stem = rad(angle);
            let q = p + stem * 0.127;
            b.bx(q, glam::vec3(0.035, 0.059, 0.142), angle, OXIDE + bias);
            b.beam(q + Y * 0.028 - stem * 0.061, q + Y * 0.028 + stem * 0.047, 0.014, GILT + bias);
        }
    }
    b.ring(p, 0.173, 0.052, 0.082, 40, OXIDE + bias);
    for sign in [-1., 1.] {
        b.ring(p + Y * 0.043 * sign, 0.161, 0.013, 0.007, 40, GILT + bias);
    }
    b.drum(p - Y * 0.057, 0.081, 0.114, 20, BRASS + bias);
    b.drum(p - Y * 0.058, 0.071, 0.135, 20, DARK + bias);
    // The lower bearing and fitted foot tie the shaft into the dark sill.
    let sill = p - Y * 0.157 + d * 0.043;
    b.drum(sill, 0.217, 0.026, 24, OAK);
    b.drum(sill + Y * 0.024, 0.183, 0.023, 24, BRASS);
    b.drum(p - Y * 0.116, 0.105, 0.066, 20, DARK);
    b.drum(p - Y * 0.083, 0.059, 0.229, 16, GILT);
    b.drum(p + Y * 0.061, 0.085, 0.027, 20, OXIDE);
    let hub = p + Y * 0.145;
    b.drum(hub - Y * 0.039, 0.113, 0.096, 32, GRIP);
    b.ring(hub + Y * 0.044, 0.107, 0.028, 0.047, 32, GILT);
    b.drum(hub + Y * 0.066, 0.089, 0.023, 24, SAPPHIRE);
    b.ring(hub + Y * 0.084, 0.077, 0.013, 0.023, 24, BRASS);
    super::silversmith::sapphire(b, hub + Y * 0.083, x * 0.066, d * 0.066, Y * 0.039);
    for s in [-1., 1.] {
        let heel = OBS + rad(a + s * 0.262) * 2.947 + Y * 0.672;
        let tip = hub + x * s * 0.085;
        let half = tip.lerp(heel, 0.54) - d * 0.048;
        b.beam(heel, half, 0.073, OXIDE);
        b.beam(half, tip, 0.073, OXIDE);
        for (left, right) in [(heel, half), (half, tip)] {
            b.beam(left + Y * 0.036, right + Y * 0.036, 0.018, GILT);
            b.beam(left + d * 0.033, right + d * 0.033, 0.017, BRASS);
        }
        b.pin(half - Y * 0.035, Y * 0.081, 0.061, BRASS);
        b.pin(half + Y * 0.042, Y * 0.024, 0.04, SAPPHIRE);
        b.pin(half + Y * 0.061, Y * 0.021, 0.026, GILT);
    }
}

// Called last, as slot 7 carries the northeast reference origin and the
// other origins are its reflections. Directions are never reflected.
pub(super) fn install(b: &mut Builder) {
    assert_eq!(b.walk.wheels.len(), 7);
    let saved = b.sanctuary;
    b.sanctuary = false;
    let ink = (30 + 4 * 7) << 24;
    let axis = |a: f32| OBS + Y * ROTOR_Y + rad(a) * DISTANCE;
    b.walk.wheels.push((game(axis(FRAC_PI_4)), game(Y), -RATE * RING as f32 / LEAVES as f32));
    for j in 0..4 {
        let a = FRAC_PI_4 + circle(j, 4);
        arbor(b, axis(a), a, ink);
    }
    b.sanctuary = saved;
}
