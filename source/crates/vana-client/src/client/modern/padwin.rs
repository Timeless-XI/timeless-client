//! Ours: the Controller window (client/padcfg.rs), opened from the Settings window's Controller entry. Retail's
//! Config > Gamepad starts the external FFXiPadConfig.exe instead (FUN_101bccb0); this is that tool's XInput page in the
//! client: each function's button (Button Settings) and its button while Button Combination is held (Button
//! Combination Settings), assigned by pressing it on the pad, with the tool's options at the right. Up / Down pick a
//! function, Tab turns the page, Enter assigns (then press the button, or push a stick on a direction), Delete clears,
//! Escape stops waiting, then closes.

use super::super::World;
use super::super::gamepad::Source;
use super::super::padcfg::{self, Kind, LISTEN, PadCfg};
use super::kit::{self, Btn};
use super::{Panels, Title};
use crate::audio::Ui as Se;
use egui::{Align2, Color32, FontFamily, FontId, Sense, Ui, pos2, vec2};

const LIST_W: f32 = 430.0;
const SIDE_W: f32 = 320.0;
const ROW_H: f32 = 26.0;
/// The live view's width (modern/padlive.rs) and the list's height under it.
const LIVE_W: f32 = 400.0;
const LIST_H: f32 = 300.0;
const TABS: [&str; 2] = ["Button Settings", "Button Combination Settings"];

pub fn shown(w: &World) -> bool {
    w.modern && w.padcfg.open
}

/// The window takes the keys (no prompt or event over it).
pub fn takes_keys(w: &World) -> bool {
    shown(w) && w.prompt.is_none() && w.confirm.is_none() && !super::super::event::active(w)
}

/// Opens it (the Settings window's Controller entry).
pub fn open(w: &mut World) {
    let p = &mut w.padcfg;
    (p.open, p.listening, p.note) = (true, None, String::new());
    #[cfg(windows)]
    {
        p.devices.page = false;
        p.devices.wizard = None;
        p.devices.status.clear();
        p.devices.reset = false;
    }
    p.follow.set(true);
    p.raise = true;
    w.sounds.push(Se::Select as u32);
}

/// The keys while it is open. True when it took them.
pub fn events(w: &mut World, events: &[egui::Event]) -> bool {
    if !takes_keys(w) {
        return false;
    }
    let n = padcfg::row_count();
    for e in events {
        let egui::Event::Key { key, pressed: true, modifiers, .. } = e else { continue };
        let p = &mut w.padcfg;
        #[cfg(windows)]
        if *key == egui::Key::F2 && p.devices.wizard.is_none() {
            p.devices.page = !p.devices.page;
            p.listening = None;
            continue;
        }
        #[cfg(windows)]
        if p.devices.page {
            if *key == egui::Key::Escape {
                if p.devices.wizard.take().is_none() {
                    p.devices.page = false;
                }
                p.devices.status.clear();
            } else if *key == egui::Key::Backspace
                && let Some(wiz) = p.devices.wizard.as_mut()
                && wiz.index > 0
            {
                wiz.undo();
            } else if *key == egui::Key::Enter
                && let Some(wiz) = p.devices.wizard.as_mut()
                && !wiz.started()
                && let Some(r) = &p.devices.raw
            {
                wiz.neutral(r);
            }
            continue;
        }
        let sound = match key {
            egui::Key::Escape if p.listening.is_some() => {
                (p.listening, p.note) = (None, "Left as it was.".into());
                Se::Cancel
            }
            egui::Key::Escape => {
                p.open = false;
                Se::Cancel
            }
            _ if p.listening.is_some() => continue,
            egui::Key::ArrowUp => {
                p.row = (p.row + n - 1) % n;
                p.follow.set(true);
                Se::Cursor
            }
            egui::Key::ArrowDown => {
                p.row = (p.row + 1) % n;
                p.follow.set(true);
                Se::Cursor
            }
            egui::Key::Tab | egui::Key::ArrowLeft | egui::Key::ArrowRight => {
                let back = modifiers.shift || *key == egui::Key::ArrowLeft;
                p.tab = if back { p.tab.saturating_sub(1) } else { (p.tab + 1).min(1) };
                Se::Cursor
            }
            egui::Key::Enter => {
                listen(p);
                Se::Select
            }
            egui::Key::Delete | egui::Key::Backspace => {
                p.clear();
                Se::Select
            }
            _ => continue,
        };
        w.sounds.push(sound as u32);
    }
    true
}

