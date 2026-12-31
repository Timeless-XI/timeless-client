//! The Lua mods' windows in the modern UI (docs/lua-mods.md 4.10): each open window a separate panel, its place kept
//! as `mod:<mod>:<window>`, its elements the kit's controls. Keys are the window model's (client/lua/window.rs); the
//! mouse goes back to it as clicks.

use super::super::World;
use super::super::lua::window::{self as model, Elem};
use super::{Panels, Show, Title, kit};
use egui::{Align2, Color32, FontId, Rect, RichText, Sense, Shape, Stroke, StrokeKind, pos2, vec2};

/// What the pointer did on a window, for the model.
#[derive(Clone, Copy, Debug)]
pub enum Click {
    Button(usize, usize),
    Slide(usize, usize),
    Row(usize, usize),
    /// Tabs or a choice turned by one, or to a page.
    Turn(usize, isize),
    /// An open dropdown's item picked, hovered; a press off it.
    DropPick(usize, usize),
    DropHover(usize, usize),
    DropClose(usize),
    TurnTo(usize, usize),
    Colour(usize, [u8; 3]),
    Alpha(usize, usize),
    Sort(usize, usize),
    /// A canvas click: element, where, the right button.
    Canvas(usize, f32, f32, bool),
    /// The pointer over a canvas (moved), or off it (negative).
    AtlasWheel(f32, bool),
    CanvasHover(usize, f32, f32),
    /// An edge window's edge: "top", "bottom", "left", "right" or "free".
    Docked(&'static str),
    /// A canvas drag: element, phase (0 start, 1 move, 2 release), where.
    CanvasDrag(usize, u8, f32, f32),
    /// Where a canvas is on screen this frame, in window pixels: its origin, the part of it shown (min, max), the
    /// pixels per point, and whether it is on top under the pointer. The client keeps it so a HUD drag let go over it
    /// drops there (lua::window_click; it is no click on the window).
    CanvasAt(usize, [f32; 2], [f32; 4], f32, bool),
    /// A `targets` row: the entity to target.
    Pick(u32),
    /// A lines element's fold header: element, line.
    Fold(usize, usize),
}

fn rgba(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

/// A mod's icon as an egui texture and its UV: an item's, a status's, or a spell's or an ability's list sprite.
pub(super) fn icon_tex(
    m: &super::Modern,
    ctx: &egui::Context,
    gu: Option<&super::super::game_ui::GameUi>,
    world: Option<&super::super::World>,
    i: model::Icon,
) -> Option<(egui::TextureId, Rect)> {
    match i {
        model::Icon::Item(id) => world
            .and_then(|w| w.item_info.as_deref())
            .and_then(|c| m.item_icon(ctx, c, id))
            .map(|t| (t, super::FULL_UV)),
        model::Icon::Status(id) => gu.and_then(|g| m.status_icon(ctx, g, false, id)),
        model::Icon::Job(job) => model::job_sprite(job).and_then(|id| m.art.sprite(&id)).map(|s| (s.tex, s.uv)),
        model::Icon::Spell(_) | model::Icon::Ability(_) => {
            let w = world?;
            let (lib, k) = i.sprite(w)?;
            gu.and_then(|g| m.list_icon(ctx, g, lib, k, i.picture(w)))
        }
    }
}

/// A canvas's commands in `r`, clipped to it.
fn canvas(
    ui: &egui::Ui,
    m: &super::Modern,
    ctx: &egui::Context,
    gu: Option<&super::super::game_ui::GameUi>,
    world: Option<&super::super::World>,
    r: Rect,
    cmds: &[model::Cmd],
    z: f32,
) {
    use model::Cmd;
    let clip = r.intersect(ui.clip_rect());
    let mut p = ui.painter().with_clip_rect(clip);
    // Canvas units to points: the Mod Interface Size (Modern::mod_zoom)
    let at = |q: [f32; 2]| pos2(r.min.x + q[0] * z, r.min.y + q[1] * z);
    for c in cmds {
        match c {
            Cmd::Line { a, b, width, colour } => {
                p.line_segment([at(*a), at(*b)], Stroke::new(*width * z, rgba(*colour)));
            }
            Cmd::Rect { r: q, colour, to, line, round } => {
                let rr = Rect::from_min_size(at([q[0], q[1]]), vec2(q[2] * z, q[3] * z));
                match (line, to) {
                    (Some(w), _) => {
                        p.rect_stroke(rr, *round * z, Stroke::new(*w * z, rgba(*colour)), StrokeKind::Inside);
                    }
                    (None, Some(to)) => {
                        let mut mesh = egui::Mesh::default();
                        let (t, b) = (rgba(*colour), rgba(*to));
                        for (pt, c) in
                            [(rr.left_top(), t), (rr.right_top(), t), (rr.left_bottom(), b), (rr.right_bottom(), b)]
                        {
                            mesh.colored_vertex(pt, c);
                        }
                        mesh.add_triangle(0, 1, 2);
                        mesh.add_triangle(1, 3, 2);
                        p.add(Shape::mesh(mesh));
                    }
                    (None, None) => {
                        p.rect_filled(rr, *round * z, rgba(*colour));
                    }
                }
            }
            Cmd::Circle { c, radius, colour, line } => match line {
                Some(w) => {
                    p.circle_stroke(at(*c), *radius * z, Stroke::new(*w * z, rgba(*colour)));
                }
                None => {
                    p.circle_filled(at(*c), *radius * z, rgba(*colour));
                }
            },
            Cmd::Tri { pts, colour } => {
                p.add(Shape::convex_polygon(pts.iter().map(|q| at(*q)).collect(), rgba(*colour), Stroke::NONE));
            }
            Cmd::Text { at: q, text, colour, size, align, outline, bold } => {
                let font = if *bold {
                    FontId::new(m.theme.small * size * z, egui::FontFamily::Name(super::STRONG.into()))
                } else {
                    FontId::proportional(m.theme.small * size * z)
                };
                let anchor = [Align2::LEFT_TOP, Align2::CENTER_TOP, Align2::RIGHT_TOP][*align as usize % 3];
                if let Some(o) = outline {
                    for k in 0..8 {
                        let a = k as f32 * std::f32::consts::FRAC_PI_4;
                        p.text(at(*q) + vec2(a.cos(), a.sin()) * z.max(1.0), anchor, text, font.clone(), rgba(*o));
                    }
                }
                p.text(at(*q), anchor, text, font, rgba(*colour));
            }
            Cmd::Clip(q) => {
                let mask=Rect::from_min_size(at([q[0],q[1]]),vec2(q[2]*z,q[3]*z));
                p.set_clip_rect(clip.intersect(mask));
            }
            Cmd::Tip { r: q, title, text, item } => {
                let hit = Rect::from_min_size(at([q[0], q[1]]), vec2(q[2] * z, q[3] * z)).intersect(p.clip_rect());
                let Some(cursor) = ctx.pointer_hover_pos() else { continue };
                let local = ctx.layer_transform_from_global(ui.layer_id()).map_or(cursor, |tr| tr * cursor);
                if !hit.contains(local) || ctx.layer_id_at(cursor) != Some(ui.layer_id()) || ctx.dragged_id().is_some() {
                    continue;
                }
                if let (Some(id), Some(w), Some(gu)) = (item, world, gu)
                    && w.timeless && w.item_info.as_ref().is_some_and(|cache| cache.item(*id).is_some()) {
                    let wait = 0.20 - ctx.input(|i| i.pointer.time_since_last_movement());
                    if wait > 0.0 {
                        ctx.request_repaint_after(std::time::Duration::from_secs_f32(wait));
                        continue;
                    }
                    let screen = ctx.content_rect();
                    let width = (screen.width()-24.).clamp(160., 362.);
                    let x = if cursor.x + width + 20. > screen.right() {cursor.x-width-16.} else {cursor.x+16.};
                    egui::Area::new(egui::Id::unique("canvas item card"))
                        .order(egui::Order::Tooltip).interactable(false).constrain(true)
                        .fixed_pos(pos2(x,cursor.y+12.))
                        .show(ctx, |ui| {
                            ui.set_width(width);
                            super::items::catalog_card(ui, m, Some(gu), w, *id);
                        });
                } else {
                    m.tip_at(ctx, cursor, title, text);
                }
            }
            Cmd::Icon { at: q, size, icon, tint } => {
                if let Some((t, uv)) = icon_tex(m, ctx, gu, world, *icon) {
                    p.image(t, Rect::from_min_size(at(*q), vec2(*size * z, *size * z)), uv, rgba(*tint));
                }
            }
            // Nothing until the actor has been drawn into a portrait this frame (client/portrait.rs).
            Cmd::Portrait { r: q, entity, tint, .. } => {
                if let Some((_, t)) = world.and_then(|w| w.lua.portrait(*entity)) {
                    let rr = Rect::from_min_size(at([q[0], q[1]]), vec2(q[2] * z, q[3] * z));
                    p.image(t, rr, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), rgba(*tint));
                }
            }
        }
    }
}

/// A fold arrow: pointing down when open, right when folded.
fn arrow(p: &egui::Painter, c: egui::Pos2, open: bool, colour: Color32) {
    let pts = if open {
        vec![pos2(c.x - 5.0, c.y - 3.0), pos2(c.x + 5.0, c.y - 3.0), pos2(c.x, c.y + 4.0)]
    } else {
        vec![pos2(c.x - 3.0, c.y - 5.0), pos2(c.x + 4.0, c.y), pos2(c.x - 3.0, c.y + 5.0)]
    };
    p.add(Shape::convex_polygon(pts, colour, Stroke::NONE));
}

impl Click {
    /// The click on the window model.
    pub fn apply(self, win: &mut model::Window) -> (Vec<model::Event>, Vec<crate::audio::Ui>) {
        match self {
            Click::Button(i, c) => win.click_button(i, c),
            Click::Slide(i, s) => win.slide(i, s),
            Click::Row(i, r) => win.pick(i, r),
            Click::Turn(i, d) => win.turn_to(i, d, None),
            Click::TurnTo(i, k) => win.turn_to(i, 0, Some(k)),
            Click::DropPick(i, k) => win.drop_pick(i, k),
            Click::DropHover(i, k) => win.drop_hover(i, k),
            Click::DropClose(i) => win.drop_close(i),
            Click::Colour(i, rgb) => win.set_colour(i, Some(rgb), None),
            Click::Alpha(i, s) => win.set_colour(i, None, Some(s)),
            Click::Sort(i, c) => win.sort(i, c),
            Click::Canvas(i, x, y, right) => win.canvas_click(i, x, y, right),
            Click::AtlasWheel(n, detail) => (vec![crate::client::lua::window::Event::Wheel { id: if detail {"detail"} else {"atlas"}.into(), notches: n }], Vec::new()),
            Click::CanvasHover(i, x, y) => win.canvas_hover(i, x, y),
            Click::Docked(side) => win.docked(side),
            Click::CanvasDrag(i, phase, x, y) => win.canvas_drag(i, phase, x, y),
            Click::Fold(i, line) => win.fold(i, line),
            // The client takes these (lua::window_click).
            Click::Pick(_) | Click::CanvasAt(..) => (Vec::new(), Vec::new()),
        }
    }
}

/// An animated window's state: 0 gone .. 1 open, eased, over ANIM seconds each way (reversing mid-way from where it
/// is). One first seen open starts from 0.
fn opened(ctx: &egui::Context, id: &str, open: bool) -> f32 {
    const ANIM: f64 = 0.16;
    let key = egui::Id::unique(("mod window open", id));
    let now = ctx.input(|i| i.time);
    let (was, since) =
        ctx.data(|d| d.get_temp::<(bool, f64)>(key)).unwrap_or((open, if open { now } else { now - ANIM }));
    let part = |since: f64| ((now - since) / ANIM).clamp(0.0, 1.0);
    let since = if was == open {
        since
    } else {
        let at = if was { part(since) } else { 1.0 - part(since) };
        now - ANIM * if open { at } else { 1.0 - at }
    };
    ctx.data_mut(|d| d.insert_temp(key, (open, since)));
    let done = part(since);
    if done < 1.0 {
        ctx.request_repaint();
    }
    let t = if open { done } else { 1.0 - done };
    (1.0 - (1.0 - t).powi(3)) as f32
}

pub fn draw(p: &mut Panels, w: &mut World) {
    // Edge windows are the edge layer's (extras.rs).
    // The focus panel goes with the target window when an event takes it down (hud.rs).
    let target_down = !super::super::event::keeps_target(w);
    for (mod_id, win) in w.lua.windows_where(|x| !x.edge && (x.open || x.animate)) {
        // One standing in for a built-in panel takes its id: its place, docking, /uimodes and hiding.
        let id = win.panel.clone().unwrap_or_else(|| format!("mod:{mod_id}:{}", win.id));
        if id == "focus" && target_down {
            continue;
        }
        let t = if win.animate { opened(p.ctx, &id, win.open) } else { 1.0 };
        if !win.open && t <= 0.0 {
            continue;
        }
        let (clicks, shown) = panel(p, Some(&*w), &id, &win, t);
        // Folding away after it closed: drawn only.
        if !win.open {
            continue;
        }
        // Timeless XI: its close X: a HUD window closes into UI Modes (as the built-in HUD panels do), any other as
        // Escape closes it (the mod hears "close").
        if p.m.take_closed(&id) {
            if !win.hud && p.m.back_target.borrow().as_deref() != Some(id.as_str()) {
                // Close only related open windows. Back leaves the parent and its filters intact.
                let family: &[&str] = match win.id.as_str() {
                    "artisan_recipe" | "artisan" | "artisan_amount" => &["artisan_amount","artisan_recipe","artisan"],
                    "companion_manager" | "companion_view" => &["companion_view","companion_manager"],
                    "journal" | "timeless_menu" => &[win.id.as_str()],
                    _ => &[],
                };
                if !family.is_empty() {
                    w.tour.cancel_return();
                    if matches!(win.id.as_str(),"artisan_recipe"|"artisan"|"artisan_amount"|"journal") {
                        w.tlmap.book.cancel_children();
                    }
                    for &other in family {
                        if other != win.id {super::super::lua::close_window_by(w,&mod_id,other);}
                    }
                }
            }
            if win.hud {
                p.m.closing.borrow_mut().push(id.clone());
            } else {
                super::super::lua::close_window_by(w, &mod_id, &win.id);
            }
            continue;
        }
        // A click outside a popup closes it.
        if let Some(r) = shown
            && win.popup
            && p.ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|q| !r.contains(q)))
        {
            super::super::lua::close_popup_by(w, &mod_id, &win.id);
        }
        for c in clicks {
            super::super::lua::window_click(w, &mod_id, &win.id, c);
        }
    }
    // The voice chat's window and its list of who is talking (client/voicechat.rs).
    for (which, win) in super::super::voicechat::windows(w) {
        let (clicks, _) = panel(p, None, if which == 0 { "voice" } else { "voice talk" }, &win, 1.0);
        for c in clicks {
            super::super::voicechat::click(w, which, c);
        }
    }
}

