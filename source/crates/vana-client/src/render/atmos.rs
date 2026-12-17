//! Timeless XI (Settings' Morning Mist and Distance Haze, client/timeless/daylight.rs `atmosphere`): the air over
//! the finished scene, before the mods' passes, as FFXI paints it: soft and pale, never thick.
//!
//! * Morning mist: a low mist lying in the hollows and along the ground, thinning a few yalms up (exponential height
//!   fog integrated along each pixel's ray, its floor at the ground under the camera), drifting in soft patches,
//!   brightened toward the sun and warm when it's low. It comes at dawn, after rain and in fog, and burns off.
//! * Distance haze: aerial perspective. Far hills and walls take on a little of the horizon's colour with distance,
//!   bluer by day and warmer at sunset, so there's depth before retail's fog takes over.

use super::Gpu;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

/// What the pass takes each frame.
#[derive(Clone, Debug)]
pub struct Frame {
    pub view_proj: Mat4,
    pub eye: Vec3,
    pub seconds: f32,
    /// The way the sunlight travels (y down) and its strength (0 at night), and its colour.
    pub sun: Vec3,
    pub sun_strength: f32,
    pub sun_color: Vec3,
    /// 0 day .. 1 night.
    pub night: f32,
    /// The mist: how much (0 none .. 1 a thick morning), its floor (y, down) and how fast it thins upward (yalms).
    pub mist: f32,
    pub mist_floor: f32,
    pub mist_thin: f32,
    /// The haze: how much at the far end (0 none) and its colour (gamma 0..1).
    pub haze: f32,
    pub haze_color: Vec3,
    /// The water surfaces round the camera (x, z, the level, how far round it reaches: render/waterfx.rs's spots):
    /// the mist lies on them and stops there, it doesn't sink through to the bed.
    pub water: Vec<[f32; 4]>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    inv_view_proj: [[f32; 4]; 4],
    /// The eye, w seconds.
    eye: [f32; 4],
    /// The sun's way, w strength.
    sun: [f32; 4],
    /// The sun's colour, w the night.
    sun_color: [f32; 4],
    /// x amount, y floor, z thinning, w 1 when the target is sRGB.
    mist: [f32; 4],
    /// The haze's colour, w its amount.
    haze: [f32; 4],
    /// x how many water spots.
    wcount: [f32; 4],
    water: [[f32; 4]; WATER],
}

/// The most water surfaces the mist stops on.
pub const WATER: usize = 8;

pub const WGSL: &str = r#"
struct U {
  view_proj: mat4x4<f32>,
  inv_view_proj: mat4x4<f32>,
  eye: vec4<f32>,
  sun: vec4<f32>,
  sun_color: vec4<f32>,
  mist: vec4<f32>,
  haze: vec4<f32>,
  wcount: vec4<f32>,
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

fn hash2(p: vec2<f32>) -> f32 {
  return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), w.x), mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), w.x), w.y);
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
  return select(c, pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2)), u.mist.w > 0.5);
}

// The mist's optical depth along the ray from the eye, `len` yalms along `ray`: density k e^(-h/T) by height h above
// its floor (y down: h = floor - y), no thicker than 1.5 yalms below the floor (a hollow fills, it doesn't
// darken without end), summed over eight steps (more where it's near, where it changes fastest)
fn mist_depth(ray: vec3<f32>, len: f32) -> f32 {
  let k = u.mist.x * 0.09;
  let t = max(u.mist.z, 0.5);
  var od = 0.0;
  var prev = 0.0;
  for (var i = 1; i <= 8; i++) {
    let s = len * pow(f32(i) / 8.0, 1.6);
    let mid = (prev + s) * 0.5;
    let y = u.eye.y + ray.y * mid;
    let h = clamp(u.mist.y - y, -1.5, 60.0);
    od = od + k * exp(-h / t) * (s - prev);
    prev = s;
  }
  return od;
}

