//! Timeless XI: the controller's first time and its corner guide (owner 2026-12-11). The first button pressed in the
//! field shows a one-off notice ("<pad> is ready"), with a three-step tour of the cross hotbar behind A; the bar's
//! slots are filled from the keyboard bars then. The corner guide shows the main buttons while the pad is in use and
//! fades when it rests. Drawn in modern/tlbar/padui.rs; the pad's buttons reach it through hotbar::cross.

use std::time::Instant;

use super::super::World;

/// The notice (1) and the tour's steps (2..=4); 0 none.
pub const NOTICE: u8 = 1;
pub const TOUR_LAST: u8 = 4;

#[derive(Default)]
pub struct PadX {
    /// The notice or tour step showing (0 none).
    pub intro: u8,
    /// The controller in use: its name and whether it is a PlayStation one.
    pub name: String,
    pub ps: bool,
    /// The pad was used this play session (the cross bar and the guide show).
    pub used: bool,
    /// The pad's last button or stick.
    pub last: Option<Instant>,
    /// The notice was seen: the settings keep it (client/mod.rs).
    pub done_save: bool,
}

/// The button names for the pad in use (or the icons the settings ask for).
#[derive(Clone, Copy)]
pub struct Names {
    pub ps: bool,
    pub lt: &'static str,
    pub rt: &'static str,
    pub lb: &'static str,
    pub rb: &'static str,
    pub view: &'static str,
    pub start: &'static str,
    pub a: &'static str,
    pub b: &'static str,
    pub x: &'static str,
    pub y: &'static str,
}

pub fn names(w: &World) -> Names {
    let ps = match w.pad_cfg.icons {
        1 => false,
        2 => true,
        _ => w.padx.ps,
    };
    if ps {
        Names {
            ps,
            lt: "L2",
            rt: "R2",
            lb: "L1",
            rb: "R1",
            view: "Create",
            start: "Options",
            a: "Cross",
            b: "Circle",
            x: "Square",
            y: "Triangle",
        }
    } else {
        Names {
            ps,
            lt: "LT",
            rt: "RT",
            lb: "LB",
            rb: "RB",
            view: "View",
            start: "Menu",
            a: "A",
            b: "B",
            x: "X",
            y: "Y",
        }
    }
}

/// Each frame with the pad (client/mod.rs, before the cross bar): its use, and the first-time notice on the first
/// button pressed in the field. `pad` is the controller's name and kind, read when a button went down.
pub fn frame(w: &mut World, used: bool, pressed: bool, pad: Option<(String, bool)>) {
    if !used {
        return;
    }
    w.padx.used = true;
    w.padx.last = Some(Instant::now());
    if let Some((name, ps)) = pad {
        (w.padx.name, w.padx.ps) = (name, ps);
    }
    if pressed
        && !w.pad_cfg.intro_done
        && !w.padx.done_save
        && w.padx.intro == 0
        && w.pad_cfg.on
        && super::hotbar::active(w)
        && w.tl_bar.job != 0
        && !w.typing
        && !super::super::event::active(w)
    {
        w.padx.intro = NOTICE;
        w.padx.done_save = true;
        // The bar's slots from the keyboard bars (if this job has none yet).
        w.tl_bar.pad_job();
        w.tl_bar.save();
    }
}

/// The notice's and the tour's buttons (the confirm swap applied): confirm shows the tour / goes on, cancel closes.
/// Takes every button while it shows.
pub fn input(w: &mut World, new: u64, held: u64) -> u64 {
    use super::super::gamepad::{bit, slot};
    use crate::audio::Ui as Se;
    if new & bit(slot::CONFIRM) != 0 {
        w.padx.intro = if w.padx.intro >= TOUR_LAST { 0 } else { w.padx.intro + 1 };
        w.sounds.push(Se::Select as u32);
    } else if new & bit(slot::CANCEL) != 0 {
        w.padx.intro = 0;
        w.sounds.push(Se::Cancel as u32);
    }
    held
}

/// The tour's steps: a title and a line, by the pad's button names.
pub fn step_text(n: &Names, step: u8) -> (String, String) {
    match step {
        2 => (
            format!("Hold {} or {}", n.lt, n.rt),
            "Hold a trigger to light up its eight actions, then press the d-pad or a face button to use one.".into(),
        ),
        3 => (
            "More actions".into(),
            format!(
                "Hold {lt} then {rt} (or {rt} then {lt}) for eight more. With a trigger held, {lb} and {rb} change the set: four sets for each job.",
                lt = n.lt,
                rt = n.rt,
                lb = n.lb,
                rb = n.rb,
            ),
        ),
        _ => (
            "Choose your actions".into(),
            format!(
                "Hold a trigger and {} and press a slot to choose what goes there. More options are in Config, Input, Controller.",
                n.view
            ),
        ),
    }
}

/// How visible the corner guide is: full while the pad is in use, fading after a rest.
pub fn guide_alpha(w: &World) -> f32 {
    const REST: f32 = 6.0;
    const FADE: f32 = 1.5;
    if !w.padx.used || !w.pad_cfg.guide {
        return 0.0;
    }
    let idle = w.padx.last.map_or(f32::MAX, |t| t.elapsed().as_secs_f32());
    (1.0 - (idle - REST) / FADE).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tour_names_follow_the_pad() {
        let xbox = Names {
            ps: false,
            lt: "LT",
            rt: "RT",
            lb: "LB",
            rb: "RB",
            view: "View",
            start: "Menu",
            a: "A",
            b: "B",
            x: "X",
            y: "Y",
        };
        let (t, _) = step_text(&xbox, 2);
        assert_eq!(t, "Hold LT or RT");
        let (_, l) = step_text(&xbox, 3);
        assert!(l.contains("LB and RB"));
    }
}
