//! An optional, replayable tour. Opening a page never changes a player setting.
use super::padnav::{PadClick, Panel::Guide};
use super::{
    World, textcmd,
    tool_button::{Icon, button},
};
use egui::{Color32, Key, RichText};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Tour {
    pub page: Option<usize>,
    pub pending: bool,
    pub resume: usize,
    pub topics: bool,
    standalone: bool,
    pub goal: Option<String>,
    just_opened: bool,
    selected: usize,
    visit: Option<Visit>,
    menu: Option<(u16,Instant,bool)>,
}

// Only a tool opened from a guide page gets a return path. A hidden guide must
// release keyboard, gamepad and pointer input to the tool (including Escape).
struct Visit {
    page: usize,
    resume_after: Instant,
}

impl Tour {
    pub(super) fn waiting_for_child(&self) -> bool { self.visit.is_some() || self.menu.is_some() }
    pub(super) fn cancel_return(&mut self) { self.visit=None; self.menu=None; }
    pub(super) fn from_menu(&mut self,zone:u16) {
        self.menu=Some((zone,Instant::now()+Duration::from_secs(2),false));
    }
    fn resume_menu(&mut self,zone:u16,busy:bool,now:Instant)->bool {
        let Some((origin,deadline,seen))=self.menu else{return false};
        if zone!=origin {self.menu=None;}
        else if busy {self.menu=Some((origin,now+Duration::from_millis(100),true));}
        else if now>=deadline { self.menu=None;return seen; }
        false
    }
    pub(super) fn visit(&mut self, page: usize, now: Instant) {
        self.page = None;
        self.visit = Some(Visit { page, resume_after: now + Duration::from_millis(200) });
    }

    fn resume_visit(&mut self, busy: bool, now: Instant) {
        let Some(visit) = self.visit.as_mut() else { return };
        if busy {
            // A menu can hand off to a second tool on the next frame.
            visit.resume_after = now + Duration::from_millis(90);
        } else if now >= visit.resume_after {
            self.page = Some(visit.page);
            self.visit = None;
            self.just_opened = true;
        }
    }
}
/// Handle this before forwarding input to the game so one Escape closes only
/// the Almanac. A search field, chat or a confirmation gets first refusal.
pub(super) fn almanac_back(w: &mut World, ctx: &egui::Context) {
    if w.timeless
        && w.angler.guide.open
        && !w.angler.guide.typing
        && !w.typing && !w.report.open
        && w.menu.is_none() && w.confirm.is_none() && w.prompt.is_none()
        && w.settings.is_none() && w.config.is_none() && w.event.is_none()
        && !w.ko_open && !w.lua.focused() && w.tl_fish.play.is_none()
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
    {
        w.angler.guide.open = false;
    }
}

