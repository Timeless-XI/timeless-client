//! Family details for the houses and the working quay.
use super::{mesh::*, ornament::*};
use glam::Vec3;
const Y: Vec3 = Vec3::Y;
const BARK: u32 = 0x0e503728;
const IRON: u32 = 0x043e4848;
const LIME: u32 = 0x02c6b89e;
const BRASS: u32 = 0x03b68955;
const ACQUA: u32 = 0x0e3b665e;

impl Builder {
    pub fn lodging(&mut self, p: Vec3, x: Vec3, y: Vec3) {
        let f = x.cross(y).normalize_or(Vec3::Z);
        let seed = (p.x * 151.54 + p.z * 118.23 + p.y * 26.917).abs().fract();
        // Proper reveal, one light source per window, thin brass quarter
        // beads. The warm pane can be dark even next to an occupied home.
        let key = (seed * 219.).floor() as u32 + 8;
        let color = 0xe7000000 | (key << 16) | 0x5e71;
        self.panel(p, x, y, color, 1., 1.);
        let w = x.normalize();
        let u = y.normalize();
        let third = p - y * 0.377;
        for k in [-1., 1.] {
            let side = p + x * k;
            self.box_axes(side, w * 0.062, y + u * 0.049, f * 0.107, BARK);
            self.box_axes(side - w * 0.037 * k + f * 0.071, w * 0.041, y, f * 0.013, IRON);
            self.box_axes(p + y * k, x + w * 0.116, u * 0.047, f * 0.126, OAK);
            self.box_axes(p + y * k + f * 0.126, x + w * 0.06, u * 0.016, f * 0.026, BRASS);
        }
        self.box_axes(third + f * 0.042, x, u * 0.037, f * 0.048, OAK);
        self.box_axes(p + f * 0.049, w * 0.028, y, f * 0.049, OAK);
        if seed > 0.44 {
            self.box_axes(p + y * 0.392 + f * 0.033, x, u * 0.022, f * 0.028, IRON);
            for hand in [-1., 1.] {
                let q = p + x * 0.51 * hand;
                self.box_axes(q + f * 0.022, w * 0.014, y, f * 0.029, IRON);
            }
        } else {
            for side in [-1., 1.] {
                self.pin(third + x * 0.87 * side + f * 0.094, f * 0.031, 0.026, BRASS);
            }
        }
        if key > 48 {
            self.walk.lamps.push((p + f * 0.432, 2.144 + 0.844 * seed));
        }
    }
    pub fn shutters(&mut self, q: Vec3, f: Vec3, h: f32, w: f32, hand: f32) {
        let seed = (q.x * 15.18 + q.y * 3.551 + q.z * 71.178).abs().fract();
        let x = Y.cross(f);
        let angle = 0.14 + seed * 0.649;
        let span = x * hand * angle.cos() + f * angle.sin();
        let outward = f * angle.cos() - x * hand * angle.sin();
        let o = q + span * w * 0.413 + f * 0.202;
        let col = if seed < 0.217 {
            0x0e8c5941
        } else if seed < 0.568 {
            0x0e486270
        } else {
            ACQUA
        };
        self.box_axes(o, span * w * 0.403, Y * h * 0.497, outward * 0.041, col);
        for s in [-1., 1.] {
            self.box_axes(
                o + span * w * s * 0.367 + outward * 0.049,
                span * w * 0.053,
                Y * h * 0.52,
                outward * 0.038,
                tint(col, 0.73),
            );
            let r = o + Y * h * s * 0.467 + outward * 0.039;
            self.box_axes(r, span * w * 0.379, Y * 0.056, outward * 0.046, tint(col, 0.761));
            let t = r - Y * h * s * 0.082 + outward * 0.053;
            self.box_axes(t - span * w * 0.073, span * w * 0.376, Y * 0.018, outward * 0.018, IRON);
            self.pin(t + outward * 0.013 + span * w * 0.177, outward * 0.016, 0.021, BRASS);
            let axle = q + Y * h * s * 0.378 + f * 0.187;
            self.drum(axle - Y * 0.093, 0.043, 0.186, 6, IRON);
            self.drum(axle + Y * 0.081, 0.051, 0.028, 6, BRASS);
        }
        for j in 0..9 {
            let pos = o + outward * 0.056 + Y * h * ((j as f32 - 4.) * 0.076);
            self.box_axes(
                pos,
                span * w * 0.321,
                Y * 0.036 - outward * 0.027,
                outward * 0.017 + Y * 0.011,
                tint(col, 0.914 + (j % 3) as f32 * 0.091),
            );
        }
    }
    pub fn fanlight(&mut self, p: Vec3, x: Vec3, f: Vec3, w: f32, style: usize) {
        let a = f.x.atan2(f.z);
        let n = if style == 0 { 11 } else { 9 };
        let arc = |i: usize| {
            let u = std::f32::consts::PI * (i as f32 / n as f32 - 0.5);
            x * u.sin() + Y * u.cos()
        };
        let height = if style == 1 { 1.094 } else { 0.946 };
        for i in 0..n {
            let d = arc(i);
            let e = arc(i + 1);
            let span = |v: Vec3| v.with_y(v.y * height);
            let inner = w * 0.944;
            let outer = if i == n / 2 { w + 0.243 } else { w + 0.171 };
            let v = p + f * 0.043;
            let gap = (e - d) * 0.009;
            self.ashlar(
                [
                    v + (span(d) + gap) * inner,
                    v + (span(e) - gap) * inner,
                    v + (span(e) - gap) * outer,
                    v + (span(d) + gap) * outer,
                ],
                f * if i == n / 2 { 0.146 } else { 0.118 },
                tint(LIME, 0.871 + 0.044 * ((5 * i) % 6) as f32),
            );
            self.poly(
                &[p, p + span(d) * inner, p + span(e) * inner],
                f,
                if i % 2 == 0 { 0x0435414a } else { 0x0431373e },
            );
            self.beam(p + span(d) * inner + f * 0.116, p + span(e) * inner + f * 0.116, 0.041, BRASS);
            if i % 2 == 1 {
                self.beam(p + f * 0.021, p + span(d) * inner + f * 0.021, 0.023, 0x03aa8d69);
            }
        }
        let nail = p + Y * (w + 0.096) * height;
        self.pin(nail + f * 0.163, f * 0.067, 0.065, BRASS);
        let keystone = p + f * 0.237 + Y * 0.126;
        self.course(keystone - Y * 0.223, a, 0.207, w * 0.521, 0.117, 0.026, IRON);
        self.pin(keystone - Y * 0.032 - f * 0.028, f * 0.097, w * 0.204, IRON);
        self.arc(keystone - Y * 0.032 + f * 0.051, x, Y, w * 0.194, w * 0.237, 0.061, 0., 6.283185, 32, BRASS);
        if style == 0 {
            super::asterism::seal(self, keystone - Y * 0.036 + f * 0.085, f, x, Y, w * 0.161);
        } else {
            self.pin(
                keystone - Y * 0.031 + f * 0.066,
                f * 0.053,
                w * 0.127,
                if style == 1 { 0x03639889 } else { HONEY },
            );
        }
    }
}
