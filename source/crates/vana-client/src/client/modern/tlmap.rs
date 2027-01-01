//! Timeless XI: the Timeless map (owner 2026-12-11, the "Timeless Map ideas" canvas): a round minimap on the HUD and a
//! full map in place of the retail one (the menu's Map and the map key; the classic map stays on /map).
//!
//! The minimap: the zone's map (the retail map image when the map is owned; a plain disc otherwise) centred on us,
//! north up or turning with the camera, the wheel zooming. Dots: party, alliance, other players, NPCs, monsters by
//! claim (ours pulse red), the target ringed, Records of Eminence targets starred; party members and the waypoint off
//! the edge point in from the rim with their distance. The time, the day and the weather under it, the zone over it.
//! A faint trail of where we walked.
//!
//! The full map: the same map larger, dragged and zoomed; a click drops a waypoint (Shift shares it in party chat);
//! layers (notorious monsters with their spawn areas and status, Records of Eminence targets, gathering points, Home
//! Points, Survival Guides, the trail); a search that rings what it finds; the party with their zones and HP.
//!
//! The server's map feed (nm_atlas "mf": MF1| lines) gives the zone's NM spawn areas and points; without it only what
//! is near shows.

use super::super::map::{MapImage, Overlay};
use super::super::{World, event};
use super::{Panels, Title};
use crate::audio::Ui as Se;
use egui::{Align2, Color32, FontFamily, FontId, Mesh, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};
use std::time::Instant;

pub const MINI: &str = "tl_minimap";
/// Ours: the minimap's cross-fade after a seamless crossing, seconds (owner 2026-12-13: 3 s).
const MINI_FADE: f32 = 3.0;

// The bridge changes depth at the native landing. Anchor both parchments
// at the line, then use the actual landing instead of the preview transform.
pub(crate) struct BridgeFade {
    start: Instant,
    from: u16,
    to: u16,
    line: glam::Vec3,
    landing: glam::Vec3,
    old: (MapImage, f32),
}

impl State {
    pub(crate) fn bridge_start(&mut self, from: u16, line: glam::Vec3, route: crate::client::zonefade::Swift) {
        self.bridge_fade = None;
        let Some(old) = self.mini_last.1.clone().filter(|_| self.mini_last.0 == from) else { return };
        let (to, dx, z) = match (from, route.to) {
            (235, 236) => (236, 40.0, -76.239),
            (236, 235) => (235, -40.0, 86.783),
            _ => (route.to, route.x - line.x, route.z),
        };
        self.mini_fade = None;
        self.bridge_fade = Some(BridgeFade {
            start: Instant::now(), from, to, line, old,
            landing: glam::Vec3::new(line.x + dx, line.y, z),
        });
    }

    pub(crate) fn bridge_arrive(&mut self, zone: u16, pos: glam::Vec3) {
        if let Some(f) = self.bridge_fade.as_mut().filter(|f| f.to == zone) {
            f.landing = pos;
        } else {
            self.bridge_fade = None;
        }
    }
}
pub const FULL: &str = "tl_fullmap";
/// The feed's lines.
pub const MARK: &str = "MF1|";
/// The server sends them as SYSTEM_3 (kind 29).
pub const KIND: u8 = 29;

/// A notorious monster's spawn area from the feed.
#[derive(Clone, Debug)]
pub struct Nm {
    #[allow(dead_code)]
    pub id: u32,
    pub x: f32,
    pub z: f32,
    /// 0 unknown, 1 up, 2 a timer, 3 retired, 4 due.
    pub state: u8,
    pub seconds: u32,
    pub ttl: u64,
    pub name: String,
    pub at: Instant,
}

impl Nm {
    fn label(&self) -> (String, Color32) {
        let age = self.at.elapsed().as_secs();
        let left = u64::from(self.seconds).saturating_sub(age);
        match self.state {
            0 => ("Refreshing".into(), Color32::GRAY),
            _ if age >= self.ttl => ("Refreshing".into(), Color32::GRAY),
            1 => ("Available".into(), Color32::from_rgb(0x6f, 0xcf, 0x97)),
            8 => ("Burrowed".into(), Color32::from_rgb(153, 190, 231)),
            9 => ("Untargetable".into(), Color32::from_rgb(153, 190, 231)),
            5 => ("Claimed".into(), Color32::from_rgb(235, 150, 135)),
            6 => ("Trigger required".into(), GOLD),
            2 if left > 0 => (format!("Awaiting Respawn · {}:{:02}:{:02}", left / 3600, left / 60 % 60, left % 60), GOLD),
            _ => ("Awaiting Respawn".into(), GOLD),
        }
    }
}

/// A point from the feed: H Home Point, S Survival Guide, L Logging, M Mining, V Harvesting, X Excavation.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub kind: char,
    pub x: f32,
    pub z: f32,
}

fn point_name(k: char) -> &'static str {
    match k {
        'H' => "Home Point",
        'S' => "Survival Guide",
        'L' => "Logging Point",
        'M' => "Mining Point",
        'V' => "Harvesting Point",
        'X' => "Excavation Point",
        _ => "Point",
    }
}

/// The layers' bits.
pub const L_NMS: u32 = 1;
pub const L_ROE: u32 = 2;
pub const L_GATHER: u32 = 4;
pub const L_HOME: u32 = 8;
pub const L_GUIDES: u32 = 16;
pub const L_TRAIL: u32 = 32;
pub const L_EXITS: u32 = 64;
/// Hide bits (set = hidden, so they start shown for saved layer sets that predate them): monsters, NPCs, players.
pub const L_NO_MOBS: u32 = 128;
pub const L_NO_NPCS: u32 = 256;
pub const L_NO_PCS: u32 = 512;
const SHOWN_BY_DEFAULT: u32 = L_NO_MOBS | L_NO_NPCS | L_NO_PCS;
const LAYERS: [(u32, &str); 10] = [
    (L_NO_MOBS, "Monsters"),
    (L_NO_NPCS, "NPCs"),
    (L_NO_PCS, "Players"),
    (L_NMS, "NMs"),
    (L_ROE, "RoE targets"),
    (L_GATHER, "HELM Points"),
    (L_HOME, "Home Points"),
    (L_GUIDES, "Survival Guides"),
    (L_TRAIL, "Trail"),
    (L_EXITS, "Exits"),
];

/// The full map while it is open.
pub struct Full {
    /// Only “Show on map” follows the mission. The regular map keeps its own view.
    pub guided: bool,
    pub search: String,
    /// The search box takes the keys (clicked, or Ctrl+F). Otherwise the keys stay the game's: movement, chat, the map
    /// key (Lohart 2026-12-16: WASD and chat went into the search while the map was open).
    pub typing: bool,
    /// Looking at a neighbouring zone through an exit: its zone and map.
    pub peek: Option<(u16, Overlay)>,
    pub(in crate::client) page_move: isize,
    /// Map pixels per point (zoom) and the map pixel at the view's centre.
    pub zoom: f32,
    pub centre: Option<(f32, f32)>,
}

/// The map's state in the world.
pub struct State {
    pub(crate) book: super::field_journal::Book,
    pub overlay: Option<Overlay>,
    pub trail: VecDeque<(Instant, f32, f32)>,
    pub trail_zone: u16,
    /// When the trail last lost a dot while we stood still.
    pub trail_pop: Option<Instant>,
    /// Our waypoint: zone, world x, z; and its map square ("F-8") for sharing.
    pub waypoint: Option<(u16, f32, f32)>,
    pub wp_grid: String,
    /// A shared waypoint naming another zone, until its name is matched to a zone (update): name, x, z, square.
    pub(crate) wp_heard: Option<(String, f32, f32, String)>,
    /// When the full map last asked for a zone-wide scan, and for which zone.
    pub(crate) scan_at: Option<(u16, Instant)>,
    pub nms: Vec<Nm>,
    pub points: Vec<Point>,
    pub feed_zone: u16,
    pub(crate) pending: Option<(u16, Vec<Nm>, Vec<Point>)>,
    pub(crate) asked: Option<(u16, Instant)>,
    pub full: Option<Full>,
    /// The minimap's span: map pixels across.
    pub span: f32,
    pub layers: u32,
    /// Ours (seamless zoning): the minimap's last zone and image (with its map scale), and a cross-fade from the old
    /// zone's map after a seamless crossing: its image, scale, the new-to-old transform and when it began.
    pub(crate) bridge_page: Option<Overlay>,
    pub(crate) bridge_fade: Option<BridgeFade>,
    pub(crate) bridge_centre: (f32, f32),
    pub(crate) mini_last: (u16, Option<(MapImage, f32)>),
    pub(crate) mini_fade: Option<(MapImage, f32, glam::Mat4, f64)>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            book: Default::default(),
            overlay: None,
            trail: VecDeque::new(),
            trail_zone: 0,
            trail_pop: None,
            waypoint: None,
            wp_grid: String::new(),
            wp_heard: None,
            scan_at: None,
            nms: Vec::new(),
            points: Vec::new(),
            feed_zone: 0,
            pending: None,
            asked: None,
            full: None,
            span: 150.0,
            layers: L_NMS | L_ROE | L_GATHER | L_TRAIL | L_EXITS,
            bridge_page: None,
            bridge_fade: None,
            bridge_centre: (0.0, 0.0),
            mini_last: (0, None),
            mini_fade: None,
        }
    }
}

/// One feed line (kept out of the log).
pub fn line(w: &mut World, text: &str) {
    let Some(at) = text.find(MARK) else { return };
    let body: String = text[at + MARK.len()..].chars().filter(|c| !c.is_control()).collect();
    let f: Vec<&str> = body.split('|').collect();
    if f.first()==Some(&"S") {
        w.gmtell.update_sand(w.pos_zone,&f);
        return;
    }
    if matches!(f.first(), Some(&"R" | &"P")) {
        super::field_journal::memory::receive(w,&f);
        return;
    }
    let st = &mut w.tlmap;
    match f.first().copied() {
        Some("B") => {
            let zone = f.get(1).and_then(|z| z.trim().parse().ok()).unwrap_or(0);
            st.pending = Some((zone, Vec::new(), Vec::new()));
        }
        Some("N") if f.len() >= 7 => {
            if let Some(p) = st.pending.as_mut() {
                let n = |i: usize| f.get(i).and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(0.0);
                p.1.push(Nm {
                    id: n(1) as u32,
                    x: n(2) as f32,
                    z: n(3) as f32,
                    state: n(4) as u8,
                    seconds: n(7) as u32,
                    ttl: n(8) as u64,
                    name: f[6].trim().to_string(),
                    at: Instant::now(),
                });
            }
        }
        Some("P") if f.len() >= 4 => {
            if let Some(p) = st.pending.as_mut() {
                let n = |i: usize| f.get(i).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.0);
                p.2.push(Point { kind: f[1].trim().chars().next().unwrap_or('?'), x: n(2), z: n(3) });
            }
        }
        Some("E") => {
            if let Some((zone, nms, points)) = st.pending.take() {
                (st.feed_zone, st.nms, st.points) = (zone, nms, points);
            }
        }
        _ => {}
    }
}

/// A party member's shared waypoint ("Waypoint (F-8) (12, -40)", the full map's Shift-click) becomes ours: the last
/// two numbers in brackets are its world x and z.
/// "Waypoint Valkurm Dunes (F-8) (12, -40)" names its zone (a waypoint placed on a neighbouring zone's map); without
/// a name it is the zone we're in.
pub fn heard(st: &mut State, zone: u16, text: &str) {
    let Some(at) = text.find("Waypoint") else { return };
    let rest = &text[at + "Waypoint".len()..];
    let Some(open) = rest.rfind('(') else { return };
    let inner = rest[open + 1..].trim_end_matches(|c: char| c != ')').trim_end_matches(')');
    let mut nums = inner.split(',').map(|n| n.trim().parse::<f32>());
    let (Some(Ok(x)), Some(Ok(z)), None) = (nums.next(), nums.next(), nums.next()) else { return };
    // The square: the bracket before the numbers; the zone's name: what comes before that.
    let head = &rest[..open];
    let (name, grid) = match head.rfind('(') {
        Some(g) => (head[..g].trim(), head[g + 1..].trim().trim_end_matches(')').trim().to_string()),
        None => (head.trim(), String::new()),
    };
    let name = name.trim_start_matches(':').trim();
    if name.is_empty() {
        st.waypoint = Some((zone, x, z));
        st.wp_grid = grid;
    } else {
        st.wp_heard = Some((name.to_string(), x, z, grid));
    }
}

/// Where the waypoint leads us in this zone: itself here, else the exit (nearest us) toward its zone; and that zone
/// when it is elsewhere.
fn wp_target(w: &World) -> Option<(u16, f32, f32, Option<u16>)> {
    let (wz, x, z) = w.tlmap.waypoint?;
    if wz == w.pos_zone {
        return Some((wz, x, z, None));
    }
    exit_toward(w, wz).map(|(ex, ez, _)| (w.pos_zone, ex, ez, Some(wz)))
}

/// The exit to take toward zone `to` (any number of zones away, on foot): the nearest of our zone's lines into the
/// first zone of the shortest walk there; with that first zone. None when no zone line leads there (an airship, a
/// boat or a teleport away).
pub(super) fn exit_toward(w: &World, to: u16) -> Option<(f32, f32, u16)> {
    let hop = next_zone(w.pos_zone, to)?;
    w.zone_lines
        .iter()
        .filter(|r| destination(w.pos_zone, &r.name) == Some(hop))
        .map(|r| (r.pos[0], r.pos[2]))
        .min_by(|a, b| {
            let d = |p: &(f32, f32)| (p.0 - w.pos.x).powi(2) + (p.1 - w.pos.z).powi(2);
            d(a).total_cmp(&d(b))
        })
        .map(|(ex, ez)| (ex, ez, hop))
}

