//! Timeless XI (Settings' Ground Cover, client/mod.rs): grass, wildflowers, ferns and mushrooms on the zone's own
//! grassy ground, in FFXI's painted style.
//!
//! At zone load the up-facing ground the zone paints green (its opaque meshes whose texture is mostly green: West
//! Ronfaure's ron_wf, ron_ro and ron_riv) is kept, triangle by triangle, binned into cells. Round the camera each
//! cell is scattered with tufts where the ground's own texel is green, so the dirt roads and paths painted into the
//! same texture stay bare; each tuft takes that texel's colour and the triangle's baked vertex light, so it grows out
//! of the ground in its colours and is as shaded as the ground under it. Flowers grow in drifts in the open, ferns
//! mushrooms under the trees. They sway in the trees' wind, are dappled under the trees like the ground, and grow in
//! and fade out at the edge of their reach.
//!
//! Each tuft takes the ground's colour round its foot (a few texels averaged, as the eye sees the ground there), so
//! it melts into the ground rather than standing on it. The grass bends away from whoever walks through (us, our
//! chocobo, the townsfolk and the mobs round the camera) and springs back behind them over a second and a half.
//! Wind rolls across the field in slow waves, and when a gust comes through (the same gusts that shake leaves off
//! the trees, render/drift.rs) it sweeps across as a bright wave of bent grass.
//!
//! Painted, as the zone is: the blades' colour is brushed with the zone's own grass ground texture, read from the
//! player's own install at zone load and kept in memory only. (The atlas still cuts out the zone's painted
//! seedlings, `plant_sprites`, but they are no longer drawn: stretched to grass size they read as odd little trees,
//! owner 2026-12-14; low broad-leaved weeds, WEED, grow in their place.)

use super::Gpu;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::sync::Arc;

/// Cell side (yalms) the ground is binned and scattered by.
pub const CELL: f32 = 12.0;
/// How far round the camera the cover grows (yalms); it fades out over the last FADE.
pub const REACH: f32 = 30.0;
/// Past REACH the grass goes on thinner to FAR (owner 2026-12-16: the grass ended in a ring 30 yalms out; then "it
/// looks cluttered"): a sixth of the grass, half again the size, so hillsides read as grass; it fades out over FADE at
/// FAR.
pub const FAR: f32 = 55.0;
pub const FADE: f32 = 12.0;
/// Tufts per square yalm of fully green ground.
pub const DENSITY: f32 = 10.0;
/// The most tufts drawn at once.
pub const MAX: usize = 80_000;
/// The trees whose canopies dapple the cover (the nearest, as zone.wgsl's `canopy`).
pub const CANOPIES: usize = 16;

/// The cover's kinds (Inst::look's whole part).
pub const GRASS: u32 = 0;
pub const FLOWER: u32 = 1;
/// No longer grown (too large among the grass); kept so the numbers of the others stay put.
pub const FERN: u32 = 2;
pub const MUSHROOM: u32 = 3;
/// Grass of other sorts, in patches: tall wild grass going to seed, a short close turf, and a tuft gone dry.
pub const WILD: u32 = 4;
pub const SHORT: u32 = 5;
pub const DRY: u32 = 6;
/// A low broad-leaved weed: a rosette of leaves lying near the ground, as plantain grows in a meadow (owner,
/// 2026-12-14: the zone's painted seedlings, stretched to grass size, read as odd little trees, and went).
pub const WEED: u32 = 7;
/// The most plant sprites kept, and the most bending places (people and the footprints behind them) at once.
pub const SPRITES: usize = 24;
pub const PUSH: usize = 24;
/// Seconds trodden grass takes to spring back.
pub const SPRING: f32 = 1.6;
/// How near the camera (yalms) grass and flowers are 3D (vs_blades), the crossfade to the cards over its last
/// NEAR_FADE, the most tufts drawn so, and each tuft's vertices (12 strips of 21).
pub const NEAR: f32 = 9.0;
pub const NEAR_FADE: f32 = 1.5;
pub const NEAR_MAX: usize = 8000;
pub const TUFT_VERTS: u32 = 252;

/// Whether a kind of tuft is 3D near the camera (the shader's solid_kind): grasses, flowers and mushrooms.
pub fn solid_kind(kind: u32) -> bool {
    matches!(kind, GRASS | FLOWER | MUSHROOM | WILD | SHORT | DRY | WEED)
}

/// The tufts drawn 3D from `eye`: grasses, flowers and mushrooms within NEAR (and a little, for the crossfade's far side),
/// the nearest first when there are more than NEAR_MAX.
pub fn near_tufts(tufts: &[Inst], eye: Vec3) -> Vec<Inst> {
    let mut near: Vec<(f32, Inst)> = tufts
        .iter()
        .filter(|t| solid_kind(t.look[3].floor() as u32))
        .map(|t| (Vec3::new(t.at[0], t.at[1], t.at[2]).distance(eye), *t))
        .filter(|(d, _)| *d <= NEAR + 0.5)
        .collect();
    if near.len() > NEAR_MAX {
        near.select_nth_unstable_by(NEAR_MAX, |a, b| a.0.total_cmp(&b.0));
        near.truncate(NEAR_MAX);
    }
    near.into_iter().map(|(_, t)| t).collect()
}
/// The atlas: the paint swatch on the left half, the plant sprites on the right.
pub const ATLAS_W: u32 = 512;
pub const ATLAS_H: u32 = 256;

/// The zone's own painted plants and grass for the cover, built at zone load from the player's install (in memory
/// only, never saved or shipped): its grass ground texture (to brush the blades with) and the small plants cut out
/// of its low plants' textures.
#[derive(Clone, Debug, Default)]
pub struct Atlas {
    /// ATLAS_W x ATLAS_H RGBA.
    pub rgba: Vec<u8>,
    /// Each sprite's rectangle (u0, v0, u1, v1).
    pub sprites: Vec<[f32; 4]>,
    /// The paint swatch's mean green (0..1).
    pub paint_mean: [f32; 3],
}

/// The plant sprites in a cut-out plant texture (as pixel rectangles x0, y0, x1, y1): its separate opaque shapes
/// that are plainly green and a small upright plant's size and shape (a seedling on its stem: no bark, no
/// branches, no wide leafy sprays or flat crosses of leaves, which stand up as large smears among the grass).
pub fn plant_sprites(w: u32, h: u32, rgba: &[u8]) -> Vec<[u32; 4]> {
    let (w, h) = (w as usize, h as usize);
    if rgba.len() < w * h * 4 {
        return Vec::new();
    }
    let solid = |k: usize| rgba[k * 4 + 3] >= 128;
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    for start in 0..w * h {
        if seen[start] || !solid(start) {
            continue;
        }
        seen[start] = true;
        let (mut stack, mut n, mut green) = (vec![start], 0u32, 0u32);
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        while let Some(k) = stack.pop() {
            let (x, y) = (k % w, k / w);
            n += 1;
            let px = &rgba[k * 4..k * 4 + 3];
            if px[1] as i32 * 2 > px[0] as i32 + px[2] as i32 + 8 {
                green += 1;
            }
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                        continue;
                    }
                    let q = ny as usize * w + nx as usize;
                    if !seen[q] && solid(q) {
                        seen[q] = true;
                        stack.push(q);
                    }
                }
            }
        }
        let (bw, bh) = (x1 - x0, y1 - y0);
        if n >= 80
            && green * 100 >= n * 85
            && (10..=100).contains(&bw)
            && (14..=100).contains(&bh)
            && bh as f32 >= bw as f32 * 1.4
        {
            out.push([x0 as u32, y0 as u32, x1 as u32, y1 as u32]);
        }
    }
    out
}

impl Atlas {
    /// The paint swatch (`paint`: width, height, RGBA, scaled to fill the left half) and the sprites (each its
    /// texture's width and RGBA and its rectangle), packed in rows with a clear border, tallest first, as many as fit.
    pub fn build(paint: (u32, u32, &[u8]), plants: &[(u32, &[u8], [u32; 4])]) -> Atlas {
        let mut rgba = vec![0u8; (ATLAS_W * ATLAS_H * 4) as usize];
        let (pw, ph, prgba) = paint;
        let half = ATLAS_W / 2;
        if pw > 0 && ph > 0 && prgba.len() >= (pw * ph * 4) as usize {
            for y in 0..ATLAS_H {
                for x in 0..half {
                    let (sx, sy) = (x * pw / half, y * ph / ATLAS_H);
                    let (s, d) = (((sy * pw + sx) * 4) as usize, ((y * ATLAS_W + x) * 4) as usize);
                    // Only the grass is paint: the rock and dirt painted into the same texture are left alpha 0
                    // (the shader brushes with its green texels only)
                    rgba[d..d + 3].copy_from_slice(&prgba[s..s + 3]);
                    rgba[d + 3] = if greenness(&[prgba[s], prgba[s + 1], prgba[s + 2], 255]) > 0.0 { 255 } else { 0 };
                }
            }
        }
        let paint_mean = if pw > 0 && prgba.len() >= (pw * ph * 4) as usize {
            mean_green(&prgba[..(pw * ph * 4) as usize])
        } else {
            [0.3, 0.4, 0.22]
        };
        let mut order: Vec<usize> = (0..plants.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(plants[i].2[3] - plants[i].2[1]));
        let (mut cx, mut cy, mut row) = (half + 2, 2u32, 0u32);
        let mut sprites = Vec::new();
        for i in order {
            let (tw, trgba, [x0, y0, x1, y1]) = plants[i];
            let (bw, bh) = (x1 - x0, y1 - y0);
            if cx + bw + 2 > ATLAS_W {
                (cx, cy, row) = (half + 2, cy + row + 3, 0);
            }
            if cy + bh + 2 > ATLAS_H || sprites.len() >= SPRITES {
                continue;
            }
            for y in 0..bh {
                for x in 0..bw {
                    let s = (((y0 + y) * tw + x0 + x) * 4) as usize;
                    let d = (((cy + y) * ATLAS_W + cx + x) * 4) as usize;
                    if let Some(px) = trgba.get(s..s + 4) {
                        rgba[d..d + 4].copy_from_slice(px);
                    }
                }
            }
            sprites.push([
                cx as f32 / ATLAS_W as f32,
                cy as f32 / ATLAS_H as f32,
                (cx + bw) as f32 / ATLAS_W as f32,
                (cy + bh) as f32 / ATLAS_H as f32,
            ]);
            cx += bw + 3;
            row = row.max(bh);
        }
        Atlas { rgba, sprites, paint_mean }
    }
}

/// One triangle of green ground: its corners (world, y down), their texture coordinates and baked light (vertex
/// colour, 0..1), and which of the field's textures paints it.
#[derive(Clone, Copy, Debug)]
pub struct Tri {
    pub p: [Vec3; 3],
    pub uv: [[f32; 2]; 3],
    pub col: [[f32; 3]; 3],
    pub tex: u16,
}

/// A zone's green ground, binned by cell, the textures that paint it and its trees.
#[derive(Default)]
pub struct Field {
    pub cells: HashMap<(i32, i32), Vec<Tri>>,
    /// Width, height, RGBA.
    pub textures: Vec<(u32, u32, Vec<u8>)>,
    /// Each texture's mean grass colour (its green texels, 0..1), that every tuft leans toward so the ground's dark
    /// and brown specks don't grow black or brown tufts.
    pub means: Vec<[f32; 3]>,
    /// The trees (render tree_spot: x, foot y, z, height), for ferns and mushrooms under them.
    pub trees: Vec<[f32; 4]>,
    /// The zone's own paint and plants (None in a zone with no plant sprites and before it's built).
    pub atlas: Option<Arc<Atlas>>,
}

/// One tuft on the GPU: x, y (its foot, y down), z, size; its colour (gamma 0..1, baked light in) and its look: the
/// kind plus a fraction that seeds its shape.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct Inst {
    /// Change in ground Y per unit X and Z. Keeps scattered blades planted on hills.
    pub slope: [f32; 2],
    pub at: [f32; 4],
    pub look: [f32; 4],
}

pub fn cell_of(x: f32, z: f32) -> (i32, i32) {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}

/// Whether a texel is green enough to grow on (as the leaves' and trees' test), and how green (0..1).
pub fn greenness(px: &[u8]) -> f32 {
    let (r, g, b) = (px[0] as f32, px[1] as f32, px[2] as f32);
    // Green over red too, not only over red and blue together: a dull olive-brown path passes the leaves' test
    if px[3] < 64 || g * 2.0 <= r + b + 8.0 || g <= r + 2.0 {
        return 0.0;
    }
    ((g - r) / 255.0 * 16.0 + (g - (r + b) / 2.0) / 255.0 * 5.0).clamp(0.0, 1.0)
}

/// Whether a texture is ground cover can grow on: a third or more of its texels green.
pub fn green_ground(rgba: &[u8]) -> bool {
    let (mut vis, mut green) = (0u32, 0u32);
    // An opaque texture: its alpha means nothing
    for px in rgba.chunks_exact(4).step_by(3) {
        vis += 1;
        if greenness(&[px[0], px[1], px[2], 255]) > 0.0 {
            green += 1;
        }
    }
    vis > 0 && green * 3 >= vis
}

/// A texture's green texels' mean colour (0..1).
pub fn mean_green(rgba: &[u8]) -> [f32; 3] {
    let (mut sum, mut n) = ([0f32; 3], 0f32);
    for px in rgba.chunks_exact(4).step_by(2) {
        if greenness(&[px[0], px[1], px[2], 255]) > 0.0 {
            for k in 0..3 {
                sum[k] += px[k] as f32 / 255.0;
            }
            n += 1.0;
        }
    }
    if n == 0.0 { [0.3, 0.4, 0.22] } else { sum.map(|v| v / n) }
}

fn hash(x: u32) -> f32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

fn noise(x: f32, z: f32) -> f32 {
    let (ix, iz) = (x.floor(), z.floor());
    let (fx, fz) = (x - ix, z - iz);
    let corner = |a: f32, b: f32| hash((a as i32 as u32).wrapping_mul(73_856_093) ^ (b as i32 as u32).wrapping_mul(19_349_663));
    let (u, v) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let top = corner(ix, iz) * (1.0 - u) + corner(ix + 1.0, iz) * u;
    let bottom = corner(ix, iz + 1.0) * (1.0 - u) + corner(ix + 1.0, iz + 1.0) * u;
    top * (1.0 - v) + bottom * v
}

