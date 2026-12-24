//! Read-only planning. Prices are estimates. A saved purchase never equips, buys or sells.
use crate::client::padnav::{PadClick,Panel::Details};
use super::super::master::bag_name;
use super::adventure::{CRAFTS, JOBS, Recipe};
use super::*;
use std::collections::{BTreeMap, HashMap};

pub(super) const SHOP: u32 = 1 << 28;
const HUNT: u32 = 1 << 26;
const SLOTS: [&str; 16] = [
    "Main",
    "Sub",
    "Range",
    "Ammo",
    "Head",
    "Body",
    "Hands",
    "Legs",
    "Feet",
    "Neck",
    "Waist",
    "Left ear",
    "Right ear",
    "Left ring",
    "Right ring",
    "Back",
];
#[derive(Deserialize)]
struct Gear {
    id: u16,
    name: String,
    level: u8,
    jobs: u32,
    slot: u16,
    locks: u16,
    race: u8,
    skill: u8,
    dmg: i32,
    delay: i32,
    defense: i32,
    stats: String,
}
#[derive(Deserialize)]
struct Shop(u16, String, [f32; 2], u32, u8);
#[derive(Deserialize)]
struct Sources {
    shops: Vec<Shop>,
    drops: Vec<(u16, String, bool, Option<[f32; 2]>, u8)>,
    crafts: Vec<(u32, bool)>,
    quests: Vec<u32>,
    market: bool,
    sell: u32,
}
#[derive(Deserialize)]
struct Catalog {
    gear: Vec<Gear>,
    sources: HashMap<u16, Sources>,
    yields: HashMap<u32, (u16, u32)>,
}
fn catalog() -> &'static Catalog {
    static DATA: OnceLock<Catalog> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/timeless/journey_catalogue.json"))
            .expect("validated Journey data")
    })
}
#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Plan {
    pub(super) wish: BTreeSet<u16>,
    nearby: bool,
    preferred: BTreeMap<u16,(u16,String)>,
    pub(super) seen_level: BTreeMap<u8,u8>,
    projects: BTreeMap<u8, (BTreeMap<u32,u16>,bool)>,
    outfits: BTreeMap<usize, [u16; 16]>,
    pub(super) batches: BTreeMap<u32, u16>,
    reuse_outputs: bool,
    targets: [u16; 9],
    quotes: BTreeMap<u16, u32>,
    sales: BTreeMap<u16, u32>,
    batch: u16,
    pub(super) recipe: Option<u32>,
    slot: usize,
}
#[derive(Default)]
pub(super) struct Session {
    pub(super) job: usize,
    pub(super) level: u8,
    pub(super) only_owned: bool,
    pub(super) ingredient: bool,
    ready_only: bool,
    hops: HashMap<u16,usize>,
    goal: u32,
    pub(super) wishlist: bool,
    pub(super) outfit: bool,
    pub(super) basket: bool,
    pub(super) reveal: bool,
    pub(super) compare: Option<u16>,
    pub(super) material: Option<u16>,
    editing: Option<Quote>,
}

struct Quote {
    id: u16,
    sale: bool,
    digits: String,
}

