//! Timeless XI: the Appearance window (`/look`) for custom looks (timeless/looks.rs): RGB sliders for one- or
//! two-tone hair, eye colour, face markings, lip tint, and a grey-to-black nose slider. Every interface.

use super::super::World;
use super::super::timeless::looks::{self, BOTH, LEFT, MARKS, RIGHT, SIDED, Settings};
use egui::{Color32, Context, CornerRadius, Id, RichText, Stroke, vec2};

fn gold() -> Color32 {
    Color32::from_rgb(214, 225, 240)
}
fn text() -> Color32 {
    Color32::from_rgb(230, 236, 245)
}
fn muted() -> Color32 {
    Color32::from_rgb(152, 163, 184)
}

/// Quick picks under each colour.
const HAIR: [[u8; 3]; 10] = [
    [232, 226, 216],
    [24, 22, 26],
    [86, 52, 30],
    [150, 92, 48],
    [222, 186, 120],
    [168, 44, 36],
    [226, 120, 60],
    [60, 84, 150],
    [70, 150, 120],
    [170, 110, 190],
];
const EYES: [[u8; 3]; 8] = [
    [111, 143, 168],
    [74, 138, 208],
    [64, 176, 112],
    [216, 160, 56],
    [176, 92, 40],
    [190, 60, 60],
    [150, 100, 200],
    [200, 200, 210],
];
const LIPS: [[u8; 3]; 6] = [[154, 106, 90], [192, 112, 104], [168, 58, 58], [120, 70, 100], [96, 64, 52], [70, 50, 60]];
const MARK: [[u8; 3]; 6] = [[90, 52, 32], [30, 20, 18], [232, 232, 240], [150, 40, 36], [40, 60, 120], [200, 150, 60]];

fn c32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn heading(ui: &mut egui::Ui, t: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(t).strong().color(gold()));
}

/// A colour as three 0..255 sliders beside a swatch, with quick picks under them.
fn rgb(ui: &mut egui::Ui, c: &mut [u8; 3], picks: &[[u8; 3]]) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(40.0, 58.0), egui::Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::same(4), c32(*c));
        ui.painter().rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, muted()), egui::StrokeKind::Inside);
        ui.vertical(|ui| {
            for (k, name) in ["R", "G", "B"].iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(*name).color(muted()).monospace());
                    ui.add(egui::Slider::new(&mut c[k], 0..=255).trailing_fill(true));
                });
            }
        });
    });
    ui.horizontal_wrapped(|ui| {
        ui.add_space(46.0);
        for p in picks {
            let (r, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::click());
            ui.painter().rect_filled(r, CornerRadius::same(3), c32(*p));
            let edge = if p == c { gold() } else { Color32::from_gray(60) };
            ui.painter().rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, edge), egui::StrokeKind::Inside);
            if resp.clicked() {
                *c = *p;
            }
        }
    });
}

