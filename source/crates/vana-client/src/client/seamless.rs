//! Seamless zoning (ours, Timeless XI). A seamless border joins two zones: near it, the zone on the other side is
//! loaded and drawn in place through the border's transform, and walking over the line zones with no fade. The
//! borders and their transforms are in assets/timeless/borders.json (kept in step with the server's
//! modules/seamless_zoning, which places a character who crosses at the matching spot). docs/seamless-zoning.md.

use glam::{Mat4, Vec2, Vec3};
use serde::Deserialize;

const TABLE: &str = include_str!("../../assets/timeless/borders.json");

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)] // a_line / b_line / radius: the crossing (next round) and the server's check
pub struct Border {
    pub name: String,
    /// Ours (12-17): not shipped yet: left out unless FFXI_SEAMLESS_ALL is set (working on it locally). The server's
    /// borders.tsv must agree: a border on here but not there draws the other zone at a line that still fades.
    #[serde(default)]
    pub off: bool,
    pub a: u16,
    pub a_line: String,
    pub a_centre: [f32; 3],
    pub b: u16,
    pub b_line: String,
    pub b_centre: [f32; 3],
    /// A -> B: b = rotY(yaw) * a + offset, with x' = x cos - z sin, z' = x sin + z cos (the server's sense).
    pub yaw: f32,
    /// Share an outdoor light frame across rotated maps.
    #[serde(default)]
    pub shared_sun: bool,
    /// Joined open terrain has no ceiling to mask the edge of a rectangular portal.
    #[serde(default)]
    pub open_trench: bool,
    pub offset: [f32; 3],
    /// Yalms from the line within which the other zone is drawn.
    pub draw: f32,
    /// Yalms from the line within which the other zone is loaded (kept loaded until past it).
    pub load: f32,
    /// How near its line a crossing must be for the server to place the character continuously.
    pub radius: f32,
    /// The way from A into B, in A's coordinates (walking over the line).
    pub a_out: [f32; 3],
    /// How each side's scenery is cut at the line.
    pub a_cut: Cut,
    pub b_cut: Cut,
    /// The opening each zone sees the other through.
    pub door: Door,
    /// The door zone's gatehouse, drawn whole from the other zone (render::Keep).
    #[serde(default)]
    pub gate: Option<Gate>,
    /// Each zone's stand-in models of the other side, by mesh name: not drawn near the border.
    #[serde(default)]
    pub stand_ins: Vec<StandIn>,
    /// Ours: the crossing is at the line itself, both ways: a zone's line takes you across once you are past its
    /// plane (by CROSS_PAST) inside the door, whatever its region says, with no arrival latch and no wait after the
    /// crossing. Windurst Woods / East Sarutabaruta: the two lines' regions don't meet once carried over, so you
    /// arrived beyond the line back and, turning round at once, walked out past it into the wrong tunnel.
    #[serde(default)]
    pub cross_at_line: bool,
    /// Ours (2026-12-16): with cross_at_line, the crossing is at the face (the one plane both zones are cut at, carried
    /// by the transform) instead of each zone's own line: for borders where both zones model the same ground over the
    /// line (East / West Ronfaure share coordinates; their lines sit 18-39 yalms apart inside the shared ground), so
    /// the handover is one place both ways whatever order the two lines come in, a step past it each way.
    #[serde(default)]
    pub cross_at_face: bool,
    /// Ours (12-17): props (meshes under 60 yalms) stand or go whole by their base. Default: on union / cross_at_face
    /// / morph / own borders. Off for gate borders, whose tunnel pieces are props by size (both zones' copies went
    /// whole to the other side of the face: a hole of sky).
    #[serde(default)]
    pub props_by_base: Option<bool>,
    /// Ours (12-17): the zone across's overlap short of the face (across_margin) only within the door (render
    /// Portal::band_in_door).
    #[serde(default)]
    pub band_in_door: bool,
    /// Ours (12-17): no shared per-pixel border light here (each zone's scenery keeps its own lamps; the other
    /// zone's lamps near the line still light it too, as added lights): where the face is at a gate (San d'Oria's portcullis) the two zones meet only through the gate, and the
    /// shared set (weaker than a zone's own lamp data) lit the hall's last 6 yalms differently from the rest: a hard
    /// warm / cold line across the walls and floor.
    #[serde(default)]
    pub no_shared_light: bool,
    /// Ours (12-17): above the door's top, that band reaches this much wider than the door (the arch ceiling's
    /// shoulders: cut at the door's width they left slivers of sky beside the arch rib; Bastok Mines). The wall lamps
    /// stand below the top, so stay out of it. 0: off.
    #[serde(default)]
    pub band_up: f32,
    /// Ours (12-17): that wider band starts this far below the door's top (the shoulders come down the arch). Keep it
    /// above the wall lamps.
    #[serde(default)]
    pub band_down: f32,
    /// Ours (2026-12-16): the zone you are in is not cut at the face at all; the zone across, drawn first and pushed
    /// back in depth, only shows where this zone has nothing. For borders over shared ground whose two copies differ
    /// by a fraction of a yalm (La Theine / West Ronfaure): a cut there left a crack of sky along the face.
    #[serde(default)]
    pub union: bool,
    /// Ours (2026-12-16): the textures of the two zones blended over a band each side of the face (seam_morph).
    #[serde(default)]
    pub morph: Option<super::seam_morph::Morph>,
    /// Ours (2026-12-16): a threshold skin over the line, the same in both zones (seam_morph::Veil).
    #[serde(default)]
    pub veil: Option<super::seam_morph::Veil>,
    /// Ours (2026-12-16): who draws (and is walked on) where near the line, by column (Own).
    #[serde(default)]
    pub own: Option<Own>,
}

/// A border's ownership mask (owner 2026-12-16, Batallia / Jugner: two zones' mountains meet at the line in different
/// shapes): a grid laid in `zone`'s frame at the face, each cell drawn by one zone only. Measured offline
/// (seam_morph `own_survey`): where the two zones' ground agrees the cell goes to the side of the face it is on;
/// where they differ (a mountain modelled differently on each side) the whole patch goes to one zone, so the switch
/// from one zone's scenery to the other's always runs through ground both model alike. Inside a cell drawn by the
/// zone across you walk on its ground and its walls stop you (floor_ground / in_footprint).
#[derive(Clone, Debug, Deserialize)]
pub struct Own {
    pub zone: u16,
    pub origin: [f32; 3],
    pub along: [f32; 3],
    pub step: f32,
    pub start: [f32; 2],
    pub na: u32,
    pub ns: u32,
    /// Row-major (along, then across), a set bit: `zone` draws the cell.
    pub bits: Vec<u32>,
    /// Two bits a cell (coverage grid, 12-17): valid, then `zone` draws it. Invalid cells keep the face's cut.
    #[serde(default)]
    pub two: bool,
    #[serde(skip)]
    leaked: std::sync::OnceLock<&'static [u32]>,
}

/// How far past a `cross_at_line` border's line (yalms) the crossing happens: each side's crossing lands you this far
/// past the other side's line, so a step or two back is needed to go back (no bouncing on the line).
pub const CROSS_PAST: f32 = 0.35;

/// Yalms each side of the face over which the two zones' light is blended per pixel (render::LightBlend).
pub const LIGHT_BLEND: f32 = 15.0;

/// The zone you are in's light blend this frame: the zone across's own light (set_across_light) past the face.
pub fn main_light_blend(zone: Option<u16>, pos: Vec3) -> Option<crate::render::LightBlend> {
    let zone = zone?;
    let b = near(zone, pos, |b| b.draw)?;
    let (to, _) = b.from(zone)?;
    let plane = b.light_plane(zone)?;
    let (z, other) = (*ACROSS_LIGHT.lock().unwrap())?;
    (z == to).then_some(crate::render::LightBlend { plane, other })
}

/// Ours: each zone's lamp glows near a `cross_at_line` border (its own coordinates, BGRA colour), shared so the other
/// zone's walls are lit by them too: each zone's lamps light only its own scenery, so the wall just past a lamp on the
/// other side of the handover was lit differently (a patch that switched as you moved).
static SHARED_GLOWS: std::sync::Mutex<Vec<(u16, Vec<(Vec3, u32)>, std::time::Instant)>> = std::sync::Mutex::new(Vec::new());

/// Ours (12-17): where a dress's hidden placements stand (zone, its coordinates): a lamp hidden by Dress::hide.
static HIDDEN_LAMPS: std::sync::Mutex<Vec<(u16, Vec3)>> = std::sync::Mutex::new(Vec::new());

/// Whether `p` is a hidden placement's lamp (its glow, flame or light: within 1.5 across and 4 up or down of it).
fn hidden_lamp(zone: u16, p: Vec3) -> bool {
    HIDDEN_LAMPS
        .lock()
        .unwrap()
        .iter()
        .any(|(z, q)| *z == zone && Vec2::new(p.x - q.x, p.z - q.z).length() < 1.5 && (p.y - q.y).abs() < 4.0)
}

/// How near the face (yalms) a lamp is shared with the other zone.
const SHARE_REACH: f32 = 14.0;

/// `zone`'s lamp glows this frame (shown ones, its coordinates): those near a `cross_at_line` border are kept for the
/// other zone.
pub fn share_glows(zone: u16, glows: &[super::lamps::Glow]) {
    let near: Vec<(Vec3, u32)> = glows
        .iter()
        .filter(|g| {
            borders().iter().filter(|b| b.cross_at_line).any(|b| {
                b.face(zone).is_some_and(|(_, c)| Vec2::new(g.pos.x - c.x, g.pos.z - c.z).length() < SHARE_REACH)
            })
        })
        .map(|g| (g.pos, g.colour))
        .collect();
    let mut s = SHARED_GLOWS.lock().unwrap();
    s.retain(|(z, _, _)| *z != zone);
    if !near.is_empty() {
        s.push((zone, near, std::time::Instant::now()));
    }
}

/// Ours: the light both zones share near a `cross_at_line` border, in `zone`'s coordinates (render BorderLights):
/// its own lamp glows near the face, the other zone's (shared_lights) and the player's own light; the same set on
/// both sides, so the two zones' scenery is lit alike where it meets (each lit per vertex by its own lamps showed a
/// hard line across the floor and walls at the face).
pub fn border_lights(
    zone: u16,
    pos: Vec3,
    glows: &[super::lamps::Glow],
    own: Option<(Vec3, f32)>,
) -> Option<crate::render::BorderLights> {
    let (gate, (n, c)) = borders()
        .iter()
        .filter(|b| b.cross_at_line)
        .filter_map(|b| b.face(zone).map(|f| (b, f)))
        .filter(|(_, (_, c))| ground_dist(pos, *c) < 80.0)
        .min_by(|(_, (_, a)), (_, (_, b))| ground_dist(pos, *a).total_cmp(&ground_dist(pos, *b)))
        .filter(|(b, _)| !b.no_shared_light && !isolated_fixtures(b))?;
    let rgb = |c: u32| [((c >> 16) & 0xff) as f32 / 128.0, ((c >> 8) & 0xff) as f32 / 128.0, (c & 0xff) as f32 / 128.0];
    let mut lights: Vec<(Vec3, f32, [f32; 3], f32)> = glows
        .iter()
        .filter(|g| Vec2::new(g.pos.x - c.x, g.pos.z - c.z).length() < SHARE_REACH)
        .map(|g| (g.pos, 8.0, rgb(g.colour), 20.0))
        .collect();
    lights.extend(shared_lights(zone, pos).into_iter().map(|l| (l.pos, l.range, l.colour, l.intensity)));
    // A data-light-only gate (e.g. Port Bastok) has no glow meshes.
    // A player-only replacement would erase the fixture lighting near the
    // seam. Both renderers already apply own_light in the native path.
    if lights.is_empty() {
        return None;
    }
    if let Some((me, k)) = own.filter(|(_, k)| *k > 0.01) {
        lights.push(own_light_of(me, k));
    }
    // West Ronfaure's long gatehouse extends well beyond the crossing plane.
    // Centre the per-pixel blend inside the passage, in either map's frame.
    let (point, blend) = if gate.a_line == "z6f2" {
        let into_tunnel = if zone == gate.door.zone { -n } else { n };
        (c + into_tunnel * 3.5, 10.5)
    } else {
        (c, 6.0)
    };
    Some(crate::render::BorderLights { normal: n, point, reach: 10.0, blend, lights })
}

/// The player's own light at the feet `me`, eased `k` (as client/night.rs places it): position, range, colour,
/// intensity.
pub fn own_light_of(me: Vec3, k: f32) -> (Vec3, f32, [f32; 3], f32) {
    (me + Vec3::new(0.0, -2.2, 0.0), 10.0, [0.9, 0.76, 0.56], 4.0 * k)
}

// Solid gate returns occlude the adjacent map's lamps. Disable both
// synthetic copies, while preserving native fixtures and the player's light.
fn isolated_fixtures(b: &Border) -> bool {
    matches!(b.a_line.as_str(), "z2t0" | "z6i0" | "z6f8")
}

/// The other zone's shared lamps as lights in `zone`'s coordinates (as Lamp Lights lights a lamp with no data light:
/// its glow's colour, range 8, intensity 20; no halo, the other zone draws its own).
pub fn shared_lights(zone: u16, pos: Vec3) -> Vec<super::night::Light> {
    let s = SHARED_GLOWS.lock().unwrap();
    let mut out = Vec::new();
    for b in near(zone, pos, |b| b.draw).filter(|b| b.cross_at_line && !isolated_fixtures(b)).into_iter() {
        let Some((other, _)) = b.from(zone) else { continue };
        let Some((_, xf)) = b.from(other) else { continue };
        // Fresh only: a zone no longer drawn stops sharing.
        for (_, glows, _) in s.iter().filter(|(z, _, at)| *z == other && at.elapsed().as_secs_f32() < 0.5) {
            for &(p, c) in glows {
                if !b.face(other).is_some_and(|(_, face)| ground_dist(p, face) < SHARE_REACH) {
                    continue;
                }
                let ch = |sh: u32| ((c >> sh) & 0xff) as f32 / 128.0;
                out.push(super::night::Light {
                    pos: xf.transform_point3(p),
                    colour: [ch(16), ch(8), ch(0)],
                    range: 8.0,
                    intensity: 20.0,
                    halo: 0.0,
                });
            }
        }
    }
    out
}

/// Ours: whether `p` (in `zone`'s coordinates) lies past `zone`'s line at a seamless border, on the other zone's side
/// (within 60 yalms of the line's centre): that zone's own copy of the tunnel runs on there, and its lamps, glows and
/// flames there are not shown (a ghost tunnel of lights over the other zone at night).
pub fn past_own_line(zone: u16, p: Vec3) -> bool {
    if hidden_lamp(zone, p) {
        return true;
    }
    // Only borders whose two sides are the same tunnel (cross_at_line): at the pilot, Lower Jeuno's gatehouse is drawn
    // past its line on purpose, lamps and all.
    borders().iter().filter(|b| b.cross_at_line && b.on_approach(zone, p)).any(|b| {
        // Past the face both sides cut at (where this zone stops being drawn).
        let Some((n, c)) = b.face(zone) else { return false };
        let o = Vec2::new(p.x - c.x, p.z - c.z);
        o.dot(Vec2::new(n.x, n.z).normalize_or_zero()) > 0.0 && o.length() < 60.0
    })
}

/// Ours: where to probe `zone`'s camera list instead of the eye, when the eye is over the gap in its lists at a
/// `cross_at_line` border (Windurst Woods has no list between x 128 and 130.5, its old zone line: list 0 there drew the
/// whole zone, its far backdrop flashing on screen as the camera trailed over the line): 3 yalms inside the face.
pub fn list_probe(zone: u16, eye: Vec3) -> Option<Vec3> {
    visible_border(zone, eye).filter(|b| b.cross_at_line)?.face(zone).and_then(|(n, c)| {
        let d = (eye - c).dot(n);
        let side = (eye - c) - n * d;
        (d > -4.0 && d < 30.0 && Vec2::new(side.x, side.z).length() < 60.0).then(|| eye - n * (d + 3.0))
    })
}

/// `zone`'s face at the `cross_at_line` border nearest `p` (within 120): (normal out of it, a point on it, reach), for
/// Effects::own_face (its own effects are cut past it per pixel, as past_own_line hides its lamps).
pub fn own_face(zone: u16, p: Vec3) -> Option<(Vec3, Vec3, f32)> {
    borders()
        .iter()
        .filter(|b| b.cross_at_line && b.on_approach(zone, p))
        .filter_map(|b| b.face(zone))
        .map(|(n, c)| (n, c, Vec2::new(p.x - c.x, p.z - c.z).length()))
        .filter(|x| x.2 < 120.0)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(n, c, _)| (n, c, 60.0))
}

/// Whether a crossing from `from` to `to` is over a `cross_at_line` border (client/mod.rs: no wait after it).
pub fn crosses_at_line(from: u16, to: u16) -> bool {
    borders().iter().any(|b| b.cross_at_line && b.from(from).is_some_and(|(t, _)| t == to))
}

/// For a `cross_at_line` border's line in `zone`: Some(whether `pos` is past it, in the door); None for other lines.
fn past_line(zone: u16, name: &str, pos: Vec3) -> Option<bool> {
    let b = borders().iter().find(|b| b.cross_at_line && b.line(zone).is_some_and(|l| name.starts_with(l)))?;
    let plane = if b.cross_at_face { b.face(zone) } else { b.out_of(zone).zip(b.centre(zone)) };
    let Some((n, c)) = plane else { return Some(false) };
    let past = Vec2::new(pos.x - c.x, pos.z - c.z).dot(Vec2::new(n.x, n.z).normalize_or_zero());
    // At the face: in the door zone the ground past the face is hidden and not walked on, so its crossing comes a
    // step short of the face (Batallia / Jugner: stuck on the face, 0.02 short); the other zone's a step past it.
    // Each side's arrival (-0.4 / +0.8 carried over) lands short of the other's, so no bouncing.
    let start = match (b.cross_at_face, zone == b.door.zone) {
        (true, true) => -0.4,
        (true, false) => 0.8,
        _ => CROSS_PAST,
    };
    Some((start..start + 25.0).contains(&past) && through_door(zone, name, pos))
}

#[derive(Clone, Debug, Deserialize)]
pub struct StandIn {
    pub zone: u16,
    pub names: Vec<String>,
}

/// `zone`'s placements that stand in for a zone across one of its borders (by mesh name), for ZoneRenderer::
/// set_seam_hidden while that border is within its draw range.
pub fn stand_ins(zone: u16, placements: &[crate::dat::zone::Placement]) -> Vec<u32> {
    let names: Vec<&str> = borders()
        .iter()
        .flat_map(|b| b.stand_ins.iter().filter(|s| s.zone == zone).flat_map(|s| s.names.iter().map(String::as_str)))
        .collect();
    placements.iter().enumerate().filter(|(_, p)| names.contains(&p.name.as_str())).map(|(i, _)| i as u32).collect()
}

/// The door zone's gatehouse as a box: from the door's face `depth` yalms into the door zone, `half_side` across the
/// line's centre, `height` above `floor` (a y in the door zone's coordinates).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Gate {
    pub depth: f32,
    pub half_side: f32,
    /// The other zone's scenery is hidden inside only this half width (the tunnel and the walls' inside): its rock
    /// built up to the gatehouse's sides stays drawn against them (else sky showed where the walls step in).
    #[serde(default)]
    pub cut_half_side: Option<f32>,
    /// The door zone's floor in front of the gatehouse is kept only within `wing_side` across (default: the other
    /// zone's footprint radius), for `wing_depth` yalms in from the face (0: none of that strip is cut).
    #[serde(default)]
    pub wing_side: Option<f32>,
    #[serde(default)]
    pub wing_depth: f32,
    pub height: f32,
    pub floor: f32,
}

/// The opening at the line, in `zone`'s coordinates (the other side's is carried over by the transform): `half_width`
/// across the line's centre, from `top` to `bottom` y (y points down).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Door {
    pub zone: u16,
    /// Yalms past `zone`'s line (towards the other zone) where the drawn gatehouse ends: the one plane both sides cut
    /// at and see each other through, so the tunnel ends in the same place whichever zone you are in.
    pub face: f32,
    pub half_width: f32,
    /// The opening's half width for drawing (the gatehouse's mouth, wider than the walkable door); half_width if unset.
    #[serde(default)]
    pub open_half_width: Option<f32>,
    /// Half-length of the matched stone passage. Zero keeps native materials.
    #[serde(default)]
    pub stone_blend: f32,
    /// An open bridge can see the whole harbor while the approach is only the road.
    #[serde(default)]
    pub approach_half_width: Option<f32>,
    pub top: f32,
    pub bottom: f32,
}