pub(super) fn loaded(w: &World, cmd: &str) -> bool {
    // Test the single-slash spelling. Double-slash dispatch accepts even unknown commands.
    !cmd.starts_with("//") || w.lua.takes(&cmd[1..])
}
const PAGES: [(&str, &str, &str); 8] = [
    (
        "The Timeless Menu",
        "Select the hourglass on your HUD. The top row opens your most-used tools directly. Drag the hourglass to move it.",
        "Choose Getting Started here to revisit this guide. If the hourglass is hidden, open System → Timeless Menu and choose Show hourglass.",
    ),
    (
        "Hotbars",
        "Unlock your hotbar and open Actions. Drag a spell, ability or weapon skill onto a slot. Lock the bar again when you’re done.",
        "Use the layout button beside Actions to adjust bar size, pages and opacity. Right-click a slot to change just that action.",
    ),
    (
        "Chat customization",
        "In Timeless View, open the sliders beside All. Adjust the font and choose which tabs to show.",
        "Try condensing battle messages or removing them from All so party conversations are easier to follow.",
    ),
    (
        "Timeless Fishing",
        "Select the fish marked Almanac in the hourglass menu or Almanac on your fishing HUD. Check local catches, moon, bite time and spot fatigue.",
        "Practice below without using bait. For a real catch, equip a rod and bait and cast by the water.",
    ),
    (
        "Records of Eminence",
        "Open Records of Eminence in the main menu. Choose Objective List to find repeatable field and dungeon pages from anywhere.",
        "No book required. Check Current objectives for progress. EXP pays automatically on completion. Gil and tabs depend on the reward timer.",
    ),
    (
        "Timeless Artisan",
        "Select the Artisan flask in the hourglass menu, then Recipes. Check your chances, favorite regular crafts and queue a batch.",
        "Try a Bronze Ingot with a Fire Crystal, three Copper Ores and a Tin Ore. Check account-wide crafting storage before buying materials.",
    ),
    (
        "Companion Manager",
        "Choose the two figures marked Companions in the hourglass menu. Outside town, call companions, choose roles and save a lineup. Playing solo is always an option.",
        "Want to practice first? The optional combat guide below explains how to check a target and recover.",
    ),
    (
        "Mission Tracker",
        "Select the Journal book in the hourglass menu. Choose Missions for your next step. Use the Tracker switch to keep it on screen.",
        "For a recap, choose Server then Welcome in the hourglass menu. Open Journey in the Journal for training, crafting and job paths.",
    ),
];

fn tip(job: u8) -> &'static str {
    match job {
        1 => {
            "Warrior: face your target and let auto-attacks land. Save Provoke for drawing attention away from an ally."
        }
        2 => "Monk: equip a hand-to-hand weapon. Stay close enough for both punches to land.",
        3 => "White Mage: if you know Cure, target yourself and cast it before your HP gets low.",
        4 => "Black Mage: if you know Stone, start at range. Stand still until the cast finishes.",
        5 => "Red Mage: if you know Dia, open with it to lower defense, then close for melee attacks.",
        6 => "Thief: stay in range. Once learned, use Sneak Attack from behind the enemy.",
        _ => "Use the Abilities and Magic menus to see what your current job can do.",
    }
}
pub(super) fn open(w: &mut World, page: usize) {
    // A manual launch from the hourglass must also work while Welcome Back is visible.
    if w.welcome.card.is_some() {
        w.welcome.dismiss();
    }
    w.tour.standalone = page >= PAGES.len();
    w.tour.visit = None;
    w.tour.page = Some(page);
    w.tour.just_opened = true;
    w.tour.selected = page.min(9);
    w.tour.topics = false;
    w.tour.pending = false;
}
#[derive(Clone, Copy, Default)]
struct GuideTarget {
    page: Option<usize>,
    rect: Option<egui::Rect>,
}

fn key() -> egui::Id {
    egui::Id::unique("onboarding target")
}

// Clear on every pass so a hidden, moved or unloaded control cannot leave a line behind.
pub(super) fn begin_frame(ctx: &egui::Context, page: Option<usize>) {
    ctx.data_mut(|d| d.insert_temp(key(), GuideTarget { page, rect: None }));
}
pub(super) fn target(ctx: &egui::Context, page: usize, rect: egui::Rect) {
    if !rect.is_positive() || !rect.intersects(ctx.content_rect()) {
        return;
    }
    ctx.data_mut(|d| {
        if let Some(mut t) = d.get_temp::<GuideTarget>(key())
            && t.page == Some(page)
            && t.rect.is_none()
        {
            t.rect = Some(rect);
            d.insert_temp(key(), t);
        }
    });
}

fn point(ctx: &egui::Context, panel: egui::Rect, rect: egui::Rect, sand: Color32) {
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, key()));
    let gold = egui::Stroke::new(1.7, sand);
    let rect = rect.expand(3.);
    if rect.intersects(panel) {
        return;
    }
    painter.rect_stroke(rect, 6., gold, egui::StrokeKind::Outside);
    let from = panel.clamp(rect.center());
    let to = rect.clamp(from);
    let bend = if from.y == panel.bottom() || from.y == panel.top() {
        egui::pos2(from.x, (from.y + to.y) * 0.5)
    } else {
        egui::pos2((from.x + to.x) * 0.5, from.y)
    };
    let other = from + (to - bend);
    let points = vec![from, bend, other, to];
    painter.add(egui::Shape::line(points.clone(), egui::Stroke::new(4., Color32::from_black_alpha(130))));
    painter.add(egui::Shape::line(points, gold));
    painter.circle_filled(to, 3., gold.color);
}

