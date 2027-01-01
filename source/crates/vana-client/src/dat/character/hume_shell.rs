//! Rounded Hume auricles. The original front, back and temple stay in
//! their own material and hide groups, including the two-sided hair cards.
use super::{Influence, MeshPart, Vec3, split_fan};
use std::collections::{BTreeMap, BTreeSet};

type P = [f32; 2];
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let q = ((x - a) / (b - a)).clamp(0., 1.);
    q * q * (3. - 2. * q)
}

// Canonical side view. Each landmark is expressed in the same drawing
// space for the mesh and the atlas, regardless of either island's shear.
// Signed elevation is in millimetres. The second value is local occlusion.
pub(crate) fn cartilage([u, v]: P) -> (f32, f32) {
    let s = 4. * u * (1. - u);
    let t = 4. * v * (1. - v);
    let x = (337. + 223. * u) * (1. - v) + (263. + 257. * u) * v + t * (95. * u - 16.);
    let y = (131. - 54. * u - 44. * s) * (1. - v) + (504. - 62. * u + 72. * s / (1. + 1.4 * u)) * v;
    let dome = |a: f32, b: f32, w: f32, h: f32| (-((x - a) / w).powi(2) - ((y - b) / h).powi(2)).exp();
    // A swept, tapering cross section. The radii are specified at the
    // knots so a crease can broaden into the bowl or die out in skin.
    let fold = |pts: &[[f32; 3]]| {
        let mut nearest = 15_f32;
        for q in pts.windows(2) {
            let [ax, ay, w] = q[0];
            let [bx, by, h] = q[1];
            let (dx, dy) = (bx - ax, by - ay);
            let k = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
            let r = w + k * (h - w);
            let d2 = (x - ax - k * dx).powi(2) + (y - ay - k * dy).powi(2);
            nearest = nearest.min(d2 / (r * r));
        }
        (-nearest).exp()
    };
    // The rolled helix has a fine inside edge and a much softer outside.
    let rim = fold(&[
        [390., 173., 17.],
        [393., 139., 14.],
        [409., 110., 15.],
        [435., 92., 16.],
        [463., 80., 18.],
        [493., 76., 19.],
        [527., 84., 20.],
        [555., 102., 22.],
        [576., 131., 23.],
        [587., 167., 25.],
        [591., 210., 26.],
        [588., 255., 26.],
        [577., 298., 26.],
        [560., 340., 25.],
        [534., 384., 23.],
        [503., 422., 23.],
        [472., 446., 18.],
    ]);
    let groove = fold(&[
        [401., 151., 9.],
        [412., 127., 11.],
        [436., 108., 13.],
        [465., 97., 14.],
        [491., 94., 14.],
        [520., 101., 14.],
        [545., 118., 13.],
        [559., 143., 11.],
        [564., 175., 11.],
        [565., 220., 11.],
        [560., 267., 12.],
        [550., 309., 12.],
        [531., 351., 11.],
        [506., 389., 9.],
        [487., 409., 7.],
    ]);
    let shell = dome(487., 172., 79., 70.);
    let triangle = dome(449., 153., 41., 31.);
    // Two crura flow into one convex stem and turn back into the antitragus.
    let upper = fold(&[[471., 121., 17.], [491., 157., 27.], [511., 205., 35.], [523., 250., 32.]]);
    let lower = fold(&[[411., 184., 14.], [433., 199., 19.], [470., 219., 24.], [509., 245., 30.]]);
    let stem = fold(&[
        [518., 237., 33.],
        [527., 271., 32.],
        [524., 302., 28.],
        [510., 335., 26.],
        [487., 358., 23.],
        [449., 374., 20.],
        [419., 388., 22.],
    ]);
    let ridge = stem.max(lower).max(upper * 0.93);
    // The lip above the concha casts a curled shadow, separate from
    // the narrow, oblique entrance which disappears behind the tragus.
    let pocket = fold(&[
        [404., 201., 8.],
        [416., 227., 15.],
        [437., 246., 19.],
        [464., 260., 18.],
        [484., 273., 14.],
        [495., 291., 11.],
        [493., 309., 8.],
        [485., 323., 6.],
    ]);
    let shelf = fold(&[
        [391., 172., 13.],
        [391., 208., 15.],
        [401., 242., 17.],
        [420., 262., 19.],
        [450., 278., 18.],
        [472., 292., 13.],
    ]);
    let bowl = dome(422., 315., 75., 60.);
    let entrance = fold(&[[391., 276., 8.], [379., 285., 13.], [370., 298., 11.], [368., 311., 8.]]);
    let tragus = dome(346., 310., 23., 28.);
    let notch = fold(&[[363., 322., 6.], [355., 339., 8.], [341., 352., 11.], [327., 362., 13.], [321., 375., 7.]]);
    let pad = dome(380., 352., 32., 26.);
    let lobe_fold = fold(&[[353., 401., 7.], [374., 383., 8.], [406., 368., 8.], [439., 360., 7.], [458., 357., 5.]]);
    let lobe = dome(370., 446., 83., 65.);
    let gate = ramp(0., 0.17, u) * ramp(1., 0.916, u) * ramp(0., 0.072, v) * ramp(1., 0.874, v);
    let relief = 1.94 * rim - 0.83 * groove - 1.18 * shell - 0.49 * triangle + 2.02 * ridge - 1.45 * pocket
        + 1.42 * shelf
        - 2.34 * bowl
        - 1.7 * entrance
        + 1.82 * tragus
        - 1.16 * notch
        + 0.74 * pad
        - 0.48 * lobe_fold
        + 1.24 * lobe;
    let tone = 0.125 * rim - (0.187 - 0.111 * ramp(245., 417., y)) * groove - 0.081 * shell - 0.096 * triangle
        + 0.143 * ridge
        - 0.289 * pocket
        + 0.104 * shelf
        - 0.073 * bowl
        - 0.452 * entrance
        + 0.154 * tragus
        - 0.146 * notch
        + 0.109 * pad
        - 0.111 * lobe_fold
        + 0.048 * lobe;
    let hollow = dome(408., 317., 44., 29.);
    let shelf_lip = fold(&[[408., 206., 8.], [425., 222., 9.], [453., 239., 11.], [480., 259., 9.], [493., 284., 6.]]);
    let glint = fold(&[[398., 141., 6.], [411., 113., 7.], [440., 93., 8.], [468., 83., 7.], [507., 83., 6.]]);
    let root = dome(388., 187., 12., 58.);
    let lower = dome(404., 446., 63., 52.);
    // A gentle turn under the crus creates an undercut. Carry it through
    // the bowl into the notch so the opening does not read as two spots.
    let undercut =
        fold(&[[394., 274., 10.], [416., 290., 18.], [455., 300., 21.], [478., 311., 15.], [458., 339., 13.]]);
    let crescent =
        fold(&[[389., 274., 13.], [376., 290., 21.], [368., 316., 17.], [361., 337., 15.], [343., 351., 10.]]);
    let lip = fold(&[[485., 342., 15.], [454., 360., 12.], [421., 363., 10.], [389., 376., 9.]]);
    (
        gate * (relief + 0.36 * root - 0.96 * undercut - 0.83 * crescent - 0.34 * lip),
        gate * (tone - 0.101 * undercut - 0.094 * crescent - 0.066 * lip
            + 0.088 * hollow
            + 0.086 * shelf_lip
            + 0.095 * glint
            + 0.058 * root
            + 0.028 * lower
            + 0.042 * dome(504., 319., 15., 23.)),
    )
}

