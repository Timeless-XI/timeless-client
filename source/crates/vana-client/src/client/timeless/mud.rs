//! Timeless XI: a monster wallowing in mud (the Barkback Boar's Wallow, dat/custom_model.rs `own_fx`), its own effect in
//! place of the retail one its mob skill borrows. Timed to the wallow motion (wal0): as he flops onto his side a splash
//! of mud and a puff of dry dirt go up and a wet patch spreads under him; rolling, he flicks clods off his flanks; on
//! the shake-off a ring of droplets flies off him. Droplets land as specks round the patch, and the patch dries and
//! fades over about twenty seconds. While the Evasion Boost it gives him lasts, his lower body and sides are muddy
//! (zone.wgsl mud_coat), drying off as it wears off.
//!
//! Second pass (owner 2026-12-16): the coat dries from wet and dark to pale and cracked over the boost (so you can
//! tell how long it has left), drips fall off his belly and chin while it is wet, and he leaves muddy hoofprints
//! while it lasts. And Mud Spatter (server mud_spatter.lua, after some wallows): a clod flung off him arcs onto
//! someone fighting him and bursts there; if it slows them, they wear some of the mud until the Slow is about over.
//!
//! Everything here is worked out from the clock each frame (render/mud.rs draws it): nothing is kept per bit.

use crate::render::mud::{Bit, Kind};
use glam::Vec3;
use std::collections::HashMap;

/// Seconds into the wallow: the flop onto his side, the roll, the shake-off (wal0, 30 frames a second; slowed and
/// started from his readied sniffing pose since 2026-12-16, Blender move_timing.py).
const FLOP: f32 = 0.92;
const ROLL: (f32, f32) = (1.08, 2.4);
const SHAKE: f32 = 3.17;
/// The patch is fully grown by then, starts to fade then, and is gone then (after the start).
const GROWN: f32 = 2.67;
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
    /// How thick at most (1 a wallowing monster's, less a spattered target's).
    amount: f32,
    /// A wallowing monster's own: it drips and leaves prints, and goes when he does.
    own: bool,
}

/// A clod of mud flung at someone (Mud Spatter).
#[derive(Clone, Copy, Debug)]
struct Spatter {
    at: f32,
    from: Vec3,
    target: u32,
    seed: u32,
    /// Where it burst (the target's chest then) and the ground under it, once it has.
    burst: Option<(Vec3, f32)>,
}

/// A muddy hoofprint.
#[derive(Clone, Copy, Debug)]
struct Print {
    at: f32,
    pos: Vec3,
    dir: Vec3,
    size: f32,
    seed: u32,
    wet: f32,
}

/// Where an actor is this frame, for the drips, prints and spatters: his feet, his facing, his size.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub feet: Vec3,
    pub forward: Vec3,
    pub body: Body,
}

/// Mud Spatter: the clod's flight, how long a spattered target stays muddy (the Slow is 30 s), how thick.
const FLIGHT: f32 = 0.5;
const SPATTER_COAT: f32 = 24.0;
const SPATTER_AMOUNT: f32 = 0.6;
/// Drips: one this often while the coat is wet; prints: how long they last, and the most kept.
const DRIP_EVERY: f32 = 0.45;
const PRINT_LIFE: f32 = 8.0;
const PRINTS: usize = 160;

