//! The calendar inside the rim of the oculus. Twelve silvered phases
//! and seven divisions apiece. The little index is lit by the same value
//! as the moon over the village. No new clock and no player state.
use super::{atelier::paint, islands::OBS, mesh::*};
use glam::Vec3;
use std::f32::consts::TAU;
const Y: Vec3 = Vec3::Y;
const BLACK: u32 = 0x04253743;
const GOLD: u32 = 0x03e3b663;
const AZURE: u32 = 0x0432546a;
const BRONZE: u32 = 0x0396784f;
const STEEL: u32 = 0xf3abc3d2;
fn dial(b: &mut Builder, q: Vec3, x: Vec3, y: Vec3, n: Vec3, w: f32, i: usize) {
    let at = q + n * w * 0.214;
    let x = x * w;
    let y = y * w;
    let a = 188. + (i * 2) as f32;
    b.mapped(
        &[at - x - y, at + x - y, at + x + y, at - x + y],
        n,
        paint(38),
        &[[a, 0.], [a + 1., 0.], [a + 1., 1.], [a, 1.]],
    );
    let u = x.normalize();
    let v = y.normalize();
    for (r, t, s, h, c) in [
        (1.006, 1.172, 0.057, 0.27, BRONZE),
        (1.071, 1.187, 0.186, 0.09, BLACK),
        (0.939, 1.031, 0.209, 0.107, GOLD),
        (1.167, 1.224, 0.071, 0.069, STEEL),
    ] {
        b.arc(q + n * w * s, u, v, w * r, w * t, w * h, 0., TAU, 32, c);
    }
    for j in 0..12 {
        let a = circle(j, 12);
        let foot = q + x * (1.118 * a.cos()) + y * (1.118 * a.sin()) + n * 0.251 * w;
        b.pin(foot, n * 0.059 * w, w * 0.031, GOLD);
    }
}
pub(super) fn roof(b: &mut Builder) {
    let at = OBS + Y * 16.811;
    b.ring(at, 2.732, 0.582, 0.042, 144, BLACK);
    for (r, w, h, c) in [
        (2.437, 0.033, 0.041, BRONZE),
        (2.482, 0.013, 0.043, STEEL),
        (2.987, 0.031, 0.014, GOLD),
        (3.042, 0.041, 0.077, BRONZE),
    ] {
        b.ring(at - Y * 0.026, r, w, h, 144, c);
    }
    for i in 0..12 {
        let a = circle(i, 12);
        let d = rad(a);
        let x = Y.cross(d);
        let q = at + d * 2.723 - Y * 0.049;
        let tooth = |t: f32, v: f32| {
            let angle = a + circle(1, 12) * t;
            let curl = (t * std::f32::consts::PI).sin();
            let r = 2.714 + v * (0.173 - 0.167 * curl * curl);
            at + rad(angle) * r - Y * (0.029 + v * 0.002)
        };
        for k in [-1., 1.] {
            for j in 1..13 {
                let seed = j as f32 / 14.;
                b.beam(tooth(seed, k), tooth(seed + 1. / 14., k), 0.017, if k < 0. { GOLD } else { BRONZE });
            }
        }
        b.pin(q + d * 0.004, -Y * 0.012, 0.237, AZURE);
        dial(b, q - Y * 0.021, x, d, -Y, 0.194, i);
        // Applied teeth. The shader highlights the tooth selected by
        // Vana'diel's 84-day lunar clock, even across a change of day.
        for j in 0..7 {
            let day = i * 7 + j;
            let h = circle(day, 84);
            let f = rad(h);
            let u = Y.cross(f);
            let p = at + f * 2.431 - Y * 0.083;
            b.box_axes(p, u * 0.041, Y * 0.026, f * 0.082, if j == 0 { GOLD } else { BRONZE });
            let off = 224. + 2. * day as f32;
            let w = u * 0.031;
            let z = f * 0.057;
            let o = p - Y * 0.027;
            b.mapped(
                &[o - w - z, o + w - z, o + w + z, o - w + z],
                -Y,
                paint(38),
                &[[off, 0.], [off + 1., 0.], [off + 1., 1.], [off, 1.]],
            );
        }
    }
}
pub(super) fn badges(b: &mut Builder, q: Vec3, x: Vec3, d: Vec3, side: f32) {
    let p = q - d * 0.067;
    if side > 0. {
        // The larger silver disc above is indexed in seven-day steps.
        // Here, on the left as you ascend, it is always tonight's moon.
        dial(b, p, -x, Y, -d, 0.119, 12);
    } else {
        b.arc(p, x, Y, 0.146, 0.171, 0.031, 0., TAU, 32, STEEL);
        b.pin(p, -d * 0.018, 0.083, BRONZE);
        b.pin(p - d * 0.018, -d * 0.018, 0.065, GOLD);
        b.pin(p - d * 0.037, -d * 0.004, 0.045, 0x11ffce72);
        for i in 0..16 {
            let a = circle(i, 16);
            let v = Y * a.cos() + x * a.sin();
            let u = x * a.cos() - Y * a.sin();
            let end = p + v * if i % 2 == 0 { 0.149 } else { 0.121 };
            let r = p + v * 0.073 - d * 0.013;
            b.poly(&[r + u * 0.011, end, r - u * 0.011], -d, if i % 2 == 0 { GOLD } else { BRONZE });
        }
    }
    for k in [-1., 1.] {
        let end = p + Y * k * 0.623 + d * 0.043;
        let peg = p + Y * k * 0.251 + d * 0.027;
        b.beam(peg, end, 0.014, GOLD);
        let tip = p + Y * k * 0.359 + d * 0.039;
        b.box_axes(tip, (Y + x) * 0.048, (Y - x) * 0.048, d * 0.022, BRONZE);
        b.box_axes(tip - d * 0.027, (Y + x) * 0.031, (Y - x) * 0.031, d * 0.008, AZURE);
        b.pin(tip - d * 0.039, -d * 0.021, 0.021, STEEL);
    }
}
