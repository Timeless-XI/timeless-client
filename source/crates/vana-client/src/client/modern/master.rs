//! Timeless XI: the master inventory (owner 2026-12-11, the "Inventory ideas" canvas's Streamlined boards): one window
//! for every bag in the Timeless interface, in place of the Items and Storage windows. The bags down the left with
//! their room (All, the carried bags, the wardrobes, the Mog House bags, Artisan's crafting storage to look at), one
//! row per item with where it is and how many, search across them all (names, jobs, levels, slots, stats, in:bag),
//! filters, groups, pins, and the moves: Gather, Move to, Move all, a bag's Fill with / Empty / Home for, Put away and
//! Tidy. Moves go one at a time (c2s 0x029, the send gate's pace), each waiting for the server, and stop when a bag is
//! full; equipped and pinned items never move. The Mog House bags move only at home or at a moogle.

use super::super::items::{self as gitems, Win};
use super::super::{World, favs};
use super::{Panels, Title};
use crate::audio::Ui as Se;
use crate::inventory::Slot;
use egui::{Align2, Color32, FontFamily, FontId, Id, Order, Pos2, Rect, Sense, Ui, pos2, vec2};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::time::{Duration, Instant};

/// The panel's id.
pub(super) const WIDTH: f32 = LEFT_W + MID_W + RIGHT_W + 60.0;

pub(super) fn item_tabs(ui: &mut egui::Ui, m: &super::Modern, keys: bool) -> bool {
    ui.horizontal(|ui| {
        let inventory = super::field_journal::chapter(ui, m, "Inventory", "icons/items", !keys);
        let key_items = super::field_journal::chapter(ui, m, "Key Items", "icons/key", keys);
        if keys { inventory } else { key_items }
    }).inner
}

pub const PANEL: &str = "tl_master";
/// Artisan's crafting storage as a "bag" (not a container: looked at, never moved).
pub const ARTISAN: u8 = 200;
/// How long a sent move may wait for the server before the queue goes on without it.
const PATIENCE: Duration = Duration::from_secs(6);

/// The bags in their column's order: container, name, section.
const BAGS: [(u8, &str, Section); 15] = [
    (0, "Inventory", Section::Carried),
    (5, "Satchel", Section::Carried),
    (6, "Sack", Section::Carried),
    (7, "Case", Section::Carried),
    (8, "Wardrobe 1", Section::Wardrobes),
    (10, "Wardrobe 2", Section::Wardrobes),
    (11, "Wardrobe 3", Section::Wardrobes),
    (12, "Wardrobe 4", Section::Wardrobes),
    (13, "Wardrobe 5", Section::Wardrobes),
    (14, "Wardrobe 6", Section::Wardrobes),
    (15, "Wardrobe 7", Section::Wardrobes),
    (16, "Wardrobe 8", Section::Wardrobes),
    (1, "Safe", Section::Home),
    (9, "Safe 2", Section::Home),
    (2, "Storage", Section::Home),
];
/// The Mog Locker goes with the Mog House bags (its lease shows as its size).
const LOCKER: (u8, &str, Section) = (4, "Locker", Section::Home);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    Carried,
    Wardrobes,
    Home,
}

/// A container's short name.
pub fn bag_name(c: u8) -> &'static str {
    if c == ARTISAN {
        return "Artisan";
    }
    if c == LOCKER.0 {
        return LOCKER.1;
    }
    BAGS.iter().find(|b| b.0 == c).map_or("Bag", |b| b.1)
}

/// What an item is, for the groups, the chips, Move all, Fill with and the bag homes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Gear,
    Usable,
    Scrolls,
    Crystals,
    Materials,
    Furnishings,
    Other,
}

pub const KINDS: [Kind; 7] =
    [Kind::Gear, Kind::Usable, Kind::Scrolls, Kind::Crystals, Kind::Materials, Kind::Furnishings, Kind::Other];

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Gear => "Gear",
            Kind::Usable => "Usable",
            Kind::Scrolls => "Scrolls",
            Kind::Crystals => "Crystals",
            Kind::Materials => "Materials",
            Kind::Furnishings => "Furnishings",
            Kind::Other => "Other",
        }
    }
    fn colour(self) -> Color32 {
        match self {
            Kind::Gear => Color32::from_rgb(0x7f, 0xb3, 0xd5),
            Kind::Usable => Color32::from_rgb(0x6f, 0xcf, 0x97),
            Kind::Scrolls => Color32::from_rgb(0xe9, 0xd3, 0x7a),
            Kind::Crystals => Color32::from_rgb(0xb3, 0x8c, 0xff),
            Kind::Materials => Color32::from_rgb(0xa3, 0xa3, 0x80),
            Kind::Furnishings => Color32::from_rgb(0xd9, 0x8f, 0x6a),
            Kind::Other => Color32::from_rgb(0x9a, 0xa3, 0xb5),
        }
    }
    fn index(self) -> usize {
        KINDS.iter().position(|k| *k == self).unwrap_or(6)
    }
}

/// An item's kind from its record (item type +8; usable scrolls by name).
fn kind_of(it: &crate::dat::items::Item) -> Kind {
    match it.item_type {
        4 | 5 => Kind::Gear,
        7 if it.name.starts_with("Scroll of") || it.name.starts_with("Scroll Of") => Kind::Scrolls,
        7 | 13 => Kind::Usable,
        8 => Kind::Crystals,
        1 | 3 | 11 => Kind::Materials,
        10 | 12 | 14 => Kind::Furnishings,
        _ => Kind::Other,
    }
}

/// The filter chips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chip {
    All,
    Gear,
    Wearable,
    Usable,
    Crystals,
    Materials,
    RareEx,
    New,
    Split,
}

