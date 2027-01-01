//! A second, local-only material atlas. The four regions are independently
//! baked, with no dependencies on a retail texture or an external asset path.
//! Cut-out foliage has its colour dilated beyond the leaf before reduction.
//! In other regions the fourth channel is a material parameter, not opacity.
use crate::render::Gpu;
use wgpu::util::DeviceExt;
const EDGE: usize = 4096;
const PART: usize = EDGE / 2;

fn unpack(data: &mut [u8], slot: usize, bytes: &[u8]) {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("scenery texture");
    let mut plane = vec![0; PART * PART * 4];
    let info = dec.next_frame(&mut plane).expect("material texture data");
    assert_eq!((info.width, info.height, info.color_type), (2048, 2048, png::ColorType::Rgba));
    let x = (slot % 2) * PART;
    let y = (slot / 2) * PART;
    for (v, line) in plane.chunks_exact(PART * 4).enumerate() {
        let offset = ((y + v) * EDGE + x) * 4;
        data[offset..offset + PART * 4].copy_from_slice(line);
    }
}
fn pigments() -> Vec<u8> {
    let mut packed = vec![0; EDGE * EDGE * 4];
    packed.reserve(EDGE * EDGE * 4 / 3);
    unpack(&mut packed, 0, include_bytes!("botany.png"));
    unpack(&mut packed, 1, include_bytes!("terrace.png"));
    unpack(&mut packed, 2, include_bytes!("workshop.png"));
    unpack(&mut packed, 3, include_bytes!("tides.png"));
    let mut width = EDGE;
    let mut at = 0;
    for _ in 0..6 {
        let side = width / 2;
        let end = packed.len();
        packed.resize(end + side * side * 4, 0);
        let (old, next) = packed.split_at_mut(end);
        let source = &old[at..];
        for (y, row) in next.chunks_exact_mut(4 * side).enumerate() {
            let a = &source[8 * width * y..][..4 * width];
            let b = &source[8 * width * y + 4 * width..][..4 * width];
            for (x, dst) in row.chunks_exact_mut(4).enumerate() {
                let start = x * 8;
                for i in 0..4 {
                    let k = start + i;
                    let c = (a[k] as u32 + a[k + 4] as u32 + b[k] as u32 + b[k + 4] as u32 + 2) / 4;
                    dst[i] =
                        if i == 3 && x < side / 2 && y < side / 2 { (c * 105 / 100).min(255) as u8 } else { c as u8 };
                }
            }
        }
        width = side;
        at = end;
    }
    packed
}
pub(crate) fn upload(gpu: &Gpu, enabled: bool) -> wgpu::TextureView {
    let (side, count, pixels) = if enabled { (EDGE as u32, 7, pigments()) } else { (1, 1, vec![255; 4]) };
    let tex = gpu.device.create_texture_with_data(
        &gpu.queue,
        &wgpu::TextureDescriptor {
            label: Some("Gullwatch material studies"),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
            mip_level_count: count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        &pixels,
    );
    tex.create_view(&Default::default())
}

// A fixed, periodic volume. A vertically clamped sampler leaves the cloud
// ceiling clear above the town. The linearised volume is laid out in PNG
// rows to avoid another decoder, and unpacked only for this local preview.
pub(crate) fn atmosphere(gpu: &Gpu, enabled: bool) -> wgpu::TextureView {
    let (side, strata, voxels) = if enabled {
        let bytes = include_bytes!("nimbus.png");
        let mut dec = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("sky volume");
        let mut raw = vec![0; 256 * 256 * 64 * 4];
        let hdr = dec.next_frame(&mut raw).expect("sky samples");
        assert_eq!((hdr.width, hdr.height, hdr.color_type), (2048, 2048, png::ColorType::Rgba));
        (256u32, 64u32, raw)
    } else {
        (1u32, 1u32, vec![0; 4])
    };
    let texture = gpu.device.create_texture_with_data(
        &gpu.queue,
        &wgpu::TextureDescriptor {
            label: Some("Gullwatch cloud sea"),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: strata },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        &voxels,
    );
    texture.create_view(&Default::default())
}
