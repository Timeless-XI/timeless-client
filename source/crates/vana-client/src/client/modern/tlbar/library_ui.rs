use super::*;
use crate::client::padnav::{PadClick, Panel::Actions};

fn selected(r: egui::Response, book: bool) -> bool {
    if book { r.pad_click(Actions) } else { r.clicked() }
}
fn toggle(ui: &mut egui::Ui, value: &mut bool, label: &str, book: bool) {
    let r = ui.checkbox(value, label);
    if book && r.pad_click(Actions) && !r.clicked() {
        *value = !*value;
    }
}
use hotbar::library::{Library, NAMES, Scope};
use std::path::PathBuf;

pub(in crate::client::modern) enum Action {
    Save(usize),
    Undo,
    Apply,
    Clear,
    Export,
    Restore(PathBuf),
    Retry,
}
fn confirmed(ui: &mut egui::Ui, state: &mut Library, id: String, text: &str, enabled: bool) -> bool {
    let armed = state.confirm.as_ref().is_some_and(|(key, t)| *key == id && t.elapsed().as_secs() < 6);
    let label = if armed { format!("Confirm · {text}") } else { text.to_owned() };
    if selected(ui.add_enabled(enabled, egui::Button::new(label)), state.tab == 3) {
        state.confirm = if armed { None } else { Some((id, Instant::now())) };
        return armed;
    }
    false
}
fn describe(w: &World, s: &Option<Slot>) -> String {
    match s {
        None => "Empty".into(),
        Some(Slot::Command { line }) => line.clone(),
        Some(Slot::Macro { name, lines, .. }) => format!("{name}\n{}", lines.join("\n")),
        Some(s @ (Slot::Spell { to, .. } | Slot::Item { to, .. } | Slot::Ability { to, .. })) => {
            format!("{} · {}", hotbar::name(w, s), hotbar::target_label(to.as_deref()))
        }
        Some(s) => hotbar::name(w, s),
    }
}
pub(in crate::client::modern) fn draw(
    ui: &mut egui::Ui,
    w: &World,
    l: &mut Library,
    import: &mut Option<String>,
    note: &mut Option<String>,
) -> Option<Action> {
    let h = &w.tl_bar;
    let book = l.tab == 3;
    let active = h.job != 0 && !h.locked;
    let job = hotbar::job_name(h.job);
    let mut result = None;
    if l.tab == 2 {
        ui.strong("Character backups");
        ui.label(
            "Restores every job, shared row, controller set, preset, macro and bar setting. Saves a backup first.",
        );
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let backups = hotbar::backups(&w.name);
        if backups.is_empty() {
            ui.label("No backups yet.");
        }
        for (i, (path, at)) in backups.into_iter().enumerate() {
            let ago = now.saturating_sub(at);
            ui.push_id(at, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!(
                        "#{} · {}",
                        i + 1,
                        if ago < 60 {
                            format!("{ago}s ago")
                        } else if ago < 3600 {
                            format!("{}m ago", ago / 60)
                        } else {
                            format!("{}h {}m ago", ago / 3600, ago / 60 % 60)
                        }
                    ));
                    if confirmed(ui, l, format!("restore{at}"), "Restore all", active) {
                        result = Some(Action::Restore(path));
                    }
                })
            });
        }
        ui.separator();
        ui.label(format!("Clear {job} personal keyboard pages only. Shared bars, presets and controllers stay."));
        if confirmed(ui, l, "clear".into(), "Clear personal pages", active) {
            result = Some(Action::Clear);
        }
        return result;
    }
    if let Some(data) = l.preview.take() {
        ui.strong(if l.local { format!("{job} · {}", NAMES[l.preset]) } else { format!("Import into {job}") });
        let old = l.scope;
        ui.horizontal_wrapped(|ui| {
            let mut keys = !l.scope.skip_keys;
            toggle(ui, &mut keys, "Keyboard", book);
            l.scope.skip_keys = !keys;
            if data.has_pad() {
                toggle(ui, &mut l.scope.pad, "Controller", book);
            }
        });
        ui.horizontal_wrapped(|ui| {
            if selected(ui.selectable_label(!l.scope.replace, "Fill empty slots"), book) {
                l.scope.replace = false;
            }
            if selected(ui.selectable_label(l.scope.replace, "Replace selected"), book) {
                l.scope.replace = true;
            }
        });
        if old != l.scope {
            l.confirm = None;
        }
        let shared = (0..BARS).filter(|&b| h.shared_on[b]).map(|b| hotbar::BAR_NAMES[b]).collect::<Vec<_>>();
        if !shared.is_empty() {
            ui.label(format!("Shared bars protected · {}", shared.join(", ")));
        }
        if l.scope.replace {
            ui.label("Replacement includes empty slots and active pages or sets.");
        }
        match h.plan(&data, l.scope) {
            Err(e) => {
                ui.label(e);
            }
            Ok(plan) => {
                let clear = plan.changes.iter().filter(|(_, _, new)| new.is_none()).count();
                let n = plan.changes.len();
                ui.label(format!("{n} slot changes · {clear} cleared"));
                if plan.pages {
                    ui.label("Active page or set will change.");
                }
                if !l.local {
                    ui.label("Review commands before use. Previewing or applying never runs them.");
                }
                if n > 0 {
                    egui::ScrollArea::vertical().id_salt("slot changes").max_height(192.).show(ui, |ui| {
                        for (label, old, new) in &plan.changes {
                            ui.strong(label);
                            ui.label(egui::RichText::new(describe(w, old)).weak());
                            ui.label(format!("→ {}", describe(w, new)));
                            ui.separator();
                        }
                    });
                }
                if confirmed(ui, l, "apply".into(), "Apply layout", active && (n > 0 || plan.pages)) {
                    result = Some(Action::Apply);
                }
            }
        }
        if selected(ui.button("Back"), book) {
            l.confirm = None;
        } else {
            l.preview = Some(data);
        }
        return result;
    }
    if let Some(text) = import {
        ui.label("Paste a Timeless hotbar code to compare slots.");
        let field=ui.add(
            egui::TextEdit::singleline(text)
                .id(egui::Id::unique("timeless layout import"))
                .char_limit(2 * 1024 * 1024)
                .desired_width(f32::INFINITY)
                .hint_text("TLXI1…"),
        );
        if text.is_empty() && !field.has_focus() {field.request_focus();}
        if field.changed() {*note=None;}
        let mut cancel = false;
        ui.horizontal(|ui| {
            if ui.button("Preview").clicked() {
                match hotbar::Shared::decode(text) {
                    Ok(data) => {
                        l.preview = Some(data);
                        l.local = false;
                        l.scope = Scope::default();
                        l.confirm = None;
                        *note = None;
                    }
                    Err(e) => *note = Some(e),
                }
            }
            cancel = ui.button("Cancel").clicked();
        });
        if cancel {
            *import = None;
            *note = None;
        }
        return result;
    }
    ui.strong(format!("{job} presets"));
    ui.label("Remember all pages and controller sets for this job. Loading leaves shared bars alone.");
    ui.horizontal_wrapped(|ui| {
        for (i, label) in NAMES.iter().enumerate() {
            if selected(ui.selectable_label(l.preset == i, *label), book) {
                l.preset = i;
                l.confirm = None;
                *note = None;
            }
        }
    });
    let preset = h.preset(l.preset);
    ui.horizontal_wrapped(|ui| {
        let save = if preset.is_some() {
            confirmed(ui, l, format!("save{}", l.preset), "Overwrite preset", h.job != 0)
        } else {
            selected(ui.add_enabled(h.job != 0, egui::Button::new("Save current")), book)
        };
        if save {
            result = Some(Action::Save(l.preset));
        }
        if selected(ui.add_enabled(preset.is_some(), egui::Button::new("Preview & load")), book) {
            l.preview = preset.cloned();
            l.local = true;
            l.confirm = None;
            l.scope = Scope { pad: true, replace: true, skip_keys: false };
            *note = None;
        }
    });
    if book {
        return result;
    }
    ui.separator();
    ui.strong("Share layout");
    ui.label("Codes include shared pages, targets, commands and macro text. Share only with people you trust.");
    ui.checkbox(&mut l.include_pad, "Include controller sets in export");
    ui.horizontal_wrapped(|ui| {
        if ui.button("Copy code").clicked() {
            result = Some(Action::Export);
        }
        if ui.button("Import code").clicked() {
            *import = Some(String::new());
            l.confirm = None;
            *note = None;
        }
    });
    result
}
pub(in crate::client::modern) fn apply(h: &mut hotbar::Hotbar, action: Action, ctx: &egui::Context) -> Result<String, String> {
    let job = hotbar::job_name(h.job);
    match action {
        Action::Undo => h.undo(),
        Action::Save(i) => {
            h.save_preset(i)?;
            Ok(format!("{job} · {} saved.", NAMES[i]))
        }
        Action::Apply => {
            let data = h.library.preview.clone().ok_or("Select a layout.")?;
            let n = h.apply_layout(&data, h.library.scope)?;
            h.library.preview = None;
            h.import_text = None;
            Ok(format!("{job} · {n} slots changed. Undo from Backups."))
        }
        Action::Export => {
            ctx.copy_text(h.export(h.library.include_pad)?);
            Ok("Layout code copied.".into())
        }
        Action::Restore(path) => {
            if h.restore(&path) {
                Ok("Character restored. Previous layout backed up.".into())
            } else {
                Err("Restore failed. Original layout kept.".into())
            }
        }
        Action::Clear => {
            if h.clear_job() {
                Ok(format!("{job} personal pages cleared. Undo from Backups."))
            } else {
                Err("Could not clear pages. Check storage.".into())
            }
        }
        Action::Retry => {
            h.save();
            if h.unsaved() { Err("Check storage and write access.".into()) } else { Ok("Saved.".into()) }
        }
    }
}