fn listen(p: &mut PadCfg) {
    (p.listening, p.note) = (Some(LISTEN), String::new());
}

enum Click {
    Row(usize),
    Tab(usize),
    Assign,
    Clear,
    Options(bool, bool, u32),
    Rumble(bool),
    Defaults,
    Copy,
    Retail,
    Reread,
    Close,
}

fn heading(ui: &mut Ui, m: &super::Modern, s: &str, first: bool) {
    if !first {
        ui.add_space(8.0);
    }
    ui.label(
        egui::RichText::new(s.to_uppercase())
            .size(m.theme.small - 2.0)
            .color(m.theme.color("bronze"))
            .family(FontFamily::Name(super::STRONG.into())),
    );
    ui.add_space(2.0);
}

fn note(ui: &mut Ui, m: &super::Modern, s: &str, colour: &str) {
    ui.label(egui::RichText::new(s).size(m.theme.small).color(m.theme.color(colour)));
}

/// The functions of the open page, grouped, with what each has.
fn list(ui: &mut Ui, m: &super::Modern, p: &PadCfg, click: &mut Option<Click>) {
    ui.vertical(|ui| {
        ui.set_width(LIST_W);
        if let Some(k) = kit::tab_strip(ui, m, "controller tabs", &TABS, p.tab.min(1), true) {
            *click = Some(Click::Tab(k));
        }
        let maps = p.maps();
        let map = &maps[p.tab.min(1)];
        let font = FontId::proportional(m.theme.small);
        let dead = p.dead as f32 / 100.0;
        kit::scroll(ui, "controller rows", LIST_H, |ui| {
            let mut group = "";
            for (i, (g, r)) in padcfg::rows().enumerate() {
                if g != group {
                    heading(ui, m, g, group.is_empty());
                    group = g;
                }
                let (rect, resp) = ui.allocate_exact_size(vec2(LIST_W - 12.0, ROW_H), Sense::click());
                let on = i == p.row;
                let face = match () {
                    _ if on => "controls/list_row_selected",
                    _ if resp.hovered() => "controls/list_row_hover",
                    _ => "controls/list_row_normal",
                };
                super::rows::face(ui.painter(), m, rect, face, Color32::WHITE);
                // Timeless XI: the pad does this function right now (the live view): an amber bar and value.
                let held = p.live.as_ref().is_some_and(|l| padcfg::row_held(r, map, l, dead, p.swap && p.tab == 0));
                // At the right edge: the left one is the selected row's (Timeless View's hourglass).
                let lit = super::padlive::accent(m.theme.timeless());
                if held {
                    let bar = egui::Rect::from_min_max(
                        pos2(rect.max.x - 3.0, rect.min.y + 4.0),
                        pos2(rect.max.x, rect.max.y - 4.0),
                    );
                    ui.painter().rect_filled(bar, 1.0, lit);
                }
                let ink = if on { m.theme.color("gold") } else { m.theme.color("text") };
                let label = kit::elide(ui, r.label, &font, LIST_W * 0.55);
                ui.painter().text(
                    pos2(rect.min.x + 10.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    font.clone(),
                    ink,
                );
                let (value, c) = match (on, p.listening) {
                    (true, Some(_)) if matches!(r.kind, Kind::Dir(..)) && p.tab == 0 => {
                        ("Press a button or push a stick…".to_string(), "gold")
                    }
                    (true, Some(_)) => ("Press a button…".to_string(), "gold"),
                    _ if map[r.pos] == -1 => (padcfg::name(-1), "muted"),
                    _ => (padcfg::name(map[r.pos]), "text"),
                };
                ui.painter().text(
                    pos2(rect.max.x - 12.0, rect.center().y),
                    Align2::RIGHT_CENTER,
                    value,
                    font.clone(),
                    if held { lit } else { m.theme.color(c) },
                );
                if on && p.follow.take() {
                    ui.scroll_to_rect(rect, None);
                }
                if resp.clicked() {
                    *click = Some(Click::Row(i));
                }
                ui.add_space(2.0);
            }
        });
        ui.add_space(4.0);
        let line = match p.listening {
            Some(t) => format!("Waiting for the controller ({:.0} s). Escape leaves it as it was.", t.ceil()),
            None if !p.note.is_empty() => p.note.clone(),
            None => "Enter or a click assigns; Delete unassigns; Tab turns the page.".into(),
        };
        note(ui, m, &line, if p.listening.is_some() { "gold" } else { "muted" });
    });
}

/// The function's help, its buttons, the tool's options and where the settings come from.
fn side(ui: &mut Ui, m: &super::Modern, p: &PadCfg, click: &mut Option<Click>) {
    ui.vertical(|ui| {
        ui.set_width(SIDE_W);
        if let Some((g, r)) = padcfg::row(p.row) {
            let title = if matches!(r.kind, Kind::Dir(..)) { format!("{g}: {}", r.label) } else { r.label.to_string() };
            heading(ui, m, &title, true);
            ui.label(egui::RichText::new(r.help).size(m.theme.small).color(m.theme.color("text")));
            if p.tab == 1 {
                note(ui, m, "Used while the Button Combination button is held. Buttons only.", "muted");
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let b = Btn { lit: p.listening.is_some(), ..Default::default() };
                if kit::clicked(&kit::button(ui, m, "Assign", 90.0, b), b) {
                    *click = Some(Click::Assign);
                }
                let b = Btn::default();
                if kit::clicked(&kit::button(ui, m, "Unassign", 90.0, b), b) {
                    *click = Some(Click::Clear);
                }
            });
        }
        let set = p.set.clone().unwrap_or_else(|| super::super::gamepad::settings(&Default::default(), None));
        heading(ui, m, "Gamepad Options", false);
        if m.theme.timeless() {
            note(ui, m, "Timeless controls these switches. Retail button assignments are kept when compatible.", "muted");
            note(ui, m, "In the field, open Quick Chat with the keyboard button (normally RB or R1).", "focus");
        }
        let onoff = ["Off".to_string(), "On".to_string()];
        ui.label(egui::RichText::new("Enable Gamepad").size(m.theme.small).color(m.theme.color("text")));
        if let Some(k) = kit::choice(ui, m, &onoff, set.on as usize, 0) {
            *click = Some(Click::Options(k == 1, set.background, p.dead));
        }
        ui.label(
            egui::RichText::new("Enable gamepad when game is inactive")
                .size(m.theme.small)
                .color(m.theme.color("text")),
        );
        if let Some(k) = kit::choice(ui, m, &onoff, set.background as usize, 0) {
            *click = Some(Click::Options(set.on, k == 1, p.dead));
        }
        ui.label(egui::RichText::new("Enable Force Feedback").size(m.theme.small).color(m.theme.color("text")));
        if let Some(k) = kit::choice(ui, m, &onoff, set.rumble as usize, 0) {
            *click = Some(Click::Rumble(k == 1));
        }
        let at = (p.dead / 5).min(12) as usize;
        let shown = format!("{}%", p.dead);
        if let (Some(k), _) = kit::slider_setting(ui, m, "Stick Dead Zone (Vana Client)", false, false, 13, at, &shown)
        {
            *click = Some(Click::Options(set.on, set.background, k as u32 * 5));
        }
        heading(ui, m, "Settings in Use", false);
        let (from, colour) = match set.source {
            Source::Config => ("Saved in Timeless XI.".to_string(), "text"),
            Source::Retail => (
                format!(
                    "The retail Gamepad Config tool's, read from {}.",
                    p.retail.as_deref().unwrap_or("the registry")
                ),
                "gold",
            ),
            Source::Default => ("Standard action assignments.".to_string(), "muted"),
        };
        note(ui, m, &from, colour);
        if set.saved && p.retail.is_some() {
            note(ui, m, "Retail settings were found too; Use Retail Settings switches to them.", "muted");
        }
        let pads = if p.pads.is_empty() {
            "No controller connected.".to_string()
        } else {
            format!(
                "Playing: {}{}",
                p.pads[0],
                if p.pads.len() > 1 { format!(" (+{} more)", p.pads.len() - 1) } else { String::new() }
            )
        };
        note(ui, m, &pads, "muted");
        ui.add_space(6.0);
        let labels = ["Default actions", "Copy Assignment", "Use Retail Settings", "Look Again"];
        let off = if p.retail.is_none() || !set.saved { 1 << 2 } else { 0 };
        match kit::buttons(ui, m, &labels, None, 0, off) {
            Some(0) => *click = Some(Click::Defaults),
            Some(1) => *click = Some(Click::Copy),
            Some(2) => *click = Some(Click::Retail),
            Some(3) => *click = Some(Click::Reread),
            _ => {}
        }
    });
}