const CHIPS: [(Chip, &str); 9] = [
    (Chip::All, "All"),
    (Chip::Gear, "Gear"),
    (Chip::Wearable, "Wearable"),
    (Chip::Usable, "Usable"),
    (Chip::Crystals, "Crystals"),
    (Chip::Materials, "Materials"),
    (Chip::RareEx, "Rare/Ex"),
    (Chip::New, "New"),
    (Chip::Split, "Split"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortBy {
    Type,
    Name,
    Count,
    Newest,
}

const SORTS: [(SortBy, &str); 4] =
    [(SortBy::Type, "Type"), (SortBy::Name, "Name"), (SortBy::Count, "Count"), (SortBy::Newest, "Newest")];

/// One move of the queue: `n` of the stack in slot `index` of `from` (item `id`) to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    pub from: u8,
    pub to: u8,
    pub index: u8,
    pub id: u16,
    pub n: u32,
}

/// A question over the list: Put away's or Tidy's preview, or a Move all / Fill with / Empty about to run.
#[derive(Clone, Debug)]
pub struct Plan {
    pub title: String,
    /// Lines: what, how many, where.
    pub lines: Vec<(String, u32, String)>,
    pub moves: Vec<Move>,
    /// Containers sorted afterwards (stacks merged), and Tidy's own sorts.
    pub sorts: Vec<u8>,
    pub foot: Option<String>,
    pub tidy: bool,
    pub details: bool,
}

/// A right-click menu: on an item (its id) or a bag, at a point; its open submenu path.
#[derive(Clone, Debug)]
pub struct Menu {
    pub on: MenuOn,
    pub at: Pos2,
    pub path: Vec<usize>,
}

#[derive(Clone, Copy, Debug)]
pub enum MenuOn {
    Item(u16),
    Bag(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pane { Items, Bags, Filters }

impl Master {
    pub fn toggle_filters(&mut self) {
        self.pane = if self.pane == Pane::Filters { Pane::Items } else { Pane::Filters };
    }

    pub fn begin_pad_search(&mut self) {
        self.pad_search = Some(self.search.clone());
        self.pane = Pane::Items;
        self.finding = true;
    }

    fn browse(&mut self, key: egui::Key, bags: &[u8]) -> bool {
        use egui::Key::*;
        let next = match (self.pane, key) {
            (Pane::Items, ArrowLeft) if self.column == 0 => Pane::Bags,
            (Pane::Items, ArrowUp) if self.top_row => Pane::Filters,
            (Pane::Items, ArrowRight) if !self.grid || self.column + 1 == self.columns => Pane::Items,
            (Pane::Bags, ArrowUp | ArrowDown | PageUp | PageDown) => {
                // Same order as the sidebar, including All and the read-only Artisan bag.
                let choices: Vec<_> = std::iter::once(None).chain(bags.iter().copied().map(Some))
                    .chain([Some(ARTISAN)]).collect();
                let at = choices.iter().position(|b| *b == self.bag).unwrap_or(0);
                let delta = match key { ArrowUp => -1, ArrowDown => 1, PageUp => -6, _ => 6 };
                self.bag = choices[at.saturating_add_signed(delta).min(choices.len()-1)];
                self.reset_cursor();
                Pane::Bags
            }
            (Pane::Filters, ArrowLeft | ArrowRight | ArrowDown | ArrowUp) => {
                let at = CHIPS.iter().position(|(c,_)| *c == self.chip).unwrap_or(0);
                let here = self.chip_centers[at];
                // Follow the rendered rows even when a different font or scale moves a chip.
                let neighbor = self.chip_centers.iter().enumerate().filter_map(|(i, &p)| {
                    let delta = p - here;
                    let score = match key {
                        ArrowLeft if delta.x < 0. && delta.y.abs() < 1. => -delta.x,
                        ArrowRight if delta.x > 0. && delta.y.abs() < 1. => delta.x,
                        ArrowUp if delta.y < -1. => -delta.y * MID_W + delta.x.abs(),
                        ArrowDown if delta.y > 1. => delta.y * MID_W + delta.x.abs(),
                        _ => return None,
                    };
                    Some((i, score))
                }).min_by(|a,b| a.1.total_cmp(&b.1));
                if let Some((i,_)) = neighbor {
                    self.chip = CHIPS[i].0;
                    self.reset_cursor();
                    Pane::Filters
                } else if key == ArrowDown {
                    Pane::Items
                } else {
                    Pane::Filters
                }
            }
            (Pane::Bags, Enter | Escape | ArrowRight) |
            (Pane::Filters, Enter | Escape) => Pane::Items,
            (Pane::Bags, ArrowLeft) => Pane::Bags,
            _ => return false,
        };
        self.pane = next;
        true
    }

    fn reset_cursor(&mut self) {
        self.sel = None;
        self.step = 0;
        self.scroll_to_top = true;
    }
}

/// The window's state while it is open.
pub struct Master {
    /// The bag shown: None for All.
    pub bag: Option<u8>,
    pub search: String,
    pub finding: bool,
    pane: Pane,
    chip_centers: [Pos2; CHIPS.len()],
    top_row: bool,
    column: usize,
    columns: usize,
    pub pad_search: Option<String>,
    step: isize,
    pub chip: Chip,
    pub sort: SortBy,
    pub sort_open: bool,
    pub folded: BTreeSet<Kind>,
    pub sel: Option<u16>,
    pub grid: bool,
    pub queue: VecDeque<Move>,
    pub pending: Option<(Move, u32, Instant)>,
    pub sort_after: BTreeSet<u8>,
    pub menu: Option<Menu>,
    option_row: usize,
    option_parent: Option<usize>,
    option_key: Option<egui::Key>,
    pub plan: Option<Plan>,
    pub homes_open: bool,
    /// Opened over the retail storage view (a moogle, the Mog House): its bag, and Escape closes that view too.
    pub from_store: Option<u8>,
    pub(super) return_menu: Option<usize>,
    pub note: Option<(String, Instant)>,
    /// When each item id was first seen in the bags this session (Newest), and the totals when the window last closed
    /// (NEW: more now).
    pub first_seen: HashMap<u16, Instant>,
    pub scroll_to_top: bool,
    pub skip_equipped: bool,
    pub skip_pinned: bool,
}

impl Master {
    pub fn new(bag: Option<u8>, from_store: Option<u8>) -> Self {
        Self {
            bag,
            search: String::new(),
            finding: false,
            pane: Pane::Items,
            chip_centers: [Pos2::ZERO; CHIPS.len()],
            top_row: true,
            column: 0,
            columns: 1,
            pad_search: None,
            step: 0,
            chip: Chip::All,
            sort: SortBy::Type,
            sort_open: false,
            folded: BTreeSet::new(),
            sel: None,
            grid: false,
            queue: VecDeque::new(),
            pending: None,
            sort_after: BTreeSet::new(),
            menu: None,
            option_row: 0,
            option_parent: None,
            option_key: None,
            plan: None,
            homes_open: false,
            from_store,
            return_menu: None,
            note: None,
            first_seen: HashMap::new(),
            scroll_to_top: true,
            skip_equipped: true,
            skip_pinned: true,
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// What the bags hold.

/// One stack in a bag.
#[derive(Clone, Debug)]
pub struct Stack {
    pub c: u8,
    pub slot: Slot,
}

/// One item over the bags (or the shown bag): its stacks, total, kind and marks.
#[derive(Clone, Debug)]
pub struct Line {
    pub id: u16,
    pub name: String,
    pub kind: Kind,
    pub stacks: Vec<Stack>,
    pub total: u32,
    pub artisan: u32,
    pub stack_size: u16,
    pub equipped: bool,
    pub rare: bool,
    pub ex: bool,
    pub hq: bool,
    pub wearable: Option<bool>,
    /// Why it can't be worn (race, job, level…), for the row's tip.
    pub wear_why: Option<String>,
    pub job_line: String,
    pub new: bool,
    pub pinned: bool,
}

impl Line {
    /// The bags it is in (in the column's order) with their counts.
    pub fn bags(&self) -> Vec<(u8, u32)> {
        let mut m: BTreeMap<usize, (u8, u32)> = BTreeMap::new();
        for s in &self.stacks {
            let order = bag_order(s.c);
            let e = m.entry(order).or_insert((s.c, 0));
            e.1 += s.slot.count;
        }
        m.into_values().collect()
    }
    /// In two or more bags (Artisan aside).
    pub fn split(&self) -> bool {
        self.bags().len() > 1
    }
}

fn bag_order(c: u8) -> usize {
    if c == LOCKER.0 {
        return BAGS.len();
    }
    BAGS.iter().position(|b| b.0 == c).unwrap_or(BAGS.len() + 1)
}

/// The containers shown: those this character has (a size), in order; the Locker with a lease.
pub fn bags(w: &World) -> Vec<u8> {
    let mut v: Vec<(u8, Section)> = BAGS.iter().filter(|b| room(w, b.0) > 0).map(|b| (b.0, b.2)).collect();
    if w.inv.sizes2[4] != 0 && room(w, 4) > 0 {
        let at = v.iter().rposition(|b| b.1 == Section::Home).map_or(v.len(), |p| p + 1);
        v.insert(at, (4, Section::Home));
    }
    v.into_iter().map(|b| b.0).collect()
}

fn section(c: u8) -> Section {
    if c == LOCKER.0 {
        return Section::Home;
    }
    BAGS.iter().find(|b| b.0 == c).map_or(Section::Carried, |b| b.2)
}

/// A container's slots (its size less the gil slot).
pub fn room(w: &World, c: u8) -> usize {
    (w.inv.sizes[c as usize] as usize).saturating_sub(1)
}

/// Its stacks now.
fn stacks(w: &World, c: u8) -> Vec<Slot> {
    w.inv.viewed(c).into_iter().filter(|s| s.index != 0 && s.id != 0).collect()
}

pub fn used(w: &World, c: u8) -> usize {
    stacks(w, c).len()
}

fn free(w: &World, c: u8) -> usize {
    room(w, c).saturating_sub(used(w, c))
}

/// The Mog House bags take moves here: at home, or over a moogle's storage view.
pub fn at_home(w: &World) -> bool {
    w.myroom.is_some() || w.master.as_ref().is_some_and(|m| m.from_store.is_some())
}

/// A bag moves may use now.
fn movable(w: &World, c: u8) -> bool {
    c != ARTISAN && room(w, c) > 0 && (section(c) != Section::Home || at_home(w))
}

/// Whether `to` takes this item (the wardrobes only gear).
fn takes(w: &World, to: u8, id: u16) -> bool {
    let gear = w.item_info.as_ref().and_then(|i| i.item(id)).is_some_and(|it| matches!(it.item_type, 4 | 5));
    !matches!(to, 8 | 10..=16) || gear
}

/// The job abbreviations (index = job).
fn jobs() -> &'static [&'static str] {
    &gitems::JOBS
}

/// The Lv75 · THF line of a gear record.
fn job_line(it: &crate::dat::items::Item) -> String {
    if !matches!(it.item_type, 4 | 5) || it.jobs & 0x7f_fffe == 0 {
        return String::new();
    }
    let js = if it.jobs & 0x7f_fffe == 0x7f_fffe {
        "All Jobs".to_string()
    } else {
        (1..jobs().len()).filter(|j| it.jobs & (1 << j) != 0).map(|j| jobs()[j]).collect::<Vec<_>>().join(" ")
    };
    if it.level > 0 { format!("Lv{} · {js}", it.level) } else { js }
}

/// Every item over the bags shown (`only`: one bag), from the bags as they are now.
pub fn lines(w: &World, only: Option<u8>, artisan: &HashMap<u16, u32>, seen: &HashMap<u16, u32>) -> Vec<Line> {
    let Some(info) = w.item_info.as_ref() else { return Vec::new() };
    let shown: Vec<u8> = match only {
        Some(ARTISAN) => Vec::new(),
        Some(c) => vec![c],
        None => bags(w),
    };
    let mut by: BTreeMap<u16, Line> = BTreeMap::new();
    let new_line = |id: u16| -> Option<Line> {
        let it = info.item(id)?;
        let gear = matches!(it.item_type, 4 | 5);
        Some(Line {
            id,
            name: it.name.clone(),
            kind: kind_of(&it),
            stacks: Vec::new(),
            total: 0,
            artisan: 0,
            stack_size: it.stack.max(1),
            equipped: false,
            rare: it.flags & 0x8000 != 0,
            ex: it.flags & 0x4000 != 0,
            hq: it.name.ends_with("+1") || it.name.ends_with("+2") || it.name.ends_with("+3"),
            wearable: gear.then(|| super::super::shop::can_wear(w, &it, id)),
            wear_why: if gear { super::super::shop::wear_block(w, &it, id) } else { None },
            job_line: job_line(&it),
            new: false,
            pinned: favs::is(w, favs::Fav::Item(id)),
        })
    };
    for c in shown {
        for s in stacks(w, c) {
            if !by.contains_key(&s.id) {
                let Some(l) = new_line(s.id) else { continue };
                by.insert(s.id, l);
            }
            let l = by.get_mut(&s.id).unwrap();
            l.total += s.count;
            l.equipped |= s.equipped;
            l.stacks.push(Stack { c, slot: s });
        }
    }
    // Artisan's counts: beside the bags' (All), or alone (its own bag).
    if matches!(only, None | Some(ARTISAN)) {
        for (&id, &n) in artisan {
            if n == 0 {
                continue;
            }
            if !by.contains_key(&id) {
                if only.is_none() {
                    // In All, Artisan's own items show too, as storage-only rows.
                }
                let Some(l) = new_line(id) else { continue };
                by.insert(id, l);
            }
            by.get_mut(&id).unwrap().artisan = n;
        }
    }
    let mut v: Vec<Line> = by.into_values().collect();
    if !seen.is_empty() {
        for l in &mut v {
            l.new = l.total > seen.get(&l.id).copied().unwrap_or(0);
        }
    }
    v
}

/// The totals by item over every bag (NEW's snapshot).
pub fn totals(w: &World) -> HashMap<u16, u32> {
    let mut m = HashMap::new();
    for c in bags(w) {
        for s in stacks(w, c) {
            *m.entry(s.id).or_insert(0) += s.count;
        }
    }
    m
}

// ---------------------------------------------------------------------------------------------------------------
// Search.

const SLOT_WORDS: [(&str, u16); 16] = [
    ("main", 0x1),
    ("sub", 0x2),
    ("range", 0x4),
    ("ranged", 0x4),
    ("ammo", 0x8),
    ("head", 0x10),
    ("body", 0x20),
    ("hands", 0x40),
    ("legs", 0x80),
    ("feet", 0x100),
    ("neck", 0x200),
    ("waist", 0x400),
    ("ear", 0x1800),
    ("earring", 0x1800),
    ("ring", 0x6000),
    ("back", 0x8000),
];

/// Whether `l` matches the search `q`: every word must (a quoted phrase as a name part; jobs; lvNN for gear from
/// level NN up; slots; in:bag; else the name or the description).
pub fn matches(w: &World, l: &Line, q: &str) -> bool {
    let q = q.trim();
    if q.is_empty() {
        return true;
    }
    let it = w.item_info.as_ref().and_then(|i| i.item(l.id));
    let name = l.name.to_lowercase();
    let desc = it.as_ref().map(|i| i.description.to_lowercase()).unwrap_or_default();
    let mut rest = q.to_lowercase();
    // Quoted phrases first.
    while let Some(a) = rest.find('"') {
        let Some(b) = rest[a + 1..].find('"') else { break };
        let phrase = rest[a + 1..a + 1 + b].to_string();
        if !phrase.is_empty() && !name.contains(&phrase) {
            return false;
        }
        rest.replace_range(a..a + b + 2, " ");
    }
    for word in rest.split_whitespace() {
        if let Some(bag) = word.strip_prefix("in:") {
            let hit = if "artisan".starts_with(bag) {
                l.artisan > 0
            } else {
                l.stacks
                    .iter()
                    .any(|s| bag_name(s.c).to_lowercase().replace(' ', "").starts_with(&bag.replace(' ', "")))
            };
            if !hit {
                return false;
            }
            continue;
        }
        if let Some(n) = word.strip_prefix("lv").and_then(|n| n.parse::<u16>().ok()) {
            if !it.as_ref().is_some_and(|i| matches!(i.item_type, 4 | 5) && i.level >= n) {
                return false;
            }
            continue;
        }
        if let Some(j) = jobs().iter().position(|j| j.eq_ignore_ascii_case(word)).filter(|&j| j > 0) {
            if !it.as_ref().is_some_and(|i| matches!(i.item_type, 4 | 5) && i.jobs & (1 << j) != 0) {
                return false;
            }
            continue;
        }
        if let Some(&(_, bits)) = SLOT_WORDS.iter().find(|s| s.0 == word) {
            if !it.as_ref().is_some_and(|i| i.slots & bits != 0) {
                return false;
            }
            continue;
        }
        if !name.contains(word) && !desc.contains(word) {
            return false;
        }
    }
    true
}

fn chip_ok(l: &Line, c: Chip) -> bool {
    match c {
        Chip::All => true,
        Chip::Gear => l.kind == Kind::Gear,
        Chip::Wearable => l.wearable == Some(true),
        Chip::Usable => l.kind == Kind::Usable,
        Chip::Crystals => l.kind == Kind::Crystals,
        Chip::Materials => l.kind == Kind::Materials,
        Chip::RareEx => l.rare || l.ex,
        Chip::New => l.new,
        Chip::Split => l.split(),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Planning moves.

/// Where Gather puts an item by default: the movable bag holding the most of it.
pub fn gather_target(w: &World, l: &Line) -> Option<u8> {
    l.bags().into_iter().filter(|(c, _)| movable(w, *c)).max_by_key(|(_, n)| *n).map(|(c, _)| c)
}

/// The moves that bring every movable stack of `l` into `to` (not equipped, never from Artisan).
pub fn gather_moves(w: &World, l: &Line, to: u8) -> Vec<Move> {
    if !movable(w, to) || !takes(w, to, l.id) {
        return Vec::new();
    }
    l.stacks
        .iter()
        .filter(|s| s.c != to && movable(w, s.c) && !s.slot.equipped)
        .map(|s| Move { from: s.c, to, index: s.slot.index, id: l.id, n: s.slot.count })
        .collect()
}

/// Every stack of `pick` in the movable bags other than `to` (none equipped; pinned ones only when asked), as moves.
fn moves_of(w: &World, lines: &[Line], to: u8, pick: impl Fn(&Line) -> bool, skip_pinned: bool) -> Vec<Move> {
    let mut out = Vec::new();
    for l in lines.iter().filter(|l| pick(l) && !(skip_pinned && l.pinned)) {
        if !takes(w, to, l.id) {
            continue;
        }
        for s in &l.stacks {
            if s.c != to && movable(w, s.c) && !s.slot.equipped && section(s.c) != Section::Home {
                out.push(Move { from: s.c, to, index: s.slot.index, id: l.id, n: s.slot.count });
            }
        }
    }
    out
}

/// Every job's bit (WAR..RUN) in an item's job mask.
const ALL_JOBS: u32 = 0x7f_fffe;

/// "Move all" choices for an item: (label, test) as indexes into a fixed set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Like {
    Slot(u16),
    Unwearable,
    Job(usize),
    /// Gear a job can wear, all-jobs gear included ("Home for ▸ Job ▸ WAR ▸ All Wearable").
    Wears(usize),
    /// Gear only that job can wear.
    JobOnly(usize),
    /// Gear that job shares with some other jobs (not all-jobs gear).
    Shared(usize),
    Kind(Kind),
}

impl Like {
    fn label(self) -> String {
        match self {
            Like::Slot(b) => {
                let n = SLOT_WORDS.iter().find(|s| s.1 & b != 0).map_or("slot", |s| s.0);
                let mut c = n.chars();
                c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
            }
            Like::Unwearable => "Unwearable".into(),
            Like::Job(j) | Like::Wears(j) => format!("{} gear", jobs().get(j).copied().unwrap_or("")),
            Like::JobOnly(j) => format!("{} Only", jobs().get(j).copied().unwrap_or("")),
            Like::Shared(j) => format!("{} + Other Jobs", jobs().get(j).copied().unwrap_or("")),
            Like::Kind(k) => k.name().into(),
        }
    }
    fn test(self, w: &World, l: &Line) -> bool {
        let it = w.item_info.as_ref().and_then(|i| i.item(l.id));
        match self {
            Like::Slot(b) => l.kind == Kind::Gear && it.is_some_and(|i| i.slots & b != 0),
            Like::Unwearable => l.wearable == Some(false),
            Like::Job(j) => {
                l.kind == Kind::Gear && it.is_some_and(|i| i.jobs & (1 << j) != 0 && i.jobs & 0x7f_fffe != 0x7f_fffe)
            }
            Like::Wears(j) => l.kind == Kind::Gear && it.is_some_and(|i| i.jobs & (1 << j) != 0),
            Like::JobOnly(j) => l.kind == Kind::Gear && it.is_some_and(|i| i.jobs & ALL_JOBS == 1 << j),
            Like::Shared(j) => {
                l.kind == Kind::Gear
                    && it.is_some_and(|i| {
                        let js = i.jobs & ALL_JOBS;
                        js & (1 << j) != 0 && js != 1 << j && js != ALL_JOBS
                    })
            }
            Like::Kind(k) => l.kind == k,
        }
    }
}

/// The Move all choices an item offers.
fn likes(w: &World, l: &Line) -> Vec<Like> {
    let Some(it) = w.item_info.as_ref().and_then(|i| i.item(l.id)) else { return Vec::new() };
    if l.kind != Kind::Gear {
        return vec![Like::Kind(l.kind)];
    }
    let mut v = Vec::new();
    if let Some(&(_, b)) = SLOT_WORDS.iter().find(|s| it.slots & s.1 != 0) {
        v.push(Like::Slot(b));
    }
    if l.wearable == Some(false) {
        v.push(Like::Unwearable);
        // The first job it fits (the one a player would sort it for).
        if let Some(j) = (1..jobs().len()).find(|&j| it.jobs & (1 << j) != 0)
            && it.jobs & 0x7f_fffe != 0x7f_fffe
        {
            v.push(Like::Job(j));
        }
    }
    v
}

/// The bag homes: one container (or 0xff) per kind, Unwearable gear as kind Gear.
pub fn home_of(w: &World, k: Kind) -> Option<u8> {
    w.inv_homes.get(k.index()).copied().filter(|&c| c != 0xff && c != 0)
}

/// Put away's plan from the bag homes: each kind's items in the other carried bags go to its home (gear only when
/// unwearable; Artisan's home leaves crystals for Artisan's own Deposit).
pub fn put_away(w: &World, lines: &[Line], skip_pinned: bool) -> Plan {
    let mut moves = Vec::new();
    let mut tally: BTreeMap<(usize, u8), u32> = BTreeMap::new();
    for k in KINDS {
        let Some(to) = home_of(w, k) else { continue };
        if !movable(w, to) {
            continue;
        }
        let pick = |l: &Line| l.kind == k && (k != Kind::Gear || l.wearable == Some(false));
        let ms = moves_of(w, lines, to, pick, skip_pinned);
        for m in &ms {
            *tally.entry((k.index(), to)).or_insert(0) += 1;
            let _ = m;
        }
        moves.extend(ms);
    }
    let inv_now = used(w, gitems::INVENTORY);
    let leaving = moves.iter().filter(|m| m.from == gitems::INVENTORY).count();
    let lines = tally
        .into_iter()
        .map(|((k, to), n)| {
            let name = if KINDS[k] == Kind::Gear { "Unwearable".to_string() } else { KINDS[k].name().to_string() };
            (name, n, bag_name(to).to_string())
        })
        .collect();
    let sorts: Vec<u8> = moves.iter().map(|m| m.to).collect::<BTreeSet<_>>().into_iter().collect();
    Plan {
        title: format!("Put away {} item{}?", moves.len(), if moves.len() == 1 { "" } else { "s" }),
        lines,
        moves,
        sorts,
        foot: Some(format!("Inventory  {} → {}", inv_now, inv_now - leaving)),
        tidy: false,
        details: false,
    }
}

/// Tidy's plan: each carried bag sorted (the game merges its split stacks); how many split stacks it finds.
pub fn tidy(w: &World) -> Plan {
    let mut split = 0;
    let mut sorts = Vec::new();
    let mut lines = Vec::new();
    for c in bags(w).into_iter().filter(|&c| movable(w, c)) {
        let mut by: HashMap<u16, (u32, u32)> = HashMap::new();
        let info = w.item_info.as_ref();
        for s in stacks(w, c) {
            let size = info.and_then(|i| i.item(s.id)).map_or(1, |it| it.stack.max(1)) as u32;
            if size > 1 && s.count < size {
                let e = by.entry(s.id).or_insert((0, 0));
                e.0 += 1;
                e.1 += s.count;
            }
        }
        let n: u32 = by.values().filter(|(k, _)| *k > 1).map(|(k, _)| k - 1).sum();
        if n > 0 {
            split += n;
            lines.push((bag_name(c).to_string(), n, "stacks merged".to_string()));
        }
        sorts.push(c);
    }
    Plan {
        title: "Tidy?".into(),
        lines,
        moves: Vec::new(),
        sorts,
        foot: Some(if split > 0 {
            format!("Merges {split} split stack{} · frees {split} slot{}", plural(split), plural(split))
        } else {
            "Sorts each bag; no split stacks found".into()
        }),
        tidy: true,
        details: false,
    }
}

fn plural(n: u32) -> &'static str {
    if n == 1 { "" } else { "s" }
}

// ---------------------------------------------------------------------------------------------------------------
// The queue.

/// Starts a plan's moves (and its sorts after them).
pub fn run(w: &mut World, plan: Plan) {
    let Some(m) = w.master.as_mut() else { return };
    if plan.moves.is_empty() && plan.sorts.is_empty() {
        m.note = Some(("Nothing to move.".into(), Instant::now()));
        w.sounds.push(Se::Error as u32);
        return;
    }
    m.queue.extend(plan.moves);
    m.sort_after.extend(plan.sorts);
    w.sounds.push(Se::Select as u32);
}

/// Per frame: the pending move landed (or gave up), then the next one goes; when the queue is done, the bags it
/// filled are sorted (stacks merged).
pub fn tick(w: &mut World) {
    let Some(m) = w.master.as_ref() else { return };
    if let Some((mv, count, sent)) = m.pending {
        let now = w.inv.slots.get(&(mv.from, mv.index)).copied();
        let landed = now.is_none_or(|(id, n)| id != mv.id || n != count);
        if !landed && sent.elapsed() < PATIENCE {
            return;
        }
        if let Some(m) = w.master.as_mut() {
            m.pending = None;
        }
    }
    // The next move whose stack is still there.
    loop {
        let Some(m) = w.master.as_mut() else { return };
        let Some(mv) = m.queue.pop_front() else { break };
        let Some((id, count)) = w.inv.slots.get(&(mv.from, mv.index)).copied() else { continue };
        if id != mv.id || count == 0 {
            continue;
        }
        if free(w, mv.to) == 0 {
            let name = bag_name(mv.to);
            if let Some(m) = w.master.as_mut() {
                m.queue.clear();
                m.note = Some((format!("{name} is full."), Instant::now()));
            }
            w.sounds.push(Se::Error as u32);
            break;
        }
        let n = mv.n.min(count);
        gitems::send_move_held(w, mv.from, mv.to, mv.index, n);
        if let Some(m) = w.master.as_mut() {
            m.pending = Some((Move { n, ..mv }, count, Instant::now()));
        }
        return;
    }
    // Done: sort what was filled (one container a pass, as the game's own sorting goes).
    let Some(m) = w.master.as_mut() else { return };
    if m.pending.is_none()
        && m.queue.is_empty()
        && let Some(c) = m.sort_after.pop_first()
    {
        gitems::auto_sort_c(w, c);
    }
}

pub fn busy(w: &World) -> Option<usize> {
    let m = w.master.as_ref()?;
    let n = m.queue.len() + m.pending.is_some() as usize;
    (n > 0).then_some(n)
}

// ---------------------------------------------------------------------------------------------------------------
// Opening and closing.

pub fn shown(w: &World) -> bool {
    w.master.is_some()
}

/// /inventory: the window opens, or closes.
pub fn toggle_window(w: &mut World) {
    if w.master.is_some() {
        close(w);
    } else {
        open(w, None, None);
    }
}

/// /deposit: Put away's preview in the window (opened if it was not), or with `now` the moves at once.
pub fn deposit_command(w: &mut World, now: bool) {
    if w.master.is_none() {
        open(w, None, None);
    }
    let artisan = w.artisan_counts.clone();
    let all = lines(w, None, &artisan, &HashMap::new());
    let skip = w.master.as_ref().is_none_or(|m| m.skip_pinned);
    let plan = put_away(w, &all, skip);
    if now {
        run(w, plan);
    } else if let Some(m) = w.master.as_mut() {
        (m.plan, m.homes_open) = (Some(plan), false);
    }
}

pub fn open(w: &mut World, bag: Option<u8>, from_store: Option<u8>) {
    let seen = std::mem::take(&mut w.master_seen);
    let mut m = Master::new(bag, from_store);
    m.first_seen = std::mem::take(&mut w.master_first);
    w.master = Some(m);
    w.master_seen = seen;
    w.sounds.push(Se::Select as u32);
}

/// Closed: what it held is remembered (NEW counts from here), and a storage view under it closes too.
pub fn close(w: &mut World) {
    let Some(m) = w.master.take() else { return };
    w.master_seen = totals(w);
    w.master_first = m.first_seen;
    if let Some(parent) = m.return_menu && w.menu.is_none() && w.timeless {
        super::command::resume_items(w, parent);
    }
    if m.from_store.is_some() {
        for _ in 0..4 {
            if !matches!(w.win, Some(Win::Items { store: Some(_), .. })) {
                break;
            }
            super::storage::key(w, egui::Key::Escape, false);
        }
    }
    w.sounds.push(Se::Cancel as u32);
}

/// Per frame before drawing: in the Timeless interface, the retail Items list (the menu's Items, its key) and the
/// storage view open this window instead.
pub fn take_over(w: &mut World) {
    if !super::timeless_now() || !w.modern {
        return;
    }
    match w.win.as_ref() {
        Some(Win::Items { store: None, direct: false, sub: None, sort: None, manual: None, .. }) => {
            w.win = None;
            if w.master.is_none() {
                open(w, None, None);
            }
        }
        Some(Win::Items { store: Some(b), .. }) if !b.read_only => {
            let bank = b.bank;
            if w.master.as_ref().is_none_or(|m| m.from_store.is_none()) {
                let bag = (bank != 17 && bank != 3).then_some(bank);
                w.master = None;
                open(w, bag, Some(bank));
            }
        }
        _ => {}
    }
    // The storage view closed under it (the moogle's menu ended): the window stays, its Mog House moves end.
    if let Some(m) = w.master.as_mut()
        && m.from_store.is_some()
        && !matches!(w.win, Some(Win::Items { store: Some(_), .. }))
    {
        m.from_store = None;
    }
}

/// The storage view sits under this window: its own drawing stands down.
pub fn over_storage(w: &World) -> bool {
    w.master.as_ref().is_some_and(|m| m.from_store.is_some())
}

/// The window takes the keys (no chat line, prompt or confirm over it).
pub fn takes_keys(w: &World) -> bool {
    shown(w)
        && w.keyitems.is_none()
        && !w.typing
        && w.prompt.is_none()
        && w.confirm.is_none()
        && (over_storage(w) || !super::super::event::active(w))
}

/// Browse without capturing chat, hotkeys or movement. Editing starts explicitly.
pub fn events(w: &mut World, events: &[egui::Event]) -> bool {
    if !takes_keys(w) || w.menu.is_some() || w.lua.focused() || w.tlmap.book.open
        || w.tlmap.full.is_some() || w.config.is_some() || w.quests.is_some() || w.missions.is_some() {
        return false;
    }
    use egui::{Event, Key as K};
    let mut took = false;
    let bag_order = bags(w);
    for e in events {
        let Some(m) = w.master.as_mut() else { break };
        let popup = m.menu.is_some() || m.plan.is_some() || m.sort_open || m.homes_open;
        if m.finding {
            match e {
                Event::Text(t) | Event::Paste(t) => {
                    m.search.extend(t.chars().filter(|c| !c.is_control()).take(120usize.saturating_sub(m.search.chars().count())));
                    m.scroll_to_top = true;
                    m.sel = None;
                }
                Event::Key { key: K::Backspace, pressed: true, modifiers, .. } => {
                    if modifiers.ctrl { m.search.clear(); } else { m.search.pop(); }
                    m.scroll_to_top = true;
                }
                Event::Key { key: k @ (K::Escape | K::Enter), pressed: true, .. } => {
                    if let Some(previous) = m.pad_search.take() && *k == K::Escape {
                        m.search = previous;
                        m.reset_cursor();
                    }
                    m.finding = false;
                    return true;
                }
                _ => {}
            }
            took = true;
            continue;
        }
        let Event::Key { key, pressed: true, modifiers, repeat, .. } = e else { continue };
        if let Some(menu) = m.menu.as_mut() {
            match key {
                K::Escape | K::ArrowLeft if !repeat => {
                    m.option_parent = menu.path.pop();
                    if m.option_parent.is_none() { m.menu = None; }
                    m.option_row = 0;
                    m.option_key = None;
                }
                K::ArrowDown | K::ArrowUp => m.option_key = Some(*key),
                K::Enter | K::ArrowRight if !repeat => m.option_key = Some(*key),
                _ => {}
            }
            return true;
        }
        if !popup && w.timeless {
            if m.browse(*key, &bag_order) {
                return true;
            }
            if m.pane != Pane::Items && matches!(key, K::F6 | K::F7 | K::PageUp | K::PageDown) {
                return true;
            }
        }
        match key {
            K::F7 if !popup && !repeat => {
                if let Some(id)=m.sel { pick(w,Pick::Pin(id),&[],""); }
                return true;
            }
            K::F6 if !popup && !repeat => {
                if let Some(id)=m.sel.filter(|id|can_store(w,*id)){pick(w,Pick::SendArtisan(id),&[],"");}
                return true;
            }
            K::F if modifiers.ctrl && !popup => {
                m.finding = true;
                return true;
            }
            K::ArrowUp | K::ArrowDown | K::PageUp | K::PageDown if !popup => {
                m.step += match key {
                    K::ArrowUp => -(m.columns as isize), K::ArrowDown => m.columns as isize, K::PageUp => -8, _ => 8,
                };
                took = true;
            }
            K::ArrowLeft | K::ArrowRight if m.grid && !popup => {
                m.step += if *key == K::ArrowLeft { -1 } else { 1 };
                took = true;
            }
            K::Escape | K::Tab | K::Enter => {
                if !repeat { key_press(w, *key); }
                return true;
            }
            _ => {}
        }
    }
    took || w.master.as_ref().is_some_and(|m| m.finding || m.menu.is_some() || m.plan.is_some() || m.sort_open || m.homes_open)
}

fn key_press(w: &mut World, key: egui::Key) {
    use egui::Key as K;
    let Some(m) = w.master.as_mut() else { return };
    match key {
        K::Tab if m.from_store.is_none() && m.menu.is_none() && m.plan.is_none() && !m.sort_open && !m.homes_open => {
            w.journal_on_list = false;
            super::super::keyitems::open(w);
        }
        K::Escape => {
            if m.menu.is_some() || m.sort_open {
                (m.menu, m.sort_open) = (None, false);
            } else if m.plan.is_some() {
                m.plan = None;
            } else if m.homes_open {
                m.homes_open = false;
            } else if !m.search.is_empty() {
                m.search.clear();
            } else {
                close(w);
            }
        }
        K::Enter => {
            if let Some(plan) = m.plan.take() {
                run(w, plan);
            } else if w.timeless && !m.sort_open && !m.homes_open && let Some(id) = m.sel {
                m.menu = Some(Menu { on: MenuOn::Item(id), at: Pos2::ZERO, path: Vec::new() });
                m.option_row = 0;
                m.option_key = None;
            }
        }
        _ => {}
    }
}

/// Per frame: the queue moves on, the new items get their first-seen time.
pub fn update(w: &mut World) {
    tick(w);
    let ids: Vec<u16> = if w.master.is_some() { totals(w).into_keys().collect() } else { Vec::new() };
    if let Some(m) = w.master.as_mut() {
        let now = Instant::now();
        for id in ids {
            m.first_seen.entry(id).or_insert(now);
        }
        if m.note.as_ref().is_some_and(|n| n.1.elapsed() > Duration::from_secs(5)) {
            m.note = None;
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Drawing.

/// What the mouse asked for this frame.
#[derive(Default)]
struct Acts {
    chip_centers: [Pos2; CHIPS.len()],
    columns: usize,
    bag: Option<Option<u8>>,
    chip: Option<Chip>,
    sort: Option<SortBy>,
    sort_open: bool,
    fold: Option<Kind>,
    sel: Option<u16>,
    gather: Option<(u16, Option<u8>)>,
    menu: Option<Menu>,
    menu_close: bool,
    option_row: Option<usize>,
    menu_path: Option<Vec<usize>>,
    pick: Option<Pick>,
    plan_run: bool,
    plan_cancel: bool,
    plan_details: bool,
    tidy: bool,
    put_away: bool,
    homes: bool,
    grid: bool,
    pin: Option<u16>,
    clear_search: bool,
    finding: Option<bool>,
    reveal: bool,
    skip_equipped: Option<bool>,
    skip_pinned: Option<bool>,
    set_home: Option<(Kind, u8)>,
    /// A usable item dragged out, to drop on a hotbar slot.
    carry: Option<u16>,
}

/// A menu item taken.
#[derive(Clone, Debug)]
enum Pick {
    SendArtisan(u16),
    Equip(u16),
    Use(u16),
    MoveTo(u16, u8),
    MoveAll(Like, u8),
    Fill(u8, Kind),
    FillSearch(u8),
    Empty(u8, u8),
    Home(u8, Kind),
    Sort(u8),
    Pin(u16),
    /// Timeless XI: throw away the stack in the inventory (after "Really dispose of the …?").
    Drop(u16),
}

const ROW_H: f32 = 44.0;
const ICON: f32 = 26.0;
const LEFT_W: f32 = 190.0;
const RIGHT_W: f32 = 270.0;
const MID_W: f32 = 520.0;

fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(super::STRONG.into()))
}

pub(super) fn draw(p: &mut Panels, w: &mut World) {
    if w.master.is_none() {
        return;
    }
    let Some(info) = w.item_info.clone() else { return };
    let m = p.m;
    let artisan = w.artisan_counts.clone();
    let seen = w.master_seen.clone();
    let st = w.master.as_ref().unwrap();
    let (bag, chip, sort_by) = (st.bag, st.chip, st.sort);
    let all = lines(w, bag, &artisan, &seen);
    let search = st.search.clone();
    // Artisan-only items (none carried) join All when searched for, so the list stays the bags' own.
    let mut shown: Vec<&Line> = all
        .iter()
        .filter(|l| l.total > 0 || bag == Some(ARTISAN) || !search.trim().is_empty())
        .filter(|l| chip_ok(l, chip) && matches(w, l, &search))
        .collect();
    let first = &st.first_seen;
    match sort_by {
        SortBy::Type => shown.sort_by(|a, b| (a.kind, &a.name).cmp(&(b.kind, &b.name))),
        SortBy::Name => shown.sort_by(|a, b| a.name.cmp(&b.name)),
        SortBy::Count => shown.sort_by(|a, b| (b.total + b.artisan).cmp(&(a.total + a.artisan))),
        SortBy::Newest => shown.sort_by(|a, b| first.get(&b.id).cmp(&first.get(&a.id))),
    }
    // Pinned first, whatever the sort.
    shown.sort_by_key(|l| !l.pinned);
    let bag_list = bags(w);
    let inv_note = format!("{}/{}", used(w, 0), room(w, 0));
    // Navigate in the same order as the rendered list, skipping folded groups.
    let visible: Vec<_> = shown.iter().copied().filter(|l|
        st.grid || l.pinned || sort_by != SortBy::Type || !st.folded.contains(&l.kind)
    ).collect();
    let cursor = visible.iter().position(|l| Some(l.id) == st.sel).unwrap_or(0);
    let index = cursor.saturating_add_signed(st.step).min(visible.len().saturating_sub(1));
    let sel = visible.get(index).copied();
    let busy_n = busy(w);
    let home = at_home(w);
    let mut acts = Acts::default();
    acts.reveal = st.step != 0;
    if acts.reveal || st.sel != sel.map(|l|l.id) { acts.sel = sel.map(|l| l.id); }
    let icon_of = |id: u16| m.item_icon(p.ctx, &info, id);
    // Icons for what shows (the texture cache keeps them).
    let icons: HashMap<u16, egui::TextureId> =
        shown.iter().take(400).filter_map(|l| icon_of(l.id).map(|t| (l.id, t))).collect();
    let sel_icon = sel.and_then(|l| icon_of(l.id));
    let title = Title { icon: None, text: "Items", note: Some(inv_note.as_str()), name: false };
    let menu = st.menu.clone();
    let plan = st.plan.clone();
    let note = st.note.as_ref().map(|n| n.0.clone());
    let (folded, grid, sort_open, homes_open) = (st.folded.clone(), st.grid, st.sort_open, st.homes_open);
    let (skip_eq, skip_pin) = (st.skip_equipped, st.skip_pinned);
    let scroll_top = st.scroll_to_top;
    let mut keys = false;
    let rect = p.panel_closable(PANEL, Some(title), WIDTH, |ui| {
        if st.from_store.is_none() {
            ui.add_enabled_ui(menu.is_none() && plan.is_none() && !sort_open && !homes_open, |ui| {
                ui.horizontal_wrapped(|ui| {
                    keys = item_tabs(ui, m, false);
                    if w.timeless {
                        let n = super::super::timeless::padx::names(w);
                        let help = if menu.is_some() {
                            let (yes,no)=if w.pad_cfg.swap {(n.b,n.a)} else {(n.a,n.b)};
                            format!("↑ ↓ Choose    → Submenu    {yes} Select    {no} Back")
                        } else if st.pad_search.is_some() {
                            format!("{} Delete   {} Clear   {} Apply   Cancel restores", n.x, n.y, n.rb)
                        } else { match st.pane {
                            Pane::Items => format!("{} Options    ← Bags    {} Filters    {} Search    {} Key Items",if w.pad_cfg.swap {n.b}else{n.a},n.lb,n.rb,n.view),
                            Pane::Bags => format!("Bags   ↑ ↓ Choose    → Items    {} Filters    {} Search",n.lb,n.rb),
                            Pane::Filters => format!("Filters   D-pad Choose    {} Items    {} Search",n.lb,n.rb),
                        }};
                        ui.label(egui::RichText::new(help).size(m.theme.small).color(m.theme.color("focus")));
                    }
                });
            });
        }
        let body = (ui.ctx().content_rect().height() * 0.62).clamp(380.0, 820.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 18.0;
            ui.vertical(|ui| {
                ui.set_width(LEFT_W);
                ui.set_min_height(body);
                let bags = egui::ScrollArea::vertical().id_salt("master bags").max_height(body)
                    .auto_shrink([false,false]).show(ui, |ui| {
                        bag_column(ui, m, w, &bag_list, bag, home, &artisan, &mut acts);
                    });
                if st.pane == Pane::Bags {
                    ui.painter().rect_stroke(bags.inner_rect, 2., egui::Stroke::new(1., m.theme.color("focus")), egui::StrokeKind::Inside);
                }
            });
            ui.vertical(|ui| {
                ui.set_width(MID_W);
                toolbar(ui, m, &search, st.finding, sort_by, busy_n, &mut acts);
                let row = ui.scope(|ui| chips(ui, m, chip, &mut acts));
                if st.pane == Pane::Filters {
                    ui.painter().rect_stroke(row.response.rect.expand(2.), 2., egui::Stroke::new(1., m.theme.color("focus")), egui::StrokeKind::Inside);
                }
                if let Some(n) = &note {
                    ui.label(egui::RichText::new(n).size(m.theme.small).color(m.theme.color("gold")));
                }
                ui.add_space(4.0);
                let list_h = body - ui.min_rect().height() + 0.0;
                let mut sa = egui::ScrollArea::vertical()
                    .id_salt("master list")
                    .max_height(list_h.max(160.0))
                    .auto_shrink([false, false]);
                if scroll_top {
                    sa = sa.vertical_scroll_offset(0.0);
                }
                sa.show(ui, |ui| {
                    if shown.is_empty() {
                        ui.add_space(12.0);
                        ui.label(
                            egui::RichText::new(if search.is_empty() { "Nothing here." } else { "No matches." })
                                .size(m.theme.ui)
                                .color(m.theme.color("muted")),
                        );
                    }
                    if grid {
                        grid_view(ui, m, &shown, &icons, sel.map(|l| l.id), &mut acts);
                    } else {
                        list_view(ui, m, w, &shown, &icons, sel.map(|l| l.id), &folded, sort_by, bag, &mut acts);
                    }
                });
            });
            ui.vertical(|ui| {
                ui.set_width(RIGHT_W);
                ui.set_min_height(body);
                if homes_open {
                    homes_panel(ui, m, w, &mut acts);
                } else if let Some(pl) = &plan {
                    plan_panel(ui, m, pl, skip_eq, skip_pin, &mut acts);
                } else if let Some(l) = sel {
                    egui::ScrollArea::vertical().id_salt(("item detail",l.id)).max_height(body).show(ui,|ui|{
                        ui.scroll_with_delta(vec2(0.,w.padx.details_scroll));
                        detail(ui,m,w,l,sel_icon,&mut acts);
                    });
                }
            });
        });
    });
    if let Some(menu) = &menu
        && let Some(st) = w.master.as_ref()
    {
        let _ = st;
        draw_menu(p.ctx, m, w, menu, &all, &search, &mut acts);
    }
    if sort_open && let Some(r) = rect {
        sort_menu(p.ctx, m, r, sort_by, &mut acts);
    }
    if m.take_closed(PANEL) {
        if m.took_header_back(PANEL) {
            if let Some(st) = w.master.as_mut() && st.finding { st.finding = false; }
            else { key_press(w, egui::Key::Escape); }
            return;
        }
        close(w);
        return;
    }
    if keys {
        w.journal_on_list = false;
        super::super::keyitems::open(w);
        return;
    }
    if let Some(m) = w.master.as_mut() {
        m.chip_centers = acts.chip_centers;
        m.columns = acts.columns.max(1);
        m.column = index % m.columns;
        m.top_row = index < m.columns;
        m.scroll_to_top = false;
        m.step = 0;
    }
    apply(w, acts, &all, &search);
}

fn bag_column(
    ui: &mut Ui,
    m: &super::Modern,
    w: &World,
    bag_list: &[u8],
    bag: Option<u8>,
    home: bool,
    artisan: &HashMap<u16, u32>,
    acts: &mut Acts,
) {
    let head = |ui: &mut Ui, t: &str, house: bool| {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(t.to_uppercase())
                    .size(m.theme.small - 2.0)
                    .color(Color32::from_rgb(0xa9, 0x95, 0x72)),
            );
            if house {
                house_icon(ui.painter(), ui.min_rect().right_center() + vec2(8.0, 0.0), m.theme.color("muted"));
            }
        });
    };
    let total: u32 = bag_list.iter().map(|&c| used(w, c) as u32).sum();
    if bag_entry(ui, m, "All", &total.to_string(), None, bag.is_none(), false, "master bag all").0 {
        acts.bag = Some(None);
    }
    let mut last = None;
    for &c in bag_list {
        let sec = section(c);
        if last != Some(sec) {
            match sec {
                Section::Carried => head(ui, "Carried", false),
                Section::Wardrobes => head(ui, "Wardrobes", false),
                Section::Home => head(ui, "Mog House", true),
            }
            last = Some(sec);
        }
        let (u, r) = (used(w, c), room(w, c));
        let dim = sec == Section::Home && !home;
        let (clicked, right) = bag_entry(
            ui,
            m,
            bag_name(c),
            &format!("{u}/{r}"),
            Some(u as f32 / r.max(1) as f32),
            bag == Some(c),
            dim,
            &format!("master bag {c}"),
        );
        if clicked {
            acts.bag = Some(Some(c));
        }
        if let Some(at) = right {
            acts.menu = Some(Menu { on: MenuOn::Bag(c), at, path: Vec::new() });
        }
    }
    head(ui, "Artisan (view only)", false);
    let kinds = artisan.values().filter(|&&n| n > 0).count();
    let label = if artisan.is_empty() { "—".to_string() } else { kinds.to_string() };
    if bag_entry(ui, m, "Crafting", &label, None, bag == Some(ARTISAN), false, "master bag artisan").0 {
        acts.bag = Some(Some(ARTISAN));
    }
}

/// A bag in the column: its name, count and room bar; (clicked, right-clicked at).
fn bag_entry(
    ui: &mut Ui,
    m: &super::Modern,
    name: &str,
    count: &str,
    fill: Option<f32>,
    on: bool,
    dim: bool,
    id: &str,
) -> (bool, Option<Pos2>) {
    let h = if fill.is_some() { 34.0 } else { 26.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    if on && ui.input(|i| i.events.iter().any(|e| matches!(e,egui::Event::Key{pressed:true,..}))) {
        resp.scroll_to_me(None);
    }
    let p = ui.painter();
    let a = if dim { 0.5 } else { 1.0 };
    if on {
        p.rect_filled(r, 6.0, Color32::from_rgba_unmultiplied(226, 185, 85, 30));
        p.rect_stroke(
            r,
            6.0,
            egui::Stroke::new(1.0, m.theme.color("gold").gamma_multiply(0.5)),
            egui::StrokeKind::Inside,
        );
    } else if resp.hovered() {
        p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
    }
    let top = r.min.y + if fill.is_some() { 12.0 } else { r.height() / 2.0 };
    p.text(
        pos2(r.min.x + 10.0, top),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(m.theme.small + 1.0),
        m.theme.color("text").gamma_multiply(a),
    );
    p.text(
        pos2(r.max.x - 10.0, top),
        Align2::RIGHT_CENTER,
        count,
        FontId::proportional(m.theme.small - 1.0),
        m.theme.color("muted").gamma_multiply(a),
    );
    if let Some(f) = fill {
        let bar = Rect::from_min_size(pos2(r.min.x + 10.0, r.max.y - 9.0), vec2(r.width() - 20.0, 4.0));
        p.rect_filled(bar, 2.0, Color32::from_rgb(0x2a, 0x2f, 0x3a).gamma_multiply(a));
        let c = if f >= 1.0 {
            Color32::from_rgb(0xe0, 0x5a, 0x5a)
        } else if f >= 0.9 {
            Color32::from_rgb(0xf2, 0xa6, 0x5a)
        } else {
            m.theme.color("gold")
        };
        p.rect_filled(
            Rect::from_min_size(bar.min, vec2(bar.width() * f.clamp(0.0, 1.0), 4.0)),
            2.0,
            c.gamma_multiply(a),
        );
    }
    let _ = id;
    (resp.clicked(), resp.secondary_clicked().then(|| resp.interact_pointer_pos()).flatten())
}

fn house_icon(p: &egui::Painter, at: Pos2, c: Color32) {
    let s = egui::Stroke::new(1.3, c);
    let (x, y) = (at.x, at.y);
    p.line_segment([pos2(x - 5.0, y + 0.5), pos2(x, y - 4.5)], s);
    p.line_segment([pos2(x, y - 4.5), pos2(x + 5.0, y + 0.5)], s);
    p.line_segment([pos2(x - 3.5, y - 0.5), pos2(x - 3.5, y + 4.5)], s);
    p.line_segment([pos2(x + 3.5, y - 0.5), pos2(x + 3.5, y + 4.5)], s);
    p.line_segment([pos2(x - 3.5, y + 4.5), pos2(x + 3.5, y + 4.5)], s);
}

fn button(ui: &mut Ui, m: &super::Modern, label: &str, gold: bool) -> egui::Response {
    let f = FontId::proportional(m.theme.small);
    let g = ui.painter().layout_no_wrap(label.to_string(), f, Color32::WHITE);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 20.0, 26.0), Sense::click());
    let (edge, fill, text) = if gold {
        (Color32::from_rgb(0xc9, 0xa1, 0x4a), Color32::from_rgb(0x2a, 0x23, 0x12), Color32::from_rgb(0xf2, 0xd5, 0x8a))
    } else {
        (Color32::from_rgb(0x3d, 0x43, 0x52), Color32::from_rgb(0x1b, 0x1f, 0x28), Color32::from_rgb(0xc3, 0xc8, 0xd4))
    };
    let fill = if resp.hovered() { fill.lerp_to_gamma(edge, 0.25) } else { fill };
    ui.painter().rect_filled(r, 6.0, fill);
    ui.painter().rect_stroke(r, 6.0, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(m.theme.small), text);
    resp
}

fn toolbar(ui: &mut Ui, m: &super::Modern, search: &str, finding: bool, sort_by: SortBy, busy: Option<usize>, acts: &mut Acts) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let w = ui.available_width() - 250.0;
        let (r, resp) = ui.allocate_exact_size(vec2(w.max(120.0), 30.0), Sense::click());
        let painter = ui.painter().with_clip_rect(r);
        let p = &painter;
        if resp.clicked() { acts.finding = Some(true); }
        else if finding && ui.input(|i| i.pointer.any_pressed()) && !resp.hovered() { acts.finding = Some(false); }
        let lit = finding;
        p.rect_filled(r, 6.0, Color32::from_rgb(0x0f, 0x12, 0x18));
        p.rect_stroke(
            r,
            6.0,
            egui::Stroke::new(
                1.0,
                if lit { Color32::from_rgb(0xc9, 0xa1, 0x4a) } else { Color32::from_rgb(0x3d, 0x43, 0x52) },
            ),
            egui::StrokeKind::Inside,
        );
        // A magnifying glass, drawn (the fonts have no glyph for it).
        let gold = Color32::from_rgb(0xc9, 0xa1, 0x4a);
        let c = pos2(r.min.x + 13.0, r.center().y - 1.5);
        p.circle_stroke(c, 4.5, egui::Stroke::new(1.6, gold));
        p.line_segment([c + vec2(3.3, 3.3), c + vec2(7.0, 7.0)], egui::Stroke::new(1.8, gold));
        let t = ui.ctx().input(|i| i.time);
        if search.is_empty() {
            p.text(
                pos2(r.min.x + 30.0, r.center().y),
                Align2::LEFT_CENTER,
                if finding { "Type to search" } else { "Search  Ctrl+F" },
                FontId::proportional(m.theme.small),
                m.theme.color("muted").gamma_multiply(0.8),
            );
        } else {
            let caret = if finding && (t * 2.0) as i64 % 2 == 0 { "|" } else { "" };
            p.text(
                pos2(r.min.x + 30.0, r.center().y),
                Align2::LEFT_CENTER,
                format!("{search}{caret}"),
                FontId::proportional(m.theme.small + 1.0),
                m.theme.color("text"),
            );
            let x = Rect::from_center_size(pos2(r.max.x - 14.0, r.center().y), vec2(18.0, 18.0));
            p.text(
                x.center(),
                Align2::CENTER_CENTER,
                "×",
                FontId::proportional(m.theme.small + 2.0),
                m.theme.color("muted"),
            );
            if resp.clicked() && ui.input(|i| i.pointer.interact_pos()).is_some_and(|q| x.contains(q)) {
                acts.clear_search = true;
            }
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }
        m.tip(
            ui,
            r,
            "Search",
            "Names and descriptions; a job (thf), lv70, a slot (ring), \"an exact name\", in:sack, in:artisan.",
        );
        let label = format!("{} ▾", SORTS.iter().find(|s| s.0 == sort_by).map_or("Type", |s| s.1));
        if button(ui, m, &label, false).clicked() {
            acts.sort_open = true;
        }
        if button(ui, m, "Tidy", true).clicked() {
            acts.tidy = true;
        }
        if button(ui, m, "Put away", true).clicked() {
            acts.put_away = true;
        }
        if let Some(n) = busy {
            ui.label(
                egui::RichText::new(format!("Moving… {n}")).size(m.theme.small - 1.0).color(m.theme.color("gold")),
            );
        }
    });
}

