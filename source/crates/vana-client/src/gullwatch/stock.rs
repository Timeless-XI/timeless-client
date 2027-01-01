//! Crafts specific to the four families who use the old cloth hall.
use super::{atelier::*, mesh::*, town::Id};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const GILT: u32 = 0x03dbad60;
const BRASS: u32 = 0x03b98b56;
const LINEN: u32 = 0x14f5dfb1;
const CORD: u32 = 0x0eae8b5a;
const OX: u32 = 0x0e502f23;
const IRON: u32 = 0x0432373b;

const RED: u32 = 0x14a43c32;
const TEAL: u32 = 0x14397670;
const COL: [u32; 6] = [RED, TEAL, 0x14305070, 0x14ae692c, 0x14624a5d, 0x1485583a];

fn insignia(b: &mut Builder, p: Vec3, f: Vec3, id: Id, c: u32) {
    let x = Y.cross(f);
    let w = 0.349;
    let q = p + f * 0.397 + Y * 0.096;
    // Mortised oak arm and two small lengths of bronze chain.
    b.beam(q - f * 0.415, q + f * 0.491, 0.079, OX);
    b.beam(q - Y * 0.356 - f * 0.399, q + f * 0.089, 0.068, BRASS);
    let v = q + f * 0.341 - Y * 0.467;
    b.beam(q + f * 0.339, v + Y * 0.284, 0.059, IRON);
    b.arc(v + Y * 0.386, x, Y, 0.053, 0.077, 0.021, 0., TAU, 11, BRASS);
    b.arc(v, x, Y, w - 0.033, w + 0.016, 0.116, 0., TAU, 16, OX);
    b.arc(v + f * 0.052, x, Y, w - 0.049, w - 0.011, 0.055, 0., TAU, 16, GILT);
    stamp(b, v, f, id, c);
}
pub(super) fn stamp(b: &mut Builder, v: Vec3, f: Vec3, id: Id, c: u32) {
    let x = Y.cross(f);
    let w = 0.349;
    for i in 0..16 {
        let v1 = |j: usize| {
            let a = circle(j, 16);
            x * a.sin() + Y * a.cos()
        };
        let d = v1(i);
        b.poly(&[v, v + d * w, v + v1(i + 1) * w], f, tint(c, 0.629 + 0.093 * (i % 3) as f32));
        if i % 2 == 1 {
            b.pin(v + d * w * 0.914 + f * 0.077, f * 0.019, 0.017, TRIM);
        }
    }
    // A sheaf, a spool, a hook or the key to the parcel room.
    let g = v + f * 0.052;
    let line =
        |b: &mut Builder, a: f32, d: f32, k: f32, h: f32| b.beam(g + x * a + Y * d, g + x * k + Y * h, 0.027, GILT);
    match id {
        Id::Goods => {
            for j in -1..=1 {
                let s = j as f32;
                let d = (x * s * 0.631 + Y).normalize();
                let axis = (x - Y * s * 0.631).normalize();
                let t = g + d * 0.17 - Y * 0.039;
                b.beam(g - d * 0.179, t, 0.019, GILT);
                for k in [-1., 1.] {
                    for m in 0..3 {
                        let base = t - d * m as f32 * 0.057;
                        b.beam(base, base + d * 0.046 + axis * k * 0.03, 0.033, 0x03f4ce79);
                    }
                }
            }
            line(b, -0.112, -0.061, 0.106, -0.043);
        }
        Id::Mender => {
            for k in [-1., 1.] {
                line(b, -0.161, k * 0.163, 0.161, k * 0.163);
                line(b, 0.109 * k, -0.153, 0.109 * k, 0.164);
            }
            for i in 0..5 {
                line(b, -0.109, -0.143 + 0.052 * i as f32, 0.103, -0.077 + 0.052 * i as f32);
            }
            line(b, -0.187, -0.186, 0.201, 0.188);
        }
        Id::Mog => {
            b.arc(g + Y * 0.127 + x * 0.084, x, Y, 0.061, 0.096, 0.033, 0., TAU, 12, GILT);
            line(b, 0.033, 0.063, -0.157, -0.183);
            for k in [-0.13, -0.087] {
                line(b, k, k * 1.37 + 0.042, k + 0.076, k * 1.37 - 0.026);
            }
        }
        _ => {
            b.arc(g + x * 0.128 + Y * 0.189, x, Y, 0.032, 0.056, 0.039, 0., TAU, 12, GILT);
            line(b, 0.128, 0.153, 0.128, -0.061);
            b.arc(g - Y * 0.061, x, Y, 0.111, 0.144, 0.043, PI * 0.5, PI, 15, GILT);
            line(b, -0.128, -0.062, -0.127, 0.069);
            line(b, -0.126, 0.069, -0.076, 0.006);
        }
    }
}
fn receipts(b: &mut Builder, p: Vec3, f: Vec3) {
    let x = Y.cross(f);
    let a = f.x.atan2(f.z);
    // Brass pigeonhole pulls. A ticket escapes the third one.
    let mut rng = Rng(183944);
    for i in 0..3 {
        for j in 0..7 {
            let pos = p + x * (j as f32 - 3.) * 4.26 / 7. + Y * ([0.51, 1.28, 2.08][i] + 0.239) - f * 0.851;
            b.box_axes(pos + Y * 0.103, x * 0.104, Y * 0.022, f * 0.083, BRASS);
            b.box_axes(pos - Y * 0.083, x * 0.031, Y * 0.039, f * 0.017, TRIM);
            b.arc(pos + f * 0.043 - Y * 0.127, x, Y, 0.046, 0.061, 0.021, 0., TAU, 9, TRIM);
            for k in 0..3 {
                let u = pos + f * 0.038 + Y * (k as f32 - 1.) * 0.011;
                b.box_axes(u, x * rng.range(0.031, 0.072), Y * 0.002, f * 0.003, OX);
            }
            if (i + j * 2) % 5 == 0 {
                b.envelope(pos + Y * 0.191 - f * 0.116, rad(a + rng.range(-0.183, 0.179)), 0.76, 0x02c9bb97);
            }
        }
    }
    let v = p + f * 0.836 + Y * 1.013;
    b.folio(v + Y * 0.091, a * 1.052, 0.957);
    b.envelope(v - x * 0.514, rad(a + 0.12), 0.931, 0x02efdbb8);
    // Ledger ends and a bronze notary seal.
    b.stylus(v + x * 0.471 - f * 0.133, a + 0.77);
    b.drum(v + x * 0.478 + f * 0.116, 0.077, 0.047, 10, 0x028c392c);
    b.drum(v + x * 0.478 + f * 0.116 + Y * 0.043, 0.031, 0.131, 9, BRASS);
    b.drum(v + x * 0.478 + f * 0.116 + Y * 0.174, 0.061, 0.032, 9, TRIM);
    let head = p - f * 1.121 + Y * 2.831;
    b.box_axes(head, x * 2.423, Y * 0.137, f * 0.116, OX);
    b.panel(head + f * 0.119, x * 2.404, Y * 0.091, BRAID, 11., 1.);
    for k in [-1., 1.] {
        let side = p + x * k * 2.283 - f * 1.107;
        b.box_axes(side + Y * 1.451, x * 0.086, Y * 1.461, f * 0.201, OX);
        b.beam(side + Y * 2.144, head + x * k * 1.648, 0.109, WOOD);
        let q = p + x * k * 2.081 + f * 1.151 + Y * 0.476;
        b.panel(q + f * 0.046, x * 0.137, Y * 0.201, INLAY, 1., 1.);
        let eave = p + x * k * 2.397 + Y * 3.532 + f * 1.788;
        b.hanging_ivy(eave + f * 0.112, f, 0.794, if k > 0. { 1.523 } else { 1.91 }, &mut rng);
    }
    let edge = p + f * 1.177;
    for j in 0..5 {
        let face = edge + x * (j as f32 - 2.) * 0.774 + Y * 0.478;
        b.box_axes(face, x * 0.347, Y * 0.278, f * 0.029, OX);
        b.box_axes(face + f * 0.031, x * 0.313, Y * 0.243, f * 0.009, WOOD);
        b.panel(face + f * 0.043, x * 0.198, Y * 0.199, if j == 2 { ROSACE } else { MARQUETRY }, 1., 1.);
        for k in [-1., 1.] {
            for t in [-1., 1.] {
                b.pin(face + f * 0.036 + x * k * 0.268 + Y * t * 0.184, f * 0.027, 0.029, TRIM);
            }
        }
    }
}

