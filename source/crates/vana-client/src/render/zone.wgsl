struct Uniforms {
    view_proj: mat4x4<f32>,
    // xyz: direction towards the light, w: ambient level
    light: vec4<f32>,
    fog_color: vec4<f32>,
    // x: fog start, y: fog end
    fog: vec4<f32>,
    eye: vec4<f32>,
    inv_view_proj: mat4x4<f32>,
    // Zone lighting (dat/weather.rs); sun.w = 1 when enabled, xyz = direction the light travels.
    sun: vec4<f32>,
    sun_color: vec4<f32>,
    ambient: vec4<f32>,
    actor_sun: vec4<f32>,
    actor_color: vec4<f32>,
    actor_ambient: vec4<f32>,
    sky_info: vec4<f32>,
    clear: vec4<f32>,
    sky_colors: array<vec4<f32>, 8>,
    sky_stops: array<vec4<f32>, 2>,
    // x: the area slot of 'ev10' while a sub-area is shown (0 none); y: now (door parts); z, w: the draw distance D
    // (0 none) and the Clipping factor K (render/cull.rs).
    area_info: vec4<f32>,
    // The voyage matrix (identity off a ship's voyage).
    voyage: mat4x4<f32>,
    // Config 0017 off: the sun and the moon (direction the light travels, colour) as two lights (FUN_10181b50).
    two: array<vec4<f32>, 4>,
    // x: 1 with bump mapping on (one eased light, vertex range fog), 0 off (two lights, table fog); y: 1 with
    // Settings' Light Shading Smooth (point lights per pixel, ours), 0 Retail (per vertex).
    modes: vec4<f32>,
    // Windowed mode's light boost (render light_boost, FUN_1000be50): rgb factors, w = 1 on.
    boost: vec4<f32>,
    // Ours (Settings' Night Lighting, client/night.rs): x 1 Modern (0 Original: retail's lights, the rest unused),
    // y seconds (the fire flicker), z how far into the night (0 day .. 1).
    night: vec4<f32>,
    // Ours, with night.x: each table slot's light scaled (the lamplighter's lamps, the lamps brighter at night).
    slot_scale: array<vec4<f32>, 64>,
    // Ours (Settings' Weather Modern, client/storm.rs): x the snow on the ground (0 none), y the gust, z the storm.
    weather: vec4<f32>,
    // Timeless XI (`/look` "Soft skin lighting"): x 1 on.
    looks: vec4<f32>,
    // Ours (seamless zoning): scenery where seam.x x + seam.z z + seam.w > 0 and within seam_centre.z of
    // seam_centre.xy is not drawn; seam_centre.w = 1 on.
    seam: vec4<f32>,
    seam_centre: vec4<f32>,
    // Ours: the zone across a border, past its line, only where seen through the opening (portal.w = 1 on):
    // portal = line plane (nx, nz, d), past it where < 0; door = (x, z, half width); door_y = (top, bottom).
    portal: vec4<f32>,
    door: vec4<f32>,
    door_y: vec4<f32>,
    // Ours: the door zone's gatehouse box: keep_a = (centre x, z, inward x, z), keep_b = (depth, half side, top y,
    // floor y), keep_c.x = 1 drawn whole as the zone across, 2 the zone you are in hidden inside it above its floor.
    keep_a: vec4<f32>,
    keep_b: vec4<f32>,
    keep_c: vec4<f32>,
    // Ours (seamless zoning, render BorderLights): near a tunnel border both zones lit per pixel by the same lights.
    border_face: vec4<f32>,
    border_c: vec4<f32>,
    border_info: vec4<f32>,
    border: array<vec4<f32>, 24>,
    // Ours: the player's own light, lit per pixel everywhere (pos, range), (rgb, intensity; 0 off).
    own_a: vec4<f32>,
    own_b: vec4<f32>,
    // Ours (seamless OwnCut): frame (origin x, z, along x, z), grid (start along, start side, step, 1 on),
    // dims (cells along, across, 1 when a set bit is this zone's), bits.
    own_frame: vec4<f32>,
    own_grid: vec4<f32>,
    own_dims: vec4<f32>,
    own_bits: array<vec4<u32>, 256>,
    // Ours (LightBlend): plane (nx, nz, d, width; 0 off) and the other zone's light.
    lb_plane: vec4<f32>,
    lb_sun: vec4<f32>,
    lb_sun_color: vec4<f32>,
    lb_ambient: vec4<f32>,
    lb_fog_color: vec4<f32>,
    lb_fog: vec4<f32>,
    lb_two: array<vec4<f32>, 4>,
    // Timeless XI (Settings' Weather Modern, client/storm.rs): x how wet the ground is (0 dry), y the rain falling
    // (the rings on the puddles), z seconds.
    wet: vec4<f32>,
    // Timeless XI (Settings' Water Caustics, client/timeless/daylight.rs): x how many `water` spots, y seconds,
    // z strength; water: the surfaces round the camera (x, z, the surface height, 1).
    caustic: vec4<f32>,
    water: array<vec4<f32>, 8>,
    // Timeless XI (Settings > Extras > Trees, client/timeless/daylight.rs trees_uniform): x the parts on (1 sway,
    // 2 light through the leaves, 4 soft leaf edges, 8 fade in, 16 far), y seconds, z the wind's strength (1 a
    // breeze), w the wind's heading (radians, in x / z).
    trees: vec4<f32>,
    // Timeless XI (Dappled Sunlight, trees.x bit 32): the nearest trees' canopies (render/mod.rs `canopy`): x, its
    // foot's y, z, its height (0: none).
    canopy: array<vec4<f32>, 16>,
    canopy_weight: array<vec4<f32>, 4>,
    // Timeless XI (Ronfaure looks, client/timeless/daylight.rs `land`): x the clouds' shadows (0 none), y the meadow
    // on green ground (0 off), z the wind's waves across it, w seconds.
    land: vec4<f32>,
};

// Ours (LightBlend): how much of the other zone's light at w: 0 `width` short of the face, half at it, all past.
fn lb_w(w: vec3<f32>) -> f32 {
    if (u.lb_plane.w <= 0.0) {
        return 0.0;
    }
    let s = dot(u.lb_plane.xy, w.xz) + u.lb_plane.z;
    if (u.fog.w > 0.0) {
        // Only the overlapping tunnel. Keep the upstairs floor and the plaza native.
        let side = abs(dot(vec2<f32>(-u.portal.y, u.portal.x), w.xz - u.door.xy));
        let edge = max(side - u.door.z, max(u.door_y.x - w.y, w.y - u.door_y.y));
        return (1.0 - smoothstep(0.0, 0.4, edge)) * smoothstep(-u.lb_plane.w, u.lb_plane.w, s);
    }
    return smoothstep(-u.lb_plane.w, u.lb_plane.w, s);
}

// Seamless zoning (client/seamless.rs): this point of the scenery lies past the border.
// Within the gatehouse box (keep_*), to `top_pad` above its top and `floor_pad` below its floor.
fn in_keep(w: vec3<f32>, floor_pad: f32) -> bool {
    let o = vec2<f32>(w.x, w.z) - u.keep_a.xy;
    let along = dot(o, u.keep_a.zw);
    let side = dot(o, vec2<f32>(-u.keep_a.w, u.keep_a.z));
    return along >= 0.0 && along <= u.keep_b.x && abs(side) <= u.keep_b.y && w.y >= u.keep_b.z && w.y <= u.keep_b.w + floor_pad;
}

// -1 outside the ownership grid, 1 this zone draws the column, 0 the other zone does.
fn own_cell(w: vec3<f32>) -> i32 {
    if (u.own_grid.w < 0.5) {
        return -1;
    }
    let o = vec2<f32>(w.x, w.z) - u.own_frame.xy;
    let a = dot(o, u.own_frame.zw);
    let sd = dot(o, vec2<f32>(-u.own_frame.w, u.own_frame.z));
    let i = round((a - u.own_grid.x) / u.own_grid.z);
    let j = round((sd - u.own_grid.y) / u.own_grid.z);
    if (i < 0.0 || j < 0.0 || i >= u.own_dims.x || j >= u.own_dims.y) {
        return -1;
    }
    var k = u32(i) * u32(u.own_dims.y) + u32(j);
    // Two bits a cell (own_dims.w): the first says the grid rules the cell (only one zone has ground there), the
    // second which zone draws it; elsewhere the face's cut (with its margins) applies.
    if (u.own_dims.w > 0.5) {
        k = k * 2u;
        let vw = u.own_bits[k / 128u][(k / 32u) % 4u];
        if (((vw >> (k % 32u)) & 1u) == 0u) {
            return -1;
        }
        k = k + 1u;
    }
    let word = u.own_bits[k / 128u][(k / 32u) % 4u];
    let bit = (word >> (k % 32u)) & 1u;
    return select(0, 1, (bit == 1u) == (u.own_dims.z > 0.5));
}

fn seam_cut_at(w: vec3<f32>, anchor: vec4<f32>) -> bool {
    // In a joined trench the overlap belongs to the rock and path.
    // Assign the entire tree to the side containing its trunk, without the overlap.
    if (u.seam_centre.w > 3.5 && anchor.w > 1.5) {
        return dot(u.seam.xz, anchor.xz - u.seam_centre.xy) > 0.0;
    }
    // The zone across on a union border: its props are drawn whole wherever they stand (Seam::whole_props).
    if (anchor.w > 0.5 && u.seam_centre.w > 1.5 && u.seam_centre.w < 2.5) {
        return false;
    }
    if (u.seam_centre.w > 0.5 && anchor.w > 0.5) {
        let oa = own_cell(anchor.xyz);
        if (oa >= 0) {
            return oa == 0;
        }
    }
    // A prop (tree, banner, rock) stands or goes whole by its base, on every border: a tree across the face was
    // sliced flat by the cut (owner 12-16, Batallia / Jugner). Not on the gate borders (seam_centre.w 1: Seam::
    // props_by_base): their tunnel pieces went whole to the other side and left a hole.
    if (anchor.w > 0.5 && u.seam_centre.w > 1.5 && u.seam_centre.w < 3.5) {
        return seam_cut(anchor.xyz);
    }
    return seam_cut(w);
}

fn seam_cut(w: vec3<f32>) -> bool {
    if (u.seam_centre.w < 0.5) {
        return false;
    }
    let oc = own_cell(w);
    if (oc >= 0) {
        return oc == 0;
    }
    // The other zone's gatehouse stands here: none of this zone inside it above its floor.
    if (u.keep_c.x > 1.5 && in_keep(w, -0.05)) {
        return true;
    }
    // Under it, below its floor, this zone stays: the gatehouse stands on it (a gap of sky beside its paving else).
    if (u.keep_c.x > 1.5 && w.y > u.keep_b.w + 0.05 && in_keep(w, 1.0e6)) {
        return false;
    }
    // The gatehouse drawn from the other zone: of the door zone short of the face (its margin over this side's
    // ground), only what is across this zone's walked-on footprint (keep_c.y; its paving there is walked on); else a
    // yalm-thick slice of whatever stands at the face beside it (Lower Jeuno's bridge: a thin brown pole by the
    // gatehouse), and paving over this zone's grass at the gatehouse's corners (we seemed to sink into it).
    if (u.keep_c.x > 0.5 && u.keep_c.x < 1.5) {
        let ko = vec2<f32>(w.x, w.z) - u.keep_a.xy;
        let kal = dot(ko, u.keep_a.zw);
        let low = kal < 0.0 || (kal < u.keep_c.w && w.y > u.keep_b.w - 1.0);
        if (low && abs(dot(ko, vec2<f32>(-u.keep_a.w, u.keep_a.z))) > u.keep_c.y) {
            return true;
        }
    }
    let off = vec2<f32>(w.x, w.z) - u.seam_centre.xy;
    let r2 = u.seam_centre.z * u.seam_centre.z;
    if (dot(u.seam.xz, vec2<f32>(w.x, w.z)) + u.seam.w > 0.0) {
        // Within the disc; or anywhere past it with the eye inside the footprint (in the gatehouse, past the face).
        let eo = u.eye.xz - u.seam_centre.xy;
        // Ours (12-17, gate borders: door.w set): the disc only up to the door's top (South Gustaberg's mountain
        // over the gate fell inside it: a hole in the rock).
        let above = u.door.w > 0.0 && w.y < u.door_y.x - 0.5;
        if (!above && (dot(off, off) < r2 || (dot(u.seam.xz, u.eye.xz) + u.seam.w > 0.0 && dot(eo, eo) < r2))) {
            return true;
        }
    }
    if (u.portal.w > 0.5) {
        // The eye on the near side of the line, this point past it: seen only through the opening.
        let sp = dot(u.portal.xy, vec2<f32>(w.x, w.z)) + u.portal.z;
        let se = dot(u.portal.xy, u.eye.xz) + u.portal.z;
        // Ours (Portal::band_in_door, door.w 1): the zone across, in its overlap short of the face, only in the door.
        if (sp >= 0.0 && u.door.w > 0.0 && u.portal.w < 1.5) {
            let side = vec2<f32>(-u.portal.y, u.portal.x);
            let lat = dot(side, vec2<f32>(w.x, w.z) - u.door.xy);
            // Ours (Border::band_up): above the door's top, the band also reaches band_up wider (the arch ceiling's
            // shoulders; the wall lamps, below the top, stay out of it), and no more than 1.5 above the top (else the
            // other zone's mountain over the gate stood in this zone's sky as a dark column: South Gustaberg, r2c67).
            // Only its overlap: within 2 of the face (across_margin 1.5 on gate borders; further out it stood in this
            // zone's sky, far off over the field: South Gustaberg, r2c67).
            if (sp > 2.0) {
                return true;
            }
            // Let the two jambs meet over just the last handspan, without
            // extending the whole neighbouring wall into the approach.
            let reach = select(u.door.w, u.door.z + 0.1, u.fog.w > 0.0 && sp < 0.16);
            let in_door = abs(lat) <= reach && w.y >= u.door_y.x - 0.5 && w.y <= u.door_y.y + 0.5;
            let in_roof = u.door_y.z > 0.0 && w.y < u.door_y.x + 0.5 + u.door_y.w && w.y > u.door_y.x - 1.5 && abs(lat) <= u.door.w + u.door_y.z;
            return !(in_door || in_roof);
        }
        if (sp < 0.0 && se > 0.0) {
            let x = u.eye.xyz + (w - u.eye.xyz) * (se / (se - sp));
            let side = vec2<f32>(-u.portal.y, u.portal.x);
            let lat = dot(side, vec2<f32>(x.x, x.z) - u.door.xy);
            let inside = abs(lat) <= u.door.z && x.y >= u.door_y.x && x.y <= u.door_y.y;
            // The gatehouse itself, seen from the other zone: drawn whole, not only through the opening.
            if (!inside && u.portal.w < 1.5 && u.keep_c.x > 0.5 && u.keep_c.x < 1.5 && in_keep(w, 1.0)) {
                return false;
            }
            // Beside the tunnel (outside the cut box: in the gatehouse's walls, under its floor, beside it), past the face
            // and short of its back: the zone you are in is not hidden through the opening (the tunnel's walls are
            // nearer; hiding it there showed gaps that moved as the camera turned).
            if (inside && u.portal.w > 1.5 && u.keep_c.x > 1.5) {
                let ko = vec2<f32>(w.x, w.z) - u.keep_a.xy;
                let kal = dot(ko, u.keep_a.zw);
                if (kal >= 0.0 && kal <= u.keep_b.x && abs(dot(ko, vec2<f32>(-u.keep_a.w, u.keep_a.z))) > u.keep_b.y) {
                    return false;
                }
            }
            // portal.w 1: the zone across, drawn only through the opening; 2: the zone you are in, hidden there.
            return select(!inside, inside, u.portal.w > 1.5);
        }
    }
    return false;
}

// FUN_1000bf30 -> FUN_1000be50 on every SetLight while windowed: a diffuse colour all of whose parts are below 0.8 is
// multiplied by the channel factors and capped at 1.
fn boost(c: vec3<f32>) -> vec3<f32> {
    if (u.boost.w > 0.5 && all(c < vec3<f32>(0.8))) {
        return min(c * u.boost.rgb, vec3<f32>(1.0));
    }
    return c;
}

// D3DRS_AMBIENT for the fixed-function draws (FUN_10188e00, scenery / furniture mode 0, actors mode 1): the env's
// ambient (bytes / 255) through the windowed boost, capped at 1, as bytes trunc(a x 128); D3D then takes them / 255,
// so the ambient term is about half the env's (with AMBIENTMATERIALSOURCE COLOR1 for scenery, set at device init).
fn ambient_rs(a: vec3<f32>) -> vec3<f32> {
    return floor(min(boost(a), vec3<f32>(1.0)) * 128.0);
}

// An area environment's lighting (sun.w = 1 when it has one); fog.xy = start, end.
struct Area {
    sun: vec4<f32>,
    sun_color: vec4<f32>,
    ambient: vec4<f32>,
    fog_color: vec4<f32>,
    fog: vec4<f32>,
    actor_sun: vec4<f32>,
    actor_color: vec4<f32>,
    actor_ambient: vec4<f32>,
    two: array<vec4<f32>, 4>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;
// Point lights (two vec4s each: position, range; colour rgb / 128 (0 when unlit), intensity I), from the effects
// (MODLOG "Point lights on scenery"; D3D8 POINT, Att2 = 1 / I, or 1 when I <= 0).
@group(0) @binding(1) var<storage, read> plights: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> areas: array<Area>;

// A door part (scheduler ops 0x0d / 0x0c): rotation and translation from, to, (start tick, ticks); u.area_info.y is now.
struct Part {
    rot_from: vec4<f32>,
    rot_to: vec4<f32>,
    rot_time: vec4<f32>,
    pos_from: vec4<f32>,
    pos_to: vec4<f32>,
    pos_time: vec4<f32>,
};
@group(0) @binding(3) var<storage, read> parts: array<Part>;

// Lamp shadows (ours, render/lampshadow.rs; its receive pass darkens the scenery): per layer the lamp's light slot + 1
// (0 = unused) and its matrix; misc.z REACH, misc.w the fraction of a light's range within which a lamp takes over the
// main shadow (vs_skinned_sun_lamped).
struct LampShadowU {
    slots: vec4<u32>,
    vp: array<mat4x4<f32>, 4>,
    misc: vec4<f32>,
};
@group(0) @binding(5) var<uniform> lamp_sh: LampShadowU;
// Config 0011: the animated meshes' vertex deltas (vertex flags >> 8, minus 1); the instance's sway is area.y.
@group(0) @binding(4) var<storage, read> deltas: array<vec4<f32>>;

fn part_k(time: vec4<f32>) -> f32 {
    return select(clamp((u.area_info.y - time.x) / time.y, 0.0, 1.0), 1.0, time.y <= 0.0);
}

// FUN_100acef0: the part's world matrix = base * T(t) * Rx(a.x) * Ry(a.y) * Rz(a.z) (column vectors).
fn part_matrix(slot: u32) -> mat4x4<f32> {
    let p = parts[slot];
    let a = mix(p.rot_from.xyz, p.rot_to.xyz, part_k(p.rot_time));
    let t = mix(p.pos_from.xyz, p.pos_to.xyz, part_k(p.pos_time));
    let cx = cos(a.x); let sx = sin(a.x);
    let cy = cos(a.y); let sy = sin(a.y);
    let cz = cos(a.z); let sz = sin(a.z);
    let rx = mat4x4<f32>(vec4<f32>(1.0, 0.0, 0.0, 0.0), vec4<f32>(0.0, cx, sx, 0.0), vec4<f32>(0.0, -sx, cx, 0.0), vec4<f32>(0.0, 0.0, 0.0, 1.0));
    let ry = mat4x4<f32>(vec4<f32>(cy, 0.0, -sy, 0.0), vec4<f32>(0.0, 1.0, 0.0, 0.0), vec4<f32>(sy, 0.0, cy, 0.0), vec4<f32>(0.0, 0.0, 0.0, 1.0));
    let rz = mat4x4<f32>(vec4<f32>(cz, sz, 0.0, 0.0), vec4<f32>(-sz, cz, 0.0, 0.0), vec4<f32>(0.0, 0.0, 1.0, 0.0), vec4<f32>(0.0, 0.0, 0.0, 1.0));
    let tr = mat4x4<f32>(vec4<f32>(1.0, 0.0, 0.0, 0.0), vec4<f32>(0.0, 1.0, 0.0, 0.0), vec4<f32>(0.0, 0.0, 1.0, 0.0), vec4<f32>(t, 1.0));
    return tr * rx * ry * rz;
}
@group(1) @binding(5) var lock_field: texture_3d<f32>;
@group(1) @binding(4) var fringe: texture_2d<f32>;
@group(1) @binding(3) var fibre_axis: texture_2d<f32>;
struct FaceMaterial { flags:vec4<u32>,first:vec4<f32>,second:vec4<f32>,params:vec4<f32>,root:vec4<f32>,end_tone:vec4<f32>,sweep:vec4<f32>, }
@group(1) @binding(2) var<uniform> iris_data:FaceMaterial;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

struct VertexIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) m0: vec4<f32>,
    @location(5) m1: vec4<f32>,
    @location(6) m2: vec4<f32>,
    @location(7) m3: vec4<f32>,
    // The placement's four lights (table slot + 1, 0 = none).
    @location(8) lights: vec4<u32>,
    // Bit 0: the model's 'ev10' flag (MMB +0x10 bit 28).
    @location(9) flags: u32,
    // x: the placement's area slot (0 = the zone's); y: the sway step (render/sway.rs); z: 1 with NORMALIZENORMALS.
    @location(10) area: vec4<u32>,
    // Level of detail: drawn while x < d^2 <= y from the eye to the placement's origin; y 0 = always.
    @location(11) band: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) world: vec3<f32>,
    @location(3) normal: vec3<f32>,
    @location(4) depth: f32,
    // Target flash (FUN_100c94a0): ambient lerp toward 220 / 255, fog colour scale.
    @location(5) flash: vec2<f32>,
    // Actors: the floor lamp, per vertex. Scenery: its point lights per vertex (Light Shading Retail; vc x the sum,
    // clamped for fixed function), 0 with Smooth (per pixel from `lights`).
    @location(6) point: vec3<f32>,
    // The placement's four light slots (+1, 0 = none) for the per-pixel point lights.
    @location(7) @interpolate(flat) lights: vec4<u32>,
    // The area slot it is lit by (0 = the zone's); bit 15: the 'ev10' path, which keeps the zone's fog range.
    @location(8) @interpolate(flat) area: u32,
    // Actors: the model colour's RGB (actor +0x660, 0x80 = 1.0), the material colour of the ambient and diffuse terms.
    @location(9) @interpolate(flat) tint: vec3<f32>,
    // Config 0017's bumped corners: 0.5 (T.L, B.L, N.L) + 0.5 (the vertex shader's oD1).
    @location(10) tsl: vec3<f32>,
    // The eye distance, for the vertex (range) fog of bump-mapping mode.
    @location(11) range: f32,
    // Scenery: the transformed normal's length, which scales every N.L (NORMALIZENORMALS off); 1 for actors.
    @location(12) nscale: f32,
    // Actors: x the snow settled on them (client/storm.rs settle, 0..1); y (Timeless XI) the mud on them here, its
    // amount x how low on the body this is (client/timeless/mud.rs); 0 for scenery.
    // z (Timeless XI) the vines and moss glowing (client/timeless/overgrowth.rs) in thousandths, plus 0.25 + half how
    // freshly shed the bark is (client/timeless/bark.rs); w how dried the mud is (the fraction, over 0.999) plus a move
    // being readied in thousandths (client/timeless/ready.rs).
    @location(13) snow: vec4<f32>,
    // Timeless XI: actors, the texture's number in the model (`/look` debug colours, SkinMesh::build). Scenery (Trees):
    // the placement's kind in bits 0..7 (0 none, 1 a tree, 2 grass or a bush: render/mod.rs tree_class) and how far
    // it has faded out in bits 8..15 (0 shown .. 255 gone); tsl.x then holds how far out in the canopy it is.
    @location(14) @interpolate(flat) piece: u32,
};

// Timeless XI (Trees, scenery only): the placement's kind, its fade (0 shown .. 1 gone) and the canopy (0 by the
// trunk .. 1 the outside), as vs_main packs them.
fn fol_kind(in: VertexOut) -> u32 {
    return in.piece & 0xffu;
}
fn fol_fade(in: VertexOut) -> f32 {
    return f32((in.piece >> 8u) & 0xffu) / 255.0;
}
fn fol_canopy(in: VertexOut) -> f32 {
    return in.tsl.x;
}

// Timeless XI (Trees): whether a part is on (trees.x bits).
fn tree_on(bit: u32) -> bool {
    return (u32(u.trees.x) & bit) != 0u;
}

// The draw distance trees and grass are cut at: the zone's D (none at 0), a quarter further for trees with Far.
fn tree_far(kind: u32) -> f32 {
    let far = u.area_info.z;
    return select(far, far * 1.25, kind == 1u && tree_on(16u));
}

// Wind on a tree or grass vertex at `world`, `h` yalms above its origin, `r` out from its trunk's axis: the whole
// tree bends with the wind (more the higher), gusting slowly and out of step with its neighbours; leaves away from
// the trunk flutter. Grass sways quicker and from the root. Only cut-out models' vertices (`leafy`: leaves and
// fronds, vertex flag 4) flutter: the flutter varies with the vertex's place, so on bark it rippled the trunks
// (owner 2026-12-15); the trunk and branches just bend with the tree.
fn tree_sway(kind: u32, origin: vec3<f32>, world: vec3<f32>, h: f32, r: f32, leafy: bool) -> vec3<f32> {
    let t = u.trees.y;
    let k = u.trees.z;
    let dir = vec3<f32>(cos(u.trees.w), 0.0, sin(u.trees.w));
    let phase = origin.x * 0.31 + origin.z * 0.17;
    if (kind == 2u) {
        let g = clamp(h / 0.9, 0.0, 1.0);
        let s = sin(t * 2.1 + phase + world.x * 0.6) * 0.6 + sin(t * 3.7 + world.z * 0.9) * 0.4;
        return dir * (0.05 + 0.07 * k) * g * (0.6 + s);
    }
    let hh = clamp(h, 0.0, 30.0);
    let bend = min(0.0016 * pow(hh, 1.6), 0.9) * k;
    let gust = 0.55 + 0.45 * sin(t * 0.55 + phase) * sin(t * 0.21 + phase * 1.7);
    let back = sin(t * 1.3 + phase * 2.0) * 0.25;
    var d = dir * bend * (gust + back);
    let leaf = select(0.0, clamp((r - 0.8) / 2.5, 0.0, 1.0) * clamp(h / 3.0, 0.0, 1.0), leafy);
    let f = vec3<f32>(sin(t * 4.3 + world.x * 1.7 + world.y), sin(t * 3.1 + world.y * 1.3) * 0.5, sin(t * 5.2 + world.z * 1.9));
    d = d + f * (0.025 + 0.02 * k) * leaf;
    return d;
}

fn dnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let w = f * f * (3.0 - 2.0 * f);
    let h = fract(sin(vec4<f32>(dot(i, vec2<f32>(127.1, 311.7)), dot(i + vec2<f32>(1.0, 0.0), vec2<f32>(127.1, 311.7)),
        dot(i + vec2<f32>(0.0, 1.0), vec2<f32>(127.1, 311.7)), dot(i + vec2<f32>(1.0, 1.0), vec2<f32>(127.1, 311.7)))) * 43758.5453);
    return mix(mix(h.x, h.y, w.x), mix(h.z, h.w, w.x), w.y);
}

// Timeless XI (Dappled Sunlight): the sun on the ground at `p` through the trees above it. 1 in the open; under a
// canopy (where the sun's ray from `p` passes through it) mostly shade, with flecks of sun where the leaves part,
// moving as the tree sways. The same as render/cover.rs's, so the grass is dappled with the ground.
fn dapple(p: vec3<f32>, sun: vec3<f32>) -> f32 {
    if (!tree_on(32u) || sun.y < 0.1) {
        return 1.0;
    }
    var shade = 1.0;
    for (var i = 0u; i < 16u; i++) {
        let c = u.canopy[i];
        if (c.w <= 0.0) {
            continue;
        }
        let top = c.y - c.w * 0.65;
        let up = p.y - top;
        if (up <= 0.0) {
            continue;
        }
        let q = p.xz - sun.xz * (up / sun.y);
        let r = length(q - c.xz) / (1.5 + 0.2 * c.w);
        if (r >= 1.0) {
            continue;
        }
        let sway = vec2<f32>(sin(u.trees.y * 0.6 + c.x), cos(u.trees.y * 0.5 + c.z)) * 0.15 * u.trees.z;
        let n = dnoise((q + sway) * 1.3) * 0.6 + dnoise(q * 3.1 + sway * 2.0) * 0.4;
        let holes = smoothstep(0.56, 0.68, n);
        let inside = 1.0 - smoothstep(0.75, 1.0, r);
        shade = min(shade, mix(1.0, mix(0.3, 1.0, holes), inside * 0.9 * u.canopy_weight[i / 4u][i % 4u]));
    }
    return mix(1.0, shade, smoothstep(0.10, 0.18, sun.y));
}

// A continuous high cloud track, independent of ground gusts. Four orbits
// per hour make the shader clock wrap without a jump. Speed stays near 1.2 yalms/s.
fn cloud_cover(p: vec3<f32>, sun: vec3<f32>) -> f32 {
    let cov = u.land.x;
    // Preserve legacy lighting outside the two outdoor HD zones.
    if (!tree_on(128u)) { return 0.0; }
    if (cov <= 0.001 || sun.y <= 0.05) { return 0.0; }
    let phase = u.land.w * (6.2831853 / 900.0);
    let drift = 170.0 * vec2<f32>(sin(phase), cos(phase));
    let s = (p.xz - drift - 38.0 * sun.xz) / 86.0;
    let n = dnoise(s) * 0.69 + dnoise(s * 2.13 + vec2<f32>(17.0, 5.0)) * 0.24
        + dnoise(s * 4.27 + vec2<f32>(3.0, 9.0)) * 0.07;
    let edge = 0.76 - 0.50 * cov;
    let shade = smoothstep(edge - 0.16, edge + 0.16, n);
    return 0.38 * shade * smoothstep(0.0, 0.25, cov) * smoothstep(0.05, 0.28, sun.y);
}

// Timeless XI (Ronfaure looks): the wind seen across a meadow, bright silvery bands rolling along the wind's heading
// as the gusts lay the grass over and it catches the light, coming in patches (0 .. 1). render/cover.rs's tufts show
// the same bands.
fn wind_waves(p: vec3<f32>) -> f32 {
    let w = u.land.z;
    if (w <= 0.0) {
        return 0.0;
    }
    let dir = vec2<f32>(cos(u.trees.w), sin(u.trees.w));
    let along = dot(p.xz, dir);
    let across = dot(p.xz, vec2<f32>(-dir.y, dir.x));
    let t = u.land.w;
    let phase = along * 0.11 - t * 1.6 + dnoise(vec2<f32>(across * 0.03, along * 0.01)) * 3.0;
    let band = pow(0.5 + 0.5 * sin(phase), 6.0);
    let gate = smoothstep(0.35, 0.75, dnoise(vec2<f32>(along * 0.012 - t * 0.15, across * 0.02)));
    return band * gate * w;
}

// Timeless XI (Ronfaure looks): the zone's grassy ground made a meadow all the way to the horizon, under and past the
// grass tufts (render/cover.rs, 30 yalms): what the texture paints green (as cover's `greenness`) takes fine blades and
// clumps (fading with distance so it never shimmers), broad drifts of colour as the tufts have, and the wind's waves.
fn meadow(rgb: vec3<f32>, t: vec4<f32>, p: vec3<f32>) -> vec3<f32> {
    let k = u.land.y;
    if (k <= 0.0) {
        return rgb;
    }
    let g = to_gamma(t.rgb) * 255.0;
    let green = clamp(((g.g - g.r) * 16.0 + (g.g - 0.5 * (g.r + g.b)) * 5.0) / 255.0, 0.0, 1.0)
        * step(g.r + 2.0, g.g) * step(g.r + g.b + 8.0, 2.0 * g.g);
    if (green <= 0.0) {
        return rgb;
    }
    let d = distance(p, u.eye.xyz);
    // Keep the meadow continuous across 64-yalm boundaries.
    let pw = p.xz;
    let hue = dnoise(p.xz / 14.0 + vec2<f32>(77.0, 3.0));
    let tone = vec3<f32>(0.96 + 0.1 * hue, 1.0 + 0.03 * hue, 1.05 - 0.15 * hue);
    let fine = 1.0 - smoothstep(10.0, 35.0, d);
    let mid = 1.0 - smoothstep(50.0, 160.0, d);
    let blades = 0.5 + ron_grain(pw * 6.8) * 0.36 + ron_grain(pw * 13.2) * 0.24;
    let tufts = dnoise(pw * 2.2 + vec2<f32>(9.0, 4.0));
    let clump = dnoise(p.xz / 3.0 + vec2<f32>(31.0, 7.0));
    let m = 1.0 + (blades - 0.5) * 0.38 * fine + (tufts - 0.5) * 0.26 * mid + (clump - 0.5) * 0.18;
    var c = rgb * tone * m;
    let wave = wind_waves(p);
    let silver = vec3<f32>(dot(c, vec3<f32>(0.3, 0.55, 0.15))) * vec3<f32>(1.12, 1.2, 1.08) + vec3<f32>(0.05);
    c = mix(c, silver, wave * 0.38);
    return mix(rgb, clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), clamp(green * 1.5, 0.0, 1.0) * k);
}

// How leafy a texel is (green over red and blue), for the light through the leaves and the canopy's shade.
fn leafy(t: vec4<f32>) -> f32 {
    return smoothstep(0.03, 0.12, t.g - 0.5 * (t.r + t.b));
}

