//! Timeless XI: the Barkback Boar's Rooting Frenzy (dat/custom_model.rs `OwnFx::Root`; server 4087, a cone of Blind),
//! its own effect in place of the retail one its mob skill borrows. Timed to the rooting motion (rtf0, 2.73 s from
//! the readied snout-down pose since 2026-12-16: six scoops, a gathering hang, one big heave at 1.87 s):
//! - each scoop flings a spray of dirt clods, a pebble or two and bits of root up and forward off his snout, with a
//!   puff of dust, and the furrow in front of him grows;
//! - the heave throws a big spray of dirt, pebbles and roots out through the cone (8 yalms, about 45 degrees either
//!   side), a cloud of dust rolling after it; now and then he turns up an acorn or a truffle that lands and lies there
//!   (his drops: he is digging for them);
//! - everyone the move hit gets a faceful: dirt bursting at their head and a little dust hanging round it.
//! The furrow and the dirt specks soak in over a few seconds.
//!
//! Everything is worked out from the clock each frame (render/mud.rs draws it).

use super::mud::{Body, Seen};
use crate::render::mud::{Bit, Kind};
use glam::Vec3;

/// Seconds into the move: the scoops and the heave (the old scoop tops u = 0.15 + 0.55 (k + 0.75) / 6 of 2.4 s and
/// heave at u 0.76, through move_timing.py's warp).
const SCOOPS: [f32; 6] = [0.2, 0.464, 0.728, 0.992, 1.256, 1.52];
const HEAVE: f32 = 1.874;
/// The cone (server: 8 yalms) and its half angle.
const REACH: f32 = 8.0;
const HALF: f32 = 0.75;
/// How long the furrow and the specks last.
const FURROW: f32 = 15.0;
const SPECKS: f32 = 6.0;
/// Gravity (yalms a second, Y down).
const G: f32 = 9.0;

const SOIL: [f32; 3] = [0.25, 0.18, 0.12];
const SOIL_DRY: [f32; 3] = [0.42, 0.34, 0.25];
const PEBBLE: [f32; 3] = [0.48, 0.47, 0.44];
const ROOT: [f32; 3] = [0.62, 0.52, 0.36];
const DUST: [f32; 3] = [0.5, 0.42, 0.32];
const ACORN: [f32; 3] = [0.62, 0.42, 0.18];
const TRUFFLE: [f32; 3] = [0.2, 0.15, 0.12];

#[derive(Clone, Debug)]
struct Dig {
    at: f32,
    origin: Vec3,
    forward: Vec3,
    body: Body,
    seed: u32,
    targets: Vec<u32>,
}

#[derive(Default)]
pub struct Rooting {
    digs: Vec<Dig>,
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

fn rgba(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a.clamp(0.0, 1.0)]
}

/// When a bit thrown from `p0` at `v` comes down to `ground` (Y down; no drag: dirt is heavy).
fn lands(p0: Vec3, v: Vec3, ground: f32) -> f32 {
    let d = ground - p0.y;
    (-v.y + (v.y * v.y + 2.0 * G * d).max(0.0).sqrt()) / G
}

fn at(p0: Vec3, v: Vec3, t: f32) -> Vec3 {
    p0 + v * t + Vec3::Y * 0.5 * G * t * t
}

impl Rooting {
    /// `id` roots now at `origin` (the ground under him), facing `forward`, the move hitting `targets`.
    pub fn cast(&mut self, now: f32, id: u32, origin: Vec3, forward: Vec3, body: Body, targets: Vec<u32>) {
        let mut forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
        if forward == Vec3::ZERO {
            forward = Vec3::X;
        }
        let targets = targets.into_iter().filter(|&t| t != id).collect();
        self.digs.push(Dig { at: now, origin, forward, body, seed: id.wrapping_mul(0x2545_f491) ^ now.to_bits(), targets });
    }

    pub fn is_empty(&self) -> bool {
        self.digs.is_empty()
    }

    /// The targets getting a faceful, for where they are.
    pub fn targets(&self) -> Vec<u32> {
        self.digs.iter().flat_map(|d| d.targets.iter().copied()).collect()
    }

    pub fn expire(&mut self, now: f32) {
        self.digs.retain(|d| now - d.at < HEAVE + FURROW);
    }

