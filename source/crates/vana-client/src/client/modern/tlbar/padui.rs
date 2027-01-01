//! Timeless XI: the controller on screen (owner 2026-12-11): the cross hotbar (LT's eight slots and RT's, dimmed at
//! the bottom until a trigger is held, the held half lit; the expanded eight in the half pressed first), the slot
//! picker the pad drives, the first-time notice and tour, and the corner button guide. The slots and the pad's
//! buttons are client/timeless/hotbar.rs's (cross, PadJob); the notice's state is client/timeless/padx.rs's.

use super::super::super::World;
use super::super::super::timeless::hotbar::{self, PAD_BAR, PAD_SETS, PAD_VIEWS, TABS};
use super::super::super::timeless::padx::{self, Names};
use super::super::{Panels, Title};
use super::{View, icon, outlined, slot, slot_size};
use egui::{Align2, Color32, CornerRadius, FontId, Id, Order, Pos2, Rect, Sense, Shape, Stroke, pos2, vec2};
use std::time::Instant;

/// The d-pad's and the face buttons' spots around a diamond's centre: up, right, down, left.
const SPOTS: [(f32, f32); 4] = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)];
/// The cross slots' buttons in slot order: the d-pad, then Y, B, A, X (hotbar::CROSS).
const FACE: [char; 4] = ['Y', 'B', 'A', 'X'];

/// Each cross view's eight slots as drawn this frame (PAD_VIEWS * 8).
pub(super) fn views(p: &Panels, w: &World) -> Vec<View> {
    let now = Instant::now();
    let mut out = Vec::with_capacity(PAD_VIEWS * 8);
    for v in 0..PAD_VIEWS {
        for k in 0..8 {
            let b = PAD_BAR + v;
            let s = hotbar::slot_at(w, b, k);
            let (left, total) = s.as_ref().map_or((0.0, 0.0), |s| hotbar::recast(w, s));
            let press = w.tl_bar.pad_pressed[v][k]
                .map_or(0.0, |t| (1.0 - now.duration_since(t).as_secs_f32() / super::PRESS).max(0.0));
            let why = s.as_ref().and_then(|s| hotbar::why(w, s));
            out.push(View {
                why,
                count: s.as_ref().and_then(|s| hotbar::count(w, s)),
                mp: s.as_ref().and_then(|s| hotbar::mp_cost(w, s)),
                ring: why.is_none() && s.as_ref().and_then(|s| hotbar::in_range(w, s)) == Some(true),
                queued: w.tl_bar.queued.as_ref().is_some_and(|p| (p.bar, p.slot) == (b, k)),
                armed: hotbar::armed(w) == Some((b, k)),
                ws_ready: why.is_none() && matches!(s, Some(hotbar::Slot::Ability { id, .. }) if id < 0x200),
                target: s.as_ref().and_then(|s| hotbar::target_tag(s)).map(str::to_string),
                name: s.as_ref().map(|s| hotbar::name(w, s)).unwrap_or_default(),
                fighting: matches!(s, Some(hotbar::Slot::Attack)) && hotbar::engaged(w),
                icon: s.as_ref().and_then(|s| icon(p, w, s)),
                slot: s,
                left,
                total,
                press,
                flash: 0.0,
            });
        }
    }
    out
}

/// Whether the cross bar shows now: the pad used this session, the bar on, and the settings' when.
pub(super) fn bar_shown(w: &World) -> bool {
    let c = w.pad_cfg;
    if !c.on || !w.padx.used || w.tl_bar.job == 0 || w.padx.intro == padx::NOTICE {
        return false;
    }
    // A focused add-on owns the pad. An idle HUD must not obscure its controls
    // when the first button brings the cross bar above an already open menu.
    if hide_idle_bar(w.lua.focused(), w.tl_bar.cross_set.is_some(), w.padx.intro > padx::NOTICE) {
        return false;
    }
    w.tl_bar.cross_set.is_some()
        || w.tl_bar.pad_note.as_ref().is_some_and(|(_, at)| at.elapsed().as_secs_f32() < 1.4)
        || w.padx.intro > padx::NOTICE
        || match c.show {
            0 => true,
            2 => hotbar::engaged(w),
            _ => false,
        }
}