// Ronfaure meadow only. Work in world yalms, before rain, snow and fog.
// A small integer hash avoids the seams of wrapping high-frequency coordinates.
fn ron_seed(cell: vec2<i32>) -> vec2<f32> {
    var h = bitcast<vec2<u32>>(cell);
    h = h * vec2<u32>(1597334677u, 3812015801u);
    h = (h ^ h.yx) * vec2<u32>(2246822519u, 3266489917u);
    h = (h ^ (h >> vec2<u32>(16u))) * vec2<u32>(3266489917u, 2246822519u);
    return vec2<f32>(h >> vec2<u32>(8u)) * (1.0 / 16777216.0);
}

// Continuous simplex noise. Overlapping radial kernels avoid stamping a
// discrete blade or stone at each regularly spaced cell centre.
fn ron_grain(p: vec2<f32>) -> f32 {
    let cell = floor(p + (p.x + p.y) * 0.366025404);
    let a = p - cell + (cell.x + cell.y) * 0.211324865;
    let step1 = select(vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), a.x > a.y);
    let b = a - step1 + 0.211324865;
    let c = a - 0.577350269;
    let w = max(vec3<f32>(0.0), 0.5 - vec3<f32>(dot(a,a), dot(b,b), dot(c,c)));
    let g = vec3<f32>(
        dot(a, ron_seed(vec2<i32>(cell)) - 0.5),
        dot(b, ron_seed(vec2<i32>(cell + step1)) - 0.5),
        dot(c, ron_seed(vec2<i32>(cell + 1.0)) - 0.5));
    return 118.0 * dot(w * w, w * w * g);
}

fn ron_surface(base: vec3<f32>, pos: vec2<f32>, texel: vec3<f32>, dist: f32) -> vec3<f32> {
    // A small continuous warp breaks up alignment between scales. Keep
    // everything in world space so the grain stays still as the camera moves.
    let warp = vec2<f32>(ron_grain(pos * 1.23), ron_grain(pos * 1.67 + 8.3));
    let q = pos + warp * 0.095;
    let moss = ron_grain(q * 3.1);
    let turn = mat2x2<f32>(vec2<f32>(0.8, 0.6), vec2<f32>(-0.6, 0.8));
    let fleck = ron_grain(turn * q * 10.7);
    let grass = smoothstep(0.005, 0.085, texel.g - texel.r);
    let tint = mix(vec3<f32>(0.07, 0.02, -0.05), vec3<f32>(-0.05, 0.05, -0.08), grass);
    var detail = vec3<f32>(0.16 * moss + 0.18 * fleck) + tint * warp.x;
    if (dist < 11.0) {
        let grit = ron_grain(q * 26.3);
        let grain = ron_grain(turn * q * 52.7);
        detail += 0.25 * grit * (1.0 - smoothstep(3.0, 11.0, dist));
        detail += 0.26 * grain * (1.0 - smoothstep(1.5, 5.5, dist));
    }
    return base * (1.0 + detail);
}

fn ron_floor(rgb: vec3<f32>, p: vec3<f32>, texel: vec3<f32>, dist: f32, slope: f32) -> vec3<f32> {
    // Restrict detail to earth and grass. Leave grey paving and the river alone.
    let soil = smoothstep(0.013, 0.096, max(texel.g, texel.r) - texel.b)
        * (1.0 - smoothstep(0.065, 0.17, texel.r - texel.g));
    let fade = soil * smoothstep(0.63, 0.95, slope) * (1.0 - smoothstep(12.0, 26.0, dist));
    if (fade < 0.002) { return rgb; }

    // Share the sixteen nearby canopy anchors. Reject trees on a different terrace.
    var best = 100.0;
    var root_weight = 0.0;
    var delta = vec2<f32>(0.0);
    var height = 0.0;
    for (var j = 0u; j < 16u; j++) {
        let tree = u.canopy[j];
        let offset = p.xz - tree.xz;
        let r2 = dot(offset, offset);
        if (tree.w >= 4.0 && r2 < best && abs(tree.y - p.y) < 1.1 + 0.19 * sqrt(r2)) {
            best = r2;
            delta = offset;
            height = tree.w;
            root_weight = u.canopy_weight[j / 4u][j % 4u];
        }
    }
    let r = sqrt(best);
    let size = clamp(height * 0.055, 0.45, 1.25);
    let canopy = 1.0 - smoothstep(0.6, 2.1 + size * 2.8, r);
    let mottle = dnoise(p.xz * 1.24);
    let fines = dnoise(p.xz * 12.9) - 0.5;
    let near = 1.0 - smoothstep(6.0, 16.0, dist);
    let fringe = (1.0 - smoothstep(0.02, 0.135, abs(texel.r - texel.g))) * (mottle - 0.5);
    var c = ron_surface(rgb, p.xz, texel, dist) * (1.0 + 0.12 * (mottle - 0.5));
    c *= vec3<f32>(1.0 - 0.18 * fringe, 1.0 + 0.22 * fringe, 1.0 - 0.13 * fringe);
    let bare_soil = c;
    if (canopy > 0.0) {
        let contact = 1.0 - smoothstep(0.15, size * 1.34, r);
        c *= (1.0 - 0.32 * contact - 0.09 * canopy);
        // Asymmetric buttress ridges with a dark trough on the downhill edge.
        if (r < 2.1 * size && r > 0.02) {
            let angle = atan2(delta.y, delta.x);
            let ridge = sin(5.0 * angle + 1.6 * sin(3.0 * angle) + 2.6 * mottle + r);
            let length_mask = 1.0 - smoothstep(0.35, 1.05 + mottle, r / size);
            let raised = smoothstep(0.58, 0.98, ridge) * length_mask;
            let shadow = smoothstep(0.22, 0.85, ridge) * length_mask;
            let bark = dot(c, vec3<f32>(0.30, 0.58, 0.12)) * vec3<f32>(1.2, 0.87, 0.61);
            c = mix(c * (1.0 - 0.33 * shadow), bark * (1.08 + fines * 0.34), raised);
        }
        // Scatter small, tapered leaf silhouettes in pockets of sheltered ground.
        if (near > 0.0) {
            let grid = p.xz * 3.7;
            let seed = ron_seed(vec2<i32>(floor(grid)));
            let a = seed.x * 6.283185;
            let axis = vec2<f32>(cos(a), sin(a));
            let v = fract(grid) - 0.5 + 0.34 * (seed - 0.5);
            let q = vec2<f32>(dot(v, axis), dot(v, vec2<f32>(-axis.y, axis.x)));
            let edge = abs(q.y + 0.023 * sin(q.x * 12.0)) * 2.4 + abs(q.x) * 0.85;
            let mask = (1.0 - smoothstep(0.165, 0.215, edge)) * near * canopy
                * smoothstep(0.44, 0.72, seed.y * 0.61 + mottle * 0.59);
            let hue = mix(vec3<f32>(0.82, 0.55, 0.34), vec3<f32>(1.63, 1.18, 0.53), seed.x);
            c = mix(c, hue * dot(c, vec3<f32>(0.3, 0.6, 0.1)), mask);
        }
        c = mix(bare_soil, c, root_weight);
    }
    return mix(rgb, clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), fade);
}

fn ron_tree(rgb: vec3<f32>, v: VertexOut, t: vec4<f32>) -> vec3<f32> {
    let p = v.snow.xyz;
    let near = 1.0 - smoothstep(6.0, 25.0, v.range);
    let colour = to_gamma(t.rgb);
    let leaf = smoothstep(0.012, 0.085, colour.g - (colour.r + colour.b) * 0.5);
    let cluster = ron_grain(p.xz * 0.81 + p.y * vec2<f32>(0.31, 0.72));
    let outer = clamp(fol_canopy(v) * 0.76 + 0.26 + cluster * 0.34, 0.0, 1.0);
    let hue = mix(vec3<f32>(0.81, 1.03, 0.94), vec3<f32>(1.22, 1.21, 0.94), outer);
    let sunlit = clamp(u.sun_color.g, 0.0, 1.0);
    var crown = rgb * hue + colour * vec3<f32>(0.10, 0.15, 0.059) * sunlit;
    // Preserve the painted hue in backlit leaves without clipping to neon green.
    crown /= 1.0 + 0.38 * max(0.0, crown.g - 0.46);
    var wood = rgb * vec3<f32>(1.15, 1.09, 1.01);
    if (near > 0.0) {
        let fleck = ron_grain(p.xy * 6.4 + p.z * vec2<f32>(4.2, -2.7));
        crown *= 1.0 + near * (0.19 * fleck + 0.16 * cluster);
        if (leaf < 0.99) {
            // Two overlapping projections keep longitudinal furrows continuous around the trunk.
            let h = p.y;
            let warp = 0.038 * cluster + 0.012 * fleck;
            let q = p.xz + vec2<f32>(warp, -warp);
            let a = vec2<f32>(q.x + 0.36 * q.y, h);
            let b = vec2<f32>(q.y - 0.36 * q.x, h);
            let ridge = ron_grain(a * vec2<f32>(6.3, 0.95)) + ron_grain(b * vec2<f32>(7.4, 1.1));
            let fibre = ron_grain(a * vec2<f32>(28.0, 4.8)) + ron_grain(b * vec2<f32>(32.0, 5.3));
            let crack = 1.0 - smoothstep(0.025, 0.15, abs(ridge - 0.22 + 0.11 * fibre));
            let grain = 1.0 + 0.32 * ridge + 0.27 * fibre + 0.14 * fleck - 0.32 * crack;
            let moss = (1.0 - smoothstep(0.10, 2.45, v.tsl.y + 0.73 * cluster))
                * smoothstep(-0.23, 0.32, fleck + 0.4 * cluster + 0.22 * fibre);
            let bark = wood * vec3<f32>(1.26, 1.19, 1.09) + colour * sunlit * 0.095;
            let damp = vec3<f32>(0.84, 1.24, 0.65) * bark.g;
            wood = mix(wood, mix(bark, damp, moss * 0.84) * max(0.36, grain), near);
        }
    }
    return clamp(mix(wood, crown, leaf), vec3<f32>(0.0), vec3<f32>(1.0));
}



// Recover foliage coverage lost in distant mips. Match the solid and fringe passes.
fn ron_leaf_alpha(v: VertexOut, alpha: f32, texel: vec4<f32>) -> f32 {
    if (!tree_on(64u) || fol_kind(v) != 1u || (v.area & 0x7fffu) != 0u) { return alpha; }
    let far_gain = smoothstep(12.0, 52.0, v.range);
    return alpha * (1.0 + leafy(texel) * (0.12 + 0.21 * far_gain));
}

// A 4 x 4 ordered dither, for fading trees in without sorting them.
fn bayer4(p: vec2<f32>) -> f32 {
    let x = u32(p.x) & 3u;
    let y = u32(p.y) & 3u;
    let m = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    return (m[y * 4u + x] + 0.5) / 16.0;
}

// Ours (Night Lighting Modern): a point light's intensity (the table's, plights[2 (s - 1) + 1].w) for slot s + 1,
// scaled by its slot's level and, for a warm (firelight) colour, a flicker. Original: the table's as it is.
// Modern night: a warm lamp's flame flicker (1 otherwise). Kept gentle: a whole floor pulsing reads as a fault.
fn flame(s: u32, c: vec4<f32>) -> f32 {
    if (u.night.x < 0.5 || !(c.r > c.b * 1.3 && c.r > 0.0)) {
        return 1.0;
    }
    let f = f32(s - 1u);
    return 1.0 + 0.035 * sin(u.night.y * 7.7 + f * 1.93) + 0.025 * sin(u.night.y * 17.3 + f * 4.1);
}

// A lamp's level without the flicker (the slot's fade on Modern nights).
fn lw_base(s: u32, c: vec4<f32>) -> f32 {
    if (u.night.x < 0.5) {
        return c.w;
    }
    let i = s - 1u;
    return c.w * u.slot_scale[i / 4u][i % 4u];
}

fn lw(s: u32, c: vec4<f32>) -> f32 {
    return lw_base(s, c) * flame(s, c);
}

// FUN_100c94a0: of the floor's lights, the strongest w = 1 / max(d^2 Att2, 1e-4) at the actor's position within
// its range (an unlit one competes too), as a directional light from the lamp: C x w x max(N.L, 0).
fn actor_lamp(packed: u32, pos: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var best = 0.0;
    var col = vec3<f32>(0.0);
    var dir = vec3<f32>(0.0);
    for (var k = 0u; k < 4u; k = k + 1u) {
        let s = (packed >> (8u * k)) & 0xffu;
        if (s == 0u) { continue; }
        let a = plights[2u * (s - 1u)];
        let c = plights[2u * (s - 1u) + 1u];
        let l = a.xyz - pos;
        let d2 = dot(l, l);
        if (sqrt(d2) > a.w) { continue; }
        // The strongest lamp by its steady level: with the flicker in the choice two near-equal lamps took turns
        // every flicker, the light on characters swinging between them (Windurst Woods' Boneworkers' Guild).
        let cw = lw_base(s, c);
        // A lamp put out (Modern: its slot at 0) gives no light, nor takes the place of one that does.
        if (u.night.x > 0.5 && cw <= 0.0) { continue; }
        let att2 = select(1.0, 1.0 / cw, cw > 0.0);
        let wt = 1.0 / max(d2 * att2, 1e-4);
        if (wt > best) {
            best = wt;
            col = boost(c.rgb) * wt * flame(s, c);
            dir = l * inverseSqrt(max(d2, 1e-12));
        }
    }
    return col * max(dot(n, dir), 0.0);
}

// Settings' Light Shading Smooth (ours, u.modes.y = 1): the D3D8 term per pixel with the distance floored at 1 and a
// smooth window over the range instead of the hard cut (not retail; retail's per-vertex lights draw triangles of
// light on coarse walls).
fn point_lights(lights: vec4<u32>, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    if (u.modes.y < 0.5) {
        return sum;
    }
    for (var k = 0u; k < 4u; k = k + 1u) {
        let s = lights[k];
        if (s == 0u) { continue; }
        let a = plights[2u * (s - 1u)];
        let c = plights[2u * (s - 1u) + 1u];
        let l = a.xyz - p;
        let d2 = dot(l, l);
        let r2 = a.w * a.w;
        if (d2 >= r2) { continue; }
        let q = d2 / r2;
        let win = (1.0 - q * q) * (1.0 - q * q);
        sum = sum + boost(c.rgb) * lw(s, c) * max(dot(n, l * inverseSqrt(max(d2, 1e-6))), 0.0) * win / max(d2, 1.0);
    }
    return sum;
}

// Ours (seamless zoning): how much of a point's point lighting is the border's shared light (1 at the face, 0 from
// border_info.y away; none beyond border_c.w sideways or with no lights).
fn border_w(p: vec3<f32>) -> f32 {
    if (u.border_info.x < 0.5) { return 0.0; }
    let o = p - u.border_c.xyz;
    let along = dot(o, u.border_face.xyz);
    let side = o - u.border_face.xyz * along;
    if (length(side.xz) > u.border_c.w) { return 0.0; }
    return 1.0 - smoothstep(0.4 * u.border_info.y, u.border_info.y, abs(along));
}

// The border's shared lights at p, per pixel (as point_lights, Smooth), brighter at night as the lamps' slots are.
// Soften the carried light at arm's length. An upright wall can get far
// closer to this light than the floor. Preserve the pool on horizontal ground.
fn carried_falloff(n: vec3<f32>, d2: f32) -> f32 {
    let wall = 1.0 - smoothstep(0.22, 0.80, abs(n.y));
    return 1.0 / (max(d2, 1.0) + 13.0 * wall);
}

fn border_points(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    let k = select(1.0, 1.0 + 0.6 * u.night.z, u.night.x > 0.5);
    let cnt = u32(u.border_info.x + 0.5);
    for (var i = 0u; i < cnt; i = i + 1u) {
        let a = u.border[2u * i];
        let c = u.border[2u * i + 1u];
        let l = a.xyz - p;
        let d2 = dot(l, l);
        let r2 = a.w * a.w;
        if (d2 >= r2) { continue; }
        let q = d2 / r2;
        let win = (1.0 - q * q) * (1.0 - q * q);
        // The shared light list may include the same carried light in this zone's frame.
        let carried = u.own_b.w > 0.0 && all(a == u.own_a);
        let falloff = select(1.0 / max(d2, 1.0), carried_falloff(n, d2), carried);
        sum = sum + boost(c.rgb) * c.w * k * max(dot(n, l * inverseSqrt(max(d2, 1e-6))), 0.0) * win * falloff;
    }
    return sum;
}

// Ours: the player's own light at p, per pixel (as border_points): kept off the scenery's per-vertex light places,
// where on coarse ground (East Sarutabaruta's field) no vertex fell in its range and its pool came and went.
fn own_point(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let c = u.own_b;
    if (c.w <= 0.0) { return vec3<f32>(0.0); }
    let a = u.own_a;
    let l = a.xyz - p;
    let d2 = dot(l, l);
    let r2 = a.w * a.w;
    if (d2 >= r2) { return vec3<f32>(0.0); }
    let k = select(1.0, 1.0 + 0.6 * u.night.z, u.night.x > 0.5);
    let q = d2 / r2;
    let win = (1.0 - q * q) * (1.0 - q * q);
    return boost(c.rgb) * c.w * k * max(dot(n, l * inverseSqrt(max(d2, 1e-6))), 0.0) * win * carried_falloff(n, d2);
}

// Retail's fixed function (FUN_1017c9c0, D3D8 POINT lights from the table, FUN_10178530: Att0 = Att1 = 0, Att2 =
// 1 / I, Diffuse rgb / 128 or 0 when I <= 0), per vertex: C x I x max(N.L, 0) / d^2 with N the world normal as it
// comes (NORMALIZENORMALS off: `nt`, not unit), none past the range.
fn ff_points(lights: vec4<u32>, p: vec3<f32>, nt: vec3<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var k = 0u; k < 4u; k = k + 1u) {
        let s = lights[k];
        if (s == 0u) { continue; }
        let a = plights[2u * (s - 1u)];
        let c = plights[2u * (s - 1u) + 1u];
        let l = a.xyz - p;
        let d2 = max(dot(l, l), 1e-12);
        if (d2 > a.w * a.w) { continue; }
        // Ours: faded out over the last quarter of the range instead of retail's hard cut. Per vertex, the cut lit a
        // whole wall triangle at once as a corner came in range, so a moving light (Carry a Light) switched big
        // triangles on and off as you walked.
        let edge = 1.0 - smoothstep(0.75, 1.0, sqrt(d2) / max(a.w, 1e-3));
        sum = sum + boost(c.rgb) * lw(s, c) * max(dot(nt, l) * inverseSqrt(d2), 0.0) / d2 * edge;
    }
    return sum;
}

// Config 0017's type-3 meshes (the vertex shaders at 0x10376ff8.. for 0..4 lights, built by FUN_10178250): in object
// space, c11..c14 = the light position x placement +0x80 (the placement's inverse, T(-p) Rz Ry Rx S^-1, even on a
// voyage) against the vertex v0 and its raw normal v3: sum_k c15..c17[k] x max(N.(P - V), 0) / d^3 x (d^2 <= c18[k]
// = Range^2), c15..c17 the boosted Diffuse x I per lane (zeroed per draw). So a placement scaled by s sees I s^2 / d^2
// and the range R s. `inv`'s columns are the rows of the inverse of the placement's 3 x 3 part, `t` its translation.
// The inverse's row for axis `a` of a placement S Rx Ry Rz T (`b`, `c` the next two axes in turn).
fn inv_axis(a: vec3<f32>, b: vec3<f32>, c: vec3<f32>) -> vec3<f32> {
    let s2 = dot(a, a);
    if (s2 > 0.0) {
        return a / s2;
    }
    let n = cross(b, c);
    return n * inverseSqrt(max(dot(n, n), 1e-30));
}

fn bump_points(lights: vec4<u32>, v: vec3<f32>, n: vec3<f32>, inv: mat3x3<f32>, t: vec3<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var k = 0u; k < 4u; k = k + 1u) {
        let s = lights[k];
        if (s == 0u) { continue; }
        let a = plights[2u * (s - 1u)];
        let c = plights[2u * (s - 1u) + 1u];
        let r = (a.xyz - t) * inv - v;
        let d2 = max(dot(r, r), 1e-12);
        if (d2 > a.w * a.w) { continue; }
        // Ours: faded over the last quarter of the range (see ff_points).
        let edge = 1.0 - smoothstep(0.75, 1.0, sqrt(d2) / max(a.w, 1e-3));
        sum = sum + boost(c.rgb) * lw(s, c) * max(dot(r, n) * inverseSqrt(d2) / d2, 0.0) * edge;
    }
    return sum;
}

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    var model = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
    let part = u32(v.band.z);
    if (part != 0u) {
        model = model * part_matrix(part);
    }
    // FUN_1017c9c0 for scene slot type 3 while a voyage runs: the instance through V.
    let voyaged = v.band.w != 0.0;
    if (voyaged) {
        model = u.voyage * model;
    }
    // FUN_10175ac0 binds position buffer trunc((N - 1) s) = pos + k delta (render/sway.rs writes k).
    var pos = v.pos;
    // CPU-posed head corners reuse the scenery-only delta slot.
    let mane = (v.flags & 0x80000040u) == 0x80000040u;
    let di = select(v.flags >> 8u,0u,mane);
    let bumped = (v.flags & 2u) != 0u;
    if (di != 0u && !bumped) {
        pos = pos + bitcast<f32>(v.area.y) * deltas[di - 1u].xyz;
    }
    var world = model * vec4<f32>(pos, 1.0);
    // Timeless XI (Trees): the wind in the trees and grass, and their fade in at the draw distance.
    let kind = v.area.w;
    // Interpolate the unswayed position through the unused actor snow channels on scenery.
    let rest_position = world.xyz;
    var tree_height = 0.0;
    var canopy = 0.0;
    var fade = 0.0;
    if (kind != 0u) {
        let o = select(v.m3.xyz, (u.voyage * v.m3).xyz, voyaged);
        let up = o.y - world.y;
        tree_height = up;
        if (kind == 1u && tree_on(64u)) {
            // Slight buttress at the foot, anchored to the placement. Keep distant branches unchanged.
            let radial = world.xz - o.xz;
            let base = (1.0 - smoothstep(0.05, 2.35, up)) * (1.0 - smoothstep(1.15, 2.1, length(radial)));
            let flare = radial * base * (0.085 + 0.04 * sin(radial.x * 8.0 + radial.y * 5.0));
            world += vec4<f32>(flare.x, 0.0, flare.y, 0.0);
        }
        let r = length(world.xz - o.xz);
        canopy = clamp(r / max(2.5, 0.4 * up), 0.0, 1.0);
        if (tree_on(1u)) {
            world = vec4<f32>(world.xyz + tree_sway(kind, o, world.xyz, up, r, (v.flags & 4u) != 0u), 1.0);
        }
        let far = tree_far(kind);
        if (tree_on(8u) && far > 0.0) {
            let dd = distance(u.eye.xyz, o);
            fade = clamp((dd - far * 0.86) / (far * 0.14), 0.0, 1.0);
        }
    }
    var out: VertexOut;
    out.clip = u.view_proj * world;
    out.color = v.color;
    out.uv = v.uv;
    out.world = world.xyz;
    // Ours (seamless OwnCut): scenery's `snow` (actors only otherwise) carries the prop's anchor: small scenery (trees,
    // banners) is drawn or not whole, by the cell its origin stands in (w 1). (16 varyings at most: no room of its own.)
    out.snow = select(vec4<f32>(0.0), vec4<f32>((model * vec4<f32>(0.0, 0.0, 0.0, 1.0)).xyz, 1.0), (v.flags & 8u) != 0u);
    if (kind == 1u && u.seam_centre.w > 3.5) {
        out.snow = vec4<f32>((model * vec4<f32>(0.0, 0.0, 0.0, 1.0)).xyz, 2.0);
    }
    // D3D8 lights with the normal through the inverse transpose of the world matrix (its cofactors / det), and with
    // NORMALIZENORMALS off (FUN_1017c9c0 sets it from placement +0xe) uses it as it comes: a placement scaled by s
    // sees N.L / s, and the vertex normal's length counts too.
    let ma = model[0].xyz;
    let mb = model[1].xyz;
    let mc = model[2].xyz;
    let det = dot(ma, cross(mb, mc));
    let nt = (cross(mb, mc) * v.normal.x + cross(mc, ma) * v.normal.y + cross(ma, mb) * v.normal.z) / det;
    let nl = length(nt);
    out.normal = select(vec3<f32>(0.0, 1.0, 0.0), nt / nl, nl > 1e-12);
    out.nscale = select(nl, 1.0, v.area.z != 0u);
    out.range = distance(world.xyz, u.eye.xyz);
    // The bumped vertex shader's oD1 (a colour, so clamped): the sun vector in object space (c4 = -(sun direction x
    // the inverse world)) against the object-space T, B = N x T and N, unnormalised. On a voyage FUN_1017c9c0 takes
    // the transpose of world x V (D3DXMatrixTranspose) as the inverse: no 1 / s^2.
    if (bumped && di != 0u) {
        let t = deltas[di - 1u].xyz;
        let n = v.normal;
        let b = cross(n, t);
        var sun = u.sun.xyz;
        let slot = v.area.x;
        if (slot != 0u && areas[slot].sun.w > 0.5) {
            sun = areas[slot].sun.xyz;
        }
        let ws = -sun;
        var l = vec3<f32>(dot(cross(mb, mc), ws), dot(cross(mc, ma), ws), dot(cross(ma, mb), ws)) / det;
        if (voyaged) {
            l = vec3<f32>(dot(ma, ws), dot(mb, ws), dot(mc, ws));
        }
        out.tsl = clamp(0.5 * vec3<f32>(dot(t, l), dot(b, l), dot(n, l)) + 0.5, vec3<f32>(0.0), vec3<f32>(1.0));
    }
    // Retail's point lights per vertex (Light Shading Retail): fixed function in world space, the bumped path in the
    // placement's object space (oT3's lamp part, x vc, interpolated unclamped; t3 clamps it per pixel). Fixed
    // function clamps the vertex colour, so its part is clamped here.
    if (u.modes.y < 0.5 && any(v.lights != vec4<u32>(0u))) {
        if (bumped && di != 0u) {
            // Placement +0x80 (FUN_10179430): T(-p) Rz(-z) Ry(-y) Rx(-x) S(1 / s), so row k is the placement's axis
            // k over s_k^2; a zero scale takes 1 (the unit axis, from the other two).
            let ba = v.m0.xyz;
            let bb = v.m1.xyz;
            let bc = v.m2.xyz;
            let inv = mat3x3<f32>(inv_axis(ba, bb, bc), inv_axis(bb, bc, ba), inv_axis(bc, ba, bb));
            out.point = v.color.rgb * bump_points(v.lights, v.pos, v.normal, inv, v.m3.xyz);
        } else {
            out.point = clamp(v.color.rgb * ff_points(v.lights, world.xyz, out.normal * out.nscale), vec3<f32>(0.0), vec3<f32>(1.0));
        }
    }
    // Timeless XI (Trees): the kind, fade and canopy for the fragment shaders (a '_' mesh is never drawn bumped).
    if (kind != 0u) {
        out.piece = kind | (u32(round(fade * 255.0)) << 8u);
        out.tsl = vec3<f32>(canopy, select(0.0, tree_height, tree_on(64u)), 0.0);
    }
    out.depth = out.clip.w;
    out.flash = vec2<f32>(0.0, 1.0);
    // The glass faces away from the bulb. Use the live local lamp level
    // without the surface normal, on the panel itself (no floating sprite).
    if ((v.flags & 32u) != 0u) {
        // The field-side fixture uses a baked halo with no table bulb.
        // Follow the sun across dusk/dawn, including the retail night mode.
        out.flash.x = 0.92 * (1.0 - smoothstep(-0.12, 0.08, u.two[0].y));
    } else if ((v.flags & 16u) != 0u) {
        for (var j = 0u; j < 4u; j++) {
            let slot = v.lights[j];
            if (slot == 0u) { continue; }
            let bulb = plights[2u * (slot - 1u)];
            let power = plights[2u * (slot - 1u) + 1u];
            if (distance(bulb.xyz, v.m3.xyz) < min(3.5, bulb.w)) {
                out.flash.x = max(out.flash.x, smoothstep(0.0, 1.0, lw_base(slot, power)));
            }
        }
    }
    out.tint = vec3<f32>(1.0);
    if (kind == 1u && tree_on(64u)) {
        out.snow = vec4<f32>(rest_position, 0.0);
    }
    out.lights = v.lights;
    let ev10 = u32(u.area_info.x);
    if mane {
        // The CPU face batches carry head coordinates in the flag word.
        // Record that fact separately. Bit 8 also controls skin lighting
        // and must keep its existing value for studio portraits.
        out.piece=512u;
        out.tsl=vec3<f32>(f32((v.flags>>8u)&255u)/255.,f32((v.flags>>16u)&255u)/255.,f32((v.flags>>24u)&127u)/127.);
    }
    // Fitted Mithra 5 fibres and Galka fur use disjoint UV tiles. Blue and
    // normal scale are unused in actor lighting. Interpolate across and
    // along the strip without another attribute or material pass.
    // Subdivided shell samples share the underlying UV space. The
    // integer offset keeps them out of the portrait pivot estimate.
    if mane && v.uv.x>=6. && v.uv.x<7. && v.uv.y>=6. && v.uv.y<8. {
        out.uv=fract(v.uv);
        out.nscale=148.+floor(v.uv.y)-6.;
    } else if mane && all(v.uv>=vec2<f32>(3.5)) && all(v.uv<vec2<f32>(5.5)) {
        out.uv=v.uv-vec2<f32>(4.);
    } else if mane && v.uv.x>=64. && v.uv.x<161. && v.uv.y>=64. && v.uv.y<576. {
        out.uv=fract(v.uv);
        out.color.b=(floor(v.uv.x)-64.)/96.;
        out.nscale=140.+f32((u32(v.uv.y)-64u)&255u)/255.;
    } else if mane && v.uv.x>=32. && v.uv.x<41. && v.uv.y>=32. && v.uv.y<2080. {
        let marker=u32(v.uv.y)-32u;
        out.uv=fract(v.uv);
        out.color.b=(floor(v.uv.x)-32.)*.125;
        out.nscale=4.+2.*f32(marker>>5u)+f32(marker&31u)/31.;
    } else if mane && v.uv.x>=8. && v.uv.y>=8. {
        let tile=u32(v.uv.x)-8u;
        out.uv=fract(v.uv);
        out.color.b=f32(tile&1u);
        out.nscale=-1.-2.*f32(tile>>1u)-(floor(v.uv.y)-8.)/3.;
    }
    out.area = select(v.area.x, ev10 | 0x8000u, (v.flags & 1u) != 0u && ev10 != 0u);
    // FUN_1017c9c0's LOD pick: an instance outside its band collapses to nothing.
    let origin = select(v.m3.xyz, (u.voyage * v.m3).xyz, voyaged);
    let d = u.eye.xyz - origin;
    let d2 = dot(d, d);
    if (v.band.y > 0.0 && !(d2 > v.band.x && d2 <= v.band.y)) {
        out.clip = vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    return out;
}

// Skinned actors (ZoneRenderer::pose_actor): model matrix, (alpha, flash ambient, flash fog, lamp lights), (area slot,
// model colour r, g, b), then (quat, translation) per bone.
@group(2) @binding(0) var<storage, read> pose: array<vec4<f32>>;

struct SkinIn {
    @location(0) p0: vec3<f32>,
    @location(1) n0: vec3<f32>,
    @location(2) p1: vec3<f32>,
    @location(3) n1: vec3<f32>,
    @location(4) bones: vec2<u32>,
    @location(5) w: vec2<f32>,
    @location(6) uv: vec2<f32>,
    @location(7) mat: vec2<f32>,
    @location(8) cloth: u32,
};

