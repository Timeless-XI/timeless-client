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

// The same scar can cross a bright cheek and a shaded jaw. Conserve
// local contrast and skin hue, with a fine recessed centre and a
// softer raised margin. A stronger slider changes the tissue response,
// independently of the coverage at the edge.
fn healed(skin: [f32; 3], cover: f32, level: f32, relief: f32) -> [f32; 3] {
    if level <= 0. || cover <= 0. {return skin;}
    let lum = luma(skin).clamp(0.,1.);
    let depth = 0.61 * level.min(1.) + 0.39 * ((level - 1.).max(0.) * 0.5).sqrt();
    // Hold the soft edge of narrow strokes through the first two mips.
    // Leave the original contour and completely clear texels alone.
    let ink = cover.clamp(0.,1.);
    let mix_in = depth * (ink + 0.76 * ink * (1. - ink));
    // A narrow line of desaturated healed tissue with a warm undertone.
    // The scar follows the original pores even at maximum intensity.
    let lift = (0.078 + 0.143*lum) * (1. - 0.68*smoothstep(0.54,0.98,lum));
    let light = (lift + 0.109*relief.clamp(-1.,1.)*lum.sqrt()) * smoothstep(0.,0.09,lum);
    let warmth = [0.052, -0.039, -0.009];
    std::array::from_fn(|j| {
        let v = skin[j];
        let delta = light + warmth[j]*(0.22+0.94*lum) + 0.115*(lum-v);
        let room = if delta>0. {1.-v} else {v};
        let extent = room.max(0.001);
        (v + mix_in*extent*(delta/extent).tanh()).clamp(0.,1.)
    })
}

// Atlas positions on the visible skin of each specific head. The source
// UV runs from 0 to 1 across the full face texture regardless of HD scale.
// The taper terminates at the brow. Never change the user's side or level.
#[derive(Clone, Copy)]
struct BrowStroke {
    slot: usize,
    origin: [f32; 2],
    delta: [f32; 2],
    radius: f32,
    inv_len2: f32,
}

fn brow_stroke(style: u8) -> Option<BrowStroke> {
    // One unit is 1/255 of a full atlas. Left and right use the same
    // surface coordinates and separate, existing material passes.
    let (slot, x, y, x1, y1, radius): (usize, f32, f32, f32, f32, f32) = match style {
        14 => (13, 12., 136.5, 17.8, 149., 1.43),
        38 => (19, 54., 99., 44., 118., 1.29),
        44 => (19, 26., 114., 17., 128., 1.5),
        45 => (19, 50., 89.3, 39.5, 97., 1.23),
        48 => (19, 25., 111., 34., 125., 1.37),
        64 => (14, 26., 117., 18.3, 132., 1.5),
        68 => (14, 29., 118., 22., 133., 1.12),
        71 => (27, 78., 81., 66., 112., 1.95),
        72 => (27, 85., 84., 72., 110., 1.96),
        73 => (27, 57., 96., 46., 114.5, 2.05),
        83 => (22, 40., 62., 32., 84., 1.53),
        85 => (22, 74., 83., 56., 100., 1.65),
        _ => return None,
    };
    let delta = [x1 - x, y1 - y];
    Some(BrowStroke {
        slot,
        origin: [x, y],
        delta,
        radius,
        inv_len2: 1. / (delta[0] * delta[0] + delta[1] * delta[1]),
    })
}

impl BrowStroke {
    fn coverage(self, u: f32, v: f32) -> f32 {
        let x = 255. * u - self.origin[0];
        let y = 255. * v - self.origin[1];
        if x.abs() > self.delta[0].abs() + 3. || y.abs() > self.delta[1].abs() + 3. {
            return 0.;
        }
        let [dx, dy] = self.delta;
        let t = (x * dx + y * dy) * self.inv_len2;
        if t <= 0. || t >= 1. {
            return 0.;
        }
        let taper = smoothstep(0., 0.31, t) * (1. - smoothstep(0.63, 1., t));
        let bend = 0.24 * (t * 8. - 0.85).sin() * taper;
        let width = self.radius * (0.44 + 0.56 * taper);
        let d = ((x * dy - y * dx) * self.inv_len2.sqrt() - bend).abs();
        0.94 * taper * (1. - smoothstep(width - 0.42, width + 0.42, d))
    }
}

#[test]
fn fringe_brow_strokes_reach_only_their_scar_slot() {
    let mut n = 0;
    for r in 1..=8u8 {
        for cut in 1..=8u8 {
            let Some(line) = brow_stroke(r * 10 + cut) else { continue };
            n += 1;
            let face = layers_of(r, u16::from(cut - 1) * 2);
            assert_eq!(face.detail(line.slot), Some(Kind::Scar));
            let at = |t: f32| line.coverage((line.origin[0] + t * line.delta[0]) / 255.,
                                           (line.origin[1] + t * line.delta[1]) / 255.);
            assert_eq!(at(-0.1), 0.);
            assert_eq!(at(1.1), 0.);
            assert!(at(0.5) > 0.8);
            assert_eq!(line.coverage(0., 0.), 0.);
        }
    }
    assert_eq!(n, 12);
}


// Cache only signed relief for the scar slots. Each face has at most
// seven. Mirrored and unmirrored assets share the same left/right test.
fn scar_relief(marks: &mut [(u32,[u8;32],[i8;7])], race:u8, w:usize, h:usize) {
    let mut plane = vec![0u8; w*h];
    let d = (w / 512).max(1);
    for (id,k) in (0..32).filter(|&k| mark_kind(race,k)==Some(Scar)).take(7).enumerate() {
        let j=mark_slot(race,k);
        for &(i,ref mask,_) in marks.iter(){plane[i as usize]=mask[j];}
        for (i,mask,relief) in marks.iter_mut(){
            if mask[j]==0 {continue;}
            let i=*i as usize;
            let (x,y)=(i%w,i/w);
            if x<d || x+d>=w || y<d || y+d>=h {continue;}
            let centre=plane[i] as f32;
            let avg=(plane[i-d] as f32+plane[i+d] as f32+plane[i-w*d] as f32+plane[i+w*d] as f32)*0.25;
            let slope=(plane[i+w*d] as f32-plane[i-w*d] as f32)/255.;
            // A shallow trough where the mask peaks, a soft rim either side.
            let rim=4.*(centre/255.)*(1.-centre/255.);
            let flank=(plane[i+d] as f32-plane[i-d] as f32)/255.;
            let height=0.39*rim+(avg-centre)/168.+0.54*slope+0.30*flank;
            relief[id]=(127.*height.clamp(-1.,1.)).round() as i8;
        }
    }
}

#[cfg(test)]
#[test]
fn scar_edges_do_not_leak_on_to_unmarked_skin() {
    let mut marks = vec![(12u32,[0u8;32],[0i8;7]), (13,[0;32],[0;7]), (18,[0;32],[0;7])];
    marks[0].1[13] = 255;
    marks[1].1[13] = 91;
    scar_relief(&mut marks,1,5,5);
    assert!(marks[0].2[0]<0 && marks[1].2[0]>marks[0].2[0]);
    assert_eq!(marks[2].2,[0;7]);
    assert_eq!(&marks[0].2[1..], &[0i8;6]);
    for skin in [[0.,0.,0.], [0.35,0.2,0.14], [0.91,0.81,0.7]] {
        for edge in [-1.,0.,1.] {
            assert_eq!(healed(skin,0.,3.,edge),skin);
            assert_eq!(healed(skin,0.25,0.,edge),skin);
            for level in [0.1,0.5,1.,2.,3.] {
                assert!(healed(skin,0.3,level,edge).iter().all(|v| (0.0..=1.0).contains(v)));
            }
        }
    }
}

