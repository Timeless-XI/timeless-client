//! Gardeners have colonised the edges of the old instruments. White flowers,
//! blue fruit and trailing leaves distinguish maintained and forgotten paths.
use super::{islands::*, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const WHITE: u32 = 0x13ffffe9;
const MINT: u32 = 0x087ca861;
const PINK: u32 = 0x13e7a398;
const BLOOM: u32 = 0x17fff7d7;
impl Builder {
    fn foliage(&mut self, p: Vec3, r: f32, col: u32, rng: &mut Rng) {
        let mut last = Vec3::ZERO;
        for i in 0..9 {
            let a = circle(i, 8);
            let q = p + rad(a) * r * rng.range(0.52, 0.79) + Y * r * rng.range(-0.09, 0.15);
            if i != 0 {
                let c = tint(col, rng.range(0.76, 1.09));
                let top = p + Y * r * 0.368;
                let low = p - Y * r * 0.058;
                let st = [[0.5, 36.], [0., 37.], [1., 37.]];
                self.mapped(&[top, last, q], (last - top).cross(q - top).normalize_or(Y), c, &st);
                self.mapped(&[low, q, last], (q - low).cross(last - low).normalize_or(-Y), tint(c, 0.931), &st);
            }
            last = q
        }
        for j in 0..98 {
            let a = rng.angle();
            let d = rad(a);
            let x = Y.cross(d) * rng.range(0.15, 0.37) * r;
            let u = rng.range(0.08, 0.84);
            let o = p + d * u * r + Y * r * ((1. - u) * 0.45 + rng.range(-0.08, 0.26));
            let e = d * r * rng.range(0.34, 0.62) - Y * r * rng.range(0.06, 0.56);
            let c = tint(col, rng.range(0.74, 1.35));
            // Overlapping sprays break up the underside without billboarding.
            let turn = (j as f32 * 17.15 + o.z).sin();
            let w = x * 0.941 + Y * x.length() * turn * 0.703;
            let f = e + Y * turn * r * 0.173;
            self.spray(o, w, f, (d + Y * (1.21 + turn * 0.59)).normalize(), c);
            if j % 3 == 0 {
                self.spray(
                    o - Y * 0.197 * r,
                    w * 0.821,
                    e * 0.719 - Y * r * 0.103,
                    (d + Y * 0.669).normalize(),
                    tint(c, 0.862),
                );
            }
        }
    }
    pub fn tree(&mut self, p: Vec3, s: f32, pale: bool, rng: &mut Rng) {
        self.block(p, 0.51 * s, 3.94 * s);
        let (bend, crown, twist) = self.trunk(p, s, pale);
        for i in 0..9 {
            let d = rad(circle(i, 9) + rng.range(-0.28, 0.28) + twist);
            let low = i % 2 == 0;
            let h = if low { bend } else { crown };
            let q = h + (d * rng.range(0.76, 1.31) + Y * rng.range(0.58, 1.48)) * s;
            let end = q + (d * rng.range(0.67, 1.4) + Y * rng.range(0.17, 1.07)) * s;
            self.bough(h, q, end, 0.188 * s, twist + i as f32);
            let color = if pale {
                if low { 0x08bc999b } else { PINK }
            } else if low {
                LEAF
            } else {
                MINT
            };
            self.foliage(end, s * rng.range(1.06, 1.63), color, rng);
            let alt = q + Y * 1.1 * s - Y.cross(d) * 0.65 * s;
            self.bough(q, q.lerp(alt, 0.541) + d * 0.166 * s, alt, 0.103 * s, twist + i as f32 + 3.471);
            self.foliage(alt, s * rng.range(0.72, 1.1), tint(color, 1.23), rng);
            for j in 0..4 {
                let o = end + d * s * 0.81 + Y.cross(d) * s * rng.range(-0.66, 0.66);
                let len = s * rng.range(0.37, 1.61);
                let leaf = if (i + j) % 4 == 0 { WHITE } else { tint(color, 1.09) };
                for k in 0..5 {
                    let leaf_q = o - Y * len * (k as f32 / 5.) + d * 0.061 * (k as f32 * 0.78).sin();
                    let x = rad(rng.angle()) * (0.175 - 0.022 * k as f32) * s;
                    if k == 0 || k == 2 {
                        let u = Y.cross(d + rad((k as f32 + 1.) * 1.173) * 0.31);
                        let v = (u + x * 2.1).normalize_or(u);
                        let width = (0.102 * s + 0.107 * len) * (1. - 0.137 * k as f32);
                        let drop = 0.728 * len;
                        self.spray(leaf_q, v * width, -Y * drop + d * 0.073, (d + Y).normalize(), leaf);
                        if k == 0 && leaf == WHITE {
                            self.spray(
                                leaf_q + d * 0.054,
                                d * width * 0.877,
                                -Y * drop * 0.869 + v * 0.11,
                                (v + Y).normalize(),
                                leaf,
                            )
                        }
                    }
                }
            }
        }
        self.foliage(crown + Y * 2.23 * s, 1.75 * s, if pale { 0x13ffd6c0 } else { 0x089ab85f }, rng)
    }
    pub fn tuft(&mut self, p: Vec3, s: f32, col: u32, rng: &mut Rng) {
        for i in 0..9 {
            let d = rad(circle(i, 9) + rng.range(-0.3, 0.3));
            let x = Y.cross(d) * s * rng.range(0.03, 0.105);
            let mid = p + (d * rng.range(0.15, 0.31) + Y * rng.range(0.2, 0.45)) * s;
            let tip = mid + d * rng.range(0.18, 0.46) * s + Y * rng.range(-0.1, 0.22) * s;
            let c = tint(col, rng.range(0.7, 1.24));
            self.poly(&[p, mid - x, mid + x], (Y - d).normalize(), tint(c, 0.86));
            self.poly(&[mid + x, mid - x, tip], (Y + d * 0.41).normalize(), c)
        }
    }
    pub fn flower(&mut self, p: Vec3, s: f32, c: u32, rng: &mut Rng) {
        let head = p + Y * rng.range(0.3, 0.7) * s + rad(rng.angle()) * s * 0.12;
        let d = rad(rng.angle());
        let u = (Y + d * 0.74).normalize();
        let v = Y.cross(d);
        let w = u.cross(v);
        let special = c == BLOOM;
        let stem = if special { 0x17458052 } else { LEAF };
        for x in [v, d] {
            let h = x * 0.005 * s;
            self.poly(&[p - h, p + h, head + h, head - h], x.cross(Y), stem);
        }
        if special {
            // Curved white-star petals have a blue throat, a raised rib
            // and a folding outer edge. All parts share the planting mask.
            for i in 0..5 {
                let a = circle(i, 5);
                let out = v * a.sin() + w * a.cos();
                let x = u.cross(out);
                let d = rad(a);
                let n = Y.cross(d);
                let start = p.lerp(head, 0.06 + i as f32 * 0.071);
                let mid = start + (d * 0.091 + Y * 0.114) * s;
                for k in [-1., 1.] {
                    let end = start + (d * 0.204 + Y * (0.176 + i as f32 * 0.012)) * s;
                    self.poly(
                        &[mid, start, mid + n * 0.036 * k * s, end],
                        Y,
                        if k > 0. { 0x176d9855 } else { 0x17478651 },
                    );
                    let point = |t: f32, v: f32| {
                        let width = (0.008 + 0.054 * (PI * t.powf(1.33)).sin()) * k * v;
                        head + (out * 0.131 * t + x * width + u * (0.056 * (PI * 0.656 * t).sin() - 0.011 * v * t)) * s
                    };
                    for j in 0..4 {
                        let h = j as f32 * 0.25;
                        let q = h + 0.25;
                        let n = (u + out * (0.66 * h - 0.51) + x * k * 0.072).normalize();
                        self.mapped(
                            &[point(h, 0.), point(h, 1.), point(q, 1.), point(q, 0.)],
                            n,
                            c,
                            &[[h, 0.], [h, k], [q, k], [q, 0.]],
                        );
                    }
                }
                let z = head + out * 0.016 * s + u * 0.031 * s;
                self.poly(&[head + out * 0.008 * s, z + x * 0.006 * s, z - x * 0.006 * s], u, 0x17ffc754);
            }
            self.cone(head, 0.026 * s, 0.014 * s, 0.024 * s, 8, 0x17ffd063);
        } else {
            for i in 0..5 {
                let a = circle(i, 5);
                let out = v * a.sin() + w * a.cos();
                let x = u.cross(out);
                let q = head + (out * 0.086 + u * 0.042) * s;
                let tip = head + (out * 0.14 + u * 0.031) * s;
                let width = x * 0.038 * s;
                for k in [-1., 1.] {
                    let lip = q + width * k - u * 0.014 * s;
                    self.poly(
                        &[head, lip, tip, q],
                        (u + out * 0.24 + x * k * 0.17).normalize(),
                        tint(c, 0.94 + 0.07 * k),
                    );
                }
            }
            for i in 0..5 {
                let pt = |j: usize| head + (v * circle(j, 5).cos() + w * circle(j, 5).sin()) * 0.026 * s;
                self.poly(&[pt(i), pt(i + 1), head + u * 0.027 * s], u, 0x13f5bb56);
            }
        }
    }
    pub fn planter(&mut self, p: Vec3, r: f32, tree: bool, pale: bool, rng: &mut Rng) {
        self.block(p, r, 0.47);
        self.drum(p, r, 0.13, 24, SLATE);
        self.cone(p + Y * 0.13, r * 0.91, r, 0.21, 24, STONE);
        self.drum(p + Y * 0.34, r, 0.071, 24, TRIM);
        self.drum(p + Y * 0.413, r * 0.94, 0.021, 24, GRASS);
        if tree {
            self.tree(p + Y * 0.42, 0.55 * r, pale, rng)
        }
        for _ in 0..(r * r * 10.) as usize {
            let d = rad(rng.angle());
            let q = p + d * r * rng.range(0.2, 0.96) + Y * 0.44;
            self.tuft(q, rng.range(0.43, 0.97), if pale { 0x0868a984 } else { MINT }, rng);
            self.flower(q, rng.range(0.38, 1.09), if pale { WHITE } else { 0x13f9ce82 }, rng)
        }
    }
    pub fn bench(&mut self, p: Vec3, a: f32) {
        let z = rad(a);
        let x = Y.cross(z);
        self.wall(p, 2.72, 0.72, 1.21, a);
        for i in [-1., 1.] {
            let q = p + x * i * 1.06;
            self.bx(q + Y * 0.23, vec3(0.28, 0.46, 0.69), a, STONE);
            self.beam(q - z * 0.29 + Y * 0.26, q - z * 0.41 + Y * 1.28, 0.092, TRIM);
        }
        for i in 0..4 {
            self.bx(p + Y * 0.49 + z * (i as f32 - 1.5) * 0.18, vec3(2.71, 0.11, 0.164), a, WOOD);
            self.bx(
                p + Y * (0.72 + i as f32 * 0.16) - z * (0.29 + 0.021 * i as f32),
                vec3(2.71, 0.137, 0.088),
                a,
                tint(WOOD, 1.2),
            )
        }
    }
}
pub fn build(b: &mut Builder, rng: &mut Rng) {
    for k in [-1., 1.] {
        b.planter(QUAY + vec3(k * 6.3, 0., 1.36), 1.53, true, false, rng);
        b.planter(QUAY + vec3(k * 4.45, 0., -6.08), 1.2, false, true, rng);
        for j in [-1., 1.] {
            let p = GREEN + vec3(k * 11.78, 0., j * 9.91);
            b.planter(p, 2.59, true, j > 0., rng);
            b.planter(GREEN + vec3(k * 13.6, 0., j * 5.28), 1.18, false, false, rng);
            b.bench(GREEN + vec3(k * 10.2, 0., j * 5.71), if j > 0. { PI } else { 0. });
        }
        b.planter(RISE + vec3(k * 7.13, 0., -5.1), 1.19, false, true, rng);
    }
    // A bend around the raised bed keeps the main path walkable.
    let apron = GARDEN + Y * 0.016;
    b.drum(GARDEN, 3.6, 0.023, 48, ROAD);
    b.border(apron + Y * 0.009, 3.041, 0.286, 48, super::atelier::INLAY, 44.);
    let mut stones = Vec::new();
    for a in [-PI * 0.5, (-14f32).atan2(-26.), (-9f32).atan2(31.), (9f32).atan2(-26.)] {
        let d = rad(a);
        let x = Y.cross(d);
        let at = |r: f32| {
            let bend = if d.z > 0. { 2.78 * (-0.09 * (r - 4.68).powi(2)).exp() } else { 0. };
            GARDEN + d * r + x * bend
        };
        for j in 0..13 {
            let r = 2.86 + j as f32 * 0.829;
            let (p, q) = (at(r), at(r + 0.829));
            let wide = if d.z > 0. { 0.943 } else { 1.153 };
            // ROAD already supplies its own stone joints in world coordinates.
            // One continuous strip avoids a second, oblique grid of dark edges.
            let corners = |u: f32, v: f32, h: f32| {
                let a = p + Y * h;
                let e = q + Y * h;
                [a + x * u, a + x * v, e + x * v, e + x * u]
            };
            b.poly(&corners(-wide, wide, 0.036), Y, ROAD);
            stones.push((p, q, wide + 0.55));
            for k in [-1., 1.] {
                let edge = corners(k * wide, k * (wide + 0.194), 0.042);
                b.poly(&edge, Y, tint(STONE, 0.827));
                b.face(&[edge[1], edge[2], edge[2] - Y * 0.063, edge[1] - Y * 0.063], STONE);
                b.mapped(
                    &corners(k * (wide + 0.02), k * (wide + 0.172), 0.045),
                    Y,
                    super::atelier::INLAY,
                    &[[0., 0.], [1., 0.], [1., 4.], [0., 4.]],
                );
            }
        }
    }
    for (x, z, h, pale) in [
        (6.7, 3.1, 1.74, true),
        (6., -7.4, 1.18, false),
        (-7.38, 5.44, 1.25, true),
        (-6.2, -6., 1.1, false),
        (2., 9.3, 0.88, false),
    ] {
        b.tree(GARDEN + vec3(x, 0., z), h, pale, rng);
    }
    let bed = GARDEN + vec3(-1.25, 0., 4.8);
    b.block(bed, 1.13, 0.46);
    b.drum(bed, 1.16, 0.22, 24, STONE);
    b.ring(bed + Y * 0.26, 1.06, 0.19, 0.11, 24, TRIM);
    b.drum(bed + Y * 0.21, 1., 0.042, 36, 0x0c52372a);
    b.frieze(bed + Y * 0.035, 1.168, 0.158, 24, super::atelier::BRAID, 24.);
    b.border(bed + Y * 0.318, 0.986, 0.159, 36, super::atelier::INLAY, 36.);
    let label = bed + vec3(-0.31, 0.361, -1.056);
    b.box_axes(label, Vec3::X * 0.219, Y * 0.091, Vec3::Z * 0.041, SLATE);
    b.panel(label - Vec3::Z * 0.044, -Vec3::X * 0.203, Y * 0.082, super::atelier::paint(42), 1., 1.);
    for _ in 0..42 {
        b.flower(bed + rad(rng.angle()) * rng.range(0., 0.91) + Y * 0.25, 1.21, BLOOM, rng);
    }
    b.bench(GARDEN + vec3(4., 0., 5.21), -2.);
    for (p, r, n) in [(GARDEN, 12.9, 548), (MEADOW, 8.3, 188), (HOLLOW, 8.3, 117)] {
        for i in 0..n {
            let q = p + rad(rng.angle()) * rng.range(2.36, r);
            if (q - bed).length() < 1.43 || p == GARDEN && (q.distance_squared(p) < 4.0 * 4.0
                || stones.iter().any(|&(a, b, clearance)| {
                    let v = b - a;
                    let t = ((q - a).dot(v) / v.length_squared()).clamp(0., 1.);
                    q.distance_squared(a + v * t) < clearance * clearance
                })) {
                continue;
            }
            // Avelain has worn a patch in the meadow. Move the stem,
            // tuft and petals together. Keep the same draws for the entire garden.
            let patch = MEADOW + vec3(-2.19, 0., 2.03);
            let diff = q - patch;
            let q = if p == MEADOW && diff.length_squared() < 0.93 {
                patch + diff.normalize_or(Vec3::X) * (0.779 + diff.length() * 0.213)
            } else {
                q
            };
            let bench = MEADOW + vec3(-3., 0., 3.);
            let front = rad(2.4);
            let offset = q - bench;
            let q = if p == MEADOW && offset.dot(Y.cross(front)).abs() < 1.68 && offset.dot(front).abs() < 0.87 {
                q - front * (offset.dot(front) + 0.94 + offset.dot(front).abs() * 0.6)
            } else { q };
            // Keep the shell's inlay clear without perturbing the seeded layout.
            let ear = HOLLOW + vec3(1.75, 0., 1.15);
            let q = if p == HOLLOW && q.distance_squared(ear) < 2.1 * 2.1 {
                ear + (q - ear).normalize_or(Vec3::X) * 2.12
            } else {
                q
            };
            let size = 0.781 + 0.186 * (q.z * 3.71 + q.x).sin();
            b.blades(q, 0.537 * size, 0.264 * size, q.x + 1.86 * q.z, i % 7 == 3);
            b.tuft(q, rng.range(0.25, 0.68), if i % 3 == 0 { MINT } else { LEAF }, rng);
            if i % 2 == 0 {
                b.flower(q, rng.range(0.61, 1.06), if i % 5 == 0 { PINK } else { WHITE }, rng)
            }
        }
    }
    b.tree(MEADOW + vec3(-4.6, 0., 0.), 1.13, true, rng);
    b.tree(MEADOW + vec3(5.41, 0., -3.72), 0.74, false, rng);
    b.arch(MEADOW + Vec3::Z * 5., 0., 2.9, 3.8, 1.2);
    b.bench(MEADOW + vec3(-3., 0., 3.), 2.4);
    super::caliper::build(b, rng);
    // Trails of green hanging beneath the island lips.
    for (p, r) in [
        (QUAY, 12.),
        (GREEN, 20.),
        (RISE, 14.),
        (MARKET, 14.),
        (TIDE, PROMENADE),
        (LETTER, PROMENADE),
        (GARDEN, 14.),
        (HOLLOW, 9.),
        (MEADOW, 9.),
    ] {
        for _ in 0..42 {
            let a = rng.range(0., TAU);
            let dir = rad(a);
            let side = Y.cross(dir);
            let q = p + dir * (r + 0.23) - Y * 0.17;
            let len = rng.range(1., 5.05);
            if b.walk.decks.iter().any(|d| !d.round && d.floor(flat(q), -0.61).is_some()) {
                continue;
            }
            for k in 0..19 {
                let f = k as f32 / 19.;
                let c = q - Y * f * len + side * 0.19 * (5. * f).sin();
                let w = side * rng.range(0.09, 0.36) * (1. - f * 0.72);
                b.spray(c, w, -Y * 0.58 + dir * 0.06, (dir + Y).normalize(), tint(LEAF, rng.range(0.82, 1.61)))
            }
        }
    }
}