impl Field {
    /// The zone's green ground from its scene: every drawn placement's high-detail mesh (no cut-outs), its opaque
    /// models painted with a green_ground texture, their triangles facing up.
    pub fn build(scene: &crate::dat::zone::ZoneScene, trees: &[[f32; 4]]) -> Option<Field> {
        let mesh_names: std::collections::HashSet<&str> = scene.meshes.iter().map(|m| m.name.as_str()).collect();
        let meshes: HashMap<&str, &crate::dat::zone::Mmb> = scene.meshes.iter().map(|m| (m.name.as_str(), m)).collect();
        let mut tex_slot: HashMap<String, Option<u16>> = HashMap::new();
        let mut field = Field { trees: trees.to_vec(), ..Default::default() };
        for p in scene.placements.iter().filter(|p| p.drawn() && p.id == 0) {
            let [_, _, high] = p.lod_names(|n| mesh_names.contains(n));
            let Some(mesh) = meshes.get(high.as_ref()) else { continue };
            if mesh.name.starts_with('_') {
                continue;
            }
            let m = Mat4::from_cols_array_2d(&p.matrix());
            for model in &mesh.models {
                if model.blending & 0x8000 != 0 || model.indices.is_empty() {
                    continue;
                }
                let slot = *tex_slot.entry(model.texture.clone()).or_insert_with(|| {
                    let t = scene.textures.iter().find(|t| t.name == model.texture)?;
                    if !green_ground(t.rgba()) {
                        return None;
                    }
                    field.textures.push((t.width, t.height, t.rgba().to_vec()));
                    field.means.push(mean_green(t.rgba()));
                    Some(field.textures.len() as u16 - 1)
                });
                let Some(slot) = slot else { continue };
                let tris: Vec<[u16; 3]> = if model.strip {
                    model
                        .indices
                        .windows(3)
                        .enumerate()
                        .map(|(i, w)| if i % 2 == 0 { [w[0], w[1], w[2]] } else { [w[1], w[0], w[2]] })
                        .collect()
                } else {
                    model.indices.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
                };
                for t in tris {
                    let Some(v) = t.map(|i| model.vertices.get(i as usize)).into_iter().collect::<Option<Vec<_>>>()
                    else {
                        continue;
                    };
                    let p3 = [0, 1, 2].map(|k| m.transform_point3(Vec3::from(v[k].pos)));
                    let n = (p3[1] - p3[0]).cross(p3[2] - p3[0]);
                    let area = n.length() / 2.0;
                    // Facing up (y down: the normal's y well below zero, either winding)
                    if area < 0.01 || (n.y / (2.0 * area)).abs() < 0.75 {
                        continue;
                    }
                    let col = [0, 1, 2].map(|k| {
                        let c = v[k].color;
                        [(c >> 16) & 255, (c >> 8) & 255, c & 255].map(|x| x as f32 / 255.0)
                    });
                    let tri = Tri { p: p3, uv: [0, 1, 2].map(|k| v[k].uv), col, tex: slot };
                    let centre = (p3[0] + p3[1] + p3[2]) / 3.0;
                    field.cells.entry(cell_of(centre.x, centre.z)).or_default().push(tri);
                }
            }
        }
        if field.cells.is_empty() {
            return None;
        }
        // The paint: the green ground texture with the most ground
        let mut uses = vec![0usize; field.textures.len()];
        for t in field.cells.values().flatten() {
            uses[t.tex as usize] += 1;
        }
        let most = (0..uses.len()).max_by_key(|&i| uses[i]).unwrap_or(0);
        // The plants: sprites cut out of the low plants' green cut-out textures
        let mut seen = std::collections::HashSet::new();
        let mut cut: Vec<(u32, &[u8], [u32; 4])> = Vec::new();
        for m in scene.meshes.iter().filter(|m| m.name.starts_with('_') && m.max[1] - m.min[1] < 3.0) {
            for model in m.models.iter().filter(|md| !md.indices.is_empty()) {
                if !seen.insert(model.texture.as_str()) {
                    continue;
                }
                let Some(t) = scene.textures.iter().find(|t| t.name == model.texture) else { continue };
                if !crate::render::green_texture(t.rgba()) {
                    continue;
                }
                for r in plant_sprites(t.width, t.height, t.rgba()) {
                    cut.push((t.width, t.rgba(), r));
                }
            }
        }
        let atlas = field.textures.get(most).map(|(w, h, rgba)| Arc::new(Atlas::build((*w, *h, rgba), &cut)));
        field.atlas = atlas;
        Some(field)
    }

    /// The ground's colour round a spot as the eye takes it in: its texel and four near it (1.5 texels off).
    fn ground_colour(&self, tex: u16, uv: [f32; 2]) -> [f32; 3] {
        let Some((w, h, _)) = self.textures.get(tex as usize) else { return [0.3, 0.4, 0.22] };
        let (du, dv) = (1.5 / *w as f32, 1.5 / *h as f32);
        let mut sum = [0f32; 3];
        for (a, b) in [(0.0, 0.0), (du, 0.0), (-du, 0.0), (0.0, dv), (0.0, -dv)] {
            let px = self.texel(tex, [uv[0] + a, uv[1] + b]);
            for k in 0..3 {
                sum[k] += px[k] as f32 / 255.0 / 5.0;
            }
        }
        sum
    }

    fn texel(&self, tex: u16, uv: [f32; 2]) -> [u8; 4] {
        let Some((w, h, rgba)) = self.textures.get(tex as usize) else { return [0; 4] };
        let x = ((uv[0].rem_euclid(1.0) * *w as f32) as u32).min(w - 1);
        let y = ((uv[1].rem_euclid(1.0) * *h as f32) as u32).min(h - 1);
        let i = ((y * w + x) * 4) as usize;
        rgba.get(i..i + 4).map_or([0; 4], |s| [s[0], s[1], s[2], s[3]])
    }

    /// Under a tree's canopy: how near its trunk (1 at it, 0 at the canopy's edge or beyond).
    fn under_tree(&self, x: f32, z: f32) -> f32 {
        let mut best = 0.0f32;
        for t in &self.trees {
            let r = 1.5 + 0.2 * t[3];
            let d = ((t[0] - x).powi(2) + (t[2] - z).powi(2)).sqrt();
            best = best.max(1.0 - d / r);
        }
        best
    }

    /// A cell's tufts, the same every time: each triangle gets its share by area, at hashed spots, kept where the
    /// texel there is green (more where greener).
    pub fn scatter(&self, cell: (i32, i32)) -> Vec<Inst> {
        let Some(tris) = self.cells.get(&cell) else { return Vec::new() };
        let mut out = Vec::new();
        let seed0 = (cell.0 as u32).wrapping_mul(2_654_435_761) ^ (cell.1 as u32).wrapping_mul(40_503);
        for (ti, t) in tris.iter().enumerate() {
            let n = (t.p[1] - t.p[0]).cross(t.p[2] - t.p[0]);
            let area = n.length() / 2.0;
            let slope = if n.y.abs() > 1e-4 { [-n.x / n.y, -n.z / n.y] } else { [0.0; 2] };
            let seed = seed0 ^ (ti as u32).wrapping_mul(0x01000193);
            let want = area * DENSITY + hash(seed);
            for k in 0..(want as u32).min(400) {
                let s = seed.wrapping_add(k.wrapping_mul(0x9E37_79B9));
                let (mut a, mut b) = (hash(s ^ 1), hash(s ^ 2));
                if a + b > 1.0 {
                    (a, b) = (1.0 - a, 1.0 - b);
                }
                let c = 1.0 - a - b;
                let p = t.p[0] * c + t.p[1] * a + t.p[2] * b;
                let uv = [0, 1].map(|j| t.uv[0][j] * c + t.uv[1][j] * a + t.uv[2][j] * b);
                // The ground is opaque: its texture's alpha means nothing here
                let mut px = self.texel(t.tex, uv);
                px[3] = 255;
                let green = greenness(&px);
                if green <= 0.0 || hash(s ^ 3) > green.sqrt() {
                    continue;
                }
                // Meadows grow in clumps and thin patches, not evenly (owner 2026-12-16, a pass on the grass): a
                // broad noise keeps from about half of the tufts where it's sparse to all where it's lush
                let lush = noise(p.x / 7.0 + 5.1, p.z / 7.0 - 8.3);
                // Owner 2026-12-16, "it looks cluttered": stronger clumping, so there is open lawn (the painted ground)
                // between lusher patches instead of tufts evenly everywhere
                let keep = 0.22 + 0.85 * ((lush - 0.3) / 0.45).clamp(0.0, 1.0);
                if hash(s ^ 11) > keep {
                    continue;
                }
                let light = [0, 1, 2].map(|j| t.col[0][j] * c + t.col[1][j] * a + t.col[2][j] * b);
                // The ground's colour round it as the scenery draws it (texel x vertex light x 2), in gamma, a little
                // toward the texture's green so a dark speck doesn't grow a black tuft
                let mean = self.means.get(t.tex as usize).copied().unwrap_or([px[0], px[1], px[2]].map(|v| v as f32 / 255.0));
                let round = self.ground_colour(t.tex, uv);
                let mut colour = [0, 1, 2].map(|j| ((round[j] * 0.85 + mean[j] * 0.15) * light[j] * 2.0).min(1.0));
                // Broad drifts of colour across a meadow, a little yellower here, a little bluer and deeper there, as
                // grass grows in sun and in damp, so a field isn't one green
                let hue = noise(p.x / 14.0 + 77.0, p.z / 14.0 + 3.0);
                let tone = [0.96 + 0.1 * hue, 1.0 + 0.03 * hue, 1.05 - 0.15 * hue];
                let bright = 0.95 + 0.1 * noise(p.x / 4.0 - 9.0, p.z / 4.0 + 21.0);
                colour = [0, 1, 2].map(|j| (colour[j] * tone[j] * bright).min(1.0));
                let under = self.under_tree(p.x, p.z);
                let roll = hash(s ^ 4);
                let drift = noise(p.x / 9.0, p.z / 9.0);
                // The grass varies by patch: tall wild grass here, a short turf there (and in the trees' shade),
                // now and then a tuft gone dry
                let patch = noise(p.x / 5.0 + 31.7, p.z / 5.0 - 12.3);
                let kind = if under > 0.25 && roll < 0.026 {
                    MUSHROOM
                } else if under <= 0.0 && drift > 0.68 && roll < 0.05 {
                    FLOWER
                } else if hash(s ^ 10) < if under > 0.2 { 0.02 } else { 0.006 } {
                    WEED
                } else if under <= 0.0 && patch > 0.78 && hash(s ^ 8) < 0.45 {
                    WILD
                } else if patch < 0.45 || lush < 0.45 || (under > 0.3 && hash(s ^ 8) < 0.6) {
                    // Mostly a low turf; the taller meadow grass where it grows lush
                    SHORT
                } else if hash(s ^ 9) < 0.08 {
                    DRY
                } else {
                    GRASS
                };
                let size = match kind {
                    GRASS | DRY => 0.16 + 0.125 * hash(s ^ 5),
                    WILD => 0.28 + 0.14 * hash(s ^ 5),
                    SHORT => 0.095 + 0.065 * hash(s ^ 5),
                    FLOWER => 0.16 + 0.08 * hash(s ^ 5),
                    WEED => 0.14 + 0.08 * hash(s ^ 5),
                    _ => 0.08 + 0.06 * hash(s ^ 5),
                };
                // Worn short toward the paths and bare earth (where the ground's green gives out), fuller in the lush
                // patches
                let size = size * (0.6 + 0.4 * green.min(1.0).sqrt()) * (0.9 + 0.2 * lush);
                out.push(Inst {
                    slope,
                    at: [p.x, p.y, p.z, size],
                    look: [colour[0], colour[1], colour[2], kind as f32 + hash(s ^ 6) * 0.98],
                });
                // Grass grows in clumps, not as lone tufts dotted over a lawn (owner 2026-12-16, "grass needs work"):
                // a meadow tuft has a few short ones crowded round its foot, a little lighter and yellower, on the
                // ground's own slope
                if matches!(kind, GRASS | WILD) && hash(s ^ 12) < 0.4 + 0.4 * lush {
                    for j in 0..(1 + (hash(s ^ 13) * 3.0) as u32) {
                        let a = (hash(s ^ (20 + j)) + j as f32 / 3.0) * std::f32::consts::TAU;
                        let r = 0.12 + 0.22 * hash(s ^ (30 + j));
                        let (dx, dz) = (a.cos() * r, a.sin() * r);
                        let dy = slope[0] * dx + slope[1] * dz;
                        let lift = 1.03 + 0.06 * hash(s ^ (40 + j));
                        out.push(Inst {
                            slope,
                            at: [p.x + dx, p.y + dy, p.z + dz, (0.082 + 0.056 * hash(s ^ (50 + j))) * (0.7 + 0.3 * green.min(1.0))],
                            look: [
                                (colour[0] * lift * 1.02).min(1.0),
                                (colour[1] * lift).min(1.0),
                                (colour[2] * lift * 0.96).min(1.0),
                                SHORT as f32 + hash(s ^ (60 + j)) * 0.98,
                            ],
                        });
                    }
                }
            }
        }
        lift_dark(&mut out);
        out
    }
}

/// The tufts' colour comes from the ground under each as the scenery paints it (texel x vertex light x 2), but some
/// spots sit on a hidden or under-layer piece of ground whose light is near black, so a few tufts drew as black
/// silhouettes on a bright lawn (owner's shots 2026-12-16). Lifts any tuft much darker than its cell's typical tuft up
/// toward it (a real shade, under a tree, darkens its whole neighbourhood, so it stays).
pub fn lift_dark(tufts: &mut [Inst]) {
    let lum = |l: &[f32; 4]| 0.3 * l[0] + 0.55 * l[1] + 0.15 * l[2];
    if tufts.len() < 8 {
        return;
    }
    let mut order: Vec<usize> = (0..tufts.len()).collect();
    order.sort_by(|&a, &b| lum(&tufts[a].look).total_cmp(&lum(&tufts[b].look)));
    let mid = tufts[order[order.len() / 2]].look;
    let median = lum(&mid);
    if median <= 0.02 {
        return;
    }
    for t in tufts.iter_mut() {
        let l = lum(&t.look);
        if l < 0.72 * median {
            // Near black has no hue worth keeping: take the typical tuft's colour; a dim one keeps its own
            let k = 0.82 * median / l.max(1e-3);
            let own = (l / (0.5 * median)).clamp(0.0, 1.0);
            for j in 0..3 {
                t.look[j] = ((t.look[j] * k).min(1.0) * own + mid[j] * 0.82 * (1.0 - own)).min(1.0);
            }
        }
    }
}

/// Whether a tuft past REACH is one of the sixth drawn out there: grass only (the shader's own test, `far_keep`).
pub fn far_keeps(look_w: f32) -> bool {
    let kind = look_w.floor() as u32;
    matches!(kind, GRASS | WILD | SHORT | DRY) && (look_w.fract() * 3.7).fract() < 0.16
}

/// The cells round the camera and their tufts, kept so a cell is scattered once while it's near.
#[derive(Default)]
pub struct Cover {
    field: Option<Arc<Field>>,
    cache: HashMap<(i32, i32), Arc<Vec<Inst>>>,
    shown: Vec<(i32, i32)>,
    /// The tufts to draw, rebuilt when the cells round the camera change.
    pub tufts: Vec<Inst>,
    /// Bumped when `tufts` changes (the GPU copy follows).
    pub version: u64,
    /// The zone's paint and plants (the field's).
    pub atlas: Option<Arc<Atlas>>,
    /// The gusts' settings (client/timeless/leaves.rs `gust`), so the grass bends with the leaves' gusts.
    pub gust: [f32; 3],
    /// The morning's dew on it (client/timeless/daylight.rs `dew`, 0..1).
    pub dew: f32,
    /// Footprints behind the movers (place, bend radius, when) and where each mover last left one.
    prints: Vec<(Vec3, f32, f32)>,
    last: HashMap<u32, Vec3>,
}