fn qrot(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

// As character::skin: p = sum(r * (s * pos) + t * w), n = normalize_or_zero(sum(r * normal)); pos and normal come
// pre-weighted; s is the bone's accumulated scale (FUN_100339b0 pass 2).
@vertex
fn vs_skinned(v: SkinIn) -> VertexOut {
    return skin(v);
}

fn skin(v: SkinIn) -> VertexOut {
    let a = 7u + 3u * v.bones.x;
    let b = 7u + 3u * v.bones.y;
    var p = qrot(pose[a], pose[a + 2u].xyz * v.p0) + pose[a + 1u].xyz * v.w.x + qrot(pose[b], pose[b + 2u].xyz * v.p1) + pose[b + 1u].xyz * v.w.y;
    var n = qrot(pose[a], v.n0) + qrot(pose[b], v.n1);
    // A cloth particle (client/cloth.rs): the simulation's normal, and its position when free (w 1 = set).
    // Non-simulated head corners carry a rest-space coat coordinate.
    let coat = (v.cloth & 0x00800000u) != 0u;
    let c = select(v.cloth & 0x007fffffu,0u,coat);   // bits 24-29: the texture's number (Timeless XI debug colours), 30: the face texture
    if (c != 0u) {
        let cp = pose[c];
        let cn = pose[c + 1u];
        if ((v.cloth & 0x80000000u) != 0u && cp.w == 1.0) {
            p = cp.xyz;
        }
        if (cn.w == 1.0) {
            n = cn.xyz;
        }
    }
    let len = length(n);
    let nn = select(vec3<f32>(0.0), n / len, len > 1e-12);
    let model = mat4x4<f32>(pose[0], pose[1], pose[2], pose[3]);
    let world = model * vec4<f32>(p, 1.0);
    var out: VertexOut;
    out.clip = u.view_proj * world;
    // As the CPU path's Unorm8 colour: red the material light factor (0x80 = 1.0), green its cloth flag; alpha
    // 0x80 = opaque.
    out.color = vec4<f32>(round(v.mat.x * 128.0) / 255.0, v.mat.y, 128.0 / 255.0, round(pose[4].x * 128.0) / 255.0);
    out.uv = v.uv;
    if coat {
        out.tsl = vec3<f32>(f32(v.cloth & 255u)/255., f32((v.cloth>>8u)&255u)/255.,
                           f32((v.cloth>>16u)&127u)/127.);
    }
    out.world = world.xyz;
    out.normal = normalize((model * vec4<f32>(nn, 0.0)).xyz);
    out.depth = out.clip.w;
    out.flash = pose[4].yz;
    out.point = actor_lamp(bitcast<u32>(pose[4].w), model[3].xyz, out.normal);
    out.area = u32(pose[5].x);
    // The mud keeps to the legs, belly and flanks (model units above the feet; Y is down), the back stays clean.
    let up = length(model[1].xyz);
    let high = (model[3].y - world.y) / max(up, 1e-4);
    out.snow = vec4<f32>(fract(pose[5].x) / 0.98, pose[6].x * (1.0 - smoothstep(0.7, 1.7, high)), floor(pose[6].y * 1000.0 + 0.5) + 0.25 + 0.5 * pose[6].w, pose[6].z);
    out.tint = pose[5].yzw;
    out.nscale = 1.0;
    // bits 24-29: the texture's number; bit 30: the face texture (Timeless XI, SkinMesh::build) -> piece bit 8.
    // Fitted Mithra 5 fibres and Galka fur use disjoint UV tiles. Blue and
    // normal scale are unused in actor lighting. Interpolate across and
    // along the strip without another attribute or material pass.
    // Subdivided shell samples share the underlying UV space. The
    // integer offset keeps them out of the portrait pivot estimate.
    if coat && v.uv.x>=6. && v.uv.x<7. && v.uv.y>=6. && v.uv.y<8. {
        out.uv=fract(v.uv);
        out.nscale=148.+floor(v.uv.y)-6.;
    } else if coat && all(v.uv>=vec2<f32>(3.5)) && all(v.uv<vec2<f32>(5.5)) {
        out.uv=v.uv-vec2<f32>(4.);
    } else if coat && v.uv.x>=64. && v.uv.x<161. && v.uv.y>=64. && v.uv.y<576. {
        out.uv=fract(v.uv);
        out.color.b=(floor(v.uv.x)-64.)/96.;
        out.nscale=140.+f32((u32(v.uv.y)-64u)&255u)/255.;
    } else if coat && v.uv.x>=32. && v.uv.x<41. && v.uv.y>=32. && v.uv.y<2080. {
        let marker=u32(v.uv.y)-32u;
        out.uv=fract(v.uv);
        out.color.b=(floor(v.uv.x)-32.)*.125;
        out.nscale=4.+2.*f32(marker>>5u)+f32(marker&31u)/31.;
    } else if coat && v.uv.x>=8. && v.uv.y>=8. {
        let tile=u32(v.uv.x)-8u;
        out.uv=fract(v.uv);
        out.color.b=f32(tile&1u);
        out.nscale=-1.-2.*f32(tile>>1u)-(floor(v.uv.y)-8.)/3.;
    }
    out.piece = ((v.cloth >> 24u) & 0x3fu) | (((v.cloth >> 30u) & 1u) << 8u);
    return out;
}

// The shadow silhouette (render/shadow.rs, FUN_100329e0): the actor drawn flat white from its light, through the
// caster's matrix at group 3 (a dynamic offset into the casters' outputs).
@group(3) @binding(0) var<storage, read> sil_vp: mat4x4<f32>;

@vertex
fn vs_skinned_silhouette(v: SkinIn) -> VertexOut {
    var out = skin(v);
    out.clip = sil_vp * vec4<f32>(out.world, 1.0);
    return out;
}

// Real shadows from the sun (render/sunshadow.rs): the actor's depth through the light matrix, and its feet height
// (its origin's y) for the shadow's height fade.
struct SunOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) @interpolate(flat) feet: f32,
};

@vertex
fn vs_skinned_sun(v: SkinIn) -> SunOut {
    let s = skin(v);
    var out: SunOut;
    out.clip = sil_vp * vec4<f32>(s.world, 1.0);
    out.feet = pose[3].y;
    return out;
}

// The sun's depth for our character (or mount) while a lamp map takes it in (ActorGpu::lamp_lit): left out, so the
// lamp's shadow is its main one, while one of those lamps is lit and its live range (at most REACH) reaches the
// character well inside its fade (lampshadow::receive); otherwise drawn as vs_skinned_sun.
@vertex
fn vs_skinned_sun_lamped(v: SkinIn) -> SunOut {
    let sk = skin(v);
    var out: SunOut;
    out.clip = sil_vp * vec4<f32>(sk.world, 1.0);
    out.feet = pose[3].y;
    let centre = pose[3].xyz - vec3<f32>(0.0, 0.9, 0.0);
    for (var j = 0; j < 4; j++) {
        let s = lamp_sh.slots[j];
        if (s == 0u) { continue; }
        let a = plights[2u * (s - 1u)];
        let c = plights[2u * (s - 1u) + 1u];
        if (c.w <= 0.0 || max(c.r, max(c.g, c.b)) <= 0.0) { continue; }
        if (distance(centre, a.xyz) >= lamp_sh.misc.w * min(a.w, lamp_sh.misc.z)) { continue; }
        let q = lamp_sh.vp[j] * vec4<f32>(centre, 1.0);
        if (q.w <= 0.0) { continue; }
        let p = q.xyz / q.w;
        if (abs(p.x) < 1.0 && abs(p.y) < 1.0 && p.z > 0.0 && p.z < 1.0) {
            out.clip = vec4<f32>(0.0, 0.0, 2.0, 1.0);
        }
    }
    return out;
}

@fragment
fn fs_sun_feet(i: SunOut) -> @location(0) vec4<f32> {
    return vec4<f32>(i.feet, 0.0, 0.0, 1.0);
}

// TFACTOR 0x80FFFFFF selected for colour and alpha (textures ignored, so cutouts fill solid).
@fragment
fn fs_silhouette() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}

// The actor shine overlay (scheduler ops 0x40..0x47): U / V scroll, TFACTOR (RGBA 0..1).
struct ShineU {
    uv: vec4<f32>,
    tf: vec4<f32>,
};
@group(3) @binding(0) var<uniform> shine: ShineU;

// The skinned vertices as words (SkinVertex, 21 a vertex: n0 at 3, n1 at 9, bones at 12), for the wrap.
@group(3) @binding(1) var<storage, read> shine_verts: array<u32>;

fn shine_coords(i: u32) -> vec2<f32> {
    let o = 21u * i;
    let w = &shine_verts;
    let n0 = vec3<f32>(bitcast<f32>((*w)[o + 3u]), bitcast<f32>((*w)[o + 4u]), bitcast<f32>((*w)[o + 5u]));
    let n1 = vec3<f32>(bitcast<f32>((*w)[o + 9u]), bitcast<f32>((*w)[o + 10u]), bitcast<f32>((*w)[o + 11u]));
    let a = 7u + 3u * (*w)[o + 12u];
    let b = 7u + 3u * (*w)[o + 13u];
    let n = qrot(pose[a], n0) + qrot(pose[b], n1);
    let len = length(n);
    let nn = select(vec3<f32>(0.0), n / len, len > 1e-12);
    let model = mat4x4<f32>(pose[0], pose[1], pose[2], pose[3]);
    let wn = normalize((model * vec4<f32>(nn, 0.0)).xyz);
    return vec2<f32>(0.5 * wn.x + 0.5 + shine.uv.x, 0.5 * wn.y + 0.5 + shine.uv.y);
}

// FUN_1002b6e0's second pass: texture coordinates from the camera-space normal through the inverse view rotation
// (the world normal), x 0.5 + 0.5, plus the scroll. With 0040 Off (uv.z = 1, D3DRS_WRAP0 = 7) each coordinate runs the
// short way round the 0 / 1 seam across a triangle: taken relative to the triangle's first corner.
@vertex
fn vs_skinned_shine(v: SkinIn, @builtin(vertex_index) vi: u32) -> VertexOut {
    var out = skin(v);
    out.uv = vec2<f32>(0.5 * out.normal.x + 0.5 + shine.uv.x, 0.5 * out.normal.y + 0.5 + shine.uv.y);
    if (shine.uv.z > 0.5) {
        let first = shine_coords(vi - vi % 3u);
        let d = out.uv - first;
        out.uv = first + d - round(d);
    }
    return out;
}

