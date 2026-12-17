//! Timeless XI (dev builds): the feedback note's window (timeless/feedback.rs). Ctrl+F1 takes the picture; this
//! window then asks for a line about it; Enter saves, Escape drops. Also the short word after a save or a live shader
//! reload (render/devshader.rs).

use super::super::World;
use super::super::timeless::feedback as fb;
use egui::{Color32, Context, CornerRadius, Id, RichText, Stroke, vec2};

impl super::Modern {
    pub fn tl_feedback(&self, ctx: &Context, w: &mut World) {
        // The window first, so the frame Ctrl+F1 goes down has nothing of ours on it (the picture is taken then).
        if w.feedback.writing {
            let mut done = None;
            egui::Window::new(RichText::new("Feedback for Claude").color(Color32::from_rgb(214, 225, 240)))
                .id(Id::unique("tl feedback"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_TOP, vec2(0.0, 80.0))
                .default_width(460.0)
                .frame(
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(17, 20, 29, 240))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(92, 107, 133)))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(egui::Margin::same(12)),
                )
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new("The picture is taken. What's wrong, or what should change?")
                            .color(Color32::from_rgb(152, 163, 184)),
                    );
                    let edit = ui.add(
                        egui::TextEdit::multiline(&mut w.feedback.text)
                            .desired_rows(3)
                            .desired_width(436.0)
                            .hint_text("e.g. the grass by the pond looks too dark"),
                    );
                    edit.request_focus();
                    w.feedback.typing = true;
                    // Enter saves (Shift+Enter a new line); Escape drops.
                    let (enter, shift, esc) =
                        ctx.input(|i| (i.key_pressed(egui::Key::Enter), i.modifiers.shift, i.key_pressed(egui::Key::Escape)));
                    if enter && !shift {
                        // The Enter's own newline isn't part of the note
                        while w.feedback.text.ends_with('\n') {
                            w.feedback.text.pop();
                        }
                        done = Some(true);
                    } else if esc {
                        done = Some(false);
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Save (Enter)").clicked() {
                            done = Some(true);
                        }
                        if ui.button("Drop (Esc)").clicked() {
                            done = Some(false);
                        }
                    });
                });
            match done {
                Some(true) => fb::save(w),
                Some(false) => fb::cancel(w),
                None => {}
            }
        } else if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::F1)) {
            fb::start(w);
        }
        // A short word in the top middle for 3 seconds
        if let Some((msg, at)) = &w.feedback.toast {
            let age = at.elapsed().as_secs_f32();
            if age > 3.0 {
                w.feedback.toast = None;
            } else {
                let a = (1.0 - ((age - 2.5) / 0.5).clamp(0.0, 1.0)) * 230.0;
                egui::Area::new(Id::unique("tl feedback toast"))
                    .anchor(egui::Align2::CENTER_TOP, vec2(0.0, 40.0))
                    .interactable(false)
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(17, 20, 29, (a * 0.9) as u8))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(12, 6))
                            .show(ui, |ui| {
                                ui.label(RichText::new(msg).color(Color32::from_rgba_unmultiplied(230, 236, 245, a as u8)));
                            });
                    });
            }
        }
    }
}