/// The cross bar: LT's half and RT's side by side, `above` the keyboard bars' top (or the screen's bottom).
pub(super) fn bar(ctx: &egui::Context, m: &super::super::Modern, w: &World, views: &[View], above: Option<f32>) {
    if !bar_shown(w) {
        return;
    }
    let n = padx::names(w);
    let held = w.tl_bar.cross_set;
    // The tour's first step lights the whole bar.
    let touring = w.padx.intro > padx::NOTICE;
    let (sz, _) = slot_size(w);
    let sz = (sz * 0.84).round();
    let step = sz * 1.04;
    let screen = ctx.content_rect();
    let half_w = step * 6.4;
    let height = step * 3.0 + 26.0;
    let bottom = above.map_or(screen.max.y - 10.0, |y| y - 8.0).min(screen.max.y - 10.0);
    let rect = Rect::from_min_max(
        pos2(screen.center().x - half_w - 10.0, bottom - height),
        pos2(screen.center().x + half_w + 10.0, bottom),
    );
    let set = w.tl_bar.pad.get(&w.tl_bar.job).map_or(0, |j| j.set);
    egui::Area::new(Id::unique("tl pad cross bar")).order(Order::Middle).fixed_pos(screen.min).interactable(false).show(
        ctx,
        |ui| {
            let mut painter = ui.painter().clone();
            let lit_any = held.is_some() || touring;
            let anim = ctx.animate_value_with_time(Id::unique("tl pad cross lit"), if lit_any { 1.0 } else { 0.0 }, 0.12);
            painter.multiply_opacity(0.55 + 0.45 * anim);
            let mut bg = m.theme.color("surface");
            bg = Color32::from_rgba_unmultiplied(bg.r(), bg.g(), bg.b(), 190);
            painter.rect(rect, CornerRadius::same(12), bg, Stroke::new(1.0, m.theme.color("bronze")), egui::StrokeKind::Outside);
            // The job and the set over the middle.
            let job = hotbar::job_name(w.tl_bar.job);
            let label = if w.pad_cfg.sets { format!("{job}  ·  Set {} of {PAD_SETS}", set + 1) } else { job.to_string() };
            outlined(&painter, pos2(rect.center().x, rect.min.y + 3.0), Align2::CENTER_TOP, &label, 11.5, m.theme.color("gold"));
            for half in 0..2 {
                // The expanded view shows in the half whose trigger went first.
                let view = match held {
                    Some(v) if v >= 2 && v - 2 == half => v,
                    _ => half,
                };
                let lit = touring || held.is_some_and(|v| v == half || (v >= 2 && v - 2 == half));
                let cx = rect.center().x + if half == 0 { -half_w / 2.0 - 4.0 } else { half_w / 2.0 + 4.0 };
                let cy = rect.min.y + 20.0 + step * 1.5;
                let mut hp = painter.clone();
                if held.is_some() && !lit {
                    hp.multiply_opacity(0.35);
                }
                let (trig, other) = if half == 0 { (n.lt, n.rt) } else { (n.rt, n.lt) };
                let title = if view >= 2 { format!("{trig} then {other}") } else { trig.to_string() };
                let tc = if lit { m.theme.color("gold") } else { m.theme.color("text") };
                outlined(&hp, pos2(cx, rect.min.y + 3.0), Align2::CENTER_TOP, &title, 11.5, tc);
                for k in 0..8 {
                    let side = if k < 4 { -step * 1.6 } else { step * 1.6 };
                    let (dx, dy) = SPOTS[k % 4];
                    let c = pos2(cx + side + dx * step, cy + dy * step);
                    let r = Rect::from_center_size(c, vec2(sz, sz));
                    slot(ui, m, &hp, r, &views[view * 8 + k], "", lit, false, false);
                    if k < 4 {
                        dpad_mark(&hp, r.min + vec2(9.0, 9.0), k, m.theme.color("text"));
                    } else {
                        face(&hp, r.min + vec2(9.0, 9.0), 6.0, FACE[k - 4], n.ps);
                    }
                }
            }
            // Explain assignment where the player is choosing a slot.
            if held.is_some() && w.pad_cfg.guide && !touring
                && !w.tl_bar.pad_note.as_ref().is_some_and(|(_, at)| at.elapsed().as_secs_f32() < 1.4)
            {
                let hint = if w.tl_bar.locked {
                    "Unlock the hotbar to edit slots".to_owned()
                } else if w.tl_bar.cross_prev & (1u64 << hotbar::PAD_BACK) != 0 {
                    "Press a direction or face button to edit that slot".to_owned()
                } else {
                    format!("Keep holding the trigger. Hold {} and press a slot to assign it.", n.view)
                };
                outlined(&painter, pos2(rect.center().x, rect.min.y - 6.0), Align2::CENTER_BOTTOM,
                    &hint, 14.0, m.theme.color("gold"));
            }
            // A short confirmation above the bar.
            if let Some((note, at)) = &w.tl_bar.pad_note {
                let t = at.elapsed().as_secs_f32();
                if t < 1.4 {
                    let mut np = painter.clone();
                    np.multiply_opacity((1.4 - t).min(1.0));
                    outlined(&np, pos2(rect.center().x, rect.min.y - 6.0), Align2::CENTER_BOTTOM, note, 14.0, m.theme.color("gold"));
                    ctx.request_repaint();
                }
            }
        },
    );
    if held.is_some() || w.tl_bar.pad_note.as_ref().is_some_and(|(_, at)| at.elapsed().as_secs_f32() < 1.4) {
        ctx.request_repaint();
    }
}

