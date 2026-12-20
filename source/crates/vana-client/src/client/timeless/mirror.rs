//! Timeless XI: the Vanity Mirror (item 78) and everyone's custom looks.
//!
//! Owner 2026-12-09: "everyone on the server sees everyone's customization"; "Mirror in Mog House ... ornate and fun to
//! look at ... When the player interacts with the mirror, give a prompt confirming they want to change looks or
//! cancel. Reopen the character creator but remove the ability to change race."
//!
//! - **The piece**: a wall furnishing drawn from our own bundle, `assets/timeless/mirror/mirror.bin` (the aquarium's
//!   format, built by `tools/timeless/mirror/export_mirror.py`): the gilt frame and glass, the crest's star crystal
//!   (spins) and the sconces' flames (flicker). Every character gets one in their Mog House (timeless-server
//!   modules/timeless_mirror); the first time it is in the bag there, this client hangs it on a free wall slot (the
//!   game's own Mog Safe move and layout packets).
//! - **The mirror to talk to**: a client-made NPC like the Mog House door (`ID`, never sent to the server) at the glass;
//!   talking to it asks "Change your look?", Yes opens Change Look (modern/tlmirror.rs): Create Character's Likeness
//!   and Colors steps on your own character, the race kept. Confirm sends the look (and a new style / size) to the
//!   server, which keeps it and tells the zone.
//! - **Everyone's looks**: the server keeps each character's look as a code (timeless/lookcode.rs); this client asks
//!   for the looks of the players in view and draws each on its model (`ActorLook`), and asks for its own at every
//!   zone-in (a look made at Create Character on this PC is sent up once, when the server has none).
//!
//! The protocol is timeless_mirror.lua's: c2s the companions packet (0x0B5 `\x7FCM|-lk ...`), s2c SYSTEM_3 lines
//! `LK1|...` taken before the log.

use super::super::World;
use super::aquarium::{Anim, Part};
use super::looks::{self, Settings};
use crate::dat::furniture::Furn;
use crate::dat::zone::{Mmb, Model, Placement, SwayCurves, Texture, Vertex, ZoneScene};
use anyhow::{Context, Result, bail};
use glam::Vec3;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// The item id (timeless-server modules/timeless_mirror/sql).
pub const ITEM: u16 = 78;
/// Its furniture entry: a wall piece (flags bit 0), 2 x 1, 2.9 tall (timeless-server's item_furnishing row).
pub const FURN: Furn = Furn { flags: 1, model: 0, size: [2, 1], height: 290 };
pub const MESH: &str = "tlmirror";
/// The client's own NPC at the glass (after the Mog House door's 0x0100_0000 / 0x900), never sent to the server.
pub const ID: u32 = 0x0100_0001;
pub const INDEX: u16 = 0x901;
pub const NAME: &str = "Vanity Mirror";
/// The glass's middle above its wall slot (the slot is 3.0 above a 1F floor, the glass's middle 2.58 since it was
/// raised clear of Bastok's wall ledge; -y up).
const GLASS_LIFT: f32 = 0.42;
/// The server's markers.
pub const KIND: u8 = 29;
pub const MARK: &str = "LK1|";
/// Letters in one `part` (the packet's text stays well under 100).
const PIECE: usize = 80;
/// How often a player in view is asked about again, and how many at once.
const ASK_AGAIN: Duration = Duration::from_secs(90);
const ASK_MAX: usize = 16;
/// Other players' looks made at once (each a worker thread), and at most this many kept drawn.
const MAKING: usize = 2;
const DRAWN_MAX: usize = 32;

static BUNDLE: &[u8] = include_bytes!("../../../assets/timeless/mirror/mirror.bin");

/// A furniture file id of our own for a group (no DAT has it; the aquarium's are 0x7A..).
pub fn file_id(group: usize) -> u32 {
    0x7B00_0000 | (group as u32 & 0xff) << 8
}

const GROUPS: [&str; 5] = ["frame", "crystal", "crystalb", "flames", "flamesb"];

// ---------------------------------------------------------------------------------------------------------- bundle

struct Bundle {
    meshes: HashMap<String, (u8, Vec<f32>, &'static [u8])>,
    pngs: HashMap<String, &'static [u8]>,
    raws: HashMap<String, &'static [u8]>,
}

fn bundle() -> Result<&'static Bundle> {
    static B: OnceLock<Result<Bundle, String>> = OnceLock::new();
    B.get_or_init(|| parse(BUNDLE).map_err(|e| format!("{e:#}")))
        .as_ref()
        .map_err(|e| anyhow::anyhow!("mirror bundle: {e}"))
}

struct Reader {
    b: &'static [u8],
    at: usize,
}

impl Reader {
    fn take(&mut self, n: usize) -> Result<&'static [u8]> {
        let s = self.b.get(self.at..self.at + n).context("bundle cut short")?;
        self.at += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into()?))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
    fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_le_bytes(self.take(4)?.try_into()?))
    }
}

fn parse(b: &'static [u8]) -> Result<Bundle> {
    let mut r = Reader { b, at: 0 };
    if r.take(4)? != b"TLAQ" {
        bail!("not a TLAQ bundle");
    }
    let version = r.u32()?;
    if version != 3 {
        bail!("version {version}");
    }
    let n = r.u32()?;
    let mut out = Bundle { meshes: HashMap::new(), pngs: HashMap::new(), raws: HashMap::new() };
    for _ in 0..n {
        let kind = r.u8()?;
        let len = r.u16()? as usize;
        let name = String::from_utf8_lossy(r.take(len)?).into_owned();
        let size = r.u32()? as usize;
        let data = r.take(size)?;
        match kind {
            0 => {
                let mut g = Reader { b: data, at: 0 };
                let kind = g.u8()?;
                let count = g.u16()? as usize;
                let p = (0..count).map(|_| g.f32()).collect::<Result<Vec<_>>>()?;
                out.meshes.insert(name, (kind, p, &data[g.at..]));
            }
            1 => {
                out.pngs.insert(name, data);
            }
            _ => {
                out.raws.insert(name, data);
            }
        }
    }
    Ok(out)
}