/// A zone's cut at its line: as the zone you are in, within `radius` of the line (0 = not cut) and `margin` yalms past
/// it; as the zone across, all of it past `across_margin` (the two sides overlap a little: no gap at the seam).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Cut {
    pub radius: f32,
    pub margin: f32,
    pub across_margin: f32,
}

#[derive(Deserialize)]
struct File {
    borders: Vec<Border>,
}

fn parse_table(text: &str) -> Result<(Vec<Border>, Vec<Dress>), String> {
    let f = serde_json::from_str::<File>(text).map_err(|e| format!("borders: {e}"))?;
    let d = serde_json::from_str::<DressFile>(text).map_err(|e| format!("dress: {e}"))?;
    Ok((
        f.borders.into_iter().filter(|b| !b.off || all_on()).collect(),
        d.dress.into_iter().filter(|d| !d.off || all_on()).collect(),
    ))
}

fn table_now() -> (&'static [Border], &'static [Dress]) {
    static DATA: std::sync::OnceLock<(Vec<Border>, Vec<Dress>)> = std::sync::OnceLock::new();
    let (b, d) = DATA.get_or_init(|| {
        let text = std::env::var("FFXI_BORDERS").ok().and_then(|p| std::fs::read_to_string(p).ok());
        parse_table(text.as_deref().unwrap_or(TABLE)).unwrap_or_else(|e| {
            log::warn!("seamless: borders.json: {e}");
            (Vec::new(), Vec::new())
        })
    });
    (b, d)
}

pub fn borders() -> &'static [Border] {
    table_now().0
}

/// FFXI_SEAMLESS_ALL: the borders and dressings marked `off` (not shipped yet) are used too.
fn all_on() -> bool {
    cfg!(test) || std::env::var_os("FFXI_SEAMLESS_ALL").is_some()
}

/// The rotation about +Y in the server's sense, as a matrix on (x, y, z).
fn rot_y(yaw: f32) -> Mat4 {
    let (s, c) = yaw.sin_cos();
    // x' = x c - z s, z' = x s + z c (columns are the images of the axes).
    Mat4::from_cols_array(&[c, 0.0, s, 0.0, 0.0, 1.0, 0.0, 0.0, -s, 0.0, c, 0.0, 0.0, 0.0, 0.0, 1.0])
}

impl Border {
    /// A's coordinates to B's.
    pub fn a_to_b(&self) -> Mat4 {
        Mat4::from_translation(Vec3::from(self.offset)) * rot_y(self.yaw)
    }

    /// The other zone from `zone`, and the transform from `zone`'s coordinates to it.
    pub fn from(&self, zone: u16) -> Option<(u16, Mat4)> {
        if zone == self.a {
            Some((self.b, self.a_to_b()))
        } else if zone == self.b {
            Some((self.a, self.a_to_b().inverse()))
        } else {
            None
        }
    }

    /// The centre of the line on `zone`'s side.
    pub fn centre(&self, zone: u16) -> Option<Vec3> {
        if zone == self.a {
            Some(Vec3::from(self.a_centre))
        } else if zone == self.b {
            Some(Vec3::from(self.b_centre))
        } else {
            None
        }
    }

    /// The way out of `zone` over this border, in `zone`'s coordinates.
    pub fn out_of(&self, zone: u16) -> Option<Vec3> {
        let a = Vec3::from(self.a_out).normalize_or_zero();
        if zone == self.a {
            Some(a)
        } else if zone == self.b {
            Some(-self.a_to_b().transform_vector3(a))
        } else {
            None
        }
    }

    /// `zone`'s cut settings.
    pub fn cut(&self, zone: u16) -> Option<Cut> {
        if zone == self.a {
            Some(self.a_cut)
        } else if zone == self.b {
            Some(self.b_cut)
        } else {
            None
        }
    }

    /// `zone`'s cut at this border (render::Seam): its scenery more than `margin` past the line is not drawn, within
    /// `radius` of it.
    /// The seam's plane point in `zone`'s coordinates: the door's face (`door.face` past the door zone's line), and
    /// the way out of `zone` over it.
    pub fn face(&self, zone: u16) -> Option<(Vec3, Vec3)> {
        // The plane is placed once, in the door zone, and carried to the other zone by the transform (ours,
        // 2026-12-16): a border whose two lines don't map onto each other (Ronfaure: the same ground 18 yalms
        // along) still cuts both sides at one place. Where the lines do map onto each other this is the old rule.
        let d = self.door.zone;
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z).normalize_or_zero();
        let nd = flat(self.out_of(d)?);
        let pd = self.centre(d)? + nd * self.door.face;
        if zone == d {
            return Some((nd, pd));
        }
        let (_, m) = self.from(d)?;
        let _ = self.centre(zone)?;
        Some((flat(-m.transform_vector3(nd)), m.transform_point3(pd)))
    }

    pub fn seam(&self, zone: u16, radius: f32, margin: f32) -> Option<crate::render::Seam> {
        let (n, c) = self.face(zone)?;
        // Cut where n.p - n.c - margin > 0 (radius 0: nothing by the disc; a portal may still cut).
        Some(crate::render::Seam { normal: n, d: -n.dot(c) - margin, centre: c, radius: radius.max(0.0), portal: None, keep: None, own: None, whole_props: false, whole_trees: self.open_trench, props_by_base: self.props_by_base.unwrap_or(self.union || self.cross_at_face || self.morph.is_some() || self.own.is_some()) })
    }

    /// `zone`'s cut as the zone you are in: within its radius, and past its line wherever the door shows the zone
    /// across (that is drawn there instead).
    /// The light blend's plane in `zone`'s coordinates (render::LightBlend), on borders with a morph or ownership.
    pub fn light_plane(&self, zone: u16) -> Option<[f32; 4]> {
        if self.morph.is_none() && self.own.is_none() && self.door.stone_blend <= 0.0 {
            return None;
        }
        let (n, c) = self.face(zone)?;
        let width = if self.door.stone_blend > 0.0 { self.door.stone_blend } else { LIGHT_BLEND };
        Some([n.x, n.z, -(n.x * c.x + n.z * c.z), width])
    }

    /// The ownership mask in `zone`'s coordinates.
    pub fn own_cut(&self, zone: u16) -> Option<crate::render::OwnCut> {
        let o = self.own.as_ref()?;
        let m = if zone == o.zone { Mat4::IDENTITY } else { self.from(o.zone)?.1 };
        let p = m.transform_point3(Vec3::from(o.origin));
        let a = m.transform_vector3(Vec3::from(o.along));
        let bits: &'static [u32] = o.leaked.get_or_init(|| Box::leak(o.bits.clone().into_boxed_slice()));
        Some(crate::render::OwnCut {
            origin: Vec2::new(p.x, p.z),
            along: Vec2::new(a.x, a.z).normalize_or_zero(),
            start: o.start,
            step: o.step,
            na: o.na,
            ns: o.ns,
            mine: zone == o.zone,
            bits,
            two: o.two,
        })
    }

    /// Use the same world-space cut before and after the swap. The portal's
    /// eye-dependent upper edge otherwise slices the canopy across the arch.
    /// Keep the walkable footprint independent of this scenery-only extension.
    pub fn scenery_cut(&self, zone: u16, across: bool) -> Option<crate::render::Seam> {
        if self.open_trench && !self.bastok_gate() {
            return self.seam(zone, 10000.0, self.cut(zone)?.across_margin);
        }
        if across { self.seam_across(zone) } else { self.seam_here(zone) }
    }

    fn bastok_gate(&self) -> bool {
        matches!(self.a, 234..=236)
    }

    fn bounded_gate(&self) -> bool {
        self.bastok_gate() || matches!((self.a, self.b), (230, 231 | 100 | 101) | (231, 100))
    }

    /// Bastok has streets behind the gate plane and a harbor alongside
    /// the Markets bridge. Preload as usual, but draw the other scene
    /// only on approach. Side streets must retain their own skyline.
    pub fn on_approach(&self, zone: u16, pos: Vec3) -> bool {
        // The Waters residential stairs are inside the Walls preload circle, far
        // beside the walkway. Bound visibility without changing the open trench's
        // symmetric canopy cut or applying a closed gate's camera/actor masks.
        // Apply the same side-street rule to every city passage, including
        // Port Windurst to Woods. Wide open field seams remain unrestricted.
        if !self.bounded_gate() && !(230..=242).contains(&self.a) {
            return true;
        }
        let Some((n, centre)) = self.face(zone) else { return false };
        // Metalworks has an upper landing directly over the Markets
        // approach. Its floor and camera must never see the lower tunnel.
        if (self.a, self.b) == (235, 237) {
            let Some(door) = self.portal(zone) else { return false };
            if pos.y < door.top - 0.5 || pos.y > door.bottom + 0.5 {
                return false;
            }
        }
        let delta = pos - centre;
        let side = (n.x * delta.z - n.z * delta.x).abs();
        let along = delta.dot(n);
        let width = self.door.approach_half_width.or(self.door.open_half_width).unwrap_or(self.door.half_width);
        along <= self.radius && side <= width + 6.0 + (-along * 0.25).clamp(0.0, 12.0)
    }

    /// At the Port Bastok tunnel a close camera can pass the gate before
    /// the zone packet, or trail it on arrival. Choose the two complementary
    /// portal masks together so the old skyline never fills the opening.
    pub fn eye_across(&self, zone: u16, eye: Vec3) -> bool {
        if !self.bounded_gate() {
            return false;
        }
        let Some((n, p)) = self.face(zone) else { return false };
        let d = eye - p;
        let side = n.x * d.z - n.z * d.x;
        d.dot(n) > 0.0 && side.abs() <= self.door.approach_half_width.or(self.door.open_half_width).unwrap_or(self.door.half_width)
            && ground_dist(eye, p) < self.radius
    }

    pub fn seam_here(&self, zone: u16) -> Option<crate::render::Seam> {
        let c = self.cut(zone)?;
        let mut s = self.seam(zone, c.radius, c.margin)?;
        // The door hides this zone past the face plus its margin, as the disc does (one seam from either side).
        s.portal = self.portal(zone).map(|p| crate::render::Portal {
            normal: -p.normal,
            d: -p.d + c.margin,
            hide_inside: true,
            ..p
        });
        // The other zone's gatehouse stands here: this zone's scenery inside it, above its floor, isn't drawn.
        s.keep = (zone != self.door.zone).then(|| self.keep(zone, false)).flatten();
        if self.union || self.own.is_some() {
            s.portal = None;
            s.keep = None;
            s.radius = 0.0;
        }
        // Outside an ownership grid each zone stops at the face (else both drew their stand-ins there: a shard of
        // the other zone's far mountain over ours).
        if self.own.is_some() {
            s.radius = 1.0e4;
        }
        s.own = self.own_cut(zone);
        Some(s)
    }

    /// The door zone's gatehouse box in `zone`'s coordinates (render::Keep): `draw` to draw the door zone's scenery
    /// inside it as the zone across (whole, not only through the opening), else to hide `zone`'s own inside it.
    fn keep(&self, zone: u16, draw: bool) -> Option<crate::render::Keep> {
        let g = self.gate?;
        let (n, c) = self.face(zone)?;
        // Into the door zone from the face: out of the other zone, or into the door zone (against its way out).
        let inward = if zone == self.door.zone { -n } else { n };
        let (_, xf) = self.from(self.door.zone)?;
        let dy = if zone == self.door.zone { 0.0 } else { xf.transform_point3(Vec3::ZERO).y };
        let floor = g.floor + dy;
        Some(crate::render::Keep {
            centre: c,
            inward,
            depth: g.depth,
            half_side: if draw { g.half_side } else { g.cut_half_side.unwrap_or(g.half_side) },
            outer: g.half_side,
            top: floor - g.height,
            floor,
            draw,
            apron: g.wing_side.unwrap_or_else(|| {
                self.cut(if self.door.zone == self.a { self.b } else { self.a }).map_or(g.half_side, |c| c.radius)
            }),
            wing: g.wing_depth,
        })
    }

    /// `zone`'s cut as the zone across: past its line it is only seen through the door.
    pub fn seam_across(&self, zone: u16) -> Option<crate::render::Seam> {
        let mut s = self.seam(zone, f32::MAX.sqrt(), self.cut(zone)?.across_margin)?;
        s.portal = self.portal(zone);
        // Its gatehouse, seen from the other zone, is drawn whole.
        s.keep = (zone == self.door.zone).then(|| self.keep(zone, true)).flatten();
        // Union: the zone across fills only the gaps in yours (pushed back in depth), so its props needn't stop at
        // the face (12-17, Gustaberg: South's rim trees vanished as you crossed into North).
        s.whole_props = self.union;
        if self.own.is_some() {
            s.portal = None;
            s.keep = None;
            s.own = self.own_cut(zone);
        }
        Some(s)
    }

    /// The door in `zone`'s coordinates, as render::Portal (its plane is the line's, normal towards the other zone).
    pub fn portal(&self, zone: u16) -> Option<crate::render::Portal> {
        let (n, c) = self.face(zone)?;
        // The door's heights are given in its own zone's; the other side's differ by the transform's height.
        let (_, xf) = self.from(self.door.zone)?;
        let dy = if zone == self.door.zone { 0.0 } else { xf.transform_point3(Vec3::ZERO).y };
        // The portal plane: past it (towards this zone's own side) where n.p + d < 0.
        Some(crate::render::Portal {
            normal: n,
            d: -n.dot(c),
            centre: c,
            half_width: self.door.open_half_width.unwrap_or(self.door.half_width),
            stone_blend: self.door.stone_blend,
            top: self.door.top + dy,
            bottom: self.door.bottom + dy,
            hide_inside: false,
            band_in_door: self.band_in_door,
            band_half: if self.band_in_door { self.door.half_width } else { 0.0 },
            band_up: self.band_up,
            band_down: self.band_down,
        })
    }

    /// The line's tag on `zone`'s side (its first four letters, as the client's regions name it).
    pub fn line(&self, zone: u16) -> Option<&str> {
        if zone == self.a {
            Some(&self.a_line)
        } else if zone == self.b {
            Some(&self.b_line)
        } else {
            None
        }
    }
}

/// Yalms across the ground.
fn ground_dist(a: Vec3, b: Vec3) -> f32 {
    ((a.x - b.x).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

/// The nearest seamless border of `zone` within `reach(border)` of `pos`.
pub fn near(zone: u16, pos: Vec3, reach: impl Fn(&Border) -> f32) -> Option<&'static Border> {
    borders()
        .iter()
        .filter_map(|b| Some((ground_dist(b.centre(zone)?, pos), b)))
        .filter(|(d, b)| *d <= reach(b))
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, b)| b)
}

// Sky history is separate from sharing the sun. The field joins keep
// their own light directions, but their cloud layers still need continuity.
pub fn carry_clouds(from: u16, to: u16) -> bool {
    matches!((from, to), (106 | 191, 107) | (107, 106 | 191))
}

// Keep sky history and the mist/haze fade on the same gate pairs.
pub fn ronfaure_gate(from: u16, to: u16) -> bool {
    matches!((from, to), (230, 100 | 101) | (100 | 101, 230) | (231, 100) | (100, 231))
}

pub fn keep_sky(c: Crossing) -> bool {
    carry_clouds(c.from, c.to) || ronfaure_gate(c.from, c.to)
}

#[test]
fn gustaberg_cloud_pairs() {
    for (a,b) in [(106,107),(107,191)] {
        assert!(carry_clouds(a,b) && carry_clouds(b,a));
    }
    assert!(!carry_clouds(234,107));
    assert!(!carry_clouds(106,191));
}

/// A preloaded actor must be visible through the same opening as its floor.
/// Both northern exits send actors from zone 100, at different elevations.
pub fn guest_visible(zone: u16, other: u16, pos: Vec3, eye: Vec3, feet: Vec3) -> bool {
    let Some(b) = visible_border(zone, pos) else { return false };
    let Some((to, xf)) = b.from(zone) else { return false };
    if to != other { return false; }
    // Match draw_neighbour, including ownership grids, side streets,
    // camera crossings and gatehouse cutouts. A point just above the
    // floor avoids rejecting a guard because of a sub-step elevation.
    let swapped = b.eye_across(zone, eye);
    let Some(cut) = b.scenery_cut(to, !swapped) else { return false };
    let point = xf.transform_point3(feet - Vec3::Y * 0.1);
    if hidden(&cut, point, xf.transform_point3(eye)) { return false }
    if !b.bounded_gate() || swapped { return true }
    let Some(p) = b.portal(zone) else { return false };
    let a = (eye - p.centre).dot(p.normal);
    let d = (feet - p.centre).dot(p.normal);
    if d < -0.1 { return false }
    if a >= 0.0 { return true }
    let hit = eye.lerp(feet, -a / (d.max(0.0) - a));
    let delta = hit - p.centre;
    let side = p.normal.x * delta.z - p.normal.z * delta.x;
    side.abs() <= p.half_width && hit.y >= p.top && hit.y <= p.bottom

}

#[test]
fn sandoria_guest_requires_the_active_destination() {
    for b in borders().iter().filter(|b| matches!(b.a, 230..=242)) {
        let (n, mid) = b.face(b.a).unwrap();
        let eye = mid - n * 4.0;
        assert!(!guest_visible(b.a, u16::MAX, eye, eye, mid + n * 3.0));
    }
}

#[test]
fn sandoria_guests_follow_the_opening() {
    for b in borders().iter().filter(|b| b.a == 231 && b.b == 100) {
        let p = b.portal(231).unwrap();
        let mid = Vec3::new(p.centre.x, (p.top + p.bottom) * 0.5, p.centre.z);
        let eye = mid - p.normal * 6.0;
        let guard = mid + p.normal * 3.0;
        assert!(guest_visible(231, 100, eye, eye, guard));
        assert!(!guest_visible(231, 100, eye, eye, guard + Vec3::Z * 20.0));
        assert!(!guest_visible(231, 100, eye, eye, guard - Vec3::Y * 20.0));
        assert!(!guest_visible(231, 100, eye, eye, eye));
    }
}

pub fn visible_border(zone: u16, pos: Vec3) -> Option<&'static Border> {
    // Select among valid approaches. A nearer gate behind a wall must
    // not suppress the open one the player is actually walking through.
    near(zone, pos, |b| if b.on_approach(zone, pos) { b.draw } else { -1.0 })
}

#[allow(dead_code)]
pub fn is_seamless_line(zone: u16, tag: &str) -> bool {
    borders().iter().any(|b| b.line(zone).is_some_and(|l| tag.starts_with(l)))
}

/// A camera's eye, target and up carried into the other zone's coordinates (the other zone is drawn by moving the
/// camera, not its geometry, so its renderer is untouched and can become the main one at the crossing).
pub fn carry_camera(c: &crate::render::Camera, xf: Mat4) -> crate::render::Camera {
    crate::render::Camera {
        eye: xf.transform_point3(c.eye),
        target: xf.transform_point3(c.target),
        up: xf.transform_vector3(c.up),
        fov_y: c.fov_y,
    }
}

/// The client's facing (radians, atan2(x, z) of the forward vector) carried over by `xf`.
pub fn carry_yaw(yaw: f32, xf: Mat4) -> f32 {
    let f = xf.transform_vector3(Vec3::new(yaw.sin(), 0.0, yaw.cos()));
    f.x.atan2(f.z)
}

/// A crossing whose zone-in came but whose new zone isn't drawn yet (`zone` still the old one): the new zone's
/// coordinates back to the old one's, to draw the old zone from where we were for that frame or two.
pub fn before_swap(zone: Option<u16>) -> Option<Mat4> {
    let c = (*CROSSING.lock().unwrap())?;
    (c.arrived && zone == Some(c.from)).then(|| c.xf.inverse())
}

/// Inside the zone you are in's drawn-over footprint at a seamless border (its seam's disc: the zone across's
/// gatehouse stands there): the zone across's ground, once loaded, and the transform into its coordinates. We walk on
/// what we see.
pub fn floor_ground<'a>(
    zone: Option<u16>,
    pos: Vec3,
    preload: &'a Option<super::preload::Preload>,
    back: &'a Option<(u16, super::ground::Ground)>,
) -> Option<(&'a super::ground::Ground, Mat4)> {
    let zone = zone?;
    // Inside the drawn gatehouse; and, between the line and the zone-in, anywhere past the face toward the zone
    // across (we walk on past the cut's disc in that half second, onto this zone's hidden hillside: the dip into
    // Jeuno). Short of the face it is this zone's own floor (going out of Jeuno the line is well short of it).
    let crossing = crossing_now().is_some_and(|c| !c.arrived) && past_face(zone, pos);
    if !in_footprint(Some(zone), pos) && !crossing {
        return None;
    }
    let (to, xf) = near(zone, pos, |b| b.draw)?.from(zone)?;
    // Its preload once ready; until then the ground of the zone just left (kept from the crossing).
    let g = preload
        .as_ref()
        .filter(|p| p.zone == to)
        .and_then(|p| p.ready.as_ref())
        .map(|r| &r.data.1)
        .or_else(|| back.as_ref().filter(|(z, _)| *z == to).map(|(_, g)| g))?;
    (!g.is_empty()).then_some((g, xf))
}

