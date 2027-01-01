//! The modern chat window: the log's lines in their colours (in-line codes applied as the font does), filter tabs,
//! timestamps as the log has them, the chat line while typing, the Enter key cap while a message waits for a key, and
//! its settings (the font size) behind the button at the tabs' right. It grows and shrinks by the retail log's rule
//! (logwin::LogAnim) on its rows.

use super::super::combat::{is_battle, is_quiet};
use super::super::{World, cfgapply, event, fep};
use super::{Modern, Panels, Show, chatlook, chatsel, paint};
use crate::dat::font::{CODE_BASE, code_table};
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Id, Order, Rect, Sense, Ui, Vec2, pos2, vec2};
use std::sync::OnceLock;

/// The tabs: retail's full log's (FUN_10138700 / FUN_101299f0; MODLOG "The full log's tabs"): every line, then each
/// channel's chat modes, our echo with the others' (Shout with Yell, Party with the trusts').
pub const TABS: [(&str, &[u8]); 11] = [
    ("All", &[]),
    ("Say", &[1, 9]),
    ("Tell", &[4, 12]),
    ("Party", &[5, 13, 0xd2]),
    ("Linkshell", &[6, 14]),
    ("Linkshell 2", &[0xd5, 0xd6]),
    ("Assist E", &[0xdd, 0xde]),
    ("Assist J", &[0xdb, 0xdc]),
    ("Unity", &[0xd3, 0xd4]),
    ("Shout", &[2, 10, 3, 11]),
    // Ours: the battle messages alone (BattleMod / rChat style; not retail).
    ("Battle", &[]),
];
const BATTLE_TAB: u8 = 10;
const TELL_TAB: u8 = 2;

/// Whether tab `i` is in the tab row: All always, the others unless the settings hide them (by name).
fn tab_shown(hidden: &[String], i: usize) -> bool {
    i == 0 || TABS.get(i).is_some_and(|t| !hidden.iter().any(|h| h == t.0))
}

/// The tabs that fit in `room` from their widths (index, width), in order, 3 apart; the open tab always among them
/// (the ones before it give way from the end).
fn fitting(tabs: &[(usize, f32)], open: usize, room: f32) -> Vec<(usize, f32)> {
    let mut out: Vec<(usize, f32)> = Vec::new();
    let mut x = 0.0;
    for &(i, w) in tabs {
        if x + w > room {
            break;
        }
        out.push((i, w));
        x += w + 3.0;
    }
    if !out.iter().any(|t| t.0 == open)
        && let Some(&t) = tabs.iter().find(|t| t.0 == open)
    {
        while !out.is_empty() && out.iter().map(|t| t.1 + 3.0).sum::<f32>() + t.1 > room {
            out.pop();
        }
        out.push(t);
    }
    out
}

/// A line of this mode shows on tab `tab`; All leaves the battle lines out when `battle_in_all` is off.
fn shows(tab: u8, mode: u16, battle_in_all: bool) -> bool {
    match tab {
        0 => (battle_in_all || !is_battle(mode)) && !is_quiet(mode),
        BATTLE_TAB => is_battle(mode),
        _ => TABS.get(tab as usize).is_some_and(|t| mode < 0x100 && t.1.contains(&(mode as u8))),
    }
}
/// Lines kept in the window's scroll.
const KEEP: usize = 300;

fn reading_end(back: usize, mark: Option<usize>, base: usize, end: usize) -> Option<usize> {
    (back != 0).then(|| mark.filter(|&k| k > base && k <= end).unwrap_or(end))
}

#[test]
fn reading_anchor_survives_new_messages_and_resets_at_bottom() {
    let end = reading_end(8, None, 3, 50);
    assert_eq!(reading_end(8, end, 5, 95), Some(50));
    assert_eq!(reading_end(8, end, 52, 95), Some(95));
    assert_eq!(reading_end(0, end, 5, 95), None);
    assert_eq!(stamp_of((0,false), [15,4,8], true), "");
    assert_eq!(stamp_of((1,false), [15,4,8], true), "[03:04] ");
    assert_eq!(stamp_of((2,false), [15,4,8], true), "[03:04:08] ");
}
/// The default room: most of the screen's width (the user's arrangement), eight or nine lines.
fn default_room(ctx: &egui::Context) -> Vec2 {
    vec2(ctx.content_rect().width() * 0.8715, 174.0)
}

/// Timeless XI: the chat window's default room in the Timeless interface: as wide as its tab row needs (the settings
/// button, 4, then the tabs shown, 3 apart), so its right edge stands just past the last tab. Elsewhere, or once
/// resized, as before.
fn room_default(p: &Panels) -> Vec2 {
    let base = default_room(p.ctx);
    if !p.m.theme.timeless() {
        return base;
    }
    let font = FontId::proportional(p.m.theme.small);
    let widths: Vec<f32> = (0..TABS.len())
        .filter(|&i| tab_shown(p.chat_hidden, i))
        .map(|i| {
            let tw =
                p.ctx.fonts_mut(|f| f.layout_no_wrap(TABS[i].0.to_string(), font.clone(), Color32::WHITE).size().x);
            (tw + 2.0 * super::tabs::PAD).max(56.0)
        })
        .collect();
    let row = widths.iter().sum::<f32>() + 3.0 * widths.len().saturating_sub(1) as f32;
    // The settings button before the tabs (the row's height, 4 after it) and a hair of slack so rounding keeps every tab.
    vec2((TAB_H + 4.0 + row + 2.0).min(base.x), base.y)
}
/// The font sizes the settings offer.
const FONT_SIZES: std::ops::RangeInclusive<f32> = 10.0..=32.0;
/// The tab row's height and the gap under it.
const TAB_H: f32 = 26.0;
/// Timeless XI: the channel tab's height. It hangs under the chat line, in the window's bottom padding, so the line
/// stays where it was and the newest chat above it stays clear (owner 2026-12-11).
const UNDER: f32 = 18.0;
const GAP: f32 = 4.0;

/// An FFXI colour (b, g, r, a at 0x80 = 1.0).
pub fn colour(c: [u8; 4]) -> Color32 {
    let k = |v: u8| (v as u32 * 2).min(255) as u8;
    Color32::from_rgba_unmultiplied(k(c[2]), k(c[1]), k(c[0]), k(c[3]))
}

/// The colours of `1e 00..10` (FFXiMain's table; 0 = the line's).
fn codes() -> &'static [u32; 17] {
    static T: OnceLock<[u32; 17]> = OnceLock::new();
    T.get_or_init(|| {
        let dll = std::fs::read(crate::dat::ffximain(&crate::config::Config::load().ffxi_dir())).unwrap_or_default();
        crate::dat::tables::code_colours(&dll).unwrap_or_default()
    })
}

/// The space a chat icon takes in a laid-out line.
const ICON_SPACE: &str = "\u{2003}";

/// A line's chat icons over the spaces line_job left for them, in order.
fn icons(painter: &egui::Painter, m: &Modern, line: &str, g: &egui::Galley, at: egui::Pos2) {
    let ks: Vec<usize> = line.chars().filter_map(super::super::chaticons::index).collect();
    if ks.is_empty() {
        return;
    }
    let spaces = g.text().chars().enumerate().filter(|(_, c)| *c == '\u{2003}').map(|(i, _)| i);
    for (k, i) in ks.into_iter().zip(spaces) {
        let r = g.pos_from_cursor(egui::text::CCursor::new(i));
        let h = r.height() * 0.9;
        let Some(t) = m.chat_icon(painter.ctx(), k) else { continue };
        let (w, ih) = super::super::chaticons::get(k).map_or((1, 1), |(w, h, _)| (w, h.max(1)));
        let rect =
            Rect::from_min_size(pos2(at.x + r.min.x, at.y + r.center().y - h / 2.0), vec2(h * w as f32 / ih as f32, h));
        painter.image(t, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
}

/// A log line as coloured runs after its timestamp: `1e xx` sets the colour (the 17-entry table below 0x11, the colour
/// ids above, 0 the line's), `1f xx` a mode's colour; the auto-translate brackets are green / red braces.
pub fn line_job(stamp: (&str, Color32), line: &str, base: [u8; 4], font: &FontId, wrap: f32) -> LayoutJob {
    styled_job(stamp, line, base, font, wrap, &chatlook::Look { scale: 1.0, ..Default::default() })
}

/// Timeless XI: line_job with the line's look (chatlook.rs): its size, the battle lines' grey, the speaker in bold.
/// The text is line_job's char for char (a selection counts the same chars).
pub fn styled_job(
    stamp: (&str, Color32),
    line: &str,
    base: [u8; 4],
    font: &FontId,
    wrap: f32,
    look: &chatlook::Look,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    // Very narrow logs can leave little room after badges and the timestamp.
    job.wrap.max_width = wrap.max(1.0);
    job.wrap.break_anywhere = wrap < 220.0 && !line.contains(char::is_whitespace);
    let scale = if look.scale > 0.0 { look.scale } else { 1.0 };
    // Timeless XI: the lines that matter (full-size ones) a point over the chosen size, the quieter ones (battle
    // filler, emotes, LS2) at their share of it, so the two stay apart at any font size (owner 2026-12-11).
    let lift = if scale >= 1.0 { 1.0 } else { 0.0 };
    let font = &FontId::new(font.size * scale + lift, font.family.clone());
    let bold = chatlook::strong(font.size);
    // The timestamp in the monospace face (its digits keep their columns), a little smaller to sit with the text.
    if !stamp.0.is_empty() {
        job.append(stamp.0, 0.0, TextFormat::simple(FontId::monospace(font.size * 0.9), stamp.1));
    }
    let mut cur = base;
    let mut run = String::new();
    let mut in_name = false;
    let paint = |c: [u8; 4]| if look.grey { chatlook::GREY } else { colour(c) };
    let flush = |job: &mut LayoutJob, run: &mut String, c: [u8; 4], name: bool| {
        if !run.is_empty() {
            let f = if name { bold.clone() } else { font.clone() };
            // The speaker a shade brighter than their words.
            let col = if name { paint(c).lerp_to_gamma(Color32::WHITE, 0.25) } else { paint(c) };
            job.append(run, 0.0, TextFormat::simple(f, col));
            run.clear();
        }
    };
    for (i, ch) in line.chars().enumerate() {
        let name = look.speaker.is_some_and(|(a, b)| (a..b).contains(&i));
        if name != in_name {
            flush(&mut job, &mut run, cur, in_name);
            in_name = name;
        }
        let cp = ch as u32;
        if (CODE_BASE..CODE_BASE + 0x200).contains(&cp) {
            flush(&mut job, &mut run, cur, in_name);
            let (kind, xx) = (((cp - CODE_BASE) >> 8) as usize, ((cp - CODE_BASE) & 0xff) as usize);
            let c = match (kind, xx) {
                (0, 0..0x11) => codes()[xx].to_le_bytes(),
                _ => code_table(kind, xx),
            };
            cur = if kind == 0 && c == [0; 4] { base } else { [c[0], c[1], c[2], base[3]] };
            continue;
        }
        match ch {
            '\u{E008}' | '\u{E009}' => {
                flush(&mut job, &mut run, cur, in_name);
                let (t, c) = if ch == '\u{E008}' {
                    ("{", Color32::from_rgb(0x50, 0xd0, 0x50))
                } else {
                    ("}", Color32::from_rgb(0xe0, 0x50, 0x50))
                };
                job.append(t, 0.0, TextFormat::simple(font.clone(), c));
            }
            // A mod's chat icon: an em space it is painted over (icons below).
            c if super::super::chaticons::index(c).is_some() => {
                flush(&mut job, &mut run, cur, in_name);
                job.append(ICON_SPACE, 0.0, TextFormat::simple(font.clone(), Color32::TRANSPARENT));
            }
            // The game's glyphs as Unicode; the other private-use characters have no face here.
            c => run.extend(crate::dat::font::plain_char(c)),
        }
    }
    flush(&mut job, &mut run, cur, in_name);
    job
}

/// The tab row at the window's fade, the settings button at its right (Timeless XI: at its left, before All): the
/// button's rect and whether it was clicked. The tabs the settings hide are left out, and those past the row's end too
/// (the open one stays).
fn tabs(ui: &mut Ui, m: &Modern, alpha: f32, unread: &[u32; 11], hidden: &[String]) -> (Rect, bool) {
    let tab = m.chat_tab.get();
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), TAB_H), Sense::hover());
    let font = FontId::proportional(m.theme.small);
    let gear_left = m.theme.timeless();
    let start = if gear_left { row.min.x + row.height() + 4.0 } else { row.min.x };
    let mut x = start;
    // The tabs on a baseline up to the settings button (or the row's end); the open one painted last, over it.
    let end = if gear_left { row.max.x } else { row.max.x - row.height() - 4.0 };
    super::tabs::baseline(
        ui.painter(),
        m,
        Rect::from_min_max(pos2(start, row.min.y), pos2(end, row.min.y + super::tabs::H)),
        alpha,
    );
    let widths: Vec<(usize, f32)> = (0..TABS.len())
        .filter(|&i| tab_shown(hidden, i))
        .map(|i| (i, super::tabs::width(ui, TABS[i].0, &font, 56.0)))
        .collect();
    let mut open_tab = None;
    for (i, w) in fitting(&widths, tab as usize, end - start) {
        let name = TABS[i].0;
        let r = Rect::from_min_size(pos2(x, row.min.y), vec2(w, super::tabs::H));
        x = r.max.x + 3.0;
        let resp = ui.interact(r, ui.scope_id().with(("chat tab", i)), Sense::click());
        let state = super::tabs::State { open: i == tab as usize, hover: resp.hovered(), cursor: false };
        if state.open {
            open_tab = Some((r, name));
        } else {
            super::tabs::paint(ui.painter(), m, r, name, &font, state, alpha);
        }
        // New lines since the tab was last shown: a count on its corner.
        if let Some(&k) = unread.get(i).filter(|&&k| k > 0 && (i != tab as usize || i == TELL_TAB as usize)) {
            let text = if k > 9 { "9+".to_string() } else { k.to_string() };
            let f = FontId::proportional(m.theme.small * 0.8);
            let tw = ui.fonts_mut(|fs| fs.layout_no_wrap(text.clone(), f.clone(), Color32::WHITE).size().x);
            let b = Rect::from_center_size(pos2(r.max.x - 5.0, r.min.y + 3.0), vec2((tw + 8.0).max(15.0), 15.0));
            // Timeless XI: in the channel's colour; a tell's glows.
            let bc = chatlook::tab_colour(m, i);
            if i == 2 {
                let t = ui.ctx().input(|inp| inp.time) as f32;
                let glow = 0.35 + 0.25 * (t * 3.0).sin();
                ui.painter().rect_filled(b.expand(3.0), 10.0, bc.gamma_multiply(glow * alpha * 0.5));
                ui.ctx().request_repaint();
            }
            ui.painter().rect_filled(b, 7.5, bc.gamma_multiply(alpha));
            ui.painter().text(
                b.center(),
                egui::Align2::CENTER_CENTER,
                text,
                f,
                Color32::from_rgb(0x18, 0x14, 0x0c).gamma_multiply(alpha),
            );
        }
        if resp.clicked() {
            if i != tab as usize {
                m.chat_back.set(0);
                m.log_sel.borrow_mut().take();
                m.chat_poke.set(true);
            }
            m.chat_tab.set(i as u8);
        }
    }
    if let Some((r, name)) = open_tab {
        super::tabs::paint(
            ui.painter(),
            m,
            r,
            name,
            &font,
            super::tabs::State { open: true, ..Default::default() },
            alpha,
        );
    }
    let gx = if gear_left { row.min.x } else { row.max.x - row.height() };
    let g = Rect::from_min_size(pos2(gx, row.min.y), Vec2::splat(row.height()));
    if alpha > 0.05 && ui.is_rect_visible(g) {
        super::super::getting_started::target(ui.ctx(), 2, g);
    }
    let resp = ui.interact(g, ui.scope_id().with("chat settings"), Sense::click());
    if let Some(s) = m.art.sprite("icons/settings") {
        let open = m.chat_settings.get();
        let c = if resp.hovered() || open { Color32::WHITE } else { Color32::from_gray(205) };
        ui.painter().add(paint::image(&s, g.min, g.width(), c.gamma_multiply(alpha)));
    }
    m.tip(ui, g, "Chat settings", "The font size, battle lines in All, their condensing, and which tabs show.");
    (g, resp.clicked())
}

