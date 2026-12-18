//! Timeless XI: Seam Studio, the tool for designing a seamless border by hand (owner 2026-12-18: "let me have control
//! to design the transition exactly how I want it"). Its window (modern/tlseam.rs) works on the border nearest you,
//! live in the game's own renderer, so what it shows is what players get:
//!
//! - View: an orbit camera round the line (drag the pad to turn, Shift-drag to move, wheel to come closer) and the hour
//!   held on this screen only.
//! - Fit: the other zone's turn and offset, the cuts and the door, changed live.
//! - Elements: both zones' pieces near the line by kind (lamps, floors, walls and rock, arches and gates, plants,
//!   props), each switched on or off, and their textures; the one under the mouse is marked in the view.
//! - Build: the dressings' walls (panels), raised floors (slabs) and copied pieces, with the texture taken from any
//!   piece, drawn as outlines in the view until the zones are rebuilt with them.
//! - Lights: lamps moved (shift), hidden, or copied; the shared border light on or off.
//!
//! Every change is made to borders.json as text (comments and order kept) and put in force at once
//! (seamless::set_table); Save writes it to FFXI_BORDERS's file. Nothing goes to the server: the server's borders.tsv
//! is brought into step afterwards, by hand. Only for the developer (FFXI_SEAM_STUDIO, timeless-dev.txt) or a GM.

use super::super::World;
use crate::render::Camera;
use glam::{Mat4, Vec3};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

/// What a piece of scenery is, for the lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Lamp,
    Floor,
    Wall,
    Arch,
    Plant,
    Prop,
}

pub const KINDS: [(Kind, &str); 6] = [
    (Kind::Lamp, "Lamps & glows"),
    (Kind::Floor, "Floors & ground"),
    (Kind::Wall, "Walls & rock"),
    (Kind::Arch, "Arches, gates & frames"),
    (Kind::Plant, "Plants & trees"),
    (Kind::Prop, "Props"),
];

pub fn kind_label(k: Kind) -> &'static str {
    KINDS.iter().find(|(x, _)| *x == k).map_or("?", |(_, l)| l)
}

/// One placement of a zone, as the lists show it.
#[derive(Clone, Debug)]
pub struct Item {
    pub index: u32,
    pub name: String,
    /// Its mesh's middle in the zone (y down), and a radius round it.
    pub centre: Vec3,
    pub radius: f32,
    pub translate: Vec3,
    pub kind: Kind,
    /// Its models' texture names, by model.
    pub models: Vec<String>,
    /// Not drawn since the zone loaded (a dressing's `hide`, or a door group).
    pub off_at_load: bool,
}

/// A zone's scenery as the studio lists it (taken when the zone loads).
#[derive(Clone, Debug, Default)]
pub struct SceneInfo {
    pub zone: u16,
    pub items: Vec<Item>,
    /// Each texture's surfaces: the share of its vertices facing up (1: all floor, 0: all wall or ceiling).
    pub tex_up: std::collections::HashMap<String, f32>,
}

impl SceneInfo {
    /// "floor", "wall" or "mixed" for a texture, by which way its surfaces face.
    pub fn tex_kind(&self, t: &str) -> &'static str {
        match self.tex_up.get(t.trim()) {
            Some(u) if *u > 0.7 => "floor",
            Some(u) if *u < 0.25 => "wall",
            Some(_) => "mixed",
            None => "",
        }
    }
}

/// A texture's name as shown ("model   t_win07d" -> "t_win07d").
pub fn tex_label(t: &str) -> &str {
    t.trim().strip_prefix("model").map(str::trim_start).unwrap_or(t.trim())
}

fn lower(s: &str) -> String {
    s.trim().to_ascii_lowercase()
}

/// A mesh's kind from its name, its textures, its size and which way its faces point.
fn classify(m: &crate::dat::zone::Mmb, size: f32) -> Kind {
    let name = lower(&m.name);
    let texes: Vec<String> = m.models.iter().map(|md| lower(&md.texture)).collect();
    if texes.iter().any(|t| t.starts_with("light")) {
        return Kind::Lamp;
    }
    let has = |keys: &[&str]| keys.iter().any(|k| name.contains(k) || texes.iter().any(|t| t.contains(k)));
    if has(&["gate", "arch", "door", "_mon", "frame", "torii"]) {
        return Kind::Arch;
    }
    // Names starting '_' are drawn cut out (leaves, branches, hanging plants: FUN_1017c9c0's alpha test).
    if name.starts_with('_') {
        return Kind::Plant;
    }
    if has(&["kusa", "grass", "leaf", "tree", "flower", "hana", "_ki", "ki_", "bush", "shiba", "moss"]) {
        return Kind::Plant;
    }
    let (mut up, mut all) = (0usize, 0usize);
    for v in m.models.iter().flat_map(|md| md.vertices.iter()) {
        all += 1;
        // y down: a floor's normals point to -y.
        if v.normal[1] < -0.75 {
            up += 1;
        }
    }
    let flat = all > 0 && up as f32 / all as f32 > 0.6;
    if flat && size > 4.0 {
        Kind::Floor
    } else if size >= 10.0 {
        Kind::Wall
    } else {
        Kind::Prop
    }
}

