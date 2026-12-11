//! Timeless XI: how a chat line looks in the modern chat window, so the lines that matter stand out from the rest
//! (owner 2026-12-10, "Chat window ideas" 1-3): a channel chip at the left (S, Sh, Y, T, P, LS, U, A; LS2 quieter), the
//! speaker's name bold in the channel's colour, tells on a soft pink wash, battle lines smaller and grey (experience,
//! limit points and drops keep the normal size and colours: they are what a player watches for), emotes smaller.

use super::super::combat::is_battle;
use super::Modern;
use egui::{Color32, FontFamily, FontId, Rect, pos2, vec2};

/// What a line gets beyond its text and colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    /// The channel chip's text and whether it is a quiet one (LS2).
    pub chip: Option<(&'static str, bool)>,
    /// The size against the window's font (1.0 = normal).
    pub scale: f32,
    /// Every run drawn in this colour (battle lines' grey).
    pub grey: bool,
    /// A tell (the pink wash) and which way: true from someone.
    pub tell: Option<bool>,
    /// The speaker's name: its chars in the raw line.
    pub speaker: Option<(usize, usize)>,
}

/// The grey of the quieter battle lines.
pub const GREY: Color32 = Color32::from_rgb(0x96, 0x96, 0x96);
/// The tells' pink.
pub const TELL: Color32 = Color32::from_rgb(0xf2, 0x8f, 0xc8);

/// A chat mode's chip (retail's modes: ours and others' of each channel).
pub fn chip(mode: u16) -> Option<(&'static str, bool)> {
    if mode >= 0x100 {
        return None;
    }
    Some(match mode as u8 {
        1 | 9 => ("S", false),
        2 | 10 => ("Sh", false),
        3 | 11 => ("Y", false),
        4 | 12 => ("T", false),
        5 | 13 | 0xd2 => ("P", false),
        6 | 14 => ("LS", false),
        0xd5 | 0xd6 => ("LS2", true),
        0xd3 | 0xd4 => ("U", false),
        0xdb..=0xde => ("A", false),
        _ => return None,
    })
}

/// A battle line a player watches for: experience and the like, level changes, drops and finds.
pub fn focus(plain: &str) -> bool {
    let l = plain.to_lowercase();
    [
        "experience point",
        "limit point",
        "capacity point",
        "exemplar point",
        "attains level",
        "falls to level",
        "obtain",
        "you find",
        " finds ",
        "learned a new ability",
    ]
    .iter()
    .any(|k| l.contains(k))
}

/// The speaker's name at a chat line's start: past an opening bracket or two (`(`, `<`, `{`, `[`, `>>`), a name of
/// letters, and then a separator; its first and last char (exclusive) in `line`.
pub fn speaker(line: &str) -> Option<(usize, usize)> {
    let cs: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < cs.len().min(2) && matches!(cs[i], '(' | '<' | '{' | '[' | '>') {
        i += 1;
    }
    let start = i;
    while i < cs.len() && cs[i].is_ascii_alphabetic() {
        i += 1;
    }
    let ok = (2..=20).contains(&(i - start)) && matches!(cs.get(i), Some(' ' | ':' | ')' | '>' | '}' | ']' | '['));
    ok.then_some((start, i))
}

/// A chat line's words after its speaker and separator (for the speech bubbles): `Name : hi` -> `hi`.
pub fn body(line: &str) -> Option<String> {
    let (_, end) = speaker(line)?;
    let rest: String = line.chars().skip(end).collect();
    let rest = rest.trim_start_matches(['>', ')', '}', ']']);
    // A yell's zone: "Name[Jeuno]: ...".
    let rest = match rest.strip_prefix('[') {
        Some(r) => r.split_once(']').map_or(r, |(_, after)| after),
        None => rest,
    };
    let rest = rest.trim_start_matches([' ', ':']).trim_start();
    (!rest.is_empty()).then(|| rest.to_string())
}

/// How line `line` of mode `mode` looks.
pub fn look(line: &str, mode: u16) -> Look {
    let plain = crate::dat::font::strip_codes(line);
    if is_battle(mode) {
        let quiet = !focus(&plain);
        return Look { scale: if quiet { 0.86 } else { 1.0 }, grey: quiet, ..Default::default() };
    }
    let emote = mode < 0x100 && matches!(mode as u8, 7 | 15);
    let chip = chip(mode);
    let tell = (mode < 0x100 && matches!(mode as u8, 4 | 12)).then_some(mode == 12);
    // A chat line's speaker (emotes start with theirs too).
    let speaker = if chip.is_some() || emote { speaker(line) } else { None };
    let scale = match () {
        _ if emote => 0.88,
        _ if chip.is_some_and(|c| c.1) => 0.92,
        _ => 1.0,
    };
    Look { chip, scale, grey: false, tell, speaker }
}

