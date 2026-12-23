//! Timeless XI: daylight (Settings' Daylight, Bloom, Light Shafts, Water Caustics; none of it retail).
//!
//! * Daylight Modern: the sun and the moon move smoothly along a tilted arc with the Vana'diel hour (`sun_moon`):
//!   they rise in the east, stand highest due south at noon and midnight, and set in the west, so shadows are long
//!   at dawn and dusk and short at noon; the low sun is warmer (`golden`). Retail's swings straight overhead.
//! * Light Shafts and Bloom: two of the client's own post passes over the scene (render/postfx.rs, as the mods'
//!   are): beams of sunlight streaming from the sky toward the sun's place on the screen, and a soft glow
//!   bleeding from whatever is bright.
//! * Water Caustics: the water surfaces round the camera (the collision's type-9 floors, client/ground.rs) go to
//!   zone.wgsl, which ripples light on what lies under them and on the docks, piers and walls just above.

use std::sync::{Arc, OnceLock};

use glam::{Mat4, Vec3, Vec4};

use crate::dat::weather::Lighting;

/// The arc's tilt from the zenith (degrees): how far south the sun stands at noon. Timeless Night's sky (its
/// `K.LAT`) uses the same, so its moon and stars match.
pub const LAT: f32 = 40.0;
/// The lowest a body's light comes from while it is up (degrees above the horizon): grazing light would light the
/// ground from the side and stretch shadows past any map.
pub const LOW: f32 = 7.0;

fn arc_basis() -> (Vec3, Vec3, Vec3) {
    let lat = LAT.to_radians();
    let pole = Vec3::new(0.0, -lat.sin(), lat.cos());
    let up = Vec3::NEG_Y;
    let top = (up - pole * up.dot(pole)).normalize();
    (pole, top, Vec3::X)
}

/// Where the sun is (a unit vector toward it, +y down) at `minute` (Vana'diel, 0..1440): east (+x) at 06:00,
/// highest due south at noon, west at 18:00.
pub fn to_sun(minute: f32) -> Vec3 {
    let (_, top, east) = arc_basis();
    let h = (minute / 1440.0 - 0.5) * std::f32::consts::TAU;
    (top * h.cos() - east * h.sin()).normalize()
}

/// A body's height above the horizon (radians) from the vector toward it.
pub fn elevation(to: Vec3) -> f32 {
    (-to.y).clamp(-1.0, 1.0).asin()
}

/// The vector toward a body raised to at least LOW above the horizon (the same compass direction).
fn lifted(to: Vec3) -> Vec3 {
    let low = LOW.to_radians();
    if elevation(to) >= low {
        return to;
    }
    let flat = Vec3::new(to.x, 0.0, to.z);
    let flat = if flat.length_squared() < 1e-8 { Vec3::X } else { flat.normalize() };
    (flat * low.cos() + Vec3::NEG_Y * low.sin()).normalize()
}

/// The sun's and the moon's light directions (the way the light travels, +y down; as dat::weather::sun_moon) at
/// `minute`, each raised to LOW while it is up. The moon stands opposite the sun.
pub fn sun_moon(minute: f32) -> (Vec3, Vec3) {
    let s = to_sun(minute);
    (-lifted(s), -lifted(-s))
}

/// How golden the light is (0 .. 1): 1 with the sun on the horizon, none from 25 degrees up, none at night.
pub fn golden(minute: f32) -> f32 {
    let e = elevation(to_sun(minute)).to_degrees();
    if e < 0.0 { 0.0 } else { (1.0 - e / 25.0).clamp(0.0, 1.0) }
}

/// The light warmed toward sunrise colours by `g` (golden).
fn warm(c: Vec3, g: f32) -> Vec3 {
    c * Vec3::ONE.lerp(Vec3::new(1.16, 0.95, 0.74), g * 0.65)
}

