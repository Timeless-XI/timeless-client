//! Timeless XI: custom looks for every playable race (Mithra faces 0-24, the other races' faces 0-15). The player
//! picks hair colours (one or two tone), eye colour, face markings, lip tint and nose shade with sliders; the client
//! recolours the face texture itself and swaps it into our own model. Nothing is sent: only this client sees it for now.
//!
//! The pictures are `assets/timeless/looks/mithra<style>_*.png` (timeless-tools Custom_Faces/looks: the style's HD face
//! with neutral grey hair, iris, lips and nose and no markings, plus layer masks), and `faces.json` (each face's own
//! colours and nearest markings, the starting point and Reset). The other races recolour the face texture the model
//! already has (`Character::face_texture`): `looks/races/r<race>_s<style>_m*.png` are their masks (512 px, the Mithra
//! markings carried over in 3D) and `races.json` each face's layer medians (the neutral grey's middle) and colours:
//! - base: RGBA, the neutral face texture (1024 x 1024);
//! - m1: hair weight, tip distance (0 crown .. 1 hair ends), iris, lips;
//! - m2: nose, markings forehead / cheeks / brow;
//! - m3: markings arc / slash / freckles / crescent;
//! - m4: markings chevrons / constellation, unused, unused.
//!
//! Markings stay on the skin: the masks are clipped below the headband, off the hair and the eyes. A mirrored face mesh
//! draws its second copy (the character's right side) with the same texture; a marking on one side only gives that
//! copy a texture of its own (`ActorGpu::set_texture_sides`).
//!
//! A neutral layer's grey has its middle tone at 0.5: below it the colour is darkened (multiply), above it lightened
//! toward white (screen), so the drawn shading and strands stay.

use super::super::World;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

pub const SIZE: u32 = 1024;
/// Two-tone hair (owner 2026-11-30 22:12: tabled, single tone only for now): off hides the toggle and every look
/// draws one tone, whatever a saved look says.
pub const TWO_TONE: bool = false;
/// The face textures a custom look replaces and their style (1..8): HD (faces 0-15), the Timeless colours (16-24),
/// and the stock ones (A, B).
pub const FACE_TEXTURES: [(&str, u8); 41] = [
    ("tim     tl_h00hd", 1),
    ("tim     tl_h01hd", 1),
    ("tim     tl_h02hd", 2),
    ("tim     tl_h03hd", 2),
    ("tim     tl_h04hd", 3),
    ("tim     tl_h05hd", 3),
    ("tim     tl_h06hd", 4),
    ("tim     tl_h07hd", 4),
    ("tim     tl_h08hd", 5),
    ("tim     tl_h09hd", 5),
    ("tim     tl_h10hd", 6),
    ("tim     tl_h11hd", 6),
    ("tim     tl_h12hd", 7),
    ("tim     tl_h13hd", 7),
    ("tim     tl_h14hd", 8),
    ("tim     tl_h15hd", 8),
    ("tim     tl_m1s_1", 1),
    ("tim     tl_m2b_1", 2),
    ("tim     tl_m2r_1", 2),
    ("tim     tl_m3b_1", 3),
    ("tim     tl_m4b_1", 4),
    ("tim     tl_m5s_1", 5),
    ("tim     tl_m6b_1", 6),
    ("tim     tl_m7r_1", 7),
    ("tim     tl_m8r_1", 8),
    ("tim     mt_hed_1", 1),
    ("tim     mt_h11_2", 1),
    ("tim     mt_hed_2", 2),
    ("tim     mt_h21_2", 2),
    ("tim     mt_h41_1", 3),
    ("tim     mt_h41_2", 3),
    ("tim     mt_h51_1", 4),
    ("tim     mt_h51_2", 4),
    ("tim     mt_h81_1", 5),
    ("tim     mt_h81_2", 5),
    ("tim     mt_h71_1", 6),
    ("tim     mt_h71_2", 6),
    ("tim     mt_h31_1", 7),
    ("tim     mt_h31_2", 7),
    ("tim     mt_h61_2", 8),
    ("tim     mt_h61_1", 8),
];
/// Each style's median skin brightness in its base (0..255): markings follow the skin's shading against it.
const SKIN_MID: [f32; 8] = [90.3, 89.9, 88.7, 86.4, 91.6, 91.9, 87.4, 90.7];
/// The markings, in mask order (Mithra; the other races have RACE_MARKS in the same nine slots).
pub const MARKS: [&str; 31] = [
    // 2026-12-06 tattoo-style redo (owner): the retail Mithra marks redrawn (faces 2-8), then new ones; x2 the natural ones.
    "Chalk stripes",
    "Tear streaks",
    "Brow sunburst",
    "Cheek swoops",
    "Tiger stripes",
    "Whisker flicks",
    "Crown chevrons",
    "Hunter's bands",
    "Whisker stripes",
    "Moon tears",
    "Forehead fang",
    "Sunset cheeks",
    "Claw rake",
    "Brow embers",
    "Bridge chevrons",
    "Jaw triad",
    "Tabby shading",
    // 2026-12-08 (owner: "I don't like the idea of the Pale muzzle shading. Find a better replacement"): the dark
    // follicle dots on a cat's muzzle pads.
    "Whisker dots",
    "Leopard spots",
    "Ear scar",
    // 2026-12-06 (owner): constellations and a crescent moon (x3 R G B).
    "Hunt stars",
    "Night stars",
    "Cat's moon",
    // 2026-12-06 (owner): more skin details (x3 A, x4 RGBA, x5 RGB), in the Skin tab with the natural marks above.
    "Nose freckles",
    "Cheek freckles",
    "Beauty mark",
    "Cheek scar",
    "Brow scar",
    // 2026-12-08 (owner): the lip scar removed ("never hits the lips anyway"), then its replacement, a nose ring, too
    // ("Remove the nose ring idea"). The slot stays (saved looks keep their numbering) with an empty mask, unlisted.
    "Lip scar",
    "Rosy cheeks",
    "Under-eye shadows",
];
/// The markings that can go on one side only (under one eye).
/// Every marking can be on the left, the right or both (owner 2026-12-06; Mithra's own were sided since 2026-11-24).
pub const SIDED: [bool; 31] = [true; 31];
/// Mithra's unlisted slot (the lip scar, then a nose ring, both removed by the owner on 2026-12-08).
const MITHRA_UNUSED: usize = 28;
/// Mithra's markings drawn as (MARKS order).
const MITHRA_KINDS: [Kind; 31] = [
    Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Shade, Mole, Freckle, Scar, Ink, Ink, Ink,
    Freckle, Freckle, Mole, Scar, Scar, Scar, Flush, Shade,
];

/// How a race marking is drawn: in the marking colour, as darker skin (freckles), as a raised pink scar, or as the
/// skin itself shaded darker, paler or flushed (2026-11-28: subtle, believable marks that follow every skin tone).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Ink,
    Freckle,
    Scar,
    Shade,
    Pale,
    Flush,
    /// 2026-12-08: a dark mole or dot (Mithra's Beauty mark, Whisker dots): the skin much darker, not a light freckle.
    Mole,
}
use Kind::{Flush, Freckle, Ink, Mole, Pale, Scar, Shade};

/// Each race's own markings (owner picks 2026-11-23), in mask slot order (m2 G B A, m3 R G B A, m4 R G, m2 R, m4 B A); drawn on both
/// sides. Made by Custom_Faces/looks/race_marks.py - keep the two lists the same.
pub fn race_marks(race: u8) -> &'static [(&'static str, Kind)] {
    match race {
        1 => &[
            ("Cheekbone bars", Ink),
            ("Highlander chin", Ink),
            ("War stripe", Ink),
            ("Jaw line", Ink),
            ("Brow hook", Ink),
            ("Brow notches", Ink),
            ("Under-eye dashes", Ink),
            ("Bridge band", Ink),
            ("Forehead seal", Ink),
            ("Hunter stars", Ink),
            ("Temple stars", Ink),
            ("Warrior moon", Ink),
            ("Nose freckles", Freckle),
            ("Brow scar", Scar),
            ("Sun flush", Flush),
            ("Beauty mark", Freckle),
            ("Cheek freckles", Freckle),
            ("Freckle dusting", Freckle),
            ("Lip mole", Freckle),
            ("Birthmark", Freckle),
            ("Cheek scar", Scar),
            ("Lip scar", Scar),
            ("Under-eye shadows", Shade),
            ("Laugh lines", Shade),
        ],
        2 => &[
            ("Cheekbone filigree", Ink),
            ("Tear & brow", Ink),
            ("Cheek swirl", Ink),
            ("Forehead drop", Ink),
            ("Eye wings", Ink),
            ("Chin line", Ink),
            ("Cheek petals", Ink),
            ("Moon arc", Ink),
            ("Star freckles", Ink),
            ("Cheek dipper", Ink),
            ("Star wing", Ink),
            ("Tear moon", Ink),
            ("Nose freckles", Freckle),
            ("Brow scar", Scar),
            ("Sun flush", Flush),
            ("Beauty mark", Freckle),
            ("Cheek freckles", Freckle),
            ("Freckle dusting", Freckle),
            ("Lip mole", Freckle),
            ("Birthmark", Freckle),
            ("Cheek scar", Scar),
            ("Lip scar", Scar),
            ("Under-eye shadows", Shade),
            ("Laugh lines", Shade),
        ],
        3 => &[
            ("Knight's brand", Ink),
            ("Twin lances", Ink),
            ("Crest chevron", Ink),
            ("Jaw guard", Ink),
            ("Brow spikes", Ink),
            ("Cheek shield", Ink),
            ("Battle tears", Ink),
            ("Cheek blades", Ink),
            ("Chin spear", Ink),
            ("Knight's stars", Ink),
            ("Crest stars", Ink),
            ("Lance moon", Ink),
            ("Freckles", Freckle),
            ("Jaw scar", Scar),
            ("Cheekbone shade", Shade),
            ("Beauty mark", Freckle),
            ("Nose freckles", Freckle),
            ("Freckle dusting", Freckle),
            ("Cheek mole", Freckle),
            ("Brow scar", Scar),
            ("Cheek scar", Scar),
            ("Rosy cheeks", Flush),
            ("Under-eye shadows", Shade),
            ("Birthmark", Freckle),
        ],
        4 => &[
            ("Royal filigree", Ink),
            ("Lance tears", Ink),
            ("Crown point", Ink),
            ("Rose thorn", Ink),
            ("Winged brow", Ink),
            ("Pearl chain", Ink),
            ("Chin drop", Ink),
            ("Sigil crescent", Ink),
            ("Blade flick", Ink),
            ("Pearl stars", Ink),
            ("Brow crown", Ink),
            ("Brow moon", Ink),
            ("Freckles", Freckle),
            ("Jaw scar", Scar),
            ("Cheekbone shade", Shade),
            ("Beauty mark", Freckle),
            ("Nose freckles", Freckle),
            ("Freckle dusting", Freckle),
            ("Cheek mole", Freckle),
            ("Brow scar", Scar),
            ("Cheek scar", Scar),
            ("Rosy cheeks", Flush),
            ("Under-eye shadows", Shade),
            ("Birthmark", Freckle),
        ],
        5 => &[
            ("Sage swirl", Ink),
            ("Mana drop", Ink),
            ("Rune dots", Ink),
            ("Cheek bars", Ink),
            ("Star mark", Ink),
            ("Nose band", Ink),
            ("Cheek ticks", Ink),
            ("Leaf vein", Ink),
            ("Chin rune", Ink),
            ("Sage stars", Ink),
            ("Wizard stars", Ink),
            ("Sage moon", Ink),
            ("Cheek freckles", Freckle),
            ("Rosy cheeks", Flush),
            ("Brow nick", Scar),
            ("Beauty mark", Freckle),
            ("Nose freckles", Freckle),
            ("Freckle dusting", Freckle),
            ("Button nose blush", Flush),
            ("Dimples", Shade),
            ("Chin scar", Scar),
            ("Cheek scar", Scar),
            ("Sleepy shadows", Shade),
            ("Birthmark", Freckle),
        ],
        6 => &[
            ("Clover cheek", Ink),
            ("Mana drop", Ink),
            ("Petal spray", Ink),
            ("Rosy swirl", Ink),
            ("Twin stars", Ink),
            ("Nose band", Ink),
            ("Crescent moon", Ink),
            ("Eye dots", Ink),
            ("Heart chin", Ink),
            ("Cheek sparkles", Ink),
            ("Little bear", Ink),
            ("Star cradle", Ink),
            ("Cheek freckles", Freckle),
            ("Rosy cheeks", Flush),
            ("Brow nick", Scar),
            ("Beauty mark", Freckle),
            ("Nose freckles", Freckle),
            ("Freckle dusting", Freckle),
            ("Button nose blush", Flush),
            ("Dimples", Shade),
            ("Chin scar", Scar),
            ("Cheek scar", Scar),
            ("Sleepy shadows", Shade),
            ("Birthmark", Freckle),
        ],
        8 => &[
            ("Tide stripes", Ink),
            ("Jaw fangs", Ink),
            ("Eye slash", Ink),
            ("Chin bars", Ink),
            ("Ember streak", Ink),
            ("Ridge marks", Ink),
            ("Tusk lines", Ink),
            ("Cheek wave", Ink),
            ("Bear paw", Ink),
            ("Bear stars", Ink),
            ("Ridge stars", Ink),
            ("Hunter moon", Ink),
            ("Weathered scars", Scar),
            ("Ridge shading", Shade),
            ("Deep creases", Shade),
            ("Battle scar", Scar),
            ("Claw scars", Scar),
            ("Lip scar", Scar),
            ("Nose scar", Scar),
            ("Burn scar", Scar),
            ("Sun spots", Freckle),
            ("Tired eyes", Shade),
            ("Brow scar", Scar),
            ("Pockmarks", Shade),
        ],
        _ => &[],
    }
}

/// How many of a race's markings are its first ones (in the m2..m4 slots); the rest are the added ones (x1 RGBA,
/// slots 12..).
fn race_old(race: u8) -> usize {
    match race {
        // 2026-12-06: twelve tattoos in m2..m4 for every race (the last three: constellations and a crescent moon); x1
        // holds the four natural marks.
        1..=6 | 8 => 12,
        _ => 0,
    }
}

