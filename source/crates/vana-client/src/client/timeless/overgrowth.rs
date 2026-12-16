//! Timeless XI: the Barkback Boar's Overgrowth (dat/custom_model.rs `OwnFx::Bloom`), its own effect in place of the
//! retail one its mob skill borrows. Timed to the overgrowth motion (ovg0, 3.17 s from the readied pose since
//! 2026-12-16: he draws in, then heaves up at 1.29 s, the sapling whipping upright, and holds it a beat):
//! - a few soft motes of pollen-light drift in from around him and up into the sapling, which glows as they gather;
//! - on the flare the sapling grows (a quarter bigger, then settling an eighth bigger while the Regen lasts), a burst
//!   of fresh pale leaves flies out of its crown and flutters down to lie round him, a few motes drift up, and grass
//!   and small flowers spring up in a ring round his hooves, fading after a while;
//! - while the Regen lasts (server overgrowth.lua: 90 s, a tick every 3 s) the sapling keeps a faint glow and the
//!   vines and moss on his body glow green (zone.wgsl `vein_glow`), both swelling with each tick, and a mote rises off
//!   the crown now and then. Dead or gone, it all stops.
//!
//! Everything is worked out from the clock each frame, following the sapling as it moves (render/mud.rs draws it).

use crate::render::mud::{Bit, Kind};
use glam::Vec3;
use std::collections::HashMap;

/// Seconds into the move: the motes have gathered, the flare, the move's end.
const GATHERED: f32 = 1.22;
const FLARE: f32 = 1.29;
const END: f32 = 3.12;
/// Regen from Overgrowth (server modules/barkback mobskills/overgrowth.lua: 90 s, a tick every 3 s).
const REGEN: f32 = 90.0;
const TICK: f32 = 3.0;
/// A mote rises off the sapling this often while the Regen lasts, and lives this long.
const MOTE_EVERY: f32 = 1.4;
const MOTE_LIFE: f32 = 2.6;
/// The sapling's size: at the flare's peak, and while the Regen lasts.
const GROW_PEAK: f32 = 1.28;
const GROW_HELD: f32 = 1.12;
/// Fresh leaves: how many, and how long they lie on the ground.
const LEAVES: u32 = 22;
const LEAF_LIE: f32 = 9.0;
/// The ring of grass and flowers: how many tufts, how long they take to come up, stand, and fade.
const TUFTS: u32 = 34;
const TUFT_GROW: f32 = 0.7;
const TUFT_STAND: f32 = 11.0;
const TUFT_FADE: f32 = 3.0;

const POLLEN: [f32; 3] = [0.85, 0.95, 0.55];
const LEAFLIGHT: [f32; 3] = [0.55, 1.0, 0.4];
const CORE: [f32; 3] = [0.7, 1.0, 0.5];
const LEAF: [f32; 3] = [0.55, 0.78, 0.3];
const GRASS: [f32; 3] = [0.36, 0.55, 0.2];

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
    /// Where his feet, ring and crown were on the flare: the leaves and the grass stay there as he moves on.
    ground: Option<(Vec3, f32, Vec3, f32)>,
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

/// How far the Regen's tick has faded (1 on the tick, falling away).
fn tick_pulse(t: f32) -> f32 {
    (-(t.rem_euclid(TICK)) * 2.5).exp()
}

