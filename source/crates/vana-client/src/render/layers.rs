//! Timeless XI. Each style has its own contact and ridge mask in the
//! model's head space. A folded or repeated UV island can receive shade
//! in one place and catch the light in another. The maps have no colour.
//! Channel R is the lower layer, G the lip that projects above it.
use super::Gpu;
use std::io::Read;
use wgpu::util::DeviceExt;

const SIDE: usize = 80;
const VOLUME: usize = SIDE * SIDE * SIDE * 2;
const ARCHIVE: &[u8] = include_bytes!("layers.bin");
const EMPTY: usize = 64;

#[derive(Debug, PartialEq)]
struct Field {
    bounds: [u32; 3],
    compressed: &'static [u8],
}

fn field(index: usize) -> Option<Field> {
    if index >= EMPTY || ARCHIVE.get(..4)? != b"HLC1" {
        return None;
    }
    let start = 4 + index * 20;
    let mut data = ARCHIVE.get(start..start + 20)?.chunks_exact(4);
    let mut word = || Some(u32::from_le_bytes(data.next()?.try_into().ok()?));
    let from = word()? as usize;
    let end = word()? as usize;
    Some(Field { bounds: [word()?, word()?, word()?], compressed: ARCHIVE.get(from..end)? })
}

fn unpack(index: usize) -> Option<Vec<u8>> {
    let data = field(index)?;
    let mut pixels = Vec::with_capacity(VOLUME);
    flate2::read::ZlibDecoder::new(data.compressed).take(VOLUME as u64 + 1).read_to_end(&mut pixels).ok()?;
    (pixels.len() == VOLUME).then_some(pixels)
}

#[derive(Default)]
pub(super) struct Cache {
    fields: std::sync::OnceLock<Box<[std::sync::OnceLock<wgpu::TextureView>]>>,
}

impl Cache {
    pub(super) fn get<'a>(&'a self, gpu: &Gpu, race: u8, style: u8, flags: &mut [u32]) -> &'a wgpu::TextureView {
        let key = if (1..=8).contains(&race) && (1..=8).contains(&style) && !matches!((race, style), (1, 5) | (2, 8)) {
            usize::from((race - 1) * 8 + style - 1)
        } else {
            EMPTY
        };
        if let Some(info) = field(key) {
            flags[1..4].copy_from_slice(&info.bounds);
        }
        // No duplicate textures per palette or per actor. Other materials
        // use a shared two-byte neutral volume.
        let fields = self.fields.get_or_init(|| (0..=EMPTY).map(|_| Default::default()).collect());
        fields[key].get_or_init(|| {
            let data = unpack(key);
            let side = if data.is_some() { SIDE as u32 } else { 1 };
            gpu.device
                .create_texture_with_data(
                    &gpu.queue,
                    &wgpu::TextureDescriptor {
                        label: Some("Hair layer contacts"),
                        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: side },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D3,
                        format: wgpu::TextureFormat::Rg8Unorm,
                        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                        view_formats: &[],
                    },
                    wgpu::util::TextureDataOrder::LayerMajor,
                    data.as_deref().unwrap_or(&[0, 0]),
                )
                .create_view(&Default::default())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zone_shader_parses_before_staging_a_client() {
        let source = include_str!("zone.wgsl");
        if let Err(error) = wgpu::naga::front::wgsl::parse_str(source) {
            panic!("{}", error.emit_to_string(source));
        }
    }

    #[test]
    fn each_cut_has_a_valid_unique_field() {
        let mut ranges = std::collections::HashSet::new();
        for i in 0..64 {
            // The bare scalp (chin only) and the asymmetric F8 sweep use
            // analytic falloffs directly in their own coordinates.
            if matches!(i, 4 | 15) {
                continue;
            }
            let f = field(i).unwrap();
            assert!(f.bounds.iter().all(|&b| (b >> 8) > (b & 255) && (b >> 8) <= 255));
            assert!(ranges.insert(f.compressed));
            let p = unpack(i).unwrap();
            assert!(p.chunks_exact(2).any(|v| v[0] > 12));
        }
        assert_eq!(ranges.len(), 62);
        assert!(field(EMPTY).is_none());
        assert!(unpack(EMPTY).is_none());
    }
}
