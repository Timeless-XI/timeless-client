//! Timeless XI: the sounds of our custom monsters (dat/custom_model.rs `voice`). Each such model has a folder of WAVs
//! beside its model, `custom_models/sounds/<voice>/<name>_<n>.wav` (n from 1; a random one of them plays), and its base
//! model's own voice is muted (fx `voice_muted`). They play here, positioned like scheduler sounds
//! (fx::sound::attenuate):
//!
//! - **steps** on the walk and run, timed to their footfalls, with the plants on its back rustling now and then;
//! - **voice**: idle grunts and huffs, a grunt now and then in battle, the threat display, swings, hurts, the death cry;
//! - **body**: bark creaks while it moves and the fall when it dies;
//! - **moves**: each of its own TP moves' sound, laid out to its motion (`Move::sound`).

use crate::render::Camera;
use glam::Vec3;
use std::collections::HashMap;
use std::sync::Arc;

/// Walk footfalls, as fractions of the cycle (a four-beat walk: back left, front left, back right, front right).
const WALK: (f32, [f32; 4]) = (1.0, [0.0, 0.25, 0.5, 0.75]);
/// Run (a rotary gallop: the hind pair, then the front pair).
const RUN: (f32, [f32; 4]) = (0.633, [0.0, 0.10, 0.48, 0.58]);
/// Beyond this (yalms) nothing plays; within NEAR it plays at full level.
const FAR: f32 = 30.0;
const NEAR: f32 = 3.0;

#[derive(Default)]
pub struct BeastSounds {
    /// Loaded variants by "<voice>/<name>" (an empty list: none on disk; not looked up again).
    cache: HashMap<String, Vec<Arc<[u8]>>>,
    /// Sounds due later: (when, actor, voice, name, level).
    due: Vec<(f32, u32, &'static str, &'static str, i32)>,
    gait: HashMap<u32, Gait>,
    /// What the audio takes this frame: (WAV bytes, level 0..127, pan 0..127).
    pub out: Vec<(Arc<[u8]>, i32, u8)>,
    seed: u32,
}

#[derive(Default, Clone)]
struct Gait {
    /// The walk or run cycle's phase (0..1) and which it is.
    phase: f32,
    run: bool,
    moving: bool,
    /// Steps since the plants last rustled.
    steps: u32,
    next_voice: f32,
    next_creak: f32,
    last_hurt: f32,
}

impl BeastSounds {
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// `name` of `voice` for `id`, `delay` seconds from `now`.
    pub fn play(&mut self, now: f32, id: u32, voice: &'static str, name: &'static str, delay: f32, level: i32) {
        self.due.push((now + delay, id, voice, name, level));
    }

    fn variant(&mut self, voice: &str, name: &str) -> Option<Arc<[u8]>> {
        let key = format!("{voice}/{name}");
        if !self.cache.contains_key(&key) {
            let mut v = Vec::new();
            for n in 1..=8 {
                let Some(p) = crate::dat::custom_model::find_file(&format!("sounds/{voice}/{name}_{n}.wav")) else {
                    break;
                };
                if let Ok(b) = std::fs::read(&p) {
                    v.push(Arc::from(b));
                }
            }
            if v.is_empty() {
                log::warn!("custom sounds: none for {key}");
            }
            self.cache.insert(key.clone(), v);
        }
        let n = self.cache.get(&key).map_or(0, |v| v.len());
        if n == 0 {
            return None;
        }
        let k = ((self.rand() * n as f32) as usize).min(n - 1);
        self.cache.get(&key).and_then(|v| v.get(k).cloned())
    }