/// The settings by the button (`at`, on the screen): the font size, - and +, the battle lines on All, their condensing,
/// the tabs shown (All always). Closed by the button or a click elsewhere; true when one changed.
pub(super) type Profiles=std::collections::BTreeMap<String,(f32,bool,bool,Vec<String>)>;
fn settings(
    profiles: &mut Profiles,
    ctx: &egui::Context,
    m: &Modern,
    at: Rect,
    size: &mut f32,
    battle_in_all: &mut bool,
    condense: &mut bool,
    hidden: &mut Vec<String>,
) -> bool {
    let mut changed = false;
    // Below the button, or above it when the chat window sits in the screen's lower half.
    let up = at.center().y > ctx.content_rect().center().y;
    let (pivot, y) =
        if up { (egui::Align2::RIGHT_BOTTOM, at.min.y - 6.0) } else { (egui::Align2::RIGHT_TOP, at.max.y + 6.0) };
    // Timeless XI: the button stands at the row's left, so the settings open rightward from its left edge.
    let (pivot, x) =
        if m.theme.timeless() { (egui::Align2([egui::Align::Min, pivot.y()]), at.min.x) } else { (pivot, at.max.x) };
    let shown = egui::Area::new(Id::unique("modern chat settings"))
        .order(Order::Foreground)
        .pivot(pivot)
        .fixed_pos(pos2(x, y))
        .show(ctx, |ui| {
            let bg = ui.painter().add(egui::Shape::Noop);
            let inner = egui::Frame::NONE.inner_margin(super::margin()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Timestamps");
                    let mut mode = m.chat_stamp.get();
                    for (v, label) in [(0, "Off"), (1, "Minutes"), (2, "Seconds")] {
                        if ui.selectable_value(&mut mode, v, label).changed() {
                            m.chat_stamp.set(mode);
                        }
                    }
                });
                if m.stamp_override.get() {
                    ui.small("The Timestamps mod also adds times to all lines.");
                }
                ui.small("Right-click a message to copy it.");
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(vec2(96.0, 28.0), Sense::hover());
                    ui.painter().text(
                        pos2(r.min.x, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        "Font Size",
                        FontId::proportional(m.theme.ui),
                        m.theme.color("text"),
                    );
                    let now = *size;
                    let mut step = |ui: &mut Ui, label: &str, d: f32| {
                        let (r, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                        let can = FONT_SIZES.contains(&(now + d));
                        let face = if !can {
                            "controls/button_disabled"
                        } else if resp.hovered() {
                            "controls/button_hover"
                        } else {
                            "controls/button_normal"
                        };
                        if let Some(s) = m.art.sprite(face) {
                            ui.painter().add(paint::nine_slice(&s, r, 0.5, Color32::WHITE));
                        }
                        let c = if can { m.theme.color("text") } else { m.theme.color("muted") };
                        ui.painter().text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            label,
                            FontId::proportional(m.theme.title),
                            c,
                        );
                        if can && resp.clicked() {
                            *size += d;
                            changed = true;
                        }
                    };
                    step(ui, "\u{2212}", -1.0);
                    let (r, _) = ui.allocate_exact_size(vec2(30.0, 28.0), Sense::hover());
                    ui.painter().text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        format!("{}", now as u32),
                        FontId::proportional(m.theme.ui),
                        m.theme.color("gold"),
                    );
                    step(ui, "+", 1.0);
                });
                ui.add_space(6.0);
                // The battle lines on All, or on the Battle tab alone (not retail).
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(vec2(96.0, 28.0), Sense::hover());
                    ui.painter().text(
                        pos2(r.min.x, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        "Battle in All",
                        FontId::proportional(m.theme.ui),
                        m.theme.color("text"),
                    );
                    for (val, label) in [(true, "Shown"), (false, "Hidden")] {
                        if super::craft::button(ui, m, label, 80.0, *battle_in_all == val, false)
                            && *battle_in_all != val
                        {
                            *battle_in_all = val;
                            changed = true;
                        }
                    }
                });
                ui.add_space(6.0);
                // An action's lines that differ only in their number as one line (BattleMod's condensing; not retail).
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(vec2(96.0, 28.0), Sense::hover());
                    ui.painter().text(
                        pos2(r.min.x, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        "Condense",
                        FontId::proportional(m.theme.ui),
                        m.theme.color("text"),
                    );
                    for (val, label) in [(true, "On"), (false, "Off")] {
                        if super::craft::button(ui, m, label, 80.0, *condense == val, false) && *condense != val {
                            *condense = val;
                            changed = true;
                        }
                    }
                });
                ui.add_space(6.0);
                if m.theme.timeless() {
                    ui.horizontal(|ui|{
                        ui.label("Layouts");
                        for slot in ["A","B"] {
                            ui.push_id(slot,|ui|{
                                if let Some(snapshot)=profiles.get(slot).cloned() {
                                    if ui.button(format!("Load {slot}")).clicked(){
                                        (*size,*battle_in_all,*condense,*hidden)=snapshot;
                                        changed=true;
                                    }
                                }
                                ui.menu_button(format!("Save {slot}"),|ui|{
                                    ui.weak("Font, battle lines, repeats and visible tabs");
                                    if ui.button(if profiles.contains_key(slot){"Replace saved layout"}else{"Save current layout"}).clicked(){
                                        profiles.insert(slot.into(),(*size,*battle_in_all,*condense,hidden.clone()));
                                        changed=true;
                                        ui.close();
                                    }
                                });
                            });
                        }
                    });
                    ui.weak("Ctrl+F searches history. Condense groups repeated system lines.");
                }
                // The tabs (not retail): each lit while it shows; a hidden tab's lines still show on All.
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(vec2(96.0, 28.0), Sense::hover());
                    ui.painter().text(
                        pos2(r.min.x, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        "Tabs",
                        FontId::proportional(m.theme.ui),
                        m.theme.color("text"),
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for row in (1..TABS.len()).collect::<Vec<_>>().chunks(3) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                for &i in row {
                                    let shown = tab_shown(hidden, i);
                                    if super::craft::button(ui, m, TABS[i].0, 104.0, shown, false) {
                                        if shown {
                                            hidden.push(TABS[i].0.to_string());
                                        } else {
                                            hidden.retain(|h| h != TABS[i].0);
                                        }
                                        changed = true;
                                    }
                                }
                            });
                        }
                    });
                });
            });
            let r = inner.response.rect;
            ui.painter().set(bg, super::borders::window(m, "window_normal", r));
            r
        });
    let r = shown.inner;
    let away = ctx.input(|i| {
        i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !r.contains(p) && !at.contains(p))
    });
    if away && !egui::Popup::is_any_open(ctx) {
        m.chat_settings.set(false);
    }
    changed
}

