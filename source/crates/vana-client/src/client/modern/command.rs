//! The modern Command Menu (the main menu, "-"): the retail menu's rows, organised in categories with the pack's
//! icons; a category opens its rows in a submenu beside it. Arrows and Enter or the mouse; a pick runs the retail row
//! (client/mod.rs's menu dispatch) through `World::menu_click`.

use super::super::{World, menu_disabled_on, monstrosity};
use super::{Panels, Title};
use crate::audio::Ui as Se;

/// A row: its label, the pack's icon, and the retail row it runs (page, child) or the submenu it opens.
pub struct Entry {
    label: &'static str,
    icon: &'static str,
    kind: Kind,
}

enum Kind {
    Row(u8, u16),
    Sub(&'static [Entry]),
    /// Ours: the Journal on its Records of Eminence tab (retail reaches them through Quests).
    Roe,
    /// Ours: the GM window (gmwin.rs), listed only while the server gives a GM level above 0.
    Gm,
    /// Timeless XI: the friends list (timeless/friends.rs).
    Friends,
    /// Timeless XI: Director Mode's window (timeless/director.rs).
    Director,
    /// Timeless XI: HD Lab's window (timeless/hdlab.rs), listed only for a GM or on the developer's PC.
    HdLab,
    /// Timeless XI: the master inventory (master.rs): Items as one row, every bag in it (owner 2026-12-11).
    Master,
    /// Timeless XI: Synthesis opens the Timeless Artisan mod's window (`//artisan`); without the mod, retail's
    /// Synthesis row as before (owner 2026-12-10).
    Artisan,
    Tool(&'static str, &'static str),
    /// Timeless XI: a bag carried anywhere (Mog Satchel, Sack, Case, the wardrobes), opened as retail's /satchel etc.
    /// do (items::open_daf70); owner 2026-12-09: the bags belong under Items, not only Social > View House.
    Bag(u8),
}

const fn row(label: &'static str, icon: &'static str, page: u8, id: u16) -> Entry {
    Entry { label, icon, kind: Kind::Row(page, id) }
}

const SOCIAL: &[Entry] = &[
    Entry { label: "Friends", icon: "icons/favorites", kind: Kind::Friends },
    row("Party", "icons/party", 0, 6),
    row("Trade", "icons/trade", 0, 7),
    row("Linkshell", "icons/linkshell", 0, 9),
    row("Search", "icons/find", 0, 8),
    row("Communication", "icons/emote", 1, 9),
    row("View House", "icons/mog_house", 1, 4),
    row("Set Bazaar", "icons/currency", 1, 5),
];
const JOURNAL: &[Entry] = &[
    row("Missions", "icons/quest", 1, 1),
    row("Quests", "icons/quest_log", 1, 2),
    row("Key Items", "icons/key", 1, 3),
];
const WORLD: &[Entry] = &[
    row("Map", "icons/map", 0, 12),
    row("Region Info", "icons/find", 0, 11),
    row("Current Time", "icons/timer", 1, 10),
];
const SYSTEM: &[Entry] = &[
    row("Macros", "icons/macro", 1, 6),
    row("Config", "icons/config", 1, 7),
    Entry { label: "Timeless Menu", icon: "icons/timer", kind: Kind::Tool("//tm", "Open your tools or restore a hidden hourglass.") },
    Entry { label: "Getting Started", icon: "icons/help", kind: Kind::Tool("/gettingstarted", "Revisit the guided tour at any time.") },
    Entry { label: "UI Modes", icon: "icons/config", kind: Kind::Tool("/uimodes", "Show hidden panels or choose which ones appear in each layout.") },
    row("Help Desk", "icons/help", 1, 8),
    row("Log Out", "icons/cancel", 1, 12),
    row("Shut Down", "icons/system", 1, 11),
];
/// System with Director Mode, on the developer's PC only (`looks::dev_enabled`; owner 2026-12-09: Director Mode
/// is for him alone). Players never see the row.
const SYSTEM_DEV: &[Entry] = &[
    row("Macros", "icons/macro", 1, 6),
    row("Config", "icons/config", 1, 7),
    Entry { label: "Director Mode", icon: "icons/map", kind: Kind::Director },
    Entry { label: "Timeless Menu", icon: "icons/timer", kind: Kind::Tool("//tm", "Open your tools or restore a hidden hourglass.") },
    Entry { label: "Getting Started", icon: "icons/help", kind: Kind::Tool("/gettingstarted", "Revisit the guided tour at any time.") },
    Entry { label: "UI Modes", icon: "icons/config", kind: Kind::Tool("/uimodes", "Show hidden panels or choose which ones appear in each layout.") },
    row("Help Desk", "icons/help", 1, 8),
    row("Log Out", "icons/cancel", 1, 12),
    row("Shut Down", "icons/system", 1, 11),
];
/// Items: the inventory (retail's row) and the bags that open anywhere. The Mog Safe, Storage and Locker stay with
/// the moogle (Social > View House lists every bag, as retail's does).
const ITEMS: &[Entry] = &[
    row("Inventory", "icons/items", 0, 4),
    Entry { label: "Mog Satchel", icon: "icons/items", kind: Kind::Bag(5) },
    Entry { label: "Mog Sack", icon: "icons/items", kind: Kind::Bag(6) },
    Entry { label: "Mog Case", icon: "icons/items", kind: Kind::Bag(7) },
    Entry { label: "Mog Wardrobe", icon: "icons/equipment", kind: Kind::Bag(8) },
    row("View House", "icons/mog_house", 1, 4),
];
const TOP: &[Entry] = &[
    row("Status", "icons/status", 0, 1),
    row("Equipment", "icons/equipment", 0, 2),
    Entry { label: "Items", icon: "icons/items", kind: Kind::Sub(ITEMS) },
    row("Magic", "icons/magic", 0, 3),
    row("Abilities", "icons/abilities", 0, 5),
    Entry { label: "Social", icon: "icons/party", kind: Kind::Sub(SOCIAL) },
    Entry { label: "Journal", icon: "icons/quest_log", kind: Kind::Sub(JOURNAL) },
    // Timeless XI: its own row below Journal (owner 2026-12-10).
    Entry { label: "Records of Eminence", icon: "icons/quest_log", kind: Kind::Roe },
    Entry { label: "Map", icon: "icons/map", kind: Kind::Sub(WORLD) },
    Entry { label: "Synthesis", icon: "icons/craft", kind: Kind::Artisan },
    Entry { label: "System", icon: "icons/system", kind: Kind::Sub(SYSTEM) },
];
/// In the Mog House retail's row 12 is Mog House, not Map (FUN_1013ff90): a separate row here, the map's
/// category keeping Region Info and Current Time.
const WORLD_MH: &[Entry] = &[row("Region Info", "icons/find", 0, 11), row("Current Time", "icons/timer", 1, 10)];
const TOP_MH: &[Entry] = &[
    row("Status", "icons/status", 0, 1),
    row("Equipment", "icons/equipment", 0, 2),
    Entry { label: "Items", icon: "icons/items", kind: Kind::Sub(ITEMS) },
    row("Magic", "icons/magic", 0, 3),
    row("Abilities", "icons/abilities", 0, 5),
    row("Mog House", "icons/mog_house", 0, 12),
    Entry { label: "Social", icon: "icons/party", kind: Kind::Sub(SOCIAL) },
    Entry { label: "Journal", icon: "icons/quest_log", kind: Kind::Sub(JOURNAL) },
    // Timeless XI: its own row below Journal (owner 2026-12-10).
    Entry { label: "Records of Eminence", icon: "icons/quest_log", kind: Kind::Roe },
    Entry { label: "World", icon: "icons/map", kind: Kind::Sub(WORLD_MH) },
    Entry { label: "Synthesis", icon: "icons/craft", kind: Kind::Artisan },
    Entry { label: "System", icon: "icons/system", kind: Kind::Sub(SYSTEM) },
];

const GM: Entry = Entry { label: "Game Master", icon: "icons/system", kind: Kind::Gm };
const HDLAB: Entry = Entry { label: "HD Lab", icon: "icons/config", kind: Kind::HdLab };

/// The top level: the Mog House's in the Mog House (not in Monstrosity, whose row 12 stays the map), and Game
/// Master last for a GM.
fn top(w: &World) -> Vec<&'static Entry> {
    let list = if w.myroom.is_some() && !monstrosity::active(w) { TOP_MH } else { TOP };
    let dev = crate::client::timeless::looks::dev_enabled();
    list.iter()
        .map(|e| if dev && matches!(e.kind, Kind::Sub(_)) && e.label == "System" { &SYSTEM_DEV_ENTRY } else { e })
        .map(|e| {
            if super::timeless_now() && matches!(e.kind, Kind::Sub(_)) && e.label == "Items" {
                &MASTER_ENTRY
            } else if super::timeless_now() && e.label == "Journal" {
                &BOOK_ENTRY
            } else {
                e
            }
        })
        .chain((w.gm.level > 0).then_some(&GM))
        .chain(super::super::timeless::hdlab::allowed(w).then_some(&HDLAB))
        .collect()
}
/// Timeless XI: Items in the Timeless interface, the master inventory in place of the bags' submenu.
const BOOK_ENTRY: Entry = Entry {
    label: "Journal", icon: "icons/quest_log",
    kind: Kind::Tool("/journal", "Missions, quests, world atlas, Journey and Records of Eminence."),
};
const MASTER_ENTRY: Entry = Entry { label: "Items", icon: "icons/items", kind: Kind::Master };
const SYSTEM_DEV_ENTRY: Entry = Entry { label: "System", icon: "icons/system", kind: Kind::Sub(SYSTEM_DEV) };