impl Book {
    pub(super) fn price_input(&mut self, events: &[egui::Event]) -> bool {
        if !self.open || self.saved.tab != 3 || self.topic != 2 {
            self.planning.editing = None;
            return false;
        }
        let Some(edit) = self.planning.editing.as_mut() else {return false};
        for e in events {
            use egui::{Event, Key};
            match e {
                Event::Text(s) | Event::Paste(s) => {
                    let digits = s.trim().replace(',', "");
                    if !digits.is_empty() && digits.bytes().all(|x| x.is_ascii_digit())
                        && digits.len()+edit.digits.len()<=9 {
                        edit.digits.push_str(&digits);
                    }
                }
                Event::Key{key: Key::Backspace, pressed:true,..} => {edit.digits.pop();}
                Event::Key{key: Key::Delete, pressed:true,..} => edit.digits.clear(),
                Event::Key{key: Key::A, pressed:true, modifiers,..} if modifiers.ctrl||modifiers.command => edit.digits.clear(),
                Event::Key{key: Key::Enter, pressed:true,..} => {
                    if let Ok(amount)=edit.digits.parse::<u32>() {
                        let plan=&mut self.saved.plan;
                        let prices=if edit.sale { &mut plan.sales } else { &mut plan.quotes };
                        prices.insert(edit.id,amount);
                        self.save();
                    }
                    self.planning.editing=None;
                    return true;
                }
                Event::Key{key: Key::Escape, pressed:true,..} | Event::PointerButton{pressed:true,..} => {
                    self.planning.editing=None;
                    return true;
                }
                _=>{}
            }
        }
        true
    }
    pub(in crate::client) fn price_open(&self)->bool { self.planning.editing.is_some() }
    pub(super) fn cancel_price(&mut self) { self.planning.editing=None; }
}
fn eligible(g: &Gear, job: usize, level: u8, slot: usize, race: u8) -> bool {
    (1..=18).contains(&job)
        && g.jobs & (1 << (job - 1)) != 0
        && g.level <= level
        && slot < 16
        && g.slot & (1 << slot) != 0
        && (g.race == 0 || ((1..=8).contains(&race) && g.race & (1 << (race - 1)) != 0))
}
fn stat_changes(left:&str,right:&str)->Vec<String>{
    let mut values=BTreeMap::new();
    for (stats,sign) in [(left,-1),(right,1)] {
        for piece in stats.split(" · ") {
            if let Some((name,amount))=piece.rsplit_once(' ')
                && name!="DEF" && let Ok(n)=amount.parse::<i32>() {
                *values.entry(name.to_owned()).or_insert(0)+=sign*n;
            }
        }
    }
    values.into_iter().filter(|(_,n)|*n!=0).map(|(s,n)|format!("{s} {n:+}")).collect()
}
pub(in crate::client::modern) fn equipment_compare(ui:&mut Ui,old:u16,new:u16){
    if old==new {return;}
    let find=|id|catalog().gear.iter().find(|g|g.id==id);
    let (Some(left),Some(right))=(find(old),find(new)) else{return;};
    ui.separator();
    ui.columns(2,|cols|{
        for (col,role,g) in [(0,"Equipped",left),(1,"Selected",right)]{
            cols[col].strong(format!("{role} · {}",g.name));
            cols[col].label(summary(g));
        }
    });
    let mut delta=vec![];
    if left.defense!=right.defense{delta.push(format!("DEF {:+}",right.defense-left.defense));}
    if left.skill==right.skill && left.dmg>0 && right.dmg>0 {
        delta.push(format!("DMG {:+} · Delay {:+}",right.dmg-left.dmg,right.delay-left.delay));
    }
    delta.extend(stat_changes(&left.stats,&right.stats));
    if !delta.is_empty(){ui.label(delta.join(" · "));}
    ui.weak("Base items only. Set effects, augments and other slots can change totals.");
}
fn summary(g: &Gear) -> String {
    let mut parts = vec![];
    if g.dmg > 0 {
        parts.push(format!("DMG {} · Delay {}", g.dmg, g.delay));
    }
    if !g.stats.is_empty() {
        parts.push(g.stats.clone());
    }
    if g.locks != 0 {
        parts.push(format!(
            "Also occupies {}",
            SLOTS
                .iter()
                .enumerate()
                .filter_map(|(i, n)| (g.locks & (1 << i) != 0).then_some(*n))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if parts.is_empty() {
        parts.push("See item details for special effects".into());
    }
    parts.join(" · ")
}
fn bag_counts(w: &World, id: u16) -> BTreeMap<u8, u32> {
    let mut result = BTreeMap::new();
    for (&(bag, i), &(item, count)) in &w.inv.slots {
        if bag <= 16 && bag != 3 && i != 0 && item == id {
            *result.entry(bag).or_insert(0) += count;
        }
    }
    if let Some(&qty) = w.artisan_counts.get(&id)
        && qty > 0
    {
        result.insert(200, qty);
    }
    result
}
fn bags(counts: &BTreeMap<u8, u32>) -> String {
    counts.iter().map(|(&b, n)| format!("{} ×{n}", bag_name(b))).collect::<Vec<_>>().join(", ")
}
fn condition(rank: u8) -> &'static str {
    match rank {
        1 => " · citizens, nation in first",
        2 => " · nation in top two",
        4 => " · guild maximum, stock varies",
        5 => " · maximum, player-supplied stock",
        _ => "",
    }
}
pub(super) fn shop_step(id: u32, n: usize) -> Option<Step> {
    let item = id as u16;
    let sources = catalog().sources.get(&item)?;
    let name = catalog()
        .gear
        .iter()
        .find(|g| g.id == item)
        .map(|g| g.name.as_str())
        .or_else(|| index().recipes.iter().flat_map(|r| r.3.iter()).find(|m| m.0 == item).map(|m| m.2.as_str()))?;
    if id & HUNT != 0 {
        let (zone, mob, nm, pin, _) = sources.drops.get(n)?;
        let [x, z] = (*pin)?;
        return Some(Step {
            log: 253,
            zone: *zone,
            at: Some((x, z)),
            number: "Hunting".into(),
            text: format!("Search this area for {mob}{} · Possible drop: {name}", if *nm { " (NM)" } else { "" }),
            ..Default::default()
        });
    }
    let Shop(zone, npc, [x, z], _, rank) = sources.shops.get(n)?;
    Some(Step {
        log: 253,
        zone: *zone,
        at: Some((*x, *z)),
        number: "Shopping".into(),
        text: format!("{npc} · {name}{}", condition(*rank)),
        ..Default::default()
    })
}
fn source(ui: &mut Ui, p: &View, w: &World, b: &mut Book, act: &mut Option<Action>, id: u16) {
    use super::super::super::tool_button::{Icon, button};
    let Some(src) = catalog().sources.get(&id) else { return };
    if src.market {
        ui.weak("Auction House · Check listings for current prices.");
    }
    for &qid in &src.quests {
        if let Some(q) = entry(qid)
            && ui.button(format!("Quest · {}  ›", q.name)).pad_click(Details)
        {
            adventure::visit(b, q);
        }
    }
    if let Some(&(rid, hq)) = src.crafts.iter().min_by_key(|(id, hq)| (*hq, !catalog().yields.contains_key(id), *id)) {
        ui.horizontal_wrapped(|ui| {
            if index().recipes.iter().any(|r| r.4 == rid) && ui.button("Plan this recipe").pad_click(Details) {
                b.saved.plan.recipe = Some(rid);
                b.planning.reveal = true;
                b.craft = 0;
                b.planning.basket = false;
                b.topic = 2;
                b.query.clear();
                b.planning.material = None;
            }
            if w.lua.takes("/journeyrecipe")
                && button(ui, Some(p.m), Icon::Artisan, "Artisan · Recipe", "", None).pad_click(Details)
            {
                *act = Some(Action::Recipe(rid));
            }
            if hq {
                ui.weak("High-quality result only");
            }
        });
    }
    if !src.shops.is_empty() {
        ui.weak("Shop prices are estimates. Fame and stock can change them.");
        let mut list: Vec<_> = src.shops.iter().enumerate().collect();
        list.sort_by_key(|(_, s)| (s.0 != w.pos_zone, s.4 == 1 || s.4 == 2, s.3));
        for (n, Shop(z, name, _, price, rank)) in list {
            if !matches!(*rank,1|2) {
                let mut chosen=b.saved.plan.preferred.get(&id).is_some_and(|(zone,npc)|zone==z && npc==name);
                if ui.checkbox(&mut chosen, format!("Prefer {name} for this item")).on_hover_text("Use this vendor on your shopping route, even when another shop is closer.").changed() {
                    if chosen {b.saved.plan.preferred.insert(id,(*z,name.clone()));}
                    else {b.saved.plan.preferred.remove(&id);}
                }
            }
            if ui.button(format!("Track {name} · {} · {price} gil{}", place_name(p, w, *z), condition(*rank))).pad_click(Details)
            {
                *act = Some(Action::Guide(SHOP | id as u32, n));
            }
        }
    }
    if !src.drops.is_empty() {
        ui.label("Possible drops · Pins mark search areas, not live monsters.");
        let mut list: Vec<_> = src.drops.iter().enumerate().collect();
        list.sort_by_key(|(_, d)| (d.0 != w.pos_zone, d.2, d.3.is_none(), d.4, d.0));
        let mut draw = |ui: &mut Ui, n: usize| {
            let (zone, mob, nm, pin, _) = &src.drops[n];
            let title = format!("{}{} · {}", mob, if *nm { " (NM)" } else { "" }, place_name(p, w, *zone));
            if pin.is_some() {
                if ui.button(format!("Track area · {title}")).pad_click(Details) {
                    *act = Some(Action::Guide(SHOP | HUNT | id as u32, n));
                }
            } else if let Some(r) = p.gu.and_then(|g| pages(g.map_regions(), *zone).into_iter().next()) {
                if ui.button(format!("Zone map · {title}")).pad_click(Details) {
                    *act = Some(Action::Preview(r, None));
                }
            } else {
                ui.label(title);
            }
        };
        for &(n, _) in list.iter().take(4) {
            draw(ui, n);
        }
        if list.len() > 4 {
            ui.collapsing(format!("{} more sources", list.len() - 4), |ui| {
                for &(n, _) in list.iter().skip(4) {
                    draw(ui, n);
                }
            });
        }
    }
}
fn search(ui: &mut Ui, b: &mut Book, hint: &str) {
    let line = if b.typing {
        format!("{}▏", b.query)
    } else if b.query.is_empty() {
        hint.to_string()
    } else {
        b.query.clone()
    };
    ui.horizontal_wrapped(|ui| {
        let hit = ui.add_sized(
            [ui.available_width().min(290.) - 54., 28.],
            egui::Button::new(line).selected(b.typing).truncate(),
        );
        if hit.clicked() {
            b.typing = true;
            b.replace_query = false;
        } else if ui.input(|i| i.pointer.any_pressed()) && !hit.hovered() {
            b.typing = false;
            b.replace_query = false;
        }
        if ui.button("Clear").pad_click(Details) {
            b.query.clear();
            b.typing = false;
        }
    });
}
fn pick(ui: &mut Ui, b: &mut Book, label: String, chosen: bool) -> bool {
    let n = b.choice_count;
    b.choice_count += 1;
    let hot = b.choice == n;
    let row = ui.selectable_label(chosen, if hot { format!("▸ {label}") } else { label });
    if hot && b.pick != 0 {
        row.scroll_to_me(Some(egui::Align::Center));
    }
    row.pad_click(Details) || hot && b.confirm
}
fn outfit_conflicts(db: &Catalog, outfit: &[u16; 16], target: usize, g: &Gear) -> Vec<usize> {
    outfit
        .iter()
        .enumerate()
        .filter_map(|(i, &id)| {
            if id == 0 || i == target {
                return None;
            }
            let blocks =
                g.locks & (1 << i) != 0 || db.gear.iter().any(|old| old.id == id && old.locks & (1 << target) != 0);
            blocks.then_some(i)
        })
        .collect()
}

fn outfit_page(ui: &mut Ui, p: &View, w: &World, b: &mut Book, job: usize, level: u8, height: f32) {
    let db = catalog();
    let outfit = b.saved.plan.outfits.get(&job).copied().unwrap_or_default();
    let mut sources = None;
    let mut reserved = BTreeMap::<u16, u32>::new();
    let mut ready = 0;
    let mut need = 0;
    let mut locked = 0;
    let mut rows = vec![];
    for (slot, &id) in outfit.iter().enumerate() {
        let Some(item) = db.gear.iter().find(|g| g.id == id) else { continue };
        let available = bag_counts(w, id).values().sum::<u32>();
        let count = reserved.entry(id).or_default();
        *count += 1;
        let text = if !eligible(item, job, level, slot, w.my_race) {
            locked += 1;
            "Check level"
        } else if *count <= available {
            ready += 1;
            "Owned"
        } else {
            need += 1;
            "Find"
        };
        rows.push((slot, item, text));
    }
    ui.horizontal_wrapped(|ui| {
        label(ui, &format!("{} outfit", JOBS[job]), p.m.theme.color("focus"));
        ui.label(format!("{ready} owned · {need} missing · {locked} locked"));
        if ui.button("Browse gear").pad_click(Details) {
            b.planning.outfit = false;
        }
    });
    ui.weak("One plan per job. Select a piece to check its sources. No equipment is changed.");
    if rows.is_empty() {
        ui.label("Choose a slot and select Add to outfit on a piece you want.");
    }
    egui::ScrollArea::vertical().id_salt(("outfit", job)).max_height(height).show(ui, |ui| {
        for (slot, item, status) in rows {
            ui.push_id(slot, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if pick(ui, b, format!("{} · {} · Lv. {}", SLOTS[slot], item.name, item.level), false) {
                        sources = Some((slot, item.id));
                    }
                    label(ui, status, p.m.theme.color(if status == "Owned" { "focus" } else { "tp" }));
                    if ui.small_button("Remove").pad_click(Details) {
                        b.saved.plan.outfits.entry(job).or_default()[slot] = 0;
                    }
                });
                ui.weak(summary(item));
            });
        }
    });
    if let Some((slot, id)) = sources {
        b.saved.plan.slot = slot;
        b.planning.compare = Some(id);
        b.planning.outfit = false;
        b.planning.only_owned = false;
        b.planning.wishlist = false;
        b.query.clear();
        b.choice = 0;
        if let Some(item) = db.gear.iter().find(|g| g.id == id && g.level > level) {
            b.planning.level = item.level;
        }
    }
}

