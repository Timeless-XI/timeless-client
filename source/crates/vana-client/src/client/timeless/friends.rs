//! Timeless XI: the friends list, built into the game (Menu > Social > Friends, or /friends). Drawn by
//! `client/modern/tlfriends.rs` in every interface.
//!
//! The server's `modules/timeless_friends` keeps the friends (its Lua file lists the lines). We say "still here" with
//! our map square (`-fr hb H-8 <sig>` in the companions module's 0x0B5 packet, never chat) every 10 s while the list
//! shows and every 30 s while it doesn't; it answers with the list, or that nothing changed since `sig`. Its answers
//! are system lines (s2c 0x017 kind 29, which players can't send) starting "FR1|", taken before they reach the log.
//! A server without the module never answers (the "-" keeps its companions module quiet): after two tries we stop
//! until the list is opened again.

use super::super::World;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

/// The answers' s2c 0x017 kind (SYSTEM_3) and start.
pub const KIND: u8 = 29;
pub const MARK: &str = "FR1|";

const OPEN: u64 = 10;
const SHUT: u64 = 30;
const WAIT: u64 = 15;
/// After a zone change, for its map to be known.
const SOON: u64 = 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Friend {
    pub name: String,
    /// 0 offline, 1 online, 2 away.
    pub on: u8,
    /// None: they hide it.
    pub zone: Option<u16>,
    /// The map square's column (1 = A) and row; 0 for none.
    pub square: (u8, u8),
    pub house: bool,
    /// Main job, level, sub job, level.
    pub jobs: [u8; 4],
    /// When they were last on (the server's clock); 0 not known.
    pub seen: u64,
}

impl Friend {
    fn parse(rest: &str) -> Option<Self> {
        let (name, body) = rest.split_once('|')?;
        let v: Vec<i64> = body.split(',').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
        let &[_, on, zone, col, row, house, mj, ml, sj, sl, seen] = v.as_slice() else { return None };
        let b = |x: i64| u8::try_from(x).unwrap_or(0);
        Some(Self {
            name: name.to_string(),
            on: b(on),
            zone: u16::try_from(zone).ok(),
            square: if (1..=26).contains(&col) && row > 0 { (b(col), b(row)) } else { (0, 0) },
            house: house == 1,
            jobs: [b(mj), b(ml), b(sj), b(sl)],
            seen: u64::try_from(seen).unwrap_or(0),
        })
    }

    /// "(H-8)"
    pub fn grid(&self) -> Option<String> {
        (self.square.0 > 0).then(|| format!("({}-{})", (b'A' + self.square.0 - 1) as char, self.square.1))
    }
}

/// The list as the server last gave it.
#[derive(Clone, Debug, Default)]
pub struct List {
    pub now: u64,
    /// 0 online, 1 away, 2 appearing offline.
    pub status: u8,
    pub share: bool,
    pub open: bool,
    pub friends: Vec<Friend>,
    pub requests: Vec<String>,
    pub sent: Vec<String>,
    pub ignored: Vec<String>,
}

/// Saved per character (`timeless-friends-<name>.json` beside config.json).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub open: bool,
    pub folded: bool,
    pub offline_folded: bool,
    /// No lines when friends log in and out.
    pub quiet: bool,
    pub pins: BTreeSet<String>,
    pub notes: BTreeMap<String, String>,
}

/// What a menu's row does.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// A request to the server ("accept Raven").
    Send(String),
    Tell(String),
    Invite(String),
    Pin(String),
    Note(String),
    AskRemove(String),
    Remove(String),
    TypeName,
    Status,
    Ignored,
    Quiet,
    Close,
    Nothing,
}

/// The pop-up open over the list.
#[derive(Clone, Debug)]
pub struct Menu {
    pub at: egui::Pos2,
    pub title: Option<String>,
    pub rows: Vec<(String, Do)>,
}

/// The line being typed: a name to add, or a note on someone.
#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub note_on: Option<String>,
    pub text: String,
    pub focused: bool,
}

#[derive(Default)]
pub struct Friends {
    pub prefs: Prefs,
    prefs_for: String,
    /// None until the server has answered.
    pub list: Option<List>,
    /// The server doesn't answer: it has no friends list.
    pub none: bool,
    pub menu: Option<Menu>,
    pub entry: Option<Entry>,
    /// The typed line has the keyboard.
    pub typing: bool,
    /// Our map square as the HUD shows it ("(H-8)"), kept by the frame (it needs the maps).
    pub grid: String,
    pub grid_at: Option<Instant>,
    sig: u64,
    /// When `list.now` was true.
    at: Option<Instant>,
    coming: Option<List>,
    next: Option<Instant>,
    tries: u8,
    zone: Option<u16>,
    out: Vec<String>,
}

