//! A zone change fades to black, then the new zone fades in once it is ready. While the screen darkens, the old zone's
//! last frame is held: the camera has already moved to the new zone.
//!
//! Ours, Settings' Zone Changes Soft: the held frame stays on screen the whole time, dimmed almost to black (DIM at
//! full fade) instead of going fully black, and the new zone fades in under it once it is ready (the held frame kept
//! that dark, so the new zone rises out of the near-black); the hold ends when the crossfade has. A zone change with no frame to hold (the login) fades through black as retail.

#[derive(Default, Clone, Copy, Debug)]
pub struct Hold {
    /// The frame is held: the last one drawn, copied from the scene texture before the next frame draws.
    pub captured: bool,
}

/// A zone change starts (a zone line touched, or the server's 0x00B): hold the frame once a world frame was drawn and
/// the screen is not black yet.
pub fn arm(h: &mut Option<Hold>, drawn: bool, fade: f32) {
    if drawn && fade < 1.0 && h.is_none() {
        log::info!("zone fade: holding the frame");
        *h = Some(Hold::default());
    }
}

/// How dark the soft hold gets at full fade (the held frame at 1 - DIM).
pub const DIM: f32 = 0.9;

/// Each frame after the fade: arms while a zone line waits; the hold ends once the screen is black (retail), or once
/// the new zone has faded in under it (soft: `fading_in` while the fade heads back to 0).
pub fn step(h: &mut Option<Hold>, zoning: bool, drawn: bool, fade: f32, soft: bool, fading_in: bool) {
    if zoning {
        arm(h, drawn, fade);
    }
    let captured = h.is_some_and(|x| x.captured);
    if !soft && captured && fade >= 1.0 {
        log::info!("zone fade: black");
        *h = None;
    }
    if soft && captured && fading_in && fade <= 0.0 && !zoning {
        log::info!("zone fade: crossfaded in");
        *h = None;
    }
}

/// What a soft hold draws this frame: the held frame alone at a level (still waiting), or over the new zone at an
/// alpha (crossfading in); None when nothing is held (or retail).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Soft {
    Alone(f32),
    Over(f32),
}

pub fn soft(h: Option<Hold>, soft: bool, fade: f32, fading_in: bool) -> Option<Soft> {
    if !soft || !h.is_some_and(|x| x.captured) {
        return None;
    }
    Some(if fading_in { Soft::Over(fade.clamp(0.0, 1.0)) } else { Soft::Alone(1.0 - DIM * fade.clamp(0.0, 1.0)) })
}

/// Native transfers that keep both maps intact. Only walking into these
/// lines uses the veil. Login, spells and ordinary warps stay unchanged.
#[derive(Default, Clone, Copy)]
pub struct Swift { pub to: u16, pub x: f32, pub z: f32, pub turn: f32 }

static ROUTES: &[(u16, &str, Swift)] = include!("swift_lines.in");

pub fn swift(zone: Option<u16>, tag: &str) -> Option<Swift> {
    let key = (zone?, tag.get(..4)?);
    let i = ROUTES.binary_search_by_key(&key, |r| (r.0, r.1)).ok()?;
    Some(ROUTES[i].2)
}

pub fn swift_pair(from: u16, to: u16) -> bool {
    let i = ROUTES.partition_point(|r| r.0 < from);
    ROUTES[i..].iter().take_while(|r| r.0 == from)
        .any(|r| r.2.to == to && !super::seamless::is_seamless_line(from, r.1))
}

#[cfg(test)]
fn warp_line(zone: Option<u16>, tag: &str) -> bool { swift(zone, tag).is_some() }

// Server-only bridge mapping, shared with the NPC preview positions in
// borders.tsv. Do not use this transform for scenery or player depth.
pub fn bridge_offset(from: u16, to: u16) -> Option<glam::Vec3> {
    let offset = glam::Vec3::new(40.0, 2.0, -176.0);
    match (from, to) {
        (235, 236) => Some(offset),
        (236, 235) => Some(-offset),
        _ => None,
    }
}

#[derive(Default)]
pub struct Warp {
    pub home_point: bool,
    pub arrived: bool,
    pub route: Swift,
    pub departure: Option<u16>,
    pub time: f32,
    pub cover: f32,
    pub opening: bool,
}

impl Warp {
    const ATTACK: f32 = 0.070;
    const REVEAL: f32 = 0.100;