fn apply(w: &mut World, c: Click) {
    let p = &mut w.padcfg;
    let sound = match c {
        Click::Row(i) => {
            // A click on the cursor's row assigns it, as Enter does.
            if p.row == i && p.listening.is_none() {
                listen(p);
                Se::Select
            } else {
                (p.row, p.listening) = (i, None);
                Se::Cursor
            }
        }
        Click::Tab(k) => {
            (p.tab, p.listening) = (k, None);
            Se::Cursor
        }
        Click::Assign => {
            listen(p);
            Se::Select
        }
        Click::Clear => {
            p.clear();
            Se::Select
        }
        Click::Options(on, bg, dead) => {
            p.set_options(on, bg, dead);
            Se::Cursor
        }
        Click::Rumble(on) => {
            p.set_rumble(on);
            Se::Cursor
        }
        Click::Defaults => {
            p.defaults();
            Se::Select
        }
        Click::Copy => {
            p.copy();
            Se::Select
        }
        Click::Retail => {
            p.use_retail = true;
            p.note = "Checking compatible retail assignments.".into();
            Se::Select
        }
        Click::Reread => {
            p.reread = true;
            p.note = "Looking for the retail settings again.".into();
            Se::Select
        }
        Click::Close => {
            p.open = false;
            Se::Cancel
        }
    };
    w.sounds.push(sound as u32);
}

