//! A small batch from the oven. The part of supper that changes travels
//! with the existing guest's journal flag. No extra history is needed.
use super::mesh::*;
use glam::Vec3;
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const HONEY: u32 = 0xe6db883a;
const CRUMB: u32 = 0xe6f5c673;
const CLAY: u32 = 0xe69f5541;
const GOLD: u32 = 0x03deac5f;
const BRONZE: u32 = 0x037d5938;
const INK: u32 = 0x0433222e;
const JAM: u32 = 0xe6832031;
const BONE: u32 = 0xe6fff1cb;
const INDIGO: u32 = 0xe627476d;

// Steam opens the diagonal scores on the crown. The loaves and their
// slashes are one continuous surface so they hold up to a low camera.
pub(super) fn loaf(b: &mut Builder, p: Vec3, axis: Vec3, scale: f32, long: bool, seed: usize) {
    let x = axis.normalize();
    let d = x.cross(Y);
    let slices = if long { 42 } else { 26 };
    let rows = if long { 13 } else { 19 };
    let seed = seed as f32 * 1.9;
    let (a, z, h) = if long { (0.249, 0.067, 0.115) } else { (0.122, 0.08, 0.118) };
    let at = |u: f32, v: f32| {
        let t = 2. * u - 1.;
        let f = v * PI;
        let bulb = (1. - t * t).clamp(0., 1.).powf(if long { 0.399 } else { 0.487 });
        let width = z * bulb;
        let s = f.cos();
        let grain = (3.37 * t + seed).sin() * 0.022 + (7.91 * s - 0.817 * t).sin() * 0.013;
        let c = if long { 6. } else { 3. };
        let k = ((u + 0.041 * s + 0.009 * (seed + 2.2 * s).cos()) * c).rem_euclid(1.) - 0.5;
        let dome = f.sin().max(0.);
        let cut = (-31. * k * k).exp() * dome.powf(3.);
        let slope = (h + grain * 0.067) * bulb;
        let y = dome * slope * (1. + grain - 0.23 * cut * (1. + 0.319 * k.signum()));
        p + scale * (x * (t * a) + d * (width * s * (1. + grain)) + Y * (0.009 + y))
    };
    let normal = |u: f32, v: f32| {
        let r = u.clamp(0.008, 0.992);
        let t = (at(r + 0.007, v) - at(r - 0.007, v)).normalize_or(x);
        let f = (at(r, v + 0.013) - at(r, v - 0.013)).normalize_or(-d);
        t.cross(f).normalize_or(Y)
    };
    for i in 0..slices {
        let vertex = |i: usize, j: usize| {
            let u = i as f32 / slices as f32;
            let v = j as f32 / rows as f32;
            (at(u, v), normal(u, v), [-96. + u, v])
        };
        for j in 0..rows {
            let arc = [vertex(i, j), vertex(i + 1, j), vertex(i + 1, j + 1), vertex(i, j + 1)];
            b.smooth(&arc.map(|a| a.0), &arc.map(|a| a.1), tint(HONEY, 0.991 + 0.079 * seed.cos()), &arc.map(|a| a.2));
        }
        for j in [0, rows] {
            let q = vertex(i, j).0;
            let r = vertex(i + 1, j).0;
            let n = if j == 0 { d } else { -d };
            b.poly(&[q, r, r - Y * 0.01 * scale, q - Y * 0.01 * scale], n, 0x02935424);
        }
        let q = vertex(i, 0).0 - Y * 0.009 * scale;
        let r = vertex(i + 1, 0).0 - Y * 0.009 * scale;
        let s = vertex(i, rows).0 - Y * 0.009 * scale;
        let t = vertex(i + 1, rows).0 - Y * 0.009 * scale;
        b.poly(&[q, r, t, s], -Y, 0x0283542a);
    }
}

