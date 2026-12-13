//! Timeless XI (Settings' Ground Cover, client/mod.rs): grass, wildflowers, ferns and mushrooms on the zone's own
//! grassy ground, in FFXI's painted style.
//!
//! At zone load the up-facing ground the zone paints green (its opaque meshes whose texture is mostly green: West
//! Ronfaure's ron_wf, ron_ro and ron_riv) is kept, triangle by triangle, binned into cells. Round the camera each
//! cell is scattered with tufts where the ground's own texel is green, so the dirt roads and paths painted into the
//! same texture stay bare; each tuft takes that texel's colour and the triangle's baked vertex light, so it grows out
//! of the ground in its colours and is as shaded as the ground under it. Flowers grow in drifts in the open, ferns
//! mushrooms under the trees. They sway in the trees' wind, part round the player, are dappled under the trees
//! like the ground, and grow in and fade out at the edge of their reach.

use super::Gpu;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::sync::Arc;

/// Cell side (yalms) the ground is binned and scattered by.
pub const CELL: f32 = 12.0;
/// How far round the camera the cover grows (yalms); it fades out over the last FADE.
pub const REACH: f32 = 30.0;
pub const FADE: f32 = 8.0;
/// Tufts per square yalm of fully green ground.
pub const DENSITY: f32 = 10.0;
/// The most tufts drawn at once.
pub const MAX: usize = 60_000;
/// The trees whose canopies dapple the cover (the nearest, as zone.wgsl's `canopy`).
pub const CANOPIES: usize = 16;

/// The cover's kinds (Inst::look's whole part).
pub const GRASS: u32 = 0;
pub const FLOWER: u32 = 1;
/// No longer grown (too large among the grass); kept so the numbers of the others stay put.
pub const FERN: u32 = 2;
pub const MUSHROOM: u32 = 3;
/// Grass of other sorts, in patches: tall wild grass going to seed, a short close turf, and a tuft gone dry.
pub const WILD: u32 = 4;
pub const SHORT: u32 = 5;
pub const DRY: u32 = 6;

/// One triangle of green ground: its corners (world, y down), their texture coordinates and baked light (vertex
/// colour, 0..1), and which of the field's textures paints it.
#[derive(Clone, Copy, Debug)]
pub struct Tri {
    pub p: [Vec3; 3],
    pub uv: [[f32; 2]; 3],
    pub col: [[f32; 3]; 3],
    pub tex: u16,
}

/// A zone's green ground, binned by cell, the textures that paint it and its trees.
#[derive(Default)]
pub struct Field {
    pub cells: HashMap<(i32, i32), Vec<Tri>>,
    /// Width, height, RGBA.
    pub textures: Vec<(u32, u32, Vec<u8>)>,
    /// Each texture's mean grass colour (its green texels, 0..1), that every tuft leans toward so the ground's dark
    /// and brown specks don't grow black or brown tufts.
    pub means: Vec<[f32; 3]>,
    /// The trees (render tree_spot: x, foot y, z, height), for ferns and mushrooms under them.
    pub trees: Vec<[f32; 4]>,
}

/// One tuft on the GPU: x, y (its foot, y down), z, size; its colour (gamma 0..1, baked light in) and its look: the
/// kind plus a fraction that seeds its shape.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct Inst {
    pub at: [f32; 4],
    pub look: [f32; 4],
}

pub fn cell_of(x: f32, z: f32) -> (i32, i32) {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}

/// Whether a texel is green enough to grow on (as the leaves' and trees' test), and how green (0..1).
pub fn greenness(px: &[u8]) -> f32 {
    let (r, g, b) = (px[0] as f32, px[1] as f32, px[2] as f32);
    // Green over red too, not only over red and blue together: a dull olive-brown path passes the leaves' test
    if px[3] < 64 || g * 2.0 <= r + b + 8.0 || g <= r + 2.0 {
        return 0.0;
    }
    ((g - r) / 255.0 * 16.0 + (g - (r + b) / 2.0) / 255.0 * 5.0).clamp(0.0, 1.0)
}

/// Whether a texture is ground cover can grow on: a third or more of its texels green.
pub fn green_ground(rgba: &[u8]) -> bool {
    let (mut vis, mut green) = (0u32, 0u32);
    // An opaque texture: its alpha means nothing
    for px in rgba.chunks_exact(4).step_by(3) {
        vis += 1;
        if greenness(&[px[0], px[1], px[2], 255]) > 0.0 {
            green += 1;
        }
    }
    vis > 0 && green * 3 >= vis
}

/// A texture's green texels' mean colour (0..1).
pub fn mean_green(rgba: &[u8]) -> [f32; 3] {
    let (mut sum, mut n) = ([0f32; 3], 0f32);
    for px in rgba.chunks_exact(4).step_by(2) {
        if greenness(&[px[0], px[1], px[2], 255]) > 0.0 {
            for k in 0..3 {
                sum[k] += px[k] as f32 / 255.0;
            }
            n += 1.0;
        }
    }
    if n == 0.0 { [0.3, 0.4, 0.22] } else { sum.map(|v| v / n) }
}

fn hash(x: u32) -> f32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