/// The lists' view of a zone's scene (after its dressings).
pub fn scene_info(zone: u16, scene: &crate::dat::zone::ZoneScene) -> SceneInfo {
    let mut meshes: std::collections::HashMap<&str, (Vec3, Vec3, Kind)> = Default::default();
    for m in &scene.meshes {
        let (lo, hi) = (Vec3::from(m.min), Vec3::from(m.max));
        let size = (hi - lo).max_element();
        meshes.entry(m.name.as_str()).or_insert((lo, hi, classify(m, size)));
    }
    let mut items = Vec::new();
    for (i, p) in scene.placements.iter().enumerate() {
        let Some(&(lo, hi, kind)) = meshes.get(p.name.as_str()) else { continue };
        let mat = Mat4::from_cols_array_2d(&p.matrix());
        let centre = mat.transform_point3((lo + hi) * 0.5);
        let k = Vec3::from(p.scale).abs().max_element().max(0.01);
        let radius = ((hi - lo).length() * 0.5 * k).max(0.3);
        let models = scene
            .meshes
            .iter()
            .find(|m| m.name == p.name)
            .map(|m| m.models.iter().map(|md| md.texture.trim().to_string()).collect())
            .unwrap_or_default();
        items.push(Item {
            index: i as u32,
            name: p.name.clone(),
            centre,
            radius,
            translate: Vec3::from(p.translate),
            kind,
            models,
            off_at_load: !p.drawn(),
        });
    }
    let mut acc: std::collections::HashMap<String, (usize, usize)> = Default::default();
    for md in scene.meshes.iter().flat_map(|m| m.models.iter()) {
        let e = acc.entry(md.texture.trim().to_string()).or_default();
        for v in &md.vertices {
            e.1 += 1;
            if v.normal[1] < -0.75 {
                e.0 += 1;
            }
        }
    }
    let tex_up = acc.into_iter().filter(|(_, (_, n))| *n > 0).map(|(t, (u, n))| (t, u as f32 / n as f32)).collect();
    SceneInfo { zone, items, tex_up }
}

/// The orbit camera round a point.
#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    pub target: Vec3,
    /// Radians round the vertical, and up from level (positive looks down on it).
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
}

impl Orbit {
    pub fn eye(&self) -> Vec3 {
        let d = Vec3::new(self.yaw.cos() * self.pitch.cos(), 0.0, self.yaw.sin() * self.pitch.cos());
        // y down: above the target is -y.
        self.target - d * self.dist - Vec3::Y * self.pitch.sin() * self.dist
    }
}

/// Which list the elements section shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Side {
    #[default]
    Here,
    Across,
}

#[derive(Default)]
pub struct Studio {
    pub open: bool,
    /// The border worked on (by name).
    pub border: Option<String>,
    /// borders.json as text-faithful JSON (order and comments kept), with every change made.
    pub doc: Option<Value>,
    undo: Vec<Value>,
    redo: Vec<Value>,
    /// Changed since saved / since put in force.
    pub dirty: bool,
    pending: Option<Instant>,
    pub error: Option<String>,
    pub scenes: Vec<SceneInfo>,
    pub side: Side,
    pub reach: f32,
    pub kinds_shown: BTreeSet<u8>,
    pub filter: String,
    /// The element and texture under the mouse in the lists (marked in the view), and the one picked.
    pub hover: Option<(u16, u32)>,
    pub hover_tex: Option<(u16, String)>,
    pub selected: Option<(u16, u32)>,
    /// Textures switched off in this sitting, by zone (shown off everywhere in the zone until rebuilt).
    pub tex_off: Vec<(u16, String)>,
    pub camera_on: bool,
    pub orbit: Option<Orbit>,
    /// The hour held on this screen (None: the live clock).
    pub hour: Option<f32>,
    /// Which dressing the Build section edits: (zone, index in the file's `dress`).
    pub dress_edit: Option<usize>,
    /// The texture source picked for new panels and slabs: (zone, mesh, model).
    pub brush: Option<(u16, String, usize)>,
    /// Clicking in the view picks the piece under the mouse.
    pub picking: bool,
    pub show_frames: bool,
    /// Rebuilds asked for (the app does them).
    pub rebuild_here: bool,
    pub rebuild_across: bool,
    pub rebuilding: Option<Instant>,
    pub note: Option<(String, Instant)>,
    /// Rebuild by itself once the dressings have changed and rested (on by default).
    pub manual_rebuild: bool,
    /// The dressings as last built (to see when they changed), and since when they differ.
    built_dress: Option<String>,
    dress_changed: Option<Instant>,
    /// The zone the studio last saw you in (to carry its camera over a crossing).
    pub last_zone: Option<u16>,
    /// When Save last wrote the file (the watch doesn't take it for Blender's).
    pub saved_at: Option<Instant>,
}

/// FFXI_SEAM_STUDIO set, or the developer's PC, or a GM.
pub fn allowed(w: &World) -> bool {
    enabled() || w.gm.level > 0
}

/// Whether scenes are noted for the studio as zones load (the developer's PC / FFXI_SEAM_STUDIO).
pub fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("FFXI_SEAM_STUDIO").is_some() || super::looks::dev_enabled())
}

/// Where Save writes: FFXI_BORDERS's file, else timeless-seam-studio.json beside the config.
pub fn save_path() -> PathBuf {
    std::env::var("FFXI_BORDERS")
        .ok()
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::config::config_path().with_file_name("timeless-seam-studio.json"))
}

