"""Hooks for the Vanity Mirror and shared looks (client/timeless/mirror.rs, lookcode.rs, modern/tlmirror.rs) and the
developer-only /look, applied to a client source tree by string anchors. Safe to run twice.

    python3 apply_mirror.py <crates/vana-client/src>
"""
import re, sys, os

ROOT = sys.argv[1]
NEW_REPROJECT = '    pub fn reproject(\n        &mut self,\n        gpu: &Gpu,\n        encoder: &mut wgpu::CommandEncoder,\n        fx: &Effects,\n        f: &Frame,\n        view: Mat4,\n        eye: glam::Vec3,\n        depth: Option<(&wgpu::TextureView, Mat4)>,\n    ) {\n        if self.count == 0 || self.update_group.is_none() {\n            return;\n        }\n        let [b90, d10, d50, c10] = view_set(view);\n        let m = |x: Mat4| x.to_cols_array_2d();\n        // Op 0x53\'s occlusion test against this view\'s own depth (the reflection\'s), or the frame\'s.\n        let (proj, test) = match depth {\n            Some((_, p)) => (p, true),\n            None => (self.depth.as_ref().map_or(Mat4::IDENTITY, |d| d.1), self.depth.is_some()),\n        };\n        let p = Params {\n            time: [0.0, 0.0, f.dayfrac, self.count as f32],\n            view: m(view),\n            view_rot: m(b90),\n            d10: m(d10),\n            d50: m(d50),\n            c10: m(c10),\n            inv_view_rot: m(b90.inverse()),\n            eye: [eye.x, eye.y, eye.z, 1.0],\n            extra: [f.moon_phase as f32, f.weekday as f32, fx.weather_density, 0.0],\n            area: [f.area_light.x, f.area_light.y, f.area_light.z, 0.0],\n            light: self.light.map_or([0.0; 4], |(d, _, _)| [d.x, d.y, d.z, 1.0]),\n            proj: m(proj),\n            screen: [f.focal, if test { 1.0 } else { 0.0 }, 0.0, 0.0],\n        };\n        gpu.queue.put(&self.params, 0, bytemuck::bytes_of(&p));\n        let own = depth.map(|(dv, _)| {\n            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {\n                label: Some("effects reproject"),\n                layout: &self.update_layout,\n                entries: &[\n                    wgpu::BindGroupEntry { binding: 0, resource: self.params.as_entire_binding() },\n                    wgpu::BindGroupEntry { binding: 1, resource: self.elems.as_entire_binding() },\n                    wgpu::BindGroupEntry { binding: 2, resource: self.ops.0.as_entire_binding() },\n                    wgpu::BindGroupEntry { binding: 3, resource: self.keys.0.as_entire_binding() },\n                    wgpu::BindGroupEntry { binding: 4, resource: self.key_desc.0.as_entire_binding() },\n                    wgpu::BindGroupEntry { binding: 5, resource: self.slots.0.as_entire_binding() },\n                    wgpu::BindGroupEntry { binding: 6, resource: self.outs.as_entire_binding() },\n                    wgpu::BindGroupEntry { binding: 7, resource: self.back.as_entire_binding() },\n                    wgpu::BindGroupEntry { binding: 8, resource: self.paths.0.as_entire_binding() },\n                    wgpu::BindGroupEntry { binding: 9, resource: self.lights.as_entire_binding() },\n                    wgpu::BindGroupEntry { binding: 10, resource: wgpu::BindingResource::TextureView(dv) },\n                ],\n            })\n        });\n        let mut pass =\n            encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("effects reproject"), timestamp_writes: None });\n        pass.set_pipeline(&self.update);\n        pass.set_bind_group(0, own.as_ref().or(self.update_group.as_ref()).unwrap(), &[]);\n        pass.dispatch_workgroups(self.count.div_ceil(64), 1, 1);\n    }\n'
done, skipped = [], []


def edit(rel, anchor, new, *, after=True, replace=False, once=True, marker=None):
    p = os.path.join(ROOT, rel)
    s = open(p, encoding='utf-8').read()
    key = marker or new.strip().splitlines()[0]
    if key in s:
        skipped.append(f'{rel}: {key[:60]}')
        return
    n = s.count(anchor)
    if n == 0 or (once and n != 1):
        raise SystemExit(f'{rel}: anchor found {n} times: {anchor[:80]!r}')
    if replace:
        s = s.replace(anchor, new)
    else:
        s = s.replace(anchor, anchor + new if after else new + anchor)
    open(p, 'w', encoding='utf-8').write(s)
    done.append(f'{rel}: {key[:60]}')


