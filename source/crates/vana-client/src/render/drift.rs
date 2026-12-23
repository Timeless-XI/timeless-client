//! Timeless XI (Settings' Weather Particles, client/timeless/daylight.rs `drift`): little things on the wind round
//! the camera: leaves tumbling through the woods, pollen floating over the meadows, spray off the sea at the coasts,
//! sand streaming across the deserts. Every particle lives in the vertex shader: from its instance number a fixed
//! place in a box round the camera, carried on by the wind and its own drift and wrapped round the box, so nothing is
//! simulated or uploaded per particle. Drawn into the scene against its depth (walls hide them), never writing depth.

use super::{Gpu, Put};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

/// The kinds (the shader's `kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Leaves = 0,
    Pollen = 1,
    Spray = 2,
    Sand = 3,
}

impl Kind {
    /// How many particles a full layer of this kind draws.
    pub fn count(self) -> u32 {
        match self {
            Kind::Leaves => LEAF_SLOTS as u32 * PER_TREE,
            Kind::Pollen => 500,
            Kind::Spray => 380,
            Kind::Sand => 1400,
        }
    }
}

/// One layer to draw this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// Use the Ronfaure leaf shape and settling motion only in zones 100 and 101.
    pub ronfaure: bool,
    pub kind: Kind,
    /// 0 .. 1 of the kind's count.
    pub density: f32,
    /// The wind carrying it (yalms a second, y down).
    pub wind: Vec3,
    /// Three colours it picks from (0..1).
    pub colours: [[f32; 3]; 3],
    /// How lit (1 by day, less at night).
    pub light: f32,
    /// The water's surface (spray rises from it), or None.
    pub water: Option<f32>,
}

/// The most layers in a frame.
pub const LAYERS: usize = 2;

/// Falling leaves come off trees: the trees round the camera it can drop from (client/timeless/leaves.rs picks them)
/// and the leaves each tree can have in the air or on the ground at once.
pub const LEAF_SLOTS: usize = 32;
pub const PER_TREE: u32 = 16;
/// The ground grid under the leaves (heights where they land): its side in cells.
pub const GROUND_N: usize = 24;

/// What the falling leaves need beyond the layer (client/timeless/leaves.rs `LeafFrame`).
#[derive(Clone, Copy)]
pub struct LeafFrame {
    /// Each slot's tree: x, its foot's y, z, its height (0: none).
    pub trees: [[f32; 4]; LEAF_SLOTS],
    /// Each slot's last shake (seconds on the leaves' clock; 0 none), four a row.
    pub shakes: [[f32; 4]; LEAF_SLOTS / 4],
    /// x how often gusts come (0 never .. 1 every window), y how strong, z the zone's seed, w the layer's density.
    pub gust: [f32; 4],
    /// The ground grid: x, z of its first point, the spacing, how many a side (0: none).
    pub ground_at: [f32; 4],
    /// Heights (y down), row by row, four a vec4; 1e9 where there's no floor.
    pub ground: [[f32; 4]; GROUND_N * GROUND_N / 4],
}