/// What one line of the feed came to.
#[derive(Debug, PartialEq)]
enum Got {
    Nothing,
    Same,
    List(Vec<String>),
    Word(String, String),
}

fn path(name: &str) -> std::path::PathBuf {
    let safe: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    crate::config::config_path().with_file_name(format!("timeless-friends-{safe}.json"))
}

/// "just now", "12 min ago", "3 hours ago", "2 days ago"
pub fn ago(s: u64) -> String {
    let n = |v: u64, word: &str| format!("{v} {word}{} ago", if v == 1 { "" } else { "s" });
    const DAY: u64 = 86400;
    match s {
        0..120 => "just now".into(),
        120..3600 => format!("{} min ago", s / 60),
        3600..DAY => n(s / 3600, "hour"),
        _ if s < 14 * DAY => n(s / DAY, "day"),
        _ if s < 60 * DAY => n(s / (7 * DAY), "week"),
        _ if s < 730 * DAY => n(s / (30 * DAY), "month"),
        _ => n(s / (365 * DAY), "year"),
    }
}

/// A character's name as the server spells it; None when it can't be one.
pub fn clean_name(s: &str) -> Option<String> {
    let s = s.trim();
    if !(3..=15).contains(&s.len()) || !s.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let mut out = s.to_ascii_lowercase();
    out[..1].make_ascii_uppercase();
    Some(out)
}

/// How an action went, for the log.
fn answer(word: &str, name: &str) -> Option<String> {
    Some(match word {
        "sent" => format!("Friend request sent to {name}."),
        "accepted" => format!("You and {name} are now friends."),
        "already" => format!("{name} is already your friend."),
        "waiting" => format!("You already asked {name}. They haven't answered yet."),
        "nobody" => format!("There's no character named {name}."),
        "self" => "That's you!".into(),
        "full" => "Your friends list is full.".into(),
        "closed" => format!("{name} isn't taking friend requests."),
        "gone" => "That isn't there any more.".into(),
        "declined" => format!("You declined {name}'s request."),
        "cancelled" => format!("Request to {name} canceled."),
        "removed" => format!("{name} is no longer on your friends list."),
        "ignored" => format!("{name} can't send you requests any more."),
        "unignored" => format!("{name} can send you requests again."),
        "ignorefull" => "Your ignore list is full.".into(),
        "slow" => "One moment, then try again.".into(),
        _ => return None,
    })
}

/// What changed, for the log: who logged in or out, who accepted, who asks.
fn news(before: Option<&List>, now: &List, quiet: bool) -> Vec<String> {
    let mut out = Vec::new();
    if !quiet {
        match before {
            None => {
                let on: Vec<&str> = now.friends.iter().filter(|f| f.on != 0).map(|f| f.name.as_str()).collect();
                match on.len() {
                    0 => {}
                    1..=5 => out.push(format!("Friends online: {}.", on.join(", "))),
                    n => out.push(format!("{n} friends are online.")),
                }
            }
            Some(b) => {
                for f in &now.friends {
                    match b.friends.iter().find(|w| w.name == f.name) {
                        None if b.sent.contains(&f.name) => {
                            out.push(format!("{} accepted your friend request.", f.name))
                        }
                        Some(w) if w.on == 0 && f.on != 0 => out.push(format!("{} has logged in.", f.name)),
                        Some(w) if w.on != 0 && f.on == 0 => out.push(format!("{} has logged out.", f.name)),
                        _ => {}
                    }
                }
            }
        }
    }
    for n in &now.requests {
        if before.is_none_or(|b| !b.requests.contains(n)) {
            out.push(format!("{n} wants to be your friend. Answer in Menu > Social > Friends."));
        }
    }
    out
}

impl Friends {
    pub fn save(&self) {
        if self.prefs_for.is_empty() {
            return;
        }
        if let Ok(s) = serde_json::to_string_pretty(&self.prefs)
            && let Err(e) = std::fs::write(path(&self.prefs_for), s)
        {
            log::warn!("friends: saving the settings: {e}");
        }
    }

    /// Sends the server `words` ("add Raven").
    pub fn send(&mut self, words: impl Into<String>) {
        self.out.push(words.into());
    }

