//! Pottery shared by the hearth, the tea room and the market.
//! Profiles measure the vessel in its own space. Shoulder normals follow
//! the wheel, and the blue ground carries the same stars as the town.
use super::mesh::*;
use glam::Vec3;
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const BRONZE: u32 = 0x03976438;
const COPPER: u32 = 0xe6b96938;
const GOLD: u32 = 0x03e9b860;
const JADE: u32 = 0xe626636c;
const NAVY: u32 = 0xe62d4b75;
const CREAM: u32 = 0xe6f2ddbd;
const NOIR: u32 = 0x04242125;
const GRIP: u32 = 0x0e532d26;
const TEA: u32 = 0xe6652e18;

pub(super) fn wheel(b: &mut Builder, p: Vec3, s: f32, path: &[(f32, f32)], count: usize, c: u32, uv: f32) {
    let m = path.len() - 1;
    for j in 0..count {
        let at = |i: usize, k: usize| {
            let d = rad(circle(k % count, count));
            let a = path[i.saturating_sub(1)];
            let z = path[(i + 1).min(m)];
            let n = (d * (z.0 - a.0) - Y * (z.1 - a.1)).normalize_or(Y);
            let (h, r) = path[i];
            (p + (Y * h + d * r) * s, n, [uv + k as f32 / count as f32, i as f32 / m as f32])
        };
        for i in 0..m {
            let v = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
            b.smooth(&v.map(|f| f.0), &v.map(|f| f.1), c, &v.map(|f| f.2));
        }
    }
}

