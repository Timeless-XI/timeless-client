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
}
