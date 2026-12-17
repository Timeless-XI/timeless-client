//! Timeless XI, the developer's PC only (`timeless-dev.txt` beside the config, as /look and Director Mode): in-game
//! feedback for Claude (owner 2026-12-17: "is it possible to do this so we can work on ronfaure together").
//!
//! Ctrl+F1 takes the frame as it is (the HUD too, before any window of ours opens), then a small window asks for a
//! note. Enter saves a report in `feedback\<date time>\` beside the config: `shot.png`, `note.txt` and `scene.json`
//! (the zone, where you stand, the camera, the Vana'diel time and weather, the morning, HD Lab's view and test light,
//! and the settings), so the view can be rebuilt exactly. Escape drops it. Claude reads the reports through the link
//! to this PC and writes `handled.txt` into each one it has dealt with.

use super::super::World;
use std::path::PathBuf;
use std::time::Instant;

/// Where the reports go: `feedback` beside the config.
pub fn dir() -> PathBuf {
    crate::config::config_path().with_file_name("feedback")
}

#[derive(Default)]
pub struct Feedback {
    /// The report being made: its folder, once the picture is asked for.
    report: Option<PathBuf>,
    /// The picture asked for this frame (App::shot_requests takes it).
    shoot: Option<PathBuf>,
    /// The note window is up (after the picture).
    pub writing: bool,
    pub text: String,
    /// The window's text field has the keys (the game's keys stay off meanwhile).
    pub typing: bool,
    /// A word for the player, a few seconds.
    pub toast: Option<(String, Instant)>,
}

/// Whether this PC may use it.
pub fn allowed() -> bool {
    super::looks::dev_enabled()
}

fn stamp() -> String {
    let t = jiff::Zoned::now();
    format!("{:04}-{:02}-{:02} {:02}.{:02}.{:02}", t.year(), t.month(), t.day(), t.hour(), t.minute(), t.second())
}

/// Ctrl+F1: the picture first (this frame, nothing of ours on it), the note window from the next.
pub fn start(w: &mut World) {
    if !allowed() || w.feedback.report.is_some() || w.zone.is_none() {
        return;
    }
    let mut folder = dir().join(stamp());
    let mut n = 2;
    while folder.exists() {
        folder = dir().join(format!("{} ({n})", stamp()));
        n += 1;
    }
    if let Err(e) = std::fs::create_dir_all(&folder) {
        log::warn!("feedback: {}: {e}", folder.display());
        w.feedback.toast = Some(("Couldn't make the feedback folder.".into(), Instant::now()));
        return;
    }
    if let Err(e) = std::fs::write(folder.join("scene.json"), scene(w)) {
        log::warn!("feedback: scene.json: {e}");
    }
    w.feedback.shoot = Some(folder.join("shot.png"));
    w.feedback.report = Some(folder);
    w.feedback.text.clear();
}

/// The picture due this frame, if one is; the note window opens once it is taken.
pub fn photo_due(w: &mut World) -> Option<PathBuf> {
    let p = w.feedback.shoot.take()?;
    w.feedback.writing = true;
    Some(p)
}

/// Enter: the note written, the report complete.
pub fn save(w: &mut World) {
    let f = &mut w.feedback;
    let Some(folder) = f.report.take() else { return };
    let note = f.text.trim().to_string();
    let written = std::fs::write(folder.join("note.txt"), format!("{note}\n"));
    f.writing = false;
    f.typing = false;
    f.text.clear();
    let msg = match written {
        Ok(()) => format!("Saved for Claude ({} waiting).", waiting()),
        Err(e) => {
            log::warn!("feedback: note.txt: {e}");
            "The picture is saved, but the note couldn't be written.".to_string()
        }
    };
    f.toast = Some((msg, Instant::now()));
}

/// Escape: no report after all (the picture stays in its folder, marked dropped, for nothing to read it).
pub fn cancel(w: &mut World) {
    let f = &mut w.feedback;
    if let Some(folder) = f.report.take() {
        let _ = std::fs::write(folder.join("handled.txt"), "dropped in game\n");
    }
    f.writing = false;
    f.typing = false;
    f.text.clear();
    f.toast = Some(("Dropped.".into(), Instant::now()));
}

/// Reports with a note that Claude hasn't marked handled yet.
pub fn waiting() -> usize {
    std::fs::read_dir(dir())
        .map(|d| {
            d.filter_map(Result::ok)
                .filter(|e| e.path().join("note.txt").is_file() && !e.path().join("handled.txt").exists())
                .count()
        })
        .unwrap_or(0)
}

/// What the scene was, for rebuilding the view.
fn scene(w: &World) -> String {
    let now = super::super::vana_now(w);
    let minute = w.clock.map(|(t, at)| crate::dat::weather::vana_minute(t, at.elapsed().as_secs_f32()));
    let morning = super::director::morning(w).unwrap_or_else(|| super::daylight::morning(now / 3456));
    let cam = w.last_camera.map(|c| {
        serde_json::json!({
            "eye": [c.eye.x, c.eye.y, c.eye.z],
            "target": [c.target.x, c.target.y, c.target.z],
            "fov_y": c.fov_y,
        })
    });
    let lab = &w.hdlab;
    let v = serde_json::json!({
        "taken": stamp(),
        "zone": w.zone,
        "pos": [w.pos.x, w.pos.y, w.pos.z],
        "camera": cam,
        "vana_seconds": now,
        "minute_of_day": minute,
        "hour": minute.map(|m| format!("{:02}:{:02}", (m / 60.0) as u32 % 24, m as u32 % 60)),
        "weather": w.weather,
        "morning": format!("{morning:?}"),
        "ui_hidden": w.ui_hidden,
        "hd_lab": lab.open.then(|| serde_json::json!({
            "view": lab.spot_label(),
            "light": lab.hour_label(),
            "retail_look": lab.hd_off,
        })),
        "director_open": w.director.open,
        "dev_shaders": crate::render::devshader::active(),
        "settings": crate::config::Config::load(),
    });
    serde_json::to_string_pretty(&v).unwrap_or_default()
}