fn models(data: &'static [u8], out: &mut Vec<Model>, textures: &mut Vec<String>) -> Result<()> {
    let mut r = Reader { b: data, at: 0 };
    let count = r.u32()?;
    for _ in 0..count {
        let len = r.u16()? as usize;
        let texture = String::from_utf8_lossy(r.take(len)?).into_owned();
        let blending = r.u16()?;
        let _variant = r.u8()?;
        let (nv, ni) = (r.u32()? as usize, r.u32()? as usize);
        let mut vertices = Vec::with_capacity(nv);
        for _ in 0..nv {
            let pos = [r.f32()?, r.f32()?, r.f32()?];
            let normal = [r.f32()?, r.f32()?, r.f32()?];
            let color = r.u32()?;
            let uv = [r.f32()?, r.f32()?];
            vertices.push(Vertex { pos, normal, color, uv, delta: [0.0; 3] });
        }
        let mut indices = Vec::with_capacity(ni);
        for _ in 0..ni {
            indices.push(r.u16()?);
        }
        if !textures.contains(&texture) {
            textures.push(texture.clone());
        }
        out.push(Model { texture, blending, vertices, indices, strip: false });
    }
    Ok(())
}

fn decode_png(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>)> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info()?;
    let mut buf = vec![0u8; r.output_buffer_size().context("png size")?];
    let info = r.next_frame(&mut buf)?;
    buf.truncate(info.buffer_size());
    Ok((info.width, info.height, buf))
}

fn texture(name: &str) -> Result<Texture> {
    static CACHE: OnceLock<std::sync::Mutex<HashMap<String, Texture>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(t) = cache.lock().ok().and_then(|c| c.get(name).cloned()) {
        return Ok(t);
    }
    let png = bundle()?.pngs.get(name).with_context(|| format!("no texture {name}"))?;
    let (w, h, rgba) = decode_png(png)?;
    let alpha = rgba.chunks_exact(4).any(|p| p[3] < 250);
    let t = Texture::new(name.to_string(), alpha as u8, w, h, rgba);
    if let Ok(mut c) = cache.lock() {
        c.insert(name.to_string(), t.clone());
    }
    Ok(t)
}

fn scene_of(data: &'static [u8]) -> Result<ZoneScene> {
    let mut list = Vec::new();
    let mut names = Vec::new();
    models(data, &mut list, &mut names)?;
    let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
    for v in list.iter().flat_map(|m| &m.vertices) {
        for k in 0..3 {
            min[k] = min[k].min(v.pos[k]);
            max[k] = max[k].max(v.pos[k]);
        }
    }
    let textures = names.iter().map(|n| texture(n)).collect::<Result<Vec<_>>>()?;
    Ok(ZoneScene {
        regions: Vec::new(),
        collision: None,
        placements: Vec::<Placement>::new(),
        meshes: vec![Mmb { name: MESH.into(), min, max, models: list, animated: false, mesh_type: 0 }],
        textures,
        warnings: Vec::new(),
        light_keys: Vec::new(),
        paths: Default::default(),
        camera_lists: Default::default(),
        list_base: 0,
        sway: SwayCurves::default(),
        bumps: Vec::new(),
    })
}

/// The mirror's groups, each its own piece (the crystal and the flames move).
pub fn parts() -> Result<Vec<Part>> {
    let b = bundle()?;
    GROUPS
        .iter()
        .enumerate()
        .map(|(group, name)| {
            let (kind, p, data) = b.meshes.get(*name).with_context(|| format!("no group {name}"))?;
            Ok(Part { group, anim: Anim { kind: *kind, p: p.as_slice() }, scene: scene_of(data)? })
        })
        .collect()
}

/// The item icon in the item DAT layout.
pub fn icon_record() -> Option<&'static [u8]> {
    bundle().ok()?.raws.get("icon32").copied()
}

// ---------------------------------------------------------------------------------------------------------- state

/// Change Look as the window edits it.
pub struct Edit {
    pub race: u8,
    /// The server's size when it opened (Cancel puts it back on the model).
    pub size0: u8,
    /// The choices: style 0..7, A / B (only a retail face uses B), size 0..2, the colours.
    pub style: u8,
    pub ab: u8,
    pub size: u8,
    pub settings: Settings,
    pub before: Settings,
    /// 0 Style, 1 Customize.
    pub step: u8,
    cam: looks::FreeCam,
    /// Sent; waiting for the server's word.
    pub sent: Option<Instant>,
}

impl Edit {
    /// The face byte the choices make (retail B faces are odd; a custom look draws every style on its A model).
    pub fn face(&self) -> u16 {
        self.style as u16 * 2 + if self.settings.retail { self.ab as u16 & 1 } else { 0 }
    }
}

/// Another character's look.
#[derive(Default)]
pub struct Other {
    pub ver: u32,
    pub settings: Option<Settings>,
    /// Timeless XI: the look made for a character without one of its own (npclook.rs): NPCs, companions, players
    /// who never saved one. Their own look wins once it comes.
    pub auto: Option<Settings>,
    look: looks::ActorLook,
    asked: Option<Instant>,
}

impl Other {
    /// The look drawn: their own, else the made one.
    pub fn shown(&self) -> Option<&Settings> {
        self.settings.as_ref().or(self.auto.as_ref())
    }
}

#[derive(Default, PartialEq, Clone, Copy, Debug)]
enum Hang {
    /// Not tried this visit.
    #[default]
    Idle,
    /// Asked to move it from the bag to the Mog Safe.
    Moved(Option<Instant>),
    /// Asked to hang it on a wall slot.
    Placed(Option<Instant>),
    /// Hung, or given up for this visit.
    Done,
}