    /// This frame's bits; `seen` where the targets are.
    pub fn bits(&self, now: f32, seen: impl Fn(u32) -> Option<Seen>) -> Vec<Bit> {
        let mut out = Vec::new();
        for d in &self.digs {
            dig_bits(d, now - d.at, &seen, &mut out);
        }
        out.truncate(crate::render::mud::MAX);
        out
    }
}

/// One thrown bit of dirt: in the air, then (`speck`) a speck where it landed.
#[allow(clippy::too_many_arguments)]
fn thrown(out: &mut Vec<Bit>, a: f32, from: Vec3, v: Vec3, ground: f32, size: f32, colour: [f32; 3], seed: f32, kind: Kind, speck: bool) {
    if a < 0.0 {
        return;
    }
    let land = lands(from, v, ground);
    if a < land {
        let (dir, stretch) = match kind {
            Kind::Leaf => (Vec3::new(seed * 6.28 + a * 14.0, (a * 18.0).cos() * 0.4, 0.0), 1.0),
            _ => (v + Vec3::Y * G * a, 1.2),
        };
        out.push(Bit { kind, pos: at(from, v, a), size, colour: rgba(colour, 1.0), seed, age: a / land, dir, stretch });
    } else if speck && a - land < SPECKS {
        let p = at(from, v, land);
        out.push(Bit {
            kind: Kind::Patch,
            pos: Vec3::new(p.x, ground, p.z),
            size: size * 1.6,
            colour: rgba(mix(colour, SOIL_DRY, smooth(0.0, SPECKS, a - land) * 0.6), 0.85 * (1.0 - smooth(SPECKS * 0.5, SPECKS, a - land))),
            seed,
            age: 0.5,
            dir: Vec3::new(v.x, 0.0, v.z),
            stretch: 1.3,
        });
    }
}

