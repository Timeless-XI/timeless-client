//! Handwork in Hearthmarket. Weighing pans on the gable, a sun dial in
//! the street, bundled cloth, parcels and bowls full of the day's trade.
use super::{
    atelier::*,
    islands::*,
    mesh::*,
    ornament::*,
    town::{self, Id},
};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const OX: u32 = 0x0e4e2720;
const LINEN: u32 = 0x02e5d3b1;
const CORD: u32 = 0x03c6aa73;

fn swag(b: &mut Builder, a: Vec3, v: Vec3, sag: f32, number: usize, c: u32) {
    let d = v - a;
    let x = d.with_y(0.).normalize();
    let z = x.cross(Y);
    let at = |u: f32| a + d * u - Y * (4. * sag * u * (1. - u));
    b.rope(a, v, sag, 0.033);
    for i in 0..number {
        let t = (i as f32 + 0.5) / number as f32;
        let mid = at(t);
        if i == number / 2 {
            b.pendant(mid, 0.126, 0.584, LIGHT);
            continue;
        }
        let u = at(t - 0.337 / number as f32);
        let v = at(t + 0.337 / number as f32);
        let drop = Y * (0.392 + 0.074 * (i as f32 * 1.78).cos()) + z * 0.061;
        let point = mid - drop;
        let pigment = if i % 2 == 0 { c } else { 0x14dfb471 };
        b.poly(&[u, v, point], z, pigment);
        let l = u.lerp(point, 0.163);
        let r = v.lerp(point, 0.163);
        for k in [-1., 1.] {
            b.poly(
                &[
                    l + z * k * 0.008,
                    r + z * k * 0.008,
                    r + z * k * 0.008 - drop * 0.049,
                    l + z * k * 0.008 - drop * 0.049,
                ],
                z * k,
                TRIM,
            );
        }
    }
}
fn basket(b: &mut Builder, p: Vec3, f: Vec3, r: f32, rng: &mut Rng) {
    let x = Y.cross(f);
    b.cone(p, r * 0.71, r, 0.87 * r, 12, OX);
    b.drum(p + Y * r * 0.859, r * 1.037, r * 0.136, 12, TRIM);
    b.frieze(p + Y * r * 0.351, r * 0.966, r * 0.466, 12, BRAID, 6.);
    for i in 0..13 {
        let o = p + Y * r * 0.911 + rad(rng.angle()) * r * rng.range(0.07, 0.831);
        b.tuft(o, rng.range(0.177, 0.627), LEAF, rng);
        b.flower(o, rng.range(0.35, 0.833), if i % 3 == 1 { 0x13ffecb3 } else { 0x13db8263 }, rng);
    }
    for k in [-1., 1.] {
        let o = p + x * k * r * 0.843 + f * r * 0.497;
        b.drift(o + Y * r, f, 0.383, LEAF, rng);
    }
}
fn parcel(b: &mut Builder, p: Vec3, a: f32, w: f32, c: u32) {
    let x = Y.cross(rad(a));
    b.bx(p + Y * w * 0.255, vec3(w, w * 0.503, w * 0.695), a, c);
    b.bx(p + Y * w * 0.259, vec3(w * 0.059, w * 0.522, w * 0.706), a, OX);
    b.bx(p + Y * w * 0.258, vec3(w * 1.012, w * 0.511, w * 0.056), a, OX);
    b.bx(p + Y * w * 0.519 + x * 0.247 * w, vec3(w * 0.231, 0.009, w * 0.31), a + 0.109, LINEN);
    b.drum(p + Y * w * 0.518, w * 0.098, w * 0.028, 10, 0x02aa3532);
}
fn food(b: &mut Builder, o: Vec3, a: f32, rng: &mut Rng) {
    let z = rad(a);
    let x = Y.cross(z);
    for j in 0..3 {
        let q = o + x * (j as f32 - 1.) * 0.83;
        for k in [-1., 1.] {
            b.bx(q + x * k * 0.368 + Y * 0.104, vec3(0.033, 0.128, 0.538), a, OX);
            b.bx(q + z * k * 0.245 + Y * 0.106, vec3(0.702, 0.103, 0.028), a, HONEY);
            b.bx(q + z * k * 0.242 + Y * 0.148, vec3(0.702, 0.021, 0.038), a, OX);
        }
        for i in 0..8 {
            let p = q + x * ((i % 4) as f32 - 1.5) * 0.153 + z * ((i / 4) as f32 - 0.5) * 0.18 + Y * 0.213;
            let d = rad(rng.angle());
            b.beam(p, p + d * 0.012 + Y * 0.068, 0.011, OX);
            b.poly(
                &[p + Y * 0.041, p + d * 0.064 + Y * 0.083, p + d * 0.099 + Y * 0.061, p + d * 0.057 + Y * 0.014],
                Y,
                LEAF,
            );
        }
    }
    // Wicker baskets of darker rolls with a flour-dusted top.
    {
        let p = o + x * 1.939 - Y * 1.006 - z * 0.349;
        b.cask(p, 0.419);
        let p = p + Y * 1.089;
        b.cone(p, 0.322, 0.472, 0.136, 16, WOOD);
        for j in 0..4 {
            b.ring(p + Y * 0.04 * j as f32, 0.331 + 0.043 * j as f32, 0.041, 0.033, 20, CORD);
        }
        for j in 0..8 {
            let d = rad(circle(j, 8));
            let q = p + d * 0.257 + Y * 0.089;
            b.cone(q, 0.086, 0.105, 0.09, 10, 0x02b46931);
            b.cone(q + Y * 0.088, 0.105, 0.042, 0.087, 10, 0x02e39848);
            for t in [-1., 1.] {
                b.box_axes(q + Y * 0.169 + d * t * 0.025, Y.cross(d) * 0.062, Y * 0.008, d * 0.009, LINEN);
            }
        }
    }
}
fn finery(b: &mut Builder, o: Vec3, a: f32) {
    let d = rad(a);
    let x = Y.cross(d);
    for j in 0..4 {
        let p = o + x * (j as f32 * 0.58 - 0.89);
        b.panel(p + Y * 0.187, -x * 0.25, d * 0.217, if j % 2 == 0 { BRAID } else { CANOPY }, 2., 2.);
        b.panel(p + Y * 0.151 + d * 0.227, x * 0.247, Y * 0.033, INLAY, 3., 1.);
        let q = p - Y * 0.438 + d * 0.428;
        let pattern = [BRAID, CANOPY, paint(41), INLAY][j];
        b.panel(q, x * 0.245, Y * 0.401, pattern, 2., 3.);
        b.panel(q - Y * 0.456, x * 0.249, Y * 0.055, if j % 2 == 0 { CANOPY } else { BRAID }, 3., 1.);
        for i in 0..8 {
            let v = q + x * (i as f32 - 3.5) * 0.058 - Y * 0.498;
            b.beam(v, v - Y * 0.076, 0.012, LINEN);
        }
    }
}
fn frontage(b: &mut Builder, p: Vec3, a: f32, exchange: bool, id: Id, rng: &mut Rng) {
    let f = rad(a);
    let x = Y.cross(f);
    let q = p + f * 0.83 + Y * 1.006;
    if exchange {
        let mark = p + Y * 3.39 + f * 1.984;
        for k in [-1., 1.] {
            b.bx(mark + x * k * 0.843, vec3(0.05, 0.967, 0.063), a, TRIM);
            b.bx(mark + Y * k * 0.451, vec3(1.712, 0.044, 0.063), a, TRIM);
            b.panel(mark + x * k * 1.824 - Y * 0.169 - f * 0.134, x * 0.94, Y * 0.12, BRAID, 6., 1.);
            let hook = p + Y * 3.259 + f * 1.411 + x * k * 1.84;
            b.pendant(hook, 0.247, 0.739, LIGHT);
            basket(b, p + x * k * 1.791 + f * 1.49, f, 0.336, rng);
            b.sill(p + x * k * 1.29 + Y * 3.947 - f * 1.098, f, 1.296, rng);
            b.grille(p + x * k * 1.29 + Y * 4.504 - f * 1.058, x * 0.451, Y * 0.492, true);
            for j in 0..3 {
                let h = 0.61 + j as f32 * 0.527;
                let v = p - f * 0.73 + x * k * 2.095 + Y * h;
                b.panel(v, x * 0.218, Y * 0.262, MARQUETRY, 1., 1.);
            }
        }
        let gable = p - f * 1.194 + Y * 5.687;
        b.arc(gable, x, Y, 0.402, 0.458, 0.108, 0., TAU, 32, TRIM);
        b.panel(gable + f * 0.074, x * 0.449, Y * 0.449, ROSACE, 1., 1.);
        b.panel(p + f * 1.45 + Y * 0.009, -x * 2.02, f * 0.219, INLAY, 12., 1.);
    }
    let w = if exchange { 4.66 } else { 3.03 };
    let edge = p + Y * 0.805 + f * 1.176;
    b.panel(
        edge,
        x * w * 0.501,
        Y * 0.053,
        if id == Id::Goods || id == Id::Mender { CANOPY } else { BRAID },
        w * 3.0,
        1.,
    );
    if id != Id::Mender {
        for k in [-1., 1.] {
            let front = p + f * 1.197 + x * (w * 0.5 - 0.104) * k;
            b.bx(front + Y * 0.45, vec3(0.081, 0.794, 0.088), a, OX);
            b.drum(front + Y * 0.159, 0.075, 0.071, 8, TRIM);
            b.drum(front + Y * 0.728, 0.075, 0.059, 8, TRIM);
        }
    }
    if id == Id::Goods {
        food(b, q, a, rng);
    }
    if id == Id::Mender {
        finery(b, q, a);
    }
    if id == Id::Mog {
        let v = q + x * 0.646;
        parcel(b, v, a + 0.153, 0.504, 0x02d8b481);
        parcel(b, v - x * 1.058, a - 0.082, 0.371, 0x02b98058);
    }
    if id == Id::Tools {
        for j in 0..5 {
            let k = q - x * 0.734 + Y * 0.402 + f * 0.103 + x * 0.162 * (j as f32 - 2.);
            b.beam(k, k + f * 0.043 - Y * 0.156, 0.012, CORD);
            b.arc(k + f * 0.046 - Y * 0.153, x, Y, 0.033, 0.047, 0.023, PI * 0.5, PI, 9, TRIM);
        }
        let p = q - f * 0.077 - x * 0.021 + Y * 0.012;
        for j in 0..4 {
            b.ring(p + Y * 0.047 * j as f32, 0.166, 0.057, 0.056, 16, CORD);
        }
    }
}
pub fn dress(b: &mut Builder, rng: &mut Rng) {
    for pt in town::points() {
        let Some((a, ..)) = pt.person else { continue };
        if matches!(pt.id, Id::Goods | Id::Mender | Id::Mog | Id::Exchange | Id::Tools) {
            frontage(b, pt.p, a, pt.id == Id::Exchange, pt.id, rng);
        }
    }
    let q = MARKET + Y * 0.026;
    b.panel(q, Vec3::X * 3.348, -Vec3::Z * 3.348, paint(46), 1., 1.);
    b.border(q, 3.37, 0.28, 72, BRAID, 46.);
    b.band(q, 3.641, 0.066, 72, TRIM);
    for i in 0..4 {
        let d = rad(circle(i, 4) + PI * 0.25);
        for side in [-1., 1.] {
            let x = Y.cross(d) * side;
            b.poly(&[q + d * 3.7, q + d * 3.92, q + d * 3.7 + x * 0.124], Y, if side < 0. { SLATE } else { TRIM });
        }
    }
    for k in [-1., 1.] {
        let post = MARKET + vec3(3.45, 0., 5.66 * k);
        let tip = post + Y * 5.31;
        b.drum(post, 0.219, 0.439, 10, SLATE);
        b.drum(post + Y * 0.413, 0.243, 0.132, 10, TRIM);
        b.cone(post + Y * 0.516, 0.118, 0.069, 4.864, 8, OX);
        b.drum(tip, 0.173, 0.102, 10, TRIM);
        b.crystal(tip + Y * 0.089, 0.091, 0.319, HONEY);
        b.block(post, 0.195, 5.64);
        basket(b, post, Vec3::X, 0.507, rng);
        let u = MARKET + vec3(-8.299, 5.02, 2.289 * k);
        swag(b, tip, u, 1.076, 15, if k > 0. { 0x14784f37 } else { 0x14386c76 });
    }
    swag(b, MARKET + vec3(3.45, 5.31, -5.66), MARKET + vec3(3.45, 5.31, 5.66), 0.853, 17, 0x14536881);
}