impl Cover {
    /// A zone's field (None: no green ground, or the zone left).
    pub fn set_field(&mut self, field: Option<Arc<Field>>) {
        let same = match (&self.field, &field) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            let atlas = field.as_ref().and_then(|f| f.atlas.clone());
            *self = Cover { field, atlas, version: self.version + 1, ..Default::default() };
        }
    }

    /// The places the grass bends away from this frame, for the shader (x, y, z; w the radius in tenths plus the
    /// strength x 0.99): each mover (id, place, radius; the nearest first) where it stands, then the footprints it
    /// left behind it, the newest first, weaker as the grass springs back over SPRING seconds.
    pub fn pushers(&mut self, now: f32, movers: &[(u32, Vec3, f32)]) -> [[f32; 4]; PUSH] {
        for &(id, at, rad) in movers {
            if self.last.get(&id).is_none_or(|l| l.distance(at) > 0.3) {
                self.prints.push((at, rad, now));
                self.last.insert(id, at);
            }
        }
        self.last.retain(|id, _| movers.iter().any(|m| m.0 == *id));
        self.prints.retain(|p| now - p.2 < SPRING && now >= p.2);
        let enc = |at: Vec3, rad: f32, strength: f32| [at.x, at.y, at.z, (rad * 10.0).round().max(1.0) + strength.clamp(0.0, 1.0) * 0.99];
        let mut out = [[0.0; 4]; PUSH];
        let mut n = 0;
        for &(_, at, rad) in movers.iter().take(PUSH / 3) {
            out[n] = enc(at, rad, 1.0);
            n += 1;
        }
        for &(at, rad, t) in self.prints.iter().rev() {
            if n >= PUSH {
                break;
            }
            let back = 1.0 - (now - t) / SPRING;
            if back > 0.02 {
                out[n] = enc(at, rad, back * back);
                n += 1;
            }
        }
        out
    }

    /// The cells within REACH of `centre`; scatters new ones, forgets far ones, and rebuilds the tufts on a change.
    pub fn update(&mut self, centre: Vec3) {
        self.prepare(centre, false);
    }

    /// Scatter at most one missing cell per frame while approaching the gate.
    pub fn prepare(&mut self, centre: Vec3, preload: bool) {
        let Some(field) = self.field.clone() else { return };
        let r = ((FAR / CELL).ceil() as i32) + 1;
        let (cx, cz) = cell_of(centre.x, centre.z);
        let mut want = Vec::new();
        for dz in -r..=r {
            for dx in -r..=r {
                let key = (cx + dx, cz + dz);
                // The cell's nearest point within reach
                let nx = centre.x.clamp(key.0 as f32 * CELL, (key.0 + 1) as f32 * CELL);
                let nz = centre.z.clamp(key.1 as f32 * CELL, (key.1 + 1) as f32 * CELL);
                if (nx - centre.x).powi(2) + (nz - centre.z).powi(2) <= FAR * FAR && field.cells.contains_key(&key) {
                    want.push(key);
                }
            }
        }
        if want == self.shown {
            return;
        }
        self.cache.retain(|k, _| (k.0 - cx).abs() <= r + 2 && (k.1 - cz).abs() <= r + 2);
        if preload {
            if let Some(key) = want.iter().filter(|k| !self.cache.contains_key(*k))
                .min_by_key(|k| (k.0 - cx).pow(2) + (k.1 - cz).pow(2))
            {
                self.cache.insert(*key, Arc::new(field.scatter(*key)));
                return;
            }
            return;
        }
        // A cold arrival can need dozens of cells. Budget the misses nearest
        // first, preserving the original draw order and the warm cache. Keep
        // only completed cells in shown so unfinished work resumes next frame.
        let mut missing: Vec<_> = want.iter().copied().filter(|k| !self.cache.contains_key(k)).collect();
        missing.sort_by_key(|&(x, z)| (x - cx).pow(2) + (z - cz).pow(2));
        let started = std::time::Instant::now();
        for (i, key) in missing.into_iter().take(6).enumerate() {
            if i >= 2 && started.elapsed() >= std::time::Duration::from_millis(2) {
                break;
            }
            self.cache.insert(key, Arc::new(field.scatter(key)));
        }
        want.retain(|k| self.cache.contains_key(k));
        let mut tufts = Vec::new();
        // All of them within a cell's width past REACH (the camera can come that far before the cells change), past
        // that only the grass the shader keeps out there (`far_keeps`)
        let full = (REACH + CELL) * (REACH + CELL);
        for key in &want {
            let cell = &self.cache[key];
            tufts.extend(cell.iter().filter(|i| {
                (i.at[0] - centre.x).powi(2) + (i.at[2] - centre.z).powi(2) <= full || far_keeps(i.look[3])
            }));
        }
        // Too many: the nearest first
        if tufts.len() > MAX {
            tufts.sort_by(|a, b| {
                let d = |i: &Inst| (i.at[0] - centre.x).powi(2) + (i.at[2] - centre.z).powi(2);
                d(a).total_cmp(&d(b))
            });
            tufts.truncate(MAX);
        }
        self.tufts = tufts;
        self.shown = want;
        self.version += 1;
    }
}

/// What the cover's shader takes each frame.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub view_proj: Mat4,
    pub eye: Vec3,
    pub seconds: f32,
    /// The scenery's light on up-facing ground (ambient + sun), and the day's sun for the dappling.
    pub light: Vec3,
    pub sun: Vec3,
    pub sun_strength: f32,
    pub fog: [f32; 2],
    pub fog_on: bool,
    pub fog_color: Vec3,
    /// The trees' wind: heading (radians in x / z) and strength (zone.wgsl's `trees` z, w).
    pub wind: [f32; 2],
    pub player: Vec3,
    /// Where the grass bends away (Cover::pushers).
    pub push: [[f32; 4]; PUSH],
    /// The gusts' settings (Cover::gust).
    pub gust: [f32; 3],
    pub flowers: bool,
    pub dapple: bool,
    /// Grass and flowers in 3D near the camera (vs_blades); off: cards everywhere.
    pub solid: bool,
    /// The nearest trees' canopies (x, foot y, z, height; height 0 none).
    pub canopy: [[f32; 4]; CANOPIES],
    pub canopy_weight: [[f32; 4]; 4],
    /// The morning's dew (0..1): the blades darker and glinting at their tips where the sun catches them.
    pub dew: f32,
    /// The clouds' shadows (0 none) and the wind's waves (0 none), as the ground's (zone.wgsl `land`).
    pub clouds: f32,
    pub waves: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    /// The eye, w seconds.
    eye: [f32; 4],
    /// Light rgb, w 1 when the target is sRGB.
    light: [f32; 4],
    /// The sun's way (y down), w its strength.
    sun: [f32; 4],
    /// x fog start, y end, z on, w the cover's reach.
    fog: [f32; 4],
    fog_color: [f32; 4],
    /// x wind heading, y strength, z flowers on, w dappling on.
    wind: [f32; 4],
    /// The player, w the fade's width.
    player: [f32; 4],
    canopy: [[f32; 4]; CANOPIES],
    canopy_weight: [[f32; 4]; 4],
    /// The gusts (chance, strength, seed) and w the leaves' clock (render/drift.rs `params.x`).
    gust: [f32; 4],
    /// x the sprites, y the paint on, z / w the atlas's size.
    info: [f32; 4],
    /// The paint's mean green.
    paint: [f32; 4],
    push: [[f32; 4]; PUSH],
    sprites: [[f32; 4]; SPRITES],
    shadow_vp: [[f32; 4]; 4],
    shadow: [f32; 4],
    near: [f32; 4],
}

/// The shader with `sun_shadow` lit throughout (for GL, which can't load from the shadow's depth map).
pub fn without_shadows() -> String {
    let start = WGSL.find("fn sun_shadow(").expect("sun_shadow");
    let end = start + WGSL[start..].find("\n}\n").expect("its end") + 3;
    format!("{}fn sun_shadow(world: vec3<f32>) -> f32 {{\n  return 1.0;\n}}\n{}", &WGSL[..start], &WGSL[end..])
}

/// The real shadows (render/sunshadow.rs) for the grass to take: the map, its feet heights, the light's matrix and
/// the strength (Renderer::sun_shadow_for).
pub type ShadowIn<'a> = (&'a wgpu::TextureView, &'a wgpu::TextureView, Mat4, f32);

pub const WGSL: &str = r#"
struct U {
  view_proj: mat4x4<f32>,
  eye: vec4<f32>,
  light: vec4<f32>,
  sun: vec4<f32>,
  fog: vec4<f32>,
  fog_color: vec4<f32>,
  wind: vec4<f32>,
  player: vec4<f32>,
  canopy: array<vec4<f32>, 16>,
  canopy_weight: array<vec4<f32>, 4>,
  gust: vec4<f32>,
  info: vec4<f32>,
  paint: vec4<f32>,
  push: array<vec4<f32>, 24>,
  sprites: array<vec4<f32>, 24>,
  shadow_vp: mat4x4<f32>,
  // x the real shadows' strength (0 none), z / w the drops below a caster's feet where they start and end fading
  shadow: vec4<f32>,
  // x how near the camera the grass and flowers are 3D (0: cards everywhere), y the crossfade's width
  near: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
@group(0) @binding(3) var smap: texture_depth_2d;
@group(0) @binding(4) var sfeet: texture_2d<f32>;

struct Out {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) colour: vec3<f32>,
  @location(2) @interpolate(flat) look: vec2<f32>,
  @location(3) world: vec3<f32>,
  @location(4) fade: f32,
  @location(5) sheen: f32,
  // The 3D blades' surface (cards: 0)
  @location(6) normal: vec3<f32>,
};

fn hash1(x: f32) -> f32 {
  return fract(sin(x * 91.3458) * 47453.5453);
}

fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = p - i;
  let w = f * f * (3.0 - 2.0 * f);
  let h = fract(sin(vec4<f32>(dot(i, vec2<f32>(127.1, 311.7)), dot(i + vec2<f32>(1.0, 0.0), vec2<f32>(127.1, 311.7)),
    dot(i + vec2<f32>(0.0, 1.0), vec2<f32>(127.1, 311.7)), dot(i + vec2<f32>(1.0, 1.0), vec2<f32>(127.1, 311.7)))) * 43758.5453);
  return mix(mix(h.x, h.y, w.x), mix(h.z, h.w, w.x), w.y);
}

// The leaves' gusts (render/drift.rs gust_at): how hard one blows at the leaves' clock `t`, 0 between them.
fn ghash(x: f32) -> f32 {
  return fract(sin(x * 78.233 + u.gust.z) * 43758.5453);
}

fn gust_at(t: f32) -> f32 {
  let w = 40.0;
  var g = 0.0;
  let j0 = floor(t / w);
  for (var d = 0; d < 2; d++) {
    let j = j0 - f32(d);
    if (ghash(j * 1.7) < u.gust.x) {
      let start = j * w + ghash(j * 2.9 + 3.0) * w * 0.5;
      let dur = 8.0 + ghash(j * 4.3 + 7.0) * 12.0;
      let x = (t - start) / dur;
      if (x > 0.0 && x < 1.0) {
        g = max(g, sin(x * 3.14159) * (0.6 + 0.4 * ghash(j * 5.1 + 1.0)) * u.gust.y);
      }
    }
  }
  return g;
}

// How the wind, a gust and whoever walks through bend the tuft standing at `foot`: the tips' lean, how far it's
// pressed flat, and how much its tips catch the light.
struct Bend {
  lean: vec3<f32>,
  flat: f32,
  sheen: f32,
};

fn bend_at(foot: vec3<f32>, seed: f32) -> Bend {
  var b: Bend;
  // The tips flutter in the wind
  let wdir = vec3<f32>(cos(u.wind.x), 0.0, sin(u.wind.x));
  // Neighbouring grass follows the same ripple with a little independent flutter.
  let phase = dot(foot.xz, wdir.xz) * 1.65 - u.eye.w * 2.15;
  let flutter = 0.36 + 0.41 * sin(phase) + 0.14 * sin(phase * 2.7 + seed * 6.2832);
  var lean = wdir * (0.05 + 0.08 * u.wind.y) * flutter;
  // Wind across the field: the breeze's slow swells, and a gust (the leaves' own) sweeping through downwind.
  // Gentle (owner, 2026-12-14: a strong wave that bent and brightened the grass made it seem to vanish and come
  // back): a gust leans the tips a little and lightens them a touch, no more
  let tw = u.gust.w;
  let ph = dot(foot.xz, wdir.xz);
  let wave = 0.5 + 0.5 * sin(ph * 0.55 - tw * 2.4);
  let swell = 0.5 + 0.5 * sin(ph * 0.21 - tw * 1.05 + vnoise(foot.xz * 0.06) * 5.0);
  let g = gust_at(tw - ph / 6.0);
  lean = lean + wdir * (g * (0.05 + 0.09 * wave) + u.wind.y * 0.03 * swell);
  b.sheen = g * wave * 0.06 + u.wind.y * 0.015 * swell;
  // Bent aside by whoever walks through, and springing back behind them
  var flat = 0.0;
  for (var k = 0u; k < 24u; k++) {
    let q = u.push[k];
    if (q.w <= 0.0) {
      break;
    }
    let rad = floor(q.w) / 10.0;
    let strength = fract(q.w) / 0.99;
    let away = foot.xz - q.xz;
    let near = length(away);
    if (near < rad && abs(foot.y - q.y) < 2.5) {
      let push = (1.0 - near / rad) * strength;
      lean = lean + vec3<f32>(away.x, 0.0, away.y) / max(near, 0.05) * push * 0.55;
      flat = max(flat, push);
    }
  }
  b.lean = lean;
  b.flat = flat;
  return b;
}

// Grass, flowers and weeds, which are 3D near the camera (vs_blades) and cards beyond
fn solid_kind(kind: u32) -> bool {
  return kind == 0u || kind == 1u || (kind >= 3u && kind <= 7u);
}

// The meadow's flowers, by a flower's seed: 0 a daisy (a dozen thin white petals round a yellow disc), 1 a buttercup
// (five broad cupped yellow petals), 2 a campion (five notched pink petals), 3 a lilac one (as the campion)
fn flower_type(seed: f32) -> u32 {
  return u32(hash1(seed * 5.3) * 4.0) % 4u;
}

fn petal_count(ft: u32) -> u32 {
  return select(5u, 12u, ft == 0u);
}

fn petal_colour(ft: u32) -> vec3<f32> {
  var c = array<vec3<f32>, 4>(vec3<f32>(0.7, 0.7, 0.64), vec3<f32>(0.8, 0.66, 0.2), vec3<f32>(0.74, 0.52, 0.6), vec3<f32>(0.6, 0.56, 0.75));
  return c[ft];
}

fn disc_colour(ft: u32) -> vec3<f32> {
  var c = array<vec3<f32>, 4>(vec3<f32>(0.86, 0.66, 0.16), vec3<f32>(0.62, 0.6, 0.22), vec3<f32>(0.72, 0.62, 0.55), vec3<f32>(0.75, 0.72, 0.6));
  return c[ft];
}