/// Up onto the gatehouse's floor when we stand just under it: we come in off the other zone's ground at the face,
/// up to a yalm lower (Rolanberry's grass is half a yalm under Jeuno's paving there), and walking alone keeps us
/// under it to the crossing, where the settle popped us up.
pub fn onto_floor(g: &super::ground::Ground, p: Vec3) -> Vec3 {
    match g.settle(p.x, p.z, p.y) {
        // Y is down: a smaller y is higher.
        Some(y) if y < p.y && p.y - y <= 1.0 => Vec3::new(p.x, y, p.z),
        _ => p,
    }
}

/// Whether the eye is under the zone across's roof where that zone is drawn (past the border's face): the weather
/// that falls at the camera stops there as under this zone's own (Effects::set_covered). Rain fell inside Jeuno's
/// drawn tunnel from Rolanberry, and in it just after the crossing while the eye was still on the field side.
pub fn covered_across(
    zone: Option<u16>,
    eye: Vec3,
    preload: &Option<super::preload::Preload>,
    back: &Option<(u16, super::ground::Ground)>,
) -> bool {
    let Some(zone) = zone else { return false };
    if !past_face(zone, eye) {
        return false;
    }
    let Some((to, xf)) = visible_border(zone, eye).and_then(|b| b.from(zone)) else { return false };
    let g = preload
        .as_ref()
        .filter(|p| p.zone == to)
        .and_then(|p| p.ready.as_ref())
        .map(|r| &r.data.1)
        .or_else(|| back.as_ref().filter(|(z, _)| *z == to).map(|(_, g)| g));
    g.is_some_and(|g| g.covered(xf.transform_point3(eye)))
}

/// Whether `pos` is past the seam's face toward the zone across (any distance along it).
fn past_face(zone: u16, pos: Vec3) -> bool {
    visible_border(zone, pos)
        .and_then(|b| b.seam_here(zone))
        .is_some_and(|s| s.normal.x * pos.x + s.normal.z * pos.z + s.d > 0.0)
}

/// Whether `pos` stands inside the zone you are in's drawn-over footprint at a seamless border (its seam's disc,
/// past the face: the zone across's gatehouse stands there).
pub fn in_footprint(zone: Option<u16>, pos: Vec3) -> bool {
    let Some(zone) = zone else { return false };
    let Some(b) = visible_border(zone, pos) else { return false };
    // An ownership mask: we stand on the zone across's ground wherever it draws the column.
    if let Some(o) = b.own_cut(zone) {
        return o.mine_at(pos) == Some(false);
    }
    let Some(s) = b.seam_here(zone) else { return false };
    // Out to where the zone across's floor is drawn: from our cut (the face plus our margin) back by its across
    // margin (Jeuno's paving runs a yalm past the face over Rolanberry's grass: we walk on it there, not under it).
    let across = b.from(zone).and_then(|(to, _)| b.cut(to)).map_or(0.0, |c| c.across_margin);
    let off = Vec2::new(pos.x - s.centre.x, pos.z - s.centre.z);
    if s.normal.x * pos.x + s.normal.z * pos.z + s.d + across > 0.0 && off.length_squared() < s.radius * s.radius {
        return true;
    }
    // Ours: anywhere in the zone across's gatehouse drawn here, the whole tunnel, not just the disc. Back over the
    // line after a crossing out of it, the line is ignored until stepped off (the arrival latch), so you can walk
    // on into the tunnel past the disc: there this zone's own hidden hillside was the floor, and you sank to the
    // knees in the paving.
    if zone != b.door.zone
        && let Some(k) = b.keep(zone, false)
    {
        let d = Vec2::new(pos.x - k.centre.x, pos.z - k.centre.z);
        let inward = Vec2::new(k.inward.x, k.inward.z);
        let along = d.dot(inward);
        let side = d.perp_dot(inward).abs();
        return (0.0..k.depth).contains(&along) && side < k.half_side;
    }
    false
}

/// The zone you are in's cut this frame (main_seam), for the camera: what isn't drawn doesn't stop it.
static CAM_SEAM: std::sync::Mutex<Option<crate::render::Seam>> = std::sync::Mutex::new(None);

pub fn set_cam_seam(s: Option<crate::render::Seam>) {
    *CAM_SEAM.lock().unwrap() = s;
}

thread_local! {
    /// The zone across's ground, its transform and seam while the camera steps (`set_cam_across`): its walls stop
    /// the camera too, where drawn (else the camera passed through the gatehouse's walls before the crossing and was
    /// pushed in after it: the jitter coming into Jeuno).
    static CAM_ACROSS: std::cell::Cell<Option<(*const super::ground::Ground, Mat4, crate::render::Seam)>> =
        const { std::cell::Cell::new(None) };
}

/// For the camera's step that follows (until clear_cam_across): the zone across's walls stop the camera too. The
/// caller must not change or drop `preload` / `back` before clear_cam_across.
pub fn set_cam_across(
    zone: Option<u16>,
    pos: Vec3,
    preload: &Option<super::preload::Preload>,
    back: &Option<(u16, super::ground::Ground)>,
) {
    let across = zone.and_then(|zone| {
        let b = visible_border(zone, pos)?;
        // A union border's two grounds are near copies of each other: the camera keeps to the zone you are in (the one
        // just left, drawn across, was hit by the camera behind you and pulled it in for a frame: Batallia / Jugner).
        if b.union {
            return None;
        }
        let (to, xf) = b.from(zone)?;
        let g = preload
            .as_ref()
            .filter(|p| p.zone == to)
            .and_then(|p| p.ready.as_ref())
            .map(|r| &r.data.1)
            .or_else(|| back.as_ref().filter(|(z, _)| *z == to).map(|(_, g)| g))
            .filter(|g| !g.is_empty())?;
        Some((g as *const super::ground::Ground, xf, b.seam_across(to)?))
    });
    CAM_ACROSS.with(|c| c.set(across));
}

pub fn clear_cam_across() {
    CAM_ACROSS.with(|c| c.set(None));
}

/// The zone across's nearest drawn wall on the camera's ray from -> to, in this zone's coordinates (Ground::cam_ray).
pub fn cam_ray_across(me: *const super::ground::Ground, from: Vec3, to: Vec3) -> Option<Vec3> {
    let (g, xf, seam) = CAM_ACROSS.with(|c| c.get())?;
    if std::ptr::eq(g, me) {
        return None;
    }
    // SAFETY: set_cam_across .. clear_cam_across brackets the camera's step, which changes neither ground's owner.
    let g = unsafe { &*g };
    let (a, b) = (xf.transform_point3(from), xf.transform_point3(to));
    let dir = (b - a).normalize_or_zero();
    let mut start = a;
    for _ in 0..8 {
        let hit = g.cam_ray_drawn_pub(start, b)?;
        if !hidden(&seam, hit, b) {
            return Some(xf.inverse().transform_point3(hit));
        }
        start = hit + dir * 0.05;
        if (b - start).dot(dir) <= 0.0 {
            return None;
        }
    }
    None
}

/// Whether the zone you are in's scenery at `p` is hidden by its seam, seen from `eye` (zone.wgsl seam_cut).
pub fn cam_hidden(p: Vec3, eye: Vec3) -> bool {
    let Some(s) = *CAM_SEAM.lock().unwrap() else { return false };
    hidden(&s, p, eye)
}

/// zone.wgsl `seam_cut` on the CPU.
pub fn hidden(s: &crate::render::Seam, p: Vec3, eye: Vec3) -> bool {
    if let Some(mine) = s.own.and_then(|o| o.mine_at(p)) {
        return !mine;
    }
    let in_keep = |k: &crate::render::Keep, floor_pad: f32| {
        let o = Vec2::new(p.x - k.centre.x, p.z - k.centre.z);
        let along = o.dot(Vec2::new(k.inward.x, k.inward.z));
        let side = o.dot(Vec2::new(-k.inward.z, k.inward.x));
        (0.0..=k.depth).contains(&along) && side.abs() <= k.half_side && p.y >= k.top && p.y <= k.floor + floor_pad
    };
    if let Some(k) = s.keep.filter(|k| !k.draw) {
        if in_keep(&k, -0.05) {
            return true;
        }
        if p.y > k.floor + 0.05 && in_keep(&k, 1.0e6) {
            return false;
        }
    }
    // The door zone short of the face: only across the other zone's footprint (zone.wgsl).
    if let Some(k) = s.keep.filter(|k| k.draw) {
        let o = Vec2::new(p.x - k.centre.x, p.z - k.centre.z);
        let al = o.dot(Vec2::new(k.inward.x, k.inward.z));
        let low = al < 0.0 || (al < k.wing && p.y > k.floor - 1.0);
        if low && o.dot(Vec2::new(-k.inward.z, k.inward.x)).abs() > k.apron {
            return true;
        }
    }
    let off = Vec2::new(p.x - s.centre.x, p.z - s.centre.z);
    let past = |q: Vec3| s.normal.x * q.x + s.normal.z * q.z + s.d > 0.0;
    let within = |q: Vec3| Vec2::new(q.x - s.centre.x, q.z - s.centre.z).length_squared() < s.radius * s.radius;
    // The eye itself inside the cut footprint (in the gatehouse, past the face): all of this zone past it goes, not
    // just the disc (else this zone's far scenery shows through the gatehouse's far mouth).
    if past(p) && (off.length_squared() < s.radius * s.radius || past(eye) && within(eye)) {
        return true;
    }
    let Some(q) = s.portal else { return false };
    let sp = q.normal.x * p.x + q.normal.z * p.z + q.d;
    let se = q.normal.x * eye.x + q.normal.z * eye.z + q.d;
    if sp < 0.0 && se > 0.0 {
        let x = eye + (p - eye) * (se / (se - sp));
        let side = Vec2::new(-q.normal.z, q.normal.x);
        let lat = side.dot(Vec2::new(x.x - q.centre.x, x.z - q.centre.z));
        let inside = lat.abs() <= q.half_width && x.y >= q.top && x.y <= q.bottom;
        if !inside && !q.hide_inside && s.keep.is_some_and(|k| k.draw && in_keep(&k, 1.0)) {
            return false;
        }
        // Beside the gatehouse (zone.wgsl): not hidden through the opening.
        if inside && q.hide_inside {
            if let Some(k) = s.keep.filter(|k| !k.draw) {
                let o = Vec2::new(p.x - k.centre.x, p.z - k.centre.z);
                let along = o.dot(Vec2::new(k.inward.x, k.inward.z));
                if (0.0..=k.depth).contains(&along) && o.dot(Vec2::new(-k.inward.z, k.inward.x)).abs() > k.half_side {
                    return false;
                }
            }
        }
        return if q.hide_inside { inside } else { !inside };
    }
    false
}

/// Use a sample inside the actual trench while the carried camera is in
/// the other map's placeholder terrain. Both renderers use the same rule.
pub fn scenery_eye(zone: u16, eye: Vec3) -> Vec3 {
    let Some(b) = visible_border(zone, eye).filter(|b| b.open_trench) else { return eye };
    let Some((n, c)) = b.face(zone) else { return eye };
    let delta = eye - c;
    let d = delta.dot(n);
    let lateral = Vec3::new(-n.z, 0.0, n.x);
    if d <= -4.0 || delta.dot(lateral).abs() > 15.0 {
        return eye;
    }
    let t = smooth((d + 4.0) / 4.0);
    eye - n * (d + 4.0) * t - lateral * delta.dot(lateral) * t
}

/// Each frame, before the zone pass: the zone you are in is cut past a seamless border within its draw range.
pub fn main_seam(zone: Option<u16>, pos: Vec3) -> Option<crate::render::Seam> {
    let zone = zone?;
    visible_border(zone, pos).and_then(|b| b.seam_here(zone))
}

/// Each frame, after the zone pass: the zone across a seamless border within its draw range, once loaded (the
/// preload, client/preload.rs), over the same colour and depth, its camera carried into its coordinates. It takes
/// the main zone's lighting and clipping for now (its own weather and hour come with the seam work).
#[allow(clippy::too_many_arguments)]
pub fn draw_neighbour(
    (zone, pos, preload, back): (
        Option<u16>,
        Vec3,
        &mut Option<super::preload::Preload>,
        &mut Option<(u16, crate::render::ZoneRenderer)>,
    ),
    main: &mut crate::render::ZoneRenderer,
    gpu: &crate::render::Gpu,
    encoder: &mut wgpu::CommandEncoder,
    color: &wgpu::TextureView,
    depth: &wgpu::TextureView,
    camera: &crate::render::Camera,
    aspect: f32,
) -> bool {
    let Some(zone) = zone else { return false };
    let Some(border) = visible_border(zone, pos) else { return false };
    let Some((to, xf)) = border.from(zone) else { return false };
    // The zone across: its preload once ready; until then the zone just left, kept from the crossing.
    // The zone just left stays until the preload of it is wholly on the GPU: a half-streamed zone shows holes and
    // untextured (black) walls for a moment.
    let have_back = back.as_ref().is_some_and(|(z, _)| *z == to);
    let ready = preload
        .as_mut()
        .filter(|p| p.zone == to)
        .and_then(|p| p.ready.as_mut())
        .filter(|r| !have_back || r.gpu.0.ready(gpu));
    // Handing over from the zone just left to its preload: its lamps' lights as they were last lit go along (the
    // zone across's effects don't run: its walls kept the lamplight they had, instead of going dark at once).
    if let (Some(r), Some((_, b))) = (ready.as_ref(), back.as_ref().filter(|_| have_back)) {
        let n = b.lights.size().min(r.gpu.0.lights.size());
        encoder.copy_buffer_to_buffer(&b.lights, 0, &r.gpu.0.lights, 0, n);
    }
    if ready.is_some() || back.as_ref().is_some_and(|(z, _)| *z != to) {
        drop_later(back.take());
    }
    // Ours: its camera list under the carried eye, as it is drawn when you stand in it (Windurst Woods' far trees
    // showed from East Sarutabaruta, then went at the crossing: drawn across with no list, then with its own).
    let list = ready.as_ref().map_or(0, |rd| {
        let eye = scenery_eye(to, xf.transform_point3(camera.eye));
        match rd.data.1.camera_list(eye) {
            0 => list_probe(to, eye).map_or(0, |e| rd.data.1.camera_list(e)),
            l => l,
        }
    });
    let have_list = ready.is_some();
    let r = match (ready, back.as_mut()) {
        (Some(ready), _) => &mut ready.gpu.0,
        (None, Some((_, r))) => r,
        _ => return false,
    };
    // Its night as when it was the zone you were in: its lamps on their scenery, each lamp's level (Modern nights),
    // with the flicker's clock running on (else its walls lit differently until the crossing, then snapped).
    if across_night() != Some(to) {
        // Its own light is the copy's (seamless_fx.rs); without one, none (not the one it had as the zone you were in).
        r.own_light = None;
    }
    if across_night() == Some(to) {
        // Its own (seamless_fx.rs), set after its effects last frame.
    } else if let Some((night, scale, lamps)) = zone_night(to) {
        r.night = [night[0], main.night[1], night[2], night[3]];
        r.slot_scale = scale;
        let key = r as *const crate::render::ZoneRenderer as usize;
        if let Some(l) = lamps.filter(|_| LAMPS_ON.lock().unwrap().replace((to, key)) != Some((to, key))) {
            r.set_lamps(gpu, &l, true);
        }
    } else {
        r.night = [0.0; 4];
    }
    // Under its own light (this hour, its weather data) where known, with the sky, clear colour and fog of the zone
    // you are in (which draws the sky); else the zone you are in's.
    let own = across_light(to).or_else(|| last_light(to)).map(|mut l| {
        if let Some(m) = main.lighting {
            (l.fog, l.fog_start, l.fog_end, l.clear, l.sky) = (m.fog, m.fog_start, m.fog_end, m.clear, m.sky);
        }
        l
    });
    (r.lighting, r.light_boost) = (own.or(main.lighting), main.light_boost);
    // Its own draw distance (as it is drawn when you stand in it), so none of its scenery comes or goes as you cross.
    r.clip = clip_of(to).unwrap_or(main.clip);
    // Drawn as the zone you are in is (no change in look when it becomes it).
    (r.bump_mode, r.smooth_lights, r.mod_clear, r.mod_ambient) =
        (main.bump_mode, main.smooth_lights, main.mod_clear, main.mod_ambient);
    // The zone across draws only on its own side of the line, all of it; not its stand-ins for this zone.
    let swapped = border.eye_across(zone, camera.eye);
    if border.open_trench || border.bounded_gate() {
        main.seam = border.scenery_cut(zone, swapped);
    }
    if border.shared_sun || border.open_trench {
        // Preloads start with tree effects disabled. Refresh even the retained
        // renderer so a handoff cannot switch leaf light or soft edges on/off.
        r.trees = super::timeless::daylight::trees_across(main.trees, zone, to);
        r.wet = main.wet;
        r.shadow_level = main.shadow_level;
        r.shadow_soft = main.shadow_soft;
    }
    r.seam = border.scenery_cut(to, !swapped);
    // Its light blended with ours near the face; ours, next frame, with its light as drawn now.
    r.light_blend = border.light_plane(to).zip(main.lighting).map(|(plane, other)| crate::render::LightBlend { plane, other });
    r.set_seam_hidden(gpu, &hidden_of(to, true));
    // It draws first: it clears and draws the sky; the zone you are in then draws over it.
    (r.clear_color, r.clear_depth) = (true, true);
    // The zone just left (no preload yet) keeps the list it was drawn with as the zone you were in (its far view
    // popped in for a moment at the crossing, drawn with none).
    if have_list {
        let far = main.camera_far().map(|f| reach_of(to).filter(|d| *d > 0.0).unwrap_or(f));
        r.set_camera_list(gpu, list, far);
    }
    // Ours: pushed back a hair in depth (1e-5 of NDC: ~0.01 yalm at 10 yalms), so where the two zones' copies of one
    // surface lie together (the tunnel floor at the line, drawn by both) the zone you are in wins every pixel instead
    // of the two shimmering over each other.
    let carried = carry_camera(camera, xf);
    let push = Mat4::from_cols(glam::Vec4::X, glam::Vec4::Y, glam::Vec4::Z, glam::Vec4::new(0.0, 0.0, 1.0e-5, 1.0));
    r.vp_override = Some(push * carried.view_proj(aspect));
    r.render(gpu, encoder, color, depth, &carried, aspect, &[]);
    r.vp_override = None;
    true
}

/// A zone change from `from` to `to` over a seamless border: the transform from `from`'s coordinates to `to`'s.
pub fn crossing(from: Option<u16>, to: u16) -> Option<Mat4> {
    let from = from?;
    borders().iter().find_map(|b| b.from(from).filter(|(t, _)| *t == to).map(|(_, xf)| xf))
}

/// Whether `pos` is within a seamless line's door (lines that aren't seamless: always).
pub fn through_door(zone: u16, tag: &str, pos: Vec3) -> bool {
    let Some(b) = borders().iter().find(|b| b.line(zone).is_some_and(|l| tag.starts_with(l))) else { return true };
    // Both floors overlap in map view. The line, like the camera and
    // scenery, must be restricted to the lower passage.
    if (b.a, b.b) == (235, 237) && !b.on_approach(zone, pos) {
        return false;
    }
    let (Some(n), Some(c)) = (b.out_of(zone), b.centre(zone)) else { return true };
    let side = Vec3::new(-n.z, 0.0, n.x).normalize_or_zero();
    if (pos - c).dot(side).abs() > b.door.half_width + 0.5 {
        return false;
    }
    // Ours: and only standing on the gatehouse's floor, not under it. Under the floor (fallen through onto this
    // zone's own ground beneath it) the crossing put you in the other zone off its floor, where the zone you were
    // drawn as and the zone you stood in no longer agreed, and you stuck.
    if let Some(g) = b.gate {
        let dy = if zone == b.door.zone {
            0.0
        } else {
            b.from(b.door.zone).map_or(0.0, |(_, xf)| xf.transform_point3(Vec3::ZERO).y)
        };
        // Y is down: deeper than 1.5 under the floor is under it.
        if pos.y > g.floor + dy + 1.5 {
            log::warn!("seamless: line {tag} under the gatehouse's floor (y {:.2}); not crossing", pos.y);
            return false;
        }
    }
    true
}

