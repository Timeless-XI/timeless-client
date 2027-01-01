//! The white stars grow from the local character's saved planting choice.
//! Closed decks and the reach of the lamps are unchanged.
use super::{atelier::*, islands::*, mesh::*};
use glam::{Vec3, vec3};
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const X: Vec3 = Vec3::X;
const WHITE: u32 = 0x17fff7d7;
const SEED: u32 = 0x0e643927;

fn railing(b: &mut Builder, p: Vec3, rng: &mut Rng) {
    for (y, w, h, c) in [(0.093, 0.21, 0.184, STONE), (0.218, 0.245, 0.071, TRIM), (0.269, 0.213, 0.041, SEED)] {
        b.bx(p + Y * y, vec3(1.271, h, w * 2.), 0., c);
    }
    for k in [-1., 1.] {
        b.panel(p + Y * 0.116 + Z * k * 0.216, X * k * 0.627, Y * 0.063, BRAID, 6., 1.);
        let q = p + X * 0.421 * k;
        b.bx(q - Y * 0.127, vec3(0.070, 0.291, 0.466), 0., SLATE);
        b.beam(q + Z * 0.172 - Y * 0.05, q - Z * 0.189 - Y * 0.52, 0.075, TRIM);
    }
    for j in 0..11 {
        let q = p + X * (j as f32 - 5.) * 0.109 + Z * rng.range(-0.141, 0.147) + Y * 0.277;
        b.tuft(q, rng.range(0.266, 0.494), LEAF, rng);
        b.flower(q, rng.range(0.644, 0.924), WHITE, rng);
    }
}
fn flutter(b: &mut Builder, p: Vec3, phase: f32, blue: bool) {
    // Wing outlines, upper spots and tail scales share an articulated root.
    // Edge distance drives flapping in the shader, independent of the path.
    let pair = if blue { 0xfdf2d691 } else { 0xfdf0a756 };
    for k in [-1., 1.] {
        for (pts, c, h) in [
            (&[(0., 0.), (0.079, 0.066), (0.092, 0.042), (0.074, -0.004), (0.017, -0.024)][..], 0xfd283647, 0.),
            (
                &[(0.007, 0.), (0.071, 0.052), (0.084, 0.042), (0.065, 0.), (0.022, -0.016)],
                if blue { 0xfd62c7ed } else { 0xfde98449 },
                0.002,
            ),
            (&[(0.032, -0.005), (0.065, 0.041), (0.073, 0.032), (0.059, 0.008)], 0xfdffefac, 0.003),
            (&[(0., 0.), (0.067, -0.016), (0.053, -0.062), (0.021, -0.054)], 0xfd35415a, 0.),
            (&[(0.009, -0.009), (0.059, -0.021), (0.048, -0.056), (0.025, -0.046)], pair, 0.002),
        ] {
            let v: Vec<_> = pts.iter().map(|(x, z)| p + X * x * k + Y * h + Z * z).collect();
            let uv: Vec<_> = pts.iter().map(|(x, _)| [phase, *x * k]).collect();
            b.mapped(&v, Y, c, &uv);
        }
    }
}
fn blossom(b: &mut Builder, p: Vec3, s: f32, rng: &mut Rng) {
    for i in 0..53 {
        let o = p + rad(rng.angle()) * s * rng.range(0.12, 2.38) + Y * rng.range(0.16, 0.669);
        let seed = rng.next();
        let f = rad(rng.angle());
        let x = Y.cross(f);
        let v = (Y * 0.49 + f) * rng.range(0.036, 0.081);
        let w = x * rng.range(0.014, 0.029);
        let c = if i % 3 == 0 { 0xfef9ede3 } else { 0xfef5c5cb };
        let st = [seed, s * rng.range(2.51, 4.146)];
        b.mapped(
            &[o - v * 0.41, o + w, o + w * 0.81 + v * 0.427, o + v * 0.53, o - w + v * 0.372, o - w],
            (Y - f * 0.46).normalize(),
            c,
            &[st; 6],
        );
    }
}
fn sparks(b: &mut Builder, p: Vec3, r: f32, number: usize, rng: &mut Rng) {
    for _ in 0..number {
        let v = p + rad(rng.angle()) * rng.range(0.06, r) + Y * rng.range(0.513, 2.24);
        let w = rng.range(0.012, 0.027);
        let st = [rng.next(), rng.range(0.612, 1.372)];
        let c = if p.z > 12. { 0xf994e5fa } else { 0xf9ffdf96 };
        for d in [X, Z] {
            b.mapped(&[v + Y * w, v + d * w * 0.883, v - Y * w, v - d * w * 0.83], d, c, &[st; 4]);
        }
    }
}
pub fn build(b: &mut Builder, rng: &mut Rng) {
    // Place hanging boxes between the existing bridge posts.
    for k in [-1., 1.] {
        for x in [19.912, 21.721, 23.51, 25.38] {
            let o = vec3(x, 3.827, k * 2.558);
            railing(b, o, rng);
        }
        for j in 0..21 {
            let t = j as f32 / 20.;
            let q = GARDEN + vec3(-12.42 + t * 8.28, 0., k * (1.89 + rng.range(-0.199, 0.451) + t * t * 0.54));
            b.flower(q, rng.range(0.673, 1.39), WHITE, rng);
        }
        blossom(b, GREEN + vec3(11.78 * k, 0.498, 9.91), 1.426, rng);
        blossom(b, RISE + vec3(3.724 * k, 0.587, 10.863), 0.816, rng);
    }
    blossom(b, GARDEN + vec3(6.7, 0., 3.1), 1.74, rng);
    blossom(b, MEADOW + vec3(-4.6, 0., 0.), 1.13, rng);
    blossom(b, POND + vec3(0.96, 0.33, -6.96), 1.23, rng);
    for (i, (x, h, z)) in [
        (-1., 1.09, 4.82),
        (-0.81, 1.48, 4.5),
        (-1.26, 1.086, 4.75),
        (-6., 0.861, 2.12),
        (-10.221, 0.936, -2.043),
        (-14.681, 1.57, 2.154),
    ]
    .into_iter()
    .enumerate()
    {
        flutter(b, GARDEN + vec3(x, h, z), i as f32 * 1.968, i % 3 != 1);
    }
    sparks(b, GARDEN, 11., 73, rng);
    sparks(b, POND + Y * 0.47, 6.19, 47, rng);
    sparks(b, HOLLOW, 5.76, 36, rng);
    sparks(b, MEADOW, 7.59, 51, rng);
}
