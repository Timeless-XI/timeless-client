//! Timeless XI: the Vanity Mirror's live reflection (client/timeless/mirror.rs; owner 2026-12-09: "make it so the mirror
//! side actually mirrors the room and player").
//!
//! A planar reflection:
//! 1. The room and the actors are drawn a second time (ZoneRenderer::render, in a submission of their own before the
//!    frame's, so its uniforms don't collide with the frame's) from the camera reflected through the glass's plane, into
//!    `target` (half the scene's size). Its projection's near plane is that plane (Lengyel's oblique clipping), so the
//!    wall behind the glass and anything else behind it never shows.
//! 2. The glass is drawn over the scene as an oval at the glass, depth tested, each pixel taking the reflection at its
//!    own screen place, mirrored left to right (a camera reflected through a plane sees the mirror's image flipped),
//!    a touch silvered and darker toward its rim.

use super::{Camera, DEPTH_FORMAT, Gpu, Put};
use glam::{Mat4, Vec3, Vec4};

const SHADER: &str = r#"
struct U {
    vp: mat4x4<f32>,
    // x, y: the scene's size in pixels; z: how much of the reflection shows; w: unused
    info: vec4<f32>,
    // the silvering's colour (rgb) and how much of it is mixed in (a)
    tint: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var refl: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
struct VOut { @builtin(position) clip: vec4<f32>, @location(0) local: vec2<f32> };
@vertex fn vs(@location(0) pos: vec3<f32>, @location(1) local: vec2<f32>) -> VOut {
    var o: VOut;
    o.clip = u.vp * vec4<f32>(pos, 1.0);
    o.local = local;
    return o;
}
@fragment fn fs(i: VOut) -> @location(0) vec4<f32> {
    let s = vec2<f32>(1.0 - i.clip.x / u.info.x, i.clip.y / u.info.y);
    var c = textureSample(refl, samp, clamp(s, vec2<f32>(0.001), vec2<f32>(0.999))).rgb;
    // old silvered glass: a little cool and soft, darker toward the frame
    c = mix(c, u.tint.rgb, u.tint.a);
    let r = length(i.local);
    let rim = 1.0 - 0.28 * smoothstep(0.62, 1.0, r);
    let a = u.info.z * (1.0 - smoothstep(0.985, 1.0, r));
    return vec4<f32>(c * rim, a);
}
"#;

/// Where the glass is: its middle, the unit vector out of it into the room, the unit right and up along it (world
/// space, the game's: -y is up), and its half width and half height.
#[derive(Clone, Copy, Debug)]
pub struct Glass {
    pub centre: Vec3,
    pub normal: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub half: [f32; 2],
}

impl Glass {
    /// The camera reflected through the glass's plane (None: the eye is behind the glass or on it).
    pub fn reflected(&self, cam: &Camera) -> Option<Camera> {
        let side = (cam.eye - self.centre).dot(self.normal);
        if side <= 0.05 {
            return None;
        }
        let point = |p: Vec3| p - self.normal * (2.0 * (p - self.centre).dot(self.normal));
        let vector = |v: Vec3| v - self.normal * (2.0 * v.dot(self.normal));
        Some(Camera { eye: point(cam.eye), target: point(cam.target), up: vector(cam.up), fov_y: cam.fov_y })
    }

    /// The reflected camera's view-projection with its near plane on the glass (only the room in front of the glass
    /// is drawn).
    pub fn oblique(&self, refl: &Camera, aspect: f32) -> Mat4 {
        self.oblique_proj(refl, aspect) * refl.view()
    }

    /// The reflected camera's projection alone, its near plane on the glass (the effects take it apart from the view).
    pub fn oblique_proj(&self, refl: &Camera, aspect: f32) -> Mat4 {
        let view = refl.view();
        let mut proj = refl.proj(aspect);
        // The glass's plane in world space, positive on the room's side, then in the reflected camera's view space.
        let plane = Vec4::new(self.normal.x, self.normal.y, self.normal.z, -self.normal.dot(self.centre));
        let c = view.inverse().transpose() * plane;
        if c.w < 0.0 {
            // Lengyel (Direct3D's 0..1 depth): z row = C / (C . Q), Q the frustum corner opposite the plane.
            let q = proj.inverse() * Vec4::new(c.x.signum(), c.y.signum(), 1.0, 1.0);
            let m3 = c * (1.0 / c.dot(q));
            proj.x_axis.z = m3.x;
            proj.y_axis.z = m3.y;
            proj.z_axis.z = m3.z;
            proj.w_axis.z = m3.w;
        }
        proj
    }

