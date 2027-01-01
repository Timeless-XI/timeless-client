//! On the south-west desk. Three homeward letters share a brass seal.
//! A blade, the vanes of a windmill and a seedling are cut into the wax.
//! Nothing is written on the outside, and these never set a story flag.
use super::{atelier::paint, mesh::*};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const GOLD: u32 = 0x03edd493;
const BRONZE: u32 = 0x0384582f;
const SILVER: u32 = 0xf3c7d5db;
const HIDE: u32 = 0x0457321c;
const AZURE: u32 = 0x0418304b;
const WAX: [u32; 3] = [0x04c53922, 0x04395a8d, 0x04266846];
const PAPER: u32 = 0x02e3c396;
const ROPE: u32 = 0x03c69155;

// The surface is a tiny intaglio. The middle layer has a scalloped edge
// where pressure from the stamp pushed the soft material out of round.
fn seal(b: &mut Builder, p: Vec3, x: Vec3, d: Vec3, id: usize) {
    let colour = WAX[id];
    // The outside bead bulges where wax escapes from the seal, while the
    // circular face stays crisp. The three impressions have different lips.
    let section = [
        (-0.0011, 0.0493, 1.),
        (0.0006, 0.0516, 1.),
        (0.0023, 0.0508, 0.971),
        (0.0039, 0.0486, 0.877),
        (0.0054, 0.0453, 0.685),
        (0.0074, 0.042, 0.46),
        (0.0094, 0.0406, 0.278),
        (0.0111, 0.0401, 0.154),
        (0.0123, 0.0383, 0.079),
        (0.0128, 0.0365, 0.023),
        (0.0124, 0.0348, 0.),
        (0.0112, 0.0339, 0.),
        (0.0092, 0.0327, 0.),
        (0.0088, 0.0289, 0.),
    ];
    let pos = |i: usize, j: usize| {
        let theta = circle(i % 64, 64);
        let a = theta + 2.179 * id as f32;
        let (h, r, w) = section[j];
        let spread =
            (0.0032 * (a * 3.).sin() + 0.0046 * (a * 5.).cos() + 0.002 * (a * 11.).sin() + 0.0039 * a.cos()) * w;
        let drop = w * (0.00058 * (a * 4.).cos() + 0.00082 * (a * 11.).sin());
        let height = h + drop * if j == 0 { 0. } else { 1. };
        p + Y * height + (d * theta.cos() + x * theta.sin()) * (r + spread)
    };
    let at = |i: usize, j: usize| {
        let q = pos(i, j);
        let along = pos(i + 1, j) - pos(i + 63, j);
        let rise = pos(i, (j + 1).min(section.len() - 1)) - pos(i, j.saturating_sub(1));
        let n = along.cross(rise).normalize_or(Y);
        (q, n, [-88. + i as f32 / 64., j as f32 / 13.])
    };
    for i in 0..64 {
        for j in 0..section.len() - 1 {
            let quad = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            b.smooth(&quad.map(|s| s.0), &quad.map(|s| s.1), 0xe6000000 | (colour & 0xffffff), &quad.map(|s| s.2));
        }
    }
    // Small flecks left on the paper. Keep the red wax separate from
    // the blue and green, especially at the edges of the ribbon.
    for k in 0..4 {
        let t = circle(7 * k + 3, 30) + id as f32 * 1.221;
        let off = d * t.cos() + x * t.sin();
        let size = 0.0012 + ((k + id * 9) % 4) as f32 * 0.00069;
        let drip = p + off * 0.056 - Y * 0.0023;
        b.cone(drip, size, size * 0.861, 0.0022, 9, colour);
        b.cone(drip + Y * 0.0021, size * 0.861, size * 0.351, 0.0009, 9, tint(colour, 1.061));
    }
    b.ring(p + Y * 0.013, 0.032, 0.0013, 0.002, 40, ROPE);
    b.drum(p + Y * 0.0079, 0.031, 0.003, 32, colour);
    let q = p + Y * 0.0135;
    let a = |h: f32, v: f32| q + x * h * 0.001 - d * v * 0.001;
    let ink = tint(GOLD, 1.137);
    match id {
        0 => {
            // A long narrow blade and swept quillons.
            b.poly(&[a(-4.6, -9.), a(0., 24.), a(4.6, -9.)], Y, ink);
            b.beam(a(0., -21.), a(0., 9.), 0.0027, SILVER);
            for k in [-1., 1.] {
                b.beam(a(0., -9.), a(15.5 * k, -7.), 0.003, ink);
                b.beam(a(15.5 * k, -7.), a(17.5 * k, -1.), 0.0027, ink);
                b.poly(&[a(6. * k, 4.), a(13. * k, 15.), a(9. * k, 3.), a(12. * k, -2.)], Y, SILVER);
            }
            b.drum(a(0., -19.), 0.004, 0.002, 8, ink);
        }
        1 => {
            b.ring(q, 0.014, 0.003, 0.002, 24, ink);
            b.drum(q, 0.0051, 0.003, 8, SILVER);
            for j in 0..4 {
                let h = circle(j, 4) + 0.421;
                let r = x * h.cos() + d * h.sin();
                let u = Y.cross(r);
                b.poly(&[q + r * 0.004, q + r * 0.021 - u * 0.008, q + r * 0.023 + u * 0.004], Y, ink);
            }
        }
        _ => {
            b.beam(a(0., -22.), a(0., 12.), 0.003, ink);
            for sign in [-1., 1.] {
                for (r, h) in [(21., 1.), (16., 13.)] {
                    b.poly(
                        &[a(0., h - 11.), a(r * sign * 0.47, h + 1.), a(r * sign, h + 1.6), a(r * sign * 0.63, h - 7.)],
                        Y,
                        ink,
                    );
                }
            }
            b.poly(&[a(0., 7.), a(-4., 14.), a(0., 24.), a(4., 14.)], Y, SILVER);
        }
    }
    for j in 0..16 {
        b.drum(q + rad(circle(j, 16)) * 0.027, 0.00112, 0.0018, 6, ROPE);
    }
}