/// The top level's and Journal's rows (label, icon, opens a submenu), for modern-shot's row comparison.
pub(super) fn sample() -> [Vec<(&'static str, &'static str, bool)>; 2] {
    let rows = |l: &[Entry]| l.iter().map(|e| (e.label, e.icon, matches!(e.kind, Kind::Sub(_)))).collect();
    [rows(TOP), rows(JOURNAL)]
}

/// Returning from Items resumes the selected row. A fresh menu still starts on Status.
pub(super) fn resume_items(w: &mut World, parent: usize) {
    let row = top(w).iter().position(|e| matches!(e.kind, Kind::Master)).unwrap_or(0);
    w.cmd = CmdMenu { top: row, sub: None, left: w.cmd.left, shown: true };
    w.menu = Some(parent);
}

/// The menu's cursor: the top row, and the submenu's row while one is open.
#[derive(Clone, Copy, Debug, Default)]
pub struct CmdMenu {
    pub top: usize,
    pub sub: Option<usize>,
    /// The submenu opens at the menu's left: no room at its right (the menu at the screen's right edge, its default).
    /// The category rows' arrows point that way.
    pub left: bool,
    /// Timeless XI: the menu was on screen last frame; opened again, it starts at the top level's first row
    /// (owner 2026-12-10: it came back on the submenu row it was left at).
    pub shown: bool,
}