pub(super) fn loadout(ui: &mut Ui, p: &View, w: &World, b: &mut Book, act: &mut Option<Action>, height: f32) {
    let db = catalog();
    let (job, lv) = w.stats.as_ref().map_or((0, 0), |s| s.main);
    let selected = if b.planning.job == 0 { (job as usize).min(18) } else { b.planning.job.min(18) };
    let level = if b.planning.level == 0 { lv } else { b.planning.level }.clamp(1, 75);
    let slot = b.saved.plan.slot.min(15);
    let current = w.inv.equip[slot].and_then(|key| w.inv.slots.get(&key)).map(|r| r.0);
    let equipped = db.gear.iter().find(|g| Some(g.id) == current);
    let accent = p.m.theme.color("focus");
    ui.horizontal_wrapped(|ui| {
        label(ui, "Adventurer’s Loadout", accent);
        egui::ComboBox::from_id_salt("planjob")
            .width(64.)
            .selected_text(JOBS.get(selected).copied().unwrap_or("Job"))
            .show_ui(ui, |ui| {
                for (i, name) in JOBS.iter().enumerate().skip(1) {
                    ui.selectable_value(&mut b.planning.job, i, *name);
                }
            });
        ui.label("Lv.");
        let mut v = level;
        if ui.add(egui::Slider::new(&mut v, 1..=75)).changed() {
            b.planning.level = v;
        }
        if ui.button("My job & level").pad_click(Details) {
            b.planning.job = 0;
            b.planning.level = 0;
        }
        if selected != 0 && ui.selectable_label(b.planning.outfit, "Outfit").pad_click(Details) {
            b.planning.outfit = !b.planning.outfit;
            b.planning.reveal = !b.planning.outfit;
            b.choice = 0;
            b.typing = false;
        }
        if !b.planning.outfit {
            let resp=ui.checkbox(&mut b.planning.only_owned, "Owned");
            if resp.pad_click(Details) {
                if !resp.clicked() { b.planning.only_owned=!b.planning.only_owned; }
                b.choice = 0;
            }
            let resp=ui.checkbox(&mut b.planning.wishlist, "Wish list");
            if resp.pad_click(Details) {
                if !resp.clicked() { b.planning.wishlist=!b.planning.wishlist; }
                b.choice = 0;
            }
        }
    });
    if b.planning.outfit && selected != 0 {
        outfit_page(ui, p, w, b, selected, level, height);
        if !b.planning.outfit {
            b.planning.reveal = true;
        }
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.weak("Slot");
        let mut next=slot;
        if ui.button("◀").on_hover_text("Previous slot").pad_click(Details){next=(slot+15)%16;}
        egui::ComboBox::from_id_salt("loadout slot").selected_text(SLOTS[slot]).width(135.).show_ui(ui,|ui|{
            for (i,name) in SLOTS.iter().enumerate(){
                if i>0 && i%4==0 {ui.separator();}
                ui.selectable_value(&mut next,i,*name);
            }
        });
        if ui.button("▶").on_hover_text("Next slot").pad_click(Details){next=(slot+1)%16;}
        if slot!=next {
            b.saved.plan.slot=next;
            b.choice=0;
            b.query.clear();
            b.planning.wishlist=false;
            b.planning.compare=None;
        }
    });
    search(ui, b, "Find gear or a stat · Ctrl+F");
    let owned: BTreeSet<_> = w
        .inv
        .slots
        .iter()
        .filter_map(|(&(bag, n), &(i, c))| (n != 0 && bag != 3 && bag <= 16 && c > 0).then_some(i))
        .collect();
    let q = key(&b.query);
    let mut list: Vec<_> = db
        .gear
        .iter()
        .filter(|g| {
            (if b.planning.wishlist {
                b.saved.plan.wish.contains(&g.id)
            } else {
                eligible(g, selected, level, slot, w.my_race)
            }) && (!b.planning.only_owned || owned.contains(&g.id))
                && (q.is_empty() || key(&g.name).contains(&q) || key(&g.stats).contains(&q))
        })
        .collect();
    list.sort_by_key(|g| (!owned.contains(&g.id), std::cmp::Reverse(g.level), std::cmp::Reverse(g.defense), g.id));
    let upgrade = if !b.planning.wishlist
        && let Some(old) = equipped
    {
        list.iter()
            .filter(|g| {
                g.id != old.id
                    && g.locks == old.locks
                    && (g.defense > old.defense
                        || (g.skill > 0 && g.skill == old.skill && g.dmg > old.dmg && g.delay <= old.delay))
            })
            .max_by_key(|g| (owned.contains(&g.id), g.defense, g.dmg))
            .map(|g| g.id)
    } else {
        None
    };
    b.choice = b.choice.min(list.len().saturating_sub(1));
    let chosen = b
        .planning
        .compare
        .filter(|id| list.iter().any(|g| g.id == *id))
        .or(upgrade)
        .or_else(|| list.first().map(|g| g.id));
    if b.planning.reveal {
        b.choice = list.iter().position(|g| Some(g.id) == chosen).unwrap_or(0);
        b.pick = 1;
        b.planning.reveal = false;
    }
    ui.columns(2, |cols| {
        cols[0].weak(format!("{} {} · Owned first, then level", list.len(), if list.len()==1 {"choice"} else {"choices"}));
        egui::ScrollArea::vertical().id_salt(("gear", slot, selected)).max_height(height).show(&mut cols[0], |ui| {
            if list.is_empty() {
                ui.label(if b.planning.wishlist {
                    "Save a piece with Add to wish list. Clear filters to see more."
                } else {
                    "Try a different level or slot, or clear filters."
                });
            }
            for g in list {
                let tag = if Some(g.id) == upgrade {
                    if owned.contains(&g.id) { " · Owned upgrade" } else { " · Compare" }
                } else if Some(g.id) == current {
                    " · Worn"
                } else if owned.contains(&g.id) {
                    " · Owned"
                } else if b.saved.plan.wish.contains(&g.id) {
                    " · Saved"
                } else {
                    ""
                };
                if pick(ui, b, format!("Lv. {}   {}{tag}", g.level, g.name), chosen == Some(g.id)) {
                    b.planning.compare = Some(g.id);
                    b.choice = b.choice_count.saturating_sub(1);
                }
            }
        });
        if let Some(g) = db.gear.iter().find(|g| Some(g.id) == chosen) {
            egui::ScrollArea::vertical().id_salt(("piece", g.id)).max_height(height).show(&mut cols[1], |ui| {
                if !super::super::items::catalog_card(ui,p.m,p.gu,w,g.id) {
                    label(ui, &format!("{} · Lv. {}", g.name, g.level), accent);
                    ui.label(summary(g));
                    ui.weak(JOBS.iter().enumerate().skip(1).filter_map(|(i,n)|(g.jobs & (1 << (i-1)) != 0).then_some(*n)).collect::<Vec<_>>().join(" "));
                }
                if upgrade == Some(g.id) {ui.weak("Higher base defense or weapon damage.");}
                if b.planning.wishlist {
                    ui.weak("Wish list spans all jobs, slots and levels.");
                } else if let Some(old) = equipped {
                    ui.label(format!("Wearing {} · {}", old.name, summary(old)));
                    if old.id != g.id {
                        if g.defense != old.defense {
                            ui.label(format!("DEF {:+}", g.defense - old.defense));
                        }
                        if g.skill == old.skill && g.dmg > 0 && old.dmg > 0 {
                            ui.label(format!("DMG {:+} · Delay {:+}", g.dmg - old.dmg, g.delay - old.delay));
                        }
                    }
                } else {
                    ui.weak(if current.is_none() { "Slot empty" } else { "Worn piece outside this guide" });
                }
                let counts = bag_counts(w, g.id);
                if !counts.is_empty() {
                    ui.label(bags(&counts));
                }
                if ui
                    .button(if b.saved.plan.wish.contains(&g.id) {
                        "Remove from wish list"
                    } else {
                        "Add to wish list"
                    })
                    .pad_click(Details)
                {
                    toggle(&mut b.saved.plan.wish, g.id);
                }
                if !b.planning.wishlist && selected != 0 {
                    let outfit = b.saved.plan.outfits.get(&selected).copied().unwrap_or_default();
                    let conflicts = outfit_conflicts(db, &outfit, slot, g);
                    if outfit[slot] == g.id {
                        if ui.button("Remove from outfit").pad_click(Details) {
                            b.saved.plan.outfits.entry(selected).or_default()[slot] = 0;
                        }
                    } else if conflicts.is_empty() {
                        let title = if outfit[slot] == 0 {
                            "Add to outfit".into()
                        } else {
                            format!("Replace {} in outfit", SLOTS[slot])
                        };
                        if ui.button(title).pad_click(Details) {
                            b.saved.plan.outfits.entry(selected).or_default()[slot] = g.id;
                        }
                    } else {
                        ui.weak(format!(
                            "In Outfit, remove {} first.",
                            conflicts.iter().map(|&s| SLOTS[s]).collect::<Vec<_>>().join(", ")
                        ));
                    }
                }
                ui.weak("Base stats only. Check special effects and off-hand requirements before changing gear.");
                ui.separator();
                source(ui, p, w, b, act, g.id);
            });
        }
    });
}

