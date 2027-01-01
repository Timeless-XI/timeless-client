//! The stair carpet is continuous over all twenty-two nosings. A ring of
//! winter stars above the landing frames the view back into the chamber.
use super::{
    atelier::paint,
    mesh::*,
    scriptorium::{AT, landing},
    vault::watch_light,
};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const DARK: u32 = 0x04303942;
const IRON: u32 = 0x0350514d;
const BRASS: u32 = 0x03c48b48;
const GOLD: u32 = 0x03edbc6c;
const BLUE: u32 = 0x04314553;
const PATINA: u32 = 0x03446660;
const SILVER: u32 = 0xf3a2bcca;
const LIGHT: u32 = 0x12bce1ff;

pub fn runner(b: &mut Builder, p: Vec3, run: f32, rise: f32, j: usize) {
    let d = rad(AT);
    let x = Y.cross(d);
    let width = 0.946;
    // The edge wraps over the projecting limestone nosing. The second
    // strip bridges the narrow shadow between the stone and the riser.
    let a = p + d * (0.5 * run + 0.002) + Y * 0.014;
    let c = p - d * (0.5 * run + 0.031) + Y * 0.014;
    let left = c - d * 0.009 - Y * 0.012;
    let lower = c - d * 0.009 - Y * (rise - 0.004);
    let fold = lower + d * 0.038 - Y * 0.006;
    let u = j as f32;
    let map = |s: f32| 190. + (u + s) / 4.;
    for (v, w, y, z, n) in [
        (c, a, 0.3, 1., Y),
        (left, c, 0.28, 0.3, (Y - d).normalize()),
        (lower, left, 0.051, 0.28, -d),
        (fold, lower, 0., 0.051, -d),
    ] {
        let uv = [[0., map(y)], [1., map(y)], [1., map(z)], [0., map(z)]];
        b.mapped(&[v - x * width, v + x * width, w + x * width, w - x * width], n, paint(38), &uv);
        for side in [-1., 1.] {
            let off = x * width * side;
            b.poly(&[v + off, w + off, w + off - n * 0.012, v + off - n * 0.012], x * side, 0x0e4d3528);
        }
    }
    let rod = a + Y * 0.017 - d * 0.021;
    b.beam(rod - x * 1.037, rod + x * 1.037, 0.018, BRASS);
    for s in [-1., 1.] {
        let q = rod + x * s;
        b.pin(q - Y * 0.013, Y * 0.057, 0.032, GOLD);
        b.box_axes(q - Y * 0.011, x * 0.027, Y * 0.023, d * 0.031, IRON);
    }
}
pub fn post_lamp(b: &mut Builder, p: Vec3) {
    let q = p + Y * 1.399;
    b.cone(q, 0.14, 0.118, 0.052, 8, BRASS);
    // Joined amber glass panes with the same fluting as the watch lights.
    for j in 0..8 {
        let a = rad(circle(j, 8));
        let e = rad(circle(j + 1, 8));
        let f = (a + e).normalize();
        for (h, r, t, w, v, u) in [(0.052, 0.101, 0.193, 0.145, 1., 0.48), (0.193, 0.145, 0.336, 0.078, 0.48, 0.)] {
            let p = q + Y * h;
            let z = q + Y * t;
            b.mapped(
                &[p + a * r, p + e * r, z + e * w, z + a * w],
                f,
                0x11ffc879,
                &[[73., v], [74., v], [74., u], [73., u]],
            );
        }
        let face = q + f * 0.143 + Y * 0.201;
        let side = Y.cross(f);
        b.poly(
            &[face - side * 0.029, face + Y * 0.081 - f * 0.031, face + side * 0.029, face - Y * 0.087 - f * 0.026],
            f,
            BRASS,
        );
        b.pin(face, -f * 0.016, 0.016, BLUE);
    }
    b.cone(q + Y * 0.336, 0.078, 0.112, 0.027, 8, BRASS);
    b.cone(q + Y * 0.363, 0.112, 0.041, 0.099, 8, DARK);
    b.crystal(q + Y * 0.442, 0.039, 0.104, GOLD);
    for (y, r, h) in [(0.047, 0.121, 0.027), (0.192, 0.152, 0.022), (0.337, 0.091, 0.021)] {
        b.ring(q + Y * y, r, 0.019, h, 8, GOLD);
    }
    for j in 0..8 {
        let dir = rad(circle(j, 8));
        let v = q + Y * 0.194 + dir * 0.151;
        b.beam(q + Y * 0.041 + dir * 0.114, v, 0.016, IRON);
        b.beam(v, q + Y * 0.353 + dir * 0.084, 0.014, BRASS);
    }
}

