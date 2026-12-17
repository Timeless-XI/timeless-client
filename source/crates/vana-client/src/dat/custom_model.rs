//! Timeless XI: custom monster models. A model id at or above [`CUSTOM_BASE`] names one of our own models, a glTF
//! binary (`.glb`) in a `custom_models` folder, instead of a DAT. It is turned into a [`Character`] like any other:
//! its armature becomes the skeleton (bone 0 an identity root), its skinned mesh the mesh (the two strongest
//! weights per vertex, as the game's own meshes carry), its base-colour images the textures and its actions the
//! motions, renamed to the game's motion names.
//!
//! What a glTF can't carry (the attack, death and reaction schedulers, the sounds and effects they start, the size
//! table and footstep kind) is taken from a retail "base" model in the player's own install, read at run time; its
//! attach points are moved onto our bones by where they sit on the body. Attack motions are retimed so that their
//! strike lands on the base scheduler's hit ("dada").

use super::character::{Animation, Bone, Channel, Character, Corner, Group, Influence, MeshPart, Skeleton, Track};
use super::zone::Texture;
use super::DatIndex;
use anyhow::{Context, Result, bail};
use glam::{Mat3, Mat4, Quat, Vec3};
use std::path::PathBuf;

/// The first custom model id (61440). Retail ids stay far below.
pub const CUSTOM_BASE: u16 = 0xF000;

/// One custom model.
pub struct Entry {
    pub id: u16,
    /// The file in a `custom_models` folder.
    pub file: &'static str,
    /// The retail model whose schedulers, sounds, sizes and attach points it borrows.
    pub base: u16,
    /// Blender metres to model units.
    pub scale: f32,
    /// Texture name prefix (unique per model).
    pub tag: &'static str,
    /// Our actions by game motion name: (motion chunk, action, how it is timed).
    pub motions: &'static [(&'static str, &'static str, Timing)],
    /// Eyes that catch the light after dark (animal eyeshine): each eye's front and the way it looks, in Blender
    /// coordinates (metres, +Y to the tail, Z up), carried by the head bone.
    pub eyes: &'static [([f32; 3], [f32; 3])],
    /// The tip of its snout (Blender coordinates, carried by the head bone): where its breath and snorts come from
    /// (client/mod.rs `breath`).
    pub snout: Option<[f32; 3]>,
    /// A motion played once when it engages (a threat display), the second into it its base's sound scheduler
    /// fires, and that scheduler (the base's own sounds); client/mod.rs `custom_cues`.
    pub engage: Option<(&'static str, f32, &'static str)>,
    /// When it dies: the second into the death leaves come off it, and the height (yalms) they fall from, as a
    /// tree's (client/timeless/leaves.rs `drop_from`). None: no leaves.
    pub death_leaves: Option<(f32, f32)>,
    /// Its own TP moves (server modules/barkback): each plays its motion in place of the borrowed effect's.
    pub moves: &'static [Move],
    /// Its own sounds: the folder `custom_models/sounds/<voice>` (client/timeless/beast_sounds.rs). With one, the
    /// base model's own voice (its scheduler sounds from its model file) is muted.
    pub voice: Option<&'static str>,
}

/// One of a custom model's own TP moves.
#[derive(Clone, Copy, Debug)]
pub struct Move {
    /// The server's mob skill id (named here: the retail name table stops short of it).
    pub skill: u16,
    pub name: &'static str,
    /// The retail effect it borrows for its particles and sound (mob_skills mob_anim_id); how the move is known.
    pub anim: u16,
    /// Our motion for it, played whole; the effect's own caster motions are dropped meanwhile.
    pub motion: &'static str,
    pub seconds: f32,
    /// Leaves come off it this many seconds in, from this height (client/timeless/leaves.rs `drop_from`).
    pub leaves: Option<(f32, f32)>,
    /// Its sound in the model's `voice` folder, laid out to the motion (played as it starts).
    pub sound: Option<&'static str>,
    /// It brings its own particles and sound (client/timeless/mud.rs, overgrowth.rs): the borrowed effect starts
    /// none and plays no sound.
    pub own_fx: Option<OwnFx>,
    /// How he readies it (owner 2026-12-16: "when a monster readies an ability it is very visual"): on the server's
    /// "readies" (0x028 category 7) the wind-up motion plays once, then the tell loops in that pose until the move goes
    /// off (the move's own motion starts from the same pose) or is interrupted; its sound plays over the shared
    /// readying rumble (client/timeless/ready.rs).
    pub ready: Option<Ready>,
}

/// A move's readying: the wind-up motion, the tell held looping, and the tell's own sound (in the `voice` folder).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ready {
    pub into: &'static str,
    pub hold: &'static str,
    pub sound: &'static str,
}

/// The custom model entry an actor is drawn from, by its source key (client/mod.rs Actor::key: "Npc(Model(id))").
pub fn entry_of_key(key: &str) -> Option<&'static Entry> {
    let id: u16 = key.strip_prefix("Npc(Model(")?.strip_suffix("))")?.parse().ok()?;
    entry(id)
}

/// The name of one of our models' own mob skills (the 16 n text code and the battle log's mob skill names).
pub fn move_name(skill: u16) -> Option<&'static str> {
    MODELS.iter().flat_map(|e| e.moves.iter()).find(|m| m.skill == skill).map(|m| m.name)
}