fn shape(code: u8, u: f32, v: f32) -> Vec3 {
    let (a, b, c, d, arch, back, bulge) = match code {
        12 => ([39.6946, -24.8849, 82.4246], [30.8487, -0.9764, 88.0819], [-5.3673, -12.8426, 72.287], [-6.4231, -35.7851, 65.4577], 6.0, 5.8, 5.0),
        15 => ([38.4713, -14.2034, 68.6219], [39.9315, 7.922, 83.4808], [-13.4756, -10.2096, 69.843], [-15.0756, -29.2715, 63.9104], 5.5, 10.6, 5.0),
        16 => ([38.4713, -14.2034, 68.6219], [39.9315, 7.922, 83.4808], [-13.4756, -10.2096, 69.843], [-15.0756, -29.2715, 65.1886], 5.5, 10.6, 5.0),
        17 => ([38.8255, -16.2124, 78.5377], [40.2858, 5.913, 83.4808], [-15.5783, -5.438, 64.8871], [-17.1783, -22.0686, 64.9267], 5.3, 8.75, 6.0),
        18 => ([38.6276, -24.131, 73.3328], [37.7146, -0.122, 83.9176], [-10.9109, -15.5532, 69.9727], [-11.0854, -35.8919, 58.975], 5.7, 10.35, 5.4),
        21 => ([47.6243, -27.4189, 67.3161], [39.0443, 2.7801, 74.4675], [8.8443, -5.033, 64.5066], [7.2443, -25.6788, 56.6428], 5.1, 3.7, 1.9),
        22 => ([58.3143, -22.1326, 73.3427], [51.4443, 4.8919, 76.6715], [11.9143, -3.533, 64.0814], [10.3143, -23.5386, 57.3243], 5.25, 4.3, 2.6),
        25 => ([56.3143, -23.1326, 67.8373], [53.4443, 4.8919, 76.0581], [11.9143, -3.533, 64.0814], [10.3143, -23.5386, 54.4581], 5.2, 4.0, 2.0),
        26 => ([55.3143, -28.1326, 67.8373], [52.4443, -1.1081, 76.6715], [11.9143, -3.533, 62.1589], [10.3143, -25.5386, 55.6046], 4.95, 4.9, 2.9),
        27 => ([58.0143, -23.9161, 70.778], [51.4443, 4.8919, 76.6715], [11.9143, -3.533, 64.0814], [10.3143, -23.5386, 55.6046], 5.25, 4.0, 2.2),
        13 => ([40.8, -26., 75.9], [40.1, -6.6, 85.4], [-5.7, -17.7, 73.1], [-10.36, -36.48, 60.98], 5.7, 7.8, 7.6),
        14 => ([37.22, -25.93, 78.35], [36.17, -3.95, 91.27], [-6.5, -15.8, 75.8], [-9.55, -36.2, 65.4], 5.9, 5.9, 3.9),
        _ => ([44.8, -22.6, 64.5], [30.44, 3.89, 79.04], [7.85, -11.1, 65.2], [9.24, -25.68, 56.64], 9.3, 3.35, 2.0),
    };
    let top = Vec3::from_array(a).lerp(Vec3::from_array(b), u);
    let bottom = Vec3::from_array(d).lerp(Vec3::from_array(c), u);
    let mut p = top.lerp(bottom, v);
    let s = 4. * u * (1. - u);
    let t = 4. * v * (1. - v);
    // Roll the free edge under, with a fuller lobe than the planar source.
    p.x += s * (arch * (1. - v) - 4.25 * v) - 1.6 * u * t;
    p.y += back * t * u - 1.1 * t * (1. - u) + s * (2. * u - 1.) * 2.5;
    // Taper into the tragus and roll forward into the lobe.
    p.y += (0.98 * (-((v - 0.53) / 0.17).powi(2)).exp() - 1.27 * (-((v - 0.83) / 0.15).powi(2)).exp()) * (1. - u) * t;
    // Widen the central span of the male ear without moving the
    // attachments at the temple or changing the lateral envelope.
    if code < 20 {
        p.y += t * (3.45 * u - 1.42);
    }
    // Limit the slope of the inner wall where it meets the cheek.
    // A steep drop hides the bowl behind the tragus when turning.
    let depth = 0.49 + 0.29 * ramp(0.48, 0.87, u) + 0.22 * ramp(0.64, 0.91, v);
    p.z += t * u * bulge + s * (2.8 + 1.75 * t) + depth * cartilage([u, v]).0;
    if code == 14 {
        // One smooth arch to the hair, then roll the underside of the
        // lobe inward before it meets the skin beneath the sideburn.
        p.y -= s * (2. * u - 1.) * 2.15 * (1. - v);
        p.x += s * (0.6 * (u - 0.5) * (1. - v) - 0.72 * v);
        p.z += s * (1.38 * (1. - v) - 1.32 * v);
    }
    if !matches!(code,13|14|28) {
        // Soften the straight anterior edge without shifting either weld.
        // Let the lobe roll toward the cheek before meeting the jaw.
        let low=ramp(0.63,0.98,v);
        p.y+=(1.-u).powi(3)*t*(1.13-2.37*low);
        p.z-=t*(1.-u).powi(3)*(0.56+1.28*low);
        p.x+=1.38*(1.-u).powi(4)*v.powi(6);
        p.z-=0.63*(1.-u).powi(3)*v.powi(5);
    }
    // Preserve the lateral headpiece envelope of each cut.
    let limit = match code {
        12 => 88.0819,
        15 => 83.6051,
        16 => 83.6051,
        17 => 83.6051,
        18 => 84.0368,
        21 => 74.4675,
        22 => 76.6715,
        25 => 76.0581,
        26 => 76.6715,
        27 => 76.6715,
        13 => 89.18,
        14 => 91.27,
        _ => 79.04,
    };
    p.z = p.z.min(limit);
    p
}

