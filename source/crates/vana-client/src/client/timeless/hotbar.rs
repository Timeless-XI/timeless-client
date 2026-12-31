//! Timeless XI: the Timeless interface's hotbars. Three bars of twelve slots on 1..0 - =, Ctrl + them and Alt + them
//! (36 slots); each slot holds a spell, an ability, a weapon skill, an item or a command line. The number row only
//! types into the chat line once it is open: closed, the keys are the hotbar's (and Ctrl / Alt no longer run the
//! game's macro palette). Saved per character beside the client's config.json. Drawn by modern/tlbar.rs.

use super::super::lua::actions::{Action, apply};
use super::super::{World, event, magic, textcmd};
use crate::inventory::ItemInfo;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Instant;

pub const BARS: usize = 3;
pub const SLOTS: usize = 12;

/// The slot keys in order, as egui names them.
pub const KEYS: [egui::Key; SLOTS] = [
    egui::Key::Num1,
    egui::Key::Num2,
    egui::Key::Num3,
    egui::Key::Num4,
    egui::Key::Num5,
    egui::Key::Num6,
    egui::Key::Num7,
    egui::Key::Num8,
    egui::Key::Num9,
    egui::Key::Num0,
    egui::Key::Minus,
    egui::Key::Equals,
];
const KEY_TEXT: [&str; SLOTS] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="];
/// The strip uses the current key set, independent of the row's original name.
pub const ROW_KEYS: [&str;7] = ["1","Ctrl","Alt","Shift","F","C+F","Click"];
pub const BAR_NAMES: [&str; BARS] = ["Bar 1", "Ctrl", "Alt"];

/// What a slot runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Slot {
    /// A spell by id. `to`: the slot's own target (a tag: <t>, <me>, <st>, <p1> ...), else the action's default.
    Spell {
        id: u16,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
    },
    /// A job ability, pet command or weapon skill by its name-table id (weapon skills 0..0x1ff, job abilities 0x200..).
    Ability {
        id: u16,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
    },
    /// An item by id: used on ourselves (or the slot's target), as /item would.
    Item {
        id: u16,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
    },
    /// A command line, run as if typed in the chat line.
    Command { line: String },
    /// Engage the target, or disengage while engaged: one click into a fight.
    Attack,
    /// A Misc Book action (timeless/book.rs MISC) by its key: Wide Scan, Map, Region Info ...
    Misc { key: String },
    /// A gear set saved from what we wore: (equipment slot 0..15, item id) per piece, put on as /equip would.
    Gear { name: String, pieces: Vec<(u8, u16)> },
    /// Timeless XI: a macro the player wrote (the Actions window's Macros book): up to six lines run one after another
    /// as the game's macros run (/wait n, <wait n>, // notes), with a painted icon of their choice.
    Macro {
        name: String,
        lines: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
    },
}

/// Timeless XI: a macro kept in the character's macro list (the Macros book), from which it goes onto slots.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MacroDef {
    pub name: String,
    pub lines: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// A macro's limits, as the game's own: a name of 16 characters, six lines of 60.
pub const MACRO_NAME: usize = 16;
pub const MACRO_LINES: usize = 6;
pub const MACRO_LINE: usize = 60;
/// The icon a macro gets until one is picked.
pub const MACRO_ICON: &str = "misc_quests";

impl MacroDef {
    pub fn slot(&self) -> Slot {
        Slot::Macro { name: self.name.clone(), lines: self.lines.clone(), icon: self.icon.clone() }
    }

    /// Trimmed to the limits: name and lines cut, empty lines after the last one dropped.
    pub fn tidy(mut self) -> Self {
        self.name = self.name.trim().chars().take(MACRO_NAME).collect();
        self.lines =
            self.lines.iter().take(MACRO_LINES).map(|l| l.trim_end().chars().take(MACRO_LINE).collect()).collect();
        while self.lines.last().is_some_and(|l: &String| l.trim().is_empty()) {
            self.lines.pop();
        }
        self
    }
}

/// The macro being written or changed in the Macros book: the name it had (none: a new one) and its text so far.
#[derive(Clone, Debug, Default)]
pub struct MacroEdit {
    pub was: Option<String>,
    pub def: MacroDef,
    pub note: Option<String>,
}

/// Timeless XI: the controller's own slots (the cross hotbar, owner 2026-12-11), per main job: 4 sets of 16 (LT's 8
/// then RT's 8) and 16 expanded slots (LT then RT's 8, then RT then LT's 8), apart from the keyboard bars.
pub const PAD_SETS: usize = 4;
pub const PAD_SLOTS: usize = 16;
/// The cross hotbar's views: 0 LT, 1 RT, 2 LT then RT, 3 RT then LT.
pub const PAD_VIEWS: usize = 4;
/// A cross slot as `press` knows it: bar PAD_BAR + view, slot 0..8.
pub const PAD_BAR: usize = 10;
/// How long between two presses of a trigger counts as a double tap (the expanded bars' double-tap mode).
const DOUBLE_TAP: f32 = 0.35;
/// The View (Back / Select) button's pad slot: held with a cross button, that slot's picker opens.
pub const PAD_BACK: u8 = 16;

/// A job's controller slots.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PadJob {
    #[serde(default)]
    pub sets: Vec<Vec<Option<Slot>>>,
    #[serde(default)]
    pub ex: Vec<Option<Slot>>,
    /// The set shown now.
    #[serde(default)]
    pub set: usize,
}

impl PadJob {
    /// Every set and the expanded slots at their full length (a short or missing row from the file is padded).
    pub fn tidy(mut self) -> Self {
        self.sets.resize(PAD_SETS, Vec::new());
        for row in &mut self.sets {
            row.resize(PAD_SLOTS, None);
        }
        self.ex.resize(PAD_SLOTS, None);
        self.set = self.set.min(PAD_SETS - 1);
        self
    }

    /// A job's first controller slots, from its keyboard bars: LT gets the Ctrl bar's first eight, RT the Alt bar's.
    pub fn from_bars(bars: &Bars) -> Self {
        let mut j = PadJob::default().tidy();
        for k in 0..8 {
            j.sets[0][k] = bars[1][k].clone();
            j.sets[0][8 + k] = bars[2][k].clone();
        }
        j
    }

    fn index(&self, view: usize, k: usize) -> (bool, usize, usize) {
        let k = k.min(7);
        match view {
            0 => (false, self.set, k),
            1 => (false, self.set, 8 + k),
            2 => (true, 0, k),
            _ => (true, 0, 8 + k),
        }
    }

    /// A view's slot k (0..8: d-pad up, right, down, left, then Y, B, A, X).
    pub fn get(&self, view: usize, k: usize) -> Option<&Slot> {
        match self.index(view, k) {
            (false, set, i) => self.sets.get(set)?.get(i)?.as_ref(),
            (true, _, i) => self.ex.get(i)?.as_ref(),
        }
    }

    pub fn put(&mut self, view: usize, k: usize, s: Option<Slot>) {
        let at = match self.index(view, k) {
            (false, set, i) => self.sets.get_mut(set).and_then(|r| r.get_mut(i)),
            (true, _, i) => self.ex.get_mut(i),
        };
        if let Some(at) = at {
            *at = s;
        }
    }
}

/// The controller's slot picker (View + a cross button): the slot, the tab and the row under the cursor.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadPick {
    pub view: usize,
    pub k: usize,
    pub tab: usize,
    pub row: usize,
}

/// Each bar's pages (Shift + 1..3 for bar 1, Shift + the wheel over any bar).
pub const PAGES: usize = 3;
/// Rows as kept: every bar's pages (row = bar * PAGES + page).
const ROWS: usize = BARS * PAGES;
type Rows = [[Option<Slot>; SLOTS]; ROWS];
/// The bars shown now: each bar's page.
type Bars = [[Option<Slot>; SLOTS]; BARS];

fn to_rows(b: &Rows) -> Vec<Vec<Option<Slot>>> {
    b.iter().map(|r| r.to_vec()).collect()
}

/// Rows from the file; before version 4 (no pages) row b is bar b's first page.
fn from_rows(rows: Vec<Vec<Option<Slot>>>, version: u32) -> Rows {
    let mut out: Rows = Default::default();
    for (b, row) in rows.into_iter().enumerate() {
        let at = if version < 4 { b * PAGES } else { b };
        if at >= ROWS {
            break;
        }
        for (k, s) in row.into_iter().take(SLOTS).enumerate() {
            out[at][k] = s;
        }
    }
    out
}

/// How a bar looks: its columns (12, 6, 4 or 3: 12x1, 6x2, 4x3, 3x4) and when it shows (0 always, 1 only while
/// fighting, 2 hidden).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BarLook {
    /// Protect slot assignments on every page of this row.
    #[serde(default)]
    pub protected: bool,
    pub cols: u8,
    pub show: u8,
    /// The bar's keys (KEY_SETS index); none: the bar's own default (bar 1 the number row, Ctrl, Alt).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<u8>,
}

impl Default for BarLook {
    fn default() -> Self {
        BarLook { protected: false, cols: 12, show: 0, keys: None }
    }
}

/// The key sets a bar can take: its name, the slot hint's prefix, the whole key's prefix. F keys name F1..F12.
pub const KEY_SETS: [(&str, &str, &str); 7] = [
    ("1 - =", "", ""),
    ("Ctrl + 1 - =", "C", "Ctrl+"),
    ("Alt + 1 - =", "A", "Alt+"),
    ("Shift + 1 - =", "S", "Shift+"),
    ("F1 - F12", "", ""),
    ("Ctrl + F1 - F12", "C", "Ctrl+"),
    ("None (click only)", "", ""),
];
/// KEY_SETS' click-only set.
pub const NO_KEYS: u8 = 6;

/// F1..F12, as egui names them.
const FKEYS: [egui::Key; SLOTS] = [
    egui::Key::F1,
    egui::Key::F2,
    egui::Key::F3,
    egui::Key::F4,
    egui::Key::F5,
    egui::Key::F6,
    egui::Key::F7,
    egui::Key::F8,
    egui::Key::F9,
    egui::Key::F10,
    egui::Key::F11,
    egui::Key::F12,
];

fn one() -> f32 {
    1.0
}

/// The save file. Version 2: each bar shared by every job or kept per main job (by job id, "1" = WAR).
/// Version 1 (one set of bars) loads as the shared bars.
#[derive(Default, Serialize, Deserialize)]
struct SaveFile {
    #[serde(default)]
    actions_to_pad: bool,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    presets: std::collections::BTreeMap<String, Shared>,
    version: u32,
    #[serde(default)]
    shared_on: Vec<bool>,
    /// Version 2: the shared bars; version 1: the only bars.
    #[serde(default)]
    bars: Vec<Vec<Option<Slot>>>,
    #[serde(default)]
    jobs: std::collections::BTreeMap<String, Vec<Vec<Option<Slot>>>>,
    /// Version 3: the bars locked (nothing added, moved or cleared; the bars stay where they are).
    #[serde(default)]
    locked: bool,
    /// Version 4: rows are bar * 3 + page; each bar's page now, its look; the bars' size, opacity, fading.
    #[serde(default)]
    page: Vec<usize>,
    #[serde(default)]
    looks: Vec<BarLook>,
    #[serde(default = "one")]
    scale: f32,
    #[serde(default = "one")]
    opacity: f32,
    #[serde(default)]
    fade: bool,
    /// Two-hours need a second press; the controller's cross hotbar; mouse-over casting on the party list.
    #[serde(default = "yes")]
    confirm_sp: bool,
    #[serde(default = "yes")]
    cross: bool,
    #[serde(default = "yes")]
    mouseover: bool,
    /// Timeless XI: the macros the player wrote (the Macros book).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    macros: Vec<MacroDef>,
    /// Timeless XI: the controller's slots, per main job (PadJob).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pad: std::collections::BTreeMap<String, PadJob>,
}

fn yes() -> bool {
    true
}

/// The picker's tabs.
pub const TABS: [&str; 7] = ["Magic", "Abilities", "Weapon Skills", "Items", "Commands", "Suggested", "Macros"];

const ARTISAN_LINKS: [(&str, &str); 2] = [
    ("//artisan storage", "Artisan Storage"),
    ("//artisan recipes", "Artisan Recipes"),
];

const COMPANION_LINKS: [(&str,&str); 11] = [
    ("//cmgr kept","Companion Tactics"), ("//cmgr party","Party orders"),
    ("//cmgr watch","Tactical view"), ("//cmgr holdtp","Hold TP"),
    ("//cmgr usetp","Release TP"), ("//cmgr savemp","Conserve MP"),
    ("//cmgr freemp","Release MP"), ("//cmgr hold","Hold attackers"),
    ("//cmgr go","Resume"), ("//cmgr heal","Cure me"), ("//cmgr run","Disengage"),
];

pub fn artisan_label(line: &str) -> Option<&'static str> {
    ARTISAN_LINKS.iter().chain(COMPANION_LINKS.iter()).find_map(|&(cmd, label)| (line == cmd).then_some(label))
}

/// The bars' state: every job's slots and the shared ones, the bars shown now (`bars`, for the main job), and what
/// the drawing needs between frames.
#[derive(Default)]
pub struct Hotbar {
    owner: String,
    presets: std::collections::BTreeMap<String, Shared>,
    pub library: library::Library,
    pub preset_book: Option<library::Library>,
    pub actions_to_pad: bool,
    pub assigning: Option<(Slot,usize)>,
    undo_slots: Option<(Box<Bars>,Box<Bars>)>,
    pub(in crate::client) pad_guard: Option<(Instant,usize,usize,Option<Slot>,Option<Slot>)>,
    read_only: bool,
    pub recovery_note: Option<&'static str>,
    unsaved: std::sync::atomic::AtomicBool,
    /// The main job the shown bars are for (0 before the stats come).
    pub job: u8,
    /// Each bar is the same on every job (true) or kept per main job (false, as FFXIV's default).
    pub shared_on: [bool; BARS],
    shared: Rows,
    jobs: std::collections::BTreeMap<u8, Rows>,
    /// Each bar's page shown.
    pub page: [usize; BARS],
    /// Each bar's look; the bars' size (0.75..1.5), opacity (0.3..1), and fading while not fighting.
    pub looks: [BarLook; BARS],
    pub scale: f32,
    pub opacity: f32,
    pub fade: bool,
    /// Two-hours need a second press (`armed`: the slot pressed once, and when); the controller's cross hotbar (`cross_set`:
    /// the trigger held, 0 LT / 1 RT; `cross_prev` last frame's pad word); mouse-over casting (`party_hover`: the party
    /// window slot under the pointer).
    pub confirm_sp: bool,
    armed: Option<PendingPress>,
    pub cross: bool,
    pub cross_set: Option<usize>,
    pub cross_prev: u64,
    pub mouseover: bool,
    pub party_hover: Option<usize>,

