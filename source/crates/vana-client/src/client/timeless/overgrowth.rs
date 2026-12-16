//! Timeless XI: the Barkback Boar's Overgrowth (dat/custom_model.rs `OwnFx::Bloom`), its own effect in place of the
//! retail one its mob skill borrows. Timed to the overgrowth motion (ovg0, 2.5 s): motes of green and gold light
//! drift in from around him and spiral up into the sapling on his back, which glows brighter as they gather; at
//! 1.25 s it flares (its leaves come off then, client/timeless/leaves.rs) and a burst of motes flies out of it and
//! drifts up. While the Regen it gives him lasts (server overgrowth.lua: 90 s) the sapling keeps a faint glow that
//! swells with each tick, and a mote rises off it now and then.
//!
//! Everything is worked out from the clock each frame, following the sapling as it moves (render/mud.rs draws it).

use crate::render::mud::{Bit, Kind};
use glam::Vec3;
use std::collections::HashMap;

/// Seconds into the move: the motes have gathered, the flare, the move's end.
const GATHERED: f32 = 1.2;
const FLARE: f32 = 1.25;
const END: f32 = 2.5;
/// Regen from Overgrowth (server modules/barkback mobskills/overgrowth.lua: 90 s, a tick every 3 s).
const REGEN: f32 = 90.0;
const TICK: f32 = 3.0;
/// A mote rises off the sapling this often while the Regen lasts, and lives this long.
const MOTE_EVERY: f32 = 0.8;
const MOTE_LIFE: f32 = 2.4;

const GREEN: [f32; 3] = [0.45, 1.0, 0.32];
const GOLD: [f32; 3] = [1.0, 0.88, 0.42];
const CORE: [f32; 3] = [0.7, 1.0, 0.5];

/// Where the sapling is this frame (world; Y is down) and how far its leaves reach, and the monster's feet and
/// the radius round him the motes gather from.
#[derive(Clone, Copy, Debug)]
pub struct Where {
    pub crown: Vec3,
    pub reach: f32,
    pub feet: Vec3,
    pub ring: f32,
}

#[derive(Clone, Copy, Debug)]
struct Cast {
    id: u32,
    at: f32,
    seed: u32,
}

#[derive(Default)]
pub struct Overgrowth {
    casts: Vec<Cast>,
    /// When each one's Regen started and runs out.
    regen: HashMap<u32, (f32, f32)>,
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

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn glow(pos: Vec3, size: f32, colour: [f32; 3], bright: f32) -> Bit {
    Bit {
        kind: Kind::Glow,
        pos,
        size,
        colour: [colour[0], colour[1], colour[2], bright.max(0.0)],
        seed: 0.0,
        age: 0.0,
        dir: Vec3::ZERO,
        stretch: 1.0,
    }
}

impl Overgrowth {
    /// `id` uses Overgrowth now.
    pub fn cast(&mut self, now: f32, id: u32) {
        self.casts.retain(|c| c.id != id);
        self.casts.push(Cast { id, at: now, seed: id.wrapping_mul(0x2545_f491) ^ now.to_bits() });
        self.regen.insert(id, (now + FLARE, now + FLARE + REGEN));
    }

