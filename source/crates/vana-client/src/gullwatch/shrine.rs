//! Twelve walkable brass and stone inlays around the spring.
use super::{islands::GREEN, mesh::*};
use glam::Vec3;
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const R: f32 = 5.789;
const HONEY: u32 = 0x03dca65f;
const GILT: u32 = 0x03bd935e;
const MALACHITE: u32 = 0x034a7465;
const SHALE: u32 = 0x04536061;
const SMOKE: u32 = 0x04314148;
pub fn base(i: usize) -> (Vec3, f32) {
    let a = circle(i, 12) + PI / 12.;
    (GREEN + rad(a) * R, a)
}
fn plinth(b: &mut Builder, q: Vec3, a: f32, i: usize) {
    let d = rad(a);
    let x = Y.cross(d);
    let centre = q + Y * 0.048;
    b.drum(q + Y * 0.012, 0.672, 0.019, 36, SHALE);
    b.drum(q + Y * 0.031, 0.585, 0.008, 36, SMOKE);
    for (r, w, metal) in [(0.625, 0.026, GILT), (0.56, 0.012, HONEY), (0.504, 0.023, MALACHITE)] {
        b.arc(centre, x, d, r, r + w, 0.007, 0., 2. * PI, 48, metal);
    }
    for k in 0..12 {
        let u = rad(a + circle(k, 12));
        b.box_axes(centre + u * 0.603, Y.cross(u) * 0.009, Y * 0.005, u * 0.019, HONEY);
    }
    super::asterism::cartouche(b, centre + Y * 0.007, d, 0.565, i);
}
pub fn build(b: &mut Builder) {
    let lo = b.walk.blocks.len();
    for i in 0..12 {
        let (q, a) = base(i);
        plinth(b, q, a, i);
    }
    b.walk.stones = lo..b.walk.blocks.len();
}
