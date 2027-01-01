//! The last green shelves past Lampturn Quay. Keep each tree and boulder
//! rooted in a real point on the escarpment, even on the lowest cloud strands.
//! No navigation here, but the courier passes quite close to the west wall.
use super::mesh::*;
use glam::Vec3;
const Y: Vec3 = Vec3::Y;
const SALT: u32 = 0x0c716a69;
const SPITE: u32 = 0x0c484849;
const SAGE: u32 = 0x086b944f;
const PINE: u32 = 0x0836604c;
const OLD_GOLD: u32 = 0x03b89964;

fn leafage(b: &mut Builder, p: Vec3, w: f32, h: f32, c: u32, r: &mut Rng) {
    let span = w * r.range(0.661, 1.176);
    let d = rad(r.angle());
    let u = Y.cross(d);
    let pole = p + Y * (h * 0.704);
    let mut points = [Vec3::ZERO; 7];
    for (j, o) in points.iter_mut().enumerate() {
        let a = circle(j, 7);
        let radius = d * w * a.cos() + u * span * a.sin();
        *o = p + radius * r.range(0.51, 0.807) + Y * h * r.range(0.078, 0.397);
    }
    for j in 0..7 {
        let a = points[j];
        let z = points[(j + 1) % 7];
        let n = (a.lerp(z, 0.5) - p).normalize_or(Y);
        let color = tint(c, r.range(0.782, 1.139));
        b.mapped(&[pole, a, z], (n + Y).normalize_or(Y), color, &[[0.5, 36.], [0., 37.], [1., 37.]]);
        let foot = p - Y * h * 0.132;
        b.mapped(
            &[foot, z, a],
            (n - Y * 0.504).normalize_or(-Y),
            tint(color, 0.673),
            &[[0.5, 36.], [0., 37.], [1., 37.]],
        );
        for k in 0..3 {
            let main = a.lerp(z, (k as f32 + 0.1) * 0.335);
            let spread = (z - a).normalize_or(u) * w * r.range(0.171, 0.416);
            let growth = n * w * r.range(0.139, 0.513) + Y * h * r.range(-0.453, 0.933);
            b.spray(
                main - n * w * 0.143,
                spread,
                growth,
                (n + Y * 1.16).normalize_or(Y),
                tint(color, r.range(0.797, 1.251)),
            );
        }
    }
}

pub(super) fn lone(b: &mut Builder, p: Vec3, w: f32, pink: bool) {
    let mut rng = Rng((p.x * 55773.07 + p.z * 41217.59).abs() as u32 | 1);
    let stock = p + Y * w * 0.189 + rad(rng.angle()) * w * 0.031;
    let end = stock + Y * w * 0.181 + rad(rng.angle()) * w * 0.044;
    b.beam(p - Y * w * 0.082, stock, w * 0.058, 0x0e38231c);
    b.beam(stock, end, w * 0.036, 0x0e43312b);
    for i in 0..9 {
        let t = i as f32 / 9.;
        let axis = rad(i as f32 * 2.271);
        let tip = stock + Y * w * (0.091 + t * 0.167) + axis * w * rng.range(0.091, 0.21) * (1. - 0.634 * t);
        let elbow = stock.lerp(tip, 0.618) - Y * w * 0.039;
        b.beam(stock, elbow, 0.019 * w, 0x0e3e2e28);
        b.beam(elbow, tip, 0.011 * w, 0x0e48332b);
        let color = if pink {
            0x13edb39b
        } else if t < 0.44 {
            PINE
        } else {
            SAGE
        };
        leafage(
            b,
            tip,
            rng.range(0.133, 0.196) * w,
            w * rng.range(0.147, 0.211),
            tint(color, 0.871 + 0.277 * t),
            &mut rng,
        );
    }
}