// Stages MODULATE2X(TEXTURE, DIFFUSE white), MODULATE2X(CURRENT, TFACTOR), added SRCALPHA / ONE. Texture alpha comes
// doubled from the upload. Fog fades it out *(inf: the base pass's fog state)*.
@fragment
fn fs_actor_shine(in: VertexOut) -> @location(0) vec4<f32> {
    if pendant(in.uv) {discard;}
    let t = textureSample(tex, samp, in.uv);
    let rgb = clamp(clamp(2.0 * t.rgb, vec3<f32>(0.0), vec3<f32>(1.0)) * 2.0 * shine.tf.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let a = clamp(clamp(t.a, 0.0, 1.0) * 2.0 * shine.tf.a, 0.0, 1.0);
    let dist = distance(in.world, u.eye.xyz);
    let fog = clamp((dist - u.fog.x) / (u.fog.y - u.fog.x), 0.0, 1.0);
    // D3D8 fogs the pass's colour toward the fog colour before the add (the base pass's fog state stays on).
    let o = mix(rgb, u.fog_color.rgb, fog);
    return vec4<f32>(select(o, pow(o, vec3<f32>(1.0 / 2.2)), u.fog.z > 0.5), a);
}

// The actor refraction pass (scheduler ops 0x48 / 0x49): a = (L, r, k, 0), p = (P00, P11, 0, 0).
struct RefrU {
    a: vec4<f32>,
    p: vec4<f32>,
};
@group(3) @binding(0) var<uniform> refr: RefrU;

// D3DTS_TEXTURE0 = PROJ x T(0.5, -0.5 scale, 0.5 offset) + (L P11, L P22) on _41 / _42, CAMERASPACEPOSITION, COUNT4 |
// PROJECTED: the pixel's screen uv shifted by (L P11, L P22) / w (right and down).
@vertex
fn vs_skinned_refract(v: SkinIn) -> VertexOut {
    var out = skin(v);
    let c = out.clip;
    out.uv = vec2<f32>(0.5 * c.x + 0.5 * c.w + refr.a.x * refr.p.x, -0.5 * c.y + 0.5 * c.w + refr.a.x * refr.p.y);
    out.depth = c.w;
    return out;
}

// Stage 0 colour = the copy, alpha MODULATE2X(copy, TFACTOR r); stage 1 colour MODULATE2X(CURRENT, 0x80), alpha
// MODULATE4X(CURRENT, r); times the draw alpha k (retail composites a translucent actor at k); fogged as the base pass.
@fragment
fn fs_actor_refract(in: VertexOut) -> @location(0) vec4<f32> {
    if pendant(in.uv) {discard;}
    let c = textureSample(tex, samp, in.uv / in.depth);
    let enc = u.fog.z > 0.5;
    let lin = select(c.rgb, pow(c.rgb, vec3<f32>(2.2)), enc);
    let rgb = min(lin * 2.0 * (128.0 / 255.0), vec3<f32>(1.0));
    let a0 = min(2.0 * c.a * refr.a.y, 1.0);
    let a = min(4.0 * a0 * refr.a.y, 1.0) * refr.a.z;
    let dist = distance(in.world, u.eye.xyz);
    let fog = clamp((dist - u.fog.x) / (u.fog.y - u.fog.x), 0.0, 1.0);
    let o = mix(rgb, u.fog_color.rgb, fog);
    return vec4<f32>(select(o, pow(o, vec3<f32>(1.0 / 2.2)), enc), a);
}

// FFXI vertex colours are half intensity (0x80 = 1.0).
fn shade(in: VertexOut, color: vec4<f32>) -> vec4<f32> {
    let dist = distance(in.world, u.eye.xyz);
    let fog = clamp((dist - u.fog.x) / (u.fog.y - u.fog.x), 0.0, 1.0);
    let rgb = mix(color.rgb, u.fog_color.rgb, fog);
    // fog.z = 1 when the target is not sRGB and gamma has to be applied here.
    return vec4<f32>(select(rgb, pow(rgb, vec3<f32>(1.0 / 2.2)), u.fog.z > 0.5), 1.0);
}

// Most scenery is opaque; its texture alpha carries something other than coverage.
// Ours (12-17, gate borders: door.w set): the zone you are in, hidden through the opening, just past the face (within
// 4 yalms of it). Not discarded there but drawn at the back of the depth range: it shows only where the zone across
// has nothing (the two gates' arches differ in shape; the cut left slivers of sky between them: Bastok Mines).
fn seam_fill(w: vec3<f32>) -> bool {
    if (u.portal.w < 1.5 || u.door.w <= 0.0) {
        return false;
    }
    let sp = dot(u.portal.xy, vec2<f32>(w.x, w.z)) + u.portal.z;
    let se = dot(u.portal.xy, u.eye.xz) + u.portal.z;
    if (sp >= 0.0 || sp < -4.0 || se <= 0.0) {
        return false;
    }
    let x = u.eye.xyz + (w - u.eye.xyz) * (se / (se - sp));
    let side = vec2<f32>(-u.portal.y, u.portal.x);
    let lat = dot(side, vec2<f32>(x.x, x.z) - u.door.xy);
    return abs(lat) <= u.door.z && x.y >= u.door_y.x && x.y <= u.door_y.y;
}

struct OpaqueOut {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

// Markets uses bump-mapped masonry while Metalworks uses ordinary scenery.
// Both surfaces converge on one stone grain in door-local coordinates.
fn passage_colour(world: vec3<f32>, color: vec4<f32>) -> vec4<f32> {
    if (u.portal.w > 0.0 && u.fog.w > 0.0) {
        // Both lighting paths use the same opaque threshold, measured from
        // the actual clipping plane. The second floor lies above the arch.
        let delta = world.xz - u.door.xy;
        let along = abs(dot(u.portal.xy, world.xz) + u.portal.z);
        let side = abs(dot(vec2<f32>(-u.portal.y, u.portal.x), delta));
        let h = u.door_y.y - world.y;
        if (along < u.fog.w && side < u.door.z + 0.35 && h > 0.0 && world.y > u.door_y.x - 0.55) {
            // Oblique projection keeps the paving, jambs and arch in
            // register even where the mesh uses smoothed corner normals.
            let uv = delta + h * vec2<f32>(0.73, 0.83);
            let coarse = dnoise(uv * 5.0) - 0.5;
            let fine = dnoise(uv * 31.0) - 0.5;
            // Use the same light on both sides even as the camera changes
            // districts. Keep the warm sunset and cool night tint.
            let ambient = 0.5 * (u.ambient.rgb + u.lb_ambient.rgb);
            // At sunrise and sunset the light grazes the floor. Ambient
            // alone leaves a bright band while the surrounding stone is dark.
            let elevation = 0.5 * (u.sun.y + u.lb_sun.y);
            let grazing = mix(0.47, 1.0, smoothstep(0.0, 0.76, elevation));
            let stone = grazing * vec3<f32>(0.59, 0.55, 0.51) * clamp(ambient, vec3<f32>(0.23), vec3<f32>(0.95))
                * (1.0 + 0.51 * coarse + 0.27 * fine);
            let fade = (1.0 - smoothstep(0.21, u.fog.w, along))
                * (1.0 - smoothstep(u.door.z + 0.10, u.door.z + 0.35, side));
            let target_rgb = select(pow(stone, vec3<f32>(2.2)), stone, u.fog.z > 0.5);
            return vec4<f32>(mix(color.rgb, target_rgb, fade), color.a);
        }
    }
    return color;
}

@fragment
fn fs_opaque(in: VertexOut) -> OpaqueOut {
    var o: OpaqueOut;
    o.depth = in.clip.z;
    if (seam_cut_at(in.world, in.snow)) {
        if (!seam_fill(in.world)) {
            discard;
        }
        o.depth = 0.9999999;
    }
    if (u.sun.w > 0.5) {
        o.colour = lit_zone(in, textureSample(tex, samp, in.uv));
    } else {
        o.colour = shade(in, textureSample(tex, samp, in.uv) * in.color * 2.0);
    }
    o.colour = passage_colour(in.world, o.colour);
    if (u.looks.y > 0.5) {
        if (u.portal.w > 0.5 && u.portal.w < 1.5) {
            o.colour = vec4<f32>(mix(o.colour.rgb, vec3<f32>(1.0, 0.0, 0.0), 0.5), o.colour.a);
        } else if (o.depth > 0.99999) {
            o.colour = vec4<f32>(mix(o.colour.rgb, vec3<f32>(0.0, 0.3, 1.0), 0.5), o.colour.a);
        }
    }
    return o;
}

// Characters carry no baked lighting: shade by the normal. Placeholder until the D3D8 light setup is known.
@fragment
fn fs_actor(in: VertexOut, @builtin(front_facing) ff: bool) -> @location(0) vec4<f32> {
    return actor_colour(in, ff);
}

// Timeless XI (modes.w = 1, `/look` "Colour character pieces"): each texture of a character in a flat colour of its
// own (the window lists them), shaded by how it faces us; the back of a triangle striped, so holes, back faces and
// whose surface is whose can be told apart.
fn debug_piece(in: VertexOut, ff: bool) -> vec4<f32> {
    let pal = array<vec3<f32>, 8>(vec3<f32>(0.95, 0.25, 0.25), vec3<f32>(0.25, 0.85, 0.3), vec3<f32>(0.3, 0.45, 1.0),
        vec3<f32>(1.0, 0.85, 0.2), vec3<f32>(0.9, 0.3, 0.95), vec3<f32>(0.2, 0.9, 0.95), vec3<f32>(1.0, 0.55, 0.15),
        vec3<f32>(0.85, 0.85, 0.85));
    let pc = in.piece & 0xffu;
    let c = pal[pc % 8u] * select(1.0, 0.55, pc >= 8u);
    let nv = abs(dot(normalize(in.normal), normalize(u.eye.xyz - in.world)));
    var k = 0.45 + 0.55 * nv;
    if (!ff && fract((in.clip.x + in.clip.y) * 0.125) < 0.5) {
        k = k * 0.35;
    }
    return vec4<f32>(c * k, 1.0);
}

// Timeless XI (modes.z = 1, `/look` "Soft fill light"): a surface whose normal points away from the camera is seen from
// behind (the inside of a mane, a cape): its normal is turned toward the camera (by the view, not the triangle's
// winding, which the models don't keep consistently). Retail lights it by the stored normal (near black).
// Timeless XI (owner 2026-12-02: "polygonal shadowing around his eyes / forehead"): no fill and no turned normal on the
// face texture (`fw` 0, see `fill_of`), so the low-poly head is lit as retail lights it.
fn actor_normal(in: VertexOut, ff: bool, fw: f32) -> vec3<f32> {
    let n = normalize(in.normal);
    let v = normalize(u.eye.xyz - in.world);
    return select(n, -n, u.modes.z > 0.5 && fw > 0.5 && dot(n, v) < 0.0);
}

// The sun term with the fill (modes.z = 1): every surface we see gets at least half the light of one facing the sun,
// by how much it faces us, so nothing visible is left at the ambient level (black at night). 0 off: retail's N.L.
fn actor_ndl(in: VertexOut, ff: bool, l: vec3<f32>, fw: f32) -> f32 {
    let n = actor_normal(in, ff, fw);
    let ndl = max(dot(n, l), 0.0);
    if (u.modes.z < 0.5) {
        return ndl;
    }
    return max(ndl, 0.5 * fw * max(dot(n, normalize(u.eye.xyz - in.world)), 0.0));
}

// Timeless XI (`/look` "Soft skin lighting", owner 2026-11-29: "softer, warmer skin shading so faces look less like
// plastic"): how much of the soft lighting a texel takes. The face textures tag their hair texels with alpha 14/15
// (timeless-tools looks/skin_tag.py); hair keeps retail's shading exactly (owner: the hair must not change).
// Build 20: linear between the hair tag (14/15) and opaque skin (15/15), so the filtered alpha at the hair's edge gives a
// soft change of lighting instead of a hard, pixel-stepped one; texels well below the tag (136, cutouts) are skin.
fn hair_tag(t: vec4<f32>) -> f32 {
    let lin = clamp((1.0 - t.a) * 15.0, 0.0, 1.0);
    return select(1.0 - smoothstep(0.006, 0.02, abs(t.a - 14.0 / 15.0)), lin, t.a > 14.0 / 15.0);
}
// Build 20 (owner 2026-12-02, polygonal shadows on the HD faces): not on the face texture itself; bodies keep it.
fn soft_skin(in: VertexOut, t: vec4<f32>) -> f32 {
    return u.looks.x * (1.0 - hair_tag(t)) * select(1.0, 0.0, on_face(in));
}
fn on_face(in: VertexOut) -> bool {
    return ((in.piece >> 8u) & 1u) != 0u;
}
// How much of the fill a texel takes: none on the face texture (skin and hair: the fill faceted both on the low-poly
// head; owner preferred the head lit as retail lights it), all elsewhere.
fn fill_of(in: VertexOut, t: vec4<f32>) -> f32 {
    return select(1.0, 0.0, on_face(in));
}

// The sun term wrapped round the terminator (light carried a little under the skin), and the factor that leans the
// shadow side warm (not grey); s = 0 leaves both as they are.
fn wrap_ndl(ndl: f32, s: f32) -> f32 {
    return mix(ndl, clamp((ndl + 0.45) / 1.45, 0.0, 1.0), s);
}
fn warm(dif: f32, s: f32) -> vec3<f32> {
    return mix(vec3<f32>(1.0), vec3<f32>(1.0, 0.86 + 0.14 * dif, 0.80 + 0.20 * dif), s);
}

// A curved cornea in the projected eye plane. Inverting the local UV derivatives
// keeps light direction consistent across mirrored and rotated atlas islands.
fn cornea(v:VertexOut,key:vec3<f32>,radiance:vec3<f32>,wx:vec3<f32>,wy:vec3<f32>,ux:vec2<f32>,uy:vec2<f32>)->vec4<f32>{
    let race=iris_data.params.x;
    if (race<0.5) {return vec4<f32>(0.0);}
    let dims=vec2<f32>(textureDimensions(tex,0));
    let xy=fract(v.uv)*dims;
    var rect=iris_data.first;
    if (iris_data.second.z>0.0 && abs(xy.x-iris_data.second.x)<iris_data.second.z) {rect=iris_data.second;}
    let q=(xy-rect.xy)/rect.zw;
    let r2=dot(q,q);
    if(r2>=0.94){return vec4<f32>(0.0);}
    let dx=ux*dims/rect.zw;
    let dy=uy*dims/rect.zw;
    let det=dx.x*dy.y-dy.x*dx.y;
    if(abs(det)<0.0000001){return vec4<f32>(0.0);}
    let radius=inverseSqrt(abs(det));
    let screen=vec2<f32>(q.x*dy.y-q.y*dy.x,q.y*dx.x-q.x*dx.y)/(det*radius);
    let view=normalize(u.eye.xyz-v.world);
    let tx=normalize(wx-dot(wx,view)*view);
    let ty=normalize(wy-dot(wy,view)*view);
    let face=actor_normal(v,true,1.0);
    let front=select(face,-face,dot(view,face)<0.0);
    let halfdir=normalize(view+key*0.78);
    let delta=halfdir-0.46*front;
    let shift=vec2<f32>(dot(delta,tx),dot(delta,ty));
    let taru=race==5.0 || race==6.0;
    let narrow=race==3.0 || (race==4.0 && iris_data.params.y==5.0);
    let base=vec2<f32>(-0.19,select(-0.17,0.082,narrow));
    let center=base+clamp(shift*vec2<f32>(0.68,select(0.53,0.24,narrow)),vec2<f32>(-0.32,-0.22),vec2<f32>(0.32,0.21));
    // The Tarutaru eye has a UV fan. Its local inverse Jacobian jumps at
    // triangle boundaries. Evaluate the lobe directly on the continuous iris.
    var offset=screen-center;
    if (taru) {
        let right=normalize(cross(view,vec3<f32>(0.0,1.0,0.0))+vec3<f32>(0.00001,0.0,0.0));
        let down=cross(right,view);
        let projected=halfdir-0.28*front;
        let motion=vec2<f32>(dot(projected,right),dot(projected,down));
        let anchor=vec2<f32>(-0.177,-0.235)+clamp(motion*vec2<f32>(0.55,0.42),vec2<f32>(-0.28,-0.20),vec2<f32>(0.28,0.20));
        offset=(vec2<f32>(q.x*sign(det),q.y)-anchor)*vec2<f32>(1.04,0.83);
    }
    // Broaden the Galka catchlight slightly under the heavy brow.
    let galka=race==8.0;
    // The clear cornea has a small bright centre surrounded by a
    // broader reflection. Keep the shoulders connected in motion.
    let width=select(select(0.121,0.139,galka),0.158,taru);
    offset*=vec2<f32>(0.955,1.055);
    let size2=width*width+0.23*abs(det);
    let d=dot(offset,offset)/size2;
    let sharp=exp(-d)*width*width/size2;
    let halo=exp(-d*0.235)*0.086;
    // Keep the curved secondary reflection attached to the primary.
    // Its broader shoulder falls away first in shallow light.
    let reflected=offset+vec2<f32>(0.119,0.035+0.10*offset.x);
    let shoulder=reflected*vec2<f32>(0.69,1.36);
    let window=exp(-dot(shoulder,shoulder)/size2*0.76)*0.178;
    let strength=smoothstep(0.8,3.8,radius)*(1.0-smoothstep(0.50,0.94,r2));
    let energy=clamp(radiance,vec3<f32>(0.0),vec3<f32>(1.0));
    let response=(sharp+halo+window)*strength*select(select(0.995,1.055,galka),0.920,taru);
    let shadow=select(0.0,0.40*smoothstep(0.06,0.54,-screen.y)*(1.0-smoothstep(0.62,0.94,r2)),race==3.0 || race==4.0);
    // Recover diffuse contrast only inside the pigmented annulus. Alpha
    // carries a fractional gain, never an additive source of illumination.
    let level=dot(max(radiance,vec3<f32>(0.0)),vec3<f32>(0.299,0.587,0.114));
    let dim=1.0-smoothstep(0.52,1.30,level);
    let r=sqrt(r2);
    let round_mask=smoothstep(select(0.46,0.54,taru),select(0.56,0.63,taru),r);
    let slit=smoothstep(0.14,0.24,abs(q.x));
    let pigment=select(round_mask,slit,race==7.0)*(1.0-smoothstep(0.74,0.93,r));
    let boost=select(0.17,0.29,race==3.0 || race==4.0);
    let gain=dim*boost*select(pigment,pigment*(1.0-smoothstep(0.70,0.90,r)),taru)*smoothstep(1.2,4.0,radius);
    let reflection=response*(vec3<f32>(0.18,0.19,0.21)+0.65*energy)*smoothstep(0.0,0.45,level);
    return vec4<f32>(reflection-vec3<f32>(shadow*0.065),gain);
}

// The dark olive lash pixels occupy a separate island from the eyeball.
// Coordinates are in 256-unit atlas space. Style 4M has two copies.
fn elvaan_lash(uv:vec2<f32>,t:vec4<f32>)->vec4<f32>{
    let race=iris_data.params.x;
    if (race!=3.0 && race!=4.0) {return t;}
    let i=u32(clamp(iris_data.params.y,1.0,8.0))-1u;
    let centers=array<vec2<f32>,16>(
      vec2<f32>(55,126),vec2<f32>(57,121),vec2<f32>(55,121),vec2<f32>(21,70),
      vec2<f32>(55,127),vec2<f32>(53,143),vec2<f32>(57,128),vec2<f32>(46,131),
      vec2<f32>(55,131),vec2<f32>(57,128),vec2<f32>(57,131),vec2<f32>(53,145),
      vec2<f32>(56,125),vec2<f32>(57,116),vec2<f32>(55,134),vec2<f32>(53,140));
    let small=(i==3u && race==3.0);
    let xy=fract(uv)*256.0;
    let focus=centers[i+select(0u,8u,race==4.0)];
    let dp=vec2<f32>(select(xy.x,xy.x%128.0,small),xy.y)-focus;
    let weight=1.0-smoothstep(0.70,1.0,length(dp/select(vec2<f32>(33,15),vec2<f32>(16,9),small)));
    if(weight<=0.0){return t;}
    let c=to_gamma(t.rgb);
    let dark=1.0-smoothstep(0.16,0.32,max(c.x,max(c.y,c.z)));
    let olive=smoothstep(0.001,0.035,c.g-c.b)*smoothstep(-0.085,-0.012,c.g-c.r);
    let warmth=dot(c,vec3<f32>(0.30,0.59,0.11))*vec3<f32>(1.04,0.84,0.77);
    let neutral=mix(c,warmth,weight*dark*olive);
    return vec4<f32>(pow(neutral,vec3<f32>(2.2)),t.a);
}

// The head coordinates are measured down from the crown, front to back,
// and across the midline. Blend changes of direction away from UV seams.
fn galka_coat(rgb:vec3<f32>,p:vec3<f32>,dx:vec3<f32>,dy:vec3<f32>,mask:f32)->vec3<f32>{
    let t=clamp(p,vec3<f32>(0.01),vec3<f32>(0.99));
    // As a lock turns across the rear, carry the profile along the
    // transverse axis. Otherwise the raised crest projects to one line.
    let width=abs(t.z-.5)*456.;
    let wrap=select(0.,1.,iris_data.params.y==3.)*smoothstep(60.,143.,t.y*440.-215.)*smoothstep(55.,135.,240.-t.x*400.);
    let shift=vec2<f32>(-0.39/440.,-0.63/400.)*wrap*min(width,124.);
    // At the flared tips depth varies very little. Carry the flow across
    // the width of each ear and include the slope in the mip gradients.
    let style=iris_data.params.y;
    let flare=select(0.,1.,style==1. || style==2. || style==4.);
    let slope=select(select(-.28,.34,style==4.),.61,style==2.);
    let excess=max(0.,width-95.);
    let blend=min(1.,excess/42.);
    let stretch=flare*vec2<f32>(.53/440.,slope/400.);
    let arc=stretch*(excess-21.*blend)*blend;
    let du=stretch*blend*sign(t.z-.5)*456.;
    let profile=textureSampleGrad(fibre_axis,samp,clamp(t.yx+shift+arc,vec2<f32>(.01),vec2<f32>(.99)),(dx.yx+du*dx.z)*.79,(dy.yx+du*dy.z)*.79).r;
    // The lower coat curls toward the neck after clearing the jaw.
    // Bend the field across both halves with a continuous centreline.
    let low=smoothstep(.31,.79,t.x);
    let rear=smoothstep(.47,.77,t.y);
    let edge=smoothstep(.06,.34,abs(t.z-.5));
    let bow=low*low*rear*sign(t.z-.5)*edge;
    let flow=t.zx+bow*vec2<f32>(.050,-.016);
    let ends=textureSampleGrad(fibre_axis,samp,flow,.79*dx.zx,.79*dy.zx).gb;
    let crown=textureSampleGrad(fibre_axis,samp,t.zy,.81*dx.zy,.81*dy.zy).a;
    let h=240.-t.x*400.;
    let d=t.y*440.-215.;
    let front=1.-smoothstep(0.,65.,d+26.);
    // Stagger the transition on individual locks. A broad, uniform
    // crossfade here superimposes two perpendicular sets of strands.
    // Let the fall at the nape continue over the rear-facing wedges.
    // A straight profile projection there smears the colour into lines.
    let falloff=smoothstep(86.,141.,width)*(1.-smoothstep(-32.,60.,h));
    // The cheek fan turns into the nape. On the high rear flares,
    // continue the rear projection over the fold, before depth flattens.
    let corner=select(0.,1.,style==5. || style==6. || style==8.);
    let fan=smoothstep(42.,104.,d+falloff*34.+corner*7.)
         *(1.-smoothstep(48.+18.*corner,107.+20.*corner,h));
    let side=smoothstep(35.,89.,width-0.33*abs(d)+(profile-.5)*13.)*(1.-.96*fan);
    let crest=select(0.,1.,iris_data.params.y==3.)*smoothstep(89.,126.,h)*smoothstep(10.,55.,d);
    let top=smoothstep(126.,211.,h-0.30*width-0.12*abs(d));
    let usual=mix(mix(mix(ends.y,ends.x,front),profile,side),crown,top);
    let back=smoothstep(70.,145.,d)*(1.-smoothstep(15.,105.,width));
    let join=smoothstep(87.,148.,h+width*.35+(ends.y-.5)*25.);
    let tuft=mix(profile,ends.y,0.34*back);
    let plate=mix(usual,tuft,crest*mix(1.,join,back));
    // Keep folded rear wedges from pinching the texture into a
    // sawtooth. Parameterize the guard hairs on a cylinder around the
    // head. Carry them over each step in the layered rear silhouette.
    let radial=vec2<f32>(456.*(t.z-.5),d+20.);
    let cosweep=radial.y*inverseSqrt(max(9.,dot(radial,radial)));
    let theta=atan2(radial.x,max(1.,radial.y));
    let arcside=abs(theta);
    let ridge=select(.0,.16,style==3. || style==7.);
    let reach=smoothstep(.03,.67,cosweep)*smoothstep(16.,79.,d+.16*h);
    let bristle=smoothstep(83.,171.,h+.07*width);
    let crownside=bristle*ridge*4.6;
    let sleeve=max(reach,crownside);
    var brush=plate;
    if sleeve>.001 {
        let y=(224.-h)/325.;
        let lean=theta*(1.-y*.176)*.262;
        let swoop=lean+.037*sin(y*3.88+arcside*.6)*sin(theta*2.1);
        let turn=radial.x*.00193+sign(theta)*.00103*d*smoothstep(.47,1.06,arcside);
        let advance=mix(swoop,turn,crownside);
        let pitch=1.03*max(length(dx),length(dy))*460.;
        let coarse=stroke_plate(2.,vec2<f32>(.5+advance,y),pitch);
        let fine=stroke_plate(0.,vec2<f32>(.49+advance*1.18+.008*sin(theta*13.+y*6.),y),pitch*1.15);
        let valley=sin(22.*swoop-1.1*y)*.018+.019*sin(41.*swoop+7.*y);
        let barrel=.484+coarse*1.25+fine*.77+valley;
        let shift=mix(.69,.90,bristle);
        brush=mix(plate,barrel,sleeve*shift);
    }
    // Keep the height and width axes independent on the folded crest.
    // Depth reverses twice in the same lock. A polar unwrap there turns
    // a single guard hair into a chevron on each of the raised ridges.
    let highside=style==3. || style==7.;
    let peak=style==5. || style==6. || style==8.;
    let bridge=select(.0,1.,style==5.);
    let joint=smoothstep(6.-bridge*29.,72.-bridge*20.,d)*smoothstep(-8.,84.-bridge*26.,h);
    let shoulder=select(.51,.98,peak || highside);
    if joint>.001 {
        let along=clamp((228.-h)/293.,0.,1.);
        let transverse=t.z-.5;
        let root_angle=select(.09,.025,highside);
        let comb=transverse*(1.08+root_angle*cos(4.*along));
        let bend=.012*sin(4.5*along+transverse*11.)+.006*cos(7.*along-12.*transverse);
        let q=.50+comb+bend;
        let scale=clamp(max(length(dx.xz),length(dy.xz))*401.,0.,7.);
        let down=stroke_plate(2.,vec2<f32>(q,along),scale);
        let threads=stroke_plate(3.,vec2<f32>(.48+1.23*comb+.01*sin(comb*25.+along*4.),along),scale*1.06);
        let nap=.5+1.02*down+.79*threads+.011*sin(comb*46.+bend*18.);
        let flank=.49+(h-136.)*.0035+.006*sin(5.*t.y)+bridge*(.00021*(d-120.)+.00037*(width-76.)*smoothstep(85.,168.,d));
        let toward=clamp((d+32.)/243.,0.,1.);
        let sideflow=stroke_plate(2.,vec2<f32>(flank+.012*cos(5.*toward),toward),scale);
        let fineflow=stroke_plate(1.,vec2<f32>(.95*flank+.03*sin(3.6*toward),toward),scale*.91);
        let wing=.491+sideflow*1.15+.73*fineflow;
        let direction=smoothstep(29.,94.,width)*smoothstep(31.,94.,h);
        let crest_plate=smoothstep(70.,118.,h)*smoothstep(27.,103.,d);
        let raised=select(.30*direction,max(.98*direction,crest_plate*smoothstep(2.,48.,width)),style==5.);
        let ridge_weight=select(raised,
            smoothstep(57.,135.,h)*(.38+.59*smoothstep(11.,48.,width)),highside);
        let shade=mix(1.,.81,bridge*ridge_weight)*(1.-bridge*.43*(1.-smoothstep(3.,45.,width))*smoothstep(90.,140.,d));
        let mass=.496+shade*(mix(nap,wing,ridge_weight)-.496);
        brush=mix(brush,mass,joint*shoulder);
    }
    if style==7. {
        let level=smoothstep(64.,114.,h);
        let along=clamp((241.-h)/269.,.02,.97);
        let across=(t.z-.5)*(1.24+.057*along);
        let spine=across+.006*sin(6.*along+13.*across);
        let pitch=clamp(max(length(dx.xz),length(dy.xz))*440.,0.,8.);
        let root=stroke_plate(2.,vec2<f32>(.5+spine,along),pitch);
        let fine=stroke_plate(1.,vec2<f32>(.47+1.08*spine+.004*sin(across*25.+along*5.),along),pitch*1.16);
        let comb=.498+1.11*root+.69*fine+.009*cos(57.*spine+1.7*along);
        brush=mix(brush,comb,level*(1.-.48*smoothstep(93.,126.,width)));
    }
    let f=(brush-0.502)*mask;
    // Match a projecting lock to the underlying head at its physical
    // location. Its source UV can point all the way back to the crown.
    var dyed=rgb;
    if iris_data.sweep.w>0. {
        let local_tone=projected_hair(t, .496+.047*f);
        dyed=mix(rgb,local_tone,.94*smoothstep(.42,.95,mask));
    }
    // G1 folds the dark crown swatch back into the cheek fan. Soften
    // the discontinuity in head space, retaining the groom underneath.
    if style==1. && iris_data.params.z>1.5 && iris_data.sweep.w<0. {
        let band=smoothstep(28.,84.,h+f*15.)*(1.-smoothstep(129.,175.,h));
        let contour=exp2(-pow(abs(h-86.+.28*d+.22*width+f*19.)/50.,2.));
        let base=select(vec3<f32>(.007,.0073,.0066),vec3<f32>(.041,.029,.022),iris_data.params.z==3.);
        let soft=base*exp2(.58*contour-.36*side+.24*ends.y);
        dyed=mix(dyed,soft,band*mask*(.35+.17*side));
    }
    let lum=dot(dyed,vec3<f32>(0.30,0.59,0.11));
    let shine=vec3<f32>(0.015)*max(0.,f)*(1.-smoothstep(0.03,0.27,lum));
    // A long saddle shadow under the crest and a softer one below the chin.
    let root=h+0.0018*(d+24.)*(d+24.)-.09*d+f*17.;
    let cap=1.-smoothstep(53.,109.,root);
    let fall=1.-smoothstep(-84.,48.,h+f*12.);
    let recess=exp2(-pow(abs(root-62.)/22.,2.))*side;
    let winter=select(0.,1.,iris_data.params.z==1.);
    let fold=wrap*exp2(-pow(abs(h+width*.26+f*10.-126.)/14.,2.));
    // Gentle contact shadow below each cheek fan. The silhouette and
    // strand field move together because both are in the head rest frame.
    let mantle=side*(1.-smoothstep(50.,122.,d))*smoothstep(58.,108.,width);
    let parting=abs(h-25.+.18*d+.002*d*d+9.*f);
    let overlap=mantle*exp2(-pow(parting/20.,2.));
    let under=fan*(1.-smoothstep(-17.,50.,h+f*19.));
    let shade=(fold*.55+cap*(.36+2.66*winter)*select(1.,.21,style==7.)+fall*(.29+.12*winter)
            +recess*select(.61,.11,style==7.)+.256*overlap+.15*under
            +.086*sleeve*(1.-smoothstep(-54.,38.,h)))*mask;
    // Keep highlight detail in the pale dyes and preserve the ink-dark base.
    let gain=mix(2.49,1.78,smoothstep(.25,.8,lum)*smoothstep(-.08,.22,f));
    return max(vec3<f32>(0.),dyed*exp2(gain*f-shade)+shine);
}

// The same hair greyscale and palette response as looks::hair_shade.
// Use head-space height and depth for the gradient. Two folded cards
// can use one painted strand tile but sit at different points in the cut.
fn projected_hair(p: vec3<f32>, g: f32) -> vec3<f32> {
    let shape=iris_data.sweep;
    let width=abs(p.z-.5);
    let travel=shape.x + p.x*shape.y + (p.y-.5)*shape.z;
    let bow=.038*sin(10.*width+2.*p.y) + .015*cos(23.*width-5.*p.y);
    let drift=(g-.5)*.25;
    let level=clamp(travel+bow+drift,0.,1.);
    let w=smoothstep(iris_data.root.w,iris_data.end_tone.w,level);
    let col=mix(iris_data.root.xyz,iris_data.end_tone.xyz,w);
    let k=dot(col,vec3<f32>(.299,.587,.114));
    let t=clamp((2.*g-1.)*(1.+1.1*pow(max(0.,k),1.5)),-1.,1.);
    let dark=exp(min(0.,t)*(1.25+.85*k));
    let light=max(0.,t);
    let white=(.22+.23*(1.-k))*(1.-.7*k);
    let mx=max(max(col.r,col.g),col.b);
    let sat=(mx-min(min(col.r,col.g),col.b))/max(.0001,mx);
    let body=1.-.15*k*(1.-min(1.,3.*sat));
    let pale=select(0.,smoothstep(.19,.53,k),iris_data.params.x==8.);
    let rgb=max(shape.w,iris_data.params.w)*(1.-.19*pale)*(col*body*dark*(1.+light*(.45-.3*k))+(1.-col)*light*white);
    let soft=min(rgb,vec3<f32>(.88))+.12*tanh(max(vec3<f32>(0.),rgb-.88)/.12);
    return pow(max(vec3<f32>(0.),soft),vec3<f32>(2.2));
}

// Light entering the thin back layer of a tied lock. Some cards have
// normals facing the opposite way at the same tip. Bias only the direct
// light response in the rear section. No emission or view-facing switch.
fn tied_diffuse(in: VertexOut, texel: vec4<f32>, ndl: f32, light: vec3<f32>) -> f32 {
    let r = iris_data.params.x;
    let s = iris_data.params.y;
    // A finite light source softens the zero crossing on the cheek.
    // Localise it below the lower lash. No ambient change in shadow
    // and no additive colour at night or on the eye itself.
    if ((r==1. && (s==3. || s==8.)) || (r==2. && s==7.)) &&
        iris_data.flags.x!=0u && on_face(in) && in.tsl.x>0. {
        let lateral=456.*abs(in.tsl.z-.5);
        let height=240.-400.*in.tsl.x;
        let side=smoothstep(10.,24.,lateral)*(1.-smoothstep(41.,55.,lateral));
        let front=1.-smoothstep(-82.,-58.,440.*in.tsl.y-215.);
        let band=smoothstep(-3.,17.,height)*(1.-smoothstep(31.,40.,height));
        let diffuse=dot(normalize(in.normal+vec3<f32>(1e-6)),light);
        let soft=max(0.,.244-abs(diffuse));
        return ndl+soft*soft/.976*side*front*band*(1.-hair_tag(texel));
    }
    if in.tsl.x <= 0. || iris_data.flags.x == 0u ||
       !((r == 1. && s == 6.) || (r == 2. && s == 2.) ||
         (r == 3. && (s == 3. || s == 8.))) { return ndl; }
    let at = 440.*in.tsl.y-215.;
    let reach = smoothstep(77.,122.,at) * hair_tag(texel);
    let d = dot(normalize(in.normal + vec3<f32>(1e-6)),light);
    let through = smoothstep(.03,.92,-d);
    let fill = (.10+.27*through)*(1.-smoothstep(.08,.68,ndl));
    let direct=clamp(ndl+reach*fill,0.,1.);
    if r==2. {
        // At the brow the inner fan meets its reverse with independent
        // normals. Use a thin two-sided response across that short span.
        // Only the direct lighting is blended. Shadows and dye stay live.
        let height=240.-400.*in.tsl.x;
        let lateral=456.*abs(in.tsl.z-.5);
        let front=(1.-smoothstep(-56.,-19.,at))*smoothstep(24.,40.,lateral);
        let bridge=1.-smoothstep(3.,47.,abs(height-58.));
        let span=front*bridge*hair_tag(texel);
        return mix(direct,.34+.36*abs(d),span*.89);
    }
    if r==3. {
        let tail=reach*smoothstep(104.,159.,at);
        let trans=select(.25,.52,s==8.)*tail;
        return mix(direct,.54+.14*abs(d),trans);
    }
    return direct;
}

// Four uninterrupted flows at the foot of the sparse texture. Each
// has a prefiltered channel so the fine strokes can fade with distance.
fn stroke_plate(tile:f32, coords:vec2<f32>, pitch:f32)->f32 {
    let dims=vec2<f32>(textureDimensions(fringe));
    let px=vec2<f32>(512.*tile+1.,dims.y-223.)+clamp(coords,vec2<f32>(0.),vec2<f32>(1.))*vec2<f32>(510.,222.);
    let tones=textureSampleLevel(fringe,samp,px/dims,0.).rg;
    let tone=mix(tones.x,tones.y,smoothstep(1.13,3.35,pitch));
    return (tone-.502)*(1.-smoothstep(3.,9.5,pitch));
}
// Blend only over the folded hair islands. Position follows skinning
// and the material uses the same palette curve in both dye modes.
// A matched palette can have several different hues in the same
// lock. Add the projected comb as relief, retaining the local pigment.
// An authored two-tone still receives its continuous head-space dye.
fn comb_colour(rgb:vec3<f32>,p:vec3<f32>,g:f32)->vec3<f32> {
    if iris_data.sweep.w < 0. {
        let height=clamp(g-.5,-.137,.127);
        return max(vec3<f32>(0.),rgb*exp2(5.15*height));
    }
    return projected_hair(p,g);
}

// F6 has a single heavy side plait. The larger sweep travels from
// the high part, over the exposed ear, across the nape and into the
// opposite shoulder. Across the nape its direction is signed, not mirrored.
// Each component is transverse to the flow on its own patch of scalp.
fn hf6_guide(p:vec3<f32>)->vec4<f32> {
    let h=240.-400.*p.x;
    let d=440.*p.y-215.;
    let z=456.*(p.z-.5);
    // Unwrap the nape around its own centre. Treat the side part as
    // the origin so the flow through the back has no mirror or polar seam.
    let radius=length(vec2<f32>(z,d+28.));
    let deg=atan2(z,max(6.,28.+d));
    let around=deg+clamp(z/42.,-1.,1.)*max(0.,-22.-d)/85.;
    let near_ear=(1.-smoothstep(-45.,14.,d))*smoothstep(16.,52.,z);
    let tail=smoothstep(20.,69.,-z)*(1.-smoothstep(-6.,52.,h));
    let angle=around+near_ear*(d+22.)*.006;
    let arc=h+39.-(57.+.102*(h-42.))*angle+.036*d
            +.0031*min(h-35.,0.)*min(h-35.,0.);
    let opposite=h+.23*d+.18*z+.0014*(d+35.)*(d+35.);
    let crown=z+.4*d-.0043*d*d;
    let top=max(1.-smoothstep(14.,55.,radius),smoothstep(109.,148.,h));
    let short=mix(opposite,crown+86.,top);
    let gathered=d-.455*h-.00158*h*h-.23*(z+59.);
    let flip=max(top,(1.-smoothstep(-55.,7.,z))*(1.-smoothstep(-42.,36.,d))*smoothstep(8.,67.,h));
    let weight=mix(flip,2.,tail);
    return vec4<f32>(arc,short,gathered,weight);
}
fn hf6_thread(u:f32,v:f32,px:f32)->f32 {
    let t=clamp(v,.02,.98);
    let y=u+.65*sin(.093*u+4.*t)+.32*cos(.21*u-3.*t);
    let q=.197+.00348*y;
    let silk=stroke_plate(1.,vec2<f32>(q,t),px);
    let fine=stroke_plate(3.,vec2<f32>(.5+.46*sin(.0122*(y-76.)),t),px*1.1);
    let hair=cos(y*2.915+.72*sin(.862*y)+.815*t)+.67*cos(4.24*y+.4*cos(.57*y+2.*t));
    let group=sin(y*1.37+.32*t+.91*sin(y*.24));
    let grain=.0091*hair*(1.-smoothstep(1.23,3.5,px))+.010*group;
    return .131*silk+.114*fine+grain+.005*cos(.31*y+2.*t);
}

fn lock_surface(rgb:vec3<f32>,p:vec3<f32>,dx:vec3<f32>,dy:vec3<f32>,s:f32,c:f32)->vec3<f32> {
    let h=select(240.-400.*p.x,480.-760.*p.x,c>=50. && c<70.);
    let d=440.*p.y-215.;
    let z=456.*(p.z-.5);
    let span=abs(z);
    let pitch=1.68*max(length(dx),length(dy))*460.;
    var value=0.;
    var lift=0.;
    var blend=0.;
    if c==24. {
        // The actual part turns behind the outer third of the forehead.
        // Follow the lift across the break between the forehead islands.
        // The previous centre stripe combed vertically over this sweep.
        let root=-36.+.062*(h-123.);
        let dist=z-root;
        let crest=smoothstep(91.,117.,h)*(1.-smoothstep(-22.,38.,d));
        let span_gate=smoothstep(-24.,1.,dist)*(1.-smoothstep(58.,101.,dist));
        let ribbon=exp2(-pow(abs(dist)*.076,2.));
        blend=crest*max(.82*span_gate,.88*ribbon);
        if blend<.001 {return rgb;}
        let arc=atan2(161.-h,max(5.,102.+d));
        let travel=clamp((z+65.)/135.,.012,.988);
        let height=.63*h+.37*(d+207.);
        let lane=height+.0081*(z-1.8)*(z-1.8)+.72*sin(.1*z+.05*h);
        let q=.475+.0076*(lane-129.)+.027*arc;
        let fine=stroke_plate(1.,vec2<f32>(q,travel),pitch);
        let loose=stroke_plate(2.,vec2<f32>(.021+.97*q+.0045*sin(4.*travel),travel),pitch*1.17);
        value=.214*fine+.091*loose+.009*sin(48.*q+travel*1.4);
        lift= -.004-.018*ribbon+.007*cos(8.*travel);
    } else if c==26. {
        let lane=hf6_guide(p);
        let around=clamp(.494+.0021*d-.0027*z-.00162*(h-65.),.014,.982);
        let across=hf6_thread(lane.x,around,pitch);
        let temple=hf6_thread(lane.y,.5+.0038*d,pitch);
        let tail=hf6_thread(29.+1.23*lane.z,clamp((108.-h)/221.,.01,.99),pitch);
        let braid=smoothstep(20.,69.,-z)*(1.-smoothstep(-6.,52.,h));
        let flip=clamp((lane.w-2.*braid)/max(.001,1.-braid),0.,1.);
        let under=exp2(-pow(abs((lane.x-72.)/6.),2.))*smoothstep(12.,61.,d);
        let turn=mix(across,temple,flip);
        value=mix(turn,tail,braid);
        lift= -.005-.014*under-.014*smoothstep(120.,161.,h);
        blend=.963*smoothstep(-101.,-69.,d)*(1.-smoothstep(132.,158.,h));
    } else if c==23. {
        // Carry a single lock across the join between crown and bob.
        let zone=smoothstep(-19.,31.,d)*(1.-smoothstep(132.,164.,h));
        if zone<.001 {return rgb;}
        let radius=96.;
        let curve=atan2(z,max(d+19.,16.));
        let fall=(157.-h)/251.;
        // The bob has loose layers terminating above the ear. Through
        // their shared seam use the same lateral coordinate on both.
        let bend=smoothstep(.63,.95,span/radius);
        let turn=mix(z/radius,curve,bend);
        let u=.5+turn*.259*(1.-.12*fall)+z/radius*.086;
        let under=smoothstep(.72,1.,fall);
        let tuck=0.;
        let wrap=tuck+.015*sin(turn*7.+fall*4.8)+.007*cos(turn*5.-fall*6.);
        let wisps=stroke_plate(2.,vec2<f32>(.54+(u-.5)*1.32+wrap,.1+.84*fall),pitch*1.15);
        let hair=stroke_plate(0.,vec2<f32>(u+tuck,fall),pitch);
        let join=1.-smoothstep(12.,45.,abs(h-74.));
        blend=zone*mix(.87,1.,join);
        let strand=stroke_plate(3.,vec2<f32>(.51+(u+tuck-.5)*1.34+.01*cos(fall*6.+turn*5.),fall),pitch*1.2);
        value=hair*.215+wisps*.10+strand*.084;
        let accent=exp2(-pow(abs(50.-h-.67*span)/29.,2.));
        lift=-.01-.035*smoothstep(102.,153.,h)-.018*under+.013*accent;
        lift-=.004*(1.-smoothstep(-81.,-40.,h+.29*span));

    } else if c==22. {
        // Continue the comb around the arc over the tie. The old top
        // triangles double back in UV space, which makes a zigzag in
        // profile. Blend the radial section into the straight fall.
        let turn=smoothstep(61.,140.,h);
        let outer=smoothstep(45.,60.,d)*(1.-smoothstep(40.,66.,span));
        let tail=mix(smoothstep(73.,107.,d),outer,turn);
        // The reverse faces of the two long front pieces use the same
        // rest coordinates as their fronts. Project down, through the tips.
        let face_lock=(1.-smoothstep(-32.,-15.,d))*smoothstep(26.,48.,span)
            *(1.-smoothstep(25.,92.,h+.092*d+.7*sin(.24*span)));
        if face_lock>.001 {
            let lengthwise=clamp((78.-h)/166.,.005,.992);
            let across=.50+.0057*(d+67.)+.0017*(span-58.)+.004*sin(3.*lengthwise);
            let comb=.207*stroke_plate(1.,vec2<f32>(across,lengthwise),pitch)
                +.084*stroke_plate(3.,vec2<f32>(across*1.075-.02,lengthwise),pitch*1.15);
            let grey=clamp(.493+comb,.366,.64);
            // Stock singles carry the calibrated tip colour in the
            // source. A fresh projected dye made a visible dark ledge.
            let single=rgb*exp2((grey-.493)*5.06);
            let flow=select(single,projected_hair(p,grey),iris_data.sweep.w>0.);
            return mix(rgb,flow,face_lock*s);
        }
        if tail<.001 {return rgb;}
        let radial=length(vec2<f32>(d-54.,max(0.,h-104.)));
        let side=smoothstep(12.,32.,span)*smoothstep(46.,104.,h);
        let arch=.45+.0097*(radial-49.);
        let arc=max(.009,.184+.114*(atan2(max(1.,d-54.),h-104.)-1.571));
        let along=mix((158.-h)/293.,arc,turn);
        let across=z/clamp(72.-.084*min(h,120.),50.,81.);
        let curve=.5+.417*across+.004*sin(4.*along+.53*across);
        let strands=.205*stroke_plate(3.,vec2<f32>(curve,along),pitch)
            +.086*stroke_plate(1.,vec2<f32>(.91*curve+.025+.003*cos(6.*along),along),pitch*1.22);
        value=strands;
        lift=-.005-.042*(1.-smoothstep(.0,.26,along));
        let rim=smoothstep(31.,71.,radial);
        lift+=turn*(.012*rim-.004-.025*(1.-rim));
        // A side view needs the stroke field in the plane of the bend.
        // Merging UVs here creates a kink as an edge turns away from us.
        // Interpolate the two sampled fields instead.
        let return_arc=.218*stroke_plate(1.,vec2<f32>(arch+.006*sin(along*7.),along),pitch)
            +.102*stroke_plate(3.,vec2<f32>(1.1*arch-.06,along*.92),pitch*1.03);
        value=mix(value,return_arc,side);
        blend=tail*(.77+.19*smoothstep(94.,121.,d));
        // Retain the starting pigment grades on the stock palettes.
        if iris_data.sweep.w<0. {
            let low=.016*cos(24.*curve+.9*sin(4.*along))+.009*sin(50.*curve-.6*along);
            let grade=select(vec3<f32>(.98,.98,1.13),vec3<f32>(1.63,1.54,1.35),iris_data.params.z==2.);
            let inside=1.-smoothstep(93.,127.,d);
            let depth=1.-.16*mix(inside,1.-rim,turn)-.043*abs(across);
            let ribs=0.013*cos(38.*arch-.4*sin(4.*along))+.011*sin(25.*arch+along);
            let grey=clamp(.5+lift+mix(strands+low,return_arc+ribs,side),.35,.64);
            let flow=projected_hair(p,grey)*pow(grade*depth,vec3<f32>(2.2));
            let amount=mix(smoothstep(68.,83.,d),outer,turn);
            return mix(rgb,flow,amount*s);
        }
    } else if c==61. || c==65. || c==53. || c==57. {
        let high=c<60.;
        let center=select(235.,318.,high);
        let above=smoothstep(select(107.,213.,high),select(163.,243.,high),h);
        let reach=smoothstep(select(103.,72.,high),select(165.,134.,high),d);
        let side=atan2(z,max(19.,d-select(124.,103.,high)));
        let f=(center-h)/select(274.,187.,high)+.5;
        let u=.5+.221*side+.049*(z/107.)*(1.-abs(f-.5));
        let waves=stroke_plate(2.,vec2<f32>(u,f),pitch*.72);
        value=waves*.205+.088*stroke_plate(0.,vec2<f32>(u+.02*sin(side*8.+f*5.),f),pitch*.83);
        lift=-.013-.03*abs(f-.5);
        blend=above*reach*.97;
    } else if c==54. || c==58. {
        let rear=smoothstep(67.,107.,d)*(1.-smoothstep(-40.,-13.,h));
        let u=.5+.0061*z;
        let f=(-h-5.)/126.;
        value=stroke_plate(1.,vec2<f32>(u,f),pitch*1.29)*.194;
        lift=-.011-.051*(1.-smoothstep(.18,.46,f));
        blend=rear*.86;
    }
    if c==42. || c==43. || c==44. || c==46. || c==47. || c==77. {
        // Upright rear sections. A gathered crown pulls the strokes
        // inward. Flared tips instead swing out from the shoulder.
        let gathered=c==42. || c==77.;
        let folded=c==44.;
        let reach=smoothstep(17.,65.,d)*(1.-smoothstep(118.,169.,h));
        if reach<.001 { return rgb; }
        let t=clamp((167.-h)/select(283.,335.,c==46. || c==47.),.0,1.);
        let z0=z/117.;
        let a=atan2(z,d+21.);
        let breadth=smoothstep(35.,88.,span);
        let spread=select(select(-.21,.14,c==47.),.42,gathered);
        let curl=mix(.328*z0,.261*a,breadth)*(1.+spread*(t-.36));
        let edge=select(0.,sin(5.2*t)*.046,folded);
        let sweep=select(0.,.097,c==47.)*z0*exp2(-pow(abs(t-.32)/.31,2.));
        let relax=select(.0,1.,c==47.);
        let shift=relax*(.021*sin(5.6*t-2.3*z0)+.014*cos(9.2*z0+5.*t)
            -.019*sin(7.*t+3.2*z0)*smoothstep(.33,.88,t));
        let q=.5+curl+edge*z0+.009*sin(5.*a+t*2.)+sweep+shift;
        let f=stroke_plate(0.,vec2<f32>(q,t),pitch);
        let g=stroke_plate(3.,vec2<f32>(.47+1.08*curl+.012*sin(8.*t+a)+shift*.76,t),pitch*1.12);
        lift=-.007-.029*smoothstep(.70,.99,t)+.011*exp2(-pow(abs(t-.36)/.12,2.));
        let shade=select(.10,.33,gathered)*(1.-smoothstep(-60.,38.,h));
        value=(.201*f+.137*g)-shade*.18;
        blend=reach*select(.45,select(.7,.79,c==47.),c==46. || c==47.);
        if c==47. {
            let centre=1.-smoothstep(38.,89.,span);
            blend=max(blend,.94*centre*smoothstep(22.,62.,d));
            let layer=exp2(-pow(abs(t-.52-.13*sin(3.*z0+1.6)-.04*cos(11.*z0))/.074,2.));
            value+=.015*sin(35.*q-2.*t)-.018*layer;
        }
        if folded || gathered {
            // Retain the original direction of the tied strands.
            blend*=smoothstep(-25.,55.,h);
        }
    }
    if c==62. || c==66. {
        // The loop and the cap are distinct. Keep the inner return in
        // shadow as the hair bends away from the band.
        let loop_mask=smoothstep(100.,132.,d)*smoothstep(219.,242.,h)*(1.-smoothstep(40.,51.,span));
        let reach=clamp((d-96.)/121.,0.,1.);
        let theta=atan2(z,max(9.,h-242.));
        let q=.503+.194*theta+.017*sin(4.8*reach+2.*theta);
        let roll=stroke_plate(1.,vec2<f32>(q,reach),pitch*1.13);
        let wisps=stroke_plate(3.,vec2<f32>(.51+.0059*z+.004*sin(reach*8.),reach),pitch*1.06);
        value=.197*roll+.086*wisps;
        lift=-.007-.062*(1.-smoothstep(236.,262.,h))-.037*(1.-smoothstep(.04,.46,reach));
        blend=.75*loop_mask;
    }
    if c>50. && c<69. {
        // The caps on the small heads mirror on the centreline. Follow
        // the round of the scalp between the part and the ears. Keep the
        // tuft, knot, ornaments and separate tails in their own mappings.
        let wedge=c==52. || c==56.;
        let seam=c==54. || c==58.;
        let ribbon=c==64. || c==68.;
        let pony=c==63. || c==67.;
        let flat=c==62. || c==66.;
        let main=smoothstep(0.,84.,d)*(1.-smoothstep(201.,290.,h));
        let slot=select(1.,1.-smoothstep(89.,146.,span),ribbon || pony);
        let knotcut=select(1.-smoothstep(157.,212.,d),1.,wedge || seam || flat);
        let weight=main*slot*(1.-blend)*knotcut;
        if weight>.001 {
            let along=clamp((290.-h)/335.,0.,1.);
            let theta=atan2(z,max(1.,d+31.));
            let ratio=select(.063,.16,pony || ribbon || seam);
            let curve=theta*(.252+ratio*along)+.00028*z;
            let curl=.008*sin(5.2*theta-4.*along)+.023*cos(3.8*along)*theta;
            let q=.5+curve+curl;
            let wav=stroke_plate(select(2.,1.,flat),vec2<f32>(q,along),pitch*.79);
            let fine=stroke_plate(3.,vec2<f32>(q-.021*cos(7.*theta-4.*along),along),pitch*.78);
            let knot=select(.008,.027,seam || ribbon);
            // Old cards near the nape have their grain at a right angle.
            // Soften the valley beneath the shorter cut and carry the
            // colour through to the lowest points.
            let overlap=select(0.,.010,wedge)*exp2(-pow(abs(h-82.+18.*cos(7.*theta))/27.,2.));
            let dim=select(-.019,-.011,wedge)-knot*smoothstep(.65,.89,along)-overlap;
            let middle=1.-smoothstep(26.,111.,span);
            let amount=weight*select(select(.25+.45*middle,.53+.34*middle,flat || seam),.43+.087*middle,wedge);
            value=mix(value,.214*wav+.121*fine,amount/max(.001,amount+blend));
            lift=mix(lift,dim,amount/max(.001,amount+blend));
            blend+=amount;
        }
    }
    if blend<.001 {return rgb;}
    let grain=clamp(.5+lift+value,.35,.64);
    if c==24. && iris_data.sweep.w<=0. {
        return rgb*exp2(3.83*(grain-.5)*s*blend);
    }
    return mix(rgb,comb_colour(rgb,p,grain),blend*s);
}


// Only carved into existing hair cutouts. Independent left and right
// contours break the mirror without moving any vertex or exposing UV padding.
fn tip_cut(uv:vec2<f32>,side:f32,footprint:f32)->f32 {
    let style = u32(iris_data.params.x-1.)*8u + u32(iris_data.params.y-1.);
    let p = fract(uv)*1024.;
    let tile = vec2<u32>(p/16.);
    let i = style*4096u+tile.y*64u+tile.x;
    let id = vec2<u32>(round(textureLoad(fringe,vec2<u32>(i%2048u,i/2048u),0).rg*255.));
    let code = id.x+id.y*256u;
    if code==0u {return 0.;}
    let k = code-1u;
    let origin = vec2<f32>(vec2<u32>(1u+18u*(k%112u),129u+18u*(k/112u)));
    let loc = origin+(p-vec2<f32>(tile)*16.);
    let pair = textureSampleLevel(fringe,samp,loc/vec2<f32>(textureDimensions(fringe)),0.).rg;
    return mix(pair.r,pair.g,smoothstep(.489,.511,side))*(1.-smoothstep(1.8,5.,footprint));
}

// Keep the material response common between the portrait and field rigs.
// Derivatives are supplied before the alpha test. No derivatives inside
// the per-fragment hair branch, including on tiny individual cards.
fn groom_batch(in: VertexOut) -> bool {
    return on_face(in) || (in.piece & 512u) != 0u;
}

// Hume F 8. The two lobes scatter along the direction measured in the
// Studio 90 fibre texture. Reversing a tangent on a mirrored island
// must not rotate the glint. Both peaks vanish with the incident light.
// Per-style occlusion in the head's rest frame. A lower lock loses
// direct illumination under its neighbour while the top lip catches a
// little grazing light. The masks follow the same head through turns
// and motion, independently of the dye or a mirrored UV island.
// Layered relief at a junction should break up into fibres, not a
// smooth outline. Use the groom's luminance relative to its immediate
// neighbourhood. Sample at a fixed material scale, independent of zoom.
fn lock_contrast(in:VertexOut, hair:f32, tone:vec3<f32>, facing:f32, span:f32) -> f32 {
    if iris_data.flags.y==0u || hair<=.05 || !groom_batch(in) {return 1.;}
    let strand=dot(tone,vec3<f32>(.299,.587,.114));
    let local=textureSampleLevel(tex,samp,in.uv,2.9);
    let level=dot(to_gamma(local.rgb),vec3<f32>(.299,.587,.114));
    let trust=smoothstep(.79,.91,local.a)*smoothstep(.05,.99,hair)*(1.-smoothstep(.005,.022,span));
    let relief=clamp((strand-level)/max(.145,level),-.30,.30);
    return 1.+trust*relief*(.25+.19*facing);
}

// The two channels share a local height profile, just as on the F8
// sweep. Evaluate its slope on the deformed surface so the key moves
// across a lock as the head turns. Keep the optical seam on the hair.
fn lip_height(pos:vec3<f32>)->f32 {
    let mask=textureSampleLevel(lock_field,samp,clamp(pos,vec3<f32>(.00625),vec3<f32>(.99375)),0.).rg;
    return dot(mask,vec2<f32>(-1.94,1.76));
}

fn lock_normal(in:VertexOut,wx:vec3<f32>,wy:vec3<f32>,cx:vec3<f32>,cy:vec3<f32>,strand:f32,span:f32)->vec3<f32> {
    if iris_data.flags.x==0u || iris_data.flags.y==0u || in.tsl.x<=0. || strand<=.06 || span>.021 || !groom_batch(in) {return in.normal;}
    let bounds=iris_data.flags.yzw;
    let lo=vec3<f32>(bounds & vec3<u32>(255u));
    let hi=vec3<f32>(bounds >> vec3<u32>(8u));
    let unit=255./max(hi-lo,vec3<f32>(1.));
    let pos=(in.tsl-lo/255.)*unit;
    if any(pos<=vec3<f32>(0.)) || any(pos>=vec3<f32>(1.)) {return in.normal;}
    let big=iris_data.params.x==5. || iris_data.params.x==6.;
    let scale=vec3<f32>(select(400.,760.,big),440.,456.)*select(1.,.655,big);
    let a=length(cx*scale);
    let b=length(cy*scale);
    let near=1.-smoothstep(1.7,5.7,max(a,b));
    if near<.001 || min(a,b)<.0001 {return in.normal;}
    let x=cx*unit*(2.1/a);
    let y=cy*unit*(2.1/b);
    let hx=(lip_height(pos+x)-lip_height(pos-x))/4.2;
    let hy=(lip_height(pos+y)-lip_height(pos-y))/4.2;
    let dx=normalize(wx+vec3<f32>(1e-9));
    let dy=normalize(wy+vec3<f32>(1e-9));
    let k=dot(dx,dy);
    let grad=((hx-k*hy)*dx+(hy-k*hx)*dy)/max(.4,1.-k*k);
    let n=normalize(in.normal+vec3<f32>(1e-7));
    let weight=near*smoothstep(.06,.94,strand)*(1.-smoothstep(.006,.021,span));
    let slope=grad-n*dot(grad,n);
    let cut=iris_data.params.x*10.+iris_data.params.y;
    let depth=select(select(1.,.22,cut==26.),.10,cut==76.);
    return normalize(n-.77*weight*depth*slope*inverseSqrt(1.+10.*dot(slope,slope)));
}

fn layer_light(in:VertexOut, key:vec3<f32>, hair:f32, footprint:f32)->f32 {
    if iris_data.flags.x==0u || iris_data.flags.y==0u || in.tsl.x<=0. || hair<=.04 || !groom_batch(in) {return 1.;}
    let bounds=iris_data.flags.yzw;
    let lo=vec3<f32>(bounds & vec3<u32>(255u));
    let hi=vec3<f32>(bounds >> vec3<u32>(8u));
    let pos=(in.tsl*255.-lo)/max(hi-lo,vec3<f32>(1.));
    if any(pos<=vec3<f32>(0.)) || any(pos>=vec3<f32>(1.)) {return 1.;}
    let masks=textureSampleLevel(lock_field,samp,clamp(pos,vec3<f32>(.00625),vec3<f32>(.99375)),0.).rg;
    let n=normalize(in.normal+vec3<f32>(1e-6));
    let sun=clamp(dot(n,key),0.,1.);
    let id=u32(iris_data.params.x*10.+iris_data.params.y);
    let shadow=masks.r*(.518-.187*sun);
    let rim=masks.g*(.066+.138*sun)*(1.-masks.r);
    let amount=smoothstep(.05,.92,hair)*(1.-smoothstep(.012,.041,footprint));
    var fold=rim-shadow;
    let up=240.-400.*in.tsl.x;
    let back=440.*in.tsl.y-215.;
    let side=456.*abs(in.tsl.z-.5);
    // On blunt crops a single continuous ridge reads like a band.
    // Lose the contact gradually between groups of tips on the nape.
    let lateral=456.*(in.tsl.z-.5);
    if id==11u || id==12u || id==14u || id==24u || id==41u {
        let bias=select(1.,.73,id==12u);
        let bend=side+.115*up+3.*sin(.067*up);
        let gaps=.5+.5*sin(.23*bend+cos(.17*lateral));
        let comb=smoothstep(6.,50.,back);
        let f=select(1.,1.-.48*smoothstep(14.,62.,side),id==12u);
        fold*=bias*f*mix(1.,.42+.34*gaps,comb);
    }
    // Keep only the shadow immediately under the lifted front locks.
    if id==13u {fold*=.36*(1.-smoothstep(-16.,18.,back));}
    if id==14u {fold*=.32*(1.-smoothstep(-64.,-26.,back));}
    if id==22u {
        // The long tail is wider than the nape. Separate each lateral
        // fold from the middle fan, and leave the visible ear uncovered.
        let tail=smoothstep(78.,121.,back);
        let spread=45.-.149*up+.021*min(0.,up);
        let u=lateral/spread;
        let edge=abs(u+.024*sin(up*.041));
        let ring=exp2(-pow(abs(up-128.)/16.,2.));
        let turn=smoothstep(32.,122.,up);
        let flank=smoothstep(.56,1.38,edge);
        let wave=.082*sin(.033*up+u*1.55);
        let left_fold=exp2(-pow(abs(u+.42+wave)/.103,2.))*smoothstep(-109.,42.,up);
        let right_fold=exp2(-pow(abs(u-.53+.54*wave)/.137,2.))*(1.-smoothstep(36.,134.,up));
        let fan=exp2(-pow(abs(u-.12+wave)/.38,2.));
        let cap=smoothstep(44.,77.,back)*(1.-smoothstep(79.,105.,back));
        let occlusion=cap*(1.-smoothstep(26.,68.,side))*(1.-smoothstep(82.,137.,up));
        fold+=tail*((.031+.062*sun)*fan-(.081-.027*sun)*(left_fold+right_fold)
             -flank*(.12-.048*sun)+turn*.022-ring*.161);
        fold-=occlusion*(.314-.132*sun);
    }
    if id==53u || id==57u {
        // A floating brush above the tie, with the cap visible through
        // the two lateral gaps. Do not throw a stripe around the head.
        let h=480.-760.*in.tsl.x;
        let fan=1.-smoothstep(24.,87.,side);
        let pocket=exp2(-pow(abs(h-195.-.17*side)/26.,2.));
        let fall=smoothstep(80.,149.,back)*(1.-smoothstep(176.,211.,back));
        let ring=exp2(-pow(abs(h-222.)/15.,2.))*smoothstep(158.,204.,back);
        fold-=fan*(pocket*fall*(.39-.12*sun)+ring*.145);
        fold+=fan*smoothstep(225.,302.,h)*(.035+.113*sun);
    }
    if id==54u || id==58u {
        let h=480.-760.*in.tsl.x;
        let gather=exp2(-pow(abs(h+60.+side*.26)/22.,2.));
        let behind=smoothstep(78.,133.,back)*(1.-smoothstep(33.,76.,side));
        fold-=behind*gather*(.34-.13*sun);
    }
    if id==63u || id==67u {
        // Lose the pinched centre of the part below the curled bunches.
        let h=480.-760.*in.tsl.x;
        let backcomb=smoothstep(54.,136.,back);
        let root=exp2(-pow(abs(h-205.-.34*(side-85.))/36.,2.));
        let sidecap=smoothstep(51.,103.,side)*(1.-smoothstep(111.,148.,side));
        fold*=1.-.51*backcomb*(1.-smoothstep(25.,96.,side));
        fold-=sidecap*backcomb*root*(.214-.085*sun);
    }
    if id==22u {
        // No painted furrows on the smooth side panel above the ear.
        let temple=smoothstep(-48.,-14.,back)*(1.-smoothstep(42.,76.,back))
                 *smoothstep(32.,56.,side)*smoothstep(42.,68.,up);
        fold*=1.-.85*temple;
    }
    if id==21u {
        // The cap is swept as one piece between the tie and the temple.
        let comb=smoothstep(7.,41.,back)*smoothstep(50.,96.,up);
        fold*=1.-.88*comb;
    }
    if id==24u {
        // No cast shadow along the continuous centre part.
        fold*=smoothstep(4.,22.,abs(lateral-6.))+(1.-smoothstep(4.,22.,abs(lateral-6.)))*(1.-smoothstep(75.,104.,up));
    }
    if id==25u {
        let top=smoothstep(115.,144.,up);
        fold*=1.-.82*top;
    }
    if id==76u {
        // The floating tips cast no stripe on the outer fall behind
        // them. Retain a narrow pocket at the receiving side of the root.
        let cap=smoothstep(19.,52.,side)*smoothstep(-42.,-4.,back);
        let hem=smoothstep(38.,78.,back)*(1.-smoothstep(-56.,9.,up));
        fold*=1.-.96*max(cap,hem);
    }
    if id==26u {
        // Keep short undercuts below the lifted tufts. Never draw a
        // horizontal band through the long hanging side panels.
        fold*=.22;
        let gather=hf6_guide(in.tsl).x;
        let lip=exp2(-pow(abs((gather-69.)/6.3),2.))*smoothstep(11.,45.,back);
        fold-=lip*(.101-.04*sun);
    }
    if id==87u {
        let crest=smoothstep(64.,125.,up);
        // The axial ridges are real, the belt halfway up the tuft isn't.
        fold*=1.-.87*crest;
    }
    if id==71u || id==72u || id==73u {
        // Loose ends on these bobs turn away from the face. Avoid
        // drawing a dark belt across the back of the cut.
        let panel=select(smoothstep(13.,53.,back),smoothstep(-34.,-1.,back),id==73u);
        fold*=1.-panel*(.40+.17*sin(.195*lateral+.062*up));
    }
    if id==78u {
        // The metal fillet rests on short swept sections over both
        // brows. Shade the small exposed fans just under its edge.
        let temple=(1.-smoothstep(-84.,-56.,back))*smoothstep(11.,22.,side)
            *(1.-smoothstep(39.,56.,side));
        let line=up-73.+.028*(side-18.);
        let flap=(1.-smoothstep(-1.,2.,line))*exp2(-pow(abs(line+1.)/6.7,2.));
        fold-=temple*flap*(.35-.11*sun);
    }
    if id==42u {
        // The plait continues from the crown down behind both ears.
        // Alternate the two rows so the lower arch tucks back under.
        let across=back+.414*up-89.+.33*max(0.,up-127.)+.39*max(0.,31.-up);
        let u=(atan2(side,up-51.)+.04)*24.;
        let v=across/15.;
        let bulk=exp2(-v*v*1.55)*smoothstep(-18.,18.,up);
        let weft=cos(1.18*u+abs(v)*4.9+1.56*tanh(5.*v));
        let trough=1.-smoothstep(-.98,.03,weft);
        let middle=exp2(-46.*v*v);
        let knot=bulk*((.068+.164*sun)*weft-.16*trough-.16*middle+.085);
        let foot=exp2(-3.4*pow(abs(abs(v)-1.05),2.))*smoothstep(-19.,19.,up);
        fold=fold*.72+knot-foot*(.23-.073*sun);
    }
    if id==38u {
        // Loose nape below the fan. Keep the projecting bun bright.
        let fall=smoothstep(29.,76.,back)*(1.-smoothstep(101.,130.,back));
        let tuck=exp2(-pow(abs(up-42.+side*.18)/43.,2.));
        fold-=fall*(.135+.324*tuck)*(1.-.27*sun);
        let tie=smoothstep(102.,142.,back)*(1.-smoothstep(144.,180.,back));
        fold-=tie*smoothstep(45.,88.,up)*(.32-.09*sun);
        fold+=smoothstep(143.,197.,back)*(.06+.08*sun);
    }
    if id==52u {
        // The small crown tuft fans into two rows of scalloped leaves.
        // The second row sits in the first one's ambient shade.
        let h=480.-760.*in.tsl.x;
        let angle=atan2(side,back+.0001);
        let wave=abs(sin(6.5*angle+.09*sin(3.*angle)));
        let step1=h-70.-22.*wave-10.*cos(angle*3.);
        let recess=exp2(-pow(abs(step1+11.)/16.,2.));
        let lift=exp2(-pow(abs(step1-12.)/23.,2.));
        let low=1.-smoothstep(6.,113.,h);
        let rear=smoothstep(-34.,66.,back);
        fold+=rear*(lift*(.078+.076*sun)-recess*(.18-.064*sun)-low*.15);
        let root=exp2(-pow(abs(h-279.)/21.,2.));
        fold-=root*(1.-smoothstep(21.,76.,side))*.24;
    }
    if id==75u {
        let bow=up-94.-.59*side;
        let near=1.-smoothstep(-88.,-32.,back);
        let lower=near*smoothstep(0.,13.,-bow)*(1.-smoothstep(41.,81.,side));
        fold+=lower*(.063+.092*sun);
    }
    return 1.+clamp(fold,-.36,.182)*amount;
}


fn hf8_strength() -> f32 {
    if iris_data.params.x==2. && iris_data.params.y==8. && iris_data.flags.x!=0u {
        return max(-iris_data.params.z-1.,0.);
    }
    return 0.;
}
// The temple tucks behind the ear on just the exposed side. Use one
// transverse coordinate for strand colour, lock relief and anisotropy.
// Coordinates are fixed in the bind pose, including across UV splits.
// The side seam follows the hair panels through (-7,73), (25,77)
// and (55,90) mm (back, up). The upper locks continue to the tie.
// The curtain underneath keeps the vertical strands of the HD groom.
// x = strand coordinate, y = comb weight, z = signed distance from
// the hem, w = exposed overlap. Do not brush the loose front fringe.
fn hf8_comb(p:vec3<f32>)->vec4<f32> {
    let x=240.-400.*p.x;
    let y=440.*p.y-215.;
    let z=456.*(p.z-.5);
    let rise=y+30.;
    let q=76.+(x-76.-.00345*rise*rise)/max(.65,1.+.0043*(y+40.));
    let behind=y+7.-.23*max(73.-x,0.);
    let join=68.15+2.8*(1.-smoothstep(-4.,23.,y))+.74*sin(.106*y)+.18*cos(.238*y);
    let edge=q-join;
    // Curve the first downward lock around the ear. A few longer
    // filaments carry the arc past the edge before tucking under it.
    let d=behind-4.8*exp2(-abs(edge)*.18)+.62*sin(.155*x)+.28*sin(.43*x);
    let fall=smoothstep(-3.2,3.6,d);
    let far_side=select(0.,1.,z>0.);
    let span=smoothstep(-3.,14.,y)*(1.-smoothstep(37.,61.,y));
    let bow=clamp(1.-.00106*(y-23.)*(y-23.),0.,1.);
    let tail1=(edge+.35+1.77*bow+.42*sin(.135*y+far_side))/.37;
    let tail2=(edge+1.25+2.2*bow+.69*cos(.143*y+2.7*far_side))/.29;
    let wisps=span*exp2(-abs(y-31.+far_side*15.)*.075);
    let loose=.43*span*exp2(-tail1*tail1)+.285*wisps*exp2(-tail2*tail2);
    let lower=1.-smoothstep(-1.1,1.7,edge);
    let upper=1.-lower*fall*(1.-loose);
    let near=smoothstep(29.,46.,-z)*smoothstep(-101.,-83.,y);
    let far=smoothstep(31.,51.,z)*smoothstep(-26.,-11.,y);
    let tied=(near+far)*smoothstep(15.,34.,x)*(1.-smoothstep(129.,152.,x))
             *(1.-smoothstep(56.,77.,y));
    let overlap=smoothstep(-25.,3.,y)*(1.-smoothstep(55.,76.,y))
                *smoothstep(33.,51.,abs(z));
    return vec4<f32>(q,tied*upper,edge,overlap);
}
// Broad lock curvature in millimetres in the head's bind frame. This
// supplies a slope to the light calculation, never a stripe of colour.
// The local fall follows the bang, the swept temple and the rear fan.
fn hf8_profile(p: vec3<f32>)->vec2<f32> {
    let x=240.-400.*p.x;
    let y=440.*p.y-215.;
    let z=456.*(p.z-.5);
    let side=abs(z);
    let crown=smoothstep(72.,144.,x);
    let swept=smoothstep(-38.,9.,y)*(1.-smoothstep(42.,86.,y))
             *smoothstep(48.,95.,x)*smoothstep(15.,47.,side);
    // Continuous around the ear. Blend the relief of the two surfaces
    // rather than lerping incompatible texture coordinates.
    let a=atan2(z,.0001-y);
    let rise=clamp((x-55.)*.011,-1.25,1.18);
    let arc=a+.093*rise*cos(a)+.023*sin(4.*a+.67*rise)+.014*cos(5.*a-.9*rise);
    let tip=1.-smoothstep(-42.,55.,x);
    let main=cos(19.*arc+.57*sin(6.*arc+.9*rise)+.13*rise);
    let lead=.78*main+.42*cos(11.*arc+.63*rise)+.23*cos(27.*arc-.47*rise);
    let turn=x+.31*y-.0037*y*y;
    let b=turn*.298+.47*sin(.076*turn+.64*rise);
    let crest2=.58*cos(b)+.39*cos(.63*b-.6)+.16*cos(1.6*b+.52);
    let radial=smoothstep(22.,86.,length(vec2<f32>(z,y)));
    let lift=lead*(.06+.94*radial)*(1.-.32*crown-.28*tip);
    let comb=hf8_comb(p);
    let phase=comb.x*.286+.52*cos(.13*comb.x);
    let brush=.81*cos(phase)+.42*cos(.63*phase-.75)+.22*cos(1.71*phase);
    // Roll the top layer into the light, then turn it under. No
    // interpolation of tangents between the crossing sets of hairs.
    let roll=(comb.z-6.)/7.;
    let fold=comb.w*exp2(-roll*roll);
    let bottom=mix(lift,crest2,swept*(1.-comb.w));
    let profile=mix(bottom,brush*.72,comb.y)+1.76*fold;
    // The edge of the short fan stands clear of the long layer, which
    // darkens towards its root. Taper the occlusion along the hem.
    let over=smoothstep(83.,100.,y)*(1.-smoothstep(22.,43.,side));
    let end=over*(1.-smoothstep(31.,75.,x));
    let collar=(1.-smoothstep(-47.,5.,x))*smoothstep(8.,56.,y);
    let bang=(1.-smoothstep(45.,85.,x))*(1.-smoothstep(-91.,-56.,y));
    let root=smoothstep(109.,148.,x)*(1.-smoothstep(0.,51.,abs(y+5.)));
    let temple=smoothstep(36.,65.,side)*smoothstep(6.,33.,y)*(1.-smoothstep(44.,85.,y));
    let beneath=exp2(-pow(abs((x-47.+.18*(y-34.))/23.),2.))*temple;
    let edge=1.-smoothstep(3.,22.,abs(x-(32.+.44*side)));
    let close=edge*smoothstep(52.,78.,y)*(1.-smoothstep(86.,110.,y));
    let tuck=comb.w*exp2(-comb.z*comb.z*.092);
    let turn_in=comb.w*exp2(-abs(y-1.-.14*max(70.-x,0.))*.086)
                 *smoothstep(34.,60.,x)*(1.-smoothstep(67.,79.,x));
    let cavity=.154*end+.186*collar+.155*bang+.142*root+.085*beneath+.147*close+.099*tuck+.066*turn_in;
    return vec2<f32>(profile,cavity);
}
fn hf8_form(in:VertexOut,wx:vec3<f32>,wy:vec3<f32>,cx:vec3<f32>,cy:vec3<f32>,power:f32)->vec4<f32> {
    let layer=hf8_profile(in.tsl);
    let scale=vec3<f32>(400.,440.,456.);
    let a=max(.001,length(cx*scale));
    let b=max(.001,length(cy*scale));
    let kx=1./max(a,1.);
    let ky=1./max(b,1.);
    let hx=(hf8_profile(in.tsl+cx*kx).x-layer.x)/(kx*a);
    let hy=(hf8_profile(in.tsl+cy*ky).x-layer.x)/(ky*b);
    let n=normalize(in.normal+vec3<f32>(1e-7));
    let dx=normalize(wx+vec3<f32>(1e-9));
    let dy=normalize(wy+vec3<f32>(1e-9));
    let correlation=dot(dx,dy);
    let slope=(hx*dx+hy*dy-correlation*(hy*dx+hx*dy))/max(.40,1.-correlation*correlation);
    let limit=inverseSqrt(1.+11.*dot(slope,slope));
    let strength=limit*(.42+.27*power)*(1.-smoothstep(1.6,6.,min(a,b)));
    let normal=normalize(n-strength*(slope-n*dot(slope,n)));
    return vec4<f32>(normal,layer.y);
}


// A shallow cartilage cross-section in the curved F8 ear's rest frame.
// Return height in mm, local tone change and a feathered skin boundary.
fn hf8_ear(p:vec3<f32>)->vec3<f32> {
    let up=240.-400.*p.x;
    let back=440.*p.y-215.;
    let side=abs(456.*(p.z-.5));
    let y=(54.-up)/51.;
    let x=(back+26.)/30.-.095*(y-.48);
    let r=length(vec2<f32>((x-.467)*1.94,(y-.457)*2.15));
    let area=(1.-smoothstep(.97,1.14,r))*smoothstep(55.,64.,side);
    if area<.001 {return vec3<f32>(0.);}
    let along=smoothstep(.06,.28,x)*(1.-smoothstep(.64,.84,y));
    let rim=along*exp2(-pow(abs(r-.874)/.098,2.));
    let channel=along*exp2(-pow(abs(r-.673)/.073,2.));
    // Follow the antihelix up from the lobe. Give its two arms different
    // lengths and taper them off independently into the upper bowl.
    let u=y-.46;
    let stem=x-.574+.36*u+3.7*u*u;
    let trunk=exp2(-stem*stem*493.)*smoothstep(.29,.387,y)*(1.-smoothstep(.57,.689,y));
    let branch=x-.566-.78*(y-.367)-1.65*(y-.367)*(y-.367);
    let front=exp2(-branch*branch*545.)*smoothstep(.139,.236,y)*(1.-smoothstep(.32,.409,y));
    let branch2=x-.584+.74*(y-.37)+1.1*(y-.37)*(y-.37);
    let rear=exp2(-branch2*branch2*837.)*smoothstep(.207,.264,y)*(1.-smoothstep(.321,.397,y));
    // Blend the sloped arms before taking normal derivatives. A hard
    // maximum here produces a hairline crease right at their junction.
    let arms=front+.76*rear*(1.-front);
    let ridge=arms+trunk*(1.-arms);
    let fossa=exp2(-116.*(x-.565)*(x-.565)-209.*(y-.255)*(y-.255));
    // The forward lip sweeps down into a shallow ledge. Separate the
    // small tragus from the lower fold without outlining the whole lobe.
    let cross=y-.358-.39*(x-.245)+1.36*(x-.31)*(x-.31);
    let shelf=exp2(-cross*cross*725.)*smoothstep(.098,.252,x)*(1.-smoothstep(.317,.487,x));
    let inner=x-.247-.16*(y-.545);
    let tragus=exp2(-inner*inner*138.-(y-.55)*(y-.55)*194.);
    let pit=exp2(-(x-.345)*(x-.345)*64.-(y-.533)*(y-.533)*69.);
    let meatus=exp2(-(x-.329)*(x-.329)*213.-(y-.549)*(y-.549)*189.);
    let ledge=y-.65+1.16*(x-.377)*(x-.377);
    let lower=exp2(-ledge*ledge*526.-(x-.442)*(x-.442)*78.);
    let lip=exp2(-(x-.395)*(x-.395)*41.-(y-.709)*(y-.709)*497.);
    let fold=.62*rim+.81*ridge+.77*tragus-.41*channel-.34*pit-.29*lip
        +.56*shelf+.47*lower-.27*fossa-.30*meatus;
    let tone=.118*rim+.46*ridge+.88*tragus-.355*channel-.22*lip
        +.58*pit-.57*meatus-.42*smoothstep(.9,1.056,r)*along
        +.42*shelf+.31*lower-.176*fossa;
    return vec3<f32>(fold,tone,area);
}
fn hf8_light(in:VertexOut, light:vec3<f32>, base:f32, hair:f32) -> f32 {
    if hair<=.001 || in.tsl.x<=0. || hf8_strength()==0. {return base;}
    let n=normalize(in.normal+vec3<f32>(1e-6));
    let d=dot(n,light);
    let wrap=clamp((d+.19)/1.19,0.,1.);
    let through=.092*smoothstep(.1,.94,-d);
    return mix(base,wrap+through,.39*hair);
}
// Both sides meet at the part but have different overlaps. Work in
// bind-pose millimetres. Only the swept panel receives this shade.
// Atlas position separates it from the loose cards and from the
// exposed sideburn, which can occupy the same space in profile.
fn hf8_fringe(p:vec3<f32>,uv:vec2<f32>,light:f32)->f32 {
    let up=240.-400.*p.x;
    let back=440.*p.y-215.;
    let z=456.*(p.z-.5);
    let panel=128.*uv;
    if up<43. || up>156. || back>5. || panel.x<72. || panel.y<39. {return 1.;}
    let receive=smoothstep(72.,80.,panel.x)*smoothstep(39.,46.,panel.y)
        *(1.-smoothstep(-13.,5.,back));
    // Trace the long lock from the ear to the part. On the other
    // temple the short fringe ends higher and clears the low roots.
    let h=up-75.5;
    let long_edge=-28.2-.18*h-.47*max(h,0.)-.21*max(h-33.5,0.);
    let rise=up-96.;
    let short_edge=-78.3+.422*rise+1.08*max(-rise,0.)-.94*max(rise-27.,0.);
    let left=smoothstep(-12.,19.,z);
    let part=smoothstep(112.,134.,up)*(1.-smoothstep(7.,42.,abs(z)));
    let line=mix(mix(short_edge,long_edge,left),-74.5,part);
    let dist=back-line;
    let skirt=mix(smoothstep(80.,99.,up),smoothstep(43.,79.,up),left);
    let fade=skirt*(1.-smoothstep(122.,147.,up))*(1.-.48*part);
    // Keep some fill in the gap, especially under a frontal key.
    // The narrow contact and diffuse skirt have separate falloffs.
    let spread=mix(12.9,10.6,left)-3.4*light;
    let d=(dist-1.45)/spread;
    let edge=exp2(-d*d);
    let halo=.73*edge+.27*exp2(-.34*d*d);
    let cover=receive*fade*smoothstep(-8.,.5,dist);
    let fall=cover*halo*mix(.28,.368,left)*(1.-.335*light);
    // At the short corner the first few strands curl towards the
    // forehead before meeting the main sweep. Taper the extra contact
    // towards the crown and fade it out above the bare sideburn.
    let start=(1.-left)*receive*smoothstep(83.,98.,up)*(1.-smoothstep(117.,137.,up));
    let fold=(back-short_edge-2.4)/(6.8-1.9*light);
    let contact=start*exp2(-fold*fold)*(.145-.058*light)*smoothstep(-7.,0.,dist);
    return (1.-fall)*(1.-contact);
}

fn hf8_depth(p:vec3<f32>,uv:vec2<f32>,key:vec3<f32>,normal:vec3<f32>)->f32 {
    let up=240.-400.*p.x;
    let back=440.*p.y-215.;
    let side=abs(456.*(p.z-.5));
    let nape=smoothstep(31.,62.,back)*(1.-smoothstep(81.,103.,back))*
        (1.-smoothstep(31.,66.,side))*smoothstep(-9.,39.,up)*(1.-smoothstep(86.,116.,up));
    let turn=-18.+.0066*(up-95.)*(up-95.);
    let overlap=exp2(-pow(abs(back-turn)/12.,2.))*smoothstep(51.,71.,side)*smoothstep(17.,56.,up);
    let seam=exp2(-pow(abs(back-(35.-.0068*side*side))/13.,2.))*smoothstep(111.,143.,up);
    let light=clamp(dot(normalize(normal+vec3<f32>(1e-6)),key),0.,1.);
    // The hanging curtain receives shadow under the short, rounded fan.
    // Limit it to the inner layer so light still catches the outer tips.
    let hem=33.+.014*side*side;
    let below=(up-hem+3.)/17.;
    let shade=exp2(-below*below)*smoothstep(41.,65.,back)
        *(1.-smoothstep(83.,98.,back))*(1.-smoothstep(31.,54.,side));
    // The lower hair receives contact shade. Let more light under
    // the lip on the lit side. Keep the two silhouettes independent.
    let comb=hf8_comb(p);
    let inset=(comb.z+2.4)/(13.1-4.7*light);
    let receive=comb.w*(1.-smoothstep(-1.3,2.2,comb.z))*(1.-.32*comb.y);
    let cast_shadow=receive*exp2(-inset*inset)*(.399-.135*light);
    let base=1.-(.24*nape+.191*shade+.118*overlap+.16*seam)*(1.18-.41*light);
    // At the tie the gathered section is a separate UV panel. Keep
    // its raised surface in the light. Occlude the underlying crown
    // along the tapered footprint, then let the root open into the fan.
    let fan=smoothstep(104.,108.,uv.y*128.);
    let crown=smoothstep(88.,126.,up)*smoothstep(14.,37.,back);
    let tuck=abs(side-(15.+.63*(back-38.)));
    let rim=exp2(-tuck*tuck/106.)*(1.-smoothstep(58.,84.,back));
    let root=exp2(-pow(abs(back-42.)/18.,2.))*(1.-smoothstep(19.,37.,side));
    // Curve the receiving shadow around the first section of the tail.
    // Pull in from both edges, preserving the light on the convex centre.
    let edge=up-(149.-.66*side-.006*side*side);
    let spread=9.8-3.7*light;
    let under=exp2(-edge*edge/(spread*spread))*(1.-smoothstep(29.,46.,side));
    let joint=exp2(-pow(abs(back-50.+side*.25)/26.,2.))*(1.-smoothstep(14.,34.,side));
    let pinch=crown*((1.-fan)*(.35*rim+.21*root+.30*under)+fan*(.35*joint+.17*under));
    // Recess the hair against the outer helix, with soft penumbra and
    // fill on the lit side. Do not tint the skin or the loose front lock.
    let arc=vec2<f32>((back+11.5+.12*(up-32.))/16.8,(up-29.)/26.);
    let dist=length(arc)-.91;
    let ear=smoothstep(52.,66.,side)*(1.-smoothstep(83.,94.,side))
          *smoothstep(-29.,-18.,back)*(1.-smoothstep(6.,18.,back));
    let fold=ear*exp2(-dist*dist*8.4);
    let beneath=hf8_fringe(p,uv,light);
    return base*(1.-cast_shadow)*(1.-(.96-.40*light)*(pinch+.385*fold))*beneath;
}

fn fibre_spec(in:VertexOut,source:vec3<f32>,wx:vec3<f32>,wy:vec3<f32>,
              gx:vec2<f32>,gy:vec2<f32>,across_x:f32,across_y:f32)->f32 {
    let view_dir = normalize(u.eye.xyz - in.world + vec3<f32>(0.000001));
    let half_dir = normalize(view_dir + source + vec3<f32>(0.000001));
    let normal0 = normalize(in.normal + vec3<f32>(0.000001));
    let n = select(-normal0,normal0,dot(normal0,view_dir)>=0.0);
    var field=vec2<f32>(0.0);
    if iris_data.params.x!=8.0 {
        field=textureSampleLevel(fibre_axis,samp,in.uv,0.0).rg*2.0-1.0;
    }
    let angle=0.5*atan2(field.y,field.x+0.000001);
    let axis=vec2<f32>(cos(angle),sin(angle));
    var raw=wx*(gy.y*axis.x-gy.x*axis.y)+wy*(gx.x*axis.y-gx.y*axis.x);
    // The Elvaan ends have their own continuous transverse
    // coordinate. Follow it as the two tail bones flex.
    if in.nscale>=139.99 && in.nscale<=141.01 {
        raw=wx*across_y-wy*across_x;
    }
    var swept=0.;
    if hf8_strength()>0. && in.tsl.x>0. {
        swept=hf8_comb(in.tsl).y;
        let aligned=wx*across_y-wy*across_x;
        let sign_dir=select(-1.,1.,dot(aligned,raw)>=0.);
        raw=mix(normalize(raw+vec3<f32>(1e-14)),sign_dir*normalize(aligned+vec3<f32>(1e-14)),swept);
    }
    if iris_data.params.x==2. && iris_data.params.y==6. && in.tsl.x>0. {
        raw=wx*across_y-wy*across_x;
    }
    let projected=raw-n*dot(n,raw);
    let tangent=projected*inverseSqrt(max(1e-22,dot(projected,projected)));
    let conditioning=abs(gx.x*gy.y-gx.y*gy.x)/max(1e-14,length(gx)*length(gy));
    var confidence=smoothstep(0.09,0.52,length(field))*smoothstep(0.03,0.25,conditioning)*(1.0-smoothstep(0.006,0.021,max(length(gx),length(gy))));
    if in.nscale>=139.99 && in.nscale<=141.01 {
        confidence=.81*(1.-smoothstep(.029,.089,max(abs(across_x),abs(across_y))));
    }
    // The overlaid UVs on the bobs do not follow the new continuous
    // stroke field. Use a smooth response across the back seam.
    let rear=iris_data.params.x==2. && (iris_data.params.y==3. || iris_data.params.y==6.);
    if rear && iris_data.params.y==3. { confidence*=1.-smoothstep(.481,.572,in.tsl.y); }
    if rear && iris_data.params.y==6. && in.tsl.x>0. {
        confidence=.72*(1.-smoothstep(.014,.037,max(length(gx),length(gy))));
    }
    if iris_data.params.x==2. && iris_data.params.y==2. {
        // Tangent frames reverse along this mirrored strip. Use the
        // interpolated normal for the broad response across the join.
        confidence*=1.-smoothstep(72.,99.,440.*in.tsl.y-215.);
    }
    // Crossed cards share identical pigment in mirrored UV regions.
    // Let reflected light widen there, instead of tracking both frames.
    let style=iris_data.params.x*10.+iris_data.params.y;
    if style==33. || style==38. || style==72. {
        confidence*=1.-.84*smoothstep(.59,.79,in.tsl.y);
    }
    if style>=50. && style<70. {
        confidence*=1.-.81*smoothstep(.58,.86,in.tsl.y);
    }
    if style==47. {confidence*=1.-.9*smoothstep(.58,.73,in.tsl.y);}
    let h=dot(half_dir,tangent);
    let facing=clamp(dot(n,half_dir),0.0,1.0);
    let power=hf8_strength();
    if power>0. && in.tsl.x>0. {
        let above=240.-400.*in.tsl.x;
        let rear=440.*in.tsl.y-215.;
        let bevel=.07+.017*power;
        let t2=h*h;
        let crown=smoothstep(80.,145.,above);
        // Offset longitudinal peaks to either side of the tilted cuticle.
        let tilt=bevel*(.58+.42*crown);
        let slope=abs(h)-tilt;
        let broad=exp2(-9.4*t2);
        let glint=exp2(-47.*slope*slope);
        let facing2=facing*facing;
        let facing4=facing2*facing2;
        let quality=.86*mix(confidence,.88,swept)*(1.-.48*smoothstep(69.,104.,rear));
        let satin=mix(.48*facing4,(.68*broad+.32*glint)*facing2,quality);
        let contact=hf8_depth(in.tsl,in.uv,source,n);
        let shine=(.194+.086*power)*satin*contact;
        return shine*smoothstep(-.08,.58,dot(n,source));
    }
    let satin=mix(0.46*pow(facing,4.0),exp2(-10.5*h*h)*facing*facing,confidence);
    // Short fur scatters light over a wider angle than a long lock.
    let fur = iris_data.params.x==8.0;
    let nap = mix(0.42*pow(facing,3.),exp2(-6.*h*h)*facing,confidence);
    let m5=iris_data.params.x==7. && iris_data.params.y==5. && !(in.uv.x>.5 && in.uv.y<.146);
    // Broad satin with a narrower highlight that follows the strand.
    let narrow=exp2(-27.*h*h)*facing*facing;
    let silk=.116*satin+.051*confidence*narrow;
    // Stagger the highlight over nested locks, keeping its direction
    // fixed to the surface as the camera moves. Broaden and soften it
    // at grazing angles and on low-confidence areas of the axial map.
    let width=abs(in.tsl.z-.5);
    let band=sin(38.*in.tsl.x+14.*in.tsl.y+23.*width);
    let groups=cos(51.*in.tsl.z-18.*in.tsl.y+11.*in.tsl.x);
    let loft=.87+.08*band+.11*groups;
    let cut=.116*satin+.055*confidence*narrow*loft;

    return select(select(cut,silk,m5),0.177*nap,fur)*smoothstep(0.,.72,dot(n,source));
}

// Reserved UV range for the optional silver mount. The facet highlights
// move with the head and the scene light, independently of the hair dyes.
fn pendant(uv:vec2<f32>) -> bool {
    return all(uv>vec2<f32>(7.01)) && all(uv<vec2<f32>(7.99));
}
fn garnet(in:VertexOut) -> vec3<f32> {
    let p=(in.uv-vec2<f32>(7.5))/.45;
    let angle=atan2(p.y,p.x+.00001);
    let r=length(p);
    let cut=cos(8.*angle+1.64+floor(3.*r)*1.1);
    let mount=smoothstep(.492,.571,r);
    let crown=1.-smoothstep(.24,.54,r);
    let stone=vec3<f32>(.252,.008,.031)*(.71+.38*cut+.16*sin(12.*r-2.*angle)+.23*crown);
    let band=.69+.19*cos(6.*angle)+.08*cos(34.*r);
    let groove=exp2(-pow(abs(r-.59)*24.,2.))+.45*exp2(-pow(abs(r-.87)*45.,2.));
    let silver=vec3<f32>(.24,.29,.37)*band*(1.-.78*groove);
    let bead=1.-smoothstep(.087,.134,length(vec2<f32>(r-.732,.24*sin(3.*angle))));
    let enamel=mix(vec3<f32>(.019,.047,.128),vec3<f32>(.49,.32,.115),smoothstep(.78,.91,cos(3.*angle)));
    let metal=mix(silver,enamel,bead);
    let light=normalize(select(-u.light.xyz,-u.actor_sun.xyz,u.sun.w>0.5)+vec3<f32>(1e-5));
    let eye=normalize(u.eye.xyz-in.world+vec3<f32>(1e-6));
    let normal=normalize(in.normal+vec3<f32>(1e-6));
    let spec=pow(clamp(dot(normal,normalize(light+eye+vec3<f32>(1e-6))),0.,1.),32.);
    let glint=spec*mix(.41,.36,mount)*(.76+.21*cut);
    return mix(stone,metal,mount)+glint*vec3<f32>(1.,.95,.87);
}

fn actor_colour(in: VertexOut, ff: bool) -> vec4<f32> {
    // Keep grazing face samples off unrelated atlas islands, especially at the lip seam.
    let wx=dpdx(in.world);
    let wy=dpdy(in.world);
    let gx=dpdx(in.uv);
    let gy=dpdy(in.uv);
    if pendant(in.uv) {
        if (iris_data.flags.x&256u)==0u {discard;}
        let t=vec4<f32>(garnet(in),1.);
        let alpha=clamp(in.color.a*2.,0.,1.);
        if u.sun.w>0.5 {
            return vec4<f32>(lit_actor(in,t,ff,wx,wy,gx,gy,0.,0.,0.).rgb,alpha);
        }
        let diffuse=actor_ndl(in,ff,normalize(-u.light.xyz),0.24);
        let colour=t.rgb*(u.light.w+(1.-u.light.w)*diffuse)*in.tint;
        return vec4<f32>(shade(in,vec4<f32>(colour,1.)).rgb,alpha);
    }
    let span=max(length(gx),length(gy));
    let scale=select(1.0,min(1.0,0.006/max(0.000001,span)),iris_data.flags.x!=0u);
    let regular=textureSample(tex,samp,in.uv);
    let limited=textureSampleGrad(tex,samp,in.uv,gx*scale,gy*scale);
    var texel=mix(regular,limited,smoothstep(0.014,0.035,span)*select(0.0,1.0,iris_data.flags.x!=0u));
    texel=elvaan_lash(in.uv,texel);
    var strand=select(0.0,hair_tag(texel),iris_data.flags.x!=0u);
    // Coverage-preserving mips change the 14/15 hair tag. Interpolating
    // that alpha as a material ID disabled lighting on whole triangles.
    // Recover the ID from the original level. Do not change the alpha
    // used for clipping, even on a grazing edge of a strand.
    if iris_data.flags.x!=0u && iris_data.params.x>=1. && in.tsl.x>0. {
        let id=hair_tag(textureSampleLevel(tex,samp,in.uv,0.));
        let limit=1.-smoothstep(.012,.036,span);
        strand=mix(strand,id,limit);
    }
    // Hume F 2. The tail below the tie consists only of hair. Its
    // central strip and side strips have different UV scales and
    // coverage mips. Identify the free span in rest space, never from
    // per-triangle texture derivatives. Keep the original cutout.
    var pony=0.;
    if iris_data.flags.x!=0u && in.tsl.x>0.
       && iris_data.params.x==2. && iris_data.params.y==2. {
        pony=smoothstep(74.,91.,440.*in.tsl.y-215.)*
            (1.-smoothstep(113.,142.,240.-400.*in.tsl.x));
        strand=max(strand,pony);
    }
    let lock=in.nscale<0. && in.tsl.x>0. && iris_data.params.x==8.;
    if in.nscale<0. && !lock {discard;}
    if lock {strand=1.;}
    let m5=iris_data.params.x==7. && iris_data.params.y==5. && in.tsl.x>0.;
    let fitted=m5 && in.nscale>=3.99 && in.nscale<132.;
    let index=floor((in.nscale-3.68)*.5);
    let along=clamp(in.nscale-4.-2.*index,0.,1.);
    let across=clamp(in.color.b,0.,1.);
    let along_px=fwidth(in.nscale);
    var ax=dpdx(in.color.b);
    var ay=dpdy(in.color.b);
    let across_px=abs(ax)+abs(ay);
    let family=floor(index/12.);
    let lock_dir=wx*ay-wy*ax;
    let cx=dpdx(in.tsl);
    let cy=dpdy(in.tsl);
    if iris_data.params.x==2. && iris_data.params.y==6. && in.tsl.x>0. {
        let guide=hf6_guide(in.tsl);
        let f=guide.w;
        let w=vec3<f32>(max(0.,1.-f),1.-abs(f-1.),-max(0.,f-1.));
        ax=dot(w,hf6_guide(in.tsl+cx).xyz-guide.xyz);
        ay=dot(w,hf6_guide(in.tsl+cy).xyz-guide.xyz);
    }
    if iris_data.sweep.w > 0. && in.tsl.x > 0. && iris_data.params.x != 8. {
        // A narrow, folded card can have a very large UV slope even
        // in a portrait. Limit the footprint without changing its dye.
        let lod = clamp(log2(max(1.,span*680.)),0.,3.);
        let fibre = textureSampleLevel(fibre_axis,samp,in.uv,lod);
        let amount = smoothstep(.32,.92,fibre.a);
        if amount > .001 {
            texel = vec4<f32>(mix(texel.rgb,projected_hair(in.tsl,fibre.b),amount),texel.a);
        }
    }
    let cut_id=iris_data.params.x*10.+iris_data.params.y;
    // The two mirrored rear fans share a tapered mask. Trace the fringe
    // across the whole span instead of repeating the same six points.
    var custom_hem=false;
    // Break the straight lower rim on the shorter Hume F2 lining. The
    // rest-space cutoff follows the skinned tail and leaves the full
    // length of the outside layers and their alpha cutouts untouched.
    if cut_id==22. && iris_data.flags.x!=0u && in.tsl.x>0. && strand>.5 {
        let high=240.-400.*in.tsl.x;
        let rear=440.*in.tsl.y-215.;
        let lat=456.*(in.tsl.z-.5);
        // Taper only the free edge of the two face-framing locks.
        // Both sides use the same skinned rest position. A lateral run
        // carried along the lock prevents a mirrored row of scallops.
        if rear< -18. && rear> -108. && abs(lat)>36. && high<23. {
            let phase=select(1.1,0.,lat>0.);
            let track=rear;
            let fine=.56*sin(1.54*track+phase+.44*sin(.5*track))
                     +.29*cos(2.84*track+phase)+.15*sin(4.59*track-.4);
            let end=clamp((rear+61.)/38.,0.,1.);
            // Offset the three lock groups and taper each to a few
            // wisps. Anchor their ends near the original slant.
            let a=abs(end-.186-.031*phase)*68.;
            let b=abs(end-.470+.013*phase)*81.+8.4;
            let c=abs(end-.756+.015*phase)*77.+6.2;
            let tip=min(a,min(b,c));
            let notch=3.7*pow(abs(sin(.415*track+.55*phase+.3*sin(.72*track))),3.);
            let trim=tip+notch+2.1*fine+9.*smoothstep(.76,1.,end);
            let hem= -78.+.266*(rear+58.2);
            if high<hem+trim && rear> -62. {discard;}
            // The inner lock has a shorter, more diagonal break.
            let edge=11.-.895*(rear+100.4);
            let reach=smoothstep(-102.,-94.,rear)*(1.-smoothstep(-72.,-62.,rear));
            let nick=6.3*pow(abs(sin(.247*track+.52*phase)),2.0)+1.65*fine;
            if reach>.001 && high<edge+(1.2+nick)*reach-.25 {discard;}
        }
        if rear>76. && rear<114. && high< -48. {
            let rel=lat/clamp(68.-.115*high,41.,79.);
            let lateral=rel*75.+.62*sin(.055*lat+.036*high);
            let roll=sin(.254*lateral+.7*sin(.143*lateral))+.46*cos(.44*lateral);
            let tips=sin(.89*lateral+.9*sin(.21*lateral))+.47*sin(1.47*lateral-.5);
            let pitch=456.*(abs(cx.z)+abs(cy.z));
            let fine=(sin(3.26*lateral)+.54*cos(4.52*lateral))*(1.-smoothstep(.67,2.2,pitch));
            let edge= -80.+11.*abs(rel)+5.6*roll+3.82*tips+1.97*fine;
            if high<mix(-116.,edge,1.-smoothstep(105.,114.,rear)) {discard;}
        }
    }
    if iris_data.flags.x!=0u && cut_id==37. && in.tsl.x>0. &&
       (iris_data.sweep.w>0. || iris_data.params.w>0.) {
        let high=240.-400.*in.tsl.x;
        let rear=440.*in.tsl.y-215.;
        let lat=456.*(in.tsl.z-.5);
        let xy=in.uv*512.;
        if xy.x>301. && xy.y>282. && xy.y<426. && rear>58. &&
           high<68. && high>3. && abs(lat)<93. {
            let a=atan2(lat,rear+18.);
            let x=a*125.+1.7*sin(.09*lat+.015*high);
            let width=456.*(abs(cx.z)+abs(cy.z));
            let resolved=1.-smoothstep(.75,2.4,width);
            let sweep=sin(.203*x+.84*cos(.11*x+1.))+.49*sin(.41*x-.53)+.41*cos(.076*x+.64);
            let comb=sin(.84*x+.83*sin(.31*x+1.))+.51*cos(1.24*x-.3);
            let detail=sin(2.3*x+.7*cos(.22*x))+cos(3.51*x+1.4);
            let profile=24.+3.8*sweep+2.63*comb+1.30*detail*resolved+2.*smoothstep(48.,87.,abs(lat)) - 8.5*pow(max(0.,cos(.413*x+.92*sin(.138*x))),2.2);
            let root=smoothstep(58.,81.,rear)*(1.-smoothstep(76.,92.,abs(lat)));
            let edge=root*(1.-smoothstep(46.,66.,high));
            if edge>.37 {
                if high<profile {discard;}
                custom_hem=true;
                if texel.a<.6 {
                    let t=clamp((75.-high)/99.,0.,1.);
                    let plate=stroke_plate(2.,vec2<f32>(.5+a*.46,t),max(length(cx),length(cy))*645.);
                    let fill=.482+.17*plate+.007*comb;
                    texel=vec4<f32>(projected_hair(in.tsl,fill),.93333);
                    strand=1.;
                }
                let shade=.028*comb+.015*detail*resolved-.07*smoothstep(.0,10.,profile-high+10.);
                texel=vec4<f32>(texel.rgb*exp2(shade),texel.a);
            }
        }
    }

    if cut_id==21. && in.tsl.x>0. && (iris_data.sweep.w>0. || iris_data.params.w>0.) {
        let uv=fract(in.uv)*512.;
        let back=440.*in.tsl.y-215.;
        let up=240.-400.*in.tsl.x;
        let lat=456.*(in.tsl.z-.5);
        // Close only the exposed underlay, then feather all sheets in
        // the same head-space frame so the lining cannot hang below it.
        if back>79. && uv.y<95. && uv.x>249. && uv.x<354. && up<64. && abs(lat)<34. {
            let width=abs(lat);
            let radius=length(vec2<f32>(lat,.57*(back-100.)));
            let comb=lat*(1.-.005*up)+.25*cos(.24*lat+.036*up);
            let tips=sin(.84*comb+.72*sin(.39*comb))+ .66*sin(1.51*comb+.9);
            let pitch=456.*(abs(cx.z)+abs(cy.z));
            let fibres=(sin(3.1*comb)+.52*cos(4.35*comb))*(1.-smoothstep(.67,2.4,pitch));
            let scallop=cos(.361*comb+.10*back)+.49*sin(.47*comb+2.);
            let cut=-26.+.029*radius*radius+1.35*scallop+2.22*tips+1.25*fibres;
            if up<min(3.+tips+1.5*scallop,cut) {discard;}
            // Keep the separate shorter fringe above the lining.
            if (uv.y>28. || up<12.) && back>80. {
                let source=vec2<f32>(315.+.39*up,58.+.745*width)/512.;
                let sample=textureSampleLevel(tex,samp,source,0.);
                custom_hem=true;
                if texel.a<.45 {
                    texel=vec4<f32>(sample.rgb*.946,.933333);
                    strand=1.;
                }
            }
        }
    }

    // On Tarutaru M3 and M7 the compressed folds under the ear are
    // in deep shade in both original palettes. Ease the coloured hair
    // into that warm contact shadow, away from the sideburn and neck.
    if (cut_id==53. || cut_id==57.) && in.tsl.x>0. && strand>.01 {
        let h=240.-400.*in.tsl.x;
        let d=440.*in.tsl.y-215.;
        let z=456.*abs(in.tsl.z-.5);
        let edge=10.-.32*max(d,0.)+2.1*sin(z*.38+.21*d);
        let tucked=(1.-smoothstep(edge-18.,edge+13.,h))*smoothstep(-86.,-48.,d)
            *(1.-smoothstep(35.,87.,d))*smoothstep(22.,57.,z);
        let warm=vec3<f32>(.018,.009,.005)*(1.-.2*smoothstep(-9.,8.,h));
        let blend=sqrt(max(vec3<f32>(0.),texel.rgb))*(1.-tucked*.96)+sqrt(warm)*tucked*.96;
        texel=vec4<f32>(mix(texel.rgb,blend*blend,strand),texel.a);
    }

    // The ponytail's two halves have angled UVs pointing towards the
    // join. Let the center stream continue through the tucked lining.
    if cut_id==21. && in.tsl.x>0. && strand>.05 && iris_data.flags.x!=0u {
        let h=240.-400.*in.tsl.x;
        let d=440.*in.tsl.y-215.;
        let z=456.*(in.tsl.z-.5);
        let back=smoothstep(82.,111.,d+.5*abs(z))*(1.-smoothstep(63.,111.,h))*(1.-smoothstep(17.,33.,abs(z)));
        let v=(111.-h)*.0065;
        // Follow the fan into the narrow end. Pure lateral projection
        // reverses at the fold of the outer panel.
        let cross_tail=atan2(z,max(6.,d-(85.+.40*h)))*25.;
        let comb=mix(z,cross_tail,.66*(1.-smoothstep(15.,63.,h)));
        let u=.50+.0056*comb*(1.02+.14*cos(v*5.))+.004*sin(.094*comb+5.*v);
        let radius=max(length(cx),length(cy))*524.;
        let a=stroke_plate(1.,vec2<f32>(u,v),radius);
        let b=stroke_plate(3.,vec2<f32>(u*.87+.037+.002*sin(4.*v),v),radius*.84);
        let tone=.498+.182*a+.136*b-.025*smoothstep(9.,33.,abs(z));
        let waist=smoothstep(11.,31.,abs(z))*.023+.035*smoothstep(72.,101.,h);
        let dyed=comb_colour(texel.rgb,in.tsl,clamp(tone-waist,.34,.58));
        texel=vec4<f32>(mix(texel.rgb,dyed,max(.81*back,smoothstep(80.,95.,d)*(1.-smoothstep(3.,24.,h))*(1.-smoothstep(21.,33.,abs(z))))*strand),texel.a);
    }

    // Keep the contact shadow beneath the short Mithra bobs on
    // high-key dyes. The exposed underside curves into the nape.
    if (cut_id==71. || cut_id==73.) && in.tsl.x>0. && strand>.05
        && (iris_data.sweep.w>0. || iris_data.params.w>0.) {
        let y=240.-400.*in.tsl.x;
        let d=440.*in.tsl.y-215.;
        let z=456.*abs(in.tsl.z-.5);
        let curl=select(1.-smoothstep(62.,98.,d),smoothstep(52.,102.,d),cut_id==71.);
        let under=smoothstep(15.,43.,d)*curl*(1.-smoothstep(34.,68.,z))
            *(1.-smoothstep(-18.,14.,y));
        let darken=select(1.22,0.82,cut_id==73.)*under;
        texel=vec4<f32>(texel.rgb*exp2(-darken*strand),texel.a);
    }

    // M1 uses the same lock island for the inner lining and the front
    // sideburns. The underside has no strand tag. Shade only its rear
    // occurrence, tapering towards the neck and both temple seams.
    if cut_id==71. && in.tsl.x>0. && (iris_data.sweep.w>0. || iris_data.params.w>0.) {
        let uv=128.*in.uv;
        let island=smoothstep(88.,92.,uv.x)*(1.-smoothstep(99.,104.,uv.x))
            *smoothstep(68.,71.,uv.y)*(1.-smoothstep(83.,90.,uv.y));
        let d=440.*in.tsl.y-215.;
        let z=456.*abs(in.tsl.z-.5);
        let shade=smoothstep(14.,39.,d)*(1.-smoothstep(26.,57.,z));
        texel=vec4<f32>(texel.rgb*exp2(-1.4*island*shade),texel.a);
    }
    if cut_id==72. && iris_data.flags.x!=0u && in.tsl.x>0. && strand>.01 {
        let high=240.-400.*in.tsl.x;
        let back=440.*in.tsl.y-215.;
        let z=(in.tsl.z-.5)*456.;
        let p=in.uv*512.;
        if back>81. && p.x>431. && p.y>152. && p.y<255. && high>89. {
            let u=z+.34*high+.56*sin(z*.17-back*.024);
            let fine=sin(.91*u+1.6)+.57*cos(1.71*u)+.534*sin(2.95*u);
            let short=smoothstep(93.,125.,back);
            if p.y>240.+(2.7+1.3*short)*fine {discard;}
            let ridge=stroke_plate(1.,vec2<f32>(.45+u*.0051,(back-60.)*.012),max(length(cx),length(cy))*534.);
            texel=vec4<f32>(texel.rgb*exp2(short*(.9*ridge+.035*fine)),texel.a);
        }
    }

    // The ponytail islands on Elvaan M 8 all end at the same U.
    // Follow the strand axis of each sheet. Vary only the last part of
    // the lock, with short overlaps instead of matching straight ends.
    if cut_id==38. && in.tsl.x>0. && iris_data.flags.x!=0u {
        let back=440.*in.tsl.y-215.;
        let uv=fract(in.uv)*512.;
        let up=240.-400.*in.tsl.x;
        let lateral=456.*(in.tsl.z-.5);
        if back>120. && up>0. && uv.y>378. && uv.x>378. {
            // Each feather crosses the tips of up to three overlapping
            // panels. A strand coordinate in head space keeps the end of
            // the fan continuous where the texture changes direction.
            let width=abs(lateral);
            let height=up-.615*(back-140.)-.16*width;
            let fine=1.-smoothstep(.85,3.0,length(vec2<f32>(cx.z,cy.z))*456.);
            let theta=atan2(lateral,max(16.,back-88.+.52*(up-29.)));
            let across=.66*(back-139.)+.744*(up-12.);
            let x=90.*theta+.026*height;
            let wave=2.5*sin(.19*x+.52*sin(.21*x))+.94*sin(.305*x+1.2);
            let locks=3.1*sin(.56*x+.75*sin(.18*x))+2.3*sin(.993*x+.48);
            let hairs=(2.32*sin(1.82*x+.47*cos(.64*x))+1.4*sin(2.77*x+2.))*fine;
            // Turn the comb onto the side near the corner of the fan.
            // Guard the overlapping backing whose uncut length closes
            // the tail in the rear view.
            // Protect the seam where the lower panel turns under
            // the tail. At shallow angles this edge covers the band.
            let cover=smoothstep(136.,151.,back)+
                (1.-smoothstep(136.,151.,back))*smoothstep(26.,44.,width);
            let reach=smoothstep(122.,142.,back)*cover;
            let guard=smoothstep(13.,39.,width);
            let side=smoothstep(20.,41.,width);
            let join=side*smoothstep(16.,36.,up)*(1.-smoothstep(42.,59.,up));
            let hem=4.5+10.8*guard-9.0*join;
            if height < (hem+(wave+locks+hairs)*(.70+.3*guard))*reach {discard;}
            let v=uv.y-397.;
            let comb=sin(.34*v+.57*sin(.24*v))+.52*sin(.78*v+1.9);
            let tip=sin(1.7*v+.72*sin(.51*v))+.6*sin(2.97*v);
            let ends=8.5-3.9*join+3.1*sin(.123*v+.52*sin(.59*v))+2.8*comb+2.3*tip*fine;
            let under=smoothstep(121.,144.,back)*(1.-smoothstep(148.,175.,back));
            let feather=under*side*(1.-smoothstep(20.,43.,up));
            let gather=max(.35,ends-2.8*join+feather*(1.8+2.6*sin(1.13*x)));
            let end=512.-gather*smoothstep(129.,148.,back)*cover;
            if uv.x>end {discard;}
            let t=across+.18*width;
            let rim=2.4*sin(.47*t+.75*sin(.21*t))+1.67*sin(.793*t+.6)+fine*1.6*sin(1.57*t);
            if height<24. && width>31. && back>122. && height<(17.3-9.1*join+rim)*smoothstep(122.,142.,back)*smoothstep(31.,46.,width) {discard;}
        }
    }



    if in.nscale>=147.99 && in.nscale<=149.01 && in.tsl.x>0. {
        let bob=cut_id==73.;
        if iris_data.flags.x==0u || !(bob || cut_id==62. || cut_id==66.) {discard;}
        let t=clamp(in.nscale-148.,0.,1.);
        let side=(in.tsl.z-.5)*456.;
        let x=side+sin(.078*side+1.8)*t*.70;
        let width=456.*(abs(cx.z)+abs(cy.z));
        let resolved=1.-smoothstep(.6,2.5,width);
        let wave=sin(x*.42+.64*sin(.26*x))+.46*cos(.89*x+.5);
        let single=sin(1.71*x+.82*sin(.43*x))+.57*cos(2.9*x+.9);
        let profile=select(.39,.57,bob)+.107*wave+.081*single*resolved;
        let edge=1.-smoothstep(select(77.,68.,bob),select(92.,87.,bob),abs(x));
        if t>clamp(profile,.056,.98)*edge {discard;}
        strand=1.;
        let grain=exp2(t*(.13*wave+.09*single*resolved-.18));
        texel=vec4<f32>(texel.rgb*grain,texel.a);
    }
    if in.tsl.x>0. && strand>.01 && (iris_data.sweep.w>0. || iris_data.params.w>0.)
        && (cut_id==22. || cut_id==23. || cut_id==24. || cut_id==26. || cut_id==42. || cut_id==43.
            || cut_id==44. || cut_id==46. || cut_id==47. || cut_id==77.
            || (cut_id>50. && cut_id<69.)) {
        var ground=texel.rgb;
        if iris_data.sweep.w<=0. && (cut_id==24. || cut_id==22. || cut_id==26.) {
            // Keep the local dye but take out the old cross-grain before
            // running the new comb. Never import cheek or transparent texels.
            let up=240.-400.*in.tsl.x;
            let back=440.*in.tsl.y-215.;
            let lateral=456.*(in.tsl.z-.5);
            let base=textureSampleLevel(tex,samp,in.uv,2.65);
            let trust=1.-smoothstep(.006,.029,abs(base.a-.93333));

            let seam=smoothstep(94.,125.,up)*smoothstep(-59.,-29.,lateral)
                *(1.-smoothstep(17.,61.,lateral))*(1.-smoothstep(-22.,34.,back));
            let side=(1.-smoothstep(46.,83.,up))*(1.-smoothstep(-38.,-20.,back))
                *smoothstep(26.,47.,abs(lateral));
            let amount=select(select(side*1.15,seam*.81,cut_id==24.),1.12*smoothstep(-97.,-61.,back),cut_id==26.);
            ground=mix(ground,base.rgb,trust*amount*strand*.78);
        }
        texel=vec4<f32>(lock_surface(ground,in.tsl,cx,cy,strand,cut_id),texel.a);
    }
    // M3's short rear fringe starts in a different atlas island, exactly
    // at the crown seam. Transfer the underlying colour at the root only.
    if cut_id==13. && in.tsl.x>0. && strand>.02 {
        let uv=in.uv*128.;
        if uv.x>101. && uv.y>91.7 && uv.y<101. && 440.*in.tsl.y-215.>53. {
            let h=uv.y-92.;
            let along=clamp(uv.x,103.,126.6);
            let donor=textureSampleLevel(tex,samp,vec2<f32>(along,48.+h)/128.,clamp(log2(max(1.,span*820.)),0.,3.));
            let fade=1.-smoothstep(0.35,6.3,h+0.5*cos(uv.x*2.5));
            texel=vec4<f32>(mix(texel.rgb,donor.rgb,fade*smoothstep(.52,.89,donor.a)),texel.a);
        }
    }
    // Align fine highlights with the measured strand direction on M4.
    // Preserve the base dye and taper away at headgear distance.
    if cut_id==14. && in.tsl.x>0. && strand>.25 {
        let uv=in.uv*128.;
        let front=uv.x>75.6 && uv.x<84.6 && uv.y>94. && uv.y<115.;
        let pitch=max(length(wx),length(wy))*1000.;
        let depth=440.*in.tsl.y-215.;
        let side=456.*(in.tsl.z-.5);
        let up=240.-400.*in.tsl.x;
        let track=side+.11*up;
        let q=select(uv.x*3.65+.095*uv.y,track,front);
        let ripple=sin(4.9*q+.62*sin(1.48*q+.026*up))+.58*sin(2.7*q+.4*cos(.073*up));
        let mixin=select(.034,.109,front)*(1.-smoothstep(.43,1.45,pitch))*smoothstep(.25,.88,strand);
        let narrow=1.-smoothstep(0.68,1.05,abs(uv.y-104.15));
        var colour=texel.rgb;
        if front && narrow>0. && depth< -100. {
            let before=textureSampleLevel(tex,samp,in.uv-vec2<f32>(0.,.0135),1.);
            let after=textureSampleLevel(tex,samp,in.uv+vec2<f32>(0.,.0135),1.);
            let clean=mix(before.rgb,after.rgb,smoothstep(103.1,105.2,uv.y));
            colour=mix(colour,clean,narrow*smoothstep(.64,.9,min(before.a,after.a)));
        }
        texel=vec4<f32>(colour*exp2(mixin*ripple),texel.a);
    }

    if (cut_id==34. || cut_id==35. || cut_id==77.) && in.nscale>=139.99 && in.nscale<=141.01 && strand>.01 {
        let fall=clamp(in.nscale-140.,0.,1.);
        let side=2.*smoothstep(.484,.516,in.tsl.z)-1.;
        let coord=.5+.443*side*(1.-across);
        let fade=smoothstep(.0,.145,fall)*(1.-smoothstep(.28,.8,along_px));
        let pitch=clamp(196.*max(across_px,along_px*.3),0.,10.);
        let fine=stroke_plate(0.,vec2<f32>(coord,fall),pitch);
        let shoulder=sin(across*3.14159);
        let split=stroke_plate(1.,vec2<f32>(coord*.89+.035+.02*sin(5.*fall),fall),pitch);
        let parting=.054*sin(20.*coord+1.7*fall)+.11*sin(8.*coord-1.8*fall);
        let relief=1.04*fine+.67*split+parting+.11*(shoulder-.6)
                   -.31*(1.-smoothstep(.00,.26,fall))-.06*smoothstep(.79,.98,fall);
        texel=vec4<f32>(texel.rgb*exp2(relief*fade*strand),texel.a);
    }
    if cut_id==72. && in.tsl.x>0. && strand>.02 {
        // The swept-back high tips almost face the sun. Introduce an
        // overlap below the ridge and keep the raised ends in the dye.
        let d=440.*in.tsl.y-215.;
        let h=240.-400.*in.tsl.x;
        let z=(in.tsl.z-.5)*456.;
        let reach=smoothstep(52.,93.,d)*smoothstep(70.,112.,h)
            *(1.-smoothstep(47.,63.,abs(z)));
        let u=.5+.0056*z+.012*sin(h*.07+z*.065);
        let fall=(d-38.)*.009;
        let hair=stroke_plate(1.,vec2<f32>(u,fall),max(length(cx),length(cy))*632.);
        let under=1.-smoothstep(96.,134.,h+z*z*.003);
        texel=vec4<f32>(texel.rgb*exp2(reach*strand*(1.48*hair-.73-.31*under)),texel.a);
    }
    // The hair behind the part and the lower layer of shorter bobs
    // have mirrored diffuse islands. Add a small number of overlapping
    // arcs on each side of the physical part, continuous across the UVs.
    if strand>.016 && in.tsl.x>0. && iris_data.flags.x!=0u {
        let c=cut_id;
        let up=240.-400.*in.tsl.x;
        let back=440.*in.tsl.y-215.;
        let side=456.*(in.tsl.z-.5);
        let width=abs(side);
        let dd=max(length(cx),length(cy));
        var gain=0.;
        if c==11. || c==31. || c==46. || c==23. {
            // The part fans sideways under the forehead locks. Follow an
            // arch over the temple instead of a vertical overlay at the seam.
            let upper=smoothstep(72.,104.,up);
            let layer=(1.-smoothstep(-73.,-28.,back))*upper;
            let weight=layer*(1.-smoothstep(27.,70.,width));
            let q0=clamp((154.-up)*.011,0.,1.);
            let bias=1.23*sin(6.1*q0+.6)+.97*cos(4.*q0);
            let radius=sqrt(13.+(side+bias)*(side+bias))-3.6;
            let shoulder=radius*(1.31-.023*radius);
            let sweep=.5+.0055*(up-130.-shoulder)+.009*sin(.099*side+q0*3.1);
            let tip=.06+radius*.0137;
            let f=stroke_plate(3.,vec2<f32>(sweep,tip),dd*568.);
            let wisps=stroke_plate(1.,vec2<f32>(.96*sweep+.0055*cos(.11*side-3.3*q0),tip),dd*648.);
            let gap=exp2(-pow(abs(side+bias)/4.2,2.));
            let grey=.483+.218*f+.078*wisps-.053*gap-.022*(1.-smoothstep(87.,111.,up));
            let under=(c==11. && in.uv.x<.312) || (c==31. && in.uv.y>.255 && in.uv.x<.25);
            if (iris_data.params.w>0. || iris_data.sweep.w>0.) && !under {
                let strength=select(.55,.82,c==11. || c==31.);
                let dye=comb_colour(texel.rgb,in.tsl,clamp(grey,.355,.61));
                texel=vec4<f32>(mix(texel.rgb,dye,strength*weight*strand),texel.a);
            }
        }
        if c==72. || c==32. || c==37. || c==73. || c==21. || c==47. {
            let bob=c==73.;
            let pony=c==21.;
            let loft=select(select(146.,194.,c==47.),149.,pony);
            let fall=clamp((loft-up)/select(243.,155.,bob),0.,1.);
            let ang=atan2(side,back+28.);
            // Follow one comb line for both scales. Let the ends separate
            // slightly without carrying that motion through the roots.
            let loose=smoothstep(.52,.93,fall);
            var x=.5+side*.00246+.131*ang+(.006+.003*loose)*sin(4.3*fall+ang*4.)+.007*cos(6.3*fall+ang*2.);
            if pony {
                let fan=atan2(side,max(6.,back-(85.+.40*up)));
                let weight=smoothstep(81.,102.,back)*(1.-smoothstep(12.,63.,up))*(1.-smoothstep(21.,34.,width));
                x=mix(x,.50+.112*fan+.002*sin(fan*6.+3.*fall),.68*weight);
            }
            let low=select(-91.,-127.,c==47.);
            let mask=smoothstep(11.,select(84.,68.,c==72.),back)*smoothstep(low-35.,low,up)
                *(1.-smoothstep(114.,164.,up));
            let scale=dd*561.;
            let ridge=stroke_plate(3.,vec2<f32>(x,fall),scale);
            let crest=stroke_plate(2.,vec2<f32>(x+(.002+.002*loose)*sin(5.*fall+ang*7.),fall),scale*1.11);
            let valley=cos(48.*x+.57*sin(3.7*fall-4.*ang));
            let shelf=select(-48.,51.,c==37.);
            let overlap=select(0.,exp2(-pow(abs(up-shelf+11.*sin(7.*ang))/19.,2.)),c==32. || c==37.);
            let dyed=select(1.,.59,c==47.);
            let tuck=select(0.,.18*(1.-smoothstep(-6.,32.,up)),bob);
            let pigment=mask*dyed;
            if (c==72. || c==32. || c==37.) && (iris_data.params.w>0. || iris_data.sweep.w>0.) {
                let centre=1.-smoothstep(20.,77.,width);
                let tone=.49+.227*ridge+.117*crest+.012*valley-.031*overlap
                    -.012*smoothstep(48.,131.,up);
                let col=comb_colour(texel.rgb,in.tsl,clamp(tone,.34,.63));
                let side=mix(.18,.70,centre);
                texel=vec4<f32>(mix(texel.rgb,col,side*pigment*strand),texel.a);
            } else {
                gain+=pigment*(.79*ridge+.37*crest+.031*valley-.15*overlap-tuck);
            }
        }
        if c==38. || c==33. {
            let tail=smoothstep(104.,137.,back);
            let arc=atan2(side,max(back-89.,13.));
            let along=select((110.-up)/172.,(124.-up+.32*(back-132.))/156.,c==38.);
            let sweep=select(0.,1.,c==38.)*smoothstep(116.,166.,back);
            let q=.51+arc*.264+.011*cos(4.8*along+2.*arc)+.019*sweep*arc*along;
            let grain=stroke_plate(3.,vec2<f32>(q,along),dd*854.);
            let fine=stroke_plate(1.,vec2<f32>(q+.0035*sin(5.*along-1.2),along),dd*848.);
            let tie=1.-smoothstep(107.,153.,back);
            gain+=tail*(.72*grain+.45*fine-.24*tie);
            if (c==33. || c==38.) && (iris_data.params.w>0. || iris_data.sweep.w>0.) {
                let shade=.489+.169*grain+.084*fine-.044*tie;
                let col=comb_colour(texel.rgb,in.tsl,clamp(shade,.36,.62));
                texel=vec4<f32>(mix(texel.rgb,col,select(.46,.63,c==38.)*tail*strand),texel.a);
            }
        }
        texel=vec4<f32>(texel.rgb*exp2(gain*strand),texel.a);
    }
    if iris_data.params.x==8.0 && in.tsl.x>0.0 && strand>0.01 {
        texel=vec4<f32>(galka_coat(texel.rgb,in.tsl,cx,cy,strand),texel.a);
    }
    if lock {
        let x=clamp(in.color.b,0.,1.);
        let seed=floor((-in.nscale-.6)*.5);
        let t=clamp(-in.nscale-1.-2.*seed,0.,1.);
        let grain=x+0.04*sin(6.2*t+seed)*t;
        let ph=seed*4.734;
        let fine=cos(grain*39.+ph)+.63*sin(grain*71.-ph);
        let split=sin(grain*17.+ph)+.41*fine;
        if t>.88+.085*split || abs(x-.5)>.48+.031*split {discard;}
        let soft=sin(3.14159*x);
        let root=smoothstep(.03,.72,t);
        let glint=(.105*fine+.076*split+.28*soft-.204+.098*sin(ph))
            *(1.-.72*smoothstep(.036,.098,across_px));
        let value=exp2(glint*root-.11*(1.-root));
        texel=vec4<f32>(texel.rgb*value,14./15.);
    }
    if fitted {
        // Authored strand widths and lengths live on the skinned surface.
        // Attenuate the two narrower frequency bands before they alias.
        let k=index*5.136;
        let fade=smoothstep(.02,.25,along)*(1.-smoothstep(.72,1.,along));
        let q=across+.046*sin(k+4.7*along)+.016*cos(7.1*along+2.6*k);
        let broad=cos(17.*q+k)+.48*cos(36.*q-2.*k);
        let fine=cos(75.*q+k)+.72*sin(112.*q+.74*k);
        let fibres=.083*broad*(1.-smoothstep(.04,.21,across_px))
                  +.072*fine*(1.-smoothstep(.016,.06,across_px));
        let crown=sin(3.14159265*across);
        let near=1.-smoothstep(.12,.7,along_px);
        let fine_scale=select(1.,.49,family==4.);
        let local=select(1.,.39,family==3.);
        let valley=.27*(crown-.68)+.088*sin(k)+fibres;
        var light_dir=u.actor_sun.xyz;
        let a=in.area & 0xffffu;
        if a!=0u && areas[a].sun.w>.5 {light_dir=areas[a].actor_sun.xyz;}
        let v=normalize(u.eye.xyz-in.world+vec3<f32>(1e-6));
        let l=normalize(select(u.light.xyz,light_dir,u.sun.w>.5)+vec3<f32>(1e-6));
        let half_key=normalize(v-l+vec3<f32>(1e-6));
        let tangent=lock_dir*inverseSqrt(max(1e-21,dot(lock_dir,lock_dir)));
        let h=dot(tangent,half_key);
        let n=clamp(dot(in.normal,half_key),0.,1.);
        let sheen=(.21*exp2(-21.*h*h)+.094*exp2(-6.*h*h))*n*n;
        let edge=mix(.14,1.,near*fade);
        // Shared across posed and skinned draws. Deepest where a strand emerges.
        let root=1.-smoothstep(.03,.36,along);
        let underside=smoothstep(.55,.96,along);
        let occlusion=select(.025,.011,family==3.)+.076*root+.046*underside;
        let gain=local*fine_scale*edge*(valley+sheen)-occlusion;
        texel=vec4<f32>(texel.rgb*exp2(gain),texel.a);
    }
    // Use only the interpolated surface normal. UV derivatives jump at
    // triangle seams and are unsuitable for a specular direction here.
    if strand>0.01 {
        let v=normalize(u.eye.xyz-in.world);
        let n=normalize(in.normal+vec3<f32>(1e-6));
        let rim=1.0-abs(dot(n,v));
        texel=vec4<f32>(texel.rgb*(1.0+0.028*strand*rim*rim),texel.a);
    }
    if (texel.a < 0.3) {
        discard;
    }
    if iris_data.flags.x!=0u && iris_data.params.x>=1. && iris_data.params.x<8.
        && iris_data.params.y>=1. && iris_data.params.y<=8. && !fitted && in.tsl.x>0. {
        let footprint=1024.*sqrt(abs(gx.x*gy.y-gx.y*gy.x));
        if footprint<5. {
            let keep_tips=(cut_id==22. && (440.*in.tsl.y-215.< -16. || 240.-400.*in.tsl.x< -37.))
                || (cut_id==24. && 240.-400.*in.tsl.x>88.);
            let cut=select(tip_cut(in.uv,in.tsl.z,footprint),0.,keep_tips);
            if !custom_hem && cut>.51 {discard;}
            // Let short inner fibres sit just behind the uncut outer fringe.
            texel=vec4<f32>(texel.rgb*(1.-cut*.41),texel.a);
        }
    }
    // At this point the native alpha test has already run. Use the
    // recovered material only for light, leaving skin and embroidery alone.
    // An entire triangle can change mip while its neighbour stays on
    // the source level. Never use coverage as a second material test.
    if iris_data.flags.x!=0u && groom_batch(in) && in.tsl.x>0. && iris_data.params.x>=1. {
        texel=vec4<f32>(texel.rgb,1.-strand/15.);
    }
    if (u.modes.w > 0.5) {
        return debug_piece(in, ff);
    }
    var root_repair=0.;
    // An isolated sliver of the scalp mask cuts through the swept
    // temple between the fringe and ear. Match the neighbouring dyed
    // hair on the same island. The face below this patch is excluded.
    if hf8_strength()>0. && groom_batch(in) && in.tsl.x>0. {
        let x=240.-400.*in.tsl.x;
        let y=440.*in.tsl.y-215.;
        let z=456.*(.5-in.tsl.z);
        let inside=smoothstep(84.,92.,x)*(1.-smoothstep(106.,115.,x))
                  *smoothstep(-83.,-74.,y)*(1.-smoothstep(-48.,-37.,y))*smoothstep(39.,48.,z);
        if inside>.001 {
            let sample_dye=textureSampleLevel(tex,samp,vec2<f32>(97.,64.)/128.,3.6).rgb;
            let cover=inside*max(1.-strand,.92);
            root_repair=inside;
            let pigment=select(sample_dye,projected_hair(in.tsl,.498),iris_data.sweep.w>0.);
            strand=max(strand,inside);
            texel=vec4<f32>(mix(texel.rgb,pigment,cover),1.-strand/15.);
        }
    }
    var groomed=in;
    groomed.normal=lock_normal(in,wx,wy,cx,cy,strand,span);
    if hf8_strength()>0. && groom_batch(in) && in.tsl.x>0. && strand<.12 {
        let ear=hf8_ear( in.tsl )*vec3<f32>(1.,1.,0.11);
        if ear.z>.001 {
            // Use the same geometric relief to perturb the normal in the
            // current pose. Do not rotate a painted highlight with the head.
            let dx=hf8_ear(in.tsl+cx*.55).x-ear.x;
            let dy=hf8_ear(in.tsl+cy*.55).x-ear.x;
            let n=normalize(in.normal+vec3<f32>(1e-7));
            let slope=(wx*dx/max(1e-12,dot(wx,wx))+wy*dy/max(1e-12,dot(wy,wy)))*.00182;
            let bend=slope-n*dot(n,slope);
            groomed.normal=normalize(n-ear.z*bend*inverseSqrt(1.+7.*dot(bend,bend)));
            texel=vec4<f32>(texel.rgb*exp2(ear.z*ear.y),texel.a);
        }
    }
    if hf8_strength()>0. && groom_batch(in) && in.tsl.x>0. && strand>.008 {
        let sweep=hf8_comb(in.tsl);
        if sweep.y>.001 {
            ax=hf8_comb(in.tsl+cx).x-sweep.x;
            ay=hf8_comb(in.tsl+cy).x-sweep.x;
            let pitch=max(abs(ax),abs(ay))*1.94;
            let u=.5+(sweep.x-82.)*.00435;
            let v=.12+(440.*in.tsl.y-129.)*.0046;
            let thread=stroke_plate(1.,vec2<f32>(u,v),pitch);
            let fine=stroke_plate(3.,vec2<f32>(.526+1.21*(u-.5)+.0016*sin(7.*v+15.*u),v),pitch*1.22);
            // Suppress the old cross-grain while preserving the local dye
            // and the alpha cutout. Do not smear colour across the hairline.
            let blur=textureSampleLevel(tex,samp,in.uv,3.1);
            let smooth_rgb=clamp(blur.rgb,texel.rgb*.57,texel.rgb*1.58);
            let within=root_repair;
            let local=mix(texel.rgb,smooth_rgb,.94*smoothstep(.56,.94,blur.a)*(1.-within));
            // Fine, slightly irregular spacing. Filter the finest fibres
            // first at grazing angles and at character-select distance.
            let q=sweep.x+.16*sin(.68*sweep.x+4.1*v)+.077*sin(1.71*sweep.x-3.7*v);
            let silk=cos(q*4.63+1.55*sin(q*1.21+1.4*v))+.61*cos(3.51*q+.6*sin(.56*q+v*4.));
            let bundle=cos(1.87*q+.65*cos(q*.52+v*6.));
            let fibres=.201*silk*(1.-smoothstep(.72,1.70,pitch))
                +.097*bundle*(1.-smoothstep(1.4,3.1,pitch));
            let groups=.046*cos(.57*q+.38*cos(q*.29+v*5.));
            // Match the return of each loose strand to its own upper
            // layer rather than borrowing the shadow beneath it.
            let lip=sweep.w*(1.-smoothstep(-1.1,.45,sweep.z));
            let brushed=local*exp2(1.14*thread+.93*fine+fibres+groups+.19*lip);
            texel=vec4<f32>(mix(texel.rgb,brushed,sweep.y*strand),texel.a);
        }
        let form=hf8_form(in,wx,wy,cx,cy,hf8_strength());
        groomed.normal=mix(in.normal,form.xyz,strand);
        texel=vec4<f32>(texel.rgb*pow(1.-form.w*strand,2.2),texel.a);
    }
    // Vertex alpha carries the model colour alpha (0x80 = 1.0).
    let alpha = clamp(in.color.a * 2.0, 0.0, 1.0);
    if (u.sun.w > 0.5) {
        return vec4<f32>(lit_actor(groomed, texel, ff,wx,wy,gx,gy,ax,ay,strand).rgb, alpha);
    }
    let s = soft_skin(in, texel);
    let key = normalize(-u.light.xyz);
    let diffuse = hf8_light(groomed,key,tied_diffuse(groomed,texel,wrap_ndl(actor_ndl(groomed, ff, key, fill_of(in, texel)), s),key),strand);
    var lit = texel.rgb * (u.light.w + (1.0 - u.light.w) * diffuse) * in.tint * warm(diffuse, s);
    if hf8_strength()>0. && groom_batch(in) && in.tsl.x>0. && strand>.016 {
        let facing=clamp(dot(normalize(groomed.normal+vec3<f32>(1e-6)),key),0.,1.);
        lit*=mix(1.,hf8_fringe(in.tsl,in.uv,facing),strand);
    }
    if iris_data.flags.x!=0u && groom_batch(in) && in.tsl.x>0. && iris_data.params.x<8. && strand>.016 && texel.a>.90 {
        // Hair has a quiet broad return even with a dark dye. A closed
        // shoulder prevents the sheen from bleaching the ends on ivory.
        let spec=fibre_spec(groomed,key,wx,wy,gx,gy,ax,ay);
        let luma=dot(lit,vec3<f32>(.299,.587,.114));
        let safe=(1.-smoothstep(.12,.82,luma))*(1.-smoothstep(.006,.023,span));
        let energy=.60*spec*strand*(.76+.21*diffuse)*safe;
        let fine=lit*clamp(1.9*inverseSqrt(max(.003,luma)),1.1,11.);
        lit+=energy*min(fine,vec3<f32>(.61))*(1.-lit);
    }
    // Portrait rigs use a local key instead of a zone sun. Keep a
    // shallow, moving highlight on the Galka mane in that path too.
    if iris_data.params.x==8.0 && in.tsl.x>0.0 && strand>0.01 {
        let view=normalize(u.eye.xyz-in.world+vec3<f32>(1e-6));
        let half_key=normalize(view-normalize(u.light.xyz)+vec3<f32>(1e-6));
        let n=normalize(in.normal+vec3<f32>(1e-6));
        let f=clamp(abs(dot(n,half_key)),0.,1.);
        let wrap=0.105*strand*pow(f,4.)*diffuse;
        lit+=wrap*(vec3<f32>(1.)-lit)*min(lit*3.2,vec3<f32>(1.));
    }
    lit*=layer_light(groomed,key,strand,span);
    lit*=lock_contrast(groomed,strand,to_gamma(texel.rgb),clamp(dot(groomed.normal,key),0.,1.),span);
    let glint=cornea(in,normalize(-u.light.xyz),vec3<f32>(u.light.w+0.45*diffuse),wx,wy,gx,gy);
    return vec4<f32>(shade(in,vec4<f32>(max(lit*(1.0+glint.a*1.5)+glint.rgb*abs(glint.rgb),vec3<f32>(0.0)),1.0)).rgb,alpha);
}

// A faded actor's offscreen pass (FUN_1002b6e0 with FUN_1001d240 on): drawn opaque, alpha test only (ALPHAREF 0x45,
// TFACTOR alpha fixed 0x80), into a target cleared to 0; render_faded then blends it as one quad.
@fragment
fn fs_actor_solid(in: VertexOut, @builtin(front_facing) ff: bool) -> @location(0) vec4<f32> {
    let c = actor_colour(in, ff);
    return vec4<f32>(c.rgb, 1.0);
}

struct FadedOut {
    @builtin(position) clip: vec4<f32>,
};

@vertex
fn vs_faded(@builtin(vertex_index) i: u32) -> FadedOut {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var out: FadedOut;
    out.clip = vec4<f32>(p, 0.0, 1.0);
    return out;
}

// Zeroes the offscreen target where a faded actor is about to be drawn (under its scissor rect).
@fragment
fn fs_faded_clear(in: FadedOut) -> @location(0) vec4<f32> {
    return vec4<f32>(0.0);
}

// FUN_1001d3b0: the offscreen target over the viewport, point sampled, colour MODULATE2X(TEX, 0x80 grey) = the
// texel, alpha MODULATE2X(fade alpha, TEX alpha); SRCALPHA / INVSRCALPHA, z off. refr.a.z = the fade alpha (1 = 0x80).
@fragment
fn fs_faded(in: FadedOut) -> @location(0) vec4<f32> {
    let c = textureLoad(tex, vec2<i32>(in.clip.xy), 0);
    return vec4<f32>(c.rgb, clamp(c.a * refr.a.z, 0.0, 1.0));
}

// Placements named '_': D3DRS_ALPHAFUNC GREATER, ALPHAREF 0x60 on alpha = tex.a x vertex.a x 4 (MODULATE4X; ours with
// the texture alpha already doubled).
@fragment
fn fs_alpha_test(in: VertexOut) -> @location(0) vec4<f32> {
    if (seam_cut_at(in.world, in.snow)) {
        discard;
    }
    let sample_rgba = textureSample(tex, samp, in.uv);
    let color = sample_rgba * in.color * 2.0;
    let alpha = ron_leaf_alpha(in, color.a, sample_rgba);
    // Timeless XI (Trees): with Soft Leaf Edges the solid part stops a little inside the edge (the fringe pass,
    // fs_alpha_fringe, blends the rest); a fading tree drops pixels in a dither.
    if (tree_on(4u)) {
        if (edge_cover(alpha) < 0.75) {
            discard;
        }
    } else if (alpha <= 96.0 / 255.0) {
        discard;
    }
    if (fol_fade(in) > 0.0 && fol_fade(in) >= bayer4(in.clip.xy)) {
        discard;
    }
    if (u.sun.w > 0.5) {
        return lit_zone(in, textureSample(tex, samp, in.uv));
    }
    return shade(in, color);
}

// Timeless XI (Soft Leaf Edges): how much of a pixel a cut-out texel covers, from its alpha against retail's cut
// (0x60) over the alpha's change across the pixel: 0.5 at the cut, sharp up close, soft far off.
fn edge_cover(a: f32) -> f32 {
    let w = max(fwidth(a) * 1.4, 0.004);
    return clamp((a - 96.0 / 255.0) / w + 0.5, 0.0, 1.0);
}

// Timeless XI (Soft Leaf Edges): the cut-out scenery again, blended, only its edge (what fs_alpha_test left): no
// depth written, drawn after the solid scenery so the leaves' edges fade into what is behind them.
@fragment
fn fs_alpha_fringe(in: VertexOut) -> @location(0) vec4<f32> {
    let t = textureSample(tex, samp, in.uv);
    let color = t * in.color * 2.0;
    let c = edge_cover(ron_leaf_alpha(in, color.a, t));
    if (c >= 0.75 || c <= 0.01 || seam_cut_at(in.world, in.snow)) {
        discard;
    }
    var a = c / 0.75;
    a = a * (1.0 - fol_fade(in));
    if (u.sun.w > 0.5) {
        return vec4<f32>(lit_zone(in, t).rgb, a);
    }
    return vec4<f32>(shade(in, color).rgb, a);
}

// MMB models with bit 31: blended by that alpha (SRCALPHA / INVSRCALPHA), alpha-tested only on '_' placements.
fn blended(in: VertexOut) -> vec4<f32> {
    let t = textureSample(tex, samp, in.uv);
    let a = clamp(t.a * in.color.a * 2.0, 0.0, 1.0);
    if (u.sun.w > 0.5) {
        return vec4<f32>(lit_zone(in, t).rgb, a);
    }
    return vec4<f32>(shade(in, t * in.color * 2.0).rgb, a);
}

@fragment
fn fs_blend(in: VertexOut) -> @location(0) vec4<f32> {
    if (seam_cut_at(in.world, in.snow)) {
        discard;
    }
    return blended(in);
}

@fragment
fn fs_blend_test(in: VertexOut) -> @location(0) vec4<f32> {
    if (seam_cut_at(in.world, in.snow)) {
        discard;
    }
    let c = blended(in);
    if (c.a <= 96.0 / 255.0) {
        discard;
    }
    return c;
}

// ---- D3D8 fixed-function zone lighting (dat/weather.rs; FUN_10174610, FUN_10008d60 defaults) ----
// Retail: COLORVERTEX on, DIFFUSE/AMBIENT material source = vertex colour, stage 0 COLOROP MODULATE2X,
// ALPHAOP MODULATE4X, table fog LINEAR on view depth. Maths in gamma space as on D3D8.

fn to_gamma(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
}

fn d3d_out(in: VertexOut, rgb: vec3<f32>) -> vec4<f32> {
    return d3d_out_fog(in, rgb, u.fog_color.rgb);
}

fn d3d_out_fog(in: VertexOut, rgb: vec3<f32>, fog_color: vec3<f32>) -> vec4<f32> {
    let f = clamp((u.fog.y - in.depth) / (u.fog.y - u.fog.x), 0.0, 1.0);
    let c = mix(fog_color, rgb, f);
    return vec4<f32>(select(pow(c, vec3<f32>(2.2)), c, u.fog.z > 0.5), 1.0);
}

// lit = clamp(vc * (ambient bytes / 255 + sun * max(N.-L, 0))); out = tex * lit * 2. The light, ambient and fog are the zone's,
// or the area's (FUN_10183da0: FUN_10188ca0 lights, FUN_10188e00 ambient, FUN_10189120 fog).
fn lit_zone(in: VertexOut, t: vec4<f32>) -> vec4<f32> {
    var sun = u.sun.xyz;
    var sun_color = u.sun_color.rgb;
    var ambient = u.ambient.rgb;
    var fog_color = u.fog_color.rgb;
    var fog = u.fog.xy;
    let slot = in.area & 0x7fffu;
    if (slot != 0u && areas[slot].sun.w > 0.5) {
        let a = areas[slot];
        sun = a.sun.xyz;
        sun_color = a.sun_color.rgb;
        ambient = a.ambient.rgb;
        fog_color = a.fog_color.rgb;
        fog = select(a.fog.xy, u.fog.xy, (in.area & 0x8000u) != 0u);
    }
    let lw = lb_w(in.world);
    if (lw > 0.0) {
        sun = normalize(mix(sun, u.lb_sun.xyz, lw));
        sun_color = mix(sun_color, u.lb_sun_color.rgb, lw);
        ambient = mix(ambient, u.lb_ambient.rgb, lw);
        fog_color = mix(fog_color, u.lb_fog_color.rgb, lw);
        fog = mix(fog, u.lb_fog.xy, lw);
    }
    let n = normalize(in.normal);
    // Config 0017 (FUN_10174610): on, the one eased light and vertex fog over the eye range; off, the sun and the
    // moon as two lights (the zone's, or the area's) and table fog over the view depth.
    var direct = boost(sun_color) * max(dot(n, -sun), 0.0);
    var d = in.range;
    if (u.modes.x < 0.5) {
        var two = u.two;
        if (slot != 0u && areas[slot].sun.w > 0.5) {
            two = areas[slot].two;
        }
        if (lw > 0.0) {
            for (var k = 0; k < 4; k++) {
                two[k] = mix(two[k], u.lb_two[k], lw);
            }
        }
        direct = boost(two[1].rgb) * max(dot(n, -two[0].xyz), 0.0) + boost(two[3].rgb) * max(dot(n, -two[2].xyz), 0.0);
        d = in.depth;
    }
    // Timeless XI (Dappled Sunlight): ground under the trees takes the sun through their leaves
    if (n.y < -0.6 && slot == 0u) {
        direct = direct * dapple(in.world, sun);
    }
    // Timeless XI (Ronfaure looks): clouds' shadows passing over everything outdoors: the sun mostly gone, the sky's
    // light a little dimmer
    var cloud = 0.0;
    if (slot == 0u) {
        cloud = cloud_cover(in.world, sun);
        direct = direct * (1.0 - 0.65 * cloud);
    }
    // Every N.L takes the normal's length (NORMALIZENORMALS off).
    // Ours (seamless BorderLights / own light) with Timeless XI's leaves and meadow.
    let bw = border_w(in.world);
    let own_pts = in.color.rgb * in.nscale * point_lights(in.lights, in.world, n) + in.point;
    let pts = mix(own_pts, in.color.rgb * in.nscale * border_points(in.world, n), bw)
        + (1.0 - bw) * in.color.rgb * in.nscale * own_point(in.world, n);
    var lit = clamp(in.color.rgb * (ambient_rs(ambient) / 255.0 + in.nscale * direct) + pts, vec3<f32>(0.0), vec3<f32>(1.0));
    // Timeless XI (Light Through Leaves): leaves deep in a canopy sit in its shade; with the sun behind them the
    // leaves glow, a warm green, as the light comes through.
    var glow = vec3<f32>(0.0);
    if (fol_kind(in) != 0u && tree_on(2u)) {
        let leaf = leafy(t);
        let inner = select(fol_canopy(in), 1.0, fol_kind(in) == 2u);
        lit = lit * mix(1.0, mix(0.62, 1.0, inner), leaf);
        let toward = pow(clamp(dot(normalize(in.world - u.eye.xyz), -sun), 0.0, 1.0), 3.0);
        glow = to_gamma(t.rgb) * boost(sun_color) * vec3<f32>(1.15, 1.25, 0.7) * toward * leaf * (0.35 + 0.65 * inner) * 0.9;
    }
    lit = lit * (1.0 - 0.2 * cloud);
    var surface_rgb = to_gamma(t.rgb) * lit * 2.0 + glow * (1.0 - 0.65 * cloud);
    if (tree_on(256u) && n.y < -0.5 && fol_kind(in) == 0u) {
        // Compress highlights before clipping so bright sand retains its texture and hue.
        let peak = max(surface_rgb.r, max(surface_rgb.g, surface_rgb.b));
        let over = max(peak - 0.65, 0.0);
        let weight = smoothstep(0.5, 0.85, -n.y) * smoothstep(0.22, 0.65, max(sun_color.r, sun_color.g));
        surface_rgb *= 1.0 - weight * over * over / ((0.35 + over) * max(peak, 0.65));
    }
    var rgb = clamp(surface_rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    // Timeless XI (Ronfaure looks): the grassy ground a meadow to the horizon
    if (slot == 0u && n.y < -0.6 && fol_kind(in) == 0u) {
        rgb = meadow(rgb, t, in.world);
    }
    if (tree_on(64u) && n.y < -0.6 && fol_kind(in) == 0u && in.range < 26.0) {
        rgb = ron_floor(rgb, in.world, to_gamma(t.rgb), in.range, -n.y);
    } else if (tree_on(64u) && slot == 0u && fol_kind(in) == 1u && in.range < 63.0) {
        rgb = mix(rgb, ron_tree(rgb, in, t), 1.0 - smoothstep(38.0, 63.0, in.range));
    }
    rgb = snow_cover(rgb, lit, n, in.world);
    rgb = wet_ground(rgb, n, in.world, in.lights);
    rgb = caustics(rgb, n, in.world, dapple(in.world, sun));
    let f = clamp((fog.y - d) / (fog.y - fog.x), 0.0, 1.0);
    rgb = max(rgb, vec3<f32>(1.0, 0.89, 0.62) * in.flash.x);
    let c = mix(fog_color + fog_glow(in.lights, in.world), rgb, f);
    return vec4<f32>(select(pow(c, vec3<f32>(2.2)), c, u.fog.z > 0.5), 1.0);
}

// Ours (client/storm.rs): snow built up on what faces the sky (y is down: the up normal is -y), more as it builds,
// patchy at the edges; lit as the surface is (white under the same light).
fn snow_cover(rgb: vec3<f32>, lit: vec3<f32>, n: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let k = u.weather.x;
    if (k <= 0.0) {
        return rgb;
    }
    let up = clamp(-n.y, 0.0, 1.0);
    let speck = fract(sin(dot(floor(world.xz * 1.7), vec2<f32>(12.9898, 78.233))) * 43758.547);
    // As it builds, steeper ground takes it too (rock faces stay bare), and it covers more fully.
    let lo = mix(0.9, 0.3, k);
    let cover = smoothstep(lo, lo + 0.16, up + (speck - 0.5) * 0.12) * smoothstep(0.0, 0.5, k);
    let white = clamp(lit * vec3<f32>(0.95, 0.97, 1.0) * 1.12, vec3<f32>(0.0), vec3<f32>(1.0));
    return mix(rgb, white, cover);
}

// Timeless XI (client/storm.rs): wet ground after rain. What faces the sky goes dark and glossy; puddles gather in
// patches (the same spots each time, by where they lie) as it gets wetter, flat water mirroring the sky and the lamps,
// ringed by the rain while it falls. The lamps (the scenery's point lights, the mods' lights) streak across wet
// ground and shine sharp in the puddles.
fn wet_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let a = grain(i);
    let b = grain(i + vec2<f32>(1.0, 0.0));
    let c = grain(i + vec2<f32>(0.0, 1.0));
    let d = grain(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

// The sky as fs_sky draws it, along a ray (y down).
fn sky_along(ray: vec3<f32>) -> vec3<f32> {
    let e = asin(clamp(-ray.y, -1.0, 1.0)) / 1.5707963;
    var c = u.clear.rgb;
    if (u.sky_info.x > 0.5) {
        c = u.sky_colors[0].rgb;
        for (var k = 0u; k < 7u; k = k + 1u) {
            let a = sky_stop(k);
            let b = sky_stop(k + 1u);
            if (e >= a && b > a) {
                c = mix(u.sky_colors[k].rgb, u.sky_colors[k + 1u].rgb, clamp((e - a) / (b - a), 0.0, 1.0));
            }
        }
    }
    return c;
}

// Raindrops' rings on a puddle: the slope they give the water (x, z) at a point, at a time.
fn ripples(p: vec2<f32>, t: f32) -> vec2<f32> {
    var g = vec2<f32>(0.0);
    for (var k = 0; k < 3; k = k + 1) {
        let o = f32(k);
        let q = p * 1.7 + vec2<f32>(o * 0.37, o * 0.71);
        let cell = floor(q);
        let h = grain(cell + vec2<f32>(o * 13.0, 5.0));
        let centre = cell + 0.2 + 0.6 * vec2<f32>(h, grain(cell + vec2<f32>(3.1, o)));
        let age = fract(t * 0.8 + h + o * 0.33);
        let off = q - centre;
        let d = length(off);
        let r = age * 0.55;
        let wave = sin((d - r) * 40.0) * exp(-abs(d - r) * 16.0) * (1.0 - age);
        g = g + off / max(d, 0.001) * wave;
    }
    return g;
}

fn wet_ground(rgb: vec3<f32>, n: vec3<f32>, world: vec3<f32>, lights: vec4<u32>) -> vec3<f32> {
    let k = u.wet.x;
    if (k <= 0.0) {
        return rgb;
    }
    let up = clamp(-n.y, 0.0, 1.0);
    let face = smoothstep(0.6, 0.92, up);
    // Darker, as wet stone and earth are; walls a little.
    var c = rgb * mix(1.0, 0.6, k * (0.3 + 0.7 * face));
    if (face <= 0.0) {
        return c;
    }
    let blot = wet_noise(world.xz * 0.22) * 0.65 + wet_noise(world.xz * 0.9 + vec2<f32>(7.3, 1.9)) * 0.35;
    let puddle = smoothstep(0.66 - 0.2 * k, 0.72 - 0.2 * k, blot) * face * smoothstep(0.35, 0.8, k);
    // Wet ground keeps its own slope; a puddle is flat water, rippling in the rain.
    var water = vec3<f32>(0.0, -1.0, 0.0);
    if (u.wet.y > 0.0 && puddle > 0.0) {
        let g = ripples(world.xz, u.wet.z) * u.wet.y * 0.35;
        water = normalize(vec3<f32>(g.x, -1.0, g.y));
    }
    let nn = normalize(mix(n, water, puddle));
    let v = normalize(world - u.eye.xyz);
    let r = reflect(v, nn);
    let cosv = clamp(dot(-v, nn), 0.0, 1.0);
    let fres = 0.03 + 0.97 * pow(1.0 - cosv, 5.0);
    let gloss = k * face * mix(0.35, 1.0, puddle);
    // The sky in the water.
    c = mix(c, sky_along(r) * 0.9, clamp(fres * gloss + puddle * 0.25 * k, 0.0, 0.9));
    // The lamps: long glossy streaks on wet ground, sharp in the puddles.
    if (u.modes.y > 0.5) {
        let sharp = mix(24.0, 220.0, puddle);
        for (var j = 0u; j < 4u; j = j + 1u) {
            let s = lights[j];
            if (s == 0u) { continue; }
            let a = plights[2u * (s - 1u)];
            let lc = plights[2u * (s - 1u) + 1u];
            let l = a.xyz - world;
            let d2 = dot(l, l);
            let reach = a.w * 2.5;
            if (d2 >= reach * reach) { continue; }
            let ld = l * inverseSqrt(max(d2, 1e-6));
            let spec = pow(max(dot(r, ld), 0.0), sharp) * (1.0 - sqrt(d2) / reach);
            c = c + boost(lc.rgb) * lw(s, lc) * spec * gloss * 1.6;
        }
    }
    return clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
}

// Timeless XI (client/timeless/daylight.rs): water caustics. Near a water surface round the camera, sunlight
// focused by the ripples plays over what lies under the water (fading with depth), and light thrown back off the
// water plays over the undersides and walls just above it: docks, piers, bridges, the grotto's rock.
// Timeless XI (Settings' Fog Glow, client/timeless/daylight.rs; u.wet.w how foggy): the fog round a lamp glows in its
// colour, wide and soft, so a foggy night's lamps light the murk round them, not only what they touch.
fn fog_glow(lights: vec4<u32>, world: vec3<f32>) -> vec3<f32> {
    let k = u.wet.w;
    if (k <= 0.0) {
        return vec3<f32>(0.0);
    }
    var g = vec3<f32>(0.0);
    for (var j = 0u; j < 4u; j = j + 1u) {
        let s = lights[j];
        if (s == 0u) { continue; }
        let a = plights[2u * (s - 1u)];
        let lc = plights[2u * (s - 1u) + 1u];
        let reach = a.w * 1.8;
        let d = length(a.xyz - world);
        if (d >= reach) { continue; }
        let fall = 1.0 - d / reach;
        g = g + boost(lc.rgb) * lw(s, lc) * fall * fall;
    }
    return min(g * k * 0.55, vec3<f32>(0.6));
}

fn caustic_lines(p: vec2<f32>, t: f32) -> f32 {
    // The pattern shifts about where it is (no drift one way, which reads as a current in still water); fine, as the
    // ripples of a stream or pond focus it, not a web of cracks a yalm across
    let a = p * 1.1 + vec2<f32>(sin(t * 0.21), cos(t * 0.17)) * 0.6;
    // The bends rock to and fro (no phase running one way, which would stream up a wall like a current)
    let w = vec2<f32>(sin(a.y * 2.1 + sin(t * 0.9) * 1.6), cos(a.x * 1.7 - sin(t * 0.7) * 1.6));
    let q = a + w * 0.38;
    let v = abs(sin(q.x * 3.1) + sin(q.y * 2.9 + q.x * 0.7));
    let b = abs(sin(q.y * 2.3 - t * 0.5) + sin(q.x * 2.7 + q.y * 0.9 + t * 0.3));
    return pow(clamp(1.0 - v * 0.55, 0.0, 1.0), 6.0) + 0.6 * pow(clamp(1.0 - b * 0.55, 0.0, 1.0), 8.0);
}

// `shade` is the canopy's shade there (dapple: 1 in the open sun, 0.3 under the leaves): the light is focused only
// where the sun reaches the water, so under trees it comes in flecks through the gaps. Faint: a shimmer on the bed,
// not white lines over it. Ground just above the water is darkened a little, wet where it meets it.
fn caustics(rgb: vec3<f32>, n: vec3<f32>, world: vec3<f32>, shade: f32) -> vec3<f32> {
    let count = u32(u.caustic.x);
    if (count == 0u) {
        return rgb;
    }
    // The nearest water spot within reach of this point
    var level = 0.0;
    var near = 1e9;
    for (var i = 0u; i < 8u; i = i + 1u) {
        if (i >= count) { break; }
        let s = u.water[i];
        let d = length(world.xz - s.xy);
        if (d < near) {
            near = d;
            level = s.z;
        }
    }
    let reach = 1.0 - smoothstep(9.0, 14.0, near);
    if (reach <= 0.0) {
        return rgb;
    }
    let t = u.caustic.y;
    var amount = 0.0;
    var out = rgb;
    let below = world.y - level; // y down: positive under the surface
    if (below > 0.0 && below < 4.0) {
        // Under the water: strongest just under the surface, on what faces up most, gone by 4 yalms down
        let fall = 1.0 - below / 4.0;
        amount = fall * fall * (0.4 + 0.6 * clamp(-n.y, 0.0, 1.0));
    } else if (below <= 0.0 && below > -2.0) {
        // Just above it: thrown back up onto undersides and walls (not onto the bank's top)
        let face = clamp(n.y, 0.0, 1.0) + 0.5 * (1.0 - abs(n.y));
        amount = (1.0 + below / 2.0) * face * 0.5;
        // The bank where it meets the water: darker, wet, over its last half yalm
        if (below > -0.5 && n.y < -0.5) {
            out = out * mix(0.74, 1.0, clamp(smoothstep(0.0, 0.5, -below) + (1.0 - reach), 0.0, 1.0));
        }
    }
    if (amount <= 0.0) {
        return out;
    }
    let sun = shade * shade;
    let lines = caustic_lines(world.xz + vec2<f32>(world.y * 0.3, 0.0), t);
    return clamp(out + vec3<f32>(0.8, 0.9, 0.85) * lines * amount * reach * sun * u.caustic.z * 0.16, vec3<f32>(0.0), vec3<f32>(1.0));
}

// Ours (client/storm.rs settle): a fine dusting of snow on a character, as much as has settled on them (`s`): loose
// grains on what faces the sky, thickest across the shoulders and the tops of things, thinning down the sides, never
// a solid cap. The grain follows the mesh (its texture coordinates), so it stays put as they move.
fn grain(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.547);
}

// Smooth value noise over the texture's coordinates (grain at whole-number corners, eased between), so the effects on
// a monster's hide have soft, uneven shapes instead of the square cells of grain(floor(uv * n)) (owner 2026-12-16:
// the mud and the shed bark "can look blocky and patchy").
fn soft(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    return mix(mix(grain(i), grain(i + vec2<f32>(1.0, 0.0)), w.x), mix(grain(i + vec2<f32>(0.0, 1.0)), grain(i + vec2<f32>(1.0, 1.0)), w.x), w.y);
}

// Three octaves of it: blotches with ragged edges.
fn blotch(p: vec2<f32>) -> f32 {
    return soft(p) * 0.55 + soft(p * 2.07 + vec2<f32>(5.3, 1.7)) * 0.3 + soft(p * 4.31 + vec2<f32>(2.1, 8.9)) * 0.15;
}

// Cracked plates (as drying mud splits): x how near a crack (0 on it, rising across the plate), y the plate's own
// random number (the same over the whole plate).
fn plates(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = fract(p);
    var d1 = 9.0;
    var d2 = 9.0;
    var id = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let c = vec2<f32>(f32(x), f32(y));
            let h = vec2<f32>(grain(i + c), grain(i + c + vec2<f32>(31.0, 17.0)));
            let d = length(c + 0.15 + 0.7 * h - f);
            if (d < d1) {
                d2 = d1;
                d1 = d;
                id = grain(i + c + vec2<f32>(7.0, 3.0));
            } else if (d < d2) {
                d2 = d;
            }
        }
    }
    return vec2<f32>(d2 - d1, id);
}

// Timeless XI (client/timeless/mud.rs): wet mud over a monster that has wallowed, `m` its amount here (0..1). Clots of
// it follow the mesh (its texture coordinates) so they stay put as he moves; thickest low down and on the sides, thin
// on what faces up; dark and a little glossy where the light catches it.
// Timeless XI (client/timeless/overgrowth.rs): the green of a monster's vines and moss glows while Overgrowth's Regen
// lasts, `g` how brightly (0..1, swelling with each tick); from the texture's own colour, so only what is painted green
// glows, a little uneven along it.
fn vein_glow(base: vec3<f32>, uv: vec2<f32>, g: f32) -> vec3<f32> {
    if (g <= 0.002) {
        return vec3<f32>(0.0);
    }
    let green = smoothstep(0.03, 0.12, base.g - max(base.r, base.b) * 0.9) * smoothstep(0.08, 0.2, base.g);
    let vary = 0.7 + 0.3 * soft(uv * 32.0);
    return vec3<f32>(0.22, 0.55, 0.16) * green * vary * g;
}

// Timeless XI (client/timeless/ready.rs): a monster readying a move, `r` how strongly (0..1, pulsing): the dark
// cracks of what the texture paints as bark (brown, darkest) glow amber like embers of the earth, a little on the
// rest of the bark, uneven along it.
fn ready_glow(base: vec3<f32>, uv: vec2<f32>, r: f32) -> vec3<f32> {
    if (r <= 0.002) {
        return vec3<f32>(0.0);
    }
    let lum = dot(base, vec3<f32>(0.3, 0.55, 0.15));
    let brown = step(base.b * 0.95, base.g) * step(base.g * 0.95, base.r) * step(base.g, base.r + 0.02);
    let crack = brown * (1.0 - smoothstep(0.08, 0.2, lum));
    let bark = brown * (1.0 - smoothstep(0.2, 0.4, lum));
    let vary = 0.6 + 0.4 * soft(uv * 40.0 + vec2<f32>(7.0, 3.0));
    return vec3<f32>(0.85, 0.42, 0.10) * (crack * 0.9 + bark * 0.15) * vary * r;
}

// Timeless XI (client/timeless/bark.rs): a monster that has just shed its bark, `s` how freshly (0..1). What the texture
// paints as dark bark (brown, not green) shows pale raw wood in torn patches with a darker ragged rim, the wood's
// fibres running along it, the patches closing up as `s` falls.
fn bark_shed(rgb: vec3<f32>, base: vec3<f32>, lit: vec3<f32>, uv: vec2<f32>, s: f32) -> vec3<f32> {
    if (s <= 0.002) {
        return rgb;
    }
    let lum = dot(base, vec3<f32>(0.3, 0.55, 0.15));
    let brown = smoothstep(-0.02, 0.02, base.g - base.b * 0.95) * smoothstep(-0.02, 0.02, base.r - base.g * 0.95)
        * (1.0 - smoothstep(0.0, 0.04, base.g - base.r - 0.02));
    let bark = brown * (1.0 - smoothstep(0.25, 0.45, lum));
    // Torn patches: soft blotches, edges a little ragged
    let n = blotch(uv * 9.0 + vec2<f32>(2.0, 5.0));
    // Fresh, most of the bark is off; the patches close up as it heals (`s` falls)
    let thr = 1.0 - s * 0.75;
    let bare = smoothstep(thr - 0.02, thr + 0.06, n);
    let rim = smoothstep(thr - 0.1, thr - 0.02, n) * (1.0 - bare);
    // Pale wood, streaked with its fibres (long along one way, fine across), a touch lighter at the patch's middle
    let fibre = soft(vec2<f32>(uv.x * 140.0, uv.y * 9.0)) * 0.6 + soft(vec2<f32>(uv.x * 60.0 + 3.0, uv.y * 4.0)) * 0.4;
    let wood = clamp(lit * vec3<f32>(0.64, 0.5, 0.33) * (0.8 + 0.3 * fibre), vec3<f32>(0.0), vec3<f32>(1.0));
    let torn = mix(rgb, rgb * 0.7, rim * 0.8);
    return mix(torn, wood, bark * bare * 0.88);
}

fn mud_coat(rgb: vec3<f32>, lit: vec3<f32>, n: vec3<f32>, uv: vec2<f32>, m: f32, dry: f32) -> vec3<f32> {
    if (m <= 0.002) {
        return rgb;
    }
    let up = clamp(-n.y, 0.0, 1.0);
    // Soft clots and smears with ragged edges, thicker in their middles
    let g = blotch(uv * 11.0 + vec2<f32>(5.0, 11.0)) * 0.75 + soft(uv * 38.0) * 0.25;
    let dens = m * (1.0 - 0.6 * up) * (1.0 - 0.35 * dry);
    let t = 1.0 - dens * 0.98;
    var cover = smoothstep(t - 0.05, t + 0.05, g) * 0.88 + 0.12 * dens * smoothstep(0.3, 0.6, g);
    // Drying, it splits into plates along thin cracks, and plate by plate it flakes off (whole plates, not squares)
    let pl = plates(uv * 18.0 + vec2<f32>(3.0, 7.0));
    let crack = 1.0 - smoothstep(0.015, 0.05, pl.x);
    let flaked = smoothstep(0.0, 0.08, dry * 0.55 - pl.y);
    cover = cover * (1.0 - 0.75 * dry * crack) * (1.0 - flaked);
    // Wet: dark and glossy; dry: pale and dull.
    // Earthy grey-brown, not chocolate (owner 2026-12-16), with grit through it
    let grit = 0.9 + 0.2 * soft(uv * 140.0 + vec2<f32>(9.0, 4.0));
    let tone = mix(vec3<f32>(0.32, 0.27, 0.2), vec3<f32>(0.6, 0.55, 0.46), dry) * grit;
    // Thicker clots a shade darker, smears paler; a dried plate each its own shade
    let mud = clamp(lit * tone * (1.12 - 0.24 * g) * (1.0 - 0.08 * dry * (pl.y - 0.5)), vec3<f32>(0.0), vec3<f32>(1.0));
    let sheen = vec3<f32>(0.06, 0.055, 0.045) * cover * smoothstep(0.6, 1.0, max(max(lit.r, lit.g), lit.b)) * (1.0 - dry);
    return mix(rgb, mud, clamp(cover, 0.0, 1.0)) + sheen;
}

fn snow_dust(rgb: vec3<f32>, lit: vec3<f32>, n: vec3<f32>, uv: vec2<f32>, s: f32) -> vec3<f32> {
    if (s <= 0.002) {
        return rgb;
    }
    let up = clamp(-n.y, 0.0, 1.0);
    let face = smoothstep(0.25, 0.9, up);
    let g = grain(floor(uv * 160.0)) * 0.55 + grain(floor(uv * 64.0) + vec2<f32>(17.0, 3.0)) * 0.45;
    let dens = face * s;
    // More grains as it settles, each only partly white: a dusting, not a pile.
    let cover = smoothstep(1.0 - dens * 0.9, 1.05 - dens * 0.9, g) * (0.3 + 0.35 * dens);
    let white = clamp(lit * vec3<f32>(0.95, 0.97, 1.0) * 1.1, vec3<f32>(0.0), vec3<f32>(1.0));
    return mix(rgb, white, cover);
}

// Config 0017's type-3 meshes (FUN_10175ac0 case 3, ps.1.1 at 0x1036b264): the normal map against the interpolated
// light, r1 = sat(t1_bx2 . v1_bx2); r1 = r1 x t2 + t3 with t2 = sat(diffuse x vc) and t3 = sat((ambient + point lights)
// x vc); rgb = 2 r1 t0. Fog by the view depth (the vertex shader's oFog). The ambient constant is FUN_10188fa0's:
// the env's ambient through the windowed boost (capped at 1) x 0.5, not rounded to bytes.
@group(2) @binding(0) var bump_tex: texture_2d<f32>;
@group(2) @binding(1) var bump_samp: sampler;

@fragment
fn fs_bump(in: VertexOut) -> @location(0) vec4<f32> {
    if (seam_cut_at(in.world, in.snow)) {
        discard;
    }
    let t0 = textureSample(tex, samp, in.uv);
    let t1 = textureSample(bump_tex, bump_samp, in.uv).rgb;
    var sun_color = u.sun_color.rgb;
    var ambient = u.ambient.rgb;
    var fog_color = u.fog_color.rgb;
    var fog = u.fog.xy;
    let slot = in.area & 0x7fffu;
    if (slot != 0u && areas[slot].sun.w > 0.5) {
        let a = areas[slot];
        sun_color = a.sun_color.rgb;
        ambient = a.ambient.rgb;
        fog_color = a.fog_color.rgb;
        fog = select(a.fog.xy, u.fog.xy, (in.area & 0x8000u) != 0u);
    }
    let lw = lb_w(in.world);
    if (lw > 0.0) {
        sun_color = mix(sun_color, u.lb_sun_color.rgb, lw);
        ambient = mix(ambient, u.lb_ambient.rgb, lw);
        fog_color = mix(fog_color, u.lb_fog_color.rgb, lw);
        fog = mix(fog, u.lb_fog.xy, lw);
    }
    let r1 = clamp(dot(t1 * 2.0 - 1.0, in.tsl * 2.0 - 1.0), 0.0, 1.0);
    let n = normalize(in.normal);
    let t2 = clamp(boost(sun_color) * in.color.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let bw = border_w(in.world);
    let own_pts = point_lights(in.lights, in.world, n) * in.color.rgb + in.point;
    let pts = mix(own_pts, border_points(in.world, n) * in.color.rgb, bw)
        + (1.0 - bw) * own_point(in.world, n) * in.color.rgb;
    let t3 = clamp(min(boost(ambient), vec3<f32>(1.0)) * 0.5 * in.color.rgb + pts, vec3<f32>(0.0), vec3<f32>(1.0));
    // Use the same cloud field as ordinary terrain and cover, including at material seams.
    var cloud = 0.0;
    if (tree_on(128u) && slot == 0u) {
        cloud = cloud_cover(in.world, u.sun.xyz);
    }
    var canopy_light = 1.0;
    if (tree_on(128u) && slot == 0u && n.y < -0.6) {
        canopy_light = dapple(in.world, u.sun.xyz);
    }
    let lighting = (r1 * t2 * canopy_light * (1.0 - 0.65 * cloud) + t3) * (1.0 - 0.2 * cloud);
    var rgb = clamp(2.0 * lighting * to_gamma(t0.rgb), vec3<f32>(0.0), vec3<f32>(1.0));
    if (tree_on(64u) && n.y < -0.6 && in.range < 26.0) {
        rgb = ron_floor(rgb, in.world, to_gamma(t0.rgb), in.range, -n.y);
    }
    rgb = wet_ground(rgb, n, in.world, in.lights);
    rgb = caustics(rgb, n, in.world, 1.0);
    let f = clamp((fog.y - in.depth) / (fog.y - fog.x), 0.0, 1.0);
    rgb = max(rgb, vec3<f32>(1.0, 0.89, 0.62) * in.flash.x);
    let c = mix(fog_color + fog_glow(in.lights, in.world), rgb, f);
    return passage_colour(in.world, vec4<f32>(select(pow(c, vec3<f32>(2.2)), c, u.fog.z > 0.5), 1.0));
}

// Actors: no vertex colour; material diffuse 0.5, ambient 0x80 / 128 = 1 (DAT_10346380, FUN_1002a8c0). Lit by the
// zone, or by the area they stand in (the actor update FUN_1018b9a0 and draw FUN_1018b9e0 / FUN_1018ba20 with vtable
// +0x188's area).
// Matched A/B hair groups from the eight original character tables.
// The shoulder and brow groups often sit beside a brighter hair group.
// Restrict the change to the tagged strands of the original material.
fn palette_light(m:f32,coverage:f32)->f32 {
    if iris_data.params.z != 3. || coverage < .001 {return m;}
    let c=u32(10.*iris_data.params.x+iris_data.params.y);
    var target_light=m;
    switch c {
        case 11u, 22u, 31u, 37u, 41u, 43u, 44u, 45u, 46u, 47u, 65u: {
            if m>1.05 {target_light=1.;}
        }
        case 12u, 14u, 24u, 48u: {if m<1.05 {target_light=1.4;}}
        case 32u: {target_light=select(1.1,1.2,m>1.5);}
        case 51u: {if m>1.75 {target_light=1.1;}}
        case 52u, 55u, 56u, 61u, 66u, 67u: {
            if m<1.05 {
                target_light=select(1.5,1.3,c==55u);
                if c==61u {target_light=1.2;}
            }
        }
        case 64u: {target_light=1.1;}
        case 68u: {target_light=1.2;}
        default: {}
    }
    return mix(m,target_light,smoothstep(.27,.89,coverage));
}

fn lit_actor(in: VertexOut, t: vec4<f32>, ff: bool, wx:vec3<f32>,wy:vec3<f32>,gx:vec2<f32>,gy:vec2<f32>,ax:f32,ay:f32,hair:f32) -> vec4<f32> {
    // Area 0x10000: model +0xa8 set (event op 0x59 7 / 8), the scenery's lights (FUN_1018b9a0 mode 0).
    let bg = (in.area & 0x10000u) != 0u;
    let slot = in.area & 0xffffu;
    var sun = select(u.actor_sun.xyz, u.sun.xyz, bg);
    var color = select(u.actor_color.rgb, u.sun_color.rgb, bg);
    var ambient = select(u.actor_ambient.rgb, u.ambient.rgb, bg);
    var fog_color = u.fog_color.rgb;
    var fog = u.fog.xy;
    if (slot != 0u && areas[slot].sun.w > 0.5) {
        let a = areas[slot];
        sun = select(a.actor_sun.xyz, a.sun.xyz, bg);
        color = select(a.actor_color.rgb, a.sun_color.rgb, bg);
        ambient = select(a.actor_ambient.rgb, a.ambient.rgb, bg);
        fog_color = a.fog_color.rgb;
        fog = a.fog.xy;
    }
    color = boost(color);
    let s = soft_skin(in, t);
    var ndl = hf8_light(in,-sun,tied_diffuse(in,t,wrap_ndl(actor_ndl(in, ff, -sun, fill_of(in, t)), s),-sun),hair);
    // Timeless XI (Ronfaure looks): a cloud's shadow passes over people and monsters too
    var cloud = 0.0;
    if (slot == 0u) {
        cloud = cloud_cover(in.world, sun);
        ndl = ndl * (1.0 - 0.65 * cloud);
    }
    // D3DRS_AMBIENT (ambient_rs); the target flash mixes those bytes toward 220 and scales the fog colour
    // (FUN_100c94a0).
    let amb = floor(mix(ambient_rs(ambient), vec3<f32>(220.0), in.flash.x)) / 255.0;
    // The material's light factor f (red, 0x80 = 1.0): body meshes scale the ambient bytes (clamped) and the lights by it
    // (FUN_1002cdf0), cloth ones the lights and add emissive max(f - 1.5, 0) (FUN_100216a0).
    let mf = palette_light(in.color.r * 255.0 / 128.0, hair);
    let cloth = in.color.g > 0.5;
    let ga = select(min(floor(amb * 255.0 * mf) / 255.0, vec3<f32>(1.0)), amb, cloth);
    let em = select(0.0, max(mf - 1.5, 0.0), cloth);
    let lit = clamp((ga + 0.5 * mf * (color * ndl + in.point)) * in.tint * warm(ndl, s) + em, vec3<f32>(0.0), vec3<f32>(1.0));
    var rgb = clamp(to_gamma(t.rgb) * lit * 2.0, vec3<f32>(0.0), vec3<f32>(1.0));
    // Map measured axial direction through the local UV frame. Fade to a broad lobe on unreliable samples.
    if iris_data.flags.x != 0u && groom_batch(in) && hair>.008 {
        // Roll off the peak while the original hue and strand contrast are
        // still available. A hard clamp bleaches the sunlit ponytail edges.
        let pigment=to_gamma(t.rgb);
        var reflected=pigment*lit*2.;
        let hf8=hf8_strength();
        if hf8>0. && in.tsl.x>0. {
            let contact=hf8_depth(in.tsl,in.uv,-sun,in.normal);
            // Return less direct light inside the fold, keep the original alpha.
            reflected*=contact*(.90+.082*ndl);
        }
        let peak=max(max(reflected.r,reflected.g),reflected.b);
        let original=iris_data.params.z>1.5;
        let knee=select(.71,.818,original);
        let shoulder=max(peak-knee,0.);
        let roll=(min(peak,knee)+shoulder/(1.+shoulder/(1.-knee)))/max(peak,.00001);
        let tone=dot(pigment,vec3<f32>(.299,.587,.114));
        let level=dot(lit,vec3<f32>(.299,.587,.114));
        // Keep dark fibres separated in cool fill. Amplify variations in
        // reflected light only. Black pixels and unlit faces stay black.
        let dusk=(1.-smoothstep(.24,.465,level))*(1.-smoothstep(.15,.335,tone));
        var dark_gain=1.+dusk*(.11+.26*smoothstep(.043,.151,tone))*select(1.,.73,original);
        if hf8>0. && in.tsl.x>0. {
            let dim=1.-smoothstep(.18,.40,level);
            let dark=1.-smoothstep(.295,.61,tone);
            // Fade the original low-key rolloff gradually, so neighbouring
            // light and dark fibres do not flatten into the same value.
            let low_key=1.+dark*(.03+.38*smoothstep(.055,.32,tone));
            dark_gain=mix(dark_gain,low_key,dim);
        }
        rgb=mix(rgb,reflected*(roll*dark_gain),hair);
        let spec=fibre_spec(in,-sun,wx,wy,gx,gy,ax,ay);
        let shoulder_mask=1.-smoothstep(.36,.95,peak);
        let visibility=smoothstep(.018,.135,tone);
        let response=spec*hair*(1.-.65*cloud)*shoulder_mask*visibility;
        let satin_level=.275+.39*smoothstep(.09,.54,tone);
        let distance_fade=1.-smoothstep(.010,.026,max(length(gx),length(gy)));
        let incidence=clamp(color,vec3<f32>(0.),vec3<f32>(1.));
        var gloss=incidence;
        if (hf8>0. || iris_data.flags.y>0u) && in.tsl.x>0. {
            // Tint the broad reflection. Fine relief breaks it up without
            // moving the painted fibres or deriving highlights from retail.
            let soft=to_gamma(textureSampleLevel(tex,samp,in.uv,2.5).rgb);
            let low=dot(soft,vec3<f32>(.299,.587,.114));
            let relief=clamp((tone-low)/max(.10,low),-.28,.28);
            let hue=clamp(pigment/max(.03,tone),vec3<f32>(.5),vec3<f32>(1.45));
            gloss*=mix(vec3<f32>(1.),hue,.34)*(1.+1.05*relief);
        }
        rgb+=response*gloss*(1.-rgb)*satin_level*distance_fade;
    }
    let width=max(length(gx),length(gy));
    rgb*=layer_light(in,-sun,hair,width);
    rgb*=lock_contrast(in,hair,to_gamma(t.rgb),clamp(dot(in.normal,-sun),0.,1.),width);
    let eye_light=cornea(in,normalize(-sun),color+0.55*amb,wx,wy,gx,gy);
    rgb=clamp(rgb*(1.0+eye_light.a)+eye_light.rgb,vec3<f32>(0.0),vec3<f32>(1.0));
    rgb = mud_coat(rgb, lit, normalize(in.normal), in.uv, in.snow.y, fract(in.snow.w) / 0.999);
    rgb = bark_shed(rgb, to_gamma(t.rgb), lit, in.uv, (fract(in.snow.z) - 0.25) * 2.0);
    rgb = rgb + vein_glow(to_gamma(t.rgb), in.uv, floor(in.snow.z) / 1000.0);
    rgb = rgb + ready_glow(to_gamma(t.rgb), in.uv, floor(in.snow.w) / 1000.0);
    rgb = snow_dust(rgb, lit, normalize(in.normal), in.uv, in.snow.x);
    let f = clamp((fog.y - in.depth) / (fog.y - fog.x), 0.0, 1.0);
    let c = mix(fog_color * in.flash.y, rgb, f);
    return vec4<f32>(select(pow(c, vec3<f32>(2.2)), c, u.fog.z > 0.5), 1.0);
}

struct SkyOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var out: SkyOut;
    out.clip = vec4<f32>(p, 0.0, 1.0);
    out.ndc = p;
    return out;
}

fn sky_stop(k: u32) -> f32 {
    return u.sky_stops[k / 4u][k % 4u];
}

// Sky dome (FUN_1003cd20 / FUN_1003c800): 8 rings, elevation = stop * 90 degrees, linear between rings.
@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4<f32> {
    let far = u.inv_view_proj * vec4<f32>(in.ndc, 1.0, 1.0);
    let ray = normalize(far.xyz / far.w - u.eye.xyz);
    let e = asin(clamp(-ray.y, -1.0, 1.0)) / 1.5707963;
    var c = u.clear.rgb;
    if (u.sky_info.x > 0.5) {
        c = u.sky_colors[0].rgb;
        for (var k = 0u; k < 7u; k = k + 1u) {
            let a = sky_stop(k);
            let b = sky_stop(k + 1u);
            if (e >= a && b > a) {
                c = mix(u.sky_colors[k].rgb, u.sky_colors[k + 1u].rgb, clamp((e - a) / (b - a), 0.0, 1.0));
            }
        }
    }
    return vec4<f32>(select(pow(c, vec3<f32>(2.2)), c, u.fog.z > 0.5), 1.0);
}

// Frustum culling (render/cull.rs, ours): cs_cull_vis marks each instance, cs_cull_compact copies each run's visible
// instances in order and writes its draws' indirect arguments.
struct CullRun {
    inst_start: u32,
    inst_end: u32,
    out_start: u32,
    args_start: u32,
    args_count: u32,
    pad0: u32,
    pad1: u32,
    pad2: u32,
}
struct CullArg {
    index_count: u32,
    first_index: u32,
    base_vertex: u32,
    pad: u32,
}
@group(3) @binding(0) var<storage, read> cull_runs: array<CullRun>;
// Per instance: its mesh's box centre, then half extents (model space).
@group(3) @binding(1) var<storage, read> cull_bounds: array<vec4<f32>>;
// Instances as the vertex buffer holds them, 28 words each (render::Instance).
@group(3) @binding(2) var<storage, read> cull_src: array<u32>;
@group(3) @binding(3) var<storage, read_write> cull_dst: array<u32>;
@group(3) @binding(4) var<storage, read> cull_run_args: array<u32>;
@group(3) @binding(5) var<storage, read> cull_arg_base: array<CullArg>;
// DrawIndexedIndirect arguments, 5 words each.
@group(3) @binding(6) var<storage, read_write> cull_args: array<u32>;
@group(3) @binding(7) var<storage, read_write> cull_vis: array<u32>;
// Word 0: a camera list is in force (FUN_1017b510); then a bit per instance that may draw.
@group(3) @binding(8) var<storage, read> cull_mask: array<u32>;

const INST_WORDS: u32 = 28u;

fn cull_col(i: u32, k: u32) -> vec4<f32> {
    let b = i * INST_WORDS + k * 4u;
    return vec4<f32>(bitcast<f32>(cull_src[b]), bitcast<f32>(cull_src[b + 1u]), bitcast<f32>(cull_src[b + 2u]), bitcast<f32>(cull_src[b + 3u]));
}

// FUN_1017b510: only the camera list's placements while one is in force; FUN_1017c9c0: the draw distance to the
// origin (D, or the placement's times K; a door group's within both), the LOD band as vs_main tests it, then the
// mesh's box (through the model as vs_main places it) against the six planes of the view frustum (clip x, y in
// -w..w, z in 0..w) and retail's far plane at view depth D.
fn cull_visible(i: u32) -> bool {
    let m3 = cull_col(i, 3u);
    var model = mat4x4<f32>(cull_col(i, 0u), cull_col(i, 1u), cull_col(i, 2u), m3);
    let band = cull_col(i, 6u);
    let voyaged = band.w != 0.0;
    let origin = select(m3.xyz, (u.voyage * m3).xyz, voyaged);
    let d = u.eye.xyz - origin;
    let d2 = dot(d, d);
    // The camera list (render/cull.rs set_mask): listed, or unlisted and marked to draw beyond the reach.
    if (cull_mask[0] != 0u) {
        let w = i / 32u;
        let bit = 1u << (i % 32u);
        if ((cull_mask[3u + w] & bit) == 0u) {
            let beyond = (cull_mask[3u + cull_mask[2] + w] & bit) != 0u;
            if (!beyond || d2 <= bitcast<f32>(cull_mask[1])) {
                return false;
            }
        }
    }
    let c = cull_bounds[2u * i];
    let h = cull_bounds[2u * i + 1u];
    // Timeless XI (Trees Far): trees ('_' meshes of kind 1, area.w) reach a quarter further.
    let far = tree_far(cull_src[i * INST_WORDS + 23u]);
    // Its distance always holds; D 0 (Settings' Unlimited) lifts only the zone's.
    let own = u.area_info.w * c.w;
    let zone_d = select(3.4e38, far * far, far > 0.0);
    let limit = select(zone_d, select(own, min(own, zone_d), h.w > 1.5), h.w > 0.5);
    if (d2 > limit) {
        return false;
    }
    if (band.y > 0.0 && !(d2 > band.x && d2 <= band.y)) {
        return false;
    }
    let part = u32(band.z);
    if (part != 0u) {
        model = model * part_matrix(part);
    }
    if (voyaged) {
        model = u.voyage * model;
    }
    let centre = (model * vec4<f32>(c.xyz, 1.0)).xyz;
    let ax = model[0].xyz * h.x;
    let ay = model[1].xyz * h.y;
    let az = model[2].xyz * h.z;
    let rows = transpose(u.view_proj);
    // Clip w is the view depth: the seventh plane keeps w <= D (none when D is 0).
    let depth = select(vec4<f32>(0.0, 0.0, 0.0, 1.0), vec4<f32>(0.0, 0.0, 0.0, far) - rows[3], far > 0.0);
    let planes = array<vec4<f32>, 7>(rows[3] + rows[0], rows[3] - rows[0], rows[3] + rows[1], rows[3] - rows[1], rows[2], rows[3] - rows[2], depth);
    for (var k = 0u; k < 7u; k++) {
        let p = planes[k];
        let reach = abs(dot(p.xyz, ax)) + abs(dot(p.xyz, ay)) + abs(dot(p.xyz, az));
        if (dot(p.xyz, centre) + p.w < -reach) {
            return false;
        }
    }
    return true;
}

@compute @workgroup_size(64)
fn cs_cull_vis(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x < arrayLength(&cull_vis)) {
        cull_vis[id.x] = select(0u, 1u, cull_visible(id.x));
    }
}

