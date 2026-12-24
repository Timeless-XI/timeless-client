//! Timeless XI: the friends list on screen (its state and rules are `timeless/friends.rs`). A panel that never takes the
//! keys: who's online (job, zone, map square), who's off and since when, friend requests. A click on a friend opens
//! the menu. In Modern and Timeless it is one of the panels (it keeps its place); in Classic a window of its own.

use super::super::padnav::{PadClick, Panel::Friends as FriendsPanel};
use super::super::World;
use super::super::timeless::friends::{self, Friend, Friends};
use super::{Modern, Panels, Title, kit};
use egui::{Align2, Color32, Context, FontFamily, FontId, Id, Order, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};

const W: f32 = 290.0;

/// What was clicked (done after drawing, with the world mutable).
enum Ask {
    Friend(String, Pos2),
    Accept(String),
    Decline(String, Pos2),
    Sent(String, Pos2),
    Add(Pos2),
    Options(Pos2),
    Fold,
    Offline,
    Submit,
    Cancel,
}

fn good() -> Color32 {
    Color32::from_rgb(126, 214, 160)
}

fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(super::STRONG.into()))
}

fn name_font(m: &Modern) -> FontId {
    FontId::new(m.theme.ui, FontFamily::Name(super::NAME.into()))
}

fn dot(p: &egui::Painter, m: &Modern, at: Pos2, on: u8) {
    match on {
        0 => p.circle_stroke(at, 3.6, Stroke::new(1.3, m.theme.color("muted"))),
        1 => p.circle_filled(at, 4.2, good()),
        _ => p.circle_filled(at, 4.2, m.theme.color("tp")),
    };
}

/// A row `h` tall, lit under the pointer.
fn row(ui: &mut Ui, m: &Modern, h: f32) -> (Rect, egui::Response) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 4.0, m.theme.color("focus").gamma_multiply(0.18));
    }
    (r, resp)
}

/// The place in the pop-up's corner: the pointer's.
fn at(ui: &Ui, r: Rect) -> Pos2 {
    ui.ctx().input(|i| i.pointer.interact_pos()).unwrap_or(r.left_bottom())
}

/// A section's heading with its rule; with `open`, an arrow, and it folds on a click.
fn heading(ui: &mut Ui, m: &Modern, text: &str, open: Option<bool>) -> bool {
    let sense = if open.is_some() { Sense::click() } else { Sense::hover() };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), sense);
    let hot = open.is_some() && resp.hovered();
    let c = m.theme.color(if hot { "focus" } else { "gold" });
    let p = ui.painter();
    let y = r.center().y + 2.0;
    let t = p.text(pos2(r.min.x + 2.0, y), Align2::LEFT_CENTER, text, strong(m.theme.small * 0.9), c);
    let end = r.max.x - if open.is_some() { 20.0 } else { 2.0 };
    p.hline(t.max.x + 8.0..=end, y, Stroke::new(1.0, m.theme.color("bronze").gamma_multiply(0.6)));
    if let Some(open) = open {
        let q = pos2(r.max.x - 9.0, y);
        let pts = if open {
            vec![q + vec2(-5.0, -3.0), q + vec2(5.0, -3.0), q + vec2(0.0, 4.0)]
        } else {
            vec![q + vec2(-3.0, -5.0), q + vec2(4.0, 0.0), q + vec2(-3.0, 5.0)]
        };
        p.add(egui::Shape::convex_polygon(pts, c, Stroke::NONE));
    }
    open.is_some() && resp.pad_click(FriendsPanel)
}

