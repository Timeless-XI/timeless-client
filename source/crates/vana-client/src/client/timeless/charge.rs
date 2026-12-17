//! Timeless XI: the Barkback Boar's Thornback Charge (dat/custom_model.rs `OwnFx::Charge`), its own effect in place of
//! the retail one its mob skill borrows (Sheep Charge). Timed to the slowed charge motion (chg0, 2.33 s from his
//! readied brace: one scrape of the left front hoof, a held glare, the bounding rush, the tusks hooking at 1.09 s, the
//! hit, a hang, the step back):
//! - the scrape throws dust and grit back off the hoof;
//! - the rush kicks dust up behind him at each bound;
//! - the hit: a burst of dirt and pebbles thrown forward through the cone (the server's 10 yalms), a ring of dust
//!   rolling out, a scar of torn ground in front of him, and the camera jolts (client/mod.rs `custom_kicks`);
//! - everyone the move hit takes a burst of dust at the chest, grit flung the way they were knocked.
//!
//! Everything is worked out from the clock each frame (render/mud.rs draws it).

use super::mud::{Body, Seen};
use crate::render::mud::{Bit, Kind};
use glam::Vec3;

/// Seconds into the move: the scrape (dragging back), the bounds of the rush, the hit (move_timing.py's warp).
const SCRAPE: (f32, f32) = (0.22, 0.48);
const BOUNDS: [f32; 4] = [0.79, 0.9, 0.99, 1.03];
pub const HIT: f32 = 1.088;
/// The cone (server: 10 yalms; the dirt goes about two thirds of it) and its half angle.
const REACH: f32 = 7.0;
const HALF: f32 = 0.6;
const SCAR: f32 = 10.0;
const SPECKS: f32 = 5.0;
const G: f32 = 9.0;

const SOIL: [f32; 3] = [0.27, 0.2, 0.13];
const SOIL_DRY: [f32; 3] = [0.42, 0.34, 0.25];
const PEBBLE: [f32; 3] = [0.48, 0.47, 0.44];
const DUST: [f32; 3] = [0.52, 0.44, 0.34];
const SCARRED: [f32; 3] = [0.22, 0.16, 0.1];

#[derive(Clone, Debug)]
struct Rush {
    at: f32,
    origin: Vec3,
    forward: Vec3,
    body: Body,
    seed: u32,
    targets: Vec<u32>,
}

#[derive(Default)]
pub struct Charge {
    rushes: Vec<Rush>,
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

fn bit(kind: Kind, pos: Vec3, size: f32, colour: [f32; 3], a: f32, seed: f32, age: f32, dir: Vec3, stretch: f32) -> Bit {
    Bit { kind, pos, size, colour: [colour[0], colour[1], colour[2], a.clamp(0.0, 1.0)], seed, age, dir, stretch }
}

/// A bit thrown from `p0` at `v`: when it comes down to `ground` (Y down), and where it is at `t`.
fn lands(p0: Vec3, v: Vec3, ground: f32) -> f32 {
    let d = ground - p0.y;
    (-v.y + (v.y * v.y + 2.0 * G * d).max(0.0).sqrt()) / G
}

fn at(p0: Vec3, v: Vec3, t: f32) -> Vec3 {
    p0 + v * t + Vec3::Y * 0.5 * G * t * t
}

/// One thrown bit: in the air, then a speck where it landed (`speck`).
#[allow(clippy::too_many_arguments)]
fn thrown(out: &mut Vec<Bit>, a: f32, from: Vec3, v: Vec3, ground: f32, size: f32, colour: [f32; 3], seed: f32, speck: bool) {
    if a < 0.0 {
        return;
    }
    let land = lands(from, v, ground);
    if a < land {
        out.push(bit(Kind::Drop, at(from, v, a), size, colour, 1.0, seed, a / land, v + Vec3::Y * G * a, 1.2));
    } else if speck && a - land < SPECKS {
        let p = at(from, v, land);
        let left = a - land;
        out.push(bit(Kind::Patch, Vec3::new(p.x, ground, p.z), size * 1.6, mix(colour, SOIL_DRY, 0.4 * left / SPECKS), 0.85 * (1.0 - smooth(SPECKS * 0.5, SPECKS, left)), seed, 0.5, Vec3::new(v.x, 0.0, v.z), 1.3));
    }
}

impl Charge {
    /// `id` charges from `origin` (the ground under him), facing `forward`, the move hitting `targets`.
    pub fn cast(&mut self, now: f32, id: u32, origin: Vec3, forward: Vec3, body: Body, targets: Vec<u32>) {
        let mut forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
        if forward == Vec3::ZERO {
            forward = Vec3::X;
        }
        let targets = targets.into_iter().filter(|&t| t != id).collect();
        self.rushes.push(Rush { at: now, origin, forward, body, seed: id.wrapping_mul(0x2545_f491) ^ now.to_bits(), targets });
    }