#[derive(Clone, Copy, Debug)]
pub enum Timing {
    /// As authored (30 frames a second at speed 1).
    Natural,
    /// Stretched to a base scheduler's motion length, the action's strike (fraction) on that scheduler's hit.
    Strike(&'static str, f32),
    /// Played at its own speed within a base scheduler's motion length, then held on its last pose.
    Hold(&'static str),
    /// One pose at a fraction of the action (reactions, the corpse).
    Pose(f32),
}

/// Model 0xF001: the Barkback Boar (TimelessXI original), on the buffalo's schedulers.
pub const MODELS: &[Entry] = &[Entry {
    id: 0xF001,
    file: "barkback_boar.glb",
    base: 1357,
    scale: 1.8,
    tag: "bkbk",
    motions: &[
        // Calm: a 10 s idle (the ear twitches and tail flicks throughout, once round a forage, snout to the ground, and
        // a look about); engaged: his own battle stance (head low, tusks levelled, tail lashing, a paw, a snorting toss),
        // as FFXI's monsters change stance when they fight (Blender stance_idle.py, owner 2026-12-16).
        ("idl0", "Barkback_idle_long", Timing::Natural),
        ("btl0", "Barkback_battle", Timing::Natural),
        ("wlk0", "Barkback_walk", Timing::Natural),
        ("run0", "Barkback_run", Timing::Natural),
        ("at00", "Barkback_attack_gore", Timing::Strike("ati0", 0.48)),
        ("at10", "Barkback_attack_sweep", Timing::Strike("ati1", 0.40)),
        ("at20", "Barkback_attack_stomp", Timing::Strike("ati2", 0.55)),
        ("atm5", "Barkback_attack_gore", Timing::Natural),
        ("ma00", "Barkback_attack_stomp", Timing::Natural),
        ("ma10", "Barkback_attack_gore", Timing::Natural),
        ("ma20", "Barkback_attack_sweep", Timing::Natural),
        ("ded0", "Barkback_death", Timing::Hold("dead")),
        ("cor0", "Barkback_death", Timing::Pose(1.0)),
        ("dfi0", "Barkback_hit", Timing::Pose(0.15)),
        ("dbi0", "Barkback_hit", Timing::Pose(0.15)),
        ("dfm1", "Barkback_hit", Timing::Pose(0.15)),
        ("dbm1", "Barkback_hit", Timing::Pose(0.15)),
        ("gud0", "Barkback_hit", Timing::Pose(0.10)),
        // The threat display on engaging: head down, two paws at the ground, a snort (TimelessXI's own motion name).
        ("thr0", "Barkback_threat", Timing::Natural),
        // Its own TP moves (`moves` below; TimelessXI motion names: three letters and the region digit).
        ("bks0", "Barkback_bark_shed", Timing::Natural),
        ("ovg0", "Barkback_overgrowth", Timing::Natural),
        ("wal0", "Barkback_wallow", Timing::Natural),
        ("chg0", "Barkback_thornback_charge", Timing::Natural),
        ("rtf0", "Barkback_rooting_frenzy", Timing::Natural),
        // Readying them (2026-12-16, Blender move_timing.py): each move's wind-up, then its tell held looping.
        ("bsi0", "Barkback_bark_shed_ready_in", Timing::Natural),
        ("bsl0", "Barkback_bark_shed_ready", Timing::Natural),
        ("ogi0", "Barkback_overgrowth_ready_in", Timing::Natural),
        ("ogl0", "Barkback_overgrowth_ready", Timing::Natural),
        ("wli0", "Barkback_wallow_ready_in", Timing::Natural),
        ("wll0", "Barkback_wallow_ready", Timing::Natural),
        ("tci0", "Barkback_thornback_charge_ready_in", Timing::Natural),
        ("tcl0", "Barkback_thornback_charge_ready", Timing::Natural),
        ("rfi0", "Barkback_rooting_frenzy_ready_in", Timing::Natural),
        ("rfl0", "Barkback_rooting_frenzy_ready", Timing::Natural),
    ],
    // From boar_game.blend: each eyeball's front, 4 mm out along the rim's normal.
    eyes: &[([-0.2386, -0.7892, 0.6779], [-0.7984, -0.4831, 0.3595]), ([0.2372, -0.7889, 0.6781], [0.7981, -0.4832, 0.3599])],
    // The snort on frame 51 of 66 (1.7 s): the buffalo's attack grunt ('vatk' picks one of four).
    // The snout's tip (boar_game.blend: the front of the head mesh, between the tusks)
    snout: Some([0.0, -1.21, 0.44]),
    engage: Some(("thr0", 1.7, "vatk")),
    // The sapling droops about 1.1 s into the death; its leaves come off from a small tree's height.
    death_leaves: Some((1.1, 1.6)),
    voice: Some("barkback"),
    // Slower and more dramatic (owner 2026-12-16, Blender move_timing.py): each move starts from its readied pose and
    // holds a beat at its big moments, the hit itself at full speed.
    moves: &[
        Move { skill: 4081, name: "Bark Shed", anim: 66, motion: "bks0", seconds: 2.3, leaves: None, sound: Some("bark_shed"), own_fx: Some(OwnFx::Shed),
               ready: Some(Ready { into: "bsi0", hold: "bsl0", sound: "bark_shed_ready" }) },
        Move { skill: 4082, name: "Overgrowth", anim: 48, motion: "ovg0", seconds: 3.17, leaves: None, sound: Some("overgrowth"), own_fx: Some(OwnFx::Bloom),
               ready: Some(Ready { into: "ogi0", hold: "ogl0", sound: "overgrowth_ready" }) },
        Move { skill: 4083, name: "Wallow", anim: 2, motion: "wal0", seconds: 3.73, leaves: None, sound: Some("wallow"), own_fx: Some(OwnFx::Mud),
               ready: Some(Ready { into: "wli0", hold: "wll0", sound: "wallow_ready" }) },
        Move { skill: 4084, name: "Thornback Charge", anim: 6, motion: "chg0", seconds: 2.33, leaves: None, sound: Some("thornback_charge"), own_fx: Some(OwnFx::Charge),
               ready: Some(Ready { into: "tci0", hold: "tcl0", sound: "thornback_charge_ready" }) },
        // Rooting Frenzy (2026-12-16): in Sap Snare's place (the server's 4087 takes its place on the list, its anim).
        Move { skill: 4087, name: "Rooting Frenzy", anim: 169, motion: "rtf0", seconds: 2.73, leaves: None, sound: Some("rooting_frenzy"), own_fx: Some(OwnFx::Root),
               ready: Some(Ready { into: "rfi0", hold: "rfl0", sound: "rooting_frenzy_ready" }) },
        // Mud Spatter: Wallow's follow-up (server wallow.lua), no motion of its own (he has just shaken off), no readying.
        Move { skill: 4086, name: "Mud Spatter", anim: 9, motion: "", seconds: 1.0, leaves: None, sound: Some("mud_spatter"), own_fx: Some(OwnFx::Spatter), ready: None },
    ],
}];

/// One eye of a built custom model: the bone that carries it, its point and the way it looks, both in that bone's
/// rest frame (model units).
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub bone: u16,
    pub at: Vec3,
    pub dir: Vec3,
}

/// A move's own effect, in place of the retail one it borrows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnFx {
    /// Wallow: mud thrown about, a wet patch, a muddy coat while boosted (client/timeless/mud.rs).
    Mud,
    /// Overgrowth: light drawn into the sapling, a flare, motes while the Regen lasts (client/timeless/overgrowth.rs).
    Bloom,
    /// Mud Spatter: a clod flung at the target, bursting on them; muddy while slowed (client/timeless/mud.rs).
    Spatter,
    /// Rooting Frenzy: dirt, pebbles and roots off his snout on each scoop and through the cone on the heave, a
    /// faceful for those hit (client/timeless/rooting.rs).
    Root,
    /// Bark Shed: bark flakes in the warning, splinters, plates and dust on the snap, shards at those hit, a
    /// freshly shed back (client/timeless/bark.rs).
    Shed,
    /// Thornback Charge: dust kicked up by the rush, an impact burst and a shock ring of dust, dirt at those hit
    /// (client/timeless/charge.rs).
    Charge,
}