/// The mask slot (Prep's cover order) of a race's k-th marking (Mithra: MARKS order is the slot order).
fn mark_slot(race: u8, k: usize) -> usize {
    let old = race_old(race);
    if race == 7 || k < old { k } else { 12 + k - old }
}

/// A marking's colour over the skin `c` (all 0..1): `mc` the marking colour at this texel's shading, `a` its weight.
fn mark_blend(kind: Kind, c: [f32; 3], mc: [f32; 3], a: f32, rosy: bool) -> [f32; 3] {
    match kind {
        // 2026-12-06 (owner: markings "too overlayed and sharp" - "painted onto the skin"): tattoo ink in the skin. The
        // marking colour keeps the skin's own shading and pores (mc), takes some of the skin's hue at its own
        // brightness, and never fully covers the skin. Edge, grain and soak halo are in the mask.
        Ink => {
            let lum = |v: [f32; 3]| 0.299 * v[0] + 0.587 * v[1] + 0.114 * v[2];
            let (lc, lm) = (lum(c).max(1e-3), lum(mc));
            let hued = [c[0] / lc * lm, c[1] / lc * lm, c[2] / lc * lm];
            // An ink darker than the skin soaks in deeper (pigment absorbs): dark inks read on dark skin too.
            let dark = ((lc - lm) / lc).clamp(0.0, 1.0);
            let t = mix(mc, hued, 0.3).map(|v| v * (1.0 - 0.35 * dark));
            mix(c, t, a * 0.82)
        }
        // The skin itself, darker and warmer (Tarutaru: rosy). A skin detail's weight runs past 1 when its intensity
        // is turned up (owner 2026-12-06 evening: "a stronger intensity slider"): then it covers more and goes deeper.
        Freckle => {
            let t = if rosy { [0.78, 0.6, 0.55] } else { [0.66, 0.55, 0.48] };
            let t = t.map(|v: f32| v.powf(1.0 + 1.3 * (a - 1.0).max(0.0)));
            mix(c, [c[0] * t[0], c[1] * t[1], c[2] * t[2]], (a * 0.6).min(0.95))
        }
        // A healed scar: raised, lighter and pinker than the skin round it.
        // 2026-12-06 (owner: scars that "look and feel like skin", subtle): the skin a little lighter and pinker, its own
        // shading and pores kept; the mask carries the tattoo-style pore edge.
        Scar => {
            let x = 1.0 + 1.8 * (a - 1.0).max(0.0);
            // 2026-12-07 (owner: "I don't see anything for lip scar"): a touch lighter and pinker at the default level.
            let t = [c[0] * (1.0 + 0.14 * x) + 0.05 * x, c[1] * (1.0 + 0.06 * x) + 0.014 * x, c[2] * (1.0 + 0.06 * x) + 0.022 * x];
            mix(c, t.map(|v| v.min(1.0)), (a * 0.8).min(0.95))
        }
        // The skin in shadow (hollows, creases, tabby bands).
        Shade => {
            let e = 1.0 + 1.3 * (a - 1.0).max(0.0);
            mix(c, [c[0] * 0.78f32.powf(e), c[1] * 0.74f32.powf(e), c[2] * 0.73f32.powf(e)], (a * 0.75).min(0.95))
        }
        // The skin paler (a muzzle, chalk stripes).
        Pale => mix(c, c.map(|v| (v * (1.16 + 0.08 * (a - 1.0).max(0.0)) + 0.06).min(1.0)), (a * 0.85).min(0.95)),
        // Sun-warmed skin, as the cheek blush.
        Flush => blush(c, a),
        // 2026-12-08 (owner: "Beauty mark isn't visible"): a mole, deep brown in the skin's own shading.
        Mole => {
            let e = 1.0 + 0.6 * (a - 1.0).max(0.0);
            let t = [0.40f32.powf(e), 0.31f32.powf(e), 0.27f32.powf(e)];
            mix(c, [c[0] * t[0], c[1] * t[1], c[2] * t[2]], (a * 0.9).min(0.97))
        }
    }
}

/// The marking names the window lists for a race.
/// The marking list's sections, in the order shown (indices into `mark_names`): Mithra's retail markings apart as
/// "Classic" (owner 2026-12-06), then the Timeless ones (the constellations and moon with them), then the natural marks.
pub fn mark_groups(race: u8) -> Vec<(&'static str, Vec<usize>)> {
    if race == 7 {
        return vec![("Classic", (0..7).collect()), ("Timeless", (7..16).chain(20..23).collect())];
    }
    let n = mark_names(race).len();
    vec![("Timeless", (0..n).filter(|k| mark_kind(race, *k) == Some(Ink)).collect())]
}

/// How a race's k-th marking (`mark_names` order) is drawn.
pub fn mark_kind(race: u8, k: usize) -> Option<Kind> {
    // Mithra 28 (the old lip scar slot) is unlisted: empty since 2026-12-08.
    if race == 7 {
        if k == MITHRA_UNUSED { None } else { MITHRA_KINDS.get(k).copied() }
    } else {
        race_marks(race).get(k).map(|m| m.1)
    }
}

/// The Skin tab's details (every marking not drawn in ink: freckles, moles, scars, shading, a flush), in sections
/// (owner 2026-12-06: out of Markings into the old Blush tab).
pub fn skin_groups(has: Has) -> Vec<(&'static str, Vec<usize>)> {
    let n = mark_names(has.race).len();
    let of = |want: &[Kind]| (0..n).filter(|k| has.detail(*k).is_some_and(|x| want.contains(&x))).collect::<Vec<_>>();
    [("Freckles & Moles", of(&[Freckle, Mole])), ("Scars", of(&[Scar])), ("Shading & Glow", of(&[Shade, Pale, Flush]))]
        .into_iter()
        .filter(|g| !g.1.is_empty())
        .collect()
}

pub fn mark_names(race: u8) -> Vec<&'static str> {
    if race == 7 { MARKS.to_vec() } else { race_marks(race).iter().map(|m| m.0).collect() }
}
/// A marking's sides (`Settings::marks`): bit 0 the left (the mesh as stored), bit 1 the right (its mirrored copy).
pub const LEFT: u8 = 1;
pub const RIGHT: u8 = 2;
pub const BOTH: u8 = 3;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The custom look is drawn.
    pub on: bool,
    /// A Mithra of another face style shows face 6 (this client only) to try the look.
    pub try_on: bool,
    pub hair: [u8; 3],
    pub two_tone: bool,
    pub tip: [u8; 3],
    /// Where the tip colour starts (0 crown .. 1 hair ends) and how wide the blend is.
    pub tip_start: f32,
    pub tip_blend: f32,
    pub eyes: [u8; 3],
    pub lips: [u8; 3],
    /// 0 grey .. 1 black.
    pub nose: f32,
    /// Per marking (MARKS order): 0 off, LEFT, RIGHT or BOTH.
    #[serde(deserialize_with = "marks_de")]
    pub marks: Vec<u8>,
    pub mark_colour: [u8; 3],
    /// A marking's own colour (same order as `marks`), None: `mark_colour` (owner 2026-12-06: "each marking colored
    /// independently if they choose").
    #[serde(default)]
    pub mark_colours: Vec<Option<[u8; 3]>>,
    /// A skin detail's own intensity (same order as `marks`), None: 1 (owner 2026-12-06: "truly customizable").
    #[serde(default)]
    pub mark_levels: Vec<Option<f32>>,
    pub mark_strength: f32,
    /// Cheek blush, 0 none .. 1 a soft flush (owner 2026-11-28: "subtle and realistic").
    pub blush: f32,
    /// The race's original (retail) face from the install, no HD face and no custom colours (owner 2026-12-09:
    /// "the option ... to select the original retail variants if they don't want the HD versions"). A or B is the
    /// face itself (face & 1).
    #[serde(default)]
    pub retail: bool,
}

impl Default for Settings {
    /// Off; the colours close to face 6A. A character's first settings are its own face's (`seed`).
    fn default() -> Self {
        Settings {
            on: false,
            try_on: false,
            hair: [232, 226, 216],
            two_tone: false,
            tip: [214, 178, 118],
            tip_start: 0.6,
            tip_blend: 0.2,
            eyes: [111, 143, 168],
            lips: [154, 106, 90],
            nose: 0.6,
            marks: vec![0; 9],   // 2026-12-06: no markings until picked (the slots were renumbered)
            mark_colour: [62, 36, 24],   // 2026-12-06: deep umber reads on every skin with the tattoo blend
            mark_colours: Vec::new(),
            mark_levels: Vec::new(),
            mark_strength: 0.85,
            blush: 0.0,
            retail: false,
        }
    }
}

/// Markings as saved: sides per marking, or (the first proof) a tick per marking; padded to every marking.
fn marks_de<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
    let v: Vec<serde_json::Value> = Deserialize::deserialize(d)?;
    let mut out: Vec<u8> = v
        .iter()
        .map(|x| match x {
            serde_json::Value::Bool(b) => if *b { BOTH } else { 0 },
            serde_json::Value::Number(n) => n.as_u64().unwrap_or(0).min(3) as u8,
            _ => 0,
        })
        .collect();
    out.resize(MARKS.len(), 0);
    Ok(out)
}

/// A face's own colours (faces.json).
#[derive(Deserialize)]
struct Seed {
    hair: [u8; 3],
    two_tone: bool,
    tip: [u8; 3],
    eyes: [u8; 3],
    lips: [u8; 3],
    marks: Vec<u8>,
    mark_colour: [u8; 3],
}

fn seeds() -> &'static HashMap<u16, Seed> {
    static S: OnceLock<HashMap<u16, Seed>> = OnceLock::new();
    S.get_or_init(|| serde_json::from_str(include_str!("../../../assets/timeless/looks/faces.json")).unwrap_or_default())
}

/// A Mithra face's own look as settings (off; the other settings as given), None for a face we have no look for.
pub fn seed(face: u16, keep: &Settings) -> Option<Settings> {
    let f = seeds().get(&face)?;
    let mut marks = f.marks.clone();
    marks.resize(MARKS.len(), 0);
    Some(Settings {
        on: keep.on,
        try_on: keep.try_on,
        retail: keep.retail,
        hair: f.hair,
        two_tone: f.two_tone,
        tip: f.tip,
        eyes: f.eyes,
        lips: f.lips,
        marks,
        mark_colour: f.mark_colour,
        ..Settings::default()
    })
}

/// One model per style (owner, 2026-11-19: the A and B faces share a hair style and the custom look covers the rest):
/// with a custom look, the other races' B faces are drawn as their style's A face; Mithra already uses a neutral base
/// per style.
pub fn model_face(race: u8, face: u16) -> u16 {
    match race {
        1..=6 | 8 if face <= 15 => face & !1,
        _ => face,
    }
}

/// Marketing before / after takes (TIMELESS_CLASSIC_FACES=1, with a mod of the stock face files): no custom looks,
/// the face file's own texture (the try-on still picks the race and face).
pub fn classic_faces() -> bool {
    static CLASSIC: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CLASSIC.get_or_init(|| std::env::var("TIMELESS_CLASSIC_FACES").is_ok_and(|v| v == "1"))
}

/// The faces with a custom look (Mithra 0-24, the other races 0-15).
pub fn supported(race: u8, face: u16) -> bool {
    if classic_faces() {
        return false;
    }
    match race {
        7 => face <= 24,
        1..=6 | 8 => face <= 15,
        _ => false,
    }
}

/// Another race's face (races.json): layer medians (hair, iris, lips, nose, skin on 0..255), its own colours, which
/// layers it has, and whether its markings have a right side of their own (a face mesh that isn't mirrored).
#[derive(Deserialize)]
pub struct RaceFace {
    /// The race (from the races.json key).
    #[serde(default)]
    pub race: u8,
    /// The face number (Mithra: which face's markings come out).
    #[serde(default)]
    pub face: u16,
    pub style: u8,
    med: [f32; 5],
    hair: [u8; 3],
    two_tone: bool,
    tip: [u8; 3],
    eyes: [u8; 3],
    lips: [u8; 3],
    pub has: Has,
    pub sides: bool,
}

#[derive(Deserialize, Clone, Copy)]
pub struct Has {
    #[serde(skip)]
    pub style: u8,
    pub iris: bool,
    pub lips: bool,
    pub nose: bool,
    /// Face markings: Mithra only for now (owner 2026-11-23: the other races get their own sets later).
    #[serde(default)]
    pub marks: bool,
    /// The race (the window's marking list).
    #[serde(default)]
    pub race: u8,
}

fn race_faces() -> &'static HashMap<String, RaceFace> {
    static S: OnceLock<HashMap<String, RaceFace>> = OnceLock::new();
    S.get_or_init(|| {
        let mut m: HashMap<String, RaceFace> =
            serde_json::from_str(include_str!("../../../assets/timeless/looks/races/races.json")).unwrap_or_default();
        for (k, f) in m.iter_mut() {
            f.race = k.split('_').next().and_then(|r| r.parse().ok()).unwrap_or(0);
        }
        m
    })
}

pub fn race_face(race: u8, face: u16) -> Option<&'static RaceFace> {
    race_faces().get(&format!("{race}_{face}"))
}

impl Has {
    pub fn detail(self, k: usize) -> Option<Kind> {
        // Galka x3 blue is empty on these faces. Keep the saved slot in place.
        if self.race == 8 && matches!(self.style, 1 | 2 | 7 | 8) && k == 22 {
            return None;
        }
        mark_kind(self.race, k)
    }
}

/// The layers a face has (the window hides the others).
pub fn layers_of(race: u8, face: u16) -> Has {
    match race_face(race, face) {
        Some(f) if race != 7 => Has { style: f.style, marks: !race_marks(race).is_empty(), race, ..f.has },
        _ => Has { style: 0, iris: true, lips: true, nose: true, marks: true, race: 7 },
    }
}

