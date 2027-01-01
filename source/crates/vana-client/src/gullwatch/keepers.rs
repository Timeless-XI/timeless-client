//! Presentation for equipped NPCs at the eight named stations only.
//! Keep the normal entity, selection, occlusion, dialogue and network position.
//! The visiting player's equipment and every other model stay on their usual paths.
use super::*;
use dat::character::{Character, Look};

pub(crate) fn station(zone: u16, name: &str, at: Vec3) -> Option<usize> {
    if !matches!(zone, online::HALL | online::CITY) {
        return None;
    }
    static POINTS: std::sync::LazyLock<Vec<town::Point>> = std::sync::LazyLock::new(town::points);
    POINTS
        .iter()
        .take(8)
        .position(|p| {
            let here = if p.p.z < -300. { online::HALL } else { online::CITY };
            here == zone
                && game(p.p).distance_squared(at) < 2.25
                && (name.is_empty() || name == p.title || name.replace('_', " ") == p.title)
        })
        .map(|i| i + 1)
}

pub(crate) fn role(key: &str) -> Option<usize> {
    key.strip_prefix("Aevora/")?.parse().ok().filter(|i| (1..=8).contains(i))
}

pub(crate) fn appearance(i: usize) -> Look {
    let (_, _, race, face, set) = state::cast()[i];
    Look { race, face, head: 0, body: set, hands: set, legs: set, feet: set, main: 0, sub: 0, range: 0 }
}
pub(crate) fn load(index: &dat::DatIndex, i: usize) -> Result<Character> {
    let mut stock = dat::DatIndex::open_stock(&index.game_dir().join("FINAL FANTASY XI"))?;
    // The optional pack is private to these NPCs. Check the selected head,
    // including Copper Palm's paired model, instead of an unrelated sentinel.
    let root = std::env::var_os("LUCENT_TEST_FACES").map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok()?.parent().map(|dir| dir.join("Aevora/Faces")));
    let required: &[&str] = match i {
        1 => &["ROM/450/27.DAT"],
        2 => &["ROM/450/93.DAT"],
        3 => &["ROM/450/105.DAT"],
        4 => &["ROM/451/13.DAT", "ROM/451/14.DAT"],
        5 => &["ROM/450/123.DAT"],
        6 => &["ROM/450/57.DAT"],
        7 => &["ROM/450/76.DAT"],
        8 => &["ROM/450/44.DAT"],
        _ => anyhow::bail!("Unknown Keeper station {i}"),
    };
    if let Some(path) = root.filter(|p| required.iter().all(|file| p.join(file).is_file())) {
        stock.lucent(path);
    } else {
        stock.keeper_pack = required.iter().all(|file| {
            crate::meridian_assets::get(&format!("Aevora/Faces/{file}")).is_some()
        });
    }
    let look = appearance(i);
    let (race, face) = (look.race, look.face);
    let mut ch = dat::character::load_character(&stock, &look)?;
    if i == 2 && (race, face) == (4, 6) {
        oriel::shape(&mut ch)
    }
    if i == 8 {
        fit::jaw(&mut ch)
    }
    if matches!(i, 1 | 3 | 5) {
        orbital::shape(&mut ch, i)
    }
    filament::comb(&mut ch, i);
    loom::tailor(&mut ch, i);
    enamel::pin(&mut ch, i);
    vesture::dress(&mut ch, i);
    courtesy::make(&mut ch, i);
    observance::bind(&mut ch, i);
    pastimes::bind(&mut ch, i);
    pivot::fit(&mut ch, i);
    let points = town::points();
    let resident = &points[i - 1];
    log::info!("Aevora: prepared Keeper {} ({})", i, resident.title);
    log::debug!("{}, marker radius {:.1}", resident.role, resident.radius);
    Ok(ch)
}

use crate::client::lucent;

pub(crate) enum Portrait {
    Prepared(Box<lucent::Exposure>),
    Finished(lucent::Print),
    Uploading,
}
impl Portrait {
    pub(crate) fn prepare(key: &str, ch: &Character) -> Option<Self> {
        let i = role(key)?;
        let (_, _, race, face, _) = state::cast()[i];
        let start = std::time::Instant::now();
        match lucent::Plate::prepare(ch, race, face) {
            Ok(plate) => {
                let ready = Box::new(plate.expose(4));
                log::info!("Aevora: composed Keeper {i} on worker in {:.1} ms", start.elapsed().as_secs_f32()*1000.);
                Some(Self::Prepared(ready))
            }
            Err(e) => {
                log::warn!("Aevora: Keeper {i} using base shading: {e:#}");
                None
            }
        }
    }
    pub(crate) fn upload(&mut self, i: usize, r: &render::ZoneRenderer, gpu: &render::Gpu) {
        if let Self::Prepared(_) = self {
            let start = std::time::Instant::now();
            // The exposure is consumed by upload. Keep only the two bindings.
            let (_, _, race, _, _) = state::cast()[i];
            let Self::Prepared(ready) = std::mem::replace(self, Self::Uploading) else { unreachable!() };
            *self = Self::Finished(ready.upload(r, gpu, state::height(race)));
            log::info!("Aevora: uploaded Keeper {i} once in {:.1} ms", start.elapsed().as_secs_f32()*1000.);
        }
    }
}