fn noise(x: f32, z: f32) -> f32 {
    let (ix, iz) = (x.floor(), z.floor());
    let (fx, fz) = (x - ix, z - iz);
    let corner = |a: f32, b: f32| hash((a as i32 as u32).wrapping_mul(73_856_093) ^ (b as i32 as u32).wrapping_mul(19_349_663));
    let (u, v) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let top = corner(ix, iz) * (1.0 - u) + corner(ix + 1.0, iz) * u;
    let bottom = corner(ix, iz + 1.0) * (1.0 - u) + corner(ix + 1.0, iz + 1.0) * u;
    top * (1.0 - v) + bottom * v
}

impl Field {
    /// The zone's green ground from its scene: every drawn placement's high-detail mesh (no cut-outs), its opaque
    /// models painted with a green_ground texture, their triangles facing up.
    pub fn build(scene: &crate::dat::zone::ZoneScene, trees: &[[f32; 4]]) -> Option<Field> {
        let mesh_names: std::collections::HashSet<&str> = scene.meshes.iter().map(|m| m.name.as_str()).collect();
        let meshes: HashMap<&str, &crate::dat::zone::Mmb> = scene.meshes.iter().map(|m| (m.name.as_str(), m)).collect();
        let mut tex_slot: HashMap<String, Option<u16>> = HashMap::new();
        let mut field = Field { trees: trees.to_vec(), ..Default::default() };
        for p in scene.placements.iter().filter(|p| p.drawn() && p.id == 0) {
            let [_, _, high] = p.lod_names(|n| mesh_names.contains(n));
            let Some(mesh) = meshes.get(high.as_ref()) else { continue };
            if mesh.name.starts_with('_') {
                continue;
            }
            let m = Mat4::from_cols_array_2d(&p.matrix());
            for model in &mesh.models {
                if model.blending & 0x8000 != 0 || model.indices.is_empty() {
                    continue;
                }
                let slot = *tex_slot.entry(model.texture.clone()).or_insert_with(|| {
                    let t = scene.textures.iter().find(|t| t.name == model.texture)?;
                    if !green_ground(t.rgba()) {
                        return None;
                    }
                    field.textures.push((t.width, t.height, t.rgba().to_vec()));
                    field.means.push(mean_green(t.rgba()));
                    Some(field.textures.len() as u16 - 1)
                });
                let Some(slot) = slot else { continue };
                let tris: Vec<[u16; 3]> = if model.strip {
                    model
                        .indices
                        .windows(3)
                        .enumerate()
                        .map(|(i, w)| if i % 2 == 0 { [w[0], w[1], w[2]] } else { [w[1], w[0], w[2]] })
                        .collect()
                } else {
                    model.indices.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
                };
                for t in tris {
                    let Some(v) = t.map(|i| model.vertices.get(i as usize)).into_iter().collect::<Option<Vec<_>>>()
                    else {
                        continue;
                    };
                    let p3 = [0, 1, 2].map(|k| m.transform_point3(Vec3::from(v[k].pos)));
                    let n = (p3[1] - p3[0]).cross(p3[2] - p3[0]);
                    let area = n.length() / 2.0;
                    // Facing up (y down: the normal's y well below zero, either winding)
                    if area < 0.01 || (n.y / (2.0 * area)).abs() < 0.75 {
                        continue;
                    }
                    let col = [0, 1, 2].map(|k| {
                        let c = v[k].color;
                        [(c >> 16) & 255, (c >> 8) & 255, c & 255].map(|x| x as f32 / 255.0)
                    });
                    let tri = Tri { p: p3, uv: [0, 1, 2].map(|k| v[k].uv), col, tex: slot };
                    let centre = (p3[0] + p3[1] + p3[2]) / 3.0;
                    field.cells.entry(cell_of(centre.x, centre.z)).or_default().push(tri);
                }
            }
        }
        (!field.cells.is_empty()).then_some(field)
    }

    fn texel(&self, tex: u16, uv: [f32; 2]) -> [u8; 4] {
        let Some((w, h, rgba)) = self.textures.get(tex as usize) else { return [0; 4] };
        let x = ((uv[0].rem_euclid(1.0) * *w as f32) as u32).min(w - 1);
        let y = ((uv[1].rem_euclid(1.0) * *h as f32) as u32).min(h - 1);
        let i = ((y * w + x) * 4) as usize;
        rgba.get(i..i + 4).map_or([0; 4], |s| [s[0], s[1], s[2], s[3]])
    }

    /// Under a tree's canopy: how near its trunk (1 at it, 0 at the canopy's edge or beyond).
    fn under_tree(&self, x: f32, z: f32) -> f32 {
        let mut best = 0.0f32;
        for t in &self.trees {
            let r = 1.5 + 0.2 * t[3];
            let d = ((t[0] - x).powi(2) + (t[2] - z).powi(2)).sqrt();
            best = best.max(1.0 - d / r);
        }
        best
    }

