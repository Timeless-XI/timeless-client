//! Timeless XI: Seam Studio's window and its marks in the view (timeless/seamstudio.rs). In HD Lab's look.

use super::super::World;
use super::super::timeless::seamstudio::{self as st, KINDS, Kind, Side, f, json_path, num, v3};
use egui::{Color32, Context, CornerRadius, Id, Pos2, RichText, Stroke, pos2, vec2};
use glam::{Vec2, Vec3};
use serde_json::{Value, json};

fn gold() -> Color32 {
    Color32::from_rgb(214, 225, 240)
}
fn text() -> Color32 {
    Color32::from_rgb(230, 236, 245)
}
fn muted() -> Color32 {
    Color32::from_rgb(152, 163, 184)
}
fn focus() -> Color32 {
    Color32::from_rgb(143, 178, 230)
}
fn sand() -> Color32 {
    Color32::from_rgb(227, 201, 142)
}
fn red() -> Color32 {
    Color32::from_rgb(224, 96, 108)
}
fn green() -> Color32 {
    Color32::from_rgb(120, 200, 140)
}

fn hint(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).small().color(muted()));
}

fn choice(ui: &mut egui::Ui, on: bool, label: &str) -> egui::Response {
    let t = RichText::new(label).color(if on { Color32::from_rgb(10, 11, 18) } else { text() });
    let b = egui::Button::new(if on { t.strong() } else { t }).corner_radius(CornerRadius::same(4));
    ui.add(if on { b.fill(focus()) } else { b })
}

fn section(ui: &mut egui::Ui, title: &str, open: bool, body: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(RichText::new(title).strong().color(gold()))
        .id_salt(("seam studio", title))
        .default_open(open)
        .show(ui, body);
}

/// What a missing number means (the reader's default).
fn default_for(key: &str) -> Option<f32> {
    match key {
        "bright" | "scale" => Some(1.0),
        "band_up" | "band_down" | "margin" => Some(0.0),
        _ => None,
    }
}

/// A number of the document at `path` as a drag field; a drag is one undo step.
fn num_field(ui: &mut egui::Ui, w: &mut World, label: &str, path: &[&str], speed: f32, tip: &str) -> bool {
    let have = w.seamstudio.doc.as_ref().and_then(|d| json_path(d, path)).filter(|v| v.is_number()).map(f);
    let Some(cur) = have.or_else(|| path.last().and_then(|k| default_for(k))) else {
        ui.label(RichText::new(format!("{label}: -")).color(muted()));
        return false;
    };
    let mut x = cur;
    let r = ui
        .horizontal(|ui| {
            ui.label(RichText::new(label).color(text()));
            ui.add(egui::DragValue::new(&mut x).speed(speed).max_decimals(4))
        })
        .inner;
    let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
    if x != cur {
        let parts: Vec<String> = path.iter().map(|s| s.to_string()).collect();
        let set = move |d: &mut Value| {
            let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
            st::json_set(d, &refs, num(x));
        };
        if r.dragged() && !r.drag_started() {
            w.seamstudio.tweak(set);
        } else {
            w.seamstudio.edit(set);
        }
        return true;
    }
    false
}

/// A yes / no of the document at `path` (absent: `default`).
fn bool_field(ui: &mut egui::Ui, w: &mut World, label: &str, path: &[&str], default: bool, tip: &str) {
    let cur = w.seamstudio.doc.as_ref().and_then(|d| json_path(d, path)).and_then(|v| v.as_bool()).unwrap_or(default);
    let mut x = cur;
    let r = ui.checkbox(&mut x, RichText::new(label).color(text()));
    if !tip.is_empty() {
        r.on_hover_text(tip);
    }
    if x != cur {
        let path: Vec<String> = path.iter().map(|s| s.to_string()).collect();
        w.seamstudio.edit(|d| {
            let p: Vec<&str> = path.iter().map(String::as_str).collect();
            st::json_set(d, &p, json!(x));
        });
    }
}

impl super::Modern {
    /// Seam Studio's window, and its marks over the view.
    pub fn tl_seam(&self, ctx: &Context, w: &mut World) {
        if !w.seamstudio.open {
            return;
        }
        overlay(ctx, w);
        let mut open = true;
        egui::Window::new(RichText::new("Seam Studio").color(gold()))
            .id(Id::unique("tl seam studio"))
            .open(&mut open)
            .default_pos([ctx.content_rect().max.x - 440.0, 60.0])
            .default_size(vec2(410.0, 700.0))
            .resizable(true)
            .collapsible(true)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(17, 20, 29, 240))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(92, 107, 133)))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, true])
                    .max_height(ctx.content_rect().height() * 0.85)
                    .show(ui, |ui| body(ui, w));
            });
        if !open {
            st::close(w);
        }
        // A click in the view while picking: the piece under the mouse.
        if w.seamstudio.picking {
            ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
            let click = ctx.input(|i| i.pointer.primary_clicked().then(|| i.pointer.interact_pos()).flatten());
            if let Some(p) = click
                && !ctx.is_pointer_over_egui()
            {
                let screen = ctx.content_rect().size();
                w.seamstudio.picking = false;
                match st::pick_at(w, Vec2::new(p.x, p.y), Vec2::new(screen.x, screen.y)) {
                    Some(sel) => {
                        w.seamstudio.selected = Some(sel);
                        w.seamstudio.side = if Some(sel.0) == w.zone { Side::Here } else { Side::Across };
                    }
                    None => w.seamstudio.say("Nothing there within reach of the line."),
                }
            }
        }
    }
}

fn body(ui: &mut egui::Ui, w: &mut World) {
    if let Some(e) = &w.seamstudio.error {
        ui.label(RichText::new(e).color(red()));
    }
    let Some(zone) = w.zone else {
        hint(ui, "Waiting for the zone.");
        return;
    };
    // The border
    let list = w.seamstudio.doc.as_ref().map(|d| st::borders_here(d, zone)).unwrap_or_default();
    if list.is_empty() {
        hint(ui, "No seamless border touches this zone. Walk to one (or add it to borders.json).");
        return;
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new("Border").color(text()));
        let cur = w.seamstudio.border.clone().unwrap_or_default();
        egui::ComboBox::from_id_salt("seam studio border").selected_text(&cur).width(280.0).show_ui(ui, |ui| {
            for (name, c) in &list {
                let d = c.distance(w.pos);
                if ui.selectable_label(*name == cur, format!("{name}  ({d:.0} yalms)")).clicked() {
                    w.seamstudio.border = Some(name.clone());
                    w.seamstudio.selected = None;
                    w.seamstudio.dress_edit = None;
                }
            }
        });
    });
    let Some(b) = st::border_now(w) else {
        hint(
            ui,
            "This border isn't in force: it is marked off and the client wasn't started with FFXI_SEAMLESS_ALL (use \
             run_studio.bat).",
        );
        return;
    };
    let across = b.from(zone).map(|(z, _)| z).unwrap_or(zone);
    let dist = b.centre(zone).map_or(0.0, |c| c.distance(w.pos));
    let off = w.seamstudio.border_doc().and_then(|d| d["off"].as_bool()).unwrap_or(false);
    hint(
        ui,
        &format!(
            "Zone {zone} (you are here) and zone {across}. You are {dist:.0} yalms from the line; the zone across is \
             drawn within {:.0}.{}",
            b.draw,
            if off { " Marked off: not shipped." } else { "" }
        ),
    );
    // File
    ui.horizontal_wrapped(|ui| {
        if ui.add_enabled(w.seamstudio.can_undo(), egui::Button::new("Undo")).clicked() {
            w.seamstudio.undo();
        }
        if ui.add_enabled(w.seamstudio.can_redo(), egui::Button::new("Redo")).clicked() {
            w.seamstudio.redo();
        }
        let save = egui::Button::new(RichText::new("Save").strong().color(Color32::from_rgb(10, 11, 18)))
            .fill(if w.seamstudio.dirty { sand() } else { focus() });
        if ui.add(save).on_hover_text(st::save_path().display().to_string()).clicked() {
            st::save(w);
        }
        if ui.button("Revert").on_hover_text("Back to the saved file (Undo brings it back).").clicked() {
            st::revert(w);
        }
        let busy = w.seamstudio.rebuilding.is_some();
        let label = if busy { "Rebuilding..." } else { "Rebuild zones" };
        if ui
            .add_enabled(!busy, egui::Button::new(RichText::new(label).color(text())))
            .on_hover_text("Loads both zones again with the dressings as they are now: walls, floors, hidden pieces and textures, moved lamps.")
            .clicked()
        {
            st::rebuild(w);
        }
    });
    if w.seamstudio.dirty {
        hint(ui, "Unsaved changes. The fit and the cuts are live; Build, hidden textures and lamps need Rebuild.");
    }
    if let Some((note, at)) = &w.seamstudio.note
        && at.elapsed().as_secs_f32() < 8.0
    {
        ui.label(RichText::new(note).color(sand()));
    }
    ui.separator();

    section(ui, "View", true, |ui| view_section(ui, w));
    section(ui, "Fit", true, |ui| fit_section(ui, w));
    section(ui, "Cuts & door", false, |ui| cut_section(ui, w));
    section(ui, "Elements", true, |ui| elements_section(ui, w, zone, across));
    section(ui, "Textures", false, |ui| textures_section(ui, w, zone, across));
    section(ui, "Build", false, |ui| build_section(ui, w, zone, across));
    section(ui, "Lights", false, |ui| lights_section(ui, w, zone, across));
}

