//! Timeless XI: HD Lab's window (timeless/hdlab.rs): the HD switch, the saved views, the test lights, the frame
//! rate and the before / after picture. In the Director window's look; gone while a picture is taken.

use super::super::World;
use super::super::timeless::hdlab::{self as lab, HOURS};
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
fn focus() -> Color32 {
    Color32::from_rgb(143, 178, 230)
}
fn sand() -> Color32 {
    Color32::from_rgb(227, 201, 142)
}

fn heading(ui: &mut egui::Ui, t: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(t).strong().color(gold()));
}

fn hint(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).small().color(muted()));
}

/// A button that shows whether it's the one in force.
fn choice(ui: &mut egui::Ui, on: bool, label: &str) -> egui::Response {
    let t = RichText::new(label).color(if on { Color32::from_rgb(10, 11, 18) } else { text() });
    let b = egui::Button::new(if on { t.strong() } else { t }).corner_radius(CornerRadius::same(4));
    ui.add(if on { b.fill(focus()) } else { b })
}

impl super::Modern {
    /// HD Lab's window.
    pub fn tl_hdlab(&self, ctx: &Context, w: &mut World) {
        if !w.hdlab.panel_shown() {
            return;
        }
        let mut open = true;
        egui::Window::new(RichText::new("HD Lab").color(gold()))
            .id(Id::unique("tl hd lab"))
            .open(&mut open)
            .default_pos([ctx.content_rect().max.x - 380.0, 90.0])
            .default_size(vec2(340.0, 520.0))
            .resizable(true)
            .collapsible(true)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(17, 20, 29, 240))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(92, 107, 133)))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, true])
                    .max_height(ctx.content_rect().height() * 0.75)
                    .show(ui, |ui| body(ui, w));
            });
        if !open {
            lab::close(w);
        }
    }
}

fn body(ui: &mut egui::Ui, w: &mut World) {
    // The switch
    heading(ui, "Look");
    let off = w.hdlab.hd_off;
    let busy = w.hdlab.switch.is_some();
    ui.horizontal(|ui| {
        if choice(ui, !off, "HD").clicked() && !busy {
            lab::set_hd(w, false);
        }
        if choice(ui, off, "Retail").clicked() && !busy {
            lab::set_hd(w, true);
        }
    });
    let n = w.hdlab.hd_count;
    hint(
        ui,
        &format!(
            "HD: your settings ({n} of the HD effects on). Retail: all of them off, as the game draws it. Not \
             switched: the HD texture pack, texture sharpness and draw distance. Settings changed while on Retail \
             are undone when you switch back."
        ),
    );

    // The views
    heading(ui, "View");
    let zone = w.zone;
    ui.horizontal_wrapped(|ui| {
        if choice(ui, w.hdlab.spot.is_none(), "Free").clicked() {
            lab::go_to(w, None);
        }
        for k in 0..w.hdlab.spots.len() {
            let s = &w.hdlab.spots[k];
            let here = zone == Some(s.zone);
            let label = s.name.clone();
            let r = ui.add_enabled_ui(here, |ui| choice(ui, w.hdlab.spot == Some(k), &label)).inner;
            let r = if here { r } else { r.on_disabled_hover_text("In another zone (West Ronfaure).") };
            if r.clicked() {
                lab::go_to(w, Some(k));
            }
        }
    });
    if w.hdlab.spot.is_some() && w.hdlab.view.is_none() {
        hint(ui, "Waiting for the zone's ground to find the view's height...");
    }
    hint(ui, "Your camera only: your character stays where it is. Free gives the game's camera back.");
    egui::CollapsingHeader::new(RichText::new("Change the views").color(muted())).id_salt("hd lab set").show(
        ui,
        |ui| {
            hint(ui, "Put the camera where you want it (Free), then set a view to it. Saved on this PC.");
            let cam = lab::camera(w).unwrap_or_else(|| super::super::camera::view(w));
            for k in 0..w.hdlab.spots.len() {
                let name = w.hdlab.spots[k].name.clone();
                if ui.button(RichText::new(format!("Set {name} here")).color(text())).clicked() {
                    lab::set_here(w, k, &cam);
                }
            }
            if ui.button(RichText::new("Back to the first five").color(muted())).clicked() {
                lab::reset_spots(w);
            }
        },
    );

    // The light
    heading(ui, "Time of day");
    ui.horizontal_wrapped(|ui| {
        if choice(ui, w.hdlab.hour.is_none(), "Live").clicked() {
            lab::set_hour(w, None);
        }
        for (k, (label, minute)) in HOURS.iter().enumerate() {
            let r = choice(ui, w.hdlab.hour == Some(k), label).on_hover_text(format!(
                "{:02}:{:02} Vana'diel time",
                minute / 60,
                minute % 60
            ));
            if r.clicked() {
                lab::set_hour(w, Some(k));
            }
        }
    });
    hint(ui, "On this screen only: the server's clock and other players are unchanged.");

    // The cost
    heading(ui, "Performance");
    let h = &w.hdlab;
    if h.fps > 0.0 {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{:.0} fps", h.fps)).size(22.0).strong().color(sand()));
            ui.label(
                RichText::new(format!(
                    "{:.1} ms a frame\nCPU {:.1} ms, worst {:.1} ms",
                    1000.0 / h.fps,
                    h.cpu_ms,
                    h.worst_ms
                ))
                .color(text()),
            );
        });
    } else {
        hint(ui, "Measuring...");
    }
    if h.limit != "unlimited" && !h.limit.is_empty() {
        ui.label(
            RichText::new(format!("Frame limit {}: set it to Unlimited in Settings to see the real cost.", h.limit))
                .small()
                .color(sand()),
        );
    }
    hint(ui, "Averaged over two seconds: wait a moment after each change.");
    if ui.button(RichText::new("Log this reading").color(text())).clicked() {
        lab::log_reading(w);
    }
    if !w.hdlab.readings.is_empty() {
        egui::Grid::new("hd lab readings").striped(true).spacing([10.0, 2.0]).show(ui, |ui| {
            for t in ["View", "Time", "Look", "fps", "ms"] {
                ui.label(RichText::new(t).small().color(muted()));
            }
            ui.end_row();
            for r in w.hdlab.readings.iter().rev().take(10) {
                ui.label(RichText::new(&r.spot).small().color(text()));
                ui.label(RichText::new(&r.hour).small().color(text()));
                ui.label(RichText::new(if r.hd { "HD" } else { "Retail" }).small().color(text()));
                ui.label(RichText::new(format!("{:.0}", r.fps)).small().color(text()));
                ui.label(RichText::new(format!("{:.1}", r.ms)).small().color(text()));
                ui.end_row();
            }
        });
    }

    // The picture
    heading(ui, "Before / after");
    if ui
        .add(
            egui::Button::new(
                RichText::new("Take retail vs HD pictures").strong().color(Color32::from_rgb(10, 11, 18)),
            )
            .fill(focus())
            .corner_radius(CornerRadius::same(4)),
        )
        .clicked()
    {
        lab::compare(w);
    }
    hint(
        ui,
        "Hides the interface, takes the view in Retail then in HD, and saves both plus one side by side in \
         Pictures\\Timeless XI\\HD Lab.",
    );

    if let Some((note, at)) = &w.hdlab.note
        && at.elapsed().as_secs_f32() < 8.0
    {
        ui.add_space(6.0);
        ui.label(RichText::new(note).color(sand()));
    }
}