/// What the chat window shows: the lines (timestamp, text, colour, chat line or not), the chat line while typing,
/// and whether a message waits for a key.
pub struct ChatView<'a> {
    /// The lines: timestamp, text, colour, chat mode (combat::NO_MODE without one), whether it names us, its index in
    /// the log.
    pub lines: Vec<(String, &'a str, [u8; 4], u16, bool, usize)>,
    pub input: Option<InputView>,
    pub waiting: bool,
    pub page: Option<(usize, std::cell::Cell<bool>)>,
    /// The lines each tab has had since it was last shown (rChat's unread markers).
    pub unread: [u32; 11],
    /// Timeless XI: on the WASD keyboard, a faint reminder where the chat line would be (Space opens it; Ctrl+F
    /// searches the open list).
    pub hint: Option<&'static str>,
    /// Timeless XI: each line's opacity (the idle fade; none: all full).
    pub alpha: Vec<f32>,
    /// Timeless XI: the tells and party lines to hold at the top while they are new (log index, opacity), oldest
    /// first: shown there when newer lines have pushed them out of the window.
    pub pinned: Vec<(usize, f32)>,
}

/// Timeless XI (owner 2026-12-14): a tell or a party line from someone else stays readable at the top of the chat
/// window for this long (seconds) even when other lines push it out; the last second it fades.
const HOLD: f64 = 10.0;
/// The most held at once (the newest).
const HOLD_MOST: usize = 3;

/// Whether a line of this mode is held: others' tells and party lines.
fn held(mode: u16) -> bool {
    mode == 12 || mode == 13
}

/// The held lines' opacity at `age` seconds: full, fading over the last second, gone after HOLD.
fn hold_alpha(age: f64) -> f32 {
    ((HOLD - age) as f32).clamp(0.0, 1.0)
}

/// Other players' lines (retail's incoming modes: say, shout, yell, tell, party, linkshells, emote, unity, assist).
fn incoming(mode: u16) -> bool {
    matches!(mode, 9 | 10 | 0xb | 0xc | 0xd | 0xe | 0xf | 0xd4 | 0xd6 | 0xdc | 0xde)
}

/// Whether `line` names `me` as a word (rChat's mentions; any case).
pub fn mentions(line: &str, me: &str) -> bool {
    if me.is_empty() {
        return false;
    }
    let (l, n) = (line.to_lowercase(), me.to_lowercase());
    let word = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    l.match_indices(&n).any(|(at, _)| word(l[..at].chars().next_back()) && word(l[at + n.len()..].chars().next()))
}

/// The unread counts for the tabs (not All, not Battle): what each tab shows since it (or All showing it) was last
/// on screen; the shown tab's mark moves to the log's end. Tells are the exception (alpha 2026-12-14: "I'm not
/// getting a number notice on my Tell tab"): All showing them doesn't clear the Tell tab's count, only opening the
/// Tell tab or answering one does.
fn unread(m: &Modern, w: &World, battle_in_all: bool) -> [u32; 11] {
    let (n, base) = (w.chat.len(), w.chat.start());
    let modes = w.chat.modes();
    let mut seen = m.chat_seen.borrow_mut();
    let tab = m.chat_tab.get() as usize;
    for t in 0..TABS.len() {
        let looked = t == tab || (tab == 0 && t != TELL_TAB as usize && (t != BATTLE_TAB as usize || battle_in_all));
        if seen[t].is_none() || looked {
            seen[t] = Some(n);
        }
    }
    let mut out = [0u32; 11];
    for (t, o) in out.iter_mut().enumerate().skip(1).take(TABS.len() - 2) {
        let from = seen[t].unwrap_or(n).clamp(base, n);
        *o = tab_unread(t as u8, &modes[from - base..], battle_in_all);
    }
    out[TELL_TAB as usize] = w.chat.unread_tells.len() as u32;
    out
}

/// How many of these lines (the ones since the tab was last seen) count on tab `t`: the lines it shows; on the Tell
/// tab only the tells to us in the slice. The HUD uses the unread IDs, so answering one person never clears others.
fn tab_unread(t: u8, modes: &[u16], battle_in_all: bool) -> u32 {
    if t == TELL_TAB {
        return modes.iter().filter(|&&md| md == 12).count() as u32;
    }
    modes.iter().filter(|&&md| shows(t, md, battle_in_all)).count() as u32
}

/// The chat line: its channel, its pieces (phrases flagged) and the caret's character index.
pub struct InputView {
    pub used: usize,
    pub channel: &'static str,
    pub pieces: Vec<(String, bool)>,
    pub caret: usize,
    /// The selection (Shift + arrows or the mouse): its first and last char.
    pub sel: Option<(usize, usize)>,
    /// The auto-translate list (Tab): the candidates and the cursor.
    pub fep: Option<(Vec<String>, usize)>,
    /// An IME's text being composed at the caret.
    pub preedit: String,
    /// Ours: the mods' commands the line's first word names, or one command's forms (cmdhint.rs).
    pub cmds: Option<super::super::cmdhint::Hint>,
}

/// The channel a line goes to (chatctrl::line_mode's codes).
fn channel(mode: u8) -> &'static str {
    match mode {
        2 => "Say",
        3 => "Shout",
        4 => "Tell",
        5 => "Party",
        6 => "Linkshell",
        0xc => "Linkshell 2",
        0xb => "Unity",
        0xe | 0xf => "Assist",
        _ => "Command",
    }
}

/// A line's timestamp as the log has it (config 0xb5 on chat lines, the extra's every-line switch).
fn stamp_of(stamps: (u32, bool), time: [u8; 3], chat: bool) -> String {
    match stamps {
        (mode, _) if chat && mode != 0 => cfgapply::stamp_text(mode, time),
        (mode, true) => cfgapply::stamp_text(if mode == 0 { 2 } else { mode }, time),
        _ => String::new(),
    }
}

pub fn view(w: &World) -> ChatView<'_> {
    view_keep(w, KEEP)
}

/// The view with the newest `keep` lines.
fn view_keep(w: &World, keep: usize) -> ChatView<'_> {
    let end = w.chat.len();
    view_of(w, end.saturating_sub(keep).max(w.chat.start())..end)
}

/// The view of lines `ks` (their numbers, in log order): their stamps and mentions worked out for these alone.
fn view_of(w: &World, ks: impl IntoIterator<Item = usize>) -> ChatView<'_> {
    let stamps = (w.game.get(0xb5), w.stamp_all_lines);
    let lines = ks
        .into_iter()
        .filter_map(|k| {
            let ((line, c), (time, chat, _)) = w.chat.timed(k)?;
            let mode = w.chat.mode(k)?;
            // Timeless XI: a player's line (say, shout, tell, party, linkshell...) takes its channel's colour as the
            // Font Colors settings have it now, so a change recolours the lines already in the log too.
            let c = match (&w.battle, w.chat.who(k)) {
                (Some(bt), Some(_)) if mode < 0x100 => bt.colour_in(mode as u8, &w.game),
                _ => *c,
            };
            Some((stamp_of(stamps, time, chat), line.as_str(), c, mode, incoming(mode) && mentions(line, &w.name), k))
        })
        .collect();
    let input = w.typing.then(|| InputView {
        used: { let (raw, expanded) = fep::lengths(w, &w.chat_input); raw.max(expanded) },
        channel: channel(super::super::chatctrl::line_mode(&w.chat_input, w.chat_mode)),
        pieces: fep::pieces(w, &w.chat_input),
        caret: fep::caret(w),
        sel: fep::selection(w),
        fep: w.fep.as_ref().map(|f| (f.cands.iter().map(|c| c.text.clone()).collect(), f.sel)),
        preedit: w.ime_preedit.clone(),
        cmds: super::super::cmdhint::hint(w),
    });
    let hint = (input.is_none() && w.game.get(0x42) != 0 && !w.ui_hidden).then(|| {
        if w.list_search.is_none() && super::super::listsearch::can_run(w) {
            "Space to chat · Ctrl+F to search"
        } else {
            "Space to chat"
        }
    });
    let page = super::super::gmtell::page_line(w).map(|index| (index, std::cell::Cell::new(false)));
    let hint = if page.is_some() { None } else { hint };
    ChatView { lines, input, waiting: event::prompt(w), page, unread: [0; 11], hint, alpha: Vec::new(), pinned: Vec::new() }
}

/// Timeless XI: the WASD keyboard's reminder, small and faint at the lines' bottom right (it takes no click).
fn draw_hint(ui: &Ui, m: &Modern, hint: Option<&str>, area: Rect, drawn: &chatsel::Drawn) {
    let Some(h) = hint else { return };
    let color = m.theme.color("muted").gamma_multiply(0.7);
    let label = ui.painter().layout_no_wrap(h.to_owned(), FontId::proportional(m.theme.small - 1.0), color);
    let at = area.max + vec2(-4.0, 2.0) - label.size();
    let bounds = Rect::from_min_size(at, label.size()).expand(3.0);
    if at.x >= area.min.x && !drawn.iter().any(|(_, p, g)| Rect::from_min_size(*p, g.size()).intersects(bounds)) {
        ui.painter().galley(at, label, color);
    }
}