fn view_section(ui: &mut egui::Ui, w: &mut World) {
    ui.horizontal_wrapped(|ui| {
        if choice(ui, !w.seamstudio.camera_on, "Game camera").clicked() {
            w.seamstudio.camera_on = false;
        }
        if choice(ui, w.seamstudio.camera_on, "Studio camera").clicked() {
            if w.seamstudio.orbit.is_none() {
                st::start_camera(w);
            }
            w.seamstudio.camera_on = true;
        }
        if ui.button("Over the line").clicked() {
            st::start_camera(w);
        }
        if ui.button("Look back").clicked() {
            st::start_camera(w);
            if let Some(o) = w.seamstudio.orbit.as_mut() {
                o.yaw += std::f32::consts::PI;
            }
        }
        if ui
            .button("Stand across")
            .on_hover_text("Puts you on the other side of the line (local server's !pos), so you see the seam as that zone does. The camera stays where it was.")
            .clicked()
        {
            st::stand_across(w);
        }
        if ui.button("From above").clicked() {
            st::start_camera(w);
            if let Some(o) = w.seamstudio.orbit.as_mut() {
                o.pitch = 1.4;
                o.dist = 30.0;
            }
        }
    });
    if w.seamstudio.camera_on {
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width().min(380.0), 120.0), egui::Sense::click_and_drag());
        ui.painter().rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(28, 33, 46));
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "drag: turn   Shift+drag: move   wheel: closer / further\nCtrl+drag: up / down",
            egui::FontId::proportional(12.0),
            muted(),
        );
        if let Some(o) = w.seamstudio.orbit.as_mut() {
            let d = r.drag_delta();
            let (shift, ctrl) = ui.input(|i| (i.modifiers.shift, i.modifiers.ctrl));
            if d != egui::Vec2::ZERO {
                if shift {
                    let fwd = Vec3::new(o.yaw.cos(), 0.0, o.yaw.sin());
                    let right = Vec3::new(-fwd.z, 0.0, fwd.x);
                    let k = o.dist * 0.004;
                    o.target += right * -d.x * k + fwd * d.y * k;
                } else if ctrl {
                    o.target.y += d.y * o.dist * 0.003;
                } else {
                    o.yaw += d.x * 0.008;
                    o.pitch = (o.pitch + d.y * 0.006).clamp(-1.2, 1.5);
                }
            }
            if r.hovered() {
                let wheel = ui.input(|i| i.smooth_scroll_delta.y);
                if wheel != 0.0 {
                    o.dist = (o.dist * (1.0 - wheel * 0.002)).clamp(1.5, 150.0);
                }
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new("Distance").color(text()));
                ui.add(egui::Slider::new(&mut o.dist, 1.5..=150.0).logarithmic(true));
            });
        }
    }
    ui.horizontal(|ui| {
        let mut live = w.seamstudio.hour.is_none();
        if ui.checkbox(&mut live, RichText::new("Live hour").color(text())).changed() {
            w.seamstudio.hour = if live { None } else { Some(12.0) };
        }
        for (l, h) in [("Dawn", 6.0), ("Noon", 12.0), ("Dusk", 18.0), ("Night", 22.0)] {
            if choice(ui, w.seamstudio.hour == Some(h), l).clicked() {
                w.seamstudio.hour = Some(h);
            }
        }
    });
    if let Some(h) = w.seamstudio.hour.as_mut() {
        ui.add(egui::Slider::new(h, 0.0..=23.99).text("Vana'diel hour"));
    }
    hint(ui, "Your screen only: the server's clock, your character and other players are untouched.");
}

fn fit_section(ui: &mut egui::Ui, w: &mut World) {
    if w.seamstudio.border.is_none() {
        return;
    }
    hint(ui, "How the other zone sits against this one (A -> B: turned by yaw, then moved by offset). Live.");
    // Yaw in degrees on screen, radians in the file.
    let cur = w.seamstudio.border_doc().map(|b| f(&b["yaw"])).unwrap_or(0.0);
    let mut deg = cur.to_degrees();
    let r = ui
        .horizontal(|ui| {
            ui.label(RichText::new("Yaw (degrees)").color(text()));
            let r = ui.add(egui::DragValue::new(&mut deg).speed(0.05).max_decimals(3));
            for (l, dd) in [("-1", -1.0), ("-0.1", -0.1), ("+0.1", 0.1), ("+1", 1.0)] {
                if ui.small_button(l).clicked() {
                    deg += dd;
                }
            }
            r
        })
        .inner;
    if (deg - cur.to_degrees()).abs() > 1e-6 {
        let rad = deg.to_radians();
        let n = w_name(w);
        let set = |d: &mut Value| {
            if let Some(b) = st::border_in(d, &n) {
                b["yaw"] = json!((rad as f64 * 1e6).round() / 1e6);
            }
        };
        if r.dragged() && !r.drag_started() {
            w.seamstudio.tweak(set);
        } else {
            w.seamstudio.edit(set);
        }
    }
    for (k, axis) in ["x", "y (down)", "z"].iter().enumerate() {
        let cur = w.seamstudio.border_doc().map(|b| f(&b["offset"][k])).unwrap_or(0.0);
        let mut x = cur;
        let r = ui
            .horizontal(|ui| {
                ui.label(RichText::new(format!("Offset {axis}")).color(text()));
                let r = ui.add(egui::DragValue::new(&mut x).speed(0.01).max_decimals(3));
                for (l, dd) in [("-0.5", -0.5), ("-0.05", -0.05), ("+0.05", 0.05), ("+0.5", 0.5)] {
                    if ui.small_button(l).clicked() {
                        x += dd;
                    }
                }
                r
            })
            .inner;
        if (x - cur).abs() > 1e-6 {
            let n = w_name(w);
            let set = |d: &mut Value| {
                if let Some(b) = st::border_in(d, &n) {
                    b["offset"][k] = num(x);
                }
            };
            if r.dragged() && !r.drag_started() {
                w.seamstudio.tweak(set);
            } else {
                w.seamstudio.edit(set);
            }
        }
    }
    hint(ui, "y points down: a smaller y lifts the other zone.");
}

