//! Hold only the last visible sky through an outdoor zone change.
//! Reproject directions, never positions. Depth on both sides rejects scenery,
//! and the history is captured before UI and post-processing.
use super::{Camera, Gpu};
use glam::{Mat4, Vec4};
use std::time::Instant;

const WGSL: &str = r#"
struct U { from_clip: mat4x4<f32>, fade: vec4<f32> };
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var<uniform> u: U;
@group(0) @binding(3) var depth: texture_depth_2d;
@group(0) @binding(4) var coverage: texture_2d<f32>;

struct VsOut { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> VsOut {
  let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
  var o: VsOut;
  o.pos = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
  o.uv = vec2<f32>(p.x, 1.0 - p.y);
  return o;
}


@fragment fn save(i: VsOut) -> @location(0) vec4<f32> {
    let p = vec2<i32>(i.pos.xy);
    if (textureLoad(depth, p, 0) < 1.0) { return vec4<f32>(0.0); }
    return vec4<f32>(textureLoad(scene, p, 0).rgb, 1.0);
}
// Once per crossing, at 1/12 resolution. The saved image is premultiplied:
// blocked rays contribute no colour. Estimate the sky around the old opening
// without stamping the shape of the old arch into newly exposed clouds.
@fragment fn soften(i: VsOut) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(scene));
    let step_uv = 0.022 * size.y / size;
    var sum = vec4<f32>(0.0);
    var mass = 0.0;
    for (var y = -8; y <= 8; y++) {
        for (var x = -8; x <= 8; x++) {
            let offset = vec2<f32>(f32(x), f32(y));
            let weight = max(0.0, 1.0 - dot(offset, offset) / 72.25);
            sum += textureSampleLevel(scene, samp, i.uv + offset * step_uv, 0.0) * weight * weight;
            mass += weight * weight;
        }
    }
    return sum / mass;
}

@fragment fn blend(i: VsOut) -> @location(0) vec4<f32> {
    if (textureLoad(depth, vec2<i32>(i.pos.xy), 0) < 1.0) { discard; }
    let q = u.from_clip * vec4<f32>(i.uv * vec2<f32>(2,-2) + vec2<f32>(-1,1), 0, 1);
    if (q.w <= 0.0) { discard; }
    let uv = q.xy / q.w * vec2<f32>(0.5,-0.5) + 0.5;
    let edge = min(uv, vec2<f32>(1.0) - uv);
    if (any(edge <= vec2<f32>(0.0))) { discard; }
    let c = textureSampleLevel(scene, samp, uv, 0.0);
    let soft = textureSampleLevel(coverage, samp, uv, 0.0);
    let broad = soft.rgb / max(soft.a, 0.001);
    let detail = smoothstep(0.65, 0.98, soft.a) * c.a;
    let rgb = mix(broad, c.rgb / max(c.a, 0.001), detail);
    let k = smoothstep(0.0, 0.105, min(edge.x, edge.y));
    return vec4<f32>(rgb, smoothstep(0.02, 0.88, soft.a) * k * u.fade.x);
}
"#;

fn directions(c: &Camera, aspect: f32) -> Mat4 {
    let mut view = c.view();
    view.w_axis = Vec4::W;
    c.proj(aspect) * view
}