#[derive(Default)]
pub struct Mud {
    splashes: Vec<Splash>,
    coats: HashMap<u32, Coat>,
    spatters: Vec<Spatter>,
    prints: Vec<Print>,
    /// Each muddy monster's last print: where, and which side it was.
    last_print: HashMap<u32, (Vec3, bool)>,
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
        self.coats.insert(id, Coat { from, dry_at: now + BOOST, amount: 1.0, own: true });
    }

    /// `id` flings a clod of mud at `target` now (Mud Spatter); `hit`: it slowed them, so they wear some of it.
    pub fn spatter(&mut self, now: f32, id: u32, from: Vec3, target: u32, hit: bool) {
        let seed = id.wrapping_mul(0x2545_f491) ^ target ^ now.to_bits();
        self.spatters.push(Spatter { at: now, from, target, seed, burst: None });
        if hit {
            let at = now + FLIGHT;
            self.coats.insert(target, Coat { from: at - 1.1, dry_at: at + SPATTER_COAT - DRY, amount: SPATTER_AMOUNT, own: false });
        }
    }

    /// How muddy `id` is now (0..1).
    pub fn coat(&self, id: u32, now: f32) -> f32 {
        self.coats.get(&id).map_or(0.0, |c| {
            c.amount * smooth(c.from, c.from + 1.3, now) * (1.0 - smooth(c.dry_at, c.dry_at + DRY, now))
        })
    }

    /// How dried `id`'s mud is (0 wet, 1 pale and cracked): from a quarter of the way through, dry by the end.
    pub fn dryness(&self, id: u32, now: f32) -> f32 {
        self.coats.get(&id).map_or(0.0, |c| {
            let span = (c.dry_at - c.from).max(1.0);
            smooth(c.from + span * 0.25, c.dry_at + DRY * 0.3, now)
        })
    }

    /// Ids whose coat drips and leaves prints (a wallowing monster's, still wet enough).
    pub fn dripping(&self, now: f32) -> Vec<u32> {
        let mut v: Vec<u32> = self
            .coats
            .iter()
            .filter(|(id, c)| c.own && self.coat(**id, now) > 0.2 && self.dryness(**id, now) < 0.85)
            .map(|(id, _)| *id)
            .collect();
        v.sort_unstable();
        v
    }

    /// Ids whose clod is in the air or bursting, for where they are.
    pub fn spattered(&self) -> Vec<u32> {
        self.spatters.iter().map(|s| s.target).collect()
    }

    /// Drops what is over, and the coats of monsters no longer about (a spattered target's runs its time).
    pub fn expire(&mut self, now: f32, about: impl Fn(u32) -> bool) {
        self.splashes.retain(|s| now - s.at < GONE);
        self.coats.retain(|id, c| (!c.own || about(*id)) && now < c.dry_at + DRY);
        self.spatters.retain(|s| now - s.at < FLIGHT + 6.0);
        self.prints.retain(|p| now - p.at < PRINT_LIFE);
        let coats = &self.coats;
        self.last_print.retain(|id, _| coats.contains_key(id));
    }

    /// Whether anything is to draw.
    pub fn is_empty(&self) -> bool {
        self.splashes.is_empty() && self.spatters.is_empty() && self.prints.is_empty() && !self.coats.values().any(|c| c.own)
    }

    /// This frame's bits; `seen` where each actor is (for the drips, prints and spatters). The muddy monsters' prints
    /// are laid as they walk.
    pub fn bits(&mut self, now: f32, seen: impl Fn(u32) -> Option<Seen>) -> Vec<Bit> {
        let mut out = Vec::new();
        for s in &self.splashes {
            s.bits(now, &mut out);
        }
        // Hoofprints: one each stride (about a third of his length), left and right in turn.
        for id in self.dripping(now) {
            let Some(p) = seen(id) else { continue };
            let wet = self.coat(id, now) * (1.0 - 0.7 * self.dryness(id, now));
            let stride = (p.body.long * 0.3).max(0.3);
            let across = Vec3::new(-p.forward.z, 0.0, p.forward.x);
            match self.last_print.get(&id).copied() {
                None => {
                    self.last_print.insert(id, (p.feet, false));
                }
                Some((last, side)) if Vec3::new(p.feet.x - last.x, 0.0, p.feet.z - last.z).length() >= stride => {
                    let off = if side { 1.0 } else { -1.0 } * p.body.wide * 0.28;
                    let seed = id ^ (self.prints.len() as u32).wrapping_mul(0x9e37_79b9) ^ now.to_bits();
                    self.prints.push(Print { at: now, pos: p.feet + across * off, dir: p.forward, size: (p.body.long * 0.035).max(0.07), seed, wet });
                    if self.prints.len() > PRINTS {
                        self.prints.remove(0);
                    }
                    self.last_print.insert(id, (p.feet, !side));
                }
                _ => {}
            }
            // Drips off his belly and chin while the mud is wet: each falls from under him to the ground.
            let k = (now / DRIP_EVERY).floor() as i64;
            for j in (k - 1)..=k {
                let t0 = j as f32 * DRIP_EVERY + rnd(id, j as u32) * DRIP_EVERY * 0.6;
                let a = now - t0;
                let h = p.body.tall * (0.3 + 0.15 * rnd(id, j as u32 + 7));
                let fall = (2.0 * h / G).sqrt();
                if !(0.0..fall).contains(&a) || rnd(id, j as u32 + 3) > wet {
                    continue;
                }
                let along = if rnd(id, j as u32 + 5) < 0.3 { 0.45 } else { rnd(id, j as u32 + 6) - 0.5 } * p.body.long;
                let side = (rnd(id, j as u32 + 8) - 0.5) * p.body.wide * 0.6;
                let start = p.feet + p.forward * along + Vec3::new(-p.forward.z, 0.0, p.forward.x) * side - Vec3::Y * h;
                out.push(Bit {
                    kind: Kind::Drop,
                    pos: start + Vec3::Y * 0.5 * G * a * a,
                    size: 0.022 * p.body.tall.max(0.5).sqrt(),
                    colour: [DROP[0], DROP[1], DROP[2], 0.9],
                    seed: rnd(id, j as u32 + 9),
                    age: a / fall,
                    dir: Vec3::Y,
                    stretch: 1.0 + (G * a * 0.06).min(1.0),
                });
            }
        }
        for pr in &self.prints {
            let a = now - pr.at;
            let fade = 1.0 - smooth(PRINT_LIFE * 0.5, PRINT_LIFE, a);
            let c = lerp3(WET, DRIED, smooth(0.0, PRINT_LIFE, a) * 0.7);
            out.push(Bit {
                kind: Kind::Patch,
                pos: pr.pos,
                size: pr.size,
                colour: [c[0], c[1], c[2], 0.8 * pr.wet.max(0.3) * fade],
                seed: rnd(pr.seed, 1),
                age: 0.5,
                dir: pr.dir,
                stretch: 1.35,
            });
        }
        // Mud Spatter: the clod arcs onto the target's chest, then bursts there.
        for sp in &mut self.spatters {
            let a = now - sp.at;
            if a < 0.0 {
                continue;
            }
            let target = seen(sp.target);
            if a < FLIGHT {
                let Some(t) = target else { continue };
                let to = t.feet - Vec3::Y * t.body.tall * 0.6;
                let u = a / FLIGHT;
                let arc = -Vec3::Y * (sp.from.distance(to) * 0.25 + 0.4) * 4.0 * u * (1.0 - u);
                let pos = sp.from.lerp(to, u) + arc;
                let vel = (to - sp.from) / FLIGHT - Vec3::Y * (sp.from.distance(to) * 0.25 + 0.4) * 4.0 * (1.0 - 2.0 * u) / FLIGHT;
                for k in 0..4u32 {
                    let back = k as f32 * 0.03;
                    out.push(Bit {
                        kind: Kind::Drop,
                        pos: pos - vel * back,
                        size: 0.11 * (1.0 - 0.22 * k as f32),
                        colour: [DROP[0], DROP[1], DROP[2], 0.95],
                        seed: rnd(sp.seed, k),
                        age: u,
                        dir: vel,
                        stretch: 1.4,
                    });
                }
                continue;
            }
            if sp.burst.is_none() {
                let Some(t) = target else { continue };
                sp.burst = Some((t.feet - Vec3::Y * t.body.tall * 0.6, t.feet.y));
            }
            let Some((at, ground)) = sp.burst else { continue };
            let b = a - FLIGHT;
            for i in 0..16u32 {
                let theta = rnd(sp.seed, i + 10) * std::f32::consts::TAU;
                let up = (rnd(sp.seed, i + 30) - 0.3) * 1.5;
                let speed = 1.2 + 1.4 * rnd(sp.seed, i + 50);
                let v = Vec3::new(theta.cos() * speed, -up * speed, theta.sin() * speed);
                let p = at + v * b + Vec3::Y * 0.5 * G * b * b;
                if p.y < ground {
                    out.push(Bit {
                        kind: Kind::Drop,
                        pos: p,
                        size: 0.03 + 0.03 * rnd(sp.seed, i + 70),
                        colour: [DROP[0], DROP[1], DROP[2], 0.95],
                        seed: rnd(sp.seed, i + 90),
                        age: 0.5,
                        dir: v + Vec3::Y * G * b,
                        stretch: 1.3,
                    });
                } else if b < 6.0 {
                    // Landed: a speck where it fell, soaking in.
                    let disc = v.y * v.y + 2.0 * G * (ground - at.y);
                    let tl = (-v.y + disc.max(0.0).sqrt()) / G;
                    let q = at + v * tl;
                    out.push(Bit {
                        kind: Kind::Patch,
                        pos: Vec3::new(q.x, ground, q.z),
                        size: 0.07,
                        colour: [WET[0], WET[1], WET[2], 0.8 * (1.0 - smooth(3.0, 6.0, b))],
                        seed: rnd(sp.seed, i + 110),
                        age: 0.5,
                        dir: Vec3::new(v.x, 0.0, v.z),
                        stretch: 1.3,
                    });
                }
            }
            // A splat of mud on the ground under them.
            if b < 6.0 {
                out.push(Bit {
                    kind: Kind::Patch,
                    pos: Vec3::new(at.x, ground, at.z),
                    size: 0.35 * smooth(0.0, 0.3, b),
                    colour: [WET[0], WET[1], WET[2], 0.85 * (1.0 - smooth(3.0, 6.0, b))],
                    seed: rnd(sp.seed, 200),
                    age: 0.5,
                    dir: Vec3::X,
                    stretch: 1.1,
                });
            }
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

    fn count(m: &mut Mud, t: f32, k: Kind) -> usize {
        m.bits(10.0 + t, |_| None).iter().filter(|b| b.kind == k).count()
    }

    /// Nothing before the flop but nothing dropped either; splash, roll and shake-off bits in turn; specks after;
    /// gone by GONE.
    #[test]
    fn wallow_timeline() {
        let mut m = Mud::default();
        m.wallow(10.0, 7, Vec3::new(5.0, -2.0, 3.0), Vec3::X, boar());
        assert_eq!(m.bits(10.5, |_| None).len(), 0);
        assert!(count(&mut m, 1.0, Kind::Drop) >= 20, "the splash");
        assert!(count(&mut m, 1.0, Kind::Puff) == 7);
        assert!(count(&mut m, 1.0, Kind::Patch) >= 3);
        assert!(count(&mut m, SHAKE + 0.17, Kind::Drop) >= 30, "the shake-off");
        assert_eq!(count(&mut m, 8.0, Kind::Drop), 0, "all landed");
        assert!(count(&mut m, 6.0, Kind::Patch) > 60, "the specks");
        assert!(count(&mut m, 9.0, Kind::Patch) < 30, "the splash's specks stay, the rest soak in");
        // Every bit sits within a few body lengths, and nothing goes under the ground.
        for t in [1.0, 1.5, 2.0, 2.9, 3.4, 6.0] {
            for b in m.bits(10.0 + t, |_| None) {
                assert!(b.pos.y <= -2.0 + 1e-3, "{t} {b:?}");
                assert!((b.pos.x - 5.0).abs() < 10.0 && (b.pos.z - 3.0).abs() < 10.0, "{t} {b:?}");
            }
        }
        assert!(m.bits(10.0 + GONE + 0.1, |_| None).is_empty());
        m.expire(10.0 + GONE + 0.1, |_| true);
        assert!(m.splashes.is_empty());
    }

    /// While muddy he drips and leaves prints as he walks, a stride apart, left and right in turn; they fade.
    #[test]
    fn drips_and_prints() {
        let mut m = Mud::default();
        m.wallow(0.0, 7, Vec3::ZERO, Vec3::X, boar());
        let mut x = 0.0;
        let mut drips = 0;
        for i in 0..120 {
            let t = 3.0 + i as f32 / 30.0;
            x += 0.08;
            let seen = |_: u32| Some(Seen { feet: Vec3::new(x, 0.0, 0.0), forward: Vec3::X, body: boar() });
            drips += m.bits(t, seen).iter().filter(|b| b.kind == Kind::Drop && b.dir == Vec3::Y).count();
        }
        assert!(drips > 10, "drips {drips}");
        assert!(m.prints.len() >= 7 && m.prints.len() <= 10, "a print each stride: {}", m.prints.len());
        assert!(m.prints.windows(2).all(|w| (w[0].pos.z > 0.0) != (w[1].pos.z > 0.0)), "left and right in turn");
        m.expire(7.0 + PRINT_LIFE, |_| true);
        assert!(m.prints.is_empty());
        // Dried out: no more drips or prints.
        assert!(m.dryness(7, 5.0) < 0.1 && m.dryness(7, BOOST + 2.0) > 0.85);
        assert!(m.dripping(BOOST + 2.0).is_empty());
    }

    /// The clod arcs to the target and bursts there; a hit coats them for the Slow's time, a miss does not.
    #[test]
    fn mud_spatter() {
        let mut m = Mud::default();
        m.spatter(0.0, 1, Vec3::new(0.0, -1.5, 0.0), 2, true);
        m.spatter(0.0, 1, Vec3::new(0.0, -1.5, 0.0), 3, false);
        let seen = |id: u32| (id != 1).then(|| Seen { feet: Vec3::new(6.0, 0.0, 0.0), forward: Vec3::X, body: Body { long: 0.6, wide: 0.5, tall: 1.8 } });
        let mid = m.bits(0.25, seen);
        assert_eq!(mid.iter().filter(|b| b.kind == Kind::Drop).count(), 8, "two clods in the air");
        assert!(mid.iter().all(|b| b.pos.x > 1.0 && b.pos.x < 5.0));
        let burst = m.bits(0.7, seen);
        assert!(burst.iter().filter(|b| b.kind == Kind::Drop).count() > 20);
        assert!(m.coat(2, 3.0) > 0.5 && m.coat(3, 3.0) == 0.0);
        assert!(m.coat(2, SPATTER_COAT + 0.6 + 0.1) == 0.0, "gone by the Slow's end");
        m.expire(1.0, |_| false);
        assert!(m.coat(2, 3.0) > 0.5, "a spattered target's coat runs its time");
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
