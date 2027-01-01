//! Resolve shared planes once, while the offline scene is built. Smaller
//! applied details sit proud of a broader substrate. Never move neighbouring
//! pavers which only share an edge, or bias the depth of the whole scene.
use crate::dat::zone::{Model, Vertex};
use glam::{Vec2, Vec3};
use std::collections::BTreeMap;

pub(super) fn moving(v: &Vertex) -> bool {
    matches!(v.color>>24,28..=111 | 129..=191 | 240 | 244 | 246 | 248..=251 | 253 | 254)
        || (v.uv[0] + 166.).abs() < 0.02
}

struct Face {
    mesh: u32,
    start: u16,
    count: u16,
    normal: Vec3,
    area: f32,
    lo: Vec3,
    hi: Vec3,
}
impl Face {
    fn vertices<'a>(&self, models: &'a [Model]) -> &'a [Vertex] {
        &models[self.mesh as usize].vertices[self.start as usize..][..self.count as usize]
    }
}
fn overlaps(a: &[Vertex], b: &[Vertex], u: usize, v: usize) -> bool {
    let point = |p: &Vertex| Vec2::new(p.pos[u], p.pos[v]);
    let mut prev = point(a.last().unwrap());
    for p in a {
        let here = point(p);
        let axis = (here - prev).perp();
        prev = here;
        if axis.length_squared() < 1e-12 {
            continue;
        }
        let interval = |poly: &[Vertex]| {
            let mut lo = f32::INFINITY;
            let mut hi = f32::NEG_INFINITY;
            for q in poly {
                let k = (point(q) - here).dot(axis);
                lo = lo.min(k);
                hi = hi.max(k);
            }
            (lo, hi)
        };
        let (s, t) = interval(a);
        let (c, d) = interval(b);
        if t.min(d) - s.max(c) <= 0.00042 * axis.length() {
            return false;
        }
    }
    true
}
const TILE: f32 = 1.54;
fn cell(x: f32) -> i32 {
    (x * TILE).floor() as i32
}
fn bucket(k: usize, x: i32, y: i32) -> u32 {
    (k as u32) << 30 | (x as u32 & 32767) << 15 | y as u32 & 32767
}
pub(super) fn settle(models: &mut [Model]) {
    let mut faces = Vec::new();
    let mut tiles = Vec::new();
    for (i, m) in models.iter().enumerate() {
        let mut start = 0;
        while start < m.indices.len() {
            let base = m.indices[start];
            let mut end = start + 3;
            while end < m.indices.len() && m.indices[end] == base {
                end += 3;
            }
            let count = 2 + (end - start) / 3;
            start = end;
            let verts = &m.vertices[base as usize..][..count];
            if moving(&verts[0]) || count > 12 {
                continue;
            }
            let p = Vec3::from(verts[0].pos);
            let mut lo = p;
            let mut hi = p;
            let mut sum = Vec3::ZERO;
            let mut last = p;
            for q in &verts[1..] {
                let x = Vec3::from(q.pos);
                sum += (last - p).cross(x - p);
                last = x;
                lo = lo.min(x);
                hi = hi.max(x);
            }
            let area = sum.length() * 0.5;
            if area < 0.00026 {
                continue;
            }
            let mut normal = sum / (2. * area);
            if normal.dot(Vec3::from(verts[0].normal)) < 0. {
                normal = -normal
            }
            if verts[1..].iter().any(|q| (Vec3::from(q.pos) - p).dot(normal).abs() > 0.00021) {
                continue;
            }
            let ax = normal.abs();
            let k = if ax.x >= ax.y.max(ax.z) {
                0
            } else if ax.y >= ax.z {
                1
            } else {
                2
            };
            let (u, v) = ((k + 1) % 3, (k + 2) % 3);
            if (cell(hi[u]) - cell(lo[u]) + 1) * (cell(hi[v]) - cell(lo[v]) + 1) > 20000 {
                continue;
            }
            let index = faces.len() as u32;
            faces.push(Face { mesh: i as u32, start: base, count: count as u16, area, normal, lo, hi });
            for x in cell(lo[u])..=cell(hi[u]) {
                for y in cell(lo[v])..=cell(hi[v]) {
                    tiles.push((bucket(k, x, y), index));
                }
            }
        }
    }
    // A directed graph from the smaller element to its support. The face
    // index breaks equal-size ties independently of traversal or camera.
    tiles.sort_unstable();
    let mut links = BTreeMap::<u32, Vec<(u32, f32, f32, f32)>>::new();
    let mut pairs = 0;
    let mut head = 0;
    while head < tiles.len() {
        let key = tiles[head].0;
        let k = (key >> 30) as usize;
        let (u, v) = ((k + 1) % 3, (k + 2) % 3);
        let mut end = head + 1;
        while end < tiles.len() && tiles[end].0 == key {
            end += 1
        }
        for j in head..end {
            let l = tiles[j].1;
            let f = &faces[l as usize];
            for &(_, r) in &tiles[head..j] {
                let h = &faces[r as usize];
                let lo = f.lo.max(h.lo);
                let d = f.hi.min(h.hi) - lo;
                if d[k] < -0.013 || d[u] < 0.00042 || d[v] < 0.00042 {
                    continue;
                }
                if bucket(k, cell(lo[u]), cell(lo[v])) != key || f.normal.dot(h.normal).abs() < 0.999995 {
                    continue;
                }
                let (a, b, m, n) = if f.area <= h.area { (f, h, l, r) } else { (h, f, r, l) };
                let va = a.vertices(models);
                let vb = b.vertices(models);
                // Compare depth at the overlap, not a remote corner.
                // Tilted capitals and mitres can meet in a narrow strip
                // even when their far ends sit on different planes.
                let origin = lo + d * 0.5;
                let da = a.normal / a.normal[k];
                let db = b.normal / b.normal[k];
                let slope = (da - db).abs();
                let spread = (slope[u] * d[u] + slope[v] * d[v]) * 0.5 * a.normal[k].abs();
                if spread > 0.00128 {
                    continue;
                }
                let gap =
                    (da.dot(Vec3::from(va[0].pos) - origin) - db.dot(Vec3::from(vb[0].pos) - origin)) * a.normal[k];
                if gap.abs() > 0.013 + spread {
                    continue;
                }
                if !overlaps(va, vb, u, v) || !overlaps(vb, va, u, v) {
                    continue;
                }
                links.entry(m).or_default().push((n, gap, a.normal[k] / b.normal[k], spread));
                pairs += 1;
            }
        }
        head = end;
    }
    let mut order = links.keys().copied().collect::<Vec<_>>();
    order.sort_by(|&a, &b| faces[b as usize].area.total_cmp(&faces[a as usize].area).then(a.cmp(&b)));
    let mut shifts = vec![0f32; faces.len()];
    let mut moved = 0;
    let mut remain = 0;
    for id in order {
        let a = &faces[id as usize];
        let step = (0.0015 + 0.0021 * a.area.sqrt().min(1.)).min(0.0036);
        let possible = |off: f32| {
            links[&id]
                .iter()
                .all(|&(n, gap, dot, spread)| (gap + off - dot * shifts[n as usize]).abs() >= step * 0.46 + spread)
        };
        if possible(0.) {
            continue;
        }
        let Some(off) = [1., 2., -1., 3., -2., 4., -3., 5.]
            .into_iter()
            .map(|s| step * s)
            .find(|&s| s.abs() <= 0.011 && possible(s))
        else {
            remain += 1;
            continue;
        };
        shifts[id as usize] = off;
        let verts = &mut models[a.mesh as usize].vertices[a.start as usize..][..a.count as usize];
        for v in verts {
            v.pos = (Vec3::from(v.pos) + a.normal * off).to_array();
        }
        moved += 1;
    }
    println!(
        "Static relief: {} planar faces, {pairs} nearby overlaps, {moved} adjusted, {remain} crowded",
        faces.len()
    );
}
