//! Timeless XI: the Actions window (the Actions button over the Timeless hotbars; timeless/book.rs has the data).
//! Books as tabs: the Ability Book (Job Abilities by job with the level each comes at; Weapon Skills by weapon type
//! with the skill each needs), the Spell Book (by magic type; the tooltip names every job that casts it and at what
//! level), the Item Book (usable items are dragged from the Items list), the Misc Book (Wide Scan, Map, Region Info
//! ...) and Commands. Every tile drags onto a hotbar slot (modern/tlbar.rs `carry` lands it).

use super::super::padnav::{PadClick, Panel::Actions};
use super::super::World;
use super::super::timeless::book::{self, ABILITY_PAGES, BOOKS, BookState, JOBS, MAGIC, WEAPONS};
use super::super::timeless::hotbar::{self, Slot};
use super::tlbar::{glyph, icon, outlined, plate};
use super::{Panels, Title};
use egui::{Align2, Color32, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, pos2, vec2};

const TILE: f32 = 40.0;
const CELL: egui::Vec2 = egui::Vec2::new(60.0, 62.0);

/// One tile of a page.
struct Tile {
    slot: Slot,
    icon: Option<(egui::TextureId, Rect)>,
    caption: String,
    /// Learned (abilities, weapon skills, spells); everything else is always lit.
    have: bool,
    title: String,
    body: String,
}

/// A chip of a page's selector (a job, a weapon type, a magic type): its label, picked, marked (our main or sub job).
struct Chip {
    label: String,
    on: bool,
    mark: bool,
}

#[derive(Default)]
struct Mouse {
    book: Option<usize>,
    page: Option<usize>,
    chip: Option<usize>,
    drag: Option<usize>,
    /// A tile clicked: onto the first empty slot.
    add: Option<usize>,
    hover: Option<(usize, Pos2)>,
    items: bool,
    close: bool,
    /// Timeless XI, the Macros book: a tile right-clicked (edit it), New Macro, and the editor's buttons.
    edit: Option<usize>,
    new_macro: bool,
    save_macro: bool,
    delete_macro: bool,
    cancel_macro: bool,
}