/// Timeless XI: the menu just opened starts fresh: the top level, its first row, no submenu.
fn fresh(w: &mut World) {
    if w.menu.is_none() {
        w.cmd.shown = false;
    } else if !w.cmd.shown {
        w.cmd = CmdMenu { left: w.cmd.left, shown: true, ..Default::default() };
    }
}

/// Whether the Timeless Artisan mod is on (its /artisan command is there).
fn artisan_on(w: &World) -> bool {
    w.lua.takes("/artisan")
}

/// A row's label where the retail menu swaps it (FUN_10140070): Customization in Monstrosity.
fn label(w: &World, e: &Entry) -> &'static str {
    match e.kind {
        Kind::Row(0, 2) if monstrosity::active(w) => "Customization",
        Kind::Artisan if artisan_on(w) => "Artisan",
        _ => e.label,
    }
}

fn disabled(w: &World, e: &Entry) -> bool {
    match e.kind {
        Kind::Row(page, id) => menu_disabled_on(w, page).contains(&id),
        // As Quests.
        Kind::Roe => menu_disabled_on(w, 1).contains(&2),
        Kind::Tool("/journal", _) => false,
        Kind::Tool(cmd, _) => !super::super::getting_started::loaded(w, cmd),
        Kind::Artisan => !artisan_on(w) && menu_disabled_on(w, 0).contains(&10),
        Kind::Bag(c) => !bag_usable(w, c),
        Kind::Sub(_) | Kind::Gm | Kind::Director | Kind::HdLab | Kind::Friends | Kind::Master => false,
    }
}

