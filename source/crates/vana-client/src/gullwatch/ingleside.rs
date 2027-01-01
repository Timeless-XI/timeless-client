//! Fire brick, a sprung lintel and the brass kettle shelf at the Returning Tide.
use super::{atelier::paint, mesh::*};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};
const Y: Vec3 = Vec3::Y;
const IRON: u32 = 0x043c3533;
const WROUGHT: u32 = 0x03342b29;
const STONE: u32 = 0x01b19779;
const TRIM: u32 = 0x01c3a276;
const GILT: u32 = 0x03cc8945;
const BRASS: u32 = 0x03835a39;
const BLUE: u32 = 0x0423455c;
const ASH: u32 = 0x043b302f;
pub(super) fn surround(b: &mut Builder, p: Vec3, f: Vec3, span: f32) {
    let x = Y.cross(f);
    let q = |a: f32, h: f32, d: f32| p + x * a + Y * h + f * d;
    let open = span - 0.484;
    let sill = 1.069;
    let inner = 0.614;
    let blocks = 13;
    // Fireback follows the opening and returns around the tongue on both
    // sides. The scorched bricks stand proud of the mortar at random.
    let mut rng = Rng(214609375);
    for j in 0..11 {
        let h = 0.383 + j as f32 * 0.142;
        let left = -open - if j % 2 == 1 { 0.14 } else { 0. };
        for k in 0..=6 {
            let a = left + k as f32 * 0.287;
            let lo = a.max(-open) + 0.0045;
            let hi = (a + 0.287).min(open) - 0.004;
            if hi < lo + 0.021 {
                continue;
            }
            let width = (hi - lo) * 0.5;
            let mid = (lo + hi) * 0.5;
            let off = rng.range(0.337, 0.354);
            let brick = tint(0x04553e37, rng.range(0.716, 1.216));
            b.box_axes(q(mid, h, off - 0.017), x * width, Y * 0.066, f * 0.017, brick);
            let at = q(mid, h, off + 0.001);
            b.mapped(
                &[
                    at - x * width - Y * 0.066,
                    at + x * width - Y * 0.066,
                    at + x * width + Y * 0.066,
                    at - x * width + Y * 0.066,
                ],
                f,
                tint(paint(38), rng.range(0.761, 1.)),
                &[[-104., 0.], [-103., 0.], [-103., 1.], [-104., 1.]],
            );
        }
    }
    // The blocks of the arch terminate against the mantel shelf.
    let head = q(0., sill, 0.791);
    let arc = |a: f32| Y * a.cos() + x * a.sin();
    b.arc(head, x, Y, inner - 0.039, inner + 0.017, 0.494, -FRAC_PI_2, PI, 39, IRON);
    b.arc(head + f * 0.246, x, Y, inner - 0.027, inner - 0.016, 0.009, -FRAC_PI_2, PI, 39, BRASS);
    let mut spring = |a: f32, z: f32, m: f32| {
        let h = head - f * 0.083;
        let a = arc(a);
        let z = arc(z);
        let insert = |v: Vec3| v * open;
        let upper = |v: Vec3| v * open + Y * (1.853 - sill - v.y * open);
        b.poly(&[h + insert(a), h + insert(z), h + upper(z), h + upper(a)], f, tint(STONE, m));
    };
    for k in 0..blocks {
        let lo = PI * (k as f32 / blocks as f32 - 0.5);
        let hi = lo + PI / blocks as f32;
        spring(lo, hi, 0.819);
    }
    for j in 0..blocks {
        let lo = PI * (j as f32 / blocks as f32 - 0.5);
        let key = j * 2 == blocks - 1;
        let col = tint(if key { TRIM } else { STONE }, rng.range(0.849, 1.114));
        let h = if key { 0.131 } else { 0.086 };
        let front = head + f * h;
        let span = PI / blocks as f32;
        let lift = if key { 0.047 } else { 0.0 };
        b.arc(front, x, Y, inner - lift, open + lift, 0.347, lo + 0.0041, span - 0.0082, 4, col);
        let at = front + f * 0.174;
        b.arc(at, x, Y, inner - lift + 0.021, inner - lift + 0.063, 0.026, lo + 0.0061, span - 0.0122, 4, TRIM);
        let c = at + arc(lo + span * 0.5) * 0.734;
        let size = if key { 0.061 } else { 0.029 };
        b.box_axes(c, (x + Y) * size, (x - Y) * size, f * 0.009, BRASS);
        b.box_axes(c + f * 0.009, (x + Y) * size * 0.81, (x - Y) * size * 0.81, f * 0.006, BLUE);
        b.pin(c + f * 0.015, f * 0.005, size * 0.349, GILT);
    }
    for k in [-1., 1.] {
        // Pilasters have an inset border and a broad foot where the soot
        // and pokers would scuff them. The mouldings return around each edge.
        let side = x * k;
        let base = q(k * (open - 0.086), 0.304, 0.774);
        b.box_axes(base + Y * 0.379, side * 0.093, Y * 0.381, f * 0.211, IRON);
        for (h, r, z, m) in [
            (0.031, 0.238, 0.064, IRON),
            (0.095, 0.217, 0.051, BRASS),
            (0.694, 0.227, 0.037, TRIM),
            (0.749, 0.239, 0.071, STONE),
        ] {
            b.box_axes(base + Y * h, side * r * 0.5, Y * (z * 0.5), f * 0.262, m);
        }
        let leaf = base + f * 0.216 + Y * 0.389;
        b.box_axes(leaf, side * 0.051, Y * 0.294, f * 0.015, BRASS);
        b.box_axes(leaf + f * 0.009, side * 0.041, Y * 0.279, f * 0.014, BLUE);
        for j in 0..4 {
            let a = leaf + f * 0.028 + Y * (j as f32 * 0.132 - 0.201);
            b.pin(a, f * 0.012, 0.015, GILT);
        }
        let col = p + side * (open + 0.311) + f * 0.952;
        for r in [-1., 1.] {
            b.beam(col + Y * 0.454 + side * 0.183 * r, col + Y * 1.681 + side * 0.183 * r, 0.012, tint(STONE, 0.577));
            for j in 0..4 {
                let g = col + side * 0.184 * r + Y * (j as f32 * 0.318 + 0.561);
                b.pin(g, f * 0.018, 0.021, BRASS);
            }
        }
        let beam = col + Y * 1.284;
        b.box_axes(beam, side * 0.126, Y * 0.412, f * 0.009, TRIM);
        for (h, w, d, m) in [
            (1.632, 0.311, 0.091, IRON),
            (1.774, 0.407, 0.129, STONE),
            (1.856, 0.459, 0.17, TRIM),
            (1.913, 0.516, 0.183, BRASS),
        ] {
            b.box_axes(col + Y * h, side * (w * 0.5), Y * 0.041, f * d, m);
        }
        let plinth = col + Y * 0.531;
        for (h, w, d) in [(0.325, 0.556, 0.056), (0.397, 0.518, 0.041), (0.426, 0.487, 0.028)] {
            b.box_axes(plinth + Y * (h - 0.531), side * (w * 0.5), Y * 0.031, f * d, IRON);
        }
        let hook = col + Y * 1.442;
        b.pin(hook, f * 0.042, 0.069, BRASS);
        b.pin(hook + f * 0.041, f * 0.074, 0.021, WROUGHT);
        let ring = hook + f * 0.095 - Y * 0.059;
        b.arc(ring, x, Y, 0.051, 0.061, 0.023, 0., PI * 2., 21, GILT);
        let grasp = ring - Y * 0.056;
        b.pin(grasp, -Y * 0.219, 0.026, 0x0e553329);
        for h in [0., 0.023, 0.197, 0.223] {
            b.pin(grasp - Y * h, -Y * 0.014, 0.033, GILT);
        }
        b.pin(grasp - Y * 0.229, -Y * 0.511, 0.013, WROUGHT);
        let toe = grasp - Y * 0.731;
        if k < 0. {
            b.beam(toe + Y * 0.093, toe + side * 0.076, 0.024, WROUGHT);
            b.beam(toe + side * 0.076, toe + side * 0.071 + Y * 0.034, 0.021, WROUGHT);
        } else {
            b.box_axes(toe - Y * 0.031, side * 0.072, Y * 0.083, f * 0.009, WROUGHT);
            for s in [-1., 1.] {
                let root = toe + side * s * 0.067 - Y * 0.044;
                b.beam(root - Y * 0.061, root + Y * 0.061, 0.015, IRON);
            }
        }
    }
    for (h, d, r, w, c) in [
        (0.211, 1.111, 0.019, 0.059, IRON),
        (0.267, 1.129, 0.007, 0.061, BRASS),
        (1.936, 1.124, 0.013, 0.042, IRON),
        (1.959, 1.126, 0.011, 0.028, BRASS),
        (2.113, 1.151, 0.011, 0.038, BRASS),
        (2.136, 1.149, 0.014, 0.021, IRON),
    ] {
        b.box_axes(q(0., h, d), x * (span + 0.121), Y * r, f * w, c);
    }
    // A pair of metal fire dogs and ash-grey bars across the fronts.
    for k in [-1., 1.] {
        let end = q(0.52 * k, 0.303, 0.979);
        let mut h = 0.;
        for (r, t, l, m) in [
            (0.067, 0.054, 0.067, IRON),
            (0.054, 0.043, 0.013, BRASS),
            (0.043, 0.029, 0.221, WROUGHT),
            (0.031, 0.037, 0.017, GILT),
            (0.037, 0.046, 0.011, IRON),
            (0.046, 0.046, 0.051, BRASS),
            (0.047, 0.021, 0.019, GILT),
            (0.021, 0.003, 0.039, IRON),
        ] {
            b.cone(end + Y * h, r, t, l, 12, m);
            h += l;
        }
        b.beam(end + Y * 0.061, end + Y * 0.041 - f * 0.456, 0.046, IRON);
    }
    for j in 0..17 {
        let pt = q(-0.496 + j as f32 * 0.062, 0.342, 0.972);
        b.beam(pt, pt + Y * 0.147, 0.014, IRON);
        if j % 2 == 0 {
            b.pin(pt + Y * 0.107, f * 0.018, 0.01, BRASS);
        }
    }
    for h in [0.339, 0.482] {
        let mid = q(0., h, 0.988);
        b.box_axes(mid, x * 0.516, Y * 0.013, f * 0.011, ASH);
        b.box_axes(mid + f * 0.009, x * 0.516, Y * 0.003, f * 0.004, BRASS);
    }
}
