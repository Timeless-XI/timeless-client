//! The orchard is older than the stone planters set around it. Independent
//! root fans, fluted trunks and bent boughs follow a common ring sweep. The
//! seed comes from the planting site, leaving the town's random stream alone.
use super::mesh::*;
use glam::Vec3;
const Y: Vec3 = Vec3::Y;
const BARK: u32 = 0x0e634333;
impl Builder {
    fn growth(&mut self, sections: &[(Vec3, f32)], twist: f32, sides: usize, courses: f32) {
        let p0 = sections[0].0;
        let spine =
            |i: usize| (sections[(i + 1).min(sections.len() - 1)].0 - sections[i.saturating_sub(1)].0).normalize_or(Y);
        let mut x = spine(0).any_orthonormal_vector();
        let mut position = 0.;
        let mut previous = [(p0, Y); 16];
        for (j, &(q, r)) in sections.iter().enumerate() {
            let axis = spine(j);
            let z = axis.cross(x).normalize_or(Vec3::Z);
            x = z.cross(axis).normalize_or(Vec3::X);
            let phase = twist + 0.123 * j as f32;
            let mut current = previous;
            let distance = position + if j == 0 { 0. } else { q.distance(sections[j - 1].0) };
            let offset = if j == 0 { 0.293 } else { 0.071 };
            for (i, slice) in current[..sides].iter_mut().enumerate() {
                let a = circle(i, sides) + phase;
                let t = (a * 3. + phase).sin();
                let g = (a * 5. + twist * 0.717).cos();
                let d = x * a.sin() + z * a.cos();
                let size = 1. + 0.061 * g + 0.093 * t + offset * (a * 4. + twist).cos();
                let normal = (d + axis * 0.118 + (z * a.sin() - x * a.cos()) * t * 0.136).normalize_or(d);
                *slice = (q + d * (r * size), normal);
            }
            if j > 0 {
                for i in 0..sides {
                    let next = (i + 1) % sides;
                    let (a, b, c, d) = (previous[i], previous[next], current[next], current[i]);
                    let u = 3.5 * courses / sides as f32;
                    let coords = |i: usize, v: f32| [u * i as f32, v - 121.];
                    self.stave(
                        [a.0, b.0, c.0, d.0],
                        [a.1, b.1, c.1, d.1],
                        BARK,
                        [coords(i, position), coords(i + 1, position), coords(i + 1, distance), coords(i, distance)],
                    );
                }
            }
            previous = current;
            position = distance;
        }
    }
    pub(super) fn bough(&mut self, p: Vec3, q: Vec3, end: Vec3, size: f32, seed: f32) {
        let dir = (end - p).normalize_or(Y);
        let side = dir.cross(Y).normalize_or(Vec3::X);
        let mid = p.lerp(q, 0.546) + (side * seed.sin() - Y * 0.64) * size;
        let up = q.lerp(end, 0.527) + side * 0.493 * size + Y * seed.cos() * size;
        let joint = q.lerp(mid, 0.17);
        let path = [
            (p - dir * size, size),
            (mid, size * 0.772),
            (joint, size * 0.767),
            (up, size * 0.451),
            (end, size * 0.158),
        ];
        self.growth(&path, seed, if size > 0.14 { 7 } else { 5 }, 1.);
        let fork = end + side * size * 2.263 - Y * 0.196;
        if size > 0.15 {
            self.growth(&[(up, size * 0.321), (fork, size * 0.082)], seed, 4, 1.)
        }
    }
    // Short grass is rooted, unlike the soft movement of the taller foliage.
    pub(super) fn blades(&mut self, p: Vec3, w: f32, h: f32, seed: f32, flowers: bool) {
        for j in 0..3 {
            let angle = seed + j as f32 * 1.048;
            let f = rad(angle);
            let x = Y.cross(f) * w * (0.5 + 0.063 * angle.sin());
            let k = p - Y * 0.006 + f * w * 0.081;
            let end = k + Y * h * (1. - 0.171 * angle.cos()) + f * h * 0.23;
            let index = if flowers && j == 0 { 160. } else { 158. };
            let tint = 0x1b7fa065;
            self.mapped(
                &[k - x, k + x, end + x, end - x],
                (Y + 0.873 * f).normalize(),
                tint,
                &[[-1., index], [1., index], [1., index + 1.], [-1., index + 1.]],
            );
        }
    }
    pub(super) fn trunk(&mut self, p: Vec3, s: f32, pale: bool) -> (Vec3, Vec3, f32) {
        let mut rng = Rng(p.x.to_bits().rotate_left(12) ^ p.z.to_bits().rotate_right(3) ^ 87451);
        let twist = rng.angle();
        let x = rad(twist);
        let f = x.cross(Y);
        let bend = p + (x * 0.272 + Y * 1.689 - f * 0.173) * s;
        let crown = bend + (-x * rng.range(0.278, 0.741) + Y * 1.65 + f * rng.range(0.211, 0.471)) * s;
        let top = crown + Y * 2.287 * s;
        let foot = p + (x * 0.087 + Y * 0.278) * s;
        let swell = bend.lerp(crown, 0.561) + s * (x * 0.113 + f * 0.149);
        let path = [
            (p - Y * 0.073 * s, 0.578 * s),
            (foot, 0.463 * s),
            (foot.lerp(bend, 0.47) + x * 0.061 * s, 0.391 * s),
            (bend, 0.331 * s),
            (swell, 0.278 * s),
            (crown, 0.217 * s),
            (crown.lerp(top, 0.269) - f * 0.173 * s, 0.177 * s),
            (crown.lerp(top, 0.717) + x * 0.174 * s, 0.118 * s),
            (top, 0.029 * s),
        ];
        self.growth(&path, twist, 16, 2.);
        for j in 0..8 {
            let d = rad(twist + circle(j, 8) + rng.range(-0.177, 0.177));
            let q = Y.cross(d);
            let half = p + (d * 0.449 + Y * 0.143 + q * 0.134) * s;
            let mid = p + (d * 0.736 + Y * 0.057 + q * rng.range(-0.147, 0.271)) * s;
            let far = p + (d * rng.range(0.871, 1.293) - Y * 0.059 + q * 0.061) * s;
            let root = [
                (foot + Y * rng.range(0.131, 0.351) * s, s * 0.231),
                (half, 0.206 * s),
                (mid, 0.116 * s),
                (far, 0.031 * s),
            ];
            self.growth(&root, twist, 8, 1.);
            let blade = p + (d * 0.722 + q * 0.253) * s;
            self.blades(blade, 0.466 * s, 0.217 * s, twist + j as f32, pale);
        }
        // A scatter of apricot petals collects around the roots.
        for j in 0..51 {
            let d = rad(rng.angle());
            let q = p + d * s * rng.range(0.607, 1.514) + Y * rng.range(0.0091, 0.0213);
            let u = Y.cross(d) * rng.range(0.013, 0.027) * s;
            let t = (d + Y * rng.range(-0.312, 0.273)) * rng.range(0.021, 0.041) * s;
            let c = if pale {
                0x02f8caba
            } else if j % 5 == 0 {
                0x02ede3a6
            } else {
                0x02938447
            };
            self.poly(&[q - t, q - u, q + t, q + u], Y, tint(c, rng.range(0.86, 1.046)));
        }
        (bend, crown, twist)
    }
}
