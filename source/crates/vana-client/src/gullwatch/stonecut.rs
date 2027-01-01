//! Courses for the first observatory and the later houses built from its stone.
//! Centre at the foot. Full dimensions throughout, like Builder::bx.
use super::mesh::*;
use glam::{Vec2, Vec3, vec2};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;

impl Builder {
    // Cut corners and battered sides, with cap and soffit. Used for the
    // chamfers that catch raking light at human eye height.
    pub fn hewn(&mut self, p: Vec3, a: f32, low: Vec2, high: Vec2, h: f32, chamfer: f32, c: u32) {
        let z = rad(a);
        let x = Y.cross(z);
        let oct = |p: Vec3, d: Vec2| {
            let w = 0.5 * d.x;
            let v = 0.5 * d.y;
            let q = chamfer.min(w * 0.87).min(v * 0.87).max(0.0001);
            [
                p + x * (w - q) + z * v,
                p + x * w + z * (v - q),
                p + x * w - z * (v - q),
                p + x * (w - q) - z * v,
                p - x * (w - q) - z * v,
                p - x * w - z * (v - q),
                p - x * w + z * (v - q),
                p - x * (w - q) + z * v,
            ]
        };
        let bot = oct(p, low);
        let top = oct(p + Y * h, high);
        for i in 0..8 {
            let j = (i + 1) % 8;
            self.face(&[bot[i], bot[j], top[j], top[i]], c);
        }
        self.poly(&top, Y, c);
        self.poly(&bot, -Y, c);
    }
    pub fn course(&mut self, p: Vec3, a: f32, h: f32, w: f32, d: f32, chamfer: f32, c: u32) {
        let v = vec2(w, d);
        self.hewn(p, a, v, v, h, chamfer, c);
    }
    // Extrude a cut block lying in the springing plane. Winding is allowed
    // to reverse between the two sides of a vault.
    pub fn ashlar(&mut self, points: [Vec3; 4], half: Vec3, c: u32) {
        let mid = points.iter().copied().sum::<Vec3>() * 0.25;
        let n = half.normalize();
        self.poly(&points.map(|q| q + half), n, c);
        self.poly(&points.map(|q| q - half), -n, c);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let u = points[i];
            let v = points[j];
            let edge = (v - u).cross(n).normalize_or_zero();
            let sign = edge.dot(u - mid).signum();
            self.poly(&[u - half, v - half, v + half, u + half], edge * sign, c);
        }
    }
    // Two-centred pointed arch, made of individually jointed voussoirs.
    // Centre at spring line. The opening width is twice 'r'. Rise is
    // independently controlled by the eccentricity of the two centres.
    pub fn ogive(
        &mut self,
        p: Vec3,
        a: f32,
        r: f32,
        e: f32,
        belt: f32,
        depth: f32,
        count: usize,
        main: u32,
        seed: usize,
    ) {
        let z = rad(a);
        let x = Y.cross(z);
        let path = |s: f32, t: f32, offset: f32| {
            let rr = r + e + offset;
            let phase = (e / rr).acos() * t;
            p + x * s * (rr * phase.cos() - e) + Y * (rr * phase.sin())
        };
        for side in [-1., 1.] {
            for i in 0..count {
                let t = i as f32 / count as f32;
                let u = (i + 1) as f32 / count as f32;
                let gap = 0.009 / count as f32;
                let factor = (i * 41 + seed * 7 + if side < 0. { 13 } else { 0 }) % 9;
                for (bottom, thickness, halfwidth, c) in [
                    (0., belt * 0.178, depth * 0.568, tint(main, 1.13)),
                    (belt * 0.178, belt * 0.661, depth * 0.486, tint(main, 0.849 + factor as f32 * 0.029)),
                    (belt * 0.839, belt * 0.161, depth * 0.521, tint(main, 0.93)),
                ] {
                    let d = if i == count - 1 { 0.046 * r } else { 0. };
                    let t = t + gap;
                    let u = if i + 1 == count { 1. } else { u - gap };
                    let q = [
                        path(side, t, bottom),
                        path(side, u, bottom),
                        path(side, u, bottom + thickness),
                        path(side, t, bottom + thickness),
                    ];
                    self.ashlar(q, z * (halfwidth + d), c);
                }
                if r > 1.35 {
                    for (line, c) in [(belt * 0.243, 0x034c453b), (belt * 0.772, TRIM)] {
                        let start = path(side, t, line) - z * depth * 0.495;
                        let end = path(side, u, line) - z * depth * 0.495;
                        self.beam(start, end, belt * 0.069, c);
                    }
                }
            }
        }
    }
    // Edge-on hinge pins and nails that can sit on a sloped face.
    pub fn pin(&mut self, p: Vec3, axis: Vec3, r: f32, c: u32) {
        let n = axis.normalize();
        let x = n.any_orthonormal_vector();
        let z = x.cross(n);
        let point = |i: usize| {
            let a = i as f32 * PI / 3.;
            (x * a.sin() + z * a.cos()) * r
        };
        let mut end = [Vec3::ZERO; 6];
        for i in 0..6 {
            let v = point(i);
            let w = point(i + 1);
            end[i] = p + axis + v * 0.811;
            self.poly(&[p + v, p + w, p + axis + w * 0.811, end[i]], (v + w + n * r * 0.33).normalize(), c);
        }
        self.poly(&end, n, c);
    }
}
