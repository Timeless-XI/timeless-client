//! Timeless XI (Settings' Water Reflections, client/timeless/daylight.rs): living water. A pass over the finished
//! scene (before the mods' passes) that finds the water's surface where the water surfaces round the camera lie
//! (the collision's type-9 floors, the same spots as the caustics) and draws it anew:
//!
//! * reflections: the reflected ray marched across the screen against the depth buffer, so the water mirrors the
//!   buildings, trees, lamps and halos around it (and the sky where the ray finds it); where it finds nothing on
//!   screen the water keeps what was drawn,
//! * ripples: an animated wavy surface that bends the reflections and catches the sun in glints,
//! * depth: where the water's own mesh doesn't hide the bed, the water is murky as retail draws it (a dark green-grey
//!   that hides most of the bed even where it's shallow, more the deeper it is), not glass over a pale bed,
//! * the shore: the water fades in over its first hand's depth instead of stopping in a hard line, with a thin, faint
//!   waterline where it meets the bank and round what stands in it (not foam over the whole of a shallow stream).
//!
//! The water is found per pixel: the eye ray meets a spot's surface (a plane at its height) in front of whatever the
//! depth buffer holds there.

use super::Gpu;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

/// The water spots the pass takes (client/timeless/daylight.rs WATER_SPOTS).
pub const SPOTS: usize = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    inv_view_proj: [[f32; 4]; 4],
    /// The eye, w 1 to preserve dry bank pixels in Ronfaure.
    eye: [f32; 4],
    /// The way the sunlight travels (y down), w its strength (0 at night).
    sun: [f32; 4],
    /// x seconds, y how many spots, z strength, w the night (0 day .. 1 night).
    params: [f32; 4],
    /// x the target's width, y height, z 1 when the target is sRGB (the scene is linear), w 1 over Valkurm surf.
    size: [f32; 4],
    /// Each spot: x, z, the surface height, its reach (yalms).
    water: [[f32; 4]; SPOTS],
}

const WGSL: &str = r#"
struct U {
  view_proj: mat4x4<f32>,
  inv_view_proj: mat4x4<f32>,
  eye: vec4<f32>,
  sun: vec4<f32>,
  params: vec4<f32>,
  size: vec4<f32>,
  water: array<vec4<f32>, 8>,
};
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var<uniform> u: U;
@group(0) @binding(3) var depth: texture_depth_2d;

struct VsOut { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> VsOut {
  let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
  var o: VsOut;
  o.pos = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
  o.uv = vec2<f32>(p.x, 1.0 - p.y);
  return o;
}

fn world_at(uv: vec2<f32>, d: f32) -> vec3<f32> {
  let ndc = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0);
  let w = u.inv_view_proj * ndc;
  return w.xyz / w.w;
}

fn to_screen(p: vec3<f32>) -> vec3<f32> {
  let c = u.view_proj * vec4<f32>(p, 1.0);
  let n = c.xyz / c.w;
  return vec3<f32>(n.x * 0.5 + 0.5, 0.5 - n.y * 0.5, n.z);
}

fn hash2(p: vec2<f32>) -> f32 {
  return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), w.x), mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), w.x), w.y);
}

// The surface's slope (x, z) at a point: standing swells that rise and fall in place (each is two equal trains running
// opposite ways, so nothing travels: a travelling train streams along a structure's reflection and reads as water
// running away from it), and fine ripples shimmering in place on them
fn waves(p: vec2<f32>, t: f32) -> vec2<f32> {
  var g = vec2<f32>(0.0);
  var dirs = array<vec2<f32>, 4>(vec2<f32>(1.0, 0.3), vec2<f32>(-0.4, 1.0), vec2<f32>(0.7, -0.8), vec2<f32>(-1.0, -0.2));
  var freqs = array<f32, 4>(0.9, 1.4, 2.3, 3.7);
  var speeds = array<f32, 4>(0.35, 0.45, 0.6, 0.8);
  var amps = array<f32, 4>(0.04, 0.03, 0.02, 0.012);
  for (var k = 0; k < 4; k = k + 1) {
    let d = normalize(dirs[k]);
    // cos(x + wt) + cos(x - wt) = 2 cos(x) cos(wt): up and down where it is; each swell keeps its own beat
    let x = dot(p, d) * freqs[k] + f32(k) * 1.7;
    g = g + d * sin(x) * cos(t * speeds[k] + f32(k) * 2.3) * amps[k] * freqs[k];
  }
  let e = 0.15;
  // In place: the pattern sways a little about where it is rather than sliding off one way
  let sway = vec2<f32>(sin(t * 0.31), cos(t * 0.23)) * 0.35;
  let n0 = noise2(p * 2.5 + sway);
  let nx = noise2((p + vec2<f32>(e, 0.0)) * 2.5 + sway);
  let nz = noise2((p + vec2<f32>(0.0, e)) * 2.5 + sway);
  g = g + vec2<f32>(nx - n0, nz - n0) / e * 0.02;
  return g;
}