/// The chat line in the pack's focused input at `r`: the channel, the text (phrases in their blue) at `size` and the
/// caret.
fn input(ui: &mut Ui, m: &Modern, v: &InputView, t: f32, size: f32, r: Rect) {
    if let Some(s) = m.art.sprite("controls/input_focused") {
        ui.painter().add(paint::nine_slice(&s, r, (r.height() / s.size.y).min(1.0), Color32::WHITE));
    }
    let font = FontId::proportional(size);
    // The channel as a tab hanging from the line's bottom edge (it takes no click), clear of the chat above.
    let tf = FontId::proportional(m.theme.small - 1.0);
    let tw = ui.fonts_mut(|f| f.layout_no_wrap(v.channel.to_string(), tf.clone(), Color32::WHITE).size().x);
    let tab = Rect::from_min_size(pos2(r.min.x + 10.0, r.max.y - 1.0), vec2(tw + 22.0, UNDER));
    let round = egui::CornerRadius { nw: 0, ne: 0, sw: 5, se: 5 };
    // In the window's padding, outside the lines' clip: an unclipped painter on the window's own layer.
    let tp = ui.ctx().layer_painter(ui.layer_id());
    tp.rect_filled(tab, round, m.theme.color("charcoal"));
    tp.rect_stroke(tab, round, egui::Stroke::new(1.0, m.theme.color("bronze")), egui::StrokeKind::Inside);
    tp.text(tab.center(), egui::Align2::CENTER_CENTER, v.channel, tf, m.theme.color("gold"));
    let meter = format!("{}/{}", v.used, fep::MAX);
    let ink = if v.used >= fep::MAX { "hp" } else if v.used + 20 >= fep::MAX { "tp" } else { "muted" };
    let g = ui.painter().layout_no_wrap(meter, FontId::proportional(m.theme.small - 2.), m.theme.color(ink));
    let mut r = r;
    if r.width() > g.size().x + 80. {
        r.max.x -= g.size().x + 10.;
        ui.painter().galley(pos2(r.max.x + 4., r.center().y - g.size().y / 2.), g, Color32::WHITE);
    }
    let p = ui.painter().with_clip_rect(r.shrink(4.0));
    // Timeless XI: a line longer than the box scrolls so the caret stays in view (owner 2026-12-13: the text ran past
    // the end and the line stood still). Where the caret is and how wide the line is, unscrolled.
    let (mut caret_rel, mut total, mut counted) = (0.0f32, 0.0f32, 0usize);
    for (text, phrase) in &v.pieces {
        let n = if *phrase { 4 } else { text.chars().count() };
        let wpiece = ui.fonts_mut(|f| f.layout_no_wrap(text.clone(), font.clone(), Color32::WHITE).size().x);
        if v.caret >= counted && v.caret <= counted + n {
            let before: String = if *phrase {
                if v.caret > counted { text.clone() } else { String::new() }
            } else {
                text.chars().take(v.caret - counted).collect()
            };
            caret_rel = total + ui.fonts_mut(|f| f.layout_no_wrap(before, font.clone(), Color32::WHITE).size().x);
        }
        total += wpiece;
        counted += n;
    }
    if v.caret >= counted {
        caret_rel = total;
    }
    let room = (r.width() - 24.0).max(20.0);
    let key = Id::new("modern chat line scroll");
    let mut off = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
    if caret_rel - off > room {
        off = caret_rel - room;
    }
    if caret_rel < off {
        // Back toward the start: a quarter of the box of what came before stays in sight
        off = (caret_rel - room * 0.25).max(0.0);
    }
    off = off.min((total - room).max(0.0)).max(0.0);
    ui.data_mut(|d| d.insert_temp(key, off));
    let mut x = r.min.x + 12.0 - off;
    // The mouse: a press puts the caret, a drag selects, a right click opens the menu (chatsel.rs).
    let stops = chatsel::line_stops(ui, &v.pieces, &font, x);
    let resp = ui.interact(r, Id::unique("modern chat line"), Sense::click_and_drag());
    chatsel::line_mouse(m, &resp, &stops);
    m.line_sel.set(v.sel.is_some());
    if let Some((a, b)) = v.sel {
        let at = |c: usize| stops.iter().find(|s| s.0 >= c).map_or(x, |s| s.1);
        p.rect_filled(
            Rect::from_min_max(pos2(at(a), r.center().y - size * 0.62), pos2(at(b), r.center().y + size * 0.62)),
            2.0,
            m.theme.color("focus").gamma_multiply(0.45),
        );
    }
    let (mut caret_x, mut chars) = (x, 0);
    for (text, phrase) in &v.pieces {
        let c = if *phrase { Color32::from_rgb(0x80, 0xb0, 0xff) } else { m.theme.color("text") };
        // A phrase is one unit of four chars in the line (fep.rs): the caret stands before or after it.
        let n = if *phrase { 4 } else { text.chars().count() };
        if v.caret >= chars && v.caret <= chars + n {
            let before: String = if *phrase {
                if v.caret > chars { text.clone() } else { String::new() }
            } else {
                text.chars().take(v.caret - chars).collect()
            };
            caret_x = x + ui.fonts_mut(|f| f.layout_no_wrap(before, font.clone(), c).size().x);
        }
        x = p.text(pos2(x, r.center().y), egui::Align2::LEFT_CENTER, text, font.clone(), c).max.x;
        chars += n;
    }
    if v.caret >= chars {
        caret_x = x;
    }
    let (top, bottom) = (r.center().y - size * 0.55, r.center().y + size * 0.55);
    m.ime_caret.set(Some(Rect::from_min_max(pos2(caret_x, top), pos2(caret_x + 2.0, bottom))));
    // An IME's composition at the caret, underlined, over what follows it.
    if !v.preedit.is_empty() {
        let g = ui.fonts_mut(|f| f.layout_no_wrap(v.preedit.clone(), font.clone(), m.theme.color("text")));
        let box_r = Rect::from_min_size(pos2(caret_x, top - 2.0), vec2(g.size().x + 2.0, bottom - top + 4.0));
        p.rect_filled(box_r, 2.0, m.theme.color("charcoal"));
        p.text(
            pos2(caret_x + 1.0, r.center().y),
            egui::Align2::LEFT_CENTER,
            &v.preedit,
            font.clone(),
            m.theme.color("text"),
        );
        p.hline(
            (caret_x + 1.0)..=(caret_x + 1.0 + g.size().x),
            bottom + 1.0,
            egui::Stroke::new(1.0, m.theme.color("text")),
        );
    } else if (10..=24).contains(&((t * 30.0) as u64 % 26)) {
        p.vline(
            caret_x + 1.0,
            (r.center().y - size * 0.55)..=(r.center().y + size * 0.55),
            egui::Stroke::new(1.5, m.theme.color("text")),
        );
    }
    if let Some((cands, sel)) = &v.fep {
        candidates(ui, m, cands, *sel, pos2(caret_x - 8.0, r.min.y - 2.0));
    } else if let Some(h) = &v.cmds {
        commands(ui, m, h, pos2(r.min.x, r.min.y - 2.0));
    }
}

/// Ours: the mods' command forms over the chat line (cmdhint.rs), as the auto-translate list's panel: each form as it
/// would be typed (the pick lit), its mod and help muted beside it; "n of m" under a full page.
fn commands(ui: &mut Ui, m: &Modern, h: &super::super::cmdhint::Hint, bottom_left: egui::Pos2) {
    use super::super::cmdhint::{note, page};
    let font = FontId::proportional(m.theme.small);
    let (first, rows) = page(h);
    let notes: Vec<String> = rows.iter().map(|r| note(r, " \u{b7} ")).collect();
    let width = |ui: &Ui, s: &str| ui.painter().layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE).size().x;
    egui::Area::new(Id::unique("command hint"))
        .order(Order::Foreground)
        .pivot(egui::Align2::LEFT_BOTTOM)
        .fixed_pos(bottom_left)
        .show(ui.ctx(), |ui| {
            let left = rows.iter().map(|r| width(ui, &r.text)).fold(0.0, f32::max);
            let right = notes.iter().map(|n| width(ui, n)).fold(0.0, f32::max);
            let total = (left + 18.0 + right + 12.0).clamp(200.0, 760.0);
            // Opaque: it sits over the chat log's lines.
            egui::Frame::NONE
                .fill(m.theme.color("charcoal"))
                .stroke(egui::Stroke::new(1.0, m.theme.color("bronze")))
                .corner_radius(6.0)
                .inner_margin(6.0)
                .show(ui, |ui| {
                    for (k, (r, n)) in rows.iter().zip(&notes).enumerate() {
                        let (rr, _) = ui.allocate_exact_size(vec2(total, m.theme.small + 8.0), Sense::hover());
                        let lit = h.sel == Some(first + k);
                        if lit {
                            ui.painter().rect_filled(rr, 4.0, m.theme.color("focus").gamma_multiply(0.35));
                        }
                        let p = ui.painter().with_clip_rect(rr);
                        let c = if lit { m.theme.color("gold") } else { m.theme.color("text") };
                        p.text(
                            pos2(rr.min.x + 6.0, rr.center().y),
                            egui::Align2::LEFT_CENTER,
                            &r.text,
                            font.clone(),
                            c,
                        );
                        let hx = rr.min.x + 6.0 + left + 18.0;
                        let n = super::kit::elide(ui, n, &font, rr.max.x - 6.0 - hx);
                        p.text(
                            pos2(hx, rr.center().y),
                            egui::Align2::LEFT_CENTER,
                            n,
                            font.clone(),
                            m.theme.color("muted"),
                        );
                    }
                    if h.rows.len() > rows.len() {
                        ui.label(
                            egui::RichText::new(format!("{} of {} (Up / Down)", first + rows.len(), h.rows.len()))
                                .size(m.theme.small - 1.0)
                                .color(m.theme.color("muted")),
                        );
                    }
                });
        });
}

/// The auto-translate list over the chat line at the word (retail's "menu    fep"): "n/m", a page of seven, the
/// cursor's row lit; its keys stay fep.rs's (Tab / arrows move, Enter takes, Escape closes).
pub(super) fn candidates(ui: &mut Ui, m: &Modern, cands: &[String], sel: usize, bottom_left: egui::Pos2) {
    let font = FontId::proportional(m.theme.small);
    let first = sel / fep::ROWS * fep::ROWS;
    egui::Area::new(egui::Id::unique("fep list"))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::LEFT_BOTTOM)
        .fixed_pos(bottom_left)
        .show(ui.ctx(), |ui| {
            egui::Frame::NONE
                .fill(m.bg(m.theme.color("charcoal")))
                .stroke(egui::Stroke::new(1.0, m.theme.color("bronze")))
                .corner_radius(6.0)
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.set_min_width(160.0);
                    ui.label(
                        egui::RichText::new(format!("{}/{}", sel + 1, cands.len()))
                            .size(m.theme.small - 1.0)
                            .color(m.theme.color("muted")),
                    );
                    for (k, c) in cands.iter().enumerate().skip(first).take(fep::ROWS) {
                        let (rr, _) = ui.allocate_exact_size(
                            vec2(ui.available_width().max(160.0), m.theme.small + 8.0),
                            Sense::hover(),
                        );
                        if k == sel {
                            ui.painter().rect_filled(rr, 4.0, m.theme.color("focus").gamma_multiply(0.35));
                        }
                        ui.painter().text(
                            pos2(rr.min.x + 6.0, rr.center().y),
                            egui::Align2::LEFT_CENTER,
                            c,
                            font.clone(),
                            if k == sel { m.theme.color("gold") } else { m.theme.color("text") },
                        );
                    }
                });
        });
}

/// What the rule gives the window this frame (logwin::LogAnim): its height in rows over its chrome (eased; below 0 the
/// chrome itself folding away), the rows to draw from the displayed one up, the rows newer than it, and the slide in
/// 16ths of a row (retail's typing row left out: the chat line takes its row).
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub rows: f32,
    /// The most rows it grows to (its room).
    pub full: f32,
    pub draw_n: usize,
    pub pending: usize,
    pub slide: i32,
    /// Timeless XI: the backdrop's opacity (the idle fade).
    pub bg: f32,
}

/// The window's height without lines: its margins, the tab row and the gap under it.
fn chrome() -> f32 {
    super::room_margin().sum().y + TAB_H + GAP
}

/// The lines' wrap width for a room: its inside, less a little air at the right.
fn wrap_width(room: Vec2) -> f32 {
    room.x - super::room_margin().sum().x - 6.0
}