# ---------------------------------------------------------------- modules
edit('client/timeless/mod.rs', 'pub mod looks;\n', 'pub mod lookcode;\npub mod mirror;\n')
edit('client/modern/mod.rs', 'mod tllooks;\n', 'mod tlmirror;\n')
edit('client/mod.rs', 'pub(crate) use timeless::aquarium;\n',
     '// Timeless XI: the Vanity Mirror\'s item, for the item and furniture tables (dat/items.rs, dat/furniture.rs).\n'
     'pub(crate) use timeless::mirror::{FURN as MIRROR_FURN, ITEM as MIRROR_ITEM, icon_record as mirror_icon};\n',
     marker='pub(crate) use timeless::mirror::{FURN as MIRROR_FURN')

# ---------------------------------------------------------------- the world
edit('client/mod.rs', '    looks: timeless::looks::Looks,\n',
     '    /// Timeless XI: the Vanity Mirror and everyone\'s custom looks (timeless/mirror.rs).\n'
     '    tl_mirror: timeless::mirror::Mirror,\n')
p = os.path.join(ROOT, 'client/mod.rs'); s = open(p, encoding='utf-8').read()
m = re.search(r'\n(\s+)looks: Default::default\(\),\n', s)
if 'tl_mirror: Default::default(),' not in s:
    assert m and len(re.findall(r'\n\s+looks: Default::default\(\),\n', s)) == 1, 'looks initializer'
    ind = m.group(1)
    s = s.replace(m.group(0), m.group(0) + f'{ind}tl_mirror: Default::default(),\n')
    open(p, 'w', encoding='utf-8').write(s); done.append('client/mod.rs: tl_mirror initializer')

# the server's LK1 lines, before the log
edit('client/mod.rs', '''                NetEvent::Chat { kind, attr, data, from, text } => {
''', '''                    // Timeless XI: shared looks and the Vanity Mirror's answers (timeless/mirror.rs), kept out of the log.
                    if kind == timeless::mirror::KIND && text.starts_with(timeless::mirror::MARK) {
                        timeless::mirror::line(world, &text);
                        continue;
                    }
''')
edit('client/mod.rs', '        timeless::angler::tick(world, dt);\n', '        timeless::mirror::tick(world);\n')

# other characters' models with their looks, and reloaded when a look arrives
edit('client/mod.rs',
     'Source::Pc(if id == world.my_id { timeless::looks::try_on(&world.looks, l) } else { l })',
     'Source::Pc(if id == world.my_id { timeless::looks::try_on(&world.looks, l) } else { timeless::mirror::try_on_other(&world.tl_mirror, id, l) })',
     replace=True, marker='timeless::mirror::try_on_other(&world.tl_mirror, id, l)')
edit('client/mod.rs', '''            if let Some(l) = world.look_base.get(&world.my_id) {
                looks.push((world.my_id, Source::Pc(*l)));
            }
        }
''', '''        // Timeless XI: other characters whose look arrived or changed (timeless/mirror.rs): their model again.
        for id in std::mem::take(&mut world.tl_mirror.reload) {
            if let Some(l) = world.look_base.get(&id) {
                looks.push((id, Source::Pc(*l)));
            }
        }
''')
edit('client/mod.rs', '    timeless::looks::apply(&gfx.gpu, w, r);\n',
     '    // Timeless XI: everyone else\'s custom look (timeless/mirror.rs).\n    timeless::mirror::apply_others(&gfx.gpu, w, r);\n')

# Change Look holds the walk
edit('client/mod.rs', '''        if resting || move_locked {
            (ax, ay) = (0.0, 0.0);
        }
''', '''        // Timeless XI: the Vanity Mirror's prompt and Change Look hold the walk (timeless/mirror.rs).
        if timeless::mirror::holds_movement(world) {
            (ax, ay) = (0.0, 0.0);
        }
''')

# the mirror's NPC is the client's, like the Mog House door
edit('client/mod.rs', 'if let Some(e) = world.entities.get(&id).filter(|e| e.door != 0 || id == myroom::DOOR_ID) {',
     'if let Some(e) = world.entities.get(&id).filter(|e| e.door != 0 || id == myroom::DOOR_ID || id == timeless::mirror::ID) {',
     replace=True, marker='id == myroom::DOOR_ID || id == timeless::mirror::ID) {')