/// A mod window's width in points: grown with the Mod Interface Size when it holds a canvas, so the canvas still fits.
pub(super) fn mod_width(m: &super::Modern, win: &model::Window, default: f32) -> f32 {
    let width = if win.width > 0.0 { win.width } else { default };
    if win.elems.iter().any(|e| matches!(e, Elem::Canvas { .. })) { width * m.mod_zoom() } else { width }
}

/// One window as a panel, `t` of the way open (an animated one: faded, and grown up from its bottom edge): the clicks
/// on it and its rect.
fn artisan_scale(m:&super::Modern,ctx:&egui::Context,world:Option<&super::super::World>,win:&model::Window)->f32 {
    if matches!(win.id.as_str(),"artisan"|"artisan_recipe") && world.is_some_and(|w| w.timeless && w.padx.artisan_tv){
        ((ctx.content_rect().width()-56.)/(win.width*m.mod_zoom()).max(1.)).clamp(1.,1.38)
    }else{1.}
}

fn panel(
    p: &mut Panels,
    world: Option<&super::super::World>,
    pid: &str,
    win: &model::Window,
    t: f32,
) -> (Vec<Click>, Option<Rect>) {
    let m = p.m;
    let (ctx, gu) = (p.ctx, p.gu);
    {
        let width = mod_width(m, win, 360.0) * artisan_scale(m,ctx,world,win);
        let mut clicks: Vec<Click> = Vec::new();
        let caption = if m.theme.timeless() && pid == "mod:timeless-journal:journal" {
            "Story archive"
        } else { &win.title };
        let title = (!caption.is_empty()).then_some(Title { icon: None, text: caption, note: None, name: false });
        let frame = if win.framed { "window_normal" } else { "none" };
        // A modal window is centred (on its last height), a popup at its anchor: kept on screen, and opened upward
        // (its bottom at the pointer) when it would run past the bottom.
        let last_h = ctx.data(|d| d.get_temp::<f32>(egui::Id::unique(("mod modal h", pid)))).unwrap_or(120.0);
        let at = if let Some((ax, ay)) = win.anchor {
            let k = ctx.pixels_per_point();
            let (p, screen) = (pos2(ax / k, ay / k), ctx.content_rect());
            // Above the anchor by its whole height (drawn, not the part showing while it grows).
            let full = m.sizes.borrow().get(pid).map_or(last_h, |s| s.y);
            let y = if win.above {
                if p.y - full < screen.min.y { p.y } else { p.y - full }
            } else if p.y + last_h > screen.max.y {
                p.y - last_h
            } else {
                p.y
            };
            Some(pos2(p.x.min(screen.max.x - width).max(screen.min.x), y.min(screen.max.y - last_h).max(screen.min.y)))
        } else if win.modal {
            Some(ctx.content_rect().center() - vec2(width / 2.0, last_h / 2.0))
        } else {
            None
        };
        let (alpha, fold) = if t < 1.0 { (t, t) } else { (1.0, 1.0) };
        // Timeless XI: a close X on every mod window but a prompt (modal) or a popup; modwin::draw acts on it.
        let close = Some(!win.modal && !win.popup);
        let show = Show { hud_only: win.hud || !win.open, title, size: vec2(width, 0.0), frame, at, alpha, fold, close, ..Default::default() };
        let shown = p.show(pid, show, |ui, _| {
            if t < 1.0 {
                ui.multiply_opacity(t);
            }
            if matches!(win.id.as_str(),"artisan"|"artisan_recipe"|"atlas") {
                egui::ScrollArea::vertical().id_salt(("craft scroll",pid))
                    .max_height(if win.id == "atlas" { (640. * m.mod_zoom()).min((ctx.content_rect().height()-90.).max(180.)) }
                        else { (ctx.content_rect().height()-90.).max(180.) }).auto_shrink([false,true])
                    .show(ui,|ui| {
                        if win.id != "atlas" && win.focus && let Some(w)=world {
                            ui.scroll_with_delta(vec2(0.,w.padx.details_scroll));
                        }
                        body(ui,m,ctx,gu,world,pid,win,&mut clicks);
                    });
            }else{
                body(ui,m,ctx,gu,world,pid,win,&mut clicks)
            }
        });
        if let Some(r) = shown
            && win.modal
        {
            ctx.data_mut(|d| d.insert_temp(egui::Id::unique(("mod modal h", pid)), r.height()));
        }
        (clicks, shown)
    }
}