fn hanging(b: &mut Builder, ring: Vec3, x: Vec3, d: Vec3, s: f32) {
    let z = -d;
    let p = ring + z * 0.182;
    b.beam(p - x * 0.673 * s, p + x * 0.673 * s, 0.049 * s, BRASS);
    for side in [-1., 1.] {
        let bracket = p + x * 0.517 * side * s;
        b.beam(bracket - d * 0.031, bracket + d * 0.19, 0.044 * s, IRON);
        b.pin(p + x * side * 0.639 * s, x * side * 0.078 * s, 0.067 * s, GOLD);
    }
    let point = |u: f32, v: f32| {
        let fold = u.abs().powf(2.37);
        let a = u * 4.31 * PI;
        let billow = 0.021 * a.cos() * fold + 0.019 * (a + v * 0.899).sin() * fold + 0.059 * (1. - u * u) * v;
        p + x * (u * 0.489) * s - Y * (v * 1.691 + 0.032 + 0.018 * (1. - u * u)) * s + z * billow * s
    };
    for j in 0..=6 {
        let q = point((j as f32 / 3. - 1.) * 0.922, 0.);
        b.arc(q.with_y(p.y), z, Y, 0.029, 0.043, 0.027, 0., TAU, 12, GOLD);
        b.beam(q - Y * 0.028, q.with_y(p.y), 0.024 * s, BRASS);
    }
    for j in 0..32 {
        let l = j as f32 / 32.;
        let r = l + 1. / 32.;
        for m in 0..6 {
            let y0 = m as f32 / 6.;
            let y1 = (m + 1) as f32 / 6.;
            let q = point(l * 2. - 1., y0);
            let w = point(r * 2. - 1., y0);
            let verts = [q, w, point(r * 2. - 1., y1), point(l * 2. - 1., y1)];
            let n = (w - q).cross(-Y).normalize_or(-d);
            b.mapped(&verts, n, 0xe3a8c1dc, &[[l, y0], [r, y0], [r, y1], [l, y1]]);
        }
    }
    let tip = point(0., 0.988);
    b.crystal(tip - Y * 0.161 * s, 0.041 * s, 0.216 * s, GOLD);
}
fn lunette(b: &mut Builder, p: Vec3, x: Vec3, d: Vec3) {
    let f = -d;
    // Lines of the star map meet the springing of the glazed roof. The
    // central opening gives an unobstructed view of the sky beyond.
    for (r, w, c) in [(1.97, 0.052, PATINA), (1.819, 0.037, GOLD), (1.424, 0.031, BRASS), (0.364, 0.056, SILVER)] {
        b.arc(p, x, Y, r - w, r, 0.117, -PI * 0.5, PI, 44, c);
    }
    for k in 0..=12 {
        let a = -PI * 0.5 + PI * k as f32 / 12.;
        let n = x * a.sin() + Y * a.cos();
        let right = x * a.cos() - Y * a.sin();
        b.beam(p + n * 1.41, p + n * 1.96, 0.043, BRASS);
        if k == 12 {
            continue;
        }
        let mid = a + PI / 24.;
        let q = x * mid.sin() + Y * mid.cos();
        let r = x * mid.cos() - Y * mid.sin();
        let crest = p + q * 1.638;
        for s in [-1., 1.] {
            b.beam(crest + r * 0.194 * s, crest + q * 0.186, 0.025, GOLD);
            b.beam(crest + r * 0.194 * s, crest - q * 0.178, 0.024, PATINA);
        }
        b.pin(crest - f * 0.048, f * 0.119, 0.066, BRASS);
        b.pin(crest + f * 0.063, f * 0.034, 0.039, LIGHT);
        if k % 2 == 1 {
            b.beam(p + n * 1.436, p + n * 0.34, 0.032, IRON);
            let tip = p + n * 1.043;
            b.box_axes(tip, (n + right) * 0.076, (n - right) * 0.076, d * 0.034, BRASS);
            b.box_axes(tip + f * 0.042, (n + right) * 0.046, (n - right) * 0.046, d * 0.016, BLUE);
        }
    }
    b.pin(p + f * 0.029, f * 0.053, 0.214, BRASS);
    b.pin(p + f * 0.073, f * 0.026, 0.153, BLUE);
    b.pin(p + f * 0.109, f * 0.021, 0.074, LIGHT);
}

