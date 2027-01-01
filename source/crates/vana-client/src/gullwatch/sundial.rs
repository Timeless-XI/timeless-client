//! The faces towards the spring carry the same twelve patterns as the
//! floor of the Observatory. The streetward side retains the server crest.
use super::{asterism::CHART, mesh::*};
use glam::Vec3;
use std::f32::consts::TAU;
const WIRE: u32 = 0x03dfa955;
const HINGE: u32 = 0x0368432b;
const BRASS: u32 = 0x03cb9556;
const COBALT: u32 = 0x04133252;
const GLINT: u32 = 0x05bfdfff;
const SHINE: u32 = 0x11ffbc68;
pub(super) fn celestial(b: &mut Builder, center: Vec3, n: Vec3, x: Vec3, y: Vec3, h: f32, i: usize) {
    let r = if h > 0.45 { 0.211 } else { 0.164 };
    let p = center + n * 0.011;
    b.arc(p, x, y, 0.0001, r * 1.052, 0.048, 0., TAU, 32, HINGE);
    b.arc(p + n * 0.023, x, y, 0.0001, r, 0.019, 0., TAU, 32, COBALT);
    for (k, o, w, t, c) in
        [(1.032, 0.013, 0.074, 0.058, WIRE), (0.868, 0.046, 0.022, 0.009, BRASS), (0.801, 0.046, 0.021, 0.004, HINGE)]
    {
        b.arc(p + n * o, x, y, r * (k - w), r * k, t, 0., TAU, 32, c);
    }
    for j in 0..12 {
        let a = circle(j, 12);
        let d = x * a.sin() + y * a.cos();
        let v = x * a.cos() - y * a.sin();
        let u = p + n * 0.048 + d * r * 0.918;
        b.poly(
            &[u - d * r * 0.079, u + v * r * 0.048, u + d * r * 0.069, u - v * r * 0.048],
            n,
            if j % 3 == 0 { GLINT } else { BRASS },
        );
    }
    let path = CHART[i];
    let at = |(a, t): (i8, i8)| p + n * 0.039 + (x * (a as f32) + y * (t as f32)) * r * 0.093;
    for pair in path.windows(2) {
        let a = at(pair[0]);
        let v = at(pair[1]);
        let u = (a - v).cross(n).normalize_or(x) * 0.0033;
        b.poly(&[a - u, a + u, v + u, v - u], n, 0x03e3c174);
    }
    for (j, &step) in path.iter().enumerate() {
        if path[0..j].contains(&step) {
            continue;
        }
        let a = at(step) + n * 0.002;
        let l = if j == 0 { 0.017 } else { 0.0093 };
        b.poly(&[a - x * l, a + y * l, a + x * l, a - y * l], n, if j == 0 { SHINE } else { GLINT });
    }
}
