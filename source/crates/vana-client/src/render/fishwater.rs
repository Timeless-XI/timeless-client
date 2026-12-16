//! Timeless XI: the living water of the fishing bar game (client/modern/tlfish.rs), owner 2026-12-13/14 ("Living
//! water", design canvas ca98f83d). One small fragment shader draws the water strip into a target egui shows as an
//! image: a calm glass channel, a ribbon of water with a lit crest that breaks along its length, deep water with
//! drifting masses, light shafts and current wisps, the fish's wake and a splash's whitewater. Value noise, so nothing
//! tiles. Every motion comes in as a running phase (no time x speed), so nothing skips when the fight changes pace.
//!
//! Port of the canvas's WATER_FRAG (GLSL). The tlfish UI fills a `Water` request each frame; `FishWater::run` draws it
//! before egui's pass. The target (Rgba8Unorm) is premultiplied and gamma-encoded, as egui samples its textures;
//! outside the strip's rounded rectangle it is clear.

use super::Gpu;
use super::Put;
use std::sync::Mutex;

const SHADER: &str = r#"
struct U {
  r: vec2<f32>, s: f32, t: f32,
  turb: f32, flow: f32, swell: f32, silt: f32,
  glow: f32, surf: f32, seed: f32, p: f32,
  w: vec2<f32>, spd: f32, lin: f32,
  fish: vec4<f32>,
  ctop: vec4<f32>, cdeep: vec4<f32>, clight: vec4<f32>, cfoam: vec4<f32>,
  splash: vec4<f32>,
  shape: vec4<f32>,
  trail: array<vec4<f32>, 24>,
};
@group(0) @binding(0) var<uniform> u: U;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
  return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn ss(a: f32, b: f32, x: f32) -> f32 {
  let t = clamp((x - a) / (b - a), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}
fn h1(q: vec2<f32>) -> f32 {
  var p = fract(q * vec2<f32>(233.34, 851.73));
  p = p + dot(p, p + 23.45);
  return fract(p.x * p.y);
}
fn vn(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h1(i), h1(i + vec2<f32>(1.0, 0.0)), w.x), mix(h1(i + vec2<f32>(0.0, 1.0)), h1(i + vec2<f32>(1.0, 1.0)), w.x), w.y);
}
const RM = mat2x2<f32>(1.6, 1.2, -1.2, 1.6);
fn fbm(q: vec2<f32>) -> f32 {
  var p = q; var a = 0.5; var s = 0.0;
  for (var i = 0; i < 5; i++) { s += a * vn(p); p = RM * p; a *= 0.5; }
  return s;
}
fn fbm3(q: vec2<f32>) -> f32 {
  var p = q; var a = 0.5; var s = 0.0;
  for (var i = 0; i < 3; i++) { s += a * vn(p); p = RM * p; a *= 0.5; }
  return s / 0.875;
}

// wisps: the lines of a slowly warped flow; each its own soft width, brightness and pace, tapering at its ends
fn wisps(p: vec2<f32>, dens: f32, so: f32, t: f32, drift: f32) -> f32 {
  let w = vec2<f32>(fbm3(p * vec2<f32>(0.55, 1.6) + so + vec2<f32>(-drift * 0.5, t * 0.03)),
                    fbm3(p * vec2<f32>(0.4, 1.2) + so + 7.3 + vec2<f32>(-drift * 0.3, -t * 0.025)));
  let s = p.y * dens + (w.x - 0.5) * 1.9 + (w.y - 0.5) * 0.9 + 0.3 * sin(p.x * 0.9 + so);
  let id = floor(s);
  let f = fract(s);
  let hA = h1(vec2<f32>(id, so));
  let hB = h1(vec2<f32>(id + 3.7, so + 1.3));
  let width = mix(0.035, 0.16, hA * hA);
  let z = (f - 0.5) / width;
  let line = exp(-z * z);
  let speed = 0.6 + 0.9 * hB;
  let env = ss(0.42, 0.78, fbm3(vec2<f32>(p.x * (0.5 + 0.4 * hA) - drift * speed + id * 3.1, id * 1.7 + t * 0.02)));
  return line * env * mix(0.55, 1.0, hB) * mix(1.0, 0.55, ss(0.08, 0.16, width));
}

