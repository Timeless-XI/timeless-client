//! Brass-ribbed archivolts, the twelve watch lamps and carved brackets.
//! Work stays above eye height and inside the piers' existing footprints.
use super::{islands::OBS, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
const Y: Vec3 = Vec3::Y;
const STEEL: u32 = 0x04313d4a;
const OLD: u32 = 0x03715736;
const SUN: u32 = 0x03dfb368;
const GOLD: u32 = 0x03efc879;
const VERDIGRIS: u32 = 0x03477772;
const FILIGREE: u32 = 0x03966c45;

/// Small-scale lanterns are made from the same pieces as the pier lamps.
pub fn watch_light(b: &mut Builder, p: Vec3, s: f32, turn: f32, lit: bool) {
    let y = Y * s;
    let shade = if lit { 0x11ffe0a5 } else { 0x12b0cbf5 };
    let amber = if lit { 0x11ffaf58 } else { 0x126188bf };
    b.cone(p - y * 0.341, 0.046 * s, 0.174 * s, 0.144 * s, 8, OLD);
    b.cone(p - y * 0.224, 0.149 * s, 0.189 * s, 0.104 * s, 8, amber);
    b.cone(p - y * 0.12, 0.189 * s, 0.171 * s, 0.258 * s, 8, shade);
    b.cone(p + y * 0.138, 0.172 * s, 0.115 * s, 0.063 * s, 8, amber);
    b.cone(p + y * 0.181, 0.24 * s, 0.069 * s, 0.151 * s, 8, STEEL);
    b.cone(p + y * 0.312, 0.071 * s, 0.038 * s, 0.117 * s, 8, SUN);
    for (h, r, w, metal) in [
        (-0.322, 0.069, 0.037, SUN),
        (-0.211, 0.188, 0.041, FILIGREE),
        (-0.164, 0.179, 0.014, SUN),
        (0.155, 0.192, 0.052, OLD),
        (0.181, 0.239, 0.03, SUN),
        (0.322, 0.102, 0.031, FILIGREE),
    ] {
        b.ring(p + y * h, s * r, 0.029 * s, w * s, 8, metal);
    }
    for i in 0..8 {
        let a = circle(i, 8);
        let d = rad(a);
        let mid = rad(a + PI / 8.);
        b.beam(p + d * s * 0.234 + y * 0.19, p + d * s * 0.063 + y * 0.33, 0.019 * s, SUN);
        b.beam(p + d * s * 0.178 + y * 0.151, p + d * s * 0.194 - y * 0.191, 0.024 * s, OLD);
        b.beam(p + mid * s * 0.182 + y * 0.041, p + d * s * 0.194 - y * 0.068, 0.009 * s, OLD);
        b.beam(p + mid * s * 0.182 + y * 0.041, p + rad(a + PI / 4.) * s * 0.194 - y * 0.068, 0.009 * s, OLD);
        b.beam(p + mid * s * 0.167 + y * 0.153, p + mid * s * 0.182 + y * 0.041, 0.008 * s, SUN);
    }
    let axis = Y.cross(rad(turn));
    b.arc(p + y * 0.456, axis, Y, 0.048 * s, 0.073 * s, 0.022 * s, 0., TAU, 12, OLD);
    b.crystal(p - y * 0.496, 0.042 * s, 0.173 * s, SUN);
}
fn lamp(b: &mut Builder, i: usize) {
    let a = circle(i, 12) + PI / 12.;
    let d = rad(a);
    let x = Y.cross(d);
    let p = OBS + d * 15.354 + Y * 4.874;
    let lens = p - d * 0.891 - Y * 0.784;
    // End the suspension chain at a fork bolted into the capital.
    b.pin(p + d * 0.174, -d * 0.284, 0.202, VERDIGRIS);
    b.pin(p - d * 0.091, -d * 0.094, 0.131, GOLD);
    b.beam(p, p - d * 0.971, 0.083, OLD);
    b.beam(p - Y * 0.013, p - d * 0.99 - Y * 0.013, 0.052, GOLD);
    let bracket =
        |t: f32| p - d * (0.752 - 0.839 * (FRAC_PI_2 * t).sin()) - Y * (0.531 - 0.504 * (FRAC_PI_2 * t).cos());
    let bracket = |t: f32| bracket(t) + d * 0.139;
    for j in 0..10 {
        let t = j as f32 / 10.;
        let s = t + 0.1;
        b.beam(bracket(t), bracket(s), 0.06, SUN);
    }
    b.beam(p - d * 0.891, lens + Y * 0.469, 0.032, OLD);
    b.crystal(p - d * 0.986 - Y * 0.069, 0.075, 0.142, SUN);
    for side in [-1., 1.] {
        let f = p + x * side * 0.451;
        b.beam(f, p - d * 0.491, 0.035, OLD);
        b.pin(f + d * 0.241, -d * 0.265, 0.061, SUN);
    }
    watch_light(b, lens, 0.976, a, true);
    b.walk.lamps.push((lens, 3.01));
}

fn arch(b: &mut Builder, i: usize) {
    let a = circle(i, 12);
    let d = rad(a);
    let x = Y.cross(d);
    let mid = OBS + d * 15.813;
    let high = matches!(i, 0 | 6 | 10);
    let (sill, e, belt): (f32, f32, f32) = if high { (6.411, 0.528, 0.409) } else { (5.281, 0.891, 0.588) };
    for side in [-1., 1.] {
        let at = |u: f32, w: f32, depth: f32| {
            let radius = 3.633 + e + belt * w;
            let t = (e / radius).acos() * u;
            mid + x * side * (radius * t.cos() - e) + Y * (sill + radius * t.sin()) - d * depth
        };
        for k in 0..26 {
            let v = k as f32 / 26.;
            let w = v + 1. / 26.;
            for (off, z, width, c) in
                [(0.038, 0.478, 0.029, GOLD), (0.226, 0.435, 0.046, STEEL), (0.791, 0.429, 0.024, SUN)]
            {
                b.beam(at(v, off, z), at(w, off, z), width, c);
            }
            let t = (v + w) * 0.5;
            let n = if k % 2 == 0 { 0.661 } else { 0.372 };
            let l = if k % 2 == 0 { 0.372 } else { 0.661 };
            b.beam(at(v, n, 0.426), at(w, l, 0.426), 0.023, if k % 2 == 0 { SUN } else { OLD });
            if k % 2 == 1 && k < 24 {
                let p = at(t, 0.504, 0.422);
                b.pin(p, -d * 0.042, 0.073, OLD);
                b.pin(p - d * 0.037, -d * 0.019, 0.046, if k % 4 == 1 { GOLD } else { VERDIGRIS });
            }
        }
        // The blind medallions in the spandrels indicate the direction
        // of the three paths in, visible from the floor of the archive.
        if !high {
            let q = mid + x * side * 3.29 + Y * 9.196 - d * 0.489;
            for k in 0..8 {
                let t = circle(k, 8);
                let u = x * t.cos() + Y * t.sin();
                let v = x * (-t.sin()) + Y * t.cos();
                let tip = q + u * 0.423;
                let short = q + u * 0.207;
                let wing = q + u * 0.272 + v * 0.059;
                let c = if k % 2 == 0 { SUN } else { VERDIGRIS };
                b.poly(&[tip, wing, short], -d, c);
                b.poly(&[tip, wing - v * 0.118, short], -d, OLD);
            }
            b.pin(q + d * 0.041, -d * 0.109, 0.099, STEEL);
            b.pin(q - d * 0.067, -d * 0.031, 0.072, 0x126cb1cb);
        }
        // Pierced scrolls pick up the bevel on the leading edge of the
        // arch. Keep the lens opening clear of trim.
        if i != 10 {
            let arm = |t: f32| at(1. - 0.286 * t, -0.013, 0.407) - Y * (0.551 * (PI * t).sin());
            for k in 0..13 {
                let t = k as f32 / 13.;
                b.beam(arm(t), arm(t + 1. / 13.), 0.037, OLD);
                if k % 3 == 1 {
                    b.beam(arm(t), at(1. - 0.286 * t, 0., 0.437), 0.023, GOLD);
                }
            }
        }
    }
    if i != 10 {
        let rr = 3.633 + e;
        let crown = mid + Y * (sill + (rr * rr - e * e).sqrt() + belt * 0.317) - d * 0.607;
        b.bx(crown + d * 0.087, vec3(0.254, 0.531, 0.296), a, OLD);
        b.box_axes(crown - d * 0.081, (x + Y) * 0.164, (x - Y) * 0.164, d * 0.042, SUN);
        b.box_axes(crown - d * 0.134, (x + Y) * 0.124, (x - Y) * 0.124, d * 0.018, STEEL);
        b.box_axes(crown - d * 0.162, (x + Y) * 0.052, (x - Y) * 0.052, d * 0.014, 0x12b5ceee);
        b.crystal(crown - Y * 0.559, 0.089, 0.313, SUN);
    }
}

// Each plumb still has a zero. Below it, a roundel gives the observer
// the same constellation as the floor and the small chart on the desk.
fn pointing(b: &mut Builder, i: usize) {
    let a = circle(i, 12) + PI / 12.;
    let d = rad(a);
    let x = Y.cross(d);
    let p = OBS + d * 15.482 + Y * 2.669;
    let silver = 0xf3dae3ef;
    let warm = 0x03e9c587;
    for (r, t, z, h, c) in [
        (0., 0.318, -0.016, 0.079, STEEL),
        (0.314, 0.339, 0.037, 0.056, OLD),
        (0.277, 0.307, 0.053, 0.043, warm),
        (0.251, 0.266, 0.042, 0.031, VERDIGRIS),
        (0.201, 0.205, 0.024, 0.011, FILIGREE),
    ] {
        b.arc(p - d * z, x, Y, if r < 0.0001 { 0.0001 } else { r }, t, h, 0., TAU, 28, c);
    }
    for j in 0..24 {
        let a = circle(j, 24);
        let t = x * a.cos() + Y * a.sin();
        let s = p - d * 0.043;
        b.beam(
            s + t * 0.243,
            s + t * (if j % 6 == 0 { 0.177 } else { 0.218 }),
            0.009,
            if j % 6 == 0 { silver } else { warm },
        );
    }
    let stars = super::asterism::CHART[i];
    let point = |(u, v): (i8, i8)| p - d * 0.044 + x * (0.023 * u as f32) + Y * (0.023 * v as f32);
    for pair in stars.windows(2) {
        b.beam(point(pair[0]), point(pair[1]), 0.0076, silver);
    }
    for (j, &star) in stars.iter().enumerate() {
        if stars[..j].contains(&star) {
            continue;
        }
        let o = point(star);
        b.pin(o, -d * 0.021, if j == 0 { 0.03 } else { 0.019 }, if j == 0 { 0x11ffcf7c } else { 0x1291bad1 });
    }
    for k in [-1., 1.] {
        let mid = p - d * 0.014;
        let rad = Y * k;
        let hi = if k > 0. { 0.762 } else { 1.072 };
        let at = mid + rad * hi;
        b.beam(mid + rad * 0.333, at, 0.026, OLD);
        b.beam(mid + rad * 0.343 - d * 0.019, at - d * 0.019, 0.012, warm);
        b.crystal(at - Y * 0.11, 0.054, 0.214, VERDIGRIS);
        b.pin(at, -d * 0.073, 0.026, warm);
        for sign in [-1., 1.] {
            let axis = sign * x;
            let bend = |u: f32| mid + rad * (0.211 + (0.633 - 0.212) * u) + axis * (0.249 * (1. - u) * (1. - u));
            for j in 0..8 {
                b.beam(bend(j as f32 / 8.), bend((j + 1) as f32 / 8.), 0.014, SUN);
            }
            let case = p + axis * 0.306;
            b.beam(case + Y * k * 0.139, case + rad * (hi + 0.019), 0.024, OLD);
            b.pin(case + rad * (hi + 0.019), -d * 0.022, 0.038, warm);
        }
    }
}

fn oculus(b: &mut Builder) {
    let center = OBS + Y * 16.872;
    for (r, z, w, c) in [
        (2.403, 0., 0.051, SUN),
        (2.181, 0.208, 0.041, OLD),
        (2.236, 0.137, 0.024, SUN),
        (1.982, 0.289, 0.031, VERDIGRIS),
        (2.986, 0., 0.016, SUN),
    ] {
        b.ring(center + Y * z, r, w, 0.041, 72, c);
    }
    for j in 0..24 {
        let a = circle(j, 24);
        let d = rad(a);
        let x = Y.cross(d);
        let p = center + d * 2.451;
        let q = center + d * 2.16 + Y * 0.213;
        b.beam(p, q, 0.032, FILIGREE);
        let blade = |t: f32| q - d * t * 0.646 + Y * t * 0.214;
        if j % 2 == 0 {
            let un = blade(0.257);
            let tip = blade(1.);
            for side in [-1., 1.] {
                b.poly(&[q, un + x * side * 0.129, tip, un - Y * 0.093], -Y, if side > 0. { SUN } else { FILIGREE });
                b.beam(q, un + x * side * 0.129, 0.023, GOLD);
                b.beam(un + x * side * 0.129, tip, 0.023, GOLD);
            }
            b.pin(un - Y * 0.105, -Y * 0.04, 0.058, 0x12afcfea);
        }
        // The inner oculus remains open to the stars.
        let next = rad(a + PI / 12.);
        let s = center + Y * 0.262 + next * 1.985;
        b.beam(q, s, 0.024, OLD);
        b.beam(q, center + d * 1.979 + Y * 0.278, 0.043, FILIGREE);
        let cap = center + d * 2.613 - Y * 0.045;
        b.pin(cap, -Y * 0.038, 0.064, OLD);
        b.pin(cap - Y * 0.032, -Y * 0.034, 0.039, SUN);
        let socket = OBS + d * 5.705 + Y * 11.776;
        b.bx(socket, vec3(0.209, 0.357, 0.162), a, if j % 2 == 0 { OLD } else { STEEL });
        b.pin(socket - d * 0.11, -d * 0.048, 0.069, SUN);
        b.beam(socket + d * 0.036 - Y * 0.176 - Y * 0.011, socket + d * 0.022 - Y * 0.227, 0.069, FILIGREE);
        let root = socket + Y * 0.202;
        if j % 2 == 1 {
            b.beam(root, root - d * 0.048 + Y * 0.221, 0.077, SUN);
            b.crystal(root - d * 0.048 + Y * 0.072, 0.103, 0.434, VERDIGRIS);
        }
    }
}

pub fn fit(b: &mut Builder) {
    oculus(b);
    super::selene::roof(b);
    for i in 0..12 {
        lamp(b, i);
        pointing(b, i);
        arch(b, i);
    }
}

// A few flecks of vellum and sand cross the openings. Give them a true
// location in the volume of the two rays used by finish.wgsl. The mesh
// stays a minute six-point body even when viewed from the opposite side.
pub(super) fn dust(b: &mut Builder) {
    let mut rng = Rng(991014);
    for (kind, p, d, r, width, count) in [
        (0, vec3(-9.87, 5.438, 5.62), vec3(-0.86, 0.47, 0.59), 5.96, 1.672, 203),
        (1, vec3(11.24, 5.302, -19.471), vec3(0.42, 0.566, -0.727), 4.258, 1.387, 137),
        (1, vec3(12.862, 5.55, -23.546), vec3(0.51, 0.471, -0.71), 2.341, 2.13, 86),
    ] {
        let n = d.normalize();
        let u = n.cross(Y).normalize();
        let v = u.cross(n);
        for _ in 0..count {
            let t = rng.range(-1., 1.);
            let a = rng.angle();
            let radius = width * rng.next().sqrt() * (1. - t * t).sqrt();
            let at = OBS + p + n * t * r + radius * (u * a.cos() + v * a.sin());
            let seed = rng.next();
            let hue = if kind == 0 { 0x10c9e3ff } else { 0x10ffe4a7 };
            // The shader varies just the radius about this position. Keep
            // the authored points distinct for culling and the normal pass.
            let axes = [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z, Y, -Y];
            let point = |k: usize| at + axes[k] * 0.006;
            let uv = |k: usize| [202. + seed, k as f32];
            for j in 0..4 {
                let i = (j + 1) % 4;
                for top in [4, 5] {
                    b.mapped(
                        &[point(j), point(i), point(top)],
                        (axes[j] + axes[i] + axes[top]).normalize(),
                        hue,
                        &[uv(j), uv(i), uv(top)],
                    );
                }
            }
        }
    }
}
