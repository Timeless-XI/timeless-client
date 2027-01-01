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
@group(1) @binding(6) var lucent_detail: texture_2d<f32>;
@group(1) @binding(3) var fibre_axis: texture_2d<f32>;
@group(1) @binding(7) var anatomy: texture_2d<f32>;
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
    @location(11) range: vec4<f32>,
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
    let near = 1.0 - smoothstep(6.0, 25.0, v.range.x);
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
    let far_gain = smoothstep(12.0, 52.0, v.range.x);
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
    if (u.night.w > 0.5) { pos = gw_motion(pos, v.color, v.uv); }
    let di = v.flags >> 8u;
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
    if u.night.w>0.5 {
        // Subtract in world space before projection at the Observatory.
        // DirectX RH depth translation with render::NEAR and render::FAR.
        let rel=u.view_proj*vec4<f32>(world.xyz-u.eye.xyz,0.);
        let front=max(.1,-u.slot_scale[46].w);
        out.clip=rel-vec4<f32>(0.,0.,front*20000./(20000.-front),0.);
    }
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
    if (u.night.w > 0.5) { out.normal = gw_orientation(out.normal, v.color, v.uv); }
    out.nscale = select(nl, 1.0, v.area.z != 0u);
    out.range.x = distance(world.xyz, u.eye.xyz);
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

// Tag 0 is the Galka. Packed mouth landmarks are measured in head-local
// millimetres. Each row gives the centre line, the depth at the corner,
// its half width and the lift at full recognition. The face plates of a
// standard guest are deliberately excluded from the displacement.
const COURTESY_MOUTH=array<vec4<f32>,8>(
    vec4<f32>(9.,126.,43.,4.1),
    vec4<f32>(-18.,101.,21.,3.37),
    vec4<f32>(-13.,85.,19.,2.94),
    vec4<f32>(-10.,103.,22.,2.85),
    vec4<f32>(49.,87.,19.7,2.74),
    vec4<f32>(34.,146.,27.,3.87),
    vec4<f32>(34.,146.,26.7,5.26),
    vec4<f32>(-15.,93.,21.,3.25)
);
const COURTESY_SKULL=array<u32,8>(40u,52u,30u,30u,57u,7u,7u,40u);
fn watch_welcome(c:u32,r:u32,amount:f32,interest:f32,lid:f32)->vec3<f32>{
    let tiny=r==5u||r==6u;
    let h=select(240.-400.*f32(c&255u)/255.,480.-760.*f32(c&255u)/255.,tiny);
    let d=215.-440.*f32((c>>8u)&255u)/255.;
    let w=456.*(f32((c>>16u)&127u)/127.-.5);
    let fit=COURTESY_MOUTH[r];
    let h0=fit.x;
    let heart=fit.z;
    // A hard cutoff at a lip edge would peel the smile away from the jaw.
    // Use the same displacement through both surfaces and the inner seam.
    let t=(h-h0)/heart;
    let u=abs(w)/heart;
    let plane=smoothstep(fit.y-25.,fit.y-4.,d);
    let reach=exp2(-2.181*t*t-.836*(u-1.)*(u-1.));
    let corner=reach*smoothstep(.069,.991,u)*(1.-smoothstep(1.19,2.81,u));
    let cheek=exp2(-1.73*(t-1.22)*(t-1.22)-1.197*(u-1.425)*(u-1.425));
    let tuck=exp2(-4.*t*t-2.671*u*u);
    let smile=amount*plane*fit.w;
    let spread=w/heart*smile*(.474*corner+.052*cheek);
    let lift=smile*(corner+.247*cheek+.053*tuck);
    let front=smile*(.179*cheek-.145*corner+.112*tuck);
    // A small intake of breath when someone familiar comes into view.
    let eye=select(2.73,2.343,tiny);
    let raised=exp2(-5.2*(t-eye-0.561)*(t-eye-0.561)-2.451*(u-1.19)*(u-1.19));
    let gaze=plane*raised*(interest*.891-lid*.37);
    return vec3<f32>(lift+gaze,-front,spread)*.001;
}



// Inverse of the central part of each registered iris field, in half-atlas
// texels per radius. Some of these islands are rotated by a quarter turn.
// Both pupils move in the same direction, even on mirrored face halves.
const PORTRAIT_IRIS=array<vec4<f32>,8>(
    vec4<f32>(24.563,3.881,-.299,25.334),
    vec4<f32>(1.024,-28.387,29.72,.576),
    vec4<f32>(17.432,-.374,-.015,17.149),
    vec4<f32>(2.004,-28.303,26.766,1.316),
    vec4<f32>(-.082,31.816,-28.059,-.448),
    vec4<f32>(37.215,1.303,-.641,61.305),
    vec4<f32>(34.394,2.215,-.293,57.991),
    vec4<f32>(38.414,3.809,-1.312,39.084)
);
fn watch_fixation(model:mat4x4<f32>,role:u32,interest:f32,clock:f32,perform:f32)->vec2<f32> {
    let head=7u+3u*COURTESY_SKULL[role];
    let q=pose[head];
    let tiny=role==5u||role==6u;
    let up=normalize((model*vec4<f32>(qrot(q,vec3<f32>(1.,0.,0.)),0.)).xyz);
    let forward=normalize((model*vec4<f32>(qrot(q,vec3<f32>(0.,-1.,0.)),0.)).xyz);
    let right=normalize((model*vec4<f32>(qrot(q,vec3<f32>(0.,0.,1.)),0.)).xyz);
    let elevation=array<f32,8>(.078,.033,.032,.043,.098,.117,.117,.032)[role];
    let depth=array<f32,8>(.123,.089,.071,.087,.063,.126,.126,.079)[role];
    let centre=(model*vec4<f32>(pose[head+1u].xyz,1.)).xyz+up*elevation+depth*forward;
    let viewer=normalize(u.eye.xyz-centre+vec3<f32>(.000001));
    let yaw=dot(right,viewer);
    let pitch=-dot(up,viewer);
    let direct=smoothstep(.82,.977,dot(forward,viewer))*smoothstep(.04,.93,interest);
    let attention=vec2<f32>(.141,.116)*tanh(vec2<f32>(yaw*5.9,pitch*5.1))*direct;
    // One change of fixation, a small correction, then a long hold. Times
    // differ across people. A Keeper in the middle of a task looks at it.
    let seed=f32(role)*2.0171;
    let time=u.night.y+seed;
    let span=5.492+1.202*sin(seed);
    let s=fract(time/span)*span;
    let which=floor(time/span);
    let phase=sin(1.363*which+seed*2.15);
    let then=.691+.193*phase;
    let here=smoothstep(.059,.139,s)-smoothstep(then,then+.106,s);
    let firm=smoothstep(.235,.299,s)-smoothstep(then+.097,then+.195,s);
    let flick=vec2<f32>(.071*phase,.032*cos(which*1.173+seed))*(here-.218*firm);
    let a=sin(time*.713);
    let b=cos(time*.63-.23);
    let ease=vec2<f32>(.013*a,.009*b);
    let sign=select(-1.,1.,role==7u||role==6u||role==4u);
    let look=smoothstep(.924,1.647,clock)*(1.-smoothstep(4.811,6.351,clock))*perform;
    let regard=select(.081,-.067,role==3u||role==7u||role==5u);
    let task=vec2<f32>(.072*sign,regard)*look;
    let drift=(flick+ease)*(1.-.65*look);
    return (attention+drift+task)*select(1.,.637,tiny);
}

fn watch_pigment(uv:vec2<f32>,rd:vec2<f32>,kind:u32,side:f32,span:f32)->vec2<f32> {
    if span>.017 || dot(rd,rd)<1e-9 {return uv;}
    let feel=textureSampleLevel(anatomy,samp,uv,0.);
    if feel.b<.87 {return uv;}
    let q=textureSampleLevel(lucent_detail,samp,uv,0.);
    let pos=2.*q.r/max(.004,q.g);
    let rim=smoothstep(.046,.277,pos)*(1.-smoothstep(.742,.966,pos));
    let area=smoothstep(.72,.946,q.g)*smoothstep(.901,.997,feel.b);
    let spec=PORTRAIT_IRIS[kind];
    let signed_shift=rd.x*select(-1.,1.,side>.5);
    let delta=spec.xy*signed_shift+spec.zw*rd.y;
    let translate=delta*(area*rim*(1.-smoothstep(.004,.017,span))/512.);
    let broad=textureSampleLevel(anatomy,samp,uv-translate,0.).b;
    return uv-translate*smoothstep(.737,.993,broad);
}

