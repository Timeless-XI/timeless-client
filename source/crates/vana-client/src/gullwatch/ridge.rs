//! The fault runs through the coast under the streets. Where it breaks
//! through, water and trees reach up to meet the older stonework.
use super::{atelier::*, hills::*, islands::*, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const X: Vec3 = Vec3::X;

fn cypress(b: &mut Builder, p: Vec3, h: f32, rng: &mut Rng) {
    b.cone(p, h * 0.041, h * 0.013, h * 0.79, 7, 0x0e533424);
    let c = 0x08396945;
    let bend = rad(rng.angle()) * 0.091 * h;
    for j in 0..9 {
        let a = j as f32 * 0.089;
        let w = h * (0.087 + 0.029 * (a * 5.).sin()) * (1. - a * 0.46);
        let o = p + Y * (0.174 + a) * h + bend * a * a;
        b.cone(o, w, w * 0.71, h * 0.088, 8, tint(c, 1. + a * 0.31));
        for i in 0..9 {
            let d = rad(circle(i, 9) + 0.3 * j as f32);
            let x = Y.cross(d);
            let q = o + d * w * 0.581;
            let tip = Y * h * rng.range(0.085, 0.178) + d * w * (0.62 - a * 0.56);
            b.spray(q, x * w * 0.53, tip, (d + Y * 0.833).normalize(), tint(c, rng.range(0.71, 1.48) + a * 0.313));
        }
    }
    b.cone(p + Y * h * 0.949 + bend * 0.583, h * 0.063, 0., h * 0.136, 7, tint(c, 1.3));
}
fn ledges(b: &mut Builder, p: Vec3, a: f32, count: i32, r: f32, rng: &mut Rng) {
    let d = rad(a);
    let x = Y.cross(d);
    for i in 0..count {
        let u = i as f32 - (count - 1) as f32 * 0.5;
        let top =
            p + x * u * r * 1.223 + d * r * rng.range(-0.253, 0.4) - Y * ((u * 0.68).powi(2) + rng.range(0., 1.316));
        let w = r * rng.range(0.91, 1.287);
        let h = r * rng.range(2.32, 5.197);
        let foot = top - Y * h;
        b.outcrop(foot, vec3(w, h, w * 1.23), a, BASALT, Some(MOSS), rng);
        b.cone(foot + Y * h * 0.179, w * 0.863, w * 0.122, -w * rng.range(1.29, 3.766), 8, tint(BASALT, 0.7));
        for _ in 0..4 {
            let e = rad(rng.angle());
            let q = foot + e * w * 0.821 + Y * 0.27 * h;
            b.cone(q, w * 0.207, w * 0.041, -h * rng.range(0.37, 0.97), 5, tint(BASALT, rng.range(0.46, 0.927)));
        }
        for k in [-1., 1.] {
            let lip = top + x * u * 0.091 + d * w * 0.877 * k - Y * 0.348;
            b.drift(lip, d * k, rng.range(1.327, 5.72), LEAF, rng);
            for _ in 0..7 {
                let t = top + rad(rng.angle()) * rng.range(0.17, 0.42) * w - Y * 0.294;
                b.tuft(t, rng.range(0.72, 1.71), tint(LEAF, rng.range(0.713, 1.41)), rng);
            }
        }
        if i % 2 == 0 {
            cypress(b, top - Y * 0.69, rng.range(2.422, 5.475), rng);
        }
    }
}
fn undergarden(b: &mut Builder, p: Vec3, r: f32, side: Vec3, rng: &mut Rng) {
    ledge(b, p, r, rng);
    let q = p + Y * 0.068 - side * r * 0.06;
    let w = r * 0.736;
    // End the curved pond on a chord shared with the outlet. No rectangular
    // box crossing the pond, and no vertical face exposed under the lip.
    let x = Y.cross(side);
    let width = r * 0.408;
    let half = width * 0.5;
    let start = (half / w).asin();
    let water = q + Y * 0.08;
    let chord = water + side * (w * w - half * half).sqrt();
    let o = water + side * r * 1.062;
    let point = |angle: f32| water + (side * angle.cos() + x * angle.sin()) * w;
    let uv = |pt: Vec3| [(pt - water).dot(x) / w, (pt - water).dot(side) / w];
    let bank = |j: usize| point(start + (2. * PI - 2. * start) * (j as f32 / 64.));
    for j in 0..64 {
        let face = [water, bank(j), bank(j + 1)];
        b.mapped(&face, Y, WATER, &face.map(uv));
    }
    let right = x * half;
    let close = [water, chord - right, chord + right];
    b.mapped(&close, Y, WATER, &close.map(uv));
    let bed = [chord - right, chord + right, o + right, o - right];
    b.mapped(&bed, Y, WATER, &bed.map(uv));
    for i in 0..23 {
        let d = rad(circle(i, 23));
        if d.dot(side) > 0.77 {
            continue;
        }
        let s = rng.range(0.57, 1.532);
        let o = q + d * w - Y * 0.13;
        b.outcrop(o, vec3(s, s * 0.634, s), circle(i, 23), BASALT, Some(MOSS), rng);
        b.tuft(o + Y * s * 0.356, 1.274, LEAF, rng);
    }
    let channel = side.x.atan2(side.z);
    for k in [-1., 1.] {
        let z = x * k;
        for j in 0..5 {
            let t = j as f32;
            let a = q + side * r * (0.707 + 0.077 * t) + z * width * (0.643 - (t * 0.91).sin() * 0.09);
            let h = rng.range(0.316, 0.92);
            b.outcrop(a - Y * 0.423, vec3(0.68, h + 0.42, 0.801), channel, BASALT, Some(MOSS), rng);
            for _ in 0..4 {
                b.tuft(a + rad(rng.angle()) * 0.34 + Y * h * 0.852, rng.range(0.34, 0.77), LEAF, rng);
            }
            if j == 4 {
                b.drift(a + side * 0.45 + Y * h * 0.671, side, 2.79, LEAF, rng);
            }
        }
    }
    b.cascade(o, side, width, 43., 4.72 + r * 0.26, 0.11);
}
pub fn build(b: &mut Builder, rng: &mut Rng) {
    let old = b.walk.blocks.len();
    for k in [-1., 1.] {
        let e = X * k;
        ledges(b, vec3(15.8 * k, 6.46, 49.7), 0.512 * k, 5, 3.91, rng);
        ledges(b, vec3(6.2 * k, 3.62, 55.), 0.386 * k, 4, 3.84, rng);
        ledges(b, vec3(28.87 * k, 0.027, 26.09), -1.09 * k, 4, 3.941, rng);
        ledges(b, vec3(6.89 * k, -2.94, -38.27), -0.317 * k, 4, 3.21, rng);
        ledges(b, vec3(44.11 * k, -2.81, -22.88), -1.11 * k, 5, 3.769, rng);
        let crown = vec3(16.67 * k, 5.113, 51.55);
        b.tree(crown, 1.064, k < 0., rng);
        let rock = crown + e * 4.31 - Z * 2.56;
        b.outcrop(rock - Y, vec3(2.49, 5.67, 2.716), 0.14, BASALT, Some(MOSS), rng);
        for j in 0..4 {
            let p = rock + e * (0.143 + j as f32 * 0.092) + Y * 3.92;
            cypress(b, p + rad(circle(j, 4)), rng.range(2.33, 5.46), rng);
        }
        // A little reach, visible through the balusters of the north stair.
        let pool = vec3(k * 8.22, -2.951, 25.81);
        undergarden(b, pool, 6.917, (e - Z * 0.07).normalize(), rng);
        b.tree(pool + e * 2.721 - Z * 5.803, 0.956, k > 0., rng);
        // A sheltered shelf between the garden and the workshop.
        if k > 0. {
            ledge(b, vec3(37.41, 0.461, 17.74), 7.33, rng);
            b.tree(vec3(41.33, 0.334, 19.23), 1.161, true, rng);
            b.tree(vec3(38.97, 0.306, 16.61), 0.559, false, rng);
            b.tree(vec3(32.61, 0.382, 17.29), 0.511, false, rng);
        }
        // Leave space over the water for Oru's line on the east bank.
        if k < 0. {
            // Root the blossom on a shelf downwind of the winch. Its old
            // canopy swept right through both the capstan and the crane.
            let bank = vec3(-14.114, -3.894, -36.188);
            ledge(b, bank, 4.115, &mut Rng(804331));
            b.tree(bank - Y * 0.111, 0.904, true, rng);
        } else {
            b.tree(vec3(11.62, -4.58, -36.67), 0.758, false, rng);
        }
    }
    // The old brick watercourses cross under the beacon itself.
    for k in [-1., 1.] {
        let p = vec3(7.712 * k, 3.87, 56.174);
        b.bx(p + Y * 1.176, vec3(9.81, 0.524, 1.984), 0., STONE);
        for j in [-1., 1.] {
            let o = p + X * j * 4.372;
            b.drum(o, 0.821, 4.009, 12, STONE);
            b.frieze(o + Y * 3.12, 0.83, 0.59, 12, BRAID, 6.);
            b.cone(o + Y * 4., 0.867, 0.19, 1.47, 8, SLATE);
        }
        b.arc(p - Y * 2.85, X, Y, 3.249, 4.121, 1.72, -PI * 0.5, PI, 28, STONE);
        b.arc(p - Y * 2.85, X, Y, 3.556, 3.77, 1.886, -PI * 0.5, PI, 28, TRIM);
    }
    b.walk.blocks.truncate(old);
}