/// Where a custom model's crown (the Barkback's sapling) is: its bone, the middle of its leaves in that bone's rest
/// frame, and their reach (model units), from the vertices the bone carries most.
#[derive(Clone, Copy, Debug)]
pub struct Crown {
    pub bone: u16,
    pub at: Vec3,
    pub radius: f32,
}

static CROWNS: std::sync::Mutex<Vec<(u16, Crown)>> = std::sync::Mutex::new(Vec::new());

/// Custom model `model`'s crown, once it has been built.
pub fn crown_of(model: u16) -> Option<Crown> {
    CROWNS.lock().ok().and_then(|c| c.iter().find(|x| x.0 == model).map(|x| x.1))
}

/// The snouts of the custom models built so far (the tip, its way forward and a little down), by model id.
static SNOUTS: std::sync::Mutex<Vec<(u16, Eye)>> = std::sync::Mutex::new(Vec::new());

/// Custom model `model`'s snout, once it has been built.
pub fn snout_of(model: u16) -> Option<Eye> {
    SNOUTS.lock().ok().and_then(|s| s.iter().find(|x| x.0 == model).map(|x| x.1))
}

/// The eyes of the custom models built so far, by model id.
static EYES: std::sync::Mutex<Vec<(u16, Vec<Eye>)>> = std::sync::Mutex::new(Vec::new());

/// The eyes of custom model `model`, once it has been built.
#[cfg_attr(not(test), allow(dead_code))]
pub fn eyes(model: u16) -> Vec<Eye> {
    EYES.lock().ok().and_then(|e| e.iter().find(|x| x.0 == model).map(|x| x.1.clone())).unwrap_or_default()
}

/// Every built custom model that has eyes.
pub fn with_eyes() -> Vec<(u16, Vec<Eye>)> {
    EYES.lock().map(|e| e.clone()).unwrap_or_default()
}

/// Blender coordinates (Z up, -Y forward) to model space, before the scale: glTF's (x, z, -y) through [`AXES`].
fn blender_dir(v: [f32; 3]) -> Vec3 {
    AXES * Vec3::new(v[0], v[2], -v[1])
}

pub fn is_custom(model: u16) -> bool {
    model >= CUSTOM_BASE
}

pub fn entry(model: u16) -> Option<&'static Entry> {
    MODELS.iter().find(|e| e.id == model)
}

/// The mod that carries the models and their sounds to players (timeless-client `mods/timeless-models`, a required
/// mod in the catalogue, so they arrive and update without a client release).
pub const MODELS_MOD: &str = "timeless-models";

/// Where a custom model's file is looked for: beside the exe, beside an FFXI_CONFIG copy, the data dir, then the
/// timeless-models mod's `custom_models` folder.
pub fn find_file(name: &str) -> Option<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
        dirs.push(d.join("custom_models"));
    }
    if let Some(c) = std::env::var_os("FFXI_CONFIG").map(PathBuf::from) {
        if let Some(p) = c.parent() {
            dirs.push(p.join("custom_models"));
        }
    }
    dirs.push(crate::config::data_dir().join("custom_models"));
    dirs.push(crate::config::mods_dir().join(MODELS_MOD).join("custom_models"));
    dirs.into_iter().map(|d| d.join(name)).find(|p| p.is_file())
}

pub fn load(index: &DatIndex, model: u16) -> Result<Character> {
    let e = entry(model).with_context(|| format!("custom model {model:#x} is not registered"))?;
    let path = find_file(e.file).with_context(|| format!("custom model {model:#x}: {} not found in custom_models", e.file))?;
    let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let base = super::npc::load_model(index, e.base).with_context(|| format!("custom model {model:#x}: base model {}", e.base))?;
    build(e, &bytes, base).with_context(|| format!("custom model {model:#x} ({})", path.display()))
}

// ---------------------------------------------------------------------------------------------------------------
// glTF binary reading

struct Glb {
    json: serde_json::Value,
    bin: Vec<u8>,
}

fn parse_glb(b: &[u8]) -> Result<Glb> {
    if b.len() < 20 || &b[0..4] != b"glTF" {
        bail!("not a glTF binary");
    }
    let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
    let mut at = 12;
    let (mut json, mut bin) = (None, Vec::new());
    while at + 8 <= b.len() {
        let (len, kind) = (u32_at(at), &b[at + 4..at + 8]);
        let data = b.get(at + 8..at + 8 + len).context("glb chunk out of range")?;
        match kind {
            b"JSON" => json = Some(serde_json::from_slice(data)?),
            b"BIN\0" => bin = data.to_vec(),
            _ => {}
        }
        at += 8 + len;
    }
    Ok(Glb { json: json.context("glb has no JSON chunk")?, bin })
}

impl Glb {
    fn view(&self, i: usize) -> Result<(&[u8], usize)> {
        let v = &self.json["bufferViews"][i];
        let off = v["byteOffset"].as_u64().unwrap_or(0) as usize;
        let len = v["byteLength"].as_u64().context("bufferView length")? as usize;
        let stride = v["byteStride"].as_u64().unwrap_or(0) as usize;
        Ok((self.bin.get(off..off + len).context("bufferView out of range")?, stride))
    }

    /// An accessor as f32 rows (normalized integers scaled to 0..1, other integers as they are).
    fn floats(&self, i: usize) -> Result<Vec<Vec<f32>>> {
        let a = &self.json["accessors"][i];
        let count = a["count"].as_u64().context("accessor count")? as usize;
        let n = match a["type"].as_str().unwrap_or("") {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            t => bail!("accessor type {t}"),
        };
        let ct = a["componentType"].as_u64().unwrap_or(0);
        let size = match ct {
            5126 | 5125 => 4,
            5123 | 5122 => 2,
            5121 | 5120 => 1,
            c => bail!("component type {c}"),
        };
        let norm = a["normalized"].as_bool().unwrap_or(false);
        let (data, stride) = self.view(a["bufferView"].as_u64().context("accessor without bufferView")? as usize)?;
        let base = a["byteOffset"].as_u64().unwrap_or(0) as usize;
        let stride = if stride == 0 { n * size } else { stride };
        let mut out = Vec::with_capacity(count);
        for r in 0..count {
            let mut row = Vec::with_capacity(n);
            for c in 0..n {
                let o = base + r * stride + c * size;
                let s = data.get(o..o + size).context("accessor out of range")?;
                row.push(match ct {
                    5126 => f32::from_le_bytes(s.try_into().unwrap()),
                    5125 => u32::from_le_bytes(s.try_into().unwrap()) as f32,
                    5123 => {
                        let v = u16::from_le_bytes(s.try_into().unwrap()) as f32;
                        if norm { v / 65535.0 } else { v }
                    }
                    5121 => {
                        let v = s[0] as f32;
                        if norm { v / 255.0 } else { v }
                    }
                    _ => 0.0,
                });
            }
            out.push(row);
        }
        Ok(out)
    }

