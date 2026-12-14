//! Timeless XI: the Vanity Mirror's windows (client/timeless/mirror.rs), in every interface.
//!
//! - The prompt when the mirror is talked to: "Change your look?" with Change Look / Cancel.
//! - Change Look: Create Character's Style and Customize steps (modern/tlcreate.rs) on our own character, framed by
//!   the camera from the mirror's side; the race stays. Save Look sends it to the server; Cancel puts it all back.
//!
//! Its words are Timeless View's: spaced serif capitals over a glinting rule, steel blue for focus, the hourglass's
//! gold.

use super::super::World;
use super::super::creator::Pointer;
use super::super::timeless::looks;
use super::super::timeless::mirror;
use super::Modern;
use super::craft::button;
use super::tlcreate::{caption, colors, diamond, toggles, words};
use super::tlselect::{glint_rule, spaced};
use egui::{Align2, Color32, Context, FontFamily, FontId, Id, Order, Rect, Sense, Stroke, pos2, vec2};

const W: f32 = 440.0;
/// The creator's own names for its Style and Customize steps (they stay in step with Create Character).
const STEPS: [&str; 2] = [super::tlcreate::STEPS[1].0, super::tlcreate::STEPS[2].0];

fn frame(m: &Modern) -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(13, 16, 24, 236))
        .stroke(Stroke::new(1.0, m.theme.color("gold").gamma_multiply(0.35)))
        .corner_radius(4)
        .inner_margin(egui::Margin::symmetric(18, 14))
}

impl Modern {
    /// The mirror's prompt and Change Look.
    pub fn tl_mirror(&self, ctx: &Context, w: &mut World) {
        if let Some(yes) = w.tl_mirror.prompt {
            self.mirror_prompt(ctx, w, yes);
        }
        if w.tl_mirror.edit.is_some() {
            self.mirror_edit(ctx, w);
        }
    }

    fn mirror_prompt(&self, ctx: &Context, w: &mut World, yes: bool) {
        let m = self;
        let screen = ctx.content_rect();
        let mut answer = None;
        egui::Area::new(Id::unique("tl mirror prompt"))
            .order(Order::Foreground)
            .fixed_pos(pos2(screen.center().x - 210.0, screen.min.y + screen.height() * 0.3))
            .show(ctx, |ui| {
                frame(m).show(ui, |ui| {
                    ui.set_width(384.0);
                    let r = ui.max_rect();
                    spaced(
                        ui,
                        pos2(r.center().x, r.min.y + 8.0),
                        Align2::CENTER_CENTER,
                        "The Vanity Mirror",
                        m.theme.small,
                        m.theme.color("muted"),
                        2.4,
                    );
                    ui.add_space(22.0);
                    words(
                        ui,
                        m,
                        "Your reflection looks back at you. Change your style, size, hair, eyes, markings and skin? \
                         Your race stays as it is.",
                        m.theme.color("text").gamma_multiply(0.9),
                    );
                    ui.add_space(6.0);
                    answer = super::tlselect::prompt(
                        ui,
                        m,
                        "Change your look?",
                        ["Change Look", "Cancel"],
                        yes,
                        m.theme.title,
                    );
                });
            });
        match answer {
            Some(a) => mirror::answer(w, a),
            None => w.tl_mirror.prompt = Some(yes),
        }
    }

