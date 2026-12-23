//! Timeless XI: the mission guide (owner 2026-12-12). The server's mission_guide module knows, from the mission
//! scripts' own progress, the step each storyline is on (one spoiler-free line: where to go, what to do) and the place
//! to pin. We ask for it ("mg" in the companions addon packet: c2s 0x0B5, \x7F"CM|mg") after zoning, when an event
//! (a cutscene, a talk, a trade) ends, when the Missions log opens, and every so often; the answer comes on hidden
//! SYSTEM_3 lines (`MG1|`, kept out of the log):
//!   MG1|B                                   the answer starts
//!   MG1|S|log|mission|step|steps|zone|npc|x|z|number   a storyline's step (0 of n: none written; 0 of 0: no
//!       steps); x / z where its NPC stands in that zone (empty: unknown), npc its id when it is in ours; number the
//!       mission's number as players say it ("Bastok 1-3", "CoP 4-3").
//!   MG1|T|log|text                          the step's line (more T lines continue it)
//!   MG1|E                                   the answer ends
//! Drawn by modern/tlguide.rs (the tracker, the map's pin) and modern/journal.rs (the Missions log).

use std::time::{Duration, Instant};

use super::super::World;

pub const MARK: &str = "MG1|";
/// The line kind the server's SYSTEM_3 lines arrive as (as the map feed's).
pub const KIND: u8 = 29;
/// The nation storylines' "between missions" id.
pub const NONE: u16 = 0xffff;

/// How often we ask while nothing else does, and how soon after an event or zoning.
const EVERY: Duration = Duration::from_secs(20);
const SOON: Duration = Duration::from_millis(1500);
/// How long a finished step shows as done before the next.
pub const FLASH: f32 = 3.0;
/// The Missions log counts as still open when drawn within this (a longer gap is a new visit: no switch on opening).
const LOG_SEEN: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    /// The server's mission log (0..2 the nations, 3 Zilart, 4 Aht Urhgan, 6 Promathia).
    pub log: u8,
    pub mission: u16,
    /// 1-based; 0 when no step is written for where the player is (the mission's own description stands).
    pub step: u16,
    pub steps: u16,
    /// Where to go (0 none); the NPC's id when it is in our zone; where it stands in that zone, when known.
    pub zone: u16,
    pub npc: u32,
    pub at: Option<(f32, f32)>,
    /// "Bastok 1-3", "CoP 4-3", "ToAU 12" (the storyline's short name for one with no number).
    pub number: String,
    pub text: String,
}

#[derive(Default)]
pub struct Guide {
    pub quest_steps: Vec<(u8, u16, usize)>,
    pending_quests: Vec<(u8, u16, usize)>,
    pub journal_info: Option<([u8; 6], [u32; 4])>,
    /// The last full answer, a step per storyline.
    pub steps: Vec<Step>,
    building: Vec<Step>,
    /// When we last asked; ask again at `due`.
    asked: Option<Instant>,
    due: Option<Instant>,
    /// The zone and the event state we last saw (an event ending or a zone change asks again).
    zone: u16,
    in_event: bool,
    /// The storyline the tracker follows (a server log); None: the nation's.
    pub tracked: Option<u8>,
    /// A step just finished: the one it was and when (the tracker shows it done for a moment).
    pub done: Option<(Step, Instant)>,
    /// The server answers (an older one never does: the tracker stays away).
    pub heard: bool,
    /// The Missions log's cursor (its log and row) when last drawn, and when.
    log_seen: Option<((usize, usize), Instant)>,
}

impl Guide {
    /// The step for a storyline (server log).
    pub fn of(&self, log: u8) -> Option<&Step> {
        self.steps.iter().find(|s| s.log == log)
    }

    /// The Missions log's cursor this frame (its log and row) and, when it's on a current mission, that storyline (a
    /// server log). A move the player makes (with the d-pad, LB / RB or the mouse; not the log just opening) onto a
    /// storyline's current mission makes the tracker follow it: the controller's way to switch. True when it changed.
    pub fn log_cursor(&mut self, at: (usize, usize), current: Option<u8>) -> bool {
        let now = Instant::now();
        let moved = self.log_seen.is_some_and(|(p, t)| p != at && now.duration_since(t) < LOG_SEEN);
        self.log_seen = Some((at, now));
        match current {
            Some(g) if moved && self.tracked != Some(g) && self.of(g).is_some() => {
                self.tracked = Some(g);
                true
            }
            _ => false,
        }
    }

