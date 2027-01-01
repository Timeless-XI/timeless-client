//! Timeless XI: the mission tracker (owner 2026-12-12): a small panel with the current step of one storyline
//! (client/timeless/mguide.rs has the steps from the server). The storyline's name with arrows to switch between the
//! ones the player is on, the mission's name, "Step 2 of 4", the step's line, and where it leads: marked on the map
//! when it is in this zone, else the zone to travel to. A finished step shows as done for a moment before the next.
//! Moved like any panel; off in Config (Mission Tracker).

use super::super::World;
use super::super::journal;
use super::super::timeless::mguide::{self, Step};
use super::{Panels, Show};
use egui::{Color32, Pos2, Sense, Shape, Stroke, vec2};

/// The map pin's colour: amber, apart from the waypoint's gold.
pub(super) const PIN: Color32 = Color32::from_rgb(0xff, 0xa8, 0x3a);

/// The step the tracker follows: the chosen storyline's, else the nation's, else the first.
pub(super) fn tracked(w: &World) -> Option<&Step> {
    let g = &w.mguide;
    g.tracked
        .and_then(|l| g.of(l))
        .or_else(|| g.of(w.journal.nation))
        .or_else(|| g.steps.first())
}

/// The mission's name from the game's own log (the nation's "between missions" has none).
pub(super) fn mapped(w: &World) -> Option<&Step> {
    if !w.island_guide_hidden && crate::gullwatch::online::name(w.pos_zone.into()).is_some() {
        // Await this zone's objective instead of briefly showing a mainland mission.
        return w.island_step.as_ref().filter(|s| s.zone == w.pos_zone);
    }
    w.tlmap.book.route.as_ref().or_else(|| tracked(w))
}

pub(super) fn mission_name(w: &World, s: &Step) -> String {
    if s.log == 250 {
        return String::new();
    }
    if s.mission == mguide::NONE {
        return "Your next mission".into();
    }
    let Some(clog) = mguide::client_log(s.log) else { return String::new() };
    let Some(f) = w.logs.as_ref().and_then(|l| l.missions.get(clog)) else { return String::new() };
    journal::current(&w.journal, clog, f)
        .ok()
        .and_then(|i| f.entries.get(i))
        .map_or(String::new(), |e| journal::indent(&e.name).0.trim_start_matches('+').to_string())
}

/// The tracked step's pin on our maps: where it stands in our zone (the NPC's live place when we see it), or from
/// another zone the exit toward the step's zone (`exit_to`: the immediate neighbor), any number of zones away on foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pin {
    pub x: f32,
    pub z: f32,
    pub exit_to: Option<u16>,
}

pub(super) fn pin(w: &World) -> Option<Pin> {
    let s = mapped(w)?;
    if !w.mguide_on || s.zone == 0 {
        return None;
    }
    if s.zone != w.pos_zone {
        let (x, z, hop) = super::tlmap::exit_toward(w, s.zone)?;
        return Some(Pin { x, z, exit_to: Some(hop) });
    }
    if let Some(e) = w.entities.get(&s.npc).filter(|_| s.npc != 0) {
        return Some(Pin { x: e.pos.x, z: e.pos.z, exit_to: None });
    }
    s.at.map(|(x, z)| Pin { x, z, exit_to: None })
}

/// The map square ("(F-7)") of a step's place, from the zone's map data (any zone).
pub(super) fn grid(p: &Panels, s: &Step) -> Option<String> {
    let (x, z) = s.at?;
    let gu = p.gu?;
    if let Some(k)=super::field_journal::objective_key(s.zone,x,z) {
        let r=super::super::map::Region::find_key(gu.map_regions(),s.zone,u8::try_from(k).ok()?)?;
        return super::super::map::Region::grid_at(&[r],s.zone,x,z);
    }
    super::super::map::Region::grid_at(gu.map_regions(), s.zone, x, z)
}

/// Between missions the server picks a guard by city, sending only floored coordinates
/// outside that city when available. Only name guards from mission_guide_places.lua.
pub(super) fn guard(s: &Step) -> Option<&'static str> {
    if s.mission != mguide::NONE || !s.text.contains("gate guard") {
        return None;
    }
    // The default gate objective can arrive without remote coordinates.
    // A city with one mission guard is unambiguous. For two, require a position.
    match s.zone {
        230 => match s.at {
            Some((x, _)) if x > 90.0 => Some("Ambrotien"),
            Some((x, _)) if x < -110.0 => Some("Endracion"),
            _ => None,
        },
        231 => Some("Grilau"),
        234 => Some("Rashid"),
        235 => Some("Cleades"),
        236 => Some("Argus"),
        237 => Some("Malduc"),
        238 => Some("Mokyokyo"),
        239 => Some("Zokima-Rokima"),
        240 => Some("Janshura-Rashura"),
        241 => Some("Rakoh Buuma"),
        _ => None,
    }
}