/// The zone lines as (zone, tag, destination) (assets/timeless/zonelines.tsv).
pub(super) fn zone_lines() -> &'static [(u16, String, u16)] {
    static T: std::sync::OnceLock<Vec<(u16, String, u16)>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        include_str!("../../../assets/timeless/zonelines.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let mut f = l.split('\t');
                let z = f.next()?.parse().ok()?;
                let tag = f.next()?.to_string();
                Some((z, tag, f.next()?.trim().parse().ok()?))
            })
            .collect()
    })
}

/// The first zone on the shortest walk from `from` to `to` through zone lines (breadth first); `to` itself when it
/// is next door. None when `to` can't be walked to, or is `from`.
pub(super) fn next_zone(from: u16, to: u16) -> Option<u16> {
    walking_route(from, to)?.first().copied()
}

/// Immediate exit first, destination last. Use the same route as the mission and waypoint pins.
pub(super) fn walking_route(from: u16, to: u16) -> Option<Vec<u16>> {
    use std::collections::{HashMap, VecDeque};
    static G: std::sync::OnceLock<HashMap<u16, Vec<u16>>> = std::sync::OnceLock::new();
    let g = G.get_or_init(|| {
        let mut g: HashMap<u16, Vec<u16>> = HashMap::new();
        for (z, _, d) in zone_lines() {
            let v = g.entry(*z).or_default();
            if z != d && !v.contains(d) {
                v.push(*d);
            }
        }
        g
    });
    if from == to {
        return None;
    }
    let mut previous = HashMap::from([(from, from)]);
    let mut q = VecDeque::from([from]);
    while let Some(z) = q.pop_front() {
        for &n in g.get(&z).into_iter().flatten() {
            if let std::collections::hash_map::Entry::Vacant(e) = previous.entry(n) {
                e.insert(z);
                if n == to {
                    let mut route = vec![to];
                    let mut at = z;
                    while at != from {
                        route.push(at);
                        at = previous[&at];
                    }
                    route.reverse();
                    return Some(route);
                }
                q.push_back(n);
            }
        }
    }
    None
}

/// Shares our waypoint in party chat, with its zone's name: "Waypoint Valkurm Dunes (F-8) (12, -40)".
fn share_wp(p: &Panels, w: &mut World) {
    let Some((wz, x, z)) = w.tlmap.waypoint else { return };
    let name = zone_name(p, w, wz);
    let grid = if w.tlmap.wp_grid.is_empty() { String::new() } else { format!("({}) ", w.tlmap.wp_grid) };
    let line = format!("/p Waypoint {name} {grid}({}, {})", x.round() as i32, z.round() as i32);
    super::super::textcmd::run(w, &line, super::super::textcmd::Mode::Internal);
}

/// The zone lines' destinations (the server's data/zones/*/zone.yaml, assets/timeless/zonelines.tsv): zone, the
/// line's 4-letter tag, the zone it leads to.
fn destination(zone: u16, tag: &str) -> Option<u16> {
    static T: std::sync::OnceLock<std::collections::HashMap<(u16, String), u16>> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| zone_lines().iter().map(|(z, tag, d)| ((*z, tag.clone()), *d)).collect());
    t.get(&(zone, tag.chars().take(4).collect())).copied()
}

/// Asks the server's map feed for the zone (the addon packet: c2s 0x0B5, \x7F"CM|na mapfeed2").
fn ask(w: &mut World) {
    let mut body = vec![0u8, 0u8];
    body.extend_from_slice(b"\x7fCM|na mapfeed2");
    body.push(0);
    while body.len() % 4 != 0 {
        body.push(0);
    }
    let _ = w.net.commands.send(super::super::NetCommand::Packet { id: 0x0B5, body });
    w.tlmap.asked = Some((w.pos_zone, Instant::now()));
}

/// Per frame before drawing: the map for where we stand, the trail, the feed asked for once a zone (and each minute
/// while the full map is open, for the timers).
pub(super) fn update(p: &Panels, w: &mut World) {
    // A shared waypoint naming a zone: matched to its zone by name.
    if let Some((name, x, z, grid)) = w.tlmap.wp_heard.take() {
        let want = name.to_lowercase();
        let zone = (1..=crate::gullwatch::online::CITY).find(|&z| zone_name(p, w, z).to_lowercase() == want).unwrap_or(w.pos_zone);
        w.tlmap.waypoint = Some((zone, x, z));
        w.tlmap.wp_grid = grid;
    }
    // The full map open: a zone-wide scan (the server's widescan reaches the whole zone), again every 15 s.
    if w.tlmap.full.is_some() && map_here(w) {
        let due = w.tlmap.scan_at.is_none_or(|(z, t)| z != w.pos_zone || t.elapsed().as_secs() >= 15);
        if due {
            super::super::scan_request(w);
            w.tlmap.scan_at = Some((w.pos_zone, Instant::now()));
        }
    } else {
        w.tlmap.scan_at = None;
    }
    let on = w.tlmap_mini || w.tlmap.full.is_some();
    if !on || !w.modern || !super::timeless_now() {
        return;
    }
    if let Some(gu) = p.gu {
        let regions = gu.map_regions();
        match w.tlmap.overlay.take() {
            Some(mut o) if o.zone == w.pos_zone => {
                o.follow(w, regions);
                w.tlmap.overlay = Some(o);
            }
            _ => {
                let mut o = w.tlmap.bridge_page.take().filter(|o| o.zone == w.pos_zone)
                    .unwrap_or_else(|| Overlay::open_hud(w, regions));
                o.follow(w, regions);
                w.tlmap.overlay = Some(o);
            }
        }
        // Decode the destination parchment while the 3D zone streams.
        if let Some(to) = w.preload.as_ref().map(|p| p.zone)
            .filter(|&to| crate::client::zonefade::swift_pair(w.pos_zone, to))
            && w.tlmap.bridge_page.as_ref().is_none_or(|o| o.zone != to)
        {
            w.tlmap.bridge_page = Overlay::bridge_hud(w, regions, to);
        }
    }
    // The trail (owner 2026-12-11): a dot a second while moving, the newest 8 only; standing still, the dots stay 5 s
    // and then go one a second, oldest first.
    const DOTS: usize = 8;
    let keep = w.tlmap_trail as u64;
    let (x, z) = (w.pos.x, w.pos.z);
    let st = &mut w.tlmap;
    if st.trail_zone != w.pos_zone {
        st.trail.clear();
        st.trail_zone = w.pos_zone;
    }
    if keep > 0 {
        let far = st
            .trail
            .back()
            .is_none_or(|&(t, px, pz)| t.elapsed().as_secs_f32() >= 1.0 && ((px - x).powi(2) + (pz - z).powi(2)) > 0.5);
        if far {
            st.trail.push_back((Instant::now(), x, z));
            st.trail_pop = None;
            while st.trail.len() > DOTS {
                st.trail.pop_front();
            }
        } else if st.trail.back().is_some_and(|t| t.0.elapsed().as_secs_f32() >= 5.0)
            && st.trail_pop.is_none_or(|t| t.elapsed().as_secs_f32() >= 1.0)
        {
            st.trail.pop_front();
            st.trail_pop = Some(Instant::now());
        }
    } else {
        st.trail.clear();
    }
    let again = match st.asked {
        None => true,
        Some((zone, at)) => zone != w.pos_zone || (st.full.is_some() && at.elapsed().as_secs() >= 7),
    };
    if again && w.pos_zone != 0 && w.my_id != 0 {
        ask(w);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Placing things.

/// The view: points per map pixel, the map pixel at the centre, the screen centre and the turn (radians, applied to
/// map offsets: positive turns the map clockwise).
#[derive(Clone, Copy)]
struct View {
    centre: Pos2,
    at: (f32, f32),
    zoom: f32,
    turn: f32,
}

impl View {
    /// A map pixel's place on the screen.
    fn to_screen(&self, mx: f32, my: f32) -> Pos2 {
        let (dx, dy) = ((mx - self.at.0) * self.zoom, (my - self.at.1) * self.zoom);
        let (s, c) = self.turn.sin_cos();
        self.centre + vec2(dx * c - dy * s, dx * s + dy * c)
    }
    /// The map pixel under a screen point.
    fn to_map(&self, p: Pos2) -> (f32, f32) {
        let d = p - self.centre;
        let (s, c) = (-self.turn).sin_cos();
        let (dx, dy) = (d.x * c - d.y * s, d.x * s + d.y * c);
        (self.at.0 + dx / self.zoom, self.at.1 + dy / self.zoom)
    }
}

/// World (x, z) to map pixels by the region's scale (the image's own pixels: ox / oy where its corner is).
fn map_px(s: f32, x: f32, z: f32) -> (f32, f32) {
    (x * s, -z * s)
}

fn world_of(s: f32, mx: f32, my: f32) -> (f32, f32) {
    (mx / s, -my / s)
}

/// Map pixels per yalm: the region's, else a radar's default.
fn scale_of(img: Option<&MapImage>) -> f32 {
    img.map_or(1.0, |i| super::super::minimap::px_per_unit(&i.region).max(0.01))
}

/// A dot.
struct Dot {
    x: f32,
    z: f32,
    colour: Color32,
    size: f32,
    ring: bool,
    star: bool,
    pulse: bool,
    name: String,
    /// Which filter it falls under: 0 a player (party and alliance included), 1 an NPC, 2 a monster.
    kind: u8,
    /// Timeless XI: a mod's map pin (render.map_pin, e.g. a Champion): drawn larger with a light ring, shown whatever
    /// the filters.
    pin: bool,
}

/// A mod's pin colour as the map's.
fn pin_colour(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

/// A pinned dot's name: the entity's and the pin's label ("Juggernaut Death Jacket · Elite Champion (Lv. 40)").
fn pinned_name(name: &str, label: &str) -> String {
    if label.is_empty() { name.to_string() } else { format!("{name} · {label}") }
}

const PARTY: Color32 = Color32::from_rgb(0x5a, 0xa9, 0xff);
const ALLIANCE: Color32 = Color32::from_rgb(0x9f, 0xe7, 0xff);
const PLAYER: Color32 = Color32::from_rgb(0xd9, 0xd9, 0xd9);
const NPC: Color32 = Color32::from_rgb(0x6f, 0xcf, 0x97);
const MOB: Color32 = Color32::from_rgb(0xd9, 0xa0, 0x66);
const MOB_OURS: Color32 = Color32::from_rgb(0xe0, 0x5a, 0x5a);
const MOB_THEIRS: Color32 = Color32::from_rgb(0xb3, 0x8c, 0xff);
const GOLD: Color32 = Color32::from_rgb(0xf2, 0xc9, 0x4c);
const ME: Color32 = Color32::from_rgb(0xff, 0x8a, 0x4c);

fn dots(w: &World, scanned: bool) -> Vec<Dot> {
    let mine: Vec<u32> = w.party.party().map(|m| m.id).collect();
    let all: Vec<u32> = w.party.members().map(|m| m.id).collect();
    let now = Instant::now();
    let pins = w.lua.map_pins();
    let pin_of = |index: u16| pins.iter().find(|p| p.index == Some(index));
    let mut pinned = std::collections::HashSet::new();
    let mut v = Vec::new();
    for (&id, e) in &w.entities {
        // Bridge previews occupy reserved slots until the destination
        // takes ownership. Their icons belong only on the destination map.
        if (0x8C0..0x900).contains(&e.index)
            && crate::client::zonefade::bridge_offset(w.pos_zone, ((id >> 12) & 0xfff) as u16).is_some()
        {
            continue;
        }
        if id == w.my_id || e.name.is_empty() || e.name.starts_with('_') || e.no_plate && !e.mob {
            continue;
        }
        if e.invisible || e.unlisted {
            continue;
        }
        let ring = w.target == Some(id);
        let (colour, size, pulse, kind) = if mine.contains(&id) {
            (PARTY, 4.5, false, 0)
        } else if all.contains(&id) {
            (ALLIANCE, 4.0, false, 0)
        } else if e.mob && id >> 24 != 0 {
            if e.hpp == 0 {
                continue;
            }
            match e.claim {
                0 => (MOB, 3.2, false, 2),
                c if c == w.my_id || mine.contains(&c) => (MOB_OURS, 4.0, true, 2),
                _ => (MOB_THEIRS, 3.2, false, 2),
            }
        } else if e.kind == super::super::net::EntityKind::Player {
            (PLAYER, 3.0, false, 0)
        } else {
            (NPC, 2.6, false, 1)
        };
        let star = e.mob && w.roe_marks && !w.tl_roe.tags(w.zone, e.index, now).is_empty();
        let name = super::super::monstrosity::name(e).replace('_', " ");
        // Timeless XI: a pinned monster in range (a Champion): the pin's colour on its own dot, its pulse kept.
        if let Some(p) = pin_of(e.index).filter(|_| e.mob) {
            pinned.insert(e.index);
            let name = pinned_name(&name, &p.label);
            v.push(Dot { x: e.pos.x, z: e.pos.z, colour: pin_colour(p.colour), size: 5.0, ring, star, pulse, name, kind, pin: true });
            continue;
        }
        v.push(Dot { x: e.pos.x, z: e.pos.z, colour, size, ring, star, pulse, name, kind, pin: false });
    }
    // The zone-wide scan (the full map asks for it): what isn't in range shows where the scan found it.
    if scanned {
        let near: std::collections::HashSet<u16> = w.entities.values().map(|e| e.index).collect();
        let (ox, oz) = w.scan.origin;
        for e in w.scan.entries.values() {
            if near.contains(&e.index) || pinned.contains(&e.index) {
                continue;
            }
            // The server names only renamed entities; the rest are named from the zone's own data by their id.
            let id = 0x0100_0000 | (w.pos_zone as u32) << 12 | e.index as u32;
            let name = if e.name.is_empty() { w.npc_names.get(&id).cloned().unwrap_or_default() } else { e.name.clone() };
            if name.trim().is_empty() || name.starts_with('_') {
                continue;
            }
            let (colour, size) = match e.kind {
                0 => (PLAYER, 3.0),
                1 => (NPC, 2.6),
                _ => (MOB, 3.0),
            };
            if let Some(p) = pin_of(e.index).filter(|_| e.kind >= 2) {
                pinned.insert(e.index);
                v.push(Dot {
                    x: ox + e.dx as f32,
                    z: oz + e.dz as f32,
                    colour: pin_colour(p.colour),
                    size: 5.0,
                    ring: false,
                    star: false,
                    pulse: false,
                    name: pinned_name(&name.replace('_', " "), &p.label),
                    kind: 2,
                    pin: true,
                });
                continue;
            }
            v.push(Dot {
                x: ox + e.dx as f32,
                z: oz + e.dz as f32,
                colour: colour.gamma_multiply(0.8),
                size,
                ring: false,
                star: false,
                pulse: false,
                name: name.replace('_', " "),
                kind: if e.kind == 0 { 0 } else if e.kind == 1 { 1 } else { 2 },
                pin: false,
            });
        }
    }
    // Pins out of range (and not in the scan): where the mod says.
    for p in &pins {
        if p.index.is_some_and(|i| pinned.contains(&i) || w.entities.values().any(|e| e.index == i && e.mob && e.hpp == 0)) {
            continue;
        }
        v.push(Dot {
            x: p.x,
            z: p.z,
            colour: pin_colour(p.colour),
            size: 5.0,
            ring: false,
            star: false,
            pulse: false,
            name: p.label.clone(),
            kind: 2,
            pin: true,
        });
    }
    v
}

/// The kind of map point an NPC's name makes it ('H' Home Point…), as the server's feed names them.
fn point_kind(name: &str) -> Option<char> {
    let n: String = name.chars().filter(|c| c.is_ascii_alphabetic()).collect::<String>().to_ascii_lowercase();
    [("homepoint", 'H'), ("survivalguide", 'S'), ("loggingpoint", 'L'), ("miningpoint", 'M'), ("harvestingpoint", 'V'), ("excavationpoint", 'X')]
        .into_iter()
        .find(|(p, _)| n.starts_with(p))
        .map(|(_, k)| k)
}

/// Points the client can see for itself (NPCs in range), added to the server's feed where it lacks them, so they
/// show even on a server without the feed.
fn seen_points(w: &World, points: &mut Vec<Point>) {
    for e in w.entities.values() {
        if e.mob || e.name.is_empty() {
            continue;
        }
        let Some(kind) = point_kind(&e.name) else { continue };
        let (x, z) = (e.pos.x, e.pos.z);
        if !points.iter().any(|p| p.kind == kind && (p.x - x).hypot(p.z - z) < 4.0) {
            points.push(Point { kind, x, z });
        }
    }
}

/// Whether this place has a map to stand on: not in a Mog House, and the game has a map record for where we are.
fn map_here(w: &World) -> bool {
    w.myroom.is_none() && w.tlmap.overlay.as_ref().is_none_or(|o| o.zone != w.pos_zone || o.has_map())
}

/// A waypoint flag standing on `foot`, `h` tall (drawn: the fonts have no flag).
fn flag(p: &egui::Painter, foot: Pos2, h: f32, col: Color32) {
    let top = foot - vec2(0.0, h);
    let dark = Stroke::new(1.0, Color32::from_black_alpha(190));
    p.line_segment([foot, top], Stroke::new(2.4, Color32::from_black_alpha(160)));
    p.line_segment([foot, top], Stroke::new(1.4, col));
    let cloth = vec![top + vec2(0.7, 0.0), top + vec2(h * 0.62, h * 0.2), top + vec2(0.7, h * 0.42)];
    p.add(egui::Shape::convex_polygon(cloth, col, dark));
    p.circle_filled(foot, 1.8, col);
}

/// A search hit on the map: a pulsing gold ring on it, and its name on a dark plate with a gold edge above it, joined
/// by a short line, so it reads on the light parchment.
/// Hovered names use the same plate, without the pulse (`t` None).
fn found_label(p: &egui::Painter, q: Pos2, name: &str, t: Option<f32>) {
    let k = t.map_or(0.0, |t| 0.5 + 0.5 * (t * 4.0).sin());
    p.circle_stroke(q, 8.0 + 2.0 * k, Stroke::new(3.0, Color32::from_black_alpha(120)));
    p.circle_stroke(q, 8.0 + 2.0 * k, Stroke::new(2.0, GOLD));
    let g = p.layout_no_wrap(name.to_string(), FontId::proportional(12.0), Color32::WHITE);
    let at = q + vec2(0.0, -16.0);
    let plate = Rect::from_center_size(at - vec2(0.0, g.size().y / 2.0 + 3.0), g.size() + vec2(12.0, 6.0));
    p.line_segment([q - vec2(0.0, 9.0), pos2(q.x, plate.max.y)], Stroke::new(1.5, GOLD));
    p.rect_filled(plate.translate(vec2(1.0, 2.0)), 4.0, Color32::from_black_alpha(110));
    p.rect_filled(plate, 4.0, Color32::from_rgba_unmultiplied(0x12, 0x15, 0x1c, 235));
    p.rect_stroke(plate, 4.0, Stroke::new(1.0, GOLD), egui::StrokeKind::Inside);
    p.galley(plate.min + vec2(6.0, 3.0), g, Color32::WHITE);
}

/// The dots under the pointer (closest first, a few at most), for the hover label.
fn under<'a>(ds: &'a [Dot], at: Pos2, to_screen: impl Fn(&Dot) -> Pos2) -> Vec<&'a Dot> {
    const REACH: f32 = 10.0;
    let mut v: Vec<(f32, &Dot)> =
        ds.iter().map(|d| ((to_screen(d) - at).length(), d)).filter(|(l, _)| *l < REACH).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.into_iter().take(4).map(|(_, d)| d).collect()
}

/// The facing of our arrow (radians: 0 east, counter-clockwise; screen y grows down).
fn facing(w: &World) -> f32 {
    w.net.me.lock().map_or(0.0, |m| event::rad_of(m.dir))
}

/// The camera's heading on the map (radians from north, clockwise), for the turning minimap.
fn camera_heading(w: &World) -> f32 {
    let c = super::super::App::camera(w);
    let f = c.target - c.eye;
    // North is -z on the map (map y = -z): a camera looking north (+z) gives 0.
    f.x.atan2(f.z)
}

fn weather_name(id: u16) -> &'static str {
    const N: [&str; 20] = [
        "Clear",
        "Sunshine",
        "Clouds",
        "Fog",
        "Hot spell",
        "Heat wave",
        "Rain",
        "Squall",
        "Dust storm",
        "Sand storm",
        "Wind",
        "Gales",
        "Snow",
        "Blizzard",
        "Thunder",
        "Thunderstorm",
        "Auroras",
        "Stellar glare",
        "Gloom",
        "Darkness",
    ];
    N.get(id as usize).copied().unwrap_or("")
}

