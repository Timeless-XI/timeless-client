//! Seamless zoning (ours, Timeless XI). A seamless border joins two zones: near it, the zone on the other side is
//! loaded and drawn in place through the border's transform, and walking over the line zones with no fade. The
//! borders and their transforms are in assets/timeless/borders.json (kept in step with the server's
//! modules/seamless_zoning, which places a character who crosses at the matching spot). docs/seamless-zoning.md.

use glam::{Mat4, Vec2, Vec3};
use serde::Deserialize;
use std::sync::OnceLock;

const TABLE: &str = include_str!("../../assets/timeless/borders.json");

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)] // a_line / b_line / radius: the crossing (next round) and the server's check
pub struct Border {
    pub name: String,
    pub a: u16,
    pub a_line: String,
    pub a_centre: [f32; 3],
    pub b: u16,
    pub b_line: String,
    pub b_centre: [f32; 3],
    /// A -> B: b = rotY(yaw) * a + offset, with x' = x cos - z sin, z' = x sin + z cos (the server's sense).
    pub yaw: f32,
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

pub fn borders() -> &'static [Border] {
    static T: OnceLock<Vec<Border>> = OnceLock::new();
    // FFXI_BORDERS=<path>: a borders.json read at start instead of the built-in one (for working on a border).
    let text = std::env::var("FFXI_BORDERS").ok().and_then(|p| std::fs::read_to_string(p).ok());
    T.get_or_init(|| match serde_json::from_str::<File>(text.as_deref().unwrap_or(TABLE)) {
        Ok(f) => f.borders,
        Err(e) => {
            log::warn!("seamless: borders.json: {e}");
            Vec::new()
        }
    })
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
        let (n, c) = (self.out_of(zone)?, self.centre(zone)?);
        let n = Vec3::new(n.x, 0.0, n.z).normalize_or_zero();
        let along = if zone == self.door.zone { self.door.face } else { -self.door.face };
        Some((n, c + n * along))
    }

    pub fn seam(&self, zone: u16, radius: f32, margin: f32) -> Option<crate::render::Seam> {
        let (n, c) = self.face(zone)?;
        // Cut where n.p - n.c - margin > 0 (radius 0: nothing by the disc; a portal may still cut).
        Some(crate::render::Seam { normal: n, d: -n.dot(c) - margin, centre: c, radius: radius.max(0.0), portal: None, keep: None })
    }

    /// `zone`'s cut as the zone you are in: within its radius, and past its line wherever the door shows the zone
    /// across (that is drawn there instead).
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
            top: self.door.top + dy,
            bottom: self.door.bottom + dy,
            hide_inside: false,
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

/// Whether the zone line `tag` of `zone` is a seamless border's.
#[allow(dead_code)] // the crossing (next round)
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
    let Some((to, xf)) = near(zone, eye, |b| b.draw).and_then(|b| b.from(zone)) else { return false };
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
    near(zone, pos, |b| b.draw)
        .and_then(|b| b.seam_here(zone))
        .is_some_and(|s| s.normal.x * pos.x + s.normal.z * pos.z + s.d > 0.0)
}