fn w_name(w: &World) -> String {
    w.seamstudio.border.clone().unwrap_or_default()
}

fn border_path(w: &World) -> Option<String> {
    let d = w.seamstudio.doc.as_ref()?;
    let name = w.seamstudio.border.as_ref()?;
    let i = d["borders"].as_array()?.iter().position(|b| b["name"].as_str() == Some(name))?;
    Some(format!("borders/{i}"))
}

fn cut_section(ui: &mut egui::Ui, w: &mut World) {
    let Some(bp) = border_path(w) else { return };
    let p = |s: &str| format!("{bp}/{s}");
    let fields = |ui: &mut egui::Ui, w: &mut World, label: &str, key: &str| {
        ui.label(RichText::new(label).color(sand()));
        for (l, k, tip) in [
            ("Radius", "radius", "As the zone you are in: cut within this many yalms of the line (0: not cut)."),
            ("Margin", "margin", "As the zone you are in: how far past the face it still draws."),
            ("Across margin", "across_margin", "As the zone across: how far short of the face it starts (overlap, so no crack)."),
        ] {
            let path = p(&format!("{key}/{k}"));
            let parts: Vec<&str> = path.split('/').collect();
            num_field(ui, w, l, &parts, 0.05, tip);
        }
    };
    fields(ui, w, "A's cut", "a_cut");
    fields(ui, w, "B's cut", "b_cut");
    ui.label(RichText::new("Door (the opening each side sees the other through)").color(sand()));
    let dz = w.seamstudio.border_doc().and_then(|b| b["door"]["zone"].as_u64()).unwrap_or(0);
    hint(ui, &format!("In zone {dz}'s coordinates (y down: top is the smaller number)."));
    for (l, k, tip) in [
        ("Face", "face", "Yalms past the door zone's line where both zones are cut."),
        ("Half width", "half_width", "Half the walkable opening."),
        ("Open half width", "open_half_width", "Half the drawn opening (wider than the walkable one)."),
        ("Top", "top", "The opening's top y."),
        ("Bottom", "bottom", "The opening's bottom y."),
    ] {
        let path = p(&format!("door/{k}"));
        let parts: Vec<&str> = path.split('/').collect();
        if !num_field(ui, w, l, &parts, 0.05, tip)
            && k == "open_half_width"
            && w.seamstudio.border_doc().is_some_and(|b| b["door"]["open_half_width"].is_null())
            && ui.small_button("Set open half width").clicked()
        {
            let hw = w.seamstudio.border_doc().map(|b| f(&b["door"]["half_width"])).unwrap_or(3.0);
            let parts2: Vec<String> = parts.iter().map(|s| s.to_string()).collect();
            w.seamstudio.edit(|d| {
                let pp: Vec<&str> = parts2.iter().map(String::as_str).collect();
                st::json_set(d, &pp, num(hw + 0.5));
            });
        }
    }
    for (l, k, def, tip) in [
        ("Fill gaps only in the door", "band_in_door", false, "The zone across's overlap short of the face only within the door."),
        ("No shared border light", "no_shared_light", false, "Each zone keeps its own lamps' light near the line."),
        ("Cross at the line", "cross_at_line", false, "The crossing happens at the line itself, both ways."),
    ] {
        let path = p(k);
        let parts: Vec<&str> = path.split('/').collect();
        bool_field(ui, w, l, &parts, def, tip);
    }
    // props_by_base: unset / on / off.
    let cur = w.seamstudio.border_doc().map(|b| b["props_by_base"].clone()).unwrap_or(Value::Null);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Props stand by their base").color(text()))
            .on_hover_text("Small pieces stay or go whole by where their base is (off for gate tunnels).");
        for (l, v) in [("Default", Value::Null), ("On", json!(true)), ("Off", json!(false))] {
            if choice(ui, cur == v, l).clicked() && cur != v {
                let path = p("props_by_base");
                w.seamstudio.edit(|d| {
                    let parts: Vec<&str> = path.split('/').collect();
                    if v.is_null() {
                        st::json_remove(d, &parts);
                    } else {
                        st::json_set(d, &parts, v.clone());
                    }
                });
            }
        }
    });
}

/// The items of a zone within reach of the line, nearest first, with the filters.
fn items_near(w: &World, zone: u16) -> Vec<(st::Item, f32)> {
    let s = &w.seamstudio;
    let Some(b) = st::border_now(w) else { return Vec::new() };
    let Some(c) = b.centre(zone) else { return Vec::new() };
    let Some(info) = s.scene(zone) else { return Vec::new() };
    let filt = s.filter.to_ascii_lowercase();
    let mut v: Vec<(st::Item, f32)> = info
        .items
        .iter()
        .map(|i| (i.clone(), (i.centre.distance(c) - i.radius).max(0.0)))
        .filter(|(i, d)| {
            *d < s.reach
                && s.kinds_shown.contains(&(KINDS.iter().position(|(k, _)| *k == i.kind).unwrap_or(0) as u8))
                && (filt.is_empty()
                    || i.name.to_ascii_lowercase().contains(&filt)
                    || i.models.iter().any(|t| t.to_ascii_lowercase().contains(&filt)))
        })
        .collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v
}

fn side_tabs(ui: &mut egui::Ui, w: &mut World, zone: u16, across: u16) -> u16 {
    ui.horizontal(|ui| {
        if choice(ui, w.seamstudio.side == Side::Here, &format!("This zone ({zone})")).clicked() {
            w.seamstudio.side = Side::Here;
        }
        if choice(ui, w.seamstudio.side == Side::Across, &format!("Across ({across})")).clicked() {
            w.seamstudio.side = Side::Across;
        }
    });
    let z = if w.seamstudio.side == Side::Here { zone } else { across };
    if w.seamstudio.scene(z).is_none() {
        hint(
            ui,
            if z == zone {
                "This zone's pieces aren't listed yet: Rebuild zones lists them."
            } else {
                "The zone across isn't loaded yet: come within its load range of the line."
            },
        );
    }
    z
}