/// A small arrow for a d-pad slot (up, right, down, left) around `c`.
fn dpad_mark(p: &egui::Painter, c: Pos2, dir: usize, col: Color32) {
    let (dx, dy) = SPOTS[dir];
    let (fx, fy) = (dx * 5.0, dy * 5.0);
    let (sx, sy) = (-dy * 4.0, dx * 4.0);
    let tip = c + vec2(fx, fy);
    let base = c - vec2(fx, fy) * 0.4;
    let pts = vec![tip, base + vec2(sx, sy), base - vec2(sx, sy)];
    p.add(Shape::convex_polygon(pts, col, Stroke::new(1.0, Color32::from_black_alpha(180))));
}

/// A face button's mark: Xbox's coloured letter in a dark disc, or PlayStation's shape (drawn, not a font glyph).
pub(super) fn face(p: &egui::Painter, c: Pos2, r: f32, which: char, ps: bool) {
    p.circle_filled(c, r + 1.5, Color32::from_black_alpha(190));
    if ps {
        let st = Stroke::new(1.6, match which {
            'Y' => Color32::from_rgb(0x4f, 0xd1, 0xa0),
            'B' => Color32::from_rgb(0xf0, 0x5a, 0x5a),
            'A' => Color32::from_rgb(0x7f, 0xa8, 0xff),
            _ => Color32::from_rgb(0xe8, 0x8c, 0xd8),
        });
        let s = r * 0.62;
        match which {
            'Y' => {
                let pts = vec![c + vec2(0.0, -s), c + vec2(s * 0.95, s * 0.7), c + vec2(-s * 0.95, s * 0.7)];
                p.add(Shape::closed_line(pts, st));
            }
            'B' => {
                p.circle_stroke(c, s, st);
            }
            'A' => {
                p.line_segment([c + vec2(-s, -s), c + vec2(s, s)], st);
                p.line_segment([c + vec2(s, -s), c + vec2(-s, s)], st);
            }
            _ => {
                p.rect_stroke(Rect::from_center_size(c, vec2(s * 1.7, s * 1.7)), CornerRadius::ZERO, st, egui::StrokeKind::Middle);
            }
        }
    } else {
        let col = match which {
            'Y' => Color32::from_rgb(0xf2, 0xc9, 0x4c),
            'B' => Color32::from_rgb(0xf0, 0x5a, 0x5a),
            'A' => Color32::from_rgb(0x6c, 0xd0, 0x6a),
            _ => Color32::from_rgb(0x5a, 0x9c, 0xf0),
        };
        p.text(c, Align2::CENTER_CENTER, which.to_string(), FontId::proportional(r * 1.5), col);
    }
}