/// Whether `pos` stands inside the zone you are in's drawn-over footprint at a seamless border (its seam's disc,
/// past the face: the zone across's gatehouse stands there).
pub fn in_footprint(zone: Option<u16>, pos: Vec3) -> bool {
    let Some(zone) = zone else { return false };
    let Some(b) = near(zone, pos, |b| b.draw) else { return false };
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
        let b = near(zone, pos, |b| b.draw)?;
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

/// Each frame, before the zone pass: the zone you are in is cut past a seamless border within its draw range.
pub fn main_seam(zone: Option<u16>, pos: Vec3) -> Option<crate::render::Seam> {
    let zone = zone?;
    near(zone, pos, |b| b.draw).and_then(|b| b.seam_here(zone))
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
    main: &crate::render::ZoneRenderer,
    gpu: &crate::render::Gpu,
    encoder: &mut wgpu::CommandEncoder,
    color: &wgpu::TextureView,
    depth: &wgpu::TextureView,
    camera: &crate::render::Camera,
    aspect: f32,
) -> bool {
    let Some(zone) = zone else { return false };
    let Some((to, xf)) = near(zone, pos, |b| b.draw).and_then(|b| b.from(zone)) else { return false };
    let Some(border) = near(zone, pos, |b| b.draw) else { return false };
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
    let r = match (ready, back.as_mut()) {
        (Some(ready), _) => &mut ready.gpu.0,
        (None, Some((_, r))) => r,
        _ => return false,
    };
    // Its night as when it was the zone you were in: its lamps on their scenery, each lamp's level (Modern nights),
    // with the flicker's clock running on (else its walls lit differently until the crossing, then snapped).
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
    let own = across_light(to).map(|mut l| {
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
    r.seam = border.seam_across(to);
    if let Some(h) = stand_in_of(to) {
        r.set_seam_hidden(gpu, &h);
    }
    // It draws first: it clears and draws the sky; the zone you are in then draws over it.
    (r.clear_color, r.clear_depth) = (true, true);
    r.set_camera_list(gpu, 0, None);
    r.render(gpu, encoder, color, depth, &carry_camera(camera, xf), aspect, &[]);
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
    /// The zone-in came; the crossing ends once we stand in the new zone.
    pub arrived: bool,
}

static CROSSING: std::sync::Mutex<Option<Crossing>> = std::sync::Mutex::new(None);

/// How long a crossing may wait for its zone-in before the usual fade takes over (a refused line, a slow server).
const CROSSING_WAIT: f32 = 6.0;

/// A zone line asked for: a seamless crossing if it is a seamless border's and the zone across is loaded.
pub fn begin(zone: Option<u16>, tag: &str, preload: &Option<super::preload::Preload>) -> bool {
    let Some(zone) = zone else { return false };
    let Some((to, xf)) =
        borders().iter().find(|b| b.line(zone).is_some_and(|l| tag.starts_with(l))).and_then(|b| b.from(zone))
    else {
        return false;
    };
    let ready = preload.as_ref().is_some_and(|p| p.zone == to && p.ready.is_some());
    log::info!(
        "seamless: crossing to zone {to} ({})",
        if ready { "no fade" } else { "not loaded yet: the usual fade" }
    );
    *CROSSING.lock().unwrap() =
        ready.then_some(Crossing { since: std::time::Instant::now(), from: zone, to, xf, arrived: false });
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
    near(zone, pos, |b| b.draw)?.from(zone).map(|(to, _)| to)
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

pub fn set_across_night(zone: Option<u16>) {
    *ACROSS_NIGHT.lock().unwrap() = zone;
}

fn across_night() -> Option<u16> {
    *ACROSS_NIGHT.lock().unwrap()
}

/// The zone across's own light this frame (client/mod.rs world_lighting).
static ACROSS_LIGHT: std::sync::Mutex<Option<(u16, crate::dat::weather::Lighting)>> = std::sync::Mutex::new(None);

pub fn set_across_light(l: Option<(u16, crate::dat::weather::Lighting)>) {
    *ACROSS_LIGHT.lock().unwrap() = l;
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

pub fn morph(env: Option<crate::dat::weather::Env>) -> Option<crate::dat::weather::Env> {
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
    let scene = ACROSS_ENV.lock().unwrap().filter(|(z, _)| *z == to).map(|(_, e)| e);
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
        borders().iter().find(|b| b.from(f).is_some_and(|(t, _)| t == to)).and_then(|b| b.line(to)).map(String::from)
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
    lines.iter().find(|r| skip.as_deref().is_none_or(|l| !r.name.starts_with(l)) && touches(r))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_loads_and_round_trips() {
        let b = &borders()[0];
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
        for b in borders() {
            let p = b.a_to_b().transform_point3(Vec3::from(b.a_centre));
            assert!(ground_dist(p, Vec3::from(b.b_centre)) < 0.5, "{}: {p}", b.name);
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
        let b = &borders()[0];
        let xf = b.a_to_b();
        // Walking into Jeuno in Rolanberry (+z) is walking into Lower Jeuno at (0.5, 0.866) there.
        let y = carry_yaw(0.0, xf);
        let f = Vec3::new(y.sin(), 0.0, y.cos());
        assert!((f - Vec3::new(0.5, 0.0, 0.866)).length() < 0.01, "{f}");
    }
    #[test]
    fn arrival_line_is_latched_until_stepped_off() {
        use crate::dat::zone::Region;
        let back = Region { name: "z6t0z327".into(), ..Default::default() };
        let other = Region { name: "z6t2abcd".into(), ..Default::default() };
        let lines = [back.clone(), other.clone()];
        // Arrived in Lower Jeuno from Rolanberry, standing on the line back: not sent back.
        zoned(Some(110), 245);
        assert!(touching(Some(245), &lines, Vec3::from(borders()[0].b_centre), |r| r.name == back.name).is_none());
        // Still on it: still latched. Another line works meanwhile.
        assert_eq!(
            touching(Some(245), &lines, Vec3::from(borders()[0].b_centre), |_| true).map(|r| r.name.as_str()),
            Some("z6t2abcd")
        );
        // Stepped off, then back on: it zones.
        assert!(touching(Some(245), &lines, Vec3::from(borders()[0].b_centre), |_| false).is_none());
        assert_eq!(
            touching(Some(245), &lines, Vec3::from(borders()[0].b_centre), |r| r.name == back.name)
                .map(|r| r.name.as_str()),
            Some("z6t0z327")
        );
        // A zone-in that is not over a border latches nothing.
        zoned(Some(244), 245);
        assert_eq!(
            touching(Some(245), &lines, Vec3::from(borders()[0].b_centre), |r| r.name == back.name)
                .map(|r| r.name.as_str()),
            Some("z6t0z327")
        );
    }

    #[test]
    fn cuts_face_each_other() {
        let b = &borders()[0];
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
    fn rolanberry_line_zones_only_through_the_door() {
        let b = &borders()[0];
        let c = Vec3::from(b.a_centre);
        assert!(through_door(110, "z326z6t1", c + Vec3::new(5.0, 0.0, 0.0)));
        assert!(!through_door(110, "z326z6t1", c + Vec3::new(20.0, 0.0, 0.0)));
        assert!(through_door(110, "z322abcd", c + Vec3::new(20.0, 0.0, 0.0)));
    }

    #[test]
    fn carried_pos_keeps_our_spot() {
        let b = &borders()[0];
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
        let b = &borders()[0];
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

/// A zone's own scenery rearranged at a seamless border (borders.json `dress`): its pieces placed again in a frame at
/// the line (`origin`, `along` into the other zone, side to the left of it, up), with their collision, and walls the
/// player cannot pass.
#[derive(Clone, Debug, Deserialize)]
pub struct Dress {
    pub zone: u16,
    pub origin: [f32; 3],
    pub along: [f32; 3],
    /// The placement the new pieces copy their other fields from (lights, area, level of detail, camera lists).
    pub like: u32,
    #[serde(default)]
    pub pieces: Vec<Piece>,
    #[serde(default)]
    pub fences: Vec<Fence>,
    /// Placements not drawn (their collision stays).
    #[serde(default)]
    pub hide: Vec<u32>,
    #[serde(default)]
    pub ramps: Vec<Ramp>,
    /// Raised stone floors made here: a flat top with sloped sides down into the ground (like the base of Lower
    /// Jeuno's guidestones), drawn with another zone's model's texture and walked on.
    #[serde(default)]
    pub slabs: Vec<Slab>,
    /// Placements by name prefix within an along / side box not drawn (grass tufts through the stone).
    #[serde(default)]
    pub clear: Vec<Clear>,
    /// A mesh of the zone's ground whose grass colour the pieces' feet are shaded toward (they draw from copies).
    #[serde(default)]
    pub ground: Option<String>,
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
    static T: OnceLock<Vec<Dress>> = OnceLock::new();
    let text = std::env::var("FFXI_BORDERS").ok().and_then(|p| std::fs::read_to_string(p).ok());
    T.get_or_init(|| match serde_json::from_str::<DressFile>(text.as_deref().unwrap_or(TABLE)) {
        Ok(f) => f.dress,
        Err(e) => {
            log::warn!("seamless: borders.json dress: {e}");
            Vec::new()
        }
    })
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
    for d in dressings().iter().filter(|d| d.zone == zone) {
        let Some(like) = scene.placements.get(d.like as usize).cloned() else {
            log::warn!("seamless: dress {zone}: no placement {}", d.like);
            continue;
        };
        for &h in &d.hide {
            if let Some(p) = scene.placements.get_mut(h as usize) {
                p.id = 0xffff_ff01;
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
            let name = format!("seam_ramp{k}");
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
                    d.point(f.x, f.y, f.z)
                };
                let len_u = (Vec3::from(q[1]) - Vec3::from(q[0])).length().max((Vec3::from(q[2]) - Vec3::from(q[3])).length());
                let len_v = (Vec3::from(q[3]) - Vec3::from(q[0])).length().max((Vec3::from(q[2]) - Vec3::from(q[1])).length());
                let (nu, nv) = (((len_u / 1.5).ceil() as usize).max(1), ((len_v / 1.5).ceil() as usize).max(1));
                let base = vertices.len();
                let mut world = Vec::new();
                for j in 0..=nv {
                    for i in 0..=nu {
                        let p = at(i as f32 / nu as f32, j as f32 / nv as f32);
                        world.push(p);
                        vertices.push(crate::dat::zone::Vertex {
                            pos: p.to_array(),
                            normal: [0.0, -1.0, 0.0],
                            color: *col,
                            uv: [p.x * sl.per, p.z * sl.per],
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
            let name = format!("seam_slab{k}");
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
            let i = scene.placements.len() as u32;
            scene.placements.push(p);
            for k in &lists {
                if let Some(l) = scene.camera_lists.get_mut(k) {
                    l.push(i);
                }
            }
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
            let name = format!("seam_fillet{k}");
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