edit('client/mod.rs', ".filter(|(id, e)| (e.door != 0 || **id == myroom::DOOR_ID) && target::mouse_candidate(world, &hidden, **id))",
     ".filter(|(id, e)| (e.door != 0 || **id == myroom::DOOR_ID || **id == timeless::mirror::ID) && target::mouse_candidate(world, &hidden, **id))",
     replace=True, marker='**id == timeless::mirror::ID) && target::mouse_candidate')
edit('client/mod.rs', 'if t == *id || t == myroom::DOOR_ID || w.entities.get(&t).is_some_and(|e| e.door != 0) {',
     'if t == *id || t == myroom::DOOR_ID || t == timeless::mirror::ID || w.entities.get(&t).is_some_and(|e| e.door != 0) {',
     replace=True, marker='t == timeless::mirror::ID ||')
edit('client/mod.rs', '''    if w.entities.contains_key(&myroom::DOOR_ID) {
        visible.insert(myroom::DOOR_ID);
    }
''', '''    if w.entities.contains_key(&timeless::mirror::ID) {
        visible.insert(timeless::mirror::ID);
    }
''')
edit('client/mod.rs', '''                // FUN_101d6540: the Mog House door menu.
                _ if world.mogdoor.is_some() => {''', '''                // Timeless XI: the Vanity Mirror's prompt and Change Look (timeless/mirror.rs).
                _ if world.tl_mirror.prompt.is_some() || world.tl_mirror.edit.is_some() => {
                    timeless::mirror::key(world, *key);
                }
''', after=False)

# the Vanity Mirror's windows, in every interface
edit('client/mod.rs', '                        m.tl_looks(ctx, world);\n', '                        m.tl_mirror(ctx, world);\n')

# an NPC entity like the Mog House door's, for the mirror
p = os.path.join(ROOT, 'client/mod.rs'); s = open(p, encoding='utf-8').read()
if 'fn door_like_entity(' not in s:
    a = s.index('fn place_mogdoor(w: &mut World) {')
    b = s.index('        Entity {\n', a)
    c = s.index('\n        },\n    );\n}\n', b)
    lit = s[b + len('        '):c + len('\n        }')]
    lit = '\n'.join(l[4:] if l.startswith('    ') else l for l in lit.split('\n'))
    lit = lit.replace('name: myroom::DOOR_NAME.into(),', 'name: name.into(),').replace('index: myroom::DOOR_INDEX,', 'index,')
    assert 'name: name.into(),' in lit and '    index,' in lit, 'door literal'
    end = s.index('\n}\n', c) + 3
    fn = ('\n/// Timeless XI: a client-made NPC like the Mog House door (no model, no plate, never sent to the server): the\n'
          '/// Vanity Mirror\'s (timeless/mirror.rs).\n'
          'fn door_like_entity(name: &str, pos: Vec3, index: u16) -> Entity {\n    ' + lit + '\n}\n')
    s = s[:end] + fn + s[end:]
    open(p, 'w', encoding='utf-8').write(s); done.append('client/mod.rs: door_like_entity')

# talking to it
edit('client/event.rs', '''    if target == super::myroom::DOOR_ID && w.myroom.is_some() {
        super::open_mogdoor(w);
        return true;
    }
''', '''    // Timeless XI: the Vanity Mirror is the client's too (timeless/mirror.rs): its prompt.
    if target == super::timeless::mirror::ID && w.entities.contains_key(&target) {
        super::timeless::mirror::talk(w);
        return true;
    }
''')
edit('client/target.rs', '''    if t == super::myroom::DOOR_ID && w.myroom.is_some() {
        return true;
    }
''', '''    if t == super::timeless::mirror::ID && w.entities.contains_key(&t) {
        return true;
    }
''')