pub(crate) fn dress(
    cache: &mut std::collections::HashMap<usize, Portrait>,
    key: &str,
    r: &render::ZoneRenderer,
    gpu: &render::Gpu,
    ch: &Character,
    actor: &mut render::ActorGpu,
) {
    let Some(i) = role(key) else { return };
    let Some(image) = cache.get_mut(&i) else { return };
    let start = std::time::Instant::now();
    image.upload(i, r, gpu);
    if let Portrait::Finished(ready) = image {
        if let Err(e) = ready.attach(ch, actor) {
            log::warn!("Aevora: Keeper {i} using base shading: {e:#}");
        }
    }
    log::info!("Aevora: attached Keeper {i} in {:.2} ms", start.elapsed().as_secs_f32()*1000.);
}

pub(crate) struct Greetings {
    // An in-memory animation context only. No journal path, offline player,
    // story transitions, or simulator is opened in the logged-in world.
    visual: Greeting,
    bearings: [welcome::Bearing; 8],
    salutes: [Option<f32>; 8],
}

impl Default for Greetings {
    fn default() -> Self {
        Self { visual: Greeting::default(), bearings: Default::default(), salutes: [None; 8] }
    }
}

impl Greetings {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pose(
        &mut self,
        i: usize,
        r: &mut render::ZoneRenderer,
        cam: &render::Camera,
        ch: &Arc<Character>,
        actor: &mut render::ActorGpu,
        pos: Vec3,
        player: Vec3,
        race: u8,
        selected: bool,
        memory: &online::Visitor,
    ) {
        let v = &mut self.visual;
        let t = r.now;
        let p = game(pos);
        let base = state::cast()[i].1;
        let near = pos.distance(player);
        let salute = &mut self.salutes[i - 1];
        let speaking = selected && near < if salute.is_some() { 6.2 } else { 5. };
        if !speaking {
            *salute = None;
        }
        v.salute = if speaking { *salute.get_or_insert(t) } else { -8. };
        v.time = t;
        v.p = game(player);
        v.speaking = speaking;
        v.eyes = state::height(race) * 0.92;
        v.familiar = match i {
            1 | 2 | 7 => memory.port > 0 && memory.light > 0,
            3 => memory.light >= 4,
            8 => memory.garden > 0,
            _ => false,
        };
        let turn = [0.; 3];
        let notice = self.bearings[i - 1].read(v, i, p, base, turn);
        let mut layers = residents::idle(ch, t + i as f32 * 0.41);
        let salute = courtesy::play(&mut layers, ch, v, i, t, None, turn, notice);
        tendons::play(ch, t, &mut layers);
        let weight = pivot::play(&mut layers, ch, notice.feet);
        let face = if notice.present { notice.yaw } else { base };
        let model = Mat4::from_translation(pos) * Mat4::from_rotation_y(face - std::f32::consts::FRAC_PI_2);
        let look = kindle::attention(ch, model, v, cam, i, near, turn, None, notice);
        if actor.gullwatch[0] > 0. {
            let gain = (kindle::response(t, i, v, near, turn, 0., false) + notice.glimmer + 0.101 * salute).min(1.587);
            // Retain the folds in the white robe at the peak of a greeting.
            let gain = match i {
                2 => gain.min(1.076),
                3..=5 => gain.min(1.11),
                _ => gain.min(1.235),
            };
            actor.gullwatch[0] = gain;
            actor.watch = kindle::presence(ch, &layers, i, notice, t, None, turn, salute);
            actor.blink = kindle::blink(t, i, None, turn);
            let slot = if i <= 3 { 11 + i } else { 34 + i };
            r.slot_scale[4 * slot..4 * slot + 4].copy_from_slice(&pos.extend(gain).to_array());
        }
        r.pose_actor_gpu(actor, ch, &layers, [salute, weight], model, look, &[], None);
    }
}
