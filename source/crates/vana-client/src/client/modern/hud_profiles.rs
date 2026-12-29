//! Timeless View-only local HUD snapshots. They never capture the open menu,
//! panel content, button binds, chat text, player identity or other displays.
use super::super::padnav::{PadClick,Panel::Modes};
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
fn screen_preset(kind: &str) -> Layout {
    let mut l = preset(kind != "Desktop");
    // Inset the widgets that otherwise sit at the physical edges.
    let (edge, top, cast) = match kind {
        "Ultrawide" => (0.16, 0.06, 0.70),
        "Crafting" => (0.025, 0.075, 0.18),
        "Exploration" => (0.05, 0.08, 0.72),
        "TV" => (0.065, 0.09, 0.60),
        "Controller" => (0.035, 0.06, 0.55),
        _ => return l,
    };
    for (id,x,y) in [("tl_minimap",-edge,top), ("skillchains",-edge,top+0.25),
        ("cast",0.40,cast), ("pending",0.40,cast-0.06), ("target",0.39,top)] {
        l.insert(id.into(),ModernPlace{x,y,..Default::default()});
    }
    l
}
pub(super) type Names = BTreeMap<String,String>;
const LABELS: [&str; 10] = ["Desktop","Controller","Battle","Crafting","Exploration","Party","Solo","Fishing","TV","Ultrawide"];
pub(super) enum Edit {
    Name(String,String),
    Apply(Layout),
    Save(String),
}
pub(super) fn controls(ui: &mut egui::Ui, scope: &str, profiles: &Profiles, names: &Names) -> Option<Edit> {
    let mut op = None;
    ui.horizontal_wrapped(|ui| {
        ui.label("HUD layout");
        for (kind, tip) in [("Desktop","Travel layout with casting on the left"),
            ("Ultrawide","Bring the map and skillchains inward"),
            ("TV","Inset the map and raise casting above the lower HUD"),
            ("Crafting","Keep casting near the top, clear of the work area"),
            ("Exploration","Inset the map and lower casting"),
            ("Controller","Leave extra space for the cross hotbar")] {
            if ui.button(kind).on_hover_text(tip).pad_click(Modes) {
                op=Some(Edit::Apply(screen_preset(kind)));
            }
        }
        if ui.button("Battle").on_hover_text("Target and casting nearer the center").pad_click(Modes) {
            op = Some(Edit::Apply(preset(true)));
        }
        if ui.button("Original").on_hover_text("Restore standard HUD positions and sizes").pad_click(Modes) {
            op = Some(Edit::Apply(Layout::new()));
        }
        let last = profiles.get(&format!("{scope}/undo"));
        if ui.add_enabled(last.is_some(), egui::Button::new("Undo")).pad_click(Modes)
            && let Some(saved) = last
        {
            op = Some(Edit::Apply(saved.clone()));
        }
    });
    ui.horizontal_wrapped(|ui| {
        let id = ui.scope_id().with(("hud slot", scope));
        let frame=ui.ctx().cumulative_frame_nr();
        let (mut index, armed, last) = ui.data(|d|d.get_temp::<(usize,bool,u64)>(id)).unwrap_or_else(||{
            let first=["A","B","C","D","E"].iter().position(|slot|profiles.contains_key(&format!("{scope}/{slot}")));
            (first.unwrap_or(0),false,0)
        });
        let mut replace=armed && frame.saturating_sub(last)<=1;
        for (i,slot) in ["A","B","C","D","E"].iter().enumerate() {
            if ui.selectable_label(index==i,*slot).on_hover_text(names.get(&format!("{scope}/{slot}")).map(String::as_str).unwrap_or(LABELS[i])).pad_click(Modes) {
                index=i;
                replace=false;
            }
        }
        let key=format!("{scope}/{}",["A","B","C","D","E"][index]);
        let name=names.get(&key).map(String::as_str).unwrap_or(LABELS[index]);
        if ui.button(format!("Name · {name}  ›")).on_hover_text("Cycle layout names for this display").pad_click(Modes) {
            let next=(LABELS.iter().position(|&x|x==name).unwrap_or(index)+1)%LABELS.len();
            op=Some(Edit::Name(key.clone(),LABELS[next].into()));
            replace=false;
        }
        if let Some(saved)=profiles.get(&key) {
            if ui.button("Load").pad_click(Modes) {
                op=Some(Edit::Apply(saved.clone()));
                replace=false;
            }
            if replace {
                if ui.button("Confirm overwrite").pad_click(Modes) {
                    op=Some(Edit::Save(key));replace=false;
                }
                if ui.button("Cancel").pad_click(Modes) {replace=false;}
            } else if ui.button("Replace…").pad_click(Modes) {replace=true;}
        } else if ui.button("Save here").pad_click(Modes) {op=Some(Edit::Save(key));}
        ui.data_mut(|d|d.insert_temp(id,(index,replace && op.is_none(),frame)));
    });
    ui.weak("This display · Positions and sizes only. Custom name: /hudname D Fishing trip");
    ui.separator();
    op
}
pub(super) fn commit(l: &mut Layout, profiles: &mut Profiles, names: &mut Names, scope: &str, op: Edit) {
    match op {
        Edit::Name(slot, name) => { names.insert(slot, name); },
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
        let mut names=Names::new();
        commit(&mut l,&mut p,&mut names,"one",Edit::Name("one/A".into(),"Fishing".into()));
        assert_eq!(names["one/A"],"Fishing");
        commit(&mut l, &mut p,&mut names, "one", Edit::Save("one/A".into()));
        assert_eq!(p["one/A"].len(), 1);
        apply(&mut l, &mut p, "one", preset(true));
        assert!(l.contains_key("window:Inventory"));
        let prev = p["one/undo"].clone();
        apply(&mut l, &mut p, "one", prev);
        assert_eq!(l, initial);
        assert!(!p.contains_key("two/undo"));
        assert_ne!(preset(false), preset(true));
        let layouts=["Desktop","TV","Controller","Ultrawide","Crafting","Exploration"].map(screen_preset);
        for (i,a) in layouts.iter().enumerate(){
            assert_eq!(capture(a),*a);
            assert!(!layouts[..i].contains(a));
        }
    }
}