pub fn draw(p: &mut Panels, w: &mut World) {
    if !shown(w) {
        return;
    }
    // Over the Settings window it is opened from: when it opens (a click on Settings' Controller button put that one
    // in front), and while a menu column window is shown, since those are raised every frame (Panels::show). Otherwise
    // the order is the clicks', so a prompt can still come in front of it.
    let column = super::COLUMN.iter().any(|c| p.this.contains_key(*c));
    if std::mem::take(&mut w.padcfg.raise) || column {
        p.ctx.move_to_top(egui::LayerId::new(egui::Order::Middle, egui::Id::unique(("modern panel", "controller"))));
    }
    if let Some(c) = window(p, &mut w.padcfg) {
        apply(w, c);
    }
}

/// The modern-shot sample: the default layout, waiting on Movement Up.
pub(super) fn sample(p: &mut Panels) {
    let mut s = PadCfg { open: true, dead: 33, ..Default::default() };
    s.set = Some(super::super::gamepad::settings(&Default::default(), None));
    s.pads = vec!["Xbox Wireless Controller".into()];
    // The live view as the approved mock: A pressed, LT at 70%, the left stick pushed up and right.
    s.live = Some(super::super::gamepad::Pad { buttons: vec![3, 9], axes: [0.46, 0.58, 0.0, 0.0, 0.7, 0.0] });
    s.row = padcfg::rows().position(|r| r.0 == "Movement").unwrap_or(0);
    s.listening = Some(LISTEN);
    s.follow.set(true);
    #[cfg(windows)]
    {
        s.devices.detected = "XInput".into();
        if std::env::var_os("VANA_SHOT_CALIBRATION").is_some() {
            use super::super::devices::{Mode, Raw};
            let r =
                Raw { id: "di:sample".into(), name: "USB controller".into(), kind: Mode::Direct, ..Default::default() };
            s.devices.page = true;
            s.devices.detected = "DirectInput".into();
            s.devices.list.push(r.clone());
            s.devices.raw = Some(r);
            s.pads = vec!["USB controller".into()];
            s.ps = true;
        }
    }
    window(p, &mut s);
}