/// A seamless crossing under way: the zone line was asked for with the zone across loaded, so the zone change shows
/// no fade and no loading screen; the old zone stays drawn until the new one (the preload) takes over. `xf`: the old
/// zone's coordinates to the new one's.
#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub since: std::time::Instant,
    pub from: u16,
    pub to: u16,
    pub xf: Mat4,
    // Distinct passages can have identical transforms, e.g. both Ronfaure paths.
    return_line: &'static str,
    /// The zone-in came; the crossing ends once we stand in the new zone.
    pub arrived: bool,
}

static CROSSING: std::sync::Mutex<Option<Crossing>> = std::sync::Mutex::new(None);

/// How long a crossing may wait for its zone-in before the usual fade takes over (a refused line, a slow server).
const CROSSING_WAIT: f32 = 6.0;

pub fn wait_for_overlap(zone: u16, tag: &str, preload: &super::preload::Preload) -> bool {
    // A cold login in an overlapping district can trigger a transfer on the
    // first settled frame. Only wait for an already-running load of that
    // exact destination. A slow or failed preload still gets normal zoning.
    !preload.claimed
        && preload.ready.is_none()
        && preload.started.elapsed().as_millis() < 1500
        && borders().iter().any(|b| {
            b.cross_at_line
                && b.line(zone).is_some_and(|l| tag.starts_with(l))
                && b.from(zone).is_some_and(|(to, _)| to == preload.zone)
        })
}

fn departure(zone: u16, tag: &str) -> Option<Crossing> {
    let border = borders().iter().find(|b| b.line(zone).is_some_and(|line| tag.starts_with(line)))?;
    let (to, xf) = border.from(zone)?;
    Some(Crossing {
        since: std::time::Instant::now(),
        from: zone,
        to,
        xf,
        return_line: border.line(to)?,
        arrived: false,
    })
}

/// A zone line asked for: a seamless crossing if it is a seamless border's and the zone across is loaded.
pub fn begin(zone: Option<u16>, tag: &str, preload: &Option<super::preload::Preload>) -> bool {
    let Some(route) = zone.and_then(|z| departure(z, tag)) else { return false };
    let to = route.to;
    let ready = preload.as_ref().is_some_and(|p| p.zone == to && p.ready.is_some());
    log::info!(
        "seamless: crossing to zone {to} ({})",
        if ready { "no fade" } else { "not loaded yet: the usual fade" }
    );
    *CROSSING.lock().unwrap() = ready.then_some(route);
    ready
}

/// The crossing under way, if any (one that waited too long for its zone-in is dropped).
pub fn crossing_now() -> Option<Crossing> {
    let mut c = CROSSING.lock().unwrap();
    if c.is_some_and(|x| !x.arrived && x.since.elapsed().as_secs_f32() > CROSSING_WAIT) {
        log::info!("seamless: no zone-in in {CROSSING_WAIT} s; the usual fade");
        *c = None;
    }
    *c
}

/// The zone-in for the crossing (`zone` the new zone): marks it arrived; None if this zone-in is not the crossing's.
pub fn arrive(zone: u16) -> Option<Crossing> {
    let mut c = CROSSING.lock().unwrap();
    match c.as_mut() {
        Some(x) if x.to == zone => {
            x.arrived = true;
            start_morph(zone);
            *LAST.lock().unwrap() = Some((*x, std::time::Instant::now()));
            Some(*x)
        }
        _ => {
            *c = None;
            None
        }
    }
}

/// The last seamless crossing and when it arrived (the minimap's cross-fade reads it).
static LAST: std::sync::Mutex<Option<(Crossing, std::time::Instant)>> = std::sync::Mutex::new(None);

/// The seamless crossing into `zone` that arrived within `secs`, if any.
pub fn recent(zone: u16, secs: f32) -> Option<Crossing> {
    LAST.lock().unwrap().filter(|(c, at)| c.to == zone && at.elapsed().as_secs_f32() < secs).map(|(c, _)| c)
}

/// Each zone's draw distance (ZoneRenderer.clip) as last drawn while it was the zone you are in, or reckoned from its
/// weather data (`clip_from`): the zone across is drawn with its own.
static CLIPS: std::sync::Mutex<Vec<(u16, [f32; 2])>> = std::sync::Mutex::new(Vec::new());

/// Ours: each zone's retail reach (ZoneRenderer::retail_reach: where its camera list's reach ends past Retail Draw
/// Distance), so the zone across's far scenery past it is chosen by its own reach, not the zone you are in's.
static REACHES: std::sync::Mutex<Vec<(u16, f32)>> = std::sync::Mutex::new(Vec::new());

pub fn note_reach(zone: u16, reach: f32) {
    let mut r = REACHES.lock().unwrap();
    match r.iter_mut().find(|e| e.0 == zone) {
        Some(e) => e.1 = reach,
        None => r.push((zone, reach)),
    }
}

fn reach_of(zone: u16) -> Option<f32> {
    REACHES.lock().unwrap().iter().find(|e| e.0 == zone).map(|e| e.1)
}

pub fn note_clip(zone: u16, clip: [f32; 2]) {
    let mut c = CLIPS.lock().unwrap();
    match c.iter_mut().find(|e| e.0 == zone) {
        Some(e) => e.1 = clip,
        None => c.push((zone, clip)),
    }
}

pub fn clip_of(zone: u16) -> Option<[f32; 2]> {
    CLIPS.lock().unwrap().iter().find(|e| e.0 == zone).map(|e| e.1)
}

/// The zone across a border near `pos`, if any (within its draw range).
pub fn across(zone: Option<u16>, pos: Vec3) -> Option<u16> {
    let zone = zone?;
    visible_border(zone, pos)?.from(zone).map(|(to, _)| to)
}

/// Each zone's night as last drawn while it was the zone you are in: Uniforms::night, the slot levels and the lamps
/// set on its scenery (ZoneRenderer::set_lamps): the zone across is drawn with its own.
type Night = ([f32; 4], [f32; crate::render::LIGHTS], Option<Vec<(Vec3, u32)>>);
static NIGHTS: std::sync::Mutex<Vec<(u16, Night)>> = std::sync::Mutex::new(Vec::new());
/// The zone and renderer the cached lamps were last set on (set once per renderer).
static LAMPS_ON: std::sync::Mutex<Option<(u16, usize)>> = std::sync::Mutex::new(None);

/// The zone whose night (lamps, levels, uniform) the zone across's own effects keep this frame (seamless_fx.rs):
/// draw_neighbour leaves it as they set it, instead of the cached night.
static ACROSS_NIGHT: std::sync::Mutex<Option<u16>> = std::sync::Mutex::new(None);

/// Ours: whether each side of the border drawn now wants the player's own light ([here, across]); each side lights it
/// if either does (night.rs State::carried).
static OWN_WANT: [std::sync::atomic::AtomicBool; 2] =
    [std::sync::atomic::AtomicBool::new(false), std::sync::atomic::AtomicBool::new(false)];

/// This zone (`across` false) or the zone across wants the player's light; returns whether the other side does.
pub fn own_light_want(across: bool, want: bool) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    OWN_WANT[across as usize].store(want, Relaxed);
    OWN_WANT[!across as usize].load(Relaxed)
}

pub fn set_across_night(zone: Option<u16>) {
    *ACROSS_NIGHT.lock().unwrap() = zone;
}

fn across_night() -> Option<u16> {
    *ACROSS_NIGHT.lock().unwrap()
}

/// The zone across's own light this frame (client/mod.rs world_lighting).
static ACROSS_LIGHT: std::sync::Mutex<Option<(u16, crate::dat::weather::Lighting)>> = std::sync::Mutex::new(None);

pub fn set_across_light(l: Option<(u16, crate::dat::weather::Lighting)>) {
    if let Some((z, l)) = l {
        note_light(z, l);
    }
    *ACROSS_LIGHT.lock().unwrap() = l;
}

/// Ours: each zone's light as last drawn (as the zone you are in or the zone across), for the frame or two after a
/// crossing before the zone just left has its own across light worked out (it was drawn under the new zone's light
/// for that frame: one dark frame of the tunnel at night).
static LAST_LIGHT: std::sync::Mutex<Vec<(u16, crate::dat::weather::Lighting, std::time::Instant)>> =
    std::sync::Mutex::new(Vec::new());

pub fn note_light(zone: u16, l: crate::dat::weather::Lighting) {
    let mut v = LAST_LIGHT.lock().unwrap();
    v.retain(|e| e.0 != zone);
    v.push((zone, l, std::time::Instant::now()));
}

fn last_light(zone: u16) -> Option<crate::dat::weather::Lighting> {
    LAST_LIGHT.lock().unwrap().iter().find(|e| e.0 == zone && e.2.elapsed().as_secs_f32() < 2.0).map(|e| e.1)
}

fn across_light(zone: u16) -> Option<crate::dat::weather::Lighting> {
    ACROSS_LIGHT.lock().unwrap().filter(|(z, _)| *z == zone).map(|(_, l)| l)
}

pub fn note_night(zone: u16, night: [f32; 4], scale: &[f32; crate::render::LIGHTS], lamps: Option<&[(Vec3, u32)]>) {
    let mut n = NIGHTS.lock().unwrap();
    let i = match n.iter().position(|e| e.0 == zone) {
        Some(i) => i,
        None => {
            n.push((zone, ([0.0; 4], [0.0; crate::render::LIGHTS], None)));
            n.len() - 1
        }
    };
    let e = &mut n[i].1;
    (e.0, e.1) = (night, *scale);
    if let Some(l) = lamps {
        e.2 = Some(l.to_vec());
    }
}

/// The slot levels the zone was last drawn with (seamless crossings: kept until its own are worked out).
pub fn night_scale(zone: u16) -> Option<[f32; crate::render::LIGHTS]> {
    NIGHTS.lock().unwrap().iter().find(|e| e.0 == zone).map(|e| e.1.1).filter(|s| s.iter().any(|v| *v != 0.0))
}

fn zone_night(zone: u16) -> Option<Night> {
    NIGHTS.lock().unwrap().iter().find(|e| e.0 == zone).map(|e| e.1.clone())
}

/// Whether to log the light this frame: from a crossing's start until 6 s after its zone-in, ten times a second.
/// The seamless traces (light 10 a second, camera every frame) only with FFXI_SEAM_TRACE set: written every frame
/// to the log, they cost frames of 11-38 ms of their own on Windows (the "movement" spikes near every crossing).
pub fn tracing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("FFXI_SEAM_TRACE").is_some())
}

pub fn trace_due(zone: Option<u16>) -> bool {
    if !tracing() {
        return false;
    }
    static NEXT: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
    let on = crossing_now().is_some() || zone.is_some_and(|z| recent(z, 6.0).is_some());
    if !on {
        return false;
    }
    let mut n = NEXT.lock().unwrap();
    let now = std::time::Instant::now();
    if n.is_some_and(|t| now < t) {
        return false;
    }
    *n = Some(now + std::time::Duration::from_millis(100));
    true
}

/// How long the light takes to turn from the zone left behind into the new one's, after a crossing with no fade.
pub const MORPH_SECS: f32 = 4.0;

/// The last light (env) drawn, and a turn under way from the old zone's light (since when).
struct Light {
    last: Option<crate::dat::weather::Env>,
    from: Option<(crate::dat::weather::Env, std::time::Instant)>,
    /// The new zone's scenery light as drawn from across the border.
    from_scene: Option<crate::dat::weather::Env>,
}

static LIGHT: std::sync::Mutex<Light> = std::sync::Mutex::new(Light { last: None, from: None, from_scene: None });

/// Smoothstep: eases in and out, so the turn has no visible start or end.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Each frame, the zone's light (its weather's env at this minute): over the 4 s after a seamless crossing, the old
/// zone's light turning into it (sun and ambient colours, fog colour and distances, sky, the characters' light, and so
/// the shadows with the sun). Otherwise as it is.
/// The zone across's environment as last drawn (before easing): a crossing into it turns its scenery's light from
/// this, not from the old zone's.
static ACROSS_ENV: std::sync::Mutex<Option<(u16, crate::dat::weather::Env)>> = std::sync::Mutex::new(None);

pub fn set_across_env(e: Option<(u16, crate::dat::weather::Env)>) {
    *ACROSS_ENV.lock().unwrap() = e;
}

/// Ours: at a `cross_at_line` border the sky (its colours, the clear colour, the fog) turns by where you stand, not at
/// the crossing: halfway to the zone across's at the line, all its own SKY_REACH yalms either side (the sky seen
/// through the tunnel was this zone's, then the other's in one step at the crossing). (other zone, its share)
static SKY_SHARE: std::sync::Mutex<Option<(u16, f32)>> = std::sync::Mutex::new(None);
const SKY_REACH: f32 = 15.0;

/// Rotate only after easing and the daylight preset. The two frames differ by
/// the map yaw at every position. Reverse traversal swaps the weights.
pub fn turn_sun(l: &mut crate::dat::weather::Lighting, angle: f32) {
    if l.fixed || angle == 0.0 {
        return;
    }
    let m = rot_y(angle);
    for d in [&mut l.dir, &mut l.actor_dir] {
        *d = m.transform_vector3(*d);
    }
    for i in [0, 2] {
        l.two[i] = m.transform_vector3(l.two[i]);
    }
}

fn sky_weight(b: &Border, z: u16, pos: Vec3) -> Option<f32> {
    let (n, c) = if b.cross_at_face {
        b.face(z)?
    } else if b.shared_sun {
        // Both line centres expressed in the same frame, including lateral offsets.
        let (other, _) = b.from(z)?;
        let (_, back) = b.from(other)?;
        (b.out_of(z)?, (b.centre(z)? + back.transform_point3(b.centre(other)?)) * 0.5)
    } else {
        (b.out_of(z)?, b.centre(z)?)
    };
    let delta = Vec2::new(pos.x - c.x, pos.z - c.z);
    let d = delta.dot(Vec2::new(n.x, n.z).normalize_or_zero());
    let k = smooth((d + SKY_REACH) / (2.0 * SKY_REACH));
    let radius = delta.length();
    let fade = if b.shared_sun { smooth((60.0 - radius) / 15.0) } else { 1.0 };
    // West Ronfaure also has a Swift exit to the same city, 40 yalms
    // sideways. Fade the stitched sky out before reaching that approach.
    let lateral = if b.a_line == "z6f2" {
        let side = (n.x * delta.y - n.z * delta.x).abs();
        smooth((30.0 - side) / 10.0)
    } else {
        1.0
    };
    (radius < 60.0).then_some(k * fade * lateral)
}

/// Set the environment mix and return the main and neighbour light rotations.
pub fn set_sky_share(zone: Option<u16>, pos: Vec3, to: Option<u16>) -> (f32, Option<f32>) {
    let mut turns = (0.0, None);
    let share = zone.and_then(|z| {
        // Two gates can lead to the same map. Match the scenery renderer's choice.
        near(z, pos, |b| b.draw).filter(|b| b.cross_at_line).and_then(|b| {
            let (other, _) = b.from(z)?;
            let k = sky_weight(b, z, pos).unwrap_or(0.0);
            if b.shared_sun {
                if Some(other) != to {
                    return None;
                }
                let yaw = if z == b.a { b.yaw } else { -b.yaw };
                turns = (-yaw * k, Some(yaw * (1.0 - k)));
                return Some((other, k));
            }
            (k > 0.001).then_some((other, k))
        })
    });
    *SKY_SHARE.lock().unwrap() = share;
    turns
}

/// Offscreen two-zone preview. Use the eye as the observer when no player is present.
pub fn preview_sun(
    border: &Border,
    zone: u16,
    eye: Vec3,
    minute: f32,
    modern: bool,
    here: crate::dat::weather::Env,
    there: crate::dat::weather::Env,
) -> (crate::dat::weather::Lighting, crate::dat::weather::Lighting) {
    use crate::dat::weather::{Env, Lighting};
    let k = sky_weight(border, zone, eye).unwrap_or(0.0);
    let mixed = Env::lerp(&here, &there, k);
    let mut l = Lighting::from_env(&mixed, minute);
    if modern {
        super::timeless::daylight::apply(&mut l, minute);
    }
    let mut other = l;
    l.draw_dist = here.draw_dist;
    other.draw_dist = there.draw_dist;
    let yaw = if zone == border.a { border.yaw } else { -border.yaw };
    turn_sun(&mut l, -yaw * k);
    turn_sun(&mut other, yaw * (1.0 - k));
    (l, other)
}

/// With local DATs, measure the floor discontinuity across the rendered join,
/// including both limits of the overlapping ground used by in_footprint.
#[test]
#[ignore]
fn windurst_ground_profiles() {
    measure_ground_profiles(238..=241);
}

#[test]
#[ignore]
fn sandoria_ground_profiles() {
    measure_ground_profiles(230..=232);
}

#[test]
#[ignore]
fn bastok_ground_profiles() {
    measure_ground_profiles(234..=236);
}

#[cfg(test)]
fn measure_ground_profiles(zones: std::ops::RangeInclusive<u16>) {
    use super::ground::Ground;
    use crate::{config::Config, dat};
    let dir = Config::load().ffxi_dir();
    let index = dat::DatIndex::open(&dir).unwrap();
    let keys = dat::zone::Keys::from_ffximain(&std::fs::read(dat::ffximain(&dir)).unwrap()).unwrap();
    let load = |zone: u16| {
        let file = index.read(dat::zone::file_id(zone as u32)).unwrap();
        let mut scene = dat::zone::load_scene(&keys, &file).unwrap();
        dress(zone, &mut scene);
        Ground::build(&scene)
    };
    for b in borders().iter().filter(|b| zones.contains(&b.a) && b.shared_sun) {
        let (a, c) = (load(b.a), load(b.b));
        let (n, mut origin) = b.face(b.a).unwrap();
        origin.y = match (b.a, b.b) {
            (238, 115) | (241, 116) => -5.0,
            (240, 115) => -8.0,
            (240, 241) => -7.8,
            (230, 231) => -2.0,
            (230, _) => 0.0,
            (231, 100) if b.a_line == "z6f8" => -4.0,
            (231, 100) => 7.0,
            (231, _) => 12.0,
            (234, 107) => -1.5,
            (234, 235) => 12.0,
            (234, 172) => -8.3,
            (235, 237) => -10.0,
            (235, 107) => -10.2,
            (236, 106) => 8.32,
            _ => -2.5,
        };
        let lateral = Vec3::new(-n.z, 0.0, n.x);
        for at in [-b.b_cut.across_margin, 0.0, b.a_cut.across_margin] {
            let mut worst = 0.0_f32;
            let mut missing = 0;
            for i in -8..=8 {
                let p = origin + n * at + lateral * (i as f32 * (b.door.half_width - 0.25).min(2.0) / 8.0);
                let q = b.a_to_b().transform_point3(p);
                let left = a.settle(p.x, p.z, p.y);
                let right = c.settle(q.x, q.z, q.y).map(|y| y - b.offset[1]);
                if let (Some(x), Some(y)) = (left, right) {
                    worst = worst.max((x - y).abs());
                    if i == 0 {
                        println!("{} at {at}: centre {x:.3} / {y:.3}", b.name);
                    }
                } else {
                    missing += 1;
                }
            }
            println!("  max gap {worst:.4}, missing {missing}/17");
            if b.shared_sun {
                assert_eq!(missing, 0);
                assert!(worst < 0.001, "{} at {at}: {worst}", b.name);
            }
        }
    }
}

#[test]
fn windurst_light_frames_agree() {
    let table: serde_json::Value = serde_json::from_str(TABLE).unwrap();
    let mut capitals = [0; 3];
    for row in table["borders"].as_array().unwrap() {
        let b: Border = serde_json::from_value(row.clone()).unwrap();
        if !b.shared_sun { continue; }
        match b.a {
            230..=232 => capitals[0] += 1,
            234..=236 => capitals[1] += 1,
            238..=241 => capitals[2] += 1,
            _ => {}
        }
        let xf = b.a_to_b();
        for i in -20..=20 {
            let p = Vec3::from(b.a_centre) + b.out_of(b.a).unwrap() * i as f32;
            let a = sky_weight(&b, b.a, p).unwrap();
            let c = sky_weight(&b, b.b, xf.transform_point3(p)).unwrap();
            assert!((a + c - 1.0).abs() < 0.00001, "{}", b.name);
            let sun = Vec3::new(0.6, -0.8, 0.0);
            let left = rot_y(-b.yaw * a).transform_vector3(sun);
            let right = rot_y(b.yaw * c).transform_vector3(sun);
            assert!(xf.transform_vector3(left).distance(right) < 0.00001);
        }
    }
    // Only stitched borders share sunlight. The native bridge uses each map's sky.
    assert_eq!(capitals, [4, 5, 5]);
}