fn chips(ui: &mut Ui, m: &super::Modern, on: Chip, acts: &mut Acts) {
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for (i, (c, label)) in CHIPS.into_iter().enumerate() {
            let f = FontId::proportional(m.theme.small - 1.0);
            let g = ui.painter().layout_no_wrap(label.to_string(), f.clone(), Color32::WHITE);
            let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 20.0, 24.0), Sense::click());
            acts.chip_centers[i] = r.center();
            let lit = c == on;
            let p = ui.painter();
            if lit {
                p.rect_filled(r, 12.0, Color32::from_rgb(0xe2, 0xb9, 0x55));
                p.text(r.center(), Align2::CENTER_CENTER, label, f, Color32::from_rgb(0x1a, 0x14, 0x08));
            } else {
                p.rect_filled(
                    r,
                    12.0,
                    if resp.hovered() {
                        Color32::from_rgb(0x24, 0x29, 0x34)
                    } else {
                        Color32::from_rgb(0x1b, 0x1f, 0x28)
                    },
                );
                p.rect_stroke(
                    r,
                    12.0,
                    egui::Stroke::new(1.0, Color32::from_rgb(0x3d, 0x43, 0x52)),
                    egui::StrokeKind::Inside,
                );
                p.text(r.center(), Align2::CENTER_CENTER, label, f, Color32::from_rgb(0xc3, 0xc8, 0xd4));
            }
            if resp.clicked() {
                acts.chip = Some(c);
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn list_view(
    ui: &mut Ui,
    m: &super::Modern,
    w: &World,
    shown: &[&Line],
    icons: &HashMap<u16, egui::TextureId>,
    sel: Option<u16>,
    folded: &BTreeSet<Kind>,
    sort_by: SortBy,
    bag: Option<u8>,
    acts: &mut Acts,
) {
    let header = |ui: &mut Ui, label: &str, n: usize, fold: bool| -> bool {
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
        let c = if fold { Color32::from_rgb(0x6b, 0x64, 0x55) } else { Color32::from_rgb(0xa9, 0x95, 0x72) };
        let arrow = if fold { "▸" } else { "" };
        ui.painter().text(
            pos2(r.min.x + 2.0, r.center().y + 2.0),
            Align2::LEFT_CENTER,
            format!("{}{}", label.to_uppercase(), if arrow.is_empty() { String::new() } else { format!(" {arrow}") }),
            FontId::proportional(m.theme.small - 2.0),
            c,
        );
        ui.painter().text(
            pos2(r.max.x - 2.0, r.center().y + 2.0),
            Align2::RIGHT_CENTER,
            n.to_string(),
            FontId::proportional(m.theme.small - 2.0),
            c,
        );
        resp.clicked()
    };
    let pinned: Vec<&&Line> = shown.iter().filter(|l| l.pinned).collect();
    if !pinned.is_empty() {
        header(ui, "★ Pinned", pinned.len(), false);
        for l in &pinned {
            row(ui, m, w, l, icons.get(&l.id).copied(), sel == Some(l.id), bag, acts);
        }
    }
    let rest: Vec<&&Line> = shown.iter().filter(|l| !l.pinned).collect();
    if sort_by == SortBy::Type {
        for k in KINDS {
            let group: Vec<&&&Line> = rest.iter().filter(|l| l.kind == k).collect();
            if group.is_empty() {
                continue;
            }
            let fold = folded.contains(&k);
            if header(ui, k.name(), group.len(), fold) {
                acts.fold = Some(k);
            }
            if !fold {
                for l in group {
                    row(ui, m, w, l, icons.get(&l.id).copied(), sel == Some(l.id), bag, acts);
                }
            }
        }
    } else {
        for l in rest {
            row(ui, m, w, l, icons.get(&l.id).copied(), sel == Some(l.id), bag, acts);
        }
    }
}

fn badge(p: &egui::Painter, m: &super::Modern, x: f32, cy: f32, t: &str, fg: Color32, bg: Color32) -> f32 {
    let f = strong(m.theme.small - 4.0);
    let g = p.layout_no_wrap(t.to_string(), f, fg);
    let r = Rect::from_min_size(pos2(x, cy - 8.0), vec2(g.size().x + 10.0, 16.0));
    p.rect_filled(r, 8.0, bg);
    p.rect_stroke(r, 8.0, egui::Stroke::new(1.0, fg.gamma_multiply(0.35)), egui::StrokeKind::Inside);
    p.galley(pos2(r.min.x + 5.0, cy - g.size().y / 2.0), g, fg);
    r.max.x + 4.0
}

/// A small tag (a bag and its count); its right edge.
fn tag(p: &egui::Painter, m: &super::Modern, x: f32, cy: f32, t: &str, dashed: bool, house: bool) -> f32 {
    let f = FontId::proportional(m.theme.small - 3.0);
    let g = p.layout_no_wrap(t.to_string(), f, Color32::from_rgb(0xae, 0xb5, 0xc4));
    let extra = if house { 13.0 } else { 0.0 };
    let r = Rect::from_min_size(pos2(x, cy - 8.0), vec2(g.size().x + 12.0 + extra, 16.0));
    if dashed {
        p.rect_stroke(r, 4.0, egui::Stroke::new(1.0, Color32::from_rgb(0x4a, 0x51, 0x63)), egui::StrokeKind::Inside);
    } else {
        p.rect_filled(r, 4.0, Color32::from_rgb(0x23, 0x28, 0x34));
        p.rect_stroke(r, 4.0, egui::Stroke::new(1.0, Color32::from_rgb(0x34, 0x3b, 0x4a)), egui::StrokeKind::Inside);
    }
    p.galley(pos2(r.min.x + 6.0, cy - g.size().y / 2.0), g, Color32::from_rgb(0xae, 0xb5, 0xc4));
    if house {
        house_icon(p, pos2(r.max.x - 9.0, cy), Color32::from_rgb(0x9a, 0xa3, 0xb5));
    }
    r.max.x + 5.0
}

#[allow(clippy::too_many_arguments)]
fn row(
    ui: &mut Ui,
    m: &super::Modern,
    w: &World,
    l: &Line,
    icon: Option<egui::TextureId>,
    sel: bool,
    bag: Option<u8>,
    acts: &mut Acts,
) {
    // Only usable items drag (onto the hotbars).
    let sense = if l.kind == Kind::Usable { Sense::click_and_drag() } else { Sense::click() };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), sense);
    if resp.drag_started() && l.kind == Kind::Usable {
        acts.carry = Some(l.id);
    }
    let p = ui.painter().clone();
    let dim = l.wearable == Some(false) || (l.total == 0 && l.artisan > 0);
    let a = if dim { 0.42 } else { 1.0 };
    if sel {
        if acts.reveal { ui.scroll_to_rect(r, None); }
        p.rect_filled(r, 5.0, Color32::from_rgba_unmultiplied(226, 185, 85, 18));
        p.rect_stroke(
            r,
            5.0,
            egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(226, 185, 85, 90)),
            egui::StrokeKind::Inside,
        );
    } else if l.new {
        p.rect_filled(r, 5.0, Color32::from_rgba_unmultiplied(242, 201, 76, 14));
        p.rect_stroke(
            r,
            5.0,
            egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(242, 201, 76, 70)),
            egui::StrokeKind::Inside,
        );
    } else if resp.hovered() {
        p.rect_filled(r, 5.0, Color32::from_white_alpha(7));
    }
    // The kind's stripe.
    p.rect_filled(
        Rect::from_min_max(pos2(r.min.x, r.min.y + 5.0), pos2(r.min.x + 3.0, r.max.y - 5.0)),
        1.5,
        l.kind.colour().gamma_multiply(a),
    );
    if let Some(t) = icon {
        p.image(
            t,
            Rect::from_min_size(pos2(r.min.x + 12.0, r.center().y - ICON / 2.0), vec2(ICON, ICON)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE.gamma_multiply(a),
        );
    }
    let x0 = r.min.x + 48.0;
    let name_y = r.min.y + 14.0;
    let g = p.layout_no_wrap(l.name.clone(), strong(m.theme.ui), m.theme.color("text").gamma_multiply(a));
    let nw = g.size().x;
    p.galley(pos2(x0, name_y - g.size().y / 2.0), g, Color32::WHITE);
    let mut bx = x0 + nw + 6.0;
    let gold = Color32::from_rgb(0xe2, 0xb9, 0x55);
    let dark = Color32::from_rgb(0x2a, 0x20, 0x08);
    if l.equipped {
        bx = badge(&p, m, bx, name_y, "E", gold.gamma_multiply(a), dark);
    }
    if l.hq {
        bx = badge(
            &p,
            m,
            bx,
            name_y,
            "HQ",
            Color32::from_rgb(0x8f, 0xd3, 0xff).gamma_multiply(a),
            Color32::from_rgb(0x0e, 0x24, 0x33),
        );
    }
    // Rare and Ex as retail's badges (the equipment window's, upscaled), with what they mean on hover.
    for (on, mark, title, body) in [
        (l.rare, 294, "Rare", "You can only hold one of these."),
        (l.ex, 295, "Exclusive", "It can't be traded, sold or sent."),
    ] {
        if !on {
            continue;
        }
        if let Some(t) = super::items::mark_badge(ui.ctx(), mark) {
            let d = 18.0;
            let b = Rect::from_min_size(pos2(bx, name_y - d / 2.0), vec2(d, d));
            p.image(t.id(), b, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE.gamma_multiply(a));
            m.tip(ui, b, title, body);
            bx = b.max.x + 3.0;
        }
    }
    if l.new {
        bx = badge(&p, m, bx, name_y, "NEW", Color32::from_rgb(0xf2, 0xc9, 0x4c), dark);
    }
    let _ = bx;
    // The second line: the job line, then where it is.
    let sub_y = r.min.y + 32.0;
    let mut x = x0;
    if !l.job_line.is_empty() {
        let g = p.layout_no_wrap(
            l.job_line.clone(),
            FontId::proportional(m.theme.small - 3.0),
            m.theme.color("muted").gamma_multiply(a),
        );
        let wdt = g.size().x;
        p.galley(pos2(x, sub_y - g.size().y / 2.0), g, Color32::WHITE);
        x += wdt + 8.0;
    }
    if bag.is_none() || bag == Some(ARTISAN) {
        for (c, n) in l.bags() {
            let label = if l.stack_size > 1 { format!("{} {n}", bag_name(c)) } else { bag_name(c).to_string() };
            x = tag(&p, m, x, sub_y, &label, false, section(c) == Section::Home);
            if x > r.max.x - 140.0 {
                break;
            }
        }
    }
    if l.artisan > 0 {
        tag(&p, m, x, sub_y, "Artisan", true, false);
    }
    // The count at the right (gold on a full stack), and Gather for a split item.
    let mut right = r.max.x - 8.0;
    if l.stack_size > 1 {
        let full =
            l.total > 0 && l.total % l.stack_size as u32 == 0 && l.stacks.len() as u32 == l.total / l.stack_size as u32;
        let t = format!("x{}", if l.total > 0 { l.total } else { l.artisan });
        let g = p.layout_no_wrap(
            t,
            strong(m.theme.small - 2.0),
            if full { gold } else { Color32::from_rgb(0xd7, 0xdb, 0xe4) },
        );
        let br =
            Rect::from_min_max(pos2(right - g.size().x - 14.0, r.center().y - 10.0), pos2(right, r.center().y + 10.0));
        p.rect_filled(
            br,
            10.0,
            if full { Color32::from_rgb(0x4a, 0x3c, 0x16) } else { Color32::from_rgb(0x2a, 0x2f, 0x3a) },
        );
        p.galley(pos2(br.min.x + 7.0, br.center().y - g.size().y / 2.0), g, Color32::WHITE);
        right = br.min.x - 8.0;
    }
    if l.split() && bag.is_none() {
        let target = gather_target(w, l);
        let br = Rect::from_min_max(pos2(right - 66.0, r.center().y - 12.0), pos2(right, r.center().y + 12.0));
        let gr = ui.interact(br, Id::unique(("master gather", l.id)), Sense::click());
        let hov = gr.hovered();
        p.rect_filled(
            br,
            6.0,
            if hov { Color32::from_rgb(0x3a, 0x30, 0x16) } else { Color32::from_rgb(0x2a, 0x23, 0x12) },
        );
        p.rect_stroke(br, 6.0, egui::Stroke::new(1.0, Color32::from_rgb(0xc9, 0xa1, 0x4a)), egui::StrokeKind::Inside);
        p.text(
            br.center(),
            Align2::CENTER_CENTER,
            "Gather",
            FontId::proportional(m.theme.small - 1.0),
            Color32::from_rgb(0xf2, 0xd5, 0x8a),
        );
        if let Some(t) = target {
            m.tip(ui, br, "Gather", &format!("Every stack you carry into your {}.", bag_name(t)));
        }
        if gr.clicked() {
            acts.gather = Some((l.id, target));
        }
    }
    if resp.clicked() {
        acts.sel = Some(l.id);
    }
    if resp.secondary_clicked()
        && let Some(at) = resp.interact_pointer_pos()
    {
        acts.sel = Some(l.id);
        acts.menu = Some(Menu { on: MenuOn::Item(l.id), at, path: Vec::new() });
    }
    if l.wearable == Some(false) {
        m.tip(ui, r, "", l.wear_why.as_deref().unwrap_or("You can't wear this right now."));
    }
}