/// Daylight Modern over a zone's (or an area's) light: the sun's or the moon's direction from the arc (the moon's
/// between 18:00 and 06:00, as retail switches), both bodies for the two-light path, and the low sun warmer.
/// Interiors (fixed light) are left alone.
pub fn apply(l: &mut Lighting, minute: f32) {
    if l.fixed {
        return;
    }
    let (sun, moon) = sun_moon(minute);
    let day = elevation(to_sun(minute)) >= 0.0;
    let dir = if day { sun } else { moon };
    l.dir = dir;
    l.actor_dir = dir;
    l.two[0] = sun;
    l.two[2] = moon;
    let g = golden(minute);
    if g > 0.0 {
        l.diffuse = warm(l.diffuse, g);
        l.actor_diffuse = warm(l.actor_diffuse, g);
        l.two[1] = warm(l.two[1], g);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The post passes (render/postfx.rs runs them, ahead of the mods')
// ---------------------------------------------------------------------------------------------------------------

/// Light shafts: from each pixel toward the sun's place on the screen, how much open sky lies between (the depth
/// buffer's far plane, weighted by how bright that sky is), fading with each step and away from the sun.
/// p[0] = (sun u, sun v, strength, 0); p[1] = the light's colour.
pub const SHAFTS: &str = r#"
@fragment fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let c = textureSample(scene, samp, in.uv);
  let sun = post.p[0].xy;
  let strength = post.p[0].z;
  let colour = post.p[1].rgb;
  let aspect = post.size.x / max(post.size.y, 1.0);
  let to_sun = sun - in.uv;
  let reach = length(vec2<f32>(to_sun.x * aspect, to_sun.y));
  let falloff = exp(-reach * 1.6);
  let n = 40;
  let delta = to_sun * (0.95 / f32(n));
  var coord = in.uv;
  var decay = 1.0;
  var sum = 0.0;
  for (var i = 0; i < n; i = i + 1) {
    coord = coord + delta;
    if (coord.x < 0.0 || coord.x > 1.0 || coord.y < 0.0 || coord.y > 1.0) { break; }
    let px = vec2<i32>(coord * post.size);
    let d = textureLoad(depth, px, 0);
    if (d >= 0.99999) {
      let s = textureSampleLevel(scene, samp, coord, 0.0).rgb;
      let bright = dot(s, vec3<f32>(0.299, 0.587, 0.114));
      sum = sum + decay * clamp(bright * 1.3, 0.0, 1.0);
    }
    decay = decay * 0.955;
  }
  let shafts = sum / f32(n) * strength * falloff;
  return vec4<f32>(c.rgb + colour * shafts, c.a);
}
"#;

/// Bloom: whatever is brighter than the threshold bleeds into what is round it, through 32 taps on a spiral.
/// p[0] = (strength, threshold, radius in pixels, 0).
pub const BLOOM: &str = r#"
@fragment fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let c = textureSample(scene, samp, in.uv);
  let strength = post.p[0].x;
  let threshold = post.p[0].y;
  let radius = post.p[0].z;
  let px = 1.0 / max(post.size, vec2<f32>(1.0));
  var sum = vec3<f32>(0.0);
  var weight = 0.0;
  for (var i = 0; i < 32; i = i + 1) {
    let k = f32(i) + 0.5;
    let r = sqrt(k / 32.0);
    let a = k * 2.39996323;
    let off = vec2<f32>(cos(a), sin(a)) * r * radius * px;
    let s = textureSampleLevel(scene, samp, in.uv + off, 0.0).rgb;
    let l = dot(s, vec3<f32>(0.299, 0.587, 0.114));
    let b = max(l - threshold, 0.0) / max(1.0 - threshold, 0.001);
    let w = exp(-r * r * 2.5);
    sum = sum + s * b * w;
    weight = weight + w;
  }
  return vec4<f32>(c.rgb + sum / weight * strength, c.a);
}
"#;

fn src(cell: &'static OnceLock<Arc<str>>, s: &'static str) -> Arc<str> {
    cell.get_or_init(|| Arc::from(s)).clone()
}

static SHAFTS_SRC: OnceLock<Arc<str>> = OnceLock::new();
static BLOOM_SRC: OnceLock<Arc<str>> = OnceLock::new();

/// The mod name the client's own passes go by (render/postfx.rs keys passes by mod and id).
pub const PASSES: &str = "timeless-daylight";

/// Where the sun stands on the screen (u, v, 0..1 when on it) and how far it is from facing it, or None behind
/// the camera.
pub fn sun_on_screen(view_proj: Mat4, eye: Vec3, to: Vec3) -> Option<(f32, f32)> {
    let p = view_proj * Vec4::from((eye + to * 1000.0, 1.0));
    if p.w <= 0.0 {
        return None;
    }
    let (x, y) = (p.x / p.w, p.y / p.w);
    Some((x * 0.5 + 0.5, 0.5 - y * 0.5))
}

/// What the daylight passes need this frame.
pub struct Frame {
    pub shafts: bool,
    pub bloom: bool,
    pub minute: f32,
    pub view_proj: Mat4,
    pub eye: Vec3,
    /// Outdoors under the sky (not an interior's fixed light).
    pub outdoor: bool,
    /// The sun's light colour as the zone gives it (Lighting::diffuse).
    pub sun_colour: Vec3,
    /// 0 clear .. 1 overcast (clouds, rain and snow hide the sun).
    pub cloud: f32,
    /// How wet the ground still is after rain (client/storm.rs): the sun breaking through after it.
    pub after_rain: f32,
    /// Night Lighting's night (0 day .. 1 night): the lamps bloom more after dark.
    pub night: f32,
}

/// The client's own passes for this frame, ahead of the mods'.
pub fn passes(f: &Frame) -> Vec<crate::render::postfx::Want> {
    let mut out = Vec::new();
    if f.shafts && f.outdoor {
        let to = to_sun(f.minute);
        let e = elevation(to).to_degrees();
        // Up, and strongest low in the sky; less through cloud, more as the sun breaks through after rain.
        let height = if e <= 0.0 { 0.0 } else { (e / 6.0).min(1.0) * (1.0 - (e / 90.0) * 0.5) };
        let clear = (1.0 - f.cloud * 0.8).max(0.0);
        let strength = 0.9 * height * clear * (1.0 + 0.6 * f.after_rain);
        if let Some((u, v)) = sun_on_screen(f.view_proj, f.eye, to).filter(|_| strength > 0.01) {
            // Off the screen the beams still reach in, a little way
            if (-0.5..=1.5).contains(&u) && (-0.5..=1.5).contains(&v) {
                let c = f.sun_colour.max(Vec3::splat(0.05));
                let c = warm(c / c.max_element(), golden(f.minute));
                out.push((
                    PASSES.to_string(),
                    "shafts".to_string(),
                    1,
                    src(&SHAFTS_SRC, SHAFTS),
                    [[u, v, strength, 0.0], [c.x, c.y, c.z, 0.0], [0.0; 4], [0.0; 4]],
                ));
            }
        }
    }
    if f.bloom {
        // By day only the brightest (the sun on water, spells) glow; after dark the lamps and fires too.
        let strength = 0.3 + 0.3 * f.night;
        let threshold = 0.8 - 0.2 * f.night;
        out.push((
            PASSES.to_string(),
            "bloom".to_string(),
            1,
            src(&BLOOM_SRC, BLOOM),
            [[strength, threshold, 26.0, 0.0], [0.0; 4], [0.0; 4], [0.0; 4]],
        ));
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Fog glow
// ---------------------------------------------------------------------------------------------------------------

/// How much the light scatters (0 .. 1) in this weather (xi::Weather) and the zone's fog (its end, yalms): mist and
/// fog most, rain and snow some; a zone whose own fog closes in near adds to it. Outdoors only.
pub fn fog(weather: u16, fog_end: Option<f32>, outdoor: bool) -> f32 {
    if !outdoor {
        return 0.0;
    }
    let w: f32 = match weather {
        3 => 0.85,  // mist
        18 => 1.0,  // fog (gloom)
        6 | 14 => 0.35,
        7 | 15 => 0.45,
        12 => 0.4,
        13 => 0.6,
        8 | 9 => 0.5, // dust and sand storms
        _ => 0.0,
    };
    let near = fog_end.map_or(0.0, |e| ((140.0 - e) / 100.0).clamp(0.0, 1.0) * 0.6);
    w.max(near)
}

// ---------------------------------------------------------------------------------------------------------------
// Weather particles
// ---------------------------------------------------------------------------------------------------------------

use crate::render::drift::{Kind, Layer};

const AUTUMN: [[f32; 3]; 3] = [[0.78, 0.38, 0.12], [0.62, 0.22, 0.10], [0.85, 0.62, 0.20]];
const JUNGLE: [[f32; 3]; 3] = [[0.28, 0.50, 0.16], [0.40, 0.58, 0.20], [0.55, 0.62, 0.22]];
const POLLEN: [[f32; 3]; 3] = [[1.0, 0.96, 0.75], [1.0, 1.0, 0.9], [0.95, 0.92, 0.6]];
const SPRAY: [[f32; 3]; 3] = [[0.92, 0.95, 0.97], [0.85, 0.9, 0.95], [1.0, 1.0, 1.0]];
const SAND: [[f32; 3]; 3] = [[0.82, 0.70, 0.48], [0.75, 0.62, 0.42], [0.88, 0.78, 0.56]];

/// The woods whose leaves blow (autumn colours), and the jungles (green).
fn leaves(zone: u16) -> Option<[[f32; 3]; 3]> {
    match zone {
        100 | 101 | 104 | 121 | 2 | 25 | 119 => Some(AUTUMN),
        123 | 124 => Some(JUNGLE),
        _ => None,
    }
}

/// Meadows and grassland with pollen in the air.
fn meadow(zone: u16) -> bool {
    matches!(zone, 102 | 108 | 110 | 115 | 116 | 117 | 120 | 24 | 105 | 106 | 107)
}

/// Desert and dunes: sand blows (more in a dust or sand storm, anywhere outdoors).
fn desert(zone: u16) -> f32 {
    match zone {
        113 | 114 | 125 => 0.45,
        103 => 0.25,
        _ => 0.0,
    }
}

/// The coasts and harbours: spray off the water when it's near.
fn coast(zone: u16) -> bool {
    matches!(zone, 103 | 118 | 4 | 25 | 126 | 236 | 248 | 249 | 26 | 24 | 1 | 3)
}

/// Ambient drift can start before the first outdoor frame arrives.
pub fn has_drift(zone: u16) -> bool {
    leaves(zone).is_some() || meadow(zone) || desert(zone) > 0.0 || coast(zone)
}

/// The wind (yalms a second, y down): its strength by the weather, turning slowly.
pub fn wind(zone: u16, weather: u16, seconds: f32) -> Vec3 {
    let speed = match weather {
        10 => 3.2,
        11 => 5.5,
        8 => 4.0,
        9 => 6.5,
        7 | 15 | 13 => 3.0,
        _ => 1.3,
    };
    let a = wind_phase(zone) + seconds * 0.004 + (seconds * 0.05).sin() * 0.3;
    Vec3::new(a.cos(), 0.0, a.sin()) * speed
}

fn wind_phase(zone: u16) -> f32 {
    zone as f32 * 1.7
}

/// Same settings, time and weather as the active renderer, with the
/// destination's native wind angle, including after the hourly clock wrap.
pub fn trees_across(mut trees: [f32; 4], from: u16, to: u16) -> [f32; 4] {
    if trees[0] != 0.0 {
        let a = trees[3] + (wind_phase(to) - wind_phase(from));
        trees[3] = a.sin().atan2(a.cos());
    }
    trees
}

/// This frame's weather particles: what drifts in this zone and weather, how much, and lit how (night 0 day ..
/// 1 night). Outdoors only. `water` the surface nearby (the caustics' scan), for spray.
pub fn drift(zone: u16, weather: u16, outdoor: bool, night: f32, water: Option<f32>, seconds: f32) -> Vec<Layer> {
    let mut out = Vec::new();
    if !outdoor {
        return out;
    }
    let wet = matches!(weather, 6 | 7 | 14 | 15);
    let snow = matches!(weather, 12 | 13);
    let windy = matches!(weather, 10 | 11);
    let w = wind(zone, weather, seconds);
    let light = 1.0 - 0.75 * night;
    let layer = |kind, density: f32, colours| Layer { kind, density: density.clamp(0.0, 1.0), wind: w, colours, light, water, ronfaure: hd_test_zone(zone) };
    if let Some(c) = leaves(zone).filter(|_| !snow) {
        out.push(layer(Kind::Leaves, if windy { 1.0 } else if wet { 0.35 } else { 0.55 }, c));
    }
    let sand = if matches!(weather, 8 | 9) { 1.0 } else { desert(zone) * if wet { 0.2 } else { 1.0 } * if windy { 2.0 } else { 1.0 } };
    if sand > 0.0 {
        out.push(layer(Kind::Sand, sand, SAND));
    }
    if meadow(zone) && !wet && !snow && !matches!(weather, 8 | 9) {
        out.push(layer(Kind::Pollen, 0.7 * (1.0 - 0.6 * night), POLLEN));
    }
    if coast(zone) && water.is_some() && !snow && !matches!(weather, 8 | 9) {
        out.push(layer(Kind::Spray, if windy || wet { 0.9 } else { 0.4 }, SPRAY));
    }
    out.truncate(crate::render::drift::LAYERS);
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Water caustics
// ---------------------------------------------------------------------------------------------------------------

/// Water surfaces the shader takes at most (zone.wgsl `water`).
pub const WATER_SPOTS: usize = 8;
/// The scan round the camera's target: a grid this many cells across, this far apart (yalms).
const GRID: i32 = 9;
const CELL: f32 = 6.0;
/// Water found this close (yalms) is one spot.
const JOIN: f32 = 10.0;

/// The water round `centre`: up to WATER_SPOTS spots (x, z, surface height, 1), nearest first, from `water_at`
/// (the surface at x, z near a height, client/ground.rs).
pub fn scan(centre: Vec3, water_at: impl Fn(f32, f32, f32) -> Option<f32>) -> Vec<[f32; 4]> {
    let mut found: Vec<(f32, [f32; 4])> = Vec::new();
    let half = (GRID / 2) as f32;
    for i in 0..GRID {
        for j in 0..GRID {
            let x = centre.x + (i as f32 - half) * CELL;
            let z = centre.z + (j as f32 - half) * CELL;
            let Some(h) = water_at(x, z, centre.y) else { continue };
            if found.iter().any(|(_, s)| (s[0] - x).hypot(s[1] - z) < JOIN) {
                continue;
            }
            found.push(((x - centre.x).hypot(z - centre.z), [x, z, h, 1.0]));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().take(WATER_SPOTS).map(|(_, s)| s).collect()
}

/// zone.wgsl's `caustic`: x how many water spots, y the clock (seconds, wrapped), z strength (daylight shows them
/// best), w 0.
pub fn caustic_uniform(spots: usize, clock: f32, strength: f32) -> [f32; 4] {
    if spots == 0 || strength <= 0.0 {
        return [0.0; 4];
    }
    [spots as f32, clock.rem_euclid(1000.0), strength, 0.0]
}

/// Settings > Extras > Trees: which parts are on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Trees {
    pub sway: bool,
    pub leaf_light: bool,
    pub soft_edges: bool,
    pub fade: bool,
    pub far: bool,
    /// Settings' Dappled Sunlight: the sun through the trees on the ground (zone.wgsl `dapple`).
    pub dapple: bool,
}

/// zone.wgsl's `trees`: x the parts on (1 sway, 2 light through the leaves, 4 soft edges, 8 fade in, 16 far, 32 dappled sunlight), y the
/// clock (seconds, wrapped so the sway's sines stay smooth in f32), z the wind's strength (a breeze 1, a gale about
/// 2; indoors and under cover a still 0.15), w its heading in x / z (`wind`).
pub fn trees_uniform(t: Trees, zone: u16, weather: u16, outdoor: bool, seconds: f32) -> [f32; 4] {
    let bits = t.sway as u32
        | (t.leaf_light as u32) << 1
        | (t.soft_edges as u32) << 2
        | (t.fade as u32) << 3
        | (t.far as u32) << 4
        | (t.dapple as u32) << 5;
    if bits == 0 {
        return [0.0; 4];
    }
    let w = wind(zone, weather, seconds);
    let speed = w.length();
    let strength = if outdoor { (speed / 1.3).sqrt().min(2.2) } else { 0.15 };
    [bits as f32, seconds.rem_euclid(3600.0), strength, w.z.atan2(w.x)]
}

/// Settings' Morning Mist and Distance Haze (render/atmos.rs): how much mist (0..1) and haze, and the haze's colour.
/// Mist outdoors at dawn (rising from 04:30, thickest 05:30 to 07:00, gone by 09:00), after rain (as the ground is
/// wet) and in fog; haze outdoors, about a third by day and less at night, the retail fog's colour toward a pale sky
/// blue, warmer when the sun is low. `sun_y`: the sunlight's way's y (down: above the horizon > 0).
/// The zones the new outdoor looks are tried in first (owner 2026-12-16: "i was trying to limit the grass and other hd
/// changes to ronfaure as a test zone first"): West (100) and East (101) Ronfaure. Ground Cover, Dappled Sunlight,
/// Morning Mist and Distance Haze show only here for now; everywhere else stays as the game draws it.
pub fn hd_test_zone(zone: u16) -> bool {
    matches!(zone, 100 | 101)
}

/// The land's sky (zone.wgsl `land`, render/cover.rs): [the clouds' shadows, the meadow, the wind's waves, seconds].
/// Clouds by the weather (none on a clear day, a few on a sunny one, many when cloudy, broken in wind; none under rain,
/// fog or snow, where the sky is all cloud and there's no sun to cast them); the meadow on green ground and its waves
/// with Ground Cover, the waves stronger in a stronger wind (`wind` the trees' strength, 1 a breeze).
pub fn land(weather: u16, clouds_on: bool, meadow_on: bool, wind: f32, seconds: f32) -> [f32; 4] {
    let clouds = if clouds_on {
        match weather {
            // Fair-weather clouds even on a clear day (owner 2026-12-16 saw none on a sunny one), more on a sunny day,
            // most when cloudy
            0 => 0.25,
            1 => 0.38,
            2 => 0.6,
            10 => 0.42,
            11 => 0.48,
            _ => 0.0,
        }
    } else {
        0.0
    };
    let meadow = if meadow_on { 1.0 } else { 0.0 };
    let waves = if meadow_on { 0.55 + 0.45 * (wind - 1.0).clamp(0.0, 1.0) } else { 0.0 };
    [clouds, meadow, waves, seconds.rem_euclid(3600.0)]
}

/// What a morning brings (owner 2026-12-16: "instead of mist or fog every morning in ronfaure ... sometimes there
/// should be no fog, sometimes fog only at ground level and then sometimes fog like it is now"): picked once a
/// Vana'diel day from the day's number, so everyone in the world sees the same morning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Morning {
    /// A clear morning: no mist (heavy dew on the grass instead, render/cover.rs).
    Clear,
    /// A thin mist lying along the ground and in the hollows, the air above it clear.
    Ground,
    /// The full morning mist, a few yalms deep.
    Mist,
}

/// The morning of Vana'diel day `day` (vana seconds / 86400): about a third each.
pub fn morning(day: u64) -> Morning {
    let mut x = (day as u32).wrapping_mul(0x9e37_79b9) ^ ((day >> 32) as u32).wrapping_mul(0x85eb_ca6b) ^ 0x6d2b_79f5;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297a_2d39);
    x ^= x >> 15;
    match x % 100 {
        0..=32 => Morning::Clear,
        33..=67 => Morning::Ground,
        _ => Morning::Mist,
    }
}

/// How dawn-ish it is at `minute` (0 .. 1: rising 04:30-05:30, full to 07:00, gone by 09:00).
pub fn dawn(minute: f32) -> f32 {
    let h = minute / 60.0;
    let rise = ((h - 4.5) / 1.0).clamp(0.0, 1.0);
    let fall = 1.0 - ((h - 7.0) / 2.0).clamp(0.0, 1.0);
    rise.min(fall)
}

/// The dew on the grass (0 .. 1, render/cover.rs): heaviest on a clear morning, lighter under mist, a little after
/// rain; drying off as the morning warms.
pub fn dew(minute: f32, morning: Morning, wet: f32, outdoor: bool) -> f32 {
    if !outdoor {
        return 0.0;
    }
    let h = minute / 60.0;
    let on = ((h - 4.0) / 1.0).clamp(0.0, 1.0) * (1.0 - ((h - 7.5) / 2.0).clamp(0.0, 1.0));
    let k = match morning {
        Morning::Clear => 1.0,
        Morning::Ground => 0.8,
        Morning::Mist => 0.55,
    };
    (on * k).max(wet.clamp(0.0, 1.0) * 0.5)
}

/// The air: (mist, haze, haze colour, how fast the mist thins upward in yalms). `morning` decides the dawn's mist;
/// rain's wet and fog weather bring the full mist whatever the morning.
pub fn atmosphere(minute: f32, weather: u16, wet: f32, outdoor: bool, sun_y: f32, fog: Vec3, night: f32, morning: Morning) -> (f32, f32, Vec3, f32) {
    if !outdoor {
        return (0.0, 0.0, Vec3::ZERO, 2.5);
    }
    let (dawn_amount, dawn_thin) = match morning {
        Morning::Clear => (0.0, 2.5),
        // A thin sheet on the ground: thick where it lies, gone a yalm up
        Morning::Ground => (1.1, 0.6),
        Morning::Mist => (0.85, 2.5),
    };
    let early = dawn_amount * dawn(minute);
    let other = (wet.clamp(0.0, 1.0) * 0.6).max(if weather == 3 { 1.0 } else { 0.0 });
    let (mut mist, thin) = if early > other { (early, dawn_thin) } else { (other, 2.5) };
    if weather == 3 {
        mist = mist.max(1.0);
    }
    let haze = 0.32 * (1.0 - 0.5 * night);
    let sky = Vec3::new(0.66, 0.74, 0.84);
    let mut colour = fog.lerp(sky, 0.5) * (1.0 - 0.55 * night);
    if sun_y > 0.0 && sun_y < 0.3 && night < 0.5 {
        colour = colour.lerp(Vec3::new(0.95, 0.76, 0.56), (1.0 - sun_y / 0.3) * 0.5);
    }
    (mist, haze, colour, thin)
}

/// Keep nearby roots and the shade that actually lands near the player.
/// The first excluded tree sets a continuous fade boundary, even as two
/// trees exchange slots. The shader still samples at most sixteen trees.
pub fn canopy(spots: &[[f32; 4]], centre: Vec3, sun: Vec3) -> ([[f32; 4]; 16], [[f32; 4]; 4]) {
    let mut best = [(40.0_f32, [0.0; 4]); 17];
    for &s in spots {
        if s[3] <= 0.0 { continue; }
        let dx = s[0] - centre.x;
        let dz = s[2] - centre.z;
        let trunk = dx * dx + dz * dz;
        if trunk >= 80.0 * 80.0 { continue; }
        // Inverse of dapple()'s ground-to-canopy projection, with Y down.
        // Reserve a small advantage for nearby trunks and roots.
        let up = centre.y - s[1] + s[3] * 0.65;
        let mut score = trunk.sqrt();
        if sun.y >= 0.1 && up > 0.0 {
            let x = dx + sun.x * (up / sun.y);
            let z = dz + sun.z * (up / sun.y);
            let projected = (x * x + z * z).sqrt() + 2.0;
            // Limit the reach at grazing sun angles without a hard cut.
            score = score.min(projected.max(score - 40.0));
        }
        if score >= best[16].0 || !score.is_finite() { continue; }
        let i = best.partition_point(|b| b.0 <= score);
        if i < 16 { best.copy_within(i..16, i + 1); }
        best[i] = (score, s);
    }
    let mut spots = [[0.0; 4]; 16];
    let mut weights = [[0.0; 4]; 4];
    let edge = best[16].0;
    for (i, &(score, spot)) in best[..16].iter().enumerate() {
        let t = ((edge - score) / (edge * 0.3).clamp(0.5, 6.0)).clamp(0.0, 1.0);
        spots[i] = spot;
        weights[i / 4][i % 4] = t * t * (3.0 - 2.0 * t);
    }
    (spots, weights)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ronfaure_forest_scope() {
        for zone in 0..=u16::MAX {
            assert_eq!(hd_test_zone(zone), zone == 100 || zone == 101);
        }
        for zone in [100, 101, 104, 121, 2, 25, 119] {
            let layers = drift(zone, 1, true, 0.0, None, 5.0);
            let leaf = layers.iter().find(|l| l.kind == Kind::Leaves).unwrap();
            assert_eq!(leaf.ronfaure, matches!(zone, 100 | 101));
        }
        assert_eq!(land(0, true, false, 1.0, 2.0)[1], 0.0);
        assert_eq!(land(0, false, true, 1.0, 2.0)[1], 1.0);
    }

    /// Mist at dawn and after rain, none by day or indoors; haze outdoors, warmer at a low sun.
    #[test]
    fn atmosphere_by_hour_and_weather() {
        let fog = Vec3::new(0.6, 0.65, 0.7);
        let at = |h: f32, w: u16, wet: f32| atmosphere(h * 60.0, w, wet, true, 0.5, fog, 0.0, Morning::Mist);
        assert!(at(6.0, 1, 0.0).0 > 0.8, "dawn");
        assert_eq!(at(12.0, 1, 0.0).0, 0.0, "noon");
        assert!(at(12.0, 1, 0.5).0 > 0.25, "after rain");
        assert_eq!(at(12.0, 3, 0.0).0, 1.0, "fog");
        assert_eq!(atmosphere(360.0, 1, 0.0, false, 0.5, fog, 0.0, Morning::Mist), (0.0, 0.0, Vec3::ZERO, 2.5), "indoors");
        let (_, haze, noon, _) = at(12.0, 1, 0.0);
        assert!(haze > 0.2);
        let (_, _, dusk, _) = atmosphere(18.0 * 60.0, 1, 0.0, true, 0.05, fog, 0.0, Morning::Mist);
        assert!(dusk.x - dusk.z > noon.x - noon.z, "warmer at a low sun");
    }

    /// The mornings: clear, a ground mist (thin: it thins within a yalm) or the full mist, about a third each and the
    /// same for everyone on a day; fog weather and rain's wet bring the full mist on any morning; dew heaviest on a
    /// clear morning and dry by midday.
    #[test]
    fn mornings_vary() {
        let fog = Vec3::new(0.6, 0.65, 0.7);
        let mut n = [0; 3];
        for d in 0..3000u64 {
            n[morning(d) as usize] += 1;
        }
        assert!(n.iter().all(|&k| (800..1300).contains(&k)), "{n:?}");
        assert_eq!(morning(1234), morning(1234));
        let at = |m: Morning, w: u16, wet: f32| atmosphere(6.0 * 60.0, w, wet, true, 0.5, fog, 0.0, m);
        assert_eq!(at(Morning::Clear, 1, 0.0).0, 0.0);
        let (g, _, _, thin) = at(Morning::Ground, 1, 0.0);
        assert!(g > 0.9 && thin < 1.0);
        let (m, _, _, thin) = at(Morning::Mist, 1, 0.0);
        assert!(m > 0.8 && thin > 2.0);
        assert_eq!(at(Morning::Clear, 3, 0.0).0, 1.0, "fog weather all the same");
        assert!(at(Morning::Clear, 1, 0.6).0 > 0.3 && at(Morning::Clear, 1, 0.6).3 > 2.0, "after rain");
        assert!(dew(6.0 * 60.0, Morning::Clear, 0.0, true) > dew(6.0 * 60.0, Morning::Mist, 0.0, true));
        assert_eq!(dew(12.0 * 60.0, Morning::Clear, 0.0, true), 0.0);
        assert_eq!(dew(6.0 * 60.0, Morning::Clear, 0.0, false), 0.0);
    }

    /// The land's sky: clouds by the weather (none on a clear day or under rain), the meadow and its waves with Ground
    /// Cover, stronger waves in a gale, nothing with them off.
    #[test]
    fn land_by_weather() {
        assert!(land(0, true, true, 1.0, 5.0)[0] < land(1, true, true, 1.0, 5.0)[0], "fewer on a clear day");
        assert!(land(2, true, true, 1.0, 5.0)[0] > land(1, true, true, 1.0, 5.0)[0], "cloudy over sunny");
        assert_eq!(land(6, true, true, 1.0, 5.0)[0], 0.0, "rain");
        assert!(land(11, true, true, 2.0, 5.0)[2] > land(1, true, true, 1.0, 5.0)[2]);
        assert_eq!(land(2, false, false, 1.0, 5.0), [0.0, 0.0, 0.0, 5.0]);
    }

    /// The canopies: the nearest sixteen trees, nearest first, none from far off.
    #[test]
    fn canopy_keeps_projected_shade_and_local_roots() {
        let mut spots: Vec<_> = (0..20).map(|i| [8.0 + i as f32, 0.0, 0.0, 10.0]).collect();
        spots.extend([[1., 0., 0., 10.], [-26., 0., 0., 20.]]);
        let (c, w) = canopy(&spots, Vec3::ZERO, Vec3::new(2., 1., 0.).normalize());
        assert_eq!((c[0][0], c[1][0]), (1., -26.));
        assert_eq!(&w[0][..2], &[1., 1.]);
        assert_eq!(canopy(&spots, Vec3::ZERO, Vec3::ZERO).0[1][0], 8.);
    }

    #[test]
    fn canopy_exchange_has_no_full_strength_pop() {
        let mut spots: Vec<_> = (0..15).map(|i| [i as f32, 0., 0., 10.]).collect();
        spots.extend([[-20., 0., 0., 10.], [20., 0., 0., 10.]]);
        for x in [-0.01, 0.01] {
            let (c, w) = canopy(&spots, Vec3::new(x, 0., 0.), Vec3::Y);
            assert!(c[15][0] * x > 0.);
            assert!(w[3][3] < 0.001);
            assert_eq!(w[0][0], 1.);
        }
        let (_, w) = canopy(&[[39.99, 0., 0., 10.]], Vec3::ZERO, Vec3::Y);
        assert!(w[0][0] < 0.001);
    }

    #[test]
    fn canopy_takes_the_nearest_trees() {
        let spots: Vec<[f32; 4]> = (0..30).map(|i| [i as f32 * 2.0, 0.0, 0.0, 20.0]).collect();
        let (c, _) = canopy(&spots, Vec3::new(10.0, 0.0, 0.0), Vec3::Y);
        assert_eq!(c[0][0], 10.0);
        assert!(c.iter().all(|s| s[3] > 0.0));
        assert!(c.iter().all(|s| (s[0] - 10.0).abs() <= 20.0));
        assert_eq!(canopy(&spots, Vec3::new(500.0, 0.0, 0.0), Vec3::Y).0, [[0.0; 4]; 16]);
    }

    /// The tree parts as bits; off is all zero (retail's trees); a gale bends them harder than a breeze; indoors
    /// they barely move.
    #[test]
    fn windurst_canopy_handoff() {
        let opts = Trees { sway: true, leaf_light: true, soft_edges: true, fade: true, ..Default::default() };
        for (from, to) in [(238, 239), (238, 240), (239, 241), (240, 241), (238, 115), (240, 115), (241, 116)]
            .into_iter().flat_map(|(a, b)| [(a, b), (b, a)]) {
            assert_eq!(trees_across([0.0; 4], from, to), [0.0; 4]);
            for time in [25.0, 3599.9, 3600.1, 8900.0] {
                let before = trees_across(trees_uniform(opts, from, 1, true, time), from, to);
                let after = trees_uniform(opts, to, 1, true, time);
                assert_eq!(&before[..2], &after[..2]);
                assert!((before[2] - after[2]).abs() < 1e-5);
                assert!((before[3] - after[3]).cos() > 0.999999);
            }
        }
    }

    #[test]
    fn trees_uniform_bits_and_wind() {
        assert_eq!(trees_uniform(Trees::default(), 100, 1, true, 5.0), [0.0; 4]);
        let all = Trees { sway: true, leaf_light: true, soft_edges: true, fade: true, far: true, dapple: true };
        let calm = trees_uniform(all, 100, 1, true, 5.0);
        assert_eq!(calm[0] as u32, 63);
        assert!((calm[2] - 1.0).abs() < 1e-4, "{calm:?}");
        let gale = trees_uniform(all, 100, 11, true, 5.0);
        assert!(gale[2] > 1.8, "{gale:?}");
        let inside = trees_uniform(Trees { sway: true, ..Default::default() }, 100, 11, false, 5.0);
        assert_eq!(inside[0] as u32, 1);
        assert!(inside[2] < 0.2);
        let w = wind(100, 1, 5.0);
        assert!((calm[3] - w.z.atan2(w.x)).abs() < 1e-5);
        assert!(trees_uniform(all, 100, 1, true, 7300.0)[1] < 3600.0);
    }

    #[test]
    fn the_sun_rises_east_stands_south_and_sets_west() {
        let dawn = to_sun(360.0);
        assert!(dawn.x > 0.99 && elevation(dawn).abs() < 0.01, "east on the horizon at 06:00: {dawn}");
        let noon = to_sun(720.0);
        assert!((elevation(noon).to_degrees() - (90.0 - LAT)).abs() < 0.1, "50 degrees up at noon");
        assert!(noon.z < 0.0, "due south (z north): {noon}");
        let dusk = to_sun(1080.0);
        assert!(dusk.x < -0.99 && elevation(dusk).abs() < 0.01, "west at 18:00");
        assert!(elevation(to_sun(0.0)) < 0.0, "under the world at midnight");
        // Smooth: no jumps minute to minute
        for m in 0..1440 {
            let a = to_sun(m as f32);
            let b = to_sun(m as f32 + 1.0);
            assert!(a.dot(b) > 0.9999, "a smooth arc at {m}");
        }
    }

    #[test]
    fn light_comes_from_the_body_that_is_up_and_never_grazes() {
        let (sun, moon) = sun_moon(720.0);
        assert!(sun.y > 0.0 && moon.y > 0.0, "light travels down");
        assert!((sun + to_sun(720.0)).length() < 1e-4, "the noon sun unlifted");
        let (sun, _) = sun_moon(362.0);
        assert!((elevation(-sun).to_degrees() - LOW).abs() < 0.01, "the dawn sun lifted to LOW");
        let (_, moon) = sun_moon(0.0);
        assert!(elevation(-moon).to_degrees() > 45.0, "the moon high at midnight");
    }

    #[test]
    fn the_low_sun_is_golden() {
        assert!(golden(372.0) > 0.8);
        assert_eq!(golden(720.0), 0.0);
        assert_eq!(golden(0.0), 0.0);
        let w = warm(Vec3::ONE, 1.0);
        assert!(w.x > 1.0 && w.z < 1.0);
    }

    #[test]
    fn sun_on_screen_and_behind() {
        let cam = crate::render::Camera { eye: Vec3::ZERO, target: Vec3::new(0.0, 0.0, -1.0), up: Vec3::NEG_Y, fov_y: 0.8 };
        let vp = cam.view_proj(1.0);
        let (u, v) = sun_on_screen(vp, cam.eye, Vec3::new(0.0, 0.0, -1.0)).unwrap();
        assert!((u - 0.5).abs() < 1e-3 && (v - 0.5).abs() < 1e-3, "straight ahead: the middle");
        let (_, v) = sun_on_screen(vp, cam.eye, Vec3::new(0.0, -0.3, -1.0).normalize()).unwrap();
        assert!(v < 0.5, "above the view's middle: higher on the screen");
        assert!(sun_on_screen(vp, cam.eye, Vec3::new(0.0, 0.0, 1.0)).is_none(), "behind: none");
    }

    #[test]
    fn passes_by_setting_and_sky() {
        let cam = crate::render::Camera {
            eye: Vec3::ZERO,
            target: -to_sun(400.0) * -1.0,
            up: Vec3::NEG_Y,
            fov_y: 0.8,
        };
        let mut f = Frame {
            shafts: true,
            bloom: true,
            minute: 400.0,
            view_proj: cam.view_proj(1.6),
            eye: cam.eye,
            outdoor: true,
            sun_colour: Vec3::new(0.8, 0.7, 0.6),
            cloud: 0.0,
            after_rain: 0.0,
            night: 0.0,
        };
        let p = passes(&f);
        assert_eq!(p.iter().map(|w| w.1.as_str()).collect::<Vec<_>>(), ["shafts", "bloom"]);
        assert!(p[0].4[0][2] > 0.3, "facing the low sun: strong shafts");
        f.minute = 0.0;
        assert_eq!(passes(&f).len(), 1, "no shafts at night");
        f.minute = 400.0;
        f.outdoor = false;
        assert_eq!(passes(&f).len(), 1, "none indoors");
        f.outdoor = true;
        f.shafts = false;
        f.bloom = false;
        assert!(passes(&f).is_empty(), "both off");
    }

    #[test]
    fn fog_by_weather_and_distance() {
        assert_eq!(fog(1, Some(300.0), true), 0.0);
        assert!(fog(18, Some(300.0), true) == 1.0 && fog(3, None, true) > 0.8);
        assert!(fog(6, None, true) > 0.2 && fog(6, None, true) < fog(3, None, true));
        assert!(fog(1, Some(60.0), true) > 0.4, "a zone's own close fog");
        assert_eq!(fog(18, Some(30.0), false), 0.0, "not indoors");
    }

    #[test]
    fn dune_storm_does_not_sweep_spray_across_the_beach() {
        for weather in [8, 9] {
            let layers = drift(103, weather, true, 0.0, Some(0.0), 45.0);
            assert_eq!(layers.len(), 1);
            assert_eq!(layers[0].kind, Kind::Sand);
        }
        assert!(drift(103, 1, true, 0.0, Some(0.0), 45.0).iter().any(|l| l.kind == Kind::Spray));
    }

    #[test]
    fn particles_by_zone_and_weather() {
        let kinds = |z, w, water| drift(z, w, true, 0.0, water, 10.0).iter().map(|l| l.kind).collect::<Vec<_>>();
        assert_eq!(kinds(100, 1, None), [Kind::Leaves], "Ronfaure's leaves");
        assert_eq!(kinds(102, 1, None), [Kind::Pollen], "La Theine's pollen");
        assert!(kinds(102, 6, None).is_empty(), "no pollen in the rain");
        assert_eq!(kinds(114, 1, None), [Kind::Sand], "Altepa's sand");
        assert_eq!(kinds(236, 1, Some(-2.0)), [Kind::Spray], "spray at the docks");
        assert!(kinds(236, 1, None).is_empty(), "none away from the water");
        assert_eq!(kinds(107, 9, None)[0], Kind::Sand, "a sand storm anywhere");
        assert!(drift(100, 1, false, 0.0, None, 0.0).is_empty(), "nothing indoors");
        let calm = drift(100, 1, true, 0.0, None, 0.0)[0].density;
        let gale = drift(100, 11, true, 0.0, None, 0.0)[0].density;
        assert!(gale > calm, "more leaves in a gale");
        assert!(wind(100, 11, 0.0).length() > wind(100, 1, 0.0).length() * 3.0);
        assert!(drift(100, 1, true, 1.0, None, 0.0)[0].light < 0.5, "dim at night");
        assert!(drift(103, 7, true, 0.0, Some(0.0), 0.0).len() <= crate::render::drift::LAYERS);
    }

    #[test]
    fn water_round_the_camera() {
        // A river along x = 10 .. 20 at height -7; dry elsewhere
        let water = |x: f32, _z: f32, _y: f32| (10.0..=20.0).contains(&x).then_some(-7.0);
        let spots = scan(Vec3::new(0.0, -5.0, 0.0), water);
        assert!(!spots.is_empty() && spots.len() <= WATER_SPOTS);
        assert!(spots.iter().all(|s| (10.0..=20.0).contains(&s[0]) && s[2] == -7.0));
        for (i, a) in spots.iter().enumerate() {
            for b in &spots[i + 1..] {
                assert!((a[0] - b[0]).hypot(a[1] - b[1]) >= JOIN, "spots apart");
            }
        }
        assert!(scan(Vec3::ZERO, |_, _, _| None).is_empty());
        assert_eq!(caustic_uniform(0, 5.0, 1.0), [0.0; 4]);
        assert_eq!(caustic_uniform(3, 5.0, 0.5), [3.0, 5.0, 0.5, 0.0]);
    }
}
