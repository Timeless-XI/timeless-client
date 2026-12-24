//! Timeless XI: the controller's first time and its corner guide (owner 2026-12-11). The first button pressed in the
//! field shows a one-off notice ("<pad> is ready"), with a three-step tour of the cross hotbar behind A; the bar's
//! slots are filled from the keyboard bars then. The corner guide shows the main buttons while the pad is in use and
//! fades when it rests. Drawn in modern/tlbar/padui.rs; the pad's buttons reach it through hotbar::cross.

use std::time::Instant;

use super::super::World;

/// The notice (1) and the tour's steps (2..=4); 0 none.
pub const NOTICE: u8 = 1;
pub const TOUR_LAST: u8 = 4;

#[derive(Default)]
pub struct PadX {
    pub menu_labels: Option<Vec<i32>>,
    /// The notice or tour step showing (0 none).
    pub intro: u8,
    /// The controller in use: its name and whether it is a PlayStation one.
    pub name: String,
    pub ps: bool,
    /// The pad was used this play session (the cross bar and the guide show).
    pub used: bool,
    /// The pad's last button or stick.
    pub last: Option<Instant>,
    /// The notice was seen: the settings keep it (client/mod.rs).
    pub done_save: bool,
    pub artisan_tv:bool,
    pub(in crate::client) parent: Option<(usize, super::super::modern::CmdMenu, bool, u8)>,
    pub(in crate::client) pointer:super::super::padnav::Pointer,
    pub journey_tools:bool,
    menu_prev:u64,
    pub consumed_until_release:u64,
    pub details_scroll:f32,
    held_since:Option<Instant>,
    direction:u64,
}

/// The button names for the pad in use (or the icons the settings ask for).
#[derive(Clone, Copy)]
pub struct Names {
    pub ps: bool,
    pub lt: &'static str,
    pub rt: &'static str,
    pub lb: &'static str,
    pub rb: &'static str,
    pub view: &'static str,
    pub start: &'static str,
    pub a: &'static str,
    pub b: &'static str,
    pub x: &'static str,
    pub y: &'static str,
}

pub fn names(w: &World) -> Names {
    let ps = match w.pad_cfg.icons {
        1 => false,
        2 => true,
        _ => w.padx.ps,
    };
    let mut n = if ps {
        Names {
            ps,
            lt: "L2",
            rt: "R2",
            lb: "L1",
            rb: "R1",
            view: "Create",
            start: "Options",
            a: "Cross",
            b: "Circle",
            x: "Square",
            y: "Triangle",
        }
    } else {
        Names { ps, lt: "LT", rt: "RT", lb: "LB", rb: "RB", view: "View", start: "Menu", a: "A", b: "B", x: "X", y: "Y" }
    };
    if let Some(map) = &w.padx.menu_labels {
        let labels = if ps { super::super::padcfg::PS_BUTTONS } else { super::super::padcfg::BUTTONS };
        let label = |i:usize| labels.get(map[i] as usize).copied().unwrap_or("—");
        n.lb=label(0); n.rb=label(25); n.lt=label(1); n.rt=label(3);
        n.view=label(9); n.x=label(6); n.y=label(8);
        n.a=label(7);
        n.b=label(5);
    }
    n
}

/// Each frame with the pad (client/mod.rs, before the cross bar): its use, and the first-time notice on the first
/// button pressed in the field. `pad` is the controller's name and kind, read when a button went down.
pub fn frame(w: &mut World, used: bool, pressed: bool, pad: Option<(String, bool)>) {
    if !used {
        return;
    }
    w.padx.used = true;
    w.padx.last = Some(Instant::now());
    if let Some((name, ps)) = pad {
        (w.padx.name, w.padx.ps) = (name, ps);
    }
    if pressed
        && w.welcome.card.is_none() && w.tour.page.is_none() && !w.angler.guide.open
        && !w.tl_friends.prefs.open && w.tl_bar.book.is_none()
        && !w.pad_cfg.intro_done
        && !w.padx.done_save
        && w.padx.intro == 0
        && w.pad_cfg.on
        && super::hotbar::active(w)
        && w.tl_bar.job != 0
        && w.menu.is_none() && !w.lua.focused() && !w.tlmap.book.open && w.master.is_none()
        && !w.typing
        && !super::super::event::active(w)
    {
        w.padx.intro = NOTICE;
        w.padx.done_save = true;
        // The bar's slots from the keyboard bars (if this job has none yet).
        w.tl_bar.pad_job();
        w.tl_bar.save();
    }
}

