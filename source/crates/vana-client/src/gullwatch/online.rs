//! Aevora and the Everglass as regular network zones.
//! Scene construction stays on the loader thread. Only light and clock data
//! survive the upload. Identity, motion and progression belong to the world.
use super::*;
use crate::dat::zone::ZoneScene;

pub(crate) use super::refuge::room_eye;
pub(crate) const HALL: u16 = 300;
pub(crate) const CITY: u16 = 301;
const CIRCUIT: f32 = 75.;

/// Preserve the server's exact height at the two Tarutaru service desks.
/// Neither adjacent paths nor the floor under the boards gets special treatment.
pub(crate) fn market_platform(sent: Vec3) -> bool {
    const BOARDS: [Vec3; 2] = [vec3(-2., 0.61, -7.3), vec3(-5.5, 0.61, -5.15)];
    BOARDS.iter().any(|&at| sent.distance_squared(game(islands::MARKET + at)) < 0.01)
}

pub(crate) fn name(zone: u32) -> Option<&'static str> {
    match zone {
        300 => Some("Everglass Observatory"),
        301 => Some("Aevora"),
        _ => None,
    }
}

#[derive(Default)]
pub(crate) struct Visitor {
    ring: Ring,
    instrument: Option<Instrument>,
    invitation: Option<(u16, Vec3, std::time::Instant)>,
    optics: Option<(wgpu::TextureFormat, super::veil::Optics)>,
    pub port: u8,
    pub light: u8,
    pub answer: u8,
    pub garden: u8,
    pub(crate) court: super::court::Court,
}

// A single winding per approach. Hysteresis keeps the ring still when
// a visitor pauses or backs up to take a picture at the threshold.
#[derive(Default)]
struct Ring {
    start: Option<f32>,
    opening: bool,
}

impl Ring {
    fn angle(&mut self, now: f32, distance: f32) -> f32 {
        const SECONDS: f32 = 2.25;
        let elapsed = self.start.map_or(SECONDS, |t| now - t);
        if elapsed >= SECONDS && ((!self.opening && distance <= 9.) || (self.opening && distance >= 12.)) {
            self.start = Some(now);
            self.opening = !self.opening;
        }
        let x = self.start.map_or(1., |t| ((now - t) / SECONDS).clamp(0., 1.));
        let progress = x * x * (3. - 2. * x);
        1.971 * if self.opening { 1. - progress } else { progress }
    }
}

#[test]
fn ring_finishes_each_turn_even_if_the_player_stops_or_steps_back() {
    let mut ring = Ring::default();
    assert_eq!(ring.angle(0., 9.1), 1.971);
    assert_eq!(ring.angle(1., 9.), 1.971);
    let mid = ring.angle(2., 9.);
    assert!(mid > 0. && mid < 1.971);
    assert!(ring.angle(2.5, 15.) < mid);
    assert_eq!(ring.angle(3.3, 11.), 0.);
    assert_eq!(ring.angle(5., 12.), 0.);
    assert_eq!(ring.angle(7.5, 12.), 1.971);
}

struct Instrument {
    camera: render::Camera,
    origin: Vec3,
    expires: Option<std::time::Instant>,
}

impl Visitor {
    pub(crate) fn depart(&mut self) {
        self.court.clear();
        self.instrument = None;
        self.invitation = None;
        self.ring = Ring::default();
    }

    pub(crate) fn inspect(&mut self, zone: u16, pos: Vec3, message: &str) {
        if message == "AVV|1|Letter" && matches!(zone, 232 | 236 | 240) {
            self.invitation = Some((zone, pos, std::time::Instant::now()));
            return;
        }
        if zone != HALL || self.instrument.is_some() || !pos.is_finite() {
            return;
        }
        let (at, (eye, target), degrees) = match message {
            "AVV|1|Transit" => (study::TRANSIT, study::orbit(), 28_f32),
            "AVV|1|Atlas" => {
                let centre = study::TABLE + Vec3::Y * 1.32;
                (study::TABLE, (centre + vec3(-0.83, 2.07, 0.), centre), 42.)
            }
            "AVV|1|Relief" => {
                let base = gazetteer::stand();
                let centre = base + Vec3::Y * 1.12;
                let eye = centre + Vec3::Y * 3.06 - mesh::rad(scriptorium::AT) * 0.94;
                (base, (eye, centre), 52.)
            }
            _ => return,
        };
        if pos.distance_squared(game(at)) <= 7.1_f32.powi(2) {
            self.instrument = Some(Instrument {
                camera: render::Camera {
                    eye: game(eye),
                    target: game(target),
                    up: Vec3::NEG_Y,
                    fov_y: degrees.to_radians(),
                },
                origin: pos,
                expires: (message != "AVV|1|Transit")
                    .then(|| std::time::Instant::now() + std::time::Duration::from_secs(20)),
            });
        }
    }

    pub(crate) fn view(&self) -> Option<render::Camera> {
        self.instrument.as_ref().map(|v| v.camera)
    }

