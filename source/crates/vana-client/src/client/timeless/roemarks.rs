//! Timeless XI: Records of Eminence target markers (owner 2026-12-10: "If the quest is currently active, the
//! corresponding mob on the screen signifies that they are a target mob and it shows the status (x/x)
//! Remaining/Total kills"). The server's `modules/roe_markers` decides which enemies near us count toward each
//! active "defeat" record (it runs the records' own checks) and sends the set when it changes, as SYSTEM_3 lines
//! (s2c 0x017 kind 29, which players can't send) kept out of the log:
//!
//! - `RM1|B<zone>`: a new set begins, for that zone.
//! - `RM1|R<record>,<left>,<goal>|<index>.<index>...`: a record, its kills left and its goal, and the target indexes
//!   of the enemies near us that count. A record with many may come in several lines; they add up.
//! - `RM1|E`: the set is complete; it replaces the one drawn.
//!
//! Drawn on the modern name plates (client/modern/plates.rs): a star before the name, a "done/goal" counter after
//! it per record (counting up). A record that finishes (it leaves the set, or a repeating one starts over) shows a green "Done"
//! on its enemies for DONE. The Interface option "Records of Eminence Markers" turns them off.

use super::super::World;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// The lines' s2c 0x017 kind (SYSTEM_3) and start.
pub const KIND: u8 = 29;
pub const MARK: &str = "RM1|";

/// How long a finished record's "Done" stays.
const DONE: Duration = Duration::from_secs(3);
/// The most counters on one name (more records than this on one enemy are left off).
pub const MAX_TAGS: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub id: u16,
    pub left: u32,
    pub goal: u32,
    pub targets: Vec<u16>,
}

#[derive(Default)]
pub struct Marks {
    /// The set drawn, and its zone.
    zone: Option<u16>,
    records: Vec<Record>,
    /// The set coming in.
    pending: Option<(u16, Vec<Record>)>,
    /// Finished records' enemies, until then.
    done: HashMap<u16, Instant>,
}

/// One counter on a name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tag {
    Count { left: u32, goal: u32, slot: usize },
    Done,
}

impl Tag {
    pub fn text(&self) -> String {
        match self {
            // Counted up, kills done of the goal (owner 2026-12-10); the server sends the kills left.
            Tag::Count { left, goal, .. } => format!("{}/{goal}", goal.saturating_sub(*left)),
            Tag::Done => "Done".into(),
        }
    }
}

fn parse_record(rest: &str) -> Option<Record> {
    let (head, list) = rest.split_once('|').unwrap_or((rest, ""));
    let mut n = head.split(',').map(|x| x.trim().parse::<u32>().ok());
    let (id, left, goal) = (n.next()??, n.next()??, n.next()??);
    let targets = list.split('.').filter(|s| !s.is_empty()).filter_map(|s| s.parse::<u16>().ok()).collect();
    Some(Record { id: u16::try_from(id).ok()?, left, goal, targets })
}

impl Marks {
    /// A line from the server (its MARK already matched).
    pub fn line(&mut self, text: &str, now: Instant) {
        let body = &text[MARK.len()..];
        match body.as_bytes().first() {
            Some(b'B') => {
                let zone = body[1..].trim().parse().unwrap_or(0);
                self.pending = Some((zone, Vec::new()));
            }
            Some(b'R') => {
                if let (Some((_, list)), Some(r)) = (self.pending.as_mut(), parse_record(&body[1..])) {
                    match list.iter_mut().find(|x| x.id == r.id) {
                        Some(x) => x.targets.extend(r.targets),
                        None => list.push(r),
                    }
                }
            }
            Some(b'E') => {
                if let Some((zone, list)) = self.pending.take() {
                    self.replace(zone, list, now);
                }
            }
            _ => {}
        }
    }

    fn replace(&mut self, zone: u16, list: Vec<Record>, now: Instant) {
        if self.zone == Some(zone) {
            for old in &self.records {
                // Finished: gone from the set at its last kill, or a repeating record started over.
                let finished = match list.iter().find(|r| r.id == old.id) {
                    None => old.left <= 1,
                    Some(r) => old.left <= 1 && r.left > old.left,
                };
                if finished {
                    self.done.retain(|_, t| *t > now);
                    for &t in &old.targets {
                        self.done.insert(t, now + DONE);
                    }
                }
            }
        } else {
            self.done.clear();
        }
        self.zone = Some(zone);
        self.records = list;
    }