#[derive(Default)]
pub struct Mirror {
    /// "Change your look?" is up; whether Yes is lit.
    pub prompt: Option<bool>,
    pub edit: Option<Edit>,
    /// Other characters' looks by id.
    pub others: HashMap<u32, Other>,
    /// Ids whose model must be loaded again (their look arrived or changed).
    pub reload: Vec<u32>,
    /// Timeless XI: characters whose face has no made look (npclook.rs), logged once.
    no_auto: Vec<u32>,
    /// Our own look asked for (character name, zone) and whether the server had none.
    me: Option<(String, Option<u16>, bool)>,
    /// A look made at Create Character sent up (once per character per session).
    sent_init: Option<String>,
    next_ask: Option<Instant>,
    hang: Hang,
    hang_room: Option<(u16, u8)>,
    /// A line for the window (and its time).
    pub note: Option<(String, Instant)>,
    /// A look sent with Save Look and not yet answered: when, the look before it (put back if the server refuses).
    saving: Option<(Instant, Settings)>,
}

thread_local! {
    /// The live reflection's GPU side (render/mirror.rs), on the render thread.
    static GLASS_GPU: std::cell::RefCell<Option<crate::render::mirror::MirrorGlass>> = const { std::cell::RefCell::new(None) };
    /// This frame's reflected camera, its oblique projection and the reflection's size (for the effects' pass).
    static REFLECTED: std::cell::Cell<Option<(crate::render::Camera, glam::Mat4, [u32; 2])>> = const { std::cell::Cell::new(None) };
}

/// The prompt or Change Look holds the walk.
pub fn holds_movement(w: &World) -> bool {
    w.tl_mirror.edit.is_some() || w.tl_mirror.prompt.is_some()
}

// ---------------------------------------------------------------------------------------------------------- talk

/// Talking to the mirror: the prompt (nothing while one is open or we're busy).
pub fn talk(w: &mut World) {
    if w.tl_mirror.edit.is_none() && w.tl_mirror.prompt.is_none() {
        w.tl_mirror.prompt = Some(true);
    }
}

/// The prompt's answer.
pub fn answer(w: &mut World, yes: bool) {
    w.tl_mirror.prompt = None;
    if yes {
        open(w);
    }
}

/// The keys while the prompt or Change Look is up: the arrows pick Yes / No, Enter answers, Escape cancels.
pub fn key(w: &mut World, key: egui::Key) {
    use egui::Key;
    match (w.tl_mirror.prompt, key) {
        (Some(yes), Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown) => {
            w.tl_mirror.prompt = Some(!yes);
            w.sounds.push(crate::audio::Ui::Cursor as u32);
        }
        (Some(yes), Key::Enter) => {
            w.sounds.push(if yes { crate::audio::Ui::Select } else { crate::audio::Ui::Cancel } as u32);
            answer(w, yes);
        }
        (Some(_), Key::Escape) => {
            w.sounds.push(crate::audio::Ui::Cancel as u32);
            answer(w, false);
        }
        (None, Key::Escape) if w.tl_mirror.edit.as_ref().is_some_and(|e| e.sent.is_none()) => {
            w.sounds.push(crate::audio::Ui::Cancel as u32);
            cancel(w);
        }
        _ => {}
    }
}

/// Opens Change Look on our own character as it is now.
pub fn open(w: &mut World) {
    let Some(base) = w.look_base.get(&w.my_id).copied() else { return };
    let race = base.race;
    let face = base.face & 0xff;
    let settings = w.looks.settings.clone();
    // No custom look yet (a face's own colours): start from the face's own, on.
    let start = if settings.on || settings.retail {
        settings.clone()
    } else {
        looks::start_for(race, face).unwrap_or(Settings { on: true, ..settings.clone() })
    };
    let cam = w.looks.cam;
    let edit = Edit {
        race,
        size0: w.my_motion.graph_size,
        style: (face / 2).min(7) as u8,
        ab: (face & 1) as u8,
        size: w.my_motion.graph_size.min(2),
        settings: Settings { on: !start.retail, ..start },
        before: settings,
        step: 0,
        cam,
        sent: None,
    };
    w.tl_mirror.edit = Some(edit);
    w.tl_mirror.note = None;
    // The camera stands between us and the mirror, off to one side, looking back at us. It never goes past the
    // wall (owner 2026-12-09: straight toward the mirror from the default distance it was inside the wall, all black).
    // Owner 2026-12-10: far enough back for the whole character (it cut off Tenku's Mithra when she stood close to
    // the glass). Wanted: FULL_BODY yalms from the body's middle, which the 40 degree lens needs for a whole
    // character. When the room to the wall is short, the camera swings further along the wall and then rises a
    // little, never nearer the wall than WALL_GAP; only when even that is not enough does it come closer.
    let mut c = looks::FreeCam { on: true, dist: 1.6, height: 0.5, pitch: 0.1, ..looks::FreeCam::default() };
    if let (Some(me), Some((slot, _)), Some(top)) =
        (super::super::actor_place(w, w.my_id, my_dir(w)), hung_at(w), looks::head_top(w))
    {
        const FULL_BODY: f32 = 2.3;
        const WALL_GAP: f32 = 0.35;
        let f = Vec3::new(me.forward.x, 0.0, me.forward.z).try_normalize().unwrap_or(Vec3::Z);
        let side = Vec3::new(-f.z, 0.0, f.x);
        let inward = Vec3::new(-slot.x, 0.0, -slot.z).try_normalize().unwrap_or(Vec3::Z);
        let off_wall = (Vec3::new(me.pos.x - slot.x, 0.0, me.pos.z - slot.z)).dot(inward);
        let room = (off_wall - WALL_GAP).max(0.2);
        let to_wall = -inward;
        // Along the wall toward the room's middle (the room is centred on the origin), away from a side wall.
        let mut across = Vec3::new(-to_wall.z, 0.0, to_wall.x);
        let flat_me = Vec3::new(me.pos.x, 0.0, me.pos.z);
        if (flat_me + across).length() > (flat_me - across).length() {
            across = -across;
        }
        let want = FULL_BODY * (top / 1.5).clamp(0.6, 1.4);
        // The first angle (40..78 degrees off straight-on) and pitch whose distance toward the wall fits the room.
        let mut pick = (78f32.to_radians(), 0.4f32, 0.0f32);
        'search: for pitch in [0.1f32, 0.25, 0.4] {
            for deg in (40..=78).step_by(2) {
                let a = (deg as f32).to_radians();
                let reach = room / (pitch.cos() * a.cos());
                if reach >= want {
                    pick = (a, pitch, want);
                    break 'search;
                }
            }
        }
        let (a, pitch, mut dist) = pick;
        if dist == 0.0 {
            dist = (room / (pitch.cos() * a.cos())).min(want);
        }
        let d = to_wall * a.cos() + across * a.sin();
        c.yaw = d.dot(side).atan2(d.dot(f));
        c.pitch = pitch;
        c.dist = dist / looks::dist_scale(top);
    }
    w.looks.cam = c;
    show(w);
}