/// The chat window under the retail log's rule: each wrapped row a new line brings keeps it open a period longer, up to
/// the lines its room holds (retail's max lines; moving or resizing a panel shows them all), a row goes every period down to the min
/// lines, Escape takes one, the chat line opens two, the height eases toward the lines as retail's (half a row a frame
/// while more than a row away, then a sixth), new rows slide in, and with none it goes on folding down through its
/// chrome until it is gone, carrying what rides on it. The full log closes it, as retail closes the small logs.
pub fn panel(p: &mut Panels, w: &mut World) {
    // A message waiting for a key (an NPC talking) shows on All: the channel tabs never show it (retail's either). A
    // tab the settings hid goes back to All too.
    if (super::super::event::prompt(w) || super::super::gmtell::page_line(w).is_some() || !tab_shown(p.chat_hidden, p.m.chat_tab.get() as usize))
        && p.m.chat_tab.get() != 0
    {
        p.m.chat_tab.set(0);
    }
    if w.full_log.is_none() { w.modern_log.full_mark = None; }
    let now = p.ctx.input(|i| i.time);
    p.m.tell_read.borrow_mut().clear();
    p.m.chat_stamp.set(w.game.get(0xb5));
    p.m.stamp_override.set(w.stamp_all_lines);
    let fresh = scan(p.m, w, now);
    toasts_and_bubbles(p, w, now);
    let m = p.m;
    let tab = m.chat_tab.get();
    let mut threads = Vec::<(String, usize)>::new();
    if tab == TELL_TAB {
        let mut index = std::collections::HashMap::new();
        for (i, &mode) in w.chat.modes().iter().enumerate().rev() {
            if !matches!(mode, 4 | 12) { continue; }
            let k = w.chat.start() + i;
            if let Some((name, _)) = w.chat.who(k) {
                let slot = *index.entry(name).or_insert_with(|| {
                    threads.push((name.to_owned(), 0));
                    threads.len() - 1
                });
                threads[slot].1 += usize::from(w.chat.unread_tells.contains(&k));
            }
        }
    }
    if tab == TELL_TAB && !threads.iter().any(|(n, _)| Some(n) == w.chat.tell_peer.as_ref()) {
        w.chat.tell_peer = None;
    }
    m.tell_filter.replace(w.chat.tell_peer.clone());
    m.tell_threads.replace(threads);
    if w.full_log.is_some() {
        p.m.chat_quiet.set(0.0);
        full(p, w);
        apply_tell_actions(m,w);
        return;
    }
    let m = p.m;
    let tab = m.chat_tab.get();
    let battle_in_all = *p.battle_in_all;
    let font = FontId::proportional(*p.chat_font);
    let room = p.room("chat", room_default(p));
    let wrap = wrap_width(room);
    let row = p.ctx.fonts_mut(|f| f.row_height(&font));
    let mut rule = w.log_rule;
    rule.cfg.max = (room.y / row).floor().clamp(1.0, 24.0);
    rule.cfg.min = rule.cfg.min.min(rule.cfg.max);
    rule.focused |= m.arranging.replace(false);
    // The settings popup holds the window as it is (it went with the window when that folded away), and so do the
    // pointer over it and its right-click menu (lines being selected must not fold away).
    let over = p.ctx.pointer_hover_pos().is_some_and(|q| m.rects.borrow().get("chat").is_some_and(|r| r.contains(q)));
    rule.stacked |= m.chat_settings.get() || over || m.chat_menu.borrow().is_some();
    let stamps = (w.game.get(0xb5), w.stamp_all_lines);
    let reading_story = super::super::gmtell::reading(w);
    let ml = &mut w.modern_log;
    if std::mem::take(&mut ml.fill) {
        ml.anim.fill(&rule.cfg);
    }
    ml.anim.chat_line(rule.typing, &rule.cfg);
    let key = (wrap.to_bits(), font.size.to_bits(), tab);
    if ml.key != key {
        // A rewrap (FUN_10162d60): the newest shown, nothing sliding, nothing counted.
        (ml.key, ml.seen, ml.folds) = (key, w.chat.len(), w.chat.folds().0);
        ml.anim.settle();
    }
    let modes = w.chat.modes();
    let base = w.chat.start();
    for (((line, c), (time, chat, _)), mode) in
        w.chat.iter_timed().zip(modes.iter().copied()).skip(ml.seen.saturating_sub(base))
    {
        if shows(tab, mode, battle_in_all) {
            let look = chatlook::look(line, mode);
            let stamp = stamp_of(stamps, time, chat);
            let job = styled_job((&stamp, Color32::WHITE), line, *c, &font, wrap - chatlook::gutter(font.size), &look);
            for _ in 0..p.ctx.fonts_mut(|f| f.layout_job(job)).rows.len().max(1) {
                ml.anim.add_line(&rule.cfg);
            }
        }
    }
    ml.seen = w.chat.len();
    // A repeat folded into the last line ("(x13)") keeps the window open as a new line would, without a new row.
    let (folds, last) = w.chat.folds();
    if folds != ml.folds {
        let shown = last.and_then(|k| w.chat.mode(k)).is_some_and(|mode| shows(tab, mode, battle_in_all));
        if shown {
            for _ in 0..(folds - ml.folds).min(rule.cfg.max as u64) {
                ml.anim.extend(&rule.cfg);
            }
        }
        ml.folds = folds;
    }
    let frames = ml.ticker.frames();
    ml.anim.run(&rule, frames);
    let floor = -chrome() / row;
    let target = if ml.anim.lines() > 0 { ml.anim.lines() as f32 } else { floor };
    let mut h = ml.shown.unwrap_or(floor);
    for _ in 0..frames {
        let d = target - h;
        let step = if d.abs() > 1.0 { 0.5 } else { 1.0 / 6.0 };
        h = if d.abs() <= step { target } else { h + step * d.signum() };
    }
    ml.shown = Some(h.max(floor));
    let a = &ml.anim;
    let mut shown = Shown {
        rows: h.max(floor),
        full: rule.cfg.max,
        draw_n: a.draw_n(),
        pending: a.pending(),
        slide: a.off() + if rule.line_open { 16 } else { 0 },
        bg: 1.0,
    };
    // Timeless XI (Chat Idle Fade): the window keeps its room; quiet, the backdrop thins and the older lines fade
    // back, and a new line, the pointer, the chat line or a message waiting brings it all back at once.
    let fade = (w.chat_fade || tab == TELL_TAB) && !reading_story;
    if fade {
        let busy = m.chat_back.get() > 0 || tab == TELL_TAB || !w.chat.unread_tells.is_empty() || over || m.chat_poke.take() || rule.typing || rule.line_open || rule.page_rows.is_some() || m.chat_settings.get();
        if busy || fresh.iter().any(|&md| shows(tab, md, battle_in_all)) {
            ml.active = now;
        }
        let target = (((now - ml.active) as f32 - 8.0) / 3.0).clamp(0.0, 1.0);
        let dt = p.ctx.input(|i| i.stable_dt);
        ml.quiet = if target < ml.quiet { (ml.quiet - dt * 5.0).max(target) } else { target };
        shown = Shown {
            rows: rule.cfg.max,
            full: rule.cfg.max,
            draw_n: 999,
            pending: 0,
            slide: if rule.line_open { 16 } else { 0 },
            bg: 1.0 - 0.8 * ml.quiet,
        };
    }
    let (quiet, arrived) = (ml.quiet, if fade { Some(ml.arrived.clone()) } else { None });
    m.chat_quiet.set(if fade { quiet } else { 0.0 });
    // Limit the visible history AFTER channel selection. A battle flood
    // must never evict every Tell from the HUD while the full log still has it.
    // Freeze the end of the filtered view, not its distance from the
    // newest message. Hidden channels never add to the new-message count.
    let mark = reading_end(m.chat_back.get(), m.chat_mark.get(), w.chat.start(), w.chat.len());
    m.chat_mark.set(mark);
    let mut arrivals = 0;
    let mut keys: Vec<_> = w.chat.modes().iter().enumerate().rev()
        .filter(|(_, mode)| shows(tab, **mode, battle_in_all))
        .map(|(i, _)| i + w.chat.start())
        .filter(|&k| tab != TELL_TAB || w.chat.tell_peer.as_ref().is_none_or(|peer| w.chat.who(k).is_some_and(|(name, _)| name == peer)))
        .skip_while(|&k| {
            if mark.is_some_and(|end| k >= end) { arrivals += 1; true } else { false }
        })
        .take(KEEP).collect();
    m.chat_since.set(arrivals);
    keys.reverse();
    let mut v = view_of(w, keys);
    v.unread = unread(m, w, *p.battle_in_all);
    let mut pinned: Vec<(usize, f32)> = v
        .lines
        .iter()
        .filter(|l| held(l.3))
        .filter_map(|l| w.modern_log.arrived.get(&l.5).map(|t| (l.5, now - t)))
        .filter(|&(_, age)| age < HOLD)
        .map(|(k, age)| (k, hold_alpha(age)))
        .collect();
    pinned.drain(..pinned.len().saturating_sub(HOLD_MOST));
    v.pinned = pinned;
    if let Some(arrived) = arrived {
        v.alpha = v.lines.iter().map(|l| line_alpha(quiet, arrived.get(&l.5).map_or(1e9, |t| now - t))).collect();
    }
    draw(p, &v, shown, rule.line_open);
    if v.page.as_ref().is_some_and(|(_, clicked)| clicked.get()) && !w.typing {
        super::super::gmtell::key(w, egui::Key::Enter);
    }
    // Catch arrivals between the first wheel event and the next frame.
    m.chat_mark.set(reading_end(m.chat_back.get(), mark, w.chat.start(), w.chat.len()));
    apply_tell_actions(m,w);
    chatsel::apply(m, w);
}

/// Timeless XI (Chat Idle Fade): a line's opacity: the newer lines stay bright, those older than 15 seconds fade
/// back to under half over the next 10, as far as the window has gone quiet (`quiet` 0..1).
fn line_alpha(quiet: f32, age: f64) -> f32 {
    let per = 1.0 - 0.55 * ((age as f32 - 15.0) / 10.0).clamp(0.0, 1.0);
    1.0 - quiet * (1.0 - per)
}

/// Timeless XI: the lines new since the last look: when each came (the idle fade), the pop-ups for tells and lines
/// naming us, and the speech bubbles. Their modes back. The first frame takes the log as it is (no pop-ups for it).
fn scan(m: &Modern, w: &mut World, now: f64) -> Vec<u16> {
    let (start, end) = (w.chat.start(), w.chat.len());
    let ml = &mut w.modern_log;
    ml.arrived.retain(|&k, _| k >= start);
    let Some(from) = ml.scanned.replace(end) else {
        ml.active = now;
        return Vec::new();
    };
    let mut modes = Vec::new();
    for k in from.max(start)..end {
        let (Some(((line, c), _)), Some(mode)) = (w.chat.timed(k), w.chat.mode(k)) else { continue };
        w.modern_log.arrived.insert(k, now);
        modes.push(mode);
        if mode >= 0x100 {
            continue;
        }
        let who = w.chat.who(k).map(|(n, _)| n.to_string());
        let body = chatlook::body(line);
        let mine = matches!(mode as u8, 1..=7);
        if !mine && (mode == 12 || incoming(mode) && mentions(line, &w.name)) {
            w.chat_toast_list.push(super::toasts::Toast {
                kind: if mode == 12 { super::toasts::Kind::Tell } else { super::toasts::Kind::Mention },
                who: who.clone().unwrap_or_default(),
                text: body.clone().unwrap_or_else(|| crate::dat::font::strip_codes(line)),
                at: now,
            });
        }
        // Timeless XI: a party member's shared waypoint (tlmap.rs).
        if !mine && matches!(mode as u8, 13 | 0xd2) && line.contains("Waypoint") {
            super::tlmap::heard(&mut w.tlmap, w.pos_zone, &crate::dat::font::strip_codes(line));
        }
        let bubble = match mode as u8 {
            5 | 13 | 0xd2 => w.chat_bubbles >= 1,
            1 | 9 => w.chat_bubbles >= 2,
            _ => false,
        };
        if bubble && let Some(text) = body {
            let name = match (mine, who) {
                (true, _) => w.name.clone(),
                (false, Some(n)) => n,
                (false, None) => {
                    chatlook::speaker(line).map(|(a, b)| line.chars().skip(a).take(b - a).collect()).unwrap_or_default()
                }
            };
            let text = crate::dat::font::strip_codes(&text);
            w.bubbles.say(&name, &text, colour(*c), now);
        }
    }
    let _ = m;
    modes
}

/// Timeless XI: the pop-ups and the speech bubbles for this frame.
fn toasts_and_bubbles(p: &mut Panels, w: &mut World, now: f64) {
    super::toasts::draw(p.ctx, p.m, w, now);
    if w.chat_bubbles > 0 {
        w.bubbles.draw(p.ctx, p.m, now, *p.chat_font);
    }
}

/// A line's text as drawn (its timestamp, the game's glyphs as text, the auto-translate braces): what a selection
/// counts chars in and copies.
fn line_text(stamp: &str, line: &str) -> String {
    line_job((stamp, Color32::WHITE), line, [0x80; 4], &FontId::default(), f32::INFINITY).text
}

/// The full log's find: the lines of tab `tab` holding `find` (any case), worked out again only when the log, the
/// text or the tab change (every line every frame before).
fn found_lines(m: &Modern, w: &World, find: &str, tab: u8, battle_in_all: bool) -> std::rc::Rc<Vec<usize>> {
    let key = (w.chat.start(), w.chat.len(), w.chat.edits(), find.to_string(), tab, battle_in_all);
    if let Some((k, f)) = m.log_found.borrow().as_ref()
        && *k == key
    {
        return f.clone();
    }
    let f = find.to_lowercase();
    let lines: Vec<usize> = (w.chat.start()..w.chat.len())
        .filter(|&k| {
            w.chat.mode(k).is_some_and(|md| shows(tab, md, battle_in_all))
                && w.chat
                    .timed(k)
                    .is_some_and(|((l, _), _)| crate::dat::font::strip_codes(l).to_lowercase().contains(&f))
        })
        .collect();
    let lines = std::rc::Rc::new(lines);
    *m.log_found.borrow_mut() = Some((key, lines.clone()));
    lines
}

