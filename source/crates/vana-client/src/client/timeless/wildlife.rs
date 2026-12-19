//! Timeless XI (Settings' Wildlife; for now in West and East Ronfaure): small life in the meadows, all original and
//! drawn with render/mud.rs's bits (owner 2026-12-16: "i want a wow factor here").
//! - Butterflies, by day in fair weather, each keeping to a patch of wildflowers (Ground Cover's flowers), fluttering
//!   round it in loops, now settling, now lifting; white, sulphur, pale blue and orange.
//! - Dragonflies over the water (the water spots round the camera), by day: they hover, then dart to a new spot.
//! - Fireflies from dusk into the night, rising out of the grass and drifting, each blinking on and off in its own
//!   time; more by the water.
//! - Small birds starting up out of the grass when someone runs close (now and then), and a flock crossing high over
//!   the land by day every minute or two.
//!
//! The butterflies and fireflies keep to places picked from the grass round the camera by a hash of where each tuft
//! is, so the same tufts always have them and nothing pops as the camera moves.

use crate::render::mud::{Bit, Kind};
use glam::Vec3;
use std::f32::consts::TAU;

/// What the wildlife needs of the world this frame.
pub struct Scene<'a> {
    /// Seconds (any steady clock) and the Vana'diel minute of the day.
    pub now: f32,
    pub minute: f32,
    pub weather: u16,
    pub eye: Vec3,
    pub player: Vec3,
    /// The grass round the camera (render/cover.rs tufts: foot and kind; 1 a flower).
    pub tufts: &'a [([f32; 3], u32)],
    /// The water surfaces round the camera (x, z, the level).
    pub water: &'a [[f32; 3]],
    /// The zone's trees (x, foot y, z, height; render ZoneRenderer::tree_spots).
    pub trees: &'a [[f32; 4]],
}

#[derive(Clone, Debug)]
struct Bird {
    born: f32,
    from: Vec3,
    dir: Vec3,
    seed: f32,
}

#[derive(Clone, Debug)]
struct Flock {
    born: f32,
    start: Vec3,
    dir: Vec3,
    count: u32,
    seed: u32,
}

#[derive(Default)]
pub struct Wildlife {
    birds: Vec<Bird>,
    flock: Option<Flock>,
    next_flock: f32,
    next_burst: f32,
    last: Option<(Vec3, f32)>,
    speed: f32,
    seed: u32,
}