    /// The counters for the enemy at target index `index` in `zone`, in the records' order.
    pub fn tags(&self, zone: Option<u16>, index: u16, now: Instant) -> Vec<Tag> {
        if zone.is_none() || zone != self.zone {
            return Vec::new();
        }
        if self.done.get(&index).is_some_and(|&t| t > now) {
            return vec![Tag::Done];
        }
        self.records
            .iter()
            .filter(|r| r.left > 0 && r.targets.contains(&index))
            .enumerate()
            .take(MAX_TAGS)
            .map(|(slot, r)| Tag::Count { left: r.left, goal: r.goal, slot })
            .collect()
    }
}

/// A line from the server, kept out of the log.
pub fn line(w: &mut World, text: &str) {
    w.tl_roe.line(text, Instant::now());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(m: &mut Marks, lines: &[&str], now: Instant) {
        for l in lines {
            m.line(l, now);
        }
    }

    #[test]
    fn a_set_and_its_counts() {
        let mut m = Marks::default();
        let t = Instant::now();
        feed(&mut m, &["RM1|B102", "RM1|R7,2,5|12.40", "RM1|R7,2,5|55", "RM1|R9,7,10|40", "RM1|E"], t);
        assert_eq!(m.tags(Some(102), 12, t), vec![Tag::Count { left: 2, goal: 5, slot: 0 }]);
        assert_eq!(m.tags(Some(102), 55, t), vec![Tag::Count { left: 2, goal: 5, slot: 0 }]);
        assert_eq!(m.tags(Some(102), 40, t).len(), 2);
        // Kills done of the goal: 7 left of 10 reads 3/10.
        assert_eq!(m.tags(Some(102), 40, t)[1].text(), "3/10");
        assert!(m.tags(Some(102), 13, t).is_empty());
        // Another zone: nothing until its set comes.
        assert!(m.tags(Some(103), 12, t).is_empty());
    }

    #[test]
    fn an_unfinished_set_is_not_drawn() {
        let mut m = Marks::default();
        let t = Instant::now();
        feed(&mut m, &["RM1|B102", "RM1|R7,2,5|12"], t);
        assert!(m.tags(Some(102), 12, t).is_empty());
        m.line("RM1|E", t);
        assert_eq!(m.tags(Some(102), 12, t).len(), 1);
    }

    #[test]
    fn the_last_kill_shows_done_then_clears() {
        let mut m = Marks::default();
        let t = Instant::now();
        feed(&mut m, &["RM1|B102", "RM1|R7,1,5|12.13", "RM1|E"], t);
        feed(&mut m, &["RM1|B102", "RM1|E"], t);
        assert_eq!(m.tags(Some(102), 13, t), vec![Tag::Done]);
        assert!(m.tags(Some(102), 13, t + DONE + Duration::from_millis(1)).is_empty());
        // A repeating record starting over counts as finished too.
        feed(&mut m, &["RM1|B102", "RM1|R8,1,5|20", "RM1|E"], t);
        feed(&mut m, &["RM1|B102", "RM1|R8,5,5|20", "RM1|E"], t);
        assert_eq!(m.tags(Some(102), 20, t), vec![Tag::Done]);
    }

    #[test]
    fn a_dropped_record_with_kills_left_is_not_done() {
        let mut m = Marks::default();
        let t = Instant::now();
        feed(&mut m, &["RM1|B102", "RM1|R7,3,5|12", "RM1|E"], t);
        feed(&mut m, &["RM1|B102", "RM1|E"], t);
        assert!(m.tags(Some(102), 12, t).is_empty());
    }

    #[test]
    fn bad_lines_are_ignored() {
        let mut m = Marks::default();
        let t = Instant::now();
        feed(&mut m, &["RM1|R7,2,5|12", "RM1|E", "RM1|B102", "RM1|Rx,2|1", "RM1|Q", "RM1|E"], t);
        assert!(m.tags(Some(102), 12, t).is_empty());
        assert!(m.tags(Some(102), 1, t).is_empty());
    }
}
