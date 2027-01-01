//! Roof fittings are pitched to the hip, including the return faces.
//! The two bridge corners had their lofts converted to watch rooms.
use super::mesh::*;
use glam::Vec3;
use std::f32::consts::TAU;
const Y: Vec3 = Vec3::Y;
const FASCIA: u32 = 0x0e52392c;
const BRASS: u32 = 0x03c79254;
const TIN: u32 = 0x034a716c;
const RED: u32 = 0x029a533a;
const GRATE: u32 = 0x04253639;

impl Builder {
    // Metre-based coursing. Share the line of the joint across adjacent
    // quads. Small standing seams cover the intersection at the rake.
    pub fn slates(&mut self, quad: [Vec3; 4], normal: Vec3, col: u32, course: usize) {
        let span = |a: Vec3, b: Vec3| a.distance(b) * 1.724;
        let w0 = span(quad[0], quad[1]);
        let w1 = span(quad[2], quad[3]);
        let row = 128. + course as f32;
        self.mapped(&quad, normal, col, &[[-w0, row], [w0, row], [w1, row + 1.], [-w1, row + 1.]]);
    }
}
fn dormer(b: &mut Builder, p: Vec3, f: Vec3, w: f32, h: f32, depth: f32, colour: u32, lights: bool) {
    let x = Y.cross(f);
    let wall = if lights { 0x02e5d6ba } else { 0x02cfb28e };
    let gable = p + Y * h * 0.591;
    let ridge = p + Y * h;
    b.box_axes(p + Y * h * 0.27 - f * depth * 0.46, x * w, Y * h * 0.323, f * depth * 0.46, wall);
    b.poly(&[gable - x * w, gable + x * w, ridge], f, wall);
    b.box_axes(p + Y * 0.11, x * w * 1.157, Y * 0.076, f * 0.197, FASCIA);
    b.box_axes(gable + f * 0.036, x * w * 1.236, Y * 0.067, f * 0.116, FASCIA);
    b.box_axes(gable + f * 0.153, x * w * 1.156, Y * 0.019, f * 0.013, BRASS);
    let paint = tint(colour, 0.961);
    for side in [-1., 1.] {
        let dir = x * side;
        let pt = p + dir * w;
        let a = gable + dir * w;
        b.beam(pt, a, 0.146, FASCIA);
        b.beam(a - Y * 0.19 - dir * 0.046, a - dir * 0.268, 0.094, WOOD);
        b.poly(&[a, a - f * depth, ridge - f * depth, ridge], dir, wall);
        let low = a + dir * w * 0.211 - Y * h * 0.072;
        let n = (Y * w + dir * h * 0.391).normalize();
        let roof = |t: f32| low.lerp(ridge, t) + Y * (0.029 + 0.031 * (t * 3.14159).sin());
        for j in 0..4 {
            let v = roof(j as f32 * 0.25);
            let u = roof((j + 1) as f32 * 0.25);
            b.slates(
                [v + f * 0.347, v - f * depth, u - f * depth, u + f * 0.347],
                n,
                tint(paint, 1. - j as f32 * 0.035),
                j,
            );
            b.beam(v + f * 0.348, v - f * depth, 0.062, tint(paint, 0.697));
            b.beam(v + f * 0.337, u + f * 0.337, 0.129, FASCIA);
            b.beam(v + f * 0.409, u + f * 0.409, 0.037, BRASS);
        }
        b.beam(low - f * depth, low + f * 0.361, 0.141, FASCIA);
        b.pin(low + f * 0.413, f * 0.046, 0.072, TIN);
    }
    b.beam(ridge - f * depth, ridge + f * 0.441, 0.183, TIN);
    b.beam(ridge + Y * 0.064 - f * depth, ridge + Y * 0.064 + f * 0.441, 0.078, TRIM);
    let p = p + Y * h * 0.335 + f * 0.059;
    if lights {
        b.lodging(p, x * w * 0.583, Y * h * 0.183);
    } else {
        b.box_axes(p, x * w * 0.709, Y * h * 0.197, f * 0.041, GRATE);
        for j in 0..6 {
            let t = p + Y * h * (j as f32 - 2.5) * 0.062 + f * 0.103;
            b.box_axes(t, x * w * 0.67, f * 0.048 + Y * 0.014, Y * 0.037 - f * 0.013, WOOD);
        }
    }
    let small = gable + Y * h * 0.157 + f * 0.032;
    if lights {
        let s = w * 0.211;
        b.arc(small, x, Y, s * 0.85, s * 1.053, 0.095, 0., TAU, 13, TRIM);
        b.pin(small - f * 0.046, f * 0.051, s, GRATE);
        super::asterism::seal(b, small + f * 0.019, f, x, Y, s * 0.733);
    } else {
        b.beam(gable, ridge, 0.097, FASCIA);
    }
}