/// A button's name with its mark: face buttons as their mark, the rest as a small key cap.
fn key(ui: &mut egui::Ui, m: &super::super::Modern, n: &Names, b: &str, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let face_of = match b {
            "A" => Some('A'),
            "B" => Some('B'),
            "X" => Some('X'),
            "Y" => Some('Y'),
            _ => None,
        };
        match face_of {
            Some(f) => {
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                face(ui.painter(), r.center(), 7.0, f, n.ps);
            }
            None => {
                let cap = egui::RichText::new(b).size(11.0).strong().color(m.theme.color("text"));
                egui::Frame::new()
                    .fill(Color32::from_black_alpha(160))
                    .stroke(Stroke::new(1.0, m.theme.color("bronze")))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(5, 1))
                    .show(ui, |ui| ui.label(cap));
            }
        }
        ui.label(egui::RichText::new(text).color(m.theme.color("text")));
    });
}

/// A button's pad name for the hints: the trigger and bumper names, else the face letter (drawn as its mark).
fn pad_name(n: &Names, b: &str) -> String {
    match b {
        "LT" => n.lt.into(),
        "RT" => n.rt.into(),
        "LB" => n.lb.into(),
        "RB" => n.rb.into(),
        "View" => n.view.into(),
        "Start" => n.start.into(),
        x => x.into(),
    }
}

