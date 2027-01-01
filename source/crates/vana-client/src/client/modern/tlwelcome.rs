//! Timeless XI: the Welcome Back card and the Alpha Tester window (owner 2026-12-12; design canvas "Login HUD").
//! The card: what happened while the player was away, one row per system, the Auction House's sales in a gold block
//! of their own, the server message as a banner when it is new. Got it, its X, Escape or the controller's cancel
//! button closes it; !welcome brings it back. The tester window: the alpha commands, a click runs one (!bug opens the
//! report form), !bug list's open count and !unstuck's cooldown beside them; full brightness for 15 s after login, then
//! dimmed like the chat window until the pointer is over it; folds to a pill; Hide takes it away until this
//! character logs in again (!tester brings it back). Both in the Modern and Timeless interfaces (Classic prints the
//! card's lines to chat). The data: client/timeless/welcome.rs.

use super::super::padnav::{PadClick, Panel::Welcome};
use std::time::Instant;

use super::super::World;
use super::super::textcmd::{self, Mode};
use super::super::timeless::welcome;
use super::{Panels, Show, Title};
use egui::{Align, Color32, FontId, Layout, RichText, Sense, vec2};

/// The tester window's commands: the command, what it does.
use super::super::tool_button::{Icon, compact_button as button};
const COMMANDS: [(&str, &str); 6] = [
    ("!bug", "Report a bug"),
    ("!bug list", "Your reports"),
    ("!where", "Your position"),
    ("!build", "Server build"),
    ("!unstuck", "Unstuck · Home point"),
    ("!debuginfo", "Debug details"),
];

/// The card's and the window's widths.
const CARD_W: f32 = 620.0;
const TESTER_W: f32 = 268.0;

pub(super) fn draw(p: &mut Panels, w: &mut World) {
    if !w.modern || !w.in_scene() {
        return;
    }
    card(p, w);
    tester(p, w);
}

fn card(p: &mut Panels, w: &mut World) {
    let Some(c) = w.welcome.card.clone() else { return };
    // An interaction with the envoy must not also activate Show on map
    // behind the conversation. Keep normal Welcome controls everywhere else.
    if matches!(w.pos_zone, 232 | 236 | 240)
        && w.target.and_then(|id| w.entities.get(&id)).is_some_and(|e| e.name == "Meridian Envoy")
        && p.ctx.input(|i| i.key_pressed(egui::Key::Enter))
    {
        w.welcome.dismiss();
        return;
    }
    let mut action = None;
    let active = super::tlguide::mapped(w).filter(|s|!s.text.is_empty());
    let line = active.map(|s|super::tlguide::step_line(p,w,s).0);
    let timeless = p.m.theme.timeless();
    let milestone=w.tlmap.book.last_completed().map(|s|format!("Last completed step · {s}"))
        .or_else(||w.tlmap.book.familiar_zone().map(|z|format!("A familiar stop · {}",super::tlmap::zone_name(p,w,z))));
    let close = card_panel(p, &c, &mut action, line.as_deref(), milestone.as_deref(), |cmd| {
        if cmd=="mission_map" {return timeless && active.is_some() && super::tlguide::pin(w).is_some();}
        super::super::getting_started::loaded(w, cmd)
    });
    if let Some(cmd) = action {
        w.welcome.dismiss();
        if cmd=="mission_map" {
            if super::tlguide::pin(w).is_some() {super::tlmap::open_mission(w);}
        } else {textcmd::run(w,cmd,Mode::Internal);}
        return;
    }
    // Escape closes it when nothing else has the keys.
    let escape = p.ctx.input(|i| i.key_pressed(egui::Key::Escape))
        && !w.typing
        && w.menu.is_none()
        && w.config.is_none()
        && w.settings.is_none();
    if close || escape {
        w.welcome.dismiss();
    }
}