    fn mirror_edit(&self, ctx: &Context, w: &mut World) {
        let m = self;
        let Some(mut e) = w.tl_mirror.edit.take() else { return };
        let screen = ctx.content_rect();
        let mut out = Pointer::default();
        let (mut cancel, mut save) = (false, false);
        let note = w.tl_mirror.note.as_ref().filter(|n| n.1.elapsed().as_secs() < 8).map(|n| n.0.clone());
        let at = pos2(screen.max.x - screen.width() * 0.022 - W, screen.min.y + screen.height() * 0.1);
        egui::Area::new(Id::unique("tl mirror edit")).order(Order::Middle).fixed_pos(at).show(ctx, |ui| {
            frame(m).show(ui, |ui| {
                ui.set_width(W - 36.0);
                header(ui, m, &mut e);
                ui.add_space(8.0);
                let busy = e.sent.is_some();
                if busy {
                    ui.disable();
                }
                match e.step {
                    0 => likeness(ui, m, &mut e),
                    _ => {
                        let face = e.face();
                        let has = looks::layers_of(e.race, looks::model_face(e.race, face));
                        let race = e.race;
                        colors(ui, m, &mut e.settings, has, e.ab as usize, || looks::start_for(race, face), &mut out);
                    }
                }
                ui.add_space(10.0);
                if let Some(n) = &note {
                    words(ui, m, n, m.theme.color("gold"));
                    ui.add_space(6.0);
                } else if busy {
                    words(ui, m, "Saving your look…", m.theme.color("muted"));
                    ui.add_space(6.0);
                }
                ui.horizontal(|ui| {
                    let back = if e.step == 0 { "Cancel" } else { STEPS[0] };
                    if button(ui, m, &format!("‹  {back}"), 150.0, false, false) {
                        if e.step == 0 {
                            cancel = true;
                        } else {
                            e.step = 0;
                        }
                    }
                    let rest = ui.available_width();
                    ui.add_space((rest - 150.0).max(0.0));
                    let next = if e.step == 0 { format!("{}  ›", STEPS[1]) } else { "Save Look".to_string() };
                    if button(ui, m, &next, 150.0, true, busy) {
                        if e.step == 0 {
                            e.step = 1;
                        } else {
                            save = true;
                        }
                    }
                });
            });
        });
        // The camera's keys, low in the middle (the drag turns it, the wheel brings it nearer).
        egui::Area::new(Id::unique("tl mirror hints"))
            .order(Order::Background)
            .fixed_pos(pos2(screen.center().x - 160.0, screen.max.y - 54.0))
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_width(320.0);
                let r = ui.max_rect();
                spaced(
                    ui,
                    pos2(r.center().x, r.min.y + 10.0),
                    Align2::CENTER_CENTER,
                    "Drag  Turn     Wheel  Zoom     Esc  Cancel",
                    m.theme.small * 0.9,
                    m.theme.color("muted"),
                    1.4,
                );
            });
        // What the Customize step asked for.
        let face = e.face();
        if out.surprise {
            let seed =
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
            let has = looks::layers_of(e.race, looks::model_face(e.race, face));
            super::tlcreate::surprise(&mut e.settings, has, seed, e.race == 7);
        }
        if out.reset_colours
            && let Some(s) = looks::start_for(e.race, face)
        {
            e.settings = looks::Settings { retail: false, ..s };
        }
        match out.retail {
            Some(Some(v)) => {
                e.settings.retail = true;
                e.settings.on = false;
                e.ab = v & 1;
            }
            Some(None) => {
                e.settings.retail = false;
                e.settings.on = true;
            }
            None => {}
        }
        if !e.settings.retail {
            e.settings.on = true;
        }
        w.tl_mirror.edit = Some(e);
        if cancel {
            mirror::cancel(w);
            return;
        }
        mirror::show(w);
        if save {
            mirror::confirm(w);
        }
    }
}