pub(super) fn shelf(b: &mut Builder, p: Vec3, size: Vec3, rings: &[[Vec3; 9]; 5]) {
    let w = (0.5 * (size.x + size.z)).clamp(1.4, 19.);
    let mut rng = Rng((p.x * 215881.07 + p.z * 15673.19 + p.y * 3546.5).abs() as u32 | 1);
    let far = p.with_y(0.).length() > 79.;
    let facing = (-p).with_y(0.).normalize_or(Vec3::Z);
    let count = if far { 4 } else { 2 };
    let first = (rng.next() * 9.) as usize;
    for k in 0..count {
        let j = (first + k * 2) % 9;
        let side = (j + 1) % 9;
        let s = rings[3][j];
        let d = (s - p).with_y(0.).normalize_or(Vec3::Z);
        if far && d.dot(facing) < -0.614 {
            continue;
        }
        let across = Y.cross(d);
        let lip = rings[4][j].lerp(rings[4][side], 0.366);
        let lower = s.lerp(rings[3][side], 0.36);
        let brow = lower.lerp(lip, rng.range(0.211, 0.719));
        let drop = (w * rng.range(0.213, 0.739)).min(size.y * 0.717);
        let h = w * rng.range(0.129, 0.27);
        let axis = brow + Y * h * 0.14;
        b.split_rock(axis, axis + d * h * 0.734 - Y * drop, d, h * 0.817, tint(SALT, rng.range(0.56, 1.24)));
        for i in 0..3 {
            let shoulder = axis + across * (i as f32 - 1.) * h * 0.63;
            let top = shoulder + Y * h * rng.range(0.14, 0.411);
            let toe = shoulder + d * h * 0.811 - Y * drop * rng.range(0.417, 1.34);
            let color = if i == 0 { SPITE } else { SALT };
            b.beam(top, toe, h * rng.range(0.313, 0.612), tint(color, rng.range(0.61, 1.14)));
            if i != 0 {
                leafage(
                    b,
                    top,
                    h * rng.range(0.57, 1.23),
                    h * rng.range(0.391, 0.891),
                    if i == 2 { PINE } else { SAGE },
                    &mut rng,
                );
            }
        }
        let grow = brow + d * h * 0.694 + Y * h * 0.21;
        for i in 0..4 {
            let span = across * h * rng.range(0.091, 0.182);
            let mut tip = grow + across * (i as f32 - 1.5) * h * 0.258;
            let len = drop * rng.range(0.084, 0.397) + h * 0.27;
            for j in 0..4 {
                let down =
                    -Y * len * 0.533 + across * h * rng.range(-0.113, 0.094) + d * len * (0.268 - 0.062 * j as f32);
                let n = (d + Y * 0.347).normalize();
                b.spray(tip, span * (1.31 - 0.219 * j as f32), down, n, tint(SAGE, rng.range(0.674, 1.133)));
                tip += down * 0.673;
            }
        }
    }
    if far && rng.next() < 0.429 && size.y > 4.5 {
        let center = p + Y * size.y;
        for i in 0..3 {
            let offset = rng.range(0.31, 0.776);
            let q = center.lerp(rings[4][(first + i * 3) % 9], offset);
            let h = w * rng.range(0.172, 0.63);
            if h < 0.881 {
                continue;
            }
            let lean = rad(rng.angle()) * h * rng.range(0.052, 0.256);
            let top = q + Y * h + lean;
            b.beam(q - Y * h * 0.237, top, h * 0.107, 0x0e563521);
            for j in 0..5 {
                let height = j as f32 / 4.;
                let trunk = q.lerp(top, 0.332 + height * 0.674);
                let r = h * (0.349 - height * 0.219);
                let leaf = if j < 3 { PINE } else { 0x08598549 };
                leafage(b, trunk, r, h * 0.389, leaf, &mut rng);
            }
        }
    }
}

// Turned imposts and remnants of metal strapping on the aqueduct. A few
// small ash trees have rooted in the channel. They shade the old sluices.
pub(super) fn pier(b: &mut Builder, p: Vec3, f: Vec3, x: Vec3, s: f32, j: usize) {
    let mut rng = Rng((p.z * 7481.07 + p.x * 8551.73).abs() as u32 | 1);
    for k in [-1., 1.] {
        let a = p + f * s * 0.126 * k;
        b.box_axes(a - Y * 0.32 * s, x * 0.042 * s, Y * 0.307 * s, f * 0.016 * s, 0x046b7777);
        b.box_axes(a - Y * 0.319 * s + f * s * k * 0.012, x * 0.028 * s, Y * 0.301 * s, f * 0.01 * s, 0x018f8778);
        for y in [0.291, 0.498, 0.579] {
            b.box_axes(a - Y * s * y, x * 0.046 * s, Y * 0.009 * s, f * s * 0.029, 0x03797151);
        }
    }
    for (h, w, c) in [
        (0.019, 0.083, 0x04556168),
        (0.059, 0.078, OLD_GOLD),
        (0.069, 0.071, 0x01867a65),
        (0.13, 0.067, 0x045b6976),
        (0.157, 0.061, OLD_GOLD),
        (0.209, 0.073, 0x04556466),
    ] {
        b.box_axes(p - Y * s * h, x * s * w, Y * s * 0.016, f * 0.164 * s, c);
    }
    if j == 1 || j == 6 || j == 0 {
        for _ in 0..7 {
            let q = p + x * s * rng.range(-0.059, 0.033) + f * s * rng.range(-0.119, 0.138);
            b.box_axes(q + Y * 0.419, x * rng.range(0.337, 0.649), Y * rng.range(0.41, 1.86), f * 0.924, 0x017a7370);
        }
    }
    if j == 3 || j == 5 {
        lone(b, p + Y * s * 0.068, s * 0.429, j == 5);
    }
    let a = p + Y * 0.047 * s;
    for k in -1..=1 {
        let q = a + f * s * 0.159 + x * s * k as f32 * 0.061;
        leafage(b, q, 0.068 * s, 0.063 * s, SAGE, &mut rng);
    }
}
