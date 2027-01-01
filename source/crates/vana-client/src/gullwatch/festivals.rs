//! A pair of social spaces. The moving parts are scenery, visible on the
//! walk down from the market and from the mail cutter as well as in play.
use super::{
    atelier::*,
    islands::{COURT, POND},
    mesh::*,
    ornament::*,
};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
pub const BELL: Vec3 = vec3(-52.04, 4.89, -26.);
pub const LILY: Vec3 = vec3(49.85, 1.181, -26.);
pub const CAST: Vec3 = vec3(44.72, 1.205, -26.);
pub const ARC: [(f32, f32); 3] = [(0.45, 0.4), (1.92, 0.324), (4.52, 0.256)];
pub const REEDS: [(f32, f32); 3] = [(-0.76, -2.55), (2.82, 0.57), (-1.17, 2.37)];
pub fn build(b: &mut Builder, rng: &mut Rng) {
    sunfall(b, rng);
    reach(b, rng);
}
fn sunfall(b: &mut Builder, rng: &mut Rng) {
    let p = COURT;
    let hall = p - X * 2.69;
    super::carillon::build(b, hall);
    // The performers' side is a half-rotunda, its open side faces east.
    b.drum(hall, 6.47, 0.026, 48, SLATE);
    b.border(hall + Y * 0.029, 5.84, 0.51, 72, BRAID, 48.);
    b.drum(hall + Y * 0.025, 5.81, 0.014, 48, 0x0eaa7345);
    for j in 0..4 {
        let r = 2.32 + j as f32 * 0.134;
        b.ring(hall + Y * 0.048, r, 0.064, 0.012, 72, if j % 2 == 0 { SLATE } else { HONEY });
    }
    b.border(hall + Y * 0.05, 2.79, 0.29, 72, CANOPY, 32.);
    b.framed_rug(p + vec3(4.26, 0.061, 0.), X, 3.32, 5.7, true);
    for i in 0..12 {
        // Leave a single vaulted entrance spanning the three eastern bays.
        if i == 2 || i == 3 { continue; }
        let a = circle(i, 12) + PI / 12.;
        let d = rad(a);
        let x = Y.cross(d);
        let q = hall + d * 5.48;
        let e = hall + rad(a + if i == 1 { PI / 2. } else { PI / 6. }) * 5.48;
        b.column(q, 0.268, 5.91);
        b.frieze(q + Y * 0.59, 0.28, 0.71, 12, CANOPY, 4.);
        b.frieze(q + Y * 5.03, 0.276, 0.26, 12, BRAID, 6.);
        let span = (e - q).normalize();
        let top = (q + e) * 0.5 + Y * 4.07;
        b.arcade(top, span, q.distance(e) * 0.505, 1.69, 0.379, MARL);
        if i == 1 {
            b.beam(q + Y * 5.68, e + Y * 5.68, 0.17, TRIM);
            let peak = hall + X * 5.52 + Y * 5.92;
            for foot in [q, e] {
                b.beam(foot + Y * 5.92, peak, 0.312, OAK);
            }
        } else if i != 11 {
            b.pendant(top + Y * 1.46, 0.37 + 0.32 * (i % 2) as f32, 0.86, if i % 3 == 1 { CYAN } else { LIGHT });
        }
        if d.x < -0.2 {
            let gate = rad(a + PI / 12.);
            if gate.x < -0.1 {
                let panel = hall + gate * 5.323;
                b.grille(panel + Y * 2.12, span * 1.38, Y * 1.92, false);
                b.wall(panel, 2.9, 0.175, 4.05, (a + PI / 12.).rem_euclid(TAU));
                b.box_axes(panel + Y * 0.22, span * 1.41, Y * 0.22, gate * 0.11, MARL);
                b.box_axes(panel + Y * 0.45, span * 1.46, Y * 0.057, gate * 0.22, TRIM);
            }
        }
        if i % 3 == 2 && i != 2 {
            b.pennant(q + d * 0.326 + Y * 4.46, a, 0x148d473a, 0.93);
        }
        b.beam(q + Y * 5.92, e + Y * 5.92, 0.337, OAK);
        b.beam(q + Y * 5.92 - x * 0.17, q + d * 1.12 + Y * 6.29, 0.237, HONEY);
    }
    b.tiled_roof(hall + Y * 6.32, 6.59, 3.42, 24, VERMILION, true);
    b.drum(hall + Y * 9.63, 1.13, 1.02, 12, OAK);
    b.frieze(hall + Y * 9.76, 1.141, 0.793, 12, CASEMENT, 12.);
    b.tiled_roof(hall + Y * 10.65, 1.53, 1.57, 12, JADE, false);
    // A star calendar hung on the end wall. In daylight the dial casts
    // reflections on the varnish. A separate pointer runs over its face.
    let q = BELL;
    b.wall(q - Y * 2.89, 5.16, 0.52, 5.39, PI / 2.);
    let axis = |i: f32| Z * i.sin() + Y * i.cos();
    for k in [-1., 1.] {
        let leg = q + Z * 1.82 * k;
        b.beam(leg - X * 0.27 - Y * 2.85, leg - X * 0.27 + Y * 1.44, 0.32, OAK);
        b.beam(leg - X * 0.16 - Y * 2.79, leg - X * 0.12 - Y * 0.91, 0.22, TRIM);
        b.bx(leg - Y * 2.689, vec3(1.02, 0.411, 0.73), 0., MARL);
        b.pendant(q + Z * 2.086 * k + Y * 3.046, 0.32, 1.03, LIGHT);
        // The north seat follows the visitor's mark and heading at C-11.
        let (seat, face) = if k > 0. {
            (vec3(-40.14, p.y, -20.476), PI * 0.5 + TAU * 105. / 256.)
        } else {
            (p + vec3(5.63, 0., -6.33), -0.734)
        };
        let across = Y.cross(rad(face));
        b.bench(seat, face);
        b.planter(seat + across * 2.47 + rad(face) * 0.33, 0.87, false, false, rng);
        b.lamp(seat - across * 1.97, 0.86, true);
    }
    b.panel(q - X * 0.095, Z * 2.42, Y * 2.42, ROSACE, 1., 1.);
    for (r, w, c) in [
        (0.47, 0.06, HONEY),
        (0.73, 0.039, GLOW),
        (1.09, 0.071, TRIM),
        (1.29, 0.081, SLATE),
        (1.58, 0.071, TRIM),
        (1.74, 0.122, SLATE),
        (2., 0.064, TRIM),
        (2.19, 0.139, LAPIS),
        (2.334, 0.108, HONEY),
        (2.44, 0.035, SLATE),
    ] {
        b.arc(q + X * 0.009, Z, Y, r, r + w, 0.184, 0., TAU, 72, c);
    }
    for j in 0..72 {
        let a = circle(j, 72);
        let d = axis(a);
        let tangent = axis(a + PI * 0.5);
        let m = q + X * 0.108 + d * 2.146;
        b.box_axes(m, tangent * 0.014, d * if j % 6 == 0 { 0.146 } else { 0.051 }, X * 0.033, TRIM);
        if j % 6 == 0 {
            b.arc(q + X * 0.12 + d * 1.438, Z, Y, 0.195, 0.216, 0.096, 0., TAU, 12, HONEY);
            b.crystal(q + X * 0.136 + d * 1.443 - Y * 0.123, 0.091, 0.25, CYAN);
            let e = q + X * 0.095 + d * 2.422;
            b.poly(&[e - tangent * 0.136, e + d * 0.203, e + tangent * 0.136], X, HONEY);
        }
    }
    for (i, &(angle, width)) in ARC.iter().enumerate() {
        b.arc(q + X * 0.175, Z, Y, 1.791, 2.06, 0.082, angle - width, 2. * width, 19, HONEY);
        b.arc(
            q + X * 0.226,
            Z,
            Y,
            1.84,
            2.019,
            0.031,
            angle - width + 0.012,
            2. * width - 0.024,
            19,
            [LIGHT, COLD, FLAME][i],
        );
        let face = q + X * 0.203 + axis(angle) * 2.209;
        b.crystal(face - Y * 0.161, 0.093, 0.32, FLAME);
    }
    for j in 0..16 {
        let d = axis(circle(j, 16));
        let s = Y * d.z - Z * d.y;
        let q = q + X * 0.115;
        b.poly(
            &[q + d * 0.18 - s * 0.081, q + d * (if j % 2 == 0 { 1.06 } else { 0.70 }), q + d * 0.18 + s * 0.081],
            X,
            HONEY,
        );
    }
    let hand = q + X * 0.309;
    b.box_axes(hand + Y * 0.676, Z * 0.04, Y * 1.133, X * 0.041, 0xf0fdedce);
    b.poly(&[hand + Y * 1.51 - Z * 0.113, hand + Y * 2.18, hand + Y * 1.51 + Z * 0.113], X, 0xf0fffde6);
    b.arc(hand + X * 0.03, Z, Y, 0.01, 0.232, 0.1, 0., TAU, 24, TRIM);
    b.walk.lamps.push((q + X * 0.58, 4.11));
    b.panel(q + X * 0.106 - Y * 2.569, Z * 1.41, Y * 0.134, BRAID, 6., 1.);
    b.planter(p + vec3(1.9, 0., -8.27), 1.53, true, true, rng);
    b.planter(p + vec3(3.96, 0., -4.29), 0.83, true, false, rng);
    b.planter(p + vec3(-5.61, 0., 6.41), 1.33, true, false, rng);
}
fn reach(b: &mut Builder, rng: &mut Rng) {
    let p = POND;
    let q = LILY;
    b.crystal(CAST - 0.14 * Y, 0.108, 0.273, 0xfafff6db);
    b.block(q - Y * 0.18, 5.51, 0.42);
    b.drum(q - Y * 0.21, 5.59, 0.192, 72, SLATE);
    b.drum(q - Y * 0.057, 5.385, 0.057, 72, 0xf124858d);
    b.ring(q - Y * 0.013, 5.491, 0.371, 0.231, 72, MARL);
    b.border(q + Y * 0.107, 5.409, 0.209, 72, BRAID, 64.);
    // Leave a grassy bank between the bridge and casting stone. Preserve
    // the garden seed after removing the twenty weathered planks.
    for _ in 0..20 { rng.next(); }
    // Lilies, blossoms and curled leaves on the quieter side of the pool.
    for j in 0..72 {
        let a = circle(j, 50);
        let d = rad(a);
        let r = rng.range(4.2, 5.06);
        let o = q + d * r;
        if o.x < q.x - 2.35 && (o.z - q.z).abs() < 2.86 {
            continue;
        }
        let s = rng.range(0.179, 0.454);
        b.panel(o + Y * (0.012 + 0.004 * (j % 4) as f32), d * s, d.cross(Y) * s, tint(paint(17), 1.0), 1., 1.);
        if j % 4 == 1 {
            for k in 0..5 {
                let d = rad(circle(k, 5) + a);
                let across = Y.cross(d);
                let root = o + Y * 0.032;
                let bud = root + d * s * 0.291 + Y * s * 0.672;
                let tuck = root + d * s * 0.371 + Y * s * 0.295;
                for side in [-1., 1.] {
                    let rim = root + d * s * 0.201 + across * side * s * 0.19 + Y * s * 0.31;
                    b.poly(&[root, rim, tuck], (d + Y * 0.261).normalize(), 0x13bd6798);
                    b.poly(&[tuck, rim, bud], (Y - d).normalize(), 0x13f5a1ce);
                }
            }
            for k in 0..8 {
                let d = rad(circle(k, 8) + a);
                let side = Y.cross(d);
                let petal = o + Y * 0.044;
                let tip = petal + d * s * 0.68 + Y * (s * 0.341);
                let fold = petal + d * s * 0.51 + Y * s * 0.109;
                for l in [-1., 1.] {
                    b.poly(&[petal, fold + side * l * s * 0.192, tip], (Y - d).normalize(), 0x13eeb6d2);
                }
            }
            b.crystal(o + Y * 0.11, 0.037, 0.114, FLAME);
        }
    }
    for (i, &(x, z)) in REEDS.iter().enumerate() {
        let h = q + vec3(x, 0.061, z);
        super::stills::reed(b, h, i);
    }
    super::hills::bank(b, q, rng);
    for k in [-1., 1.] {
        b.tree(p + vec3(4.9, 0., k * 6.98), 1.37, k < 0., rng);
        // The north bridge runs diagonally into this grove. Keep its approach open
        // on both sides of the centre line without moving the southern shelter.
        let north = k > 0.;
        let tree = if north { vec3(-5.92, 0., 6.04) } else { vec3(-6.42, 0., -6.24) };
        b.tree(p + tree, 0.968, false, rng);
        if north { b.lamp(p + vec3(-5.37, 0., 4.249), 0.92, true); }
        let seat = if north { vec3(1.13, 0., 7.79) } else { vec3(0.78, 0., -8.78) };
        b.bench(p + seat, if north { PI } else { 0. });
    }
    // Keep the southern seat outdoors. A single lantern marks the path
    // without the six posts, hanging lights and roof over the walking loop.
    b.lamp(p + vec3(-1.36, 0., -8.55), 0.76, true);
    for j in 0..104 {
        let d = rad(rng.angle());
        let o = p + d * rng.range(6.6, 10.07);
        if (o.x - p.x < -2.1 && o.z > p.z - 6.) || o.z > p.z + 7. {
            continue;
        }
        b.tuft(o, rng.range(0.47, 1.01), LEAF, rng);
        if j % 3 != 0 {
            b.flower(o, 1.06, 0x13f9ecc6, rng);
        }
    }
}