    /// A cell's tufts, the same every time: each triangle gets its share by area, at hashed spots, kept where the
    /// texel there is green (more where greener).
    pub fn scatter(&self, cell: (i32, i32)) -> Vec<Inst> {
        let Some(tris) = self.cells.get(&cell) else { return Vec::new() };
        let mut out = Vec::new();
        let seed0 = (cell.0 as u32).wrapping_mul(2_654_435_761) ^ (cell.1 as u32).wrapping_mul(40_503);
        for (ti, t) in tris.iter().enumerate() {
            let area = (t.p[1] - t.p[0]).cross(t.p[2] - t.p[0]).length() / 2.0;
            let seed = seed0 ^ (ti as u32).wrapping_mul(0x01000193);
            let want = area * DENSITY + hash(seed);
            for k in 0..(want as u32).min(400) {
                let s = seed.wrapping_add(k.wrapping_mul(0x9E37_79B9));
                let (mut a, mut b) = (hash(s ^ 1), hash(s ^ 2));
                if a + b > 1.0 {
                    (a, b) = (1.0 - a, 1.0 - b);
                }
                let c = 1.0 - a - b;
                let p = t.p[0] * c + t.p[1] * a + t.p[2] * b;
                let uv = [0, 1].map(|j| t.uv[0][j] * c + t.uv[1][j] * a + t.uv[2][j] * b);
                // The ground is opaque: its texture's alpha means nothing here
                let mut px = self.texel(t.tex, uv);
                px[3] = 255;
                let green = greenness(&px);
                if green <= 0.0 || hash(s ^ 3) > green.sqrt() {
                    continue;
                }
                let light = [0, 1, 2].map(|j| t.col[0][j] * c + t.col[1][j] * a + t.col[2][j] * b);
                // The ground's colour there as the scenery draws it (texel x vertex light x 2), in gamma
                let mean = self.means.get(t.tex as usize).copied().unwrap_or([px[0], px[1], px[2]].map(|v| v as f32 / 255.0));
                let colour = [0, 1, 2].map(|j| ((px[j] as f32 / 255.0 * 0.6 + mean[j] * 0.4) * light[j] * 2.0).min(1.0));
                let under = self.under_tree(p.x, p.z);
                let roll = hash(s ^ 4);
                let drift = noise(p.x / 9.0, p.z / 9.0);
                // The grass varies by patch: tall wild grass here, a short turf there (and in the trees' shade),
                // now and then a tuft gone dry
                let patch = noise(p.x / 5.0 + 31.7, p.z / 5.0 - 12.3);
                let kind = if under > 0.25 && roll < 0.026 {
                    MUSHROOM
                } else if under <= 0.0 && drift > 0.68 && roll < 0.05 {
                    FLOWER
                } else if under <= 0.0 && patch > 0.7 && hash(s ^ 8) < 0.5 {
                    WILD
                } else if patch < 0.22 || (under > 0.3 && hash(s ^ 8) < 0.5) {
                    SHORT
                } else if hash(s ^ 9) < 0.08 {
                    DRY
                } else {
                    GRASS
                };
                let size = match kind {
                    GRASS | DRY => 0.13 + 0.11 * hash(s ^ 5),
                    WILD => 0.28 + 0.14 * hash(s ^ 5),
                    SHORT => 0.07 + 0.05 * hash(s ^ 5),
                    FLOWER => 0.2 + 0.1 * hash(s ^ 5),
                    _ => 0.08 + 0.06 * hash(s ^ 5),
                };
                out.push(Inst {
                    at: [p.x, p.y, p.z, size],
                    look: [colour[0], colour[1], colour[2], kind as f32 + hash(s ^ 6) * 0.98],
                });
            }
        }
        out
    }
}

/// The cells round the camera and their tufts, kept so a cell is scattered once while it's near.
#[derive(Default)]
pub struct Cover {
    field: Option<Arc<Field>>,
    cache: HashMap<(i32, i32), Arc<Vec<Inst>>>,
    shown: Vec<(i32, i32)>,
    /// The tufts to draw, rebuilt when the cells round the camera change.
    pub tufts: Vec<Inst>,
    /// Bumped when `tufts` changes (the GPU copy follows).
    pub version: u64,
}

impl Cover {
    /// A zone's field (None: no green ground, or the zone left).
    pub fn set_field(&mut self, field: Option<Arc<Field>>) {
        let same = match (&self.field, &field) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            *self = Cover { field, version: self.version + 1, ..Default::default() };
        }
    }

    /// The cells within REACH of `centre`; scatters new ones, forgets far ones, and rebuilds the tufts on a change.
    pub fn update(&mut self, centre: Vec3) {
        let Some(field) = self.field.clone() else { return };
        let r = ((REACH / CELL).ceil() as i32) + 1;
        let (cx, cz) = cell_of(centre.x, centre.z);
        let mut want = Vec::new();
        for dz in -r..=r {
            for dx in -r..=r {
                let key = (cx + dx, cz + dz);
                // The cell's nearest point within reach
                let nx = centre.x.clamp(key.0 as f32 * CELL, (key.0 + 1) as f32 * CELL);
                let nz = centre.z.clamp(key.1 as f32 * CELL, (key.1 + 1) as f32 * CELL);
                if (nx - centre.x).powi(2) + (nz - centre.z).powi(2) <= REACH * REACH && field.cells.contains_key(&key) {
                    want.push(key);
                }
            }
        }
        if want == self.shown {
            return;
        }
        self.cache.retain(|k, _| (k.0 - cx).abs() <= r + 2 && (k.1 - cz).abs() <= r + 2);
        let mut tufts = Vec::new();
        for key in &want {
            let cell = self.cache.entry(*key).or_insert_with(|| Arc::new(field.scatter(*key)));
            tufts.extend_from_slice(cell);
        }
        // Too many: the nearest first
        if tufts.len() > MAX {
            tufts.sort_by(|a, b| {
                let d = |i: &Inst| (i.at[0] - centre.x).powi(2) + (i.at[2] - centre.z).powi(2);
                d(a).total_cmp(&d(b))
            });
            tufts.truncate(MAX);
        }
        self.tufts = tufts;
        self.shown = want;
        self.version += 1;
    }
}