    /// How long ago a friend was on.
    pub fn seen(&self, f: &Friend) -> String {
        let Some(l) = self.list.as_ref().filter(|_| f.seen > 0) else { return "not seen yet".into() };
        let now = l.now + self.at.map_or(0, |t| t.elapsed().as_secs());
        ago(now.saturating_sub(f.seen))
    }

    /// The friends online, then those off: pinned first, then by name (off: by who was on last).
    pub fn sorted(&self) -> (Vec<Friend>, Vec<Friend>) {
        let Some(l) = &self.list else { return Default::default() };
        let (mut on, mut off): (Vec<Friend>, Vec<Friend>) = l.friends.iter().cloned().partition(|f| f.on != 0);
        let pin = |f: &Friend| !self.prefs.pins.contains(&f.name);
        on.sort_by(|a, b| (pin(a), &a.name).cmp(&(pin(b), &b.name)));
        off.sort_by(|a, b| (pin(a), u64::MAX - a.seen, &a.name).cmp(&(pin(b), u64::MAX - b.seen, &b.name)));
        (on, off)
    }

    /// On the list already, or asked.
    pub fn knows(&self, name: &str) -> bool {
        self.list.as_ref().is_some_and(|l| l.friends.iter().any(|f| f.name == name) || l.sent.iter().any(|n| n == name))
    }

    fn feed(&mut self, line: &str) -> Got {
        let Some(rest) = line.strip_prefix(MARK) else { return Got::Nothing };
        let (kind, rest) = rest.split_once('|').unwrap_or((rest, ""));
        (self.none, self.tries) = (false, 0);
        match kind {
            "B" => {
                let mut l = List { share: true, open: true, ..Default::default() };
                for kv in rest.split(',') {
                    let Some((k, v)) = kv.split_once('=') else { continue };
                    let v: u64 = v.parse().unwrap_or(0);
                    match k {
                        "n" => l.now = v,
                        "s" => l.status = v.min(2) as u8,
                        "l" => l.share = v != 0,
                        "o" => l.open = v != 0,
                        _ => {}
                    }
                }
                self.coming = Some(l);
            }
            "F" => {
                if let (Some(l), Some(f)) = (&mut self.coming, Friend::parse(rest)) {
                    l.friends.push(f);
                }
            }
            "Q" | "O" | "X" => {
                if let (Some(l), Some(n)) = (&mut self.coming, clean_name(rest)) {
                    match kind {
                        "Q" => l.requests.push(n),
                        "O" => l.sent.push(n),
                        _ => l.ignored.push(n),
                    }
                }
            }
            "E" => {
                if let Some(l) = self.coming.take() {
                    let said = news(self.list.as_ref(), &l, self.prefs.quiet);
                    (self.sig, self.at, self.list) = (rest.parse().unwrap_or(0), Some(Instant::now()), Some(l));
                    return Got::List(said);
                }
            }
            "S" => {
                if let (Some(l), Some(Ok(n))) = (&mut self.list, rest.split('|').next().map(str::parse)) {
                    (l.now, self.at) = (n, Some(Instant::now()));
                }
                return Got::Same;
            }
            "M" => {
                let (word, name) = rest.split_once('|').unwrap_or((rest, ""));
                return Got::Word(word.into(), name.into());
            }
            _ => {}
        }
        Got::Nothing
    }

    fn every(&self) -> Duration {
        Duration::from_secs(match () {
            _ if self.list.is_none() => WAIT,
            _ if self.prefs.open => OPEN,
            _ => SHUT,
        })
    }
}

/// A line of the server's feed (s2c 0x017).
pub fn line(w: &mut World, text: &str) {
    let first = w.tl_friends.list.is_none();
    let got = w.tl_friends.feed(text.trim_end());
    let said = match got {
        Got::List(said) => said,
        Got::Word(word, name) => answer(&word, &name).into_iter().collect(),
        Got::Nothing | Got::Same => return,
    };
    if first && w.tl_friends.list.is_some() {
        w.tl_friends.next = Some(Instant::now() + w.tl_friends.every());
    }
    for s in said {
        super::angler::chat_note(w, &s);
    }
}

fn packet(w: &mut World, words: &str) {
    let mut body = vec![0, 0, 0x7f];
    body.extend_from_slice(b"CM|-fr ");
    body.extend(words.bytes().filter(|b| (0x20..0x7f).contains(b)).take(100));
    body.push(0);
    let _ = w.net.commands.send(super::super::net::NetCommand::Packet { id: 0x0b5, body });
}