fn dig_bits(d: &Dig, t: f32, seen: &impl Fn(u32) -> Option<Seen>, out: &mut Vec<Bit>) {
    if t < 0.0 {
        return;
    }
    let k = (d.body.tall / 2.3).clamp(0.4, 2.0).sqrt();
    let across = Vec3::new(-d.forward.z, 0.0, d.forward.x);
    let ground = d.origin.y;
    // The snout's spot: on the ground just in front of him.
    let snout = d.origin + d.forward * d.body.long * 0.55;
    // The furrow: grows with each scoop, soaks in.
    if t >= SCOOPS[0] - 0.1 {
        let dug = SCOOPS.iter().filter(|&&s| t >= s).count() as f32 / SCOOPS.len() as f32 + if t >= HEAVE { 0.2 } else { 0.0 };
        let fade = 1.0 - smooth(HEAVE + FURROW - 5.0, HEAVE + FURROW, t);
        out.push(Bit {
            kind: Kind::Patch,
            pos: snout + d.forward * 0.15 * k,
            size: (0.2 + 0.35 * dug.min(1.2)) * k,
            colour: rgba(mix(SOIL, SOIL_DRY, smooth(HEAVE, HEAVE + FURROW, t) * 0.7), 0.9 * fade),
            seed: rnd(d.seed, 1),
            age: 0.5,
            dir: d.forward,
            stretch: 1.5,
        });
    }
    // Each scoop: clods, a pebble, a root bit, up and forward off his snout; a puff of dust.
    for (s, &st) in SCOOPS.iter().enumerate() {
        let a = t - st;
        if a < 0.0 {
            continue;
        }
        for i in 0..14u32 {
            let id = 100 + s as u32 * 40 + i;
            let side = (rnd(d.seed, id) - 0.5) * 1.2;
            let dir = (d.forward + across * side).normalize();
            let v = dir * (1.4 + 2.2 * rnd(d.seed, id + 1)) * k - Vec3::Y * (2.2 + 1.8 * rnd(d.seed, id + 2)) * k;
            let from = snout - Vec3::Y * 0.1 + across * (rnd(d.seed, id + 3) - 0.5) * 0.3;
            let (kind, colour, size) = match i {
                0..=9 => (Kind::Drop, mix(SOIL, SOIL_DRY, rnd(d.seed, id + 4) * 0.4), (0.03 + 0.03 * rnd(d.seed, id + 5)) * k),
                10..=11 => (Kind::Drop, PEBBLE, (0.025 + 0.015 * rnd(d.seed, id + 5)) * k),
                _ => (Kind::Leaf, ROOT, (0.05 + 0.03 * rnd(d.seed, id + 5)) * k),
            };
            thrown(out, a, from, v, ground, size, colour, rnd(d.seed, id + 6), kind, i < 6);
        }
        if a < 0.7 {
            out.push(Bit {
                kind: Kind::Puff,
                pos: snout + d.forward * a * 0.6 - Vec3::Y * (0.15 + 0.3 * a),
                size: (0.25 + 0.5 * a) * k,
                colour: rgba(DUST, 0.3 * (1.0 - a / 0.7)),
                seed: rnd(d.seed, 900 + s as u32),
                age: a / 0.7,
                dir: Vec3::ZERO,
                stretch: 1.0,
            });
        }
    }
    let a = t - HEAVE;
    if a < 0.0 {
        return;
    }
    // The heave: a big spray out through the cone, landing 1.5-7.5 yalms out.
    for i in 0..44u32 {
        let id = 2000 + i * 7;
        let ang = (rnd(d.seed, id) * 2.0 - 1.0) * HALF;
        let dir = d.forward * ang.cos() + across * ang.sin();
        let up = (2.5 + 2.5 * rnd(d.seed, id + 1)) * k;
        let from = snout - Vec3::Y * 0.3;
        let land = lands(from, -Vec3::Y * up, ground);
        let dist = 1.5 + (REACH - 2.5) * rnd(d.seed, id + 2).powf(0.8);
        let v = dir * (dist / land.max(0.1)) - Vec3::Y * up;
        let (kind, colour, size) = match i {
            0..=31 => (Kind::Drop, mix(SOIL, SOIL_DRY, rnd(d.seed, id + 3) * 0.4), (0.035 + 0.04 * rnd(d.seed, id + 4)) * k),
            32..=38 => (Kind::Drop, PEBBLE, (0.03 + 0.02 * rnd(d.seed, id + 4)) * k),
            _ => (Kind::Leaf, ROOT, (0.06 + 0.04 * rnd(d.seed, id + 4)) * k),
        };
        thrown(out, a, from, v, ground, size, colour, rnd(d.seed, id + 5), kind, i < 24);
    }
    // A cloud of dust rolling out after it.
    if a < 1.6 {
        let q = a / 1.6;
        for i in 0..8u32 {
            let ang = ((i as f32 + 0.5) / 8.0 * 2.0 - 1.0) * HALF;
            let dir = d.forward * ang.cos() + across * ang.sin();
            out.push(Bit {
                kind: Kind::Puff,
                pos: snout + dir * (0.4 + REACH * 0.45 * (1.0 - (1.0 - q).powi(2))) - Vec3::Y * (0.4 + 0.5 * q) * k,
                size: (0.4 + 1.0 * q) * k,
                colour: rgba(DUST, 0.32 * (1.0 - q).powf(1.3) * smooth(0.0, 0.08, a)),
                seed: rnd(d.seed, 1500 + i),
                age: q,
                dir: Vec3::ZERO,
                stretch: 1.0,
            });
        }
    }
    // Now and then he turns something up: an acorn, or a truffle, landing near his snout and lying there.
    let find = rnd(d.seed, 3000);
    if find < 0.35 {
        let (colour, size) = if find < 0.25 { (ACORN, 0.05 * k) } else { (TRUFFLE, 0.07 * k) };
        let v = (d.forward * (1.2 + rnd(d.seed, 3001)) + across * (rnd(d.seed, 3002) - 0.5)) * k - Vec3::Y * 3.5 * k;
        let from = snout - Vec3::Y * 0.2;
        let land = lands(from, v, ground);
        if a < land {
            out.push(Bit { kind: Kind::Drop, pos: at(from, v, a), size, colour: rgba(colour, 1.0), seed: 0.3, age: 0.5, dir: v, stretch: 1.0 });
        } else if a - land < 8.0 {
            let p = at(from, v, land);
            out.push(Bit {
                kind: Kind::Drop,
                pos: Vec3::new(p.x, ground - size * 0.8, p.z),
                size,
                colour: rgba(colour, 1.0 - smooth(6.0, 8.0, a - land)),
                seed: 0.3,
                age: 0.5,
                dir: Vec3::X,
                stretch: 1.25,
            });
        }
    }
    // A faceful for everyone hit: dirt bursting at the head, a little dust hanging round it.
    for (n, &target) in d.targets.iter().enumerate() {
        let Some(p) = seen(target) else { continue };
        let head = p.feet - Vec3::Y * p.body.tall * 0.85;
        let b = a - 0.3;
        if !(0.0..2.0).contains(&b) {
            continue;
        }
        for i in 0..10u32 {
            let id = 4000 + n as u32 * 30 + i;
            let th = rnd(d.seed, id) * std::f32::consts::TAU;
            let v = Vec3::new(th.cos(), -0.3 - rnd(d.seed, id + 1), th.sin()) * (0.8 + 1.2 * rnd(d.seed, id + 2));
            thrown(out, b, head, v, p.feet.y, 0.025 * k, SOIL, rnd(d.seed, id + 3), Kind::Drop, false);
        }
        for i in 0..3u32 {
            let q = b / 2.0;
            let th = (i as f32 / 3.0 + q * 0.3) * std::f32::consts::TAU;
            out.push(Bit {
                kind: Kind::Puff,
                pos: head + Vec3::new(th.cos(), 0.0, th.sin()) * 0.25 - Vec3::Y * 0.1 * q,
                size: 0.25 + 0.3 * q,
                colour: rgba(DUST, 0.35 * (1.0 - q).powf(1.2) * smooth(0.0, 0.1, b)),
                seed: rnd(d.seed, 4500 + n as u32 * 3 + i),
                age: q,
                dir: Vec3::ZERO,
                stretch: 1.0,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boar() -> Body {
        Body { long: 3.7, wide: 1.7, tall: 2.3 }
    }

    fn person() -> Option<Seen> {
        Some(Seen { feet: Vec3::new(5.0, 0.0, 0.0), forward: -Vec3::X, body: Body { long: 0.6, wide: 0.5, tall: 1.8 } })
    }

    fn count(r: &Rooting, t: f32, k: Kind) -> usize {
        r.bits(t, |_| person()).iter().filter(|b| b.kind == k).count()
    }

    /// Nothing before the first scoop but the snout going down; dirt on each scoop; the big spray on the heave stays in
    /// the cone in front of him; the target gets a faceful; it all soaks in.
    #[test]
    fn rooting_timeline() {
        let mut r = Rooting::default();
        r.cast(0.0, 1, Vec3::ZERO, Vec3::X, boar(), vec![1, 2]);
        assert_eq!(r.bits(0.05, |_| person()).len(), 0);
        assert!(count(&r, SCOOPS[0] + 0.08, Kind::Drop) >= 10, "the first scoop's clods");
        assert!(count(&r, HEAVE + 0.15, Kind::Drop) > 40, "the heave's spray");
        assert!(count(&r, HEAVE + 0.3, Kind::Puff) >= 8, "the dust cloud");
        let after = r.bits(HEAVE + 3.0, |_| person());
        let specks: Vec<&Bit> = after.iter().filter(|b| b.kind == Kind::Patch).collect();
        assert!(specks.len() > 20);
        // In the cone in front: ahead of him, within the reach (from his snout) and the half angle.
        let snout = Vec3::X * 3.7 * 0.55;
        for b in &specks {
            let v = Vec3::new(b.pos.x - snout.x, 0.0, b.pos.z);
            assert!(v.length() < REACH + 0.5, "{b:?}");
            if v.length() > 1.0 {
                assert!(v.normalize().dot(Vec3::X) > HALF.cos() - 0.15, "{b:?}");
            }
        }
        // The faceful at the target's head.
        let face = r.bits(HEAVE + 0.4, |_| person());
        assert!(face.iter().any(|b| b.kind == Kind::Puff && (b.pos - Vec3::new(5.0, -1.53, 0.0)).length() < 0.6));
        r.expire(HEAVE + FURROW + 0.1);
        assert!(r.is_empty());
    }

    /// Nothing under the ground (Y is down).
    #[test]
    fn above_ground() {
        let mut r = Rooting::default();
        r.cast(0.0, 1, Vec3::ZERO, Vec3::Z, boar(), vec![2]);
        for i in 0..160 {
            let t = i as f32 * 0.05;
            for b in r.bits(t, |_| person()) {
                assert!(b.pos.y <= 0.001, "{t} {b:?}");
            }
        }
    }
}