pub fn draw(p: &mut Panels, w: &mut World) {
    let Some(mut st) = w.tl_bar.book else { return };
    if !hotbar::active(w) {
        return;
    }
    let (main, sub) = w.stats.as_ref().map_or((0, 0), |s| (s.main.0, s.sub.0));
    let jobs = book::ability_jobs();
    if !jobs.contains(&st.job) {
        st.job = if jobs.contains(&main) { main } else { jobs.first().copied().unwrap_or(1) };
    }
    st.book = st.book.min(BOOKS.len() - 1);
    let (chips, tiles) = page(p, w, &st, main, sub, &jobs);
    let m = p.m;
    let ctx = p.ctx.clone();
    let note = match (JOBS.get(main as usize), JOBS.get(sub as usize)) {
        (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => format!("{a} / {b}"),
        (Some(a), _) if !a.is_empty() => a.to_string(),
        _ => String::new(),
    };
    if w.tl_bar.preset_book.is_some() {
        preset_panel(p,w);
        return;
    }
    let mut open_presets=false;
    if w.tl_bar.assigning.is_some() {
        assign_panel(p,w);
        return;
    }
    let mut to_pad=w.tl_bar.actions_to_pad && w.tl_bar.cross;
    let mut place=None;
    let mut apply_layout=None;
    let mut mouse = Mouse::default();
    // Timeless XI: the macro editor's text is changed in place while the window draws.
    let mut edit = w.tl_bar.macro_edit.take();
    let uses = edit.as_ref().and_then(|e|e.was.as_deref()).map(|n|w.tl_bar.macro_uses(n));
    let mut learned = Vec::new();
    if st.book == 5 && edit.is_some() {
        for a in &book::data().abilities {
            if (a.job == main || a.job == sub) && book::has_ability(w,a.id) {
                let name = hotbar::name(w,&Slot::Ability{id:a.id,to:None});
                if !name.is_empty() { let self_only=hotbar::self_only(w,&Slot::Ability{id:a.id,to:None});
                    learned.push(("ja",name,self_only)); }
            }
        }
        for sp in &book::data().spells {
            if sp.levels.iter().any(|(j,_)| *j==main || *j==sub) && book::has_spell(w,sp.id) {
                let name = hotbar::name(w,&Slot::Spell{id:sp.id,to:None});
                if !name.is_empty() { learned.push(("ma",name,hotbar::self_only(w,&Slot::Spell{id:sp.id,to:None}))); }
            }
        }
        learned.sort_unstable();
        learned.dedup();
    }
    let choices: Vec<(&'static str, Option<(egui::TextureId, Rect)>)> = if st.book == 5 && edit.is_some() {
        super::super::timeless::icons::macro_choices().into_iter().map(|n| (n, m.timeless_icon(&ctx, n))).collect()
    } else {
        Vec::new()
    };
    p.panel_closable(
        "tl_actions",
        Some(Title {
            icon: Some("icons/abilities"),
            text: "Actions",
            note: (!note.is_empty()).then_some(note.as_str()),
            name: false,
        }),
        CELL.x * 10.0 + 24.0,
        |ui| {
            ui.horizontal_wrapped(|ui| {
                for (k, b) in BOOKS.iter().enumerate() {
                    if ui.selectable_label(k == st.book, RichText::new(*b).size(m.theme.ui)).pad_option(Actions,k == st.book) {
                        mouse.book = Some(k);
                    }
                }
            });
            if w.padx.used && edit.is_none() {
                let n=super::super::timeless::padx::names(w);
                ui.weak(format!("{}/{} Books    D-pad Move    Confirm Select    Cancel Back",n.lb,n.rb));
            }
            if main!=0 && main==w.tl_bar.job && edit.is_none() {
                ui.horizontal_wrapped(|ui|{
                    if w.tl_bar.cross {
                        ui.label("Assign to");
                        if ui.selectable_label(!to_pad,"Keyboard").pad_click(Actions){to_pad=false;}
                        if ui.selectable_label(to_pad,"Controller").pad_click(Actions){to_pad=true;}
                        ui.separator();
                    }
                    open_presets=ui.button("Presets").pad_click(Actions);
                    ui.menu_button(format!("Suggested for {}",hotbar::job_name(main)),|ui|{
                        ui.weak("Add one action to the next empty slot.");
                        let pad=w.tl_bar.pad.get(&main).cloned().unwrap_or_else(||hotbar::PadJob::from_bars(&w.tl_bar.bars));
                        let free=(0..16).find(|i|pad.get(i/8,i%8).is_none());
                        let suggestions=hotbar::choices(w,5);
                        let plan=w.tl_bar.layout_preview(&suggestions);
                        if !plan.is_empty(){
                            ui.menu_button("Preview starter layout",|ui|{
                                ui.weak("Only empty slots on visible, job-specific bars.");
                                for (bar,k,s) in &plan{
                                    ui.label(format!("Bar {} · Slot {}   {}",bar+1,k+1,hotbar::name(w,s)));
                                }
                                if ui.button(format!("Add {} actions",plan.len())).pad_click(Actions){
                                    apply_layout=Some(suggestions.clone());
                                    ui.close();
                                }
                            });
                        }
                        let keyboard=w.tl_bar.bars.iter().enumerate().any(|(i,row)|!w.tl_bar.shared_on[i] && !w.tl_bar.looks[i].protected && w.tl_bar.looks[i].show==0 && row.iter().any(Option::is_none));
                        if w.tl_bar.locked {ui.label("Unlock your hotbars to add actions.");}
                        egui::ScrollArea::vertical().max_height(260.).show(ui,|ui|{
                            for s in suggestions {
                                ui.push_id(format!("{s:?}"),|ui|ui.horizontal(|ui|{
                                    let kb=keyboard && w.tl_bar.layout_preview(std::slice::from_ref(&s)).is_empty();
                                    let bound=(0..16).any(|i|pad.get(i/8,i%8)==Some(&s));
                                    if ui.add_enabled(!w.tl_bar.locked && !kb && keyboard,egui::Button::new(if kb{"On bar"}else if keyboard{"+ Bar"}else{"Bar full"})).pad_click(Actions){
                                        place=Some((s.clone(),None));ui.close();
                                    }
                                    if ui.add_enabled(w.tl_bar.cross && !w.tl_bar.locked && !bound && free.is_some(),egui::Button::new(if !w.tl_bar.cross{"Pad off"}else if bound{"On pad"}else if free.is_some(){"+ Pad"}else{"Pad full"})).pad_click(Actions){
                                        place=Some((s.clone(),free));ui.close();
                                    }
                                    ui.label(hotbar::name(w,&s));
                                }));
                            }
                        });
                    });
                    if w.tl_bar.cross {
                        let keys=super::super::timeless::padx::names(w);
                        ui.weak(format!("Quick edit in the field · {} or {} + {} + slot",keys.lt,keys.rt,keys.view));
                    }
                });
            }
            if st.book == 0 {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    for (k, pg) in ABILITY_PAGES.iter().enumerate() {
                        let t = RichText::new(*pg).size(m.theme.small).color(m.theme.color("gold"));
                        if ui.selectable_label(k == st.page, t).pad_click(Actions) {
                            mouse.page = Some(k);
                        }
                    }
                });
            }
            ui.separator();
            if !chips.is_empty() && !(st.book==5 && edit.is_some()) {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    for (k, c) in chips.iter().enumerate() {
                        let mut t = RichText::new(&c.label).size(m.theme.small);
                        if c.mark {
                            t = t.color(m.theme.color("tp"));
                        }
                        if ui.selectable_label(c.on, t).pad_click(Actions) {
                            mouse.chip = Some(k);
                        }
                    }
                });
                ui.add_space(4.0);
            }
            match st.book {
                2 => item_book(ui, m, &mut mouse),
                5 => macro_book(ui, m, &st, &tiles, &mut edit, &choices, &learned, uses, &mut mouse),
                _ => {
                    egui::ScrollArea::vertical()
                        .id_salt(("tl book", st.book, st.page, st.job, st.weapon, st.magic))
                        .max_height(CELL.y * 6.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            if tiles.is_empty() {
                                let empty = if (st.book, st.page) == (0, 2) {
                                    "Summon an avatar to see its Blood Pacts."
                                } else {
                                    "Nothing here yet."
                                };
                                ui.label(RichText::new(empty).color(m.theme.color("muted")));
                            }
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(2.0, 4.0);
                                for (k, t) in tiles.iter().enumerate() {
                                    let (r, resp) = ui.allocate_exact_size(CELL, Sense::click_and_drag());
                                    tile(ui.painter(), m, r, t, resp.hovered());
                                    if resp.drag_started() {
                                        mouse.drag = Some(k);
                                    }
                                    if resp.pad_click(Actions) {
                                        mouse.add = Some(k);
                                    }
                                    if resp.hovered() {
                                        mouse.hover = Some((k, r.center_top()));
                                    }
                                }
                            });
                        });
                }
            }
            if st.book == 5 && edit.is_some() { return; }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if w.tl_bar.locked {"Unlock your hotbars to assign actions."}
                        else if to_pad {"Choose a tile, then choose its controller slot. Drag to place on a keyboard bar."}
                        else {"Select a tile for the next empty slot or drag it onto a bar. Lit actions are learned."})
                        .size(m.theme.small)
                        .color(m.theme.color("muted")),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").pad_click(Actions) {
                        mouse.close = true;
                    }
                });
            });
        },
    );
    if open_presets {
        w.tl_bar.note=None;
        w.tl_bar.preset_book=Some(hotbar::library::Library{tab:3,..Default::default()});
    }
    if w.tl_bar.cross && to_pad!=w.tl_bar.actions_to_pad {
        w.tl_bar.actions_to_pad=to_pad;
        w.tl_bar.save();
    }
    if let Some(layout)=apply_layout {w.tl_bar.add_layout(&layout);}
    if let Some((s,at))=place {
        if let Some(i)=at {hotbar::pad_put(w,i/8,i%8,Some(s));}
        else {w.tl_bar.add_layout(&[s]);}
    }
    if let Some(k) = mouse.book {
        st.book = k;
        w.sounds.push(crate::audio::Ui::Cursor as u32);
    }
    if let Some(k) = mouse.page {
        st.page = k;
        w.sounds.push(crate::audio::Ui::Cursor as u32);
    }
    if let Some(k) = mouse.chip {
        match (st.book, st.page) {
            (0, 0) => st.job = jobs.get(k).copied().unwrap_or(st.job),
            (0, 2) => st.pact = k,
            (0, _) => st.weapon = k,
            (1, _) => st.magic = k,
            (5, _) => st.macros = k,
            _ => {}
        }
        w.sounds.push(crate::audio::Ui::Cursor as u32);
    }
    if let Some(k) = mouse.drag
        && let Some(t) = tiles.get(k)
    {
        w.tl_bar.carry = Some(t.slot.clone());
    }
    if let Some(k) = mouse.add
        && let Some(t) = tiles.get(k)
    {
        if to_pad && !w.tl_bar.locked && w.tl_bar.job!=0 {
            w.tl_bar.pad_guard=None;
            w.tl_bar.pad_job();
            w.tl_bar.assigning=Some((t.slot.clone(),0));
        } else {add_next(w, t.slot.clone());}
    }
    if let Some((k, at)) = mouse.hover
        && w.tl_bar.carry.is_none()
        && let Some(t) = tiles.get(k)
    {
        let extra=hotbar::library::detail(w,&t.slot);
        let mut detail=t.body.clone();
        if !extra.is_empty(){detail.push_str(&format!("\n{extra}"));}
        m.tip_at(&ctx, at, &t.title, &detail);
    }
    if mouse.items {
        book::run_misc(w, "items");
    }
    // Timeless XI: the Macros book's editor.
    if mouse.new_macro {
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::unique("start macro"),true);
            d.remove::<String>(egui::Id::unique("macro builder").with("filter"));
        });
        edit = Some(hotbar::MacroEdit {
            def: hotbar::MacroDef { lines: vec![String::new()], ..Default::default() },
            ..Default::default()
        });
        w.sounds.push(crate::audio::Ui::Select as u32);
    }
    if let Some(k) = mouse.edit
        && let Some(Slot::Macro { name, lines, icon }) = tiles.get(k).map(|t| &t.slot)
    {
        // The player's own: changed in place; one from the game's set: a new macro of the player's from it.
        let def = hotbar::MacroDef { name: name.clone(), lines: lines.clone(), icon: icon.clone() };
        let was = (st.macros == 0).then(|| name.clone());
        edit = Some(hotbar::MacroEdit { was, def, note: None });
        w.sounds.push(crate::audio::Ui::Select as u32);
    }
    if mouse.cancel_macro {
        edit = None;
        w.sounds.push(crate::audio::Ui::Cancel as u32);
    }
    if mouse.delete_macro
        && let Some(e) = edit.take()
    {
        if let Some(was) = &e.was && !w.tl_bar.delete_macro(was) {
            edit = Some(hotbar::MacroEdit { note: Some("Backup or save failed. Macro kept.".into()), ..e });
            w.sounds.push(crate::audio::Ui::Error as u32);
        } else {
            w.sounds.push(crate::audio::Ui::Cancel as u32);
        }
    }
    if mouse.save_macro
        && let Some(mut e) = edit.take()
    {
        match w.tl_bar.save_macro(e.was.as_deref(), e.def.clone()) {
            Ok(()) => w.sounds.push(crate::audio::Ui::Select as u32),
            Err(why) => {
                e.note = Some(why.to_string());
                edit = Some(e);
                w.sounds.push(crate::audio::Ui::Error as u32);
            }
        }
    }
    if p.m.take_closed("tl_actions") {mouse.close=true;}
    w.tl_bar.macro_edit = edit;
    w.tl_bar.book = if mouse.close { None } else { Some(st) };
    if mouse.close {
        w.sounds.push(crate::audio::Ui::Cancel as u32);
    }
}