/// "Firesday · 14:20 · Sunshine".
fn clock_line(w: &World) -> String {
    let Some((t, at)) = w.clock else { return String::new() };
    let m = crate::dat::weather::vana_minute(t, at.elapsed().as_secs_f32()) as u32;
    let secs = t as u64 + at.elapsed().as_secs();
    let day = ((secs % 27648) / 3456) as usize;
    let name = w.battle.as_ref().and_then(|b| b.day_name(day)).unwrap_or_default();
    let wx = weather_name(w.weather);
    let mut s = format!("{name} · {:02}:{:02}", m / 60, m % 60);
    if !wx.is_empty() && w.weather != 0 {
        s.push_str(" · ");
        s.push_str(wx);
    }
    s
}

pub(super) fn zone_name(p: &Panels, w: &World, zone: u16) -> String {
    if let Some(name) = crate::gullwatch::online::name(zone as u32) {
        return name.into();
    }
    w.names
        .as_ref()
        .and_then(|n| crate::dat::names::NameSource::place(&**n, zone as u32))
        .or_else(|| p.gu.map(|gu| crate::dat::font::plain(&crate::dat::font::decode_sjis(&gu.area_name(zone)))))
        .unwrap_or_default()
}

fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(super::STRONG.into()))
}

// ---------------------------------------------------------------------------------------------------------------
// Painting shared by both views.

