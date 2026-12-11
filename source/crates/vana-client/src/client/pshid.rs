#![cfg_attr(not(windows), allow(dead_code))]
//! Timeless XI: PlayStation controllers on Windows, read straight from their HID reports. Windows.Gaming.Input hands
//! gilrs a DualSense or DualShock 4 only as a raw device, so its buttons never reached the game (a tester's PS5 pad,
//! plugged in by USB, did nothing). A thread opens the first Sony pad (the HID interfaces client/lua/devices.rs lists)
//! and keeps its latest state; gamepad.rs plays it when no Xbox-style pad is the one in use.
//!
//! Reports read (by report id and length):
//! - DualSense over USB (0x01, 64 bytes): sticks at 1, triggers at 5, buttons at 8.
//! - DualSense over Bluetooth, full mode (0x31): the same, one byte later.
//! - DualShock 4 (USB 0x01, or Bluetooth's basic 0x01) and DualSense's basic Bluetooth 0x01: sticks at 1, buttons at
//!   5, triggers at 8.
//! - DualShock 4 over Bluetooth, full mode (0x11): the same, two bytes later.
//!
//! Buttons: the low nibble of the first byte is the d-pad (0 up, clockwise to 7, 8 none), then square, cross, circle,
//! triangle; the next byte L1, R1, L2, R2, Create / Share, Options, L3, R3. Cross is the bottom face button (gilrs's
//! South, the confirm button).

use super::gamepad::Pad;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SONY: u16 = 0x054c;
const DUALSENSE: &[u16] = &[0x0ce6, 0x0df2];
const DUALSHOCK4: &[u16] = &[0x05c4, 0x09cc, 0x0ba0];
/// A pad sends reports many times a second: none for this long and it's gone.
const FRESH: Duration = Duration::from_secs(1);
/// How often a missing pad is looked for again.
const LOOK: Duration = Duration::from_secs(3);
/// A trigger past this (0 ..= 1) is its button held, as gilrs's default press threshold.
const TRIGGER_PRESS: f32 = 0.75;

#[derive(Default)]
struct Latest {
    name: String,
    pad: Option<Pad>,
    at: Option<Instant>,
}

pub struct PsHid {
    latest: Arc<Mutex<Latest>>,
}

pub fn is_playstation(vendor: u16, product: u16) -> bool {
    vendor == SONY && (DUALSENSE.contains(&product) || DUALSHOCK4.contains(&product))
}

impl PsHid {
    pub fn start() -> PsHid {
        let latest = Arc::new(Mutex::new(Latest::default()));
        let l = latest.clone();
        let _ = std::thread::Builder::new().name("pad-hid".into()).spawn(move || run(&l));
        PsHid { latest }
    }

    /// The pad's state, if it sent a report lately.
    pub fn state(&self) -> Option<Pad> {
        let l = self.latest.lock().ok()?;
        l.at.filter(|t| t.elapsed() < FRESH).and(l.pad.clone())
    }

    pub fn name(&self) -> Option<String> {
        let l = self.latest.lock().ok()?;
        l.at.filter(|t| t.elapsed() < FRESH).map(|_| l.name.clone())
    }
}

fn run(latest: &Arc<Mutex<Latest>>) {
    use std::io::Read;
    let mut said = false;
    loop {
        let devs: Vec<_> =
            super::lua::devices::list().into_iter().filter(|d| is_playstation(d.vendor, d.product)).collect();
        if devs.is_empty() {
            said = false;
        }
        for d in devs {
            let f = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&d.path)
                .or_else(|_| std::fs::OpenOptions::new().read(true).open(&d.path));
            let mut f = match f {
                Ok(f) => f,
                Err(e) => {
                    if !said {
                        log::warn!("gamepad (HID): opening {} ({:04x}:{:04x}): {e}", d.name, d.vendor, d.product);
                    }
                    continue;
                }
            };
            let name = if d.name.is_empty() { "PlayStation controller".to_string() } else { d.name.clone() };
            log::info!("gamepad (HID) connected: {name} ({:04x}:{:04x})", d.vendor, d.product);
            said = true;
            let mut buf = vec![0u8; 1024];
            let mut good = 0u32;
            loop {
                match f.read(&mut buf) {
                    Ok(0) => continue,
                    Ok(n) => {
                        if let Some(p) = parse(d.product, &buf[..n]) {
                            good += 1;
                            if let Ok(mut l) = latest.lock() {
                                l.name.clone_from(&name);
                                l.pad = Some(p);
                                l.at = Some(Instant::now());
                            }
                        } else if good == 0 && n > 0 {
                            log::debug!("gamepad (HID): report {:#04x}, {n} bytes, not read", buf[0]);
                        }
                    }
                    Err(e) => {
                        log::info!("gamepad (HID) {name}: {e}");
                        break;
                    }
                }
            }
            if let Ok(mut l) = latest.lock() {
                *l = Latest::default();
            }
        }
        std::thread::sleep(LOOK);
    }
}

