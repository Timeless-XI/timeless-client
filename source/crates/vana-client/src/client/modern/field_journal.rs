//! Timeless field journal. Browsing, saving and navigating never accept a quest.
//! The server remains authoritative for acceptance and active mission objectives.
use super::super::{
    World, journal,
    map::{Overlay, Region},
    quests,
    timeless::mguide::{self, Step},
};
use super::{Panels, Title, tlmap};
use egui::{Color32, RichText, Ui};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::PathBuf, sync::OnceLock};

#[path = "adventure.rs"]
mod adventure;
#[path = "planning.rs"]
mod planning;
pub(super) use planning::equipment_compare;
#[path = "journal_memory.rs"]
pub(super) mod memory;
#[path = "expedition.rs"]
pub(crate) mod expedition;
pub(super) const PANEL: &str = "tl_field_journal";
#[derive(Deserialize)]
struct Index {
    recipes: Vec<adventure::Recipe>,
    hps: Vec<(usize, u16, String)>,
    entries: Vec<Entry>,
    zones: Vec<u16>,
}
#[derive(Deserialize)]
struct Location {
    zone: u16,
    npc: String,
    at: Option<[f32; 2]>,
    #[serde(default)]
    text: String,
}
#[derive(Deserialize)]
struct Entry {
    group: String,
    log: u8,
    id: u16,
    name: String,
    #[serde(flatten)]
    place: Location,
    #[serde(default)]
    number: String,
    #[serde(default)]
    steps: Vec<Location>,
    #[serde(default)]
    guide: Vec<Location>,
    #[serde(default)]
    level: u8,
    #[serde(default)]
    condition: String,
    #[serde(default)]
    plain: bool,
    #[serde(default)]
    job: Option<(u8, String)>,
    #[serde(default)]
    confirmed: Vec<usize>,
    #[serde(default)]
    alternatives: bool,
    #[serde(default)]
    prelog: bool,
    #[serde(default)]
    after_accept: usize,
    #[serde(default)]
    turn_in: usize,
    #[serde(default)]
    proofs: Vec<(u16, usize)>,
    #[serde(default)]
    set_keys: Vec<u16>,
    #[serde(default)]
    pack_steps: Vec<(u16,u32,usize)>,
    #[serde(default)]
    outline: bool,
    #[serde(default)]
    standing: Option<(usize, u8)>,
    #[serde(default)]
    materials: Vec<(String, u16, u32, Vec<(u16, String)>)>,
    #[serde(default)]
    requires: Vec<(usize, u32, String)>,
    #[serde(default)]
    fame: String,
    #[serde(default)]
    reward: String,
    #[serde(default)]
    items: Vec<String>,
}
fn index() -> &'static Index {
    static DB: OnceLock<Index> = OnceLock::new();
    DB.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/timeless/field_journal.json"))
            .expect("validated field journal")
    })
}
impl Entry {
    fn mission(&self) -> bool {
        !self.steps.is_empty()
    }
    fn objectives(&self) -> &[Location] {
        if self.mission() { &self.steps } else { &self.guide }
    }
    fn key(&self) -> u32 {
        ((self.mission() as u32) << 24) | ((self.log as u32) << 16) | self.id as u32
    }
    fn live<'a>(&self, w: &'a World) -> Option<&'a Step> {
        w.mguide.of(self.log).filter(|s| self.mission() && s.mission == self.id)
    }
    fn target(&self, w: &World) -> &Location {
        self.live(w)
            .and_then(|s| self.steps.get(s.step.checked_sub(1)? as usize).filter(|l| l.zone == s.zone))
            .unwrap_or(&self.place)
    }
    fn automatic(&self) -> bool {
        !self.confirmed.is_empty() || self.after_accept != 0 || self.turn_in != 0 ||
            !self.proofs.is_empty() || !self.set_keys.is_empty() || !self.pack_steps.is_empty()
    }
    fn inventory_hint(&self, count: impl Fn(u16)->u32) -> usize {
        self.pack_steps.iter().filter(|&&(item, need, _)| need > 0 && count(item)>=need)
            .map(|r| r.2).max().unwrap_or_default()
    }
    fn collection(&self, has: impl Fn(u16) -> bool) -> usize {
        if self.set_keys.is_empty() {
            return 0;
        }
        match self.set_keys.iter().position(|&key| !has(key)) {
            None => self.guide.len(),
            Some(i) if self.set_keys.len() + 2 == self.guide.len() => i + 2,
            _ => 0, // Random contacts cannot be identified by the stones alone.
        }
    }
    fn suggested(&self, w: &World) -> usize {
        if self.mission() || (!self.prelog && !quests::has(&w.journal, self.log as usize, self.id as u32, false)) {
            return 0;
        }
        let confirmed = w.mguide.quest_steps.iter().find_map(|&(log, id, step)| {
            (log == self.log && id == self.id && self.confirmed.contains(&step)).then_some(step)
        }).unwrap_or(0);
        if self.prelog {
            return if quests::has(&w.journal,self.log as usize,self.id as u32,true){0}else{confirmed};
        }
        let mut n = confirmed.max(self.after_accept)
            .max(self.collection(|key| w.has_key_item(key)))
            .max(self.inventory_hint(|item| owned(w,item)));
        if (self.log, self.id) == (3, 128) {
            if let Some(i) = self.materials.iter().position(|(_, id, q, _)| owned(w, *id) < *q) {
                n = i + 2;
            }
        }
        for &(key, step) in &self.proofs {
            if w.has_key_item(key) {
                n = n.max(step)
            }
        }
        if self.turn_in > 0
            && !self.materials.is_empty()
            && self.materials.iter().all(|(_, i, q, _)| owned(w, *i) >= *q)
        {
            n = n.max(self.turn_in);
        }
        if n > 0 && self.guide.get(n - 1).is_some_and(|l| l.zone != 0) { n } else { 0 }
    }
    fn review(&self, w: &World) -> (Status, String) {
        use Status::*;
        let j = &w.journal;
        if self.mission() {
            if let Some(s) = self.live(w) {
                return (Active, s.text.clone());
            }
            if let Some(log) = mguide::client_log(self.log)
                && let Some(f) = w.logs.as_ref().and_then(|l| l.missions.get(log))
            {
                let i = if log == 4 {
                    f.entries.iter().position(|e| e.number == self.id as u32)
                } else {
                    Some(self.id as usize)
                };
                if let Some(i) = i.filter(|&i| i < f.entries.len()) {
                    if journal::current(j, log, f) == Ok(i)
                        && (log >= 3 || j.nation == self.log)
                        && j.received & (1 << 31) != 0
                    {
                        return (Active, "Check the current mission description.".into());
                    }
                    if journal::completed(j, log, f, i) {
                        return (Done, "Recorded in your mission log.".into());
                    }
                }
            }
            if self.log < 3 && j.received & (1 << 31) != 0 {
                if self.log != j.nation {
                    return (Locked, format!("Requires allegiance to {}.", self.group));
                }
                if j.nation_mission != mguide::NONE {
                    return (Locked, "Finish your current nation mission first.".into());
                }
                return (Check, "Ask a gate guard about rank and mission requirements.".into());
            }
            return (Check, "Check the storyline and preceding missions before traveling.".into());
        }
        let a = self.log as usize;
        let has = |n, done| quests::has(j, a, n, done);
        if self.prelog && self.suggested(w)>0 {return (Active,"Following the server’s progress for this unlisted quest.".into());}
        if has(self.id as u32, false) {
            return (
                Active,
                if !self.pack_steps.is_empty() && self.suggested(w)>0 && self.suggested(w)==self.inventory_hint(|item| owned(w,item)) {
                    "You’re carrying the item for this step. Check any earlier tasks first."
                } else if self.after_accept != 0 && self.suggested(w) == self.after_accept && !w.mguide.quest_steps.iter().any(|&(log,id,_)| log==self.log && id==self.id) {
                    "Already past the first task? Pick your next step in the guide."
                } else if self.suggested(w) > 0 {
                    "Following your quest log. Choose any guide step to override."
                } else {
                    "Choose a guide step until your progress is clear."
                }
                .into(),
            );
        }
        if has(self.id as u32, true) {
            return (Done, "Recorded in your quest log. Repeat eligibility may vary.".into());
        }
        if j.received & (1 << a) == 0 || j.received & (1 << (a + 11)) == 0 {
            return (Check, "Waiting for your quest log.".into());
        }
        if self.log == 4 && matches!(self.id, 10 | 24) {
            let other = if self.id == 24 { 10 } else { 24 };
            if has(other, false) || has(other, true) {
                return (
                    Locked,
                    format!("You already chose {}.", if other == 10 { "The Old Lady" } else { "Elder Memories" }),
                );
            }
        }
        for (area, n, title) in &self.requires {
            if j.received & (1 << (*area + 11)) == 0 {
                return (Check, "Waiting for your quest log.".into());
            }
            if !quests::has(j, *area, *n, true) {
                return (Locked, format!("Complete {} first.", prereq(*area, *n).map_or(title.as_str(), |e| &e.name)));
            }
        }
        if let Some((job, label)) = &self.job {
            let Some(st) = w.stats.as_ref() else { return (Check, format!("Requires {label} as your main job.")) };
            if *job != st.main.0 {
                return (Locked, format!("Switch to {label} as your main job."));
            }
        }
        if self.level > 0 {
            let lv = w.real_level.unwrap_or_else(|| w.party.party().find(|m| m.id == w.my_id).map_or(0, |m| m.jobs[1]));
            if lv == 0 {
                return (Check, "Waiting for your job level.".into());
            }
            if (self.log, self.id) == (3, 128) && lv > 50 {
                return (Check, "You’re past the first cap. Check the next limit break.".into());
            }
            if lv < self.level {
                return (Locked, format!("Reach level {} on your main job. Current level {lv}.", self.level));
            }
        }
        if let Some((area, min)) = self.standing {
            let Some(level) = w.mguide.journal_info.and_then(|(f, _)| f.get(area).copied()) else {
                return (Check, format!("Check fame · {}", self.fame));
            };
            if level < min {
                return (Locked, format!("{} · Your fame level is {level}.", self.fame));
            }
        }
        if self.plain || (self.log == 4 && matches!(self.id, 10 | 24)) {
            return (Ready, format!("Speak to {} to start.", self.place.npc));
        }
        (Check, "Additional requirements may apply. Confirm with the quest giver.".into())
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Status {
    Active,
    Ready,
    Locked,
    Done,
    Check,
}
impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Ready => "Eligible",
            Self::Active => "In progress",
            Self::Locked => "Locked",
            Self::Done => "Completed",
            Self::Check => "Check requirements",
        }
    }
}
#[derive(Default, Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
struct Saved {
    catches: std::collections::BTreeMap<u16, u64>,
    best_session: u32,
    auction_queries: Vec<String>,
    auction_items: Vec<u16>,
    memory: memory::Memory,
    visited: bool,
    journey_topic: usize,
    plan: planning::Plan,
    tab: usize,
    selected: [Option<u32>; 2],
    marks: BTreeSet<u32>,
    favorite: BTreeSet<u16>,
    recent: Vec<u16>,
    route: Option<(u32, usize)>,
    hidden: BTreeSet<String>,
    offset: [f32; 3],
    show_missions: bool,
    show_quests: bool,
    hide_rewards: bool,
}
#[derive(Default)]
pub(crate) struct Book {
    pub(crate) open: bool,
    pub(crate) typing: bool,
    live: memory::Live,
    home: bool,
    home_row: usize,
    from_home: bool,
    loaded: bool,
    character: String,
    zone_names: Vec<String>,
    saved: Saved,
    path: PathBuf,
    topic: usize,
    last_topic: usize,
    choice: usize,
    choice_count: usize,
    pick: isize,
    follow: bool,
    craft: usize,
    planning: planning::Session,
    crew: expedition::Crew,
    filter: usize,
    query: String,
    reveal: Option<u32>,
    pub(super) route: Option<Step>,
    pub(in crate::client) return_to_book: bool,
    // Zone, opening deadline and whether the requested Artisan preview actually appeared.
    records_return: bool,
    legacy_return: Option<(u16,std::time::Instant,bool)>,
    from_artisan: Option<u16>,
    reopen_artisan: bool,
    recipe_return: Option<(u16, std::time::Instant, bool)>,
    error: bool,
    replace_query: bool,
    move_by: isize,
    confirm: bool,
    context: Option<usize>,
    bookmark: bool,
    charts: [Chart; 2],
    east: usize,
    expanded: BTreeSet<String>,
    cursor_zone: Option<u16>,
    preview_pin: Option<(u16, f32, f32, String)>,
    reset_scroll: bool,
    filtered_hidden: BTreeSet<String>,
    history: Vec<(u32, String, usize, f32)>,
    reveal_selected: bool,
}
fn prereq(area: usize, id: u32) -> Option<&'static Entry> {
    entry(((area as u32) << 16) | id)
}
fn entry(id: u32) -> Option<&'static Entry> {
    index().entries.iter().find(|e| e.key() == id)
}
fn load(w: &mut World) {
    if w.name.is_empty() || (w.tlmap.book.loaded && w.tlmap.book.character == w.name) {
        return;
    }
    let server = format!("{}-{}", w.search_addr.0, w.search_addr.1);
    let b = &mut w.tlmap.book;
    let path = crate::config::regime_path(&server, &w.name).with_extension("field-journal.json");
    if b.loaded && b.path == path {
        return;
    }
    *b = Book::default();
    b.path = path;
    b.saved = std::fs::read(&b.path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    b.saved.tab = b.saved.tab.min(3);
    b.topic = b.saved.journey_topic.min(9);
    b.character = w.name.clone();
    b.loaded = true;
    b.restore_memory();
}
pub(in crate::client) fn record_fish(w: &mut World, id: u16, count: u32) {
    if !w.timeless || w.name.is_empty() || count==0 {return;}
    load(w);
    let b=&mut w.tlmap.book;
    let total=b.saved.catches.entry(id).or_default();
    *total=total.saturating_add(count.into());
    b.saved.best_session=b.saved.best_session.max(w.angler.session.fish);
    b.save();
}
fn toggle_saved<T: PartialEq>(list:&mut Vec<T>, value:T) {
    if let Some(i)=list.iter().position(|x| *x==value) {list.remove(i);}
    else if list.len()<20 {list.insert(0,value);}
}
impl Book {
    pub(super) fn catches(&self)->(&std::collections::BTreeMap<u16,u64>,u32) {
        (&self.saved.catches,self.saved.best_session)
    }
    pub(super) fn market(&self)->(&[String], &[u16]){
        (&self.saved.auction_queries,&self.saved.auction_items)
    }
    pub(super) fn market_edit(&mut self,query:Option<String>,item:Option<u16>){
        if !self.loaded {return;}
        if let Some(q)=query {toggle_saved(&mut self.saved.auction_queries,q);}
        if let Some(id)=item {toggle_saved(&mut self.saved.auction_items,id);}
        self.save();
    }
    fn save(&mut self) {
        if let Some(parent) = self.path.parent() {
            self.error = std::fs::create_dir_all(parent)
                .and_then(|_| std::fs::write(&self.path, serde_json::to_vec(&self.saved)?))
                .is_err();
        }
    }
    fn changed(&mut self) {
        self.filtered_hidden.clear();
        self.history.clear();
        if self.saved.tab<3 {self.saved.offset[self.saved.tab]=0.;}
        self.reset_scroll = true;
        self.cursor_zone = None;
        self.replace_query = false;
    }
    // Match the native map keyboard path. The game releases egui focus each frame.
    pub(super) fn events(&mut self, events: &[egui::Event]) -> bool {
        use egui::Key::*;
        if self.price_input(events) { return true; }
        let mut taken = self.typing;
        for e in events {
            match e {
                egui::Event::Key { key, modifiers, pressed: true, repeat: false, .. }
                    if !self.typing && modifiers.ctrl && matches!(key, ArrowUp | ArrowDown | Enter) =>
                {
                    if *key == Enter {
                        self.follow = true;
                    } else if self.saved.tab == 3 {
                        self.pick = if *key == ArrowUp { -1 } else { 1 };
                    } else {
                        self.navigate(if *key == ArrowUp { PageUp } else { PageDown });
                    }
                    return true;
                }
                egui::Event::Key { key: Tab, modifiers, pressed: true, repeat: false, .. } if !self.typing => {
                    self.navigate(if modifiers.shift { ArrowLeft } else { ArrowRight });
                    return true;
                }
                egui::Event::Key { key: F, modifiers, pressed: true, .. }
                    if (self.saved.tab != 3 || matches!(self.topic, 2 | 8))
                        && (modifiers.command || modifiers.ctrl) =>
                {
                    self.typing = true;
                    self.replace_query = true;
                    return true;
                }
                egui::Event::Key { key: Escape, pressed: true, repeat: false, .. } => {
                    if self.typing {
                        self.typing = false;
                        self.replace_query = false;
                    } else if !self.go_back() {
                        self.open = false;
                        self.save();
                    }
                    return true;
                }
                egui::Event::Key { key, pressed: true, modifiers, repeat, .. }
                    if !self.typing && modifiers.is_none() =>
                {
                    if (!repeat || matches!(key, ArrowUp | ArrowDown)) && self.navigate(*key) {
                        taken = true;
                    }
                }
                egui::Event::Key { key: Enter, pressed: true, .. } if self.typing => {
                    self.typing = false;
                    self.replace_query = false;
                    return true;
                }
                egui::Event::Key { key: A, pressed: true, modifiers, .. }
                    if self.typing && (modifiers.command || modifiers.ctrl) =>
                {
                    self.replace_query = true;
                }
                egui::Event::Key { key: Backspace | Delete, pressed: true, .. } if self.typing => {
                    if self.replace_query {
                        self.query.clear()
                    } else {
                        self.query.pop();
                    }
                    self.changed();
                }
                egui::Event::Text(t) | egui::Event::Paste(t) if self.typing => {
                    if self.replace_query {
                        self.query.clear();
                    }
                    self.query.extend(
                        t.chars().filter(|c| !c.is_control()).take(100usize.saturating_sub(self.query.chars().count())),
                    );
                    self.changed();
                }
                _ => {}
            }
        }
        taken
    }
    pub(super) fn navigate(&mut self, key: egui::Key) -> bool {
        use egui::Key::*;
        match key {
            ArrowLeft => self.tab((self.saved.tab + 3) % 4),
            ArrowRight => self.tab((self.saved.tab + 1) % 4),
            PageUp | PageDown if self.saved.tab == 3 => self.pick = if key == PageUp { -1 } else { 1 },
            PageUp | PageDown if self.saved.tab == 2 => {
                self.filter = (self.filter + if key == PageDown { 1 } else { 3 }) % 4;
                self.changed();
            }
            PageUp | PageDown if self.saved.tab < 2 => {
                let dir = if key == PageUp { 10 } else { 1 };
                self.filter = (self.filter + dir) % 11;
                if self.filter == 2 && self.saved.tab == 0 {
                    self.filter = (self.filter + dir) % 11;
                }
                if self.filter == 10 && self.saved.hide_rewards {
                    self.filter = (self.filter + dir) % 11;
                }
                self.filtered_hidden.clear();
                self.reset_scroll = true;
                self.saved.selected[self.saved.tab] = None;
                self.history.clear();
            }
            ArrowUp => self.move_by = -1,
            ArrowDown => self.move_by = 1,
            Enter => self.confirm = true,
            _ => return false,
        }
        true
    }
    fn tracks(&self, id: u32) -> bool {
        self.saved.route.is_some_and(|(target, _)| target == id)
    }
    fn tab(&mut self, i: usize) {
        self.context=None;
        self.history.clear();
        self.filtered_hidden.clear();
        self.reveal_selected = true;
        self.from_home = false;
        self.home = i == HOME;
        self.home_row = 0;
        if self.home {
            self.typing = false;
            self.cancel_price();
            return;
        }
        self.saved.tab = i;
        if i == 2 {
            self.cursor_zone = None;
            self.east = 0;
            self.reset_scroll = true;
        }
        self.query.clear();
        self.filter = 0;
        self.reveal = None;
        self.typing = false;
        self.restore_section();
    }
    pub(super) fn show(&mut self, i: usize) {
        self.open = true;
        self.tab(i);
        self.return_to_book = false
    }
    pub(super) fn stop(&mut self) {
        self.saved.route = None;
        self.route = None;
        self.save()
    }
    pub(super) fn back(&mut self) {
        self.preview_pin = None;
        if self.return_to_book {
            self.open = true;
            self.return_to_book = false
        }
    }
    pub(super) fn kind(&self) -> &'static str {
        if self.route.as_ref().is_some_and(|s| s.log == 253 && s.number == "Hunting") {
            "Hunting"
        } else if self.route.as_ref().is_some_and(|s| s.log == 254) {
            "Expedition"
        } else if self.route.as_ref().is_some_and(|s| s.log == 253) {
            "Shopping"
        } else if self.route.as_ref().is_some_and(|s| s.log == 252) {
            "Training"
        } else if self.route.as_ref().is_some_and(|s| s.log == 251) {
            "Quest"
        } else {
            "Mission"
        }
    }
}
pub(crate) fn launch(w: &mut World, line: &str) -> bool {
    if !w.timeless || !line.starts_with('/') {
        return false;
    }
    if let Some(raw)=line.trim_start_matches('/').strip_prefix("journalnm ") {
        let mut args=raw.splitn(3,' ');
        let kind=args.next();
        if matches!(kind,Some("pin"|"seen")) && let Some(id)=args.next().and_then(|s|s.parse::<u32>().ok()).filter(|&n|n>0)
            && let Some(name)=args.next().filter(|s|!s.is_empty() && s.len()<=80 && !s.contains(char::is_control)){
            load(w);
            let pin=kind==Some("pin");
            w.tlmap.book.remember_nm(id,name.to_owned(),pin);
            if pin {w.mguide_on=true;w.mguide_save=true;}
        }
        return true;
    }
    if line.trim_start_matches('/').eq_ignore_ascii_case("ql tracker"){
        w.mguide_on=!w.mguide_on;w.mguide_save=true;return true;
    }
    let tab = match line.trim_start_matches('/').to_ascii_lowercase().as_str() {
        "ql" | "journal" | "questlog" | "fieldjournal" => None,
        "ql missions" | "journal missions" | "questlog missions" => Some(0),
        "ql quests" | "journal quests" | "questlog quests" => Some(1),
        "atlas" => Some(2),
        "journey" | "journey projects" => Some(3),
        _ => return false,
    };
    load(w);
    super::super::lua::close_window_by(w, "timeless-journal", "journal");
    super::journal::leave_logs(w);
    w.tlmap.book.cancel_children();
    w.tlmap.full = None;
    let b = &mut w.tlmap.book;
    if b.open && tab.is_none() {
        b.open = false;
        b.typing = false;
        return true;
    }
    b.show(tab.unwrap_or(HOME));
    if line.trim_start_matches('/').eq_ignore_ascii_case("journey projects"){
        b.from_artisan=Some(w.pos_zone);
        b.topic=2;
        b.planning.basket=true;
        b.planning.material=None;
        b.choice=0;
        b.typing=false;
        super::super::lua::close_window_by(w, "timeless-artisan", "artisan");
    }
    true
}
pub(super) fn tracked_quest(w: &World) -> Option<(&str, String, &str)> {
    let (id, _) = w.tlmap.book.saved.route?;
    let e = entry(id)?;
    let step = w.tlmap.book.route.as_ref()?;
    if e.mission() || step.log != 251 || step.mission != e.id {
        return None;
    }
    let active = quests::has(&w.journal, e.log as usize, e.id as u32, false);
    let label = if !active {
        "Planned quest".to_string()
    } else if step.step > 0 && step.steps >= step.step {
        format!("Current quest · {}/{}", step.step, step.steps)
    } else {
        "Current quest".to_string()
    };
    Some((&e.name, label, &step.text))
}

