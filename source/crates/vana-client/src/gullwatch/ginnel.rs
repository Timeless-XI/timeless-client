//! The short way behind the exchange. A washhouse has grown up around
//! an older spring. Its drops climb into the mouth of a brass shell.
use super::{atelier::*, islands::MARKET, mesh::*};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;

const MOSS: u32 = 0x03537467;
const BARK: u32 = 0x0e503228;
const CORD: u32 = 0x0e926946;
const BRASS: u32 = 0x03b98e57;
const TROUT: u32 = 0x035b907e;
const SHALE: u32 = 0x04556872;
const AMBER: u32 = 0x14b58546;
const SOAP: u32 = 0x14eedec1;
const INDIGO: u32 = 0x1434536f;

fn well(b: &mut Builder, p: Vec3, rng: &mut Rng) {
    let f = -X;
    let x = Z;
    let a = -FRAC_PI_2;
    let ctr = p + Y * 1.836 + f * 0.081;
    let ash = 0x01b6ac95;
    b.course(p + f * 0.074, a, 2.18, 1.57, 0.171, 0.032, SHALE);
    b.course(p + f * 0.081, a, 1.937, 1.472, 0.193, 0.022, 0x04415358);
    b.ogive(ctr + f * 0.033, a, 0.616, 0.287, 0.208, 0.36, 7, ash, 6);
    for k in [-1., 1.] {
        let t = p + x * k * 0.724 + f * 0.149;
        b.course(t, a, 1.871, 0.208, 0.309, 0.037, ash);
        b.course(t + Y * 0.501, a, 1.24, 0.109, 0.393, 0.034, MOSS);
        for h in [0.39, 0.51, 1.721, 1.808] {
            b.course(t + Y * h, a, 0.077, 0.296, 0.459, 0.017, TRIM);
        }
        let q = p + f * 0.189 + x * k * 0.883;
        b.tuft(q, 0.61, 0x0866904c, rng);
        b.flower(q, 0.611, 0x13cbc5ed, rng);
    }
    let c = p + f * 0.164 + Y * 2.28;
    // Fill the two slivers behind the moulding in dark sea slate.
    b.poly(&[c - Y * 0.309 - x * 0.644, c - Y * 0.304 + x * 0.644, c + Y * 0.468], f, SLATE);
    b.star_clock(c + f * 0.046, f, 0.239);
    let at = p + f * 0.179 + Y * 1.631;
    for i in 0..13 {
        let a = |j: usize| {
            let v = (j as f32 / 13. - 0.5) * 3.59;
            x * v.sin() + Y * v.cos()
        };
        let u = a(i);
        let v = a(i + 1);
        let c = at + (u + v) * 0.253;
        let col = tint(TROUT, 0.739 + 0.211 * (i % 3) as f32);
        b.ashlar([at + u * 0.099, at + v * 0.099, at + v * 0.501, at + u * 0.501], f * 0.051, col);
        b.beam(at + u * 0.126 + f * 0.053, at + u * 0.476 + f * 0.053, 0.013, TRIM);
        b.pin(c + f * 0.04, f * 0.049, 0.023, BRASS);
    }
    let t = at + Y * 0.021;
    b.pin(t, f * 0.219, 0.171, MOSS);
    b.arc(t + f * 0.182, x, Y, 0.077, 0.139, 0.147, 0., TAU, 19, TRIM);
    b.pin(t + f * 0.154, f * 0.139, 0.073, MOSS);
    b.pin(t + f * 0.288, f * 0.084, 0.098, BRASS);
    b.pin(t + f * 0.357, f * 0.041, 0.058, 0x043f4242);
    let origin = t + f * 0.391;
    let base = p + f * 0.417;
    b.wall(p + f * 0.541, 1.293, 1.097, 0.78, a);
    b.course(p + f * 0.506, a, 0.116, 1.57, 1.121, 0.179, 0x01546268);
    b.course(p + f * 0.504 + Y * 0.112, a, 0.116, 1.45, 1.036, 0.12, ash);
    let at = base + f * 0.127;
    for (h, r, t, v, c) in [
        (0.209, 0.364, 0.274, 0.141, SHALE),
        (0.35, 0.341, 0.362, 0.087, TRIM),
        (0.437, 0.321, 0.531, 0.157, TROUT),
        (0.594, 0.551, 0.562, 0.116, MOSS),
        (0.718, 0.415, 0.481, 0.026, 0x0f223942),
    ] {
        b.cone(at + Y * h, r, t, v, 16, c);
    }
    b.frieze(at + Y * 0.633, 0.567, 0.089, 16, INLAY, 18.);
    b.ring(at + Y * 0.697, 0.541, 0.059, 0.071, 16, BRASS);
    for j in 0..16 {
        let d = rad(circle(j, 16));
        b.beam(at + d * 0.323 + Y * 0.432, at + d * 0.519 + Y * 0.591, 0.028, BRASS);
    }
    let pool = at + Y * 0.749;
    for j in 0..32 {
        let w = rad(circle(j, 32)) * 0.49;
        let r = rad(circle(j + 1, 32)) * 0.49;
        b.mapped(&[pool, pool + w, pool + r], Y, 0x83468998, &[[0., -34.], [w.x, -34. + w.z], [r.x, -34. + r.z]]);
    }
    // Water beads lift from the basin. The mouth is above and slightly
    // behind the stream. Tag their phases separately from the fountain.
    for j in 0..52 {
        let size = if j < 12 { rng.range(0.014, 0.023) } else { rng.range(0.005, 0.014) };
        let phase = j as f32 * 0.6180339;
        let uv = [[phase, -23.]; 4];
        let at = |i: usize, row: usize| {
            let (r, h) =
                [(0.012, -1.276), (0.731, -0.884), (0.982, -0.21), (0.816, 0.633), (0.41, 1.174), (0.018, 1.731)][row];
            origin + (rad(circle(i, 7)) * r + Y * h) * size
        };
        for i in 0..7 {
            for row in 0..5 {
                let q = [at(i, row), at(i + 1, row), at(i + 1, row + 1), at(i, row + 1)];
                let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Y);
                b.mapped(&q, n, 0x83b7efff, &uv);
            }
        }
    }
    b.walk.lamps.push((at + Y * 1.38 + f * 0.142, -1.71));
    // A forgotten earthenware rinse bowl on the left step.
    b.cone(p + Y * 0.231 + x * 0.611 + f * 0.597, 0.096, 0.138, 0.127, 11, 0x029d6b51);
    b.drum(p + Y * 0.361 + x * 0.611 + f * 0.597, 0.118, 0.019, 11, 0x0f33565d);
}