/// The selected text of the lines shown on tab `tab`, for Ctrl+C and the menu.
fn selected(m: &Modern, v: &ChatView, tab: u8, battle_in_all: bool) {
    let sel = m.log_sel.borrow().filter(|s| !s.empty());
    let text = sel.map(|s| {
        let lines: Vec<(usize, String)> = v
            .lines
            .iter()
            .filter(|l| shows(tab, l.3, battle_in_all) && s.span(l.5, usize::MAX).is_some())
            .map(|l| (l.5, line_text(&l.0, l.1)))
            .collect();
        s.text(&lines)
    });
    *m.log_text.borrow_mut() = text;
}

/// A line naming us (rChat's mentions): a faint gold wash behind it and a gold bar at its left.
fn mention_mark(p: &egui::Painter, m: &Modern, r: Rect) {
    p.rect_filled(
        Rect::from_min_max(pos2(r.min.x - 4.0, r.min.y), pos2(r.max.x + 6.0, r.max.y)),
        3.0,
        m.theme.color("gold").gamma_multiply(0.24),
    );
    p.rect_filled(
        Rect::from_min_max(pos2(r.min.x - 8.0, r.min.y + 1.0), pos2(r.min.x - 5.5, r.max.y - 1.0)),
        1.0,
        m.theme.color("gold"),
    );
}

/// A channel tab with nothing on it says so (and where everything is).
fn empty_tab(p: &egui::Painter, m: &Modern, tab: u8, at: egui::Pos2, size: f32) {
    let name = TABS.get(tab as usize).map_or("", |t| t.0);
    p.text(
        at,
        egui::Align2::LEFT_TOP,
        format!("No {name} messages. All shows everything."),
        FontId::proportional(size * 0.85),
        m.theme.color("muted"),
    );
}

fn apply_tell_actions(m: &Modern,w: &mut World) {
    if m.chat_stamp.get() != w.game.get(0xb5) {
        w.game.set(0xb5, m.chat_stamp.get());
        w.game_save = true;
    }
    for k in m.tell_read.take() { w.chat.unread_tells.remove(&k); }
    let peer = m.tell_filter.take();
    if peer != w.chat.tell_peer {
        w.modern_log.full_mark = None;
        if let Some(log) = w.full_log.as_mut() { log.scroll = 0; }
    }
    w.chat.tell_peer = peer;
    if let Some(name) = m.tell_reply.take() && w.chat_input.is_empty() && !w.typing {
        w.chat_input = format!("/tell {name} ");
        w.typing = true;
        w.chat_anchor = None;
        w.chat_caret = None;
    }
}

fn conversation_bar(ui: &mut Ui,m: &Modern,tab:u8,lines_h:f32,row:f32,typing:bool)->f32 {
    let mut log_height = lines_h;
    if tab == TELL_TAB && lines_h >= row * 3. && !m.tell_threads.borrow().is_empty() {
        let bar = ui.horizontal(|ui| {
            let mut filter = m.tell_filter.borrow_mut();
            let old = filter.clone();
            egui::ComboBox::from_id_salt("tell history")
                .selected_text(filter.as_deref().unwrap_or("All conversations"))
                .width(158.).show_ui(ui, |ui| {
                    ui.selectable_value(&mut *filter, None, "All conversations");
                    for (name, count) in m.tell_threads.borrow().iter() {
                        let label = if *count == 0 { name.clone() } else { format!("{name}  ({count})") };
                        ui.selectable_value(&mut *filter, Some(name.clone()), label);
                    }
                });
            if !typing && ui.available_width() > 120. {
                ui.menu_button("Recent", |ui| {
                    ui.label("Send a Tell");
                    for (name, _) in m.tell_threads.borrow().iter().take(8) {
                        if ui.button(name).clicked() {
                            *filter = Some(name.clone());
                            m.tell_reply.replace(Some(name.clone()));
                            ui.close();
                        }
                    }
                });
            }
            if *filter != old { m.chat_back.set(0); m.log_sel.borrow_mut().take(); }
            if let Some(name) = filter.as_ref() && !typing
                && ui.button("Reply").clicked() {
                m.tell_reply.replace(Some(name.clone()));
            }
        });
        log_height -= bar.response.rect.height() + 2.;
        ui.add_space(2.);
    }
    log_height
}

