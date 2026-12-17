//! Texture morph at a seamless border (ours, 2026-12-16; owner: "map out the textures at each other's zone edges
//! and make a hybrid of the two over a 10-20 yalm band"). Two zones meeting at a border paint the same ground and rock
//! with different textures, so the handover is a hard line (Batallia Downs / Jugner Forest).
//!
//! 1. The map (`edge_map`): the other zone's surfaces within `width` of the face on its side, by kind (floor: facing
//!    up; rock: the rest), each texture with its area, mean vertex colour and texture scale (uv per yalm).
//! 2. The skin: every one of this zone's ground / rock triangles within `width` of the face on its own side is copied
//!    (cut into pieces of at most 2.5 yalms) and drawn over itself, blended, in the other zone's main texture for its
//!    kind, laid in world space at that texture's own scale, with its mean colour; the copy fades in from nothing
//!    `width` yalms from the face to half at the face. The other zone does the same with ours, so at the face both
//!    sides are the same half-and-half mix: the textures meet without a line, and each zone's own look returns over
//!    the band. Our own surfaces under it: no ghost rock where the two zones' rocks stand apart.
//! 3. Props (trees, banners) cut by a border plane are not drawn: a tree sliced in half, or a banner standing on the
//!    other zone's ground where ours lies lower, read as errors; a missing one doesn't.

use glam::{Mat4, Vec3};
use serde::Deserialize;

use super::seamless::{borders, Border};
use crate::dat::zone::{Model, Mmb, Texture, Vertex, ZoneScene};

/// borders.json `morph`.
#[derive(Clone, Debug, Deserialize)]
pub struct Morph {
    /// Yalms each side of the face over which the other zone's textures fade in (the band is twice this).
    #[serde(default = "ten")]
    pub width: f32,
    /// The skin's strength at the face (0.5: an even mix there).
    #[serde(default = "half")]
    pub at_face: f32,
    /// Hide this zone's props (meshes under `prop_size` yalms across) that a border plane would cut.
    #[serde(default)]
    pub props: bool,
    #[serde(default = "prop_size")]
    pub prop_size: f32,
    /// Ours (v3): both zones fade into one shared surface at the face instead of into each other's textures, so at
    /// the face they draw the same pixels: one texture laid in the frame zone's frame (the same place in both), one
    /// colour field (both zones' baked colours, mixed, measured offline by `common_survey`).
    #[serde(default)]
    pub common: Option<Common>,
}

/// The shared surface of a morph (Morph::common): grid (rows along, columns across) in `zone`'s frame at the face.
#[derive(Clone, Debug, Deserialize)]
pub struct Common {
    pub zone: u16,
    pub origin: [f32; 3],
    pub along: [f32; 3],
    pub step: f32,
    pub start: [f32; 2],
    pub na: usize,
    pub ns: usize,
    /// BGRA (alpha unused), row-major; 0 where neither zone has ground.
    pub c: Vec<u32>,
    pub tex_zone: u16,
    pub tex: String,
    pub per: f32,
    /// One colour each for ground and rock (BGRA): both zones' edge colours mixed half and half; used in place of the
    /// grid when present (the grid, measured from above, made blocks on cliffs).
    #[serde(default)]
    pub floor_c: Option<u32>,
    #[serde(default)]
    pub rock_c: Option<u32>,
    /// Ours (geometry morph): each zone's top ground height (y, down) over the grid: `hd` the frame zone's, `ho` the
    /// other's; null where it has none.
    #[serde(default)]
    pub hd: Vec<Option<f32>>,
    #[serde(default)]
    pub ho: Vec<Option<f32>>,
}

impl Common {
    /// A height grid's value under frame point (along, side), bilinear (None if a corner has none).
    fn height(&self, g: &[Option<f32>], a: f32, sd: f32) -> Option<f32> {
        let fi = (a - self.start[0]) / self.step;
        let fj = (sd - self.start[1]) / self.step;
        let (i0, j0) = (fi.floor(), fj.floor());
        if i0 < 0.0 || j0 < 0.0 || i0 + 1.0 >= self.na as f32 || j0 + 1.0 >= self.ns as f32 {
            return None;
        }
        let (i0, j0) = (i0 as usize, j0 as usize);
        let (ti, tj) = (fi - i0 as f32, fj - j0 as f32);
        let at = |i: usize, j: usize| *g.get(i * self.ns + j)?;
        let (a00, a10, a01, a11) = (at(i0, j0)?, at(i0 + 1, j0)?, at(i0, j0 + 1)?, at(i0 + 1, j0 + 1)?);
        Some((a00 * (1.0 - ti) + a10 * ti) * (1.0 - tj) + (a01 * (1.0 - ti) + a11 * ti) * tj)
    }

    /// The mixed colour under frame point (along, side), bilinear over the cells that have one.
    fn colour(&self, a: f32, sd: f32) -> Option<[f32; 4]> {
        let fi = (a - self.start[0]) / self.step;
        let fj = (sd - self.start[1]) / self.step;
        let (i0, j0) = (fi.floor(), fj.floor());
        let (ti, tj) = (fi - i0, fj - j0);
        let (mut acc, mut wsum) = ([0f32; 4], 0f32);
        for (di, dj, w) in [(0, 0, (1.0 - ti) * (1.0 - tj)), (1, 0, ti * (1.0 - tj)), (0, 1, (1.0 - ti) * tj), (1, 1, ti * tj)] {
            let (i, j) = (i0 as i64 + di, j0 as i64 + dj);
            if i < 0 || j < 0 || i >= self.na as i64 || j >= self.ns as i64 {
                continue;
            }
            let c = self.c[i as usize * self.ns + j as usize];
            if c == 0 {
                continue;
            }
            for (k, b) in c.to_le_bytes().iter().enumerate() {
                acc[k] += *b as f32 * w;
            }
            wsum += w;
        }
        (wsum > 1e-4).then(|| acc.map(|x| x / wsum))
    }
}

fn ten() -> f32 {
    10.0
}
fn half() -> f32 {
    0.5
}
fn yes() -> bool {
    true
}
fn prop_size() -> f32 {
    24.0
}

/// One texture of a zone's edge.
#[derive(Clone, Debug)]
pub struct EdgeTex {
    pub name: String,
    pub floor: bool,
    pub area: f32,
    /// BGRA mean vertex colour.
    pub color: [f32; 4],
    /// Texture units per yalm.
    pub per: f32,
    pub blending: u16,
    /// The part of the texture its uvs use, (start, length) in u and in v: most zone ground textures are atlases (rock
    /// in one band, grass in another), so a surface laid in its own frame keeps to the band its kind uses. (0, 1) where
    /// the whole texture is used (a tiling one).
    pub win: [[f32; 2]; 2],
}

/// The shortest circular window over 64 bins holding 90% of the mass: (start, length), (0, 1) if most of it.
fn window(h: &[f64; 64]) -> [f32; 2] {
    let total: f64 = h.iter().sum();
    if total <= 0.0 {
        return [0.0, 1.0];
    }
    let mut best = (0usize, 64usize);
    for st in 0..64 {
        let mut acc = 0.0;
        for len in 1..=64 {
            acc += h[(st + len - 1) % 64];
            if acc >= 0.9 * total {
                if len < best.1 {
                    best = (st, len);
                }
                break;
            }
        }
    }
    if best.1 >= 58 { [0.0, 1.0] } else { [best.0 as f32 / 64.0, best.1 as f32 / 64.0] }
}

/// `x` (texture units) kept inside `w` (start, length), mirrored back and forth at its ends (no jumps).
/// Folded by `xc` (the triangle's centre), so a whole triangle is mirrored one way (a triangle over a fold, its corners
/// folded each on its own, came out squashed: small squares and streaks). Its corners may reach `margin` past the
/// window's ends, so the window is narrowed by that much.
pub fn in_window(x: f32, xc: f32, w: [f32; 2], margin: f32) -> f32 {
    if w[1] >= 0.999 {
        return x;
    }
    let m = margin.min(w[1] * 0.25);
    let (st, l) = (w[0] + m, w[1] - 2.0 * m);
    let k = (xc / (2.0 * l)).floor() * 2.0 * l;
    let (x0, c0) = (x - k, xc - k);
    if c0 > l { st + (2.0 * l - x0) } else { st + x0 }
}

fn up(n: Vec3) -> bool {
    // y points down: an up-facing surface has a normal with y < 0.
    n.y < -0.7
}

/// The drawn triangles of `scene` (world coordinates), with their mesh's size, model, placement index.
fn each_tri(scene: &ZoneScene, f: impl FnMut(usize, f32, &Model, [Vertex; 3], [Vec3; 3])) {
    each_tri_lod(scene, false, f)
}

/// each_tri; with `no_lod`, placements that have level-of-detail siblings are left out (a copy of one level fights
/// the level drawn at a distance).
fn each_tri_lod(scene: &ZoneScene, no_lod: bool, mut f: impl FnMut(usize, f32, &Model, [Vertex; 3], [Vec3; 3])) {
    let by_name: std::collections::HashMap<&str, usize> =
        scene.meshes.iter().enumerate().map(|(i, m)| (m.name.as_str(), i)).collect();
    for (pi, p) in scene.placements.iter().enumerate() {
        if !p.drawn() || p.world {
            continue;
        }
        let names = p.lod_names(|n| by_name.contains_key(n));
        if no_lod && (names[0] != names[2] || names[1] != names[2]) {
            continue;
        }
        let Some(&mi) = by_name.get(names[2].as_ref()) else { continue };
        let mesh = &scene.meshes[mi];
        let m = Mat4::from_cols_array_2d(&p.matrix());
        let k = m.x_axis.truncate().length().max(m.y_axis.truncate().length()).max(m.z_axis.truncate().length());
        let size = (Vec3::from(mesh.max) - Vec3::from(mesh.min)).length() * k;
        for model in &mesh.models {
            if model.blending & 0x8000 != 0 || p.name.starts_with('_') {
                continue;
            }
            let idx = if model.strip { strip_list(&model.indices) } else { model.indices.clone() };
            for t in idx.chunks_exact(3) {
                let Some(v) = (|| Some([*model.vertices.get(t[0] as usize)?, *model.vertices.get(t[1] as usize)?, *model.vertices.get(t[2] as usize)?]))() else {
                    continue;
                };
                let w = v.map(|v| m.transform_point3(Vec3::from(v.pos)));
                f(pi, size, model, v, w);
            }
        }
    }
}

fn strip_list(s: &[u16]) -> Vec<u16> {
    let mut out = Vec::new();
    for i in 2..s.len() {
        let (a, b, c) = (s[i - 2], s[i - 1], s[i]);
        if a == b || b == c || a == c {
            continue;
        }
        if i % 2 == 0 { out.extend([a, b, c]) } else { out.extend([b, a, c]) }
    }
    out
}

fn tri_normal(w: &[Vec3; 3]) -> Vec3 {
    // Winding varies; the kind only needs |up|.
    let n = (w[1] - w[0]).cross(w[2] - w[0]).normalize_or_zero();
    if n.y > 0.0 { -n } else { n }
}