/// A carried bag this character has: the Mog Satchel needs 30 slots or more (retail's own gate in /satchel), the
/// Sack, Case and wardrobes any size (0 = not unlocked), wardrobes 3..8 their account feature too.
fn bag_usable(w: &World, c: u8) -> bool {
    let size = w.inv.sizes[c as usize];
    let open = if c == 5 { size >= 0x1e } else { size > 0 };
    open && super::super::equipwin::bag_open(w, c)
}

/// Up / Down move (wrapping, 0001), Right / Enter open a category (0002), Left / Escape go back (0003), Enter on a row
/// runs it; Escape on the top level closes the menu.
pub fn key(w: &mut World, key: egui::Key) {
    use egui::Key as K;
    fresh(w);
    let mut c = w.cmd;
    let top = top(w);
    c.top = c.top.min(top.len() - 1);
    let sub = match top[c.top].kind {
        Kind::Sub(s) => Some(s),
        Kind::Row(..)
        | Kind::Roe
        | Kind::Artisan | Kind::Tool(..)
        | Kind::Master
        | Kind::Gm
        | Kind::Director
        | Kind::HdLab
        | Kind::Friends
        | Kind::Bag(_) => None,
    };
    match (c.sub, key) {
        (None, K::ArrowDown | K::ArrowUp) => {
            let n = top.len();
            c.top = if key == K::ArrowDown { (c.top + 1) % n } else { (c.top + n - 1) % n };
            w.sounds.push(Se::Cursor as u32);
        }
        (Some(k), K::ArrowDown | K::ArrowUp) => {
            let n = sub.map_or(1, |s| s.len());
            c.sub = Some(if key == K::ArrowDown { (k + 1) % n } else { (k + n - 1) % n });
            w.sounds.push(Se::Cursor as u32);
        }
        (None, K::ArrowRight | K::Enter) if sub.is_some() => {
            c.sub = Some(0);
            w.sounds.push(Se::Select as u32);
        }
        (None, K::Enter) => pick(w, top[c.top]),
        (Some(k), K::Enter) => {
            if let Some(e) = sub.and_then(|s| s.get(k)) {
                pick(w, e);
            }
        }
        (Some(_), K::ArrowLeft | K::Escape) => {
            c.sub = None;
            w.sounds.push(Se::Cancel as u32);
        }
        (None, K::Escape) => w.menu = None,
        _ => {}
    }
    w.cmd = c;
}