/// The sky, clear colour and fog of `e` turned toward the zone across's by its share (set_sky_share).
/// Ours: the zone you are in's own env this frame, before sharing (across_shared mixes the zone across's toward it).
static MAIN_RAW: std::sync::Mutex<Option<crate::dat::weather::Env>> = std::sync::Mutex::new(None);

fn sky_shared(e: crate::dat::weather::Env) -> crate::dat::weather::Env {
    *MAIN_RAW.lock().unwrap() = Some(e);
    let Some((other, k)) = *SKY_SHARE.lock().unwrap() else { return e };
    let Some(o) = ACROSS_ENV.lock().unwrap().filter(|(z, _)| *z == other).map(|(_, o)| o) else { return e };
    // Ours: the whole light, not only the sky: near the line both zones are drawn under one and the same mix (the
    // zone across's by across_shared), so their scenery meets with no edge in the light (the tunnel floor lit on one
    // side of the line and dark on the other), and nothing changes at the crossing.
    let m = crate::dat::weather::Env::lerp(&e, &o, k);
    crate::dat::weather::Env { draw_dist: e.draw_dist, ..m }
}

/// The zone across's env (`to`'s own) under the same mix as the zone you are in's (sky_shared).
pub fn across_shared(to: u16, env: crate::dat::weather::Env) -> crate::dat::weather::Env {
    let Some((other, k)) = *SKY_SHARE.lock().unwrap() else { return env };
    if other != to {
        return env;
    }
    let Some(main) = *MAIN_RAW.lock().unwrap() else { return env };
    let m = crate::dat::weather::Env::lerp(&main, &env, k);
    crate::dat::weather::Env { draw_dist: env.draw_dist, ..m }
}

pub fn morph(env: Option<crate::dat::weather::Env>) -> Option<crate::dat::weather::Env> {
    let env = env.map(sky_shared);
    let mut l = LIGHT.lock().unwrap();
    let out = match (env, l.from) {
        (Some(e), Some((from, since))) => {
            let t = since.elapsed().as_secs_f32() / MORPH_SECS;
            if t >= 1.0 {
                l.from = None;
                Some(e)
            } else {
                // Not the draw distance: each zone is drawn at its own all along (the zone across with its own).
                // Only the sky, the clear colour and the fog turn: the new zone was drawn under its own light from
                // across the border, so its scenery keeps it (a whole-light morph lit it with the old zone's for a moment).
                let m = crate::dat::weather::Env::lerp(&from, &e, smooth(t));
                // The scenery's own light: from the light it was drawn with from across the border (its weather
                // there was the old zone's) to its own, over the same 4 s; at once only if it was never drawn across.
                let scene = l.from_scene.map_or(e, |f| crate::dat::weather::Env::lerp(&f, &e, smooth(t)));
                let fog = |g: crate::dat::weather::Group, n: crate::dat::weather::Group| crate::dat::weather::Group {
                    fog: n.fog,
                    fog_start: n.fog_start,
                    fog_end: n.fog_end,
                    ..g
                };
                Some(crate::dat::weather::Env {
                    clear: m.clear,
                    sky: m.sky,
                    stops: m.stops,
                    bg: fog(scene.bg, m.bg),
                    actor: fog(scene.actor, m.actor),
                    draw_dist: e.draw_dist,
                    ..scene
                })
            }
        }
        (e, _) => e,
    };
    l.last = out;
    out
}

/// A crossing's zone-in: the light turns from the one drawn last.
fn start_morph(to: u16) {
    // Ours: at a cross_at_line border both zones were already drawn under one shared light (sky_shared): the new
    // zone's scenery goes on from it as it is, with no turn from its unshared own.
    let shared = borders().iter().any(|b| b.cross_at_line && b.from(to).is_some());
    let scene = ACROSS_ENV.lock().unwrap().filter(|(z, _)| *z == to && !shared).map(|(_, e)| e);
    let mut l = LIGHT.lock().unwrap();
    l.from = l.last.map(|e| (e, std::time::Instant::now()));
    l.from_scene = scene;
}

/// We stand in the new zone: the crossing is over.
pub fn end_crossing() {
    if CROSSING.lock().unwrap().take().is_some() {
        log::info!("seamless: crossed");
    }
}

/// Where we stand after a crossing: our own spot carried over, height and all (we kept walking while the server moved
/// us; the server's height is only its side's arrival floor, up to 4 yalms off here, which made us drop or pop). The
/// settle then corrects the small difference between the two zones' floors. The server's spot if ours strayed far.
pub fn carried_pos(old: Vec3, xf: Mat4, server: Vec3) -> Vec3 {
    let p = xf.transform_point3(old);
    if Vec2::new(p.x - server.x, p.z - server.z).length() > 12.0 {
        return server;
    }
    p
}

/// The line a seamless crossing arrived on: the arrival is on the line itself (the two lines are one doorway), so it
/// does not send us back until we have stepped off it once.
static LATCH: std::sync::Mutex<Option<(u16, String)>> = std::sync::Mutex::new(None);

/// A zone-in from `from` into `to`: latch the line back if they share a seamless border.
pub fn zoned(from: Option<u16>, to: u16) {
    let line = from.and_then(|f| {
        if let Some(active) = crossing_now().filter(|c| c.from == f && c.to == to) {
            return Some(active.return_line.to_owned());
        }
        borders().iter().find(|b| b.from(f).is_some_and(|(t, _)| t == to))
            .and_then(|b| b.line(to)).map(String::from)
    });
    if let Some(l) = &line {
        log::info!("seamless: arrived over {l}; it is latched until we step off it");
    }
    *LATCH.lock().unwrap() = line.map(|l| (to, l));
}

/// Each frame: the zone lines `at` touches, with a latched one left out (and the latch lifted once off it).
pub fn touching<'a>(
    zone: Option<u16>,
    lines: &'a [crate::dat::zone::Region],
    pos: Vec3,
    touches: impl Fn(&crate::dat::zone::Region) -> bool,
) -> Option<&'a crate::dat::zone::Region> {
    // A seamless line zones only through its door: Rolanberry's line is 80 yalms long, but the other side is a 13-wide
    // tunnel (walking round the drawn gatehouse's edges used to zone into Jeuno's walls).
    let touches = |r: &crate::dat::zone::Region| touches(r) && zone.is_none_or(|z| through_door(z, &r.name, pos));
    let mut latch = LATCH.lock().unwrap();
    let held = latch.clone().filter(|(z, _)| Some(*z) == zone);
    if held.is_none() {
        *latch = None;
    }
    let on_latched =
        held.as_ref().is_some_and(|(_, l)| lines.iter().any(|r| r.name.starts_with(l.as_str()) && touches(r)));
    if held.is_some() && !on_latched {
        log::info!("seamless: off the arrival line; latch lifted");
        *latch = None;
    }
    let skip = latch.as_ref().map(|(_, l)| l.clone());
    lines.iter().find(|r| {
        // A border crossing at its line: by the line's plane alone (no region, no latch).
        if let Some(z) = zone
            && let Some(past) = past_line(z, &r.name, pos)
        {
            return past;
        }
        skip.as_deref().is_none_or(|l| !r.name.starts_with(l)) && touches(r)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Retain the original rotated geometry as a fixture. This route ships as Swift.
    fn pilot() -> Border {
        serde_json::from_str(r#"{
            "name": "Rolanberry Fields <-> Lower Jeuno",
            "a": 110,
            "a_line": "z326",
            "a_centre": [
                340.051,
                17.423,
                613.388
            ],
            "b": 245,
            "b_line": "z6t0",
            "b_centre": [
                -123.065,
                -4.435,
                -200.691
            ],
            "a_out": [
                0.0,
                0.0,
                1.0
            ],
            "yaw": -0.5235988,
            "offset": [
                -724.252,
                -23.851,
                -561.875
            ],
            "draw": 180.0,
            "load": 220.0,
            "radius": 45.0,
            "a_cut": {
                "radius": 9.0,
                "margin": 0.0,
                "across_margin": 0.0
            },
            "b_cut": {
                "radius": 30.0,
                "margin": 1.0,
                "across_margin": 0.0
            },
            "door": {
                "zone": 245,
                "half_width": 6.5,
                "top": -13.0,
                "bottom": 3.0,
                "face": 8.0,
                "open_half_width": 10.0
            },
            "stand_ins": [
                {
                    "zone": 110,
                    "names": [
                        "ju_e01_m"
                    ]
                }
            ],
            "gate": {
                "depth": 31.0,
                "half_side": 13.1,
                "height": 19.0,
                "floor": 0.0,
                "cut_half_side": 9.0,
                "wing_side": 9.5,
                "wing_depth": 1.0
            }
        }"#).unwrap()
    }

    #[test]
    fn table_loads_and_round_trips() {
        for b in borders() {
            let (to, xf) = b.from(b.a).unwrap();
            let p = Vec3::from(b.a_centre);
            let back = b.from(to).unwrap().1.transform_point3(xf.transform_point3(p));
            assert!(back.distance(p) < 1e-3, "{}", b.name);
        }
        let b = &pilot();
        assert_eq!((b.a, b.b), (110, 245));
        let (to, xf) = b.from(110).unwrap();
        assert_eq!(to, 245);
        let p = Vec3::new(330.0, 20.0, 600.0);
        let back = b.from(245).unwrap().1.transform_point3(xf.transform_point3(p));
        assert!((back - p).length() < 1e-3, "{back} vs {p}");
    }

    #[test]
    fn rotation_matches_the_server() {
        // x' = x c - z s, z' = x s + z c.
        let m = rot_y(0.5);
        let p = m.transform_point3(Vec3::new(1.0, 0.0, 0.0));
        assert!((p - Vec3::new(0.5f32.cos(), 0.0, 0.5f32.sin())).length() < 1e-6);
    }

    #[test]
    fn line_centres_meet() {
        // The lines' centres are the same place (lateral and height aside).
        for b in borders().iter().filter(|b| !b.cross_at_face) {
            let p = b.a_to_b().transform_point3(Vec3::from(b.a_centre));
            let delta = p - Vec3::from(b.b_centre);
            let n = b.out_of(b.b).unwrap().normalize();
            // A fitted path can shift sideways, but both line centres must still
            // be inside the doorway and the planes must agree along travel.
            let side = Vec3::new(-n.z, 0.0, n.x);
            assert!(delta.dot(n).abs() < 0.5, "{}: {p}", b.name);
            assert!(delta.dot(side).abs() < b.door.half_width, "{}: {p}", b.name);
            if !b.open_trench {
                assert!(ground_dist(p, Vec3::from(b.b_centre)) < 0.5, "{}: {p}", b.name);
            }
        }
    }

    /// By hand: which side the Woods/Saruta cuts hide (`-- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn woods_saruta_portal_probe() {
        let b = borders().iter().find(|b| b.a == 241).unwrap();
        let across = b.seam_across(116).unwrap();
        let here = b.seam_here(241).unwrap();
        // The Woods eye in Woods, 25 back from the line, 2 up; carried into Saruta.
        let eye_w = Vec3::new(126.748 - 25.0, -14.995, -39.977);
        let xf = b.a_to_b();
        let eye_s = xf.transform_point3(eye_w);
        for a in [-4.0f32, 2.0, 6.0, 20.0] {
            let ps = Vec3::new(-128.07 + a, -13.0, -520.014);
            let pw = Vec3::new(126.748 + a, -14.0, -39.977);
            println!("along {a}: saruta hidden as across {} | woods hidden as main {}", hidden(&across, ps, eye_s), hidden(&here, pw, eye_w));
        }
        println!("{:?}", across.portal);
    }

    #[test]
    fn yaw_carries() {
        let b = &pilot();
        let xf = b.a_to_b();
        // Walking into Jeuno in Rolanberry (+z) is walking into Lower Jeuno at (0.5, 0.866) there.
        let y = carry_yaw(0.0, xf);
        let f = Vec3::new(y.sin(), 0.0, y.cos());
        assert!((f - Vec3::new(0.5, 0.0, 0.866)).length() < 0.01, "{f}");
    }
    #[test]
    fn ronfaure_returns_through_the_same_passage() {
        for (east, west) in [("z2t0", "z2s4"), ("z2t4", "z2s6")] {
            assert_eq!(departure(101, east).unwrap().return_line, west);
            assert_eq!(departure(100, west).unwrap().return_line, east);
        }
    }

    #[test]
    fn cold_overlap_wait_is_bounded_and_destination_specific() {
        let mut p = super::super::preload::Preload {
            zone: 100, map: 100, started: std::time::Instant::now(), claimed: false, ready: None,
        };
        assert!(wait_for_overlap(101, "z2t4z2s7", &p));
        assert!(!wait_for_overlap(101, "other", &p));
        assert!(!wait_for_overlap(235, "z6j6", &p));
        p.claimed = true;
        assert!(!wait_for_overlap(101, "z2t4z2s7", &p));
        p.claimed = false;
        p.started -= std::time::Duration::from_secs(2);
        assert!(!wait_for_overlap(101, "z2t4z2s7", &p));
    }

    #[test]
    fn arrival_line_is_latched_until_stepped_off() {
        use crate::dat::zone::Region;
        let back = Region { name: "z6t0z327".into(), ..Default::default() };
        let other = Region { name: "z6t2abcd".into(), ..Default::default() };
        let lines = [back.clone(), other.clone()];
        // Arrived in Lower Jeuno from Rolanberry, standing on the line back: not sent back.
        let pos = Vec3::from(pilot().b_centre);
        zoned(Some(241), 116);
        assert_eq!(LATCH.lock().unwrap().as_ref().unwrap().1, "z380");
        // Exercise legacy region latching without enabling the pilot in the release.
        *LATCH.lock().unwrap() = Some((245, "z6t0".into()));
        assert!(touching(Some(245), &lines, pos, |r| r.name == back.name).is_none());
        // Still on it: still latched. Another line works meanwhile.
        assert_eq!(
            touching(Some(245), &lines, pos, |_| true).map(|r| r.name.as_str()),
            Some("z6t2abcd")
        );
        // Stepped off, then back on: it zones.
        assert!(touching(Some(245), &lines, pos, |_| false).is_none());
        assert_eq!(
            touching(Some(245), &lines, pos, |r| r.name == back.name)
                .map(|r| r.name.as_str()),
            Some("z6t0z327")
        );
        // A zone-in that is not over a border latches nothing.
        zoned(Some(244), 245);
        assert_eq!(
            touching(Some(245), &lines, pos, |r| r.name == back.name)
                .map(|r| r.name.as_str()),
            Some("z6t0z327")
        );
    }

    #[test]
    fn cuts_face_each_other() {
        let b = &pilot();
        // Rolanberry cuts towards Jeuno (+z), Lower Jeuno towards Rolanberry; a point past the Rolanberry line is in
        // Jeuno's half once carried over (not cut there).
        let (sa, sb) = (b.seam(110, 150.0, 1.0).unwrap(), b.seam(245, 150.0, 1.0).unwrap());
        let cut = |s: &crate::render::Seam, p: Vec3| s.normal.dot(p) + s.d > 0.0;
        let past = Vec3::from(b.a_centre) + Vec3::new(0.0, 0.0, 10.0 - b.door.face);
        assert!(cut(&sa, past));
        assert!(!cut(&sb, b.a_to_b().transform_point3(past)));
        let before = Vec3::from(b.a_centre) - Vec3::new(0.0, 0.0, 10.0 + b.door.face);
        assert!(!cut(&sa, before));
        assert!(cut(&sb, b.a_to_b().transform_point3(before)));
    }

    #[test]
    fn only_physical_gates_restrict_the_doorway() {
        let b = borders().iter().find(|b| b.a_line == "z6f2").unwrap();
        let c = Vec3::from(b.a_centre);
        assert!(through_door(231, "z6f2z2s3", c));
        assert!(!through_door(231, "z6f2z2s3", c + Vec3::Z * 20.0));
        assert!(through_door(231, "z6f8z2sb", c + Vec3::Z * 20.0));
        assert!(through_door(110, "z326z6t1", Vec3::from(pilot().a_centre) + Vec3::X * 20.0));
    }

    #[test]
    fn carried_pos_keeps_our_spot() {
        let b = &pilot();
        let xf = b.a_to_b();
        let old = Vec3::from(b.a_centre) + Vec3::new(1.0, 0.0, 2.0);
        let server = xf.transform_point3(Vec3::from(b.a_centre)) + Vec3::new(0.0, 5.0, 0.0);
        let p = carried_pos(old, xf, server);
        // Height and all ours: the server's height is only its side's arrival floor.
        assert!((p - xf.transform_point3(old)).length() < 1e-3);
        // Far from the server's spot: the server's.
        assert_eq!(carried_pos(old + Vec3::new(50.0, 0.0, 0.0), xf, server), server);
    }

    #[test]
    fn camera_ignores_what_the_seam_hides() {
        let b = &pilot();
        let s = b.seam_here(110).unwrap();
        // Inside Rolanberry's cut (the gatehouse's footprint): hidden, so the camera passes it.
        let c = Vec3::from(b.a_centre);
        assert!(hidden(&s, c + Vec3::new(0.0, 4.0, -2.0), c + Vec3::new(0.0, 2.0, -20.0)));
        // Far behind, out in the valley: not hidden.
        assert!(!hidden(&s, c + Vec3::new(0.0, 4.0, -60.0), c + Vec3::new(0.0, 2.0, -70.0)));
    }
}

/// A zone's renderer or ground let go of on a thread of its own: freeing a whole zone's buffers and meshes took a
/// frame of 10-30 ms on the render thread (the hitch just after a crossing).
pub fn drop_later<T: Send + 'static>(t: T) {
    let _ = std::thread::Builder::new().name("seam-drop".into()).spawn(move || drop(t));
}

/// Each zone's stand-in placements, as found when it was loaded (client/mod.rs note_stand_ins).
static STAND_INS: std::sync::Mutex<Vec<(u16, Vec<u32>)>> = std::sync::Mutex::new(Vec::new());

pub fn note_stand_ins(zone: u16, list: Vec<u32>) {
    let mut s = STAND_INS.lock().unwrap();
    s.retain(|(z, _)| *z != zone);
    s.push((zone, list));
}

pub fn stand_in_of(zone: u16) -> Option<Vec<u32>> {
    STAND_INS.lock().unwrap().iter().find(|(z, _)| *z == zone).map(|(_, l)| l.clone())
}

pub fn hidden_of(zone: u16, near: bool) -> Vec<u32> {
    if near { stand_in_of(zone).unwrap_or_default() } else { Vec::new() }
}

/// Ours (Seam Studio / Blender, 12-18): a placement put elsewhere: its translate, rotate and scale as the MZB keeps
/// them (rotate in radians, FUN_10179430's order). Its collision stays where it was.
#[derive(Clone, Debug, Deserialize)]
pub struct Place {
    pub placement: u32,
    pub translate: [f32; 3],
    pub rotate: [f32; 3],
    pub scale: [f32; 3],
}

/// Ours (Blender, 12-18): another placement of one of the zone's meshes, anywhere, with its collision.
#[derive(Clone, Debug, Deserialize)]
pub struct CopyOf {
    pub mesh: String,
    pub translate: [f32; 3],
    pub rotate: [f32; 3],
    pub scale: [f32; 3],
}

/// Ours (Blender, 12-18): a shape made by hand, in the zone's own coordinates (y down), in parts each drawn with a
/// model's texture (`zone`'s `mesh` model `model`). Upward faces are walked on, the rest block (`solid`).
#[derive(Clone, Debug, Deserialize)]
pub struct Shape {
    #[serde(default)]
    pub name: String,
    pub parts: Vec<ShapePart>,
    #[serde(default = "yes")]
    pub solid: bool,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Deserialize)]
pub struct ShapePart {
    pub zone: u16,
    pub mesh: String,
    pub model: usize,
    /// x, y, z per vertex.
    pub pos: Vec<f32>,
    /// u, v per vertex.
    pub uv: Vec<f32>,
    /// Triangles (three vertex numbers each).
    pub tris: Vec<u32>,
    /// Vertex colour (128 neutral); the texture's own model colour if unset.
    #[serde(default)]
    pub rgb: Option<[u8; 3]>,
    /// Optional per-vertex grayscale for the baked shade at trench walls.
    #[serde(default)]
    pub shade: Vec<u8>,
    /// Backing surfaces and material overlays must never add a second floor or wall.
    #[serde(default)]
    pub visual_only: bool,
    /// 0 exposes the surface beneath, 128 is fully opaque.
    #[serde(default)]
    pub opacity: Vec<u8>,
}

