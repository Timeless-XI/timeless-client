//! Geometry and UV seams for the opt-in HD Keeper heads.
//! The normal client index never reaches this path.
use super::*;

include!("../rim.rs");
include!("../feather.rs");

pub(super) fn prepare(index: &DatIndex, look: &Look, ch: &Character, f: &mut CharFile) {
    // Galka 1B through 4B have incompatible samples in the HD
    // style masks. Pair the canonical geometry with its own atlas
    // before applying B's colours. Preserve the B texture identifier
    // so simultaneous A and B actors still have independent materials.
    let mut shared_coat = false;
    if look.race == 8
        && matches!(look.face, 1 | 3 | 5 | 7)
        && std::env::var("TIMELESS_CLASSIC_FACES").as_deref() != Ok("1")
        && let [original] = f.textures.as_slice()
        && original.width >= 512
        && original.width == original.height
        && let Some(primary_id) = part_file(8, 0, look.face - 1)
        && let Ok(mut primary) = index.read(primary_id).and_then(|b| load_file(&b))
        && primary.parts.len() == 2
        && let [atlas] = primary.textures.as_mut_slice()
        && atlas.width == 1024
        && atlas.height == 1024
    {
        for group in primary.parts.iter_mut().flat_map(|part| &mut part.groups) {
            if group.texture == atlas.name {
                group.texture.clone_from(&original.name);
            }
        }
        atlas.name.clone_from(&original.name);
        f.parts = primary.parts;
        f.textures = primary.textures;
        shared_coat = true;
    }
    // The nine extended Mithra shells still use the old ear layout.
    // Transfer just the matching ear corners to the packed HD layout.
    // Require the full patch on both halves before changing either.
    if look.race == 7
        && (16..=24).contains(&look.face)
        && std::env::var("TIMELESS_CLASSIC_FACES").as_deref() != Ok("1")
        && matches!(f.textures.as_slice(), [tex] if tex.width == 1024 && tex.height == 1024)
        && let Some(id) = part_file(7, 0, [0, 2, 2, 4, 6, 8, 10, 12, 14][usize::from(look.face - 16)])
        && let Ok(base) = index.read(id).and_then(|bytes| load_file(&bytes))
        && f.parts.len() >= 2
        && base.parts.len() == f.parts.len()
        && matches!(base.textures.as_slice(), [tex] if tex.width == 1024 && tex.height == 1024)
    {
        let mut changes = Vec::new();
        for (part, reference) in f.parts.iter().zip(&base.parts).take(2) {
            let mut edits = Vec::new();
            for (i, tri) in part.groups.iter().flat_map(|g| &g.triangles).enumerate() {
                if !tri.iter().all(|v| v.uv[0] >= 0.5 && v.uv[1] < 0.16) {
                    continue;
                }
                if let Some(src) = reference.groups.iter().flat_map(|g| &g.triangles).find(|other| {
                    other.iter().zip(tri).all(|(a, b)| a.vertex == b.vertex && a.uv[0] >= 0.5 && a.uv[1] < 0.16)
                }) && src.iter().zip(tri).any(|(a, b)| a.uv != b.uv)
                {
                    edits.push((i, src.map(|v| v.uv)));
                }
            }
            changes.push(edits);
        }
        if changes.iter().all(|edits| edits.len() == 11) {
            // Extended textures contain the pre-pack ear paint. Transfer
            // only the ear islands, with two texels of filter padding.
            let src = base.textures[0].rgba();
            if src.len() == 1024 * 1024 * 4 && f.textures[0].rgba().len() == src.len() {
                let target = &mut f.textures[0];
                let pixels = target.rgba_mut();
                for (_, uvs) in &changes[0] {
                    transfer_ear_panel(src, pixels, *uvs);
                }
                target.dxt = None;
            }
            for (part, edits) in f.parts.iter_mut().zip(changes) {
                let mut tris: Vec<_> = part.groups.iter_mut().flat_map(|g| &mut g.triangles).collect();
                for (i, coords) in edits {
                    for (corner, uv) in tris[i].iter_mut().zip(coords) {
                        corner.uv = uv;
                    }
                }
            }
        }
    }
    // The two centre vertices at the inner lip differ by about
    // 0.07 mm on these two heads. Keep the cavity UVs and normals
    // but skin the seam to the exact lower-lip edge during speech.
    if look.race == 6
        && matches!(look.face, 2 | 3 | 10 | 11)
        && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
        && std::env::var("TIMELESS_CLASSIC_FACES").as_deref() != Ok("1")
    {
        for part in &mut f.parts {
            let Some([lip]) = part.vertices.get(216).map(Vec::as_slice) else { continue };
            let pos = lip.pos;
            if lip.bone == 11
                && let Some([inner]) = part.vertices.get_mut(217).map(Vec::as_mut_slice)
                && inner.bone == 11
                && inner.pos.distance(pos) < 0.0001
            {
                inner.pos = pos;
            }
        }
    }
    // The nose lives on different mesh parts from the cheek.
    // Bring the opposing half-edges to the same colour on the
    // source gradient, including the collapsed underside on M2.
    if matches!(look.race, 5 | 6)
        && look.face < 16
        && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
    {
        // The two sides of the nose seam have independent normals.
        // Smooth only the duplicated vertices in this HD island.
        // Keep both UV cuts, animation weights and positions intact.
        let mut seam = Vec::new();
        for (part, mesh) in f.parts.iter().enumerate() {
            let mut seen = vec![false; mesh.vertices.len()];
            for corner in mesh.groups.iter().flat_map(|g| &g.triangles).flatten() {
                let [u, v] = corner.uv.map(|q| q * 512.);
                let i = corner.vertex as usize;
                if u >= 33. || !(326.0..395.0).contains(&v) || i >= seen.len() || seen[i] {
                    continue;
                }
                seen[i] = true;
                let [b] = mesh.vertices[i].as_slice() else { continue };
                if b.bone == 7 && b.weight > 0.999 && b.pos.y < -0.15 && b.pos.z.abs() < 0.021 {
                    seam.push((part, i, b.pos, b.normal));
                }
            }
        }
        // Observed split displacements are at most 0.158 mm.
        for &(part, i, at, n) in &seam {
            let mut sum = n;
            for &(other, j, q, normal) in &seam {
                if (part, i) != (other, j) && at.distance_squared(q) < 0.0002_f32.powi(2) {
                    sum += normal;
                }
            }
            if sum != n
                && let Some(blended) = sum.try_normalize()
            {
                f.parts[part].vertices[i][0].normal = blended;
            }
        }
        let style = look.face / 2 + 1;
        let standard = look.race == 5 || style % 2 == 1;
        let compact = look.race == 6 && matches!(style, 4 | 8);
        for tri in f.parts.iter_mut().flat_map(|p| &mut p.groups).flat_map(|g| &mut g.triangles) {
            if !tri.iter().all(|v| v.uv[0] * 512. < 59. && (310.0..=409.0).contains(&(v.uv[1] * 512.))) {
                continue;
            }
            for c in tri {
                let uv = c.uv.map(|q| q * 512.);
                if uv.iter().any(|q| (*q - q.round()).abs() > 0.05) {
                    continue;
                }
                let dest = match uv.map(|q| q as i32) {
                    [4, 384 | 392] if standard => [4., 389.],
                    [20 | 24 | 28, 368] if standard || compact => [25., 368.],
                    [20, 380] | [24, 384] if standard => [20., 382.],
                    [12, 380] if look.race == 5 && matches!(style, 2 | 6) => [15., 380.],
                    [12 | 16, 340] if compact => [14., 340.],
                    _ => continue,
                };
                c.uv = dest.map(|q| q / 512.);
            }
        }
    }
    // Restore the small panel below the Tarutaru ear fold.
    // In these two HD layouts all three corners originally
    // sampled one texel. Use the adjoining fold's skin tones.
    if matches!((look.race, look.face), (5, 0 | 1) | (6, 2 | 3))
        && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
    {
        let (point, samples) = if look.race == 5 {
            ([414.5, 870.5], [[434., 808.], [433., 888.], [439., 883.]])
        } else {
            ([207.5, 973.5], [[907., 916.], [878., 937.], [885., 935.]])
        };
        for part in &mut f.parts {
            let order = if part.mirrored { [0, 2, 1] } else { [0, 1, 2] };
            for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                if !tri
                    .iter()
                    .all(|v| (v.uv[0] * 1024. - point[0]).abs() < 0.05 && (v.uv[1] * 1024. - point[1]).abs() < 0.05)
                {
                    continue;
                }
                for (c, j) in tri.iter_mut().zip(order) {
                    c.uv = samples[j].map(|v| v / 1024.);
                }
            }
        }
    }

    // Hume F 6. One temple corner dips into a triangular hole
    // in the dye mask. Stay inside the same painted strand, leaving
    // a gutter for the lower mip levels and the adjacent face UVs.
    if look.race == 2
        && matches!(look.face, 10 | 11)
        && f.textures.first().is_some_and(|t| t.width == 2048 && t.height == 2048)
    {
        for part in &mut f.parts {
            for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                let same =
                    |uv: [f32; 2], x: f32, y: f32| (uv[0] * 2048. - x).abs() < 0.05 && (uv[1] * 2048. - y).abs() < 0.05;
                if tri.iter().any(|c| same(c.uv, 1832., 368.)) && tri.iter().any(|c| same(c.uv, 2000., 360.)) {
                    for c in tri {
                        if same(c.uv, 1912., 720.) {
                            c.uv[1] = 672. / 2048.;
                        }
                    }
                }
            }
        }
    }
    // Hume F 8. The corner of three cutout cards reaches the
    // first row of skin at 311. Leave a filtering gutter there.
    if look.race == 2
        && matches!(look.face, 14 | 15)
        && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
    {
        for part in &mut f.parts {
            for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                if !tri.iter().any(|v| (v.uv[1] * 1024. - 152.).abs() < 0.05) {
                    continue;
                }
                for v in tri {
                    if (v.uv[0] * 1024. - 168.).abs() < 0.05 && (v.uv[1] * 1024. - 312.).abs() < 0.05 {
                        v.uv[1] = 306. / 1024.;
                    }
                }
            }
        }
    }
    // Elvaan M 8 HD: a collapsed UV triangle on each side of the neck
    // addressed the transparent edge of the tail. Stitch only this
    // exact atlas and topology to its adjoining neck triangles.
    if look.race == 3 && look.face == 14 && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024) {
        for part in &mut f.parts {
            if part.vertices.len() != 153 {
                continue;
            }
            for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                if [112, 132, 111].iter().all(|n| tri.iter().any(|c| c.vertex == *n))
                    && tri.iter().any(|c| c.vertex == 112 && (c.uv[0] - 0.4160167).abs() < 0.00001)
                {
                    for c in tri.iter_mut() {
                        c.uv = match c.vertex {
                            112 => [184. / 512., 456. / 512.],
                            132 => [216. / 512., 424. / 512.],
                            _ => [256. / 512., 388. / 512.],
                        };
                    }
                }
                if ![135, 19, 111].iter().all(|n| tri.iter().any(|c| c.vertex == *n))
                    || !tri
                        .iter()
                        .all(|c| (c.uv[0] - 0.9995117).abs() < 0.00001 && (c.uv[1] - 0.9526367).abs() < 0.00001)
                {
                    continue;
                }
                for c in tri {
                    c.uv = match c.vertex {
                        135 => [256. / 512., 344. / 512.],
                        19 => [292. / 512., 344. / 512.],
                        _ => [256. / 512., 388. / 512.],
                    };
                }
            }
        }
    }
    // Keep mirrored rear UVs on the strand side of the iris bleed
    // margin. No change to eye texels or the silhouette.
    if look.race == 1 && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024) {
        for part in &mut f.parts {
            for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                if look.face == 2 {
                    for c in tri {
                        if matches!(c.vertex, 75 | 209)
                            && (c.uv[1] - 880. / 1024.).abs() < 0.00001
                            && ((c.uv[0] - 824. / 1024.).abs() < 0.00001 || (c.uv[0] - 912. / 1024.).abs() < 0.00001)
                        {
                            c.uv[1] = 850. / 1024.;
                        }
                    }
                } else if look.face == 12
                    && tri
                        .iter()
                        .all(|c| (c.uv[0] - 138. / 256.).abs() < 0.00001 && (c.uv[1] - 130. / 256.).abs() < 0.00001)
                {
                    // The underside used the same single sample as the temple.
                    for c in tri {
                        c.uv = [32. / 256., 215. / 256.];
                    }
                }
            }
        }
    }
    // Leave the beard points on their original cutout. The crown
    // and nape must end before that tile starts at v=184/256.
    if look.race == 8
        && (look.face == 0 || (shared_coat && look.face == 1))
        && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
    {
        for part in &mut f.parts {
            for (id, tri) in part.groups.iter_mut().flat_map(|g| &mut g.triangles).enumerate() {
                if matches!(id, 99 | 100 | 115 | 116 | 121) {
                    for c in tri {
                        if c.uv[0] >= 0.75 && c.uv[1] >= 0.71 && c.uv[1] <= 0.735 {
                            c.uv[1] = 178. / 256.;
                        }
                    }
                }
            }
        }
    }
    // The backs of these HD ears share hair texels. Keep the
    // existing vertices and move only ear UVs into adjacent skin.
    if matches!((look.race, look.face), (3, 6) | (4, 0)) {
        for part in &mut f.parts {
            let count = part.vertices.len();
            for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                let mut ids = tri.map(|c| c.vertex as usize);
                ids.sort_unstable();
                if look.race == 3 && count == 133 && matches!(ids, [42, 49, 53] | [38, 42, 49]) {
                    for c in tri.iter_mut() {
                        let [u, v] = c.uv;
                        c.uv = [(60. + (u * 256. - 60.) * 0.67) / 256., (107. + (v * 256. - 99.) * 0.52) / 256.];
                    }
                }
                // Inset the tip and rim samples away from padding shared
                // with a hair card on the reverse side of Elvaan F1.
                if look.race == 4 && count == 269 {
                    if matches!(ids, [217, 218, 221] | [248, 249, 252]) {
                        for c in tri.iter_mut() {
                            c.uv[0] = c.uv[0].max(225. / 256.);
                            c.uv[1] = c.uv[1].clamp(75. / 256., 90. / 256.);
                        }
                    }
                    if ids == [28, 83, 217] {
                        for c in tri.iter_mut() {
                            c.uv[1] = c.uv[1].max(44. / 256.);
                            c.uv[0] = c.uv[0].max(4. / 256.);
                        }
                    }
                }
                if look.race == 4
                    && count == 269
                    && matches!(
                        ids,
                        [28, 84, 219]
                            | [28, 218, 219]
                            | [218, 219, 221]
                            | [100, 248, 251]
                            | [100, 103, 251]
                            | [248, 251, 252]
                            | [84, 219, 220]
                            | [24, 84, 220]
                            | [103, 250, 251]
                            | [12, 103, 250]
                            | [217, 220, 221]
                            | [219, 220, 221]
                            | [249, 250, 252]
                            | [250, 251, 252]
                    )
                {
                    for c in tri.iter_mut() {
                        let x = c.uv[0] * 256.;
                        if x > 118. {
                            c.uv[0] = (118. + 0.17 * (x - 118.)) / 256.;
                        }
                    }
                }
            }
        }
    }
    // These HD brow polygons reuse scalp UVs. Route only their corners
    // to opaque, unused tiles reserved in the local color region table.
    if f.textures.first().is_some_and(|t| {
        t.width == t.height
            && t.width == if matches!((look.race, look.face), (1, 0) | (2, 0 | 2)) { 2048 } else { 1024 }
    }) {
        let (count, u, v, faces): (usize, f32, f32, &[usize]) = match (look.race, look.face) {
            (1, 2) => (243, 48., 113., &[134, 135, 136, 137, 138, 139, 140, 141, 142, 143]),
            (1, 4) => (148, 148., 184., &[162, 163, 164, 165]),
            (1, 6) => (103, 180., 244., &[24, 25, 26, 27]),
            (2, 0) => (157, 152., 162., &[111, 112, 118, 119]),
            (2, 6) => (234, 125., 129., &[107, 108, 109, 110, 115, 116, 117, 118]),
            (2, 14) => (123, 181., 84., &[72, 73, 74, 75, 126, 127]),
            (3, 0) => (149, 118., 102., &[62, 63, 64, 65]),
            (3, 2) => (145, 118., 75., &[65, 66, 67, 68, 69]),
            (3, 4) => (139, 161., 197., &[180, 181, 182, 183]),
            (3, 12) => (115, 113., 72., &[51, 52, 53, 54]),
            (4, 0) => (269, 230., 63., &[93, 94, 95, 96, 173, 174, 175, 176]),
            (4, 6) => (149, 247., 6., &[0, 47, 48, 49, 50]),
            (4, 8) => (145, 94., 39., &[88, 89, 90, 91, 92, 93]),
            (4, 14) => (246, 144., 81., &[159, 160, 161, 162, 163, 164, 165, 166]),
            (1, 0) => (144, 101., 160., &[99, 100, 101, 102, 103]),
            (2, 2) => (259, 82., 173., &[0, 1, 2, 3, 4, 5, 6, 7, 134, 135, 136, 137]),
            (2, 4) => (241, 135., 202., &[0, 1, 2, 3, 4, 5, 126, 127, 128, 129, 130, 131]),
            (5, 12) => (259, 206., 149., &[167, 168, 169, 170]),
            (1, 10) => (141, 244., 132., &[80, 81, 82, 87, 88]),
            (1, 14) => (147, 239., 204., &[87, 88, 89, 90]),
            (2, 8) => (228, 149., 207., &[139, 140, 141, 142, 153, 154, 155, 156, 273, 274, 279, 280]),
            (3, 8) => (145, 233., 120., &[94, 95, 96, 97]),
            (3, 10) => (141, 4., 5., &[104, 105, 106, 107]),
            (3, 14) => (153, 135., 136., &[98, 99, 100, 101, 102]),
            (4, 2) => (153, 171., 38., &[117, 118, 119, 120]),
            (4, 10) => (145, 54., 11., &[89, 90, 91, 92, 93]),
            (4, 12) => (127, 141., 158., &[47, 48, 49, 50]),
            _ => (0, 0., 0., &[]),
        };
        for part in f.parts.iter_mut().take(2).filter(|p| p.vertices.len() == count && count > 0) {
            for (id, tri) in part.groups.iter_mut().flat_map(|g| &mut g.triangles).enumerate() {
                if faces.contains(&id) {
                    for c in tri {
                        c.uv = [(u + 3. + 3. * c.uv[0]) / 256., (v + 3. + 3. * c.uv[1]) / 256.];
                    }
                }
            }
        }
    }
    // Tarutaru M2 HD. Shape only the loose crown and bang panels.
    // Mesh space is head-local: +X up, -Y forward, Z across the brow.
    if (look.race, look.face) == (5, 2) && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024) {
        // Rear and temple strips share UVs. Index by the original
        // triangle corners so both mirrored copies use the same cut.
        const REAR: &[([[u16; 2]; 3], [[u16; 2]; 3])] = &[
            ([[360, 412], [352, 456], [432, 420]], [[500, 444], [504, 456], [433, 443]]),
            ([[432, 464], [432, 420], [352, 456]], [[435, 464], [433, 443], [504, 456]]),
            ([[356, 508], [440, 508], [352, 456]], [[500, 508], [440, 508], [504, 456]]),
            ([[432, 464], [352, 456], [440, 508]], [[435, 464], [504, 456], [440, 508]]),
            ([[452, 452], [356, 448], [360, 412]], [[391, 452], [357, 448], [366, 412]]),
            ([[360, 412], [448, 416], [452, 452]], [[366, 412], [393, 416], [391, 452]]),
            ([[352, 508], [356, 448], [452, 452]], [[361, 508], [357, 448], [391, 452]]),
            ([[452, 452], [488, 508], [352, 508]], [[391, 452], [389, 508], [361, 508]]),
            ([[432, 416], [432, 460], [352, 412]], [[391, 416], [382, 460], [357, 412]]),
            ([[352, 456], [352, 412], [432, 460]], [[360, 456], [357, 412], [382, 460]]),
            ([[432, 420], [432, 464], [504, 416]], [[432, 420], [432, 464], [391, 416]]),
            ([[504, 464], [504, 416], [432, 464]], [[382, 464], [391, 416], [432, 464]]),
            ([[440, 508], [364, 508], [352, 456]], [[370, 508], [354, 508], [360, 456]]),
            ([[432, 460], [440, 508], [352, 456]], [[382, 460], [370, 508], [360, 456]]),
            ([[504, 464], [432, 464], [436, 508]], [[382, 464], [432, 464], [436, 508]]),
            ([[436, 508], [508, 508], [504, 464]], [[436, 508], [372, 508], [382, 464]]),
        ];
        for part in &mut f.parts {
            for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                let uv = tri.map(|c| c.uv.map(|v| (512. * v).round() as u16));
                if !uv.iter().all(|p| p[1] >= 410) {
                    continue;
                }
                if let Some((src, dst)) = REAR.iter().find(|(src, _)| uv.iter().all(|q| src.contains(q))) {
                    for (c, q) in tri.iter_mut().zip(uv) {
                        if let Some(j) = src.iter().position(|a| *a == q) {
                            c.uv = dst[j].map(|v| v as f32 / 512.);
                        }
                    }
                }
            }
        }
        for part in &mut f.parts {
            if part.cloth {
                continue;
            }
            let mut locks = vec![false; part.vertices.len()];
            for group in &part.groups {
                let count = group.triangles.len();
                if !matches!(count, 4 | 9 | 15 | 71) {
                    continue;
                }
                for tri in &group.triangles {
                    for c in tri {
                        locks[c.vertex as usize] = true;
                    }
                }
            }
            for (v, selected) in part.vertices.iter_mut().zip(locks) {
                if !selected || v.len() != 1 || v[0].bone != 7 {
                    continue;
                }
                let b = &mut v[0];
                let Vec3 { x, y, z } = b.pos;
                let ease = |t: f32| {
                    let t = t.clamp(0., 1.);
                    t * t * (3. - 2. * t)
                };
                if x > 0.322 && y > 0. && y < 0.07 && z.abs() < 0.05 {
                    // Bend the two tips together, leaving the root anchored.
                    let bend = ease((x - 0.322) / 0.073);
                    b.pos += Vec3::new(-0.012, 0.009, 0.036) * bend;
                } else if y < -0.090 && x > 0.090 && z.abs() < 0.14 {
                    let front = ease((-y - 0.090) / 0.054);
                    let sweep = front * ease((0.263 - x) / 0.149) * ease((0.14 - z.abs()) / 0.09);
                    let lift = 0.016 + 0.019 * ease((z + 0.014) / 0.076);
                    b.pos += Vec3::new(lift, -0.004, -0.034) * sweep;
                    // The model 14 cap is 171 mm forward at centre,
                    // tapering to 152 mm over the temples. Tuck only
                    // the raised fringe behind its band.
                    if look.head == 14 {
                        let rim = -0.156 + 0.28 * b.pos.z.abs();
                        let tuck = ease((b.pos.x - 0.109) / 0.026);
                        b.pos.y += (rim - b.pos.y).max(0.) * tuck;
                    }
                }
            }
        }
    }
    let trial = match (look.race, look.face) {
        (1, 0) => ("hm_hed11", 2048),
        (3, 0) => ("em_h81_1", 1024),
        (7, 8) => ("tl_h08hd", 1024),
        (8, 0) => ("gl_h_11_", 1024),
        _ => ("", 0),
    };
    if trial.1 != 0 && f.textures.first().is_some_and(|t| t.width == trial.1 && t.height == trial.1) {
        for part in &mut f.parts {
            if part.groups.iter().any(|g| g.texture.ends_with(trial.0)) {
                sculpt_rim(part, look.race as u8);
            }
        }
    }
    // Hume F1 HD reuses one strip for crown flyaways, short
    // mantle and long ponytail. Give them distinct vertical bands.
    if look.race == 2 && look.face == 0 && f.textures.first().is_some_and(|t| t.width == 2048 && t.height == 2048) {
        for part in &mut f.parts {
            if part.cloth
                || part.vertices.len() != 157
                || part.vertices[90].first().is_none_or(|v| v.bone != 30)
                || part.vertices[150].first().is_none_or(|v| v.bone != 37)
            {
                continue;
            }
            for group in &mut part.groups {
                for tri in &mut group.triangles {
                    if !tri.iter().all(|v| (255.5..=376.5).contains(&(512. * v.uv[0])) && v.uv[1] * 512. < 89.) {
                        continue;
                    }
                    let crown = tri.iter().any(|v| matches!(v.vertex, 89..=92));
                    let upper = tri.iter().any(|v| matches!(v.vertex, 150..=153));
                    for v in tri {
                        let [u, y] = v.uv.map(|n| n * 512.);
                        let (u, y) = if crown {
                            (u, 2. + (y - 26.) * 0.19)
                        } else if upper {
                            (
                                match v.vertex {
                                    150 | 152 => 321.,
                                    83 | 84 => 350.,
                                    _ => u,
                                },
                                16. + y * 0.48,
                            )
                        } else {
                            let x = match v.vertex {
                                83 | 84 => 349.,
                                85 => 332.,
                                95 | 98 | 99 | 100 => 304.,
                                93 | 101 | 102 | 103 | 104 => 277.,
                                94 | 105 => 257.,
                                _ => u,
                            };
                            (x, 42. + y * 0.51)
                        };
                        v.uv = [u / 512., y / 512.];
                    }
                }
            }
        }
    }
    // HD ties. The inside of a few tail cards is visible from
    // the back. Its authored normals face the skull and the second
    // tier reads as a dark rectangle under the top layer. Borrow
    // the direction of the adjacent outer lock in each bone's own
    // frame. Preserve positions, weights, mirrored halves and UVs.
    if f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024) {
        for part in &mut f.parts {
            if part.cloth {
                continue;
            }
            let links: &[(usize, usize, f32)] = match (look.race, look.face, part.vertices.len()) {
                (1, 10 | 11, 141) => &[(81, 80, 0.71), (86, 85, 0.78), (87, 88, 0.64), (77, 78, 0.48)],
                (3, 4 | 5, 139) => {
                    &[(89, 84, 0.77), (91, 88, 0.63), (96, 97, 0.73), (99, 98, 0.75), (90, 85, 0.64), (94, 87, 0.44)]
                }
                (3, 14 | 15, 153) => &[
                    (102, 85, 0.59),
                    (107, 97, 0.68),
                    (108, 97, 0.47),
                    (139, 87, 0.76),
                    (140, 86, 0.73),
                    (136, 86, 0.50),
                ],
                // Tarutaru. The paired faces share each of these meshes.
                // Blend just the inward normals of the second layer.
                (5, 4 | 5 | 12 | 13, 259) => &[
                    (152, 150, 0.64),
                    (155, 153, 0.53),
                    (168, 167, 0.53),
                    (171, 174, 0.51),
                    (172, 173, 0.31),
                    (170, 173, 0.48),
                    (151, 150, 0.57),
                    (154, 153, 0.44),
                    (169, 166, 0.34),
                ],
                (5, 6 | 7 | 14 | 15, 269) => &[
                    (164, 165, 0.76),
                    (166, 167, 0.79),
                    (170, 171, 0.76),
                    (172, 173, 0.63),
                    (180, 165, 0.72),
                    (181, 165, 0.49),
                    (182, 171, 0.72),
                    (174, 171, 0.62),
                    (178, 177, 0.55),
                ],
                (6, 0 | 1 | 8 | 9, 278) => &[
                    (206, 197, 0.66),
                    (180, 179, 0.72),
                    (177, 178, 0.73),
                    (193, 194, 0.64),
                    (152, 154, 0.64),
                    (168, 167, 0.75),
                    (162, 161, 0.83),
                    (165, 166, 0.59),
                    (153, 154, 0.51),
                ],
                (6, 6 | 7 | 14 | 15, 243) => &[
                    (188, 177, 0.66),
                    (189, 178, 0.66),
                    (190, 179, 0.66),
                    (191, 183, 0.57),
                    (192, 184, 0.66),
                    (181, 180, 0.48),
                ],
                _ => continue,
            };
            // The covered underside of these two tied sections is
            // separate from the feathered perimeter. Retain its
            // original vertices and the cutout of every outer card.
            if look.race == 5 && part.vertices.len() == 269 {
                // The inner cap shared a single texture row on all
                // three corners. Continue the adjacent strand field
                // across its width, keeping the tip pigment.
                for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                    if tri.iter().all(|v| matches!(v.vertex, 180..=182)) {
                        for v in tri {
                            let (u, t) = match v.vertex {
                                180 => (436., 450.),
                                181 => (464., 422.),
                                _ => (424., 416.),
                            };
                            v.uv = [u / 512., t / 512.];
                        }
                    }
                }
            } else if look.race == 3 && part.vertices.len() == 153 {
                // The inner liner sampled the same cutouts as
                // the outer tips. Use the solid part of the lock
                // where a double cutout exposed the dark tie.
                for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                    if tri.iter().all(|v| matches!(v.vertex, 102 | 107 | 139 | 140)) {
                        for v in tri {
                            v.uv[0] = (429. + (v.uv[0] * 512. - 448.) * 0.99) / 512.;
                        }
                    }
                }
            }
            for &(dst, donor, amount) in links {
                let guide = part.vertices[donor].clone();
                for v in &mut part.vertices[dst] {
                    if !matches!((look.race, v.bone), (1, 56) | (3, 30 | 39 | 40) | (5 | 6, 7)) {
                        continue;
                    }
                    let Some(other) = guide.iter().find(|p| p.bone == v.bone) else { continue };
                    if other.normal.length_squared() < 1e-9 {
                        continue;
                    }
                    let n = v.normal.normalize_or_zero().lerp(other.normal.normalize(), amount);
                    if n.length_squared() >= 0.04 {
                        v.normal = n.normalize() * v.weight;
                    }
                }
            }
        }
    }
    // Elvaan M8 HD. The topknot cards reach x=511.5 on the 512
    // atlas. Filtering across the wrap brought the custom beard
    // from x=0 onto the back of the head. Give just the outer
    // edge of these cards room for the mip footprint.
    if look.race == 3
        && look.face == 14
        && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
        && f.parts.iter().any(|p| p.vertices.len() == 153)
    {
        for part in &mut f.parts {
            for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                if tri.iter().all(|v| v.uv[0] >= 391. / 512. && v.uv[1] >= 387. / 512.) {
                    for v in tri {
                        v.uv[0] = v.uv[0].min(503. / 512.);
                    }
                }
            }
        }
    }
    // Hume M6 HD ponytail. The inner panel originally sampled a
    // single column of the atlas. Span the fibres across its width.
    if look.race == 1 && look.face == 10 && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024) {
        for part in &mut f.parts {
            if part.cloth
                || part.vertices.len() != 141
                || !(70..=88).all(|i| part.vertices[i].first().is_some_and(|v| v.bone == 56))
            {
                continue;
            }
            for group in &mut part.groups {
                for tri in &mut group.triangles {
                    if !tri.iter().all(|v| matches!(v.vertex, 70 | 75 | 77 | 81)) {
                        continue;
                    }
                    for v in tri {
                        let (u, y) = match v.vertex {
                            70 => (161., 196.),
                            75 => (184., 196.),
                            77 => (196., 216.),
                            _ => (161., 214.),
                        };
                        v.uv = [u / 256., y / 256.];
                    }
                }
            }
            // Taper the outer cards and stagger their ends, keeping
            // shared ring points coincident on both mirrored halves.
            for (i, dx, dy, scale) in [
                (76, 0., 0., 0.94),
                (77, 0., 0., 0.94),
                (78, 0., -0.002, 0.98),
                (79, 0., -0.003, 1.),
                (80, 0., -0.003, 1.),
                (82, -0.006, 0.003, 1.),
                (83, 0.009, 0.001, 0.77),
                (84, 0.003, 0., 0.88),
                (85, -0.004, 0.002, 1.),
                (86, -0.006, -0.001, 1.),
                (87, 0.002, 0., 0.82),
                (88, 0.003, 0., 0.78),
            ] {
                for v in &mut part.vertices[i] {
                    v.pos += Vec3::new(dx, dy, 0.) * v.weight;
                    v.pos.z *= scale;
                }
            }
        }
    }
    // Hume F2 HD. The outer tail is a half-shell. Close the throat
    // and build a shorter inner layer on the same four skinning bones.
    if look.race == 2 && look.face == 2 && f.textures.first().is_some_and(|t| t.width == 2048 && t.height == 2048) {
        for part in &mut f.parts {
            if part.vertices.len() != 259 || part.cloth {
                continue;
            }
            // Match both inner panels to the outer lock's strand
            // cutouts. The old opaque underlay made a wedge at the
            // cheek and the opposite side had a bare back face.
            for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                match tri.map(|c| c.vertex) {
                    [10, 75, 204] | [10, 204, 205] | [199, 72, 81] | [81, 200, 199] => {
                        for c in tri {
                            let [u, v] = match c.vertex {
                                10 => [388., 74.],
                                75 => [392., 38.],
                                204 => [348.5, 32.25],
                                205 => [312.5, 50.],
                                81 => [176., 30.],
                                72 => [180., 4.],
                                199 => [134., 0.25],
                                _ => [102., 18.],
                            };
                            c.uv = [u / 512., v / 512.];
                        }
                    }
                    _ => {}
                }
            }
            let Some(group) =
                part.groups.iter_mut().find(|g| g.triangles.iter().any(|t| t.map(|c| c.vertex) == [125, 123, 128]))
            else {
                continue;
            };
            let verts = &mut part.vertices;
            if ![(64, 30), (123, 37), (128, 38), (134, 39)]
                .iter()
                .all(|&(j, b): &(usize, usize)| verts[j].first().is_some_and(|i| i.bone == b))
            {
                continue;
            }
            // Round the high break where the tied section turns down.
            // Positions in the DAT are already multiplied by bone weight.
            for (j, dx, dy) in [
                (150, -0.003, 0.003),
                (151, -0.014, 0.003),
                (145, -0.006, 0.006),
                (146, -0.006, 0.006),
                (125, 0., 0.004),
                (126, 0., 0.004),
                (127, 0., 0.005),
                (132, 0., 0.003),
            ] {
                for b in &mut verts[j] {
                    b.pos += Vec3::new(dx, dy, 0.) * b.weight;
                }
            }
            // The edge vertices are shared with the original hair.
            // Copy the endpoint weights across each ring and sweep
            // the inside toward the neck, tapering the free ends.
            // The old open rim landed in transparent padding.
            // Move the joint onto the locks, retaining alpha only
            // at the free ends. Both halves meet at the same UVs.
            for tri in &mut group.triangles {
                for c in tri {
                    match c.vertex {
                        123 | 124 => c.uv = [95. / 256., 6. / 256.],
                        128 | 129 => c.uv = [57. / 256., 12. / 256.],
                        134 | 137 => c.uv = [27. / 256., 10. / 256.],
                        130 | 131 if c.uv[1] < 10. / 256. => c.uv[1] = 13. / 256.,
                        _ => {}
                    }
                }
            }
            let mut rows = Vec::new();
            for (ring, (left, right, depth, u)) in [
                (64usize, 66usize, 0.004f32, 126.),
                (148, 149, 0.010, 121.),
                (144, 147, 0.011, 110.),
                (123, 124, 0.012, 95.),
                (128, 129, 0.013, 57.),
                (134, 137, 0.003, 27.),
            ]
            .into_iter()
            .enumerate()
            {
                let mut row = Vec::new();
                for k in 0..=6 {
                    let side = (3. - k as f32) / 3.;
                    let arc = (1.0 - side * side).sqrt();
                    let vertex = if k == 0 {
                        left as u16
                    } else if k == 6 {
                        right as u16
                    } else {
                        let mut influences = verts[left].clone();
                        for inf in &mut influences {
                            let Some(across) = verts[right].iter().find(|b| b.bone == inf.bone) else { continue };
                            let t = 0.5 - 0.5 * side;
                            inf.pos = inf.pos.lerp(across.pos, t);
                            inf.weight += t * (across.weight - inf.weight);
                            let down = if ring == 5 { [0., 0.006, 0.010, 0.013, 0.009, 0.004, 0.][k] } else { 0. };
                            let d = if ring == 5 { -0.014 * arc } else { depth * arc };
                            let (offset, normal) = if inf.bone == 30 {
                                (Vec3::new(-d, 0., 0.), Vec3::new(-arc, 0., side))
                            } else {
                                (Vec3::new(-down, -d, 0.), Vec3::new(0., -arc, side))
                            };
                            inf.pos += offset * inf.weight;
                            inf.normal = normal * inf.weight;
                        }
                        let idx = verts.len() as u16;
                        verts.push(influences);
                        idx
                    };
                    // Follow the painted sweep, with one continuous
                    // coordinate across the underlayer (no mirrored fold).
                    let lateral = k as f32 / 6.;
                    let (low, high) = [(5., 23.), (6., 24.), (8., 28.), (9., 27.), (10., 24.), (8., 24.)][ring];
                    let v = low + (high - low) * lateral;
                    let tip = if ring == 5 { [0., -2., -1., -3., -2., -1., 0.][k] } else { 0. };
                    row.push(Corner { vertex, uv: [(u + tip) / 256., v / 256.] });
                }
                rows.push(row);
            }
            for pair in rows.windows(2) {
                for j in 0..6 {
                    let (a, b, c, d) = (pair[0][j], pair[0][j + 1], pair[1][j], pair[1][j + 1]);
                    group.triangles.extend([[a, b, c], [c, b, d]]);
                }
            }
        }
    }
    // Hume F5. Both pointed sideburns reached into a brown
    // compressed border. Finish inside the lock, clear of the ear.
    if look.race == 2 && look.face == 8 && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024) {
        for part in &mut f.parts {
            if part.vertices.len() != 228 || part.cloth {
                continue;
            }
            for group in &mut part.groups {
                for tri in &mut group.triangles {
                    if !matches!(tri.map(|c| c.vertex), [37, 78, 77] | [80, 41, 79]) {
                        continue;
                    }
                    for c in tri {
                        if matches!(c.vertex, 78 | 80) && c.uv == [168. / 512., 12. / 512.] {
                            c.uv = [151. / 512., 16. / 512.];
                        }
                    }
                }
            }
        }
    }
    // Hume F6 side lock. Retain the same head/neck skin weights
    // and atlas. Mirror the lock only, reversing triangle winding.
    if look.race == 2 && look.face == 10 && f.textures.first().is_some_and(|t| t.width == 2048 && t.height == 2048) {
        for part in &mut f.parts {
            if part.vertices.len() != 199 {
                continue;
            }
            let mut copies = [None; 199];
            let mut index = 0;
            for group in &mut part.groups {
                let mut extra = Vec::new();
                for tri in &mut group.triangles {
                    let k = index;
                    index += 1;
                    if matches!(k,0..=3|130..=133) {
                        for c in tri.iter_mut() {
                            c.uv = [(132. + 6. * c.uv[0]) / 256., (178. + 6. * c.uv[1]) / 256.];
                        }
                    }
                    if !matches!(k,138|140|235|236|255..=273|279..=290|297..=301) {
                        continue;
                    }
                    let mut twin = *tri;
                    twin.swap(1, 2);
                    for c in &mut twin {
                        let old = c.vertex as usize;
                        c.vertex = *copies[old].get_or_insert_with(|| {
                            let mut inf = part.vertices[old].clone();
                            for w in &mut inf {
                                w.pos.z = -w.pos.z;
                                w.normal.z = -w.normal.z;
                            }
                            let i = part.vertices.len() as u16;
                            part.vertices.push(inf);
                            i
                        });
                    }
                    extra.push(twin);
                }
                group.triangles.extend(extra);
            }
        }
    }

    if look.face < 16 && std::env::var("TIMELESS_CLASSIC_FACES").as_deref() != Ok("1") {
        if let Some(t) = f.textures.first().filter(|t| t.width == t.height) {
            fit_feathers(&mut f.parts, look.race * 10 + (look.face / 2) as u8 + 1, t.width);
            if look.race == 8 && t.width == 1024 {
                tufts::attach(ch, &mut f.parts, usize::from(look.face / 2), &t.name);
            }
        }
    }
    if look.race == 4 && look.face < 16 && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024) {
        for part in &mut f.parts {
            pinna::align(part, (look.face / 2 + 1) as u8);
        }
    }
    // Lucent cheek seam. Two triangles on HM3B share the eyebrow
    // relocation island. Rejoin the original neighbouring UVs on
    // both halves only when the mesh and atlas exactly match.
    if look.race == 1
        && matches!(look.face, 4 | 5)
        && f.textures.first().is_some_and(|p| p.width == 1024 && p.height == 1024)
    {
        for part in &mut f.parts {
            if part.vertices.len() != 148 {
                continue;
            }
            for tri in part.groups.iter_mut().flat_map(|g| g.triangles.iter_mut()) {
                for (ids, check, uv) in [
                    (
                        [78, 126, 127],
                        [[379.36, 530.59], [500.96, 545.79], [447.76, 773.79]],
                        [[304., 760.], [392., 888.], [240., 864.]],
                    ),
                    (
                        [137, 126, 6],
                        [[305.11, 525.87], [289.91, 427.07], [373.51, 525.87]],
                        [[432., 912.], [392., 888.], [448., 784.]],
                    ),
                ] {
                    if tri.map(|t| t.vertex) == ids
                        && (0..3).all(|j| (0..2).all(|k| (tri[j].uv[k] * 1024. - check[j][k]).abs() < 0.03))
                    {
                        for j in 0..3 {
                            tri[j].uv = uv[j].map(|u| u / 1024.);
                        }
                    }
                }
            }
        }
    }
}

// Copy a single matching patch between two 1024² HD atlases. Do not
// replace a rectangular block, since the crest and fringe share this row.
fn transfer_ear_panel(src: &[u8], dst: &mut [u8], coords: [[f32; 2]; 3]) {
    let p = coords.map(|v| glam::Vec2::from_array(v) * 1024.);
    let bound = |axis: usize| {
        let a = p.map(|q| q[axis] as usize);
        (*a.iter().min().unwrap()).saturating_sub(2)..(*a.iter().max().unwrap() + 3).min(1024)
    };
    let sign = (p[1] - p[0]).perp_dot(p[2] - p[0]).signum();
    for y in bound(1) {
        for x in bound(0) {
            let q = glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            if (0..3).all(|i| {
                let edge = p[(i + 1) % 3] - p[i];
                sign * edge.perp_dot(q - p[i]) >= -2. * edge.length()
            }) {
                let i = 4 * (1024 * y + x);
                dst[i..i + 4].copy_from_slice(&src[i..i + 4]);
            }
        }
    }
}