/// What the top bar shows for the cursor: a retail row's (page, child), else a title and help of ours.
pub enum BarFocus {
    Row(u8, u16),
    Text(&'static str, String),
}

pub fn bar_focus(w: &World) -> BarFocus {
    let c = w.cmd;
    let list = top(w);
    let top = list[c.top.min(list.len() - 1)];
    let e = match (&top.kind, c.sub) {
        (Kind::Sub(s), Some(k)) => s.get(k).unwrap_or(top),
        _ => top,
    };
    match e.kind {
        Kind::Row(page, id) => BarFocus::Row(page, id),
        Kind::Roe => {
            BarFocus::Text("Records of Eminence", "View your Records of Eminence objectives and progress.".into())
        }
        Kind::Tool(_, help) => BarFocus::Text(e.label, help.into()),
        Kind::Artisan if artisan_on(w) => BarFocus::Text(
            "Artisan",
            "Timeless Artisan: every recipe with your chances, Favorites, guild items, the craft queue and crafting storage."
                .into(),
        ),
        Kind::Artisan => BarFocus::Row(0, 10),
        Kind::Master => BarFocus::Text("Items", "Every bag in one place: search, move and put things away.".into()),
        Kind::Gm => BarFocus::Text("Game Master", format!("GM commands for your level ({}).", w.gm.level)),
        Kind::Friends => BarFocus::Text("Friends", "See who is online and where, and add friends.".into()),
        Kind::HdLab => BarFocus::Text(
            "HD Lab",
            "Compare the HD look with retail: one switch, saved views, test lights and the frame rate.".into(),
        ),
        Kind::Director => BarFocus::Text(
            "Director Mode",
            "Film and photograph Vana'diel: free camera, shots, time, weather and looks (Ctrl+Shift+D).".into(),
        ),
        Kind::Bag(c) if !bag_usable(w, c) => {
            BarFocus::Text(e.label, format!("This character doesn't have a {} yet.", e.label))
        }
        Kind::Bag(8) => BarFocus::Text("Mog Wardrobe", "Your Mog Wardrobes: gear you can equip from anywhere.".into()),
        Kind::Bag(_) => BarFocus::Text(e.label, format!("Open your {}, wherever you are.", e.label)),
        Kind::Sub(s) => BarFocus::Text(e.label, s.iter().map(|r| label(w, r)).collect::<Vec<_>>().join(", ") + "."),
    }
}

/// A row: refused with 0004 while disabled, else the retail row runs.
fn pick(w: &mut World, e: &Entry) {
    if disabled(w, e) && !matches!(e.kind, Kind::Sub(_)) {
        w.sounds.push(Se::Error as u32);
        return;
    }
    if w.timeless && let Some(menu) = w.menu && !matches!(e.kind, Kind::Master | Kind::Sub(_) | Kind::Row(1, 11 | 12)) {
        // A mouse pick can precede the cursor update. Snapshot the actual row.
        let mut origin = w.cmd;
        for (i, item) in top(w).iter().enumerate() {
            if std::ptr::eq(*item, e) { origin.top = i; origin.sub = None; break; }
            if let Kind::Sub(list) = item.kind && let Some(j) = list.iter().position(|x| std::ptr::eq(x,e)) {
                origin.top = i;
                origin.sub = Some(j);
                break;
            }
        }
        origin.shown = true;
        w.padx.parent = Some((menu, origin, false, 0));
    }
    match e.kind {
        Kind::Row(page, id) => w.menu_click = Some((page, id)),
        Kind::Roe if w.timeless => {
            w.menu = None;
            super::field_journal::open_page(w, super::field_journal::Page::Records);
        }
        Kind::Roe => {
            w.menu_click = Some((1, 2));
            w.journal_roe = Some(0);
        }
        Kind::Tool(cmd, _) => {
            w.menu = None;
            w.sounds.push(Se::Select as u32);
            super::super::textcmd::run(w, cmd, super::super::textcmd::Mode::Internal);
        }
        Kind::Artisan if artisan_on(w) => {
            w.menu = None;
            w.sounds.push(Se::Select as u32);
            super::super::textcmd::run(w, "//artisan", super::super::textcmd::Mode::Internal);
        }
        Kind::Artisan => w.menu_click = Some((0, 10)),
        Kind::Master => {
            let parent = w.menu.take();
            super::master::open(w, None, None);
            if let Some(items) = &mut w.master {
                items.return_menu = parent;
            }
        }
        Kind::Gm => {
            w.gm.open = true;
            w.menu = None;
            w.sounds.push(Se::Select as u32);
        }
        Kind::Friends => {
            super::super::timeless::friends::toggle(w);
            w.menu = None;
            w.sounds.push(Se::Select as u32);
        }
        Kind::Director => {
            super::super::timeless::director::open(w);
            w.menu = None;
            w.sounds.push(Se::Select as u32);
        }
        Kind::HdLab => {
            super::super::timeless::hdlab::open(w);
            w.menu = None;
            w.sounds.push(Se::Select as u32);
        }
        Kind::Bag(c) => {
            if super::super::items::open_daf70(w, c, c == 5, false) {
                w.menu = None;
                w.sounds.push(Se::Select as u32);
            } else {
                w.sounds.push(Se::Error as u32);
            }
        }
        Kind::Sub(_) => {}
    }
}

/// One list of rows; the row clicked.
fn rows(
    ui: &mut egui::Ui,
    m: &super::Modern,
    w: &World,
    list: &[&Entry],
    cursor: Option<usize>,
    open: Option<usize>,
    left: bool,
) -> Option<usize> {
    let mut clicked = None;
    for (k, e) in list.iter().enumerate() {
        let on = cursor == Some(k) || open == Some(k);
        let resp = super::rows::menu_row(
            ui,
            m,
            e.icon,
            label(w, e),
            on,
            disabled(w, e),
            matches!(e.kind, Kind::Sub(_)),
            left,
            false,
        );
        if resp.clicked() {
            clicked = Some(k);
        }
    }
    clicked
}

/// The submenu's width and its gap from the menu.
const SUB_WIDTH: f32 = 250.0;
const SUB_GAP: f32 = 12.0;

// Only restore after observing a child. Refused actions must never reopen a menu later.
fn return_to_parent(w: &mut World) {
    let Some((menu, cursor, seen, frames)) = w.padx.parent.take() else { return };
    if !w.timeless || !w.in_scene() || w.ko_open || w.event.is_some() { return; }
    if w.menu.is_some() {
        if seen { w.cmd = cursor; }
        else if frames < 3 { w.padx.parent = Some((menu,cursor,false,frames+1)); }
        return;
    }
    let active = super::super::window_over_actions(w) || w.tlmap.full.is_some()
        || w.tl_friends.prefs.open || w.uimodes_open || w.tl_bar.book.is_some()
        || w.padcfg.open || w.angler.guide.open || w.lua.timeless_menu_open()
        || w.tl_fish.play.is_some() || w.prompt.is_some() || w.gm.open
        || w.tour.waiting_for_child() || w.tlmap.book.has_child();
    if active || (!seen && frames < 6) {
        w.padx.parent = Some((menu,cursor,seen || active,frames.saturating_add(1)));
    } else if seen {
        w.menu = Some(menu);
        w.cmd = cursor;
    }
}

pub fn draw(p: &mut Panels, w: &mut World) {
    return_to_parent(w);
    fresh(w);
    if w.menu.is_none() || w.main_off {
        return;
    }
    let m = p.m;
    let list_top = top(w);
    w.cmd.top = w.cmd.top.min(list_top.len() - 1);
    let c = w.cmd;
    let mut top_click = None;
    let rect = p.panel("command", Some(Title { icon: None, text: "Menu", note: None, name: false }), 250.0, |ui| {
        top_click = rows(ui, m, w, &list_top, c.sub.is_none().then_some(c.top), c.sub.map(|_| c.top), c.left);
    });
    let mut c = w.cmd;
    // A click takes a row (a category opens beside the menu); hovering only lights it.
    if let Some(k) = top_click {
        c.top = k;
        match list_top[k].kind {
            Kind::Sub(_) => {
                c.sub = Some(0);
                w.sounds.push(Se::Select as u32);
            }
            Kind::Row(..)
            | Kind::Roe
            | Kind::Artisan | Kind::Tool(..)
            | Kind::Master
            | Kind::Gm
            | Kind::Director
            | Kind::HdLab
            | Kind::Friends
            | Kind::Bag(_) => pick(w, list_top[k]),
        }
    }
    // The submenu opens at the right of the menu, as the rows' arrows point, level with its category; at the left when
    // it would run past the screen's right edge (the arrows turn to match from the next frame).
    let Some(r) = rect else {
        w.cmd = c;
        return;
    };
    c.left = r.max.x + SUB_GAP + SUB_WIDTH > p.ctx.content_rect().max.x;
    w.cmd = c;
    let Kind::Sub(list) = list_top[c.top].kind else { return };
    let Some(sub) = c.sub else { return };
    let x = if c.left { r.min.x - SUB_GAP - SUB_WIDTH } else { r.max.x + SUB_GAP };
    let mut sub_click = None;
    p.panel_at(
        "command sub",
        Some(Title { icon: Some(list_top[c.top].icon), text: list_top[c.top].label, note: None, name: false }),
        SUB_WIDTH,
        egui::pos2(x, r.min.y),
        |ui| {
            sub_click = rows(ui, m, w, &list.iter().collect::<Vec<_>>(), Some(sub), None, false);
        },
    );
    if let Some(k) = sub_click
        && let Some(e) = list.get(k)
    {
        w.cmd.sub = Some(k);
        pick(w, e);
    }
}