impl Sources {
    fn offer(&self) -> Option<(usize, &Shop)> {
        self.shops.iter().enumerate().find(|(_, s)| !matches!(s.4, 1 | 2))
    }
    fn buy_estimate(&self) -> u32 {
        // Don't budget around a conquest rank or nationality we can't verify.
        self.offer().map_or(0, |(_, s)| s.3)
    }
}
pub(super) fn material_sources(id:u16, zone:impl Fn(u16)->String)->Vec<String> {
    let Some(s)=catalog().sources.get(&id) else {return vec![]};
    let mut lines=Vec::new();
    for Shop(z,n,_,price,rank) in s.shops.iter().take(3){
        lines.push(format!("{} · {n} · ~{price} gil{}",zone(*z),condition(*rank)));
    }
    for (z,mob,_,_,_) in s.drops.iter().take(2) {
        lines.push(format!("Drop · {mob} · {}",zone(*z)));
    }
    if s.market {lines.push("Auction House · check current listings".into());}
    lines
}
fn shopping_hops(start:u16)->HashMap<u16,usize>{
    let mut edges=HashMap::<u16,Vec<u16>>::new();
    for (a,_,b) in tlmap::zone_lines(){edges.entry(*a).or_default().push(*b);}
    let mut hops=HashMap::from([(start,0)]);
    let mut q=std::collections::VecDeque::from([start]);
    while let Some(zone)=q.pop_front(){
        let next=hops[&zone]+1;
        for &dest in edges.get(&zone).into_iter().flatten(){
            if let std::collections::hash_map::Entry::Vacant(e)=hops.entry(dest){
                e.insert(next);
                q.push_back(dest);
            }
        }
    }
    hops
}
fn nearest<'a>(src:&'a Sources,hops:&HashMap<u16,usize>)->Option<(usize,&'a Shop)>{
    src.shops.iter().enumerate().filter(|(_,s)|!matches!(s.4,1|2))
        .min_by_key(|(_,s)|(hops.get(&s.0).copied().unwrap_or(usize::MAX),s.3))
}
fn supplier(ui: &mut Ui, p: &View, w: &World, id: u16, act: &mut Option<Action>,offer:Option<(usize,&Shop)>) {
    let src = &catalog().sources[&id];
    if let Some((n, Shop(zone, name, _, gil, rank))) = offer {
        ui.horizontal_wrapped(|ui| {
            if ui.small_button(format!("Track {name}")).pad_click(Details) {
                *act = Some(Action::Guide(SHOP | id as u32, n));
            }
            ui.weak(format!("{} · {gil} gil each{}", place_name(p, w, *zone), condition(*rank)));
        });
    } else {
        ui.weak(if !src.shops.is_empty() { "Conquest stock only · select ingredient for vendors" }
            else if src.market { "No NPC quote · check the Auction House" }
            else { "No NPC quote · select ingredient for sources" });
    }
}
fn price(ui: &mut Ui, b: &mut Book, id: u16, default: u32, sale: bool) -> u32 {
    let quotes=if sale {&mut b.saved.plan.sales} else {&mut b.saved.plan.quotes};
    let mut amount = quotes.get(&id).copied().unwrap_or(default);
    ui.push_id(("quote", sale, id), |ui| {
        if let Some(e)=b.planning.editing.as_ref().filter(|e|e.id==id && e.sale==sale) {
            ui.label(egui::RichText::new(format!("{}▏", e.digits)).strong());
            return;
        }
        if amount == 0 {
            if ui.small_button("Set price").pad_click(Details) {
                b.typing=false;
                b.planning.editing=Some(Quote{id,sale,digits:String::new()});
            }
            if quotes.contains_key(&id) && ui.small_button("Reset").pad_click(Details) {
                quotes.remove(&id);
                amount=default;
            }
            return;
        }
        let r=ui.add(egui::DragValue::new(&mut amount).range(0..=999_999_999u32).speed(1))
            .on_hover_text("Drag to adjust or click to type a price. Enter saves, Esc cancels.");
        if r.clicked() {
            r.surrender_focus();
            b.typing=false;
            b.planning.editing=Some(Quote{id,sale,digits:String::new()});
        }
        if r.changed() {
            quotes.insert(id, amount);
        }
        if quotes.contains_key(&id) && ui.small_button("Reset").pad_click(Details) {
            quotes.remove(&id);
            amount = default;
        }
    });
    amount
}
fn skill(w: &World, idx: usize) -> Option<u16> {
    w.skill_base
        .as_ref()
        .and_then(|values| values.get(idx))
        .filter(|v| **v != u16::MAX)
        .map(|value| (value >> 5) & 1023)
}
fn itinerary<'a>(options: &[&'a Recipe], mut lv: u16, target: u16) -> Vec<&'a Recipe> {
    let mut paths = vec![];
    while lv < target {
        let Some(r) = options
            .iter()
            .filter(|r| r.1 > lv && r.1 <= lv + 5)
            .max_by_key(|r| (r.1, std::cmp::Reverse(r.3.len()), std::cmp::Reverse(r.4)))
        else {
            break;
        };
        lv = r.1;
        paths.push(*r);
    }
    paths
}
fn shopping_needs(plan: &Plan, recipes: &[Recipe]) -> BTreeMap<u16, (String, u32)> {
    let mut totals = BTreeMap::new();
    for r in recipes {
        if let Some(&batch) = plan.batches.get(&r.4) {
            for (id, n, name) in &r.3 {
                let row = totals.entry(*id).or_insert_with(|| (name.clone(), 0u32));
                row.1 = row.1.saturating_add(n.saturating_mul(batch.min(99) as u32));
            }
        }
    }
    totals
}
/// Count planned outputs only once, and only when there is a safe crafting order.
/// Reversible recipes (or recycling an item into itself) must never fund their own inputs.
fn planned_stock(plan: &Plan, recipes: &[Recipe], yields: &HashMap<u32, (u16, u32)>) -> BTreeMap<u16, u32> {
    if !plan.reuse_outputs {
        return BTreeMap::new();
    }
    let mut pending: Vec<_> = recipes
        .iter()
        .filter_map(|r| {
            let count = *plan.batches.get(&r.4)?;
            let (id, qty) = *yields.get(&r.4)?;
            Some((r, id, qty.saturating_mul(count.min(99) as u32)))
        })
        .collect();
    let mut stock = BTreeMap::<u16, u32>::new();
    while !pending.is_empty() {
        let before = pending.len();
        let made: BTreeSet<_> = pending.iter().map(|(_, id, _)| *id).collect();
        pending.retain(|(r, id, qty)| {
            if r.3.iter().any(|(ingredient, _, _)| made.contains(ingredient)) {
                return true;
            }
            let n = stock.entry(*id).or_default();
            *n = n.saturating_add(*qty);
            false
        });
        if before == pending.len() {
            break;
        }
    }
    stock
}