/// Per frame: the settings, the "still here", what is waiting to go out.
pub fn tick(w: &mut World) {
    if w.name.is_empty() || w.zone.is_none() {
        return;
    }
    let now = Instant::now();
    if w.tl_friends.prefs_for != w.name {
        let f = Friends {
            prefs: std::fs::read_to_string(path(&w.name))
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default(),
            prefs_for: w.name.clone(),
            zone: w.zone,
            next: Some(now + Duration::from_secs(SOON)),
            ..Default::default()
        };
        w.tl_friends = f;
    }
    let f = &mut w.tl_friends;
    if f.zone != w.zone {
        f.zone = w.zone;
        if f.next.is_some() {
            f.next = Some(now + Duration::from_secs(SOON));
        }
    }
    if f.next.is_some_and(|t| now >= t) {
        if f.list.is_none() && f.tries >= 2 {
            (f.none, f.next) = (true, None);
        } else {
            f.tries = f.tries.saturating_add(1);
            f.next = Some(now + f.every());
            let grid = f.grid.trim_matches(['(', ')']);
            let grid = if grid.is_empty() || grid.contains('?') { "-" } else { grid };
            let words = format!("hb {grid} {}", f.sig);
            f.out.push(words);
        }
    }
    for words in std::mem::take(&mut w.tl_friends.out) {
        packet(w, &words);
    }
}

/// Shows the list (asking the server again if it didn't answer before).
pub fn open(w: &mut World) {
    let f = &mut w.tl_friends;
    f.prefs.open = true;
    if f.none || f.next.is_none() {
        (f.none, f.tries) = (false, 0);
    }
    f.next = Some(Instant::now());
    f.save();
}

pub fn close(w: &mut World) {
    let f = &mut w.tl_friends;
    (f.prefs.open, f.menu, f.entry, f.typing) = (false, None, None, false);
    f.save();
}

pub fn toggle(w: &mut World) {
    if w.tl_friends.prefs.open { close(w) } else { open(w) }
}

/// Asks a player to be friends.
pub fn add(w: &mut World, name: &str) {
    match clean_name(name) {
        Some(n) => w.tl_friends.send(format!("add {n}")),
        None => super::angler::chat_note(w, "Type a character's name: 3 to 15 letters."),
    }
}

/// /friends [add | accept | remove <name>]
pub fn command(w: &mut World, args: &[&str]) {
    match args {
        [] => toggle(w),
        [a, name] if a.eq_ignore_ascii_case("add") => add(w, name),
        [a, name] if a.eq_ignore_ascii_case("accept") || a.eq_ignore_ascii_case("remove") => {
            if let Some(n) = clean_name(name) {
                w.tl_friends.send(format!("{} {n}", a.to_ascii_lowercase()));
            }
        }
        _ => super::angler::chat_note(
            w,
            "/friends shows or hides your friends. /friends add <name>, accept <name>, remove <name>.",
        ),
    }
}

/// Players worth offering in Add: the target, then the party (companions aren't players).
fn nearby(w: &World) -> Vec<(String, Do)> {
    let player = |id: u32| {
        w.entities.get(&id).filter(|e| id != w.my_id && (0x400..0x700).contains(&e.index) && !e.name.is_empty())
    };
    let mut out: Vec<(String, Do)> = Vec::new();
    let target = w.target.map(|id| (id, "your target"));
    for (id, note) in target.into_iter().chain(w.party.members().map(|m| (m.id, "party"))) {
        let Some(e) = player(id) else { continue };
        let go = Do::Send(format!("add {}", e.name));
        if clean_name(&e.name).is_some() && !w.tl_friends.knows(&e.name) && !out.iter().any(|o| o.1 == go) {
            out.push((format!("Add {} ({note})", e.name), go));
        }
    }
    out
}

/// The Add button: whoever is near, else straight to typing a name.
pub fn add_menu(w: &mut World, at: egui::Pos2) {
    let mut rows = nearby(w);
    if rows.is_empty() {
        w.tl_friends.entry = Some(Entry::default());
        return;
    }
    rows.push(("Type a name...".into(), Do::TypeName));
    w.tl_friends.menu = Some(Menu { at, title: None, rows });
}