fn preset_panel(p: &mut Panels, w: &mut World) {
    use super::tlbar::library_ui::{self, Action};
    let Some(mut lib) = w.tl_bar.preset_book.take() else {
        return;
    };
    let mut result = None;
    let mut note = w.tl_bar.note.take();
    let mut back = false;
    p.panel_closable(
        "tl_actions",
        Some(Title {
            icon: Some("icons/abilities"),
            text: "Action presets",
            note: None,
            name: false,
        }),
        480.,
        |ui| {
            if lib.preview.is_none() {
                let names = super::super::timeless::padx::names(w);
                ui.weak(format!(
                    "{}/{} Preset    D-pad Move    Confirm Select    Cancel Back",
                    names.lb, names.rb
                ));
            }
            if w.tl_bar.locked {
                ui.label("Unlock your hotbars to load a preset.");
            }
            result = library_ui::draw(ui, w, &mut lib, &mut None, &mut note);
            if let Some(n) = &note {
                ui.label(n);
            }
            if lib.preview.is_none() {
                back = ui.button("Back to Actions").pad_click(Actions);
            }
        },
    );
    if let Some(action) = result {
        let outcome = if matches!(action, Action::Apply) {
            if let Some(data) = lib.preview.as_ref() {
                w.tl_bar.apply_layout(data, lib.scope).map(|n| {
                    lib.preview = None;
                    format!(
                        "{} applied · {n} slots changed. Undo from Backups.",
                        hotbar::library::NAMES[lib.preset]
                    )
                })
            } else {
                Err("Select a preset.".into())
            }
        } else {
            library_ui::apply(&mut w.tl_bar, action, &p.ctx)
        };
        note = Some(outcome.unwrap_or_else(|e| e));
    }
    w.tl_bar.note = note;
    if !p.m.take_closed("tl_actions") && !back {
        w.tl_bar.preset_book = Some(lib);
    }
}