fn normal(code: u8, u: f32, v: f32) -> Vec3 {
    let d = 0.015;
    let a = shape(code, u + d, v) - shape(code, u - d, v);
    let b = shape(code, u, v + d) - shape(code, u, v - d);
    let n = a.cross(b).normalize_or_zero();
    let broad = Vec3::new(0.36 - 0.76 * v, 0.77 * u - 0.47, 1.).normalize();
    let mut m = n.lerp(broad, 0.29 + 0.19 * ramp(0.74, 1., v));
    m += Vec3::new(0.30 * ramp(0.18, 0., v) - 0.34 * ramp(0.78, 1., v), 0.45 * ramp(0.8, 1., u), 0.);
    m.normalize_or_zero()
}

fn mid(a: &[Influence], b: &[Influence]) -> Vec<Influence> {
    let mut list: Vec<Influence> = Vec::with_capacity(2);
    for v in a.iter().chain(b) {
        if let Some(cur) = list.iter_mut().find(|q| q.bone == v.bone) {
            cur.pos += v.pos * 0.5;
            cur.normal += v.normal * 0.5;
            cur.weight += v.weight * 0.5;
        } else {
            list.push(Influence { pos: v.pos * 0.5, normal: v.normal * 0.5, weight: v.weight * 0.5, ..*v });
        }
    }
    list
}