    fn indices(&self, i: usize) -> Result<Vec<u32>> {
        Ok(self.floats(i)?.into_iter().map(|r| r[0] as u32).collect())
    }

    fn image_rgba(&self, image: usize) -> Result<(u32, u32, Vec<u8>)> {
        let im = &self.json["images"][image];
        let (bytes, _) = self.view(im["bufferView"].as_u64().context("image is not embedded")? as usize)?;
        let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
        d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut r = d.read_info()?;
        let mut buf = vec![0u8; r.output_buffer_size().context("png size")?];
        let info = r.next_frame(&mut buf)?;
        buf.truncate(info.buffer_size());
        let rgba = match info.color_type {
            png::ColorType::Rgba => buf,
            png::ColorType::Rgb => buf.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
            png::ColorType::GrayscaleAlpha => buf.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
            png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
            c => bail!("image {image}: colour type {c:?}"),
        };
        Ok((info.width, info.height, rgba))
    }

    fn node_local(&self, n: usize) -> Mat4 {
        let node = &self.json["nodes"][n];
        if let Some(m) = node["matrix"].as_array() {
            let v: Vec<f32> = m.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect();
            if v.len() == 16 {
                return Mat4::from_cols_slice(&v);
            }
        }
        let (t, r, s) = self.node_trs(n);
        Mat4::from_scale_rotation_translation(s, r, t)
    }