// the ribbon's crest: waves of different lengths whose strengths come and go (the same formula as tlfish's crest_at)
fn crest_y(x: f32) -> f32 {
  let wa = u.w.x; let wb = u.w.y;
  let a1 = 1.0 + u.turb * 3.0;
  let a2 = 4.0 + u.swell * 6.0 + u.turb * 3.0;
  return u.surf
    + sin(x * 0.031 + wa) * a1 * (0.65 + 0.35 * sin(x * 0.0043 + wb * 0.37 + 1.1))
    + sin(x * 0.0093 - wb) * a2 * (0.75 + 0.25 * sin(x * 0.0021 + wb * 0.21))
    + sin(x * 0.0171 + wa * 0.61 + 1.3) * a1 * 0.6 * (0.5 + 0.5 * sin(x * 0.0023 - wa * 0.13))
    + sin(x * 0.057 - wa * 1.73 + 0.7) * a1 * 0.25 * (0.5 + 0.5 * sin(x * 0.011 + wb * 0.9));
}

// one layer of the ribbon over col: a translucent sheet with a lit crest, glossy threads and a soft lower edge
fn sheet(col_in: vec3<f32>, pc: vec2<f32>, H: f32, top: f32, th: f32, k: f32, lay: f32, churn: f32, t: f32) -> vec3<f32> {
  var col = col_in;
  let d = pc.y - top;
  let v = d / th;
  let edgeN = fbm3(vec2<f32>(pc.x / H * 2.3 - u.p * 2.0 + lay * 4.0, t * 0.08 + lay));
  let inside = clamp(d / 1.1 + 0.5, 0.0, 1.0) * ss(1.2 + 0.55 * edgeN, 0.3, v);
  if (inside <= 0.0 && d < -8.0) { return col; }
  let x = pc.x / H;
  let drift = fbm3(vec2<f32>(x * 1.3 - u.p * 1.6 + lay * 5.0, v * 1.5 + t * 0.05));
  var rib = mix(col, u.clight.rgb, (0.34 + 0.2 * (1.0 - v) + 0.12 * (drift - 0.5)) * k);
  let xs = x - u.p * (1.0 + lay * 0.25) - t * 0.012;
  let th1 = wisps(vec2<f32>(xs * 2.2, v * 1.0 + lay * 0.5), 5.0, 3.0 + lay * 5.0, t, u.p * 2.2);
  let th2 = wisps(vec2<f32>(xs * 3.4, v * 1.0 + 0.3), 9.0, 11.0 + lay * 3.0, t, u.p * 3.0) * 0.45;
  let threads = (th1 + th2) * (0.4 + 0.6 * (1.0 - v)) * ss(1.3, 0.55, v);
  rib += u.cfoam.rgb * threads * (0.62 + 0.25 * u.turb + 0.35 * churn) * k;
  let lv = (v - 0.8) / 0.22;
  rib += u.cfoam.rgb * exp(-lv * lv) * 0.025 * k * drift;
  col = mix(col, rib, inside);
  let brk = 0.6 + 0.4 * ss(0.25, 0.7, fbm3(vec2<f32>(x * 5.0 - u.p * 3.0 + lay * 4.0, t * 0.3)));
  let w = 0.9 + 0.7 * u.turb + 1.2 * churn;
  let dz = d / w;
  let line = exp(-dz * dz);
  let glow = exp(-max(-d, 0.0) / 4.5) * step(d, 0.0) * 0.28 + exp(-max(d, 0.0) / 6.0) * step(0.0, d) * 0.22;
  col += u.cfoam.rgb * (line * 0.62 * brk + glow * 0.4) * k;
  return col;
}