impl Default for LeafFrame {
    fn default() -> Self {
        Self {
            trees: [[0.0; 4]; LEAF_SLOTS],
            shakes: [[0.0; 4]; LEAF_SLOTS / 4],
            gust: [0.0; 4],
            ground_at: [0.0; 4],
            ground: [[1e9; 4]; GROUND_N * GROUND_N / 4],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    right: [f32; 4],
    up: [f32; 4],
    /// The box's middle, w its half width (yalms).
    centre: [f32; 4],
    /// The wind, w unused.
    wind: [f32; 4],
    /// x seconds, y the kind, z how many to draw, w 1 when the target is sRGB.
    params: [f32; 4],
    colours: [[f32; 4]; 3],
    /// x the water's surface, y 1 when there is one, z how lit, w the kind's full count.
    extra: [f32; 4],
    trees: [[f32; 4]; LEAF_SLOTS],
    shakes: [[f32; 4]; LEAF_SLOTS / 4],
    gust: [f32; 4],
    ground_at: [f32; 4],
    ground: [[f32; 4]; GROUND_N * GROUND_N / 4],
}

const WGSL: &str = r#"
struct U {
  view_proj: mat4x4<f32>,
  right: vec4<f32>,
  up: vec4<f32>,
  centre: vec4<f32>,
  wind: vec4<f32>,
  params: vec4<f32>,
  colours: array<vec4<f32>, 3>,
  extra: vec4<f32>,
  trees: array<vec4<f32>, 32>,
  shakes: array<vec4<f32>, 8>,
  gust: vec4<f32>,
  ground_at: vec4<f32>,
  ground: array<vec4<f32>, 144>,
};
@group(0) @binding(0) var<uniform> u: U;
const PER_TREE: u32 = 16u;

struct Out {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) colour: vec4<f32>,
  @location(2) @interpolate(flat) kind: u32,
  // Leaves: how much of the sky's light the leaf's face takes (it tumbles), and its own hue shift.
  @location(3) leaf: vec2<f32>,
};

fn hash(n: f32) -> f32 {
  return fract(sin(n * 12.9898 + 4.1414) * 43758.5453);
}

fn ghash(x: f32) -> f32 {
  return fract(sin(x * 78.233 + u.gust.z) * 43758.5453);
}

// The wind's gusts: time is cut into 40-second windows; some windows (more in a wind, fewer in rain) hold one gust,
// starting somewhere in its first half and blowing 8 to 20 seconds, up and then down. 0 between them.
fn gust_at(t: f32) -> f32 {
  let w = 40.0;
  var g = 0.0;
  let j0 = floor(t / w);
  for (var d = 0; d < 2; d++) {
    let j = j0 - f32(d);
    if (ghash(j * 1.7) < u.gust.x) {
      let start = j * w + ghash(j * 2.9 + 3.0) * w * 0.5;
      let dur = 8.0 + ghash(j * 4.3 + 7.0) * 12.0;
      let x = (t - start) / dur;
      if (x > 0.0 && x < 1.0) {
        g = max(g, sin(x * 3.14159) * (0.6 + 0.4 * ghash(j * 5.1 + 1.0)) * u.gust.y);
      }
    }
  }
  return g;
}

fn ground_cell(x: u32, z: u32) -> f32 {
  let n = u32(u.ground_at.w);
  let k = z * n + x;
  return u.ground[k / 4u][k % 4u];
}

// The ground's height under (x, z) from the grid round the camera, else `fallback` (the tree's foot).
fn ground_y(p: vec2<f32>, fallback: f32) -> f32 {
  let n = u.ground_at.w;
  if (n < 2.0) {
    return fallback;
  }
  let q = (p - u.ground_at.xy) / u.ground_at.z;
  if (q.x < 0.0 || q.y < 0.0 || q.x >= n - 1.0 || q.y >= n - 1.0) {
    return fallback;
  }
  let i = vec2<u32>(floor(q));
  let f = q - floor(q);
  let a = ground_cell(i.x, i.y);
  let b = ground_cell(i.x + 1u, i.y);
  let c = ground_cell(i.x, i.y + 1u);
  let d = ground_cell(i.x + 1u, i.y + 1u);
  if (max(max(a, b), max(c, d)) > 1e8) {
    return fallback;
  }
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// Falling leaves (kind 0): sixteen to a tree, each with a turn of 45 seconds in which it may come loose once if a
// gust blows just then, or when its tree is shaken. Loose, it rocks down from the canopy with the wind, lands, lies
// on the ground a while and fades. Between gusts the air is still.
fn leaf_vs(vi: u32, ii: u32) -> Out {
  var corners = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
  var o: Out;
  o.kind = 0u;
  o.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
  let slot = ii / PER_TREE;
  let j = ii % PER_TREE;
  if (slot >= 32u) {
    return o;
  }
  let tr = u.trees[slot];
  if (tr.w <= 0.0) {
    return o;
  }
  let t = u.params.x;
  // The tree's own leaves, the same whichever slot holds it.
  let seed = fract(sin(tr.x * 0.1731 + tr.z * 0.2903) * 43758.5453) * 97.0 + f32(j) * 7.13;
  let turn = 45.0;
  let off = hash(seed) * turn;
  var rel = -1.0;
  let k = floor((t + off) / turn);
  for (var d = 1; d >= 0; d--) {
    let kk = k - f32(d);
    let r = kk * turn - off + hash(seed + kk * 3.7) * turn * 0.8;
    // Most leaves go in a gust; between them one now and then (about one a few seconds round the camera)
    if (t >= r && hash(seed * 1.9 + kk * 5.3) < max(gust_at(r), 0.04) * u.gust.w) {
      rel = r;
    }
  }
  let sh = u.shakes[slot / 4u][slot % 4u];
  if (sh > 0.0 && hash(seed * 2.3) < 0.55) {
    let r2 = sh + hash(seed * 3.1) * 1.5;
    if (t >= r2 && t - r2 < 40.0 && r2 > rel) {
      rel = r2;
    }
  }
  if (rel < 0.0) {
    return o;
  }
  let tau = t - rel;
  let h1 = hash(seed * 1.31 + 0.1);
  let h2 = hash(seed * 2.17 + 0.7);
  let h3 = hash(seed * 3.73 + 1.9);
  let h4 = hash(seed * 5.11 + 3.3);
  let radius = 0.18 * tr.w + 1.0;
  let ang = h1 * 6.2831;
  let rr = sqrt(h2) * radius;
  // Out of the canopy: somewhere round the trunk, in its upper half (y is down).
  let start = vec3<f32>(tr.x + cos(ang) * rr, tr.y - tr.w * (0.45 + 0.4 * h3), tr.z + sin(ang) * rr);
  let windv = u.wind.xyz * (0.35 + 0.3 * h4) * (1.0 + 0.8 * gust_at(rel));
  let speed0 = 0.55 + 0.45 * h4;
  let est = start.xz + windv.xz * ((tr.y - start.y) / speed0);
  let gy = ground_y(est, tr.y);
  let drop = max(gy - start.y, 0.5);
  let speed = max(speed0, drop / 24.0);
  let fall = drop / speed;
  let rest = 14.0;
  if (tau > fall + rest) {
    return o;
  }
  // A falling leaf rocks like a pendulum: it swings to one side, tips, and swings back.
  let ft = min(tau, fall);
  let swing = ft * (1.1 + 0.9 * h2) + h1 * 31.0;
  let heading = h3 * 6.2831 + ft * 0.25 * (h4 - 0.5);
  let side = vec3<f32>(cos(heading), 0.0, sin(heading));
  let ahead = vec3<f32>(-side.z, 0.0, side.x);
  let down = vec3<f32>(0.0, 1.0, 0.0);
  var world = start + windv * ft + side * sin(swing) * (0.35 + 0.35 * h2);
  var alpha = smoothstep(0.0, 0.6, tau);
  var right = side * select(0.62, 0.83, u.wind.w > 0.5);
  var up = ahead;
  var lit = 0.95;
  if (tau < fall) {
    world.y = start.y + speed * tau - abs(cos(swing)) * 0.12;
    let tip = sin(swing) * 0.9 + sin(t * 0.37 + h4 * 9.0) * 0.4;
    let flip = fract(t * 0.11 + h1);
    let roll = cos(swing) * 0.5 + step(0.82, flip) * flip * 31.4;
    let along = normalize(ahead * cos(tip) + down * sin(tip));
    let across = normalize(side * cos(roll) + down * sin(roll));
    right = across * 0.62;
    up = along;
    let n = normalize(cross(across, along));
    lit = 0.55 + 0.45 * abs(n.y);
    if (u.wind.w > 0.5) {
      // One smooth turn per tumble. Rotate about the midrib, then settle flat.
      let airborne = smoothstep(0.0, 0.65, fall - tau);
      let pitch = tip * airborne;
      let bank = (cos(swing) * 0.72 + 6.283185 * smoothstep(0.76, 1.0, flip)) * airborne;
      up = ahead * cos(pitch) + down * sin(pitch);
      right = (side * cos(bank) + (down * cos(pitch) - ahead * sin(pitch)) * sin(bank)) * 0.83;
      world.y = mix(gy - 0.04, world.y, airborne);
      lit = 0.63 + 0.32 * abs(cos(bank) * cos(pitch));
    }
  } else {
    // On the ground: lying flat, fading away.
    world.y = gy - 0.04;
    alpha = alpha * (1.0 - smoothstep(rest - 5.0, rest, tau - fall));
  }
  // Far off they are too small to see: let them go before the edge of the trees kept.
  let far = distance(world.xz, u.centre.xz);
  alpha = alpha * (1.0 - smoothstep(38.0, 48.0, far));
  if (alpha <= 0.002) {
    return o;
  }
  let size = select(0.11 + 0.08 * h3, 0.067 + 0.054 * h3, u.wind.w > 0.5);
  let c = corners[vi];
  let p = world + (right * c.x + up * c.y) * size;
  o.clip = u.view_proj * vec4<f32>(p, 1.0);
  o.uv = c;
  o.leaf = vec2<f32>(lit, h4);
  // The zone's own leaf greens (colours 0 and 1, from its trees' textures), now and then one yellowing (2) or a
  // brown one long dead.
  let pick = hash(seed * 4.7 + 0.3);
  var col = u.colours[0].rgb;
  if (pick > 0.95) {
    col = vec3<f32>(0.55, 0.38, 0.18);
  } else if (pick > 0.8) {
    col = u.colours[2].rgb;
  } else if (pick > 0.55) {
    col = u.colours[1].rgb;
  }
  o.colour = vec4<f32>(col * (0.9 + 0.2 * h2) * u.extra.z, alpha);
  return o;
}

fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = p - i;
  let w = f * f * (3.0 - 2.0 * f);
  let h = fract(sin(vec4<f32>(dot(i, vec2<f32>(127.1, 311.7)), dot(i + vec2<f32>(1.0, 0.0), vec2<f32>(127.1, 311.7)),
    dot(i + vec2<f32>(0.0, 1.0), vec2<f32>(127.1, 311.7)), dot(i + vec2<f32>(1.0, 1.0), vec2<f32>(127.1, 311.7)))) * 43758.5453);
  return mix(mix(h.x, h.y, w.x), mix(h.z, h.w, w.x), w.y);
}

@vertex fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Out {
  if (u32(u.params.y) == 0u) {
    return leaf_vs(vi, ii);
  }
  var corners = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
  var o: Out;
  let kind = u32(u.params.y);
  o.kind = kind;
  let fi = f32(ii);
  let h1 = hash(fi * 1.31 + 0.1);
  let h2 = hash(fi * 2.17 + 0.7);
  let h3 = hash(fi * 3.73 + 1.9);
  let h4 = hash(fi * 5.11 + 3.3);
  let t = u.params.x;
  let halfw = u.centre.w;
  var ext = vec3<f32>(halfw, halfw * 0.45, halfw);
  var vel = u.wind.xyz;
  var wobble = vec3<f32>(0.0);
  var size = 0.1;
  var base_y = 0.0;
  var colour = u.colours[ii % 3u].rgb;
  var alpha = 1.0;
  if (kind == 1u) {
    // Pollen: tiny specks hanging in the air, drifting
    vel = u.wind.xyz * 0.15 + vec3<f32>(0.0, (h4 - 0.5) * 0.15, 0.0);
    wobble = vec3<f32>(sin(t * 0.7 + h1 * 30.0), sin(t * 0.9 + h2 * 20.0) * 0.5, cos(t * 0.8 + h3 * 25.0)) * 0.6;
    size = 0.025 + 0.025 * h3;
    alpha = 0.55 + 0.45 * sin(t * 1.3 + h4 * 30.0);
  } else if (kind == 2u) {
    // Spray: fine droplets off the water, lifting on the wind and gone
    vel = u.wind.xyz * (0.9 + 0.4 * h4) + vec3<f32>(0.0, -0.5, 0.0);
    ext = vec3<f32>(halfw, 1.6, halfw);
    base_y = select(u.centre.y, u.extra.x - 1.6, u.extra.y > 0.5);
    size = 0.12 + 0.18 * h3;
    alpha = 0.35;
  } else {
    // Wind-blown grit and diffuse, broken veils. Different heights
    // rise and settle at different rates, with clear air close to the eye.
    let gust = smoothstep(2.0, 6.5, length(u.wind.xyz));
    let lift = sin(t * (1.1 + h3) + h1 * 40.0);
    let curl = cos(t * 0.83 + h2 * 30.0);
    vel = vec3<f32>(0.0);
    wobble = vec3<f32>(u.right.w + curl, lift * (0.12 + 0.48 * gust), u.up.w + lift * 0.8);
    // Keep the wrapping volume fixed in world space. Scaling it with
    // every gust shifted all the layers at once far from the map origin.
    ext = vec3<f32>(halfw, halfw * 0.25, halfw);
    let veil = h4 < 0.22;
    size = select(0.009 + 0.009 * h3, 0.48 + 0.55 * h3, veil);
    alpha = select(0.25, 0.15 * gust, veil) * (0.75 + 0.25 * curl);
    o.leaf = vec2<f32>(select(0.0, 1.0, veil), h2);
  }
  if (fi >= u.params.z) {
    o.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    return o;
  }
  let centre = vec3<f32>(u.centre.x, select(u.centre.y, base_y, kind == 2u), u.centre.z);
  // Each particle's own place in the world (not the camera's): carried on by the wind, and wrapped into the box
  // round the camera only to come round again on the far side once it leaves it. Walking past a leaf leaves it
  // where it is.
  let start = (vec3<f32>(h1, h2, h3) - 0.5) * 2.0 * ext;
  let moved = start + vel * t + wobble;
  let rel = (fract((moved - centre) / (2.0 * ext) + 0.5) - 0.5) * 2.0 * ext;
  let world = centre + rel;
  let edge = max(max(abs(rel.x) / ext.x, abs(rel.z) / ext.z), abs(rel.y) / ext.y);
  alpha = alpha * (1.0 - smoothstep(0.7, 1.0, edge));

  var c = corners[vi];
  var right = u.right.xyz;
  var up = u.up.xyz;
  if (kind == 3u) {
    let height_band = 0.44 + 0.56 * smoothstep(2.0, 6.5, length(u.wind.xyz));
    alpha *= 1.0 - smoothstep(height_band * 0.65, height_band, abs(rel.y) / ext.y);
    // A streak along the wind as it falls on the screen
    let w = u.wind.xyz;
    let sx = dot(w, right);
    let sy = dot(w, up);
    let angle = atan2(sy, sx + 0.00001) + 0.14 * sin(h1 * 32.0 + t);
    let along = right * cos(angle) + up * sin(angle);
    let across = up * cos(angle) - right * sin(angle);
    right = along * select(3.0 + h4 * 4.0, 3.7, o.leaf.x > 0.5);
    up = across;
    let distance_eye = (u.view_proj * vec4<f32>(world, 1.0)).w;
    alpha *= smoothstep(1.2, 4.0, distance_eye);
  }
  let p = world + (right * c.x + up * c.y) * size;
  o.clip = u.view_proj * vec4<f32>(p, 1.0);
  o.uv = corners[vi];
  o.colour = vec4<f32>(colour * u.extra.z, clamp(alpha, 0.0, 1.0));
  return o;
}

@fragment fn fs(i: Out) -> @location(0) vec4<f32> {
  var a = 0.0;
  var rgb = i.colour.rgb;
  // Edge softening for the leaf's outline, taken before the kinds branch (derivatives need uniform control flow).
  let aa = max(fwidth(abs(i.uv.x)), 0.01) * 1.5;
  if (i.kind == 0u) {
    // A leaf as FFXI paints them (Ronfaure's ron_k01c): slender and pointed at both ends on a short stem, soft and
    // a little mottled, the side toward the light lighter, a pale midrib, darkening to its rim; no hard lines.
    let y = i.uv.y;
    let curve = select(0.0, (i.leaf.y - 0.5) * (1.0 - y*y) * 0.29, u.wind.w > 0.5);
    let x = abs(i.uv.x - curve);
    let s = clamp((y + 0.82) / 1.78, 0.0, 1.0);
    var half_w = 0.44 * pow(sin(3.14159 * pow(s, 0.9)), 0.85);
    if (u.wind.w > 0.5) {
      let lobes = 1.0 + 0.065 * sin(32.0*s + i.leaf.y * 5.0) + 0.027 * sin(83.0*s);
      half_w *= (0.88 + 0.48 * i.leaf.y) * lobes;
    }
    let blade = (1.0 - smoothstep(half_w - aa, half_w + aa, x)) * step(-0.82, y);
    let stem = (1.0 - smoothstep(0.025, 0.025 + aa, x)) * step(y, -0.76) * step(-1.0, y);
    a = max(blade, stem);
    let edge = clamp(x / max(half_w, 0.001), 0.0, 1.0);
    let rib = exp(-(x / 0.05) * (x / 0.05)) * step(0.05, s) * (1.0 - s * 0.7);
    let mottle = 0.86 + 0.28 * vnoise(vec2<f32>(i.uv.x * 5.0, y * 7.0) + i.leaf.y * 37.0);
    let side = select(0.92, 1.06, i.uv.x < 0.0);
    let shade = side * (0.8 + 0.2 * s) * (1.0 - 0.45 * smoothstep(0.65, 1.0, edge)) * mottle;
    rgb = (rgb * shade + vec3<f32>(0.07, 0.09, 0.04) * rib) * i.leaf.x;
    if (u.wind.w > 0.5) {
      let vein = 1.0 - smoothstep(0.02, 0.15, abs(sin((s - x*0.34) * 21.0)));
      let gold = vec3<f32>(1.16, 0.92, 0.69);
      rgb *= mix(vec3<f32>(1.0), gold, smoothstep(0.6, 1.0, edge) * i.leaf.y);
      rgb *= 1.0 + 0.18 * vein * (1.0 - edge) * (1.0 - smoothstep(0.03, 0.17, aa));
    }
    rgb = mix(rgb, i.colour.rgb * 0.55 * i.leaf.x, stem * (1.0 - blade));
  } else if (i.kind == 3u) {
    let edge = (1.0 - smoothstep(0.0, 1.0, abs(i.uv.x))) * (1.0 - smoothstep(0.0, 1.0, abs(i.uv.y)));
    a = edge;
    if (i.leaf.x > 0.5) {
      let q = i.uv * vec2<f32>(3.5, 2.3) + vec2<f32>(i.leaf.y * 88.0, u.params.x * 0.35);
      let broken = vnoise(q) * 0.7 + vnoise(q * 2.7) * 0.3;
      a = edge * smoothstep(0.25, 0.74, broken);
    }
  } else {
    let d = length(i.uv);
    a = pow(max(1.0 - d, 0.0), 2.0);
  }
  a = a * i.colour.a;
  if (a <= 0.003) { discard; }
  if (u.params.w > 0.5) {
    rgb = pow(max(rgb, vec3<f32>(0.0)), vec3<f32>(2.2));
  }
  return vec4<f32>(rgb * a, a);
}
"#;

// Integrate changing wind. Multiplying the current wind by session age
// turns even a small change in direction into a jump across the screen.
#[derive(Default)]
struct SandMotion {
    offset: Vec3,
    last: Option<f32>,
}

impl SandMotion {
    fn advance(&mut self, seconds: f32, wind: Vec3) {
        let dt = self.last.replace(seconds).map_or(0.0, |last| (seconds - last).clamp(0., 0.1));
        self.offset = (self.offset + wind * dt).rem_euclid(Vec3::splat(44.0));
    }
}

pub struct Drift {
    sand: SandMotion,
    format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    uniforms: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
}

impl Drift {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        Self::from_device(&gpu.device, format)
    }