fn basket(
    ui: &mut Ui,
    p: &View,
    w: &World,
    b: &mut Book,
    act: &mut Option<Action>,
    height: f32,
    onhand: &HashMap<u16, u32>,
) {
    let db = catalog();
    let accent = p.m.theme.color("focus");
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut b.saved.plan.nearby,"Nearby vendors").on_hover_text("Prefer fewer walking zone crossings over price. Stock and access can vary.");
        ui.checkbox(&mut b.saved.plan.reuse_outputs, "Use planned ingredients");
        ui.weak("Assumes normal yields. After crafting, remove finished batches and refresh storage.");
    });
    let stock = planned_stock(&b.saved.plan, &index().recipes, &db.yields);
    if b.planning.hops.get(&w.pos_zone)!=Some(&0){b.planning.hops=shopping_hops(w.pos_zone);}
    let mut vendors=HashMap::new();
    let mut rows = shopping_needs(&b.saved.plan, &index().recipes)
        .into_iter()
        .map(|(id, (name, n))| {
            let have = onhand.get(&id).copied().unwrap_or(0);
            let made = stock.get(&id).copied().unwrap_or_default().min(n.saturating_sub(have));
            let missing = n.saturating_sub(have).saturating_sub(made);
            let src=&db.sources[&id];
            let offer=b.saved.plan.preferred.get(&id).and_then(|(zone,npc)|src.shops.iter().enumerate()
                .find(|(_,s)|s.0==*zone && s.1==*npc && !matches!(s.4,1|2)))
                .or_else(|| if b.saved.plan.nearby {nearest(src,&b.planning.hops)} else {src.offer()});
            vendors.insert(id,offer);
            let default=offer.map_or(0,|(_,s)|s.3);
            let quote = b.saved.plan.quotes.get(&id).copied().unwrap_or(default);
            (id, name, n, have, missing, quote, made)
        })
        .collect::<Vec<_>>();
    let store=|id:u16| vendors[&id].map(|(_,s)|(s.0,s.1.as_str()));
    rows.sort_by_key(|r| (r.4 == 0, store(r.0).is_none(),store(r.0).and_then(|s|b.planning.hops.get(&s.0).copied()).unwrap_or(usize::MAX),store(r.0), r.1.clone()));
    let buy = rows.iter().map(|r| r.4 as u64 * r.5 as u64).sum::<u64>();
    let unknown = rows.iter().filter(|r| r.4 > 0 && r.5 == 0).count();
    let needed = rows.iter().filter(|r| r.4 > 0).count();
    ui.horizontal_wrapped(|ui| {
        label(ui, "Shopping list", accent);
        ui.label(if rows.is_empty() {
            "Save a batch on a recipe to combine ingredients.".to_string()
        } else if needed == 0 {
            if rows.iter().any(|r| r.6 > 0) {
                "Covered by planned crafts".to_string()
            } else {
                "Materials ready".to_string()
            }
        } else if unknown == 0 {
            format!("{needed} ingredients missing · About {buy} gil")
        } else {
            format!("{buy} gil known · {unknown} unpriced")
        });
        ui.menu_button("Projects",|ui|{
            ui.weak("Save batches and planned reuse. Prices stay shared.");
            for k in 1..=3u8 {
                ui.push_id(k,|ui|ui.horizontal(|ui|{
                    let plan=&mut b.saved.plan;
                    let stored=plan.projects.get(&k);
                    let count=stored.map_or(0, |(ids,_)|ids.len());
                    let summary=match count {
                        0 => "Empty".to_string(),
                        1 => "1 recipe".to_string(),
                        n => format!("{n} recipes"),
                    };
                    let caption=ui.label(format!("Project {k} · {summary}"));
                    if let Some((ids,_))=stored {
                        caption.on_hover_text(index().recipes.iter().filter(|r|ids.contains_key(&r.4))
                            .map(|r|r.2.as_str()).collect::<Vec<_>>().join("\n"));
                    }
                    if let Some((ids,reuse))=stored {
                        ui.menu_button("Load",|ui|{
                            if ui.button(format!("Replace current list with {summary}")).pad_click(Details){
                                plan.batches=ids.clone(); plan.reuse_outputs=*reuse;
                                b.planning.material=None; b.choice=0; ui.close();
                            }
                        });
                    }
                    if !plan.batches.is_empty(){
                        ui.menu_button("Save",|ui|{
                            if ui.button(format!("Save {} {} to project {k}",plan.batches.len(),if plan.batches.len()==1 {"recipe"} else {"recipes"})).pad_click(Details){
                                plan.projects.insert(k,(plan.batches.clone(),plan.reuse_outputs)); ui.close();
                            }
                        });
                    }
                }));
            }
        });
        if ui.button("Back to recipes").pad_click(Details) {
            b.planning.basket = false;
        }
    });
    if rows.is_empty() && b.saved.plan.batches.is_empty() {
        return;
    }
    ui.weak("Inventory + last Artisan count. Edit a batch to change the total.");
    ui.columns(2, |cols| {
        egui::ScrollArea::vertical().id_salt("batches").max_height(height).show(&mut cols[0], |ui| {
            let mut remove = None;
            for (&id, &count) in &b.saved.plan.batches {
                ui.push_id(id, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if let Some(r) = index().recipes.iter().find(|r| r.4 == id) {
                            if ui.button(format!("Edit · {} ×{count}", r.2)).pad_click(Details) {
                                b.saved.plan.recipe = Some(id);
                                b.saved.plan.batch = count.clamp(1, 99);
                                b.planning.ready_only=false;
                                b.craft = r.0 - 48;
                                b.planning.basket = false;
                                b.planning.material = None;
                                b.query.clear();
                                b.planning.reveal = true;
                            }
                        } else {
                            ui.weak("Recipe no longer listed");
                        }
                        if ui.small_button("Remove").pad_click(Details) {
                            remove = Some(id);
                        }
                    });
                });
            }
            if let Some(id) = remove {
                b.saved.plan.batches.remove(&id);
            }
        });
        b.choice = b.choice.min(rows.len().saturating_sub(1));
        egui::ScrollArea::vertical().id_salt("shopping").max_height(height).show(&mut cols[1], |ui| {
            let stops=rows.iter().filter(|r|r.4>0).filter_map(|r| store(r.0)).collect::<BTreeSet<_>>();
            if let Some((id,_,_,_,_,_,_))=rows.iter().find(|r|r.4>0 && store(r.0).is_some())
                && let Some((n,shop))=vendors[id] {
                ui.weak(format!("{} vendor {} · Local first",stops.len(),if stops.len()==1 {"stop"} else {"stops"}));
                if ui.button(format!("Track next · {}",shop.1)).pad_click(Details){*act=Some(Action::Guide(SHOP | *id as u32,n));}
            }
            ui.weak("Select a material for sources.");
            let mut last=None;
            for (id, name, n, have, missing, quote, made) in rows {
                let group=(missing==0,store(id));
                if last!=Some(group){
                    ui.separator();
                    if group.0 {label(ui,"Covered",accent);}
                    else if let Some((zone,npc))=group.1 {label(ui,&format!("{} · {npc}",place_name(p,w,zone)),accent);}
                    else {label(ui,"Other sources",accent);}
                    last=Some(group);
                }
                ui.push_id(id, |ui| {
                    if pick(ui, b, format!("{name} · {have}/{n}"), b.planning.material == Some(id)) {
                        b.planning.material = (b.planning.material != Some(id)).then_some(id);
                        b.choice = b.choice_count.saturating_sub(1);
                    }
                    if made > 0 {
                        label(ui, &format!("Make {made} first"), accent);
                    }
                    if missing > 0 {
                        let extra = if quote == 0 {
                            "No price".into()
                        } else {
                            format!("~{} gil", u64::from(missing) * u64::from(quote))
                        };
                        label(ui, &format!("Need {missing} · {extra}"), p.m.theme.color("tp"));
                    } else if made == 0 {
                        label(ui, "Ready", accent);
                    }
                    if missing > 0 { supplier(ui, p, w, id, act,vendors[&id]); }
                    if b.planning.material == Some(id) {
                        let stock = bag_counts(w, id);
                        if !stock.is_empty() {
                            ui.weak(bags(&stock));
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.weak("Buy each · gil");
                            price(ui, b, id, vendors[&id].map_or(0,|(_,s)|s.3), false);
                        });
                        source(ui, p, w, b, act, id);
                    }
                });
            }
        });
    });
}

