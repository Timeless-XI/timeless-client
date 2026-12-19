//! Seamless zoning (client/seamless.rs), ours: the zone across a border runs its own effects while it is drawn, so its
//! lamps' lights (kind 0x47 data lights) light its walls before the crossing, as they will after it, and its flames
//! and glows are drawn there. A second Effects with the zone's library (a copy loaded with its preload) is ticked with
//! the carried camera, and its own EffectsGpu writes the lights into the zone across's light table.
//!
//! Two slots, one per zone of the border: the zone across's, and a warm copy of the zone you are in (ticked, not
//! drawn). At a crossing the two trade places with nothing restarted: the zone just left goes on as the zone across
//! from its warm copy (its lanterns went out and came back slowly when its effects started over after the crossing),
//! and the copy of the zone crossed into cross-fades out over fx::SEAM_SECS as the zone's own effects fade in.

use super::seamless::{carry_camera, visible_border};
use crate::fx::{lib::Library, Effects};
use glam::{Mat4, Vec3};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

struct Slot {
    zone: u16,
    fx: Effects,
    gpu: Option<crate::render::effects::EffectsGpu>,
    /// Its lamps (Settings' Lamp Lights) and night (Settings' Night Lighting), from its own effects at this hour.
    lamps: super::lamps::Lamps,
    night: super::night::State,
    /// When its effects started (the first seconds, before its lamps are scanned, the levels and lamps its renderer
    /// already has stay).
    started: Instant,
    /// When it became the zone you are in (a crossing): it fades out over fx::SEAM_SECS, then runs warm, undrawn.
    home_at: Option<Instant>,
    /// This frame's camera (carried for the zone across), when it is drawn.
    cam: Option<crate::render::Camera>,
    /// Since when it has been the zone across (None while the warm copy of the zone you are in).
    across_since: Option<Instant>,
}

#[derive(Default)]
pub struct Across {
    slots: Vec<Slot>,
    /// Libraries in, for a slot not made yet: (zone, its library, DAT 0's).
    pending: Vec<(u16, Library, Option<Library>)>,
    keys: Option<std::sync::Arc<crate::dat::zone::Keys>>,
    knock: Option<[[f32; 3]; 8]>,
    index: Option<std::sync::Arc<crate::dat::DatIndex>>,
    /// The zone you are in, near a border, with no copy yet: its library is to be loaded (take_want).
    want: Option<u16>,
    asked: HashSet<u16>,
    /// The warm copy's lights go here (not into the zone you are in's table) while it isn't fading.
    dummy: Option<wgpu::Buffer>,
}

/// Settings that shape the zone across's night as they do the zone you are in's.
pub struct NightCfg {
    pub night_lighting: bool,
    pub lamp_lights: bool,
    pub own_light: bool,
    /// The player's own light as the zone you are in has it now (eased 0..1): the zone across starts from it.
    pub own_level: f32,
}

/// What the zone you are in lends its warm copy: its renderer (light, clip, light table) and ground.
pub struct Home<'a> {
    pub renderer: &'a crate::render::ZoneRenderer,
    // Both cameras share this frame's projection and screen-space depth.
    pub depth: (&'a wgpu::TextureView, Mat4),
    pub ground: Option<&'a super::ground::Ground>,
    pub light_keys: &'a [u32],
    pub lamp_lights: bool,
}

impl Across {
    /// Every copy loads DAT 0's library of its own.
    pub fn has_global(&self) -> bool {
        false
    }

    /// A copy of a zone's library (and DAT 0's) is in.
    pub fn libs(&mut self, index: Option<std::sync::Arc<crate::dat::DatIndex>>, keys: Option<std::sync::Arc<crate::dat::zone::Keys>>, knock: Option<[[f32; 3]; 8]>, zone: u16, lib: Library, global: Option<Library>) {
        if keys.is_some() {
            self.keys = keys;
        }
        if knock.is_some() {
            self.knock = knock;
        }
        if index.is_some() {
            self.index = index;
        }
        if self.slots.iter().any(|s| s.zone == zone) {
            return;
        }
        self.pending.retain(|(z, ..)| *z != zone);
        self.pending.push((zone, lib, global));
    }

