//! Oriel's portrait, sculpted in the rest frame of her own HD head.
//! The atlas is mirrored. Share indices along each edge but interpolate UVs
//! per triangle, since there are two paints at the alar crease.
use crate::dat::character::{self, Character, Corner, Influence, MeshPart};
use glam::{Vec3, vec3};
use std::collections::{BTreeMap, BTreeSet};

const HEAD: usize = 57;
const CONTROL: [usize; 9] = [4, 5, 6, 8, 15, 19, 28, 29, 30];

#[derive(Clone, Copy)]
struct Knot {
    p: Vec3,
    n: Vec3,
    weight: f32,
}
fn halfway(a: Corner, b: Corner, knots: &mut Vec<Knot>, edges: &mut BTreeMap<(u16, u16), u16>) -> Corner {
    let key = (a.vertex.min(b.vertex), a.vertex.max(b.vertex));
    let vertex = *edges.entry(key).or_insert_with(|| {
        let [l, r] = [key.0, key.1].map(|i| knots[i as usize]);
        let i = knots.len() as u16;
        knots.push(Knot {
            p: (l.p + r.p) * 0.5,
            n: (l.n + r.n).normalize_or_zero(),
            weight: (l.weight + r.weight) * 0.5,
        });
        i
    });
    Corner { vertex, uv: [(a.uv[0] + b.uv[0]) * 0.5, (a.uv[1] + b.uv[1]) * 0.5] }
}