fn grid_view(
    ui: &mut Ui,
    m: &super::Modern,
    shown: &[&Line],
    icons: &HashMap<u16, egui::TextureId>,
    sel: Option<u16>,
    acts: &mut Acts,
) {
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        let mut first_y = None;
        for l in shown {
            let sense = if l.kind == Kind::Usable { Sense::click_and_drag() } else { Sense::click() };
            let (r, resp) = ui.allocate_exact_size(vec2(52.0, 52.0), sense);
            if r.top() == *first_y.get_or_insert(r.top()) { acts.columns += 1; }
            if resp.drag_started() && l.kind == Kind::Usable {
                acts.carry = Some(l.id);
            }
            let p = ui.painter();
            let a = if l.wearable == Some(false) { 0.42 } else { 1.0 };
            if acts.reveal && sel == Some(l.id) { ui.scroll_to_rect(r, None); }
            let edge = if sel == Some(l.id) { m.theme.color("gold") } else { l.kind.colour().gamma_multiply(0.45) };
            p.rect_filled(r, 7.0, Color32::from_rgb(0x1c, 0x20, 0x29));
            p.rect_stroke(r, 7.0, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
            if let Some(t) = icons.get(&l.id) {
                p.image(
                    *t,
                    r.shrink(10.0),
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE.gamma_multiply(a),
                );
            }
            if l.stack_size > 1 {
                p.text(
                    r.max - vec2(4.0, 3.0),
                    Align2::RIGHT_BOTTOM,
                    l.total.to_string(),
                    strong(m.theme.small - 3.0),
                    Color32::WHITE,
                );
            }
            let mark = if l.new {
                Some("NEW")
            } else if l.equipped {
                Some("E")
            } else if l.hq {
                Some("HQ")
            } else {
                None
            };
            if let Some(t) = mark {
                badge(
                    p,
                    m,
                    r.min.x + 2.0,
                    r.min.y + 9.0,
                    t,
                    Color32::from_rgb(0x1a, 0x14, 0x08),
                    Color32::from_rgb(0xe2, 0xb9, 0x55),
                );
            }
            // Rare / Ex badges in the bottom left corner.
            let mut bx = r.min.x + 3.0;
            for (on, mark) in [(l.rare, 294), (l.ex, 295)] {
                if on && let Some(t) = super::items::mark_badge(ui.ctx(), mark) {
                    let b = Rect::from_min_size(pos2(bx, r.max.y - 17.0), vec2(14.0, 14.0));
                    p.image(t.id(), b, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                    bx = b.max.x + 1.0;
                }
            }
            m.tip(ui, r, &l.name, &l.job_line);
            if resp.clicked() {
                acts.sel = Some(l.id);
            }
            if resp.secondary_clicked()
                && let Some(at) = resp.interact_pointer_pos()
            {
                acts.sel = Some(l.id);
                acts.menu = Some(Menu { on: MenuOn::Item(l.id), at, path: Vec::new() });
            }
        }
    });
}