fn preserve(b: &mut Builder, p: Vec3, s: f32, red: bool) {
    let (c, food) = if red { (INDIGO, JAM) } else { (CLAY, CRUMB) };
    b.drum(p, 0.05 * s, 0.009 * s, 16, BRONZE);
    super::kiln::wheel(
        b,
        p,
        s,
        &[(0.009, 0.049), (0.019, 0.057), (0.062, 0.063), (0.071, 0.064), (0.077, 0.069), (0.083, 0.065)],
        21,
        c,
        -98.,
    );
    b.ring(p + Y * s * 0.083, s * 0.064, s * 0.008, s * 0.004, 24, GOLD);
    super::kiln::wheel(b, p, s, &[(0.078, 0.06), (0.075, 0.057), (0.071, 0.046), (0.073, 0.0001)], 19, food, -92.);
    let dir = if red { Vec3::Z } else { -Vec3::Z };
    let side = Y.cross(dir);
    let stem = p + (dir * 0.021 + Y * 0.073) * s;
    let up = Y * 0.063 + dir * 0.119;
    b.beam(stem, stem + up * s, 0.007 * s, GOLD);
    b.pin(stem + up * s, up * s * 0.041, 0.012 * s, BRONZE);
    b.pin(stem + up * s + Y * s * 0.004 + side * s * 0.002, Y * s * 0.004, 0.006 * s, GOLD);
    if red {
        for i in 0..5 {
            let pt = p + (rad(2.371 * i as f32) * 0.032 + Y * 0.074) * s;
            b.cone(pt, s * 0.012, s * 0.008, s * 0.006, 8, 0x048d2637);
        }
    } else {
        let a = p + Y * s * 0.078;
        b.box_axes(a, dir * 0.03 * s, Y * 0.014 * s, side * 0.026 * s, 0x02f5d782);
        b.box_axes(a + Y * s * 0.016 - side * s * 0.004, dir * 0.027 * s, Y * 0.009 * s, side * 0.02 * s, 0x02f9da8a);
    }
}
pub(super) fn supper(b: &mut Builder, p: Vec3) {
    // Aven sets the same two places whenever this visitor comes back.
    let tray = p + Y * 0.907;
    for side in [-1., 1.] {
        let plate = p + Vec3::Z * (side * 0.55) + Y * 0.902;
        let axis = rad(1.51 + side * 0.203);
        loaf(b, plate, axis, 0.931, false, if side > 0. { 1 } else { 2 });
        for j in 0..8 {
            let q = plate + rad(circle(j, 61) + 2.13) * 0.119;
            let r = 0.0025 + 0.0016 * (j as f32 * 7.13).sin();
            b.cone(q, r, r * 0.479, r, 5, 0x02be843d);
        }
        // Leaf and two berries on the rim.
        let k = plate + Vec3::Z * side * 0.1;
        for j in 0..2 {
            let z = k + axis * (j as f32 * 0.046 - 0.022);
            b.cone(z, 0.016, 0.027, 0.027, 12, 0x04b52928);
            b.cone(z + Y * 0.026, 0.027, 0.016, 0.022, 12, 0x04c73228);
            b.cone(z + Y * 0.047, 0.016, 0.002, 0.005, 12, 0x02598136);
        }
    }
    let centre = tray - Vec3::X * 0.051;
    // Blue lidded serving dish and a pair of small pots for butter and jam.
    b.drum(centre, 0.151, 0.021, 28, BRONZE);
    super::kiln::wheel(
        b,
        centre,
        1.,
        &[(0.018, 0.143), (0.032, 0.163), (0.051, 0.173), (0.056, 0.167)],
        32,
        BONE,
        -92.,
    );
    b.ring(centre + Y * 0.057, 0.169, 0.008, 0.007, 36, GOLD);
    super::kiln::wheel(
        b,
        centre,
        1.,
        &[
            (0.056, 0.161),
            (0.063, 0.161),
            (0.081, 0.154),
            (0.114, 0.133),
            (0.138, 0.099),
            (0.157, 0.046),
            (0.158, 0.006),
        ],
        32,
        INDIGO,
        -98.,
    );
    for h in [0.062, 0.068] {
        b.ring(centre + Y * h, 0.163, 0.003, 0.003, 32, GOLD);
    }
    let handle = centre + Y * 0.159;
    b.drum(handle, 0.038, 0.007, 20, GOLD);
    b.cone(handle + Y * 0.006, 0.018, 0.026, 0.019, 20, INK);
    b.cone(handle + Y * 0.025, 0.026, 0.019, 0.007, 20, BRONZE);
    for sign in [-1., 1.] {
        preserve(b, tray + Vec3::X * 0.163 + Vec3::Z * sign * 0.087, 0.967, sign < 0.);
    }
}