fn skin(v: SkinIn) -> VertexOut {
    let a = 7u + 3u * v.bones.x;
    let b = 7u + 3u * v.bones.y;
    var p = qrot(pose[a], pose[a + 2u].xyz * v.p0) + pose[a + 1u].xyz * v.w.x + qrot(pose[b], pose[b + 2u].xyz * v.p1) + pose[b + 1u].xyz * v.w.y;
    var n = qrot(pose[a], v.n0) + qrot(pose[b], v.n1);
    // A cloth particle (client/cloth.rs): the simulation's normal, and its position when free (w 1 = set).
    let c = v.cloth & 0x00ffffffu;   // bits 24-29: the texture's number (Timeless XI debug colours), 30: the face texture
    if (c != 0u && (c & 0x800000u)==0u) {
        let cp = pose[c];
        let cn = pose[c + 1u];
        if ((v.cloth & 0x80000000u) != 0u && cp.w == 1.0) {
            p = cp.xyz;
        }
        if (cn.w == 1.0) {
            n = cn.xyz;
        }
    }
    // The open borders of three fitted garments share one displacement
    // across all their materials, including the metallic hem. The wind
    // reaches the hem later than the shoulder. Grow the bend quadratically
    // below the support, and shorten the projection by its arc deficit.
    let tailoring=(u32(v.mat.y)>>8u)&127u;
    let resident=pose[6].x<0. && pose[5].w<0.;
    // Props share the upper-body clock. The unmodified skinning pass
    // gives contact while held. Only the thrown stone changes frame.
    var cloth_uv=v.uv;
    if resident {
        let role_bits=(u32(round(pose[6].z))>>18u)&7u;
        let age=pose[4].y;
        let amount=pose[4].z;
        if (v.cloth&0x40000000u)!=0u && (c&0x800000u)!=0u && tailoring!=16u {
            let frame=7u+3u*COURTESY_SKULL[role_bits];
            let delta=watch_welcome(c,role_bits,pose[5].z,pose[5].y,pose[6].w);
            p=p+qrot(pose[frame],delta);
        }
        // An articulated drop hangs from the ear's lower ring, even
        // when Oriel tilts her head. Only those facets carry this tag.
        if role_bits==4u && v.bones.x==57u && v.uv.x < -29. && tailoring>=10u && tailoring<=15u {
            let post=vec3<f32>(.048,.006,sign(v.p0.z)*.111)*pose[a+2u].xyz;
            let hinge=qrot(pose[a],post+vec3<f32>(-.012402,-.0000234,0.))+pose[a+1u].xyz;
            let axis=qrot(pose[a],normalize(vec3<f32>(-1.,-.099,0.)));
            let clock=u.night.y;
            let play=sin(clock*5.36+sign(v.p0.z)*.27)*(.012+.013*amount);
            let air=sin(clock*4.13)*.013+.016*sin(clock*.964);
            let fall=normalize(vec3<f32>(air,1.,play));
            let rot=normalize(vec4<f32>(cross(axis,fall),1.+dot(axis,fall)));
            p=hinge+qrot(rot,p-hinge);
            n=qrot(rot,n);
            cloth_uv.x+=36.;
        }
        if role_bits==5u && v.bones.x==7u && tailoring>=10u && tailoring<=15u {
            // Travel at the rim is larger than it is behind the ears.
            let nudge=smoothstep(2.907,3.257,age)*(1.-smoothstep(3.422,3.927,age))
                   +.57*smoothstep(3.764,3.962,age)*(1.-smoothstep(4.133,4.407,age));
            let r=smoothstep(.036,.151,p.x)*nudge*amount;
            p=p+vec3<f32>(-.0011,-.0024-.012*p.z,-.001)*r;
        }
        if role_bits==0u && v.uv.x < -10. && tailoring>=10u {
            let j=floor((-10.5-v.uv.x)*.25);
            cloth_uv.x=v.uv.x+12.+j*4.;
            let pin=array<vec3<f32>,3>(vec3<f32>(.437,-1.068,.151),vec3<f32>(.403,-1.045,.232),vec3<f32>(.356,-1.024,.306))[u32(clamp(j,0.,2.))];
            let stroke=select(select(2.866,2.071,j>1.5),3.771,j<.5);
            let clock=max(0.,age-stroke);
            let travel=clock*(17.1+1.35*j);
            let release=smoothstep(4.801,5.026,age)*select(0.,1.,j<.5);
            let beat=.257*exp(-2.47*clock)*sin(travel)*(1.-release)*amount;
            let axis=normalize(vec3<f32>(-.37-.211*j,0.,.917-.21*j));
            let q=vec4<f32>(axis*sin(beat*.5),cos(beat*.5));
            p=pin+qrot(q,p-pin);
            n=qrot(q,n);
        }
        if tailoring==73u {
            // A piece with its own light, over the open palm. Close as
            // the hand comes back in. No effect added to a standard glove.
            let k=smoothstep(1.897,2.699,age)*(1.-smoothstep(5.071,5.941,age))*amount;
            if k<=.02 { p=vec3<f32>(0.,-1.,0.); }
        }
        if tailoring>=69u && tailoring<=72u {
            let hold=smoothstep(1.154,1.761,age)*(1.-smoothstep(4.118,5.16,age))*smoothstep(.671,.981,amount);
            let rest=vec3<f32>(0.,-.267,0.);
            let release=age-3.272;
            // Gravity is in metres per second squared. Each contact
            // removes vertical and horizontal speed. The pool surface
            // sits 146 mm above the model origin on the casting boards.
            let first=.339;
            let second=first+.272;
            let third=second+.174;
            let hit1=vec3<f32>(2.82,-.146,-.027);
            let hit2=vec3<f32>(4.553,-.146,-.007);
            let hit3=vec3<f32>(5.376,-.146,.014);
            if tailoring==69u {
                if release>=0. {
                    var centre=mix(vec3<f32>(.237,-.479,-.058),hit1,release/first);
                    centre.y-=4.905*release*(first-release);
                    if release>first {
                        let after=release-first;
                        centre=mix(hit1,hit2,after/(second-first));
                        centre.y-=4.905*after*(second-release);
                    }
                    if release>second {
                        let after=release-second;
                        centre=mix(hit2,hit3,after/(third-second));
                        centre.y-=4.905*after*(third-release);
                    }
                    let phi=v.uv.x*6.283185+release*23.7;
                    let polar=3.14159265*mix(.007,.993,v.uv.y);
                    let core=vec3<f32>(cos(phi)*sin(polar),cos(polar),sin(phi)*sin(polar));
                    let radii=vec3<f32>(.0247,.00898,.02037);
                    let lift=smoothstep(.0,.031,release);
                    p=mix(p,centre+core*radii,lift);
                    n=normalize(core/radii);
                }
                if hold<.67 || release>third+.044 {p=rest;}
            }else{
                let j=tailoring-70u;
                let ribbon=array<vec3<f32>,3>(hit1,hit2,hit3)[j];
                let dt=release-array<f32,3>(first,second,third)[j];
                let phase=v.uv.x*6.283185;
                let direction=vec3<f32>(cos(phase),0.,sin(phase));
                let k=smoothstep(0.,.079,dt)*(1.-smoothstep(.44,1.13,dt))*hold;
                let radius=.031+dt*(.901-f32(j)*.094)+.013*sin(7.*phase+11.*dt)+.008*cos(19.*phase-7.*dt);
                let r=radius+k*(v.uv.y-.5)*(.029+.016*cos(13.*phase-dt*11.));
                p=ribbon+direction*r-vec3<f32>(0.,.008+.013*k*sin(3.14159*v.uv.y),0.);
                n=normalize(vec3<f32>(0.,-1.,0.)+direction*.46*cos(3.14159*v.uv.y));
                if k<.019||dt>1.13||hold<.05 {p=rest;}
            }
        }
    }


    if pose[6].x<0. && tailoring==68u && fract(u.slot_scale[50].w)<0.055 {
        // The blossom has not opened. The anthers and the little
        // pink bud are separate pieces, and stay on the stem.
        p=vec3<f32>(0.,-0.8,0.);
    }
    if pose[6].x<0. && tailoring>=10u && tailoring<=22u && tailoring!=16u {
        let who=(u32(round(pose[6].z))>>18u)&7u;
        var free=0.;
        var breeze=0.;
        if who==4u {
            // The Observatory is still. Only a slow inward drift here.
            free=clamp(1.049+p.y,0.,1.);
            breeze=0.011;
        } else if who==2u {
            free=clamp((.841+p.y)*1.79,0.,1.);
            breeze=.018;
        } else if who==3u && (p.x+.492*p.z) < -.079 {
            free=clamp((1.498+p.y)*.812,0.,1.)*smoothstep(.079,.184,-p.x-.492*p.z);
            breeze=.049;
        }
        if free>0. {
            let t=u.night.y;
            let lag=free*.714;
            let phase=t*.897-lag+f32(who)*.547;
            let burst=.62+.231*cos(t*1.321-.75)+.141*sin(t*.43);
            let swell=sin(phase+2.143*p.x-1.298*p.z)+.21*cos(t*2.618-lag*1.9+p.z*9.4);
            let trim=smoothstep(.36,1.,free)*.121*cos(t*3.086-lag*5.21+21.38*p.z+11.41*p.x);
            let swing=free*free*breeze*burst;
            let offset=vec2<f32>(-.53*swell+trim-.17,.803*swell+.17*cos(phase*.762)+trim)*swing;
            p=p+vec3<f32>(offset.x,-dot(offset,offset)/max(.201,1.35*free),offset.y);
            n.y=n.y+2.*dot(n.xz,offset)/max(.15,free);
        }
    }
    let len = length(n);
    let nn = select(vec3<f32>(0.0), n / len, len > 1e-12);
    let model = mat4x4<f32>(pose[0], pose[1], pose[2], pose[3]);
    let world = model * vec4<f32>(p, 1.0);
    var out: VertexOut;
    out.clip = u.view_proj * world;
    if u.night.w>0.5 {
        // Subtract in world space before projection at the Observatory.
        // DirectX RH depth translation with render::NEAR and render::FAR.
        let rel=u.view_proj*vec4<f32>(world.xyz-u.eye.xyz,0.);
        let front=max(.1,-u.slot_scale[46].w);
        out.clip=rel-vec4<f32>(0.,0.,front*20000./(20000.-front),0.);
    }
    // As the CPU path's Unorm8 colour: red the material light factor (0x80 = 1.0), green its cloth flag; alpha
    // 0x80 = opaque.
    out.color = vec4<f32>(round(v.mat.x * 128.0) / 255.0, v.mat.y % 2.0, 128.0 / 255.0, round(pose[4].x * 128.0) / 255.0);
    out.uv = v.uv;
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
    out.uv=cloth_uv;
    out.tint = pose[5].yzw;
    if resident { out.tint=vec3<f32>(1.); out.flash=vec2<f32>(0.,1.); }
    out.nscale = 1.0;
    // bits 24-29: the texture's number; bit 30: the face texture (Timeless XI, SkinMesh::build) -> piece bit 8.
    if (pose[6].x < 0.0) {
        out.snow=vec4<f32>(0.0,0.0,0.25,0.0);
        out.tsl=vec3<f32>(-pose[6].x,pose[6].z,high/max(pose[6].y,0.3));
        out.nscale=floor((v.mat.y%256.)*0.5)/100.0;
    }
    let coat=(c&0x800000u)!=0u;
    if coat && v.uv.x>=32. && v.uv.x<41. && v.uv.y>=32. && v.uv.y<2080. {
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
    out.range=vec4<f32>(select(0.,pose[6].w,pose[6].x<0.),f32(c&255u)/255.,f32((c>>8u)&255u)/255.,f32((c>>16u)&127u)/127.);
    if resident && (v.cloth&0x40000000u)!=0u && out.nscale>=0. && out.nscale<=1.001 && tailoring!=16u {
        out.nscale=2.+pose[5].z;
        let id=(u32(round(pose[6].z))>>18u)&7u;
        // The packed coordinate is sufficient on the torso. On a rigid
        // facial joint, get sub-millimetre precision from the actual mesh.
        // A 7-bit rest width can move the lash in 3.6 mm steps.
        if v.bones.x==COURTESY_SKULL[id] && v.w.x>.9999 {
            let local=pose[a+2u].xyz*v.p0*1000.;
            let tiny=id==5u||id==6u;
            let fine=vec3<f32>(select((240.-local.x)/400.,(480.-local.x)/760.,tiny),
                               (215.+local.y)/440.,.5+local.z/456.);
            let valid=distance(out.range.yzw,fine);
            if valid<.021 {out.range=vec4<f32>(out.range.x,fine);}
        }
        let offset=watch_fixation(model,id,pose[5].y,pose[4].y,pose[4].z);
        out.snow=vec4<f32>(offset,.25,0.);
    }
    if resident && tailoring==73u {out.nscale=pose[4].y;}
    if tailoring==16u && v.uv.x>255. {
        let yaw=(floor(v.uv.x/256.)-1.)*(6.283185307/191.)-3.14159265;
        let x=floor(v.uv.y)*(2./511.)-1.;
        let radius=sqrt(max(0.,1.-x*x));
        let tangent=vec3<f32>(x,radius*cos(yaw),radius*sin(yaw));
        out.range=vec4<f32>(0.,normalize((model*vec4<f32>(qrot(pose[a],tangent),0.)).xyz));
        out.uv=vec2<f32>(v.uv.x%256.,fract(v.uv.y));
    }
    // Preserve the ordinary material byte. Only the staged local guest
    // carries a non-zero wardrobe tag. The cast keeps its tailored surfaces.
    let wardrobe=select(0u,1u+(u32(v.mat.y)>>15u),pose[6].x<0. && !resident);
    out.piece = ((v.cloth >> 24u) & 0x3fu) | (((v.cloth >> 30u) & 1u) << 8u)
        | (tailoring<<9u) | (wardrobe<<16u);
    // The tail texture repeats back on itself. Follow the skeleton from
    // the base to the very last joint for a continuous silver tip.
    if wardrobe==4u || wardrobe==5u {
        let pair=vec2<f32>(v.bones.xy);
        let root=select(19.,29.,wardrobe==4u);
        let len=select(4.,6.,wardrobe==4u);
        let grain=clamp((pair-vec2<f32>(root))/len,vec2<f32>(0.),vec2<f32>(1.));
        out.range.y=dot(grain,v.w.xy);
    }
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
    if (u.night.w > 0.5) {
        o.colour = gw_material(in, textureSampleGrad(tex, samp, (fract(in.uv*4.)*512.+vec2<f32>(512.,0.))/vec2<f32>(4096.,8192.), dpdx(in.uv)*vec2<f32>(0.5,0.25), dpdy(in.uv)*vec2<f32>(0.5,0.25)));
        return o;
    }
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
    return actor_colour(in, ff, false);
}

// The Watch draws opaque cutouts here, after the fade and refract
// cases have been separated. Pigment coverage goes to a spare channel
// on the resolved colour target. The ordinary client never calls this.
@fragment
fn fs_keeper(in: VertexOut, @builtin(front_facing) ff: bool) -> @location(0) vec4<f32> {
    return actor_colour(in, ff, true);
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

// Hair Studio 86 rest-frame calibration for the sixty-four cuts.
const LUCENT_SHAPE=array<vec4<f32>,64>(
    vec4<f32>(-0.46965, 2.11013, -0.67270,0.72557),
    vec4<f32>(-0.86904, 2.84516, -1.32196,1.13397),
    vec4<f32>(-1.00143, 3.03072, -1.40818,1.21169),
    vec4<f32>(-0.70784, 2.54556, -0.95159,1.01689),
    vec4<f32>(0.,0.,0.,1.144),
    vec4<f32>(0.,0.,0.,0.99478),
    vec4<f32>(-0.59979, 2.35417, 0.29283,1.2726),
    vec4<f32>(-0.87358, 2.71740, -1.19142,1.11073),
    vec4<f32>(-1.18966, 3.50362, -1.04737,1.10706),
    vec4<f32>(-0.53458, 1.87136, -0.50307,0.85627),
    vec4<f32>(-0.51026, 2.08498, -0.45829,1.176),
    vec4<f32>(-0.75529, 2.75384, -0.49085,1.19554),
    vec4<f32>(-0.82001, 3.00959, -0.57058,1.26133),
    vec4<f32>(-0.85491, 2.69081, -0.71323,1.10451),
    vec4<f32>(0.,0.,0.,1.07671),
    vec4<f32>(-0.72924, 2.62170, -0.51685,1.12172),
    vec4<f32>(-0.14785, 1.58348, -1.01760,0.7203),
    vec4<f32>(-0.14681, 1.58780, -1.04639,0.73095),
    vec4<f32>(-0.44938, 2.31267, -1.52409,1.04),
    vec4<f32>(0.,0.,0.,0.95333),
    vec4<f32>(-0.26000, 1.42700, -0.84900,1.13143),
    vec4<f32>(-0.35175, 1.79103, -1.50056,1.23612),
    vec4<f32>(-0.45938, 2.11863, -1.29307,0.9328),
    vec4<f32>(-0.41057, 1.94303, -0.18941,1.22237),
    vec4<f32>(-0.01559, 1.45229, -1.69215,0.82667),
    vec4<f32>(-0.05368, 1.85957, -2.39978,1.11615),
    vec4<f32>(0.07900, 1.35741, -1.55845,0.71748),
    vec4<f32>(0.03670, 1.46904, -1.82821,0.82882),
    vec4<f32>(0.04215, 1.34419, -1.72216,0.83694),
    vec4<f32>(0.08073, 1.05721, -1.33497,0.7094),
    vec4<f32>(-0.00886, 1.29422, -1.50797,0.92444),
    vec4<f32>(-0.16637, 1.77485, -2.27392,1.17078),
    vec4<f32>(-0.90319, 3.15040, -0.78917,0.5616),
    vec4<f32>(-0.69537, 2.78735, -0.66972,1.05195),
    vec4<f32>(-0.70600, 2.81751, -0.68934,0.99798),
    vec4<f32>(-0.72440, 2.85632, -0.79115,0.77545),
    vec4<f32>(-0.90319, 3.15040, -0.78917,1.0719),
    vec4<f32>(-0.68476, 2.77428, -0.65873,1.02831),
    vec4<f32>(-0.70600, 2.81751, -0.68934,0.99895),
    vec4<f32>(-0.72440, 2.85632, -0.79115,0.77748),
    vec4<f32>(-1.03721, 3.24868, -0.74813,1.10265),
    vec4<f32>(-1.03165, 3.05009, -0.70681,1.17421),
    vec4<f32>(-1.38787, 3.82799, -0.90927,1.15886),
    vec4<f32>(-1.09225, 3.51155, -0.66303,0.89052),
    vec4<f32>(-1.03721, 3.24868, -0.74813,0.74049),
    vec4<f32>(-1.03165, 3.05009, -0.70681,1.218),
    vec4<f32>(-1.38787, 3.82799, -0.90927,1.19563),
    vec4<f32>(-1.09225, 3.51155, -0.66303,1.06874),
    vec4<f32>(-0.40613, 2.28396, -0.74630,1.19482),
    vec4<f32>(-0.43857, 2.16980, -0.86272,1.17211),
    vec4<f32>(-0.60969, 2.53979, -1.01990,0.93964),
    vec4<f32>(-0.40334, 2.19491, -0.59765,0.93867),
    vec4<f32>(-0.42811, 2.23202, -0.73806,1.04762),
    vec4<f32>(-0.36433, 1.94711, -0.72800,1.10122),
    vec4<f32>(-0.36249, 2.00804, -0.65615,0.97214),
    vec4<f32>(-0.44069, 2.21150, -0.77463,1.1297),
    vec4<f32>(-0.06571, 1.43470, -0.36813,1.29412),
    vec4<f32>(-0.10280, 1.76617, -0.36949,1.27536),
    vec4<f32>(-0.10153, 1.49275, -0.35010,1.39683),
    vec4<f32>(-0.09118, 1.73074, -0.36829,1.31343),
    vec4<f32>(-0.12874, 1.45972, -0.44041,1.29412),
    vec4<f32>(-0.05749, 1.56417, -0.38404,1.4),
    vec4<f32>(-0.06058, 1.53007, -0.39828,1.33333),
    vec4<f32>(-0.08131, 1.55452, -0.41042,1.33333)
);
// This coordinate remains fixed to the head when the character tips or
// turns. Folded cards share the same physical fall, not the same UV ramp.
fn lucent_sweep(p:vec3<f32>,grey:f32,id:u32)->vec4<f32>{
    let shape=LUCENT_SHAPE[id];
    let width=abs(p.z-.5);
    let travel=shape.x+p.x*shape.y+(p.y-.5)*shape.z;
    let bow=.036*sin(10.*width+2.*p.y)+.016*cos(23.*width-5.*p.y);
    let level=clamp(travel+bow+(grey-.5)*.272,0.,1.);
    let short=(id>=32u&&id<48u)||id>=56u;
    let bend=select(smoothstep(.263,.934,level),smoothstep(.39,.988,level),short);
    let sage=vec3<f32>(.171,.286,.491);
    let sapphire=vec3<f32>(.184,.318,.538);
    let root=mix(sage,sapphire,0.5+0.5*cos(f32(id)*2.244));
    let end=select(vec3<f32>(.849,.926,.995),vec3<f32>(.697,.823,.946),short);
    let col=mix(root,end,bend);
    let k=dot(col,vec3<f32>(.299,.587,.114));
    let t=clamp((2.*grey-1.)*(1.+1.11*pow(max(0.,k),1.5)),-1.,1.);
    let dark=exp(min(0.,t)*(1.25+.85*k));
    let light=max(0.,t);
    let white=(.22+.23*(1.-k))*(1.-.7*k);
    let mx=max(max(col.r,col.g),col.b);
    let sat=(mx-min(min(col.r,col.g),col.b))/max(.0001,mx);
    let body=1.-.15*k*(1.-min(1.,3.*sat));
    let rgb=shape.w*(col*body*dark*(1.+light*(.45-.3*k))+(1.-col)*light*white);
    let soft=min(rgb,vec3<f32>(.88))+.12*tanh(max(vec3<f32>(0.),rgb-.88)/.12);
    return vec4<f32>(pow(max(vec3<f32>(0.),soft),vec3<f32>(2.2)),bend);
}

// Pre-light lid coverage uses the fitted orbital coordinates. Cut the
// independent light first so it never shines through the sleeping lid.
fn eyelid(in:VertexOut)->vec2<f32>{
    if in.range.x<=0.001 || (in.nscale>=1.997 && in.nscale<3.21) || !on_face(in) {return vec2<f32>(0.);}
    let field=textureSampleLevel(lucent_detail,samp,in.uv,0.);
    let cover=smoothstep(0.028,0.391,field.g-1.12*field.r)*field.g;
    let frac=clamp(2.*field.r/max(0.002,field.g),0.,1.);
    let upper=0.806*in.range.x;
    let lower=1.-0.233*in.range.x;
    let radius=min(frac-upper,lower-frac);
    let seam=0.;
    let top=smoothstep(0.,0.261,frac);
    let weight=clamp((1.-smoothstep(-0.063,0.013,radius))+0.731*seam,0.,1.);
    let shade=mix(0.253+0.289*top,0.082,seam);
    return vec2<f32>(weight*cover*smoothstep(0.0,0.113,in.range.x),shade);
}
fn actor_colour(original: VertexOut, ff: bool, emit_mask: bool) -> vec4<f32> {
    var in=original;
    let span0=max(length(dpdx(original.uv)),length(dpdy(original.uv)));
    if on_face(in) && in.nscale>=1.997 && in.nscale<3.21 {
        let id=(u32(round(in.tsl.y))>>18u)&7u;
        in.uv=watch_pigment(in.uv,in.snow.xy,id,in.range.w,span0);
        in.snow=vec4<f32>(0.,0.,.25,0.);
    }
    let wx=dpdx(in.world);
    let wy=dpdy(in.world);
    let gx=dpdx(in.uv);
    let gy=dpdy(in.uv);
    let span=max(length(gx),length(gy));
    let scale=select(1.0,min(1.0,0.006/max(0.000001,span)),on_face(in));
    let regular=textureSample(tex,samp,in.uv);
    let limited=textureSampleGrad(tex,samp,in.uv,gx*scale,gy*scale);
    var texel=mix(regular,limited,smoothstep(0.014,0.035,span)*select(0.0,1.0,on_face(in)));
    let word=u32(round(max(0.,in.tsl.y)));
    let kind=(word>>18u)&7u;
    let dye_id=(((kind+7u)&7u)*8u)+((word>>21u)&7u);
    let tip_lod=clamp(log2(max(1.,680.*span)),0.,3.);
    if on_face(in) && in.tsl.x>0. && ((word>>15u)&7u)==4u && kind!=0u {
        let fibre=textureSampleLevel(fibre_axis,samp,in.uv,tip_lod);
        let shape=LUCENT_SHAPE[dye_id];
        if fibre.a>0.03 && shape.y>0. {
            let tone=lucent_sweep(in.range.yzw,fibre.b,dye_id);
            texel=vec4<f32>(mix(texel.rgb,tone.rgb,0.954*smoothstep(0.18,0.86,fibre.a)),texel.a);
        }
    }
    let lock=on_face(in) && in.nscale<0.;
    let fitted=on_face(in) && in.nscale>=3.99 && in.nscale<132.;
    let index=floor((in.nscale-3.68)*.5);
    let along=clamp(in.nscale-4.-2.*index,0.,1.);
    let across=clamp(in.color.b,0.,1.);
    let along_px=fwidth(in.nscale);
    let across_px=fwidth(in.color.b);
    let family=floor(index/12.);
    let lock_dir=wx*dpdy(in.color.b)-wy*dpdx(in.color.b);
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
        let glint=.135*fine+.09*split+.30*soft-.204+.115*sin(ph);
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

    if (texel.a < 0.3) {
        discard;
    }
    if (u.modes.w > 0.5) {
        return debug_piece(in, ff);
    }
    // Vertex alpha carries the model colour alpha (0x80 = 1.0).
    let alpha = clamp(in.color.a * 2.0, 0.0, 1.0);
    if (u.sun.w > 0.5) {
        let lid=eyelid(in);
        let closed=pow(vec3<f32>(0.997,0.921,1.04)*lid.y,vec3<f32>(2.2));
        // The head-space lid is drawn after the iris and its glass reflection.
        var radiant=0.;
        let rgb=tk_colour(in,texel,lit_actor(in,texel,ff).rgb,ff,lid.x,&radiant);
        return vec4<f32>(rgb,select(alpha,1.-clamp(radiant,0.,.94),emit_mask));
    }
    let s = soft_skin(in, texel);
    let diffuse = wrap_ndl(actor_ndl(in, ff, normalize(-u.light.xyz), fill_of(in, texel)), s);
    let lit = texel.rgb * (u.light.w + (1.0 - u.light.w) * diffuse) * in.tint * warm(diffuse, s);
    return vec4<f32>(shade(in, vec4<f32>(lit, 1.0)).rgb, alpha);
}

// A faded actor's offscreen pass (FUN_1002b6e0 with FUN_1001d240 on): drawn opaque, alpha test only (ALPHAREF 0x45,
// TFACTOR alpha fixed 0x80), into a target cleared to 0; render_faded then blends it as one quad.
@fragment
fn fs_actor_solid(in: VertexOut, @builtin(front_facing) ff: bool) -> @location(0) vec4<f32> {
    let c = actor_colour(in, ff, false);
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
    var d = in.range.x;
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
    if (tree_on(64u) && n.y < -0.6 && fol_kind(in) == 0u && in.range.x < 26.0) {
        rgb = ron_floor(rgb, in.world, to_gamma(t.rgb), in.range.x, -n.y);
    } else if (tree_on(64u) && slot == 0u && fol_kind(in) == 1u && in.range.x < 63.0) {
        rgb = mix(rgb, ron_tree(rgb, in, t), 1.0 - smoothstep(38.0, 63.0, in.range.x));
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
    if (tree_on(64u) && n.y < -0.6 && in.range.x < 26.0) {
        rgb = ron_floor(rgb, in.world, to_gamma(t0.rgb), in.range.x, -n.y);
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
fn lit_actor(in: VertexOut, t: vec4<f32>, ff: bool) -> vec4<f32> {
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
    var ndl = wrap_ndl(actor_ndl(in, ff, -sun, fill_of(in, t)), s);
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
    let mf = in.color.r * 255.0 / 128.0;
    let cloth = in.color.g > 0.5;
    let ga = select(min(floor(amb * 255.0 * mf) / 255.0, vec3<f32>(1.0)), amb, cloth);
    let em = select(0.0, max(mf - 1.5, 0.0), cloth);
    let lit = clamp((ga + 0.5 * mf * (color * ndl + in.point)) * in.tint * warm(ndl, s) + em, vec3<f32>(0.0), vec3<f32>(1.0));
    var rgb = clamp(to_gamma(t.rgb) * lit * 2.0, vec3<f32>(0.0), vec3<f32>(1.0));
    rgb = mud_coat(rgb, lit, normalize(in.normal), in.uv, in.snow.y, fract(in.snow.w) / 0.999);
    rgb = bark_shed(rgb, to_gamma(t.rgb), lit, in.uv, (fract(in.snow.z) - 0.25) * 2.0);
    rgb = rgb + vein_glow(to_gamma(t.rgb), in.uv, floor(in.snow.z) / 1000.0);
    rgb = rgb + ready_glow(to_gamma(t.rgb), in.uv, floor(in.snow.w) / 1000.0);
    rgb = snow_dust(rgb, lit, normalize(in.normal), in.uv, in.snow.x);
    if (u.night.w > 0.5) {
        let n=normalize(in.normal);
        let lamp=gw_lamps(in.world,n);
        let in_house=1.-smoothstep(3.9,5.6,length(vec2<f32>(abs(in.world.x)-27.261,in.world.z+26.)));
        let blue=exp(-0.031*dot(in.world.xz,in.world.xz))*(1.-0.48*u.slot_scale[34].x);
        let tide=0.218+0.768*u.night.z+0.301*u.night.x;
        let gold=vec3<f32>(0.561,0.324,0.17)*in_house*tide;
        let pool=vec3<f32>(0.172,0.437,0.671)*blue*(0.22+0.78*u.night.z);
        let highlight=(vec3<f32>(1.)-rgb)*(0.12+0.963*rgb);
        // Let the luminous floor and the central glass fill the shadows under
        // the brow and across armour when walking the twelve stations.
        var starlight=vec3<f32>(0.);
        if(in.world.z < -400.){
            let to_star=vec3<f32>(0.,-6.836,-630.)-in.world;
            let key=max(0.,dot(n,normalize(to_star)));
            let sky=clamp(0.58-0.42*n.y,0.,1.);
            starlight=vec3<f32>(0.316,0.455,0.682)*(0.47+0.33*sky+key*0.55);
        }
        rgb+=(lamp+gold+pool+starlight)*highlight;
        rgb=gw_person(in,rgb,n);
    }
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
    if u.night.w>0.5 {
        // Reconstruct a direction directly from the orthogonal view rows.
        // Unprojecting a point at 20,000 yalms lost the small changes of
        // bearing between frames, especially on the long portrait lens.
        let rows=transpose(u.view_proj);
        let x=rows[0].xyz;
        let y=rows[1].xyz;
        let direction=rows[3].xyz+x*(in.ndc.x/dot(x,x))+y*(in.ndc.y/dot(y,y));
        return vec4<f32>(gw_sky(normalize(direction)),1.);
    }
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

// ---- Timeless XI (dev, `/look` Timekeeper): the "Ash & crystal" look as a filter over any model and gear ----
// (claude/new_race.md v13, restrained: the glow lives in the eyes, the Ink markings, the hair's ends, the edges, the
// hands and the feet and shins; the gear is never changed, only its bare skin and a light spectral tint.)

const TK_ASH = vec3<f32>(168.0, 168.0, 176.0) / 255.0;
const TK_CRYSTAL = vec3<f32>(170.0, 222.0, 255.0) / 255.0;
const TK_PALE = vec3<f32>(196.0, 214.0, 236.0) / 255.0;
const TK_WARM = vec3<f32>(255.0, 214.0, 160.0) / 255.0;

fn tk_luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.299, 0.587, 0.114));
}

// The output's colour space and back: gamma when the target is not sRGB (fog.z 1), linear otherwise.
fn tk_to_g(c: vec3<f32>) -> vec3<f32> {
    return select(pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2)), c, u.fog.z > 0.5);
}
fn tk_from_g(c: vec3<f32>) -> vec3<f32> {
    return select(pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2)), c, u.fog.z > 0.5);
}