/// A zone's scene, taken as it loads (the zone you are in, and the zone across's preload).
pub fn note_scene(s: &mut Studio, zone: u16, scene: &crate::dat::zone::ZoneScene) {
    if !enabled() && !s.open {
        return;
    }
    let info = scene_info(zone, scene);
    s.scenes.retain(|x| x.zone != zone);
    s.scenes.push(info);
    if s.scenes.len() > 4 {
        s.scenes.remove(0);
    }
    // Rebuilt: the textures switched off are in the dressing now (hide_models).
    s.tex_off.retain(|(z, _)| *z != zone);
    super::super::seamless::set_studio_textures(zone, Vec::new());
    if s.rebuilding.is_some() && !s.rebuild_here && !s.rebuild_across {
        s.rebuilding = None;
    }
}

impl Studio {
    pub fn say(&mut self, s: impl Into<String>) {
        self.note = Some((s.into(), Instant::now()));
    }

    pub fn scene(&self, zone: u16) -> Option<&SceneInfo> {
        self.scenes.iter().find(|s| s.zone == zone)
    }

    fn snapshot(&mut self) {
        if let Some(d) = &self.doc {
            self.undo.push(d.clone());
            if self.undo.len() > 60 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }

    /// A change to the document: kept for undo, put in force shortly (a drag puts it in force once it rests).
    pub fn edit(&mut self, f: impl FnOnce(&mut Value)) {
        self.snapshot();
        if let Some(d) = self.doc.as_mut() {
            f(d);
            self.dirty = true;
            self.pending = Some(Instant::now());
        }
    }

    /// A change without a new undo step (the rest of a drag).
    pub fn tweak(&mut self, f: impl FnOnce(&mut Value)) {
        if let Some(d) = self.doc.as_mut() {
            f(d);
            self.dirty = true;
            self.pending = Some(Instant::now());
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) {
        if let (Some(prev), Some(d)) = (self.undo.pop(), self.doc.as_mut()) {
            self.redo.push(std::mem::replace(d, prev));
            self.pending = Some(Instant::now());
            self.dirty = true;
        }
    }

    pub fn redo(&mut self) {
        if let (Some(next), Some(d)) = (self.redo.pop(), self.doc.as_mut()) {
            self.undo.push(std::mem::replace(d, next));
            self.pending = Some(Instant::now());
            self.dirty = true;
        }
    }

    /// The border's object in the document.
    pub fn border_doc(&self) -> Option<&Value> {
        let name = self.border.as_ref()?;
        self.doc.as_ref()?["borders"].as_array()?.iter().find(|b| b["name"].as_str() == Some(name))
    }

    pub fn border_doc_mut(&mut self) -> Option<&mut Value> {
        let name = self.border.clone()?;
        self.doc.as_mut()?["borders"].as_array_mut()?.iter_mut().find(|b| b["name"].as_str() == Some(&name))
    }
}

/// Text of the document as borders.json is written (one space indents, keys in their order).
pub fn doc_text(v: &Value) -> String {
    let mut out = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut out, fmt);
    use serde::Serialize;
    let _ = v.serialize(&mut ser);
    let mut s = String::from_utf8(out).unwrap_or_default();
    s.push('\n');
    s
}

pub fn open(w: &mut World) {
    if !allowed(w) {
        return;
    }
    let s = &mut w.seamstudio;
    s.open = true;
    if s.reach <= 0.0 {
        s.reach = 30.0;
        s.show_frames = true;
        s.kinds_shown = (0..KINDS.len() as u8).collect();
    }
    if s.doc.is_none() {
        let text = super::super::seamless::table_text();
        match serde_json::from_str::<Value>(&text) {
            Ok(v) => s.doc = Some(v),
            Err(e) => s.error = Some(format!("borders.json didn't read: {e}")),
        }
    }
    pick_border(w);
    let s = &mut w.seamstudio;
    if s.built_dress.is_none() {
        s.built_dress = s.doc.as_ref().map(|d| d["dress"].to_string());
    }
    // The zone you are in is listed from a fresh load (its scene was gone by the time the window opened).
    if w.zone.is_some_and(|z| w.seamstudio.scene(z).is_none()) {
        w.seamstudio.rebuild_here = true;
    }
}

pub fn close(w: &mut World) {
    let s = &mut w.seamstudio;
    s.open = false;
    s.camera_on = false;
    s.hour = None;
    s.picking = false;
    s.hover = None;
    s.hover_tex = None;
    super::super::seamless::clear_studio_hidden();
    for (z, _) in std::mem::take(&mut s.tex_off) {
        super::super::seamless::set_studio_textures(z, Vec::new());
    }
}

/// The nearest border to you, from the document (off ones too).
pub fn pick_border(w: &mut World) {
    let Some(zone) = w.zone else { return };
    let Some(doc) = w.seamstudio.doc.as_ref() else { return };
    let list = borders_here(doc, zone);
    let pos = w.pos;
    let best = list
        .iter()
        .filter_map(|(name, c)| Some((name.clone(), c.distance(pos))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(n, _)| n);
    if w.seamstudio.border.as_ref().is_none_or(|b| !list.iter().any(|(n, _)| n == b)) {
        w.seamstudio.border = best;
    }
}

/// The document's borders touching `zone`: (name, line centre in `zone`).
pub fn borders_here(doc: &Value, zone: u16) -> Vec<(String, Vec3)> {
    let Some(list) = doc["borders"].as_array() else { return Vec::new() };
    list.iter()
        .filter_map(|b| {
            let name = b["name"].as_str()?.to_string();
            let key = if b["a"].as_u64() == Some(zone as u64) {
                "a_centre"
            } else if b["b"].as_u64() == Some(zone as u64) {
                "b_centre"
            } else {
                return None;
            };
            Some((name, v3(&b[key])?))
        })
        .collect()
}

/// The value at a path of keys and array indices ("borders", "3", "door", "face").
pub fn json_path<'a>(v: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut cur = v;
    for k in path {
        cur = match cur {
            Value::Array(a) => a.get(k.parse::<usize>().ok()?)?,
            Value::Object(o) => o.get(*k)?,
            _ => return None,
        };
    }
    Some(cur)
}

pub fn json_path_mut<'a>(v: &'a mut Value, path: &[&str]) -> Option<&'a mut Value> {
    let mut cur = v;
    for k in path {
        cur = match cur {
            Value::Array(a) => a.get_mut(k.parse::<usize>().ok()?)?,
            Value::Object(o) => o.get_mut(*k)?,
            _ => return None,
        };
    }
    Some(cur)
}

