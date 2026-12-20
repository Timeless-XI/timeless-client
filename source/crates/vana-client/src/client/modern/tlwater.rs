//! Timeless XI: "Living water", the fishing bar game's window (owner 2026-12-13/14; design canvas "Living water:
//! fishing mini-game", ca98f83d; claude/fishing_living_water.md and fishing_every_catch.md). The track is real water
//! that reads the fight: calmer and brighter as you reel in, churning and darker with a cold edge while the fish
//! slips, shaped by the zone's water (river, sea, lake and moat, marsh, underground), the time of day and rain. The
//! catch swims in it as its own game icon, straightened to swim level and bent slice by slice: tail swimmers beat
//! their tail, eels wave their whole body, crustaceans and frogs scuttle and kick with their claws, squid pulse,
//! shells drift, rays ripple. It never rises above the water line.
//!
//! The water itself is a shader (render/fishwater.rs); this draws everything over it (particles, rings, the catch
//! zone, the fish, splashes, the frame) and keeps the motion. Every motion is a running phase stepped by the frame
//! time and every change the fight makes is eased, so nothing ever jumps (the canvas's no-skip rules).

use super::super::World;
use super::super::timeless::fishing::{Done, Round, Verdict};
use crate::render::fishwater::{self, Water};
use egui::epaint::{CubicBezierShape, Vertex};
use egui::{Align2, Color32, Context, CornerRadius, FontId, Mesh, Pos2, Rect, Shape, Stroke, pos2, vec2};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Style {
    Tail,
    Whole,
    Crust,
    Paddle,
    Squid,
    Drift,
    Flat,
}

/// A catch's swimming: from the canvas's fish table (tlfish_table.rs).
pub(super) struct Fish {
    pub id: u16,
    pub style: Style,
    pub head: [f32; 2],
    pub tail: [f32; 2],
    pub len: f32,
    pub rot: f32,
    pub mirror: bool,
    pub vflip: bool,
    pub image: &'static str,
}

include!("tlfish_table.rs");

/// Timeless XI: the eight Elder fish (owner-approved on the canvas 2026-12-15), in the Timeless Aquarium's order
/// (server modules/timeless_aquarium: bit n). A bite on item 9000 + n is Elder n: it has no item of its own (the catch
/// goes to the aquarium). It swims shrouded and is named only once it is landed.
pub const ELDER_ITEM: u16 = 9000;
pub(super) const ELDER_NAMES: [&str; 8] = [
    "Ser Barbel the Unbowed",
    "The Ore-Eater",
    "Whiskerwise",
    "The Crimson Admiral",
    "Moonfin",
    "Rimecoil",
    "Herald of Tavnazia",
    "Siren's Lantern",
];
const ELDERS: [Fish; 8] = [
    Fish {
        id: 9000,
        style: Style::Tail,
        head: [30.0, 6.0],
        tail: [4.0, 22.0],
        len: 80.0,
        rot: -31.6,
        mirror: false,
        vflip: false,
        image: "elder_0",
    },
    Fish {
        id: 9001,
        style: Style::Tail,
        head: [30.0, 6.0],
        tail: [3.0, 26.0],
        len: 78.0,
        rot: -36.5,
        mirror: false,
        vflip: false,
        image: "elder_1",
    },
    Fish {
        id: 9002,
        style: Style::Tail,
        head: [30.0, 5.0],
        tail: [3.0, 26.0],
        len: 80.0,
        rot: -37.9,
        mirror: false,
        vflip: false,
        image: "elder_2",
    },
    Fish {
        id: 9003,
        style: Style::Tail,
        head: [30.0, 7.0],
        tail: [2.0, 28.0],
        len: 80.0,
        rot: -36.9,
        mirror: false,
        vflip: false,
        image: "elder_3",
    },
    Fish {
        id: 9004,
        style: Style::Tail,
        head: [30.0, 5.0],
        tail: [3.0, 27.0],
        len: 80.0,
        rot: -39.2,
        mirror: false,
        vflip: false,
        image: "elder_4",
    },
    // Rimecoil, unrolled straight: it swims like an eel
    Fish {
        id: 9005,
        style: Style::Whole,
        head: [2.0, 28.0],
        tail: [339.0, 28.0],
        len: 104.0,
        rot: 0.0,
        mirror: true,
        vflip: false,
        image: "elder_5",
    },
    Fish {
        id: 9006,
        style: Style::Tail,
        head: [30.0, 5.0],
        tail: [4.0, 27.0],
        len: 84.0,
        rot: -40.2,
        mirror: false,
        vflip: false,
        image: "elder_6",
    },
    Fish {
        id: 9007,
        style: Style::Tail,
        head: [29.0, 13.0],
        tail: [4.0, 30.0],
        len: 78.0,
        rot: -34.2,
        mirror: false,
        vflip: false,
        image: "elder_7",
    },
];

/// Which Elder a bite's item is (0..7), if any.
pub(super) fn elder_of(item: u16) -> Option<usize> {
    item.checked_sub(ELDER_ITEM).map(usize::from).filter(|&n| n < ELDERS.len())
}

/// An Elder's icon for the header (Rimecoil's curled one: its swimming image is unrolled).
fn elder_icon_png(n: usize) -> &'static [u8] {
    match n {
        0 => include_bytes!("../../../assets/modern/fish/elder_0.png"),
        1 => include_bytes!("../../../assets/modern/fish/elder_1.png"),
        2 => include_bytes!("../../../assets/modern/fish/elder_2.png"),
        3 => include_bytes!("../../../assets/modern/fish/elder_3.png"),
        4 => include_bytes!("../../../assets/modern/fish/elder_4.png"),
        5 => include_bytes!("../../../assets/modern/fish/elder_5_icon.png"),
        6 => include_bytes!("../../../assets/modern/fish/elder_6.png"),
        _ => include_bytes!("../../../assets/modern/fish/elder_7.png"),
    }
}

/// The header's texture for Elder `n` (made once).
fn elder_icon(ctx: &Context, n: usize) -> Option<egui::TextureId> {
    thread_local! {
        static ICONS: RefCell<std::collections::HashMap<usize, Option<egui::TextureHandle>>> = RefCell::default();
    }
    ICONS.with(|c| {
        c.borrow_mut()
            .entry(n)
            .or_insert_with(|| {
                let (w, h, rgba) = decode_png(elder_icon_png(n))?;
                let img = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
                Some(ctx.load_texture(format!("tl elder icon {n}"), img, egui::TextureOptions::LINEAR))
            })
            .as_ref()
            .map(|t| t.id())
    })
}

/// The straightened eels and pieced-back tails (owner-approved on the canvas).
fn embedded(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "black_eel" => include_bytes!("../../../assets/modern/fish/black_eel.png"),
        "4288_straight" => include_bytes!("../../../assets/modern/fish/4288_straight.png"),
        "4481_straight" => include_bytes!("../../../assets/modern/fish/4481_straight.png"),
        "5476_straight" => include_bytes!("../../../assets/modern/fish/5476_straight.png"),
        "5129_straight" => include_bytes!("../../../assets/modern/fish/5129_straight.png"),
        "5472_straight" => include_bytes!("../../../assets/modern/fish/5472_straight.png"),
        "4305_straight" => include_bytes!("../../../assets/modern/fish/4305_straight.png"),
        "5135_fixed" => include_bytes!("../../../assets/modern/fish/5135_fixed.png"),
        "4476_fixed" => include_bytes!("../../../assets/modern/fish/4476_fixed.png"),
        "5470_fixed" => include_bytes!("../../../assets/modern/fish/5470_fixed.png"),
        "4469_fixed" => include_bytes!("../../../assets/modern/fish/4469_fixed.png"),
        "elder_0" => include_bytes!("../../../assets/modern/fish/elder_0.png"),
        "elder_1" => include_bytes!("../../../assets/modern/fish/elder_1.png"),
        "elder_2" => include_bytes!("../../../assets/modern/fish/elder_2.png"),
        "elder_3" => include_bytes!("../../../assets/modern/fish/elder_3.png"),
        "elder_4" => include_bytes!("../../../assets/modern/fish/elder_4.png"),
        "elder_5" => include_bytes!("../../../assets/modern/fish/elder_5.png"),
        "elder_6" => include_bytes!("../../../assets/modern/fish/elder_6.png"),
        "elder_7" => include_bytes!("../../../assets/modern/fish/elder_7.png"),
        _ => return None,
    })
}

/// A sprite already straight (head right): drawn as it is. A pieced-back icon is straightened like a game icon.
fn already_straight(name: &str) -> bool {
    name == "black_eel" || name.ends_with("_straight")
}

/// The tallest a catch is drawn (owner 2026-12-14: it must stay in the water).
const MAXH: f32 = 54.0;
/// The water strip, in points: its height (the owner's taller bar) and the scroll caps either end.
const TRACK_H: f32 = 120.0;
const CAP: f32 = 22.0;

fn rgb(c: u32) -> [f32; 3] {
    [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}
fn mix3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}
fn col(c: [f32; 3], a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (c[0] * 255.0).round() as u8,
        (c[1] * 255.0).round() as u8,
        (c[2] * 255.0).round() as u8,
        (a.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}
fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// What the water reads from where you fish.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Kind {
    River,
    Sea,
    Lake,
    Marsh,
    Cavern,
}

struct Look {
    top: [f32; 3],
    deep: [f32; 3],
    light: [f32; 3],
    foam: [f32; 3],
    flow: f32,
    swell: f32,
    silt: f32,
    glow: f32,
}

fn look(k: Kind) -> Look {
    let l = |top, deep, light, foam, flow, swell, silt, glow| Look {
        top: rgb(top),
        deep: rgb(deep),
        light: rgb(light),
        foam: rgb(foam),
        flow,
        swell,
        silt,
        glow,
    };
    match k {
        Kind::River => l(0x317390, 0x245a74, 0xa6e2ee, 0xeefdff, 1.0, 0.25, 0.05, 0.0),
        Kind::Sea => l(0x2c6698, 0x1e4a7c, 0xa6d2f4, 0xffffff, 0.35, 1.0, 0.03, 0.0),
        Kind::Lake => l(0x34677f, 0x2b5b72, 0xa8dce6, 0xe6fcff, 0.18, 0.35, 0.05, 0.0),
        Kind::Marsh => l(0x526242, 0x323e2a, 0xc4d396, 0xecf0cc, 0.1, 0.2, 0.7, 0.0),
        Kind::Cavern => l(0x25336a, 0x0b1131, 0x7fd5f4, 0xc8f3ff, 0.07, 0.15, 0.1, 1.0),
    }
}

/// The water of a zone, from its name (fishing spots in towns, fields and dungeons): underground first, then marshes,
/// the sea and lakes and moats; rivers and streams otherwise.
pub(super) fn kind_of(name: &str) -> Kind {
    let n = name.to_ascii_lowercase();
    let any = |ws: &[&str]| ws.iter().any(|w| n.contains(w));
    if any(&[
        "grotto",
        "cave",
        "cavern",
        "labyrinth",
        "tunnel",
        "mines",
        "den of",
        "crawlers",
        "ruins",
        "palace",
        "shrine",
        "temple",
        "sanctum",
        "tower",
        "kuftal",
        "ifrit",
        "korroloka",
        "zeruhn",
        "dangruf",
        "gusgen",
        "ordelle",
        "ranguemont",
        "maze",
        "dungeon",
        "garlaige",
        "oldton",
        "newton",
        "bostaunieux",
        "outpost",
        "catacomb",
        "toraimarai",
        "fortress",
        "citadel",
        "cauldron",
        "lair",
        "quicksand",
        "boyahda",
        "sea serpent",
        "vault",
    ]) {
        return Kind::Cavern;
    }
    if any(&["marsh", "swamp", "bog", "mire", "pashhow", "caedarva", "wetland", "fen"]) {
        return Kind::Marsh;
    }
    if any(&[
        "sea",
        "coast",
        "beach",
        "bay",
        "cape",
        "shore",
        "selbina",
        "mhaura",
        "ferry",
        "ship",
        "archipelago",
        "isle",
        "island",
        "port ",
        "harbor",
        "bibiki",
        "purgonorgo",
        "kazham",
        "norg",
        "nashmau",
        "arrapago",
        "valkurm",
        "buburimu",
        "misareaux",
        "safehold",
        "qufim",
        "mamook",
        "aht urhgan",
        "whitegate",
    ]) {
        return Kind::Sea;
    }
    if any(&["moat", "lake", "castle", "pond", "oasis", "waters", "spring", "lagoon"]) {
        return Kind::Lake;
    }
    Kind::River
}

/// A particle: under the water (bubbles, motes, silt, glow) or thrown above it (drops, mist).
#[derive(Clone, Copy, PartialEq)]
enum PK {
    Bub,
    Mote,
    Glow,
    Silt,
    Drop,
    Mist,
}

#[derive(Clone)]
struct Part {
    k: PK,
    x: f32,
    y: f32,
    r: f32,
    vx: f32,
    vy: f32,
    g: f32,
    life: f32,
    delay: f32,
    sd: f32,
    wf: f32,
}

struct Ring {
    x: f32,
    y: f32,
    r: f32,
    v: f32,
    a: f32,
    sd: f32,
    fade: f32,
    delay: f32,
}

struct Trail {
    x: f32,
    y: f32,
    age: f32,
    s: f32,
    vy: f32,
}

struct Rain {
    x: f32,
    y: f32,
    v: f32,
    l: f32,
    a: f32,
    hit: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Fight,
    Landed,
    Lost,
}