fn remaining(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

pub struct SkyCarry {
    layout: wgpu::BindGroupLayout,
    save: wgpu::RenderPipeline,
    soften: wgpu::RenderPipeline,
    coverage: wgpu::TextureView,
    blend: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    last: wgpu::TextureView,
    source: Option<(wgpu::TextureView, Mat4, Instant)>,
    frame: Option<(u16, Mat4)>,
}

impl SkyCarry {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat, size: [u32; 2]) -> Self {
        let d = &gpu.device;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sky carry"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(4, wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                }),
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
            label: Some("sky carry"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky carry"),
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let pipeline = |entry, blend, write_mask| {
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("sky carry"),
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
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let uniform = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sky carry"),
            size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let soften = pipeline("soften", None, wgpu::ColorWrites::ALL);
        let save = pipeline("save", None, wgpu::ColorWrites::ALL);
        let blend = pipeline("blend", Some(wgpu::BlendState::ALPHA_BLENDING), wgpu::ColorWrites::COLOR);
        Self {
            layout,
            save,
            soften,
            coverage: Self::texture(gpu, format, size.map(|s| s.div_ceil(12))),
            blend,
            sampler,
            uniform,
            format,
            size,
            last: Self::texture(gpu, format, size),
            source: None,
            frame: None,
        }
    }

    fn texture(gpu: &Gpu, format: wgpu::TextureFormat, size: [u32; 2]) -> wgpu::TextureView {
        gpu.device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("sky history"),
                size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default())
    }

    fn pass(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        input: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        view: &wgpu::TextureView,
        pipeline: &wgpu::RenderPipeline,
    ) {
        let blending = std::ptr::eq(pipeline, &self.blend);
        let coverage = if blending { &self.coverage } else { input };
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sky carry"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(input) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: self.uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(coverage) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(depth) },
            ],
        });
        let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sky carry"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: if !blending { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) } else { wgpu::LoadOp::Load },
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rp.set_pipeline(pipeline);
        rp.set_bind_group(0, &group, &[]);
        rp.draw(0..3, 0..1);
    }

    pub fn draw(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        camera: &Camera,
        aspect: f32,
        zone: u16,
        crossing: Option<(u16, Mat4)>,
        seconds: f32,
        now: Instant,
    ) {
        let vp = directions(camera, aspect);
        if let Some((prev, old)) = self.frame
            && prev != zone
        {
            let spare = self.source.take().map(|s| s.0);
            if let Some((_, mut xf)) = crossing.filter(|(from, _)| *from == prev) {
                xf.w_axis = Vec4::W;
                let next = spare.unwrap_or_else(|| Self::texture(gpu, self.format, self.size));
                let saved = std::mem::replace(&mut self.last, next);
                self.pass(gpu, enc, &saved, depth, &self.coverage, &self.soften);
                self.source = Some((saved, old * xf.inverse(), now));
            }
        }
        if let Some((saved, old, start)) = &self.source {
            let k = remaining(now.duration_since(*start).as_secs_f32() / seconds);
            if k > 0.0 {
                let mut u = [0.0f32; 20];
                u[..16].copy_from_slice(&(*old * vp.inverse()).to_cols_array());
                u[16] = k;
                super::Put::put(&gpu.queue, &self.uniform, 0, bytemuck::cast_slice(&u));
                self.pass(gpu, enc, saved, depth, view, &self.blend);
            } else {
                self.source = None;
            }
        }
        // Save the blended result so reversing direction mid-fade stays continuous.
        self.pass(gpu, enc, view, depth, &self.last, &self.save);
        self.frame = Some((zone, vp));
    }

    pub fn matches(&self, fmt: wgpu::TextureFormat, size: [u32; 2]) -> bool {
        self.format == fmt && self.size == size
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn bastok_sky_does_not_stamp_an_arch_into_clouds() {
        let gpu = Gpu::headless().expect("headless renderer");
        let (w, h) = (384u32, 192u32);
        let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let fmt = wgpu::TextureFormat::Rgba8Unorm;
        let texture = |format, extra| gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None, size, mip_level_count: 1, sample_count: 1,
            dimension: wgpu::TextureDimension::D2, format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | extra,
            view_formats: &[],
        });
        let old = texture(fmt, wgpu::TextureUsages::COPY_DST);
        let color = texture(fmt, wgpu::TextureUsages::COPY_SRC);
        let depth = texture(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::empty());
        let cv = color.create_view(&Default::default());
        let dv = depth.create_view(&Default::default());
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w*4), rows_per_image: Some(h) };
        let mut sky = vec![0u8; (w*h*4) as usize];
        for y in 0..h {
            for x in 0..w/2 {
                let i = ((y*w+x)*4) as usize;
                sky[i..i+4].copy_from_slice(&[255,0,0,255]);
            }
        }
        gpu.queue.write_texture(old.as_image_copy(), &sky, layout, size);
        let mut carry = SkyCarry::new(&gpu, fmt, [w,h]);
        let c = Camera { eye: Vec3::ZERO, target: Vec3::Z, up: Vec3::NEG_Y, fov_y: 1.0 };
        let now = Instant::now();
        for clear in [1.0f32, 0.5] {
            carry.last = old.create_view(&Default::default());
            carry.frame = Some((107, directions(&c, 2.0)));
            carry.source = None;
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            drop(enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &cv, depth_slice: None, resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLUE), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &dv, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
            }));
            carry.draw(&gpu, &mut enc, &cv, &dv, &c, 2.0, 235, Some((107, Mat4::IDENTITY)), 4.0, now);
            let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: None, size: sky.len() as u64, mapped_at_creation: false,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            });
            enc.copy_texture_to_buffer(color.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buf, layout }, size);
            gpu.queue.submit([enc.finish()]);
            buf.slice(..).map_async(wgpu::MapMode::Read, |_| {});
            gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
            let pixels = buf.slice(..).get_mapped_range().unwrap();
            let red = |x: u32| pixels[((h/2*w+x)*4) as usize];
            if clear == 1.0 {
                assert!(red(96) > 245 && red(288) < 10);
                assert!(red(191).abs_diff(red(192)) < 25);
                assert!((40..220).contains(&red(192)));
            } else {
                assert_eq!(red(96), 0);
            }
        }
    }

    #[test]
    fn windurst_sky_shader_and_fade() {
        let m = wgpu::naga::front::wgsl::parse_str(WGSL).unwrap();
        wgpu::naga::valid::Validator::new(Default::default(), wgpu::naga::valid::Capabilities::all())
            .validate(&m)
            .unwrap();
        assert_eq!(remaining(0.0), 1.0);
        assert_eq!(remaining(0.5), 0.5);
        assert_eq!(remaining(1.0), 0.0);
        for t in 0..240 {
            assert!(remaining(t as f32 / 240.0) >= remaining((t + 1) as f32 / 240.0));
        }
    }

    #[test]
    fn windurst_sky_tracks_rotated_camera() {
        let camera = Camera {
            eye: Vec3::new(230.0, -10.0, 181.0),
            target: Vec3::new(234.0, -12.0, 182.0),
            up: Vec3::NEG_Y,
            fov_y: 1.0,
        };
        for yaw in [0.3875, -0.3875] {
            let rotation = Mat4::from_rotation_y(yaw);
            let xf = Mat4::from_translation(Vec3::new(-239.0, 10.5, -327.0)) * rotation;
            let other = Camera {
                eye: xf.transform_point3(camera.eye),
                target: xf.transform_point3(camera.target),
                up: xf.transform_vector3(camera.up),
                ..camera
            };
            let map = directions(&camera, 1.77) * rotation.inverse() * directions(&other, 1.77).inverse();
            for p in [Vec3::ZERO, Vec3::new(0.82, -0.68, 0.0), Vec3::new(-0.8, 0.75, 0.0)] {
                assert!(map.project_point3(p).distance(p) < 0.0001);
            }
        }
    }
}