fn my_dir(w: &World) -> u8 {
    w.net.me.lock().map(|m| m.dir).unwrap_or(0)
}

/// The window's choices on our model now: the style's model, the size, the colours.
pub fn show(w: &mut World) {
    let Some(e) = &w.tl_mirror.edit else { return };
    let (race, face, settings) = (e.race, e.face(), e.settings.clone());
    // A retail face shows the install's own file (the bit keeps the look from drawing on it).
    let face = if settings.retail { face | crate::dat::character::RETAIL_FACE } else { face };
    let want = Some((race, face));
    if w.looks.preview != want {
        // A new style keeps the colours chosen (set_preview would start from the style's own).
        w.looks.preview = want;
        w.looks.try_on_ver = w.looks.try_on_ver.wrapping_add(1);
    }
    if w.looks.settings != settings {
        let before = w.looks.settings.clone();
        w.looks.settings = settings;
        if before.retail != w.looks.settings.retail || before.on != w.looks.settings.on {
            w.looks.try_on_ver = w.looks.try_on_ver.wrapping_add(1);
        }
    }
}

/// Cancel: our look as it was.
pub fn cancel(w: &mut World) {
    let Some(e) = w.tl_mirror.edit.take() else { return };
    w.looks.settings = e.before;
    w.looks.preview = None;
    w.looks.try_on_ver = w.looks.try_on_ver.wrapping_add(1);
    w.looks.cam = e.cam;
    w.my_motion.graph_size = e.size0;
}

/// Save Look: the look (and a new style / size) to the server, and Change Look closes at once (owner 2026-12-09: "After
/// hitting Save Look, revert the camera back to normal and cancel the interaction on the mirror"). The look shows on
/// our model straight away; the server's word comes in the chat (a refusal puts the old look back).
pub fn confirm(w: &mut World) {
    let Some(e) = w.tl_mirror.edit.take() else { return };
    let (face, size) = (e.face(), e.size);
    let code = super::lookcode::encode(&e.settings);
    send_code(w, &format!("set {face} {size}"), &code);
    w.tl_mirror.saving = Some((Instant::now(), e.before.clone()));
    w.looks.settings = e.settings.clone();
    w.looks.preview = None;
    w.looks.try_on_ver = w.looks.try_on_ver.wrapping_add(1);
    w.looks.cam = e.cam;
    w.my_motion.graph_size = e.size0;
    w.tl_mirror.prompt = None;
    w.tl_mirror.note = None;
    if w.target == Some(ID) {
        w.target = None;
    }
}

/// The server's word on Save Look: kept (on this PC too), or refused (the old look back).
fn answered(w: &mut World, word: &str) {
    let Some((_, before)) = w.tl_mirror.saving.take() else { return };
    let text = match word {
        "saved" => "Your new look is saved. Everyone sees it now.",
        "reload" => "Your new look is saved. The room is reloading to show it to everyone.",
        "notmog" => "Change your look at the mirror in your own Mog House. Nothing was changed.",
        "busy" => "One moment, then try the mirror again. Nothing was changed.",
        "timeout" => "The server didn't answer, so your look wasn't saved. Try the mirror again.",
        _ => "That look couldn't be saved. Nothing was changed.",
    };
    if matches!(word, "saved" | "reload") {
        if !w.name.is_empty() {
            looks::save_for(&w.name, &w.looks.settings);
        }
    } else {
        w.looks.settings = before;
        w.looks.try_on_ver = w.looks.try_on_ver.wrapping_add(1);
    }
    super::angler::chat_note(w, text);
}

// ---------------------------------------------------------------------------------------------------------- protocol

fn packet(w: &World, words: &str) {
    let mut body = vec![0, 0, 0x7f];
    body.extend_from_slice(b"CM|-lk ");
    body.extend(words.bytes().filter(|b| (0x20..0x7f).contains(b)).take(110));
    body.push(0);
    let _ = w.net.commands.send(super::super::net::NetCommand::Packet { id: 0x0b5, body });
}

/// A look in pieces, then `verb` with the count of pieces (`init 2`, `set 4 1 2`).
fn send_code(w: &World, verb: &str, code: &str) {
    let parts = super::lookcode::pieces(code, PIECE);
    for (k, p) in parts.iter().enumerate() {
        packet(w, &format!("part {k} {p}"));
    }
    packet(w, &format!("{verb} {}", parts.len()));
}