/// Everything the water and the fish keep between frames.
struct Live {
    item: u16,
    rng: u64,
    last_t: f32,
    tt: f32,
    w: f32,
    h: f32,
    fish: f32,
    fv: f32,
    last_dir: f32,
    tail_ph: f32,
    beat: f32,
    eel_ph: f32,
    eel_rate: f32,
    eel_env: f32,
    fyv: f32,
    fy_off: f32,
    fy_base: f32,
    fy_push: Option<f32>,
    fy_px: f32,
    burst: f32,
    face: f32,
    fhist: Vec<(f32, f32)>,
    flick: f32,
    flee_hold: f32,
    was_fleeing: bool,
    turb_s: Option<f32>,
    p: f32,
    wa: f32,
    wb: f32,
    shown: f32,
    slip: f32,
    lift: Option<f32>,
    prog_s: Option<f32>,
    zone_glow: f32,
    parts: Vec<Part>,
    rings: Vec<Ring>,
    rain: Vec<Rain>,
    trail: Vec<Trail>,
    trail_t: f32,
    stream: Option<(f32, u32, f32)>,
    stream_t: f32,
    splash: Option<[f32; 4]>,
    state: State,
    state_t: f32,
    swim: u8,
    surf_base: f32,
    swell: f32,
}

impl Live {
    fn new(item: u16, seed: u64) -> Live {
        Live {
            item,
            rng: seed | 1,
            last_t: 0.0,
            tt: 0.0,
            w: 600.0,
            h: TRACK_H,
            fish: 0.5,
            fv: 0.0,
            last_dir: 1.0,
            tail_ph: 0.0,
            beat: 0.0,
            eel_ph: 0.0,
            eel_rate: 3.2,
            eel_env: 0.7,
            fyv: 0.0,
            fy_off: 0.0,
            fy_base: 0.5,
            fy_push: None,
            fy_px: TRACK_H * 0.6,
            burst: 0.0,
            face: 1.0,
            fhist: Vec::new(),
            flick: 0.0,
            flee_hold: 0.0,
            was_fleeing: false,
            turb_s: None,
            p: 0.0,
            wa: 0.0,
            wb: 0.0,
            shown: 1.0,
            slip: 0.0,
            lift: None,
            prog_s: None,
            zone_glow: 0.0,
            parts: Vec::new(),
            rings: Vec::new(),
            rain: Vec::new(),
            trail: Vec::new(),
            trail_t: 0.0,
            stream: None,
            stream_t: 2.0,
            splash: None,
            state: State::Fight,
            state_t: 0.0,
            swim: 1,
            surf_base: 36.0,
            swell: 0.3,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    /// The resting water line: about a third down, never more than 36 points of air.
    fn surf_y(&self) -> f32 {
        (self.h * 0.36).min(36.0)
    }

    /// The surface line: the same waves the shader draws (crest_y).
    fn crest_at(&self, x: f32) -> f32 {
        let turb = self.turb_s.unwrap_or(0.3);
        let a1 = 1.0 + turb * 3.0;
        let a2 = 4.0 + self.swell * 6.0 + turb * 3.0;
        let (wa, wb) = (self.wa, self.wb);
        self.surf_y()
            + (x * 0.031 + wa).sin() * a1 * (0.65 + 0.35 * (x * 0.0043 + wb * 0.37 + 1.1).sin())
            + (x * 0.0093 - wb).sin() * a2 * (0.75 + 0.25 * (x * 0.0021 + wb * 0.21).sin())
            + (x * 0.0171 + wa * 0.61 + 1.3).sin() * a1 * 0.6 * (0.5 + 0.5 * (x * 0.0023 - wa * 0.13).sin())
            + (x * 0.057 - wa * 1.73 + 0.7).sin() * a1 * 0.25 * (0.5 + 0.5 * (x * 0.011 + wb * 0.9).sin())
    }

    /// A depth below the resting line: 0 just under it, 1 at the bottom.
    fn under_y(&self, f: f32) -> f32 {
        let s = self.surf_y() + 14.0;
        s + (self.h - s) * f
    }

    fn wander(&mut self, v: f32, pull: f32, kick: f32, dt: f32) -> f32 {
        v - v * pull * dt + (self.rnd() - 0.5) * kick * dt.sqrt()
    }

    fn ring(&mut self, x: f32, y: f32, s: f32, delay: f32) {
        let (sd, fade) = (self.rnd() * 100.0, self.rnd());
        self.rings.push(Ring { x, y, r: 1.5 + s * 3.0, v: 18.0 + s * 55.0, a: 0.3 + 0.5 * s, sd, fade, delay });
    }

    fn part(&mut self, k: PK, x: f32, y: f32, r: f32, vx: f32, vy: f32, g: f32, life: f32, delay: f32) {
        let (sd, wf) = (self.rnd() * TAU, 3.0 + self.rnd() * 5.0);
        self.parts.push(Part { k, x, y, r, vx, vy, g, life, delay, sd, wf });
    }

    /// A splash: a column of water in the middle, a crown thrown to the sides, mist, and rings opening unevenly.
    fn splash(&mut self, n: usize, x: f32, big: bool) {
        let sy = self.crest_at(x);
        let power = if big { 1.0 } else { 0.55 };
        for _ in 0..n {
            let column = self.rnd() < 0.35;
            let side = if self.rnd() < 0.5 { -1.0 } else { 1.0 };
            let r = 0.6 + self.rnd().powf(2.2) * if big { 3.4 } else { 2.2 };
            let sp = power * (0.45 + self.rnd() * 0.9);
            let vx = if column { (self.rnd() - 0.5) * 60.0 } else { side * (35.0 + self.rnd() * 170.0) };
            let vy = -(if column { 115.0 + self.rnd() * 95.0 } else { 40.0 + self.rnd() * 85.0 });
            let px = x + (self.rnd() - 0.5) * if column { 10.0 } else { 28.0 };
            let delay = self.rnd() * if big { 0.2 } else { 0.08 };
            self.part(PK::Drop, px, sy - 1.0, r, vx * sp, vy * sp, 430.0 - r * 25.0, 3.0, delay);
        }
        for _ in 0..((n as f32 * 0.4).ceil() as usize) {
            let (px, r) = (x + (self.rnd() - 0.5) * 30.0, 3.0 + self.rnd() * 6.0);
            let (vx, vy) = ((self.rnd() - 0.5) * 140.0 * power, -(30.0 + self.rnd() * 90.0) * power);
            let (life, delay) = (0.6 + self.rnd() * 0.6, self.rnd() * 0.1);
            self.part(PK::Mist, px, sy - 2.0, r, vx, vy, 30.0, life, delay);
        }
        self.ring(x, sy, if big { 1.0 } else { 0.5 }, 0.0);
        let (dx, d) = ((self.rnd() - 0.5) * 6.0, 0.1 + self.rnd() * 0.1);
        self.ring(x + dx, sy, if big { 0.7 } else { 0.35 }, d);
        if big {
            let (dx, d) = ((self.rnd() - 0.5) * 10.0, 0.3 + self.rnd() * 0.15);
            self.ring(x + dx, sy, 0.5, d);
            self.splash = Some([x, sy + 6.0, 0.0, 1.0]);
        } else if self.splash.is_none_or(|s| s[2] > 1.2) {
            self.splash = Some([x, sy + 4.0, 0.0, 0.35]);
        }
    }

    /// The fish's facing a moment ago (a turn runs head to tail).
    fn face_at(&self, tq: f32) -> f32 {
        let mut f = self.face;
        for &(t, v) in self.fhist.iter().rev() {
            f = v;
            if t <= tq {
                break;
            }
        }
        f
    }
}

thread_local! {
    static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
    /// Straightened catches: item id -> (texture, its size in pixels).
    static SPRITES: RefCell<HashMap<u16, Option<(egui::TextureHandle, [f32; 2])>>> = RefCell::new(HashMap::new());
}

/// The difficulty's roughness: Easy calm .. Very hard wild (the canvas's moods).
fn turbulence(d: u16) -> f32 {
    let pts = [(0.0, 0.1), (20.0, 0.14), (48.0, 0.25), (63.0, 0.34), (78.0, 0.56), (95.0, 0.8), (120.0, 0.9)];
    let d = d as f32;
    for w in pts.windows(2) {
        let ((a, ta), (b, tb)) = (w[0], w[1]);
        if d <= b {
            return ta + (tb - ta) * ((d - a) / (b - a)).clamp(0.0, 1.0);
        }
    }
    0.9
}

/// The swim style now: mixed swimmers change every four seconds.
fn swim_now(behaviour: u8, t: f32) -> u8 {
    if behaviour == 0 || behaviour > 4 { [1, 4, 2, 3][((t / 4.0) as usize) % 4] } else { behaviour }
}

/// The catch's own icon, bicubic-sampled, turned so its head points right and trimmed: (width, height, rgba).
fn straighten(
    src: &[u8],
    sw: usize,
    sh: usize,
    rot: f32,
    mirror: bool,
    vflip: bool,
) -> Option<(usize, usize, Vec<u8>)> {
    if src.len() < sw * sh * 4 || sw == 0 || sh == 0 {
        return None;
    }
    let s = ((256.0 / sw.max(sh) as f32).round()).max(1.0);
    let d = ((((sw * sw + sh * sh) as f32).sqrt() * s * 1.03).ceil() as usize) + 2;
    let ang = rot.to_radians();
    let (sn, cs) = ang.sin_cos();
    // premultiplied source, for clean edges
    let px = |x: i32, y: i32| -> [f32; 4] {
        if x < 0 || y < 0 || x >= sw as i32 || y >= sh as i32 {
            return [0.0; 4];
        }
        let i = (y as usize * sw + x as usize) * 4;
        let a = src[i + 3] as f32 / 255.0;
        [src[i] as f32 * a, src[i + 1] as f32 * a, src[i + 2] as f32 * a, src[i + 3] as f32]
    };
    let cubic = |t: f32| -> [f32; 4] {
        // Catmull-Rom weights
        let t2 = t * t;
        let t3 = t2 * t;
        [-0.5 * t3 + t2 - 0.5 * t, 1.5 * t3 - 2.5 * t2 + 1.0, -1.5 * t3 + 2.0 * t2 + 0.5 * t, 0.5 * t3 - 0.5 * t2]
    };
    let mut big = vec![0f32; d * d * 4];
    for y in 0..d {
        for x in 0..d {
            // the canvas turned the upscaled icon by -ang about the centre: undo that for this pixel
            let (dx, dy) = (x as f32 + 0.5 - d as f32 / 2.0, y as f32 + 0.5 - d as f32 / 2.0);
            let (ux, uy) = (dx * cs - dy * sn, dx * sn + dy * cs);
            let (fx, fy) = (ux / s + sw as f32 / 2.0 - 0.5, uy / s + sh as f32 / 2.0 - 0.5);
            if fx < -2.0 || fy < -2.0 || fx > sw as f32 + 1.0 || fy > sh as f32 + 1.0 {
                continue;
            }
            let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
            let (wx, wy) = (cubic(fx - ix as f32), cubic(fy - iy as f32));
            let mut acc = [0f32; 4];
            for (j, wyj) in wy.iter().enumerate() {
                for (i, wxi) in wx.iter().enumerate() {
                    let p = px(ix - 1 + i as i32, iy - 1 + j as i32);
                    let w = wxi * wyj;
                    for c in 0..4 {
                        acc[c] += p[c] * w;
                    }
                }
            }
            let o = (y * d + x) * 4;
            big[o..o + 4].copy_from_slice(&acc);
        }
    }
    let (mut x0, mut y0, mut x1, mut y1) = (d, d, 0, 0);
    for y in 0..d {
        for x in 0..d {
            if big[(y * d + x) * 4 + 3] > 24.0 {
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let sx = if mirror { x0 + w - 1 - x } else { x0 + x };
            let sy = if vflip { y0 + h - 1 - y } else { y0 + y };
            let i = (sy * d + sx) * 4;
            let a = big[i + 3].clamp(0.0, 255.0);
            let o = (y * w + x) * 4;
            if a > 0.5 {
                // back from premultiplied (rgb x alpha/255) to straight
                let k = 255.0 / a;
                for c in 0..3 {
                    out[o + c] = (big[i + c] * k).clamp(0.0, 255.0) as u8;
                }
                out[o + 3] = a as u8;
            }
        }
    }
    Some((w, h, out))
}

fn decode_png(bytes: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0u8; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    Some((info.width as usize, info.height as usize, buf))
}

/// The catch's swimming sprite (made once): the straight sprite, a pieced-back icon or the game icon straightened.
fn sprite(ctx: &Context, icon: Option<&[u8]>, f: &Fish) -> Option<(egui::TextureId, [f32; 2])> {
    SPRITES.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(s) = c.get(&f.id) {
            return s.as_ref().map(|(t, sz)| (t.id(), *sz));
        }
        let made = if !f.image.is_empty() {
            let png = embedded(f.image).and_then(decode_png);
            match png {
                Some((iw, ih, rgba)) if already_straight(f.image) => Some((iw, ih, rgba)),
                Some((iw, ih, rgba)) => straighten(&rgba, iw, ih, f.rot, f.mirror, f.vflip),
                None => None,
            }
        } else {
            // the icons load with the item data: not cached as missing until they're in
            let rgba = icon?;
            straighten(rgba, 32, 32, f.rot, f.mirror, f.vflip)
        };
        let out = made.map(|(iw, ih, rgba)| {
            let img = egui::ColorImage::from_rgba_unmultiplied([iw, ih], &rgba);
            let t = ctx.load_texture(format!("tl fish {}", f.id), img, egui::TextureOptions::LINEAR);
            (t, [iw as f32, ih as f32])
        });
        let r = out.as_ref().map(|(t, sz)| (t.id(), *sz));
        c.insert(f.id, out);
        r
    })
}

fn fish_of(id: u16) -> Option<&'static Fish> {
    FISH.iter().chain(ELDERS.iter()).find(|f| f.id == id)
}