pub fn dress(b: &mut Builder) {
    let d = rad(AT);
    let x = Y.cross(d);
    let c = landing() + d * 2.639;
    let sill = c - d * 3.54;
    lunette(b, sill + Y * 6.744, x, d);
    for side in [-1., 1.] {
        let sx = x * side;
        let q = sill + sx * 4.283 - d * 0.134;
        // Banner cassettes are bolted into the roof tie.
        let bight = q + Y * 5.359;
        b.beam(bight + Y * 0.796, bight, 0.056, IRON);
        for t in [-1., 1.] {
            b.beam(bight + x * t * 0.499, bight + Y * 0.718 + x * t * 0.682, 0.048, BRASS);
        }
        hanging(b, bight, x, d, 1.109);
        let panel = q - d * 0.359 - Y * 0.618;
        b.bx(panel + d * 0.145, vec3(3.027, 0.861, 0.279), AT, DARK);
        b.panel(panel, -x * 1.478, Y * 0.371, relief(52), 5., 1.);
        for k in [0.382, -0.382] {
            b.beam(panel - x * 1.502 + Y * k, panel + x * 1.502 + Y * k, 0.046, BRASS);
        }
        let at = sill + sx * 2.22 - d * 0.254;
        for (h, w, r) in [(0.711, 0.076, 0.273), (2.81, 0.039, 0.213), (3.177, 0.059, 0.226)] {
            b.bx(at + Y * h, vec3(r * 2.1, w, 0.082), AT, BRASS);
        }
        // Brass circular tracery in front of the blind panels; inset,
        // like the work surrounding the glass in the chamber below.
        let medal = at + Y * 1.976 - d * 0.026;
        b.arc(medal, x, Y, 0.167, 0.213, 0.082, 0., TAU, 24, BRASS);
        b.pin(medal, -d * 0.052, 0.155, BLUE);
        super::selene::badges(b, medal, x, d, side);
        for u in [-1., 1.] {
            let crown = medal + Y * 0.689 * u;
            for v in [-1., 1.] {
                b.beam(medal + x * 0.183 * v, crown, 0.028, BRASS);
            }
            b.pin(crown, -d * 0.026, 0.042, GOLD);
        }
        let p = sill + sx * 6.61 + Y * 3.291 - d * 0.389;
        b.beam(p, p + d * 0.418, 0.061, IRON);
        b.beam(p, p - Y * 0.35, 0.028, BRASS);
        watch_light(b, p - Y * 0.762, 0.901, AT, true);
        b.walk.lamps.push((p - Y * 0.762, 2.811));
    }
}

