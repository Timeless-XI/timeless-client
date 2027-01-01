//! Survey frame over the old parapet at the Far Step. The brass scale
//! is centred on the actual direction of the mill, including elevation.
use super::{
    islands::{MEADOW, PASTURE},
    mesh::*,
};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const BRASS: u32 = 0x03bd975b;
const OLD: u32 = 0x035e826d;
const GUN: u32 = 0x04445356;
const PEARL: u32 = 0xf3d9ded1;

pub fn build(b: &mut Builder, rng: &mut Rng) {
    let eye = MEADOW + vec3(-0.7, 3.4, 8.14);
    let view = (PASTURE + Y * 2. - eye).normalize();
    let x = Y.cross(view).normalize();
    let y = view.cross(x);
    let pivot = eye + view * 5.166;
    let point = |a: f32| x * a.sin() + y * a.cos();
    let along = -view;
    let yaw = view.x.atan2(view.z);
    for k in [-1., 1.] {
        let u = MEADOW + x * k * 2.106 + Vec3::Z * 7.61;
        b.wall(u, 0.817, 0.641, 1.71, yaw);
        for (t, r, c) in [(0., 0.546, SLATE), (0.171, 0.493, STONE), (0.721, 0.387, OLD), (0.831, 0.351, TRIM)] {
            b.drum(u + Y * t, r, if t == 0.171 { 0.587 } else { 0.163 }, 10, c);
        }
        let pin = pivot + x * k * 1.643;
        let elbow = pin - y * 1.981;
        let foot = u + Y * 0.944;
        b.beam(foot, elbow, 0.176, GUN);
        b.beam(foot, pin, 0.106, OLD);
        b.beam(elbow, pin, 0.116, TRIM);
        b.beam(foot - Y * 0.584, elbow, 0.104, GUN);
        b.pin(pin + along * 0.111, view * 0.211, 0.157, BRASS);
        b.pin(pin + along * 0.094, along * 0.098, 0.088, OLD);
        let contact = pin.lerp(foot, 0.53);
        b.beam(contact, elbow, 0.056, BRASS);
        b.beam(foot, foot + Y * 0.776, 0.103, GUN);
        b.crystal(foot + Y * 0.693, 0.091, 0.247, BRASS);
        b.arc(pivot, x, y, 1.579, 1.679, 0.121, k * PI * 0.5 - 1.011, 2.022, 36, GUN);
        b.arc(pivot + along * 0.067, x, y, 1.597, 1.627, 0.031, k * PI * 0.5 - 1.231, 2.462, 40, BRASS);
    }
    b.arc(pivot, x, y, 1.479, 1.522, 0.089, 0., TAU, 80, OLD);
    b.arc(pivot, x, y, 1.454, 1.484, 0.101, 0., TAU, 80, BRASS);
    for i in 0..96 {
        let d = point(circle(i, 96));
        let u = pivot + along * 0.041;
        let major = i % 8 == 0;
        let len = if major {
            0.159
        } else if i % 4 == 0 {
            0.081
        } else {
            0.036
        };
        b.beam(
            u + d * 1.468,
            u + d * (1.468 - len),
            if major { 0.021 } else { 0.011 },
            if major { PEARL } else { BRASS },
        );
        if major {
            b.pin(pivot + d * 1.503, along * 0.086, 0.041, BRASS);
        }
    }
    for i in 0..9 {
        let d = point(PI + (i as f32 - 4.) * PI / 12.);
        let depth = rng.range(0.021, 0.031);
        let r = rng.range(0.039, 0.069);
        b.pin(pivot + d * 1.419, along * depth, r, OLD);
        b.pin(pivot + d * 1.419 + along * depth, along * 0.022, r * 0.633, 0x1295d7eb);
    }
    let top = pivot + y * 1.524;
    b.arc(top, x, y, 0.131, 0.192, 0.083, 0., TAU, 16, BRASS);
    b.pin(top, along * 0.08, 0.177, GUN);
    super::asterism::seal(b, top + along * 0.089, along, x, y, 0.104);
}