// Whether (across -1..1, along 0..1) lies inside a petal of flower type `ft`: rounded at its end, narrow at its
// base; a daisy's long and slim, a campion's notched at its tip
fn in_petal(ft: u32, across: f32, along: f32) -> bool {
  let tip = sqrt(max(0.0, 1.0 - pow(max(along - 0.5, 0.0) / 0.5, 2.0)));
  let base = mix(0.35, 1.0, smoothstep(0.0, 0.35, along));
  var inside = abs(across) < tip * base;
  if ((ft == 2u || ft == 3u) && along > 0.82 && abs(across) < (along - 0.82) * 1.6) {
    inside = false;
  }
  return inside;
}

// The real shadows (render/sunshadow.rs: the characters' from the sun) at `world`, as the scenery takes them, so a
// character standing in the grass still casts its shadow on it: 1 lit, down to 1 - strength in shadow. One bilinear
// tap of four texels, each faded by how far below its caster's feet the grass is (y down).
fn sun_shadow(world: vec3<f32>) -> f32 {
  if (u.shadow.x <= 0.0) {
    return 1.0;
  }
  let lp = u.shadow_vp * vec4<f32>(world - u.sun.xyz * 0.03, 1.0);
  if (lp.z <= 0.0 || lp.z >= 1.0 || abs(lp.x) >= 1.0 || abs(lp.y) >= 1.0) {
    return 1.0;
  }
  let dim = vec2<f32>(textureDimensions(smap));
  let f = vec2<f32>(lp.x * 0.5 + 0.5, 0.5 - lp.y * 0.5) * dim - 0.5;
  let b = floor(f);
  let w = f - b;
  var c = vec4<f32>(0.0);
  for (var k = 0; k < 4; k++) {
    let o = vec2<f32>(f32(k & 1), f32(k >> 1u));
    let t = vec2<i32>(clamp(b + o, vec2<f32>(0.0), dim - 1.0));
    let caster = textureLoad(smap, t, 0);
    let drop = world.y - textureLoad(sfeet, t, 0).x;
    c[k] = select(0.0, 1.0 - smoothstep(u.shadow.z, u.shadow.w, drop), lp.z > caster);
  }
  let shade = mix(mix(c.x, c.y, w.x), mix(c.z, c.w, w.x), w.y);
  let edge = 1.0 - smoothstep(0.8, 1.0, max(abs(lp.x), abs(lp.y)));
  return 1.0 - u.shadow.x * shade * edge;
}

// A painted plant's rectangle in the atlas
fn sprite(seed: f32) -> vec4<f32> {
  let n = max(u32(u.info.x), 1u);
  return u.sprites[min(u32(seed * f32(n)), n - 1u)];
}

// Sun through the trees above `p` (the same as zone.wgsl's `dapple`): 1 in the open; under a canopy mostly shade,
// with flecks of sun where the leaves part, swaying with the wind.
fn dapple(p: vec3<f32>) -> f32 {
  let sun = u.sun.xyz;
  if (u.wind.w < 0.5 || sun.y < 0.1 || u.sun.w <= 0.0) {
    return 1.0;
  }
  var shade = 1.0;
  for (var i = 0u; i < 16u; i++) {
    let c = u.canopy[i];
    if (c.w <= 0.0) {
      continue;
    }
    let top = c.y - c.w * 0.65;
    let up = p.y - top;
    if (up <= 0.0) {
      continue;
    }
    let q = p.xz - sun.xz * (up / sun.y);
    let r = length(q - c.xz) / (1.5 + 0.2 * c.w);
    if (r >= 1.0) {
      continue;
    }
    let sway = vec2<f32>(sin(u.eye.w * 0.6 + c.x), cos(u.eye.w * 0.5 + c.z)) * 0.15 * u.wind.y;
    let n = vnoise((q + sway) * 1.3) * 0.6 + vnoise(q * 3.1 + sway * 2.0) * 0.4;
    let holes = smoothstep(0.56, 0.68, n);
    let inside = 1.0 - smoothstep(0.75, 1.0, r);
    shade = min(shade, mix(1.0, mix(0.3, 1.0, holes), inside * 0.9 * u.canopy_weight[i / 4u][i % 4u]));
  }
  return mix(1.0, shade, smoothstep(0.10, 0.18, sun.y));
}

// Ronfaure fungi. A chestnut, honey or russet cap with a paler growing edge.
// The distant card and the near mesh use the same seed, radius and palette.
fn cap_radius(seed: f32) -> f32 {
  return 0.48 + 0.18 * hash1(seed * 13.7);
}

fn cap_paint(seed: f32, q: vec2<f32>, detail: bool) -> vec3<f32> {
  let r = length(q);
  let tone = hash1(seed * 8.9);
  var base = mix(vec3<f32>(0.42, 0.22, 0.12), vec3<f32>(0.71, 0.49, 0.24), tone);
  if (seed > 0.74) { base = vec3<f32>(0.62, 0.235, 0.135); }
  let mottling = vnoise(q * 5.5 + seed * 43.0);
  var c = base * (0.86 + 0.28 * mottling + 0.11 * r);
  if (detail) {
    let grain = vnoise(q * 24.0 + seed * 17.0);
    let flecks = smoothstep(0.66, 0.84, vnoise(q * 9.5 + seed * 81.0) + 0.16 * (grain - 0.5));
    c *= 0.93 + 0.14 * grain;
    c = mix(c, vec3<f32>(0.86, 0.76, 0.53), flecks * select(0.26, 0.78, seed > 0.74));
  }
  return mix(c, vec3<f32>(0.80, 0.66, 0.43), 0.78 * smoothstep(0.86, 1.01, r + 0.06 * (mottling - 0.5)));
}

// Twelve sectors for the cap (fan, shoulder, gills) and nine for the
// two stem bands. 144 + 108 vertices, within the existing per-tuft draw.
fn fungus(vi: u32, at: vec4<f32>, seed: f32, ground: vec3<f32>, dist: f32) -> Out {
  var o: Out;
  let quad_x = array<u32,6>(0u,1u,1u,0u,1u,0u);
  let quad_y = array<u32,6>(0u,0u,1u,0u,1u,1u);
  let lean = vec2<f32>(cos(seed * 31.0), sin(seed * 31.0)) * 0.105;
  var theta = 0.0;
  var radius = 0.0;
  var h = 0.0;
  var shift = lean;
  var part = 8u;
  var ny = 0.0;
  var radial = 1.0;
  var v = 0.0;
  if (vi < 144u) {
    let edge = vi / 12u;
    let k = vi % 12u;
    var sector = edge;
    var ring = 0u;
    if (k < 3u) {
      sector += select(0u, 1u, k == 2u);
      ring = select(1u, 0u, k == 0u);
    } else if (k < 9u) {
      sector += quad_x[k - 3u];
      ring = 1u + quad_y[k - 3u];
    } else {
      part = 9u;
      sector += select(0u, 1u, k == 10u);
      ring = select(2u, 0u, k == 9u);
    }
    theta = f32(sector % 12u) * 0.52359878 + seed * 6.283185;
    let wave = sin(3.0 * theta + 9.0 * seed);
    let roundness = hash1(seed * 7.1);
    let brim = 0.55 + 0.09 * roundness;
    v = array<f32,3>(0.0, 0.64, 1.0)[ring];
    h = array<f32,3>(1.0, 0.89 + 0.045 * roundness, brim)[ring];
    h += v * (0.04 * wave + 0.055 * cos(theta + seed));
    radius = cap_radius(seed) * v * (1.0 + 0.048 * wave);
    ny = array<f32,3>(-1.0,-0.79,-0.20)[ring];
    radial = v;
    if (part == 9u) {
      if (ring == 0u) { h = 0.68; }
      ny = 1.0;
      radial *= 0.16;
    }
  } else {
    part = 10u;
    let j = vi - 144u;
    let band = j / 54u + quad_y[j % 6u];
    theta = f32((j / 6u + quad_x[j % 6u]) % 9u) * 0.6981317;
    h = array<f32,3>(-0.075, 0.30, 0.70)[band];
    radius = array<f32,3>(0.195, 0.122, 0.096)[band];
    shift *= array<f32,3>(0.0,0.25,1.0)[band];
    v = h;
    ny = -0.12;
  }
  let dir = vec2<f32>(cos(theta),sin(theta));
  let xz = shift + radius * dir;
  let world = at.xyz + vec3<f32>(xz.x, -h, xz.y) * at.w;
  o.clip = u.view_proj * vec4<f32>(world, 1.0);
  o.world = world;
  o.normal = normalize(vec3<f32>(dir.x * radial, ny, dir.y * radial));
  o.look = vec2<f32>(3.0 + 16.0 * f32(part), seed);
  o.colour = ground;
  o.uv = select(dir * v, vec2<f32>(dir.x + 0.56 * dir.y, h), part == 10u);
  o.fade = smoothstep(u.near.x - u.near.y, u.near.x, dist);
  return o;
}