// The rail is swept in its own frame. A turned crown sits over a
// double rabbet. The walnut figure follows the incline across all posts.
pub(super) fn handrail(b: &mut Builder, a: Vec3, z: Vec3, side: f32) {
    let d = rad(AT);
    let x = Y.cross(d);
    let t = (z - a).normalize();
    let y = t.cross(x);
    let length = (z - a).length();
    let post = |j: f32| a + t * (length * j / 22.) + Y * 0.975;
    // one side, from the bottom of the plinth to the centre of the palm rest
    let section = [
        (0., -0.049, IRON),
        (0.043, -0.049, IRON),
        (0.061, -0.037, GOLD),
        (0.061, -0.027, BRASS),
        (0.054, -0.023, DARK),
        (0.052, -0.016, 0),
        (0.067, -0.003, 0),
        (0.078, 0.014, 0),
        (0.079, 0.029, 0),
        (0.073, 0.044, 0),
        (0.062, 0.056, 0),
        (0.037, 0.067, 0),
        (0.006, 0.071, GOLD),
        (0., 0.071, GOLD),
    ];
    for k in [0., 11.] {
        let p = post(k) + t * 0.131;
        let q = post(k + 11.) - t * 0.131;
        for s in [-1., 1.] {
            let off = |i: usize| x * section[i].0 * s + y * section[i].1;
            for i in 0..section.len() - 1 {
                let norm = (off(i + 1) - off(i)).cross(t).normalize() * s;
                let pts = [p + off(i), p + off(i + 1), q + off(i + 1), q + off(i)];
                let c = section[i].2;
                if c != 0 {
                    b.poly(&pts, norm, c);
                } else {
                    let u = -215. + 0.034 * k + 0.14 * side;
                    let v = (i as f32 * 0.021) * s;
                    let w = v + 0.021 * s;
                    let l = u + p.distance(q) * 0.435;
                    b.mapped(&pts, norm, paint(38), &[[u, v], [u, w], [l, w], [l, v]]);
                }
            }
        }
        // Four slim joint straps at the balusters on each run.
        for i in [1., 5., 6., 10.] {
            let pt = post(i + k);
            let metal = if i == 1. || i == 10. { BRASS } else { PATINA };
            for s in [-1., 1.] {
                for j in 0..section.len() - 1 {
                    let edge = |j: usize| pt + (x * s * section[j].0 + y * section[j].1) * 1.047;
                    let a = edge(j);
                    let z = edge(j + 1);
                    let n = (z - a).cross(t).normalize() * s;
                    let w = t * 0.013;
                    b.poly(&[a - w, z - w, z + w, a + w], n, metal);
                }
                b.pin(pt + x * s * 0.078 + y * 0.021, x * s * 0.009, 0.006, GOLD);
            }
        }
    }
    for j in 1..22 {
        if j == 11 {
            continue;
        }
        let q = a.lerp(z, j as f32 / 22.);
        for (h, r) in [(0.231, 0.039), (0.269, 0.031), (0.813, 0.032), (0.841, 0.036)] {
            b.drum(q + Y * h, r, 0.021, 8, BRASS);
        }
        if j % 2 == 0 {
            let axis = x * (-side);
            let q = q + Y * 0.57;
            b.pin(q + axis * 0.033, axis * 0.013, 0.049, BRASS);
            b.pin(q + axis * 0.041, axis * 0.013, 0.038, BLUE);
            b.pin(q + axis * 0.054, axis * 0.009, 0.019, SILVER);
        }
    }
}
pub(super) fn nosing(b: &mut Builder, p: Vec3, run: f32) {
    let d = rad(AT);
    let x = Y.cross(d);
    let nose = p - d * (run * 0.5 + 0.022);
    for side in [-1., 1.] {
        let u = x * side;
        let l = nose + u * 0.943;
        let r = nose + u * 1.621;
        let curve = |t: f32| (Y * t.cos() - d * t.sin()) * 0.014 - Y * 0.014;
        for i in 0..4 {
            let t = i as f32 * PI * 0.125;
            let a = curve(t);
            let z = curve(t + PI * 0.125);
            b.poly(&[l + a, l + z, r + z, r + a], (a + z + Y * 0.028).normalize(), 0x02c2af96);
        }
        let c = l - d * 0.014 - Y * 0.027;
        let f = r - d * 0.014 - Y * 0.027;
        b.poly(&[c, f, f + Y * 0.013, c + Y * 0.013], -d, 0x02bda98d);
        b.beam(c - Y * 0.014, f - Y * 0.014, 0.008, BRASS);
        for s in [0.051, 0.072] {
            let a = l + d * s + Y * 0.002;
            let z = r + d * s + Y * 0.002;
            b.beam(a, z, 0.004, 0x04555149);
        }
    }
}

