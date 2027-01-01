//! Salt-weathered homes. Repurposed brass rings hold the little star clocks
//! in the lintels. Each pot sits on a stone pad, including on the cliff edge.
use super::mesh::*;
use glam::Vec3;
use std::f32::consts::TAU;
const Y: Vec3 = Vec3::Y;
const REED: u32 = 0x087fa75b;
const LAUREL: u32 = 0x08497046;
const PATINA: u32 = 0x035b8577;
const LINTEL: u32 = 0x0e4c3327;
const IRON: u32 = 0x04353c40;
const SAND: u32 = 0x03ceaa65;

const MORTAR: u32 = 0x01d8cbb3;

impl Builder {
    // A real sprig and root stem in front of a deeper mat. Trace the
    // runner first. Only young growth moves in the sea breeze.
    pub fn hanging_ivy(&mut self, p: Vec3, f: Vec3, span: f32, fall: f32, rng: &mut Rng) {
        let x = Y.cross(f);
        let shift = rng.range(-0.219, 0.173);
        let l = span * 0.5;
        let up = p - f * 0.037;
        let end = p + f * 0.037 - Y * fall + x * (shift * span);
        let s = rng.range(0.002, 0.213);
        let uv = [[s, 0.321], [s + 0.49, 0.321], [s + 0.49, 0.988], [s, 0.988]];
        self.mapped(&[up - x * l, up + x * l, end + x * l, end - x * l], f, 0x79fec278, &uv);
        let a = rng.range(-0.24, 0.14);
        for r in 0..3 {
            let right = rng.range(-0.121, 0.17) + (r as f32 - 1.) * 0.274;
            let h = if r == 1 { 0.79 } else { rng.range(0.278, 0.73) };
            let t = |v: f32| {
                p + x * span * (right + v * shift + 0.089 * (9. * v + 4. * right).sin() + a * v) - Y * fall * v
                    + f * (0.046 + 0.096 * v)
            };
            let n = (fall * h / 0.137).round().max(2.) as usize;
            for j in 0..n {
                let q = t(h * j as f32 / n as f32);
                let v = t(h * (j + 1) as f32 / n as f32);
                self.beam(q, v, 0.017, 0x0e59482b);
                let g = if j % 2 == 0 { 1. } else { -1. };
                let base = if r == 1 { REED } else { LAUREL };
                let size = (span + fall).clamp(1.2, 2.7) * rng.range(0.067, 0.115);
                let d = x * g * rng.range(0.49, 1.) + f * 0.226 - Y * rng.range(0.29, 0.81);
                let o = v + d * size * 0.569;
                let w = (x * g * 0.41 + Y * 0.83) * size * 0.373;
                let tip = v + d * size;
                let high = (v + tip) * 0.5 + f * size * 0.179;
                for side in [-1., 1.] {
                    let lift = (f + Y * 0.35 - x * side * g * 0.391).normalize();
                    let v1 = o + w * side;
                    let v2 = v + (v1 - v) * 0.57 + w * side * 0.357;
                    let c = tint(base, rng.range(0.75, 1.15));
                    self.poly(&[v, v2, v1, high], lift, c);
                    self.poly(&[v1, tip, high], lift, c);
                }
            }
        }
    }
    pub fn herbpot(&mut self, p: Vec3, r: f32, form: usize, rng: &mut Rng) {
        let n = 13;
        let c = [0x02af573d, 0x0f36726b, 0x02d59e59, 0x0f465a79, 0x02b37a55, 0x028f5648][form % 6];
        for (y, r1, r2, h, v) in [
            (0., 0.68, 0.79, 0.16, c),
            (0.16, 0.77, 0.993, 0.82, c),
            (0.98, 0.993, 0.931, 0.103, TRIM),
            (1.083, 0.933, 1.04, 0.11, c),
            (1.193, 1.04, 0.989, 0.068, c),
            (1.261, 0.851, 0.872, 0.013, LINTEL),
        ] {
            self.cone(p + Y * y * r, r1 * r, r2 * r, h * r, n, v);
        }
        self.frieze(p + Y * r * 0.918, r * 1.003, r * 0.189, n, super::atelier::BRAID, 6.);
        let t = p + Y * r * 1.216;
        for j in 0..8 {
            let dir = rad(circle(j, 8));
            let q = t + dir * r * rng.range(0.13, 0.571);
            let h = r * rng.range(1.071, 2.381);
            self.tuft(q, h, if j % 3 == 0 { REED } else { LAUREL }, rng);
            if form % 4 != 3 {
                let col = [0x13ffe3be, 0x13df8792, 0x13c0c9ee, 0x13f79059][(form + j / 4) % 4];
                self.flower(q, h * 1.096, col, rng);
            }
            if j % 2 == 0 {
                self.spray(
                    t + dir * r * 0.94 + Y * r * 0.127,
                    Y.cross(dir) * r * 0.511,
                    dir * r * 0.416 - Y * r * 0.931,
                    dir,
                    REED,
                );
            }
        }
    }
    // The pointers have worn away. One moving grain inside the glass
    // still marks the hour, even when the house has long been shut up.
    pub fn star_clock(&mut self, p: Vec3, f: Vec3, r: f32) {
        let x = Y.cross(f);
        self.arc(p, x, Y, r * 0.869, r * 1.24, r * 0.42, 0., TAU, 24, PATINA);
        for (a, z) in [(1.133, 0.239), (0.913, 0.269)] {
            self.arc(p + f * z * r, x, Y, r * (a - 0.056), r * (a + 0.031), 0.073 * r, 0., TAU, 24, TRIM);
        }
        for i in 0..12 {
            let a = circle(i, 12);
            let v = x * a.sin() + Y * a.cos();
            self.pin(
                p + v * r * 1.021 + f * r * 0.209,
                f * r * 0.091,
                r * if i % 3 == 0 { 0.061 } else { 0.034 },
                SAND,
            );
        }
        let at = p + f * r * 0.093;
        // Material 128 also shades the bodies of perched birds. Only
        // this panel carries the reserved dial coordinates.
        let (u, v) = (x * r * 0.964, Y * r * 0.964);
        self.mapped(
            &[at-u-v, at+u-v, at+u+v, at-u+v], x.cross(Y).normalize(), 0x807b6851,
            &[[-54., 1.], [-53., 1.], [-53., 0.], [-54., 0.]],
        );
        super::asterism::seal(self, at + f * r * 0.233, f, x, Y, r * 0.664);
    }
}
pub fn stoop(b: &mut Builder, p: Vec3, f: Vec3, form: usize) {
    let x = Y.cross(f);
    let a = f.x.atan2(f.z);
    let paint = [0x0e355959, 0x0e774630, 0x0e355765, 0x0e784333, 0x0e4f5942, 0x0e3a6460][form % 6];
    let ground = (3.013 - p.y).clamp(0., 0.686);
    let root = p + Y * ground;
    let mid = root + Y * 0.123;
    b.course(mid - Y * 0.61 + f * 0.46, a, 0.544, 2.163, 1.239, 0.128, SLATE);
    b.course(mid - Y * 0.066 + f * 0.47, a, 0.066, 2.173, 1.211, 0.066, MORTAR);
    b.course(mid + f * 0.188, a, 0.09, 1.858, 0.902, 0.039, STONE);
    b.wall(root - Y * 0.513 + f * 0.392, 1.91, 0.733, 0.627, a);
    let ht = 2.052;
    let base = mid + Y * 0.042;
    b.box_axes(base + Y * ht * 0.5 + f * 0.117, x * 0.781, Y * ht * 0.5, f * 0.082, IRON);
    for k in [-1., 1.] {
        let side = x * k;
        let upright = base + side * 0.88;
        let wooden = base + side * 0.391 + Y * ht * 0.5 + f * 0.222;
        b.box_axes(upright + Y * ht * 0.5 + f * 0.117, x * 0.107, Y * ht * 0.501, f * 0.143, LINTEL);
        b.box_axes(upright + Y * ht * 0.5 + f * 0.263, x * 0.069, Y * ht * 0.47, f * 0.021, paint);
        b.box_axes(wooden, x * 0.385, Y * ht * 0.5, f * 0.044, paint);
        for i in 0..4 {
            let pt = wooden + side * (i as f32 - 1.5) * 0.179 + f * 0.051;
            b.box_axes(pt, x * 0.086, Y * ht * 0.481, f * 0.021, tint(paint, 0.836 + 0.069 * ((i + form) % 4) as f32));
        }
        for j in [-1., 1.] {
            let q = wooden + side * 0.344 * j + f * 0.086;
            b.box_axes(q, x * 0.039, Y * ht * 0.489, f * 0.032, LINTEL);
            b.box_axes(q - side * j * 0.043 + f * 0.014, x * 0.014, Y * ht * 0.48, f * 0.021, TRIM);
        }
        for y in [0.094, 0.453, 0.911] {
            let q = wooden + Y * (y - 0.5) * ht + f * 0.091;
            b.box_axes(q, x * 0.321, Y * 0.05, f * 0.02, LINTEL);
            if y == 0.453 {
                continue;
            }
            let z = q + f * 0.041 + side * 0.161;
            b.box_axes(z, x * 0.301, Y * 0.034, f * 0.015, IRON);
            b.beam(z - side * 0.352 - Y * 0.05, z - side * 0.284, 0.034, IRON);
            b.beam(z - side * 0.352 + Y * 0.05, z - side * 0.284, 0.034, IRON);
            for j in -1..=1 {
                b.pin(z + f * 0.008 + side * 0.22 * j as f32, f * 0.022, 0.021, SAND);
            }
            b.drum(z + side * 0.254 - Y * 0.073, 0.034, 0.146, 7, TRIM);
        }
        let joint = wooden + Y * 0.041 - x * k * 0.203 + f * 0.097;
        b.box_axes(joint, x * 0.061, Y * 0.132, f * 0.021, IRON);
        let pivot = joint + f * 0.083;
        b.arc(pivot, x, Y, 0.071, 0.096, 0.031, 0., TAU, 13, TRIM);
        b.pin(joint + Y * 0.087, f * 0.099, 0.042, SAND);
        b.pin(joint - Y * 0.083, f * 0.044, 0.049, PATINA);
        b.course(upright - Y * 0.064 + f * 0.178, a, 0.251, 0.301, 0.296, 0.035, STONE);
        b.course(upright + Y * 0.187 + f * 0.178, a, 0.041, 0.313, 0.314, 0.035, TRIM);
    }
    let head = root + Y * 2.289;
    b.box_axes(head + f * 0.127, x * 1.06, Y * 0.101, f * 0.176, LINTEL);
    b.panel(head + f * 0.311, x * 0.971, Y * 0.067, super::atelier::INLAY, 6., 1.);
    b.fanlight(head + f * 0.079, x, f, 0.78, 2);
    b.star_clock(head + Y * 0.259 + f * 0.331, f, 0.256);
    b.porch_light(root + Y * 2.448 + x * 1.147 + f * 0.033, a, 0.811);
}

