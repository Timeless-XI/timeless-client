//! Timeless XI: the Barkback Boar's Bark Shed (dat/custom_model.rs `OwnFx::Shed`), its own effect in place of the retail
//! one its mob skill borrows (1000 Needles). Timed to the bark shed motion (bks0, 2.3 s from the readied hunch since
//! 2026-12-16: the shake building, one violent snap at 0.88 s, the hit, a hang in the burst, then a settle):
//! - the warning: as he shivers and hunches, flakes of bark pop up off his back and rattle down, with a little dust;
//! - the snap: splinters of bark fly out all round him to the edge of the move's reach (8 yalms), spinning; about half
//!   stick upright in the ground where they land and stay a few seconds, the rest lie flat; a few big plates of bark
//!   flutter down near him; a ring of bark dust rolls out;
//! - everyone the move hit has a few shards fly straight at them, bursting into chips on impact;
//! - afterwards his back looks freshly shed (pale raw wood where the bark was, zone.wgsl `bark_shed`), darkening back
//!   over a minute.
//!
//! Everything is worked out from the clock each frame (render/mud.rs draws it).

use super::mud::{Body, Seen};
use crate::render::mud::{Bit, Kind};
use glam::Vec3;
use std::collections::HashMap;

/// Seconds into the move: the warning, the snap (the hit), the move's end.
const WARN: (f32, f32) = (0.0, 0.77);
const SNAP: f32 = 0.88;
/// How far the splinters fly at most (yalms: the server's 8-yalm radius) and how long they last on the ground.
const REACH: f32 = 8.0;
const STUCK: f32 = 5.0;
const LYING: f32 = 4.0;
/// Shards at each target: how many, and how long they take to get there.
const AT_TARGET: u32 = 5;
const TO_TARGET: f32 = 0.25;
/// The shed look: full by then, holding, back to his bark by then (after the snap).
const SHED_HOLD: f32 = 8.0;
const SHED_BACK: f32 = 60.0;
/// Gravity (yalms a second, Y down) and the splinters' air drag.
const G: f32 = 9.0;
const DRAG: f32 = 0.9;

const BARK: [f32; 3] = [0.36, 0.26, 0.17];
const BARK_DARK: [f32; 3] = [0.24, 0.17, 0.11];
const WOOD: [f32; 3] = [0.62, 0.48, 0.32];
const DUST: [f32; 3] = [0.5, 0.42, 0.33];

#[derive(Clone, Debug)]
struct Shed {
    id: u32,
    at: f32,
    origin: Vec3,
    forward: Vec3,
    body: Body,
    seed: u32,
    targets: Vec<u32>,
    /// Where each target's chest was as the shards left (they keep going there if the target moves out of sight).
    aim: HashMap<u32, Vec3>,
}

#[derive(Default)]
pub struct Bark {
    sheds: Vec<Shed>,
    /// When each one last shed (for the look of his back).
    shed_at: HashMap<u32, f32>,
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

/// A thrown bit: from `p0` at `v` (horizontal slowed by drag, vertical by gravity). Where it is `t` in, and when it
/// comes down to `ground` (Y down).
fn flight(p0: Vec3, v: Vec3, t: f32) -> Vec3 {
    let e = (1.0 - (-DRAG * t).exp()) / DRAG;
    Vec3::new(p0.x + v.x * e, p0.y + v.y * t + 0.5 * G * t * t, p0.z + v.z * e)
}

fn lands(p0: Vec3, v: Vec3, ground: f32) -> f32 {
    let d = ground - p0.y;
    (-v.y + (v.y * v.y + 2.0 * G * d).max(0.0).sqrt()) / G
}

impl Bark {
    /// `id` sheds its bark now at `origin` (the ground under him), facing `forward`, hitting `targets`.
    pub fn cast(&mut self, now: f32, id: u32, origin: Vec3, forward: Vec3, body: Body, targets: Vec<u32>) {
        let mut forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
        if forward == Vec3::ZERO {
            forward = Vec3::X;
        }
        let targets = targets.into_iter().filter(|&t| t != id).collect();
        let seed = id.wrapping_mul(0x2545_f491) ^ now.to_bits();
        self.sheds.push(Shed { id, at: now, origin, forward, body, seed, targets, aim: HashMap::new() });
        self.shed_at.insert(id, now + SNAP);
    }