# the item and its furniture entry
edit('dat/furniture.rs', '''        if item == crate::client::aquarium::ITEM {
            return Some(crate::client::aquarium::FURN);
        }
''', '''        // Timeless XI: the Vanity Mirror (client/timeless/mirror.rs).
        if item == crate::client::MIRROR_ITEM {
            return Some(crate::client::MIRROR_FURN);
        }
''')
edit('dat/items.rs', '''        if id == crate::client::aquarium::ITEM as u32 {
            return self.timeless_aquarium();
        }
''', '''        if id == crate::client::MIRROR_ITEM as u32 {
            return self.vanity_mirror();
        }
''')
edit('dat/items.rs', '''    fn timeless_aquarium(&self) -> Option<Item> {''', '''    /// Timeless XI: the Vanity Mirror (item 78, client/timeless/mirror.rs). It borrows the Shield Plaque's wall
    /// furnishing record (item 186) with its own name, text, flags and icon.
    fn vanity_mirror(&self) -> Option<Item> {
        const NAME: &str = "Vanity Mirror";
        const DESC: &str = "An ornate mirror for your\\nMog House wall. Talk to it\\nto change your look.";
        let (kind, r) = self.record(186)?;
        let mut it = parse(&r, kind, self.lang, r.len() == 0x1400);
        if it.id != 186 {
            return None;
        }
        it.id = crate::client::MIRROR_ITEM as u32;
        it.flags = 0xf040;
        it.name = NAME.into();
        it.description = DESC.into();
        it.article = 0;
        it.singular = NAME.into();
        it.plural = "Vanity Mirrors".into();
        let n = it.fields.len();
        for (k, f) in it.fields.iter_mut().enumerate() {
            *f = match (k, &*f) {
                (0, _) => Field::Text(NAME.into()),
                (1, Field::Num(_)) => Field::Num(0),
                (2, Field::Text(_)) if n >= 5 => Field::Text(NAME.into()),
                (3, Field::Text(_)) if n >= 5 => Field::Text("Vanity Mirrors".into()),
                (k, Field::Text(_)) if k + 1 == n => Field::Text(DESC.into()),
                (_, f) => f.clone(),
            };
        }
        it.icon = crate::client::mirror_icon().map(<[u8]>::to_vec);
        Some(it)
    }

''', after=False)

# the furniture loader: the mirror's groups as pieces of their own
edit('client/furniture.rs', '''        if item == aquarium::ITEM {''', '''        // Timeless XI: the Vanity Mirror (client/timeless/mirror.rs): our own groups, placed below.
        if item == super::timeless::mirror::ITEM {
            if let Some((pos, yaw)) = place(&f, map, floor, ext[6] as i8, ext[7] as i8, ext[8] as i8, ext[9]) {
                log::info!("furniture {item:#x}: Vanity Mirror, {pos:?} yaw {yaw:.2}");
                mirrors.push(((c, slot), f, pos, yaw, false));
            }
            continue;
        }
''', after=False)
edit('client/furniture.rs', '''    let mut aquariums: BTreeMap<u8, Vec<((u8, u8), Furn, Vec3, f32, bool)>> = BTreeMap::new();
''', '''    // Timeless XI: Vanity Mirrors (client/timeless/mirror.rs).
    let mut mirrors: Vec<((u8, u8), Furn, Vec3, f32, bool)> = Vec::new();
''')
edit('client/furniture.rs', '''    for (file, init, places, scene, anim) in dat_files.chain(ours) {''', '''    if !mirrors.is_empty() {
        match super::timeless::mirror::parts() {
            Ok(parts) => ours.extend(parts.into_iter().map(|p| {
                let anim = p.anim.moves().then_some(p.anim);
                (super::timeless::mirror::file_id(p.group), false, mirrors.clone(), Ok(p.scene), anim)
            })),
            Err(e) => log::warn!("Vanity Mirror: {e:#}"),
        }
    }
''', after=False)

# Create Character's widgets, shared with Change Look
for name in ('fn caption(', 'fn words(', 'fn diamond(', 'fn toggles<', 'fn colors('):
    p = os.path.join(ROOT, 'client/modern/tlcreate.rs'); s = open(p, encoding='utf-8').read()
    if '\npub(super) ' + name in s:
        continue
    assert s.count('\n' + name) == 1, name
    s = s.replace('\n' + name, '\npub(super) ' + name)
    open(p, 'w', encoding='utf-8').write(s); done.append('tlcreate.rs: pub(super) ' + name)

# other characters' looks keep no Prep once drawn (about 18 MB each at 1024)
edit('client/timeless/looks.rs', '''    /// A new model on the actor: what was made for the old one goes.
    pub fn forget(&mut self) {''', '''    /// Drops the face's Prep once the look is drawn (another character's: it rarely changes, and a Prep is
    /// about 18 MB at 1024); a new look makes it again.
    pub fn lighten(&mut self) {
        if self.shown() {
            self.prep = None;
        }
    }

''', after=False)

# the live reflection (render/mirror.rs): a view-projection override for the reflection's render, then the calls
edit('render/mod.rs', 'pub mod portrait;\n', 'pub mod mirror;\n', after=False)
edit('render/mod.rs', '    pub defer_faded: bool,\n',
     '    /// Timeless XI: a view-projection used instead of the camera\'s (the Vanity Mirror\'s reflection: the reflected\n'
     '    /// camera with its near plane on the glass, render/mirror.rs).\n    pub vp_override: Option<Mat4>,\n')