fn training(level: u8, nation: u8) -> &'static str {
    match level {
        0..=6 => match nation {
            0 => "Look for West Ronfaure objectives near the gate.",
            1 => "Look for South Gustaberg objectives near the gate.",
            2 => "Look for East Sarutabaruta objectives near the gate.",
            _ => "Look for objectives just outside your city.",
        },
        7..=14 => "Check Konschtat Highlands objectives before heading out.",
        15..=25 => "Look for Valkurm Dunes objectives that fit your party.",
        26..=29 => "Check Qufim Island objectives with your party.",
        _ => "Choose an objective for the area you plan to explore.",
    }
}

fn topic(ui: &mut egui::Ui, skin: super::modern::pewter::Skin<'_>, title: &str, on: bool) -> egui::Response {
    match skin {
        Some(m) => super::modern::pewter::topic(ui, m, title, on),
        None => ui.button(title),
    }
}

pub(super) fn draw(w: &mut World, ctx: &egui::Context, skin: super::modern::pewter::Skin<'_>,
    cfg: &mut crate::config::Config, window: [u32; 2]) {
    use super::modern::pewter;
    if w.tour.menu.is_some() && w.report.open {
        w.tour.resume_menu(w.pos_zone,true,Instant::now());
    }
    if !w.in_scene()
        || w.event.is_some()
        || w.report.open
        || w.typing
        || w.ko_open
        || w.menu.is_some()
        || w.settings.is_some()
        || w.config.is_some()
    {
        return;
    }
    if w.welcome.card.is_some() {
        return;
    }
    if w.tour.menu.is_some() {
        let busy=w.tour.page.is_some() || w.tour.visit.is_some() || w.angler.guide.open || w.tlmap.book.open || w.tlmap.full.is_some() || w.quests.is_some()
            || w.lua.guide_tool_open() || w.tlmap.book.has_child();
        if !w.timeless || w.lua.timeless_menu_open(){w.tour.menu=None;}
        else if w.tour.resume_menu(w.pos_zone,busy,Instant::now()) && w.lua.takes("/tm"){
            w.lua.type_line("//tm");
            return;
        }
    }
    if w.tour.pending {
        open(w, 0);
    }
    if w.tour.visit.is_some() {
        // Wait through the fishing result screen too, not just the playable part.
        let busy = w.tl_bar.book.is_some() || w.tl_bar.pad_pick.is_some() || w.angler.guide.open
            || w.tl_fish.play.is_some()
            || w.tlmap.full.is_some()
            || w.tlmap.book.open || w.tlmap.book.has_child()
            || w.quests.is_some()
            || w.lua.guide_tool_open()
            || ctx.input(|i| i.pointer.primary_down() || i.key_pressed(Key::Escape) || i.key_pressed(Key::Enter));
        w.tour.resume_visit(busy, Instant::now());
    }
    let Some(page) = w.tour.page else { return };
    let jobs = w.party.party().find(|m| m.id == w.my_id).map(|m| m.jobs).unwrap_or_default();
    let level = w.real_level.unwrap_or(jobs[1]);
    let mut next = Some(page);
    let mut command = None;
    // The Enter or mouse release that opens the guide belongs to the launcher.
    let opened = std::mem::take(&mut w.tour.just_opened);
    let keys = !opened && ctx.memory(|mem| mem.focused().is_none());
    let mut back = keys && ctx.input(|i| i.key_pressed(Key::ArrowLeft));
    let mut forward = keys && ctx.input(|i| i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::Enter));
    let mut close = !opened && ctx.input(|i| i.key_pressed(Key::Escape));
    if close && !w.tour.standalone && !w.tour.topics && page>0 {
        back=true;
        close=false;
    }
    if keys && !w.tour.standalone {
        let up = ctx.input(|i| i.key_pressed(Key::ArrowUp));
        let down = ctx.input(|i| i.key_pressed(Key::ArrowDown));
        if w.tour.topics {
            if up || down {
                w.tour.selected = (w.tour.selected + if up { 9 } else { 1 }) % 10;
            }
            if forward {
                next = Some(w.tour.selected);
                w.tour.topics = false;
            }
            if back || close {
                w.tour.topics = false;
                close = false;
            }
            forward = false;
            back = false;
        } else if up || down {
            w.tour.topics = true;
            w.tour.selected = page;
        }
    }
    let gold = skin.map_or(Color32::from_rgb(244, 209, 145), |m| m.theme.color("gold"));
    let sand = skin.map_or(gold, |m| m.theme.color("tp"));
    let blue = skin.map_or(Color32::from_rgb(179, 211, 248), |m| m.theme.color("focus"));
    let size = ctx.content_rect().size();
    let hud = ctx
        .data(|d| d.get_temp::<GuideTarget>(key()))
        .filter(|t| t.page == Some(page) && page < 3 && !w.tour.topics)
        .and_then(|t| t.rect);
    let left = hud.is_some_and(|r| r.center().x > size.x * 0.60 && r.left() < size.x - 470.);
    let margin = (size.x * 0.13).min(190.);
    let (align, shift) = if w.tour.standalone {
        (egui::Align2::CENTER_CENTER, 0.)
    } else if left {
        (egui::Align2::LEFT_CENTER, margin)
    } else {
        (egui::Align2::RIGHT_CENTER, -margin)
    };
    let mut open_actions = false;
    let bars = super::timeless::hotbar::active(w);
    let mut open_roe = false;
    let mut open_map = false;
    let name = match (w.tour.standalone, page) {
        (false, _) => "getting_started",
        (true, 8) => "combat_guide",
        _ => "after_level_10",
    };
    let display = super::modern::display_key(&w.name, window, cfg.modern_scale);
    let id = egui::Id::unique((&display, name));
    let saved = cfg.modern_places.get(&display).or_else(|| cfg.modern_places.get(&w.name))
        .and_then(|layout| layout.get(name)).map(|p| egui::vec2(p.x, p.y));
    let panel=pewter::floating(ctx,id,align,shift,saved).show(ctx,|ui|{
 pewter::panel(ui,skin,egui::Frame::new().fill(Color32::from_rgba_unmultiplied(13,23,40,249)).stroke(egui::Stroke::new(1.,Color32::from_rgb(112,139,174))).corner_radius(5.).inner_margin(18),18,|ui|{
 ui.set_width((size.x*0.77-40.).clamp(190.,420.));
 // Give the body room to grow after a short topic. Keep navigation outside its scroll viewport.
 let body_height = (size.y - if skin.is_some(){166.}else{122.}).clamp(90., 580.);
 ui.set_max_height(body_height + 100.);
 pewter::grip(ui,18.,skin.is_some());
 if let Some(m)=skin {
 let heading=if !w.tour.standalone {"Getting Started"}else if page==8{"How do I fight?"}else{"After level 10"};
 if pewter::header(ui,m,"getting_started",heading,true) {
     if m.took_header_back("getting_started") && !w.tour.standalone {
         if w.tour.topics {w.tour.topics=false;} else if page>0 {back=true;} else {close=true;}
     } else {w.tour.cancel_return();close=true;}
 }
 }
 egui::ScrollArea::vertical().id_salt((page,w.tour.topics)).max_height(body_height).show(ui,|ui|{
 if page < 8 && !w.tour.topics {
     // Keep Next under the pointer across short pages. Small windows can still scroll.
     ui.set_min_height(body_height.min(319.));
 }
 if !w.tour.standalone {ui.horizontal(|ui|{
 if skin.is_none(){ui.label(RichText::new("✦  GETTING STARTED").color(gold).strong());}
 else if page<8 && !w.tour.topics {ui.colored_label(blue,format!("{} of 8",page+1));}
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if w.padx.used && !w.tour.standalone && !w.tour.topics {
    let n=super::timeless::padx::names(w);
    ui.weak(format!("{}/{} Pages    D-pad Move    Confirm Select",n.lb,n.rb));
 }
 if ui.button(if w.tour.topics{"Resume"}else{"All topics"}).on_hover_text("Up or down to browse. Confirm to choose.").pad_click(Guide){w.tour.topics=!w.tour.topics;w.tour.selected=page;}
 });
 });
 ui.add_space(7.);}
 if w.tour.topics{
 for (i,title) in PAGES.iter().map(|row|row.0).chain(["How do I fight?", "After level 10"]).enumerate(){
 let active=i==w.tour.selected;
 let row=topic(ui,skin,&format!("{}   {}",i+1,title),active);
 if row.clicked(){next=Some(i);w.tour.topics=false;}
 if active && ctx.input(|i|i.key_pressed(Key::ArrowUp)||i.key_pressed(Key::ArrowDown)){row.scroll_to_me(None);}
 }
 }else{
 if page<8{
 w.tour.resume=page;
 let (title,body,note)=PAGES[page];
 let (track,_) = ui.allocate_exact_size(egui::vec2(ui.available_width(),4.),egui::Sense::hover());
 let step = (track.width()+4.)/8.;
 for i in 0..8 {
     let segment = egui::Rect::from_min_size(track.min+egui::vec2(step*i as f32,0.),egui::vec2(step-4.,4.));
     ui.painter().rect_filled(segment,1.,if i==page {sand} else if i<page {blue} else {blue.gamma_multiply(0.24)});
 }
 ui.add_space(6.);
 if skin.is_some(){ui.label(RichText::new(title).family(super::modern::menu_family()).size(21.).color(gold));}
 else{ui.label(RichText::new(format!("{} / 8   ·   {}",page+1,title)).size(21.).color(Color32::WHITE));}
 ui.add_space(8.);ui.label(RichText::new(body).size(16.));ui.add_space(8.);ui.label(RichText::new(note).size(15.).color(blue));
 ui.add_space(10.);

 if w.timeless && (page==0 || page==4) && (1..=10).contains(&level) {
    let records=w.roe.slots();
    ui.colored_label(gold,format!("Your first steps · Level {level}"));
    if w.roe.flags & 6 != 6 {
        ui.label("Check Current objectives as your records load.");
    } else if !w.roe.completed_id(0xe001) {
        ui.label("Training unlocks automatically at login. If Fields and Dungeons are missing, sign out and back in.");
    } else {
    match records {
        0 => ui.label("Choose a record before you head out."),
        1 => ui.label("1 active record · Check Current objectives."),
        _ => ui.label(format!("{records} active records · Check Current objectives.")),
    };
    ui.label(training(level,w.journal.nation));
    }
    if page==0 && ui.button("Go to Records of Eminence guidance").pad_click(Guide){next=Some(4);}
 }
 if page==1 {
     if bars {
         if w.pad_cfg.on {
             let n = super::timeless::padx::names(w);
             let h=&w.tl_bar;
             let held=h.cross_prev;
             let guide=if h.locked {
                 "Unlock your hotbar before assigning controller shortcuts.".to_owned()
             }else if let Some((note,_))=h.pad_note.as_ref().filter(|(_,at)|at.elapsed().as_secs()<5){
                 note.clone()
             }else if h.cross_set.is_none(){
                 format!("Try it here · Hold {} or {} to choose a side of your controller hotbar.",n.lt,n.rt)
             }else if held & super::gamepad::bit(super::timeless::hotbar::PAD_BACK)==0{
                 format!("Keep holding the trigger. Hold {} to edit a slot.",n.view)
             }else{
                 "Press a direction or face button, then release. Pick Abilities or Commands → Artisan Storage.".to_owned()
             };
             ui.label(RichText::new(guide).size(15.).color(blue));
         }
         if button(ui,skin,Icon::Actions,"Actions","",None).pad_click(Guide){open_actions=true;}
     } else {
         ui.colored_label(blue,"Actions is available with Timeless Hotbars enabled in Timeless View.");
     }
 }
 let action=match page {
 0=>Some((Icon::Hourglass,"Timeless Menu","//tm")),
 3=>Some((Icon::Almanac,"Almanac","/almanac")),
 4=>Some((Icon::Records,"Records of Eminence","")),
 5=>Some((Icon::Artisan,"Artisan · Recipes","//artisan recipes")),
 6=>Some((Icon::Companions,"Companions","//cmgr")),
 7=>Some((Icon::Journal,"Journal","//ql missions")),_=>None};
  if let Some((icon,text,cmd))=action {
 let available=if page==4{!super::menu_disabled_on(w,1).contains(&2)}else{loaded(w,cmd)};
 let highlight=available && hud.is_none() && !w.tour.topics;
 ui.horizontal_wrapped(|ui|{
 if highlight {
 let (r,_)=ui.allocate_exact_size(egui::vec2(33.,18.),egui::Sense::hover());
 ui.painter().arrow(r.left_center(),egui::vec2(32.,0.),egui::Stroke::new(1.7,sand));
 }
 let shortcut=cmd.strip_prefix("//").map(|s|format!("/{s}")).unwrap_or_else(||cmd.to_owned());
 ui.spacing_mut().item_spacing.y=8.;
 if ui.add_enabled_ui(available,|ui|button(ui,skin,icon,text,&shortcut,highlight.then_some(sand))).inner.pad_click(Guide){
 if page==4{open_roe=true;next=None;}else{command=Some(cmd);}
 }
 let secondary = match page {
     3 => Some("Practice fishing"),
     6 => Some("How do I fight?"),
     7 => Some(if w.timeless {"Adventurer’s Journey"}else{"After level 10"}),
     _ => None,
 };
 if let Some(label) = secondary {
     let opt = ui.add(egui::Button::new(RichText::new(label).color(blue)).min_size(egui::vec2(0.,30.)));
     if opt.pad_click(Guide) {
         match page {
             3 => command=Some("/tfish practice"),
             6 => next=Some(8),
             7 if w.timeless=>command=Some("/journey"),
             7 => next=Some(9),
             _ => {}
         }
     }
 }
 });
 if !available {ui.weak(if page==4 {"Unavailable right now."}else{"Enable this tool in Settings under Mods."});}
 }
 ui.add_space(5.);
 if let Some(hint)=match page {
 0=>Some("Open the menu  /tm     Restore the icon  /tm button\nReopen the guide  /gettingstarted"),
 1=>Some("Timeless bars  /hotbars on     Classic macros  /hotbars off"),
 3=>Some("Almanac  /almanac     Practice  /tfish practice"),
 5=>Some("Artisan  /artisan     Recipes  /artisan recipes"),
 6=>Some("Companion Manager  /cmgr"),
 7=>Some("Journal  /ql     Tracker  /ql tracker     Recap  !welcome"),
 _=>None} {ui.push_id(page,|ui|ui.collapsing("Chat shortcuts",|ui|{ui.weak(hint);}));}
 }else if page==8 {
 if skin.is_none()||!w.tour.standalone{ui.heading("How do I fight?");}
 for line in ["1. Open Records of Eminence and choose a nearby objective.","2. Target one nearby enemy and choose Check. Start with Easy Prey away from other enemies.","3. Face the enemy and choose Attack. Your regular attacks are automatic.",tip(jobs[0]),"4. After combat, move somewhere safe. Choose Heal to rest and again to stand.","5. Open Records of Eminence to check your progress and rewards."]{ui.add_space(7.);ui.label(line);}
 ui.collapsing("Chat shortcuts",|ui|{ui.weak("Check  /check <t>     Attack  /attack <t>     Rest  /heal");});
 }else{
 if skin.is_none()||!w.tour.standalone{ui.heading("Your next adventure");}
 ui.label(format!("Main job level {level}  ·  Suggested milestones"));
 if let Some(goal)=super::modern::pewter::goal(w).as_deref().or(w.tour.goal.as_deref()){
 ui.colored_label(gold,goal);
 }
 if skin.is_some() && super::modern::pewter::pin_available(w) && button(ui,skin,Icon::Map,"Show on map","",None).pad_click(Guide){
 open_map=true;
 next=None;
 }
 for (lv,line) in [(1,"Rank · Ask a gate guard in your home nation about missions."),(18,"Support job · Isacio in Selbina, or the alternative quest in Mhaura."),(30,"Paladin · Balasiel in Southern San d’Oria. Complete both Squire’s Tests before A Knight’s Test."),(50,"Cap break · At 50, visit Maat in Ru’Lude Gardens for In Defiant Challenge. Check again at 55, 60, 65 and 70.")]{
 ui.add_space(6.);ui.colored_label(if level>=lv{blue}else{Color32::LIGHT_GRAY},format!("Lv. {lv}   {line}"));
 }
 ui.add_space(8.);
 ui.colored_label(blue,"Records of Eminence");
 ui.label(training(level,w.journal.nation));
 ui.weak("Check enemies before engaging. Start with Easy Prey if you’re solo.");
 ui.add_space(8.);
 ui.colored_label(blue,"Try a craft");
 ui.label("Search Recipes for Bronze Ingot. Check your chances and Storage first. One recipe uses a Fire Crystal, three Copper Ore and one Tin Ore.");
 ui.horizontal_wrapped(|ui|{
 for (icon,label,cmd,hint) in [(Icon::Journal,"Journal · Missions","//ql missions","/ql missions"),(Icon::Artisan,"Artisan · Recipes","//artisan recipes","/artisan recipes")]{
 if ui.add_enabled_ui(loaded(w,cmd),|ui|button(ui,skin,icon,label,hint,None)).inner.pad_click(Guide){command=Some(cmd);}
 }
 });
 }
 }
 });
 ui.add_space(10.);ui.separator();ui.add_space(6.);
 ui.horizontal(|ui|{
     let width = ((ui.available_width()-2.*ui.spacing().item_spacing.x)/3.).clamp(54.,90.);
     if ui.add_sized([width,34.],egui::Button::new("Close")).pad_click(Guide){w.tour.cancel_return();next=None;}
     if !w.tour.standalone && !w.tour.topics {
         ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
             let label=if page<7{"Next  →"}else if page==7{"Finish"}else{"Return"};
             let action=egui::Button::new(RichText::new(label).strong().color(gold))
                 .fill(blue.gamma_multiply(0.22)).stroke(egui::Stroke::new(1.,blue));
             forward|=ui.add_sized([width,34.],action).pad_click(Guide);
             if page>0 && page<8 {back|=ui.add_sized([width.min(68.),32.],egui::Button::new("Back")).pad_click(Guide);}
         });
     }
 });
 if w.tour.standalone || w.tour.topics {back=false;forward=false;}
 if back {next=Some(if page>=8{w.tour.resume}else{page.saturating_sub(1)});}
 if forward && next==Some(page){next=if page==7{None}else if page>=8{Some(w.tour.resume)}else{Some(page+1)};}
 });
 });
    // Use the same per-character and per-display layout as the rest of the HUD.
    if ctx.read_response(id.with("title_move")).is_some_and(|r| r.drag_stopped())
        && let Some(pos) = ctx.data_mut(|d| d.remove_temp::<egui::Vec2>(id.with("drag_position")))
        && !w.name.is_empty()
    {
        let place = super::modern::Place { x: pos.x, y: pos.y, ..Default::default() };
        let mut layout = cfg.modern_places.get(&display).or_else(|| cfg.modern_places.get(&w.name)).cloned().unwrap_or_default();
        layout.insert(name.into(), place);
        cfg.modern_places.insert(display, layout.clone());
        cfg.modern_places.insert(w.name.clone(), layout);
        // Login and job changes restore this profile over the global layout.
        super::uiconf::save(cfg, w);
        if let Err(e) = cfg.save() {
            log::warn!("Could not save guide position: {e}");
        }
    }
    if let Some(rect) = hud
        && !w.tour.topics
        && !close
        && next == Some(page)
        && !open_actions && !open_map && !open_roe && command.is_none()
    {
        point(ctx, panel.response.rect, rect, sand);
    }
    if close {
        w.tour.page = None;
    } else if open_actions || open_roe || open_map || command.is_some() {
        w.tour.visit(page, Instant::now());
        if open_actions {
            w.tl_bar.book = Some(super::timeless::book::BookState {job:w.tl_bar.job,..Default::default()});
            w.tl_bar.book_at = Some(Instant::now());
        } else if open_roe {
            super::quests::open(w);
            w.journal_roe = Some(0);
        } else if open_map {
            super::modern::tlmap::open_mission(w);
        } else if let Some(cmd) = command {
            textcmd::run(w, cmd, textcmd::Mode::Internal);
        }
    } else {
        w.tour.page = next;
    }
}