@fragment fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let c = textureSample(scene, samp, in.uv);
  let count = u32(u.params.y);
  if (count == 0u) { return c; }
  let px = vec2<i32>(in.pos.xy);
  let d0 = textureLoad(depth, px, 0);
  // At the Dunes the ocean mesh already supplies the surf colour. The
  // collision scan covers only a few yards of it, and never defines sky.
  let surf = u.size.w > 0.5;
  if (surf && d0 >= 1.0) { return textureLoad(scene, px, 0); }
  let eye = u.eye.xyz;
  let far = world_at(in.uv, select(d0, 0.999999, d0 >= 1.0));
  let ray = normalize(far - eye);
  let scene_dist = select(length(far - eye), 1e9, d0 >= 1.0);

  // Which spot's surface this pixel's ray meets first, in front of what was drawn
  var hit = false;
  var level = 0.0;
  var reach = 0.0;
  var t_hit = 0.0;
  var best = 1e9;
  for (var i = 0u; i < 8u; i = i + 1u) {
    if (i >= count) { break; }
    let s = u.water[i];
    // The eye must be above the surface (y down) and the ray heading down onto it
    if (eye.y >= s.z || ray.y <= 0.0) { continue; }
    let t = (s.z - eye.y) / ray.y;
    if (t <= 0.0 || t > scene_dist + 0.35) { continue; }
    let q = eye + ray * t;
    let h = length(q.xz - s.xy);
    if (h > s.w) { continue; }
    let r = 1.0 - smoothstep(s.w * 0.6, s.w, h);
    // Spots of one pond share its surface: the strongest cover there wins (Dec 15: taking the first spot's alone showed
    // its fading rim as a ring inside the pond wherever the next spot covered that water fully)
    if (hit && abs(t - best) < 0.05) {
      reach = max(reach, r);
    } else if (t < best) {
      best = t;
      hit = true;
      level = s.z;
      reach = r;
      t_hit = t;
    }
  }
  // Dry pixels already exist in the loaded target. Avoid filtering them a second time.
  if (!hit && (surf || u.eye.w > 0.5)) { return textureLoad(scene, px, 0); }
  if (!hit) { return c; }

  // Preserve the beach up to the depth tolerance of the sloping bank.
  if (surf && (far.y <= level + 0.09 || t_hit >= 24.0)) { return textureLoad(scene, px, 0); }
  if (u.eye.w > 0.5 && d0 < 1.0 && far.y <= level - 0.02) { return textureLoad(scene, px, 0); }
  let tsec = u.params.x;
  let q = eye + ray * t_hit;
  let slope = waves(q.xz, tsec);
  let n = normalize(vec3<f32>(slope.x, -1.0, slope.y));
  let r = reflect(ray, n);
  // The reflection takes the ripples at a third: full-strength ripples smear what's mirrored into streaks that seem to
  // pour away from the walls and posts standing in the water
  // (A fifth since Dec 14: at a third, the bright gaps in the reflected leaves wriggled into lines like crinkled foil)
  let rn = normalize(vec3<f32>(slope.x * 0.2, -1.0, slope.y * 0.2));
  let rr = reflect(ray, rn);
  let cosv = clamp(dot(-ray, n), 0.0, 1.0);

  // The reflection: march across the screen. A hit is homed in on (six halvings) so mirrored trunks and banks keep
  // clean edges; a ray that leaves the top of the screen (up into the canopy and sky over a stream, most of them)
  // takes the colour at the top of the screen where it left, as the trees and sky above are there.
  var refl = c.rgb;
  var found = 0.0;
  var p = q + rr * 0.3;
  var prev = p;
  var stride = 0.6;
  var last = to_screen(p);
  for (var k = 0; k < 40; k = k + 1) {
    prev = p;
    p = p + rr * stride;
    stride = stride * 1.12;
    let s = to_screen(p);
    if (s.x < 0.0 || s.x > 1.0 || s.y < 0.0 || s.y > 1.0 || s.z <= 0.0 || s.z >= 1.0) {
      if (s.y < 0.0 && rr.y < 0.0 && s.z > 0.0 && k > 1) {
        // Off the top: carried on to the edge along the ray's way across the screen
        // A soft patch of it, not the one pixel (owner, 2026-12-14: every ray in a column took the same few pixels
        // and the water filled with streaks)
        let way = s.xy - last.xy;
        let along = clamp(last.y / max(last.y - s.y, 1e-4), 0.0, 1.0);
        let at = clamp(last.xy + way * along, vec2<f32>(0.002), vec2<f32>(0.998));
        var sum = vec3<f32>(0.0);
        for (var j = 0; j < 9; j = j + 1) {
          let o = vec2<f32>(f32(j % 3) - 1.0, f32(j / 3)) * vec2<f32>(0.05, 0.045);
          sum = sum + textureSampleLevel(scene, samp, clamp(at + o + vec2<f32>(0.0, 0.01), vec2<f32>(0.002), vec2<f32>(0.998)), 0.0).rgb;
        }
        refl = sum / 9.0;
        let side = min(at.x, 1.0 - at.x);
        found = 0.4 * smoothstep(0.0, 0.1, side);
      }
      break;
    }
    last = s;
    let sd = textureLoad(depth, vec2<i32>(s.xy * u.size.xy), 0);
    if (sd >= 1.0) {
      // Open sky along the ray: the sky's colour there
      if (rr.y < 0.0 && k > 3) {
        refl = textureSampleLevel(scene, samp, s.xy, 0.0).rgb;
        found = 0.85;
        break;
      }
      continue;
    }
    if (s.z > sd) {
      // Behind what's drawn there: a hit, if not too far behind (a thin object, not a wall far in front)
      let wp = world_at(s.xy, sd);
      if (length(wp - p) < stride * 2.5 + 0.5) {
        // Homed in on between the last step in front and this one behind
        var a = prev;
        var b = p;
        for (var j = 0; j < 6; j = j + 1) {
          let m = (a + b) * 0.5;
          let ms = to_screen(m);
          let md = textureLoad(depth, vec2<i32>(clamp(ms.xy, vec2<f32>(0.0), vec2<f32>(0.9999)) * u.size.xy), 0);
          if (ms.z > md) { b = m; } else { a = m; }
        }
        let hs = to_screen(b);
        let at = clamp(hs.xy, vec2<f32>(0.0), vec2<f32>(1.0));
        // Softer the further the reflection travels, as rippled water blurs what it mirrors
        let blur = min(0.0015 + length(b - q) * 0.00025, 0.008);
        var sum = textureSampleLevel(scene, samp, at, 0.0).rgb * 2.0;
        for (var j = 0; j < 4; j = j + 1) {
          let a2 = f32(j) * 1.5708 + 0.785;
          sum = sum + textureSampleLevel(scene, samp, clamp(at + vec2<f32>(cos(a2), sin(a2)) * blur, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).rgb;
        }
        refl = sum / 6.0;
        let edge = min(min(at.x, 1.0 - at.x), min(at.y, 1.0 - at.y));
        found = smoothstep(0.0, 0.08, edge);
        break;
      }
    }
  }

  // What lies under: the bed (when the water's mesh doesn't hide it) seen through murky water, as retail's dark
  // green-grey streams and ponds: a good part of it hidden even in the shallows, nearly all of it where it's deep.
  var under = c.rgb;
  let deep = select((far.y - level), 0.0, d0 >= 1.0);
  let night = u.params.w;
  let tint = mix(vec3<f32>(0.09, 0.12, 0.10), vec3<f32>(0.02, 0.04, 0.05), night);
  if (!surf && deep > 0.02) {
    let k = 0.5 + 0.42 * (1.0 - exp(-deep * 1.5));
    // Give submerged beds a little more depth while retaining the surface reflections.
    let absorption = select(0.0, 0.067 * smoothstep(0.10, 0.42, deep), u.eye.w > 0.5);
    under = mix(under, tint, clamp(k + absorption, 0.0, 0.92));
  }
  // The shore: where what's drawn is the water mesh itself (deep about 0) the water is whole; over the bed it fades
  // in over its first 0.3 yalms of depth; on the bank (drawn above the surface) there is none, so no hard line
  // Leave a short transition at the bank for depth reconstruction error on slopes.
  // An actual surface mesh at zero depth still receives full reflections.
  let start = select(0.02, 0.09, u.eye.w > 0.5);
  let bank = select(smoothstep(start, 0.3, deep), 1.0, abs(deep) < 0.02 || d0 >= 1.0);
  // One continuous ramp through the mesh and shallow bed. Keep sky,
  // above-water objects and the distant painted sea intact.
  let shore = select(bank, smoothstep(0.09, 0.32, deep) * (1.0 - smoothstep(5.0, 24.0, t_hit)), surf);
  if ((surf || u.eye.w > 0.5) && shore == 0.0) { return textureLoad(scene, px, 0); }
  // Still, dark water mirrors well: about a third looking straight down, nearly all at a low angle (owner,
  // 2026-12-14: at the old fresnel's 18% the reflections were hardly seen); what it mirrors a shade darker and
  // greener, as through the water's own colour
  let mirror = clamp(0.3 + 0.7 * pow(1.0 - cosv, 3.0), 0.0, 0.9);
  let seen = mix(refl, refl * vec3<f32>(0.82, 0.9, 0.86), 0.6);
  var rgb = mix(under, seen, mirror * found);
  // Where nothing was found on screen, a little of the water's colour so it still reads as water
  if (!surf) { rgb = mix(rgb, mix(rgb, tint, 0.25), (1.0 - found) * 0.4); }

  // Sun glints on the ripples
  let sun = normalize(u.sun.xyz);
  let glint = pow(max(dot(r, -sun), 0.0), 220.0) * u.sun.w;
  rgb = rgb + vec3<f32>(1.0, 0.95, 0.85) * glint * 1.4;

  // A thin waterline where it meets the bank and round what stands in it: a faint, broken pale edge that laps where
  // it is (no drift: still water has no current), only in the first 0.15 yalms of depth
  if (deep > 0.02 && deep < 0.15) {
    let lap = vec2<f32>(sin(tsec * 0.4), cos(tsec * 0.33)) * 0.25;
    let f = noise2(q.xz * 9.0 + lap);
    let band = 1.0 - (deep - 0.02) / 0.13;
    let line = band * band * smoothstep(0.35, 0.7, f);
    let lit = mix(vec3<f32>(0.78, 0.82, 0.80), vec3<f32>(0.22, 0.25, 0.28), night);
    rgb = mix(rgb, lit, line * 0.22);
  }

  let strength = clamp(u.params.z, 0.0, 1.0) * reach * shore * select(1.0, 0.24, surf);
  return vec4<f32>(mix(c.rgb, rgb, strength), c.a);
}
"#;