/// The catch's drawn size: half its length and half its height.
fn fish_box(f: Option<&Fish>, spr: Option<[f32; 2]>) -> (f32, f32) {
    match (f, spr) {
        (Some(f), Some([w, h])) if w > 0.0 && h > 0.0 => {
            let k = (f.len / w).min(MAXH / h);
            (w * k / 2.0, h * k / 2.0)
        }
        _ => (16.0, 12.0),
    }
}

/// One frame of the fight: what the round says, and the water's own motion.
struct Frame<'a> {
    g: &'a Round,
    kind: Kind,
    night: bool,
    dusk: bool,
    rain: bool,
    /// An Elder on the line: deep violet water, gold motes, a gilded edge, the catch shrouded.
    elder: bool,
}

fn step(l: &mut Live, fr: &Frame, dt: f32, (hl, hh): (f32, f32)) {
    let g = fr.g;
    let lk = look(fr.kind);
    l.swell = lk.swell;
    l.tt += dt;
    let t = l.tt;
    // the fight's state
    let want = match g.done {
        None => State::Fight,
        Some(Done::Win) => State::Landed,
        Some(_) => State::Lost,
    };
    if want != l.state {
        l.state = want;
        l.state_t = 0.0;
        if want == State::Landed {
            let x = l.fish * l.w;
            // a monster subdued throws up a bigger one, with a second burst a moment later
            let big = g.bite.monster();
            l.splash(if big { 110 } else { 70 }, x, true);
            if big {
                let x2 = x + (l.rnd() - 0.5) * 30.0;
                l.splash(40, x2, false);
            }
        }
    }
    l.state_t += dt;
    // the fish follows the round's own position; its speed, effort and tail beats come from how it moves
    let target = g.fish_x.clamp(0.0, 1.0);
    let fv_now = g.fish_speed();
    l.fv += (fv_now - l.fv) * (dt * 10.0).min(1.0);
    l.fish = target;
    if l.fv.abs() > 0.03 {
        l.last_dir = l.fv.signum();
    }
    l.swim = swim_now(g.bite.behaviour, g.t);
    let effort = (l.fv.abs() * 2.5).min(1.0);
    let dart = l.swim == 4;
    let jit = 0.85 + 0.3 * l.rnd();
    l.tail_ph += dt * (3.0 + effort * if dart { 15.0 } else { 6.5 }) * jit;
    l.beat = l.tail_ph.sin().max(0.0).powi(2);
    let eel_want = 3.2 + effort * if dart { 9.0 } else { 5.0 };
    l.eel_rate += (eel_want - l.eel_rate) * (dt * 2.5).min(1.0);
    l.eel_ph += l.eel_rate * dt;
    l.eel_env += ((0.62 + 0.38 * effort) - l.eel_env) * (dt * 2.0).min(1.0);
    let kick = (l.rnd() - 0.5) * (30.0 + 90.0 * effort) * dt.sqrt();
    l.fyv += (-l.fy_off * 5.0 - l.fyv * 2.6) * dt + kick;
    l.fy_off = (l.fy_off + l.fyv * dt).clamp(-11.0, 11.0);
    if dart && l.fv.abs() > 0.5 && l.burst <= 0.0 {
        l.burst = 0.35;
    }
    l.burst = (l.burst - dt).max(0.0);
    // roughness and the running phases (never time x speed)
    let mut turb = turbulence(g.bite.difficulty);
    match l.state {
        State::Fight => turb *= if g.inside { 1.0 - 0.35 * g.meter } else { 1.25 },
        State::Landed => turb *= (1.0 - l.state_t * 0.6).max(0.15),
        State::Lost => turb *= 1.5 - l.state_t.min(1.0) * 0.6,
    }
    let ts = l.turb_s.map_or(turb, |s| s + (turb - s) * (dt * 1.2).min(1.0));
    l.turb_s = Some(ts);
    let gust = 0.5 * (t * 0.23 + 1.0).sin() + 0.3 * (t * 0.61 + 2.0).sin() + 0.2 * (t * 1.07 + 0.4).sin();
    l.p = (l.p + (0.05 + 0.32 * lk.flow) * (0.55 + 0.9 * ts) * (1.0 + 0.3 * gust) * dt) % 4096.0;
    l.wa = (l.wa + (1.0 + ts * 1.4) * dt) % 6283.1853;
    l.wb = (l.wb + (0.4 + lk.swell * 0.6) * dt) % 6283.1853;
    l.shown += ((if l.state != State::Lost { 1.0 } else { 0.0 }) - l.shown) * (dt * 3.0).min(1.0);
    l.slip += ((if l.state == State::Fight && !g.inside { 1.0 } else { 0.0 }) - l.slip) * (dt * 3.0).min(1.0);
    l.zone_glow += ((if l.state == State::Fight && g.inside { 1.0 } else { 0.0 }) - l.zone_glow) * (dt * 5.0).min(1.0);
    let lift_want = match l.state {
        State::Fight => g.meter * 0.12,
        State::Landed => 0.22,
        State::Lost => -0.15,
    };
    l.lift = Some(l.lift.map_or(lift_want, |v| v + (lift_want - v) * (dt * 2.0).min(1.0)));
    let prog = if l.state == State::Landed { 1.0 } else { g.meter };
    l.prog_s = Some(l.prog_s.map_or(prog, |v| v + (prog - v) * (dt * 4.0).min(1.0)));
    // depth by style, kept under the water line (owner 2026-12-14)
    let base_want = match l.swim {
        2 => 0.72,
        3 => 0.3,
        _ => 0.5,
    };
    l.fy_base += (base_want - l.fy_base) * (dt * 1.5).min(1.0);
    let fx = l.fish * l.w;
    let surf = l.surf_y();
    let mut fy = surf + (l.h - surf) * l.fy_base + l.fy_off;
    let tilt_a = (l.fyv.abs() / ((l.fv * l.w).abs() + 50.0)).min(0.4) * 0.8;
    let half = hh + hl * tilt_a.sin();
    let mut cmax = f32::MIN;
    for i in -2..=2 {
        cmax = cmax.max(l.crest_at(fx + i as f32 * hl / 2.0));
    }
    let (lo, hi) = (cmax + half + 3.0, l.h - half - 2.0);
    let want = lo.max(hi.min(fy)) - fy;
    let push = l.fy_push.map_or(want, |p| p + (want - p) * (dt * 9.0).min(1.0));
    l.fy_push = Some(push);
    fy += push.max(lo - 4.0 - fy);
    l.fy_px = fy;
    // turning takes a moment
    l.face += (l.last_dir - l.face) * (dt * 4.5).min(1.0);
    l.fhist.push((t, l.face));
    while l.fhist.len() > 2 && l.fhist[0].0 < t - 0.6 {
        l.fhist.remove(0);
    }
    // a crustacean that bursts forward flicks its tail as it starts
    let crust = fish_of(g.bite.item).is_some_and(|f| matches!(f.style, Style::Crust | Style::Paddle));
    let flee_now = crust && l.state == State::Fight && l.fv.abs() > 0.3;
    l.flee_hold = if flee_now { 0.7 } else { (l.flee_hold - dt).max(0.0) };
    let fleeing = crust && l.flee_hold > 0.0;
    if fleeing && !l.was_fleeing {
        l.flick = 0.35;
    }
    l.was_fleeing = fleeing;
    l.flick = (l.flick - dt).max(0.0);
    if let Some(s) = l.splash.as_mut() {
        s[2] += dt;
    }
    // the wake: points left behind that spread, fade and drift with the current
    let drift = (30.0 + 140.0 * lk.flow) * (0.6 + ts) * 0.18;
    for q in l.trail.iter_mut() {
        q.age += dt;
        q.x += drift * dt;
        q.y += q.vy * dt;
    }
    l.trail_t += dt;
    if l.state == State::Fight && l.trail_t > 1.0 / 24.0 {
        l.trail_t = 0.0;
        let spd = l.fv.abs();
        let (r1, r2, r3, r4) = (l.rnd(), l.rnd(), l.rnd(), l.rnd());
        let tr = Trail {
            x: fx - l.last_dir * 12.0 + (r1 - 0.5) * 4.0,
            y: l.fy_px + (r2 - 0.5) * 5.0,
            age: 0.0,
            s: (0.06 + spd * 2.0 + l.beat * 0.2).min(1.0) * (0.8 + r3 * 0.4),
            vy: (r4 - 0.5) * 6.0,
        };
        l.trail.insert(0, tr);
    }
    l.trail.retain(|q| q.age < 2.0);
    l.trail.truncate(24);
    advance(l, fr, &lk, dt, ts);
}