/// The slot picker the pad drives (View + a cross slot): the tabs, the list with its cursor, and the buttons.
pub(super) fn picker(p: &mut Panels, w: &mut World) {
    let Some(pick) = w.tl_bar.pad_pick else { return };
    let tab = pick.tab.min(TABS.len() - 1);
    let rows = hotbar::choices(w, tab);
    let icons: Vec<Option<(egui::TextureId, Rect)>> = rows.iter().map(|s| icon(p, w, s)).collect();
    let names: Vec<String> = rows.iter().map(|s| hotbar::name(w, s)).collect();
    let usable: Vec<bool> = rows.iter().map(|s| hotbar::usable(w, s)).collect();
    let current = hotbar::slot_at(w, PAD_BAR + pick.view, pick.k);
    let m = p.m;
    let n = padx::names(w);
    let (trig, other) = if pick.view % 2 == 0 { (n.lt, n.rt) } else { (n.rt, n.lt) };
    let bar_name = if pick.view >= 2 { format!("{trig} then {other}") } else { trig.to_string() };
    let spot = ["Up", "Right", "Down", "Left", "Y", "B", "A", "X"][pick.k.min(7)];
    let spot = match (n.ps, spot) {
        (true, "Y") => "Triangle",
        (true, "B") => "Circle",
        (true, "A") => "Cross",
        (true, "X") => "Square",
        (_, s) => s,
    };
    let set = w.tl_bar.pad.get(&w.tl_bar.job).map_or(1, |j| j.set+1);
    let title = if pick.view<2 {format!("Set {set} · {bar_name} · {spot}")} else {format!("Expanded · {bar_name} · {spot}")};
    let mut chosen: Option<Option<hotbar::Slot>> = None;
    let mut close = false;
    let mut pick_tab = None;
    p.panel("tl_pad_picker", Some(Title { icon: None, text: &title, note: Some("Choose an action"), name: false }), 400.0, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(pad_name(&n, "LB")).size(11.0).color(m.theme.color("muted")));
            for (i, t) in TABS.iter().enumerate() {
                if ui.selectable_label(i == tab, *t).clicked() {
                    pick_tab = Some(i);
                }
            }
            ui.label(egui::RichText::new(pad_name(&n, "RB")).size(11.0).color(m.theme.color("muted")));
        });
        let assigned = match &current {
            Some(hotbar::Slot::Command { line }) if hotbar::artisan_label(line).is_none() => "Current shortcut · Command".to_owned(),
            Some(s) => format!("Current shortcut · {}", hotbar::name(w, s)),
            None => "Empty slot".to_owned(),
        };
        ui.label(egui::RichText::new(assigned).color(m.theme.color("gold")));
        if let Some(change)=w.tl_bar.pending_pad_change(pick.view,pick.k) {
            let msg=match change {
                Some(s)=>format!("Confirm again to replace with {}.",hotbar::name(w,s)),
                None=>"Choose Clear again to empty this slot.".into()
            };
            ui.colored_label(m.theme.color("gold"),msg);
        } else if let Some(s)=rows.get(pick.row) {
            let detail=hotbar::library::detail(w,s);
            if !detail.is_empty(){ui.label(detail);}
        }
        ui.add_space(4.0);
        egui::ScrollArea::vertical().max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
            if rows.is_empty() {
                ui.label(egui::RichText::new("No actions here for this job. Move left or right to change tabs.").color(m.theme.color("muted")));
            }
            for (i, s) in rows.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                let pt = ui.painter();
                let cursor = i == pick.row;
                let on = current.as_ref() == Some(s);
                if cursor {
                    pt.rect_filled(r, CornerRadius::same(4), m.theme.color("focus").gamma_multiply(0.3));
                    pt.rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, m.theme.color("focus")), egui::StrokeKind::Inside);
                    let changed=ui.data_mut(|d| {
                        let id=egui::Id::unique("pad picker row");
                        let old=d.get_temp::<(usize,usize)>(id);
                        d.insert_temp(id,(tab,pick.row));
                        old!=Some((tab,pick.row))
                    });
                    if changed {resp.scroll_to_me(None);}
                } else if resp.hovered() || on {
                    pt.rect_filled(r, CornerRadius::same(4), Color32::from_white_alpha(14));
                }
                let ir = Rect::from_min_size(r.min + vec2(4.0, 3.0), vec2(24.0, 24.0));
                match icons[i] {
                    Some((t, uv)) => {
                        pt.image(t, ir, uv, Color32::WHITE);
                    }
                    None => super::glyph(m, pt, ir.expand(2.0), s),
                }
                let col = if usable[i] { m.theme.color("text") } else { m.theme.color("muted") };
                pt.text(pos2(ir.max.x + 10.0, r.center().y), Align2::LEFT_CENTER, &names[i], FontId::proportional(m.theme.ui), col);
                if on {
                    pt.text(pos2(r.max.x - 8.0, r.center().y), Align2::RIGHT_CENTER, "In this slot", FontId::proportional(11.0), m.theme.color("muted"));
                }
                if resp.clicked() {
                    chosen = Some(Some(s.clone()));
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            // Confirm and cancel as the Confirm Button setting has them.
            let (place, back) = if w.pad_cfg.swap { ("B", "A") } else { ("A", "B") };
            key(ui, m, &n, place, if current.is_some() { "Replace" } else { "Assign" });
            ui.add_space(8.0);
            key(ui, m, &n, "Y", "Clear");
            ui.add_space(8.0);
            key(ui, m, &n, back, "Back");
            ui.add_space(8.0);
            key(ui, m, &n, &format!("{} {}", pad_name(&n, "LB"), pad_name(&n, "RB")), "Tabs");
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(current.is_some(), egui::Button::new("Clear Slot")).clicked() {
                chosen = Some(None);
            }
            if ui.button("Close").clicked() {
                close = true;
            }
        });
    });
    if let Some(t) = pick_tab
        && let Some(pp) = w.tl_bar.pad_pick.as_mut()
    {
        (pp.tab, pp.row) = (t, 0);
        w.tl_bar.pad_guard=None;
    }
    if let Some(s) = chosen {
        if hotbar::pad_put(w, pick.view, pick.k, s) {w.tl_bar.pad_pick = None;}
    } else if close {
        w.tl_bar.pad_guard=None;
        w.tl_bar.pad_pick = None;
    }
}

