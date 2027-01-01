//! The Everglass is a separate walkable room across the threshold, not a painted vista.
use super::{islands::OBS, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const ENAMEL: u32 = 0x04263954;
pub fn build(b: &mut Builder, rng: &mut Rng, star: &super::everglass::Star) {
    let p = OBS;
    b.isle(p, 17.8, ENAMEL, true, rng);
    super::scriptorium::roof_spine(b);
    super::scriptorium::stair(b);
    super::scriptorium::platform(b);
    super::regalia::dress(b);
    for j in 0..96 {
        let d = rad(circle(j, 96));
        let x = Y.cross(d);
        let q = p + d * 8.86 + Y * 0.035;
        let s = if j % 8 == 0 {
            0.61
        } else if j % 4 == 0 {
            0.371
        } else {
            0.139
        };
        let w = if j % 8 == 0 { 0.089 } else { 0.029 };
        b.poly(&[q - x * w, q + d * s, q + x * w, q - d * s], Y, if j % 8 == 0 { 0xf3b4d7f3 } else { 0x046987ab });
    }
    for (rr, w, c) in [
        (3.213, 0.024, 0x03715936),
        (3.526, 0.046, 0x03856942),
        (4., 0.117, 0x01847665),
        (6.8, 0.038, TRIM),
        (9.82, 0.13, TRIM),
        (10.1, 0.029, 0x03675747),
        (13.3, 0.13, TRIM),
        (14., 0.61, 0x01857968),
        (15., 0.073, 0x035f7873),
        (16.3, 0.46, TRIM),
    ] {
        b.band(p + Y * 0.018, rr, w, 96, c);
    }
    super::bearing::pedestal(b);
    super::everglass::place(b, star, 0, rng);
    super::silversmith::mount(b);
    super::armillary::armillary(b);
    super::vault::fit(b);
    super::vault::dust(b);
    super::regalia::return_arch(b);
    for i in 0..12 {
        let a = circle(i, 12) + PI / 12.;
        let d = rad(a);
        let q = p + d * 11.6;
        super::asterism::inlay(b, i);
        super::bearing::lectern(b, q, a, i);
        super::everglass::place(b, star, i + 1, rng);
        for j in 0..=i {
            let a = a + (j as f32 - 0.5 * i as f32) * 0.019;
            b.bx(p + rad(a) * 12.94 + Y * 0.015, vec3(0.074, 0.018, 0.25), a, TRIM);
        }
    }
    super::study::furnish(b);
    let exit = p + Vec3::Z * 13.;
    b.wheel(exit + Y * 0.125, 0., 2.23, PI * 0.5);
    super::quartz::threshold(b);
    super::returning::quadrant(b);
    for _ in 0..330 {
        let pos = p + rad(rng.angle()) * rng.range(4., 16.) + Y * rng.range(0.15, 13.);
        b.crystal(pos, 0.009, rng.range(0.014, 0.031), SAND);
    }
    super::relic::build(b);
    // Long dead atolls, broken sections of a much earlier sky chart.
    for i in 0..21 {
        let a = circle(i, 21) + 0.31;
        if a.cos() > 0.95 || a.cos() < -0.96 {
            continue;
        }
        let d = rad(a);
        let origin = p + d * rng.range(58., 126.) + Y * rng.range(-36., 21.);
        if i % 3 == 1 {
            let r = rng.range(8., 17.);
            super::remains::remnants(b, origin, a, r, i);
        }
        for j in 0..9 {
            let at = origin + rad(rng.angle()) * rng.range(1.5, 9.) + Y * rng.range(-6., 7.);
            let s = if j == 0 { rng.range(2., 5.) } else { rng.range(0.3, 1.41) };
            let height = rng.range(1.1, 2.12);
            if j < 4 || i % 3 == 2 {
                super::remains::shard(b, at, s * height * 0.548, 13 * i + j);
            }
        }
    }
}