@vertex fn vs(@builtin(vertex_index) vi: u32, @location(0) at: vec4<f32>, @location(1) look: vec4<f32>) -> Out {
  var corners = array<vec2<f32>, 6>(vec2(-1.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(-1.0, 0.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
  var o: Out;
  let kind = u32(floor(look.w));
  let seed = fract(look.w);
  let foot = at.xyz;
  let dist = distance(foot, u.eye.xyz);
  let reach = u.fog.w;
  o.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
  if (dist > reach || (kind == 1u && u.wind.z < 0.5)) {
    return o;
  }
  // Grows in at the edge of its reach; past 14 yalms every other tuft goes and the rest grow to cover for them,
  // so the distance doesn't shimmer with blades too fine to see
  var fade = smoothstep(reach - u.player.w, reach, dist);
  // Only the outer fade shrinks a card. Keep its silhouette through the mesh transition.
  let edge = fade;
  // Near the camera grass and flowers are 3D (vs_blades): the cards hand over to them across the crossfade
  if (solid_kind(kind) && u.near.x > 0.0) {
    let solid = 1.0 - smoothstep(u.near.x - u.near.y, u.near.x, dist);
    if (solid >= 0.999) {
      return o;
    }
    fade = max(fade, solid);
  }
  var size = at.w * (1.0 - 0.5 * edge);
  let thin = smoothstep(12.0, 16.0, dist);
  if (kind == 0u && seed < 0.5 * thin) {
    return o;
  }
  size = size * (1.0 + 0.3 * thin);
  // Past the full reach (u.near.w) only a sixth of the grass goes on, half again the size, so the hillsides read
  // as grass out to the far reach (render/cover.rs `far_keeps`); no flowers, mushrooms or weeds out there
  let farther = smoothstep(u.near.w - 3.0, u.near.w + 3.0, dist);
  let grassy = kind == 0u || (kind >= 4u && kind <= 6u);
  if (farther > 0.0 && (!grassy || fract(seed * 3.7) >= 1.0 - 0.84 * farther)) {
    return o;
  }
  size = size * (1.0 + 0.5 * farther);
  let c = corners[vi];
  // Faces the camera, upright (y down)
  var toward = u.eye.xz - foot.xz;
  if (dot(toward, toward) < 1e-4) {
    toward = vec2<f32>(0.0, 1.0);
  }
  let t = normalize(toward);
  let right = vec3<f32>(t.y, 0.0, -t.x);
  let up = vec3<f32>(0.0, -1.0, 0.0);
  var width = 1.32;
  if (kind == 3u) {
    width = 0.8;
  } else if (kind == 4u) {
    width = 0.7;
  } else if (kind == 5u) {
    width = 1.65;
  } else if (kind == 7u) {
    width = 1.4;
  }
  var p = foot + right * c.x * size * width + up * c.y * size;
  // The tips sway in the wind and the gusts, and bend away from whoever walks through
  let bend = c.y * c.y;
  let bent = bend_at(foot, seed);
  let lean = bent.lean;
  o.sheen = bent.sheen;
  p.y = p.y + bent.flat * 0.35 * c.y * size;
  if (kind != 3u) {
    // Bent, not stretched: the tip comes down as it leans over, so the blade keeps its length
    let off = lean * bend * size * 2.0;
    p = p + off;
    let tall = max(c.y * size, 0.001);
    p.y = p.y + min(dot(off, off) / (2.0 * tall), tall * 0.6);
  }
  o.clip = u.view_proj * vec4<f32>(p, 1.0);
  o.uv = c;
  o.colour = look.xyz;
  o.look = vec2<f32>(f32(kind), seed);
  o.world = foot;
  o.fade = fade;
  return o;
}

// Timeless XI (Ronfaure looks): the clouds' shadows and the wind's silvery waves, as zone.wgsl's `cloud_shade` and
// `wind_waves` work them out for the ground (u.info.w the clouds' cover, u.info.z the waves, u.wind.x the heading,
// u.wind.y the wind's strength, u.eye.w seconds), so the tufts darken and shine with the meadow under them.
// A continuous high cloud track, independent of ground gusts. Four orbits
// per hour make the shader clock wrap without a jump. Speed stays near 1.2 yalms/s.
fn cloud_cover(p: vec3<f32>) -> f32 {
    let cov = u.info.w;
    let sun = u.sun.xyz;
    if (cov <= 0.001 || sun.y <= 0.05) { return 0.0; }
    let phase = u.eye.w * (6.2831853 / 900.0);
    let drift = 170.0 * vec2<f32>(sin(phase), cos(phase));
    let s = (p.xz - drift - 38.0 * sun.xz) / 86.0;
    let n = vnoise(s) * 0.69 + vnoise(s * 2.13 + vec2<f32>(17.0, 5.0)) * 0.24
        + vnoise(s * 4.27 + vec2<f32>(3.0, 9.0)) * 0.07;
    let edge = 0.76 - 0.50 * cov;
    let shade = smoothstep(edge - 0.16, edge + 0.16, n);
    return 0.38 * shade * smoothstep(0.0, 0.25, cov) * smoothstep(0.05, 0.28, sun.y);
}

fn wind_waves(p: vec3<f32>) -> f32 {
  let w = u.info.z;
  if (w <= 0.0) {
    return 0.0;
  }
  let dir = vec2<f32>(cos(u.wind.x), sin(u.wind.x));
  let along = dot(p.xz, dir);
  let across = dot(p.xz, vec2<f32>(-dir.y, dir.x));
  let t = u.eye.w;
  let phase = along * 0.11 - t * 1.6 + vnoise(vec2<f32>(across * 0.03, along * 0.01)) * 3.0;
  let band = pow(0.5 + 0.5 * sin(phase), 6.0);
  let gate = smoothstep(0.35, 0.75, vnoise(vec2<f32>(along * 0.012 - t * 0.15, across * 0.02)));
  return band * gate * w;
}

// The sky over a tuft: the cloud's shadow on its sunlit part, and the wind's sheen along its upper half (`up` 0 root
// .. 1 tip).
fn sky_on(rgb: vec3<f32>, p: vec3<f32>, up: f32) -> vec3<f32> {
  // Approximate the ground's mix of skylight and direct sun.
  var c = rgb * (1.0 - cloud_cover(p) * (0.2 + 0.25 * clamp(u.sun.w, 0.0, 1.0)));
  let wave = wind_waves(p) * smoothstep(0.15, 0.9, up);
  let silver = vec3<f32>(dot(c, vec3<f32>(0.3, 0.55, 0.15))) * vec3<f32>(1.12, 1.2, 1.08) + vec3<f32>(0.05);
  return mix(c, silver, wave * 0.45);
}

// Morning dew (u.near.z, client/timeless/daylight.rs `dew`): wet blades a shade darker and a touch cooler, and,
// toward their tips, tiny beads catching the sun, each winking slowly as the view moves (`key` places a bead: the
// same blade keeps its beads).
fn dew_on(rgb: vec3<f32>, key: vec3<f32>, tip: f32, world: vec3<f32>) -> vec3<f32> {
  let dew = u.near.z;
  if (dew <= 0.001) {
    return rgb;
  }
  var c = rgb * mix(vec3<f32>(1.0), vec3<f32>(0.9, 0.95, 0.97), dew);
  let bead = hash1(dot(floor(key), vec3<f32>(12.9898, 78.233, 37.719)));
  if (tip > 0.45 && bead > 1.0 - 0.07 * dew) {
    let v = normalize(world - u.eye.xyz);
    // Brightest looking toward the sun, still a glint from other sides; a slow twinkle as the eye moves
    let toward = pow(max(dot(v, u.sun.xyz), 0.0), 2.0) * 0.7 + 0.3;
    let wink = 0.5 + 0.5 * sin(bead * 97.0 + dot(u.eye.xyz, vec3<f32>(1.7, 0.0, 1.3)) * 0.9);
    c = c + vec3<f32>(0.95, 0.97, 1.0) * dew * clamp(u.sun.w, 0.0, 1.0) * toward * wink * 0.9;
  }
  return c;
}

// A 4 x 4 ordered dither for the fade
fn bayer4(p: vec2<f32>) -> f32 {
  let x = u32(p.x) & 3u;
  let y = u32(p.y) & 3u;
  let m = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
  return (m[y * 4u + x] + 0.5) / 16.0;
}

// Bring the sampled ground colours on the blades into
// the meadow's range before lighting, with a soft shoulder on bright patches.
fn grass_colour(c: vec3<f32>, kind: u32) -> vec3<f32> {
  if (kind == 0u || (kind >= 4u && kind <= 6u)) {
    let leaf = c * vec3<f32>(1.57, 1.73, 1.49);
    return 0.62 * leaf / (1.0 + 0.48 * leaf * leaf);
  }
  return c;
}

@fragment fn fs(i: Out) -> @location(0) vec4<f32> {
  let kind = u32(i.look.x);
  let seed = i.look.y;
  let x = i.uv.x;
  let y = i.uv.y;
  let ground = grass_colour(i.colour, kind);
  var hit = false;
  var rgb = ground;
  if (kind == 0u || (kind >= 4u && kind <= 6u)) {
    // Grass: fine blades from a small root, fanning out, each tapering to a point and curving its own way, some
    // bent over; each folded down its middle (one half a shade darker), darker at the root where the light doesn't
    // reach, lighter toward the tip, each blade and each tuft a slightly different green. Wild grass is a few tall
    // stalks going to seed over a little leaf; turf is short and close; a dry tuft is straw-coloured.
    var blades = 10u + u32(seed * 6.0);
    var thick = 0.029;
    if (kind == 4u) {
      blades = 6u + u32(seed * 3.0);
      thick = 0.018;
    } else if (kind == 5u) {
      blades = 13u + u32(seed * 5.0);
      thick = 0.035;
    }
    let warm = hash1(seed * 3.7);
    var tint = mix(vec3<f32>(0.93, 1.0, 1.06), vec3<f32>(1.08, 1.03, 0.86), warm);
    var tipc = mix(ground * 1.26, vec3<f32>(0.43, 0.51, 0.31) * (0.54 + ground.g), 0.18);
    if (kind == 6u) {
      tint = vec3<f32>(1.0);
      tipc = vec3<f32>(0.66, 0.6, 0.38) * (0.55 + ground.g);
    }
    for (var b = 0u; b < 18u; b++) {
      if (b >= blades) {
        break;
      }
      let fb = f32(b);
      let hb = hash1(seed * 31.0 + fb * 7.7);
      let base = (hb - 0.5) * select(0.92, 0.45, kind == 4u);
      let curl = hash1(seed * 17.0 + fb * 3.1) - 0.5;
      // A few bend right over
      let flop = select(1.0, 1.46, hash1(seed * 23.0 + fb * 5.3) > 0.82);
      let tilt = curl * 0.74 * flop + base * 0.48;
      var tall = 0.4 + 0.6 * hash1(seed * 5.0 + fb * 11.3);
      // Wild grass: the first few are tall seed stalks
      let stalk = kind == 4u && b < 3u;
      if (kind == 4u && !stalk) {
        tall = tall * 0.4;
      }
      if (y > tall) {
        continue;
      }
      let s = y / tall;
      let centre = base + tilt * s * s * 0.5;
      var w = thick * pow(1.0 - s, 0.8) + 0.003;
      if (stalk) {
        w = 0.009;
        // Its seed head: a slim spike of seeds along the top third
        if (s > 0.68) {
          let head = 0.038 * sin((s - 0.68) / 0.32 * 3.14159) * (0.7 + 0.3 * abs(sin(s * 60.0)));
          if (abs(x - centre) < head + 0.006) {
            hit = true;
            rgb = vec3<f32>(0.7, 0.64, 0.44) * (0.5 + ground.g) * (0.85 + 0.25 * hb);
            break;
          }
          continue;
        }
      }
      let d = x - centre;
      if (abs(d) < w) {
        hit = true;
        let fold = select(1.04, 0.9, d * sign(tilt + 0.001) > 0.0);
        // A little shade at the root only: at its foot the blade is the ground's own colour
        let root = mix(0.9, 1.0, smoothstep(0.0, 0.35, s));
        // Brushed with the zone's grass texture, as the painters coloured the ground
        var brush = vec3<f32>(1.0);
        if (u.info.y > 0.5) {
          let pu = clamp(fract(hb * 7.3 + x * 0.35 + seed * 3.1) * 0.5, 0.004, 0.496);
          let pv = fract(s * 0.45 + hb * 0.61 + seed);
          let paint = textureSampleLevel(atlas, samp, vec2<f32>(pu, pv), 0.0);
          // Its green texels only (rock and dirt are clear), mostly their lightness, a touch of their hue
          if (paint.a > 0.5) {
            let ratio = paint.rgb / max(u.paint.rgb, vec3<f32>(0.02));
            let lum = dot(ratio, vec3<f32>(0.3, 0.55, 0.15));
            brush = clamp(mix(vec3<f32>(lum), ratio, 0.35), vec3<f32>(0.975), vec3<f32>(1.035));
          }
        }
        var c = mix(ground, tipc, s) * tint;
        if (stalk) {
          c = mix(ground * 0.9, vec3<f32>(0.62, 0.6, 0.4) * (0.6 + ground.g), s);
        }
        rgb = c * fold * root * brush * (0.9 + 0.2 * hb);
        break;
      }
    }
  } else if (kind == 1u) {
    // A wildflower far off: a thin stem and a small bloom of its type (as the 3D one near), a warm eye
    let ft = flower_type(seed);
    let stem = abs(x - sin(y * 3.0 + seed * 6.0) * 0.05) < 0.03 && y < 0.74;
    // A few leaves at its foot, so it grows out of the grass instead of standing on the lawn like a pin
    let leafy = y < 0.3 && abs(x - (hash1(seed * 13.0 + floor((x + 1.0) * 3.0)) - 0.5) * 0.6) < 0.1 * (1.0 - y / 0.3) + 0.02;
    let bloom = vec2<f32>(x - sin(0.74 * 3.0 + seed * 6.0) * 0.05, (y - 0.8) * 1.3);
    let r = length(bloom);
    let a = atan2(bloom.y, bloom.x) + seed * 6.28;
    let n = f32(petal_count(ft));
    let size = select(0.12, 0.14, ft == 0u);
    let petal = size * (0.62 + 0.38 * abs(cos(n * 0.5 * a)));
    let disc = select(0.04, 0.065, ft == 0u);
    if (r < petal) {
      hit = true;
      // Soft, as FFXI paints them: a little of the meadow's green in every bloom, darker toward the middle
      let petals = mix(petal_colour(ft), ground * 1.6, 0.15);
      rgb = select(petals * (0.78 + 0.22 * (r / petal)), disc_colour(ft), r < disc);
    } else if (stem) {
      hit = true;
      rgb = ground * 0.9;
    } else if (leafy) {
      hit = true;
      rgb = ground * (0.95 + 0.4 * y);
    }
  } else if (kind == 7u) {
    // A weed far off: a few broad leaves fanning low from its root, each with a pale midrib
    for (var l = 0u; l < 5u; l++) {
      let a = (f32(l) / 4.0 - 0.5) * 2.6 + (hash1(seed * 9.0 + f32(l)) - 0.5) * 0.4;
      let dir = vec2<f32>(sin(a), cos(a) * 0.55);
      let q = vec2<f32>(x, y);
      let along = dot(q, dir) / dot(dir, dir);
      let across = (q.x * dir.y - q.y * dir.x) / length(dir);
      if (along > 0.08 && along < 1.0 && abs(across) < 0.28 * sin(along * 3.14159)) {
        hit = true;
        rgb = mix(ground, vec3<f32>(0.24, 0.36, 0.14), 0.35) * (0.85 + 0.2 * along);
        if (abs(across) < 0.02) {
          rgb = rgb * 1.18;
        }
        break;
      }
    }
  } else {
    let brim = 0.55 + 0.09 * hash1(seed * 7.1);
    let cap = vec2<f32>(x * 0.8 / cap_radius(seed), (y - brim) / (1.0 - brim));
    if (y >= brim && length(cap) < 1.0) {
      hit = true;
      rgb = cap_paint(seed, vec2<f32>(cap.x, 1.0 - cap.y), false) * (0.76 + 0.24 * cap.y);
    } else if (abs(x) < 0.23 - 0.18 * y && y < brim) {
      hit = true;
      rgb = vec3<f32>(0.77, 0.66, 0.49) * (0.6 + 0.23 * sin(5.4 * y));
    }
  }
  if (!hit || i.fade > bayer4(i.clip.xy)) {
    discard;
  }
  // Farther off the tufts' thin dark roots and shaded halves read as dark specks on the lawn (owner's shots,
  // 2026-12-16): toward the distance a tuft lightens toward the ground's own colour, so the far grass is a soft
  // texture of the meadow, not clutter
  let away = smoothstep(8.0, 32.0, distance(i.world, u.eye.xyz));
  rgb = mix(rgb, max(rgb, ground * 1.04), away * 0.75);
  // Lit as the ground is, dappled under the trees, bent grass catching the light, then fogged as the scenery is
  rgb = rgb * u.light.rgb * mix(1.0, dapple(i.world), 0.52) * sun_shadow(i.world);
  rgb = sky_on(rgb, i.world, i.uv.y);
  if (kind == 0u || (kind >= 4u && kind <= 6u)) {
    // The tips only catch it; the roots stay the ground's colour
    rgb = rgb * (1.0 + i.sheen * smoothstep(0.3, 1.0, i.uv.y));
    rgb = dew_on(rgb, vec3<f32>(i.uv.x * 60.0, i.uv.y * 24.0, seed * 997.0), i.uv.y, i.world);
  }
  if (u.fog.z > 0.5) {
    let d = distance(i.world, u.eye.xyz);
    let f = clamp((d - u.fog.x) / max(u.fog.y - u.fog.x, 0.001), 0.0, 1.0);
    rgb = mix(rgb, u.fog_color.rgb, f);
  }
  rgb = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
  if (u.light.w > 0.5) {
    rgb = pow(rgb, vec3<f32>(2.2));
  }
  return vec4<f32>(rgb, 1.0);
}

// ---- Near the camera: grass and flowers in 3D ----
// Each tuft within u.near.x of the camera is drawn as real blades (curved strips of three quads and a pointed tip,
// 21 vertices each, up to 12 to a tuft) standing in fixed directions round its root, instead of a card turned to the
// camera; a flower as a stem, two leaves, curved petals around a raised centre. They bend with the same wind, gusts and
// treading as the cards (bend_at) and keep their length as they lean.

const BLADE_VERTS: u32 = 21u;

// The point `t` (0 root .. 1 tip) up a blade rooted at `root`, `height` tall, curving `lean` radians over toward
// `out` (a unit xz direction), swung by the wind's `bent` and kept its length as it leans.
fn blade_at(root: vec3<f32>, out: vec2<f32>, height: f32, lean: f32, bent: Bend, t: f32) -> vec3<f32> {
  let horiz = height * sin(lean) * pow(t, 1.7);
  let vert = height * t * (1.0 - 0.45 * (1.0 - cos(lean)) * t);
  var p = root + vec3<f32>(out.x * horiz, -vert, out.y * horiz);
  let off = bent.lean * t * t * height * 2.0;
  p = p + off;
  p.y = p.y + min(dot(off, off) / (2.0 * max(vert, 0.001)), vert * 0.6) + bent.flat * 0.35 * t * height;
  return p;
}

struct Blade {
  root: vec3<f32>,
  out: vec2<f32>,
  height: f32,
  lean: f32,
  width: f32,
  // Across the blade: turned a little from square to its lean, so a tuft's blades don't all face one way
  twist: f32,
  // What it is (fs_blades): 0 a grass blade, 1 a wild grass stalk going to seed, 3 a stem, 4 a leaf
  part: u32,
};

fn grass_blade(foot: vec3<f32>, size: f32, kind: u32, seed: f32, b: u32) -> Blade {
  var o: Blade;
  let fb = f32(b);
  let h1 = hash1(seed * 31.0 + fb * 7.7);
  let h2 = hash1(seed * 17.0 + fb * 3.1);
  let h3 = hash1(seed * 5.0 + fb * 11.3);
  let h4 = hash1(seed * 23.0 + fb * 5.3);
  // Golden-angle spacing keeps even the smaller tufts balanced. Stagger the
  // roots and bow the outer blades more than the young upright centre.
  let a = fb * 2.39996 + h2 * 0.64 + seed * 6.2832;
  o.out = vec2<f32>(cos(a), sin(a));
  let radius = sqrt(h3);
  let spread = min(0.19, size * select(0.68, 1.05, kind == 5u)) * radius;
  o.root = foot + vec3<f32>(o.out.x * spread, 0.0, o.out.y * spread);
  o.height = size * (0.78 + 0.44 * h1 - 0.31 * h3);
  o.lean = 0.10 + 0.72 * h3 + 0.32 * h4;
  o.width = size * (0.068 + 0.036 * h2);
  o.twist = (h3 - 0.5) * 1.1;
  o.part = 0u;
  if (kind == 5u) {
    // Turf: short, close and broad
    o.height = size * (0.68 + 0.47 * h1 - 0.19 * h3);
    o.width = size * (0.084 + 0.038 * h2);
    o.lean = 0.17 + 0.46 * h3 + 0.26 * h4;
  } else if (kind == 4u) {
    if (b < 3u) {
      // Wild grass's seed stalks: tall, thin, nearly upright, going to seed at the top
      o.height = size * (0.85 + 0.15 * h1);
      o.width = size * 0.022;
      o.lean = 0.05 + 0.2 * h4;
      o.root = foot + vec3<f32>(o.out.x, 0.0, o.out.y) * size * 0.05;
      o.part = 1u;
    } else {
      // and a little leaf below them
      o.height = size * (0.25 + 0.2 * h1);
      o.width = size * 0.05;
    }
  }
  return o;
}

// How many blades a tuft has
fn blade_count(kind: u32, seed: f32) -> u32 {
  if (kind == 4u) {
    return 7u + u32(seed * 3.0);
  } else if (kind == 5u) {
    return 12u;
  } else if (kind == 1u) {
    // A flower: stem and two leaves (its petals and centre follow them, vs_blades)
    return 3u;
  } else if (kind == 7u) {
    // A weed: its rosette of leaves
    return 5u + u32(seed * 3.0);
  }
  return 9u + u32(seed * 4.0);
}

// A flower's stem
fn flower_stem(foot: vec3<f32>, size: f32, seed: f32) -> Blade {
  var o: Blade;
  let a = seed * 6.2832;
  o.out = vec2<f32>(cos(a), sin(a));
  o.root = foot;
  o.height = size * 0.8;
  o.lean = 0.12 + 0.15 * hash1(seed * 9.1);
  o.width = size * 0.035;
  o.twist = 0.0;
  o.part = 3u;
  return o;
}

@vertex fn vs_blades(@builtin(vertex_index) vi: u32, @location(2) slope: vec2<f32>, @location(0) at: vec4<f32>, @location(1) look: vec4<f32>) -> Out {
  var o: Out;
  o.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
  let kind = u32(floor(look.w));
  let seed = fract(look.w);
  let foot = at.xyz;
  let size = at.w;
  let dist = distance(foot, u.eye.xyz);
  if (u.near.x <= 0.0 || dist > u.near.x || !solid_kind(kind) || (kind == 1u && u.wind.z < 0.5)) {
    return o;
  }
  if (kind == 3u) {
    return fungus(vi, at, seed, look.xyz, dist);
  }
  let b = vi / BLADE_VERTS;
  let k = vi % BLADE_VERTS;
  // (A flower's head follows its stem and leaves: vs_blades counts its petals itself)
  if (b >= blade_count(kind, seed) && !(kind == 1u && b >= 3u)) {
    return o;
  }
  // Which corner of the strip: across (-1 .. 1) and up (row 0 .. 4)
  var side = 0.0;
  var row = 0.0;
  if (k < 18u) {
    var sx = array<f32, 6>(-1.0, 1.0, 1.0, -1.0, 1.0, -1.0);
    var ry = array<f32, 6>(0.0, 0.0, 1.0, 0.0, 1.0, 1.0);
    side = sx[k % 6u];
    row = f32(k / 6u) + ry[k % 6u];
  } else {
    var sx = array<f32, 3>(-1.0, 1.0, 0.0);
    side = sx[k - 18u];
    row = select(3.0, 4.0, k == 20u);
  }
  let bent = bend_at(foot, seed);
  o.sheen = bent.sheen;
  var p = vec3<f32>(0.0);
  var n = vec3<f32>(0.0, -1.0, 0.0);
  var part = 0u;
  var t = row / 4.0;
  var hb = hash1(seed * 13.0 + f32(b) * 2.9);
  if (kind == 1u && vi >= 3u * BLADE_VERTS) {
    // The flower's head atop its stem: its petals round a disc, turned well to one side, as a bloom faces the light
    let idx = vi - 3u * BLADE_VERTS;
    let ft = flower_type(seed);
    let petals = petal_count(ft);
    let petal_index = idx / 12u;
    let k6 = idx % 6u;
    if (idx >= petals * 12u + 36u) {
      return o;
    }
    let stem = flower_stem(foot, size, seed);
    let top = blade_at(stem.root, stem.out, stem.height, stem.lean, bent, 1.0);
    let below = blade_at(stem.root, stem.out, stem.height, stem.lean, bent, 0.92);
    let tilt = hash1(seed * 7.9) * 6.2832;
    let axis = normalize(normalize(top - below) + vec3<f32>(cos(tilt), 0.0, sin(tilt)) * 0.8);
    let e1 = normalize(cross(axis, vec3<f32>(0.0, 0.0, 1.0)));
    let e2 = cross(axis, e1);
    var sx = array<f32, 6>(-1.0, 1.0, 1.0, -1.0, 1.0, -1.0);
    var ry = array<f32, 6>(0.0, 0.0, 1.0, 0.0, 1.0, 1.0);
    let cs = sx[k6];
    let cr = (f32((idx / 6u) % 2u) + ry[k6]) * 0.5;
    // A daisy wide and flat, a buttercup small and cupped, a campion between
    var r = size * 0.148;
    var half = 0.5;
    var cup = 0.15;
    var disc = 0.22;
    if (ft == 0u) {
      r = size * 0.16;
      half = 0.17;
      cup = -0.05;
      disc = 0.3;
    } else if (ft == 1u) {
      r = size * 0.135;
      half = 0.55;
      cup = 0.5;
      disc = 0.2;
    }
    r = r * (0.9 + 0.2 * hash1(seed * 4.3));
    if (petal_index < petals) {
      let pa = (f32(petal_index) + 0.2 * hash1(seed + f32(petal_index))) / f32(petals) * 6.2832 + seed * 3.0;
      let dir = e1 * cos(pa) + e2 * sin(pa);
      let acr = e1 * -sin(pa) + e2 * cos(pa);
      let start = disc * r * 0.6;
      let curl = cup + 0.19 * (hash1(pa * 7.1) - 0.5);
      let reach = r * (0.91 + 0.16 * hash1(pa * 2.3));
      let rise = cr * (curl * cr + 0.42 * (1.0 - cr) + cs * 0.053 * sin(pa * 7.0));
      p = top + dir * mix(start, reach, cr) + acr * cs * half * r + axis * rise * r;
      n = normalize(axis - dir * (2.0 * cr * curl + 0.42 * (1.0 - 2.0 * cr)) - acr * cs * 0.3);
      part = 5u;
      t = cr;
      hb = cs;
    } else {
      // Raised pollen centre. Twelve triangles share a common apex.
      let j = idx - petals * 12u;
      let a = f32(((j / 3u) + select(0u, 1u, j % 3u == 2u)) % 12u) * 0.52359878;
      let edge = select(1.0, 0.0, j % 3u == 0u);
      let q = vec2<f32>(cos(a), sin(a)) * edge;
      let offset = e1 * q.x + e2 * q.y;
      p = top + offset * disc * r + axis * r * (0.175 - 0.155 * edge);
      n = normalize(axis + offset * 0.95);
      part = 6u;
      t = q.y;
      hb = q.x;
    }
  } else {
    var bl: Blade;
    if (kind == 7u) {
      // A weed: broad leaves spread nearly flat round its root, each its own way
      bl = grass_blade(foot, size, 0u, seed, b);
      let a = (f32(b) + 0.3 * hash1(seed * 3.3 + f32(b))) / f32(blade_count(kind, seed)) * 6.2832 + seed * 6.2832;
      bl.out = vec2<f32>(cos(a), sin(a));
      bl.root = foot;
      bl.height = size * (0.5 + 0.25 * hash1(seed * 2.1 + f32(b)));
      bl.width = size * 0.34;
      bl.lean = 1.05 + 0.3 * hash1(seed * 6.7 + f32(b));
      bl.twist = 0.0;
      bl.part = 7u;
    } else if (kind == 1u) {
      if (b == 0u) {
        bl = flower_stem(foot, size, seed);
      } else {
        // Two leaves low on the stem
        bl = grass_blade(foot, size, 0u, seed, b * 5u);
        let stem = flower_stem(foot, size, seed);
        let joint = f32(b) * 0.25;
        bl.root = blade_at(stem.root, stem.out, stem.height, stem.lean, bent, joint);
        let a = seed * 39.0 + f32(b) * 2.85;
        bl.out = vec2<f32>(cos(a), sin(a));
        bl.height = size * (0.34 - 0.06 * f32(b));
        bl.width = size * 0.14;
        bl.lean = 1.12;
        bl.twist = 0.24;
        bl.part = 4u;
      }
    } else {
      bl = grass_blade(foot, size, kind, seed, b);
      bl.root.y += dot(bl.root.xz - foot.xz, slope) + 0.006;
    }
    part = bl.part;
    let at_t = blade_at(bl.root, bl.out, bl.height, bl.lean, bent, t);
    let ahead = blade_at(bl.root, bl.out, bl.height, bl.lean, bent, min(t + 0.05, 1.0));
    let behind = blade_at(bl.root, bl.out, bl.height, bl.lean, bent, max(t - 0.05, 0.0));
    let along = normalize(ahead - behind + vec3<f32>(0.0, -1e-4, 0.0));
    let square = vec3<f32>(-bl.out.y, 0.0, bl.out.x);
    let twist = bl.twist * select(1.0, 0.35 + 1.35 * t, part == 0u);
    var across = square * cos(twist) + vec3<f32>(bl.out.x, 0.0, bl.out.y) * sin(twist);
    if (part == 3u) {
      across = normalize(cross(along, u.eye.xyz - at_t) + vec3<f32>(1e-5, 0.0, 0.0));
    }
    // Tapering to its point; a leaf widest in the middle; a stalk's seed head a slim spike along its top third
    var w = bl.width * pow(1.0 - t, 0.7);
    if (part == 0u) {
      // A pinched sheath, broad shoulder and fine point.
      w = bl.width * (0.62 + 2.0 * t) * (1.0 - t);
    } else if (part == 4u) {
      w = bl.width * sin(min(t, 0.999) * 3.14159) * 0.9;
    } else if (part == 7u) {
      // An oval leaf on a short stalk
      w = bl.width * pow(sin(min(t, 0.999) * 3.14159), 0.8) * smoothstep(0.0, 0.25, t);
    } else if (part == 1u && t > 0.66) {
      w = size * 0.05 * sin((t - 0.66) / 0.34 * 3.14159) + bl.width * 0.5;
    }
    p = at_t + across * side * w * 0.5;
    // Roll the normal across the blade so the two sides catch different light.
    let fold = select(0.0, side * 0.46, part == 0u);
    n = normalize(cross(across, along) + across * fold);
    if (part == 4u || part == 7u) {
      // Leaves carry where across them a point lies, for the midrib
      hb = side;
    }
  }
  o.clip = u.view_proj * vec4<f32>(p, 1.0);
  o.uv = vec2<f32>(hb, t);
  o.colour = look.xyz;
  o.look = vec2<f32>(f32(kind) + f32(part) * 16.0, seed);
  o.world = p;
  o.normal = n;
  // Hands over to the cards across the crossfade's width
  o.fade = smoothstep(u.near.x - u.near.y, u.near.x, dist);
  return o;
}

// A blade's light: shaded by which way it faces the sun, the sun glowing through it when it's behind, darker at the
// root where the clump crowds out the light.
fn blade_light(base: vec3<f32>, n_in: vec3<f32>, world: vec3<f32>, glow: f32) -> vec3<f32> {
  var n = normalize(n_in);
  let v = normalize(world - u.eye.xyz);
  n = select(n, -n, dot(n, v) > 0.0);
  let sunw = clamp(u.sun.w, 0.0, 1.0);
  let lam = max(dot(n, -u.sun.xyz), 0.0);
  var c = base * (0.9 + 0.25 * lam * sunw + 0.1 * (1.0 - sunw));
  let through = pow(max(dot(u.sun.xyz, -v), 0.0), 3.0) * sunw * glow;
  return c + base * vec3<f32>(0.55, 0.7, 0.25) * through;
}

@fragment fn fs_blades(i: Out) -> @location(0) vec4<f32> {
  // Use the pixels the card leaves open at this distance.
  if (i.fade >= 1.0 - bayer4(i.clip.xy)) {
    discard;
  }
  let kind = u32(i.look.x) % 16u;
  let part = u32(i.look.x) / 16u;
  let seed = i.look.y;
  let hb = i.uv.x;
  let t = i.uv.y;
  let ground = grass_colour(i.colour, kind);
  var rgb = ground;
  var glow = 0.6;
  if (part == 8u) {
    rgb = cap_paint(seed, i.uv, true) * (1.06 - 0.18 * smoothstep(0.45, 1.0, length(i.uv)));
    glow = 0.1;
  } else if (part == 9u) {
    let ribs = sin(atan2(t, hb + 0.00001) * 32.0);
    rgb = vec3<f32>(0.76, 0.60, 0.43) * (0.49 + 0.38 * length(i.uv) + 0.09 * ribs);
    glow = 0.08;
  } else if (part == 10u) {
    let grain = vnoise(vec2<f32>(hb * 15.0, t * 3.0) + seed * 21.0);
    rgb = vec3<f32>(0.77, 0.66, 0.49) * (0.48 + 0.17 * grain + 0.34 * sin(clamp(t, 0.0, 0.6) * 5.2));
    glow = 0.06;
  } else if (part == 5u) {
    // A petal of its flower's shape and colour, a little of the meadow's green in it, darker toward the middle,
    // with faint veins along it
    let ft = flower_type(seed);
    if (!in_petal(ft, hb, t)) {
      discard;
    }
    let vein = 0.98 + 0.05 * cos(hb * (10.0 - 3.0 * t)) + 0.05 * abs(hb);
    let throat = mix(petal_colour(ft), disc_colour(ft), 0.38);
    rgb = mix(throat * 0.83, petal_colour(ft), smoothstep(0.08, 0.63, t)) * vein;
    glow = 0.4;
  } else if (part == 6u) {
    // The disc: round, domed (lighter at its middle), finely seeded
    let d = length(vec2<f32>(hb, t));
    if (d > 1.0) {
      discard;
    }
    let ft = flower_type(seed);
    let grain = 0.82 + 0.32 * vnoise(vec2<f32>(hb, t) * 9.0 + seed * 40.0);
    rgb = disc_colour(ft) * mix(1.05, 0.75, d * d) * grain;
    glow = 0.2;
  } else if (part == 3u) {
    rgb = mix(ground * 0.85, ground * 1.1, t);
  } else if (part == 4u || part == 7u) {
    // A leaf, a deeper green than the grass for a weed, with a pale midrib
    rgb = select(ground * 1.05, mix(ground, vec3<f32>(0.24, 0.36, 0.14), 0.35), part == 7u);
    rgb = rgb * (0.88 + 0.18 * t);
    if (abs(hb) < 0.08) {
      rgb = rgb * 1.15;
    }
  } else if (part == 1u && t > 0.66) {
    // A seed head
    rgb = vec3<f32>(0.7, 0.64, 0.44) * (0.5 + ground.g) * (0.85 + 0.25 * hb);
    glow = 0.3;
  } else {
    // A blade, coloured as the cards' are: the ground's green at the root to a lighter tip, each tuft and blade its
    // own shade, brushed with the zone's grass texture; a dry tuft straw
    let warm = hash1(seed * 3.7);
    var tint = mix(vec3<f32>(0.93, 1.0, 1.06), vec3<f32>(1.08, 1.03, 0.86), warm);
    var tipc = mix(ground * 1.26, vec3<f32>(0.43, 0.51, 0.31) * (0.54 + ground.g), 0.18);
    if (kind == 6u) {
      tint = vec3<f32>(1.0);
      tipc = vec3<f32>(0.66, 0.6, 0.38) * (0.55 + ground.g);
    }
    var brush = vec3<f32>(1.0);
    if (u.info.y > 0.5) {
      let pu = clamp(fract(hb * 7.3 + seed * 3.1) * 0.5, 0.004, 0.496);
      let pv = fract(t * 0.084 + hb * 0.61 + seed);
      let paint = textureSampleLevel(atlas, samp, vec2<f32>(pu, pv), 0.0);
      if (paint.a > 0.5) {
        let ratio = paint.rgb / max(u.paint.rgb, vec3<f32>(0.02));
        let lum = dot(ratio, vec3<f32>(0.3, 0.55, 0.15));
        brush = clamp(mix(vec3<f32>(lum), ratio, 0.35), vec3<f32>(0.975), vec3<f32>(1.035));
      }
    }
    var c = mix(ground, tipc, t) * tint;
    if (part == 1u) {
      c = mix(ground * 0.9, vec3<f32>(0.62, 0.6, 0.4) * (0.6 + ground.g), t);
    }
    rgb = c * brush * (0.9 + 0.2 * hb);
  }
  if (part <= 1u || part == 4u) {
    // The clump's own shade at its root
    rgb = rgb * mix(0.94, 1.0, smoothstep(0.0, 0.4, t));
  }
  rgb = blade_light(rgb, i.normal, i.world, glow);
  rgb = rgb * u.light.rgb * mix(1.0, dapple(i.world), 0.52) * sun_shadow(i.world);
  rgb = sky_on(rgb, i.world, select(t, 0.65, kind == 3u));
  if (part <= 1u) {
    rgb = rgb * (1.0 + i.sheen * smoothstep(0.3, 1.0, t));
    rgb = dew_on(rgb, vec3<f32>(hb * 8.0, t * 14.0, seed * 997.0 + f32(part)), t, i.world);
  }
  if (u.fog.z > 0.5) {
    let d = distance(i.world, u.eye.xyz);
    let f = clamp((d - u.fog.x) / max(u.fog.y - u.fog.x, 0.001), 0.0, 1.0);
    rgb = mix(rgb, u.fog_color.rgb, f);
  }
  rgb = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
  if (u.light.w > 0.5) {
    rgb = pow(rgb, vec3<f32>(2.2));
  }
  return vec4<f32>(rgb, 1.0);
}
"#;

/// The GPU side: the cards' pipeline and the 3D blades', the tufts' instance buffer, the near tufts' and the uniform.
pub struct CoverGpu {
    format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    blades: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    group: wgpu::BindGroup,
    instances: Option<(wgpu::Buffer, usize)>,
    version: u64,
    /// The tufts drawn 3D, and the eye and version they were picked for.
    near: Option<(wgpu::Buffer, usize)>,
    near_for: (Vec3, u64),
    /// The atlas the bind group holds (its address; 0 the blank one), and the shadow map (None: the blank ones).
    atlas_key: usize,
    shadow_key: Option<(wgpu::TextureView, wgpu::TextureView)>,
    /// A blank shadow map and feet, for when there are no real shadows.
    blank: (wgpu::TextureView, wgpu::TextureView),
}

impl CoverGpu {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        Self::from_device(&gpu.device, &gpu.queue, format, gpu.adapter.get_info().backend == wgpu::Backend::Gl)
    }

    pub(crate) fn from_device(d: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, gl: bool) -> Self {
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cover"),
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
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cover"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        // GL can't load from a depth texture: there the grass goes without the real shadows
        let source = if gl { without_shadows() } else { WGSL.to_string() };
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cover"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let attrs = wgpu::vertex_attr_array![2 => Float32x2, 0 => Float32x4, 1 => Float32x4];
        let make = |label: &str, vs: &str, fs: &str| d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some(vs),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Inst>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
            },
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: super::DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let pipeline = make("cover", "vs", "fs");
        let blades = make("cover blades", "vs_blades", "fs_blades");
        let blank_tex = |format, label| {
            d.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default())
        };
        let blank = (
            blank_tex(wgpu::TextureFormat::Depth32Float, "cover no shadow"),
            blank_tex(wgpu::TextureFormat::R32Float, "cover no feet"),
        );
        let uniform = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cover"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let group = Self::bind(d, queue, &layout, &uniform, &sampler, None, (&blank.0, &blank.1));
        Self {
            format,
            pipeline,
            blades,
            uniform,
            layout,
            sampler,
            group,
            instances: None,
            version: u64::MAX,
            near: None,
            near_for: (Vec3::splat(f32::MAX), u64::MAX),
            atlas_key: 0,
            shadow_key: None,
            blank,
        }
    }

    /// The bind group with `atlas` on the GPU (a blank 1 x 1 without one).
    fn bind(
        d: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        uniform: &wgpu::Buffer,
        sampler: &wgpu::Sampler,
        atlas: Option<&Atlas>,
        shadow: (&wgpu::TextureView, &wgpu::TextureView),
    ) -> wgpu::BindGroup {
        let (w, h, blank) = match atlas {
            Some(_) => (ATLAS_W, ATLAS_H, Vec::new()),
            None => (1, 1, vec![255u8; 4]),
        };
        let data = atlas.map_or(&blank[..], |a| &a.rgba[..]);
        let tex = d.create_texture(&wgpu::TextureDescriptor {
            label: Some("cover atlas"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        let view = tex.create_view(&Default::default());
        d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cover"),
            layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(sampler) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(shadow.0) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(shadow.1) },
            ],
        })
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Draws `cover`'s tufts over the scene `target` (depth tested and written).
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        cover: &Cover,
        f: &Frame,
        shadow: Option<ShadowIn>,
    ) {
        if cover.tufts.is_empty() {
            return;
        }
        if self.version != cover.version {
            let bytes: &[u8] = bytemuck::cast_slice(&cover.tufts);
            let fits = self.instances.as_ref().is_some_and(|(b, _)| b.size() >= bytes.len() as u64);
            if !fits {
                let b = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("cover tufts"),
                    size: (bytes.len() as u64).next_power_of_two().max(1024),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.instances = Some((b, 0));
            }
            if let Some((b, n)) = self.instances.as_mut() {
                super::Put::put(&gpu.queue, b, 0, bytes);
                *n = cover.tufts.len();
            }
            self.version = cover.version;
        }
        // The tufts drawn 3D: picked again as the camera moves a step or the cover changes
        if self.near_for.1 != cover.version || self.near_for.0.distance(f.eye) > 0.3 {
            let near = near_tufts(&cover.tufts, f.eye);
            let bytes: &[u8] = bytemuck::cast_slice(&near);
            if !self.near.as_ref().is_some_and(|(b, _)| b.size() >= bytes.len() as u64) {
                let b = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("cover near tufts"),
                    size: (bytes.len() as u64).next_power_of_two().max(1024),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.near = Some((b, 0));
            }
            if let Some((b, n)) = self.near.as_mut() {
                if !bytes.is_empty() {
                    super::Put::put(&gpu.queue, b, 0, bytes);
                }
                *n = near.len();
            }
            self.near_for = (f.eye, cover.version);
        }
        let key = cover.atlas.as_ref().map_or(0, |a| Arc::as_ptr(a) as usize);
        let shadow_views = shadow.map(|s| (s.0.clone(), s.1.clone()));
        if key != self.atlas_key || shadow_views != self.shadow_key {
            let views = shadow.map_or((&self.blank.0, &self.blank.1), |s| (s.0, s.1));
            self.group = Self::bind(&gpu.device, &gpu.queue, &self.layout, &self.uniform, &self.sampler, cover.atlas.as_deref(), views);
            self.atlas_key = key;
            self.shadow_key = shadow_views;
        }
        let Some((buf, n)) = self.instances.as_ref() else { return };
        let mut sprites = [[0.0; 4]; SPRITES];
        let (mut count, mut paint) = (0usize, [0.0f32; 4]);
        if let Some(a) = cover.atlas.as_ref() {
            count = a.sprites.len().min(SPRITES);
            sprites[..count].copy_from_slice(&a.sprites[..count]);
            paint = [a.paint_mean[0], a.paint_mean[1], a.paint_mean[2], 0.0];
        }
        let u = Uniforms {
            view_proj: f.view_proj.to_cols_array_2d(),
            eye: [f.eye.x, f.eye.y, f.eye.z, f.seconds.rem_euclid(3600.0)],
            light: [f.light.x, f.light.y, f.light.z, self.format.is_srgb() as u32 as f32],
            sun: [f.sun.x, f.sun.y, f.sun.z, f.sun_strength],
            fog: [f.fog[0], f.fog[1], f.fog_on as u32 as f32, FAR],
            fog_color: [f.fog_color.x, f.fog_color.y, f.fog_color.z, 0.0],
            wind: [f.wind[0], f.wind[1], f.flowers as u32 as f32, f.dapple as u32 as f32],
            player: [f.player.x, f.player.y, f.player.z, FADE],
            canopy: f.canopy,
            canopy_weight: f.canopy_weight,
            gust: [f.gust[0], f.gust[1], f.gust[2], f.seconds.rem_euclid(36000.0)],
            // z / w: the wind's waves and the clouds' shadows (the atlas's size is fixed and not read)
            info: [count as f32, cover.atlas.is_some() as u32 as f32, f.waves, f.clouds],
            paint,
            push: f.push,
            sprites,
            shadow_vp: shadow.map_or(Mat4::IDENTITY, |s| s.2).to_cols_array_2d(),
            shadow: [
                shadow.map_or(0.0, |s| s.3),
                0.0,
                super::sunshadow::FADE_START,
                super::sunshadow::FADE_END,
            ],
            near: [if f.solid { NEAR } else { 0.0 }, NEAR_FADE, f.dew.clamp(0.0, 1.0), REACH],
        };
        super::Put::put(&gpu.queue, &self.uniform, 0, bytemuck::bytes_of(&u));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("cover"),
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
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, buf.slice(..));
        pass.draw(0..6, 0..*n as u32);
        if f.solid
            && let Some((b, n)) = self.near.as_ref().filter(|(_, n)| *n > 0)
        {
            pass.set_pipeline(&self.blades);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..TUFT_VERTS, 0..*n as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_shader_is_valid() {
        let m = wgpu::naga::front::wgsl::parse_str(WGSL).expect("cover.wgsl parses");
        wgpu::naga::valid::Validator::new(Default::default(), wgpu::naga::valid::Capabilities::all())
            .validate(&m)
            .expect("cover.wgsl validates");
        let m = wgpu::naga::front::wgsl::parse_str(&without_shadows()).expect("the GL cover.wgsl parses");
        wgpu::naga::valid::Validator::new(Default::default(), wgpu::naga::valid::Capabilities::all())
            .validate(&m)
            .expect("the GL cover.wgsl validates");
        assert!(without_shadows().contains("fn sun_shadow(world: vec3<f32>) -> f32 {\n  return 1.0;\n}\n\n// A painted plant"));
    }

    /// The tufts drawn 3D: only grasses and flowers, only near, the nearest kept when there are too many.
    #[test]
    fn near_tufts_are_near_grass_and_flowers() {
        let t = |x: f32, kind: u32| Inst { slope: [0.0; 2], at: [x, 0.0, 0.0, 0.2], look: [0.3, 0.4, 0.2, kind as f32 + 0.5] };
        let all = vec![t(1.0, GRASS), t(2.0, MUSHROOM), t(3.0, FLOWER), t(4.0, WEED), t(20.0, GRASS), t(5.0, DRY)];
        let near = near_tufts(&all, Vec3::ZERO);
        let xs: Vec<f32> = near.iter().map(|t| t.at[0]).collect();
        assert_eq!(xs, [1.0, 2.0, 3.0, 4.0, 5.0]);
        let many: Vec<Inst> = (0..NEAR_MAX + 500).map(|k| t(k as f32 / (NEAR_MAX + 500) as f32 * 9.0, GRASS)).collect();
        let near = near_tufts(&many, Vec3::ZERO);
        assert_eq!(near.len(), NEAR_MAX);
        assert!(near.iter().all(|t| t.at[0] < 9.0 * NEAR_MAX as f32 / (NEAR_MAX + 500) as f32 + 0.01));
        assert!(solid_kind(WILD) && solid_kind(SHORT) && solid_kind(WEED) && solid_kind(MUSHROOM));
        assert!(!solid_kind(FERN));
        assert!(TUFT_VERTS >= 12 * 12 + 9 * 12);
    }

    #[test]
    fn uniforms_layout() {
        assert_eq!(std::mem::size_of::<Uniforms>(), 64 + 16 * 7 + 16 * CANOPIES + 64 + 16 * 3 + 16 * PUSH + 16 * SPRITES + 64 + 16 * 2);
        assert_eq!(std::mem::size_of::<Inst>(), 40);
    }

    /// An 8 x 1 texture: green on the left half (grass), brown on the right (a path painted into the same texture).
    fn field(trees: Vec<[f32; 4]>) -> Field {
        let tex: Vec<u8> = (0..8).flat_map(|x| if x < 4 { [70, 110, 50, 255] } else { [110, 90, 60, 255] }).collect();
        let tri = |a: Vec3, b: Vec3, c: Vec3, u: f32| Tri {
            p: [a, b, c],
            uv: [[u, 0.5]; 3],
            col: [[0.5; 3]; 3],
            tex: 0,
        };
        let mut cells: HashMap<(i32, i32), Vec<Tri>> = HashMap::new();
        // A 10 x 10 square of grass in cell (0, 0), and the same of path in cell (1, 0)
        let (o, x, z, xz) = (Vec3::new(0.5, 0.0, 0.5), Vec3::new(10.5, 0.0, 0.5), Vec3::new(0.5, 0.0, 10.5), Vec3::new(10.5, 0.0, 10.5));
        cells.insert((0, 0), vec![tri(o, x, xz, 0.25), tri(o, xz, z, 0.25)]);
        let s = Vec3::new(12.0, 0.0, 0.0);
        cells.insert((1, 0), vec![tri(o + s, x + s, xz + s, 0.75), tri(o + s, xz + s, z + s, 0.75)]);
        Field { cells, textures: vec![(8, 1, tex)], means: vec![[70.0 / 255.0, 110.0 / 255.0, 50.0 / 255.0]], trees, atlas: None }
    }

    /// Green ground grows tufts at about DENSITY a square yalm (fewer as it's only somewhat green), inside its
    /// triangles, coloured from the texel and the baked light; the brown path painted into the same texture stays
    /// bare; the same cell always scatters the same.
    #[test]
    fn grass_grows_on_green_not_on_the_path() {
        let f = field(Vec::new());
        let grass = f.scatter((0, 0));
        assert!(grass.len() > 200 && grass.len() < 1050, "{} tufts on 100 square yalms", grass.len());
        for t in &grass {
            // (the short tufts crowded round a meadow tuft's foot may stand a little past its triangle)
            assert!((0.1..=10.9).contains(&t.at[0]) && (0.1..=10.9).contains(&t.at[2]));
            // texel 70,110,50 x light 0.5 x 2, give or take the meadow's drifts of colour (a few percent) and the
            // crowding short tufts' lighter green
            assert!((t.look[1] / (110.0 / 255.0) - 1.0).abs() < 0.17, "{:?}", t.look);
        }
        assert!(f.scatter((1, 0)).is_empty(), "the path stays bare");
        assert_eq!(f.scatter((0, 0)), grass, "the same every time");
    }

    /// Grass of several sorts, mushrooms under trees, flowers only in the open; nothing large (no ferns).
    #[test]
    fn kinds_by_place() {
        let kinds = |f: &Field| f.scatter((0, 0)).iter().map(|t| t.look[3].floor() as u32).collect::<Vec<_>>();
        let open = kinds(&field(Vec::new()));
        assert!(open.iter().all(|k| [GRASS, FLOWER, WILD, SHORT, DRY, WEED].contains(k)), "{open:?}");
        let sorts = [GRASS, WILD, SHORT, DRY].iter().filter(|k| open.contains(k)).count();
        assert!(sorts >= 3, "variety: {sorts} sorts of grass");
        let shaded = kinds(&field(vec![[5.5, 0.0, 5.5, 30.0]]));
        assert!(shaded.iter().all(|k| *k != FLOWER && *k != WILD && *k != FERN), "under a tree");
        assert!(shaded.contains(&MUSHROOM) && shaded.contains(&SHORT), "{shaded:?}");
        let f = field(Vec::new());
        assert!(f.scatter((0, 0)).iter().all(|t| t.at[3] <= 0.43), "nothing taller than wild grass");
    }

    /// The camera's cells: scattered once, rebuilt only when the cells change, forgotten when the zone changes.
    #[test]
    fn cells_follow_the_camera() {
        let mut c = Cover::default();
        c.set_field(Some(Arc::new(field(Vec::new()))));
        c.update(Vec3::new(5.0, 0.0, 5.0));
        let (v, n) = (c.version, c.tufts.len());
        assert!(n > 0);
        c.update(Vec3::new(5.5, 0.0, 5.2));
        assert_eq!(c.version, v, "same cells, nothing rebuilt");
        c.update(Vec3::new(500.0, 0.0, 500.0));
        assert!(c.tufts.is_empty());
        c.set_field(None);
        assert!(c.tufts.is_empty() && c.version > v);
    }

    #[test]
    fn cold_arrival_prioritizes_nearby_cells_then_converges() {
        let mut f = field(Vec::new());
        for x in -2..=2 {
            for z in -2..=2 {
                f.cells.entry((x, z)).or_default();
            }
        }
        let f = Arc::new(f);
        let mut cold = Cover::default();
        let mut warm = Cover::default();
        cold.set_field(Some(f.clone()));
        warm.set_field(Some(f));
        let at = Vec3::new(5.0, 0.0, 5.0);
        cold.update(at);
        assert!(cold.cache.contains_key(&(0, 0)) && cold.cache.len() <= 6);
        for _ in 0..26 {
            cold.update(at);
            warm.prepare(at, true);
        }
        warm.update(at);
        assert_eq!(cold.shown.len(), 25);
        assert_eq!(cold.shown, warm.shown);
        assert_eq!(cold.tufts, warm.tufts);
        let v = cold.version;
        cold.update(at);
        assert_eq!(v, cold.version);
    }

    fn read(gpu: &Gpu, tex: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
        let row = (w * 4).div_ceil(256) * 256;
        let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        gpu.queue.submit([enc.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
        let d = buf.slice(..).get_mapped_range().unwrap();
        (0..h).flat_map(|y| d[(y * row) as usize..(y * row + w * 4) as usize].to_vec()).collect()
    }

    /// The pipeline builds and draws a meadow of tufts, flowers, ferns and mushrooms in front of the camera; with
    /// COVER_PREVIEW set it writes the picture there (raw RGBA) to look at.
    #[test]
    fn cover_draws_a_meadow() {
        let Ok(gpu) = Gpu::headless() else { return };
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let (w, h) = (480u32, 270u32);
        let mut fx = CoverGpu::new(&gpu, format);
        let color = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let cv = color.create_view(&Default::default());
        let depth = crate::render::depth_view(&gpu.device, w, h);
        // The meadow: a 16 x 10 yalm patch, rows of grass with a drift of flowers, ferns and mushrooms at one end
        let ground = [0.33, 0.43, 0.24];
        let mut cover = Cover::default();
        let mut k = 0u32;
        for zi in 0..50 {
            for xi in 0..60 {
                k += 1;
                let (x, z) = (-9.0 + xi as f32 * 0.32 + hash(k) * 0.3, 0.0 + zi as f32 * 0.32 + hash(k ^ 7) * 0.3);
                let kind = if x > 3.0 && z < 5.0 && hash(k ^ 9) < 0.06 {
                    FLOWER
                } else if x < -5.0 && hash(k ^ 13) < 0.03 {
                    MUSHROOM
                } else if x > -2.0 && x < 2.0 && hash(k ^ 11) < 0.5 {
                    WILD
                } else if z > 9.0 {
                    SHORT
                } else if hash(k ^ 12) < 0.08 {
                    DRY
                } else {
                    GRASS
                };
                let size = match kind {
                    GRASS | DRY => 0.13 + 0.11 * hash(k ^ 5),
                    WILD => 0.28 + 0.14 * hash(k ^ 5),
                    SHORT => 0.07 + 0.05 * hash(k ^ 5),
                    FLOWER => 0.24,
                    _ => 0.11,
                };
                cover.tufts.push(Inst { slope: [0.0; 2], at: [x, 0.0, z, size], look: [ground[0], ground[1], ground[2], kind as f32 + hash(k ^ 3) * 0.98] });
            }
        }
        cover.version = 1;
        // A plant sprite and a paint swatch to draw them with (a real zone's from the probe when there is one)
        let mut plant = vec![0u8; 16 * 32 * 4];
        for y in 0..32usize {
            for x in 0..16usize {
                if (x as i32 - 8).abs() <= 1 + y as i32 / 4 {
                    plant[(y * 16 + x) * 4..(y * 16 + x) * 4 + 4].copy_from_slice(&[60, 100, 40, 255]);
                }
            }
        }
        let swatch: Vec<u8> = (0..64).flat_map(|k| [70 + (k % 7) as u8 * 6, 110, 50, 255]).collect();
        cover.atlas = Some(Arc::new(Atlas::build((8, 8, &swatch), &[(16, &plant, [0, 0, 16, 32])])));
        if let Ok(b) = std::fs::read("/tmp/cover_atlas.bin") {
            let n = (ATLAS_W * ATLAS_H * 4) as usize;
            let sprites = b[n..].chunks_exact(16).map(|c| bytemuck::pod_read_unaligned::<[f32; 4]>(c)).collect();
            cover.atlas = Some(Arc::new(Atlas { rgba: b[..n].to_vec(), sprites, paint_mean: [0.27, 0.36, 0.2] }));
        }
        for t in cover.tufts.iter_mut().filter(|t| hash(t.at[0].to_bits() ^ t.at[2].to_bits()) < 0.03) {
            t.look[3] = WEED as f32 + t.look[3].fract();
            t.at[3] = 0.18;
        }
        // Someone just walked through the middle, and a gust is blowing
        let mut trail = Cover::default();
        for k in 0..12 {
            trail.pushers(k as f32 * 0.1, &[(1, Vec3::new(-6.0 + k as f32 * 0.5, 0.0, 3.0), 1.0)]);
        }
        let push = trail.pushers(1.2, &[(1, Vec3::new(0.0, 0.0, 3.0), 1.0)]);
        let mut cam = crate::render::Camera { eye: Vec3::new(0.0, -3.2, -3.0), target: Vec3::new(0.0, 0.0, 5.0), up: Vec3::NEG_Y, fov_y: 0.8 };
        // A real zone's tufts (written by the ignored dat::zone::cover_probe) and a camera over them
        if let Ok(c) = std::env::var("COVER_CAMERA") {
            if let Ok(b) = std::fs::read("/tmp/cover_insts.bin") {
                cover.tufts = bytemuck::cast_slice::<u8, Inst>(&b).to_vec();
            }
            let v: Vec<f32> = c.split(',').filter_map(|x| x.parse().ok()).collect();
            cam.eye = Vec3::new(v[0], v[1], v[2]);
            cam.target = Vec3::new(v[3], v[4], v[5]);
        }
        let frame = Frame {
            view_proj: cam.view_proj(w as f32 / h as f32),
            eye: cam.eye,
            seconds: 3.0,
            light: Vec3::splat(1.0),
            sun: Vec3::new(0.3, 0.8, 0.5).normalize(),
            sun_strength: 1.0,
            fog: [0.0, 0.0],
            fog_on: false,
            fog_color: Vec3::ZERO,
            wind: [0.4, 1.0],
            player: Vec3::new(100.0, 0.0, 100.0),
            push,
            gust: [0.95, 1.0, 0.0],
            flowers: true,
            dapple: false,
            solid: std::env::var("COVER_FLAT").is_err(),
            canopy: [[0.0; 4]; CANOPIES],
            canopy_weight: [[0.0; 4]; 4],
            dew: 0.0,
            clouds: 0.0,
            waves: 0.0,
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let _p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &cv,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.075, g: 0.115, b: 0.042, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        fx.draw(&gpu, &mut enc, &cv, &depth, &cover, &frame, None);
        gpu.queue.submit([enc.finish()]);
        let px = read(&gpu, &color, w, h);
        if let Ok(path) = std::env::var("COVER_PREVIEW") {
            std::fs::write(path, &px).unwrap();
        }
        // Anything drawn changes the plain ground colour
        let changed = px.chunks_exact(4).filter(|p| (p[1] as i32 - px[1] as i32).abs() > 6 || (p[0] as i32 - px[0] as i32).abs() > 6).count();
        assert!(changed > (w * h / 30) as usize, "tufts drawn: {changed} pixels");
    }

    /// A plant texture: two small green seedlings, a wide leafy spray, a big branch and a strip of bark: only the
    /// seedlings are kept.
    #[test]
    fn plant_sprites_are_the_small_plants() {
        let (w, h) = (256u32, 128u32);
        let mut t = vec![0u8; (w * h * 4) as usize];
        let mut put = |x0: u32, y0: u32, x1: u32, y1: u32, c: [u8; 4]| {
            for y in y0..y1 {
                for x in x0..x1 {
                    t[((y * w + x) * 4) as usize..((y * w + x) * 4 + 4) as usize].copy_from_slice(&c);
                }
            }
        };
        let green = [60, 110, 40, 255];
        put(10, 60, 22, 120, green);
        put(40, 60, 60, 110, green);
        put(30, 0, 72, 20, green);
        put(80, 0, 200, 120, green);
        put(210, 0, 256, 128, [90, 80, 70, 255]);
        let s = plant_sprites(w, h, &t);
        assert_eq!(s, vec![[10, 60, 22, 120], [40, 60, 60, 110]], "the seedlings, not the spray, branch or bark");
        let a = Atlas::build((4, 4, &[70u8, 110, 50, 255].repeat(16)), &s.iter().map(|r| (w, &t[..], *r)).collect::<Vec<_>>());
        assert_eq!(a.sprites.len(), 2);
        assert_eq!(a.rgba.len(), (ATLAS_W * ATLAS_H * 4) as usize);
        assert!(a.sprites.iter().all(|r| r[0] >= 0.5 && r[2] <= 1.0 && r[3] <= 1.0), "on the right half");
        assert!((a.paint_mean[1] - 110.0 / 255.0).abs() < 1e-3);
        // A sprite's texels are copied over, and its border stays clear
        let r = a.sprites[0];
        let (x, y) = ((r[0] * ATLAS_W as f32) as usize + 3, (r[1] * ATLAS_H as f32) as usize + 3);
        assert_eq!(&a.rgba[(y * ATLAS_W as usize + x) * 4..][..4], &green);
        let (x, y) = ((r[0] * ATLAS_W as f32) as usize - 1, (r[1] * ATLAS_H as f32) as usize);
        assert_eq!(a.rgba[(y * ATLAS_W as usize + x) * 4 + 3], 0);
    }

    /// A few weeds grow among the grass, more under the trees, all low.
    #[test]
    fn weeds_grow_here_and_there() {
        let sprigs = |f: &Field| f.scatter((0, 0)).iter().filter(|t| t.look[3].floor() as u32 == WEED).count();
        let mut f = field(Vec::new());
        let open = sprigs(&f);
        let n = f.scatter((0, 0)).len();
        assert!(open > 0 && open * 20 < n, "{open} of {n}");
        f.trees = vec![[5.5, 0.0, 5.5, 30.0]];
        assert!(sprigs(&f) > open, "more under a tree");
        assert!(f.scatter((0, 0)).iter().all(|t| t.at[3] <= 0.43));
    }

    /// The grass bends away from each mover where it stands and from the footprints behind it, which spring back
    /// over SPRING seconds; a mover gone leaves only its fading footprints.
    #[test]
    fn trodden_grass_springs_back() {
        let mut c = Cover::default();
        let dec = |q: [f32; 4]| (q[3].floor() / 10.0, q[3].fract() / 0.99);
        for k in 0..10 {
            c.pushers(k as f32 * 0.1, &[(7, Vec3::new(k as f32 * 0.5, 0.0, 0.0), 1.7)]);
        }
        let p = c.pushers(1.0, &[(7, Vec3::new(5.0, 0.0, 0.0), 1.7)]);
        let (rad, strength) = dec(p[0]);
        assert_eq!(p[0][0], 5.0);
        assert!((rad - 1.7).abs() < 1e-4 && strength > 0.99);
        // The footprints behind: weaker the older
        let behind: Vec<f32> = p[1..].iter().filter(|q| q[3] > 0.0).map(|q| dec(*q).1).collect();
        assert!(behind.len() >= 8, "{behind:?}");
        assert!(behind.windows(2).all(|w| w[0] >= w[1]), "{behind:?}");
        // Gone: after SPRING seconds the grass is straight again
        let later = c.pushers(1.0 + SPRING + 0.1, &[]);
        assert!(later.iter().all(|q| q[3] == 0.0));
    }

    #[test]
    fn lone_black_tufts_lifted() {
        let mut t: Vec<Inst> = (0..20).map(|k| Inst { slope: [0.0; 2], at: [k as f32, 0.0, 0.0, 0.1], look: [0.3, 0.45, 0.2, 0.5] }).collect();
        t[3].look = [0.02, 0.03, 0.01, 0.5];
        t[7].look = [0.27, 0.4, 0.18, 0.5];
        lift_dark(&mut t);
        assert!(t[3].look[1] > 0.3, "{:?}", t[3].look);
        assert_eq!(t[7].look, [0.27, 0.4, 0.18, 0.5], "a little darker is left alone");
        let mut shade: Vec<Inst> = (0..20).map(|k| Inst { slope: [0.0; 2], at: [k as f32, 0.0, 0.0, 0.1], look: [0.1, 0.15, 0.07, 0.5] }).collect();
        lift_dark(&mut shade);
        assert_eq!(shade[0].look, [0.1, 0.15, 0.07, 0.5], "a shaded neighbourhood stays shaded");
    }

    #[test]
    fn greenness_of_texels() {
        assert_eq!(greenness(&[110, 90, 60, 255]), 0.0, "brown");
        assert_eq!(greenness(&[70, 110, 50, 20]), 0.0, "see-through");
        assert!(greenness(&[70, 110, 50, 255]) > 0.5);
    }
}