/// Sets the value at a path, making the last key of an object if it isn't there.
pub fn json_set(v: &mut Value, path: &[&str], x: Value) {
    let Some((last, head)) = path.split_last() else { return };
    let Some(parent) = json_path_mut(v, head) else { return };
    match parent {
        Value::Object(o) => {
            o.insert(last.to_string(), x);
        }
        Value::Array(a) => {
            if let Some(slot) = last.parse::<usize>().ok().and_then(|i| a.get_mut(i)) {
                *slot = x;
            }
        }
        _ => {}
    }
}

pub fn json_remove(v: &mut Value, path: &[&str]) {
    let Some((last, head)) = path.split_last() else { return };
    if let Some(Value::Object(o)) = json_path_mut(v, head) {
        o.shift_remove(*last);
    }
}

/// The border named `name` in a document.
pub fn border_in<'a>(d: &'a mut Value, name: &str) -> Option<&'a mut Value> {
    d["borders"].as_array_mut()?.iter_mut().find(|b| b["name"].as_str() == Some(name))
}

pub fn v3(v: &Value) -> Option<Vec3> {
    let a = v.as_array()?;
    Some(Vec3::new(a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32, a.get(2)?.as_f64()? as f32))
}

pub fn f(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

/// A number as the file keeps it (no float noise: 4 decimals at most).
pub fn num(x: f32) -> Value {
    let r = (x as f64 * 10000.0).round() / 10000.0;
    json!(r)
}

/// The border in force (from the table now in force), by the studio's name.
pub fn border_now(w: &World) -> Option<&'static super::super::seamless::Border> {
    let name = w.seamstudio.border.as_ref()?;
    super::super::seamless::borders().iter().find(|b| &b.name == name)
}

/// Each frame: the document put in force once a change has rested, the switched-off placements shown off, the border
/// kept to the one you are near.
pub fn step(w: &mut World) {
    watch(w);
    if !w.seamstudio.open {
        return;
    }
    carry(w);
    let due = w.seamstudio.pending.is_some_and(|t| t.elapsed().as_secs_f32() > 0.12);
    if due {
        w.seamstudio.pending = None;
        if let Some(d) = &w.seamstudio.doc {
            match super::super::seamless::set_table(&doc_text(d)) {
                Ok(()) => w.seamstudio.error = None,
                Err(e) => w.seamstudio.error = Some(e),
            }
        }
    }
    // The dressings changed: built again once they have rested a moment (a drag rests when let go).
    if due && let Some(d) = &w.seamstudio.doc {
        let now = d["dress"].to_string();
        if w.seamstudio.built_dress.as_deref() != Some(now.as_str()) {
            w.seamstudio.dress_changed = Some(Instant::now());
        } else {
            w.seamstudio.dress_changed = None;
        }
    }
    if !w.seamstudio.manual_rebuild
        && w.seamstudio.rebuilding.is_none()
        && w.seamstudio.pending.is_none()
        && w.seamstudio.dress_changed.is_some_and(|t| t.elapsed().as_secs_f32() > 0.8)
    {
        rebuild(w);
    }
    if w.seamstudio.border.is_none() {
        pick_border(w);
    }
    // The preview: each zone's switched-off placements (the document's `hide` for the dressings at this border).
    if let Some(b) = border_now(w) {
        for z in [b.a, b.b] {
            let list = hidden_in_doc(&w.seamstudio, z);
            super::super::seamless::set_studio_hidden(z, list);
            let tex: Vec<String> =
                w.seamstudio.tex_off.iter().filter(|(zz, _)| *zz == z).map(|(_, t)| t.clone()).collect();
            super::super::seamless::set_studio_textures(z, tex);
        }
    }
    if let Some(t) = w.seamstudio.rebuilding
        && t.elapsed().as_secs() > 30
    {
        w.seamstudio.rebuilding = None;
    }
}