// Reverse of the arch, visible on the way back down. A pair of brass
// meridian scales, drilled from the rear, follows the thirteenth joint
// of each half-arch. Keep the space over the centre of the glass open.
pub(super) fn return_arch(b: &mut Builder) {
    let d = rad(AT);
    let x = Y.cross(d);
    let centre = super::islands::OBS + d * 15.813 + Y * 5.281;
    for sign in [-1., 1.] {
        let at = |t: f32, band: f32, lift: f32| {
            let r = 4.524 + 0.588 * band;
            let a = t * (0.891 / r).acos();
            centre + x * sign * (r * a.cos() - 0.891) + Y * (r * a.sin()) + d * lift
        };
        for j in 0..26 {
            let a = j as f32 / 26.;
            let z = (j + 1) as f32 / 26.;
            for (k, w, c) in [(0.076, 0.056, BRASS), (0.161, 0.018, GOLD), (0.819, 0.067, IRON), (0.914, 0.018, BRASS)]
            {
                b.beam(at(a, k, 0.417), at(z, k, 0.417), w, c);
            }
            let k = (a + z) * 0.5;
            let q = at(k, 0.463, 0.431);
            let r = at(k, 0.847, 0.435);
            let u = at(k, 0.198, 0.435);
            let y = (z - a) * 0.309;
            let l = at(k - y, 0.479, 0.434);
            let h = at(k + y, 0.479, 0.434);
            b.poly(&[l, r, h, u], d, if j % 2 == 0 { BLUE } else { DARK });
            b.poly(&[l + 0.004 * d, q + 0.034 * d, u], (d + Y * 0.487).normalize(), BRASS);
            b.poly(&[h + 0.004 * d, u, q + 0.034 * d], (d - Y * 0.487).normalize(), PATINA);
            if j % 2 == 0 {
                b.pin(q + d * 0.026, d * 0.027, 0.036, GOLD);
            }
        }
        // One dial on each jamb. The elongated kite is split down its
        // spine, so the opposed facets catch the two lamps differently.
        let a = AT + sign * PI / 12.;
        let n = rad(a);
        let v = Y.cross(n);
        let post = super::islands::OBS + n * 16.37;
        let p = post + n * 0.851 + Y * 3.072;
        b.bx(p - n * 0.039, vec3(0.572, 2.481, 0.116), a, DARK);
        b.panel(p + n * 0.023, v * 0.252, Y * 1.173, relief(55), 1., 2.);
        for hand in [-1., 1.] {
            let u = v * hand;
            let strip = p + u * 0.29 + n * 0.039;
            b.beam(strip - Y * 1.139, strip + Y * 1.139, 0.027, BRASS);
            let fan = p + Y * (1.097 * hand) + n * 0.047;
            for s in [-1., 1.] {
                let q = fan + v * s * 0.288;
                b.beam(q, fan + Y * 0.239 * hand, 0.041, BRASS);
                b.pin(q - n * 0.041, n * 0.063, 0.054, BLUE);
                b.pin(q + n * 0.011, n * 0.043, 0.027, GOLD);
                let rim = p + n * 0.058 + Y * 0.193 * hand;
                b.beam(rim + v * s * 0.301, fan - Y * 0.027 * hand, 0.028, GOLD);
            }
            let crown = fan - Y * hand * 0.392;
            b.beam(crown - Y * 0.269, crown + Y * 0.21, 0.039, BRASS);
            let boss = crown + Y * 0.172 * hand + n * 0.028;
            b.box_axes(boss, (v + Y) * 0.069, (v - Y) * 0.069, n * 0.024, BRASS);
            b.box_axes(boss + n * 0.027, (v + Y) * 0.044, (v - Y) * 0.044, n * 0.014, BLUE);
        }
        let face = p + n * 0.097;
        for (r, t, c, w) in [
            (0.001, 0.357, BLUE, 0.041),
            (0.309, 0.333, PATINA, 0.052),
            (0.339, 0.383, BRASS, 0.063),
            (0.375, 0.404, GOLD, 0.038),
        ] {
            b.arc(face, v, Y, r, t, w, 0., TAU, 40, c);
        }
        for j in 0..12 {
            let theta = circle(j, 12) + sign * 0.181;
            let ray = v * theta.sin() + Y * theta.cos();
            let tangent = v * theta.cos() - Y * theta.sin();
            let foot = face + n * 0.026;
            let point = foot + ray * if j % 3 == 0 { 0.296 } else { 0.209 };
            let l = foot + ray * 0.13 + tangent * 0.031;
            let r = foot + ray * 0.13 - tangent * 0.031;
            let gem = foot + ray * 0.062 + n * 0.026;
            b.poly(&[l, point, gem], (n + tangent * 0.71).normalize(), GOLD);
            b.poly(&[r, gem, point], (n - tangent * 0.71).normalize(), BRASS);
            b.pin(foot + ray * 0.353, n * 0.019, 0.024, IRON);
        }
        b.pin(face + n * 0.023, n * 0.086, 0.092, BRASS);
        b.pin(face + n * 0.105, n * 0.018, 0.063, if sign < 0. { LIGHT } else { 0x11ffdd84 });
        // Carry the warm line up the two backs of the archivolt. The
        // cap is tapered so the inlay comes forward by degrees.
        let c = post + n * 0.838 + Y * 5.369;
        for k in [-1., 1.] {
            let q = c + v * k * 0.289;
            b.beam(q, q + Y * 3.913 - n * 0.164, 0.046, BRASS);
            b.beam(q, c + Y * 0.379, 0.047, GOLD);
            b.pin(q - n * 0.061, n * 0.117, 0.078, IRON);
            for y in [0.792, 1.964, 3.136] {
                b.pin(q + (Y - n * 0.043) * y - n * 0.034, n * 0.116, 0.048, BRASS);
            }
        }
    }
}
