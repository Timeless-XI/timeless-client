#![allow(dead_code, unused_variables)]
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

pub const SIZE: u32 = 1024;
/// Local two-tone trial. New looks stay single until explicitly selected.
pub const TWO_TONE: bool = true;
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
    "Falling stars",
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
    Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Ink, Shade, Mole, Freckle, Scar, Ink,
    Ink, Ink, Freckle, Freckle, Mole, Scar, Scar, Scar, Flush, Shade,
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
            ("Comet trail", Ink),
            ("Eclipse moon", Ink),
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
            ("Aegis star", Ink),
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
            ("Silver moon", Ink),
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
            ("Windleaf", Ink),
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
            ("Lucky clover", Ink),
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
            mix(c, [c[0] * t[0], c[1] * t[1], c[2] * t[2]], (a * 0.78).min(0.95))
        }
        // A healed scar: raised, lighter and pinker than the skin round it.
        // 2026-12-06 (owner: scars that "look and feel like skin", subtle): the skin a little lighter and pinker, its own
        // shading and pores kept; the mask carries the tattoo-style pore edge.
        Scar => {
            let x = 1.0 + 1.8 * (a - 1.0).max(0.0);
            // 2026-12-07 (owner: "I don't see anything for lip scar"): a touch lighter and pinker at the default level.
            let t = [
                c[0] * (1.0 + 0.14 * x) + 0.065 * x,
                c[1] * (1.0 + 0.06 * x) + 0.014 * x,
                c[2] * (1.0 + 0.06 * x) + 0.022 * x,
            ];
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
    #[serde(default)]
    pub native_ink: [u8; 3],
    #[serde(default)]
    pub brows: Option<[u8; 3]>,
    #[serde(default)]
    pub beard: Option<[u8; 3]>,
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
            native_ink: [0; 3],
            brows: None,
            beard: None,
            hair: [232, 226, 216],
            two_tone: false,
            tip: [214, 178, 118],
            tip_start: 0.6,
            tip_blend: 0.2,
            eyes: [111, 143, 168],
            lips: [154, 106, 90],
            nose: 0.6,
            marks: vec![0; MARKS.len()], // 2026-12-06: no markings until picked (the slots were renumbered)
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
            serde_json::Value::Bool(b) => {
                if *b {
                    BOTH
                } else {
                    0
                }
            }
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
    S.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/timeless/looks/faces.json")).unwrap_or_default()
    })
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
        two_tone: false,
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

/// Median along this style's hair flow, calibrated against the visible ends.
pub fn gradient_center(has: Has) -> f32 {
    const MID: [[f32; 8]; 8] = [
        [0.727, 0.699, 0.608, 0.699, 0.790, 0.510, 0.625, 0.592],
        [0.769, 0.704, 0.662, 0.600, 0.637, 0.744, 0.645, 0.659],
        [0.790, 0.755, 0.589, 0.453, 0.507, 0.693, 0.518, 0.676],
        [0.744, 0.719, 0.790, 0.704, 0.747, 0.790, 0.727, 0.648],
        [0.772, 0.631, 0.736, 0.790, 0.769, 0.625, 0.736, 0.790],
        [0.790, 0.733, 0.614, 0.747, 0.790, 0.727, 0.611, 0.744],
        [0.790, 0.724, 0.752, 0.790, 0.676, 0.648, 0.790, 0.651],
        [0.784, 0.758, 0.645, 0.645, 0.704, 0.637, 0.786, 0.679],
    ];
    MID.get(has.race.wrapping_sub(1) as usize)
        .and_then(|row| row.get(has.style.wrapping_sub(1) as usize))
        .copied()
        .unwrap_or(0.6)
}
impl Has {
    pub fn detail(self, k: usize) -> Option<Kind> {
        // Galka x3 blue is empty on these faces. Keep the saved slot in place.
        if self.race == 8 && matches!(self.style, 1 | 2 | 7 | 8) && k == 22 {
            return None;
        }
        if matches!((self.race, self.style, k), (1, 7, 1 | 18) | (5, 1 | 5, 1) | (7, 1 | 2, 10 | 13)) {
            return None;
        }
        mark_kind(self.race, k)
    }
}

/// The layers a face has (the window hides the others).
pub fn layers_of(race: u8, face: u16) -> Has {
    match race_face(race, face) {
        Some(f) if race != 7 => Has { style: f.style, marks: !race_marks(race).is_empty(), race, ..f.has },
        _ => Has {
            style: race_face(7, face).map_or(0, |f| f.style),
            iris: true,
            lips: true,
            nose: true,
            marks: true,
            race: 7,
        },
    }
}