    /// The zone you are in, near a border with no copy of it running: ask for its library once.
    pub fn take_want(&mut self) -> Option<u16> {
        let z = self.want.take()?;
        self.asked.insert(z).then_some(z)
    }

    /// The zone just crossed into: its copy (if any) fades out as the zone's own effects come on. Whether it was
    /// running (lit from across).
    pub fn crossed(&mut self, zone: u16) -> bool {
        let mut was = false;
        for s in self.slots.iter_mut() {
            if s.zone == zone {
                s.home_at = Some(Instant::now());
                was = true;
            } else {
                s.home_at = None;
            }
        }
        was
    }

    pub(super) fn arrival_lamps(&self, zone: u16, keys: &[u32]) -> Option<super::lamps::Lamps> {
        // Only carry slots from the renderer just seen across this crossing.
        self.slots.iter().find(|s| {
            s.zone == zone && s.across_since.is_some() && s.fx.reg.light_keys.as_slice() == keys
                && !s.lamps.glows.is_empty()
        }).map(|s| s.lamps.on_arrival())
    }

    fn make_slot(&mut self, zone: u16, light_keys: &[u32]) -> bool {
        let Some(i) = self.pending.iter().position(|(z, ..)| *z == zone) else { return false };
        let (_, lib, global) = self.pending.remove(i);
        let mut fx = Effects::new();
        if let Some(k) = &self.keys {
            fx.set_keys(k.clone());
        }
        if let Some(t) = self.knock {
            fx.set_knock_table(t);
        }
        if let Some(ix) = &self.index {
            fx.set_index(ix.clone());
        }
        if let Some(g) = global {
            fx.set_global(g);
        }
        fx.load_zone(lib);
        fx.reg.light_keys = light_keys.to_vec();
        self.slots.push(Slot {
            zone,
            fx,
            gpu: None,
            lamps: Default::default(),
            night: Default::default(),
            started: Instant::now(),
            home_at: None,
            cam: None,
            across_since: None,
        });
        log::info!("seamless: zone {zone}'s effects run beside it");
        true
    }

