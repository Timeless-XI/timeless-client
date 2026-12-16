//! Timeless XI: a monster wallowing in mud (the Barkback Boar's Wallow, dat/custom_model.rs `own_fx`), its own effect in
//! place of the retail one its mob skill borrows. Timed to the wallow motion (wal0): as he flops onto his side a splash
//! of mud and a puff of dry dirt go up and a wet patch spreads under him; rolling, he flicks clods off his flanks; on
//! the shake-off a ring of droplets flies off him. Droplets land as specks round the patch, and the patch dries and
//! fades over about twenty seconds. While the Evasion Boost it gives him lasts, his lower body and sides are muddy
//! (zone.wgsl mud_coat), drying off as it wears off.
//!
//! Everything here is worked out from the clock each frame (render/mud.rs draws it): nothing is kept per bit.

use crate::render::mud::{Bit, Kind};
use glam::Vec3;
use std::collections::HashMap;

/// Seconds into the wallow: the flop onto his side, the roll, the shake-off (wal0, 30 frames a second).
const FLOP: f32 = 0.9;
const ROLL: (f32, f32) = (1.05, 2.2);
const SHAKE: f32 = 2.78;
/// The patch is fully grown by then, starts to fade then, and is gone then (after the start).
const GROWN: f32 = 2.4;
const FADE: f32 = 14.0;
const GONE: f32 = 20.0;
/// Evasion Boost from Wallow (server modules/barkback mobskills/wallow.lua: 60 s), and how long he takes to dry.
const BOOST: f32 = 60.0;
const DRY: f32 = 10.0;
/// Gravity (yalms a second, Y down).
const G: f32 = 9.0;

const WET: [f32; 3] = [0.17, 0.12, 0.075];
const DRIED: [f32; 3] = [0.30, 0.245, 0.175];
const DIRT: [f32; 3] = [0.52, 0.43, 0.32];
const DROP: [f32; 3] = [0.21, 0.15, 0.095];

#[derive(Clone, Copy, Debug)]
struct Splash {
    at: f32,
    /// Under him, on the ground.
    origin: Vec3,
    /// His facing (unit, XZ).
    forward: Vec3,
    /// His size (the model's scale x the actor's).
    size: Body,
    seed: u32,
}

/// The body's measure in yalms: long, wide, tall.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub long: f32,
    pub wide: f32,
    pub tall: f32,
}

#[derive(Clone, Copy, Debug)]
struct Coat {
    from: f32,
    dry_at: f32,
}

#[derive(Default)]
pub struct Mud {
    splashes: Vec<Splash>,
    coats: HashMap<u32, Coat>,
}

