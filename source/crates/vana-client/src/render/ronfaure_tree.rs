//! Round the wood on Ronfaure's scenery meshes once at zone load.
//! Keep the original vertices at joins and preserve separate UVs across bark seams.
use crate::dat::zone::{Model, Vertex, ZoneScene};
use glam::Vec3;
use std::collections::HashMap;

type Point = [i32; 3];
type Edge = (Point, Point);

fn key(v: &Vertex) -> Point {
    v.pos.map(|x| (x * 10000.0).round() as i32)
}

fn edge(a: Point, b: Point) -> Edge {
    (a.min(b), a.max(b))
}

fn halfway(a: Vertex, b: Vertex, pos: Vec3, normal: Vec3) -> Vertex {
    let ca = a.color.to_le_bytes();
    let cb = b.color.to_le_bytes();
    Vertex {
        pos: pos.to_array(),
        normal: normal.to_array(),
        uv: std::array::from_fn(|i| (a.uv[i] + b.uv[i]) * 0.5),
        delta: std::array::from_fn(|i| (a.delta[i] + b.delta[i]) * 0.5),
        color: u32::from_le_bytes(std::array::from_fn(|i| ((ca[i] as u16 + cb[i] as u16 + 1) / 2) as u8)),
    }
}

#[derive(Default)]
struct Joint {
    sum: Vec3,
    faces: usize,
}

#[derive(Default)]
struct Span {
    faces: usize,
    blocked: bool,
    face: Vec3,
}

// The source normals tilt toward the sky at the root and at branch
// collars. Retain part of that soft lighting while rounding hard facets.
fn lit_normal(original: Vec3, smooth: Vec3, length: f32) -> Vec3 {
    smooth.lerp(original.normalize_or_zero(), 0.58).normalize_or(smooth) * length
}