/// Choose the destination visually. No trigger chords needed to edit a shortcut.
fn assign_panel(p: &mut Panels, w: &mut World) {
    let Some((action, view)) = w.tl_bar.assigning.clone() else {
        return;
    };
    let pad = w
        .tl_bar
        .pad
        .get(&w.tl_bar.job)
        .cloned()
        .unwrap_or_else(|| hotbar::PadJob::from_bars(&w.tl_bar.bars));
    let n = super::super::timeless::padx::names(w);
    let title = format!("Assign {}", hotbar::name(w, &action));
    let mut to = None;
    let mut back = false;
    let mut page = view;
    let mut set = pad.set;
    let labels = [
        n.lt.to_string(),
        n.rt.to_string(),
        format!("{} → {}", n.lt, n.rt),
        format!("{} → {}", n.rt, n.lt),
    ];
    let buttons = if n.ps {
        ["↑", "→", "↓", "←", "Triangle", "Circle", "Cross", "Square"]
    } else {
        ["↑", "→", "↓", "←", "Y", "B", "A", "X"]
    };
    p.panel_closable(
        "tl_actions",
        Some(Title {
            icon: Some("icons/abilities"),
            text: "Controller shortcut",
            note: None,
            name: false,
        }),
        CELL.x * 10. + 24.,
        |ui| {
            ui.strong(&title);
            ui.label(hotbar::library::detail(w, &action));
            ui.horizontal_wrapped(|ui| {
                ui.weak(format!("{}/{}", n.lb, n.rb));
                for (i, label) in labels.iter().enumerate() {
                    if ui
                        .selectable_label(i == view, label)
                        .pad_option(Actions, i == view)
                    {
                        page = i;
                    }
                }
            });
            if view < 2 {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Active set");
                    for i in 0..hotbar::PAD_SETS {
                        if ui
                            .selectable_label(i == pad.set, format!("{}", i + 1))
                            .pad_click(Actions)
                        {
                            set = i;
                        }
                    }
                });
            } else {
                let (first, next) = if view == 2 { (n.lt, n.rt) } else { (n.rt, n.lt) };
                ui.label(format!("Hold {first}, then {next}. Shared across all four sets for this job."));
            }
            ui.separator();
            for i in 0..4 {
                ui.horizontal(|ui| {
                    for k in [i, i + 4] {
                        let current = pad.get(view, k);
                        let label = match current {
                            Some(Slot::Command { .. }) => "Command".into(),
                            Some(s) => hotbar::name(w, s),
                            None => "Empty".into(),
                        };
                        let armed =
                            w.tl_bar.pending_pad_change(view, k) == Some(&Some(action.clone()));
                        let text = if armed {
                            format!("{}   Confirm replacement", buttons[k])
                        } else {
                            format!("{}   {label}", buttons[k])
                        };
                        let button = egui::Button::new(text).wrap().min_size(vec2(280., 36.));
                        if ui
                            .push_id((view, set, k), |ui| ui.add(button).pad_click(Actions))
                            .inner
                        {
                            to = Some(k);
                        }
                    }
                });
            }
            ui.separator();
            if view < 2 {
                ui.label(format!("In combat, hold {} and press the assigned button.", labels[view]));
            }
            ui.label("Select once to assign. Confirm twice to replace.");
            if let Some((message, t)) = &w.tl_bar.pad_note
                && t.elapsed().as_secs() < 3
            {
                ui.label(message);
            }
            back = ui.button("Back to Actions").pad_click(Actions);
        },
    );
    if back || p.m.take_closed("tl_actions") || w.tl_bar.locked {
        w.tl_bar.assigning = None;
        w.tl_bar.pad_guard = None;
    } else if page != view || set != pad.set {
        if set != pad.set {
            w.tl_bar.select_pad_set(set);
        }
        w.tl_bar.assigning = Some((action, page));
        w.tl_bar.pad_guard = None;
    } else if let Some(k) = to
        && hotbar::pad_put(w, view, k, Some(action))
    {
        w.tl_bar.assigning = None;
    }
}

/// A tile clicked (or an item row): onto the first empty slot, which glints. Locked or full: the error sound and a line.
pub(super) fn add_next(w: &mut World, s: Slot) {
    if w.tl_bar.locked {
        w.sounds.push(crate::audio::Ui::Error as u32);
        return;
    }
    match w.tl_bar.add_next(s) {
        Some((b, k)) => {
            w.tl_bar.ready_at[b][k] = Some(std::time::Instant::now());
            w.sounds.push(crate::audio::Ui::Select as u32);
        }
        None => w.sounds.push(crate::audio::Ui::Error as u32),
    }
}