    /// Whether the glass is in front of the camera and within reach.
    pub fn seen(&self, cam: &Camera, aspect: f32, reach: f32) -> bool {
        if (cam.eye - self.centre).length() > reach || (cam.eye - self.centre).dot(self.normal) <= 0.05 {
            return false;
        }
        let vp = cam.view_proj(aspect);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let mut lo = glam::Vec2::splat(f32::MAX);
        let mut hi = glam::Vec2::splat(f32::MIN);
        let mut behind = 0;
        for (x, y) in corners {
            let p = self.centre + self.right * (x * self.half[0]) + self.up * (y * self.half[1]);
            let c = vp * p.extend(1.0);
            if c.w <= 0.01 {
                behind += 1;
                continue;
            }
            let n = glam::Vec2::new(c.x / c.w, c.y / c.w);
            lo = lo.min(n);
            hi = hi.max(n);
        }
        // Wholly behind the camera: not seen; partly (the camera right at the glass): seen.
        if behind == corners.len() {
            return false;
        }
        if behind > 0 {
            return true;
        }
        hi.x >= -1.0 && lo.x <= 1.0 && hi.y >= -1.0 && lo.y <= 1.0
    }
}

struct Target {
    size: [u32; 2],
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    group: wgpu::BindGroup,
}

pub struct MirrorGlass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniforms: wgpu::Buffer,
    vertices: wgpu::Buffer,
    count: u32,
    format: wgpu::TextureFormat,
    target: Option<Target>,
    /// The glass the vertices were made for.
    made: Option<[f32; 12]>,
    /// A reflection was drawn this frame (the glass is drawn only then).
    pub fresh: bool,
}

/// The oval's ring of points: (local x, local y) on the unit circle, a fan round the middle.
const SEGMENTS: usize = 96;