pub(super) fn craft(ui: &mut Ui, p: &View, w: &World, b: &mut Book, act: &mut Option<Action>, height: f32) {
    use super::super::super::tool_button::{Icon, button};
    let accent = p.m.theme.color("focus");
    ui.horizontal_wrapped(|ui| {
        for (i, t) in CRAFTS.iter().enumerate() {
            if ui.selectable_label(b.craft == i, *t).pad_click(Details) {
                b.craft = i;
                b.planning.basket = false;
                b.saved.plan.recipe = None;
                b.planning.material = None;
                b.query.clear();
                b.choice = 0;
            }
        }
    });
    let db = catalog();
    ui.horizontal_wrapped(|ui| {
        if !b.planning.basket {
            search(ui, b, "Search · Ctrl+F");
            if ui.selectable_label(!b.planning.ingredient, "Makes").pad_click(Details) { b.planning.ingredient=false; }
            if ui.selectable_label(b.planning.ingredient, "Uses ingredient").pad_click(Details) { b.planning.ingredient=true; }
            if ui.selectable_label(b.planning.ready_only,"Materials ready").pad_click(Details) { b.planning.ready_only=!b.planning.ready_only; }
            if ui.button(format!("Shopping list ({})", b.saved.plan.batches.len())).pad_click(Details) {
                b.planning.basket = true;
                b.planning.material = None;
                b.choice = 0;
                b.typing = false;
            }
        }
    });
    let q = key(&b.query);
    let mut opts: Vec<_> = index()
        .recipes
        .iter()
        .filter(|r| {
            (b.craft == 0 || r.0 == b.craft + 48)
                && (q.is_empty()
                    || if b.planning.ingredient {
                        r.3.iter().any(|m| key(&m.2).contains(&q))
                    } else {
                        key(&r.2).contains(&q)
                    })
        })
        .collect();
    let mut onhand = HashMap::<u16, u32>::new();
    for (&(bag, i), &(item, qty)) in &w.inv.slots {
        if i != 0 && bag == 0 {
            *onhand.entry(item).or_default() += qty;
        }
    }
    for (&i, &qty) in &w.artisan_counts {
        *onhand.entry(i).or_default() += qty;
    }
    if b.planning.basket {
        basket(ui, p, w, b, act, height, &onhand);
        return;
    }
    if b.planning.ready_only {
        opts.retain(|r|r.3.iter().all(|(id,n,_)|onhand.get(id).copied().unwrap_or(0)>=*n));
    }
    opts.sort_by_cached_key(|r| {
        let lv = skill(w, r.0).unwrap_or_default();
        let missing = r.3.iter().filter(|m| m.1 > onhand.get(&m.0).copied().unwrap_or(0)).count();
        let near = r.1 > lv && r.1 <= lv + 5;
        let mut cost=0u64;
        let mut unknown=false;
        if near {
            for (id,n,_) in &r.3 {
                let need=n.saturating_sub(onhand.get(id).copied().unwrap_or(0));
                if need==0 {continue;}
                let price=b.saved.plan.quotes.get(id).copied().unwrap_or_else(||db.sources[id].buy_estimate());
                unknown |= price==0;
                cost+=u64::from(price)*u64::from(need);
            }
        }
        (!near,near && missing>0,unknown,cost,if near { missing } else { 0 }, r.1.abs_diff(lv), r.4)
    });

    if b.craft != 0
        && let Some(lv) = skill(w, b.craft + 48)
    {
        let target = &mut b.saved.plan.targets[b.craft];
        ui.horizontal_wrapped(|ui| {
            label(ui, &format!("Skill {lv}"), accent);
            if lv < 100 {
                if *target <= lv || *target > 100 {
                    *target = (lv + 10).min(100);
                }
                ui.label("Goal");
                ui.add(egui::Slider::new(target, lv + 1..=100));
                if q.is_empty() {
                    let route = itinerary(&opts, lv, *target);
                    ui.weak("Try");
                    for r in route.iter().take(3) {
                        if ui.button(format!("{} · {}", r.2, r.1)).pad_click(Details) {
                            b.saved.plan.recipe = Some(r.4);
                            b.planning.material = None;
                            b.planning.reveal = true;
                        }
                    }
                    if route.is_empty() {
                        ui.weak("No single-craft recipe within five levels.");
                    } else if route.len() > 3 {
                        ui.weak("More as you progress");
                    } else if route.last().unwrap().1 < *target {
                        ui.weak("Check Artisan for the next cap.");
                    }
                }
            } else {
                ui.weak("At the skill cap");
            }
        });
    } else if b.craft == 0 {
        ui.weak("Choose a craft to set a skill goal. Single-craft recipes within five levels appear first.");
    } else {
        ui.weak("Skill data pending. Browse recipes below.");
    }
    b.choice = b.choice.min(opts.len().saturating_sub(1));
    if b.planning.reveal {
        b.choice = opts.iter().position(|r| Some(r.4) == b.saved.plan.recipe).unwrap_or(0);
        b.pick = 1;
        b.planning.reveal = false;
    }
    let selected = b.saved.plan.recipe.and_then(|id| opts.iter().find(|r| r.4 == id)).or_else(|| opts.first()).copied();
    if opts.is_empty() {
        ui.label("No matching recipes. Clear search or choose another craft.");
        return;
    }
    ui.columns(2,|cols|{
  let row_h=cols[0].spacing().interact_size.y;
  let step=row_h+cols[0].spacing().item_spacing.y;
  let current=b.choice;
  b.choice_count=opts.len();
  if b.confirm{b.saved.plan.recipe=Some(opts[current].4);b.planning.material=None;}
  let mut area=egui::ScrollArea::vertical().id_salt(("synths",b.craft)).max_height(height);
  if b.pick!=0 || b.typing {area=area.vertical_scroll_offset((current as f32*step-height*0.45).max(0.));}
  area.show_rows(&mut cols[0],row_h,opts.len(),|ui,rows|{
    for n in rows{
     let r=opts[n];
     let text=format!("{}{} · {}{}",if current==n{"▸ "}else{""},r.1,r.2,if b.craft==0{format!(" · {}",CRAFTS[r.0-48])}else{String::new()});
     if ui.add_sized([ui.available_width(),row_h],egui::Button::new(&text).selected(selected.is_some_and(|s|s.4==r.4)).truncate()).on_hover_text(text).pad_click(Details){b.saved.plan.recipe=Some(r.4);b.planning.material=None;b.choice=n;}
    }
  });
  if let Some(r)=selected{
   egui::ScrollArea::vertical().id_salt(("formula",r.4)).max_height(height).show(&mut cols[1],|ui|{
    let (result,yield_n)=db.yields[&r.4];
    label(ui,&format!("{} · {} cap {}",r.2,CRAFTS[r.0-48],r.1),accent);
    ui.horizontal_wrapped(|ui|{
     ui.label("Attempts");
     if ui.small_button("−").pad_click(Details){b.saved.plan.batch=b.saved.plan.batch.saturating_sub(1);}
     b.saved.plan.batch=b.saved.plan.batch.clamp(1,99);
     ui.add(egui::DragValue::new(&mut b.saved.plan.batch).range(1..=99));
     if ui.small_button("+").pad_click(Details){b.saved.plan.batch=(b.saved.plan.batch+1).min(99);}
     if w.lua.takes("/journeyrecipe") && button(ui,Some(p.m),Icon::Artisan,"View in Artisan","",None).pad_click(Details){*act=Some(Action::Recipe(r.4));}
    });
    let yield_each=(yield_n as u32).max(1);
    ui.horizontal_wrapped(|ui|{
        ui.label("Output goal");
        b.planning.goal=b.planning.goal.clamp(1,99*yield_each);
        ui.add(egui::DragValue::new(&mut b.planning.goal).range(1..=99*yield_each));
        let count=b.planning.goal.div_ceil(yield_each);
        if ui.button(format!("Set attempts to {count}")).pad_click(Details){b.saved.plan.batch=count as _;}
    });
    let batch=b.saved.plan.batch as u32;
    ui.weak(format!("Normal yield · {} total before breaks or HQ",batch*yield_each));
    ui.horizontal_wrapped(|ui|{
      let save=match b.saved.plan.batches.get(&r.4){
        Some(&n) if n==b.saved.plan.batch => "View shopping list",
        Some(_) => "Update saved batch",
        None => "Add to shopping list",
      };
      if ui.button(save).pad_click(Details){
        b.saved.plan.batches.insert(r.4,b.saved.plan.batch);
        b.planning.basket=true;
        b.planning.material=None;
        b.choice=0;
        b.typing=false;
      }
    });
    if b.saved.plan.batches.get(&r.4).is_some_and(|&n| n!=b.saved.plan.batch) {
        ui.weak("Preview only. Select Update saved batch to change your list.");
    }
    ui.weak("Inventory + last Artisan count. Select a material for sources.");
    let mut total=0i64;let mut buy=0i64;let mut unknown=false;let mut gap=false;
    for (id,n,name) in &r.3{
     let count=onhand.get(id).copied().unwrap_or_default();
     let need=n*batch;
     let missing=need.saturating_sub(count);
     let counts=bag_counts(w,*id);
     let base=db.sources[id].buy_estimate();
     ui.horizontal_wrapped(|ui|{
      if ui.selectable_label(b.planning.material==Some(*id),format!("{name} · {count}/{need}")).pad_click(Details){
       b.planning.material=if b.planning.material==Some(*id){None}else{Some(*id)};
      }
      if missing>0{label(ui,&format!("Need {missing}"),p.m.theme.color("tp"));}else{label(ui,"Ready",accent);}
     });
     ui.horizontal_wrapped(|ui|{
      ui.weak(if b.saved.plan.quotes.contains_key(id){"My gil each"}else if base==0{"Unknown"}else if db.sources[id].offer().is_some_and(|(_,s)|s.4>=4){"Max gil each"}else{"Est. gil each"});
      let gil=price(ui,b,*id,base,false);
      total+=need as i64*gil as i64;buy+=missing as i64*gil as i64;
      unknown|=gil==0;gap|=gil==0&&missing>0;
     });
     if !counts.is_empty(){ui.weak(bags(&counts));}
     supplier(ui,p,w,*id,act,db.sources[id].offer());
     if b.planning.material==Some(*id){source(ui,p,w,b,act,*id);}
    }
    ui.separator();
    let qty=batch*yield_n;
    if gap{ui.label(format!("Shopping · {buy} gil estimated plus unpriced items"));}else{ui.label(format!("Estimated shopping · {buy} gil"));}
    let mut sale=0;
    ui.horizontal_wrapped(|ui|{
     ui.label("Sell each · gil");
     sale=price(ui,b,result,db.sources[&result].sell,true);
     ui.weak(format!("Normal yield ×{qty}"));
    });
    if !unknown && sale>0{
     label(ui,&format!("Material value {total} gil · Margin {:+} gil",i64::from(qty)*i64::from(sale)-total),accent);
    }else{ui.weak("Set missing prices to estimate margin.");}
    ui.weak("Click to type or drag to edit. Buy and sell prices are separate. Guild estimates use maximum prices. Stock can run out. Assumes normal successes, no fees or breaks. Skill gains vary.");
   });
  }
 });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zinc_uses_era_guild_not_modern_fixed_stock() {
        let zinc = &catalog().sources[&642];
        let (n, shop) = zinc.offer().unwrap();
        assert_eq!((shop.0,shop.1.as_str(),shop.3,shop.4), (48,"Bornahn",625,5));
        assert_eq!(shop_step(SHOP | 642, n).unwrap().at,Some((46.011,-42.713)));
        assert_eq!(catalog().sources[&4096].buy_estimate(),0);
    }
    #[test]
    fn typed_prices_are_separate_and_cancel_cleanly() {
        let mut b = Book::default();
        b.open = true;
        b.topic = 2;
        b.saved.tab = 3;
        let key = |key| egui::Event::Key {
            key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default()
        };
        // Keep the default empty save path for this in-memory test.
        for (sale, text) in [(true,"2,500"),(false,"170")] {
            b.planning.editing = Some(Quote { id: 650, sale, digits: String::new() });
            assert!(b.events(&[egui::Event::Paste(text.into()),key(egui::Key::Enter)]));
            assert!(!b.confirm && !b.price_open());
        }
        b.planning.editing = Some(Quote { id: 650, sale: true, digits: String::new() });
        assert!(b.events(&[egui::Event::Text("999".into()),key(egui::Key::Escape)]));
        assert!(b.open && !b.price_open());
        assert_eq!(b.saved.plan.sales[&650],2500);
        assert_eq!(b.saved.plan.quotes[&650],170);
    }
    #[test]
    fn era_catalogue() {
        let db = catalog();
        assert!(db.gear.len() > 4000);
        for g in &db.gear {
            assert!((1..=75).contains(&g.level) && g.jobs < 1 << 18);
            let s = &db.sources[&g.id];
            assert!(
                s.market || !s.quests.is_empty() || !s.drops.is_empty() || !s.shops.is_empty() || !s.crafts.is_empty()
            );
            for &(z, _, _, _, _) in &s.drops {
                assert!(index().zones.contains(&z));
            }
            for n in 0..s.shops.len() {
                let step = shop_step(SHOP | g.id as u32, n).unwrap();
                assert!(index().zones.contains(&step.zone));
            }
            for k in &s.quests {
                assert!(entry(*k).is_some());
            }
        }
        for r in &index().recipes {
            let (i, y) = db.yields[&r.4];
            assert!(y > 0 && db.sources.contains_key(&i));
            for m in &r.3 {
                assert!(db.sources.contains_key(&m.0));
            }
        }
        let sword = db.gear.iter().find(|g| g.id == 16535).unwrap();
        assert!(eligible(sword, 1, 1, 0, 1));
        assert!(!eligible(sword, 0, 1, 0, 1));
        assert!(!eligible(sword, 19, 1, 0, 1));
        assert!(!eligible(sword, 1, 1, 5, 1));
    }
    #[test]
    fn basket_counts_shared_material_once_and_updates_amount() {
        let recipes = vec![
            (49, 1, "A".into(), vec![(640, 1, "Ore".into())], 23),
            (51, 2, "B".into(), vec![(640, 3, "Ore".into())], 81),
        ];
        let mut plan = Plan::default();
        plan.batches.insert(23, 5);
        plan.batches.insert(81, 2);
        assert_eq!(shopping_needs(&plan, &recipes)[&640].1, 11);
        plan.batches.insert(23, 1);
        assert_eq!(shopping_needs(&plan, &recipes)[&640].1, 7);
        plan.batches.remove(&81);
        assert_eq!(shopping_needs(&plan, &recipes)[&640].1, 1);
    }
    #[test]
    fn planned_intermediates_do_not_count_cycles_or_unsaved_results() {
        let mut plan = Plan::default();
        let recipes = vec![
            (49, 1, "Ingot".into(), vec![(640, 3, "Ore".into())], 1),
            (49, 4, "Sheet".into(), vec![(650, 1, "Ingot".into())], 2),
            (49, 5, "Reverse".into(), vec![(660, 1, "Sheet".into())], 3),
        ];
        let yields = HashMap::from([(1, (650, 2)), (2, (660, 1)), (3, (650, 1))]);
        plan.batches = BTreeMap::from([(1, 3), (2, 8)]);
        assert!(planned_stock(&plan, &recipes, &yields).is_empty());
        plan.reuse_outputs = true;
        assert_eq!(planned_stock(&plan, &recipes, &yields), BTreeMap::from([(650, 6), (660, 8)]));
        plan.batches.insert(3, 3);
        assert_eq!(planned_stock(&plan, &recipes, &yields), BTreeMap::from([(650, 6)]));
    }
    #[test]
    fn mapped_hunts_are_real_areas() {
        let mut pins = 0;
        for (&id, src) in &catalog().sources {
            for (n, (zone, name, _, at, lv)) in src.drops.iter().enumerate() {
                assert!(!name.starts_with("Locus ") && !name.starts_with("Apex "));
                assert!(index().zones.contains(zone) && *lv <= 95);
                if let Some([x, z]) = *at {
                    let Some(pin) = shop_step(SHOP | HUNT | id as u32, n) else {
                        assert!(!catalog().gear.iter().any(|g| g.id == id));
                        assert!(!index().recipes.iter().any(|r| r.3.iter().any(|m| m.0 == id)));
                        continue;
                    };
                    assert_eq!(pin.at, Some((x, z)));
                    assert_eq!(pin.zone, *zone);
                    pins += 1;
                }
            }
        }
        assert!(pins > 3000);
    }
    #[test]
    fn goal_caps() {
        for c in 49..=56 {
            let all: Vec<_> = index().recipes.iter().filter(|r| r.0 == c).collect();
            for lv in 0..100 {
                let mut prev = lv;
                for r in itinerary(&all, lv, 100) {
                    assert!(r.1 > prev && r.1 <= prev + 5);
                    prev = r.1;
                }
            }
        }
    }
}

