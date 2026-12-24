//! Labeled controls for the same tools as the hourglass menu (timeless-menu/lib/menu.lua).
use egui::{Color32, Response, Stroke, Ui, vec2};

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Hourglass,
    Actions,
    Almanac,
    Artisan,
    Companions,
    Journal,
    Records,
    Journey,
    Map,
}

pub(super) fn button(
    ui: &mut Ui,
    skin: super::modern::pewter::Skin<'_>,
    icon: Icon,
    label: &str,
    shortcut: &str,
    focus: Option<Color32>,
) -> Response {
    draw_button(ui,skin,icon,label,shortcut,focus,true)
}

pub(super) fn compact_button(
    ui: &mut Ui,
    skin: super::modern::pewter::Skin<'_>,
    icon: Icon,
    label: &str,
    shortcut: &str,
    focus: Option<Color32>,
) -> Response {
    draw_button(ui,skin,icon,label,shortcut,focus,false)
}

fn draw_button(
    ui: &mut Ui,
    skin: super::modern::pewter::Skin<'_>,
    icon: Icon,
    label: &str,
    shortcut: &str,
    focus: Option<Color32>,
    tiles: bool,
) -> Response {
    // Match timeless-menu/lib/menu.lua draw_tools, including its icon geometry below.
    let tile = tiles && skin.is_some() && matches!(icon, Icon::Almanac | Icon::Artisan | Icon::Companions | Icon::Journal);
    let response = if tile {
        let (rect, response) = ui.allocate_exact_size(vec2(126., 49.), egui::Sense::click());
        let fill = if response.hovered() || response.has_focus() {
            Color32::from_rgba_unmultiplied(200,152,86,170)
        } else {
            Color32::from_rgba_unmultiplied(170,128,72,120)
        };
        ui.painter().rect(rect, 5., fill, Stroke::new(1.,Color32::from_rgba_unmultiplied(228,192,119,210)), egui::StrokeKind::Inside);
        ui.painter().text(rect.center_top()+vec2(0.,36.),egui::Align2::CENTER_CENTER,label,
            egui::FontId::proportional(14.),Color32::from_rgb(232,226,212));
        response
    } else {
        let mut title = egui::text::LayoutJob::default();
        title.append(
            label,
            26.,
            egui::TextFormat {
                font_id: skin.map_or_else(
                    || egui::TextStyle::Button.resolve(ui.style()),
                    |m| egui::FontId::new(m.theme.ui, super::modern::menu_family()),
                ),
                color: ui.visuals().text_color(),
                ..Default::default()
            },
        );
        let mut button = egui::Button::new(title).min_size(vec2(0., if matches!(icon, Icon::Hourglass | Icon::Actions) { 33. } else { 25. }));
        if let Some(color) = focus {
            button = button.stroke(Stroke::new(1.4, color));
        }
        ui.add(button)
    };
    if matches!(icon, Icon::Hourglass) {
        let id = egui::Id::unique("timeless_menu_hourglass_art");
        let texture = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(id)).or_else(|| {
            let image = super::firstrun::png_image(include_bytes!("../../assets/timeless/menu-hourglass.png"))?;
            let handle = ui.ctx().load_texture("Timeless Menu", image, Default::default());
            ui.ctx().data_mut(|d| d.insert_temp(id, handle.clone()));
            Some(handle)
        });
        if let Some(handle) = texture {
            let rect = egui::Rect::from_center_size(response.rect.left_center() + vec2(15.,0.), vec2(26.,26.));
            ui.painter().image(handle.id(), rect, egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.,1.)),Color32::WHITE);
        }
    } else if let Some(m) = skin.filter(|_| !tile) {
        let key = match icon {
            Icon::Actions => "icons/abilities",
            Icon::Hourglass => unreachable!(),
            Icon::Records | Icon::Almanac | Icon::Journal => "icons/quest_log",
            Icon::Artisan => "icons/craft",
            Icon::Companions => "icons/companion",
            Icon::Journey => "icons/quest",
            Icon::Map => "icons/map",
        };
        super::modern::pewter::symbol(ui, m, key, response.rect);
    } else {
        let center = if tile { response.rect.center_top()+vec2(0.,15.) } else { egui::pos2(response.rect.left() + 15., response.rect.center().y) };
        let painter = ui.painter().with_clip_rect(response.rect);
        let ink = Stroke::new(1.6, if tile {Color32::from_rgb(228,192,119)} else {Color32::from_rgb(237,207,154)});
        let pos = |x: f32, y: f32| center + vec2(x, y);
        let path = |points: &[(f32, f32)]| {
            painter.add(egui::Shape::line(points.iter().map(|&(x, y)| pos(x, y)).collect(), ink));
        };
        match icon {
            Icon::Almanac => {
                fish_icon(&painter, center, ink);
            }
            Icon::Artisan => {
                path(&[(-4., -9.), (4., -9.)]);
                path(&[(-2., -9.), (-2., -3.), (-8., 7.), (-7., 8.), (7., 8.), (8., 7.), (2., -3.), (2., -9.)]);
                path(&[(-5., 2.), (5., 2.)]);
            }
            Icon::Companions => {
                for x in [-5., 5.] {
                    painter.circle_stroke(pos(x, -4.), 3., ink);
                    path(&[(x - 5., 7.), (x - 4., 3.), (x, 1.), (x + 4., 3.), (x + 5., 7.)]);
                }
            }
            Icon::Journal => path(&[
                (0., -5.),
                (-4., -7.),
                (-9., -7.),
                (-9., 6.),
                (-4., 6.),
                (0., 8.),
                (4., 6.),
                (9., 6.),
                (9., -7.),
                (4., -7.),
                (0., -5.),
                (0., 8.),
            ]),
            Icon::Hourglass => path(&[(-7., -8.), (7., -8.), (-7., 8.), (7., 8.), (-7., -8.)]),
            Icon::Records => {
                painter.circle_stroke(center, 9., ink);
                path(&[(-5., 0.), (-1., 4.), (5., -4.)]);
            }
            Icon::Actions | Icon::Journey | Icon::Map => path(&[(-6., 9.), (-6., -8.), (7., -5.), (-6., 0.)]),
        }
    }
    if shortcut.is_empty() { response } else { response.on_hover_text(format!("Shortcut: {shortcut}")) }
}

pub(super) fn fish_icon(painter: &egui::Painter, center: egui::Pos2, ink: Stroke) {
    let pos = |x: f32, y: f32| center + vec2(x, y);
    let points = [
        (-6., 0.),
        (-1., -5.),
        (5., -5.),
        (10., 0.),
        (5., 5.),
        (-1., 5.),
        (-6., 0.),
        (-10., -5.),
        (-10., 5.),
        (-6., 0.),
    ];
    painter.add(egui::Shape::line(points.into_iter().map(|(x, y)| pos(x, y)).collect(), ink));
    painter.circle_filled(pos(5., -1.), 1., ink.color);
}