    /// The layout window's import field and its last message, the backups list open, the clear button armed.
    pub import_text: Option<String>,
    pub note: Option<String>,
    copy_guard: Option<(Instant, u8, PadJob, PadJob)>,
    /// The layout window (the strip's gear), while open, and when it was opened or touched.
    pub layout: bool,
    pub layout_at: Option<Instant>,
    /// The bars shown now: each the shared one or this job's.
    pub bars: Bars,
    /// When each slot was last pressed (the press's shadow).
    pub pressed: [[Option<Instant>; SLOTS]; BARS],
    /// Whether each slot's recast ran last frame, and when it last came back (the ready flash).
    pub recasting: [[bool; SLOTS]; BARS],
    pub ready_at: [[Option<Instant>; SLOTS]; BARS],
    /// The slot whose picker is open, and its tab.
    pub picking: Option<(usize, usize)>,
    pub tab: usize,
    /// A slot being dragged.
    pub drag: Option<(usize, usize)>,
    /// Something carried from the Actions window or the Items list, put on the slot it is let go over.
    pub carry: Option<Slot>,
    /// The Actions window, while open.
    pub book: Option<super::book::BookState>,
    /// Locked (the padlock left of Actions): no slot added, moved or cleared, the bars not dragged.
    pub locked: bool,
    /// Escape's order: when the Actions window, the picker and the game's windows were last opened or touched
    /// (modern/tlbar.rs keeps them), so Escape closes the newest first.
    pub book_at: Option<Instant>,
    pub picker_at: Option<Instant>,
    pub game_at: Option<Instant>,
    /// The game window that had the keys last frame.
    pub game_seen: Option<&'static str>,
    /// A Misc Book menu action's window: the key, the window it opened (once seen) and when it was asked for, so a
    /// second press closes it.
    pub misc_open: Option<(String, Option<&'static str>, Instant)>,
    /// Escapes still to send the game (a Misc window closing through its windows), one a frame; the one being sent
    /// passes our own Escape handling.
    pub esc_left: u8,
    /// The window those Escapes are for (they stop once another window has the keys; the main menu it returns to
    /// closes too).
    pub esc_target: Option<&'static str>,
    pub esc_now: bool,
    pub esc_for_game: bool,
    /// Wide Scan pressed: scan and show its window, or fold it when its list is up (modern/tlbar.rs).
    pub scan_press: bool,
    /// The save file predates the bars' default places (beside the chat window, bar 1 at the bottom): forget the
    /// bars' saved places once.
    pub reset_place: bool,
    /// The bar panel being dragged last frame (its snap is worked out when it is let go).
    pub moving: Option<String>,
    /// A slot pressed while we were busy (casting, using an item, just after an action): run once we can act.
    pub queued: Option<PendingPress>,
    /// Our own cast or item use under way (its 0x028 start seen), and when we may act again after an action.
    pub busy: Option<Instant>,
    pub lock_until: Option<Instant>,
    /// Slots cleared by dropping them off the bars: where and when (the puff).
    pub puffs: Vec<(egui::Pos2, Instant)>,
    /// The drag copies (Shift held when it started) instead of moving.
    pub drag_copy: bool,
    /// The right-click menu: its slot and where it opened, when, and the command line being edited in it.
    pub menu: Option<(usize, usize, egui::Pos2)>,
    pub menu_at: Option<Instant>,
    pub menu_edit: Option<String>,
    /// The menu's open list: 0 none, 1 the targets, 2 the jobs to copy to.
    pub menu_sub: u8,
    /// What the menu's line is: 0 a command, 1 a new gear set's name, 2 a set's new name.
    pub menu_mode: u8,
    /// Timeless XI: the macros the player wrote, and the one open in the Macros book's editor.
    pub macros: Vec<MacroDef>,
    pub macro_edit: Option<MacroEdit>,
    /// Timeless XI: the controller's slots per main job; the trigger pressed first (0 LT, 1 RT) and each trigger's
    /// last press (the double tap), the double-tapped trigger while held; when each cross slot was last pressed (its
    /// shadow); the slot picker; a short note over the cross bar (the set changed) and when.
    pub pad: std::collections::BTreeMap<u8, PadJob>,
    pub cross_first: Option<usize>,
    pub cross_tap: [Option<Instant>; 2],
    pub cross_dbl: Option<usize>,
    pub pad_pressed: [[Option<Instant>; 8]; PAD_VIEWS],
    pub pad_pick: Option<PadPick>,
    pub pad_note: Option<(String, Instant)>,
    /// The pad buttons the bar (or its picker, or the first-time tour) took last frame and that are still held: they
    /// stay its until let go, so the game never reads them as a fresh press (a trigger let go before A would confirm).
    pub cross_mute: u64,
}

/// A character's name as it goes in file names.
fn safe(name: &str) -> String {
    name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect()
}

/// The save file of a character.
fn path(name: &str) -> PathBuf {
    crate::config::config_path().with_file_name(format!("timeless-hotbar-{}.json", safe(name)))
}

/// Seconds since 1970.
fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// How many backups each character keeps.
const BACKUPS: usize = 5;

/// A character's backups (`timeless-hotbar-<name>.bak-<seconds>.json` beside the save file), newest first.
pub fn backups(name: &str) -> Vec<(PathBuf, u64)> {
    let dir = crate::config::config_path().with_file_name("");
    let prefix = format!("timeless-hotbar-{}.bak-", safe(name));
    let Ok(rd) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut out: Vec<(PathBuf, u64)> = rd
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            let secs = n.strip_prefix(&prefix)?.strip_suffix(".json")?.parse().ok()?;
            Some((e.path(), secs))
        })
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

/// The export code's prefix.
const CODE: &str = "TLXI1.";

/// URL-safe base64 without padding (the export codes).
fn b64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(data.len() * 4 / 3 + 3);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..=c.len() {
            out.push(A[(n >> (18 - 6 * k) & 63) as usize] as char);
        }
    }
    out
}

fn unb64(text: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return None,
        } as u32)
    };
    let bytes: Vec<u8> = text.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=').collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for c in bytes.chunks(4) {
        if c.len() == 1 {
            return None;
        }
        let mut n = 0u32;
        for (k, &b) in c.iter().enumerate() {
            n |= val(b)? << (18 - 6 * k);
        }
        for k in 0..c.len() - 1 {
            out.push((n >> (16 - 8 * k)) as u8);
        }
    }
    Some(out)
}

pub mod library;
#[derive(Clone, Serialize, Deserialize)]
pub struct Shared {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pad: Option<PadJob>,
    #[serde(default)]
    pages: [usize; BARS],
    v: u32,
    rows: Vec<Vec<Option<Slot>>>,
}

impl Hotbar {
    /// Loads the character's bars the first time they are needed (and again after a character change).
    pub fn sync(&mut self, name: &str) {
        if name.is_empty() || self.owner == name {
            return;
        }
        *self = Hotbar {
            owner: name.to_string(),
            scale: 1.0,
            opacity: 1.0,
            confirm_sp: true,
            cross: true,
            mouseover: true,
            ..Default::default()
        };
        let p = path(name);
        self.read_layout(&p, || backups(name));
    }

    fn read_layout(&mut self, p: &std::path::Path, history: impl FnOnce() -> Vec<(PathBuf, u64)>) {
        let bytes = match std::fs::read(p) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(_) => {
                self.protect_layout("Cannot read your hotbars. Check file access and restart. Saving paused.");
                return;
            }
        };
        match serde_json::from_slice::<SaveFile>(&bytes) {
            Ok(f) if (1..=5).contains(&f.version) => {
                self.load(f);
                if history().first().is_none_or(|b| now_secs().saturating_sub(b.1) > 6 * 3600) {
                    self.backup();
                }
            }
            Ok(_) => self.protect_layout("Unsupported hotbar version. Update the client. Saving paused."),
            Err(_) => {
                // Keep the damaged original until we have a readable snapshot and a verified copy.
                let Some(f) = history().into_iter().find_map(|(file, _)| {
                    let f = serde_json::from_slice::<SaveFile>(&std::fs::read(file).ok()?).ok()?;
                    (1..=5).contains(&f.version).then_some(f)
                }) else {
                    self.protect_layout("No readable hotbar backup. Your original file is safe. Saving paused.");
                    return;
                };
                use std::io::Write;
                let copy = p.with_extension(format!("json.bad-{}", now_secs()));
                let saved = std::fs::OpenOptions::new().create_new(true).write(true).open(&copy)
                    .and_then(|mut out| { out.write_all(&bytes)?; out.sync_all() });
                self.load(f);
                if saved.is_err() || std::fs::read(&copy).ok().as_ref() != Some(&bytes) {
                    self.protect_layout("Using a backup. Could not preserve the damaged file. Saving paused.");
                    return;
                }
                self.recovery_note = Some("Recovered the latest readable backup. Check shortcuts before combat.");
                if !self.write_layout(p) {
                    self.unsaved.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
        }
    }

    pub fn layout_read_only(&self) -> bool { self.read_only }

    fn protect_layout(&mut self, reason: &'static str) {
        self.read_only = true;
        self.recovery_note = Some(reason);
        self.unsaved.store(true, std::sync::atomic::Ordering::Relaxed);
        log::warn!("{reason}");
    }

    fn load(&mut self, f: SaveFile) {
        self.cancel_pending();
        self.assigning = None;
        self.actions_to_pad = f.actions_to_pad;
        self.presets = f.presets;
        self.locked = f.locked;
        // Version 5 stacks the bars the other way (bar 1 at the bottom): the old places go once.
        self.reset_place = f.version < 5;
        self.shared = from_rows(f.bars, f.version);
        for (b, n) in f.page.into_iter().take(BARS).enumerate() {
            self.page[b] = n.min(PAGES - 1);
        }
        for (b, l) in f.looks.into_iter().take(BARS).enumerate() {
            let cols = if [12, 6, 4, 3].contains(&l.cols) { l.cols } else { 12 };
            let keys = l.keys.filter(|&k| (k as usize) < KEY_SETS.len());
            self.looks[b] = BarLook { protected: l.protected, cols, show: l.show.min(2), keys };
        }
        self.confirm_sp = f.confirm_sp;
        self.cross = f.cross;
        self.mouseover = f.mouseover;
        self.scale = f.scale.clamp(0.75, 1.5);
        self.opacity = f.opacity.clamp(0.3, 1.0);
        self.fade = f.fade;
        self.macros = f.macros;
        self.pad = f.pad.into_iter().filter_map(|(k, v)| Some((k.parse().ok()?, v.tidy()))).collect();
        let version = f.version;
        if f.version < 2 {
            self.shared_on = [true; BARS];
        } else {
            for (b, on) in f.shared_on.into_iter().take(BARS).enumerate() {
                self.shared_on[b] = on;
            }
        }
        self.jobs = f.jobs.into_iter().filter_map(|(k, v)| Some((k.parse().ok()?, from_rows(v, version)))).collect();
        self.refresh();
    }

    fn file(&self) -> SaveFile {
        SaveFile {
            locked: self.locked,
            version: 5,
            presets: self.presets.clone(),
            actions_to_pad: self.actions_to_pad,
            page: self.page.to_vec(),
            looks: self.looks.to_vec(),
            scale: self.scale,
            opacity: self.opacity,
            fade: self.fade,
            confirm_sp: self.confirm_sp,
            cross: self.cross,
            mouseover: self.mouseover,
            shared_on: self.shared_on.to_vec(),
            bars: to_rows(&self.shared),
            jobs: self.jobs.iter().map(|(j, b)| (j.to_string(), to_rows(b))).collect(),
            macros: self.macros.clone(),
            pad: self.pad.iter().map(|(j, p)| (j.to_string(), p.clone())).collect(),
        }
    }

    pub fn back_from_presets(&mut self)->bool {
        let Some(l)=self.preset_book.as_mut() else{return false};
        l.confirm=None;
        if l.preview.take().is_none(){self.preset_book=None;}
        true
    }

    pub fn select_pad_set(&mut self,set:usize){
        if set>=PAD_SETS || self.job==0 {return}
        self.cancel_pending();
        self.pad_job().set=set;
        self.pad_pressed=Default::default();
        self.save();
    }

    pub fn pad_job(&mut self) -> &mut PadJob {
        self.pad.entry(self.job).or_insert_with(|| PadJob::from_bars(&self.bars))
    }

    fn cancel_bar(&mut self, bar: usize, slot: Option<usize>) {
        let matches = |p: &PendingPress| p.bar == bar && slot.is_none_or(|k| p.slot == k);
        if self.queued.as_ref().is_some_and(matches) { self.queued = None; }
        if self.armed.as_ref().is_some_and(matches) { self.armed = None; }
    }

    fn cancel_pending(&mut self) {
        self.copy_guard = None;
        self.undo_slots = None;
        self.pad_guard = None;
        self.queued = None;
        self.armed = None;
    }

    fn layer(&self, bar: usize) -> Option<usize> {
        if bar >= PAD_BAR {
            self.pad.get(&self.job).map(|j| j.set)
        } else {
            self.page.get(bar).copied()
        }
    }

    pub fn copy_preview(&self) -> (usize, usize, usize) {
        let pad = self.pad.get(&self.job);
        let mut empty = 0;
        let mut conflicts = 0;
        for i in 0..16 {
            if let Some(src) = &self.bars[1 + i / 8][i % 8] {
                match pad.and_then(|p| p.get(i / 8, i % 8)) {
                    None => empty += 1,
                    Some(dst) if dst != src => conflicts += 1,
                    _ => {}
                }
            }
        }
        (pad.map_or(0, |p| p.set), empty, conflicts)
    }

    pub fn replacing_pad(&self) -> bool {
        self.copy_guard.as_ref().is_some_and(|(at, job, old, src)| {
            at.elapsed().as_secs() < 6 && self.job == *job && !self.locked
                && self.pad.get(job) == Some(old) && *src == PadJob::from_bars(&self.bars)
        })
    }

    /// Only populated source slots go to the current set. Expanded triggers stay intact.
    pub fn pad_from_keyboard(&mut self, replace: bool) -> usize {
        if self.locked || self.job == 0 {
            return 0;
        }
        let (_, empty, conflicts) = self.copy_preview();
        let count = empty + if replace { conflicts } else { 0 };
        if count == 0 {
            return 0;
        }
        if replace && conflicts > 0 && !self.replacing_pad() {
            self.copy_guard = self.pad.get(&self.job).map(|j| {
                (Instant::now(), self.job, j.clone(), PadJob::from_bars(&self.bars))
            });
            return 0;
        }
        if !self.backup() {
            self.note = Some("Backup failed. Controller unchanged.".into());
            return 0;
        }
        let before = self.file();
        self.cancel_pending();
        let pad = self.pad.entry(self.job).or_insert_with(|| PadJob::default().tidy());
        for i in 0..16 {
            let dst = &mut pad.sets[pad.set][i];
            if (replace || dst.is_none()) && let Some(src) = &self.bars[1 + i / 8][i % 8] {
                *dst = Some(src.clone());
            }
        }
        if self.commit_layout(before).is_err() {
            self.note = Some("Save failed. Controller unchanged.".into());
            return 0;
        }
        count
    }

    /// Timeless XI: keeps a macro written in the Macros book (replacing the one called `was`, or one of the same name)
    /// and updates every slot holding it, on every job's bars and page. Refused (with why): no name, no lines, or the
    /// name of another macro (a new one may not take an old one's name).
    pub fn save_macro(&mut self, was: Option<&str>, def: MacroDef) -> Result<(), &'static str> {
        let def = def.tidy();
        if def.name.is_empty() {
            return Err("Give the macro a name.");
        }
        if def.lines.iter().all(|l| l.trim().is_empty()) {
            return Err("Write at least one line.");
        }
        if was != Some(def.name.as_str()) && self.macros.iter().any(|m| m.name == def.name) {
            return Err("Another macro has that name.");
        }
        let previous = was.and_then(|name| self.macros.iter().position(|m| m.name == name));
        if was.is_some() && previous.is_none() {
            return Err("This macro changed. Open it again.");
        }
        let before = self.file();
        if let Some(i) = previous {
            let original = self.macros[i].slot();
            if self.macros[i] == def { return Ok(()); }
            if !self.backup() { return Err("Backup failed. Your macro is unchanged."); }
            self.cancel_pending();
            self.macros[i] = def.clone();
            for slot in self.shared.iter_mut().chain(self.jobs.values_mut().flatten()).flatten()
                .chain(self.pad.values_mut().flat_map(|j| j.sets.iter_mut().flatten().chain(j.ex.iter_mut()))) {
                if slot.as_ref() == Some(&original) { *slot = Some(def.slot()); }
            }
            self.refresh();
        } else {
            self.macros.push(def);
        }
        self.commit_layout(before).map_err(|_| "Could not save. Your macro is unchanged.")
    }