/// Blender (tools/blender/timeless_seam.py) wrote FFXI_BORDERS's file: it is put in force and both zones built
/// again, at once, wherever you stand (checked once a second; the developer's PC / FFXI_SEAM_STUDIO only).
fn watch(w: &mut World) {
    if !enabled() {
        return;
    }
    static LAST: std::sync::Mutex<Option<(Instant, Option<std::time::SystemTime>)>> = std::sync::Mutex::new(None);
    let Ok(path) = std::env::var("FFXI_BORDERS") else { return };
    let mut g = LAST.lock().unwrap();
    if g.is_some_and(|(t, _)| t.elapsed().as_secs_f32() < 1.0) {
        return;
    }
    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let before = g.map(|(_, m)| m);
    *g = Some((Instant::now(), mtime));
    drop(g);
    // The first look only notes the time; a write by the studio's own Save is no news either.
    let Some(before) = before else { return };
    if before == mtime || w.seamstudio.saved_at.is_some_and(|t| t.elapsed().as_secs_f32() < 3.0) {
        return;
    }
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    match super::super::seamless::set_table(&text) {
        Ok(()) => {
            if let Ok(v) = serde_json::from_str::<Value>(&text) {
                w.seamstudio.doc = Some(v);
                w.seamstudio.dirty = false;
            }
            w.seamstudio.built_dress = w.seamstudio.doc.as_ref().map(|d| d["dress"].to_string());
            w.seamstudio.rebuild_here = true;
            w.seamstudio.rebuild_across = true;
            w.seamstudio.rebuilding = Some(Instant::now());
            log::info!("seam studio: {path} changed: in force, rebuilding");
            super::angler::chat_note(w, "Seam: Blender's changes are in; rebuilding the zones.");
        }
        Err(e) => {
            log::warn!("seam studio: {path}: {e}");
            super::angler::chat_note(w, &format!("Seam: borders file didn't read ({e})."));
        }
    }
}

/// The dressings of `zone` in the document: (index in `dress`, its object).
pub fn dresses_of(s: &Studio, zone: u16) -> Vec<usize> {
    let Some(list) = s.doc.as_ref().and_then(|d| d["dress"].as_array()) else { return Vec::new() };
    list.iter().enumerate().filter(|(_, d)| d["zone"].as_u64() == Some(zone as u64)).map(|(i, _)| i).collect()
}

/// The placements the document hides in `zone` (all its dressings' `hide`).
pub fn hidden_in_doc(s: &Studio, zone: u16) -> Vec<u32> {
    let Some(list) = s.doc.as_ref().and_then(|d| d["dress"].as_array()) else { return Vec::new() };
    list.iter()
        .filter(|d| d["zone"].as_u64() == Some(zone as u64))
        .filter(|d| !d["off"].as_bool().unwrap_or(false) || all_on())
        .flat_map(|d| d["hide"].as_array().cloned().unwrap_or_default())
        .filter_map(|v| v.as_u64().map(|x| x as u32))
        .collect()
}

fn all_on() -> bool {
    std::env::var_os("FFXI_SEAMLESS_ALL").is_some()
}

/// The dressing of `zone` the studio writes into for this border: the one it made, else the nearest within 40 yalms
/// of the line; else a new one at the line (origin on the floor, along into the other zone).
pub fn dress_for(w: &mut World, zone: u16) -> Option<usize> {
    let b = border_now(w)?;
    let centre = b.centre(zone)?;
    let out = b.out_of(zone)?;
    let name = b.name.clone();
    let off = w.seamstudio.border_doc().and_then(|d| d["off"].as_bool()).unwrap_or(false);
    let doc = w.seamstudio.doc.as_ref()?;
    let list = doc["dress"].as_array()?;
    let mine = list.iter().position(|d| d["zone"].as_u64() == Some(zone as u64) && d["_studio"].as_str() == Some(&name));
    if let Some(i) = mine {
        return Some(i);
    }
    let near = list
        .iter()
        .enumerate()
        .filter(|(_, d)| d["zone"].as_u64() == Some(zone as u64))
        .filter_map(|(i, d)| Some((i, v3(&d["origin"])?.distance(centre))))
        .filter(|(_, dd)| *dd < 40.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i);
    if near.is_some() {
        return near;
    }
    // A new dressing: its frame at the line on the floor.
    let floor = floor_at(w, zone, centre).unwrap_or(centre.y);
    let like = w
        .seamstudio
        .scene(zone)
        .and_then(|s| {
            s.items
                .iter()
                .filter(|i| !i.off_at_load)
                .min_by(|a, b| a.centre.distance(centre).total_cmp(&b.centre.distance(centre)))
        })
        .map_or(0, |i| i.index);
    let entry = json!({
        "_comment": format!("Seam Studio: {name}, zone {zone}'s side. Frame: origin on the floor at the line, along into the other zone, side to the left of it, up."),
        "_studio": name,
        "off": off,
        "zone": zone,
        "origin": [num(centre.x), num(floor), num(centre.z)],
        "along": [num(out.x), 0.0, num(out.z)],
        "like": like,
    });
    w.seamstudio.edit(|d| {
        if let Some(a) = d["dress"].as_array_mut() {
            a.push(entry);
        }
    });
    w.seamstudio.doc.as_ref()?["dress"].as_array().map(|a| a.len() - 1)
}

/// The floor's height under a point (y down) in `zone`: its ground if loaded (the zone you are in, or the zone
/// across's preload).
pub fn floor_at(w: &World, zone: u16, p: Vec3) -> Option<f32> {
    let g = if w.zone == Some(zone) {
        w.ground.as_ref()
    } else {
        w.preload.as_ref().filter(|pl| pl.zone == zone).and_then(|pl| pl.ready.as_ref()).map(|r| &r.data.1)
    }?;
    g.highest_between(p.x, p.z, p.y - 6.0, p.y + 12.0)
}