/// Models of a placement not drawn (Dress::hide_models).
#[derive(Clone, Debug, Deserialize)]
pub struct HideModels {
    pub placement: u32,
    pub models: Vec<usize>,
}

/// A placement moved by a dressing (Dress::shift).
#[derive(Clone, Debug, Deserialize)]
pub struct Shift {
    pub placement: u32,
    pub by: [f32; 3],
}

/// A zone's own scenery rearranged at a seamless border (borders.json `dress`): its pieces placed again in a frame at
/// the line (`origin`, `along` into the other zone, side to the left of it, up), with their collision, and walls the
/// player cannot pass.
#[derive(Clone, Debug, Deserialize)]
pub struct Dress {
    /// Not shipped yet (as Border::off).
    #[serde(default)]
    pub off: bool,
    pub zone: u16,
    pub origin: [f32; 3],
    pub along: [f32; 3],
    /// The placement the new pieces copy their other fields from (lights, area, level of detail, camera lists).
    pub like: u32,
    #[serde(default)]
    pub pieces: Vec<Piece>,
    #[serde(default)]
    pub fences: Vec<Fence>,
    /// Collision for an existing visible span beyond the old zone trigger.
    /// Start, end and half-width in this dressing's horizontal frame.
    #[serde(default)]
    pub deck: Option<[f32; 3]>,
    /// Placements not drawn (their collision stays).
    #[serde(default)]
    pub hide: Vec<u32>,
    /// Ours (Seam Studio, 12-18): models of one placement not drawn (that placement's mesh copied without them): a
    /// floor or wall texture switched off near the line while the rest of the piece stays.
    #[serde(default)]
    pub hide_models: Vec<HideModels>,
    /// Ours (12-18): placements moved, turned or scaled.
    #[serde(default)]
    pub place: Vec<Place>,
    /// Ours (12-18): more placements of the zone's meshes.
    #[serde(default)]
    pub copies: Vec<CopyOf>,
    /// Ours (12-18): shapes made by hand (Blender).
    #[serde(default)]
    pub shapes: Vec<Shape>,
    /// Ours (12-17): placements moved (by, in the zone's own coordinates; y down). The gate tunnel's wall lamps stand
    /// at the same spots in both zones but at other heights (South Gustaberg's 3.3 yalms above Bastok Mines'): the
    /// pair at the line showed twice and jumped as you crossed. Hiding one zone's left its glow behind.
    #[serde(default)]
    pub shift: Vec<Shift>,
    #[serde(default)]
    pub ramps: Vec<Ramp>,
    /// Raised stone floors made here: a flat top with sloped sides down into the ground (like the base of Lower
    /// Jeuno's guidestones), drawn with another zone's model's texture and walked on.
    #[serde(default)]
    pub slabs: Vec<Slab>,
    /// Ours (12-17): upright walls made here, drawn with another zone's model's texture and not walked through (a gate
    /// hallway's back wall where a wide hall meets a narrower gate: Southern San d'Oria / East Ronfaure).
    #[serde(default)]
    pub panels: Vec<Panel>,
    /// Placements by name prefix within an along / side box not drawn (grass tufts through the stone).
    #[serde(default)]
    pub clear: Vec<Clear>,
    /// A mesh of the zone's ground whose grass colour the pieces' feet are shaded toward (they draw from copies).
    #[serde(default)]
    pub ground: Option<String>,
    /// Ours (12-17): models of this zone's meshes drawn with another zone's texture (the gate tunnel's half in this
    /// zone in the other zone's stone, so both halves look alike: owner, Bastok Mines / South Gustaberg).
    #[serde(default)]
    pub reskin: Vec<Reskin>,
    /// Smooth grass laid over where the pieces meet the old ground (rounding the creases), walked on.
    #[serde(default)]
    pub fillets: Vec<Fillet>,
}

/// Over `along` x `side` every `step` yalms: where the pieces stand at most `reach` above the old ground, a surface
/// that is the top of both blurred over `blur` yalms (a crease becomes a curve), drawn with model `model` of `mesh`
/// (its texture and scale, the dress's ground colour) and fading under the old ground and into the pieces at its
/// edges; not in the `keep_out` boxes ([along0, along1, side0, side1]).
#[derive(Clone, Debug, Deserialize)]
pub struct Fillet {
    pub along: [f32; 2],
    pub side: [f32; 2],
    pub step: f32,
    pub blur: f32,
    pub reach: f32,
    pub mesh: String,
    #[serde(default)]
    pub model: usize,
    #[serde(default)]
    pub keep_out: Vec<[f32; 4]>,
}

/// The top of `tris` over a frame grid (`up` per cell; NaN where none): cells (along, side) from a0, s0 by `step`.
fn top_grid(d: &Dress, tris: &[[Vec3; 3]], a0: f32, s0: f32, step: f32, na: usize, ns: usize) -> Vec<f32> {
    let o = Vec3::from(d.origin);
    let dd = Vec3::from(d.along).normalize();
    let sv = Vec3::new(-dd.z, 0.0, dd.x);
    let mut g = vec![f32::NAN; na * ns];
    let (a1, s1) = (a0 + step * (na - 1) as f32, s0 + step * (ns - 1) as f32);
    for t in tris {
        let l = t.map(|v| {
            let w = v - o;
            Vec3::new(w.dot(dd), -w.y, w.dot(sv))
        });
        let lo = l[0].min(l[1]).min(l[2]);
        let hi = l[0].max(l[1]).max(l[2]);
        if hi.x < a0 || lo.x > a1 || hi.z < s0 || lo.z > s1 {
            continue;
        }
        let den = (l[1].z - l[2].z) * (l[0].x - l[2].x) + (l[2].x - l[1].x) * (l[0].z - l[2].z);
        if den.abs() < 1e-6 {
            continue;
        }
        let ia0 = (((lo.x - a0) / step).ceil().max(0.0)) as usize;
        let ia1 = (((hi.x - a0) / step).floor().min((na - 1) as f32)) as isize;
        let is0 = (((lo.z - s0) / step).ceil().max(0.0)) as usize;
        let is1 = (((hi.z - s0) / step).floor().min((ns - 1) as f32)) as isize;
        for ia in ia0 as isize..=ia1 {
            for is in is0 as isize..=is1 {
                let (pa, ps) = (a0 + ia as f32 * step, s0 + is as f32 * step);
                let u = ((l[1].z - l[2].z) * (pa - l[2].x) + (l[2].x - l[1].x) * (ps - l[2].z)) / den;
                let v = ((l[2].z - l[0].z) * (pa - l[2].x) + (l[0].x - l[2].x) * (ps - l[2].z)) / den;
                if u < -1e-4 || v < -1e-4 || u + v > 1.0001 {
                    continue;
                }
                let h = u * l[0].y + v * l[1].y + (1.0 - u - v) * l[2].y;
                let k = ia as usize * ns + is as usize;
                if g[k].is_nan() || h > g[k] {
                    g[k] = h;
                }
            }
        }
    }
    g
}

#[derive(Clone, Debug, Deserialize)]
pub struct Clear {
    pub names: Vec<String>,
    pub along: [f32; 2],
    pub side: [f32; 2],
}

/// One model of `mesh` (only as `placement` places it: the mesh is copied for it) drawn with the texture of model
/// `from_model` of `from_mesh` in zone `from_zone`.
#[derive(Clone, Debug, Deserialize)]
pub struct Reskin {
    pub mesh: String,
    pub placement: Option<u32>,
    pub models: Vec<usize>,
    pub from_zone: u16,
    pub from_mesh: String,
    pub from_model: usize,
}

/// A raised floor over `along` x `side` at `top` up; each edge named in `slopes` ("a0", "a1", "s0", "s1": the low or
/// high along / side edge) slopes down `run` yalms outward to `bottom`. Drawn with model `model` of mesh `mesh` of
/// zone `zone` (its texture, brought over; its colour, darkened on the slopes) at `per` texture units a yalm.
#[derive(Clone, Debug, Deserialize)]
pub struct Slab {
    pub zone: u16,
    pub mesh: String,
    pub model: usize,
    pub along: [f32; 2],
    pub side: [f32; 2],
    pub top: f32,
    pub bottom: f32,
    pub run: f32,
    #[serde(default)]
    pub slopes: Vec<String>,
    pub per: f32,
    /// Its top's colour times this (its slopes 0.8 of that): to match the door zone's floor beside it.
    #[serde(default = "one")]
    pub bright: f32,
    /// Ours: the texture laid in the frame (along, side) instead of the zone's x / z, so the same slab in the two
    /// zones' copies of a border shows the same tiles in the same place.
    #[serde(default)]
    pub frame_uv: bool,
}

/// An upright wall in the frame: from (along, side) to (along, side), `bottom` to `top` up, both faces drawn.
#[derive(Clone, Debug, Deserialize)]
pub struct Panel {
    pub zone: u16,
    pub mesh: String,
    pub model: usize,
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub bottom: f32,
    pub top: f32,
    /// Texture repeats a yalm.
    pub per: f32,
    #[serde(default = "one")]
    pub bright: f32,
    /// Its vertex colour (r, g, b; 128 is neutral, as the zone's own walls) instead of the texture's middle colour.
    #[serde(default)]
    pub rgb: Option<[u8; 3]>,
}

/// Another zone's model's texture, blending and middle colour (for Slab), loaded once per (zone, mesh, model).
fn borrowed(zone: u16, mesh: &str, model: usize) -> Option<(crate::dat::zone::Texture, u16, u32)> {
    type Key = (u16, String, usize);
    type Val = Option<(crate::dat::zone::Texture, u16, u32)>;
    static CACHE: std::sync::Mutex<Option<std::collections::HashMap<Key, Val>>> = std::sync::Mutex::new(None);
    let key = (zone, mesh.to_string(), model);
    if let Some(v) = CACHE.lock().unwrap().as_ref().and_then(|c| c.get(&key)) {
        return v.clone();
    }
    let got = (|| {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).ok()?;
        let keys = crate::dat::zone::Keys::from_ffximain(&std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).ok()?).ok()?;
        let sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(zone as u32)).ok()?).ok()?;
        let md = sc.meshes.iter().find(|m| m.name == mesh)?.models.get(model)?;
        let tex = sc.textures.iter().find(|t| t.name == md.texture)?.clone();
        let color = md.vertices.get(md.vertices.len() / 2).map_or(0x8080_8080, |v| v.color);
        Some((tex, md.blending, color))
    })();
    if got.is_none() {
        log::warn!("seamless: no model {model} of {mesh} in zone {zone} to borrow");
    }
    CACHE.lock().unwrap().get_or_insert_with(Default::default).insert(key, got.clone());
    got
}

/// A sloped strip of ground made here, drawn with a model of one of the zone's meshes (its texture, blending, colour
/// and texture scale) and walked on: from `along[0]` at `up[0]` to `along[1]` at `up[1]`, across `side`.
#[derive(Clone, Debug, Deserialize)]
pub struct Ramp {
    pub mesh: String,
    #[serde(default)]
    pub model: usize,
    pub along: [f32; 2],
    pub side: [f32; 2],
    pub up: [f32; 2],
}

/// One of the zone's meshes at `at` (along, side, up; its centre and base) turned so its +z faces `out` (along,
/// side), mirrored in x when `flip`, its collision with it.
#[derive(Clone, Debug, Deserialize)]
pub struct Piece {
    pub mesh: String,
    pub at: [f32; 3],
    pub out: [f32; 2],
    #[serde(default)]
    pub flip: bool,
    #[serde(default = "one")]
    pub scale: f32,
}

fn one() -> f32 {
    1.0
}

/// A wall the player cannot pass, not drawn: through the points (along, side) from `low` to `high` up.
#[derive(Clone, Debug, Deserialize)]
pub struct Fence {
    pub points: Vec<[f32; 2]>,
    pub low: f32,
    pub high: f32,
}

#[derive(Deserialize)]
struct DressFile {
    #[serde(default)]
    dress: Vec<Dress>,
}

pub fn dressings() -> &'static [Dress] {
    table_now().1
}

impl Dress {
    /// The frame's point (along, side, up) in the zone's coordinates (y down).
    pub fn point(&self, a: f32, s: f32, up: f32) -> Vec3 {
        let d = Vec3::from(self.along).normalize();
        Vec3::from(self.origin) + d * a + Vec3::new(-d.z, 0.0, d.x) * s - Vec3::Y * up
    }

    fn dir(&self, a: f32, s: f32) -> Vec3 {
        let d = Vec3::from(self.along).normalize();
        (d * a + Vec3::new(-d.z, 0.0, d.x) * s).normalize_or_zero()
    }
}