    pub fn macro_uses(&self, name: &str) -> usize {
        let Some(def) = self.macros.iter().find(|m| m.name == name) else { return 0 };
        let original = def.slot();
        self.shared.iter().chain(self.jobs.values().flatten()).flatten()
            .chain(self.pad.values().flat_map(|j| j.sets.iter().flatten().chain(j.ex.iter())))
            .filter(|s| s.as_ref() == Some(&original)).count()
    }

    /// Timeless XI: drops a macro from the list (slots holding it keep their copy).
    pub fn delete_macro(&mut self, name: &str) -> bool {
        if !self.backup() { return false; }
        let before = self.file();
        self.macros.retain(|m| m.name != name);
        self.commit_layout(before).is_ok()
    }

    /// A copy of the bars as saved now, kept beside the save file (the newest few).
    pub fn backup(&self) -> bool {
        if self.read_only { return false; }
        if self.owner.is_empty() { return true; }
        let mut at = now_secs();
        // Two in one second: the next second's name.
        while backups(&self.owner).iter().any(|b| b.1 == at) {
            at += 1;
        }
        let p =
            crate::config::config_path().with_file_name(format!("timeless-hotbar-{}.bak-{at}.json", safe(&self.owner)));
        if !self.write_layout(&p) { return false; }
        for (old, _) in backups(&self.owner).into_iter().skip(BACKUPS) {
            let _ = std::fs::remove_file(old);
        }
        true
    }

    /// The bars from a backup (what they are now backed up first). False when it can't be read.
    pub fn restore(&mut self, from: &std::path::Path) -> bool {
        let Ok(f) = std::fs::read_to_string(from)
            .map_err(|_| ())
            .and_then(|t| serde_json::from_str::<SaveFile>(&t).map_err(|_| ()))
        else {
            return false;
        };
        if self.locked || !(1..=5).contains(&f.version) || !self.backup() { return false; }
        let before = self.file();
        self.load(f);
        self.reset_place = false;
        self.commit_layout(before).is_ok()
    }

    /// This job's own bars emptied, every page (shared bars stay), backed up first.
    pub fn clear_job(&mut self) -> bool {
        if self.locked || self.job == 0 || !self.backup() { return false; }
        let before = self.file();
        self.cancel_pending();
        self.seed(self.job);
        if let Some(j) = self.jobs.get_mut(&self.job) {
            for r in 0..ROWS {
                if !self.shared_on[r / PAGES] {
                    j[r] = Default::default();
                }
            }
        }
        self.refresh();
        self.commit_layout(before).is_ok()
    }

    /// The padlock: locks or unlocks the bars, saved.
    pub fn set_locked(&mut self, on: bool) {
        self.assigning = None;
        self.pad_pick = None;
        self.pad_guard = None;
        self.locked = on;
        self.picking = None;
        self.drag = None;
        self.carry = None;
        self.save();
    }