#[cfg(test)]
#[test]
fn texture_responds_to_scar_level_without_turning_white() {
    for base in [[0.16,0.09,0.07],[0.53,0.39,0.31],[0.86,0.77,0.68]] {
        assert_eq!(healed(base, 0., 3., 1.), base);
        assert_eq!(healed(base, 1., 0., 1.), base);
        let weak=healed(base,1.,0.5,0.);
        let mid=healed(base,1.,1.,0.);
        let high=healed(base,1.,3.,0.);
        assert!(luma(high)>luma(mid) && luma(mid)>luma(weak) && luma(weak)>luma(base));
        assert!(high.iter().all(|&v|v<0.99));
        assert!(luma(healed(base,1.,1.,0.7))>luma(healed(base,1.,1.,-0.7)));
    }
    for race in 1..=8 {
        assert!((0..32).filter(|&k|mark_kind(race,k)==Some(Scar)).count()<=7);
    }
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
            // Ease the edge without losing fine star points. Transfer
            // a little of the local complexion into lighter pigments.
            let strength = (0.80-0.105*smoothstep(0.01,0.44,lm-lc))*a;
            let pigment = std::array::from_fn(|i| t[i]*(1.+0.10*(c[i]-lc)));
            mix(c, pigment, strength)
        }
        // The skin itself, darker and warmer (Tarutaru: rosy). A skin detail's weight runs past 1 when its intensity
        // is turned up (owner 2026-12-06 evening: "a stronger intensity slider"): then it covers more and goes deeper.
        Freckle => {
            let t = if rosy { [0.78, 0.6, 0.55] } else { [0.66, 0.55, 0.48] };
            let t = t.map(|v: f32| v.powf(1.0 + 1.3 * (a - 1.0).max(0.0)));
            mix(c, [c[0] * t[0], c[1] * t[1], c[2] * t[2]], (a * 0.78).min(0.95))
        }
        Scar => healed(c,a.min(1.),a.max(1.),0.),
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
    pub native_ink: [u8;3],
    /// HD lobe studs. Zero keeps the original ear.
    #[serde(default)]
    pub earrings: u8,
    /// Original pigment family. The physical HD head may be the A mesh
    /// in both cases. Keep this separate from the editable hair colour.
    #[serde(default)]
    pub palette_b: bool,
    #[serde(default)]
    pub brows: Option<[u8;3]>,
    #[serde(default)]
    pub beard: Option<[u8;3]>,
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
            earrings:0, palette_b:false, native_ink:[0;3], brows: None, beard: None,
            hair: [232, 226, 216],
            two_tone: false,
            tip: [214, 178, 118],
            tip_start: 0.6,
            tip_blend: 0.2,
            eyes: [111, 143, 168],
            lips: [154, 106, 90],
            nose: 0.6,
            marks: vec![0; MARKS.len()],   // 2026-12-06: no markings until picked (the slots were renumbered)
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
pub fn gradient_center(has:Has)->f32 {
    const MID: [[f32;8];8] = [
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
                        .copied().unwrap_or(0.6)
}
impl Has {
    pub fn detail(self, k: usize) -> Option<Kind> {
        // Galka x3 blue is empty on these faces. Keep the saved slot in place.
        if self.race == 8 && matches!(self.style, 1 | 2 | 7 | 8) && k == 22 {
            return None;
        }
        if matches!((self.race,self.style,k),(1,7,1|18)) {return None;}
        mark_kind(self.race, k)
    }
}

/// The layers a face has (the window hides the others).
pub fn layers_of(race: u8, face: u16) -> Has {
    match race_face(race, face) {
        Some(f) if race != 7 => Has { style: f.style, marks: !race_marks(race).is_empty(), race, ..f.has },
        _ => Has { style: race_face(7,face).map_or(0,|f| f.style), iris: true, lips: true, nose: true, marks: true, race: 7 },
    }
}

/// Any race's face as settings: its own colours (Mithra: and nearest markings); the other settings as given.
pub fn seed_any(race: u8, face: u16, keep: &Settings) -> Option<Settings> {
    if race == 7 && race_face(7, face).is_none() {
        return seed(face, keep);
    }
    let f = race_face(race, face)?;
    Some(Settings {
        earrings: if earring_options(race,f.style).iter().any(|x|x.0==keep.earrings) { keep.earrings } else { 0 },
        palette_b: face<16 && face%2==1,
        native_ink: if race==1 && f.style==5 {[1,0,0]} else {[0;3]},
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
type FaceRequest = (MadeKey, Settings);

// Keep slider feedback on the same face. A finished upload for a different
// atlas, or for a change already undone, must never replace the selected face.
fn align_face<T>(
    want: &FaceRequest,
    made: &mut Option<FaceRequest>,
    current: &mut Option<(T, Option<T>)>,
    pending: &mut Option<(u64, T, Option<T>, FaceRequest)>,
) {
    if made.as_ref().is_some_and(|shown| shown.0 != want.0) {
        *current = None;
        *made = None;
    }
    if pending.as_ref().is_some_and(|p| p.3.0 != want.0 || (made.as_ref() == Some(want) && &p.3 != want)) {
        *pending = None;
    }
}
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
    heritage: Option<heritage::Guide>,
    fibre_view: std::sync::OnceLock<wgpu::TextureView>,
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
    stripes: [Vec<native::Stripe>;2],
    native: Vec<native::Patch>,
    lip_surface: Vec<mouth::Lip>,

    /// The cheek blush weight at each texel (empty: none).
    bl: Vec<u8>,
    /// Sparse coverage for all motifs and signed relief for the scars.
    marks: Vec<(u32, [u8;32], [i8;7])>,
}

pub mod groom;
mod native;
mod mouth;
mod inner_uv;
mod complexion;
mod tip_texels;
mod auricle;

/// Stable IDs for look codes. Hair-covered ears never expose controls.
pub fn earring_options(race:u8,style:u8) -> &'static [(u8,&'static str)] {
    if !(1..=8).contains(&style) {return &[];}
    match (race,style) {
        (1,1)|(2,3|4) => &[],
        (1,_) => &[(0,"Off"),(1,"Gold"),(2,"Silver"),(3,"Trio"),(4,"Garnet")],
        (3|5,_) => &[(0,"Off"),(1,"Gold"),(2,"Silver"),(3,"Trio")],
        (2|4|6|7,_) => &[(0,"Off"),(1,"Gold"),(2,"Silver"),(3,"Trio"),(5,"Star"),(6,"Timeless")],
        _ => &[],
    }
}
mod ear_uv;
impl Prep {
    pub fn new(rl: &'static RaceLayers, f: &'static RaceFace, tex: Vec<u8>, w: u32, h: u32) -> Self {
        let n = (w * h) as usize;
        // Mithra: the face's own markings out of the look (owner 2026-11-24), the skin there only; the custom
        // markings take their place.
        let un = mithra_unmark(f, w, h);
        let mut tex = tex;

        if let Some(un) = &un {
            for (t,u) in tex.chunks_exact_mut(4).zip(un.chunks_exact(4)) {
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
        let (m3,m4) = (rl.m.get(2),rl.m.get(3));
        if let (Some(m3), Some(m4)) = (m3, m4) {
            let ks = mask_scale(rl, w, f.race);
            // Sparse projection of the cheek motifs from each posed head.
            let style=10*f.race+f.style;
            let mut sky=vec![[0u8;6];512*512];
            for record in celestial_stencil(style).chunks_exact(8) {
                // Low 20 bits store the pixel index, the next 8 the secondary detail.
                let index=celestial_word(record);
                sky[index&0xfffff]=[record[4],record[5],record[6],record[7],(index>>20) as u8,0];
            }
            under_fringe(style,&mut sky);
            let brow = brow_stroke(style);
            let sky_at=|x:usize,y:usize,ch:usize| {
                let u=((x as f32+0.5)*512./w as f32-0.5).clamp(0.,511.);
                let v=((y as f32+0.5)*512./h as f32-0.5).clamp(0.,511.);
                let row=|r:usize| {
                    let a=sky[r*512+u as usize][ch] as f32;
                    a+(sky[r*512+(u as usize+1).min(511)][ch] as f32-a)*u.fract()
                };
                let a=row(v as usize);
                (a+(row((v as usize+1).min(511))-a)*v.fract()).round() as u8
            };
            // Mithra's x1..x5 are markings; another race's x1..x3 are, and its fourth (sd) is each texel's side.
            let p_x = &rl.x[..rl.x.len().min(if f.race == 7 { 5 } else { 3 })];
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
                if let Some(stroke) = brow {
                    let u = (x as f32 + 0.5) / w as f32;
                    let v = (y as f32 + 0.5) / h as f32;
                    left[stroke.slot] = q(stroke.coverage(u, v));
                }
                if style==75 && w==1024 && h==1024 {
                    // The old nick was outside the tail of the eyebrow.
                    // End just above the dark brow and fade into it.
                    let phase=(y as f32-359.)/63.;
                    let mid=187.-28.*phase+0.9*(phase*8.).sin();
                    let d=(x as f32-mid).abs();
                    let taper=smoothstep(0.,0.34,phase)*(1.-smoothstep(0.66,1.,phase));
                    let width=1.4+2.95*taper;
                    left[27]=q((1.-smoothstep(width-1.1,width+1.2,d))*taper*0.93);
                }
                let slot=if f.race==7 {22} else {11};
                left[if f.race==6 {6} else {slot}]=sky_at(x,y,1);
                left[match f.race {4|6=>9, _=>slot-1}]=sky_at(x,y,0);
                if let Some(k)=match f.race {3=>Some(5),5=>Some(7),6=>Some(0),8=>Some(8),_=>None} {
                    left[k]=sky_at(x,y,2);
                }
                // Only the styles where the fringe completely obscures a
                // design receive its cheek variant. Keep the saved side and ID.
                let alternate=match style {
                    14=>Some(19),21=>Some(3),32|37|44|48=>Some(2),51|52|54|55|56|58|62|64|66|68=>Some(1),
                    71|72|73|77=>Some(10),88=>Some(13),_=>None
                };
                if let Some(k)=alternate {left[k]=sky_at(x,y,3);}
                let detail=match style {14=>Some(5),37=>Some(13),44|48=>Some(10),54|58=>Some(23),56=>Some(14),62|64|66|68=>Some(11),77=>Some(27),_=>None};
                if let Some(k)=detail {left[k]=sky_at(x,y,4);}
                if matches!(style,62|64|66|68) {left[10]=sky_at(x,y,5);}
                if let Some(k)=cheek_slot(style) {left[k]=sky_at(x,y,5);}
                // Two halves of the high-resolution chin meet at mask
                // texel four. The thin source line fell between samples.
                // Keep the four satellites, rebuild the center stroke only.
                if matches!(style,21|22|26|34) && u<0.013 && v>0.34 && v<0.49 {
                    let (top,end)=match style {
                        21=>(438.,471.),22=>(414.,450.),26=>(380.,423.),_=>(445.,485.)
                    };
                    let t=(1024.*v-top)/(end-top);
                    if (0.0..=1.0).contains(&t) {
                        let stem=(1024.*u-4.).abs();
                        let taper=(1.-smoothstep(0.80,1.,t))*(1.-0.22*t);
                        let r=3.2*taper+2.65*(1.-smoothstep(0.0,0.17,(t-0.16).abs()));
                        let head=smoothstep(0.,0.075,t)*(1.-smoothstep(0.90,1.,t));
                        let weight=head*(1.-smoothstep(r-1.,r+1.,stem));
                        let slot=if style==34 {8} else {5};
                        left[slot]=left[slot].max(q(weight));
                    }
                }
                if left.iter().any(|&v|v!=0) {
                    marks.push((i as u32,left,[0i8;7]));
                }
            }
            scar_relief(&mut marks,f.race,w as usize,h as usize);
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
        let mut region = groom::prepare(f,w,h,&mut tex,&mut a,&mut g);
        if (f.race,f.style,w,h)==(1,5,1024,1024) {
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
                        tex.copy_within(4*donor..4*donor+3,4*i);
                    }
                }
            }
            for y in 686usize..699 {
                for x in 564..586 {
                    let i = y*1024+x;
                    if a[i][0] > 0 {
                        a[i][0] = 0;
                        let donor = (y+12)*1024+x;
                        tex.copy_within(4*donor..4*donor+3,4*i);
                    }
                }
            }
        }
        if (f.race,f.style,w,h)==(7,8,1024,1024) {
            temple_sweep(&mut tex,&mut a,&mut g,&region);
        }
        if matches!((f.race,f.style,w,h),(6,4|8,1024,1024)) {
            pigtail_cuff(f.style,&mut tex,&mut a,&mut g);
        }
        // Isolated hair-mask island on the bridge of Galka 6's nose.
        if (f.race, f.style, w, h) == (8, 6, 1024, 1024) {
            for y in 452..485 {
                for x in 40..66 {
                    a[y * 1024 + x][0] = 0;
                }
            }
        }
        if w==h {
            complexion::prepare(f,w as usize,&mut tex,&a);
            eye_study::cheek_light(f.race*10+f.style,w as usize,&mut tex,&a);
            auricle::prepare(f,w as usize,&mut tex,&mut a,&mut g);
        }
        let lip_surface = if w == h { mouth::prepare(f,w as usize,&mut tex,&mut a) } else { Vec::new() };
        if w == h {
            feathers::isolate(f.race * 10 + f.style, w as usize, &mut a, &mut region);
        }
        let heritage=if (f.race,f.style,w,h)==(2,8,1024,1024) && crate::render::hf8_study()!=0 {
            None
        } else {heritage::prepare(f,w,h,&tex,&a,&g,&region)};
        Prep { stripes:[native::stripes(f,w,&a,false),native::stripes(f,w,&a,true)], heritage, fibre_view: Default::default(), rl, f, w, h, lip_surface, native:native::prepare(f,w,h,&tex), tex, a, b, g, region, bl, marks }
    }
}

// Hair can hide an otherwise valid marking. Retain the original slot,
// side, tint and strength. Only change its projection on the affected cuts.
fn celestial_word(bytes:&[u8])->usize {
    u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize
}

fn celestial_stencil(style:u8)->&'static [u8] {
    let mut bytes=&include_bytes!("looks/celestial.bin")[..];
    for _ in 0..(style/10-1)*8+(style%10-1) {
        bytes=&bytes[4+8*celestial_word(bytes)..];
    }
    &bytes[4..4+8*celestial_word(bytes)]
}

fn cheek_slot(style:u8)->Option<usize> {
    match style {
        12|13=>Some(8),
        17|28|86=>Some(3),
        44|48=>Some(4),
        71|72|73|77=>Some(13),
        _=>None,
    }
}

