//! Timeless XI (Settings' Weather Particles, render/drift.rs `leaf_vs`): falling leaves that come off the trees now
//! and then rather than raining down all the time. Most of the time the woods are still; a gust comes through (more
//! often in a wind, seldom in rain or early in the morning, and some spells of a few minutes are calm throughout),
//! shakes leaves out of the nearest canopies, and they rock down, land under their tree, lie a while and fade. A fight
//! or a spell beside a tree, or riding hard past one, shakes a few loose too.
//!
//! The shader decides every leaf from the clock; this side only keeps the trees round the camera in steady slots,
//! when each was last shaken, the gusts' settings and a grid of ground heights for the leaves to land on.

use crate::render::drift::{GROUND_N, LEAF_SLOTS, LeafFrame};
use glam::Vec3;

/// Trees further than this from the camera leave their slot (the leaves fade out well before it).
const KEEP: f32 = 55.0;
/// A tree shakes at most this often (seconds).
const SHAKE_EVERY: f32 = 15.0;
/// The ground grid's spacing (yalms) and the step its corner snaps to.
const GROUND_STEP: f32 = 2.5;
const GROUND_SNAP: f32 = 5.0;

#[derive(Default)]
pub struct Leaves {
    /// Each slot's tree (its spot as ZoneGeometry::tree_spots gives it).
    slots: [Option<[f32; 4]>; LEAF_SLOTS],
    /// Each slot's last shake on the leaves' clock (0 none).
    shakes: [f32; LEAF_SLOTS],
    /// The ground grid's corner and heights.
    ground: Option<([f32; 2], Vec<f32>)>,
    /// Our last place and when, for riding past trees.
    last: Option<(Vec3, f32)>,
    /// The zone the slots are for.
    zone: u16,
    /// Slots borrowed by something that is not a tree (a fallen Barkback's sapling) until this time (0: a tree's).
    temps: [f32; LEAF_SLOTS],
}

impl Leaves {
    /// A new zone: no trees, no shakes, no ground.
    pub fn zone(&mut self, zone: u16) {
        if self.zone != zone {
            *self = Self { zone, ..Self::default() };
        }
    }

    /// The leaves' clock: the world's seconds as the shader takes them (render/drift.rs wraps its clock the same).
    pub fn clock(seconds: f32) -> f32 {
        seconds.rem_euclid(36000.0)
    }

    /// Keeps the slots on the trees nearest `centre`: a tree still near keeps its slot (its leaves stay put), empty
    /// slots take the nearest trees not yet in one.
    pub fn pick(&mut self, spots: &[[f32; 4]], centre: Vec3) {
        let d2 = |s: &[f32; 4]| (s[0] - centre.x).powi(2) + (s[2] - centre.z).powi(2);
        for ((slot, shake), temp) in self.slots.iter_mut().zip(self.shakes.iter_mut()).zip(self.temps.iter_mut()) {
            if slot.is_some_and(|s| d2(&s) > KEEP * KEEP) {
                *slot = None;
                *shake = 0.0;
                *temp = 0.0;
            }
        }
        if self.slots.iter().all(|s| s.is_some()) {
            return;
        }
        let mut near: Vec<&[f32; 4]> = spots
            .iter()
            .filter(|s| d2(s) <= KEEP * KEEP && !self.slots.iter().flatten().any(|k| k == *s))
            .collect();
        near.sort_by(|a, b| d2(a).total_cmp(&d2(b)));
        let mut near = near.into_iter();
        for (slot, shake) in self.slots.iter_mut().zip(self.shakes.iter_mut()) {
            if slot.is_none() {
                match near.next() {
                    Some(s) => {
                        *slot = Some(*s);
                        *shake = 0.0;
                    }
                    None => break,
                }
            }
        }
    }