    pub(in crate::client) fn save(&self) {
        if self.read_only { return; }
        if !self.owner.is_empty() {
            self.unsaved.store(!self.write_layout(&path(&self.owner)), std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// The shown bars again: each the shared one or this job's.
    fn refresh(&mut self) {
        let mine = self.jobs.get(&self.job).cloned().unwrap_or_default();
        for b in 0..BARS {
            let row = self.row(b);
            self.bars[b] = if self.shared_on[b] { self.shared[row].clone() } else { mine[row].clone() };
        }
    }

    /// The kept row a bar shows: its page now.
    fn row(&self, bar: usize) -> usize {
        bar * PAGES + self.page[bar].min(PAGES - 1)
    }

    /// A bar's page (saved; the slots' shadows and flashes start over).
    pub fn set_page(&mut self, bar: usize, page: usize) {
        if bar >= BARS || page >= PAGES || self.page[bar] == page {
            return;
        }
        self.undo_slots = None;
        self.drag = None;
        self.page[bar] = page;
        self.recasting[bar] = Default::default();
        self.pressed[bar] = Default::default();
        self.ready_at[bar] = Default::default();
        self.cancel_bar(bar, None);
        self.refresh();
        self.save();
    }

    /// Our main job now: a change shows that job's bars (the shared ones stay).
    pub fn set_job(&mut self, job: u8) {
        if job == 0 || job == self.job {
            return;
        }
        self.cancel_pending();
        self.assigning = None;
        self.pad_pick = None;
        self.preset_book = None;
        self.library = Default::default();
        self.import_text = None;
        self.job = job;
        self.seed(job);
        self.refresh();
        self.recasting = Default::default();
        self.pressed = Default::default();
        self.picking = None;
        self.drag = None;
        self.carry = None;
    }

    /// A job seen for the first time starts with Attack in its first slot, as FFXIV's bars do.
    fn seed(&mut self, job: u8) {
        if !self.jobs.contains_key(&job) {
            let mut seeded: Rows = Default::default();
            if !self.shared_on[0] {
                seeded[0][0] = Some(Slot::Attack);
            }
            self.jobs.insert(job, seeded);
        }
    }

    /// Puts an action on the first empty slot (bar 1 left to right, then Ctrl's, then Alt's): where, or None (locked
    /// or every slot full).
    pub fn add_next(&mut self, s: Slot) -> Option<(usize, usize)> {
        if self.locked {
            return None;
        }
        let at = (0..BARS).flat_map(|b| (0..SLOTS).map(move |k| (b, k))).find(|&(b, k)| self.bars[b][k].is_none() && !self.looks[b].protected)?;
        self.set(at.0, at.1, Some(s));
        Some(at)
    }

    /// Preview only the visible job pages. Never write into shared or hidden bars.
    pub fn layout_preview(&self, choices: &[Slot]) -> Vec<(usize, usize, Slot)> {
        if self.locked || self.job == 0 {
            return Vec::new();
        }
        let mut seen: std::collections::HashSet<_> =
            self.bars.iter().flatten().flatten().map(Slot::clone_key).collect();
        let candidates = choices.iter().filter(|s| seen.insert(s.clone_key()));
        (0..BARS)
            .filter(|&b| !self.shared_on[b] && !self.looks[b].protected && self.looks[b].show == 0)
            .flat_map(|b| (0..SLOTS).map(move |k| (b,k)))
            .filter(|&(b,k)| self.bars[b][k].is_none())
            .zip(candidates)
            .take(8)
            .map(|((b,k),s)| (b,k,s.clone()))
            .collect()
    }

    pub fn add_layout(&mut self, choices: &[Slot]) {
        let plan = self.layout_preview(choices);
        if plan.is_empty() { return; }
        let old=Box::new(self.bars.clone());
        for (b,k,s) in plan {
            self.store(b)[k] = Some(s);
            self.recasting[b][k] = false;
            self.ready_at[b][k] = Some(Instant::now());
        }
        self.refresh();
        self.undo_slots=Some((old,Box::new(self.bars.clone())));
        self.save();
    }

    /// A slot copied onto another (Shift + drag): the source stays.
    pub fn copy(&mut self, from: (usize, usize), to: (usize, usize)) {
        if from == to || from.0 >= BARS || to.0 >= BARS || from.1 >= SLOTS || to.1 >= SLOTS || self.locked {
            return;
        }
        let Some(s) = self.bars[from.0][from.1].clone() else { return };
        self.set(to.0, to.1, Some(s));
    }

    /// What another job's own bar holds at a place.
    pub fn job_slot(&self, job: u8, bar: usize, slot: usize) -> Option<&Slot> {
        self.jobs.get(&job)?.get(self.row(bar))?.get(slot)?.as_ref()
    }

    /// A slot copied onto another job's own bar at the same place (a shared row is the same on every job already).
    pub fn copy_to_job(&mut self, bar: usize, slot: usize, job: u8) -> bool {
        if self.locked || bar >= BARS || slot >= SLOTS || job == 0 || job == self.job || self.shared_on[bar] || self.looks[bar].protected {
            return false;
        }
        let s = self.bars[bar][slot].clone();
        self.seed(job);
        let row = self.row(bar);
        if let Some(b) = self.jobs.get_mut(&job) {
            b[row][slot] = s;
        }
        self.save();
        true
    }

    /// A slot's own target (None: the action's default). Spells, abilities and items only.
    pub fn set_target(&mut self, bar: usize, slot: usize, to: Option<String>) {
        let Some(mut s) = self.bars.get(bar).and_then(|b| b.get(slot)).cloned().flatten() else { return };
        match &mut s {
            Slot::Spell { to: t, .. } | Slot::Ability { to: t, .. } | Slot::Item { to: t, .. } => *t = to,
            _ => return,
        }
        self.set(bar, slot, Some(s));
    }

    /// Where a slot is kept: the shared bar or this job's.
    fn store(&mut self, bar: usize) -> &mut [Option<Slot>; SLOTS] {
        let row = self.row(bar);
        if self.shared_on[bar] { &mut self.shared[row] } else { &mut self.jobs.entry(self.job).or_default()[row] }
    }

    pub fn set(&mut self, bar: usize, slot: usize, s: Option<Slot>) {
        if bar < BARS && slot < SLOTS && !self.locked && !self.looks[bar].protected {
            let old=Box::new(self.bars.clone());
            self.cancel_bar(bar, Some(slot));
            self.store(bar)[slot] = s;
            self.recasting[bar][slot] = false;
            self.refresh();
            if *old!=self.bars {self.undo_slots=Some((old,Box::new(self.bars.clone())));}
            self.save();
        }
    }

    pub fn swap(&mut self, a: (usize, usize), b: (usize, usize)) {
        if a == b || a.0 >= BARS || b.0 >= BARS || a.1 >= SLOTS || b.1 >= SLOTS || self.locked || self.looks[a.0].protected || self.looks[b.0].protected {
            return;
        }
        let (x, y) = (self.bars[a.0][a.1].clone(), self.bars[b.0][b.1].clone());
        let old=Box::new(self.bars.clone());
        self.cancel_bar(a.0,Some(a.1));
        self.cancel_bar(b.0,Some(b.1));
        self.store(a.0)[a.1] = y;
        self.store(b.0)[b.1] = x;
        self.recasting[a.0][a.1] = false;
        self.recasting[b.0][b.1] = false;
        self.refresh();
        if *old!=self.bars {self.undo_slots=Some((old,Box::new(self.bars.clone())));}
        self.save();
    }

    /// A bar between shared and this job's. What it showed stays: switching to shared fills an empty shared bar from
    /// this job's; switching back fills this job's empty bar from the shared one.
    pub fn toggle_shared(&mut self, bar: usize) {
        if bar >= BARS || self.locked || self.looks[bar].protected {
            return;
        }
        let shown = self.bars[bar].clone();
        let empty = |r: &[Option<Slot>; SLOTS]| r.iter().all(Option::is_none);
        self.cancel_pending();
        self.shared_on[bar] = !self.shared_on[bar];
        let target = self.store(bar);
        if empty(target) {
            *target = shown;
        }
        self.refresh();
        self.save();
    }
}

/// Loads the character's bars and follows the main job (every frame the bars are drawn, and before a key runs one).
pub fn sync(w: &mut World) {
    let name = w.name.clone();
    w.tl_bar.sync(&name);
    let job = w.stats.as_ref().map_or(0, |s| s.main.0);
    w.tl_bar.set_job(job);
}

/// A job's short name ("WAR"), for the bar labels.
pub fn job_name(job: u8) -> &'static str {
    super::super::items::JOBS.get(job as usize).copied().filter(|s| !s.is_empty()).unwrap_or("Job")
}

/// /hotbars [on | off] (none: the other way): the bars on or off, kept in the config.
pub fn set_on(w: &mut World, arg: Option<&str>) {
    w.tl_bars_on = match arg.map(str::to_ascii_lowercase).as_deref() {
        Some("on") => true,
        Some("off") => false,
        _ => !w.tl_bars_on,
    };
    w.tl_bars_save = true;
    let text = if w.tl_bars_on {
        "Timeless hotbars on: 1..0 - = with Ctrl and Alt use them. (/hotbars off for the classic macro palettes)"
    } else {
        "Timeless hotbars off: hold Ctrl or Alt for your macro palettes, and press a number to use one. (/hotbars on)"
    };
    w.chat.push(text.to_string());
}

/// The Timeless interface is on and the world is up.
pub fn active(w: &World) -> bool {
    w.timeless && w.tl_bars_on && w.modern && w.in_scene()
}

/// A bar's key set: its own, else the bar's default (bar 1 the number row, then Ctrl, then Alt).
pub fn key_set(looks: &[BarLook; BARS], bar: usize) -> u8 {
    looks[bar.min(BARS - 1)].keys.unwrap_or(bar.min(BARS - 1) as u8)
}

/// A slot's key hint: "1", "C1", "A=", "S5", "F3", "CF3"; empty for a click-only bar.
pub fn label_of(set: u8, slot: usize) -> String {
    let k = slot.min(SLOTS - 1);
    match set {
        4 => format!("F{}", k + 1),
        5 => format!("CF{}", k + 1),
        NO_KEYS => String::new(),
        s => format!("{}{}", KEY_SETS[s as usize].1, KEY_TEXT[k]),
    }
}

/// The slot hint with the default key sets.
#[cfg(test)]
pub fn label(bar: usize, slot: usize) -> String {
    label_of(bar.min(BARS - 1) as u8, slot)
}

/// The key set and slot a key with these modifiers is: none, Ctrl, Alt or Shift with the number row; none or Ctrl
/// with F1..F12 (Ctrl + Alt, AltGr on some layouts, is none).
pub fn key_of(key: egui::Key, m: egui::Modifiers) -> Option<(u8, usize)> {
    let mods = (m.ctrl || m.command, m.alt, m.shift);
    if let Some(slot) = KEYS.iter().position(|k| *k == key) {
        let set = match mods {
            (false, false, false) => 0,
            (true, false, _) => 1,
            (false, true, _) => 2,
            (false, false, true) => 3,
            _ => return None,
        };
        return Some((set, slot));
    }
    let slot = FKEYS.iter().position(|k| *k == key)?;
    match mods {
        (false, false, false) => Some((4, slot)),
        (true, false, false) => Some((5, slot)),
        _ => None,
    }
}

/// The slot a key presses, with these bars' key sets (the first bar with that set).
pub fn key_slot_with(looks: &[BarLook; BARS], key: egui::Key, m: egui::Modifiers) -> Option<(usize, usize)> {
    let (set, slot) = key_of(key, m)?;
    (0..BARS).find(|&b| key_set(looks, b) == set).map(|b| (b, slot))
}

/// The slot a key presses with the default key sets.
#[cfg(test)]
pub fn key_slot(key: egui::Key, m: egui::Modifiers) -> Option<(usize, usize)> {
    key_slot_with(&[BarLook::default(); BARS], key, m)
}

/// Some bar is on F1..F12: those keys are the hotbars' (not the game's targeting) while the bars take keys.
pub fn masks_fkey(w: &World, code: winit::keyboard::KeyCode) -> bool {
    use winit::keyboard::KeyCode as K;
    let f = matches!(
        code,
        K::F1 | K::F2 | K::F3 | K::F4 | K::F5 | K::F6 | K::F7 | K::F8 | K::F9 | K::F10 | K::F11 | K::F12
    );
    f && takes_keys(w) && (0..BARS).any(|b| matches!(key_set(&w.tl_bar.looks, b), 4 | 5))
}

/// Whether the hotbar takes the keys now: Timeless on, the chat line and every text field closed, no event.
pub fn takes_keys(w: &World) -> bool {
    active(w) && !w.typing && !super::super::text_field_open(w) && !event::active(w) && super::super::chat_opens(w)
}

/// A key press reaching the world (client/mod.rs, with the chat line closed): Escape closes the picker; a slot key
/// runs its slot. True when the hotbar took it.
pub fn key(w: &mut World, key: egui::Key, m: egui::Modifiers, numpad: bool) -> bool {
    if key == egui::Key::Escape && active(w) {
        // An Escape we send the game (a Misc window closing) is the game's.
        if std::mem::take(&mut w.tl_bar.esc_for_game) {
            return false;
        }
        return escape(w);
    }
    if numpad || !takes_keys(w) {
        return false;
    }
    // Shift + 1..3: bar 1's page (unless a bar is on Shift + the number row).
    let shift_bar = (0..BARS).any(|b| key_set(&w.tl_bar.looks, b) == 3);
    if m.shift && !(m.ctrl || m.command || m.alt) && !shift_bar {
        let page = KEYS.iter().position(|k| *k == key).filter(|&p| p < PAGES);
        if let Some(page) = page {
            w.tl_bar.set_page(0, page);
            w.sounds.push(crate::audio::Ui::Cursor as u32);
            return true;
        }
        return false;
    }
    let Some((bar, slot)) = key_slot_with(&w.tl_bar.looks, key, m) else { return false };
    press(w, bar, slot);
    true
}

/// Escape with the chat line closed: our newest window (the picker, the Actions window) closes, unless a game window
/// was opened or touched after it; then the game's own Escape takes it (its windows close newest first themselves).
/// True when one of ours closed.
fn escape(w: &mut World) -> bool {
    let h = &w.tl_bar;
    let game = super::super::modern::focus_panel(w).is_some() || w.map.is_some();
    let ours = [
        (h.picking.is_some(), h.picker_at, 0u8),
        (h.book.is_some(), h.book_at, 1),
        (h.menu.is_some(), h.menu_at, 2),
        (h.layout, h.layout_at, 3),
    ]
    .into_iter()
    .filter(|(open, _, _)| *open)
    .max_by_key(|(_, at, _)| *at);
    let Some((_, at, which)) = ours else { return false };
    if game && h.game_at.is_some_and(|g| at.is_none_or(|a| g > a)) {
        return false;
    }
    match which {
        0 => w.tl_bar.picking = None,
        1 => {
            if w.tl_bar.back_from_presets(){return true;}
            if w.tl_bar.assigning.take().is_some(){
                w.tl_bar.pad_guard=None;
                return true;
            }
            w.tl_bar.book = None;
            w.tl_bar.macro_edit = None;
        }
        2 => {
            w.tl_bar.menu = None;
            w.tl_bar.menu_edit = None;
        }
        _ => {
            w.tl_bar.layout = false;
            w.tl_bar.library = Default::default();
            w.tl_bar.import_text = None;
        }
    }
    w.sounds.push(crate::audio::Ui::Cancel as u32);
    true
}

/// Runs a slot (a key or a click) and starts its press shadow.
/// A slot's contents: a keyboard bar's (bar 0..BARS) or a cross view's (PAD_BAR + view).
pub fn slot_at(w: &World, bar: usize, k: usize) -> Option<Slot> {
    if bar >= PAD_BAR {
        w.tl_bar.pad.get(&w.tl_bar.job).and_then(|j| j.get(bar - PAD_BAR, k)).cloned()
    } else {
        w.tl_bar.bars.get(bar).and_then(|b| b.get(k)).cloned().flatten()
    }
}

/// When a slot was last pressed (its shadow): a keyboard bar's or a cross view's.
fn mark_pressed(w: &mut World, bar: usize, k: usize) {
    let now = Some(Instant::now());
    if bar >= PAD_BAR {
        if let Some(v) = w.tl_bar.pad_pressed.get_mut(bar - PAD_BAR).and_then(|r| r.get_mut(k)) {
            *v = now;
        }
    } else if bar < BARS && k < SLOTS {
        w.tl_bar.pressed[bar][k] = now;
    }
}

pub struct PendingPress {
    pub bar: usize,
    pub slot: usize,
    at: Instant,
    job: u8,
    layer: Option<usize>,
    action: Slot,
    over: Option<String>,
    target: Option<u32>,
    zone: Option<u16>,
    actor: u32,
}

impl PendingPress {
    fn new(w: &World, bar: usize, slot: usize, action: Slot, over: Option<String>) -> Self {
        Self {
            bar, slot, at: Instant::now(), job: w.tl_bar.job, layer: w.tl_bar.layer(bar),
            target: Self::recipient(w, &action, over.as_deref()), zone: w.zone, actor: w.my_id,
            action, over,
        }
    }

    fn recipient(w: &World, action: &Slot, over: Option<&str>) -> Option<u32> {
        match over.or_else(|| target_tag(action)) {
            Some("<me>") => Some(w.my_id),
            Some(tag) if tag.starts_with("<p") && tag.ends_with('>') && tag.len() == 4 => {
                let n = tag.get(2..3)?.parse::<usize>().ok()?;
                w.party.slots().slots.get(n)?.as_ref().map(|member| member.id)
            }
            Some(tag) if over.is_some() => {
                let id = tag.parse::<u32>().ok()?;
                w.party.members().any(|member| member.id == id).then_some(id)
            }
            Some(tag) => textcmd::resolve(w, Some(tag), false, false, textcmd::Mode::Internal).map(|v| v.0),
            None if matches!(action, Slot::Item { .. }) => Some(w.my_id),
            None => w.target,
        }
    }

    fn matches_slot(&self, h: &Hotbar, current: Option<&Slot>) -> bool {
        self.job == h.job && self.layer == h.layer(self.bar) && current == Some(&self.action)
    }

    fn valid(&self, w: &World, limit: f32) -> bool {
        self.at.elapsed().as_secs_f32() < limit && self.actor == w.my_id && self.zone == w.zone
            && self.matches_slot(&w.tl_bar, slot_at(w, self.bar, self.slot).as_ref())
            && self.target == Self::recipient(w, &self.action, self.over.as_deref())
    }
}

pub fn press(w: &mut World, bar: usize, slot: usize) {
    sync(w);
    let Some(s) = slot_at(w, bar, slot) else { return };
    let to = mouse_over(w, &s);
    // A two-hour takes a second press within a moment (the first arms it).
    if w.tl_bar.confirm_sp && two_hour(w, &s) {
        let armed = w.tl_bar.armed.as_ref().is_some_and(|p| (p.bar, p.slot) == (bar, slot) && p.over == to && p.valid(w, ARM));
        if !armed {
            w.tl_bar.armed = Some(PendingPress::new(w, bar, slot, s, to));
            w.sounds.push(crate::audio::Ui::Cursor as u32);
            return;
        }
        w.tl_bar.armed = None;
    }

    // An action while we are casting or just after one waits its turn (one at a time: the newest press wins).
    if queues(&s) && busy(w) {
        if w.tl_bar.queued.as_ref().is_none_or(|p| (p.bar, p.slot) != (bar, slot)) {
            w.sounds.push(crate::audio::Ui::Cursor as u32);
        }
        w.tl_bar.queued = Some(PendingPress::new(w, bar, slot, s, to));
        return;
    }
    mark_pressed(w, bar, slot);
    if let Slot::Misc { key } = &s
        && misc_toggle(w, key)
    {
        return;
    }
    if queues(&s) {
        w.tl_bar.queued = None;
    }
    run_to(w, &s, to);
}

/// How long a two-hour stays armed for its second press, in seconds.
pub const ARM: f32 = 1.6;

/// A two-hour (special) ability: a job ability on recast timer 0, the one every two-hour shares.
pub fn two_hour(w: &World, s: &Slot) -> bool {
    let Slot::Ability { id, .. } = s else { return false };
    *id >= 0x200
        && ability_index(w, *id)
            .and_then(|i| w.actions.as_ref()?.abilities.get(i as usize).map(|a| a.timer == 0 && a.kind == 1))
            .unwrap_or(false)
}

/// The armed two-hour slot, while it waits for its second press.
pub fn armed(w: &World) -> Option<(usize, usize)> {
    w.tl_bar.armed.as_ref().filter(|a| a.valid(w, ARM)).map(|a| (a.bar, a.slot))
}

/// Mouse-over casting: the party member under the pointer, as a target for a spell, ability or item that may go to
/// them (ourselves as <me>). None: the slot's own target or default.
fn mouse_over(w: &World, s: &Slot) -> Option<String> {
    if !w.tl_bar.mouseover || !takes_target(s) {
        return None;
    }
    let slot = w.tl_bar.party_hover?;
    let m = w.party.slots().slots.get(slot).cloned().flatten()?;
    let targets = match s {
        Slot::Spell { id, .. } => w.actions.as_ref()?.spell(*id)?.targets,
        Slot::Ability { id, .. } => w.actions.as_ref()?.abilities.get(ability_index(w, *id)? as usize)?.targets,
        _ => 0x1f,
    };
    if m.id == w.my_id {
        return (targets & 1 != 0).then(|| "<me>".to_string());
    }
    // 2 player, 4 party, 8 alliance member.
    (targets & 0xe != 0).then(|| m.id.to_string())
}

/// The slots that wait their turn: spells, abilities and weapon skills, items.
fn queues(s: &Slot) -> bool {
    matches!(s, Slot::Spell { .. } | Slot::Ability { .. } | Slot::Item { .. })
}

/// The server keeps us in an action for its animation after it lands (LSB: 2 s for nearly every spell, ability and
/// weapon skill), and refuses another until then.
const AFTER_ACTION: f32 = 2.1;
/// A cast or item use whose end never came is forgotten after this; a queued press after this.
const BUSY_MAX: f32 = 20.0;
const QUEUE_MAX: f32 = 12.0;

/// We are casting, using an item, or just finished an action.
pub fn busy(w: &World) -> bool {
    let now = Instant::now();
    w.tl_bar.busy.is_some_and(|t| now.duration_since(t).as_secs_f32() < BUSY_MAX)
        || w.casts.contains_key(&w.my_id)
        || w.tl_bar.lock_until.is_some_and(|t| now < t)
}

/// Our own action packets (combat.rs, 0x028 with us acting): a cast or item use starting, being interrupted, or an
/// action landing (then the animation's lock).
pub fn on_action(w: &mut World, category: u8, arg: u32) {
    use crate::net::action::category as c;
    let now = Instant::now();
    match category {
        c::MAGIC_START | c::ITEM_START | c::RANGED_START => {
            if arg & 0xffff == 0x6163 {
                w.tl_bar.busy = Some(now);
            } else {
                // Interrupted: free again in a moment.
                w.tl_bar.busy = None;
                w.tl_bar.lock_until = Some(now + std::time::Duration::from_secs_f32(0.6));
            }
        }
        c::MAGIC_FINISH | c::ITEM_FINISH | c::RANGED_FINISH | c::SKILL_FINISH | c::ABILITY_FINISH => {
            w.tl_bar.busy = None;
            w.tl_bar.lock_until = Some(now + std::time::Duration::from_secs_f32(AFTER_ACTION));
        }
        _ => {}
    }
}

/// Every frame the bars are drawn: the queued press runs once we can act (or is forgotten when it waited too long or
/// its slot changed).
pub fn tick(w: &mut World) {
    if w.tl_bar.queued.is_some() || w.tl_bar.armed.is_some() {
        sync(w);
    }
    if w.tl_bar.armed.as_ref().is_some_and(|p| !p.valid(w, ARM)) {
        w.tl_bar.armed = None;
    }
    let Some(p) = w.tl_bar.queued.take() else { return };
    if !p.valid(w, QUEUE_MAX) {
        return;
    }
    if busy(w) {
        w.tl_bar.queued = Some(p);
        return;
    }
    mark_pressed(w, p.bar, p.slot);
    run_to(w, &p.action, p.over);
}

/// The controller's cross hotbar (client/mod.rs, each frame with the pad word). Timeless XI (owner 2026-12-11): its
/// own slots per job (PadJob). While LT (macro slot 9) or RT (13) is held in the field, the d-pad (up, right, down,
/// left) and the face buttons (Y, B, A, X on the default layout) press that trigger's eight slots; with both held
/// (or a double-tapped trigger, by the settings) the expanded eight. LB / RB with a trigger held change the set; View
/// held with a cross button opens that slot's picker. A held trigger wins over the game's windows (the Battle menu)
/// unless the settings say menus win. Returns the pad bits it took (the game doesn't see them: no macro palette).
pub fn cross(w: &mut World, held: u64, menu: bool) -> u64 {
    let took = cross_take(w, held, menu);
    let (taken, mute) = keep_taken(w.tl_bar.cross_mute, took, held);
    w.tl_bar.cross_mute = mute;
    taken
}

/// The buttons taken this frame: what the bar took now, plus what it took before and is still held; and that set (held
/// ones only) for next frame.
fn keep_taken(mute: u64, took: u64, held: u64) -> (u64, u64) {
    let taken = took | (mute & held);
    (taken, taken & held)
}

/// What the bar takes this frame (cross), before the buttons it took earlier and still held.
fn cross_take(w: &mut World, held: u64, menu: bool) -> u64 {
    use super::super::gamepad::{bit, slot};
    let (lt, rt) = (bit(slot::MACRO_CTRL), bit(slot::MACRO_ALT));
    // The face buttons as they sit on the pad (the settings' confirm swap undone: the bar is by position).
    let held = if w.pad_cfg.swap { super::super::gamepad::swap_confirm(held) } else { held };
    let new = held & !w.tl_bar.cross_prev;
    w.tl_bar.cross_prev = held;
    let swap = w.pad_cfg.swap;
    let unswap = move |b: u64| if swap { super::super::gamepad::swap_confirm(b) } else { b };
    // Editing a controller slot in Actions must never fire the old shortcut.
    if (w.tl_bar.assigning.is_some() || w.tl_bar.preset_book.is_some()) && w.tl_bar.book.is_some() {
        w.tl_bar.cross_set=None;
        return held & (lt|rt);
    }
    // The first-time notice and tour, then the slot picker, have the pad while they show.
    if w.padx.intro != 0 {
        w.tl_bar.cross_set = None;
        let n = unswap(new);
        return unswap(super::padx::input(w, n, held));
    }
    // The Welcome Back card (timeless/welcome.rs): the cancel button closes it, its press the bar's (no cancel for the
    // game: the target stays). Not while a window or a trigger has the pad.
    if w.welcome.card.is_some() && !menu && !w.typing && held & (lt | rt) == 0 && unswap(new) & bit(slot::CANCEL) != 0 {
        w.welcome.dismiss();
        return bit(slot::CANCEL);
    }
    if w.tl_bar.pad_pick.is_some() {
        w.tl_bar.cross_set = None;
        // A and B as the Confirm Button setting has them (as the tour): the picker gets the game's pad word.
        return pick_input(w, unswap(new), unswap(held));
    }
    let c = w.pad_cfg;
    // Each trigger's presses: which came first, and a double tap.
    let now = Instant::now();
    for (i, b) in [(0usize, lt), (1, rt)] {
        if new & b != 0 {
            let double = w.tl_bar.cross_tap[i].is_some_and(|t| now.duration_since(t).as_secs_f32() < DOUBLE_TAP);
            w.tl_bar.cross_tap[i] = Some(now);
            if double && c.ex == 1 {
                w.tl_bar.cross_dbl = Some(i);
            }
            if w.tl_bar.cross_first.is_none() || held & (lt | rt) == b {
                w.tl_bar.cross_first = Some(i);
            }
        }
    }
    if w.tl_bar.cross_dbl.is_some_and(|i| held & [lt, rt][i] == 0) {
        w.tl_bar.cross_dbl = None;
    }
    if held & (lt | rt) == 0 {
        w.tl_bar.cross_first = None;
    }
    let guide=w.tour.page==Some(1) && !w.tour.topics;
    // A spell may open a subtarget while both triggers are still down.
    // Keep the triggers off the macro palette, but give fresh presses to targeting.
    if c.on && active(w) && (w.prompt.is_some() || w.party_cursor.is_some()) {
        w.tl_bar.cross_set = None;
        w.tl_bar.cross_dbl = None;
        return held & (lt | rt);
    }
    let blocked = w.padcfg.open || w.config.is_some() || w.settings.is_some() || w.lua.journey_recipe_open() || w.master.is_some() || w.tlmap.book.open || (w.tour.page.is_some() && !guide)
        || !active(w)
        || !c.on
        || w.tl_bar.job == 0
        || w.typing
        || event::active(w)
        || (menu && !c.over && !guide);
    if blocked || held & (lt | rt) == 0 {
        w.tl_bar.cross_set = None;
        return 0;
    }
    let view = view_of(held & lt != 0, held & rt != 0, w.tl_bar.cross_first, w.tl_bar.cross_dbl, c.ex);
    w.tl_bar.cross_set = Some(view);
    w.tl_bar.pad_job();
    let back = bit(PAD_BACK);
    let mut taken = lt | rt | back;
    if guide { taken |= bit(slot::TAB_BACK)|bit(slot::TAB_NEXT); }
    if !guide && c.sets && view < 2 {
        taken |= bit(slot::TAB_BACK) | bit(slot::TAB_NEXT);
        let step = if new & bit(slot::TAB_NEXT) != 0 {
            1
        } else if new & bit(slot::TAB_BACK) != 0 {
            PAD_SETS - 1
        } else {
            0
        };
        if step != 0 {
            for v in 0..4 { w.tl_bar.cancel_bar(PAD_BAR + v, None); }
            let j = w.tl_bar.pad_job();
            j.set = (j.set + step) % PAD_SETS;
            let note = format!("Set {} of {PAD_SETS}", j.set + 1);
            w.tl_bar.pad_pressed = Default::default();
            w.tl_bar.pad_note = Some((note, now));
            w.tl_bar.save();
            w.sounds.push(crate::audio::Ui::Cursor as u32);
        }
    }
    for (k, s) in CROSS.iter().enumerate() {
        taken |= bit(*s);
        if new & bit(*s) != 0 {
            if held & back != 0 {
                if w.tl_bar.locked {
                    w.tl_bar.pad_note = Some(("The bars are locked".into(), now));
                    w.sounds.push(crate::audio::Ui::Cancel as u32);
                } else {
                    // Open on the current action, or the first populated category for this job.
                    let current = slot_at(w, PAD_BAR + view, k);
                    let mut first = None;
                    let mut selected = None;
                    for tab in std::iter::once(5).filter(|_|current.is_none()).chain(0..TABS.len()) {
                        let rows = choices(w, tab);
                        if !rows.is_empty() {
                            first.get_or_insert((tab, 0));
                            if current.is_none() { break; }
                        }
                        if let Some(row) = rows.iter().position(|s| Some(s) == current.as_ref()) {
                            selected = Some((tab, row));
                            break;
                        }
                    }
                    let (tab, row) = selected.or(first).unwrap_or_default();
                    if guide {w.tour.visit(1,now);}
                    w.tl_bar.pad_guard = None;
                    w.tl_bar.pad_pick = Some(PadPick { view, k, tab, row });
                    w.sounds.push(crate::audio::Ui::Select as u32);
                }
            } else if !guide {
                press(w, PAD_BAR + view, k);
            }
        }
    }
    unswap(taken & held)
}

/// Which cross view the triggers make: LT alone 0, RT alone 1; both, by the expanded setting (`ex` 0: the one held
/// first, then the other, gives the expanded view; 1: a double-tapped trigger does; 2: off, the one held first).
pub fn view_of(lt: bool, rt: bool, first: Option<usize>, dbl: Option<usize>, ex: u8) -> usize {
    let first = first.unwrap_or(if lt { 0 } else { 1 });
    match (ex, lt && rt, dbl) {
        (1, _, Some(i)) => 2 + i,
        (0, true, _) => 2 + first,
        (_, true, _) => first,
        _ => {
            if lt {
                0
            } else {
                1
            }
        }
    }
}

/// The slot picker's input (the pad word as the game reads it, the confirm swap applied): up / down move, left / right
/// and LB / RB change tab, confirm places, Y clears, cancel goes back. It takes every button.
fn pick_input(w: &mut World, new: u64, held: u64) -> u64 {
    use super::super::gamepad::{bit, slot};
    use crate::audio::Ui as Se;
    let Some(mut p) = w.tl_bar.pad_pick else { return held };
    if new == 0 { return held; }
    let rows = choices(w, p.tab).len();
    p.row = p.row.min(rows.saturating_sub(1));
    let mut keep = true;
    let tab_step = |p: &mut PadPick, d: usize| {
        p.tab = (p.tab + d) % TABS.len();
        p.row = 0;
    };
    if new & (bit(slot::UP)|bit(slot::DOWN)|bit(slot::LEFT)|bit(slot::RIGHT)|bit(slot::TAB_NEXT)|bit(slot::TAB_BACK)|bit(slot::CANCEL))!=0 {
        w.tl_bar.pad_guard=None;
    }
    if new & bit(slot::UP) != 0 && p.row > 0 {
        p.row -= 1;
        w.sounds.push(Se::Cursor as u32);
    }
    if new & bit(slot::DOWN) != 0 && p.row + 1 < rows {
        p.row += 1;
        w.sounds.push(Se::Cursor as u32);
    }
    if new & (bit(slot::LEFT) | bit(slot::TAB_BACK)) != 0 {
        tab_step(&mut p, TABS.len() - 1);
        w.sounds.push(Se::Cursor as u32);
    }
    if new & (bit(slot::RIGHT) | bit(slot::TAB_NEXT)) != 0 {
        tab_step(&mut p, 1);
        w.sounds.push(Se::Cursor as u32);
    }
    if new & bit(slot::CONFIRM) != 0 {
        if let Some(s) = choices(w, p.tab).into_iter().nth(p.row) {
            keep = !pad_put(w, p.view, p.k, Some(s));
        } else {
            w.sounds.push(Se::Cancel as u32);
        }
    } else if new & bit(2) != 0 {
        keep = !pad_put(w, p.view, p.k, None);
    } else if new & bit(slot::CANCEL) != 0 {
        w.sounds.push(Se::Cancel as u32);
        keep = false;
    }
    w.tl_bar.pad_pick = keep.then_some(p);
    held
}

/// A cross slot set (or cleared), saved.
pub fn pad_put(w: &mut World, view: usize, k: usize, s: Option<Slot>) -> bool {
    let note = match &s {
        Some(Slot::Command { line }) if artisan_label(line).is_none() => "Command assigned".to_owned(),
        Some(slot) => format!("Assigned {}", name(w, slot)),
        None => "Slot cleared".to_owned(),
    };
    let (message,sound,done) = match w.tl_bar.change_pad(view,k,s) {
        Ok(true)=>(note,crate::audio::Ui::Select,true),
        Ok(false)=>("Confirm the slot change".into(),crate::audio::Ui::Cursor,false),
        Err(e)=>(e,crate::audio::Ui::Error,false)
    };
    w.tl_bar.pad_note = Some((message, Instant::now()));
    w.sounds.push(sound as u32);
    done
}

/// The cross hotbar's buttons in slot order: d-pad up, right, down, left; then the active-window, cancel, confirm and
/// menu slots (Y, B, A, X).
pub const CROSS: [u8; 8] = [6, 4, 7, 5, 2, 3, 0, 1];

/// A Misc Book press that closes what it opened: its menu window still up (Escapes through the game's windows,
/// one a frame), or Wide Scan (tlbar folds or opens its window). True when the press is taken here.
fn misc_toggle(w: &mut World, key: &str) -> bool {
    if key == "widescan" {
        w.tl_bar.scan_press = true;
        return true;
    }
    if !super::book::opens_window(key) {
        return false;
    }
    let focus = super::super::modern::focus_panel(w).or(w.map.is_some().then_some("map"));
    if let Some((k, Some(id), _)) = &w.tl_bar.misc_open
        && k == key
        && focus == Some(*id)
    {
        w.tl_bar.esc_left = 4;
        w.tl_bar.esc_target = Some(*id);
        w.tl_bar.misc_open = None;
        return true;
    }
    w.tl_bar.misc_open = Some((key.to_string(), None, Instant::now()));
    false
}

/// Runs what a slot holds, through the code the game's menus and text commands take (the same checks and refusals).
pub fn run(w: &mut World, s: &Slot) {
    run_to(w, s, None);
}

/// `run`, with a target over the slot's own (mouse-over casting).
pub fn run_to(w: &mut World, s: &Slot, over: Option<String>) {
    match s {
        Slot::Spell { id, to } => apply(w, None, Action::Cast(*id, over.or_else(|| to.clone()))),
        Slot::Ability { id, to } => apply(w, None, Action::Ability(*id, over.or_else(|| to.clone()))),
        Slot::Item { id, to } => {
            if let Some(n) = item_name(w, *id) {
                let t = over.as_deref().or(to.as_deref()).unwrap_or("<me>");
                textcmd::run(w, &format!("/item \"{n}\" {t}"), textcmd::Mode::Internal);
            }
        }
        Slot::Command { line } => {
            let line = line.trim().to_string();
            if !line.is_empty() {
                textcmd::run(w, &line, textcmd::Mode::Typed);
            }
        }
        Slot::Attack => {
            // Timeless XI: nothing targeted, the nearest enemy (the controller settings).
            if !engaged(w) && w.target.is_none() && w.pad_cfg.engage {
                super::super::target::nearest_kind(w, 0, true, false);
            }
            let line = if engaged(w) { "/attackoff" } else { "/attack <t>" };
            textcmd::run(w, line, textcmd::Mode::Internal);
        }
        Slot::Misc { key } => super::book::run_misc(w, key),
        Slot::Gear { pieces, .. } => {
            use super::super::lua::actions::Piece;
            let list = pieces.iter().map(|&(slot, id)| (slot as usize, Piece::Item(id))).collect();
            apply(w, None, Action::Equip(list));
        }
        // Timeless XI: the game's macro runner takes the lines (one a frame, its waits), replacing a running macro.
        Slot::Macro { lines, .. } => {
            if let Some(m) = w.macros.as_mut() {
                m.start_lines(lines);
            }
        }
    }
}

/// We are engaged (motion status 1, as the weapon skill check reads it).
pub fn engaged(w: &World) -> bool {
    w.my_motion.status == 1
}

/// The ability table's index of a name-table id (they match for most rows).
pub fn ability_index(w: &World, id: u16) -> Option<u16> {
    let a = w.actions.as_ref()?;
    if a.abilities.get(id as usize).is_some_and(|x| x.id == id) {
        return Some(id);
    }
    a.abilities.iter().position(|x| x.id == id).map(|p| p as u16)
}

pub fn item_name(w: &World, id: u16) -> Option<String> {
    w.item_info.as_deref().and_then(|c| c.name(id)).filter(|n| !n.is_empty())
}

/// How many of an item we hold where /item finds it (the temporary items, the inventory, the wardrobes).
pub fn item_count(w: &World, id: u16) -> u32 {
    const BAGS: [u8; 10] = [3, 0, 8, 10, 11, 12, 13, 14, 15, 16];
    w.inv.slots.iter().filter(|((bag, _), (item, _))| *item == id && BAGS.contains(bag)).map(|(_, (_, n))| *n).sum()
}

/// A slot's name, for its tooltip and the picker.
pub fn self_only(w:&World,s:&Slot)->bool{
    let Some(actions)=w.actions.as_ref() else{return false};
    match s {
        Slot::Spell{id,..}=>actions.spell(*id).is_some_and(|a|a.targets==1),
        Slot::Ability{id,..}=>ability_index(w,*id).and_then(|i|actions.abilities.get(i as usize)).is_some_and(|a|a.targets==1),
        _=>false
    }
}

pub fn name(w: &World, s: &Slot) -> String {
    match s {
        Slot::Spell { id, .. } => magic::spell_name(w, *id),
        Slot::Ability { id, .. } => ability_index(w, *id).map(|i| magic::ability_name(w, i)).unwrap_or_default(),
        Slot::Item { id, .. } => item_name(w, *id).unwrap_or_else(|| format!("Item {id}")),
        Slot::Command { line } => artisan_label(line).unwrap_or(line).to_owned(),
        Slot::Attack if engaged(w) => "Disengage".into(),
        Slot::Attack => "Attack".into(),
        Slot::Misc { key } => super::book::misc_names().get(key.as_str()).copied().unwrap_or("Action").to_string(),
        Slot::Gear { name, .. } => name.clone(),
        Slot::Macro { name, .. } => name.clone(),
    }
}

/// A slot's recast: seconds left and the whole recast (0, 0 when none runs).
pub fn recast(w: &World, s: &Slot) -> (f32, f32) {
    match s {
        Slot::Spell { id, .. } => {
            let left = magic::spell_recast(w, *id);
            if left <= 0.0 {
                return (0.0, 0.0);
            }
            (left, w.spell_total.get(id).copied().unwrap_or(left).max(left))
        }
        Slot::Ability { id, .. } => {
            let Some(timer) = ability_index(w, *id)
                .and_then(|i| w.actions.as_ref()?.abilities.get(i as usize).map(|a| a.timer))
                .filter(|&t| t != 900)
            else {
                return (0.0, 0.0);
            };
            let left = magic::ability_recast(w, timer);
            if left <= 0.0 {
                return (0.0, 0.0);
            }
            let total = w
                .ability_total
                .get(&timer)
                .copied()
                .or_else(|| crate::dat::recasts::timer(timer).map(|s| s as f32))
                .unwrap_or(left);
            (left, total.max(left))
        }
        Slot::Item { .. }
        | Slot::Command { .. }
        | Slot::Attack
        | Slot::Misc { .. }
        | Slot::Gear { .. }
        | Slot::Macro { .. } => (0.0, 0.0),
    }
}

/// Whether a slot can be used now, as the game's lists dim theirs (a command always can).
pub fn usable(w: &World, s: &Slot) -> bool {
    why(w, s).is_none()
}

/// The slot's own target choices (a slot with none takes the action's default: the target, or ourselves).
pub const TARGETS: [(&str, &str); 10] = [
    ("<t>", "Current target"),
    ("<me>", "Myself"),
    ("<st>", "Pick each time"),
    ("<stpc>", "Pick a player"),
    ("<bt>", "Battle target"),
    ("<p1>", "Party member 2"),
    ("<p2>", "Party member 3"),
    ("<p3>", "Party member 4"),
    ("<p4>", "Party member 5"),
    ("<p5>", "Party member 6"),
];

/// A slot's own target tag, if it has one.
pub fn target_tag(s: &Slot) -> Option<&str> {
    match s {
        Slot::Spell { to, .. } | Slot::Ability { to, .. } | Slot::Item { to, .. } => to.as_deref(),
        _ => None,
    }
}

/// The slot can be given a target of its own.
pub fn takes_target(s: &Slot) -> bool {
    matches!(s, Slot::Spell { .. } | Slot::Ability { .. } | Slot::Item { .. })
}

/// A target tag's name in the menus ("Myself").
pub fn target_label(tag: Option<&str>) -> &'static str {
    match tag {
        None => "Automatic",
        Some(t) => TARGETS.iter().find(|(k, _)| *k == t).map_or("Custom", |(_, n)| n),
    }
}

/// A slot's whole key ("Ctrl+3", "F5"), by the bar's key set; empty for a click-only bar.
pub fn key_text_of(set: u8, slot: usize) -> String {
    let k = slot.min(SLOTS - 1);
    match set {
        4 => format!("F{}", k + 1),
        5 => format!("Ctrl+F{}", k + 1),
        NO_KEYS => String::new(),
        s => format!("{}{}", KEY_SETS[s as usize].2, KEY_TEXT[k]),
    }
}

/// A slot's whole key with the default key sets.
pub fn key_text(bar: usize, slot: usize) -> String {
    key_text_of(bar.min(BARS - 1) as u8, slot)
}

/// Why a slot can't be used now (the dimmed slot's tag and its tooltip line).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Not learned, or not for the jobs and levels we have now.
    Learn,
    /// Its recast runs (the hourglass shows it).
    Recast,
    /// Asleep, petrified, stunned, charmed, terrorized.
    Act,
    Silence,
    Amnesia,
    /// Resting, mounted, fishing, sitting, or somewhere actions aren't allowed.
    Status,
    Mp,
    Tp,
    /// A weapon skill out of a fight.
    Engage,
    /// Nobody to use it on.
    Target,
    Range,
    /// None of the item left.
    Empty,
    /// No ammunition for a ranged attack.
    Ammo,
    /// Above our level now (a level sync or cap, or not there yet).
    Level,
    /// None of a gear set's pieces are with us.
    Missing,
}

