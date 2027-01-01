//! Thin glass and light scattering need the underlying colour and real scene
//! depth. Draw once after actors, before anti-aliasing and the interface.
use super::{
    everglass,
    mesh::{Walk, game},
};
use crate::render::{Camera, DEPTH_FORMAT, Gpu};
use glam::{Vec3, vec3};
use wgpu::*;
pub struct Optics {
    pipe: RenderPipeline,
    layout: BindGroupLayout,
    params: Buffer,
    sampler: Sampler,
    copy: Option<(Texture, BindGroup)>,
}
impl Optics {
    pub fn new(g: &Gpu, fmt: TextureFormat) -> Self {
        let d = &g.device;
        let params = d.create_buffer(&BufferDescriptor {
            label: Some("Hourglass optics"),
            size: 16 * 268,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = d.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let entry =
            |binding, ty| BindGroupLayoutEntry { binding, visibility: ShaderStages::VERTEX_FRAGMENT, ty, count: None };
        let layout = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Glass and lamp light"),
            entries: &[
                entry(
                    0,
                    BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    1,
                    BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(2, BindingType::Sampler(SamplerBindingType::Filtering)),
            ],
        });
        let pl = d.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = d.create_shader_module(ShaderModuleDescriptor {
            label: Some("Silver vessel"),
            source: ShaderSource::Wgsl(
                include_str!("veil.wgsl").into(),
            ),
        });
        let pipe = d.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Transmitted light"),
            layout: Some(&pl),
            vertex: VertexState {
                module: &module,
                entry_point: Some("glass"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: Some(DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &module,
                entry_point: Some("film"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: fmt,
                    blend: Some(BlendState::ALPHA_BLENDING),
                    write_mask: ColorWrites::COLOR,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        Self { pipe, layout, params, sampler, copy: None }
    }
    pub fn add(
        &mut self,
        g: &Gpu,
        enc: &mut CommandEncoder,
        scene: &Texture,
        view: &TextureView,
        depth: &TextureView,
        cam: &Camera,
        time: f32,
        dark: f32,
        dusk: f32,
        sanctuary: bool,
        walk: &Walk,
        core: f32,
        sand: &[[f32; 4]; 156],
        clip_vp: Option<glam::Mat4>,
    ) {
        let size = scene.size();
        if self.copy.as_ref().is_none_or(|(image, _)| image.size() != size) {
            let copy = g.device.create_texture(&TextureDescriptor {
                label: Some("Behind the glass"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                // The integrated renderer draws through its unorm view. Sample
                // the same values here even if the backing texture is sRGB.
                format: scene.format().remove_srgb_suffix(),
                usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let behind = copy.create_view(&Default::default());
            let group = g.device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &self.layout,
                entries: &[
                    BindGroupEntry { binding: 0, resource: self.params.as_entire_binding() },
                    BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&behind) },
                    BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&self.sampler) },
                ],
            });
            self.copy = Some((copy, group));
        }
        let (copy, group) = self.copy.as_ref().unwrap();
        let obs = cam.eye.z < -300.;
        if obs {
            enc.copy_texture_to_texture(scene.as_image_copy(), copy.as_image_copy(), size);
        }
        let mut data = [[0f32; 4]; 268];
        data[..4].copy_from_slice(
            &clip_vp.unwrap_or_else(|| cam.view_proj(size.width as f32 / size.height as f32)).to_cols_array_2d(),
        );
        data[4] = cam.eye.extend(time).to_array();
        let f = (cam.target - cam.eye).normalize();
        let right = f.cross(cam.up).normalize_or(Vec3::X);
        data[5] = right.extend(dark).to_array();
        data[6] = right.cross(f).extend(dusk).to_array();
        data[7] = [size.width as f32, size.height as f32, core, obs as u8 as f32];
        for i in 0..13 {
            let (p, s) = everglass::vessel(i);
            data[8 + i] = game(p).extend(s).to_array();
        }
        let bob = (0.79 * time).sin();
        let mother = if sanctuary {
            vec3(0., -11.56 + 0.188 * bob, 0.).extend(2.68)
        } else {
            vec3(0., -8.82 + 0.115 * bob, 0.).extend(1.97)
        };
        data[21] = mother.to_array();
        let mut lamps: Vec<_> =
            walk.lamps.iter().copied().filter(|(p, k)| *k > 0. && game(*p).distance(cam.eye) < 39.).collect();
        lamps.sort_by(|a, b| game(a.0).distance_squared(cam.eye).total_cmp(&game(b.0).distance_squared(cam.eye)));
        let count = lamps.len().min(if obs { 60 } else { 72 });
        for (slot, (p, s)) in data[22..].iter_mut().zip(lamps) {
            *slot = game(p).extend((s * 0.239).min(1.71)).to_array();
        }
        if obs {
            // Last fourteen sources belong to the two gate stones and
            // twelve columns. They share the bob of the visible quartz.
            for i in 0..14 {
                let (base, r, h) = super::quartz::socket(i);
                let centre = base + Vec3::Y * (h * 0.569 - 0.12 * (time * 1.25).sin());
                data[82 + i] = game(centre).extend(r).to_array();
            }
        }
        let wisps = walk.chimneys.len().min(16);
        for (slot, &(p, s)) in data[96..].iter_mut().zip(&walk.chimneys) {
            *slot = game(p).extend(s).to_array();
        }
        data[112..].copy_from_slice(sand);
        g.queue.write_buffer(&self.params, 0, bytemuck::cast_slice(&data[..]));
        let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
            label: Some("The Everglass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations { load: LoadOp::Load, store: StoreOp::Store },
            })],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(Operations { load: LoadOp::Load, store: StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipe);
        pass.set_bind_group(0, group, &[]);
        if obs {
            pass.draw(0..6 * 96 * 72, 0..1);
            pass.draw(0..6 * 24 * 32, 1..13);
            pass.draw(0..6, 87..101);
            pass.draw(0..6, 13..26);
        } else {
            pass.draw(0..6, 101..101 + wisps as u32 * 9);
            pass.draw(0..6, 26..27);
        }
        if sand.iter().any(|v| v[3] > 0.001) {
            pass.draw(0..6, 245..401);
        }
        pass.draw(0..6, 27..27 + count as u32);
    }
}
