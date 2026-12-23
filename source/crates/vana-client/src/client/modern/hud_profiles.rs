//! Timeless View-only local HUD snapshots. They never capture the open menu,
//! panel content, button binds, chat text, player identity or other displays.
use super::modes::PANELS;
use crate::config::{ModernLayout as Layout, ModernPlace};
use std::collections::BTreeMap;
pub(super) type Profiles = BTreeMap<String, Layout>;

fn hud(id: &str) -> bool {
    PANELS.iter().any(|(name, _)| *name == id)
        || matches!(id, "tl_mission" | "tl_minimap" | "tl_petbar" | "focus" | "pending" | "countdown" | "objective")
}
fn capture(l: &Layout) -> Layout {
    l.iter().filter(|(id, _)| hud(id)).map(|(id, v)| (id.clone(), v.clone())).collect()
}
fn apply(l: &mut Layout, profiles: &mut Profiles, scope: &str, next: Layout) {
    let backup = capture(l);
    if next == backup {
        return;
    }
    profiles.insert(format!("{scope}/undo"), backup);
    l.retain(|id, _| !hud(id));
    l.extend(next.into_iter().filter(|(id, _)| hud(id)));
}
fn preset(combat: bool) -> Layout {
    // Keep the engine's docking chain and the mission panel's clear lane for the hourglass.
    let mut new = Layout::new();
    for (id, x, y) in if combat {
        [("cast", 0.40, 0.69), ("pending", 0.40, 0.64), ("skillchains", -0.019, 0.27), ("tl_minimap", -0.013, 0.054)]
    } else {
        [("cast", 0.018, 0.24), ("pending", 0.018, 0.19), ("skillchains", -0.016, 0.29), ("tl_minimap", -0.015, 0.065)]
    } {
        new.insert(id.into(), ModernPlace { x, y, ..Default::default() });
    }
    // tlbar::place resolves visible rows against the actual chat bounds every frame.
    // Baking static bar coordinates here breaks multi-row layouts.
    if combat {
        new.insert("target".into(), ModernPlace { x: 0.39, y: 0.098, ..Default::default() });
    }
    new
}
pub(super) enum Edit {
    Apply(Layout),
    Save(String),
}
pub(super) fn controls(ui: &mut egui::Ui, scope: &str, profiles: &Profiles) -> Option<Edit> {
    let mut op = None;
    ui.horizontal_wrapped(|ui| {
        ui.label("HUD layout");
        if ui.button("Travel").on_hover_text("Keep the center clear with casting on the left").clicked() {
            op = Some(Edit::Apply(preset(false)));
        }
        if ui.button("Battle").on_hover_text("Target and casting nearer the center").clicked() {
            op = Some(Edit::Apply(preset(true)));
        }
        if ui.button("Original").on_hover_text("Restore standard HUD positions and sizes").clicked() {
            op = Some(Edit::Apply(Layout::new()));
        }
        let last = profiles.get(&format!("{scope}/undo"));
        if ui.add_enabled(last.is_some(), egui::Button::new("Undo")).clicked()
            && let Some(saved) = last
        {
            op = Some(Edit::Apply(saved.clone()));
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("This display");
        for slot in ["A", "B"] {
            let k = format!("{scope}/{slot}");
            let saved = profiles.get(&k);
            ui.push_id(&k, |ui| {
                if ui.add_enabled(saved.is_some(), egui::Button::new(format!("Load {slot}"))).clicked()
                    && let Some(s) = saved
                {
                    op = Some(Edit::Apply(s.clone()));
                }
                if saved.is_some() {
                    ui.menu_button(format!("Replace {slot}"), |ui| {
                        if ui.button("Save current layout over this slot").clicked() {
                            op = Some(Edit::Save(k.clone()));
                            ui.close();
                        }
                    });
                } else if ui.button(format!("Save {slot}")).clicked() {
                    op = Some(Edit::Save(k.clone()));
                }
            });
        }
    });
    ui.weak("Saves HUD positions and sizes here. Visibility and pins stay as set below.");
    ui.separator();
    op
}
pub(super) fn commit(l: &mut Layout, profiles: &mut Profiles, scope: &str, op: Edit) {
    match op {
        Edit::Apply(next) => apply(l, profiles, scope, next),
        Edit::Save(slot) => {
            profiles.insert(slot, capture(l));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hud_profiles_restore_exact_positions() {
        let mut l = Layout::new();
        l.insert("chat".into(), ModernPlace { x: 0.3, b: 0.97, ..Default::default() });
        l.insert("window:Inventory".into(), Default::default());
        let initial = l.clone();
        let mut p = Profiles::new();
        commit(&mut l, &mut p, "one", Edit::Save("one/A".into()));
        assert_eq!(p["one/A"].len(), 1);
        apply(&mut l, &mut p, "one", preset(true));
        assert!(l.contains_key("window:Inventory"));
        let prev = p["one/undo"].clone();
        apply(&mut l, &mut p, "one", prev);
        assert_eq!(l, initial);
        assert!(!p.contains_key("two/undo"));
        assert_ne!(preset(false), preset(true));
    }
}