    /// Each frame after this zone's effects: the zone across's, ticked with the carried camera, their lights written
    /// into its renderer's light table, and the warm copy of the zone you are in. `f` is this zone's frame (its
    /// clock); `scene_fmt` the effects' target.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        zone: Option<u16>,
        pos: Vec3,
        preload: &mut Option<super::preload::Preload>,
        back: &mut Option<(u16, crate::render::ZoneRenderer)>,
        back_ground: Option<&(u16, super::ground::Ground)>,
        home: Home,
        gpu: &crate::render::Gpu,
        encoder: &mut wgpu::CommandEncoder,
        camera: &crate::render::Camera,
        f: &crate::fx::Frame,
        scene_fmt: wgpu::TextureFormat,
        cfg: &NightCfg,
    ) {
        for s in self.slots.iter_mut() {
            s.cam = None;
        }
        super::seamless::set_across_night(None);
        super::seamless::own_light_want(true, false);
        let Some(zone) = zone else {
            self.slots.clear();
            return;
        };
        let Some(border) = visible_border(zone, pos) else {
            self.slots.clear();
            return;
        };
        let Some((to, xf)) = border.from(zone) else { return };
        // Only the border's two zones keep a copy.
        self.slots.retain(|s| s.zone == zone || s.zone == to);
        self.pending.retain(|(z, ..)| *z == zone || *z == to);
        if !self.slots.iter().any(|s| s.zone == zone) && !self.pending.iter().any(|(z, ..)| *z == zone) {
            self.want = Some(zone);
        }
        // The zone across: its preload's renderer and ground once ready, else the zone just left's, kept.
        let ready = preload.as_mut().filter(|p| p.zone == to).and_then(|p| p.ready.as_mut());
        if !self.slots.iter().any(|s| s.zone == to) {
            match ready.as_ref() {
                Some(r) => {
                    let keys = r.data.3.light_keys.clone();
                    self.make_slot(to, &keys);
                }
                None => {}
            }
        }
        if !self.slots.iter().any(|s| s.zone == zone) {
            self.make_slot(zone, home.light_keys);
        }
        let (r, ground): (&mut crate::render::ZoneRenderer, Option<&super::ground::Ground>) = match (ready, back.as_mut()) {
            (Some(rd), _) => (&mut rd.gpu.0, Some(&rd.data.1)),
            (None, Some((z, r))) if *z == to => (r, back_ground.filter(|(bz, _)| *bz == to).map(|(_, g)| g)),
            _ => {
                self.step_home(zone, home, gpu, encoder, camera, f, scene_fmt);
                return;
            }
        };
        if let Some(i) = self.slots.iter().position(|s| s.zone == to) {
            let s = &mut self.slots[i];
            s.home_at = None;
            step_across(s, to, xf, pos, border, r, ground, gpu, encoder, camera, f, scene_fmt, cfg, home.depth);
        }
        self.step_home(zone, home, gpu, encoder, camera, f, scene_fmt);
    }

    /// The warm copy of the zone you are in: ticked with the real camera; while it fades out after a crossing its
    /// lights still go into the zone's table (the zone's own effects only coming on) and it is drawn, fading.
    #[allow(clippy::too_many_arguments)]
    fn step_home(
        &mut self,
        zone: u16,
        home: Home,
        gpu: &crate::render::Gpu,
        encoder: &mut wgpu::CommandEncoder,
        camera: &crate::render::Camera,
        f: &crate::fx::Frame,
        scene_fmt: wgpu::TextureFormat,
    ) {
        let Some(i) = self.slots.iter().position(|s| s.zone == zone) else { return };
        let r = home.renderer;
        let size = r.lights.size();
        if self.dummy.as_ref().is_none_or(|d| d.size() != size) {
            self.dummy = Some(gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("seamless warm copy lights"),
                size,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }));
        }
        let s = &mut self.slots[i];
        let fading = s.home_at.map(|t| t.elapsed().as_secs_f32() / crate::fx::SEAM_SECS).filter(|t| *t < 1.0);
        let view = camera.view();
        let mut view_rot = view;
        view_rot.w_axis = glam::Vec4::W;
        let af = crate::fx::Frame {
            view,
            view_rot,
            eye: camera.eye,
            draw_distance: if r.clip[0] > 0.0 { r.clip[0] } else { 2000.0 },
            area_light: r.lighting.map_or(Vec3::ONE, |l| l.area),
            ..*f
        };
        let eye = camera.eye;
        let cut = r.seam;
        s.fx.hide = Some(Box::new(move |p| {
            super::seamless::past_own_line(zone, p)
                || cut.as_ref().is_some_and(|seam| super::seamless::hidden(seam, p, eye))
        }));
        s.fx.own_face = super::seamless::own_face(zone, eye);
        s.fx.guest_gate = None;
        // Hidden but for the fade (the zone's own effects drawn in its place).
        s.fx.seam_fade = fading.map_or(1.0, |t| t * t * (3.0 - 2.0 * t));
        // Just come from being the zone across: its lamp and placed-light copy (its Lamp Lights, the player's own
        // light carried there) goes, or its EffectsGpu kept writing them into this zone's table while it faded out
        // over the zone's own (the player's own light gone for the 4 s after each crossing, then back at once).
        let was_across = s.across_since.take().is_some();
        if was_across && let Some(eg) = s.gpu.as_mut() {
            eg.set_lamps(gpu, &[], &[]);
        }
        tick(&mut s.fx, &af, home.ground);
        // Its lamps scanned all along, ready for when it is the zone across.
        s.lamps.update(&mut s.fx, home.ground, home.lamp_lights);
        let eg = s.gpu.get_or_insert_with(|| crate::render::effects::EffectsGpu::new(gpu, scene_fmt));
        match (fading, self.dummy.as_ref()) {
            (Some(_), _) | (None, None) => eg.set_lights(&r.lights),
            (None, Some(d)) => eg.set_lights(d),
        }
        let b = r.light_boost;
        eg.set_light(
            r.lighting
                .as_ref()
                .map(|l| (l.dir, crate::render::boosted(l.diffuse, b), crate::render::boosted(l.ambient, b))),
        );
        eg.set_depth(Some(home.depth));
        eg.update(gpu, encoder, &mut s.fx, &af);
        if fading.is_some() {
            s.cam = Some(*camera);
        }
    }

    /// After this zone's effects: the zone across's (its flames, glows), drawn with the carried camera over the same
    /// colour and depth, so this zone's scenery in front hides them; and the warm copy while it fades.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &crate::render::Gpu,
        encoder: &mut wgpu::CommandEncoder,
        target: (&wgpu::TextureView, &wgpu::TextureView, [u32; 2]),
        aspect: f32,
        fog_color: [f32; 3],
        fog: [f32; 2],
    ) {
        for s in self.slots.iter_mut() {
            let (Some(c), Some(eg)) = (s.cam.as_ref(), s.gpu.as_mut()) else { continue };
            eg.draw(
                gpu,
                encoder,
                target,
                None,
                &s.fx,
                (c.proj(aspect), c.view(), c.eye),
                [crate::render::NEAR, crate::render::FAR],
                fog_color,
                fog,
            );
        }
    }
}