// Confirm and Back stay with the native mapper.
pub(in crate::client) fn menu_input(w:&mut World, pad:&mut super::super::gamepad::Frame, dt:f32) {
    use super::super::gamepad::{bit,slot};
    use egui::Key;
    let fresh=pad.raw & !w.padx.menu_prev;
    w.padx.menu_prev=pad.raw;
    w.padx.details_scroll=0.;
    let view = bit(super::hotbar::PAD_BACK);
    // Both shoulders switch the two Items tabs. Leave View to the retail HUD binding.
    let shoulders = bit(slot::TAB_BACK) | bit(slot::TAB_NEXT);
    if w.timeless && w.keyitems.as_ref().is_some_and(|k| !k.event && k.ask.is_none())
        && !w.typing && w.menu.is_none() && !w.lua.focused() && w.config.is_none() && !w.tlmap.book.open
        && w.swkbd.is_none() && w.list_search.is_none() && w.confirm.is_none() && w.prompt.is_none()
        && w.tlmap.full.is_none() && w.padx.intro == 0 && !w.report.open && pad.raw & shoulders != 0 {
        if fresh & shoulders != 0 {
            super::super::modern::inventory_tab(w);
        }
        w.padx.consumed_until_release |= pad.raw & shoulders;
        super::super::padnav::consume(pad);
        return;
    }
    let journal=w.tlmap.book.open && !w.tlmap.book.typing && !w.lua.focused() && w.menu.is_none() && !w.tlmap.book.price_open();
    if w.timeless && fresh & view != 0 && !w.typing && w.padx.intro==0 && w.swkbd.is_none()
        && w.menu.is_none() && w.confirm.is_none() && w.prompt.is_none() && w.tlmap.full.is_none()
        && ((journal && w.tlmap.book.controller_find()) || (w.lua.atlas_focus() && w.lua.focus_filter())) {
        w.padx.consumed_until_release |= view;
        super::super::swkbd::rb(w);
        super::super::padnav::consume(pad);
        return;
    }
    // View belongs to the foreground Journal even on chapters with no search.
    if w.timeless && journal && w.swkbd.is_none() && w.tlmap.full.is_none() {
        pad.pad &= !view;
        super::super::gamepad::drop_taken(&mut pad.events, view);
    }
    if w.timeless && w.lua.atlas_focus() && !w.typing && w.padx.intro==0 && w.swkbd.is_none() {
        if pad.stick[3].abs()>0.25 {w.padx.details_scroll=-pad.stick[3]*dt.min(0.08)*620.;}
        pad.stick=[0.;4];
        let shortcuts=bit(slot::MENU)|bit(2);
        pad.pad &= !shortcuts;
        pad.events.retain(|e|!matches!(e,egui::Event::Key{key:Key::Minus,..}));
        if fresh & shortcuts != 0 {
            let key=if fresh & bit(slot::MENU)!=0 {Key::F6} else {Key::F7};
            pad.events.push(egui::Event::Key{key,physical_key:None,pressed:true,repeat:false,modifiers:Default::default()});
        }
        return;
    }
    let artisan=w.lua.artisan_focus();
    let items=super::super::modern::master::takes_keys(w) && !w.lua.focused() && !w.tlmap.book.open
        && w.menu.is_none() && w.tlmap.full.is_none() && w.missions.is_none() && w.quests.is_none();
    if !w.timeless || w.padx.intro!=0 || w.typing || w.tl_bar.pad_pick.is_some() || w.config.is_some() || w.report.open || w.prompt.is_some() || !(artisan||items||journal){
        w.padx.held_since=None;
        return;
    }
    let press=|key,repeat|egui::Event::Key{key,physical_key:None,pressed:true,repeat,modifiers:Default::default()};
    let context=bit(slot::MENU);
    let pin=bit(2);
    let lt=bit(slot::MACRO_CTRL);
    let rt=bit(slot::MACRO_ALT);
    pad.pad &= !(context|lt|rt|pin);
    if items {
        let filters = context;
        let search = pin;
        let m = w.master.as_mut().unwrap();
        if pad.raw & shoulders != 0 && m.pad_search.is_none() {
            if fresh & shoulders != 0 && m.from_store.is_none() && !m.finding
                && m.menu.is_none() && m.plan.is_none() && !m.sort_open && !m.homes_open
                && w.confirm.is_none() && w.swkbd.is_none() {
                w.journal_on_list = false;
                super::super::keyitems::open(w);
            }
            w.padx.consumed_until_release |= pad.raw & shoulders;
            super::super::padnav::consume(pad);
            return;
        }
        super::super::gamepad::drop_taken(&mut pad.events, filters);
        if m.pad_search.is_some() {
            let cancel = bit(slot::CANCEL);
            if fresh & (search | cancel) != 0 {
                if fresh & cancel != 0 { m.search = m.pad_search.take().unwrap(); }
                m.pad_search = None;
                m.finding = false;
                m.sel = None;
                m.scroll_to_top = true;
                w.swkbd = None;
                w.padx.consumed_until_release |= fresh & (search | cancel);
                super::super::padnav::consume(pad);
            } else if fresh & filters != 0 {
                m.search.pop();
                m.sel = None;
                m.scroll_to_top = true;
            }
            return;
        }
        if !m.finding && m.menu.is_none() && m.plan.is_none() && !m.sort_open && !m.homes_open {
            if fresh & search != 0 {
                m.begin_pad_search();
                super::super::swkbd::rb(w);
                super::super::padnav::consume(pad);
                return;
            }
            if fresh & filters != 0 {
                m.toggle_filters();
                super::super::padnav::consume(pad);
                return;
            }
        }
        // Context actions remain available through Confirm → item options.
        if pad.raw & (filters | search) != 0 {
            super::super::padnav::consume(pad);
            return;
        }
    }
    if artisan {
        let view=bit(super::hotbar::PAD_BACK);
        pad.pad &= !view;
        if fresh & view!=0 {w.padx.artisan_tv=!w.padx.artisan_tv;}
    }
    pad.events.retain(|e|!matches!(e,egui::Event::Key{key:Key::Minus,..}));
    if fresh & context!=0 {pad.events.push(press(Key::F6,false));}
    else if fresh & pin!=0 {pad.events.push(press(Key::F7,false));}
    else if fresh & lt!=0 {pad.events.push(press(Key::PageUp,false));}
    else if fresh & rt!=0 {pad.events.push(press(Key::PageDown,false));}
    let now=Instant::now();
    let dir=pad.raw&(bit(slot::UP)|bit(slot::DOWN));
    if dir==0 || dir!=w.padx.direction {w.padx.held_since=None;}
    w.padx.direction=dir;
    if dir!=0 && w.padx.held_since.get_or_insert(now).elapsed().as_secs_f32()>0.8 &&
        pad.events.iter().any(|e|matches!(e,egui::Event::Key{key:Key::ArrowDown|Key::ArrowUp,repeat:true,pressed:true,..})){
        pad.events.push(press(if dir==bit(slot::DOWN){Key::ArrowDown}else{Key::ArrowUp},true));
    }
    if journal && w.tlmap.book.in_journey() && w.tlmap.full.is_none() {
        for event in &mut pad.events {
            if let egui::Event::Key { key, modifiers, .. } = event {
                if modifiers.is_none() {
                    *key = match *key {
                        Key::ArrowLeft => Key::ArrowUp,
                        Key::ArrowRight => Key::ArrowDown,
                        Key::ArrowUp => Key::PageUp,
                        Key::ArrowDown => Key::PageDown,
                        other => other,
                    };
                }
            }
        }
    }
    if pad.stick[3].abs()>0.25 {
        w.padx.details_scroll=-pad.stick[3]*dt.min(0.08)*620.;
    }
    pad.stick[2..].fill(0.);
}