@fragment fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let c = textureSample(scene, samp, in.uv);
  let px = vec2<i32>(in.pos.xy);
  let d0 = textureLoad(depth, px, 0);
  let sky = d0 >= 1.0;
  let eye = u.eye.xyz;
  let far = world_at(in.uv, select(d0, 0.999999, sky));
  let ray = normalize(far - eye);
  let dist = select(length(far - eye), 400.0, sky);
  var rgb = c.rgb;
  let toward_sun = pow(max(dot(ray, -u.sun.xyz), 0.0), 6.0) * u.sun.w;

  // Distance haze: not on the sky, which is the horizon already
  if (u.haze.w > 0.0 && !sky) {
    let h = u.haze.w * (1.0 - exp(-max(dist - 40.0, 0.0) / 260.0));
    let tint = u.haze.rgb + u.sun_color.rgb * toward_sun * 0.25;
    rgb = mix(rgb, to_linear(tint), h);
  }

  // Morning mist: thicker where the ray runs low through the hollows, patchy as it drifts. It lies on water and
  // stops at its surface (the depth buffer holds the bed under see-through water, and mist summed down to it sank
  // into the stream: owner, 2026-12-14), so over a stream or pond it floats above the water.
  if (u.mist.x > 0.0) {
    var len = min(dist, 300.0);
    let count = u32(u.wcount.x);
    for (var i = 0u; i < 8u; i = i + 1u) {
      if (i >= count) { break; }
      let s = u.water[i];
      if (eye.y >= s.z || ray.y <= 0.0) { continue; }
      let t = (s.z - eye.y) / ray.y;
      if (t <= 0.0 || t >= len) { continue; }
      let q = eye + ray * t;
      if (length(q.xz - s.xy) <= s.w) {
        len = t;
      }
    }
    let mid = eye + ray * min(len * 0.5, 30.0);
    let drift = vec2<f32>(u.eye.w * 0.04, u.eye.w * 0.015);
    let patchy = 0.55 + 0.9 * noise2(mid.xz * 0.06 + drift) * noise2(mid.xz * 0.17 - drift * 1.7);
    let od = mist_depth(ray, len) * patchy;
    let f = min(1.0 - exp(-od), 0.82);
    // The mist's colour: pale grey-green by day, lit warm toward a low sun, a cool blue-grey at night
    let day = vec3<f32>(0.78, 0.81, 0.8) * (0.55 + 0.45 * u.sun.w);
    let night = vec3<f32>(0.14, 0.16, 0.21);
    var mc = mix(day, night, u.sun_color.w);
    mc = mc + u.sun_color.rgb * toward_sun * 0.45;
    rgb = mix(rgb, to_linear(clamp(mc, vec3<f32>(0.0), vec3<f32>(1.0))), f);
  }
  return vec4<f32>(rgb, c.a);
}
"#;

pub struct Atmos {
    format: wgpu::TextureFormat,
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    copy: Option<(wgpu::Texture, wgpu::TextureView)>,
    group: super::BindCache<(wgpu::TextureView, wgpu::TextureView)>,
}

