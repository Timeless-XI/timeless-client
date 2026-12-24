//! Character-local bookmarks and transient, server-authoritative readouts.
use super::super::{Modern, tlguide};
use super::*;
use crate::client::NetCommand;
use std::time::{Duration, Instant};

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub(super) enum Recent {
    Guide(u32),
    Map(u16),
    Recipe(u32),
    Gear(u16),
    Monster(u32, String),
}
impl Recent {
    fn key(&self) -> (u8, u32) {
        match self {
            Self::Guide(i) => (0, *i),
            Self::Map(i) => (1, *i as u32),
            Self::Recipe(i) => (2, *i),
            Self::Gear(i) => (3, *i as u32),
            Self::Monster(i, _) => (4, *i),
        }
    }
    pub(super) fn title(&self, view: &View) -> Option<(&'static str, &'static str, String)> {
        Some(match self {
            Self::Guide(i) => {
                let e = entry(*i)?;
                (if e.mission() { "Mission" } else { "Quest" }, "icons/quest", e.name.clone())
            }
            Self::Map(z) => ("Map", "icons/map", view.names.get(*z as usize)?.clone()),
            Self::Recipe(i) => ("Recipe", "icons/items", index().recipes.iter().find(|r| r.4 == *i)?.2.clone()),
            Self::Gear(i) => ("Equipment", "icons/equipment", planning::gear_name(*i)?),
            Self::Monster(_, name) => ("NM Atlas", "icons/map", name.clone()),
        })
    }
}

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Memory {
    queries: [String; 5],
    filters: [usize; 3],
    expanded: BTreeSet<String>,
    region: usize,
    zone: Option<u16>,
    reveal: [Option<u32>; 2],
    craft: usize,
    job: usize,
    level: u8,
    material: Option<u16>,
    pub(super) gear: Option<u16>,
    basket: bool,
    wishlist: bool,
    outfit: bool,
    owned: bool,
    ingredient: bool,
    pub(super) recent: Vec<Recent>,
    pub(super) history: Vec<String>,
    pub(super) pin: Option<(u32, String)>,
    pub(super) hidden: [bool; 5],
    folded: bool,
    plain: bool,
    notify_nm: bool,
    #[serde(default)]
    visits: Vec<(u16,u32)>,
    quiet: bool,
    pub(super) detail: [f32; 2],
}
impl Memory {
    pub(super) fn remember(&mut self, r: Recent) {
        if self.recent.first() == Some(&r) {
            return;
        }
        self.recent.retain(|x| x.key() != r.key());
        self.recent.insert(0, r);
        self.recent.truncate(5);
    }
    fn log(&mut self, line: String) {
        if self.history.first() != Some(&line) {
            self.history.insert(0, line);
            self.history.truncate(32);
        }
    }
}
#[derive(Default)]
pub(super) struct Live {
    last_zone: Option<u16>,
    quote: Option<Quote>,
    requested: Option<(u16, u16, Instant)>,
    pin: Option<(u32, u8, u32, u32, Instant)>,
    polled: Option<Instant>,
    pub(super) flash: Option<Instant>,
    pub(super) settings: bool,
    pub(super) restore_detail: bool,
    pub(super) atlas_return: Option<(Instant, bool)>,
    pub(super) dirty: Option<Instant>,
    pub(super) last_mission: Option<Instant>,
}
impl Book {
    fn search_slot(&self) -> Option<usize> {
        match self.saved.tab {
            0..=2 => Some(self.saved.tab),
            3 if self.topic == 2 => Some(3),
            3 if self.topic == 8 => Some(4),
            _ => None,
        }
    }
    pub(super) fn capture(&mut self) {
        if self.home {
            return;
        }
        let slot = self.search_slot();
        let t = self.saved.tab;
        let m = &mut self.saved.memory;
        if let Some(i) = slot {
            m.queries[i].clone_from(&self.query);
        }
        if t < 3 {
            m.filters[t] = self.filter;
        }
        if t < 2 {
            m.reveal[t] = self.reveal;
        }
        if t == 2 {
            m.expanded.clone_from(&self.expanded);
            m.region = self.east;
            m.zone = self.cursor_zone;
        }
        let p = &self.planning;
        m.job = p.job;
        m.level = p.level;
        m.gear = p.compare;
        m.material = p.material;
        m.craft = self.craft;
        m.basket = p.basket;
        m.wishlist = p.wishlist;
        m.outfit = p.outfit;
        m.owned = p.only_owned;
        m.ingredient = p.ingredient;
    }
    pub(super) fn restore_memory(&mut self) {
        let m = &self.saved.memory;
        self.expanded.clone_from(&m.expanded);
        self.east = m.region.min(1);
        self.cursor_zone = m.zone;
        self.craft = m.craft.min(8);
        let p = &mut self.planning;
        p.job = m.job.min(18);
        p.level = m.level.min(75);
        p.material = m.material;
        p.compare = m.gear;
        p.basket = m.basket && !self.saved.plan.batches.is_empty();
        p.wishlist = m.wishlist && !self.saved.plan.wish.is_empty();
        p.outfit = m.outfit;
        p.only_owned = m.owned;
        p.ingredient = m.ingredient;
        self.restore_section();
    }
    pub(super) fn restore_section(&mut self) {
        let t = self.saved.tab;
        let m = &self.saved.memory;
        if let Some(i) = self.search_slot() {
            self.query.clone_from(&m.queries[i]);
        }
        if t == 3 && matches!(self.topic, 2 | 8) {
            self.planning.reveal = true;
        }
        if t < 3 {
            self.filter = m.filters[t].min(if t == 2 { 3 } else { 10 });
            self.reset_scroll = true;
        }
        if t < 2 {
            self.reveal = m.reveal[t];
            self.reveal_selected = false;
            self.live.restore_detail = true;
        }
        if t == 2 {
            self.east = m.region.min(1);
            self.cursor_zone = m.zone;
        }
    }
    pub(super) fn detail_scroll(&mut self, tab: usize, area: egui::ScrollArea) -> egui::ScrollArea {
        if std::mem::take(&mut self.live.restore_detail) {
            area.vertical_scroll_offset(self.saved.memory.detail[tab])
        } else {
            area
        }
    }
    pub(super) fn detail_position(&mut self, tab: usize, y: f32) {
        self.saved.memory.detail[tab] = y;
    }
    pub(super) fn visit_recent(&mut self, r: Recent, view: &View, act: &mut Option<Action>) {
        match r {
            Recent::Guide(id) => {
                if let Some(e) = entry(id) {
                    adventure::visit(self, e);
                    self.reveal = Some(id);
                }
            }
            Recent::Map(z) => {
                if let Some(page) = view.gu.and_then(|g| pages(g.map_regions(), z).into_iter().next()) {
                    *act = Some(Action::Preview(page, None));
                }
            }
            Recent::Recipe(id) => {
                self.tab(3);
                self.topic = 2;
                self.last_topic = 2;
                self.craft = 0;
                self.query.clear();
                self.planning.basket = false;
                self.planning.reveal = true;
                self.planning.material = None;
                self.saved.plan.recipe = Some(id);
                self.choice = 0;
            }
            Recent::Gear(id) => {
                self.tab(3);
                self.topic = 8;
                self.last_topic = 8;
                self.query.clear();
                planning::revisit(self, id);
            }
            Recent::Monster(id, _) => *act = Some(Action::Monster(id)),
        }
    }
}

