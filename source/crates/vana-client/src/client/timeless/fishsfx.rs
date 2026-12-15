//! Timeless XI: the bar game's sounds (Living water, modern/tlwater.rs), made here rather than taken from the game's
//! files: a plop when the fish takes the line, soft reel clicks while the zone holds it, a slipping line when it gets
//! away from the zone, a bell when 10 seconds are left, and an ending for each result (a landing chime, brighter for
//! Perfect / Legendary, a deep splash for a monster; a snapped line; a quiet let-go). Each is a short mono 16-bit WAV
//! made once and played as a mod's sound is (the effects volume applies).

use std::sync::{Arc, OnceLock};

const RATE: u32 = 22_050;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// The fish took the line: the bar game starts.
    Hook,
    /// Something on the line for the item box (an item or a chest).
    Nibble,
    /// The reel's ratchet, one click.
    Click,
    /// The fish slipped out of the catch zone.
    Slip,
    /// 10 seconds left.
    Warn,
    /// Landed.
    Land,
    /// Landed with Perfect! or Legendary Catch!: the landing with a shimmer over it.
    Gold,
    /// A monster subdued: a deep, heavy splash under the landing.
    Monster,
    /// The line snapped (the meter emptied or the time ran out).
    Lost,
    /// Let go (Escape).
    Release,
}

const ALL: [Sfx; 10] = [
    Sfx::Hook,
    Sfx::Nibble,
    Sfx::Click,
    Sfx::Slip,
    Sfx::Warn,
    Sfx::Land,
    Sfx::Gold,
    Sfx::Monster,
    Sfx::Lost,
    Sfx::Release,
];

impl Sfx {
    /// The level it plays at (0..127, before the effects volume): the clicks stay under everything.
    pub fn level(self) -> i32 {
        match self {
            Sfx::Click => 34,
            Sfx::Slip => 62,
            Sfx::Warn => 78,
            Sfx::Nibble | Sfx::Release => 80,
            _ => 96,
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn name(self) -> &'static str {
        match self {
            Sfx::Hook => "hook",
            Sfx::Nibble => "nibble",
            Sfx::Click => "click",
            Sfx::Slip => "slip",
            Sfx::Warn => "warn",
            Sfx::Land => "land",
            Sfx::Gold => "gold",
            Sfx::Monster => "monster",
            Sfx::Lost => "lost",
            Sfx::Release => "release",
        }
    }

    /// The WAV's bytes, made on first use.
    pub fn bytes(self) -> Arc<[u8]> {
        static MADE: OnceLock<Vec<Arc<[u8]>>> = OnceLock::new();
        let all = MADE.get_or_init(|| ALL.iter().map(|s| wav(&s.samples())).collect());
        all[ALL.iter().position(|s| *s == self).unwrap_or(0)].clone()
    }

    /// The samples, -1..1.
    pub fn samples(self) -> Vec<f32> {
        match self {
            Sfx::Hook => {
                let mut b = Buf::new(0.7);
                plop(&mut b, 0.0, 900.0, 190.0, 0.9);
                splash(&mut b, 0.012, 0.45, 2600.0, 0.55, 11);
                b.done()
            }
            Sfx::Nibble => {
                let mut b = Buf::new(0.6);
                plop(&mut b, 0.0, 1100.0, 420.0, 0.45);
                plop(&mut b, 0.16, 1250.0, 480.0, 0.35);
                bell(&mut b, 0.05, 1318.5, 0.5, 0.22);
                b.done()
            }
            Sfx::Click => {
                let mut b = Buf::new(0.05);
                tick(&mut b, 0.0, 2300.0, 0.9);
                b.done()
            }
            Sfx::Slip => {
                let mut b = Buf::new(0.4);
                // A line paying out: a falling, slightly wavering tone over a hiss.
                glide(&mut b, 0.0, 0.26, 980.0, 430.0, 0.5);
                splash(&mut b, 0.0, 0.22, 4200.0, 0.18, 23);
                b.done()
            }
            Sfx::Warn => {
                let mut b = Buf::new(0.9);
                bell(&mut b, 0.0, 1567.98, 0.5, 0.55);
                bell(&mut b, 0.16, 1567.98, 0.6, 0.5);
                b.done()
            }
            Sfx::Land => {
                let mut b = Buf::new(1.4);
                land(&mut b);
                b.done()
            }
            Sfx::Gold => {
                let mut b = Buf::new(1.9);
                land(&mut b);
                // A shimmer: high bells scattered over the chime's tail.
                for (k, f) in [2093.0, 2637.0, 3136.0, 2349.3, 3520.0, 2793.8, 4186.0].iter().enumerate() {
                    bell(&mut b, 0.32 + 0.075 * k as f32, *f, 0.7, 0.16);
                }
                b.done()
            }
            Sfx::Monster => {
                let mut b = Buf::new(1.8);
                plop(&mut b, 0.0, 380.0, 70.0, 1.0);
                splash(&mut b, 0.01, 0.9, 1300.0, 0.85, 5);
                splash(&mut b, 0.25, 0.55, 1800.0, 0.4, 7);
                // The landing chime an octave down, after the water settles.
                for (k, f) in [261.63, 329.63, 392.0, 523.25].iter().enumerate() {
                    bell(&mut b, 0.42 + 0.09 * k as f32, *f, 1.0, 0.34);
                }
                b.done()
            }
            Sfx::Lost => {
                let mut b = Buf::new(0.9);
                // The snap: a sharp crack, then the line's slack falling away.
                tick(&mut b, 0.0, 3400.0, 1.0);
                splash(&mut b, 0.0, 0.05, 6000.0, 0.7, 31);
                glide(&mut b, 0.05, 0.55, 520.0, 140.0, 0.45);
                b.done()
            }
            Sfx::Release => {
                let mut b = Buf::new(0.8);
                bell(&mut b, 0.0, 659.25, 0.5, 0.32);
                bell(&mut b, 0.13, 493.88, 0.6, 0.3);
                splash(&mut b, 0.08, 0.3, 2000.0, 0.15, 41);
                b.done()
            }
        }
    }
}

/// The landing: a splash, then a rising chime (C E G C).
fn land(b: &mut Buf) {
    plop(b, 0.0, 700.0, 150.0, 0.7);
    splash(b, 0.008, 0.5, 2400.0, 0.5, 13);
    for (k, f) in [523.25, 659.25, 783.99, 1046.5].iter().enumerate() {
        bell(b, 0.18 + 0.085 * k as f32, *f, 0.9, 0.3);
    }
}

/// A mix buffer of so many seconds.
struct Buf(Vec<f32>);

impl Buf {
    fn new(seconds: f32) -> Buf {
        Buf(vec![0.0; (seconds * RATE as f32) as usize])
    }