/// The map image under `view`, inside the disc (minimap: `round`) or the rect.
fn paint_image(p: &egui::Painter, tex: egui::TextureId, img: &MapImage, v: &View, area: Rect, round: bool, alpha: f32) {
    // The image's corners in map pixels: its own pixels from (ox, oy).
    let (ox, oy) = (img.region.ox as f32, img.region.oy as f32);
    let size = 512.0;
    let uv = |sp: Pos2| {
        let (mx, my) = v.to_map(sp);
        pos2((mx - ox) / size, (my - oy) / size)
    };
    let tint = Color32::from_white_alpha((alpha * 255.0) as u8);
    let mut mesh = Mesh::with_texture(tex);
    if round {
        let n = 72;
        let r = area.width().min(area.height()) / 2.0;
        let c = area.center();
        mesh.vertices.push(egui::epaint::Vertex { pos: c, uv: uv(c), color: tint });
        for k in 0..=n {
            let a = k as f32 / n as f32 * TAU;
            let sp = c + vec2(a.cos(), a.sin()) * r;
            mesh.vertices.push(egui::epaint::Vertex { pos: sp, uv: uv(sp), color: tint });
        }
        for k in 0..n {
            mesh.add_triangle(0, k + 1, k + 2);
        }
    } else {
        // A grid of quads, so a turned view's corners map right (the view isn't turned in the full map).
        let corners = [area.left_top(), area.right_top(), area.right_bottom(), area.left_bottom()];
        for c in corners {
            mesh.vertices.push(egui::epaint::Vertex { pos: c, uv: uv(c), color: tint });
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
    }
    p.add(egui::Shape::mesh(mesh));
}

fn arrow(p: &egui::Painter, c: Pos2, angle: f32, size: f32, colour: Color32) {
    // `angle`: screen radians (0 = right, clockwise as screen y grows down).
    let dir = vec2(angle.cos(), angle.sin());
    let side = vec2(-dir.y, dir.x);
    let tip = c + dir * size;
    let back = c - dir * size * 0.55;
    let pts = vec![tip, back + side * size * 0.6, c - dir * size * 0.15, back - side * size * 0.6];
    p.add(egui::Shape::convex_polygon(pts.clone(), colour, Stroke::new(1.2, Color32::from_black_alpha(200))));
}

// ---------------------------------------------------------------------------------------------------------------
// The minimap.

pub(super) fn draw_mini(p: &mut Panels, w: &mut World) {
    if !w.tlmap_mini || !super::timeless_now() || (w.ui_hidden && !super::MINIMAP_ONLY.load(std::sync::atomic::Ordering::Relaxed)) || w.pos_zone == 0 || event::active(w) {
        return;
    }
    // No minimap where the game has no map (a Mog House, a map-locked area): it would put us on the wrong map.
    if !map_here(w) {
        return;
    }
    let m = p.m;
    let bridge = (w.warp.is_some() || w.tlmap.bridge_fade.is_some())
        && crate::client::zonefade::swift_pair(w.tlmap.mini_last.0, w.pos_zone);
    let current = w.tlmap.overlay.as_mut().filter(|o| !bridge || o.zone == w.pos_zone)
        .and_then(|o| o.modern_image()).filter(|i| i.marker);
    let holding = bridge && current.is_none() && w.tlmap.mini_last.1.is_some();
    if bridge && std::env::var_os("FFXI_SEAM_TRACE").is_some() {
        eprintln!("HUD zone={} decoded={} held={}", w.pos_zone, current.is_some(), holding);
    }
    let img = if holding { w.tlmap.mini_last.1.as_ref().map(|i| i.0.clone()) } else { current };
    let tex = img.as_ref().map(|i| super::extras::map_texture(m, p.ctx, i));
    let d = [170.0, 210.0, 250.0][w.tlmap_size.min(2) as usize];
    let turn = if w.tlmap_north { 0.0 } else { -camera_heading(w) };
    // A seamless crossing (client/seamless.rs): the old zone's map fades out over MINI_FADE as the new one fades in,
    // turned and placed so its ground lies where the new map's does.
    let now = p.ctx.input(|i| i.time);
    if !holding && w.pos_zone != w.tlmap.mini_last.0 {
        w.tlmap.mini_fade = match (crate::client::seamless::recent(w.pos_zone, 1.0), w.tlmap.mini_last.1.take()) {
            (Some(c), Some((old, os))) if c.from == w.tlmap.mini_last.0 => Some((old, os, c.xf.inverse(), now)),
            _ => None,
        };
        w.tlmap.mini_last = (w.pos_zone, None);
    }
    // Until the new zone's map is in, the overlay still hands back the old one: not drawn as the new zone's (it turned
    // with the new zone's bearings before the fade).
    let img = img.filter(|i| w.tlmap.mini_fade.as_ref().is_none_or(|f| f.0.name != i.name));
    let tex = if img.is_some() { tex } else { None };
    let s = scale_of(img.as_ref());
    let me = if holding { w.tlmap.bridge_centre } else { map_px(s, w.pos.x, w.pos.z) };
    if let Some(i) = img.as_ref() {
        w.tlmap.bridge_centre = me;
        w.tlmap.mini_last.1 = Some((i.clone(), s));
    }
    let fade_k = w.tlmap.mini_fade.as_ref().map(|f| ((now - f.3) as f32 / MINI_FADE).clamp(0.0, 1.0));
    if fade_k.is_some_and(|k| k >= 1.0) {
        w.tlmap.mini_fade = None;
    }
    let old_map = w.tlmap.mini_fade.as_ref().map(|(oi, os, to_old, _)| {
        let p_old = to_old.transform_point3(w.pos);
        let c = super::super::App::camera(w);
        let (f_new, f_old) = (c.target - c.eye, to_old.transform_vector3(c.target - c.eye));
        let (h_new, h_old) = (f_new.x.atan2(f_new.z), f_old.x.atan2(f_old.z));
        // North up: the old map stays as it was (north up), not turned by the crossing (it snapped round 30 degrees
        // before fading). Turning with the camera: the bearing it had in its own zone.
        let oturn = if w.tlmap_north { 0.0 } else { turn + h_new - h_old };
        (oi.clone(), *os, map_px(*os, p_old.x, p_old.z), oturn)
    });
    let old_tex = old_map.as_ref().map(|o| super::extras::map_texture(m, p.ctx, &o.0));
    // The HUD animation is independent of the short scene push. Before
    // acknowledgement the destination comes from the warmed page.
    if w.tlmap.bridge_fade.as_ref().is_some_and(|f|
        (w.pos_zone == f.from && w.warp.is_none()) || f.start.elapsed().as_secs_f32() >= MINI_FADE)
    {
        w.tlmap.bridge_fade = None;
    }
    let bridge_maps = w.tlmap.bridge_fade.as_ref().and_then(|f| {
        let arrived = w.pos_zone == f.to;
        let next = if arrived {
            if holding { return None; }
            img.clone()?
        } else {
            w.tlmap.bridge_page.as_mut().filter(|o| o.zone == f.to)?.modern_image().filter(|i| i.marker)?
        };
        let delta = w.pos - if arrived { f.landing } else { f.line };
        let src = f.line + delta;
        let dst = f.landing + delta;
        let t = (f.start.elapsed().as_secs_f32() / MINI_FADE).min(1.0);
        let k = t * t * (3.0 - 2.0 * t);
        let a = super::extras::map_texture(m, p.ctx, &f.old.0);
        let b = super::extras::map_texture(m, p.ctx, &next);
        let dst_px = map_px(scale_of(Some(&next)), dst.x, dst.z);
        Some((a, f.old.0.clone(), map_px(f.old.1, src.x, src.z), b, next, dst_px, k))
    });
    let ds = dots(w, false);
    let trail: Vec<(f32, f32)> = w.tlmap.trail.iter().map(|t| (t.1, t.2)).collect();
    let wp = wp_target(w).map(|t| (t.0, t.1, t.2));
    // Timeless XI: the mission tracker's pin (modern/tlguide.rs), on the exit toward its zone from elsewhere.
    let mission = super::tlguide::pin(w);
    let mission_far = mission.as_ref().and_then(|m| m.exit_to).map(|z| zone_name(p, w, z));
    let party_away: Vec<(String, f32, f32)> = w
        .party
        .party()
        .skip(1)
        .filter_map(|mm| w.entities.get(&mm.id).map(|e| (mm.name.clone(), e.pos.x, e.pos.z)))
        .collect();
    let clock = clock_line(w);
    let zone = zone_name(p, w, w.pos_zone);
    let my_facing = facing(w);
    let t = p.ctx.input(|i| i.time) as f32;
    let span = w.tlmap.span;
    let mut wheel = 0.0;
    let mut north = None;
    let w_north = w.tlmap_north;
    p.framed(MINI, None, d + 24.0, "none", |ui| {
        let (r, resp) = ui.allocate_exact_size(vec2(d + 24.0, d + 60.0), Sense::click());
        let disc = Rect::from_center_size(pos2(r.center().x, r.min.y + 16.0 + d / 2.0), vec2(d, d));
        let c = disc.center();
        let rad = d / 2.0;
        let painter = ui.painter();
        // The frame: a dark disc, a bronze ring.
        painter.circle_filled(c, rad + 6.0, Color32::from_rgba_unmultiplied(14, 16, 22, 235));
        painter.circle_filled(c, rad, Color32::from_rgb(0x1c, 0x21, 0x1a));
        let zoom = d / span.max(20.0);
        let v = View { centre: c, at: me, zoom, turn };
        let opacity = w.map_opacity.clamp(0.2, 1.0);
        let k = fade_k.filter(|_| old_map.is_some()).map_or(1.0, |k| k * k * (3.0 - 2.0 * k));
        if let Some((a, old, src, b, new, dst, blend)) = bridge_maps.as_ref() {
            // Source-over compositing: keep the combined opacity steady.
            let top = opacity * blend;
            let bottom = (opacity - top) / (1.0 - top).max(1e-6);
            paint_image(painter, *a, old, &View { centre: c, at: *src, zoom, turn }, disc, true, bottom);
            paint_image(painter, *b, new, &View { centre: c, at: *dst, zoom, turn }, disc, true, top);
        } else {
            if let (Some(tex), Some((oi, _, at, oturn))) = (old_tex, old_map.as_ref()) {
                let ov = View { centre: c, at: *at, zoom, turn: *oturn };
                paint_image(painter, tex, oi, &ov, disc, true, opacity * (1.0 - k));
            }
            if let (Some(tex), Some(img)) = (tex, img.as_ref()) {
                paint_image(painter, tex, img, &v, disc, true, opacity * k);
            }
        }
        let clip = painter.with_clip_rect(disc);
        let inside = |q: Pos2| (q - c).length() <= rad - 4.0;
        // The trail.
        for (k, (x, z)) in trail.iter().enumerate() {
            let q = v.to_screen(map_px(s, *x, *z).0, map_px(s, *x, *z).1);
            if inside(q) {
                // Older dots fainter and smaller.
                let f = (k + 1) as f32 / trail.len().max(1) as f32;
                clip.circle_filled(q, 1.4 + 1.2 * f, Color32::from_white_alpha((70.0 + 110.0 * f) as u8));
            }
        }
        // The dots.
        for dt in &ds {
            let (mx, my) = map_px(s, dt.x, dt.z);
            let q = v.to_screen(mx, my);
            if !inside(q) {
                continue;
            }
            if dt.pulse {
                let k = 0.5 + 0.5 * (t * 5.0).sin();
                clip.circle_filled(q, dt.size + 3.0 * k, dt.colour.gamma_multiply(0.25));
            }
            if dt.pin {
                clip.circle_stroke(q, dt.size + 2.0, Stroke::new(1.5, Color32::from_white_alpha(200)));
            }
            clip.circle_filled(q, dt.size, dt.colour);
            clip.circle_stroke(q, dt.size, Stroke::new(1.0, Color32::from_black_alpha(160)));
            if dt.ring {
                clip.circle_stroke(q, dt.size + 3.0, Stroke::new(1.5, GOLD));
            }
            if dt.star {
                clip.text(q + vec2(0.0, -dt.size - 5.0), Align2::CENTER_CENTER, "★", FontId::proportional(10.0), GOLD);
            }
        }
        // Off the rim: the party and the waypoint, with how far.
        let rim = |label: String, x: f32, z: f32, colour: Color32| {
            let (mx, my) = map_px(s, x, z);
            let q = v.to_screen(mx, my);
            if inside(q) {
                if label.starts_with('⚑') {
                    flag(&clip, q, 14.0, colour);
                }
                if label.starts_with('◆') {
                    super::tlguide::mark(&clip, q, 6.0);
                }
                return;
            }
            let dir = (q - c).normalized();
            let at = c + dir * (rad - 10.0);
            let ang = dir.y.atan2(dir.x);
            arrow(painter, at, ang, 6.0, colour);
            let dist = ((x - w.pos.x).powi(2) + (z - w.pos.z).powi(2)).sqrt();
            let text = format!("{} {}", label.trim_start_matches(['⚑', '◆']).trim(), dist.round() as i32);
            let lp = at - dir * 16.0;
            painter.text(lp, Align2::CENTER_CENTER, text, FontId::proportional(10.0), colour);
        };
        for (name, x, z) in &party_away {
            rim(name.clone(), *x, *z, PARTY);
        }
        if let Some((_, x, z)) = wp
            && !mission.as_ref().is_some_and(|pin| {
                let screen = |x, z| { let (px,py) = map_px(s, x, z); v.to_screen(px, py) };
                let a = screen(x, z);
                let b = screen(pin.x, pin.z);
                a.distance(b) < 8. || (!inside(a) && !inside(b)
                    && (a-c).normalized().dot((b-c).normalized()) > 0.94)
            })
        {
            rim("⚑ Waypoint".into(), x, z, GOLD);
        }
        if let Some(pin) = &mission {
            // In another zone: the exit toward it, named ("Mission ▸ Metalworks").
            let label = match &mission_far {
                Some(zn) => format!("◆ Mission ▸ {zn}"),
                None => "◆ Mission".into(),
            };
            rim(label, pin.x, pin.z, super::tlguide::PIN);
        }
        // Us: the arrow by our facing on the turned map (the facing is a screen angle on a north-up map, as extras::arrow_in).
        let ang = my_facing + turn;
        arrow(painter, c, ang, 8.0, ME);
        painter.circle_stroke(c, rad, Stroke::new(1.5, Color32::from_rgb(0x5a, 0x4a, 0x32)));
        // North on the rim: a badge with a point outward; a click locks north on top or turns with us.
        let up = vec2((-PI / 2.0 + turn).cos(), (-PI / 2.0 + turn).sin());
        let n = c + up * rad;
        let n_resp = ui.interact(Rect::from_center_size(n, vec2(22.0, 22.0)), egui::Id::unique("tl_minimap north"), Sense::click());
        let lit = n_resp.hovered();
        let side = vec2(-up.y, up.x);
        let tip = n + up * 13.0;
        painter.add(egui::Shape::convex_polygon(
            vec![tip, n + up * 6.0 + side * 5.0, n + up * 6.0 - side * 5.0],
            Color32::from_rgb(0xe0, 0x5a, 0x4a),
            Stroke::new(1.0, Color32::from_black_alpha(180)),
        ));
        painter.circle_filled(n, 9.0, Color32::from_rgb(0x12, 0x15, 0x1c));
        painter.circle_stroke(n, 9.0, Stroke::new(if lit { 2.0 } else { 1.4 }, GOLD));
        painter.text(n + vec2(0.0, 0.5), Align2::CENTER_CENTER, "N", strong(11.5), if lit { Color32::WHITE } else { GOLD });
        if n_resp.clicked() {
            north = Some(());
        }
        if lit {
            let (now, other) = if w_north { ("North stays on top", "Click: turn with the camera") } else { ("Turns with the camera", "Click: north on top") };
            m.tip(ui, n_resp.rect, now, other);
        }
        // The zone over it, the clock under it.
        let label = |y: f32, text: &str, colour: Color32| {
            if text.is_empty() {
                return;
            }
            let g = painter.layout_no_wrap(text.to_string(), FontId::proportional(11.0), colour);
            let br = Rect::from_center_size(pos2(c.x, y), g.size() + vec2(14.0, 4.0));
            painter.rect_filled(br, 9.0, Color32::from_rgb(0x12, 0x15, 0x1c));
            painter.rect_stroke(
                br,
                9.0,
                Stroke::new(1.0, Color32::from_rgb(0x3a, 0x32, 0x26)),
                egui::StrokeKind::Inside,
            );
            painter.galley(br.min + vec2(7.0, 2.0), g, colour);
        };
        // Under the disc, clear of north: the zone, then the clock.
        label(disc.max.y + 12.0, &zone, Color32::from_rgb(0xef, 0xe6, 0xd2));
        label(disc.max.y + 30.0, &clock, Color32::from_rgb(0xc7, 0xcd, 0xdb));
        let over: Vec<&Dot> = resp
            .hover_pos()
            .map(|hp| {
                under(&ds, hp, |dt| {
                    let (mx, my) = map_px(s, dt.x, dt.z);
                    v.to_screen(mx, my)
                })
            })
            .unwrap_or_default();
        if resp.hovered() {
            wheel = ui.input(|i| i.smooth_scroll_delta.y);
        }
        // The nearest dot under the pointer, named on the map.
        if let Some(dt) = over.first() {
            let (mx, my) = map_px(s, dt.x, dt.z);
            found_label(ui.painter(), v.to_screen(mx, my), &dt.name, None);
        }
    });
    if wheel != 0.0 {
        let k = (1.0 - wheel / 400.0).clamp(0.7, 1.4);
        w.tlmap.span = (w.tlmap.span * k).clamp(40.0, 512.0);
    }
    if north.is_some() {
        w.tlmap_north = !w.tlmap_north;
        w.tlmap_save = true;
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The full map.

pub fn open_full(w: &mut World) {
    if w.tlmap.full.is_none() {
        w.tlmap.full = Some(Full { guided: false, search: String::new(), typing: false, peek: None, page_move:0, zoom: 1.2, centre: None });
        w.tlmap.asked = None;
        w.sounds.push(Se::Select as u32);
    }
}

pub(crate) fn open_mission(w: &mut World) {
    open_full(w);
    if let Some(f) = w.tlmap.full.as_mut() {
        f.guided = true;
        f.peek = None;
        f.search.clear();
        f.typing = false;
        f.centre = None;
    }
}

// The visible span is 256 / zoom in map pixels. Keep both endpoints clear of
// the search field at the top and the controls along the bottom.
fn mission_view(me: (f32, f32), pin: (f32, f32)) -> (f32, (f32, f32)) {
    let span = (me.0 - pin.0).abs().max((me.1 - pin.1).abs()).max(1.0);
    ((160.0 / span).min(1.2), ((me.0 + pin.0) * 0.5, (me.1 + pin.1) * 0.5))
}

fn bearing(dx: f32, dz: f32) -> String {
    let distance = dx.hypot(dz);
    if distance < 3.0 {
        return "You’re here".into();
    }
    let i = (dx.atan2(dz) / (TAU / 8.0)).round() as i32;
    let direction = ["North", "Northeast", "East", "Southeast", "South", "Southwest", "West", "Northwest"][i.rem_euclid(8) as usize];
    format!("{direction} · {distance:.0} yalms away")
}

pub fn close_full(w: &mut World) {
    if w.tlmap.full.take().is_some() {
        w.tlmap.book.back();
        w.sounds.push(Se::Cancel as u32);
    }
}

pub fn toggle_full(w: &mut World) {
    if w.tlmap.full.is_some() { close_full(w) } else { open_full(w) }
}

/// The full map takes no keys of its own but Escape (closes it) and Ctrl+F (starts the search); the search box takes
/// the keys only while it is typing (clicked, or Ctrl+F), so movement and chat keep working with the map open.
pub fn takes_keys(w: &World) -> bool {
    (w.tlmap.full.is_some() || w.tlmap.book.open) && !w.typing && w.prompt.is_none() && w.confirm.is_none() && !event::active(w)
}

/// The search box is typing.
pub fn search_typing(w: &World) -> bool {
    takes_keys(w) && ((w.tlmap.book.open && w.tlmap.book.typing) || w.tlmap.full.as_ref().is_some_and(|f| f.typing))
}

/// The full map's keys this frame; true: they were its own (the game's keys are cleared for the frame).
pub fn events(w: &mut World, events: &[egui::Event]) -> bool {
    if !takes_keys(w) {
        return false;
    }
    if w.tlmap.book.open {
        return super::field_journal::events(w, events);
    }
    let Some(f) = w.tlmap.full.as_mut() else { return false };
    if f.peek.is_some() && w.tlmap.book.return_to_book {
        for event in events {
            if let egui::Event::Key {key,pressed:true,repeat:false,modifiers,..}=event {
                f.page_move=match key {
                    egui::Key::Tab if modifiers.shift => -1,
                    egui::Key::ArrowLeft => -1,
                    egui::Key::Tab | egui::Key::ArrowRight => 1,
                    _=>continue,
                };
                return true;
            }
        }
    }
    match full_keys(f, events) {
        Keys::Game => false,
        Keys::Taken => true,
        Keys::Close => {
            close_full(w);
            true
        }
    }
}

#[derive(Debug, PartialEq)]
enum Keys {
    /// The keys stay the game's (movement, chat, the map key).
    Game,
    /// The map's own: the search typing, or Ctrl+F starting it.
    Taken,
    /// Escape with nothing being typed: the map closes.
    Close,
}

/// The keys' meaning for the full map; the search changed as typed.
fn full_keys(f: &mut Full, events: &[egui::Event]) -> Keys {
    if !f.typing {
        for e in events {
            match e {
                egui::Event::Key { key: egui::Key::Escape, pressed: true, .. } => return Keys::Close,
                egui::Event::Key { key: egui::Key::F, pressed: true, modifiers, .. }
                    if modifiers.command && !modifiers.alt =>
                {
                    f.typing = true;
                    return Keys::Taken;
                }
                _ => {}
            }
        }
        return Keys::Game;
    }
    for e in events {
        match e {
            egui::Event::Text(t) | egui::Event::Paste(t) => f.search.push_str(t),
            // Escape clears what's typed, then stops typing (a second Escape closes the map); Enter stops typing and
            // keeps the search.
            egui::Event::Key { key: egui::Key::Escape, pressed: true, .. } => {
                if f.search.is_empty() {
                    f.typing = false;
                } else {
                    f.search.clear();
                }
            }
            egui::Event::Key { key: egui::Key::Enter, pressed: true, .. } => f.typing = false,
            egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => {
                f.search.pop();
            }
            _ => {}
        }
    }
    Keys::Taken
}

const PLACEHOLDER: &str = "Search (NPC, Monster, etc.)  ·  click or Ctrl+F";

/// What the full map was asked this frame.
#[derive(Default)]
struct FullActs {
    peek: Option<u16>,
    unpeek: bool,
    waypoint: Option<(f32, f32, bool)>,
    clear_wp: bool,
    share: bool,
    layer: Option<u32>,
    zoom: Option<f32>,
    pan: Option<Vec2>,
    recentre: bool,
    /// The search box was clicked (true) or the map elsewhere (false).
    typing: Option<bool>,
}

use super::super::padnav::{PadClick,Panel::Map as MapPanel, map_input};

fn pad_map(ui:&egui::Ui,w:&World,painter:&egui::Painter,area:Rect,v:&View,zoom:f32,acts:&mut FullActs,peek:bool) {
    let input=map_input(ui.ctx());
    if input.pan!=Vec2::ZERO {acts.pan=Some(input.pan/v.zoom);}
    if input.zoom!=0. {acts.zoom=Some((zoom*input.zoom.exp()).clamp(0.5,6.));}
    if input.center {acts.recentre=true;}
    let n=super::super::timeless::padx::names(w);
    let (a,b)=if w.pad_cfg.swap {(n.b,n.a)}else{(n.a,n.b)};
    if !input.tools {
        let c=area.center();
        for (width,color) in [(3.,Color32::BLACK),(1.4,Color32::WHITE)] {
            painter.circle_stroke(c,7.,Stroke::new(width,color));
        }
        painter.circle_filled(c,1.6,Color32::WHITE);
    }
    let help=if input.tools {
        format!("D-pad Select   {a} Choose   {b} Map")
    } else {
        let extra=if peek {format!("{}/{} Floors",n.lb,n.rb)} else {format!("{} Find",n.y)};
        format!("Pan • D-pad   {}/{} Zoom   {} Layers   {a} Pin   {extra}",n.lt,n.rt,n.x)
    };
    help_strip(painter,area,&help);
}

fn pad_section(ui:&mut egui::Ui,title:&str,body:impl FnOnce(&mut egui::Ui)) {
    let key=ui.make_persistent_id(("map group",title));
    let open=ui.data(|d|d.get_temp::<bool>(key).unwrap_or(false));
    if ui.selectable_label(open,format!("{} {title}",if open {"▾"}else{"▸"})).pad_click(MapPanel) {
        ui.data_mut(|d|d.insert_temp(key,!open));
    }
    if open {body(ui);}
}

fn draw_peek(p: &mut Panels, w: &mut World) {
    let delta=w.tlmap.full.as_mut().map_or(0,|f|std::mem::take(&mut f.page_move));
    let m = p.m;
    let Some((zone, img)) = w.tlmap.full.as_mut().and_then(|f| f.peek.as_mut()).map(|(z, o)| (*z, o.modern_image())) else {
        return;
    };
    let Some(full) = w.tlmap.full.as_ref() else { return };
    let tex = img.as_ref().map(|i| super::extras::map_texture(m, p.ctx, i));
    let centre = full.centre.unwrap_or_else(|| {
        img.as_ref().map_or((0.0, 0.0), |i| (i.region.ox as f32 + 256.0, i.region.oy as f32 + 256.0))
    });
    let zoom = full.zoom;
    let name = zone_name(p, w, zone);
    let here = zone_name(p, w, w.pos_zone);
    let pages=p.gu.map(|gu|super::field_journal::pages(gu.map_regions(),zone)).unwrap_or_default();
    let mut page_request=None;
    if delta!=0 && pages.len()>1 && let Some(i)=pages.iter().position(|r|img.as_ref().is_some_and(|im|im.region.file_id()==r.file_id())) {
        page_request=Some(pages[(i as isize+delta).rem_euclid(pages.len() as isize) as usize]);
    }
    let wp = w.tlmap.waypoint.filter(|t| t.0 == zone);
    let wp_grid = w.tlmap.wp_grid.clone();
    let grid_of = |x: f32, z: f32| -> String {
        img.as_ref().map_or(String::new(), |i| {
            let (px, py) = i.region.px(x, z);
            i.region.grid(px, py)
        })
    };
    let mut book_tab = None;
    let mut acts = FullActs::default();
    let title = Title { icon: Some("icons/map"), text: &name, note: None, name: false };
    let rect=p.ctx.content_rect();
    let side=(rect.height()*0.66).min(rect.width()-320.).clamp(240.,680.);
    p.panel_closable(FULL, Some(title), side+270., |ui| {

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let (area, resp) = ui.allocate_exact_size(vec2(side, side), Sense::click_and_drag());
            let painter = ui.painter().with_clip_rect(area);
            painter.rect_filled(area, 6.0, Color32::from_rgb(0x1c, 0x21, 0x1a));
            let v = View { centre: area.center(), at: centre, zoom: zoom * side / 512.0 * 2.0, turn: 0.0 };
            match (tex, img.as_ref()) {
                (Some(tex), Some(img)) => paint_image(&painter, tex, img, &v, area, false, 1.0),
                _ => {
                    painter.text(area.center(), Align2::CENTER_CENTER, "You don't have this map.", FontId::proportional(13.0), Color32::from_rgb(0x9a, 0xa3, 0xb5));
                }
            }
            painter.rect_stroke(area, 6.0, Stroke::new(1.0, Color32::from_rgb(0x3a, 0x32, 0x26)), egui::StrokeKind::Inside);
            if resp.hovered() {
                let wheel = ui.input(|i| i.smooth_scroll_delta.y);
                if wheel != 0.0 {
                    acts.zoom = Some((zoom * (1.0 + wheel / 300.0)).clamp(0.5, 6.0));
                }
            }
            if resp.dragged() && resp.drag_delta().length() > 0.0 {
                acts.pan = Some(-resp.drag_delta() / v.zoom);
            }
            // A waypoint here too: click sets it (Shift shares it), right-click clears it.
            let s = scale_of(img.as_ref());
            if img.is_some()
                && let Some(h) = if map_input(ui.ctx()).place {Some(area.center())} else {resp.interact_pointer_pos().filter(|_|resp.clicked())}
            {
                let (mx, my) = v.to_map(h);
                let (x, z) = world_of(s, mx, my);
                acts.waypoint = Some((x, z, !map_input(ui.ctx()).place && ui.input(|i| i.modifiers.shift)));
            }
            if resp.secondary_clicked() {
                acts.clear_wp = true;
            }
            let mut journal_labels: Vec<Rect> = Vec::new();
            for (x, z, title) in super::field_journal::pins(w, zone) {
                if let Some(k)=super::field_journal::objective_key(zone,x,z)
                    && !img.as_ref().is_some_and(|im|im.region.key==k) {continue;}
                if !img.as_ref().is_some_and(|im|super::super::map::Region::grid_at(std::slice::from_ref(&im.region),zone,x,z).is_some()){continue;}
                let (mx, my) = map_px(s, x, z);
                let q = v.to_screen(mx, my);
                flag(&painter, q, 18.0, super::tlguide::PIN);
                if area.contains(q) {
                    let label=painter.layout_no_wrap(title,FontId::proportional(16.),Color32::WHITE);
                    let pos=pos2((q.x+9.).min(area.right()-label.size().x-6.).max(area.left()+6.),(q.y-32.).max(area.top()+4.));
                    let Some(pos)=[0.,1.,-1.,2.,-2.].into_iter().map(|dy|pos+vec2(0.,dy*(label.size().y+8.))).find(|candidate|{
                        let r=Rect::from_min_size(*candidate,label.size()).expand(3.);
                        area.contains_rect(r) && !journal_labels.iter().any(|a|a.intersects(r))
                    }) else { continue };
                    let r=Rect::from_min_size(pos,label.size()).expand(3.);
                    journal_labels.push(r);
                    painter.rect_filled(r,2.,Color32::from_black_alpha(210));
                    painter.galley(pos,label,Color32::WHITE);
                }
            }
            if let Some((_, x, z)) = wp {
                let (mx, my) = map_px(s, x, z);
                let q = v.to_screen(mx, my);
                flag(&painter, q, 20.0, GOLD);
                painter.text(q + vec2(9.0, -14.0), Align2::LEFT_CENTER, "Waypoint", FontId::proportional(11.0), GOLD);
            }
            if w.padx.used {pad_map(ui,w,&painter,area,&v,zoom,&mut acts,true);} else { help_strip(&painter, area, "Click: waypoint · Shift-click: share to party · Right-click: clear"); }
            ui.vertical(|ui| {
                ui.set_width(250.0);
                ui.horizontal_wrapped(|ui| {
                    if small_button(ui, if w.tlmap.book.return_to_book { "◀ Back to Journal" } else { "Journal" }).pad_click(MapPanel) {
                            book_tab = Some(if w.tlmap.book.return_to_book {w.tlmap.book.saved_tab()} else {0});
                        }
                    if small_button(ui, "World Atlas").pad_click(MapPanel) { book_tab = Some(2); }
                });
                ui.label(egui::RichText::new("LOOKING AT").size(11.0).color(Color32::from_rgb(0xa9, 0x95, 0x72)));
                ui.label(egui::RichText::new(&name).size(14.0).color(Color32::WHITE));
                ui.add_space(10.0);
                if pages.len()>1 {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Map page");
                        for (i,r) in pages.iter().enumerate(){
                            let selected=img.as_ref().is_some_and(|im|im.region.file_id()==r.file_id());
                            if ui.selectable_label(selected,(i+1).to_string()).pad_click(MapPanel) && !selected { page_request=Some(*r); }
                        }
                    });
                    if w.tlmap.book.return_to_book {ui.weak("← → or LB/RB to change pages.");}
                    ui.weak("Floors can overlap. Check the page before placing a waypoint.");
                }
                if small_button(ui, &format!("◀ My location · {here}")).pad_click(MapPanel) {
                    acts.unpeek = true;
                }
                ui.add_space(12.0);
                ui.label(egui::RichText::new("WAYPOINT").size(11.0).color(Color32::from_rgb(0xa9, 0x95, 0x72)));
                if wp.is_some() {
                    ui.label(egui::RichText::new(format!("{name} ({wp_grid})")).size(13.0).color(Color32::from_rgb(0xc7, 0xcd, 0xdb)));
                    ui.horizontal(|ui| {
                        if small_button(ui, "Share").pad_click(MapPanel) {
                            acts.share = true;
                        }
                        if small_button(ui, "Clear").pad_click(MapPanel) {
                            acts.clear_wp = true;
                        }
                    });
                } else {
                    ui.label(egui::RichText::new("Click the map to set one.").size(12.0).color(Color32::from_rgb(0x8d, 0x95, 0xa6)));
                }
            });
        });
    });
    if let Some(tab) = book_tab {
        close_full(w);
        if !w.tlmap.book.open || w.tlmap.book.saved_tab() != tab { w.tlmap.book.show(tab); }
        return;
    }
    if m.take_closed(FULL) {
        if m.back_target.borrow().as_deref()!=Some(FULL) { w.tlmap.book.cancel_children(); }
        close_full(w);
        return;
    }
    if let Some(f) = w.tlmap.full.as_mut() {
        if let Some(z) = acts.zoom {
            f.zoom = z;
        }
        if let Some(d) = acts.pan {
            f.centre = Some((centre.0 + d.x, centre.1 + d.y));
        }
        if let Some(page) = page_request {
            f.peek=Some((zone,Overlay::new(zone,Some(page),w.index.clone())));
            f.centre=None;
            f.zoom=0.5;
        }
        if acts.unpeek {
            (f.peek, f.centre) = (None, None);
            f.zoom=1.2;
            w.sounds.push(Se::Cancel as u32);
        }
    }
    if acts.clear_wp {
        w.tlmap.waypoint = None;
        w.sounds.push(Se::Cancel as u32);
    }
    if let Some((x, z, share)) = acts.waypoint {
        w.tlmap.waypoint = Some((zone, x, z));
        w.tlmap.wp_grid = grid_of(x, z);
        w.sounds.push(Se::Select as u32);
        acts.share |= share;
    }
    if acts.share {
        share_wp(p, w);
    }
}