/// The card; true when Got it or its X was clicked.
fn card_panel(p: &mut Panels, c: &welcome::Card, action: &mut Option<&'static str>, goal: Option<&str>, milestone: Option<&str>, available: impl Fn(&str) -> bool) -> bool {
    let m = p.m;
    let (text, muted, focus, gold) = (m.theme.color("text"), m.theme.color("muted"), m.theme.color("focus"), m.theme.color("tp"));
    let small = m.theme.small;
    let title = if !c.name.is_empty() && matches!(c.kind.as_str(),"again"|"quick"|"back") {
        format!("Welcome back, {}", c.name)
    } else { c.title() };
    let sub = c.subtitle();
    let mut close = false;
    let show = Show {
        title: Some(Title { icon: None, text: &title, note: None, name: false }),
        size: vec2(CARD_W, 0.0),
        close: Some(true),
        ..Default::default()
    };
    p.show("tl_welcome", show, |ui, _| {
        ui.set_width(CARD_W - 8.0);
        if let Some(s) = &sub {
            ui.label(RichText::new(s).size(small).color(muted));
            ui.add_space(6.0);
        }
        // A sale-only card has no goal section. Always show the total before expanding.
        if let Some(s) = &c.sales {
            ui.label(RichText::new(format!("Auction House · {} sold · {} gil", s.count, s.total)).color(gold).strong());
            ui.add_space(5.);
        }
        if c.kind == "first" {
            ui.label("The Getting Started guide opens when you close this window. Revisit it from the hourglass.");
        } else if matches!(c.kind.as_str(),"back"|"again"|"quick") {
            if let Some(line)=milestone {
                ui.label(RichText::new(line).color(focus).size(m.theme.ui));
                ui.add_space(5.);
            }
            ui.separator();
            let current = goal.or_else(||c.rows.iter().find(|r|r.label=="Mission goal").map(|r|r.text.as_str()));
            ui.label(RichText::new(if current.is_some(){"Continue your last goal"}else{"Choose your next adventure"}).strong().color(m.theme.color("gold")));
            if let Some(goal)=current {ui.label(goal);}
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui|{
            if available("mission_map") && (button(ui, Some(m), Icon::Map,"Show on map","",None).pad_click(Welcome)
                || (ui.input(|i|i.key_pressed(egui::Key::Enter)) && ui.ctx().memory(|mem|mem.focused().is_none()) && !ui.ctx().egui_wants_keyboard_input())) {
                *action=Some("mission_map");
            }
                for (icon, label, cmd, hint) in [
                    (Icon::Journal, "Journal", "/journal", "/journal"),
                    (Icon::Journey, "Adventurer’s Journey", "/journey", "/journey"),

                ] {
                    if available(cmd) && button(ui, Some(m), icon, label, hint, None).pad_click(Welcome) { *action = Some(cmd); }
                }
            });
            ui.add_space(8.);
        }
        // The server message, new to this character.
        if !c.banner.is_empty() {
            boxed(ui, focus, |ui| {
                for l in &c.banner {
                    ui.label(RichText::new(l).size(m.theme.ui).color(text));
                }
            });
            ui.add_space(8.0);
        }
        if c.sales.is_some() || c.rows.iter().any(|r|r.label!="Mission goal") {
        let label = if c.sales.is_some() { "Updates and auction sales" } else { "Updates" };
        egui::CollapsingHeader::new(label).default_open(c.kind == "sales").show(ui, |ui| {
        // The Auction House's sales.
        if let Some(s) = &c.sales {
            boxed(ui, gold, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("AUCTION HOUSE").size(small).strong().color(gold));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let n = if s.count == 1 { "1 sold".to_string() } else { format!("{} sold", s.count) };
                        ui.label(RichText::new(format!("{n} · {} gil", s.total)).size(small).strong().color(gold));
                    });
                });
                for x in &s.list {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(RichText::new(capital(&x.what)).size(m.theme.ui).color(text));
                        ui.label(RichText::new("for").size(m.theme.ui).color(muted));
                        ui.label(RichText::new(format!("{} gil", x.price)).size(m.theme.ui).color(text));
                        ui.label(RichText::new(format!("to {}", x.buyer)).size(m.theme.ui).color(muted));
                    });
                }
                if s.more > 0 {
                    ui.label(RichText::new(format!("and {} more", s.more)).size(small).color(muted));
                }
            });
            ui.add_space(6.0);
        }
        // One row per system.
        if c.rows.is_empty() && c.sales.is_none() && c.banner.is_empty() {
            ui.label(RichText::new("All quiet. Nothing is waiting for you.").size(m.theme.ui).color(muted));
        }
        for r in c.rows.iter().filter(|r|r.label!="Mission goal") {
            ui.horizontal_top(|ui| {
                column(ui, 96.0, RichText::new(r.label.to_uppercase()).size(small).strong().color(focus));
                // Only locally defined actions may run. Other server text is informational.
                let link = match r.cmd.as_str() {
                    "!craft" => Some((Icon::Artisan, "Artisan", "//artisan", "/artisan")),
                    "!journal" => Some((Icon::Journal, "Journal", "//ql", "/ql")),
                    "!companion status" => Some((Icon::Companions, "Party", "//cmgr party", "/cmgr party")),
                    _ => None,
                }.filter(|(_, _, cmd, _)| available(cmd));
                let cmd_w = if r.cmd.is_empty() { 0.0 } else { 104.0 };
                let text_w = (ui.available_width() - cmd_w - 8.0).max(120.0);
                ui.allocate_ui_with_layout(vec2(text_w, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(text_w);
                    ui.add(egui::Label::new(RichText::new(&r.text).size(m.theme.ui).color(text)).wrap());
                });
                if !r.cmd.is_empty() {
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if let Some((icon, label, cmd, hint)) = link {
                            if button(ui, super::pewter::active(Some(m),true), icon, label, hint, None).pad_click(Welcome) { *action = Some(cmd); }
                        } else if r.cmd.starts_with(['!', '/']) {
                            ui.weak("Shortcut").on_hover_text(&r.cmd);
                        } else {
                            ui.add(egui::Label::new(RichText::new(&r.cmd).size(small).color(muted)).truncate());
                        }
                    });
                }
            });
            let y = ui.cursor().top() + 2.0;
            let x = ui.max_rect().x_range();
            ui.painter().hline(x, y, egui::Stroke::new(1.0, m.theme.color("bronze").gamma_multiply(0.3)));
            ui.add_space(5.0);
        }
        });
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Reopen from the hourglass → Server → Welcome").size(small).color(muted))
                .on_hover_text("Shortcut: !welcome");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("Got it").size(m.theme.ui))).pad_click(Welcome) {
                    close = true;
                }
            });
        });
    });
    close || p.m.take_closed("tl_welcome")
}

