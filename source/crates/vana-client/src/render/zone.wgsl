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
    let c = v.cloth & 0x00ffffffu;   // bits 24-29: the texture's number (Timeless XI debug colours), 30: the face texture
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

fn actor_colour(in: VertexOut, ff: bool) -> vec4<f32> {
    let texel = textureSample(tex, samp, in.uv);
    if (texel.a < 0.3) {
        discard;
    }
    if (u.modes.w > 0.5) {
        return debug_piece(in, ff);
    }
    // Vertex alpha carries the model colour alpha (0x80 = 1.0).
    let alpha = clamp(in.color.a * 2.0, 0.0, 1.0);
    if (u.sun.w > 0.5) {
        return vec4<f32>(lit_actor(in, texel, ff).rgb, alpha);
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