pub(super) fn gear_name(id:u16)->Option<String>{
    catalog().gear.iter().find(|g|g.id==id).map(|g|g.name.clone())
}
pub(super) fn revisit(b:&mut Book,id:u16){
    let Some(g)=catalog().gear.iter().find(|g|g.id==id) else{return};
    let p=&mut b.planning;
    p.compare=Some(id);
    p.only_owned=false;
    p.wishlist=false;
    p.outfit=false;
    p.reveal=true;
    if !(1..=18).contains(&p.job) || g.jobs & (1<<(p.job-1))==0 {p.job=(g.jobs.trailing_zeros() as usize+1).min(18);}
    p.level=p.level.max(g.level);
    if g.slot & (1<<b.saved.plan.slot.min(15))==0 {b.saved.plan.slot=(g.slot.trailing_zeros() as usize).min(15);}
}

#[test]
fn project_is_an_independent_snapshot(){
    let mut plan=Plan::default();
    plan.batches.insert(7,12);
    plan.projects.insert(1,(plan.batches.clone(),true));
    plan.batches.clear();
    plan.quotes.insert(1,15);
    let got:Plan=serde_json::from_slice(&serde_json::to_vec(&plan).unwrap()).unwrap();
    assert!(got.batches.is_empty());
    assert_eq!(got.projects[&1],(BTreeMap::from([(7,12)]),true));
    assert_eq!(got.quotes[&1],15);
}