edit('render/mod.rs', '            defer_faded: false,\n', '            vp_override: None,\n')
edit('render/mod.rs', '''    fn frame_uniforms(&self, camera: &Camera, aspect: f32) -> (Uniforms, [f32; 3]) {
        let vp = camera.view_proj(aspect);''', '''    fn frame_uniforms(&self, camera: &Camera, aspect: f32) -> (Uniforms, [f32; 3]) {
        let vp = self.vp_override.unwrap_or_else(|| camera.view_proj(aspect));''', replace=True,
     marker='let vp = self.vp_override.unwrap_or_else(|| camera.view_proj(aspect));\n        let v4 = |v: Vec3, w: f32| [v.x, v.y, v.z, w];\n        let mut u')
edit('render/mod.rs', '''        let done = gpu.mips_done();
        let vp = camera.view_proj(aspect);''', '''        let done = gpu.mips_done();
        let vp = self.vp_override.unwrap_or_else(|| camera.view_proj(aspect));''', replace=True,
     marker='let done = gpu.mips_done();\n        let vp = self.vp_override')
# (the reflection's call: it also takes the frame's encoder, submitted before it)
p = os.path.join(ROOT, 'client/mod.rs'); s = open(p, encoding='utf-8').read()
old = 'timeless::mirror::reflect(&gfx.gpu, w, r, camera, aspect, &actors, scene_fmt, [scene_tex.width(), scene_tex.height()]);'
if old in s:
    s = s.replace(old, 'timeless::mirror::reflect(&gfx.gpu, w, r, camera, aspect, &actors, scene_fmt, [scene_tex.width(), scene_tex.height()], &mut fg.encoder);')
    open(p, 'w', encoding='utf-8').write(s); done.append('client/mod.rs: reflect takes the frame encoder')
edit('client/mod.rs', '''    perf::timed(
        || "zone render".into(),
        || r.render(&gfx.gpu, &mut fg.encoder, &scene_raw, &scene_depth, camera, aspect, &actors),
    );
''', '''    // Timeless XI: the Vanity Mirror's reflection, the room drawn again from the reflected camera in a submission of
    // its own before this frame's (timeless/mirror.rs, render/mirror.rs).
    timeless::mirror::reflect(&gfx.gpu, w, r, camera, aspect, &actors, scene_fmt, [scene_tex.width(), scene_tex.height()], &mut fg.encoder);
''', after=False)
# the glass goes after the reflection's effects (an earlier version drew it right after the scene)
p = os.path.join(ROOT, 'client/mod.rs'); s = open(p, encoding='utf-8').read()
old = '''    // Timeless XI: the Vanity Mirror's glass with its reflection, over the scene.
    timeless::mirror::draw_glass(&gfx.gpu, w, &mut fg.encoder, &scene_raw, &scene_depth, camera, aspect, [scene_tex.width(), scene_tex.height()]);
'''
if old in s:
    s = s.replace(old, '')
    open(p, 'w', encoding='utf-8').write(s); done.append('client/mod.rs: glass moved from after the scene')
edit('client/mod.rs', '''        let keys: Vec<f32> = late.iter().map(|p| p.0).collect();
        late_done = eg.draw_with_breaks(''', '''        // Timeless XI: the Vanity Mirror: the effects in its reflection, then its glass, before the frame's effects
        // (timeless/mirror.rs).
        timeless::mirror::reflect_effects(&gfx.gpu, eg, &w.effects, &f, &mut fg.encoder, fog_color, fog);
        timeless::mirror::draw_glass(&gfx.gpu, w, &mut fg.encoder, &scene_raw, &scene_depth, camera, aspect, [scene_tex.width(), scene_tex.height()]);
''', after=False)
edit('client/mod.rs', '''    r.defer_faded = false;
    // Settings' Weather Modern''', '''    // Timeless XI: the Vanity Mirror's glass, when the effects didn't draw this frame (a no-op when it was drawn).
    timeless::mirror::draw_glass(&gfx.gpu, w, &mut fg.encoder, &scene_raw, &scene_depth, camera, aspect, [scene_tex.width(), scene_tex.height()]);
''', after=False)