    pub fn is_empty(&self) -> bool {
        self.rushes.is_empty()
    }

    pub fn targets(&self) -> Vec<u32> {
        self.rushes.iter().flat_map(|r| r.targets.iter().copied()).collect()
    }

    pub fn expire(&mut self, now: f32) {
        self.rushes.retain(|r| now - r.at < HIT + SCAR);
    }

    /// This frame's bits; `seen` where the targets are.
    pub fn bits(&self, now: f32, seen: impl Fn(u32) -> Option<Seen>) -> Vec<Bit> {
        let mut out = Vec::new();
        for r in &self.rushes {
            rush_bits(r, now - r.at, &seen, &mut out);
        }
        out.truncate(crate::render::mud::MAX);
        out
    }
}

fn rush_bits(r: &Rush, t: f32, seen: &impl Fn(u32) -> Option<Seen>, out: &mut Vec<Bit>) {
    if t < 0.0 {
        return;
    }
    let k = (r.body.tall / 2.3).clamp(0.4, 2.0).sqrt();
    let across = Vec3::new(-r.forward.z, 0.0, r.forward.x);
    let ground = r.origin.y;
    // The scrape: dust and grit back off the left front hoof.
    let hoof = r.origin + r.forward * r.body.long * 0.35 + across * r.body.wide * 0.3;
    let a = t - SCRAPE.0;
    if (0.0..1.2).contains(&a) {
        let q = a / 1.2;
        for i in 0..3u32 {
            let p = hoof - r.forward * (0.3 + 0.9 * q) * k - Vec3::Y * (0.1 + 0.35 * q + 0.1 * i as f32) * k;
            out.push(bit(Kind::Puff, p, (0.25 + 0.5 * q) * k, DUST, 0.3 * (1.0 - q) * smooth(0.0, 0.1, a), rnd(r.seed, 10 + i), q, Vec3::ZERO, 1.0));
        }
    }
    for i in 0..8u32 {
        let st = SCRAPE.0 + (SCRAPE.1 - SCRAPE.0) * rnd(r.seed, 20 + i);
        let v = (-r.forward * (1.2 + 1.5 * rnd(r.seed, 21 + i)) + across * (rnd(r.seed, 22 + i) - 0.5)) * k - Vec3::Y * (1.5 + rnd(r.seed, 23 + i)) * k;
        thrown(out, t - st, hoof, v, ground, 0.025 * k, SOIL, rnd(r.seed, 24 + i), i < 4);
    }
    // The rush: dust kicked up behind him at each bound.
    for (b, &bt) in BOUNDS.iter().enumerate() {
        let a = t - bt;
        if !(0.0..1.4).contains(&a) {
            continue;
        }
        let q = a / 1.4;
        for i in 0..3u32 {
            let side = (i as f32 - 1.0) * 0.5;
            let p = r.origin - r.forward * (r.body.long * 0.2 + 0.8 * q) * k + across * side * r.body.wide
                - Vec3::Y * (0.15 + 0.5 * q) * k;
            out.push(bit(Kind::Puff, p, (0.35 + 0.6 * q) * k, DUST, 0.26 * (1.0 - q).powf(1.2) * smooth(0.0, 0.08, a), rnd(r.seed, 50 + b as u32 * 5 + i), q, Vec3::ZERO, 1.0));
        }
    }
    let a = t - HIT;
    if a < 0.0 {
        return;
    }
    let tusks = r.origin + r.forward * r.body.long * 0.62;
    // The scar of torn ground in front of him.
    let fade = 1.0 - smooth(SCAR - 3.0, SCAR, a);
    out.push(bit(Kind::Patch, tusks + r.forward * 0.4 * k, (0.35 + 0.25 * smooth(0.0, 0.2, a)) * r.body.long * 0.5, SCARRED, 0.85 * fade, rnd(r.seed, 100), 0.5, r.forward, 2.2));
    // Dirt and pebbles thrown forward through the cone.
    for i in 0..36u32 {
        let id = 200 + i * 7;
        let ang = (rnd(r.seed, id) * 2.0 - 1.0) * HALF;
        let dir = r.forward * ang.cos() + across * ang.sin();
        let up = (1.8 + 2.2 * rnd(r.seed, id + 1)) * k;
        let from = tusks - Vec3::Y * 0.3 * k;
        let land = lands(from, -Vec3::Y * up, ground);
        let dist = 1.0 + (REACH - 1.0) * rnd(r.seed, id + 2).powf(0.9);
        let v = dir * (dist / land.max(0.1)) - Vec3::Y * up;
        let (c, size) = if i < 28 { (mix(SOIL, SOIL_DRY, rnd(r.seed, id + 3) * 0.4), (0.035 + 0.035 * rnd(r.seed, id + 4)) * k) } else { (PEBBLE, 0.03 * k) };
        thrown(out, a, from, v, ground, size, c, rnd(r.seed, id + 5), i < 20);
    }
    // A ring of dust rolling out, more of it forward.
    if a < 1.8 {
        let q = a / 1.8;
        for i in 0..12u32 {
            let th = (i as f32 + 0.5) / 12.0 * std::f32::consts::TAU;
            let dir = r.forward * th.cos() + across * th.sin();
            let reach = (1.0 + 1.2 * th.cos().max(0.0)) * 2.2 * k;
            let p = tusks - r.forward * r.body.long * 0.3 + dir * (0.5 + reach * (1.0 - (1.0 - q).powi(2))) - Vec3::Y * (0.25 + 0.45 * q) * k;
            out.push(bit(Kind::Puff, p, (0.45 + 0.9 * q) * k, DUST, 0.3 * (1.0 - q).powf(1.3) * smooth(0.0, 0.06, a), rnd(r.seed, 300 + i), q, Vec3::ZERO, 1.0));
        }
    }
    // A burst at each one hit, grit flung the way they were knocked.
    for (n, &target) in r.targets.iter().enumerate() {
        let Some(p) = seen(target) else { continue };
        let chest = p.feet - Vec3::Y * p.body.tall * 0.55;
        let away = Some(Vec3::new(p.feet.x - r.origin.x, 0.0, p.feet.z - r.origin.z)).filter(|v| v.length() > 1e-3).map_or(r.forward, |v| v.normalize());
        let b = a - 0.05;
        if !(0.0..2.5).contains(&b) {
            continue;
        }
        for i in 0..3u32 {
            let q = (b / 1.2).min(1.0);
            let p2 = chest + away * (0.2 + 0.6 * q) + Vec3::new((i as f32 - 1.0) * 0.25, -0.2 * q, 0.0);
            out.push(bit(Kind::Puff, p2, 0.3 + 0.4 * q, DUST, 0.35 * (1.0 - q) * smooth(0.0, 0.05, b), rnd(r.seed, 400 + n as u32 * 3 + i), q, Vec3::ZERO, 1.0));
        }
        for i in 0..10u32 {
            let id = 500 + n as u32 * 20 + i;
            let v = (away * (1.5 + 2.0 * rnd(r.seed, id)) + Vec3::new(rnd(r.seed, id + 1) - 0.5, 0.0, rnd(r.seed, id + 2) - 0.5) * 1.5) - Vec3::Y * (1.0 + 1.5 * rnd(r.seed, id + 3));
            thrown(out, b, chest, v, p.feet.y, 0.025, SOIL, rnd(r.seed, id + 4), false);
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
        Some(Seen { feet: Vec3::new(4.0, 0.0, 0.5), forward: -Vec3::X, body: Body { long: 0.6, wide: 0.5, tall: 1.8 } })
    }

    fn count(c: &Charge, t: f32, k: Kind) -> usize {
        c.bits(t, |_| person()).iter().filter(|b| b.kind == k).count()
    }

    /// Dust off the scrape, dust behind at the bounds, the hit's spray through the cone in front and its ring, a burst
    /// at the one hit; nothing under the ground; gone in the end.
    #[test]
    fn charge_timeline() {
        let mut c = Charge::default();
        c.cast(0.0, 1, Vec3::ZERO, Vec3::X, boar(), vec![1, 2]);
        assert_eq!(c.bits(0.1, |_| person()).len(), 0);
        assert!(count(&c, 0.4, Kind::Puff) >= 3, "the scrape's dust");
        assert!(count(&c, 0.95, Kind::Puff) >= 6, "the rush's dust");
        assert!(count(&c, HIT + 0.2, Kind::Drop) > 30, "the hit's spray");
        assert!(count(&c, HIT + 0.3, Kind::Puff) >= 12, "the ring");
        let later = c.bits(HIT + 3.0, |_| person());
        let tusks = Vec3::X * 3.7 * 0.62;
        // The hit's specks (not the scrape's, behind his hooves) lie in the cone in front.
        for b in later.iter().filter(|b| b.kind == Kind::Patch && b.size < 0.2 && b.pos.x > tusks.x) {
            let v = Vec3::new(b.pos.x - tusks.x, 0.0, b.pos.z);
            if v.length() > 1.0 {
                assert!(v.normalize().x > HALF.cos() - 0.2 && v.length() < REACH + 0.8, "{b:?}");
            }
        }
        assert!(c.bits(HIT + 0.3, |_| person()).iter().any(|b| b.kind == Kind::Puff && (b.pos - Vec3::new(4.0, -1.0, 0.5)).length() < 1.2), "the burst at the one hit");
        for i in 0..200 {
            for b in c.bits(i as f32 * 0.05, |_| person()) {
                assert!(b.pos.y <= 0.001, "{b:?}");
            }
        }
        c.expire(HIT + SCAR + 0.1);
        assert!(c.is_empty());
    }
}
