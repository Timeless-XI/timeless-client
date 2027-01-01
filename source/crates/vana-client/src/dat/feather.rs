include!("feather_map.rs");
// Match the HD islands after the original colour isolation pass. Require
// both sides before changing any UVs, leaving other asset packs untouched.
fn fit_feathers(parts: &mut [MeshPart], code: u8, width: u32) {
    let (name, w, entries) = feather_map(code);
    if width != w || entries.is_empty() {
        return;
    }
    let mut changes = Vec::new();
    let mut uses = vec![0; entries.len()];
    for (pi, p) in parts.iter().enumerate() {
        for (gi, g) in p.groups.iter().enumerate() {
            if g.texture.trim() != name {
                continue;
            }
            for (ti, t) in g.triangles.iter().enumerate() {
                let mut uv = t.map(|v| v.uv.map(|f| (f * 65536.).round() as i32));
                // The current F6 atlas pulls one of the six brow triangles
                // inward. Recognize that exact inset on either mirrored half.
                if code == 66 {
                    let pairs = [
                        ([9607, 62999], [9728, 62976]),
                        ([9607, 64459], [9728, 64512]),
                        ([3284, 62999], [3072, 62976]),
                    ];
                    if pairs.iter().all(|(old, _)| uv.contains(old)) {
                        uv = uv.map(|p| pairs.iter().find(|a| a.0 == p).unwrap().1);
                    }
                }
                for order in if p.mirrored {
                    [
                        [0, 2, 1],
                        [0, 1, 2],
                        [2, 1, 0],
                        [1, 0, 2],
                        [1, 2, 0],
                        [2, 0, 1],
                    ]
                } else {
                    [
                        [0, 1, 2],
                        [0, 2, 1],
                        [2, 1, 0],
                        [1, 0, 2],
                        [1, 2, 0],
                        [2, 0, 1],
                    ]
                } {
                    let target = order.map(|i| uv[i]);
                    if let Some((index, (_, new))) = entries
                        .iter()
                        .enumerate()
                        .filter(|(_, e)| {
                            (0..3).all(|i| (0..2).all(|j| (e.0[i][j] - target[i][j]).abs() <= 1))
                        })
                        .min_by_key(|(idx, _)| uses[*idx])
                    {
                        let mut mapped = *new;
                        for k in 0..3 {
                            mapped[order[k]] = new[k];
                        }
                        changes.push((pi, gi, ti, mapped));
                        uses[index] += 1;
                        break;
                    }
                }
            }
        }
    }
    if uses.iter().all(|&u| u == 2) {
        for &(pi, gi, ti, new) in &changes {
            let tri = &mut parts[pi].groups[gi].triangles[ti];
            for (v, uv) in tri.iter_mut().zip(new) {
                v.uv = uv
            }
        }

        for (pi, part) in parts.iter_mut().enumerate() {
            let mut tris: Vec<_> = changes
                .iter()
                .filter(|c| c.0 == pi)
                .map(|c| (c.1, c.2))
                .collect();
            if !tris.is_empty() {
                round_brows(part, &mut tris, 0.117);
                round_brows(part, &mut tris, 0.106);
                feather_edges(part, &tris, code);
            }
        }
    }
}
// Subdivide only the brow island. Ease boundary vertices toward their
// two neighbours, interpolating weighted bind positions and normals.
// Shared face vertices remain untouched.
fn round_brows(part: &mut MeshPart, tris: &mut Vec<(usize, usize)>, amount: f32) {
    use std::collections::BTreeMap;
    let mut edges = BTreeMap::new();
    let mut verts = BTreeMap::new();
    let pair = |a: u16, b: u16| (a.min(b), a.max(b));
    for &(g, i) in tris.iter() {
        let t = part.groups[g].triangles[i];
        for k in 0..3 {
            let v = t[k];
            verts.insert(v.vertex, v);
            *edges
                .entry(pair(v.vertex, t[(k + 1) % 3].vertex))
                .or_insert(0) += 1;
        }
    }
    let mut next = vec![];
    let mut make = |weights: &[(u16, f32)]| {
        let mut inf: Vec<Influence> = vec![];
        let mut uv = [0.; 2];
        for &(id, w) in weights {
            for j in 0..2 {
                uv[j] += verts[&id].uv[j] * w;
            }
            for v in &part.vertices[id as usize] {
                if !inf.iter().any(|a| a.bone == v.bone) {
                    inf.push(Influence {
                        bone: v.bone,
                        ..Default::default()
                    });
                }
                let a = inf.iter_mut().find(|a| a.bone == v.bone).unwrap();
                a.pos += v.pos * w;
                a.normal += v.normal * w;
                a.weight += v.weight * w;
            }
        }
        if inf.len() > 2 {
            return None;
        }
        let vertex = (part.vertices.len() + next.len()) as u16;
        next.push(inf);
        Some(Corner { vertex, uv })
    };
    let mut mids = BTreeMap::new();
    for &(a, b) in edges.keys() {
        let Some(m) = make(&[(a, 0.5), (b, 0.5)]) else {
            return;
        };
        mids.insert((a, b), m);
    }
    let mut rounded = verts.clone();
    for &id in verts.keys() {
        let adj: Vec<_> = edges
            .iter()
            .filter_map(|(&(a, b), &n)| {
                if n != 1 {
                    None
                } else if a == id {
                    Some(b)
                } else if b == id {
                    Some(a)
                } else {
                    None
                }
            })
            .collect();
        if let [a, b] = adj[..] {
            if let Some(new) = make(&[(id, 1. - 2. * amount), (a, amount), (b, amount)]) {
                rounded.insert(id, new);
            }
        }
    }
    part.vertices.extend(next);
    for n in 0..tris.len() {
        let (gi, i) = tris[n];
        let group = &mut part.groups[gi];
        let [a, b, c] = group.triangles[i].map(|v| v.vertex);
        let (ab, bc, ca) = (mids[&pair(a, b)], mids[&pair(b, c)], mids[&pair(c, a)]);
        group.triangles[i] = [rounded[&a], ab, ca];
        for t in [[ab, rounded[&b], bc], [ca, bc, rounded[&c]], [ab, bc, ca]] {
            tris.push((gi, group.triangles.len()));
            group.triangles.push(t);
        }
    }
}
// Tapered guard hairs at the upper edge. The roots follow the weighted
// brow edge itself, so they also move with the expression.
fn feather_edges(p: &mut MeshPart, tris: &[(usize, usize)], code: u8) {
    use std::collections::BTreeMap;
    let mut edges = BTreeMap::new();
    let mut lo = [1_f32; 2];
    let mut hi = [0_f32; 2];
    let mut ids = std::collections::BTreeSet::new();
    for &(g, t) in tris {
        let tri = p.groups[g].triangles[t];
        for i in 0..3 {
            let a = tri[i];
            let b = tri[(i + 1) % 3];
            ids.insert(a.vertex);
            for j in 0..2 {
                lo[j] = lo[j].min(a.uv[j]);
                hi[j] = hi[j].max(a.uv[j]);
            }
            let k = (a.vertex.min(b.vertex), a.vertex.max(b.vertex));
            edges.entry(k).or_insert((0, g, a, b)).0 += 1;
        }
    }
    let u = usize::from(hi[1] - lo[1] > hi[0] - lo[0]);
    let v = 1 - u;
    let coord = |a: Corner, k: usize| (a.uv[k] - lo[k]) / (hi[k] - lo[k]).max(0.00001);
    for id in ids {
        for s in &mut p.vertices[id as usize] {
            s.pos.y -= s.weight
                * match code {
                    31 => 0.00135,
                    30..=48 => 0.00065,
                    _ => 0.00035,
                };
        }
    }
    for (_, (n, g, a, b)) in edges {
        if n != 1 || coord(a, v) + coord(b, v) > 0.78 {
            continue;
        }
        let delta = coord(b, u) - coord(a, u);
        if delta.abs() < 0.035 {
            continue;
        }
        let count = (delta.abs() * 18.).ceil() as usize;
        for j in 0..count {
            let phase = ((j * 19 + code as usize * 7 + a.vertex as usize * 11) % 23) as f32 / 23.;
            let root = (j as f32 + 0.25 + phase * 0.4) / count as f32;
            let spread = 0.165 / count as f32;
            let mut tri = [a; 3];
            for (k, t) in [
                root - spread,
                root + spread,
                (root + 0.092 / delta).clamp(0., 1.),
            ]
            .into_iter()
            .enumerate()
            {
                let mut out: Vec<Influence> = Vec::new();
                for (c, w) in [(a, 1. - t), (b, t)] {
                    for s in &p.vertices[c.vertex as usize] {
                        if !out.iter().any(|i| i.bone == s.bone) {
                            out.push(Influence {
                                bone: s.bone,
                                ..Default::default()
                            });
                        }
                        let x = out.iter_mut().find(|i| i.bone == s.bone).unwrap();
                        x.pos += s.pos * w;
                        x.normal += s.normal * w;
                        x.weight += s.weight * w;
                    }
                }
                if out.len() > 2 {
                    return;
                }
                for s in &mut out {
                    let lift = if k == 2 {
                        0.00015 + phase * 0.00036
                    } else {
                        -0.00021
                    };
                    s.pos.x += lift * s.weight;
                    s.pos.y -= 0.00013 * s.weight;
                }
                let mut uv = std::array::from_fn(|i| a.uv[i] * (1. - t) + b.uv[i] * t);
                uv[v] = lo[v] + (hi[v] - lo[v]) * (0.27 + phase * 0.40);
                tri[k] = Corner {
                    vertex: p.vertices.len() as u16,
                    uv,
                };
                p.vertices.push(out);
            }
            // Reverse the shared boundary direction to preserve the island winding.
            tri.swap(0, 1);
            p.groups[g].triangles.push(tri);
        }
    }
}