@fragment fn fs(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let pc = fc.xy / u.s;               // strip px, y down
  let H = u.r.y / u.s;
  let Wd = u.r.x / u.s;
  let q = pc / H;
  let t = u.t;
  let seed = vec2<f32>(u.seed * 17.13, u.seed * 7.31);
  let clar = 1.0 - 0.7 * u.silt;

  // the wake: what the fish left behind, spreading and fading where the current carried it
  var wk = 0.0;
  for (var i = 0; i < 24; i++) {
    let tr = u.trail[i];
    if (tr.w <= 0.0) { continue; }
    let r = (4.0 + 22.0 * tr.z) / H;
    var dd = (pc - tr.xy) / H;
    dd.x *= 0.55;
    wk += tr.w * exp(-tr.z * 1.6) * exp(-dot(dd, dd) / (r * r));
  }
  wk = min(wk, 1.6);
  let churn = min(wk, 1.0);

  // the glass channel: calm, nearly flat, a touch lighter at the top
  let bp = vec2<f32>(q.x * 0.7 - u.p * 0.4, q.y * 1.4) + seed;
  let body = fbm(bp + vec2<f32>(t * 0.02, -t * 0.015));
  var col = mix(u.ctop.rgb, u.cdeep.rgb, ss(-0.1, 1.15, q.y + (body - 0.5) * 0.35));
  col *= 0.95 + 0.1 * body;
  let sheen = ss(0.55, 0.9, fbm3(vec2<f32>(q.x * 0.5 - u.p * 0.25 - t * 0.01, q.y * 4.0) + seed + 3.0));
  col += u.clight.rgb * sheen * 0.05 * clar;
  let mk = fbm(vec2<f32>(q.x * 2.0 - u.p * 0.5, q.y * 3.0) + seed + 3.0);
  col = mix(col, u.cdeep.rgb * 1.2 + vec3<f32>(0.04, 0.035, 0.0), u.silt * ss(0.35, 0.8, mk) * 0.5);
  col *= mix(1.0, 0.45, ss(0.45, 1.0, q.y) * u.glow);

  // the ribbon: a back layer and the main sheet
  let x = pc.x;
  let top = crest_y(x) + (fbm3(vec2<f32>(x * 0.012 - u.p * 3.0, t * 0.2) + seed) - 0.5) * (2.0 + 3.0 * u.turb)
          + churn * (fbm3(vec2<f32>(x * 0.045, t * 1.4)) - 0.5) * 7.0;
  let th = H * (0.27 + 0.09 * fbm3(vec2<f32>(x * 0.006 - u.p * 1.1, t * 0.05) + seed + 2.0)) * (1.0 + 0.25 * u.turb + 0.35 * churn);
  let wb = u.w.y * 0.8 + 2.1;
  let topB = u.surf - H * 0.05 + sin(x * 0.011 - wb) * (2.0 + 4.0 * u.swell + 2.0 * u.turb) + sin(x * 0.027 + u.w.x * 0.7 + 1.9) * (1.0 + 2.0 * u.turb)
           + (fbm3(vec2<f32>(x * 0.01 - u.p * 2.2, t * 0.17) + seed + 6.0) - 0.5) * (3.0 + 3.0 * u.turb);
  let thB = H * (0.2 + 0.08 * fbm3(vec2<f32>(x * 0.008 - u.p * 0.8, t * 0.04) + seed + 8.0));
  // the deep water under the ribbon: darker with depth, slow masses, faint shafts, long current wisps
  let below = ss(top + th * 0.55, top + th * 1.9, pc.y);
  let depthB = clamp((pc.y - top) / max(1.0, H - top), 0.0, 1.0);
  let dp = vec2<f32>(q.x * 1.1 - u.p, q.y * 2.6) + seed;
  let dw = vec2<f32>(fbm(dp * 0.9 + vec2<f32>(0.0, t * 0.05)), fbm(dp * 0.9 + vec2<f32>(5.2, -t * 0.04)));
  let mass = fbm(dp * 0.7 + dw * (1.2 + 1.2 * u.turb));
  var deepCol = mix(col, u.cdeep.rgb * 0.94, ss(0.12, 1.0, depthB) * 0.5);
  deepCol = mix(deepCol, u.clight.rgb, ss(0.55, 0.9, mass) * 0.1 * clar);
  deepCol *= 0.9 + 0.2 * ss(0.25, 0.75, dw.x);
  let shaft = fbm3(vec2<f32>(q.x * 2.2 + q.y * 0.9 - t * 0.04, t * 0.07) + seed * 0.3);
  deepCol += u.clight.rgb * ss(0.52, 0.85, shaft) * (1.0 - depthB) * 0.1 * clar * (1.0 - 0.7 * u.glow);
  let dwz = wisps(vec2<f32>(q.x * 2.0, q.y), 7.0, 21.0, t, u.p * 1.6) + 0.6 * wisps(vec2<f32>(q.x * 1.3, q.y + 0.2), 4.0, 33.0, t, u.p * 1.1);
  let soft = wisps(vec2<f32>(q.x * 0.9, q.y), 3.0, 41.0, t, u.p * 0.8);
  deepCol += u.cfoam.rgb * (dwz * (0.07 + 0.08 * u.turb) + soft * 0.035) * clar * (1.0 - 0.45 * depthB);
  col = mix(col, deepCol, below);
  let trailZone = ss(top + th * 0.5, top + th * 0.9, pc.y) * (1.0 - ss(top + th * 1.3, top + th * 2.4, pc.y));
  col += u.cfoam.rgb * wisps(vec2<f32>(q.x * 2.6, q.y * 0.8), 6.0, 51.0, t, u.p * 2.0) * trailZone * 0.12 * clar;
  let k = 1.0 - 0.35 * u.silt;
  col = sheet(col, pc, H, topB, thB, 0.42 * k, 1.0, churn * 0.5, t);
  col = sheet(col, pc, H, top, th, 1.0 * k, 0.0, churn, t);

  // churned water along the wake
  if (wk > 0.01) {
    let fz = fbm3(vec2<f32>(q.x * 6.0 + u.p * 2.0, q.y * 18.0) + vec2<f32>(t * 0.7, -t * 0.4) + seed);
    col = mix(col, u.clight.rgb, churn * 0.08);
    let streak = ss(0.62 - 0.14 * churn, 0.9, fz);
    col += u.cfoam.rgb * streak * churn * (0.25 + 0.35 * u.spd);
  }
  // a big splash: whitewater that opens into a broken ring and fades
  if (u.splash.w > 0.0) {
    let age = u.splash.z;
    var s2 = (pc - u.splash.xy) / H;
    s2.x *= 0.45;
    let dist = length(s2);
    let rr = 0.05 + age * 0.5 / (1.0 + age);
    let rz = (dist - rr) / (0.035 + age * 0.05);
    let ring = exp(-rz * rz);
    let core = exp(-dist * dist / (0.006 + age * 0.03)) * exp(-age * 2.5);
    let brk = ss(0.3, 0.72, fbm3(vec2<f32>(q.x * 7.0 + u.p, q.y * 10.0) + age * 1.3));
    col += u.cfoam.rgb * (ring * 0.6 + core * (0.45 + 0.4 * brk)) * mix(0.5, 1.0, brk) * u.splash.w * exp(-age * 1.1);
  }
  // cavern: the ribbon itself glows faintly
  col += u.clight.rgb * u.glow * 0.06 * ss(0.7, 0.2, abs(pc.y - top - th * 0.3) / th);
  // a fine painted grain so it reads hand made
  col *= 0.98 + 0.04 * vn(pc * 0.55 + seed);
  col = clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));

  // the strip's rounded rectangle (shape.x: corner radius px), clear outside
  let rad = u.shape.x;
  let qd = abs(pc - vec2<f32>(Wd, H) * 0.5) - (vec2<f32>(Wd, H) * 0.5 - rad);
  let dist = length(max(qd, vec2<f32>(0.0))) + min(max(qd.x, qd.y), 0.0) - rad;
  let a = clamp(0.5 - dist * u.s, 0.0, 1.0);
  // an sRGB target re-encodes what it stores: hand it linear so it keeps the gamma values egui expects
  if (u.lin > 0.5) { col = pow(col, vec3<f32>(2.2)); }
  return vec4<f32>(col * a, a);
}
"#;