fn can_store(w:&World,id:u16)->bool {
    w.timeless && w.lua.takes("/journeydeposit") && w.inv.slots.iter().any(|(&(bag,slot),&(item,n))|
        bag==gitems::INVENTORY && slot!=0 && item==id && n>0) && super::field_journal::material(id)
}
fn detail(ui: &mut Ui, m: &super::Modern, w: &World, l: &Line, icon: Option<egui::TextureId>, acts: &mut Acts) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
        if let Some(t) = icon {
            ui.painter().image(t, r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(&l.name).font(strong(m.theme.ui + 1.0)).color(m.theme.color("text")));
            let sub = if l.job_line.is_empty() {
                if l.stack_size > 1 {
                    format!("{} · Stack {}", l.kind.name(), l.stack_size)
                } else {
                    l.kind.name().to_string()
                }
            } else {
                l.job_line.clone()
            };
            ui.label(egui::RichText::new(sub).size(m.theme.small - 2.0).color(m.theme.color("muted")));
        });
    });
    ui.add_space(8.0);
    let line = |ui: &mut Ui, left: &str, right: String, lit: bool, house: bool, muted: bool| {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
        if lit {
            ui.painter().rect_filled(r, 5.0, Color32::from_rgba_unmultiplied(226, 185, 85, 24));
        }
        let c = if muted { m.theme.color("muted") } else { m.theme.color("text") };
        let g = ui.painter().layout_no_wrap(left.to_string(), FontId::proportional(m.theme.small), c);
        let gw = g.size().x;
        ui.painter().galley(pos2(r.min.x + 8.0, r.center().y - g.size().y / 2.0), g, Color32::WHITE);
        if house {
            house_icon(ui.painter(), pos2(r.min.x + 16.0 + gw, r.center().y), m.theme.color("muted"));
        }
        ui.painter().text(
            pos2(r.max.x - 8.0, r.center().y),
            Align2::RIGHT_CENTER,
            right,
            FontId::proportional(m.theme.small),
            c,
        );
    };
    let by_bag = l.bags();
    for (c, n) in &by_bag {
        let parts: Vec<u32> = l.stacks.iter().filter(|s| s.c == *c).map(|s| s.slot.count).collect();
        let size = l.stack_size as u32;
        let right = if parts.len() > 1 && size > 1 && parts.iter().any(|&k| k < size) {
            format!("{n} ({})", parts.iter().map(|k| k.to_string()).collect::<Vec<_>>().join("+"))
        } else {
            n.to_string()
        };
        line(
            ui,
            bag_name(*c),
            right,
            *c == gitems::INVENTORY,
            section(*c) == Section::Home,
            section(*c) == Section::Home && !at_home(w),
        );
    }
    if l.artisan > 0 {
        line(ui, "Artisan", l.artisan.to_string(), false, false, true);
    }
    let total = l.total + l.artisan;
    if by_bag.len() + (l.artisan > 0) as usize > 1 {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().hline(r.x_range(), r.min.y, egui::Stroke::new(1.0, Color32::from_rgb(0x2e, 0x2a, 0x22)));
        line(ui, "Total", total.to_string(), false, false, false);
    }
    ui.add_space(8.0);
    if l.total > 0 {
        let targets: Vec<u8> = bags(w)
            .into_iter()
            .filter(|&c| movable(w, c) && takes(w, c, l.id) && section(c) != Section::Home)
            .collect();
        if by_bag.len() > 1 {
            ui.label(
                egui::RichText::new("GATHER IN").size(m.theme.small - 2.0).color(Color32::from_rgb(0xa9, 0x95, 0x72)),
            );
            ui.horizontal_wrapped(|ui| {
                for c in targets.iter().copied().filter(|c| by_bag.iter().any(|b| b.0 == *c) || *c == gitems::INVENTORY)
                {
                    if button(ui, m, bag_name(c), c == gitems::INVENTORY).clicked() {
                        acts.gather = Some((l.id, Some(c)));
                    }
                }
            });
            ui.add_space(4.0);
        }
        ui.horizontal_wrapped(|ui| {
            if l.kind == Kind::Gear && l.wearable == Some(true) && button(ui, m, "Equip", false).clicked() {
                acts.pick = Some(Pick::Equip(l.id));
            }
            if l.kind == Kind::Usable && button(ui, m, "Use", false).clicked() {
                acts.pick = Some(Pick::Use(l.id));
            }
            if can_store(w,l.id) && button(ui,m,&if w.padx.used {format!("{} · Send to Artisan",super::super::timeless::padx::names(w).x)}else{"Send to Artisan".into()},false).clicked(){
                acts.pick=Some(Pick::SendArtisan(l.id));
            }
            if button(ui, m, "Move ▸", false).clicked()
                && let Some(at) = ui.input(|i| i.pointer.interact_pos())
            {
                acts.menu = Some(Menu { on: MenuOn::Item(l.id), at, path: vec![MOVE_TO] });
            }
            if button(ui, m, if l.pinned { "★ Unpin" } else { "★ Pin" }, false).clicked() {
                acts.pin = Some(l.id);
            }
        });
    }
    // The item's own text.
    if let Some(it) = w.item_info.as_ref().and_then(|i| i.item(l.id))
        && !it.description.is_empty()
    {
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(it.description.replace('\n', " "))
                .size(m.theme.small - 1.0)
                .color(m.theme.color("muted")),
        );
    }
    ui.add_space(10.0);
    if button(ui, m, "Grid / List", false).clicked() {
        acts.grid = true;
    }
}