/// The left column the chips stand in.
pub fn gutter(size: f32) -> f32 {
    (size * 2.1).round()
}

/// The bold face for speakers.
pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(super::theme::STRONG.into()))
}

/// A line's tell wash and chip, under its text: `row` the line's rect from the window's left (gutter included),
/// `first` its first row's height, `c` the channel's colour, `a` the line's opacity.
pub fn decorate(p: &egui::Painter, look: &Look, row: Rect, first: f32, size: f32, c: Color32, a: f32) {
    if look.tell == Some(true) {
        p.rect_filled(row.expand2(vec2(3.0, 0.5)), 3.0, TELL.gamma_multiply(0.13 * a));
        p.rect_filled(
            Rect::from_min_max(pos2(row.min.x - 7.0, row.min.y + 1.0), pos2(row.min.x - 4.5, row.max.y - 1.0)),
            1.0,
            TELL.gamma_multiply(a),
        );
    }
    let Some((text, quiet)) = look.chip else { return };
    let f = strong(size * if quiet { 0.6 } else { 0.66 });
    let a = a * if quiet { 0.6 } else { 1.0 };
    let g = p.layout_no_wrap(text.to_string(), f, c.gamma_multiply(a));
    let h = (size * 0.86).round();
    let w = (g.size().x + 8.0).max(h + 2.0).round();
    let r = Rect::from_min_size(pos2(row.min.x.round(), (row.min.y + (first - h) / 2.0).round()), vec2(w, h));
    p.rect_filled(r, 3.0, c.gamma_multiply(0.2 * a));
    p.rect_stroke(r, 3.0, egui::Stroke::new(1.0, c.gamma_multiply(0.55 * a)), egui::StrokeKind::Inside);
    p.galley(pos2(r.center().x - g.size().x / 2.0, r.center().y - g.size().y / 2.0), g, c);
}

/// The unread badge's colour for tab `i` (chat.rs's TABS order): each channel's, gold for the rest.
pub fn tab_colour(m: &Modern, i: usize) -> Color32 {
    match i {
        1 => Color32::from_rgb(0xec, 0xe6, 0xd8),
        2 => TELL,
        3 => Color32::from_rgb(0x7f, 0xd1, 0xff),
        4 => Color32::from_rgb(0x9b, 0xe3, 0x7a),
        5 => Color32::from_rgb(0xc4, 0xe8, 0xa8),
        9 => Color32::from_rgb(0xff, 0xa8, 0x5c),
        _ => m.theme.color("gold"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speakers() {
        let name = |l: &str| speaker(l).map(|(a, b)| l.chars().skip(a).take(b - a).collect::<String>());
        assert_eq!(name("Raven : rdy?").as_deref(), Some("Raven"));
        assert_eq!(name("(Koru) Let's go!").as_deref(), Some("Koru"));
        assert_eq!(name("<Tenku> hi all").as_deref(), Some("Tenku"));
        assert_eq!(name(">>Tera : hey").as_deref(), Some("Tera"));
        assert_eq!(name("Tera>> hey").as_deref(), Some("Tera"));
        assert_eq!(name("Nokfyre[Jeuno]: wts").as_deref(), Some("Nokfyre"));
        assert_eq!(name("Lenon waves."), Some("Lenon".to_string()));
        assert_eq!(name("=== Area: West Ronfaure ==="), None);
    }

    #[test]
    fn bodies() {
        assert_eq!(body("Raven : rdy?").as_deref(), Some("rdy?"));
        assert_eq!(body("(Koru) Let's go!").as_deref(), Some("Let's go!"));
        assert_eq!(body("Tera>> hey").as_deref(), Some("hey"));
        assert_eq!(body("Nokfyre[Jeuno]: wts").as_deref(), Some("wts"));
        assert_eq!(body("(Koru) "), None);
    }

    #[test]
    fn looks() {
        use super::super::super::combat::BATTLE;
        let hit = look("The Robber Crab hits Raven for 24 points of damage.", BATTLE);
        assert!(hit.grey && hit.scale < 1.0);
        let exp = look("Raven gains 120 experience points.", BATTLE);
        assert!(!exp.grey && exp.scale == 1.0);
        let party = look("(Koru) Let's go!", 13);
        assert_eq!(party.chip, Some(("P", false)));
        assert_eq!(party.speaker, Some((1, 5)));
        assert_eq!(look("Tera>> hey", 12).tell, Some(true));
        assert_eq!(look("<Tenku> hi", 0xd6).chip, Some(("LS2", true)));
        assert!(look("Lenon waves.", 15).scale < 1.0);
    }
}
