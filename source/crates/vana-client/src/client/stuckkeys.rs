//! Timeless XI: keys the game thinks are held that Windows says are up (owner 2026-12-10: after a killing blow the
//! character ran on by itself, F12 showing numpad 8 held with nothing pressed). A key-up the game missed would hold a
//! movement or camera key forever. Every CHECK the held keys are asked of Windows (GetAsyncKeyState); one up at two
//! checks in a row is released for the game and logged, with the events before it, to find where its key-up went.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use winit::keyboard::KeyCode as K;

/// How often the held keys are checked against Windows.
const CHECK: Duration = Duration::from_millis(150);

/// The keys checked: the movement, camera and modifier keys.
pub const CODES: &[K] = &[
    K::Numpad0,
    K::Numpad1,
    K::Numpad2,
    K::Numpad3,
    K::Numpad4,
    K::Numpad5,
    K::Numpad6,
    K::Numpad7,
    K::Numpad8,
    K::Numpad9,
    K::ArrowLeft,
    K::ArrowUp,
    K::ArrowRight,
    K::ArrowDown,
    K::KeyW,
    K::KeyA,
    K::KeyS,
    K::KeyD,
    K::KeyQ,
    K::KeyE,
    K::KeyI,
    K::KeyJ,
    K::KeyK,
    K::KeyL,
    K::ShiftLeft,
    K::ShiftRight,
    K::ControlLeft,
    K::ControlRight,
    K::AltLeft,
    K::AltRight,
];

/// The Windows virtual keys a key can show as: numpad keys are their arrow / Home / PgUp ... twin with NumLock off.
/// Empty: not checked (keys the game doesn't hold for movement or the camera).
pub fn vks(code: K) -> &'static [i32] {
    match code {
        K::Numpad0 => &[0x60, 0x2d],
        K::Numpad1 => &[0x61, 0x23],
        K::Numpad2 => &[0x62, 0x28],
        K::Numpad3 => &[0x63, 0x22],
        K::Numpad4 => &[0x64, 0x25],
        K::Numpad5 => &[0x65, 0x0c],
        K::Numpad6 => &[0x66, 0x27],
        K::Numpad7 => &[0x67, 0x24],
        K::Numpad8 => &[0x68, 0x26],
        K::Numpad9 => &[0x69, 0x21],
        K::ArrowLeft => &[0x25],
        K::ArrowUp => &[0x26],
        K::ArrowRight => &[0x27],
        K::ArrowDown => &[0x28],
        K::KeyW => &[0x57],
        K::KeyA => &[0x41],
        K::KeyS => &[0x53],
        K::KeyD => &[0x44],
        K::KeyQ => &[0x51],
        K::KeyE => &[0x45],
        K::KeyI => &[0x49],
        K::KeyJ => &[0x4a],
        K::KeyK => &[0x4b],
        K::KeyL => &[0x4c],
        K::ShiftLeft => &[0xa0],
        K::ShiftRight => &[0xa1],
        K::ControlLeft => &[0xa2],
        K::ControlRight => &[0xa3],
        K::AltLeft => &[0xa4],
        K::AltRight => &[0xa5],
        _ => &[],
    }
}

/// Is any of these virtual keys down now? None where it can't be asked (not Windows).
#[cfg(windows)]
pub fn os_down(vks: &[i32]) -> Option<bool> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    // SAFETY: GetAsyncKeyState only reads the keyboard state.
    Some(vks.iter().any(|&vk| unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000 != 0))
}

#[cfg(not(windows))]
pub fn os_down(_vks: &[i32]) -> Option<bool> {
    None
}

#[derive(Default)]
pub struct Guard {
    last: Option<Instant>,
    suspect: HashSet<K>,
    /// The last key events (code, down), for the log line.
    recent: Vec<(K, bool)>,
}

impl Guard {
    /// A key event the game saw.
    pub fn saw(&mut self, code: K, down: bool) {
        self.recent.push((code, down));
        if self.recent.len() > 12 {
            self.recent.remove(0);
        }
        if down {
            self.suspect.remove(&code);
        }
    }

    /// The recent events, for a log line.
    pub fn recent(&self) -> String {
        self.recent.iter().map(|(k, d)| format!("{}{k:?}", if *d { "" } else { "^" })).collect::<Vec<_>>().join(" ")
    }

    /// The held keys that are up for Windows at this check and the one before: the ones to release.
    pub fn check(&mut self, now: Instant, held: &HashSet<K>, down: impl Fn(&[i32]) -> Option<bool>) -> Vec<K> {
        if self.last.is_some_and(|t| now.duration_since(t) < CHECK) {
            return Vec::new();
        }
        self.last = Some(now);
        let mut out = Vec::new();
        let mut up_now = HashSet::new();
        for &code in held {
            let v = vks(code);
            if v.is_empty() || down(v) != Some(false) {
                continue;
            }
            if self.suspect.contains(&code) {
                out.push(code);
            } else {
                up_now.insert(code);
            }
        }
        self.suspect = up_now;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_up_twice_in_a_row_is_released() {
        let mut g = Guard::default();
        let t0 = Instant::now();
        let held: HashSet<K> = [K::Numpad8, K::KeyZ].into_iter().collect();
        let up = |_: &[i32]| Some(false);
        // First check: only suspected. KeyZ is never checked (no movement key).
        assert!(g.check(t0, &held, up).is_empty());
        // Too soon: nothing.
        assert!(g.check(t0 + Duration::from_millis(50), &held, up).is_empty());
        assert_eq!(g.check(t0 + CHECK, &held, up), vec![K::Numpad8]);
    }

    #[test]
    fn held_for_real_or_pressed_again_is_left_alone() {
        let mut g = Guard::default();
        let t0 = Instant::now();
        let held: HashSet<K> = [K::Numpad8].into_iter().collect();
        assert!(g.check(t0, &held, |_| Some(false)).is_empty());
        g.saw(K::Numpad8, true);
        assert!(g.check(t0 + CHECK, &held, |_| Some(false)).is_empty());
        assert!(g.check(t0 + CHECK * 2, &held, |_| Some(true)).is_empty());
        assert!(g.check(t0 + CHECK * 3, &held, |_| Some(false)).is_empty());
        // Unknown (not Windows): never released.
        let mut h = Guard::default();
        assert!(h.check(t0, &held, |_| None).is_empty());
        assert!(h.check(t0 + CHECK, &held, |_| None).is_empty());
    }

    #[test]
    fn numpad_keys_count_their_numlock_off_twin() {
        assert_eq!(vks(K::Numpad8), &[0x68, 0x26]);
        assert!(vks(K::F1).is_empty());
        assert!(CODES.iter().all(|&c| !vks(c).is_empty() && super::super::input::dik(c).is_some()));
    }
}
