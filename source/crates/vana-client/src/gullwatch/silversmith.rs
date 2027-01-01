//! Fine work on the two graduated silver bezels. Uses exactly the three
//! original bar heights. The scrolls turn inwards, away from the profile.
use super::{
    everglass::{CENTRE, UNIT},
    mesh::*,
};
use glam::Vec3;
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const WHITE: u32 = 0xf3d3dfec;
const NICKEL: u32 = 0xf388a2b9;
const BLACK: u32 = 0x04212f45;
const GOLD: u32 = 0x03eac282;
const GILT: u32 = 0x03c9914b;
const LAPIS: u32 = 0x04143459;

fn turned(b: &mut Builder, p: Vec3, r: f32, y: f32, lift: f32, profile: &[(f32, f32, u32)]) {
    for pair in profile.windows(2) {
        let (a, h, _) = pair[0];
        let (z, k, material) = pair[1];
        let l = (k - h) * lift;
        for j in 0..144 {
            let x = rad(circle(j, 144));
            let d = rad(circle(j + 1, 144));
            let normal = ((x + d).normalize() * l + Y * (a - z)).normalize_or(Y);
            let at = |q: Vec3, w: f32, f: f32| p + (q * (r + w) + Y * lift * (y + f)) * UNIT;
            let face = [at(x, a, h), at(d, a, h), at(d, z, k), at(x, z, k)];
            b.poly(&face, normal * lift, material);
        }
    }
}

// Face coordinates are carried through to the fragment pass. The stone
// has a transparent table, a sloping second cut and an opaque gold bezel.
pub(super) fn sapphire(b: &mut Builder, p: Vec3, x: Vec3, y: Vec3, z: Vec3) {
    let count = 12;
    let vertex = |i| {
        let a = circle(i, count);
        x * a.cos() + y * a.sin()
    };
    let st = |i, scale: f32| {
        let a = circle(i, count);
        [41. + scale * a.cos(), 41. + scale * a.sin()]
    };
    let front = z.normalize();
    for j in 0..count {
        let u = vertex(j);
        let v = vertex(j + 1);
        let ridge = (u + v).normalize();
        let n = (front + 0.721 * ridge).normalize();
        b.poly(
            &[p + u, p + v, p + v * 0.86 + z * 0.203, p + u * 0.86 + z * 0.203],
            n,
            if j % 2 == 0 { GILT } else { GOLD },
        );
        b.poly(
            &[p + u * 0.86 + z * 0.203, p + v * 0.86 + z * 0.203, p + v * 0.687 + z * 0.271, p + u * 0.687 + z * 0.271],
            front,
            GOLD,
        );
        let a = p + u * 0.706 + z * 0.256;
        let d = p + v * 0.706 + z * 0.256;
        let g = p + v * 0.453 + z * 0.86;
        let f = p + u * 0.453 + z * 0.86;
        let cut = (front + 0.87 * ridge).normalize();
        b.mapped(&[a, d, g, f], cut, 0xf3a8cdf5, &[st(j, 1.), st(j + 1, 1.), st(j + 1, 0.642), st(j, 0.642)]);
        b.mapped(
            &[f, g, p + z],
            (front + 0.148 * ridge).normalize(),
            0xf385b4ec,
            &[st(j, 0.642), st(j + 1, 0.642), [41., 41.]],
        );
        if j % 3 == 0 {
            b.beam(p + u * 0.844 + z * 0.185, p + u * 0.598 + z * 0.742, x.length() * 0.113, GOLD);
        }
    }
}