/// One frame's water: the strip in UI points, the pixels per point, and what the shader reads. Colours are 0..1.
#[derive(Clone, Debug, Default)]
pub struct Water {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    pub t: f32,
    pub turb: f32,
    pub flow: f32,
    pub swell: f32,
    pub silt: f32,
    pub glow: f32,
    pub surf: f32,
    pub seed: f32,
    /// The current's running total, the swell's two running phases.
    pub p: f32,
    pub wa: f32,
    pub wb: f32,
    pub spd: f32,
    /// The fish: x, y (points in the strip), facing, shown 0..1.
    pub fish: [f32; 4],
    pub top: [f32; 3],
    pub deep: [f32; 3],
    pub light: [f32; 3],
    pub foam: [f32; 3],
    /// x, y, age (s), strength.
    pub splash: [f32; 4],
    pub trail: Vec<[f32; 4]>,
    pub radius: f32,
}

/// The request the UI leaves for this frame, and the texture it should show (from the last run).
static WANT: Mutex<Option<Water>> = Mutex::new(None);
static SHOWN: Mutex<Option<egui::TextureId>> = Mutex::new(None);

/// The UI asks for this frame's water; the texture to show (none until the first one is drawn).
pub fn request(w: Water) -> Option<egui::TextureId> {
    if let Ok(mut g) = WANT.lock() {
        *g = Some(w);
    }
    SHOWN.lock().ok().and_then(|g| *g)
}