fn plan_panel(ui: &mut Ui, m: &super::Modern, pl: &Plan, skip_eq: bool, skip_pin: bool, acts: &mut Acts) {
    ui.label(egui::RichText::new(&pl.title).font(strong(m.theme.ui + 1.0)).color(m.theme.color("text")));
    ui.add_space(6.0);
    let show = pl.details || pl.lines.len() <= 6;
    if pl.tidy || show {
        for (what, n, to) in pl.lines.iter().take(if show { 40 } else { 0 }) {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(what).size(m.theme.small).color(m.theme.color("text")));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(to).size(m.theme.small - 1.0).color(m.theme.color("muted")));
                    ui.label(
                        egui::RichText::new(n.to_string()).size(m.theme.small - 1.0).color(m.theme.color("muted")),
                    );
                });
            });
        }
    }
    if let Some(f) = &pl.foot {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(f).size(m.theme.small).color(Color32::from_rgb(0x6f, 0xcf, 0x97)));
    }
    ui.add_space(8.0);
    let mut eq = skip_eq;
    let mut pin = skip_pin;
    if pl.tidy {
        let _ = (&mut eq, &mut pin);
    } else {
        if ui.checkbox(&mut pin, egui::RichText::new("Skip pinned").size(m.theme.small)).changed() {
            acts.skip_pinned = Some(pin);
        }
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let label = if pl.tidy {
            "Tidy"
        } else if pl.title.starts_with("Put away") {
            "Put away"
        } else {
            "Move"
        };
        if button(ui, m, label, true).clicked() {
            acts.plan_run = true;
        }
        if button(ui, m, "Cancel", false).clicked() {
            acts.plan_cancel = true;
        }
        if !show && button(ui, m, "Details ▾", false).clicked() {
            acts.plan_details = true;
        }
    });
    if !pl.tidy && pl.moves.is_empty() {
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("Nothing to move. Set a home for each kind with Homes.")
                .size(m.theme.small - 1.0)
                .color(m.theme.color("muted")),
        );
    }
    if !pl.tidy {
        ui.add_space(6.0);
        if button(ui, m, "Homes…", false).clicked() {
            acts.homes = true;
        }
    }
}