pub(super) fn draw_full(p: &mut Panels, w: &mut World) {
    if w.tlmap.full.as_ref().is_some_and(|f| f.peek.is_some()) {
        return draw_peek(p, w);
    }
    if w.tlmap.full.is_some() && !map_here(w) {
        let m = p.m;
        let mut book_tab = None;
        let zone = zone_name(p, w, w.pos_zone);
        let title = Title { icon: Some("icons/map"), text: &zone, note: None, name: false };
        p.panel_closable(FULL, Some(title), 320.0, |ui| {
            if w.tlmap.book.return_to_book && ui.button("◀ Back to Journal").pad_click(MapPanel) {book_tab=Some(w.tlmap.book.saved_tab());}
            if ui.button("World Atlas").pad_click(MapPanel) { book_tab = Some(2); }
            ui.add_space(6.0);
            ui.label(egui::RichText::new("No map is available here.").size(m.theme.ui).color(Color32::from_rgb(0xc7, 0xcd, 0xdb)));
            ui.add_space(6.0);
        });
        if let Some(tab) = book_tab {
            close_full(w);
            if !w.tlmap.book.open || w.tlmap.book.saved_tab()!=tab {w.tlmap.book.show(tab);}
            return;
        }
        if m.take_closed(FULL) {
            if m.back_target.borrow().as_deref()!=Some(FULL) { w.tlmap.book.cancel_children(); }
            close_full(w);
        }
        return;
    }
    let Some(full) = w.tlmap.full.as_ref() else { return };
    if !super::timeless_now() {
        return;
    }
    let m = p.m;
    let img = w.tlmap.overlay.as_mut().and_then(|o| o.modern_image());
    let tex = img.as_ref().map(|i| super::extras::map_texture(m, p.ctx, i));
    let marker = img.as_ref().is_some_and(|i| i.marker);
    let s = scale_of(img.as_ref());
    let me = map_px(s, w.pos.x, w.pos.z);
    let (zoom, centre, search, typing) = (full.zoom, full.centre.unwrap_or(me), full.search.clone(), full.typing);
    let layers = w.tlmap.layers;
    let zone = zone_name(p, w, w.pos_zone);
    let ds = dots(w, true);
    let nms: Vec<Nm> = if w.tlmap.feed_zone == w.pos_zone { w.tlmap.nms.clone() } else { Vec::new() };
    let mut points: Vec<Point> = if w.tlmap.feed_zone == w.pos_zone { w.tlmap.points.clone() } else { Vec::new() };
    seen_points(w, &mut points);
    let trail: Vec<(f32, f32)> = w.tlmap.trail.iter().map(|t| (t.1, t.2)).collect();
    let wp_via = wp_target(w).and_then(|t| t.3);
    let wp = wp_target(w).map(|t| (t.0, t.1, t.2));
    let wp_far = w.tlmap.waypoint.filter(|t| t.0 != w.pos_zone).map(|t| zone_name(p, w, t.0));
    let mission = super::tlguide::pin(w);
    let mission_far = mission.as_ref().and_then(|m| m.exit_to).map(|z| zone_name(p, w, z));
    let mut layer_values = w.tlmap.book.values();
    let guided = full.guided && mission.is_some();
    let (zoom, centre) = match mission.filter(|_| guided && full.centre.is_none()) {
        Some(pin) => mission_view(me, map_px(s, pin.x, pin.z)),
        None => (zoom, centre),
    };
    let wp_set_grid = w.tlmap.wp_grid.clone();
    let my_facing = facing(w);
    // The zone's exits: its zone lines (the zone's RID boxes named z...).
    let exits: Vec<(f32, f32, Option<u16>, String)> = w
        .zone_lines
        .iter()
        .map(|r| {
            let to = destination(w.pos_zone, &r.name);
            (r.pos[0], r.pos[2], to, to.map(|z| zone_name(p, w, z)).unwrap_or_default())
        })
        .collect();
    let party: Vec<(String, u8, u16, bool)> = w
        .party
        .party()
        .skip(1)
        .map(|mm| (mm.name.clone(), mm.hpp, mm.zone, mm.zone == 0 || mm.zone == w.pos_zone))
        .collect();
    let zone_names: Vec<String> =
        party.iter().map(|(_, _, z, here)| if *here { "here".into() } else { zone_name(p, w, *z) }).collect();
    let grid_of = |x: f32, z: f32| -> String {
        img.as_ref().map_or(String::new(), |i| {
            let (px, py) = i.region.px(x, z);
            i.region.grid(px, py)
        })
    };
    let directions = mission.filter(|_| guided).and_then(|pin| {
        let step = super::tlguide::mapped(w)?;
        let name = if step.log >= 250 { step.number.as_str() } else { super::tlguide::guard(step).unwrap_or("Mission objective") };
        let target = zone_name(p, w, step.zone);
        let grid = grid_of(pin.x, pin.z);
        let distance = bearing(pin.x - w.pos.x, pin.z - w.pos.z);
        if let Some(next) = &mission_far {
            let then = walking_route(w.pos_zone, step.zone).unwrap_or_default().into_iter()
                .skip(1).map(|z| zone_name(p, w, z)).collect::<Vec<_>>().join(" → ");
            let sq = super::tlguide::grid(p, step).unwrap_or_default();
            let end = format!("{name} · {target} {sq}");
            Some((format!("Exit to {next} {grid}"), distance, then, end))
        } else {
            Some((format!("{name} {grid}"), distance, String::new(), step.text.clone()))
        }
    });
    let wp_grid = if wp_far.is_some() { wp_set_grid.clone() } else { wp.map(|(_, x, z)| grid_of(x, z)).unwrap_or_default() };
    let wp_dist = wp.map(|(_, x, z)| ((x - w.pos.x).powi(2) + (z - w.pos.z).powi(2)).sqrt()).unwrap_or(0.0);
    let q = search.trim().to_lowercase();
    // A name found by how it starts ("d" finds Dabih, not Goodal).
    let hit = |name: &str| !q.is_empty() && name.trim().to_lowercase().starts_with(&q);
    // The Monsters / NPCs / Players filters; a search hit shows whatever its filter.
    let hidden = |d: &Dot| match d.kind {
        _ if d.pin => false,
        2 => layers & L_NO_MOBS != 0,
        1 => layers & L_NO_NPCS != 0,
        _ => layers & L_NO_PCS != 0,
    };
    let ds: Vec<Dot> = ds.into_iter().filter(|d| !hidden(d) || hit(&d.name)).collect();
    let t = p.ctx.input(|i| i.time) as f32;
    let mut book_tab = None;
    let mut acts = FullActs::default();
    let title = Title { icon: Some("icons/map"), text: &zone, note: None, name: false };
    let rect=p.ctx.content_rect();
    let side=(rect.height()*0.66).min(rect.width()-320.).clamp(240.,680.);
    p.panel_closable(FULL, Some(title), side+270., |ui| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;

            let (area, resp) = ui.allocate_exact_size(vec2(side, side), Sense::click_and_drag());
            let painter = ui.painter().with_clip_rect(area);
            painter.rect_filled(area, 6.0, Color32::from_rgb(0x1c, 0x21, 0x1a));
            let v = View { centre: area.center(), at: centre, zoom: zoom * side / 512.0 * 2.0, turn: 0.0 };
            if let (Some(tex), Some(img)) = (tex, img.as_ref()) {
                paint_image(&painter, tex, img, &v, area, false, 1.0);
            }
            if !marker {
                painter.text(
                    area.center() + vec2(0.0, -side * 0.42),
                    Align2::CENTER_CENTER,
                    "No map for this area: what's near shows",
                    FontId::proportional(12.0),
                    Color32::from_rgb(0x9a, 0xa3, 0xb5),
                );
            }
            let at = |x: f32, z: f32| {
                let (mx, my) = map_px(s, x, z);
                v.to_screen(mx, my)
            };
            // NM spawn areas.
            if layers & L_NMS != 0 {
                for n in &nms {
                    let q = at(n.x, n.z);
                    let r = (20.0 * s * v.zoom).max(14.0);
                    let (status, col) = n.label();
                    painter.circle_filled(q, r, col.gamma_multiply(0.14));
                    dashed_circle(&painter, q, r, Color32::from_black_alpha(150), 4.0);
                    dashed_circle(&painter, q, r, col, 2.2);
                    let lit = hit(&n.name);
                    // The name and status on a small dark plate under the circle, readable on the parchment.
                    let g1 = painter.layout_no_wrap(n.name.clone(), strong(12.0), if lit { GOLD } else { col.lerp_to_gamma(Color32::WHITE, 0.35) });
                    let g2 = painter.layout_no_wrap(status, FontId::proportional(11.0), Color32::from_rgb(0xd7, 0xdb, 0xe4));
                    let pw = g1.size().x.max(g2.size().x) + 12.0;
                    let plate = Rect::from_min_size(pos2(q.x - pw / 2.0, q.y + r + 3.0), vec2(pw, g1.size().y + g2.size().y + 6.0));
                    painter.rect_filled(plate, 4.0, Color32::from_rgba_unmultiplied(0x12, 0x15, 0x1c, 200));
                    painter.rect_stroke(plate, 4.0, Stroke::new(1.0, col.gamma_multiply(0.6)), egui::StrokeKind::Inside);
                    let (h1, w1, w2) = (g1.size().y, g1.size().x, g2.size().x);
                    painter.galley(pos2(q.x - w1 / 2.0, plate.min.y + 3.0), g1, Color32::WHITE);
                    painter.galley(pos2(q.x - w2 / 2.0, plate.min.y + 3.0 + h1), g2, Color32::WHITE);
                    if lit {
                        painter.circle_stroke(q, r + 5.0, Stroke::new(2.0, GOLD));
                    }
                }
            }
            // Points.
            for pt in &points {
                let bit = match pt.kind {
                    'H' => L_HOME,
                    'S' => L_GUIDES,
                    _ => L_GATHER,
                };
                let name = point_name(pt.kind);
                let lit = hit(name);
                if layers & bit == 0 && !lit {
                    continue;
                }
                let q = at(pt.x, pt.z);
                let col = match pt.kind {
                    'H' => Color32::from_rgb(0x8f, 0xd3, 0xff),
                    'S' => Color32::from_rgb(0xc7, 0xcd, 0xdb),
                    _ => Color32::from_rgb(0xb3, 0x8c, 0xff),
                };
                let r = Rect::from_center_size(q, vec2(10.0, 10.0));
                painter.rect_filled(r, 2.0, col);
                painter.rect_stroke(
                    r,
                    2.0,
                    Stroke::new(1.0, Color32::from_black_alpha(200)),
                    egui::StrokeKind::Outside,
                );
                if lit {
                    found_label(&painter, q, name, Some(t));
                }
                if !lit && resp.hover_pos().is_some_and(|h| r.expand(4.0).contains(h)) {
                    found_label(&painter, q, name, None);
                }
            }
            // The trail.
            if layers & L_TRAIL != 0 {
                for (k, (x, z)) in trail.iter().enumerate() {
                    let f = (k + 1) as f32 / trail.len().max(1) as f32;
                    let q = at(*x, *z);
                    painter.circle_filled(q, 2.4 + 1.6 * f, Color32::from_black_alpha((40.0 + 60.0 * f) as u8));
                    painter.circle_filled(q, 1.6 + 1.4 * f, Color32::from_white_alpha((90.0 + 120.0 * f) as u8));
                }
            }
            // The exits: a gold chevron where a zone line is.
            if layers & L_EXITS != 0 {
                for (x, z, to, name) in &exits {
                    let q = at(*x, *z);
                    let col = Color32::from_rgb(0xe2, 0xb9, 0x55);
                    painter.circle_filled(q, 7.0, Color32::from_rgba_unmultiplied(18, 21, 28, 220));
                    painter.circle_stroke(q, 7.0, Stroke::new(1.5, col));
                    painter.text(q, Align2::CENTER_CENTER, "»", FontId::proportional(12.0), col);
                    if !name.is_empty() && v.zoom > 1.5 {
                        painter.text(q + vec2(10.0, 0.0), Align2::LEFT_CENTER, name, FontId::proportional(11.0), col.gamma_multiply(0.9));
                    }
                    let pad_near=map_input(ui.ctx()).place && (area.center()-q).length()<10.;
                    let near = pad_near || resp.hover_pos().is_some_and(|h| (h - q).length() < 9.0);
                    if near {
                        found_label(&painter, q, if name.is_empty() { "Zone exit" } else { name }, None);
                    }
                    if (pad_near || (near && resp.clicked()))
                        && let Some(z) = to
                    {
                        acts.peek = Some(*z);
                    }
                }
            }
            // The dots (RoE targets starred when that layer is on).
            for dt in &ds {
                let q = at(dt.x, dt.z);
                let lit = hit(&dt.name);
                if dt.pulse {
                    let k = 0.5 + 0.5 * (t * 5.0).sin();
                    painter.circle_filled(q, dt.size + 3.0 * k, dt.colour.gamma_multiply(0.25));
                }
                if dt.pin {
                    painter.circle_stroke(q, dt.size + 2.0, Stroke::new(1.5, Color32::from_white_alpha(200)));
                }
                painter.circle_filled(q, dt.size, dt.colour);
                painter.circle_stroke(q, dt.size, Stroke::new(1.0, Color32::from_black_alpha(160)));
                if dt.ring {
                    painter.circle_stroke(q, dt.size + 3.0, Stroke::new(1.5, GOLD));
                }
                if dt.star && layers & L_ROE != 0 {
                    painter.text(
                        q + vec2(0.0, -dt.size - 6.0),
                        Align2::CENTER_CENTER,
                        "★",
                        FontId::proportional(11.0),
                        GOLD,
                    );
                }
                if lit {
                    found_label(&painter, q, &dt.name, Some(t));
                }
            }
            // The nearest dot under the pointer, named on the map.
            if let Some(hp) = resp.hover_pos()
                && let Some(dt) = under(&ds, hp, |dt| at(dt.x, dt.z)).first()
                && !hit(&dt.name)
            {
                found_label(&painter, at(dt.x, dt.z), &dt.name, None);
            }
            if let Some((_, x, z)) = wp {
                let q = at(x, z);
                flag(&painter, q, 20.0, GOLD);
                // In another zone: the flag stands on the exit toward it.
                let label = match &wp_far {
                    Some(zn) if wp_via.is_some() => format!("Waypoint ▸ {zn}"),
                    _ => "Waypoint".to_string(),
                };
                painter.text(q + vec2(9.0, -14.0), Align2::LEFT_CENTER, label, FontId::proportional(11.0), GOLD);
            }
            let mut journal_labels: Vec<Rect> = Vec::new();
            for (x, z, title) in super::field_journal::pins(w, w.pos_zone) {
                if let Some(k)=super::field_journal::objective_key(w.pos_zone,x,z)
                    && w.ground.as_ref().is_some_and(|g|g.map_key(w.pos) as i8!=k) {continue;}
                let q = at(x, z);
                flag(&painter, q, 18.0, super::tlguide::PIN);
                if resp.hover_pos().is_some_and(|h| h.distance(q) < 22.0) {
                    if area.contains(q) {
                    let label=painter.layout_no_wrap(title,FontId::proportional(16.),Color32::WHITE);
                    let pos=pos2((q.x+9.).min(area.right()-label.size().x-6.).max(area.left()+6.),(q.y-32.).max(area.top()+4.));
                    let Some(pos)=[0.,1.,-1.,2.,-2.].into_iter().map(|dy|pos+vec2(0.,dy*(label.size().y+8.))).find(|candidate|{
                        let r=Rect::from_min_size(*candidate,label.size()).expand(3.);
                        area.contains_rect(r) && !journal_labels.iter().any(|a|a.intersects(r))
                    }) else { continue };
                    let r=Rect::from_min_size(pos,label.size()).expand(3.);
                    journal_labels.push(r);
                    painter.rect_filled(r,2.,Color32::from_black_alpha(210));
                    painter.galley(pos,label,Color32::WHITE);
                }
                }
            }
            // Paint above exit names, NPCs and personal waypoints. The bearing
            // describes the objective, never a suggested path through terrain.
            if let Some(pin) = &mission {
                let q = at(pin.x, pin.z);
                let ink = super::tlguide::PIN;
                if let Some((label, ..)) = &directions {
                    if area.contains(q) {
                        let bg = Color32::from_black_alpha(225);
                        painter.circle_filled(q, 12.0, bg);
                        super::tlguide::mark(&painter, q, 10.0);
                        let text = painter.layout_no_wrap(label.clone(), strong(14.0), ink);
                        let size = text.size() + vec2(14.0, 8.0);
                        let margin = (size.x * 0.5 + 4.0).min(area.width() * 0.5);
                        let x = q.x.clamp(area.left() + margin, area.right() - margin);
                        let below = q.y < area.top() + 84.0 ||
                            (q.y > at(w.pos.x, w.pos.z).y && q.y < area.bottom() - 80.0);
                        let y = q.y + if below { 29.0 } else { -29.0 };
                        let box_rect = Rect::from_center_size(pos2(x, y), size);
                        painter.rect_filled(box_rect, 2.0, bg);
                        painter.galley(box_rect.min + vec2(7.0, 4.0), text, ink);
                    }
                } else {
                    super::tlguide::mark(&painter, q, 8.0);
                    let kind = super::tlguide::mapped(w).filter(|s| s.log == 250)
                        .map(|s| s.number.as_str()).unwrap_or_else(|| w.tlmap.book.kind());
                    let label = mission_far.as_ref().map_or(kind.into(), |zn| format!("{kind} ▸ {zn}"));
                    painter.text(q + vec2(10.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(11.0), ink);
                }
            }
            arrow(&painter, at(w.pos.x, w.pos.z), my_facing, 9.0, ME);
            painter.rect_stroke(
                area,
                6.0,
                Stroke::new(1.0, Color32::from_rgb(0x3a, 0x32, 0x26)),
                egui::StrokeKind::Inside,
            );
            if w.padx.used {pad_map(ui,w,&painter,area,&v,zoom,&mut acts,false);} else { help_strip(&painter, area, "Click: waypoint · Shift-click: share to party · Right-click: clear · Drag: move · Wheel: zoom"); }
            // The search, over the map's top.
            // As wide as what it shows (never past the map).
            let wide = ui.fonts_mut(|f| {
                let t = if search.is_empty() { PLACEHOLDER } else { search.as_str() };
                f.layout_no_wrap(t.to_string(), FontId::proportional(12.0), Color32::WHITE).size().x
            });
            let sr = Rect::from_min_size(area.min + vec2(8.0, 8.0), vec2((wide + 22.0).clamp(200.0, area.width() - 16.0), 26.0));
            painter.rect_filled(sr, 6.0, Color32::from_rgba_unmultiplied(15, 18, 24, 230));
            painter.rect_stroke(
                sr,
                6.0,
                Stroke::new(
                    1.0,
                    if search.is_empty() && !typing {
                        Color32::from_rgb(0x3d, 0x43, 0x52)
                    } else {
                        Color32::from_rgb(0xc9, 0xa1, 0x4a)
                    },
                ),
                egui::StrokeKind::Inside,
            );
            let shown = if search.is_empty() {
                if typing { String::new() } else { PLACEHOLDER.to_string() }
            } else {
                search.clone()
            };
            let text = painter.text(
                sr.left_center() + vec2(10.0, 0.0),
                Align2::LEFT_CENTER,
                shown,
                FontId::proportional(12.0),
                if search.is_empty() { Color32::from_rgb(0x8d, 0x95, 0xa6) } else { Color32::WHITE },
            );
            // The caret while typing, blinking.
            if typing && (ui.input(|i| i.time) * 2.0) as i64 % 2 == 0 {
                let x = if search.is_empty() { sr.left() + 10.0 } else { text.right() + 1.0 };
                painter.line_segment([egui::pos2(x, sr.top() + 6.0), egui::pos2(x, sr.bottom() - 6.0)], Stroke::new(1.0, Color32::WHITE));
            }
            if typing {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
            }
            // Input.
            if resp.hovered() {
                let wheel = ui.input(|i| i.smooth_scroll_delta.y);
                if wheel != 0.0 {
                    acts.zoom = Some((zoom * (1.0 + wheel / 300.0)).clamp(if guided { 0.06 } else { 0.5 }, 6.0));
                }
            }
            if resp.dragged() && resp.drag_delta().length() > 0.0 {
                acts.pan = Some(-resp.drag_delta() / v.zoom);
            }
            if resp.clicked()
                && let Some(h) = resp.interact_pointer_pos()
            {
                acts.typing = Some(sr.contains(h));
            }
            if acts.peek.is_none()
                && let Some(h) = if map_input(ui.ctx()).place {Some(area.center())} else {resp.interact_pointer_pos().filter(|_|resp.clicked())}
                && !sr.contains(h)
            {
                let (mx, my) = v.to_map(h);
                let (x, z) = world_of(s, mx, my);
                let shift = !map_input(ui.ctx()).place && ui.input(|i| i.modifiers.shift);
                acts.waypoint = Some((x, z, shift));
            }
            if resp.secondary_clicked() {
                acts.clear_wp = true;
            }
            if resp.double_clicked() {
                acts.recentre = true;
            }
            // The side.
            ui.vertical(|ui| {
                ui.set_width(250.0);
                let head = |ui: &mut Ui, t: &str| {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(t.to_uppercase()).size(11.0).color(Color32::from_rgb(0xa9, 0x95, 0x72)),
                    );
                };
                if let Some((next, direction, then, end)) = &directions {
                    ui.label(egui::RichText::new(format!("{} route", if super::tlguide::mapped(w).is_some_and(|s| s.log == 250) { "Local" } else { w.tlmap.book.kind() })).strong().color(m.theme.color("gold")));
                    ui.label(egui::RichText::new(next).strong().color(super::tlguide::PIN));
                    ui.label(egui::RichText::new(direction).size(m.theme.small).color(m.theme.color("text")));
                    if !then.is_empty() {
                        ui.label(egui::RichText::new(format!("Then {then}")).size(m.theme.small).color(m.theme.color("muted")));
                    }
                    ui.label(egui::RichText::new(end).size(m.theme.small).color(m.theme.color("gold")));
                    if full.centre.is_some() && small_button(ui, "Show both markers").pad_click(MapPanel) {
                        acts.recentre = true;
                    }
                    ui.separator();
                }
                egui::ScrollArea::vertical().id_salt("tl_map_layers")
                    .max_height((side - (ui.next_widget_position().y - area.top())).max(128.0))
                    .auto_shrink([false, true]).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if small_button(ui, if w.tlmap.book.return_to_book { "◀ Back to Journal" } else { "Journal" }).pad_click(MapPanel) {
                            book_tab = Some(if w.tlmap.book.return_to_book {w.tlmap.book.saved_tab()} else {0});
                        }
                        if small_button(ui, "World Atlas").pad_click(MapPanel) { book_tab = Some(2); }
                    });
                    head(ui, "Map layers");
                    if ui.small_button("Reset layers").pad_click(MapPanel) {
                        acts.layer = Some(layers ^ (L_NMS | L_ROE | L_GATHER | L_TRAIL | L_EXITS));
                        layer_values = (false, false);
                    }
                    for (name, group) in [("People and monsters", &LAYERS[..3]), ("Hunting and gathering", &LAYERS[3..6]), ("Travel", &LAYERS[6..])] {
                        pad_section(ui, name, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for &(bit, label) in group {
                                    let on = if bit & SHOWN_BY_DEFAULT != 0 { layers & bit == 0 } else { layers & bit != 0 };
                                    if chip(ui, label, on).pad_click(MapPanel) { acts.layer = Some(bit); }
                                }
                            });
                        });
                    }
                    pad_section(ui,"Journal pins", |ui| {
                        for (label,value) in [("Saved missions",&mut layer_values.0),("Saved quests",&mut layer_values.1)] {
                            let response=ui.checkbox(value,label);
                            if response.pad_click(MapPanel) && !response.clicked() { *value=!*value; }
                        }
                    });
                    head(ui, "Party");
                    if party.is_empty() {
                        ui.label(
                            egui::RichText::new("Not in a party.").size(12.0).color(Color32::from_rgb(0x8d, 0x95, 0xa6)),
                        );
                    }
                    for ((name, hpp, _, here), z) in party.iter().zip(&zone_names) {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 4.0, PARTY);
                            ui.label(egui::RichText::new(name).size(13.0).color(if *here {
                                Color32::WHITE
                            } else {
                                Color32::from_rgb(0xb9, 0xc0, 0xcf)
                            }));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(z).size(11.0).color(Color32::from_rgb(0x9a, 0xa3, 0xb5)));
                                if *here {
                                    let (r, _) = ui.allocate_exact_size(vec2(60.0, 6.0), Sense::hover());
                                    ui.painter().rect_filled(r, 3.0, Color32::from_rgb(0x2a, 0x2f, 0x3a));
                                    let col = if *hpp >= 75 {
                                        Color32::from_rgb(0x6f, 0xcf, 0x97)
                                    } else if *hpp >= 30 {
                                        Color32::from_rgb(0xf2, 0xa6, 0x5a)
                                    } else {
                                        Color32::from_rgb(0xe0, 0x5a, 0x5a)
                                    };
                                    ui.painter().rect_filled(
                                        Rect::from_min_size(r.min, vec2(r.width() * *hpp as f32 / 100.0, 6.0)),
                                        3.0,
                                        col,
                                    );
                                }
                            });
                        });
                    }
                    head(ui, "Notorious monsters here");
                    if nms.is_empty() {
                        ui.label(
                            egui::RichText::new("None known here.").size(12.0).color(Color32::from_rgb(0x8d, 0x95, 0xa6)),
                        );
                    }
                    for n in nms.iter().take(10) {
                        let (text, col) = n.label();
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&n.name).size(13.0).color(Color32::from_rgb(0xff, 0xc8, 0xc8)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(text).size(11.0).color(col));
                            });
                        });
                    }
                    head(ui, "Waypoint");
                    if wp.is_some() || wp_far.is_some() {
                        let text = match (&wp_far, wp.is_some()) {
                            (Some(zn), true) => format!("{zn} ({wp_grid}) · exit {} yalms", wp_dist.round() as i32),
                            (Some(zn), false) => format!("{zn} ({wp_grid})"),
                            _ => format!("{wp_grid} · {} yalms", wp_dist.round() as i32),
                        };
                        ui.label(
                            egui::RichText::new(text)
                                .size(13.0)
                                .color(Color32::from_rgb(0xc7, 0xcd, 0xdb)),
                        );
                        ui.horizontal(|ui| {
                            if small_button(ui, "Share").pad_click(MapPanel) {
                                acts.share = true;
                            }
                            if small_button(ui, "Clear").pad_click(MapPanel) {
                                acts.clear_wp = true;
                            }
                        });
                    } else {
                        ui.label(
                            egui::RichText::new("Click the map to set one.")
                                .size(12.0)
                                .color(Color32::from_rgb(0x8d, 0x95, 0xa6)),
                        );
                    }
                });
            });
        });
    });
    w.tlmap.book.layers(layer_values);
    if let Some(tab) = book_tab {
        close_full(w);
        if !w.tlmap.book.open || w.tlmap.book.saved_tab() != tab { w.tlmap.book.show(tab); }
        return;
    }
    if m.take_closed(FULL) {
        if m.back_target.borrow().as_deref()!=Some(FULL) { w.tlmap.book.cancel_children(); }
        close_full(w);
        return;
    }
    // Apply.
    if let Some(f) = w.tlmap.full.as_mut() {
        if guided && f.centre.is_none() && (acts.pan.is_some() || acts.zoom.is_some()) {
            f.centre = Some(centre);
            f.zoom = zoom;
        }
        if let Some(z) = acts.zoom {
            f.zoom = z;
        }
        if let Some(d) = acts.pan {
            let c = f.centre.unwrap_or(me);
            f.centre = Some((c.0 + d.x, c.1 + d.y));
        }
        if acts.recentre {
            f.centre = None;
        }
        if let Some(t) = acts.typing {
            f.typing = t;
        }
    }
    if let Some(z) = acts.peek
        && let Some(gu) = p.gu
    {
        let regions = gu.map_regions();
        let region = super::super::map::Region::find(regions, z).filter(|r| super::super::map::owned(w, r));
        let o = Overlay::new(z, region, w.index.clone());
        if let Some(f) = w.tlmap.full.as_mut() {
            f.peek = Some((z, o));
            f.centre = None;
        }
        w.sounds.push(Se::Select as u32);
    }
    if acts.unpeek
        && let Some(f) = w.tlmap.full.as_mut()
    {
        (f.peek, f.centre) = (None, None);
        w.sounds.push(Se::Cancel as u32);
    }
    if let Some(bit) = acts.layer {
        w.tlmap.layers ^= bit;
        w.tlmap_save = true;
    }
    if acts.clear_wp {
        w.tlmap.waypoint = None;
        w.sounds.push(Se::Cancel as u32);
    }
    if let Some((x, z, share)) = acts.waypoint {
        w.tlmap.waypoint = Some((w.pos_zone, x, z));
        w.tlmap.wp_grid = grid_of(x, z);
        w.sounds.push(Se::Select as u32);
        if share {
            acts.share = true;
        }
    }
    if acts.share {
        share_wp(p, w);
    }
}