#[derive(Clone)]
pub(in crate::client::modern) struct Quote {
    id: u16,
    zone: u16,
    at: Instant,
    values: [i32; 9],
}
impl Quote {
    pub(in crate::client::modern) fn draw(&self, ui: &mut Ui, m: &Modern) {
        let [next, first, max, power, gil, tabs, wait, gate, full] = self.values;
        let left = (wait as u64).saturating_sub(self.at.elapsed().as_secs());
        let status = if wait == 0 {
            "Eligible".into()
        } else if left == 0 {
            "Refreshing…".into()
        } else {
            clock(left)
        };
        let text = if gate > 0 {
            format!("Next completion · 0 EXP   ·   Requires level {gate}")
        } else {
            format!("Next completion · {next} EXP")
        };
        ui.label(RichText::new(text).strong().color(m.theme.color("tp")));
        ui.label(format!("{gil} gil · {status}"));
        ui.label(if full != 0 { "Tabs · At capacity".into() } else { format!("{tabs} tabs · {status}") });
        ui.push_id(("award", self.id), |ui| {
            ui.collapsing("EXP details", |ui| {
                if power < 0 {
                    ui.label(format!("Fixed award · {first} EXP"));
                } else {
                    ui.label(format!("First · {first} EXP     Maximum · {max} EXP"));
                    ui.label(format!("Prowess · {power}/25   (+{}%)", power * 4));
                    ui.weak("Bonus progress resets when Prowess expires.");
                }
            });
        });
        if left > 0 {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
    }
}
fn clock(seconds: u64) -> String {
    if seconds >= 3600 {
        format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
    } else {
        format!("{:02}:{:02}", seconds / 60, seconds % 60)
    }
}
fn ask(w: &World, cmd: &str) {
    let mut body = vec![0, 0, 127];
    body.extend_from_slice(format!("CM|na {cmd}").as_bytes());
    body.push(0);
    while body.len() % 4 != 0 {
        body.push(0);
    }
    let _ = w.net.commands.send(NetCommand::Packet { id: 0x0B5, body });
}
pub(in crate::client::modern) fn quote(w: &mut World, id: u16) -> Option<Quote> {
    if id == 0 || id > 4095 {
        return None;
    }
    let zone = w.pos_zone;
    let live = &w.tlmap.book.live;
    let current = live.quote.as_ref().filter(|q| q.id == id && q.zone == zone && q.at.elapsed().as_secs() < 8);
    let due = current.is_some_and(|q| q.values[6] > 0 && q.at.elapsed().as_secs() >= q.values[6] as u64);
    let result = current.cloned();
    if live.requested.is_none_or(|(n, z, t)| {
        t.elapsed().as_millis()
            >= if z != zone || n != id {
                200
            } else if due {
                1000
            } else {
                4000
            }
    }) {
        w.tlmap.book.live.requested = Some((id, zone, Instant::now()));
        ask(w, &format!("reward {id}"));
    }
    result
}
pub(in crate::client::modern) fn receive(w: &mut World, f: &[&str]) {
    if !w.timeless {
        return;
    }
    let b = &mut w.tlmap.book;
    match f {
        ["R", raw, "-"] => {
            if b.live.quote.as_ref().is_some_and(|q| Some(q.id) == raw.parse().ok()) {
                b.live.quote = None;
            }
        }
        ["R", raw, v @ ..] if v.len() == 9 => {
            let Ok(id) = raw.parse::<u16>() else { return };
            if !b.live.requested.is_some_and(|(n, z, _)| id == n && w.pos_zone == z) {
                return;
            }
            let mut values = [0; 9];
            for (k, x) in v.iter().enumerate() {
                let Ok(n) = x.parse::<i32>() else { return };
                if n < 0 && !(k == 3 && n == -1) {
                    return;
                }
                values[k] = n;
            }
            b.live.quote = Some(Quote { id, zone: w.pos_zone, at: Instant::now(), values });
        }
        ["P", raw, state, seconds, ttl, _] => {
            if let (Ok(id), Ok(s), Ok(t), Ok(l)) =
                (raw.parse::<u32>(), state.parse::<u8>(), seconds.parse::<u32>(), ttl.parse::<u32>())
                && b.saved.memory.pin.as_ref().is_some_and(|x| x.0 == id)
            {
                if b.saved.memory.notify_nm && s == 1 && l > 0
                    && b.live.pin.is_some_and(|(old_id, prev, _, life, at)|
                        old_id == id && matches!(prev, 2|4|5|8|9) && at.elapsed().as_secs() < life as u64)
                    && let Some((_, name)) = &b.saved.memory.pin {
                    w.chat.push(format!("NM Atlas · {name} is available."));
                }
                b.live.pin = Some((id, s, t, l.min(18), Instant::now()));
            }
        }
        _ => {}
    }
}
pub(super) fn tick(w: &mut World) {
    let b = &mut w.tlmap.book;
    if let Some(stats)=w.stats.as_ref() {
        let (job,lv)=stats.main;
        let lv=w.real_level.unwrap_or(lv);
        let before=b.saved.plan.seen_level.get(&job).copied();
        if let Some(line)=super::planning::newly_usable(&mut b.saved.plan,job,lv,w.my_race) {
            w.chat.push(line);
        }
        if b.saved.plan.seen_level.get(&job).copied()!=before { b.live.dirty=Some(Instant::now()); }
    }
    if w.pos_zone != 0 && b.live.last_zone != Some(w.pos_zone) {
        b.live.last_zone=Some(w.pos_zone);
        let visits=&mut b.saved.memory.visits;
        if let Some((_,n))=visits.iter_mut().find(|(id,_)| *id==w.pos_zone) {
            *n=n.saturating_add(1);
        } else {visits.push((w.pos_zone,1));}
        b.live.dirty=Some(Instant::now());
    }
    if b.live.dirty.is_some_and(|t| t.elapsed().as_millis() > 350) {
        b.live.dirty = None;
        b.save();
    }
    if let Some((s, at)) = &w.mguide.done
        && b.live.last_mission != Some(*at)
    {
        b.live.last_mission = Some(*at);
        b.record_step(s);
    }
    if let Some((start, seen)) = b.live.atlas_return {
        if w.lua.nm_window_open() {
            b.live.atlas_return = Some((start, true));
        } else if seen || start.elapsed().as_secs() >= 2 {
            b.live.atlas_return = None;
            b.open = true;
        }
    }
    if let Some((id, _)) = b.saved.memory.pin.as_ref()
        && (b.saved.memory.notify_nm || (w.mguide_on && !b.saved.memory.hidden[2] && !b.saved.memory.folded) || (b.open && b.home))
        && b.live.polled.is_none_or(|t| t.elapsed().as_secs() >= 1)
    {
        let id = *id;
        b.live.polled = Some(Instant::now());
        ask(w, &format!("pin {id}"));
    }
}
impl Book {
    pub(super) fn invalidate_quote(&mut self) {
        self.live.quote = None;
        self.live.requested = None;
    }
    pub(in crate::client::modern) fn last_completed(&self)->Option<&str> {
        self.saved.memory.history.first().map(String::as_str)
    }
    pub(in crate::client::modern) fn familiar_zone(&self)->Option<u16> {
        self.saved.memory.visits.iter().filter(|(_,n)| *n>=3).max_by_key(|(_,n)| *n).map(|(z,_)| *z)
    }
    pub(super) fn record_step(&mut self, s: &Step) {
        self.saved.memory.log(format!("{} · {}", s.number, s.text));
        if !self.saved.memory.quiet {
            self.live.flash = Some(Instant::now());
        }
        self.save();
    }
    fn status(&self) -> String {
        let Some((_, state, secs, ttl, at)) = self.live.pin else { return "Refreshing".into() };
        let age = at.elapsed().as_secs();
        let left = (secs as u64).saturating_sub(age);
        match state {
            0 => "Refreshing".into(),
            _ if age >= ttl as u64 => "Refreshing".into(),
            1 => "Available".into(),
            5 => "Claimed".into(),
            6 => "Trigger required".into(),
            8 => "Burrowed · Wait for it to surface".into(),
            9 => "Temporarily untargetable".into(),
            2 if left > 0 => format!("Awaiting Respawn · {}", clock(left)),
            _ => "Awaiting Respawn".into(),
        }
    }
    pub(super) fn note(&mut self, r: Recent) {
        if self.saved.memory.recent.first() != Some(&r) {
            self.saved.memory.remember(r);
            self.save();
        }
    }
    pub(super) fn pinned(&self) -> Option<(u32, String, String)> {
        self.saved.memory.pin.as_ref().map(|(id, name)| (*id, name.clone(), self.status()))
    }
    pub(super) fn forget_pin(&mut self) {
        self.saved.memory.pin = None;
        self.live.pin = None;
        self.live.polled = None;
        self.save();
    }
    pub(super) fn remember_nm(&mut self, id: u32, name: String, pin: bool) {
        if pin {
            self.saved.memory.folded = false;
            self.saved.memory.pin = Some((id, name.clone()));
            self.live.pin = None;
            self.live.polled = None;
            self.saved.memory.hidden[2] = false;
        }
        self.saved.memory.remember(Recent::Monster(id, name));
        self.save();
    }
    pub(super) fn pulse(&self) -> bool {
        !self.saved.memory.quiet && self.live.flash.is_some_and(|t| t.elapsed().as_secs_f32() < 2.5)
    }
}

pub(super) fn preferences(ui: &mut Ui, b: &mut Book) {
    ui.horizontal_wrapped(|ui| {
        ui.toggle_value(&mut b.live.settings, "Sidebar & appearance");
        if !b.saved.memory.history.is_empty() {
            ui.menu_button("Completed steps", |ui| {
                ui.set_max_width(410.);
                egui::ScrollArea::vertical().max_height(240.).show(ui, |ui| {
                    for s in &b.saved.memory.history {
                        ui.label(s);
                        ui.separator();
                    }
                });
            });
        }
        if b.saved.memory.pin.is_some() && ui.small_button("Stop tracking NM").clicked() {
            b.forget_pin();
        }
    });
    if b.live.settings {
        sections(ui, &mut b.saved.memory);
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut b.saved.memory.notify_nm, "Notify when the tracked NM becomes available");
            ui.checkbox(&mut b.saved.memory.plain, "Plain headers");
            ui.checkbox(&mut b.saved.memory.quiet, "Reduce motion");
            if !b.saved.memory.recent.is_empty() && ui.button("Clear recent").clicked() {
                b.saved.memory.recent.clear();
            }
        });
    }
}
fn sections(ui: &mut Ui, m: &mut Memory) {
    ui.horizontal_wrapped(|ui| {
        for (i, label) in
            ["Current goal", "Records of Eminence", "Tracked NM", "Shopping list", "Milestone"].iter().enumerate()
        {
            let mut on = !m.hidden[i];
            if ui.checkbox(&mut on, *label).changed() {
                m.hidden[i] = !on;
            }
        }
    });
}
fn milestone(w: &World) -> Option<(usize, String)> {
    let j = w.job_info.as_ref()?;
    let level = w.real_level.unwrap_or(w.stats.as_ref()?.main.1);
    if !j.sub_ok {
        return Some((3, "Level 18 · Support job".into()));
    }
    if level < 30 {
        return Some((5, "Level 30 · Advanced jobs".into()));
    }
    let highest = j.levels.get(1..=18)?.iter().copied().filter(|x| *x <= 75).max().unwrap_or(0).max(level);
    [50, 55, 60, 65, 70]
        .into_iter()
        .find(|&cap| highest <= cap)
        .map(|cap| (7, format!("Level {cap} · Check your limit break")))
}