/// `zone`'s edge at `b` (its side, within `width` of the face): textures by kind, largest first.
pub fn edge_map(b: &Border, zone: u16, scene: &ZoneScene, width: f32, prop: f32) -> Vec<EdgeTex> {
    let Some((n, pf)) = b.face(zone) else { return Vec::new() };
    let mut acc: std::collections::HashMap<(String, bool), (f32, [f64; 4], f64, f64, u16)> = Default::default();
    let mut hist: std::collections::HashMap<(String, bool), [[f64; 64]; 2]> = Default::default();
    each_tri(scene, |_, size, model, v, w| {
        if size < prop {
            return;
        }
        let c = (w[0] + w[1] + w[2]) / 3.0;
        let s = (c - pf).dot(n);
        // Its own side, within the band (and not far off sideways).
        if !(-width..=0.5).contains(&s) || ((c - pf) - n * s).length() > 80.0 {
            return;
        }
        let area = (w[1] - w[0]).cross(w[2] - w[0]).length() * 0.5;
        if area < 1e-4 {
            return;
        }
        let fl = up(tri_normal(&w));
        {
            let h = hist.entry((model.texture.clone(), fl)).or_insert([[0.0; 64]; 2]);
            for k in 0..2 {
                let m = (v[0].uv[k] + v[1].uv[k] + v[2].uv[k]) / 3.0;
                h[k][((m.rem_euclid(1.0) * 64.0) as usize).min(63)] += area as f64;
            }
        }
        let e = acc.entry((model.texture.clone(), fl)).or_insert((0.0, [0.0; 4], 0.0, 0.0, model.blending));
        e.0 += area;
        for vv in &v {
            for (i, ch) in vv.color.to_le_bytes().iter().enumerate() {
                e.1[i] += *ch as f64 * area as f64 / 3.0;
            }
        }
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let dp = (w[i] - w[j]).length();
            let du = ((v[i].uv[0] - v[j].uv[0]).powi(2) + (v[i].uv[1] - v[j].uv[1]).powi(2)).sqrt();
            if dp > 0.05 {
                e.2 += (du as f64) * dp as f64;
                e.3 += (dp * dp) as f64;
            }
        }
    });
    let mut out: Vec<EdgeTex> = acc
        .into_iter()
        .map(|((name, floor), (area, col, du, dp, blending))| EdgeTex {
            win: hist.get(&(name.clone(), floor)).map_or([[0.0, 1.0]; 2], |h| [window(&h[0]), window(&h[1])]),
            name,
            floor,
            area,
            color: col.map(|c| (c / area.max(1e-6) as f64) as f32),
            per: if dp > 0.0 { (du / dp) as f32 } else { 0.25 },
            blending,
        })
        .collect();
    out.sort_by(|a, b| b.area.partial_cmp(&a.area).unwrap());
    out
}

fn load_other(zone: u16) -> Option<ZoneScene> {
    let cfg = crate::config::Config::load();
    let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).ok()?;
    let keys =
        crate::dat::zone::Keys::from_ffximain(&std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).ok()?).ok()?;
    let mut sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(zone as u32)).ok()?).ok()?;
    super::seamless::dress(zone, &mut sc);
    Some(sc)
}

/// The other zone's edge map and its textures, once per (border, zone).
fn other_edge(bi: usize, b: &Border, other: u16, mo: &Morph) -> Option<(Vec<EdgeTex>, Vec<Texture>)> {
    type Val = Option<(Vec<EdgeTex>, Vec<Texture>)>;
    static CACHE: std::sync::Mutex<Vec<((usize, u16), Val)>> = std::sync::Mutex::new(Vec::new());
    if let Some((_, v)) = CACHE.lock().unwrap().iter().find(|(k, _)| *k == (bi, other)) {
        return v.clone();
    }
    let got = load_other(other).map(|sc| {
        let mut map = edge_map(b, other, &sc, mo.width, 0.0);
        let total: f32 = map.iter().map(|e| e.area).sum::<f32>().max(1e-6);
        map.retain(|e| e.area / total > 0.08);
        let texs = map.iter().filter_map(|e| sc.textures.iter().find(|t| t.name == e.name).cloned()).collect();
        (map, texs)
    });
    if got.is_none() {
        log::warn!("seam morph: zone {other} not readable");
    }
    CACHE.lock().unwrap().push(((bi, other), got.clone()));
    got
}