/// The full log (Enter on the focused log) in the chat window itself: from under the top bar to its bottom, its tabs,
/// the lines from `scroll` rows above the newest; the wheel and the full log's keys scroll it.
fn full(p: &mut Panels, w: &mut World) {
    let Some(fl) = w.full_log else { return };
    let m = p.m;
    // Num+ (the full log's tab key): the next tab in the row.
    if std::mem::take(&mut w.full_log_next) {
        let next = (1..=TABS.len())
            .map(|d| (m.chat_tab.get() as usize + d) % TABS.len())
            .find(|&i| tab_shown(p.chat_hidden, i))
            .unwrap_or(0);
        m.chat_tab.set(next as u8);
    }
    let size = *p.chat_font;
    let font = FontId::proportional(size);
    let row = p.ctx.fonts_mut(|f| f.row_height(&font));
    let sh = p.ctx.content_rect().height();
    let place = p.place("chat");
    // Retail's full log starts at 48 of the 448 layout; what rides on the chat window (the location panel ...) keeps
    // its room above it (last frame's stack).
    let bottom = if place.dock.is_none() && place.b > 0.0 { place.b * sh } else { sh * 0.985 };
    let riders = {
        let rects = m.rects.borrow();
        rects.get("chat").map_or(0.0, |c| {
            rects
                .iter()
                .filter(|(id, _)| id.as_str() != "chat" && p.rests_on(id, "chat"))
                .map(|(_, r)| c.min.y - r.min.y)
                .fold(0.0, f32::max)
        })
    };
    // Timeless XI: the riders' room comes from last frame's stack, which follows this window's own top (the location
    // panel docks on it at a half-point gap, snapped to pixels): the measure swings by a pixel or so frame to frame and
    // the maximized log bounced with it (owner 2026-11-19). Whole points, and a change under 2 points is ignored.
    let riders = {
        let id = egui::Id::unique("modern full log riders");
        let was = p.ctx.data(|d| d.get_temp::<f32>(id));
        let now = riders.ceil();
        let keep = was.filter(|w| (w - now).abs() < 2.0).unwrap_or(now);
        p.ctx.data_mut(|d| d.insert_temp(id, keep));
        keep
    };
    let height = (bottom - sh * 0.107 - riders).round().max(chrome() + 4.0 * row);
    let lines_h = height - chrome();
    let tab = m.chat_tab.get();
    let battle_in_all = *p.battle_in_all;
    // The find (client/mod.rs log_find_events): the tab's lines holding the text, any case.
    let find = w.log_find.clone();
    let matches_peer = |k| tab != TELL_TAB || w.chat.tell_peer.as_ref().is_none_or(|peer| w.chat.who(k).is_some_and(|(name, _)| name == peer));
    let found = find.as_deref().map(|f| {
        let hits = found_lines(m, w, f, tab, battle_in_all);
        if tab == TELL_TAB && w.chat.tell_peer.is_some() {
            std::rc::Rc::new(hits.iter().copied().filter(|&k| matches_peer(k)).collect())
        } else { hits }
    });
    // Only the lines that can show (each at least a row): the rows scrolled past, a screenful, and the selection's.
    let mark = reading_end(fl.scroll, w.modern_log.full_mark, w.chat.start(), w.chat.len());
    let end = mark.unwrap_or(w.chat.len());
    let need = fl.scroll + (lines_h / row).ceil() as usize + 2;
    let shows_k = |k: usize| matches_peer(k) && w.chat.mode(k).is_some_and(|md| shows(tab, md, battle_in_all));
    let mut ks: Vec<usize> = match &found {
        Some(f) => f.iter().rev().copied().filter(|&k| k < end).take(need).collect(),
        None => (w.chat.start()..end).rev().filter(|&k| shows_k(k)).take(need).collect(),
    };
    if let Some(s) = m.log_sel.borrow().filter(|s| !s.empty()) {
        let oldest = ks.last().copied().unwrap_or(end);
        let lo = s.anchor.0.min(s.head.0).max(w.chat.start());
        match &found {
            Some(f) => ks.extend(f.iter().copied().filter(|&k| k >= lo && k < oldest)),
            None => ks.extend((lo..oldest).filter(|&k| shows_k(k))),
        }
    }
    ks.sort_unstable();
    let mut v = view_of(w, ks);
    v.unread = unread(m, w, battle_in_all);
    let t = p.ctx.input(|i| i.time) as f32;
    // Timeless XI: scrolled up, the lines since are new: a divider over them and a way back down.
    let new_count = match &found {
        Some(hits) => hits.iter().rev().take_while(|&&k| k >= end).count(),
        None => (end..w.chat.len()).filter(|&k| shows_k(k)).count(),
    };
    let mut button = (Rect::NOTHING, false);
    let (mut short, mut hovered) = (None, false);
    let (mut clicked, mut picked) = (None, None);
    // The hidden tabs out of `p` for the frame (the window's closure can't borrow it), back after.
    let hidden = std::mem::take(p.chat_hidden);
    let r = p.show(
        "chat",
        Show { size: room_default(p), resizable: true, height: Some(height), ..Default::default() },
        |ui, room| {
            ui.spacing_mut().item_spacing.y = 0.0;
            button = tabs(ui, m, 1.0, &v.unread, &hidden);
            ui.add_space(GAP);
            let log_height = conversation_bar(ui,m,tab,lines_h,row,v.input.is_some());
            let (area, resp) = ui.allocate_exact_size(vec2(ui.available_width(), log_height.max(0.)), Sense::click_and_drag());
            hovered = resp.hovered();
            let selecting = m.log_sel.borrow().is_some_and(|s| !s.empty());
            clicked = (resp.clicked() && !selecting).then(|| resp.interact_pointer_pos()).flatten();
            let wrap = wrap_width(room);
            let full_area = area;
            // The chat line in the bottom row while typing.
            let input_r = v.input.as_ref().map(|_| {
                Rect::from_min_max(pos2(area.min.x, area.max.y - row - 5.0), pos2(area.max.x, area.max.y + 5.0))
            });
            // The find's field at the top of the lines.
            let area = match &find {
                Some(f) => {
                    let fr = Rect::from_min_size(area.min, vec2(area.width().min(420.0), 26.0));
                    if let Some(s) = m.art.sprite("controls/input_focused") {
                        ui.painter().add(paint::nine_slice(&s, fr, (fr.height() / s.size.y).min(1.0), Color32::WHITE));
                    }
                    if let Some(s) = m.art.sprite("controls/search") {
                        ui.painter().add(paint::image(
                            &s,
                            pos2(fr.min.x + 6.0, fr.center().y - 8.0),
                            16.0,
                            Color32::WHITE,
                        ));
                    }
                    let shown = found.as_ref().map_or(0, |f| f.len());
                    let blink = if (t * 2.0) as i64 % 2 == 0 { "|" } else { "" };
                    ui.painter().text(
                        pos2(fr.min.x + 28.0, fr.center().y),
                        egui::Align2::LEFT_CENTER,
                        format!("{f}{blink}"),
                        FontId::proportional(m.theme.small),
                        m.theme.color("text"),
                    );
                    ui.painter().text(
                        pos2(fr.max.x + 10.0, fr.center().y),
                        egui::Align2::LEFT_CENTER,
                        format!("{shown} lines"),
                        FontId::proportional(m.theme.small),
                        m.theme.color("muted"),
                    );
                    Rect::from_min_max(pos2(area.min.x, fr.max.y + 6.0), area.max)
                }
                None => area,
            };
            let lines = Rect::from_min_max(area.min, pos2(area.max.x, input_r.map_or(area.max.y, |r| r.min.y - 3.0)));
            let painter = ui.painter().with_clip_rect(
                Rect::from_min_max(
                    lines.min - vec2(10.0, 0.0),
                    lines.max + vec2(0.0, if input_r.is_some() { 0.0 } else { 4.0 }),
                )
                .intersect(ui.clip_rect()),
            );
            let mut y = lines.max.y + fl.scroll as f32 * row;
            let open = w.charlnk.as_ref().map(|c| c.line);
            let sel = *m.log_sel.borrow();
            let mut drawn: chatsel::Drawn = Vec::new();
            let (gut, space) = (chatlook::gutter(size), (size * 0.2).round());
            let mut saw_new = false;
            for (st, line, c, mode, named, k) in v.lines.iter().rev() {
                if !shows(tab, *mode, battle_in_all) {
                    continue;
                }
                if y <= area.min.y {
                    break;
                }
                // The divider between the new lines and the ones read before.
                match mark {
                    Some(mk) if *k >= mk => saw_new = true,
                    Some(_) if saw_new => {
                        saw_new = false;
                        let dy = (y - space / 2.0).round() + 0.5;
                        let gold = m.theme.color("gold");
                        painter.hline(area.min.x..=area.max.x, dy, egui::Stroke::new(1.0, gold.gamma_multiply(0.7)));
                        let f = FontId::proportional(m.theme.small * 0.85);
                        let g = painter.layout_no_wrap("New messages".into(), f, gold);
                        let gr = Rect::from_center_size(pos2(area.max.x - g.size().x / 2.0 - 14.0, dy), g.size())
                            .expand2(vec2(6.0, 1.0));
                        painter.rect_filled(gr, 3.0, m.theme.color("charcoal"));
                        painter.galley(gr.min + vec2(6.0, 1.0), g, gold);
                    }
                    _ => {}
                }
                let look = chatlook::look(line, *mode);
                let galley =
                    painter.layout_job(styled_job((st, m.theme.color("muted")), line, *c, &font, wrap - gut, &look));
                y -= galley.size().y + space;
                if tab == TELL_TAB && *mode == 12 && y >= lines.min.y && y + galley.size().y <= lines.max.y {
                    m.tell_read.borrow_mut().push(*k);
                }
                let lr = Rect::from_min_size(pos2(area.min.x, y), vec2(area.width(), galley.size().y));
                // A player's line (charlnk's) lights under the pointer and while its menu is open.
                let player = w.chat.who(*k).is_some();
                if player && (open == Some(*k) || hovered && ui.rect_contains_pointer(lr.intersect(lines))) {
                    painter.rect_filled(lr.expand2(vec2(4.0, 0.0)), 3.0, m.theme.color("gold").gamma_multiply(0.14));
                }
                if clicked.is_some_and(|p| lr.intersect(lines).contains(p)) {
                    picked = Some((*k, crate::dat::font::strip_codes(line).to_string()));
                }
                let whole = Rect::from_min_size(pos2(area.min.x, y), vec2(gut + galley.size().x, galley.size().y));
                if *named {
                    mention_mark(&painter, m, whole);
                }
                let first = galley.rows.first().map_or(row, |r| r.rect().height());
                chatlook::decorate(&painter, &look, whole, first, size, colour(*c), 1.0);
                let at = pos2(area.min.x + gut, y);
                if let Some(span) = sel.and_then(|s| s.span(*k, galley.text().chars().count())) {
                    chatsel::wash(&painter, m, &galley, at, span);
                }
                drawn.push((*k, at, galley.clone()));
                painter.galley(at, galley.clone(), m.theme.color("text"));
                icons(&painter, m, line, &galley, at);
            }
            chatsel::log_mouse(m, &resp, &drawn);
            // The oldest line reached below the top: scrolled past it by this many rows.
            if tab != 0 && y >= lines.max.y + fl.scroll as f32 * row - 0.5 {
                empty_tab(&painter, m, tab, pos2(area.min.x, lines.max.y - row), size);
            }
            if y > area.min.y + 0.5 {
                short = Some(((y - area.min.y) / row).floor() as usize);
            }
            if let (Some(i), Some(r)) = (&v.input, input_r) {
                input(ui, m, i, t, size, r);
            }
            if fl.scroll == 0 { draw_hint(ui, m, v.hint, full_area, &drawn); }
        },
    );
    selected(m, &v, tab, battle_in_all);
    chatsel::draw_menu(p.ctx, m);
    if let Some(r) = r {
        m.chat_edge.set(Some((r, false)));
    }
    // The full log covers the edge windows (the Timers) while it is open.
    if r.is_some() {
        p.ctx.move_to_top(egui::LayerId::new(egui::Order::Middle, egui::Id::unique(("modern panel", "chat"))));
    }
    // A click on a line is the full log's Enter there (charlnk.rs); the menu opens beside the window at its height.
    if let Some((k, text)) = picked
        && w.confirm.is_none()
    {
        let at = r.map_or(pos2(0.0, 0.0), |r| {
            pos2(r.max.x + 8.0, p.ctx.pointer_latest_pos().map_or(r.min.y, |q| q.y - 20.0))
        });
        m.charlnk_at.set(Some(at));
        super::super::charlnk::open(w, Some((k, text)));
    }
    // Timeless XI: scrolled up, a button back to the newest (with how many came since).
    let mut jump = false;
    if let Some(r) = r.filter(|_| fl.scroll > 0) {
        let text =
            if new_count > 0 { format!("Jump to latest \u{b7} {new_count} new") } else { "Jump to latest".to_string() };
        let f = FontId::proportional(m.theme.small);
        let g = p.ctx.fonts_mut(|fs| fs.layout_no_wrap(text.clone(), f.clone(), Color32::WHITE));
        let b = Rect::from_min_size(
            pos2(r.max.x - g.size().x - 34.0, r.max.y - g.size().y - 30.0),
            g.size() + vec2(20.0, 10.0),
        );
        egui::Area::new(Id::unique("chat jump to latest")).order(Order::Foreground).fixed_pos(b.min).show(
            p.ctx,
            |ui| {
                let (br, resp) = ui.allocate_exact_size(b.size(), Sense::click());
                let gold = m.theme.color("gold");
                let fill = if resp.hovered() { 0.95 } else { 0.85 };
                ui.painter().rect_filled(br, br.height() / 2.0, m.theme.color("charcoal").gamma_multiply(fill));
                ui.painter().rect_stroke(br, br.height() / 2.0, egui::Stroke::new(1.0, gold), egui::StrokeKind::Inside);
                ui.painter().text(br.center(), egui::Align2::CENTER_CENTER, text, f, gold);
                jump = resp.clicked();
            },
        );
    }
    if let Some(f) = w.full_log.as_mut() {
        if jump || m.chat_tab.get() != tab {
            f.scroll = 0;
        }
        if let Some(k) = short {
            f.scroll = f.scroll.saturating_sub(k);
        }
        if hovered {
            let d = p.ctx.input(|i| i.smooth_scroll_delta.y) / row + m.wheel.get();
            let rows = d.trunc();
            m.wheel.set(d - rows);
            f.scroll = (f.scroll as f32 + rows).max(0.0) as usize;
        }
        let ml = &mut w.modern_log;
        if mark.is_none() { ml.full_mark = None; }
        match (f.scroll > 0, ml.full_mark) {
            (true, None) => ml.full_mark = Some(w.chat.len()),
            (false, Some(_)) => ml.full_mark = None,
            _ => {}
        }
    }
    if button.1 {
        m.chat_settings.set(!m.chat_settings.get());
    }
    *p.chat_hidden = hidden;
    if r.is_some()
        && m.chat_settings.get()
        && settings(p.chat_profiles, p.ctx, m, button.0, p.chat_font, p.battle_in_all, p.condense, p.chat_hidden)
    {
        *p.changed = true;
    }
    chatsel::apply(m, w);
}

