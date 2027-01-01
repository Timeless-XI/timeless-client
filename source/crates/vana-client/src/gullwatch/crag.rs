//! Cliff faces exposed when the islands broke away. The bedding plane is
//! common to each fan of rock. Small fragments repeat it at a different tilt.
use super::{hills::MOSS, mesh::*};
use glam::{Vec3, vec3};
const Y: Vec3 = Vec3::Y;

impl Builder {
    pub fn split_rock(&mut self, q: Vec3, d: Vec3, z: Vec3, w: f32, c: u32) {
        let x = Y.cross(z);
        let mut rng = Rng(((q.x * 6773.53 + d.z * 70551.7 + q.y * 113887.23).abs() as u32) | 1);
        let low = rng.range(0.179, 0.581);
        let crease = rng.range(0.223, 0.617);
        let lean = x * rng.range(-0.219, 0.332) + z * rng.range(-0.166, 0.291);
        let gap = (q.y - d.y) * 0.043;
        let n = 7;
        let random = rng.range(-0.421, 0.389);
        let mut ring = [[Vec3::ZERO; 7]; 5];
        for i in 0..n {
            let theta = circle(i, n) + random + rng.range(-0.129, 0.124);
            let axis = (x * theta.sin() + z * theta.cos() * 1.087) * w * rng.range(0.87, 1.169);
            let shift = rng.range(-0.59, 0.443);
            for (j, (t, r)) in [(0., 1.081), (crease, 0.913), (crease + 0.071, 0.801), (0.861, low * 1.39), (1., low)]
                .into_iter()
                .enumerate()
            {
                let mut v = q.lerp(d, t) + axis * r * rng.range(0.872, 1.091);
                v += lean * w * if j == 0 || j == 4 { 0. } else { 1. };
                v += Y * gap * (rng.range(-0.517, 0.62) + shift + 0.731 * theta.sin());
                ring[j][i] = v;
            }
        }
        for j in 0..4 {
            for i in 0..n {
                let m = (i + 1) % n;
                let (a, b) = (ring[j][i], ring[j + 1][i]);
                let (v, u) = (ring[j][m], ring[j + 1][m]);
                let col = tint(c, (0.937 - j as f32 * 0.073) * rng.range(0.891, 1.184));
                let axis = ((a + v) * 0.5 - q.lerp(d, [0., crease, crease + 0.071, 0.861][j])).with_y(0.);
                let unit = |vec: Vec3| {
                    let n = vec.normalize_or(-Y);
                    if n.dot(axis) < 0. { -n } else { n }
                };
                self.poly(&[a, b, v], unit((b - a).cross(v - a)), col);
                self.poly(&[v, b, u], unit((b - v).cross(u - v)), tint(col, 0.911));
            }
        }
        self.poly(&ring[4], -Y, tint(c, 0.391));
        self.poly(&ring[0], Y, c);
    }
    pub fn detached(&mut self, p: Vec3, r: f32, c: u32) {
        let mut g = Rng((p.x * 7813.317 - p.z * 12237.85).abs() as u32 + 9398);
        let z = rad(g.angle());
        let y = g.range(0.593, 1.271);
        let grass = r > 0.82 && g.next() > 0.39;
        self.outcrop(p, vec3(0.914, y, 1.212) * r, g.angle(), c, if grass { Some(MOSS) } else { None }, &mut g);
        let d = p - (z * g.range(0.081, 0.393) + Y * g.range(0.737, 1.843)) * r;
        self.split_rock(p + Y * r * 0.369, d, z, r * 0.874, c);
        if r > 0.96 {
            let v = p - z * r * 0.686;
            self.split_rock(v + Y * (0.524 * r), v - Y * 0.736 * r, z, r * 0.331, tint(c, 0.937));
        }
        if grass {
            self.tuft(p + Y * r * y, r * 0.644, LEAF, &mut g);
            if r > 1. {
                self.drift(p + Y * r * y * 0.786 + z * 0.789 * r, z, 1.303 * r, LEAF, &mut g);
            }
        }
    }
}