// Swept hollow spout, ear or handle. Each point is (reach, rise, gauge).
fn reed(b: &mut Builder, p: Vec3, d: Vec3, s: f32, pts: &[(f32, f32, f32)], n: usize, c: u32) {
    let x = Y.cross(d);
    let m = pts.len() - 1;
    for i in 0..m {
        let at = |j: usize, k: usize| {
            let (a, h, r) = pts[j];
            let l = pts[j.saturating_sub(1)];
            let u = pts[(j + 1).min(m)];
            let e = (d * (u.0 - l.0) + Y * (u.1 - l.1)).normalize_or(Y);
            let f = e.cross(x);
            let t = circle(k % n, n);
            let dir = f * t.sin() + x * t.cos();
            (p + (a * d + h * Y + r * dir) * s, dir, [-92. + k as f32 / n as f32, j as f32 / m as f32])
        };
        for k in 0..n {
            let a = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            b.smooth(&a.map(|f| f.0), &a.map(|f| f.1), c, &a.map(|f| f.2));
        }
    }
}
pub(super) fn kettle(b: &mut Builder, p: Vec3, dir: Vec3, scale: f32, red: bool) {
    let d = dir.normalize();
    let x = Y.cross(d);
    let c = if red { COPPER } else { JADE };
    let s = if red { scale * 1.164 } else { scale };
    let rim = if red { GOLD } else { BRONZE };
    b.drum(p, 0.112 * s, 0.027 * s, 28, NOIR);
    wheel(
        b,
        p,
        s,
        &[
            (0.016, 0.105),
            (0.022, 0.12),
            (0.033, 0.142),
            (0.064, 0.166),
            (0.102, 0.181),
            (0.143, 0.184),
            (0.186, 0.176),
            (0.223, 0.157),
            (0.247, 0.128),
            (0.257, 0.104),
            (0.261, 0.1),
            (0.267, 0.106),
        ],
        36,
        c,
        if red { -94. } else { -98. },
    );
    for (h, r, w, t, k) in [
        (0.021, 0.118, 0.011, 0.007, rim),
        (0.077, 0.175, 0.003, 0.004, rim),
        (0.118, 0.184, 0.003, 0.003, GOLD),
        (0.163, 0.184, 0.004, 0.004, GOLD),
        (0.197, 0.175, 0.003, 0.004, rim),
        (0.267, 0.11, 0.012, 0.006, NOIR),
        (0.274, 0.111, 0.009, 0.009, GOLD),
        (0.281, 0.109, 0.012, 0.006, rim),
    ] {
        b.ring(p + Y * s * h, r * s, w * s, t * s, 40, k);
    }
    wheel(
        b,
        p,
        s,
        &[(0.282, 0.105), (0.289, 0.098), (0.296, 0.082), (0.303, 0.057), (0.307, 0.02)],
        32,
        if red { NAVY } else { JADE },
        -92.,
    );
    b.cone(p + Y * 0.306 * s, 0.035 * s, 0.014 * s, 0.011 * s, 20, rim);
    b.cone(p + Y * 0.316 * s, 0.014 * s, 0.027 * s, 0.019 * s, 20, GRIP);
    b.cone(p + Y * 0.334 * s, 0.027 * s, 0.019 * s, 0.009 * s, 20, GRIP);
    b.drum(p + Y * 0.343 * s, 0.016 * s, 0.005 * s, 18, GOLD);
    let spout = [
        (0.143, 0.103, 0.061),
        (0.176, 0.108, 0.064),
        (0.199, 0.118, 0.061),
        (0.226, 0.136, 0.052),
        (0.243, 0.158, 0.043),
        (0.256, 0.193, 0.034),
        (0.263, 0.224, 0.03),
        (0.277, 0.252, 0.027),
        (0.297, 0.269, 0.027),
        (0.316, 0.28, 0.033),
        (0.326, 0.286, 0.036),
    ];
    reed(b, p, d, s, &spout, 18, c);
    let lip = p + (d * 0.326 + Y * 0.286) * s;
    let axis = (d + Y * 0.597).normalize();
    let u = axis.cross(x);
    b.arc(lip, x, u, 0.032 * s, 0.037 * s, 0.009 * s, 0., PI * 2., 24, rim);
    b.pin(lip, axis * s * 0.0027, 0.031 * s, NOIR);
    for sign in [-1., 1.] {
        let shoulder = p + (sign * x * 0.164 + Y * 0.193) * s;
        b.pin(shoulder, x * s * 0.041 * sign, 0.029 * s, rim);
        b.pin(shoulder + x * 0.0205 * s * sign, x * s * 0.024 * sign, 0.019 * s, NOIR);
    }
    let y = 0.183;
    let handle = |t: f32, rad: f32| (0.194 * t.sin(), y + 0.29 * t.cos(), rad);
    let curve: Vec<_> = (0..=36).map(|j| handle(-1.54 + j as f32 * 3.08 / 36., 0.012)).collect();
    reed(b, p, x, s, &curve, 10, GOLD);
    let grip: Vec<_> = (0..=18).map(|j| handle(-0.581 + j as f32 * 1.162 / 18., 0.019)).collect();
    reed(b, p, x, s, &grip, 10, GRIP);
    for i in 0..17 {
        let angle = -0.562 + i as f32 * 0.07025;
        let at = p + (x * (0.194 * angle.sin()) + Y * (y + 0.29 * angle.cos())) * s;
        let n = (x * (0.29 * angle.sin()) + Y * (0.194 * angle.cos())).normalize();
        b.arc(at, d, n, 0.0171 * s, 0.0201 * s, 0.0041 * s, 0., PI * 2., 12, if i % 4 == 0 { GOLD } else { BRONZE });
    }
}
pub(super) fn cup(b: &mut Builder, p: Vec3, s: f32, dir: Vec3, red: bool) {
    let c = if red { CREAM } else { JADE };
    let f = dir.normalize();
    b.drum(p, 0.043 * s, 0.013 * s, 28, BRONZE);
    wheel(
        b,
        p,
        s,
        &[
            (0.009, 0.039),
            (0.017, 0.04),
            (0.025, 0.051),
            (0.039, 0.064),
            (0.061, 0.076),
            (0.084, 0.081),
            (0.103, 0.082),
            (0.117, 0.084),
            (0.125, 0.087),
        ],
        28,
        c,
        -98.,
    );
    let ear = [
        (0.077, 0.108, 0.008),
        (0.093, 0.113, 0.007),
        (0.109, 0.115, 0.006),
        (0.121, 0.106, 0.008),
        (0.122, 0.092, 0.008),
        (0.115, 0.079, 0.007),
        (0.1, 0.066, 0.006),
        (0.086, 0.059, 0.006),
        (0.072, 0.059, 0.009),
    ];
    reed(b, p, f, s, &ear, 9, c);
    b.ring(p + Y * 0.125 * s, 0.084 * s, 0.007 * s, 0.004 * s, 30, GOLD);
    wheel(b, p, s, &[(0.124, 0.081), (0.113, 0.079), (0.10, 0.077)], 28, CREAM, -92.);
    wheel(b, p, s, &[(0.107, 0.08), (0.105, 0.074), (0.104, 0.001)], 28, TEA, -88.);
    b.ring(p + Y * 0.036 * s, 0.063 * s, 0.004 * s, 0.003 * s, 28, BRONZE);
}
pub(super) fn dish(b: &mut Builder, p: Vec3, s: f32, style: usize) {
    let c = if style == 1 { JADE } else { NAVY };
    b.drum(p, 0.103 * s, 0.009 * s, 28, BRONZE);
    wheel(
        b,
        p,
        s,
        &[
            (0.006, 0.099),
            (0.009, 0.128),
            (0.021, 0.167),
            (0.026, 0.178),
            (0.031, 0.182),
            (0.032, 0.173),
            (0.031, 0.163),
            (0.023, 0.13),
            (0.019, 0.113),
            (0.019, 0.076),
            (0.018, 0.001),
        ],
        36,
        CREAM,
        -92.,
    );
    b.ring(p + Y * 0.031 * s, 0.177 * s, 0.007 * s, 0.004 * s, 36, GOLD);
    for r in [0.119, 0.131, 0.164] {
        b.ring(
            p + Y
                * (if r > 0.15 {
                    0.032
                } else if r > 0.124 {
                    0.024
                } else {
                    0.022
                })
                * s,
            r * s,
            0.003 * s,
            0.0014 * s,
            36,
            BRONZE,
        );
    }
    for j in 0..24 {
        let a = circle(j, 24);
        let u = rad(a);
        let x = Y.cross(u);
        let at = p + Y * s * 0.028 + u * s * 0.148;
        let front = (Y - u * 0.29).normalize();
        let z = (u + Y * 0.29) * s * 0.015;
        let v = x * s * 0.0085;
        b.mapped(&[at - v, at + z, at + v, at - z], front, c, &[[-92., 0.], [-92., 1.], [-91., 1.], [-91., 0.]]);
        b.pin(at + Y * s * 0.002, front * s * 0.0009, s * 0.0027, GOLD);
    }
}
pub(super) fn pear(b: &mut Builder, p: Vec3, s: f32, num: usize) {
    let c = [0xe6b85731, 0xe6da9735, 0xe68b9c44, 0xe6b4b038, 0xe6ca6f36][num % 5];
    let shape = [
        (0., 0.012),
        (0.003, 0.034),
        (0.011, 0.053),
        (0.021, 0.063),
        (0.04, 0.071),
        (0.061, 0.069),
        (0.082, 0.058),
        (0.104, 0.042),
        (0.129, 0.034),
        (0.144, 0.027),
        (0.15, 0.014),
        (0.144, 0.003),
    ];
    wheel(b, p, s, &shape, 15, c, -90.);
    let d = rad(num as f32 * 2.921 + 0.298);
    let x = Y.cross(d);
    let q = p + Y * s * 0.144;
    b.pin(q, (Y + d * 0.617) * s * 0.041, 0.0046 * s, GRIP);
    let stem = q + (Y * 0.021 + d * 0.011) * s;
    let mid = stem + (d * 0.039 + Y * 0.017) * s;
    let tip = stem + (d * 0.099 + Y * 0.002) * s;
    let a = mid + Y * s * 0.004;
    for k in [-1., 1.] {
        let z = mid + x * s * k * 0.019;
        b.poly(&[stem, a, z], Y, if k > 0. { 0x02769b36 } else { 0x02527621 });
        b.poly(&[z, a, tip], Y, if k < 0. { 0x02658831 } else { 0x0284a341 });
    }
    b.beam(stem, a, 0.0018 * s, 0x02bcc36d);
    b.beam(a, tip, 0.0014 * s, 0x02bcc36d);
}
pub(super) fn bowl(b: &mut Builder, p: Vec3, s: f32) {
    b.drum(p, s * 0.117, s * 0.019, 26, BRONZE);
    wheel(
        b,
        p,
        s,
        &[
            (0.018, 0.104),
            (0.027, 0.128),
            (0.048, 0.166),
            (0.071, 0.204),
            (0.093, 0.223),
            (0.12, 0.237),
            (0.137, 0.239),
            (0.148, 0.244),
        ],
        26,
        JADE,
        -98.,
    );
    b.ring(p + Y * s * 0.146, s * 0.241, s * 0.011, s * 0.007, 32, GOLD);
    wheel(b, p, s, &[(0.146, 0.234), (0.125, 0.222), (0.1, 0.187), (0.087, 0.161), (0.084, 0.002)], 28, CREAM, -92.);
    for j in 0..6 {
        pear(b, p + rad(circle(j, 6)) * 0.129 * s + Y * 0.091 * s, s * 0.934, j);
    }
    pear(b, p + Y * s * 0.087, s * 0.79, 5);
    pear(b, p + Y * s * 0.193, s * 0.981, 2);
}