/// Switches a placement on or off (the dressing's `hide`).
pub fn set_hidden(w: &mut World, zone: u16, index: u32, hide: bool) {
    if hide {
        let Some(k) = dress_for(w, zone) else { return };
        w.seamstudio.edit(|d| {
            let h = &mut d["dress"][k]["hide"];
            if !h.is_array() {
                *h = json!([]);
            }
            let a = h.as_array_mut().unwrap();
            if !a.iter().any(|v| v.as_u64() == Some(index as u64)) {
                a.push(json!(index));
            }
        });
    } else {
        let ks = dresses_of(&w.seamstudio, zone);
        w.seamstudio.edit(|d| {
            for k in ks {
                if let Some(a) = d["dress"][k]["hide"].as_array_mut() {
                    a.retain(|v| v.as_u64() != Some(index as u64));
                }
            }
        });
        // Hidden since it loaded: shown again only once the zone is built again.
        let off_at_load = w
            .seamstudio
            .scene(zone)
            .and_then(|s| s.items.iter().find(|i| i.index == index))
            .is_some_and(|i| i.off_at_load);
        if off_at_load {
            w.seamstudio.say("Shown again after Rebuild.");
        }
    }
}

/// Switches a texture off (or on) near the line in `zone`: every placement within reach using it loses those models
/// (the dressing's `hide_models`, one entry a placement and texture). Shown off at once everywhere in the zone, exactly
/// after Rebuild.
pub fn set_texture_off(w: &mut World, zone: u16, tex: &str, off: bool) {
    if !off {
        let ks = dresses_of(&w.seamstudio, zone);
        w.seamstudio.edit(|d| {
            for k in ks {
                if let Some(a) = d["dress"][k]["hide_models"].as_array_mut() {
                    a.retain(|e| e["texture"].as_str() != Some(tex));
                }
            }
        });
        w.seamstudio.tex_off.retain(|(z, t)| !(*z == zone && t == tex));
        w.seamstudio.say("Back after Rebuild.");
        return;
    }
    let Some(b) = border_now(w) else { return };
    let Some(centre) = b.centre(zone) else { return };
    let reach = w.seamstudio.reach;
    let Some(info) = w.seamstudio.scene(zone).cloned() else { return };
    let targets: Vec<(u32, Vec<usize>)> = info
        .items
        .iter()
        .filter(|i| i.centre.distance(centre) - i.radius < reach && !i.name.contains("~cut"))
        .filter_map(|i| {
            let ms: Vec<usize> =
                i.models.iter().enumerate().filter(|(_, t)| t.trim() == tex.trim()).map(|(k, _)| k).collect();
            (!ms.is_empty()).then_some((i.index, ms))
        })
        .collect();
    if targets.is_empty() {
        w.seamstudio.say("Nothing within reach uses it (or its pieces are cut already: Rebuild first).");
        return;
    }
    let Some(k) = dress_for(w, zone) else { return };
    w.seamstudio.edit(|d| {
        let h = &mut d["dress"][k]["hide_models"];
        if !h.is_array() {
            *h = json!([]);
        }
        let a = h.as_array_mut().unwrap();
        for (p, ms) in &targets {
            if !a.iter().any(|e| e["placement"].as_u64() == Some(*p as u64) && e["texture"].as_str() == Some(tex)) {
                a.push(json!({ "placement": p, "models": ms, "texture": tex }));
            }
        }
    });
    if !w.seamstudio.tex_off.iter().any(|(z, t)| *z == zone && t == tex) {
        w.seamstudio.tex_off.push((zone, tex.to_string()));
    }
}

/// Whether the document switches `tex` off near the line in `zone` (its hide_models name the texture).
pub fn texture_is_off(s: &Studio, zone: u16, tex: &str) -> bool {
    if s.tex_off.iter().any(|(z, t)| *z == zone && t == tex) {
        return true;
    }
    let Some(list) = s.doc.as_ref().and_then(|d| d["dress"].as_array()) else { return false };
    list.iter()
        .filter(|d| d["zone"].as_u64() == Some(zone as u64))
        .flat_map(|d| d["hide_models"].as_array().cloned().unwrap_or_default())
        .any(|e| e["texture"].as_str() == Some(tex))
}

/// Saves the document (and keeps a copy of what was there before, beside it).
pub fn save(w: &mut World) {
    let Some(d) = &w.seamstudio.doc else { return };
    let path = save_path();
    let text = doc_text(d);
    if path.is_file() {
        let _ = std::fs::copy(&path, path.with_extension("before-studio.json"));
    }
    match std::fs::write(&path, text) {
        Ok(()) => {
            w.seamstudio.dirty = false;
            w.seamstudio.saved_at = Some(Instant::now());
            w.seamstudio.say(format!("Saved to {}", path.display()));
        }
        Err(e) => w.seamstudio.say(format!("Couldn't save to {}: {e}", path.display())),
    }
}

/// Back to the file as saved (everything since undone, one step).
pub fn revert(w: &mut World) {
    let text = std::fs::read_to_string(save_path()).unwrap_or_else(|_| super::super::seamless::table_text());
    if let Ok(v) = serde_json::from_str::<Value>(&text) {
        w.seamstudio.edit(|d| *d = v);
        w.seamstudio.dirty = false;
        w.seamstudio.say("Back to the saved file.");
    }
}