/// Timeless XI: the live view (modern/padlive.rs) with what the pad is doing: the sticks, the triggers, the dead zone,
/// and what the game reads from it now.
fn live(ui: &mut Ui, m: &super::Modern, p: &PadCfg) {
    ui.horizontal_top(|ui| {
        let timeless = m.theme.timeless();
        let view = super::padlive::View { pad: p.live.as_ref(), dead: p.dead as f32 / 100.0, ps: p.ps, timeless };
        super::padlive::draw(ui, &view, LIVE_W);
        ui.add_space(16.0);
        ui.vertical(|ui| {
            ui.set_width(LIST_W + SIDE_W + 16.0 - LIVE_W - 16.0);
            heading(ui, m, "Live View", true);
            let Some(pad) = &p.live else {
                #[cfg(windows)]
                if p.devices.raw.is_some() && p.devices.detected.ends_with("setup needed") {
                    note(ui, m, "Open Input & calibration and select Calibrate controller.", "focus");
                    return;
                }
                let line = match &p.set {
                    Some(s) if !s.on => "The gamepad is off (Gamepad Options).",
                    _ if p.pads.is_empty() => "Connect a controller, then press any button to see it here.",
                    _ => "Press any button or move a stick to see it here.",
                };
                note(ui, m, line, "muted");
                return;
            };
            ui.ctx().request_repaint();
            let name = p.pads.first().cloned().unwrap_or_else(|| "Your controller".into());
            note(ui, m, &format!("{name} is connected."), "text");
            ui.add_space(6.0);
            let dead = p.dead as f32 / 100.0;
            let stick = |x: f32, y: f32| {
                let past = x.hypot(y) > dead;
                (format!("x {:.0} · y {:.0}", x * 100.0, y * 100.0), if past { "gold" } else { "text" })
            };
            let (ps, (l, lc), (r, rc)) = (p.ps, stick(pad.axes[0], pad.axes[1]), stick(pad.axes[2], pad.axes[3]));
            let (lt, rt) = (super::padlive::trigger(pad, false), super::padlive::trigger(pad, true));
            let triggers = format!(
                "{} {:.0}% · {} {:.0}%",
                if ps { "L2" } else { "LT" },
                lt * 100.0,
                if ps { "R2" } else { "RT" },
                rt * 100.0
            );
            let rows = [
                ("Left stick", l, lc),
                ("Right stick", r, rc),
                ("Triggers", triggers, if lt + rt > 0.02 { "gold" } else { "text" }),
                ("Dead zone", format!("{}%", p.dead), "text"),
            ];
            for (label, value, colour) in rows {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(label).size(m.theme.small).color(m.theme.color("muted")));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(value).size(m.theme.small).color(m.theme.color(colour)));
                    });
                });
            }
            heading(ui, m, "The Game Reads", false);
            let reads = p.reads();
            if reads.is_empty() {
                note(ui, m, "Nothing right now.", "muted");
            } else {
                for r in reads.iter().take(6) {
                    ui.label(egui::RichText::new(*r).size(m.theme.small).color(super::padlive::accent(timeless)));
                }
            }
            if p.swap {
                note(ui, m, "Confirm and Cancel are swapped (Controller Options).", "muted");
            }
        });
    });
}