impl Atmos {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let d = &gpu.device;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("atmos"),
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
            label: Some("atmos"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("atmos"),
            // Timeless XI (dev builds): a live override in place of the built-in (render/devshader.rs)
            source: wgpu::ShaderSource::Wgsl(super::devshader::source("atmos", WGSL).into()),
        });
        let pipeline = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("atmos"),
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
            label: Some("atmos"),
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
        if f.mist <= 0.0 && f.haze <= 0.0 {
            return;
        }
        let (w, h) = (tex.width(), tex.height());
        if self.copy.as_ref().is_none_or(|(t, _)| t.width() != w || t.height() != h || t.format() != tex.format()) {
            let t = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("atmos copy"),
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
        let u = uniforms(f, self.format.is_srgb());
        super::Put::put(&gpu.queue, &self.uniform, 0, bytemuck::bytes_of(&u));
        enc.copy_texture_to_texture(
            tex.as_image_copy(),
            copy.as_image_copy(),
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        let group = self.group.get((copy_view.clone(), depth.clone()), || {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("atmos"),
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
            label: Some("atmos"),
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

fn uniforms(f: &Frame, srgb: bool) -> Uniforms {
    Uniforms {
        view_proj: f.view_proj.to_cols_array_2d(),
        inv_view_proj: f.view_proj.inverse().to_cols_array_2d(),
        eye: [f.eye.x, f.eye.y, f.eye.z, f.seconds.rem_euclid(3600.0)],
        sun: [f.sun.x, f.sun.y, f.sun.z, f.sun_strength],
        sun_color: [f.sun_color.x, f.sun_color.y, f.sun_color.z, f.night],
        mist: [f.mist.clamp(0.0, 1.0), f.mist_floor, f.mist_thin, srgb as u32 as f32],
        haze: [f.haze_color.x, f.haze_color.y, f.haze_color.z, f.haze.clamp(0.0, 1.0)],
        wcount: [f.water.len().min(WATER) as f32, 0.0, 0.0, 0.0],
        water: {
            let mut w = [[0.0; 4]; WATER];
            for (slot, s) in w.iter_mut().zip(&f.water) {
                *slot = *s;
            }
            w
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atmos_shader_is_valid() {
        let m = wgpu::naga::front::wgsl::parse_str(WGSL).expect("atmos.wgsl parses");
        wgpu::naga::valid::Validator::new(Default::default(), wgpu::naga::valid::Capabilities::all())
            .validate(&m)
            .expect("atmos.wgsl validates");
    }

    #[test]
    fn uniforms_layout() {
        assert_eq!(std::mem::size_of::<Uniforms>(), 64 * 2 + 16 * 6 + 16 * WATER);
    }

    /// The shader's mist sum, in Rust: thick looking down into a hollow below the floor, thin looking out above it,
    /// and a hollow fills rather than darkening without end.
    #[test]
    fn mist_lies_low() {
        let depth = |eye_y: f32, ray: Vec3, len: f32| {
            let (k, t, floor) = (0.09f32, 2.5f32, 0.0f32);
            let (mut od, mut prev) = (0.0, 0.0);
            for i in 1..=8 {
                let s = len * (i as f32 / 8.0).powf(1.6);
                let mid = (prev + s) * 0.5;
                let h = (floor - (eye_y + ray.y * mid)).clamp(-1.5, 60.0);
                od += k * (-h / t).exp() * (s - prev);
                prev = s;
            }
            od
        };
        // Eye 3 yalms above the floor (y down: -3); looking down at 30 degrees, level, and up
        let (down, level, up) = (Vec3::new(0.866, 0.5, 0.0), Vec3::X, Vec3::new(0.866, -0.5, 0.0));
        let (dd, dl, du) = (depth(-3.0, down, 20.0), depth(-3.0, level, 20.0), depth(-3.0, up, 20.0));
        assert!(dd > dl && dl > du, "{dd} {dl} {du}");
        // 20 yalms deep into a hollow is no more than 20 yalms at its densest
        let deep = depth(-3.0, Vec3::Y, 40.0);
        assert!(deep <= 0.09 * (1.5f32 / 2.5).exp() * 40.0 + 1e-3, "{deep}");
    }

    #[test]
    fn uniforms_carry_the_frame() {
        let f = Frame {
            view_proj: Mat4::IDENTITY,
            eye: Vec3::new(1.0, 2.0, 3.0),
            seconds: 7300.0,
            sun: Vec3::Y,
            sun_strength: 0.8,
            sun_color: Vec3::ONE,
            night: 0.0,
            mist: 1.5,
            mist_floor: 4.0,
            mist_thin: 2.5,
            haze: 0.3,
            haze_color: Vec3::new(0.6, 0.7, 0.8),
            water: (0..10).map(|k| [k as f32, 0.0, 5.0, 30.0]).collect(),
        };
        let u = uniforms(&f, true);
        assert_eq!(u.mist, [1.0, 4.0, 2.5, 1.0]);
        assert!(u.eye[3] < 3600.0);
        assert_eq!(u.haze[3], 0.3);
        // The water spots, as many as fit
        assert_eq!(u.wcount[0], WATER as f32);
        assert_eq!(u.water[3], [3.0, 0.0, 5.0, 30.0]);
    }
}