impl Overgrowth {
    /// `id` uses Overgrowth now.
    pub fn cast(&mut self, now: f32, id: u32) {
        self.casts.retain(|c| c.id != id || c.ground.is_some());
        self.casts.push(Cast { id, at: now, seed: id.wrapping_mul(0x2545_f491) ^ now.to_bits(), ground: None });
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

    /// Whether `id` has the move or its Regen on him now: his pose is then worked out on the CPU too, so the light
    /// follows the sapling.
    pub fn active(&self, id: u32, now: f32) -> bool {
        self.regen.contains_key(&id) || self.casts.iter().any(|c| c.id == id && now - c.at < END + 0.5)
    }

    /// Drops what is over, and everything of monsters no longer about (gone, or dead: `about` false). The leaves and
    /// grass already on the ground stay their time.
    pub fn expire(&mut self, now: f32, about: impl Fn(u32) -> bool) {
        self.casts.retain(|c| {
            let t = now - c.at;
            if c.ground.is_some() { t < FLARE + TUFT_STAND + TUFT_FADE } else { t < END + 0.5 && about(c.id) }
        });
        self.regen.retain(|id, r| now < r.1 && about(*id));
    }

    /// How big `id`'s sapling is now (1 as it grew).
    pub fn grow(&self, id: u32, now: f32) -> f32 {
        let mut g = 1.0f32;
        if let Some(c) = self.casts.iter().rev().find(|c| c.id == id) {
            let t = now - c.at;
            if (FLARE - 0.05..END + 0.5).contains(&t) {
                // Out fast past its size, then back to the held size.
                let up = smooth(FLARE - 0.05, FLARE + 0.12, t);
                let settle = smooth(FLARE + 0.15, FLARE + 0.9, t);
                g = g.max(1.0 + (GROW_PEAK - 1.0) * up - (GROW_PEAK - GROW_HELD) * settle);
            }
        }
        if let Some(&(from, until)) = self.regen.get(&id)
            && now >= from + 0.9
            && now < until
        {
            g = g.max(1.0 + (GROW_HELD - 1.0) * (1.0 - smooth(until - 3.0, until, now)));
        }
        g
    }

    /// How brightly the vines and moss on `id`'s body glow now (0..1).
    pub fn veins(&self, id: u32, now: f32) -> f32 {
        let mut v = 0.0f32;
        if let Some(c) = self.casts.iter().rev().find(|c| c.id == id) {
            let t = now - c.at;
            if (0.0..END + 0.5).contains(&t) {
                let build = smooth(0.2, FLARE, t) * 0.5;
                let flare = if t >= FLARE { (-(t - FLARE) * 2.0).exp() * 0.5 } else { 0.0 };
                v = v.max(build * (1.0 - smooth(FLARE, END, t) * 0.5) + flare);
            }
        }
        if let Some(&(from, until)) = self.regen.get(&id)
            && now >= from
            && now < until
        {
            let fade = smooth(from, from + 1.5, now) * (1.0 - smooth(until - 3.0, until, now));
            v = v.max((0.22 + 0.3 * tick_pulse(now - from)) * fade);
        }
        v.min(1.0)
    }

    /// This frame's bits, `place` saying where each monster's sapling is. The first call past each flare keeps
    /// where his feet were then, for the leaves and grass.
    pub fn bits(&mut self, now: f32, place: impl Fn(u32) -> Option<Where>) -> Vec<Bit> {
        let mut out = Vec::new();
        for c in &mut self.casts {
            let t = now - c.at;
            let p = place(c.id);
            if c.ground.is_none()
                && t >= FLARE
                && let Some(p) = p
            {
                c.ground = Some((p.feet, p.ring, p.crown, p.reach));
            }
            cast_bits(c, t, p.as_ref(), &mut out);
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

/// The move itself, `t` seconds in; `p` where he is now (none: out of sight), the leaves and grass by where he was.
fn cast_bits(c: &Cast, t: f32, p: Option<&Where>, out: &mut Vec<Bit>) {
    if t < 0.0 {
        return;
    }
    if let Some(p) = p.filter(|_| t < END + 0.5) {
        let k = (p.reach / 0.6).clamp(0.5, 2.0);
        // The sapling's glow: builds as the motes gather, a soft flare, then settles to the Regen's.
        let build = smooth(0.0, GATHERED, t);
        let pulse = if t > FLARE { (-(t - FLARE) * 3.0).exp() } else { 0.0 };
        let settle = 1.0 - smooth(END - 0.6, END + 0.5, t);
        let (size, bright) = if t < FLARE {
            (p.reach * (0.8 + 0.6 * build), 0.1 + 0.25 * build)
        } else {
            (p.reach * (1.4 + 0.8 * pulse), 0.3 * settle + 0.5 * pulse)
        };
        out.push(glow(p.crown, size, CORE, bright));
        // Pollen-light drifts in from round him and up into the sapling, slow and soft.
        for i in 0..10u32 {
            let start = 0.05 + 0.5 * rnd(c.seed, i);
            if t < start || t > GATHERED + 0.05 {
                continue;
            }
            let u = smooth(0.0, 1.0, (t - start) / (GATHERED - start));
            let theta = rnd(c.seed, i + 100) * std::f32::consts::TAU + 1.2 * u;
            let r = (p.ring * (0.8 + 0.4 * rnd(c.seed, i + 200))) * (1.0 - u) + p.reach * 0.2 * u;
            let rise = (p.feet.y - p.crown.y).max(0.3);
            let from_y = p.feet.y - rise * (0.05 + 0.4 * rnd(c.seed, i + 300));
            let y = from_y + (p.crown.y - from_y) * u.powf(1.4);
            let bob = (t * 3.0 + rnd(c.seed, i + 350) * 6.0).sin() * 0.05;
            let pos = Vec3::new(p.crown.x + r * theta.cos(), (y + bob).min(p.feet.y - 0.05), p.crown.z + r * theta.sin());
            let colour = mix(POLLEN, LEAFLIGHT, rnd(c.seed, i + 400));
            out.push(glow(pos, 0.06 * k, colour, 0.6 * smooth(0.0, 0.25, t - start) * (1.0 - 0.4 * u)));
        }
        // A few motes drift up out of the flare.
        if t >= FLARE {
            let a = t - FLARE;
            for i in 0..12u32 {
                let life = 1.4 + 0.8 * rnd(c.seed, i + 500);
                if a > life {
                    continue;
                }
                let theta = rnd(c.seed, i + 600) * std::f32::consts::TAU;
                let up = (35.0 + 45.0 * rnd(c.seed, i + 700)).to_radians();
                let speed = (0.6 + 0.8 * rnd(c.seed, i + 800)) * k;
                let dir = Vec3::new(up.cos() * theta.cos(), -up.sin(), up.cos() * theta.sin());
                let went = (1.0 - (-1.8 * a).exp()) / 1.8;
                let pos = p.crown + dir * speed * went - Vec3::Y * 0.25 * a;
                let colour = mix(POLLEN, LEAFLIGHT, rnd(c.seed, i + 900));
                out.push(glow(pos, 0.05 * k, colour, 0.7 * (1.0 - a / life).powf(1.5)));
            }
        }
    }
    let Some((feet, ring, crown, reach)) = c.ground else { return };
    let a = t - FLARE;
    let k = (reach / 0.6).clamp(0.5, 2.0);
    // Fresh leaves: out of the crown, slowing, then fluttering down to lie round him.
    for i in 0..LEAVES {
        let id = 1000 + i * 10;
        let theta = rnd(c.seed, id) * std::f32::consts::TAU;
        let up = (10.0 + 55.0 * rnd(c.seed, id + 1)).to_radians();
        let speed = (1.4 + 1.6 * rnd(c.seed, id + 2)) * k;
        let v0 = Vec3::new(up.cos() * theta.cos(), -up.sin(), up.cos() * theta.sin()) * speed;
        let from = crown + Vec3::new(theta.cos(), 0.0, theta.sin()) * reach * 0.5;
        let size = (0.07 + 0.04 * rnd(c.seed, id + 3)) * k;
        let colour = mix(LEAF, [0.75, 0.88, 0.45], rnd(c.seed, id + 4));
        // Out and up, the drag slowing it to a slow fall with a side-to-side sway.
        const DRAG: f32 = 2.2;
        const FALL: f32 = 0.7;
        let side = Vec3::new(-theta.sin(), 0.0, theta.cos());
        let sway_ph = rnd(c.seed, id + 5) * 6.0;
        let pos_at = |a: f32| {
            let e = (1.0 - (-DRAG * a).exp()) / DRAG;
            let sway = (a * 2.4 + sway_ph).sin() * 0.25 * (1.0 - (-a).exp());
            from + v0 * e + Vec3::Y * FALL * (a - e) + side * sway
        };
        // When it reaches the ground (the fall is steady by then): step out to it.
        let mut land = 0.0;
        while land < 15.0 && pos_at(land).y < feet.y {
            land += 0.1;
        }
        let mut lo = (land - 0.1f32).max(0.0);
        for _ in 0..8 {
            let mid = (lo + land) / 2.0;
            if pos_at(mid).y < feet.y { lo = mid } else { land = mid }
        }
        if a < 0.0 {
            continue;
        }
        if a < land {
            let spin = rnd(c.seed, id + 6) * 6.28 + a * (2.0 + 2.0 * rnd(c.seed, id + 7));
            let flip = (a * (5.0 + 3.0 * rnd(c.seed, id + 8))).cos();
            out.push(Bit {
                kind: Kind::Leaf,
                pos: { let p = pos_at(a); Vec3::new(p.x, p.y.min(feet.y), p.z) },
                size,
                colour: [colour[0], colour[1], colour[2], smooth(0.0, 0.08, a)],
                seed: rnd(c.seed, id + 9),
                age: 0.0,
                dir: Vec3::new(spin, flip.abs().max(0.25) * flip.signum(), 0.0),
                stretch: 1.0,
            });
        } else if a < land + LEAF_LIE {
            let pos = pos_at(land);
            let fade = 1.0 - smooth(land + LEAF_LIE - 2.5, land + LEAF_LIE, a);
            out.push(Bit {
                kind: Kind::Leaf,
                pos: Vec3::new(pos.x, feet.y, pos.z),
                size,
                colour: [colour[0] * 0.8, colour[1] * 0.8, colour[2] * 0.8, fade],
                seed: rnd(c.seed, id + 9),
                age: 0.0,
                dir: Vec3::new(rnd(c.seed, id + 6) * 6.28, 1.0, 1.0),
                stretch: 1.0,
            });
        }
    }
    // Grass and small flowers spring up in a ring round where he stood, then sink back.
    if a >= 0.0 {
        let fade = 1.0 - smooth(TUFT_STAND, TUFT_STAND + TUFT_FADE, a);
        for i in 0..TUFTS {
            let id = 3000 + i * 10;
            let delay = 0.05 + 0.45 * rnd(c.seed, id);
            let g = smooth(delay, delay + TUFT_GROW, a);
            if g <= 0.0 || fade <= 0.0 {
                continue;
            }
            let theta = (i as f32 + 0.6 * rnd(c.seed, id + 1)) / TUFTS as f32 * std::f32::consts::TAU;
            let r = ring * (0.55 + 0.5 * rnd(c.seed, id + 2));
            let pos = feet + Vec3::new(theta.cos() * r, 0.0, theta.sin() * r);
            let width = (0.12 + 0.07 * rnd(c.seed, id + 3)) * k;
            let height = (1.6 + 1.0 * rnd(c.seed, id + 4)) * (0.15 + 0.85 * g) * (0.4 + 0.6 * fade);
            let colour = mix(GRASS, [0.5, 0.68, 0.26], rnd(c.seed, id + 5));
            out.push(Bit {
                kind: Kind::Sprout,
                pos,
                size: width,
                colour: [colour[0], colour[1], colour[2], fade.min(smooth(0.0, 0.15, a - delay))],
                seed: rnd(c.seed, id + 6),
                age: smooth(delay + TUFT_GROW * 0.6, delay + TUFT_GROW + 0.6, a),
                dir: Vec3::ZERO,
                stretch: height,
            });
        }
    }
}

/// While the Regen lasts: a faint glow swelling with each tick, a mote rising off the crown now and then.
fn regen_bits(id: u32, now: f32, from: f32, until: f32, p: &Where, out: &mut Vec<Bit>) {
    // The move's own glow covers the first moments.
    let t = now - from;
    if t < END - FLARE || now >= until {
        return;
    }
    let k = (p.reach / 0.6).clamp(0.5, 2.0);
    let fade = smooth(0.0, 1.0, t - (END - FLARE)) * (1.0 - smooth(until - 3.0, until, now));
    let tick = tick_pulse(t);
    out.push(glow(p.crown, p.reach * (1.1 + 0.3 * tick), CORE, (0.08 + 0.1 * tick) * fade));
    let seed = id.wrapping_mul(0x2545_f491) ^ from.to_bits();
    let n = (t / MOTE_EVERY).floor() as i64;
    for j in (n - 2).max(0)..=n {
        let a = t - j as f32 * MOTE_EVERY;
        if !(0.0..MOTE_LIFE).contains(&a) {
            continue;
        }
        let j = j as u32;
        let theta = rnd(seed, j) * std::f32::consts::TAU;
        let r = p.reach * 0.8 * rnd(seed, j + 7000).sqrt();
        let sway = (a * 2.1 + rnd(seed, j + 8000) * 6.0).sin() * 0.06 * k;
        let pos = p.crown + Vec3::new(r * theta.cos() + sway, -0.3 * a * k, r * theta.sin());
        let colour = mix(POLLEN, LEAFLIGHT, rnd(seed, j + 9000));
        out.push(glow(pos, 0.04 * k, colour, 0.45 * (std::f32::consts::PI * a / MOTE_LIFE).sin() * fade));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at() -> Option<Where> {
        Some(Where { crown: Vec3::new(0.0, -2.6, 0.0), reach: 0.6, feet: Vec3::ZERO, ring: 2.0 })
    }

    fn count(o: &mut Overgrowth, t: f32, k: Kind) -> usize {
        o.bits(100.0 + t, |_| at()).iter().filter(|b| b.kind == k).count()
    }

    /// Motes gather; the flare grows the sapling, bursts leaves and brings up the grass; the leaves land and lie,
    /// the grass stands and fades; the Regen's glow, veins and growth last its time.
    #[test]
    fn overgrowth_timeline() {
        let mut o = Overgrowth::default();
        o.cast(100.0, 5);
        assert!(count(&mut o, 0.6, Kind::Glow) > 5, "pollen gathering");
        assert_eq!(count(&mut o, 0.6, Kind::Leaf), 0);
        assert_eq!(o.grow(5, 100.6), 1.0);
        assert!(o.grow(5, 100.0 + FLARE + 0.12) > 1.25, "the flare grows it");
        assert!((o.grow(5, 100.0 + 5.0) - GROW_HELD).abs() < 0.01, "then held");
        assert_eq!(count(&mut o, 1.5, Kind::Leaf), LEAVES as usize, "the burst of leaves");
        assert!(count(&mut o, 2.5, Kind::Sprout) > 25, "the grass up");
        let lying: Vec<Bit> = o.bits(100.0 + 9.0, |_| at()).into_iter().filter(|b| b.kind == Kind::Leaf).collect();
        assert_eq!(lying.len(), LEAVES as usize, "landed, lying");
        assert!(lying.iter().all(|b| b.dir.z > 0.5 && b.pos.y == 0.0));
        assert_eq!(count(&mut o, 30.0, Kind::Sprout) + count(&mut o, 30.0, Kind::Leaf), 0, "their time over");
        assert!(o.veins(5, 130.0) > 0.2);
        o.expire(100.0 + 30.0, |_| true);
        assert!(!o.is_empty());
        o.expire(100.0 + FLARE + REGEN + 0.1, |_| true);
        assert!(o.is_empty());
        assert_eq!(o.grow(5, 100.0 + FLARE + REGEN + 0.1), 1.0);
        assert_eq!(o.veins(5, 100.0 + FLARE + REGEN + 0.1), 0.0);
    }

    /// Dead or gone: the Regen's light and growth stop at once; leaves and grass already down stay their time.
    #[test]
    fn dead_or_gone() {
        let mut o = Overgrowth::default();
        o.cast(0.0, 5);
        let _ = o.bits(2.0, |_| at());
        let t = END + 0.6;
        o.expire(t, |_| false);
        assert!(o.regen.is_empty());
        assert_eq!(o.grow(5, t), 1.0);
        assert!(o.bits(t + 1.0, |_| None).iter().any(|b| b.kind == Kind::Sprout));
        let mut q = Overgrowth::default();
        q.cast(0.0, 6);
        q.expire(0.5, |_| false);
        assert!(q.is_empty(), "gone before the flare: nothing left");
    }

    /// Nothing goes under the ground (Y is down) or far from him.
    #[test]
    fn stays_near() {
        let mut o = Overgrowth::default();
        o.cast(0.0, 9);
        for i in 0..240 {
            let t = i as f32 * 0.05;
            for b in o.bits(t, |_| at()) {
                assert!(b.pos.y <= 0.001, "{t} {b:?}");
                assert!(b.pos.length() < 8.0, "{t} {b:?}");
            }
        }
    }
}