    fn node_trs(&self, n: usize) -> (Vec3, Quat, Vec3) {
        let node = &self.json["nodes"][n];
        let f = |k: &str, d: &[f32]| -> Vec<f32> {
            node[k].as_array().map_or(d.to_vec(), |a| a.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect())
        };
        let t = f("translation", &[0.0, 0.0, 0.0]);
        let r = f("rotation", &[0.0, 0.0, 0.0, 1.0]);
        let s = f("scale", &[1.0, 1.0, 1.0]);
        (Vec3::new(t[0], t[1], t[2]), Quat::from_xyzw(r[0], r[1], r[2], r[3]).normalize(), Vec3::new(s[0], s[1], s[2]))
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Conversion

/// glTF (Y up, facing +Z) to model space (X forward, Y down, Z across), before the model's scale.
const AXES: Mat3 = Mat3::from_cols(Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, -1.0, 0.0), Vec3::new(1.0, 0.0, 0.0));

fn conv_p(p: Vec3, scale: f32) -> Vec3 {
    AXES * p * scale
}

fn conv_q(q: Quat) -> Quat {
    Quat::from_mat3(&(AXES * Mat3::from_quat(q) * AXES.transpose())).normalize()
}

/// Rotation and translation of a glTF matrix (scale dropped), in model space.
fn conv_xf(m: Mat4, scale: f32) -> (Quat, Vec3) {
    let (_, r, t) = m.to_scale_rotation_translation();
    (conv_q(r), conv_p(t, scale))
}

fn build(e: &Entry, bytes: &[u8], base: Character) -> Result<Character> {
    let g = parse_glb(bytes)?;
    let nodes = g.json["nodes"].as_array().context("no nodes")?;
    let mut parent = vec![None; nodes.len()];
    for (i, n) in nodes.iter().enumerate() {
        for c in n["children"].as_array().into_iter().flatten() {
            if let Some(c) = c.as_u64() {
                parent[c as usize] = Some(i);
            }
        }
    }
    let skin = &g.json["skins"][0];
    let joints: Vec<usize> =
        skin["joints"].as_array().context("no skin")?.iter().filter_map(|j| j.as_u64().map(|j| j as usize)).collect();
    let ibm = g.floats(skin["inverseBindMatrices"].as_u64().context("skin without inverse bind matrices")? as usize)?;
    // Joint parents: the nearest ancestor that is a joint.
    let joint_of = |n: usize| joints.iter().position(|&j| j == n);
    let jparent: Vec<Option<usize>> = joints
        .iter()
        .map(|&j| {
            let mut p = parent[j];
            while let Some(n) = p {
                if let Some(k) = joint_of(n) {
                    return Some(k);
                }
                p = parent[n];
            }
            None
        })
        .collect();
    // Bones: 0 an identity root, then the joints parents first.
    let mut order: Vec<usize> = Vec::new();
    while order.len() < joints.len() {
        let before = order.len();
        for k in 0..joints.len() {
            if !order.contains(&k) && jparent[k].is_none_or(|p| order.contains(&p)) {
                order.push(k);
            }
        }
        if order.len() == before {
            bail!("joint hierarchy has a cycle");
        }
    }
    let bone_of = |k: usize| 1 + order.iter().position(|&o| o == k).unwrap();
    // Rest: each joint's bind world (the inverse bind matrix's inverse), in model space.
    let bind: Vec<(Quat, Vec3)> =
        ibm.iter().map(|m| conv_xf(Mat4::from_cols_slice(m).inverse(), e.scale)).collect();
    let world_of = |k: Option<usize>| k.map_or((Quat::IDENTITY, Vec3::ZERO), |k| bind[k]);
    let mut bones = vec![Bone { parent: 0, term: 0, rot: Quat::IDENTITY, pos: Vec3::ZERO }];
    for &k in &order {
        let (pq, pt) = world_of(jparent[k]);
        let (q, t) = bind[k];
        bones.push(Bone {
            parent: jparent[k].map_or(0, bone_of),
            term: 0,
            rot: (pq.inverse() * q).normalize(),
            pos: pq.inverse() * (t - pt),
        });
    }

    // Textures: one per material, by its base-colour image.
    let mut textures = Vec::new();
    let mut tex_of_mat = Vec::new();
    for (mi, m) in g.json["materials"].as_array().into_iter().flatten().enumerate() {
        let name = format!("{}{:<12}", e.tag, format!("m{mi}"));
        let t = m["pbrMetallicRoughness"]["baseColorTexture"]["index"].as_u64();
        match t.and_then(|t| g.json["textures"][t as usize]["source"].as_u64()) {
            Some(img) => {
                let (w, h, rgba) = g.image_rgba(img as usize)?;
                textures.push(Texture::new(name.clone(), 0, w, h, rgba));
            }
            None => textures.push(Texture::new(name.clone(), 0, 1, 1, vec![128, 128, 128, 255])),
        }
        tex_of_mat.push(name);
    }

    // The skinned mesh.
    let mesh_node = nodes.iter().position(|n| n["mesh"].is_u64() && n["skin"].is_u64()).context("no skinned mesh")?;
    let mesh = &g.json["meshes"][nodes[mesh_node]["mesh"].as_u64().unwrap() as usize];
    let mut part =
        MeshPart { name: e.tag.to_string(), mirrored: false, vertices: Vec::new(), groups: Vec::new(), cloth: false, sim: None, hides: 0 };
    let rest_world = super::character::pose(&Skeleton { bones: bones.clone(), ..empty_skeleton() }, &[]);
    for prim in mesh["primitives"].as_array().context("mesh without primitives")? {
        let at = &prim["attributes"];
        let acc = |k: &str| at[k].as_u64().map(|a| a as usize).with_context(|| format!("primitive without {k}"));
        let pos = g.floats(acc("POSITION")?)?;
        let nrm = g.floats(acc("NORMAL")?)?;
        let uv = g.floats(acc("TEXCOORD_0")?)?;
        let jn = g.floats(acc("JOINTS_0")?)?;
        let wt = g.floats(acc("WEIGHTS_0")?)?;
        let idx = match prim["indices"].as_u64() {
            Some(i) => g.indices(i as usize)?,
            None => (0..pos.len() as u32).collect(),
        };
        if part.vertices.len() + pos.len() > u16::MAX as usize {
            bail!("too many vertices for one mesh");
        }
        let first = part.vertices.len();
        for v in 0..pos.len() {
            let p = Vec3::new(pos[v][0], pos[v][1], pos[v][2]);
            let n = Vec3::new(nrm[v][0], nrm[v][1], nrm[v][2]);
            // The two strongest weights, renormalised.
            let mut w: Vec<(usize, f32)> = (0..4).map(|i| (jn[v][i] as usize, wt[v][i])).filter(|x| x.1 > 0.0).collect();
            w.sort_by(|a, b| b.1.total_cmp(&a.1));
            w.truncate(2);
            let sum: f32 = w.iter().map(|x| x.1).sum();
            if w.is_empty() || sum <= 0.0 {
                w = vec![(order[0], 1.0)];
            }
            let sum: f32 = w.iter().map(|x| x.1).sum();
            let infl = w
                .iter()
                .map(|&(k, wt)| {
                    let k = k.min(joints.len() - 1);
                    let b = bone_of(k);
                    let xf = rest_world[b];
                    let wt = wt / sum;
                    let local = xf.q.inverse() * (conv_p(p, e.scale) - xf.t);
                    let ln = xf.q.inverse() * (AXES * n).normalize_or_zero();
                    Influence { bone: b, pos: local * wt, normal: ln * wt, weight: wt }
                })
                .collect();
            part.vertices.push(infl);
        }
        let mat = prim["material"].as_u64().unwrap_or(0) as usize;
        let tris = idx
            .chunks(3)
            .filter(|t| t.len() == 3)
            .map(|t| {
                let c = |i: u32| Corner { vertex: (first + i as usize) as u16, uv: [uv[i as usize][0], uv[i as usize][1]] };
                [c(t[0]), c(t[1]), c(t[2])]
            })
            .collect();
        part.groups.push(Group {
            texture: tex_of_mat.get(mat).cloned().unwrap_or_default(),
            triangles: tris,
            light: 1.0,
            part: 0,
        });
    }
    // Winding: the game's triangles turn the other way from their normals as glTF's do after the axis change.
    if winding_disagrees(&part, &rest_world) {
        for g in &mut part.groups {
            for t in &mut g.triangles {
                t.swap(1, 2);
            }
        }
    }

    // Motions.
    let anims = g.json["animations"].as_array().cloned().unwrap_or_default();
    let mut animations = Vec::new();
    for &(chunk, action, timing) in e.motions {
        let Some(a) = anims.iter().find(|a| a["name"].as_str() == Some(action)) else { continue };
        let sampled = sample_action(&g, a, &joints, &parent, &jparent, e.scale)?;
        let frames = match timing {
            Timing::Natural => (sampled.len() - 1).max(1),
            Timing::Pose(_) => 1,
            Timing::Strike(s, _) | Timing::Hold(s) => base_motion_len(&base, s).map_or(sampled.len() - 1, |t| (t / 2.0).round() as usize).max(1),
        };
        let src_t = |u: f32| -> f32 {
            match timing {
                Timing::Natural => u,
                Timing::Pose(f) => f,
                Timing::Strike(s, strike) => {
                    let hit = base_hit(&base, s).unwrap_or(0.33).clamp(0.05, 0.95);
                    if u < hit { u / hit * strike } else { strike + (u - hit) / (1.0 - hit) * (1.0 - strike) }
                }
                Timing::Hold(_) => (u * frames as f32 / (sampled.len() - 1).max(1) as f32).min(1.0),
            }
        };
        let keys: Vec<Vec<(Quat, Vec3)>> = (0..=frames)
            .map(|f| {
                let s = src_t(f as f32 / frames as f32) * (sampled.len() - 1) as f32;
                let (i, fr) = (s.floor() as usize, s.fract());
                let j = (i + 1).min(sampled.len() - 1);
                let i = i.min(sampled.len() - 1);
                (0..joints.len())
                    .map(|k| {
                        let (qa, ta) = sampled[i][k];
                        let (qb, tb) = sampled[j][k];
                        let qb = if qa.dot(qb) < 0.0 { -qb } else { qb };
                        (qa.lerp(qb, fr).normalize(), ta.lerp(tb, fr))
                    })
                    .collect()
            })
            .collect();
        let tracks: Vec<Track> = order
            .iter()
            .map(|&k| {
                let b = bone_of(k);
                let rest = &bones[b];
                let r: Vec<Quat> = keys.iter().map(|f| (f[k].0 * rest.rot.inverse()).normalize()).collect();
                let t: Vec<Vec3> = keys.iter().map(|f| f[k].1 - rest.pos).collect();
                let ch = |v: Vec<f32>| Channel::Keys(v);
                Track {
                    bone: b,
                    rot: [
                        ch(r.iter().map(|q| q.x).collect()),
                        ch(r.iter().map(|q| q.y).collect()),
                        ch(r.iter().map(|q| q.z).collect()),
                        ch(r.iter().map(|q| q.w).collect()),
                    ],
                    trans: [ch(t.iter().map(|v| v.x).collect()), ch(t.iter().map(|v| v.y).collect()), ch(t.iter().map(|v| v.z).collect())],
                    scale: [Channel::Const(1.0), Channel::Const(1.0), Channel::Const(1.0)],
                }
            })
            .collect();
        animations.push(Animation { name: chunk.to_string(), frames: frames as u16, speed: 1.0, tracks: tracks.into(), unkeyed: Vec::new().into() });
    }

    // Attach points, boxes and look limits from the base, moved onto our body.
    let mut skeleton = Skeleton { name: e.tag.to_string(), bones, ..empty_skeleton() };
    let names: Vec<String> = std::iter::once("root0".to_string())
        .chain(order.iter().map(|&k| nodes[joints[k]]["name"].as_str().unwrap_or("").to_string()))
        .collect();
    BONE_NAMES.with(|n| *n.borrow_mut() = names.clone());
    let ours = bounds(&part, &rest_world);
    let base_rest = super::character::pose(&base.skeleton, &[]);
    let theirs = base.parts.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| {
        p.vertices.iter().fold((lo, hi), |(lo, hi), v| {
            let w = v.iter().map(|i| base_rest.get(i.bone).map_or(Vec3::ZERO, |b| b.q * (b.s * i.pos) + b.t * i.weight)).sum::<Vec3>();
            (lo.min(w), hi.max(w))
        })
    });
    let remap = |p: Vec3| ours.0 + (p - theirs.0) / (theirs.1 - theirs.0).max(Vec3::splat(1e-3)) * (ours.1 - ours.0);
    skeleton.points = base
        .skeleton
        .points
        .iter()
        .map(|&(b, off)| {
            let at = base_rest.get(b as usize).map_or(off, |x| x.at(off));
            if b == 0 {
                // Root points (the name plate, the eye height) scale by height and length only.
                let s = (ours.1 - ours.0) / (theirs.1 - theirs.0).max(Vec3::splat(1e-3));
                return (0u16, if off == Vec3::ZERO { off } else { off * s });
            }
            let target = remap(at);
            let nb = nearest_bone(&skeleton, &rest_world, target, &names);
            let x = rest_world[nb];
            (nb as u16, x.q.inverse() * (target - x.t))
        })
        .collect();
    // Head look (points 3 / 7: head then neck) and the body centre (point 1) on the bones they mean.
    let named = |n: &str| names.iter().position(|x| x == n);
    for (pi, bone) in [(3usize, "head"), (7, "neck"), (1, "chest")] {
        if let (Some(b), Some(p)) = (named(bone), skeleton.points.get_mut(pi)) {
            let target = rest_world[b].t;
            *p = (b as u16, Vec3::ZERO);
            let _ = target;
        }
    }
    // The name plate (point 2) just over the top of the model.
    if let Some(p) = skeleton.points.get_mut(2) {
        *p = (0, Vec3::new(0.0, ours.0.y - 0.35, 0.0));
    }
    // The eyes, on the head bone's rest frame.
    if let Some(head) = named("head") {
        let x = rest_world[head];
        let list: Vec<Eye> = e
            .eyes
            .iter()
            .map(|(p, d)| Eye {
                bone: head as u16,
                at: x.q.inverse() * (blender_dir(*p) * e.scale - x.t),
                dir: (x.q.inverse() * blender_dir(*d)).normalize_or_zero(),
            })
            .collect();
        if let Ok(mut all) = EYES.lock() {
            all.retain(|m| m.0 != e.id);
            all.push((e.id, list));
        }
        if let Some(s) = e.snout
            && let Ok(mut all) = SNOUTS.lock()
        {
            all.retain(|m| m.0 != e.id);
            all.push((
                e.id,
                Eye {
                    bone: head as u16,
                    at: x.q.inverse() * (blender_dir(s) * e.scale - x.t),
                    dir: (x.q.inverse() * blender_dir([0.0, -1.0, -0.45])).normalize_or_zero(),
                },
            ));
        }
    }
    // The crown: the vertices the sapling bone carries most, the top third of them (Y is down) its leaves.
    if let Some(sb) = named("sapling") {
        let posed = skinned(&part, &rest_world);
        let mut ys: Vec<Vec3> = part
            .vertices
            .iter()
            .zip(posed.iter())
            .filter(|(v, _)| v.iter().max_by(|a, b| a.weight.total_cmp(&b.weight)).is_some_and(|i| i.bone == sb))
            .map(|(_, (p, _))| *p)
            .collect();
        if ys.len() >= 8 {
            ys.sort_by(|a, b| a.y.total_cmp(&b.y));
            let top = &ys[..ys.len().div_ceil(3)];
            let mid = top.iter().copied().sum::<Vec3>() / top.len() as f32;
            let radius = top.iter().map(|p| Vec3::new(p.x - mid.x, 0.0, p.z - mid.z).length()).fold(0.0f32, f32::max);
            let x = rest_world[sb];
            let crown = Crown { bone: sb as u16, at: x.q.inverse() * (mid - x.t), radius: radius.max(0.1) };
            if let Ok(mut all) = CROWNS.lock() {
                all.retain(|m| m.0 != e.id);
                all.push((e.id, crown));
            }
        }
    }
    skeleton.point_rots = base.skeleton.point_rots.clone();
    skeleton.look_limits = base.skeleton.look_limits;
    let r = (ours.1 - ours.0) / (theirs.1 - theirs.0).max(Vec3::splat(1e-3));
    skeleton.boxes = base.skeleton.boxes.iter().map(|b| [b[0] * r.y, b[1] * r.y, b[2] * r.z, b[3] * r.z, b[4] * r.x, b[5] * r.x]).collect();

