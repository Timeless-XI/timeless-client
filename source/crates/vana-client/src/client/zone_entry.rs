//! Lobby-to-world handoff only. Ordinary zone changes never start this timer.
use super::modern::pewter::{self, Skin};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(super) const TIMEOUT: &str = "the zone server did not answer the login";

pub(super) fn progress(ctx: &egui::Context, elapsed: Duration, skin: Skin<'_>) {
    if elapsed < Duration::from_millis(450) {
        return;
    }
    egui::Area::new(egui::Id::new("zone entry progress"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0., -55.])
        .order(egui::Order::Foreground)
        .interactable(false)
        .show(ctx, |ui| {
            pewter::panel(ui, skin, egui::Frame::popup(ui.style()), 10, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!("Connecting to the zone server   {}s", elapsed.as_secs()));
                });
            });
        });
}

pub(super) fn timeout_message(elapsed: Duration, when: SystemTime) -> String {
    let seconds = when.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    // The UTC second in the reference lets staff find the corresponding server log window.
    format!(
        "The zone server didn’t answer after {} seconds.\nYour character may still be signing out.\nSupport reference  ZONE-{seconds}",
        elapsed.as_secs()
    )
}

pub(super) enum Answer {
    Wait,
    Back,
    Retry,
}

pub(super) fn prompt(ctx: &egui::Context, message: &str, ready: bool, skin: Skin<'_>) -> Answer {
    let mut answer = Answer::Wait;
    pewter::dialog(ctx,egui::Id::new("zone entry retry")).show(ctx, |ui| {
        pewter::panel(ui, skin, egui::Frame::popup(ui.style()), 16, |ui| {
            ui.set_width((ctx.content_rect().width() - 64.).clamp(180., 355.));
            pewter::grip(ui, 16., true);
            if let Some(m) = skin {
                if pewter::header(ui, m, "zone_retry", "Couldn’t enter the world", true) {
                    answer = Answer::Back;
                }
            } else {
                ui.heading("Couldn’t enter the world");
            }
            ui.add_space(7.);
            ui.label(message);
            ui.add_space(12.);
            ui.horizontal_wrapped(|ui| {
                if ready && (ui.button("Try again").clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                    answer = Answer::Retry;
                }
                if ui.button("Back to login").clicked()
                    || ui.input(|i| i.key_pressed(egui::Key::Escape) || (!ready && i.key_pressed(egui::Key::Enter)))
                {
                    answer = Answer::Back;
                }
            });
        });
    });
    answer
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timeout_uses_only_duration_and_utc() {
        let msg = timeout_message(Duration::from_millis(60123), UNIX_EPOCH + Duration::from_secs(123456));
        assert!(msg.contains("60 seconds"));
        assert!(msg.ends_with("ZONE-123456"));
        assert!(!msg.contains("127.0.0.1"));
    }

    #[test]
    fn progress_skips_fast_signins_and_retry_needs_input() {
        let ctx = egui::Context::default();
        for (secs, visible) in [(0, false), (2, true)] {
            let mut out = ctx.run_ui(Default::default(), |ui| progress(ui.ctx(), Duration::from_secs(secs), None));
            out.textures_delta.clear();
            assert_eq!(ctx.memory(|m| m.area_rect(egui::Id::new("zone entry progress")).is_some()), visible);
        }
        let mut out = ctx.run_ui(Default::default(), |ui| {
            assert!(matches!(prompt(ui.ctx(), "timeout", true, None), Answer::Wait));
        });
        out.textures_delta.clear();
    }
}