    fn add(&mut self, at: f32, i: usize, v: f32) {
        let k = (at * RATE as f32) as usize + i;
        if let Some(s) = self.0.get_mut(k) {
            *s += v;
        }
    }

    /// Normalised under 0.89 with short fades at both ends (no clicks).
    fn done(mut self) -> Vec<f32> {
        let peak = self.0.iter().fold(0f32, |m, v| m.max(v.abs()));
        if peak > 0.89 {
            let k = 0.89 / peak;
            self.0.iter_mut().for_each(|v| *v *= k);
        }
        let n = self.0.len();
        let fade = (RATE as usize / 200).min(n / 2);
        for i in 0..fade {
            let g = i as f32 / fade as f32;
            self.0[i] *= g;
            self.0[n - 1 - i] *= g;
        }
        self.0
    }
}

/// A drop into water: a sine falling from `f0` to `f1` Hz over 70 ms.
fn plop(b: &mut Buf, at: f32, f0: f32, f1: f32, amp: f32) {
    let n = (0.12 * RATE as f32) as usize;
    let mut ph = 0f32;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let f = f1 + (f0 - f1) * (-t / 0.025).exp();
        ph += std::f32::consts::TAU * f / RATE as f32;
        let env = (t / 0.003).min(1.0) * (-t / 0.035).exp();
        b.add(at, i, amp * env * ph.sin());
    }
}