/// The chat window for the rule's frame `s`: the tabs, the rows from the displayed one up, the chat line in the bottom
/// row with an empty row above it as retail leaves (`lift`), the Enter key cap after the newest line while a message
/// waits (retail's arrow).
pub fn draw(p: &mut Panels, v: &ChatView, s: Shown, lift: bool) {
    let m = p.m;
    let tab = m.chat_tab.get();
    let battle_in_all = *p.battle_in_all;
    let t = p.ctx.input(|i| i.time) as f32;
    let size = *p.chat_font;
    let font = FontId::proportional(size);
    let row = p.ctx.fonts_mut(|f| f.row_height(&font));
    let total = chrome() + s.rows * row;
    let full = chrome() + s.full * row;
    if total < 0.5 {
        // Gone: what sits on it sits on its bottom.
        let at = p.resolve("chat", &p.place("chat"), 0.0);
        let r = Rect::from_min_size(at, vec2(p.room("chat", room_default(p)).x, 0.0));
        p.this.insert("chat".into(), r);
        p.rooms.insert("chat".into(), Rect::from_min_max(pos2(r.min.x, r.max.y - full), r.max));
        m.chat_edge.set(Some((r, true)));
        return;
    }
    // Whole pixels: an eased height in fractions moved the bottom edge a pixel back and forth as it changed.
    let ppp = p.ctx.pixels_per_point();
    let height = ((chrome() + (s.rows * row).max(0.0)) * ppp).round() / ppp;
    // Rounded down, a height with almost no rows can fall a fraction under the chrome.
    let lines_h = (height - chrome()).max(0.0);
    // The lines stand on the window's bottom edge, which stays put while it resizes, on a whole pixel: the layout
    // above them is rounded to pixels from the moving top, which made the text hop a pixel as the height changed.
    let floor = {
        let place = p.place("chat");
        let y = p.resolve("chat", &place, height).y + height - super::room_margin().bottom as f32;
        (y * ppp).round() / ppp
    };
    let mut button = (Rect::NOTHING, false);
    // Below its chrome it folds into its bottom edge, what rides on it going down with it.
    // The hidden tabs out of `p` for the frame (the window's closure can't borrow it), back after.
    let hidden = std::mem::take(p.chat_hidden);
    let r = p.show(
        "chat",
        Show {
            size: room_default(p),
            resizable: true,
            height: Some(height),
            fold: total / height,
            full: Some(full),
            alpha: s.bg,
            ..Default::default()
        },
        |ui, room| {
            ui.spacing_mut().item_spacing.y = 0.0;
            button = tabs(ui, m, s.bg.max(0.35), &v.unread, &hidden);
            ui.add_space(GAP);
            let log_height = conversation_bar(ui,m,tab,lines_h,row,v.input.is_some());
            let (area, resp) = ui.allocate_exact_size(vec2(ui.available_width(), log_height), Sense::click_and_drag());
            let wrap = wrap_width(room);
            let input_r = v
                .input
                .as_ref()
                .map(|_| Rect::from_min_max(pos2(area.min.x, floor - row - 5.0), pos2(area.max.x, floor + 5.0)));
            let base = floor - if lift { 2.0 * row } else { 0.0 } + s.slide as f32 * row / 16.0;
            let top = area.min.y.max(base - s.draw_n as f32 * row);
            // Room left of the lines for the mention mark.
            let clip = Rect::from_min_max(
                pos2(area.min.x - 10.0, top),
                pos2(area.max.x + 8.0, input_r.map_or(floor + if s.slide == 0 { 4.0 } else { 0.0 }, |r| r.min.y)),
            );
            let painter = ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()));
            // Timeless XI: the wheel scrolls back through the window's lines (owner 2026-12-11), up to the oldest kept.
            let showing = v.lines.iter().filter(|l| shows(tab, l.3, battle_in_all)).count();
            if resp.hovered() {
                let d = ui.input(|i| i.smooth_scroll_delta.y) / row + m.chat_wheel.get();
                let steps = d.trunc();
                m.chat_wheel.set(d - steps);
                let back = (m.chat_back.get() as f32 + steps).clamp(0.0, showing.saturating_sub(1) as f32);
                m.chat_back.set(back as usize);
            }
            let back = m.chat_back.get().min(showing.saturating_sub(1));
            let mut skipped = 0;
            let mut y = base + if back > 0 { 0.0 } else { s.pending as f32 * row };
            let mut newest = None;
            let mut page_end = None;
            let sel = *m.log_sel.borrow();
            let mut drawn: chatsel::Drawn = Vec::new();
            let mut whole_k: Vec<usize> = Vec::new();
            // Timeless XI: the chips' column, and a little room between lines.
            let (gut, space) = (chatlook::gutter(size), (size * 0.2).round());
            for (i, (st, line, c, mode, named, k)) in v.lines.iter().enumerate().rev() {
                if !shows(tab, *mode, battle_in_all) {
                    continue;
                }
                if skipped < back {
                    skipped += 1;
                    continue;
                }
                if y <= clip.min.y {
                    break;
                }
                let look = chatlook::look(line, *mode);
                let page = v.page.as_ref().is_some_and(|(index, _)| index == k);
                let reserve = if page { row * 1.6 + 9. } else { 0. };
                let galley = painter.layout_job(styled_job(
                    (st, m.theme.color("muted")), line, *c, &font, (wrap - gut - reserve).max(1.), &look,
                ));
                y -= galley.size().y + space;
                // Scrolled back, every line shows in full (the idle fade is for the newest).
                let a = if back > 0 || tab == TELL_TAB { 1.0 } else { v.alpha.get(i).copied().unwrap_or(1.0) };
                let mut lp = painter.clone();
                lp.multiply_opacity(a);
                let whole = Rect::from_min_size(pos2(area.min.x, y), vec2(gut + galley.size().x, galley.size().y));
                if *named {
                    mention_mark(&lp, m, whole);
                }
                let first = galley.rows.first().map_or(row, |r| r.rect().height());
                chatlook::decorate(&lp, &look, whole, first, size, colour(*c), 1.0);
                if page {
                    page_end = galley.rows.last().map(|r| pos2(area.min.x + gut + r.rect().max.x, y + r.rect().center().y));
                }
                if newest.is_none() {
                    newest =
                        galley.rows.last().map(|r| pos2(area.min.x + gut + r.rect().max.x, y + r.rect().center().y));
                }
                let at = pos2(area.min.x + gut, y);
                if let Some(span) = sel.and_then(|s| s.span(*k, galley.text().chars().count())) {
                    chatsel::wash(&painter, m, &galley, at, span);
                }
                // Only lines inside the window's clip take the mouse.
                if at.y + galley.size().y > clip.min.y {
                    drawn.push((*k, at, galley.clone()));
                }
                if at.y >= clip.min.y - 0.5 {
                    whole_k.push(*k);
                    if tab == TELL_TAB && *mode == 12 && whole.max.y <= clip.max.y + 0.5 {
                        m.tell_read.borrow_mut().push(*k);
                    }
                }
                lp.galley(at, galley.clone(), m.theme.color("text"));
                icons(&lp, m, line, &galley, at);
            }
            chatsel::log_mouse(m, &resp, &drawn);
            // Timeless XI: new tells and party lines pushed out of the window stay at its top for a while.
            if back == 0 {
                let held: Vec<_> = v
                    .pinned
                    .iter()
                    .filter(|(k, _)| !whole_k.contains(k))
                    .filter_map(|&(k, a)| v.lines.iter().find(|l| l.5 == k).map(|l| (l, a)))
                    .filter(|(l, _)| shows(tab, l.3, battle_in_all))
                    .collect();
                if !held.is_empty() {
                    let jobs: Vec<_> = held
                        .iter()
                        .map(|(l, a)| {
                            let look = chatlook::look(l.1, l.3);
                            let g = painter.layout_job(styled_job(
                                (&l.0, m.theme.color("muted")),
                                l.1,
                                l.2,
                                &font,
                                wrap - gut - 8.0,
                                &look,
                            ));
                            (g, look, colour(l.2), *a)
                        })
                        .collect();
                    let hh: f32 = jobs.iter().map(|j| j.0.size().y + space).sum::<f32>() + 6.0;
                    let band = Rect::from_min_size(pos2(area.min.x - 6.0, clip.min.y), vec2(area.width() + 10.0, hh));
                    let ba = jobs.iter().map(|j| j.3).fold(0.0, f32::max);
                    let bp = ui.painter().with_clip_rect(clip.expand2(vec2(0.0, 0.0)).intersect(ui.clip_rect()));
                    bp.add(
                        egui::epaint::Shadow {
                            offset: [0, 2],
                            blur: 8,
                            spread: 0,
                            color: Color32::from_black_alpha((110.0 * ba) as u8),
                        }
                        .as_shape(band, 5.0),
                    );
                    bp.rect_filled(band, 5.0, m.theme.color("charcoal").gamma_multiply(0.94 * ba));
                    let mut yy = band.min.y + 3.0;
                    for (g, look, c, a) in jobs {
                        let mut lp = bp.clone();
                        lp.multiply_opacity(a);
                        lp.rect_filled(
                            Rect::from_min_size(pos2(band.min.x + 2.0, yy + 1.0), vec2(2.5, g.size().y - 2.0)),
                            1.0,
                            c,
                        );
                        let whole = Rect::from_min_size(pos2(area.min.x + 2.0, yy), vec2(gut + g.size().x, g.size().y));
                        let first = g.rows.first().map_or(row, |r| r.rect().height());
                        chatlook::decorate(&lp, &look, whole, first, size, c, 1.0);
                        let h = g.size().y;
                        lp.galley(pos2(area.min.x + 2.0 + gut, yy), g, m.theme.color("text"));
                        yy += h + space;
                    }
                    bp.hline(
                        band.min.x + 4.0..=band.max.x - 4.0,
                        band.max.y - 0.5,
                        egui::Stroke::new(1.0, m.theme.color("gold").gamma_multiply(0.35 * ba)),
                    );
                    ui.ctx().request_repaint();
                }
            }
            if newest.is_none() && tab != 0 {
                empty_tab(&painter, m, tab, pos2(area.min.x, base - row), size);
            }
            let cue = if v.waiting { newest } else { page_end };
            if let (Some(at), Some(k)) = (cue, m.art.sprite("controls/key_enter")) {
                let kw = row * 1.6;
                if let Some((_, clicked)) = &v.page
                    && resp.clicked()
                    && resp.interact_pointer_pos().is_some_and(|p| (p.y - at.y).abs() <= row * 0.65)
                {
                    clicked.set(true);
                }
                if v.page.is_some() && !v.waiting {
                    let tip = at + egui::vec2(10., row * 0.19);
                    for (width, colour) in [(4., Color32::BLACK), (2., Color32::from_rgb(255, 229, 160))] {
                        painter.add(egui::Shape::line(vec![
                            tip - egui::vec2(4., 4.), tip, tip + egui::vec2(4., -4.)
                        ], egui::Stroke::new(width, colour)));
                    }
                } else {
                    painter.add(paint::image(&k, pos2(at.x + 6.0, at.y - kw / 4.0), kw, Color32::WHITE));
                }
            }
            // Scrolled back: how many newer lines are below, and a click (or scrolling down) back to the newest.
            if back > 0 {
                let label = match m.chat_since.get() {
                    0 => format!("↓ Latest · {back} below"),
                    n => format!("↓ Latest · {n} new"),
                };
                let f = FontId::proportional(m.theme.small - 1.0);
                let g = ui.painter().layout_no_wrap(label, f, m.theme.color("gold"));
                let bottom = input_r.map_or(floor, |r| r.min.y - 2.0);
                let pill = Rect::from_min_size(
                    pos2(area.max.x - g.size().x - 22.0, bottom - g.size().y - 8.0),
                    g.size() + vec2(16.0, 6.0),
                );
                let pr = ui.interact(pill, Id::unique("chat back to newest"), Sense::click());
                let edge = if pr.hovered() { m.theme.color("gold") } else { m.theme.color("bronze") };
                ui.painter().rect_filled(pill, 9.0, m.theme.color("charcoal"));
                ui.painter().rect_stroke(pill, 9.0, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
                ui.painter().galley(pill.min + vec2(8.0, 3.0), g, Color32::WHITE);
                if pr.clicked() {
                    m.chat_back.set(0);
                }
            }
            if let (Some(i), Some(r)) = (&v.input, input_r) {
                input(ui, m, i, t, size, r);
            }
            if back == 0 { draw_hint(ui, m, v.hint, area, &drawn); }
        },
    );
    selected(m, v, tab, battle_in_all);
    chatsel::draw_menu(p.ctx, m);
    if let Some(r) = r {
        m.chat_edge.set(Some((r, false)));
    }
    if button.1 {
        m.chat_settings.set(!m.chat_settings.get());
    }
    *p.chat_hidden = hidden;
    if r.is_some()
        && m.chat_settings.get()
        && settings(p.chat_profiles, p.ctx, m, button.0, p.chat_font, p.battle_in_all, p.condense, p.chat_hidden)
    {
        *p.changed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::{fitting, held, hold_alpha, mentions, tab_shown, tab_unread};

    /// Tabs past the settings button are left out, but the open one stays (the ones before it give way).
    #[test]
    fn tabs_fit_with_the_open_one() {
        let w = [(0, 50.0), (1, 50.0), (2, 50.0), (3, 50.0)];
        let ids = |v: Vec<(usize, f32)>| v.into_iter().map(|t| t.0).collect::<Vec<_>>();
        assert_eq!(ids(fitting(&w, 0, 1000.0)), [0, 1, 2, 3]);
        assert_eq!(ids(fitting(&w, 1, 160.0)), [0, 1, 2]);
        assert_eq!(ids(fitting(&w, 3, 160.0)), [0, 1, 3]);
        // All stays whatever is hidden.
        let hidden = vec!["All".to_string(), "Say".to_string()];
        assert!(tab_shown(&hidden, 0) && !tab_shown(&hidden, 1) && tab_shown(&hidden, 2));
    }

    /// The Tell tab counts the tells to us even across replies; the others every line they show.
    #[test]
    fn tell_count() {
        assert_eq!(tab_unread(2, &[12, 9, 12], false), 2);
        assert_eq!(tab_unread(2, &[12, 4, 9], false), 1, "reply is not a read receipt");
        assert_eq!(tab_unread(2, &[12, 4, 12], false), 2);
        assert_eq!(tab_unread(1, &[1, 9, 12], false), 2);
    }

    /// Others' tells and party lines are held 10 seconds at the top, the last second fading.
    #[test]
    fn held_lines() {
        assert!(held(12) && held(13) && !held(4) && !held(5) && !held(9));
        assert_eq!(hold_alpha(0.0), 1.0);
        assert_eq!(hold_alpha(8.9), 1.0);
        assert!((hold_alpha(9.5) - 0.5).abs() < 1e-6);
        assert_eq!(hold_alpha(10.0), 0.0);
    }

    /// All leaves out the quiet battle lines (food, items, buffs); the Battle tab keeps them.
    #[test]
    fn quiet_lines_battle_tab_only() {
        use super::super::super::combat::{BATTLE, QUIET};
        let q = BATTLE | QUIET | 7;
        assert!(!super::shows(0, q, true) && super::shows(super::BATTLE_TAB, q, true));
        assert!(super::shows(0, BATTLE | 7, true) && !super::shows(0, BATTLE | 7, false));
    }

    #[test]
    fn mention_words() {
        assert!(mentions("(Raven) lenon, cure me pls", "Lenon"));
        assert!(mentions("Raven : thanks Lenon!", "Lenon"));
        assert!(!mentions("Raven : Lenonade anyone?", "Lenon"));
        assert!(!mentions("Ninetails : hi", "Nine"));
        assert!(!mentions("anything", ""));
    }
}