    pub fn is_empty(&self) -> bool {
        self.sheds.is_empty()
    }

    /// The targets whose shards are coming, for where they are.
    pub fn targets(&self) -> Vec<u32> {
        self.sheds.iter().flat_map(|s| s.targets.iter().copied()).collect()
    }

    /// How freshly shed `id`'s back looks (1 just shed .. 0 his bark back).
    pub fn shed(&self, id: u32, now: f32) -> f32 {
        self.shed_at.get(&id).map_or(0.0, |&t| smooth(t - 0.05, t + 0.15, now) * (1.0 - smooth(t + SHED_HOLD, t + SHED_BACK, now)))
    }

    /// Drops what is over; his shed look goes with him.
    pub fn expire(&mut self, now: f32, about: impl Fn(u32) -> bool) {
        self.sheds.retain(|s| now - s.at < SNAP + STUCK + 3.0);
        self.shed_at.retain(|id, t| about(*id) && now < *t + SHED_BACK);
    }

    /// This frame's bits; `seen` where the targets are.
    pub fn bits(&mut self, now: f32, seen: impl Fn(u32) -> Option<Seen>) -> Vec<Bit> {
        let mut out = Vec::new();
        for s in &mut self.sheds {
            let t = now - s.at;
            if t < 0.0 {
                continue;
            }
            if t >= SNAP && s.aim.is_empty() {
                for &id in &s.targets {
                    if let Some(p) = seen(id) {
                        s.aim.insert(id, p.feet - Vec3::Y * p.body.tall * 0.6);
                    }
                }
            }
            shed_bits(s, t, &seen, &mut out);
        }
        out.truncate(crate::render::mud::MAX);
        out
    }
}

fn shed_bits(s: &Shed, t: f32, seen: &impl Fn(u32) -> Option<Seen>, out: &mut Vec<Bit>) {
    let across = Vec3::new(-s.forward.z, 0.0, s.forward.x);
    let ground = s.origin.y;
    let back = |a: f32, b: f32| s.origin + s.forward * a * s.body.long * 0.4 + across * b * s.body.wide * 0.35 - Vec3::Y * s.body.tall * 0.92;
    let k = (s.body.tall / 2.3).clamp(0.4, 2.0).sqrt();
    // The warning: flakes of bark pop up off his back and rattle down, a little dust.
    if t < WARN.1 + 0.6 {
        let n = ((t.min(WARN.1) - WARN.0) / 0.07).floor().max(-1.0) as i32;
        for j in 0..=n {
            let j = j as u32;
            let t0 = WARN.0 + j as f32 * 0.07;
            let a = t - t0;
            let from = back(rnd(s.seed, j) * 2.0 - 1.0, rnd(s.seed, j + 1) * 2.0 - 1.0);
            let v = Vec3::new((rnd(s.seed, j + 2) - 0.5) * 1.2, -(1.2 + 1.0 * rnd(s.seed, j + 3)), (rnd(s.seed, j + 4) - 0.5) * 1.2);
            let land = lands(from, v, ground);
            if a < 0.0 || a > land {
                continue;
            }
            out.push(Bit {
                kind: Kind::Leaf,
                pos: flight(from, v, a),
                size: 0.05 * k,
                colour: rgba(mix(BARK, BARK_DARK, rnd(s.seed, j + 5)), 1.0),
                seed: rnd(s.seed, j + 6),
                age: 0.0,
                dir: Vec3::new(rnd(s.seed, j + 7) * 6.28 + a * 9.0, (a * 14.0).cos() * 0.6, 0.0),
                stretch: 1.0,
            });
        }
        for j in 0..3u32 {
            let t0 = 0.3 + j as f32 * 0.25;
            let a = t - t0;
            if !(0.0..0.8).contains(&a) {
                continue;
            }
            out.push(Bit {
                kind: Kind::Puff,
                pos: back(rnd(s.seed, j + 40) * 1.6 - 0.8, rnd(s.seed, j + 41) - 0.5) - Vec3::Y * a * 0.3,
                size: (0.25 + 0.4 * a) * k,
                colour: rgba(DUST, 0.18 * (1.0 - a / 0.8)),
                seed: rnd(s.seed, j + 42),
                age: a / 0.8,
                dir: Vec3::ZERO,
                stretch: 1.0,
            });
        }
    }
    if t < SNAP {
        return;
    }
    let a = t - SNAP;
    // Splinters all round, to the edge of the move's reach: half stick in the ground, half lie.
    for i in 0..40u32 {
        let id = 100 + i * 8;
        let theta = (i as f32 + rnd(s.seed, id)) / 40.0 * std::f32::consts::TAU;
        let dir = Vec3::new(theta.cos(), 0.0, theta.sin());
        let from = s.origin + dir * s.body.wide * 0.4 - Vec3::Y * s.body.tall * (0.55 + 0.35 * rnd(s.seed, id + 1));
        // Where it comes down: 45-100% of REACH out from his side; the speed that takes it there by then.
        let want = REACH * (0.45 + 0.55 * rnd(s.seed, id + 2)) - s.body.wide * 0.4;
        let up = 1.0 + 2.0 * rnd(s.seed, id + 3);
        let land = lands(from, -Vec3::Y * up, ground);
        let e = (1.0 - (-DRAG * land).exp()) / DRAG;
        let v = dir * (want / e.max(0.05)) - Vec3::Y * up;
        let stick = rnd(s.seed, id + 4) < 0.5;
        let colour = mix(BARK, WOOD, rnd(s.seed, id + 5) * 0.5);
        let size = (0.065 + 0.04 * rnd(s.seed, id + 6)) * k;
        if a < land {
            out.push(Bit {
                kind: Kind::Leaf,
                pos: flight(from, v, a),
                size,
                colour: rgba(colour, 1.0),
                seed: rnd(s.seed, id + 7),
                age: 0.0,
                dir: Vec3::new(rnd(s.seed, id + 8) * 6.28 + a * 18.0, 0.3 * (a * 20.0).cos().signum(), 0.0),
                stretch: 1.0,
            });
            continue;
        }
        let at = flight(from, v, land);
        let left = a - land;
        if stick && left < STUCK {
            let fade = 1.0 - smooth(STUCK - 1.0, STUCK, left);
            out.push(Bit {
                kind: Kind::Shard,
                pos: Vec3::new(at.x, ground + 0.02, at.z),
                size: size * 0.7,
                colour: rgba(colour, fade),
                seed: rnd(s.seed, id + 9),
                age: 0.0,
                dir: Vec3::new((rnd(s.seed, id + 10) - 0.5) * 0.8, 0.0, 0.0),
                stretch: (3.5 + 2.5 * rnd(s.seed, id + 11)) * (1.0 - 0.6 * smooth(STUCK - 1.0, STUCK, left)),
            });
        } else if !stick && left < LYING {
            out.push(Bit {
                kind: Kind::Leaf,
                pos: Vec3::new(at.x, ground, at.z),
                size,
                colour: rgba(mix(colour, BARK_DARK, 0.3), 1.0 - smooth(LYING - 1.5, LYING, left)),
                seed: rnd(s.seed, id + 7),
                age: 0.0,
                dir: Vec3::new(theta + rnd(s.seed, id + 12) * 0.6, 0.35, 1.0),
                stretch: 1.0,
            });
        }
    }
    // A few big plates of bark, slower, fluttering down near him.
    for i in 0..8u32 {
        let id = 600 + i * 8;
        let theta = rnd(s.seed, id) * std::f32::consts::TAU;
        let dir = Vec3::new(theta.cos(), 0.0, theta.sin());
        let from = back(rnd(s.seed, id + 1) * 1.6 - 0.8, rnd(s.seed, id + 2) * 1.6 - 0.8);
        let v = dir * (1.5 + 2.0 * rnd(s.seed, id + 3)) - Vec3::Y * (1.5 + 1.5 * rnd(s.seed, id + 4));
        // Plates catch the air: a slower fall than the splinters (half the gravity).
        let land = {
            let d = ground - from.y;
            (-v.y + (v.y * v.y + G * d).max(0.0).sqrt()) / (0.5 * G)
        };
        let at_t = |tt: f32| {
            let e = (1.0 - (-DRAG * 2.0 * tt).exp()) / (DRAG * 2.0);
            Vec3::new(from.x + v.x * e, from.y + v.y * tt + 0.25 * G * tt * tt, from.z + v.z * e)
        };
        let size = (0.12 + 0.07 * rnd(s.seed, id + 5)) * k;
        let colour = mix(BARK_DARK, BARK, rnd(s.seed, id + 6));
        if a < land {
            out.push(Bit {
                kind: Kind::Leaf,
                pos: at_t(a),
                size,
                colour: rgba(colour, 1.0),
                seed: rnd(s.seed, id + 7),
                age: 0.0,
                dir: Vec3::new(rnd(s.seed, id + 8) * 6.28 + a * 5.0, (a * 7.0).cos(), 0.0),
                stretch: 1.0,
            });
        } else if a - land < STUCK + 1.0 {
            let p = at_t(land);
            out.push(Bit {
                kind: Kind::Leaf,
                pos: Vec3::new(p.x, ground, p.z),
                size,
                colour: rgba(colour, 1.0 - smooth(STUCK - 1.0, STUCK + 1.0, a - land)),
                seed: rnd(s.seed, id + 7),
                age: 0.0,
                dir: Vec3::new(rnd(s.seed, id + 9) * 6.28, 1.0, 1.0),
                stretch: 1.0,
            });
        }
    }
    // A ring of bark dust rolling out.
    if a < 1.6 {
        let q = a / 1.6;
        for i in 0..14u32 {
            let theta = (i as f32 + rnd(s.seed, 900 + i)) / 14.0 * std::f32::consts::TAU;
            let r = s.body.wide * 0.6 + (REACH * 0.45) * (1.0 - (1.0 - q).powi(2));
            out.push(Bit {
                kind: Kind::Puff,
                pos: s.origin + Vec3::new(theta.cos() * r, 0.0, theta.sin() * r) - Vec3::Y * (0.3 + 0.4 * q) * k,
                size: (0.4 + 0.9 * q) * k,
                colour: rgba(DUST, 0.3 * (1.0 - q).powf(1.3) * smooth(0.0, 0.1, a)),
                seed: rnd(s.seed, 950 + i),
                age: q,
                dir: Vec3::ZERO,
                stretch: 1.0,
            });
        }
    }
    // Shards straight at everyone hit, bursting into chips on them.
    for (n, target) in s.targets.iter().enumerate() {
        let Some(aim) = s.aim.get(target).copied().or_else(|| seen(*target).map(|p| p.feet - Vec3::Y * p.body.tall * 0.6))
        else {
            continue;
        };
        let from = s.origin - Vec3::Y * s.body.tall * 0.7;
        for j in 0..AT_TARGET {
            let id = 2000 + n as u32 * 50 + j;
            let delay = 0.03 * j as f32;
            let u = (a - delay) / TO_TARGET;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let wob = Vec3::new(rnd(s.seed, id) - 0.5, rnd(s.seed, id + 1) - 0.5, rnd(s.seed, id + 2) - 0.5) * 0.4 * (1.0 - u);
            let pos = from.lerp(aim, u) - Vec3::Y * 0.3 * 4.0 * u * (1.0 - u) + wob;
            out.push(Bit {
                kind: Kind::Drop,
                pos,
                size: 0.045 * k,
                colour: rgba(mix(BARK, WOOD, 0.4), 1.0),
                seed: rnd(s.seed, id + 3),
                age: u,
                dir: aim - from,
                stretch: 2.6,
            });
        }
        let b = a - TO_TARGET;
        if (0.0..1.2).contains(&b) {
            for j in 0..10u32 {
                let id = 3000 + n as u32 * 50 + j;
                let th = rnd(s.seed, id) * std::f32::consts::TAU;
                let v = Vec3::new(th.cos(), -(0.5 + rnd(s.seed, id + 1)), th.sin()) * (1.0 + 1.5 * rnd(s.seed, id + 2));
                let p = aim + v * b + Vec3::Y * 0.5 * G * b * b;
                if p.y >= ground {
                    continue;
                }
                out.push(Bit {
                    kind: Kind::Leaf,
                    pos: p,
                    size: 0.025 * k,
                    colour: rgba(mix(BARK, WOOD, rnd(s.seed, id + 3)), 1.0 - smooth(0.8, 1.2, b)),
                    seed: rnd(s.seed, id + 4),
                    age: 0.0,
                    dir: Vec3::new(b * 16.0 + th, (b * 22.0).cos() * 0.6, 0.0),
                    stretch: 1.0,
                });
            }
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
        Some(Seen { feet: Vec3::new(5.0, 0.0, 0.0), forward: Vec3::X, body: Body { long: 0.6, wide: 0.5, tall: 1.8 } })
    }

    fn count(b: &mut Bark, t: f32, k: Kind) -> usize {
        b.bits(t, |_| person()).iter().filter(|x| x.kind == k).count()
    }

    /// Flakes rattle off his back in the warning; the snap throws splinters, plates and dust; splinters land, half
    /// stuck upright, within the move's reach; shards reach each target and burst; all gone in time.
    #[test]
    fn bark_shed_timeline() {
        let mut b = Bark::default();
        b.cast(0.0, 1, Vec3::ZERO, Vec3::X, boar(), vec![1, 2]);
        assert!(count(&mut b, 0.6, Kind::Leaf) > 3, "flakes in the warning");
        assert_eq!(count(&mut b, 0.6, Kind::Shard), 0);
        assert!(count(&mut b, SNAP + 0.1, Kind::Leaf) > 40, "the splinters and plates");
        assert!(count(&mut b, SNAP + 0.3, Kind::Puff) >= 14, "the dust ring");
        assert!(count(&mut b, SNAP + 0.1, Kind::Drop) >= 3, "shards on the way to the target (not to himself)");
        let landed = b.bits(SNAP + 2.5, |_| person());
        let stuck: Vec<&Bit> = landed.iter().filter(|x| x.kind == Kind::Shard).collect();
        assert!(stuck.len() > 10 && stuck.len() < 30, "about half stick: {}", stuck.len());
        assert!(stuck.iter().all(|x| Vec3::new(x.pos.x, 0.0, x.pos.z).length() <= REACH + 0.5), "within reach");
        assert!(stuck.iter().all(|x| Vec3::new(x.pos.x, 0.0, x.pos.z).length() >= 2.0), "out round him");
        assert!(b.shed(1, SNAP + 1.0) > 0.99 && b.shed(1, SNAP + 30.0) < 0.7 && b.shed(1, SNAP + SHED_BACK) == 0.0);
        b.expire(SNAP + STUCK + 3.5, |_| true);
        assert!(b.is_empty());
        assert!(b.shed(1, SNAP + 20.0) > 0.0, "his back stays shed a while");
        b.expire(SNAP + 20.0, |_| false);
        assert_eq!(b.shed(1, SNAP + 20.0), 0.0);
    }

    /// Nothing under the ground (Y is down) or past the reach.
    #[test]
    fn stays_in_reach() {
        let mut b = Bark::default();
        b.cast(0.0, 1, Vec3::ZERO, Vec3::X, boar(), vec![2]);
        for i in 0..200 {
            let t = i as f32 * 0.05;
            for x in b.bits(t, |_| person()) {
                assert!(x.pos.y <= 0.021, "{t} {x:?}");
                assert!(Vec3::new(x.pos.x, 0.0, x.pos.z).length() < REACH + 2.0, "{t} {x:?}");
            }
        }
    }
}