pub(super) fn letter(b: &mut Builder, p: Vec3, d: Vec3, id: usize) {
    let x = Y.cross(d);
    let s = p + Y * 0.007;
    let w = 0.173;
    let l = 0.109;
    b.box_axes(s, x * w, Y * 0.0059, d * l, PAPER);
    b.box_axes(s - Y * 0.0053, x * (w + 0.003), Y * 0.002, d * (l + 0.002), HIDE);
    let uv = |u: f32, v: f32| [-62. + u, v];
    let loc = |u: f32, v: f32, h: f32| s + x * w * (2. * u - 1.) + d * l * (2. * v - 1.) + Y * h;
    let layer = |b: &mut Builder, v: &[(f32, f32, f32)], tone: f32| {
        let mut coords = Vec::with_capacity(v.len());
        let mut ps = Vec::with_capacity(v.len());
        for &(u, t, h) in v {
            coords.push(uv(u, t));
            ps.push(loc(u, t, h));
        }
        b.mapped(&ps, Y, tint(paint(38), tone), &coords);
    };
    // Overlap the two gussets, the lower fold and finally the flap.
    layer(b, &[(0., 0., 0.0062), (0., 1., 0.0062), (0.51, 0.49, 0.0066)], 0.892);
    layer(b, &[(1., 0., 0.0062), (1., 1., 0.0062), (0.49, 0.49, 0.0066)], 0.924);
    layer(b, &[(0., 1., 0.0065), (0.499, 0.316, 0.0069), (1., 1., 0.0065)], 0.993);
    layer(b, &[(0., 0., 0.0071), (1., 0., 0.0071), (0.518, 0.641, 0.0088), (0.482, 0.641, 0.0088)], 1.);
    for side in [0., 1.] {
        let a = loc(side, 0., 0.0073);
        let z = loc(0.5, 0.659, 0.009);
        b.beam(a, z, 0.0021, 0x029f7455);
        b.beam(a + x * (0.5 - side) * 0.032, z - d * 0.009, 0.0017, ROPE);
    }
    let at = loc(0.5, 0.551, 0.009);
    for k in [-1., 1.] {
        let t = d * 0.077 + k * x * 0.031;
        let a = at + Y * 0.0007;
        let z = a + t;
        let u = 0.012 * (x - k * d * 0.401);
        let tint = WAX[id];
        b.poly(&[a - u, a + u, z + u, z - 0.011 * d], Y, tint);
        b.poly(&[a - u, z - 0.011 * d, z - u], Y, tint);
        b.beam(a, z - d * 0.012, 0.0018, ROPE);
    }
    seal(b, at + Y * 0.0015, x, d, id);
    if p.z < -300. {
        // A returning postmark in the narrow margin around one wax seal.
        let q = at + Y * 0.0036;
        let a = x * 0.098;
        let v = d * 0.098;
        let u = 152. + 2. * id as f32;
        b.mapped(
            &[q - a - v, q + a - v, q + a + v, q - a + v],
            Y,
            paint(38),
            &[[u, 147.], [u + 1., 147.], [u + 1., 148.], [u, 148.]],
        );
    }
}

