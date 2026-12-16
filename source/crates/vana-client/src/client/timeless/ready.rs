//! Timeless XI: a custom monster readying one of its own TP moves (owner 2026-12-16: "in FFXI when a monster readies
//! an ability it is very visual ... they all need some kind of neat clue he is readying ability"). From the server's
//! "readies" (0x028 category 7) until the move goes off or is interrupted (client/mod.rs custom_ready):
//! - the same for every move, so players learn it: the ground trembles round his hooves (pebbles hopping, dust
//!   creeping out low) and motes of amber earth-light rise round him; the cracks of his bark glow amber, pulsing
//!   (`glow`, zone.wgsl `ready_glow`);
//! - and each move's own tell on top: Bark Shed's bark flakes popping off his back, Overgrowth's green light
//!   gathering in the sapling, Wallow's wet patch spreading where he sniffs, Thornback Charge's dust off the scraping
//!   hoof, Rooting Frenzy's dirt flicked up by the snuffling snout.
//! His wind-up motion and tell loop (dat/custom_model.rs `Ready`) and the readying sounds go with it.
//!
//! Everything is worked out from the clock each frame (render/mud.rs draws it).

use super::mud::Seen;
use crate::dat::custom_model::OwnFx;
use crate::render::mud::{Bit, Kind};
use glam::Vec3;

/// The wind-up motion's length and the tell loop's (Blender move_timing.py: 16 and 37 frames at 30 a second).
const INTO: f32 = 0.53;
const LOOP: f32 = 1.233;
/// How long the aura takes to build, and to die away once the move goes off.
const BUILD: f32 = 0.6;
const FADE: f32 = 0.5;
/// The longest a readying lasts with no word from the server (a lost packet must not leave him glowing).
const LONGEST: f32 = 8.0;
const G: f32 = 9.0;

const PEBBLE: [f32; 3] = [0.46, 0.44, 0.40];
const SOIL: [f32; 3] = [0.30, 0.22, 0.15];
const DUST: [f32; 3] = [0.52, 0.44, 0.34];
const AMBER: [f32; 3] = [1.0, 0.62, 0.22];
const BARK: [f32; 3] = [0.34, 0.25, 0.16];
const GREEN: [f32; 3] = [0.55, 1.0, 0.4];
const WET: [f32; 3] = [0.17, 0.12, 0.075];

#[derive(Clone, Debug)]
struct Readying {
    id: u32,
    at: f32,
    fx: Option<OwnFx>,
    ended: Option<f32>,
    seed: u32,
}

#[derive(Default)]
pub struct Ready {
    list: Vec<Readying>,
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

fn bit(kind: Kind, pos: Vec3, size: f32, colour: [f32; 3], a: f32, seed: f32, age: f32, dir: Vec3, stretch: f32) -> Bit {
    Bit { kind, pos, size, colour: [colour[0], colour[1], colour[2], a.clamp(0.0, 1.0)], seed, age, dir, stretch }
}

impl Readying {
    /// How strong the aura is now (0..1): builds, holds, dies away after the move goes off.
    fn strength(&self, now: f32) -> f32 {
        let end = self.ended.unwrap_or(self.at + LONGEST);
        smooth(0.0, BUILD, now - self.at) * (1.0 - smooth(end, end + FADE, now))
    }
}

impl Ready {
    /// `id` readies a move with own effect `fx`.
    pub fn start(&mut self, now: f32, id: u32, fx: Option<OwnFx>) {
        self.list.retain(|r| r.id != id);
        self.list.push(Readying { id, at: now, fx, ended: None, seed: id.wrapping_mul(0x2545_f491) ^ now.to_bits() });
    }

    /// The move went off, was interrupted, or he died: the aura dies away. Whether he was readying.
    pub fn end(&mut self, now: f32, id: u32) -> bool {
        let mut was = false;
        for r in self.list.iter_mut().filter(|r| r.id == id && r.ended.is_none()) {
            r.ended = Some(now);
            was = true;
        }
        was
    }

    /// Whether `id` is readying now.
    pub fn readying(&self, id: u32, now: f32) -> bool {
        self.list.iter().any(|r| r.id == id && r.ended.is_none() && now - r.at < LONGEST)
    }

    /// How brightly the cracks of `id`'s bark glow now (0..1), pulsing.
    pub fn glow(&self, id: u32, now: f32) -> f32 {
        self.list
            .iter()
            .filter(|r| r.id == id)
            .map(|r| r.strength(now) * (0.6 + 0.4 * (std::f32::consts::TAU * 1.4 * (now - r.at)).sin()))
            .fold(0.0, f32::max)
    }