/// A window's elements and its help line (in its panel, or an edge window's body); clicks into `clicks`.
pub(super) fn body(
    ui: &mut egui::Ui,
    m: &super::Modern,
    ctx: &egui::Context,
    gu: Option<&super::super::game_ui::GameUi>,
    world: Option<&super::super::World>,
    pid: &str,
    win: &model::Window,
    clicks: &mut Vec<Click>,
) {
    let small = FontId::proportional(m.theme.small);
    let (text_c, muted) = (m.theme.color("text"), m.theme.color("muted"));
    let mut hover_tip: Option<&str> = None;
    // A list row's tip under the pointer: before its element's.
    let mut row_tip: Option<&str> = None;
    let hidden = win.hidden();
    for (i, e) in win.elems.iter().enumerate() {
        if hidden[i] {
            continue;
        }
        let here = win.focus && i == win.at;
        let top = ui.cursor().min.y;
        match e {
            // The Timers' panels draw their sections, the minimap's its map (extras.rs).
            Elem::Timers { .. } | Elem::Map { .. } => {}
            Elem::Lines { lines, .. } => {
                if let Some(line) = super::extras::lines_body(ui, m, lines) {
                    clicks.push(Click::Fold(i, line));
                }
            }
            Elem::Chip { text, note, tone, detail, .. } => super::pending::chip(ui, m, text, note, *tone, detail),
            Elem::Targets { rows, .. } => {
                if let Some(w) = world
                    && let Some(id) = super::hud::other_rows(ui, m, &super::hud::other_views(w, gu, rows))
                {
                    clicks.push(Click::Pick(id));
                }
            }
            Elem::Text { text, dim, colour, .. } => {
                ui.label(
                    RichText::new(text)
                        .size(m.theme.small)
                        .color(colour.map_or(if *dim { muted } else { text_c }, rgba)),
                );
                ui.add_space(4.0);
            }
            Elem::Buttons { label, items, marked, .. } => {
                let labels: Vec<&str> = items.iter().map(String::as_str).collect();
                let lit = marked.map_or(0, |k| 1u64 << k.min(63));
                let cursor = (here && !win.edit).then_some(win.col);
                let (hit, _) =
                    kit::setting(ui, m, label, here, false, here, |ui| kit::buttons(ui, m, &labels, cursor, lit, 0));
                if let Some(c) = hit {
                    clicks.push(Click::Button(i, c));
                }
            }
            Elem::Slider { label, n, at, shown, .. } => {
                let (hit, _) = kit::slider_setting(ui, m, label, here, here, *n, *at, shown);
                if let Some(s) = hit {
                    clicks.push(Click::Slide(i, s));
                }
            }
            Elem::List { id, rows, columns, at, height, .. } => {
                let h = 26.0;
                let cols = model::columns(columns, ui.available_width() - 28.0);
                if model::has_header(columns) {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
                    for (c, &(cx, cw, right)) in cols.iter().enumerate() {
                        let cr = Rect::from_min_size(pos2(r.min.x + 10.0 + cx, r.min.y), vec2(cw, r.height()));
                        let resp = ui.interact(cr, ui.scope_id().with(("mod col", &win.id, id, c)), Sense::click());
                        let ink = if resp.hovered() { text_c } else { muted };
                        let p = ui.painter().with_clip_rect(cr);
                        if right {
                            p.text(
                                pos2(cr.max.x - 6.0, cr.center().y),
                                Align2::RIGHT_CENTER,
                                &columns[c].title,
                                small.clone(),
                                ink,
                            );
                        } else {
                            p.text(
                                pos2(cr.min.x, cr.center().y),
                                Align2::LEFT_CENTER,
                                &columns[c].title,
                                small.clone(),
                                ink,
                            );
                        }
                        if resp.clicked() {
                            clicks.push(Click::Sort(i, c));
                        }
                    }
                }
                let mut pointed = None;
                let out = kit::list(
                    ui,
                    m,
                    ("mod list", &win.id, id),
                    rows.len(),
                    Some(*at),
                    here,
                    here,
                    h,
                    kit::list_height(ui, h, *height),
                    |_| false,
                    |ui, row| {
                        let r = &rows[row.index];
                        if ui.rect_contains_pointer(row.rect) {
                            pointed = Some(row.index);
                        }
                        let ink = r.colour.map_or_else(|| kit::ink(m, row), rgba);
                        let cy = row.rect.center().y;
                        let mut x = row.rect.min.x + 10.0;
                        if let Some(i) = r.icon {
                            if let Some((t, uv)) = icon_tex(m, ctx, gu, world, i) {
                                ui.painter().image(
                                    t,
                                    Rect::from_center_size(pos2(x + 9.0, cy), vec2(18.0, 18.0)),
                                    uv,
                                    Color32::WHITE,
                                );
                            }
                            x += 24.0;
                        }
                        if cols.is_empty() {
                            ui.painter().text(pos2(x, cy), Align2::LEFT_CENTER, r.cells.join("  "), small.clone(), ink);
                        }
                        for (c, &(cx, cw, right)) in cols.iter().enumerate() {
                            let Some(cell) = r.cells.get(c) else { continue };
                            let left = if c == 0 { x } else { row.rect.min.x + 10.0 + cx };
                            let cr = Rect::from_min_max(
                                pos2(left, row.rect.min.y),
                                pos2(row.rect.min.x + 10.0 + cx + cw - 4.0, row.rect.max.y),
                            );
                            let p = ui.painter().with_clip_rect(cr.intersect(row.rect));
                            if right {
                                p.text(pos2(cr.max.x - 2.0, cy), Align2::RIGHT_CENTER, cell, small.clone(), ink);
                            } else {
                                p.text(pos2(cr.min.x, cy), Align2::LEFT_CENTER, cell, small.clone(), ink);
                            }
                        }
                    },
                );
                if let Some(k) = out.clicked {
                    clicks.push(Click::Row(i, k));
                }
                if let Some(t) = pointed.and_then(|k| rows.get(k)).map(|r| r.tip.as_str()).filter(|t| !t.is_empty()) {
                    row_tip = Some(t);
                }
                ui.add_space(6.0);
            }
            // The training regime's row: the label, the count at the right, a thin bar under; dim when done.
            Elem::Gauge { label, value, text, row: true, dim, .. } => {
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
                let colour = if *dim { muted } else { text_c };
                ui.painter().text(
                    pos2(rect.min.x, rect.min.y + 2.0),
                    Align2::LEFT_TOP,
                    label,
                    FontId::proportional(m.theme.small),
                    colour,
                );
                ui.painter().text(
                    pos2(rect.max.x, rect.min.y + 2.0),
                    Align2::RIGHT_TOP,
                    text,
                    FontId::monospace(m.theme.small),
                    colour,
                );
                let bar = Rect::from_min_max(pos2(rect.min.x, rect.max.y - 6.0), pos2(rect.max.x, rect.max.y - 2.0));
                ui.painter().rect_filled(bar, 2.0, m.theme.color("charcoal"));
                if *value > 0.0 {
                    let fill = Rect::from_min_max(bar.min, pos2(bar.min.x + bar.width() * value.min(1.0), bar.max.y));
                    ui.painter().rect_filled(fill, 2.0, if *dim { muted } else { m.theme.color("gold") });
                }
            }
            Elem::Gauge { label, value, text, kind, .. } => {
                let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 33.0), egui::Sense::hover());
                let bar = egui::Rect::from_min_max(pos2(r.min.x, r.max.y - super::hud::BAR), r.max);
                super::hud::labelled_bar(ui, m, kind, bar, value.clamp(0.0, 1.0), (label, text_c), (text, text_c));
            }
            Elem::Separator => {
                ui.separator();
            }
            Elem::Tabs { id, items, at } => {
                let labels: Vec<&str> = items.iter().map(String::as_str).collect();
                if let Some(k) = kit::tab_strip(ui, m, &format!("mod tabs {pid}:{id}"), &labels, *at, here) {
                    clicks.push(Click::TurnTo(i, k));
                }
            }
            Elem::Input { label, text, key: true, .. } => {
                let listening = here && win.edit;
                let shown = if listening {
                    "Press a key\u{2026}".to_string()
                } else if text.is_empty() {
                    "No key".to_string()
                } else {
                    crate::client::lua::combo_label(text)
                };
                let (field, _) = kit::setting(ui, m, label, here, false, here, |ui| {
                    let r = kit::field(ui, m, "", listening.then_some(0), ui.available_width(), small.clone(), None);
                    let c = if listening || text.is_empty() { muted } else { text_c };
                    let x = r.min.x + if listening { 16.0 } else { 10.0 };
                    ui.painter().text(pos2(x, r.center().y), Align2::LEFT_CENTER, shown, small.clone(), c);
                    r
                });
                if ui.interact(field, ui.scope_id().with(("mod input", &win.id, i)), Sense::click()).clicked() {
                    clicks.push(Click::Button(i, 0));
                }
            }
            Elem::Input { label, text, .. } => {
                // The line typing goes into shows its caret at the end while the window has the focus.
                let caret = if here && win.edit {
                    Some(win.caret)
                } else {
                    (!(m.theme.timeless() && matches!(win.id.as_str(), "artisan" | "atlas")) && win.focus && !win.typing() && win.type_into() == Some(i)).then(|| text.chars().count())
                };
                let label = if m.theme.timeless() && matches!(win.id.as_str(), "artisan" | "atlas") && win.filter_input() == Some(i) {
                    "Find  Ctrl+F"
                } else { label.as_str() };
                let (field, _) = kit::setting(ui, m, label, here, false, here, |ui| {
                    kit::field(ui, m, text, caret, ui.available_width(), small.clone(), None)
                });
                if ui.interact(field, ui.scope_id().with(("mod input", &win.id, i)), Sense::click()).clicked() {
                    clicks.push(Click::Button(i, 0));
                }
            }
            // As the login form's combo fields: the arrow at the right end, the open list under it over the window.
            Elem::Choice { label, items, at, drop: true, .. } => {
                let v = items.get(*at).map_or("", String::as_str);
                let (field, _) = kit::setting(ui, m, label, here, false, here, |ui| {
                    let r = kit::field(ui, m, v, None, ui.available_width(), small.clone(), None);
                    let a = Rect::from_min_max(pos2(r.max.x - 28.0, r.min.y), r.max);
                    kit::combo_arrow(ui.painter(), m, a, m.theme.small);
                    r
                });
                if ui.interact(field, ui.scope_id().with(("mod dropdown", &win.id, i)), Sense::click()).clicked() {
                    clicks.push(Click::Button(i, 0));
                }
                if win.drop_open() == Some(i) {
                    let id = egui::Id::unique("mod dropdown list").with((pid, &win.id, i));
                    let out = kit::combo_list(ctx, m, id, field, items, win.drop_at, small.clone());
                    if let Some(k) = out.picked {
                        clicks.push(Click::DropPick(i, k));
                    } else if let Some(k) = out.hovered.filter(|k| *k != win.drop_at) {
                        clicks.push(Click::DropHover(i, k));
                    }
                    if out.away {
                        clicks.push(Click::DropClose(i));
                    }
                }
            }
            Elem::Choice { label, items, at, .. } => {
                let v = items.get(*at).map_or("", String::as_str);
                let (hit, _) = kit::setting(ui, m, label, here, false, here, |ui| {
                    let mut hit = None;
                    ui.horizontal(|ui| {
                        let s = kit::Btn { lit: false, cursor: false, off: items.len() < 2 };
                        if kit::clicked(&kit::button(ui, m, "‹", 34.0, s), s) {
                            hit = Some(-1);
                        }
                        let (r, resp) =
                            ui.allocate_exact_size(vec2((ui.available_width() - 42.0).max(40.0), 30.0), Sense::click());
                        let v = kit::elide(ui, v, &small, r.width() - 8.0);
                        ui.painter().with_clip_rect(r).text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            v,
                            small.clone(),
                            if here { text_c } else { muted },
                        );
                        if resp.clicked() {
                            hit = Some(1);
                        }
                        if kit::clicked(&kit::button(ui, m, "›", 34.0, s), s) {
                            hit = Some(1);
                        }
                    });
                    hit
                });
                if let Some(d) = hit {
                    clicks.push(Click::Turn(i, d));
                }
            }
            Elem::Colour { label, value, alpha, .. } => {
                let open = here && win.edit;
                kit::setting(ui, m, label, here, false, here, |ui| {
                    ui.horizontal(|ui| {
                        let (r, resp) = ui.allocate_exact_size(vec2(64.0, 26.0), Sense::click());
                        ui.painter().rect_filled(r, 4.0, rgba(*value));
                        ui.painter().rect_stroke(r, 4.0, Stroke::new(1.0, muted), StrokeKind::Inside);
                        if resp.clicked() {
                            clicks.push(Click::Button(i, 0));
                        }
                        for (c, name) in ["R", "G", "B", "A"].iter().enumerate().take(if *alpha { 4 } else { 3 }) {
                            let ink = if open && c == win.chan { m.theme.color("focus") } else { muted };
                            ui.label(RichText::new(format!("{name} {}", value[c])).size(m.theme.small).color(ink));
                        }
                    });
                    if open {
                        if let Some(rgb) =
                            kit::colour_picker(ui, m, [value[0], value[1], value[2]], ui.available_width())
                        {
                            clicks.push(Click::Colour(i, rgb));
                        }
                        if *alpha {
                            let (hit, _) = kit::slider_setting(
                                ui,
                                m,
                                "A",
                                false,
                                false,
                                model::STEPS,
                                model::to_step(value[3]),
                                &value[3].to_string(),
                            );
                            if let Some(s) = hit {
                                clicks.push(Click::Alpha(i, s));
                            }
                        }
                    }
                });
            }
            Elem::Canvas { w: cw, h: ch, cmds, nav, .. } => {
                // Drawn Mod Interface Size times as big; what the mod hears back is in its own units
                let z = m.mod_zoom() * artisan_scale(m,ctx,world,win);
                let (r, resp) = ui.allocate_exact_size(vec2(*cw * z, *ch * z), Sense::click_and_drag());
                canvas(ui, m, ctx, gu, world, r, cmds, z);
                if win.id == "atlas" && resp.hovered() {
                    let n = ui.input_mut(|i| {
                        let y = i.smooth_scroll_delta.y;
                        i.smooth_scroll_delta.y = 0.0;
                        y / 40.0
                    });
                    if n != 0.0 {
                        if resp.hover_pos().is_some_and(|p| p.x < r.left()+298.0*z) {
                            clicks.push(Click::AtlasWheel(n,false));
                        } else {
                            clicks.push(Click::AtlasWheel(n,true));
                        }
                    }
                }
                if win.id == "atlas" && win.focus && let Some(w)=world && w.padx.details_scroll!=0. {
                    clicks.push(Click::AtlasWheel(w.padx.details_scroll / 45., true));
                }
                let nav_id = ui.scope_id().with(("canvas focus", pid, i));
                if here && let Some(target) = nav.current() {
                    let [x, y, w, h] = target.rect;
                    let rect = Rect::from_min_size(r.min + vec2(x, y) * z, vec2(w, h) * z);
                    kit::ring(ui.painter(), m, rect.shrink(1.0), 2.0);
                    if ui.data(|d| d.get_temp::<[f32; 4]>(nav_id)) != Some(target.rect) {
                        ui.scroll_to_rect(rect.expand(4.0), None);
                        ui.data_mut(|d| d.insert_temp(nav_id, target.rect));
                    }
                } else {
                    ui.data_mut(|d| d.remove::<[f32; 4]>(nav_id));
                }
                let shown = r.intersect(ui.clip_rect());
                if shown.is_positive() {
                    let ppp = ctx.pixels_per_point();
                    // Under the pointer, whether it is on top there: no panel or window over it (tips aside).
                    let top = ctx.pointer_latest_pos().is_none_or(|q| {
                        !shown.contains(q)
                            || ctx.layer_id_at(q).is_none_or(|l| l == ui.layer_id() || l.order == egui::Order::Tooltip)
                    });
                    clicks.push(Click::CanvasAt(
                        i,
                        [r.min.x * ppp, r.min.y * ppp],
                        [shown.min.x * ppp, shown.min.y * ppp, shown.max.x * ppp, shown.max.y * ppp],
                        ppp * z,
                        top,
                    ));
                }
                let at = resp
                    .interact_pointer_pos()
                    .or_else(|| ctx.input(|inp| inp.pointer.latest_pos()))
                    .map(|q| ((q.x - r.min.x) / z, (q.y - r.min.y) / z));
                if (resp.clicked() || resp.secondary_clicked())
                    && let Some(q) = resp.interact_pointer_pos()
                {
                    clicks.push(Click::Canvas(i, (q.x - r.min.x) / z, (q.y - r.min.y) / z, resp.secondary_clicked()));
                }
                // The pointer over it as it moves, and once when it leaves.
                let was = egui::Id::unique(("canvas hover", pid, i));
                let inside = resp.hover_pos().map(|q| ((q.x - r.min.x) / z, (q.y - r.min.y) / z));
                let last = ctx.data(|d| d.get_temp::<(f32, f32)>(was));
                match (inside, last) {
                    (Some(q), l) if l != Some(q) => {
                        ctx.data_mut(|d| d.insert_temp(was, q));
                        clicks.push(Click::CanvasHover(i, q.0, q.1));
                    }
                    (None, Some(_)) => {
                        ctx.data_mut(|d| d.remove::<(f32, f32)>(was));
                        clicks.push(Click::CanvasHover(i, -1.0, -1.0));
                    }
                    _ => {}
                }
                if let Some((x, y)) = at {
                    let anchored = win.id == "atlas" || win.id == "companion_manager";
                    if resp.drag_started_by(egui::PointerButton::Primary) && anchored {
                        // egui starts a drag after a threshold. Anchor to the initial press,
                        // including for fast swipes and scaled panels.
                        let origin = ctx.input(|input| input.pointer.press_origin())
                            .map(|q| ctx.layer_transform_from_global(ui.layer_id()).map_or(q, |tr| tr * q))
                            .map(|q| (q - r.min) / z).unwrap_or(vec2(x,y));
                        clicks.push(Click::CanvasDrag(i, 0, origin.x, origin.y));
                        clicks.push(Click::CanvasDrag(i, 1, x, y));
                    } else if resp.drag_started() && !anchored {
                        clicks.push(Click::CanvasDrag(i, 0, x, y));
                    } else if resp.drag_stopped() {
                        clicks.push(Click::CanvasDrag(i, 2, x, y));
                    } else if resp.dragged() {
                        clicks.push(Click::CanvasDrag(i, 1, x, y));
                    }
                }
                ui.add_space(6.0);
            }
            Elem::Section { label, open, .. } => {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
                let ink = if here || resp.hovered() { text_c } else { muted };
                arrow(ui.painter(), pos2(r.min.x + 9.0, r.center().y), *open, ink);
                ui.painter().text(pos2(r.min.x + 22.0, r.center().y), Align2::LEFT_CENTER, label, small.clone(), ink);
                if here {
                    kit::ring(ui.painter(), m, r, 6.0);
                }
                if resp.clicked() {
                    clicks.push(Click::Button(i, 0));
                }
                ui.add_space(4.0);
            }
        }
        // The tip of the element under the pointer.
        let span = Rect::from_min_max(pos2(ui.max_rect().min.x, top), pos2(ui.max_rect().max.x, ui.cursor().min.y));
        if let Some(t) = win.meta.get(i).map(|m| m.tip.as_str()).filter(|t| !t.is_empty())
            && ui.rect_contains_pointer(span)
        {
            hover_tip = Some(t);
        }
    }
    // The last input picks the help: after a key the cursor's, after the pointer moves what it rests on.
    let keys_id = egui::Id::unique(("mod help by keys", pid, &win.id));
    let (moved, keyed) = ui.input(|i| {
        (
            i.pointer.delta() != vec2(0.0, 0.0),
            i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. })),
        )
    });
    let by_keys = keyed || (!moved && ui.data(|d| d.get_temp::<bool>(keys_id)).unwrap_or(false));
    ui.data_mut(|d| d.insert_temp(keys_id, by_keys));
    let pointed = if by_keys && win.focus { None } else { row_tip.or(hover_tip) };
    let help = pointed.unwrap_or(if win.focus { win.help_now() } else { &win.help });
    if win.focus && win.id=="artisan" && let Some(w)=world.filter(|w| w.timeless && w.padx.used) {
        let n=super::super::timeless::padx::names(w);
        let (a,b)=if w.pad_cfg.swap {(n.b,n.a)}else{(n.a,n.b)};
        ui.colored_label(m.theme.color("focus"),format!("{} Select   {} Back   {} Details   {} Pin   {}/{} Tabs   {}/{} Pages   {} TV size",a,b,n.x,n.y,n.lb,n.rb,n.lt,n.rt,n.view));
    }
    if !help.is_empty() {
        ui.label(RichText::new(help).size(m.theme.small).color(muted));
    }
}