    pub(crate) fn from_device(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("drift"),
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("drift"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("drift"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let over = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        };
        let keep = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Zero,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("drift"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState { color: over, alpha: keep }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: super::DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let uniforms = (0..LAYERS)
            .map(|_| {
                let b = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("drift"),
                    size: std::mem::size_of::<Uniforms>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let g = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("drift"),
                    layout: &layout,
                    entries: &[wgpu::BindGroupEntry { binding: 0, resource: b.as_entire_binding() }],
                });
                (b, g)
            })
            .collect();
        Self { format, pipeline, uniforms, sand: SandMotion::default() }
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Draws `layers` round `centre` into the scene (`target`, against `depth`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        view: Mat4,
        view_proj: Mat4,
        centre: Vec3,
        seconds: f32,
        layers: &[Layer],
        leaves: &LeafFrame,
    ) {
        let layers: Vec<&Layer> = layers.iter().filter(|l| l.density > 0.0).take(LAYERS).collect();
        if layers.is_empty() {
            return;
        }
        let row = |k: usize| Vec3::new(view.x_axis[k], view.y_axis[k], view.z_axis[k]);
        let (right, up) = (row(0), row(1));
        for (l, (buf, _)) in layers.iter().zip(&self.uniforms) {
            if l.kind == Kind::Sand {
                self.sand.advance(seconds, l.wind);
            }
            let count = l.kind.count();
            let c = |k: usize| [l.colours[k][0], l.colours[k][1], l.colours[k][2], 1.0];
            let u = Uniforms {
                view_proj: view_proj.to_cols_array_2d(),
                right: [right.x, right.y, right.z, self.sand.offset.x],
                up: [up.x, up.y, up.z, self.sand.offset.z],
                centre: [centre.x, centre.y, centre.z, 22.0],
                wind: [l.wind.x, l.wind.y, l.wind.z, l.ronfaure as u32 as f32],
                params: [
                    seconds.rem_euclid(36000.0),
                    l.kind as u32 as f32,
                    (count as f32 * l.density.clamp(0.0, 1.0)).floor(),
                    self.format.is_srgb() as u32 as f32,
                ],
                colours: [c(0), c(1), c(2)],
                extra: [l.water.unwrap_or(0.0), l.water.is_some() as u32 as f32, l.light, count as f32],
                trees: leaves.trees,
                shakes: leaves.shakes,
                gust: [leaves.gust[0], leaves.gust[1], leaves.gust[2], l.density.clamp(0.0, 1.0)],
                ground_at: leaves.ground_at,
                ground: leaves.ground,
            };
            gpu.queue.put(buf, 0, bytemuck::bytes_of(&u));
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("drift"),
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
        for (l, (_, group)) in layers.iter().zip(&self.uniforms) {
            // Leaves come off the trees: every tree's leaves are drawn (most hidden), the density is each one's chance.
            let n = if l.kind == Kind::Leaves {
                l.kind.count()
            } else {
                (l.kind.count() as f32 * l.density.clamp(0.0, 1.0)).floor() as u32
            };
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..6, 0..n);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn drift_shader_is_valid() {
        let m = wgpu::naga::front::wgsl::parse_str(super::WGSL).expect("parse");
        wgpu::naga::valid::Validator::new(Default::default(), wgpu::naga::valid::Capabilities::all())
            .validate(&m)
            .expect("valid");
    }

    /// A leaf's place: the shader's wrap, in Rust. It stays where it is in the world while the box (the camera)
    /// moves, until it leaves the box and comes round on the far side.
    #[test]
    fn sand_wind_change_does_not_scale_with_uptime() {
        let mut motion = super::SandMotion::default();
        motion.advance(28000.0, glam::Vec3::X);
        motion.advance(28000.016, glam::Vec3::Z * 6.5);
        assert!(motion.offset.length() > 0.08 && motion.offset.length() < 0.13);
    }

    #[test]
    fn particles_stay_put_as_the_camera_moves() {
        // WGSL's fract is x - floor(x); the box is 44 yalms across.
        let w = |m: f32, c: f32| {
            let x = (m - c) / 44.0 + 0.5;
            c + ((x - x.floor()) - 0.5) * 44.0
        };
        // The camera walks 10 yalms: the leaf at 5 is still at 5.
        assert!((w(5.0, 0.0) - 5.0).abs() < 1e-4);
        assert!((w(5.0, 10.0) - 5.0).abs() < 1e-4);
        assert!((w(5.0, -12.0) - 5.0).abs() < 1e-4);
        // Once it is more than half the box behind, it comes round ahead.
        assert!((w(5.0, 30.0) - 49.0).abs() < 1e-4);
    }

    #[test]
    fn uniforms_layout() {
        assert_eq!(std::mem::size_of::<super::Uniforms>(), 64 + 16 * 9 + 16 * (32 + 8 + 2 + 144));
    }
}