/// A number 0..1 from a seed and a bit's index.
fn rnd(seed: u32, i: u32) -> f32 {
    let mut x = seed ^ i.wrapping_mul(0x9e37_79b9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One flung droplet: where it starts and how fast, when.
struct Fling {
    at: f32,
    from: Vec3,
    v: Vec3,
    size: f32,
}

impl Splash {
    fn across(&self) -> Vec3 {
        Vec3::new(-self.forward.z, 0.0, self.forward.x)
    }

    /// A point on his outline at the ground (angle 0..1 round him), pushed out by `out` of his half-size.
    fn rim(&self, a: f32, out: f32) -> (Vec3, Vec3) {
        let t = a * std::f32::consts::TAU;
        let (c, s) = (t.cos(), t.sin());
        let p = self.forward * c * self.size.long * 0.5 * out + self.across() * s * self.size.wide * 0.5 * out;
        let n = (self.forward * c * self.size.wide + self.across() * s * self.size.long).normalize_or_zero();
        (self.origin + p, n)
    }

    /// Every droplet of the wallow: the splash as he lands, the clods off his flanks as he rolls, the shake-off.
    fn flings(&self) -> Vec<Fling> {
        let s = self.size.tall.max(0.3);
        let k = s.sqrt();
        let mut out = Vec::new();
        for i in 0..24u32 {
            let (p, n) = self.rim(rnd(self.seed, i), 0.7 + 0.3 * rnd(self.seed, i + 100));
            let up = (2.0 + 1.6 * rnd(self.seed, i + 200)) * k;
            let away = (1.0 + 1.3 * rnd(self.seed, i + 300)) * k;
            out.push(Fling {
                at: FLOP + 0.08 * rnd(self.seed, i + 400),
                from: p - Vec3::Y * 0.05,
                v: n * away - Vec3::Y * up,
                size: (0.024 + 0.022 * rnd(self.seed, i + 500)) * k,
            });
        }
        for i in 0..18u32 {
            let side = if rnd(self.seed, i + 600) < 0.5 { -1.0 } else { 1.0 };
            let along = rnd(self.seed, i + 700) - 0.5;
            let from = self.origin + self.forward * along * self.size.long * 0.8 + self.across() * side * self.size.wide * 0.45
                - Vec3::Y * s * (0.25 + 0.2 * rnd(self.seed, i + 800));
            let v = self.across() * side * (0.8 + 1.2 * rnd(self.seed, i + 900)) * k
                + self.forward * (rnd(self.seed, i + 1000) - 0.5) * 1.5 * k
                - Vec3::Y * (2.0 + 1.8 * rnd(self.seed, i + 1100)) * k;
            out.push(Fling {
                at: ROLL.0 + (ROLL.1 - ROLL.0) * (i as f32 + rnd(self.seed, i + 1200)) / 18.0,
                from,
                v,
                size: (0.02 + 0.016 * rnd(self.seed, i + 1300)) * k,
            });
        }
        for i in 0..34u32 {
            let (p, n) = self.rim(i as f32 / 34.0 + 0.02 * rnd(self.seed, i + 1400), 0.85);
            let h = s * (0.35 + 0.45 * rnd(self.seed, i + 1500));
            let away = (1.4 + 1.2 * rnd(self.seed, i + 1600)) * k;
            out.push(Fling {
                at: SHAKE + 0.12 * rnd(self.seed, i + 1700),
                from: p - Vec3::Y * h,
                v: n * away - Vec3::Y * (0.4 + 1.6 * rnd(self.seed, i + 1800)) * k,
                size: (0.015 + 0.015 * rnd(self.seed, i + 1900)) * k,
            });
        }
        out
    }

    /// When a droplet from `from` at `v` comes down to the ground (seconds after it leaves).
    fn lands(&self, f: &Fling) -> f32 {
        // from.y + v.y t + G t^2 / 2 = ground (Y down)
        let d = self.origin.y - f.from.y;
        let disc = f.v.y * f.v.y + 2.0 * G * d;
        (-f.v.y + disc.max(0.0).sqrt()) / G
    }

    /// The patch's fade (1 down to 0) and how dried it looks (0..1), `t` after the wallow.
    fn patch_life(t: f32) -> (f32, f32) {
        let fade = 1.0 - smooth(FADE, GONE, t);
        (fade, smooth(4.0, GONE, t))
    }

    fn bits(&self, now: f32, out: &mut Vec<Bit>) {
        let t = now - self.at;
        if !(0.0..GONE).contains(&t) {
            return;
        }
        let (fade, dried) = Self::patch_life(t);
        let patch_colour = lerp3(WET, DRIED, dried);
        // The patch spreads under him from the flop, with two smaller pools off it.
        if t > FLOP {
            let grow = 1.0 - (1.0 - smooth(FLOP, GROWN, t)).powi(2);
            let half = (self.size.wide * 0.55 + 0.2) * grow;
            out.push(Bit {
                kind: Kind::Patch,
                pos: self.origin,
                size: half,
                colour: [patch_colour[0], patch_colour[1], patch_colour[2], 0.85 * fade],
                seed: rnd(self.seed, 1),
                age: t / GONE,
                dir: self.forward,
                stretch: 1.25 + 0.5 * (self.size.long / self.size.wide.max(0.1) - 1.0).clamp(0.0, 1.0),
            });
            for j in 0..2u32 {
                let side = if j == 0 { 1.0 } else { -1.0 };
                let p = self.origin
                    + self.forward * side * self.size.long * (0.35 + 0.15 * rnd(self.seed, 20 + j))
                    + self.across() * (rnd(self.seed, 30 + j) - 0.5) * self.size.wide * 0.6;
                out.push(Bit {
                    kind: Kind::Patch,
                    pos: p,
                    size: half * (0.4 + 0.15 * rnd(self.seed, 40 + j)),
                    colour: [patch_colour[0], patch_colour[1], patch_colour[2], 0.7 * fade],
                    seed: rnd(self.seed, 50 + j),
                    age: t / GONE,
                    dir: self.across(),
                    stretch: 1.0 + 0.4 * rnd(self.seed, 60 + j),
                });
            }
        }
        // Dry dirt puffs up round him as he lands; a fine brown mist on the shake-off.
        for (i, (at, life, n, colour, alpha, big)) in
            [(FLOP, 1.8, 7u32, DIRT, 0.42, 1.0f32), (SHAKE, 0.9, 5u32, DROP, 0.25, 0.6)].into_iter().enumerate()
        {
            let a = t - at;
            if !(0.0..life).contains(&a) {
                continue;
            }
            let age = a / life;
            for j in 0..n {
                let id = 2000 + i as u32 * 100 + j;
                let (p, nrm) = self.rim(j as f32 / n as f32 + 0.1 * rnd(self.seed, id), 0.95);
                let lift = self.size.tall * (0.1 + 0.25 * age) * big;
                out.push(Bit {
                    kind: Kind::Puff,
                    pos: p + nrm * age * 0.5 * big - Vec3::Y * lift,
                    size: (0.35 + 0.8 * age) * big * self.size.tall.max(0.4).sqrt(),
                    colour: [colour[0], colour[1], colour[2], alpha * (1.0 - age).powf(1.5) * smooth(0.0, 0.08, age)],
                    seed: rnd(self.seed, id + 50),
                    age,
                    dir: Vec3::ZERO,
                    stretch: 1.0,
                });
            }
        }
        // The droplets: in flight, stretched along it; then a speck where each lands.
        for (i, f) in self.flings().iter().enumerate() {
            let a = t - f.at;
            if a < 0.0 {
                continue;
            }
            let land = self.lands(f);
            if a < land {
                let v = f.v + Vec3::Y * G * a;
                out.push(Bit {
                    kind: Kind::Drop,
                    pos: f.from + f.v * a + Vec3::Y * 0.5 * G * a * a,
                    size: f.size,
                    colour: [DROP[0], DROP[1], DROP[2], 0.95],
                    seed: rnd(self.seed, 3000 + i as u32),
                    age: a / land.max(0.01),
                    dir: v,
                    stretch: 1.0 + (v.length() * 0.06).min(1.6),
                });
            } else {
                // The splash's specks stay with the patch; the flicked and shaken-off ones soak in sooner.
                let soak = if i < 24 { 1.0 } else { 1.0 - smooth(4.0, 8.0, t) };
                if soak <= 0.0 {
                    continue;
                }
                let at = f.from + f.v * land + Vec3::Y * 0.5 * G * land * land;
                out.push(Bit {
                    kind: Kind::Patch,
                    pos: Vec3::new(at.x, self.origin.y, at.z),
                    size: f.size * 2.2,
                    colour: [patch_colour[0], patch_colour[1], patch_colour[2], 0.8 * fade * soak],
                    seed: rnd(self.seed, 4000 + i as u32),
                    age: t / GONE,
                    dir: Vec3::new(f.v.x, 0.0, f.v.z),
                    stretch: 1.3,
                });
            }
        }
    }
}

impl Mud {
    /// `id` wallows now at `origin` (the ground under him), facing `forward`.
    pub fn wallow(&mut self, now: f32, id: u32, origin: Vec3, forward: Vec3, size: Body) {
        let seed = id.wrapping_mul(0x2545_f491) ^ now.to_bits();
        let mut forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
        if forward == Vec3::ZERO {
            forward = Vec3::X;
        }
        self.splashes.push(Splash { at: now, origin, forward, size, seed });
        // Muddy from the flop; dry by the time the Evasion Boost wears off (a fresh wallow keeps him muddy).
        let from = match self.coats.get(&id) {
            Some(c) if self.coat(id, now) > 0.0 => c.from,
            _ => now + FLOP,
        };
        self.coats.insert(id, Coat { from, dry_at: now + BOOST });
    }

    /// How muddy `id` is now (0..1).
    pub fn coat(&self, id: u32, now: f32) -> f32 {
        self.coats.get(&id).map_or(0.0, |c| smooth(c.from, c.from + 1.3, now) * (1.0 - smooth(c.dry_at, c.dry_at + DRY, now)))
    }

    /// Drops what is over, and the coats of monsters no longer about.
    pub fn expire(&mut self, now: f32, about: impl Fn(u32) -> bool) {
        self.splashes.retain(|s| now - s.at < GONE);
        self.coats.retain(|id, c| about(*id) && now < c.dry_at + DRY);
    }

    /// Whether anything is to draw.
    pub fn is_empty(&self) -> bool {
        self.splashes.is_empty()
    }

    /// This frame's bits.
    pub fn bits(&self, now: f32) -> Vec<Bit> {
        let mut out = Vec::new();
        for s in &self.splashes {
            s.bits(now, &mut out);
        }
        out.truncate(crate::render::mud::MAX);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boar() -> Body {
        Body { long: 3.7, wide: 1.7, tall: 2.3 }
    }

    /// Nothing before the flop but nothing dropped either; splash, roll and shake-off bits in turn; specks after;
    /// gone by GONE.
    #[test]
    fn wallow_timeline() {
        let mut m = Mud::default();
        m.wallow(10.0, 7, Vec3::new(5.0, -2.0, 3.0), Vec3::X, boar());
        let count = |t: f32, k: Kind| m.bits(10.0 + t).iter().filter(|b| b.kind == k).count();
        assert_eq!(m.bits(10.5).len(), 0);
        assert!(count(1.0, Kind::Drop) >= 20, "the splash");
        assert!(count(1.0, Kind::Puff) == 7);
        assert!(count(1.0, Kind::Patch) >= 3);
        assert!(count(2.95, Kind::Drop) >= 30, "the shake-off");
        assert_eq!(count(8.0, Kind::Drop), 0, "all landed");
        assert!(count(6.0, Kind::Patch) > 60, "the specks");
        assert!(count(9.0, Kind::Patch) < 30, "the splash's specks stay, the rest soak in");
        assert!(m.bits(10.0 + GONE + 0.1).is_empty());
        m.expire(10.0 + GONE + 0.1, |_| true);
        assert!(m.is_empty());
        // Every bit sits within a few body lengths, and nothing goes under the ground.
        for t in [1.0, 1.5, 2.0, 2.9, 3.4, 6.0] {
            for b in m.bits(10.0 + t) {
                assert!(b.pos.y <= -2.0 + 1e-3, "{t} {b:?}");
                assert!((b.pos.x - 5.0).abs() < 10.0 && (b.pos.z - 3.0).abs() < 10.0, "{t} {b:?}");
            }
        }
    }

    /// Muddy from the flop, fully by the end of the roll, through the boost, dry DRY after it; a second wallow while
    /// muddy keeps him muddy.
    #[test]
    fn coat_follows_the_boost() {
        let mut m = Mud::default();
        m.wallow(0.0, 1, Vec3::ZERO, Vec3::Z, boar());
        assert_eq!(m.coat(1, 0.5), 0.0);
        assert!(m.coat(1, 2.3) > 0.99);
        assert!(m.coat(1, 50.0) > 0.99);
        assert!(m.coat(1, 65.0) > 0.0 && m.coat(1, 65.0) < 1.0);
        assert_eq!(m.coat(1, BOOST + DRY + 0.1), 0.0);
        m.wallow(55.0, 1, Vec3::ZERO, Vec3::Z, boar());
        assert!(m.coat(1, 56.0) > 0.99);
        assert!(m.coat(1, 100.0) > 0.99);
        m.expire(100.0, |id| id != 1);
        assert_eq!(m.coat(1, 100.0), 0.0);
    }
}