fn elements_section(ui: &mut egui::Ui, w: &mut World, zone: u16, across: u16) {
    let z = side_tabs(ui, w, zone, across);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Within").color(text()));
        ui.add(egui::Slider::new(&mut w.seamstudio.reach, 5.0..=120.0).suffix(" yalms of the line"));
    });
    ui.horizontal_wrapped(|ui| {
        for (k, (_, label)) in KINDS.iter().enumerate() {
            let on = w.seamstudio.kinds_shown.contains(&(k as u8));
            if choice(ui, on, label).clicked() {
                if on {
                    w.seamstudio.kinds_shown.remove(&(k as u8));
                } else {
                    w.seamstudio.kinds_shown.insert(k as u8);
                }
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new("Find").color(text()));
        ui.text_edit_singleline(&mut w.seamstudio.filter);
        if choice(ui, w.seamstudio.picking, "Pick in view").on_hover_text("Then click a piece in the world.").clicked() {
            w.seamstudio.picking = !w.seamstudio.picking;
        }
    });
    let items = items_near(w, z);
    let hidden = st::hidden_in_doc(&w.seamstudio, z);
    ui.horizontal(|ui| {
        hint(ui, &format!("{} pieces", items.len()));
        if ui.small_button("Hide all listed").clicked() {
            for (it, _) in &items {
                if !hidden.contains(&it.index) {
                    st::set_hidden(w, z, it.index, true);
                }
            }
        }
        if ui.small_button("Show all listed").clicked() {
            for (it, _) in &items {
                if hidden.contains(&it.index) {
                    st::set_hidden(w, z, it.index, false);
                }
            }
        }
    });
    let mut hover = None;
    egui::ScrollArea::vertical().id_salt("seam studio items").max_height(260.0).show(ui, |ui| {
        egui::Grid::new("seam studio items grid").striped(true).spacing([8.0, 2.0]).show(ui, |ui| {
            for (it, d) in &items {
                let is_hidden = hidden.contains(&it.index);
                let mut shown = !is_hidden;
                let r1 = ui.checkbox(&mut shown, "");
                if r1.changed() {
                    st::set_hidden(w, z, it.index, !shown);
                }
                let sel = w.seamstudio.selected == Some((z, it.index));
                let col = if is_hidden { muted() } else { text() };
                let r2 = ui.selectable_label(sel, RichText::new(format!("{} #{}", it.name, it.index)).color(col).small());
                if r2.clicked() {
                    w.seamstudio.selected = if sel { None } else { Some((z, it.index)) };
                }
                let r3 = ui.label(RichText::new(short_kind(it.kind)).small().color(muted()));
                let r4 = ui.label(RichText::new(format!("{d:.1}")).small().color(muted()));
                if r1.hovered() || r2.hovered() || r3.hovered() || r4.hovered() {
                    hover = Some((z, it.index));
                }
                ui.end_row();
            }
        });
    });
    w.seamstudio.hover = hover;
    // The piece picked: its textures (for the brush), and its own switches.
    if let Some((sz, si)) = w.seamstudio.selected
        && let Some(it) = w.seamstudio.scene(sz).and_then(|s| s.items.iter().find(|i| i.index == si)).cloned()
    {
        ui.separator();
        ui.label(RichText::new(format!("{} #{} in zone {sz} ({})", it.name, it.index, st::kind_label(it.kind))).color(sand()));
        hint(ui, &format!("At ({:.1}, {:.1}, {:.1}), about {:.1} yalms round.", it.translate.x, it.translate.y, it.translate.z, it.radius));
        let mesh = it.name.split('~').next().unwrap_or(&it.name).to_string();
        for (k, t) in it.models.iter().enumerate() {
            ui.horizontal(|ui| {
                let kind = w.seamstudio.scene(sz).map_or("", |s| s.tex_kind(t));
                ui.label(RichText::new(format!("model {k}: {} {kind}", st::tex_label(t))).small().color(text()));
                if ui.small_button("Use texture").on_hover_text("New walls and floors are drawn with it.").clicked() {
                    w.seamstudio.brush = Some((sz, mesh.clone(), k));
                    w.seamstudio.say(format!("Brush: {} ({mesh} model {k}, zone {sz}).", st::tex_label(t)));
                }
            });
        }
        if it.name.contains("~cut") {
            hint(ui, "Some of its models are cut by the dressing (Textures); the list shows the rest.");
        }
    }
}

fn short_kind(k: Kind) -> &'static str {
    match k {
        Kind::Lamp => "lamp",
        Kind::Floor => "floor",
        Kind::Wall => "wall",
        Kind::Arch => "arch",
        Kind::Plant => "plant",
        Kind::Prop => "prop",
    }
}

fn textures_section(ui: &mut egui::Ui, w: &mut World, zone: u16, across: u16) {
    let z = side_tabs(ui, w, zone, across);
    hint(
        ui,
        "Every texture used within reach of the line. Off: the pieces within reach lose those models (a floor or a \
         wall texture gone, the rest kept). Shown off everywhere in the zone until Rebuild, then only near the line.",
    );
    let mut counts: Vec<(String, usize)> = Vec::new();
    for (it, _) in items_near(w, z) {
        for t in &it.models {
            match counts.iter_mut().find(|(n, _)| n == t) {
                Some(c) => c.1 += 1,
                None => counts.push((t.clone(), 1)),
            }
        }
    }
    // The ones switched off (gone from the lists once rebuilt) stay listed.
    let offs: Vec<String> = w
        .seamstudio
        .doc
        .as_ref()
        .and_then(|d| d["dress"].as_array())
        .into_iter()
        .flatten()
        .filter(|d| d["zone"].as_u64() == Some(z as u64))
        .flat_map(|d| d["hide_models"].as_array().cloned().unwrap_or_default())
        .filter_map(|e| e["texture"].as_str().map(String::from))
        .collect();
    for t in offs {
        if !counts.iter().any(|(n, _)| *n == t) {
            counts.push((t, 0));
        }
    }
    counts.sort();
    let kinds: Vec<&'static str> = counts.iter().map(|(t, _)| w.seamstudio.scene(z).map_or("", |s| s.tex_kind(t))).collect();
    let mut hover = None;
    egui::ScrollArea::vertical().id_salt("seam studio textures").max_height(240.0).show(ui, |ui| {
        for ((t, n), kind) in counts.iter().zip(&kinds) {
            let off = st::texture_is_off(&w.seamstudio, z, t);
            let mut on = !off;
            let label = format!("{}  {kind}  ({n} pieces)", st::tex_label(t));
            let r = ui.checkbox(&mut on, RichText::new(label).color(if off { muted() } else { text() }));
            if r.changed() {
                st::set_texture_off(w, z, t, !on);
            }
            if r.hovered() {
                hover = Some((z, t.clone()));
            }
        }
    });
    w.seamstudio.hover_tex = hover;
}

/// The dressings at this border (both zones), as (zone, index in `dress`, label).
fn dresses_here(w: &World, zone: u16, across: u16) -> Vec<(u16, usize, String)> {
    let Some(b) = st::border_now(w) else { return Vec::new() };
    let Some(doc) = w.seamstudio.doc.as_ref() else { return Vec::new() };
    let Some(list) = doc["dress"].as_array() else { return Vec::new() };
    list.iter()
        .enumerate()
        .filter_map(|(i, d)| {
            let z = d["zone"].as_u64()? as u16;
            if z != zone && z != across {
                return None;
            }
            let o = v3(&d["origin"])?;
            (o.distance(b.centre(z)?) < 60.0).then(|| {
                let tag = d["_tag"].as_str().or(d["_studio"].as_str()).unwrap_or("dressing");
                (z, i, format!("zone {z}: {tag} (#{i})"))
            })
        })
        .collect()
}