/// Dresses a zone's scene for its seamless borders (borders.json `dress`): its own pieces placed again near the line,
/// with their collision, and walls. Called right after the scene loads, before its ground and geometry are built.
pub fn dress(zone: u16, scene: &mut crate::dat::zone::ZoneScene) {
    // For comparing renders with and without it.
    if std::env::var_os("FFXI_NO_DRESS").is_some() {
        return;
    }
    // Port Bastok: the Rye Bridge stair visibility list omits both pieces
    // flanking the far cliff. Preserve every other visibility decision.
    if zone == 236 {
        let part = |name: &str| scene.placements.iter().position(|p| p.name == name).map(|i| i as u32);
        if let (Some(left), Some(mid), Some(right)) =
            (part("mntd_x10z03"), part("mntd_x11z03"), part("mntd_x11z04"))
        {
            for list in scene.camera_lists.values_mut().filter(|l| l.contains(&mid)) {
                for i in [left, right] {
                    if !list.contains(&i) { list.push(i); }
                }
            }
        }
    }
    // Loaded again (Seam Studio's rebuild): the lamps it hid last time are found again below.
    HIDDEN_LAMPS.lock().unwrap().retain(|(z, _)| *z != zone);
    for (nth, d) in dressings().iter().filter(|d| d.zone == zone).enumerate() {
        // Each dressing's made pieces named apart (a zone's second dressing had its slab0 drawn as the first's).
        let made = |kind: &str, k: usize| if nth == 0 { format!("seam_{kind}{k}") } else { format!("seam_d{nth}_{kind}{k}") };
        let Some(like) = scene.placements.get(d.like as usize).cloned() else {
            log::warn!("seamless: dress {zone}: no placement {}", d.like);
            continue;
        };
        for &h in &d.hide {
            if let Some(p) = scene.placements.get_mut(h as usize) {
                p.id = 0xffff_ff01;
                // Its lamp's glow, flame and light go with it (hiding only the model left a ghost lantern).
                let mut g = HIDDEN_LAMPS.lock().unwrap();
                let at = Vec3::from(p.translate);
                if !g.iter().any(|(z, q)| *z == zone && q.distance(at) < 0.01) {
                    g.push((zone, at));
                }
            }
        }
        // All of a placement's entries at once, by its mesh as loaded (one entry a texture, from Seam Studio).
        let mut cuts: std::collections::BTreeMap<u32, std::collections::BTreeSet<usize>> = Default::default();
        for hm in &d.hide_models {
            cuts.entry(hm.placement).or_default().extend(hm.models.iter().copied());
        }
        for (pi, models) in cuts {
            let Some(p) = scene.placements.get(pi as usize) else { continue };
            let Some(mi) = scene.meshes.iter().position(|m| m.name == p.name) else { continue };
            let name = format!("{}~cut{pi}", scene.meshes[mi].name);
            let mut m = scene.meshes[mi].clone();
            m.name = name.clone();
            let mut k = 0;
            m.models.retain(|_| {
                k += 1;
                !models.contains(&(k - 1))
            });
            scene.meshes.push(m);
            scene.placements[pi as usize].name = name;
        }
        for pl in &d.place {
            if let Some(p) = scene.placements.get_mut(pl.placement as usize) {
                (p.translate, p.rotate, p.scale) = (pl.translate, pl.rotate, pl.scale);
            }
        }
        for sh in &d.shift {
            if let Some(p) = scene.placements.get_mut(sh.placement as usize) {
                for i in 0..3 {
                    p.translate[i] += sh.by[i];
                }
            }
        }
        let lists: Vec<u32> = scene.camera_lists.iter().filter(|(_, l)| l.contains(&d.like)).map(|(k, _)| *k).collect();
        let mut tris: Vec<[Vec3; 3]> = Vec::new();
        // The ground's own grass colour (`ground` mesh, its up-facing vertices): the pieces' feet are shaded toward it,
        // so where a piece meets the old ground there is no hard line of colour.
        let ground_col = d.ground.as_ref().and_then(|g| scene.meshes.iter().find(|m| &m.name == g)).map(|m| {
            let (mut acc, mut n) = ([0f32; 4], 0f32);
            for v in m.models.iter().flat_map(|md| md.vertices.iter()).filter(|v| v.normal[1] < -0.9) {
                for (i, b) in v.color.to_le_bytes().iter().enumerate() {
                    acc[i] += *b as f32;
                }
                n += 1.0;
            }
            acc.map(|a| a / n.max(1.0))
        });
        if let Some(gc) = ground_col {
            let names: std::collections::BTreeSet<String> = d.pieces.iter().map(|p| p.mesh.clone()).collect();
            for n in names {
                let Some(src) = scene.meshes.iter().find(|m| m.name == n).cloned() else { continue };
                let mut m = src;
                m.name = format!("seam_{n}");
                for md in &mut m.models {
                    for v in &mut md.vertices {
                        // Height above the piece's floor (y down); full blend to 2 yalms up, none from 7.
                        let h = -v.pos[1];
                        let t = ((7.0 - h) / 5.0).clamp(0.0, 1.0);
                        let t = t * t * (3.0 - 2.0 * t) * 0.85;
                        let mut c = v.color.to_le_bytes();
                        for i in 0..3 {
                            c[i] = (c[i] as f32 + (gc[i] - c[i] as f32) * t).round().clamp(0.0, 255.0) as u8;
                        }
                        v.color = u32::from_le_bytes(c);
                        let nn = Vec3::from(v.normal).lerp(Vec3::NEG_Y, t * 0.5).normalize_or_zero();
                        v.normal = nn.to_array();
                    }
                }
                scene.meshes.push(m);
            }
        }
        for piece in &d.pieces {
            let Some(mesh) = scene.meshes.iter().find(|m| m.name == piece.mesh) else {
                log::warn!("seamless: dress {zone}: no mesh {}", piece.mesh);
                continue;
            };
            let o = d.dir(piece.out[0], piece.out[1]);
            let mut p = like.clone();
            p.name = if ground_col.is_some() { format!("seam_{}", piece.mesh) } else { piece.mesh.clone() };
            p.translate = d.point(piece.at[0], piece.at[1], piece.at[2]).to_array();
            p.rotate = [0.0, o.x.atan2(o.z), 0.0];
            p.scale = [if piece.flip { -piece.scale } else { piece.scale }, piece.scale, piece.scale];
            let m = Mat4::from_cols_array_2d(&p.matrix());
            let nm = glam::Mat3::from_mat4(m);
            for md in &mesh.models {
                for t in crate::client::furniture::model_tris_pub(md) {
                    let w = t.map(|v| m.transform_point3(v));
                    // The face's own way out, from its vertices' normals.
                    let vn: Vec3 = md
                        .vertices
                        .iter()
                        .filter(|v| t.contains(&Vec3::from(v.pos)))
                        .map(|v| nm * Vec3::from(v.normal))
                        .sum();
                    let n = (w[2] - w[0]).cross(w[1] - w[0]);
                    tris.push(if n.dot(vn) < 0.0 { [w[0], w[2], w[1]] } else { w });
                }
            }
            let i = scene.placements.len() as u32;
            scene.placements.push(p);
            for k in &lists {
                if let Some(l) = scene.camera_lists.get_mut(k) {
                    l.push(i);
                }
            }
        }
        let mut walls: Vec<[Vec3; 3]> = Vec::new();
        for (k, r) in d.ramps.iter().enumerate() {
            let Some(src) = scene.meshes.iter().find(|m| m.name == r.mesh).and_then(|m| m.models.get(r.model)) else {
                log::warn!("seamless: dress {zone}: no mesh {} model {}", r.mesh, r.model);
                continue;
            };
            // Its texture scale: texture units per yalm across the source model.
            let (mut du, mut dp) = (0.0f32, 0.0f32);
            for w in src.vertices.windows(2) {
                du += (Vec2::from(w[1].uv) - Vec2::from(w[0].uv)).length();
                dp += (Vec3::from(w[1].pos) - Vec3::from(w[0].pos)).length();
            }
            let per = if dp > 0.0 { du / dp } else { 0.25 };
            let color = src.vertices.get(src.vertices.len() / 2).map_or(0x8080_8080, |v| v.color);
            let (na, ns) = (((r.along[1] - r.along[0]).abs().ceil() as usize).max(1), ((r.side[1] - r.side[0]).abs().ceil() as usize).max(1));
            let mut vertices = Vec::new();
            let mut world = Vec::new();
            for i in 0..=na {
                let t = i as f32 / na as f32;
                let a = r.along[0] + (r.along[1] - r.along[0]) * t;
                let up = r.up[0] + (r.up[1] - r.up[0]) * t;
                for j in 0..=ns {
                    let sd = r.side[0] + (r.side[1] - r.side[0]) * j as f32 / ns as f32;
                    let p = d.point(a, sd, up);
                    world.push(p);
                    vertices.push(crate::dat::zone::Vertex {
                        pos: p.to_array(),
                        normal: [0.0, -1.0, 0.0],
                        color,
                        uv: [p.x * per, p.z * per],
                        delta: [0.0; 3],
                    });
                }
            }
            let mut indices = Vec::new();
            let row = ns + 1;
            for i in 0..na {
                for j in 0..ns {
                    let (a0, a1, b0, b1) = (i * row + j, i * row + j + 1, (i + 1) * row + j, (i + 1) * row + j + 1);
                    for t in [[a0, b0, b1], [a0, b1, a1]] {
                        // Facing up in the zone's sense (its normal along (c - a) x (b - a), y < 0).
                        let [x, y, z] = t.map(|q| world[q]);
                        let t = if (z - x).cross(y - x).y < 0.0 { t } else { [t[0], t[2], t[1]] };
                                                indices.extend(t.map(|q| q as u16));
                        tris.push(t.map(|q| world[q]));
                    }
                }
            }
            let (lo, hi) = world.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
            let mid = (lo + hi) / 2.0;
            for v in &mut vertices {
                v.pos = (Vec3::from(v.pos) - mid).to_array();
            }
            let (lo, hi) = (lo - mid, hi - mid);
            let name = made("ramp", k);
            scene.meshes.push(crate::dat::zone::Mmb {
                name: name.clone(),
                min: lo.to_array(),
                max: hi.to_array(),
                models: vec![crate::dat::zone::Model {
                    texture: src.texture.clone(),
                    blending: src.blending,
                    vertices,
                    indices,
                    strip: false,
                }],
                animated: false,
                mesh_type: 0,
            });
            let mut p = like.clone();
            p.name = name;
            p.translate = mid.to_array();
            p.rotate = [0.0; 3];
            p.scale = [1.0; 3];
            let i = scene.placements.len() as u32;
            scene.placements.push(p);
            for k in &lists {
                if let Some(l) = scene.camera_lists.get_mut(k) {
                    l.push(i);
                }
            }
        }
        for c in &d.clear {
            let o = Vec3::from(d.origin);
            let dd = Vec3::from(d.along).normalize();
            let sv = Vec3::new(-dd.z, 0.0, dd.x);
            for p in scene.placements.iter_mut() {
                if !c.names.iter().any(|n| p.name.starts_with(n.as_str())) {
                    continue;
                }
                let w = Vec3::from(p.translate) - o;
                let (a, sd) = (w.dot(dd), w.dot(sv));
                if (c.along[0]..=c.along[1]).contains(&a) && (c.side[0]..=c.side[1]).contains(&sd) {
                    p.id = 0xffff_ff01;
                }
            }
        }
        for rs in &d.reskin {
            let Some((mut tex, _, _)) = borrowed(rs.from_zone, &rs.from_mesh, rs.from_model) else { continue };
            let tname = format!("seam {} {}", rs.from_zone, tex.name.trim());
            if !scene.textures.iter().any(|t| t.name == tname) {
                tex.name = tname.clone();
                scene.textures.push(tex);
            }
            let Some(mi) = scene.meshes.iter().position(|m| m.name == rs.mesh) else {
                log::warn!("seamless: dress {zone}: no mesh {} to reskin", rs.mesh);
                continue;
            };
            let mi = match rs.placement {
                Some(pi) => {
                    let name = format!("{}~seam{pi}", rs.mesh);
                    let i = scene.meshes.iter().position(|m| m.name == name).unwrap_or_else(|| {
                        let mut m = scene.meshes[mi].clone();
                        m.name = name.clone();
                        scene.meshes.push(m);
                        scene.meshes.len() - 1
                    });
                    if let Some(p) = scene.placements.get_mut(pi as usize) {
                        p.name = name;
                    }
                    i
                }
                None => mi,
            };
            for &k in &rs.models {
                if let Some(md) = scene.meshes[mi].models.get_mut(k) {
                    md.texture = tname.clone();
                }
            }
        }
        for (k, sl) in d.slabs.iter().enumerate() {
            let Some((mut tex, blending, color)) = borrowed(sl.zone, &sl.mesh, sl.model) else { continue };
            let tname = format!("seam {} {}", sl.zone, tex.name.trim());
            if !scene.textures.iter().any(|t| t.name == tname) {
                tex.name = tname.clone();
                scene.textures.push(tex);
            }
            let dark = |c: u32, f: f32| {
                let ch = |sh: u32| ((((c >> sh) & 0xff) as f32 * f).min(255.0) as u32) << sh;
                (c & 0xff00_0000) | ch(16) | ch(8) | ch(0)
            };
            let has = |e: &str| sl.slopes.iter().any(|x| x == e);
            let (a0, a1, s0, s1, r) = (sl.along[0], sl.along[1], sl.side[0], sl.side[1], sl.run);
            // Quads as frame corners (along, side, up) p00 p10 p11 p01, and a colour.
            let (ta, tb) = (sl.top, sl.bottom);
            let ea0 = if has("s0") { s0 - r } else { s0 };
            let ea1 = if has("s1") { s1 + r } else { s1 };
            let eb0 = if has("a0") { a0 - r } else { a0 };
            let eb1 = if has("a1") { a1 + r } else { a1 };
            let top_col = dark(color, sl.bright);
            let mut quads: Vec<([[f32; 3]; 4], u32)> = vec![([[a0, s0, ta], [a1, s0, ta], [a1, s1, ta], [a0, s1, ta]], top_col)];
            let sc_ = dark(color, sl.bright * 0.8);
            if has("a0") {
                quads.push(([[a0 - r, ea0, tb], [a0, s0, ta], [a0, s1, ta], [a0 - r, ea1, tb]], sc_));
            }
            if has("a1") {
                quads.push(([[a1, s0, ta], [a1 + r, ea0, tb], [a1 + r, ea1, tb], [a1, s1, ta]], sc_));
            }
            if has("s0") {
                quads.push(([[eb0, s0 - r, tb], [eb1, s0 - r, tb], [a1, s0, ta], [a0, s0, ta]], sc_));
            }
            if has("s1") {
                quads.push(([[a0, s1, ta], [a1, s1, ta], [eb1, s1 + r, tb], [eb0, s1 + r, tb]], sc_));
            }
            let mut vertices = Vec::new();
            let mut indices: Vec<u16> = Vec::new();
            let mut world_all = Vec::new();
            for (q, col) in &quads {
                let at = |u: f32, v: f32| {
                    let p0 = Vec3::from(q[0]).lerp(Vec3::from(q[1]), u);
                    let p1 = Vec3::from(q[3]).lerp(Vec3::from(q[2]), u);
                    let f = p0.lerp(p1, v);
                    (d.point(f.x, f.y, f.z), f)
                };
                let len_u = (Vec3::from(q[1]) - Vec3::from(q[0])).length().max((Vec3::from(q[2]) - Vec3::from(q[3])).length());
                let len_v = (Vec3::from(q[3]) - Vec3::from(q[0])).length().max((Vec3::from(q[2]) - Vec3::from(q[1])).length());
                let (nu, nv) = (((len_u / 1.5).ceil() as usize).max(1), ((len_v / 1.5).ceil() as usize).max(1));
                let base = vertices.len();
                let mut world = Vec::new();
                for j in 0..=nv {
                    for i in 0..=nu {
                        let (p, f) = at(i as f32 / nu as f32, j as f32 / nv as f32);
                        world.push(p);
                        let uv = if sl.frame_uv { [f.x * sl.per, f.y * sl.per] } else { [p.x * sl.per, p.z * sl.per] };
                        vertices.push(crate::dat::zone::Vertex {
                            pos: p.to_array(),
                            normal: [0.0, -1.0, 0.0],
                            color: *col,
                            uv,
                            delta: [0.0; 3],
                        });
                    }
                }
                let row = nu + 1;
                for j in 0..nv {
                    for i in 0..nu {
                        let (a, b, c, e) = (j * row + i, j * row + i + 1, (j + 1) * row + i + 1, (j + 1) * row + i);
                        for t in [[a, b, c], [a, c, e]] {
                            let [x, y, z] = t.map(|q| world[q]);
                            let t = if (z - x).cross(y - x).y < 0.0 { t } else { [t[0], t[2], t[1]] };
                                                        indices.extend(t.map(|q| (base + q) as u16));
                            tris.push(t.map(|q| world[q]));
                        }
                    }
                }
                // Shading normals: the face's own (up-facing in the zone's sense).
                if let [x, y, z] = [world[0], world[nu], world[world.len() - 1]] {
                    let n = (z - x).cross(y - x).normalize_or_zero();
                    let n = if n.y > 0.0 { -n } else { n };
                    for v in &mut vertices[base..] {
                        v.normal = n.to_array();
                    }
                }
                world_all.extend(world);
            }
            // Placed at its middle (the culling measures its distance from the placement), drawn relative to it.
            let (lo, hi) = world_all.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
            let mid = (lo + hi) / 2.0;
            for v in &mut vertices {
                v.pos = (Vec3::from(v.pos) - mid).to_array();
            }
            let (lo, hi) = (lo - mid, hi - mid);
            let name = made("slab", k);
            scene.meshes.push(crate::dat::zone::Mmb {
                name: name.clone(),
                min: lo.to_array(),
                max: hi.to_array(),
                models: vec![crate::dat::zone::Model { texture: tname, blending, vertices, indices, strip: false }],
                animated: false,
                mesh_type: 0,
            });
            let mut p = like.clone();
            p.name = name;
            p.translate = mid.to_array();
            p.rotate = [0.0; 3];
            p.scale = [1.0; 3];
            // Its lamps: those of the nearest placement of the floor it is drawn as (as the panels).
            if let Some(w) = scene
                .placements
                .iter()
                .filter(|q| !q.name.starts_with("seam_") && q.lights.iter().any(|l| *l != 0))
                .filter(|q| Vec3::from(q.translate).distance(mid) < 30.0)
                .min_by(|a, b| {
                    Vec3::from(a.translate).distance_squared(mid).total_cmp(&Vec3::from(b.translate).distance_squared(mid))
                })
            {
                log::info!("seamless: dress piece lights {:?} from {} (at {:?})", w.lights, w.name, w.translate);
                p.lights = w.lights;
            }
            let i = scene.placements.len() as u32;
            scene.placements.push(p);
            for k in &lists {
                if let Some(l) = scene.camera_lists.get_mut(k) {
                    l.push(i);
                }
            }
        }
        for (k, pn) in d.panels.iter().enumerate() {
            let Some((mut tex, blending, color)) = borrowed(pn.zone, &pn.mesh, pn.model) else { continue };
            let tname = format!("seam {} {}", pn.zone, tex.name.trim());
            if !scene.textures.iter().any(|t| t.name == tname) {
                tex.name = tname.clone();
                scene.textures.push(tex);
            }
            let color = match pn.rgb {
                Some([r, g, b]) => 0xff00_0000 | (r as u32) << 16 | (g as u32) << 8 | b as u32,
                None => color,
            };
            let col = {
                let ch = |sh: u32| ((((color >> sh) & 0xff) as f32 * pn.bright).min(255.0) as u32) << sh;
                (color & 0xff00_0000) | ch(16) | ch(8) | ch(0)
            };
            let p00 = d.point(pn.from[0], pn.from[1], pn.bottom);
            let p10 = d.point(pn.to[0], pn.to[1], pn.bottom);
            let p01 = d.point(pn.from[0], pn.from[1], pn.top);
            let len = (p10 - p00).length();
            let hgt = pn.top - pn.bottom;
            let (nu, nv) = (((len / 1.5).ceil() as usize).max(1), ((hgt / 1.5).ceil() as usize).max(1));
            let n = (p10 - p00).cross(p01 - p00).normalize_or_zero();
            let mut vertices = Vec::new();
            let mut indices: Vec<u16> = Vec::new();
            let mut world = Vec::new();
            for face in 0..2 {
                let base = vertices.len();
                for j in 0..=nv {
                    for i in 0..=nu {
                        let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
                        let p = p00 + (p10 - p00) * u + (p01 - p00) * v;
                        if face == 0 {
                            world.push(p);
                        }
                        vertices.push(crate::dat::zone::Vertex {
                            pos: p.to_array(),
                            // Each face's normal toward the side it is seen from (as drawn, the face seen from the
                            // hall had the wall's far side's normal: unlit beside the lamp in front of it).
                            normal: (if face == 0 { -n } else { n }).to_array(),
                            color: col,
                            uv: [u * len * pn.per, (1.0 - v) * hgt * pn.per],
                            delta: [0.0; 3],
                        });
                    }
                }
                let row = nu + 1;
                for j in 0..nv {
                    for i in 0..nu {
                        let (a, b, c, e) = (j * row + i, j * row + i + 1, (j + 1) * row + i + 1, (j + 1) * row + i);
                        let ts = if face == 0 { [[a, b, c], [a, c, e]] } else { [[a, c, b], [a, e, c]] };
                        for t in ts {
                            indices.extend(t.map(|q| (base + q) as u16));
                        }
                    }
                }
            }
            walls.extend([[p00, p10, p10 + (p01 - p00)], [p00, p10 + (p01 - p00), p01]]);
            let (lo, hi) = world.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
            let mid = (lo + hi) / 2.0;
            for v in &mut vertices {
                v.pos = (Vec3::from(v.pos) - mid).to_array();
            }
            let name = made("panel", k);
            scene.meshes.push(crate::dat::zone::Mmb {
                name: name.clone(),
                min: (lo - mid).to_array(),
                max: (hi - mid).to_array(),
                models: vec![crate::dat::zone::Model { texture: tname, blending, vertices, indices, strip: false }],
                animated: false,
                mesh_type: 0,
            });
            let mut p = like.clone();
            p.name = name;
            p.translate = mid.to_array();
            p.rotate = [0.0; 3];
            p.scale = [1.0; 3];
            // Its lamps: those of the nearest placement of the wall it is drawn as (the `like` placement's lights are
            // a floor's elsewhere in the hall: the back wall stood unlit beside the lamp in front of it).
            if let Some(w) = scene
                .placements
                .iter()
                .filter(|q| !q.name.starts_with("seam_") && q.lights.iter().any(|l| *l != 0))
                .filter(|q| Vec3::from(q.translate).distance(mid) < 30.0)
                .min_by(|a, b| {
                    Vec3::from(a.translate).distance_squared(mid).total_cmp(&Vec3::from(b.translate).distance_squared(mid))
                })
            {
                log::info!("seamless: dress piece lights {:?} from {} (at {:?})", w.lights, w.name, w.translate);
                p.lights = w.lights;
            }
            let i = scene.placements.len() as u32;
            scene.placements.push(p);
            for k in &lists {
                if let Some(l) = scene.camera_lists.get_mut(k) {
                    l.push(i);
                }
            }
        }
        for c in &d.copies {
            let Some(mesh) = scene.meshes.iter().find(|m| m.name == c.mesh).cloned() else {
                log::warn!("seamless: dress {zone}: no mesh {} to copy", c.mesh);
                continue;
            };
            let mut p = like.clone();
            p.name = c.mesh.clone();
            (p.translate, p.rotate, p.scale) = (c.translate, c.rotate, c.scale);
            let m = Mat4::from_cols_array_2d(&p.matrix());
            let nm = glam::Mat3::from_mat4(m);
            for md in &mesh.models {
                for t in crate::client::furniture::model_tris_pub(md) {
                    let w = t.map(|v| m.transform_point3(v));
                    let vn: Vec3 =
                        md.vertices.iter().filter(|v| t.contains(&Vec3::from(v.pos))).map(|v| nm * Vec3::from(v.normal)).sum();
                    let n = (w[2] - w[0]).cross(w[1] - w[0]);
                    tris.push(if n.dot(vn) < 0.0 { [w[0], w[2], w[1]] } else { w });
                }
            }
            let i = scene.placements.len() as u32;
            scene.placements.push(p);
            for l in &lists {
                if let Some(l) = scene.camera_lists.get_mut(l) {
                    l.push(i);
                }
            }
        }
        for (k, sh) in d.shapes.iter().enumerate() {
            let mut models = Vec::new();
            let mut all: Vec<Vec3> = Vec::new();
            for part in &sh.parts {
                let Some((mut tex, blending, color)) = borrowed(part.zone, &part.mesh, part.model) else { continue };
                let feather = !part.opacity.is_empty() && part.opacity.len() == part.pos.len() / 3;
                let prefix = if feather { "seam ground" } else { "seam" };
                let tname = format!("{prefix} {} {}", part.zone, tex.name.trim());
                if !scene.textures.iter().any(|t| t.name == tname) {
                    tex.name = tname.clone();
                    if feather {
                        // Ground textures carry an unrelated mask for retail's second material.
                        // Only the approach gradient controls alpha on this private copy.
                        for pixel in tex.rgba_mut().chunks_exact_mut(4) {
                            pixel[3] = 255;
                        }
                        tex.dxt = None;
                    }
                    scene.textures.push(tex);
                }
                let color = match part.rgb {
                    Some([r, g, b]) => 0xff00_0000 | (r as u32) << 16 | (g as u32) << 8 | b as u32,
                    None => color,
                };
                let n = part.pos.len() / 3;
                let pts: Vec<Vec3> = (0..n).map(|i| Vec3::new(part.pos[i * 3], part.pos[i * 3 + 1], part.pos[i * 3 + 2])).collect();
                let tri: Vec<[usize; 3]> = part
                    .tris
                    .chunks_exact(3)
                    .map(|t| [t[0] as usize, t[1] as usize, t[2] as usize])
                    .filter(|t| t.iter().all(|&q| q < n))
                    .collect();
                // Smooth normals from the faces round each vertex.
                let mut nrm = vec![Vec3::ZERO; n];
                for t in &tri {
                    // The renderer uses the same winding as the walkable slabs above.
                    let f = (pts[t[2]] - pts[t[0]]).cross(pts[t[1]] - pts[t[0]]);
                    for &q in t {
                        nrm[q] += f;
                    }
                }
                for t in tri.iter().filter(|_| !part.visual_only) {
                    let w = t.map(|q| pts[q]);
                    let f = (w[1] - w[0]).cross(w[2] - w[0]).normalize_or_zero();
                    // y down: an upward face's normal points to -y.
                    if f.y.abs() > 0.6 {
                        // As the pieces' faces: (w2 - w0) x (w1 - w0) points out of the floor (up, -y).
                        tris.push(if f.y > 0.0 { w } else { [w[0], w[2], w[1]] });
                    } else if sh.solid {
                        walls.push(w);
                    }
                }
                // Both faces drawn (each with its own normal), in runs of at most 30000 vertices.
                // Keep the shared centre depth-writing. Only triangles on the
                // approaches use the blend pass, with the same smooth normals.
                let (edges, core): (Vec<_>, Vec<_>) =
                    tri.into_iter().partition(|t| feather && t.iter().any(|&q| part.opacity[q] < 128));
                for (chunk, blending) in core.chunks(5000).map(|chunk| (chunk, blending))
                    .chain(edges.chunks(5000).map(|chunk| (chunk, (blending & 0x0fff) | 0x8000)))
                {
                    let mut vertices = Vec::new();
                    let mut indices: Vec<u16> = Vec::new();
                    for face in 0..2 {
                        for t in chunk {
                            let base = vertices.len() as u16;
                            for &q in t {
                                let nn = nrm[q].normalize_or_zero();
                                let mut tint = part.shade.get(q).map_or(color, |&v| {
                                    0xff00_0000 | u32::from(v) * 0x010101
                                });
                                if feather {
                                    tint = (tint & 0xffffff) | (u32::from(part.opacity[q]) << 24);
                                }
                                vertices.push(crate::dat::zone::Vertex {
                                    pos: pts[q].to_array(),
                                    normal: (if face == 0 { nn } else { -nn }).to_array(),
                                    color: tint,
                                    uv: [part.uv.get(q * 2).copied().unwrap_or(0.0), part.uv.get(q * 2 + 1).copied().unwrap_or(0.0)],
                                    delta: [0.0; 3],
                                });
                            }
                            indices.extend(if face == 0 { [base, base + 1, base + 2] } else { [base, base + 2, base + 1] });
                        }
                    }
                    all.extend(vertices.iter().map(|v| Vec3::from(v.pos)));
                    models.push(crate::dat::zone::Model { texture: tname.clone(), blending, vertices, indices, strip: false });
                }
            }
            if models.is_empty() {
                continue;
            }
            let (lo, hi) = all.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
            let mid = (lo + hi) / 2.0;
            for md in &mut models {
                for v in &mut md.vertices {
                    v.pos = (Vec3::from(v.pos) - mid).to_array();
                }
            }
            let name = made("shape", k);
            scene.meshes.push(crate::dat::zone::Mmb {
                name: name.clone(),
                min: (lo - mid).to_array(),
                max: (hi - mid).to_array(),
                models,
                animated: false,
                mesh_type: 0,
            });
            let mut p = like.clone();
            p.name = name;
            p.translate = mid.to_array();
            p.rotate = [0.0; 3];
            p.scale = [1.0; 3];
            if let Some(w) = scene
                .placements
                .iter()
                .filter(|q| !q.name.starts_with("seam_") && q.lights.iter().any(|l| *l != 0))
                .filter(|q| Vec3::from(q.translate).distance(mid) < 30.0)
                .min_by(|a, b| Vec3::from(a.translate).distance_squared(mid).total_cmp(&Vec3::from(b.translate).distance_squared(mid)))
            {
                p.lights = w.lights;
            }
            let i = scene.placements.len() as u32;
            scene.placements.push(p);
            for l in &lists {
                if let Some(l) = scene.camera_lists.get_mut(l) {
                    l.push(i);
                }
            }
        }
        if let Some([start, end, width]) = d.deck {
            let a = d.point(start, -width, 0.);
            let b = d.point(end, -width, 0.);
            let c = d.point(end, width, 0.);
            let e = d.point(start, width, 0.);
            // Collision uses (third - first) cross (second - first), y down.
            tris.extend([[a, c, b], [a, e, c]]);
        }
        for f in &d.fences {
            for w in f.points.windows(2) {
                let (a0, a1) = (d.point(w[0][0], w[0][1], f.low), d.point(w[1][0], w[1][1], f.low));
                let (b0, b1) = (d.point(w[0][0], w[0][1], f.high), d.point(w[1][0], w[1][1], f.high));
                // Both faces: blocks from either side.
                walls.extend([[a0, a1, b1], [a0, b1, b0], [a0, b1, a1], [a0, b0, b1]]);
            }
        }
        for (k, f) in d.fillets.iter().enumerate() {
            let Some(src) = scene.meshes.iter().find(|m| m.name == f.mesh).and_then(|m| m.models.get(f.model)).cloned() else {
                log::warn!("seamless: dress {zone}: no mesh {} model {}", f.mesh, f.model);
                continue;
            };
            let Some(old_tris) = scene.collision.as_ref().map(|c| c.tris.clone()) else { continue };
            let (na, ns) = (((f.along[1] - f.along[0]) / f.step) as usize + 1, ((f.side[1] - f.side[0]) / f.step) as usize + 1);
            let old = top_grid(d, &old_tris, f.along[0], f.side[0], f.step, na, ns);
            let new = top_grid(d, &tris, f.along[0], f.side[0], f.step, na, ns);
            // The top of both; and how far the pieces stand over the old ground.
            let top: Vec<f32> = old.iter().zip(&new).map(|(o, n)| if n.is_nan() { *o } else if o.is_nan() { *n } else { o.max(*n) }).collect();
            let over: Vec<f32> = old.iter().zip(&new).map(|(o, n)| if n.is_nan() || o.is_nan() { -9.0 } else { n - o }).collect();
            let r = (f.blur / f.step).ceil() as isize;
            let sig2 = 2.0 * (f.blur / 2.0).powi(2);
            let at = |ia: isize, is: isize| -> Option<usize> {
                (ia >= 0 && is >= 0 && (ia as usize) < na && (is as usize) < ns).then(|| ia as usize * ns + is as usize)
            };
            let out = |a: f32, sd: f32| f.keep_out.iter().any(|b| a >= b[0] && a <= b[1] && sd >= b[2] && sd <= b[3]);
            // Height and weight (0: tucked under the old ground and into the pieces; 1: the smooth surface) per cell.
            let mut hgt = vec![f32::NAN; na * ns];
            let mut smooth_of = vec![f32::NAN; na * ns];
            let mut wraw = vec![0f32; na * ns];
            for ia in 0..na as isize {
                for is in 0..ns as isize {
                    let k = at(ia, is).unwrap();
                    let (a, sd) = (f.along[0] + ia as f32 * f.step, f.side[0] + is as f32 * f.step);
                    if old[k].is_nan() || out(a, sd) {
                        continue;
                    }
                    let (mut acc, mut wsum, mut near) = (0.0, 0.0, -9.0f32);
                    for da in -r..=r {
                        for ds in -r..=r {
                            let Some(q) = at(ia + da, is + ds) else { continue };
                            if top[q].is_nan() {
                                continue;
                            }
                            let w = (-(((da * da + ds * ds) as f32) * f.step * f.step) / sig2).exp();
                            acc += top[q] * w;
                            wsum += w;
                            near = near.max(over[q].min(f.reach));
                        }
                    }
                    if wsum == 0.0 {
                        continue;
                    }
                    let smooth = acc / wsum;
                    // Only near a crease (a piece within the blur standing up to `reach` over the old ground).
                    let crease = (near / 0.5).clamp(0.0, 1.0);
                    // Into the pieces where they stand high here.
                    let steep = 1.0 - ((over[k] - f.reach * 0.6) / (f.reach * 0.4)).clamp(0.0, 1.0);
                    wraw[k] = crease * steep;
                    smooth_of[k] = smooth.max(top[k]) + 0.08;
                }
            }
            // The weights blurred too (no lip where the surface starts), then each cell between tucked under the top
            // (0.4 below it: hidden) and the smooth surface.
            for ia in 0..na as isize {
                for is in 0..ns as isize {
                    let k = at(ia, is).unwrap();
                    if smooth_of[k].is_nan() {
                        continue;
                    }
                    let (mut acc, mut wsum) = (0.0, 0.0);
                    for da in -r..=r {
                        for ds in -r..=r {
                            let Some(q) = at(ia + da, is + ds) else { continue };
                            let w = (-(((da * da + ds * ds) as f32) * f.step * f.step) / sig2).exp();
                            acc += wraw[q] * w;
                            wsum += w;
                        }
                    }
                    let w = (acc / wsum).min(wraw[k].max(acc / wsum * 0.999));
                    let w = w * w * (3.0 - 2.0 * w);
                    let under = top[k] - 0.4;
                    hgt[k] = under + (smooth_of[k] - under) * w;
                }
            }
            // The grid as quads where all four corners have a height.
            let gc = ground_col.unwrap_or([128.0; 4]);
            let color = u32::from_le_bytes(gc.map(|c| c.round().clamp(0.0, 255.0) as u8));
            let (mut du, mut dp) = (0.0f32, 0.0f32);
            for w in src.vertices.windows(2) {
                du += (Vec2::from(w[1].uv) - Vec2::from(w[0].uv)).length();
                dp += (Vec3::from(w[1].pos) - Vec3::from(w[0].pos)).length();
            }
            let per = if dp > 0.0 { du / dp } else { 0.25 };
            let mut vertices = Vec::new();
            let mut index_of = vec![u32::MAX; na * ns];
            let mut world = Vec::new();
            for ia in 0..na {
                for is in 0..ns {
                    let k = ia * ns + is;
                    if hgt[k].is_nan() {
                        continue;
                    }
                    let (a, sd) = (f.along[0] + ia as f32 * f.step, f.side[0] + is as f32 * f.step);
                    let p = d.point(a, sd, hgt[k]);
                    // Normal from the neighbours' heights (y down).
                    let hh = |da: isize, ds: isize| at(ia as isize + da, is as isize + ds).map(|q| hgt[q]).filter(|h| !h.is_nan()).unwrap_or(hgt[k]);
                    let ga = (hh(1, 0) - hh(-1, 0)) / (2.0 * f.step);
                    let gs = (hh(0, 1) - hh(0, -1)) / (2.0 * f.step);
                    let dd = Vec3::from(d.along).normalize();
                    let sv = Vec3::new(-dd.z, 0.0, dd.x);
                    let n = (Vec3::NEG_Y - dd * ga - sv * gs).normalize();
                    index_of[k] = vertices.len() as u32;
                    world.push(p);
                    vertices.push(crate::dat::zone::Vertex {
                        pos: p.to_array(),
                        normal: n.to_array(),
                        color,
                        uv: [p.x * per, p.z * per],
                        delta: [0.0; 3],
                    });
                }
            }
            let mut indices: Vec<u16> = Vec::new();
            if vertices.len() < 0xffff {
                for ia in 0..na.saturating_sub(1) {
                    for is in 0..ns.saturating_sub(1) {
                        let c = [ia * ns + is, ia * ns + is + 1, (ia + 1) * ns + is + 1, (ia + 1) * ns + is];
                        if c.iter().any(|&q| index_of[q] == u32::MAX) {
                            continue;
                        }
                        // Only where it fills a crease: a quad lying on (or under) the ground already there adds
                        // nothing and fought it for depth further off (the mountains' shimmer).
                        if c.iter().all(|&q| hgt[q] < top[q] + 0.15) {
                            continue;
                        }
                        let v = c.map(|q| index_of[q] as usize);
                        for t in [[v[0], v[1], v[2]], [v[0], v[2], v[3]]] {
                            let [x, y, z] = t.map(|q| world[q]);
                            let t = if (z - x).cross(y - x).y < 0.0 { t } else { [t[0], t[2], t[1]] };
                            indices.extend(t.map(|q| q as u16));
                            tris.push(t.map(|q| world[q]));
                        }
                    }
                }
            }
            if indices.is_empty() {
                continue;
            }
            let (lo, hi) = world.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
            let mid = (lo + hi) / 2.0;
            for v in &mut vertices {
                v.pos = (Vec3::from(v.pos) - mid).to_array();
            }
            let name = made("fillet", k);
            scene.meshes.push(crate::dat::zone::Mmb {
                name: name.clone(),
                min: (lo - mid).to_array(),
                max: (hi - mid).to_array(),
                models: vec![crate::dat::zone::Model { texture: src.texture.clone(), blending: src.blending, vertices, indices, strip: false }],
                animated: false,
                mesh_type: 0,
            });
            let mut p = like.clone();
            p.name = name;
            p.translate = mid.to_array();
            p.rotate = [0.0; 3];
            p.scale = [1.0; 3];
            let i = scene.placements.len() as u32;
            scene.placements.push(p);
            for l in &lists {
                if let Some(l) = scene.camera_lists.get_mut(l) {
                    l.push(i);
                }
            }
        }
        if let Some(c) = scene.collision.as_mut() {
            c.add_tris(&tris, false);
            c.add_tris(&walls, true);
        }
        log::info!(
            "seamless: dressed zone {zone}: {} pieces ({} faces), {} fence faces",
            d.pieces.len(),
            tris.len(),
            walls.len()
        );
    }
}