// M4's rear lobe point is shared by the skin, the short hair and the
// secondary long-hair mesh. Move each copy in its own bone frame.
fn tuck_lobe(vertex: &mut [Influence], sign: f32) {
    let d = Vec3::new(0.0084, -0.0036, -sign * 0.00086);
    for joint in vertex {
        let local = if joint.bone == 56 {
            Vec3::new(0.99987 * d.x + 0.01638 * d.y, -0.01638 * d.x + 0.99987 * d.y, d.z)
        } else {
            d
        };
        joint.pos += joint.weight * local;
    }
}

// M4 carries a separate, unmirrored hair mesh. Its two straight cutouts
// share the helix endpoints, but skipped all the new vertices on the arc.
fn fringe_boundary(part: &mut MeshPart) {
    if part.vertices.len() != 95 || part.cloth {
        return;
    }
    for (a, b, sign) in [(56u16, 55u16, -1.), (59, 60, 1.)] {
        let side = Vec3::new(1., 1., sign);
        let curve = |u: f32| shape(14, u, 0.) * side * 0.001;
        let fits = |id: u16, u| matches!(part.vertices[id as usize].as_slice(),[v] if v.bone==52 && v.weight==1. && v.pos.distance(curve(u))<0.0001);
        if !fits(a, 0.) || !fits(b, 1.) {
            continue;
        }
        let start = part.vertices.len();
        let (anchor, temple) = if sign < 0. { (87, 11u16) } else { (92, 40u16) };
        tuck_lobe(&mut part.vertices[anchor], sign);
        // The diagonal support of the swept lock originally crossed
        // the curved helix. Bend it up into the hair, splitting its two
        // incident faces in place so their equipment groups stay intact.
        let mut pivot = mid(&part.vertices[temple as usize], &part.vertices[b as usize]);
        pivot[0].pos += Vec3::new(0.0085, 0.009, -sign * 0.0004);
        let edge = BTreeMap::from([((temple, b), start as u16)]);
        part.vertices.push(pivot);
        for g in &mut part.groups {
            split_fan(&mut g.triangles, &edge);
        }
        // Pull the hair just under the folded rim to cover subpixel gaps.
        let mut line = vec![a, b];
        for _ in 0..4 {
            let mut edges = BTreeMap::new();
            let mut next = vec![a];
            for (j, pair) in line.windows(2).enumerate() {
                let (l, r) = (pair[0], pair[1]);
                let mut m = mid(&part.vertices[l as usize], &part.vertices[r as usize]);
                let u = (j as f32 + 0.5) / (line.len() - 1) as f32;
                m[0].pos = curve(u) - Vec3::new(0.00025, 0., sign * 0.00012) * (4. * u * (1. - u));
                let i = part.vertices.len() as u16;
                part.vertices.push(m);
                edges.insert((l.min(r), l.max(r)), i);
                next.extend([i, r]);
            }
            line = next;
            for g in &mut part.groups {
                split_fan(&mut g.triangles, &edges);
            }
        }
        // Project the entire cutout in the original lock's tangent
        // plane. Interpolating the old UV midpoints after bending the
        // mesh creates a sharp chevron in the grain above the helix.
        let pos = |id: u16| part.vertices[id as usize][0].pos;
        let at = pos(b);
        let toward = pos(temple) - at;
        let crown = pos(if sign < 0. { 12 } else { 39 }) - at;
        let area = |p: Vec3, q: Vec3| p.x * q.y - p.y * q.x;
        let det = area(toward, crown);

        for g in &mut part.groups {
            for t in &mut g.triangles {
                for c in t {
                    let inserted = (c.vertex as usize) >= start;
                    if (inserted || c.vertex == a) && det.abs() > 1e-8 {
                        let d = pos(c.vertex) - at;
                        let l = area(d, crown) / det;
                        let h = area(toward, d) / det;
                        let offset = if inserted { 4. } else { 0. };
                        c.uv = [(69. - 11. * l - 4. * h) / 128. + offset, (49. - 4. * l - 24. * h) / 128. + offset];
                    }
                }
            }
        }
    }
}