/// A label in a column `width` wide, at its left.
fn column(ui: &mut egui::Ui, width: f32, text: RichText) {
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::left_to_right(Align::Min), |ui| {
        ui.set_width(width);
        ui.label(text);
    });
}

/// A tinted box with a hairline edge in `colour` (the card's banner and sales blocks).
fn boxed(ui: &mut egui::Ui, colour: Color32, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(colour.gamma_multiply(0.08))
        .stroke(egui::Stroke::new(1.0, colour.gamma_multiply(0.45)))
        .corner_radius(if super::timeless_now(){2.0}else{3.0})
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

/// "stack of 12 Cotton Cloth" -> "Stack of 12 Cotton Cloth".
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

fn tester(p: &mut Panels, w: &mut World) {
    let t = &w.welcome.tester;
    if !t.on || t.hidden {
        return;
    }
    let now = Instant::now();
    // The pointer over it wakes it (and keeps it awake); it dims 15 s after.
    let hover = p.ctx.input(|i| i.pointer.hover_pos()).is_some_and(|at| t.rect.is_some_and(|r| r.contains(at)));
    if hover || t.woke.is_none() {
        w.welcome.tester.woke = Some(now);
    }
    let out = tester_panel(p, &w.welcome.tester, now);
    w.welcome.tester.rect = out.rect;
    if out.hide || out.fold || out.cancel_home || out.run.is_some() {
        w.welcome.tester.confirm_home_until = None;
    } else if out.ask_home {
        w.welcome.tester.confirm_home_until = Some(now + std::time::Duration::from_secs(15));
    }
    if out.fold {
        let t = &mut w.welcome.tester;
        t.folded = !t.folded;
        t.woke = Some(now);
    }
    if out.hide {
        w.welcome.tester.hidden = true;
        welcome::print(
            w,
            vec!["The Alpha Tester window is hidden until you log in again. Type !tester to bring it back sooner.".into()],
        );
    }
    match out.run {
        Some("!bug") => super::super::report_ui::begin(w),
        Some(cmd) => textcmd::run(w, &format!("/say {cmd}"), Mode::Internal),
        None => {}
    }
}

/// What the tester window's clicks asked for.
#[derive(Default)]
struct TesterOut {
    rect: Option<egui::Rect>,
    run: Option<&'static str>,
    fold: bool,
    hide: bool,
    ask_home: bool,
    cancel_home: bool,
}

fn tester_panel(p: &mut Panels, t: &welcome::Tester, now: Instant) -> TesterOut {
    let alpha = t.alpha(now);
    let folded = t.folded;
    let notes: Vec<Option<String>> = COMMANDS
        .iter()
        .map(|(c, _)| match *c {
            "!bug" => Some("Open form".into()),
            "!bug list" if t.bugs > 0 => Some(format!("{} open", t.bugs)),
            "!unstuck" => Some(t.unstuck_note(now).unwrap_or_else(|| "Ready".into())),
            _ => None,
        })
        .collect();
    let ready = t.unstuck_note(now).is_none();
    let confirming = ready && t.confirm_home_until.is_some_and(|until| now < until);
    let mut ask_home = false;
    let mut cancel_home = false;
    let m = p.m;
    let (text, muted, gold, title_c) = (m.theme.color("text"), m.theme.color("muted"), m.theme.color("tp"), m.theme.color("gold"));
    let small = m.theme.small;
    let title_font = FontId::new(m.theme.ui * 1.02, super::menu_family());
    let mut run: Option<&'static str> = None;
    let (mut fold, mut hide) = (false, false);
    let width = if folded { 0.0 } else { TESTER_W };
    let show = Show { size: vec2(width, 0.0), alpha, close: Some(false), ..Default::default() };
    let rect = p.show("tl_tester", show, |ui, _| {
        // Dimmed: the words fade with the frame (the panel's alpha fades only its frame).
        ui.multiply_opacity(alpha);
        if folded {
            let r = ui.horizontal(|ui| {
                ui.label(RichText::new("ALPHA TESTER").font(title_font.clone()).color(title_c));
                ui.label(RichText::new(format!("{} actions", COMMANDS.len())).size(small).color(gold));
            });
            if ui.interact(r.response.rect, ui.auto_id_with("tester pill"), Sense::click()).clicked() {
                fold = true;
            }
            return;
        }
        ui.set_width(TESTER_W - 8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("ALPHA TESTER").font(title_font.clone()).color(title_c));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // The fold arrow, drawn (no font has to have it).
                let (r, resp) = ui.allocate_exact_size(vec2(22.0, 20.0), Sense::click());
                let c = if resp.hovered() { text } else { muted };
                let (x, y) = (r.center().x, r.center().y);
                ui.painter().line(
                    vec![egui::pos2(x - 5.0, y - 2.5), egui::pos2(x, y + 2.5), egui::pos2(x + 5.0, y - 2.5)],
                    egui::Stroke::new(1.5, c),
                );
                if resp.on_hover_text("Fold").clicked() {
                    fold = true;
                }
            });
        });
        if super::timeless_now() {
            super::title_rule(ui, m, super::TL_MARGIN);
        } else {
            ui.separator();
        }
        for (i, (cmd, what)) in COMMANDS.iter().enumerate() {
            let row = ui.horizontal(|ui| {
                ui.label(RichText::new(*what).size(m.theme.ui).strong().color(text));
                if let Some(n) = &notes[i] {
                    let c = if *cmd == "!unstuck" && ready { gold } else { muted };
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(n).size(small).color(c));
                    });
                }
            });
            let resp = ui.interact(row.response.rect, ui.auto_id_with(("tester row", i)), Sense::click())
                .on_hover_text(format!("Shortcut: {cmd}"));
            if resp.hovered() {
                ui.painter().rect_filled(row.response.rect.expand(2.0), 2.0, m.theme.color("focus").gamma_multiply(0.12));
            }
            if resp.clicked() {
                if *cmd == "!unstuck" {
                    ask_home = ready && !confirming;
                    cancel_home = confirming;
                } else {
                    run = Some(cmd);
                }
            }
        }
        ui.add_space(4.0);
        if confirming {
            ui.label(RichText::new("Return to your Home Point? This logs your position and starts a five-minute cooldown.").size(small).color(text));
            ui.horizontal_wrapped(|ui| {
                if ui.button("Cancel").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancel_home = true;
                } else if ui.button("Return home").clicked() {
                    run = Some("!unstuck");
                }
            });
        } else if super::super::recovery::active() {
            ui.label(RichText::new("Recovery mode · Optional mods are off. Stuck in scenery? Choose Unstuck to return home.").size(small).color(muted));
        } else {
            ui.label(RichText::new("Choose an action. Hover for its chat shortcut.").size(small).color(muted));
        }
        // Hide: a small boxed button at the bottom right (owner 2026-12-13; it was "Hide For Now" in the title row).
        ui.add_space(4.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            let hide_btn = egui::Button::new(RichText::new("Hide").size(small).color(text))
                .fill(Color32::from_white_alpha(10))
                .stroke(egui::Stroke::new(1.0, muted.gamma_multiply(0.7)))
                .corner_radius(if super::timeless_now(){2.0}else{3.0})
                .min_size(vec2(40.0, 18.0));
            if ui.add(hide_btn).on_hover_text("Hidden until you log in again (!tester shows it)").clicked() {
                hide = true;
            }
        });
    });
    TesterOut { rect, run, fold, hide, ask_home, cancel_home }
}

