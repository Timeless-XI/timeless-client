//! A second set of coordinates for the mane. The original UV still selects
//! skin, cutouts and dye. Flow lives in the head's rest frame so folded UVs
//! and the movement of the jaw cannot shear it across a polygon.
use crate::dat::character::{self, BoneXf, Character, Influence};
use glam::Vec3;

pub(super) struct HeadSpace {
    bones: Vec<BoneXf>,
    head: usize,
}

impl HeadSpace {
    pub(super) fn is_empty(&self) -> bool { self.bones.is_empty() }
}

pub(super) fn rest(ch: &Character) -> HeadSpace {
    let bone = ch.pc.as_ref().and_then(|pc| match pc.race {
        1 => Some(52), 2 | 3 => Some(30), 4 => Some(57),
        5 | 6 => Some(7), 7 | 8 => Some(40), _ => None,
    });
    if let Some(i) = bone.filter(|&i| i < ch.skeleton.bones.len()) {
        HeadSpace { bones: character::pose(&ch.skeleton, &[]), head: i }
    } else {
        HeadSpace { bones: Vec::new(), head: 0 }
    }
}

// Only on non-simulated face vertices. Bit 23 is beyond the cloth
// particle address range. The upper byte remains available to the renderer.
pub(super) fn coordinate(rest: &HeadSpace, influences: &[Influence]) -> u32 {
    let head = rest.bones[rest.head];
    let mut p = Vec3::ZERO;
    for i in influences {
        let bone = rest.bones.get(i.bone).copied().unwrap_or(BoneXf::IDENTITY);
        p += bone.q * (bone.s * i.pos) + bone.t * i.weight;
    }
    let local = (head.q.conjugate() * (p - head.t)) / head.s.max(Vec3::splat(1e-5));
    let pack = |v: f32, count: f32| (v.clamp(0., 1.) * count).round() as u32;
    let up = if rest.head == 7 {
        pack((0.480 - local.x) / 0.760, 255.)
    } else {
        pack((0.240 - local.x) / 0.400, 255.)
    };
    let back = pack((local.y + 0.215) / 0.440, 255.);
    let width = pack((local.z + 0.228) / 0.456, 127.);
    (1 << 23) | up | (back << 8) | (width << 16)
}

// Mip levels 768 down to 24. The profiles are style-specific. Forehead,
// nape and crown share one physical scale. Interleave only once per style.
pub(super) fn planes(index: usize) -> Vec<u8> {
    const LEN: usize = 768 * 768 + 384 * 384 + 192 * 192 + 96 * 96 + 48 * 48 + 24 * 24;
    static PLANES: &[u8; LEN * 11] = include_bytes!("../client/timeless/looks/galka_coat.bin");
    let mut rgba = Vec::with_capacity(4 * LEN);
    for i in 0..LEN {
        rgba.extend_from_slice(&[
            PLANES[index * LEN + i],
            PLANES[8 * LEN + i],
            PLANES[9 * LEN + i],
            PLANES[10 * LEN + i],
        ]);
    }
    rgba
}

// Studio uses CPU posing. Cache the face corners once, following exactly
// the two-sided batch order in character::skin_character.
pub(super) fn posed(ch: &Character) -> Vec<(usize, Vec<u32>)> {
    let rest = rest(ch);
    let mut out = Vec::new();
    if rest.is_empty() {
        return out;
    }
    let sides = super::face_sides(ch);
    let centre = sides.map_or(0., |(ax, _)| super::rest_centre(ch, ax));
    let mut i = 0;
    for part in &ch.parts {
        for g in &part.groups {
            if ch.face_texture.as_deref() != Some(g.texture.as_str()) {
                i += 1;
                continue;
            }
            let other = match sides {
                Some(sd) => super::face_other(ch, part, g, sd, centre),
                _ => vec![part.mirrored; g.triangles.len()],
            };
            let split = other.contains(&true) && other.contains(&false);
            for want in [false, true] {
                if want && !split {
                    break;
                }
                let mut corners = Vec::new();
                for (t, o) in g.triangles.iter().zip(&other) {
                    if split && *o != want {
                        continue;
                    }
                    for c in t {
                        corners.push(coordinate(&rest, &part.vertices[c.vertex as usize]));
                    }
                }
                out.push((i, corners));
                i += 1;
            }
        }
    }
    out
}

pub(super) fn keeper_planes(index: usize) -> Vec<u8> {
    const LEN: usize = 768 * 768 + 384 * 384 + 192 * 192 + 96 * 96 + 48 * 48 + 24 * 24;
    static PLANES: &[u8; LEN * 11] = include_bytes!("../client/timeless/lucent/galka_coat.bin");
    let mut rgba = Vec::with_capacity(4 * LEN);
    for i in 0..LEN {
        rgba.extend_from_slice(&[
            PLANES[index * LEN + i],
            PLANES[8 * LEN + i],
            PLANES[9 * LEN + i],
            PLANES[10 * LEN + i],
        ]);
    }
    rgba
}