/// The particles: bubbles, motes, silt and glow in the water; spray, drops and mist above it; rain; rings.
fn advance(l: &mut Live, fr: &Frame, lk: &Look, dt: f32, turb: f32) {
    let (w, h) = (l.w, l.h);
    let flow_spd = (30.0 + 140.0 * lk.flow) * (0.6 + turb);
    let fx = l.fish * w;
    let fight = l.state == State::Fight;
    let rate = if lk.glow > 0.0 { 7.0 } else { 4.5 }
        + if l.swim == 2 { 10.0 } else { 0.0 }
        + lk.silt * 6.0
        + if fr.elder { 8.0 } else { 0.0 };
    l.stream_t -= dt;
    if l.stream_t <= 0.0 && lk.silt < 0.5 {
        let (x, n, d) = (30.0 + l.rnd() * (w - 60.0), 5 + (l.rnd() * 7.0) as u32, 3.0 + l.rnd() * 5.0);
        l.stream = Some((x, n, 0.0));
        l.stream_t = d;
    }
    if let Some((sx, n, gap)) = l.stream
        && n > 0
    {
        let gap = gap - dt;
        if gap <= 0.0 {
            let (dx, r, ng) = ((l.rnd() - 0.5) * 4.0, 0.6 + l.rnd() * 1.6, 0.12 + l.rnd() * 0.3);
            l.part(PK::Bub, sx + dx, h - 4.0, r, 0.0, -10.0, 0.0, 5.0, 0.0);
            l.stream = Some((sx, n - 1, ng));
        } else {
            l.stream = Some((sx, n, gap));
        }
    }
    if l.rnd() < rate * dt {
        let (a, b, dz) = (l.rnd(), l.rnd(), l.rnd());
        if fr.elder && a < 0.5 {
            // an Elder's slow gold motes, drifting up
            let (x, y, r, vy, vx, life) = (
                b * w,
                l.under_y(0.15 + dz * 0.8),
                1.0 + l.rnd() * 1.6,
                -4.0 - l.rnd() * 6.0,
                (l.rnd() - 0.5) * 8.0,
                4.0 + l.rnd() * 3.0,
            );
            l.part(PK::Mote, x, y, r, vx, vy, 0.0, life, 0.0);
        } else if lk.glow > 0.0 && a < 0.6 {
            let (x, y, r, vy, vx, life) = (
                b * w,
                l.under_y(0.15 + dz * 0.8),
                1.0 + l.rnd() * 1.8,
                -2.0 - l.rnd() * 4.0,
                (l.rnd() - 0.5) * 4.0,
                5.0 + l.rnd() * 3.0,
            );
            l.part(PK::Glow, x, y, r, vx, vy, 0.0, life, 0.0);
        } else if lk.silt > 0.5 && a < 0.7 {
            let (x, y, r, vy, vx) =
                (b * w, l.under_y(0.15 + dz * 0.8), 0.8 + l.rnd() * 1.6, 2.0 + l.rnd() * 3.0, (l.rnd() - 0.5) * 6.0);
            l.part(PK::Silt, x, y, r, vx, vy, 0.0, 5.0, 0.0);
        } else {
            let (x, y, r, vy) = (b * w, l.under_y(0.6 + dz * 0.38), 0.8 + l.rnd() * 2.0, -14.0 - l.rnd() * 18.0);
            l.part(PK::Bub, x, y, r, 0.0, vy, 0.0, 4.0, 0.0);
        }
    }
    if l.swim == 2 && fight && l.rnd() < 14.0 * dt {
        let (x, r, vy) = (fx + (l.rnd() - 0.5) * 16.0, 1.0 + l.rnd() * 2.5, -20.0 - l.rnd() * 25.0);
        let y = l.under_y(0.7);
        l.part(PK::Bub, x, y, r, 0.0, vy, 0.0, 3.0, 0.0);
    }
    // a fish pulling hard throws a little spray off its tail
    if fight && l.fv.abs() > 0.16 && l.rnd() < l.fv.abs() * 7.0 * dt {
        let bx = fx - l.last_dir * (22.0 + l.rnd() * 10.0);
        let by = l.crest_at(bx);
        let n = 1 + (l.rnd() * 3.0) as usize;
        for _ in 0..n {
            let (x, r) = (bx + (l.rnd() - 0.5) * 8.0, 0.6 + l.rnd() * 1.3);
            let (vx, vy, d) = (-l.last_dir * (40.0 + l.rnd() * 90.0), -(40.0 + l.rnd() * 70.0), l.rnd() * 0.05);
            l.part(PK::Drop, x, by - 1.0, r, vx, vy, 420.0, 2.0, d);
        }
    }
    if l.burst > 0.2 && l.rnd() < 5.0 * dt {
        let (n, x) = (3 + (l.rnd() * 4.0) as usize, fx + (l.rnd() - 0.5) * 20.0);
        l.splash(n, x, false);
    }
    if fr.rain {
        let mut n = 34.0 * dt;
        while n > 0.0 {
            if l.rnd() < n {
                let d = Rain {
                    x: l.rnd() * (w + 40.0),
                    y: -6.0 - l.rnd() * 20.0,
                    v: 330.0 + l.rnd() * 220.0,
                    l: 5.0 + l.rnd() * 9.0,
                    a: 0.12 + l.rnd() * 0.25,
                    hit: false,
                };
                l.rain.push(d);
            }
            n -= 1.0;
        }
    }
    let mut hits = Vec::new();
    for d in l.rain.iter_mut() {
        d.y += d.v * dt;
        d.x -= d.v * 0.12 * dt;
    }
    for i in 0..l.rain.len() {
        let (x, y) = (l.rain[i].x, l.rain[i].y);
        if y > l.crest_at(x) {
            l.rain[i].hit = true;
            hits.push(x);
        }
    }
    for x in hits {
        if l.rnd() < 0.75 {
            let (y, s) = (l.crest_at(x), 0.18 + l.rnd() * 0.2);
            l.ring(x, y, s, 0.0);
        }
    }
    l.rain.retain(|d| !d.hit);
    if l.rain.len() > 80 {
        let k = l.rain.len() - 80;
        l.rain.drain(..k);
    }
    if l.swim == 3 && fight && l.rnd() < 2.2 * dt {
        let (x, s) = (fx + (l.rnd() - 0.5) * 18.0, 0.35 + l.rnd() * 0.3);
        let y = l.crest_at(fx);
        l.ring(x, y, s, 0.0);
    }
    if fight && l.fv.abs() > 0.2 && l.rnd() < l.fv.abs() * 14.0 * dt {
        let (y, r) = (l.fy_px + (l.rnd() - 0.5) * 8.0, 0.6 + l.rnd() * 1.4);
        l.part(PK::Bub, fx - l.last_dir * 16.0, y, r, -l.last_dir * 20.0, -6.0, 0.0, 3.0, 0.0);
    }
    let tt = l.tt;
    let mut new_rings = Vec::new();
    let mut parts = std::mem::take(&mut l.parts);
    for q in parts.iter_mut() {
        if q.delay > 0.0 {
            q.delay -= dt;
            continue;
        }
        match q.k {
            PK::Drop | PK::Mist => {
                let drag = if q.k == PK::Mist { 3.5 } else { 0.9 };
                q.vx *= (-drag * dt).exp();
                q.vy = q.vy * (-drag * 0.4 * dt).exp() + q.g * dt;
                q.x += q.vx * dt;
                q.y += q.vy * dt;
                q.life -= dt;
                if q.k == PK::Drop && q.vy > 0.0 && q.y > l.crest_at(q.x) {
                    q.life = 0.0;
                    if q.r > 1.4 {
                        new_rings.push((q.x, 0.12 + q.r * 0.05));
                    }
                }
            }
            PK::Bub => {
                q.vy += (-(10.0 + q.r * 9.0) - q.vy) * (dt * 2.0).min(1.0);
                q.vx *= (-2.0 * dt).exp();
                q.x += (q.vx + (tt * q.wf + q.sd).sin() * q.r * 7.0 + flow_spd * 0.15) * dt;
                q.y += q.vy * dt;
                q.life -= dt;
                if q.y - q.r < l.crest_at(q.x) + 1.0 {
                    q.life = 0.0;
                    if q.r > 1.2 {
                        new_rings.push((q.x, 0.1 + q.r * 0.04));
                    }
                }
            }
            _ => {
                q.vx += ((q.y * 0.06 + tt * 0.5 + q.sd).sin() * 7.0 - q.vx * 0.6) * dt;
                q.vy += ((q.x * 0.035 - tt * 0.4 + q.sd).cos() * 4.0) * dt;
                q.x += (q.vx + flow_spd * 0.15) * dt;
                q.y += q.vy * dt;
                q.life -= dt;
                let cy = l.crest_at(q.x) + 2.0 + q.r * 2.0;
                if q.y < cy {
                    q.y = cy;
                    q.vy = q.vy.abs() * 0.4 + 1.0;
                }
            }
        }
    }
    parts.retain(|q| q.life > 0.0 && q.y > -20.0 && q.y < h + 10.0);
    if parts.len() > 300 {
        let k = parts.len() - 300;
        parts.drain(..k);
    }
    l.parts = parts;
    for (x, s) in new_rings {
        if l.rnd() < 0.55 {
            let y = l.crest_at(x);
            l.ring(x, y, s, 0.0);
        }
    }
    for r in l.rings.iter_mut() {
        if r.delay > 0.0 {
            r.delay -= dt;
            continue;
        }
        r.r += r.v * dt;
        r.v *= (-0.9 * dt).exp();
        r.a -= (0.3 + 0.25 * r.fade) * dt;
        r.x += flow_spd * 0.1 * dt;
    }
    l.rings.retain(|r| r.a > 0.0);
    if l.rings.len() > 50 {
        let k = l.rings.len() - 50;
        l.rings.drain(..k);
    }
}

// ---- Drawing helpers ------------------------------------------------------------------------------------------

/// A rounded rectangle's outline (convex), as points.
fn round_pts(r: Rect, rad: f32) -> Vec<Pos2> {
    let rad = rad.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
    let mut pts = Vec::new();
    let corners = [
        (pos2(r.max.x - rad, r.min.y + rad), -PI / 2.0),
        (pos2(r.max.x - rad, r.max.y - rad), 0.0),
        (pos2(r.min.x + rad, r.max.y - rad), PI / 2.0),
        (pos2(r.min.x + rad, r.min.y + rad), PI),
    ];
    for (c, a0) in corners {
        for i in 0..=6 {
            let a = a0 + (PI / 2.0) * i as f32 / 6.0;
            pts.push(pos2(c.x + rad * a.cos(), c.y + rad * a.sin()));
        }
    }
    pts
}