    let mut log = vec![format!(
        "custom model {:#x} ({}): {} bones, {} vertices, {} textures, {} motions; base model {}",
        e.id,
        e.file,
        skeleton.bones.len(),
        part.vertices.len(),
        textures.len(),
        animations.len(),
        e.base
    )];
    log.extend(base.log.iter().map(|l| format!("base: {l}")));
    Ok(Character {
        skeleton,
        parts: vec![part],
        textures,
        animations,
        size_info: base.size_info,
        motions: base.motions,
        schedulers: base.schedulers,
        files: base.files,
        part_files: Vec::new(),
        cib: base.cib,
        ranged: -1,
        pc: None,
        mount: None,
        init_hidden: Default::default(),
        grips: [None; 2],
        face_texture: None,
        log,
        packed: None,
        skin: None,
    })
}

thread_local! {
    /// The last built model's bone names (tests and the point fix-ups).
    static BONE_NAMES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Skeleton {
    #[cfg(test)]
    fn name_of(&self, b: usize) -> String {
        BONE_NAMES.with(|n| n.borrow().get(b).cloned().unwrap_or_default())
    }
}

fn empty_skeleton() -> Skeleton {
    Skeleton {
        name: String::new(),
        bones: Vec::new(),
        points: Vec::new(),
        point_rots: Vec::new(),
        look_limits: [[0.0; 3]; 2],
        boxes: Vec::new(),
        spheres: Vec::new(),
    }
}

/// The base scheduler's first motion length in ticks.
fn base_motion_len(base: &Character, sched: &str) -> Option<f32> {
    let d = &base.schedulers.iter().find(|s| s.0 == sched)?.1;
    let p = super::sched::plan(d, &["dada", "dcnt"]);
    p.motions.first().map(|m| m.ticks as f32).filter(|t| *t > 0.0)
}

/// The base scheduler's hit as a fraction of its first motion.
fn base_hit(base: &Character, sched: &str) -> Option<f32> {
    let d = &base.schedulers.iter().find(|s| s.0 == sched)?.1;
    let p = super::sched::plan(d, &["dada", "dcnt"]);
    let len = p.motions.first()?.ticks as f32;
    Some(p.hit_at? as f32 / len.max(1.0))
}

/// Joint local (rotation, translation) in model space, relative to the parent joint, per frame at 30 a second.
fn sample_action(
    g: &Glb,
    a: &serde_json::Value,
    joints: &[usize],
    parent: &[Option<usize>],
    jparent: &[Option<usize>],
    scale: f32,
) -> Result<Vec<Vec<(Quat, Vec3)>>> {
    struct Ch {
        node: usize,
        path: String,
        times: Vec<f32>,
        values: Vec<Vec<f32>>,
    }
    let samplers = a["samplers"].as_array().context("animation without samplers")?;
    let mut chans = Vec::new();
    let mut end = 0f32;
    for c in a["channels"].as_array().context("animation without channels")? {
        let Some(node) = c["target"]["node"].as_u64() else { continue };
        let s = &samplers[c["sampler"].as_u64().unwrap_or(0) as usize];
        let times: Vec<f32> = g.floats(s["input"].as_u64().context("sampler input")? as usize)?.into_iter().map(|r| r[0]).collect();
        let values = g.floats(s["output"].as_u64().context("sampler output")? as usize)?;
        end = end.max(times.last().copied().unwrap_or(0.0));
        chans.push(Ch { node: node as usize, path: c["target"]["path"].as_str().unwrap_or("").to_string(), times, values });
    }
    let frames = ((end * 30.0).round() as usize).max(1);
    let sample = |c: &Ch, t: f32| -> Vec<f32> {
        let i = c.times.partition_point(|&x| x <= t).saturating_sub(1).min(c.times.len() - 1);
        let j = (i + 1).min(c.times.len() - 1);
        let span = (c.times[j] - c.times[i]).max(1e-6);
        let f = if i == j { 0.0 } else { ((t - c.times[i]) / span).clamp(0.0, 1.0) };
        let (a, b) = (&c.values[i], &c.values[j]);
        if c.path == "rotation" {
            let qa = Quat::from_xyzw(a[0], a[1], a[2], a[3]);
            let mut qb = Quat::from_xyzw(b[0], b[1], b[2], b[3]);
            if qa.dot(qb) < 0.0 {
                qb = -qb;
            }
            let q = qa.lerp(qb, f).normalize();
            vec![q.x, q.y, q.z, q.w]
        } else {
            a.iter().zip(b).map(|(x, y)| x + (y - x) * f).collect()
        }
    };
    let mut out = Vec::with_capacity(frames + 1);
    for fr in 0..=frames {
        let t = fr as f32 / 30.0;
        // Every node's local matrix this frame, then each joint's world.
        let mut local: Vec<Mat4> = (0..parent.len()).map(|n| g.node_local(n)).collect();
        let mut trs: std::collections::HashMap<usize, (Vec3, Quat, Vec3)> = std::collections::HashMap::new();
        for c in &chans {
            let e = trs.entry(c.node).or_insert_with(|| g.node_trs(c.node));
            let v = sample(c, t);
            match c.path.as_str() {
                "translation" => e.0 = Vec3::new(v[0], v[1], v[2]),
                "rotation" => e.1 = Quat::from_xyzw(v[0], v[1], v[2], v[3]).normalize(),
                "scale" => e.2 = Vec3::new(v[0], v[1], v[2]),
                _ => {}
            }
        }
        for (n, (t, r, s)) in &trs {
            local[*n] = Mat4::from_scale_rotation_translation(*s, *r, *t);
        }
        let world = |mut n: usize| -> Mat4 {
            let mut m = local[n];
            while let Some(p) = parent[n] {
                m = local[p] * m;
                n = p;
            }
            m
        };
        let jw: Vec<(Quat, Vec3)> = joints.iter().map(|&j| conv_xf(world(j), scale)).collect();
        out.push(
            (0..joints.len())
                .map(|k| {
                    let (q, t) = jw[k];
                    let (pq, pt) = jparent[k].map_or((Quat::IDENTITY, Vec3::ZERO), |p| jw[p]);
                    ((pq.inverse() * q).normalize(), pq.inverse() * (t - pt))
                })
                .collect(),
        );
    }
    Ok(out)
}

fn skinned(part: &MeshPart, world: &[super::character::BoneXf]) -> Vec<(Vec3, Vec3)> {
    super::character::skin(part, world)
}

/// True when most triangles wind against their vertex normals the way the game's do not: the game's own meshes
/// (checked on the buffalo, `winding_of_base`) have cross(b - a, c - a) against the normal.
fn winding_disagrees(part: &MeshPart, world: &[super::character::BoneXf]) -> bool {
    winding_sign(part, world) > 0.0
}

/// Sum over triangles of the sign of cross(b - a, c - a) . normal.
fn winding_sign(part: &MeshPart, world: &[super::character::BoneXf]) -> f32 {
    let v = skinned(part, world);
    let mut s = 0.0;
    for g in &part.groups {
        for t in &g.triangles {
            let [a, b, c] = t.map(|c| v[c.vertex as usize]);
            let geo = (b.0 - a.0).cross(c.0 - a.0);
            s += geo.dot(a.1 + b.1 + c.1).signum();
        }
    }
    s
}

fn bounds(part: &MeshPart, world: &[super::character::BoneXf]) -> (Vec3, Vec3) {
    skinned(part, world).iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), (p, _)| (lo.min(*p), hi.max(*p)))
}

