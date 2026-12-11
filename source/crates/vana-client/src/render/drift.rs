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
            Kind::Leaves => 260,
            Kind::Pollen => 500,
            Kind::Spray => 380,
            Kind::Sand => 1400,
        }
    }
}

/// One layer to draw this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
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
};
@group(0) @binding(0) var<uniform> u: U;

struct Out {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) colour: vec4<f32>,
  @location(2) @interpolate(flat) kind: u32,
};

fn hash(n: f32) -> f32 {
  return fract(sin(n * 12.9898 + 4.1414) * 43758.5453);
}

@vertex fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Out {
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
  var angle = 0.0;
  if (kind == 0u) {
    // Leaves: carried on the wind, falling slowly, fluttering and tumbling
    vel = u.wind.xyz * (0.45 + 0.3 * h4) + vec3<f32>(0.0, 0.7 + 0.5 * h4, 0.0);
    wobble = vec3<f32>(sin(t * 1.7 + h1 * 20.0) * 0.7, sin(t * 2.6 + h2 * 11.0) * 0.25, cos(t * 1.3 + h3 * 17.0) * 0.7);
    size = 0.09 + 0.06 * h3;
    angle = t * (1.5 + 2.5 * h2) + h1 * 6.2831;
    colour = colour * (0.8 + 0.4 * h2);
  } else if (kind == 1u) {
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
    // Sand: streaming low and fast with the wind
    vel = u.wind.xyz * (1.0 + 0.6 * h4) + vec3<f32>(0.0, 0.05, 0.0);
    wobble = vec3<f32>(0.0, sin(t * 3.0 + h1 * 40.0) * 0.15, 0.0);
    ext = vec3<f32>(halfw, halfw * 0.25, halfw);
    size = 0.03 + 0.03 * h3;
    alpha = 0.5;
  }
  if (fi >= u.params.z) {
    o.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    return o;
  }
  let centre = vec3<f32>(u.centre.x, select(u.centre.y, base_y, kind == 2u), u.centre.z);
  let start = (vec3<f32>(h1, h2, h3) - 0.5) * 2.0 * ext;
  let moved = start + vel * t + wobble;
  let rel = (fract(moved / (2.0 * ext) + 0.5) - 0.5) * 2.0 * ext;
  let world = centre + rel;
  let edge = max(max(abs(rel.x) / ext.x, abs(rel.z) / ext.z), abs(rel.y) / ext.y);
  alpha = alpha * (1.0 - smoothstep(0.7, 1.0, edge));

  var c = corners[vi];
  var right = u.right.xyz;
  var up = u.up.xyz;
  if (kind == 0u) {
    let ca = cos(angle);
    let sa = sin(angle);
    c = vec2<f32>(c.x * ca - c.y * sa, c.x * sa + c.y * ca);
    c.y = c.y * (0.4 + 0.6 * abs(sin(angle * 0.7)));
  } else if (kind == 3u) {
    // A streak along the wind as it falls on the screen
    let w = u.wind.xyz;
    let sx = dot(w, right);
    let sy = dot(w, up);
    let l = max(length(vec2<f32>(sx, sy)), 0.0001);
    let along = (right * sx + up * sy) / l;
    let across = normalize(cross(along, cross(right, up)));
    right = along * 8.0;
    up = across;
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
  if (i.kind == 0u) {
    // A leaf: pointed oval, a darker vein down it
    let q = vec2<f32>(i.uv.x, i.uv.y * 1.7);
    let d = length(q) + abs(i.uv.y) * 0.25;
    a = 1.0 - smoothstep(0.8, 0.95, d);
    rgb = rgb * (1.0 - 0.35 * (1.0 - smoothstep(0.0, 0.08, abs(i.uv.x))));
  } else if (i.kind == 3u) {
    a = (1.0 - abs(i.uv.x)) * (1.0 - smoothstep(0.3, 1.0, abs(i.uv.y)));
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

pub struct Drift {
    format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    uniforms: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
}

impl Drift {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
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
        Self { format, pipeline, uniforms }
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
    ) {
        let layers: Vec<&Layer> = layers.iter().filter(|l| l.density > 0.0).take(LAYERS).collect();
        if layers.is_empty() {
            return;
        }
        let row = |k: usize| Vec3::new(view.x_axis[k], view.y_axis[k], view.z_axis[k]);
        let (right, up) = (row(0), row(1));
        for (l, (buf, _)) in layers.iter().zip(&self.uniforms) {
            let count = l.kind.count();
            let c = |k: usize| [l.colours[k][0], l.colours[k][1], l.colours[k][2], 1.0];
            let u = Uniforms {
                view_proj: view_proj.to_cols_array_2d(),
                right: [right.x, right.y, right.z, 0.0],
                up: [up.x, up.y, up.z, 0.0],
                centre: [centre.x, centre.y, centre.z, 22.0],
                wind: [l.wind.x, l.wind.y, l.wind.z, 0.0],
                params: [
                    seconds.rem_euclid(3600.0),
                    l.kind as u32 as f32,
                    (count as f32 * l.density.clamp(0.0, 1.0)).floor(),
                    self.format.is_srgb() as u32 as f32,
                ],
                colours: [c(0), c(1), c(2)],
                extra: [l.water.unwrap_or(0.0), l.water.is_some() as u32 as f32, l.light, count as f32],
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
            let n = (l.kind.count() as f32 * l.density.clamp(0.0, 1.0)).floor() as u32;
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

    #[test]
    fn uniforms_layout() {
        assert_eq!(std::mem::size_of::<super::Uniforms>(), 64 + 16 * 9);
    }
}