fn homes_panel(ui: &mut Ui, m: &super::Modern, w: &World, acts: &mut Acts) {
    ui.label(egui::RichText::new("Bag homes").font(strong(m.theme.ui + 1.0)).color(m.theme.color("text")));
    ui.label(
        egui::RichText::new("Put away sends each kind to its home.")
            .size(m.theme.small - 1.0)
            .color(m.theme.color("muted")),
    );
    ui.add_space(8.0);
    let carried: Vec<u8> = bags(w).into_iter().filter(|&c| section(c) != Section::Home).collect();
    for k in KINDS {
        let label = if k == Kind::Gear { "Unwearable" } else { k.name() };
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            ui.painter().rect_filled(r, 3.0, k.colour());
            ui.label(egui::RichText::new(label).size(m.theme.small).color(m.theme.color("text")));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let now = home_of(w, k);
                let text = now.map_or("Stays".to_string(), |c| bag_name(c).to_string());
                egui::ComboBox::from_id_salt(("master home", k.index())).selected_text(text).width(110.0).show_ui(
                    ui,
                    |ui| {
                        if ui.selectable_label(now.is_none(), "Stays").clicked() {
                            acts.set_home = Some((k, 0xff));
                        }
                        for &c in carried
                            .iter()
                            .filter(|&&c| c != gitems::INVENTORY && (k == Kind::Gear || !matches!(c, 8 | 10..=16)))
                        {
                            if ui.selectable_label(now == Some(c), bag_name(c)).clicked() {
                                acts.set_home = Some((k, c));
                            }
                        }
                    },
                );
            });
        });
    }
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if button(ui, m, "Put away", true).clicked() {
            acts.put_away = true;
        }
        if button(ui, m, "Done", false).clicked() {
            acts.homes = true;
        }
    });
}

/// Timeless XI: the inventory stack Drop throws away (its index and count): not worn, not in the bazaar.
fn drop_stack(w: &World, l: &Line) -> Option<(u8, u32)> {
    l.stacks
        .iter()
        .filter(|s| s.c == gitems::INVENTORY && !s.slot.equipped)
        .find(|s| w.inv.locks.get(&(s.c, s.slot.index)).copied().unwrap_or(0) == 0)
        .map(|s| (s.slot.index, s.slot.count))
}

/// The submenu ids.
const MOVE_TO: usize = 1;
const MOVE_ALL: usize = 2;
const FILL: usize = 11;
const EMPTY: usize = 12;
const HOME_FOR: usize = 13;
const HOME_JOB: usize = 14;

/// One menu entry: its label, its count / free note, an action, or a submenu id; greyed.
struct Entry {
    label: String,
    note: String,
    pick: Option<Pick>,
    sub: Option<usize>,
    off: bool,
}

fn entries(w: &World, on: MenuOn, path: &[usize], all: &[Line], search: &str) -> Vec<Entry> {
    let e = |label: &str, note: String, pick: Option<Pick>, sub: Option<usize>, off: bool| Entry {
        label: label.to_string(),
        note,
        pick,
        sub,
        off,
    };
    let carried: Vec<u8> = bags(w).into_iter().filter(|&c| movable(w, c)).collect();
    match (on, path) {
        (MenuOn::Item(id), []) => {
            let Some(l) = all.iter().find(|l| l.id == id) else { return Vec::new() };
            let mut v = Vec::new();
            if l.kind == Kind::Gear {
                v.push(e(
                    "Equip",
                    String::new(),
                    Some(Pick::Equip(id)),
                    None,
                    l.wearable != Some(true) || l.total == 0,
                ));
            } else if l.kind == Kind::Usable {
                v.push(e("Use", String::new(), Some(Pick::Use(id)), None, l.total == 0));
            }
            if can_store(w,id){v.push(e("Send to Artisan",String::new(),Some(Pick::SendArtisan(id)),None,false));}
            v.push(e("Move to", "▸".into(), None, Some(MOVE_TO), l.total == 0));
            v.push(e("Move all", "▸".into(), None, Some(MOVE_ALL), l.total == 0));
            v.push(e(if l.pinned { "Unpin" } else { "Pin" }, String::new(), Some(Pick::Pin(id)), None, false));
            // Timeless XI (Zylynor 2026-12-16: no way to throw an item away here; Details only selected the row,
            // whose details the right side already shows): Drop the inventory stack, as retail's Items list does
            // (greyed when there is none, or it is worn or in the bazaar).
            v.push(e("Drop", String::new(), Some(Pick::Drop(id)), None, drop_stack(w, l).is_none()));
            v
        }
        (MenuOn::Item(id), [MOVE_TO]) => carried
            .iter()
            .filter(|&&c| takes(w, c, id))
            .map(|&c| e(bag_name(c), free(w, c).to_string(), Some(Pick::MoveTo(id, c)), None, free(w, c) == 0))
            .collect(),
        (MenuOn::Item(id), [MOVE_ALL]) => {
            let Some(l) = all.iter().find(|l| l.id == id) else { return Vec::new() };
            likes(w, l)
                .into_iter()
                .enumerate()
                .map(|(k, like)| {
                    let n = all.iter().filter(|x| like.test(w, x) && x.total > 0).count();
                    e(&like.label(), n.to_string(), None, Some(100 + k), n == 0)
                })
                .collect()
        }
        (MenuOn::Item(id), [MOVE_ALL, k]) => {
            let Some(l) = all.iter().find(|l| l.id == id) else { return Vec::new() };
            let Some(like) = likes(w, l).get(k.saturating_sub(100)).copied() else { return Vec::new() };
            carried
                .iter()
                .filter(|&&c| takes(w, c, id))
                .map(|&c| e(bag_name(c), free(w, c).to_string(), Some(Pick::MoveAll(like, c)), None, free(w, c) == 0))
                .collect()
        }
        (MenuOn::Bag(c), []) => {
            let mut v = vec![
                e("Fill with", "▸".into(), None, Some(FILL), !movable(w, c) || free(w, c) == 0),
                e("Empty", "▸".into(), None, Some(EMPTY), !movable(w, c) || used(w, c) == 0),
                e("Home for", "▸".into(), None, Some(HOME_FOR), section(c) == Section::Home || c == gitems::INVENTORY),
                e("Sort", String::new(), Some(Pick::Sort(c)), None, !movable(w, c)),
            ];
            if !movable(w, c) {
                v.insert(0, e("Moves at home only", String::new(), None, None, true));
            }
            v
        }
        (MenuOn::Bag(c), [FILL]) => {
            let mut v: Vec<Entry> = KINDS
                .iter()
                .filter(|k| **k != Kind::Gear || !matches!(c, 8 | 10..=16) || true)
                .filter_map(|&k| {
                    let label = if k == Kind::Gear { "Unwearable" } else { k.name() };
                    let pick = |l: &Line| l.kind == k && (k != Kind::Gear || l.wearable == Some(false));
                    let n = moves_of(w, all, c, pick, true).len();
                    (n > 0).then(|| e(label, n.to_string(), Some(Pick::Fill(c, k)), None, false))
                })
                .collect();
            if !search.trim().is_empty() {
                let n = moves_of(
                    w,
                    &all.iter().filter(|l| matches(w, l, search)).cloned().collect::<Vec<_>>(),
                    c,
                    |_| true,
                    true,
                )
                .len();
                v.push(e("Search results", n.to_string(), Some(Pick::FillSearch(c)), None, n == 0));
            }
            if v.is_empty() {
                v.push(e("Nothing to fill with", String::new(), None, None, true));
            }
            v
        }
        (MenuOn::Bag(c), [EMPTY]) => carried
            .iter()
            .filter(|&&t| t != c)
            .map(|&t| e(bag_name(t), free(w, t).to_string(), Some(Pick::Empty(c, t)), None, free(w, t) == 0))
            .collect(),
        (MenuOn::Bag(c), [HOME_FOR]) => {
            let mut v: Vec<Entry> = KINDS
                .iter()
                .filter(|k| **k == Kind::Gear || !matches!(c, 8 | 10..=16))
                .map(|&k| {
                    let label = if k == Kind::Gear { "Unwearable" } else { k.name() };
                    let mark = if home_of(w, k) == Some(c) { "✓".to_string() } else { String::new() };
                    e(label, mark, Some(Pick::Home(c, k)), None, false)
                })
                .collect();
            v.insert(1.min(v.len()), e("Job", "▸".into(), None, Some(HOME_JOB), false));
            v
        }
        // Each job, then which of its gear: moved into this bag.
        (MenuOn::Bag(c), [HOME_FOR, HOME_JOB]) => (1..jobs().len())
            .filter_map(|j| {
                let n = moves_of(w, all, c, |l| Like::Wears(j).test(w, l), true).len();
                (j <= 20 || n > 0).then(|| e(jobs()[j], "▸".into(), None, Some(200 + j), n == 0))
            })
            .collect(),
        (MenuOn::Bag(c), [HOME_FOR, HOME_JOB, k]) => {
            let j = k.saturating_sub(200);
            let name = jobs().get(j).copied().unwrap_or("");
            [
                (format!("{name} Only"), Like::JobOnly(j)),
                (format!("{name} + Other Jobs"), Like::Shared(j)),
                ("All Wearable".to_string(), Like::Wears(j)),
            ]
            .into_iter()
            .map(|(label, like)| {
                let n = moves_of(w, all, c, |l| like.test(w, l), true).len();
                e(&label, n.to_string(), Some(Pick::MoveAll(like, c)), None, n == 0)
            })
            .collect()
        }
        _ => Vec::new(),
    }
}

// Keep focus on the originating submenu after Back. Inventory updates can
// disable an action while the menu is open. Never Confirm a replacement row.
fn option_cursor(list: &[Entry], previous: usize, parent: Option<usize>, key: Option<egui::Key>) -> Option<usize> {
    use egui::Key::*;
    if list.is_empty() { return None; }
    let mut row = parent.and_then(|sub| list.iter().position(|e| e.sub == Some(sub)))
        .unwrap_or(previous).min(list.len() - 1);
    if matches!(key, Some(Enter | ArrowRight)) && (row != previous || list[row].off) {
        return None;
    }
    if !matches!(key, Some(ArrowUp | ArrowDown)) && !list[row].off { return Some(row); }
    let step = if key == Some(ArrowUp) { list.len() - 1 } else { 1 };
    for _ in list {
        row = (row + step) % list.len();
        if !list[row].off { return Some(row); }
    }
    None
}

fn draw_menu(
    ctx: &egui::Context,
    m: &super::Modern,
    w: &World,
    menu: &Menu,
    all: &[Line],
    search: &str,
    acts: &mut Acts,
) {
    use egui::Key as K;
    let keyboard = menu.at == Pos2::ZERO;
    let mut at = if keyboard { ctx.content_rect().center() - vec2(170., 105.) } else { menu.at };
    let moved = ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
    let mut inside = false;
    // The root and each open submenu, side by side.
    for depth in 0..=menu.path.len() {
        let path = &menu.path[..depth];
        let list = entries(w, menu.on, path, all, search);
        if list.is_empty() {
            break;
        }
        let active = depth == menu.path.len();
        let state = w.master.as_ref().unwrap();
        let key = if active { state.option_key } else { None };
        let row = option_cursor(&list, state.option_row, state.option_parent, key);
        if active { acts.option_row = row; }
        let header = match (menu.on, depth) {
            (MenuOn::Bag(c), 0) => Some(format!("{} · {} free", bag_name(c), free(w, c))),
            _ => None,
        };
        // As wide as the longest label and note need, and no wider.
        let width = {
            let wide = |t: &str, size: f32| {
                ctx.fonts_mut(|f| f.layout_no_wrap(t.to_string(), FontId::proportional(size), Color32::WHITE).size().x)
            };
            let label = list.iter().map(|en| wide(&en.label, m.theme.small)).fold(0.0, f32::max);
            let note = list.iter().map(|en| wide(&en.note, m.theme.small - 2.0)).fold(0.0, f32::max);
            let head = header.as_deref().map_or(0.0, |h| wide(&h.to_uppercase(), m.theme.small - 3.0));
            (10.0 + label + if note > 0.0 { 22.0 + note } else { 0.0 } + 10.0).max(head).max(110.0)
        };
        let shown = egui::Area::new(Id::unique(("master menu", depth))).order(Order::Foreground).fixed_pos(at).show(
            ctx,
            |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x12, 0x15, 0x1c))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(0x5a, 0x4a, 0x32)))
                    .corner_radius(7.0)
                    .inner_margin(5.0)
                    .show(ui, |ui| {
                        ui.set_width(width);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        if let Some(h) = &header {
                            ui.label(
                                egui::RichText::new(h.to_uppercase())
                                    .size(m.theme.small - 3.0)
                                    .color(Color32::from_rgb(0xa9, 0x95, 0x72)),
                            );
                            ui.add_space(3.0);
                        }
                        let mut next = None;
                        for (k, en) in list.iter().enumerate() {
                            let (r, resp) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
                            let open = menu.path.get(depth).is_some_and(|&s| Some(s) == en.sub);
                            let focused = active && row == Some(k);
                            if focused && !en.off {
                                ui.painter().rect_stroke(r, 2., egui::Stroke::new(1., m.theme.color("focus")), egui::StrokeKind::Inside);
                            }
                            if !en.off && (resp.hovered() || open || focused) {
                                ui.painter().rect_filled(r, 5.0, Color32::from_rgba_unmultiplied(226, 185, 85, 40));
                            }
                            let c = if en.off {
                                Color32::from_rgb(0x6f, 0x76, 0x86)
                            } else {
                                Color32::from_rgb(0xdf, 0xe3, 0xec)
                            };
                            ui.painter().text(
                                pos2(r.min.x + 10.0, r.center().y),
                                Align2::LEFT_CENTER,
                                &en.label,
                                FontId::proportional(m.theme.small),
                                c,
                            );
                            ui.painter().text(
                                pos2(r.max.x - 10.0, r.center().y),
                                Align2::RIGHT_CENTER,
                                &en.note,
                                FontId::proportional(m.theme.small - 2.0),
                                Color32::from_rgb(0x8d, 0x95, 0xa6),
                            );
                            if en.off {
                                continue;
                            }
                            if let Some(s) = en.sub
                                && ((resp.hovered() && moved) || resp.clicked()
                                    || (focused && matches!(key, Some(K::Enter | K::ArrowRight))))
                                && menu.path.get(depth) != Some(&s)
                            {
                                next = Some((s, r.min.y));
                            }
                            if (resp.clicked() || (focused && key == Some(K::Enter)))
                                && let Some(p) = &en.pick
                            {
                                acts.pick = Some(p.clone());
                            }
                            let _ = k;
                        }
                        next
                    })
                    .inner
            },
        );
        if shown.response.contains_pointer() {
            inside = true;
        }
        if let Some((s, y)) = shown.inner {
            let mut path = menu.path[..depth].to_vec();
            path.push(s);
            acts.menu_path = Some(path);
            let _ = y;
        }
        let r = shown.response.rect;
        at = pos2(r.max.x - 4.0, if depth + 1 < menu.path.len() + 1 { r.min.y + 24.0 } else { r.min.y });
    }
    // A click elsewhere closes it.
    if !inside && ctx.input(|i| i.pointer.any_pressed()) && acts.menu.is_none() {
        acts.menu_close = true;
    }
}