/// One line per texture: for the log and the map tool.
pub fn describe(zone: u16, map: &[EdgeTex]) -> String {
    let total: f32 = map.iter().map(|e| e.area).sum::<f32>().max(1e-6);
    let mut s = String::new();
    for e in map.iter().take(8) {
        let [b, g, r, a] = e.color;
        s += &format!(
            "  zone {zone} {} {:<16} {:5.1}%  colour {:.0},{:.0},{:.0},{:.0}  {:.3} uv/yalm\n",
            if e.floor { "floor" } else { "rock " },
            e.name.trim(),
            100.0 * e.area / total,
            r,
            g,
            b,
            a,
            e.per
        );
    }
    s
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Lays the skins and hides cut props for every morphing border of `zone` (after its dressing).
pub fn morph(zone: u16, scene: &mut ZoneScene) {
    if std::env::var_os("FFXI_NO_MORPH").is_some() {
        return;
    }
    for (bi, b) in borders().iter().enumerate() {
        let Some(mo) = &b.morph else { continue };
        let Some((other, _)) = b.from(zone) else { continue };
        let (Some((n, pf)), Some(cut), Some(ocut)) = (b.face(zone), b.cut(zone), b.cut(other)) else { continue };
        let Some((omap, otex)) = other_edge(bi, b, other, mo) else { continue };
        log::info!("seam morph {}: zone {other}'s edge\n{}", b.name, describe(other, &omap));
        let pick = |floor: bool| omap.iter().find(|e| e.floor == floor).or_else(|| omap.first()).cloned();
        let (Some(of), Some(or)) = (pick(true), pick(false)) else { continue };
        let _ = ocut;
        // Props a border plane cuts: as the zone you are in (past the face + margin) and as the zone across
        // (past the face + across margin).
        let planes = [if b.union { f32::INFINITY } else { cut.margin }, cut.across_margin];
        let by_name: std::collections::HashMap<String, usize> =
            scene.meshes.iter().enumerate().map(|(i, m)| (m.name.clone(), i)).collect();
        if mo.props {
            let mut hidden = 0;
            for p in scene.placements.iter_mut() {
                if !p.drawn() {
                    continue;
                }
                let names = p.lod_names(|n| by_name.contains_key(n));
                let Some(&mi) = by_name.get(names[2].as_ref()) else { continue };
                let mesh = &scene.meshes[mi];
                let m = Mat4::from_cols_array_2d(&p.matrix());
                let k =
                    m.x_axis.truncate().length().max(m.y_axis.truncate().length()).max(m.z_axis.truncate().length());
                let r = (Vec3::from(mesh.max) - Vec3::from(mesh.min)).length() * k * 0.5;
                if r * 2.0 >= mo.prop_size {
                    continue;
                }
                let c = m.transform_point3((Vec3::from(mesh.min) + Vec3::from(mesh.max)) * 0.5);
                let s = (c - pf).dot(n);
                if ((c - pf) - n * s).length() > 120.0 {
                    continue;
                }
                if planes.iter().any(|pl| pl.is_finite() && (s - pl).abs() < r) {
                    p.id = 0xffff_ff01;
                    hidden += 1;
                }
            }
            log::info!("seam morph {}: zone {zone}: {hidden} prop(s) cut by the border not drawn", b.name);
        }
        // The other zone's two textures into this scene.
        let mut tname = |e: &EdgeTex| {
            let nm = format!("morph {other} {}", e.name.trim());
            if !scene.textures.iter().any(|t| t.name == nm) {
                if let Some(t) = otex.iter().find(|t| t.name == e.name).cloned() {
                    scene.textures.push(opaque(t, nm.clone()));
                }
            }
            nm
        };
        let (nf, nr) = (tname(&of), tname(&or));
        // This zone's ground / rock in the band, cut small, as skins.
        let w = mo.width;
        let lists_of: Vec<Vec<u32>> = {
            let mut v = vec![Vec::new(); scene.placements.len()];
            for (k, l) in &scene.camera_lists {
                for &i in l {
                    if let Some(x) = v.get_mut(i as usize) {
                        x.push(*k);
                    }
                }
            }
            v
        };
        // Our own edge's colours: the skin keeps each corner's own baked shading, tinted by the other zone's mean
        // colour over ours for that kind (v1 painted one flat colour: its triangles showed as patches).
        let zmap = edge_map(b, zone, scene, mo.width, 0.0);
        // Our ground and rock: the textures that make up most of our edge (props' textures are a few percent).
        let ztotal: f32 = zmap.iter().map(|e| e.area).sum::<f32>().max(1e-6);
        // Every texture of the large meshes (ground and rock pieces, not props) at the edge: a second rock texture
        // under 8% of the edge (Jugner's jag_w01c) was left out, and its rock kept the line in bands.
        let terrain: std::collections::HashSet<String> = {
            let mut t: std::collections::HashSet<String> =
                edge_map(b, zone, scene, mo.width + 5.0, mo.prop_size).into_iter().map(|e| e.name).collect();
            t.extend(zmap.iter().filter(|e| e.area / ztotal > 0.08).map(|e| e.name.clone()));
            t
        };
        log::info!("seam morph {}: zone {zone}'s ground / rock textures {:?}", b.name, terrain);
        let ratio = |floor: bool| -> [f32; 3] {
            let mz = zmap.iter().find(|e| e.floor == floor).or_else(|| zmap.first()).map(|e| e.color);
            let mo_ = if floor { of.color } else { or.color };
            match mz {
                Some(z) => std::array::from_fn(|i| (mo_[i] / z[i].max(1.0)).clamp(0.6, 1.6)),
                None => [1.0; 3],
            }
        };
        let (rf, rr) = (ratio(true), ratio(false));
        // v3: the shared surface (its texture into this scene; the frame from this zone's coordinates).
        let common = mo.common.as_ref().and_then(|c| {
            let (tex, bl) = borrow_tex(c.tex_zone, &c.tex, scene, zone)?;
            let nm = format!("common {} {}", c.tex_zone, tex.name.trim());
            if !scene.textures.iter().any(|t| t.name == nm) {
                scene.textures.push(opaque(tex, nm.clone()));
            }
            let to_frame = if zone == c.zone { Mat4::IDENTITY } else { b.from(zone)?.1 };
            Some((c, nm, bl, to_frame))
        });
        // The common texture's windows for ground and for rock, from the zone it comes from.
        let wins: [[[f32; 2]; 2]; 2] = match &common {
            Some((c, ..)) if std::env::var_os("FFXI_NO_WIN").is_none() => {
                let tm = if other == c.tex_zone { omap.clone() } else { edge_map(b, zone, scene, mo.width, 0.0) };
                let of_kind = |fl: bool| {
                    tm.iter()
                        .filter(|e| e.name.trim() == c.tex.trim())
                        .find(|e| e.floor == fl)
                        .or_else(|| tm.iter().find(|e| e.name.trim() == c.tex.trim()))
                        .map_or([[0.0, 1.0]; 2], |e| e.win)
                };
                let w = [of_kind(true), of_kind(false)];
                log::info!("seam morph {}: zone {zone}: {} windows ground u {:?} v {:?}, rock u {:?} v {:?}", b.name, c.tex.trim(), w[0][0], w[0][1], w[1][0], w[1][1]);
                w
            }
            _ => [[[0.0, 1.0]; 2]; 2],
        };
        let own_cut = b.own_cut(zone);
        if std::env::var_os("FFXI_MORPH_LOD").is_some() {
            let by: std::collections::HashSet<&str> = scene.meshes.iter().map(|m| m.name.as_str()).collect();
            let near = scene.placements.iter().filter(|p| p.drawn() && (Vec3::from(p.translate) - pf).length() < 150.0);
            let (mut with, mut without) = (0, 0);
            for p in near {
                let ns = p.lod_names(|x| by.contains(x));
                if ns[0] != ns[2] || ns[1] != ns[2] { with += 1 } else { without += 1 }
            }
            log::info!("seam morph lod: zone {zone}: {with} placements near with levels of detail, {without} without");
        }
        // Geometry morph (owner: "morph the two"): within `width` of the face, this zone's ground and rock bend
        // toward the mean of both zones' top surfaces, fully at the face, so both zones' surfaces meet at one height
        // there (no step, no crease); its placements there are copied with the placement baked in (meshes are
        // shared) and the originals hidden. Collision is the zone's own (its MZB): under a yalm or two near the face.
        if let Some(cm) = mo.common.as_ref().filter(|c| !c.hd.is_empty() && !c.ho.is_empty() && std::env::var_os("FFXI_NO_GEO").is_none()) {
            let to_frame = if zone == cm.zone { Mat4::IDENTITY } else { b.from(zone).map(|x| x.1).unwrap_or(Mat4::IDENTITY) };
            let from_frame = to_frame.inverse();
            let (own_g, oth_g) = if zone == cm.zone { (&cm.hd, &cm.ho) } else { (&cm.ho, &cm.hd) };
            // Cut triangles near the band to this many yalms before bending (FFXI_GEO_CUT; 0 = no cutting: cut
            // triangles meet uncut neighbours in T-junctions, small steps once bent).
            let geo_cut: f32 = std::env::var("FFXI_GEO_CUT").ok().and_then(|v| v.parse().ok()).unwrap_or(f32::MAX);
            // One smooth correction (y to add) over the grid: half the gap to the other zone's surface, clamped to 6,
            // holes filled from the nearest cell, blurred twice: every corner in the band follows it (a rule per
            // corner left some bent and their neighbours not: ledges).
            let delta: Vec<Option<f32>> = {
                let (na, ns) = (cm.na, cm.ns);
                let mut d: Vec<Option<f32>> = (0..na * ns)
                    .map(|k| Some((((own_g.get(k).copied().flatten()?) + oth_g.get(k).copied().flatten()?) * 0.5 - own_g[k]?).clamp(-6.0, 6.0)))
                    .collect();
                let mut q: std::collections::VecDeque<usize> = (0..na * ns).filter(|&k| d[k].is_some()).collect();
                while let Some(k) = q.pop_front() {
                    let (i, j) = (k / ns, k % ns);
                    for (di, dj) in [(0i64, 1i64), (0, -1), (1, 0), (-1, 0)] {
                        let (a, c) = (i as i64 + di, j as i64 + dj);
                        if a < 0 || c < 0 || a >= na as i64 || c >= ns as i64 {
                            continue;
                        }
                        let x = a as usize * ns + c as usize;
                        if d[x].is_none() {
                            d[x] = d[k];
                            q.push_back(x);
                        }
                    }
                }
                for _ in 0..2 {
                    let e = d.clone();
                    for i in 0..na {
                        for j in 0..ns {
                            let (mut acc, mut n_) = (0.0, 0.0);
                            for a in i.saturating_sub(1)..=(i + 1).min(na - 1) {
                                for c in j.saturating_sub(1)..=(j + 1).min(ns - 1) {
                                    if let Some(v) = e[a * ns + c] {
                                        acc += v;
                                        n_ += 1.0;
                                    }
                                }
                            }
                            if n_ > 0.0 {
                                d[i * ns + j] = Some(acc / n_);
                            }
                        }
                    }
                }
                d
            };
            let o = Vec3::from(cm.origin);
            let dd = Vec3::from(cm.along).normalize();
            let sv = Vec3::new(-dd.z, 0.0, dd.x);
            let by_name: std::collections::HashMap<String, usize> =
                scene.meshes.iter().enumerate().map(|(i, m)| (m.name.clone(), i)).collect();
            let mut add_meshes: Vec<Mmb> = Vec::new();
            let mut add_places: Vec<(crate::dat::zone::Placement, Vec<u32>)> = Vec::new();
            let mut hide: Vec<usize> = Vec::new();
            let mut moved = 0usize;
            for (pi, p) in scene.placements.iter().enumerate() {
                if !p.drawn() || p.world || p.name.starts_with('_') || p.name.starts_with("seam_") {
                    continue;
                }
                let names = p.lod_names(|x| by_name.contains_key(x));
                let Some(&hi) = by_name.get(names[2].as_ref()) else { continue };
                if !scene.meshes[hi].models.iter().any(|m| terrain.contains(&m.texture)) {
                    continue;
                }
                let m = Mat4::from_cols_array_2d(&p.matrix());
                // Any corner of its detailed mesh within the band?
                // Any triangle reaching into the band (a big one can span it with no corner inside).
                let near = scene.meshes[hi].models.iter().any(|md| {
                    let idx = if md.strip { strip_list(&md.indices) } else { md.indices.clone() };
                    idx.chunks_exact(3).any(|t3| {
                        let ss: Vec<(f32, f32)> = t3
                            .iter()
                            .filter_map(|&i| md.vertices.get(i as usize))
                            .map(|v| {
                                let q = m.transform_point3(Vec3::from(v.pos));
                                let sd = (q - pf).dot(n);
                                (sd, ((q - pf) - n * sd).length())
                            })
                            .collect();
                        ss.len() == 3
                            && ss.iter().map(|x| x.0).fold(f32::MAX, f32::min) < w
                            && ss.iter().map(|x| x.0).fold(f32::MIN, f32::max) > -w
                            && ss.iter().map(|x| x.1).fold(f32::MAX, f32::min) < 140.0
                    })
                });
                if !near {
                    continue;
                }
                let t_ = Vec3::from(p.translate);
                let single = names[0] == names[2] && names[1] == names[2];
                let last = p.name.chars().last().unwrap_or('0');
                let base = format!("seam_geo{bi}_{pi}_");
                // The detailed level only, at every distance: the skins over it are made from it (a coarser level drawn
                // under them hid them in streaks).
                let _ = single;
                let levels: Vec<(String, String)> = vec![(names[2].to_string(), format!("{base}0"))];
                for (src, dst) in &levels {
                    let Some(&mi) = by_name.get(src) else { continue };
                    let srcm = &scene.meshes[mi];
                    let mut models = Vec::new();
                    let (mut lo, mut hi_) = (Vec3::MAX, Vec3::MIN);
                    for md in &srcm.models {
                        let idx = if md.strip { strip_list(&md.indices) } else { md.indices.clone() };
                        let bend = terrain.contains(&md.texture);
                        // World corners; triangles near the band cut to 2 yalms or less (attributes interpolated).
                        let lerp_v = |x: &Vertex, y: &Vertex, t: f32| -> Vertex {
                            let l3 = |p: [f32; 3], q: [f32; 3]| std::array::from_fn::<f32, 3, _>(|k| p[k] + (q[k] - p[k]) * t);
                            let cx = x.color.to_le_bytes();
                            let cy = y.color.to_le_bytes();
                            let c: [u8; 4] = std::array::from_fn(|k| (cx[k] as f32 + (cy[k] as f32 - cx[k] as f32) * t).round() as u8);
                            Vertex { pos: l3(x.pos, y.pos), normal: l3(x.normal, y.normal), color: u32::from_le_bytes(c), uv: [x.uv[0] + (y.uv[0] - x.uv[0]) * t, x.uv[1] + (y.uv[1] - x.uv[1]) * t], delta: x.delta }
                        };
                        let mut tris: Vec<[Vertex; 3]> = Vec::new();
                        for t3 in idx.chunks_exact(3) {
                            let Some(v) = (|| Some([*md.vertices.get(t3[0] as usize)?, *md.vertices.get(t3[1] as usize)?, *md.vertices.get(t3[2] as usize)?]))() else { continue };
                            let mut wv = v.map(|x| { let mut y = x; y.pos = m.transform_point3(Vec3::from(x.pos)).to_array(); y.normal = m.transform_vector3(Vec3::from(x.normal)).normalize_or_zero().to_array(); y });
                            // A mirrored placement's triangles turn round when baked: keep them facing out.
                            if m.determinant() < 0.0 {
                                wv.swap(1, 2);
                            }
                            let near_band = |t: &[Vertex; 3]| {
                                let ss = t.map(|x| (Vec3::from(x.pos) - pf).dot(n));
                                let (mn, mx) = (ss.iter().cloned().fold(f32::MAX, f32::min), ss.iter().cloned().fold(f32::MIN, f32::max));
                                mx > -w && mn < w
                            };
                            let mut stack = vec![wv];
                            while let Some(t) = stack.pop() {
                                let l = [0, 1, 2].map(|i| (Vec3::from(t[i].pos) - Vec3::from(t[(i + 1) % 3].pos)).length());
                                let (i, mxl) = l.iter().enumerate().fold((0, 0.0f32), |a, (i, &x)| if x > a.1 { (i, x) } else { a });
                                if bend && mxl > geo_cut && near_band(&t) && tris.len() + stack.len() < 60_000 {
                                    let (a, bq, cq) = (t[i], t[(i + 1) % 3], t[(i + 2) % 3]);
                                    let mid = lerp_v(&a, &bq, 0.5);
                                    stack.push([a, mid, cq]);
                                    stack.push([mid, bq, cq]);
                                } else {
                                    tris.push(t);
                                }
                            }
                        }
                        // Bend each corner, then back to the placement's frame (translation only).
                        let mut verts: Vec<Vertex> = Vec::with_capacity(tris.len() * 3);
                        for t in &tris {
                            for x in t {
                                let mut q = Vec3::from(x.pos);
                                let sdist = (q - pf).dot(n);
                                if bend && sdist.abs() < w {
                                    let qf = to_frame.transform_point3(q);
                                    let (fa, fs) = ((qf - o).dot(dd), (qf - o).dot(sv));
                                    if let Some(dy) = cm.height(&delta, fa, fs) {
                                        let wgt = smooth(1.0 - sdist.abs() / w);
                                        let mut qf2 = qf;
                                        qf2.y = qf.y + wgt * dy;
                                        q = from_frame.transform_point3(qf2);
                                        moved += 1;
                                    }
                                }
                                let mut y = *x;
                                y.pos = (q - t_).to_array();
                                lo = lo.min(q - t_);
                                hi_ = hi_.max(q - t_);
                                verts.push(y);
                            }
                        }
                        for chunk in verts.chunks(65_535 - 65_535 % 3) {
                            let indices: Vec<u16> = (0..chunk.len() as u16).collect();
                            models.push(Model { texture: md.texture.clone(), blending: md.blending, vertices: chunk.to_vec(), indices, strip: false });
                        }
                    }
                    let mut mesh = Mmb { name: dst.clone(), min: lo.to_array(), max: hi_.to_array(), models, animated: false, mesh_type: if std::env::var_os("FFXI_GEO_FLAT").is_some() { 0 } else { srcm.mesh_type } };
                    if lo.x > hi_.x {
                        mesh.min = srcm.min;
                        mesh.max = srcm.max;
                    }
                    add_meshes.push(mesh);
                }
                let _ = last;
                let mut np = p.clone();
                np.name = format!("{base}0");
                np.lod = [f32::MAX, f32::MAX];
                np.rotate = [0.0; 3];
                np.scale = [1.0; 3];
                add_places.push((np, lists_of.get(pi).cloned().unwrap_or_default()));
                hide.push(pi);
            }
            for i in hide {
                scene.placements[i].id = 0xffff_ff01;
            }
            scene.meshes.extend(add_meshes);
            for (np, ls) in add_places {
                let i = scene.placements.len() as u32;
                scene.placements.push(np);
                for l in &ls {
                    if let Some(cl) = scene.camera_lists.get_mut(l) {
                        cl.push(i);
                    }
                }
            }
            log::info!("seam morph {}: zone {zone}: {moved} corners bent toward the shared surface", b.name);
        }
        // The camera lists again (the bent copies were added to them).
        let lists_of: Vec<Vec<u32>> = {
            let mut v = vec![Vec::new(); scene.placements.len()];
            for (k, l) in &scene.camera_lists {
                for &i in l {
                    if let Some(x) = v.get_mut(i as usize) {
                        x.push(*k);
                    }
                }
            }
            v
        };
        // Per placement and per level of detail: a skin mesh for each of its levels, placed with the same level
        // distances under sibling names (…h / …m / …l), so the skin drawn is always the level drawn under it.
        let by_name: std::collections::HashMap<String, usize> =
            scene.meshes.iter().enumerate().map(|(i, m)| (m.name.clone(), i)).collect();
        let mut new_meshes: Vec<Mmb> = Vec::new();
        let mut new_places: Vec<(crate::dat::zone::Placement, Vec<u32>)> = Vec::new();
        let mut made = 0;
        let mut force_hi: Vec<usize> = Vec::new();
        // Ground decals in the band (small meshes, every model blended): laid for this zone's ground, they showed as
        // patches over the shared surface. Hidden; the surface covers that ground.
        if common.is_some() && std::env::var_os("FFXI_KEEP_DECALS").is_none() {
            let mut hid = 0;
            for p in scene.placements.iter_mut() {
                if !p.drawn() || p.world || p.name.starts_with("seam_") {
                    continue;
                }
                let names = p.lod_names(|x| by_name.contains_key(x));
                let Some(&mi) = by_name.get(names[2].as_ref()) else { continue };
                let mesh = &scene.meshes[mi];
                if mesh.models.is_empty() || mesh.models.iter().any(|md| md.blending & 0x8000 == 0) {
                    continue;
                }
                let diag = (Vec3::from(mesh.max) - Vec3::from(mesh.min)).length() * p.scale.iter().fold(0.0f32, |a, b| a.max(b.abs()));
                let c = Vec3::from(p.translate);
                let sd = (c - pf).dot(n);
                if diag < mo.prop_size * 1.5 && sd.abs() < w + 2.0 && ((c - pf) - n * sd).length() < 130.0 {
                    p.id = 0xffff_ff01;
                    hid += 1;
                }
            }
            log::info!("seam morph {}: zone {zone}: {hid} ground decals in the band hidden", b.name);
        }
        for (pi, p) in scene.placements.iter().enumerate() {
            if !p.drawn() || p.world || p.name.starts_with('_') || std::env::var_os("FFXI_NO_SKIN").is_some()
                || std::env::var("FFXI_SKIN_ZONE").ok().and_then(|z| z.parse::<u16>().ok()).is_some_and(|z| z != zone)
            {
                continue;
            }
            let names = p.lod_names(|x| by_name.contains_key(x));
            // The detailed level only: the renderer picks a level by its own bounds, which a skin's differ from its
            // source's, so per-level skins chose the coarse level up close (flat slabs). Far off the coarse ground
            // under a detailed skin differs by little.
            let levels: Vec<(char, String)> = vec![(' ', names[2].to_string())];
            let m = Mat4::from_cols_array_2d(&p.matrix());
            let mut any = false;
            let mut per_level: Vec<(char, Vec<(Vertex, Vec3)>, u16)> = Vec::new();
            for (lc, mn) in &levels {
                let Some(&mi) = by_name.get(mn) else { continue };
                let mesh = &scene.meshes[mi];
                let mut out: Vec<(Vertex, Vec3)> = Vec::new();
                let mut blend = 0u16;
                for model in &mesh.models {
                    if model.blending & 0x8000 != 0 || !terrain.contains(&model.texture) {
                        continue;
                    }
                    let idx = if model.strip { strip_list(&model.indices) } else { model.indices.clone() };
                    for t in idx.chunks_exact(3) {
                        let Some(v) = (|| Some([*model.vertices.get(t[0] as usize)?, *model.vertices.get(t[1] as usize)?, *model.vertices.get(t[2] as usize)?]))() else { continue };
                        let wt = v.map(|x| m.transform_point3(Vec3::from(x.pos)));
                        let c = (wt[0] + wt[1] + wt[2]) / 3.0;
                        let sdist = (c - pf).dot(n);
                        let reach = wt.iter().map(|q| (*q - c).length()).fold(0.0, f32::max);
                        if sdist < -w - reach || sdist > planes[0].min(30.0) + 1.0 + reach || ((c - pf) - n * sdist).length() > 120.0 + reach {
                            continue;
                        }
                        let fl = up(tri_normal(&wt));
                        let e = if fl { &of } else { &or };
                        let rt = if fl { rf } else { rr };
                        blend = e.blending;
                        // Drawn as its source is: one-sided unless the source is two-sided (a skin of both faces
                        // showed the backs of rock through the ground: dark slabs).
                        let two = if model.blending & 0x2000 != 0 { 1.0f32 } else { 0.0 };
                        let col = v.map(|x| x.color.to_le_bytes().map(|q| q as f32));
                        // The source's own smooth normals (a flat normal per triangle lit each terrace facet on its
                        // own: plates).
                        let nm = v.map(|x| {
                            let q = m.transform_vector3(Vec3::from(x.normal)).normalize_or_zero();
                            if q == Vec3::ZERO { tri_normal(&wt) } else { q }
                        });
                        let (wt, col, nm) = if m.determinant() < 0.0 {
                            ([wt[0], wt[2], wt[1]], [col[0], col[2], col[1]], [nm[0], nm[2], nm[1]])
                        } else {
                            (wt, col, nm)
                        };
                        let mut stack = vec![[(wt[0], col[0], nm[0]), (wt[1], col[1], nm[1]), (wt[2], col[2], nm[2])]];
                        let mut pieces = Vec::new();
                        while let Some(t) = stack.pop() {
                            let l = [(t[0].0 - t[1].0).length(), (t[1].0 - t[2].0).length(), (t[2].0 - t[0].0).length()];
                            let (i, mx) = l.iter().enumerate().fold((0, 0.0f32), |a, (i, &x)| if x > a.1 { (i, x) } else { a });
                            if mx > 2.5 && pieces.len() + stack.len() < 4000 {
                                let (a, bq, cq) = (t[i], t[(i + 1) % 3], t[(i + 2) % 3]);
                                let mid = ((a.0 + bq.0) * 0.5, std::array::from_fn::<f32, 4, _>(|k| (a.1[k] + bq.1[k]) * 0.5), (a.2 + bq.2).normalize_or_zero());
                                stack.push([a, mid, cq]);
                                stack.push([mid, bq, cq]);
                            } else {
                                pieces.push(t);
                            }
                        }
                        let nn = tri_normal(&wt);
                        for t in pieces {
                            let mid = (t[0].0 + t[1].0 + t[2].0) / 3.0;
                            if own_cut.is_some_and(|o| o.mine_at(mid) == Some(false)) {
                                continue;
                            }
                            // Only on this zone's side (its ground past the face is cut away, a skin left there floated
                            // over the other zone's ground in this zone's shape: plates). Both skins are the same and
                            // opaque at the face, so the yalm of overlap doesn't show.
                            if common.is_some() && (mid - pf).dot(n) > 1.0 && std::env::var_os("FFXI_SKIN_CLIP").is_some() {
                                continue;
                            }
                            let alphas = t.map(|(q, _, _)| mo.at_face * smooth(((q - pf).dot(n) + w) / w));
                            if common.is_none() && alphas.iter().all(|a| *a < 0.004) {
                                continue;
                            }
                            // Fan into the skin's own uvs by its texture's kind (floors x / z, rock by its wider axis).
                            let tex_uv = |q: Vec3| -> [f32; 2] {
                                if fl {
                                    [q.x * e.per, q.z * e.per]
                                } else if nn.x.abs() > nn.z.abs() {
                                    [q.z * e.per, q.y * e.per]
                                } else {
                                    [q.x * e.per, q.y * e.per]
                                }
                            };
                            if let Some((cm, _, _, to_frame)) = &common {
                                // Both sides of the face, the same: opaque at the face, gone `width` off it.
                                let o = Vec3::from(cm.origin);
                                let dd = Vec3::from(cm.along).normalize();
                                let sv = Vec3::new(-dd.z, 0.0, dd.x);
                                // Triplanar: the texture laid from above, along and across, each weighted by how
                                // much the surface faces that way (^4), by each corner's smooth normal; layers drawn
                                // one over another, each at its share of the running total (w_k / sum_{j<=k} w_j).
                                let wts_of = |nv: Vec3| -> [f32; 3] {
                                    let nf_ = to_frame.transform_vector3(nv);
                                    let pw = std::env::var("FFXI_TRI_POW").ok().and_then(|x| x.parse().ok()).unwrap_or(8);
                                    let v = [nf_.y.abs(), nf_.dot(dd).abs(), nf_.dot(sv).abs()].map(|x| x.powi(pw));
                                    let sum = v.iter().sum::<f32>().max(1e-6);
                                    let mut acc = 0.0f32;
                                    v.map(|x| {
                                        let x = x / sum;
                                        let x = if x < 0.02 { 0.0 } else { x };
                                        acc += x;
                                        if x > 0.0 { x / acc } else { 0.0 }
                                    })
                                };
                                let cw = t.map(|(_, _, nv)| wts_of(nv));
                                for pi_ in 0..3 {
                                    if cw.iter().all(|c| c[pi_] <= 0.0) {
                                        continue;
                                    }
                                    for (ci, (q, cc, nv)) in t.iter().enumerate() {
                                        let wk = cw[ci][pi_];
                                        let qf = to_frame.transform_point3(*q);
                                        let (fa, fs) = ((qf - o).dot(dd), (qf - o).dot(sv));
                                        let a = smooth(1.0 - ((*q - pf).dot(n)).abs() / w) * wk;
                                        let uv = match pi_ {
                                            0 => [fa * cm.per, fs * cm.per],
                                            1 => [fs * cm.per, qf.y * cm.per],
                                            _ => [fa * cm.per, qf.y * cm.per],
                                        };
                                        // Ground from above, rock from the sides: each kept to its band of the atlas.
                                        let wk_ = &wins[if pi_ == 0 { 0 } else { 1 }];
                                        let uvc = {
                                            let qc = to_frame.transform_point3((t[0].0 + t[1].0 + t[2].0) / 3.0);
                                            let (ca, cs) = ((qc - o).dot(dd), (qc - o).dot(sv));
                                            match pi_ {
                                                0 => [ca * cm.per, cs * cm.per],
                                                1 => [cs * cm.per, qc.y * cm.per],
                                                _ => [ca * cm.per, qc.y * cm.per],
                                            }
                                        };
                                        // A piece is under 2.5 yalms: its corners within ~1.5 of its centre.
                                        let mg = 1.6 * cm.per;
                                        let uv = [in_window(uv[0], uvc[0], wk_[0], mg), in_window(uv[1], uvc[1], wk_[1], mg)];
                                        let ny = to_frame.transform_vector3(*nv).y.abs();
                                        let c4 = match (cm.floor_c, cm.rock_c) {
                                            (Some(f), Some(r)) => {
                                                let (f, r) = (f.to_le_bytes(), r.to_le_bytes());
                                                let (t0, t1) = (0.45f32, 0.85f32);
                                                let t = smooth((ny - t0) / (t1 - t0));
                                                // The source's own shading kept (its vertex colour over its mean,
                                                // ~128 grey in both zones): one flat colour washed out the crevices.
                                                let sh = if std::env::var_os("FFXI_FLAT_TINT").is_some() {
                                                    1.0
                                                } else {
                                                    // Neutral at the face (each zone's shading differs: a step
                                                    // where the two skins met), its own further in.
                                                    let raw = ((cc[0] + cc[1] + cc[2]) / (3.0 * 128.0)).clamp(0.55, 1.45);
                                                    let k = smooth(((*q - pf).dot(n)).abs() / (0.5 * w));
                                                    1.0 + (raw - 1.0) * k
                                                };
                                                std::array::from_fn(|k| {
                                                    let x = r[k] as f32 + (f[k] as f32 - r[k] as f32) * t;
                                                    if k < 3 { x * sh } else { x }
                                                })
                                            }
                                            _ => cm.colour(fa, fs).unwrap_or(*cc),
                                        };
                                        // FFXI_MORPH_DEBUG: zone colours (frame zone blue, the other red) to see coverage.
                                        let c4 = if std::env::var_os("FFXI_MORPH_DEBUG").is_some() {
                                            if zone == cm.zone { [0.0, 0.0, 255.0, 128.0] } else { [255.0, 0.0, 0.0, 128.0] }
                                        } else {
                                            c4
                                        };
                                        let ch = |k: usize| (c4[k].round().clamp(0.0, 255.0)) as u32;
                                        let al = ((a * 0.5) * 255.0).round().clamp(0.0, 255.0) as u32;
                                        let color = (al << 24) | (ch(2) << 16) | (ch(1) << 8) | ch(0);
                                        out.push((Vertex { pos: q.to_array(), normal: nv.to_array(), color, uv, delta: [1.0, two, pi_ as f32] }, *q));
                                    }
                                }
                                continue;
                            }
                            for ((q, cc, nv), a) in t.iter().zip(alphas) {
                                let ch = |k: usize, r: f32| ((cc[k] * r).round().clamp(0.0, 255.0)) as u32;
                                let (bb, g, r) = (ch(0, rt[0]), ch(1, rt[1]), ch(2, rt[2]));
                                let al = ((a * 0.5) * 255.0).round().clamp(0.0, 255.0) as u32;
                                let color = (al << 24) | (r << 16) | (g << 8) | bb;
                                // Texture by kind: floors and rock are separate meshes below (fl in the uv's w).
                                let _ = fl;
                                out.push((Vertex { pos: q.to_array(), normal: nv.to_array(), color, uv: tex_uv(*q), delta: [if fl { 1.0 } else { 0.0 }, two, 0.0] }, *q));
                            }
                        }
                    }
                }
                if !out.is_empty() {
                    any = true;
                    per_level.push((*lc, out, blend));
                }
            }
            if !any {
                continue;
            }
            // Same level set for every level the placement has (a level with no skin gets an empty mesh).
            let (lo, hi) = per_level.iter().flat_map(|(_, o, _)| o.iter()).fold((Vec3::MAX, Vec3::MIN), |(a, c), (_, q)| (a.min(*q), c.max(*q)));
            // Placed where the source is (its level of detail is chosen by its distance from there: a skin placed at
            // its own middle chose a coarser level than the ground under it, a flat slab over the trees).
            let mid = Vec3::from(p.translate);
            let base = format!("seam_mk{bi}_{pi}_");
            for (lc, out, blend) in &per_level {
                let name = if *lc == ' ' { format!("{base}0") } else { format!("{base}{lc}") };
                let mut models = Vec::new();
                let (cf, cr) = match &common {
                    Some((_, nm, _, _)) => (nm.clone(), nm.clone()),
                    None => (nf.clone(), nr.clone()),
                };
                for (k, two, layer, tn) in [false, true].into_iter().flat_map(|two| (0..3).flat_map(move |l| [(true, two, l), (false, two, l)])).map(|(k, two, l)| (k, two, l, if k { &cf } else { &cr })) {
                    let vs: Vec<Vertex> = out
                        .iter()
                        .filter(|(v, _)| (v.delta[0] > 0.5) == k && (v.delta[1] > 0.5) == two && v.delta[2].round() as usize == layer)
                        .map(|(v, q)| Vertex { pos: (*q - mid).to_array(), delta: [0.0; 3], ..*v })
                        .take(65_535 - 65_535 % 3)
                        .collect();
                    if vs.is_empty() {
                        continue;
                    }
                    made += vs.len() / 3;
                    let indices: Vec<u16> = (0..vs.len() as u16).collect();
                    let bl = common.as_ref().map_or(*blend, |(_, _, bl, _)| *bl);
                    let opaque = std::env::var_os("FFXI_MORPH_OPAQUE").is_some();
                    models.push(Model { texture: tn.to_string(), blending: (bl & 0x0fff) | if opaque { 0 } else { 0x8000 } | if two { 0x2000 } else { 0 }, vertices: vs, indices, strip: false });
                }
                new_meshes.push(Mmb { name, min: (lo - mid).to_array(), max: (hi - mid).to_array(), models, animated: false, mesh_type: 0 });
            }
            force_hi.push(pi);
            let mut np = p.clone();
            np.name = if levels.len() == 1 { format!("{base}0") } else { format!("{base}h") };
            np.translate = mid.to_array();
            np.rotate = [0.0; 3];
            np.scale = [1.0; 3];
            np.id = 0;
            np.lod = [f32::MAX, f32::MAX];
            new_places.push((np, lists_of.get(pi).cloned().unwrap_or_default()));
        }
        scene.meshes.extend(new_meshes);
        // The ground under a skin always draws its detailed level, the one the skin was built from. In game the
        // simpler distance level drew instead past its LOD distance and the two surfaces poked through each other in
        // triangles that came and went as the player moved (owner 12-16: sawtooth patches, jitter). Off with
        // FFXI_SKIN_LOD=1.
        if std::env::var_os("FFXI_SKIN_LOD").is_none() {
            for &i in &force_hi {
                scene.placements[i].lod = [f32::MAX, f32::MAX];
            }
            log::info!("seam morph {}: zone {zone}: {} skinned placements held at their detailed level", b.name, force_hi.len());
        }
        for (np, ls) in new_places {
            let i = scene.placements.len() as u32;
            scene.placements.push(np);
            for l in &ls {
                if let Some(cl) = scene.camera_lists.get_mut(l) {
                    cl.push(i);
                }
            }
        }
        if std::env::var_os("FFXI_ONLY_SKIN").is_some() {
            for p in scene.placements.iter_mut().filter(|p| !p.name.starts_with("seam_mk")) {
                p.id = 0xffff_ff01;
            }
        }
        log::info!("seam morph {}: zone {zone}: {made} skin triangles in zone {other}'s textures ({} / {})", b.name, of.name.trim(), or.name.trim());
    }
}

/// A threshold skin over a border (borders.json `veil`, owner 2026-12-16: "like the strip over Windurst's line"): one
/// surface laid over both zones' ground and rock across the face, the same in both zones' copies (made in the
/// `zone` frame and carried by the border's transform), in one texture laid in that frame, so whichever zone is drawn
/// at the line it lies under the same skin. Heights and colours are measured offline (`veil_survey`): the top of both
/// zones' drawn ground there, where they agree within `agree`, and their vertex colours mixed half and half. Drawn
/// blended (on top, by the depth bias) and fading into each zone's own ground over its last `fade` yalms.
#[derive(Clone, Debug, Deserialize)]
pub struct Veil {
    /// The frame's zone: `origin`, `along` (out of it over the border) and the grid are in its coordinates.
    pub zone: u16,
    pub origin: [f32; 3],
    pub along: [f32; 3],
    pub step: f32,
    /// First cell's (along, side).
    pub start: [f32; 2],
    /// Rows along, columns across: height (y, down) or null; colour BGRA as u32 or 0.
    pub h: Vec<Vec<Option<f32>>>,
    pub c: Vec<Vec<u32>>,
    /// The texture: zone `tex_zone`'s texture named `tex`, at `per` units a yalm.
    pub tex_zone: u16,
    pub tex: String,
    pub per: f32,
    #[serde(default = "three")]
    pub fade: f32,
}

fn three() -> f32 {
    3.0
}

/// The veil's mesh for `zone` (its coordinates): (positions, colours with alpha, uvs, normals) per triangle corner.
fn veil_mesh(b: &Border, v: &Veil, zone: u16) -> Option<Vec<(Vec3, u32, [f32; 2], Vec3)>> {
    let m = if zone == v.zone { Mat4::IDENTITY } else { b.from(v.zone)?.1 };
    let o = Vec3::from(v.origin);
    let dd = Vec3::from(v.along).normalize();
    let sv = Vec3::new(-dd.z, 0.0, dd.x);
    let (na, ns) = (v.h.len(), v.h.first()?.len());
    // Steps to the nearest cell without a height (or the grid's edge): the fade.
    let mut dist = vec![vec![u32::MAX; ns]; na];
    let mut q = std::collections::VecDeque::new();
    for i in 0..na {
        for j in 0..ns {
            if v.h[i][j].is_none() {
                dist[i][j] = 0;
                q.push_back((i, j));
            } else if i == 0 || j == 0 || i + 1 == na || j + 1 == ns {
                dist[i][j] = 1;
                q.push_back((i, j));
            }
        }
    }
    while let Some((i, j)) = q.pop_front() {
        let d = dist[i][j] + 1;
        for (di, dj) in [(0i32, 1i32), (0, -1), (1, 0), (-1, 0)] {
            let (a, c) = (i as i32 + di, j as i32 + dj);
            if a < 0 || c < 0 || a >= na as i32 || c >= ns as i32 {
                continue;
            }
            let (a, c) = (a as usize, c as usize);
            if dist[a][c] > d {
                dist[a][c] = d;
                q.push_back((a, c));
            }
        }
    }
    let fade_steps = (v.fade / v.step).max(1.0);
    let pt = |i: usize, j: usize| -> Option<(Vec3, f32, f32, f32)> {
        let y = v.h[i][j]?;
        let (t, s) = (v.start[0] + i as f32 * v.step, v.start[1] + j as f32 * v.step);
        let mut p = o + dd * t + sv * s;
        p.y = y;
        let a = smooth((dist[i][j] as f32 - 1.0) / fade_steps);
        Some((p, a, t, s))
    };
    let mut out = Vec::new();
    for i in 0..na - 1 {
        for j in 0..ns - 1 {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let Some(pp) = c.iter().map(|&(a, b2)| pt(a, b2).map(|x| (x, v.c[a][b2]))).collect::<Option<Vec<_>>>() else { continue };
            if pp.iter().all(|((_, a, _, _), _)| *a < 0.004) {
                continue;
            }
            let pos: Vec<Vec3> = pp.iter().map(|((p, ..), _)| *p).collect();
            let n0 = (pos[2] - pos[0]).cross(pos[1] - pos[0]).normalize_or_zero();
            let n0 = if n0.y > 0.0 { -n0 } else { n0 };
            for tri in [[0, 1, 2], [0, 2, 3]] {
                for k in tri {
                    let ((p, a, t, s), col) = pp[k];
                    let al = ((a * 0.5) * 255.0).round().clamp(0.0, 255.0) as u32;
                    let col = (col & 0x00ff_ffff) | (al << 24);
                    out.push((m.transform_point3(p), col, [t * v.per, s * v.per], m.transform_vector3(n0)));
                }
            }
        }
    }
    Some(out)
}

/// The texture with its alpha made full: a skin's strength is its vertex alpha alone (the texture's own alpha,
/// patterned in bands on Jugner's rock, laid streaks across the cliffs).
fn opaque(t: Texture, name: String) -> Texture {
    let mut rgba = t.rgba().to_vec();
    for px in rgba.chunks_exact_mut(4) {
        px[3] = 255;
    }
    Texture::new(name, t.format, t.width, t.height, rgba)
}

/// Another zone's mesh model's texture and blending (once per key).
fn borrow_tex(zone: u16, name: &str, own: &ZoneScene, own_zone: u16) -> Option<(Texture, u16)> {
    let find = |sc: &ZoneScene| -> Option<(Texture, u16)> {
        let t = sc.textures.iter().find(|t| t.name.trim() == name.trim())?.clone();
        let bl = sc.meshes.iter().flat_map(|m| m.models.iter()).find(|m| m.texture == t.name).map_or(0, |m| m.blending);
        Some((t, bl))
    };
    if zone == own_zone {
        return find(own);
    }
    type Key = (u16, String);
    static CACHE: std::sync::Mutex<Vec<(Key, Option<(Texture, u16)>)>> = std::sync::Mutex::new(Vec::new());
    let key = (zone, name.to_string());
    if let Some((_, v)) = CACHE.lock().unwrap().iter().find(|(k, _)| *k == key) {
        return v.clone();
    }
    let got = load_other(zone).and_then(|sc| find(&sc));
    CACHE.lock().unwrap().push((key, got.clone()));
    got
}

/// Lays every border's veil in `zone`'s scene.
pub fn veils(zone: u16, scene: &mut ZoneScene) {
    if std::env::var_os("FFXI_NO_VEIL").is_some() {
        return;
    }
    for (bi, b) in borders().iter().enumerate() {
        let Some(v) = &b.veil else { continue };
        if b.from(zone).is_none() {
            continue;
        }
        let Some(tris) = veil_mesh(b, v, zone) else { continue };
        let Some((mut tex, blending)) = borrow_tex(v.tex_zone, &v.tex, scene, zone) else {
            log::warn!("seam veil {}: no texture {} of zone {}", b.name, v.tex, v.tex_zone);
            continue;
        };
        let tname = format!("veil {} {}", v.tex_zone, tex.name.trim());
        if !scene.textures.iter().any(|t| t.name == tname) {
            tex.name = tname.clone();
            scene.textures.push(tex);
        }
        // The placement it copies (lights, area, lists): the zone's nearest drawn one to the veil's middle.
        let (lo, hi) = tris.iter().fold((Vec3::MAX, Vec3::MIN), |(a, c), (p, ..)| (a.min(*p), c.max(*p)));
        let mid = (lo + hi) * 0.5;
        let Some(li) = scene
            .placements
            .iter()
            .enumerate()
            .filter(|(_, p)| p.drawn() && !p.world)
            .min_by(|(_, a), (_, c)| {
                let d = |p: &crate::dat::zone::Placement| (Vec3::from(p.translate) - mid).length();
                d(a).partial_cmp(&d(c)).unwrap()
            })
            .map(|(i, _)| i)
        else {
            continue;
        };
        let lists: Vec<u32> = scene.camera_lists.iter().filter(|(_, l)| l.contains(&(li as u32))).map(|(k, _)| *k).collect();
        for (ci, chunk) in tris.chunks(60_000).enumerate() {
            let (lo, hi) = chunk.iter().fold((Vec3::MAX, Vec3::MIN), |(a, c), (p, ..)| (a.min(*p), c.max(*p)));
            let mid = (lo + hi) * 0.5;
            let vertices: Vec<Vertex> = chunk
                .iter()
                .map(|(p, col, uv, n)| Vertex { pos: (*p - mid).to_array(), normal: n.to_array(), color: *col, uv: *uv, delta: [0.0; 3] })
                .collect();
            let indices: Vec<u16> = (0..vertices.len() as u16).collect();
            let name = format!("seam_veil{bi}_{ci}");
            scene.meshes.push(Mmb {
                name: name.clone(),
                min: (lo - mid).to_array(),
                max: (hi - mid).to_array(),
                models: vec![Model { texture: tname.clone(), blending: (blending & 0x0fff) | 0x8000 | 0x2000, vertices, indices, strip: false }],
                animated: false,
                mesh_type: 0,
            });
            let mut p = scene.placements[li].clone();
            p.name = name;
            p.translate = mid.to_array();
            p.rotate = [0.0; 3];
            p.scale = [1.0; 3];
            p.id = 0;
            p.lod = [f32::MAX, f32::MAX];
            let i = scene.placements.len() as u32;
            scene.placements.push(p);
            for l in &lists {
                if let Some(cl) = scene.camera_lists.get_mut(l) {
                    cl.push(i);
                }
            }
        }
        log::info!("seam veil {}: zone {zone}: {} triangles", b.name, tris.len() / 3);
    }
}

#[cfg(test)]
mod veil_survey {
    use super::*;

    /// Max flow (Dinic) for the ownership cut.
    struct Flow {
        head: Vec<usize>,
        to: Vec<usize>,
        cap: Vec<f32>,
        next: Vec<usize>,
    }

    impl Flow {
        fn new(n: usize) -> Self {
            Flow { head: vec![usize::MAX; n], to: Vec::new(), cap: Vec::new(), next: Vec::new() }
        }
        fn edge(&mut self, a: usize, b: usize, c: f32, back: f32) {
            for (x, y, cc) in [(a, b, c), (b, a, back)] {
                self.to.push(y);
                self.cap.push(cc);
                self.next.push(self.head[x]);
                self.head[x] = self.to.len() - 1;
            }
        }
        fn levels(&self, s: usize) -> Vec<i32> {
            let mut lv = vec![-1; self.head.len()];
            lv[s] = 0;
            let mut q = std::collections::VecDeque::from([s]);
            while let Some(x) = q.pop_front() {
                let mut e = self.head[x];
                while e != usize::MAX {
                    if self.cap[e] > 1e-6 && lv[self.to[e]] < 0 {
                        lv[self.to[e]] = lv[x] + 1;
                        q.push_back(self.to[e]);
                    }
                    e = self.next[e];
                }
            }
            lv
        }
        fn push(&mut self, x: usize, t: usize, f: f32, lv: &[i32], it: &mut [usize]) -> f32 {
            if x == t {
                return f;
            }
            while it[x] != usize::MAX {
                let e = it[x];
                let y = self.to[e];
                if self.cap[e] > 1e-6 && lv[y] == lv[x] + 1 {
                    let d = self.push(y, t, f.min(self.cap[e]), lv, it);
                    if d > 0.0 {
                        self.cap[e] -= d;
                        self.cap[e ^ 1] += d;
                        return d;
                    }
                }
                it[x] = self.next[e];
            }
            0.0
        }
        fn max_flow(&mut self, s: usize, t: usize) -> f32 {
            let mut total = 0.0;
            loop {
                let lv = self.levels(s);
                if lv[t] < 0 {
                    return total;
                }
                let mut it = self.head.clone();
                loop {
                    let f = self.push(s, t, f32::MAX, &lv, &mut it);
                    if f <= 0.0 {
                        break;
                    }
                    total += f;
                }
            }
        }
        /// Cells still reachable from `s` after the flow: the source's side of the cut.
        fn reach(&self, s: usize) -> Vec<bool> {
            self.levels(s).iter().map(|l| *l >= 0).collect()
        }
    }

    /// The top drawn ground (y, down: the least) and its colour over a frame grid, from `scene`'s large meshes
    /// (not props, not blended or cut-out ones), the scene carried into the frame zone by `m`.
    fn raster(scene: &ZoneScene, m: Mat4, o: Vec3, dd: Vec3, start: [f32; 2], step: f32, na: usize, ns: usize, prop: f32) -> Vec<Option<(f32, [f32; 4])>> {
        let sv = Vec3::new(-dd.z, 0.0, dd.x);
        let mut g: Vec<Option<(f32, [f32; 4])>> = vec![None; na * ns];
        let (a1, s1) = (start[0] + step * (na - 1) as f32, start[1] + step * (ns - 1) as f32);
        each_tri(scene, |pi, size, model, v, w| {
            if size < prop || model.blending & 0x8000 != 0 || scene.placements[pi].name.starts_with('_') {
                return;
            }
            let w = w.map(|p| m.transform_point3(p));
            let l = w.map(|p| {
                let d = p - o;
                Vec3::new(d.dot(dd), p.y, d.dot(sv))
            });
            let lo = l[0].min(l[1]).min(l[2]);
            let hi = l[0].max(l[1]).max(l[2]);
            if hi.x < start[0] || lo.x > a1 || hi.z < start[1] || lo.z > s1 {
                return;
            }
            let den = (l[1].z - l[2].z) * (l[0].x - l[2].x) + (l[2].x - l[1].x) * (l[0].z - l[2].z);
            if den.abs() < 1e-6 {
                return;
            }
            let cols = v.map(|x| x.color.to_le_bytes().map(|c| c as f32));
            let i0 = (((lo.x - start[0]) / step).ceil().max(0.0)) as usize;
            let i1 = (((hi.x - start[0]) / step).floor().min((na - 1) as f32)) as isize;
            let j0 = (((lo.z - start[1]) / step).ceil().max(0.0)) as usize;
            let j1 = (((hi.z - start[1]) / step).floor().min((ns - 1) as f32)) as isize;
            for i in i0 as isize..=i1 {
                for j in j0 as isize..=j1 {
                    let (pa, ps) = (start[0] + i as f32 * step, start[1] + j as f32 * step);
                    let u = ((l[1].z - l[2].z) * (pa - l[2].x) + (l[2].x - l[1].x) * (ps - l[2].z)) / den;
                    let vv = ((l[2].z - l[0].z) * (pa - l[2].x) + (l[0].x - l[2].x) * (ps - l[2].z)) / den;
                    if u < -1e-4 || vv < -1e-4 || u + vv > 1.0001 {
                        continue;
                    }
                    let y = u * l[0].y + vv * l[1].y + (1.0 - u - vv) * l[2].y;
                    let c: [f32; 4] = std::array::from_fn(|k| u * cols[0][k] + vv * cols[1][k] + (1.0 - u - vv) * cols[2][k]);
                    let k = i as usize * ns + j as usize;
                    if g[k].is_none_or(|(h, _)| y < h) {
                        g[k] = Some((y, c));
                    }
                }
            }
        });
        g
    }

    /// VEIL="border name part;along0,along1;side0,side1;step;agree;tex_zone" writes the veil JSON to
    /// /tmp/veil.json (heights / colours of both zones' top ground in the door zone's frame at the face).
    #[test]
    #[ignore]
    fn veil_survey() {
        let spec = std::env::var("VEIL").unwrap();
        let f: Vec<&str> = spec.split(';').collect();
        let b = borders().iter().find(|b| b.name.contains(f[0])).expect("border");
        let pr = |s: &str| -> Vec<f32> { s.split(',').map(|x| x.trim().parse().unwrap()).collect() };
        let (al, sd, step, agree) = (pr(f[1]), pr(f[2]), f[3].parse::<f32>().unwrap(), f[4].parse::<f32>().unwrap());
        let tz = f[5].parse::<u16>().unwrap();
        let d = b.door.zone;
        let (other, m_od) = (b.from(d).unwrap().0, b.from(b.from(d).unwrap().0).unwrap().1);
        let (n, pf) = b.face(d).unwrap();
        let (na, ns) = (((al[1] - al[0]) / step) as usize + 1, ((sd[1] - sd[0]) / step) as usize + 1);
        let sd_ = load_other(d).unwrap();
        let so = load_other(other).unwrap();
        let start = [al[0], sd[0]];
        let gd = raster(&sd_, Mat4::IDENTITY, pf, n, start, step, na, ns, 24.0);
        let go = raster(&so, m_od, pf, n, start, step, na, ns, 24.0);
        let mut h = vec![vec![None; ns]; na];
        let mut c = vec![vec![0u32; ns]; na];
        let (mut both, mut agreed) = (0, 0);
        for i in 0..na {
            for j in 0..ns {
                let k = i * ns + j;
                if let (Some((yd, cd)), Some((yo, co))) = (gd[k], go[k]) {
                    both += 1;
                    if (yd - yo).abs() <= agree {
                        agreed += 1;
                        h[i][j] = Some(yd.min(yo) - 0.04);
                        let mix: [u32; 4] = std::array::from_fn(|q| ((cd[q] + co[q]) * 0.5).round().clamp(0.0, 255.0) as u32);
                        c[i][j] = mix[0] | mix[1] << 8 | mix[2] << 16 | 0x80 << 24;
                    }
                }
            }
        }
        // Lone spikes (a tree's trunk or a rock's top in one zone only) out: off the 3x3 median by over 2.
        let h0 = h.clone();
        for i in 0..na {
            for j in 0..ns {
                let Some(y) = h0[i][j] else { continue };
                let mut nb: Vec<f32> = Vec::new();
                for a in i.saturating_sub(1)..=(i + 1).min(na - 1) {
                    for bq in j.saturating_sub(1)..=(j + 1).min(ns - 1) {
                        if let Some(v) = h0[a][bq] {
                            nb.push(v);
                        }
                    }
                }
                nb.sort_by(|p, q| p.partial_cmp(q).unwrap());
                if (y - nb[nb.len() / 2]).abs() > 2.0 {
                    h[i][j] = None;
                }
            }
        }
        let tex = load_other(tz).unwrap();
        let top = edge_map(b, tz, &tex, 10.0, 24.0).into_iter().find(|e| e.floor).expect("a floor texture");
        let (per, tname) = (top.per, top.name.trim().to_string());
        println!("veil {}: {na}x{ns} cells, both zones {both}, agree within {agree}: {agreed}; texture {tname} of {tz} at {per:.3}/yalm", b.name);
        let json = serde_json::json!({
            "zone": d, "origin": pf.to_array(), "along": n.to_array(), "step": step, "start": start,
            "h": h, "c": c, "tex_zone": tz, "tex": tname, "per": per, "fade": 3.0,
        });
        std::fs::write("/tmp/veil.json", serde_json::to_string(&json).unwrap()).unwrap();
        // A top view: green where it lies, red where both zones have ground but differ, grey one zone only.
        let mut ppm = format!("P6 {ns} {na} 255\n").into_bytes();
        for i in 0..na {
            for j in 0..ns {
                let k = i * ns + j;
                let px: [u8; 3] = match (h[i][j], gd[k], go[k]) {
                    (Some(_), ..) => [60, 200, 80],
                    (None, Some(_), Some(_)) => [220, 60, 60],
                    (None, Some(_), None) | (None, None, Some(_)) => [120, 120, 120],
                    _ => [20, 20, 20],
                };
                ppm.extend(px);
            }
        }
        std::fs::write("/tmp/veil_map.ppm", ppm).unwrap();
    }

    /// OWN="border name part;along0,along1;side0,side1;step;agree" writes the ownership mask to /tmp/own.json and a
    /// top view to /tmp/own_map.ppm. Cells: both zones' top ground (drawn large meshes, not props) in the door
    /// zone's frame at the face. Where they agree within `agree`, or only one zone has ground, the cell goes to the
    /// side of the face it is on (or the zone that has it). Where both have ground that differs, each connected patch
    /// of such cells goes whole to the zone more of it lies on: a mountain modelled differently on each side is
    /// drawn, walked on and collided with as one zone's, and the switch between zones runs through ground both
    /// model alike.
    #[test]
    #[ignore]
    fn own_survey() {
        let spec = std::env::var("OWN").unwrap();
        let f: Vec<&str> = spec.split(';').collect();
        let b = borders().iter().find(|b| b.name.contains(f[0])).expect("border");
        let pr = |s: &str| -> Vec<f32> { s.split(',').map(|x| x.trim().parse().unwrap()).collect() };
        let (al, sd, step, agree) = (pr(f[1]), pr(f[2]), f[3].parse::<f32>().unwrap(), f[4].parse::<f32>().unwrap());
        let d = b.door.zone;
        let other = b.from(d).unwrap().0;
        let m_od = b.from(other).unwrap().1;
        let (n, pf) = b.face(d).unwrap();
        let (na, ns) = (((al[1] - al[0]) / step).round() as usize + 1, ((sd[1] - sd[0]) / step).round() as usize + 1);
        assert!(na * ns <= crate::render::OWN_WORDS * 128, "grid too large: {na}x{ns}");
        let start = [al[0], sd[0]];
        let prop: f32 = std::env::var("OWN_PROP").ok().and_then(|v| v.parse().ok()).unwrap_or(24.0);
        let gd = raster(&load_other(d).unwrap(), Mat4::IDENTITY, pf, n, start, step, na, ns, prop);
        let go = raster(&load_other(other).unwrap(), m_od, pf, n, start, step, na, ns, prop);
        // 0 none, 1 agree, 2 differ, 3 door zone only, 4 other only.
        let kind: Vec<u8> = (0..na * ns)
            .map(|k| match (gd[k], go[k]) {
                (Some((a, _)), Some((c, _))) => if (a - c).abs() <= agree { 1 } else { 2 },
                (Some(_), None) => 3,
                (None, Some(_)) => 4,
                _ => 0,
            })
            .collect();
        // A minimum cut on the grid: the door zone's far edge (along start) to the other zone's far edge. Cutting
        // between two cells costs how visible a switch of zones there is: nearly nothing where both zones' ground
        // agrees; the height gap where they differ; most where one zone has ground the other doesn't (its scenery
        // would end in the open). A cell only one zone has ground in must be that zone's.
        let cost = |k: usize| -> f32 {
            match kind[k] {
                1 => 0.05,
                2 => {
                    let (a, c) = (gd[k].unwrap().0, go[k].unwrap().0);
                    0.5 + (a - c).abs().min(8.0)
                }
                0 => 0.3,
                _ => 12.0,
            }
        };
        let big = 1.0e6f32;
        // The overlap: rows (along) where the two zones' ground mostly agrees (median gap under half a yalm, both
        // having ground in at least a third of the row): both model the real place there. Past it one zone's
        // ground is its own stand-in of the other's.
        let overlap: Vec<bool> = (0..na)
            .map(|i| {
                let mut dys: Vec<f32> = (0..ns).filter_map(|j| Some((go[i * ns + j]?.0 - gd[i * ns + j]?.0).abs())).collect();
                if dys.len() * 3 < ns {
                    return false;
                }
                dys.sort_by(|a, b| a.partial_cmp(b).unwrap());
                dys[dys.len() / 2] < 0.5
            })
            .collect();
        let rows: Vec<f32> = (0..na).filter(|&i| overlap[i]).map(|i| start[0] + i as f32 * step).collect();
        println!("  overlap rows {:?}..{:?} ({} rows)", rows.first(), rows.last(), rows.len());
        let lambda: f32 = std::env::var("OWN_LAMBDA").ok().and_then(|v| v.parse().ok()).unwrap_or(0.02);
        #[allow(non_snake_case)]
        let LAMBDA = lambda;
        let mu: f32 = std::env::var("OWN_MU").ok().and_then(|v| v.parse().ok()).unwrap_or(0.3);
        let near: f32 = std::env::var("OWN_NEAR").ok().and_then(|v| v.parse().ok()).unwrap_or(25.0);
        let (src, snk) = (na * ns, na * ns + 1);
        let mut g = Flow::new(na * ns + 2);
        for i in 0..na {
            for j in 0..ns {
                let k = i * ns + j;
                if j + 1 < ns {
                    let c = cost(k) + cost(k + 1);
                    g.edge(k, k + 1, c, c);
                }
                if i + 1 < na {
                    let c = cost(k) + cost(k + ns);
                    g.edge(k, k + ns, c, c);
                }
                // Each cell would rather stay with the zone whose side of the face it is on: the switch stays near
                // the line unless moving it buys a cleaner seam (LAMBDA a cell a yalm).
                let a = start[0] + i as f32 * step;
                let pull = LAMBDA * a.abs() * step * step;
                if a < 0.0 {
                    g.edge(src, k, pull, 0.0);
                } else {
                    g.edge(k, snk, pull, 0.0);
                }
                // Near the face, where both have ground that differs, the higher surface keeps the column: the
                // top of two continuous surfaces is continuous, so where the owner changes they meet at one height
                // (no mountain sliced open); hiding the higher one costs MU a yalm of difference. Faded out by
                // NEAR..2 NEAR from the face, where each zone's own backdrops (stand-ins) stand.
                if kind[k] == 2 {
                    let (yd, yo) = (gd[k].unwrap().0, go[k].unwrap().0);
                    let w = if overlap[i] { 1.0 } else { 0.0 } * (1.0 - smooth((a.abs() - near) / near));
                    let c = mu * (yd - yo).abs().min(20.0) * w;
                    if yd < yo {
                        g.edge(src, k, c, 0.0);
                    } else {
                        g.edge(k, snk, c, 0.0);
                    }
                }
                if (i == 0 && kind[k] != 4) || kind[k] == 3 {
                    g.edge(src, k, big, 0.0);
                }
                if (i + 1 == na && kind[k] != 3) || kind[k] == 4 {
                    g.edge(k, snk, big, 0.0);
                }
            }
        }
        let total = g.max_flow(src, snk);
        let reach = g.reach(src);
        // OWN_RULE=cover (12-17): no min cut. Where both zones have ground each draws its own side of the face (the
        // switch runs along the face itself, as the cut does at the door); where only one has ground that one draws
        // it (no sky where the other has none). Extends the door's cut along the whole line without holes.
        let cover = std::env::var("OWN_RULE").as_deref() == Ok("cover");
        let own: Vec<bool> = (0..na * ns)
            .map(|k| {
                if !cover {
                    return reach[k];
                }
                let a = start[0] + (k / ns) as f32 * step;
                match kind[k] {
                    3 => true,
                    4 => false,
                    _ => a < 0.0,
                }
            })
            .collect();
        let mut patches: Vec<(usize, usize, bool)> = Vec::new();
        let seam_cells: Vec<u8> = (0..na * ns)
            .filter(|&k| {
                let (i, j) = (k / ns, k % ns);
                (j + 1 < ns && own[k] != own[k + 1]) || (i + 1 < na && own[k] != own[k + ns])
            })
            .map(|k| kind[k])
            .collect();
        println!("  seam: {} cells, cost {total:.1}: agree {}, differ {}, none {}, one zone only {}", seam_cells.len(),
            seam_cells.iter().filter(|k| **k == 1).count(), seam_cells.iter().filter(|k| **k == 2).count(),
            seam_cells.iter().filter(|k| **k == 0).count(), seam_cells.iter().filter(|k| **k >= 3).count());
        let _ = &mut patches;
        let mut bits = vec![0u32; (na * ns).div_ceil(32)];
        for k in 0..na * ns {
            if own[k] {
                bits[k / 32] |= 1 << (k % 32);
            }
        }
        // Coverage grid: two bits a cell, valid only where exactly one zone has ground there.
        if cover {
            bits = vec![0u32; (2 * na * ns).div_ceil(32)];
            for k in 0..na * ns {
                if matches!(kind[k], 3 | 4) {
                    bits[(2 * k) / 32] |= 1 << ((2 * k) % 32);
                    if kind[k] == 3 {
                        bits[(2 * k + 1) / 32] |= 1 << ((2 * k + 1) % 32);
                    }
                }
            }
        }
        if std::env::var_os("OWN_ROWS").is_some() {
            for i in (0..na).step_by(5) {
                let mut dys: Vec<f32> = (0..ns).filter_map(|j| Some(go[i * ns + j]?.0 - gd[i * ns + j]?.0)).collect();
                dys.sort_by(|a, b| a.partial_cmp(b).unwrap());
                if dys.is_empty() { continue; }
                let q = |f: f32| dys[((dys.len() - 1) as f32 * f) as usize];
                println!("  along {:+6.1}: {:3} both, dy (other - door) p10 {:+6.2} median {:+6.2} p90 {:+6.2}", start[0] + i as f32 * step, dys.len(), q(0.1), q(0.5), q(0.9));
            }
        }
        let count = |c: u8| kind.iter().filter(|k| **k == c).count();
        println!("own {}: {na}x{ns} cells: agree {}, differ {}, door only {}, other only {}, none {}", b.name, count(1), count(2), count(3), count(4), count(0));
        let _ = other;
        let json = serde_json::json!({
            "zone": d, "origin": pf.to_array(), "along": n.to_array(), "step": step, "start": start,
            "na": na, "ns": ns, "bits": bits, "two": cover,
        });
        std::fs::write("/tmp/own.json", serde_json::to_string(&json).unwrap()).unwrap();
        // Top view: owner tint (door zone blue, other orange), darker where the cell's grounds differ.
        let mut ppm = format!("P6 {ns} {na} 255\n").into_bytes();
        for k in 0..na * ns {
            let base: [u8; 3] = if own[k] { [70, 120, 220] } else { [230, 150, 60] };
            let px = match kind[k] {
                0 => [15, 15, 15],
                2 => base.map(|c| c / 2),
                _ => base,
            };
            ppm.extend(px);
        }
        std::fs::write("/tmp/own_map.ppm", ppm).unwrap();
    }

    /// COMMON="border name part;along0,along1;side0,side1;step" writes Morph::common to /tmp/common.json: both zones'
    /// top ground colours over a frame grid at the face (the door zone's frame), mixed half and half where both
    /// have ground, and the door zone's main ground texture.
    #[test]
    #[ignore]
    fn common_survey() {
        let spec = std::env::var("COMMON").unwrap();
        let f: Vec<&str> = spec.split(';').collect();
        let b = borders().iter().find(|b| b.name.contains(f[0])).expect("border");
        let pr = |s: &str| -> Vec<f32> { s.split(',').map(|x| x.trim().parse().unwrap()).collect() };
        let (al, sd, step) = (pr(f[1]), pr(f[2]), f[3].parse::<f32>().unwrap());
        let d = b.door.zone;
        let other = b.from(d).unwrap().0;
        let m_od = b.from(other).unwrap().1;
        let (n, pf) = b.face(d).unwrap();
        let (na, ns) = (((al[1] - al[0]) / step).round() as usize + 1, ((sd[1] - sd[0]) / step).round() as usize + 1);
        let start = [al[0], sd[0]];
        let sdz = load_other(d).unwrap();
        let gd = raster(&sdz, Mat4::IDENTITY, pf, n, start, step, na, ns, 24.0);
        let go = raster(&load_other(other).unwrap(), m_od, pf, n, start, step, na, ns, 24.0);
        let pack = |c: [f32; 4]| -> u32 {
            let q = c.map(|x| x.round().clamp(0.0, 255.0) as u32);
            (q[0] | q[1] << 8 | q[2] << 16 | 0x80 << 24).max(1)
        };
        let c: Vec<u32> = (0..na * ns)
            .map(|k| match (gd[k], go[k]) {
                (Some((_, a)), Some((_, o))) => pack(std::array::from_fn(|q| (a[q] + o[q]) * 0.5)),
                (Some((_, a)), None) => pack(a),
                (None, Some((_, o))) => pack(o),
                _ => 0,
            })
            .collect();
        let so = load_other(other).unwrap();
        let mut map = edge_map(b, d, &sdz, 10.0, 0.0);
        let omap = edge_map(b, other, &so, 10.0, 0.0);
        // Each kind's mean colour over all its textures, by area, each zone; then the two mixed.
        let mean = |m: &[EdgeTex], fl: bool| -> [f32; 4] {
            let (mut acc, mut ar) = ([0f32; 4], 0f32);
            for e in m.iter().filter(|e| e.floor == fl) {
                for k in 0..4 {
                    acc[k] += e.color[k] * e.area;
                }
                ar += e.area;
            }
            acc.map(|x| x / ar.max(1e-6))
        };
        let mix = |fl: bool| pack(std::array::from_fn(|k| (mean(&map, fl)[k] + mean(&omap, fl)[k]) * 0.5));
        let (floor_c, rock_c) = (mix(true), mix(false));
        println!("  colours: zone {d} floor {:?} rock {:?}, zone {other} floor {:?} rock {:?}", mean(&map, true), mean(&map, false), mean(&omap, true), mean(&omap, false));
        map.retain(|e| e.floor);
        let top = map.first().expect("a floor texture");
        println!("common {}: {na}x{ns}, {} cells with a colour; texture {} of {d} at {:.3}/yalm", b.name, c.iter().filter(|x| **x != 0).count(), top.name.trim(), top.per);
        let json = serde_json::json!({
            "zone": d, "origin": pf.to_array(), "along": n.to_array(), "step": step, "start": start, "na": na, "ns": ns,
            "c": c, "tex_zone": d, "tex": top.name.trim(), "per": top.per, "floor_c": floor_c, "rock_c": rock_c,
            "hd": gd.iter().map(|x| x.map(|v| v.0)).collect::<Vec<_>>(), "ho": go.iter().map(|x| x.map(|v| v.0)).collect::<Vec<_>>(),
        });
        std::fs::write("/tmp/common.json", serde_json::to_string(&json).unwrap()).unwrap();
    }
}

#[cfg(test)]
mod morph_check {
    use super::*;
    /// MCHECK=zone: after the morph, each skin's bounds against its source copy's (they should coincide).
    #[test]
    #[ignore]
    fn morph_check() {
        let z: u16 = std::env::var("MCHECK").unwrap().parse().unwrap();
        let mut sc = load_other(z).unwrap();
        morph(z, &mut sc);
        let mut shown = 0;
        for p in sc.placements.iter().filter(|p| p.name.starts_with("seam_mk")) {
            let mesh = sc.meshes.iter().find(|m| m.name == p.name).unwrap();
            let t = Vec3::from(p.translate);
            let pts: Vec<Vec3> = mesh.models.iter().flat_map(|m| m.vertices.iter()).map(|v| Vec3::from(v.pos) + t).collect();
            let (lo, hi) = pts.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), q| (a.min(*q), b.max(*q)));
            // The copy at the same translate.
            let src = sc.placements.iter().find(|q| q.name.starts_with("seam_geo") && q.translate == p.translate && q.drawn());
            let sb = src.map(|q| {
                let m = sc.meshes.iter().find(|m| m.name == q.name).unwrap();
                (Vec3::from(m.min) + Vec3::from(q.translate), Vec3::from(m.max) + Vec3::from(q.translate))
            });
            if let Some(q) = src {
                let gm = sc.meshes.iter().find(|m| m.name == q.name).unwrap();
                let tq = Vec3::from(q.translate);
                let key = |v: Vec3| ((v.x * 100.0).round() as i64, (v.y * 100.0).round() as i64, (v.z * 100.0).round() as i64);
                let set: std::collections::HashSet<_> = gm.models.iter().flat_map(|m| m.vertices.iter()).map(|v| key(Vec3::from(v.pos) + tq)).collect();
                let hit = pts.iter().filter(|p| set.contains(&key(**p))).count();
                if shown < 8 {
                    println!("  {} of {} skin corners are corners of its source", hit, pts.len());
                }
            }
            if shown < 8 {
                println!("{} lo {lo:.1} hi {hi:.1} | src {:?} | {:?}", p.name, sb, src.map(|q| q.name.clone()));
                shown += 1;
            }
        }
    }
}

#[cfg(test)]
mod tex_dump {
    /// TEXDUMP="zone;name": the texture as /tmp/tex.ppm.
    #[test]
    #[ignore]
    fn tex_dump() {
        let v = std::env::var("TEXDUMP").unwrap();
        let (z, n) = v.split_once(';').unwrap();
        let sc = super::load_other(z.parse().unwrap()).unwrap();
        let t = sc.textures.iter().find(|t| t.name.trim() == n.trim()).unwrap();
        let rgba = t.rgba();
        let mut out = format!("P6 {} {} 255\n", t.width, t.height).into_bytes();
        for px in rgba.chunks_exact(4) {
            out.extend_from_slice(&px[..3]);
        }
        std::fs::write("/tmp/tex.ppm", out).unwrap();
    }
}