/// The bone (not the root) whose segment to its first child passes nearest `p`.
fn nearest_bone(skel: &Skeleton, world: &[super::character::BoneXf], p: Vec3, names: &[String]) -> usize {
    let mut best = (f32::MAX, 1usize);
    for b in 1..skel.bones.len() {
        // Not the ears, the sapling or the armature root: effects and the head look belong on the body.
        if names.get(b).is_some_and(|n| n.starts_with("ear.") || n.starts_with("sapling") || n == "root") {
            continue;
        }
        let a = world[b].t;
        let end = (1..skel.bones.len()).find(|&c| skel.bones[c].parent == b).map_or(a, |c| world[c].t);
        let ab = end - a;
        let t = if ab.length_squared() > 1e-8 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        let d = (a + ab * t).distance(p);
        if d < best.0 {
            best = (d, b);
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glb() -> Option<Vec<u8>> {
        std::env::var_os("CUSTOM_GLB").and_then(|p| std::fs::read(p).ok())
    }

    /// The game's own winding: the buffalo's triangles against their normals (the sign we match).
    #[test]
    #[ignore]
    fn winding_of_base() {
        let index = crate::dat::DatIndex::open(&crate::config::Config::load().ffxi_dir()).unwrap();
        let b = crate::dat::npc::load_model(&index, 1357).unwrap();
        let w = crate::dat::character::pose(&b.skeleton, &[]);
        let s: f32 = b.parts.iter().filter(|p| !p.mirrored).map(|p| winding_sign(p, &w)).sum();
        println!("buffalo winding sum {s}");
        assert!(s < 0.0, "the game's triangles turn against their normals");
    }

    /// The boar builds on the buffalo: bones, all motions, every point on a bone, attack strikes on the hit.
    #[test]
    #[ignore]
    fn boar_builds() {
        let Some(bytes) = glb() else { return };
        let index = crate::dat::DatIndex::open(&crate::config::Config::load().ffxi_dir()).unwrap();
        let base = crate::dat::npc::load_model(&index, 1357).unwrap();
        let mut ch = build(&MODELS[0], &bytes, base).unwrap();
        for l in &ch.log {
            println!("{l}");
        }
        let w = crate::dat::character::pose(&ch.skeleton, &[]);
        let (lo, hi) = bounds(&ch.parts[0], &w);
        println!("bounds {lo:?} {hi:?}");
        println!("winding {}", winding_sign(&ch.parts[0], &w));
        assert!(winding_sign(&ch.parts[0], &w) < 0.0);
        // Standing on the ground (y 0), facing +x, up is -y.
        assert!(hi.y.abs() < 0.08, "feet at {hi:?}");
        assert!(lo.y < -1.5, "top at {lo:?}");
        for a in &ch.animations {
            println!("{} frames {}", a.name, a.frames);
        }
        for n in ["idl", "btl", "wlk", "run", "at0", "at1", "at2", "ded", "cor", "dfi"] {
            assert!(!ch.find_animations(n).is_empty(), "{n}");
        }
        let g = parse_glb(&bytes).unwrap();
        let joints: Vec<usize> = g.json["skins"][0]["joints"].as_array().unwrap().iter().map(|j| j.as_u64().unwrap() as usize).collect();
        let _ = joints;
        for (i, p) in ch.skeleton.points.iter().enumerate().take(16) { println!("point {i}: bone {} {}", p.0, ch.skeleton.name_of(p.0 as usize)); }
        println!("boxes {:?}", ch.skeleton.boxes);
        // Both eyes on the head, back where Blender has them, looking out to their own sides and forward.
        let eyes = eyes(MODELS[0].id);
        assert_eq!(eyes.len(), 2);
        for (e, (p, _)) in eyes.iter().zip(MODELS[0].eyes) {
            let at = w[e.bone as usize].at(e.at);
            assert!(at.distance(blender_dir(*p) * MODELS[0].scale) < 1e-3, "eye at {at:?}");
            let d = w[e.bone as usize].q * e.dir;
            assert!(d.x > 0.3 && d.z.signum() == p[0].signum(), "eye looks {d:?}");
        }
        // The snout on the head, at its tip, breathing forward and a little down (Y is down)
        let sn = snout_of(MODELS[0].id).expect("snout");
        let at = w[sn.bone as usize].at(sn.at);
        assert!(at.distance(blender_dir(MODELS[0].snout.unwrap()) * MODELS[0].scale) < 1e-3, "snout at {at:?}");
        let d = w[sn.bone as usize].q * sn.dir;
        assert!(d.x > 0.8 && d.y > 0.2 && d.z.abs() < 0.05, "snout breathes {d:?}");
        // The crown is the sapling's leaves: high over the back (Y is down), a hand's reach across.
        let c = crown_of(MODELS[0].id).expect("crown");
        let at = w[c.bone as usize].at(c.at);
        println!("crown at {at:?} reach {}", c.radius);
        assert!(at.y < lo.y * 0.75 && c.radius > 0.1 && c.radius < 1.5, "crown at {at:?} reach {}", c.radius);
        ch.prepare();
    }

    /// Our moves are named, and each is known by its own borrowed effect (two moves sharing one could not be told
    /// apart), and plays a motion the model maps.
    #[test]
    fn moves_are_named_and_distinct() {
        assert_eq!(move_name(4084), Some("Thornback Charge"));
        assert_eq!(move_name(495), None);
        for e in MODELS {
            for (i, m) in e.moves.iter().enumerate() {
                assert!(e.moves[i + 1..].iter().all(|n| n.anim != m.anim && n.skill != m.skill), "{}", m.name);
                assert!(m.motion.is_empty() || e.motions.iter().any(|x| x.0 == m.motion), "{}", m.motion);
                // Motions are found by three letters and a region digit (Character::find_animations).
                let b = m.motion.as_bytes();
                assert!(b.is_empty() || (b.len() == 4 && (b'0'..=b'6').contains(&b[3])), "{}", m.motion);
                // Readying: both its motions mapped, three letters of their own (found by the first three).
                if let Some(r) = m.ready {
                    for x in [r.into, r.hold] {
                        assert!(e.motions.iter().any(|y| y.0 == x), "{x}");
                        assert_eq!(e.motions.iter().filter(|y| y.0[..3] == x[..3]).count(), 1, "{x}");
                    }
                }
            }
            // Every move that plays a motion is readied.
            assert!(e.moves.iter().all(|m| m.motion.is_empty() || m.ready.is_some()));
        }
    }

    /// The actor key finds its entry; other keys none.
    #[test]
    fn entry_from_actor_key() {
        assert_eq!(entry_of_key("Npc(Model(61441))").map(|e| e.id), Some(0xF001));
        assert!(entry_of_key("Npc(Model(1357))").is_none() && entry_of_key("Pc(Look { .. })").is_none());
        assert!(MODELS[0].moves.iter().all(|m| m.sound.is_some()));
    }

    /// Blender's axes into model space: -Y (the snout) is +x forward, Z up is -y, X stays across as z.
    #[test]
    fn blender_axes() {
        assert!(blender_dir([0.0, -1.0, 0.0]).distance(Vec3::X) < 1e-6);
        assert!(blender_dir([0.0, 0.0, 1.0]).distance(-Vec3::Y) < 1e-6);
        assert!(blender_dir([1.0, 0.0, 0.0]).distance(Vec3::Z) < 1e-6);
        // The eyes sit forward on the head and above the middle, one each side.
        for (p, d) in MODELS[0].eyes {
            let (p, d) = (blender_dir(*p), blender_dir(*d));
            assert!(p.x > 0.7 && p.y < -0.6 && d.x > 0.4 && d.y < 0.0);
        }
    }
}