/// Any race's face as settings: its own colours (Mithra: and nearest markings); the other settings as given.
pub fn seed_any(race: u8, face: u16, keep: &Settings) -> Option<Settings> {
    if race == 7 && race_face(7, face).is_none() {
        return seed(face, keep);
    }
    let f = race_face(race, face)?;
    Some(Settings {
        hair: f.hair,
        two_tone: f.two_tone,
        tip: f.tip,
        eyes: f.eyes,
        lips: f.lips,
        // Another race's own markings (the slots mean something else on each race).
        marks: vec![0; MARKS.len()],
        ..keep.clone()
    })
}

/// The race names for the window, by race id.
pub const RACES: [(u8, &str); 8] = [
    (1, "Hume M"),
    (2, "Hume F"),
    (3, "Elvaan M"),
    (4, "Elvaan F"),
    (5, "Tarutaru M"),
    (6, "Tarutaru F"),
    (7, "Mithra"),
    (8, "Galka"),
];

impl Settings {
    /// A marking's sides, a both-sides-only one never one-sided.
    pub fn mark(&self, k: usize) -> u8 {
        let v = self.marks.get(k).copied().unwrap_or(0) & BOTH;
        if v != 0 && !SIDED.get(k).copied().unwrap_or(false) { BOTH } else { v }
    }

    /// A marking's colour: its own if it has one, else the markings' colour.
    pub fn mark_colour_of(&self, k: usize) -> [u8; 3] {
        self.mark_colours.get(k).copied().flatten().unwrap_or(self.mark_colour)
    }

    /// How strongly a marking is drawn: a tattoo at the markings' strength; a skin detail (freckles, scars, shading, a
    /// flush) at its own intensity (default 1, already subtle).
    pub fn level_of(&self, k: usize, kind: Kind) -> f32 {
        if kind == Ink {
            self.mark_strength.clamp(0.0, 1.0)
        } else {
            self.mark_levels.get(k).copied().flatten().unwrap_or(1.0).clamp(0.0, 3.0)
        }
    }

    /// Some marking is on one side only: the two sides need textures of their own.
    pub fn one_sided(&self) -> bool {
        (0..MARKS.len()).any(|k| matches!(self.mark(k), LEFT | RIGHT))
    }
}

/// The world's custom-look state.
#[derive(Default)]
pub struct Looks {
    pub settings: Settings,
    /// The character the settings belong to (loaded on a name change).
    pub name: String,
    pub open: bool,
    /// The face (race, face, texture) and settings the texture on the GPU was made from; a newer one waits for its mips.
    made: Option<(MadeKey, Settings)>,
    /// The new textures (left, right when one-sided) waiting for their mips.
    pending: Option<(u64, wgpu::BindGroup, Option<wgpu::BindGroup>, (MadeKey, Settings))>,
    current: Option<(wgpu::BindGroup, Option<wgpu::BindGroup>)>,
    /// A look being made on a worker thread (never on the game's own: the sliders must not stutter the game).
    job: Option<std::sync::mpsc::Receiver<Made>>,
    /// The face's Prep (another race's face), kept while the face stays the same.
    prep: Option<(PrepKey, std::sync::Arc<Prep>)>,
    /// Bumped when `try_on` changes: our look loads again.
    pub try_on_ver: u32,
    pub try_on_seen: u32,
    /// Our model has a face a custom look is made for (the window says when it does not), and its style (1..8).
    pub fits: bool,
    pub style: u8,
    /// Our face (the server's look, before any try-on), for Reset.
    pub face: Option<(u8, u16)>,
    /// No settings saved for this character yet: they start from its face once the face is known.
    needs_seed: bool,
    dirty_save: Option<std::time::Instant>,
    /// Testing: our model drawn as another race / face here (race, face); nothing is sent.
    pub preview: Option<(u8, u16)>,
    /// The face drawn now (the preview's or our own) and its layers.
    pub shown: Option<(u8, u16)>,
    /// The free camera (orbits our character; the drag and wheel steer it).
    pub cam: FreeCam,
    /// Characters' back faces lit by their flipped normal (the inside of manes and hair not near black; render
    /// `two_sided_actors`). On unless turned off (`timeless-light.json`), for every character on this PC.
    pub light_both_sides: bool,
    /// Characters' skin lit softer and warmer (render `soft_skin`; hair unchanged). On unless turned off
    /// (`timeless-light.json`), for every character on this PC.
    pub soft_skin: bool,
    light_loaded: bool,
    /// The window's "Hold to see retail lighting" is held (both sides off while held).
    pub hold_retail: bool,
    /// Debug: characters drawn in a flat colour per texture (not saved).
    pub debug_pieces: bool,
}

fn light_path() -> std::path::PathBuf {
    crate::config::config_path().with_file_name("timeless-light.json")
}

/// "Light both sides" changed (the window): kept for every character on this PC.
pub fn set_light_both_sides(l: &mut Looks, on: bool) {
    l.light_both_sides = on;
    save_light(l);
}

/// "Soft skin lighting" changed (the window): kept for every character on this PC.
pub fn set_soft_skin(l: &mut Looks, on: bool) {
    l.soft_skin = on;
    save_light(l);
}

fn save_light(l: &Looks) {
    let _ = std::fs::write(light_path(), format!("{{\"both_sides\": {}, \"soft_skin\": {}}}", l.light_both_sides, l.soft_skin));
}

/// The free camera: around our character's head, `yaw` from its front, `pitch` up, `dist` away, `height` (0 feet .. 1
/// the head's top), turning by itself with `spin`.
#[derive(Clone, Copy)]
pub struct FreeCam {
    pub on: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub height: f32,
    pub spin: bool,
    pub last: Option<std::time::Instant>,
}

impl Default for FreeCam {
    fn default() -> Self {
        FreeCam { on: false, yaw: 0.0, pitch: 0.1, dist: 1.0, height: 0.93, spin: false, last: None }
    }
}

impl FreeCam {
    pub fn reset_view(&mut self) {
        let on = self.on;
        let spin = self.spin;
        *self = FreeCam { on, spin, ..FreeCam::default() };
    }
}

type MadeKey = (u8, u16, String);
type PrepKey = (u8, u16, String, u32, u32);

/// A look made on the worker: for these settings, its left (and when one-sided, right) texture, w x h, and the Prep it
/// used (kept for the next one).
struct Made {
    want: (MadeKey, Settings),
    w: u32,
    h: u32,
    left: Vec<u8>,
    right: Option<Vec<u8>>,
    prep: Option<(PrepKey, std::sync::Arc<Prep>)>,
}

struct Layers {
    base: Vec<u8>,
    m1: Vec<u8>,
    m2: Vec<u8>,
    m3: Vec<u8>,
    m4: Vec<u8>,
    /// Cheek blush (grey in R, same size as m1).
    blush: Vec<u8>,
    /// The added markings (x1, x2: MARKS 12..20).
    x1: Vec<u8>,
    x2: Vec<u8>,
    /// Constellations and the crescent (x3 R G B: MARKS 20..23), skin details (x3 A, x4, x5 R G B: MARKS 23..31).
    x3: Vec<u8>,
    x4: Vec<u8>,
    x5: Vec<u8>,
}

fn png(bytes: &[u8]) -> Vec<u8> {
    png_sized(bytes, SIZE)
}

fn png_sized(bytes: &[u8], size: u32) -> Vec<u8> {
    let dec = png::Decoder::new(std::io::Cursor::new(bytes));
    let Ok(mut r) = dec.read_info() else { return vec![0; (size * size * 4) as usize] };
    let mut buf = vec![0; r.output_buffer_size().unwrap_or(0)];
    match r.next_frame(&mut buf) {
        Ok(info) if info.width == size && info.height == size && info.color_type == png::ColorType::Rgba => {
            buf.truncate(info.buffer_size());
            buf
        }
        _ => vec![0; (size * size * 4) as usize],
    }
}

/// A square RGBA mask of 512 or 1024 (a style whose texture was remapped to 2048 has 1024 masks); else RACE_SIZE zeros.
fn png_square(bytes: &[u8]) -> Vec<u8> {
    let dec = png::Decoder::new(std::io::Cursor::new(bytes));
    let fail = || vec![0; (RACE_SIZE * RACE_SIZE * 4) as usize];
    let Ok(mut r) = dec.read_info() else { return fail() };
    let mut buf = vec![0; r.output_buffer_size().unwrap_or(0)];
    match r.next_frame(&mut buf) {
        Ok(info)
            if info.width == info.height
                && matches!(info.width, 512 | 1024)
                && info.color_type == png::ColorType::Rgba =>
        {
            buf.truncate(info.buffer_size());
            buf
        }
        _ => fail(),
    }
}

/// The other races' mask size (the usual one; see png_square).
pub const RACE_SIZE: u32 = 512;

/// Another race's style masks (m1..m4, and m5 / m6 when the right side has its own), decoded when first used.
pub struct RaceLayers {
    m: Vec<Vec<u8>>,
    /// The cheek blush map (grey), the same size and layout as m1; empty when the style has none.
    blush: Vec<u8>,
    /// The added markings' masks (x1, Mithra also x2), the same size and layout as m1.
    x: Vec<Vec<u8>>,
}

pub fn race_layers(race: u8, style: u8) -> Option<&'static RaceLayers> {
    static L: OnceLock<HashMap<(u8, u8), OnceLock<RaceLayers>>> = OnceLock::new();
    let all = L.get_or_init(|| {
        super::look_files::RACE_MASKS.iter().map(|(r, s, _)| ((*r, *s), OnceLock::new())).collect()
    });
    let cell = all.get(&(race, style))?;
    Some(cell.get_or_init(|| {
        let files = super::look_files::RACE_MASKS.iter().find(|(r, s, _)| (*r, *s) == (race, style)).map(|x| x.2);
        let blush = super::look_files::BLUSH.iter().find(|(r, s, _)| (*r, *s) == (race, style)).map_or(Vec::new(), |x| png_grey(x.2));
        let x = super::look_files::MARK_X.iter().find(|(r, s, _)| (*r, *s) == (race, style)).map_or(Vec::new(), |x| x.2.iter().map(|b| png_square(b)).collect());
        RaceLayers { m: files.unwrap_or(&[]).iter().map(|b| png_square(b)).collect(), blush, x }
    }))
}

/// A mask's four channels at texture position (u, v) in 0..1, bilinear.
fn sample(m: &[u8], u: f32, v: f32) -> [f32; 4] {
    let n = ((m.len() / 4) as f64).sqrt() as usize;
    if n == 0 {
        return [0.0; 4];
    }
    let x = (u * n as f32 - 0.5).clamp(0.0, (n - 1) as f32);
    let y = (v * n as f32 - 0.5).clamp(0.0, (n - 1) as f32);
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let px = |xx: usize, yy: usize, c: usize| m[(yy * n + xx) * 4 + c] as f32;
    std::array::from_fn(|c| {
        let a = px(x0, y0, c) * (1.0 - fx) + px(x1, y0, c) * fx;
        let b = px(x0, y1, c) * (1.0 - fx) + px(x1, y1, c) * fx;
        (a * (1.0 - fy) + b * fy) / 255.0
    })
}

/// Another race's face texture (RGBA w x h, the model's own) recoloured. A mirrored face: the markings on `side`; one
/// with sides of its own (`sides`): every marking on its own side(s) in one texture.
pub fn compose_race(rl: &'static RaceLayers, f: &'static RaceFace, tex: &[u8], w: u32, h: u32, s: &Settings, side: u8) -> Vec<u8> {
    compose_prep(&Prep::new(rl, f, tex.to_vec(), w, h), s, side)
}

/// What a face texture's look needs that doesn't change with the sliders, worked out once per face: the hair / iris /
/// lips / nose masks at the texture's size and the hair's grey (the strands' shading). Making a look is then a few mixes
/// a texel (the /look sliders: 2026-11-22, a look took 100+ ms a move and stuttered the game).
pub struct Prep {
    rl: &'static RaceLayers,
    f: &'static RaceFace,
    w: u32,
    h: u32,
    tex: Vec<u8>,
    /// m1 (hair, tip, iris, lips) and m2 (nose, markings) at each texel.
    a: Vec<[u8; 4]>,
    b: Vec<[u8; 4]>,
    /// The hair's grey at each texel (0..255, middle tone 128).
    g: Vec<u8>,
    /// The cheek blush weight at each texel (empty: none).
    bl: Vec<u8>,
    /// The texels with any marking: index, every slot's cover (m2..m4's twelve, then x1 / x2's eight), the
    /// right-side masks' seven, and (a face with sides of its own) the texel's side: LEFT, RIGHT or 0 not known.
    marks: Vec<(u32, [u8; 32], [u8; 7], u8)>,
}