pub(super) fn fit(part: &mut MeshPart, code: u8) -> bool {
    if code == 14 && part.vertices.len() == 95 {
        fringe_boundary(part);
        return false;
    }
    let (ids, head, low, check, faces): (&[u16], usize, u16, f32, usize) = match code {
        13 => (&[10, 57, 55, 93, 6], 52, 148, 0.04291, 3),
        14 => (&[45, 36, 35, 44], 52, 103, 0.0372, 2),
        28 => (&[29, 20, 37, 38], 30, 123, 0.05265, 2),
        _ => return false,
    };
    if part.cloth || part.vertices.len() < low as usize || part.vertices.len() > 1100 {
        return false;
    }
    let joint = |i: u16| part.vertices[i as usize].iter().find(|v| v.bone == head && v.weight > 0.85).copied();
    let Some(base) = joint(ids[0]) else { return false };
    if (base.pos.x - check).abs() > 0.0008 || ids.iter().any(|i| joint(*i).is_none()) {
        return false;
    }
    let outer = base.pos.z.signum();
    let sign = Vec3::new(1., 1., outer);
    let domain: &[P] = if code == 13 {
        &[[0., 0.], [1., 0.], [1., 0.435], [1., 1.], [0., 1.]]
    } else {
        &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]]
    };
    let mut points: BTreeMap<u16, P> = ids.iter().copied().zip(domain.iter().copied()).collect();
    let n = part
        .groups
        .iter()
        .flat_map(|g| &g.triangles)
        .filter(|t| t.iter().all(|c| points.contains_key(&c.vertex)))
        .count();
    if n != faces {
        return false;
    }
    if code == 14 {
        let target = Vec3::new(-0.01451, -0.01487, outer * 0.06646);
        if [42, 43].iter().any(|&i| joint(i).is_none_or(|p| p.pos.distance(target) > 0.0001)) {
            return false;
        }
        for i in [42, 43] {
            tuck_lobe(&mut part.vertices[i], outer);
        }
    }
    // Tuck the F8 return into the scalp. The tip was below the lobe,
    // making the shaded back face visible as a thin, flat triangle.
    if code == 28 {
        let [v] = part.vertices[21].as_mut_slice() else { return false };
        if v.bone != 30 || v.weight != 1. || v.pos.distance(Vec3::new(0.00473, -0.01082, outer * 0.0532)) > 0.00012 {
            return false;
        }
        v.pos += Vec3::new(0.00465, -0.00335, -0.00015 * outer);
    }
    // The last pixels of the M4 temple triangle run through the edge
    // of an iris mask. Stay within the hair island on this triangle only.
    if code == 14 {
        for t in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
            if [9, 44, 45].iter().all(|id| t.iter().any(|c| c.vertex == *id)) {
                for c in t {
                    c.uv = match c.vertex {
                        45 => [54.5 / 128., 74. / 128.],
                        44 => [50.7 / 128., 90. / 128.],
                        _ => [49.1 / 128., 69. / 128.],
                    };
                }
            }
        }
    }
    let start = part.vertices.len();
    // The short cut's rear panel borders the eye atlas. Shift only
    // the hair-side UVs, including both copies of the shared edge.
    if code == 13 {
        for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
            if tri.iter().any(|c| c.vertex == 20) && tri.iter().any(|c| c.vertex == 96) {
                for c in tri {
                    match c.vertex {
                        20 => c.uv[0] = 76.1 / 128.,
                        97 => c.uv[0] = 76.6 / 128.,
                        _ => {}
                    }
                }
            }
        }
    }
    // M3 splits its free edge for the reverse UV island. Stitch both
    // sides to the same skinned points without changing their texture UVs.
    if code == 13 {
        for (i, j) in [(58, 57), (56, 55), (92, 93)] {
            if part.vertices[i].len() != part.vertices[j].len()
                || !part.vertices[i].iter().zip(&part.vertices[j]).all(|(a, b)| {
                    a.bone == b.bone && (a.weight - b.weight).abs() < 1e-5 && a.pos.distance(b.pos) < 0.00004
                })
            {
                return false;
            }
        }
        for t in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
            for c in t {
                c.vertex = match c.vertex {
                    58 => 57,
                    56 => 55,
                    92 => 93,
                    i => i,
                };
            }
        }
    }
    refine_surface(part, code, head, sign, &mut points);
    let rear_edge = part.vertices.len();
    if code == 13 {
        short_return(part, outer);
    }
    let rear: &[u16] = match code {
        13 => &[19, 98],
        14 => &[42],
        _ => &[21],
    };
    for group in &mut part.groups {
        let mut poles = BTreeSet::new();
        for t in &mut group.triangles {
            let inside = t.iter().all(|q| points.contains_key(&q.vertex));
            let back = !inside
                && t.iter().all(|q| {
                    points.contains_key(&q.vertex) || rear.contains(&q.vertex) || q.vertex as usize >= rear_edge
                });
            // Avoid the packed iris and hair padding along the root.
            let cheek =
                code == 13 && t.iter().any(|q| q.vertex == 77) && t.iter().any(|q| points.contains_key(&q.vertex));
            for c in t {
                if back {
                    // Use the shaded skin directly below the ear for
                    // the return. The old fixed sample landed on bright
                    // cheek skin, outlining the underside in profile.
                    let [u, v] = points.get(&c.vertex).copied().unwrap_or([0.15, 1.]);
                    let uv = match code {
                        13 => [57.4 + 1.6 * u, 99.9 + 1.35 * v],
                        14 => [53.8 + 1.8 * u, 108.35 - 1.8 * v + u],
                        _ => [63.1 + 1.45 * u, 85.4 + 1.65 * v],
                    };
                    c.uv = uv.map(|q| q / 128.);
                } else if cheek && points.contains_key(&c.vertex) && c.uv[1] > 0.50 {
                    let v = points[&c.vertex][1];
                    c.uv = [(60.8 - 7.45 * v) / 128., (69.2 + 26.7 * v) / 128.];
                }
                // Keep tessellation density out of the portrait centre.
                if c.vertex as usize >= start
                    || (!points.contains_key(&c.vertex)
                        && (back || cheek || c.vertex == 28 && code == 28)
                        && !poles.insert((c.vertex, c.uv[0].to_bits(), c.uv[1].to_bits())))
                {
                    c.uv = c.uv.map(|s| s + 4.);
                }
            }
        }
    }
    if let Some(group) =
        part.groups.iter().position(|g| g.triangles.iter().any(|t| t.iter().all(|c| points.contains_key(&c.vertex))))
    {
        if code<20 {garnet(part,code,sign,base,group);}
    }
    true
}