/// Water noise: white noise through a low pass at `cut` Hz, rising in 6 ms and dying over `len` seconds.
fn splash(b: &mut Buf, at: f32, len: f32, cut: f32, amp: f32, seed: u32) {
    let n = (len * RATE as f32) as usize;
    let mut s = 0x9e37_79b9u32 ^ seed.wrapping_mul(0x85eb_ca6b);
    let a = 1.0 - (-std::f32::consts::TAU * cut / RATE as f32).exp();
    let (mut lp, mut lp2) = (0f32, 0f32);
    for i in 0..n {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let w = (s as f32 / u32::MAX as f32) * 2.0 - 1.0;
        lp += a * (w - lp);
        lp2 += a * (lp - lp2);
        let t = i as f32 / RATE as f32;
        let env = (t / 0.006).min(1.0) * (-t / (len * 0.28)).exp();
        // Bubbling: the level flutters a little as the water settles.
        let flutter = 1.0 + 0.35 * (std::f32::consts::TAU * 23.0 * t + (seed as f32)).sin();
        b.add(at, i, amp * 1.8 * env * flutter * lp2);
    }
}

/// A bell: a sine with a quiet inharmonic partial, struck and ringing out over `ring` seconds.
fn bell(b: &mut Buf, at: f32, f: f32, ring: f32, amp: f32) {
    let n = (ring * 1.6 * RATE as f32) as usize;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let w = std::f32::consts::TAU * f * t;
        let env = (t / 0.002).min(1.0) * (-t / (ring * 0.32)).exp();
        let v =
            w.sin() + 0.28 * (w * 2.76).sin() * (-t / (ring * 0.1)).exp() + 0.12 * (w * 5.4).sin() * (-t / 0.03).exp();
        b.add(at, i, amp * env * v);
    }
}

/// A click: a few milliseconds of a high tone.
fn tick(b: &mut Buf, at: f32, f: f32, amp: f32) {
    let n = (0.03 * RATE as f32) as usize;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let env = (t / 0.0005).min(1.0) * (-t / 0.004).exp();
        b.add(at, i, amp * env * (std::f32::consts::TAU * f * t).sin());
    }
}

/// A tone gliding from `f0` to `f1` over `len` seconds, wavering a little.
fn glide(b: &mut Buf, at: f32, len: f32, f0: f32, f1: f32, amp: f32) {
    let n = (len * RATE as f32) as usize;
    let mut ph = 0f32;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let u = t / len;
        let f = f0 * (f1 / f0).powf(u) * (1.0 + 0.02 * (std::f32::consts::TAU * 11.0 * t).sin());
        ph += std::f32::consts::TAU * f / RATE as f32;
        let env = (t / 0.01).min(1.0) * (1.0 - u).powf(1.6);
        b.add(at, i, amp * env * (ph.sin() + 0.2 * (2.0 * ph).sin()));
    }
}

/// Samples -1..1 as a mono 16-bit PCM WAV.
fn wav(s: &[f32]) -> Arc<[u8]> {
    let data = s.len() * 2;
    let mut w = Vec::with_capacity(44 + data);
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&((36 + data) as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&RATE.to_le_bytes());
    w.extend_from_slice(&(RATE * 2).to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(data as u32).to_le_bytes());
    for v in s {
        w.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    Arc::from(w)
}

/// The reel's clicks while the zone holds the fish: one every `CLICK_EVERY` seconds.
pub const CLICK_EVERY: f32 = 0.16;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_a_quiet_enough_wav() {
        for s in ALL {
            let v = s.samples();
            assert!(!v.is_empty(), "{s:?}");
            let peak = v.iter().fold(0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.05 && peak <= 0.9, "{s:?} peak {peak}");
            assert!(v.iter().all(|x| x.is_finite()), "{s:?}");
            // Starts and ends at silence: no click at either end.
            assert!(v[0].abs() < 1e-3 && v[v.len() - 1].abs() < 1e-3, "{s:?}");
            let b = s.bytes();
            assert_eq!(&b[..4], b"RIFF");
            assert!(crate::audio::format::Decoder::new(b.clone()).is_ok(), "{s:?} decodes");
        }
    }

    /// `SFX_DIR=/some/dir cargo test ... dump_sfx` writes each as a WAV to listen to.
    #[test]
    fn dump_sfx() {
        let Ok(dir) = std::env::var("SFX_DIR") else { return };
        for s in ALL {
            std::fs::write(format!("{dir}/fishing_{}.wav", s.name()), &*s.bytes()).unwrap();
        }
    }
}
