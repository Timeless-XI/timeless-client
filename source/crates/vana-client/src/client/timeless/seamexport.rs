//! Timeless XI: a seamless border's two zones near the line, written out for Blender (owner 2026-12-18: "use Blender
//! as the editor"). `vana-client seam-export "<border>" <folder>` writes:
//!
//! - `manifest.json`: the border (its transform, face, the zones' line centres), each zone's placements within reach
//!   of the line (mesh, transform, what the dressings do to it: hidden, models cut, moved), the pieces the dressings
//!   made (walls, floors, copies, shapes: where each came from), and each mesh's models (texture, where in geo.bin).
//! - `geo.bin`: each model's vertices (x, y, z f32; u, v f32; colour RGBA u8) and triangles (u32), in the zone's
//!   own coordinates (y down).
//! - `tex/*.png`: the textures.
//!
//! tools/blender/timeless_seam.py builds the Blender scene from it and writes the edits back into borders.json.

use anyhow::{Context, Result};
use glam::{Mat4, Vec3};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// A mesh's models into geo.bin; returns their manifest entries.
fn put_mesh(
    m: &crate::dat::zone::Mmb,
    bin: &mut Vec<u8>,
    textures: &mut BTreeMap<String, (String, bool)>,
    sources: &mut BTreeMap<String, (u16, String, usize)>,
    scene_tex: &[crate::dat::zone::Texture],
    zone: u16,
    dir: &Path,
) -> Result<Value> {
    let mut models = Vec::new();
    for (k, md) in m.models.iter().enumerate() {
        let tris: Vec<[u16; 3]> = if md.strip {
            md.indices.windows(3).map(|w| [w[0], w[1], w[2]]).collect()
        } else {
            md.indices.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
        };
        let tris: Vec<[u16; 3]> = tris.into_iter().filter(|[a, b, c]| a != b && b != c && a != c).collect();
        let at = bin.len();
        for v in &md.vertices {
            for x in v.pos {
                bin.extend_from_slice(&x.to_le_bytes());
            }
        }
        let at_uv = bin.len();
        for v in &md.vertices {
            for x in v.uv {
                bin.extend_from_slice(&x.to_le_bytes());
            }
        }
        let at_col = bin.len();
        for v in &md.vertices {
            let [b, g, r, a] = v.color.to_le_bytes();
            bin.extend_from_slice(&[r, g, b, a]);
        }
        let at_tri = bin.len();
        for t in &tris {
            for q in t {
                bin.extend_from_slice(&(*q as u32).to_le_bytes());
            }
        }
        // Its texture as a PNG, once (by zone and name).
        let tname = md.texture.trim().to_string();
        let key = format!("{zone} {tname}");
        if !m.name.starts_with("seam") {
            sources.entry(key.clone()).or_insert_with(|| (zone, m.name.clone(), k));
        }
        if !textures.contains_key(&key)
            && let Some(t) = scene_tex.iter().find(|t| t.name.trim() == tname)
        {
            let file = format!("tex/{}.png", key.replace([' ', '/', '\\', ':'], "_"));
            let rgba = t.rgba();
            let alpha = rgba.chunks_exact(4).any(|p| p[3] < 250);
            let f = std::fs::File::create(dir.join(&file))?;
            let mut enc = png::Encoder::new(std::io::BufWriter::new(f), t.width, t.height);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header()?.write_image_data(rgba)?;
            textures.insert(key.clone(), (file, alpha));
        }
        models.push(json!({
            "model": k,
            "texture": tname,
            "tex": if textures.contains_key(&key) { json!(key) } else { Value::Null },
            "n": md.vertices.len(),
            "pos": at, "uv": at_uv, "col": at_col,
            "tris": at_tri, "ntris": tris.len(),
        }));
    }
    Ok(json!(models))
}

fn mat(p: &crate::dat::zone::Placement) -> Vec<f32> {
    Mat4::from_cols_array_2d(&p.matrix()).to_cols_array().to_vec()
}