// The short cut has a split skin/hair seam from the ear to the neck.
// Bend both copies together. Leave some skin behind the rim and keep
// the original blend with the neck joint throughout the turn.
fn short_return(part: &mut MeshPart, sign: f32) {
    let lift = |p: &mut [Influence], d: Vec3| {
        for i in p {
            let local = if i.bone == 52 {
                d
            } else {
                Vec3::new(0.93358 * d.x + 0.358368 * d.y, -0.358368 * d.x + 0.93358 * d.y, d.z)
            };
            i.pos += local * (0.001 * i.weight);
        }
    };
    for (top, base) in [(19u16, 98u16), (20, 97)] {
        lift(&mut part.vertices[top as usize], Vec3::new(1.35, -1.12, sign * 2.64));
        lift(&mut part.vertices[base as usize], Vec3::new(1.82, -0.32, sign * 6.8));
        let mut line = vec![top, base];
        for level in 0..3 {
            let mut next = vec![top];
            let mut edges = BTreeMap::new();
            for pair in line.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let mut p = mid(&part.vertices[a as usize], &part.vertices[b as usize]);
                let factor = 1. / (1u32 << (2 * level)) as f32;
                lift(&mut p, Vec3::new(0.52, 0.42, sign * 3.72) * factor);
                let id = part.vertices.len() as u16;
                part.vertices.push(p);
                next.extend([id, b]);
                edges.insert((a.min(b), a.max(b)), id);
            }
            for g in &mut part.groups {
                split_fan(&mut g.triangles, &edges);
            }
            line = next;
        }
    }
}