fn window(p: &mut Panels, s: &mut PadCfg) -> Option<Click> {
    let m = p.m;
    let mut click = None;
    p.panel(
        "controller",
        Some(Title { icon: Some("icons/config"), text: "Controller", note: None, name: false }),
        LIST_W + SIDE_W + 40.0,
        |ui| {
            #[cfg(windows)]
            {
                let d = &mut s.devices;
                if let Some(k) = kit::tab_strip(
                    ui,
                    m,
                    "pad setup pages",
                    &["Button assignments", "Input & calibration  ·  F2"],
                    d.page as usize,
                    true,
                ) {
                    d.page = k == 1;
                    d.wizard = None;
                    d.reset = false;
                    s.listening = None;
                }
                note(ui, m, &format!("Input mode  ·  {}     /     {}", d.store.mode.label(), d.detected), "focus");
            }
            live(ui, m, s);
            #[cfg(windows)]
            if s.devices.page {
                device_panel(ui, m, &mut s.devices);
                return;
            }
            #[cfg(windows)]
            if !s.devices.warning.is_empty() {
                note(ui, m, &s.devices.warning, "tp");
            }
            ui.add_space(8.0);
            ui.horizontal_top(|ui| {
                list(ui, m, s, &mut click);
                ui.add_space(16.0);
                side(ui, m, s, &mut click);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let b = Btn::default();
                if kit::clicked(&kit::button(ui, m, "Close", 90.0, b), b) {
                    click = Some(Click::Close);
                }
                note(
                    ui,
                    m,
                    "Changes apply to Timeless XI only. For incorrect inputs, open Input & calibration.",
                    "muted",
                );
            });
        },
    );
    click
}

