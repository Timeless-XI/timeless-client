//! Spatial controller focus for floating Timeless windows. Only the front
//! window receives a press. Use the previous layout, not source order.
use super::{
    World,
    gamepad::{self, bit, slot::*},
};
use egui::{Context, Id, Rect, Response};
use std::time::Instant;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Panel {
    Map,
    Modes,
    Details,
    Welcome,
    Guide,
    Almanac,
    Actions,
    Friends,
    Popup,
}
use Panel::*;

#[derive(Default, Clone)]
struct Nav {
    page: Option<(Panel, usize)>,
    controls: Vec<(Id, Rect)>,
    selected: Option<Id>,
    preferred: Option<Id>,
    press: bool,
    visible: bool,
    scroll: bool,
    held: u64,
    repeat: Option<Instant>,
}

fn id() -> Id {
    Id::unique("timeless spatial pad")
}

fn neighbor(controls: &[(Id, Rect)], from: Id, direction: u8) -> Option<Id> {
    let r = controls.iter().find(|c| c.0 == from)?.1;
    let vertical = matches!(direction, UP | DOWN);
    controls
        .iter()
        .filter_map(|&(key, other)| {
            let delta = other.center() - r.center();
            let forward = match direction {
                UP => -delta.y,
                DOWN => delta.y,
                LEFT => -delta.x,
                RIGHT => delta.x,
                _ => return None,
            };
            let (across, span, depth) = if vertical {
                (delta.x.abs(), (r.width() + other.width()) / 2., (r.height() + other.height()) / 2.)
            } else {
                (delta.y.abs(), (r.height() + other.height()) / 2., (r.width() + other.width()) / 2.)
            };
            if forward < depth - 1. || forward <= 0. || (!vertical && across >= span) {
                return None;
            }
            let gap = (across - span).max(0.);
            // Keep vertical travel in the closest row when controls share a column.
            let score = if vertical && gap == 0. { forward + (across * 0.12).min(3.) }
                        else { forward + gap * 1.5 + across * 0.12 };
            Some((key, score))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|x| x.0)
}

pub(super) trait PadClick {
    fn pad_click(&self, panel: Panel) -> bool {
        self.pad_option(panel, false)
    }
    fn pad_option(&self, panel: Panel, selected: bool) -> bool;
}
impl PadClick for Response {
    fn pad_option(&self, panel: Panel, selected: bool) -> bool {
        if !self.enabled() {
            return false;
        }
        let clicked = self.clicked();
        let (focus, scroll, press) = self.ctx.data_mut(|d| {
            let nav = d.get_temp_mut_or_default::<Nav>(id());
            if nav.page.map(|x| x.0) != Some(panel) {
                return (false, false, false);
            }
            nav.controls.push((self.id, self.rect));
            if selected {
                nav.preferred = Some(self.id);
            }
            if clicked {
                nav.selected = Some(self.id);
                nav.visible = false;
            }
            let focus = nav.visible && nav.selected == Some(self.id);
            (focus, focus && nav.scroll, focus && std::mem::take(&mut nav.press))
        });
        if focus {
            self.ctx.layer_painter(self.layer_id).with_clip_rect(self.interact_rect.expand(2.)).rect_stroke(
                self.rect,
                2.,
                egui::Stroke::new(1.8, egui::Color32::from_rgb(143, 178, 230)),
                egui::StrokeKind::Inside,
            );
            if scroll {
                self.scroll_to_me(None);
            }
        }
        self.clicked() || press
    }
}

fn front(w: &World) -> Option<(Panel, usize)> {
    if !w.timeless
        || !w.in_scene()
        || w.padx.intro != 0
        || w.typing
        || w.swkbd.is_some()
        || w.tl_bar.pad_pick.is_some()
        || w.menu.is_some()
        || w.lua.focused()
        || w.prompt.is_some()
        || w.confirm.is_some()
        || w.report.open
        || w.ko_open
        || w.config.is_some()
        || w.settings.is_some()
        || w.event.is_some()
        || w.tl_fish.play.is_some()
        || w.padcfg.open
        || w.tlmap.book.open
        || w.master.is_some()
        || w.win.is_some()
        || w.keyitems.is_some()
        || w.missions.is_some()
        || w.quests.is_some()
        || w.magic.is_some()
        || w.ability.is_some()
        || w.status.is_some()
        || w.party_cursor.is_some()
    {
        return None;
    }
    if w.uimodes_open {
        return Some((Modes, 0));
    }
    if let Some(f) = &w.tlmap.full {
        return Some((Map, usize::from(f.peek.is_some())));
    }
    if w.angler.guide.open {
        return (!w.angler.guide.typing).then_some((Almanac, w.angler.guide.tab));
    }
    if let Some(b) = w.tl_bar.book {
        if let Some(l)=&w.tl_bar.preset_book {return Some((Actions,200+usize::from(l.preview.is_some())));}
        if let Some((_,view))=&w.tl_bar.assigning {return Some((Actions,100+*view));}
        return (w.tl_bar.macro_edit.is_none() && super::timeless::hotbar::active(w)).then_some((Actions, b.book));
    }
    if w.event.is_none() && w.welcome.card.is_some() {
        return Some((Welcome, 0));
    }
    if let Some(n) = w.tour.page {
        return (!w.tour.topics).then_some((Guide, n));
    }
    if w.tl_friends.prefs.open && w.tl_friends.entry.is_none() && !super::window_over_actions(w) {
        return Some((if w.tl_friends.menu.is_some() { Popup } else { Friends }, 0));
    }
    None
}

// A foreground panel can appear between a button press and its release.
// Pass releases through so egui never leaves the caller holding Enter or Back.
pub(super) fn consume(pad: &mut gamepad::Frame) {
    let mut events = std::mem::take(&mut pad.events);
    events.retain(|e| matches!(e, egui::Event::Key { pressed: false, .. }));
    *pad = gamepad::Frame { events, ..Default::default() };
}

pub(super) fn route(w: &mut World, ctx: &Context, pad: &mut gamepad::Frame, dt: f32) -> bool {
    let details = w.timeless
        && w.tlmap.book.in_journey()
        && !w.lua.focused()
        && w.menu.is_none()
        && w.tlmap.full.is_none()
        && w.swkbd.is_none()
        && !w.typing
        && w.prompt.is_none()
        && w.confirm.is_none()
        && w.padx.intro == 0
        && !w.report.open
        && w.config.is_none();
    if !details {
        w.padx.journey_tools = false;
    }
    if details && pad.raw & bit(MENU) != 0 {
        w.padx.journey_tools = !w.padx.journey_tools;
        w.padx.consumed_until_release |= bit(MENU);
        consume(pad);
        return true;
    }
    if details && pad.raw & (bit(TAB_BACK) | bit(TAB_NEXT) | bit(super::timeless::hotbar::PAD_BACK)) != 0 {
        w.padx.journey_tools = false;
    }
    let page = if w.padx.journey_tools { Some((Details, w.tlmap.book.current_topic())) } else { front(w) };
    ctx.data_mut(|d| d.remove::<egui::Key>(id().with("friends")));
    if w.tl_bar.preset_book.is_none() && w.tl_bar.assigning.is_none() && matches!(page, Some((Guide, 1) | (Actions, _))) && pad.raw & (bit(MACRO_CTRL) | bit(MACRO_ALT)) != 0 {
        return false;
    }
    let held = pad.raw;
    let mut map = ctx.data(|d| d.get_temp::<MapInput>(id())).unwrap_or_default();
    let on_map = page.is_some_and(|p| p.0 == Map);
    if !on_map && (w.tlmap.full.is_none() || w.swkbd.is_none()) {
        map = MapInput::default();
    }
    map.pan = egui::Vec2::ZERO;
    map.zoom = 0.;
    map.place = false;
    map.center = false;
    let mut map_consumed = false;
    let now = Instant::now();
    let fresh = ctx.data_mut(|d| {
        let nav = d.get_temp_mut_or_default::<Nav>(id());
        let fresh = held & !nav.held;
        nav.held = held;
        nav.press = false;
        nav.scroll = false;
        if nav.page != page {
            nav.page = page;
            nav.selected = None;
            nav.preferred = None;
            nav.controls.clear();
            nav.visible = w.padx.used;
            nav.repeat = None;
        }
        if page.is_none() {
            return fresh;
        }
        if on_map {
            let peek = page == Some((Map, 1));
            let typing = w.tlmap.full.as_ref().is_some_and(|f| f.typing);
            let toggle = bit(MENU) | if peek { 0 } else { bit(TAB_BACK) | bit(TAB_NEXT) };
            if fresh & toggle != 0 || (map.tools && fresh & bit(CANCEL) != 0) {
                map.tools = !map.tools;
                nav.visible = map.tools;
                nav.scroll = map.tools;
                map_consumed = true;
            } else if !peek && fresh & bit(2) != 0 {
                if let Some(f) = &mut w.tlmap.full {
                    f.typing = true;
                }
                super::swkbd::rb(w);
                map_consumed = true;
            } else if typing && fresh & bit(CANCEL) != 0 {
                if let Some(f) = &mut w.tlmap.full {
                    f.typing = false;
                }
                map_consumed = true;
            } else if !map.tools && !typing {
                let axis = |pos, neg| ((held & bit(pos) != 0) as i8 - (held & bit(neg) != 0) as i8) as f32;
                let stick = |x: f32| if x.abs() > 0.2 { x } else { 0. };
                let dir = egui::vec2(axis(RIGHT, LEFT) + stick(pad.stick[0]), axis(DOWN, UP) - stick(pad.stick[1]));
                map.pan = dir * dt.clamp(0.015, 0.09) * 270.;
                map.zoom = axis(MACRO_ALT, MACRO_CTRL) * dt.clamp(0.04, 0.1) * 1.8;
                map.place = fresh & bit(CONFIRM) != 0;
                map.center = fresh & bit(super::timeless::hotbar::PAD_BACK) != 0;
                nav.visible = false;
            }
            if !map.tools || map_consumed {
                nav.controls.clear();
                nav.preferred = None;
                return fresh;
            }
        }
        let dir = held & (bit(UP) | bit(DOWN) | bit(LEFT) | bit(RIGHT));
        let repeat = dir != 0 && nav.repeat.is_some_and(|t| now >= t);
        if dir == 0 {
            nav.repeat = None
        }
        let known = nav.controls.iter().any(|c| Some(c.0) == nav.selected);
        if !known {
            nav.selected = nav.preferred.or_else(|| nav.controls.first().map(|x| x.0));
        }
        if dir & fresh != 0 || repeat {
            nav.repeat = Some(now + std::time::Duration::from_millis(if dir & fresh != 0 { 350 } else { 115 }));
            if let Some(from) = nav.selected {
                nav.selected = neighbor(&nav.controls, from, dir.trailing_zeros() as u8).or(Some(from));
            }
            nav.visible = true;
            nav.scroll = true;
        } else if fresh & bit(CONFIRM) != 0 {
            nav.press = nav.visible && known;
            nav.scroll = true;
            nav.visible = true;
        }
        nav.controls.clear();
        nav.preferred = None;
        fresh
    });
    ctx.data_mut(|d| d.insert_temp(id(), map));
    let Some((panel, _)) = page else { return false };
    let back = fresh & bit(CANCEL) != 0;
    let prev = fresh & bit(TAB_BACK) != 0;
    let next = fresh & bit(TAB_NEXT) != 0;
    let cycle = |i: usize, n: usize| if prev { (i + n - 1) % n } else { (i + 1) % n };
    let mut key = None;
    match panel {
        Details if back => w.padx.journey_tools = false,
        Modes if back => w.uimodes_open = false,
        Map if map_consumed => {}
        Map if back => {
            if let Some(f) = &mut w.tlmap.full
                && f.peek.is_some()
                && !w.tlmap.book.return_to_book
            {
                f.peek = None;
                f.centre = None;
                f.zoom = 1.2;
            } else {
                super::modern::tlmap::close_full(w);
            }
        }
        Map if prev || next => {
            if let Some(f) = &mut w.tlmap.full {
                f.page_move = if prev { -1 } else { 1 };
            }
        }
        Guide if back => key = Some(egui::Key::Escape),
        Guide if prev || next => key = Some(if prev { egui::Key::ArrowLeft } else { egui::Key::ArrowRight }),
        Welcome if back => w.welcome.dismiss(),
        Friends if back => super::timeless::friends::close(w),
        Popup if back => w.tl_friends.menu = None,
        Popup => {
            for (s, k) in [(UP, egui::Key::ArrowUp), (DOWN, egui::Key::ArrowDown), (CONFIRM, egui::Key::Enter)] {
                if fresh & bit(s) != 0 {
                    ctx.data_mut(|d| d.insert_temp(id().with("friends"), k));
                    break;
                }
            }
        }
        Almanac if back => w.angler.guide.open = false,
        Almanac if prev || next => w.angler.guide.tab = cycle(w.angler.guide.tab, super::modern::ANGLER_PAGES),
        Actions if w.tl_bar.preset_book.is_some() => {
            if back {
                w.tl_bar.back_from_presets();
            } else if (prev || next) && let Some(l)=&mut w.tl_bar.preset_book && l.preview.is_none(){
                l.preset=cycle(l.preset,super::timeless::hotbar::library::NAMES.len());
                l.confirm=None;
                w.tl_bar.note=None;
            }
        }
        Actions if back && w.tl_bar.assigning.is_some() => {
            w.tl_bar.assigning=None;
            w.tl_bar.pad_guard=None;
        }
        Actions if (prev || next) && w.tl_bar.assigning.is_some() => {
            if let Some((_,view))=&mut w.tl_bar.assigning {
                *view=cycle(*view,super::timeless::hotbar::PAD_VIEWS);
                w.tl_bar.pad_guard=None;
            }
        }
        Actions if back => w.tl_bar.book = None,
        Actions if prev || next => {
            if let Some(b) = &mut w.tl_bar.book {
                b.book = cycle(b.book, super::timeless::book::BOOKS.len())
            }
        }
        _ => {}
    }
    if panel == Map {
        w.padx.consumed_until_release |= fresh & (bit(MENU) | bit(2) | bit(super::timeless::hotbar::PAD_BACK));
    }
    w.padx.consumed_until_release |= fresh & (bit(CONFIRM) | bit(CANCEL) | bit(TAB_BACK) | bit(TAB_NEXT));
    consume(pad);
    if let Some(key) = key {
        for pressed in [true, false] {
            pad.events.push(egui::Event::Key {
                key,
                pressed,
                physical_key: None,
                repeat: false,
                modifiers: Default::default(),
            });
        }
    }
    true
}

#[derive(Default, Clone, Copy)]
pub(super) struct MapInput {
    pub tools: bool,
    pub place: bool,
    pub center: bool,
    pub zoom: f32,
    pub pan: egui::Vec2,
}

pub(super) fn map_input(ctx: &Context) -> MapInput {
    ctx.data(|d| d.get_temp::<MapInput>(id())).unwrap_or_default()
}

pub(super) fn popup_key(ctx: &Context) -> Option<egui::Key> {
    ctx.data_mut(|d| {
        let key = id().with("friends");
        let k = d.get_temp::<egui::Key>(key);
        d.remove::<egui::Key>(key);
        k
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn foreground_panel_passes_releases_without_a_second_action() {
        let mut pad = gamepad::Frame { raw: 1, pad: 1, ..Default::default() };
        for pressed in [true, false] {
            pad.events.push(egui::Event::Key {
                key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Default::default(),
            });
        }
        consume(&mut pad);
        assert_eq!(pad.raw | pad.pad, 0);
        assert!(matches!(pad.events.as_slice(), [egui::Event::Key { pressed: false, .. }]));
    }

    #[test]
    fn wide_row_does_not_skip_its_edge_button() {
        let layout=[(Id::new(1),Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(600.,24.))),
            (Id::new(2),Rect::from_min_size(egui::pos2(0.,28.),egui::vec2(40.,24.))),
            (Id::new(3),Rect::from_min_size(egui::pos2(280.,56.),egui::vec2(40.,24.)))];
        assert_eq!(neighbor(&layout, Id::new(1), DOWN),Some(Id::new(2)));
    }
    #[test]
    fn follows_rows_not_insertion_order() {
        let r = |i, x, y| (Id::new(i), Rect::from_min_size(egui::pos2(x, y), egui::vec2(50., 24.)));
        let layout = [r(0, 120., 30.), r(1, 60., 30.), r(2, 0., 30.), r(3, 60., 0.)];
        for (from, dir, to) in [(0, LEFT, 1), (1, RIGHT, 0), (3, DOWN, 1), (1, UP, 3)] {
            assert_eq!(neighbor(&layout, Id::new(from), dir), Some(Id::new(to)));
        }
        assert_eq!(neighbor(&layout, Id::new(3), RIGHT), None);
    }
}

// Fine pointer for free-form controls (colour sliders, user-installed mod
// canvases, drag targets). Feed egui only. Never synthesize a world click.
#[derive(Default)]
pub(super) struct Pointer {
    pub pos: Option<egui::Pos2>,
    held: u64,
    down: bool,
    tip: bool,
}

pub(super) fn pointer(w: &mut World, ctx: &Context, pad: &mut gamepad::Frame, dt: f32) -> bool {
    use egui::{Event, PointerButton};
    let allowed = w.timeless
        && w.in_scene()
        && !w.typing
        && w.swkbd.is_none()
        && w.padx.intro == 0
        && w.tl_bar.pad_pick.is_none()
        && !(w.padcfg.open && w.padcfg.listening.is_some())
        && w.prompt.is_none()
        && w.confirm.is_none()
        && w.event.is_none()
        && !w.ko_open
        && (super::window_over_actions(w)
            || w.uimodes_open
            || w.tl_bar.book.is_some()
            || w.angler.guide.open
            || (w.event.is_none() && w.welcome.card.is_some())
            || w.tl_friends.prefs.open);
    let p = &mut w.padx.pointer;
    p.tip = allowed;
    let held = pad.raw;
    let fresh = held & !p.held;
    p.held = held;
    let toggle = bit(14); // First-person / R3 in the retail layout
    let screen = ctx.content_rect();
    let closing = !allowed || fresh & (toggle | bit(CANCEL)) != 0;
    let pointer_event =
        |pos, button, pressed| Event::PointerButton { pos, button, pressed, modifiers: Default::default() };
    if p.pos.is_some() {
        if closing {
            p.pos = None;
            if allowed {
                w.padx.consumed_until_release |= held;
                consume(pad);
            }
            if p.down {
                pad.events.push(Event::PointerMoved(egui::pos2(-100., -100.)));
                pad.events.push(pointer_event(egui::pos2(-100., -100.), PointerButton::Primary, false));
            }
            p.down = false;
            pad.events.push(Event::PointerGone);
            return allowed;
        }
    } else if allowed && fresh & toggle != 0 {
        p.pos = Some(screen.center());
    } else {
        return false;
    }
    let Some(pos) = &mut p.pos else {
        return false;
    };
    let axis = |a, b| ((held & bit(a) != 0) as i8 - (held & bit(b) != 0) as i8) as f32;
    let stick = |n: f32| if n.abs() > 0.18 { n * n.abs() } else { 0. };
    ctx.data_mut(|d| {
        d.insert_temp(id(), MapInput::default());
        let nav = d.get_temp_mut_or_default::<Nav>(id());
        nav.press = false;
        nav.visible = false;
        nav.controls.clear();
        nav.held = held;
    });
    let velocity = egui::vec2(stick(pad.stick[0]) + stick(pad.stick[2]), -stick(pad.stick[1]) - stick(pad.stick[3]))
        * 920.
        + egui::vec2(axis(RIGHT, LEFT), axis(DOWN, UP)) * 180.;
    *pos = screen.shrink(1.).clamp(*pos + velocity * dt.clamp(0.01, 0.06));
    let used = pad.used;
    consume(pad);
    pad.used = used;
    pad.events.push(Event::PointerMoved(*pos));
    let down = held & bit(CONFIRM) != 0;
    if p.down != down {
        pad.events.push(pointer_event(*pos, PointerButton::Primary, down));
        p.down = down;
    }
    if fresh & bit(MENU) != 0 {
        for pressed in [true, false] {
            pad.events.push(pointer_event(*pos, PointerButton::Secondary, pressed));
        }
    }
    let wheel = axis(MACRO_CTRL, MACRO_ALT);
    if wheel != 0. {
        pad.events.push(Event::MouseWheel {
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., wheel * dt.clamp(0.04, 0.1) * 650.),
            modifiers: Default::default(),
        });
    }
    true
}

pub(super) fn paint_pointer(ctx: &Context, w: &World) {
    let pointer = &w.padx.pointer;
    if !pointer.tip || !w.padx.used {
        return;
    }
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::unique("controller pointer")));
    let hint = if let Some(c) = pointer.pos {
        p.circle_filled(c, 7., egui::Color32::from_black_alpha(205));
        p.circle_stroke(c, 6., egui::Stroke::new(1.5, egui::Color32::WHITE));
        p.circle_filled(c, 2., egui::Color32::from_rgb(240, 196, 110));
        "Stick · Move    D-pad · Fine    Confirm · Click or drag    Triggers · Scroll    Back · Exit pointer"
    } else if w.padx.last.is_some_and(|t| t.elapsed().as_secs() < 4) {
        if w.tlmap.book.open || w.lua.atlas_focus() {
            if w.padx.ps { "Create · Find     R3 · Pointer" } else { "View · Find     R3 · Pointer" }
        } else {
            "R3 · Pointer"
        }
    } else {
        return;
    };
    let g = p.layout_no_wrap(hint.to_string(), egui::FontId::proportional(13.), egui::Color32::WHITE);
    let r = Rect::from_center_size(ctx.content_rect().center_bottom() - egui::vec2(0., 18.), g.size());
    p.rect_filled(r.expand(5.), 2., egui::Color32::from_black_alpha(220));
    p.galley(r.min, g, egui::Color32::WHITE);
}
