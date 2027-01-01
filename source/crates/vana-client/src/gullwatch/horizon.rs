//! Things that move at the edge of an island. The boat and birds are original
//! low-poly meshes. Palette codes tell the zone shader which local motion to use.
use super::{islands::*, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
fn sailing(c: u32) -> u32 {
    c + (64 << 24)
}

fn cutter(b: &mut Builder, p: Vec3) {
    // A double-ended courier with a ribbed, moon-white lift envelope, outriggers
    // and a blue mail signal. All pieces use one rigid transform in gw_motion.
    let timber = sailing(WOOD);
    let gold = sailing(TRIM);
    let teal = sailing(TILE);
    let light = sailing(GLOW);
    let dark = sailing(SLATE);
    let at = |x: f32, y: f32, z: f32| {
        let t = (1. - x * x).max(0.).sqrt();
        p + vec3(x * 9.7, 1.67 * x.powi(4) + y * t, z * t * 2.05)
    };
    let balloon = |x: f32, a: f32| {
        let k = (1. - x * x).max(0.).sqrt();
        p + vec3(x * 12.1 - 0.97, 10.3 + a.cos() * 3.27 * k, a.sin() * 3.4 * k)
    };
    for i in 0..28 {
        let x0 = -1. + i as f32 / 14.;
        let x1 = x0 + 1. / 14.;
        for s in [-1., 1.] {
            for (a, h, c) in
                [(0., -2.4, dark), (0.6, -1.65, timber), (0.95, -0.57, gold), (0.99, -0.43, teal), (1., -0.08, gold)]
            {
                let (a1, h1) = if a == 0. {
                    (0.6, -1.65)
                } else if a < 0.95 {
                    (0.95, -0.57)
                } else if a < 0.99 {
                    (0.99, -0.43)
                } else if a < 1. {
                    (1., -0.08)
                } else {
                    (1., 0.)
                };
                b.poly(
                    &[at(x0, h, s * a), at(x1, h, s * a), at(x1, h1, s * a1), at(x0, h1, s * a1)],
                    (Z * s - Y * 0.56).normalize(),
                    c,
                );
            }
            b.beam(at(x0, 0.77, s), at(x1, 0.77, s), 0.075, gold);
            b.beam(at(x0, 0., s), at(x0, 0.77, s), 0.084, timber);
            if i > 0 && i < 27 {
                let post = at(x0, 0.72, s);
                b.drum(post, 0.068, 0.065, 8, gold);
                b.beam(at(x0, 0.302, s), at(x1, 0.302, s), 0.031, dark);
                b.beam(at(x0, -0.397, s), at(x1, -0.397, s), 0.027, gold);
            }
            if i % 2 == 0 {
                b.crystal(at(x0, -0.99, s * 0.91), 0.137, 0.34, sailing(LIGHT));
            }
            if (3..=25).contains(&i) && i % 4 == 2 {
                let top = balloon(x0, PI - s * 0.86);
                b.beam(at(x0, 0., s), top, 0.067, dark);
                b.beam(at(x0, 0., s * 0.71), top, 0.044, gold);
            }
        }
        b.poly(&[at(x0, 0., -1.), at(x0, 0., 1.), at(x1, 0., 1.), at(x1, 0., -1.)], Y, timber);
    }
    super::mail::cabin(b, p);
    super::rigging::envelope(b, p);
    for side in [-1., 1.] {
        super::rigging::fin(b, p, side);
    }
    b.beam(p + X * 8.4, p + X * 12.3 + Y * 2.3, 0.174, gold);
    b.crystal(p + X * 12.29 + Y * 1.95, 0.21, 0.74, light);
    b.beam(p - X * 8.2, p - X * 8.2 + Y * 4.83, 0.153, gold);
    b.poly(&[p - X * 8.2 + Y * 4.83, p - X * 12.1 + Y * 4.36, p - X * 8.2 + Y * 3.69], Z, sailing(BANNER));
}
pub fn build(b: &mut Builder, rng: &mut Rng) {
    let pool = QUAY + vec3(9.8, 0., -0.6);
    b.block(pool, 1.65, 0.41);
    b.drum(pool, 1.68, 0.132, 48, SLATE);
    b.drum(pool + Y * 0.121, 1.629, 0.24, 48, STONE);
    b.frieze(pool + Y * 0.138, 1.636, 0.214, 48, super::atelier::BRAID, 24.);
    b.ring(pool + Y * 0.37, 1.579, 0.198, 0.132, 48, STONE);
    b.ring(pool + Y * 0.434, 1.663, 0.048, 0.036, 48, TRIM);
    b.ring(pool + Y * 0.434, 1.477, 0.044, 0.04, 48, TRIM);
    b.border(pool + Y * 0.441, 1.572, 0.143, 48, super::atelier::INLAY, 48.);
    b.drum(pool + Y * 0.357, 1.485, 0.025, 48, WATER);
    for j in 0..16 {
        let a = circle(j, 16);
        let d = rad(a);
        let q = pool + d * 1.584 + Y * 0.436;
        b.bx(q, vec3(0.074, 0.037, 0.24), a, TRIM);
        if j % 4 == 0 {
            b.crystal(q + Y * 0.012, 0.064, 0.103, GLOW);
        }
    }
    b.cask(QUAY + vec3(6.72, 0., -4.14), 0.38);
    b.crate_box(QUAY + vec3(-8.64, 0., -1.44), 0.26, 0.74);
    b.crate_box(QUAY + vec3(-8.72, 0., -2.52), 0.11, 0.97);
    b.crate_box(QUAY + vec3(-8.72, 0.96, -2.52), 0.41, 0.68);
    b.cask(QUAY + vec3(-7.9, 0., -3.69), 0.47);
    super::grotto::build(b, &mut Rng(740001));
    cutter(b, vec3(0., 0., -73.));
    super::gulls::build(b, rng);
    for _ in 0..34 {
        let q = GREEN + rad(rng.range(0., TAU)) * rng.range(1.5, 3.6) + Y * rng.range(1.16, 5.);
        b.crystal(q, 0.014, 0.037, SAND)
    }
}
