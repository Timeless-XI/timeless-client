//! Seamless zoning (client/seamless.rs), ours: the zone across a border runs its own effects while it is drawn, so its
//! lamps' lights (kind 0x47 data lights) light its walls before the crossing, as they will after it. A second
//! Effects with the zone's library (a copy loaded with its preload) is ticked with the carried camera, and its own
//! EffectsGpu writes the lights into the zone across's light table. Nothing of it is drawn yet (its flames come next).

use super::seamless::{carry_camera, near};
use crate::fx::{Effects, lib::Library};
use glam::Vec3;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Across {
    fx: Option<Effects>,
    gpu: Option<crate::render::effects::EffectsGpu>,
    /// The zone whose library is running.
    zone: Option<u16>,
    /// The library for the zone being preloaded, until its preload is ready.
    pending: Option<(u16, Library)>,
    /// This frame's carried camera, once stepped (for the draw).
    cam: Option<crate::render::Camera>,
    /// Its lamps (Settings' Lamp Lights) and night (Settings' Night Lighting), from its own effects at this hour.
    lamps: super::lamps::Lamps,
    night: super::night::State,
}

/// Settings that shape the zone across's night as they do the zone you are in's.
pub struct NightCfg {
    pub night_lighting: bool,
    pub lamp_lights: bool,
}

impl Across {
    pub fn has_global(&self) -> bool {
        self.fx.as_ref().is_some_and(|f| f.has_global())
    }

    /// A preload's copy of its zone's library (and DAT 0's, the first time) is in.
    pub fn libs(
        &mut self,
        index: Option<std::sync::Arc<crate::dat::DatIndex>>,
        keys: Option<std::sync::Arc<crate::dat::zone::Keys>>,
        knock: Option<[[f32; 3]; 8]>,
        zone: u16,
        lib: Library,
        global: Option<Library>,
    ) {
        let fx = self.fx.get_or_insert_with(Effects::new);
        if let Some(k) = keys {
            fx.set_keys(k);
        }
        if let Some(t) = knock {
            fx.set_knock_table(t);
        }
        if let Some(i) = index {
            fx.set_index(i);
        }
        if let Some(g) = global {
            fx.set_global(g);
        }
        self.pending = Some((zone, lib));
    }

    /// The zone just crossed into runs its effects as the zone you are in now: this one stops until the next.
    /// Whether it was running there (its lights were lit across the border).
    pub fn crossed(&mut self, zone: u16) -> bool {
        let was = self.zone == Some(zone);
        if was {
            self.zone = None;
        }
        if self.pending.as_ref().is_some_and(|(z, _)| *z == zone) {
            self.pending = None;
        }
        was
    }

    /// Each frame after this zone's effects: the zone across's, ticked with the carried camera, their lights written
    /// into its renderer's light table. `f` is this zone's frame (its clock); `scene_fmt` the effects' target.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        zone: Option<u16>,
        pos: Vec3,
        preload: &mut Option<super::preload::Preload>,
        gpu: &crate::render::Gpu,
        encoder: &mut wgpu::CommandEncoder,
        camera: &crate::render::Camera,
        f: &crate::fx::Frame,
        scene_fmt: wgpu::TextureFormat,
        cfg: &NightCfg,
    ) {
        self.cam = None;
        super::seamless::set_across_night(None);
        let Some(zone) = zone else { return };
        let Some(border) = near(zone, pos, |b| b.draw) else { return };
        let Some((to, xf)) = border.from(zone) else { return };
        let Some(ready) = preload.as_mut().filter(|p| p.zone == to).and_then(|p| p.ready.as_mut()) else { return };
        let Some(fx) = self.fx.as_mut() else { return };
        if self.pending.as_ref().is_some_and(|(z, _)| *z == to)
            && let Some((_, lib)) = self.pending.take()
        {
            fx.load_zone(lib);
            fx.reg.light_keys = ready.data.3.light_keys.clone();
            (self.lamps, self.night) = Default::default();
            self.zone = Some(to);
            log::info!("seamless: zone {to}'s effects run across the border");
        }
        if self.zone != Some(to) {
            return;
        }
        let r = &mut ready.gpu.0;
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
        let (actors, places, contacts, entities, areas) =
            (HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
        let (hidden, drops, wades, doors) = (HashSet::new(), HashMap::new(), HashMap::new(), HashMap::new());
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
            ground: Some(&ready.data.1),
            bells: false,
            furniture: &[],
            ships: &[],
            model_hidden: &hidden,
            drops: &drops,
            wades: &wades,
            doors: &doors,
        };
        // What its border cut hides (Jeuno's own lamps past its tunnel mouth, over Rolanberry) isn't drawn.
        let eye = c.eye;
        fx.hide = border
            .seam_across(to)
            .map(|seam| -> Box<dyn Fn(Vec3) -> bool> { Box::new(move |p| super::seamless::hidden(&seam, p, eye)) });
        fx.tick(&af, &fa);
        fx.drop_requests();
        let eg = self.gpu.get_or_insert_with(|| crate::render::effects::EffectsGpu::new(gpu, scene_fmt));
        eg.set_lights(&r.lights);
        let b = r.light_boost;
        eg.set_light(
            r.lighting
                .as_ref()
                .map(|l| (l.dir, crate::render::boosted(l.diffuse, b), crate::render::boosted(l.ambient, b))),
        );
        eg.set_depth(None);
        // Its lamps and night, as the zone you are in's are made (client/mod.rs night_frame), for its renderer.
        let new_lamps = self.lamps.update(fx, Some(&ready.data.1), cfg.lamp_lights).is_some();
        let (outdoor, fixed) = r.lighting.map_or((false, false), |l| (l.sky.is_some(), l.fixed));
        self.night.sky = super::night::Sky {
            amount: super::night::amount(f.dayfrac * 1440.0),
            outdoor,
            fixed,
            lit: r.lighting.is_some(),
        };
        let scenery = self.night.frame(&super::night::Frame {
            on: cfg.night_lighting,
            own_light: false,
            dt: f.seconds,
            lamps: &self.lamps.list,
            glows: &self.lamps.glows,
            first: fx.reg.light_keys.len() as u32,
            new_lamps,
            mod_lights: &[],
            zones: &[],
            me: None,
            fires: &[],
        });
        if let Some((all, quiet)) = scenery.as_ref() {
            r.set_lamps(gpu, all, *quiet);
        }
        r.night = self.night.uniform(cfg.night_lighting);
        for (k, v) in self.night.scale.iter().enumerate().take(crate::render::LIGHTS) {
            r.slot_scale[k] = *v;
        }
        if let Some((lamps, placed)) = self.night.upload.take() {
            eg.set_lamps(gpu, &lamps, &placed);
        }
        super::seamless::set_across_night(Some(to));
        eg.update(gpu, encoder, fx, &af);
        self.cam = Some(c);
    }

    /// After this zone's effects: the zone across's (its flames, glows), drawn with the carried camera over the same
    /// colour and depth, so this zone's scenery in front hides them.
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
        let (Some(c), Some(fx), Some(eg)) = (self.cam.as_ref(), self.fx.as_ref(), self.gpu.as_mut()) else { return };
        eg.draw(
            gpu,
            encoder,
            target,
            None,
            fx,
            (c.proj(aspect), c.view(), c.eye),
            [crate::render::NEAR, crate::render::FAR],
            fog_color,
            fog,
        );
    }
}