/// The title and the two steps as a path of diamonds (a step can be clicked).
fn header(ui: &mut egui::Ui, m: &Modern, e: &mut mirror::Edit) {
    let r = ui.max_rect();
    let top = ui.cursor().top();
    spaced(
        ui,
        pos2(r.center().x, top + 10.0),
        Align2::CENTER_CENTER,
        "Change Look",
        m.theme.title * 1.05,
        m.theme.color("gold"),
        3.0,
    );
    glint_rule(ui, m, r.min.x + r.width() * 0.1, r.max.x - r.width() * 0.1, top + 28.0, 0.3);
    let y = top + 50.0;
    let xs = [r.min.x + r.width() * 0.3, r.min.x + r.width() * 0.7];
    let p = ui.painter();
    p.line_segment([pos2(xs[0], y), pos2(xs[1], y)], Stroke::new(1.0, m.theme.color("gold").gamma_multiply(0.35)));
    for (k, (x, name)) in xs.iter().zip(STEPS).enumerate() {
        let here = k as u8 == e.step;
        let fill = if here { m.theme.color("focus") } else { m.theme.color("gold").gamma_multiply(0.75) };
        diamond(ui.painter(), pos2(*x, y), if here { 7.0 } else { 5.5 }, fill);
        spaced(
            ui,
            pos2(*x, y + 18.0),
            Align2::CENTER_CENTER,
            name,
            m.theme.small * 0.9,
            if here { m.theme.color("text") } else { m.theme.color("muted") },
            1.6,
        );
        let hit = Rect::from_center_size(pos2(*x, y + 8.0), vec2(110.0, 40.0));
        if ui.interact(hit, Id::unique(("tl mirror step", k)), Sense::click()).clicked() {
            e.step = k as u8;
        }
    }
    ui.allocate_exact_size(vec2(r.width(), 80.0), Sense::hover());
    words(
        ui,
        m,
        if e.step == 0 {
            "Choose a style and a size. Your race stays as it is."
        } else {
            "Make the colors your own: hair, eyes, markings, lips and skin."
        },
        m.theme.color("muted"),
    );
}

/// Style: the eight styles and the size.
fn likeness(ui: &mut egui::Ui, m: &Modern, e: &mut mirror::Edit) {
    let w = ui.available_width();
    let gap = 8.0;
    let tw = (w - gap * 3.0) / 4.0;
    for row in 0..2 {
        let (r, _) = ui.allocate_exact_size(vec2(w, 74.0), Sense::hover());
        for col in 0..4 {
            let i = row * 4 + col;
            let tile = Rect::from_min_size(pos2(r.min.x + col as f32 * (tw + gap), r.min.y), vec2(tw, 68.0));
            let resp = ui.interact(tile, Id::unique(("tl mirror style", i)), Sense::click());
            let on = i as u8 == e.style;
            let p = ui.painter();
            p.add(super::rows::gradient(
                tile,
                if on { Color32::from_rgb(0x2a, 0x36, 0x4e) } else { Color32::from_rgb(0x1d, 0x22, 0x30) },
                Color32::from_rgb(0x0e, 0x11, 0x18),
                false,
            ));
            let edge = if on {
                Stroke::new(1.5, m.theme.color("focus"))
            } else if resp.hovered() {
                Stroke::new(1.0, m.theme.color("muted"))
            } else {
                Stroke::new(1.0, m.theme.color("gold").gamma_multiply(0.22))
            };
            p.rect_stroke(tile, 3.0, edge, egui::StrokeKind::Inside);
            p.text(
                pos2(tile.center().x, tile.min.y + 28.0),
                Align2::CENTER_CENTER,
                format!("{}", i + 1),
                FontId::new(m.theme.title * 1.3, FontFamily::Name(super::SERIF.into())),
                if on { m.theme.color("gold") } else { m.theme.color("text").gamma_multiply(0.8) },
            );
            spaced(
                ui,
                pos2(tile.center().x, tile.max.y - 12.0),
                Align2::CENTER_CENTER,
                "Style",
                m.theme.small * 0.78,
                m.theme.color("muted"),
                1.2,
            );
            if resp.clicked() {
                e.style = i as u8;
            }
        }
    }
    ui.add_space(8.0);
    caption(ui, m, "Size");
    let mut sz = e.size as usize;
    toggles(ui, m, "mirror size", &mut sz, &[(0, "Small"), (1, "Medium"), (2, "Large")], (w - 8.0) / 3.0 - 1.0);
    e.size = sz.min(2) as u8;
}
