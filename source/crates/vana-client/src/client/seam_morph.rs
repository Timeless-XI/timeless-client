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
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Morph {
    /// Yalms each side of the face over which the other zone's textures fade in (the band is twice this).
    #[serde(default = "ten")]
    pub width: f32,
    /// The skin's strength at the face (0.5: an even mix there).
    #[serde(default = "half")]
    pub at_face: f32,
    /// Hide this zone's props (meshes under `prop_size` yalms across) that a border plane would cut.
    #[serde(default = "yes")]
    pub props: bool,
    #[serde(default = "prop_size")]
    pub prop_size: f32,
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
}

fn up(n: Vec3) -> bool {
    // y points down: an up-facing surface has a normal with y < 0.
    n.y < -0.7
}

/// The drawn triangles of `scene` (world coordinates), with their mesh's size, model, placement index.
fn each_tri(scene: &ZoneScene, mut f: impl FnMut(usize, f32, &Model, [Vertex; 3], [Vec3; 3])) {
    let by_name: std::collections::HashMap<&str, usize> =
        scene.meshes.iter().enumerate().map(|(i, m)| (m.name.as_str(), i)).collect();
    for (pi, p) in scene.placements.iter().enumerate() {
        if !p.drawn() || p.world {
            continue;
        }
        let names = p.lod_names(|n| by_name.contains_key(n));
        let Some(&mi) = by_name.get(names[2].as_ref()) else { continue };
        let mesh = &scene.meshes[mi];
        let m = Mat4::from_cols_array_2d(&p.matrix());
        let k = m.x_axis.truncate().length().max(m.y_axis.truncate().length()).max(m.z_axis.truncate().length());
        let size = (Vec3::from(mesh.max) - Vec3::from(mesh.min)).length() * k;
        for model in &mesh.models {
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
        let map = edge_map(b, other, &sc, mo.width, mo.prop_size);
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
        let Some(mo) = b.morph else { continue };
        let Some((other, _)) = b.from(zone) else { continue };
        let (Some((n, pf)), Some(cut), Some(ocut)) = (b.face(zone), b.cut(zone), b.cut(other)) else { continue };
        let Some((omap, otex)) = other_edge(bi, b, other, &mo) else { continue };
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
                if let Some(mut t) = otex.iter().find(|t| t.name == e.name).cloned() {
                    t.name = nm.clone();
                    scene.textures.push(t);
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
        let mut skins: [Vec<(Vertex, Vec3)>; 2] = [Vec::new(), Vec::new()];
        let mut lists: std::collections::BTreeSet<u32> = Default::default();
        let mut like: Option<usize> = None;
        let face_col = |e: &EdgeTex| {
            let [bb, g, r, _] = e.color.map(|c| c.clamp(0.0, 255.0) as u32);
            (bb, g, r)
        };
        each_tri(scene, |pi, size, _model, _v, wt| {
            if size < mo.prop_size {
                return;
            }
            let c = (wt[0] + wt[1] + wt[2]) / 3.0;
            let s = (c - pf).dot(n);
            let reach = wt.iter().map(|p| (*p - c).length()).fold(0.0, f32::max);
            if s < -w - reach || s > planes[0].min(30.0) + 1.0 + reach || ((c - pf) - n * s).length() > 120.0 + reach {
                return;
            }
            let fl = up(tri_normal(&wt));
            let e = if fl { &of } else { &or };
            let (bb, g, r) = face_col(e);
            // Cut into pieces of at most 2.5 yalms (the fade follows the band, not big triangles' corners).
            let mut stack = vec![wt];
            let mut pieces = Vec::new();
            while let Some(t) = stack.pop() {
                let l = [(t[0] - t[1]).length(), (t[1] - t[2]).length(), (t[2] - t[0]).length()];
                let (i, mx) = l.iter().enumerate().fold((0, 0.0f32), |a, (i, &x)| if x > a.1 { (i, x) } else { a });
                if mx > 2.5 && pieces.len() + stack.len() < 4000 {
                    let (a, bq, cq) = (t[i], t[(i + 1) % 3], t[(i + 2) % 3]);
                    let mid = (a + bq) * 0.5;
                    stack.push([a, mid, cq]);
                    stack.push([mid, bq, cq]);
                } else {
                    pieces.push(t);
                }
            }
            let nn = tri_normal(&wt);
            for t in pieces {
                let alphas = t.map(|p| {
                    let s = (p - pf).dot(n);
                    mo.at_face * smooth((s + w) / w)
                });
                if alphas.iter().all(|a| *a < 0.004) {
                    continue;
                }
                for (p, a) in t.iter().zip(alphas) {
                    // World-space texture: floors by x / z, rock by its wider horizontal axis and height.
                    let uv = if fl {
                        [p.x * e.per, p.z * e.per]
                    } else if nn.x.abs() > nn.z.abs() {
                        [p.z * e.per, p.y * e.per]
                    } else {
                        [p.x * e.per, p.y * e.per]
                    };
                    // Blended alpha = texture alpha x vertex alpha x 2 (zone.wgsl `blended`).
                    let al = ((a * 0.5) * 255.0).round().clamp(0.0, 255.0) as u32;
                    let color = (al << 24) | (r << 16) | (g << 8) | bb;
                    skins[fl as usize].push((
                        Vertex { pos: p.to_array(), normal: nn.to_array(), color, uv, delta: [0.0; 3] },
                        *p,
                    ));
                }
            }
            lists.extend(lists_of.get(pi).into_iter().flatten().copied());
            like.get_or_insert(pi);
        });
        let Some(like) = like.and_then(|i| scene.placements.get(i).cloned()) else { continue };
        let mut made = 0;
        for (k, verts) in skins.iter().enumerate() {
            let (tn, e) = if k == 1 { (&nf, &of) } else { (&nr, &or) };
            for (ci, chunk) in verts.chunks(60_000 - 60_000 % 3).enumerate() {
                let (lo, hi) = chunk.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), (_, p)| (a.min(*p), b.max(*p)));
                let mid = (lo + hi) * 0.5;
                let vertices: Vec<Vertex> = chunk
                    .iter()
                    .map(|(v, p)| Vertex { pos: (*p - mid).to_array(), ..*v })
                    .collect();
                let indices: Vec<u16> = (0..vertices.len() as u16).collect();
                let name = format!("seam_morph{bi}_{k}_{ci}");
                scene.meshes.push(Mmb {
                    name: name.clone(),
                    min: (lo - mid).to_array(),
                    max: (hi - mid).to_array(),
                    // Blended (0x8000), both faces (0x2000), keeping the other zone's own low bits.
                    models: vec![Model { texture: tn.clone(), blending: (e.blending & 0x0fff) | 0x8000 | 0x2000, vertices, indices, strip: false }],
                    animated: false,
                    mesh_type: 0,
                });
                let mut p = like.clone();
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
                made += chunk.len() / 3;
            }
        }
        log::info!("seam morph {}: zone {zone}: {made} skin triangles in zone {other}'s textures ({} / {})", b.name, of.name.trim(), or.name.trim());
    }
}