/// What the cover's shader takes each frame.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub view_proj: Mat4,
    pub eye: Vec3,
    pub seconds: f32,
    /// The scenery's light on up-facing ground (ambient + sun), and the day's sun for the dappling.
    pub light: Vec3,
    pub sun: Vec3,
    pub sun_strength: f32,
    pub fog: [f32; 2],
    pub fog_on: bool,
    pub fog_color: Vec3,
    /// The trees' wind: heading (radians in x / z) and strength (zone.wgsl's `trees` z, w).
    pub wind: [f32; 2],
    pub player: Vec3,
    pub flowers: bool,
    pub dapple: bool,
    /// The nearest trees' canopies (x, foot y, z, height; height 0 none).
    pub canopy: [[f32; 4]; CANOPIES],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    /// The eye, w seconds.
    eye: [f32; 4],
    /// Light rgb, w 1 when the target is sRGB.
    light: [f32; 4],
    /// The sun's way (y down), w its strength.
    sun: [f32; 4],
    /// x fog start, y end, z on, w the cover's reach.
    fog: [f32; 4],
    fog_color: [f32; 4],
    /// x wind heading, y strength, z flowers on, w dappling on.
    wind: [f32; 4],
    /// The player, w the fade's width.
    player: [f32; 4],
    canopy: [[f32; 4]; CANOPIES],
}

pub const WGSL: &str = r#"
struct U {
  view_proj: mat4x4<f32>,
  eye: vec4<f32>,
  light: vec4<f32>,
  sun: vec4<f32>,
  fog: vec4<f32>,
  fog_color: vec4<f32>,
  wind: vec4<f32>,
  player: vec4<f32>,
  canopy: array<vec4<f32>, 16>,
};
@group(0) @binding(0) var<uniform> u: U;

struct Out {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) colour: vec3<f32>,
  @location(2) @interpolate(flat) look: vec2<f32>,
  @location(3) world: vec3<f32>,
  @location(4) fade: f32,
};

fn hash1(x: f32) -> f32 {
  return fract(sin(x * 91.3458) * 47453.5453);
}

fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = p - i;
  let w = f * f * (3.0 - 2.0 * f);
  let h = fract(sin(vec4<f32>(dot(i, vec2<f32>(127.1, 311.7)), dot(i + vec2<f32>(1.0, 0.0), vec2<f32>(127.1, 311.7)),
    dot(i + vec2<f32>(0.0, 1.0), vec2<f32>(127.1, 311.7)), dot(i + vec2<f32>(1.0, 1.0), vec2<f32>(127.1, 311.7)))) * 43758.5453);
  return mix(mix(h.x, h.y, w.x), mix(h.z, h.w, w.x), w.y);
}

// Sun through the trees above `p` (the same as zone.wgsl's `dapple`): 1 in the open; under a canopy mostly shade,
// with flecks of sun where the leaves part, swaying with the wind.
fn dapple(p: vec3<f32>) -> f32 {
  let sun = u.sun.xyz;
  if (u.wind.w < 0.5 || sun.y < 0.1 || u.sun.w <= 0.0) {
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
    let sway = vec2<f32>(sin(u.eye.w * 0.6 + c.x), cos(u.eye.w * 0.5 + c.z)) * 0.15 * u.wind.y;
    let n = vnoise((q + sway) * 1.3) * 0.6 + vnoise(q * 3.1 + sway * 2.0) * 0.4;
    let holes = smoothstep(0.56, 0.68, n);
    let inside = 1.0 - smoothstep(0.75, 1.0, r);
    shade = min(shade, mix(1.0, mix(0.3, 1.0, holes), inside * 0.9));
  }
  return shade;
}