// Keep the cut's own attachment, vertex weights, UV islands and hide groups.
// Some models are mirrored by the loader, others have two explicit lobes.
fn refine_surface(part: &mut MeshPart, code: u8, head: usize, sign: Vec3, points: &mut BTreeMap<u16,P>) {
    for level in 0..5 {
        let mut edges = BTreeMap::new();
        for t in part.groups.iter().flat_map(|g| &g.triangles) {
            if !t.iter().all(|c| points.contains_key(&c.vertex)) {
                continue;
            }
            for i in 0..3 {
                let (a, b) = (t[i].vertex, t[(i + 1) % 3].vertex);
                // Refine inside the ear only on the last pass. Keep the same
                // 16 border segments that the adjacent hair and cheek use.
                if level == 4
                    && (0..2).any(|axis| {
                        let k = points[&a][axis];
                        (k == 0. || k == 1.) && points[&b][axis] == k
                    })
                {
                    continue;
                }
                edges.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    let index = part.vertices.len() as u16;
                    part.vertices.push(mid(&part.vertices[a as usize], &part.vertices[b as usize]));
                    index
                });
            }
        }
        for (&(a, b), &ix) in &edges {
            let q = std::array::from_fn(|i| (points[&a][i] + points[&b][i]) * 0.5);
            points.insert(ix, q);
        }
        for g in &mut part.groups {
            split_fan(&mut g.triangles, &edges);
        }
    }
    // A narrow oblique fold can run between samples of the refined
    // surface. Average its lighting over one ring of ear triangles.
    // Do this before skinning, keeping the rim, lobe and all positions.
    let mut field = vec![(Vec3::ZERO, Vec3::ZERO); part.vertices.len()];
    for (&id, &[u, v]) in points.iter() {
        field[id as usize].0 = normal(code, u, v);
    }
    for tri in part.groups.iter().flat_map(|g| &g.triangles) {
        let ids = tri.map(|q| q.vertex as usize);
        if !ids.iter().all(|&i| field[i].0 != Vec3::ZERO) {
            continue;
        }
        for k in 0..3 {
            let [i, j] = [ids[k], ids[(k + 1) % 3]];
            let (a, b) = (field[i].0, field[j].0);
            field[i].1 += b;
            field[j].1 += a;
        }
    }
    for (&id, &[u, v]) in points.iter() {
        let vert = &mut part.vertices[id as usize];
        let old = *vert.iter().find(|i| i.bone == head).unwrap();
        let target = shape(code, u, v) * sign * 0.001;
        let delta = target - old.pos / old.weight;
        // The side of the lobe curves back into the neck. Avoid an
        // angular patch of shadow on the adjacent, much larger triangle.
        let (local, ring) = field[id as usize];
        let inner = ramp(0.13, 0.29, u) * ramp(0.82, 0.66, u)
            * ramp(0.12, 0.22, v) * ramp(0.66, 0.51, v);
        let mut normal = local
            .lerp(ring.normalize_or_zero(), 0.68 * inner)
            .normalize_or_zero();
        if matches!(code,16|22|25|26) {
            let round=ramp(0.63,1.,v)*ramp(0.16,0.78,u);
            normal=normal.lerp(Vec3::new(-0.24,0.07,0.968),0.54*round).normalize_or_zero();
        }
        let normal=normal*sign;
        // Rotate deltas into the second bind space of the weighted
        // lower edge. Retain the existing blend at the neck.
        for i in vert {
            let transform = |q: Vec3| {
                if i.bone == head || i.bone == 51 {
                    q
                } else {
                    Vec3::new(0.93358 * q.x + 0.358368 * q.y, -0.358368 * q.x + 0.93358 * q.y, q.z)
                }
            };
            i.pos += transform(delta) * i.weight;
            let join = ramp(0.22, 0., u) * 0.85;
            i.normal = transform(normal).lerp(i.normal.normalize_or_zero(), join).normalize_or_zero() * i.weight;
        }
    }
}

pub(super) fn fit_visible(part: &mut MeshPart, code: u8, variant_b: bool) -> bool {
    if part.cloth { return false; }
    let panels: &[&[u16]] = match (code, part.vertices.len(), variant_b) {
        (12, 243..=1100, true) => &[&[55, 47, 207, 46], &[83, 101, 215, 110]],
        (12, 243..=1100, _) => &[&[55, 47, 204, 46], &[83, 101, 212, 110]],
        (15, 111..=1100, _) => &[&[39, 35, 59, 33, 32]],
        (16, 141..=1100, _) => &[&[42, 39, 56, 36, 35]],
        (17, 116..=1100, _) => &[&[33, 40, 35, 59, 44]],
        (18, 147..=1100, _) => &[&[66, 8, 9, 99, 87]],
        (21, 157..=1100, _) => &[&[13, 55, 56, 57]],
        (22, 259..=1100, _) => &[&[101, 117, 32, 33], &[102, 119, 34, 35]],
        (25, 228..=1100, _) => &[&[39, 86, 105, 82], &[43, 88, 106, 84]],
        (26, 199..=1100, _) => &[&[24, 11, 13, 46], &[41, 49, 47, 48]],
        (27, 123..=1100, _) => &[&[8, 11, 13, 14]],
        _ => return false,
    };
    let head = if code < 20 { 52 } else { 30 };
    let mut surfaces = Vec::new();
    // Verify every panel before touching the first one. A substituted
    // model with the same vertex count may have quite different topology.
    for &ids in panels {
        let domain: &[P] = if ids.len() == 5 {
            &[[0.,0.], [1.,0.], [1.,0.435], [1.,1.], [0.,1.]]
        } else {
            &[[0.,0.], [1.,0.], [1.,1.], [0.,1.]]
        };
        let Some(root) = part.vertices[ids[0] as usize].iter().find(|i| i.bone == head) else {return false};
        let sign = Vec3::new(1., 1., root.pos.z.signum());
        let points: BTreeMap<_,_> = ids.iter().copied().zip(domain.iter().copied()).collect();
        for (&id,&[u,v]) in &points {
            let weights = &part.vertices[id as usize];
            let Some(anchor) = weights.iter().find(|i| i.bone == head && i.weight > 0.35) else {return false};
            if weights.iter().any(|i| ![head,50,51].contains(&i.bone))
                || (anchor.pos / anchor.weight).distance(shape(code,u,v)*sign*0.001) > if u==0. || v==0. {0.002} else {0.015} {
                return false;
            }
        }
        let count = part.groups.iter().flat_map(|g| &g.triangles)
            .filter(|t| t.iter().all(|c| points.contains_key(&c.vertex))).count();
        if count != ids.len()-2 {return false;}
        surfaces.push((sign,points));
    }
    if code == 16 {
        // This lobe has two coincident corners with opposite normals.
        // Smooth only the underside facing the camera into the neck.
        let neck=part.vertices[121].clone();
        for v in &mut part.vertices[120] {
            if let Some(n)=neck.iter().find(|n| n.bone==v.bone && v.pos.distance(n.pos)<0.0002) {
                v.normal=n.normal;
            }
        }
        // Remove only the old four-face brooch. Its HD replacement
        // is mounted on the same lobe with a selectable material.
        for group in &mut part.groups {
            group.triangles.retain(|t| !t.iter().all(|c| (59..=63).contains(&c.vertex)));
        }
    }
    if code==22 {
        // Continue the lobe around its lower return. Its old UVs led
        // out of the ear across a dark border into the next island.
        for t in part.groups.iter_mut().flat_map(|g|&mut g.triangles) {
            let ids=t.map(|q|q.vertex);
            if !matches!(ids,[33,121,32]|[121,117,32]|[122,34,119]|[35,34,122]) {continue;}
            for q in t {
                let xy=match q.vertex {
                    33|35=>[1.04,12.02],32|34=>[6.13,12.05],
                    117|119=>[7.56,3.25],_=>[5.96,11.38],
                };
                q.uv=xy.map(|v|v/128.);
            }
        }
    }
    let first = part.vertices.len();
    for (sign,mut points) in surfaces {
        if code == 12 {
            // Both ears now use one atlas patch in either colour variant.
            for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                if tri.iter().all(|c| points.contains_key(&c.vertex)) {
                    for c in tri {
                        let [u,v] = points[&c.vertex];
                        c.uv = [(104.+23.*v)/128.,(44.+13.*u-2.*v)/128.];
                    }
                }
            }
        }
        refine_surface(part,code,head,sign,&mut points);
        if code<20 {
            let group=part.groups.iter().position(|g|g.triangles.iter().any(|t|
                t.iter().all(|q|points.contains_key(&q.vertex)))).unwrap();
            let root=part.vertices[*points.keys().next().unwrap() as usize].iter().find(|i|i.bone==head).copied().unwrap();
            garnet(part,code,sign,root,group);
        }
    }
    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
        for c in tri {
            if c.vertex as usize >= first && c.uv[0]<2. { c.uv = c.uv.map(|s| s + 4.); }
        }
    }
    true
}