/// The map's help line: light text on a thin dark strip along the map's bottom edge, quiet but readable.
fn help_strip(p: &egui::Painter, area: Rect, text: &str) {
    let g = p.layout_no_wrap(text.to_string(), FontId::proportional(11.0), Color32::from_rgb(0xd7, 0xdb, 0xe4));
    let strip = Rect::from_min_max(pos2(area.min.x, area.max.y - g.size().y - 8.0), area.max);
    p.rect_filled(strip, egui::CornerRadius { nw: 0, ne: 0, sw: 6, se: 6 }, Color32::from_rgba_unmultiplied(0x12, 0x15, 0x1c, 170));
    p.galley(pos2(strip.min.x + 10.0, strip.center().y - g.size().y / 2.0), g, Color32::WHITE);
}

fn dashed_circle(p: &egui::Painter, c: Pos2, r: f32, col: Color32, width: f32) {
    let n = ((r * TAU) / 8.0).clamp(12.0, 96.0) as usize;
    for k in (0..n).step_by(2) {
        let a0 = k as f32 / n as f32 * TAU;
        let a1 = (k + 1) as f32 / n as f32 * TAU;
        p.line_segment([c + vec2(a0.cos(), a0.sin()) * r, c + vec2(a1.cos(), a1.sin()) * r], Stroke::new(width, col));
    }
}