#[cfg(test)]
mod city_passage_tests {
    use super::*;

    #[test]
    fn sandoria_gates_select_the_correct_passage() {
        check_passages(230..=232, 4);
    }

    #[test]
    fn bastok_gates_select_the_correct_passage() {
        check_passages(234..=236, 5);
    }

    fn check_passages(zones: std::ops::RangeInclusive<u16>, expected: usize) {
        let (table, _) = parse_table(TABLE).unwrap();
        let mut count = 0;
        for b in table.iter().filter(|b| zones.contains(&b.a)) {
            count += 1;
            assert!(b.shared_sun && b.cross_at_line);
            for zone in [b.a, b.b] {
                let (n, face) = b.face(zone).unwrap();
                let (other, xf) = b.from(zone).unwrap();
                let (_, far) = b.face(other).unwrap();
                assert!(ground_dist(xf.transform_point3(face), far) < 0.001);
                for step in [0., 4., 12.] {
                    let p = face - n * step;
                    let picked = near(zone, p, |q| q.draw).unwrap();
                    assert_eq!(picked.name, b.name);
                    let k = sky_weight(b, zone, p).unwrap();
                    assert!((k + sky_weight(b, other, xf.transform_point3(p)).unwrap() - 1.).abs() < 0.00001);
                }
            }
        }
        if all_on() { assert_eq!(count, expected); }
    }
}


#[test]
fn northern_gate_lighting_matches_both_views() {
    let swift_gate = Vec3::new(-177.516, -65.0, 420.0);
    assert!(visible_border(100, swift_gate).is_none());
    let gate = borders().iter().find(|b| b.a_line == "z6f2").unwrap();
    assert_eq!(sky_weight(gate, 100, swift_gate).unwrap_or_default(), 0.0);
    let (_, xf) = gate.from(100).unwrap();
    let sample = |zone| {
        let (n, p) = gate.face(zone).unwrap();
        let lamp = super::lamps::Glow { pos: p, slot: None, colour: 0x80808080 };
        let mix = border_lights(zone, p, &[lamp], None).unwrap();
        let inward = if zone == 100 { -n } else { n };
        for distance in [0.0, 3.5, 7.5] {
            assert!((p + inward * distance - mix.point).dot(n).abs() < 0.4 * mix.blend);
        }
        mix.point
    };
    assert!(xf.transform_point3(sample(100)).distance(sample(231)) < 0.001);
}

#[test]
fn bastok_lamps_keep_native_lighting_with_player_light() {
    let gate = borders().iter().find(|b| b.a == 236 && b.b == 106).unwrap();
    for zone in [gate.a, gate.b] {
        let (_, p) = gate.face(zone).unwrap();
        for level in [0.0, 0.05, 1.0] {
            assert!(border_lights(zone, p, &[], Some((p, level))).is_none());
        }
        let lamp = super::lamps::Glow { pos: p, slot: None, colour: 0x80808080 };
        let mix = border_lights(zone, p, &[lamp], Some((p, 1.0))).unwrap();
        assert_eq!(mix.lights.len(), 2);
        assert_eq!(mix.lights[1], own_light_of(p, 1.0));
    }
}

#[test]
fn bastok_view_follows_eye_before_and_after_handoff() {
    let b = borders().iter().find(|b| b.a == 236 && b.b == 106).unwrap();
    for z in [b.a, b.b] {
        let (to, xf) = b.from(z).unwrap();
        let (n, p) = b.face(z).unwrap();
        for distance in [-4.0, -0.05, 0.05, 1.5, 4.0] {
            let eye = p + n * distance;
            let crossed = b.eye_across(z, eye);
            assert_eq!(crossed, distance > 0.0);
            assert_ne!(crossed, b.eye_across(to, xf.transform_point3(eye)));
            let portal = b.scenery_cut(z, crossed).unwrap().portal.unwrap();
            assert!(portal.normal.dot(eye) + portal.d > 0.0);
        }
    }
}

#[test]
fn bastok_bridge_uses_native_lines_and_scenery() {
    for (zone, tag) in [(237,"z6l0"), (235,"z6j6"), (234,"z6i2"), (235,"z6j0")] {
        assert!(is_seamless_line(zone, tag));
    }
    for (zone, tag) in [(231,"z6f8"), (100,"z2sa"), (234,"z6i4"), (172,"z4s0")] {
        assert!(!is_seamless_line(zone, tag));
        assert!(super::zonefade::swift(Some(zone), tag).is_some());
    }
    // The shaft and upper landing must not expose the Markets tunnel.
    assert!(visible_border(237, Vec3::new(-55.98, -9.98, -12.02)).is_none());
    assert!(!is_seamless_line(236, "z6k2"));
    assert!(!is_seamless_line(235, "z6j2"));
    assert!(visible_border(236, Vec3::new(-167., -1., -53.)).is_none());
    for b in borders().iter().filter(|b| b.bastok_gate()) {
        for z in [b.a, b.b] {
            let (n, p) = b.face(z).unwrap();
            assert!(b.on_approach(z, p - n * 20.0));
            assert!(!b.on_approach(z, p + Vec3::new(-n.z, 0.0, n.x) * 40.0));
            assert!(b.scenery_cut(z, true).unwrap().portal.is_some());
        }
    }
}

#[test]
fn shipped_crossings_are_visible_in_both_directions() {
    let (table, _) = parse_table(TABLE).unwrap();
    assert_eq!(table.len(), 18);
    for b in table {
        for zone in [b.a,b.b] {
            let (normal, face) = b.face(zone).unwrap();
            let side = Vec3::new(-normal.z,0.,normal.x);
            let (other, xf) = b.from(zone).unwrap();
            let (_, back) = b.from(other).unwrap();
            if (230..=242).contains(&b.a) {
                for lateral in [-50.,50.] {
                    let off_axis = face - normal * 5. + side * lateral;
                    assert!(!b.on_approach(zone,off_axis));
                    assert!(!visible_border(zone,off_axis).is_some_and(|q| q.name == b.name));
                }
            }
            for approach in [0., 2., 6.] {
                for offset in [-1.,0.,1.] {
                    let at = face - normal * approach + side * offset;
                    assert_eq!(visible_border(zone, at).map(|q| q.name.as_str()), Some(b.name.as_str()), "{} at {at:?}", zone);
                    assert!(back.transform_point3(xf.transform_point3(at)).distance(at) < 0.01);
                }
            }
        }
    }
}

#[test]
fn windurst_waters_keeps_residential_stairs_outside_walls() {
    let stairs = Vec3::new(158.016, -2.65, -53.7);
    let b = near(238, stairs, |b| b.load).unwrap();
    assert_eq!((b.a, b.b), (238, 239));
    assert!(visible_border(238, stairs).is_none());
    for zone in [238, 239] {
        let (normal, gate) = b.face(zone).unwrap();
        let side = Vec3::new(-normal.z, 0., normal.x);
        for distance in [-24., -4., 0., 4.] {
            for edge in [-4., 0., 4.] {
                let feet = gate + normal * distance + side * edge;
                assert_eq!(visible_border(zone, feet).map(|v| (v.a, v.b)), Some((238, 239)));
            }
        }
        assert!(visible_border(zone, gate - normal * 5. + side * 50.).is_none());
    }
}

#[test]
fn sandoria_gate_support_and_grilles() {
    for b in borders().iter().filter(|b| b.a == 230 && b.bounded_gate()) {
        let (to, xf) = b.from(230).unwrap();
        let (n, p) = b.face(230).unwrap();
        for d in [-4.0, -0.05, 0.05, 4.0] {
            let eye = p + d * n;
            assert_ne!(b.eye_across(230, eye), b.eye_across(to, xf.transform_point3(eye)));
        }
        if to == 231 {
            assert!(!b.band_in_door);
            assert!((p.z - 54.415).abs() < 0.01);
        } else {
            assert!(b.door.half_width >= 3.38);
        }
    }
}

#[cfg(test)]
#[test]
fn metalworks_crossing_is_inside_both_tunnels() {
    // Shared closed hallway spans roughly -205.44 to -208.44 in Markets.
    // The market stalls and Big Harvest stand outside its eastern mouth.
    for (zone, tag, x, y, sign) in [(235, "z6j6", -206.84, -10., -1.), (237, "z6l0", -10.025, 0., 1.)] {
        for z in [-2.7, 0., 2.7] {
            let at = |d: f32| Vec3::new(x + sign * d, y, z);
            assert_eq!(past_line(zone, tag, at(-2.4)), Some(false));
            assert_eq!(past_line(zone, tag, at(0.)), Some(false));
            assert_eq!(past_line(zone, tag, at(0.5)), Some(true));
        }
    }
    let gate = borders().iter().find(|b| (b.a, b.b) == (235, 237)).unwrap();
    let weight = |zone, p: Vec3| {
        let [nx, nz, d, w] = gate.light_plane(zone).unwrap();
        let x = (nx * p.x + nz * p.z + d) / w;
        smooth((x + 1.) * 0.5)
    };
    for i in -32..=32 {
        let p = Vec3::new(-206.84 + i as f32 * 0.1, -10., -0.046);
        assert!((weight(235, p) + weight(237, gate.a_to_b().transform_point3(p)) - 1.).abs() < 0.001);
    }
    let inside = Vec3::new(-12., -1.6, 0.);
    let guard = Vec3::new(-204.003 + 196.815, 0.002, 3.956 + 0.038);
    assert!(guest_visible(237, 235, inside, inside, guard));
    assert!(!guest_visible(237, 235, inside, inside, guard + Vec3::Z * 10.));
}