pub(in crate::client) fn material_info(w:&World,id:u16,zone:impl Fn(u16)->String)->Vec<String>{
    let mut lines=planning::material_sources(id,zone);
    if let Some((key,_))=w.tlmap.book.saved.route && let Some(e)=entry(key)
        && let Some((_,_,n,_))=e.materials.iter().find(|(_,i,_,_)|*i==id){
        let label=if e.alternatives {"Option"}else{"Tracked"};
        lines.insert(0,format!("{label} · {} · {}/{} in inventory",e.name,owned(w,id),n));
    }
    lines
}

pub(super) fn material(id:u16) -> bool {
    static IDS: OnceLock<BTreeSet<u16>> = OnceLock::new();
    IDS.get_or_init(|| index().recipes.iter().flat_map(|r|r.3.iter().map(|v|v.0)).collect()).contains(&id)
}

fn owned(w: &World, item: u16) -> u32 {
    w.inv
        .slots
        .iter()
        .filter_map(|(&(c, _), &(n, count))| (c == super::super::items::INVENTORY && n == item).then_some(count))
        .sum()
}
fn destination(e: &Entry, n: usize) -> Option<Step> {
    let l = if n == 0 { &e.place } else { e.objectives().get(n - 1)? };
    if l.zone == 0 {
        return None;
    }
    let text = if !l.text.is_empty() {
        l.text.clone()
    } else if !l.npc.is_empty() {
        format!("Find {}.", l.npc)
    } else {
        "Travel to the marked zone.".into()
    };
    Some(Step {
        log: if e.mission() { 250 } else { 251 },
        mission: e.id,
        zone: l.zone,
        at: l.at.map(|[x, z]| (x, z)),
        text,
        number: e.name.clone(),
        step: n as u16,
        steps: e.objectives().len() as u16,
        ..Default::default()
    })
}
pub(in crate::client) fn refresh_awards(w:&mut World) {
    w.tlmap.book.invalidate_quote();
}
pub(super) fn sync(w: &mut World) {
    if !w.timeless || !w.in_scene() {
        return;
    }
    load(w);
    memory::tick(w);
    let Some((id, n)) = w.tlmap.book.saved.route else { return };
    if id & adventure::CAMP != 0 { return w.tlmap.book.stop(); } // Retired manual waypoint.
    if id & (planning::SHOP | expedition::DEST) != 0 {
        if w.tlmap.book.route.is_none() {
            w.tlmap.book.route =
                if id & expedition::DEST != 0 {expedition::step(id,n)} else { planning::shop_step(id, n) };
            if w.tlmap.book.route.is_none() {
                w.tlmap.book.stop()
            }
        }
        return;
    }
    let Some(e) = entry(id) else { return w.tlmap.book.stop() };
    if e.live(w).is_some() {
        w.mguide.tracked = Some(e.log);
        w.mguide_save = true;
        w.tlmap.book.stop();
        return;
    }
    if e.mission() && e.review(w).0 == Status::Done {
        w.tlmap.book.stop();
        return;
    }
    if !e.mission()
        && quests::has(&w.journal, e.log as usize, e.id as u32, true)
        && !quests::has(&w.journal, e.log as usize, e.id as u32, false)
    {
        if n==0 && let Some(before)=w.tlmap.book.route.clone(){w.tlmap.book.record_step(&before);}
        w.tlmap.book.stop();
        return;
    }
    let step = if n == 0 { e.suggested(w) } else { n };
    if n==0 && !e.mission() && e.confirmed.contains(&step)
        && w.mguide.quest_steps.contains(&(e.log,e.id,step))
        && let Some(before)=w.tlmap.book.route.clone()
        && (before.step as usize)<step {
        w.tlmap.book.record_step(&before);
    }
    if w.tlmap.book.route.as_ref().is_none_or(|r| r.step as usize != step) {
        w.tlmap.book.route = destination(e, step)
    }
}
fn place_name(p: &View, _w: &World, z: u16) -> String {
    let t = p.names.get(z as usize).cloned().unwrap_or_default();
    if t.is_empty() { format!("Zone {z}") } else { t }
}
// Overlapping sheets cannot be resolved by X/Z bounds alone. These keys
// are checked against the NPC or area height by objective_ground_pages.
pub(super) fn objective_key(zone: u16, x: f32, z: f32) -> Option<i8> {
    type Floors = std::collections::HashMap<(u16, i32, i32), i8>;
    static FLOORS: OnceLock<Floors> = OnceLock::new();
    let point = |zone, x: f32, z: f32| (zone, (x * 1000.).round() as i32, (z * 1000.).round() as i32);
    FLOORS
        .get_or_init(|| {
            include_str!("../../../assets/timeless/journal_floors.tsv")
                .lines()
                .map(|row| {
                    let mut fields = row.split_whitespace();
                    (
                        point(
                            fields.next().unwrap().parse().unwrap(),
                            fields.next().unwrap().parse().unwrap(),
                            fields.next().unwrap().parse().unwrap(),
                        ),
                        fields.next().unwrap().parse().unwrap(),
                    )
                })
                .collect()
        })
        .get(&point(zone, x, z))
        .copied()
}
fn grid(p: &View, l: &Location) -> String {
    let Some([x, z]) = l.at else { return String::new() };
    preview(p, l).and_then(|r| Region::grid_at(&[r], l.zone, x, z)).unwrap_or_default()
}
fn key(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}
fn toggle<T: Ord + Clone>(v: &mut BTreeSet<T>, item: T) {
    if !v.remove(&item) {
        v.insert(item);
    }
}
fn label(ui: &mut Ui, text: &str, color: Color32) {
    ui.label(RichText::new(text).strong().color(color));
}
enum Action {
    Records,
    Dispatch(String),
    Preview(Region, Option<&'static Location>),
    Guide(u32, usize),
    Resume,
    Nation(u8),
    Monster(u32),
    Recipe(u32),
    Withdraw(u16,u32),
    Page(Page),
    Map,
}
fn preview(p: &View, l: &Location) -> Option<Region> {
    if l.zone == 0 {
        return None;
    }
    p.gu?
        .map_regions()
        .iter()
        .filter(|r| r.zone == l.zone as i16 && r.ki != 0)
        .filter(|r| l.at.is_none_or(|[x, z]| objective_key(l.zone, x, z).is_none_or(|k| k == r.key)))
        .filter(|r| l.at.is_none_or(|[x, z]| Region::grid_at(std::slice::from_ref(*r), l.zone, x, z).is_some()))
        .min_by_key(|r| r.key != 0)
        .copied()
}
pub(super) fn pages(regions: &[Region], z: u16) -> Vec<Region> {
    let mut pages = Vec::new();
    for r in regions.iter().filter(|r| r.zone == z as i16 && r.ki != 0) {
        if !pages.iter().any(|other: &Region| other.file_id() == r.file_id()) {
            pages.push(*r)
        }
    }
    pages
}

const SPECIAL: &str = "Battlefields & instances";
fn group(z: u16) -> &'static str {
    match z {
        6
        | 8
        | 10
        | 13
        | 17
        | 19
        | 21
        | 23
        | 31
        | 32
        | 35..=44
        | 55..=57
        | 60
        | 63
        | 64
        | 66
        | 67
        | 69
        | 73..=78
        | 134
        | 135
        | 139
        | 144
        | 146
        | 163
        | 165
        | 168
        | 170
        | 179..=181
        | 185..=188
        | 201..=203
        | 206
        | 207
        | 209
        | 211 => SPECIAL,
        1 | 3 | 46 | 47 | 58 | 59 | 220..=228 => "Ships & airships",
        _ => super::super::zonetitle::region(z).unwrap_or("Other areas"),
    }
}
#[derive(Default)]
struct Chart {
    loading: Option<std::sync::mpsc::Receiver<Option<(String, u32, u32, Vec<u8>)>>>,
    image: Option<egui::TextureHandle>,
    failed: bool,
}
fn chart(ui: &mut Ui, w: &World, b: &mut Book, side: f32, focus: Color32) -> Option<&'static str> {
    ui.horizontal_wrapped(|ui| {
        for (i, t) in ["World", "Aht Urhgan"].iter().enumerate() {
            if ui.selectable_label(b.east == i, *t).clicked() {
                b.east = i;
            }
        }
    });
    let mode = b.east;
    let c = &mut b.charts[mode];
    if c.loading.is_none()
        && c.image.is_none()
        && !c.failed
        && let Some(index) = w.index.clone()
    {
        c.loading = Some(super::super::map::load(index, [5312, 53416][mode]));
    }
    if let Some(rx) = &c.loading {
        match rx.try_recv() {
            Ok(Some((name, x, y, rgba))) => {
                c.image = Some(ui.ctx().load_texture(
                    name,
                    egui::ColorImage::from_rgba_unmultiplied([x as usize, y as usize], &rgba),
                    Default::default(),
                ));
                c.loading = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ui.ctx().request_repaint();
            }
            _ => {
                c.failed = true;
                c.loading = None;
            }
        }
    }
    let Some(tex) = &c.image else {
        ui.weak(if c.failed {
            "World map unavailable. Choose a region from the list."
        } else {
            "Opening world map…"
        });
        return None;
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::click());
    let pen = ui.painter_at(rect);
    pen.image(tex.id(), rect, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)), Color32::WHITE);
    let markers = &w.conquest.markers[mode];
    let mut points = Vec::new();
    for m in markers.iter().filter(|m| m.par == -1 || m.id == 0 && m.par > 0) {
        let z = if m.par > 0 {
            m.par as u16
        } else {
            let Some(child) = markers.iter().find(|v| {
                v.par > 0 && v.id == m.id && index().zones.contains(&(v.par as u16)) && group(v.par as u16) != SPECIAL
            }) else {
                continue;
            };
            child.par as u16
        };
        if !index().zones.contains(&z) {
            continue;
        }
        let name = group(z);
        if name == SPECIAL
            || name == "Ships & airships"
            || name == "Other areas"
            || points.iter().any(|(n, _)| *n == name)
        {
            continue;
        }
        points.push((name, rect.min + egui::vec2(m.px as f32, m.py as f32) * (side / 512.)));
    }
    let hover = resp.hover_pos().or_else(|| resp.interact_pointer_pos()).and_then(|pos| {
        points
            .iter()
            .map(|(n, p)| (*n, p.distance(pos)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|v| v.1 < side * 0.095)
            .map(|v| v.0)
    });
    let mut label_pos = None;
    for (name, at) in points {
        let chosen = b.filter == 0 && b.expanded.contains(name);
        let hot = hover == Some(name);
        let radius = if hot || chosen { 8. } else { 5.5 };
        pen.circle_filled(at, radius + 2., Color32::BLACK);
        pen.circle_filled(
            at,
            radius,
            if hot || chosen {
                focus
            } else if group(w.pos_zone) == name {
                Color32::from_rgb(240, 196, 110)
            } else {
                Color32::WHITE
            },
        );
        if hot || (hover.is_none() && chosen) {
            label_pos = Some((name, at));
        }
    }
    if let Some((n, at)) = label_pos {
        let galley = pen.layout_no_wrap(n.into(), egui::FontId::proportional(16.), Color32::WHITE);
        let x = (at.x - galley.size().x / 2.).max(rect.left() + 4.).min(rect.right() - galley.size().x - 4.);
        let p = egui::pos2(x, if at.y < rect.top() + 40. { at.y + 12. } else { at.y - 34. });
        pen.rect_filled(egui::Rect::from_min_size(p, galley.size()).expand(3.), 2., Color32::BLACK);
        pen.galley(p, galley, Color32::WHITE);
    }
    if hover.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.weak(format!("Here · {}", group(w.pos_zone)));
    if resp.clicked() { hover } else { None }
}
// For destinations with no chart, identify the approach, never a fictitious floor.
fn approaches(z: u16) -> Vec<u16> {
    let mut result: Vec<u16> = tlmap::zone_lines()
        .iter()
        .filter_map(|&(from, _, to)| (to == z && from != z && index().zones.contains(&from)).then_some(from))
        .collect();
    result.extend_from_slice(match z {
        1 => &[2],
        3 => &[4],
        6 => &[5],
        8 => &[7],
        10 => &[9],
        13 => &[12],
        14 => &[102, 108, 117],
        17 | 19 | 21 | 23 => return vec![z - 1],
        31 => &[29, 30],
        36 => &[35],
        37 | 38 => &[33],
        46 => &[249],
        59 => &[53],
        47 | 58 => &[50],
        57 | 78 => &[79],
        60 => &[54],
        64 => &[61],
        67 => &[52],
        77 => &[72],
        139 => &[142],
        144 => &[143],
        146 => &[145],
        163 => &[160],
        165 => &[162],
        168 => &[208],
        170 => &[169],
        179 => &[158],
        180 => &[130],
        181 => &[178],
        201 => &[113],
        202 => &[153],
        203 | 206 => &[204],
        207 => &[205],
        209 => &[208],
        211 => &[160],
        220 | 227 => &[249],
        221 | 228 => &[248],
        223 => &[232, 246],
        224 => &[236, 246],
        225 => &[240, 246],
        226 => &[250, 246],
        242 => &[239],
        _ => &[],
    });
    result.sort_unstable();
    result.dedup();
    result
}
fn approach(ui: &mut Ui, p: &View, w: &World, z: u16, act: &mut Option<Action>) {
    ui.weak(match z {
        242 => "Enter from Windurst Walls and follow the central stairway.",
        14 => "Use a Shattered Telepoint at the appropriate crag.",
        1 | 3 | 46 | 47 | 58 | 59 | 220..=228 => "Board at the departure point. Check the sailing schedule.",
        _ => "Check entry requirements before traveling.",
    });
    if let Some(gu) = p.gu {
        ui.horizontal_wrapped(|ui| {
            ui.label("Approach via");
            for zone in approaches(z) {
                if let Some(page) = pages(gu.map_regions(), zone).first()
                    && ui.link(place_name(p, w, zone)).clicked()
                {
                    *act = Some(Action::Preview(*page, None));
                }
            }
        });
    }
}
// Rank a direct place-name match ahead of an instance or a whole matching region.
fn zone_rank(name: &str, query: &str) -> u8 {
    if query.is_empty() {
        return 0;
    }
    let n = key(name);
    if n == query {
        0
    } else if n.starts_with(query) {
        1
    } else if n.contains(query) {
        2
    } else {
        3
    }
}
#[test]
fn atlas_prefers_direct_names_and_resets_cursor() {
    assert!(zone_rank("Valkurm Dunes", "valkurm") < zone_rank("Dynamis - Valkurm", "valkurm"));
    assert!(zone_rank("Valkurm Dunes", "dynamisvalkurm") > zone_rank("Dynamis - Valkurm", "dynamisvalkurm"));
    let mut b = Book::default();
    b.show(2);
    b.cursor_zone = Some(39);
    assert!(b.navigate(egui::Key::PageUp));
    assert_eq!(b.filter, 3);
    assert_eq!(b.cursor_zone, None);
    b.navigate(egui::Key::PageDown);
    assert_eq!(b.filter, 0);
}
fn atlas(ui: &mut Ui, p: &View, w: &World, b: &mut Book, act: &mut Option<Action>, height: f32) {
    let Some(gu) = p.gu else { return };
    let focus = p.m.theme.color("focus");
    let mut jump = None;
    ui.horizontal_wrapped(|ui| {
        for (i, title) in ["Regions", "Favorites", "Recent", "Battlefields & instances"].iter().enumerate() {
            if ui.selectable_label(b.filter == i, *title).clicked() {
                b.filter = i;
                b.changed();
            }
        }
        if ui.button("My location").clicked() {
            *act = Some(Action::Map)
        }
    });
    ui.separator();
    let width = ui.available_width();
    let side = (width * 0.49).min(height - 64.).max(128.);
    let narrow = width < 590.;
    let body = |ui: &mut Ui| {
        ui.vertical(|ui| {
            ui.set_width(side);
            if let Some(region) = chart(ui, w, b, side, focus) {
                b.filter = 0;
                b.query.clear();
                b.changed();
                b.expanded.clear();
                b.expanded.insert(region.into());
                jump = Some(region);
            }
        });
        ui.vertical(|ui| {
            ui.set_width(if narrow { width - 10. } else { width - side - 16. });
            let filter = key(&b.query);
            let mut zones = Vec::new();
            for &z in &index().zones {
                let name = place_name(p, w, z);
                let category = group(z);
                let recent = b.saved.recent.iter().position(|&i| i == z);
                if b.filter == 1 && !b.saved.favorite.contains(&z)
                    || b.filter == 2 && recent.is_none()
                    || b.filter == 3 && category != SPECIAL
                {
                    continue;
                }
                let rank = zone_rank(&name, &filter);
                if rank == 3 && !key(category).contains(&filter) {
                    continue;
                }
                zones.push((category, name, z, recent.unwrap_or(99), rank));
            }
            let grouped = b.filter == 0 && filter.is_empty();
            let sort_recent = b.filter == 2;
            zones.sort_by(|a, b| {
                if !filter.is_empty() {
                    let rank = a.4.cmp(&b.4);
                    if !rank.is_eq() {
                        return rank;
                    }
                }
                let order = if grouped {
                    a.0.cmp(b.0)
                } else if sort_recent {
                    a.3.cmp(&b.3)
                } else {
                    std::cmp::Ordering::Equal
                };
                order.then_with(|| a.1.cmp(&b.1))
            });
            let movement = std::mem::take(&mut b.move_by);
            if !zones.is_empty() {
                let at = zones.iter().position(|row| Some(row.2) == b.cursor_zone).unwrap_or(0);
                let next = jump
                    .and_then(|g| zones.iter().find(|v| v.0 == g))
                    .unwrap_or(&zones[at.saturating_add_signed(movement).min(zones.len() - 1)]);
                b.cursor_zone = Some(next.2);
                if b.follow && (!grouped || b.expanded.contains(next.0)) {
                    toggle(&mut b.saved.favorite, next.2);
                }
                if grouped && (movement != 0 || b.confirm || b.follow) {
                    b.expanded.insert(next.0.into());
                    b.east = usize::from(matches!(
                        next.0,
                        "West Aht Urhgan" | "Mamool Ja Savagelands" | "Halvung" | "Arrapago Islands" | "Alzadaal"
                    ));
                }
                if b.confirm {
                    let map = pages(gu.map_regions(), next.2).into_iter().next().or_else(|| {
                        approaches(next.2).into_iter().find_map(|z| pages(gu.map_regions(), z).into_iter().next())
                    });
                    if let Some(r) = map {
                        *act = Some(Action::Preview(r, None));
                    }
                }
            }
            ui.horizontal_wrapped(|ui| {
                ui.weak(format!("{} {}", zones.len(), if zones.len() == 1 { "zone" } else { "zones" }));
                if grouped && ui.button("Collapse all").clicked() {
                    b.expanded.clear();
                    b.reset_scroll = true;
                }
                if (!grouped || zones.is_empty()) && ui.button("Show all maps").clicked() {
                    b.filter = 0;
                    b.query.clear();
                    b.changed();
                }
            });
            let mut area = egui::ScrollArea::vertical()
                .id_salt("atlas-zones")
                .max_height(height - 34.)
                .auto_shrink([false, false]);
            if b.reset_scroll {
                area = area.vertical_scroll_offset(b.saved.offset[2]);
                b.reset_scroll = false;
            }
            let scroll = area.show(ui, |ui| {
                if zones.is_empty() {
                    ui.weak(match (b.filter, filter.is_empty()) {
                        (1, true) => "Select the star beside a zone in Regions to save it here.",
                        (2, true) => "Maps you preview will appear here.",
                        _ => "No zones match your search.",
                    });
                }
                let mut last = "";
                for (g, name, z, _, _) in zones {
                    if grouped && last != g {
                        last = g;
                        let expanded = b.expanded.contains(g);
                        let header = ui.selectable_label(expanded, format!("{} {g}", if expanded { "▾" } else { "▸" }));
                        if jump == Some(g) {
                            header.scroll_to_me(Some(egui::Align::Min));
                        }
                        if header.clicked() {
                            if expanded {
                                b.expanded.remove(g);
                            } else {
                                b.expanded.insert(g.into());
                                b.east = usize::from(matches!(
                                    g,
                                    "West Aht Urhgan"
                                        | "Mamool Ja Savagelands"
                                        | "Halvung"
                                        | "Arrapago Islands"
                                        | "Alzadaal"
                                ));
                                b.cursor_zone = Some(z);
                            }
                        }
                    }
                    if grouped && !b.expanded.contains(g) {
                        continue;
                    }
                    ui.push_id(z, |ui| {
                        let maps = pages(gu.map_regions(), z);
                        ui.horizontal_wrapped(|ui| {
                            let saved = b.saved.favorite.contains(&z);
                            if ui
                                .selectable_label(saved, if saved { "★" } else { "☆" })
                                .on_hover_text(if saved { "Remove from Favorites" } else { "Add to Favorites" })
                                .clicked()
                            {
                                toggle(&mut b.saved.favorite, z);
                            }
                            let selected = b.cursor_zone == Some(z);
                            let row = ui.selectable_label(selected, name);
                            if selected && (movement != 0 || b.follow) {
                                row.scroll_to_me(None)
                            }
                            if maps.is_empty() {
                                if row.clicked() {
                                    b.cursor_zone = Some(z);
                                }
                                if selected || row.clicked() {
                                    approach(ui, p, w, z, act)
                                } else {
                                    ui.weak("Directions");
                                }
                            } else if row.clicked() {
                                b.cursor_zone = Some(z);
                                *act = Some(Action::Preview(maps[0], None))
                            }
                            if z == w.pos_zone {
                                label(ui, "Here", focus)
                            }
                            if maps.len() > 1 {
                                for (i, r) in maps.iter().enumerate() {
                                    if ui.button((i + 1).to_string()).clicked() {
                                        b.cursor_zone = Some(z);
                                        *act = Some(Action::Preview(*r, None))
                                    }
                                }
                            }
                        });
                    });
                }
            });
            b.saved.offset[2] = scroll.state.clamped_offset().y;
        });
    };
    if narrow {
        egui::ScrollArea::vertical().id_salt("atlas-compact").max_height(height).show(ui, body);
    } else {
        ui.horizontal_top(body);
    }
}