/// The Item Book: how items get on the bars, and a button for the Items list.
fn item_book(ui: &mut egui::Ui, m: &super::Modern, mouse: &mut Mouse) {
    ui.add_space(8.0);
    ui.label(
        RichText::new("Items go on the hotbar straight from your inventory.")
            .size(m.theme.ui)
            .color(m.theme.color("text")),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new(
            "Open your Items list, then drag any usable item (food, medicine, scrolls, usable gear) onto a hotbar slot. \
             The slot shows how many you carry and uses one on yourself when pressed.",
        )
        .size(m.theme.small)
        .color(m.theme.color("muted")),
    );
    ui.add_space(8.0);
    if ui.button("Open Items").pad_click(Actions) {
        mouse.items = true;
    }
    ui.add_space(8.0);
}

/// A tile: frame, icon (dimmed when not learned), caption under it.
fn tile(painter: &egui::Painter, m: &super::Modern, r: Rect, t: &Tile, hovered: bool) {
    let ir = Rect::from_min_size(pos2(r.center().x - TILE / 2.0, r.min.y + 2.0), vec2(TILE, TILE));
    painter.rect_filled(ir.expand(2.0), CornerRadius::same(6), m.theme.color("charcoal"));
    let tint = if t.have { Color32::WHITE } else { Color32::from_gray(95) };
    match t.icon {
        Some((tex, uv)) if plate(&t.slot).is_some() => {
            let c = m.theme.color(plate(&t.slot).unwrap_or("focus"));
            painter.rect_filled(ir, CornerRadius::same(4), c.gamma_multiply(0.4));
            painter.image(tex, ir.shrink(5.0), uv, tint);
        }
        Some((tex, uv)) => {
            painter.image(tex, ir, uv, tint);
        }
        None => glyph(m, painter, ir, &t.slot),
    }
    let edge =
        if hovered { Stroke::new(1.6, m.theme.color("focus")) } else { Stroke::new(1.0, m.theme.color("bronze")) };
    painter.rect_stroke(ir.expand(2.0), CornerRadius::same(6), edge, egui::StrokeKind::Inside);
    let col = if t.have { m.theme.color("text") } else { m.theme.color("muted") };
    let caption: String = t.caption.chars().take(10).collect();
    outlined(painter, pos2(r.center().x, ir.max.y + 4.0), Align2::CENTER_TOP, &caption, 11.0, col);
}