/// A line from the server (`LK1|...`).
pub fn line(w: &mut World, text: &str) {
    let mut f = text.split('|');
    let (_, kind) = (f.next(), f.next());
    match kind {
        Some("L") => {
            let (Some(id), Some(ver)) = (f.next().and_then(|x| x.parse::<u32>().ok()), f.next().and_then(|x| x.parse::<u32>().ok()))
            else {
                return;
            };
            let code = f.next().unwrap_or("-");
            let settings = if code == "-" { None } else { super::lookcode::decode(code) };
            if id == w.my_id {
                own(w, ver, settings);
                return;
            }
            let o = w.tl_mirror.others.entry(id).or_default();
            o.asked = Some(Instant::now());
            if o.ver != ver || o.settings != settings {
                let before = o.shown().cloned();
                o.ver = ver;
                o.settings = settings;
                if o.shown() != before.as_ref() {
                    o.look.forget();
                    w.tl_mirror.reload.push(id);
                }
            }
        }
        Some("M") => {
            let word = f.next().unwrap_or("");
            answered(w, word);
        }
        _ => {}
    }
}

/// Our own look from the server: it wins over this PC's file. None there yet: the look made here goes up once.
fn own(w: &mut World, ver: u32, settings: Option<Settings>) {
    if let Some(m) = w.tl_mirror.me.as_mut() {
        m.2 = settings.is_none();
    }
    if w.tl_mirror.edit.is_some() {
        return;
    }
    match settings {
        Some(s) => {
            let mut s = s;
            s.try_on = w.looks.settings.try_on;
            if w.looks.settings != s {
                let before = w.looks.settings.clone();
                w.looks.settings = s;
                w.looks.changed(&before);
                if before.retail != w.looks.settings.retail || before.on != w.looks.settings.on {
                    w.looks.try_on_ver = w.looks.try_on_ver.wrapping_add(1);
                }
            }
        }
        None if ver == 0 => {
            // A look this PC made for the character (Create Character) or kept from before looks were shared.
            let name = w.name.clone();
            if w.tl_mirror.sent_init.as_deref() != Some(name.as_str())
                && !name.is_empty()
                && w.looks.name == name
                && (w.looks.settings.on || w.looks.settings.retail)
            {
                w.tl_mirror.sent_init = Some(name);
                let code = super::lookcode::encode(&w.looks.settings);
                send_code(w, "init", &code);
            }
        }
        None => {}
    }
}

// ---------------------------------------------------------------------------------------------------------- per frame

/// Per frame: our own look asked for at each zone-in, the players in view asked about, the mirror hung and placed.
pub fn tick(w: &mut World) {
    if w.name.is_empty() || w.zone.is_none() {
        return;
    }
    let now = Instant::now();
    // Our own look, each zone-in (after the looks loaded this character's file).
    let here = (w.name.clone(), w.zone, false);
    if w.tl_mirror.me.as_ref().is_none_or(|m| m.0 != here.0 || m.1 != here.1) && w.looks.name == w.name {
        w.tl_mirror.me = Some(here);
        packet(w, "me");
    }
    // The players in view we haven't asked about lately.
    if w.tl_mirror.next_ask.is_none_or(|t| now >= t) {
        w.tl_mirror.next_ask = Some(now + Duration::from_millis(500));
        let mut ask: Vec<u32> = w
            .entities
            .iter()
            .filter(|(id, e)| **id != w.my_id && matches!(e.kind, super::super::net::EntityKind::Player))
            .map(|(id, _)| *id)
            .filter(|id| w.tl_mirror.others.get(id).and_then(|o| o.asked).is_none_or(|t| t.elapsed() >= ASK_AGAIN))
            .collect();
        ask.sort_unstable();
        ask.truncate(ASK_MAX);
        if !ask.is_empty() {
            for id in &ask {
                w.tl_mirror.others.entry(*id).or_default().asked = Some(now);
            }
            let ids: Vec<String> = ask.iter().map(|i| i.to_string()).collect();
            packet(w, &format!("get {}", ids.join(" ")));
        }
        // Those no longer here go (their look is asked again when they come back).
        let gone: Vec<u32> =
            w.tl_mirror.others.keys().filter(|id| !w.entities.contains_key(id)).copied().collect();
        for id in gone {
            if w.tl_mirror.others.get(&id).and_then(|o| o.asked).is_none_or(|t| t.elapsed() > Duration::from_secs(300)) {
                w.tl_mirror.others.remove(&id);
            }
        }
    }
    if let Some(e) = &w.tl_mirror.edit {
        // The size on our model while it's chosen (the server's updates would put it back).
        w.my_motion.graph_size = e.size;
    }
    if w.tl_mirror.saving.as_ref().is_some_and(|s| s.0.elapsed() > Duration::from_secs(10)) {
        answered(w, "timeout");
    }
    auto_looks(w);
    hang(w);
    place(w);
}

/// Timeless XI: a made look for every character in view on an HD face without one (npclook.rs).
fn auto_looks(w: &mut World) {
    if looks::classic_faces() {
        return;
    }
    let mut fresh = Vec::new();
    for (&id, base) in &w.look_base {
        if id == w.my_id || !w.entities.contains_key(&id) || w.tl_mirror.others.get(&id).is_some_and(|o| o.auto.is_some()) {
            continue;
        }
        let name = w.entities.get(&id).map(|e| e.name.clone()).unwrap_or_default();
        // A spawned character (companion) is seeded by its name: wait for the name.
        if id & 0xFFF >= 0x700 && name.is_empty() {
            continue;
        }
        match super::npclook::for_character(super::npclook::seed_of(id, &name), base.race, base.face) {
            Some(s) => {
                log::info!("npc look: {name} ({id:#x}) race {} face {}: hair {:?}", base.race, base.face, s.hair);
                fresh.push((id, s));
            }
            None => {
                // Once per character: a placeholder so it isn't tried every frame.
                if !w.tl_mirror.no_auto.contains(&id) {
                    log::info!("npc look: {name} ({id:#x}) race {} face {}: no look for this face", base.race, base.face);
                    w.tl_mirror.no_auto.push(id);
                }
            }
        }
    }
    for (id, s) in fresh {
        let o = w.tl_mirror.others.entry(id).or_default();
        o.auto = Some(s);
        if o.settings.is_none() {
            o.look.forget();
            w.tl_mirror.reload.push(id);
        }
    }
}