fn build_section(ui: &mut egui::Ui, w: &mut World, zone: u16, across: u16) {
    hint(
        ui,
        "Put the cross (the studio camera's centre: drag in the view, Shift-drag slides it) where you want something, \
         then Add. It goes into the dressing of whichever zone the cross is in, on either side of the line, and is \
         built a second later. Fine-tune with its numbers, the nudge buttons, or Move to the cross (which carries it \
         over to the other zone's dressing if the cross is across the line).",
    );
    let cross_zone = if st::across_face(w, st::aim_point(w)) { across } else { zone };
    ui.label(RichText::new(format!("The cross is in zone {cross_zone} ({})", if cross_zone == zone { "this side" } else { "across the line" })).color(sand()));
    ui.horizontal(|ui| {
        if ui.button(RichText::new("Add a wall at the cross").strong().color(text())).clicked() {
            add_routed(w, cross_zone, "panels");
        }
        if ui.button(RichText::new("Add a raised floor at the cross").strong().color(text())).clicked() {
            add_routed(w, cross_zone, "slabs");
        }
    });
    let mut auto = !w.seamstudio.manual_rebuild;
    if ui.checkbox(&mut auto, RichText::new("Rebuild by itself").color(text())).on_hover_text("Off: only the Rebuild zones button builds walls, floors and lamps.").changed() {
        w.seamstudio.manual_rebuild = !auto;
    }
    let list = dresses_here(w, zone, across);
    ui.horizontal_wrapped(|ui| {
        for (z, i, label) in &list {
            if choice(ui, w.seamstudio.dress_edit == Some(*i), label).clicked() {
                w.seamstudio.dress_edit = Some(*i);
                let _ = z;
            }
        }
    });
    ui.horizontal(|ui| {
        for (z, l) in [(zone, "New dressing on this side"), (across, "New dressing across")] {
            if ui.small_button(l).clicked() {
                // A fresh one even if one is near: marked as this studio's for the border.
                if let Some(i) = st::dress_for(w, z) {
                    w.seamstudio.dress_edit = Some(i);
                }
            }
        }
    });
    ui.checkbox(&mut w.seamstudio.show_frames, RichText::new("Show outlines in the view").color(text()));
    match &w.seamstudio.brush {
        Some((z, m, k)) => hint(ui, &format!("Brush: {m} model {k} (zone {z}). Pick another in Elements.")),
        None => hint(ui, "No brush yet: pick a piece in Elements (or Pick in view) and choose Use texture."),
    }
    let Some(di) = w.seamstudio.dress_edit.filter(|i| list.iter().any(|(_, j, _)| j == i)) else {
        hint(ui, "Pick a dressing above (or make one) to add walls and floors to it.");
        return;
    };
    let dz = list.iter().find(|(_, j, _)| *j == di).map_or(zone, |(z, _, _)| *z);
    if dz != cross_zone {
        ui.label(
            RichText::new(format!(
                "This dressing is zone {dz}'s, but the cross is in zone {cross_zone}: anything of zone {dz}'s on \
                 zone {cross_zone}'s side of the line is cut away and won't show. Pick (or make) zone {cross_zone}'s."
            ))
            .color(red()),
        );
    }
    let base = format!("dress/{di}");
    let pth = |s: &str| format!("{base}/{s}");
    let split = |s: &String| -> Vec<String> { s.split('/').map(String::from).collect() };
    let field = |ui: &mut egui::Ui, w: &mut World, l: &str, path: String, speed: f32| {
        let parts = split(&path);
        let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
        num_field(ui, w, l, &refs, speed, "")
    };
    ui.label(RichText::new("Frame").color(sand()));
    ui.horizontal(|ui| {
        for k in 0..3 {
            field(ui, w, ["x", "y", "z"][k], pth(&format!("origin/{k}")), 0.05);
        }
    });
    ui.horizontal(|ui| {
        for (k, l) in [(0, "along x"), (2, "along z")] {
            field(ui, w, l, pth(&format!("along/{k}")), 0.01);
        }
    });
    bool_field(ui, w, "Off (not shipped)", &split(&pth("off")).iter().map(String::as_str).collect::<Vec<_>>(), false, "");

    // Panels
    ui.label(RichText::new("Walls (panels)").color(sand()));
    let n = w.seamstudio.doc.as_ref().and_then(|d| d["dress"][di]["panels"].as_array()).map_or(0, |a| a.len());
    let mut remove = None;
    for k in 0..n {
        let pp = pth(&format!("panels/{k}"));
        let src = w
            .seamstudio
            .doc
            .as_ref()
            .map(|d| {
                let p = &d["dress"][di]["panels"][k];
                format!("{} model {} (zone {})", p["mesh"].as_str().unwrap_or("?"), p["model"], p["zone"])
            })
            .unwrap_or_default();
        egui::CollapsingHeader::new(RichText::new(format!("Wall {k}: {src}")).color(text()))
            .id_salt(("panel", di, k))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    field(ui, w, "from along", format!("{pp}/from/0"), 0.05);
                    field(ui, w, "side", format!("{pp}/from/1"), 0.05);
                });
                ui.horizontal(|ui| {
                    field(ui, w, "to along", format!("{pp}/to/0"), 0.05);
                    field(ui, w, "side", format!("{pp}/to/1"), 0.05);
                });
                ui.horizontal(|ui| {
                    field(ui, w, "bottom", format!("{pp}/bottom"), 0.05);
                    field(ui, w, "top", format!("{pp}/top"), 0.05);
                });
                ui.horizontal(|ui| {
                    field(ui, w, "texture scale", format!("{pp}/per"), 0.002);
                    field(ui, w, "bright", format!("{pp}/bright"), 0.01);
                });
                colour_field(ui, w, &pp);
                mover(ui, w, di, "panels", k);
                ui.horizontal(|ui| {
                    if ui.small_button("Use brush texture").clicked() {
                        set_source(w, &pp);
                    }
                    if ui.small_button("Copy").clicked() {
                        copy_entry(w, di, "panels", k);
                    }
                    if ui.small_button(RichText::new("Remove").color(red())).clicked() {
                        remove = Some(("panels", k));
                    }
                });
            });
    }
    if ui.button("Add a wall").on_hover_text("4 yalms wide, 5 high, at the cross, in the brush texture.").clicked() {
        add_routed(w, cross_zone, "panels");
    }
    // Slabs
    ui.label(RichText::new("Raised floors (slabs)").color(sand()));
    let n = w.seamstudio.doc.as_ref().and_then(|d| d["dress"][di]["slabs"].as_array()).map_or(0, |a| a.len());
    for k in 0..n {
        let pp = pth(&format!("slabs/{k}"));
        egui::CollapsingHeader::new(RichText::new(format!("Floor {k}")).color(text())).id_salt(("slab", di, k)).show(ui, |ui| {
            ui.horizontal(|ui| {
                field(ui, w, "along from", format!("{pp}/along/0"), 0.05);
                field(ui, w, "to", format!("{pp}/along/1"), 0.05);
            });
            ui.horizontal(|ui| {
                field(ui, w, "side from", format!("{pp}/side/0"), 0.05);
                field(ui, w, "to", format!("{pp}/side/1"), 0.05);
            });
            ui.horizontal(|ui| {
                field(ui, w, "top", format!("{pp}/top"), 0.01);
                field(ui, w, "bottom", format!("{pp}/bottom"), 0.01);
                field(ui, w, "slope run", format!("{pp}/run"), 0.02);
            });
            ui.horizontal(|ui| {
                field(ui, w, "texture scale", format!("{pp}/per"), 0.002);
                field(ui, w, "bright", format!("{pp}/bright"), 0.01);
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Sloped edges").color(text()));
                for e in ["a0", "a1", "s0", "s1"] {
                    let has = w
                        .seamstudio
                        .doc
                        .as_ref()
                        .and_then(|d| st::json_path(d, &split(&format!("{pp}/slopes")).iter().map(String::as_str).collect::<Vec<_>>()))
                        .and_then(|v| v.as_array())
                        .is_some_and(|a| a.iter().any(|x| x.as_str() == Some(e)));
                    let mut on = has;
                    if ui.checkbox(&mut on, e).changed() {
                        let parts = split(&format!("{pp}/slopes"));
                        w.seamstudio.edit(|d| {
                            let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
                            if let Some(v) = st::json_path_mut(d, &refs) {
                                if !v.is_array() {
                                    *v = json!([]);
                                }
                                let a = v.as_array_mut().unwrap();
                                a.retain(|x| x.as_str() != Some(e));
                                if on {
                                    a.push(json!(e));
                                }
                            } else {
                                st::json_set(d, &refs, json!(if on { vec![e] } else { vec![] }));
                            }
                        });
                    }
                }
            });
            mover(ui, w, di, "slabs", k);
            ui.horizontal(|ui| {
                if ui.small_button("Use brush texture").clicked() {
                    set_source(w, &pp);
                }
                if ui.small_button("Copy").clicked() {
                    copy_entry(w, di, "slabs", k);
                }
                if ui.small_button(RichText::new("Remove").color(red())).clicked() {
                    remove = Some(("slabs", k));
                }
            });
        });
    }
    if ui.button("Add a raised floor").on_hover_text("3 by 6 yalms at the cross, just above the floor there, in the brush texture.").clicked() {
        add_routed(w, cross_zone, "slabs");
    }
    // Pieces
    ui.label(RichText::new("Copied pieces").color(sand()));
    let n = w.seamstudio.doc.as_ref().and_then(|d| d["dress"][di]["pieces"].as_array()).map_or(0, |a| a.len());
    for k in 0..n {
        let pp = pth(&format!("pieces/{k}"));
        let mesh = w.seamstudio.doc.as_ref().and_then(|d| d["dress"][di]["pieces"][k]["mesh"].as_str()).unwrap_or("?").to_string();
        egui::CollapsingHeader::new(RichText::new(format!("Piece {k}: {mesh}")).color(text())).id_salt(("piece", di, k)).show(ui, |ui| {
            ui.horizontal(|ui| {
                field(ui, w, "along", format!("{pp}/at/0"), 0.05);
                field(ui, w, "side", format!("{pp}/at/1"), 0.05);
                field(ui, w, "up", format!("{pp}/at/2"), 0.05);
            });
            ui.horizontal(|ui| {
                field(ui, w, "facing along", format!("{pp}/out/0"), 0.02);
                field(ui, w, "side", format!("{pp}/out/1"), 0.02);
                field(ui, w, "scale", format!("{pp}/scale"), 0.01);
            });
            mover(ui, w, di, "pieces", k);
            if ui.small_button(RichText::new("Remove").color(red())).clicked() {
                remove = Some(("pieces", k));
            }
        });
    }
    if let Some((sel_z, sel_i)) = w.seamstudio.selected {
        let dz = w.seamstudio.doc.as_ref().and_then(|d| d["dress"][di]["zone"].as_u64()).unwrap_or(0) as u16;
        if sel_z == dz && ui.button("Copy the picked piece here").on_hover_text("A copy of the piece picked in Elements, 1 yalm along from it.").clicked() {
            copy_piece(w, di, sel_z, sel_i, 1.0);
        }
    }
    if let Some((what, k)) = remove {
        w.seamstudio.edit(|d| {
            if let Some(a) = d["dress"][di][what].as_array_mut() {
                if k < a.len() {
                    a.remove(k);
                }
            }
        });
    }
}

