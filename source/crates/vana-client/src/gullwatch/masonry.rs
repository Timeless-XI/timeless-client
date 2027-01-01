//! The island's load-bearing stonework. All repeating motifs share the same
//! bronze waist, two separated nacre mouldings and a hairline of cold glass.
use super::{atelier::*, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
impl Builder {
    pub fn isle(&mut self, p: Vec3, r: f32, surface: u32, walk: bool, rng: &mut Rng) {
        let n = if r > 12. { 64 } else { 40 };
        if walk {
            self.walk.decks.push(Deck { a: p, b: p, width: r, round: true })
        }
        let h = 0.56 * r + 3.;
        let tip = p - Y * (h + 3.);
        self.cone(tip, r * 0.13, r * 0.92, h, 16, tint(ROCK, 0.68));
        for i in 0..n {
            let a = circle(i, n);
            let z = rad(a);
            let w = r * rng.range(0.04, 0.13);
            let q = p + z * r * rng.range(0.72, 0.89) - Y * 1.6;
            let d = q - z * r * rng.range(0.19, 0.87) - Y * rng.range(0.44, 1.37) * h;
            let c = tint(ROCK, rng.range(0.61, 1.26));
            self.split_rock(q, d, z, w * 1.211, c);
            if i % 5 == 0 {
                let v = tip + rad(a) * r * rng.range(0.48, 1.07) + Y * rng.range(-3., 5.);
                let k = rng.range(0.3, 1.35);
                self.detached(v, k, ROCK);
            }
        }
        self.cone(p - Y * 3.2, r * 0.87, r * 0.98, 1.57, n, SLATE);
        self.drum(p - Y * 1.64, r * 0.985, 1.36, n, STONE);
        self.cone(p - Y * 0.51, r * 0.98, r + 0.16, 0.37, n, PALE);
        self.drum(p - Y * 0.15, r + 0.18, 0.12, n, TRIM);
        self.drum(p - Y * 0.031, r, 0.031, n, surface);
        self.ring(p - Y * 1.49, r * 0.99, 0.13, 0.19, n, TRIM);
        self.ring(p - Y * 1.22, r * 0.989, 0.10, 0.08, n, GLOW);
        self.band(p + Y * 0.006, r - 0.78, 0.76, n, STONE);
        self.band(p + Y * 0.012, r - 0.86, 0.09, n, TRIM);
        for i in 0..16 {
            let a = circle(i, 16);
            let o = p + rad(a) * (r * 0.98);
            self.bx(o - Y * 1.14, vec3(0.7, 1.41, 0.57), a, PALE);
            self.bx(o - Y * 1.8, vec3(0.86, 0.21, 0.72), a, TRIM);
            self.cone(o - Y * 1.89, 0.35, 0.07, -1.1, 6, SLATE);
        }
    }
    pub fn crystal(&mut self, p: Vec3, r: f32, h: f32, c: u32) {
        self.cone(p, 0., r, h * 0.59, 6, c);
        self.cone(p + Y * (h * 0.59), r, 0., h * 0.41, 6, c);
    }
    pub fn lamp(&mut self, p: Vec3, s: f32, lit: bool) {
        self.walk.lamps.push((p + Y * 2.13 * s, if lit { 4.4 * s } else { 0. }));
        for (h, r, k, c) in [
            (0., 0.44, 0.17, SLATE),
            (0.17, 0.37, 0.15, TRIM),
            (0.32, 0.29, 0.18, STONE),
            (0.5, 0.16, 1.15, SLATE),
            (1.65, 0.24, 0.11, TRIM),
            (1.76, 0.39, 0.09, SLATE),
            (2.44, 0.37, 0.09, TRIM),
        ] {
            self.drum(p + Y * h * s, r * s, k * s, 8, c)
        }
        self.cone(p + Y * 2.53 * s, 0.45 * s, 0.08 * s, 0.39 * s, 8, TILE);
        self.crystal(p + Y * 2.87 * s, 0.085 * s, 0.32 * s, TRIM);
        for i in 0..4 {
            let o = p + rad(circle(i, 4) + PI * 0.25) * 0.271 * s;
            self.beam(o + 1.8 * Y * s, o + 2.46 * Y * s, 0.046 * s, TRIM);
        }
        let story = (p.z - 39.75).abs() < 0.04 && p.x.abs() < 4.2;
        self.brass_lantern(p, s, lit, story);
        if story {
            let q = p + Y * s * 2.139;
            // Embossed on each of the three story lanterns. The unlit one
            // is blue iron until the corresponding saved light is restored.
            for j in 0..4 {
                let d = rad(circle(j, 4));
                let x = Y.cross(d);
                self.panel(q + d * 0.357 * s, x * 0.149 * s, Y * 0.279 * s, paint(44), 1., 1.);
                for k in [-1., 1.] {
                    self.box_axes(q + (d * 0.353 + x * 0.149 * k) * s, x * 0.018 * s, Y * 0.281 * s, d * 0.02 * s, TRIM);
                    self.box_axes(
                        q + (d * 0.344 + Y * k * 0.286) * s,
                        x * 0.152 * s,
                        Y * 0.018 * s,
                        d * 0.032 * s,
                        SLATE,
                    );
                }
            }
        }
        self.frieze(p + Y * 0.541 * s, 0.166 * s, 0.264 * s, 8, BRAID, 4.);
        self.frieze(p + Y * 1.344 * s, 0.166 * s, 0.241 * s, 8, BRAID, 4.);
        self.block(p, 0.32 * s, 2.84 * s)
    }
    pub fn pier(&mut self, p: Vec3, s: f32) {
        self.drum(p, 0.37 * s, 0.15 * s, 8, SLATE);
        self.cone(p + Y * 0.15 * s, 0.3 * s, 0.18 * s, 0.82 * s, 8, STONE);
        self.drum(p + Y * 0.95 * s, 0.27 * s, 0.11 * s, 8, TRIM);
        self.cone(p + Y * 1.06 * s, 0.29 * s, 0.04 * s, 0.17 * s, 8, PALE);
        self.frieze(p + Y * 0.284 * s, 0.283 * s, 0.116 * s, 8, INLAY, 8.);
        self.drum(p + Y * 0.879 * s, 0.231 * s, 0.048 * s, 8, SLATE);
        self.drum(p + Y * 1.171 * s, 0.144 * s, 0.034 * s, 8, TRIM);
        self.crystal(p + Y * 1.178 * s, 0.086 * s, 0.158 * s, 0x03417775);
    }
    pub fn rail(&mut self, p: Vec3, r: f32, open: &[(f32, f32)], lanterns: bool) {
        let count = (((TAU * r / 3.4).ceil() as usize).div_ceil(4) * 4).max(8);
        let skip = |a: f32| open.iter().any(|&(angle, w)| ((a - angle + PI).rem_euclid(TAU) - PI).abs() * r < w);
        for i in 0..count {
            let a = circle(i, count);
            let b = circle(i + 1, count);
            let start = p + rad(a) * r;
            let end = p + rad(b) * r;
            if !skip(a) {
                // Match the pier base. These low obstacles let the camera pass above them.
                // Bridge lanterns are already in the lighting inventory. Use a
                // plain baluster where their housings would crowd each other.
                let lamp = lanterns && i % 5 == 1 && !self.walk.lamps.iter().any(|&(at, power)| {
                    power > 0. && (at - start).with_y(0.).length_squared() < 1.6 * 1.6
                        && (at.y - start.y).abs() < 3.
                });
                let radius = if lamp { 0.37 } else { 0.32 };
                for edge in 0..8 {
                    let corner = |j| start + rad(circle(j, 8)) * radius;
                    self.walk.rail_faces.push((corner(edge), corner(edge + 1)));
                }
                if lamp { self.lamp(start, 0.85, true) } else { self.pier(start, 1.) }
            }
            // Trim a partial bay back to the actual landing. Keep a
            // little extra room for the end post outside the stair width.
            let (mut start, mut end) = (start, end);
            if skip(a) && skip(b) { continue; }
            if skip(a) != skip(b) {
                let (mut inside, mut outside) = if skip(a) { (a, b) } else { (b, a) };
                for _ in 0..12 {
                    let mid = (inside + outside) * 0.5;
                    if skip(mid) { inside = mid; } else { outside = mid; }
                }
                let sense = if skip(a) { 1. } else { -1. };
                let foot = p + rad(outside + sense * 0.21 / r) * r;
                if skip(a) { start = foot; } else { end = foot; }
                if (end - start).dot(rad(b) - rad(a)) <= 0. || start.distance(end) < 0.61 { continue; }
                self.drum(foot, 0.127, 0.972, 12, SLATE);
                self.drum(foot + Y * 0.972, 0.157, 0.063, 12, TRIM);
            } else if skip((a + b) * 0.5) { continue; }
            // Players meet the inside face of the straight sill, even at a chord midpoint.
            // At the bookstall the lower pavement meets a projecting hillside.
            // Leave shoulder room at the rail and cap the short return at both ends.
            let inset = if p == super::islands::LETTER { 0.30 } else { 0.12 };
            let inward = (p - (start + end) * 0.5).normalize() * inset;
            if p == super::islands::LETTER {
                self.walk.rail_faces.push((start, start + inward));
                self.walk.rail_faces.push((end + inward, end));
            }
            self.walk.rail_faces.push((start + inward, end + inward));
            for (h, w, c) in [(0.13, 0.24, STONE), (0.52, 0.059, TRIM), (0.92, 0.10, SLATE)] {
                self.beam(start + Y * h, end + Y * h, w, c);
            }
            for j in 1..4 {
                let q = start.lerp(end, j as f32 * 0.25);
                self.beam(q + Y * 0.2, q + Y * 0.9, 0.051, TRIM)
            }
        }
    }
    // Catenary rib under each stepped span. Keep the soffit parallel to
    // the gradient at the crown, let each springer bury itself in the rock.
    fn viaduct(&mut self, a: Vec3, b: Vec3, w: f32) {
        let d = b - a;
        let u = d.with_y(0.).normalize();
        let len = d.with_y(0.).length();
        if len < 6.41 {
            return;
        }
        let n = if len > 10. { 28 } else { 18 };
        let span = w * 0.456;
        let x = Y.cross(u);
        let r = (0.244 * len).min(3.663);
        let curve = |i: usize| {
            let t = i as f32 / n as f32;
            let g = 2. * t - 1.;
            a + d * t - Y * (1.491 + r * ((g * 1.732).cosh() - 1.) / 1.914)
        };
        for j in 0..n {
            let p = curve(j);
            let q = curve(j + 1);
            let top = a + d * (j as f32 / n as f32) - Y * 0.92;
            let end = top + d / n as f32;
            self.face(&[p - x * span, q - x * span, q + x * span, p + x * span], if j % 2 == 0 { STONE } else { PALE });
            for k in [-1., 1.] {
                let side = x * k;
                let z = side * span;
                self.poly(&[p + z, q + z, end + z, top + z], side, SLATE);
                for (off, h, t, c) in
                    [(0.07, 0.135, 0.126, TRIM), (0.244, 0.28, 0.077, STONE), (0.41, 0.052, 0.108, TRIM)]
                {
                    self.box_axes((p + q) * 0.5 + z + Y * off, side * t, Y * (h * 0.5), (q - p) * 0.503, c);
                }
                let depth = top.y - p.y;
                if j % 2 == 1 && depth > 0.995 {
                    self.box_axes((top + p) * 0.5 + z, side * 0.087, Y * (depth * 0.5 - 0.116), u * 0.092, STONE);
                    self.box_axes(p + z + Y * 0.303, side * 0.136, Y * 0.124, u * 0.122, TRIM);
                }
            }
        }
        for k in [-1., 1.] {
            let side = x * k;
            let o = curve(n / 2) + side * (span + 0.102) + Y * 0.394;
            self.box_axes(o, u * 0.303, Y * 0.517, side * 0.142, PALE);
            self.panel(o + side * 0.149, u * 0.321, Y * 0.321, ROSACE, 1., 1.);
            self.box_axes(o - Y * 0.546, u * 0.326, Y * 0.057, side * 0.165, TRIM);
            self.cone(o - Y * 0.592, 0.249, 0.107, -0.296, 6, SLATE);
            self.cone(o - Y * 0.891, 0.111, 0.003, -0.274, 6, GLOW);
        }
    }
    pub fn bridge(&mut self, a: Vec3, b: Vec3, w: f32, steps: usize) {
        let f = (b - a).with_y(0.).normalize();
        let side = Y.cross(f);
        self.viaduct(a, b, w);
        // The upper island extends 1.11 yalms into the old span, plus
        // its 0.18 bronze lip. Finish the rise in front of that lip and
        // carry a level stone sill across it. Use the same two profiles
        // for the visible mesh, visitor, residents and collision export.
        let last = b;
        let b = if b.y > a.y + 0.05 { b - f * 1.338 } else { b };
        if b != last {
            let width = 0.5 * w;
            let ledge = (b + last) * 0.5;
            self.walk.decks.push(Deck { a: b - f * 0.008, b: last, width, round: false });
            self.box_axes(ledge - Y * 0.241, side * width, Y * 0.232, f * 0.671, SLATE);
            for i in 0..3 {
                let m = b + f * (0.223 + 0.446 * i as f32);
                super::footway::stair(self, m, i + steps, f, side, w, 0.446, f.x.atan2(f.z));
                for k in [-1., 1.] {
                    let q = m + Y * 0.017 + side * k * (width - 0.441);
                    self.panel(q, side * 0.156, -f * 0.219, if w > 4. { BRAID } else { INLAY }, 1., 1.);
                    self.box_axes(q - side * k * 0.176, side * 0.016, Y * 0.005, f * 0.219, TRIM);
                }
            }
        }
        self.walk.decks.push(Deck { a, b, width: w * 0.5, round: false });
        let d = b - a;
        let len = d.with_y(0.).length();
        let yaw = f.x.atan2(f.z);
        let slope = d.normalize().cross(side);
        let mid = (a + b) * 0.5;
        let recess = 0.025 + 0.5 * d.y.abs() / steps as f32;
        self.box_axes(mid - Y * (0.49 + recess), side * (w * 0.5 - 0.105), Y * 0.49, d * 0.5, SLATE);
        for i in 0..steps {
            let r = i as f32 / steps as f32;
            let s = a + d * (r + 0.5 / steps as f32);
            super::footway::stair(self, s, i, f, side, w, len / steps as f32, yaw);
            let half = len / steps as f32 * 0.485;
            for k in [-1., 1.] {
                let q = s + Y * 0.016 + side * k * (w * 0.5 - 0.441);
                self.panel(q, side * 0.156, -f * half, if w > 4.0 { BRAID } else { INLAY }, 1., 1.);
                self.bx(q - side * k * 0.176, vec3(0.029, 0.007, half * 2.), yaw, TRIM);
            }
            self.bx(s - Y * 0.02 - f * (len * 0.495 / steps as f32), vec3(w - 0.23, 0.049, 0.025), yaw, TRIM);
        }
        let count = (len / 3.2).ceil() as usize;
        for k in [-1., 1.] {
            let edge = side * (w * 0.5 - 0.07) * k;
            for (h, r, th, c) in [
                (-0.31, 0.31, 0.94, PALE),
                (-0.72, 0.38, 0.12, TRIM),
                (0.12, 0.29, 0.10, SLATE),
                (0.48, 0.07, 0.07, TRIM),
                (0.93, 0.12, 0.12, TRIM),
            ] {
                self.box_axes(mid + edge + Y * h, side * (r * 0.5), slope * (th * 0.5), d * 0.5, c);
            }
            for i in 0..=count {
                let o = a + d * (i as f32 / count as f32) + edge;
                if (i == 0 || i == count) && w > 4.5 {
                    self.lamp(o, 1.08, true)
                } else {
                    self.pier(o, 1.)
                }
                if i > 0 {
                    let e = o - d / (2. * count as f32);
                    self.crystal(e + Y * 0.2, 0.13, 0.63, TRIM);
                    self.parapet(e, d / count as f32, k);
                }
            }
        }
    }
    pub fn column(&mut self, p: Vec3, r: f32, h: f32) {
        self.block(p, r * 1.28, h);
        self.drum(p, 1.57 * r, 0.36 * r, 8, SLATE);
        self.cone(p + Y * 0.36 * r, 1.43 * r, 1.13 * r, 0.7 * r, 8, PALE);
        self.drum(p + Y * r, 1.25 * r, 0.24 * r, 12, TRIM);
        self.cone(p + Y * 1.24 * r, r, 0.84 * r, h - 2.5 * r, 12, STONE);
        self.frieze(p + Y * r * 1.78, 1.028 * r, 0.38 * r, 24, BRAID, 12.);
        let cap = p + Y * h;
        self.cone(cap - 1.4 * r * Y, 0.88 * r, 1.44 * r, 1.2 * r, 12, PALE);
        self.drum(cap - Y * 0.45 * r, 1.48 * r, 0.46 * r, 12, SLATE);
        for (e, c) in
            [(1.42 * r, SLATE), (1.6 * r, GLOW), (h - 1.49 * r, TRIM), (h - 1.32 * r, GLOW), (h - 0.26 * r, TRIM)]
        {
            self.drum(p + Y * e, r * if e > h - 0.5 * r { 1.53 } else { 1.05 }, r * 0.14, 12, c);
        }
        for i in 0..6 {
            let a = circle(i, 6);
            self.beam(p + rad(a) * r + Y * r * 1.65, cap + rad(a) * 0.84 * r - Y * 1.55 * r, 0.085 * r, PALE);
        }
    }
    pub fn arch(&mut self, p: Vec3, a: f32, r: f32, h: f32, s: f32) {
        let x = rad(a + PI * 0.5);
        for k in [-1., 1.] {
            self.column(p + k * x * r, 0.54 * s, h)
        }
        let q = p + h * Y;
        for (dr, w, th, c) in [
            (-0.52, 0.14, 0.69, TRIM),
            (-0.38, 0.62, 0.91, STONE),
            (0.24, 0.19, 0.99, SLATE),
            (0.43, 0.07, 0.87, GLOW),
            (0.5, 0.18, 0.96, PALE),
        ] {
            self.arc(q, x, Y, r + dr * s, r + (dr + w) * s, th * s, -PI * 0.5, PI, 32, c)
        }
        for i in 1..12 {
            let ang = PI * (i as f32 / 12. - 0.5);
            let u = x * ang.sin() + Y * ang.cos();
            let v = x * ang.cos() - Y * ang.sin();
            self.box_axes(q + r * u, u * s * 0.52, v * s * 0.047, rad(a) * s * 0.51, TRIM);
        }
        for k in [-1., 1.] {
            let centre = q + rad(a) * (k * 0.479 * s);
            for i in 0..48 {
                let d = |j: usize| x * (PI * (j as f32 / 48. - 0.5)).sin() + Y * (PI * (j as f32 / 48. - 0.5)).cos();
                let (u, v) = (d(i), d(i + 1));
                let l = i as f32 * 0.5;
                let h = l + 0.5;
                let (inner, outer) = (r - 0.337 * s, r + 0.192 * s);
                self.mapped(
                    &[centre + u * inner, centre + v * inner, centre + v * outer, centre + u * outer],
                    rad(a) * k,
                    BRAID,
                    &[[l, 1.], [h, 1.], [h, 0.], [l, 0.]],
                );
            }
            let apex = centre + Y * r + rad(a) * k * 0.16 * s;
            self.panel(apex, x * 0.34 * s, Y * 0.34 * s, ROSACE, 1., 1.);
        }
        let top = q + Y * r;
        self.bx(top, vec3(0.74, 1.53, 1.21) * s, a, SLATE);
        for k in [-1., 1.] {
            self.crystal(top + rad(a) * 0.62 * s * k - Y * 0.49 * s, 0.26 * s, 1.11 * s, GLOW);
        }
        self.crystal(top + Y * 0.54 * s, 0.29 * s, 1.21 * s, TRIM);
    }
    pub fn compass(&mut self, p: Vec3, r: f32) {
        self.band(p, r * 0.82, r * 0.19, 64, SLATE);
        self.border(p + Y * 0.005, r * 0.855, r * 0.11, 96, BRAID, 48.);
        self.border(p + Y * 0.004, r * 0.465, r * 0.057, 96, INLAY, 48.);
        self.band(p + Y * 0.005, r * 0.529, r * 0.006, 96, TRIM);
        for (a, b, c) in [
            (0.79, 0.018, TRIM),
            (0.84, 0.013, TRIM),
            (0.97, 0.012, TRIM),
            (1.02, 0.017, TRIM),
            (0.44, 0.01, TRIM),
            (0.22, 0.025, TRIM),
        ] {
            self.band(p + Y * 0.003, r * a, r * b, 64, c)
        }
        for i in 0..48 {
            let a = circle(i, 48);
            let z = rad(a);
            let x = Y.cross(z);
            let q = p + 0.009 * Y;
            let w = if i % 4 == 0 { 0.018 } else { 0.006 };
            self.poly(
                &[q + z * r * 0.86 - x * r * w, q + z * r * 0.95, q + z * r * 0.86 + x * r * w],
                Y,
                if i % 4 == 0 { GLOW } else { TRIM },
            );
            if i % 6 == 0 {
                let tip = q + z * r * if i % 12 == 0 { 0.775 } else { 0.56 };
                self.poly(&[q, tip, q + r * (z * 0.23 + x * 0.102)], Y, TRIM);
                self.poly(&[q, tip, q + r * (z * 0.23 - x * 0.102)], Y, SLATE);
            }
        }
    }
}
