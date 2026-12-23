//! Glass framing for the floating guide and input-blocking dialogs.
//! The renderer is passed explicitly so the Timeless palette never changes a Classic/Modern context.
use super::{CLOSE_ROOM, CLOSE_W, Modern, Title, borders, close_x, title_row, title_rule};
use egui::{Color32, Frame, Margin, Ui, vec2};

pub(crate) type Skin<'a> = Option<&'a Modern>;

pub(crate) fn active(m: Skin<'_>, enabled: bool) -> Skin<'_> {
    m.filter(|m| enabled && m.theme.timeless())
}

/// Auto-place until the first drag. Keep the title at the same top-left as content changes.
/// A title-only grip lets scrolling, text selection and the close X own their input.
pub(crate) fn floating(
    ctx: &egui::Context,
    id: egui::Id,
    default: egui::Align2,
    shift: f32,
    saved: Option<egui::Vec2>,
) -> egui::Area {
    let area = egui::Area::new(id).order(egui::Order::Foreground).movable(false).constrain(true);
    let screen = ctx.content_rect();
    let dragging = ctx.data(|d| d.get_temp::<egui::Vec2>(id.with("drag_position")));
    if let Some(pos) = dragging.or(saved) {
        area.current_pos(screen.min + pos * screen.size())
    } else {
        area.anchor(default, [shift, 0.])
    }
}

pub(crate) fn dialog(ctx: &egui::Context, id: egui::Id) -> egui::Modal {
    let area =
        floating(ctx, id, egui::Align2::CENTER_CENTER, 0., None).kind(egui::UiKind::Modal).sense(egui::Sense::hover());
    egui::Modal::new(id).area(area).frame(Frame::NONE)
}

pub(crate) fn grip(ui: &mut Ui, margin: f32, title: bool) {
    let id = ui.layer_id().id;
    let origin = ui.cursor().left_top() - vec2(margin, margin);
    let width = ui.available_width() + 2. * margin;
    let rect = egui::Rect::from_min_size(origin, vec2((width - 42.).max(1.), margin + if title { 26. } else { 0. }));
    let r = ui.interact(rect, id.with("title_move"), egui::Sense::drag()).on_hover_cursor(egui::CursorIcon::Grab);
    let screen = ui.ctx().content_rect();
    if r.dragged_by(egui::PointerButton::Primary) && screen.is_positive() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let delta = r.total_drag_delta().unwrap_or_default();
        let start = ui.ctx().data_mut(|d| *d.get_temp_mut_or(id.with("drag_start"), origin));
        let size = egui::AreaState::load(ui.ctx(), id).map_or(rect.size(), |s| s.rect().size());
        let p = (start + delta - screen.min).clamp(egui::Vec2::ZERO, (screen.size() - size).max(egui::Vec2::ZERO));
        ui.ctx().data_mut(|d| d.insert_temp(id.with("drag_position"), p / screen.size()));
        ui.ctx().request_repaint();
    } else {
        ui.ctx().data_mut(|d| d.remove::<egui::Pos2>(id.with("drag_start")));
    }
}

pub(crate) fn panel(ui: &mut Ui, skin: Skin<'_>, fallback: Frame, margin: i8, body: impl FnOnce(&mut Ui)) {
    let Some(m) = skin else {
        fallback.show(ui, body);
        return;
    };
    let bg = ui.painter().add(egui::Shape::Noop);
    let rect = Frame::NONE
        .inner_margin(margin)
        .show(ui, |ui| {
            let v = ui.visuals_mut();
            v.override_text_color = Some(m.theme.color("text"));
            v.widgets.noninteractive.bg_stroke.color = m.theme.color("bronze");
            v.widgets.inactive.weak_bg_fill = m.theme.color("charcoal");
            v.widgets.inactive.bg_stroke = egui::Stroke::new(1., m.theme.color("bronze"));
            v.widgets.hovered.weak_bg_fill = m.theme.color("focus").gamma_multiply(0.24);
            v.widgets.active.weak_bg_fill = m.theme.color("focus").gamma_multiply(0.30);
            v.selection.bg_fill = m.theme.color("focus").gamma_multiply(0.32);
            for widget in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open]
            {
                widget.corner_radius = egui::CornerRadius::same(2);
            }
            body(ui);
        })
        .response
        .rect;
    ui.painter().set(bg, borders::window(m, "window_normal", rect));
}

pub(crate) fn header(ui: &mut Ui, m: &Modern, id: &str, text: &str, close: bool) -> bool {
    let at = ui.cursor().left_top() + vec2(ui.available_width() - 8., 14.);
    super::BACK_ROOM.set(close);
    CLOSE_ROOM.set(if close { CLOSE_W } else { 0. });
    title_row(ui, m, &Title { icon: None, text, note: None, name: false });
    title_rule(ui, m, Margin::same(12));
    if !close {return false;}
    let back=super::back_arrow(ui,m,egui::pos2(ui.min_rect().left()+12.,at.y),id,false);
    if back {*m.back_target.borrow_mut()=Some(id.to_owned());}
    close_x(ui,m,at,id,false) || back
}

pub(crate) fn symbol(ui: &Ui, m: &Modern, key: &str, rect: egui::Rect) {
    if let Some(sprite) = m.art.sprite(key) {
        ui.painter().with_clip_rect(rect).add(super::paint::image(
            &sprite,
            rect.left_center() + vec2(4., -10.),
            20.,
            if ui.is_enabled() { Color32::WHITE } else { Color32::from_gray(115) },
        ));
    }
}

pub(crate) fn topic(ui: &mut Ui, m: &Modern, title: &str, on: bool) -> egui::Response {
    super::rows::menu_row(ui, m, "icons/help", title, on, false, false, false, false)
}

pub(crate) fn goal(w: &super::super::World) -> Option<String> {
    super::tlguide::tracked(w).map(|s| super::tlguide::objective(w, s)).filter(|s| !s.is_empty())
}
pub(crate) fn pin_available(w: &super::super::World) -> bool {
    super::tlguide::pin(w).is_some()
}