/// The mirror's wall place in this room, from the installed piece in the Mog Safes (None: not hung on this floor).
pub fn hung_at(w: &World) -> Option<(Vec3, f32)> {
    let r = w.myroom.filter(|_| w.in_scene() && w.zone != Some(280))?;
    if !super::super::myroom::has_floors(&r) {
        return None;
    }
    w.inv.slots.iter().find_map(|(&(c, s), &(id, _))| {
        if id != ITEM || !matches!(c, 1 | 9) {
            return None;
        }
        let ext = w.inv.ext.get(&(c, s))?;
        (ext[1] & 0x40 != 0 && ext[1] & 3 == r.floor)
            .then(|| super::super::furniture::place(&FURN, r.map, r.floor, ext[6] as i8, ext[7] as i8, ext[8] as i8, ext[9]))
            .flatten()
    })
}

/// The NPC at the glass while the mirror hangs here (taken away when it doesn't).
fn place(w: &mut World) {
    let at = hung_at(w);
    let have = w.entities.get(&ID).map(|e| e.pos);
    let Some((slot, _)) = at else {
        if have.is_some() {
            w.entities.remove(&ID);
            w.entity_index.remove(&INDEX);
            if w.target == Some(ID) {
                w.target = None;
            }
            w.tl_mirror.prompt = None;
        }
        return;
    };
    // At the glass's middle, a little out from the wall toward the room's middle.
    let inward = Vec3::new(-slot.x, 0.0, -slot.z).try_normalize().unwrap_or(Vec3::ZERO);
    let pos = slot + Vec3::new(0.0, GLASS_LIFT, 0.0) + inward * 0.35;
    if have == Some(pos) {
        return;
    }
    let mut e = super::super::door_like_entity(NAME, pos, INDEX);
    e.yaw = inward.x.atan2(inward.z);
    w.entity_index.insert(INDEX, ID);
    w.entities.insert(ID, e);
}

/// Our mirror, the first time it is in the bag in a furnished room: to the Mog Safe, then onto a free wall slot.
fn hang(w: &mut World) {
    let Some(r) = w.myroom.filter(|_| w.in_scene() && w.layout.is_none()) else {
        w.tl_mirror.hang = Hang::Idle;
        w.tl_mirror.hang_room = None;
        return;
    };
    if !super::super::myroom::has_floors(&r) || w.zone == Some(280) {
        return;
    }
    if w.tl_mirror.hang_room != Some((r.map, r.floor)) {
        w.tl_mirror.hang_room = Some((r.map, r.floor));
        w.tl_mirror.hang = Hang::Idle;
    }
    let timed_out = |t: Option<Instant>| t.is_some_and(|t| t.elapsed() > Duration::from_secs(6));
    let mirrors: Vec<(u8, u8)> =
        w.inv.slots.iter().filter(|(_, (id, _))| *id == ITEM).map(|(k, _)| *k).collect();
    let installed = mirrors.iter().any(|k| w.inv.ext.get(k).is_some_and(|e| matches!(k.0, 1 | 9) && e[1] & 0x40 != 0));
    match w.tl_mirror.hang {
        Hang::Done => {}
        _ if installed => w.tl_mirror.hang = Hang::Done,
        Hang::Idle => {
            if hung_before(&w.name) {
                w.tl_mirror.hang = Hang::Done;
            } else if let Some(&(_, s)) = mirrors.iter().find(|k| k.0 == 0) {
                super::super::items::send_move(w, 0, 1, s, 1);
                w.tl_mirror.hang = Hang::Moved(Some(Instant::now()));
            } else if mirrors.iter().any(|k| matches!(k.0, 1 | 9)) {
                w.tl_mirror.hang = Hang::Moved(None);
            }
        }
        Hang::Moved(t) => {
            if let Some(&(c, s)) = mirrors.iter().find(|k| matches!(k.0, 1 | 9)) {
                match free_wall(w, r.floor) {
                    Some(slot) => {
                        let rot = super::super::layout::wall_rot(r.floor, slot);
                        let b = super::super::layout::layout_body(ITEM, s, c, r.floor.min(1), slot as i8, 0, 0, rot);
                        log::info!("mirror: hanging on wall slot {slot} (floor {}): 0x0FA {b:02x?}", r.floor);
                        let net = &w.net.commands;
                        let _ = net.send(super::super::net::NetCommand::Packet { id: 0x0FA, body: b.to_vec() });
                        let _ = net.send(super::super::net::NetCommand::Packet { id: 0x0FA, body: vec![0; 12] });
                        w.tl_mirror.hang = Hang::Placed(Some(Instant::now()));
                    }
                    None => {
                        log::info!("mirror: no free wall slot on floor {}", r.floor);
                        super::angler::chat_note(
                            w,
                            "Your Vanity Mirror is in your Mog Safe: every wall spot is taken. Hang it with Layout.",
                        );
                        w.tl_mirror.hang = Hang::Done;
                    }
                }
            } else if timed_out(t) {
                w.tl_mirror.hang = Hang::Done;
            }
        }
        Hang::Placed(t) => {
            if timed_out(t) {
                w.tl_mirror.hang = Hang::Done;
            }
        }
    }
    if installed && !hung_before(&w.name) && !w.name.is_empty() {
        mark_hung(&w.name);
        if matches!(w.tl_mirror.hang, Hang::Done) && mirrors.len() == 1 {
            super::angler::chat_note(w, "Your Vanity Mirror hangs on the wall. Talk to it to change your look.");
        }
    }
}