impl super::Modern {
    pub fn tl_looks(&self, ctx: &Context, w: &mut World) {
        if !w.looks.open {
            return;
        }
        let mut s = w.looks.settings.clone();
        let mut before = s.clone();
        let mut preview: Option<Option<(u8, u16)>> = None;
        let fits = w.looks.fits;
        let mut open = true;
        egui::Window::new(RichText::new("Appearance").color(gold()))
            .id(Id::unique("tl looks"))
            .open(&mut open)
            .default_size(vec2(360.0, 620.0))
            .resizable(true)
            .collapsible(false)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(17, 20, 29, 238))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(92, 107, 133)))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                ui.checkbox(&mut s.on, RichText::new("Use my custom look").color(text()));
                // Timeless XI (dev): the Timekeeper test style, only while on the local test server.
                if w.looks.dev_local {
                    timekeeper_ui(ui, &mut s);
                } else {
                    ui.label(
                        RichText::new(format!(
                            "Timekeeper style (dev test): only on a local test server; connected to {}.",
                            if w.looks.dev_server.is_empty() { "(none)" } else { w.looks.dev_server.as_str() }
                        ))
                        .small()
                        .color(muted()),
                    );
                }
                let face = w.looks.face;
                let shown = w.looks.shown;
                match shown {
                    Some((r, f)) if fits => {
                        ui.label(RichText::new(format!("{} face {}", race_name(r), face_label(r, f))).small().color(muted()));
                    }
                    Some((7, _)) => {
                        ui.label(
                            RichText::new("This face has no custom look yet. Try one on face 6A (only you see it):")
                                .color(muted()),
                        );
                        ui.checkbox(&mut s.try_on, RichText::new("Try on face 6A").color(text()));
                    }
                    _ => {
                        ui.label(RichText::new("Waiting for the model...").small().color(muted()));
                    }
                }
                ui.label(RichText::new("Only you can see your custom look for now.").small().color(muted()));
                ui.separator();
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    egui::CollapsingHeader::new(RichText::new("Test any race (only on your screen)").strong().color(gold()))
                        .id_salt("tl looks race")
                        .default_open(false)
                        .show(ui, |ui| preview_ui(ui, w, &mut preview));
                    egui::CollapsingHeader::new(RichText::new("Free camera").strong().color(gold()))
                        .id_salt("tl looks cam")
                        .default_open(false)
                        .show(ui, |ui| camera_ui(ui, w));
                    egui::CollapsingHeader::new(RichText::new("Lighting").strong().color(gold()))
                        .id_salt("tl looks light")
                        .default_open(false)
                        .show(ui, |ui| light_ui(ui, w));
                    ui.separator();
                    let has = shown.map_or(looks::Has { iris: true, lips: true, nose: true, marks: true, race: 7 }, |(r, f)| looks::layers_of(r, f));
                    ui.add_enabled_ui(s.on, |ui| body(ui, &mut s, has));
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Reset to this face").on_hover_text("The face's own colours (and markings)").clicked() {
                        let tk = s.timekeeper;
                        s = shown.or(face).and_then(|(r, f)| looks::seed_any(r, f, &s)).unwrap_or(Settings {
                            on: s.on,
                            try_on: s.try_on,
                            ..Settings::default()
                        });
                        s.timekeeper = tk;
                    }
                });
            });
        if let Some(p) = preview {
            looks::set_preview(&mut w.looks, p);
            s = w.looks.settings.clone();
            before = s.clone();
        }
        if !open {
            w.looks.open = false;
        }
        if s != before {
            w.looks.settings = s;
            w.looks.changed(&before);
        }
    }
}

/// Timeless XI (dev): the Timekeeper toggle (claude/new_race.md: a stylized option over every race, not a race).
fn timekeeper_ui(ui: &mut egui::Ui, s: &mut Settings) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(40, 58, 86, 120))
        .stroke(Stroke::new(1.0, Color32::from_rgb(143, 178, 230)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            let was = s.timekeeper;
            ui.checkbox(&mut s.timekeeper, RichText::new("Timekeeper style (dev test)").strong().color(Color32::from_rgb(190, 222, 255)))
                .on_hover_text(
                    "Ash & crystal over this race and face: ash skin, hair ends glowing toward deeper roots, glowing \
                     irises and your own markings, edge light, glowing hands, feet and shins, a floor glow and a \
                     walking trail. A filter over any gear: nothing about the gear changes.",
                );
            if s.timekeeper && !was {
                s.on = true;
            }
            ui.label(
                RichText::new("Local test server only; nobody else sees it. Works with Test any race below. /look tk toggles it.")
                    .small()
                    .color(muted()),
            );
        });
}