struct View<'a> {
    gu: Option<&'a super::GameUi>,
    m: &'a super::Modern,
    names: Vec<String>,
}
fn details(ui: &mut Ui, p: &View, w: &World, b: &mut Book, e: &'static Entry, act: &mut Option<Action>) {
    let focus = p.m.theme.color("focus");
    let id = e.key();
    let (status, hint) = e.review(w);
    if !e.number.is_empty() {
        label(ui, &e.number, focus)
    }
    ui.heading(&e.name);
    label(ui, status.label(), focus);
    ui.label(hint);
    ui.separator();
    let next = e.suggested(w);
    let l = if next > 0 { &e.guide[next - 1] } else { e.target(w) };
    if let Some((_, job)) = &e.job {
        ui.label(format!("Main job · {job}"));
    }
    if next > 0 {
        ui.label(format!("Suggested step {next} · {}", l.text));
    }
    if l.zone != 0 {
        let known_start = !e.mission() || (e.log < 3 && e.id == 0);
        label(
            ui,
            if next > 0 || (e.live(w).is_some() && !std::ptr::eq(l, &e.place)) {
                "Current objective"
            } else if known_start {
                "Starting point"
            } else {
                "First known objective"
            },
            focus,
        );
        if l.at.is_none() && matches!(l.npc.as_str(), "Field task" | "Next task") {
            ui.label(place_name(p, w, l.zone));
        } else {
            ui.label(format!("{}  {}  {}", l.npc, place_name(p, w, l.zone), grid(p, l)));
        }
        if let Some([x, z]) = l.at {
            ui.weak(format!("X {x:.1}   Z {z:.1}"));
        }
        if !approaches(l.zone).is_empty() && p.gu.is_some_and(|g| pages(g.map_regions(), l.zone).is_empty()) {
            approach(ui, p, w, l.zone, act);
        }
        if l.at.is_none() {
            ui.weak("The route ends at the zone entrance. Use the guide to search inside.");
        }
    } else {
        if l.npc.is_empty() {
            ui.weak("Starting point unconfirmed.");
        } else {
            ui.label(&l.npc);
        }
    }
    if !e.fame.is_empty() {
        ui.label(format!("Requires {} or higher", e.fame));
    }
    if !e.mission() && !b.history.is_empty() && ui.button("◀ Back to previous quest").clicked() {
        b.previous_quest();
    }
    for (area, n, title) in &e.requires {
        let done = quests::has(&w.journal, *area, *n, true);
        let prefix = if done { "Completed" } else { "Requires" };
        if let Some(parent) = prereq(*area, *n) {
            if ui.link(format!("{prefix} · {}", parent.name)).clicked() {
                b.history.push((id, std::mem::take(&mut b.query), b.filter, b.saved.offset[1]));
                b.filter = 0;
                b.saved.selected[1] = Some(parent.key());
                b.saved.hidden.remove(&format!("1-{}", parent.group));
                b.reveal_selected = true;
            }
        } else {
            ui.label(format!("{prefix} · {title}"));
        }
    }
    if !e.condition.is_empty() {
        ui.label(&e.condition);
    }
    if (e.log, e.id) == (3, 128) && !e.mission() {
        ui.label("Main job level 50 at the first cap");
    } else if e.level > 0 {
        ui.label(format!("Main job level {} or higher", e.level));
    }
    if !e.items.is_empty() && !(e.log == 1 && e.id == 0 && e.live(w).is_some_and(|s| s.step > 1)) {
        if e.materials.len() != e.items.len() {
            ui.label(format!("Items needed · {}", e.items.join(", ")));
        }
    }
    if !e.materials.is_empty() && status != Status::Done {
        ui.push_id(id, |ui| {
            let ready=e.materials.iter().filter(|(_,item,qty,_)|owned(w,*item)>=*qty).count();
            if e.alternatives {
                ui.label(if ready>0 {"Choose one · At least one option in your bag"} else {"Choose one of these options"});
            } else if e.materials.len()>1 {
                ui.label(format!("Materials in your bag · {ready}/{} ready",e.materials.len()));
            }
            for (name, item, qty, sources) in &e.materials {
                let owned = owned(w, *item);
                let need = qty.saturating_sub(owned);
                let summary = if need==0 {format!("{name} · Ready ({owned}/{qty})")}
                    else {format!("{name} · {owned}/{qty} in inventory · Need {need}")};
                let stored=w.artisan_counts.get(item).copied().unwrap_or(0);
                if need>0 && stored>0 && w.lua.takes("/journeywithdraw") {
                    let count=need.min(stored);
                    if ui.button(format!("Withdraw {count} × {name} · {stored} stored")).clicked(){
                        *act=Some(Action::Withdraw(*item,count));
                    }
                }
                if sources.is_empty() {
                    ui.label(summary);
                } else {
                    ui.collapsing(format!("{summary} · Drops"), |ui| {
                        for (zone, mob) in sources {
                            ui.label(format!("{mob} · {}", place_name(p, w, *zone)));
                        }
                    });
                }
            }
        });
    }
    if !e.reward.is_empty() && !b.saved.hide_rewards {
        ui.label(format!("Reward · {}", e.reward));
    }
    let live = e.live(w);
    let dest = live.map_or(l.zone, |s| s.zone);
    ui.horizontal_wrapped(|ui| {
        let marked = b.saved.marks.contains(&id);
        if ui.button(if marked { "Remove bookmark" } else { "Bookmark" }).clicked() {
            toggle(&mut b.saved.marks, id);
            if !marked {
                if e.mission() { b.saved.show_missions = true } else { b.saved.show_quests = true }
            }
        }
        if b.tracks(id) {
            label(
                ui,
                if b.saved.route == Some((id, 0)) && e.automatic() { "Following quest" } else { "Tracking" },
                focus,
            );
            if b.saved.route != Some((id, 0)) && e.automatic() && ui.button("Resume automatic steps").clicked() {
                *act = Some(Action::Guide(id, 0));
            }
        } else if status != Status::Done
            && dest != 0
            && (live.is_some()
                || l.at.is_some()
                || (next > 0 && dest != w.pos_zone && tlmap::exit_toward(w, dest).is_some()))
            && ui
                .button(if next > 0 && l.at.is_none() {
                    "Track route to zone"
                } else if next > 0 || live.is_some() {
                    "Track current step"
                } else if e.mission() && !(e.log < 3 && e.id == 0) {
                    "Track objective"
                } else {
                    "Track start"
                })
                .clicked()
        {
            *act = Some(Action::Guide(id, 0))
        }
        if let Some(r) = preview(p, l)
            && ui.button("Preview map").clicked()
        {
            *act = Some(Action::Preview(r, Some(l)))
        }
    });
    if dest != 0 && dest != w.pos_zone {
        if let Some(h) = adventure::travel(w, dest) {
            label(ui, &h, focus);
        }
        if let Some(path) = tlmap::walking_route(w.pos_zone, dest) {
            ui.weak(format!(
                "On foot · {}",
                path.into_iter().map(|z| place_name(p, w, z)).collect::<Vec<_>>().join(" → ")
            ));
        } else {
            ui.weak("No known walking route from here.");
        }
    }
    if !e.objectives().is_empty() {
        ui.separator();
        let shown = b.reveal == Some(id);
        let count = e.objectives().len();
        let unit = if e.outline {
            if count == 1 { "starting hint" } else { "contact notes" }
        } else if count == 1 {
            "guide step"
        } else {
            "guide steps"
        };
        if ui.button(format!("{} {count} {unit}", if shown { "Hide" } else { "Reveal" })).clicked() {
            b.reveal = if shown { None } else { Some(id) }
        }
        if shown {
            if e.outline {
                ui.weak("Known interactions only. Some depend on your choices and may occur in a different order.");
            } else if !e.mission() {
                ui.weak(if e.automatic() {
                    "Tracking follows confirmed progress where possible. Select a step to override it."
                } else {
                    "Pick a step to follow. Change it here when you’re ready."
                });
            }
            for (i, s) in e.objectives().iter().enumerate() {
                ui.push_id(i, |ui| {
                    if e.outline {
                        label(ui, &s.npc, focus);
                    } else {
                        label(ui, &format!("Step {}  {}", i + 1, s.npc), focus);
                    }
                    ui.label(&s.text);
                    if !e.mission()
                        && status != Status::Done
                        && s.zone != 0
                        && ui
                            .selectable_label(
                                b.saved.route == Some((id, i + 1)),
                                if s.at.is_none() {
                                    "Track zone only"
                                } else if e.outline {
                                    "Track location"
                                } else {
                                    "Track this step"
                                },
                            )
                            .clicked()
                    {
                        *act = Some(Action::Guide(id, i + 1))
                    }
                    if let Some(r) = preview(p, s)
                        && ui.link(format!("{} {}", place_name(p, w, s.zone), grid(p, s))).clicked()
                    {
                        *act = Some(Action::Preview(r, Some(s)))
                    }
                });
            }
        }
    }
    if !e.mission()
        && let Some(d) = w
            .logs
            .as_ref()
            .and_then(|ls| ls.quests.get(e.log as usize))
            .and_then(|f| f.entries.iter().find(|x| x.number == e.id as u32))
    {
        ui.separator();
        ui.label(&d.desc);
    }
}
fn browse(ui: &mut Ui, p: &View, w: &World, b: &mut Book, act: &mut Option<Action>, height: f32) {
    let tab = b.saved.tab;
    let top = ui.cursor().top();
    let mut done = 0;
    let mut total = 0;
    ui.horizontal_wrapped(|ui| {
        for (i, title) in [
            "All",
            "In progress",
            "Eligible",
            "Locked",
            "Completed",
            "Check requirements",
            "Bookmarks",
            "Tracked",
            "For you",
            "Here",
            "Rewards",
        ]
        .iter()
        .enumerate()
        {
            if i == 2 && tab == 0 {
                continue;
            }
            if ui.selectable_label(i == b.filter, *title).clicked() {
                if i != 0 {
                    b.filtered_hidden.clear();
                }
                b.filter = i;
                b.saved.offset[tab]=0.;
                if i == 10 {
                    b.saved.hide_rewards = false;
                }
                if i >= 8 {
                    b.saved.selected[tab] = None;
                }
                b.history.clear();
                b.reset_scroll = true
            }
        }
    });
    let query = key(&b.query);
    let mut rows = Vec::new();
    for e in index().entries.iter().filter(|e| e.mission() == (tab == 0)) {
        let status = e.review(w).0;
        total += 1;
        if status == Status::Done {
            done += 1;
        }
        if b.filter == 8 && !matches!(status, Status::Active | Status::Ready)
            || b.filter == 9
                && (e.live(w).map_or(e.target(w).zone, |s| s.zone) != w.pos_zone
                    || matches!(status, Status::Done | Status::Locked))
            || b.filter == 10 && e.reward.is_empty()
            || b.filter == 7
                && !b.route.as_ref().or_else(|| super::tlguide::tracked(w)).is_some_and(|s| {
                    if s.log >= 250 { b.tracks(e.key()) } else { e.mission() && e.log == s.log && s.mission == e.id }
                })
            || b.filter == 6 && !b.saved.marks.contains(&e.key())
            || (1..=5).contains(&b.filter) && b.filter != status as usize + 1
        {
            continue;
        }
        if !query.is_empty()
            && (b.saved.hide_rewards || !key(&e.reward).contains(&query))
            && !key(&e.items.join(" ")).contains(&query)
            && !key(&format!("{} {} {} {} {}", e.name, e.number, e.place.npc, e.group, place_name(p, w, e.place.zone)))
                .contains(&query)
        {
            continue;
        }
        rows.push((e, status));
    }
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.weak(format!("{done} of {total} completed"));
        if b.filter == 8 {
            rows.sort_by_key(|(e, s)| {
                (*s != Status::Active, e.target(w).zone != w.pos_zone, e.log != w.journal.nation, e.group.as_str())
            });
            ui.weak("In progress and eligible · local goals first within each status");
        } else if b.filter == 9 {
            ui.weak(format!(
                "{} · {} nearby · check individual requirements",
                place_name(p, w, w.pos_zone),
                rows.len()
            ));
        }
        if ui.checkbox(&mut b.saved.hide_rewards, "Hide rewards").changed() && b.saved.hide_rewards && b.filter == 10 {
            b.filter = 0;
        }
    });
    let height = (height - (ui.cursor().top() - top - 28.).max(0.)).max(90.);
    if rows.is_empty() {
        ui.weak(match b.filter {
            6 => "No matching bookmarks. Select Bookmark on an entry to save it.",
            7 => "No matching tracked objective. Choose an entry and select Track.",
            _ => "No matches. Try All or clear your search.",
        });
        if ui.button("Show all").clicked() {
            b.filter = 0;
            b.query.clear();
            b.reset_scroll = true;
        }
        return;
    }
    let selected = rows
        .iter()
        .find(|(e, _)| Some(e.key()) == b.saved.selected[tab])
        .or_else(|| (b.filter == 8).then(|| &rows[0]))
        .or_else(|| rows.iter().find(|(e, _)| b.tracks(e.key())))
        .or_else(|| rows.iter().find(|(e, _)| e.log == w.journal.nation && e.live(w).is_some()))
        .or_else(|| {
            rows.iter()
                .find(|(e, status)| e.log == w.journal.nation && *status != Status::Done && *status != Status::Locked)
        })
        .unwrap_or(&rows[0])
        .0;
    if b.saved.selected[tab].is_none_or(|id| entry(id).is_none()) {
        b.saved.selected[tab] = Some(selected.key());
        b.reveal_selected = true;
    }
    let mut selected = selected;
    let movement = std::mem::take(&mut b.move_by);
    if movement != 0 {
        let at = rows.iter().position(|r| r.0.key() == selected.key()).unwrap_or(0);
        selected = rows[at.saturating_add_signed(movement).min(rows.len() - 1)].0;
        b.saved.selected[tab] = Some(selected.key());
        b.reveal_selected = true;
        b.reveal = None;
        let tag = format!("{tab}-{}", if b.filter == 8 { "Suggested goals" } else { &selected.group });
        b.saved.hidden.remove(&tag);
        b.filtered_hidden.remove(&tag);
    }
    let target =
        selected.suggested(w).checked_sub(1).and_then(|i| selected.guide.get(i)).unwrap_or_else(|| selected.target(w));
    if std::mem::take(&mut b.bookmark) {
        toggle(&mut b.saved.marks,selected.key());
        if b.saved.marks.contains(&selected.key()){
            if selected.mission(){b.saved.show_missions=true;}else{b.saved.show_quests=true;}
        }
    }
    if let Some(row)=b.context {
        let mut options=vec![];
        if selected.review(w).0!=Status::Done {
            if target.zone!=0 {options.push(("Track".to_owned(),Action::Guide(selected.key(),0)));}
            if w.lua.takes("/journeywithdraw"){
                for (name,item,qty,_) in &selected.materials {
                    let amount=qty.saturating_sub(owned(w,*item)).min(w.artisan_counts.get(item).copied().unwrap_or(0));
                    if amount>0 {options.push((format!("Withdraw {amount} × {name}"),Action::Withdraw(*item,amount)));}
                }
            }
        }
        let row=row.min(options.len());
        b.context=Some(row);
        let mut chosen=None;
        ui.horizontal_wrapped(|ui|{
            for (i,(text,_)) in options.iter().enumerate(){
                if ui.selectable_label(i==row,text).clicked(){chosen=Some(i);}
            }
            if ui.selectable_label(row==options.len(),"Back").clicked(){chosen=Some(options.len());}
        });
        if let Some(i)=chosen.or_else(||b.confirm.then_some(row)){
            b.context=None;
            *act=options.into_iter().nth(i).map(|(_,a)|a);
        }
    }else if b.follow && selected.review(w).0 != Status::Done && target.zone != 0 {
        *act = Some(Action::Guide(selected.key(), 0));
    } else if b.confirm {
        if let Some(r) = preview(p, target) {
            *act = Some(Action::Preview(r, Some(target)))
        } else if !selected.objectives().is_empty() {
            b.reveal = Some(selected.key());
        }
    }
    let reveal_selected = std::mem::take(&mut b.reveal_selected);
    let width = ui.available_width();
    let left = width * 0.43;
    ui.horizontal_top(|ui| {
        ui.set_height(height);
        ui.vertical(|ui| {
            ui.set_width(left);
            let mut area = egui::ScrollArea::vertical();
            if b.reset_scroll {
                area = area.vertical_scroll_offset(b.saved.offset[tab]);
                b.reset_scroll = false;
            }
            let scroll =
                area.id_salt(("journal-list", tab)).max_height(height).auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(left - 16.);
                    for group in rows.chunk_by(|a, next| b.filter == 8 || a.0.group == next.0.group) {
                        let g = if b.filter == 8 { "Suggested goals" } else { &group[0].0.group };
                        let tag = format!("{tab}-{g}");
                        let collapsed = if query.is_empty() && b.filter == 0 {
                            &mut b.saved.hidden
                        } else {
                            &mut b.filtered_hidden
                        };
                        let hidden = collapsed.contains(&tag);
                        if ui
                            .button(
                                RichText::new(format!("{}  {}  ·  {}", if hidden { "▸" } else { "▾" }, g, group.len()))
                                    .color(p.m.theme.color("focus")),
                            )
                            .clicked()
                        {
                            toggle(collapsed, tag)
                        }
                        if hidden {
                            continue;
                        }
                        for &(e, status) in group {
                            let mark = if b.saved.marks.contains(&e.key()) {
                                "★ "
                            } else if status == Status::Active {
                                "▸ "
                            } else {
                                ""
                            };
                            let title =
                                if e.mission() { format!("{}  ·  {}", e.number, e.name) } else { e.name.clone() };
                            let title = if b.filter == 10 && !b.saved.hide_rewards {
                                format!("{title}\n{}", e.reward)
                            } else {
                                title
                            };
                            let row = ui
                                .selectable_label(e.key() == selected.key(), format!("{mark}{title}"))
                                .on_hover_text(status.label());
                            if reveal_selected && e.key() == selected.key() {
                                row.scroll_to_me(Some(egui::Align::Center));
                            }
                            if row.clicked() {
                                b.history.clear();
                                selected = e;
                                b.saved.selected[tab] = Some(e.key());
                                b.reveal = None
                            }
                        }
                    }
                });
            b.saved.offset[tab] = scroll.state.clamped_offset().y;
        });
        ui.add_space(5.);
        ui.vertical(|ui| {
            ui.set_width((width - left - 30.).max(140.));
            let area=egui::ScrollArea::vertical().id_salt(("journal-detail",selected.key())).max_height(height);
            let scroll=b.detail_scroll(tab,area).show(ui, |ui| {
                    ui.scroll_with_delta(egui::vec2(0.,w.padx.details_scroll));
                    details(ui,p,w,b,selected,act)
                });
            b.detail_position(tab,scroll.state.clamped_offset().y);
        });
    });
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Page {
    Chapter(usize),
    Records,
    MissionLog,
    QuestLog,
    Tool(&'static str),
}

pub(super) fn header(ui: &mut Ui, m: &super::Modern, active: Page) -> Option<Page> {
    let mut next = None;
    ui.spacing_mut().interact_size.y = 27.;
    ui.spacing_mut().item_spacing = egui::vec2(7., 5.);
    ui.horizontal_wrapped(|ui| {
        for (page, name, icon) in [
            (Page::Chapter(HOME), "Home", "icons/mog_house"),
            (Page::Chapter(0), "Missions", "icons/quest_log"),
            (Page::Chapter(1), "Quests", "icons/quest"),
            (Page::Chapter(2), "World Atlas", "icons/map"),
            (Page::Chapter(3), "Journey", "icons/abilities"),
            (Page::Records, "Records of Eminence", "icons/quest_log"),
        ] {
            if chapter(ui, m, name, icon, active == page) && active != page {
                next = Some(page);
            }
        }
        ui.menu_button("More", |ui| {
            for (name, page) in [
                ("Mission log", Page::MissionLog), ("Quest log", Page::QuestLog),
                ("Companion stories", Page::Tool("//ql stories")), ("Custom quests", Page::Tool("//ql quests")),
                ("Sidebar", Page::Tool("//ql tracker")),
            ] {
                if ui.selectable_label(active == page, name).clicked() {
                    if active != page { next = Some(page); }
                    ui.close();
                }
            }
        });
    });
    next
}

// Keep the four saved guide chapters intact while displaying a native list.
pub(super) fn open_page(w: &mut World, page: Page) {
    load(w);
    super::super::lua::close_window_by(w, "timeless-journal", "journal");
    super::journal::leave_logs(w);
    let b = &mut w.tlmap.book;
    let resume = b.open || b.records_return;
    b.cancel_children();
    b.typing = false;
    b.cancel_price();
    b.open = false;
    match page {
        Page::Chapter(i) => {
            if resume && b.saved_tab() == i { b.open = true; } else { b.show(i); }
        }
        Page::Tool(cmd) => {
            if cmd == "//ql tracker" { b.show(HOME); b.live.settings=true; w.mguide_on=true; w.mguide_save=true; return; }
            else { b.legacy_return = Some((w.pos_zone, std::time::Instant::now()+std::time::Duration::from_millis(500), false)); }
            w.lua.type_line(cmd);
        }
        Page::MissionLog | Page::QuestLog | Page::Records => {
            b.records_return = resume;
            if page == Page::MissionLog {
                super::super::missions::open_menu(w);
            } else {
                super::super::quests::open(w);
                if page == Page::Records { w.journal_roe = Some(0); }
            }
        }
    }
}

pub(super) fn events(w: &mut World, events: &[egui::Event]) -> bool {
    let b = &mut w.tlmap.book;
    if !b.typing && !b.price_open() {
        for e in events {
            if let egui::Event::Key { key, modifiers, pressed: true, repeat: false, .. } = e {
                use egui::Key::*;
                let left = (*key == Tab && modifiers.shift) || (*key == ArrowLeft && modifiers.is_none());
                if b.home {
                    match key {
                        Escape => { b.open = false; b.save(); }
                        _ if left => open_page(w, Page::Records),
                        Tab | ArrowRight => b.tab(0),
                        ArrowDown => b.move_by = 1,
                        ArrowUp => b.move_by = -1,
                        Enter => b.confirm = true,
                        _ => continue,
                    }
                    return true;
                }
                if b.saved.tab<2 {
                    match key {
                        F6=>{b.context=if b.context.is_some(){None}else{Some(0)};return true;}
                        F7=>{b.bookmark=true;return true;}
                        Escape if b.context.is_some()=>{b.context=None;return true;}
                        ArrowUp if b.context.is_some()=>{b.context=b.context.map(|n|n.saturating_sub(1));return true;}
                        ArrowDown if b.context.is_some()=>{b.context=b.context.map(|n|n.saturating_add(1));return true;}
                        Enter if b.context.is_some()=>{b.confirm=true;return true;}
                        _=>{b.context=None;}
                    }
                }else if *key==F7 && b.saved.tab==2 {b.follow=true;return true;}
                let prev = (*key == Tab && modifiers.shift) || (*key == ArrowLeft && modifiers.is_none());
                let next = (*key == Tab && !modifiers.shift) || (*key == ArrowRight && modifiers.is_none());
                if prev && b.saved.tab == 0 { b.tab(HOME); return true; }
                if next && b.saved.tab == 3 {
                    open_page(w, Page::Records);
                    return true;
                }
            }
        }
    }
    !b.home && b.events(events)
}

pub(super) fn chapter(ui:&mut Ui, m:&super::Modern, name:&str, icon:&str, selected:bool)->bool {
    let mut text=egui::text::LayoutJob::default();
    text.append(name,26.,egui::TextFormat{font_id:egui::FontId::new(m.theme.ui*1.12,super::menu_family()),
        color:m.theme.color(if selected {"gold"} else {"text"}),..Default::default()});
    let edge=m.theme.color(if selected {"focus"} else {"bronze"});
    let response=ui.add(egui::Button::new(text).min_size(egui::vec2(0.,34.)).corner_radius(2.)
        .fill(if selected {edge.gamma_multiply(0.27)} else {m.theme.color("surface")})
        .stroke(egui::Stroke::new(1.,edge.gamma_multiply(if selected {1.}else{0.5}))));
    super::pewter::symbol(ui,m,icon,response.rect);
    if selected || response.hovered(){
        let bar=response.rect.shrink(2.);
        ui.painter().line_segment([bar.left_bottom(),bar.right_bottom()],egui::Stroke::new(2.,m.theme.color("focus")));
    }
    response.clicked()
}

impl Book {
    fn go_back(&mut self) -> bool {
        if self.previous_quest() { return true; }
        if !self.from_home {
            self.reopen_artisan=self.from_artisan.is_some();
            return false;
        }
        let row = self.home_row;
        self.tab(HOME);
        self.home_row = row;
        true
    }
    fn previous_quest(&mut self)->bool {
        if self.home || self.saved.tab!=1 {return false;}
        let Some((parent,q,f,y))=self.history.pop() else {return false};
        self.saved.selected[1]=Some(parent);
        self.query=q;
        self.filter=f;
        self.saved.offset[1]=y;
        self.reveal_selected=true;
        true
    }
    pub(crate) fn has_child(&self)->bool {self.live.atlas_return.is_some() || self.recipe_return.is_some() || self.legacy_return.is_some() || self.records_return}
    pub(super) fn cancel_children(&mut self) {
        self.live.atlas_return=None;
        self.return_to_book=false;
        self.from_artisan=None;
        self.reopen_artisan=false;
        self.recipe_return=None;
        self.records_return=false;
        self.legacy_return=None;
        self.preview_pin=None;
    }
}

pub(super) const HOME: usize = 4;

fn home_row(ui: &mut Ui, m: &super::Modern, label: &str, icon: &str, detail: &str, on: bool) -> egui::Response {
    let width = ui.available_width();
    let mut text = egui::text::LayoutJob::default();
    text.wrap.max_width = (width - 82.).max(100.);
    text.append(label, 0., egui::TextFormat {
        font_id: egui::FontId::new(m.theme.ui * 1.24, super::menu_family()),
        color: m.theme.color("gold"), ..Default::default()
    });
    if !detail.is_empty() {
        text.append(&format!("    {detail}"), 0., egui::TextFormat {
            font_id: egui::FontId::proportional(m.theme.ui),
            color: m.theme.color(if on {"text"} else {"muted"}), ..Default::default()
        });
    }
    let galley = ui.painter().layout_job(text);
    let size = egui::vec2(width, (galley.size().y + 16.).max(44.));
    let (rect,response) = ui.allocate_exact_size(size,egui::Sense::click());
    let face = if on {"controls/list_row_selected"} else if response.hovered() {"controls/list_row_hover"} else {"controls/list_row_normal"};
    super::rows::face(ui.painter(),m,rect,face,Color32::WHITE);
    let mut art=rect;
    art.min.x += 22.;
    super::pewter::symbol(ui,m,icon,art);
    ui.painter().galley(rect.left_center()+egui::vec2(52.,-galley.size().y/2.),galley,Color32::WHITE);
    super::rows::more_mark(ui.painter(),m,rect,on);
    response
}

// Home is transient. Opening it must never overwrite the character's last chapter.
fn home(ui: &mut Ui, view: &View, w: &World, b: &mut Book, act: &mut Option<Action>, height: f32) {
    use super::tlguide;
    enum Link { Route(Action), Chapter(usize), Guide(u32), Basket, Gear, Recent(memory::Recent) }
    let m = view.m;
    let mut rows = Vec::new();
    let mut goal = None;
    if let Some(step) = b.route.as_ref().or_else(|| tlguide::tracked(w)) {
        let title = if b.route.is_some() {
            b.saved.route.and_then(|(id,_)| entry(id)).map(|e| e.name.clone()).unwrap_or_else(||step.number.clone())
        } else {
            tlguide::mission_name(w,step)
        };
        let name = if title.is_empty() { &step.number } else { &title };
        let progress = if step.step > 0 && step.steps > 1 {
            format!("   ·   Step {} of {}",step.step,step.steps)
        } else { String::new() };
        goal = Some((format!("{name}{progress}"),tlguide::objective(w,step)));
        if step.zone != 0 {
            let target = view.names.get(step.zone as usize).cloned().unwrap_or_default();
            if (step.zone == w.pos_zone && step.at.is_some()) || tlmap::exit_toward(w,step.zone).is_some() {
                rows.push(("Show route","icons/map",target,Link::Route(Action::Resume)));
            } else if let Some(region) = view.gu.and_then(|g|pages(g.map_regions(),step.zone).into_iter().next()) {
                rows.push(("Preview destination","icons/map",target,Link::Route(Action::Preview(region,None))));
            }
        }
    }
    if let Some((id,_)) = b.saved.route
        && let Some(e) = entry(id)
        && (b.saved.tab >= 2 || b.saved.selected[b.saved.tab] != Some(id))
    {
        rows.push(("Open guide","icons/quest",e.name.clone(),Link::Guide(id)));
    }
    if b.saved.visited || b.saved.tab != 0 || b.saved.selected[0].is_some() {
        let i = b.saved.tab;
        let detail = match i {
            0|1 => b.saved.selected[i].and_then(entry).map(|e|e.name.clone()).unwrap_or_else(||["Missions","Quests"][i].into()),
            2 => "World Atlas".into(),
            _ => format!("Journey · {}",adventure::TOPICS[b.topic.min(9)]),
        };
        if i < 2 && b.saved.selected[i].is_some_and(|id| b.tracks(id)) {
            rows.push(("Open guide","icons/quest_log","View steps and requirements".into(),Link::Chapter(i)));
        } else {
            rows.push(("Last chapter","icons/quest_log",detail,Link::Chapter(i)));
        }
    }
    if let Some((name,progress))=super::super::roe::first_active_summary(w) {
        rows.push(("Records of Eminence","icons/quest_log",format!("{name}  ·  {progress}"),Link::Route(Action::Records)));
    }
    let plan = &b.saved.plan;
    if !plan.batches.is_empty() {
        rows.push(("Shopping list","icons/items",format!("Saved recipes · {}",plan.batches.len()),Link::Basket));
    }
    if !plan.wish.is_empty() {
        rows.push(("Loadout","icons/equipment",format!("Wish list · {}",plan.wish.len()),Link::Gear));
    }
    if rows.is_empty() || (!b.saved.visited && b.saved.route.is_none() && rows.len() == 1) {
        rows.push(("Start here","icons/abilities","Explore your next steps in Journey".into(),Link::Chapter(3)));
    }
    if let Some((id,name,status))=b.pinned(){
        rows.push(("Tracked NM","icons/map",format!("{name} · {status}"),Link::Route(Action::Monster(id))));
    }
    let saved_at=rows.len();
    for &id in &b.saved.marks {
        if let Some(e)=entry(id){rows.push(("Bookmark","icons/quest",e.name.clone(),Link::Guide(id)));}
    }
    let recent_at=rows.len();
    for r in &b.saved.memory.recent {
        if let Some((label,icon,title))=r.title(view){rows.push((label,icon,title,Link::Recent(r.clone())));}
    }
    b.home_row=b.home_row.saturating_add_signed(b.move_by).min(rows.len()-1);
    let mut pick=None;
    egui::ScrollArea::vertical().id_salt("journal_home").max_height(height).auto_shrink([false,true]).show(ui,|ui|{
        ui.add_space(8.);
        ui.colored_label(m.theme.color("focus"),format!("{}   ·   {}",w.name,view.names.get(w.pos_zone as usize).map_or("",String::as_str)));
        if let Some((title,text))=goal {
            ui.add_space(5.);
            ui.label(RichText::new(title).family(super::menu_family()).size(m.theme.title*1.4).color(m.theme.color("gold")));
            ui.label(text);
        }
        ui.add_space(6.);
        ui.separator();
        memory::preferences(ui,b);
        for (i,(label,icon,detail,link)) in rows.into_iter().enumerate() {
            if i==saved_at && i<recent_at {ui.strong("Bookmarks");}
            if i==recent_at {ui.strong("Recently viewed");}
            let on = i == b.home_row;
            let row = home_row(ui,m,label,icon,&detail,on);
            if on && b.move_by != 0 { row.scroll_to_me(None); }
            if row.clicked() || (on && b.confirm) { pick = Some(link); }
        }
    });
    match pick {
        Some(Link::Recent(r))=>{b.visit_recent(r.clone(),view,act);b.note(r);b.from_home=true;}
        Some(Link::Route(a)) => *act=Some(a),
        Some(Link::Guide(id)) => {
            if let Some(e) = entry(id) { adventure::visit(b,e); }
        }
        Some(Link::Chapter(i)) => b.tab(i),
        Some(Link::Basket) => { b.tab(3); b.topic=2; b.planning.basket=true; }
        Some(Link::Gear) => {
            b.tab(3); b.topic=8; b.planning.outfit=false;
            b.planning.only_owned=false; b.planning.wishlist=true;
        }
        None => {}
    }
    if !b.home { b.from_home = true; }
}

pub(super) fn draw(p: &mut Panels, w: &mut World) {
    if std::mem::take(&mut w.tlmap.book.reopen_artisan)
        && w.tlmap.book.from_artisan.take()==Some(w.pos_zone) && w.timeless && w.in_scene()
        && !w.tlmap.book.open && w.lua.takes("/artisan") {
        w.lua.type_line("//artisan recipes");
    }
    if w.tlmap.book.records_return && w.quests.is_none() && w.missions.is_none() {
        w.tlmap.book.records_return=false;
        w.tlmap.book.open=w.timeless && w.in_scene();
    }
    if let Some((zone,until,seen))=w.tlmap.book.legacy_return {
        if !w.timeless || !w.in_scene() || w.pos_zone!=zone || w.tlmap.book.open {
            w.tlmap.book.legacy_return=None;
        } else if w.lua.guide_tool_open() {
            w.tlmap.book.legacy_return=Some((zone,until,true));
        } else if seen || std::time::Instant::now()>=until {
            w.tlmap.book.legacy_return=None;
            w.tlmap.book.open=true;
        }
    }
    if let Some((zone, until, seen)) = w.tlmap.book.recipe_return {
        if w.tlmap.book.open || !w.timeless || !w.in_scene() || w.pos_zone != zone {
            w.tlmap.book.recipe_return = None;
        } else if w.lua.journey_recipe_open() {
            w.tlmap.book.recipe_return = Some((zone, until, true));
        } else if seen || std::time::Instant::now() >= until {
            w.tlmap.book.recipe_return = None;
            if !w.lua.guide_tool_open() {
                w.tlmap.book.open = true;
            }
        }
    }
    if !w.timeless || !w.in_scene() || !w.tlmap.book.open {
        return;
    }
    let _ = super::super::missions::logs(w);
    let mut names = std::mem::take(&mut w.tlmap.book.zone_names);
    if names.is_empty() {
        names = (0..=252).map(|z| tlmap::zone_name(p, w, z)).collect();
    }
    let view = View { gu: p.gu, m: p.m, names };
    let mut b = std::mem::take(&mut w.tlmap.book);
    let old = b.saved.clone();
    let mut act = None;
    let rect = p.ctx.content_rect();
    let width = (rect.width() - 48.).clamp(420., 920.);
    let height = (rect.height() - 225.).clamp(145., 495.);
    p.panel_closable(PANEL, Some(Title { icon: None, text: "Journal", note: None, name: false }), width, |ui| {
        if let Some(page) = header(ui, view.m, Page::Chapter(b.saved_tab())) {
            match page {
                Page::Chapter(i) => b.tab(i),
                other => act = Some(Action::Page(other)),
            }
        }
        let section=if b.home {0} else {match (b.saved.tab,b.topic){(3,2)=>5,(3,8)=>6,(t,_)=>t+1}};
        let height=height-memory::banner(ui,&b,section);
        if b.home {
            home(ui, &view, w, &mut b, &mut act, height);
        } else if b.saved.tab == 3 {
            adventure::draw(ui, &view, w, &mut b, &mut act, height);
        } else {
            ui.horizontal_wrapped(|ui| {
                let placeholder = if b.saved.tab == 2 {
                    "Find a zone or region"
                } else {
                    "Find a title, NPC, zone, item, reward or mission number"
                };
                let line = if b.typing {
                    format!("{}▏", b.query)
                } else if b.query.is_empty() {
                    placeholder.to_owned()
                } else {
                    b.query.clone()
                };
                let search = ui.add_sized([width * 0.56, 31.], egui::Button::new(line).selected(b.typing).truncate());
                if search.clicked() {
                    b.typing = true;
                    b.replace_query = false;
                } else if ui.input(|i| i.pointer.any_pressed()) && !search.hovered() {
                    b.typing = false;
                    b.replace_query = false;
                }
                if ui.button("Clear").clicked() {
                    b.query.clear();
                    b.typing = true;
                    b.changed();
                }
                if b.saved.route.is_some() && ui.button("Stop tracking").clicked() {
                    b.stop()
                }
            });

            if b.saved.tab == 2 {
                atlas(ui, &view, w, &mut b, &mut act, height)
            } else {
                browse(ui, &view, w, &mut b, &mut act, height)
            }
        }
        ui.separator();
        if !b.home {
            b.capture();
            b.saved.visited = true;
            b.saved.journey_topic = b.topic;
        }
        if b.home {
            if w.padx.used {
                let n = super::super::timeless::padx::names(w);
                let (yes,no) = if w.pad_cfg.swap {(n.b,n.a)} else {(n.a,n.b)};
                ui.weak(format!("↑ ↓ Choose    {yes} Open    {no} Back    {}/{} Tabs",n.lb,n.rb));
            } else {
                ui.weak("↑ ↓ Choose    Enter Open    ← → Tabs    Esc Back");
            }
        } else if b.price_open() {
            ui.weak("Price in gil    Up to 9 digits    Enter Save    Esc Cancel");
        } else if w.padx.used && b.saved.tab<2 {
            let n=super::super::timeless::padx::names(w);
            let (yes,no)=if w.pad_cfg.swap {(n.b,n.a)}else{(n.a,n.b)};
            ui.weak(format!("{yes} Select   {no} Back   {} Actions   {} Bookmark   {}/{} Tabs   {}/{} Filters   {} Find   R stick Scroll",n.x,n.y,n.lb,n.rb,n.lt,n.rt,n.view));
        } else if b.saved.tab == 3 && w.padx.used {
            let n=super::super::timeless::padx::names(w);
            let (yes,no)=if w.pad_cfg.swap {(n.b,n.a)}else{(n.a,n.b)};
            if w.padx.journey_tools {
                ui.weak(format!("D-pad · Move between controls    {yes} Select    {no} Return to list    {}/{} Chapters",n.lb,n.rb));
            } else {
                let find = if matches!(b.topic,2|8) { format!("   {} Find",n.view) } else { String::new() };
                ui.weak(format!("{}/{} Chapters   ← → Topics   ↑ ↓ Choose   {} Controls{find}   {yes} Open   {no} Back",n.lb,n.rb,n.x));
            }
        } else if b.saved.tab == 3 {
            ui.weak("← → / LB/RB Tabs    ↑ ↓ Topics    PgUp/Dn or trigger + ↑ ↓ Pick    Enter Open    Esc Back");
        } else if b.saved.tab==2 && w.padx.used {
            let n=super::super::timeless::padx::names(w);
            let (yes,no)=if w.pad_cfg.swap {(n.b,n.a)}else{(n.a,n.b)};
            ui.weak(format!("{}/{} Tabs   ↑ ↓ Zones   {}/{} Filters   {} Find   {yes} Open   {no} Back",n.lb,n.rb,n.lt,n.rt,n.view));
        } else if b.saved.tab==2 {
            ui.weak("LB/RB Tabs    ↑ ↓ Zones    PgUp/Dn Filters    Enter Map or approach    Ctrl+Enter Favorite    Ctrl+F Find");
        } else {
            ui.weak("← → / LB/RB Tabs    ↑ ↓ Browse    PgUp/Dn Filters    Enter Preview    Ctrl+Enter Track    Ctrl+F Find    Esc Back");
        }
        b.follow=false;b.pick=0;b.move_by = 0;
        b.confirm = false;
        if b.error {
            ui.colored_label(view.m.theme.color("hp"), "Could not save Journal preferences.");
        }
    });
    if p.m.take_closed(PANEL) {
        let editing=b.price_open();
        b.cancel_price();
        let back=p.m.back_target.borrow().as_deref()==Some(PANEL);
        b.open=back && (editing || b.typing || b.go_back());
        b.typing=false;
        if !back {b.history.clear();b.from_artisan=None;b.reopen_artisan=false;}
    }
    if let Some(a) = act {
        b.open = false;
        b.typing = false;
        b.return_to_book = true;
        b.cancel_price();
        b.preview_pin = None;
        match a {
            Action::Dispatch(cmd) => {
                b.open = true;
                b.return_to_book = false;
                super::super::textcmd::run(w, &cmd, super::super::textcmd::Mode::Internal);
            }
            Action::Withdraw(item,count) => {
                b.return_to_book=false;
                b.recipe_return=Some((w.pos_zone,std::time::Instant::now()+std::time::Duration::from_secs(3),false));
                w.lua.type_line(&format!("//journeywithdraw {item}:{count}"));
            }
            Action::Monster(id) => {
                b.return_to_book=false;
                b.open=true;
                if w.lua.takes("/nmatlas"){
                    b.open=false;
                    b.live.atlas_return=Some((std::time::Instant::now(),false));
                    w.lua.type_line(&format!("//nmatlas {id}"));
                }
            }
            Action::Recipe(id) => {
                b.note(memory::Recent::Recipe(id));
                b.return_to_book = false;
                b.recipe_return = Some((w.pos_zone, std::time::Instant::now()+std::time::Duration::from_secs(3), false));
                w.lua.type_line(&format!("//journeyrecipe {id}"));
            }
            Action::Page(page) => {
                b.open = true;
                b.zone_names = view.names;
                b.save();
                w.tlmap.book = b;
                open_page(w, page);
                return;
            }
            Action::Preview(r, l) => {
                let z = r.zone as u16;
                b.note(memory::Recent::Map(z));
                b.saved.recent.retain(|i| *i != z);
                b.saved.recent.insert(0, z);
                b.saved.recent.truncate(10);
                b.preview_pin = l.and_then(|l| l.at.map(|[x, y]| (z, x, y, l.npc.clone())));
                tlmap::open_full(w);
                let o = Overlay::new(z, Some(r), w.index.clone());
                if let Some(f) = w.tlmap.full.as_mut() {
                    f.peek = Some((z, o));
                    f.zoom = 0.5;
                    f.centre = None;
                    f.guided = false;
                }
            }
            Action::Records => {
                b.return_to_book=false;
                b.records_return=true;
                super::super::quests::open(w);
                w.journal_roe = Some(0);
            }
            Action::Resume => {
                w.mguide_on = true;
                w.tlmap.book.route = b.route.clone();
                tlmap::open_mission(w);
            }
            Action::Nation(log) => {
                b.stop();
                b.saved.memory.hidden[0]=false;
                w.mguide_on = true;
                w.mguide.tracked = Some(log);
                w.mguide_save = true;
                tlmap::open_mission(w);
            }
            Action::Guide(id, n) if id & (planning::SHOP | expedition::DEST) != 0 => {
                b.saved.memory.hidden[0]=false;
                b.saved.route = Some((id, n));
                b.route =
                    if id & expedition::DEST != 0 {expedition::step(id,n)} else { planning::shop_step(id, n) };
                w.mguide_on = true;
                w.tlmap.book.route = b.route.clone();
                tlmap::open_mission(w);
            }
            Action::Guide(id, n) => {
                if let Some(e) = entry(id) {
                    b.saved.memory.hidden[0]=false;
                    b.saved.memory.remember(memory::Recent::Guide(id));
                    w.mguide_on = true;
                    if e.live(w).is_some() {
                        w.mguide.tracked = Some(e.log);
                        w.mguide_save = true;
                        b.saved.route = None;
                        b.route = None;
                    } else {
                        b.saved.route = Some((id, n));
                        b.route = destination(e, if n == 0 { e.suggested(w) } else { n })
                    }
                    w.tlmap.book.route = b.route.clone();
                    tlmap::open_mission(w);
                }
            }
            Action::Map => {
                tlmap::open_full(w);
                if let Some(f) = w.tlmap.full.as_mut() {
                    f.peek = None;
                    f.centre = None;
                    f.guided = false
                }
            }
        }
    }
    if !b.home {
        let t=b.saved.tab;
        if t<2 && old.selected[t].is_some() && old.selected[t]!=b.saved.selected[t] && let Some(id)=b.saved.selected[t]{b.saved.memory.remember(memory::Recent::Guide(id));}
        if old.plan.recipe!=b.saved.plan.recipe && let Some(id)=b.saved.plan.recipe{b.saved.memory.remember(memory::Recent::Recipe(id));}
        if old.memory.gear!=b.planning.compare && let Some(id)=b.planning.compare{b.saved.memory.remember(memory::Recent::Gear(id));}
    }
    if old!=b.saved { b.live.dirty=Some(std::time::Instant::now()); }
    if !b.open || b.live.dirty.is_some_and(|t|t.elapsed().as_millis()>350) {
        b.live.dirty=None;
        b.save()
    }
    if p.gu.is_some() {
        b.zone_names = view.names;
    }
    w.tlmap.book = b;
}
pub(super) fn pins(w: &World, z: u16) -> Vec<(f32, f32, String)> {
    let b = &w.tlmap.book;
    let mut pins = Vec::new();
    if let Some((zone, x, y, ref title)) = b.preview_pin
        && zone == z
    {
        pins.push((x, y, title.clone()))
    }
    for &id in &b.saved.marks {
        if let Some(e) = entry(id)
            && e.target(w).zone == z
            && (if e.mission() { b.saved.show_missions } else { b.saved.show_quests })
            && let Some([x, y]) = e.target(w).at
            && !pins.iter().any(|(a, c, _)| *a == x && *c == y)
        {
            pins.push((x, y, e.name.clone()))
        }
    }
    pins
}
impl Book {
    pub(in crate::client) fn current_topic(&self)->usize { self.topic }
    pub(in crate::client) fn controller_find(&mut self) -> bool {
        if !self.open || self.home || self.context.is_some() || self.price_open()
            || (self.saved.tab==3 && !matches!(self.topic,2|8)) {return false;}
        self.typing=true;
        self.replace_query=true;
        true
    }

    pub(in crate::client) fn in_journey(&self) -> bool {
        self.open && !self.home && self.saved.tab == 3 && !self.typing && !self.price_open()
    }
    pub(super) fn saved_tab(&self) -> usize {
        if self.home { HOME } else { self.saved.tab }
    }
    pub(super) fn values(&self) -> (bool, bool) {
        (self.saved.show_missions, self.saved.show_quests)
    }
    pub(super) fn layers(&mut self, v: (bool, bool)) {
        if self.values() == v {
            return;
        }
        (self.saved.show_missions, self.saved.show_quests) = v;
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_captures_input_and_replaces_at_character_boundaries() {
        let mut b = Book::default();
        b.open = true;
        assert!(!b.events(&[egui::Event::Text("ignored".into())]));
        b.typing = true;
        assert!(b.events(&[egui::Event::Text("Elder".into()), egui::Event::Text(" Memories".into())]));
        assert_eq!(b.query, "Elder Memories");
        b.replace_query = true;
        assert!(b.events(&[egui::Event::Paste("Bastok\n1-1".into())]));
        assert_eq!(b.query, "Bastok1-1");
        b.events(&[egui::Event::Text("é".repeat(200))]);
        assert_eq!(b.query.chars().count(), 100);
    }
    #[test]
    fn back_restores_parent_and_dismiss_cancels_nested_returns() {
        let mut b=Book::default();
        b.show(1);
        b.history.push((42,"Bastok".into(),2,120.));
        assert!(b.previous_quest());
        assert_eq!((b.saved.selected[1],b.query.as_str(),b.filter,b.saved.offset[1]),(Some(42),"Bastok",2,120.));
        assert!(!b.previous_quest());
        b.show(3);
        b.topic=2;
        b.choice=11;
        b.query="zinc".to_owned();
        b.recipe_return=Some((103,std::time::Instant::now(),true));
        b.return_to_book=true;
        b.cancel_children();
        assert!(!b.has_child() && !b.return_to_book);
        assert_eq!((b.topic,b.choice,b.query.as_str()),(2,11,"zinc"));
    }
    #[test]
    fn verified_expanded_routes() {
        for e in &index().entries {
            for &n in &e.confirmed {assert!(destination(e,n).is_some(),"{} {}",e.name,n);}
            assert!(!e.alternatives || e.turn_in==0);
        }
        assert!(prereq(0,113).unwrap().confirmed.contains(&22));
        assert_eq!(prereq(4,24).unwrap().confirmed,vec![3,4]);
        assert_eq!(prereq(2,80).unwrap().inventory_hint(|_|2),0);
        assert_eq!(prereq(2,80).unwrap().inventory_hint(|_|3),3);
    }
    #[test]
    fn home_preserves_chapter_and_returns_after_drilldown() {
        let mut b = Book::default();
        b.saved = serde_json::from_str(r#"{"tab":1,"route":[65536,0],"selected":[null,65536]}"#).unwrap();
        b.show(HOME);
        assert_eq!(b.saved_tab(), HOME);
        assert_eq!(b.saved.tab, 1);
        b.tab(1);
        b.from_home = true;
        assert!(b.go_back());
        assert!(b.home);
        assert!(!b.go_back());
        assert_eq!(b.saved.selected[1], Some(65536));
        assert!(b.tracks(65536));
        b.show(3);
        assert!(!b.home);
        assert!(!b.go_back());
    }

    #[test]
    fn navigation_wraps_tabs_without_changing_tracking() {
        let mut b = Book::default();
        b.saved.route = Some((42, 3));
        assert!(b.navigate(egui::Key::ArrowLeft));
        assert_eq!(b.saved.tab, 3);
        assert!(b.navigate(egui::Key::ArrowRight));
        assert_eq!(b.saved.tab, 0);
        assert!(b.navigate(egui::Key::ArrowDown));
        assert_eq!(b.move_by, 1);
        assert!(b.tracks(42));
        assert!(!b.navigate(egui::Key::W));
    }
    #[test]
    #[ignore = "requires local zone data"]
    fn objective_ground_pages() {
        let dir = crate::config::Config::load().ffxi_dir();
        let ix = crate::dat::DatIndex::open(&dir).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&dir)).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let regs = crate::client::map::regions(&dll);
        for (area, id, y) in [(2, 4, -1.25), (4, 81, -34.), (5, 164, -1.648), (6, 26, -6.), (6, 98, -6.)] {
            let e = prereq(area, id).unwrap();
            let z = e.place.zone;
            let g = crate::client::ground::Ground::build(
                &crate::dat::zone::load_scene(&keys, &ix.read(crate::dat::zone::file_id(z.into())).unwrap()).unwrap(),
            );
            let [x, n] = e.place.at.unwrap();
            let key = g.map_key(glam::Vec3::new(x, y, n));
            let map = Region::find_key(&regs, z, key);
            println!("{} ground key {} page {:?}", e.name, key, map.map(|m| m.file_id()));
            assert!(map.is_some());
            assert_eq!(objective_key(z, x, n), Some(key as i8));
        }
    }
    #[test]
    #[ignore = "requires installed game data and a local export of server positions"]
    fn sweep_ground() {
        use std::io::Write;
        let path = std::path::PathBuf::from(std::env::var("TL_SWEEP").unwrap());
        let dir = crate::config::Config::load().ffxi_dir();
        let ix = crate::dat::DatIndex::open(&dir).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&dir)).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let regs = crate::client::map::regions(&dll);
        let mut out = std::fs::File::create(path.join("floors.tsv")).unwrap();
        let mut ground = None;
        let mut prev = 0;
        for line in std::fs::read_to_string(path.join("positions.tsv")).unwrap().lines() {
            let v: Vec<_> = line.split('\t').collect();
            let zone = v[0].parse::<u16>().unwrap();
            if zone != prev {
                prev = zone;
                ground = ix
                    .read(crate::dat::zone::file_id(zone.into()))
                    .ok()
                    .and_then(|d| crate::dat::zone::load_scene(&keys, &d).ok())
                    .map(|scene| crate::client::ground::Ground::build(&scene));
            }
            let Some(g) = ground.as_ref() else { continue };
            let [x, y, z] = [1, 2, 3].map(|i| v[i].parse::<f32>().unwrap());
            let key = g.map_key(glam::Vec3::new(x, y, z));
            let page = Region::find_key(&regs, zone, key)
                .filter(|p| p.ki != 0 && Region::grid_at(std::slice::from_ref(p), zone, x, z).is_some());
            let dy = g.snap(x, z, y).map(|h| (h - y).abs()).unwrap_or(999.);
            writeln!(out, "{line}\t{key}\t{}\t{dy:.2}\t{}", page.is_some(), pages(&regs, zone).len()).unwrap();
        }
    }
    #[test]
    fn collection_order_and_random_contacts() {
        for id in [129, 130] {
            let e = prereq(3, id).unwrap();
            assert_eq!(e.set_keys.len(), 3);
            for mask in 0u8..8 {
                let step = e.collection(|key| mask & (1 << e.set_keys.iter().position(|k| *k == key).unwrap()) != 0);
                assert_eq!(step, 2 + mask.trailing_ones() as usize);
                assert!(destination(e, step).is_some());
            }
        }
        let e = prereq(3, 131).unwrap();
        assert_eq!(e.collection(|k| k != e.set_keys[2]), 0);
        assert_eq!(e.collection(|_| true), 3);
    }
    #[test]
    fn inventory_cues_respect_quantities_and_later_items() {
        let river=prereq(0,1).unwrap();
        assert_eq!(river.inventory_hint(|i| u32::from(i==602)),2);
        assert_eq!(river.inventory_hint(|i| u32::from(i==603 || i==602)),3);
        assert_eq!(river.inventory_hint(|_|0),0);
        let crawler=prereq(2,39).unwrap();
        assert_eq!(crawler.inventory_hint(|_|2),0);
        for item in [816,1156] {
            assert_eq!(crawler.inventory_hint(|i| if item==i {3} else {0}),2);
        }
        for e in &index().entries {
            for (item,needed,to) in &e.pack_steps {
                assert!(*item>0 && *needed>0 && destination(e,*to).is_some());
            }
        }
    }
    #[test]
    fn verified_signals_and_sheets() {
        let e = prereq(1, 11).unwrap();
        assert_eq!((e.after_accept, e.turn_in), (2, 3));
        assert_eq!(prereq(1, 54).unwrap().job.as_ref().unwrap().1, "WAR");
        assert_eq!(prereq(1, 54).unwrap().level, 40);
        assert_eq!(prereq(1, 6).unwrap().proofs[0].1, 2);
        for e in &index().entries {
            for n in [e.after_accept, e.turn_in].into_iter().chain(e.proofs.iter().map(|r| r.1)).filter(|&n| n != 0) {
                assert!(destination(e, n).is_some(), "{}", e.name);
            }
        }
        assert!(approaches(242).contains(&239));
        for z in [
            1, 3, 6, 8, 10, 13, 14, 17, 19, 21, 23, 31, 36, 37, 38, 46, 47, 57, 58, 59, 60, 64, 67, 77, 78, 139, 144,
            146, 163, 165, 168, 170, 179, 180, 181, 201, 202, 203, 206, 207, 209, 211, 220, 221, 223, 224, 225, 226,
            227, 228, 242,
        ] {
            assert!(!approaches(z).is_empty(), "{z}");
        }
    }
    #[test]
    fn journey_paths_and_shortcuts() {
        let mut b = Book::default();
        b.show(3);
        assert!(b.navigate(egui::Key::PageDown));
        assert_eq!(b.pick, 1);
        assert!(b.navigate(egui::Key::ArrowRight));
        assert_eq!(b.saved.tab, 0);
        assert!(index().recipes.iter().all(|(skill, _, _, items, _)| (49..=56).contains(skill) && !items.is_empty()));
    }
    #[test]
    fn requirements_and_pages() {
        let e = prereq(1, 10).unwrap();
        assert_eq!(e.fame, "Bastok fame level 2");
        assert_eq!(e.items, ["1 × Dangruf Stone"]);
        let bard = prereq(3, 20).unwrap();
        assert_eq!(destination(bard, 1).unwrap().zone, 103);
        assert_eq!(destination(prereq(4, 24).unwrap(), 4).unwrap().text, "Trade one Crab Apron to Isacio.");
        let first = Region { zone: 172, key: 0, num: 0, flags: 0, scale: 1, ki: -1, file: 1, ox: 0, oy: 0 };
        let second = Region { file: 2, ..first };
        let none = Region { ki: 0, file: 3, ..first };
        let regions = [first, first, none, second];
        assert_eq!(pages(&regions, 172).len(), 2);
        assert!(pages(&regions, 234).is_empty());
    }
    #[test]
    fn catalogue_has_unique_keys_and_era_maps() {
        let db = index();
        let keys: BTreeSet<_> = db.entries.iter().map(Entry::key).collect();
        assert_eq!(keys.len(), db.entries.len());
        assert_eq!(db.entries.iter().map(|e| e.steps.len()).sum::<usize>(), 566);
        assert!(!db.entries.iter().any(|e| e.mission() && e.id == mguide::NONE));
        assert!(db.zones.contains(&103) && db.zones.contains(&248) && !db.zones.contains(&256));
        for e in &db.entries {
            assert!(e.place.zone == 0 || db.zones.contains(&e.place.zone));
            assert!(!e.name.trim().is_empty());
            for l in &e.steps {
                assert!(!l.text.is_empty());
                assert!(l.zone == 0 || db.zones.contains(&l.zone));
            }
        }
    }
    #[test]
    fn reviewed_starts_and_controller_tabs() {
        let entries = &index().entries;
        let quests: Vec<_> = entries.iter().filter(|e| !e.mission()).collect();
        assert!(quests.iter().all(|e| !e.place.npc.is_empty()));
        assert_eq!(quests.iter().filter(|e| e.place.at.is_none()).count(), 4);
        for id in 100..=102 {
            let home = prereq(4, id).unwrap();
            assert_eq!(home.place.zone, 0);
            assert_eq!(home.guide.len(), 2);
        }
        let mut b = Book::default();
        let tab = |shift| egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers { shift, ..Default::default() },
        };
        assert!(b.events(&[tab(true)]));
        assert_eq!(b.saved.tab, 3);
        assert!(b.events(&[tab(false)]));
        assert_eq!(b.saved.tab, 0);
    }
    #[test]
    fn atlas_separates_special_areas() {
        for z in [139, 77, 37, 185, 66, 170, 181, 43] {
            assert_eq!(group(z), SPECIAL);
        }
        assert_eq!(group(107), "Gustaberg");
        assert_eq!(group(235), "Bastok");
        assert_eq!(group(103), "Zulkheim");
        assert_eq!(group(224), "Ships & airships");
    }
    #[test]
    fn saved_route_survives_map_return() {
        let e = index().entries.iter().find(|e| e.name == "Elder Memories").unwrap();
        let start = destination(e, 0).unwrap();
        assert_eq!((e.level, e.items.len(), start.zone, start.log), (18, 3, 248, 251));
        assert!(start.at.is_some() && start.text.contains("Isacio"));
        let mut b = Book::default();
        b.show(1);
        b.saved.selected[1] = Some(e.key());
        b.saved.marks.insert(e.key());
        b.saved.route = Some((e.key(), 0));
        b.open = false;
        b.return_to_book = true;
        b.back();
        assert!(b.open && b.saved.selected[1] == Some(e.key()));
        b.saved.route = Some((e.key(), 3));
        assert!(b.tracks(e.key()) && !b.tracks(1));
        let restored: Saved = serde_json::from_slice(&serde_json::to_vec(&b.saved).unwrap()).unwrap();
        assert!(restored == b.saved);
    }
    #[test]
    fn bastok_guard_and_mission_steps_are_distinct() {
        let e = entry((1 << 24) | (1 << 16)).unwrap();
        assert_eq!(e.place.npc, "Rashid");
        assert_eq!(destination(e, 0).unwrap().zone, 234);
        assert_eq!(destination(e, 1).unwrap().zone, 172);
        assert!(destination(e, e.steps.len() + 1).is_none());
    }
}

#[test]
fn market_cap_removal_and_old_character_save(){
    let mut s:Saved=serde_json::from_str("{}").unwrap();
    for i in 1..=22{toggle_saved(&mut s.auction_items,i);}
    assert_eq!(s.auction_items.len(),20);
    toggle_saved(&mut s.auction_items,2);
    toggle_saved(&mut s.auction_items,22);
    assert_eq!(s.auction_items[0],22);
    assert!(!s.auction_items.contains(&2));
    s.catches.insert(4401,4);
    s.best_session=4;
    toggle_saved(&mut s.auction_queries,"Bronze".to_owned());
    let loaded:Saved=serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
    assert!(loaded==s);
}