/// A free wall slot on this floor: 1F the middle of a side wall first; 2F the eye-level row, middles first.
fn free_wall(w: &World, floor: u8) -> Option<u8> {
    let taken: Vec<u8> = w
        .inv
        .slots
        .keys()
        .filter(|k| matches!(k.0, 1 | 9))
        .filter_map(|k| w.inv.ext.get(k))
        .filter(|e| e[1] & 0x40 != 0 && e[1] & 3 == floor && e[7] == 0 && e[8] == 0)
        .map(|e| e[6])
        .collect();
    let order: &[u8] = if floor == 0 { &[3, 0, 4, 1, 2] } else { &[17, 65, 41, 89, 13, 21, 61, 69, 37, 45, 1, 33, 49, 81] };
    order.iter().copied().find(|s| !taken.contains(s))
}

fn hung_path(name: &str) -> std::path::PathBuf {
    let safe: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    crate::config::config_path().with_file_name(format!("timeless-mirror-{safe}.json"))
}

/// This character's mirror was hung once (after that, where it goes is the player's: Layout).
fn hung_before(name: &str) -> bool {
    !name.is_empty() && hung_path(name).is_file()
}

fn mark_hung(name: &str) {
    let _ = std::fs::write(hung_path(name), "{\"hung\": true}\n");
}

// ---------------------------------------------------------------------------------------------------------- drawing

/// The glass's middle out from its wall slot (art space z 0.055, the glass's face), a hair proud of it.
const GLASS_OUT: f32 = 0.062;
/// Its half width and half height (mirror_art.py GA, GB, plus the bead's lip).
const GLASS_HALF: [f32; 2] = [0.54, 1.03];
/// How far the camera may be for the reflection to be drawn.
const REFLECT_REACH: f32 = 30.0;

/// The live reflection is on (TIMELESS_MIRROR_REFLECT=0 turns it off on a slow PC).
fn reflections_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("TIMELESS_MIRROR_REFLECT").map_or(true, |v| v != "0"))
}

/// The glass of the mirror hung in this room (world space), None when none hangs here.
pub fn glass(w: &World) -> Option<crate::render::mirror::Glass> {
    let (slot, _) = hung_at(w)?;
    let normal = Vec3::new(-slot.x, 0.0, -slot.z).try_normalize()?;
    let right = normal.cross(Vec3::Y).try_normalize()?;
    Some(crate::render::mirror::Glass {
        centre: slot + Vec3::new(0.0, GLASS_LIFT, 0.0) + normal * GLASS_OUT,
        normal,
        right,
        up: Vec3::NEG_Y,
        half: GLASS_HALF,
    })
}

/// Before the frame's scene: the room and the actors drawn from the camera reflected through the glass, in a
/// submission of its own (the zone's uniforms are written for it, then for the frame), when the glass is in view.
#[allow(clippy::too_many_arguments)]
pub fn reflect(
    gpu: &crate::render::Gpu,
    w: &World,
    r: &mut crate::render::ZoneRenderer,
    cam: &crate::render::Camera,
    aspect: f32,
    actors: &[&crate::render::ActorGpu],
    format: wgpu::TextureFormat,
    size: [u32; 2],
    frame: &mut wgpu::CommandEncoder,
) {
    if !reflections_on() || looks::classic_faces() {
        return;
    }
    REFLECTED.set(None);
    let Some(g) = glass(w) else { return };
    if !g.seen(cam, aspect, REFLECT_REACH) {
        return;
    }
    let Some(rc) = g.reflected(cam) else { return };
    // What the frame recorded so far goes first: the actors' bones are made by its compute passes (the poses, cloth),
    // and the reflection must see this frame's (owner 2026-12-09: the reflected actors stood sunk in the floor and
    // the swinging lamp stood still while they read the bones before those passes ran).
    let before = std::mem::replace(
        frame,
        gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame (after the mirror)") }),
    );
    gpu.queue.submit([before.finish()]);
    REFLECTED.set(Some((rc, g.oblique_proj(&rc, aspect), size)));
    GLASS_GPU.with_borrow_mut(|slot| {
        let mg = slot.get_or_insert_with(|| crate::render::mirror::MirrorGlass::new(gpu, format));
        // At the scene's own size (owner 2026-12-09: half size looked pixelated).
        let (color, depth) = mg.target(gpu, size);
        let mut enc =
            gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("mirror reflection") });
        r.vp_override = Some(g.oblique(&rc, aspect));
        r.render(gpu, &mut enc, color, depth, &rc, aspect, actors);
        r.vp_override = None;
        gpu.queue.submit([enc.finish()]);
        mg.fresh = true;
    });
}

/// After the effects' update and before their draw: the effects (the lamps' and the hearth's flames, sparkles, glows)
/// drawn into this frame's reflection too, from the reflected camera, in a submission of their own after the frame's
/// commands so far. The update pass places the elements in view space, so it runs again with time stopped for the
/// reflected camera, then once more for the frame's camera (owner 2026-12-09: drawn with the frame's placement the
/// flames showed in the wrong place, then not at all).
#[allow(clippy::too_many_arguments)]
pub fn reflect_effects(
    gpu: &crate::render::Gpu,
    eg: &mut crate::render::effects::EffectsGpu,
    fx: &crate::fx::Effects,
    f: &crate::fx::Frame,
    frame: &mut wgpu::CommandEncoder,
    fog_color: [f32; 3],
    fog: [f32; 2],
) {
    let Some((rc, proj, size)) = REFLECTED.get() else { return };
    GLASS_GPU.with_borrow_mut(|slot| {
        let Some(mg) = slot.as_mut().filter(|m| m.fresh) else { return };
        let before = std::mem::replace(
            frame,
            gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame (after the mirror's effects)") }),
        );
        gpu.queue.submit([before.finish()]);
        let (color, depth) = mg.target(gpu, size);
        let mut enc =
            gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("mirror reflection effects") });
        // The update pass places the elements in view space: again for the reflected camera, time stopped.
        // Its occlusion test (op 0x53: a flame behind the stove's grate is hidden, its glow stays) reads the
        // reflection's own depth.
        eg.reproject(gpu, &mut enc, fx, f, rc.view(), rc.eye, Some((depth, proj)));
        eg.draw(
            gpu,
            &mut enc,
            (color, depth, size),
            None,
            fx,
            (proj, rc.view(), rc.eye),
            [crate::render::NEAR, crate::render::FAR],
            fog_color,
            fog,
        );
        gpu.queue.submit([enc.finish()]);
        // And back for the frame's own camera before its draw (its params written after the submission above).
        eg.reproject(gpu, frame, fx, f, f.view, f.eye, None);
    });
}