pub fn mount(b: &mut Builder) {
    for sign in [-1., 1.] {
        let up = Y * sign;
        // Separately turned concave waist, projecting wires and bright bevels.
        turned(
            b,
            CENTRE,
            54.,
            80.,
            sign,
            &[
                (-0.31, -1.41, NICKEL),
                (0.38, -1.38, WHITE),
                (0.59, -1.11, GOLD),
                (0.46, -0.89, WHITE),
                (0.41, -0.78, NICKEL),
                (0.47, 0.76, LAPIS),
                (0.61, 0.87, GOLD),
                (0.62, 1.13, WHITE),
                (0.41, 1.39, NICKEL),
                (-0.18, 1.43, GILT),
            ],
        );
        turned(
            b,
            CENTRE,
            46.,
            84.5,
            sign,
            &[
                (-0.207, -0.97, BLACK),
                (0.47, -0.88, NICKEL),
                (0.521, -0.596, WHITE),
                (0.457, -0.429, GILT),
                (0.52, 0.511, LAPIS),
                (0.54, 0.759, GOLD),
                (0.32, 1.017, WHITE),
                (-0.26, 1.031, NICKEL),
            ],
        );
        turned(
            b,
            CENTRE,
            32.,
            88.5,
            sign,
            &[
                (-0.17, -0.86, NICKEL),
                (0.21, -0.842, WHITE),
                (0.46, -0.651, WHITE),
                (0.511, -0.524, GILT),
                (0.517, 0.393, LAPIS),
                (0.536, 0.586, GOLD),
                (0.299, 0.783, WHITE),
                (-0.271, 0.812, NICKEL),
                (-0.318, 0.67, WHITE),
            ],
        );
        let point = |r: f32, h: f32, a: f32| CENTRE + (rad(a) * r + up * h) * UNIT;
        // Twenty-four studs around a silver chapter ring. The innermost
        // lip rolls under rather than ending in a flat sheet.
        turned(
            b,
            CENTRE,
            28.736,
            88.5,
            sign,
            &[
                (0.367, 0.591, WHITE),
                (-0.045, 0.724, GILT),
                (-0.291, 0.552, GOLD),
                (-0.352, -0.351, BLACK),
                (-0.184, -0.691, WHITE),
                (0.106, -0.763, GOLD),
            ],
        );
        for j in 0..24 {
            let a = circle(j, 24);
            let d = rad(a);
            let x = Y.cross(d);
            let az = |r: f32, y: f32| point(r, y, a);
            let front = az(32.523, 88.5);
            let c = if j % 6 == 0 { GOLD } else { WHITE };
            let scale = if j % 6 == 0 { 0.498 } else { 0.316 };
            b.box_axes(front, (x + up) * 0.024 * scale, (up - x) * 0.024 * scale, d * 0.0023, c);
            b.pin(front + d * 0.0021, d * 0.0031, 0.0054, LAPIS);
            b.ring(az(30.307, 89.179), 0.034, 0.007, 0.007, 16, GILT);
            let z = az(30.307, 89.28);
            b.pin(z, up * 0.004, 0.026, BLACK);
            b.pin(z + up * 0.005, up * 0.002, 0.016, WHITE);
            // The three folded ends of the radial spoke lock into this
            // plate with a tapering bezel on the exposed end.
            let seat = az(49.937, 81.132);
            let tip = az(51.476, 81.28);
            b.poly(
                &[seat - x * 0.031, tip, seat + x * 0.031, seat - d * 0.036],
                up,
                if j % 2 == 0 { GOLD } else { NICKEL },
            );
            b.pin(seat + up * 0.0037, up * 0.004, 0.021, BLACK);
            b.pin(seat + up * 0.009, up * 0.003, 0.012, GOLD);
            // Mark one daylight hour in cold enamel. Dusk sweeps slowly
            // from one stud to the next with the town clock.
            let p = az(46.546, 84.523);
            let w = x * 0.071;
            let h = up * 0.033;
            let u = 85. + 2. * j as f32;
            b.mapped(
                &[p - w - h, p + w - h, p + w + h, p - w + h],
                d,
                0xe6ffffff,
                &[[u, 104.], [u + 1., 104.], [u + 1., 105.], [u, 105.]],
            );
        }
        for j in 0..48 {
            let a = circle(j, 48);
            let normal = rad(a);
            let x = Y.cross(normal);
            let step = PI / 24.;
            let bright = j % 4 == 0;
            if bright {
                let seal = point(54.84, 80., a);
                sapphire(b, seal, x * UNIT * 1.98, up * UNIT * 1.931, normal * UNIT * 0.942);
                // Long, hollow, spear-like petals under the brushed rim.
                let cut = point(43.47, 78.91, a);
                let tip = point(43.11, 72.91, a);
                let joint = point(43.21, 77.02, a);
                for side in [-1., 1.] {
                    let wing = joint + x * side * UNIT * 1.47;
                    b.beam(cut, wing, 0.0172, WHITE);
                    b.beam(wing, tip, 0.016, GOLD);
                }
                b.crystal(joint - Y * UNIT * 1.658, UNIT * 0.746, UNIT * 2.254, 0xf366b4e8);
            }
            let style = if j % 2 == 0 { WHITE } else { GOLD };
            let arc = |t: f32, h: f32| point(54.61, 80. + h, a + step * t);
            // Rhombic chased pattern on blue-black enamel, recessed from lip.
            for side in [-1., 1.] {
                let k = arc(0.5, 0.468 * side);
                b.beam(arc(0.071, 0.), k, 0.0092, style);
                b.beam(k, arc(0.929, 0.), 0.0092, style);
            }
            b.pin(point(54.5, 80., a + step * 0.5), normal * 0.014, 0.009, GOLD);
            // A sweeping openwork brace linking the two upper tiers.
            if j % 2 == 0 {
                for side in [-1., 1.] {
                    let blade = |q: f32| {
                        let az = a + step * side * (0.931 * q + 0.28 * (q * PI).sin());
                        point(45. - q * 13.421, 84.75 + q * 3.541 + 0.741 * (PI * q).sin(), az)
                    };
                    for i in 0..8 {
                        b.beam(
                            blade(i as f32 / 8.),
                            blade((i + 1) as f32 / 8.),
                            0.0196,
                            if side > 0. { NICKEL } else { GILT },
                        );
                    }
                }
            }
        }
    }
}