/// One tick of a copy's effects with no actors of its own.
fn tick(fx: &mut Effects, af: &crate::fx::Frame, ground: Option<&super::ground::Ground>) {
    let (actors, places, contacts, entities, areas) =
        (HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
    let (hidden, drops, wades, doors) = (HashSet::new(), HashMap::new(), HashMap::new(), HashMap::new());
    let own_fx = HashSet::new();
    let fa = super::FxActors {
        actors: &actors,
        places: &places,
        contacts: &contacts,
        entities: &entities,
        me: 0,
        me_moving: false,
        me_strafe: 0,
        pet: 0,
        party: Vec::new(),
        my_index: 0,
        areas: &areas,
        ground,
        bells: false,
        furniture: &[],
        ships: &[],
        model_hidden: &hidden,
        own_fx: &own_fx,
        drops: &drops,
        wades: &wades,
        doors: &doors,
    };
    fx.tick(af, &fa);
    fx.drop_requests();
}

/// The zone across's copy: ticked with the carried camera, its lights into its renderer's table, its lamps and
/// night onto its renderer.
#[allow(clippy::too_many_arguments)]
fn step_across(
    s: &mut Slot,
    to: u16,
    xf: Mat4,
    pos: Vec3,
    border: &super::seamless::Border,
    r: &mut crate::render::ZoneRenderer,
    ground: Option<&super::ground::Ground>,
    gpu: &crate::render::Gpu,
    encoder: &mut wgpu::CommandEncoder,
    camera: &crate::render::Camera,
    f: &crate::fx::Frame,
    scene_fmt: wgpu::TextureFormat,
    cfg: &NightCfg,
    depth: (&wgpu::TextureView, Mat4),
) {
    let c = carry_camera(camera, xf);
    let view = c.view();
    let mut view_rot = view;
    view_rot.w_axis = glam::Vec4::W;
    let af = crate::fx::Frame {
        view,
        view_rot,
        eye: c.eye,
        draw_distance: if r.clip[0] > 0.0 { r.clip[0] } else { 2000.0 },
        area_light: r.lighting.map_or(Vec3::ONE, |l| l.area),
        ..*f
    };
    // What its border cut hides (Jeuno's own lamps past its tunnel mouth, over Rolanberry) isn't drawn.
    let eye = c.eye;
    s.fx.hide = r.seam.or_else(|| border.seam_across(to)).map(|seam| -> Box<dyn Fn(Vec3) -> bool> {
        Box::new(move |p| super::seamless::hidden(&seam, p, eye) || super::seamless::past_own_line(to, p))
    });
    // The carried eye can be far outside the destination's approach.
    // Always clip its lamps at the same active gate as the geometry.
    s.fx.own_face = if border.cross_at_line {
        border.face(to).map(|(n, c)| (n, c, 60.0))
    } else {
        super::seamless::own_face(to, eye)
    };
    // A gate light may originate inside the opening, yet its sprite can
    // span the entire sky. Clip the visible rays as well as the emitter.
    s.fx.guest_gate = match border.a_line.as_str() {
        "z6e0" | "z6e2" | "z6i0" | "z6f6" | "z6f2" | "z6f8" | "z6i4" => {
            border.portal(to).map(|p| [p.half_width, p.top - p.centre.y, p.bottom - p.centre.y])
        }
        _ => None,
    };
    s.fx.seam_fade = 0.0;
    tick(&mut s.fx, &af, ground);
    let eg = s.gpu.get_or_insert_with(|| crate::render::effects::EffectsGpu::new(gpu, scene_fmt));
    eg.set_lights(&r.lights);
    let b = r.light_boost;
    eg.set_light(
        r.lighting
            .as_ref()
            .map(|l| (l.dir, crate::render::boosted(l.diffuse, b), crate::render::boosted(l.ambient, b))),
    );
    eg.set_depth(Some(depth));
    // Its lamps and night, as the zone you are in's are made (client/mod.rs night_frame), for its renderer.
    let new_lamps = s.lamps.update(&mut s.fx, ground, cfg.lamp_lights).is_some();
    let (outdoor, fixed) = r.lighting.map_or((false, false), |l| (l.sky.is_some(), l.fixed));
    s.night.sky = super::night::Sky {
        amount: super::night::amount(f.dayfrac * 1440.0),
        outdoor,
        fixed,
        lit: r.lighting.is_some(),
    };
    // Ours: its lamps and glows past its line (on this zone's side: East Sarutabaruta's tunnel runs on into
    // Windurst Woods' town with lanterns along it) give no light or halo here (a ghost tunnel of glows at night).
    let shown = |p: Vec3| !super::seamless::past_own_line(to, p);
    let lamps: Vec<_> = s.lamps.list.iter().filter(|l| shown(l.pos)).cloned().collect();
    let glows: Vec<_> = s.lamps.glows.iter().filter(|g| shown(g.pos)).cloned().collect();
    super::seamless::share_glows(to, &glows);
    let shared: Vec<(super::night::Light, bool)> =
        super::seamless::shared_lights(to, xf.transform_point3(pos)).into_iter().map(|l| (l, false)).collect();
    // Ours: the player's own light, carried into its coordinates, when either side wants it (night.rs). A copy
    // that has run only warm starts its own light from this zone's.
    if s.across_since.is_none() {
        s.across_since = Some(Instant::now());
        s.night.own = cfg.own_level;
        // Its renderer's lamps were placed by the zone you were in (its own slot numbers).
        r.forget_lamp_places();
    }
    s.night.carried = super::seamless::own_light_want(true, s.night.wants_own());
    let me = xf.transform_point3(pos);
    let scenery = s.night.frame(&super::night::Frame {
        on: cfg.night_lighting,
        own_light: cfg.own_light,
        dt: f.seconds,
        lamps: &lamps,
        glows: &glows,
        first: s.fx.reg.light_keys.len() as u32,
        new_lamps,
        mod_lights: &shared,
        zones: &[],
        me: Some(me),
        fires: &[],
    });
    // Its first seconds, before its lamps are scanned: what its renderer has stays (as client/mod.rs does for the
    // zone you are in just after a crossing).
    let fresh = s.started.elapsed().as_secs_f32() < 3.0 && s.lamps.list.is_empty();
    if let Some((all, quiet)) = scenery.as_ref().filter(|_| !fresh) {
        r.set_lamps(gpu, all, *quiet);
    }
    r.night = s.night.uniform(cfg.night_lighting);
    let own = (cfg.night_lighting && cfg.own_light).then_some((me, s.night.own));
    r.border_lights = super::seamless::border_lights(to, me, &glows, own);
    r.own_light = own.filter(|(_, k)| *k > 0.01).map(|(m, k)| super::seamless::own_light_of(m, k));
    if !fresh {
        for (k, v) in s.night.scale.iter().enumerate().take(crate::render::LIGHTS) {
            r.slot_scale[k] = *v;
        }
    }
    if let Some((lamps, placed)) = s.night.upload.take().filter(|_| !fresh) {
        eg.set_lamps(gpu, &lamps, &placed);
    }
    super::seamless::set_across_night(Some(to));
    eg.update(gpu, encoder, &mut s.fx, &af);
    s.cam = Some(c);
}