fn colour_field(ui: &mut egui::Ui, w: &mut World, pp: &str) {
    let parts: Vec<String> = format!("{pp}/rgb").split('/').map(String::from).collect();
    let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
    let cur = w.seamstudio.doc.as_ref().and_then(|d| st::json_path(d, &refs)).and_then(|v| v.as_array().cloned());
    ui.horizontal(|ui| {
        let mut on = cur.is_some();
        if ui.checkbox(&mut on, RichText::new("Own colour").color(text())).on_hover_text("128 is neutral, as the zone's own walls; lower is darker.").changed() {
            w.seamstudio.edit(|d| {
                if on {
                    st::json_set(d, &refs, json!([128, 128, 128]));
                } else {
                    st::json_remove(d, &refs);
                }
            });
        }
        if let Some(a) = cur {
            let mut c: Vec<i64> = a.iter().map(|v| v.as_i64().unwrap_or(128)).collect();
            c.resize(3, 128);
            let mut changed = false;
            let mut started = false;
            for (k, l) in ["r", "g", "b"].iter().enumerate() {
                let r = ui.add(egui::DragValue::new(&mut c[k]).range(0..=255).prefix(*l));
                changed |= r.changed();
                started |= r.drag_started() || !r.dragged();
            }
            if changed {
                let v = json!(c);
                let set = |d: &mut Value| st::json_set(d, &refs, v.clone());
                if started {
                    w.seamstudio.edit(set);
                } else {
                    w.seamstudio.tweak(set);
                }
            }
        }
    });
}

fn set_source(w: &mut World, pp: &str) {
    let Some((z, m, k)) = w.seamstudio.brush.clone() else {
        w.seamstudio.say("Pick a brush first (Elements: Use texture).");
        return;
    };
    let parts: Vec<String> = pp.split('/').map(String::from).collect();
    w.seamstudio.edit(|d| {
        let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
        if let Some(v) = st::json_path_mut(d, &refs) {
            v["zone"] = json!(z);
            v["mesh"] = json!(m);
            v["model"] = json!(k);
        }
    });
}

fn copy_entry(w: &mut World, di: usize, what: &str, k: usize) {
    w.seamstudio.edit(|d| {
        if let Some(a) = d["dress"][di][what].as_array_mut()
            && let Some(e) = a.get(k).cloned()
        {
            a.insert(k + 1, e);
        }
    });
}

fn brush_or_default(w: &World, di: usize) -> (u16, String, usize) {
    if let Some(b) = w.seamstudio.brush.clone() {
        return b;
    }
    // The dressing's zone's nearest wall piece's first model.
    let dz = w.seamstudio.doc.as_ref().and_then(|d| d["dress"][di]["zone"].as_u64()).unwrap_or(0) as u16;
    let m = w
        .seamstudio
        .scene(dz)
        .and_then(|s| s.items.iter().find(|i| i.kind == Kind::Wall))
        .map(|i| i.name.split('~').next().unwrap_or(&i.name).to_string())
        .unwrap_or_default();
    (dz, m, 0)
}

/// Where a new wall or floor goes in dressing `di`'s frame: the camera's centre (the cross) on its floor.
fn spot(w: &World, di: usize) -> (f32, f32, f32) {
    st::in_frame(w, di, st::aim_point(w)).unwrap_or((0.0, 0.0, 0.0))
}

fn add_panel(w: &mut World, di: usize) {
    let (z, m, k) = brush_or_default(w, di);
    let (a, s, up) = spot(w, di);
    let e = json!({ "zone": z, "mesh": m, "model": k, "from": [num(a), num(s + 2.0)], "to": [num(a), num(s - 2.0)], "bottom": num(up - 0.5), "top": num(up + 5.0), "per": 0.1 });
    w.seamstudio.edit(|d| {
        let p = &mut d["dress"][di]["panels"];
        if !p.is_array() {
            *p = json!([]);
        }
        p.as_array_mut().unwrap().push(e);
    });
    w.seamstudio.say("Wall added at the cross: Rebuild shows it.");
}

fn add_slab(w: &mut World, di: usize) {
    let (z, m, k) = brush_or_default(w, di);
    let (a, s, up) = spot(w, di);
    let e = json!({ "zone": z, "mesh": m, "model": k, "along": [num(a - 1.5), num(a + 1.5)], "side": [num(s - 3.0), num(s + 3.0)], "top": num(up + 0.08), "bottom": num(up - 0.3), "run": 0.4, "slopes": ["a0", "a1"], "per": 0.2, "bright": 1.0, "frame_uv": true });
    w.seamstudio.edit(|d| {
        let p = &mut d["dress"][di]["slabs"];
        if !p.is_array() {
            *p = json!([]);
        }
        p.as_array_mut().unwrap().push(e);
    });
    w.seamstudio.say("Floor added at the cross: Rebuild shows it.");
}

/// Moves a wall, floor or piece so its middle is at the cross (its height kept above the floor there).
/// A wall or floor at the cross, in the dressing of the zone the cross is in (made if there is none).
fn add_routed(w: &mut World, cross_zone: u16, what: &str) {
    let Some(di) = st::dress_for(w, cross_zone) else {
        w.seamstudio.say("No border here to build on.");
        return;
    };
    w.seamstudio.dress_edit = Some(di);
    if what == "panels" { add_panel(w, di) } else { add_slab(w, di) }
}