/// Any race's face as settings: its own colours (Mithra: and nearest markings); the other settings as given.
pub fn seed_any(race: u8, face: u16, keep: &Settings) -> Option<Settings> {
    if race == 7 && race_face(7, face).is_none() {
        return seed(face, keep);
    }
    let f = race_face(race, face)?;
    Some(Settings {
        native_ink: if race == 1 && f.style == 5 { [1, 0, 0] } else { [0; 3] },
        hair: f.hair,
        two_tone: false,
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
    let all =
        L.get_or_init(|| super::look_files::RACE_MASKS.iter().map(|(r, s, _)| ((*r, *s), OnceLock::new())).collect());
    let cell = all.get(&(race, style))?;
    Some(cell.get_or_init(|| {
        let files = super::look_files::RACE_MASKS.iter().find(|(r, s, _)| (*r, *s) == (race, style)).map(|x| x.2);
        let blush = super::look_files::BLUSH
            .iter()
            .find(|(r, s, _)| (*r, *s) == (race, style))
            .map_or(Vec::new(), |x| png_grey(x.2));
        let x = super::look_files::MARK_X
            .iter()
            .find(|(r, s, _)| (*r, *s) == (race, style))
            .map_or(Vec::new(), |x| x.2.iter().map(|b| png_square(b)).collect());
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
pub fn compose_race(
    rl: &'static RaceLayers,
    f: &'static RaceFace,
    tex: &[u8],
    w: u32,
    h: u32,
    s: &Settings,
    side: u8,
) -> Vec<u8> {
    compose_prep(&Prep::new(rl, f, tex.to_vec(), w, h), s, side)
}

/// What a face texture's look needs that doesn't change with the sliders, worked out once per face: the hair / iris /
/// lips / nose masks at the texture's size and the hair's grey (the strands' shading). Making a look is then a few mixes
/// a texel (the /look sliders: 2026-11-22, a look took 100+ ms a move and stuttered the game).
pub struct Prep {
    fibre_view: std::sync::OnceLock<wgpu::TextureView>,
    optical_view: std::sync::OnceLock<wgpu::TextureView>,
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
    region: Vec<u8>,
    native: Vec<native::Patch>,
    lip_surface: Vec<mouth::Lip>,

    /// The cheek blush weight at each texel (empty: none).
    bl: Vec<u8>,
    /// The texels with any marking: index, every slot's cover (m2..m4's twelve, then x1 / x2's eight), the
    /// right-side masks' seven, and (a face with sides of its own) the texel's side: LEFT, RIGHT or 0 not known.
    marks: Vec<(u32, [u8; 32], [u8; 7], u8)>,
}

mod auricle;
mod complexion;
mod ear_uv;
pub mod groom;
mod inner_uv;
mod mouth;
mod native;
mod tip_texels;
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
            // Sparse projection of the cheek motifs from each posed head.
            let mut bytes = &include_bytes!("lucent/celestial.bin")[..];
            let word = |b: &[u8]| u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
            for _ in 0..(f.race as usize - 1) * 8 + f.style as usize - 1 {
                bytes = &bytes[4 + 8 * word(bytes)..];
            }
            let mut sky = vec![[0u8; 5]; 512 * 512];
            for record in bytes[4..4 + 8 * word(bytes)].chunks_exact(8) {
                // Low 20 bits store the pixel index, the next 8 the secondary detail.
                let index = word(record);
                sky[index & 0xfffff] = [record[4], record[5], record[6], record[7], (index >> 20) as u8];
            }
            let sky_at = |x: usize, y: usize, ch: usize| {
                let u = ((x as f32 + 0.5) * 512. / w as f32 - 0.5).clamp(0., 511.);
                let v = ((y as f32 + 0.5) * 512. / h as f32 - 0.5).clamp(0., 511.);
                let row = |r: usize| {
                    let a = sky[r * 512 + u as usize][ch] as f32;
                    a + (sky[r * 512 + (u as usize + 1).min(511)][ch] as f32 - a) * u.fract()
                };
                let a = row(v as usize);
                (a + (row((v as usize + 1).min(511)) - a) * v.fract()).round() as u8
            };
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
                left[..12].copy_from_slice(&[
                    bb[1],
                    bb[2],
                    bb[3],
                    q(c3[0]),
                    q(c3[1]),
                    q(c3[2]),
                    q(c3[3]),
                    q(d[0]),
                    q(d[1]),
                    x0,
                    x1,
                    x2,
                ]);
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
                let slot = if f.race == 7 { 22 } else { 11 };
                left[if f.race == 6 { 6 } else { slot }] = sky_at(x, y, 1);
                left[match f.race {
                    4 | 6 => 9,
                    _ => slot - 1,
                }] = sky_at(x, y, 0);
                if let Some(k) = match f.race {
                    3 => Some(5),
                    5 => Some(7),
                    6 => Some(0),
                    8 => Some(8),
                    _ => None,
                } {
                    left[k] = sky_at(x, y, 2);
                }
                // Only the styles where the fringe completely obscures a
                // design receive its cheek variant. Keep the saved side and ID.
                let style = 10 * f.race + f.style;
                let alternate = match style {
                    14 => Some(19),
                    21 => Some(3),
                    32 | 37 | 44 | 48 => Some(2),
                    54 | 56 | 58 | 64 | 68 => Some(1),
                    77 => Some(10),
                    88 => Some(13),
                    _ => None,
                };
                if let Some(k) = alternate {
                    left[k] = sky_at(x, y, 3);
                }
                let detail = match style {
                    14 => Some(5),
                    37 => Some(13),
                    44 | 48 => Some(10),
                    54 | 58 => Some(23),
                    56 => Some(14),
                    64 | 68 => Some(11),
                    77 => Some(27),
                    _ => None,
                };
                if let Some(k) = detail {
                    left[k] = sky_at(x, y, 4);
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
        let mut region = groom::prepare(f, w, h, &mut tex, &mut a, &mut g);
        if (f.race, f.style, w, h) == (1, 5, 1024, 1024) {
            finish_goatee(&tex, &mut a, &mut g, &mut region);
        }
        if matches!((f.race, f.style, w, h), (6, 2 | 6, 1024, 1024)) {
            repair_wrap(f.style == 2, &mut tex, &mut a);
        }
        // Two isolated flecks immediately below the ear, disconnected
        // from both the sideburn material and the nape on Elvaan M8.
        if (f.race, f.style, w, h) == (3, 8, 1024, 1024) {
            for y in 678usize..733 {
                for x in 532..555 {
                    let i = y * 1024 + x;
                    if a[i][0] > 0 {
                        a[i][0] = 0;
                        let donor = y * 1024 + 557 + (x - 532) / 5;
                        tex.copy_within(4 * donor..4 * donor + 3, 4 * i);
                    }
                }
            }
            for y in 686usize..699 {
                for x in 564..586 {
                    let i = y * 1024 + x;
                    if a[i][0] > 0 {
                        a[i][0] = 0;
                        let donor = (y + 12) * 1024 + x;
                        tex.copy_within(4 * donor..4 * donor + 3, 4 * i);
                    }
                }
            }
        }
        // Mithra 8. The two mirrored wedges under the circlet are
        // brushed-back temple locks. Rebuild their feathered ends using
        // the mapped fall, leaving the eye, brow and metal trim alone.
        if (f.race, f.style, w, h) == (7, 8, 1024, 1024) {
            for y in 251usize..396 {
                for x in 200usize..372 {
                    let i = y * 1024 + x;
                    if a[i][2] > 0 || a[i][3] > 0 || tex[4 * i + 3] < 77 || region[i] != 0 {
                        continue;
                    }
                    let u = x as f32 - 220.;
                    let v = y as f32 - 287.;
                    let s = u - 0.54 * v - 0.002 * v * v
                        + 2.2 * (v * 0.065 + u * 0.039).sin()
                        + 1.35 * (u * 0.16 - v * 0.082).sin();
                    let wisps = 0.53 * (s * 0.48).sin()
                        + 0.29 * (s * 0.97 + 0.1 * v).sin()
                        + 0.18 * (s * 1.89 + 0.09 * v).cos();
                    let inner = smoothstep(-8., 8., u + 7. - 0.23 * v + 6. * wisps);
                    let outer = 1. - smoothstep(151., 159., u + 0.17 * v);
                    let end = 18. + 0.46 * u + 0.88 * (u - 94.).max(0.) + 5.6 * wisps;
                    let coverage = inner * outer * smoothstep(-35., -20., v) * (1. - smoothstep(end - 8., end + 7., v));
                    if coverage <= 0. {
                        continue;
                    }
                    let density = (255. * coverage).round() as u8;
                    if density <= a[i][0] && a[i][0] < 200 {
                        continue;
                    }
                    let root = 1. - smoothstep(-4., 43., v);
                    let fibre = 4.4 * (s * 2.27 + 0.15 * v).sin() + 9. * wisps;
                    let shadow = 3.8 * (1. - smoothstep(0., 21., (v + 9.).abs()));
                    let grey = 126. - 4.8 * root - shadow + 0.76 * fibre;
                    let blend = coverage.max(a[i][0] as f32 / 255.);
                    g[i] = (g[i] as f32 + blend * (grey - g[i] as f32)).round() as u8;
                    a[i][0] = a[i][0].max(density);
                    a[i][1] = (76. + 0.50 * v + 0.05 * u + 4. * wisps).clamp(31., 149.) as u8;
                }
            }
        }
        // Isolated hair-mask island on the bridge of Galka 6's nose.
        if (f.race, f.style, w, h) == (8, 6, 1024, 1024) {
            for y in 452..485 {
                for x in 40..66 {
                    a[y * 1024 + x][0] = 0;
                }
            }
        }
        if w == h {
            complexion::prepare(f, w as usize, &mut tex, &a);
            auricle::prepare(f, w as usize, &mut tex, &mut a, &mut g);
        }
        let lip_surface = if w == h { mouth::prepare(f, w as usize, &mut tex, &mut a) } else { Vec::new() };
        Prep {
            optical_view: Default::default(),
            fibre_view: Default::default(),
            rl,
            f,
            w,
            h,
            lip_surface,
            native: native::prepare(f, w, h, &tex),
            tex,
            a,
            b,
            g,
            region,
            bl,
            marks,
        }
    }
}

// Hume M 5. One continuous hair bed from the central tuft through the chin.
// The old mask left skin between islands, particularly obvious with silver.
// Keep the feathering at the silhouette and put strand detail in luminance.
fn finish_goatee(tex: &[u8], mask: &mut [[u8; 4]], grey: &mut [u8], region: &mut [u8]) {
    for y in 904..1024 {
        for x in 0..216 {
            let i = y * 1024 + x;
            if tex[i * 4 + 3] < 77 || mask[i][2] > 0 || mask[i][3] > 0 {
                continue;
            }
            let u = (x as f32 + 0.5) * 0.5;
            let v = (y as f32 + 0.5) * 0.5;
            let spread = smoothstep(6., 63., u);
            let strand = u - (v - 473.) * (0.08 + 0.44 * spread) + 0.38 * (0.31 * u - 0.14 * v).sin();
            let fibre = 0.47 * (strand * 2.21).sin()
                + 0.33 * (strand * 3.97 + 1.6).sin()
                + 0.20 * (strand * 0.83 - v * 0.07).sin();
            let top = 456. + 21. * smoothstep(6., 48., u) + 2.6 * fibre;
            let density = smoothstep(top, top + 3.6, v) * (1. - smoothstep(73., 89., u));
            let weight = mask[i][0].max((density * 255.).round() as u8);
            if weight == 0 {
                continue;
            }
            let native =
                tex[4 * i + 1] as f32 - 0.5 * (tex[4 * (i + x.min(4)) + 1] as f32 + tex[4 * (i - x.min(4)) + 1] as f32);
            let root = 1. - smoothstep(top, top + 9., v);
            mask[i][0] = weight;
            region[i] = 2;
            // Shorter, interleaved chin hairs. Vary the phase along the
            // fall and leave the edge density independent of pigment.
            let tuft = strand + 0.84 * (u * 0.21 + v * 0.19).sin();
            let fine = (tuft * 5.21 + 0.4 * (v * 0.21).sin()).cos();
            let valley = ((tuft * 0.63 + 1.3).sin() - 0.48).max(0.);
            grey[i] = (128. + 12. * fibre + 4.4 * fine - 9. * valley + 0.16 * native.clamp(-28., 28.) - 9. * root)
                .round()
                .clamp(110., 149.) as u8;
        }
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
    mouth::paint(&p.lip_surface, &mut out, tone(unit(s.lips), Tone::Lips));
    native::apply(&p.native, s, &mut out);
    eye_study::paint(&mut out, p.w as usize, p.f.race, p.f.style, s.eyes, true);
    marks_pass(p, &mut out, s, side);
    feathers::paint(p, s, &mut out);
    bleed_edges(&mut out, p.w as usize, p.h as usize);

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

pub fn ancestral_tint(s: &Settings, k: usize) -> [u8; 3] {
    const INK: [[u8; 3]; 7] =
        [[137, 189, 211], [88, 52, 121], [190, 102, 43], [111, 62, 138], [151, 38, 54], [34, 115, 111], [187, 125, 54]];
    s.mark_colours.get(k).copied().flatten().unwrap_or_else(|| INK.get(k).copied().unwrap_or(s.mark_colour))
}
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
                (on[k], sides[k], cols[k], lv[k]) =
                    (Some(MITHRA_KINDS[k]), s.mark(k), unit(s.mark_colour_of(k)), s.level_of(k, MITHRA_KINDS[k]));
            }
        }
        if (2..=8).contains(&f.style) && s.native_ink[0] != 0 {
            let k = f.style as usize - 2;
            let classic =
                [[238, 215, 183], [58, 26, 20], [126, 50, 26], [71, 34, 23], [54, 28, 18], [94, 41, 25], [79, 35, 24]];

            on[k] = Some(Ink);
            sides[k] = BOTH;
            cols[k] = unit(if s.native_ink[0] == 1 { classic[k] } else { ancestral_tint(s, k) });
            lv[k] = if s.native_ink[0] == 1 { 1. } else { s.mark_strength.clamp(0., 1.) };
        }
    } else {
        for (k, m) in race_marks(f.race).iter().enumerate() {
            if s.mark(k) != 0 {
                let j = mark_slot(f.race, k);
                (on[j], sides[j], cols[j], lv[j]) =
                    (Some(m.1), s.mark(k), unit(s.mark_colour_of(k)), s.level_of(k, m.1));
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
        if p.a[i][0] > 110 || p.a[i][2] > 80 {
            continue;
        }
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
    let mapped_eye = eye_study::supported(f.race, f.style, p.w as usize, p.h as usize);
    if p.rl.m.first().is_none_or(|m| m.is_empty()) {
        return;
    }
    let (hair, tip, eyes, lips) = (
        tone(unit(s.hair), Tone::Hair),
        tone(unit(s.tip), Tone::Hair),
        tone(unit(s.eyes), Tone::Eyes),
        tone(unit(s.lips), Tone::Lips),
    );
    let nose = [nose_grey(s.nose); 3];
    let (t0, t1) = (s.tip_start - s.tip_blend.max(0.14), s.tip_start + s.tip_blend.max(0.14));
    // Floors (hair and skin 20, iris, lips and nose 40, as the tools' preview): a layer nearly black on the face
    // (Galka lips) would blow every texel of it to white.
    let fl = [20.0, 40.0, 40.0, 40.0, 20.0];
    let [_, mi, ml, mn, _] = std::array::from_fn(|k| f.med[k].max(fl[k]) / 255.0);
    let hw = |n: f32| n.clamp(0.0, 1.0);
    let un = |v: u8| v as f32 / 255.0;
    // The hair colour at each grey, worked out once (two-tone: per texel, by its tip level).
    let two = s.two_tone && TWO_TONE;
    let exposure = groom::exposure(f);
    let hair_gain = groom::hair_gain(f);
    let brow = tone(unit(s.brows.unwrap_or(s.hair)), Tone::Hair);
    let beard = tone(unit(s.beard.unwrap_or(s.hair)), Tone::Hair);
    let one: Vec<[f32; 3]> =
        if two { Vec::new() } else { (0..256).map(|g| hair_shade(g as f32 / 255.0, hair)).collect() };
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
            // The actor shader alpha-tests this material. Reserve its
            // existing hair tag only on opaque, fully covered strands.
            if a[0] >= 208 && px[3] == 255 && (p.region[k] == 0 || (f.race == 8 && p.region[k] >= 3)) {
                px[3] = 238;
            }
            let hc = if p.region[k] == 1 || (p.region[k] == 2 && (s.beard.is_some() || (f.race, f.style) == (1, 5))) {
                hair_shade(un(p.g[k]), if p.region[k] == 1 { brow } else { beard })
            } else if two && p.region[k] == 2 && matches!((f.race, f.style), (1, 7) | (3, 8)) {
                // Facial hair follows its own shorter fall. The atlas's scalp
                // distance already starts near the tips on these two faces.
                let y = ((k / p.w as usize) as f32 + 0.5) / p.h as f32;
                let length = groom::beard_fall(f.race, y, un(a[1]));
                let blend = smoothstep(t0, t1, length);
                hair_shade(un(p.g[k]), mix(hair, tip, blend))
            } else if two {
                hair_shade(un(p.g[k]), mix(hair, tip, smoothstep(t0, t1, un(a[1]))))
            } else {
                one[p.g[k] as usize]
            };
            let hc = if p.region[k] >= 3 && s.beard.is_some() {
                mix(hc, hair_shade(un(p.g[k]), beard), (p.region[k] - 3) as f32 / 252.)
            } else {
                hc
            };
            // The calibration sample is scalp hair. Its lift on silver
            // facial hair was clipping the jaw before the sun hit it.
            let gain = if p.region[k] == 2 && matches!((f.race, f.style), (1, 7) | (3, 8)) {
                1.0 + 0.28 * (exposure - 1.0)
            } else if f.race == 8 && p.region[k] != 1 {
                // A silver mane needs less compensation than the near-black
                // reference sample. Ease each shade independently on a fade.
                let pale = smoothstep(0.19, 0.53, luma(hc));
                exposure * (1. - 0.19 * pale)
            } else {
                exposure
            };
            let gain = if p.region[k] == 1 {
                gain
            } else if p.region[k] == 2 && (f.race, f.style) != (1, 5) {
                gain * (0.65 + 0.35 * hair_gain)
            } else {
                gain * hair_gain
            };
            // Match hair follows the scalp response across the top of the
            // sideburn. Ease into the lower beard calibration by the jaw.
            // The independent beard control retains its original response.
            let gain = if p.region[k] == 2 && s.beard.is_none() && matches!((f.race, f.style), (1, 7) | (3, 8)) {
                let y = ((k / p.w as usize) as f32 + 0.5) / p.h as f32;
                let fade = smoothstep(0.622, 0.744, y);
                gain + (1. - fade) * (exposure * hair_gain - gain)
            } else {
                gain
            };
            let corrected = hc.map(|v| {
                let linear = v * gain;
                if linear > 0.88 { 0.88 + 0.12 * ((linear - 0.88) / 0.12).tanh() } else { linear }
            });
            c = mix(c, corrected, un(a[0]));
        }
        // Iris, lips, nose: their highlights eased (a dark layer's median would blow them to white).
        let knee = |g: f32| if g > 0.5 { 0.5 + (g - 0.5) * 0.4 } else { g };
        if !mapped_eye && a[2] > 0 {
            c = mix(c, iris_shade(hw(knee(l * 0.5 / mi)), l, eyes), un(a[2]));
        }
        if a[3] > 0 && p.lip_surface.is_empty() && f.has.lips {
            // 2026-12-07: capped, so the mask's edge on lighter skin (the mouth corners) doesn't lift to white specks.
            c = mix(c, shade(hw(knee(l * 0.5 / ml).min(0.6)), lips), un(a[3]));
        }
        if bw > 0 && a[0] < 96 && a[2] < 64 && a[3] < 64 {
            // Avoid a clipped flat centre at full strength.
            c = blush(c, un(bw).powf(0.82) * s.blush.clamp(0.0, 1.0));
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
    let wl = (0.22 + 0.23 * (1.0 - k)) * (1.0 - 0.7 * k);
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
        Ok(info)
            if info.width == info.height
                && info.color_type == png::ColorType::Grayscale
                && info.bit_depth == png::BitDepth::Eight =>
        {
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
    L[k as usize - 1].get_or_init(|| {
        let mut layer = match k {
            1 => style_layers!("1"),
            2 => style_layers!("2"),
            3 => style_layers!("3"),
            4 => style_layers!("4"),
            5 => style_layers!("5"),
            6 => style_layers!("6"),
            7 => style_layers!("7"),
            _ => style_layers!("8"),
        };
        // Legacy preview atlases predate the separate dye maps.
        let at = (48 + k as usize - 1) * 512 * 512;
        let map = &include_bytes!("lucent/style_dye.bin")[at..at + 512 * 512];
        for (i, pixel) in layer.m1.chunks_exact_mut(4).enumerate() {
            if pixel[0] > 0 {
                pixel[1] = map[(i / 1024 / 2) * 512 + (i % 1024) / 2];
            }
        }
        layer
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
    eye_study::paint(&mut out, rows, 7, style, s.eyes, false);
    out
}

fn compose_into(l: &Layers, s: &Settings, side: u8, skin_mid: f32, at: usize, out: &mut [u8]) {
    let on: Vec<bool> = (0..MARKS.len()).map(|k| s.mark(k) & side != 0).collect();
    let cols: Vec<[f32; 3]> = (0..MARKS.len()).map(|k| unit(s.mark_colour_of(k))).collect();
    let (hair, tip, eyes, lips, mark) = (
        tone(unit(s.hair), Tone::Hair),
        tone(unit(s.tip), Tone::Hair),
        tone(unit(s.eyes), Tone::Eyes),
        tone(unit(s.lips), Tone::Lips),
        unit(s.mark_colour),
    );
    let ng = nose_grey(s.nose);
    let nose = [ng; 3];
    let (t0, t1) = (s.tip_start - s.tip_blend.max(0.14), s.tip_start + s.tip_blend.max(0.14));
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
        let (x1, x2, x3, x4, x5) =
            (&l.x1[o..o + 4], &l.x2[o..o + 4], &l.x3[o..o + 4], &l.x4[o..o + 4], &l.x5[o..o + 4]);
        let cover = [
            m2[1], m2[2], m2[3], m3[0], m3[1], m3[2], m3[3], m4[0], m4[1], m2[0], m4[2], m4[3], x1[0], x1[1], x1[2],
            x1[3], x2[0], x2[1], x2[2], x2[3], x3[0], x3[1], x3[2], x3[3], x4[0], x4[1], x4[2], x4[3], x5[0], x5[1],
            x5[2],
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
pub fn start_for(race: u8, face: u16) -> Option<Settings> {
    let mut s = seed_any(race, face, &Settings::default())?;
    s.on = true;
    Some(s)
}
mod eye_study;

mod feathers;

// Only style 3's original white crest has a dark contrasting undercoat.
// Custom pigment and the two-tone gradient must remain authoritative.
fn original_crest(race: u8, face: u16, s: &Settings) -> bool {
    race == 8 && !s.two_tone && race_face(race, face).is_some_and(|f| f.style == 3 && f.hair == s.hair)
}

// Restore the wrap on Tarutaru F2 and F6. The two knots occupy the
// same panels. Keep F2's original copper and silver weave, extending
// intact threads over the damaged triangle. F6 has vertical hair in
// the uncoloured strip, so wind a russet leather cord around it.
fn repair_wrap(copper: bool, tex: &mut [u8], mask: &mut [[u8; 4]]) {
    for y in 568usize..=664 {
        let lo = if copper { 571 } else { 574 };
        let hi = if copper { 650 } else { 662 };
        if y < lo || y >= hi {
            continue;
        }
        let mut row = [[0u8; 3]; 32];
        for (k, s) in row.iter_mut().enumerate() {
            let i = 4 * (y * 1024 + 370 + k);
            s.copy_from_slice(&tex[i..i + 3]);
        }
        for x in 343usize..=458 {
            let i = y * 1024 + x;
            let u = (x as f32 - 400.) / 57.;
            let v = (y - lo) as f32 / (hi - lo) as f32;
            let sample = (x as isize - 370).rem_euclid(62);
            let thread = row[31 - sample.abs_diff(31)];
            let t = ((x as f32 - 387.) / 14.).clamp(0., 1.) + ((378. - x as f32) / 8.).clamp(0., 1.);
            let turns = 7. * v + 0.27 * u * (std::f32::consts::PI * v).sin();
            let roll = (turns.fract() * std::f32::consts::PI).sin();
            let detail = 0.03 * (turns * 19. + u * 1.4).sin();
            let rim = !(0.15..0.85).contains(&v);
            let colour = if rim { [165., 116., 75.] } else { [108., 64., 48.] };
            let light = (0.56 + 0.48 * roll + detail) * (1. - 0.09 * u * u);
            for ch in 0..3 {
                let dst = tex[4 * i + ch] as f32;
                let pixel = if copper { dst + (thread[ch] as f32 - dst) * t } else { colour[ch] * light };
                tex[4 * i + ch] = pixel.round() as u8;
            }
            mask[i][0] = 0;
        }
    }
}

fn luminous_marks(p: &Prep, out: &mut [u8], s: &Settings, side: u8, light: &mut [u8], stage: u8) {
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
                (on[k], sides[k], cols[k], lv[k]) =
                    (Some(MITHRA_KINDS[k]), s.mark(k), unit(s.mark_colour_of(k)), s.level_of(k, MITHRA_KINDS[k]));
            }
        }
        if (2..=8).contains(&f.style) && s.native_ink[0] != 0 {
            let k = f.style as usize - 2;
            let classic =
                [[238, 215, 183], [58, 26, 20], [126, 50, 26], [71, 34, 23], [54, 28, 18], [94, 41, 25], [79, 35, 24]];

            on[k] = Some(Ink);
            sides[k] = BOTH;
            cols[k] = unit(if s.native_ink[0] == 1 { classic[k] } else { ancestral_tint(s, k) });
            lv[k] = if s.native_ink[0] == 1 { 1. } else { s.mark_strength.clamp(0., 1.) };
        }
    } else {
        for (k, m) in race_marks(f.race).iter().enumerate() {
            if s.mark(k) != 0 {
                let j = mark_slot(f.race, k);
                (on[j], sides[j], cols[j], lv[j]) =
                    (Some(m.1), s.mark(k), unit(s.mark_colour_of(k)), s.level_of(k, m.1));
            }
        }
    }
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
        if p.a[i][0] > 110 || p.a[i][2] > 80 {
            continue;
        }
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
                let mcj = if stage >= 3 && matches!(kind, Ink) {
                    let index = i * 4 + 3;
                    light[index] = light[index].max((*v as f32 * lv[j]).round() as u8);
                    [0.83, 0.922, 1.]
                } else {
                    cols[j].map(|x| (x * sk).min(1.0))
                };
                c = mark_blend(*kind, c, mcj, (*v as f32 / 255.0 * lv[j]).min(3.0), rosy);
            }
        }
        for k in 0..3 {
            px[k] = (c[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
}

// Local HD material. All coverage/energy uses independent linear channels;
// the original texture's alpha is always restored, including the thin cutouts.
use crate::{
    dat::{character::Character, zone::Texture},
    render::{ActorGpu, Gpu, ZoneRenderer},
};
struct Portrait {
    colour: Texture,
    light: Vec<u8>,
}
fn rgb_byte(c: [f32; 3]) -> [u8; 3] {
    c.map(|v| (v * 255.).round().clamp(0., 255.) as u8)
}
fn from_bytes(p: &[u8]) -> [f32; 3] {
    [p[0], p[1], p[2]].map(|v| v as f32 / 255.)
}
fn skin_key(p: &Prep) -> ([f32; 3], u32) {
    let mut all: Vec<_> = p
        .tex
        .chunks_exact(4)
        .step_by(11)
        .enumerate()
        .filter(|(j, c)| {
            let a = p.a[j * 11];
            c[3] > 190 && a[0] < 12 && a[2] < 8 && a[3] < 12 && c[0] > 40 && c[0] > c[2]
        })
        .map(|(_, c)| from_bytes(c))
        .collect();
    all.sort_unstable_by(|a, b| luma(*a).total_cmp(&luma(*b)));
    let skin = all.get(all.len() / 2).copied().unwrap_or([0.67, 0.52, 0.44]);
    let bits = skin.map(|v| (v * 31.).round() as u32);
    (skin, (bits[0] << 10) | (bits[1] << 5) | bits[2])
}

fn lucent_face(p: &Prep, initial: &Settings, side: u8, stage: u8, skin: [f32; 3], eye: u8) -> Portrait {
    let (race, style) = (p.f.race, p.f.style);
    let small = matches!(race, 5 | 6 | 8);
    let mut s = initial.clone();
    // Preserve the visitor's pigment until the final stage. Use the HD
    // compositor's own calibrated exposure, facial hair and bright shoulder.
    if stage >= 1 {
        s.eyes = if eye == 2 { [56, 129, 220] } else { [87, 186, 240] };
    }
    if stage >= 2 {
        s.two_tone = true;
        s.tip = if small { [192, 219, 251] } else { [220, 239, 255] };
        s.tip_start = if small { 0.745 } else { 0.616 };
        s.tip_blend = if small { 0.245 } else { 0.343 };
        if stage == 4 {
            s.hair = match race {
                1 | 3 => [48, 75, 122],
                4 => [65, 90, 148],
                7 => [62, 99, 155],
                8 => [52, 75, 110],
                _ => [62, 92, 146],
            };
            s.brows = Some([53, 65, 89]);
            if (race, style) == (1, 7) {
                s.beard = Some([86, 116, 151]);
            } else if s.beard.is_some() {
                s.beard = Some([132, 161, 189]);
            }
        }
    }
    let mut out = p.tex.clone();
    if stage == 4 {
        native::apply(&p.native, &s, &mut out);
    }
    let mut light = vec![0u8; out.len()];
    let mid = luma(skin).max(0.15);
    let scalar = if small { 0.952 } else { 1. };
    let per = (p.h as usize).div_ceil(5) * p.w as usize * 4;
    std::thread::scope(|sc| {
        for (j, (colour, map)) in out.chunks_mut(per).zip(light.chunks_mut(per)).enumerate() {
            let s = &s;
            sc.spawn(move || {
                let offset = j * per / 4;
                compose_race_rows(p, colour, offset, s, side);
                for (k, (px, l)) in colour.chunks_exact_mut(4).zip(map.chunks_exact_mut(4)).enumerate() {
                    let i = offset + k;
                    let a = p.a[i].map(|v| v as f32 / 255.);
                    let fibre = if p.region[i] == 0 || race == 8 && p.region[i] >= 3 { a[0] } else { 0. };
                    if stage >= 2 {
                        let end = if small {
                            smoothstep(0.57, 0.972, a[1]).powf(1.48) * 0.66
                        } else {
                            smoothstep(0.34, 0.983, a[1]).powf(1.45)
                        };
                        let ridge = (0.34 + (p.g[i] as f32 / 255. - 0.32) * 2.45).clamp(0.12, 1.);
                        l[0] = (255. * fibre).round() as u8;
                        l[1] = (255. * fibre * end * ridge).round() as u8;
                    }
                    if stage != 4 || a[0] >= 0.999 || px[3] < 52 {
                        continue;
                    }
                    let c = from_bytes(px);
                    let lum = luma(c);
                    let rose = ((c[0] - c[1]) - (skin[0] - skin[1]) * (lum / mid)).clamp(-0.12, 0.21);
                    let ratio = (lum / mid).clamp(0., 2.);
                    let value = if ratio < 1.0 {
                        0.69 * ratio.powf(0.862)
                    } else {
                        0.69 + 0.198 * ((ratio - 1.) * 1.96).tanh()
                    };
                    let porcelain = [
                        value * 1.032 + rose * 0.19,
                        value * 1.013 - rose * 0.032,
                        value * 1.059 + 0.018 - rose * 0.09,
                    ]
                    .map(|x| x * scalar);
                    // Preserve dark lash lines, nose leather, minor warm details and saturated fittings.
                    let metal = smoothstep(0.52, 0.72, c[0] - c[2]) * smoothstep(0.49, 0.83, c[0]);
                    let ash = mix(porcelain, c, (0.055 + 0.47 * metal).clamp(0., 1.));
                    let amount = (1. - a[0]) * (1. - a[2]) * (1. - 0.85 * a[3]);
                    px[..3].copy_from_slice(&rgb_byte(mix(c, ash, amount)));
                }
            });
        }
    });
    let lip = if stage == 4 { [0.652, 0.516, 0.551] } else { tone(unit(s.lips), Tone::Lips) };
    mouth::paint(&p.lip_surface, &mut out, lip);
    if stage != 4 {
        native::apply(&p.native, &s, &mut out);
    }
    if stage >= 3 {
        native::ink_light(&p.native, &s, &mut light);
    }
    eye_study::lucent(&mut out, p.w as usize, race, style, s.eyes, true, &mut light, if stage > 0 { eye } else { 0 });
    luminous_marks(p, &mut out, &s, side, &mut light, stage);
    if stage == 4 {
        eye_study::aperture(&mut light, p.w as usize, race, style);
    }
    feathers::paint(p, &s, &mut out);
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        px[3] = p.tex[4 * i + 3];
        if px[3] < 77 {
            light[4 * i..4 * i + 4].fill(0);
        }
    }
    bleed_edges(&mut out, p.w as usize, p.h as usize);
    Portrait { colour: Texture::new("Luminous portrait".into(), 0, p.w, p.h, out), light }
}

pub(crate) struct Plate {
    p: std::sync::Arc<Prep>,
    s: Settings,
    skin: [f32; 3],
    si: u32,
    eye: u8,
    race: u8,
    face: u16,
}
pub(crate) struct Exposure {
    plate: std::sync::Arc<Plate>,
    left: Portrait,
    right: Option<Portrait>,
    stage: u8,
}
impl Plate {
    pub(crate) fn prepare(ch: &Character, race: u8, face: u16) -> anyhow::Result<std::sync::Arc<Self>> {
        use anyhow::Context;
        let name = ch.face_texture.as_ref().context("Missing face atlas")?;
        let f = race_face(race, face).context("Unknown appearance")?;
        let rl = race_layers(race, f.style).context("Missing face layers")?;
        let t = ch.textures.iter().find(|t| t.name == *name).context("Face atlas")?;
        let p = std::sync::Arc::new(Prep::new(rl, f, t.rgba().to_vec(), t.width, t.height));
        let (skin, si) = skin_key(&p);
        let s = start_for(race, face).context("Missing appearance settings")?;
        let eye = 3; // Crystal blue with the fine gold ring.
        Ok(std::sync::Arc::new(Self { p, s, skin, si, eye, race, face }))
    }
    pub(crate) fn expose(self: &std::sync::Arc<Self>, stage: u8) -> Exposure {
        let make = |side| lucent_face(&self.p, &self.s, side, stage, self.skin, self.eye);
        Exposure { plate: self.clone(), left: make(LEFT), right: self.s.one_sided().then(|| make(RIGHT)), stage }
    }
}
/// Only the finished bindings survive a Keeper leaving sight. CPU masks
/// and intermediate images are released after the first upload.
pub(crate) struct Print {
    left: wgpu::BindGroup,
    right: Option<wgpu::BindGroup>,
    glow: [f32; 3],
}
impl Print {
    pub(crate) fn attach(&self, ch: &Character, actor: &mut ActorGpu) -> anyhow::Result<()> {
        use anyhow::Context;
        let name = ch.face_texture.as_ref().context("Missing face atlas")?;
        let slot = actor.texture_slot(&[name]).context("Missing face geometry")?;
        if let Some(right) = &self.right {
            actor.set_texture_sides(slot, &self.left, right);
        } else {
            actor.set_texture(slot, &self.left);
        }
        actor.gullwatch = self.glow;
        Ok(())
    }
}

impl Exposure {
    pub(crate) fn apply(
        self,
        renderer: &ZoneRenderer,
        gpu: &Gpu,
        ch: &Character,
        actor: &mut ActorGpu,
        height: f32,
    ) -> anyhow::Result<()> {
        self.upload(renderer, gpu, height).attach(ch, actor)
    }
    pub(crate) fn upload(self, renderer: &ZoneRenderer, gpu: &Gpu, height: f32) -> Print {
        let p = &self.plate.p;
        let f = p.f;
        let (race, face, si, stage, eye) =
            (self.plate.race, self.plate.face, self.plate.si, self.stage, self.plate.eye);
        let make = |image: &Portrait| {
            renderer.lucent_portrait(
                gpu,
                &image.colour,
                &image.light,
                race,
                f.style,
                crate::render::KeeperField {
                    anatomy: eye_study::anatomy,
                    optical: &p.optical_view,
                    join_beard: matches!((race, f.style), (3, 8)),
                    view: &p.fibre_view,
                    mask: &p.a,
                    shade: &p.g,
                    region: &p.region,
                },
            )
        };
        let left = make(&self.left);
        let right = self.right.as_ref().map(make);
        let word = si | ((stage as u32) << 15) | (((race as u32) & 7) << 18) | (((f.style - 1) as u32) << 21);
        log::debug!("Lucent {race}:{face} style {}, {}x{} stage {stage} iris {eye}", f.style, p.w, p.h);
        Print { left, right, glow: [if stage > 0 { 1.0 } else { 0. }, height, word as f32] }
    }
}
pub(crate) fn dress(
    renderer: &ZoneRenderer,
    gpu: &Gpu,
    ch: &Character,
    actor: &mut ActorGpu,
    race: u8,
    face: u16,
    stage: u8,
    height: f32,
) -> anyhow::Result<()> {
    Plate::prepare(ch, race, face)?.expose(stage).apply(renderer, gpu, ch, actor, height)
}