#[test]
fn nearby_vendor_respects_conquest_and_gear_changes_account_for_removed_stats(){
    for item in &catalog().gear {
        for piece in item.stats.split(" · ").filter(|s|!s.is_empty()) {
            let (stat,value)=piece.rsplit_once(' ').unwrap();
            assert!(stat.chars().all(|c| c.is_ascii_alphabetic()||c==' '),"{piece}");
            assert!(value.parse::<i32>().is_ok());
        }
    }
    let copper=&catalog().sources[&640];
    let hops=HashMap::from([(232,0),(48,1),(236,2)]);
    let (_,merchant)=nearest(copper,&hops).unwrap();
    assert_eq!(merchant.0,48);
    assert_eq!(stat_changes("DEF +5 · STR +4 · HP +5","DEF +2 · STR +1 · MP +3"),["HP -5","MP +3","STR -3"]);
}

pub(super) fn newly_usable(plan:&mut Plan,job:u8,lv:u8,race:u8)->Option<String>{
    if !(1..=18).contains(&job) || !(1..=75).contains(&lv) || race==0 {return None}
    let level=plan.seen_level.entry(job).or_insert(lv);
    let old=*level;
    if lv<=old{return None}
    *level=lv;
    if plan.wish.is_empty(){return None}
    let mut newly=catalog().gear.iter().filter(|g|g.level>old && plan.wish.contains(&g.id)
        && (0..16).any(|slot|eligible(g,job as usize,lv,slot,race)));
    let first=newly.next()?;
    let rest=newly.count();
    Some(if rest==0 {format!("Wish list · You reached the level for {}.",first.name)}
        else {format!("Wish list · You reached the level for {} and {rest} more.",first.name)})
}