impl Why {
    /// The tooltip's line.
    pub fn text(self) -> &'static str {
        match self {
            Why::Learn => "Not available to your current jobs and levels.",
            Why::Recast => "Recasting.",
            Why::Act => "You can't act right now.",
            Why::Silence => "You are silenced.",
            Why::Amnesia => "You have amnesia.",
            Why::Status => "Not while resting, mounted, fishing or sitting, or in this place.",
            Why::Mp => "Not enough MP.",
            Why::Tp => "Not enough TP.",
            Why::Engage => "Engage a target first.",
            Why::Target => "No target to use it on.",
            Why::Range => "Your target is out of range.",
            Why::Empty => "You have none left.",
            Why::Ammo => "No ammunition equipped.",
            Why::Level => "Above your current level (or level sync).",
            Why::Missing => "None of this set's pieces are in your inventory or wardrobes.",
        }
    }
}

/// Asleep, petrified, stunned, charmed, terrorized, lullabied (as the modern lists dim).
fn halted(w: &World) -> bool {
    w.buffs.iter().any(|&b| matches!(b, 2 | 7 | 10 | 14 | 17 | 19 | 28 | 193))
}

/// Why a slot can't be used now, None when it can. Uses the same checks the game's menus refuse with.
pub fn why(w: &World, s: &Slot) -> Option<Why> {
    let has = |e: u16| w.buffs.contains(&e);
    match s {
        Slot::Spell { id, .. } => {
            if !textcmd::spell_learned(w, *id) {
                return Some(Why::Learn);
            }
            if halted(w) {
                return Some(Why::Act);
            }
            if has(6) || has(29) {
                return Some(Why::Silence);
            }
            match magic::magic_check(w, *id) {
                Some(0x58) => return Some(Why::Mp),
                Some(0x59 | 0xbf) => return Some(Why::Recast),
                Some(_) if magic::status_check(w).is_some() => return Some(Why::Status),
                Some(_) => return Some(if need_level(w, s).is_some() { Why::Level } else { Why::Learn }),
                None => {}
            }
            let targets = w.actions.as_ref().and_then(|a| a.spell(*id)).map_or(0x20, |r| r.targets);
            reach(w, s, targets, range(w, s))
        }
        Slot::Ability { id, .. } => {
            let Some(i) = ability_index(w, *id) else { return Some(Why::Learn) };
            if (0x200..0x400).contains(id) {
                let bit = (id - 0x200) as usize;
                if !w.commands_known.get(64 + bit / 8).is_some_and(|b| b & (1 << (bit % 8)) != 0) {
                    return Some(Why::Learn);
                }
            }
            if halted(w) {
                return Some(Why::Act);
            }
            if has(16) {
                return Some(Why::Amnesia);
            }
            match magic::ability_check(w, i) {
                Some(0x5c) => return Some(Why::Recast),
                Some(0x5f) => return Some(Why::Tp),
                Some(0x52) => return Some(Why::Engage),
                Some(0x58) => return Some(Why::Mp),
                Some(_) if magic::status_check(w).is_some() => return Some(Why::Status),
                Some(_) => return Some(if need_level(w, s).is_some() { Why::Level } else { Why::Learn }),
                None => {}
            }
            let targets = w.actions.as_ref().and_then(|a| a.abilities.get(i as usize)).map_or(0x20, |a| a.targets);
            reach(w, s, targets, range(w, s))
        }
        Slot::Item { id, .. } => {
            if item_count(w, *id) == 0 {
                return Some(Why::Empty);
            }
            if halted(w) {
                return Some(Why::Act);
            }
            if magic::status_check(w).is_some() {
                return Some(Why::Status);
            }
            reach(w, s, 1, None)
        }
        Slot::Attack if !engaged(w) && w.target.is_none() && !w.pad_cfg.engage => Some(Why::Target),
        Slot::Macro { .. } if w.macros.is_none() => Some(Why::Act),
        Slot::Gear { pieces, .. } => {
            if halted(w) {
                Some(Why::Act)
            } else if !pieces.is_empty() && gear_missing(w, pieces).len() == pieces.len() {
                Some(Why::Missing)
            } else {
                None
            }
        }
        Slot::Command { .. } | Slot::Misc { .. } if ranged(s) && ammo(w).is_none_or(|(_, n)| n == 0) => Some(Why::Ammo),
        _ => None,
    }
}