pub fn friend_menu(w: &mut World, name: &str, at: egui::Pos2) {
    let f = &mut w.tl_friends;
    let Some(on) = f.list.as_ref().and_then(|l| l.friends.iter().find(|x| x.name == name)).map(|x| x.on != 0) else {
        return;
    };
    let n = || name.to_string();
    let mut rows = Vec::new();
    if on {
        rows.push(("Send a Tell".into(), Do::Tell(n())));
        rows.push(("Invite to Party".into(), Do::Invite(n())));
    }
    rows.push((if f.prefs.pins.contains(name) { "Unpin" } else { "Pin to the Top" }.into(), Do::Pin(n())));
    rows.push((if f.prefs.notes.contains_key(name) { "Edit Note" } else { "Add a Note" }.into(), Do::Note(n())));
    rows.push(("Remove Friend".into(), Do::AskRemove(n())));
    f.menu = Some(Menu { at, title: Some(n()), rows });
}

pub fn decline_menu(w: &mut World, name: &str, at: egui::Pos2) {
    let rows = vec![
        ("Decline".into(), Do::Send(format!("decline {name}"))),
        ("Decline and Ignore".into(), Do::Send(format!("ignore {name}"))),
    ];
    w.tl_friends.menu = Some(Menu { at, title: Some(name.into()), rows });
}

pub fn sent_menu(w: &mut World, name: &str, at: egui::Pos2) {
    let rows = vec![("Cancel Request".into(), Do::Send(format!("cancel {name}")))];
    w.tl_friends.menu = Some(Menu { at, title: Some(name.into()), rows });
}

pub fn options_menu(w: &mut World, at: egui::Pos2) {
    let f = &mut w.tl_friends;
    let mut rows: Vec<(String, Do)> = Vec::new();
    if let Some(l) = &f.list {
        let s = ["Online", "Away", "Appear Offline"][l.status as usize % 3];
        rows.push((format!("My Status: {s}"), Do::Status));
        let share = if l.share { "Hide My Location" } else { "Show My Location" };
        rows.push((share.into(), Do::Send(format!("set share {}", !l.share as u8))));
        let open = if l.open { "Stop Friend Requests" } else { "Allow Friend Requests" };
        rows.push((open.into(), Do::Send(format!("set open {}", !l.open as u8))));
        let quiet = if f.prefs.quiet { "Turn Log-in Notices On" } else { "Turn Log-in Notices Off" };
        rows.push((quiet.into(), Do::Quiet));
        if !l.ignored.is_empty() {
            rows.push((format!("Ignored Players ({})", l.ignored.len()), Do::Ignored));
        }
    }
    rows.push(("Close".into(), Do::Close));
    f.menu = Some(Menu { at, title: None, rows });
}

/// A menu's row was picked; `at` where the menu was (for one that opens another).
pub fn run(w: &mut World, what: Do, at: egui::Pos2) {
    use super::super::textcmd::{self, Mode};
    let send = |s: &str| Do::Send(s.into());
    let menu = |title: Option<String>, rows| Some(Menu { at, title, rows });
    let f = &mut w.tl_friends;
    match what {
        Do::Send(s) => f.send(s),
        Do::Tell(n) => {
            (w.chat_input, w.chat_caret, w.chat_anchor) = (format!("/tell {n} "), None, None);
            w.typing = true;
        }
        Do::Invite(n) => textcmd::run(w, &format!("/pcmd add {n}"), Mode::Internal),
        Do::Pin(n) => {
            if !f.prefs.pins.remove(&n) {
                f.prefs.pins.insert(n);
            }
            f.save();
        }
        Do::Note(n) => {
            let text = f.prefs.notes.get(&n).cloned().unwrap_or_default();
            f.entry = Some(Entry { note_on: Some(n), text, focused: false });
        }
        Do::AskRemove(n) => {
            let rows = vec![("Remove".into(), Do::Remove(n.clone())), ("Keep".into(), Do::Nothing)];
            f.menu = menu(Some(format!("Remove {n}?")), rows);
        }
        Do::Remove(n) => {
            f.prefs.pins.remove(&n);
            f.prefs.notes.remove(&n);
            f.save();
            f.send(format!("remove {n}"));
        }
        Do::TypeName => f.entry = Some(Entry::default()),
        Do::Status => {
            let rows = vec![
                ("Online".into(), send("set status 0")),
                ("Away".into(), send("set status 1")),
                ("Appear Offline".into(), send("set status 2")),
            ];
            f.menu = menu(Some("My Status".into()), rows);
        }
        Do::Ignored => {
            let names = f.list.as_ref().map(|l| l.ignored.clone()).unwrap_or_default();
            let rows =
                names.iter().map(|n| (format!("Stop Ignoring {n}"), Do::Send(format!("unignore {n}")))).collect();
            f.menu = menu(None, rows);
        }
        Do::Quiet => {
            f.prefs.quiet = !f.prefs.quiet;
            f.save();
        }
        Do::Close => close(w),
        Do::Nothing => {}
    }
}