#[cfg(windows)]
fn device_panel(ui: &mut Ui, m: &super::Modern, d: &mut super::super::devices::Panel) {
    use super::super::devices::{AXES, LABEL, Mode, Wizard};
    ui.add_space(6.);
    if let Some(raw) = d.raw.as_ref() {
        let keys = raw
            .keys
            .iter()
            .map(|v| match *v {
                128 => "POV right".into(),
                129 => "POV left".into(),
                130 => "POV up".into(),
                131 => "POV down".into(),
                v => format!("#{}", v + 1),
            })
            .collect::<Vec<_>>()
            .join(" ");
        let axes = AXES
            .iter()
            .zip(raw.axes)
            .map(|(name, v)| format!("{name} {:+.0}", v * 100.))
            .collect::<Vec<_>>()
            .join("   ");
        note(ui, m, &format!("{}   ·   Buttons  {}", raw.name, if keys.is_empty() { "—" } else { &keys }), "text");
        note(ui, m, &axes, "muted");
        if let Some(w) = d.wizard.as_mut() {
            if !w.started() {
                heading(ui, m, "Center the sticks", false);
                note(
                    ui,
                    m,
                    "Release both triggers and all buttons. Leave the sticks centered, then choose Begin.",
                    "text",
                );
                note(ui, m, &w.message, "tp");
                match kit::buttons(ui, m, &["Begin", "Cancel"], None, 0, 0) {
                    Some(0) => w.neutral(raw),
                    Some(1) => d.wizard = None,
                    _ => {}
                }
            } else if let Some(step) = w.step() {
                heading(ui, m, &format!("{} of 20   ·   {}", w.index + 1, LABEL[step]), false);
                note(
                    ui,
                    m,
                    "Press or move only this control fully, then release it. Skip a control only if it is missing.",
                    "text",
                );
                note(ui, m, &w.message, "focus");
                match kit::buttons(ui, m, &["Previous", "Skip", "Cancel"], None, 0, u64::from(w.index == 0)) {
                    Some(0) => w.undo(),
                    Some(1) => w.skip(),
                    Some(2) => d.wizard = None,
                    _ => {}
                }
            } else {
                let missing = w.map.0.iter().filter(|b| b.is_none()).count();
                heading(ui, m, "Check the live view above", false);
                note(
                    ui,
                    m,
                    &format!(
                        "Test both sticks, triggers, Start and Select. {missing} skipped controls will be unassigned."
                    ),
                    "text",
                );
                match kit::buttons(ui, m, &["Save profile", "Previous", "Cancel"], None, 0, u64::from(missing == 20)) {
                    Some(0) => {
                        d.store.profiles.entry(raw.id.clone()).or_default().bindings = Some(w.map.clone());
                        d.dirty = true;
                        d.wizard = None;
                        d.status = "Calibration saved for this controller.".into();
                    }
                    Some(1) => w.undo(),
                    Some(2) => d.wizard = None,
                    _ => {}
                }
            }
            return;
        }
    }
    heading(ui, m, "Input mode", false);
    if let Some(k) = kit::buttons(ui, m, &["Automatic", "XInput", "DirectInput"], None, 1 << d.store.mode as u8, 0) {
        d.store.mode = [Mode::Auto, Mode::Xbox, Mode::Direct][k];
        d.store.preferred.clear();
        d.dirty = true;
        d.status.clear();
        d.reset = false;
        return;
    }
    let mut names = vec!["Auto-select controller".to_owned()];
    let mut ids = vec![String::new()];
    for r in &d.list {
        if d.store.mode == Mode::Auto || r.kind == d.store.mode {
            names.push(format!("{} · {}", names.len(), r.name));
            ids.push(r.id.clone());
        }
    }
    if !ids.contains(&d.store.preferred) {
        ids.push(d.store.preferred.clone());
        names.push("Saved controller disconnected".into())
    }
    if let Some(k) = kit::choice(ui, m, &names, ids.iter().position(|id| id == &d.store.preferred).unwrap_or(0), 0) {
        d.store.preferred = ids[k].clone();
        d.dirty = true;
        d.status.clear();
        d.reset = false;
        return;
    }
    if let Some(r) = &d.raw {
        let p = d.store.profiles.entry(r.id.clone()).or_default();
        heading(ui, m, "Button labels", false);
        if let Some(k) = kit::buttons(ui, m, &["Automatic", "Xbox", "PlayStation"], None, 1 << p.layout.min(2), 0) {
            p.layout = k as u8;
            d.dirty = true;
        }
        if r.kind == Mode::Xbox || p.bindings.is_some() {
            let mut values = p.threshold.unwrap_or([0.2; 2]);
            ui.horizontal(|ui| {
                for (i, v) in values.iter_mut().enumerate() {
                    let mut n = (*v * 100.).round() as u32;
                    ui.label(["L2 / LT", "R2 / RT"][i]);
                    if ui.add(egui::Slider::new(&mut n, 5..=95).suffix("%")).changed() {
                        *v = n as f32 / 100.;
                        d.dirty = true;
                    }
                }
            });
            if values != p.threshold.unwrap_or([0.2; 2]) {
                p.threshold = Some(values);
            }
        }
        note(
            ui,
            m,
            if r.kind == Mode::Xbox {
                "XInput profiles follow the Windows slot. Recheck your profile if you switch controllers."
            } else {
                "Calibrate in the mode you use to play. Reconnect your adapter after switching modes."
            },
            "muted",
        );
        if d.reset {
            note(ui, m, "Remove calibration, button assignments and preferences for this controller?", "tp");
            match kit::buttons(ui, m, &["Restore defaults", "Cancel"], None, 0, 0) {
                Some(0) => {
                    d.store.profiles.remove(&r.id);
                    d.dirty = true;
                    d.reset = false;
                    d.status = "Using default settings.".into()
                }
                Some(1) => d.reset = false,
                _ => {}
            }
        } else {
            match kit::buttons(ui, m, &["Calibrate controller", "Reset profile"], None, 0, 0) {
                Some(0) => {
                    d.wizard = Some(Wizard::new(r.id.clone()));
                    d.status.clear()
                }
                Some(1) => d.reset = true,
                _ => {}
            }
        }
    } else {
        note(
            ui,
            m,
            "Connect a controller and enable Gamepad in Button assignments. If your adapter has a mode switch, select the same mode here.",
            "muted",
        );
    }
    if !d.warning.is_empty() {
        note(ui, m, &d.warning, "tp")
    }
    if !d.status.is_empty() {
        note(ui, m, &d.status, "focus")
    }
}
