//! Lily Reach. Three floating throw targets made of folded metal, set with
//! the colours of the scoring stones. The fixed scoring radii are unchanged.
use super::{hills::MOSS, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const RIM: u32 = 0xf2b18658;
const JADE: u32 = 0xf2266358;
const EDGE: u32 = 0xf2f6d999;
const VANE: u32 = 0xf27fc9c3;
const WOOD: u32 = 0xf25f4331;
fn petal(b: &mut Builder, n: Vec3, d: Vec3, w: f32, c: u32) {
    let x = Y.cross(d);
    let at = |t: f32, h: f32| {
        let stem = n + d * t * 0.248 + Y * (0.037 + 0.066 * t + 0.092 * t * t);
        let curl = (PI * t).sin();
        stem + (x * 0.112 * h * w + Y * 0.038 * h * h) * curl.sqrt()
    };
    for k in [-1., 1.] {
        for j in 0..4 {
            let t = j as f32 / 4.;
            let e = (t + 0.25).min(0.9999);
            let u = t.max(0.0001);
            let up = (Y - d * t - x * 0.46 * k).normalize();
            b.poly(&[at(u, 0.), at(u, k), at(e, k), at(e, 0.)], up, tint(c, 0.784 + 0.29 * t + 0.083 * k));
            b.beam(at(u, k), at(e, k), 0.008, RIM);
            if k > 0. {
                b.beam(at(u, 0.), at(e, 0.), 0.008, EDGE);
            }
        }
    }
}
pub(super) fn reed(b: &mut Builder, h: Vec3, i: usize) {
    let c = [0xf2ffd075, 0xf293d6ff, 0xf2ffbaba][i];
    b.ring(h, 0.891, 0.105, 0.071, 48, WOOD);
    b.ring(h + Y * 0.024, 0.947, 0.019, 0.038, 48, RIM);
    b.band(h + Y * 0.041, 0.852, 0.086, 48, JADE);
    b.band(h + Y * 0.043, 0.851, 0.012, 48, EDGE);
    b.band(h + Y * 0.047, 0.911, 0.008, 48, RIM);
    b.band(h + Y * 0.037, 0.707, 0.041, 48, VANE);
    b.ring(h, 0.276, 0.064, 0.067, 32, RIM);
    b.ring(h + Y * 0.031, 0.276, 0.049, 0.021, 32, JADE);
    b.band(h + Y * 0.048, 0.266, 0.023, 32, c);
    for j in 0..32 {
        let d = rad(circle(j, 32) + i as f32 * 0.53);
        let x = Y.cross(d);
        let n = h + d * 0.885;
        let o = n + Y * 0.054;
        b.poly(&[o - x * 0.044, o - d * 0.021, o + x * 0.044, o + d * 0.021], Y, EDGE);
        if j % 4 == 0 {
            petal(b, n, d, 0.871, c);
            for k in [-1., 1.] {
                let l = (d * 0.477 + x * k * 0.879).normalize();
                petal(b, n + d * 0.028 - Y * 0.031, l, 0.554, JADE);
            }
            b.crystal(n - d * 0.043 + Y * 0.04, 0.043, 0.082, c);
        }
    }
    b.crystal(h + Y * 0.035, 0.087, 0.203, c);
    b.ring(h + Y * 0.127, 0.087, 0.011, 0.014, 12, RIM);
    b.crystal(h + Y * 0.233, 0.021, 0.05, EDGE);
}
pub(super) fn glen(b: &mut Builder, q: Vec3) {
    let mut rng = Rng(828181);
    // Partly submerged ledges, then a crescent of reeds sheltered by rock.
    for side in [-1., 1.] {
        for j in 0..8 {
            let a = side * (0.419 + j as f32 * 0.191);
            let d = X * a.cos() + Z * a.sin();
            let k = rng.range(0.326, 0.724);
            let p = q + d * rng.range(4.918, 5.196) - Y * 0.193;
            b.outcrop(p, vec3(0.57 * k, 0.79 * k, k), a, 0x0c69605b, Some(MOSS), &mut rng);
            let bank = p + Y * 0.157 - d * 0.088;
            b.blades(bank, 0.659, 0.463, a, false);
            for _ in 0..5 {
                let base = bank + rad(rng.angle()) * rng.range(0.16, 0.391);
                let top = base - d * rng.range(0.026, 0.211) + Y * rng.range(0.242, 0.969);
                let stem = base.lerp(top, 0.417) + Y * 0.063;
                b.beam(base, stem, 0.009, LEAF);
                b.beam(stem, top, 0.008, 0x08788046);
                let bud = top + (top - stem).normalize_or(Y) * 0.114;
                b.beam(top, bud, 0.026, 0x0e815136);
                b.beam(bud, bud + Y * 0.083, 0.009, 0x0ecc9f62);
            }
        }
    }
    for (z, l, w, lean) in [
        (-1.397, 3.71, 0.418, 0.19),
        (0.478, 4.121, 0.477, 0.27),
        (1.61, 3.561, 0.866, -0.23),
        (-2.229, 2.797, 0.791, -0.197),
        (2.748, 2.141, 0.916, 0.168),
    ] {
        let base = q + vec3(5.84, -0.061, z);
        b.outcrop(base, vec3(w * 1.381, l, w), lean, 0x0c605c52, Some(MOSS), &mut rng);
        for i in 0..6 {
            let edge = base - X * w * 0.769 + Z * ((i as f32 - 2.5) * 0.252 * w) + Y * (l - 0.181);
            b.drift(edge, -X, l * rng.range(0.124, 0.481), LEAF, &mut rng);
            b.blades(edge, 0.647, 0.397, i as f32, true);
        }
    }
}

// Secondary runnels arc out from the main sheet. Gravity is applied to
// elapsed flight rather than a linear slide along the cliff.
pub(super) fn pool_foot(b: &mut Builder, head: Vec3, w: f32, h: f32, run: f32) {
    let foot = head - Y * h - X * run;
    let mut rng = Rng((w * 843311.) as u32);
    for _ in 0..11 {
        let fraction = rng.range(0.024, 0.982);
        let width = rng.range(0.007, 0.046);
        let spread = run * rng.range(0.109, 0.358);
        let lateral = Z * (fraction - 0.5) * w;
        let start = head + lateral;
        let x0 = (fraction * 11.73).sin() * 0.058;
        let vtx = |i: usize, d: f32| {
            let v = i as f32 / 18.;
            let x = (run + spread) * v + x0 + 0.012 * (v * 27. + fraction * 31.).sin();
            let depth = h * v * v;
            let y = 0.029 + 0.119 * v - depth;
            let z = (0.037 + v * 0.136) * w * (fraction - 0.5)
                + width * d * (0.88 + 0.31 * (v * 19. + fraction * 33.).sin());
            (start + vec3(-x, y, z), [2.5 + 0.5 * d, depth])
        };
        for k in 0..18 {
            let a = [vtx(k, -1.), vtx(k, 1.), vtx(k + 1, 1.), vtx(k + 1, -1.)];
            b.mapped(&a.map(|e| e.0), (-X + Y * 0.271).normalize(), 0xf7c9e7dd, &a.map(|e| e.1));
        }
        // End the stream just under the surface so a low view never sees
        // suspended ribbons. Mask occasional gaps further up as spray.
        let l = vtx(18, -1.);
        let r = vtx(18, 1.);
        b.mapped(
            &[l.0, r.0, r.0 - Y * 0.21 - X * 0.031, l.0 - Y * 0.21 - X * 0.031],
            -X,
            0xf7c9e7dd,
            &[l.1, r.1, [3., h + 0.21], [2., h + 0.21]],
        );
    }
    // A rolling sill at the foot of each fall. Narrow at the outside
    // where the falling water loses energy, ragged against the pool.
    let axis = vec3(0.41, 0.193, w * 0.753);
    for j in 0..25 {
        let vertex = |i: usize, k: usize| {
            let v = i as f32 / 16.;
            let u = k as f32 / 25.;
            let z = u * 2. - 1.;
            let c = 0.5 + 0.5 * (u * 23.8).sin();
            let g = 0.38 + 0.41 * c + 0.36 * (1. - z * z);
            let x = 0.28 - (1.17 + c * 0.241) * v;
            let y = (PI * v).sin() * (0.479 + 0.359 * c + 0.094 * (v * 16.9 + u * 19.).sin()) * (1. - z * z) - 0.102;
            (foot + axis * vec3(x * g, y, z * (0.913 + v * v * 0.291)), [4. + u, v])
        };
        for k in 0..16 {
            let a = [vertex(k, j), vertex(k, j + 1), vertex(k + 1, j + 1), vertex(k + 1, j)];
            b.mapped(&a.map(|e| e.0), (-X * 0.46 + Y).normalize(), 0xf7bcedeb, &a.map(|e| e.1));
        }
    }
}