fn tessellate(m: &mut Model, leaf: &[bool], second: bool, trunk: f32) -> usize {
    let src = if m.strip { super::strip_to_list(&m.indices) } else { m.indices.clone() };
    let verts = &m.vertices;
    if verts.len() >= u16::MAX as usize
        || src.is_empty()
        || src.len() % 3 != 0
        || leaf.len() != verts.len()
        || src.iter().any(|&i| i as usize >= verts.len())
    {
        return 0;
    }
    let mut joints = HashMap::<Point, Joint>::new();
    let mut spans = HashMap::<Edge, Span>::new();
    let keys: Vec<_> = verts.iter().map(key).collect();
    let at = |i: u16| Vec3::from(verts[i as usize].pos);
    let id = |i: u16| keys[i as usize];
    // Weld positions for curvature only. Angle weighting avoids a bias along
    // the diagonal of a quad, especially on long four-sided saplings.
    for tri in src.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(at);
        let mut face = (b - a).cross(c - a).normalize_or_zero();
        if face == Vec3::ZERO {
            continue;
        }
        let wood = !tri.iter().any(|&i| leaf[i as usize]);
        let authored: Vec3 = tri.iter().map(|&i| Vec3::from(verts[i as usize].normal)).sum();
        if face.dot(authored) < 0.0 {
            face = -face;
        }
        for k in 0..3 {
            let (i, j, l) = (tri[k], tri[(k + 1) % 3], tri[(k + 2) % 3]);
            let e = spans.entry(edge(id(i), id(j))).or_default();
            e.faces += 1;
            if !wood || e.faces > 2 || e.face.dot(face) < -0.55 {
                e.blocked = true;
            }
            e.face = face;
            if wood {
                let joint = joints.entry(id(i)).or_default();
                let (u, v) = (at(j) - at(i), at(l) - at(i));
                joint.sum += face * u.cross(v).length().atan2(u.dot(v));
                joint.faces += 1;
            }
        }
    }
    // Some trunk rims have vertical normals for blending into the grass.
    // Recover the radial direction below the fork from the local tree axis.
    let mut normals = Vec::with_capacity(verts.len());
    for i in 0..verts.len() {
        let n =
            joints.get(&keys[i]).filter(|j| j.faces >= 2 && !leaf[i]).map_or(Vec3::ZERO, |j| j.sum.normalize_or_zero());
        let p = at(i as u16);
        let radial = p.with_y(0.0);
        let n = if !leaf[i]
            && trunk > 0.0
            && -p.y < trunk
            && radial.length() < 3.1
            && radial.length() > 0.06
            && (n == Vec3::ZERO || n.dot(radial.normalize()) > 0.26)
        {
            radial.normalize()
        } else {
            n
        };
        normals.push(if n.is_finite() { n } else { Vec3::ZERO });
    }
    let mut added = Vec::new();
    let mut chords = Vec::new();
    let mut midpoints = HashMap::new();
    let mut result = Vec::with_capacity(src.len() * 2);
    let mut affected = vec![false; verts.len()];
    let normal = |i: u16| normals[i as usize];
    let mut split = |i: u16, j: u16| -> Option<u16> {
        let (i, j) = (i.min(j), i.max(j));
        if let Some(&k) = midpoints.get(&(i, j)) {
            return Some(k);
        }
        let span = spans.get(&edge(id(i), id(j)))?;
        if span.blocked {
            return None;
        }
        let (n, m) = (normal(i), normal(j));
        let dot = n.dot(m);
        if n == Vec3::ZERO || m == Vec3::ZERO || dot < -0.63 || dot > 0.95 {
            return None;
        }
        let d = at(j) - at(i);
        // Circular arc sagitta. Project out the length along the branch,
        // so a long diagonal gets the same bulge as its short cross-section.
        let bend = d.dot(m - n);
        let bisector = (n + m).normalize_or_zero();
        let rise = bend / (4.0 * (1.0 + (0.5 + 0.5 * dot).sqrt()));
        if !rise.is_finite() || rise < (if second { 0.032 } else { 0.006 }) || span.face.dot(bisector) < 0.40 {
            return None;
        }
        let lift = rise.min(0.23).min(0.26 * d.length());
        let pos = at(i) + d * 0.5 + bisector * lift;
        let a = verts[i as usize];
        let b = verts[j as usize];
        let len = (Vec3::from(a.normal).length() + Vec3::from(b.normal).length()) * 0.5;
        let k = u16::try_from(verts.len() + added.len()).ok()?;
        chords.push((edge(id(i), id(j)), (at(i) + at(j)) * 0.5));
        let light = lit_normal(Vec3::from(a.normal) + Vec3::from(b.normal), bisector, len);
        added.push(halfway(a, b, pos, light));
        affected[i as usize] = true;
        affected[j as usize] = true;
        midpoints.insert((i, j), k);
        Some(k)
    };
    let mut checks = Vec::new();
    for tri in src.as_chunks::<3>().0 {
        let begin = result.len();
        let cuts: [_; 3] = std::array::from_fn(|k| split(tri[k], tri[(k + 1) % 3]));
        let count = cuts.iter().flatten().count();
        if count == 0 {
            result.extend(tri);
            continue;
        }
        // Rotate the triangle so any split edges come first. Winding is unchanged.
        let k = match count {
            1 => cuts.iter().position(Option::is_some).unwrap(),
            2 => (cuts.iter().position(Option::is_none).unwrap() + 1) % 3,
            _ => 0,
        };
        let [a, b, c] = [tri[k], tri[(k + 1) % 3], tri[(k + 2) % 3]];
        let x = cuts[k].unwrap();
        if let Some(y) = cuts[(k + 1) % 3] {
            result.extend([x, b, y]);
            if let Some(z) = cuts[(k + 2) % 3] {
                result.extend([a, x, z, z, x, y, z, y, c]);
            } else if at(a).distance_squared(at(b)) < at(c).distance_squared(at(b)) {
                result.extend([a, x, y, a, y, c]);
            } else {
                result.extend([a, x, c, x, y, c]);
            }
        } else {
            result.extend([a, x, c, x, b, c]);
        }
        checks.push((*tri, begin..result.len()));
    }
    if added.is_empty() || verts.len() + added.len() >= u16::MAX as usize {
        return 0;
    }
    // A fork can contain very narrow triangles. If a new face would fold,
    // flatten its arcs on both sides of every UV seam and recheck neighbours.
    for attempt in 0..8 {
        let get = |i: u16| {
            if (i as usize) < verts.len() { at(i) } else { Vec3::from(added[i as usize - verts.len()].pos) }
        };
        let mut flatten = std::collections::HashSet::new();
        for &(tri, ref range) in &checks {
            let [a, b, c] = tri.map(at);
            let axis = (b - a).cross(c - a);
            for part in result[range.clone()].as_chunks::<3>().0 {
                let [u, v, w] = part.map(get);
                if axis.length_squared() > 1e-10 && axis.dot((v - u).cross(w - u)) < 0.035 * axis.length_squared() {
                    for &i in part {
                        if let Some(k) = (i as usize).checked_sub(verts.len()) {
                            flatten.insert(chords[k].0);
                        }
                    }
                }
            }
        }
        if flatten.is_empty() {
            break;
        }
        if attempt == 7 {
            return 0;
        }
        for (v, (key, centre)) in added.iter_mut().zip(&chords) {
            if flatten.contains(key) {
                v.pos = centre.to_array();
            }
        }
    }
    for (i, v) in m.vertices.iter_mut().enumerate() {
        if affected[i] {
            let old = Vec3::from(v.normal);
            v.normal = lit_normal(old, normals[i], old.length()).to_array();
        }
    }
    m.vertices.extend(added);
    m.strip = false;
    m.indices = result;
    (m.indices.len() - src.len()) / 3
}