/// After the frame's scene: the glass with this frame's reflection on it.
#[allow(clippy::too_many_arguments)]
pub fn draw_glass(
    gpu: &crate::render::Gpu,
    w: &World,
    encoder: &mut wgpu::CommandEncoder,
    color: &wgpu::TextureView,
    depth: &wgpu::TextureView,
    cam: &crate::render::Camera,
    aspect: f32,
    size: [u32; 2],
) {
    let Some(g) = glass(w) else { return };
    GLASS_GPU.with_borrow_mut(|slot| {
        if let Some(mg) = slot.as_mut() {
            mg.draw(gpu, encoder, color, depth, cam.view_proj(aspect), size, &g, 0.94);
        }
    });
}

/// Another character's model with their look: the face their look draws on (a B face as its style's A model, the
/// retail face when they wear it).
pub fn try_on_other(m: &Mirror, id: u32, look: crate::dat::character::Look) -> crate::dat::character::Look {
    let Some(s) = m.others.get(&id).and_then(|o| o.shown()) else { return look };
    if s.retail {
        crate::dat::character::Look { face: look.face | crate::dat::character::RETAIL_FACE, ..look }
    } else if s.on && looks::supported(look.race, look.face) {
        crate::dat::character::Look { face: looks::model_face(look.race, look.face), ..look }
    } else {
        look
    }
}

fn prioritize_faces(ids: &mut [(bool, f32, u32)]) {
    // A close-up can be far from the player. Prefer actors bound to the scene.
    ids.sort_unstable_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
}

/// After the poses: apply custom looks, preferring the current scene and then nearby characters.
pub fn apply_others(gpu: &crate::render::Gpu, w: &mut World, r: &crate::render::ZoneRenderer) {
    if looks::classic_faces() || w.tl_mirror.others.is_empty() {
        return;
    }
    let me = w.entities.get(&w.my_id).map(|e| e.pos).unwrap_or_default();
    let mut ids: Vec<_> = w
        .tl_mirror
        .others
        .iter()
        .filter(|(_, o)| o.shown().is_some_and(|s| s.on && !s.retail))
        .filter_map(|(id, _)| {
            let actor = w.actors.get(id)?;
            if actor.character.is_none() || actor.gpu.is_none() || !w.look_base.contains_key(id) {
                return None;
            }
            let bound = w.event.as_ref().is_some_and(|event| event.st.bound.contains(id));
            Some((bound, w.entities.get(id)?.pos.distance_squared(me), *id))
        })
        .collect();
    prioritize_faces(&mut ids);
    ids.truncate(DRAWN_MAX);
    let mut making = 0;
    let World { tl_mirror, actors, look_base, .. } = w;
    for (_, _, id) in ids {
        let (Some(o), Some(a), Some(base)) = (tl_mirror.others.get_mut(&id), actors.get_mut(&id), look_base.get(&id))
        else {
            continue;
        };
        let Some(s) = o.shown().cloned() else { continue };
        if !o.look.shown() && making >= MAKING {
            continue;
        }
        let (Some(ch), Some(g)) = (a.character.clone(), a.gpu.as_mut()) else { continue };
        let face = looks::model_face(base.race, base.face);
        let before = o.look.shown();
        o.look.update(gpu, r, g, &ch, base.race, face, &s);
        // A missing texture can return without starting a job. Never charge that
        // against the budget each frame or the next character may never get a turn.
        if o.look.in_progress() {
            making += 1;
        }
        if !before && o.look.shown() {
            log::info!("look drawn on {id:#x} (race {} face {face}, texture {:?})", base.race, ch.face_texture);
        }
        o.look.lighten();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutscene_closeup_survives_the_nearby_limit() {
        let mut ids: Vec<_> = (0..DRAWN_MAX as u32).map(|i| (false, i as f32, i)).collect();
        ids.push((true, 900.0, 999));
        prioritize_faces(&mut ids);
        ids.truncate(DRAWN_MAX);
        assert_eq!(ids[0].2, 999);
        assert_eq!(ids[1].2, 0);
        let idle = looks::ActorLook::default();
        assert!(!idle.shown() && !idle.in_progress());
    }

    #[test]
    fn bundle_has_every_group() {
        let parts = parts().expect("the bundle parses");
        assert_eq!(parts.len(), GROUPS.len());
        assert!(!parts[0].anim.moves(), "the frame stays still");
        assert!(parts[1].anim.moves() && parts[3].anim.moves(), "the crystal and the flames move");
        let frame = &parts[0].scene.meshes[0];
        assert!(frame.models.iter().all(|m| m.vertices.len() < 65536));
        // Hung on the wall: about 2.9 tall, the glass near eye height (furniture space, -y up from the slot).
        let (lo, hi) = (frame.min[1], frame.max[1]);
        assert!((hi - lo) > 2.4 && (hi - lo) < 3.4, "height {}", hi - lo);
        assert!(icon_record().is_some_and(|r| r.len() > 1000));
    }

    #[test]
    fn edit_face() {
        let mut e = Edit {
            race: 3,
            size0: 1,
            style: 2,
            ab: 1,
            size: 1,
            settings: Settings { on: true, ..Settings::default() },
            before: Settings::default(),
            step: 0,
            cam: looks::FreeCam::default(),
            sent: None,
        };
        assert_eq!(e.face(), 4, "a custom look draws on the A model");
        e.settings.retail = true;
        assert_eq!(e.face(), 5, "a retail face keeps its B");
    }
}