fn sort_menu(ctx: &egui::Context, m: &super::Modern, r: Rect, now: SortBy, acts: &mut Acts) {
    let at = pos2(r.min.x + LEFT_W + MID_W - 200.0, r.min.y + 90.0);
    let shown = egui::Area::new(Id::unique("master sort")).order(Order::Foreground).fixed_pos(at).show(ctx, |ui| {
        egui::Frame::NONE
            .fill(Color32::from_rgb(0x12, 0x15, 0x1c))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(0x5a, 0x4a, 0x32)))
            .corner_radius(7.0)
            .inner_margin(5.0)
            .show(ui, |ui| {
                for (s, label) in SORTS {
                    let (rr, resp) = ui.allocate_exact_size(vec2(140.0, 28.0), Sense::click());
                    if resp.hovered() || s == now {
                        ui.painter().rect_filled(
                            rr,
                            5.0,
                            Color32::from_rgba_unmultiplied(226, 185, 85, if s == now { 50 } else { 30 }),
                        );
                    }
                    ui.painter().text(
                        pos2(rr.min.x + 10.0, rr.center().y),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::proportional(m.theme.small),
                        Color32::from_rgb(0xdf, 0xe3, 0xec),
                    );
                    if resp.clicked() {
                        acts.sort = Some(s);
                    }
                }
            });
    });
    if !shown.response.contains_pointer()
        && ctx.input(|i| i.pointer.any_pressed())
        && acts.sort.is_none()
        && !acts.sort_open
    {
        acts.sort = Some(now);
    }
}

/// The slot word /equip takes for an item's first slot.
fn equip_slot(bits: u16) -> &'static str {
    const S: [(u16, &str); 14] = [
        (0x1, "main"),
        (0x2, "sub"),
        (0x4, "range"),
        (0x8, "ammo"),
        (0x10, "head"),
        (0x20, "body"),
        (0x40, "hands"),
        (0x80, "legs"),
        (0x100, "feet"),
        (0x200, "neck"),
        (0x400, "waist"),
        (0x1800, "ear1"),
        (0x6000, "ring1"),
        (0x8000, "back"),
    ];
    S.iter().find(|s| bits & s.0 != 0).map_or("main", |s| s.1)
}

fn apply(w: &mut World, a: Acts, all: &[Line], search: &str) {
    let Some(m) = w.master.as_mut() else { return };
    if a.bag.is_some() || a.chip.is_some() || a.finding.is_some() || (a.sel.is_some() && a.sel != m.sel && !a.reveal && m.sel.is_some()) {
        m.pane = Pane::Items;
    }
    if let Some(b) = a.bag {
        m.bag = b;
        m.scroll_to_top = true;
        m.sel = None;
    }
    if let Some(c) = a.chip {
        m.chip = c;
        m.scroll_to_top = true;
    }
    if a.sort_open {
        m.sort_open = !m.sort_open;
    }
    if let Some(s) = a.sort {
        m.sort = s;
        m.sort_open = false;
    }
    if let Some(k) = a.fold
        && !m.folded.remove(&k)
    {
        m.folded.insert(k);
    }
    if let Some(id) = a.sel {
        m.sel = Some(id);
    }
    if a.clear_search {
        m.search.clear();
        m.pad_search = None;
        m.finding = false;
        m.scroll_to_top = true;
    } else if let Some(finding) = a.finding {
        m.finding = finding || m.pad_search.is_some();
    }
    if a.grid {
        m.grid = !m.grid;
    }
    if let Some(v) = a.skip_equipped {
        m.skip_equipped = v;
    }
    if let Some(v) = a.skip_pinned {
        m.skip_pinned = v;
        // Put away's preview follows.
        if m.plan.as_ref().is_some_and(|p| !p.tidy) {
            let pl = put_away(w, all, v);
            if let Some(m) = w.master.as_mut() {
                m.plan = Some(pl);
            }
        }
    }
    let Some(m) = w.master.as_mut() else { return };
    m.option_key = None;
    m.option_parent = None;
    m.option_row = if a.menu.is_some() || a.menu_path.is_some() { 0 } else { a.option_row.unwrap_or(0) };
    if a.menu_close {
        m.menu = None;
    }
    if let Some(menu) = a.menu {
        m.menu = Some(menu);
    }
    if let Some(path) = a.menu_path
        && let Some(menu) = m.menu.as_mut()
    {
        menu.path = path;
    }
    if a.plan_cancel {
        m.plan = None;
    }
    if a.plan_details
        && let Some(p) = m.plan.as_mut()
    {
        p.details = true;
    }
    if a.homes {
        m.homes_open = !m.homes_open;
        m.plan = None;
    }
    if a.plan_run
        && let Some(plan) = m.plan.take()
    {
        run(w, plan);
    }
    if a.tidy {
        let pl = tidy(w);
        if let Some(m) = w.master.as_mut() {
            (m.plan, m.homes_open) = (Some(pl), false);
        }
    }
    if a.put_away {
        let skip = w.master.as_ref().is_none_or(|m| m.skip_pinned);
        let pl = put_away(w, all, skip);
        if let Some(m) = w.master.as_mut() {
            (m.plan, m.homes_open) = (Some(pl), false);
        }
    }
    if let Some((k, c)) = a.set_home {
        set_home(w, k, c);
    }
    // A usable item carried to the hotbars: the bars put it on the slot it's let go over (tlbar.rs).
    if let Some(id) = a.carry {
        w.tl_bar.carry = Some(super::super::timeless::hotbar::Slot::Item { id, to: None });
    }
    if let Some(id) = a.pin {
        favs::toggle(w, favs::Fav::Item(id));
    }
    if let Some((id, to)) = a.gather
        && let Some(l) = all.iter().find(|l| l.id == id)
    {
        match to {
            Some(to) => {
                let moves = gather_moves(w, l, to);
                run(
                    w,
                    Plan {
                        title: String::new(),
                        lines: Vec::new(),
                        moves,
                        sorts: vec![to],
                        foot: None,
                        tidy: false,
                        details: false,
                    },
                );
            }
            None => {
                if let Some(m) = w.master.as_mut() {
                    m.note = Some(("No bag here takes it.".into(), Instant::now()));
                }
            }
        }
    }
    if let Some(p) = a.pick {
        if let Some(m) = w.master.as_mut() {
            m.menu = None;
        }
        pick(w, p, all, search);
    }
}

fn set_home(w: &mut World, k: Kind, c: u8) {
    if w.inv_homes.len() < KINDS.len() {
        w.inv_homes.resize(KINDS.len(), 0xff);
    }
    w.inv_homes[k.index()] = c;
    w.inv_homes_save = true;
    w.sounds.push(Se::Select as u32);
}

fn pick(w: &mut World, p: Pick, all: &[Line], search: &str) {
    let find = |id: u16| all.iter().find(|l| l.id == id);
    match p {
        Pick::SendArtisan(id) => {
            if can_store(w,id){w.lua.type_line(&format!("//journeydeposit {id}"));}
        }
        Pick::Equip(id) => {
            let Some(it) = w.item_info.as_ref().and_then(|i| i.item(id)) else { return };
            let line = format!("/equip {} \"{}\"", equip_slot(it.slots), it.name);
            super::super::textcmd::run(w, &line, super::super::textcmd::Mode::Internal);
        }
        Pick::Use(id) => {
            let Some(it) = w.item_info.as_ref().and_then(|i| i.item(id)) else { return };
            let line = format!("/item \"{}\" <me>", it.name);
            super::super::textcmd::run(w, &line, super::super::textcmd::Mode::Internal);
        }
        Pick::MoveTo(id, to) => {
            if let Some(l) = find(id) {
                // The stacks outside `to`, the first bag's first (one Move to moves the item, not every copy).
                let moves = gather_moves(w, l, to);
                run(
                    w,
                    Plan {
                        title: String::new(),
                        lines: Vec::new(),
                        moves,
                        sorts: vec![to],
                        foot: None,
                        tidy: false,
                        details: false,
                    },
                );
            }
        }
        Pick::MoveAll(like, to) => {
            let skip = w.master.as_ref().is_none_or(|m| m.skip_pinned);
            let moves = moves_of(w, all, to, |l| like.test(w, l), skip);
            run(
                w,
                Plan {
                    title: String::new(),
                    lines: Vec::new(),
                    moves,
                    sorts: vec![to],
                    foot: None,
                    tidy: false,
                    details: false,
                },
            );
        }
        Pick::Fill(c, k) => {
            let moves = moves_of(w, all, c, |l| l.kind == k && (k != Kind::Gear || l.wearable == Some(false)), true);
            run(
                w,
                Plan {
                    title: String::new(),
                    lines: Vec::new(),
                    moves,
                    sorts: vec![c],
                    foot: None,
                    tidy: false,
                    details: false,
                },
            );
        }
        Pick::FillSearch(c) => {
            let hits: Vec<Line> = all.iter().filter(|l| matches(w, l, search)).cloned().collect();
            let moves = moves_of(w, &hits, c, |_| true, true);
            run(
                w,
                Plan {
                    title: String::new(),
                    lines: Vec::new(),
                    moves,
                    sorts: vec![c],
                    foot: None,
                    tidy: false,
                    details: false,
                },
            );
        }
        Pick::Empty(c, to) => {
            let pinned = |id: u16| favs::is(w, favs::Fav::Item(id));
            let moves: Vec<Move> = stacks(w, c)
                .into_iter()
                .filter(|s| !s.equipped && !pinned(s.id) && takes(w, to, s.id))
                .map(|s| Move { from: c, to, index: s.index, id: s.id, n: s.count })
                .collect();
            run(
                w,
                Plan {
                    title: String::new(),
                    lines: Vec::new(),
                    moves,
                    sorts: vec![to],
                    foot: None,
                    tidy: false,
                    details: false,
                },
            );
        }
        Pick::Home(c, k) => {
            let now = home_of(w, k);
            set_home(w, k, if now == Some(c) { 0xff } else { c });
        }
        Pick::Sort(c) => {
            gitems::auto_sort_c(w, c);
            w.sounds.push(Se::Select as u32);
        }
        Pick::Pin(id) => favs::toggle(w, favs::Fav::Item(id)),
        Pick::Drop(id) => {
            if let Some((index, _)) = all.iter().find(|l| l.id == id).and_then(|l| drop_stack(w, l)) {
                w.confirm = Some((super::super::Confirm::Drop { c: gitems::INVENTORY, index, id, stage: 0 }, false));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_wrap_skip_disabled_and_restore_parent() {
        use egui::Key::*;
        let entry = |off,sub| Entry { label:String::new(), note:String::new(), pick:None, sub, off };
        let rows = [entry(false,None),entry(true,None),entry(false,Some(MOVE_ALL))];
        assert_eq!(option_cursor(&rows,0,None,Some(ArrowDown)),Some(2));
        assert_eq!(option_cursor(&rows,0,None,Some(ArrowUp)),Some(2));
        assert_eq!(option_cursor(&rows,0,Some(MOVE_ALL),None),Some(2));
        assert_eq!(option_cursor(&rows,1,None,Some(Enter)),None);
        assert_eq!(option_cursor(&rows[1..2],0,None,Some(ArrowUp)),None);
        assert_eq!(option_cursor(&[],0,None,None),None);
    }

    #[test]
    fn pad_browse_reaches_every_bag_and_filter_without_moving_items() {
        use egui::Key::*;
        let mut m = Master::new(None,None);
        let bags = [0,5,7];
        assert!(m.browse(ArrowLeft,&bags));
        for id in [0,5,7,ARTISAN] {
            assert!(m.browse(ArrowDown,&bags));
            assert_eq!(m.bag,Some(id));
        }
        m.browse(PageUp,&bags);
        assert_eq!(m.bag,None);
        m.browse(ArrowRight,&bags);
        for i in 0..CHIPS.len() {
            m.chip_centers[i] = pos2((i % 7) as f32 * 45., (i / 7) as f32 * 30.);
        }
        m.browse(ArrowUp,&bags);
        assert_eq!(m.pane,Pane::Filters);
        for (c,_) in CHIPS.into_iter().take(7) {
            assert_eq!(m.chip,c);
            m.browse(ArrowRight,&bags);
        }
        assert_eq!(m.chip,Chip::RareEx);
        m.browse(ArrowDown,&bags);
        assert_eq!(m.chip,Chip::Split);
        m.browse(ArrowUp,&bags);
        assert_eq!(m.chip,Chip::Gear);
        m.browse(ArrowDown,&bags);
        m.browse(ArrowLeft,&bags);
        assert_eq!(m.chip,Chip::New);
        m.browse(ArrowUp,&bags);
        assert_eq!(m.chip,Chip::All);
        m.browse(ArrowDown,&bags);
        m.browse(ArrowDown,&bags);
        assert_eq!(m.pane,Pane::Items);
        assert!(m.queue.is_empty());
    }

    #[test]
    fn names_and_kinds() {
        assert_eq!(bag_name(6), "Sack");
        assert_eq!(bag_name(4), "Locker");
        assert_eq!(bag_name(ARTISAN), "Artisan");
        let mut it = crate::dat::items::Item::default();
        it.item_type = 8;
        assert_eq!(kind_of(&it), Kind::Crystals);
        it.item_type = 7;
        it.name = "Scroll of Cure".into();
        assert_eq!(kind_of(&it), Kind::Scrolls);
        it.name = "Echo Drops".into();
        assert_eq!(kind_of(&it), Kind::Usable);
    }

    #[test]
    fn job_lines() {
        let mut it = crate::dat::items::Item::default();
        it.item_type = 5;
        it.level = 75;
        it.jobs = 1 << 6;
        assert_eq!(job_line(&it), format!("Lv75 · {}", gitems::JOBS[6]));
        it.jobs = 0x7f_fffe;
        assert_eq!(job_line(&it), "Lv75 · All Jobs");
    }

    #[test]
    fn equip_slots() {
        assert_eq!(equip_slot(0x6000), "ring1");
        assert_eq!(equip_slot(0x20), "body");
    }
}