pub(super) fn jar(b: &mut Builder, p: Vec3, r: f32, tone: u32) {
    let c = 0xe6000000 | (tone & 0x00ffffff);
    let variant = ((p.x * 32. + p.z * 197. + p.y * 51.).abs() as i32) % 4;
    let belly = if variant == 1 { 1.14 } else { 0.856 };
    let neck = if variant == 3 { 0.344 } else { 0.46 };
    b.drum(p, 0.561 * r, 0.099 * r, 16, BRONZE);
    wheel(
        b,
        p,
        r,
        &[
            (0.081, 0.519),
            (0.147, 0.67),
            (0.42, 0.841),
            (0.645, 0.959),
            (belly, 1.),
            (1.249, 0.934),
            (1.443, 0.741),
            (1.573, neck + 0.027),
            (1.698, neck),
            (1.837, neck + 0.112),
        ],
        20,
        c,
        if variant == 0 { -98. } else { -92. },
    );
    b.ring(p + Y * r * 1.819, (neck + 0.08) * r, 0.102 * r, 0.079 * r, 20, GOLD);
    b.ring(p + Y * r * 1.719, (neck + 0.008) * r, 0.05 * r, 0.057 * r, 20, BRONZE);
    b.drum(p + Y * r * 1.763, (neck + 0.051) * r, 0.03 * r, 20, NOIR);
    if variant == 2 {
        b.drum(p + Y * r * 1.81, 0.612 * r, 0.103 * r, 20, BRONZE);
        b.cone(p + Y * r * 1.911, r * 0.531, 0.141 * r, 0.127 * r, 20, GRIP);
        b.drum(p + Y * r * 2.037, 0.196 * r, 0.073 * r, 12, GOLD);
    } else if variant == 1 || variant == 3 {
        for k in [-1., 1.] {
            let axis = rad(17.71 * p.z - 23.111 * p.x) * k;
            reed(
                b,
                p,
                axis,
                r,
                &[
                    (neck, 1.614, 0.062),
                    (0.782, 1.721, 0.062),
                    (1.076, 1.691, 0.067),
                    (1.199, 1.543, 0.061),
                    (1.167, 1.337, 0.064),
                    (0.997, 1.181, 0.06),
                    (0.939, 1.171, 0.087),
                ],
                7,
                c,
            );
        }
    }
}