pub fn finish(b: &mut Builder, p: Vec3, f: Vec3, w: f32, d: f32, id: usize, roof: u32) {
    let a = f.x.atan2(f.z);
    let x = Y.cross(f);
    let cap = w * [0.691, 0.587, 0.47, 0.623, 0.537, 0.717][id % 6];
    b.hip(p, f, w + 0.661, d + 0.691, cap, roof);
    let at = p + f * (d + 0.126) + Y * 0.181;
    if id == 1 || id == 4 || id == 0 {
        let h = cap * 0.993;
        dormer(b, at + x * if id == 4 { 0.93 } else { 0. }, f, 1.073, h, d + 0.264, roof, true);
    }
    if id == 3 || id == 5 {
        for k in [-1., 1.] {
            dormer(b, at + x * w * 0.461 * k, f, 0.723, cap * 0.791, d * 0.781, roof, k < 0.);
        }
    }
    if id == 2 || id == 5 {
        dormer(b, p - f * d + Y * 0.288, -f, 1.017, cap * 0.861, d * 0.934, roof, true);
    }
    // A clay cowl, a row of crocks or a pierced masonry cap. The thick
    // shoulder has a soldered flashing at the roof.
    let (k, r0) = if id == 4 || id == 0 { (-1., 0.204) } else { (1., 0.493) };
    let t = p + x * w * 0.649 * k - f * d * r0;
    let height = cap + [0.53, 1.052, 0.368, 0.899, 0.702, 0.46][id % 6];
    let count = if id == 2 || id == 3 { 2 } else { 1 };
    let width = if count == 2 { 1.062 } else { 0.719 };
    let col = if id == 0 || id == 4 { RED } else { STONE };
    b.course(t, a, height, width, 0.679, 0.067, col);
    for (h, h1, dx, col) in
        [(0., 0.113, 0.137, TIN), (0.17, 0.117, 0.16, SLATE), (0.362, 0.08, 0.201, TRIM), (0.43, 0.183, 0.103, col)]
    {
        b.course(t + Y * (height - h), a, h1, width + dx, 0.671 + dx, 0.044, col);
    }
    for j in 0..count {
        let u = t + x * 0.447 * (j as f32 - (count - 1) as f32 * 0.5) + Y * (height + 0.109);
        let c = if id == 5 { 0x02be875e } else { RED };
        let h = if j == 0 { 0.523 } else { 0.411 };
        b.cone(u, 0.217, 0.142, h, 9, c);
        b.drum(u + Y * (h - 0.083), 0.166, 0.054, 9, TRIM);
        b.cone(u + Y * h, 0.177, 0.198, 0.093, 9, c);
        b.drum(u + Y * (h + 0.092), 0.147, 0.006, 9, GRATE);
        if j == 0 && (id == 1 || id == 2 || id == 3 || p.z < -15. || p.x > 49.) {
            let smoky = u + Y * (h + if id == 0 || id == 1 || id == 5 { 0.456 } else { 0.094 });
            b.walk.chimneys.push((smoky, 0.817 + 0.053 * id as f32));
        }
        if id == 0 || id == 1 || id == 5 {
            let z = u + Y * (h + 0.099);
            for d in [x, -x, f, -f] {
                b.beam(z + d * 0.154, z + d * 0.154 + Y * 0.208, 0.037, GRATE);
            }
            b.cone(z + Y * 0.213, 0.329, 0.123, 0.139, 8, TIN);
            b.drum(z + Y * 0.335, 0.126, 0.057, 8, TRIM);
        }
    }
    // A gull-shaped weather vane, counterweighted in brass.
    if id == 1 || id == 2 || id == 0 {
        let q = p + Y * (cap + 0.261) - x * 0.481;
        b.drum(q - Y * 0.241, 0.035, 1.558, 7, GRATE);
        let g = q + Y * 0.784;
        let wind = (x - f * 0.67).normalize();
        let n = Y.cross(wind);
        b.beam(g - wind * 0.546, g + wind * 0.471, 0.046, BRASS);
        b.poly(
            &[g - wind * 0.169, g + wind * 0.214, g + wind * 0.396 + Y * 0.112, g + wind * 0.239 + Y * 0.138],
            n,
            BRASS,
        );
        b.poly(
            &[g - wind * 0.069, g + wind * 0.211, g - wind * 0.083 + Y * 0.304, g - wind * 0.331 + Y * 0.257],
            n,
            BRASS,
        );
        for k in [-1., 1.] {
            b.poly(&[g - wind * 0.334, g - wind * 0.517 + Y * k * 0.153, g - wind * 0.517], n, TIN);
        }
        b.crystal(q + Y * 1.296, 0.086, 0.18, BRASS);
    }
}