pub fn export(border: &str, out: &Path, reach: f32) -> Result<()> {
    let b = crate::client::seamless::borders()
        .iter()
        .find(|b| b.name.eq_ignore_ascii_case(border))
        .or_else(|| {
            crate::client::seamless::borders().iter().find(|b| b.name.to_lowercase().contains(&border.to_lowercase()))
        })
        .context("no such border (is FFXI_SEAMLESS_ALL set for borders marked off?)")?;
    std::fs::create_dir_all(out.join("tex"))?;
    let cfg = crate::config::Config::load();
    let index = crate::dat::DatIndex::open(&cfg.ffxi_dir())?;
    let keys = crate::dat::zone::Keys::from_ffximain(&std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir()))?)?;
    let mut bin = Vec::new();
    let mut textures: BTreeMap<String, (String, bool)> = BTreeMap::new();
    let mut sources: BTreeMap<String, (u16, String, usize)> = BTreeMap::new();
    let mut zones = Vec::new();
    for zone in [b.a, b.b] {
        let file = index.read(crate::dat::zone::file_id(crate::client::preload::map_of(zone) as u32))?;
        let raw = crate::dat::zone::load_scene(&keys, &file)?;
        let mut dressed = crate::dat::zone::load_scene(&keys, &file)?;
        crate::client::seamless::clear_made();
        crate::client::seamless::dress(zone, &mut dressed);
        let made = crate::client::seamless::made_list();
        let centre = b.centre(zone).context("centre")?;
        let (n, c) = b.face(zone).context("face")?;
        // What the dressings do to the zone's own placements.
        let mut hidden: Vec<u32> = Vec::new();
        let mut cut: HashMap<u32, Vec<usize>> = HashMap::new();
        for d in crate::client::seamless::dressings().iter().filter(|d| d.zone == zone) {
            hidden.extend(&d.hide);
            for h in &d.hide_models {
                cut.entry(h.placement).or_default().extend(&h.models);
            }
        }
        let mut meshes: BTreeMap<String, Value> = BTreeMap::new();
        let mut places = Vec::new();
        let info = super::seamstudio::scene_info(zone, &raw);
        let kind_of = |i: usize| {
            info.items.iter().find(|it| it.index as usize == i).map_or("Props", |it| super::seamstudio::kind_label(it.kind))
        };
        let near = |m: &crate::dat::zone::Mmb, p: &crate::dat::zone::Placement| {
            let mt = Mat4::from_cols_array_2d(&p.matrix());
            let (lo, hi) = (Vec3::from(m.min), Vec3::from(m.max));
            let mid = mt.transform_point3((lo + hi) * 0.5);
            let r = (hi - lo).length() * 0.5 * Vec3::from(p.scale).abs().max_element();
            Vec3::new(mid.x - centre.x, 0.0, mid.z - centre.z).length() - r < reach
        };
        for (i, p) in raw.placements.iter().enumerate() {
            let Some(m) = raw.meshes.iter().find(|m| m.name == p.name) else { continue };
            if !near(m, p) {
                continue;
            }
            if !meshes.contains_key(&m.name) {
                meshes.insert(m.name.clone(), put_mesh(m, &mut bin, &mut textures, &mut sources, &raw.textures, zone, out)?);
            }
            // As the dressing leaves it (moved), but with its own mesh.
            let dp = &dressed.placements[i];
            places.push(json!({
                "index": i,
                "mesh": m.name,
                "kind": kind_of(i),
                "translate": p.translate, "rotate": p.rotate, "scale": p.scale,
                "matrix": mat(dp),
                "moved": dp.translate != p.translate || dp.rotate != p.rotate || dp.scale != p.scale,
                "hidden": hidden.contains(&(i as u32)) || !p.drawn(),
                "door": !p.drawn() && !hidden.contains(&(i as u32)),
                "cut": cut.get(&(i as u32)).cloned().unwrap_or_default(),
            }));
        }
        // The dressings' own pieces: their meshes as built.
        let mut made_list = Vec::new();
        for (z, pi, origin, kind, k) in made.into_iter().filter(|m| m.0 == zone) {
            let _ = z;
            let Some(p) = dressed.placements.get(pi as usize) else { continue };
            let Some(m) = dressed.meshes.iter().find(|m| m.name == p.name) else { continue };
            if !near(m, p) {
                continue;
            }
            let key = format!("made:{}", m.name);
            if !meshes.contains_key(&key) {
                meshes.insert(key.clone(), put_mesh(m, &mut bin, &mut textures, &mut sources, &dressed.textures, zone, out)?);
            }
            made_list.push(json!({
                "placement": pi, "mesh": key, "matrix": mat(p),
                "origin": origin, "kind": kind, "k": k,
            }));
        }
        zones.push(json!({
            "zone": zone,
            "line": b.line(zone),
            "centre": centre.to_array(),
            "face": { "normal": n.to_array(), "point": c.to_array() },
            "out": b.out_of(zone).map(|v| v.to_array()),
            "placements": places,
            "made": made_list,
            "meshes": meshes,
        }));
    }
    // The dressings' borrowed textures ("seam Z name") come from zone Z's own: the same source.
    for key in textures.keys() {
        if sources.contains_key(key) {
            continue;
        }
        if let Some((_, rest)) = key.split_once(" seam ")
            && let Some(src) = sources.get(rest).cloned()
        {
            sources.insert(key.clone(), src);
        }
    }
    let manifest = json!({
        "border": b.name,
        "a": b.a,
        "b": b.b,
        "yaw": b.yaw,
        "offset": b.offset,
        "a_to_b": b.a_to_b().to_cols_array().to_vec(),
        "reach": reach,
        "borders_json": std::env::var("FFXI_BORDERS").ok(),
        "textures": textures
            .iter()
            .map(|(k, (f, a))| {
                let src = sources.get(k).map(|(z, m, i)| json!([z, m, i]));
                (k.clone(), json!({ "file": f, "alpha": a, "src": src }))
            })
            .collect::<serde_json::Map<_, _>>(),
        "zones": zones,
    });
    std::fs::write(out.join("geo.bin"), &bin)?;
    std::fs::write(out.join("manifest.json"), serde_json::to_vec_pretty(&manifest)?)?;
    println!("seam export: {} -> {} ({} KB of geometry, {} textures)", b.name, out.display(), bin.len() / 1024, textures.len());
    Ok(())
}