#[cfg(test)]
mod tests {
    use super::{training, Tour, Instant, Duration};

    #[test]
    fn menu_history_is_one_shot_and_cancelable() {
        let mut tour=Tour::default();
        let now=Instant::now();
        tour.from_menu(1);
        assert!(!tour.resume_menu(1,true,now));
        assert!(tour.resume_menu(1,false,now+Duration::from_secs(1)));
        assert!(!tour.resume_menu(1,false,now+Duration::from_secs(2)));
        tour.visit(4,now);
        tour.from_menu(1);
        tour.cancel_return();
        assert!(tour.visit.is_none() && tour.menu.is_none());
        tour.from_menu(1);
        assert!(!tour.resume_menu(2,true,now));
        assert!(tour.menu.is_none());
    }

    #[test]
    fn tool_returns_once_to_the_launching_page() {
        let mut t = Tour::default();
        let now = Instant::now();
        t.resume_visit(false, now);
        assert_eq!(t.page, None);
        for page in [3, 3, 4, 5, 6, 7, 9] {
            t.visit(page, now);
            t.resume_visit(false, now + Duration::from_millis(30));
            assert_eq!(t.page, None);
            t.resume_visit(true, now + Duration::from_secs(60));
            assert_eq!(t.page, None);
            t.resume_visit(false, now + Duration::from_millis(60030));
            assert_eq!(t.page, None);
            t.resume_visit(false, now + Duration::from_secs(61));
            assert_eq!(t.page, Some(page));
            assert!(t.just_opened);
            t.page = None;
            t.resume_visit(false, now + Duration::from_secs(62));
            assert_eq!(t.page, None);
        }
    }

    #[test]
    fn unavailable_tool_returns_to_standalone_guide() {
        let mut t = Tour { standalone: true, ..Default::default() };
        let now = Instant::now();
        t.visit(9, now);
        t.resume_visit(false, now + Duration::from_secs(1));
        assert_eq!(t.page, Some(9));
        assert!(t.standalone);
    }

    #[test]
    fn starter_routes_follow_nation_and_page_ranges() {
        for (nation, zone) in [(0, "Ronfaure"), (1, "Gustaberg"), (2, "Sarutabaruta")] {
            assert!(training(1, nation).contains(zone));
        }
        assert!(training(12, 1).contains("Konschtat"));
        assert!(training(15, 1).contains("Valkurm"));
        assert!(training(26, 1).contains("Qufim"));
        assert!(!training(75, 1).contains("page 1"));
    }
}