impl Prep {
    pub fn new(rl: &'static RaceLayers, f: &'static RaceFace, tex: Vec<u8>, w: u32, h: u32) -> Self {
        let n = (w * h) as usize;
        // Mithra: the face's own markings out of the look (owner 2026-11-24), the skin there only; the custom
        // markings take their place.
        let un = mithra_unmark(f, w, h);
        let mut tex = tex;
        if let Some(un) = &un {
            for (t, u) in tex.chunks_exact_mut(4).zip(un.chunks_exact(4)) {
                if u[3] > 0 {
                    let k = u[3] as f32 / 255.0;
                    for c in 0..3 {
                        t[c] = (t[c] as f32 * (1.0 - k) + u[c] as f32 * k + 0.5) as u8;
                    }
                }
            }
        }
        let (mut a, mut b, mut g) = (vec![[0u8; 4]; n], vec![[0u8; 4]; n], vec![0u8; n]);
        let none = vec![0u8; 0];
        let (m1, m2) = (rl.m.first().unwrap_or(&none), rl.m.get(1).unwrap_or(&none));
        if !m1.is_empty() {
            let ks = mask_scale(rl, w, f.race);
            let level = hair_level(rl, &tex, w, h, ks);
            let mh = f.med[0].max(20.0) / 255.0;
            let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8);
            let per = (h as usize).div_ceil(threads) * w as usize;
            let (tex, level, un) = (&tex, &level, un.as_deref());
            std::thread::scope(|sc| {
                for (k, ((ca, cb), cg)) in a.chunks_mut(per).zip(b.chunks_mut(per)).zip(g.chunks_mut(per)).enumerate() {
                    sc.spawn(move || {
                        for (j, ((pa, pb), pg)) in ca.iter_mut().zip(cb.iter_mut()).zip(cg.iter_mut()).enumerate() {
                            let i = k * per + j;
                            let (x, y) = (i % w as usize, i / w as usize);
                            let (u, v) = ((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
                            let q = |c: [f32; 4]| c.map(|v| (v * 255.0 + 0.5) as u8);
                            let mut sa = sample(m1, u * ks, v * ks);
                            if let Some(un) = un {
                                sa[0] *= 1.0 - un[i * 4 + 3] as f32 / 255.0;
                            }
                            *pa = q(sa);
                            *pb = q(sample(m2, u * ks, v * ks));
                            if sa[0] > 0.0 {
                                let p = &tex[i * 4..i * 4 + 3];
                                let l = (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) / 255.0;
                                // The HD strands' contrast eased (their dark gaps went black, their highlights white,
                                // whatever the colour).
                                let gg = l * 0.5 / hair_med(mh, level_at(level, u, v));
                                let gg = (0.5 + (gg - 0.5) * if gg > 0.5 { 0.3 } else { 0.55 }).clamp(0.0, 1.0);
                                *pg = (gg * 255.0 + 0.5) as u8;
                            }
                        }
                    });
                }
            });
        }
        // Markings: a short list of the texels they touch.
        let mut marks = Vec::new();
        let (m3, m4, m5, m6) = (rl.m.get(2), rl.m.get(3), rl.m.get(4), rl.m.get(5));
        if let (Some(m3), Some(m4)) = (m3, m4) {
            let ks = mask_scale(rl, w, f.race);
            // Mithra's x1..x5 are markings; another race's x1..x3 are, and its fourth (sd) is each texel's side.
            let p_x = &rl.x[..rl.x.len().min(if f.race == 7 { 5 } else { 3 })];
            let sd: Option<&Vec<u8>> = None;
            for i in 0..n {
                let (x, y) = (i % w as usize, i / w as usize);
                let (u, v) = (ks * (x as f32 + 0.5) / w as f32, ks * (y as f32 + 0.5) / h as f32);
                let (c3, d) = (sample(m3, u, v), sample(m4, u, v));
                let bb = b[i];
                let q = |v: f32| (v * 255.0 + 0.5) as u8;
                // MARKS order; slots 9..12 in m2 R, m4 B, m4 A (every race since 2026-12-06).
                let (x0, x1, x2) = (bb[0], q(d[2]), q(d[3]));
                let mut left = [0u8; 32];
                left[..12].copy_from_slice(&[bb[1], bb[2], bb[3], q(c3[0]), q(c3[1]), q(c3[2]), q(c3[3]), q(d[0]), q(d[1]), x0, x1, x2]);
                for (j, xm) in p_x.iter().enumerate() {
                    if !xm.is_empty() {
                        let e = sample(xm, u, v);
                        for c in 0..4 {
                            if let Some(l) = left.get_mut(12 + j * 4 + c) {
                                *l = q(e[c]);
                            }
                        }
                    }
                }
                let mut right = [0u8; 7];
                if let (Some(m5), Some(m6)) = (m5.filter(|m| !m.is_empty()), m6.filter(|m| !m.is_empty())) {
                    let (e, g6) = (sample(m5, u, v), sample(m6, u, v));
                    right = [q(e[0]), q(e[1]), q(e[2]), q(e[3]), q(g6[0]), q(g6[1]), q(g6[2])];
                }
                if left.iter().chain(&right).any(|v| *v > 0) {
                    let ts = sd.map_or(0, |m| match sample(m, u, v)[0] {
                        x if x > 0.75 => LEFT,
                        x if x > 0.25 => RIGHT,
                        _ => 0,
                    });
                    marks.push((i as u32, left, right, ts));
                }
            }
        }
        let mut bl = Vec::new();
        if !rl.blush.is_empty() {
            let ks = mask_scale(rl, w, f.race);
            bl = (0..n)
                .map(|i| {
                    let (x, y) = (i % w as usize, i / w as usize);
                    let (u, v) = (ks * (x as f32 + 0.5) / w as f32, ks * (y as f32 + 0.5) / h as f32);
                    (sample(&rl.blush, u, v)[0] * 255.0 + 0.5) as u8
                })
                .collect();
        }
        Prep { rl, f, w, h, tex, a, b, g, bl, marks }
    }
}

/// A Mithra face's markings-out layer at the texture's size (1024 only), None for other faces.
fn mithra_unmark(f: &RaceFace, w: u32, h: u32) -> Option<Vec<u8>> {
    if f.race != 7 || (w, h) != (1024, 1024) {
        return None;
    }
    let (_, b) = super::look_files::MITHRA_UNMARK.iter().find(|(k, _)| *k == f.face)?;
    let v = png_square(b);
    (v.len() == 1024 * 1024 * 4 && v.iter().skip(3).step_by(4).any(|a| *a > 0)).then_some(v)
}

/// A look from a face's Prep (see compose_race).
pub fn compose_prep(p: &Prep, s: &Settings, side: u8) -> Vec<u8> {
    let mut out = p.tex.clone();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8);
    let per = (p.h as usize).div_ceil(threads) * p.w as usize * 4;
    std::thread::scope(|sc| {
        for (k, chunk) in out.chunks_mut(per).enumerate() {
            sc.spawn(move || compose_race_rows(p, chunk, k * per / 4, s, side));
        }
    });
    marks_pass(p, &mut out, s, side);
    bleed_edges(&mut out, p.w as usize, p.h as usize);
    if hair_debug() {
        dump_look(p, &out, side);
    }
    out
}

/// Texels the alpha test drops (cut-outs around strands) take the colour of the drawn texels next to them, four rings
/// deep. The sampler filters across the cut: an invisible texel's old paint (dark brown, skin) was blended into every
/// strand's edge, giving the bang tips a dark outline whatever the colour (owner 12-01, found with TIMELESS_HAIR_DEBUG).
fn bleed_edges(px: &mut [u8], w: usize, h: usize) {
    const CUT: u8 = 77; // zone.wgsl actor_colour discards alpha < 0.3
    let mut done: Vec<bool> = px.chunks_exact(4).map(|c| c[3] >= CUT).collect();
    for _ in 0..4 {
        let mut next = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if done[i] {
                    continue;
                }
                let (mut sum, mut n) = ([0u32; 3], 0u32);
                for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                    if xx < 0 || yy < 0 || xx >= w as i32 || yy >= h as i32 {
                        continue;
                    }
                    let j = yy as usize * w + xx as usize;
                    if done[j] {
                        for c in 0..3 {
                            sum[c] += px[j * 4 + c] as u32;
                        }
                        n += 1;
                    }
                }
                if n > 0 {
                    next.push((i, sum.map(|v| (v / n) as u8)));
                }
            }
        }
        if next.is_empty() {
            break;
        }
        for (i, c) in next {
            px[i * 4..i * 4 + 3].copy_from_slice(&c);
            done[i] = true;
        }
    }
}

/// Test builds (TIMELESS_HAIR_DEBUG=1): each composed look and its source texture as PNGs in %TEMP%\timeless-looks
/// (race, face size, side), to compare with the offline tools.
fn dump_look(p: &Prep, out: &[u8], side: u8) {
    let dir = crate::config::config_path().with_file_name("timeless-looks");
    let _ = std::fs::create_dir_all(&dir);
    let save = |name: String, px: &[u8]| -> std::io::Result<()> {
        let f = std::fs::File::create(dir.join(name))?;
        let mut e = png::Encoder::new(std::io::BufWriter::new(f), p.w, p.h);
        e.set_color(png::ColorType::Rgba);
        e.write_header().map_err(std::io::Error::other)?.write_image_data(px).map_err(std::io::Error::other)
    };
    let key = format!("r{}_f{}_s{}_{}x{}_side{}", p.f.race, p.f.face, p.f.style, p.w, p.h, side);
    let _ = save(format!("{key}_look.png"), out);
    let _ = save(format!("{key}_src.png"), &p.tex);
    let mask: Vec<u8> = p.a.iter().flat_map(|a| [a[0], a[1], a[2], 255]).collect();
    let _ = save(format!("{key}_mask.png"), &mask);
}

