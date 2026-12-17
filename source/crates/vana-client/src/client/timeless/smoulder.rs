//! Timeless XI: the Barkback's bark burns (its element ranks have Fire at -2: bark and moss catch). A fire spell that
//! lands on him leaves him smouldering for a few seconds: grey smoke curling up off his back, embers drifting up and
//! winking out, and the cracks of his bark glowing like coals (`glow`, drawn through zone.wgsl `ready_glow` with the
//! readying's glow). Another fire spell while he smoulders starts it again (client/mod.rs custom_hits).
//!
//! Everything is worked out from the clock each frame (render/mud.rs draws it).

use super::mud::Seen;
use crate::render::mud::{Bit, Kind};
use glam::Vec3;

/// How long he smoulders, and how long the smoke takes to thin out at the end.
const LASTS: f32 = 5.0;
const THIN: f32 = 2.0;

const SMOKE: [f32; 3] = [0.36, 0.35, 0.34];
const EMBER: [f32; 3] = [1.0, 0.45, 0.12];

#[derive(Default)]
pub struct Smoulder {
    burning: Vec<(u32, f32)>,
}

fn rnd(seed: u32, i: u32) -> f32 {
    let mut x = seed ^ i.wrapping_mul(0x9e37_79b9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Smoulder {
    /// A fire spell landed on `id` at `at` (now, or when its blow lands).
    pub fn hit(&mut self, at: f32, id: u32) {
        self.burning.retain(|b| b.0 != id);
        self.burning.push((id, at));
    }

    /// How strongly `id` smoulders now (0..1).
    fn strength(at: f32, now: f32) -> f32 {
        let t = now - at;
        if t < 0.0 {
            return 0.0;
        }
        smooth(0.0, 0.3, t) * (1.0 - smooth(LASTS - THIN, LASTS, t))
    }

    /// How brightly the cracks of `id`'s bark glow now, flickering like coals.
    pub fn glow(&self, id: u32, now: f32) -> f32 {
        self.burning
            .iter()
            .filter(|b| b.0 == id)
            .map(|&(_, at)| {
                let t = now - at;
                Self::strength(at, now) * (0.65 + 0.2 * (t * 11.0).sin() * (t * 7.3).cos() + 0.15 * (t * 3.1).sin())
            })
            .fold(0.0, f32::max)
    }

    pub fn ids(&self) -> Vec<u32> {
        self.burning.iter().map(|b| b.0).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.burning.is_empty()
    }

    /// Dead or gone: out at once.
    pub fn expire(&mut self, now: f32, alive: impl Fn(u32) -> bool) {
        self.burning.retain(|&(id, at)| alive(id) && now - at < LASTS + 1.0);
    }

    /// This frame's bits; `seen` where each one is.
    pub fn bits(&self, now: f32, seen: impl Fn(u32) -> Option<Seen>) -> Vec<Bit> {
        let mut out = Vec::new();
        for &(id, at) in &self.burning {
            let s = Self::strength(at, now);
            let Some(p) = seen(id).filter(|_| s > 0.001) else { continue };
            let t = now - at;
            let k = (p.body.tall / 2.3).clamp(0.4, 2.0).sqrt();
            let across = Vec3::new(-p.forward.z, 0.0, p.forward.x);
            let back = |a: f32, b: f32| {
                p.feet - Vec3::Y * p.body.tall * 0.82 + p.forward * a * p.body.long * 0.35 + across * b * p.body.wide * 0.3
            };
            let seed = id.wrapping_mul(0x2545_f491) ^ at.to_bits();
            // Smoke curling up off his back, each wisp on its own 1.6 s rise.
            for i in 0..8u32 {
                let life = 1.6;
                let q = ((t + life * rnd(seed, i)) / life).fract();
                let from = back(rnd(seed, i + 10) * 2.0 - 1.0, rnd(seed, i + 20) * 2.0 - 1.0);
                let curl = Vec3::new((q * 5.0 + i as f32).sin(), 0.0, (q * 4.0 + i as f32).cos()) * 0.2 * q * k;
                out.push(Bit {
                    kind: Kind::Puff,
                    pos: from + curl - Vec3::Y * (0.1 + 1.3 * q) * k,
                    size: (0.15 + 0.45 * q) * k,
                    colour: [SMOKE[0], SMOKE[1], SMOKE[2], (0.32 * s * (1.0 - q) * smooth(0.0, 0.15, q)).clamp(0.0, 1.0)],
                    seed: rnd(seed, i + 30),
                    age: q,
                    dir: Vec3::ZERO,
                    stretch: 1.0,
                });
            }
            // Embers drifting up and winking out.
            for i in 0..10u32 {
                let life = 0.9 + 0.6 * rnd(seed, i + 40);
                let q = ((t + life * rnd(seed, i + 50)) / life).fract();
                let from = back(rnd(seed, i + 60) * 2.0 - 1.0, rnd(seed, i + 70) * 2.0 - 1.0);
                let drift = Vec3::new((q * 9.0 + i as f32).sin(), 0.0, (q * 7.0 + i as f32).cos()) * 0.15 * k;
                let flick = 0.6 + 0.4 * (t * 23.0 + i as f32 * 1.7).sin();
                out.push(Bit {
                    kind: Kind::Glow,
                    pos: from + drift - Vec3::Y * (0.05 + 0.9 * q) * k,
                    size: 0.035 * k,
                    colour: [EMBER[0], EMBER[1], EMBER[2], (0.9 * s * (1.0 - q) * flick).max(0.0)],
                    seed: 0.0,
                    age: 0.0,
                    dir: Vec3::ZERO,
                    stretch: 1.0,
                });
            }
        }
        out.truncate(crate::render::mud::MAX);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::mud::Body;
    use super::*;

    fn boar() -> Option<Seen> {
        Some(Seen { feet: Vec3::ZERO, forward: Vec3::X, body: Body { long: 3.7, wide: 1.7, tall: 2.3 } })
    }

    /// It catches, smokes and glows, and goes out; dead, out at once.
    #[test]
    fn smoulders_then_goes_out() {
        let mut s = Smoulder::default();
        s.hit(10.0, 1);
        assert_eq!(s.glow(1, 9.0), 0.0);
        assert!(s.glow(1, 11.0) > 0.3);
        let bits = s.bits(11.0, |_| boar());
        assert!(bits.iter().filter(|b| b.kind == Kind::Puff).count() == 8 && bits.iter().filter(|b| b.kind == Kind::Glow).count() == 10);
        assert!(bits.iter().all(|b| b.pos.y < -1.0), "off his back, rising");
        assert_eq!(s.glow(1, 10.0 + LASTS + 0.1), 0.0);
        s.expire(10.0 + LASTS + 1.1, |_| true);
        assert!(s.is_empty());
        s.hit(20.0, 2);
        s.expire(20.5, |_| false);
        assert!(s.is_empty());
    }
}