/// The page's selector chips and tiles.
fn page(p: &Panels, w: &World, st: &BookState, main: u8, sub: u8, jobs: &[u8]) -> (Vec<Chip>, Vec<Tile>) {
    let mut chips = Vec::new();
    let mut tiles = Vec::new();
    let named = |s: &Slot| hotbar::name(w, s);
    match (st.book, st.page) {
        (0, 0) => {
            for &j in jobs {
                chips.push(Chip { label: JOBS[j as usize].to_string(), on: j == st.job, mark: j == main || j == sub });
            }
            for a in book::job_abilities(st.job) {
                let s = Slot::Ability { id: a.id, to: None };
                let title = named(&s);
                if title.is_empty() {
                    continue;
                }
                let recast = crate::dat::recasts::ability(a.id).map(recast_text).unwrap_or_default();
                let body = format!(
                    "{}{recast}\nClick to add, or drag onto a slot.",
                    book::levels_text(&book::ability_levels(a.id))
                );
                tiles.push(Tile {
                    icon: icon(p, w, &s),
                    caption: format!("Lv. {}", a.level),
                    have: book::has_ability(w, a.id),
                    title,
                    body,
                    slot: s,
                });
            }
        }
        (0, 2) => {
            // The Blood Pacts of the avatar we have out (the game's lists hold only its pacts).
            let acts = w.actions.as_ref();
            for (k, ty) in book::PACTS.iter().enumerate() {
                // The list's name: the Pet Commands row that opens it ("Blood Pact: Rage").
                let label = acts
                    .and_then(|a| a.abilities.iter().position(|x| x.kind == 2 && x.sub as u16 == *ty))
                    .map(|i| super::super::magic::ability_name(w, i as u16))
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| if k == 0 { "Rage".into() } else { "Ward".into() });
                chips.push(Chip { label, on: k == st.pact, mark: false });
            }
            let ty = book::PACTS[st.pact.min(book::PACTS.len() - 1)];
            if let Some(a) = acts {
                for i in super::super::magic::ability_rows(w, ty) {
                    let Some(x) = a.abilities.get(i as usize) else { continue };
                    let s = Slot::Ability { id: x.id, to: None };
                    let title = named(&s);
                    if title.is_empty() {
                        continue;
                    }
                    let cost = if x.cost > 0 { format!("{} MP", x.cost) } else { String::new() };
                    tiles.push(Tile {
                        icon: icon(p, w, &s),
                        caption: cost.clone(),
                        have: hotbar::usable(w, &s) || hotbar::why(w, &s) != Some(hotbar::Why::Learn),
                        title,
                        body: format!("{cost}\nClick to add, or drag onto a slot."),
                        slot: s,
                    });
                }
            }
        }
        (0, _) => {
            for (k, (_, label)) in WEAPONS.iter().enumerate() {
                chips.push(Chip { label: label.to_string(), on: k == st.weapon, mark: false });
            }
            let weapon = WEAPONS[st.weapon.min(WEAPONS.len() - 1)].1;
            for ws in book::weapon_skills(st.weapon) {
                let s = Slot::Ability { id: ws.id, to: None };
                let title = named(&s);
                if title.is_empty() {
                    continue;
                }
                let who = if ws.jobs.is_empty() {
                    format!("Any job that can use a {}", weapon.to_lowercase())
                } else {
                    ws.jobs.iter().map(|j| JOBS[*j as usize]).collect::<Vec<_>>().join(", ")
                };
                let quest = if ws.quest { "\nLearned through a quest." } else { "" };
                tiles.push(Tile {
                    icon: icon(p, w, &s),
                    caption: format!("{}", ws.skill),
                    have: book::has_ability(w, ws.id),
                    title,
                    body: format!("{weapon} skill {}\n{who}{quest}\nClick to add, or drag onto a slot.", ws.skill),
                    slot: s,
                });
            }
        }
        (1, _) => {
            for (k, (_, label)) in MAGIC.iter().enumerate() {
                chips.push(Chip { label: label.to_string(), on: k == st.magic, mark: false });
            }
            let ty = MAGIC[st.magic.min(MAGIC.len() - 1)].0;
            for sp in book::spells_of(w, ty) {
                let s = Slot::Spell { id: sp.id, to: None };
                let title = named(&s);
                if title.is_empty() {
                    continue;
                }
                // The caption: our main job's level, else the sub job's, else the lowest.
                let pick = sp
                    .levels
                    .iter()
                    .find(|(j, _)| *j == main)
                    .or_else(|| sp.levels.iter().find(|(j, _)| *j == sub))
                    .or_else(|| sp.levels.iter().min_by_key(|(_, l)| *l));
                let caption = match pick {
                    Some((j, l)) if *j == main || *j == sub => format!("Lv. {l}"),
                    Some((j, l)) => format!("{} {l}", JOBS[*j as usize]),
                    None => String::new(),
                };
                tiles.push(Tile {
                    icon: icon(p, w, &s),
                    caption,
                    have: book::has_spell(w, sp.id),
                    title,
                    body: format!("{}\nClick to add, or drag onto a slot.", book::levels_text(&sp.levels)),
                    slot: s,
                });
            }
        }
        (3, _) => {
            for misc in &book::MISC {
                let s = if misc.key == "attack" { Slot::Attack } else { Slot::Misc { key: misc.key.to_string() } };
                tiles.push(Tile {
                    icon: icon(p, w, &s),
                    caption: misc.label.to_string(),
                    have: true,
                    title: misc.label.to_string(),
                    body: format!("{}\nClick to add, or drag onto a slot.", misc.help),
                    slot: s,
                });
            }
        }
        (4, _) => {
            for s in hotbar::choices(w, 4) {
                let title = named(&s);
                let caption = match &s {
                    Slot::Command { line } => {
                        line.trim_start_matches('/').split_whitespace().next().unwrap_or("").to_string()
                    }
                    _ => title.clone(),
                };
                tiles.push(Tile {
                    icon: icon(p, w, &s),
                    caption,
                    have: true,
                    body: "Runs as if typed in the chat line. Commands you type in chat show here too.\nClick to add, or drag onto a slot."
                        .to_string(),
                    title,
                    slot: s,
                });
            }
        }
        (5, _) => {
            // Timeless XI: the player's macros, or the game's macro set now (to put on a bar or copy into a new one).
            let set = w.macros.as_ref().map(|m| format!("Game Set: {} · {}", m.book_title(m.book), m.set + 1));
            chips.push(Chip { label: "My Macros".into(), on: st.macros == 0, mark: false });
            chips.push(Chip { label: set.unwrap_or_else(|| "Game Set".into()), on: st.macros == 1, mark: false });
            let defs: Vec<hotbar::MacroDef> = if st.macros == 0 {
                w.tl_bar.macros.clone()
            } else {
                w.macros
                    .as_ref()
                    .map(|m| {
                        m.recs
                            .iter()
                            .filter(|r| !r.is_empty())
                            .map(|r| hotbar::MacroDef {
                                name: r.title(),
                                lines: (0..6)
                                    .map(|k| crate::dat::font::decode_sjis(r.line(k)))
                                    .take_while(|l| !l.is_empty())
                                    .collect(),
                                icon: None,
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            };
            for d in defs {
                let s = d.slot();
                let lines = d.lines.join("\n");
                tiles.push(Tile {
                    icon: icon(p, w, &s),
                    caption: d.name.clone(),
                    have: true,
                    title: d.name.clone(),
                    body: format!(
                        "{lines}\nClick to add, drag onto a slot, right-click to {}.",
                        if st.macros == 0 { "edit" } else { "copy into a macro of yours" }
                    ),
                    slot: s,
                });
            }
        }
        _ => {}
    }
    (chips, tiles)
}

// Timeless XI: the Macros book. Tiles of the player's macros (or the game's set now) as the other books', a New
// Macro button, and the editor: a name, six lines (the game's macro syntax: /wait n, <wait n>, // notes), an icon.
// Validate the entire paste before writing anything. Never truncate commands
// or replace an existing line when pasting a macro from the clipboard.
fn paste_macro(lines: &mut [String], start: usize, text: &str) -> Result<usize, &'static str> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let block: Vec<_> = text.trim_end_matches('\n').lines().collect();
    if block.is_empty() || block.len() > lines.len().saturating_sub(start) {
        return Err("Paste into enough blank lines. A macro holds six lines.");
    }
    if block.iter().any(|line| line.chars().count() > hotbar::MACRO_LINE) {
        return Err("A pasted line exceeds 60 characters. Nothing changed.");
    }
    let dst = &mut lines[start..start + block.len()];
    if dst.iter().any(|line| !line.trim().is_empty()) {
        return Err("Paste into blank lines to keep the existing commands.");
    }
    for (line, value) in dst.iter_mut().zip(block) {
        *line = value.to_owned();
    }
    Ok(start + dst.len() - 1)
}

#[cfg(test)]
mod macro_paste_tests {
    use super::paste_macro;
    #[test]
    fn windows_paste_preserves_internal_spaces_and_blank_lines() {
        let mut rows = vec![String::new(); 6];
        assert_eq!(paste_macro(&mut rows, 2, "/echo One\r\n\r\n/wait 3\r\n"), Ok(4));
        assert_eq!(&rows[2..5], ["/echo One", "", "/wait 3"]);
    }
    #[test]
    fn never_partially_replaces_a_macro() {
        let mut rows = vec![String::new(); 6];
        rows[2] = "/echo Keep".into();
        let before = rows.clone();
        let long = format!("a\n{}", "x".repeat(61));
        for (i, block) in [(1, "a\nb"), (5, "a\nb"), (0, "\n"), (0, long.as_str())] {
            assert!(paste_macro(&mut rows, i, block).is_err());
            assert_eq!(rows, before);
        }
    }
}

fn macro_book(
    ui: &mut egui::Ui,
    m: &super::Modern,
    st: &BookState,
    tiles: &[Tile],
    edit: &mut Option<hotbar::MacroEdit>,
    choices: &[(&'static str, Option<(egui::TextureId, Rect)>)],
    learned: &[(&str, String, bool)],
    uses: Option<usize>,
    mouse: &mut Mouse,
) {
    if edit.is_none() {
        ui.horizontal(|ui| {
            if ui.button("New Macro").pad_click(Actions) {
                mouse.new_macro = true;
            }
            ui.label(
                RichText::new(if st.macros == 0 {
                    "Right-click a macro to change it."
                } else {
                    "The game's macros (Macro palette). Right-click one to make it a macro of yours."
                })
                .size(m.theme.small)
                .color(m.theme.color("muted")),
            );
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .id_salt(("tl macros", st.macros))
            .max_height(CELL.y * if edit.is_some() { 2.0 } else { 5.0 })
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if tiles.is_empty() {
                    let empty = if st.macros == 0 {
                        "No macros yet: press New Macro to write one."
                    } else {
                        "This set is empty."
                    };
                    ui.label(RichText::new(empty).color(m.theme.color("muted")));
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(2.0, 4.0);
                    for (k, t) in tiles.iter().enumerate() {
                        let (r, resp) = ui.allocate_exact_size(CELL, Sense::click_and_drag());
                        tile(ui.painter(), m, r, t, resp.hovered());
                        if resp.drag_started() {
                            mouse.drag = Some(k);
                        }
                        if resp.pad_click(Actions) {
                            mouse.add = Some(k);
                        }
                        if resp.secondary_clicked() {
                            mouse.edit = Some(k);
                        }
                        if resp.hovered() {
                            mouse.hover = Some((k, r.center_top()));
                        }
                    }
                });
            });
    }
    let Some(e) = edit.as_mut() else { return };
    ui.separator();
    let title = if e.was.is_some() { "Change Macro" } else { "New Macro" };
    let silver = m.theme.color("gold");
    let blue = m.theme.color("focus");
    let muted = m.theme.color("muted");
    e.def.lines.resize(hotbar::MACRO_LINES, String::new());
    if let Some(n)=uses {
        ui.label(format!("Save updates matching slots across jobs ({n}). Delete keeps slot copies."));
    }
    let used = e.def.lines.iter().filter(|l| !l.trim().is_empty()).count();
    let name_id = egui::Id::unique("actions macro name");
    let line_id = |i: usize| egui::Id::unique(("actions macro line", i));
    let shortcut = ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));
    // A single-line TextEdit consumes Enter and drops focus. Handle it once
    // before drawing any rows so the same event cannot skip the next line.
    let focus = ui.memory(|m| m.focused());
    let current = (0..hotbar::MACRO_LINES).find(|&k| focus == Some(line_id(k)));
    if let Some(k) = current {
        let paste = ui.input_mut(|i| {
            let pos = i
                .events
                .iter()
                .position(|ev| matches!(ev, egui::Event::Paste(s) if s.contains(['\r','\n'])))?;
            match i.events.remove(pos) {
                egui::Event::Paste(text) => Some(text),
                _ => None,
            }
        });
        if let Some(text) = paste {
            match paste_macro(&mut e.def.lines, k, &text) {
                Ok(last) => {
                    e.note = None;
                    ui.memory_mut(|m| m.request_focus(line_id(last)));
                }
                Err(message) => e.note = Some(message.to_owned()),
            }
        }
    }
    let next =
        if focus == Some(name_id) { Some(0) } else { current.map(|k| (k + 1).min(hotbar::MACRO_LINES - 1)) };
    if let Some(k) = next {
        if !shortcut && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
            ui.memory_mut(|m| m.request_focus(line_id(k)));
        }
    }
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        mouse.cancel_macro = true;
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(m.theme.ui + 3.).color(silver));
        ui.add_space(8.);
        ui.label(RichText::new(format!("{used} / 6 lines")).color(blue));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let r = ui.add(
                egui::TextEdit::singleline(&mut e.def.name)
                    .id(name_id)
                    .char_limit(hotbar::MACRO_NAME)
                    .hint_text("Name your macro")
                    .desired_width(215.),
            );
            if ui.data_mut(|d| d.remove_temp::<bool>(egui::Id::unique("start macro"))).is_some() {
                r.request_focus();
            }
            if r.changed() {
                e.note = None;
            }
        });
    });
    let mut active = None;
    for (k, l) in e.def.lines.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.colored_label(blue, format!("{:02}", k + 1));
            let r = ui.add(
                egui::TextEdit::singleline(l)
                    .id(line_id(k))
                    .char_limit(hotbar::MACRO_LINE)
                    .hint_text(if k == 0 { "Type a command or choose an action below" } else { "" })
                    .desired_width(CELL.x * 10. - 110.),
            );
            if r.changed() {
                e.note = None;
            }
            if r.has_focus() {
                active = Some(k);
            }
            ui.colored_label(
                if l.chars().count() == hotbar::MACRO_LINE { m.theme.color("tp") } else { muted },
                format!("{}/60", l.chars().count()),
            );
        });
    }
    let id = egui::Id::unique("macro builder");
    let mut target = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(0).min(3);
    let mut query = ui.data(|d| d.get_temp::<String>(id.with("filter"))).unwrap_or_default();
    let mut insert = None;
    let targets = ["<t>", "<me>", "<stpc>", "<stnpc>"];
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(blue, "Add a line");
        for (i, t) in ["Target", "Self", "Pick player", "Pick NPC"].iter().enumerate() {
            ui.selectable_value(&mut target, i, *t);
        }
        if ui.button("Wait 3s").clicked() {
            insert = Some("/wait 3".to_owned());
        }
        if ui.button("Attack").clicked() {
            insert = Some("/attack <t>".to_owned());
        }
    });
    ui.horizontal(|ui| {
        let search = id.with("action");
        let accept = focus == Some(search)
            && !shortcut
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        ui.add(
            egui::TextEdit::singleline(&mut query)
                .id(search)
                .hint_text("Find learned action")
                .char_limit(40)
                .desired_width(153.),
        );
        let q = query.trim().to_lowercase();
        let hits: Vec<_> = learned.iter().filter(|(_, n, _)| n.to_lowercase().contains(&q)).collect();
        let exact = hits.iter().position(|(_, n, _)| n.to_lowercase() == q);
        let pick = exact.filter(|_| hits.iter().filter(|(_,n,_)|n.to_lowercase()==q).count()==1).or_else(|| (hits.len() == 1).then_some(0));
        if accept && (q.is_empty() || pick.is_none()) {
            e.note = Some(
                if hits.is_empty() { "No learned action matches." } else { "Type more or select an action." }
                    .into(),
            );
        }
        egui::ScrollArea::horizontal().id_salt("macro actions").max_width(420.).show(ui, |ui| {
            ui.horizontal(|ui| {
                let mut any = false;
                for (index, (cmd, n, self_only)) in hits.into_iter().enumerate() {
                    any = true;
                    let line =
                        format!("/{} \"{}\" {}", cmd, n, if *self_only { "<me>" } else { targets[target] });
                    if ui.button(n.as_str()).on_hover_text(&line).clicked()
                        || (accept && !q.is_empty() && pick == Some(index))
                    {
                        insert = Some(line);
                    }
                }
                if !any {
                    ui.weak("No match for these jobs");
                }
            });
        });
    });
    if insert.is_some() && e.def.lines.iter().any(|l| l.trim().is_empty()) {
        query.clear();
    }
    ui.data_mut(|d| {
        d.insert_temp(id, target);
        d.insert_temp(id.with("filter"), query);
    });
    if let Some(line) = insert {
        if let Some(k) = e.def.lines.iter().position(|l| l.trim().is_empty()) {
            e.def.lines[k] = line;
            e.note = None;
            ui.memory_mut(|m| m.request_focus(line_id(k)));
        } else {
            e.note = Some("All six lines are in use.".to_owned());
        }
    }
    let hint = active.map(|k| e.def.lines[k].trim()).unwrap_or("");
    let tip = if focus == Some(id.with("action")) {
        "Enter adds a unique match to the first blank line."
    } else if hint.matches('"').count() % 2 == 1 {
        "Check the closing quote around the action name."
    } else if hint.starts_with("//") {
        "This line is a note. It won’t run."
    } else if !hint.is_empty() && !hint.starts_with('/') {
        "Start a command with / or a note with //."
    } else if hint.starts_with("/wait") {
        "Use /wait 3 for a three-second pause."
    } else {
        "Enter moves down. Paste several commands into blank lines."
    };
    ui.colored_label(muted, tip);
    ui.label(RichText::new("Icon").size(m.theme.small));
    egui::ScrollArea::vertical().id_salt("tl macro icons").max_height(70.0).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            let cur = e.def.icon.clone().unwrap_or_else(|| hotbar::MACRO_ICON.to_string());
            for (name, tex) in choices {
                let (r, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
                if let Some((t, uv)) = tex {
                    ui.painter().image(*t, r.shrink(1.0), *uv, Color32::WHITE);
                }
                let edge = if *name == cur.as_str() {
                    Stroke::new(2.0, m.theme.color("tp"))
                } else if resp.hovered() {
                    Stroke::new(1.4, m.theme.color("focus"))
                } else {
                    Stroke::new(1.0, m.theme.color("bronze"))
                };
                ui.painter().rect_stroke(r, CornerRadius::same(4), edge, egui::StrokeKind::Inside);
                if resp.clicked() {
                    e.def.icon = Some(name.to_string());
                }
            }
        });
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button("Save macro").on_hover_text("Ctrl+Enter").clicked() || shortcut {
            mouse.save_macro = true;
        }
        if e.was.is_some() && ui.button("Make a copy").on_hover_text("Edit a copy. Original shortcuts stay linked to the original macro.").clicked(){
            e.was=None;
            e.def.name.clear();
            e.note=Some("Give the copy a new name.".into());
            ui.memory_mut(|mem|mem.request_focus(name_id));
        }
        if e.was.is_some()
            && ui
                .button(if e.note.as_deref() == Some("Delete this macro?") {
                    "Confirm delete"
                } else {
                    "Delete"
                })
                .clicked()
        {
            if e.note.as_deref() == Some("Delete this macro?") {
                mouse.delete_macro = true;
            } else {
                e.note = Some("Delete this macro?".into());
            }
        }
        if ui.button("Cancel").clicked() {
            mouse.cancel_macro = true;
        }
        if let Some(n) = &e.note {
            ui.label(RichText::new(n).size(m.theme.small).color(m.theme.color("hp")));
        }
    });
}

fn recast_text(secs: u32) -> String {
    match secs {
        0 => String::new(),
        s if s >= 3600 => format!("\nRecast {} h", s / 3600),
        s if s >= 60 && s % 60 == 0 => format!("\nRecast {} min", s / 60),
        s if s >= 60 => format!("\nRecast {}:{:02}", s / 60, s % 60),
        s => format!("\nRecast {s} s"),
    }
}