/// The level a spell or job ability needs on the main or sub job when that job has it but isn't high enough now
/// (level sync and caps included): the lowest such level. None when one of them can use it now, or neither has it.
pub fn need_level(w: &World, s: &Slot) -> Option<u8> {
    let st = w.stats.as_ref()?;
    let jobs = [st.main, st.sub];
    let need: Vec<(u8, u8)> = match s {
        Slot::Spell { id, .. } => {
            let r = w.actions.as_ref()?.spell(*id)?;
            jobs.iter()
                .filter_map(|&(j, _)| r.levels.get(j as usize).filter(|&&l| l > 0).map(|&l| (j, l.min(255) as u8)))
                .collect()
        }
        Slot::Ability { id, .. } if *id >= 0x200 => {
            let lv = super::book::ability_levels(*id);
            jobs.iter().filter_map(|&(j, _)| lv.iter().find(|(lj, _)| *lj == j).copied()).collect()
        }
        _ => return None,
    };
    let now = |j: u8| jobs.iter().find(|(x, _)| *x == j).map_or(0, |x| x.1);
    if need.is_empty() || need.iter().any(|&(j, l)| l <= now(j)) {
        return None;
    }
    need.iter().map(|x| x.1).min()
}

/// What we wear now, as a gear set's pieces.
pub fn current_gear(w: &World) -> Vec<(u8, u16)> {
    (0..16u8)
        .filter_map(|k| {
            let (b, i) = w.inv.equip.get(k as usize).copied().flatten()?;
            Some((k, w.inv.item(b, i)?))
        })
        .collect()
}

/// A gear set's pieces that are nowhere we can wear them from (the inventory, the wardrobes), by item id.
pub fn gear_missing(w: &World, pieces: &[(u8, u16)]) -> Vec<u16> {
    const WEAR: [u8; 9] = [0, 8, 10, 11, 12, 13, 14, 15, 16];
    let mut need: std::collections::HashMap<u16, u32> = std::collections::HashMap::new();
    for &(_, id) in pieces {
        *need.entry(id).or_default() += 1;
    }
    let mut out = Vec::new();
    for (&id, &n) in &need {
        let have: u32 = w
            .inv
            .slots
            .iter()
            .filter(|((bag, _), (item, _))| *item == id && WEAR.contains(bag))
            .map(|(_, (_, c))| *c)
            .sum();
        for _ in have..n {
            out.push(id);
        }
    }
    out
}

/// The equipment slots' names, by slot (0 Main .. 15 Back).
pub const GEAR_SLOTS: [&str; 16] = [
    "Main", "Sub", "Range", "Ammo", "Head", "Body", "Hands", "Legs", "Feet", "Neck", "Waist", "Ear 1", "Ear 2",
    "Ring 1", "Ring 2", "Back",
];

/// The pet bar's jobs: Beastmaster, Summoner, Puppetmaster (Dragoon's wyvern has no bar).
pub const PET_JOBS: [u8; 3] = [9, 15, 18];

/// The pet bar's actions while our pet is out (and our main job has one): the pet commands, and a Beastmaster's
/// Ready moves. A Summoner's Blood Pacts are in the Actions window's Ability Book.
pub fn pet_actions(w: &World) -> Vec<Slot> {
    let job = w.stats.as_ref().map_or(0, |s| s.main.0);
    if !PET_JOBS.contains(&job) || w.my_pet == 0 {
        return Vec::new();
    }
    let Some(a) = w.actions.as_ref() else { return Vec::new() };
    let mut rows = magic::ability_rows(w, 2);
    if job == 9 {
        rows.extend(magic::ability_rows(w, 0x12));
    }
    let mut seen = std::collections::HashSet::new();
    rows.into_iter()
        .filter_map(|i| a.abilities.get(i as usize))
        .filter(|x| x.id != 0 && x.sub == 0 && seen.insert(x.id))
        .map(|x| Slot::Ability { id: x.id, to: None })
        .collect()
}

/// A slot that shoots: the Misc Book's Ranged Attack, or a /ra (/range, /shoot, /throw) line.
fn ranged(s: &Slot) -> bool {
    match s {
        Slot::Misc { key } => key == "ranged",
        Slot::Command { line } => {
            let verb = line.trim().split_whitespace().next().unwrap_or("").to_ascii_lowercase();
            matches!(verb.as_str(), "/ra" | "/range" | "/shoot" | "/throw")
        }
        _ => false,
    }
}

/// The ammunition we wear (equipment slot 3) and how many of it we hold.
pub fn ammo(w: &World) -> Option<(u16, u32)> {
    let (b, i) = w.inv.equip.get(3).copied().flatten()?;
    let id = w.inv.item(b, i)?;
    Some((id, item_count(w, id)))
}

/// The count shown in a slot's corner, and whether it is running low: an item's, or the ammunition of a ranged slot.
pub fn count(w: &World, s: &Slot) -> Option<(u32, bool)> {
    match s {
        Slot::Item { id, .. } => {
            let n = item_count(w, *id);
            Some((n, n <= 3))
        }
        _ if ranged(s) => {
            let n = ammo(w).map_or(0, |a| a.1);
            Some((n, n <= 10))
        }
        _ => None,
    }
}

/// A spell's or ability's MP cost under our effects (none for the rest, or when it costs nothing).
pub fn mp_cost(w: &World, s: &Slot) -> Option<u16> {
    match s {
        Slot::Spell { id, .. } => magic::spell_mp_known(w, *id).filter(|&m| m > 0),
        Slot::Ability { id, .. } => {
            let a = w.actions.as_ref()?.abilities.get(ability_index(w, *id)? as usize)?;
            (magic::ability_kind(a.kind) == 6).then(|| magic::ability_mp(w, a.cost)).filter(|&m| m > 0)
        }
        _ => None,
    }
}

/// A spell's or ability's reach in yalms: the server's tables (assets/timeless), else a spell's DAT range.
fn range(w: &World, s: &Slot) -> Option<f32> {
    match s {
        Slot::Spell { id, .. } => super::book::range(0, *id).or_else(|| {
            let r = w.actions.as_ref()?.spell(*id)?;
            Some(crate::dat::actions::RANGES[(r.range & 0xf) as usize] as f32).filter(|&x| x > 0.0 && x < 255.0)
        }),
        Slot::Ability { id, .. } => super::book::range(1, *id),
        _ => None,
    }
}

/// Who the slot's action goes to now: Some(Some(id)) someone here, Some(None) someone picked when it is used, None
/// nobody (no target and it can't be ourselves). `targets`: the action's valid-target bits (1 ourselves).
fn aim(w: &World, s: &Slot, targets: u16) -> Option<Option<u32>> {
    let resolve = |tag: &str| textcmd::resolve(w, Some(tag), false, false, textcmd::Mode::Internal).map(|t| t.0);
    match target_tag(s) {
        None if targets == 1 => Some(Some(w.my_id)),
        None => resolve("<t>").or((targets & 1 != 0).then_some(w.my_id)).map(Some),
        Some("<me>") => Some(Some(w.my_id)),
        Some(t @ ("<t>" | "<bt>")) => resolve(t).map(Some),
        Some(t) if t.starts_with("<p") && t.len() == 4 => {
            let n: usize = t[2..3].parse().ok()?;
            w.party.slots().slots.get(n).cloned().flatten().map(|m| Some(m.id))
        }
        Some(_) => Some(None),
    }
}

/// Within `range` of us (as the server measures: straight-line distance less both bodies' sizes).
fn within(w: &World, t: u32, range: f32) -> bool {
    if t == w.my_id {
        return true;
    }
    let Some(e) = w.entities.get(&t) else { return true };
    (e.pos - w.pos).length() - (w.my_plate.hitbox + e.hitbox) <= range
}

fn reach(w: &World, s: &Slot, targets: u16, range: Option<f32>) -> Option<Why> {
    match aim(w, s, targets) {
        None => Some(Why::Target),
        Some(Some(t)) if range.is_some_and(|r| !within(w, t, r)) => Some(Why::Range),
        _ => None,
    }
}

/// The range ring: Some(true) when the slot's action goes to someone else here within its reach (the green edge).
pub fn in_range(w: &World, s: &Slot) -> Option<bool> {
    let targets = match s {
        Slot::Spell { id, .. } => w.actions.as_ref()?.spell(*id)?.targets,
        Slot::Ability { id, .. } => w.actions.as_ref()?.abilities.get(ability_index(w, *id)? as usize)?.targets,
        _ => return None,
    };
    let r = range(w, s)?;
    let t = aim(w, s, targets)??;
    (t != w.my_id).then(|| within(w, t, r))
}