@vertex fn vs(@builtin(vertex_index) vi: u32, @location(0) at: vec4<f32>, @location(1) look: vec4<f32>) -> Out {
  var corners = array<vec2<f32>, 6>(vec2(-1.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(-1.0, 0.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
  var o: Out;
  let kind = u32(floor(look.w));
  let seed = fract(look.w);
  let foot = at.xyz;
  let dist = distance(foot, u.eye.xyz);
  let reach = u.fog.w;
  o.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
  if (dist > reach || (kind == 1u && u.wind.z < 0.5)) {
    return o;
  }
  // Grows in at the edge of its reach; past 14 yalms every other tuft goes and the rest grow to cover for them,
  // so the distance doesn't shimmer with blades too fine to see
  let fade = smoothstep(reach - u.player.w, reach, dist);
  var size = at.w * (1.0 - 0.5 * fade);
  let thin = smoothstep(12.0, 16.0, dist);
  if (kind == 0u && seed < 0.5 * thin) {
    return o;
  }
  size = size * (1.0 + 0.3 * thin);
  let c = corners[vi];
  // Faces the camera, upright (y down)
  var toward = u.eye.xz - foot.xz;
  if (dot(toward, toward) < 1e-4) {
    toward = vec2<f32>(0.0, 1.0);
  }
  let t = normalize(toward);
  let right = vec3<f32>(t.y, 0.0, -t.x);
  let up = vec3<f32>(0.0, -1.0, 0.0);
  var width = 1.1;
  if (kind == 3u) {
    width = 0.8;
  } else if (kind == 4u) {
    width = 0.7;
  } else if (kind == 5u) {
    width = 1.3;
  }
  var p = foot + right * c.x * size * width + up * c.y * size;
  // The tips sway in the wind and bend away from the player walking through
  let bend = c.y * c.y;
  let wdir = vec3<f32>(cos(u.wind.x), 0.0, sin(u.wind.x));
  let gust = sin(u.eye.w * (1.6 + seed) + foot.x * 0.7 + foot.z * 0.5) * 0.6 + 0.4;
  var lean = wdir * (0.05 + 0.08 * u.wind.y) * gust;
  let away = foot.xz - u.player.xz;
  let near = length(away);
  if (near < 1.3 && abs(foot.y - u.player.y) < 2.5) {
    let push = (1.3 - near) / 1.3;
    lean = lean + vec3<f32>(away.x, 0.0, away.y) / max(near, 0.05) * push * 0.55;
    p.y = p.y + push * 0.35 * c.y * size;
  }
  if (kind != 3u) {
    p = p + lean * bend * size * 2.0;
  }
  o.clip = u.view_proj * vec4<f32>(p, 1.0);
  o.uv = c;
  o.colour = look.xyz;
  o.look = vec2<f32>(f32(kind), seed);
  o.world = foot;
  o.fade = fade;
  return o;
}

// A 4 x 4 ordered dither for the fade
fn bayer4(p: vec2<f32>) -> f32 {
  let x = u32(p.x) & 3u;
  let y = u32(p.y) & 3u;
  let m = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
  return (m[y * 4u + x] + 0.5) / 16.0;
}

@fragment fn fs(i: Out) -> @location(0) vec4<f32> {
  let kind = u32(i.look.x);
  let seed = i.look.y;
  let x = i.uv.x;
  let y = i.uv.y;
  let ground = i.colour;
  var hit = false;
  var rgb = ground;
  if (kind == 0u || kind >= 4u) {
    // Grass: fine blades from a small root, fanning out, each tapering to a point and curving its own way, some
    // bent over; each folded down its middle (one half a shade darker), darker at the root where the light doesn't
    // reach, lighter toward the tip, each blade and each tuft a slightly different green. Wild grass is a few tall
    // stalks going to seed over a little leaf; turf is short and close; a dry tuft is straw-coloured.
    var blades = 10u + u32(seed * 6.0);
    var thick = 0.024;
    if (kind == 4u) {
      blades = 6u + u32(seed * 3.0);
      thick = 0.018;
    } else if (kind == 5u) {
      blades = 13u + u32(seed * 5.0);
      thick = 0.03;
    }
    let warm = hash1(seed * 3.7);
    var tint = mix(vec3<f32>(0.93, 1.0, 1.06), vec3<f32>(1.08, 1.03, 0.86), warm);
    var tipc = mix(ground * 1.32, vec3<f32>(0.58, 0.62, 0.38) * (0.6 + ground.g), 0.25);
    if (kind == 6u) {
      tint = vec3<f32>(1.0);
      tipc = vec3<f32>(0.66, 0.6, 0.38) * (0.55 + ground.g);
    }
    for (var b = 0u; b < 18u; b++) {
      if (b >= blades) {
        break;
      }
      let fb = f32(b);
      let hb = hash1(seed * 31.0 + fb * 7.7);
      let base = (hb - 0.5) * 0.45;
      let curl = hash1(seed * 17.0 + fb * 3.1) - 0.5;
      // A few bend right over
      let flop = select(1.0, 2.2, hash1(seed * 23.0 + fb * 5.3) > 0.82);
      let tilt = curl * 1.1 * flop + base * 0.9;
      var tall = 0.4 + 0.6 * hash1(seed * 5.0 + fb * 11.3);
      // Wild grass: the first few are tall seed stalks
      let stalk = kind == 4u && b < 3u;
      if (kind == 4u && !stalk) {
        tall = tall * 0.4;
      }
      if (y > tall) {
        continue;
      }
      let s = y / tall;
      let centre = base + tilt * s * s * 0.5;
      var w = thick * pow(1.0 - s, 0.8) + 0.003;
      if (stalk) {
        w = 0.009;
        // Its seed head: a slim spike of seeds along the top third
        if (s > 0.68) {
          let head = 0.038 * sin((s - 0.68) / 0.32 * 3.14159) * (0.7 + 0.3 * abs(sin(s * 60.0)));
          if (abs(x - centre) < head + 0.006) {
            hit = true;
            rgb = vec3<f32>(0.7, 0.64, 0.44) * (0.5 + ground.g) * (0.85 + 0.25 * hb);
            break;
          }
          continue;
        }
      }
      let d = x - centre;
      if (abs(d) < w) {
        hit = true;
        let fold = select(1.04, 0.9, d * sign(tilt + 0.001) > 0.0);
        let root = mix(0.62, 1.0, smoothstep(0.0, 0.35, s));
        var c = mix(ground * 0.95, tipc, s * s) * tint;
        if (stalk) {
          c = mix(ground * 0.9, vec3<f32>(0.62, 0.6, 0.4) * (0.6 + ground.g), s);
        }
        rgb = c * fold * root * (0.88 + 0.24 * hb);
        break;
      }
    }
  } else if (kind == 1u) {
    // A wildflower: a thin stem and a small five-petalled bloom in a soft colour, a warm eye
    let stem = abs(x - sin(y * 3.0 + seed * 6.0) * 0.05) < 0.035 && y < 0.72;
    let bloom = vec2<f32>(x - sin(0.72 * 3.0 + seed * 6.0) * 0.05, (y - 0.78) * 1.1);
    let r = length(bloom);
    let a = atan2(bloom.y, bloom.x) + seed * 6.28;
    let petal = 0.27 * (0.72 + 0.28 * cos(5.0 * a));
    var colours = array<vec3<f32>, 4>(vec3<f32>(0.88, 0.86, 0.78), vec3<f32>(0.9, 0.8, 0.45), vec3<f32>(0.7, 0.63, 0.8), vec3<f32>(0.84, 0.68, 0.7));
    if (r < petal) {
      hit = true;
      // Soft, as FFXI paints them: a little of the meadow's green in every bloom
      let petals = mix(colours[u32(seed * 4.0) % 4u], ground * 1.6, 0.25);
      rgb = select(petals * (0.85 + 0.15 * (1.0 - r / petal)), vec3<f32>(0.95, 0.75, 0.3), r < 0.07);
    } else if (stem) {
      hit = true;
      rgb = ground * 0.85;
    }
  } else {
    // A mushroom: a pale stem under a domed cap, muted brown
    let cap = vec2<f32>(x / 0.95, (y - 0.55) / 0.45);
    if (y > 0.55 && length(cap) < 1.0) {
      hit = true;
      let brown = mix(vec3<f32>(0.55, 0.38, 0.26), vec3<f32>(0.62, 0.5, 0.36), seed);
      rgb = brown * (0.8 + 0.25 * (1.0 - cap.y));
    } else if (abs(x) < 0.22 && y <= 0.6) {
      hit = true;
      rgb = vec3<f32>(0.78, 0.74, 0.64) * (0.75 + 0.3 * y);
    }
  }
  if (!hit || i.fade > bayer4(i.clip.xy)) {
    discard;
  }
  // Lit as the ground is, dappled under the trees, then fogged as the scenery is
  rgb = rgb * u.light.rgb * dapple(i.world);
  if (u.fog.z > 0.5) {
    let d = distance(i.world, u.eye.xyz);
    let f = clamp((d - u.fog.x) / max(u.fog.y - u.fog.x, 0.001), 0.0, 1.0);
    rgb = mix(rgb, u.fog_color.rgb, f);
  }
  rgb = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
  if (u.light.w > 0.5) {
    rgb = pow(rgb, vec3<f32>(2.2));
  }
  return vec4<f32>(rgb, 1.0);
}
"#;

/// The GPU side: one pipeline, the tufts' instance buffer and the uniform.
pub struct CoverGpu {
    format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    group: wgpu::BindGroup,
    instances: Option<(wgpu::Buffer, usize)>,
    version: u64,
}

impl CoverGpu {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let d = &gpu.device;
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cover"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cover"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cover"),
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4];
        let pipeline = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cover"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Inst>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
            },
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: super::DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniform = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cover"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cover"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        Self { format, pipeline, uniform, group, instances: None, version: u64::MAX }
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Draws `cover`'s tufts over the scene `target` (depth tested and written).
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        cover: &Cover,
        f: &Frame,
    ) {
        if cover.tufts.is_empty() {
            return;
        }
        if self.version != cover.version {
            let bytes: &[u8] = bytemuck::cast_slice(&cover.tufts);
            let fits = self.instances.as_ref().is_some_and(|(b, _)| b.size() >= bytes.len() as u64);
            if !fits {
                let b = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("cover tufts"),
                    size: (bytes.len() as u64).next_power_of_two().max(1024),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.instances = Some((b, 0));
            }
            if let Some((b, n)) = self.instances.as_mut() {
                super::Put::put(&gpu.queue, b, 0, bytes);
                *n = cover.tufts.len();
            }
            self.version = cover.version;
        }
        let Some((buf, n)) = self.instances.as_ref() else { return };
        let u = Uniforms {
            view_proj: f.view_proj.to_cols_array_2d(),
            eye: [f.eye.x, f.eye.y, f.eye.z, f.seconds.rem_euclid(3600.0)],
            light: [f.light.x, f.light.y, f.light.z, self.format.is_srgb() as u32 as f32],
            sun: [f.sun.x, f.sun.y, f.sun.z, f.sun_strength],
            fog: [f.fog[0], f.fog[1], f.fog_on as u32 as f32, REACH],
            fog_color: [f.fog_color.x, f.fog_color.y, f.fog_color.z, 0.0],
            wind: [f.wind[0], f.wind[1], f.flowers as u32 as f32, f.dapple as u32 as f32],
            player: [f.player.x, f.player.y, f.player.z, FADE],
            canopy: f.canopy,
        };
        super::Put::put(&gpu.queue, &self.uniform, 0, bytemuck::bytes_of(&u));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("cover"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, buf.slice(..));
        pass.draw(0..6, 0..*n as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_shader_is_valid() {
        let m = wgpu::naga::front::wgsl::parse_str(WGSL).expect("cover.wgsl parses");
        wgpu::naga::valid::Validator::new(Default::default(), wgpu::naga::valid::Capabilities::all())
            .validate(&m)
            .expect("cover.wgsl validates");
    }

    #[test]
    fn uniforms_layout() {
        assert_eq!(std::mem::size_of::<Uniforms>(), 64 + 16 * 7 + 16 * CANOPIES);
        assert_eq!(std::mem::size_of::<Inst>(), 32);
    }

    /// A 2 x 1 texture: green on the left half (grass), brown on the right (a path painted into the same texture).
    fn field(trees: Vec<[f32; 4]>) -> Field {
        let tex = vec![70, 110, 50, 255, 110, 90, 60, 255];
        let tri = |a: Vec3, b: Vec3, c: Vec3, u: f32| Tri {
            p: [a, b, c],
            uv: [[u, 0.5]; 3],
            col: [[0.5; 3]; 3],
            tex: 0,
        };
        let mut cells: HashMap<(i32, i32), Vec<Tri>> = HashMap::new();
        // A 10 x 10 square of grass in cell (0, 0), and the same of path in cell (1, 0)
        let (o, x, z, xz) = (Vec3::new(0.5, 0.0, 0.5), Vec3::new(10.5, 0.0, 0.5), Vec3::new(0.5, 0.0, 10.5), Vec3::new(10.5, 0.0, 10.5));
        cells.insert((0, 0), vec![tri(o, x, xz, 0.25), tri(o, xz, z, 0.25)]);
        let s = Vec3::new(12.0, 0.0, 0.0);
        cells.insert((1, 0), vec![tri(o + s, x + s, xz + s, 0.75), tri(o + s, xz + s, z + s, 0.75)]);
        Field { cells, textures: vec![(2, 1, tex)], means: vec![[70.0 / 255.0, 110.0 / 255.0, 50.0 / 255.0]], trees }
    }

    /// Green ground grows tufts at about DENSITY a square yalm (fewer as it's only somewhat green), inside its
    /// triangles, coloured from the texel and the baked light; the brown path painted into the same texture stays
    /// bare; the same cell always scatters the same.
    #[test]
    fn grass_grows_on_green_not_on_the_path() {
        let f = field(Vec::new());
        let grass = f.scatter((0, 0));
        assert!(grass.len() > 200 && grass.len() < 1050, "{} tufts on 100 square yalms", grass.len());
        for t in &grass {
            assert!((0.5..=10.5).contains(&t.at[0]) && (0.5..=10.5).contains(&t.at[2]));
            // texel 70,110,50 x light 0.5 x 2
            assert!((t.look[1] - 110.0 / 255.0).abs() < 1e-4, "{:?}", t.look);
        }
        assert!(f.scatter((1, 0)).is_empty(), "the path stays bare");
        assert_eq!(f.scatter((0, 0)), grass, "the same every time");
    }

    /// Grass of several sorts, mushrooms under trees, flowers only in the open; nothing large (no ferns).
    #[test]
    fn kinds_by_place() {
        let kinds = |f: &Field| f.scatter((0, 0)).iter().map(|t| t.look[3].floor() as u32).collect::<Vec<_>>();
        let open = kinds(&field(Vec::new()));
        assert!(open.iter().all(|k| [GRASS, FLOWER, WILD, SHORT, DRY].contains(k)), "{open:?}");
        let sorts = [GRASS, WILD, SHORT, DRY].iter().filter(|k| open.contains(k)).count();
        assert!(sorts >= 3, "variety: {sorts} sorts of grass");
        let shaded = kinds(&field(vec![[5.5, 0.0, 5.5, 30.0]]));
        assert!(shaded.iter().all(|k| *k != FLOWER && *k != WILD && *k != FERN), "under a tree");
        assert!(shaded.contains(&MUSHROOM) && shaded.contains(&SHORT), "{shaded:?}");
        let f = field(Vec::new());
        assert!(f.scatter((0, 0)).iter().all(|t| t.at[3] <= 0.43), "nothing taller than wild grass");
    }

    /// The camera's cells: scattered once, rebuilt only when the cells change, forgotten when the zone changes.
    #[test]
    fn cells_follow_the_camera() {
        let mut c = Cover::default();
        c.set_field(Some(Arc::new(field(Vec::new()))));
        c.update(Vec3::new(5.0, 0.0, 5.0));
        let (v, n) = (c.version, c.tufts.len());
        assert!(n > 0);
        c.update(Vec3::new(5.5, 0.0, 5.2));
        assert_eq!(c.version, v, "same cells, nothing rebuilt");
        c.update(Vec3::new(500.0, 0.0, 500.0));
        assert!(c.tufts.is_empty());
        c.set_field(None);
        assert!(c.tufts.is_empty() && c.version > v);
    }

    fn read(gpu: &Gpu, tex: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
        let row = (w * 4).div_ceil(256) * 256;
        let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        gpu.queue.submit([enc.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
        let d = buf.slice(..).get_mapped_range().unwrap();
        (0..h).flat_map(|y| d[(y * row) as usize..(y * row + w * 4) as usize].to_vec()).collect()
    }

    /// The pipeline builds and draws a meadow of tufts, flowers, ferns and mushrooms in front of the camera; with
    /// COVER_PREVIEW set it writes the picture there (raw RGBA) to look at.
    #[test]
    fn cover_draws_a_meadow() {
        let Ok(gpu) = Gpu::headless() else { return };
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let (w, h) = (480u32, 270u32);
        let mut fx = CoverGpu::new(&gpu, format);
        let color = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let cv = color.create_view(&Default::default());
        let depth = crate::render::depth_view(&gpu.device, w, h);
        // The meadow: a 16 x 10 yalm patch, rows of grass with a drift of flowers, ferns and mushrooms at one end
        let ground = [0.33, 0.43, 0.24];
        let mut cover = Cover::default();
        let mut k = 0u32;
        for zi in 0..50 {
            for xi in 0..60 {
                k += 1;
                let (x, z) = (-9.0 + xi as f32 * 0.32 + hash(k) * 0.3, 0.0 + zi as f32 * 0.32 + hash(k ^ 7) * 0.3);
                let kind = if x > 3.0 && z < 5.0 && hash(k ^ 9) < 0.06 {
                    FLOWER
                } else if x < -5.0 && hash(k ^ 13) < 0.03 {
                    MUSHROOM
                } else if x > -2.0 && x < 2.0 && hash(k ^ 11) < 0.5 {
                    WILD
                } else if z > 9.0 {
                    SHORT
                } else if hash(k ^ 12) < 0.08 {
                    DRY
                } else {
                    GRASS
                };
                let size = match kind {
                    GRASS | DRY => 0.13 + 0.11 * hash(k ^ 5),
                    WILD => 0.28 + 0.14 * hash(k ^ 5),
                    SHORT => 0.07 + 0.05 * hash(k ^ 5),
                    FLOWER => 0.24,
                    _ => 0.11,
                };
                cover.tufts.push(Inst { at: [x, 0.0, z, size], look: [ground[0], ground[1], ground[2], kind as f32 + hash(k ^ 3) * 0.98] });
            }
        }
        cover.version = 1;
        let mut cam = crate::render::Camera { eye: Vec3::new(0.0, -3.2, -3.0), target: Vec3::new(0.0, 0.0, 5.0), up: Vec3::NEG_Y, fov_y: 0.8 };
        // A real zone's tufts (written by the ignored dat::zone::cover_probe) and a camera over them
        if let (Ok(b), Ok(c)) = (std::fs::read("/tmp/cover_insts.bin"), std::env::var("COVER_CAMERA")) {
            cover.tufts = bytemuck::cast_slice::<u8, Inst>(&b).to_vec();
            let v: Vec<f32> = c.split(',').filter_map(|x| x.parse().ok()).collect();
            cam.eye = Vec3::new(v[0], v[1], v[2]);
            cam.target = Vec3::new(v[3], v[4], v[5]);
        }
        let frame = Frame {
            view_proj: cam.view_proj(w as f32 / h as f32),
            eye: cam.eye,
            seconds: 3.0,
            light: Vec3::splat(1.0),
            sun: Vec3::new(0.3, 0.8, 0.5).normalize(),
            sun_strength: 1.0,
            fog: [0.0, 0.0],
            fog_on: false,
            fog_color: Vec3::ZERO,
            wind: [0.4, 1.0],
            player: Vec3::new(100.0, 0.0, 100.0),
            flowers: true,
            dapple: false,
            canopy: [[0.0; 4]; CANOPIES],
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let _p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &cv,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.075, g: 0.115, b: 0.042, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        fx.draw(&gpu, &mut enc, &cv, &depth, &cover, &frame);
        gpu.queue.submit([enc.finish()]);
        let px = read(&gpu, &color, w, h);
        if let Ok(path) = std::env::var("COVER_PREVIEW") {
            std::fs::write(path, &px).unwrap();
        }
        // Anything drawn changes the plain ground colour
        let changed = px.chunks_exact(4).filter(|p| (p[1] as i32 - px[1] as i32).abs() > 6 || (p[0] as i32 - px[0] as i32).abs() > 6).count();
        assert!(changed > (w * h / 30) as usize, "tufts drawn: {changed} pixels");
    }

    #[test]
    fn greenness_of_texels() {
        assert_eq!(greenness(&[110, 90, 60, 255]), 0.0, "brown");
        assert_eq!(greenness(&[70, 110, 50, 20]), 0.0, "see-through");
        assert!(greenness(&[70, 110, 50, 255]) > 0.5);
    }
}