fn move_here(w: &mut World, di: usize, what: &str, k: usize) {
    // The cross across the line: the piece goes over into that zone's dressing first.
    let (Some(b), Some(here)) = (st::border_now(w), w.zone) else { return };
    let cross_zone = if st::across_face(w, st::aim_point(w)) { b.from(here).map_or(here, |(z, _)| z) } else { here };
    let dz = w.seamstudio.doc.as_ref().and_then(|d| d["dress"][di]["zone"].as_u64()).unwrap_or(0) as u16;
    if dz != cross_zone {
        let Some(e) = w.seamstudio.doc.as_ref().map(|d| d["dress"][di][what][k].clone()) else { return };
        let Some(ti) = st::dress_for(w, cross_zone) else { return };
        let what_s = what.to_string();
        let mut e2 = e.clone();
        if e2.get("zone").is_some() && e2["zone"].as_u64() == Some(dz as u64) && what == "pieces" {
            e2["zone"] = json!(cross_zone);
        }
        w.seamstudio.edit(|d| {
            if let Some(a) = d["dress"][di][what_s.as_str()].as_array_mut() {
                if k < a.len() {
                    a.remove(k);
                }
            }
            let p = &mut d["dress"][ti][what_s.as_str()];
            if !p.is_array() {
                *p = json!([]);
            }
            p.as_array_mut().unwrap().push(e2);
        });
        let nk = w.seamstudio.doc.as_ref().and_then(|d| d["dress"][ti][what].as_array()).map_or(0, |a| a.len() - 1);
        w.seamstudio.dress_edit = Some(ti);
        w.seamstudio.say(format!("Carried over to zone {cross_zone}'s dressing."));
        return move_here(w, ti, what, nk);
    }
    let (a, s, up) = spot(w, di);
    let Some(e) = w.seamstudio.doc.as_ref().map(|d| d["dress"][di][what][k].clone()) else { return };
    let what = what.to_string();
    w.seamstudio.edit(|d| {
        let x = &mut d["dress"][di][what.as_str()][k];
        match what.as_str() {
            "panels" => {
                let (ma, ms) = ((f(&e["from"][0]) + f(&e["to"][0])) * 0.5, (f(&e["from"][1]) + f(&e["to"][1])) * 0.5);
                for key in ["from", "to"] {
                    x[key][0] = num(f(&e[key][0]) - ma + a);
                    x[key][1] = num(f(&e[key][1]) - ms + s);
                }
                let h = f(&e["top"]) - f(&e["bottom"]);
                x["bottom"] = num(up - 0.5);
                x["top"] = num(up - 0.5 + h);
            }
            "slabs" => {
                let (ha, hs) = ((f(&e["along"][1]) - f(&e["along"][0])) * 0.5, (f(&e["side"][1]) - f(&e["side"][0])) * 0.5);
                x["along"] = json!([num(a - ha), num(a + ha)]);
                x["side"] = json!([num(s - hs), num(s + hs)]);
                let t = f(&e["top"]) - f(&e["bottom"]);
                x["top"] = num(up + 0.08);
                x["bottom"] = num(up + 0.08 - t);
            }
            _ => x["at"] = json!([num(a), num(s), num(up)]),
        }
    });
}

/// Nudges a wall, floor or piece by (along, side, up).
fn nudge(w: &mut World, di: usize, what: &str, k: usize, da: f32, ds: f32, du: f32) {
    let what = what.to_string();
    w.seamstudio.edit(|d| {
        let x = &mut d["dress"][di][what.as_str()][k];
        let add = |v: &mut Value, dd: f32| *v = num(f(v) + dd);
        match what.as_str() {
            "panels" => {
                for key in ["from", "to"] {
                    add(&mut x[key][0], da);
                    add(&mut x[key][1], ds);
                }
                add(&mut x["bottom"], du);
                add(&mut x["top"], du);
            }
            "slabs" => {
                for i in 0..2 {
                    add(&mut x["along"][i], da);
                    add(&mut x["side"][i], ds);
                }
                add(&mut x["top"], du);
                add(&mut x["bottom"], du);
            }
            _ => {
                add(&mut x["at"][0], da);
                add(&mut x["at"][1], ds);
                add(&mut x["at"][2], du);
            }
        }
    });
}

/// The move row under a wall, floor or piece.
fn mover(ui: &mut egui::Ui, w: &mut World, di: usize, what: &str, k: usize) {
    ui.horizontal(|ui| {
        if ui.small_button("Move to the cross").on_hover_text("Its middle goes where the studio camera looks (the cross).").clicked() {
            move_here(w, di, what, k);
        }
        for (l, da, ds, du, tip) in [
            ("< along", -0.25, 0.0, 0.0, "Back toward this dressing's zone"),
            ("along >", 0.25, 0.0, 0.0, "On into the other zone"),
            ("left", 0.0, 0.25, 0.0, "Side +"),
            ("right", 0.0, -0.25, 0.0, "Side -"),
            ("up", 0.0, 0.0, 0.1, ""),
            ("down", 0.0, 0.0, -0.1, ""),
        ] {
            let r = ui.small_button(l);
            let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
            if r.clicked() {
                nudge(w, di, what, k, da, ds, du);
            }
        }
    });
}

/// A copy of placement `index` of the dressing's zone as a piece, `step` yalms along from it, facing as it does.
pub fn copy_piece(w: &mut World, di: usize, zone: u16, index: u32, step: f32) {
    let Some(it) = w.seamstudio.scene(zone).and_then(|s| s.items.iter().find(|i| i.index == index)).cloned() else { return };
    let Some(d) = w.seamstudio.doc.as_ref().map(|d| d["dress"][di].clone()) else { return };
    let (Some(o), Some(al)) = (v3(&d["origin"]), v3(&d["along"])) else { return };
    let al = al.normalize_or(Vec3::Z);
    let side = Vec3::new(-al.z, 0.0, al.x);
    let rel = it.translate - o;
    let (a, s, up) = (rel.dot(al) + step, rel.dot(side), -rel.y);
    let mesh = it.name.split('~').next().unwrap_or(&it.name).to_string();
    let e = json!({ "mesh": mesh, "at": [num(a), num(s), num(up)], "out": [1.0, 0.0] });
    w.seamstudio.edit(|dd| {
        let p = &mut dd["dress"][di]["pieces"];
        if !p.is_array() {
            *p = json!([]);
        }
        p.as_array_mut().unwrap().push(e);
    });
    w.seamstudio.say("Copied: turn it with 'facing', then Rebuild zones.");
}

fn lights_section(ui: &mut egui::Ui, w: &mut World, zone: u16, across: u16) {
    if let Some(bp) = border_path(w) {
        let path = format!("{bp}/no_shared_light");
        let parts: Vec<&str> = path.split('/').collect();
        bool_field(
            ui,
            w,
            "No shared border light",
            &parts,
            false,
            "Off: near the line both zones are lit by one blended set of lamps. On: each keeps its own.",
        );
    }
    hint(ui, "Lamps near the line on both sides. Move one (up is negative y), hide it, or copy it. Rebuild zones to see moves and copies.");
    for z in [zone, across] {
        let Some(b) = st::border_now(w) else { return };
        let Some(c) = b.centre(z) else { continue };
        let reach = w.seamstudio.reach;
        let lamps: Vec<st::Item> = w
            .seamstudio
            .scene(z)
            .map(|s| s.items.iter().filter(|i| i.kind == Kind::Lamp && i.centre.distance(c) < reach).cloned().collect())
            .unwrap_or_default();
        ui.label(RichText::new(format!("Zone {z}: {} lamps within {reach:.0}", lamps.len())).color(sand()));
        let hidden = st::hidden_in_doc(&w.seamstudio, z);
        for it in lamps {
            let r = ui.horizontal(|ui| {
                let mut shown = !hidden.contains(&it.index);
                if ui.checkbox(&mut shown, "").changed() {
                    st::set_hidden(w, z, it.index, !shown);
                }
                ui.label(RichText::new(format!("{} #{}", it.name, it.index)).small().color(text()));
                let shift = shift_of(w, z, it.index);
                for (k, l) in ["x", "y", "z"].iter().enumerate() {
                    let mut v = shift[k];
                    if ui.add(egui::DragValue::new(&mut v).speed(0.02).prefix(*l).max_decimals(2)).changed() {
                        let mut s2 = shift;
                        s2[k] = v;
                        set_shift(w, z, it.index, s2);
                    }
                }
                if ui.small_button("Copy").on_hover_text("A copy 2 yalms along (into the other zone).").clicked()
                    && let Some(di) = st::dress_for(w, z)
                {
                    copy_piece(w, di, z, it.index, 2.0);
                }
            });
            if r.response.hovered() {
                w.seamstudio.hover = Some((z, it.index));
            }
        }
    }
}