/// `vana-client modern-shot --welcome`: the card as the canvas's mock (a day away, three sales, seven rows, the alpha
/// banner) and the tester window open (awake); `dim`: the window as it is 15 s on.
pub(super) fn sample(p: &mut Panels, dim: bool) {
    let row = |label: &str, text: &str, cmd: &str| welcome::Row { label: label.into(), text: text.into(), cmd: cmd.into() };
    let sale = |what: &str, price: &str, buyer: &str| welcome::Sale { what: what.into(), price: price.into(), buyer: buyer.into() };
    let c = welcome::Card {
        kind: "back".into(),
        away: 108_000,
        name: "Koru".into(),
        alpha: true,
        rows: vec![
            row("Errands", "Brokk is back from an errand with their finds; still out: Kupipi (back in 42m).", ""),
            row("Guild Hall", "Ready to collect: Mythril Sword from Brannoc; 1 still being made.", "Lower Jeuno"),
            row("Chocobo", "Mocha has 4 days to tell you about at the Bastok stable.", "!chocobo"),
            row("Garden", "2 ready to harvest.", "!garden pots"),
            row("Expedition", "#14 is in Davoi, 62% chance of success, back in 48 minutes.", "!expedition"),
            row("Crafting", "You feel rested, 24 synths with better skill-up odds.", "!craft"),
            row("Journal", "1 quest in progress on this job.", "!journal"),
        ],
        sales: Some(welcome::Sales {
            count: 3,
            total: "48,200".into(),
            list: vec![
                sale("Mythril Sword", "32,000", "Raven"),
                sale("stack of 12 Cotton Cloth", "9,600", "Lenon"),
                sale("stack of 12 Fire Crystal", "6,600", "Shantotto"),
            ],
            more: 0,
        }),
        banner: vec![],
    };
    card_panel(p, &c, &mut None, None, None, |cmd| cmd!="mission_map");
    let now = Instant::now();
    let t = welcome::Tester {
        on: true,
        bugs: 2,
        unstuck_ready: Some(now + std::time::Duration::from_secs(252)),
        woke: (!dim).then_some(now),
        ..Default::default()
    };
    tester_panel(p, &t, now);
}