/// A rounded rectangle filled with a vertical gradient (stops: position 0..1 down, colour).
fn vgrad(p: &egui::Painter, r: Rect, rad: f32, stops: &[(f32, Color32)]) {
    let at = |y: f32| -> Color32 {
        let f = ((y - r.min.y) / r.height().max(1.0)).clamp(0.0, 1.0);
        let mut c = stops[0].1;
        for w in stops.windows(2) {
            if f >= w[0].0 && f <= w[1].0 {
                let k = (f - w[0].0) / (w[1].0 - w[0].0).max(1e-4);
                c = lerp_col(w[0].1, w[1].1, k);
                break;
            }
            if f > w[1].0 {
                c = w[1].1;
            }
        }
        c
    };
    let pts = round_pts(r, rad);
    let mut m = Mesh::default();
    let c = r.center();
    m.colored_vertex(c, at(c.y));
    for q in &pts {
        m.colored_vertex(*q, at(q.y));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(Shape::mesh(m));
}

fn lerp_col(a: Color32, b: Color32, k: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

/// A horizontal gradient bar (rounded), stops left to right.
fn hgrad(p: &egui::Painter, r: Rect, stops: &[(f32, Color32)]) {
    let mut m = Mesh::default();
    for (i, (f, c)) in stops.iter().enumerate() {
        let x = r.min.x + r.width() * f;
        m.colored_vertex(pos2(x, r.min.y), *c);
        m.colored_vertex(pos2(x, r.max.y), *c);
        if i > 0 {
            let b = (i as u32) * 2;
            m.add_triangle(b - 2, b - 1, b);
            m.add_triangle(b - 1, b + 1, b);
        }
    }
    p.add(Shape::mesh(m));
}

/// A line fading in and out at its ends (the canvas's dividers).
fn fade_line(p: &egui::Painter, x0: f32, x1: f32, y: f32, c: Color32) {
    let r = Rect::from_min_max(pos2(x0, y - 0.5), pos2(x1, y + 0.5));
    hgrad(p, r, &[(0.0, Color32::TRANSPARENT), (0.08, c), (0.92, c), (1.0, Color32::TRANSPARENT)]);
}

fn bez(p: &egui::Painter, pts: [Pos2; 4], s: Stroke) {
    p.add(CubicBezierShape::from_points_stroke(pts, false, Color32::TRANSPARENT, s));
}

/// A soft glow: a few widening, fading strokes round a rounded rectangle.
fn glow_rect(p: &egui::Painter, r: Rect, rad: f32, c: Color32, width: f32) {
    for i in 1..=4 {
        let k = i as f32 / 4.0;
        p.rect_stroke(
            r.expand(width * k),
            CornerRadius::same((rad + width * k) as u8),
            Stroke::new(width / 2.0, c.gamma_multiply(0.35 * (1.0 - k) + 0.05)),
            egui::StrokeKind::Middle,
        );
    }
}

// ---- The window -----------------------------------------------------------------------------------------------

impl super::Modern {
    /// The Living water bar game: header, the water strip with the swimming catch, the catch meter and the keys.
    pub(super) fn tl_living_bar(&self, ctx: &Context, w: &World, gp: &egui::Painter, screen: Rect, g: &Round) {
        use crate::inventory::ItemInfo;
        let place = w.names.as_deref().and_then(|n| {
            use crate::dat::names::NameSource;
            n.place(w.pos_zone as u32)
        });
        let since = w.clock.map_or(0.0, |(_, at)| at.elapsed().as_secs_f32());
        let minute = w.clock.map_or(12.0 * 60.0, |(t, _)| crate::dat::weather::vana_minute(t, since));
        let name = if g.bite.monster() {
            "Monster!".to_string()
        } else {
            w.item_info
                .as_ref()
                .and_then(|i| i.name(g.bite.item))
                .unwrap_or_else(|| if g.practice { "Practice".to_string() } else { "Fish on the line".to_string() })
        };
        let inp = BarIn {
            name,
            place,
            hour: (minute / 60.0) as u32 % 24,
            weather: super::super::event::weather(w),
            icon: w.item_info.as_ref().and_then(|i| i.icon(g.bite.item)),
            header: w.item_info.as_ref().and_then(|i| {
                (g.bite.item != 0 && g.bite.item != 0xffff).then(|| self.item_icon(ctx, i, g.bite.item)).flatten()
            }),
        };
        self.tl_living_core(ctx, gp, screen, g, &inp);
    }

    /// The window from what it needs of the world (modern-shot draws it with a sample).
    pub(super) fn tl_living_core(&self, ctx: &Context, gp: &egui::Painter, screen: Rect, g: &Round, inp: &BarIn) {
        let pw = 760.0_f32.min(screen.width() - 40.0);
        let pad = 18.0;
        let head_h = 48.0;
        let strip_w = pw - pad * 2.0;
        let water_w = strip_w - CAP * 2.0;
        let ph = 16.0 + head_h + 19.0 + TRACK_H + 14.0 + 13.0 + 12.0 + 1.0 + 12.0 + 22.0 + 12.0;
        let panel = Rect::from_center_size(screen.center() + vec2(0.0, 30.0), vec2(pw, ph));

        // The fight's motion and the catch's sprite.
        let elder = elder_of(g.bite.item).filter(|_| !g.bite.monster());
        let landed = g.done == Some(Done::Win);
        let fish = fish_of(g.bite.item).filter(|_| !g.bite.monster());
        let spr = fish.and_then(|f| sprite(ctx, inp.icon.as_deref(), f));
        let zone_name = inp.place.clone();
        let kind = zone_name.as_deref().map_or(Kind::Lake, kind_of);
        let hour = inp.hour;
        let wx = inp.weather;
        let fr = Frame {
            g,
            kind,
            night: !(6..20).contains(&hour),
            dusk: matches!(hour, 17..=19 | 6),
            rain: matches!(wx, 6 | 7 | 14 | 15),
            elder: elder.is_some(),
        };
        let bx = fish_box(fish, spr.map(|s| s.1));
        let (lv, req) = LIVE.with(|c| {
            let mut c = c.borrow_mut();
            let fresh = c.as_ref().is_none_or(|l| l.item != g.bite.item || g.t + 0.05 < l.last_t);
            if fresh {
                *c = Some(Live::new(g.bite.item, (g.bite.special as u64) << 16 | g.bite.item as u64 | 1));
            }
            let l = c.as_mut().unwrap();
            l.w = water_w;
            l.h = TRACK_H;
            let dt = (g.t - l.last_t).clamp(0.0, 0.05);
            let dt = if dt == 0.0 { ctx.input(|i| i.stable_dt).min(0.05) } else { dt };
            l.last_t = g.t;
            step(l, &fr, dt, bx);
            let req = water_request(l, &fr, water_w, ctx.pixels_per_point(), g.bite.special);
            (snapshot(l, &fr), req)
        });
        let tex = fishwater::request(req);

        // The window: a deep aqua glass panel with a double border, corner filigree and the water-drop crest.
        gp.add(
            egui::epaint::Shadow {
                offset: [0, 14],
                blur: 30,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 10, 16, 120),
            }
            .as_shape(panel, 12.0),
        );
        glow_rect(gp, panel, 12.0, rgba(110, 220, 236, 0.5), 10.0);
        vgrad(
            gp,
            panel,
            12.0,
            &[(0.0, rgba(40, 88, 104, 0.95)), (0.45, rgba(28, 66, 82, 0.95)), (1.0, rgba(24, 58, 73, 0.96))],
        );
        gp.rect_stroke(
            panel,
            CornerRadius::same(12),
            Stroke::new(1.5, rgba(150, 224, 234, 0.85)),
            egui::StrokeKind::Inside,
        );
        gp.rect_stroke(
            panel.shrink(5.0),
            CornerRadius::same(8),
            Stroke::new(1.0, rgba(150, 224, 234, 0.28)),
            egui::StrokeKind::Inside,
        );
        for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let o = pos2(
                if sx > 0.0 { panel.min.x + 2.0 } else { panel.max.x - 2.0 },
                if sy > 0.0 { panel.min.y + 2.0 } else { panel.max.y - 2.0 },
            );
            corner(gp, o, sx * 0.78, sy * 0.78);
        }
        crest(gp, pos2(panel.center().x, panel.min.y), lv.tt);

        // Header: the catch's icon slot, its name, how it swims and where; the difficulty pill and the time left.
        let top = panel.min.y + 16.0;
        let slot = Rect::from_min_size(pos2(panel.min.x + pad + 2.0, top), vec2(head_h, head_h));
        vgrad(gp, slot, 6.0, &[(0.0, rgba(36, 67, 79, 1.0)), (1.0, rgba(20, 42, 51, 1.0))]);
        gp.rect_stroke(
            slot,
            CornerRadius::same(6),
            Stroke::new(1.5, rgba(134, 188, 203, 1.0)),
            egui::StrokeKind::Inside,
        );
        gp.rect_stroke(
            slot.shrink(1.5),
            CornerRadius::same(5),
            Stroke::new(2.0, rgba(10, 24, 30, 0.7)),
            egui::StrokeKind::Inside,
        );
        if g.bite.monster() {
            super::tlfish::alert_at(gp, slot.center(), 11.0, g.t);
        } else if let Some(t) = elder.and_then(|n| elder_icon(ctx, n)) {
            // an Elder: its icon darkened under a violet light until it is landed
            let r = Rect::from_center_size(slot.center(), vec2(34.0, 34.0));
            if !landed {
                glow_rect(gp, r.shrink(6.0), 8.0, rgba(176, 146, 255, 0.55 + 0.12 * (g.t * 1.1).sin()), 8.0);
            }
            let tint = if landed { Color32::WHITE } else { Color32::from_rgb(58, 50, 72) };
            gp.image(t, r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
        } else if let Some(t) = inp.header {
            gp.image(
                t,
                Rect::from_center_size(slot.center(), vec2(34.0, 34.0)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            super::tlbar::hourglass(gp, self, Rect::from_center_size(slot.center(), vec2(30.0, 30.0)), 0.6, 1.0, g.t);
        }
        // An Elder is named only once it is landed.
        let name = match elder {
            Some(n) if landed => ELDER_NAMES[n].to_string(),
            Some(_) => "???".to_string(),
            None if g.practice && g.bite.item == 4401 => "Moat Carp · Practice".to_string(),
            None => inp.name.clone(),
        };
        let nx = slot.max.x + 14.0;
        let name_font = FontId::new(26.0, super::menu_family());
        gp.text(pos2(nx + 1.0, top + 2.0), Align2::LEFT_TOP, &name, name_font.clone(), rgba(0, 0, 0, 0.45));
        gp.text(
            pos2(nx, top + 1.0),
            Align2::LEFT_TOP,
            &name,
            name_font,
            if g.bite.monster() { rgba(236, 96, 96, 1.0) } else { rgba(244, 248, 249, 1.0) },
        );
        let mut sub = if g.bite.monster() {
            "Something big is fighting back".to_string()
        } else if elder.is_some() {
            "Something ancient stirs".to_string()
        } else {
            super::tlfish::swimmer_label(g.bite.behaviour).to_string()
        };
        if g.bite.legendary() {
            sub.push_str("  \u{b7}  Legendary");
        }
        let place = zone_name.unwrap_or_default();
        let sg =
            gp.text(pos2(nx, top + 31.0), Align2::LEFT_TOP, &sub, FontId::proportional(14.0), rgba(191, 211, 217, 1.0));
        if !place.is_empty() {
            gp.text(
                pos2(sg.max.x + 6.0, top + 31.0),
                Align2::LEFT_TOP,
                format!("\u{b7} {place}"),
                FontId::proportional(14.0),
                rgba(134, 169, 178, 1.0),
            );
        }
        let timer = gp.text(
            pos2(panel.max.x - pad - 4.0, top + head_h / 2.0),
            Align2::RIGHT_CENTER,
            super::tlfish::mmss_pub((g.time_limit() - g.t).max(0.0)),
            FontId::proportional(18.0),
            rgba(240, 245, 246, 1.0),
        );
        let (label, dc) = if elder.is_some() {
            ("Elder", rgba(240, 212, 150, 1.0))
        } else {
            super::tlfish::difficulty_pub(g.bite.difficulty)
        };
        let dg = gp.layout_no_wrap(label.to_string(), FontId::proportional(15.0), dc);
        let pill = Rect::from_min_max(
            pos2(timer.min.x - 18.0 - dg.size().x - 32.0, top + head_h / 2.0 - 15.0),
            pos2(timer.min.x - 18.0, top + head_h / 2.0 + 15.0),
        );
        glow_rect(gp, pill, 15.0, dc.gamma_multiply(0.6), 6.0);
        vgrad(gp, pill, 15.0, &[(0.0, rgba(240, 205, 135, 0.24)), (1.0, rgba(140, 104, 48, 0.3))]);
        gp.rect_stroke(pill, CornerRadius::same(15), Stroke::new(1.5, dc), egui::StrokeKind::Inside);
        gp.galley(pill.center() - dg.size() / 2.0, dg, dc);
        let div1 = top + head_h + 9.0;
        fade_line(gp, panel.min.x + pad, panel.max.x - pad, div1, rgba(140, 212, 224, 0.42));

        // The water strip: the shader's water, then everything over it.
        let strip = Rect::from_min_size(pos2(panel.min.x + pad, div1 + 10.0), vec2(strip_w, TRACK_H));
        let track = Rect::from_min_size(pos2(strip.min.x + CAP, strip.min.y), vec2(water_w, TRACK_H));
        caps(gp, strip, lv.tt);
        match tex {
            Some(t) => {
                gp.image(t, track, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            None => vgrad(gp, track, 7.0, &[(0.0, col(lv.top, 1.0)), (1.0, col(lv.deep, 1.0))]),
        }
        LIVE.with(|c| {
            if let Some(l) = c.borrow().as_ref() {
                draw_over(gp, l, &fr, track, g, fish, spr);
            }
        });
        // an Elder's channel is edged in gold
        let edge = if elder.is_some() { rgba(232, 196, 110, 0.85) } else { rgba(150, 222, 234, 0.8) };
        gp.rect_stroke(track, CornerRadius::same(7), Stroke::new(1.4, edge), egui::StrokeKind::Inside);

        // The catch meter: "Catch", a gold bar with quarter ticks, the percentage.
        let my = strip.max.y + 14.0;
        let bh = 13.0;
        gp.text(
            pos2(strip.min.x + 2.0, my + bh / 2.0),
            Align2::LEFT_CENTER,
            "Catch",
            FontId::proportional(15.0),
            rgba(201, 219, 224, 1.0),
        );
        let mr = Rect::from_min_max(pos2(strip.min.x + 62.0, my), pos2(strip.max.x - 56.0, my + bh));
        gp.rect_filled(mr, CornerRadius::same(7), rgba(8, 24, 32, 0.6));
        gp.rect_stroke(
            mr,
            CornerRadius::same(7),
            Stroke::new(1.0, rgba(150, 212, 224, 0.45)),
            egui::StrokeKind::Inside,
        );
        let pv = lv.prog.clamp(0.0, 1.0);
        let fw = (mr.width() - 4.0) * pv;
        if fw > 2.0 {
            let fill = Rect::from_min_size(mr.min + vec2(2.0, 2.0), vec2(fw, bh - 4.0));
            gp.add(
                egui::epaint::Shadow { offset: [0, 0], blur: 8, spread: 0, color: rgba(250, 214, 130, 0.45) }
                    .as_shape(fill, 4.5),
            );
            let full = Rect::from_min_size(mr.min + vec2(2.0, 2.0), vec2(mr.width() - 4.0, bh - 4.0));
            let painter = gp.with_clip_rect(fill.intersect(gp.clip_rect()));
            hgrad(
                &painter,
                full,
                &[(0.0, rgba(185, 132, 79, 1.0)), (0.55, rgba(225, 180, 102, 1.0)), (1.0, rgba(255, 234, 166, 1.0))],
            );
            painter.rect_filled(
                Rect::from_min_max(fill.min, pos2(fill.max.x, fill.center().y)),
                CornerRadius::same(4),
                rgba(255, 255, 240, 0.25),
            );
            for k in [0.25, 0.5, 0.75] {
                let x = full.min.x + full.width() * k;
                if x < fill.max.x {
                    gp.rect_filled(
                        Rect::from_min_max(pos2(x - 0.75, fill.min.y), pos2(x + 0.75, fill.max.y)),
                        CornerRadius::ZERO,
                        rgba(30, 26, 18, 0.75),
                    );
                }
            }
        }
        gp.text(
            pos2(strip.max.x - 2.0, my + bh / 2.0),
            Align2::RIGHT_CENTER,
            format!("{}%", (pv * 100.0).round() as i32),
            FontId::proportional(17.0),
            rgba(234, 208, 140, 1.0),
        );

        // Footer: the keys, and the round's status at the right.
        let div2 = my + bh + 12.0;
        fade_line(gp, panel.min.x + pad, panel.max.x - pad, div2, rgba(140, 212, 224, 0.42));
        let ky = div2 + 11.0;
        let mut x = aqua_key(gp, pos2(panel.min.x + pad + 2.0, ky), "LEFT / RIGHT");
        x = gp
            .text(
                pos2(x + 8.0, ky + 11.0),
                Align2::LEFT_CENTER,
                "Steer",
                FontId::proportional(15.0),
                rgba(201, 216, 220, 1.0),
            )
            .max
            .x;
        x = aqua_key(gp, pos2(x + 18.0, ky), "ESC");
        gp.text(
            pos2(x + 8.0, ky + 11.0),
            Align2::LEFT_CENTER,
            "Give up",
            FontId::proportional(15.0),
            rgba(201, 216, 220, 1.0),
        );
        let status = match g.done {
            // owner 2026-12-14: the fight's own line is in the water; here just this
            Some(Done::Win) => Some(("Well done!", rgba(240, 214, 150, 1.0))),
            Some(Done::Lose) => Some(("It got away...", rgba(210, 220, 232, 1.0))),
            Some(Done::GiveUp) => Some(("You let it go.", rgba(210, 220, 232, 1.0))),
            None if g.perfect && g.t > 0.5 => Some(("Perfect so far", rgba(130, 214, 160, 1.0))),
            None => None,
        };
        if let Some((s, c)) = status {
            gp.text(pos2(panel.max.x - pad - 2.0, ky + 11.0), Align2::RIGHT_CENTER, s, FontId::proportional(15.0), c);
        }
        ctx.request_repaint();
    }
}

/// What the window needs of the world: the catch's name, where you are, the hour, the weather, the catch's icon
/// pixels (32 x 32 RGBA) and its header texture.
pub(super) struct BarIn {
    pub name: String,
    pub place: Option<String>,
    pub hour: u32,
    pub weather: u16,
    pub icon: Option<Vec<u8>>,
    pub header: Option<egui::TextureId>,
}

/// What the window reads back from the motion this frame.
struct Snap {
    tt: f32,
    prog: f32,
    top: [f32; 3],
    deep: [f32; 3],
}

fn snapshot(l: &Live, fr: &Frame) -> Snap {
    let (top, deep, _, _) = palette(l, fr);
    Snap { tt: l.tt, prog: l.prog_s.unwrap_or(0.0), top, deep }
}

/// The palette for the time, the weather and the fight, and this frame's request to the water shader.
fn palette(l: &Live, fr: &Frame) -> ([f32; 3], [f32; 3], [f32; 3], [f32; 3]) {
    let lk = look(fr.kind);
    let (mut top, mut deep, mut light, mut foam) = (lk.top, lk.deep, lk.light, lk.foam);
    let c = |r: u8, g: u8, b: u8| [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0];
    if fr.dusk {
        top = mix3(top, c(224, 138, 82), 0.38);
        light = mix3(light, c(255, 206, 150), 0.4);
        deep = mix3(deep, c(40, 20, 40), 0.3);
    } else if fr.night {
        top = mix3(top, c(20, 32, 70), 0.62);
        deep = mix3(deep, c(2, 4, 14), 0.5);
        light = mix3(light, c(170, 200, 255), 0.35);
        foam = mix3(foam, c(190, 210, 255), 0.4);
    }
    if fr.rain {
        top = mix3(top, c(110, 120, 130), 0.25);
    }
    if fr.elder {
        deep = mix3(deep, c(10, 6, 24), 0.45);
    }
    let lift = l.lift.unwrap_or(0.0);
    if lift > 0.0 {
        top = mix3(top, [1.0; 3], lift * 0.5);
    } else {
        top = mix3(top, [0.0; 3], -lift);
        deep = mix3(deep, [0.0; 3], -lift);
    }
    (top, deep, light, foam)
}

fn water_request(l: &Live, fr: &Frame, w: f32, ppp: f32, seed: u32) -> Water {
    let lk = look(fr.kind);
    let (top, deep, light, foam) = palette(l, fr);
    Water {
        w,
        h: l.h,
        ppp,
        t: l.tt,
        turb: l.turb_s.unwrap_or(0.3),
        flow: lk.flow,
        swell: lk.swell,
        silt: lk.silt,
        glow: lk.glow,
        surf: l.surf_y(),
        seed: (seed % 97) as f32 + 1.0,
        p: l.p,
        wa: l.wa,
        wb: l.wb,
        spd: (l.fv.abs() * 2.2).min(1.0),
        fish: [l.fish * w, l.fy_px, if l.face >= 0.0 { 1.0 } else { -1.0 }, l.shown],
        top,
        deep,
        light,
        foam,
        splash: l.splash.map_or([0.0; 4], |s| [s[0], s[1], s[2], if s[2] < 4.0 { s[3] } else { 0.0 }]),
        trail: l.trail.iter().map(|q| [q.x, q.y, q.age, q.s]).collect(),
        radius: 7.0,
    }
}

/// Everything over the water: particles, rings, rain, the catch zone, the centre line, the fish, the spray, the
/// near-catch shimmer, the slipping edge and the channel's rails.
fn draw_over(
    gp: &egui::Painter,
    l: &Live,
    fr: &Frame,
    track: Rect,
    g: &Round,
    fish: Option<&Fish>,
    spr: Option<(egui::TextureId, [f32; 2])>,
) {
    let p = gp.with_clip_rect(track.intersect(gp.clip_rect()));
    let o = track.min.to_vec2();
    let at = |x: f32, y: f32| pos2(x, y) + o;
    let (_, _, light, foam) = palette(l, fr);
    let t = l.tt;
    // under the water
    for q in &l.parts {
        if matches!(q.k, PK::Drop | PK::Mist) || q.delay > 0.0 {
            continue;
        }
        let a = q.life.min(1.0);
        match q.k {
            PK::Bub => {
                let wob = (t * q.wf * 1.7 + q.sd).sin() * 0.14;
                p.add(Shape::ellipse_stroke(
                    at(q.x, q.y),
                    vec2(q.r * (1.0 + wob), q.r * (1.0 - wob)),
                    Stroke::new(0.9, col(foam, 0.4 * a)),
                ));
                if q.r > 1.1 {
                    p.circle_filled(at(q.x - q.r * 0.35, q.y - q.r * 0.35), q.r * 0.28, col(foam, 0.55 * a));
                }
            }
            PK::Silt => {
                p.circle_filled(at(q.x, q.y), q.r, rgba(150, 140, 90, 0.35 * a));
            }
            _ => {
                let c = if q.k == PK::Mote { [232.0 / 255.0, 196.0 / 255.0, 110.0 / 255.0] } else { light };
                let k = 0.7 * a * (0.75 + 0.25 * (t * 1.2 + q.x).sin());
                p.circle_filled(at(q.x, q.y), q.r * 2.6, col(c, k * 0.18));
                p.circle_filled(at(q.x, q.y), q.r, col(c, k));
            }
        }
    }
    // moonlight under the surface at night
    if fr.night && !fr.dusk {
        let mx = l.w * 0.78 + (t * 0.3).sin() * 6.0;
        let my = l.surf_y() + 10.0;
        for i in 0..6 {
            let k = 1.0 - i as f32 / 6.0;
            p.add(Shape::ellipse_filled(
                at(mx, my),
                vec2(90.0 * (1.0 - k * 0.8), 50.0 * (1.0 - k * 0.8)),
                rgba(200, 216, 255, 0.05 * k),
            ));
        }
    }
    // rings that open unevenly and break up as they fade
    for r in &l.rings {
        if r.delay > 0.0 {
            continue;
        }
        let n = 28;
        let width = (1.5 - r.r * 0.012).max(0.5);
        for i in 0..n {
            let a0 = i as f32 / n as f32 * TAU;
            let a1 = (i + 1) as f32 / n as f32 * TAU;
            let seg =
                r.a * (0.5 + 0.5 * (a0 * 2.0 + r.sd + r.r * 0.04).sin()) * (0.7 + 0.3 * (a0 * 5.0 - r.sd * 1.7).sin());
            if seg < 0.03 {
                continue;
            }
            let rad = |ang: f32| r.r * (1.0 + 0.06 * (ang * 3.0 + r.sd).sin() + 0.04 * (ang * 5.0 - r.sd * 1.3).sin());
            let pa = at(r.x + a0.cos() * rad(a0), r.y + a0.sin() * rad(a0) * 0.28);
            let pb = at(r.x + a1.cos() * rad(a1), r.y + a1.sin() * rad(a1) * 0.28);
            p.line_segment([pa, pb], Stroke::new(width, col(foam, seg)));
        }
    }
    for d in &l.rain {
        p.line_segment([at(d.x, d.y), at(d.x + d.l * 0.12, d.y - d.l)], Stroke::new(1.0, rgba(220, 230, 240, d.a)));
    }
    // the catch zone: frosted glass with a glowing edge, brighter while the fish is in it
    let zw = g.bite.bar * l.w;
    let zx = g.bar_x * l.w - zw / 2.0;
    let zg = l.zone_glow_now(g);
    let zr = Rect::from_min_size(at(zx, 5.0), vec2(zw, l.h - 10.0));
    vgrad(
        &p,
        zr,
        7.0,
        &[
            (0.0, rgba(196, 244, 250, 0.26 + 0.1 * zg)),
            (0.5, rgba(160, 226, 238, 0.17 + 0.08 * zg)),
            (1.0, rgba(140, 214, 230, 0.22 + 0.08 * zg)),
        ],
    );
    for i in 1..=3 {
        let k = i as f32;
        p.rect_stroke(
            zr.shrink(k * 1.6),
            CornerRadius::same(6),
            Stroke::new(1.6, rgba(170, 250, 255, (0.16 + 0.1 * zg) / k)),
            egui::StrokeKind::Inside,
        );
    }
    glow_rect(&p, zr, 7.0, rgba(110, 236, 255, 0.7 + 0.3 * zg), 6.0 + 6.0 * zg);
    p.rect_stroke(
        zr,
        CornerRadius::same(7),
        Stroke::new(2.0 + 0.4 * zg, rgba(222, 255, 255, 0.8 + 0.2 * zg)),
        egui::StrokeKind::Inside,
    );
    p.rect_stroke(
        zr.shrink(2.5),
        CornerRadius::same(5),
        Stroke::new(1.0, rgba(255, 255, 255, 0.35)),
        egui::StrokeKind::Inside,
    );
    // the centre line
    let cx = l.w / 2.0;
    p.rect_filled(
        Rect::from_min_max(at(cx - 3.0, 0.0), at(cx + 3.0, l.h)),
        CornerRadius::ZERO,
        rgba(190, 250, 255, 0.12),
    );
    p.rect_filled(
        Rect::from_min_max(at(cx - 1.0, 0.0), at(cx + 1.0, l.h)),
        CornerRadius::ZERO,
        rgba(240, 252, 255, 0.92),
    );
    // the fish (the shader draws its wake)
    if l.state != State::Lost || l.shown > 0.05 {
        let fx = l.fish * l.w;
        let fy = l.fy_px;
        let a = l.shown;
        if fr.elder {
            // an Elder: smoke curling slowly round it and a violet light about it
            let len = fish.map_or(40.0, |f| f.len / 2.0);
            for i in 0..5 {
                let fi = i as f32;
                let ang = t * 0.35 + fi * 1.26;
                p.add(Shape::ellipse_filled(
                    at(fx + ang.cos() * 8.0, fy + ang.sin() * 4.0),
                    vec2(len * (1.1 + fi * 0.1), 16.0 + fi * 2.5),
                    rgba(40, 24, 70, (0.16 - fi * 0.02) * a),
                ));
            }
            let pulse = 0.7 + 0.15 * (t * 1.1).sin();
            for (k, s) in [(1.0, 1.0), (0.6, 0.8), (0.35, 0.62)] {
                p.add(Shape::ellipse_filled(
                    at(fx, fy),
                    vec2(len * s + 6.0, 22.0 * s + 4.0),
                    rgba(176, 146, 255, 0.07 * k * pulse * a),
                ));
            }
        } else {
            p.add(Shape::ellipse_filled(at(fx, fy), vec2(39.0, 26.0), rgba(255, 255, 240, 0.06 * a)));
            p.add(Shape::ellipse_filled(at(fx, fy), vec2(24.0, 16.0), rgba(255, 255, 240, 0.06 * a)));
        }
        let tilt =
            (l.fyv / ((l.fv * l.w).abs() + 50.0)).clamp(-0.4, 0.4) * if l.face >= 0.0 { 1.0 } else { -1.0 } * 0.8;
        if g.bite.monster() {
            super::tlfish::alert_at(&p, at(fx, fy), 14.0, g.t);
        } else if let (Some(f), Some((tex, sz))) = (fish, spr) {
            let mut mesh = Mesh::with_texture(tex);
            let mut under = Vec::new();
            swim_mesh(l, f, sz, &mut mesh, &mut under, a);
            let (s, c) = tilt.sin_cos();
            let place = |q: Pos2| at(fx + q.x * c - q.y * s, fy + q.x * s + q.y * c);
            for sh in under {
                p.add(Shape::ellipse_filled(place(sh.0), sh.1, rgba(4, 18, 26, 0.16 * a)));
            }
            // an Elder swims darkened over its own shape (its outline and motion still show), until it is landed
            let shroud = fr.elder && g.done != Some(Done::Win);
            for v in mesh.vertices.iter_mut() {
                v.pos = place(v.pos);
                if shroud {
                    v.color = v.color * Color32::from_rgb(62, 52, 84);
                }
            }
            p.add(Shape::mesh(mesh));
        } else {
            // no table entry or icon yet: the plain icon, rocking with its tail beats
            p.circle_filled(at(fx, fy), 18.0, rgba(61, 95, 148, 0.35 * a));
        }
        if g.bite.legendary() {
            p.circle_stroke(at(fx, fy), 26.0, Stroke::new(1.5, rgba(240, 196, 110, a)));
        }
    }
    // spray and mist above the water
    for q in &l.parts {
        if !matches!(q.k, PK::Drop | PK::Mist) || q.delay > 0.0 {
            continue;
        }
        if q.k == PK::Mist {
            p.circle_filled(at(q.x, q.y), q.r * (1.6 - q.life * 0.5), col(foam, 0.12 * (q.life * 2.0).min(1.0)));
            continue;
        }
        let v = (q.vx * q.vx + q.vy * q.vy).sqrt();
        let ang = q.vy.atan2(q.vx);
        let len = q.r + (v * 0.016).min(9.0);
        let (s, c) = ang.sin_cos();
        let pts: Vec<Pos2> = (0..10)
            .map(|i| {
                let th = i as f32 / 10.0 * TAU;
                let (ex, ey) = (th.cos() * len, th.sin() * q.r * 0.8);
                at(q.x + ex * c - ey * s, q.y + ex * s + ey * c)
            })
            .collect();
        p.add(Shape::convex_polygon(pts, col(foam, q.life.min(1.0) * 0.85), Stroke::NONE));
        if q.r > 1.5 {
            p.circle_filled(at(q.x - q.r * 0.3, q.y - q.r * 0.3), q.r * 0.3, rgba(255, 255, 255, 0.9));
        }
    }
    // almost there: gold glints along the surface
    if l.state == State::Fight && g.meter > 0.85 {
        let a = (g.meter - 0.85) / 0.15;
        for i in 0..14 {
            let fi = i as f32;
            let x =
                ((fi * 71.3 + t * (34.0 + (i % 5) as f32 * 4.0) + 25.0 * (fi * 1.7 + t * 0.3).sin()) % l.w + l.w) % l.w;
            let s2 = 1.2 + 0.9 * (0.5 + 0.5 * (fi * 2.3 + t * 0.8).sin());
            let k = 0.55 * a * (0.6 + 0.4 * (t * (1.3 + (i % 3) as f32 * 0.4) + fi).sin());
            p.circle_filled(at(x, l.crest_at(x) - 1.0), s2, rgba(250, 224, 160, k));
        }
    }
    // the edges: a soft vignette, and a cold red one while the fish slips
    vignette(&p, track, if fr.elder { rgba(20, 6, 40, 0.5) } else { rgba(0, 0, 0, 0.12) });
    if l.slip > 0.01 {
        vignette(&p, track, rgba(120, 20, 30, l.slip * (0.24 + 0.05 * (t * 2.5).sin())));
    }
    // the glass channel's rails
    p.rect_filled(Rect::from_min_max(at(0.0, 3.0), at(l.w, 4.3)), CornerRadius::ZERO, rgba(176, 236, 244, 0.55));
    p.rect_filled(
        Rect::from_min_max(at(0.0, l.h - 4.3), at(l.w, l.h - 3.0)),
        CornerRadius::ZERO,
        rgba(176, 236, 244, 0.55),
    );
    p.rect_filled(Rect::from_min_max(at(0.0, 4.3), at(l.w, 5.3)), CornerRadius::ZERO, rgba(8, 24, 32, 0.35));
    p.rect_filled(
        Rect::from_min_max(at(0.0, l.h - 3.0), at(l.w, l.h - 2.0)),
        CornerRadius::ZERO,
        rgba(8, 24, 32, 0.35),
    );
    // an Elder's gilded edge
    if fr.elder {
        p.rect_stroke(
            track.shrink(1.0),
            CornerRadius::same(7),
            Stroke::new(2.0, rgba(232, 196, 110, 0.4 + 0.08 * (t * 0.6).sin())),
            egui::StrokeKind::Inside,
        );
    }
    // landed / got away
    if l.state != State::Fight {
        let a = (l.state_t * 2.0).min(1.0);
        p.rect_filled(track, CornerRadius::same(7), rgba(8, 12, 18, 0.3 * a));
        // owner 2026-12-14: the landing's line says how the fight went (Round::verdict)
        let (s, c, tier) = match g.verdict() {
            Some((s, v)) => (s, verdict_colour(v, a), Some(v)),
            None => ("It got away", rgba(210, 220, 232, a), None),
        };
        let font = FontId::new(28.0, super::menu_family());
        p.text(track.center() + vec2(1.5, 1.5), Align2::CENTER_CENTER, s, font.clone(), rgba(0, 0, 0, 0.5 * a));
        let r = p.text(track.center(), Align2::CENTER_CENTER, s, font, c);
        // Perfect and Legendary: a gold shimmer of glints rising round the words
        if tier == Some(Verdict::Gold) {
            for i in 0..18 {
                let fi = i as f32;
                let ph = (l.state_t * (0.5 + (i % 4) as f32 * 0.12) + fi * 0.37).fract();
                let x = r.min.x - 20.0 + (r.width() + 40.0) * ((fi * 0.618).fract());
                let y = r.max.y + 6.0 - ph * (r.height() + 22.0);
                let tw = (1.0 - ph) * ph * 4.0 * a;
                p.circle_filled(pos2(x, y), 1.2 + 1.3 * (fi * 2.3).sin().abs(), rgba(255, 226, 150, 0.8 * tw));
            }
        }
    }
}

/// The landing line's colour by its tier.
fn verdict_colour(v: Verdict, a: f32) -> Color32 {
    match v {
        Verdict::Gold => rgba(250, 214, 120, a),
        Verdict::Monster => rgba(240, 150, 110, a),
        Verdict::Amber => rgba(240, 186, 96, a),
        Verdict::Warm => rgba(236, 160, 110, a),
        Verdict::Aqua => rgba(150, 236, 246, a),
        Verdict::Soft => rgba(240, 214, 150, a),
    }
}

fn vignette(p: &egui::Painter, r: Rect, c: Color32) {
    let edge = 26.0_f32.min(r.height() / 2.0);
    // top, bottom, left, right: each a band fading from the edge inward
    let bands = [
        (Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + edge)), true, true),
        (Rect::from_min_max(pos2(r.min.x, r.max.y - edge), r.max), true, false),
        (Rect::from_min_max(r.min, pos2(r.min.x + edge * 2.0, r.max.y)), false, true),
        (Rect::from_min_max(pos2(r.max.x - edge * 2.0, r.min.y), r.max), false, false),
    ];
    for (a, vertical, near_first) in bands {
        let (c0, c1) = if near_first { (c, Color32::TRANSPARENT) } else { (Color32::TRANSPARENT, c) };
        let mut m = Mesh::default();
        if vertical {
            m.colored_vertex(a.left_top(), c0);
            m.colored_vertex(a.right_top(), c0);
            m.colored_vertex(a.left_bottom(), c1);
            m.colored_vertex(a.right_bottom(), c1);
        } else {
            m.colored_vertex(a.left_top(), c0);
            m.colored_vertex(a.right_top(), c1);
            m.colored_vertex(a.left_bottom(), c0);
            m.colored_vertex(a.right_bottom(), c1);
        }
        m.add_triangle(0, 1, 2);
        m.add_triangle(1, 3, 2);
        p.add(Shape::mesh(m));
    }
}

impl Live {
    fn zone_glow_now(&self, _g: &Round) -> f32 {
        self.zone_glow
    }
}

/// The claws' opening and closing (most at the tips), uneven, with a quick snap shut now and then.
fn claw_open(t: f32, k: f32) -> f32 {
    let slow = 0.5 + 0.5 * (t * (1.15 + 0.3 * k) + k * 2.1).sin();
    let wob = 0.15 * (t * (3.1 - 0.5 * k) + 1.3 + k * 0.7).sin();
    let snap_ph = (t * (0.21 + 0.06 * k) + k * 0.41).rem_euclid(1.0);
    let snap = if snap_ph < 0.05 { (snap_ph / 0.05 * PI).sin() } else { 0.0 };
    (slow * (1.0 - snap) + wob - 0.15 * snap).max(-0.25)
}

/// The catch as a mesh of slices along a bending spine, centred on (0, 0) before the tilt; `shadows`: the soft
/// shadow ellipses under it. The canvas's iconSwim.
fn swim_mesh(l: &Live, f: &Fish, sz: [f32; 2], m: &mut Mesh, shadows: &mut Vec<(Pos2, egui::Vec2)>, alpha: f32) {
    let now = l.tt;
    let k = (f.len / sz[0]).min(MAXH / sz[1]);
    let (ln, hd) = (sz[0] * k, sz[1] * k);
    let white = Color32::from_white_alpha((alpha * 255.0) as u8);
    let quad = |m: &mut Mesh, p: [Pos2; 4], uv: Rect| {
        let b = m.vertices.len() as u32;
        let uvs = [uv.left_top(), uv.right_top(), uv.right_bottom(), uv.left_bottom()];
        for i in 0..4 {
            m.vertices.push(Vertex { pos: p[i], uv: uvs[i], color: white });
        }
        m.add_triangle(b, b + 1, b + 2);
        m.add_triangle(b, b + 2, b + 3);
    };
    if f.style == Style::Drift {
        let ff = l.face_at(now);
        let fs = ff.signum() * ff.abs().max(0.14);
        let bob = (now * 1.15 + f.id as f32).sin() * 1.6;
        let rock = (now * 0.8 + f.id as f32 * 0.37).sin() * 0.09;
        let pulse = 1.0 + 0.035 * (now * 1.7 + f.id as f32).sin();
        let (sx, sy) = (fs * pulse, 1.0 / pulse * (2.0 - pulse));
        shadows.push((pos2(0.0, hd * 0.5 + 3.0 + bob), vec2(ln * 0.38, (hd * 0.12 + 1.5).min(5.0))));
        let (s, c) = rock.sin_cos();
        let tr = |x: f32, y: f32| {
            let (x, y) = (x * sx, y * sy);
            pos2(x * c - y * s, x * s + y * c + bob)
        };
        let (hx, hy) = (ln / 2.0, hd / 2.0);
        quad(
            m,
            [tr(-hx, -hy), tr(hx, -hy), tr(hx, hy), tr(-hx, hy)],
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        );
        return;
    }
    let whole = matches!(f.style, Style::Whole | Style::Flat);
    let crust = matches!(f.style, Style::Crust | Style::Paddle);
    let squid = f.style == Style::Squid;
    let sweep_on = f.style == Style::Tail;
    let (amp0, amp1, waves) = match f.style {
        Style::Tail => (0.006, 0.055, 0.7),
        Style::Whole if !f.image.is_empty() => (0.015, 0.085, 1.3),
        Style::Whole => (0.01, 0.06, 1.1),
        Style::Crust | Style::Paddle => (0.003, 0.016, 0.5),
        Style::Squid => (0.002, 0.05, 0.6),
        Style::Flat => (0.02, 0.03, 1.6),
        Style::Drift => (0.0, 0.0, 0.0),
    };
    let inside = l.state == State::Fight && l.zone_glow > 0.5;
    let env = (0.35 + 0.65 * l.beat + (l.fv.abs() * 2.0).min(0.6) + if inside { 0.25 } else { 0.0 }).min(1.0);
    let ph = if whole { l.eel_ph } else { l.tail_ph };
    let env_w = if whole { l.eel_env } else { env };
    let z = ph.sin() * 0.95 * (0.4 + 0.6 * env);
    let sweep = 0.4 + 0.6 * z.cos().abs();
    const N: usize = 44;
    let seg = ln / N as f32;
    let (mut xs, mut ys) = ([0f32; N + 1], [0f32; N + 1]);
    let mut cx = 0.0;
    for i in 0..=N {
        let u = i as f32 / N as f32;
        let mut ff = l.face_at(now - u * 0.26);
        ff = ff.signum() * ff.abs().max(0.14);
        let mut part = if sweep_on && u > 0.74 { sweep } else { 1.0 };
        if squid {
            let c = (0.5 + 0.5 * (ph * 0.8).sin()).powi(3);
            part = if u < 0.5 { 1.0 - 0.14 * c } else { 1.0 + 0.12 * c };
        }
        if i > 0 {
            cx -= ff * seg * part;
        }
        let amp = ln * (amp0 + amp1 * u * u) * if whole { env_w } else { 0.45 + 0.55 * env };
        let mut yy = amp * (ph - u * waves * TAU).sin() + (now * 0.9 + u * 2.0).sin() * 0.6;
        if crust {
            yy += (ph * 1.6).sin().abs() * -1.2 * (0.4 + 0.6 * env);
            if u > 0.42 {
                let r = (u - 0.42) / 0.58;
                yy +=
                    ln * (0.08 + 0.07 * env) * r * r * (0.55 + 0.45 * (ph - 0.6).sin() + 0.25 * (ph * 2.0 + 1.1).sin());
            }
            let curl = if l.flick > 0.0 { ((l.flick / 0.35).min(1.0) * PI).sin() } else { 0.0 };
            if u > 0.5 {
                let r = (u - 0.5) / 0.5;
                yy += ln * 0.2 * curl * r * r;
            }
        }
        xs[i] = cx;
        ys[i] = yy;
    }
    let mid = xs[(N as f32 * 0.45).round() as usize];
    for x in xs.iter_mut() {
        *x -= mid;
    }
    shadows.push((
        pos2((xs[0] + xs[N]) / 2.0, hd * 0.5 + 3.0),
        vec2((xs[0] - xs[N]).abs() * 0.4 + 2.0, (hd * 0.12 + 1.5).min(5.0)),
    ));
    // tail first, so the head is drawn over the body in a turn; slice i runs from u = i/N (the head side)
    for i in (0..N).rev() {
        let u0 = 1.0 - (i + 1) as f32 / N as f32;
        let u1 = 1.0 - i as f32 / N as f32;
        let (xa, xb) = (xs[i], xs[i + 1]);
        let wd = xa - xb;
        let aw = wd.abs() + 0.7;
        let sgn = if wd < 0.0 { -1.0 } else { 1.0 };
        let slope = (ys[i] - ys[i + 1]) / wd.abs().max(0.5);
        // a band of the slice: source v from v0 to v1, drawn from y0 (at xb) with height hh, raised by dy
        let band = |m: &mut Mesh, v0: f32, v1: f32, y0: f32, hh: f32| {
            let lx0 = -0.35;
            let lx1 = aw - 0.35;
            let pt = |lx: f32, ly: f32| pos2(xb + sgn * lx, ys[i + 1] - hd / 2.0 + ly + slope * lx);
            quad(
                m,
                [pt(lx0, y0), pt(lx1, y0), pt(lx1, y0 + hh), pt(lx0, y0 + hh)],
                Rect::from_min_max(pos2(u0, v0), pos2(u1, v1)),
            );
        };
        let um = (i as f32 + 0.5) / N as f32;
        if crust && um < 0.42 {
            let reach = 1.0 - um / 0.42;
            let (c1, c2, hg) = (0.4, 0.6, 0.08);
            let nod = (now * 1.3 + 0.7).sin() * 0.4 * reach;
            let up = claw_open(now, 0.0) * reach * hd * 0.2;
            let dn = claw_open(now, 1.0) * reach * hd * 0.2;
            band(m, 0.0, c1 - hg, -up + nod, hd * (c1 - hg) + 0.3);
            band(m, c1 - hg, c1, hd * (c1 - hg) - up + nod, hd * hg + up + 0.4);
            band(m, c1, c2, hd * c1 + nod, hd * (c2 - c1) + 0.4);
            band(m, c2, c2 + hg, hd * c2 + nod, hd * hg + dn + 0.4);
            band(m, c2 + hg, 1.0, hd * (c2 + hg) + dn + nod, hd * (1.0 - c2 - hg));
        } else {
            band(m, 0.0, 1.0, 0.0, hd);
        }
    }
}

/// The track's scroll caps: a curl at top and bottom, a stem, a leaf, and a small glowing diamond.
fn caps(p: &egui::Painter, strip: Rect, t: f32) {
    let h = strip.height();
    let s = Stroke::new(1.4, rgba(160, 226, 236, 0.85));
    for side in [-1.0_f32, 1.0] {
        let x0 = if side < 0.0 { strip.min.x } else { strip.max.x };
        let fx = |x: f32| x0 - side * x;
        let mid = strip.min.y + h / 2.0;
        let x = CAP - 9.0;
        for v in [-1.0_f32, 1.0] {
            let y0 = if v < 0.0 { strip.min.y + 2.0 } else { strip.max.y - 2.0 };
            let pp = |x: f32, y: f32| pos2(fx(x), y);
            p.line_segment([pp(CAP + 6.0, y0), pp(CAP - 1.0, y0)], s);
            bez(p, [pp(CAP - 1.0, y0), pp(x - 3.0, y0), pp(x - 6.0, y0 - v * 6.0), pp(x - 4.0, y0 - v * 11.0)], s);
            bez(
                p,
                [
                    pp(x - 4.0, y0 - v * 11.0),
                    pp(x - 2.0, y0 - v * 15.0),
                    pp(x + 3.0, y0 - v * 12.0),
                    pp(x + 1.0, y0 - v * 9.0),
                ],
                s,
            );
            bez(
                p,
                [pp(x + 1.0, y0 - v * 9.0), pp(x, y0 - v * 7.5), pp(x - 2.0, y0 - v * 8.5), pp(x - 1.5, y0 - v * 10.0)],
                s,
            );
            bez(
                p,
                [
                    pp(x - 4.0, y0 - v * 11.0),
                    pp(x - 5.0, y0 - v * 18.0),
                    pp(x - 1.0, y0 - v * 22.0),
                    pp(x - 1.0, mid - v * 9.0),
                ],
                s,
            );
            bez(
                p,
                [
                    pp(x - 1.0, mid - v * 9.0),
                    pp(x + 4.0, mid - v * 7.0),
                    pp(x + 6.0, mid - v * 3.0),
                    pp(x + 9.0, mid - v * 3.5),
                ],
                s,
            );
        }
        let gl = 0.7 + 0.15 * (t * 1.3 + side).sin();
        let c = pos2(fx(x - 1.5), mid);
        p.circle_filled(c, 7.0, rgba(150, 240, 255, 0.18 * gl));
        let pts = vec![pos2(fx(x - 5.0), mid), pos2(c.x, mid - 4.5), pos2(fx(x + 2.0), mid), pos2(c.x, mid + 4.5)];
        p.add(Shape::convex_polygon(pts, rgba(190, 240, 250, 1.0), Stroke::new(0.8, rgba(232, 255, 255, 0.9))));
    }
}

/// A corner's filigree (the canvas's corner svg, 46 units, scaled by `sx`/`sy`: negative mirrors).
fn corner(p: &egui::Painter, o: Pos2, sx: f32, sy: f32) {
    let q = |x: f32, y: f32| pos2(o.x + x * sx, o.y + y * sy);
    let c = rgba(159, 224, 234, 0.9);
    let line = |a: [(f32, f32); 2], w: f32| p.line_segment([q(a[0].0, a[0].1), q(a[1].0, a[1].1)], Stroke::new(w, c));
    line([(7.0, 44.0), (7.0, 17.0)], 1.2);
    line([(17.0, 7.0), (44.0, 7.0)], 1.2);
    bez(p, [q(7.0, 17.0), q(7.0, 11.5), q(11.5, 7.0), q(17.0, 7.0)], Stroke::new(1.2, c));
    bez(p, [q(7.0, 17.0), q(13.0, 17.0), q(16.0, 13.0), q(13.0, 10.0)], Stroke::new(1.3, c));
    bez(p, [q(13.0, 10.0), q(11.0, 8.0), q(8.0, 10.0), q(10.0, 12.0)], Stroke::new(1.3, c));
    bez(p, [q(17.0, 7.0), q(17.0, 13.0), q(13.0, 16.0), q(10.0, 13.0)], Stroke::new(1.3, c));
    bez(p, [q(12.0, 30.0), q(12.0, 22.0), q(16.0, 18.0), q(22.0, 16.0)], Stroke::new(1.0, c.gamma_multiply(0.7)));
    bez(p, [q(22.0, 16.0), q(28.0, 14.0), q(32.0, 12.0), q(34.0, 9.0)], Stroke::new(1.0, c.gamma_multiply(0.7)));
    p.circle_filled(q(4.0, 4.0), 1.6, rgba(201, 246, 251, 1.0));
}

/// The water-drop crest at the top centre: twin strands either side with a curl, two diamonds and a glossy drop.
fn crest(p: &egui::Painter, c: Pos2, t: f32) {
    // the canvas's 300 x 50 crest box at 0.9, its centre (150) on c.x, its top 30 units over the border
    let k = 0.95;
    let q = |x: f32, y: f32| pos2(c.x + (x - 150.0) * k, c.y - 27.0 + y * k);
    let dark = Stroke::new(4.2 * k, rgba(29, 76, 90, 1.0));
    let hi = Stroke::new(2.0 * k, rgba(184, 238, 246, 1.0));
    for m in [1.0_f32, -1.0] {
        let qq = |x: f32, y: f32| q(150.0 + (x - 150.0) * m, y);
        let s1 = [
            [qq(136.0, 36.0), qq(118.0, 40.0), qq(108.0, 24.0), qq(90.0, 25.0)],
            [qq(90.0, 25.0), qq(70.0, 26.0), qq(62.0, 34.0), qq(44.0, 31.0)],
            [qq(44.0, 31.0), qq(30.0, 29.0), qq(22.0, 27.0), qq(4.0, 27.0)],
        ];
        let s2 = [
            [qq(138.0, 30.0), qq(122.0, 22.0), qq(112.0, 36.0), qq(94.0, 33.0)],
            [qq(94.0, 33.0), qq(76.0, 30.0), qq(66.0, 20.0), qq(48.0, 22.0)],
            [qq(48.0, 22.0), qq(38.0, 23.0), qq(32.0, 26.0), qq(26.0, 24.0)],
            [qq(26.0, 24.0), qq(21.0, 22.0), qq(21.0, 17.0), qq(26.0, 17.0)],
        ];
        for st in [dark, hi] {
            for b in s1.iter().chain(s2.iter()) {
                bez(p, *b, st);
            }
        }
        bez(
            p,
            [qq(120.0, 33.0), qq(114.0, 29.0), qq(116.0, 24.0), qq(121.0, 25.0)],
            Stroke::new(1.2, rgba(191, 243, 250, 0.8)),
        );
        let d = [qq(128.0, 6.0), qq(130.0, 10.0), qq(128.0, 14.0), qq(126.0, 10.0)];
        p.add(Shape::convex_polygon(d.to_vec(), rgba(201, 246, 251, 1.0), Stroke::NONE));
    }
    // the drop, with a soft glow
    let gl = 0.8 + 0.2 * (t * 1.1).sin();
    p.circle_filled(q(150.0, 24.0), 16.0 * k, rgba(150, 240, 255, 0.16 * gl));
    let mut pts = Vec::new();
    for i in 0..=24 {
        let a = PI * i as f32 / 24.0;
        pts.push(q(150.0 + 12.0 * a.cos(), 27.0 + 12.0 * a.sin()));
    }
    pts.push(q(144.0, 12.0));
    pts.push(q(150.0, 1.0));
    pts.push(q(156.0, 12.0));
    let mut m = Mesh::default();
    let ctr = q(148.0, 22.0);
    let shade = |pp: Pos2| {
        let d = (pp - ctr).length() / (14.0 * k);
        lerp_col(rgba(244, 255, 255, 1.0), rgba(42, 127, 151, 1.0), (d * 0.9).clamp(0.0, 1.0))
    };
    m.colored_vertex(ctr, shade(ctr));
    for pt in &pts {
        m.colored_vertex(*pt, shade(*pt));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(Shape::mesh(m));
    p.add(Shape::closed_line(pts, Stroke::new(1.3, rgba(216, 251, 255, 1.0))));
    p.add(Shape::ellipse_filled(q(145.5, 21.0), vec2(2.6 * k, 4.2 * k), rgba(255, 255, 255, 0.9)));
}

/// An aqua key cap ("ESC"); the x it ends at.
fn aqua_key(p: &egui::Painter, at: Pos2, label: &str) -> f32 {
    let g = p.layout_no_wrap(label.to_string(), FontId::proportional(13.0), rgba(242, 248, 249, 1.0));
    let r = Rect::from_min_size(at, vec2(g.size().x + 22.0, 22.0));
    vgrad(p, r, 7.0, &[(0.0, rgba(50, 96, 111, 1.0)), (1.0, rgba(34, 63, 75, 1.0))]);
    p.rect_stroke(r, CornerRadius::same(7), Stroke::new(1.0, rgba(122, 167, 179, 1.0)), egui::StrokeKind::Inside);
    p.line_segment(
        [pos2(r.min.x + 4.0, r.min.y + 1.5), pos2(r.max.x - 4.0, r.min.y + 1.5)],
        Stroke::new(1.0, rgba(220, 250, 255, 0.25)),
    );
    p.galley(pos2(r.min.x + 11.0, r.center().y - g.size().y / 2.0), g, Color32::WHITE);
    r.max.x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waters_by_zone_name() {
        assert_eq!(kind_of("West Ronfaure"), Kind::River);
        assert_eq!(kind_of("Selbina"), Kind::Sea);
        assert_eq!(kind_of("Port Windurst"), Kind::Sea);
        assert_eq!(kind_of("Pashhow Marshlands"), Kind::Marsh);
        assert_eq!(kind_of("Ordelle's Caves"), Kind::Cavern);
        assert_eq!(kind_of("Windurst Waters"), Kind::Lake);
        assert_eq!(kind_of("Northern San d'Oria"), Kind::River);
    }

    /// Every table entry's embedded image exists, and the table has every regular catch once.
    #[test]
    fn elders_are_whole() {
        for (n, name) in ELDER_NAMES.iter().enumerate() {
            let id = ELDER_ITEM + n as u16;
            assert_eq!(elder_of(id), Some(n), "{name}");
            let f = fish_of(id).expect(name);
            assert!(embedded(f.image).and_then(decode_png).is_some(), "{name}'s image");
            assert!(decode_png(elder_icon_png(n)).is_some(), "{name}'s icon");
        }
        assert_eq!(elder_of(ELDER_ITEM - 1), None);
        assert_eq!(elder_of(ELDER_ITEM + 8), None);
        // every Elder's swimming image straightens to something the water can hold
        for f in &ELDERS {
            let (w, h, rgba) = embedded(f.image).and_then(decode_png).unwrap();
            let (sw, sh, _) = straighten(&rgba, w, h, f.rot, f.mirror, f.vflip).expect(f.image);
            assert!(sw > sh && sh > 4, "{}: {sw} x {sh}", f.image);
        }
    }

    #[test]
    fn table_is_whole() {
        assert_eq!(FISH.len(), 112);
        let mut ids: Vec<u16> = FISH.iter().map(|f| f.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 112);
        for f in FISH.iter().filter(|f| !f.image.is_empty()) {
            let png = embedded(f.image).and_then(decode_png);
            assert!(png.is_some(), "{} {}", f.id, f.image);
        }
    }

    /// Straightening a level bar gives a level bar; turning by 90 swaps its sides.
    #[test]
    fn straighten_turns() {
        let mut src = vec![0u8; 32 * 32 * 4];
        for y in 14..18 {
            for x in 4..28 {
                let i = (y * 32 + x) * 4;
                src[i..i + 4].copy_from_slice(&[200, 100, 50, 255]);
            }
        }
        let (w, h, _) = straighten(&src, 32, 32, 0.0, false, false).unwrap();
        assert!(w > h * 3, "{w} x {h}");
        let (w2, h2, _) = straighten(&src, 32, 32, 90.0, false, false).unwrap();
        assert!(h2 > w2 * 3, "{w2} x {h2}");
    }

    /// The fish never shows above the water line: its top stays under the crest over 20 s of a hard fight.
    #[test]
    fn stays_under_the_water() {
        let bite = super::super::super::timeless::fishing::Bite {
            kind: 0,
            behaviour: 0,
            difficulty: 90,
            bar: 0.2,
            fill: 0.1,
            drain: 0.1,
            item: 5134,
            time_limit: 60,
            flags: 0,
            count: 1,
            special: 7,
        };
        let mut g = Round::new(bite, true, 99);
        let mut l = Live::new(5134, 3);
        l.w = 680.0;
        let bx = (20.0, 27.0);
        let mut worst = f32::MIN;
        for i in 0..1200 {
            g.advance(1.0 / 60.0, if (i / 90) % 2 == 0 { 1.0 } else { -1.0 });
            let fr = Frame { g: &g, kind: Kind::Sea, night: false, dusk: false, rain: true, elder: false };
            step(&mut l, &fr, 1.0 / 60.0, bx);
            let fx = l.fish * l.w;
            let mut c = f32::MIN;
            for j in -2..=2 {
                c = c.max(l.crest_at(fx + j as f32 * bx.0 / 2.0));
            }
            worst = worst.max(c - (l.fy_px - bx.1));
            for q in &l.parts {
                if matches!(q.k, PK::Bub | PK::Mote | PK::Glow | PK::Silt) && q.life > 0.0 && q.delay <= 0.0 {
                    assert!(q.y - q.r >= l.crest_at(q.x) - 1.0, "a bubble above the water");
                }
            }
        }
        assert!(worst < 4.0, "the fish's top came {worst} over the crest");
    }
}

#[cfg(test)]
mod dump {
    /// TLWATER_DUMP=dir: the straightened sprites of TLWATER_IDS (icons from dir/<id>.png) written to dir/s_<id>.png.
    #[test]
    fn dump_sprites() {
        let Ok(dir) = std::env::var("TLWATER_DUMP") else { return };
        let ids = std::env::var("TLWATER_IDS").unwrap_or_default();
        for id in ids.split(',').filter_map(|s| s.trim().parse::<u16>().ok()) {
            let f = super::fish_of(id).expect("in the table");
            let (w, h, rgba) = if f.image.is_empty() {
                let bytes = std::fs::read(format!("{dir}/{id}.png")).unwrap();
                let (iw, ih, src) = super::decode_png(&bytes).unwrap();
                super::straighten(&src, iw, ih, f.rot, f.mirror, f.vflip).unwrap()
            } else {
                let (iw, ih, src) = super::embedded(f.image).and_then(super::decode_png).unwrap();
                if super::already_straight(f.image) {
                    (iw, ih, src)
                } else {
                    super::straighten(&src, iw, ih, f.rot, f.mirror, f.vflip).unwrap()
                }
            };
            let file = std::fs::File::create(format!("{dir}/s_{id}.png")).unwrap();
            let mut e = png::Encoder::new(file, w as u32, h as u32);
            e.set_color(png::ColorType::Rgba);
            e.set_depth(png::BitDepth::Eight);
            e.write_header().unwrap().write_image_data(&rgba).unwrap();
        }
    }
}