/// The name, after a star when pinned; where it ends.
fn name(ui: &Ui, m: &Modern, f: &Friends, who: &str, at: Pos2, c: Color32) -> f32 {
    let p = ui.painter();
    let mut x = at.x;
    if f.prefs.pins.contains(who) {
        // A drawn star (a font may lack the glyph).
        let o = pos2(x + 5.0, at.y);
        let tip = |k: usize, r: f32| {
            let a = k as f32 * std::f32::consts::TAU / 10.0 - std::f32::consts::FRAC_PI_2;
            o + vec2(a.cos(), a.sin()) * r
        };
        let sand = m.theme.color("tp");
        for k in (0..10).step_by(2) {
            let pts = vec![tip(k, 5.5), tip(k + 1, 2.4), o, tip(k + 9, 2.4)];
            p.add(egui::Shape::convex_polygon(pts, sand, Stroke::NONE));
        }
        x += 15.0;
    }
    p.text(pos2(x, at.y), Align2::LEFT_CENTER, who, name_font(m), c).max.x
}

fn code(job: u8) -> Option<&'static str> {
    super::super::timeless::book::JOBS.get(job as usize).copied().filter(|c| !c.is_empty())
}

/// "WHM75/BLM37"
fn jobs_text(j: [u8; 4]) -> String {
    match (code(j[0]), code(j[2]).filter(|_| j[3] > 0)) {
        (Some(a), Some(b)) => format!("{a}{}/{b}{}", j[1], j[3]),
        (Some(a), None) => format!("{a}{}", j[1]),
        _ => String::new(),
    }
}

/// Where a friend is, and whether that's our zone.
fn place(w: &World, f: &Friend) -> (String, bool) {
    let Some(z) = f.zone else { return ("Location hidden".into(), false) };
    let zone = w.names.as_ref().and_then(|n| crate::dat::names::NameSource::place(&**n, z as u32)).unwrap_or_default();
    let here = w.zone == Some(z);
    match f.grid() {
        _ if f.house => (format!("{zone}, Mog House"), here),
        Some(g) => (format!("{zone} {g}"), here),
        None => (zone, here),
    }
}

fn online(ui: &mut Ui, m: &Modern, w: &World, f: &Friends, x: &Friend) -> Option<Ask> {
    let (r, resp) = row(ui, m, 38.0);
    let p = ui.painter();
    let y = r.min.y + 12.0;
    dot(p, m, pos2(r.min.x + 9.0, y), x.on);
    let end = name(ui, m, f, &x.name, pos2(r.min.x + 20.0, y), m.theme.color("text"));
    let small = FontId::proportional(m.theme.small * 0.88);
    if x.on == 2 {
        p.text(pos2(end + 7.0, y + 0.5), Align2::LEFT_CENTER, "Away", small.clone(), m.theme.color("tp"));
    }
    if let Some(c) = code(x.jobs[0]) {
        let mut fill = m.theme.color(&format!("job_{}", c.to_ascii_lowercase()));
        if fill == Color32::MAGENTA {
            fill = m.theme.color("bronze");
        }
        let q = Rect::from_min_size(pos2(r.max.x - 60.0, r.min.y + 4.0), vec2(56.0, 16.0));
        let edge = Stroke::new(1.0, m.theme.color("gold").gamma_multiply(0.4));
        p.rect(q, 3.0, fill, edge, egui::StrokeKind::Inside);
        let light = fill.r() as u32 * 30 + fill.g() as u32 * 59 + fill.b() as u32 * 11 > 14000;
        let ink = if light { Color32::from_rgb(20, 22, 30) } else { Color32::from_rgb(245, 248, 255) };
        p.text(q.center(), Align2::CENTER_CENTER, format!("{c} {}", x.jobs[1]), strong(m.theme.small * 0.8), ink);
    }
    let (where_, here) = place(w, x);
    let text = kit::elide(ui, &where_, &small, r.width() - 26.0);
    let c = m.theme.color(if here { "focus" } else { "muted" });
    ui.painter().text(pos2(r.min.x + 20.0, r.min.y + 28.0), Align2::LEFT_CENTER, text, small, c);
    let note = f.prefs.notes.get(&x.name).map(|n| format!("\n{n}")).unwrap_or_default();
    m.tip(ui, r, &x.name, &format!("{}{note}\nClick for tell, invite and more.", jobs_text(x.jobs)));
    resp.pad_click(FriendsPanel).then(|| Ask::Friend(x.name.clone(), at(ui, r)))
}