// Hume M 6's pendant. The bottom half clears the lobe. The lateral
// limit is the existing helix, and the attachment shares its hide group.
// The small UV tile at (7,7) has no footprint in the face atlas.
fn garnet(part:&mut MeshPart,code:u8,sign:Vec3,root:Influence,group:usize) {
    use super::Corner;
    let anchor=shape(code,0.40,0.88);
    let outer=shape(code,1.,0.).z.max(shape(code,1.,0.435).z);
    let radius=if code==16 {11.6} else {10.5};
    let center=Vec3::new(anchor.x-0.72*radius,anchor.y-0.6,(anchor.z+0.45).min(outer-6.));
    let mut vertex=|x:f32,y:f32,d:f32,slope:f32| {
        let coord=Vec3::new(-y*radius,x*radius*0.971-d*0.238,x*radius*0.238+d*0.971);
        let pos=(center+coord)*sign*0.001;
        let normal=(Vec3::new(-y*slope,x*slope*0.971-0.238,0.971+x*slope*0.238)*sign).normalize();
        let id=part.vertices.len() as u16;
        part.vertices.push(vec![Influence{pos,normal,weight:1.,..root}]);
        Corner{vertex:id,uv:[7.50+x*0.45,7.50+y*0.45]}
    };
    let cap=vertex(0.,0.,3.35,0.);
    let mut prev=[cap;24];
    let mut faces=Vec::with_capacity(216);
    for (r,d,slope) in [(0.38,3.09,0.55),(0.58,1.66,0.73),(0.83,2.04,0.28),
                        (1.,0.84,1.35),(0.96,-0.67,2.30)] {
        let ring:[Corner;24]=std::array::from_fn(|j|{
            let angle=j as f32*std::f32::consts::TAU/24.;
            let faceted=r*(0.963+0.037*(6.*angle).cos());
            vertex(angle.cos()*faceted,angle.sin()*faceted,d,slope)
        });
        for j in 0..24 {
            let k=(j+1)%24;
            faces.push([prev[j],ring[j],ring[k]]);
            if prev[j].vertex!=cap.vertex {faces.push([prev[j],ring[k],prev[k]]);}
        }
        prev=ring;
    }
    let back=vertex(0.,0.,-0.81,0.);
    for j in 0..24 {faces.push([back,prev[(j+1)%24],prev[j]]);}
    if sign.z>0. {for t in &mut faces {t.swap(1,2);}}
    part.groups[group].triangles.extend(faces);
}