/// Command lines the picker offers before the player's own.
const COMMANDS: [&str; 9] =
    ["/ra <t>", "/heal", "/check <t>", "/assist <t>", "/lockon", "/follow <t>", "/sit", "/map", "/dismount"];

/// The picker's rows for a tab: what the character can put on a slot now.
fn suggested(w:&World)->Vec<Slot>{
    let job=w.tl_bar.job;
    let mut slots=vec![Slot::Attack];
    let mut actions=choices(w,1);
    actions.retain(|s|!two_hour(w,s));
    let mut spells=choices(w,0);
    let priority=|s:&Slot|{
        let lv=match s{
            Slot::Ability{id,..}=>super::book::data().abilities.iter().find(|a|a.id==*id&&a.job==job).map(|a|a.level),
            Slot::Spell{id,..}=>super::book::data().spells.iter().find(|a|a.id==*id).and_then(|a|a.levels.iter().find(|e|e.0==job).map(|e|e.1)),
            _=>None,
        };
        (lv.is_none(),std::cmp::Reverse(lv.unwrap_or(0)))
    };
    actions.sort_by_cached_key(priority);
    spells.sort_by_cached_key(priority);
    // Mix action types so a large spell book cannot crowd out job or weapon skills.
    let mut groups=[actions.into_iter(),spells.into_iter(),choices(w,2).into_iter()];
    for _ in 0..6 {
        slots.extend(groups.iter_mut().filter_map(Iterator::next));
    }
    slots
}
pub fn choices(w: &World, tab: usize) -> Vec<Slot> {
    let ability = |rows: Vec<u16>| -> Vec<Slot> {
        let Some(a) = w.actions.as_ref() else { return Vec::new() };
        rows.into_iter()
            .filter_map(|i| a.abilities.get(i as usize))
            .filter(|x| x.id != 0 && x.sub == 0)
            .map(|x| Slot::Ability { id: x.id, to: None })
            .collect()
    };
    match tab {
        0 => magic::magic_rows(w, 0, false, 0).into_iter().map(|id| Slot::Spell { id, to: None }).collect(),
        1 => {
            // Job abilities, pet commands and the sub-lists' rows (Phantom Roll, Blood Pact ...); not traits (4),
            // weapon skills (3) or Monstrosity's moves (0x14).
            let mut rows = Vec::new();
            for ty in [1u16, 2].into_iter().chain(6..=0x17).filter(|&t| t != 0x14) {
                rows.extend(magic::ability_rows(w, ty));
            }
            let mut out = ability(rows);
            let mut seen = std::collections::HashSet::new();
            out.retain(|s| seen.insert(s.clone_key()));
            out
        }
        5 => suggested(w),
        6 => w.tl_bar.macros.iter().map(MacroDef::slot).collect(),
        2 => ability(magic::ability_rows(w, 3)),
        3 => {
            let mut seen = std::collections::HashSet::new();
            super::super::items::listed_at(w, true)
                .into_iter()
                .filter(|(_, s)| s.id != 0 && s.id != 0xffff && seen.insert(s.id))
                .map(|(_, s)| Slot::Item { id: s.id, to: None })
                .collect()
        }
        _ => {
            let mut seen = std::collections::HashSet::new();
            let recent = w.line_hist.recent();
            ARTISAN_LINKS.into_iter()
                .filter(|_| w.lua.takes("/artisan"))
                .map(|(line, _)| line)
                .chain(COMPANION_LINKS.into_iter().filter(|_| w.lua.takes("/cmgr")).map(|(line,_)| line))
                .chain(recent.iter().map(String::as_str).filter(|l| l.starts_with('/')))
                .chain(COMMANDS)
                .filter(|l| seen.insert(l.to_string()))
                .map(|l| Slot::Command { line: l.to_string() })
                .fold(vec![Slot::Attack], |mut v, s| {
                    v.push(s);
                    v
                })
        }
    }
}