    pub fn advance(&mut self, dt: f32, ready: bool) -> bool {
        // Bound jumps after a slow upload so the camera cannot skip the acceleration.
        let step = dt.min(0.04);
        self.time += step;
        // Reach peak motion for at least one update, even on instant arrivals.
        let mut release = step;
        if !self.opening && self.cover >= 1.0 && ready {
            self.opening = true;
            // Carry the fraction of the peak frame past the attack, but never
            // count a slow scene upload against the reveal.
            let excess = self.time - step - Self::ATTACK;
            if excess > 0.0 && excess < step {
                release += excess;
            }
        }
        if self.opening {
            self.cover = (self.cover - release / Self::REVEAL).max(0.0);
            self.cover == 0.0
        } else {
            self.cover = (self.time / Self::ATTACK).min(1.0);
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bastok_warp_covers_fast_and_delayed_arrivals() {
        assert!(warp_line(Some(235), "z6j2abcd"));
        assert!(warp_line(Some(236), "z6k2"));
        assert!(!warp_line(Some(235), "z6k2"));
        assert!(!warp_line(None, "z6k2"));
        for delay in [0, 100] {
            let mut w = Warp::default();
            let mut covered = false;
            let mut done = false;
            for frame in 0..150 {
                done = w.advance(1.0 / 60.0, frame >= delay);
                if frame < delay { assert!(!w.opening); }
                if w.opening { assert!(covered); }
                if w.cover == 1.0 { covered = true; }
                if done { break; }
            }
            assert!(done && covered && w.cover == 0.0);
            if delay == 0 { assert!((0.170..=0.187).contains(&w.time)); }
        }
    }

    #[test]
    fn warm_bridge_is_170_ms() {
        let mut w = Warp::default();
        for _ in 0..169 { assert!(!w.advance(0.001, true)); }
        assert!(w.advance(0.001, true) || w.advance(0.001, true));
    }

    #[test]
    fn holds_until_black() {
        let mut h = None;
        // Not zoning, or no world drawn yet (the login): nothing.
        step(&mut h, false, true, 0.0, false, false);
        step(&mut h, true, false, 0.0, false, false);
        assert!(h.is_none());
        step(&mut h, true, true, 0.0, false, false);
        assert!(h.is_some());
        // Not captured yet: kept even at black.
        step(&mut h, true, true, 1.0, false, false);
        assert!(h.is_some());
        h.as_mut().unwrap().captured = true;
        step(&mut h, true, true, 0.6, false, false);
        assert!(h.is_some());
        step(&mut h, true, true, 1.0, false, false);
        assert!(h.is_none());
        // Still waiting on the zone line, already black: no new hold.
        step(&mut h, true, true, 1.0, false, false);
        assert!(h.is_none());
    }

    #[test]
    fn soft_holds_until_crossfaded() {
        let mut h = None;
        step(&mut h, true, true, 0.0, true, false);
        h.as_mut().unwrap().captured = true;
        assert_eq!(soft(h, true, 0.0, false), Some(Soft::Alone(1.0)));
        // Full fade while the zone loads: dimmed, not black, and still held.
        step(&mut h, true, true, 1.0, true, false);
        step(&mut h, false, true, 1.0, true, false);
        assert!(h.is_some());
        assert_eq!(soft(h, true, 1.0, false), Some(Soft::Alone(1.0 - DIM)));
        // Ready: the new zone fades in under it.
        step(&mut h, false, true, 0.5, true, true);
        assert_eq!(soft(h, true, 0.5, true), Some(Soft::Over(0.5)));
        step(&mut h, false, true, 0.0, true, true);
        assert!(h.is_none());
        assert_eq!(soft(h, true, 0.0, true), None);
        // Retail never draws a soft hold.
        assert_eq!(soft(Some(Hold { captured: true }), false, 0.5, false), None);
    }
}


#[test]
fn release_walking_lines() {
    use super::seamless::is_seamless_line;
    assert_eq!(ROUTES.len(), 532);
    assert!(ROUTES.windows(2).all(|p| (p[0].0, p[0].1) < (p[1].0, p[1].1)));
    let borders = super::seamless::borders();
    assert_eq!(borders.len(), 18);
    let mut endpoints = std::collections::HashSet::new();
    for b in borders {
        assert!(!b.off, "unreleased border in the walking table: {}", b.name);
        for (from, tag, to) in [(b.a, b.a_line.as_str(), b.b), (b.b, b.b_line.as_str(), b.a)] {
            assert!(endpoints.insert((from, tag)), "duplicate endpoint {from} {tag}");
            assert_eq!(swift(Some(from), tag).map(|r| r.to), Some(to), "wrong destination {from} {tag}");
        }
    }
    assert_eq!(endpoints.len(), 36);
    assert_eq!(ROUTES.iter().filter(|r| !is_seamless_line(r.0, r.1)).count(), 496);
    // Markets to Port uses Swift. Only Mines and Metalworks have continuous scenery here.
    for (zone, tag) in [(234, "z6i2"), (235, "z6j0"), (235, "z6j6"), (237, "z6l0")] {
        assert!(endpoints.contains(&(zone, tag)));
    }
    assert!(!is_seamless_line(235, "z6j2") && !is_seamless_line(236, "z6k2"));
    for &(zone, tag, route) in ROUTES {
        assert_eq!(swift(Some(zone), tag).unwrap().to, route.to);
        assert!(route.x.is_finite() && route.z.is_finite() && route.turn.is_finite());
    }
    assert!(is_seamless_line(231, "z6f2"));
    assert!(!is_seamless_line(231, "z6f8"));
    assert!(swift(None, "z6f2").is_none());
    assert!(swift(Some(231), "xxxx").is_none());
}