var<workgroup> cull_scan: array<u32, 64>;
var<workgroup> cull_base: u32;

// One workgroup a run: 64 instances at a time, an inclusive scan of their flags places each visible one after the
// ones before it.
@compute @workgroup_size(64)
fn cs_cull_compact(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    let run = cull_runs[wg.x];
    if (lid == 0u) {
        cull_base = 0u;
    }
    workgroupBarrier();
    for (var start = run.inst_start; start < run.inst_end; start += 64u) {
        let i = start + lid;
        let v = select(0u, cull_vis[min(i, run.inst_end - 1u)], i < run.inst_end);
        cull_scan[lid] = v;
        workgroupBarrier();
        for (var off = 1u; off < 64u; off <<= 1u) {
            var t = 0u;
            if (lid >= off) {
                t = cull_scan[lid - off];
            }
            workgroupBarrier();
            cull_scan[lid] += t;
            workgroupBarrier();
        }
        let base = workgroupUniformLoad(&cull_base);
        if (v != 0u) {
            let s = i * INST_WORDS;
            let o = (run.out_start + base + cull_scan[lid] - 1u) * INST_WORDS;
            for (var k = 0u; k < INST_WORDS; k++) {
                cull_dst[o + k] = cull_src[s + k];
            }
        }
        workgroupBarrier();
        if (lid == 63u) {
            cull_base = base + cull_scan[63];
        }
        workgroupBarrier();
    }
    let n = workgroupUniformLoad(&cull_base);
    for (var a = lid; a < run.args_count; a += 64u) {
        let slot = cull_run_args[run.args_start + a];
        let b = cull_arg_base[slot];
        let o = slot * 5u;
        cull_args[o] = b.index_count;
        cull_args[o + 1u] = n;
        cull_args[o + 2u] = b.first_index;
        cull_args[o + 3u] = b.base_vertex;
        cull_args[o + 4u] = run.out_start;
    }
}