    /// The gait of `id`, a monster drawn with voice `voice` whose status motion is `motion` ("wlk", "run", "idl",
    /// "btl", ...) at `pos`: its steps, rustles, creaks and idle voice come due. Dead (`alive` false): nothing.
    pub fn step(&mut self, now: f32, dt: f32, id: u32, voice: &'static str, motion: &str, alive: bool) {
        let first = !self.gait.contains_key(&id);
        let r0 = self.rand();
        let r1 = self.rand();
        let g = self.gait.entry(id).or_default();
        if first {
            g.next_voice = now + 3.0 + 6.0 * r0;
            g.next_creak = now + 4.0 + 6.0 * r1;
        }
        if !alive {
            g.moving = false;
            return;
        }
        let (moving, run) = match motion.get(..3) {
            Some("wlk") => (true, false),
            Some("run") => (true, true),
            _ => (false, false),
        };
        let mut plays: Vec<(&'static str, f32, i32)> = Vec::new();
        if moving {
            if !g.moving || g.run != run {
                g.phase = 0.0;
            }
            let (cycle, falls) = if run { RUN } else { WALK };
            let before = g.phase;
            g.phase += dt / cycle;
            for f in falls {
                let f = f + 0.02;
                if (before < f && g.phase >= f) || (g.phase >= 1.0 && f + 1.0 <= g.phase) {
                    plays.push((if run { "step_run" } else { "step_walk" }, 0.0, if run { 100 } else { 80 }));
                    g.steps += 1;
                }
            }
            g.phase = g.phase.fract();
            if g.steps >= if run { 6 } else { 4 } {
                g.steps = 0;
                plays.push(("rustle", 0.05, 70));
            }
        }
        g.moving = moving;
        g.run = run;
        if now >= g.next_creak {
            g.next_creak = now + if moving { 3.0 } else { 7.0 } + 6.0 * r0;
            plays.push(("creak", 0.0, if moving { 70 } else { 55 }));
        }
        if now >= g.next_voice {
            let battle = motion.starts_with("btl");
            g.next_voice = now + if battle { 4.0 + 5.0 * r1 } else { 6.0 + 8.0 * r1 };
            plays.push((if r0 < 0.6 { "grunt" } else { "huff" }, 0.0, if battle { 95 } else { 80 }));
        }
        for (name, delay, level) in plays {
            self.play(now, id, voice, name, delay, level);
        }
    }

    /// A blow landed on `id`: a pained squeal, not more than one a second and a half, about two times in three.
    pub fn hurt(&mut self, now: f32, id: u32, voice: &'static str, delay: f32) {
        let r = self.rand();
        let g = self.gait.entry(id).or_default();
        if now - g.last_hurt < 1.5 || r > 0.65 {
            return;
        }
        g.last_hurt = now;
        self.play(now, id, voice, "hurt", delay, 110);
    }

    /// Plays what has come due: each at its actor's position as the camera hears it.
    pub fn update(&mut self, now: f32, camera: &Camera, pos_of: impl Fn(u32) -> Option<Vec3>) {
        let view = camera.view();
        let focal = 192.0 / (camera.fov_y * 0.5).tan();
        let due: Vec<_> = self.due.iter().filter(|d| d.0 <= now).cloned().collect();
        self.due.retain(|d| d.0 > now);
        for (_, id, voice, name, level) in due {
            let Some(pos) = pos_of(id) else { continue };
            let Some((v, pan)) =
                crate::fx::sound::attenuate(64.0, level, pos, camera.eye, view, NEAR, FAR, false, 0, focal)
            else {
                continue;
            };
            if let Some(b) = self.variant(voice, name) {
                self.out.push((b, v, pan));
            }
        }
    }

    /// Monsters gone from the world: their gaits and sounds go too.
    pub fn retain(&mut self, alive: impl Fn(u32) -> bool) {
        self.gait.retain(|id, _| alive(*id));
        self.due.retain(|d| alive(d.1));
    }

    #[cfg(test)]
    fn due_names(&self) -> Vec<&'static str> {
        self.due.iter().map(|d| d.3).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A second of walking brings its four footfalls; a run's cycle brings four more each 0.633 s; standing, none.
    #[test]
    fn footfalls_follow_the_gait() {
        let mut b = BeastSounds::default();
        let mut now = 0.0;
        for _ in 0..60 {
            now += 1.0 / 60.0;
            b.step(now, 1.0 / 60.0, 7, "barkback", "wlk0", true);
        }
        let steps = b.due_names().iter().filter(|n| **n == "step_walk").count();
        assert_eq!(steps, 4);
        b.due.clear();
        for _ in 0..38 {
            now += 1.0 / 60.0;
            b.step(now, 1.0 / 60.0, 7, "barkback", "run0", true);
        }
        assert_eq!(b.due_names().iter().filter(|n| **n == "step_run").count(), 4);
        b.due.clear();
        for _ in 0..60 {
            now += 1.0 / 60.0;
            b.step(now, 1.0 / 60.0, 7, "barkback", "idl0", true);
        }
        assert!(b.due_names().iter().all(|n| !n.starts_with("step")));
    }

    /// Hurts are kept apart.
    #[test]
    fn hurts_are_rate_limited() {
        let mut b = BeastSounds::default();
        for i in 0..40 {
            b.hurt(i as f32 * 0.1, 3, "barkback", 0.0);
        }
        let times: Vec<f32> = b.due.iter().map(|d| d.0).collect();
        assert!(times.windows(2).all(|w| w[1] - w[0] >= 1.5), "{times:?}");
        assert!(!times.is_empty());
    }
}