/// Limit refinement to the seven standing tree families used by the two forests.
/// The caller has already built collision and checked the active zone.
pub(crate) fn refine(scene: &mut ZoneScene) -> usize {
    let mut extra = 0;
    // Placements reference the medium variant. Resolve the same near band
    // as the renderer and keep the cheaper geometry on distant trees.
    let names: std::collections::HashSet<_> = scene.meshes.iter().map(|m| m.name.as_str()).collect();
    let near: std::collections::HashSet<String> = scene
        .placements
        .iter()
        .filter(|p| {
            matches!(
                p.name.as_str(),
                "_ron_w01_m" | "_ron_w02_m" | "_ron_w03_m" | "_ron_w04_m" | "_ron_w05_m" | "_ron_w06_m" | "_ron_w10_m"
            )
        })
        .map(|p| p.lod_names(|n| names.contains(n))[2].to_string())
        .collect();
    for mesh in &mut scene.meshes {
        if !near.contains(&mesh.name) {
            continue;
        }
        let mut count = 0;
        for m in &mut mesh.models {
            let Some(tex) = scene.textures.iter().find(|t| t.name == m.texture) else { continue };
            let src = if m.strip { super::strip_to_list(&m.indices) } else { m.indices.clone() };
            let mut leaf = super::leafy_vertices(&m.vertices, &src, tex.rgba(), tex.width, tex.height);
            let trunk = (-mesh.min[1] * 0.49).clamp(1.0, 8.0);
            #[cfg(test)]
            let before = src.len() / 3;
            let first = tessellate(m, &leaf, false, trunk);
            if first > 0 {
                leaf.resize(m.vertices.len(), false);
                let second = tessellate(m, &leaf, true, trunk);
                #[cfg(test)]
                println!("MESH {} {} +{} +{}", mesh.name, before, first, second);
                count += first + second;
            }
        }
        #[cfg(test)]
        println!("ROUNDED {} +{} triangles", mesh.name, count);
        extra += count;
    }
    extra
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_indices_leave_the_model_intact() {
        let mut m = Model {
            texture: String::new(),
            blending: 0,
            vertices: vec![Vertex::default(); 3],
            indices: vec![0, 1, 4],
            strip: false,
        };
        assert_eq!(tessellate(&mut m, &[false; 3], false, 0.), 0);
        assert_eq!(m.indices, [0, 1, 4]);
    }

    #[test]
    fn cylinder() {
        let mut m = Model { texture: String::new(), blending: 0, vertices: vec![], indices: vec![], strip: false };
        for side in 0..4u16 {
            let k = side * 4;
            let a = std::f32::consts::FRAC_PI_2 * side as f32;
            let n = Vec3::new(a.cos(), 0.0, a.sin());
            let r = Vec3::new(-n.z, 0.0, n.x);
            for (x, y) in [(-1., 0.), (1., 0.), (-1., 10.), (1., 10.)] {
                m.vertices.push(Vertex {
                    pos: (n + r * x + Vec3::Y * y).to_array(),
                    normal: n.to_array(),
                    uv: [x, y],
                    color: 0xff807060,
                    ..Default::default()
                });
            }
            m.indices.extend([k, k + 1, k + 2, k + 2, k + 1, k + 3]);
        }
        assert_eq!(tessellate(&mut m, &[true; 16], false, 0.0), 0);
        assert_eq!(tessellate(&mut m, &[false; 16], false, 0.0), 16);
        // Four square faces, split into two triangles each, now wrap a curved shell.
        for face in m.indices.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|i| Vec3::from(m.vertices[i as usize].pos));
            assert!((b - a).cross(c - a).dot(a) < 0.0);
        }
        for v in &m.vertices[16..] {
            assert!((Vec3::from(v.pos).with_y(0.0).length() - 1.23).abs() < 0.001);
            assert_eq!(v.color, 0xff807060);
            assert!(v.uv[0].abs() < 0.001);
        }
    }
}