    /// Something happened at `p` (a blow, a spell, a rider): the nearest kept tree within reach of it drops a few
    /// leaves, unless it did so in the last SHAKE_EVERY seconds.
    pub fn shake_at(&mut self, p: Vec3, now: f32) {
        let mut best: Option<(usize, f32)> = None;
        for (i, s) in self.slots.iter().enumerate() {
            let Some(s) = s else { continue };
            let d = ((s[0] - p.x).powi(2) + (s[2] - p.z).powi(2)).sqrt();
            let reach = 4.0 + 0.18 * s[3];
            if d <= reach && best.is_none_or(|(_, b)| d < b) {
                best = Some((i, d));
            }
        }
        if let Some((i, _)) = best
            && (self.shakes[i] <= 0.0 || now - self.shakes[i] >= SHAKE_EVERY)
        {
            self.shakes[i] = now.max(0.001);
        }
    }

    /// Leaves come off `spot` (x, ground y, z and a height, as a tree's spot) now: it borrows a slot (an empty one,
    /// else the one whose tree is furthest from it) until `until`, and is shaken.
    pub fn drop_from(&mut self, spot: [f32; 4], now: f32, until: f32) {
        let d2 = |s: &Option<[f32; 4]>| s.map_or(f32::MAX, |s| (s[0] - spot[0]).powi(2) + (s[2] - spot[2]).powi(2));
        let i = self
            .slots
            .iter()
            .position(|s| s.is_none())
            .or_else(|| (0..LEAF_SLOTS).max_by(|&a, &b| d2(&self.slots[a]).total_cmp(&d2(&self.slots[b]))))
            .unwrap_or(0);
        self.slots[i] = Some(spot);
        self.shakes[i] = now.max(0.001);
        self.temps[i] = until;
    }

    /// Borrowed slots whose time is up are given back (a tree takes them again on the next `pick`).
    pub fn expire(&mut self, now: f32) {
        for i in 0..LEAF_SLOTS {
            if self.temps[i] > 0.0 && now >= self.temps[i] {
                self.slots[i] = None;
                self.shakes[i] = 0.0;
                self.temps[i] = 0.0;
            }
        }
    }

    /// Our own movement: riding (or running) hard past a tree shakes it.
    pub fn moved(&mut self, me: Vec3, now: f32) {
        if let Some((p, t)) = self.last {
            let dt = now - t;
            if dt > 0.0 && dt < 0.5 {
                let speed = Vec3::new(me.x - p.x, 0.0, me.z - p.z).length() / dt;
                if speed > 6.5 {
                    self.shake_at(me, now);
                }
            }
        }
        self.last = Some((me, now));
    }

    /// The ground under the leaves round `centre`, looked up again only when the camera has moved a cell: `floor` is
    /// the ground's height at (x, z) for something at about `centre`'s height (client/ground.rs settle).
    pub fn ground(&mut self, centre: Vec3, floor: impl Fn(f32, f32, f32) -> Option<f32>) {
        let half = GROUND_STEP * (GROUND_N as f32 - 1.0) / 2.0;
        let corner = [
            ((centre.x - half) / GROUND_SNAP).round() * GROUND_SNAP,
            ((centre.z - half) / GROUND_SNAP).round() * GROUND_SNAP,
        ];
        if self.ground.as_ref().is_some_and(|(c, _)| *c == corner) {
            return;
        }
        let mut h = Vec::with_capacity(GROUND_N * GROUND_N);
        for z in 0..GROUND_N {
            for x in 0..GROUND_N {
                let (px, pz) = (corner[0] + x as f32 * GROUND_STEP, corner[1] + z as f32 * GROUND_STEP);
                h.push(floor(px, pz, centre.y).unwrap_or(1e9));
            }
        }
        self.ground = Some((corner, h));
    }

    /// What the shader takes: the slots' trees and shakes, the gusts and the ground.
    pub fn frame(&self, gust: [f32; 3]) -> LeafFrame {
        let mut f = LeafFrame::default();
        for (i, s) in self.slots.iter().enumerate() {
            f.trees[i] = s.unwrap_or([0.0; 4]);
            f.shakes[i / 4][i % 4] = self.shakes[i];
        }
        f.gust = [gust[0], gust[1], gust[2], 0.0];
        if let Some((c, h)) = &self.ground {
            f.ground_at = [c[0], c[1], GROUND_STEP, GROUND_N as f32];
            for (k, v) in h.iter().enumerate() {
                f.ground[k / 4][k % 4] = *v;
            }
        }
        f
    }