    /// Ask soon (the Missions log is open...), unless we asked a moment ago.
    pub fn soon(&mut self) {
        if self.asked.is_some_and(|t| t.elapsed() < Duration::from_secs(5)) || self.due.is_some() {
            return;
        }
        let at = Instant::now() + SOON;
        self.due = Some(self.due.map_or(at, |d| d.min(at)));
    }
}

/// The client's journal log (retail's order) for a server log, and back.
pub fn client_log(server: u8) -> Option<usize> {
    match server {
        0..=3 => Some(server as usize),
        6 => Some(4),
        4 => Some(6),
        _ => None,
    }
}

pub fn server_log(client: usize) -> Option<u8> {
    match client {
        0..=3 => Some(client as u8),
        4 => Some(6),
        6 => Some(4),
        _ => None,
    }
}

/// A storyline's name for the tracker.
pub fn storyline(log: u8) -> &'static str {
    match log {
        0 => "San d'Oria",
        1 => "Bastok",
        2 => "Windurst",
        3 => "Rise of the Zilart",
        4 => "Treasures of Aht Urhgan",
        6 => "Chains of Promathia",
        _ => "Missions",
    }
}

/// A line from the server (`MG1|...`, the mark anywhere in it).
pub fn line(w: &mut World, text: &str) {
    let Some(at) = text.find(MARK) else { return };
    let body: String = text[at + MARK.len()..].chars().filter(|c| !c.is_control()).collect();
    let mut chime = false;
    let g = &mut w.mguide;
    g.heard = true;
    let mut f = body.splitn(3, '|');
    match f.next() {
        Some("B") => {
            g.building.clear();
            g.pending_quests.clear();
            g.journal_info = None;
        }
        Some("Q1") => {
            for item in body.split('|').skip(1) {
                if let Some(q) = parse_quest(item)
                    && g.pending_quests.len() < 256
                {
                    g.pending_quests.push(q);
                }
            }
        }
        Some("J") => g.journal_info = parse_info(&body),
        Some("S") => {
            if let Some(step) = parse_step(&body) {
                g.building.push(step);
            }
        }
        Some("T") => {
            let log: u8 = f.next().and_then(|l| l.trim().parse().ok()).unwrap_or(255);
            let more = f.next().unwrap_or("");
            if let Some(s) = g.building.iter_mut().rev().find(|s| s.log == log) {
                s.text.push_str(more);
            }
        }
        Some("E") => {
            g.quest_steps = std::mem::take(&mut g.pending_quests);
            let new = std::mem::take(&mut g.building);
            // A step finished (the same mission one step on, or the next mission): show it done for a moment.
            for old in &g.steps {
                if let Some(n) = new.iter().find(|s| s.log == old.log)
                    && old.step > 0
                    && (n.mission != old.mission || n.step != old.step)
                {
                    g.done = Some((old.clone(), Instant::now()));
                    chime = true;
                }
            }
            g.steps = new;
        }
        _ => {}
    }
    if chime {
        w.sounds.push(crate::audio::Ui::Select as u32);
    }
}

/// A step line's fields ("S|log|mission|step|steps|zone|npc|x|z|number").
fn parse_quest(item: &str) -> Option<(u8, u16, usize)> {
    let mut f = item.split(':');
    let area = f.next()?.parse().ok()?;
    let id = f.next()?.parse().ok()?;
    let step = f.next()?.parse().ok()?;
    (area <= 6 && id < 256 && (2..=match (area,id){(0,113)|(1,84)|(2,94)|(3,90)=>22,(5,11)=>10,_=>9}).contains(&step) && f.next().is_none()).then_some((area, id, step))
}

fn parse_info(body: &str) -> Option<([u8; 6], [u32; 4])> {
    let mut fields = body.split('|');
    if fields.next()? != "J" {
        return None;
    }
    let mut fame = [0; 6];
    let mut points = [0; 4];
    for n in &mut fame {
        *n = fields.next()?.parse().ok()?;
        if *n > 9 {
            return None;
        }
    }
    for bits in &mut points {
        *bits = u32::from_str_radix(fields.next()?, 16).ok()?;
    }
    fields.next().is_none().then_some((fame, points))
}