fn body(ui: &mut egui::Ui, s: &mut Settings, has: looks::Has) {
    heading(ui, "Hair");
    rgb(ui, &mut s.hair, &HAIR);
    ui.checkbox(&mut s.two_tone, RichText::new("Two-tone (colour toward the ends)").color(text()));
    if s.two_tone {
        ui.label(RichText::new("Ends").color(muted()));
        rgb(ui, &mut s.tip, &HAIR);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Starts").color(muted()));
            ui.add(egui::Slider::new(&mut s.tip_start, 0.15..=0.95).show_value(false));
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Blend ").color(muted()));
            ui.add(egui::Slider::new(&mut s.tip_blend, 0.02..=0.45).show_value(false));
        });
    }
    if has.iris {
        heading(ui, "Eyes");
        rgb(ui, &mut s.eyes, &EYES);
    }
    s.marks.resize(MARKS.len(), 0);
    if has.marks {
    heading(ui, "Face markings");
    if has.race == 7 {
        ui.label(RichText::new("Left / Right = under your character's own left or right eye.").small().color(muted()));
    }
    egui::Grid::new("tl looks marks").num_columns(2).spacing(vec2(10.0, 4.0)).show(ui, |ui| {
        let mithra = has.race == 7;
        for (k, name) in looks::mark_names(has.race).iter().enumerate() {
            ui.label(RichText::new(*name).color(text()));
            ui.horizontal(|ui| {
                let v = &mut s.marks[k];
                if mithra && SIDED[k] {
                    for (val, label) in [(0, "Off"), (LEFT, "Left"), (BOTH, "Both"), (RIGHT, "Right")] {
                        ui.selectable_value(v, val, label);
                    }
                } else {
                    if *v != 0 {
                        *v = BOTH;
                    }
                    ui.selectable_value(v, 0, "Off");
                    ui.selectable_value(v, BOTH, "On");
                }
            });
            ui.end_row();
        }
    });
    if s.marks.iter().any(|m| *m != 0) {
        rgb(ui, &mut s.mark_colour, &MARK);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Strength").color(muted()));
            ui.add(egui::Slider::new(&mut s.mark_strength, 0.2..=1.0).show_value(false));
        });
    }
    }
    if has.lips {
        heading(ui, "Lips");
        rgb(ui, &mut s.lips, &LIPS);
    }
    heading(ui, "Cheek Blush");
    ui.horizontal(|ui| {
        ui.label(RichText::new("None").color(muted()));
        ui.add(egui::Slider::new(&mut s.blush, 0.0..=1.0).show_value(false));
        ui.label(RichText::new("Flushed").color(muted()));
    });
    // Nose colour removed (owner 2026-11-23: noses stay the standard / original look on every race).
    if false && has.nose {
        heading(ui, "Nose");
        ui.horizontal(|ui| {
            ui.label(RichText::new("Grey").color(muted()));
            ui.add(egui::Slider::new(&mut s.nose, 0.0..=1.0).show_value(false));
            ui.label(RichText::new("Black").color(muted()));
        });
    }
}

fn race_name(r: u8) -> &'static str {
    looks::RACES.iter().find(|x| x.0 == r).map_or("?", |x| x.1)
}

/// 1A..8B; Mithra's Timeless colours 16-24 as 1C..8C and 2D.
fn face_label(r: u8, f: u16) -> String {
    if r == 7 && f >= 16 {
        const C: [&str; 9] = ["1C", "2C", "2D", "3C", "4C", "5C", "6C", "7C", "8C"];
        return C.get(f as usize - 16).unwrap_or(&"?").to_string();
    }
    format!("style {}", f / 2 + 1)
}

/// Race and face to show our model as (this client only).
fn preview_ui(ui: &mut egui::Ui, w: &World, out: &mut Option<Option<(u8, u16)>>) {
    let cur = w.looks.preview;
    let own = w.looks.face;
    ui.label(
        RichText::new("Show your character as any race and face to try looks. Only your screen changes; the server and other players still see your real character.")
            .small()
            .color(muted()),
    );
    ui.horizontal_wrapped(|ui| {
        if ui.selectable_label(cur.is_none(), "My own").clicked() {
            *out = Some(None);
        }
        for (r, name) in looks::RACES {
            let on = cur.is_some_and(|(cr, _)| cr == r);
            if ui.selectable_label(on, name).clicked() && !on {
                let f = cur.map_or(own.map_or(0, |o| o.1), |c| c.1);
                let f = if looks::supported(r, f) { f } else { 0 };
                *out = Some(Some((r, f)));
            }
        }
    });
    if let Some((r, f)) = cur {
        ui.add_space(4.0);
        ui.label(RichText::new(format!("{} styles", race_name(r))).color(muted()));
        // One model per style: the A face of each (the custom look covers the colours).
        egui::Grid::new("tl looks faces").spacing(vec2(4.0, 4.0)).show(ui, |ui| {
            for st in 0..8u16 {
                let k = st * 2;
                if ui.selectable_label(f / 2 == st && f < 16, format!("Style {}", st + 1)).clicked() && f != k {
                    *out = Some(Some((r, k)));
                }
                if st == 3 {
                    ui.end_row();
                }
            }
        });
    }
}