    pub(crate) fn dismiss(&mut self) -> bool {
        self.instrument.take().is_some()
    }

    pub(crate) fn check_view(&mut self, zone: u16, pos: Vec3, allowed: bool) {
        if let Some(v) = &self.instrument
            && (!allowed || zone != HALL || pos.distance_squared(v.origin) > 0.04 || v.expires.is_some_and(|end| std::time::Instant::now() >= end))
        {
            self.dismiss();
        }
    }

    // Use the ordinary single preload slot, never a second cache. In the
    // starting cities only a real invitation can request this large scene.
    pub(crate) fn destination(&self, zone: u16, pos: Vec3, held: Option<u16>) -> Option<u16> {
        let (to, centre, range) = match zone {
            HALL => (CITY, quartz::CROSSING, 25.),
            CITY => (HALL, vec3(0., 0., -46.9), 7.4),
            _ => {
                let (from, origin, since) = self.invitation?;
                if from != zone || since.elapsed().as_secs() >= 90 {
                    return None;
                }
                (HALL, origin, 11.5)
            }
        };
        // The library is just beyond the ring's normal retention radius.
        // There is only one onward destination from the Observatory.
        if zone == HALL && held == Some(CITY) { return Some(CITY); }
        let radius = if held == Some(to) { range + 6. } else { range };
        (pos.distance_squared(centre) < radius * radius).then_some(to)
    }

    // Draw into the real scene colour and test against the same depth as
    // the player. The client's antialiasing and UI run after this pass.
    pub(crate) fn refract(
        &mut self,
        gpu: &render::Gpu,
        encoder: &mut wgpu::CommandEncoder,
        scene: &wgpu::Texture,
        view: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        camera: &render::Camera,
        renderer: &render::ZoneRenderer,
    ) {
        let Some(area) = renderer.aevora.as_ref() else {
            self.optics = None;
            return;
        };
        let fmt = scene.format().remove_srgb_suffix();
        if self.optics.as_ref().is_none_or(|(cached, _)| *cached != fmt) {
            self.optics = Some((fmt, super::veil::Optics::new(gpu, fmt)));
        }
        let (_, lens) = self.optics.as_mut().unwrap();
        lens.add(
            gpu,
            encoder,
            scene,
            view,
            depth,
            camera,
            renderer.night[1],
            renderer.night[2],
            renderer.night[0],
            false,
            &area.sources,
            area.sources.core,
            &[[0.; 4]; 156],
            renderer.vp_override,
        );
    }

    pub(crate) fn receive<'a>(&mut self, zone: u16, text: &'a str) -> Option<((f32, f32), &'a str)> {
        let mut fields = text.strip_prefix("AV2|")?.split('|');
        let port = fields.next()?.parse::<u8>().ok()?;
        let step = fields.next()?.parse::<u8>().ok()?;
        let garden = fields.next()?.parse::<u8>().ok()?;
        let destination = fields.next()?.parse::<u16>().ok()?;
        let x = fields.next()?.parse::<f32>().ok()?;
        let z = fields.next()?.parse::<f32>().ok()?;
        let hint = fields.next()?;
        if !matches!(zone, HALL | CITY)
            || zone != destination
            || !(1..=3).contains(&port)
            || step > 6
            || garden > 3
            || fields.next().is_some()
            || !x.is_finite()
            || !z.is_finite()
            || x.abs() > 70.
            || (z + if zone == HALL { 630. } else { 0. }).abs() > 70.
            || hint.is_empty()
            || hint.len() > 150
            || hint.chars().any(char::is_control)
        {
            return None;
        }
        self.port = port;
        self.light = step.min(5);
        self.answer = step.saturating_sub(4);
        self.garden = garden;
        Some(((x, z), hint))
    }
}

pub(crate) struct District {
    hall: bool,
    sources: super::mesh::Walk,
    lamps: Vec<(Vec3, f32)>,
    wheels: Vec<(Vec3, Vec3, f32)>,
    pools: Vec<Vec3>,
}

pub(crate) fn load(index: &dat::DatIndex, zone: u16) -> Result<(ZoneScene, Arc<District>)> {
    let start = std::time::Instant::now();
    let hall = zone == HALL;
    let (scene, walk) = islands::district(index, Some(hall))?;
    let same = |p: Vec3| (p.z < -300.) == hall;
    anyhow::ensure!(
        !scene.meshes.is_empty() && scene.meshes.len() == scene.placements.len(),
        "Invalid Aevora geometry"
    );
    let mut sources =
        super::mesh::Walk { core: walk.core, lamps: walk.lamps, chimneys: walk.chimneys, ..Default::default() };
    sources.lamps.retain(|(p, _)| same(*p));
    sources.chimneys.retain(|(p, _)| same(*p));
    let lamps = sources.lamps.iter().map(|&(p, k)| (game(p), k)).collect();
    let pools = state::cast().iter().skip(1).take(8).map(|a| game(a.0)).collect();
    let wheels = walk.wheels;
    log::info!(
        "Aevora: zone {} prepared {} meshes, {} triangles in {:.2}s",
        zone,
        scene.meshes.len(),
        scene.meshes.iter().map(|m| m.models[0].indices.len() / 3).sum::<usize>(),
        start.elapsed().as_secs_f32()
    );
    Ok((scene, Arc::new(District { hall, sources, lamps, wheels, pools })))
}