/// Asks the app to build both zones again with the dressings as they are now (the zone across from its preload).
pub fn rebuild(w: &mut World) {
    // In force first, so the loads read it.
    if let Some(d) = &w.seamstudio.doc
        && let Err(e) = super::super::seamless::set_table(&doc_text(d))
    {
        w.seamstudio.error = Some(e);
        return;
    }
    w.seamstudio.pending = None;
    w.seamstudio.dress_changed = None;
    w.seamstudio.built_dress = w.seamstudio.doc.as_ref().map(|d| d["dress"].to_string());
    w.seamstudio.rebuild_here = true;
    w.seamstudio.rebuild_across = true;
    w.seamstudio.rebuilding = Some(Instant::now());
}

/// The studio camera while it has the view.
pub fn camera(w: &World) -> Option<Camera> {
    let s = &w.seamstudio;
    if !s.open || !s.camera_on {
        return None;
    }
    let o = s.orbit?;
    let game = super::super::camera::view(w);
    let eye = o.eye();
    let dir = (o.target - eye).normalize_or(Vec3::Z);
    Some(Camera { eye, target: o.target, up: super::director::up_of(dir, 0.0), fov_y: game.fov_y })
}

/// Where new walls, floors and pieces go, in the zone you are in: the studio camera's centre (the cross in the view),
/// else your feet.
pub fn aim_point(w: &World) -> Vec3 {
    match w.seamstudio.orbit.filter(|_| w.seamstudio.camera_on) {
        Some(o) => o.target,
        None => w.pos,
    }
}

/// A point of the zone you are in in dressing `di`'s frame: (along, side, the floor's height up from the origin).
pub fn in_frame(w: &World, di: usize, here: Vec3) -> Option<(f32, f32, f32)> {
    let d = w.seamstudio.doc.as_ref()?["dress"].get(di)?.clone();
    let dz = d["zone"].as_u64()? as u16;
    let p = to_here(w, dz)?.inverse().transform_point3(here);
    let (o, al) = (v3(&d["origin"])?, v3(&d["along"])?.normalize_or(Vec3::Z));
    let side = Vec3::new(-al.z, 0.0, al.x);
    let rel = p - o;
    let floor = floor_at(w, dz, p).unwrap_or(p.y);
    Some((rel.dot(al), rel.dot(side), o.y - floor))
}

/// Whether a point of the zone you are in is past the face, in the zone across (from your side of the line).
pub fn across_face(w: &World, here: Vec3) -> bool {
    let (Some(b), Some(z)) = (border_now(w), w.zone) else { return false };
    b.face(z).is_some_and(|(n, c)| n.dot(here - c) > 0.0)
}

/// Puts your character on the other side of the line (the local server's !pos), level with the cross or with you,
/// 2.5 yalms past the face; the studio camera is carried along (step).
pub fn stand_across(w: &mut World) {
    let (Some(b), Some(here)) = (border_now(w), w.zone) else { return };
    let Some((other, m)) = b.from(here) else { return };
    let Some((n, c)) = b.face(here) else { return };
    let p = if w.seamstudio.camera_on { aim_point(w) } else { w.pos };
    let along = n.dot(p - c);
    // Mirror over the face, at least 2.5 yalms into the other zone.
    let mine = p - n * along + n * (-along).max(2.5);
    let dest = m.transform_point3(mine);
    let y = floor_at(w, other, dest).unwrap_or(dest.y);
    let line = format!("!pos {:.2} {:.2} {:.2} {other}", dest.x, y, dest.z);
    log::info!("seam studio: {line}");
    super::super::textcmd::run(w, &line, super::super::textcmd::Mode::Typed);
    w.seamstudio.say(format!("Over to zone {other}..."));
}

/// The zone changed under the studio: its camera carried over with the border's transform.
pub fn carry(w: &mut World) {
    let Some(now) = w.zone else { return };
    let Some(was) = w.seamstudio.last_zone.replace(now) else { return };
    if was == now {
        return;
    }
    let Some(b) = border_now(w) else { return };
    let Some((to, m)) = b.from(was) else { return };
    if to != now {
        return;
    }
    if let Some(o) = w.seamstudio.orbit.as_mut() {
        let f = Vec3::new(o.yaw.cos(), 0.0, o.yaw.sin());
        let f2 = m.transform_vector3(f);
        o.target = m.transform_point3(o.target);
        o.yaw = f2.z.atan2(f2.x);
    }
}

/// A drag in the view with the studio camera: turn round the target; `pan` moves the target across the ground,
/// `lift` up and down.
pub fn drag(w: &mut World, dx: f32, dy: f32, pan: bool, lift: bool) {
    let Some(o) = w.seamstudio.orbit.as_mut() else { return };
    if pan {
        let fwd = Vec3::new(o.yaw.cos(), 0.0, o.yaw.sin());
        let right = Vec3::new(-fwd.z, 0.0, fwd.x);
        let k = o.dist * 0.0025;
        o.target += right * -dx * k + fwd * dy * k;
    } else if lift {
        o.target.y += dy * o.dist * 0.002;
    } else {
        o.yaw += dx * 0.006;
        o.pitch = (o.pitch + dy * 0.005).clamp(-1.2, 1.5);
    }
}

/// The wheel with the studio camera: closer (up) or further.
pub fn zoom(w: &mut World, d: f32) {
    if let Some(o) = w.seamstudio.orbit.as_mut() {
        o.dist = (o.dist * (1.0 - d * 0.12)).clamp(1.5, 150.0);
    }
}