    /// Everyone with something to draw.
    pub fn ids(&self) -> Vec<u32> {
        let mut v: Vec<u32> = self.casts.iter().map(|c| c.id).chain(self.regen.keys().copied()).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    pub fn is_empty(&self) -> bool {
        self.casts.is_empty() && self.regen.is_empty()
    }

    /// Drops what is over, and everything of monsters no longer about (gone, or dead: `about` false).
    pub fn expire(&mut self, now: f32, about: impl Fn(u32) -> bool) {
        self.casts.retain(|c| now - c.at < END + 0.5 && about(c.id));
        self.regen.retain(|id, r| now < r.1 && about(*id));
    }

    /// This frame's bits, `place` saying where each monster's sapling is.
    pub fn bits(&self, now: f32, place: impl Fn(u32) -> Option<Where>) -> Vec<Bit> {
        let mut out = Vec::new();
        for c in &self.casts {
            if let Some(p) = place(c.id) {
                cast_bits(c, now - c.at, &p, &mut out);
            }
        }
        for (id, &(from, until)) in &self.regen {
            if let Some(p) = place(*id) {
                regen_bits(*id, now, from, until, &p, &mut out);
            }
        }
        out.truncate(crate::render::mud::MAX);
        out
    }
}

/// The move itself, `t` seconds in.
fn cast_bits(c: &Cast, t: f32, p: &Where, out: &mut Vec<Bit>) {
    if !(0.0..END + 0.5).contains(&t) {
        return;
    }
    let k = (p.reach / 0.6).clamp(0.5, 2.0);
    // The sapling's glow: builds as the motes gather, flares, then settles to the Regen's.
    let build = smooth(0.0, GATHERED, t);
    let pulse = if t > FLARE { (-(t - FLARE) * 3.0).exp() } else { 0.0 };
    let settle = 1.0 - smooth(END - 0.6, END + 0.5, t);
    let (size, bright) = if t < FLARE {
        (p.reach * (0.8 + 0.8 * build), 0.15 + 0.4 * build)
    } else {
        (p.reach * (1.5 + 1.0 * pulse), 0.45 * settle + 0.8 * pulse)
    };
    out.push(glow(p.crown, size, CORE, bright));
    // Motes drift in from round him and spiral up into the sapling.
    for i in 0..16u32 {
        let start = 0.05 + 0.45 * rnd(c.seed, i);
        if t < start || t > GATHERED + 0.05 {
            continue;
        }
        let u = smooth(0.0, 1.0, (t - start) / (GATHERED - start));
        let theta = rnd(c.seed, i + 100) * std::f32::consts::TAU + 1.8 * u;
        let r = (p.ring * (0.9 + 0.4 * rnd(c.seed, i + 200))) * (1.0 - u) + p.reach * 0.2 * u;
        let rise = (p.feet.y - p.crown.y).max(0.3);
        let from_y = p.feet.y - rise * (0.1 + 0.6 * rnd(c.seed, i + 300));
        let y = from_y + (p.crown.y - from_y) * u.powf(1.3);
        let pos = Vec3::new(p.crown.x + r * theta.cos(), y, p.crown.z + r * theta.sin());
        let colour = mix(GREEN, GOLD, rnd(c.seed, i + 400));
        out.push(glow(pos, 0.08 * k, colour, 0.9 * smooth(0.0, 0.15, t - start) * (1.0 - 0.3 * u)));
    }
    // The flare's burst: out of the sapling and up, slowing, fading.
    if t >= FLARE {
        let a = t - FLARE;
        for i in 0..26u32 {
            let life = 1.2 + 0.7 * rnd(c.seed, i + 500);
            if a > life {
                continue;
            }
            let theta = rnd(c.seed, i + 600) * std::f32::consts::TAU;
            let up = (15.0 + 60.0 * rnd(c.seed, i + 700)).to_radians();
            let speed = (1.0 + 1.4 * rnd(c.seed, i + 800)) * k;
            let dir = Vec3::new(up.cos() * theta.cos(), -up.sin(), up.cos() * theta.sin());
            let went = (1.0 - (-2.0 * a).exp()) / 2.0;
            let pos = p.crown + dir * speed * went - Vec3::Y * 0.3 * a;
            let colour = mix(GREEN, GOLD, rnd(c.seed, i + 900));
            out.push(glow(pos, 0.07 * k, colour, 0.95 * (1.0 - a / life).powf(1.3)));
        }
    }
}

/// While the Regen lasts: a faint glow swelling with each tick, a mote rising now and then.
fn regen_bits(id: u32, now: f32, from: f32, until: f32, p: &Where, out: &mut Vec<Bit>) {
    // The move's own glow covers the first moments.
    let t = now - from;
    if t < END - FLARE || now >= until {
        return;
    }
    let k = (p.reach / 0.6).clamp(0.5, 2.0);
    let fade = smooth(0.0, 1.0, t - (END - FLARE)) * (1.0 - smooth(until - 3.0, until, now));
    let tick = (-(t % TICK) * 2.5).exp();
    out.push(glow(p.crown, p.reach * (1.1 + 0.4 * tick), CORE, (0.1 + 0.12 * tick) * fade));
    let seed = id.wrapping_mul(0x2545_f491) ^ from.to_bits();
    let n = (t / MOTE_EVERY).floor() as i64;
    for j in (n - 3).max(0)..=n {
        let a = t - j as f32 * MOTE_EVERY;
        if !(0.0..MOTE_LIFE).contains(&a) {
            continue;
        }
        let j = j as u32;
        let theta = rnd(seed, j) * std::f32::consts::TAU;
        let r = p.reach * 0.8 * rnd(seed, j + 7000).sqrt();
        let sway = (a * 2.1 + rnd(seed, j + 8000) * 6.0).sin() * 0.06 * k;
        let pos = p.crown + Vec3::new(r * theta.cos() + sway, -0.35 * a * k, r * theta.sin());
        let colour = mix(GREEN, GOLD, rnd(seed, j + 9000));
        out.push(glow(pos, 0.045 * k, colour, 0.55 * (std::f32::consts::PI * a / MOTE_LIFE).sin() * fade));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at() -> Option<Where> {
        Some(Where { crown: Vec3::new(0.0, -2.6, 0.0), reach: 0.6, feet: Vec3::ZERO, ring: 2.0 })
    }

    /// Motes gather, the sapling flares and bursts, then only the Regen's faint glow and its motes; all of it over
    /// when the Regen is, or when he is gone.
    #[test]
    fn overgrowth_timeline() {
        let mut o = Overgrowth::default();
        o.cast(100.0, 5);
        let count = |o: &Overgrowth, t: f32| o.bits(100.0 + t, |_| at()).len();
        let bright = |o: &Overgrowth, t: f32| o.bits(100.0 + t, |_| at())[0].colour[3];
        assert!(count(&o, 0.6) > 10, "motes gathering");
        assert!(bright(&o, 1.0) > bright(&o, 0.2), "the glow builds");
        assert!(bright(&o, 1.3) > 1.0, "the flare");
        assert!(count(&o, 1.5) > 25, "the burst");
        let later = o.bits(100.0 + 30.0, |_| at());
        assert!(!later.is_empty() && later.len() <= 5, "the Regen's glow and a few motes: {}", later.len());
        assert!(later.iter().all(|b| b.colour[3] < 0.6));
        // Nothing drawn where the sapling can't be found.
        assert!(o.bits(100.0 + 30.0, |_| None).is_empty());
        o.expire(100.0 + 30.0, |_| true);
        assert!(!o.is_empty());
        o.expire(100.0 + FLARE + REGEN + 0.1, |_| true);
        assert!(o.is_empty());
        o.cast(500.0, 5);
        o.expire(501.0, |_| false);
        assert!(o.is_empty(), "dead or gone: over");
    }

    /// Every mote stays near him and none goes under the ground (Y is down).
    #[test]
    fn motes_stay_near() {
        let mut o = Overgrowth::default();
        o.cast(0.0, 9);
        for i in 0..120 {
            let t = i as f32 * 0.05;
            for b in o.bits(t, |_| at()) {
                assert!(b.pos.y <= 0.01, "{t} {b:?}");
                assert!(b.pos.length() < 6.0, "{t} {b:?}");
            }
        }
    }
}