    #[cfg(test)]
    fn kept(&self) -> Vec<[f32; 4]> {
        self.slots.iter().flatten().copied().collect()
    }
}

fn hash(x: f32) -> f32 {
    ((x * 12.9898 + 4.1414).sin() * 43758.547).fract().abs()
}

/// The gusts' settings (render/drift.rs `gust_at`): x the chance a 40-second window holds a gust, y how strong they
/// are, z the zone's seed. A breeze brings one about every minute (owner, 2026-12-14: one every three minutes or so
/// was never seen), a gale one most windows; rain (wet leaves stay on) far fewer and the early morning (05:00..09:00)
/// somewhat fewer; and about one eight-minute spell in seven (`seconds`, the leaves' clock) is calm throughout.
/// Between gusts a leaf still lets go now and then (the shader's trickle).
pub fn gust(zone: u16, weather: u16, wind: f32, minute: f32, seconds: f32) -> [f32; 3] {
    let seed = zone as f32 * 0.173;
    let spell = (seconds / 480.0).floor();
    if hash(spell * 1.37 + seed) < 0.15 {
        return [0.0, 0.0, seed];
    }
    let breeze = (wind / 1.3).clamp(0.6, 3.0);
    let mut rate = 0.6 * breeze;
    if matches!(weather, 6 | 7 | 14 | 15) {
        rate *= 0.35;
    }
    if (300.0..540.0).contains(&minute) {
        rate *= 0.7;
    }
    [rate.min(0.95), 0.7 + 0.3 * (wind / 4.0).min(1.0), seed]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(x: f32, z: f32) -> [f32; 4] {
        [x, 0.0, z, 20.0]
    }

    /// A tree near the camera keeps its slot while the camera moves about (its falling leaves don't jump); one left
    /// far behind gives its slot up to a new one ahead.
    #[test]
    fn slots_stay_with_their_trees() {
        let spots: Vec<[f32; 4]> = (0..120).map(|i| tree(i as f32 * 1.5, 0.0)).collect();
        let mut l = Leaves::default();
        l.pick(&spots, Vec3::ZERO);
        let first = l.slots;
        assert_eq!(l.kept().len(), LEAF_SLOTS);
        l.pick(&spots, Vec3::new(6.0, 0.0, 0.0));
        assert_eq!(l.slots, first, "a small step changes nothing");
        l.pick(&spots, Vec3::new(120.0, 0.0, 0.0));
        let kept = l.kept();
        assert!(kept.iter().all(|s| (s[0] - 120.0).abs() <= KEEP), "{kept:?}");
        // Trees that were kept and are still near sit in the same slot as before.
        for (a, b) in first.iter().zip(l.slots.iter()) {
            if let (Some(a), Some(b)) = (a, b)
                && (a[0] - 120.0).abs() <= KEEP
            {
                assert_eq!(a, b);
            }
        }
    }

    /// A shake drops the nearest tree's leaves, at most every SHAKE_EVERY seconds; nothing out of reach shakes.
    #[test]
    fn shakes_by_the_nearest_tree() {
        let spots = vec![tree(0.0, 0.0), tree(20.0, 0.0)];
        let mut l = Leaves::default();
        l.pick(&spots, Vec3::ZERO);
        let i = l.slots.iter().position(|s| *s == Some(tree(20.0, 0.0))).unwrap();
        l.shake_at(Vec3::new(18.0, 0.0, 1.0), 100.0);
        assert_eq!(l.shakes[i], 100.0);
        l.shake_at(Vec3::new(18.0, 0.0, 1.0), 105.0);
        assert_eq!(l.shakes[i], 100.0, "too soon");
        l.shake_at(Vec3::new(18.0, 0.0, 1.0), 116.0);
        assert_eq!(l.shakes[i], 116.0);
        let before = l.shakes;
        l.shake_at(Vec3::new(10.0, 0.0, 30.0), 200.0);
        assert_eq!(l.shakes, before, "nothing near");
    }

    /// Riding past a tree shakes it; walking past doesn't.
    #[test]
    fn riding_past_shakes() {
        let mut l = Leaves::default();
        l.pick(&[tree(0.0, 0.0)], Vec3::ZERO);
        l.moved(Vec3::new(1.0, 0.0, 0.0), 10.0);
        l.moved(Vec3::new(1.5, 0.0, 0.0), 10.1);
        assert_eq!(l.shakes[0], 0.0, "5 yalms a second: a walk");
        l.moved(Vec3::new(2.5, 0.0, 0.0), 10.2);
        assert_eq!(l.shakes[0], 10.2, "10 yalms a second: riding");
    }

    /// Gusts: some spells calm, wind brings more, rain and morning fewer.
    #[test]
    fn gusts_follow_the_weather() {
        let calm = (0..200).filter(|k| gust(100, 1, 1.3, 720.0, *k as f32 * 480.0)[0] == 0.0).count();
        assert!((12..50).contains(&calm), "{calm} of 200 spells calm");
        let t = (0..50).map(|k| k as f32 * 480.0).find(|t| gust(100, 1, 1.3, 720.0, *t)[0] > 0.0).unwrap();
        let fair = gust(100, 1, 1.3, 720.0, t)[0];
        assert!(fair >= 0.5, "a breeze: a gust most minutes ({fair})");
        assert!(gust(100, 11, 5.5, 720.0, t)[0] > fair * 1.5);
        assert!(gust(100, 6, 1.3, 720.0, t)[0] < fair * 0.5);
        assert!(gust(100, 1, 1.3, 400.0, t)[0] < fair);
    }

    /// The ground grid is looked up once per cell the camera moves, snapped so it doesn't shift under the leaves.
    #[test]
    fn ground_grid_snaps() {
        let calls = std::cell::Cell::new(0);
        let mut l = Leaves::default();
        let floor = |_x: f32, _z: f32, y: f32| {
            calls.set(calls.get() + 1);
            Some(y + 1.0)
        };
        l.ground(Vec3::new(10.0, -5.0, 10.0), floor);
        assert_eq!(calls.get(), GROUND_N * GROUND_N);
        l.ground(Vec3::new(11.0, -5.0, 10.5), floor);
        assert_eq!(calls.get(), GROUND_N * GROUND_N, "same cell");
        let f = l.frame([0.5, 1.0, 0.0]);
        assert_eq!(f.ground_at[3], GROUND_N as f32);
        assert_eq!(f.ground[0][0], -4.0);
        assert_eq!(f.ground_at[0] % GROUND_SNAP, 0.0);
    }

    /// A fallen Barkback borrows a slot, is shaken at once, and gives the slot back when its time is up; with every
    /// slot taken it takes the tree furthest from it.
    #[test]
    fn borrowed_slot_comes_back() {
        let mut l = Leaves::default();
        let trees: Vec<[f32; 4]> = (0..LEAF_SLOTS).map(|i| [i as f32 * 1.5, 0.0, 0.0, 8.0]).collect();
        l.pick(&trees, Vec3::ZERO);
        assert_eq!(l.kept().len(), LEAF_SLOTS);
        l.drop_from([1.0, 0.0, 0.0, 1.6], 10.0, 55.0);
        let f = l.frame([0.0; 3]);
        let i = f.trees.iter().position(|t| *t == [1.0, 0.0, 0.0, 1.6]).unwrap();
        assert_eq!(f.shakes[i / 4][i % 4], 10.0);
        // The furthest tree (x = 46.5) gave its slot up.
        assert!(!l.kept().contains(&[46.5, 0.0, 0.0, 8.0]));
        l.expire(54.0);
        assert!(l.kept().contains(&[1.0, 0.0, 0.0, 1.6]));
        l.expire(55.0);
        assert!(!l.kept().contains(&[1.0, 0.0, 0.0, 1.6]));
        l.pick(&trees, Vec3::ZERO);
        assert_eq!(l.kept().len(), LEAF_SLOTS);
    }
}