/// The typed line was entered.
pub fn submit(w: &mut World) {
    let Some(e) = w.tl_friends.entry.take() else { return };
    w.tl_friends.typing = false;
    let text = e.text.trim().to_string();
    match e.note_on {
        None if text.is_empty() => {}
        None => add(w, &text),
        Some(n) => {
            let f = &mut w.tl_friends;
            if text.is_empty() {
                f.prefs.notes.remove(&n);
            } else {
                f.prefs.notes.insert(n, text);
            }
            f.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(f: &mut Friends, lines: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        for l in lines {
            match f.feed(l) {
                Got::List(s) => out.extend(s),
                Got::Word(a, b) => out.extend(answer(&a, &b)),
                _ => {}
            }
        }
        out
    }

    const B: &str = "FR1|B|n=1800000000,s=1,l=0,o=1,m=50";
    const CYNIX: &str = "FR1|F|Cynix|3,1,103,7,9,0,1,75,13,37,0";
    const CYNIX_OFF: &str = "FR1|F|Cynix|3,0,-1,0,0,0,0,0,0,0,1799989200";

    #[test]
    fn reads_a_list() {
        let mut f = Friends::default();
        let said = feed(&mut f, &[B, CYNIX, "FR1|F|bad|1,2", "FR1|Q|Mogwin", "FR1|O|Zeid", "FR1|X|Rude", "FR1|E|77"]);
        assert_eq!(said[0], "Friends online: Cynix.");
        assert!(said[1].starts_with("Mogwin wants"));
        let l = f.list.as_ref().unwrap();
        assert_eq!((l.status, l.share, l.open, f.sig), (1, false, true, 77));
        assert_eq!(l.friends.len(), 1);
        let c = &l.friends[0];
        assert_eq!((c.zone, c.grid().as_deref(), c.jobs), (Some(103), Some("(G-9)"), [1, 75, 13, 37]));
        assert!(f.knows("Zeid") && f.knows("Cynix") && !f.knows("Mogwin"));
        assert_eq!(f.feed("FR1|S|1800000060|77"), Got::Same);
        assert_eq!(f.list.as_ref().unwrap().now, 1800000060);
        assert_eq!(f.feed("hello"), Got::Nothing);
    }

    #[test]
    fn tells_what_changed() {
        let mut f = Friends::default();
        feed(&mut f, &[B, CYNIX, "FR1|O|Zeid", "FR1|E|1"]);
        assert_eq!(feed(&mut f, &[B, CYNIX_OFF, "FR1|O|Zeid", "FR1|E|2"]), ["Cynix has logged out."]);
        assert_eq!(f.seen(&f.list.as_ref().unwrap().friends[0].clone()), "3 hours ago");
        let zeid = "FR1|F|Zeid|9,2,-1,0,0,0,8,75,0,0,0";
        assert_eq!(
            feed(&mut f, &[B, CYNIX, zeid, "FR1|E|3"]),
            ["Cynix has logged in.", "Zeid accepted your friend request."]
        );
        f.prefs.quiet = true;
        assert!(feed(&mut f, &[B, CYNIX_OFF, zeid, "FR1|E|4"]).is_empty());
        assert_eq!(feed(&mut f, &["FR1|M|sent|Pal"]), ["Friend request sent to Pal."]);
    }

    #[test]
    fn sorts_and_names() {
        let mut f = Friends::default();
        let off = |n: &str, t: u64| format!("FR1|F|{n}|1,0,-1,0,0,0,0,0,0,0,{t}");
        feed(&mut f, &[B, &off("Aaa", 5), &off("Bbb", 9), &off("Ccc", 1), CYNIX, "FR1|E|1"]);
        f.prefs.pins.insert("Ccc".into());
        let (on, o) = f.sorted();
        assert_eq!(on.len(), 1);
        assert_eq!(o.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Ccc", "Bbb", "Aaa"]);
        assert_eq!(clean_name(" raVEN ").as_deref(), Some("Raven"));
        assert!(clean_name("ab").is_none() && clean_name("two words").is_none() && clean_name("é'abc").is_none());
        assert_eq!((ago(5), ago(3600), ago(9 * 86400)), ("just now".into(), "1 hour ago".into(), "9 days ago".into()));
    }
}