/// The UI's request for this frame, taken (none: no water this frame).
pub fn take() -> Option<Water> {
    WANT.lock().ok().and_then(|mut g| g.take())
}

pub struct FishWater {
    pipe: wgpu::RenderPipeline,
    buf: wgpu::Buffer,
    group: wgpu::BindGroup,
    format: wgpu::TextureFormat,
    target: Option<(wgpu::Texture, wgpu::TextureView, [u32; 2], egui::TextureId)>,
}

/// The uniform block's size in bytes (see U).
const UBYTES: usize = 176 + 24 * 16;

impl FishWater {
    /// The target is always Rgba8Unorm holding gamma values: egui samples its textures as gamma
    /// (egui-wgpu's shader), whatever the surface's format.
    pub fn new(gpu: &Gpu) -> Self {
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fish water"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fish water"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("fish water"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("fish water"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("fish water"),
            size: UBYTES as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fish water"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }],
        });
        Self { pipe, buf, group, format, target: None }
    }

    /// Draws `w` into the target (made or resized to the strip's pixels) and hands egui its texture.
    pub fn run(&mut self, gpu: &Gpu, egui: &mut egui_wgpu::Renderer, encoder: &mut wgpu::CommandEncoder, w: &Water) {
        // Never more than 1.5 device pixels a point: the water is soft, and this keeps it cheap.
        let s = w.ppp.clamp(0.5, 1.5);
        let px = [((w.w * s).round() as u32).clamp(8, 4096), ((w.h * s).round() as u32).clamp(8, 1024)];
        if self.target.as_ref().is_none_or(|t| t.2 != px) {
            let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("fish water"),
                size: wgpu::Extent3d { width: px[0], height: px[1], depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&Default::default());
            let id = match self.target.take() {
                Some((_, _, _, id)) => {
                    egui.update_egui_texture_from_wgpu_texture(&gpu.device, &view, wgpu::FilterMode::Linear, id);
                    id
                }
                None => egui.register_native_texture(&gpu.device, &view, wgpu::FilterMode::Linear),
            };
            self.target = Some((tex, view, px, id));
        }
        let Some((_, view, _, id)) = self.target.as_ref() else { return };
        let mut u = [0f32; UBYTES / 4];
        let head = [
            px[0] as f32,
            px[1] as f32,
            px[1] as f32 / w.h.max(1.0),
            w.t,
            w.turb,
            w.flow,
            w.swell,
            w.silt,
            w.glow,
            w.surf,
            w.seed,
            w.p,
            w.wa,
            w.wb,
            w.spd,
            self.format.is_srgb() as u32 as f32,
        ];
        u[..16].copy_from_slice(&head);
        u[16..20].copy_from_slice(&w.fish);
        for (k, c) in [w.top, w.deep, w.light, w.foam].iter().enumerate() {
            u[20 + k * 4..23 + k * 4].copy_from_slice(c);
            u[23 + k * 4] = 1.0;
        }
        u[36..40].copy_from_slice(&w.splash);
        u[40] = w.radius;
        for (k, tr) in w.trail.iter().take(24).enumerate() {
            u[44 + k * 4..48 + k * 4].copy_from_slice(tr);
        }
        gpu.queue.put(&self.buf, 0, bytemuck::cast_slice(&u));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("fish water"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipe);
        pass.set_bind_group(0, &self.group, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        if let Ok(mut g) = SHOWN.lock() {
            *g = Some(*id);
        }
    }
}

#[cfg(test)]
mod tests {
    /// The shader parses and validates (naga), so a typo can't reach a player as a crash at the first bite.
    #[test]
    fn shader_validates() {
        let m = wgpu::naga::front::wgsl::parse_str(super::SHADER).expect("parses");
        wgpu::naga::valid::Validator::new(Default::default(), wgpu::naga::valid::Capabilities::all())
            .validate(&m)
            .expect("validates");
    }
}
