//! Timeless XI (Settings' Water Reflections, client/timeless/daylight.rs): living water. A pass over the finished
//! scene (before the mods' passes) that finds the water's surface where the water surfaces round the camera lie
//! (the collision's type-9 floors, the same spots as the caustics) and draws it anew:
//!
//! * reflections: the reflected ray marched across the screen against the depth buffer, so the water mirrors the
//!   buildings, trees, lamps and halos around it (and the sky where the ray finds it); where it finds nothing on
//!   screen the water keeps what was drawn,
//! * ripples: an animated wavy surface that bends the reflections and catches the sun in glints,
//! * depth: where the water's own mesh doesn't hide the bed, the deeper it is the darker and bluer, and white foam
//!   rides where it is shallow against the shore and round what stands in it.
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
    /// The eye, w 0.
    eye: [f32; 4],
    /// The way the sunlight travels (y down), w its strength (0 at night).
    sun: [f32; 4],
    /// x seconds, y how many spots, z strength, w the night (0 day .. 1 night).
    params: [f32; 4],
    /// x the target's width, y height, z 1 when the target is sRGB (the scene is linear), w 0.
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
    if (t < best) {
      best = t;
      hit = true;
      level = s.z;
      reach = 1.0 - smoothstep(s.w * 0.7, s.w, h);
      t_hit = t;
    }
  }
  if (!hit) { return c; }

  let tsec = u.params.x;
  let q = eye + ray * t_hit;
  let slope = waves(q.xz, tsec);
  let n = normalize(vec3<f32>(slope.x, -1.0, slope.y));
  let r = reflect(ray, n);
  // The reflection takes the ripples at a third: full-strength ripples smear what's mirrored into streaks that seem to
  // pour away from the walls and posts standing in the water
  let rn = normalize(vec3<f32>(slope.x * 0.33, -1.0, slope.y * 0.33));
  let rr = reflect(ray, rn);
  let cosv = clamp(dot(-ray, n), 0.0, 1.0);
  let fres = 0.04 + 0.96 * pow(1.0 - cosv, 5.0);

  // The reflection: march across the screen
  var refl = c.rgb;
  var found = 0.0;
  var p = q + rr * 0.3;
  var stride = 0.6;
  for (var k = 0; k < 40; k = k + 1) {
    p = p + rr * stride;
    stride = stride * 1.12;
    let s = to_screen(p);
    if (s.x < 0.0 || s.x > 1.0 || s.y < 0.0 || s.y > 1.0 || s.z <= 0.0 || s.z >= 1.0) { break; }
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
        refl = textureSampleLevel(scene, samp, s.xy, 0.0).rgb;
        let edge = min(min(s.x, 1.0 - s.x), min(s.y, 1.0 - s.y));
        found = smoothstep(0.0, 0.08, edge);
        break;
      }
    }
  }

  // What lies under: the bed (when the water's mesh doesn't hide it), darker and bluer with depth
  var under = c.rgb;
  let deep = select((far.y - level), 0.0, d0 >= 1.0);
  let night = u.params.w;
  let tint = mix(vec3<f32>(0.10, 0.24, 0.30), vec3<f32>(0.02, 0.05, 0.08), night);
  if (deep > 0.05) {
    let k = 1.0 - exp(-deep * 0.35);
    under = mix(under, tint, clamp(k, 0.0, 0.85));
  }
  var rgb = mix(under, refl, clamp(fres * 0.9 + 0.12, 0.0, 1.0) * found);
  // Where nothing was found on screen, a little of the water's colour so it still reads as water
  rgb = mix(rgb, mix(rgb, tint, 0.25), (1.0 - found) * 0.4);

  // Sun glints on the ripples
  let sun = normalize(u.sun.xyz);
  let glint = pow(max(dot(r, -sun), 0.0), 220.0) * u.sun.w;
  rgb = rgb + vec3<f32>(1.0, 0.95, 0.85) * glint * 1.4;

  // Foam where it's shallow: against the shore and round what stands in the water
  if (deep > 0.0 && deep < 0.6) {
    // Foam that laps where it is (no drift: still water has no current)
    let lap = vec2<f32>(sin(tsec * 0.4), cos(tsec * 0.33)) * 0.25;
    let f = noise2(q.xz * 3.0 + lap) * noise2(q.xz * 7.0 - lap * 1.3);
    let band = 1.0 - deep / 0.6;
    let foam = smoothstep(0.18, 0.4, f * band * 1.6) * band;
    let lit = mix(vec3<f32>(0.92, 0.95, 0.96), vec3<f32>(0.25, 0.28, 0.32), night);
    rgb = mix(rgb, lit, foam * 0.5);
  }

  let strength = clamp(u.params.z, 0.0, 1.0) * reach;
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
            eye: [f.eye.x, f.eye.y, f.eye.z, 0.0],
            sun: [f.sun.x, f.sun.y, f.sun.z, f.sun_strength],
            params: [f.seconds.rem_euclid(1000.0), f.water.len().min(SPOTS) as f32, f.strength, f.night],
            size: [w as f32, h as f32, self.format.is_srgb() as u32 as f32, 0.0],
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

    #[test]
    fn uniforms_layout() {
        assert_eq!(std::mem::size_of::<super::Uniforms>(), 64 * 2 + 16 * 4 + 16 * super::SPOTS);
    }
}