impl District {
    pub(crate) fn light(&self, r: &mut render::ZoneRenderer, eye: Vec3, player: Vec3, t: f32, visitor: &mut Visitor) {
        let day = hearth::clock_hands();
        // Smooth dawn and dusk from the same Vana'diel clock as the quay dial.
        let sun = -(day * (std::f32::consts::TAU / 3456.)).cos();
        let twilight = (1. - sun.abs() * 3.2).max(0.);
        let night = (0.5 - sun * 2.4).clamp(0., 1.);
        let (dusk, dark) = if self.hall { (0.17, 0.88) } else { (twilight * 0.88, night * 0.92) };
        let mut light = weather(dusk, dark);
        if self.hall {
            light.dir = -vec3(-0.616, -0.724, 0.33).normalize();
            light.diffuse = vec3(0.486, 0.518, 0.589);
            light.ambient = vec3(0.299, 0.323, 0.374);
            light.actor_ambient = light.ambient + Vec3::splat(0.207);
            light.actor_dir = light.dir;
            light.actor_diffuse = light.diffuse;
            light.two = [light.dir, light.diffuse, Vec3::ZERO, Vec3::ZERO];
        }
        let lit = visitor.light >= 4;
        let planted = visitor.garden > 0;
        r.now = t;
        r.lighting = Some(light);
        r.soft_skin = true;
        r.night = [dusk, t, dark, 32. + (day - 15.5).rem_euclid(CIRCUIT) * (std::f32::consts::TAU / CIRCUIT)];
        r.weather = [lit as u8 as f32, planted as u8 as f32, visitor.answer as f32, 0.];
        let slots = &mut r.slot_scale;
        slots.fill(0.);
        slots[128] = hearth::phase();
        // The thread and the stray grains both use slot 32.y. Keep flowing
        // during the Turning without changing their number or their size.
        slots[129] = t * 0.60;
        slots[137] = t * 0.62;
        if !self.hall {
            visitor.court.stage(slots);
        }
        let clock = refuge::dial();
        slots[173..176].copy_from_slice(&[clock.x, clock.z, day]);
        if self.hall {
            let p = (1..=12)
                .map(|i| game(everglass::vessel(i).0.with_y(0.)))
                .min_by(|a, b| a.distance_squared(player).total_cmp(&b.distance_squared(player)))
                .unwrap();
            let proximity = ((4.07 - p.distance(player)) * 0.731).clamp(0., 1.);
            slots[176..180].copy_from_slice(&p.extend(proximity).to_array());
        }
        for i in 0..2 {
            slots[192 + i * 4..196 + i * 4].copy_from_slice(&game(gulls::neck(i)).extend(0.).to_array());
        }
        let gate = mesh::flat(player).distance(mesh::flat(quartz::CROSSING));
        if self.hall {
            slots[202] = visitor.ring.angle(t, gate);
        } else {
            visitor.ring = Ring::default();
        }
        // The bed blooms now. The stitched flower on Tem's pouch is for the next visit.
        slots[203] = visitor.port as f32 + ((visitor.garden >= 2) as u8 as f32) / 16.;
        slots[132..135].copy_from_slice(&game(islands::PASTURE + vec3(4., 8.3, -3.07)).to_array());
        let mut near = [(f32::INFINITY, Vec3::ZERO, 0.); 12];
        for &(p, k) in &self.lamps {
            let d = p.distance_squared(eye);
            if d >= 38. * 38. || d >= near[11].0 {
                continue;
            }
            let i = near.partition_point(|a| a.0 <= d);
            near.copy_within(i..11, i + 1);
            near[i] = (d, p, k);
        }
        for (slot, (d, p, k)) in slots.chunks_exact_mut(4).take(12).zip(near) {
            if !d.is_finite() {
                break;
            }
            let k = if k == 0. && lit { 5.5 } else { k };
            slot.copy_from_slice(&p.extend(k).to_array());
        }
        for (i, &p) in self.pools.iter().enumerate() {
            let at = if i < 3 { 48 + i * 4 } else { 152 + (i - 3) * 4 };
            slots[at..at + 4].copy_from_slice(&p.extend(1.).to_array());
        }
        for (slot, &(pivot, axis, rate)) in slots[64..128].chunks_exact_mut(8).zip(&self.wheels) {
            let (sin, cos) = (t * rate).sin_cos();
            slot[..4].copy_from_slice(&pivot.extend(cos).to_array());
            slot[4..].copy_from_slice(&axis.extend(sin).to_array());
        }
    }
}