fn chip(ui: &mut Ui, label: &str, on: bool) -> egui::Response {
    let f = FontId::proportional(12.0);
    let g = ui.painter().layout_no_wrap(label.to_string(), f.clone(), Color32::WHITE);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 18.0, 22.0), Sense::click());
    let p = ui.painter();
    if on {
        p.rect_filled(r, 11.0, Color32::from_rgb(0x2a, 0x23, 0x12));
        p.rect_stroke(r, 11.0, Stroke::new(1.0, Color32::from_rgb(0xc9, 0xa1, 0x4a)), egui::StrokeKind::Inside);
        p.text(r.center(), Align2::CENTER_CENTER, label, f, Color32::from_rgb(0xf2, 0xd5, 0x8a));
    } else {
        p.rect_filled(r, 11.0, Color32::from_rgb(0x1b, 0x1f, 0x28));
        p.rect_stroke(r, 11.0, Stroke::new(1.0, Color32::from_rgb(0x3d, 0x43, 0x52)), egui::StrokeKind::Inside);
        p.text(r.center(), Align2::CENTER_CENTER, label, f, Color32::from_rgb(0xc3, 0xc8, 0xd4));
    }
    resp
}

fn small_button(ui: &mut Ui, label: &str) -> egui::Response {
    let f = FontId::proportional(12.0);
    let g = ui.painter().layout_no_wrap(label.to_string(), f.clone(), Color32::WHITE);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 18.0, 24.0), Sense::click());
    let fill = if resp.hovered() { Color32::from_rgb(0x26, 0x2b, 0x36) } else { Color32::from_rgb(0x1b, 0x1f, 0x28) };
    ui.painter().rect_filled(r, 6.0, fill);
    ui.painter().rect_stroke(r, 6.0, Stroke::new(1.0, Color32::from_rgb(0x3d, 0x43, 0x52)), egui::StrokeKind::Inside);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, f, Color32::from_rgb(0xc3, 0xc8, 0xd4));
    resp
}