pub struct WaterFx {
    format: wgpu::TextureFormat,
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    copy: Option<(wgpu::Texture, wgpu::TextureView)>,
    group: super::BindCache<(wgpu::TextureView, wgpu::TextureView)>,
}

/// One frame's water, as the pass takes it.
pub struct Frame {
    pub preserve_bank: bool,
    pub surf: bool,
    pub view_proj: Mat4,
    pub eye: Vec3,
    /// The way the sunlight travels, and its strength (0 at night).
    pub sun: Vec3,
    pub sun_strength: f32,
    pub seconds: f32,
    pub strength: f32,
    pub night: f32,
    /// x, z, the surface height, the reach.
    pub water: Vec<[f32; 4]>,
}

impl WaterFx {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let d = &gpu.device;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                entry(
                    2,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    3,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
            ],
        });
        let pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("water"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("water"),
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let pipeline = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("water"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let uniform = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("water"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { format, layout, pipeline, sampler, uniform, copy: None, group: Default::default() }
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// The pass over `view` (the scene's plain view of `tex`), reading a copy of the scene and its depth.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        tex: &wgpu::Texture,
        view: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        f: &Frame,
    ) {
        if f.water.is_empty() || f.strength <= 0.0 {
            return;
        }
        let (w, h) = (tex.width(), tex.height());
        if self.copy.as_ref().is_none_or(|(t, _)| t.width() != w || t.height() != h || t.format() != tex.format()) {
            let t = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("water copy"),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: tex.format(),
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[self.format],
            });
            let v = t.create_view(&wgpu::TextureViewDescriptor { format: Some(self.format), ..Default::default() });
            self.copy = Some((t, v));
            self.group.clear();
        }
        let Some((copy, copy_view)) = &self.copy else { return };
        let mut water = [[0.0f32; 4]; SPOTS];
        for (slot, s) in water.iter_mut().zip(&f.water) {
            *slot = *s;
        }
        let u = Uniforms {
            view_proj: f.view_proj.to_cols_array_2d(),
            inv_view_proj: f.view_proj.inverse().to_cols_array_2d(),
            eye: [f.eye.x, f.eye.y, f.eye.z, f.preserve_bank as u32 as f32],
            sun: [f.sun.x, f.sun.y, f.sun.z, f.sun_strength],
            params: [f.seconds.rem_euclid(1000.0), f.water.len().min(SPOTS) as f32, f.strength, f.night],
            size: [w as f32, h as f32, self.format.is_srgb() as u32 as f32, f.surf as u32 as f32],
            water,
        };
        super::Put::put(&gpu.queue, &self.uniform, 0, bytemuck::bytes_of(&u));
        enc.copy_texture_to_texture(
            tex.as_image_copy(),
            copy.as_image_copy(),
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        let group = self.group.get((copy_view.clone(), depth.clone()), || {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("water"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(copy_view) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                    wgpu::BindGroupEntry { binding: 2, resource: self.uniform.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(depth) },
                ],
            })
        });
        let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("water"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rp.set_pipeline(&self.pipeline);
        rp.set_bind_group(0, &group, &[]);
        rp.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn water_shader_is_valid() {
        let m = wgpu::naga::front::wgsl::parse_str(super::WGSL).expect("water.wgsl parses");
        wgpu::naga::valid::Validator::new(Default::default(), wgpu::naga::valid::Capabilities::all())
            .validate(&m)
            .expect("water.wgsl validates");
    }

    /// A stream in a channel drawn analytically (pale blotchy bed, green banks, sky), then the water pass over it:
    /// with WATER_PREVIEW set the picture is written there (raw RGBA, 480 x 270) to look at. The shore must fade
    /// (no water drawn over the bank) and the bed must be mostly hidden in the middle of the stream.
    #[test]
    fn water_over_a_stream() {
        draw_water(false);
    }

    #[test]
    fn surf_preserves_bed_and_bank() {
        draw_water(true);
    }

    fn draw_water(surf: bool) {
        use super::super::Gpu;
        let Ok(gpu) = Gpu::headless() else { eprintln!("water test skipped: no GPU"); return };
        // GL (the container's software adapter) can't load from a depth texture: the game's Vulkan / DX12 can
        if gpu.adapter.get_info().backend == wgpu::Backend::Gl {
            eprintln!("water test skipped: GL");
            return;
        }
        eprintln!("water test backend {:?}", gpu.adapter.get_info().backend);
        let (w, h) = (480u32, 270u32);
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let eye = glam::Vec3::new(0.6, -2.4, -9.0);
        let cam = super::super::Camera { eye, target: glam::Vec3::new(0.0, 0.6, 8.0), up: glam::Vec3::NEG_Y, fov_y: 0.9 };
        let vp = cam.view_proj(w as f32 / h as f32);
        let tex = |fmt, usage| {
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: fmt,
                usage,
                view_formats: &[],
            })
        };
        let color = tex(
            format,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let depth = tex(
            wgpu::TextureFormat::Depth32Float,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let (cv, dv) = (color.create_view(&Default::default()), depth.create_view(&Default::default()));
        // The scene: each pixel's ray marched to the ground (banks at y 0, the bed 0.6 down in |x| < 3, sloping up
        // to the banks by |x| 4), coloured and given its depth
        let src = format!(
            r#"
const VP = mat4x4<f32>({vp});
const IVP = mat4x4<f32>({ivp});
const EYE = vec3<f32>({ex}, {ey}, {ez});
struct O {{ @location(0) c: vec4<f32>, @builtin(frag_depth) d: f32 }};
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
  let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
  return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}}
fn ground(x: f32) -> f32 {{ return 0.6 * (1.0 - smoothstep(3.0, 4.0, abs(x))); }}
fn h(p: vec2<f32>) -> f32 {{ return fract(sin(dot(floor(p), vec2<f32>(127.1, 311.7))) * 43758.5453); }}
@fragment fn fs(@builtin(position) pos: vec4<f32>) -> O {{
  let uv = pos.xy / vec2<f32>({w}.0, {h}.0);
  let ndc = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 1.0, 1.0);
  let far = IVP * ndc;
  let ray = normalize(far.xyz / far.w - EYE);
  var o: O;
  o.c = vec4<f32>(0.62, 0.68, 0.74, 1.0);
  o.d = 1.0;
  var t = 0.2;
  for (var k = 0; k < 600; k++) {{
    let p = EYE + ray * t;
    if (p.y >= ground(p.x)) {{
      let bed = 1.0 - smoothstep(2.8, 3.6, abs(p.x));
      let blot = step(0.55, h(p.xz * 1.3)) * 0.35 + h(p.xz * 4.0) * 0.1;
      let bedc = vec3<f32>(0.42, 0.42, 0.38) + blot;
      let bank = vec3<f32>(0.30, 0.42, 0.20) + h(p.xz * 6.0) * 0.06;
      o.c = vec4<f32>(mix(bank, bedc, bed), 1.0);
      let c = VP * vec4<f32>(p, 1.0);
      o.d = c.z / c.w;
      break;
    }}
    t = t + 0.03 + t * 0.01;
    if (t > 200.0) {{ break; }}
  }}
  return o;
}}
"#,
            vp = vp.to_cols_array().map(|v| format!("{v:.8}")).join(", "),
            ivp = vp.inverse().to_cols_array().map(|v| format!("{v:.8}")).join(", "),
            ex = eye.x,
            ey = eye.y,
            ez = eye.z,
        );
        let module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(src.into()) });
        let pipe = gpu.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &cv,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &dv,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_pipeline(&pipe);
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
        let read = |gpu: &Gpu| {
            let row = (w * 4).div_ceil(256) * 256;
            let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: (row * h) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            enc.copy_texture_to_buffer(
                color.as_image_copy(),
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
            (0..h).flat_map(|y| d[(y * row) as usize..(y * row + w * 4) as usize].to_vec()).collect::<Vec<u8>>()
        };
        let before = read(&gpu);
        let mut fx = super::WaterFx::new(&gpu, format);
        let frame = super::Frame {
            preserve_bank: !surf,
            surf,
            view_proj: vp,
            eye,
            sun: glam::Vec3::new(0.3, 0.9, 0.3).normalize(),
            sun_strength: 1.0,
            seconds: 3.0,
            strength: 1.0,
            night: 0.0,
            // The surface 0.15 under the banks' top
            water: vec![[0.0, 6.0, 0.15, 60.0]],
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        fx.draw(&gpu, &mut enc, &color, &cv, &dv, &frame);
        gpu.queue.submit([enc.finish()]);
        let after = read(&gpu);
        if let Ok(path) = std::env::var("WATER_PREVIEW") {
            let mut both = before.clone();
            both.extend_from_slice(&after);
            std::fs::write(path, both).unwrap();
        }
        let px = |v: &[u8], x: u32, y: u32| {
            let i = ((y * w + x) * 4) as usize;
            [v[i] as f32, v[i + 1] as f32, v[i + 2] as f32]
        };
        let luma = |c: [f32; 3]| 0.3 * c[0] + 0.55 * c[1] + 0.15 * c[2];
        // The middle of the stream near the camera: the pale bed mostly hidden by murk
        let (mx, my) = (w / 2, h - 30);
        if surf {
            assert!(luma(px(&after, mx, my)) >= luma(px(&before, mx, my)) * 0.75);
            assert_eq!(px(&before, mx, 1), px(&after, mx, 1));
        } else {
            assert!(luma(px(&after, mx, my)) < luma(px(&before, mx, my)) * 0.7, "{:?} -> {:?}", px(&before, mx, my), px(&after, mx, my));
        }
        // The bank beside it: untouched (no water drawn over what stands above the surface)
        let bank = (0..w).find(|&x| px(&before, x, my)[1] > px(&before, x, my)[0] * 1.2).unwrap();
        assert_eq!(px(&before, bank, my), px(&after, bank, my));
    }

    #[test]
    fn uniforms_layout() {
        assert_eq!(std::mem::size_of::<super::Uniforms>(), 64 * 2 + 16 * 4 + 16 * super::SPOTS);
    }
}