pub(in crate::client::modern) fn sidebar(ui: &mut Ui, w: &mut World, draw_goal: impl FnOnce(&mut Ui)) -> bool {
    let marker = milestone(w);
    let record = if w.tlmap.book.saved.memory.folded || w.tlmap.book.saved.memory.hidden[1] {
        None
    } else {
        crate::client::roe::first_active_summary(w)
    };
    let b = &mut w.tlmap.book;
    let old = (b.saved.memory.hidden, b.saved.memory.folded);
    let mut clicked = None;
    ui.horizontal(|ui| {
        if ui.small_button(if b.saved.memory.folded { "▶ Journal" } else { "▼ Journal" }).clicked() {
            b.saved.memory.folded ^= true;
        }
        ui.menu_button("Show", |ui| {
            ui.set_max_width(210.);
            sections(ui, &mut b.saved.memory);
        });
        if ui.small_button("Open").clicked() {
            clicked = Some(0);
        }
    });
    if old != (b.saved.memory.hidden, b.saved.memory.folded) {
        b.save();
    }
    if !b.saved.memory.folded {
        egui::ScrollArea::vertical()
            .id_salt("journal_tracker_sections")
            .max_height((ui.ctx().content_rect().height() * 0.5).max(120.))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let off = b.saved.memory.hidden;
                if !off[0] {
                    ui.separator();
                    draw_goal(ui);
                    if ui.link(if b.route.is_some() { "Open tracked goal" } else { "Open Journal guide" }).clicked() {
                        clicked = Some(1);
                    }
                }
                if !off[1]
                    && let Some((name, n)) = record
                {
                    ui.separator();
                    ui.weak("Records of Eminence");
                    if ui.link(format!("{name} · {n}")).clicked() {
                        clicked = Some(2);
                    }
                }
                if !off[2]
                    && let Some((_, name, status)) = b.pinned()
                {
                    ui.separator();
                    if ui.link(name).clicked() {
                        clicked = Some(3);
                    }
                    ui.label(status);
                }
                if !off[3] && !b.saved.plan.batches.is_empty() {
                    ui.separator();
                    let count = b.saved.plan.batches.len();
                    if ui.link(format!("Shopping list · {count} {}", if count == 1 { "recipe" } else { "recipes" })).clicked() {
                        clicked = Some(4);
                    }
                }
                if !off[4]
                    && let Some((topic, title)) = marker
                {
                    ui.separator();
                    ui.weak("Milestone");
                    if ui.link(title).clicked() {
                        clicked = Some(10 + topic);
                    }
                }
                if off.iter().all(|x| *x) {
                    ui.weak("Select Show to choose what to track.");
                }
            });
    }
    let Some(which) = clicked else {
        return false;
    };
    if w.quests.is_some() || w.missions.is_some() || w.tlmap.full.is_some() {
        return false;
    }
    if which == 2 {
        open_page(w, Page::Records);
        return true;
    }
    if which == 3 {
        if w.tlmap.book.open {
            w.tlmap.book.open = false;
            w.tlmap.book.live.atlas_return = Some((Instant::now(), false));
        }
        if let Some((id, _)) = &w.tlmap.book.saved.memory.pin {
            w.lua.type_line(&format!("//nmatlas {id}"));
        }
        return true;
    }
    let guide = if which == 1 {
        match w.tlmap.book.saved.route {
            Some((id, _)) => entry(id),
            None => tlguide::tracked(w)
                .and_then(|s| index().entries.iter().find(|e| e.mission() && e.log == s.log && e.id == s.mission)),
        }
    } else {
        None
    };
    let b = &mut w.tlmap.book;
    if which == 1 && guide.is_none() && b.route.is_some() {
        super::super::tlmap::open_mission(w);
        return true;
    }
    b.show(HOME);
    if let Some(e) = guide {
        adventure::visit(b, e);
        b.from_home = true;
    } else if which == 4 || which >= 10 {
        b.tab(3);
        b.topic = if which == 4 { 2 } else { which - 10 };
        if which == 4 {
            b.planning.basket = true;
        }
        b.from_home = true;
    }
    true
}