#[cfg(test)]
mod tests {
    #[test]
    fn map_search_takes_keys_only_once_clicked() {
        use super::{Full, Keys, full_keys};
        use egui::{Event, Key, Modifiers};
        let key = |k, m| Event::Key { key: k, physical_key: Some(k), pressed: true, repeat: false, modifiers: m };
        let typed = |t: &str| Event::Text(t.into());
        let mut f = Full { guided: false, search: String::new(), typing: false, peek: None, page_move:0, zoom: 1.2, centre: None };
        // Lohart 2026-12-16: WASD and chat with the map open stay the game's.
        assert_eq!(full_keys(&mut f, &[key(Key::W, Modifiers::NONE), typed("w")]), Keys::Game);
        assert_eq!(full_keys(&mut f, &[key(Key::Enter, Modifiers::NONE)]), Keys::Game);
        assert_eq!(f.search, "");
        // Ctrl+F starts the search, then it takes the typing.
        assert_eq!(full_keys(&mut f, &[key(Key::F, Modifiers::COMMAND)]), Keys::Taken);
        assert_eq!(full_keys(&mut f, &[typed("Moo"), typed("g")]), Keys::Taken);
        assert_eq!(f.search, "Moog");
        // Enter stops typing and keeps the search; the keys are the game's again.
        assert_eq!(full_keys(&mut f, &[key(Key::Enter, Modifiers::NONE)]), Keys::Taken);
        assert!(!f.typing);
        assert_eq!(full_keys(&mut f, &[typed("d")]), Keys::Game);
        assert_eq!(f.search, "Moog");
        // Typing again (the box clicked): Escape clears, a second stops typing, a third closes the map.
        f.typing = true;
        assert_eq!(full_keys(&mut f, &[key(Key::Escape, Modifiers::NONE)]), Keys::Taken);
        assert_eq!((f.search.as_str(), f.typing), ("", true));
        assert_eq!(full_keys(&mut f, &[key(Key::Escape, Modifiers::NONE)]), Keys::Taken);
        assert!(!f.typing);
        assert_eq!(full_keys(&mut f, &[key(Key::Escape, Modifiers::NONE)]), Keys::Close);
    }

    #[test]
    fn mission_map_shows_the_next_exit_and_keeps_both_markers_visible() {
        assert_eq!(walking_route(103, 236), Some(vec![108, 106, 236]));
        assert_eq!(walking_route(108, 236), Some(vec![106, 236]));
        assert_eq!(walking_route(106, 236), Some(vec![236]));
        assert_eq!(walking_route(236, 236), None);
        assert_eq!(walking_route(103, 9999), None);
        for pin in [(0.0, 0.0), (18.0, 8.0), (-480.0, 431.0), (1000.0, -700.0)] {
            let (zoom, c) = mission_view((0.0, 0.0), pin);
            assert!(zoom > 0.0 && zoom <= 1.2);
            for p in [(0.0, 0.0), pin] {
                assert!((p.0 - c.0).abs().max((p.1 - c.1).abs()) * zoom <= 80.01);
            }
        }
        assert_eq!(bearing(0.0, 50.0), "North · 50 yalms away");
        assert_eq!(bearing(60.0, -80.0), "Southeast · 100 yalms away");
        assert_eq!(bearing(-50.0, 0.0), "West · 50 yalms away");
        assert_eq!(bearing(0.0, 0.0), "You’re here");
    }

    #[test]
    fn walks_find_the_first_zone_on_the_way() {
        // Port Bastok to Metalworks goes through Bastok Markets; next door is the zone itself.
        assert_eq!(next_zone(236, 237), Some(235));
        assert_eq!(next_zone(235, 237), Some(237));
        // Beaucedine Glacier to Qu'Bia Arena through Fei'Yin; Ghelsba Outpost's battlefield (Horlais Peak).
        assert_eq!(next_zone(111, 206), Some(204));
        assert_eq!(next_zone(100, 139), Some(140));
        // Already there, or nowhere: no walk.
        assert_eq!(next_zone(236, 236), None);
        assert_eq!(next_zone(236, 9999), None);
    }

    #[test]
    fn point_names() {
        assert_eq!(super::point_kind("Home Point #1"), Some('H'));
        assert_eq!(super::point_kind("HomePoint#2"), Some('H'));
        assert_eq!(super::point_kind("Survival Guide"), Some('S'));
        assert_eq!(super::point_kind("Mining Point"), Some('M'));
        assert_eq!(super::point_kind("Moogle"), None);
    }

    #[test]
    fn exits_lead_somewhere() {
        // Tahrongi Canyon (117): z390 goes to East Sarutabaruta (116), z392 to Meriphataud Mountains (119).
        assert_eq!(super::destination(117, "z390"), Some(116));
        assert_eq!(super::destination(117, "z392abcd"), Some(119));
        assert_eq!(super::destination(117, "zzzz"), None);
    }

    use super::*;

    #[test]
    fn view_round_trip() {
        let v = View { centre: pos2(100.0, 100.0), at: (50.0, 60.0), zoom: 2.0, turn: 0.7 };
        let q = v.to_screen(70.0, 40.0);
        let (x, y) = v.to_map(q);
        assert!((x - 70.0).abs() < 1e-3 && (y - 40.0).abs() < 1e-3);
        assert_eq!(v.to_screen(50.0, 60.0), pos2(100.0, 100.0));
    }

    #[test]
    fn world_and_map() {
        let (mx, my) = map_px(2.0, 10.0, -5.0);
        assert_eq!((mx, my), (20.0, 10.0));
        assert_eq!(world_of(2.0, mx, my), (10.0, -5.0));
    }

    #[test]
    fn shared_waypoints() {
        let mut st = State::default();
        heard(&mut st, 102, "(Kotoko) Waypoint (F-8) (12, -40)");
        assert_eq!(st.waypoint, Some((102, 12.0, -40.0)));
        heard(&mut st, 102, "(Kotoko) Waypoint soon");
        assert_eq!(st.waypoint, Some((102, 12.0, -40.0)));
        assert_eq!(st.wp_grid, "F-8");
        // Another zone's: kept by name until matched to its zone.
        heard(&mut st, 102, "(Kotoko) Waypoint Valkurm Dunes (H-7) (-310, 95)");
        assert_eq!(st.wp_heard, Some(("Valkurm Dunes".to_string(), -310.0, 95.0, "H-7".to_string())));
    }

    #[test]
    fn names() {
        assert_eq!(point_name('H'), "Home Point");
        assert_eq!(weather_name(1), "Sunshine");
    }
}