impl MirrorGlass {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mirror glass"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("mirror glass"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mirror glass"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mirror glass"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 20,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2],
                })],
            },
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("mirror glass"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mirror glass"),
            size: 96,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let vertices = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mirror glass"),
            size: (SEGMENTS * 3 * 20) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipeline,
            layout,
            sampler,
            uniforms,
            vertices,
            count: (SEGMENTS * 3) as u32,
            format,
            target: None,
            made: None,
            fresh: false,
        }
    }

    /// The reflection's target (made, or made again at a new size): color and depth views.
    pub fn target(&mut self, gpu: &Gpu, size: [u32; 2]) -> (&wgpu::TextureView, &wgpu::TextureView) {
        let size = [size[0].max(16), size[1].max(16)];
        if self.target.as_ref().is_none_or(|t| t.size != size) {
            let device = &gpu.device;
            let extent = wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 };
            let color = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("mirror reflection"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let depth = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("mirror reflection depth"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let color = color.create_view(&Default::default());
            let depth = depth.create_view(&Default::default());
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("mirror glass"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: self.uniforms.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&color) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                ],
            });
            self.target = Some(Target { size, color, depth, group });
        }
        let t = self.target.as_ref().unwrap();
        (&t.color, &t.depth)
    }

    /// The glass over the scene (after a reflection was drawn this frame): `vp` the scene camera's, `size` the scene's
    /// pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        color: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        vp: Mat4,
        size: [u32; 2],
        glass: &Glass,
        strength: f32,
    ) {
        if !std::mem::take(&mut self.fresh) {
            return;
        }
        let Some(t) = &self.target else { return };
        let key = [
            glass.centre.x,
            glass.centre.y,
            glass.centre.z,
            glass.right.x,
            glass.right.y,
            glass.right.z,
            glass.up.x,
            glass.up.y,
            glass.up.z,
            glass.half[0],
            glass.half[1],
            glass.normal.y,
        ];
        if self.made != Some(key) {
            let mut v: Vec<f32> = Vec::with_capacity(SEGMENTS * 15);
            let at = |a: f32| -> (Vec3, [f32; 2]) {
                let (s, c) = a.sin_cos();
                (glass.centre + glass.right * (c * glass.half[0]) + glass.up * (s * glass.half[1]), [c, s])
            };
            for k in 0..SEGMENTS {
                let a0 = k as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
                let a1 = (k + 1) as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
                for (p, l) in [(glass.centre, [0.0, 0.0]), at(a0), at(a1)] {
                    v.extend_from_slice(&[p.x, p.y, p.z, l[0], l[1]]);
                }
            }
            gpu.queue.put(&self.vertices, 0, bytemuck::cast_slice(&v));
            self.made = Some(key);
        }
        let mut u = [0f32; 24];
        u[..16].copy_from_slice(&vp.to_cols_array());
        u[16..20].copy_from_slice(&[size[0] as f32, size[1] as f32, strength, 0.0]);
        u[20..24].copy_from_slice(&[0.78, 0.82, 0.88, 0.08]);
        gpu.queue.put(&self.uniforms, 0, bytemuck::cast_slice(&u));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("mirror glass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: color,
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
        pass.set_bind_group(0, &t.group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.count, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glass() -> Glass {
        // A wall at x = -6.5 facing +x, the glass's middle 2.6 up (-y is up).
        Glass {
            centre: Vec3::new(-6.44, -2.58, 0.0),
            normal: Vec3::X,
            right: Vec3::Z,
            up: Vec3::NEG_Y,
            half: [0.54, 1.03],
        }
    }

    #[test]
    fn reflected_camera() {
        let g = glass();
        let cam =
            Camera { eye: Vec3::new(-3.0, -2.0, 1.0), target: Vec3::new(-6.0, -1.5, 0.5), up: Vec3::NEG_Y, fov_y: 0.7 };
        let r = g.reflected(&cam).unwrap();
        assert!((r.eye - Vec3::new(-9.88, -2.0, 1.0)).length() < 1e-4, "{:?}", r.eye);
        assert!(g.reflected(&Camera { eye: Vec3::new(-8.0, -2.0, 0.0), ..cam }).is_none(), "behind the wall");
        // A point in the room straight in front of the glass lands where its reflection does in the main view,
        // mirrored left to right (the glass shader samples at 1 - x).
        let p = Vec3::new(-4.5, -1.8, 0.3);
        let a = 1.6;
        let refl_vp = g.oblique(&r, a);
        let c = refl_vp * p.extend(1.0);
        let q = p - g.normal * (2.0 * (p - g.centre).dot(g.normal));
        let m = cam.view_proj(a) * q.extend(1.0);
        assert!((c.x / c.w + m.x / m.w).abs() < 1e-3, "x mirrored: {} {}", c.x / c.w, m.x / m.w);
        assert!((c.y / c.w - m.y / m.w).abs() < 1e-3, "y the same");
        // In front of the glass: inside the depth range. Behind it (in the wall): clipped by the near plane.
        let z = c.z / c.w;
        assert!((0.0..=1.0).contains(&z), "room point depth {z}");
        let behind = Vec3::new(-7.5, -1.8, 0.3);
        let b = refl_vp * behind.extend(1.0);
        assert!(b.z < 0.0, "behind the glass is clipped ({})", b.z / b.w);
    }

    #[test]
    fn seen() {
        let g = glass();
        let cam =
            Camera { eye: Vec3::new(-3.0, -2.0, 1.0), target: Vec3::new(-6.0, -1.5, 0.5), up: Vec3::NEG_Y, fov_y: 0.7 };
        assert!(g.seen(&cam, 1.6, 30.0));
        let away = Camera { target: Vec3::new(0.0, -2.0, 1.0), ..cam };
        assert!(!g.seen(&away, 1.6, 30.0), "looking away");
    }
}