pub(in crate::client::modern) fn banner(ui: &mut Ui, b: &Book, section: usize) -> f32 {
    if b.saved.memory.plain || ui.available_width() < 320. {
        return 0.;
    }
    macro_rules! art {
        ($file:literal,$rgb:expr) => {
            ($file, include_bytes!(concat!("../../../assets/timeless/journal/", $file, ".png")).as_slice(), $rgb)
        };
    }
    let (key, bytes, [r, g, blue]) = match section {
        0 => art!("home", [143, 178, 230]),
        1 => art!("echo", [214, 186, 135]),
        2 => art!("zitah", [135, 194, 164]),
        3 => art!("airship", [203, 167, 126]),
        4 => art!("misareaux", [182, 162, 225]),
        5 => art!("craft", [240, 196, 110]),
        6 => art!("jobs", [167, 191, 220]),
        _ => art!("hunt", [143, 178, 230]),
    };
    let Some(tex) = super::super::padlive::texture(ui.ctx(), &format!("journal-{key}"), bytes) else { return 0. };
    let top = ui.cursor().top();
    let width=ui.available_width();
    let height=(width * 84. / 800.).min((ui.ctx().content_rect().height()*0.105).min(88.));
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let p = ui.painter();
    p.image(
        tex.id(),
        rect,
        {
            let half=(height*400./(width*84.)).min(0.5);
            egui::Rect::from_min_max(egui::pos2(0.,0.5-half),egui::pos2(1.,0.5+half))
        },
        egui::Color32::from_rgb(224, 232, 245),
    );
    let accent = egui::Color32::from_rgb(r, g, blue);
    p.hline(rect.x_range(), rect.bottom(), egui::Stroke::new(1., accent.gamma_multiply(0.75)));
    if b.pulse() {
        let fade = 1. - b.live.flash.unwrap().elapsed().as_secs_f32() / 2.5;
        p.rect_filled(rect, 0., accent.gamma_multiply(0.32 * fade.max(0.)));
        ui.ctx().request_repaint_after(Duration::from_millis(40));
    }
    ui.cursor().top() - top
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remember_tabs_and_bounded_recents() {
        let mut b = Book::default();
        b.tab(1);
        b.query = "Bastok".into();
        b.filter = 6;
        b.saved.offset[1] = 122.;
        b.capture();
        b.tab(2);
        b.expanded.insert("Gustaberg".into());
        b.cursor_zone = Some(100);
        b.capture();
        b.tab(1);
        assert_eq!((b.query.as_str(), b.filter), ("Bastok", 6));
        for i in 1..=7 {
            b.saved.memory.remember(Recent::Map(i));
        }
        b.saved.memory.remember(Recent::Map(5));
        let mut restored = Book::default();
        restored.saved = serde_json::from_slice(&serde_json::to_vec(&b.saved).unwrap()).unwrap();
        restored.restore_memory();
        assert_eq!(restored.saved.memory.recent.len(), 5);
        assert_eq!(restored.saved.memory.recent[0], Recent::Map(5));
        assert_eq!(restored.saved.offset[1], 122.);
        restored.tab(2);
        assert!(restored.expanded.contains("Gustaberg"));
        assert_eq!(restored.cursor_zone, Some(100));
    }
    #[test]
    fn plans_survive_without_leaking_search_between_topics() {
        let mut b = Book::default();
        b.tab(3);
        b.topic = 2;
        b.query = "zinc".into();
        b.planning.material = Some(642);
        b.capture();
        b.topic = 8;
        b.query = "sword".into();
        b.planning.job = 1;
        b.planning.level = 42;
        b.capture();
        let mut fresh = Book::default();
        fresh.saved = b.saved;
        fresh.topic = 8;
        fresh.restore_memory();
        assert_eq!(fresh.query, "sword");
        assert_eq!(fresh.planning.level, 42);
        fresh.topic = 2;
        fresh.restore_section();
        assert_eq!(fresh.query, "zinc");
        assert_eq!(fresh.planning.material, Some(642));
    }
    #[test]
    fn expired_pin_never_reports_available() {
        let mut b = Book::default();
        b.live.pin = Some((7, 1, 0, 5, Instant::now() - Duration::from_secs(6)));
        assert_eq!(b.status(), "Refreshing");
        assert_eq!(clock(3455), "57:35");
    }
}