fn shift_of(w: &World, zone: u16, index: u32) -> [f32; 3] {
    let Some(list) = w.seamstudio.doc.as_ref().and_then(|d| d["dress"].as_array()) else { return [0.0; 3] };
    for d in list.iter().filter(|d| d["zone"].as_u64() == Some(zone as u64)) {
        for s in d["shift"].as_array().into_iter().flatten() {
            if s["placement"].as_u64() == Some(index as u64) {
                return [f(&s["by"][0]), f(&s["by"][1]), f(&s["by"][2])];
            }
        }
    }
    [0.0; 3]
}

fn set_shift(w: &mut World, zone: u16, index: u32, by: [f32; 3]) {
    let Some(di) = st::dress_for(w, zone) else { return };
    let ks = st::dresses_of(&w.seamstudio, zone);
    w.seamstudio.edit(|d| {
        for k in &ks {
            if let Some(a) = d["dress"][*k]["shift"].as_array_mut() {
                a.retain(|s| s["placement"].as_u64() != Some(index as u64));
            }
        }
        if by != [0.0; 3] {
            let p = &mut d["dress"][di]["shift"];
            if !p.is_array() {
                *p = json!([]);
            }
            p.as_array_mut().unwrap().push(json!({ "placement": index, "by": [num(by[0]), num(by[1]), num(by[2])] }));
        }
    });
}

/// The marks over the view: the line, the pieces under the mouse in the lists, the dressings' outlines.
fn overlay(ctx: &Context, w: &World) {
    let Some(cam) = w.last_camera else { return };
    let rect = ctx.content_rect();
    let screen = Vec2::new(rect.width(), rect.height());
    let vp = cam.view_proj(screen.x / screen.y.max(1.0));
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, Id::unique("seam studio marks")));
    let to = |p: Vec3| st::project(vp, p, screen).map(|v| pos2(v.x + rect.min.x, v.y + rect.min.y));
    let Some(b) = st::border_now(w) else { return };
    let s = &w.seamstudio;
    // The face: a short upright line at the line's centre on both sides.
    if let Some(zone) = w.zone
        && let Some((n, c)) = b.face(zone)
    {
        let side = Vec3::new(-n.z, 0.0, n.x);
        let pts: Vec<Pos2> = [c + side * 4.0, c - side * 4.0].iter().filter_map(|p| to(*p)).collect();
        if pts.len() == 2 {
            painter.line_segment([pts[0], pts[1]], Stroke::new(1.5, Color32::from_rgba_unmultiplied(227, 201, 142, 160)));
        }
    }
    let mark = |z: u16, idx: u32, col: Color32, label: bool| {
        let Some(it) = s.scene(z).and_then(|sc| sc.items.iter().find(|i| i.index == idx)) else { return };
        let Some(m) = st::to_here(w, z) else { return };
        let p = m.transform_point3(it.centre);
        let Some(sp) = to(p) else { return };
        let depth = p.distance(cam.eye).max(0.5);
        let r = (it.radius / depth * screen.y * 0.9).clamp(6.0, 400.0);
        painter.circle_stroke(sp, r, Stroke::new(2.0, col));
        if label {
            painter.text(sp + vec2(0.0, -r - 4.0), egui::Align2::CENTER_BOTTOM, format!("{} #{}", it.name, it.index), egui::FontId::proportional(13.0), col);
        }
    };
    if s.camera_on
        && let Some(p) = to(st::aim_point(w))
    {
        let c = Color32::from_rgb(240, 240, 240);
        painter.line_segment([p - vec2(9.0, 0.0), p + vec2(9.0, 0.0)], Stroke::new(1.5, c));
        painter.line_segment([p - vec2(0.0, 9.0), p + vec2(0.0, 9.0)], Stroke::new(1.5, c));
    }
    if let Some((z, i)) = s.hover {
        mark(z, i, sand(), true);
    }
    if let Some((z, i)) = s.selected {
        mark(z, i, focus(), true);
    }
    if let Some((z, t)) = &s.hover_tex
        && let Some(c) = b.centre(*z)
    {
        let users: Vec<u32> = s
            .scene(*z)
            .map(|sc| sc.items.iter().filter(|i| i.models.iter().any(|m| m == t) && i.centre.distance(c) - i.radius < s.reach).map(|i| i.index).collect())
            .unwrap_or_default();
        for i in users {
            mark(*z, i, green(), false);
        }
    }
    if !s.show_frames {
        return;
    }
    let Some(doc) = s.doc.as_ref() else { return };
    let Some(list) = doc["dress"].as_array() else { return };
    for (di, d) in list.iter().enumerate() {
        let Some(z) = d["zone"].as_u64().map(|z| z as u16) else { continue };
        if z != b.a && z != b.b {
            continue;
        }
        let (Some(o), Some(c)) = (v3(&d["origin"]), b.centre(z)) else { continue };
        if o.distance(c) > 60.0 {
            continue;
        }
        let Some(m) = st::to_here(w, z) else { continue };
        let editing = s.dress_edit == Some(di);
        let col = if editing { focus() } else { Color32::from_rgba_unmultiplied(143, 178, 230, 110) };
        let fp = |a: f32, sd: f32, up: f32| st::frame_point(d, a, sd, up).map(|p| m.transform_point3(p)).and_then(to);
        // The frame: origin, along (2 yalms) and side (1 yalm).
        if let (Some(p0), Some(pa), Some(ps)) = (fp(0.0, 0.0, 0.0), fp(2.0, 0.0, 0.0), fp(0.0, 1.0, 0.0)) {
            painter.circle_filled(p0, 3.0, col);
            painter.arrow(p0, pa - p0, Stroke::new(1.5, col));
            painter.line_segment([p0, ps], Stroke::new(1.0, col));
            if editing {
                painter.text(pa, egui::Align2::LEFT_CENTER, " along", egui::FontId::proportional(11.0), col);
                painter.text(ps, egui::Align2::LEFT_CENTER, " side", egui::FontId::proportional(11.0), col);
            }
        }
        for p in d["panels"].as_array().into_iter().flatten() {
            let (a0, s0, a1, s1) = (f(&p["from"][0]), f(&p["from"][1]), f(&p["to"][0]), f(&p["to"][1]));
            let (lo, hi) = (f(&p["bottom"]), f(&p["top"]));
            let q: Vec<Pos2> = [(a0, s0, lo), (a1, s1, lo), (a1, s1, hi), (a0, s0, hi)].iter().filter_map(|(a, sd, u)| fp(*a, *sd, *u)).collect();
            if q.len() == 4 {
                painter.add(egui::Shape::closed_line(q, Stroke::new(if editing { 2.0 } else { 1.0 }, col)));
            }
        }
        for p in d["slabs"].as_array().into_iter().flatten() {
            let (a0, a1, s0, s1, top) = (f(&p["along"][0]), f(&p["along"][1]), f(&p["side"][0]), f(&p["side"][1]), f(&p["top"]));
            let q: Vec<Pos2> = [(a0, s0), (a1, s0), (a1, s1), (a0, s1)].iter().filter_map(|(a, sd)| fp(*a, *sd, top)).collect();
            if q.len() == 4 {
                painter.add(egui::Shape::closed_line(q, Stroke::new(if editing { 2.0 } else { 1.0 }, sand().gamma_multiply(if editing { 1.0 } else { 0.5 }))));
            }
        }
        for p in d["pieces"].as_array().into_iter().flatten() {
            if let Some(sp) = fp(f(&p["at"][0]), f(&p["at"][1]), f(&p["at"][2])) {
                painter.circle_stroke(sp, 5.0, Stroke::new(1.5, green()));
            }
        }
    }
    let _ = red;
    let _ = gold;
}