// Each UV window follows a clear region below the eye, measured
// independently on the posed head. Falloff is in local design units.
fn cheek_seal(style:u8,sky:&mut [[u8;6]]) {
    let (x0,x1,y0,y1)=match style {
        12=>(76,138,283,341),
        13=>(71,142,344,393),
        17=>(91,172,321,362),
        28=>(87,159,305,354),
        44=>(69,130,344,386),
        48=>(71,143,348,386),
        86=>(70,128,262,309),
        71|72|73|77=>(80,156,282,337),
        _=>return,
    };
    for y in y0..y1 {
        for x in x0..x1 {
            let u=2.*(x-x0)as f32/(x1-x0)as f32-1.;
            let v=2.*(y-y0)as f32/(y1-y0)as f32-1.;
            let aa=|d:f32,w:f32|1.-smoothstep(w-0.042,w+0.042,d);
            let ink=if style/10==7 {
                // A small ember curling back towards the ear with two
                // falling sparks on the cheek. Keep the eye socket clear.
                let ember=|a:f32,b:f32| {
                    let dx=a-0.19*b*b+0.26*b;
                    let taper=1.-smoothstep(-0.15,0.90,-b);
                    let flame=if b<0.14 {dx.abs()-0.31*taper} else {
                        (1.28*dx).hypot(b-0.14)-0.39
                    };
                    (1.-smoothstep(-0.06,0.07,flame))*
                        smoothstep(0.095,0.21,(1.45*dx).hypot(b-0.18))
                };
                let spark=aa((u-0.51).abs()+(v-0.34).abs(),0.155)
                    .max(aa((u-0.66).abs()+(v+0.17).abs(),0.10));
                ember(u+0.19,v-0.08).max(spark)
            } else if style==86 {
                let slant=u-0.27*v;
                let bars=aa(slant.abs(),0.117)
                    .max(aa((slant.abs()-0.413).abs(),0.115));
                bars*(1.-smoothstep(0.42,0.53,v.abs()+0.33*slant.abs()))
            } else if style==28 {
                let d=(u*1.6).hypot(v-0.29);
                let taper=(0.89+v)*0.535;
                let shape=if v>0.12 {d-0.59} else {u.abs()-taper.min(0.36)};
                let hollow=(1.45*u).hypot(v-0.29);
                (1.-smoothstep(-0.05,0.04,shape))*smoothstep(0.16,0.26,hollow)
            } else if style==44 || style==48 {
                let blade=|phase:f32,size:f32| {
                    let t=0.5+0.5*(u-phase)/size;
                    let rise=v+0.84*t*t-0.34+phase*1.3;
                    aa(rise.abs(),0.245*(1.-t))*smoothstep(0.,0.25,t)*(1.-smoothstep(0.78,1.,t))
                };
                let bead=aa((u+0.70).abs()+(v-0.13).abs(),0.155);
                blade(-0.12,0.90).max(blade(0.22,0.63)).max(bead)
            } else if style==17 {
                let t=(u+1.)*0.5;
                let lead=v-0.46+0.87*t;
                let sweep=aa(lead.abs(),0.178*t)*(1.-smoothstep(0.53,0.92,u));
                let flag=aa((lead+0.32).abs(),0.118*t)*smoothstep(-0.54,0.02,u)
                    *(1.-smoothstep(0.39,0.78,u));
                flag.max(sweep).max(aa((u-0.64).abs()+(v+0.68).abs(),0.17))
            } else {
                let d=u.abs()+0.74*(v+0.04).abs();
                let outline=aa((d-0.35).abs(),0.071);
                let jewel=aa(d,0.127);
                let shoulder=(u.abs()-0.43)/0.54;
                let wing=aa((v+0.02+0.48*shoulder).abs(),0.14*(1.-shoulder))
                    *smoothstep(-0.04,0.15,shoulder)*(1.-smoothstep(0.76,1.,shoulder));
                let drop=aa(u.abs()+0.80*(v-0.78).abs(),0.13);
                outline.max(jewel).max(wing).max(drop)
            };
            sky[y*512+x][5]=(255.*ink).round() as u8;
        }
    }
}
fn under_fringe(style:u8,sky:&mut [[u8;6]]) {
    if matches!(style,71|72|73) {
        for record in celestial_stencil(77).chunks_exact(8) {
            sky[celestial_word(record)&0xfffff][3]=record[7];
        }
    }
    if cheek_slot(style).is_some(){cheek_seal(style,sky);return;}
    if matches!(style,51|52|55) {
        // Paired twins use the same cheek island. Move only the drop
        // under the fringe, preserving the rest of their own atlas.
        let donor=if style==52 {56}else{54};
        for record in celestial_stencil(donor).chunks_exact(8) {
            sky[celestial_word(record)&0xfffff][3]=record[7];
        }
        return;
    }
    if matches!(style,62|66) {
        // The paired lower-cheek stencils from Tarutaru F4. These two
        // heads have a wider and slightly shorter face island.
        for record in celestial_stencil(64).chunks_exact(8) {
            let index=celestial_word(record);
            let i=index&0xfffff;
            let x=(i%512)+3;
            let y=366.+0.81*((i/512) as f32-366.);
            if x>=512 || !(320.0..410.).contains(&y) {continue;}
            let pixel=&mut sky[(y.round() as usize)*512+x];
            pixel[3]=pixel[3].max(record[7]);
            pixel[4]=pixel[4].max((index>>20) as u8);
        }
    }
    if !matches!(style,62|64|66|68) {return;}
    // Little Bear. Draw seven lights and one fine arc. Keep enough space
    // between the dots for the motif to resolve at normal camera distance.
    let tall=matches!(style,64|68);
    for y in 329..402 {
        for x in 40..110 {
            let u=(x as f32-if tall {73.} else {76.})/if tall {25.}else{28.};
            let v=(y as f32-366.)/if tall {35.}else{28.};
            let stars=[(-0.78,-0.47),(-0.44,-0.35),(-0.19,-0.04),(0.08,0.17),
                       (0.49,-0.11),(0.78,0.29),(0.36,0.61)];
            let mut brightness=0f32;
            for (j,&(a,b)) in stars.iter().enumerate() {
                let dx=(u-a).abs();
                let dy=(v-b).abs();
                let d=dx.hypot(dy);
                let point=if j==0 || j==6 {
                    let r=if j==0 {0.31} else {0.24};
                    1.-smoothstep(r-0.09,r,dx+dy+6.*dx*dy)
                } else {1.-smoothstep(0.067,0.144,d)};
                brightness=brightness.max(point);
                let (c,e)=stars[if j==6 {3}else{j+1}];
                let t=(((u-a)*(c-a)+(v-b)*(e-b))/((c-a).powi(2)+(e-b).powi(2))).clamp(0.,1.);
                let distance=(u-a-t*(c-a)).hypot(v-b-t*(e-b));
                brightness=brightness.max(0.55*(1.-smoothstep(0.016,0.064,distance)));
            }
            sky[y*512+x][5]=(255.*brightness).round() as u8;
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
            if tex[i*4+3] < 77 || mask[i][2] > 0 || mask[i][3] > 0 {continue;}
            let u = (x as f32 + 0.5) * 0.5;
            let v = (y as f32 + 0.5) * 0.5;
            let spread = smoothstep(6., 63., u);
            let strand = u - (v - 473.) * (0.08 + 0.44 * spread) + 0.38 * (0.31*u - 0.14*v).sin();
            let fibre = 0.47 * (strand * 2.21).sin() + 0.33 * (strand * 3.97 + 1.6).sin()
                + 0.20 * (strand * 0.83 - v * 0.07).sin();
            let top = 456. + 21. * smoothstep(6., 48., u) + 2.6 * fibre;
            let density = smoothstep(top, top+3.6, v) * (1.-smoothstep(73., 89., u));
            let weight = mask[i][0].max((density*255.).round() as u8);
            if weight == 0 {continue;}
            let native = tex[4*i+1] as f32 - 0.5 * (tex[4*(i+x.min(4))+1] as f32
                + tex[4*(i-x.min(4))+1] as f32);
            let root = 1. - smoothstep(top, top + 9., v);
            // The bare scalp has no hair cards. Under the lip, the
            // short central tuft sits above the two halves of the chin.
            // Work inside the existing mask without eroding pale dyes.
            let seam = (v - top - 13. - 2.5*fibre - 0.09*u)/5.7;
            let contact = (-seam*seam).exp()*(1.-smoothstep(29.,61.,u));
            mask[i][0] = weight;
            region[i] = 2;
            // Shorter, interleaved chin hairs. Vary the phase along the
            // fall and leave the edge density independent of pigment.
            let tuft = strand + 0.84*(u*0.21 + v*0.19).sin();
            let fine = (tuft*5.21 + 0.4*(v*0.21).sin()).cos();
            let valley = ((tuft*0.63+1.3).sin()-0.48).max(0.);
            // Break up the parallel comb on the Hume 5 chin. Short arcs
            // under the lip widen into irregular clusters, with a darker
            // channel between them. Density is independent of dye and light.
            let arc = tuft + 1.43*(0.114*tuft+v*0.142).cos();
            let curl = (arc*0.58+0.94*(0.317*u+0.11*v).sin()).sin();
            let flash = (arc*2.56-0.23*v).sin()*(0.78+0.22*(0.37*v).cos());
            let flank = smoothstep(30.,83.,u);
            grey[i] = (129. + 10.*fibre + 5.3*fine - 9.*valley + 6.6*curl + 5.7*flash
                + 0.15*native.clamp(-28.,28.) - 10.*root - 3.7*flank - 8.*contact)
                .round().clamp(110., 149.) as u8;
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
    let lip=original_lips(p.f,s.lips);
    mouth::paint(&p.lip_surface,&mut out,lip);
    native::apply(&p.native,s,&mut out);
    fasteners(p,s,&mut out);
    eye_study::paint(&mut out,p.w as usize,p.f.race,p.f.style,s.eyes,true);
    marks_pass(p, &mut out, s, side);
    feathers::paint(p,s,&mut out);
    if p.w==p.h && matches!(p.w,1024|2048) && !s.retail && s.on {
        auricle::studs(p.f.race,p.f.style,p.w as usize,s.earrings,&mut out);
    }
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
pub fn ancestral_tint(s:&Settings,k:usize)->[u8;3] {
    const INK:[[u8;3];7]=[[137,189,211],[88,52,121],[190,102,43],[111,62,138],[151,38,54],[34,115,111],[187,125,54]];
    s.mark_colours.get(k).copied().flatten().unwrap_or_else(||INK.get(k).copied().unwrap_or(s.mark_colour))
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
                (on[k], sides[k], cols[k], lv[k]) = (Some(MITHRA_KINDS[k]), s.mark(k), unit(s.mark_colour_of(k)), s.level_of(k, MITHRA_KINDS[k]));
            }
        }
        if (2..=8).contains(&f.style) && s.native_ink[0]!=0 {
            let k=f.style as usize-2;
            // The generic motifs are separate from the original atlas
            // stripes. Style 7A has no cheek paint in the original.
            let stripes=&p.stripes[s.palette_b as usize];
            if !stripes.is_empty() {
                on[k]=None;
                native::paint(stripes,s,k,out);
            } else if f.style!=7 || s.native_ink[0]==2 {
                on[k]=Some(Ink);
                sides[k]=BOTH;
                cols[k]=unit(ancestral_tint(s,k));
                lv[k]=s.mark_strength.clamp(0.,1.);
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
    let mut sculpt=[None;32];
    for (index,k) in (0..32).filter(|&k|mark_kind(f.race,k)==Some(Scar)).take(7).enumerate(){
        sculpt[mark_slot(f.race,k)]=Some(index);
    }
    if !on.iter().any(|o| o.is_some()) {
        return;
    }
    let rosy = matches!(f.race, 5 | 6);
    let msk = f.med[4].max(20.0) / 255.0;
    for (i,left,relief) in &p.marks {
        let i = *i as usize;
        if p.a[i][0]>110 || p.a[i][2]>80 { continue; }
        let t = &p.tex[i * 4..i * 4 + 3];
        let l = (0.299 * t[0] as f32 + 0.587 * t[1] as f32 + 0.114 * t[2] as f32) / 255.0;
        let px = &mut out[i * 4..i * 4 + 3];
        let mut c = [px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0];
        let sk = l / msk;
        // This texture's side: the mirrored copy draws with the right one; a face that paints both sides from the same
        // texels has its other side's triangles drawn as that copy too (render SkinMesh::build, 2026-12-06).
        let here = side;
        for (j, (kind, v)) in on.iter().zip(left).enumerate() {
            if let Some(kind) = kind
                && *v > 0
                && sides[j] & here != 0
            {
                if let Some(id)=sculpt[j] {
                    // Broad Galka weathering already covers more skin than
                    // an eyelid nick. Retain the softer mark on those faces.
                    let cover=*v as f32/255.;
                    let coverage=if f.race==8 {cover*0.78} else {cover};
                    c=healed(c,coverage,lv[j],relief[id] as f32/127.);
                    continue;
                }
                let mcj = cols[j].map(|x| (x * sk).min(1.0));
                c = mark_blend(*kind, c, mcj, (*v as f32 / 255.0 * lv[j]).min(3.0), rosy);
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
    let mapped_eye=eye_study::supported(f.race,f.style,p.w as usize,p.h as usize);
    if p.rl.m.first().is_none_or(|m| m.is_empty()) {
        return;
    }
    let (hair, tip, eyes, lips) = (tone(unit(s.hair), Tone::Hair), tone(unit(s.tip), Tone::Hair), tone(unit(s.eyes), Tone::Eyes), original_lips(f,s.lips));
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
    let exposure=groom::exposure(f);
    let hair_gain=groom::hair_gain(f);
    // Two pigment swatches, no spatial source from the retail atlas.
    // Keep manual dyes and both stops of a custom gradient independent.
    let hf8=if (f.race,f.style,p.w,p.h)==(2,8,1024,1024) && !two {crate::render::hf8_study()} else {0};
    let pigment=match (hf8,s.hair) {
        (2..=4,[74,42,24]) => [1.228,1.055,0.976],
        (2..=4,[93,56,33]) => [1.387,1.204,1.054],
        _ => [1.;3],
    };
    let brush=p.heritage.as_ref().and_then(|v|v.brush(s));
    let brow = tone(unit(s.brows.unwrap_or(s.hair)),Tone::Hair);
    let beard = tone(unit(s.beard.unwrap_or(s.hair)),Tone::Hair);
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
            // The actor shader alpha-tests this material. Reserve its
            // existing hair tag only on opaque, fully covered strands.
            if a[0] >= 208 && px[3] == 255 && (p.region[k] == 0 || (f.race == 8 && p.region[k] >= 3)) {
                px[3] = 238;
            } else if p.region[k] == 2 && (f.race, f.style) == (1, 7)
                && brush.is_none() && s.beard.is_none() && a[0] >= 208 && px[3] == 255 {
                // A bright dye exposes a straight reflection break at the top
                // of the sideburn. Continue the scalp tag into the joined
                // beard and taper it out before the jaw. Preserve cutouts,
                // painted HD palettes and the independent beard material.
                let y = (k / p.w as usize) as f32 / p.h as f32;
                let amount = 1. - smoothstep(0.619, 0.732, y);
                px[3] = 255 - (17. * amount).round() as u8;
            }
            let hc = if p.region[k]==1 || (p.region[k]==2 && (s.beard.is_some() || (f.race,f.style)==(1,5))) {
                hair_shade(un(p.g[k]),if p.region[k]==1 {brow} else {beard})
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
            } else { hc };
            // The calibration sample is scalp hair. Its lift on silver
            // facial hair was clipping the jaw before the sun hit it.
            let gain = if p.region[k] == 2 && matches!((f.race, f.style), (1, 7) | (3, 8)) {
                1.0 + 0.28 * (exposure - 1.0)
            } else if f.race == 8 && p.region[k] != 1 {
                // A silver mane needs less compensation than the near-black
                // reference sample. Ease each shade independently on a fade.
                let pale = smoothstep(0.19, 0.53, luma(hc));
                exposure * (1. - 0.19*pale)
            } else { exposure };
            let gain = if p.region[k] == 1 { gain }
                else if p.region[k] == 2 && (f.race, f.style) != (1,5) {
                    gain * (0.65 + 0.35 * hair_gain)
                } else { gain * hair_gain };
            // Match hair follows the scalp response across the top of the
            // sideburn. Ease into the lower beard calibration by the jaw.
            // The independent beard control retains its original response.
            let gain = if p.region[k] == 2 && s.beard.is_none()
                && matches!((f.race, f.style), (1, 7) | (3, 8)) {
                let y = ((k / p.w as usize) as f32 + 0.5) / p.h as f32;
                let fade = smoothstep(0.622, 0.744, y);
                gain + (1. - fade) * (exposure * hair_gain - gain)
            } else { gain };
            let hc=if hf8>=2 && p.region[k]==0 {
                std::array::from_fn(|j| hc[j]*pigment[j])
            } else {hc};
            let corrected=hc.map(|v| {
                let linear=v*gain;
                if linear>0.88 {0.88+0.12*((linear-0.88)/0.12).tanh()} else {linear}
            });
            let corrected=if let Some(brush)=&brush {
                brush.apply(k,p.g[k],p.region[k],corrected)
            } else {corrected};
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
        if bw > 0 && a[0]<96 && a[2]<64 && a[3]<64 {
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
    L[k as usize - 1].get_or_init(|| { let mut layer=match k {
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
        let at=(48+k as usize-1)*512*512;
        let map=&include_bytes!("looks/style_dye.bin")[at..at+512*512];
        for (i,pixel) in layer.m1.chunks_exact_mut(4).enumerate(){
            if pixel[0]>0 {pixel[1]=map[(i/1024/2)*512+(i%1024)/2];}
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
    eye_study::paint(&mut out,rows,7,style,s.eyes,false);
    out
}

fn compose_into(l: &Layers, s: &Settings, side: u8, skin_mid: f32, at: usize, out: &mut [u8]) {
    let on: Vec<bool> = (0..MARKS.len()).map(|k| s.mark(k) & side != 0).collect();
    let cols: Vec<[f32; 3]> = (0..MARKS.len()).map(|k| unit(s.mark_colour_of(k))).collect();
    let (hair, tip, eyes, lips, mark) =
        (tone(unit(s.hair), Tone::Hair), tone(unit(s.tip), Tone::Hair), tone(unit(s.eyes), Tone::Eyes), tone(unit(s.lips), Tone::Lips), unit(s.mark_colour));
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
                    r.actor_texture(gpu, race, style, palette_light(race,face,&m.want.1), m.want.1.earrings, l.prep.as_ref().and_then(|(_,p)|p.hair_field(&m.want.1)), &crate::dat::zone::Texture::new("timeless look".into(), 0, m.w, m.h, rgba))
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
    align_face(&want, &mut l.made, &mut l.current, &mut l.pending);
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
                        r.actor_texture(gpu, race, style, palette_light(race,face,&m.want.1), m.want.1.earrings, self.prep.as_ref().and_then(|(_,p)|p.hair_field(&m.want.1)), &crate::dat::zone::Texture::new("timeless look".into(), 0, m.w, m.h, rgba))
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
        align_face(&want, &mut self.made, &mut self.current, &mut self.pending);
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
    // Default portraits and Reset tab only. Loaded looks keep their own
    // Original, Off, Tint or sided placement without any migration.
    if face < 16 {
        match (race,face/2+1) {
            (1,5) => s.native_ink=[0;3],
            (1,6) => s.earrings=4,
            (7,2..=8) => s.native_ink=[1,0,0],
            _ => {}
        }
    }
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
    fn late_face_upload_cannot_reverse_undo() {
        let original = ((2, 2, "ponytail".to_string()), Settings::default());
        let mut changed = original.clone();
        changed.1.eyes = [1, 2, 3];
        let mut shown = Some(original.clone());
        let mut gpu = Some((1, Some(2)));
        let mut next = Some((3, 4, Some(5), changed));
        align_face(&original, &mut shown, &mut gpu, &mut next);
        assert!(next.is_none());
        assert_eq!(gpu, Some((1, Some(2))));
    }

    #[test]
    fn changing_face_drops_both_old_sides_and_stale_uploads() {
        let old = ((7, 8, "old".to_string()), Settings::default());
        for model in [(7, 10, "old"), (7, 8, "new"), (1, 8, "old")] {
            let want = ((model.0, model.1, model.2.to_string()), old.1.clone());
            let mut shown = Some(old.clone());
            let mut gpu = Some((1, Some(2)));
            let mut next = Some((3, 4, None, old.clone()));
            align_face(&want, &mut shown, &mut gpu, &mut next);
            assert!(shown.is_none() && gpu.is_none() && next.is_none());
            next = Some((4, 5, None, want.clone()));
            align_face(&want, &mut shown, &mut gpu, &mut next);
            assert!(next.is_some());
        }
    }

    #[test]
    fn continuous_face_slider_keeps_matching_atlas_in_flight() {
        let mut want = ((3, 14, "beard".to_string()), Settings::default());
        let mut shown = Some(want.clone());
        let mut gpu = Some((1, None));
        want.1.tip_start = 0.12;
        let mut next = Some((3, 4, None, want.clone()));
        want.1.tip_start = 0.24;
        align_face(&want, &mut shown, &mut gpu, &mut next);
        assert!(gpu.is_some() && next.is_some());
    }

    #[test]
    fn hd_portrait_maps_stay_inside_matching_atlases() {
        for race in 1..=8u8 {
            for style in 1..=8u8 {
                let rl = race_layers(race,style).unwrap();
                let n=if rl.m[0].len()==1024*1024*4 && race!=7 {2048} else {1024};
                let mouth=inner_uv::patches(race,style,n);
                assert!(!mouth.is_empty(),"missing inner mouth {race} {style} at {n}");
                assert!(mouth.iter().flatten().flatten().all(|&q| 2*q as usize<=n));
                for &(i,j) in tip_texels::pairs(race,style,n) {
                    assert!(i<n*n && j<n*n && i!=j);
                }
                let open=crate::dat::character::pinna::panels(race,style,n);
                assert_eq!(open.len(),if matches!(race,3|4) {3} else {0});
                for tri in open {
                    assert!(tri.iter().flatten().all(|&q|(0.0..=512.0).contains(&q)));
                }
                for v in ear_uv::panels(race,style).iter().flatten() {
                    assert!((0..=1024).contains(&v[0]) && (0..=1024).contains(&v[1]));
                }
                assert!(inner_uv::patches(race,style,512).is_empty());
                assert!(tip_texels::pairs(race,style,512).is_empty());
            }
        }
    }

    #[test]
    fn dye_recovers_taru_crown_and_follows_the_whole_cut_on_two() {
        for style in [2u8,5] {
            let f=race_face(5,2*(style as u16-1)).unwrap();
            let n=1024usize;
            let mut tex=vec![145;n*n*4];
            let mut a=vec![[255,0,0,0];n*n];
            let mut grey=vec![127;n*n];
            let i=228*n+360;
            a[i][0]=0;
            let _=groom::prepare(f,n as u32,n as u32,&mut tex,&mut a,&mut grey);
            if style==5 {assert_eq!(a[i][0],255);}
            if style==2 {
                assert!(a[..700*n].iter().any(|q|q[1]>150));
                assert!(a[..700*n].iter().any(|q|q[1]<10));
                assert!(a[810*n..].iter().any(|q|q[1]>175));
            }
        }
    }


    #[test]
    fn goatee_keeps_a_solid_core_and_respects_exclusions() {
        const N: usize = 1024 * 1024;
        let mut tex = vec![255; 4 * N];
        let mut mask = vec![[0; 4]; N];
        let mut grey = vec![0; N];
        let mut region = vec![0; N];
        let first = 980 * 1024;
        tex[first * 4 + 3] = 0;
        mask[first + 1][2] = 255;
        mask[first + 2][3] = 255;
        finish_goatee(&tex, &mut mask, &mut grey, &mut region);
        for i in first + 3..first + 146 {
            assert_eq!((mask[i][0], region[i]), (255, 2));
            assert!((110..=149).contains(&grey[i]));
        }
        for i in [first, first + 1, first + 2, first + 190, 904 * 1024] {
            assert_eq!((mask[i][0], region[i]), (0, 0));
        }
    }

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
    fn pigtail_wrap_is_separate_from_dye() {
        let mut tex=vec![255;1024*1024*4];
        let mut mask=vec![[255,0,0,0];1024*1024];
        let mut grey=vec![128;1024*1024];
        for style in [4,8] {
            pigtail_cuff(style,&mut tex,&mut mask,&mut grey);
            for x in 528..636 {
                for y in 800..944 {
                    let i=y*1024+x;
                    assert_eq!(mask[i][0],0);
                    assert_eq!(tex[4*i+3],255);
                }
                let i=755*1024+x;
                assert_eq!(mask[i][0],255);
                assert!(grey[i]<145 && grey[i]>89);
            }
        }
    }

    #[test]
    fn mithra_eight_diagonal_clears_center_and_brow() {
        let n=1024*1024;
        let mut tex=vec![255;n*4];
        let mut mask=vec![[0;4];n];
        let mut grey=vec![0;n];
        let mut region=vec![0;n];
        region[266*1024+282]=1;
        temple_sweep(&mut tex,&mut mask,&mut grey,&region);
        assert_eq!(mask[266*1024+282][0],0);
        // The same diagonal crosses UV islands of different scales.
        for (y, center) in [(264usize,165),(298,236),(332,289),(351,308)] {
            let row=&mask[y*1024..(y+1)*1024];
            assert!(row[..155].iter().all(|p|p[0]==0));
            let edge=row.iter().position(|p|p[0]>127).unwrap();
            assert!(edge.abs_diff(center)<=6,"at row {y} found {edge}");
        }
        assert!(mask[377*1024..].iter().all(|p|p[0]==0));
    }

    // CPU-only audit. Load the installed DATs through the real character
    // loader, exercise the prepared masks, and optionally keep labelled
    // geometry and colour samples for offline inspection.
    #[test]
    #[ignore = "requires installed HD faces and HUME_SHELL_TEST_GAME"]
    fn installed_appearance_matrix() {
        use crate::dat::character::{Look, load_character, pose, skin};
        use crate::dat::DatIndex;
        use std::io::Write;
        let game=std::env::var_os("HUME_SHELL_TEST_GAME").unwrap();
        let index=DatIndex::open_stock(std::path::Path::new(&game)).unwrap();
        let output=std::env::var_os("HUME_AUDIT_DIR").map(std::path::PathBuf::from);
        let subset=std::env::var("HUME_AUDIT_STYLES").unwrap_or_default();
        for race in 1..=8u8 {
            for style in 1..=8u8 {
                let code=race*10+style;
                if !subset.is_empty() && !subset.split(',').any(|s|s.parse::<u8>()==Ok(code)) {continue;}
                let face=2*(style-1) as u16;
                let ch=load_character(&index,&Look{race,face,..Default::default()}).unwrap();
                let name=ch.face_texture.as_ref().unwrap();
                let Some(t)=ch.textures.iter().find(|t|t.name==*name) else {panic!("no face on {code}")};
                let (w,h)=(t.width,t.height);
                assert!(w==h && matches!(w,1024|2048),"{code}: {w}x{h}");
                let f=race_face(race,face).unwrap();
                let prep=Prep::new(race_layers(race,style).unwrap(),f,t.rgba().to_vec(),w,h);
                let mut s=start_for(race,face).unwrap();
                let list=earring_options(race,style);
                let mut area=0;
                let mut overlap=0;
                for &(choice,_) in list {
                    if choice==0 || choice==4 {continue;}
                    let mut changed=0;
                    // Check the actual pixel effects including masks at the mount.
                    auricle::jewel_pixels(race,style,w as usize,choice,|i,x,y| {
                        if x*x+y*y<0.8 {
                            changed+=1;
                            area+=1;
                            if prep.a[i][0]>64 || prep.tex[4*i+3]<123 {overlap+=1;}
                        }
                    });
                    assert!(changed>5,"{code}/{choice}");
                }
                eprintln!("audit {code} {w} area {area} crossed {overlap} options {}",list.len());
                assert_eq!(overlap,0,"{code}: earring mount reaches hair or transparent pixels");
                let Some(dir)=&output else {continue};
                let bone=match race {1=>52,2|3=>30,4=>57,5|6=>7,_=>40};
                let world=pose(&ch.skeleton,&[]);
                let b=world[bone];
                let mut file=std::io::BufWriter::new(std::fs::File::create_new(dir.join(format!("{code}.head"))).unwrap());
                for p in &ch.parts {
                    let positions=skin(p,&world);
                    for g in &p.groups {
                        if g.texture!=*name {continue;}
                        for tri in &g.triangles {
                            for q in tri {
                                let (point,normal)=positions[q.vertex as usize];
                                let v=(b.q.conjugate()*(point-b.t))*1000.;
                                let n=b.q.conjugate()*normal;
                                for f in [v.x,v.y,v.z,n.x,n.y,n.z,q.uv[0],q.uv[1],g.part as f32,g.light] {
                                    file.write_all(&f.to_le_bytes()).unwrap();
                                }
                            }
                        }
                    }
                }
                file.flush().unwrap();
                s.earrings=list.last().map_or(0,|opt|opt.0);
                let rgba=compose_prep(&prep,&s,LEFT);
                write_png(&dir.join(format!("{code}.png")),&rgba,w,h);
                if matches!(code,13|18|21|22|24|25|26|27|28|38|87) {
                    s.hair=[244,236,229];
                    s.tip=[91,65,183];
                    s.two_tone=matches!(code,21|22|25|26);
                    s.beard=Some([234,197,244]);
                    if race==2 {s.earrings=5;}
                    let check=compose_prep(&prep,&s,LEFT);
                    write_png(&dir.join(format!("{code}d.png")),&check,w,h);
                }
            }
        }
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

#[cfg(test)]
#[test]
fn night_creator_matrix() {
    fn p_clear(p:&Prep,i:usize)->bool {p.a[i][0]<=110 && p.a[i][2]<=80}
    for race in 1..=8u8 {
        for style in 1..=8u8 {
            let face=2*(style as u16-1);
            let has=layers_of(race,face);
            assert_eq!(has.style,style);
            let f=race_face(race,face).unwrap();
            let rl=race_layers(race,style).unwrap();
            let n=if rl.m[0].len()==1024*1024*4 && race!=7 {2048} else {1024};
            let prep=Prep::new(rl,f,vec![145;n*n*4],n as u32,n as u32);
            let mut s=start_for(race,face).unwrap();
            // Manual motifs in the creator are tested with native paint off.
            if race==7 {s.native_ink=[0;3];}
            s.marks=vec![0;31];
            s.mark_strength=1.;
            s.mark_colour=[232,32,69];
            let mut off=vec![145;n*n*4];
            for k in 0..31 {
                if has.detail(k).is_none(){continue}
                let j=mark_slot(race,k);
                let hits=prep.marks.iter().filter(|v|v.1[j]>16).count();
                assert!(hits>=4,"empty {race}{style} {k}");
                let probe=prep.marks.iter().filter(|v|p_clear(&prep,v.0 as usize)).max_by_key(|v|v.1[j]).unwrap().0 as usize*4;
                for side in [LEFT,RIGHT,BOTH] {
                    s.marks[k]=side;
                    for here in [LEFT,RIGHT] {
                        off[probe..probe+3].fill(145);
                        marks_pass(&prep,&mut off,&s,here);
                        assert_eq!(off[probe..probe+3]!=[145;3],side&here!=0,"side {race}{style} {k} {side} {here}");
                    }
                }
                s.marks[k]=0;
            }
            println!("CHECKED {race}{style}");
        }
    }
}

#[path="eye_study.rs"] mod eye_study;

#[path="feathers.rs"] mod feathers;

// Most styles draw both settings on the same A model. Retain the
// original material response for each shade, regardless of the active
// mesh ID. Only a stock single colour can opt into this adjustment.
fn palette_light(race:u8, face:u16, s:&Settings)->u8 {
    if s.retail || s.two_tone || face>=16 {return 0;}
    let Some(f)=race_face(race,face) else {return 0;};
    if !(1..=8).contains(&f.style) {return 0;}
    let a=(f.style as u16-1)*2;
    for id in a..=a+1 {
        if race_face(race,id).is_some_and(|p|p.hair==s.hair)
            && crate::dat::character::face_guide(race,id).is_some(){
            return if id==a {2} else {3};
        }
    }
    // Fallback for a missing original file on the white Galka crest.
    u8::from(race==8 && f.style==3 && f.hair==s.hair)
}

// Evaluate the two temple locks in frontal head coordinates. A line
// of constant height + lateral distance descends outwards at 45 degrees.
// This crosses three different texture scales between the band and brow.
fn temple_sweep(tex:&mut [u8],a:&mut [[u8;4]],grey:&mut [u8],region:&[u8]) {
    // Atlas pixels, height and lateral distance in mm, measured on the HD head.
    const PATCHES:[[[f32;4];3];6]=[
        [[248.,304.,64.43,32.08],[232.,240.,78.70,30.],[120.,240.,78.71,17.90]],
        [[248.,304.,64.43,32.08],[368.,240.,78.42,45.8],[232.,240.,78.70,30.]],
        [[366.,243.,78.42,45.8],[252.,304.,64.43,32.08],[366.,357.,55.33,50.22]],
        [[256.,376.,52.96,33.56],[368.,360.,55.33,50.22],[248.,304.,64.43,32.08]],
        [[112.,416.,45.6,12.99],[256.,376.,52.96,33.56],[248.,304.,64.43,32.08]],
        [[120.,240.,78.71,17.9],[8.,384.,49.81,0.],[248.,304.,64.43,32.08]],
    ];
    for y in 241usize..373 {
        for x in 133usize..370 {
            let i=y*1024+x;
            if a[i][2]!=0 || a[i][3]!=0 || region[i]!=0 || tex[4*i+3]<100 {continue;}
            let mut score= -0.067;
            let (mut h,mut z)=(0.,0.);
            for [p,q,r] in PATCHES {
                let (dx,dy)=(x as f32+0.5-p[0],y as f32+0.5-p[1]);
                let (ax,ay,bx,by)=(q[0]-p[0],q[1]-p[1],r[0]-p[0],r[1]-p[1]);
                let det=ax*by-ay*bx;
                let (s,t)=((dx*by-dy*bx)/det,(ax*dy-ay*dx)/det);
                let w=1.-s-t;
                let edge=s.min(t).min(w);
                if edge>score {
                    score=edge;
                    h=w*p[2]+s*q[2]+t*r[2];
                    z=w*p[3]+s*q[3]+t*r[3];
                }
            }
            if h<52. || z<15. {continue;}
            let run=77.-h;
            let across=h+z-96.35+0.31*(run*0.24).sin();
            let fibre=across+0.19*(run*0.28+across*0.69).sin();
            let grain=0.49*(fibre*4.6).sin()+0.28*(fibre*7.57+0.08*run).sin()
                +0.23*(fibre*2.1+0.9).cos();
            let fade=smoothstep(7.,21.,run);
            let border=across+(0.36+0.28*fade)*grain+0.24*(run*0.92).sin()
                -1.16*fade+0.52*fade*(run*0.61).sin();
            if border < -8. && a[i][0]==0 {continue;}
            let cover=smoothstep(-0.61,0.57,border);
            // The original silvery base must not show between the wisps.
            // Borrow nearby forehead pigment only where replacing a lock.
            if cover<1. && (a[i][0]>0 || tex[4*i].abs_diff(tex[4*i+2])<46) {
                let donor=y*1024+((x as f32-74.).max(84.) as usize).min(164);
                if tex[donor*4].saturating_sub(tex[donor*4+2])>49 {
                    tex.copy_within(4*donor..4*donor+3,4*i);
                }
            }
            a[i][0]=(255.*cover).round() as u8;
            if cover>0. {
                let contact=1.-smoothstep(0.,6.5,run);
                let tuck=smoothstep(41.,49.,z);
                grey[i]=(126.+15.3*grain+3.5*(fibre*1.57).sin()-7.*contact-7.3*tuck).round() as u8;
                a[i][1]=(78.+run*1.12+0.31*z+2.*grain).clamp(48.,145.) as u8;
            }
        }
    }
}

// Maps to fit_pigtail_wrap. The woven cuff is not part of either dye.
// Its lower UV edge has its own gutter, separate from the roots below.
fn pigtail_cuff(style:u8,tex:&mut [u8],mask:&mut [[u8;4]],grey:&mut [u8]) {
    for y in 696usize..=764 {
        let v=(y as f32+0.5)/8.;
        let lo=60.7+(v-88.).max(0.)*0.75;
        let hi=91.4-(v-88.).max(0.)*0.76;
        for x in (8.*lo) as usize..=(8.*hi) as usize {
            let i=y*1024+x;
            if tex[4*i+3]<200 {continue;}
            let reach=smoothstep(89.,94.6,v);
            let lane=(x as f32-608.)/(1.+0.039*(94.6-v));
            let seed=lane+0.66*(v*0.57+0.045*lane).sin();
            let filaments=6.*(seed*1.16).sin()+4.5*(seed*2.25).cos()+4.*(seed*0.39).sin();
            let contact=1.-smoothstep(0.,1.9,94.6-v);
            let g=126.+filaments-13.*contact;
            let mix=if mask[i][0]<200 {1.} else {reach};
            grey[i]=(grey[i] as f32*(1.-mix)+g*mix).round() as u8;
            mask[i][0]=255;
            mask[i][1]=(mask[i][1] as f32*(1.-mix)+(99.-31.*reach)*mix).round() as u8;
        }
    }
    for y in 792usize..952 {
        let v=((y as f32+0.5-800.)/144.).clamp(0.,1.);
        for x in 520usize..644 {
            let i=y*1024+x;
            let u=((x as f32+0.5-528.)/108.).clamp(0.,1.);
            let warp=(u*257.6+0.42*(v*42.).sin()).sin();
            let weft=(v*272.+0.31*warp).cos();
            let fold=0.82+0.21*(u*std::f32::consts::PI).sin()+0.034*warp+0.029*weft+0.044*(u*21.+2.6*v).cos();
            let chevron=v-0.64+0.36*(1.-u);
            let line=|d:f32,w:f32|1.-smoothstep(w-0.006,w+0.006,d.abs());
            let edge=line(v-0.108,0.037).max(line(chevron,0.037)).max(line(chevron-0.105,0.010));
            let seam=line(v-0.035,0.018).max(line(v-0.183,0.018)).max(line(chevron+0.05,0.023));
            let stitches=line(v-0.147,0.012)*smoothstep(-0.32,0.1,(u*88.).sin());
            let gold=edge.max(0.82*stitches);
            let satin=if style==4 {[69.,78.,121.]} else {[130.,67.,44.]};
            let cord=if style==4 {[161.,78.,59.]} else {[45.,62.,93.]};
            let glint=0.91+0.10*(u*13.+v*2.).sin()+0.11*((v-0.093)*56.).cos();
            let under=0.74+0.26*smoothstep(0.,0.08,v);
            for ch in 0..3 {
                let weave=satin[ch]+(cord[ch]-satin[ch])*line(v-0.264,0.053);
                let thread=[241.,192.,115.][ch]*glint;
                let light=weave*(1.-seam*0.52)*(1.-gold)+thread*gold;
                tex[4*i+ch]=(light*under*fold).round() as u8;
            }
            mask[i][0]=0;
        }
    }
}

// Restore the wrap on Tarutaru F2 and F6. The two knots occupy the
// same panels. Keep F2's original copper and silver weave, extending
// intact threads over the damaged triangle. F6 has vertical hair in
// the uncoloured strip, so wind a russet leather cord around it.
fn repair_wrap(copper: bool, tex: &mut [u8], mask: &mut [[u8; 4]]) {
    for y in 568usize..=664 {
        let lo = if copper { 571 } else { 574 };
        let hi = if copper { 650 } else { 662 };
        if y < lo || y >= hi { continue; }
        let mut row = [[0u8; 3]; 32];
        for (k, s) in row.iter_mut().enumerate() {
            let i = 4 * (y * 1024 + 370 + k);
            s.copy_from_slice(&tex[i..i+3]);
        }
        for x in 343usize..=458 {
            let i = y * 1024 + x;
            let u = (x as f32 - 400.) / 57.;
            let v = (y - lo) as f32 / (hi - lo) as f32;
            let sample = (x as isize - 370).rem_euclid(62);
            let thread = row[31 - sample.abs_diff(31)];
            let t = ((x as f32 - 387.) / 14.).clamp(0.,1.)
                + ((378.-x as f32) / 8.).clamp(0.,1.);
            let turns = 7. * v + 0.27 * u * (std::f32::consts::PI * v).sin();
            let roll = (turns.fract() * std::f32::consts::PI).sin();
            let detail = 0.03 * (turns * 19. + u * 1.4).sin();
            let rim = !(0.15..0.85).contains(&v);
            let colour = if rim { [165., 116., 75.] } else { [108., 64., 48.] };
            let light = (0.56 + 0.48 * roll + detail) * (1. - 0.09 * u * u);
            for ch in 0..3 {
                let dst = tex[4*i+ch] as f32;
                let pixel = if copper {
                    dst + (thread[ch] as f32 - dst) * t
                } else {
                    colour[ch] * light
                };
                tex[4*i+ch] = pixel.round() as u8;
            }
            mask[i][0] = 0;
        }
    }
}


impl Prep {
    // Bias, vertical slope and fore/aft slope of the dye line in the
    // rest frame. The two sides always evaluate the same continuous
    // curve, even on cards whose painted texels overlap in the atlas.
    fn hair_field(&self, s: &Settings) -> Option<crate::render::HairField<'_>> {
        if s.retail || self.w != self.h || !matches!(self.w, 1024 | 2048) { return None; }
        let single = !s.two_tone || !TWO_TONE;
        // Supply the original dye to rest-space strokes even for a single
        // shade. This reuses the fibre map and adds no allocation on that path.
        if single && !matches!(10*self.f.race+self.f.style,
            11 | 21..=24 | 26 | 31..=33 | 37 | 42..=44 | 46 | 47 | 51..=58 | 61..=68 | 72 | 73 | 77) {
            return None;
        }
        // A separate beard overrides the continuous mane. Keep that
        // split on its authored region map, independent from the crown.
        let joined = matches!((self.f.race,self.f.style), (1,7) | (3,8));
        if (self.f.race == 8 || joined) && s.beard.is_some() { return None; }
        let [bias, fall, slope] = match 10 * self.f.race + self.f.style {
            81 => [-0.06571, 1.43470, -0.36813],
            82 => [-0.10280, 1.76617, -0.36949],
            83 => [-0.10153, 1.49275, -0.35010],
            84 => [-0.09118, 1.73074, -0.36829],
            85 => [-0.12874, 1.45972, -0.44041],
            86 => [-0.05749, 1.56417, -0.38404],
            87 => [-0.06058, 1.53007, -0.39828],
            88 => [-0.08131, 1.55452, -0.41042],
            11 => [-0.46965, 2.11013, -0.67270],
            12 => [-0.86904, 2.84516, -1.32196],
            13 => [-1.00143, 3.03072, -1.40818],
            14 => [-0.70784, 2.54556, -0.95159],
            17 => [-0.59979, 2.35417, 0.29283],
            18 => [-0.87358, 2.71740, -1.19142],
            21 => [-1.18966, 3.50362, -1.04737],
            22 => [-0.53458, 1.87136, -0.50307],
            23 => [-0.51026, 2.08498, -0.45829],
            24 => [-0.75529, 2.75384, -0.49085],
            25 => [-0.82001, 3.00959, -0.57058],
            26 => [-0.85491, 2.69081, -0.71323],
            28 => [-0.72924, 2.62170, -0.51685],
            31 => [-0.14785, 1.58348, -1.01760],
            32 => [-0.14681, 1.58780, -1.04639],
            33 => [-0.44938, 2.31267, -1.52409],
            35 => [-0.26000, 1.42700, -0.84900],
            36 => [-0.35175, 1.79103, -1.50056],
            37 => [-0.45938, 2.11863, -1.29307],
            38 => [-0.41057, 1.94303, -0.18941],
            41 => [-0.01559, 1.45229, -1.69215],
            42 => [-0.05368, 1.85957, -2.39978],
            43 => [0.07900, 1.35741, -1.55845],
            44 => [0.03670, 1.46904, -1.82821],
            45 => [0.04215, 1.34419, -1.72216],
            46 => [0.08073, 1.05721, -1.33497],
            47 => [-0.00886, 1.29422, -1.50797],
            48 => [-0.16637, 1.77485, -2.27392],
            51 => [-0.90319, 3.15040, -0.78917],
            52 => [-0.69537, 2.78735, -0.66972],
            53 => [-0.70600, 2.81751, -0.68934],
            54 => [-0.72440, 2.85632, -0.79115],
            55 => [-0.90319, 3.15040, -0.78917],
            56 => [-0.68476, 2.77428, -0.65873],
            57 => [-0.70600, 2.81751, -0.68934],
            58 => [-0.72440, 2.85632, -0.79115],
            61 => [-1.03721, 3.24868, -0.74813],
            62 => [-1.03165, 3.05009, -0.70681],
            63 => [-1.38787, 3.82799, -0.90927],
            64 => [-1.09225, 3.51155, -0.66303],
            65 => [-1.03721, 3.24868, -0.74813],
            66 => [-1.03165, 3.05009, -0.70681],
            67 => [-1.38787, 3.82799, -0.90927],
            68 => [-1.09225, 3.51155, -0.66303],
            71 => [-0.40613, 2.28396, -0.74630],
            72 => [-0.43857, 2.16980, -0.86272],
            73 => [-0.60969, 2.53979, -1.01990],
            74 => [-0.40334, 2.19491, -0.59765],
            75 => [-0.42811, 2.23202, -0.73806],
            76 => [-0.36433, 1.94711, -0.72800],
            77 => [-0.36249, 2.00804, -0.65615],
            78 => [-0.44069, 2.21150, -0.77463],
            _ => return None,
        };
        let [r,g,b] = tone(unit(s.hair),Tone::Hair);
        let [u,v,w] = if single { [r,g,b] } else { tone(unit(s.tip),Tone::Hair) };
        let blend = s.tip_blend.max(0.14);
        Some(crate::render::HairField {
            local_shade:false,
            join_beard: joined, view: &self.fibre_view, mask: &self.a, shade: &self.g, region: &self.region,
            params: [r,g,b,s.tip_start-blend, u,v,w,s.tip_start+blend,
                bias,if single {0.} else {fall},slope,groom::exposure(self.f)*groom::hair_gain(self.f)],
        })
    }
}


// Keep the retail lock structure separate from the individual HD fibres.
// Only hair samples with a matching opaque source may contribute. The
// normalized convolution extends across narrow gaps in the UV coverage
// without borrowing the colour of an ear, eye, or transparent fringe.
fn original_lips(f:&RaceFace,pick:[u8;3])->[f32;3] {
    let normal=tone(unit(pick),Tone::Lips);
    if !f.has.lips || f.face>=16 || !(1..=8).contains(&f.style) {return normal;}
    let base=(f.style as u16-1)*2;
    if !(base..=base+1).any(|i|race_face(f.race,i).is_some_and(|src|src.lips==pick)){return normal;}
    let (lift,warm)=match f.race {
        1 => (0.052,0.036),
        2 if matches!(f.style,1|2|4|8) => (0.097,0.091),
        2 => (0.095,0.074),
        3 => (0.044,0.029),
        4 if f.style == 6 => (0.088,0.126),
        4 => (0.069,0.046),
        7 if f.style == 5 => (0.061,0.063),
        7 => (0.051,0.041),
        _ => return normal,
    };
    [normal[0]+lift+warm,normal[1]+lift,normal[2]+0.78*lift]
}

mod heritage {
    use super::{RaceFace,Settings,race_face};

    type Cell=[f32;4];
    pub(super) struct Guide {
        palette:[Option<([u8;3], Vec<Cell>)>;2],
        grade:[[f32;3];2],
        width:usize,
        code:u8,
    }

    // Six or seven small UV islands form the back of an ear. Their
    // order differs from the original and between styles. Third coordinate
    // is distance projected along the ear in bind pose, from point to root.
    // Blend in that coordinate system, leaving the HD fur and inner ear.
    fn ear_back(data:&mut [Cell],code:u8) {
        let chart:&[[[f32;3];3]]=match code {
            71=>&[
                [[78.375, 7.125, 1.078], [85.837, 12.227, 0.6], [89.36, 8.68, 0.532]],
                [[116.34, 1.25, 1.078], [105.25, 1.561, 0.532], [111.312, 6.407, 0.922]],
                [[69.25, 1.399, 1.078], [83.568, 1.25, 0.547], [76.718, 6.492, 0.6]],
                [[92.442, 6.635, 0.547], [78.125, 6.399, 1.078], [85.763, 1.25, 1.001]],
                [[110.25, 8.236, 0.0], [119.34, 1.25, 0.6], [121.705, 9.545, 0.547]],
                [[101.435, 8.875, 0.922], [95.875, 15.413, 1.382], [104.16, 15.542, 1.078]],
            ],
            72=>&[
                [[69.5, 11.803, 1.018], [76.787, 14.711, 0.6], [79.814, 10.875, 0.532]],
                [[69.25, 1.25, 1.018], [82.795, 1.432, 0.547], [75.611, 5.842, 0.6]],
                [[90.382, 7.045, 0.547], [76.875, 6.009, 1.018], [85.617, 1.25, 0.961]],
                [[106.381, 7.5, 1.018], [96.375, 10.168, 0.532], [102.798, 14.202, 0.922]],
                [[100.608, 14.33, 0.0], [89.5, 15.801, 0.6], [91.551, 7.625, 0.547]],
                [[115.742, 1.25, 0.922], [112.75, 9.24, 1.389], [121.795, 5.845, 1.018]],
            ],
            73=>&[
                [[103.25, 1.587, 1.098], [110.111, 7.48, 0.606], [115.915, 1.25, 0.574]],
                [[68.25, 8.0, 1.098], [78.367, 15.627, 0.574], [78.335, 8.977, 0.925]],
                [[68.25, 9.0, 0.925], [68.782, 15.629, 0.574], [74.785, 14.876, 0.542]],
                [[118.754, 8.375, 0.925], [110.0, 9.151, 0.542], [114.545, 15.338, 0.907]],
                [[90.836, 16.432, 0.0], [84.598, 7.0, 0.574], [79.125, 13.524, 0.606]],
                [[117.207, 1.625, 0.907], [111.125, 7.448, 1.366], [122.66, 7.663, 0.925]],
            ],
            74=>&[
                [[102.25, 1.576, 1.098], [108.891, 7.281, 0.606], [114.51, 1.25, 0.574]],
                [[109.75, 7.484, 1.098], [121.895, 5.78, 0.574], [117.322, 1.25, 0.925]],
                [[68.25, 9.5, 0.925], [68.765, 15.916, 0.574], [74.576, 15.187, 0.542]],
                [[118.973, 7.375, 0.925], [110.5, 8.126, 0.542], [114.899, 14.115, 0.907]],
                [[68.25, 8.465, 0.0], [76.446, 15.721, 0.574], [79.928, 8.25, 0.606]],
                [[106.637, 6.625, 0.907], [100.75, 12.261, 1.366], [111.916, 12.47, 0.925]],
            ],
            75=>&[
                [[75.5, 15.604, 0.934], [81.721, 16.513, 0.58], [83.192, 10.875, 0.545]],
                [[112.625, 1.25, 0.934], [118.279, 8.29, 0.545], [121.437, 1.605, 0.92]],
                [[116.013, 6.783, 1.09], [108.777, 1.25, 0.574], [103.625, 7.441, 0.58]],
                [[91.875, 11.404, 1.09], [104.212, 12.703, 0.58], [100.684, 7.5, 0.934]],
                [[115.272, 8.88, 0.0], [104.125, 8.125, 0.58], [106.856, 15.702, 0.574]],
                [[101.69, 7.466, 0.92], [107.824, 1.25, 1.413], [95.375, 1.31, 0.934]],
            ],
            76=>&[
                [[69.472, 1.25, 0.929], [82.996, 4.0, 1.044], [69.25, 6.619, 1.217]],
                [[121.671, 1.952, 0.929], [111.25, 1.25, 0.625], [115.067, 5.54, 0.569]],
                [[102.875, 6.578, 1.044], [108.971, 1.25, 0.61], [115.041, 6.585, 0.625]],
                [[92.659, 8.62, 1.044], [81.5, 13.466, 0.625], [82.591, 7.25, 0.958]],
                [[86.375, 13.347, 0.0], [97.003, 6.875, 0.625], [98.14, 14.876, 0.61]],
                [[99.037, 16.703, 0.929], [104.409, 16.834, 1.217], [98.875, 9.375, 0.958]],
                [[79.683, 15.967, 0.929], [73.602, 11.875, 0.958], [69.25, 16.445, 0.625]],
            ],
            77=>&[
                [[97.625, 1.358, 1.08], [104.383, 7.168, 0.606], [110.779, 1.25, 0.574]],
                [[104.625, 7.943, 1.08], [117.684, 6.361, 0.574], [113.191, 1.25, 0.925]],
                [[87.5, 9.5, 0.925], [91.363, 15.102, 0.574], [96.298, 11.363, 0.542]],
                [[117.824, 17.111, 0.925], [112.658, 9.75, 0.542], [109.5, 16.944, 0.907]],
                [[109.846, 13.796, 0.0], [101.182, 6.125, 0.574], [97.5, 14.023, 0.606]],
                [[122.681, 11.319, 0.907], [122.902, 2.625, 1.37], [114.375, 10.739, 0.925]],
            ],
            78=>&[
                [[113.25, 1.441, 0.931], [117.308, 5.073, 0.59], [120.787, 1.25, 0.547]],
                [[81.367, 8.5, 0.931], [77.125, 14.734, 0.547], [83.649, 15.418, 0.911]],
                [[106.691, 1.891, 1.109], [100.461, 6.93, 0.601], [96.125, 1.25, 0.59]],
                [[115.424, 4.599, 1.109], [104.875, 5.487, 0.59], [108.297, 1.25, 0.931]],
                [[69.25, 7.5, 0.0], [76.349, 14.602, 0.547], [78.968, 10.145, 0.59]],
                [[99.125, 11.943, 0.0], [107.256, 6.0, 0.59], [109.214, 12.872, 0.601]],
                [[83.467, 12.173, 0.911], [90.455, 10.203, 1.372], [81.625, 5.125, 0.931]],
            ],
            _=>return,
        };
        let mut scores=[0f32;128*19];
        for &[[x0,y0,l0],[x1,y1,l1],[x2,y2,l2]] in chart {
            let det=(x1-x0)*(y2-y0)-(x2-x0)*(y1-y0);
            if det.abs()<0.003 {continue;}
            for y in 0..19 {
                for x in 66..128 {
                    let i=y*128+x;
                    let d=&mut data[i];
                    if d[3]<=0. {continue;}
                    let dx=x as f32+0.5-x0;
                    let dy=y as f32+0.5-y0;
                    let u=(dx*(y2-y0)-dy*(x2-x0))/det;
                    let v=(dy*(x1-x0)-dx*(y1-y0))/det;
                    let border=u.min(v).min(1.-u-v);
                    if border+0.23<=scores[i] {continue;}
                    scores[i]=border+0.23;
                    let h=l0+u*(l1-l0)+v*(l2-l0);
                    let rise=super::smoothstep(0.19,0.87,h);
                    let root=1.-0.23*super::smoothstep(1.02,1.44,h);
                    for k in 0..3 {
                        let colour=[24.,18.,17.][k]+[129.,81.,43.][k]*rise;
                        d[k]=d[3]*root*colour;
                    }
                }
            }
        }
    }
    // Broad colour and contrast of a lock are independent of the
    // strand microstructure. Use a pigment-space pivot so the adjustment
    // is the same in shadow, direct sun, and the creator's lamp.
    fn refine(data:&mut [Cell], dim:usize, code:u8, variant:usize) {
        let (gain,slope,balance):(f32,f32,[f32;3])=match (code,variant) {
            (11,0) => (1.097,0.182,[0.953,1.014,1.002]),
            (12,1) => (1.028,0.164,[1.0,1.0,1.0]),
            (13,0) => (1.0,0.13,[1.0,1.0,1.0]),
            (14,1) => (1.054,0.188,[1.0,1.0,1.0]),
            (18,0) => (0.93,0.137,[1.0,1.0,1.0]),
            (18,1) => (0.94,0.34,[1.0,1.0,1.0]),
            (21,0) => (0.964,0.179,[1.0,1.0,1.0]),
            (21,1) => (1.0,0.105,[1.0,1.0,1.0]),
            (22,0) => (0.985,0.035,[1.0,1.0,1.0]),
            (22,1) => (0.88,0.105,[1.0,1.0,1.0]),
            (24,1) => (1.082,0.284,[0.964,1.011,0.998]),
            (25,0) => (1.0,0.099,[1.0,1.0,1.0]),
            (26,0) => (0.927,0.186,[1.0,1.0,1.0]),
            (26,1) => (1.0,0.163,[0.97,1.004,1.045]),
            (27,1) => (1.039,0.193,[1.0,1.0,1.0]),
            (31,0) => (1.05,0.055,[1.0,1.0,1.0]),
            (32,0) => (1.0,0.195,[1.0,1.0,1.0]),
            (33,1) => (1.0,0.284,[1.0,1.0,1.0]),
            (34,0) => (0.965,0.428,[1.0,1.0,1.0]),
            (35,1) => (0.961,0.17,[1.0,1.0,1.0]),
            (36,0) => (0.971,0.287,[1.0,1.0,1.0]),
            (37,0) => (1.032,0.0,[1.0,1.0,1.0]),
            (37,1) => (1.0,0.0,[1.029,0.993,0.982]),
            (38,0) => (0.941,0.353,[1.0,1.0,1.0]),
            (38,1) => (1.0,0.164,[1.0,1.0,1.0]),
            (41,0) => (1.048,0.086,[1.0,1.0,1.0]),
            (41,1) => (1.0,0.0,[1.031,0.992,0.983]),
            (42,0) => (0.967,0.277,[1.0,1.0,1.0]),
            (42,1) => (1.0,0.096,[1.0,1.0,1.0]),
            (43,0) => (1.057,0.05,[1.0,1.0,1.0]),
            (43,1) => (1.0,0.0,[1.034,0.992,0.98]),
            (44,0) => (1.046,0.099,[1.0,1.0,1.0]),
            (44,1) => (1.0,0.0,[1.033,0.992,0.98]),
            (45,0) => (1.032,0.0,[1.0,1.0,1.0]),
            (45,1) => (1.0,0.0,[1.035,0.992,0.981]),
            (46,0) => (1.051,0.05,[1.0,1.0,1.0]),
            (47,0) => (0.959,0.201,[1.0,1.0,1.0]),
            (51,0) => (1.069,0.091,[1.0,1.0,1.0]),
            (52,1) => (1.0,0.132,[1.0,1.0,1.0]),
            (58,0) => (1.08,0.181,[0.965,1.011,0.995]),
            (58,1) => (1.041,0.113,[1.0,1.0,1.0]),
            (61,0) => (1.0,0.0,[1.043,0.99,0.977]),
            (61,1) => (1.036,0.089,[1.0,1.0,1.0]),
            (63,1) => (1.0,0.116,[1.0,1.0,1.0]),
            (64,0) => (1.077,0.191,[0.96,1.012,0.997]),
            (64,1) => (1.0,0.124,[1.0,1.0,1.0]),
            (67,1) => (1.0,0.424,[0.967,1.01,1.001]),
            (68,0) => (1.0,0.0,[1.032,0.993,0.976]),
            (74,0) => (1.046,0.09,[1.0,1.0,1.0]),
            (76,0) => (1.025,0.107,[1.0,1.0,1.0]),
            (77,0) => (1.05,0.138,[1.0,1.0,1.0]),
            (78,0) => (1.0,0.117,[1.0,1.0,1.0]),
            (78,1) => (1.027,0.127,[1.0,1.0,1.0]),
            (82,1) => (1.039,0.0,[1.0,1.0,1.0]),
            (85,0) => (1.0,0.0,[1.03,0.993,0.976]),
            (88,1) => (1.045,0.0,[1.0,1.0,1.0]),
            _=>(1.,0.,[1.;3]),
        };
        let mut wide=data.to_vec();
        smooth(&mut wide,7,dim);
        let lum=|q:&Cell|super::luma([q[0],q[1],q[2]]);
        let mean=data.iter().map(lum).sum::<f32>()/data.iter().map(|p|p[3]).sum::<f32>().max(1.);
        for (p,q) in data.iter_mut().zip(&wide) {
            if p[3]<0.01 || q[3]<0.01 {continue;}
            let level=lum(p)/p[3];
            let low=lum(q)/q[3];
            // Expand the soft divisions between locks. Limit correction
            // near seams and prevent bright hair from turning to chalk.
            let separation=(level-low).clamp(-42.,36.)*(0.23+0.40*slope.max(0.));
            let broad=(level-mean).clamp(-78.,68.)*slope;
            let scale=(1.+(separation+broad)/level.max(45.)).clamp(0.66,1.31);
            let factor=scale*gain;
            for k in 0..3 {
                let value=p[k]/p[3]*factor*balance[k];
                let hi=(value-224.).max(0.);
                p[k]=p[3]*(value.min(224.)+hi/(1.+hi/40.));
            }
        }
    }

    fn smooth(buf:&mut [Cell],count:usize,dim:usize) {
        let mut scratch=vec![[0.;4];dim*dim];
        for _ in 0..count {
            { let from=&*buf; let to=&mut scratch[..]; let step=1usize;
                for y in 0..dim {
                    for x in 0..dim {
                        let k=y*dim+x;
                        let a=from[k-step.min(x)];
                        let b=from[k];
                        let c=from[k+step.min(dim-1-x)];
                        to[k]=std::array::from_fn(|i|(a[i]+b[i]*2.+c[i])*0.25);
                    }
                }
            }
            for y in 0..dim {
                for x in 0..dim {
                    let k=y*dim+x;
                    let a=scratch[y.saturating_sub(1)*dim+x];
                    let b=scratch[k];
                    let c=scratch[(y+1).min(dim-1)*dim+x];
                    buf[k]=std::array::from_fn(|i|(a[i]+b[i]*2.+c[i])*0.25);
                }
            }
        }
    }
    fn read(data:&[Cell],x:f32,y:f32,dim:usize)->Cell {
        let i=x as usize;
        let j=y as usize;
        let u=x.fract();
        let v=y.fract();
        let lo=j*dim;
        let hi=(j+1).min(dim-1)*dim;
        let k=(i+1).min(dim-1);
        let (a,b,c,d)=(data[lo+i],data[lo+k],data[hi+i],data[hi+k]);
        std::array::from_fn(|m| {
            let l=a[m]+u*(b[m]-a[m]);
            let h=c[m]+u*(d[m]-c[m]);
            l+v*(h-l)
        })
    }

    pub(super) fn prepare(f:&RaceFace,w:u32,h:u32,tex:&[u8],mask:&[[u8;4]],g:&[u8],region:&[u8])->Option<Guide>{
        if w!=h || !matches!(w,1024|2048) || f.face>=16 || !(1..=8).contains(&f.style)
            || f.face/2+1!=f.style as u16 {return None;}
        let width=w as usize;
        let dim=width/8;
        let factor=8usize;
        let pair=(f.style as u16-1)*2;
        let mut local=vec![[0.;4];dim*dim];
        for (i,m) in mask.iter().enumerate(){
            if m[0]<128 || m[2]>32 || m[3]>32 || region[i]==1 || tex[4*i+3]<77 {continue;}
            let p=&mut local[(i/width/factor)*dim+(i%width)/factor];
            p[0]+=g[i] as f32;
            p[3]+=1.;
        }
        let palette=std::array::from_fn(|b| {
            let id=pair+b as u16;
            let src=crate::dat::character::face_guide(f.race,id)?;
            if src.len()!=4*dim*dim {return None;}
            let original=race_face(f.race,id)?;
            let mut data=vec![[0.;4];dim*dim];
            for (i,v) in data.iter_mut().enumerate(){
                let support=local[i][3]/(factor*factor) as f32;
                if support<0.16 {continue;}
                let translucent=src[i*4+3]<77;
                // The cap and fan overlap. The HD ends extend below a
                // cutout on the old cap, exposing unrelated flat colour
                // in a chevron. Continue those fibres toward the root tone.
                let cap=f.race==7 && f.style==5 && dim==128
                    && (34..=52).contains(&(i%dim)) && (24..=35).contains(&(i/dim));
                let tail=f.race==3 && f.style==8 && dim==128 && i%dim>=96 && i/dim>=96;
                if translucent && !cap && !tail {continue;}
                let weight=(support*1.8).min(1.);
                // In F4 the HD under-layer extends down over the skin
                // band in the original. Follow the painted root instead.
                let (x,y)=(i%dim,i/dim);
                let donor=if (f.race,f.style,dim)==(2,4,128) && x<59 && (46..=65).contains(&y) {
                    let row=45+(x.saturating_sub(32)*2/9);
                    x+dim*y.min(row)
                } else {i};
                let donor=if cap && translucent {x+dim*23} else {donor};
                let rgb=&src[4*donor..4*donor+3];
                let scale=if cap && !translucent {
                    // Soften the exposed edge where two panels overlap.
                    1.-0.11*super::smoothstep(23.,29.,y as f32)
                } else if cap && translucent {
                    0.79-0.18*super::smoothstep(24.,33.,y as f32)
                } else if tail && translucent {
                    // The HD bun has a longer edge than its source. The
                    // old dark keyline should feather into the pale lock.
                    1.12
                } else if f.race==7 && f.style==5 && x>105 && y>=94 {
                    1.+0.39*super::smoothstep(105.,111.,x as f32)
                        *(1.-super::smoothstep(101.,111.,y as f32))
                } else {1.};
                let m=scale*weight;
                *v=[rgb[0] as f32*m,rgb[1] as f32*m,rgb[2] as f32*m,weight];
            }
            if dim==128 && f.race==7 {ear_back(&mut data,70+f.style);}
            refine(&mut data,dim,f.race*10+f.style,b);
            smooth(&mut data,1,dim);
            Some((original.hair,data))
        });
        if palette.iter().all(Option::is_none){return None;}
        // Reduce the palette to a single colour transform for each
        // stock swatch. No source luminance is projected onto a lock.
        let grade = std::array::from_fn(|b| {
            let Some((colour, cells))=&palette[b] else {return [1.;3]};
            let tone=super::tone(super::unit(*colour),super::Tone::Hair);
            let gain=super::groom::exposure(f)*super::groom::hair_gain(f);
            let table:[[f32;3];256]=std::array::from_fn(|i| super::hair_shade(i as f32/255.,tone));
            let mut sum=[0.;3];
            let mut hd=[0.;3];
            for (v,m) in cells.iter().zip(&local) {
                if m[3]<24. || v[3]<0.33 {continue;}
                let i=(m[0]/m[3]).round() as usize;
                for j in 0..3 {
                    sum[j]+=v[j]/255.;
                    hd[j]+=v[3]*gain*table[i.min(255)][j];
                }
            }
            let weight=match (f.race,f.style){(2,2)=>0.45,(8,_)=>0.48,(7,_)=>0.63,_=>0.70};
            std::array::from_fn(|j| {
                let ratio=((sum[j]+3.)/(hd[j]+3.)).clamp(0.68,1.66);
                1.+weight*(ratio-1.)
            })
        });
        Some(Guide{palette,grade,width,code:f.race*10+f.style})
    }

    pub(super) struct Brush<'a>{base:&'a Guide,cells:&'a [Cell],beard:bool}
    impl Guide {
        pub(super) fn brush(&self,s:&Settings)->Option<Brush<'_>>{
            if s.two_tone || s.retail {return None;}
            let (_,cells)=self.palette.iter().flatten().find(|(hair,_)|*hair==s.hair)?;
            Some(Brush{base:self,cells,beard:s.beard.is_none()})
        }
    }
    impl Brush<'_>{
        #[inline]
        pub(super) fn apply(&self,i:usize,g:u8,region:u8,old:[f32;3])->[f32;3]{
            if region==1 || (region==2 && !self.beard) {return old;}
            let code=self.base.code;
            let n=self.base.width;
            let dim=n/8;
            let axis=|j:usize| ((j as f32+0.5)*(dim as f32/n as f32)-0.5).clamp(0.,(dim-1) as f32);
            let (x,y)=(axis(i%n),axis(i/n));
            let a=self.base.palette[0].as_ref().is_some_and(|(_,p)|std::ptr::eq(p.as_slice(),self.cells));
            let grade=self.base.grade[usize::from(!a)];
            let cover=if region>=3 && !self.beard {1.-(region-3) as f32/252.} else {1.};
            // Warm and cool markings in the ear and fur are pigment.
            // Separate chromaticity from brightness. No fixed highlight
            // can follow the camera or reappear on a reused UV island.
            let tint:[f32;3]=if code>=71 {
                let p=read(self.cells,x,y,dim);
                let chroma=[p[0],p[1],p[2]];
                let l=super::luma(chroma);
                let weight=0.56*super::smoothstep(6.,30.,l)*p[3].min(1.);
                let lum=super::luma(old);
                // The contrasting Galka crest and outer coat are two
                // distinct pigments. Recover the family, not the baked
                // highlights. Let the strand field carry the light.
                let tone=l/p[3].max(0.1);
                let coat = match code {
                    83 if a => 0.46+0.69*super::smoothstep(89.,158.,tone),
                    86 if a => 0.81+0.53*super::smoothstep(140.,194.,tone),
                    85|87 => 0.79+0.34*super::smoothstep(45.,106.,tone),
                    81|82|84|88 => 0.87+0.22*super::smoothstep(38.,100.,tone),
                    _ => 1.,
                };
                std::array::from_fn(|j| {
                    let hue=(chroma[j]/l.max(1.)*lum-old[j]).clamp(-0.12,0.12)*weight;
                    (old[j]+hue)*coat-old[j]
                })
            } else {[0.;3]};
            let bias=match (code,a) {
                (22,true)=>[1.125,1.108,1.045],
                (75,true)=>[1.136,1.016,0.978],
                (52,true)=>[1.087,1.022,0.96],
                (38,true)=>[1.047,1.038,1.018],
                (42,true)=>[1.032,1.023,1.041],
                (14,false)=>[0.956,0.922,0.915],
                _=>[1.;3],
            };
            let _=g;
            std::array::from_fn(|j|{
                let v=(old[j]*grade[j]+tint[j])*bias[j];
                let v=if v>0.87 {0.87+0.13*((v-0.87)/0.13).tanh()} else {v};
                (old[j]+cover*(v-old[j])).clamp(0.,1.)
            })
        }
    }
}

// Narrow accessory islands on the 1024 atlas. Preserve the weave on
// the fastener and the highlights in the enamel. The paint belongs to
// the fastener and should never travel along the hair or brow masks.
fn fasteners(p:&Prep,s:&Settings,out:&mut [u8]){
    let f=p.f;
    if p.w!=1024 || p.h!=1024 || f.face>=16 || s.retail {return;}
    let code=f.race*10+f.style;
    let (x0,y0,x1,y1)=match code {
        45=>(120,37,128,53),
        62|66=>(42,71,58,83),
        75=>(59,40,100,98),
        76=>(0,29,48,36),
        78=>(60,70,128,77),
        _=>return,
    };
    let id=(f.face&!1)+u16::from(s.palette_b);
    let Some(src)=crate::dat::character::face_guide(f.race,id) else {return;};
    if src.len()!=128*128*4 {return;}
    for y in y0*8..y1*8 {
        for x in x0*8..x1*8 {
            let i=y*1024+x;
            if p.a[i][0]>15 || p.a[i][2]>15 || out[4*i+3]<200 {continue;}
            let u=(x as f32+0.5)/8.;
            let v=(y as f32+0.5)/8.;
            let k=i*4;
            let old=[out[k] as f32,out[k+1] as f32,out[k+2] as f32];
            let light=luma(old);
            let a=match code {
                45=>smoothstep(120.,122.,u)*smoothstep(37.,38.5,v)*(1.-smoothstep(51.,53.,v)),
                62|66=>{
                    let (lo,hi)=if code==62 {(571.,650.)} else {(574.,662.)};
                    let y=y as f32;
                    smoothstep(42.6,43.7,u)*(1.-smoothstep(56.,57.25,u))
                        *smoothstep(lo,lo+6.,y)*(1.-smoothstep(hi-5.,hi,y))
                },
                76=>smoothstep(29.,31.5,v)*(1.-smoothstep(35.3,36.,v))*(1.-smoothstep(44.,48.,u)),
                75=>smoothstep(2.,8.,old[2]-old[0])*smoothstep(39.5,42.,v)*(1.-smoothstep(91.,96.,v)),
                _=>smoothstep(70.,72.,v)*(1.-smoothstep(75.,77.,v)),
            };
            if a<0.005 {continue;}
            let mut sampled=[0.;3];
            let xx=(u-0.5) as usize;
            let yy=(v-0.5) as usize;
            for dy in 0..=1 {
                for dx in 0..=1 {
                    let j=(128*(yy+dy)+(xx+dx).min(127))*4;
                    let w=(1.-(u-0.5-(xx+dx) as f32).abs())*(1.-(v-0.5-(yy+dy) as f32).abs());
                    for c in 0..3 {sampled[c]+=w*src[j+c] as f32;}
                }
            }
            for c in 0..3 {
                let (goal,weight)=match code {
                    45=>(sampled[c]+(light-68.).clamp(-35.,38.)*0.37,0.92),
                    62|66=>(sampled[c]+(light-70.).clamp(-28.,38.)*0.31,0.87),
                    76=>(sampled[c]+(light-66.).clamp(-30.,28.)*0.13,0.95),
                    75=>(sampled[c]+(light-31.).clamp(-12.,26.)*0.48,0.81),
                    _=>(sampled[c]+(light-93.).clamp(-48.,38.)*0.24,0.51),
                };
                out[k+c]=(old[c]+a*weight*(goal-old[c])).round() as u8;
            }
        }
    }
}