#[test]
fn journal_info_requires_the_entire_snapshot() {
    assert_eq!(parse_info("J|1|2|3|4|5|6|80000000|0|0|ff"), Some(([1, 2, 3, 4, 5, 6], [0x80000000, 0, 0, 255])));
    assert!(parse_info("J|1|2|3|4|5|6|ff").is_none());
}

fn parse_step(body: &str) -> Option<Step> {
    let n: Vec<&str> = body.get(2..)?.split('|').collect();
    if n.len() < 8 {
        return None;
    }
    let num = |i: usize| n[i].trim().parse::<i64>().unwrap_or(0);
    let float = |i: usize| n.get(i).and_then(|v| v.trim().parse::<f32>().ok());
    Some(Step {
        log: num(0) as u8,
        mission: num(1) as u16,
        step: num(2) as u16,
        steps: num(3) as u16,
        zone: num(4) as u16,
        npc: num(5) as u32,
        at: float(6).zip(float(7)),
        number: n.get(8).map_or(String::new(), |v| v.trim().to_string()),
        text: String::new(),
    })
}

/// Each frame in the field: ask when due (zoning, an event ending, now and then).
pub fn tick(w: &mut World) {
    if !w.timeless || !w.in_scene() {
        return;
    }
    let now = Instant::now();
    let event = super::super::event::active(w);
    let g = &mut w.mguide;
    if g.zone != w.pos_zone {
        g.zone = w.pos_zone;
        g.due = Some(now + SOON);
    }
    if g.in_event && !event {
        g.due = Some(now + Duration::from_millis(600));
    }
    g.in_event = event;
    let periodic = g.asked.is_none_or(|t| now.duration_since(t) >= EVERY);
    let due = g.due.is_some_and(|d| now >= d);
    if (due || periodic) && !event {
        g.due = None;
        g.asked = Some(now);
        ask(w);
    }
}

fn ask(w: &mut World) {
    let mut body = vec![0u8, 0u8];
    body.extend_from_slice(b"\x7fCM|mg");
    body.push(0);
    while body.len() % 4 != 0 {
        body.push(0);
    }
    let _ = w.net.commands.send(super::super::NetCommand::Packet { id: 0x0B5, body });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirmed_steps_are_bounded() {
        assert_eq!(parse_quest("6:46:2"), Some((6, 46, 2)));
        for bad in ["7:45:2", "1:256:3", "1:9:0", "2:4:2:4", "0:4:-1", "4:4:99"] {
            assert_eq!(parse_quest(bad), None);
        }
    }

    #[test]
    fn step_lines_read() {
        let s = parse_step("S|1|10|3|4|147|0|||Bastok 3-1").unwrap();
        assert_eq!(
            (s.log, s.mission, s.step, s.steps, s.zone, s.at, s.number.as_str()),
            (1, 10, 3, 4, 147, None, "Bastok 3-1")
        );
        let s = parse_step("S|1|65535|1|1|236|0|132|-3|Bastok").unwrap();
        assert_eq!(s.at, Some((132.0, -3.0)));
        assert!(parse_step("S|1|2").is_none());
    }

    #[test]
    fn logs_map_both_ways() {
        for s in [0u8, 1, 2, 3, 4, 6] {
            assert_eq!(server_log(client_log(s).unwrap()), Some(s));
        }
        assert_eq!(client_log(6), Some(4));
        assert_eq!(client_log(4), Some(6));
    }

    #[test]
    fn the_missions_log_cursor_switches_the_tracker() {
        let mut g = Guide::default();
        g.steps =
            vec![parse_step("S|1|10|3|4|147|0|||Bastok 3-1").unwrap(), parse_step("S|6|5|1|2|0|0|||CoP 2-2").unwrap()];
        // Opening the log on a current mission doesn't switch.
        assert!(!g.log_cursor((1, 2), Some(1)));
        assert_eq!(g.tracked, None);
        // LB / RB to the CoP log, its current mission under the cursor: the tracker follows it.
        assert!(g.log_cursor((4, 2), Some(6)));
        assert_eq!(g.tracked, Some(6));
        // Staying put, or a row that isn't a current mission, changes nothing.
        assert!(!g.log_cursor((4, 2), Some(6)));
        assert!(!g.log_cursor((4, 5), None));
        assert_eq!(g.tracked, Some(6));
        // A storyline with no step from the server isn't followed.
        assert!(!g.log_cursor((3, 2), Some(3)));
        assert_eq!(g.tracked, Some(6));
    }
}