    pub fn ids(&self) -> Vec<u32> {
        self.list.iter().map(|r| r.id).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn expire(&mut self, now: f32, alive: impl Fn(u32) -> bool) {
        for r in self.list.iter_mut().filter(|r| r.ended.is_none() && !alive(r.id)) {
            r.ended = Some(now);
        }
        self.list.retain(|r| now < r.ended.unwrap_or(r.at + LONGEST) + FADE + 2.0);
    }

    /// This frame's bits; `seen` where each one is, `crown` where its sapling is (Overgrowth's light).
    pub fn bits(&self, now: f32, seen: impl Fn(u32) -> Option<Seen>, crown: impl Fn(u32) -> Option<Vec3>) -> Vec<Bit> {
        let mut out = Vec::new();
        for r in &self.list {
            let Some(p) = seen(r.id) else { continue };
            aura(r, now, &p, crown(r.id), &mut out);
        }
        out.truncate(crate::render::mud::MAX);
        out
    }
}

/// A point on the ring round his hooves: `k` round, `out` how far out (1 his size).
fn ring(p: &Seen, k: f32, out: f32) -> Vec3 {
    let across = Vec3::new(-p.forward.z, 0.0, p.forward.x);
    let th = k * std::f32::consts::TAU;
    p.feet + p.forward * th.cos() * p.body.long * 0.5 * out + across * th.sin() * p.body.wide * 0.75 * out
}

fn aura(r: &Readying, now: f32, p: &Seen, crown: Option<Vec3>, out: &mut Vec<Bit>) {
    let s = r.strength(now);
    if s <= 0.001 {
        return;
    }
    let t = now - r.at;
    let k = (p.body.tall / 2.3).clamp(0.4, 2.0).sqrt();
    let ground = p.feet.y;
    // The ground trembling: pebbles hopping round his hooves, each to its own beat.
    for i in 0..16u32 {
        let per = 0.32 + 0.3 * rnd(r.seed, i);
        let q = ((t + per * rnd(r.seed, i + 100)) / per).fract();
        let h = (0.04 + 0.09 * rnd(r.seed, i + 200)) * k * s;
        let mut at = ring(p, rnd(r.seed, i + 300), 0.8 + 0.6 * rnd(r.seed, i + 400));
        at.y = ground - h * 4.0 * q * (1.0 - q) - 0.02 * k;
        let c = if i % 3 == 0 { SOIL } else { PEBBLE };
        out.push(bit(Kind::Drop, at, (0.025 + 0.02 * rnd(r.seed, i + 500)) * k, c, s, rnd(r.seed, i + 600), 0.5, Vec3::Y, 1.0));
    }
    // Dust creeping out low along the ground.
    for i in 0..7u32 {
        let life = 1.4;
        let q = ((t + life * rnd(r.seed, i + 700)) / life).fract();
        let at = ring(p, (i as f32 + 0.5) / 7.0 + 0.05 * rnd(r.seed, i + 710), 0.9 + 0.5 * q) - Vec3::Y * (0.08 + 0.25 * q) * k;
        out.push(bit(Kind::Puff, at, (0.3 + 0.45 * q) * k, DUST, 0.16 * s * (1.0 - q) * smooth(0.0, 0.15, q), rnd(r.seed, i + 720), q, Vec3::ZERO, 1.0));
    }
    // Motes of amber earth-light rising round him.
    for i in 0..12u32 {
        let life = 1.6 + 0.6 * rnd(r.seed, i + 800);
        let q = ((t + life * rnd(r.seed, i + 810)) / life).fract();
        let from = ring(p, rnd(r.seed, i + 820), 0.7 + 0.5 * rnd(r.seed, i + 830));
        let sway = Vec3::new((q * 9.0 + i as f32).sin(), 0.0, (q * 7.0 + i as f32).cos()) * 0.12 * k;
        let at = from.lerp(p.feet, 0.25 * q) + sway - Vec3::Y * p.body.tall * (0.05 + 0.85 * q);
        out.push(bit(Kind::Glow, at, 0.07 * k, AMBER, 0.75 * s * (std::f32::consts::PI * q).sin(), 0.0, 0.0, Vec3::ZERO, 1.0));
    }
    // A faint amber glow low round his legs, breathing with the bark's.
    let pulse = 0.6 + 0.4 * (std::f32::consts::TAU * 1.4 * t).sin();
    out.push(bit(Kind::Glow, p.feet - Vec3::Y * p.body.tall * 0.35, p.body.long * 0.55, AMBER, 0.10 * s * pulse, 0.0, 0.0, Vec3::ZERO, 1.0));
    // The move's own tell.
    let hold = (t - INTO).max(0.0);
    let lq = (hold / LOOP).fract();
    let across = Vec3::new(-p.forward.z, 0.0, p.forward.x);
    let snout = p.feet + p.forward * p.body.long * 0.55;
    match r.fx {
        Some(OwnFx::Shed) => {
            // Bark flakes popping off his back now and then, rattling down.
            let n = (t / 0.22) as u32;
            for j in n.saturating_sub(5)..=n {
                let a = t - j as f32 * 0.22;
                if !(0.0..1.0).contains(&a) || (r.ended.is_some_and(|e| r.at + j as f32 * 0.22 > e)) {
                    continue;
                }
                let from = p.feet - Vec3::Y * p.body.tall * 0.85
                    + p.forward * (rnd(r.seed, 900 + j) - 0.5) * p.body.long * 0.7
                    + across * (rnd(r.seed, 901 + j) - 0.5) * p.body.wide * 0.6;
                let v = Vec3::new((rnd(r.seed, 902 + j) - 0.5) * 1.2, -(1.0 + rnd(r.seed, 903 + j)), (rnd(r.seed, 904 + j) - 0.5) * 1.2);
                let pos = from + v * a + Vec3::Y * 0.5 * G * a * a;
                if pos.y > ground {
                    continue;
                }
                let dir = Vec3::new(rnd(r.seed, 905 + j) * 6.28 + a * 9.0, 0.4 + 0.6 * (a * 13.0).cos().abs(), 0.0);
                out.push(bit(Kind::Leaf, pos, (0.05 + 0.03 * rnd(r.seed, 906 + j)) * k, BARK, 1.0, rnd(r.seed, 907 + j), 0.5, dir, 1.0));
            }
        }
        Some(OwnFx::Bloom) => {
            // Green light gathering in the sapling, pulsing, and a few motes drifting in to it.
            if let Some(c) = crown {
                out.push(bit(Kind::Glow, c, 0.45 * k, GREEN, (0.35 + 0.25 * pulse) * s, 0.0, 0.0, Vec3::ZERO, 1.0));
                for i in 0..5u32 {
                    let q = ((t + rnd(r.seed, 950 + i) * 1.5) / 1.5).fract();
                    let from = ring(p, rnd(r.seed, 960 + i), 1.4) - Vec3::Y * p.body.tall * 0.5;
                    out.push(bit(Kind::Glow, from.lerp(c, q * q), 0.06 * k, GREEN, 0.7 * s * (std::f32::consts::PI * q).sin(), 0.0, 0.0, Vec3::ZERO, 1.0));
                }
            }
        }
        Some(OwnFx::Mud) => {
            // The ground going wet and dark where he sniffs out his spot.
            out.push(bit(Kind::Patch, snout - p.forward * p.body.long * 0.2, (0.25 + 0.45 * smooth(0.0, 2.0, t)) * p.body.long * 0.5, WET, 0.7 * s, rnd(r.seed, 990), 0.5, p.forward, 1.4));
        }
        Some(OwnFx::Charge) => {
            // His right front hoof scraping back once a loop (move_timing.py: loop u 0.30-0.62, dragging from 0.41).
            if t > INTO && (0.41..0.62).contains(&lq) {
                let q = (lq - 0.41) / 0.21;
                let hoof = p.feet + p.forward * p.body.long * 0.35 - across * p.body.wide * 0.3;
                for i in 0..2u32 {
                    let at = hoof - p.forward * (0.2 + 0.6 * q) * k - Vec3::Y * (0.1 + 0.3 * q + 0.1 * i as f32) * k;
                    out.push(bit(Kind::Puff, at, (0.25 + 0.35 * q) * k, DUST, 0.28 * s * (1.0 - q), rnd(r.seed, 1000 + i), q, Vec3::ZERO, 1.0));
                }
                for i in 0..5u32 {
                    let v = (-p.forward * (1.0 + 1.5 * rnd(r.seed, 1010 + i)) + across * (rnd(r.seed, 1011 + i) - 0.5)) * k - Vec3::Y * 2.0 * k;
                    let a = q * 0.21 * LOOP;
                    let pos = hoof + v * a + Vec3::Y * 0.5 * G * a * a;
                    if pos.y <= ground {
                        out.push(bit(Kind::Drop, pos, 0.025 * k, SOIL, s, 0.3, 0.5, v, 1.2));
                    }
                }
            }
        }
        Some(OwnFx::Root) => {
            // Dirt flicked up off the snuffling snout, and the left front hoof testing the ground (loop u 0.5-0.68).
            let n = (t / 0.18) as u32;
            for j in n.saturating_sub(4)..=n {
                let a = t - j as f32 * 0.18;
                if !(0.0..0.6).contains(&a) {
                    continue;
                }
                let v = (p.forward * (0.6 + rnd(r.seed, 1100 + j)) + across * (rnd(r.seed, 1101 + j) - 0.5) * 1.2) * k - Vec3::Y * (1.5 + rnd(r.seed, 1102 + j)) * k;
                let pos = snout - Vec3::Y * 0.05 + v * a + Vec3::Y * 0.5 * G * a * a;
                if pos.y <= ground {
                    out.push(bit(Kind::Drop, pos, 0.022 * k, SOIL, s, 0.4, 0.5, v, 1.2));
                }
            }
            if t > INTO && (0.55..0.68).contains(&lq) {
                let q = (lq - 0.55) / 0.13;
                let hoof = p.feet + p.forward * p.body.long * 0.35 + across * p.body.wide * 0.3;
                out.push(bit(Kind::Puff, hoof - p.forward * 0.3 * q * k - Vec3::Y * 0.15 * k, (0.2 + 0.25 * q) * k, DUST, 0.2 * s * (1.0 - q), 0.7, q, Vec3::ZERO, 1.0));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::super::mud::Body;
    use super::*;

    fn boar() -> Option<Seen> {
        Some(Seen { feet: Vec3::ZERO, forward: Vec3::X, body: Body { long: 3.7, wide: 1.7, tall: 2.3 } })
    }

    /// The aura builds, every move gets the shared tell plus its own, it dies away once the move goes off, and nothing
    /// goes under the ground.
    #[test]
    fn ready_aura() {
        let mut r = Ready::default();
        r.start(10.0, 1, Some(OwnFx::Shed));
        assert!(r.readying(1, 10.5));
        assert!(r.glow(1, 10.0) < 0.01 && r.glow(1, 11.0) > 0.1);
        let bits = r.bits(11.0, |_| boar(), |_| None);
        assert!(bits.iter().filter(|b| b.kind == Kind::Glow).count() >= 10, "amber motes");
        assert!(bits.iter().filter(|b| b.kind == Kind::Drop).count() >= 16, "pebbles");
        assert!(bits.iter().any(|b| b.kind == Kind::Leaf), "bark flakes");
        for i in 0..80 {
            for b in r.bits(10.0 + i as f32 * 0.05, |_| boar(), |_| None) {
                assert!(b.pos.y <= 0.001, "{b:?}");
            }
        }
        assert!(r.end(12.5, 1));
        assert!(!r.readying(1, 12.6));
        assert_eq!(r.glow(1, 13.1), 0.0);
        assert!(r.bits(13.1, |_| boar(), |_| None).is_empty());
        r.expire(16.0, |_| true);
        assert!(r.is_empty());
        // Each move's own tell.
        for (fx, kind) in [(OwnFx::Bloom, Kind::Glow), (OwnFx::Mud, Kind::Patch), (OwnFx::Charge, Kind::Puff), (OwnFx::Root, Kind::Drop)] {
            let mut r = Ready::default();
            r.start(0.0, 1, Some(fx));
            let n = |t: f32| r.bits(t, |_| boar(), |_| Some(Vec3::new(0.0, -3.0, 0.0))).iter().filter(|b| b.kind == kind).count();
            let base = n(0.0);
            assert!((0..40).any(|i| n(0.6 + i as f32 * 0.05) > base), "{fx:?}");
        }
    }

    /// No word from the server: it dies away by itself.
    #[test]
    fn ready_gives_up() {
        let mut r = Ready::default();
        r.start(0.0, 1, None);
        assert!(!r.readying(1, LONGEST + 0.1));
        assert_eq!(r.glow(1, LONGEST + FADE + 0.1), 0.0);
        r.expire(LONGEST + FADE + 2.5, |_| true);
        assert!(r.is_empty());
    }
}