fn offline(ui: &mut Ui, m: &Modern, f: &Friends, x: &Friend) -> Option<Ask> {
    let (r, resp) = row(ui, m, 23.0);
    let y = r.center().y;
    dot(ui.painter(), m, pos2(r.min.x + 9.0, y), 0);
    name(ui, m, f, &x.name, pos2(r.min.x + 20.0, y), m.theme.color("muted"));
    right(ui, m, r, &f.seen(x));
    if let Some(n) = f.prefs.notes.get(&x.name) {
        m.tip(ui, r, &x.name, n);
    }
    resp.pad_click(FriendsPanel).then(|| Ask::Friend(x.name.clone(), at(ui, r)))
}

fn right(ui: &Ui, m: &Modern, r: Rect, s: &str) {
    let font = FontId::proportional(m.theme.small * 0.88);
    let c = m.theme.color("muted").gamma_multiply(0.85);
    ui.painter().text(pos2(r.max.x - 4.0, r.center().y), Align2::RIGHT_CENTER, s, font, c);
}

/// The list's contents; `f` is the world's friends, out of it while they draw.
fn body(ui: &mut Ui, m: &Modern, w: &World, f: &mut Friends) -> Vec<Ask> {
    let mut asks = Vec::new();
    ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
    let (on, off) = f.sorted();
    let list = f.list.clone();
    let small = m.theme.small;
    // How many are on (a click folds the rest away), Add, options.
    ui.horizontal(|ui| {
        let wide = (ui.available_width() - 64.0 - 34.0 - 12.0).max(60.0);
        let (r, resp) = ui.allocate_exact_size(vec2(wide, 26.0), Sense::click());
        let p = ui.painter();
        let hot = resp.hovered() && list.is_some();
        match &list {
            Some(l) => {
                dot(p, m, pos2(r.min.x + 9.0, r.center().y), [1, 2, 0][l.status as usize % 3]);
                let s = match l.friends.len() {
                    0 => "Online".to_string(),
                    n => format!("{} of {n} online", on.len()),
                };
                let c = m.theme.color(if hot { "focus" } else { "text" });
                let at = pos2(r.min.x + 20.0, r.center().y);
                let t = p.text(at, Align2::LEFT_CENTER, s, FontId::proportional(small), c);
                if f.prefs.folded && !l.requests.is_empty() {
                    let s = format!("{} new", l.requests.len());
                    let at = pos2(t.max.x + 10.0, r.center().y);
                    p.text(at, Align2::LEFT_CENTER, s, strong(small * 0.9), m.theme.color("tp"));
                }
                m.tip(ui, r, "", if f.prefs.folded { "Click to show the list." } else { "Click to fold the list away." });
                if resp.pad_click(FriendsPanel) {
                    asks.push(Ask::Fold);
                }
            }
            None => {
                let s = if f.none { "Not on this server yet" } else { "Connecting..." };
                let at = pos2(r.min.x + 4.0, r.center().y);
                p.text(at, Align2::LEFT_CENTER, s, FontId::proportional(small), m.theme.color("muted"));
            }
        }
        let s = kit::Btn { lit: true, off: list.is_none(), ..Default::default() };
        let b = kit::button(ui, m, "Add", 64.0, s);
        m.tip(ui, b.rect, "", "Add a friend: your target, your party, or by name.");
        if !s.off && b.pad_click(FriendsPanel) {
            asks.push(Ask::Add(b.rect.left_bottom()));
        }
        let b = kit::button(ui, m, "...", 34.0, kit::Btn::default());
        m.tip(ui, b.rect, "", "Your status, privacy and notices.");
        if b.pad_click(FriendsPanel) {
            asks.push(Ask::Options(b.rect.left_bottom()));
        }
    });

    // The line being typed.
    f.typing = false;
    if let Some(e) = &mut f.entry {
        ui.add_space(4.0);
        let (title, go, max) = match &e.note_on {
            None => ("Type a character's name".to_string(), "Send Request", 15),
            Some(n) => (format!("Note on {n} (only you see it)"), "Save", 60),
        };
        ui.label(egui::RichText::new(title).size(small * 0.88).color(m.theme.color("muted")));
        let edit = egui::TextEdit::singleline(&mut e.text)
            .char_limit(max)
            .font(FontId::proportional(small))
            .desired_width(ui.available_width() - 10.0);
        let resp = ui.add(edit);
        // The modern layer gives up egui's keyboard focus every frame (client/modern/mod.rs: Tab must not walk onto
        // a widget), so the line asks for it every frame while it is open, as the hotbar's lines do; asked once,
        // the line lost it the next frame and took no typing.
        e.focused = true;
        resp.request_focus();
        f.typing = true;
        let (enter, escape) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
        if enter {
            asks.push(Ask::Submit);
        } else if escape {
            asks.push(Ask::Cancel);
        }
        ui.horizontal(|ui| {
            if kit::button(ui, m, go, 0.0, kit::Btn { lit: true, ..Default::default() }).clicked() {
                asks.push(Ask::Submit);
            }
            if kit::button(ui, m, "Cancel", 0.0, kit::Btn::default()).clicked() {
                asks.push(Ask::Cancel);
            }
        });
        ui.add_space(4.0);
    }

    let Some(l) = list.filter(|_| !f.prefs.folded) else { return asks };
    if l.friends.is_empty() && l.requests.is_empty() && l.sent.is_empty() {
        ui.add_space(4.0);
        let s = "No friends here yet. Press Add, or right-click a player and choose Add Friend.";
        ui.label(egui::RichText::new(s).size(small * 0.92).color(m.theme.color("muted")));
        return asks;
    }
    let tall = (ui.ctx().content_rect().height() * 0.5).max(160.0);
    egui::ScrollArea::vertical().id_salt("tl friends").max_height(tall).auto_shrink([false, true]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        if !l.requests.is_empty() {
            let many = l.requests.len();
            let s = if many == 1 { "Friend Request".into() } else { format!("Friend Requests ({many})") };
            heading(ui, m, &s, None);
            for n in &l.requests {
                ui.horizontal(|ui| {
                    let wide = (ui.available_width() - 74.0 * 2.0 - 12.0).max(40.0);
                    let (r, _) = ui.allocate_exact_size(vec2(wide, 28.0), Sense::hover());
                    let at = pos2(r.min.x + 8.0, r.center().y);
                    let s = kit::elide(ui, n, &name_font(m), r.width() - 8.0);
                    ui.painter().text(at, Align2::LEFT_CENTER, s, name_font(m), m.theme.color("text"));
                    if kit::button(ui, m, "Accept", 74.0, kit::Btn { lit: true, ..Default::default() }).pad_click(FriendsPanel) {
                        asks.push(Ask::Accept(n.clone()));
                    }
                    let b = kit::button(ui, m, "Decline", 74.0, kit::Btn::default());
                    if b.pad_click(FriendsPanel) {
                        asks.push(Ask::Decline(n.clone(), b.rect.left_bottom()));
                    }
                });
            }
            if !on.is_empty() {
                heading(ui, m, "Online", None);
            }
        }
        for x in &on {
            asks.extend(online(ui, m, w, f, x));
        }
        if !l.sent.is_empty() || !off.is_empty() {
            let open = !f.prefs.offline_folded;
            let s = if off.is_empty() { "Waiting".into() } else { format!("Offline ({})", off.len()) };
            if heading(ui, m, &s, Some(open)) {
                asks.push(Ask::Offline);
            }
            if open {
                for x in &off {
                    asks.extend(offline(ui, m, f, x));
                }
                for n in &l.sent {
                    let (r, resp) = row(ui, m, 23.0);
                    let c = m.theme.color("muted");
                    ui.painter().text(pos2(r.min.x + 20.0, r.center().y), Align2::LEFT_CENTER, n, name_font(m), c);
                    right(ui, m, r, "request sent");
                    if resp.pad_click(FriendsPanel) {
                        asks.push(Ask::Sent(n.clone(), at(ui, r)));
                    }
                }
            }
        }
    });
    asks
}