pub(super) fn objective(w: &World, s: &Step) -> String {
    if let Some(name) = guard(s)
        && let Some(zone) = w.names.as_ref().and_then(|n| crate::dat::names::NameSource::place(&**n, s.zone as u32))
        && !zone.is_empty()
    {
        return format!("Ask {name} in {zone} for your next mission. If none is offered, earn more rank first.");
    }
    s.text.clone()
}

/// The step's line with its map square after the zone's name where the line names it ("in Kazham (F-7)"), else at
/// the end; and the square alone (the tracker's place row shows it too).
pub(super) fn step_line(p: &Panels, w: &World, s: &Step) -> (String, Option<String>) {
    let text = if s.text.is_empty() { "See the mission's description in the Missions log.".to_string() } else { objective(w, s) };
    let Some(g) = grid(p, s) else { return (text, None) };
    let zone = super::tlmap::zone_name(p, w, s.zone);
    let line = with_square(&text, &zone, &g);
    (line, Some(g))
}

/// The square after the zone's name where the line names it, else before the closing period.
fn with_square(text: &str, zone: &str, g: &str) -> String {
    match (!zone.is_empty()).then(|| text.find(zone)).flatten() {
        Some(at) => {
            let end = at + zone.len();
            format!("{} {}{}", &text[..end], g, &text[end..])
        }
        None => match text.strip_suffix('.') {
            Some(t) => format!("{t} {g}."),
            None => format!("{text} {g}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::with_square;

    #[test]
    fn guard_follows_the_server_pin() {
        let mut step = super::Step {
            mission: super::mguide::NONE,
            zone: 236,
            at: Some((132.0, -3.0)),
            text: "Ask a gate guard in Bastok for your next mission.".into(),
            ..Default::default()
        };
        assert_eq!(super::guard(&step), Some("Argus"));
        step.at = None;
        assert_eq!(super::guard(&step), Some("Argus"));
        step.zone = 230;
        assert_eq!(super::guard(&step), None);
        step.zone = 234;
        step.at = Some((-9.0, -124.0));
        assert_eq!(super::guard(&step), Some("Rashid"));
        step.mission = 1;
        assert_eq!(super::guard(&step), None);
    }

    #[test]
    fn square_follows_the_zone() {
        assert_eq!(with_square("Talk to Jakoh Wahcondalo in Kazham.", "Kazham", "(F-7)"), "Talk to Jakoh Wahcondalo in Kazham (F-7).");
        assert_eq!(with_square("Open the door marked on your map.", "Norg", "(G-8)"), "Open the door marked on your map (G-8).");
        assert_eq!(with_square("Search the mark", "", "(A-1)"), "Search the mark (A-1)");
    }
}

/// The pin's mark: an amber diamond with a dark edge.
pub(super) fn mark(p: &egui::Painter, c: Pos2, r: f32) {
    let pts = vec![c + vec2(0.0, -r), c + vec2(r * 0.8, 0.0), c + vec2(0.0, r), c + vec2(-r * 0.8, 0.0)];
    p.add(Shape::convex_polygon(pts, PIN, Stroke::new(1.5, Color32::from_black_alpha(200))));
    p.circle_filled(c, r * 0.22, Color32::from_black_alpha(190));
}

pub(super) fn draw(p: &mut Panels, w: &mut World) {
    if !w.timeless || !w.mguide_on || !w.in_scene() {
        return;
    }
    let active = mapped(w).cloned();
    let step=active.clone().unwrap_or_default();
    let logs: Vec<u8> = w.mguide.steps.iter().map(|s| s.log).collect();
    let name = mission_name(w, &step);
    let here = step.zone != 0 && step.zone == w.pos_zone;
    let marker = pin(w);
    let pinned = marker.is_some();
    let exit = marker.and_then(|pin| pin.exit_to).map(|z| super::tlmap::zone_name(p, w, z));
    let mut stop = false;
    let mut show_route = false;
    let go = (step.zone != 0 && !here).then(|| super::tlmap::zone_name(p, w, step.zone));
    let (line, square) = step_line(p, w, &step);
    let number = if step.number.is_empty() { mguide::storyline(step.log).to_string() } else { step.number.clone() };
    // A step just finished: shown done for a moment.
    let done = w
        .mguide
        .done
        .as_ref()
        .filter(|(d, at)| d.log == step.log && at.elapsed().as_secs_f32() < mguide::FLASH)
        .map(|(d, _)| d.clone());
    let m = p.m;
    let (gold, text, muted, focus) = (m.theme.color("gold"), m.theme.color("text"), m.theme.color("muted"), m.theme.color("focus"));
    let mut switch: Option<i32> = None;
    p.show("tl_mission", Show { size: vec2(270.0, 0.0), frame: "window_normal", ..Default::default() }, |ui, _| {
        ui.set_width(262.0);
        super::field_journal::memory::sidebar(ui,w,|ui|{
        if active.is_none(){ui.weak("Choose a goal in the Journal.");return;}
        // The storyline, with arrows when there is more than one.
        ui.horizontal(|ui| {
            let many = step.log < 250 && logs.len() > 1;
            if many && arrow_button(ui, false, muted) {
                switch = Some(-1);
            }
            ui.label(egui::RichText::new(&number).size(m.theme.small).color(muted));
            if many && arrow_button(ui, true, muted) {
                switch = Some(1);
            }
            if step.steps > 0 && step.step > 0 {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("Step {} of {}", step.step, step.steps)).size(m.theme.small).color(muted));
                });
            }
        });
        if !name.is_empty() {
            ui.label(egui::RichText::new(&name).size(m.theme.ui + 1.0).strong().color(gold));
        }
        ui.add_space(2.0);
        if let Some(d) = &done {
            // The step just done, struck through in the focus colour, the new one below it.
            let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
            let c = r.center();
            ui.painter().circle_filled(c, 6.0, focus);
            ui.painter().line_segment([c + vec2(-3.0, 0.0), c + vec2(-1.0, 2.5)], Stroke::new(1.6, Color32::BLACK));
            ui.painter().line_segment([c + vec2(-1.0, 2.5), c + vec2(3.5, -2.5)], Stroke::new(1.6, Color32::BLACK));
            ui.label(egui::RichText::new(&d.text).size(m.theme.small).color(muted).strikethrough());
            ui.add_space(3.0);
        }
        ui.label(egui::RichText::new(&line).size(m.theme.ui).color(text));
        if pinned || go.is_some() {
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(12.0, 14.0), Sense::hover());
                mark(ui.painter(), r.center(), 5.5);
                let sq = square.as_ref().map_or(String::new(), |g| format!(" {g}"));
                if pinned {
                    let label = match &exit {
                        Some(zone) => format!("Map · Exit to {zone}"),
                        None => format!("Show on map{sq}"),
                    };
                    show_route = ui.link(egui::RichText::new(label).size(m.theme.small).color(PIN)).clicked();
                } else {
                    ui.label(egui::RichText::new(format!("Go to {}{sq}", go.clone().unwrap_or_default())).size(m.theme.small).color(PIN));
                }
            });
        }
        if step.log >= 250 {
            stop = ui.small_button(if step.log == 250 { "Hide until next visit" } else { "Stop tracking" }).clicked();
        }
        });
    });
    if stop {
        if step.log == 250 {
            w.island_guide_hidden = true;
        } else {
            w.tlmap.book.stop();
        }
    }
    if show_route {
        super::tlmap::open_mission(w);
    }
    if let Some(d) = switch
        && !logs.is_empty()
    {
        let at = logs.iter().position(|&l| l == step.log).unwrap_or(0) as i32;
        let n = logs.len() as i32;
        w.mguide.tracked = Some(logs[((at + d).rem_euclid(n)) as usize]);
        w.mguide_save = true;
        w.sounds.push(crate::audio::Ui::Cursor as u32);
    }
    if done.is_some() {
        p.ctx.request_repaint();
    }
}

/// A small arrow button (drawn: not every font has the glyph), left or right; clicked.
fn arrow_button(ui: &mut egui::Ui, right: bool, col: Color32) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(14.0, 16.0), Sense::click());
    let c = r.center();
    let s = if right { 1.0 } else { -1.0 };
    let col = if resp.hovered() { Color32::WHITE } else { col };
    let pts = vec![c + vec2(4.0 * s, 0.0), c + vec2(-3.0 * s, -5.0), c + vec2(-3.0 * s, 5.0)];
    ui.painter().add(Shape::convex_polygon(pts, col, Stroke::NONE));
    resp.clicked()
}