impl Slot {
    /// A key that tells slots apart (for removing repeats).
    fn clone_key(&self) -> String {
        match self {
            Slot::Spell { id, .. } => format!("s{id}"),
            Slot::Ability { id, .. } => format!("a{id}"),
            Slot::Item { id, .. } => format!("i{id}"),
            Slot::Command { line } => format!("c{line}"),
            Slot::Attack => "attack".into(),
            Slot::Misc { key } => format!("m{key}"),
            Slot::Gear { name, .. } => format!("g{name}"),
            Slot::Macro { name, .. } => format!("x{name}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damaged_layout_recovers_only_from_supported_backups() {
        let dir = std::env::temp_dir().join(format!("tx68-layout-{}-{}", std::process::id(), now_secs()));
        std::fs::create_dir(&dir).unwrap();
        let p = dir.join("layout.json");
        let future = dir.join("future.json");
        let previous = dir.join("previous.json");
        std::fs::write(&p, b"{").unwrap();
        std::fs::write(&future, br#"{"version":99}"#).unwrap();
        std::fs::write(&previous, br#"{"version":5,"locked":true}"#).unwrap();
        let mut h = Hotbar::default();
        h.read_layout(&future, || panic!());
        assert!(h.layout_read_only() && h.unsaved() && !h.backup());
        let mut h = Hotbar::default();
        h.read_layout(&p, Vec::new);
        assert!(h.layout_read_only());
        let mut h = Hotbar::default();
        h.read_layout(&p, || vec![(future.clone(), 2), (previous.clone(), 1)]);
        assert!(h.locked && !h.unsaved() && h.recovery_note.is_some());
        assert!(serde_json::from_slice::<SaveFile>(&std::fs::read(&p).unwrap()).unwrap().locked);
        for e in std::fs::read_dir(&dir).unwrap() {
            let file = e.unwrap().path();
            if file.extension().unwrap().to_string_lossy().starts_with("bad-") {
                assert_eq!(std::fs::read(&file).unwrap(), b"{");
            }
            std::fs::remove_file(file).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn macros_save_update_their_slots_and_round_trip() {
        let mut h = Hotbar::default();
        let def = MacroDef {
            name: "Heal".into(),
            lines: vec!["/ma \"Cure\" <stpc>".into(), "/wait 3".into(), "".into()],
            icon: None,
        };
        assert_eq!(h.save_macro(None, MacroDef { name: " ".into(), ..def.clone() }), Err("Give the macro a name."));
        assert_eq!(
            h.save_macro(None, MacroDef { lines: vec!["".into()], ..def.clone() }),
            Err("Write at least one line.")
        );
        h.save_macro(None, def.clone()).unwrap();
        assert_eq!(h.macros[0].lines.len(), 2, "trailing empty lines go");
        h.set(0, 3, Some(h.macros[0].slot()));
        // Renamed and changed: the list entry and the slot follow.
        let new = MacroDef {
            name: "Big Heal".into(),
            lines: vec!["/ma \"Cure III\" <stpc>".into()],
            icon: Some("sp_cure3".into()),
        };
        h.save_macro(Some("Heal"), new.clone()).unwrap();
        assert_eq!(h.macros, vec![new.clone()]);
        assert_eq!(h.bars[0][3], Some(new.slot()));
        assert_eq!(
            h.save_macro(None, MacroDef { name: "Big Heal".into(), ..def }),
            Err("Another macro has that name.")
        );
        // The save file keeps the list and the slot.
        let text = serde_json::to_string(&h.file()).unwrap();
        let mut back = Hotbar::default();
        back.load(serde_json::from_str(&text).unwrap());
        assert_eq!(back.macros, vec![new.clone()]);
        assert_eq!(back.bars[0][3], Some(new.slot()));
        back.delete_macro("Big Heal");
        assert!(back.macros.is_empty());
        assert_eq!(back.bars[0][3], Some(new.slot()), "a slot keeps its copy");
    }

    #[test]
    fn keys_and_modifiers() {
        let none = egui::Modifiers::default();
        let ctrl = egui::Modifiers { ctrl: true, ..Default::default() };
        let alt = egui::Modifiers { alt: true, ..Default::default() };
        let shift = egui::Modifiers { shift: true, ..Default::default() };
        let both = egui::Modifiers { ctrl: true, alt: true, ..Default::default() };
        assert_eq!(key_slot(egui::Key::Num1, none), Some((0, 0)));
        assert_eq!(key_slot(egui::Key::Num0, ctrl), Some((1, 9)));
        assert_eq!(key_slot(egui::Key::Equals, alt), Some((2, 11)));
        assert_eq!(key_slot(egui::Key::Minus, none), Some((0, 10)));
        // Shift types ("!"), Ctrl+Alt is AltGr on some layouts: neither is a slot.
        assert_eq!(key_slot(egui::Key::Num1, shift), None);
        assert_eq!(key_slot(egui::Key::Num1, both), None);
        assert_eq!(key_slot(egui::Key::A, none), None);
        assert_eq!(label(0, 0), "1");
        assert_eq!(label(1, 10), "C-");
        assert_eq!(label(2, 11), "A=");
    }

    #[test]
    fn save_file_round_trip() {
        let mut h = Hotbar { owner: String::new(), job: 1, ..Default::default() };
        h.shared_on = [false, true, false];
        h.set(0, 0, Some(Slot::Spell { id: 1, to: None }));
        h.set(1, 4, Some(Slot::Ability { id: 0x200 + 35, to: None }));
        h.set(2, 11, Some(Slot::Item { id: 4112, to: None }));
        h.set(0, 1, Some(Slot::Command { line: "/ja \"Provoke\" <t>".into() }));
        let text = serde_json::to_string(&h.file()).unwrap();
        assert!(text.contains("\"kind\":\"spell\""));
        let mut back = Hotbar { job: 1, ..Default::default() };
        back.load(serde_json::from_str(&text).unwrap());
        assert_eq!(back.shared_on, [false, true, false]);
        assert_eq!(back.bars[0][0], Some(Slot::Spell { id: 1, to: None }));
        assert_eq!(back.bars[1][4], Some(Slot::Ability { id: 0x223, to: None }));
        assert_eq!(back.bars[2][11], Some(Slot::Item { id: 4112, to: None }));
        assert_eq!(back.bars[0][1], Some(Slot::Command { line: "/ja \"Provoke\" <t>".into() }));
        assert_eq!(back.bars[0][2], None);
        // Version 1 (one set of bars) loads as shared bars.
        let mut old = Hotbar::default();
        old.load(serde_json::from_str(r#"{"version":1,"bars":[[{"kind":"spell","id":5}]]}"#).unwrap());
        assert_eq!(old.shared_on, [true; BARS]);
        assert_eq!(old.bars[0][0], Some(Slot::Spell { id: 5, to: None }));
    }

    #[test]
    fn bars_follow_the_main_job() {
        let mut h = Hotbar { job: 1, ..Default::default() };
        h.shared_on[2] = true;
        h.set(0, 0, Some(Slot::Spell { id: 1, to: None }));
        h.set(2, 0, Some(Slot::Item { id: 9, to: None }));
        h.set_job(3);
        // This job's bar 1 is its own (new: Attack first); the shared Alt bar stays.
        assert_eq!(h.bars[0][0], Some(Slot::Attack));
        assert_eq!(h.bars[2][0], Some(Slot::Item { id: 9, to: None }));
        h.set(0, 0, Some(Slot::Spell { id: 2, to: None }));
        h.set_job(1);
        assert_eq!(h.bars[0][0], Some(Slot::Spell { id: 1, to: None }));
        // Shared: an empty shared bar takes what the job's bar showed; back to the job's, it keeps its own.
        h.toggle_shared(0);
        assert!(h.shared_on[0]);
        assert_eq!(h.bars[0][0], Some(Slot::Spell { id: 1, to: None }));
        h.set_job(3);
        assert_eq!(h.bars[0][0], Some(Slot::Spell { id: 1, to: None }));
        h.toggle_shared(0);
        assert_eq!(h.bars[0][0], Some(Slot::Spell { id: 2, to: None }));
        assert_eq!(job_name(1), "WAR");
    }

    #[test]
    fn protected_rows_keep_slots_and_exclude_suggestions() {
        let mut h=Hotbar::default();
        h.set_job(1);
        h.set(0,2,Some(Slot::Attack));
        let old=h.bars[0].clone();
        h.looks[0].protected=true;
        h.set(0,2,None);
        h.swap((0,2),(1,2));
        h.toggle_shared(0);
        assert_eq!(old,h.bars[0]);
        assert!(!h.can_undo());
        assert!(h.layout_preview(&[Slot::Spell{id:23,to:None}]).iter().all(|(b,_,_)| *b!=0));
        for (cmd,label) in COMPANION_LINKS { assert_eq!(artisan_label(cmd),Some(label)); }
    }

    #[test]
    fn suggested_layout_preserves_targets_shared_hidden_locked_and_other_jobs() {
        let mut h=Hotbar::default();
        h.set_job(1);
        h.shared_on=[false,true,false];
        h.looks[2].show=2;
        h.set(0,1,Some(Slot::Spell{id:1,to:Some("<me>".into())}));
        let choices:Vec<_>=(1..=15).map(|id|Slot::Spell{id,to:None}).collect();
        let plan=h.layout_preview(&choices);
        assert_eq!(plan.len(),8);
        assert_eq!(plan[0],(0,2,choices[1].clone()));
        h.add_layout(&choices);
        assert_eq!(h.bars[0][1],Some(Slot::Spell{id:1,to:Some("<me>".into())}));
        assert_eq!(h.layout_preview(&choices).len(),2);
        h.locked=true;
        assert!(h.layout_preview(&choices).is_empty());
        h.set_job(2);
        assert!(h.bars[0][2].is_none());
    }

    #[test]
    fn new_jobs_start_with_attack() {
        let mut h = Hotbar::default();
        h.set_job(1);
        assert_eq!(h.bars[0][0], Some(Slot::Attack));
        // Cleared, it stays cleared, also through the save file.
        h.set(0, 0, None);
        h.set_job(2);
        h.set_job(1);
        assert_eq!(h.bars[0][0], None);
        let text = serde_json::to_string(&h.file()).unwrap();
        assert!(text.contains("\"kind\":\"attack\""));
        let mut back = Hotbar::default();
        back.load(serde_json::from_str(&text).unwrap());
        back.set_job(1);
        assert_eq!(back.bars[0][0], None);
        back.set_job(2);
        assert_eq!(back.bars[0][0], Some(Slot::Attack));
    }

    #[test]
    fn locked_bars_refuse_changes() {
        let mut h = Hotbar { job: 1, ..Default::default() };
        h.set(0, 0, Some(Slot::Spell { id: 1, to: None }));
        h.locked = true;
        h.set(0, 1, Some(Slot::Spell { id: 2, to: None }));
        h.set(0, 0, None);
        h.swap((0, 0), (1, 0));
        h.toggle_shared(0);
        assert_eq!(h.bars[0][0], Some(Slot::Spell { id: 1, to: None }));
        assert_eq!(h.bars[0][1], None);
        assert!(!h.shared_on[0]);
        let text = serde_json::to_string(&h.file()).unwrap();
        let mut back = Hotbar { job: 1, ..Default::default() };
        back.load(serde_json::from_str(&text).unwrap());
        assert!(back.locked && !back.reset_place);
    }

    #[test]
    fn swap_and_set() {
        let mut h = Hotbar { job: 1, ..Default::default() };
        h.set(0, 0, Some(Slot::Spell { id: 1, to: None }));
        h.swap((0, 0), (2, 5));
        assert_eq!(h.bars[0][0], None);
        assert_eq!(h.bars[2][5], Some(Slot::Spell { id: 1, to: None }));
        h.set(2, 5, None);
        assert_eq!(h.bars[2][5], None);
    }

    #[test]
    fn pages_keep_their_own_slots() {
        let mut h = Hotbar { job: 1, ..Default::default() };
        h.set(0, 0, Some(Slot::Spell { id: 1, to: None }));
        h.set_page(0, 1);
        assert_eq!(h.bars[0][0], None);
        h.set(0, 0, Some(Slot::Spell { id: 2, to: None }));
        h.set_page(0, 0);
        assert_eq!(h.bars[0][0], Some(Slot::Spell { id: 1, to: None }));
        // Through the file, with the page shown and the looks.
        h.set_page(0, 1);
        h.looks[1] = BarLook { protected: false, cols: 4, show: 1, keys: None };
        h.scale = 1.25;
        let text = serde_json::to_string(&h.file()).unwrap();
        let mut back = Hotbar { job: 1, ..Default::default() };
        back.load(serde_json::from_str(&text).unwrap());
        assert_eq!(back.page[0], 1);
        assert_eq!(back.bars[0][0], Some(Slot::Spell { id: 2, to: None }));
        assert_eq!(back.looks[1], BarLook { protected: false, cols: 4, show: 1, keys: None });
        assert_eq!(back.scale, 1.25);
        // A version 3 file (no pages): its rows are each bar's first page.
        let mut old = Hotbar { job: 1, ..Default::default() };
        old.load(
            serde_json::from_str(
                r#"{"version":3,"shared_on":[true,true,true],"bars":[[],[{"kind":"spell","id":7}],[{"kind":"item","id":9}]]}"#,
            )
            .unwrap(),
        );
        assert_eq!(old.bars[1][0], Some(Slot::Spell { id: 7, to: None }));
        assert_eq!(old.bars[2][0], Some(Slot::Item { id: 9, to: None }));
        assert_eq!(old.looks[0], BarLook::default());
        assert_eq!(old.opacity, 1.0);
    }

    #[test]
    fn add_copy_and_targets() {
        let mut h = Hotbar { job: 1, ..Default::default() };
        h.set_job(3);
        // Slot 1 holds Attack: the next empty one is slot 2.
        assert_eq!(h.add_next(Slot::Spell { id: 1, to: None }), Some((0, 1)));
        h.copy((0, 1), (2, 3));
        assert_eq!(h.bars[0][1], h.bars[2][3]);
        h.set_target(0, 1, Some("<st>".into()));
        assert_eq!(target_tag(h.bars[0][1].as_ref().unwrap()), Some("<st>"));
        let text = serde_json::to_string(&h.file()).unwrap();
        assert!(text.contains("\"to\":\"<st>\""));
        // Another job's own bar, at the same place.
        assert!(h.copy_to_job(0, 1, 5));
        assert_eq!(h.job_slot(5, 0, 1), h.bars[0][1].as_ref());
        assert_eq!(h.job_slot(5, 0, 0), Some(&Slot::Attack));
        h.shared_on[2] = true;
        assert!(!h.copy_to_job(2, 3, 5));
        // A gear set keeps its pieces.
        h.set(1, 0, Some(Slot::Gear { name: "Nuke".into(), pieces: vec![(4, 12345), (13, 1), (14, 1)] }));
        let text = serde_json::to_string(&h.file()).unwrap();
        let mut back = Hotbar { job: 3, ..Default::default() };
        back.load(serde_json::from_str(&text).unwrap());
        assert_eq!(
            back.bars[1][0],
            Some(Slot::Gear { name: "Nuke".into(), pieces: vec![(4, 12345), (13, 1), (14, 1)] })
        );
        assert_eq!(key_text(1, 2), "Ctrl+3");
        h.locked = true;
        assert_eq!(h.add_next(Slot::Attack), None);
    }

    #[test]
    fn key_sets_rebind_bars() {
        let none = egui::Modifiers::default();
        let shift = egui::Modifiers { shift: true, ..Default::default() };
        let ctrl = egui::Modifiers { ctrl: true, ..Default::default() };
        let mut looks = [BarLook::default(); BARS];
        looks[1].keys = Some(4);
        looks[2].keys = Some(3);
        assert_eq!(key_slot_with(&looks, egui::Key::F3, none), Some((1, 2)));
        assert_eq!(key_slot_with(&looks, egui::Key::Num5, shift), Some((2, 4)));
        // Ctrl + the number row is nobody's now.
        assert_eq!(key_slot_with(&looks, egui::Key::Num5, ctrl), None);
        assert_eq!(key_slot_with(&looks, egui::Key::Num5, none), Some((0, 4)));
        assert_eq!(label_of(4, 11), "F12");
        assert_eq!(label_of(5, 0), "CF1");
        assert_eq!(label_of(3, 10), "S-");
        assert_eq!(key_text_of(5, 1), "Ctrl+F2");
        assert_eq!(key_text_of(NO_KEYS, 1), "");
        looks[0].keys = Some(NO_KEYS);
        assert_eq!(key_slot_with(&looks, egui::Key::Num1, none), None);
    }

    #[test]
    fn export_import_round_trip() {
        for data in [&b""[..], b"a", b"ab", b"abc", b"abcd", &[0xff, 0x00, 0x7f, 0x80, 0x10][..]] {
            assert_eq!(unb64(&b64(data)).as_deref(), Some(data));
        }
        let mut h = Hotbar { job: 1, ..Default::default() };
        h.set(0, 0, Some(Slot::Spell { id: 1, to: Some("<p1>".into()) }));
        h.set_page(2, 2);
        h.set(2, 11, Some(Slot::Gear { name: "TP".into(), pieces: vec![(0, 16535)] }));
        h.shared_on[1] = true;
        h.set(1, 3, Some(Slot::Command { line: "/ma \"Cure\" <stpc>".into() }));
        let code = h.export(false).unwrap();
        assert!(code.starts_with("TLXI1."));
        let mut other = Hotbar { job: 4, ..Default::default() };
        other.set_job(4);
        assert_eq!(other.import_replace(&code), Ok(3));
        assert_eq!(other.bars[0][0], Some(Slot::Spell { id: 1, to: Some("<p1>".into()) }));
        other.set_page(2, 2);
        assert_eq!(other.bars[2][11], Some(Slot::Gear { name: "TP".into(), pieces: vec![(0, 16535)] }));
        assert!(other.import_replace("hello").is_err());
        assert!(other.import_replace(&code[..code.len() / 2]).is_err());
        other.locked = true;
        assert!(other.import_replace(&code).is_err());
        other.locked = false;
        other.clear_job();
        other.set_page(2, 2);
        assert_eq!(other.bars[2][11], None);
        assert_eq!(other.bars[0][0], None);
    }

    #[test]
    fn taken_buttons_stay_taken_until_let_go() {
        use super::super::super::gamepad::{bit, slot};
        let (lt, a, x) = (bit(slot::MACRO_CTRL), bit(slot::CONFIRM), bit(slot::MENU));
        // LT + A: the bar takes both.
        let (t, m) = keep_taken(0, lt | a, lt | a);
        assert_eq!(t, lt | a);
        // LT let go first, A still held: the bar takes nothing new, but A stays its (no confirm for the game).
        let (t, m) = keep_taken(m, 0, a);
        assert_eq!(t, a);
        // A let go: nothing is held back any more.
        let (t, m) = keep_taken(m, 0, 0);
        assert_eq!((t, m), (0, 0));
        // A pressed again on its own: the game's.
        let (t, _) = keep_taken(m, 0, a);
        assert_eq!(t, 0);
        // A button pressed after the trigger was let go isn't held back (only the ones the bar took).
        let (_, m) = keep_taken(0, lt | a, lt | a);
        let (t, _) = keep_taken(m, 0, a | x);
        assert_eq!(t, a);
    }

    #[test]
    fn expanded_targeting_waits_for_release_then_accepts_new_presses() {
        use super::super::super::gamepad::{bit, slot};
        let triggers = bit(slot::MACRO_CTRL) | bit(slot::MACRO_ALT);
        let confirm = bit(slot::CONFIRM);
        let (_, held) = keep_taken(0, triggers | confirm, triggers | confirm);
        let (taken, held) = keep_taken(held, triggers, triggers | confirm);
        assert_eq!(taken, triggers | confirm);
        let (_, held) = keep_taken(held, triggers, triggers);
        assert_eq!(keep_taken(held, triggers, triggers | confirm).0, triggers);
    }

    #[test]
    fn cross_views_follow_the_triggers() {
        // One trigger: its own eight.
        assert_eq!(view_of(true, false, Some(0), None, 0), 0);
        assert_eq!(view_of(false, true, Some(1), None, 0), 1);
        // Both, one then the other: the expanded eight of the one held first.
        assert_eq!(view_of(true, true, Some(0), None, 0), 2);
        assert_eq!(view_of(true, true, Some(1), None, 0), 3);
        // Double-tap mode: both held stays the first's; a double tap opens its expanded eight.
        assert_eq!(view_of(true, true, Some(0), None, 1), 0);
        assert_eq!(view_of(false, true, Some(1), Some(1), 1), 3);
        // Off: never expanded.
        assert_eq!(view_of(true, true, Some(1), None, 2), 1);
    }

    #[test]
    fn pad_slots_start_from_the_keyboard_bars() {
        let mut bars: Bars = Default::default();
        bars[1][0] = Some(Slot::Attack);
        bars[2][7] = Some(Slot::Command { line: "/heal".into() });
        let mut j = PadJob::from_bars(&bars);
        assert_eq!(j.get(0, 0), Some(&Slot::Attack));
        assert_eq!(j.get(1, 7), Some(&Slot::Command { line: "/heal".into() }));
        assert_eq!(j.get(2, 0), None);
        j.set = 1;
        assert_eq!(j.get(0, 0), None);
        j.put(3, 2, Some(Slot::Attack));
        assert_eq!(j.ex[10], Some(Slot::Attack));
        // A short row from the file is padded.
        let t = PadJob { sets: vec![vec![None; 3]], ex: vec![], set: 9 }.tidy();
        assert_eq!((t.sets.len(), t.sets[0].len(), t.ex.len(), t.set), (PAD_SETS, PAD_SLOTS, PAD_SLOTS, PAD_SETS - 1));
    }
}

#[cfg(test)]
mod review68 {
    use super::*;
    fn spell(id: u16) -> Slot { Slot::Spell { id: id as _, to: None } }
    fn bars() -> Hotbar { Hotbar { job: 1, ..Default::default() } }
    fn press(h: &Hotbar, bar: usize, action: Slot) -> PendingPress {
        PendingPress { bar, slot: 0, job: h.job, layer: h.layer(bar), at: Instant::now(),
            action, over: Some("<p1>".into()), target: Some(42), zone: Some(100), actor: 17 }
    }

    #[test]
    fn fill_then_confirm_replace_preserves_other_sets_expanded_and_blanks() {
        let mut h = bars();
        h.pad_job().put(0, 0, Some(spell(101)));
        h.pad_job().set = 2;
        h.pad_job().put(0, 0, Some(spell(102)));
        h.pad_job().put(0, 1, Some(spell(103)));
        h.pad_job().put(2, 0, Some(spell(104)));
        h.set(1, 0, Some(spell(10)));
        h.set(2, 0, Some(spell(11)));
        assert_eq!(h.copy_preview(), (2, 1, 1));
        assert_eq!(h.pad_from_keyboard(false), 1);
        assert_eq!(h.pad_job().get(0, 0), Some(&spell(102)));
        assert_eq!(h.pad_job().get(1, 0), Some(&spell(11)));
        assert_eq!(h.pad_from_keyboard(true), 0);
        h.set(1, 0, Some(spell(12)));
        assert!(!h.replacing_pad());
        assert_eq!(h.pad_from_keyboard(true), 0);
        assert_eq!(h.pad_from_keyboard(true), 1);
        assert_eq!(h.pad_job().get(0, 0), Some(&spell(12)));
        assert_eq!(h.pad_job().get(0, 1), Some(&spell(103)));
        assert_eq!(h.pad_job().get(2, 0), Some(&spell(104)));
        let mut restored = bars();
        restored.load(serde_json::from_str(&serde_json::to_string(&h.file()).unwrap()).unwrap());
        assert_eq!(h.pad_job(), restored.pad_job());
        h.pad_job().set = 0;
        assert_eq!(h.pad_job().get(0, 0), Some(&spell(101)));
    }

    #[test]
    fn queue_and_confirmation_follow_original_context_only() {
        let mut h = bars();
        h.set(0, 0, Some(spell(1)));
        h.queued = Some(press(&h, 0, spell(1)));
        h.armed = Some(press(&h, 0, spell(1)));
        h.set(0, 1, Some(spell(4)));
        assert!(h.queued.as_ref().unwrap().matches_slot(&h, Some(&spell(1))));
        assert!(!h.queued.as_ref().unwrap().matches_slot(&h, Some(&spell(2))));
        h.set(0, 0, Some(spell(2)));
        assert!(h.queued.is_none() && h.armed.is_none());
        h.queued = Some(press(&h, 0, spell(2)));
        h.armed = Some(press(&h, 0, spell(2)));
        h.set_page(0, 1);
        assert!(h.queued.is_none() && h.armed.is_none());
        h.pad_job().put(0, 0, Some(spell(1)));
        h.queued = Some(press(&h, PAD_BAR, spell(1)));
        h.pad_job().set = 2;
        assert!(!h.queued.as_ref().unwrap().matches_slot(&h, Some(&spell(1))));
        h.set_job(3);
        assert!(h.queued.is_none());
    }

    #[test]
    fn last_keyboard_and_expanded_slots_keep_party_subtargets() {
        let mut h = bars();
        let action = Slot::Spell { id: 1, to: Some("<stpt>".into()) };
        h.set(2, SLOTS - 1, Some(action.clone()));
        for first in 0..=1 {
            let view = view_of(true, true, Some(first), None, 0);
            h.pad_job().put(view, 7, Some(action.clone()));
        }
        let mut restored = bars();
        restored.load(serde_json::from_str(&serde_json::to_string(&h.file()).unwrap()).unwrap());
        assert_eq!(restored.bars[2][SLOTS - 1].as_ref(), Some(&action));
        for view in [2, 3] {
            assert_eq!(restored.pad_job().get(view, 7), Some(&action));
        }
    }

    #[test]
    fn all_eighty_pad_slots_survive_job_round_trip_and_reload() {
        let mut h = bars();
        for set in 0..4 {
            h.pad_job().set=set;
            for view in 0..2 {
                for k in 0..8 {
                    h.pad_job().put(view,k,Some(spell((1+set*16+view*8+k) as u16)));
                }
            }
        }
        for view in 2..4 {
            for k in 0..8 {
                h.pad_job().put(view,k,Some(spell((49+view*8+k) as u16)));
            }
        }
        let expected=h.pad_job().clone();
        h.set_job(3);
        h.pad_job().put(1,1,Some(spell(100)));
        let mut restored=bars();
        restored.load(serde_json::from_str(&serde_json::to_string(&h.file()).unwrap()).unwrap());
        assert_eq!(*restored.pad_job(),expected);
        restored.set_job(3);
        assert_eq!(restored.pad_job().get(1,1),Some(&spell(100)));
    }
}