/// The markings over a composed look (only the texels they touch).
fn marks_pass(p: &Prep, out: &mut [u8], s: &Settings, side: u8) {
    let f = p.f;
    // Each race's own markings (2026-11-23): drawn on both sides, in the nine slots; no right-side masks.
    // Mithra (on its own HD face, 2026-11-24): every marking, each on the sides picked.
    // Per slot: the marking's kind, its sides and its colour when it is on (every marking sided, each its own colour
    // if picked: owner 2026-12-06).
    let mut on: [Option<Kind>; 32] = [None; 32];
    let mut sides = [0u8; 32];
    let mut cols = [[0f32; 3]; 32];
    let mut lv = [1f32; 32];
    if f.race == 7 {
        for k in 0..MARKS.len() {
            if s.mark(k) != 0 {
                (on[k], sides[k], cols[k], lv[k]) = (Some(MITHRA_KINDS[k]), s.mark(k), unit(s.mark_colour_of(k)), s.level_of(k, MITHRA_KINDS[k]));
            }
        }
    } else {
        for (k, m) in race_marks(f.race).iter().enumerate() {
            if s.mark(k) != 0 {
                let j = mark_slot(f.race, k);
                (on[j], sides[j], cols[j], lv[j]) = (Some(m.1), s.mark(k), unit(s.mark_colour_of(k)), s.level_of(k, m.1));
            }
        }
    }
    let right_on = [false; 12];
    let right = false;
    if !on.iter().any(|o| o.is_some()) {
        return;
    }
    let rosy = matches!(f.race, 5 | 6);
    let strength = s.mark_strength.clamp(0.0, 1.0);
    let _ = strength;
    let msk = f.med[4].max(20.0) / 255.0;
    let mark = unit(s.mark_colour);
    for (i, left, rt, ts) in &p.marks {
        let i = *i as usize;
        let t = &p.tex[i * 4..i * 4 + 3];
        let l = (0.299 * t[0] as f32 + 0.587 * t[1] as f32 + 0.114 * t[2] as f32) / 255.0;
        let px = &mut out[i * 4..i * 4 + 3];
        let mut c = [px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0];
        let sk = l / msk;
        let mc = mark.map(|x| (x * sk).min(1.0));
        // This texture's side: the mirrored copy draws with the right one; a face that paints both sides from the same
        // texels has its other side's triangles drawn as that copy too (render SkinMesh::build, 2026-12-06).
        let _ = ts;
        let here = side;
        for (j, (kind, v)) in on.iter().zip(left).enumerate() {
            if let Some(kind) = kind
                && *v > 0
                && sides[j] & here != 0
            {
                let mcj = cols[j].map(|x| (x * sk).min(1.0));
                c = mark_blend(*kind, c, mcj, (*v as f32 / 255.0 * lv[j]).min(3.0), rosy);
            }
        }
        if right {
            // Right-side masks, MARKS order: cheeks, brow, arc, slash, crescent, chevrons, constellation.
            for (k, v) in [1usize, 2, 3, 4, 6, 7, 8].iter().zip(rt) {
                if right_on[*k] && *v > 0 {
                    c = mix(c, mc, *v as f32 / 255.0 * strength);
                }
            }
        }
        for k in 0..3 {
            px[k] = (c[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
}

#[allow(clippy::too_many_arguments)]
/// The hair's local brightness (LEVEL x LEVEL cells over the texture, hair-weighted mean luma; cells without hair take
/// their neighbours'), so near-black parts of a mane (Galka 1A's back) recolour as hair, not as black.
const LEVEL: usize = 128;
/// A 1024 mask set is laid out for a remapped 2048 face (the old layout in its top-left quarter); on a face that isn't
/// remapped (the stock 128 face, an older HD one) the masks are read from that quarter: (u, v) x 0.5.
/// Mithra's masks are 1024 in the face's own layout (no remap): read whole.
fn mask_scale(rl: &RaceLayers, w: u32, race: u8) -> f32 {
    let big = rl.m.first().is_some_and(|m| m.len() == 1024 * 1024 * 4);
    if big && w < 2048 && race != 7 { 0.5 } else { 1.0 }
}

fn hair_level(rl: &RaceLayers, tex: &[u8], w: u32, h: u32, k: f32) -> Vec<f32> {
    let (mut sum, mut wt) = (vec![0f32; LEVEL * LEVEL], vec![0f32; LEVEL * LEVEL]);
    let Some(m1) = rl.m.first() else { return sum };
    for y in (0..h as usize).step_by(2) {
        for x in (0..w as usize).step_by(2) {
            let a = sample(m1, k * (x as f32 + 0.5) / w as f32, k * (y as f32 + 0.5) / h as f32)[0];
            if a < 0.5 {
                continue;
            }
            let p = &tex[(y * w as usize + x) * 4..];
            let l = (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) / 255.0;
            let k = (y * LEVEL / h as usize) * LEVEL + x * LEVEL / w as usize;
            sum[k] += a * l;
            wt[k] += a;
        }
    }
    let mut lv: Vec<f32> = sum.iter().zip(&wt).map(|(s, w)| if *w > 0.0 { s / w } else { -1.0 }).collect();
    for _ in 0..LEVEL {
        let prev = lv.clone();
        let mut any = false;
        for k in 0..LEVEL * LEVEL {
            if prev[k] >= 0.0 {
                continue;
            }
            let (x, y) = ((k % LEVEL) as i32, (k / LEVEL) as i32);
            let (mut s, mut n) = (0.0, 0);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (xx, yy) = (x + dx, y + dy);
                if (0..LEVEL as i32).contains(&xx) && (0..LEVEL as i32).contains(&yy) {
                    let v = prev[yy as usize * LEVEL + xx as usize];
                    if v >= 0.0 {
                        s += v;
                        n += 1;
                    }
                }
            }
            if n > 0 {
                lv[k] = s / n as f32;
            } else {
                any = true;
            }
        }
        if !any {
            break;
        }
    }
    lv.iter().map(|v| v.max(0.0)).collect()
}

/// The hair's level at (u, v), bilinear between cell centres.
fn level_at(lv: &[f32], u: f32, v: f32) -> f32 {
    let x = (u * LEVEL as f32 - 0.5).clamp(0.0, (LEVEL - 1) as f32);
    let y = (v * LEVEL as f32 - 0.5).clamp(0.0, (LEVEL - 1) as f32);
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(LEVEL - 1), (y0 + 1).min(LEVEL - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let p = |xx: usize, yy: usize| lv[yy * LEVEL + xx];
    (p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx) * (1.0 - fy) + (p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx) * fy
}

/// The hair's median for a texel: where the hair around it is darker than the face's hair median, mostly its own
/// level (dark parts keep their strands and take the colour).
fn hair_med(mh: f32, local: f32) -> f32 {
    if local >= mh || local <= 0.0 {
        return mh;
    }
    (mh.ln() * 0.3 + local.max(0.012).ln() * 0.7).exp()
}

/// TIMELESS_HAIR_DEBUG=1 in the environment (test builds): hair drawn flat magenta (compose_race_rows).
fn hair_debug() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TIMELESS_HAIR_DEBUG").is_ok_and(|v| v == "1"))
}

fn compose_race_rows(p: &Prep, out: &mut [u8], at: usize, s: &Settings, _side: u8) {
    let f = p.f;
    if p.rl.m.first().is_none_or(|m| m.is_empty()) {
        return;
    }
    let (hair, tip, eyes, lips) = (tone(unit(s.hair), Tone::Hair), tone(unit(s.tip), Tone::Hair), tone(unit(s.eyes), Tone::Eyes), tone(unit(s.lips), Tone::Lips));
    let nose = [nose_grey(s.nose); 3];
    let (t0, t1) = (s.tip_start - s.tip_blend, s.tip_start + s.tip_blend.max(0.005));
    // Floors (hair and skin 20, iris, lips and nose 40, as the tools' preview): a layer nearly black on the face
    // (Galka lips) would blow every texel of it to white.
    let fl = [20.0, 40.0, 40.0, 40.0, 20.0];
    let [_, mi, ml, mn, _] = std::array::from_fn(|k| f.med[k].max(fl[k]) / 255.0);
    let hw = |n: f32| n.clamp(0.0, 1.0);
    let un = |v: u8| v as f32 / 255.0;
    // The hair colour at each grey, worked out once (two-tone: per texel, by its tip level).
    let two = s.two_tone && TWO_TONE;
    let one: Vec<[f32; 3]> = if two { Vec::new() } else { (0..256).map(|g| hair_shade(g as f32 / 255.0, hair)).collect() };
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        let k = at + i;
        let a = p.a[k];
        let n0 = p.b[k][0];
        let bw = if s.blush > 0.0 { p.bl.get(k).copied().unwrap_or(0) } else { 0 };
        if a == [0; 4] && n0 == 0 && bw == 0 {
            continue;
        }
        let mut c = [px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0];
        let l = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
        if a[0] > 0 && hair_debug() {
            // Test builds only (TIMELESS_HAIR_DEBUG=1): every texel the hair mask reaches drawn flat magenta, by its
            // mask weight, so what isn't taking the colour shows in game.
            c = mix(c, [1.0, 0.0, 1.0], un(a[0]));
        } else if a[0] > 0 {
            let hc = if two {
                hair_shade(un(p.g[k]), mix(hair, tip, smoothstep(t0, t1, un(a[1]))))
            } else {
                one[p.g[k] as usize]
            };
            c = mix(c, hc, un(a[0]));
        }
        // Iris, lips, nose: their highlights eased (a dark layer's median would blow them to white).
        let knee = |g: f32| if g > 0.5 { 0.5 + (g - 0.5) * 0.4 } else { g };
        if a[2] > 0 {
            c = mix(c, iris_shade(hw(knee(l * 0.5 / mi)), l, eyes), un(a[2]));
        }
        if a[3] > 0 {
            // 2026-12-07: capped, so the mask's edge on lighter skin (the mouth corners) doesn't lift to white specks.
            c = mix(c, shade(hw(knee(l * 0.5 / ml).min(0.6)), lips), un(a[3]));
        }
        if bw > 0 {
            c = blush(c, un(bw) * s.blush.clamp(0.0, 1.0) * 1.8);
        }
        // Nose: left as the model's own (owner 2026-11-23, every race) - no recolour.
        let _ = (n0, mn, nose);
        for k in 0..3 {
            px[k] = (c[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
}

/// The hair's colour at a strand grey g (0..1, middle tone 0.5). 2026-11-22 (owner: colours "super washed out ...
/// after about 80-100"): the strands' shading is a multiple of the colour (darker strands stay darker however bright
/// the colour), highlights a lighter shade with a little white (more for dark colours, so black hair keeps its shine).
///
/// Build 20 (owner 2026-11-30: "hair colors washing out details"): the lighter the colour, the more of the strands'
/// own contrast it keeps (silver / blonde had gone flat; dark colours are as before).
fn hair_shade(g: f32, col: [f32; 3]) -> [f32; 3] {
    let g = (0.5 + (g - 0.5) * (1.0 + 1.1 * luma(col).max(0.0).powf(1.5))).clamp(0.0, 1.0);
    // Owner 2026-11-30 afternoon: light colours still too strong and washed out. The lighter the colour, the deeper
    // its strand shadows, the less white its highlights add and the body sits a little under the swatch.
    let k = luma(col).max(0.0);
    let t = (g - 0.5) * 2.0;
    let dark = (t.min(0.0) * (1.25 + 0.85 * k)).exp();
    let lite = t.max(0.0);
    let wl = (0.22 + 0.2 * (1.0 - k)) * (1.0 - 0.7 * k);
    // the body sits under the swatch only for whites and silvers: blondes and pastels keep their own colour
    let (mx, mn) = (col[0].max(col[1]).max(col[2]), col[0].min(col[1]).min(col[2]));
    let sat = if mx > 1e-4 { (mx - mn) / mx } else { 0.0 };
    let body = 1.0 - 0.15 * k * (1.0 - (sat * 3.0).min(1.0));
    std::array::from_fn(|c| col[c] * body * dark * (1.0 + lite * (0.45 - 0.3 * k)) + (1.0 - col[c]) * lite * wl)
}

/// Cheek blush: the skin itself a little warmer and rosier (red kept, green and blue drawn down), never a paint over
/// it, so it follows every skin tone and the face's own shading. `a` 0..1 (map weight x the slider).
// 2026-12-07 (owner: "cheek blush doesn't seem to do anything", rosy cheeks unseen): a real rose, with a little red
// added outright so it reads on dark skin too; past 1 (a skin detail turned up) it goes deeper.
fn blush(c: [f32; 3], a: f32) -> [f32; 3] {
    let e = 1.0 + 0.45 * (a - 1.0).max(0.0);
    let t = [c[0] * (1.0 + 0.06 * e) + 0.04 * e, c[1] * 0.81f32.powf(e), c[2] * 0.83f32.powf(e)];
    mix(c, t.map(|v| v.min(1.0)), (a * 0.9).min(0.95))
}

/// A grey PNG as RGBA (the grey in R), any square size; empty if it can't be read.
fn png_grey(bytes: &[u8]) -> Vec<u8> {
    let dec = png::Decoder::new(std::io::Cursor::new(bytes));
    let Ok(mut r) = dec.read_info() else { return Vec::new() };
    let mut buf = vec![0; r.output_buffer_size().unwrap_or(0)];
    match r.next_frame(&mut buf) {
        Ok(info) if info.width == info.height && info.color_type == png::ColorType::Grayscale && info.bit_depth == png::BitDepth::Eight => {
            buf.truncate(info.buffer_size());
            buf.iter().flat_map(|g| [*g, 0, 0, 0]).collect()
        }
        _ => Vec::new(),
    }
}

fn luma(c: [f32; 3]) -> f32 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

/// What a picked colour is used for: each kind is kept in its own realistic range (owner 2026-11-28: "keep colours a
/// little more muted ... still let players choose a spectrum of colours ... extra muted on the eye colour").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Hair,
    Eyes,
    Lips,
}

impl Tone {
    /// (most saturation a colour keeps, soft cap on its brightest channel, where that cap starts to bend)
    fn range(self) -> (f32, f32, f32) {
        match self {
            Tone::Hair => (0.40, 0.72, 0.50),
            Tone::Lips => (0.34, 0.66, 0.46),
            // 2026-12-08 (owner: lighter eyes "too unnatural with how bright they are"): brightness capped lower,
            // and a little more colour kept so browns and greens read as brown and green rather than grey
            // 12-08 01:41 (owner, with the new Mithra iris): "let eye color be a little brighter again"
            Tone::Eyes => (0.28, 0.54, 0.40),
        }
    }
}

/// A picked colour eased into its kind's range: every hue stays choosable, but saturation rolls off smoothly toward
/// the kind's ceiling (so a pure red reads as a deep natural red, a pure blue eye as a grey-blue) and the brightest
/// channel is soft-capped so strands, highlights and the eye's shine still have room above it.
pub fn tone(c: [f32; 3], kind: Tone) -> [f32; 3] {
    let (smax, cap, knee) = kind.range();
    let lum = luma(c);
    let (mx, mn) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let sat = if mx > 1e-4 { (mx - mn) / mx } else { 0.0 };
    let mut c = c;
    if sat > 1e-4 {
        let to = smax * (sat / smax).tanh();
        let k = to / sat;
        c = c.map(|v| (lum + (v - lum) * k).max(0.0));
    }
    if kind == Tone::Eyes {
        // irises are never near-black or near-white: keep their brightness in a believable band
        let l = luma(c).max(1e-4);
        let want = l.clamp(0.08, 0.45);
        c = c.map(|v| v * want / l);
    }
    let mx = c[0].max(c[1]).max(c[2]);
    if mx > knee {
        let to = knee + (cap - knee) * ((mx - knee) / (cap - knee)).tanh();
        c = c.map(|v| v * to / mx);
    }
    c
}

/// The same easing on an 8-bit colour, for the creator's swatches and sliders (what the player sees there is what
/// the character gets).
pub fn tone_u8(c: [u8; 3], kind: Tone) -> [u8; 3] {
    let t = tone(c.map(|v| v as f32 / 255.0), kind);
    t.map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8)
}

macro_rules! style_layers {
    ($n:literal) => {
        Layers {
            base: png(include_bytes!(concat!("../../../assets/timeless/looks/mithra", $n, "_base.png"))),
            m1: png(include_bytes!(concat!("../../../assets/timeless/looks/mithra", $n, "_m1.png"))),
            m2: png(include_bytes!(concat!("../../../assets/timeless/looks/mithra", $n, "_m2.png"))),
            m3: png(include_bytes!(concat!("../../../assets/timeless/looks/mithra", $n, "_m3.png"))),
            m4: png(include_bytes!(concat!("../../../assets/timeless/looks/mithra", $n, "_m4.png"))),
            blush: png_grey(include_bytes!(concat!("../../../assets/timeless/looks/blush/mithra", $n, "_blush.png"))),
            x1: png(include_bytes!(concat!("../../../assets/timeless/looks/mithra", $n, "_x1.png"))),
            x2: png(include_bytes!(concat!("../../../assets/timeless/looks/mithra", $n, "_x2.png"))),
            x3: png(include_bytes!(concat!("../../../assets/timeless/looks/mithra", $n, "_x3.png"))),
            x4: png(include_bytes!(concat!("../../../assets/timeless/looks/mithra", $n, "_x4.png"))),
            x5: png(include_bytes!(concat!("../../../assets/timeless/looks/mithra", $n, "_x5.png"))),
        }
    };
}

/// A style's pictures (1..8), decoded when first used.
fn layers(style: u8) -> &'static Layers {
    static L: [OnceLock<Layers>; 8] = [const { OnceLock::new() }; 8];
    let k = style.clamp(1, 8);
    L[k as usize - 1].get_or_init(|| match k {
        1 => style_layers!("1"),
        2 => style_layers!("2"),
        3 => style_layers!("3"),
        4 => style_layers!("4"),
        5 => style_layers!("5"),
        6 => style_layers!("6"),
        7 => style_layers!("7"),
        _ => style_layers!("8"),
    })
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The iris: a grey `g` (0..1, middle tone 0.5) in eye colour `c`. 2026-12-08 (owner: the lighter eyes are "too
/// unnatural with how bright they are", make them "not appear fake"): the lighter the colour, the deeper the iris's own
/// dark fibres and rim (a light iris in life keeps a dark ring and dark crypts), and highlights go to a lighter shade
/// of the colour with a little white, not to white, so the fibres stay coloured. Only the catchlight (`raw`, the
/// texel's own grey, near white) stays white.
fn iris_shade(g: f32, raw: f32, c: [f32; 3]) -> [f32; 3] {
    let k = smoothstep(0.12, 0.40, luma(c));
    let out = if g <= 0.5 {
        let gd = (2.0 * g).max(0.0).powf(1.0 + 1.4 * k) * 0.5;
        c.map(|v| v * gd * 2.0)
    } else {
        let t = ((g - 0.5) * 2.0).min(1.0) * (0.75 - 0.25 * k);
        c.map(|v| v + ((v * 2.0 + 0.12).min(1.0) - v) * t)
    };
    let cl = smoothstep(0.985, 0.997, raw);
    out.map(|v| v + (0.92 - v) * cl)
}

/// A neutral grey `g` (0..1, middle tone 0.5) in colour `c` (0..1).
fn shade(g: f32, c: [f32; 3]) -> [f32; 3] {
    if g <= 0.5 {
        c.map(|v| v * g * 2.0)
    } else {
        let k = (g - 0.5) * 2.0 * 0.8;
        c.map(|v| v + (1.0 - v) * k)
    }
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn unit(c: [u8; 3]) -> [f32; 3] {
    c.map(|v| v as f32 / 255.0)
}

/// The nose's grey for the slider: 0 grey .. 1 black.
fn nose_grey(n: f32) -> f32 {
    0.42 + (0.03 - 0.42) * n.clamp(0.0, 1.0)
}

/// A style's recoloured face texture (RGBA, SIZE x SIZE) for a side (LEFT or RIGHT: the markings on that side).
pub fn compose(style: u8, s: &Settings, side: u8) -> Vec<u8> {
    let l = layers(style);
    let skin_mid = SKIN_MID[style.clamp(1, 8) as usize - 1];
    let mut out = vec![0u8; l.base.len()];
    let rows = SIZE as usize;
    let row_bytes = rows * 4;
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8);
    let per = rows.div_ceil(threads) * row_bytes;
    std::thread::scope(|sc| {
        for (k, chunk) in out.chunks_mut(per).enumerate() {
            let at = k * per;
            sc.spawn(move || compose_into(l, s, side, skin_mid, at, chunk));
        }
    });
    out
}

fn compose_into(l: &Layers, s: &Settings, side: u8, skin_mid: f32, at: usize, out: &mut [u8]) {
    let on: Vec<bool> = (0..MARKS.len()).map(|k| s.mark(k) & side != 0).collect();
    let cols: Vec<[f32; 3]> = (0..MARKS.len()).map(|k| unit(s.mark_colour_of(k))).collect();
    let (hair, tip, eyes, lips, mark) =
        (tone(unit(s.hair), Tone::Hair), tone(unit(s.tip), Tone::Hair), tone(unit(s.eyes), Tone::Eyes), tone(unit(s.lips), Tone::Lips), unit(s.mark_colour));
    let ng = nose_grey(s.nose);
    let nose = [ng; 3];
    let (t0, t1) = (s.tip_start - s.tip_blend, s.tip_start + s.tip_blend.max(0.005));
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        let o = at + i * 4;
        let b = &l.base[o..o + 4];
        let (m1, m2, m3, m4) = (&l.m1[o..o + 4], &l.m2[o..o + 4], &l.m3[o..o + 4], &l.m4[o..o + 4]);
        let w = |v: u8| v as f32 / 255.0;
        let mut c = [w(b[0]), w(b[1]), w(b[2])];
        let g = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
        if m1[0] > 0 {
            let col = if s.two_tone && TWO_TONE { mix(hair, tip, smoothstep(t0, t1, w(m1[1]))) } else { hair };
            c = mix(c, hair_shade(g, col), w(m1[0]));
        }
        if m1[2] > 0 {
            c = mix(c, iris_shade(g, g, eyes), w(m1[2]));
        }
        if m1[3] > 0 {
            c = mix(c, shade(g, lips), w(m1[3]));
        }
        if s.blush > 0.0 {
            if let Some(bw) = l.blush.get(o).filter(|v| **v > 0) {
                c = blush(c, w(*bw) * s.blush.clamp(0.0, 1.0) * 1.8);
            }
        }
        // Nose: left as the model's own (owner 2026-11-23, every race) - no recolour.
        let _ = nose;
        let (x1, x2, x3, x4, x5) = (&l.x1[o..o + 4], &l.x2[o..o + 4], &l.x3[o..o + 4], &l.x4[o..o + 4], &l.x5[o..o + 4]);
        let cover = [
            m2[1], m2[2], m2[3], m3[0], m3[1], m3[2], m3[3], m4[0], m4[1], m2[0], m4[2], m4[3], x1[0], x1[1], x1[2], x1[3], x2[0], x2[1],
            x2[2], x2[3], x3[0], x3[1], x3[2], x3[3], x4[0], x4[1], x4[2], x4[3], x5[0], x5[1], x5[2],
        ];
        let sk = g * 255.0 / skin_mid;
        let _ = mark;
        for (k, ((on, v), kind)) in on.iter().zip(cover).zip(MITHRA_KINDS).enumerate() {
            if *on && v > 0 {
                let mc = cols[k].map(|x| (x * sk).min(1.0));
                c = mark_blend(kind, c, mc, (w(v) * s.level_of(k, kind)).min(3.0), false);
            }
        }
        for k in 0..3 {
            px[k] = (c[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
        px[3] = b[3];
    }
}

fn path(name: &str) -> std::path::PathBuf {
    let safe: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
    crate::config::config_path().with_file_name(format!("timeless-look-{safe}.json"))
}

impl Looks {
    pub fn save(&self) {
        if self.name.is_empty() {
            return;
        }
        if let Ok(s) = serde_json::to_string_pretty(&self.settings) {
            let _ = std::fs::write(path(&self.name), s);
        }
        note_retail(&self.name, self.settings.retail);
    }

    /// Back to our face's own look (or the defaults), keeping on / try-on.
    pub fn reset(&mut self) {
        let keep = self.settings.clone();
        self.settings = self
            .preview
            .or(self.face)
            .and_then(|(r, f)| seed_any(r, f, &keep))
            .unwrap_or(Settings { on: keep.on, try_on: keep.try_on, retail: keep.retail, ..Settings::default() });
    }

    /// The settings changed (the window): saved a moment later; a try-on change reloads our look.
    pub fn changed(&mut self, before: &Settings) {
        if before.try_on != self.settings.try_on || before.on != self.settings.on || before.retail != self.settings.retail {
            self.try_on_ver = self.try_on_ver.wrapping_add(1);
        }
        self.dirty_save = Some(std::time::Instant::now());
    }
}

/// The look window is a developer test tool, not a player feature (owner 2026-12-09: "only for me for testing purposes").
/// `/look` works only when a file named `timeless-dev.txt` sits next to the client's config; for everyone else the
/// command does nothing and nothing advertises it. Players change their look at the Vanity Mirror.
pub fn dev_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::config::config_path().with_file_name("timeless-dev.txt").is_file())
}

/// `/look` (also `/appearance`): opens or closes the window; `/look on|off`, `/look reset`, `/look light [on|off]`.
pub fn command(w: &mut World, args: &[&str]) {
    match args.first().map(|a| a.to_ascii_lowercase()) {
        Some(a) if a == "on" || a == "off" => {
            let before = w.looks.settings.clone();
            w.looks.settings.on = a == "on";
            w.looks.changed(&before);
        }
        // `/look light on|off`: "Light both sides" (lighting compare without the window).
        Some(a) if a == "light" => {
            let on = match args.get(1).map(|x| x.to_ascii_lowercase()) {
                Some(x) if x == "on" => true,
                Some(x) if x == "off" => false,
                _ => !w.looks.light_both_sides,
            };
            set_light_both_sides(&mut w.looks, on);
        }
        Some(a) if a == "reset" => {
            let before = w.looks.settings.clone();
            w.looks.reset();
            w.looks.changed(&before);
        }
        _ => w.looks.open = !w.looks.open,
    }
}

/// Our look with the try-on: a Mithra face without a custom look (25-31) shows face 6A here.
pub fn try_on(l: &Looks, look: crate::dat::character::Look) -> crate::dat::character::Look {
    // A retail face: the install's own face file, no custom look (the preview still shows what it shows).
    if l.preview.is_none() && l.settings.retail {
        return crate::dat::character::Look { face: look.face | crate::dat::character::RETAIL_FACE, ..look };
    }
    if let Some((race, face)) = l.preview {
        return crate::dat::character::Look { race, face: model_face(race, face), ..look };
    }
    if l.settings.on && l.settings.try_on && look.race == 7 && !supported(look.race, look.face) {
        crate::dat::character::Look { face: 10, ..look }
    } else if l.settings.on && supported(look.race, look.face) {
        crate::dat::character::Look { face: model_face(look.race, look.face), ..look }
    } else {
        look
    }
}

/// Show our model as another race / face (None: our own), starting from that face's own colours.
pub fn set_preview(l: &mut Looks, p: Option<(u8, u16)>) {
    if l.preview == p {
        return;
    }
    l.preview = p;
    l.try_on_ver = l.try_on_ver.wrapping_add(1);
    let before = l.settings.clone();
    if let Some((r, f)) = p.or(l.face)
        && let Some(s) = seed_any(r, f, &l.settings)
    {
        l.settings = s;
    }
    l.changed(&before);
}

/// The free camera's drag (from the game's look drag): turn and tilt; `raise` (middle button) moves it up and down.
pub fn cam_drag(w: &mut World, dx: f64, dy: f64, raise: bool) {
    let c = &mut w.looks.cam;
    if raise {
        c.height = (c.height - dy as f32 * 0.002).clamp(0.0, 1.2);
    } else {
        c.yaw -= dx as f32 * 0.006;
        c.pitch = (c.pitch + dy as f32 * 0.005).clamp(-1.3, 1.4);
    }
}

/// The free camera's wheel: nearer / farther.
pub fn cam_wheel(w: &mut World, d: f32) {
    let c = &mut w.looks.cam;
    c.dist = (c.dist * (1.0 - d * 0.1)).clamp(0.15, 12.0);
}

/// The free camera's view, None when it's off or we have no model.
/// Our character's head top above the feet, in yalms: attach point 12 as the dressing camera finds it (Y is down),
/// else 1.8 x scale.
pub fn head_top(w: &World) -> Option<f32> {
    let a = w.actors.get(&w.my_id)?;
    Some(
        a.character
            .as_ref()
            .and_then(|ch| ch.skeleton.points.get(12).copied())
            .and_then(|(bone, off)| {
                let bones = if a.bones.is_empty() { &a.rest } else { &a.bones };
                bones.get(bone as usize).map(|b| -b.at(off).y * a.scale)
            })
            .filter(|t| *t > 0.1)
            .unwrap_or(1.8 * a.scale.max(0.3)),
    )
}

/// The free camera's distance factor for a head top (`free_camera` multiplies `FreeCam::dist` by it).
pub fn dist_scale(top: f32) -> f32 {
    (top / 1.8).clamp(0.4, 1.6)
}

pub fn free_camera(w: &World) -> Option<crate::render::Camera> {
    use glam::Vec3;
    let c = &w.looks.cam;
    if !c.on {
        return None;
    }
    let my_dir = w.net.me.lock().map(|m| m.dir).unwrap_or(0);
    let p = super::super::actor_place(w, w.my_id, my_dir)?;
    let top = head_top(w)?;
    let target = p.pos - Vec3::Y * top * c.height;
    let f = Vec3::new(p.forward.x, 0.0, p.forward.z).try_normalize().unwrap_or(Vec3::Z);
    let side = Vec3::new(-f.z, 0.0, f.x);
    let flat = f * c.yaw.cos() + side * c.yaw.sin();
    let dir = flat * c.pitch.cos() - Vec3::Y * c.pitch.sin();
    let dist = c.dist * dist_scale(top);
    Some(crate::render::Camera { eye: target + dir * dist, target, up: Vec3::NEG_Y, fov_y: 40f32.to_radians() })
}

/// Per frame after posing: the settings loaded for our character, a changed look composed and uploaded (at most
/// ten times a second), and our model's face texture swapped once its mips are in.
pub fn apply(gpu: &crate::render::Gpu, w: &mut World, r: &crate::render::ZoneRenderer) {
    let l = &mut w.looks;
    if l.name != w.name && !w.name.is_empty() {
        l.name = w.name.clone();
        let saved: Option<Settings> =
            std::fs::read_to_string(path(&w.name)).ok().and_then(|s| serde_json::from_str(&s).ok());
        l.needs_seed = saved.is_none();
        l.settings = saved.unwrap_or_default();
        (l.made, l.pending, l.current, l.job) = (None, None, None, None);
        l.try_on_ver = l.try_on_ver.wrapping_add(1);
    }
    if let Some(t) = l.dirty_save
        && t.elapsed().as_secs_f32() > 1.0
    {
        l.dirty_save = None;
        l.save();
    }
    if !l.light_loaded {
        l.light_loaded = true;
        let saved = std::fs::read_to_string(light_path()).unwrap_or_default();
        l.light_both_sides = !saved.contains("\"both_sides\": false");
        l.soft_skin = !saved.contains("\"soft_skin\": false");
    }
    l.face = w.look_base.get(&w.my_id).map(|lk| (lk.race, lk.face));
    l.shown = l.preview.or(l.face).map(|(r, f)| (r, if l.settings.on || l.preview.is_some() { model_face(r, f) } else { f }));
    let now = std::time::Instant::now();
    if l.cam.on && l.cam.spin
        && let Some(t) = l.cam.last
    {
        l.cam.yaw += now.duration_since(t).as_secs_f32().min(0.1) * 0.5;
    }
    l.cam.last = Some(now);
    if l.needs_seed
        && let Some((race, face)) = l.face
    {
        l.needs_seed = false;
        if supported(race, face) {
            l.reset();
        }
    }
    if classic_faces() || (l.settings.retail && l.preview.is_none()) {
        return;
    }
    let Some(a) = w.actors.get_mut(&w.my_id) else { return };
    let Some(g) = a.gpu.as_mut() else { return };
    let (race, face) = l.shown.unwrap_or((0, 0));
    // Mithra: the style's own neutral face (by the texture's name); the other races: the model's face texture.
    let found = if race == 7 {
        FACE_TEXTURES.iter().find_map(|(n, st)| g.texture_slot(&[n]).map(|k| (k, *st, n.to_string())))
    } else {
        race_face(race, face).and_then(|f| {
            let name = a.character.as_ref()?.face_texture.clone()?;
            g.texture_slot(&[name.as_str()]).map(|k| (k, f.style, name))
        })
    };
    let Some((slot, style, tex_name)) = found else {
        l.fits = false;
        return;
    };
    (l.fits, l.style) = (true, style);
    if !l.settings.on {
        // Off: the model's own texture again (its GPU side taken anew from the model, next frame).
        if l.current.take().is_some() {
            a.gpu = None;
        }
        l.made = None;
        l.pending = None;
        l.job = None;
        return;
    }
    let want = ((race, face, tex_name.clone()), l.settings.clone());
    // A finished look: up to the GPU (its mips are made there; it shows once they are done).
    if let Some(rx) = &l.job {
        match rx.try_recv() {
            Ok(m) => {
                l.job = None;
                if m.prep.is_some() {
                    l.prep = m.prep;
                }
                let up = |rgba: Vec<u8>| {
                    r.actor_texture(gpu, &crate::dat::zone::Texture::new("timeless look".into(), 0, m.w, m.h, rgba))
                };
                let (left, seq) = up(m.left);
                let right = m.right.map(up);
                let seq = right.as_ref().map_or(seq, |r| r.1.max(seq));
                l.pending = Some((seq, left, right.map(|r| r.0), m.want));
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => l.job = None,
        }
    }
    // A new look wanted: one worker at a time, so a fast slider skips straight to its latest value.
    if l.job.is_none() && l.made.as_ref() != Some(&want) && l.pending.as_ref().is_none_or(|p| p.3 != want) {
        let one_sided = want.1.one_sided();
        let (tx, rx) = std::sync::mpsc::channel();
        // Mithra: on its own HD face like the other races (2026-11-24); the neutral base only without that data.
        if race == 7 && (race_face(7, face).is_none() || race_layers(7, style).is_none()) {
            let w2 = want.clone();
            std::thread::spawn(move || {
                let left = compose(style, &w2.1, LEFT);
                let right = one_sided.then(|| compose(style, &w2.1, RIGHT));
                let _ = tx.send(Made { want: w2, w: SIZE, h: SIZE, left, right, prep: None });
            });
        } else {
            let Some(ch) = a.character.as_ref() else { return };
            let Some(t) = ch.textures.iter().find(|t| t.name == tex_name) else { return };
            let (Some(f), Some(rl)) = (race_face(race, face), race_layers(race, style)) else { return };
            let (w0, h0) = (t.width, t.height);
            let key: PrepKey = (race, face, tex_name.clone(), w0, h0);
            let have = l.prep.as_ref().filter(|p| p.0 == key).map(|p| p.1.clone());
            // A face with sides of its own carries both sides in one texture.
            let right_too = one_sided;
            let tex = if have.is_none() { Some(t.rgba().to_vec()) } else { None };
            let w2 = want.clone();
            std::thread::spawn(move || {
                let (prep, fresh) = match have {
                    Some(p) => (p, None),
                    None => {
                        let p = std::sync::Arc::new(Prep::new(rl, f, tex.unwrap_or_default(), w0, h0));
                        (p.clone(), Some((key, p)))
                    }
                };
                let left = compose_prep(&prep, &w2.1, LEFT);
                let right = right_too.then(|| compose_prep(&prep, &w2.1, RIGHT));
                let _ = tx.send(Made { want: w2, w: w0, h: h0, left, right, prep: fresh });
            });
        }
        l.job = Some(rx);
    }
    if let Some((seq, ..)) = &l.pending
        && gpu.mips_done() >= *seq
    {
        let (_, left, right, s) = l.pending.take().unwrap();
        l.current = Some((left, right));
        l.made = Some(s);
    }
    if let Some((left, right)) = &l.current {
        g.set_texture_sides(slot, left, right.as_ref().unwrap_or(left));
    }
}

/// Timeless XI: a custom look on one actor outside the world (the Create Character screen's model,
/// client/timeless/ring.rs): the same making as `apply` (a worker thread, then the GPU, shown once its mips are done),
/// for a given model, race, face and settings.
#[derive(Default)]
pub struct ActorLook {
    made: Option<(MadeKey, Settings)>,
    pending: Option<(u64, wgpu::BindGroup, Option<wgpu::BindGroup>, (MadeKey, Settings))>,
    current: Option<(wgpu::BindGroup, Option<wgpu::BindGroup>)>,
    job: Option<std::sync::mpsc::Receiver<Made>>,
    prep: Option<(PrepKey, std::sync::Arc<Prep>)>,
}

impl ActorLook {
    pub(super) fn in_progress(&self) -> bool {
        self.job.is_some() || self.pending.is_some()
    }

    /// The look is on the model (made and uploaded).
    pub fn shown(&self) -> bool {
        self.current.is_some() && !self.in_progress()
    }

    /// Drops the face's Prep once the look is drawn (another character's: it rarely changes, and a Prep is
    /// about 18 MB at 1024); a new look makes it again.
    pub fn lighten(&mut self) {
        if self.shown() {
            self.prep = None;
        }
    }

    /// A new model on the actor: what was made for the old one goes.
    pub fn forget(&mut self) {
        (self.made, self.pending, self.current, self.job) = (None, None, None, None);
    }

    /// A look made ahead (`premake`, on the model's loading thread) for the model now on the actor: the next `update`
    /// uploads it at once instead of starting to make it.
    pub fn adopt(&mut self, p: Premade) {
        self.forget();
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = tx.send(p.0);
        self.job = Some(rx);
    }

    /// The look `s` on `g` (the model `ch`, race 1..8, face as drawn); off or not supported: the model's own face.
    pub fn update(
        &mut self,
        gpu: &crate::render::Gpu,
        r: &crate::render::ZoneRenderer,
        g: &mut crate::render::ActorGpu,
        ch: &crate::dat::character::Character,
        race: u8,
        face: u16,
        s: &Settings,
    ) {
        if !s.on {
            self.forget();
            return;
        }
        let found = if race == 7 {
            FACE_TEXTURES.iter().find_map(|(n, st)| g.texture_slot(&[n]).map(|k| (k, *st, n.to_string())))
        } else {
            race_face(race, face).and_then(|f| {
                let name = ch.face_texture.clone()?;
                g.texture_slot(&[name.as_str()]).map(|k| (k, f.style, name))
            })
        };
        let Some((slot, style, tex_name)) = found else { return };
        let want = ((race, face, tex_name.clone()), s.clone());
        if let Some(rx) = &self.job {
            match rx.try_recv() {
                Ok(m) => {
                    self.job = None;
                    if m.prep.is_some() {
                        self.prep = m.prep;
                    }
                    let up = |rgba: Vec<u8>| {
                        r.actor_texture(gpu, &crate::dat::zone::Texture::new("timeless look".into(), 0, m.w, m.h, rgba))
                    };
                    let (left, seq) = up(m.left);
                    let right = m.right.map(up);
                    let seq = right.as_ref().map_or(seq, |r| r.1.max(seq));
                    self.pending = Some((seq, left, right.map(|r| r.0), m.want));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.job = None,
            }
        }
        if self.job.is_none() && self.made.as_ref() != Some(&want) && self.pending.as_ref().is_none_or(|p| p.3 != want) {
            let one_sided = want.1.one_sided();
            let (tx, rx) = std::sync::mpsc::channel();
            if race == 7 && (race_face(7, face).is_none() || race_layers(7, style).is_none()) {
                let w2 = want.clone();
                std::thread::spawn(move || {
                    let left = compose(style, &w2.1, LEFT);
                    let right = one_sided.then(|| compose(style, &w2.1, RIGHT));
                    let _ = tx.send(Made { want: w2, w: SIZE, h: SIZE, left, right, prep: None });
                });
            } else {
                let Some(t) = ch.textures.iter().find(|t| t.name == tex_name) else { return };
                let (Some(f), Some(rl)) = (race_face(race, face), race_layers(race, style)) else { return };
                let (w0, h0) = (t.width, t.height);
                let key: PrepKey = (race, face, tex_name.clone(), w0, h0);
                let have = self.prep.as_ref().filter(|p| p.0 == key).map(|p| p.1.clone());
                let right_too = one_sided;
                let tex = if have.is_none() { Some(t.rgba().to_vec()) } else { None };
                let w2 = want.clone();
                std::thread::spawn(move || {
                    let (prep, fresh) = match have {
                        Some(p) => (p, None),
                        None => {
                            let p = std::sync::Arc::new(Prep::new(rl, f, tex.unwrap_or_default(), w0, h0));
                            (p.clone(), Some((key, p)))
                        }
                    };
                    let left = compose_prep(&prep, &w2.1, LEFT);
                    let right = right_too.then(|| compose_prep(&prep, &w2.1, RIGHT));
                    let _ = tx.send(Made { want: w2, w: w0, h: h0, left, right, prep: fresh });
                });
            }
            self.job = Some(rx);
        }
        if let Some((seq, ..)) = &self.pending
            && gpu.mips_done() >= *seq
        {
            let (_, left, right, made) = self.pending.take().unwrap();
            self.current = Some((left, right));
            self.made = Some(made);
        }
        if let Some((left, right)) = &self.current {
            g.set_texture_sides(slot, left, right.as_ref().unwrap_or(left));
        }
    }
}

/// A look made ahead of its model being shown (Create Character, owner 2026-11-29: a new style must not show its own
/// colours for a moment before the player's): see `premake` and `ActorLook::adopt`.
pub struct Premade(Made);

impl Premade {
    /// The look it was made with.
    pub fn settings(&self) -> &Settings {
        &self.0.want.1
    }
}

/// The look `s` made for the model `ch` (race 1..8, face as drawn) on the calling thread, as `ActorLook::update`'s
/// worker would make it. None: the look is off, or this face has none.
pub fn premake(ch: &crate::dat::character::Character, race: u8, face: u16, s: &Settings) -> Option<Premade> {
    if !s.on {
        return None;
    }
    let has = |n: &str| ch.textures.iter().any(|t| t.name == n);
    let (style, tex_name) = if race == 7 {
        FACE_TEXTURES.iter().find(|(n, _)| has(n)).map(|(n, st)| (*st, n.to_string()))?
    } else {
        let f = race_face(race, face)?;
        let name = ch.face_texture.clone()?;
        if !has(&name) {
            return None;
        }
        (f.style, name)
    };
    let want = ((race, face, tex_name.clone()), s.clone());
    let one_sided = s.one_sided();
    if race == 7 && (race_face(7, face).is_none() || race_layers(7, style).is_none()) {
        let left = compose(style, s, LEFT);
        let right = one_sided.then(|| compose(style, s, RIGHT));
        return Some(Premade(Made { want, w: SIZE, h: SIZE, left, right, prep: None }));
    }
    let t = ch.textures.iter().find(|t| t.name == tex_name)?;
    let (f, rl) = (race_face(race, face)?, race_layers(race, style)?);
    let (w0, h0) = (t.width, t.height);
    let prep = std::sync::Arc::new(Prep::new(rl, f, t.rgba().to_vec(), w0, h0));
    let left = compose_prep(&prep, s, LEFT);
    let right = one_sided.then(|| compose_prep(&prep, s, RIGHT));
    Some(Premade(Made { want, w: w0, h: h0, left, right, prep: Some(((race, face, tex_name, w0, h0), prep)) }))
}

/// The settings a new character's look starts from: its face's own colours, on (None: no look for this face).
pub fn start_for(race: u8, face: u16) -> Option<Settings> {
    let mut s = seed_any(race, face, &Settings::default())?;
    s.on = true;
    Some(s)
}

// A lost registration reply leaves the result unknown. A later character list
// can confirm the creation without sending the creation request again.
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct CreationDraft {
    name: String,
    race: u8,
    face: u8,
    job: u8,
    nation: u8,
    look: Settings,
}

impl CreationDraft {
    pub(crate) fn file(cfg: &crate::config::Config) -> std::path::PathBuf {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (&cfg.server, cfg.username.to_ascii_lowercase()).hash(&mut h);
        crate::config::config_path().with_file_name(format!("creation-{:016x}.json", h.finish()))
    }

    pub(crate) fn keep(file: &std::path::Path, name: String, c: &crate::net::lobby::NewCharacter, look: Settings) {
        let draft = Self { name, race: c.race, face: c.face, job: c.job, nation: c.nation, look };
        if let Ok(bytes) = serde_json::to_vec(&draft)
            && std::fs::write(file, bytes).is_err() {
            log::warn!("could not preserve the character creation draft");
        }
    }

    fn matches(&self, c: &crate::net::lobby::Character) -> bool {
        c.name.eq_ignore_ascii_case(&self.name) && !c.is_empty_slot() && c.main_level == 1
            && c.race == u16::from(self.race) && c.face == u16::from(self.face)
            && c.main_job == self.job && c.nation == self.nation
    }

    pub(crate) fn recover(cfg: &crate::config::Config, chars: &[crate::net::lobby::Character]) {
        let file = Self::file(cfg);
        let Ok(age) = file.metadata().and_then(|m| m.modified()).and_then(|t| t.elapsed().map_err(std::io::Error::other)) else { return };
        if age.as_secs() > 86400 { return; }
        let Some(draft) = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice::<Self>(&b).ok()) else { return };
        if let Some(c) = chars.iter().find(|c| draft.matches(c)) {
            // A newer mirror edit or a completed registration always wins.
            if !path(&c.name).exists() {
                save_for(&c.name, &draft.look);
            }
            if path(&c.name).is_file() {
                let _ = std::fs::write(file, b"null");
            }
        }
    }
}

/// Saves `s` as the look of the character `name` (the Create Character screen, once it is made).
pub fn save_for(name: &str, s: &Settings) {
    if let Ok(t) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(path(name), t);
    }
    note_retail(name, s.retail);
}

/// Whether each character on this PC wears its retail face (read from its saved look once, kept up to date by saves).
fn retail_cache() -> &'static std::sync::Mutex<HashMap<String, bool>> {
    static C: OnceLock<std::sync::Mutex<HashMap<String, bool>>> = OnceLock::new();
    C.get_or_init(Default::default)
}

fn note_retail(name: &str, on: bool) {
    if let Ok(mut c) = retail_cache().lock() {
        c.insert(name.to_ascii_lowercase(), on);
    }
}

/// The character `name` wears its race's retail face (its saved look says so).
pub fn retail_saved(name: &str) -> bool {
    let key = name.to_ascii_lowercase();
    if let Some(v) = retail_cache().lock().ok().and_then(|c| c.get(&key).copied()) {
        return v;
    }
    let on = std::fs::read_to_string(path(name))
        .ok()
        .and_then(|t| serde_json::from_str::<Settings>(&t).ok())
        .is_some_and(|s| s.retail);
    note_retail(name, on);
    on
}

/// The face to load for the character `name` with the server's `face` (the Select screen): with the retail bit when its
/// saved look wears the retail face.
/// Timeless XI: a character's look as saved on this PC (None: none saved), for the Select screen's ring.
pub fn saved_for(name: &str) -> Option<Settings> {
    std::fs::read_to_string(path(name)).ok().and_then(|t| serde_json::from_str(&t).ok())
}

pub fn face_for(name: &str, face: u16) -> u16 {
    if retail_saved(name) { face | crate::dat::character::RETAIL_FACE } else { face }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creation_draft_requires_a_matching_new_character() {
        let d = CreationDraft {
            name: "Review".into(), race: 4, face: 10, job: 1, nation: 0,
            look: Settings { hair: [36, 24, 12], ..Settings::default() },
        };
        let d: CreationDraft = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert_eq!(d.look.hair, [36, 24, 12]);
        let mut c = crate::net::lobby::Character {
            name: "Review".into(), content_id: 1, world: String::new(), status: 1,
            rename_required: false, race: 4, main_job: 1, main_level: 1, sub_job: 0, face: 10,
            nation: 0, size: 1, zone: 231, looks: [0; 8],
        };
        assert!(d.matches(&c));
        c.name = "Another".into();
        assert!(!d.matches(&c));
        c.name = "Review".into();
        c.face = 12;
        assert!(!d.matches(&c));
        c.face = 10;
        c.main_level = 2;
        assert!(!d.matches(&c));
    }

    #[test]
    fn layers_decode_at_full_size() {
        for style in 1..=8u8 {
            let l = layers(style);
            for v in [&l.base, &l.m1, &l.m2, &l.m3, &l.m4] {
                assert_eq!(v.len(), (SIZE * SIZE * 4) as usize, "style {style}");
            }
            // The masks are not empty: hair, iris, lips, nose and every marking cover some texels.
            let any = |v: &Vec<u8>, c: usize| v.chunks_exact(4).filter(|p| p[c] > 128).count();
            // Green stores the optional two-tone gradient, not hair coverage.
            for c in (0..4).filter(|c| *c != 1 || TWO_TONE) {
                assert!(any(&l.m1, c) > 100, "style {style} m1 channel {c}");
            }
            for c in 0..4 {
                assert!(any(&l.m2, c) > 50, "style {style} m2 channel {c}");
            }
            for c in 0..4 {
                assert!(any(&l.m3, c) > 20, "style {style} m3 channel {c}");
            }
            for c in 0..2 {
                assert!(any(&l.m4, c) > 20, "style {style} m4 channel {c}");
            }
        }
    }

    #[test]
    fn every_face_has_a_look() {
        for face in 0..=24u16 {
            let s = seed(face, &Settings::default()).expect("seed");
            assert_eq!(s.marks.len(), MARKS.len());
            assert!(!s.on);
        }
        assert!(seed(25, &Settings::default()).is_none());
        // Every face's HD texture name is known, styles 1..8.
        for face in 0..16 {
            let n = format!("tim     tl_h{face:02}hd");
            assert_eq!(FACE_TEXTURES.iter().find(|t| t.0 == n).map(|t| t.1), Some(face / 2 + 1));
        }
    }

    #[test]
    fn hair_follows_the_colour() {
        for style in [1u8, 6] {
            let l = layers(style);
            // A texel well inside the hair.
            let i = l.m1.chunks_exact(4).position(|p| p[0] == 255 && p[2] == 0 && p[3] == 0).expect("hair") * 4;
            let red = compose(style, &Settings { hair: [200, 30, 30], ..Settings::default() }, LEFT);
            let blue = compose(style, &Settings { hair: [30, 30, 200], ..Settings::default() }, LEFT);
            assert!(red[i] > red[i + 2] && blue[i + 2] > blue[i]);
            // Choose skin away from the hair, iris and lips, which are tinted independently.
            let off = compose(style, &Settings::default(), LEFT);
            let skin = |mask: &[u8], channel: usize| {
                mask.chunks_exact(4).zip(l.m1.chunks_exact(4))
                    .position(|(mark, tint)| mark[channel] > 128 && tint[0] == 0 && tint[2] == 0 && tint[3] == 0)
                    .expect("mark on untinted skin") * 4
            };
            let j = skin(&l.m2, 1);
            assert_eq!(&off[j..j + 3], &l.base[j..j + 3]);
            // Hunt stars is slot 20 in x3 red since the December marking update.
            let mut s = Settings::default();
            s.marks.resize(MARKS.len(), 0);
            assert_eq!(MARKS[20], "Hunt stars");
            s.marks[20] = LEFT;
            assert!(s.one_sided());
            let k = skin(&l.x3, 0);
            let (lt, rt) = (compose(style, &s, LEFT), compose(style, &s, RIGHT));
            assert_ne!(&lt[k..k + 3], &off[k..k + 3]);
            assert_eq!(rt, off);
        }
        // Current side choices and the first proof's boolean saves both load.
        assert_eq!(Settings { marks: vec![LEFT], ..Settings::default() }.mark(0), LEFT);
        assert_eq!(Settings { marks: vec![0, RIGHT], ..Settings::default() }.mark(1), RIGHT);
        let old: Settings = serde_json::from_str(r#"{"marks":[true,false,true,false,false,false]}"#).unwrap();
        assert_eq!(old.marks.len(), MARKS.len());
        assert_eq!(old.marks[..4], [BOTH, 0, BOTH, 0]);
    }

    #[test]
    fn every_race_face_has_masks_and_colours() {
        for (race, _) in RACES {
            if race == 7 {
                continue;
            }
            for face in 0..16u16 {
                let f = race_face(race, face).expect("races.json");
                let rl = race_layers(race, f.style).expect("masks");
                assert!(rl.m.len() >= 4, "race {race} style {}", f.style);
                assert_eq!(rl.m.len() == 6, f.sides, "race {race} style {}", f.style);
                for m in &rl.m {
                    assert!([512usize, 1024].iter().any(|n| m.len() == n * n * 4));
                }
                // Hair covers some of every face.
                assert!(rl.m[0].chunks_exact(4).filter(|p| p[0] > 128).count() > 500, "race {race} face {face}");
                assert!(seed_any(race, face, &Settings::default()).is_some());
            }
        }
        // Elvaan F's face isn't mirrored: its markings have right sides of their own.
        assert!(race_face(4, 0).unwrap().sides && !race_face(1, 0).unwrap().sides);
    }

    #[test]
    fn race_markings_show() {
        // Every race's own markings (owner 2026-11-23): each one changes the face, freckles darken the skin.
        for race in [1u8, 2, 3, 4, 5, 6, 8] {
            let list = race_marks(race);
            assert!(!list.is_empty() && list.len() <= 24 && race_old(race) <= 12);
            assert!(layers_of(race, 0).marks);
            let mut shown = vec![0; list.len()];
            for style in 1..=8u8 {
                let face = (style as u16 - 1) * 2;
                let f = race_face(race, face).unwrap();
                let rl = race_layers(race, f.style).unwrap();
                let n = 512u32;
                let tex = vec![150u8; (n * n * 4) as usize];
                let prep = Prep::new(rl, f, tex, n, n);
                let off = compose_prep(&prep, &Settings { marks: vec![0; MARKS.len()], ..Settings::default() }, BOTH);
                for (k, (name, kind)) in list.iter().enumerate() {
                    let mut marks = vec![0; MARKS.len()];
                    marks[k] = BOTH;
                    let on = compose_prep(&prep, &Settings { marks, ..Settings::default() }, BOTH);
                    let diff: Vec<usize> = (0..(n * n) as usize).filter(|i| on[i * 4..i * 4 + 3] != off[i * 4..i * 4 + 3]).collect();
                    // A marking can be under a style's bangs (markings stay behind hair): counted below.
                    if race == 8 && *name == "Brow scar" {
                        let offered = skin_groups(layers_of(race, face)).iter().any(|(_, slots)| slots.contains(&k));
                        assert_eq!(offered, diff.len() > 3, "Galka style {style}");
                        assert_eq!(offered, matches!(style, 3..=6));
                    }
                    if diff.len() > 3 {
                        shown[k] += 1;
                    }
                    if *kind == Kind::Freckle && !diff.is_empty() {
                        let i = diff[diff.len() / 2];
                        assert!(on[i * 4 + 2] < off[i * 4 + 2], "race {race} style {style} freckles darken");
                    }
                }
            }
            for (k, n) in shown.iter().enumerate() {
                if race == 8 && list[k].0 == "Brow scar" {
                    assert_eq!(*n, 4);
                    continue;
                }
                assert!(*n >= 5, "race {race} {}: shows on {n} of 8 styles", list[k].0);
            }
        }
        assert_eq!(mark_names(7).len(), MARKS.len());
    }

    #[test]
    fn race_hair_follows_the_colour() {
        let f = race_face(1, 0).unwrap();
        let rl = race_layers(1, f.style).unwrap();
        // A grey 256 x 256 texture: hair texels take the colour, others stay grey.
        let n = 256u32;
        let tex = vec![120u8; (n * n * 4) as usize];
        let red = compose_race(rl, f, &tex, n, n, &Settings { hair: [200, 30, 30], ..Settings::default() }, LEFT);
        // Small faces use the upper-left quarter of a remapped mask.
        let scale = mask_scale(rl, n, f.race);
        let mask = |i: usize| {
            let (x, y) = (i % n as usize, i / n as usize);
            sample(&rl.m[0], scale * (x as f32 + 0.5) / n as f32, scale * (y as f32 + 0.5) / n as f32)
        };
        let k = (0..(n * n) as usize)
            .find(|i| mask(*i)[0] > 0.99)
            .expect("hair");
        assert!(red[k * 4] > red[k * 4 + 2] + 40, "{:?}", &red[k * 4..k * 4 + 4]);
        let j = (0..(n * n) as usize)
            .find(|i| {
                let m = mask(*i);
                m[0] == 0.0 && m[2] == 0.0 && m[3] == 0.0
            })
            .unwrap();
        assert_eq!(&red[j * 4..j * 4 + 3], &[120, 120, 120]);
    }

    /// `cargo test looks_dump -- --ignored`: the "Crimson ombre" preview's texture to /tmp (checked against the tool's).
    #[test]
    #[ignore]
    fn looks_dump() {
        let s = Settings {
            hair: [0x3a, 0x14, 0x14],
            two_tone: true,
            tip: [0xd0, 0x30, 0x2c],
            tip_start: 0.55,
            tip_blend: 0.25,
            eyes: [0xd8, 0xa0, 0x38],
            lips: [0xa8, 0x3a, 0x3a],
            nose: (0.42 - 0.08) / 0.39,
            marks: vec![0, 0, 0, BOTH, 0, 0, 0, 0, 0],
            mark_colour: [0x2a, 0x14, 0x10],
            mark_strength: 0.85,
            ..Settings::default()
        };
        let t = std::time::Instant::now();
        let v = compose(6, &s, LEFT);
        eprintln!("compose {:?}", t.elapsed());
        std::fs::write("/tmp/look_rust.rgba", v).unwrap();
    }

    /// `cargo test looks_bench -- --ignored --nocapture`: how long one look takes to make (the /look sliders).
    #[test]
    #[ignore]
    fn looks_bench() {
        let s = Settings { hair: [200, 30, 30], ..Settings::default() };
        let _ = compose(6, &s, LEFT);
        let t = std::time::Instant::now();
        for _ in 0..5 { let _ = compose(6, &s, LEFT); }
        eprintln!("mithra compose {:?}", t.elapsed() / 5);
        for (r, face, n) in [(1u8, 0u16, 1024u32), (8, 0, 2048)] {
            let f = race_face(r, face).unwrap();
            let rl = race_layers(r, f.style).unwrap();
            let tex = vec![120u8; (n * n * 4) as usize];
            let t = std::time::Instant::now();
            let prep = Prep::new(rl, f, tex.clone(), n, n);
            eprintln!("race {r} {n} prep {:?}", t.elapsed());
            let t = std::time::Instant::now();
            for _ in 0..3 { let _ = compose_prep(&prep, &s, LEFT); }
            eprintln!("race {r} {n} compose {:?}", t.elapsed() / 3);
            let t = std::time::Instant::now();
            let _ = hair_level(rl, &tex, n, n, mask_scale(rl, n, f.race));
            eprintln!("  hair_level {:?}", t.elapsed());
        }
    }
}

// Timeless XI hair check (2026-12-02): every race / style's look made the way the game makes it (Prep + compose_prep)
// with pure black and pure white hair, so any texel the hair colour misses (or catches wrongly) shows. Run with
// HAIRCHECK_DIR=<dir with in/r<race>_s<style>.png> cargo test --release haircheck -- --ignored --nocapture
#[cfg(test)]
mod haircheck {
    use super::*;

    fn read_png(p: &std::path::Path) -> Option<(Vec<u8>, u32, u32)> {
        let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(p).ok()?));
        let mut r = dec.read_info().ok()?;
        let mut buf = vec![0; r.output_buffer_size()?];
        let info = r.next_frame(&mut buf).ok()?;
        buf.truncate(info.buffer_size());
        (info.color_type == png::ColorType::Rgba).then_some((buf, info.width, info.height))
    }

    fn write_png(p: &std::path::Path, rgba: &[u8], w: u32, h: u32) {
        let f = std::io::BufWriter::new(std::fs::File::create(p).expect("create"));
        let mut e = png::Encoder::new(f, w, h);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().expect("header").write_image_data(rgba).expect("data");
    }

    #[test]
    #[ignore]
    fn haircheck() {
        let Ok(dir) = std::env::var("HAIRCHECK_DIR") else { return };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(dir.join("out")).expect("out dir");
        for race in 1..=8u8 {
            for st in 0..8u16 {
                let face = st * 2;
                let Some((tex, w, h)) = read_png(&dir.join(format!("in/r{race}_s{}.png", st + 1))) else {
                    eprintln!("r{race} s{}: no input", st + 1);
                    continue;
                };
                let Some(f) = race_face(race, face) else {
                    eprintln!("r{race} s{}: no race face", st + 1);
                    continue;
                };
                let Some(rl) = race_layers(race, f.style) else {
                    eprintln!("r{race} s{}: no layers", st + 1);
                    continue;
                };
                let prep = Prep::new(rl, f, tex, w, h);
                for (name, c) in [("black", [0u8, 0, 0]), ("white", [255u8, 255, 255])] {
                    let mut s = seed_any(race, face, &Settings { on: true, ..Settings::default() }).expect("seed");
                    s.hair = c;
                    s.tip = c;
                    s.two_tone = false;
                    let out = compose_prep(&prep, &s, LEFT);
                    write_png(&dir.join(format!("out/r{race}_s{}_{name}.png", st + 1)), &out, w, h);
                }
                eprintln!("r{race} s{}: done {w}x{h}", st + 1);
            }
        }
    }
}