fn reel(b: &mut Builder, p: Vec3, r: f32, h: f32, dye: u32) {
    for y in [0., h - 0.031] {
        b.drum(p + Y * y, r, 0.031, 11, WOOD);
        b.ring(p + Y * (y + 0.017), r * 0.98, 0.018, 0.009, 11, BRASS);
    }
    b.drum(p + Y * 0.022, r * 0.829, h - 0.044, 11, dye);
    for i in 0..6 {
        let z = p + Y * (0.029 + (h - 0.069) * i as f32 * 0.2);
        b.ring(z, r * 0.839, 0.011, 0.008, 11, tint(dye, 0.746));
    }
    b.drum(p + Y * h, r * 0.323, 0.033, 8, OX);
}

fn detail(b: &mut Builder, p: Vec3, f: Vec3, id: Id) {
    if id == Id::Exchange {
        receipts(b, p, f);
        return;
    }
    let x = Y.cross(f);
    let a = f.x.atan2(f.z);
    let mat = match id {
        Id::Mender => RED,
        Id::Goods => COL[3],
        Id::Tools => TEAL,
        _ => COL[2],
    };
    insignia(b, p + f * 1.333 + x * 1.563 + Y * 2.663, f, id, mat);
    let hex = ROSEWOOD;
    let mut rng = Rng(817925 + (p.x.abs() * 471.) as u32);
    for k in [-1., 1.] {
        let post = p + x * 1.563 * k + f * 1.33;
        let sin = x * k;
        b.beam(post + Y * 2.161, post + Y * 2.697 - sin * 0.469, 0.086, hex);
        let tip = post + Y * 2.673;
        b.pin(tip + f * 0.091, f * 0.064, 0.067, TRIM);
        let side = p + x * 1.586 * k;
        b.box_axes(side + Y * 2.35, x * 0.039, Y * 0.058, f * 1.218, OX);
        b.beam(side + Y * 2.33 - f * 1.061, side + Y * 3.441, 0.047, TRIM);
        b.beam(side + Y * 2.33 + f * 1.232, side + Y * 3.441, 0.051, TRIM);
        for i in 0..4 {
            let pos = side + f * (i as f32 - 1.5) * 0.419 + Y * 2.343;
            let l = rng.range(0.157, 0.448);
            let at = pos - Y * l;
            b.beam(pos, at, 0.012, CORD);
            if id == Id::Mender || id == Id::Tools {
                reel(b, at - Y * 0.261, 0.104, 0.261, if id == Id::Mender { COL[(i + 3) % 6] } else { CORD });
            } else if id == Id::Goods {
                // Hanging bunches of marjoram.
                for j in 0..5 {
                    let d = rad(circle(j, 5));
                    let h = rng.range(0.253, 0.426);
                    b.spray(
                        at,
                        d * 0.068,
                        d * 0.121 - Y * h,
                        (d - Y).normalize(),
                        if i % 2 == 0 { 0x087a843e } else { 0x08828556 },
                    );
                }
                b.drum(at - Y * 0.029, 0.061, 0.044, 7, BRASS);
            } else {
                b.drum(at, 0.046, 0.054, 6, TRIM);
                let q = at - Y * 0.076;
                b.arc(q, x, Y, 0.067, 0.094, 0.023, 0., TAU, 9, BRASS);
                b.beam(q - Y * 0.071, q - Y * 0.299, 0.029, TRIM);
                b.box_axes(q - Y * 0.241 + x * 0.027, x * 0.052, Y * 0.043, f * 0.02, TRIM);
            }
        }
        let q = post + f * 0.086 - sin * 0.054;
        for j in 0..4 {
            b.ring(q - f * 0.086 + Y * (0.319 + 0.041 * j as f32), 0.121, 0.022, 0.032, 10, CORD);
        }
        let rear = p + sin * 1.456 - f * 0.933;
        b.beam(rear, rear + Y * 2.315, 0.079, OX);
        for y in [0.534, 1.263, 2.084] {
            let rail = rear + Y * y + f * 0.083;
            b.beam(rail, rail - sin * 1.431, 0.044, TRIM);
        }
    }
    // Tie a repair around the counter. Hand-painted border below the rail.
    let sill = p + f * 1.223;
    if id != Id::Mender {
        let cloth = match id {
            Id::Goods => CANOPY,
            Id::Tools => BRAID,
            _ => INLAY,
        };
        for j in 0..4 {
            let q = sill + x * ((j as f32 - 1.5) * 0.662) + Y * 0.439;
            b.box_axes(q - f * 0.022, x * 0.317, Y * 0.257, f * 0.017, OX);
            b.box_axes(q, x * 0.283, Y * 0.218, f * 0.023, tint(mat, 0.731));
            b.panel(q + Y * 0.108 + f * 0.025, x * 0.268, Y * 0.079, cloth, 3., 1.);
            b.panel(
                q + Y * 0.004 + f * 0.026,
                x * 0.269,
                Y * 0.027,
                if id == Id::Goods { INLAY } else { CANOPY },
                4.,
                1.,
            );
            for side in [-1., 1.] {
                b.pin(q + x * 0.231 * side - Y * 0.113 + f * 0.021, f * 0.043, 0.027, TRIM);
            }
            b.box_axes(q - Y * 0.116 + f * 0.019, x * 0.126, Y * 0.049, f * 0.021, BRASS);
            b.box_axes(q - Y * 0.116 + f * 0.037, x * 0.093, Y * 0.029, f * 0.013, 0x02d1b988);
        }
    }
    let edge = p + Y * 1.017 + f * 0.831;
    match id {
        Id::Mender => {
            for j in 0..6 {
                let v = edge + x * 1.313 + f * rng.range(-0.038, 0.077) + Y * (j as f32 * 0.074);
                b.bx(v, glam::vec3(0.284, 0.068, 0.419), a + rng.range(-0.188, 0.166), COL[(j + 3) % 6]);
            }
            for j in 0..3 {
                reel(b, edge - x * 1.322 + f * (j as f32 - 1.) * 0.204, 0.104, rng.range(0.226, 0.376), COL[j]);
            }
            // One finished bolt of woven silk to each end of the counter.
            for s in [-1., 1.] {
                let q = p + x * s * 1.566 + Y * 0.219 + f * 1.446;
                for j in 0..3 {
                    let at = q + x * s * 0.197 + f * (j as f32 - 1.) * 0.327;
                    let h = rng.range(0.83, 1.301);
                    b.drum(at - Y * 0.212, 0.141, h, 9, COL[1 + j]);
                    b.frieze(at + Y * (h - 0.336), 0.144, 0.166, 9, if s > 0. { BRAID } else { CANOPY }, 4.);
                    b.drum(at + Y * (h - 0.212), 0.071, 0.076, 9, TRIM);
                }
                b.block(q + x * s * 0.197 - Y * 0.341, 0.377, 1.369);
            }
        }
        Id::Tools => {
            let z = edge - x * 0.746 + f * 0.081 + Y * 0.423;
            b.box_axes(z, x * 0.407, Y * 0.025, f * 0.019, TRIM);
            for k in [-1., 1.] {
                let q = z + x * k * 0.384;
                b.beam(q, q - Y * 0.442, 0.033, OX);
                b.pin(q, f * 0.051, 0.032, GILT);
            }
            for j in 0..4 {
                let t = p + x * 1.11 + f * 0.551;
                let end = t + Y * 2.467 + x * (j as f32 * 0.14 - 0.07);
                let tip = end + f * 0.121 - Y * (0.53 + 0.116 * j as f32);
                b.beam(end, tip, 0.007, LINEN);
                b.drum(tip, 0.033, 0.076, 8, RED);
                b.cone(tip, 0.032, 0.007, -0.066, 8, LINEN);
            }
        }
        Id::Goods => {
            b.breakfast(edge - x * 1.376, 0.691);
            let q = p + x * 1.902 + f * 1.081;
            b.herbpot(q, 0.264, 0, &mut rng);
            b.block(q, 0.219, 0.766);
        }
        _ => {
            for j in 0..4 {
                b.envelope(
                    edge - x * 0.539 + Y * (j as f32 * 0.027) + f * 0.169,
                    rad(a + rng.range(-0.191, 0.227)),
                    0.761,
                    0x02dabe91,
                );
            }
        }
    }
}
const ROSEWOOD: u32 = 0x0e763e2e;
pub fn build(b: &mut Builder) {
    for pt in super::town::points() {
        if let Some((a, ..)) = pt.person {
            if matches!(pt.id, Id::Goods | Id::Mender | Id::Mog | Id::Exchange | Id::Tools) {
                detail(b, pt.p, rad(a), pt.id);
            }
        }
    }
}