fn tk_screen(g: vec3<f32>, a: vec3<f32>) -> vec3<f32> {
    let c = clamp(a, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec3<f32>(1.0) - (vec3<f32>(1.0) - clamp(g, vec3<f32>(0.0), vec3<f32>(1.0))) * (vec3<f32>(1.0) - c);
}

fn galka_coat(rgb:vec3<f32>,p:vec3<f32>,dx:vec3<f32>,dy:vec3<f32>,mask:f32,coat_style:f32)->vec3<f32>{
    let t=clamp(p,vec3<f32>(0.01),vec3<f32>(0.99));
    // As a lock turns across the rear, carry the profile along the
    // transverse axis. Otherwise the raised crest projects to one line.
    let width=abs(t.z-.5)*456.;
    let wrap=select(0.,1.,coat_style==3.)*smoothstep(60.,143.,t.y*440.-215.)*smoothstep(55.,135.,240.-t.x*400.);
    let shift=vec2<f32>(-0.39/440.,-0.63/400.)*wrap*min(width,124.);
    // At the flared tips depth varies very little. Carry the flow across
    // the width of each ear and include the slope in the mip gradients.
    let style=coat_style;
    let flare=select(0.,1.,style==1. || style==2. || style==4.);
    let slope=select(select(-.28,.34,style==4.),.61,style==2.);
    let excess=max(0.,width-95.);
    let blend=min(1.,excess/42.);
    let stretch=flare*vec2<f32>(.53/440.,slope/400.);
    let arc=stretch*(excess-21.*blend)*blend;
    let du=stretch*blend*sign(t.z-.5)*456.;
    let profile=textureSampleGrad(fibre_axis,samp,clamp(t.yx+shift+arc,vec2<f32>(.01),vec2<f32>(.99)),dx.yx+du*dx.z,dy.yx+du*dy.z).r;
    // The lower coat curls toward the neck after clearing the jaw.
    // Bend the field across both halves with a continuous centreline.
    let low=smoothstep(.31,.79,t.x);
    let rear=smoothstep(.47,.77,t.y);
    let edge=smoothstep(.06,.34,abs(t.z-.5));
    let bow=low*low*rear*sign(t.z-.5)*edge;
    let flow=t.zx+bow*vec2<f32>(.050,-.016);
    let ends=textureSampleGrad(fibre_axis,samp,flow,dx.zx,dy.zx).gb;
    let crown=textureSampleGrad(fibre_axis,samp,t.zy,dx.zy,dy.zy).a;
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
    let crest=select(0.,1.,coat_style==3.)*smoothstep(89.,126.,h)*smoothstep(10.,55.,d);
    let top=smoothstep(126.,211.,h-0.30*width-0.12*abs(d));
    let usual=mix(mix(mix(ends.y,ends.x,front),profile,side),crown,top);
    let back=smoothstep(70.,145.,d)*(1.-smoothstep(15.,105.,width));
    let join=smoothstep(87.,148.,h+width*.35+(ends.y-.5)*25.);
    let tuft=mix(profile,ends.y,0.34*back);
    let plate=mix(usual,tuft,crest*mix(1.,join,back));
    let f=(plate-0.502)*mask;
    // Match a projecting lock to the underlying head at its physical
    // location. Its source UV can point all the way back to the crown.
    var dyed=rgb;
    let lum=dot(dyed,vec3<f32>(0.30,0.59,0.11));
    let shine=vec3<f32>(0.015)*max(0.,f)*(1.-smoothstep(0.03,0.27,lum));
    // A long saddle shadow under the crest and a softer one below the chin.
    let root=h+0.0018*(d+24.)*(d+24.)-.09*d+f*17.;
    let cap=1.-smoothstep(53.,109.,root);
    let fall=1.-smoothstep(-84.,48.,h+f*12.);
    let recess=exp2(-pow(abs(root-62.)/22.,2.))*side;
    let winter=0.0;
    let fold=wrap*exp2(-pow(abs(h+width*.26+f*10.-126.)/14.,2.));
    // Gentle contact shadow below each cheek fan. The silhouette and
    // strand field move together because both are in the head rest frame.
    let mantle=side*(1.-smoothstep(50.,122.,d))*smoothstep(58.,108.,width);
    let parting=abs(h-25.+.18*d+.002*d*d+9.*f);
    let overlap=mantle*exp2(-pow(parting/20.,2.));
    let under=fan*(1.-smoothstep(-17.,50.,h+f*19.));
    let shade=(fold*.55+cap*(.36+2.66*winter)+fall*(.29+.12*winter)
            +recess*.54+.18*overlap+.14*under)*mask;
    // Keep highlight detail in the pale dyes and preserve the ink-dark base.
    let gain=mix(2.58,1.84,smoothstep(.25,.8,lum)*smoothstep(-.08,.22,f));
    return max(vec3<f32>(0.),dyed*exp2(gain*f-shade)+shine);
}

// Skin lit from within. The rest frame is the same one used for strand flow.
// Fits are the height and lateral offset of the cheek, width and scale.
// Millimetres keep the glow still when a Keeper turns to greet a visitor.
const OPAL_CHEEK=array<vec4<f32>,8>(
    vec4<f32>(16.,46.,31.,1.12),vec4<f32>(16.,39.,28.,1.),
    vec4<f32>(25.,44.,33.,1.16),vec4<f32>(77.,37.,27.,1.),
    vec4<f32>(75.,88.,52.,1.94),vec4<f32>(75.,88.,52.,1.94),
    vec4<f32>(14.,40.,29.,1.05),vec4<f32>(63.,63.,43.,1.48)
);
// The tall crystal in the upper glass and the one over the green share a
// narrow vertical highlight. Follow their bearing in the viewer's frame.
// Coordinates in this shader are game-space, with Y pointing down.
fn watch_vector(world:vec3<f32>)->vec3<f32>{
    return select(vec3<f32>(0.,-8.87,0.),vec3<f32>(0.,-6.836,-630.),world.z < -300.)-world;
}

// Position and half extents of the eye opening, in millimetres measured
// in the quantized rest space of the head. One row per loaded style.
const LUCENT_LID=array<vec4<f32>,64>(
    vec4<f32>(30.627,41.581,13.943,5.478),
    vec4<f32>(30.644,40.921,13.848,6.120),
    vec4<f32>(30.571,39.997,13.810,5.352),
    vec4<f32>(30.814,40.761,14.016,7.630),
    vec4<f32>(30.520,48.547,13.913,4.612),
    vec4<f32>(30.500,47.842,13.933,5.296),
    vec4<f32>(30.527,48.663,13.980,4.670),
    vec4<f32>(30.688,40.830,13.773,4.577),
    vec4<f32>(28.997,40.000,12.294,6.807),
    vec4<f32>(30.474,43.141,13.798,5.291),
    vec4<f32>(30.524,43.915,13.909,6.081),
    vec4<f32>(28.901,40.104,12.372,6.851),
    vec4<f32>(28.942,43.191,12.316,5.338),
    vec4<f32>(28.641,43.121,12.105,5.346),
    vec4<f32>(30.524,43.140,13.834,5.375),
    vec4<f32>(30.491,40.799,13.942,7.674),
    vec4<f32>(32.351,53.984,15.575,6.833),
    vec4<f32>(34.126,53.426,13.973,6.160),
    vec4<f32>(34.067,53.325,13.907,6.140),
    vec4<f32>(34.208,53.419,14.002,6.164),
    vec4<f32>(32.274,53.333,15.641,4.599),
    vec4<f32>(32.252,54.058,15.689,5.397),
    vec4<f32>(32.486,51.029,12.355,6.884),
    vec4<f32>(32.429,53.331,15.606,4.688),
    vec4<f32>(30.465,99.608,13.947,6.899),
    vec4<f32>(30.533,98.737,13.878,6.167),
    vec4<f32>(32.286,100.477,15.674,6.168),
    vec4<f32>(30.717,98.044,14.143,7.038),
    vec4<f32>(30.448,98.856,13.959,7.635),
    vec4<f32>(32.305,101.184,15.726,5.465),
    vec4<f32>(32.311,100.429,15.713,6.117),
    vec4<f32>(32.238,100.496,15.658,6.159),
    vec4<f32>(62.799,98.727,17.618,20.521),
    vec4<f32>(62.799,98.727,17.618,20.521),
    vec4<f32>(62.885,98.758,17.554,20.490),
    vec4<f32>(62.799,98.727,17.618,20.521),
    vec4<f32>(62.799,98.727,17.618,20.521),
    vec4<f32>(62.799,98.727,17.618,20.521),
    vec4<f32>(62.885,98.758,17.554,20.490),
    vec4<f32>(62.799,98.727,17.618,20.521),
    vec4<f32>(62.799,98.727,17.618,20.521),
    vec4<f32>(61.101,100.133,19.249,19.133),
    vec4<f32>(61.036,98.758,19.314,20.490),
    vec4<f32>(61.012,98.727,19.346,20.521),
    vec4<f32>(62.799,98.727,17.618,20.521),
    vec4<f32>(61.101,100.133,19.249,19.133),
    vec4<f32>(61.036,98.758,19.314,20.490),
    vec4<f32>(61.012,98.727,19.346,20.521),
    vec4<f32>(30.591,40.056,13.757,8.403),
    vec4<f32>(30.546,40.002,13.773,8.464),
    vec4<f32>(30.588,39.998,13.752,8.408),
    vec4<f32>(30.579,40.059,13.804,8.390),
    vec4<f32>(30.513,39.222,13.953,6.255),
    vec4<f32>(30.636,39.272,13.776,7.627),
    vec4<f32>(30.563,40.069,13.781,8.403),
    vec4<f32>(30.554,39.254,13.794,7.639),
    vec4<f32>(43.146,79.987,15.715,6.187),
    vec4<f32>(43.132,80.808,15.720,6.867),
    vec4<f32>(43.112,79.925,15.734,6.176),
    vec4<f32>(43.062,79.983,15.700,6.121),
    vec4<f32>(43.093,79.924,15.702,6.182),
    vec4<f32>(43.062,80.791,15.733,6.814),
    vec4<f32>(43.126,79.216,15.713,5.365),
    vec4<f32>(43.147,80.760,15.689,6.826),
);

// Lay a soft moving fold over the whole opening. The old lid was limited
// to the eye island, leaving a *second* lash in its original open position.
// The high and low lids meet in the same curve across UV and part seams.
fn closed_lid(c:vec3<f32>,albedo:vec3<f32>,rest:vec3<f32>,v:vec3<f32>,n:vec3<f32>,
              gaze:vec4<f32>,hair:f32,race:u32,style:u32,amount:f32,hall:bool)->vec3<f32>{
    if amount<0.001 {return c;}
    let fit=LUCENT_LID[(race-1u)*8u+style-1u];
    if fit.z<=0. {return c;}
    let taru=race==5u||race==6u;
    let h=select(240.-400.*rest.x,480.-760.*rest.x,taru);
    let d=215.-440.*rest.y;
    let w=abs(rest.z-0.5)*456.;
    let x=(w-fit.x)/fit.z;
    let y=(fit.y-h)/fit.w;
    let outward=select(0.22,-0.039,race==4u);
    let tilt=select(outward,0.024,taru);
    let oriel=(race==4u && style==4u);
    let t=y+x*select(tilt,.067,oriel);
    let span=abs(x);
    let corner=smoothstep(0.69,1.14,span);
    let fall=mix(0.342,0.25,select(0.,1.,taru));
    let seam=fall-0.351*x*x;
    let almond=sqrt(max(0.,1.06-x*x));
    let high=select(-0.847*almond-0.102,-0.769*almond+0.047*x*x,oriel);
    let top=mix(high,seam,amount);
    let bottom=mix(0.807*almond+0.132,seam,amount);
    let f=smoothstep(0.,0.247,amount);
    let feather=select(select(.084,.067,oriel),.053,taru);
    let roll=1.-smoothstep(top-feather,top+feather,t);
    let lower=smoothstep(bottom-feather,bottom+feather,t);
    let closed=smoothstep(0.74,0.995,amount);
    let s=(t+0.015)*0.68;
    let envelope=smoothstep(21.,47.,d)*max(gaze.b,
        (1.-smoothstep(1.01,1.45,span))*(1.-smoothstep(0.675,1.177,abs(s)+0.19*x*x)));
    let margin=max(roll,lower*smoothstep(0.22,0.76,amount));
    let cover=max(margin,closed)*f;
    let inside=1.-smoothstep(0.65,1.05,span);
    let lash=exp2(-pow(abs((t-top)/feather)*0.84,2.))*inside;
    let soft=exp2(-2.3*(t-top+0.23)*(t-top+0.23)-1.03*x*x);
    let pocket=exp2(-12.2*(t+0.789)*(t+0.789)-0.49*x*x);
    let arch=0.16*exp2(-3.11*pow(abs(t+0.127),2.));
    let relief=exp2(-1.18*t*t-0.82*x*x);
    let light=select(0.792,0.722,hall);
    let glow=light+0.031*soft-0.067*pocket-0.097*relief-0.031*(1.-abs(dot(v,n)));

    let dusk=select(vec3<f32>(1.014,0.941,1.045),vec3<f32>(0.957,0.921,1.092),hall);
    let rolloff=smoothstep(.67,1.,amount);
    let base=glow+select(0.,.051,oriel)+.011*rolloff;
    let shade=base*select(1.,0.878,race==8u||taru)*dusk;
    let lid=mix(shade,vec3<f32>(0.09,0.064,0.117),lash);
    let open=mix(c,lid,cover);
    let over=mix(open,vec3<f32>(0.084,0.069,0.105),lash*f);
    let wgt=envelope*(1.-smoothstep(0.174,0.748,hair));
    return mix(c,over,wgt);
}


// The tabletop comb lines share the exposure of the hair below them.
// Coordinates stay on an actual curved ribbon. Filter the progressively
// finer strands down to one broad sheen as the Keeper walks away.
fn silver_comb(in:VertexOut,gamma:vec3<f32>,v:vec3<f32>,n:vec3<f32>,k:f32,ff:bool)->vec3<f32>{
    let key=floor(in.uv.x);
    let u0=(fract(in.uv.x)-0.06)/0.88;
    let v0=in.uv.y;
    let seed=key*6.41371;
    let delta=dpdx(in.world)*dpdy(in.uv.x)-dpdy(in.world)*dpdx(in.uv.x);
    let tangent=normalize(in.range.yzw+vec3<f32>(0.00001));
    let facing=abs(dot(n,v));
    let x=u0+0.032*cos(seed+v0*4.13)+0.017*cos(v0*8.2-seed+u0);
    let width=fwidth(x);
    let tuft=cos(x*16.8+seed*3.0)*0.68+0.41*cos(29.02*x+v0*2.71+key);
    let soft=0.5*cos(71.71*x+1.7*key)+0.43*sin(92.31*x+0.8*seed);
    let fibre=sin(128.2*x+0.41*key)+0.73*cos(179.4*x+2.13*seed);
    let yarn=0.132*tuft*(1.-smoothstep(0.09,0.221,width))
         +0.179*soft*(1.-smoothstep(0.018,0.083,width))
         +0.096*fibre*(1.-smoothstep(0.006,0.033,width));
    let softening=0.5-0.5*cos(6.2831853*u0);
    let cut=0.71+0.26*sin(key*4.118)+0.12*yarn;
    let kind=(u32(round(in.tsl.y))>>18u)&7u;
    let short=kind==5u||kind==6u;
    let bow=select(0.,0.13,short);
    let tip=smoothstep(0.086+bow,1.03,v0+0.031*yarn+0.037*cos(3.1*seed));
    let roots=mix(vec3<f32>(0.202,0.311,0.504),vec3<f32>(0.136,0.228,0.43),0.42+0.3*cos(seed));
    let shade=mix(roots,vec3<f32>(0.801,0.861,0.927),tip);
    let texture=exp2(0.067*sin(5.147*key)+yarn+0.129*(softening-0.66));
    let response=clamp(tk_luma(gamma)/0.616,0.71,1.21);
    let silver=shade*(0.485+0.515*response)*texture;
    let pulse=smoothstep(0.73,1.49,k);
    let ray=watch_vector(in.world);
    let light=ray*inverseSqrt(0.01+dot(ray,ray));
    let a=normalize(vec3<f32>(0.38,-0.62,0.47));
    let shift=0.053+0.13*tip+0.09*yarn;
    let slope=abs(dot(tangent,normalize(v+a*0.91)))-shift;
    let spec=exp2(-26.*slope*slope)*(0.47+0.53*facing);
    let half_dir=v+light;
    let aniso=abs(dot(tangent,half_dir))*inverseSqrt(0.001+dot(half_dir,half_dir));
    let angle=0.184+0.116*sin(1.184*u.night.y+1.66*v0);
    let glass=exp2(-49.*(aniso-angle)*(aniso-angle))*cut/(1.+0.006*dot(ray,ray));
    let f=tip*tip*min(0.488,0.302*k);
    let shine=vec3<f32>(0.096,0.136,0.188)*spec
             +vec3<f32>(0.124,0.229,0.369)*(glass*(0.65+1.14*pulse))
             +vec3<f32>(0.796,0.932,1.)*f;
    return tk_screen(silver,shine);
}


fn cornea(g:vec3<f32>,optic:vec4<f32>,field:vec4<f32>,paint:vec3<f32>,side:f32,
          world:vec3<f32>,v:vec3<f32>,race:u32,lid:f32,k:f32,footprint:f32)->vec3<f32>{
    let small=race==5u||race==6u;
    let signed=select(-1.,1.,side>0.5);
    let raw=(optic.rg/max(0.012,optic.b)*255.-vec2<f32>(128.))/40.;
    let p=vec2<f32>(raw.x*signed,raw.y);
    let r=length(p);
    let globe=smoothstep(0.173,0.781,optic.b)*smoothstep(0.061,0.964,field.g-field.r*0.62);
    let open=(1.-lid)*globe;
    let y=field.r*2./max(field.g,0.012);
    let arc=smoothstep(-0.26,0.472,y)*(1.-smoothstep(0.685,1.265,y));
    let ivory=smoothstep(0.993,1.118,r)*(1.-smoothstep(1.77,2.54,r));
    let rush=smoothstep(0.8,1.46,k);
    let under=vec3<f32>(0.249,0.231,0.273)+vec3<f32>(0.471,0.502,0.556)*arc;
    let corner=smoothstep(1.163,1.87,-raw.x)*smoothstep(0.17,0.74,y);
    let pearl=mix(under,under*vec3<f32>(1.072,0.941,0.928),corner);
    var c=mix(g,pearl,ivory*select(0.86,0.,small));
    // Preserve the painter's radial structure through bright and dim
    // illuminants, including the gold inner rim and the Mithra pupil.
    let ice=(1.-smoothstep(0.87,1.096,r))*smoothstep(0.025,0.39,tk_luma(paint));
    let pigment=paint*vec3<f32>(0.963,1.018,1.07);
    c=mix(c,pigment,0.52*ice);
    let light=watch_vector(world);
    let hall=world.z < -300.;
    let falloff=1./(1.+0.004*dot(light,light));
    let lv=light*inverseSqrt(0.01+dot(light,light));
    let right=vec3<f32>(-v.z,0.,v.x)/max(0.01,length(v.xz));
    let down=cross(right,v);
    let bearing=vec2<f32>(dot(right,lv),dot(down,lv));
    let elevation=vec2<f32>(-0.253,-0.317);
    let high=elevation+0.094*vec2<f32>(sin(1.33*v.x+v.z),v.y);
    let refract_at=bearing*0.464+vec2<f32>(0.016,-0.167);
    let sharp=1.-smoothstep(0.013,0.073,footprint);
    let pulse_strength=(0.47+0.53*rush);
    let glitter=0.78+0.22*sin(1.184*u.night.y+world.x*0.17);
    let strength=select(0.311,1.,hall)*falloff*pulse_strength*glitter;
    // Narrow kite with a dispersed edge, reflected behind the window light.
    let pane=p-refract_at;
    let kite=abs(pane.x+pane.y*0.097)*13.+abs(pane.y)*5.81;
    let ghost=(1.-smoothstep(0.29,1.34,kite))+0.41*exp2(-1.27*kite*kite);
    let w=(p-high)*vec2<f32>(8.72,11.7);
    let soft=exp2(-0.21*dot(w,w));
    let spot=exp2(-1.371*dot(w,w));
    let low=(p-vec2<f32>(0.349+0.071*v.x,0.465))*vec2<f32>(14.,16.);
    let pin=exp2(-1.24*dot(low,low));
    let detail=(0.119*soft+spot*0.79)*vec3<f32>(0.966,0.988,1.)+pin*vec3<f32>(0.47,0.431,0.315)
             +ghost*vec3<f32>(0.329,0.832,1.)*strength;
    let top=smoothstep(-0.031,0.231,y);
    let water=exp2(-1047.*(y-0.896)*(y-0.896))*ivory*top*select(1.,0.,small);
    c=tk_screen(c,detail*sharp*top+water*vec3<f32>(0.166,0.157,0.162));
    let arc_light=exp2(-44.*(r-.717)*(r-.717))*smoothstep(.133,.527,y);
    let blue_return=vec3<f32>(.016,.082,.126)*arc_light*(.722+.278*rush);
    c+=blue_return*select(1.,1.24,small);
    return mix(g,c,open);
}


// Small areas of reflected light lost in the colour conversion. The centre,
// tip projection and widths were measured in the local frames of the eight
// portrait heads. No displacement or expression on the visitor's face.
const WATCH_TIP=array<vec4<f32>,8>(
    vec4<f32>(37.,163.,19.3,15.5),vec4<f32>(6.,126.,9.1,8.1),
    vec4<f32>(8.,112.,8.6,7.6),vec4<f32>(19.,131.,10.4,9.8),
    vec4<f32>(78.8,100.5,7.9,7.4),vec4<f32>(66.,173.,18.41,18.2),
    vec4<f32>(66.,173.,18.41,18.2),vec4<f32>(4.,117.,9.49,7.13)
);
fn skin_depth(colour:vec3<f32>,paint:vec3<f32>,coord:vec3<f32>,n:vec3<f32>,v:vec3<f32>,
    id:u32,coverage:f32,rim:f32,lip:f32,hall:bool,expression:f32)->vec3<f32>{
    let tiny=id==5u||id==6u;
    let fur=id==0u||id==7u||tiny;
    let h=select(240.-400.*coord.x,480.-760.*coord.x,tiny);
    let d=215.-440.*coord.y;
    let w=(coord.z-.5)*456.;
    let nose=WATCH_TIP[id];
    let mouth=COURTESY_MOUTH[id];
    let strength=clamp(coverage,0.,1.)*smoothstep(.183,.475,tk_luma(paint));
    let profile=smoothstep(mouth.y-31.,mouth.y-5.,d);
    let x=w/nose.z;
    let z=abs(x);
    let y=(h-nose.x)/nose.w;
    let width=max(length(dpdx(coord)),length(dpdy(coord)));
    let nx=abs(w)/mouth.z;
    let h1=(h-mouth.x)/mouth.z;
    let edge=abs(dot(v,n));
    let N=select(-n,n,dot(v,n)>0.);
    let key=normalize(vec3<f32>(-.618,-.759,.312));
    let level=.5+.5*dot(N,key);
    let half_angle=normalize(key*.718+v);
    let spec=clamp(dot(half_angle,N),0.,1.);
    let gain=smoothstep(.42,.87,tk_luma(colour));
    let frost=vec3<f32>(.772,.902,1.);
    let champagne=vec3<f32>(.98,.828,.739);
    let cool=mix(vec3<f32>(1.,.916,.743),frost,.709*rim);
    let stroke=exp2(-1.4*x*x-.396*y*y)*profile;
    let up=exp2(-4.61*x*x-.576*(y-.825)*(y-.825))*profile;
    let dome=exp2(-3.45*x*x-5.66*(y-.109)*(y-.109))*profile;
    let crease=exp2(-13.1*(z-1.137)*(z-1.137)-4.23*(y+.812)*(y+.812))*profile;
    let wing=exp2(-5.38*(z-.981)*(z-.981)-6.13*(y+.419)*(y+.419))*profile;
    let below=exp2(-1.462*x*x-4.618*(y+1.123)*(y+1.123))*profile;
    let side=exp2(-2.71*(z-.75)*(z-.75)-.86*(y-.91)*(y-.91))*profile;
    let tip=exp2(-7.14*x*x-13.1*(y+.421)*(y+.421))*profile;
    let bridge=exp2(-2.51*x*x-.196*(y-.45)*(y-.45))*profile;
    let detail=1.-smoothstep(.027,.124,width);
    let formed=select(1.,.316,fur);
    let underside=below*.043+crease*.068+side*.032+tip*.019;
    let step=clamp((d-nose.y+nose.z*1.59)/(1.3*nose.z),0.,1.);
    let reflected=select(vec3<f32>(.903,.921,.99),vec3<f32>(.78,.901,1.),hall);
    var shaped=colour;
    // The tip, alar plane and orbital arch have different curvatures.
    // A grazing lobe on the nose should never outline the whole face.
    shaped-=vec3<f32>(.928,.994,1.)*underside*formed*gain*detail;
    shaped+=(vec3<f32>(.018,.021,.037)*up+champagne*(.024*wing+.061*dome+.023*step*bridge))*formed*detail;
    shaped+=cool*(.006+.063*pow(spec,26.))*stroke*formed*detail;
    shaped+=vec3<f32>(.025,.012,.009)*below*detail;
    // Corner shadow, the lower lip's small wet glint and a broken edge
    // along the bow. The lip map is the one for the wearer's own style.
    let below_lip=exp2(-2.327*nx*nx-34.*(h1+.432)*(h1+.432))*profile;
    let corner=exp2(-16.*(nx-1.)*(nx-1.)-31.*h1*h1)*profile;
    let lower=exp2(-4.38*nx*nx-98.*(h1+.152)*(h1+.152))*profile;
    let bow=exp2(-12.1*(nx-.264)*(nx-.264)-126.*(h1-.224)*(h1-.224))*profile;
    let philtrum=exp2(-49.*nx*nx-10.1*(h1-.532)*(h1-.532))*profile;
    let lips=clamp((lip-.139)*1.713,0.,1.);
    let end=select(1.,.39,fur);
    shaped-=vec3<f32>(.033,.041,.049)*end*(below_lip+.93*corner+.317*philtrum)*gain;
    shaped+=champagne*end*(.032*bow+.131*lower*(.492+.508*pow(spec,11.)))*lips;
    let full=exp2(-1.416*(nx-1.746)*(nx-1.746)-.793*(h1-1.271)*(h1-1.271))*profile;
    let softness=exp2(-.704*(nx-1.514)*(nx-1.514)-.457*(h1-1.71)*(h1-1.71))*profile;
    let luster=.075*pow(spec,17.)+.023*level;
    let hollow=.76*exp2(-2.18*(nx-2.25)*(nx-2.25)-1.731*(h1-.372)*(h1-.372));
    let canopy=exp2(-.942*(nx-1.375)*(nx-1.375)-1.38*(h1-2.81)*(h1-2.81))*profile;
    shaped-=vec3<f32>(.044,.038,.021)*gain*(hollow+.571*canopy);
    shaped+=reflected*full*luster*(.61+.34*expression)*end;
    shaped+=vec3<f32>(.021,.005,.003)*expression*full;
    // Fractions of a tone on the *rest* surface. Keep the grain coherent
    // through a camera move, suppress it before it can shimmer at a distance.
    let q=vec3<f32>(h,w,d);
    let faint=1.-smoothstep(.00017,.00189,width);
    let broken=cos(dot(q,vec3<f32>(2.79,1.79,1.71))+.78*cos(1.593*w-1.715*d));
    let scale=sin(dot(q,vec3<f32>(-1.57,2.17,.271))+sin(h*2.412));
    shaped+=vec3<f32>(.0054,.0048,.0042)*(broken*scale+.217*scale)*faint*softness;
    let variation=.029*(level-.51)+.017*(edge-.782);
    shaped+=vec3<f32>(1.01,1.,.983)*gain*variation*profile*(.687+full*.441)*end;
    // Preserve headroom for the little traveling reflection and colour
    // in direct sun, especially beside the white ends of Oriel's hair.
    if id==4u {
        // The throat sits behind the chin, below a soft band of shadow.
        let jaw=1.-smoothstep(-7.,12.,h);
        let below=smoothstep(-53.,-18.,h)*(1.-smoothstep(42.,87.,d));
        let shield=.366+.634*(1.-smoothstep(32.,66.,abs(w)));
        let upper=exp2(-.0116*(h-36.3)*(h-36.3)-.0047*w*w);
        let pad=exp2(-.0091*(h-21.7)*(h-21.7)-.0028*w*w);
        let behind=1.-smoothstep(37.,66.,d);
        let groove=jaw*below*shield;
        shaped-=vec3<f32>(.104,.099,.075)*groove;
        shaped-=vec3<f32>(.031,.029,.027)*upper*profile*detail;
        shaped+=vec3<f32>(.023,.024,.037)*pad*profile*detail;
        // A little transmitted warmth through the shell of the ear.
        let tip=smoothstep(81.,153.,abs(w))*smoothstep(46.,108.,h);
        shaped+=tip*vec3<f32>(.032,.021,.027);
    }
    let high=max(0.,tk_luma(shaped)-.784);
    shaped-=vec3<f32>(.917,.961,1.)*high*high/(.252+high);
    return mix(colour,shaped,strength);
}


fn opal_skin(input:vec3<f32>,t:vec3<f32>,rest:vec3<f32>,n:vec3<f32>,v:vec3<f32>,
             race:u32,k:f32,coverage:f32,hall:bool,lip:f32,beacon:vec3<f32>)->vec3<f32>{
    let fit=OPAL_CHEEK[race-1u];
    let small=race==5u||race==6u;
    let h=select(240.-400.*rest.x,480.-760.*rest.x,small);
    let d=215.-440.*rest.y;
    let w=abs(rest.z-0.5)*456.;
    let x=(w-fit.y)/fit.z;
    let y=(h-fit.x)/(fit.z*0.73);
    let face=smoothstep(18.,62.,d/fit.w);
    let cheek=exp2(-1.57*(x*x+y*y))*face;
    let plane=exp2(-0.64*x*x-0.45*y*y)*face;
    let brow=exp2(-1.42*x*x-3.45*(y-0.57)*(y-0.57))*face;
    let ear=smoothstep(62.,105.,w/fit.w)*smoothstep(-9.,68.,(h-fit.x)/fit.w+35.);
    let l=tk_luma(input);
    let paint=tk_luma(t);
    let nv=clamp(abs(dot(n,v)),0.,1.);


    let cap=select(1.,0.831,small||race==8u);
    let shade=1.-smoothstep(0.37,0.94,l);
    // Filter the light, not the features painted into the atlas. Soft
    // scattering rises through the half tones and gives way to the iris,
    // lashes, nostril, lip seam and the high end of the albedo ramp.
    let lips=lip*smoothstep(0.107,0.307,paint);
    let skin=coverage*smoothstep(0.093,0.343,paint);
    let bounce=(0.074+0.138*shade+select(0.,0.021,hall))*smoothstep(0.112,0.46,paint)*cap;
    let lum=l+(1.-l)*bounce;
    // Fit the same scattering shoulder to the strong sunset and the hall.
    // Retain a little of the illuminant in the cheek instead of tinting
    // the entire face orange. Ease into highlight rolloff with no knee.
    let shoulder=max(0.,lum-0.668);
    let quiet=lum-shoulder*shoulder/(shoulder+0.362);
    let chroma=input-vec3<f32>(l);
    let pigment=t-vec3<f32>(paint);
    let reflected=chroma-pigment;
    let illumination=mix(0.49,0.261,smoothstep(0.032,0.216,length(reflected)));
    let shadow=vec3<f32>(0.948,0.946,1.055);
    let lit=vec3<f32>(1.006,0.992,1.008);
    let undertone=mix(lit,shadow,0.14+0.71*shade);
    var colour=quiet*undertone+0.625*pigment+reflected*illumination;
    let temple=exp2(-2.87*(x-0.84)*(x-0.84)-0.82*(y-0.55)*(y-0.55))*face;
    // Warm midtones in the cheek and ear counterbalance the sky return.
    let nose=exp2(-1.73*w*w/(181.*fit.w*fit.w)-1.87*(y+0.04)*(y+0.04))*face;
    let velvet=0.74+0.26*shade;
    colour+=vec3<f32>(0.067,0.018,0.024)*(cheek+0.77*ear+0.63*nose)*cap*velvet;
    colour+=vec3<f32>(0.012,0.021,0.036)*(1.-nv)*cap;
    let skylight=normalize(vec3<f32>(-0.63,-0.71,0.32));
    let spec=max(0.,dot(n,normalize(v+skylight*0.83)));
    let silk=pow(spec,14.)*(0.12+0.88*plane);
    // Cool grazing light from the crystal, diffuse return from the gold
    // fitments below. Both lobes travel with the head rather than the camera.
    let west=dot(n,normalize(vec3<f32>(-0.904,-0.24,-0.37)));
    let scatter=smoothstep(-0.37,0.95,west)*(0.18+0.45*plane+0.78*temple)*cap;
    colour+=scatter*vec3<f32>(0.019,0.052,0.091)*shade;
    let wrap=smoothstep(-0.35,0.32,n.y)*smoothstep(-0.46,0.49,-west);
    colour+=vec3<f32>(0.044,0.024,0.007)*wrap*shade;
    colour+=vec3<f32>(0.032,0.036,0.066)*brow*shade;

    // Two depths of light in a Keeper. Work in rest-space millimetres so
    // the colour travels with the face, even through a mirrored UV seam.
    // A wide, warm return under the skin, with blue-white transmission
    // strongest where the tissue is thin. No rim along the jaw.
    let id=race&7u;
    let mouth=COURTESY_MOUTH[id];
    let span=fit.z;
    let rel=(h-mouth.x)/span;
    let lat=w/fit.y;
    let frontal=smoothstep(mouth.y-1.87*span,mouth.y-.25*span,d);
    let jaw=exp2(-1.43*(rel-.06)*(rel-.06)-2.6*(lat-1.04)*(lat-1.04))*frontal;
    let socket=exp2(-1.38*(x+.29)*(x+.29)-2.74*(y-.132)*(y-.132))*frontal;
    let throat=(1.-smoothstep(-.94,.62,rel))*(1.-smoothstep(mouth.y-.81*span,mouth.y+.03*span,d));
    let column=exp2(-3.17*(lat-.796)*(lat-.796))*throat;
    let root=exp2(-1.79*(lat-.867)*(lat-.867)-.614*(y-.29)*(y-.29))*face;
    let pad=exp2(-1.16*rel*rel-1.47*lat*lat)*frontal;
    let wing=smoothstep(1.18,1.82,lat)*(1.-smoothstep(.86,1.74,abs(y-.32)));
    let shell=min(1.,.61*wing+.93*ear);
    let helix=shell*smoothstep(1.39,select(2.24,3.39,race==3u||race==4u),lat);
    let rise=smoothstep(.786,1.46,k);
    let breath=.5+.5*cos(.97*u.night.y+3.16*f32(race)+.43*y);
    let warmth=vec3<f32>(1.,.793,.627);
    let pearl=vec3<f32>(.616,.902,1.);
    let deep=vec3<f32>(.278,.558,1.);
    let outer=vec3<f32>(.17,.728,1.);
    let pearl_white=mix(pearl,vec3<f32>(.824,.975,1.),rise);
    let depth=.44+.56*shade;
    // Low-frequency variation in the rest frame. The dermis is cooler
    // at the temples and slightly warmer over the thicker cheek plane.
    // Keep the minute colour variation still through a walk or a blink.
    let sample_pos=vec3<f32>(456.*(rest.z-.5),h,d)/fit.w;
    let slow=sin(dot(sample_pos,vec3<f32>(.062,.122,-.084))+.97*f32(race));
    let lateral=cos(dot(sample_pos,vec3<f32>(-.137,.086,.064))+slow);
    let tide=sin(.733*u.night.y+1.781*f32(id)+.048*sample_pos.y+.821*slow);
    let interference=.61*slow+.39*lateral;
    let centre=.043+.025*pad+.049*root+.043*socket+.077*column;
    let cheeklight=exp2(-1.36*(x-.14)*(x-.14)-2.37*(y-.16-.167*x)*(y-.16-.167*x))*frontal;
    let taper=exp2(-.813*(y+.53)*(y+.53)-3.06*(x-.58)*(x-.58))*frontal;
    let bow=exp2(-3.74*(rel+.266)*(rel+.266)-5.31*(lat-1.07)*(lat-1.07))*frontal;
    let slender=exp2(-5.34*(y-.731)*(y-.731))*helix;
    let pinna=shell*(1.-.81*slender);
    let core=.041*cheeklight+.058*slender+.049*bow+.038*column;
    // Volume facing back into the crystal. Dark side and light side
    // separate as a Keeper turns. No feature follows the lens.
    let lamp=normalize(beacon+vec3<f32>(1.e-6));
    let planar=normalize(lamp*.61+vec3<f32>(-.55,-.372,.517));
    let nd=dot(planar,n);
    let facing=smoothstep(-.65,.86,nd);
    let stack=.412*plane+.33*jaw+.288*column+.174*ear;
    let low=exp2(-1.13*lat*lat-.42*y*y)*frontal;
    let inset=.67+.33*facing;
    let ember=vec3<f32>(.935,.643,.516)*(.35*low+.54*cheek+.19*shell);
    let forward=vec3<f32>(.146,.839,1.)*stack*(.718+.423*rise);
    let blue=.137*temple+.063*jaw+.091*helix+.065*column+.058*plane;
    let bright=.113*socket+.091*taper+.137*column+.126*helix+.054*jaw;
    let intensity=(.949+.097*breath+rise*.159+.048*interference+(.041+.074*rise)*tide)*cap;
    let pearl_flux=pearl_white*centre+deep*blue+outer*(.031*helix+rise*bright+core);
    let gold_flux=warmth*(.107*cheek+.019*pad+.09*pinna);
    // A narrow reflective component is independent of the broader
    // transmitted light. Leave headroom in sun, keep light in the shade.
    let tissue=smoothstep(.189,.46,paint)*(1.-.87*lips);
    let energy=tissue*intensity*(.226+1.04*depth);
    let fill=pearl_flux*inset+gold_flux+ember*.158*(1.-facing)+forward*.163*facing;
    let halo=fill/(vec3<f32>(1.)+.41*fill);
    colour=tk_screen(colour,halo*energy+vec3<f32>(.13,.167,.198)*silk*cap);
    let scatter_light=(.171*socket+.27*temple+.133*jaw+.238*helix+.138*column+.269*cheeklight+.139*slender);
    colour+=energy*mix(outer,pearl,rise)*scatter_light*(.072+.047*rise);
    let rose_light=vec3<f32>(.047,.008,.014)*(.674*pinna+.272*cheek+.161*pad);
    let cool_light=vec3<f32>(-.006,.015,.035)*(.394*jaw+.369*column+.217*root);
    colour+=energy*(rose_light+cool_light);
    let core_mask=exp2(-1.934*(x+.37)*(x+.37)-6.147*(y-.659)*(y-.659))*frontal;
    let iris_cast=vec3<f32>(.237,.716,1.)*(.047+.068*rise)*core_mask;
    let tint=vec3<f32>(.044,.018,.009)*(1.-facing)*stack;
    colour+=energy*(iris_cast+tint);
    // Thin ear tips and the temporal plane let through the colder layer.
    // The base of the ear remains rose, the angled fold holds its shadow.
    let rootlight=exp2(-2.13*(x-.76)*(x-.76)-1.53*(y-.24)*(y-.24));
    let tiplight=smoothstep(.234,.92,helix);
    let side_light=(.12+.77*facing)*.43*rootlight*frontal+.61*tiplight;
    let through=vec3<f32>(.211,.498,1.)*(.103+.127*rise)*side_light;
    colour+=energy*through*(1.-.51*colour);
    let bowl=exp2(-1.21*(y+.66)*(y+.66)-1.13*(x+.27)*(x+.27))*frontal;
    let return_warm=vec3<f32>(.021,.008,.004)*(.69*bowl+.377*pad+.317*nose);
    let side_nose=exp2(-17.2*(lat-.341)*(lat-.341)-.913*y*y)*frontal;
    colour+=energy*(return_warm-vec3<f32>(.035,.05,.042)*side_nose);
    colour-=energy*vec3<f32>(.039,.026,.008)*(.54*jaw+column*.585+.287*plane);
    // A little space between the two lobes gives the pearl its depth.
    let recess=exp2(-3.69*(y+.77)*(y+.77)-2.4*(x+.097)*(x+.097))*frontal;
    colour-=energy*vec3<f32>(.021,.031,.019)*(recess+.382*pad+.312*throat);
    // Shallow facets pass the light further. Scatter on the inner
    // surface of the side plane, leaving the silhouette itself quiet.
    let side_curve=smoothstep(.021,.44,nv)*(1.-smoothstep(.56,.989,nv));
    let radius=smoothstep(.49,1.33,lat)*(1.-smoothstep(.72,1.,abs(n.y)));
    let sheen=side_curve*radius*(.19+.64*plane+.34*jaw+.27*shell+.27*column);
    let under=exp2(-1.41*(y+.51)*(y+.51)-1.17*(x-.634)*(x-.634))*frontal;
    let twist=.5+.5*cos(2.03*dot(n,lamp)+.43*y+.35*x+1.67*facing);
    let opalescence=mix(vec3<f32>(.53,.586,1.),vec3<f32>(.119,.911,1.),twist);
    let inward=.243*sheen+.109*under+.124*column+.169*tiplight;
    let field=inward*(.436+.156*breath+.47*rise+.087*tide)*(.706+.481*shade);
    colour+=opalescence*field*(1.-.58*colour)*energy;
    // Milk and gold in the thicker planes. Wrap the chin, helix and
    // upper cheeks in a soft low-angle return, never a white contour.
    let inner_pinna=shell*(1.-.57*tiplight);
    let lower=exp2(-.735*(rel+.265)*(rel+.265)-2.29*(lat-.217)*(lat-.217))*frontal;
    let forehead=exp2(-.512*(y-2.03)*(y-2.03)-1.317*(lat-.46)*(lat-.46))*frontal;
    let flesh=.17*root+.41*bowl+.63*inner_pinna+.57*lower+.313*forehead+.28*column;
    colour+=energy*(vec3<f32>(.024,.013,.005)*flesh+vec3<f32>(.009,.006,.008)*interference);
    let return_hint=(.492+.427*rise)*(.8+.27*tide)*(.57*root+.391*temple+.263*inner_pinna+.354*forehead);
    colour+=energy*vec3<f32>(.014,.043,.082)*return_hint;
    // Let the base of the nose, the hollow over the lip and the
    // undersides stay quiet. Their value separates the lit planes.
    let basin=exp2(-4.714*lat*lat-2.57*(rel-.493)*(rel-.493))*frontal;
    let high_plane=(.214*lower+.61*forehead+.318*jaw+.464*root)*(.47+.46*shade);
    let glow_colour=mix(vec3<f32>(.227,.692,1.),vec3<f32>(.681,.869,1.),.49+.39*tide);
    let shine=glow_colour*high_plane*(.11+.163*rise);
    colour=tk_screen(colour,shine*energy);
    colour-=energy*vec3<f32>(.016,.024,.018)*basin;
    // A gentle roll into shade below the cheek, inside each ear and
    // behind the lower lip leaves the bone structure legible in sun.
    let form=.471*jaw+.16*column+.781*shell+.215*cheek+.39*pad;
    colour-=energy*vec3<f32>(.024,.029,.016)*form;
    let lip_base=mix(input,t,0.46);
    let glaze=pow(spec,24.)*smoothstep(0.53,0.76,paint);
    let rose=vec3<f32>(1.027,0.921,0.96)*lip_base+vec3<f32>(0.103,0.072,0.092)+vec3<f32>(0.164,0.125,0.141)*glaze;
    colour=mix(colour,rose,0.76*lips);
    let light=tk_luma(colour);
    let headroom=max(0.,light-0.822);
    colour*=1.-headroom*headroom/(0.27+headroom)/max(0.01,light);
    return mix(input,colour,skin);
}

fn tk_colour(in: VertexOut, texel: vec4<f32>, out: vec3<f32>, ff: bool, lid:f32, radiant:ptr<function,f32>) -> vec3<f32> {
    let glow = in.tsl.x;
    if (glow <= 0.0) {
        return out;
    }
    let k = clamp(glow, 0.0, 1.6);
    var g = tk_to_g(out);
    // The texture in gamma (sRGB textures sample linear).
    let tg = pow(max(texel.rgb, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
    // 1. Bare skin painted into the gear (arms, legs, the body under it) to ash, by how close the texel's
    //    chromaticity is to the face's own skin (tk.py gear_skin: 0.03 .. 0.08 apart).
    // snow.z = the face's skin colour (r5 g5 b5, bits 0..14) + 32768 x (the face texture's piece number + 1).
    let packed = u32(round(in.tsl.y));
    let stage = (packed >> 15u) & 7u;
    let race=select((packed>>18u)&7u,8u,((packed>>18u)&7u)==0u);
    let is_face = (in.piece & 256u) != 0u;
    let si = packed & 0x7fffu;
    let skin = vec3<f32>(f32((si >> 10u) & 31u), f32((si >> 5u) & 31u), f32(si & 31u)) / 31.0;
    // Not on the face texture: it is ashed already (timeless/looks.rs), and the lips sit near skin's hue.
    let craft=(in.piece>>9u)&127u;
    let wardrobe=in.piece>>16u;
    if (stage==4u && si != 0u && !is_face && craft==0u && wardrobe==0u) {
        let c0 = skin / max(skin.r + skin.g + skin.b, 1e-4);
        let c1 = tg / max(tg.r + tg.g + tg.b, 1e-4);
        let d = abs(c1.r - c0.r) + abs(c1.g - c0.g) + abs(c1.b - c0.b);
        // Only texels about as bright as skin (a dark brown shirt shares skin's hue: 2026-11-29 grey triangles).
        let lt = tk_luma(tg);
        let ls = max(tk_luma(skin), 0.05);
        let bright = smoothstep(0.35 * ls, 0.55 * ls, lt) * (1.0 - smoothstep(1.5 * ls, 1.8 * ls, lt));
        // A wide, soft hue match: skin painted in shadow on gear is redder than the face's, and the lower mip levels
        // shift it again, so a tight match left warm blotches that moved as the camera zoomed (2026-11-29).
        // Not much more saturated than skin: gold and brass share skin's hue (2026-11-29 a gold axe went white).
        let sat = (max(tg.r, max(tg.g, tg.b)) - min(tg.r, min(tg.g, tg.b))) / max(max(tg.r, max(tg.g, tg.b)), 0.02);
        let ssat = (max(skin.r, max(skin.g, skin.b)) - min(skin.r, min(skin.g, skin.b))) / max(max(skin.r, max(skin.g, skin.b)), 0.02);
        let calm = 1.0 - smoothstep(ssat * 1.35 + 0.04, ssat * 1.7 + 0.08, sat);
        let w = (1.0 - smoothstep(0.06, 0.18, d)) * bright * calm * step(0.16, texel.a);
        // The texel's own lighting (lit over unlit brightness) times the ash: never a per-channel ratio, which blew up
        // on dark texels.
        let shade = tk_luma(g) / max(lt, 0.08);
        let ash = (TK_ASH+vec3<f32>(0.087,0.094,0.079))*pow(clamp(lt/ls,0.5,1.35),0.903)*(0.157+0.843*shade);
        g = mix(g, ash, w);
    }
    if stage==4u && !is_face && wardrobe>=2u {
        // These are the only bare panels on the sleeveless control outfit.
        // Test against the original layout, independently of texture scale,
        // dye, complexion, ambient light or camera distance.
        let level=tk_luma(g);
        if wardrobe==2u || wardrobe==3u {
            let xy=in.uv*vec2<f32>(128.,select(128.,256.,wardrobe==2u));
            let x=xy.x; let y=xy.y;
            var coverage=0.;
            if wardrobe==2u {
                let arm=min(69.94-x,min(y-171.08,225.82-y));
                let opening=min(min(y-53.65-.47*x,76.13-y),min(17.14-x,39.38-.406*y-x));
                coverage=smoothstep(-.66,.72,max(arm,opening));
            }else{
                coverage=smoothstep(-.56,.64,min(y-56.42,107.34-y));
            }
            let value=level+(1.-level)*.174;
            let high=max(value-.69,0.);
            let tone=value-high*high/(high+.31);
            let blush=mix(vec3<f32>(.848,.836,.991),vec3<f32>(1.012,.966,1.048),smoothstep(.18,.754,tone));
            let opal=tone*blush+(g-vec3<f32>(level))*.064;
            g=mix(g,opal,coverage);
        }else{
            // The Galka retains dense silver-grey fur. Mithra carry their
            // darker crystalline roots along the length of a finer tail.
            let galka=wardrobe==5u;
            let base=select(vec3<f32>(.267,.381,.631),vec3<f32>(.394,.467,.604),galka);
            let silver=select(vec3<f32>(.838,.937,1.),vec3<f32>(.821,.873,.954),galka);
            let tip=smoothstep(.38,1.,in.range.y);
            let light=clamp(.472+.672*level,.4,1.143);
            let along=mix(base,silver,.14+.86*tip);
            let albedo=mix(.64,1.,smoothstep(.086,.641,tk_luma(tg)));
            g=along*light*albedo;
            g=tk_screen(g,TK_CRYSTAL*tip*tip*.163*min(k,1.32));
        }
    }
    // 2. A light spectral tint over everything (cooler, a little less saturated).
    if stage==4u {
        g = mix(g, vec3<f32>(tk_luma(g)) * vec3<f32>(0.93, 0.98, 1.06), 0.137 * min(k, 1.0));
    }
    let n = normalize(in.normal);
    let v = normalize(u.eye.xyz - in.world);
    let nv = abs(dot(n, v));
    // Engraved relief follows the actor's surface. Sky line and a small
    // warm opposite light move across the bevels as the wearer turns.
    if craft>=17u {
        g=watch_silk(in,g,tg,n,v,craft);
        if stage==4u && race==4u && (craft<=22u || (craft>=80u && craft<=82u)) {
            let peak=tk_luma(g);
            let ivory=tg*vec3<f32>(0.883,0.886,0.914);
            g=mix(g,ivory,0.58*smoothstep(0.741,1.07,peak));
        }
        if stage==4u && craft>=60u && craft<=62u {
            let bare=select(1.,1.-smoothstep(.068,.889,-in.uv.x),craft==62u);
            let adaptive=1.-.381*smoothstep(.58,.927,tk_luma(g));
            *radiant=bare*(.328+.269*smoothstep(.26,1.,in.uv.y)+.337*smoothstep(.78,1.43,k))*adaptive;
        }
    } else if craft==16u {
        g=silver_comb(in,g,v,n,k,ff);
    } else if craft>=10u {
        let axis=reflect(-v,n);
        let glaze=pow(max(dot(axis,normalize(vec3<f32>(-0.37,-0.58,0.42))),0.),36.);
        let bead=pow(max(dot(axis,normalize(vec3<f32>(0.49,-0.27,-0.89))),0.),77.);
        let field=0.782-0.213*axis.y+0.139*cos(6.3*axis.y+1.13*axis.x)+0.216*smoothstep(0.81,1.,1.-nv);
        let stripe=pow(max(0.,1.-abs(axis.y+0.18*axis.x+0.11)*2.14),4.);
        let light=glaze+bead*0.76+stripe*0.214;
        g=tg*field*(0.931+tk_luma(g)*0.15)+light*mix(vec3<f32>(0.63),tg,0.314);
        let p=(in.uv-vec2<f32>(0.5))/vec2<f32>(0.237,0.292);
        if craft==12u {
            let table=pow(max(0.,0.5+0.5*cos(7.63*axis.y+4.5*axis.x+8.*p.x)),4.);
            g=g*vec3<f32>(0.73,0.753,0.91)+vec3<f32>(0.051,0.26,0.34)*table;
            g=tk_screen(g,vec3<f32>(0.34,0.815,1.)*(0.162+0.423*smoothstep(0.71,1.48,k)+0.272*(1.-nv)));
        } else if craft==13u {
            // Engine-turned enamel. Fade the flutes below their useful scale.
            let r=length(p);
            let a=atan2(p.y,p.x+0.000001);
            let turns=36.*a+4.5*cos(8.*r);
            let pixels=length(fwidth(p));
            let cut=(1.-smoothstep(0.043,0.146,pixels/max(0.08,r)));
            let flute=0.5+0.5*cos(turns);
            let ridge=pow(flute,7.)*cut;
            let iris=0.5+0.5*cos(8.*r+0.83*axis.y+1.3);
            let cobalt=mix(vec3<f32>(0.038,0.082,0.145),vec3<f32>(0.067,0.218,0.318),iris*0.72+0.26*ridge);
            g=cobalt*(0.84+0.18*nv)+vec3<f32>(0.078,0.118,0.135)*(ridge+light*0.78);
        } else if craft==15u {
            g=mix(g,vec3<f32>(0.99,0.918,0.835),0.193+0.165*nv);
        }
        // A short point of borrowed light traces the chased edge of
        // the pendant when the Watch brings its hands to the heart.
        let midnight=u.slot_scale[32].zw;
        let h=midnight.x-12.8;
        let ripple=midnight.y*exp2(-0.93*h*h);
        let angle=atan2(p.y,p.x+0.000001);
        let phase=angle-h*1.396;
        let sweep=pow(max(0.,cos(phase)),32.);
        let edge=smoothstep(0.33,0.91,length(p))*(1.-smoothstep(1.09,1.37,length(p)));
        let aura=select(0.054,0.284,craft==12u);
        g=tk_screen(g,ripple*(vec3<f32>(0.27,0.817,1.)*aura+vec3<f32>(1.,0.874,0.49)*sweep*edge*0.601));
    } else if craft>0u {
        let emboss=smoothstep(0.025,0.16,tg.r-tg.b)*smoothstep(0.201,0.485,tg.r);
        let gleam=pow(max(dot(reflect(-v,n),normalize(vec3<f32>(-0.4,-0.72,0.46))),0.),23.);
        g=g*(0.96-0.077*emboss)+vec3<f32>(0.316,0.223,0.107)*emboss*(gleam+0.19*(1.-nv));
        g=mix(g,vec3<f32>(0.823,0.808,0.773)+tg*0.104,smoothstep(0.825,1.21,tk_luma(g)));
    }
    // Only Nara's tailored pieces have these two islands. The same UV
    // boundaries drive the loom. No colour key on brass, leather or gear.
    if race==2u && stage==4u && (craft==1u || craft==3u) {
        let uv=fract(in.uv)*vec2<f32>(textureDimensions(tex,0))/select(5.,8.,craft==1u);
        let distance=select(min(uv.y-58.,107.1-uv.y),min(71.-uv.x,min(uv.y-173.1,227.-uv.y)),craft==1u);
        let cover=smoothstep(-0.42,0.41,distance);
        let light=tk_luma(g);
        let bounce=light+(1.-light)*(.132+.203*(1.-smoothstep(0.47,0.97,light)));
        let roll=max(0.,bounce-0.668);
        let level=bounce-roll*roll/(roll+0.362);
        let tint=mix(vec3<f32>(0.957,0.945,1.088),vec3<f32>(1.014,0.989,1.035),smoothstep(0.43,0.93,level));
        let shape=pow(1.-min(nv,1.),2.35)*(1.-smoothstep(0.22,0.94,abs(n.y)));
        let colour=level*tint+(g-vec3<f32>(light))*0.241;
        let under=vec3<f32>(.117,.195,.241)*(.57+.41*shape+.46*smoothstep(.782,1.423,k));
        let surface=tk_screen(colour,under*(1.3-.53*level));
        *radiant=cover*(.44+.28*smoothstep(.786,1.42,k));
        g=mix(g,surface,cover);
    }
    // Added light screens over the colour (1 - (1 - g)(1 - a)): it brightens toward white but never clips flat, which
    // left a small round head (Tarutaru) a white mass with its triangles showing (2026-11-29).
    // 3. Rim light: soft, cool, a little warm on the lit side; faint on the face and hair (they glow of their own).
    // None on the face and hair (they glow of their own; the jaw's underside, side-on from a high camera, drew a white
    // line, 2026-11-29), and only on surfaces facing sideways, not up or down (chins, shoulders and soles seen from
    // above).
    let side = 1.0 - smoothstep(0.45, 0.85, abs(n.y));
    let rim = pow(1.0 - nv, 2.83) * side * select(1.0, 0.0, is_face);
    if stage==4u { g = tk_screen(g, mix(TK_CRYSTAL, TK_WARM, 0.25) * rim * 0.358 * k); }
    if stage>=3u {
    // 4. Feet and shins: pale and glowing from the floor up to about a quarter of the height.
    let ml = pow(clamp((0.26 - in.tsl.z) / 0.26, 0.0, 1.0), 1.2)*select(1.,.217,craft>=76u && craft<=79u);
    g = tk_screen(mix(g, TK_PALE, 0.357 * ml * min(k, 1.34)), TK_CRYSTAL * ml * ml * 0.14 * k);
    // 5. Hands: the fingers most, the palm and wrist less.
    // Every hand bone weighs the same (render hand_bones): the hand evenly, fading only across the wrist.
    let hand = select(smoothstep(0.2, 0.8, in.nscale),0.,is_face||craft>=60u);
    let flare=smoothstep(0.794,1.411,k);
    g = tk_screen(mix(g, TK_PALE, (0.22+0.115*flare) * hand * min(k, 1.35)), TK_CRYSTAL * hand * (0.177+0.096*flare) * k);
    }
    // 6. Heart light: a soft, wide warmth at the chest, strongest where the surface faces us.
    let heart = exp(-pow((in.tsl.z - 0.7) / 0.14, 2.0)) * nv * nv;
    if stage==4u { g = tk_screen(g, (TK_WARM * 0.25 + TK_CRYSTAL * 0.75) * heart * 0.07 * k); }
    // Co-located, independent linear maps. Only marked channels emit.
    let dx=dpdx(in.uv);
    let dy=dpdy(in.uv);
    let gx=dpdx(in.range.yzw);
    let gy=dpdy(in.range.yzw);
    if is_face {
        let map=textureSampleGrad(lucent_detail,samp,in.uv,dx,dy);
        let in_orbit=map.g>1.04*map.r;
        let hair=select(select(map.r,0.,in_orbit),1.,in.nscale<0.);
        let height=in.range.yzw;
        var end=select(map.g,0.,in_orbit);
        let iris=map.b*(1.-lid);
        let ink=map.a;
        let pearl=clamp(1.0-hair-iris-ink,0.,1.);
        let style=f32((packed>>21u)+1u);
        if stage==4u {
            let optic=textureSampleGrad(anatomy,samp,in.uv,dx,dy);
            let intact=pearl*(1.-lid)*(1.-smoothstep(0.02,0.13,iris+ink))*(1.-optic.b);
            g=opal_skin(g,tg,height,n,v,race,k,intact,in.world.z < -300.,optic.a,watch_vector(in.world));
            let width=max(length(dx),length(dy));
            if in.nscale>=1.997 && in.nscale<3.21 {
                let expression=max(0.,in.nscale-2.);
                g=skin_depth(g,tg,height,n,v,race&7u,intact,smoothstep(.72,1.43,k),optic.a,in.world.z < -300.,expression);
            }
            // The same UV, optical and rest-space masks feed shading and
            // diffusion. Both stay out of the irises, lips, ink and cutouts.
            let bare=intact*(1.-smoothstep(.04,.44,optic.a))*smoothstep(.264,.548,tk_luma(tg));
            let ease=smoothstep(.77,1.408,k);
            let fit=OPAL_CHEEK[race-1u];
            let lateral=abs(height.z-.5)*456./fit.y;
            let centre=.518+.482*smoothstep(.178,.976,lateral);
            let day=mix(1.,.557,smoothstep(.718,.913,tk_luma(g)));
            *radiant=bare*(.622+.31*ease)*centre*day;
            g=cornea(g,optic,map,tg,height.z,in.world,v,race,lid,k,width);
        }
        if race==8u {
            let linear=pow(max(g,vec3<f32>(0.)),vec3<f32>(2.2));
            let coordinate=height;
            let lobe=lucent_sweep(coordinate,0.496,55u+u32(style)).a;
            let base=mix(vec3<f32>(0.009,0.031,0.089),vec3<f32>(0.301,0.421,0.564),lobe);
            let coat=galka_coat(mix(linear,base,smoothstep(0.26,0.94,hair)*0.69),coordinate,gx,gy,hair,style);
            end=mix(end,0.34*lobe*lobe*hair,0.91);
            g=pow(max(coat,vec3<f32>(0.)),vec3<f32>(1./2.2));
        }else if stage>=2u {
            let span=max(length(dx),length(dy));
            let fibre=textureSampleLevel(fibre_axis,samp,in.uv,clamp(log2(max(1.,span*680.)),0.,3.));
            let axis=fibre.rg*2.-1.;
            let id=(race-1u)*8u+u32(style)-1u;
            if stage==4u && LUCENT_SHAPE[id].y>0. {
                let d=lucent_sweep(in.range.yzw,fibre.b,id);
                let limit=select(1.,0.61,race==5u||race==6u);
                let ridge=clamp(0.59+2.18*(fibre.b-0.478),0.17,1.);
                end=mix(end,d.a*d.a*limit*fibre.a*ridge,0.949);
            }
            // Half-angle recovers strand orientation modulo pi. Construct
            // the tangent in world space so motion and head turns affect sheen.
            let theta=0.5*atan2(axis.y,axis.x+0.00001);
            let dir=vec2<f32>(cos(theta),sin(theta));
            let basis=vec2<f32>(dot(dir,vec2<f32>(dy.y,-dy.x)),dot(dir,vec2<f32>(-dx.y,dx.x)));
            let tangent=dpdx(in.world)*basis.x+dpdy(in.world)*basis.y;
            let normalised=tangent*inverseSqrt(max(dot(tangent,tangent),1e-18));
            let half_dir=normalize(v+vec3<f32>(0.37,-0.72,0.48));
            let d=abs(dot(normalised,half_dir));
            let alignment=hair*min(length(axis),1.);
            let sheen=exp2(-36.*(d-0.19)*(d-0.19))*alignment;
            if stage==4u {
                let focus=watch_vector(in.world);
                let ray=focus*inverseSqrt(0.01+dot(focus,focus));
                let attn=1./(1.+0.006*dot(focus,focus));
                let wax=smoothstep(0.76,1.49,k);
                let thread=clamp((fibre.b-0.37)*4.57,0.,1.);
                let line=ray+v;
                let slide=dot(normalised,line)*inverseSqrt(0.001+dot(line,line));
                let at=0.23+0.13*sin(u.night.y*1.184+height.x*2.23+height.z*1.68);
                let width=slide-at*sign(slide);
                let crystal=exp2(-45.*width*width)*thread*alignment*attn;
                let sun=select(0.14,0.31,in.world.z < -300.);
                let rim=0.19+0.81*smoothstep(-0.37,0.34,dot(ray,n));
                g=tk_screen(g,vec3<f32>(0.46,0.884,1.)*crystal*(sun+0.32*wax)*rim);
            }
            let net=smoothstep(0.1,0.62,tk_luma(g));
            g=tk_screen(g,vec3<f32>(0.14,0.19,0.24)*sheen*(0.46+0.54*net));
        }
        let call=smoothstep(0.78,1.49,k);
        let glimmer=0.5+0.5*cos(6.89*height.x+3.2*height.y-2.*u.night.y);
        let bounce=0.5+0.5*cos(1.97*u.night.y+4.2*v.x-2.8*v.y);
        let tip_light=mix(vec3<f32>(0.46,0.72,1.),vec3<f32>(0.92,0.981,1.),end);
        g=tk_screen(g,tip_light*end*min(0.404*k+0.22*call*glimmer,0.774));
        if stage==4u{
            // Preserve variation in bright hair above the warm direct light.
            let q=hair*smoothstep(0.723,1.04,tk_luma(g));
            g=mix(g,g*vec3<f32>(0.881,0.924,0.942),q*(1.-0.43*call));
        }
        let amber=smoothstep(-0.1,0.16,tg.r-tg.b);
        let glint=mix(vec3<f32>(0.21,0.69,1.),vec3<f32>(1.,0.716,0.275),amber);
        g=tk_screen(g,glint*iris*(0.558+0.297*k+0.101*bounce+0.24*call));
        let eyeWarm=vec3<f32>(0.142,0.097,0.038)*iris*call*bounce;
        g=tk_screen(g,eyeWarm);
        let metal=iris*smoothstep(-0.043,0.14,tg.r-tg.b);
        g=mix(g,vec3<f32>(0.929,0.674,0.329),metal*0.793);
        g=tk_screen(g,vec3<f32>(0.78,0.898,1.)*ink*min(0.85*k,1.));
        if stage==4u && in.range.x>0.001 {
            let eye=textureSampleGrad(anatomy,samp,in.uv,dx,dy);
            g=closed_lid(g,tg,height,v,n,eye,hair,race,u32(style),in.range.x,in.world.z < -300.);
        }
        // Use the portrait texture for lost midtones in both daylight
        // and lamplight. Leave pupils, ink and the iris fillet alone.
        if stage==4u {
            let peak=tk_luma(g);
            let keep=1.-smoothstep(0.024,0.24,iris+ink);
            let night=in.world.z < -300.;
            let small=race==5u || race==6u || race==8u;
            let knee=select(0.662,0.602,small);
            let high=smoothstep(knee,0.951,peak);
            let paint=clamp(tk_luma(tg),0.,1.);
            let plane=clamp(dot(n,normalize(vec3<f32>(0.26,-0.82,0.51))),-1.,1.);
            let mids=0.228+paint*select(0.579,0.545,small)+plane*0.043;
            let skin=mids*vec3<f32>(0.967,0.995,1.062)+(tg-vec3<f32>(paint))*0.268;
            let fibre=mix(vec3<f32>(0.218,0.378,0.612),vec3<f32>(0.807,0.893,0.971),paint);
            let detail=mix(skin,fibre,hair);
            let bounce=select(0.091,0.258,night)*smoothstep(0.174,0.46,peak)*(1.-hair);
            let amount=keep*mix(bounce,mix(0.922,0.697,hair),high);
            g=mix(g,detail,amount);
            *radiant=(*radiant)*(1.-keep*(0.163+0.606*high));
        }
    }

    return tk_from_g(clamp(g, vec3<f32>(0.0), vec3<f32>(1.0)));
}

// Silk nap and the fine relief of the stitched border follow the cloth UV.
// Different responses for warm metal, the twisted weft and silk. Attenuate
// before a thread or a stitch gets smaller than the screen sample.
fn watch_silk(in:VertexOut,g:vec3<f32>,tg:vec3<f32>,n:vec3<f32>,v:vec3<f32>,mat:u32)->vec3<f32> {
    let gold=smoothstep(.061,.173,tg.r-tg.b)*smoothstep(.37,.59,tg.r);
    let cold=(1.-gold)*smoothstep(.623,.94,tg.b)*smoothstep(.027,.095,tg.b-tg.r);
    let silver=cold*(1.-smoothstep(.024,.129,abs(tg.r-tg.g)));
    let prj=normalize(vec3<f32>(-.495,-.79,.378));
    let face=select(-n,n,dot(v,n)>0.);
    let reflected=reflect(-v,face);
    let fres=1.-abs(dot(n,v));
    let pixel=in.uv*vec2<f32>(textureDimensions(tex,0));
    let delta=max(length(dpdx(pixel)),length(dpdy(pixel)));
    let faint=1.-smoothstep(.294,.987,delta);
    let close=1.-smoothstep(1.03,2.34,delta);
    let warp=sin(2.97*pixel.x+0.25*sin(pixel.y*.51));
    let weft=sin(pixel.y*3.17);
    let thread=(.65*weft+.43*warp+.31*warp*weft)*faint;
    let slub=cos(pixel.y*.993+.29*cos(pixel.x*.57))*cos(pixel.x*.114)*close;
    let stitch=sin(1.928*pixel.x+1.37*pixel.y);
    let knot=thread*.035+.028*slub;
    let ndl=min(1.,abs(dot(face,prj)));
    let sheen=pow(max(0.,fres),3.57)*(.046+.13*ndl);
    let gloss=pow(max(0.,dot(reflected,prj)),11.);
    let edge=pow(max(0.,1.-abs(reflected.y+.13+reflected.z*.287)*1.63),4.);
    let backing=mix(tg,g,.729)*(.912+.091*ndl+2.08*knot);
    let edgecolour=mix(vec3<f32>(.52,.71,.97),tg,.45);
    let satin=backing+edgecolour*(sheen+.122*gloss+.032*edge);
    let hilite=.238*gloss+.224*edge+.14*fres;
    let braid=tg*(.769+.18*ndl+stitch*.129*close+knot)+vec3<f32>(1.,.86,.641)*hilite;
    let white=tg*(.71+.18*ndl)+vec3<f32>(.72,.89,1.)*(hilite+.154*stitch*close);
    let finish=mix(mix(satin,white,silver),braid,gold);
    if mat>=76u && mat<=79u {
        let polish=pow(max(0.,dot(reflected,prj)),29.);
        let d=sin(pixel.y*.431+cos(pixel.x*.827))+sin(pixel.x*.381+sin(pixel.y*.217));
        let hide=tg*(.657+.297*ndl+.047*d*close)+vec3<f32>(.79,.871,.952)*(.048*edge+.026*gloss+.041*fres);
        let brass=tg*(.7+.294*ndl)+vec3<f32>(.878,.798,.596)*(.315*edge+.238*polish+.103*fres);
        return mix(hide,brass,select(.544*gold,1.,mat==78u));
    }
    if mat>=60u && mat<=62u {
        // Named residents only. Diffuse rose at a finger pad fades
        // gradually into the ash of the palm. Leave the crease of a
        // curled finger darker than its rim even during the Turning.
        let distal=smoothstep(.26,1.,in.uv.y);
        let nail=smoothstep(.31,.81,in.uv.x);
        let pad=distal*(1.-nail);
        let warmth=vec3<f32>(.069,.024,.016)*(.23+.69*pad);
        let cool=vec3<f32>(.777,.768,.863);
        let lit=clamp(tk_luma(g)/.734,.42,1.13);
        let level=.194+.578*lit+.148*ndl;
        let light=pow(max(0.,fres),2.173);
        let shade=mix(cool+warmth,vec3<f32>(.927,.822,.845),nail);
        let polish=.057+.148*nail;
        let result=shade*level+light*vec3<f32>(.044,.057,.096)+vec3<f32>(polish*gloss);
        let flare=smoothstep(.781,1.44,in.tsl.x);
        let bones=smoothstep(.126,.92,in.uv.y);
        let dim=1.-smoothstep(.427,.851,tk_luma(result));
        let strength=.447+.559*dim;
        let palm=vec3<f32>(.646,.746,1.)*(.093+.146*dim+.048*light);
        let through=vec3<f32>(.356,.783,1.)*(.077+.118*pad+.041*light);
        let fingers=vec3<f32>(.346,.836,1.)*(.19+.177*flare)*bones*in.tsl.x;
        let warm_pad=vec3<f32>(.042,.014,.007)*(.52+pad)*(.36+.64*dim);
        let lit_skin=tk_screen(result+warm_pad,strength*(palm+through+fingers));
        // Ink absorbs the light after it has left the pad. Preserve
        // Nara's writing hand and the small bare islands around the nails.
        let stain=select(0.,smoothstep(.068,.889,-in.uv.x),mat==62u);
        let ink=vec3<f32>(.129,.144,.298)*level;
        let glint=vec3<f32>(.154,.336,.54)*.237*distal;
        return mix(lit_skin,ink+glint,.69*stain);
    }
    if mat==63u || mat==64u {
        let side=sin(6.28318*in.uv.x);
        let y=in.uv.y;
        let r=cos((y+.0028*side)*59.);
        let polish=pow(clamp(1.-abs(r),0.,1.),3.);
        let leather=tg*(.716+.188*ndl+.18*tk_luma(g)+.046*r);
        return leather+vec3<f32>(.965,.792,.661)*(.097*gloss+.095*fres+.025*polish);
    }
    if mat>=70u && mat<=72u {
        let crest=.56+.44*sin(in.uv.x*62.8319+in.uv.y*1.971+u.night.y*6.174);
        return mix(vec3<f32>(.138,.432,.51),vec3<f32>(.645,.881,.909),crest);
    }
    if mat==65u || mat==73u {
        let ornament=u32(round(fract(u.slot_scale[50].w)*64.))&3u;
        let uv=(in.uv+vec2<f32>(f32(ornament&1u),f32(ornament>>1u)))*.5;
        let picture=textureSampleGrad(tex,samp,uv,.5*dpdx(in.uv),.5*dpdy(in.uv)).rgb;
        let fire=smoothstep(.096,.36,picture.r-picture.b);
        if mat==73u {
            let rt=length(in.uv-vec2<f32>(.5));
            let line=max(fire,smoothstep(.163,.443,tk_luma(picture)));
            let alpha=smoothstep(1.924,2.73,in.nscale)*(1.-smoothstep(5.062,5.739,in.nscale));
            if line*alpha<.173 {discard;}
            let spread=cos(rt*19.-in.nscale*7.03);
            return mix(vec3<f32>(.624,.837,.994),vec3<f32>(1.,.863,.647),line*.71+spread*.178);
        }
        let enamel=picture*(.91+ndl*.087+fire*.091);
        let window=pow(max(0.,1.-abs(reflected.y-.129+reflected.z*.261)),22.);
        let glow=select(0.,.071+.032*sin(u.night.y*1.43),ornament>0u);
        return tk_screen(enamel,vec3<f32>(.765,.844,1.)*(window*.147+.161*gloss)+vec3<f32>(1.,.716,.31)*glow*fire);
    }
    if mat==68u {
        let petal=in.uv;
        let vein=cos(31.4159*petal.x+.38*sin(14.*petal.y));
        let lip=pow(abs(petal.x*2.-1.),2.);
        let pigment=mix(vec3<f32>(.839,.415,.489),vec3<f32>(.992,.932,.881),smoothstep(.09,1.2,petal.y+.26*lip));
        return pigment*(.756+.194*ndl+.043*vein)+vec3<f32>(.862,.891,1.)*(.087*gloss+.092*fres);
    }
    if mat>=41u && mat<=43u {
        // Quartz veins and a band of skylight on the polished stone.
        let q=in.uv;
        let wav=1.21*sin(q.x*12.56637)+.59*cos(25.1327*q.x+q.y*5.26)+.34*sin(q.x*31.416-q.y*13.31);
        let s=abs(sin(q.y*11.12+wav+f32(mat)));
        let line=1.-smoothstep(.0001,.18,s);
        let vein=vec3<f32>(.64,.818,.763)*line*.27;
        let polish=pow(max(0.,dot(reflected,prj)),32.);
        return tg*(.698+.223*ndl+.044*wav)+vein+vec3<f32>(.855,.93,1.)*(.194*edge+.52*polish+.125*fres);
    }
    if mat>=31u && mat<=35u && tg.r<.74 {
        // Satin highlights would read as metal on worn hide. Break up
        // the finish with the stretched grain between working seams.
        let q=in.uv*vec2<f32>(137.,317.);
        let a=sin(q.x+sin(q.y)*.831)*sin(.732*q.y+sin(.72*q.x)*1.16);
        let grain=.048*a*(1.-smoothstep(.183,1.83,length(fwidth(q))));
        return (mix(tg,g,.681)*(.891+.122*ndl+grain))+vec3<f32>(.89,.74,.631)*(.062*gloss+.063*fres*fres);
    }
    if mat>=51u && mat<=53u {
        // The glass under one pin catches the colour of the chosen return
        // address. No address leaves all three in their unlit patina.
        let chosen_address=u32(round(u.slot_scale[50].w))+50u==mat;
        let pane=select(select(vec3<f32>(.147,.377,.694),vec3<f32>(.103,.483,.287),mat==53u),vec3<f32>(.714,.154,.158),mat==51u);
        let warm=vec3<f32>(.944,.843,.657);
        let glint=.32+.43*pow(max(0.,1.-abs(reflected.y*1.15+reflected.x*.378+.24)),8.);
        let b=glint*(.73+.27*cos(u.slot_scale[32].z*2.46));
        let brass=vec3<f32>(.323,.24,.157)*(.663+hilite);
        return select(brass,pane*(.804+.116*fres+.17*ndl)+warm*(b*.274+hilite*.346),chosen_address);
    }
    return finish;
}