/// What was clicked, then the pop-up.
fn after(m: &Modern, ctx: &Context, w: &mut World, asks: Vec<Ask>) {
    let was = w.tl_friends.menu.is_some();
    for a in asks {
        w.sounds.push(crate::audio::Ui::Select as u32);
        match a {
            Ask::Friend(n, at) => friends::friend_menu(w, &n, at),
            Ask::Accept(n) => w.tl_friends.send(format!("accept {n}")),
            Ask::Decline(n, at) => friends::decline_menu(w, &n, at),
            Ask::Sent(n, at) => friends::sent_menu(w, &n, at),
            Ask::Add(at) => friends::add_menu(w, at),
            Ask::Options(at) => friends::options_menu(w, at),
            Ask::Fold => {
                w.tl_friends.prefs.folded = !w.tl_friends.prefs.folded;
                w.tl_friends.save();
            }
            Ask::Offline => {
                w.tl_friends.prefs.offline_folded = !w.tl_friends.prefs.offline_folded;
                w.tl_friends.save();
            }
            Ask::Submit => friends::submit(w),
            Ask::Cancel => (w.tl_friends.entry, w.tl_friends.typing) = (None, false),
        }
    }
    // A menu opened this frame shows from the next, so the click that opened it can't close it.
    let Some(menu) = w.tl_friends.menu.clone().filter(|_| was) else { return };
    let rows: Vec<(&str, bool)> = menu.rows.iter().map(|r| (r.0.as_str(), true)).collect();
    let (picked, gone) = super::ctxmenu::popup_input(ctx, m, menu.at, menu.title.as_deref(), &rows, super::super::padnav::popup_key(ctx));
    if gone {
        w.tl_friends.menu = None;
    }
    if let Some((_, what)) = picked.and_then(|k| menu.rows.into_iter().nth(k)) {
        w.sounds.push(crate::audio::Ui::Select as u32);
        friends::run(w, what, menu.at);
    }
}