/// "Light both sides" and its compare button (hold: the retail lighting while held).
fn light_ui(ui: &mut egui::Ui, w: &mut World) {
    let mut on = w.looks.light_both_sides;
    if ui.checkbox(&mut on, RichText::new("Soft fill light on characters").color(text())).changed() {
        looks::set_light_both_sides(&mut w.looks, on);
    }
    ui.label(
        RichText::new("A soft fill light from the camera, and the inside of hair, manes and capes lit like the outside, so nothing you can see goes black. Every character on your screen, saved for this PC.")
            .small()
            .color(muted()),
    );
    let hold = ui.add_enabled(on, egui::Button::new(RichText::new("Hold to see retail lighting").color(text())));
    w.looks.hold_retail = on && hold.is_pointer_button_down_on();
    if w.looks.hold_retail {
        ui.label(RichText::new("Retail lighting (release to compare)").small().color(gold()));
    }
    ui.add_space(6.0);
    ui.checkbox(&mut w.looks.debug_pieces, RichText::new("Debug: colour character pieces").color(text()));
    if w.looks.debug_pieces {
        ui.label(
            RichText::new("Each texture in its own flat colour; striped = the back of a surface; black = nothing drawn there. Your character's textures:")
                .small()
                .color(muted()),
        );
        const PAL: [[u8; 3]; 8] =
            [[242, 64, 64], [64, 217, 77], [77, 115, 255], [255, 217, 51], [230, 77, 242], [51, 230, 242], [255, 140, 38], [217, 217, 217]];
        let list = w.actors.get(&w.my_id).and_then(|a| a.character.as_ref()).map(|c| crate::render::piece_textures(c)).unwrap_or_default();
        for (k, (tex, part)) in list.iter().enumerate() {
            let c = PAL[k % 8];
            let f = if k >= 8 { 0.55 } else { 1.0 };
            let col = Color32::from_rgb((c[0] as f32 * f) as u8, (c[1] as f32 * f) as u8, (c[2] as f32 * f) as u8);
            ui.horizontal(|ui| {
                ui.label(RichText::new("■").color(col));
                ui.label(RichText::new(format!("{}  ({})", tex.trim_end_matches(['\0', ' ']), part)).small().color(text()));
            });
        }
    }
}

/// The free camera's switch and sliders.
fn camera_ui(ui: &mut egui::Ui, w: &mut World) {
    let c = &mut w.looks.cam;
    ui.checkbox(&mut c.on, RichText::new("Free camera around my character").color(text()));
    ui.label(
        RichText::new("Drag to turn around and tilt, the wheel zooms, middle-drag moves up and down. Your character can still walk.")
            .small()
            .color(muted()),
    );
    ui.add_enabled_ui(c.on, |ui| {
        egui::Grid::new("tl looks cam grid").num_columns(2).spacing(vec2(8.0, 4.0)).show(ui, |ui| {
            ui.label(RichText::new("Around").color(muted()));
            ui.add(egui::Slider::new(&mut c.yaw, -std::f32::consts::PI..=std::f32::consts::PI).show_value(false));
            ui.end_row();
            ui.label(RichText::new("Tilt").color(muted()));
            ui.add(egui::Slider::new(&mut c.pitch, -1.3..=1.4).show_value(false));
            ui.end_row();
            ui.label(RichText::new("Distance").color(muted()));
            ui.add(egui::Slider::new(&mut c.dist, 0.15..=12.0).logarithmic(true).show_value(false));
            ui.end_row();
            ui.label(RichText::new("Height").color(muted()));
            ui.add(egui::Slider::new(&mut c.height, 0.0..=1.2).show_value(false));
            ui.end_row();
        });
        // Keep the slider's yaw within one turn.
        c.yaw = (c.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        ui.horizontal(|ui| {
            ui.checkbox(&mut c.spin, RichText::new("Spin").color(text()));
            if ui.button("Face").clicked() {
                c.reset_view();
            }
            if ui.button("Full body").clicked() {
                c.yaw = 0.5;
                c.pitch = 0.15;
                c.dist = 4.5;
                c.height = 0.55;
            }
            if ui.button("Back").clicked() {
                c.yaw = std::f32::consts::PI;
            }
        });
    });
}
