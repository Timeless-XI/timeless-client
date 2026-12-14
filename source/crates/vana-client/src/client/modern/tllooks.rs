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

/// Quick picks under each colour. 2026-12-08 (owner): natural browns, black, reds and blondes, one white and one moderate blue.
const HAIR: [[u8; 3]; 12] = [
    [22, 20, 22],
    [50, 36, 28],
    [74, 48, 32],
    [106, 68, 42],
    [142, 98, 62],
    [196, 180, 148],
    [118, 46, 30],
    [168, 84, 46],
    [204, 142, 96],
    [216, 178, 112],
    [234, 232, 226],
    [72, 96, 150],
];
/// 2026-12-08 (owner): natural, darker shades - browns, hazel, greens, blues, grey.
const EYES: [[u8; 3]; 12] = [
    [58, 38, 26],
    [92, 60, 36],
    [124, 86, 48],
    [112, 100, 58],
    [140, 100, 44],
    [88, 98, 56],
    [48, 80, 56],
    [70, 110, 72],
    [72, 104, 110],
    [44, 64, 100],
    [70, 100, 140],
    [104, 112, 120],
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
                // Owner 2026-12-09: the race's original (retail) face instead of the HD one, no custom colours.
                ui.checkbox(&mut s.retail, RichText::new("Retail face (original, no HD)").color(text())).on_hover_text(
                    "Your race's original face from the game files. Custom colors are off while it's on.",
                );
                ui.add_enabled_ui(!s.retail, |ui| {
                    ui.checkbox(&mut s.on, RichText::new("Use my custom look").color(text()))
                });
                let face = w.looks.face;
                let shown = w.looks.shown;
                match shown {
                    Some((r, f)) if fits => {
                        ui.label(
                            RichText::new(format!("{} face {}", race_name(r), face_label(r, f))).small().color(muted()),
                        );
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
                    egui::CollapsingHeader::new(
                        RichText::new("Test any race (only on your screen)").strong().color(gold()),
                    )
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
                    let has = shown
                        .map_or(looks::Has { iris: true, lips: true, nose: true, marks: true, race: 7 }, |(r, f)| {
                            looks::layers_of(r, f)
                        });
                    ui.add_enabled_ui(s.on && !s.retail, |ui| body(ui, &mut s, has));
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Reset to this face").on_hover_text("The face's own colors (and markings)").clicked() {
                        s = shown.or(face).and_then(|(r, f)| looks::seed_any(r, f, &s)).unwrap_or(Settings {
                            on: s.on,
                            try_on: s.try_on,
                            retail: s.retail,
                            ..Settings::default()
                        });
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

fn body(ui: &mut egui::Ui, s: &mut Settings, has: looks::Has) {
    heading(ui, "Hair");
    rgb(ui, &mut s.hair, &HAIR);
    if crate::client::timeless::looks::TWO_TONE {
        ui.checkbox(&mut s.two_tone, RichText::new("Two-tone (color toward the ends)").color(text()));
    }
    if s.two_tone && crate::client::timeless::looks::TWO_TONE {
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
        ui.label(RichText::new("Left / Right = your character's own left or right side.").small().color(muted()));
        s.mark_colours.resize(MARKS.len(), None);
        let names = looks::mark_names(has.race);
        for (title, list) in looks::mark_groups(has.race) {
            ui.label(RichText::new(title).strong().color(muted()));
            egui::Grid::new(("tl looks marks", title)).num_columns(3).spacing(vec2(10.0, 4.0)).show(ui, |ui| {
                for k in list {
                    let Some(name) = names.get(k) else { continue };
                    ui.label(RichText::new(*name).color(text()));
                    ui.horizontal(|ui| {
                        let v = &mut s.marks[k];
                        if SIDED[k] {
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
                    // Its own colour (owner 2026-12-06), else the markings' colour.
                    if s.marks[k] != 0 {
                        let mut own = s.mark_colours[k].is_some();
                        if ui.checkbox(&mut own, RichText::new("Own color").small().color(muted())).changed() {
                            s.mark_colours[k] = own.then_some(s.mark_colour);
                        }
                    } else {
                        ui.label("");
                    }
                    ui.end_row();
                }
            });
        }
        let ink = |k: usize| looks::mark_kind(has.race, k) == Some(looks::Kind::Ink);
        if (0..MARKS.len()).any(|k| s.marks[k] != 0 && ink(k)) {
            ui.label(RichText::new("Color (all)").color(muted()));
            rgb(ui, &mut s.mark_colour, &MARK);
            for k in 0..MARKS.len() {
                if s.marks.get(k).copied().unwrap_or(0) != 0
                    && ink(k)
                    && let Some(mut c) = s.mark_colours[k]
                {
                    ui.label(RichText::new(format!("Color: {}", names.get(k).copied().unwrap_or(""))).color(muted()));
                    rgb(ui, &mut c, &MARK);
                    s.mark_colours[k] = Some(c);
                }
            }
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
    heading(ui, "Skin");
    ui.horizontal(|ui| {
        ui.label(RichText::new("Blush").color(muted()));
        ui.add(egui::Slider::new(&mut s.blush, 0.0..=1.0).show_value(false));
    });
    // The races' natural details (owner 2026-12-06): freckles, moles, scars, shading; sides and an intensity each.
    if has.marks {
        s.mark_levels.resize(MARKS.len(), None);
        let names = looks::mark_names(has.race);
        for (title, list) in looks::skin_groups(has.race) {
            ui.label(RichText::new(title).strong().color(muted()));
            egui::Grid::new(("tl looks skin", title)).num_columns(3).spacing(vec2(10.0, 4.0)).show(ui, |ui| {
                for k in list {
                    let Some(name) = names.get(k) else { continue };
                    ui.label(RichText::new(*name).color(text()));
                    ui.horizontal(|ui| {
                        for (val, label) in [(0, "Off"), (LEFT, "Left"), (BOTH, "Both"), (RIGHT, "Right")] {
                            ui.selectable_value(&mut s.marks[k], val, label);
                        }
                    });
                    if s.marks[k] != 0 {
                        let mut lv = s.mark_levels[k].unwrap_or(1.0);
                        if ui.add(egui::Slider::new(&mut lv, 0.25..=3.0).show_value(false)).changed() {
                            s.mark_levels[k] = Some(lv);
                        }
                    } else {
                        ui.label("");
                    }
                    ui.end_row();
                }
            });
        }
    }
    // Nose colour removed (owner 2026-11-23: noses stay the standard / original look on every race).
    if false && has.nose {
        heading(ui, "Nose");
        ui.horizontal(|ui| {
            ui.label(RichText::new("Gray").color(muted()));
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
    let mut soft = w.looks.soft_skin;
    if ui.checkbox(&mut soft, RichText::new("Soft skin lighting").color(text())).changed() {
        looks::set_soft_skin(&mut w.looks, soft);
    }
    ui.label(
        RichText::new("Skin shaded softer and warmer, so faces look less like plastic. Hair keeps its own shading. Every character on your screen, saved for this PC.")
            .small()
            .color(muted()),
    );
    let any = on || soft;
    let hold = ui.add_enabled(any, egui::Button::new(RichText::new("Hold to see retail lighting").color(text())));
    w.looks.hold_retail = any && hold.is_pointer_button_down_on();
    if w.looks.hold_retail {
        ui.label(RichText::new("Retail lighting (release to compare)").small().color(gold()));
    }
    ui.add_space(6.0);
    ui.checkbox(&mut w.looks.debug_pieces, RichText::new("Debug: color character pieces").color(text()));
    if w.looks.debug_pieces {
        ui.label(
            RichText::new("Each texture in its own flat color; striped = the back of a surface; black = nothing drawn there. Your character's textures:")
                .small()
                .color(muted()),
        );
        const PAL: [[u8; 3]; 8] = [
            [242, 64, 64],
            [64, 217, 77],
            [77, 115, 255],
            [255, 217, 51],
            [230, 77, 242],
            [51, 230, 242],
            [255, 140, 38],
            [217, 217, 217],
        ];
        let list = w
            .actors
            .get(&w.my_id)
            .and_then(|a| a.character.as_ref())
            .map(|c| crate::render::piece_textures(c))
            .unwrap_or_default();
        for (k, (tex, part)) in list.iter().enumerate() {
            let c = PAL[k % 8];
            let f = if k >= 8 { 0.55 } else { 1.0 };
            let col = Color32::from_rgb((c[0] as f32 * f) as u8, (c[1] as f32 * f) as u8, (c[2] as f32 * f) as u8);
            ui.horizontal(|ui| {
                ui.label(RichText::new("■").color(col));
                ui.label(
                    RichText::new(format!("{}  ({})", tex.trim_end_matches(['\0', ' ']), part)).small().color(text()),
                );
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