# the effects' update again with time stopped, for the reflection's camera and then the frame's (effects are placed
# in view space by the update pass, so the reflection needs its own)
edit('render/effects.rs', '''    /// As draw, with other transparent things in the sorted list:''', '''    /// Timeless XI (the Vanity Mirror's reflection, client/timeless/mirror.rs): the update pass again with time stopped
    /// (dt and the frame's seconds 0: nothing moves, lives, frames and colours stay), the elements placed for `view` and
    /// `eye` instead (the pass writes them in view space). `depth`: the depth and projection op 0x53's occlusion
    /// test reads for this view (None: the frame's own). Run for the reflection's camera before its draw, then for the
    /// frame's own before the frame's draw.
    pub fn reproject(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        fx: &Effects,
        f: &Frame,
        view: Mat4,
        eye: glam::Vec3,
        depth_test: bool,
    ) {
        if self.count == 0 || self.update_group.is_none() {
            return;
        }
        let [b90, d10, d50, c10] = view_set(view);
        let m = |x: Mat4| x.to_cols_array_2d();
        let p = Params {
            time: [0.0, 0.0, f.dayfrac, self.count as f32],
            view: m(view),
            view_rot: m(b90),
            d10: m(d10),
            d50: m(d50),
            c10: m(c10),
            inv_view_rot: m(b90.inverse()),
            eye: [eye.x, eye.y, eye.z, 1.0],
            extra: [f.moon_phase as f32, f.weekday as f32, fx.weather_density, 0.0],
            area: [f.area_light.x, f.area_light.y, f.area_light.z, 0.0],
            light: self.light.map_or([0.0; 4], |(d, _, _)| [d.x, d.y, d.z, 1.0]),
            proj: m(self.depth.as_ref().map_or(Mat4::IDENTITY, |d| d.1)),
            screen: [f.focal, if depth_test && self.depth.is_some() { 1.0 } else { 0.0 }, 0.0, 0.0],
        };
        gpu.queue.put(&self.params, 0, bytemuck::bytes_of(&p));
        let mut pass =
            encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("effects reproject"), timestamp_writes: None });
        pass.set_pipeline(&self.update);
        pass.set_bind_group(0, self.update_group.as_ref().unwrap(), &[]);
        pass.dispatch_workgroups(self.count.div_ceil(64), 1, 1);
    }

''', after=False)
# reproject: op 0x53's occlusion test against the reflection's own depth (an earlier version turned it off)
p = os.path.join(ROOT, 'render/effects.rs'); s = open(p, encoding='utf-8').read()
if 'depth_test: bool,' in s and 'pub fn reproject(' in s:
    a = s.index('    pub fn reproject(')
    b = s.index('\n    }\n', a) + len('\n    }\n')
    s = s[:a] + NEW_REPROJECT + s[b:]
    open(p, 'w', encoding='utf-8').write(s); done.append('render/effects.rs: reproject with its own depth')
# reflect_effects takes the frame's inputs (the reproject passes)
p = os.path.join(ROOT, 'client/mod.rs'); s = open(p, encoding='utf-8').read()
old = 'timeless::mirror::reflect_effects(&gfx.gpu, eg, &w.effects, &mut fg.encoder, fog_color, fog);'
if old in s:
    s = s.replace(old, 'timeless::mirror::reflect_effects(&gfx.gpu, eg, &w.effects, &f, &mut fg.encoder, fog_color, fog);')
    open(p, 'w', encoding='utf-8').write(s); done.append('client/mod.rs: reflect_effects takes the frame')

# /look: a developer tool only (owner 2026-12-09)
edit('client/timeless/looks.rs', '/// `/look` (also `/appearance`): opens or closes the window;', '''/// The look window is a developer test tool, not a player feature (owner 2026-12-09: "only for me for testing purposes").
/// `/look` works only when a file named `timeless-dev.txt` sits next to the client's config; for everyone else the
/// command does nothing and nothing advertises it. Players change their look at the Vanity Mirror.
pub fn dev_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::config::config_path().with_file_name("timeless-dev.txt").is_file())
}

''', after=False)
edit('client/textcmd.rs', '''        let args: Vec<&str> = line.split_whitespace().skip(1).collect();
        super::timeless::looks::command(w, &args);
        return;''', '''        if super::timeless::looks::dev_enabled() {
            let args: Vec<&str> = line.split_whitespace().skip(1).collect();
            super::timeless::looks::command(w, &args);
        }
        return;''', replace=True, marker='if super::timeless::looks::dev_enabled() {')

print('\n'.join('done     ' + d for d in done))
print('\n'.join('already  ' + d for d in skipped))