// Refine only the moving patch. A face with one interior corner is split
// into three, leaving its outside edge whole and the eyelids and lips fixed.
fn refine(tris: &mut Vec<[Corner; 3]>, knots: &mut Vec<Knot>, relax: f32) {
    let mut edges = BTreeMap::new();
    for mut tri in std::mem::take(tris) {
        let moving = tri.map(|v| knots[v.vertex as usize].weight > 0.);
        let Some(k) = moving.iter().position(|&w| w) else {
            tris.push(tri);
            continue;
        };
        tri.rotate_left(k);
        let [a, b, c] = tri;
        let ab = halfway(a, b, knots, &mut edges);
        let ca = halfway(c, a, knots, &mut edges);
        tris.push([a, ab, ca]);
        if knots[b.vertex as usize].weight > 0. || knots[c.vertex as usize].weight > 0. {
            let bc = halfway(b, c, knots, &mut edges);
            tris.extend([[b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
        } else {
            tris.extend([[ab, b, c], [ab, c, ca]]);
        }
    }
    let mut around = vec![BTreeSet::new(); knots.len()];
    for t in tris.iter() {
        let [a, b, c] = t.map(|v| v.vertex as usize);
        for (i, j) in [(a, b), (b, c), (c, a)] {
            around[i].insert(j);
            around[j].insert(i);
        }
    }
    let prev = knots.clone();
    for (v, ring) in knots.iter_mut().zip(around) {
        if v.weight == 0. {
            continue;
        }
        let seam = v.p.z.abs() < 0.001;
        let mut sum = Vec3::ZERO;
        let mut count = 0.;
        for j in ring {
            let p = prev[j].p;
            sum += p;
            count += 1.;
            if seam && p.z.abs() >= 0.001 {
                sum += vec3(p.x, p.y, -p.z);
                count += 1.;
            }
        }
        v.p = v.p.lerp(sum / count, relax * (v.weight * 2.).min(1.));
        if seam {
            v.p.z = 0.;
        }
    }
}

// A smooth cross-section rather than an edge running from the inner
// canthus to the wing. Only change depth here. At the transition the
// outer skin and the little groove above the lip keep their native shape.
fn fair(k: &mut Knot) {
    fn ramp(a: f32, b: f32, x: f32) -> f32 {
        let u = ((x - a) / (b - a)).clamp(0., 1.);
        u * u * (3. - 2. * u)
    }
    fn bell(x: f32) -> f32 {
        (-x * x).exp()
    }
    let h = k.p.x;
    // Fit the alae and the nasal root independently. Work in the original
    // section coordinates at the base so the nostril crease follows the
    // widened wing. Both envelopes vanish at the tip.
    let ala = ramp(58., 66., h) * (1. - ramp(72., 80., h));
    let root = ramp(82., 96., h) * (1. - ramp(103., 110., h));
    let w = k.p.z.abs() / (1. + 0.36 * ala);
    let gate = ramp(59., 68., h) * (1. - ramp(93., 107., h)) * (1. - ramp(7., 15., w)) * ramp(0., 0.61, k.weight);
    if gate <= 0. {
        return;
    }
    // Centreline and tangents, one Hermite span at a time, in millimetres.
    let profile = [
        (58., 92.2, -0.21),
        (62., 92.4, 0.33),
        (68., 94.9, 0.59),
        (74., 99.15, 0.58),
        (78.8, 100.54, 0.),
        (82., 99.68, -0.55),
        (88., 93.18, -1.23),
        (98., 82.3, -0.89),
        (108., 76.7, -0.28),
    ];
    let mut centre = -k.p.y;
    for s in profile.windows(2) {
        let (a, b, t) = s[0];
        let (c, d, q) = s[1];
        if h >= a && h <= c {
            let f = (h - a) / (c - a);
            centre = b + (d - b) * f * f * (3. - 2. * f) + (c - a) * f * (1. - f) * ((1. - f) * t - f * q);
            break;
        }
    }
    let base = 74.45 + 17.7 / (1. + ((h - 77.) / 5.3).exp());
    let radius = 6.18 + 1.04 * bell((h - 77.) / 4.8) - 2.4 * bell((h - 67.) / 4.);
    let radius = radius * (1. - 0.212 * root);
    let bridge = base + (centre - base) * bell(w / radius) - 0.011 * w * w;
    let wing = 2.5 * bell((h - 71.8) / 3.65) * bell((w - 8.95) / 3.15);
    let crease = 1.21 * bell((h - 68. - w * 0.16) / 1.43) * bell((w - 5.45) / 2.14);
    k.p.y += (-(bridge + wing - crease) - k.p.y) * gate * 0.938;
}

fn half(part: &mut MeshPart, bones: &[character::BoneXf]) {
    let h = bones[HEAD];
    let inv = h.q.conjugate();
    let mut knots: Vec<_> = character::skin(part, bones)
        .into_iter()
        .map(|(p, n)| Knot { p: inv * (p - h.t) * 1000., n: inv * n, weight: 0. })
        .collect();
    // These two adjacent atlas triangles used to run along the edge
    // of a transparent hair swatch. Keep their support in the skin island
    // and keep their shared edge registered at every mip level.
    for (id, group) in part.groups.iter_mut().enumerate() {
        if id != 0 && id != 4 {
            continue;
        }
        for triangle in &mut group.triangles {
            for uv in triangle {
                let [x, y] = uv.uv.map(|k| k * 1024.);
                if (460.0..=549.).contains(&x) && (713.0..=909.).contains(&y) {
                    uv.uv[0] -= ((x - 460.) / 42.).clamp(0., 1.) * 32.0 / 1024.;
                }
            }
        }
    }
    let sign = knots[19].p.z.signum();
    for i in CONTROL {
        knots[i].weight = 1.;
    }
    // x runs up the head, -y comes forward, |z| measures the half-width in mm.
    // 19 supports the outer wing and 28 sits between the eyes. Match the
    // skin and its painted crease to the wider base, leaving the tip,
    // inner eye corners, lips and midline projection alone.
    for (i, p) in [
        (4, vec3(101.55, -79.3, 0.)),
        (15, vec3(90.0, -90.8, 0.)),
        (5, vec3(81.2, -101.3, 0.)),
        (6, vec3(71.5, -98.1, 0.)),
        (8, vec3(61.4, -91.7, 0.)),
        (19, vec3(67.6, -88.35, 15.36 * sign)),
        (28, vec3(98.8, -75.4, 4.30 * sign)),
        (29, vec3(78.4, -99.25, 4.7 * sign)),
        (30, vec3(85.2, -74.6, 14.5 * sign)),
    ] {
        knots[i].p = p;
    }
    // Round the chin, jaw angle and the cheek-to-chin transition. Preserve the
    // UV break on the lip seam, the neck joint and the edge beside each ear.
    for i in [18, 34, 96, 97, 100, 101, 102, 104, 105, 106, 107, 108, 109, 110, 111, 112] {
        knots[i].weight = match i {
            18 | 104 | 107 | 108 => 0.097,
            34 | 96 | 97 => 0.159,
            100 | 101 | 102 => 0.241,
            _ => 0.277,
        };
    }
    // Slightly lower the arch of the eye and round it toward its outer
    // corner. The last two copies form the upper lash at the rim.
    let rim = [
        (136, 1.01),
        (137, 1.01),
        (138, 1.01),
        (148, 1.047),
        (91, 1.618),
        (92, 1.618),
        (93, 1.618),
        (94, 1.639),
        (60, -0.295),
        (61, -0.295),
        (131, -0.13),
        (132, -0.13),
    ];
    for (j, drop) in rim {
        knots[j].p.x -= drop;
    }
    knots[101].p.x += 0.63;
    knots[112].p.x += 0.352;
    let tris = &mut part.groups[0].triangles;
    let original = knots.len();
    for blend in [0.164, 0.29, 0.32] {
        refine(tris, &mut knots, blend);
    }
    for k in &mut knots {
        fair(k);
        if k.weight > 0. && k.p.x < 49. && k.p.y < -49. {
            // Keep the mouth corners still. Shape a lip shelf, a broad
            // indentation above the chin, then turn gently into the throat.
            let w = k.p.z.abs();
            let h = k.p.x;
            let d = -k.p.y;
            let bell = |x: f32| (-x * x).exp();
            let amplitude = (k.weight * 8.).min(1.) * ((d - 49.) / 25.).clamp(0., 1.);
            let middle = bell(w / 17.38);
            let pad = bell((h - 19.7) / 9.34);
            let hollow = bell((h - 35.9) / 6.32);
            let jaw = bell((h - 7.1) / 7.93);
            let under = bell((d - 86.) / 10.24);
            k.p.y += amplitude * middle * (2.87 * hollow + 0.07 * pad + 2.06 * jaw);
            k.p.x += amplitude * jaw * (0.94 * bell(w / 7.1) + 1.398 * bell((w - 13.4) / 8.3) - 0.714 * under);
            k.p.z += amplitude * pad * bell((w - 22.5) / 8.93) * 0.971 * k.p.z.signum();
        }
    }
    for (j, _) in rim {
        knots[j].weight = 0.00001;
    }
    surface(part, 0, knots, original, h);
}

fn surface(part: &mut MeshPart, group: usize, knots: Vec<Knot>, original: usize, h: character::BoneXf) {
    let mut sums = vec![Vec3::ZERO; knots.len()];
    for tri in part.groups[group].triangles.iter() {
        let v = tri.map(|c| c.vertex as usize);
        for j in 0..3 {
            let i = v[j];
            if knots[i].weight == 0. {
                continue;
            }
            let p = knots[i].p;
            let u = knots[v[(j + 1) % 3]].p - p;
            let w = knots[v[(j + 2) % 3]].p - p;
            let n = u.cross(w).normalize_or_zero();
            // Both auricles have continuous inward winding. A per-vertex
            // vote from the old shared rim folds the tips inside out on
            // one side of the ear, where the original normals face away.
            let outward = if group == 4 { -n } else { n * n.dot(knots[i].n).signum() };
            sums[i] += outward * u.angle_between(w);
        }
    }
    for (i, (v, mut normal)) in knots.into_iter().zip(sums).enumerate() {
        if v.weight == 0. {
            continue;
        }
        if v.p.z.abs() < 0.001 {
            normal.z = 0.;
        }
        let t = (v.weight * 1.6).clamp(0., 1.);
        let normal = v.n.lerp(normal.normalize_or_zero(), 0.91 * t * t * (3. - 2. * t)).normalize_or_zero();
        let inf = Influence { bone: HEAD, weight: 1., pos: v.p * 0.001 / h.s, normal };
        if i < original {
            part.vertices[i] = vec![inf];
        } else {
            part.vertices.push(vec![inf]);
        }
    }
}

// Keep the rim shared with the face. Round the paper-flat interior away
// from the six contact edges. The leading upper margin stays in front of it
// through a full blink. All distances below are in head-local mm.
fn meniscus(part: &mut MeshPart, bones: &[character::BoneXf]) {
    let border = [63usize, 137, 91, 135, 132, 60];
    if part.groups.get(3).is_none_or(|g| {
        g.triangles.len() != 4 || g.triangles.iter().flatten().any(|c| !border.contains(&(c.vertex as usize)))
    }) {
        return;
    }
    let h = bones[HEAD];
    let inv = h.q.conjugate();
    let mut knots: Vec<_> = character::skin(part, bones)
        .into_iter()
        .map(|(p, n)| Knot { p: inv * (p - h.t) * 1000., n: inv * n, weight: 0. })
        .collect();
    let original = knots.len();
    let tris = &mut part.groups[3].triangles;
    let old = std::mem::take(tris);
    let mut shared = BTreeMap::new();
    let mut sides = BTreeSet::new();
    for tri in &old {
        for i in 0..3 {
            let a = tri[i].vertex;
            let b = tri[(i + 1) % 3].vertex;
            let edge = (a.min(b), a.max(b));
            if !sides.insert(edge) {
                sides.remove(&edge);
            }
        }
    }
    for trio in old {
        let [p, q, r] = trio.map(|c| knots[c.vertex as usize]);
        let centre = Corner {
            vertex: knots.len() as u16,
            uv: std::array::from_fn(|j| (trio[0].uv[j] + trio[1].uv[j] + trio[2].uv[j]) / 3.),
        };
        knots.push(Knot { p: (p.p + q.p + r.p) / 3., n: (p.n + q.n + r.n).normalize_or_zero(), weight: 1. });
        for j in 0..3 {
            let a = trio[j];
            let b = trio[(j + 1) % 3];
            if sides.contains(&(a.vertex.min(b.vertex), a.vertex.max(b.vertex))) {
                tris.push([a, b, centre])
            } else {
                let through = halfway(a, b, &mut knots, &mut shared);
                knots[through.vertex as usize].weight = 1.;
                tris.extend([[a, through, centre], [through, b, centre]]);
            }
        }
    }
    for t in [0.072, 0.089] {
        refine(tris, &mut knots, t);
    }
    let rim: Vec<_> = sides.iter().map(|(a, b)| (knots[*a as usize].p, knots[*b as usize].p)).collect();
    for n in &mut knots[original..] {
        let mut edge = 30f32;
        for &(a, b) in &rim {
            let f = ((n.p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            edge = edge.min(n.p.distance(a.lerp(b, f)));
        }
        let x = (n.p.z.abs() - 30.7) / 14.11;
        let y = (n.p.x - 97.84) / 7.1;
        let lens = (-0.842 * x * x - 0.67 * y * y).exp();
        let span = (edge / 6.42).min(1.);
        let bulge = (2. - span) * span * (1.16 + 1.07 * lens);
        n.p.y -= bulge;
        n.p.z += n.p.z.signum() * bulge * 0.158;
    }
    surface(part, 3, knots, original, h);
}

// Fair only the interior of the crown. The seams to the ear, the
// transparent fringe edge and both ties stay on their original anchors.
fn scalp(part: &mut MeshPart, bones: &[character::BoneXf]) {
    const CAP: [usize; 19] = [1, 21, 22, 25, 40, 41, 42, 44, 45, 47, 48, 49, 52, 58, 59, 64, 65, 69, 119];
    if part.groups.get(2).is_none_or(|g| g.triangles.len() != 41) {
        return;
    }
    let h = bones[HEAD];
    let inv = h.q.conjugate();
    let mut knots: Vec<_> = character::skin(part, bones)
        .into_iter()
        .map(|(p, n)| Knot { p: inv * (p - h.t) * 1000., n: inv * n, weight: 0. })
        .collect();
    let original = knots.len();
    // Do not subdivide an edge attached to a different joint. A moving
    // tie at the nape keeps its original skin weights.
    let pinned = |v: usize| part.vertices[v].iter().any(|k| k.bone != HEAD && k.weight > 0.00001);
    for j in CAP {
        let tied = part.groups[2]
            .triangles
            .iter()
            .any(|tri| tri.iter().any(|v| v.vertex as usize == j) && tri.iter().any(|v| pinned(v.vertex as usize)));
        if !tied {
            knots[j].weight = 1.;
        }
    }
    let center = vec3(83., 18., 0.);
    let group = &mut part.groups[2].triangles;
    for relax in [0.232, 0.336, 0.39] {
        refine(group, &mut knots, relax);
    }
    for k in &mut knots {
        if k.weight > 0. {
            let cap = ((k.p.x - 111.) / 60.).clamp(0., 1.);
            // A small outward correction for the shrinkage of the smoothing.
            let delta = (k.p - center).normalize_or_zero();
            k.p += delta * (cap * k.weight * 3.27);
        }
    }
    surface(part, 2, knots, original, h);
}

// The old socket read as six straight cuts, especially when the glint
// travelled across it. Build one curved edge shared by the lid, lashes
// and clear cornea. Author in the right half and reflect as a unit.
fn cilium(part: &mut MeshPart, bones: &[character::BoneXf]) -> bool {
    const E: [usize; 6] = [63, 137, 91, 135, 132, 60];
    const F: [usize; 6] = [62, 136, 92, 134, 131, 61];
    const L: [usize; 6] = [93, 94, 133, 138, 147, 148];
    const N: usize = 9;
    const P: usize = N * 6;
    if part.groups.get(3).is_none_or(|g| {
        g.triangles.len() != 4 || g.triangles.iter().flatten().any(|c| !E.contains(&(c.vertex as usize)))
    }) {
        return false;
    }
    let h = bones[HEAD];
    let local = character::skin(part, bones);
    let side = (h.q.conjugate() * (local[63].0 - h.t)).z.signum();
    let sign = vec3(1., 1., side);
    let old = &part.groups[0].triangles;
    if old.iter().filter(|t| t.iter().all(|c| L.contains(&(c.vertex as usize)))).count() != 4 {
        return false;
    }
    let mut skin = [[0.; 2]; 6];
    let mut globe = skin;
    for i in 0..6 {
        let Some(a) = old.iter().flatten().find(|c| c.vertex as usize == F[i]) else {
            return false;
        };
        let Some(b) = part.groups[3].triangles.iter().flatten().find(|c| c.vertex as usize == E[i]) else {
            return false;
        };
        skin[i] = a.uv;
        globe[i] = b.uv;
        let edge = [F[i], F[(i + 1) % 6]];
        if old.iter().filter(|t| t.iter().filter(|c| edge.contains(&(c.vertex as usize))).count() == 2).count() != 1 {
            return false;
        }
    }
    let points = [
        vec3(95.99, -66.21, 16.92),
        vec3(100.71, -63.89, 22.07),
        vec3(102.42, -60.79, 34.67),
        vec3(97.76, -57.78, 46.28),
        vec3(93.11, -61.13, 40.94),
        vec3(91.61, -64.42, 31.63),
    ];
    let tangent = [
        (vec3(3.28, -0.41, -8.21), vec3(4.38, -0.36, 3.92)),
        (vec3(3.91, 2.27, 6.81), vec3(5.33, 3.04, 9.72)),
        (vec3(-1.67, 2.93, 12.21), vec3(-1.7, 2.97, 12.36)),
        (vec3(-8.32, 1.41, 9.86), vec3(-5.97, -4.87, -4.21)),
        (vec3(-2.92, -2.31, -6.74), vec3(-3.78, -3.01, -8.82)),
        (vec3(0.06, -2.32, -9.23), vec3(0.11, -4.07, -16.42)),
    ];
    let mut rim = [Vec3::ZERO; P];
    let mut around = [Corner { vertex: 0, uv: [0.; 2] }; P];
    let mut edge = around;
    let mut create = |p: Vec3, n: Vec3, uv: [f32; 2], idx: Option<usize>| {
        let i = idx.unwrap_or(part.vertices.len());
        let inf =
            vec![Influence { bone: HEAD, weight: 1., pos: p * sign * 0.001 / h.s, normal: n.normalize_or_zero() }];
        if i == part.vertices.len() {
            part.vertices.push(inf);
        } else {
            part.vertices[i] = inf;
        }
        Corner { vertex: i as u16, uv }
    };
    let middle = vec3(97.86, -66.89, 30.24);
    let pupil = |p: Vec3| vec3((p.x - middle.x) * 0.046, -1., 0.319 + (p.z - middle.z) * 0.037) * sign;
    let mix = |a: [f32; 2], b: [f32; 2], t: f32| std::array::from_fn(|i| a[i] + t * (b[i] - a[i]));
    for j in 0..P {
        let k = j / N;
        let i = (k + 1) % 6;
        let t = (j % N) as f32 / N as f32;
        let s = 1. - t;
        let p = points[k].lerp(points[i], t * t * (3. - 2. * t)) + t * s * (s * tangent[k].1 - t * tangent[i].0);
        rim[j] = p;
        let n = h.q.conjugate() * local[F[k]].1.lerp(local[F[i]].1, t);
        let id = |v| if j % N == 0 { Some(v) } else { None };
        around[j] = create(p, n, mix(skin[k], skin[i], t), id(F[k]));
        edge[j] = create(p, pupil(p), mix(globe[k], globe[i], t), id(E[k]));
    }
    let t0 = &mut part.groups[0].triangles;
    let mut additions = Vec::new();
    t0.retain(|tri| {
        if tri.iter().all(|c| L.contains(&(c.vertex as usize))) {
            return false;
        }
        for i in 0..3 {
            let a = tri[i].vertex as usize;
            let b = tri[(i + 1) % 3].vertex as usize;
            if let Some(k) = (0..6).find(|&k| (a == F[k] && b == F[(k + 1) % 6]) || (b == F[k] && a == F[(k + 1) % 6]))
            {
                for j in k * N..k * N + N {
                    let mut t = [around[j], around[(j + 1) % P], tri[(i + 2) % 3]];
                    if a != F[k] {
                        t.swap(0, 1);
                    }
                    additions.push(t);
                }
                return false;
            }
        }
        true
    });
    t0.extend(additions);
    let tri = |a, b, c| if side < 0. { [a, b, c] } else { [a, c, b] };
    let dye = [188. / 1024., 568. / 1024.];
    let mut last: Option<[Corner; 2]> = None;
    for j in 0..=3 * N {
        let a = j as f32 / (3 * N) as f32;
        let arch = (a * std::f32::consts::PI).sin().max(0.);
        let tan = (rim[j + 1] - rim[(j + P - 1) % P]).normalize_or_zero();
        let lift = vec3(tan.z, 0., -tan.x);
        let band = 0.018 + arch.powf(0.72) * (0.269 + 0.73 * a);
        let p = rim[j];
        let q = p + vec3(0., -0.94 - 2.29 * arch, 0.597 + 0.82 * a) * arch + lift * band;
        let n = vec3(-1., -0.33, -0.2) * sign;
        let row = [create(p, n, dye, None), create(q, n, dye, None)];
        if let Some([b, c]) = last {
            t0.extend([tri(c, b, row[0]), tri(row[0], row[1], c)]);
        }
        if j >= 4 && j < 3 * N {
            let sweep = a * a;
            let mut l = row;
            let length = (0.53 + 0.63 * arch + 0.51 * a) * (0.81 + 0.129 * (j as f32 * 4.39).cos());
            let u = j as f32 * 1.347;
            let root = q.lerp(p, 0.34);
            for step in 0..=4 {
                let t = step as f32 * 0.25;
                let radius = (0.114 + 0.013 * u.cos()) * (1.0 - t * 0.946);
                let d = root
                    + vec3(0.121 * t + 0.84 * t * t, -2.17 * t, (0.29 + 1.51 * sweep + 0.176 * u.sin()) * t) * length;
                let strand = [create(d - tan * radius, n, dye, None), create(d + tan * radius, n, dye, None)];
                if step > 0 {
                    t0.extend([tri(l[0], l[1], strand[0]), tri(strand[0], l[1], strand[1])]);
                }
                l = strand;
            }
        }
        last = Some(row);
    }
    let globe = &mut part.groups[3].triangles;
    globe.clear();
    let uv = |p: Vec3| [(619.2 + (p.x - middle.x) * 8.34) / 1024., (745.7 + (p.z - middle.z) * 8.927) / 1024.];
    let hub = create(middle, pupil(middle), uv(middle), None);
    let mut inner = [hub; P];
    for step in 1..=10 {
        let t = step as f32 * 0.1;
        let z = ((t - 0.672) / 0.328).clamp(0., 1.);
        let mut outer = edge;
        if step != 10 {
            for j in 0..P {
                let mut p = middle.lerp(rim[j], t);
                let y = (p.z - middle.z) * 0.293 + (p.x - middle.x) * 0.096;
                p.y = middle.y + y + (p.y - middle.y - y) * t;
                outer[j] = create(p, pupil(p), mix(uv(p), edge[j].uv, z * z * (3. - 2. * z)), None);
            }
        }
        for j in 0..P {
            let k = (j + 1) % P;
            globe.push(tri(inner[j], outer[j], outer[k]));
            if step > 1 {
                globe.push(tri(inner[j], outer[k], inner[k]));
            }
        }
        inner = outer;
    }
    true
}

// The original painted crease is a detached black dash at HD scale.
// Interpolate the adjacent tissue and restore a narrow, soft orbital fold.
fn fold(ch: &mut Character) {
    let Some(name) = ch.face_texture.as_ref() else { return };
    let Some(t) = ch.textures.iter_mut().find(|t| &t.name == name) else { return };
    if (t.width, t.height) != (1024, 1024) {
        return;
    }
    let p = t.rgba_mut();
    let idx = |x: usize, y: usize| 4usize * (1024usize * y + x);
    for x in 145usize..257 {
        let q = (x as f32 - 201.) / 56.;
        let end = (1. - q * q).max(0.);
        let centre = 526.9 + 5.11 * q * q - 1.8 * q;
        for y in 516usize..544 {
            let pos = idx(x, y);
            let rise = (y - 515) as f32 / 29.;
            let worn = (((x as f32 - 197.).abs() - 23.) / 10.).clamp(0., 1.);
            let weight = (1. - worn) * ((y as f32 - 517.) / 6.).clamp(0., 1.) * ((544. - y as f32) / 6.).clamp(0., 1.);
            let shade = (1. - 0.202 * end * (-((y as f32 - centre) * 0.412).powi(2)).exp())
                + 0.074 * end * (-((y as f32 - centre - 4.1) * 0.272).powi(2)).exp();
            for k in 0..3 {
                let before = p[pos + k] as f32;
                let clean = p[idx(x, 515) + k] as f32 * (1. - rise) + p[idx(x, 544) + k] as f32 * rise;
                p[pos + k] = ((before + weight * (clean - before)) * shade).round().clamp(0., 255.) as u8;
            }
        }
    }
    // The same island has a residual painted lash below the true rim.
    // Limit the repair to the dark fragments at the outer corner.
    for y in 594usize..632 {
        for x in 191usize..292 {
            let pos = idx(x, y);
            let ny = (y as f32 - 606.) / 21.;
            let nx = (x as f32 - 252.) / 45.;
            let env = ((1.29 - ny * ny - nx * nx) * 2.34).clamp(0., 1.);
            for k in 0..3 {
                let before = p[pos + k] as f32;
                let clean = p[idx(x, 638) + k] as f32 * (0.752 + 0.053 * ny);
                let up = (clean - before).max(0.);
                p[pos + k] = (before + up * env).round().clamp(0., 255.) as u8;
            }
        }
    }
    t.dxt = None;
}

// The cartilaginous rim follows the long Elvaan ear. The four head
// anchors are shared with the cheek and hair, so keep that neck intact.
// Only the shell distal to these anchors is re-tessellated.
fn pinna(part: &mut MeshPart, bones: &[character::BoneXf]) {
    if part.groups.get(4).is_none_or(|g| {
        g.triangles.len() != 14
            || g.triangles
                .iter()
                .flatten()
                .any(|c| !matches!(c.vertex, 36 | 51 | 53 | 54 | 55 | 57 | 95 | 123 | 124 | 125 | 126))
    }) {
        return;
    }
    let h = bones[HEAD];
    let inv = h.q.conjugate();
    let mut knots: Vec<_> = character::skin(part, bones)
        .into_iter()
        .map(|(p, n)| Knot { p: inv * (p - h.t) * 1000., n: inv * n, weight: 0. })
        .collect();
    let original = knots.len();
    let side = knots[95].p.z.signum();
    for id in [123, 124, 125, 126] {
        knots[id].weight = 0.87;
    }
    knots[95].weight = 0.079;
    knots[95].p += vec3(2.83, -1.22, 3.24 * side);
    knots[124].p += vec3(4.26, -1.53, 0.18 * side);
    knots[123].p += vec3(-1.14, -1.63, 1.72 * side);
    knots[126].p += vec3(-0.71, -1.41, 0.96 * side);
    for t in [0.102, 0.184, 0.213, 0.246] {
        refine(&mut part.groups[4].triangles, &mut knots, t);
    }
    for k in &mut knots {
        if k.weight <= 0. {
            continue;
        }
        let x = k.p.z.abs();
        let h = k.p.x;
        let d = k.p.y;
        let t = ((x - 86.) / 78.).clamp(0., 1.);
        let f = (k.weight * 2.17).min(1.);
        let lip = 88.7 - 2.1 * t - 10.42 * t * t;
        let lo = 39.6 + 23.85 * t + 14.87 * t * t;
        let e = (1. - t * t) * f;
        let ridge = |v: f32| (-v * v).exp();
        let b = (t * std::f32::consts::PI).sin();
        let front = ((24. + (x - 112.) * 0.379 - d) * 0.114).clamp(0., 1.);
        let arch = lip - h;
        let fold = ridge((arch - 5.4) / 3.32);
        let rim = ridge((arch - 13.47) / 5.71);
        let curl = ridge((arch - 23.51 + 6. * b) / 3.94);
        let lower = ridge((h - lo - 4.8) / 6.9);
        let basin = ridge((h - 68.) / 11.) * ridge((x - 99.) / 17.);
        k.p.y += e * front * (-5.43 * fold + 2.31 * rim - 2.57 * curl - 2.21 * lower + 3.41 * basin);
        k.p.x += e * (1.67 * ridge(arch / 5.18) - 1.786 * ridge((h - lo) / 6.47));
    }
    surface(part, 4, knots, original, h);
}

pub fn shape(ch: &mut Character) {
    // Refuse a replacement atlas or a changed mesh rather than sculpting
    // by vertex index on a different head.
    if !ch.face_texture.as_deref().is_some_and(|name| name.ends_with("ef_h81_1"))
        || ch.parts.len() < 2
        || ch.skeleton.bones.len() <= HEAD
    {
        return;
    }
    let bones = character::pose(&ch.skeleton, &[]);
    for (index, p) in ch.parts[..2].iter().enumerate() {
        let Some(g) = p.groups.first() else { return };
        if p.vertices.len() < 149
            || g.triangles.get(20).map(|t| t.map(|c| c.vertex)) != Some([[28, 29, 15], [28, 15, 29]][index])
            || g.triangles.get(66).map(|t| t.map(|c| c.vertex)) != Some([[19, 29, 28], [19, 28, 29]][index])
        {
            return;
        }
        let h = bones[HEAD];
        let test = h.q.conjugate() * (character::skin(p, &bones)[19].0 - h.t) * 1000.;
        if test.abs().distance(vec3(65.016, 86.689, 16.049)) > 0.12 {
            return;
        }
    }
    // Subdivide in identical order, restoring mirrored winding afterwards.
    half(&mut ch.parts[0], &bones);
    let other = &mut ch.parts[1];
    for t in &mut other.groups[0].triangles {
        t.swap(1, 2);
    }
    half(other, &bones);
    for t in &mut other.groups[0].triangles {
        t.swap(1, 2);
    }
    for p in &mut ch.parts[..2] {
        scalp(p, &bones);
        pinna(p, &bones);
        if !cilium(p, &bones) {
            meniscus(p, &bones);
        }
    }
    fold(ch);
    println!("Oriel, front of eye {} triangles", ch.parts[0].groups[3].triangles.len());
    println!("Oriel crown {} triangles", ch.parts[0].groups.get(2).map_or(0, |g| g.triangles.len()));
    println!(
        "Oriel: sculpted portrait, {} face triangles",
        ch.parts[..2].iter().map(|p| p.groups[0].triangles.len()).sum::<usize>()
    );
}