// Different masonry on the weather side, patched in courses. Leave broad
// stretches of plaster uninterrupted on the leeward upper floors.
pub fn doorstep(b: &mut Builder, face: Vec3, f: Vec3, w: f32, d: f32, h: f32, n: usize, id: usize) {
    let a = f.x.atan2(f.z);
    let x = Y.cross(f);
    let mut rng = Rng(1957431 + ((face.x * 97187. + face.z * 457.).abs() as u32));
    let hand = if id % 2 == 0 { 1. } else { -1. };
    for sign in [-1., 1.] {
        let s = sign * x;
        let corner = face + s * w;
        for j in 0..6 {
            let l = rng.range(0.296, 0.432) + if j % 2 == 0 { 0.267 } else { 0. };
            let m = rng.range(0.372, 0.49) + if j % 2 == 0 { 0. } else { 0.286 };
            let c = tint(MORTAR, rng.range(0.712, 0.982));
            let pos = corner - s * (l * 0.5 - 0.138) - f * (m * 0.5 - 0.141) + Y * (0.296 + j as f32 * 0.401);
            b.course(pos, a, 0.393, l, m, 0.037, c);
            if j == 3 && (sign > 0. || id % 2 == 1) {
                break;
            }
        }
        let joint = corner + Y * h;
        if id % 2 == 1 {
            let post = joint + f * 1.201;
            let low = corner + f * 0.123 + Y * (h - 0.92);
            b.beam(low, post, 0.176, LINTEL);
            b.beam(post - Y * 0.087, post - f * 1.198 - Y * 0.087, 0.173, LINTEL);
            b.pin(post - Y * 0.081 + f * 0.038, f * 0.067, 0.073, TRIM);
            if sign == hand || face.z < -13. {
                let p = post + Y * 0.174 + f * 0.186 - s * 0.041;
                b.hanging_ivy(p, f, 1.073, rng.range(1.27, 2.621), &mut rng);
                b.hanging_ivy(p - s * rng.range(0.507, 0.701), f, 0.931, rng.range(0.629, 1.401), &mut rng);
            }
        } else if sign == hand {
            let p = joint + f * 1.096 + Y * 1.116 - s * 0.921;
            b.hanging_ivy(p, f, 1.169, 1.931, &mut rng);
        }
        let high = corner + Y * (h * n as f32);
        if rng.next() < 0.751 {
            b.hanging_ivy(high + s * 0.811 - f * 0.083, s, 1.468, rng.range(1.743, 3.71), &mut rng);
            b.hanging_ivy(high - s * 0.432 + f * 0.821, f, 1.973, rng.range(1.311, 2.672), &mut rng);
        }
        // The rain chain falls into a stone-lined catch basin.
        let t = corner + s * 0.347 - f * 0.367;
        let root = t.with_y(t.y.max(3.021));
        b.drum(root - Y * 1.1, 0.42, 1.32, 8, STONE);
        b.ring(root + Y * 0.183, 0.374, 0.117, 0.142, 9, TRIM);
        b.drum(root + Y * 0.253, 0.34, 0.021, 9, 0x0f446a72);
        let pipe = root + s * 0.104;
        b.drum(pipe + Y * 0.26, 0.074, high.y - pipe.y - 0.24, 7, PATINA);
        b.block(root - Y * 0.39, 0.404, 0.75);
        for j in 0..n {
            for k in [0.53, h - 0.37] {
                let q = pipe.with_y(corner.y + h * j as f32 + k);
                b.drum(q, 0.094, 0.137, 8, TRIM);
                b.beam(q + Y * 0.066, q + Y * 0.066 - s * 0.478, 0.067, IRON);
            }
        }
        let at = corner - f * (d * 1.691) + s * 0.089;
        if rng.next() < 0.73 {
            b.hanging_ivy(at + Y * h, s, 1.714, 2.675, &mut rng);
        }
    }
    let m = if w > 3.65 { -1. } else { 1. };
    let centre = (face + x * w * m * if w > 3.65 { 0.667 } else { 0.5 } + f * 0.438).with_y(face.y.max(3.013));
    let length = rng.range(1.418, 1.976);
    let sh = if id % 3 == 0 { 0.28 } else { 0.091 };
    b.course(centre - Y * 1.31, a, 1.31 + sh, length, 0.77, 0.101, STONE);
    b.course(centre + Y * sh, a, 0.052, length + 0.043, 0.811, 0.078, SLATE);
    b.wall(centre - Y * 0.751, length, 0.791, 1.547, a);
    let count = if id % 3 == 0 { 2 } else { 3 };
    for j in 0..count {
        let r = rng.range(0.159, 0.25);
        let pt = centre
            + Y * (sh + 0.052)
            + x * length * (j as f32 / (count - 1) as f32 - 0.5) * 0.68
            + f * rng.range(-0.061, 0.109);
        b.herbpot(pt, r, (id + j) % 6, &mut rng);
    }
    // A split trellis has been left on the wall. One of the runners
    // follows the old copper tie, the others have spread over the cornice.
    let q = face + x * w * (if m > 0. { 0.009 } else { 0.353 }) + f * 0.153;
    for k in [-1., 1.] {
        let lo = q + x * 0.192 * k + Y * 0.211;
        b.box_axes(lo + Y * 1.163, x * 0.024, Y * 1.172, f * 0.041, LINTEL);
        b.pin(lo + Y * 2.221, f * 0.062, 0.044, TRIM);
    }
    for j in 0..6 {
        b.box_axes(q + Y * (0.508 + 0.354 * j as f32) + f * 0.061, x * 0.294, Y * 0.027, f * 0.013, WOOD);
    }
    b.hanging_ivy(q + f * 0.141 + Y * 2.517, f, 0.786, 2.169, &mut rng);
    b.hanging_ivy(q + f * 0.231 + Y * 1.947, f, 0.507, 1.623, &mut rng);
}