/// The first-time notice, the tour's cards, and the corner guide.
pub(super) fn intro(ctx: &egui::Context, m: &super::super::Modern, w: &World) {
    let n = padx::names(w);
    // Confirm and cancel as the Confirm Button setting has them (padx::input reads them so).
    let (ok, no) = if w.pad_cfg.swap { ("B", "A") } else { ("A", "B") };
    let screen = ctx.content_rect();
    let card = |id: &str, at: Pos2, anchor: Align2, add: &mut dyn FnMut(&mut egui::Ui)| {
        egui::Area::new(Id::unique(id)).order(Order::Foreground).pivot(anchor).fixed_pos(at).interactable(false).show(ctx, |ui| {
            egui::Frame::new()
                .fill(m.theme.color("surface").gamma_multiply(0.97))
                .stroke(Stroke::new(1.0, m.theme.color("gold")))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(16))
                .show(ui, |ui| {
                    ui.set_max_width(400.0);
                    add(ui);
                });
        });
    };
    match w.padx.intro {
        0 => {}
        padx::NOTICE => {
            let name = if w.padx.name.is_empty() { "Your controller".to_string() } else { w.padx.name.clone() };
            card("tl pad notice", pos2(screen.center().x, screen.min.y + screen.height() * 0.22), Align2::CENTER_TOP, &mut |ui| {
                ui.label(egui::RichText::new("Controller connected").size(18.0).strong().color(m.theme.color("gold")));
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(format!(
                        "{name} is ready. Hold {} or {} for your actions. Tap {} in the field for Quick Chat.",
                        n.lt, n.rt, n.rb
                    ))
                    .color(m.theme.color("text")),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    key(ui, m, &n, ok, "Show me");
                    ui.add_space(14.0);
                    key(ui, m, &n, no, "Not now");
                });
            });
        }
        s => {
            let (title, line) = padx::step_text(&n, s);
            let at = pos2(screen.center().x, screen.min.y + screen.height() * 0.30);
            card("tl pad tour", at, Align2::CENTER_TOP, &mut |ui| {
                ui.label(egui::RichText::new(format!("Step {} of 3", s - 1)).size(11.0).color(m.theme.color("muted")));
                ui.label(egui::RichText::new(&title).size(17.0).strong().color(m.theme.color("gold")));
                ui.add_space(4.0);
                ui.label(egui::RichText::new(&line).color(m.theme.color("text")));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    key(ui, m, &n, ok, if s >= padx::TOUR_LAST { "Done" } else { "Next" });
                    ui.add_space(14.0);
                    key(ui, m, &n, no, "Skip");
                });
            });
        }
    }
    // The corner guide: the main buttons while the pad is in use.
    let a = padx::guide_alpha(w);
    if a > 0.0 && w.padx.intro == 0 && w.tl_bar.pad_pick.is_none() {
        egui::Area::new(Id::unique("tl pad guide"))
            .order(Order::Middle)
            .pivot(Align2::RIGHT_BOTTOM)
            .fixed_pos(screen.max - vec2(14.0, 14.0))
            .interactable(false)
            .show(ctx, |ui| {
                ui.multiply_opacity(a * 0.92);
                egui::Frame::new()
                    .fill(Color32::from_black_alpha(150))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            key(ui, m, &n, "X", "Menu");
                            ui.add_space(6.0);
                            key(ui, m, &n, "Y", "Windows");
                            ui.add_space(6.0);
                            key(ui, m, &n, &format!("{} {}", n.lt, n.rt), "Actions");
                        });
                    });
            });
        if a < 1.0 {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }
}

fn hide_idle_bar(focused: bool, held: bool, in_tour: bool) -> bool {
    focused && !held && !in_tour
}

#[test]
fn companion_menu_only_suppresses_the_idle_crossbar() {
    assert!(hide_idle_bar(true, false, false));
    assert!(!hide_idle_bar(false, false, false));
    assert!(!hide_idle_bar(true, true, false));
    assert!(!hide_idle_bar(true, false, true));
}