/// The notice's and the tour's buttons (the confirm swap applied): confirm shows the tour / goes on, cancel closes.
/// Takes every button while it shows.
pub fn input(w: &mut World, new: u64, held: u64) -> u64 {
    use super::super::gamepad::{bit, slot};
    use crate::audio::Ui as Se;
    if new & bit(slot::CONFIRM) != 0 {
        w.padx.intro = if w.padx.intro >= TOUR_LAST { 0 } else { w.padx.intro + 1 };
        w.sounds.push(Se::Select as u32);
    } else if new & bit(slot::CANCEL) != 0 {
        w.padx.intro = 0;
        w.sounds.push(Se::Cancel as u32);
    }
    held
}

/// The tour's steps: a title and a line, by the pad's button names.
pub fn step_text(n: &Names, step: u8) -> (String, String) {
    match step {
        2 => (
            format!("Hold {} or {}", n.lt, n.rt),
            "Hold a trigger to light up its eight actions, then press the d-pad or a face button to use one.".into(),
        ),
        3 => (
            "More actions".into(),
            format!(
                "Hold {lt} then {rt} (or {rt} then {lt}) for eight more. With a trigger held, {lb} and {rb} change the set: four sets for each job.",
                lt = n.lt,
                rt = n.rt,
                lb = n.lb,
                rb = n.rb,
            ),
        ),
        _ => (
            "Choose your actions".into(),
            format!(
                "Hold {} and {}, then press a direction or face button. Release them and use {} or {} to find Abilities or Commands. Choose an action and confirm.",
                n.lt, n.view, n.lb, n.rb
            ),
        ),
    }
}

/// How visible the corner guide is: full while the pad is in use, fading after a rest.
pub fn guide_alpha(w: &World) -> f32 {
    const REST: f32 = 6.0;
    const FADE: f32 = 1.5;
    if !w.padx.used || !w.pad_cfg.guide {
        return 0.0;
    }
    let idle = w.padx.last.map_or(f32::MAX, |t| t.elapsed().as_secs_f32());
    (1.0 - (idle - REST) / FADE).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tour_names_follow_the_pad() {
        let xbox = Names { ps: false, lt: "LT", rt: "RT", lb: "LB", rb: "RB", view: "View", start: "Menu", a: "A", b: "B", x: "X", y: "Y" };
        let (t, _) = step_text(&xbox, 2);
        assert_eq!(t, "Hold LT or RT");
        let (_, l) = step_text(&xbox, 3);
        assert!(l.contains("LB and RB"));
    }
}