fn shown(w: &mut World) -> bool {
    let show = w.tl_friends.prefs.open && !w.name.is_empty();
    if !show {
        (w.tl_friends.typing, w.tl_friends.menu) = (false, None);
    }
    show
}

/// Modern and Timeless: one of the panels.
pub fn draw(p: &mut Panels, w: &mut World) {
    if !shown(w) {
        return;
    }
    let (m, ctx) = (p.m, p.ctx);
    let mut f = std::mem::take(&mut w.tl_friends);
    f.typing = false;
    let mut asks = Vec::new();
    let title = Title { icon: None, text: "Friends", note: None, name: false };
    // Timeless XI: its close X closes it, as /friends does.
    p.panel_closable("tl_friends", Some(title), W + 30.0, |ui| asks = body(ui, m, w, &mut f));
    w.tl_friends = f;
    if m.take_closed("tl_friends") {
        friends::close(w);
        return;
    }
    after(m, ctx, w, asks);
}

impl Modern {
    /// Classic: a window of its own.
    pub fn tl_friends_classic(&self, ctx: &Context, w: &mut World) {
        if !shown(w) {
            w.ctx_menu_open = false;
            return;
        }
        let mut f = std::mem::take(&mut w.tl_friends);
        f.typing = false;
        let mut asks = Vec::new();
        egui::Area::new(Id::unique("tl friends"))
            .order(Order::Middle)
            .movable(true)
            .default_pos(pos2(ctx.content_rect().right() - W - 60.0, ctx.content_rect().top() + 160.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(22, 26, 38, 235))
                    .stroke(Stroke::new(1.0, self.theme.color("bronze")))
                    .corner_radius(6)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_width(W);
                        asks = body(ui, self, w, &mut f);
                    });
            });
        w.tl_friends = f;
        after(self, ctx, w, asks);
        w.ctx_menu_open = w.tl_friends.menu.is_some();
    }
}