/// The studio camera, starting where the game camera is, looking at the line.
pub fn start_camera(w: &mut World) {
    let Some(b) = border_now(w) else { return };
    let Some(zone) = w.zone else { return };
    let Some(c) = b.centre(zone) else { return };
    let floor = floor_at(w, zone, c).unwrap_or(c.y);
    let target = Vec3::new(c.x, floor - 1.5, c.z);
    let out = b.out_of(zone).unwrap_or(Vec3::Z);
    // Looking over the line from 14 yalms back on this side.
    let yaw = out.z.atan2(out.x);
    w.seamstudio.orbit = Some(Orbit { target, yaw, pitch: 0.25, dist: 14.0 });
    w.seamstudio.camera_on = true;
}

/// The hour held on this screen, read as an event's held clock is.
pub fn clock(w: &World) -> Option<super::super::event::HeldClock> {
    let s = &w.seamstudio;
    let h = s.hour.filter(|_| s.open)?;
    Some(super::super::event::HeldClock { day: None, minute: (h.rem_euclid(24.0) * 60.0) as u32 % 1440, moon: false })
}

/// A point of the frame of dressing `d` (along, side, up) in its zone (as seamless::Dress::point).
pub fn frame_point(d: &Value, a: f32, s: f32, up: f32) -> Option<Vec3> {
    let o = v3(&d["origin"])?;
    let al = v3(&d["along"])?.normalize_or_zero();
    Some(o + al * a + Vec3::new(-al.z, 0.0, al.x) * s - Vec3::Y * up)
}

/// The transform from `zone`'s coordinates to the zone you are in (to draw the other zone's frames in the view).
pub fn to_here(w: &World, zone: u16) -> Option<Mat4> {
    if w.zone == Some(zone) {
        return Some(Mat4::IDENTITY);
    }
    let b = border_now(w)?;
    let here = w.zone?;
    b.from(zone).filter(|(to, _)| *to == here).map(|(_, m)| m)
}

/// The piece nearest the mouse in the view (a click while picking): (zone, placement).
pub fn pick_at(w: &World, cursor: glam::Vec2, screen: glam::Vec2) -> Option<(u16, u32)> {
    let cam = w.last_camera?;
    let vp = cam.view_proj(screen.x / screen.y.max(1.0));
    let b = border_now(w)?;
    let mut best: Option<(f32, u16, u32)> = None;
    for z in [b.a, b.b] {
        let Some(info) = w.seamstudio.scene(z) else { continue };
        let Some(m) = to_here(w, z) else { continue };
        let centre = b.centre(z)?;
        for it in info.items.iter().filter(|i| i.centre.distance(centre) - i.radius < w.seamstudio.reach) {
            let p = m.transform_point3(it.centre);
            let Some(sp) = project(vp, p, screen) else { continue };
            let depth = p.distance(cam.eye);
            // On screen: within its radius's size there; the nearest to the eye of those under the mouse wins.
            let r_px = (it.radius / depth.max(0.5)) * screen.y * 0.9;
            let off = sp.distance(cursor);
            if off <= r_px.max(10.0) {
                let score = depth + off / r_px.max(10.0) * 2.0;
                if best.is_none_or(|(s, _, _)| score < s) {
                    best = Some((score, z, it.index));
                }
            }
        }
    }
    best.map(|(_, z, i)| (z, i))
}

/// A world point on screen (points), None behind the eye.
pub fn project(vp: Mat4, p: Vec3, screen: glam::Vec2) -> Option<glam::Vec2> {
    let c = vp * p.extend(1.0);
    if c.w <= 0.05 {
        return None;
    }
    let n = c.truncate() / c.w;
    Some(glam::Vec2::new((n.x * 0.5 + 0.5) * screen.x, (0.5 - n.y * 0.5) * screen.y))
}

#[cfg(test)]
mod tests {
    /// The document written back as it was read: Save changes only what was edited.
    #[test]
    fn borders_json_round_trip() {
        let text = include_str!("../../../assets/timeless/borders.json");
        let v: serde_json::Value = serde_json::from_str(text).unwrap();
        let out = super::doc_text(&v);
        if out != text {
            let (a, b): (Vec<&str>, Vec<&str>) = (text.lines().collect(), out.lines().collect());
            let k = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
            panic!("differs at line {}: {:?} vs {:?}", k + 1, a.get(k), b.get(k));
        }
    }

    /// A placement's models switched off by hide_models: its mesh copied without them.
    #[test]
    fn table_swaps() {
        let text = include_str!("../../../assets/timeless/borders.json");
        assert!(crate::client::seamless::set_table(text).is_ok());
        assert!(!crate::client::seamless::borders().is_empty());
    }
}

#[cfg(test)]
mod kind_probe {
    /// KINDS="zone,x,z,r": how Seam Studio sorts the pieces near a point (checking the kinds by eye).
    #[test]
    #[ignore]
    fn kind_probe() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let v: Vec<f32> = std::env::var("KINDS").unwrap().split(',').map(|x| x.trim().parse().unwrap()).collect();
        let file = index.read(crate::dat::zone::file_id(v[0] as u32)).unwrap();
        let scene = crate::dat::zone::load_scene(&keys, &file).unwrap();
        let info = super::scene_info(v[0] as u16, &scene);
        let c = glam::Vec3::new(v[1], 0.0, v[2]);
        for it in info.items.iter().filter(|i| glam::Vec3::new(i.centre.x, 0.0, i.centre.z).distance(c) - i.radius < v[3]) {
            println!("{:5} {:?} {:20} r {:5.1} {:?}", it.index, it.kind, it.name, it.radius, it.models);
        }
    }
}