fn linen(b: &mut Builder, a: Vec3, e: Vec3, seed: usize) {
    let width = (a - e).length();
    let along = (e - a).with_y(0.).normalize();
    let n = along.cross(Y);
    let rope = |u: f32| a.lerp(e, u) - Y * u * (1. - u) * 0.789;
    b.rope(a, e, 0.197, 0.018);
    for p in [a, e] {
        b.box_axes(p, along * 0.131, Y * 0.183, n * 0.069, BARK);
        b.pin(p - n * 0.119, n * 0.239, 0.04, TRIM);
    }
    let items = [(0.293, 0.621, 0.769), (0.526, 0.583, 0.901), (0.746, 0.471, 0.536)];
    for (index, (mid, wide, tall)) in items.into_iter().enumerate() {
        let c = [SOAP, INDIGO, AMBER, 0x14c98068, 0x1499ad91][(index + seed) % 5];
        let base = |u: f32, d: f32| {
            let v = mid + (u - 0.5) * wide / width;
            let fold = 0.027 * (u * 22.2 + 1.127 * d).sin() + 0.023 * (u * 10.).cos();
            rope(v) + n * d * (0.162 * d + fold) - Y * ((0.961 + fold) * tall * d)
        };
        for j in 0..9 {
            let u = j as f32 / 9.;
            let r = u + 1. / 9.;
            for (p, q) in [
                (0., 0.191),
                (0.191, 0.431),
                (0.431, 0.634),
                (0.634, 0.838),
                (0.838, 0.913),
                (0.913, 0.941),
                (0.941, 1.),
            ] {
                let a = base(u, p);
                let d = base(r, p);
                let e = base(r, q);
                let f = base(u, q);
                let normal = (d - a).cross(a - f).normalize_or(n);
                let material = if p == 0.838 {
                    if c == SOAP { INDIGO } else { SOAP }
                } else if p == 0.913 {
                    AMBER
                } else {
                    c
                };
                b.mapped(&[a, d, e, f], normal, material, &[[u, 16. + p], [r, 16. + p], [r, 16. + q], [u, 16. + q]]);
            }
        }
        for u in [0.081, 0.912] {
            let p = base(u, 0.009);
            b.beam(p - n * 0.019 - Y * 0.078, p + n * 0.023 + Y * 0.066, 0.027, CORD);
        }
    }
}
pub fn build(b: &mut Builder) {
    let root = MARKET - X * 10.071;
    let mut rng = Rng(3650389);
    well(b, root, &mut rng);
    for sign in [-1., 1.] {
        let side = Z * sign;
        let bay = root + side * 1.77;
        let light = bay + Y * 2.438;
        b.porch_light(light, -FRAC_PI_2, 0.637);
        let post = bay + Y * 1.061;
        b.box_axes(post - X * 0.039, Z * 0.311, Y * 0.452, X * 0.066, SLATE);
        for i in 0..7 {
            let t = post + Z * (i as f32 - 3.) * 0.079 - X * 0.123;
            b.beam(t - Y * 0.409, t + Y * 0.421, 0.036, MOSS);
        }
        for k in [-1., 1.] {
            b.box_axes(post - X * 0.082 + Y * k * 0.443, Z * 0.413, Y * 0.059, X * 0.128, STONE);
            b.box_axes(post - X * 0.157 + Y * k * 0.211, Z * 0.351, Y * 0.021, X * 0.029, TRIM);
        }
        b.course(root + side * 2.476 - X * 0.023, 0., 4.981, 0.219, 0.231, 0.027, BARK);
        let q = root + side * 1.091 + Y * 4.416 - X * 0.076;
        b.lodging(q, Z * 0.378, Y * 0.524);
        b.sill(q - Y * 0.657 - X * 0.182, -X, 0.914, &mut rng);
        b.hanging_ivy(root + side * 2.083 - X * 0.133 + Y * 3.369, -X, 0.912, 2.356, &mut rng);
        linen(
            b,
            root + side * 2.139 + Y * 3.321,
            root + side * 1.633 - X * 3.181 + Y * 3.296,
            if sign > 0. { 0 } else { 2 },
        );
        let q = root + side * 2.714;
        b.herbpot(q - X * 0.213, 0.286, 0, &mut rng);
        b.herbpot(q + side * 0.037 + X * 0.309, 0.222, 2, &mut rng);
        b.block(q, 0.31, 0.72);
        for j in 0..9 {
            let start = root - X * 1.426 + side * (0.296 + 0.663 * j as f32);
            let t = if j % 2 == 0 { 0.259 } else { 0. };
            for k in -1..=1 {
                let q = start + X * (k as f32 * 0.606 + t);
                let c = tint(STONE, rng.range(0.696, 0.931));
                b.course(q - Y * 0.037, 0., rng.range(0.049, 0.066), 0.601, 0.657, 0.038, c);
            }
            let s = start - X * (1.253 - t * 0.511);
            if j % 3 == 0 {
                b.tuft(s, 0.297, LEAF, &mut rng);
            }
        }
    }
    let header = root - X * 0.051 + Y * 3.16;
    b.box_axes(header, Z * 2.597, Y * 0.078, X * 0.097, BARK);
    b.panel(header - X * 0.099, Z * 2.566, Y * 0.064, BRAID, 17., 1.);
}