fn hash(x: u32) -> f32 {
    let mut x = x ^ 0x9e37_79b9;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// A place's own number (a tuft's foot), the same every time.
fn place_hash(p: [f32; 3]) -> u32 {
    ((p[0] * 7.0).round() as i32 as u32).wrapping_mul(73_856_093) ^ ((p[2] * 7.0).round() as i32 as u32).wrapping_mul(19_349_663)
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn bit(kind: Kind, pos: Vec3, size: f32, c: [f32; 3], a: f32, dir: Vec3, stretch: f32) -> Bit {
    Bit { kind, pos, size, colour: [c[0], c[1], c[2], a.clamp(0.0, 1.0)], seed: 0.0, age: 0.5, dir, stretch }
}

/// A small flier in 3D (render/mud.rs `Wing3`): a slim dark body along `along` and its two wings hinged on it, raised
/// `theta` (radians: 0 spread flat, about 1.4 closed up over the back, below 0 the downstroke); `style` 0 a butterfly,
/// 1 a small bird.
#[allow(clippy::too_many_arguments)]
fn flier(out: &mut Vec<Bit>, pos: Vec3, along: Vec3, theta: f32, size: f32, c: [f32; 3], a: f32, style: f32) {
    let along = Vec3::new(along.x, 0.0, along.z).normalize_or(Vec3::X);
    let body = if style < 0.5 { [0.2, 0.17, 0.13] } else { [0.32, 0.25, 0.18] };
    if style < 0.5 {
        out.push(bit(Kind::Insect, pos, size * 0.15, body, a, along, 4.3));
    } else {
        out.push(bit(Kind::Drop, pos, size * 0.14, body, a, along, 5.0));
    }
    for side in [1.0, -1.0] {
        out.push(Bit {
            kind: Kind::Wing3,
            pos,
            size,
            colour: [c[0], c[1], c[2], a.clamp(0.0, 1.0)],
            seed: 0.0,
            age: style,
            dir: Vec3::new(along.x, theta, along.z),
            stretch: side,
        });
    }
}

/// Fair weather (no rain, snow, fog, storms).
fn fair(weather: u16) -> bool {
    matches!(weather, 0..=2 | 4 | 5 | 10)
}

/// How much of the day it is for butterflies and dragonflies (07:00-17:00, fading at the ends).
fn daytime(minute: f32) -> f32 {
    let h = minute / 60.0;
    smooth(6.5, 8.0, h) * (1.0 - smooth(16.5, 18.0, h))
}

/// How much firefly time it is (dusk to the small hours: 18:30 rising, 20:00-02:00 full, gone by 04:00).
fn firefly_time(minute: f32) -> f32 {
    let h = minute / 60.0;
    let h = if h < 12.0 { h + 24.0 } else { h };
    smooth(18.5, 20.0, h) * (1.0 - smooth(26.0, 28.0, h))
}

impl Wildlife {
    /// Steps the birds: someone running through the grass now and then starts a few up; a flock now and then by day.
    pub fn step(&mut self, s: &Scene) {
        let dt = self.last.map_or(0.0, |(_, t)| (s.now - t).clamp(0.0, 0.5));
        if let Some((p, _)) = self.last
            && dt > 0.0
        {
            let v = Vec3::new(s.player.x - p.x, 0.0, s.player.z - p.z).length() / dt;
            self.speed = self.speed * 0.8 + v.min(30.0) * 0.2;
        }
        let moved = self.last.map_or(Vec3::ZERO, |(p, _)| s.player - p);
        self.last = Some((s.player, s.now));
        self.birds.retain(|b| s.now - b.born < 3.2);
        let day = daytime(s.minute) + 0.5 * smooth(5.0, 6.5, s.minute / 60.0);
        // Running (faster than a walk) through grass: a few small birds start up ahead, then not again for a while.
        if self.speed > 4.5 && s.now >= self.next_burst && fair(s.weather) && day > 0.2 {
            let ahead = Vec3::new(moved.x, 0.0, moved.z).normalize_or_zero();
            let near: Vec<Vec3> = s
                .tufts
                .iter()
                .map(|(p, _)| Vec3::from(*p))
                .filter(|p| {
                    let d = *p - s.player;
                    let flat = Vec3::new(d.x, 0.0, d.z);
                    (2.0..6.0).contains(&flat.length()) && flat.normalize_or_zero().dot(ahead) > 0.3
                })
                .take(64)
                .collect();
            if near.len() >= 8 {
                self.seed = self.seed.wrapping_add(0x9e37_79b9);
                let n = 3 + (hash(self.seed) * 3.0) as u32;
                for k in 0..n {
                    let at = near[(hash(self.seed ^ (k * 7 + 1)) * near.len() as f32) as usize % near.len()];
                    let away = Vec3::new(at.x - s.player.x, 0.0, at.z - s.player.z).normalize_or(ahead);
                    let side = Vec3::new(-away.z, 0.0, away.x) * (hash(self.seed ^ (k * 7 + 2)) - 0.5) * 1.4;
                    self.birds.push(Bird {
                        born: s.now + 0.08 * k as f32,
                        from: at,
                        dir: (away + side).normalize_or(away),
                        seed: hash(self.seed ^ (k * 7 + 3)),
                    });
                }
                self.next_burst = s.now + 18.0 + 25.0 * hash(self.seed ^ 99);
            } else {
                self.next_burst = s.now + 1.0;
            }
        }
        // A flock crossing high over the land by day, every minute or two.
        if self.flock.as_ref().is_some_and(|f| s.now - f.born > 40.0) {
            self.flock = None;
        }
        if self.next_flock == 0.0 {
            self.next_flock = s.now + 20.0;
        }
        if self.flock.is_none() && s.now >= self.next_flock {
            self.seed = self.seed.wrapping_add(0x85eb_ca6b);
            if day > 0.3 && fair(s.weather) {
                let a = hash(self.seed) * TAU;
                let dir = Vec3::new(a.cos(), 0.0, a.sin());
                let side = Vec3::new(-dir.z, 0.0, dir.x) * (hash(self.seed ^ 5) - 0.5) * 60.0;
                self.flock = Some(Flock {
                    born: s.now,
                    start: s.player - dir * 180.0 + side - Vec3::Y * (30.0 + 15.0 * hash(self.seed ^ 6)),
                    dir,
                    count: 7 + (hash(self.seed ^ 7) * 6.0) as u32,
                    seed: self.seed,
                });
            }
            self.next_flock = s.now + 60.0 + 90.0 * hash(self.seed ^ 8);
        }
    }

    /// This frame's bits.
    pub fn bits(&self, s: &Scene) -> Vec<Bit> {
        let mut out = Vec::new();
        let t = s.now;
        let fair = fair(s.weather);
        let day = if fair { daytime(s.minute) } else { 0.0 };
        // Butterflies: up to 12, each round a flower picked by its place, drawn as wings (render/mud.rs Wing).
        if day > 0.01 {
            let mut homes: Vec<[f32; 3]> = s
                .tufts
                .iter()
                .filter(|(p, k)| *k == 1 && place_hash(*p) % 13 == 0 && Vec3::from(*p).distance(s.eye) < 28.0)
                .map(|(p, _)| *p)
                .collect();
            homes.sort_by(|a, b| Vec3::from(*a).distance(s.eye).total_cmp(&Vec3::from(*b).distance(s.eye)));
            // Soft, as FFXI paints its small things (owner 2026-12-16: "still need work to fit in to FFXI"): pale lemon,
            // cream, a faded sky blue, a muted apricot
            const COLOURS: [[f32; 3]; 4] = [[0.86, 0.8, 0.5], [0.82, 0.62, 0.42], [0.58, 0.66, 0.82], [0.86, 0.84, 0.76]];
            for home in homes.iter().take(12) {
                let h = place_hash(*home);
                let r = hash(h);
                let ph = r * 50.0;
                let foot = Vec3::from(*home);
                // Loops round its flower, rising and dipping; now and then settles a moment
                let wander = Vec3::new((t * 0.7 + ph).sin() + 0.5 * (t * 1.9 + ph).sin(), 0.0, (t * 0.55 + ph).cos() + 0.5 * (t * 1.3 + ph * 2.0).cos()) * 0.9;
                let settle = smooth(0.82, 0.95, ((t * 0.09 + r).fract() * 2.0 - 1.0).abs());
                let height = (0.35 + 0.5 * (0.5 + 0.5 * (t * 1.1 + ph).sin())) * (1.0 - settle) + 0.18 * settle;
                let pos = foot + wander * (1.0 - settle) - Vec3::Y * height;
                let vel = Vec3::new(
                    (t * 0.7 + ph).cos() * 0.7 + (t * 1.9 + ph).cos() * 0.95,
                    0.0,
                    -(t * 0.55 + ph).sin() * 0.55 + (t * 1.3 + ph * 2.0).cos() * 0.65,
                );
                // A slow beat with glides between (a fast one strobes at the frame rate), wings half shut when it settles
                let glide = smooth(0.55, 0.7, (t * 0.6 + r * 3.0).sin() * 0.5 + 0.5);
                let beat = 0.5 + 0.5 * (t * (8.0 + 2.5 * r) + ph).sin();
                let flying = beat * (1.0 - glide) + 0.95 * glide;
                let flap = flying + (0.28 + 0.13 * (t * 2.0 + ph).sin().abs() - flying) * settle;
                let c = COLOURS[[0, 3, 2, 0, 1, 3, 2][(h >> 3) as usize % 7]];
                // In 3D (owner: "they look so flat"): wings beating from open to raised over its back; settled, held
                // up together, fanning a little
                let theta = 1.35 - 1.25 * flap;
                flier(&mut out, pos, vel, theta, 0.06, c, 0.92 * day, 0.0);
            }
        }
        // Motes in the light under the trees (owner 2026-12-16, a final pass on Ronfaure): by day in fair weather, a few
        // specks of pollen and dust drifting slowly in the air round the nearest trunks, each catching the sun now and
        // then as it turns (a soft warm twinkle), never in the open where nothing would show them.
        if day > 0.01 {
            let mut near: Vec<&[f32; 4]> =
                s.trees.iter().filter(|t| (t[0] - s.eye.x).powi(2) + (t[2] - s.eye.z).powi(2) < 18.0 * 18.0).collect();
            near.sort_by(|a, b| {
                let da = (a[0] - s.eye.x).powi(2) + (a[2] - s.eye.z).powi(2);
                let db = (b[0] - s.eye.x).powi(2) + (b[2] - s.eye.z).powi(2);
                da.total_cmp(&db)
            });
            for tr in near.iter().take(8) {
                let h = place_hash([tr[0], tr[1], tr[2]]);
                let reach = 1.5 + 0.2 * tr[3];
                for k in 0..6u32 {
                    let r = hash(h.wrapping_add(k * 7919));
                    let ph = r * 40.0 + k as f32;
                    let ang = r * std::f32::consts::TAU + t * 0.03 * (1.0 + r);
                    let rad = reach * (0.35 + 0.6 * hash(h ^ (k * 31 + 5)));
                    let up = 0.8 + 2.6 * hash(h ^ (k * 17 + 9)) + 0.25 * (t * 0.21 + ph).sin();
                    let pos = Vec3::new(tr[0] + ang.cos() * rad + 0.3 * (t * 0.13 + ph).sin(), tr[1] - up, tr[2] + ang.sin() * rad);
                    let glint = smooth(0.55, 1.0, 0.5 + 0.5 * (t * (0.7 + 0.5 * r) + ph).sin());
                    let a = (0.08 + 0.42 * glint) * day;
                    out.push(bit(Kind::Glow, pos, 0.028, [1.0, 0.93, 0.72], a, Vec3::ZERO, 1.0));
                }
            }
        }
        // Dragonflies over the water: three to a surface, hovering and darting.
        if day > 0.01 {
            for (wi, w) in s.water.iter().enumerate() {
                let centre = Vec3::new(w[0], w[2], w[1]);
                if Vec3::new(centre.x - s.eye.x, 0.0, centre.z - s.eye.z).length() > 30.0 {
                    continue;
                }
                for k in 0..3u32 {
                    let id = (wi as u32) * 17 + k * 5 + place_hash([w[0], 0.0, w[1]]);
                    let hop = 1.6 + 0.8 * hash(id);
                    let n = ((t + hash(id ^ 1) * 9.0) / hop).floor();
                    let q = ((t + hash(id ^ 1) * 9.0) / hop).fract();
                    let spot = |m: f32| {
                        let a = hash(id ^ (m as i32 as u32).wrapping_mul(31)) * TAU;
                        let r = 1.0 + 5.0 * hash(id ^ (m as i32 as u32).wrapping_mul(57));
                        centre + Vec3::new(a.cos() * r, -(0.35 + 0.4 * hash(id ^ (m as i32 as u32).wrapping_mul(13))), a.sin() * r)
                    };
                    let (a, b) = (spot(n), spot(n + 1.0));
                    // Hovers most of the hop, then darts in a fifth of a second
                    let dart = smooth(0.82, 0.98, q);
                    // Hash to a small phase before adding time. A full u32 rounded to f32 can swallow the beat.
                    let phase = hash(id ^ 67) * TAU;
                    let jitter = Vec3::new((t * 7.0 + phase).sin(), (t * 5.0 + phase).cos() * 0.5, (t * 6.0 + phase).cos()) * 0.012;
                    let pos = a.lerp(b, dart) + jitter;
                    let heading = (b - a).normalize_or(Vec3::X);
                    let along = Vec3::new(heading.x, 0.0, heading.z).normalize_or(Vec3::X);
                    let body = if k == 1 { [0.22, 0.42, 0.32] } else { [0.12, 0.42, 0.47] };
                    let hinge = pos + along * 0.016 - Vec3::Y * 0.002;
                    for rear in [false, true] {
                        let beat = t * (37.0 + 3.0 * hash(id)) + phase - if rear { 1.15 } else { 0.0 };
                        let tilt = 0.09 + 0.29 * beat.sin();
                        for side in [-1.0, 1.0] {
                            let mut wing = bit(Kind::Wing3, hinge, if rear { 0.057 } else { 0.064 },
                                [0.79, 0.86, 0.81], day, Vec3::new(along.x, tilt, along.z), side);
                            wing.age = if rear { 3.0 } else { 2.0 };
                            out.push(wing);
                        }
                    }
                    out.push(bit(Kind::Insect, pos, 0.009, body, day, along, 7.1));
                }
            }
        }
        // Fireflies: rising out of the grass and drifting, blinking each in its own time; more by the water.
        let night = if matches!(s.weather, 6 | 7 | 12..=15 | 3) { 0.0 } else { firefly_time(s.minute) };
        if night > 0.01 {
            let mut n = 0;
            for (p, _) in s.tufts.iter() {
                let h = place_hash(*p);
                let by_water = s.water.iter().any(|w| (p[0] - w[0]).powi(2) + (p[2] - w[1]).powi(2) < 100.0);
                if h % if by_water { 37 } else { 97 } != 0 {
                    continue;
                }
                let foot = Vec3::from(*p);
                if foot.distance(s.eye) > 26.0 {
                    continue;
                }
                let r = hash(h);
                let ph = r * 40.0;
                let drift = Vec3::new((t * 0.31 + ph).sin() * 0.8, 0.0, (t * 0.27 + ph * 1.7).cos() * 0.8);
                let height = 0.4 + 0.9 * (0.5 + 0.5 * (t * 0.23 + ph).sin());
                let cycle = 3.0 + 3.0 * r;
                let q = ((t + ph) / cycle).fract();
                let blink = smooth(0.0, 0.08, q) * (1.0 - smooth(0.25, 0.45, q));
                if blink > 0.01 {
                    out.push(bit(Kind::Glow, foot + drift - Vec3::Y * height, 0.042, [0.88, 0.93, 0.44], 0.82 * blink * night, Vec3::ZERO, 1.0));
                }
                n += 1;
                if n >= 60 {
                    break;
                }
            }
        }
        // The small birds started up out of the grass: a flurry up and away, gone in three seconds.
        for b in &self.birds {
            let a = t - b.born;
            if !(0.0..3.2).contains(&a) {
                continue;
            }
            let up = 2.4 + 2.0 * b.seed;
            let pos = b.from + b.dir * (4.0 * a + 1.5 * a * a) - Vec3::Y * (up * a + 0.6 * a * a).min(12.0);
            let beat = (a * (14.0 + 4.0 * b.seed)).sin();
            let fade = 1.0 - smooth(2.5, 3.2, a);
            // Wings beating hard from over the back to well below, a 3D flurry up and away
            flier(&mut out, pos, b.dir, 0.25 + 0.85 * beat, 0.1, [0.42, 0.32, 0.22], fade, 1.0);
        }
        // The flock: a loose V, flapping and gliding by turns.
        if let Some(f) = &self.flock {
            let a = t - f.born;
            let lead = f.start + f.dir * a * 9.0;
            let side = Vec3::new(-f.dir.z, 0.0, f.dir.x);
            for k in 0..f.count {
                let row = ((k + 1) / 2) as f32;
                let s_ = if k % 2 == 0 { 1.0 } else { -1.0 };
                let jitter = Vec3::new(hash(f.seed ^ k) - 0.5, hash(f.seed ^ (k + 40)) - 0.5, hash(f.seed ^ (k + 80)) - 0.5) * 2.0;
                let wob = Vec3::new(0.0, (a * 1.3 + k as f32).sin() * 0.6, 0.0);
                let pos = lead - f.dir * row * 2.2 + side * s_ * row * 1.8 + jitter + wob;
                let glide = ((a * 0.4 + k as f32 * 0.37).fract() > 0.6) as u32 as f32;
                let flap = if glide > 0.5 { 0.9 } else { (a * 9.0 + k as f32).sin().abs() };
                let fade = smooth(0.0, 3.0, a) * (1.0 - smooth(34.0, 40.0, a));
                let heading = f.dir.z.atan2(f.dir.x) + std::f32::consts::FRAC_PI_2;
                out.push(bit(Kind::Wing, pos, 0.35, [0.12, 0.11, 0.1], fade, Vec3::new((heading * 0.3).sin() * 0.15, 0.35 + 0.65 * flap, 0.0), 2.0));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meadow() -> (Vec<([f32; 3], u32)>, Vec<[f32; 3]>) {
        let mut tufts = Vec::new();
        for i in 0..80 {
            for j in 0..80 {
                let p = [i as f32 * 0.37 - 15.0, 0.0, j as f32 * 0.37 - 15.0];
                tufts.push((p, if (i * 7 + j) % 9 == 0 { 1 } else { 0 }));
            }
        }
        (tufts, vec![[6.0, 6.0, 0.2]])
    }

    fn count(b: &[Bit], k: Kind) -> usize {
        b.iter().filter(|x| x.kind == k).count()
    }

    /// By day butterflies over the flowers and dragonflies over the water; at night fireflies and neither of the others;
    /// none of them in the rain; nothing under the ground.
    #[test]
    fn by_time_and_weather() {
        let (tufts, water) = meadow();
        let scene = |minute: f32, weather: u16| Scene { now: 100.0, minute, weather, eye: Vec3::new(0.0, -2.0, 0.0), player: Vec3::ZERO, tufts: &tufts, water: &water, trees: &[] };
        let w = Wildlife::default();
        let noon = w.bits(&scene(12.0 * 60.0, 1));
        let wings = |style: f32| noon.iter().filter(|b| b.kind == Kind::Wing3 && b.age == style).count();
        assert!(wings(0.0) >= 4, "butterflies, two wings each");
        assert_eq!((wings(2.0), wings(3.0)), (6, 6), "three dragonflies with paired fore and hind wings");
        assert_eq!(count(&noon, Kind::Insect), 3 + wings(0.0) / 2);
        assert_eq!(count(&noon, Kind::Leaf), 0);
        assert_eq!(count(&noon, Kind::Glow), 0);
        let night = w.bits(&scene(22.0 * 60.0, 1));
        assert!(count(&night, Kind::Glow) >= 5, "fireflies");
        assert_eq!(count(&night, Kind::Insect) + count(&night, Kind::Wing) + count(&night, Kind::Wing3), 0);
        assert!(w.bits(&scene(12.0 * 60.0, 6)).is_empty(), "rain");
        for b in noon.iter().chain(night.iter()) {
            assert!(b.pos.y < 0.21, "{b:?}");
        }
    }

    /// Motes drift in the light under the trees by day, round the nearest trunks only; none at night or in the rain.
    #[test]
    fn motes_under_the_trees() {
        let (tufts, water) = meadow();
        let trees = [[3.0, 0.0, 2.0, 6.0], [200.0, 0.0, 0.0, 6.0]];
        let glows = |minute: f32, weather: u16| {
            let w = Wildlife::default();
            let s = Scene { now: 100.0, minute, weather, eye: Vec3::new(0.0, -2.0, 0.0), player: Vec3::ZERO, tufts: &tufts, water: &water, trees: &trees };
            w.bits(&s).into_iter().filter(|b| b.kind == Kind::Glow).collect::<Vec<_>>()
        };
        let noon = glows(12.0 * 60.0, 1);
        assert_eq!(noon.len(), 6, "six round the near tree, none round the far one");
        assert!(noon.iter().all(|b| (b.pos.x - 3.0).abs() < 4.0 && b.pos.y < -0.5 && b.pos.y > -4.0));
        assert!(glows(12.0 * 60.0, 6).is_empty(), "not in the rain");
    }

    /// Running through the grass starts a few birds up ahead of you, and not again straight away; a flock comes by day.
    #[test]
    fn birds_start_up() {
        let (tufts, water) = meadow();
        let mut w = Wildlife::default();
        let mut t = 50.0;
        let mut flushed = false;
        for i in 0..40 {
            let player = Vec3::new(-10.0 + i as f32 * 0.6, 0.0, 0.0);
            let s = Scene { now: t, minute: 12.0 * 60.0, weather: 1, eye: player - Vec3::Y * 2.0, player, tufts: &tufts, water: &water, trees: &[] };
            w.step(&s);
            flushed |= !w.birds.is_empty();
            t += 0.1;
        }
        assert!(flushed, "running at 6 yalms a second");
        let n = w.birds.len();
        assert!((3..=5).contains(&n));
        let s = Scene { now: t + 1.0, minute: 12.0 * 60.0, weather: 1, eye: Vec3::ZERO, player: Vec3::new(14.0, 0.0, 0.0), tufts: &tufts, water: &water, trees: &[] };
        assert!(w.bits(&s).iter().filter(|b| b.kind == Kind::Wing3 && b.age == 1.0).all(|b| b.pos.y < -0.5), "up and away");
        // A flock within three minutes
        for k in 0..400 {
            let s = Scene { now: t + 2.0 + k as f32 * 0.5, minute: 12.0 * 60.0, weather: 1, eye: Vec3::ZERO, player: Vec3::ZERO, tufts: &tufts, water: &water, trees: &[] };
            w.step(&s);
        }
        assert!(w.flock.is_some() || w.next_flock > 0.0);
    }
}