// A little keyhole watch. Split hands on a white chapter ring, the key
// chained through the loop so it cannot be left behind on another desk.
fn watch(b: &mut Builder, p: Vec3, x: Vec3, d: Vec3) {
    let mut y = 0.;
    for (r, h, c) in [
        (0.079, 0.009, BRONZE),
        (0.089, 0.008, AZURE),
        (0.092, 0.004, BRONZE),
        (0.089, 0.014, GOLD),
        (0.084, 0.006, AZURE),
        (0.075, 0.002, PAPER),
    ] {
        b.drum(p + Y * y, r, h, 48, c);
        y += h;
    }
    let q = p + Y * y;
    for (r, w, h, c) in [
        (0.085, 0.006, 0.007, GOLD),
        (0.076, 0.004, 0.005, BRONZE),
        (0.056, 0.002, 0.0018, BRONZE),
        (0.044, 0.002, 0.0014, GOLD),
    ] {
        b.ring(q, r, w, h, 48, c);
    }
    b.drum(q, 0.0428, 0.001, 48, AZURE);
    for j in 0..60 {
        let t = circle(j, 60);
        let u = x * t.sin() - d * t.cos();
        let k = x * t.cos() + d * t.sin();
        let bold = j % 5 == 0;
        if bold {
            let a = q + u * 0.066 + Y * 0.0013;
            b.poly(&[a + k * 0.0032, a + u * 0.0078, a - k * 0.0032, a - u * 0.0082], Y, HIDE);
            b.poly(
                &[
                    a + k * 0.0014 + Y * 0.0004,
                    a + u * 0.005 + Y * 0.0004,
                    a - k * 0.0014 + Y * 0.0004,
                    a - u * 0.005 + Y * 0.0004,
                ],
                Y,
                BRONZE,
            );
            b.drum(q + u * 0.036 + Y * 0.0006, if j % 15 == 0 { 0.0029 } else { 0.0017 }, 0.0014, 8, GOLD);
        } else {
            b.box_axes(q + u * 0.069 + Y * 0.001, k * 0.00073, Y * 0.0004, u * 0.0029, HIDE);
        }
        let groove = p + u * 0.089 + Y * 0.029;
        b.beam(groove - Y * 0.005, groove + Y * 0.004, 0.0029, BRONZE);
    }
    // A rose engine cuts the enamel in shallow arcs between the hour
    // studs. A small eight-point star sits directly under the spindle.
    for j in 0..24 {
        let a = circle(j, 24);
        let u = x * a.sin() - d * a.cos();
        let t = x * a.cos() + d * a.sin();
        let cent = q + Y * 0.0012;
        let point = |k: usize| {
            let w = k as f32 / 6.;
            cent + u * (0.014 + w * 0.026) + t * (0.0072 * (w * PI).sin())
        };
        for k in 0..6 {
            let at = point(k);
            let end = point(k + 1);
            b.poly(&[at, end, end + t * 0.00047, at + t * 0.00047], Y, 0x033e7491);
        }
        if j % 3 == 0 {
            b.poly(&[cent, cent + u * 0.008 + t * 0.0028, cent + u * 0.024, cent + u * 0.008 - t * 0.0028], Y, BRONZE);
        }
    }
    // The two hands follow exactly the day value on the chimney clock.
    // Coordinates on the leaf are small offsets from the hub, independent
    // of where the watch has been placed and of the visitor's progress.
    for (minute, len, height, c) in [(false, 0.038, 0.0034, 0x12c4ddea), (true, 0.064, 0.0046, GOLD)] {
        let width = if minute { 0.0021 } else { 0.0038 };
        let leaf = |b: &mut Builder, pts: &[(f32, f32)], tone: u32, h: f32| {
            let offset = pts.iter().map(|&(m, n)| x * (m * width) - d * (n * len)).collect::<Vec<_>>();
            let verts = offset.iter().map(|o| q + Y * h + *o).collect::<Vec<_>>();
            let uv = offset.iter().map(|o| [-177. + o.x, (if minute { 1. } else { -1. }) + o.z]).collect::<Vec<_>>();
            b.mapped(&verts, Y, tone, &uv);
        };
        leaf(b, &[(0., -0.27), (0.62, 0.06), (1.03, 0.48), (0., 1.), (-1.03, 0.48), (-0.62, 0.06)], c, height);
        leaf(b, &[(0., 0.24), (0.471, 0.49), (0., 0.79), (-0.471, 0.49)], AZURE, height + 0.00038);
    }
    b.drum(q + Y * 0.001, 0.0048, 0.0049, 16, BRONZE);
    b.drum(q + Y * 0.0056, 0.0036, 0.0013, 16, GOLD);
    b.drum(q + Y * 0.0068, 0.0021, 0.0008, 12, AZURE);
    let s = p - d * 0.087 + Y * 0.024;
    b.pin(s, -d * 0.024, 0.013, BRONZE);
    b.arc(s - d * 0.029, x, d, 0.017, 0.022, 0.006, 0., TAU, 18, GOLD);
    let a = s - d * 0.047;
    let z = a + x * 0.234 + d * 0.19 - Y * 0.016;
    let loop_at =
        |t: f32| a.lerp(z, t) + x * 0.069 * (PI * t).sin() - d * 0.076 * (PI * t).sin() - Y * 0.008 * (PI * t).sin();
    // Uniform pitch all the way round the bend. A link end lies over the
    // hole of its neighbour, so the chain cannot open up near the key.
    let mut knots = [0f32; 65];
    for j in 1..65 {
        knots[j] = knots[j - 1] + loop_at(j as f32 / 64.).distance(loop_at((j - 1) as f32 / 64.));
    }
    let pitch = knots[64] / 35.;
    let link = |at: f32| {
        let length = (pitch * at).clamp(0., knots[64]);
        let k = knots.partition_point(|&p| p < length).clamp(1, 64);
        let frac = (length - knots[k - 1]) / (knots[k] - knots[k - 1]);
        loop_at((k as f32 - 1. + frac) / 64.)
    };
    for j in 0..36 {
        let t = j as f32;
        let p = link(t);
        let u = (link(t + 0.5) - link(t - 0.5)).normalize();
        let r = if j % 2 == 0 { Y.cross(u).normalize() } else { Y };
        b.arc(p, u, r, pitch * 0.56, pitch * 0.812, 0.0028, 0., TAU, 14, GOLD);
    }
    b.ring(z, 0.018, 0.005, 0.006, 24, BRONZE);
    b.beam(z - x * 0.016 + d * 0.007, z - x * 0.11 + d * 0.055, 0.009, GOLD);
    for j in [0.084, 0.104] {
        let q = z - x * j + d * j * 0.5;
        b.beam(q, q + d * 0.014 + x * 0.007, 0.008, BRONZE);
    }
}
pub(super) fn tray(b: &mut Builder, p: Vec3, d: Vec3) {
    let x = Y.cross(d);
    // p is 1.01 above the floor, a hair clear of the writing mat.
    for (i, shift, angle) in [(0, -0.432, -0.182_f32), (1, -0.023, 0.026), (2, 0.382, 0.133)] {
        let q = p + x * shift + d * if i == 1 { 0.088 } else { -0.003 };
        let front = d * angle.cos() + x * angle.sin();
        letter(b, q, front, i);
    }
    let q = p + d * 0.018 + x * 0.876 - Y * 0.009;
    watch(b, q, x, d);
    let stamp = p - x * 0.774 - d * 0.035 - Y * 0.009;
    let mut h = 0.;
    for (s, t, r, c) in [
        (0.054, 0.053, 0.018, BRONZE),
        (0.049, 0.041, 0.022, GOLD),
        (0.039, 0.018, 0.019, BRONZE),
        (0.018, 0.014, 0.026, HIDE),
        (0.014, 0.037, 0.091, 0x0ea65028),
        (0.037, 0.034, 0.004, GOLD),
        (0.034, 0.041, 0.019, HIDE),
        (0.041, 0.022, 0.021, 0x0ea65028),
    ] {
        b.cone(stamp + Y * h, s, t, r, 18, c);
        h += r;
    }
    for j in 0..3 {
        let q = stamp + x * (j as f32 - 1.) * 0.046 + d * 0.214;
        b.box_axes(q + Y * 0.019, x * 0.017, Y * 0.018, d * (0.099 - j as f32 * 0.011), WAX[j]);
        b.box_axes(q + Y * 0.019 - d * 0.021, x * 0.019, Y * 0.019, d * 0.026, PAPER);
        b.box_axes(q + Y * 0.04 - d * 0.021, x * 0.01, Y * 0.002, d * 0.014, ROPE);
    }
}