/// One input report as gamepad.rs's pad (padsin's virtual button numbers, sticks up positive, triggers 0 ..= 1).
pub fn parse(product: u16, b: &[u8]) -> Option<Pad> {
    let dualsense = DUALSENSE.contains(&product);
    // (sticks, triggers, buttons) offsets
    let (s, t, k) = match (*b.first()?, b.len()) {
        (0x01, n) if dualsense && n >= 64 => (1, 5, 8),
        (0x31, n) if dualsense && n >= 12 => (2, 6, 9),
        (0x01, n) if n >= 10 => (1, 8, 5),
        (0x11, n) if !dualsense && n >= 12 => (3, 10, 7),
        _ => return None,
    };
    let at = |i: usize| b.get(i).copied().unwrap_or(0);
    let stick = |v: u8| ((v as f32 - 128.0) / 127.0).clamp(-1.0, 1.0);
    let (b0, b1, lt, rt) = (at(k), at(k + 1), at(t) as f32 / 255.0, at(t + 1) as f32 / 255.0);
    let hat = b0 & 0x0f;
    let mut buttons = Vec::new();
    let mut on = |held: bool, n: u8| {
        if held {
            buttons.push(n);
        }
    };
    // gamepad::VIRTUAL's numbers: East 0, West 1, North 2, South 3, d-pad right 4, left 5, up 6, down 7, L1 8, L2 9,
    // L3 10, R1 11, R2 12, R3 13, Start 14, Select 15.
    on(b0 & 0x40 != 0, 0); // circle
    on(b0 & 0x10 != 0, 1); // square
    on(b0 & 0x80 != 0, 2); // triangle
    on(b0 & 0x20 != 0, 3); // cross
    on(matches!(hat, 1..=3), 4);
    on(matches!(hat, 5..=7), 5);
    on(matches!(hat, 0 | 1 | 7), 6);
    on(matches!(hat, 3..=5), 7);
    on(b1 & 0x01 != 0, 8);
    on(b1 & 0x04 != 0 || lt > TRIGGER_PRESS, 9);
    on(b1 & 0x40 != 0, 10);
    on(b1 & 0x02 != 0, 11);
    on(b1 & 0x08 != 0 || rt > TRIGGER_PRESS, 12);
    on(b1 & 0x80 != 0, 13);
    on(b1 & 0x20 != 0, 14);
    on(b1 & 0x10 != 0, 15);
    Some(Pad { buttons, axes: [stick(at(s)), -stick(at(s + 1)), stick(at(s + 2)), -stick(at(s + 3)), lt, rt] })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usb_ds(lx: u8, ly: u8, b0: u8, b1: u8, l2: u8) -> Vec<u8> {
        let mut r = vec![0u8; 64];
        r[0] = 0x01;
        (r[1], r[2], r[3], r[4], r[5], r[6]) = (lx, ly, 128, 128, l2, 0);
        (r[8], r[9]) = (b0, b1);
        r
    }

    #[test]
    fn dualsense_usb() {
        // Resting: d-pad none (8), sticks centred.
        let p = parse(0x0ce6, &usb_ds(128, 128, 0x08, 0, 0)).unwrap();
        assert!(p.buttons.is_empty());
        assert!(p.axes[0].abs() < 0.01 && p.axes[1].abs() < 0.01);
        // Cross + d-pad up-right, L1 + Options, stick pushed up, L2 half down.
        let p = parse(0x0ce6, &usb_ds(128, 0, 0x20 | 0x01, 0x01 | 0x20, 128)).unwrap();
        assert_eq!(p.buttons, vec![3, 4, 6, 8, 14]);
        assert!(p.axes[1] > 0.99, "up is positive");
        assert!((p.axes[4] - 0.5).abs() < 0.01);
        // L2 fully down counts as its button.
        assert!(parse(0x0ce6, &usb_ds(128, 128, 0x08, 0, 255)).unwrap().buttons.contains(&9));
    }

    #[test]
    fn dualshock4_and_bluetooth() {
        // DS4 USB: sticks 1..4, buttons 5..6, triggers 8..9.
        let mut r = vec![0u8; 64];
        r[0] = 0x01;
        (r[1], r[2], r[3], r[4]) = (255, 128, 128, 128);
        (r[5], r[6]) = (0x08 | 0x40, 0x02);
        let p = parse(0x09cc, &r).unwrap();
        assert_eq!(p.buttons, vec![0, 11]);
        assert!(p.axes[0] > 0.99);
        // DualSense basic Bluetooth (10 bytes): the DS4 layout.
        let p = parse(0x0ce6, &r[..10]).unwrap();
        assert_eq!(p.buttons, vec![0, 11]);
        // DualSense full Bluetooth 0x31: USB's layout a byte later.
        let mut bt = vec![0u8; 78];
        bt[0] = 0x31;
        bt[1 + 8] = 0x08 | 0x80;
        (bt[2], bt[3], bt[4], bt[5]) = (128, 128, 128, 128);
        assert_eq!(parse(0x0ce6, &bt).unwrap().buttons, vec![2]);
        // DS4 full Bluetooth 0x11: two bytes later.
        let mut ds4 = vec![0u8; 78];
        ds4[0] = 0x11;
        (ds4[3], ds4[4], ds4[5], ds4[6]) = (128, 128, 128, 128);
        ds4[7] = 0x08 | 0x10;
        assert_eq!(parse(0x05c4, &ds4).unwrap().buttons, vec![1]);
        // Not a pad's report.
        assert!(parse(0x0ce6, &[0x05, 1, 2]).is_none());
    }

    #[test]
    fn sony_ids() {
        assert!(is_playstation(0x054c, 0x0ce6));
        assert!(!is_playstation(0x045e, 0x0ce6));
        assert!(!is_playstation(0x054c, 0x0001));
    }
}
