//! Character models: skeleton (0x29), skinned mesh (0x2A), animation (0x2B) and textures (0x20).

mod keeper_faces;
use super::zone::{Texture, parse_img};
use super::{DatIndex, chunks};
use anyhow::{Context, Result, bail};
use glam::{Quat, Vec3};

fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn i32_at(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn f32_at(b: &[u8], o: usize) -> f32 {
    f32::from_bits(u32_at(b, o))
}
fn vec3_at(b: &[u8], o: usize) -> Vec3 {
    Vec3::new(f32_at(b, o), f32_at(b, o + 4), f32_at(b, o + 8))
}
fn name_at(b: &[u8], o: usize, len: usize) -> String {
    let s = &b[o..o + len];
    let end = s.iter().position(|&c| c == 0).unwrap_or(len);
    String::from_utf8_lossy(&s[..end]).trim_end().to_string()
}

#[derive(Clone, Debug)]
pub struct Bone {
    /// Unused for bone 0.
    pub parent: usize,
    #[allow(dead_code)] // format field, not read
    pub term: u8,
    /// Rest rotation and translation relative to the parent.
    pub rot: Quat,
    pub pos: Vec3,
}

#[derive(Clone, Debug)]
pub struct Skeleton {
    pub name: String,
    pub bones: Vec<Bone>,
    /// Attach points after the bones (FUN_100343f0): (bone, translation); point 2 anchors the name plate and
    /// the target arrow (actor +0x8a6 / +0x8a7 default 2).
    pub points: Vec<(u16, Vec3)>,
    /// Each point's rotation (x, y, z radians), for the bone-frame attach modes 9..0xc.
    pub point_rots: Vec<Vec3>,
    /// Head look limits (FUN_10035270): {horizontal, vertical, depth} for the bones of points 3 and 7, at the end
    /// of the point table + 0x48.
    pub look_limits: [[f32; 3]; 2],
    /// Bounding boxes (FUN_100cfb40) at the end of the point table: 0 standing, 1 engaged / sitting / riding, 2
    /// dead; six floats each (y b0..b1, x +-b2 / b3, z b4..b5).
    pub boxes: Vec<[f32; 6]>,
    /// Cloth collision spheres (FUN_10035290: the end of the point table + 0x6c, 64 slots of 0x12 bytes): bone,
    /// radius and the centre in the bone's frame. Cloth meshes pick theirs by index.
    pub spheres: Vec<ClothSphere>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClothSphere {
    pub bone: i16,
    pub radius: f32,
    pub offset: Vec3,
}

/// u16 ?, u16 bone count, then 30-byte bones: parent u8, term u8, quat xyzw, translation xyz.
pub fn parse_skeleton(name: String, d: &[u8]) -> Result<Skeleton> {
    if d.len() < 4 {
        bail!("skeleton {name}: chunk too short");
    }
    let n = u16_at(d, 2) as usize;
    if 4 + n * 30 > d.len() {
        bail!("skeleton {name}: {n} bones overrun the chunk");
    }
    let bones = (0..n)
        .map(|i| {
            let o = 4 + i * 30;
            Bone {
                parent: if i == 0 { 0 } else { d[o] as usize },
                term: d[o + 1],
                rot: Quat::from_xyzw(f32_at(d, o + 2), f32_at(d, o + 6), f32_at(d, o + 10), f32_at(d, o + 14)),
                pos: vec3_at(d, o + 18),
            }
        })
        .collect::<Vec<_>>();
    if bones.iter().enumerate().skip(1).any(|(i, b)| b.parent >= i) {
        bail!("skeleton {name}: a parent does not precede its child");
    }
    // u16 count, u16 0xffff, then 26-byte points {i16 bone, f32 rotation xyz, f32 translation xyz}.
    let at = 4 + n * 30;
    let count = if at + 4 <= d.len() { u16_at(d, at) as usize } else { 0 };
    let points = (0..count)
        .map_while(|i| {
            let o = at + 4 + i * 26;
            (o + 26 <= d.len()).then(|| (u16_at(d, o), vec3_at(d, o + 14)))
        })
        .collect();
    let point_rots = (0..count)
        .map_while(|i| {
            let o = at + 4 + i * 26;
            (o + 26 <= d.len()).then(|| vec3_at(d, o + 2))
        })
        .collect();
    let lim = at + 4 + count * 26 + 0x48;
    let look_limits = [0, 1].map(|i| {
        [0, 1, 2].map(|k| if lim + 12 * i + 4 * k + 4 <= d.len() { f32_at(d, lim + 12 * i + 4 * k) } else { 0.0 })
    });
    let at_box = at + 4 + count * 26;
    let boxes = (0..3)
        .take_while(|i| at_box + 0x18 * i + 0x18 <= d.len())
        .map(|i| std::array::from_fn(|k| f32_at(d, at_box + 0x18 * i + 4 * k)))
        .collect();
    // FUN_10035290 (FUN_10035270(0) + 0x24): 64 slots of {s16 bone, f32 radius, f32 offset xyz}, unused ones 0xCD
    // fill.
    let sph = at_box + 0x6c;
    let spheres = (0..64)
        .map(|i| sph + i * 0x12)
        .take_while(|o| o + 0x12 <= d.len())
        .map(|o| ClothSphere { bone: u16_at(d, o) as i16, radius: f32_at(d, o + 2), offset: vec3_at(d, o + 6) })
        .collect();
    Ok(Skeleton { name, bones, points, point_rots, look_limits, boxes, spheres })
}

/// One bone's share of a vertex. `pos`/`normal` are pre-scaled by `weight` in the file.
#[derive(Clone, Copy, Debug, Default)]
pub struct Influence {
    pub bone: usize,
    pub pos: Vec3,
    pub normal: Vec3,
    pub weight: f32,
}

// Studio 90. Selected from the decoded HD heads. Each entry gives the
// atlas width, rigid head joint, bridge/tip/underside and connected edges.
// A Tarutaru button has its own radial topology instead of a long bridge.
#[rustfmt::skip]
fn nasal_edges(code: u8) -> Option<(usize,usize,[u16;3],&'static [(u16,u16)])> {
    Some(match code {
        11 => (2048, 52, [6,7,8], &[(6,7), (6,55), (7,8), (7,55), (8,13), (8,50), (8,55), (50,55)]),
        12 => (1024, 52, [10,11,12], &[(10,11), (10,44), (10,131), (11,12), (11,44), (11,131), (12,14), (12,27), (12,44), (12,121), (12,131), (27,44), (121,131)]),
        13 => (1024, 52, [67,68,69], &[(67,68), (67,86), (68,69), (68,86), (69,71), (69,81), (69,86), (81,86)]),
        14 => (1024, 52, [27,21,22], &[(21,22), (21,27), (21,33), (22,24), (22,31), (22,33), (27,33), (31,33)]),
        15 => (1024, 52, [55,10,11], &[(10,11), (10,31), (10,55), (11,13), (11,26), (11,31), (26,31)]),
        16 => (1024, 52, [54,23,24], &[(23,24), (23,34), (23,54), (24,25), (24,34)]),
        17 => (1024, 52, [21,7,8], &[(7,8), (7,21), (7,46), (45,46)]),
        18 => (1024, 52, [67,68,69], &[(67,68), (67,85), (68,69), (68,85), (69,71), (69,79), (69,85), (79,85)]),
        21 => (2048, 30, [46,47,49], &[(46,47), (46,67), (47,49), (47,67), (49,50), (49,66), (49,67), (66,67)]),
        22 => (2048, 30, [44,46,50], &[(43,44), (43,46), (43,49), (43,50), (44,46), (44,58), (46,50), (46,58), (49,50), (50,51), (50,58), (50,60), (58,60)]),
        23 => (1024, 30, [27,29,33], &[(26,27), (26,29), (26,33), (27,29), (27,38), (29,33), (29,38), (33,34), (33,38)]),
        24 => (1024, 30, [67,61,62], &[(61,62), (61,67), (61,77), (61,105), (62,64), (62,73), (62,77), (62,103), (62,105), (67,77), (67,105), (73,77), (103,105)]),
        25 => (1024, 30, [116,117,121], &[(115,116), (115,117), (115,120), (115,121), (116,117), (116,127), (117,121), (117,127), (120,121), (121,122), (121,127), (121,128), (127,128)]),
        26 => (2048, 30, [57,60,64], &[(57,58), (57,60), (57,74), (58,60), (58,64), (60,64), (60,74), (64,65), (64,74)]),
        27 => (1024, 30, [41,42,44], &[(41,42), (41,69), (42,44), (42,69), (44,45), (44,69), (44,71), (69,71)]),
        28 => (1024, 30, [13,14,16], &[(13,14), (13,49), (14,16), (14,49), (16,17), (16,49)]),
        31 => (1024, 30, [0,72,71], &[(0,72), (0,74), (47,71), (71,72), (71,73), (71,74), (72,74), (47,74), (48,74)]),
        32 => (1024, 30, [0,1,2], &[(0,1), (0,19), (1,2), (1,19), (2,4), (2,19), (2,20), (19,20), (19,21)]),
        33 => (1024, 30, [22,69,68], &[(22,69), (22,71), (68,69), (68,70), (68,71), (69,71), (61,71), (60,71)]),
        34 => (2048, 30, [20,21,22], &[(20,21), (20,66), (21,22), (21,66), (22,24), (22,65), (22,66), (65,66), (64,66)]),
        35 => (1024, 30, [47,48,49], &[(47,48), (47,70), (48,49), (48,70), (49,51), (49,70), (68,70), (69,70)]),
        36 => (1024, 30, [75,68,69], &[(56,68), (56,69), (56,75), (68,69), (68,75), (69,82), (56,58), (56,57)]),
        37 => (1024, 30, [29,16,17], &[(16,17), (16,29), (16,47), (17,19), (17,38), (17,47), (29,47), (38,47)]),
        38 => (1024, 30, [70,62,74], &[(16,74), (44,70), (44,73), (62,70), (62,73), (62,74), (70,73), (73,74), (15,73), (32,73)]),
        41 => (1024, 57, [82,70,71], &[(70,71), (70,82), (70,86), (70,105), (71,73), (71,86), (71,88), (71,101), (71,105), (82,86), (82,105), (86,88), (101,105)]),
        42 => (1024, 57, [20,8,9], &[(8,9), (8,20), (8,29), (9,11), (9,25), (9,29), (20,29), (25,29)]),
        43 => (1024, 57, [30,1,2], &[(1,2), (1,26), (1,30), (1,97), (2,4), (2,25), (2,26), (2,97), (2,99), (25,26), (26,30), (30,97), (97,99)]),
        44 => (1024, 57, [15,5,6], &[(5,6), (5,15), (5,29), (6,8), (6,19), (6,29), (15,29), (19,29)]),
        45 => (1024, 57, [18,11,12], &[(11,12), (11,18), (11,56), (12,14), (12,56), (18,56)]),
        46 => (1024, 57, [18,2,3], &[(2,3), (2,15), (2,18), (3,5), (3,14), (3,15), (14,15), (15,18)]),
        47 => (1024, 57, [27,2,3], &[(2,3), (2,23), (2,27), (3,5), (3,22), (3,23), (22,23), (23,27)]),
        48 => (1024, 57, [31,4,5], &[(4,5), (4,27), (4,31), (4,124), (5,27), (5,124), (26,27), (27,31), (31,124), (124,126)]),
        51 => (1024, 7, [0,0,0], &[(24,26), (24,41), (24,42), (25,26), (25,42), (25,43), (26,42), (30,41), (30,42), (39,42), (39,43), (41,42), (42,43)]),
        52 => (1024, 7, [0,0,0], &[(177,203), (194,196), (194,201), (195,196), (195,202), (195,203), (196,201), (196,202), (197,201), (197,202), (197,203), (201,202), (202,203)]),
        53 => (1024, 7, [0,0,0], &[(72,74), (72,80), (73,74), (73,81), (73,82), (74,80), (74,81), (75,80), (75,81), (75,82), (79,82), (80,81), (81,82)]),
        54 => (1024, 7, [0,0,0], &[(23,25), (23,34), (24,26), (24,32), (25,26), (25,33), (25,34), (26,32), (26,33), (27,32), (27,33), (27,34), (31,34), (32,33), (33,34)]),
        55 => (1024, 7, [0,0,0], &[(24,26), (24,41), (24,42), (25,26), (25,42), (25,43), (26,42), (30,41), (30,42), (39,42), (39,43), (41,42), (42,43)]),
        56 => (1024, 7, [0,0,0], &[(177,203), (194,196), (194,201), (195,196), (195,202), (195,203), (196,201), (196,202), (197,201), (197,202), (197,203), (201,202), (202,203)]),
        57 => (1024, 7, [0,0,0], &[(72,74), (72,80), (73,74), (73,81), (73,82), (74,80), (74,81), (75,80), (75,81), (75,82), (79,82), (80,81), (81,82)]),
        58 => (1024, 7, [0,0,0], &[(23,25), (23,34), (24,26), (24,32), (25,26), (25,33), (25,34), (26,32), (26,33), (27,32), (27,33), (27,34), (31,34), (32,33), (33,34)]),
        61 => (1024, 7, [0,0,0], &[(29,31), (29,40), (30,32), (30,38), (31,32), (31,39), (31,40), (32,38), (32,39), (33,38), (33,39), (33,40), (37,40), (38,39), (39,40)]),
        62 => (1024, 7, [0,0,0], &[(157,159), (157,163), (158,159), (158,164), (158,165), (159,163), (159,164), (163,164), (164,165)]),
        63 => (1024, 7, [0,0,0], &[(40,42), (40,51), (41,43), (41,49), (42,43), (42,50), (42,51), (43,49), (43,50), (44,49), (44,50), (44,51), (48,51), (49,50), (50,51)]),
        64 => (1024, 7, [0,0,0], &[(35,37), (35,48), (36,37), (36,49), (36,50), (37,48), (37,49), (47,50), (48,49), (49,50)]),
        65 => (1024, 7, [0,0,0], &[(29,31), (29,40), (30,32), (30,38), (31,32), (31,39), (31,40), (32,38), (32,39), (33,38), (33,39), (33,40), (37,40), (38,39), (39,40)]),
        66 => (1024, 7, [0,0,0], &[(157,159), (157,163), (158,159), (158,164), (158,165), (159,163), (159,164), (163,164), (164,165)]),
        67 => (1024, 7, [0,0,0], &[(40,42), (40,51), (41,43), (41,49), (42,43), (42,50), (42,51), (43,49), (43,50), (44,49), (44,50), (44,51), (48,51), (49,50), (50,51)]),
        68 => (1024, 7, [0,0,0], &[(35,37), (35,48), (36,37), (36,49), (36,50), (37,48), (37,49), (47,50), (48,49), (49,50)]),
        71 => (1024, 40, [21,17,18], &[(17,18), (17,21), (17,37), (18,37)]),
        72 => (1024, 40, [21,17,18], &[(17,18), (17,21), (17,48), (18,48)]),
        73 => (1024, 40, [43,39,40], &[(39,40), (39,43), (39,52), (40,52)]),
        74 => (1024, 40, [48,44,45], &[(44,45), (44,48), (44,54), (45,54)]),
        75 => (1024, 40, [36,32,33], &[(32,33), (32,36), (32,39), (33,39)]),
        76 => (1024, 40, [36,32,33], &[(32,33), (32,36), (32,39), (33,39)]),
        77 => (1024, 40, [19,15,16], &[(15,16), (15,19), (15,28), (16,28)]),
        78 => (1024, 40, [57,53,54], &[(53,54), (53,57), (53,60), (54,60)]),
        81 => (1024, 40, [73,64,65], &[(33,59), (33,64), (33,65), (59,65), (62,65), (64,65), (64,73)]),
        82 => (1024, 40, [6,7,8], &[(6,7), (7,8), (7,64), (8,13), (8,64), (8,65), (13,65), (64,65)]),
        83 => (1024, 40, [6,7,8], &[(6,7), (7,8), (7,59), (8,11), (8,59), (11,60), (59,60)]),
        84 => (1024, 40, [6,7,8], &[(6,7), (7,8), (7,38), (8,10), (8,38), (10,39), (38,39)]),
        85 => (1024, 40, [6,7,8], &[(6,7), (7,8), (7,34), (8,9), (8,34), (9,35), (34,35)]),
        86 => (1024, 40, [6,40,41], &[(6,40), (40,41), (40,51), (41,42), (41,51), (41,52), (51,52)]),
        87 => (1024, 40, [11,12,13], &[(6,13), (6,65), (11,12), (12,13), (12,70), (13,65), (13,70), (65,70)]),
        88 => (1024, 40, [26,27,28], &[(23,28), (26,27), (27,28), (27,48), (28,44), (28,48), (44,48)]),
        _ => return None,
    })
}

// Split an entire fan at once. A triangle with all three edges selected
// gets a central triangle instead of a thin zig-zag through the middle.
// Each side reuses the position but interpolates its own UV coordinates.
fn split_fan(group: &mut Vec<[Corner; 3]>, mids: &std::collections::BTreeMap<(u16, u16), u16>) {
    let n = group.len();
    for idx in 0..n {
        let t = group[idx];
        let m: [Option<Corner>; 3] = std::array::from_fn(|j| {
            let a = t[j];
            let b = t[(j + 1) % 3];
            let key = (a.vertex.min(b.vertex), a.vertex.max(b.vertex));
            mids.get(&key).map(|&vertex| Corner {
                vertex,
                uv: std::array::from_fn(|k| (a.uv[k] + b.uv[k]) * 0.5),
            })
        });
        match m.iter().filter(|x| x.is_some()).count() {
            0 => {}
            1 => {
                let i = m.iter().position(Option::is_some).unwrap();
                let a = m[i].unwrap();
                let k = t[(i + 2) % 3];
                group[idx] = [t[i], a, k];
                group.push([a, t[(i + 1) % 3], k]);
            }
            2 => {
                let i = m.iter().position(Option::is_none).unwrap();
                let a = t[i];
                let b = t[(i + 1) % 3];
                let c = t[(i + 2) % 3];
                let d = m[(i + 1) % 3].unwrap();
                let e = m[(i + 2) % 3].unwrap();
                group[idx] = [e, d, c];
                group.extend([[a, b, d], [a, d, e]]);
            }
            _ => {
                let [a, b, c] = m.map(Option::unwrap);
                group[idx] = [a, b, c];
                group.extend([[t[0], a, c], [t[1], b, a], [t[2], c, b]]);
            }
        }
    }
}

// Extra hair and brow panels may have already been attached. Verify
// the fixed lower-rim vertices directly, independent of the total count.
fn blend_lower_rim(part: &mut MeshPart, code: u8) {
    if part.cloth { return; }
    let (joint, lid, other, anchor, expected) = match code {
        13 => (52, 58, 59, 82, [34.91, -92.65, 33.89]),
        18 => (52, 58, 59, 81, [35.40, -92.57, 33.22]),
        27 => (30, 33, 34, 27, [38.19, -86.04, 31.10]),
        _ => return,
    };
    let Some([p]) = part.vertices.get(anchor).map(Vec::as_slice) else { return };
    let mut pos = p.pos * 1000.;
    pos.z = pos.z.abs();
    if p.bone != joint || pos.distance(Vec3::from_array(expected)) > 0.06 { return; }
    // The underside of this rim has two sets of texture coordinates
    // and two very different normals at each seam. Keep the split UVs
    // and share the reflected direction before interpolating midpoints.
    // Constrain this to the three validated HD heads.
    let lower: &[(&[usize], [f32; 3])] = match code {
        13 => &[
            (&[141, 142], [0.015, -0.926, 0.374]),
            (&[82, 83], [0.01, -0.902, 0.43]),
            (&[143, 144], [-0.071, -0.748, 0.66]),
            (&[80], [-0.115, -0.702, 0.704]),
            (&[84], [0.07, -0.892, 0.445]),
        ],
        18 => &[
            (&[140, 141], [0.008, -0.937, 0.35]),
            (&[81, 82], [0.005, -0.912, 0.41]),
            (&[142, 143], [-0.066, -0.749, 0.66]),
            (&[78], [-0.111, -0.698, 0.708]),
            (&[83], [0.069, -0.90, 0.43]),
        ],
        27 => &[
            (&[74, 78], [-0.03, -0.94, 0.32]),
            (&[27, 73], [-0.018, -0.925, 0.382]),
            (&[28, 77], [-0.07, -0.78, 0.615]),
            (&[68], [-0.087, -0.874, 0.498]),
            (&[72], [0.02, -0.93, 0.355]),
            (&[48], [-0.178, -0.492, 0.849]),
        ],
        _ => &[],
    };
    for &(ids, _) in lower {
        for &i in ids {
            let Some(v) = part.vertices.get(i) else { return };
            if v.is_empty() || v.iter().any(|p| ![joint, lid, other].contains(&p.bone)) {
                return;
            }
            if ids.len() > 1 && v.iter().any(|p| {
                !part.vertices[ids[0]].iter().any(|q| {
                    q.bone == p.bone && (p.weight - q.weight).abs() < 0.0001
                        && p.pos.distance(q.pos) < 0.00002
                })
            }) { return; }
        }
    }
    for &(ids, [x, y, z]) in lower {
        // Bone-space vectors are preweighted. Keep the smaller rotating
        // lid influence in its own rest frame during blinks.
        let mut side = 0.0_f32;
        let mut eyelid = Vec3::ZERO;
        for &id in ids {
            for v in &part.vertices[id] {
                if v.bone == joint { side += v.normal.z; }
                else { eyelid += v.normal; }
            }
        }
        let direction = Vec3::new(x, y, z.copysign(side)).normalize();
        for &id in ids {
            for v in &mut part.vertices[id] {
                if v.bone == joint {
                    v.normal = direction * v.weight;
                } else if (v.bone == lid || v.bone == other) && eyelid.length_squared() > 1e-9 {
                    v.normal = eyelid.normalize() * v.weight;
                }
            }
        }
    }
}

// Each row runs from the tear duct to the temple, first upper then
// lower. Lash cards, skin and cornea occupy different atlas islands.
// The two sides of full heads and both parts of split heads are mapped.
fn ease_rims(part: &mut MeshPart, code: u8, variant: u8, w: usize) {
    use std::collections::BTreeMap;
    if part.cloth {
        return;
    }
    #[rustfmt::skip]
    let points:[&[u16];6]=match (code,variant,part.vertices.len(),w){
        (12,0,243,1024) => [&[160,161,162,166,167,168],&[157,158,159,169,170,171],&[187,188,189,232,233,234],&[197,198,230,231],&[40,41,128,129],&[199,200,235,236]],
        (12,1,243,1024) => [&[160,161,162,172,173,174],&[157,158,159,175,176,177],&[165,166,167,168,169,170],&[200,201,233,234],&[40,41,128,129],&[202,203,235,236]],
        (13,_,148,1024) => [&[109,110,111],&[106,107,108],&[123,124,125],&[141,142],&[82,83],&[143,144]],
        (14,_,103,1024) => [&[51,52,53],&[48,49,50],&[68,69,70],&[18,19],&[16,17],&[66,67]],
        (15,_,111,1024) => [&[75,76,77],&[64,65,66],&[87,88,89],&[98,99],&[100,101],&[102,103]],
        (16,_,141,1024) => [&[100,101,102],&[94,95,96],&[108,109,110],&[98,99],&[17,18],&[106,107]],
        (17,_,116,1024) => [&[64,65,66],&[67,68,69],&[89,90,91],&[80,81],&[85,86],&[87,88]],
        (18,_,147,1024) => [&[111,112,113],&[93,94,95],&[96,97,98],&[140,141],&[81,82],&[142,143]],
        (21,_,157,2048) => [&[147,154,156],&[107,116,149],&[106,117,148],&[71,76],&[8,70],&[9,64]],
        (22,_,259,2048) => [&[216,241,253,212,237,250],&[213,238,251,209,234,248],&[215,240,252,211,236,249],&[78,108,73,106],&[74,107,69,105],&[214,239,210,235]],
        (23,_,241,1024) => [&[184,200,240,181,197,238],&[116,117,119,120,121,123],&[183,199,239,180,196,237],&[48,65,46,63],&[47,64,45,62],&[182,198,179,195]],
        (24,_,234,1024) => [&[154,155,156,197,214,215],&[148,149,150,193,210,211],&[151,152,153,194,212,213],&[56,57,92,93],&[54,55,90,91],&[146,147,208,209]],
        (25,_,228,1024) => [&[173,213,224,172,212,219],&[161,207,223,159,194,215],&[162,206,222,160,193,216],&[30,133,28,132],&[25,130,23,123],&[26,112,24,111]],
        (26,_,199,2048) => [&[175,186,198,172,183,195],&[173,184,196,170,181,193],&[174,185,197,171,182,194],&[90,99,87,96],&[88,97,85,94],&[89,98,86,95]],
        (27,_,123,1024) => [&[112,120,122],&[101,114,119],&[102,113,118],&[74,78],&[27,73],&[28,77]],
        (28,_,123,1024) => [&[108,115],&[76,87],&[77,86],&[53,58],&[24,52],&[25,47]],
        (32,_,145,1024) => [&[98,101,128],&[97,100,130],&[96,102,129],&[28,32],&[27,31],&[33,74]],
        (33,_,139,1024) => [&[107,108,109],&[103,104,105],&[100,101,102],&[9,10],&[7,8],&[11,12]],
        (34,_,133,2048) => [&[81,82,83],&[77,78,79],&[74,75,76],&[4,5],&[2,3],&[6,7]],
        (35,_,145,1024) => [&[119,120,121],&[115,116,117],&[112,113,114],&[42,43],&[40,41],&[44,45]],
        (36,_,141,1024) => [&[101,102,103],&[98,99,100],&[104,105,106],&[13,14],&[11,12],&[15,16]],
        (37,_,115,1024) => [&[96,97,98],&[90,91,92],&[93,94,95],&[52,53],&[50,51],&[54,55]],
        (38,_,153..=65000,1024) => [&[93,119],&[94,120],&[92,115],&[11,27],&[12,38],&[10,21]],
        (41,_,269,1024) => [&[258,259,260,236,237,238],&[122,123,124,127,128,129],&[255,256,257,233,234,235],&[110,111,95,96],&[108,109,93,94],&[253,254,231,232]],
        (42,_,153,1024) => [&[136,137,138],&[130,131,132],&[133,134,135],&[34,35],&[32,33],&[128,129]],
        (43,_,274,1024) => [&[159,160,161,191,192,193],&[127,128,129,132,133,134],&[156,157,158,186,187,188],&[11,12,53,54],&[9,10,51,52],&[13,14,49,50]],
        (44,_,149,1024) => [&[136,137,138],&[91,92,93],&[133,134,135],&[62,63],&[60,61],&[131,132]],
        (45,_,145,1024) => [&[135,136,143],&[89,90,92],&[133,134,142],&[74,75],&[72,73],&[131,132]],
        (46,_,145,1024) => [&[113,124,126],&[67,69,70],&[112,123,125],&[23,33],&[22,32],&[24,34]],
        (47,_,127,1024) => [&[81,82,83],&[77,78,79],&[74,75,76],&[10,11],&[8,9],&[12,13]],
        (48,_,246,1024) => [&[165,166,167,198,199,223],&[145,146,147,149,150,152],&[162,163,164,196,197,225],&[12,13,61,129],&[10,11,60,128],&[170,171,202,226]],
        (71,_,135,1024) => [&[117,127,134],&[115,125,133],&[114,124,132],&[118,128],&[116,126],&[119,129]],
        (72,_,134..=65000,1024) => [&[110,111,112],&[107,108,109],&[104,105,106],&[124,125],&[61,123],&[121,122]],
        (73,_,143,1024) => [&[121,122,123],&[118,119,120],&[115,116,117],&[134,135],&[96,97],&[132,133]],
        (74,_,145,1024) => [&[122,123,124],&[119,120,121],&[116,117,118],&[135,136],&[98,99],&[133,134]],
        (76,_,154,1024) => [&[113,114,115],&[110,111,112],&[107,108,109],&[126,127],&[94,95],&[124,125]],
        (77,_,159,1024) => [&[116,117,118],&[113,114,115],&[110,111,112],&[129,130],&[91,92],&[127,128]],
        (78,_,150,1024) => [&[128,129,130],&[125,126,127],&[122,123,124],&[141,142],&[109,110],&[139,140]],
        (82,_,111,1024) => [&[96,97],&[74,75],&[98,99],&[37,38],&[35,36],&[39,40]],
        (83,_,110,1024) => [&[93,94],&[70,71],&[95,96],&[35,36],&[33,34],&[37,38]],
        (84,_,107,1024) => [&[91,92],&[73,74],&[93,94],&[25,26],&[23,24],&[27,28]],
        (85,_,128..=65000,1024) => [&[107,108],&[89,90],&[109,110],&[21,22],&[19,20],&[23,24]],
        (86,_,132,1024) => [&[99,100],&[86,87],&[101,102],&[23,24],&[21,22],&[25,26]],
        (87,_,109,1024) => [&[94,95],&[75,76],&[96,97],&[46,47],&[44,45],&[48,49]],
        (88,_,109,1024) => [&[83,84],&[71,72],&[85,86],&[9,10],&[7,8],&[11,12]],
        _=>return,
    };
    let (joint, lid, other) = match code / 10 {
        1 => (52, 58, 59),
        2 => (30, 33, 34),
        3 => (30, 33, 42),
        4 => (57, 59, 60),
        7 => (40, 42, 43),
        _ => (40, 43, 42),
    };
    // Resolve a displacement in the head frame into each eyelid's
    // rotated rest axes. Keep skinning weights and normals per bone.
    let move_point = |v: &mut Influence, x: f32, y: f32| {
        let side = if v.bone == lid { 1. } else { -1. };
        let delta = if v.bone == joint {
            Vec3::new(x, y, 0.)
        } else {
            match code / 10 {
                1 => Vec3::new(
                    0.96227 * x + 0.27104 * y,
                    -0.27088 * x + 0.94608 * y,
                    (0.02558 * x - 0.17742 * y) * side,
                ),
                2 | 7 => Vec3::new(x, 0.98007 * y, -0.19867 * y * side),
                3 => Vec3::new(
                    0.98481 * x + 0.17365 * y,
                    -0.16521 * x + 0.93694 * y,
                    (0.05348 * x - 0.30330 * y) * side,
                ),
                8 => Vec3::new(
                    x - 0.00225 * y,
                    0.00221 * x + 0.98481 * y,
                    (-0.00039 * x - 0.17365 * y) * side,
                ),
                _ => Vec3::new(
                    0.88066 * x + 0.47374 * y,
                    -0.4576 * x + 0.85065 * y,
                    (0.12261 * x - 0.22793 * y) * side,
                ),
            }
        };
        v.pos += delta * (v.weight * 0.001);
    };
    // The outer row of a lash has its own free edge. Curve that
    // edge too, otherwise its straight chord covers the lifted lid.
    #[rustfmt::skip]
    let fringe:[&[u16];3]=match (code,variant){
        (12,0) => [&[163,172],&[156,165],&[164,173]],
        (12,1) => [&[163,178],&[156,171],&[164,179]],
        (13,_) => [&[112],&[105],&[122]],
        (14,_) => [&[54],&[101],&[102]],
        (15,_) => [&[78],&[63],&[86]],
        (16,_) => [&[111],&[97],&[112]],
        (17,_) => [&[71],&[70],&[92]],
        (18,_) => [&[114],&[110],&[124]],
        (21,_) => [&[155],&[108],&[109]],
        (22,_) => [&[247,244],&[245,242],&[246,243]],
        (23,_) => [&[236,234],&[118,122],&[235,233]],
        (24,_) => [&[186,196],&[184,192],&[185,195]],
        (25,_) => [&[225,218],&[220,214],&[221,217]],
        (26,_) => [&[189,192],&[187,190],&[188,191]],
        (27,_) => [&[121],&[116],&[117]],
        (28,_) => [&[116],&[88],&[89]],
        (32,_) => [&[99],&[94],&[95]],
        (33,_) => [&[110],&[106],&[111]],
        (34,_) => [&[84],&[80],&[85]],
        (35,_) => [&[122],&[118],&[123]],
        (36,_) => [&[109],&[107],&[108]],
        (37,_) => [&[100],&[99],&[56]],
        (41,_) => [&[262,216],&[125,126],&[261,215]],
        (42,_) => [&[141],&[139],&[140]],
        (43,_) => [&[162,190],&[130,131],&[163,189]],
        (44,_) => [&[148],&[94],&[147]],
        (45,_) => [&[144],&[91],&[141]],
        (46,_) => [&[117],&[68],&[118]],
        (47,_) => [&[84],&[80],&[85]],
        (48,_) => [&[168,200],&[148,151],&[169,201]],
        (71,_) => [&[131],&[130],&[61]],
        (72,_) => [&[114],&[113],&[49]],
        (73,_) => [&[125],&[124],&[54]],
        (74,_) => [&[126],&[125],&[59]],
        (76,_) => [&[117],&[116],&[47]],
        (77,_) => [&[120],&[119],&[88]],
        (78,_) => [&[132],&[131],&[71]],
        _=>[&[],&[],&[]],
    };
    let mut tags = vec![9usize; part.vertices.len()];
    for (j, row) in points.iter().chain(fringe.iter()).enumerate() {
        for &id in *row {
            let v = &part.vertices[id as usize];
            if v.is_empty()
                || v.len() > 2
                || v.iter()
                    .any(|p| p.bone != joint && p.bone != lid && p.bone != other)
            {
                return;
            }
            tags[id as usize] = j;
        }
    }
    let mut arcs = BTreeMap::new();
    let mut edges = [0usize; 6];
    for t in part.groups.iter().flat_map(|g| &g.triangles) {
        for k in 0..3 {
            let i = t[k].vertex;
            let j = t[(k + 1) % 3].vertex;
            let a = tags[i as usize];
            let b = tags[j as usize];
            let n = match (a.min(b), a.max(b)) {
                (0, 1) => 0,
                (1, 2) => 1,
                (3, 4) => 2,
                (4, 5) => 3,
                (6, 7) => 4,
                (7, 8) => 5,
                (0, 7) => 6,
                (2, 7) => 7,
                _ => continue,
            };
            let mut bone = None;
            for v in part.vertices[i as usize]
                .iter()
                .chain(part.vertices[j as usize].iter())
            {
                if v.bone == joint {
                    continue;
                }
                if bone.replace(v.bone).is_some_and(|b| b != v.bone) {
                    return;
                }
            }
            if arcs.insert((i.min(j), i.max(j)), n).is_none() && n < 6 {
                edges[n] += 1;
            }
        }
    }
    if edges
        != [
            points[0].len(),
            points[2].len(),
            points[3].len(),
            points[5].len(),
            fringe[0].len(),
            fringe[2].len(),
        ]
    {
        return;
    }
    // Shape the inner arch, round the high point and leave the outer
    // corner open. Wide eyes need slightly more lower-lid contact.
    let (curve, contact, tilt) = match code {
        14 => (1.18, 1.05, 0.56),
        15..=17 => (0.69, 0.24, 0.32),
        21 | 24 | 28 => (1.26, 0.98, 0.42),
        22 | 25 | 26 | 27 => (0.87, 0.30, 0.25),
        23 => (1.0, 0.67, 0.46),
        32 | 33 | 34 => (0.57, 0.05, 0.22),
        35 | 38 => (0.49, -0.38, 0.11),
        36 | 37 => (0.75, 0.11, 0.42),
        71..=74 | 76..=78 => (1.08, 0.61, 0.54),
        82 | 86 | 88 => (0.89, 0.38, 0.28),
        83 | 84 | 85 | 87 => (0.66, 0.12, 0.21),
        45 => (1.0, 1.10, 0.50),
        41..=48 => (0.95, 0.68, 0.34),
        _ => (0.83, 0.41, 0.20),
    };
    let shifts = [
        (-0.81 * curve, -0.28),
        (-0.19 * contact, -0.63),
        (tilt, -0.14),
        (0.15 * contact, -0.14),
        (contact, -0.35),
        (0.38 * contact, -0.11),
    ];
    for (&(x, y), row) in shifts.iter().zip(points) {
        for &id in row {
            for v in &mut part.vertices[id as usize] {
                move_point(v, x, y);
            }
        }
    }
    let lash = match code {
        12 | 13 | 14 | 21 | 24 | 28 => 1.0,
        15..=17 => 0.35,
        32..=37 => 0.38,
        71..=78 => 0.49,
        _ => 0.68,
    };
    for ((x, y), row) in [
        (-0.55 * curve, -0.20),
        (0.60 * lash, -0.22),
        (0.42 * lash, -0.14),
    ]
    .into_iter()
    .zip(fringe)
    {
        for &id in row {
            for v in &mut part.vertices[id as usize] {
                move_point(v, x, y);
            }
        }
    }
    let bows = [
        (0.84 * curve, -0.49),
        (0.70 * curve, -0.42),
        (-0.43 * curve, -0.37),
        (-0.46 * curve, -0.31),
        (0.71 * curve, -0.43),
        (0.62 * curve, -0.36),
        (0.76 * curve, -0.46),
        (0.65 * curve, -0.39),
    ];
    let mut mids = BTreeMap::new();
    for ((i, j), n) in arcs {
        let mut v = Vec::<Influence>::new();
        for k in [i, j] {
            for src in &part.vertices[k as usize] {
                if let Some(p) = v.iter_mut().find(|p| p.bone == src.bone) {
                    p.pos += src.pos * 0.5;
                    p.weight += src.weight * 0.5;
                    p.normal += src.normal * 0.5;
                } else {
                    v.push(Influence {
                        bone: src.bone,
                        pos: src.pos * 0.5,
                        weight: src.weight * 0.5,
                        normal: src.normal * 0.5,
                    });
                }
            }
        }
        for p in &mut v {
            move_point(p, bows[n].0, bows[n].1);
        }
        mids.insert((i, j), part.vertices.len() as u16);
        part.vertices.push(v);
    }
    for g in &mut part.groups {
        split_fan(&mut g.triangles, &mids);
    }
}

// The eye disc has two eight-sided rims outside a nine-point core.
// Follow their connectivity so both palettes use the same arc regardless
// of vertex order. Keep the open rim in its socket and the iris stationary.
fn soften_globe(part: &mut MeshPart, code: u8) {
    use std::collections::{BTreeMap, BTreeSet};
    if part.cloth || !matches!(code,51..=58|61..=68) || part.vertices.len() > 65500 {
        return;
    }
    for (idx, g) in part.groups.iter().enumerate() {
        if g.triangles.len() != 40 {
            continue;
        }
        let mut uses = BTreeMap::<(u16, u16), usize>::new();
        let mut ids = BTreeSet::new();
        for t in &g.triangles {
            for i in 0..3 {
                let a = t[i].vertex;
                let b = t[(i + 1) % 3].vertex;
                ids.insert(a);
                *uses.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        if ids.len() != 25
            || uses.len() != 64
            || !ids.iter().all(|&id| {
                matches!(part.vertices.get(id as usize).map(Vec::as_slice),
                Some([v]) if v.bone==7&&v.weight==1.&&(0.074..0.124).contains(&v.pos.x)&&
                (-0.146..-0.115).contains(&v.pos.y)&&(0.034..0.088).contains(&v.pos.z.abs()))
            })
        {
            continue;
        }
        if part.groups.iter().enumerate().any(|(j, h)| {
            j != idx
                && h.triangles
                    .iter()
                    .flatten()
                    .any(|v| ids.contains(&v.vertex))
        }) {
            continue;
        }
        let mut seat = BTreeSet::new();
        for (&(a, b), &n) in &uses {
            if n == 1 {
                seat.extend([a, b]);
            }
        }
        let mut front = BTreeSet::new();
        for &(a, b) in uses.keys() {
            if seat.contains(&a) && !seat.contains(&b) {
                front.insert(b);
            }
            if seat.contains(&b) && !seat.contains(&a) {
                front.insert(a);
            }
        }
        if front.len() != 8 || seat.len() != 8 {
            continue;
        }
        let mut mids = BTreeMap::new();
        let mut added = vec![];
        let center = match code {
            62 | 66 => 0.0605,
            63 | 64 | 67 | 68 => 0.0595,
            _ => 0.0615,
        };
        for (&(a, b), &n) in &uses {
            let rim = front.contains(&a) && front.contains(&b);
            if n != 1 && !rim {
                continue;
            }
            let v = part.vertices[a as usize][0];
            let w = part.vertices[b as usize][0];
            let mut pos = (v.pos + w.pos) * 0.5;
            let axis = Vec3::new(pos.x - 0.099, 0., pos.z - center * pos.z.signum());
            let delta = w.pos - v.pos;
            let radial = axis.normalize_or_zero();
            let chord2 = delta.x * delta.x + delta.z * delta.z;
            let depth = (chord2 / (8. * axis.length().max(0.01))).min(0.0019);
            let f = if rim { 0.90 } else { 0.53 };
            pos += radial * (f * depth);
            if rim {
                pos.y -= depth * 0.18;
            }
            let normal = (v.normal + w.normal).normalize_or_zero();
            mids.insert((a, b), (part.vertices.len() + added.len()) as u16);
            added.push(Influence { pos, normal, ..v });
        }
        if added.len() != 16 {
            continue;
        }
        for v in added {
            part.vertices.push(vec![v]);
        }
        split_fan(&mut part.groups[idx].triangles, &mids);
        break;
    }
}


fn round_nose(part: &mut MeshPart, code: u8, width: usize) {
    use std::collections::{BTreeMap, BTreeSet};
    let Some((atlas, joint, [bridge, tip, base], arcs)) = nasal_edges(code) else {
        return;
    };
    if part.cloth || atlas != width || part.vertices.len() + arcs.len() * 7 >= 65535 {
        return;
    }
    // On these seven heads the upper cheek and nostril use duplicate
    // points at the same place with conflicting normals. Their shared
    // boundary must be tessellated identically on the two islands.
    let split: Option<(u16, u16, u16)> = match code {
        31 => Some((47, 48, 74)),
        32 => Some((20, 21, 19)),
        33 => Some((61, 60, 71)),
        34 => Some((65, 64, 66)),
        35 => Some((68, 69, 70)),
        36 => Some((58, 57, 56)),
        38 => Some((15, 32, 73)),
        _ => None,
    };
    let mut edges: BTreeSet<_> = arcs.iter().copied().collect();
    let at = |i: u16| {
        part.vertices
            .get(i as usize)
            .and_then(|w| match w.as_slice() {
                [v] if v.bone == joint && (v.weight - 1.).abs() < 0.0001 => Some(*v),
                _ => None,
            })
    };
    // A mismatched head or an aliased island must never receive part of
    // the patch. This guard also makes a second application a no-op.
    for &(a, b) in arcs {
        let (Some(x), Some(y)) = (at(a), at(b)) else {
            return;
        };
        if !(0.0022..0.046).contains(&(x.pos - y.pos).length()) {
            return;
        }
        let mut hits = 0;
        for t in part.groups.iter().flat_map(|g| &g.triangles) {
            let get = |idx| t.iter().find(|v| v.vertex == idx);
            if let (Some(i), Some(j)) = (get(a), get(b)) {
                for k in [i, j] {
                    let [u, v] = k.uv.map(|z| z * atlas as f32 * 0.5);
                    if !(0.0..=64.1).contains(&(u % 512.)) || !(204.9..=425.1).contains(&v) {
                        return;
                    }
                }
                hits += 1;
            }
        }
        let paired = split.is_some_and(|(i, j, k)| {
            ((a == i || a == j) && b == k) || ((b == i || b == j) && a == k)
        });
        if hits != 2 && !(hits == 1 && (paired || x.pos.z.abs() + y.pos.z.abs() < 0.00001)) {
            return;
        }
    }
    let family = code / 10;
    let btn = matches!(family, 5 | 6);
    let scale = match family {
        1 => 0.93,
        2 => 1.,
        3 => 1.12,
        4 => 1.07,
        7 => 0.62,
        8 => 0.83,
        _ => 1.,
    };
    let pair = if let Some((u, v, _)) = split {
        let (Some(a), Some(b)) = (at(u), at(v)) else {
            return;
        };
        if (a.pos - b.pos).length() > 0.000001 {
            return;
        }
        Some((u as usize, v as usize, a, b))
    } else {
        None
    };
    if !btn {
        let (Some(a), Some(b), Some(c)) = (at(bridge), at(tip), at(base)) else {
            return;
        };
        let tolerance = if code == 25 { 0.000021 } else { 0.00001 };
        if [a, b, c].iter().any(|v| v.pos.z.abs() > tolerance)
            || a.pos.x <= b.pos.x
            || c.pos.x >= b.pos.x
        {
            return;
        }
        let slope = (a.pos.y - b.pos.y) / (a.pos.x - b.pos.x);
        let t = match family {
            7 => -0.06,
            8 => 0.075,
            _ => (0.17 * slope - 0.058).clamp(-0.11, 0.19),
        };
        let peak = &mut part.vertices[tip as usize][0];
        peak.pos.y += 0.00052 * scale;
        peak.pos.x -= 0.00021 * scale;
        peak.normal = Vec3::new(t, -1., 0.).normalize_or_zero();
        let lower = &mut part.vertices[base as usize][0];
        lower.pos.y -= 0.00036 * scale;
        lower.pos.x -= 0.00031 * scale;
        let tilted = Vec3::new(-0.815, -0.58, 0.);
        lower.normal = (lower.normal * 0.38 + tilted * 0.62).normalize_or_zero();
    }
    if let Some((i, j, a, b)) = pair {
        let normal = (a.normal * 0.26 + b.normal * 0.74).normalize_or_zero();
        let pos = (a.pos + b.pos) * 0.5;
        for id in [i, j] {
            part.vertices[id][0].normal = normal;
            part.vertices[id][0].pos = pos;
        }
    }
    // Four atlas rows separate the cheek and the underside of these
    // meshes. Share the coordinates across only that narrow skin join.
    if matches!(code, 12 | 24 | 27 | 33 | 43 | 44) {
        let mut uv_by_id = BTreeMap::<u16, Vec<[f32; 2]>>::new();
        let origin = part.vertices[tip as usize][0].pos;
        for t in part.groups.iter().flat_map(|g| &g.triangles) {
            for k in t {
                let v = &part.vertices[k.vertex as usize];
                if let [p] = v.as_slice() {
                    let d = p.pos - origin;
                    let x = k.uv[0] * atlas as f32 * 0.5;
                    if p.bone == joint
                        && d.x < 0.
                        && d.x >= -0.024
                        && d.z.abs() <= 0.021
                        && d.y.abs() < 0.030
                        && x % 512. < 64.
                    {
                        let arr = uv_by_id.entry(k.vertex).or_default();
                        if !arr.contains(&k.uv) {
                            arr.push(k.uv);
                        }
                    }
                }
            }
        }
        for t in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
            for k in t {
                if let Some(v) = uv_by_id.get(&k.vertex) {
                    if v.len() > 1
                        && v.contains(&k.uv)
                        && v.iter().all(|a| {
                            (a[1] - k.uv[1]).abs() * (atlas as f32) < 16.1
                                && (a[0] - k.uv[0]).abs() * (atlas as f32) < 8.1
                        })
                    {
                        k.uv = std::array::from_fn(|i| {
                            v.iter().map(|a| a[i]).sum::<f32>() / v.len() as f32
                        });
                    }
                }
            }
        }
    }
    let first = part.vertices.len();
    for &(a, b) in arcs {
        for i in [a, b] {
            let v = &mut part.vertices[i as usize][0];
            if v.pos.z.abs() < 0.000001 || (code == 25 && v.pos.z.abs() < 0.000021) {
                v.pos.z = 0.;
                v.normal.z = 0.;
                v.normal = v.normal.normalize_or_zero();
            }
        }
    }
    for level in 0..2 {
        let mut mids = BTreeMap::new();
        let start = part.vertices.len() as u16;
        for &(a, b) in &edges {
            let x = part.vertices[a as usize][0];
            let y = part.vertices[b as usize][0];
            let side = y.pos - x.pos;
            let length = side.length();
            let center = x.pos.z.abs() + y.pos.z.abs() < 0.00001;
            let n0 = x.normal.normalize_or_zero();
            let n1 = y.normal.normalize_or_zero();
            let mut normal = (n0 + n1).normalize_or_zero();
            if normal.length_squared() < 0.99 {
                normal = n0;
            }
            // Cubic edge midpoint with tangent planes at each end. The
            // bridge stays straight until the last short segment at the tip.
            let mut bend = (n1 * n1.dot(side) - n0 * n0.dot(side)) * 0.125;
            let primary = center && !btn && (a == tip || b == tip);
            let upper = primary
                && (a == bridge
                    || b == bridge
                    || x.pos.x.max(y.pos.x) > part.vertices[tip as usize][0].pos.x);
            let mut limit = if level == 0 { 0.00134 } else { 0.00047 };
            if upper {
                let slope = (side.y / side.x).clamp(-0.4, 2.0);
                normal = Vec3::new(slope, -1., 0.).normalize_or_zero();
                limit = if level == 0 { 0.00032 } else { 0.00043 };
            } else if primary {
                limit = if level == 0 { 0.00151 } else { 0.00040 };
                bend = bend * 1.13;
            } else if !btn {
                // Shape each wing in the lateral direction without
                // extending either side across the philtrum.
                let slope = side.normalize_or_zero();
                let lateral = slope.z.abs();
                let roll = if family == 7 { 0.82 } else { 1. };
                bend = bend * ((0.80 + 0.27 * lateral) * roll);
            }
            if center {
                bend.z = 0.;
                normal.z = 0.;
                normal = normal.normalize_or_zero();
            }
            let limit = (length * 0.122).min(limit * scale);
            let pos = (x.pos + y.pos) * 0.5 + bend * (limit / bend.length().max(limit).max(1e-12));
            mids.insert((a, b), part.vertices.len() as u16);
            part.vertices.push(vec![Influence {
                bone: joint,
                weight: 1.,
                pos,
                normal,
            }]);
        }
        for g in &mut part.groups {
            split_fan(&mut g.triangles, &mids);
        }
        if level == 0 {
            edges.clear();
            for (&(a, b), &c) in &mids {
                edges.insert((a, c));
                edges.insert((b, c));
            }
            for t in part.groups.iter().flat_map(|g| &g.triangles) {
                for j in 0..3 {
                    let a = t[j].vertex;
                    let b = t[(j + 1) % 3].vertex;
                    if a >= start && b >= start {
                        edges.insert((a.min(b), a.max(b)));
                    }
                }
            }
        }
    }

    if family <= 4 && code != 17 {
        // Give the underside a recessed inner margin and a soft return
        // toward the cheek. Keep the nose bridge and the lip fixed.
        let origin = part.vertices[tip as usize][0].pos;
        let bottom = part.vertices[base as usize][0].pos;
        let reach = (bottom.x - origin.x).abs().max(0.005);
        let depth = match family {
            2 => 15.,
            3 => 19.,
            4 => 14.,
            _ => 17.,
        };
        let radius = match family {
            1 => 15.0,
            2 => 14.8,
            3 => 16.2,
            _ => 15.0,
        };
        let power = match code {
            35 | 38 => 1.24,
            31..=36 => 1.1,
            24 | 21 | 27 => 0.93,
            41..=48 => 0.8,
            _ => 0.87,
        };
        for v in part.vertices[first..].iter_mut() {
            let v = &mut v[0];
            let p = (v.pos - origin) * 1000.;
            let z = p.z.abs() / radius;
            let down = (origin.x - v.pos.x) / reach;
            let y = p.y / depth;
            let gaussian = |x: f32| (-x * x).exp();
            let wing = gaussian((z - 0.77) / 0.30)
                * gaussian((y - 0.66) / 0.40)
                * gaussian((down - 0.67) / 0.55);
            let turn = gaussian((z - 0.54) / 0.34)
                * gaussian((down - 0.97) / 0.30)
                * gaussian((y - 0.63) / 0.38);
            let roll = gaussian((z - 0.78) / 0.30)
                * gaussian((down - 0.42) / 0.32)
                * gaussian((y - 0.58) / 0.43);
            let push = power * (1.92 * wing - 0.65 * turn);
            v.pos.y -= 0.001 * push;
            v.pos.x += 0.001 * power * (1.04 * roll - 0.67 * wing - 1.25 * turn);
            if z > 0.01 {
                v.pos.z += 0.001 * power * 0.77 * wing * p.z.signum();
                let aim = Vec3::new(
                    0.15 * roll - 0.42 * turn,
                    -1.,
                    p.z.signum() * (0.29 + 0.26 * z),
                );
                let blend = (0.32 * wing + 0.18 * turn).min(0.48);
                v.normal = (v.normal * (1. - blend) + aim * blend).normalize_or_zero();
            }
        }
    }
}

// The Tarutaru cornea is a separate 25-point patch. Round just the
// four outside corners of its rim. The pupil and the top and bottom
// centres stay at their original heights, with no extra white exposed.
fn ease_globe(part: &mut MeshPart, code: u8) {
    if part.cloth || !(51..=68).contains(&code) {
        return;
    }
    for g in &part.groups {
        if g.triangles.len() != 40 {
            continue;
        }
        let mut ids: Vec<usize> = g
            .triangles
            .iter()
            .flatten()
            .map(|k| k.vertex as usize)
            .collect();
        ids.sort_unstable();
        ids.dedup();
        if ids.len() != 25 || ids[24] != ids[0] + 24 {
            continue;
        }
        if !ids.iter().all(|&i| {
            matches!(part.vertices.get(i).map(Vec::as_slice),
           Some([v]) if v.bone==7 && v.weight==1. && (0.075..0.123).contains(&v.pos.x) &&
             (-0.145..-0.116).contains(&v.pos.y) && (0.036..0.086).contains(&v.pos.z.abs()))
        }) {
            continue;
        }
        if part
            .groups
            .iter()
            .filter(|o| !std::ptr::eq(*o, g))
            .flat_map(|o| &o.triangles)
            .flatten()
            .any(|k| ids.contains(&(k.vertex as usize)))
        {
            continue;
        }
        let mid = match code {
            62 | 66 => 0.0605,
            63 | 64 | 67 | 68 => 0.0595,
            _ => 0.0615,
        };
        for i in ids {
            let v = &mut part.vertices[i][0].pos;
            let x = v.x - 0.099;
            let z = v.z - v.z.signum() * mid;
            let radius = (x / 0.0205).hypot(z / 0.0185);
            let delta = ((radius - 0.984) * 0.67).clamp(0., 0.154);
            v.x -= delta * x;
            v.z -= delta * z;
        }
        break;
    }
}

// Beneath the open outer strip of Hume F 1. The inner fold shares the
// existing lower joint and both free corners, so it cannot lag in motion.
fn line_tie(part: &mut MeshPart) {
    if part.cloth || part.vertices.len() != 157 {
        return;
    }
    let Some(g) = part.groups.first_mut() else {
        return;
    };
    let has = |ids: [u16; 3]| {
        g.triangles
            .iter()
            .any(|t| t.iter().all(|v| ids.contains(&v.vertex)))
    };
    if has([93, 94, 103])
        || !has([93, 94, 101])
        || !has([103, 104, 105])
        || !has([98, 100, 103])
        || !has([100, 93, 101])
        || ![93, 94, 100, 101, 103, 105]
            .iter()
            .all(|&i| part.vertices[i].iter().all(|v| (37..=39).contains(&v.bone)))
    {
        return;
    }
    let corner = |vertex, x: f32, y: f32| Corner {
        vertex,
        uv: [4. + x / 512., 4. + y / 512.],
    };
    let a = corner(93, 278., 49.);
    let b = corner(94, 261., 50.);
    let c = corner(103, 279., 61.);
    let d = corner(105, 262., 64.);
    let e = corner(100, 313., 54.);
    let mut patch = [[a, b, c], [b, d, c], [a, c, e]];
    // Winding matches the adjacent panel. The outer hem remains open.
    if part.mirrored {
        for t in &mut patch {
            t.swap(1, 2);
        }
    }
    g.triangles.extend(patch);
}

// Bend only named hair edges. Require the exact joint list and patch
// before changing the surface. Split every adjacent triangle together.
fn roll_hair(part: &mut MeshPart, code: u8, anchor: bool) {
    if part.cloth {
        return;
    }
    type Offset = [f32; 3];
    let (bones, knots, bends): (&[usize], &[(usize, Offset)], &[(u16, u16, Offset)]) =
        match (code, part.vertices.len()) {
            (85, 128..=65500) => (
                &[40],
                &[
                    // Blend the central crest into the upper ruff. The pairs
                    // at split UV islands must receive the same displacement.
                    (49, [-4.,0.,0.]),
                    (50, [-4.,0.,0.]),
                    (65, [-1.,0.,0.]),
                    (66, [4.,0.,0.]), (67, [4.,0.,0.]),
                    (69, [-1.,1.,2.]),
                    (70, [-3.,0.,0.]),
                    (71, [0.,1.,1.]),
                    (72, [4.,1.,0.]), (73, [4.,1.,0.]),
                    (55, [-3., 4., 0.]),
                    (74, [5., -11., 0.]),
                    (80, [-3., 4., 2.]),
                    (48, [-1., 6., 0.]),
                ],
                &[
                    (49,65,[3.,0.,0.]),
                    (49,70,[4.,0.,0.]),
                    (65,70,[4.,0.,0.]),
                    (65,69,[3.,0.,1.]),
                    (69,70,[4.,1.,0.]),
                    (65,67,[1.,0.,0.]),
                    (67,69,[2.,0.,2.]),
                    (69,72,[2.,1.,2.]),
                    (50,66,[2.,0.,2.]),
                    (50,64,[7.,0.,5.]),
                    (50,71,[4.,0.,3.]),
                    (50,73,[4.,0.,1.]),
                    (64,71,[4.,1.,3.]),
                    (64,68,[2.,0.,4.]),
                    (71,73,[2.,1.,1.]),
                    (68,71,[3.,3.,4.]),
                    (70, 55, [5., 3., 0.]),
                    (55, 74, [4., 5., 0.]),
                    (55, 80, [3., 2., 1.]),
                    (74, 80, [3., 3., 2.]),
                    (48, 74, [0., 5., 0.]),
                    (48, 80, [1., 3., 2.]),
                    (74, 87, [-5., 1., 0.]),
                    (69, 80, [3., 0., 3.]),
                    (48, 72, [1., 1., 4.]),
                    (48, 79, [1., 4., 1.]),
                    (71, 79, [1., 2., 2.]),
                ],
            ),
            // Elvaan M 8. The outer ponytail uses three stages of a
            // two-weight chain. Only split edges inside one stage, so
            // every point follows its original parents through the sway.
            (38, 153) => (
                &[30,39,40], &[],
                &[
                    (137,109,[2.,4.,2.]), (108,109,[0.,2.,4.]),
                    (107,108,[-2.,1.,4.]),(107,139,[-4.,0.,2.]),
                    (106,138,[3.,0.,2.]),(104,150,[3.,0.,1.]),
                    (106,104,[3.,1.,3.]),(106,150,[4.,1.,2.]),
                    (102,106,[2.,1.,4.]), (102,104,[2.,-1.,4.]),
                    (96,100,[1.,1.,2.]),(97,99,[-2.,1.,1.]),
                ],
            ),
            (72, 134) => (
                &[40, 47],
                &[
                    (65, [-2., -4., 0.]),
                    (90, [-3., 0., -2.]),
                    (92, [-2., 0., 0.]),
                ],
                &[
                    (65, 75, [3., 2., 0.]),
                    (65, 89, [5., 3., 2.]),
                    (65, 90, [0., 4., 3.]),
                    (89, 90, [1., 2., 2.]),
                    (89, 92, [2., 2., 2.]),
                    (75, 89, [3., 1., 2.]),
                ],
            ),
            _ => return,
        };
    let dir = if part.mirrored { 1. } else { -1. };
    let offset = |p: Offset| Vec3::new(p[0], p[1], dir * p[2]) * 0.001;
    let mut mids = Vec::new();
    for &(a, b, delta) in bends {
        let belongs =
            |t: &[Corner; 3]| t.iter().any(|v| v.vertex == a) && t.iter().any(|v| v.vertex == b);
        if !part.groups.iter().flat_map(|g| &g.triangles).any(belongs) {
            return;
        }
        let mut mid = Vec::<Influence>::new();
        for id in [a as usize, b as usize] {
            let d = if code != 85 || anchor {
                knots.iter().find(|k| k.0 == id).map_or([0.; 3], |k| k.1)
            } else {
                [0.; 3]
            };
            for v in &part.vertices[id] {
                if !bones.contains(&v.bone) {
                    return;
                }
                let index = match mid.iter().position(|x| x.bone == v.bone) {
                    Some(j) => j,
                    None => {
                        mid.push(Influence {
                            bone: v.bone,
                            ..Default::default()
                        });
                        mid.len() - 1
                    }
                };
                let m = &mut mid[index];
                m.weight += 0.5 * v.weight;
                m.pos += (v.pos + offset(d) * v.weight) * 0.5;
                m.normal += v.normal * 0.5;
            }
        }
        if mid.len() > 2 || (mid.iter().map(|v| v.weight).sum::<f32>() - 1.).abs() > 0.0001 {
            return;
        }
        for v in &mut mid {
            if v.normal.length_squared() < 1e-12 {
                return;
            }
            let mut d = offset(delta);
            if code == 38 && matches!(v.bone,39|40) {
                // Offset in each joint's rest space. The two tail
                // joints mirror across X. The head mirrors across Z.
                let (cs,sn)=if v.bone==39 {(0.9792,0.2031)} else {(0.9978,0.0664)};
                d=Vec3::new(-d.z,-cs*d.x-sn*d.y,-sn*d.x+cs*d.y);
            }
            v.pos += d * v.weight;
            v.normal = v.normal.normalize() * v.weight;
        }
        mids.push(mid);
    }
    if code != 85 || anchor {
        for &(id, d) in knots {
            for v in &mut part.vertices[id] {
                v.pos += offset(d) * v.weight;
            }
        }
    }
    if anchor {
        return;
    }
    for (&(a, b, _), weights) in bends.iter().zip(mids) {
        let id = part.vertices.len() as u16;
        part.vertices.push(weights);
        let base = |v: f32| if v > 3. { v - 4. } else { v };
        for g in &mut part.groups {
            let mut add = Vec::new();
            for t in &mut g.triangles {
                let Some(i) = (0..3).find(|&i| {
                    let (x, y) = (t[i].vertex, t[(i + 1) % 3].vertex);
                    (x == a && y == b) || (x == b && y == a)
                }) else {
                    continue;
                };
                let (l, r, mut o) = (t[i], t[(i + 1) % 3], t[(i + 2) % 3]);
                let m = Corner {
                    vertex: id,
                    uv: std::array::from_fn(|k| 4. + (base(l.uv[k]) + base(r.uv[k])) * 0.5),
                };
                *t = [l, m, o];
                if o.uv[0] < 3. {
                    o.uv = o.uv.map(|v| v + 4.);
                }
                add.push([m, r, o]);
            }
            g.triangles.extend(add);
        }
    }
}

// Extend the free edge by a short strip. The old underside remains closed.
// A cut in the old surface itself would open a gap to the inside of the head.
fn free_ends(part: &mut MeshPart, race: u8, face: u16) {
    let bob = match (race, face, part.vertices.len()) {
        (7, 4 | 5, 143) => true,
        (6, 2 | 3 | 10 | 11, 297) => false,
        _ => return,
    };
    if part.cloth {
        return;
    }
    let Some(group) = part.groups.get_mut(if bob { 2 } else { 0 }) else {
        return;
    };
    let ids = if bob { [83u16, 84, 77] } else { [107u16, 108, 109] };
    let mut pieces = Vec::new();
    for pair in ids.windows(2) {
        let Some(tri) = group
            .triangles
            .iter()
            .find(|tri| pair.iter().all(|i| tri.iter().any(|v| v.vertex == *i)))
        else {
            return;
        };
        let a = tri.iter().position(|v| v.vertex == pair[0]).unwrap();
        let b = tri.iter().position(|v| v.vertex == pair[1]).unwrap();
        let (l, r) = if (a + 1) % 3 == b {
            (tri[a], tri[b])
        } else {
            (tri[b], tri[a])
        };
        if [l, r].iter().any(|v| {
            let [x, y] = v.uv;
            if bob {
                !(0.79..1.).contains(&x) || !(0.94..0.99).contains(&y)
            } else {
                !(0.0..0.20).contains(&x) || (y - 0.375).abs() > 0.002
            }
        }) {
            return;
        }
        pieces.push((l, r));
    }
    let verts = &mut part.vertices;
    let start = verts.len();
    for i in ids {
        let inf = &verts[i as usize];
        if inf.is_empty()
            || !inf
                .iter()
                .all(|v| matches!((race, v.bone), (7, 40 | 48 | 49 | 50) | (6, 7)))
        {
            return;
        }
    }
    let sign = if part.mirrored { 1. } else { -1. };
    for (j, i) in ids.iter().enumerate() {
        let mut next = verts[*i as usize].clone();
        let d = if bob {
            [
                Vec3::new(-0.012, 0.002, 0.),
                Vec3::new(-0.013, 0.002, 0.002 * sign),
                Vec3::new(-0.0006, 0., 0.),
            ][j]
        } else {
            [
                Vec3::new(-0.007, -0.0008, 0.),
                Vec3::new(-0.007, -0.0006, 0.0004 * sign),
                Vec3::new(-0.004, -0.0005, 0.0004 * sign),
            ][j]
        };
        for v in &mut next {
            v.pos += d * v.weight;
        }
        verts.push(next);
    }
    for (l, r) in pieces {
        let sample = |mut corner: Corner, end: bool| {
            if end {
                corner.vertex = (start + ids.iter().position(|&i| i == corner.vertex).unwrap()) as u16;
            }
            corner.uv[0] += 6.;
            corner.uv[1] += if end {
                7. - (if bob { 13. } else { 7. }) / 512.
            } else {
                6.
            };
            corner
        };
        let (a, b, c, d) = (sample(l, false), sample(r, false), sample(l, true), sample(r, true));
        group.triangles.extend([[b, a, c], [b, c, d]]);
    }
}

// The folded edges on these HD hair shells have only one segment per side.
// Each control lists an existing edge, then the deflection of its midpoint
// in millimetres (up, rear, outward). Leave every unlisted edge untouched.
// Shared patch for the Hume F8 ear and its two texture panels. The
// four weights are the original temple, back, lobe and cheek corners.
// Return millimetres above, behind and away from the head joint.
pub(crate) fn hf8_ear_patch([a,b,c,d]: [f32;4]) -> Vec3 {
    let mut p = Vec3::new(43.4,-22.6,65.2)*a + Vec3::new(30.44,3.89,79.04)*b
        + Vec3::new(5.25,-11.03,64.8)*c + Vec3::new(9.24,-25.68,56.64)*d;
    // Cubic upper rim, rounded back and a shallow lobe.
    p += (Vec3::new(21.5,-6.3,2.4)*a+Vec3::new(23.0,7.0,4.2)*b)*(3.*a*b);
    p += Vec3::new(-1.2,3.4,2.1)*(4.*b*c);
    p += Vec3::new(-1.85,-0.25,1.15)*(4.*c*d);
    p += Vec3::new(0.,-1.35,0.6)*(4.*a*d);
    // Recess the bowl without pulling in the skin at its attachment.
    let u=(p.y+26.)/30.;
    let v=(54.-p.x)/51.;
    let bowl=(-((u-0.39)/0.23).powi(2)-((v-0.50)/0.23).powi(2)).exp();
    p.z += 2.2*(4.*a*c)-4.6*bowl;
    p
}

fn hf8_ear(part: &mut MeshPart) {
    use std::collections::BTreeMap;
    if part.cloth || part.vertices.len()<123 {return;}
    let ids=[29u16,20,37,38];
    let has=|tri:[u16;3]| part.groups.iter().flat_map(|g| &g.triangles).any(|t|tri.iter().all(|i| t.iter().any(|c|c.vertex==*i)));
    if !has([29,20,37]) || !has([29,37,38]) {return;}
    if !ids.iter().all(|&i|matches!(part.vertices[i as usize].as_slice(),[v] if v.bone==30 && (v.weight-1.).abs()<0.001)) {return;}
    let basis=ids.map(|i|part.vertices[i as usize][0]);
    let side=basis[0].pos.z.signum();
    if (basis[0].pos.x-0.05265).abs()>0.002 || (basis[1].pos.z.abs()-0.07904).abs()>0.002 {return;}
    if !matches!(part.vertices[28].as_slice(), [v] if v.bone==30 && (v.weight-1.).abs()<0.001){return;}
    let Some((panel,slot))=part.groups.iter().enumerate().find_map(|(i,g)| {
        g.triangles.iter().position(|t| [20,29,28].iter().all(|v| t.iter().any(|c|c.vertex==*v))).map(|j|(i,j))
    }) else {return;};
    let ear_top=part.groups[panel].triangles.remove(slot);
    let forward=(0..3).any(|i|ear_top[i].vertex==20 && ear_top[(i+1)%3].vertex==29);
    let mut weights=BTreeMap::new();
    for (i,id) in ids.into_iter().enumerate(){
        let mut w=[0f32;4];w[i]=1.;weights.insert(id,w);
    }
    // Split both sides of every shared boundary with identical positions
    // and independent UVs. Leave the original draw groups intact.
    let first=part.vertices.len();
    for _ in 0..3 {
        let mut mids=BTreeMap::new();
        for t in part.groups.iter().flat_map(|g| &g.triangles) {
            if !t.iter().all(|c|weights.contains_key(&c.vertex)){continue;}
            for j in 0..3 {
                let (a,b)=(t[j].vertex,t[(j+1)%3].vertex);
                mids.entry((a.min(b),a.max(b))).or_insert_with(|| {
                    let w=std::array::from_fn(|i|(weights[&a][i]+weights[&b][i])*0.5);
                    let idx=part.vertices.len() as u16;
                    part.vertices.push(vec![basis[0]]);
                    weights.insert(idx,w);
                    idx
                });
            }
        }
        for g in &mut part.groups {split_fan(&mut g.triangles,&mids);}
    }
    for (&id,&w) in &weights {
        let p=hf8_ear_patch(w);
        let v=&mut part.vertices[id as usize][0];
        if id!=38 && id!=20 {v.pos=p*Vec3::new(0.001,0.001,side*0.001);}
        let mut normal=Vec3::ZERO;
        for k in 0..4 {normal+=basis[k].normal*w[k];}
        let radial=Vec3::new((p.x-29.)/48.,(p.y+11.)/29.,side);
        // Orient the recess towards the opening, rounding the vertical
        // section where the helix sweeps down and back into the lobe.
        let u=(p.y+26.)/30.;
        let v0=(54.-p.x)/51.;
        let hollow=(-((u-0.39)/0.30).powi(2)-((v0-0.49)/0.26).powi(2)).exp();
        let tilt=Vec3::new((v0-0.49)*1.7,(0.39-u)*2.55,0.)*hollow;
        v.normal=(normal*0.39+radial*0.61+tilt).normalize_or_zero();
    }
    // The old single triangle above the ear folds over a convex rim.
    // Divide its two side edges and give the two ends their own poles.
    // Each inserted point shares its position with the adjacent panel.
    let crown=part.vertices[28][0];
    let mut mids=BTreeMap::new();
    for (id,rise,back,width) in [(20u16,2.,4.,2.),(29,1.,-7.,1.8)] {
        let v=part.vertices[id as usize][0];
        let idx=part.vertices.len() as u16;
        let pos=(crown.pos+v.pos)*0.5+Vec3::new(rise,back,width*side)*0.001;
        let normal=(crown.normal+v.normal).normalize_or_zero();
        part.vertices.push(vec![Influence{pos,normal,..v}]);
        mids.insert((id.min(28),id.max(28)),idx);
    }
    let mut rim=[0u16;9];
    for (&id,w) in &weights {
        if w[2]+w[3]==0. {rim[(w[0]*8.) as usize]=id;}
    }
    let corner=|id| ear_top.iter().copied().find(|c|c.vertex==id).unwrap();
    let mix=|vertex,a:Corner,b:Corner,k:f32|Corner{
        vertex,uv:std::array::from_fn(|i|a.uv[i]+(b.uv[i]-a.uv[i])*k)
    };
    let row:[Corner;9]=std::array::from_fn(|i|mix(rim[i],corner(20),corner(29),i as f32*0.125));
    let top=corner(28);
    let rear=mix(mids[&(20,28)],corner(20),top,0.5);
    let front=mix(mids[&(28,29)],corner(29),top,0.5);
    for g in &mut part.groups {split_fan(&mut g.triangles,&mids);}
    let group=&mut part.groups[panel].triangles;
    let mut push=|a,b,c|group.push(if forward {[a,b,c]} else {[b,a,c]});
    for i in 0..8 {
        let pole=if i<2 {rear} else if i<6 {top} else {front};
        push(row[i],row[i+1],pole);
    }
    push(row[2],top,rear);
    push(row[6],front,top);

    // A studio camera uses the source corner count. Mark new samples
    // and repeated fan poles with the existing refinement tile.
    for g in &mut part.groups {
        let mut poles=std::collections::BTreeSet::new();
        for t in &mut g.triangles {
            if !t.iter().any(|c|c.vertex as usize>=first){continue;}
            for c in t {
                if c.vertex as usize>=first || (!weights.contains_key(&c.vertex)
                    && !poles.insert((c.vertex,c.uv[0].to_bits(),c.uv[1].to_bits()))) {
                    c.uv=c.uv.map(|x|x+4.);
                }
            }
        }
    }
}

// The two halves of each cuff share their embroidery, including the
// inner return. Use a padded patch within the original accessory island.
// The lower fan shares the existing hair grain at the next ring of vertices.
fn fit_pigtail_wrap(part: &mut MeshPart) {
    if part.cloth || part.vertices.len()!=243 {return;}
    const CUFF: [[u16;3];8]=[
        [131,142,166], [156,164,165], [140,156,165], [142,164,166],
        [142,156,164], [140,141,165], [140,156,167], [142,156,167]
    ];
    const FAN: [[u16;3];10]=[
        [141,159,160], [131,136,162], [157,164,165], [157,158,165], [141,158,165],
        [141,158,159], [131,162,166], [162,163,166], [163,164,166], [157,163,164]
    ];
    let key=|tri:&[Corner;3]| {let mut k=tri.map(|v|v.vertex);k.sort_unstable();k};
    let faces=||part.groups.iter().flat_map(|g| &g.triangles);
    if !CUFF.iter().chain(&FAN).all(|k|faces().any(|tri|key(tri)==*k)) {return;}
    if !faces().any(|tri|key(tri)==[157,164,165] && tri.iter().all(|v| {
        (66.0..72.0).contains(&(128.*v.uv[0])) && (96.0..101.0).contains(&(128.*v.uv[1]))
    })) {return;}
    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
        let k=key(tri);
        let cuff=CUFF.contains(&k);
        if !cuff && !FAN.contains(&k) {continue;}
        for v in tri {
            let (u,y)=if cuff {
                match v.vertex {
                    164=>(66.,100.), 165|166=>(73.,100.), 131|141=>(79.5,100.),
                    156=>(66.,114.), 140|142=>(79.5,118.), 167=>(66.,118.), _=>continue,
                }
            } else {
                match v.vertex {
                    164=>(66.,94.6), 165|166=>(76.,94.6), 131|141=>(85.,94.6),
                    157=>(61.,88.), _=>continue,
                }
            };
            v.uv=[u/128.,y/128.];
        }
    }
}

fn round_ties(part: &mut MeshPart, race: u8, face: u16) {
    if part.cloth {
        return;
    }
    let (ends, bends): (&[(usize, [f32; 3])], &[(u16, u16, [f32; 3])]) = match (race, face, part.vertices.len()) {
        // Hume F2 after the six lining rows. The bend travels on
        // the existing two joints, including the diagonal edges.
        (2, 2 | 3, 289) => (
            &[(150, [-5.,-1.,0.]), (151, [-10.,3.,0.]),
              (145,[-4.,3.,0.]), (146,[-4.,3.,0.])],
            &[
                (65,150,[1.,-1.,0.]),
                (150,151,[8.,0.,0.]),
                (151,127,[7.,8.,0.]),
                (150,145,[4.,1.,2.]), (150,146,[4.,1.,-2.]),
                (145,151,[2.,2.,3.]), (146,151,[2.,2.,-3.]),
                (145,127,[6.,6.,2.]), (146,127,[6.,6.,-2.]),
                (145,125,[5.,5.,3.]), (146,126,[5.,5.,-3.]),
                (125,127,[1.,3.,1.]), (126,127,[1.,3.,-1.]),
                (148,145,[2.,1.,2.]), (149,146,[2.,1.,-2.]),
            ],
        ),
        (3, 4 | 5, 139) => (
            &[
                (84, [-4., -2., 0.]),
                (88, [1., 1., -3.]),
                (91, [4., 3., -4.]),
                (89, [6., 4., 0.]),
            ],
            &[
                (84, 88, [-1., 3., 2.]),
                (88, 91, [3., 0., -1.]),
                (91, 89, [-1., -3., 3.]),
                (97, 88, [0., 2., 2.]),
                (96, 91, [0., 1., 2.]),
                (98, 84, [0., 2., 0.]),
                (99, 89, [1., -2., 0.]),
                (82, 85, [2., 1., 0.]),
                (86, 87, [1., 2., 1.]),
                (82, 87, [2., 1., 1.]),
                (96, 97, [0., 0., 2.]),
            ],
        ),
        (3, 14 | 15, 153) => (
            &[
                (87, [2., 6., 0.]),
                (107, [6., 5., -5.]),
                (139, [6., 6., 0.]),
                (108, [1., 2., -3.]),
                (137, [-2., 0., 0.]),
                (109, [-2., 0., 0.]),
                (99, [2., -1., 0.]),
                (97, [1., 2., -2.]),
            ],
            &[
                (107, 139, [-3., -2., 3.]),
                (107, 108, [-2., 2., 3.]),
                (108, 109, [-1., 3., 4.]),
                (109, 137, [0., 4., 2.]),
                (104, 106, [3., 1., 1.]),
                (138, 150, [3., 1., 0.]),
                (96, 100, [2., 3., 1.]),
                (97, 99, [-3., 2., 2.]),
                (86, 88, [2., 1., 1.]),
            ],
        ),
        (6, 2 | 3 | 10 | 11, 283) => (
            &[(127, [1., 0., 0.]), (131, [-1., 0., 0.]), (130, [1., 0., 0.])],
            &[
                (127, 116, [3., 2., 2.]),
                (127, 201, [1., 3., 1.]),
                (127, 129, [2., 3., 0.]),
                (116, 201, [1., 2., 2.]),
                (116, 118, [0., 1., 1.5]),
                (115, 119, [0., 1., 1.5]),
                (118, 201, [0., 1., 1.]),
                (123, 201, [-1., 1., 2.]),
                (123, 131, [-2., 1., 2.]),
                (131, 129, [-1., 2., 0.]),
                (131, 201, [-1., 1., 2.]),
                (130, 120, [1., 0., 2.]),
                (116, 120, [2., 0., 2.]),
                (117, 128, [2., 0., 0.]),
            ],
        ),
        _ => return,
    };
    let group = if race == 2 {
        part.groups.iter_mut().find(|g| g.triangles.iter().any(|t| t.map(|c| c.vertex)==[125,123,128]))
    } else { part.groups.first_mut() };
    let Some(group) = group else { return };
    let verts = &mut part.vertices;
    let mut midpoints = Vec::with_capacity(bends.len());
    let dir = if part.mirrored { 1. } else { -1. };
    let bend = |bone, [up, rear, width]: [f32; 3]| {
        let z = if race==2 {width} else {dir * width};
        let v = match bone {
            // The two Elvaan swing joints rotate about their own lateral axes.
            39 => Vec3::new(-z, -0.979 * up - 0.203 * rear, -0.203 * up + 0.979 * rear),
            40 => Vec3::new(-z, -0.998 * up - 0.066 * rear, -0.066 * up + 0.998 * rear),
            _ => Vec3::new(up, rear, z),
        };
        v * 0.001
    };
    let valid = |v: &Influence| matches!((race, v.bone), (2, 30 | 37) | (3, 30 | 39 | 40) | (6, 7));
    // Check the full topology and rig before changing the source mesh.
    for &(a, b, offset) in bends {
        let has = |t: &[Corner; 3]| t.iter().any(|v| v.vertex == a) && t.iter().any(|v| v.vertex == b);
        if !group.triangles.iter().any(has) {
            return;
        }
        let mut weights = Vec::<Influence>::with_capacity(2);
        for i in [a, b] {
            let source = &verts[i as usize];
            if source.is_empty() || !source.iter().all(valid) {
                return;
            }
            let moved = ends.iter().find(|(j, _)| *j == i as usize).map_or([0.; 3], |v| v.1);
            for v in source {
                let at = match weights.iter().position(|w| w.bone == v.bone) {
                    Some(j) => j,
                    None if weights.len() < 2 => {
                        weights.push(Influence {
                            bone: v.bone,
                            ..Default::default()
                        });
                        weights.len() - 1
                    }
                    None => return,
                };
                let k = &mut weights[at];
                k.weight += v.weight * 0.5;
                k.pos += (v.pos + bend(v.bone, moved) * v.weight) * 0.5;
                k.normal += v.normal * 0.5;
            }
        }
        for v in &mut weights {
            if v.normal.length_squared() < 1e-12 {
                return;
            }
            v.pos += bend(v.bone, offset) * v.weight;
            v.normal = v.normal.normalize() * v.weight;
        }
        midpoints.push(weights);
    }
    if race == 3 && matches!(face, 14 | 15) {
        // The bottom pair of cards lies against the dark tie. Keep that
        // lining inside the opaque area of this specific 512 unit atlas.
        // The overlapping outer locks still use the cutout along the tip.
        for tri in &mut group.triangles {
            if !tri.iter().all(|v| v.uv[0] >= 391./512. && v.uv[1] >= 387./512.) {
                continue;
            }
            for v in tri {
                let last = match v.vertex {
                    85 | 87 => 466.,
                    139 => 467.,
                    107 => 496.,
                    _ => 503.,
                };
                v.uv[0] = v.uv[0].min(last / 512.);
            }
        }
    }
    for &(i, offset) in ends {
        for v in &mut verts[i] {
            v.pos += bend(v.bone, offset) * v.weight;
        }
    }
    // Keep one instance of each original corner for the studio pivot.
    // Tile (4,4) only marks added samples. Decode before interpolation.
    let extra = |mut c: Corner| {
        if c.uv[0] < 3. {
            c.uv[0] += 4.;
            c.uv[1] += 4.;
        }
        c
    };
    let base = |v: f32| if v >= 3. { v - 4. } else { v };
    for (&(a, b, _), weights) in bends.iter().zip(midpoints) {
        let index = verts.len() as u16;
        verts.push(weights);
        let mut add = Vec::new();
        for t in &mut group.triangles {
            let edge = (0..3).find(|&k| {
                let (i, j) = (t[k].vertex, t[(k + 1) % 3].vertex);
                (i == a && j == b) || (j == a && i == b)
            });
            let Some(k) = edge else { continue };
            let (l, r, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
            let uv = std::array::from_fn(|n| 4. + 0.5 * (base(l.uv[n]) + base(r.uv[n])));
            let mid = Corner { vertex: index, uv };
            *t = [l, mid, c];
            add.push([mid, r, extra(c)]);
        }
        group.triangles.extend(add);
    }
}

// Elvaan M 4/5 and Mithra 7. The last section was a single point stretched out
// over two faces per side. Divide only that cap into tapered ends.
// Fan the lower points laterally after matching the skinned shoulder. Use the existing material and bone chain throughout.
fn finish_tail(part: &mut MeshPart, race: u8, face: u16) {
    let (last, front, side, back, group, start) = match (race, face, part.vertices.len()) {
        (3, 6 | 7, 133) => (73u16, 127u16, 128u16, 129u16, 2usize, 0.754f32),
        (7, 12 | 13 | 23, 159) => (75u16, 73u16, 74u16, 76u16, 7usize, 0.516f32),
        (3, 8 | 9, 145) => (75u16, 104u16, 88u16, 106u16, 1usize, 0.713f32),
        _ => return,
    };
    if part.cloth {
        return;
    }
    let Some(g) = part.groups.get_mut(group) else {
        return;
    };
    let verts = &mut part.vertices;
    let cap = |t: &[Corner; 3]| {
        t.iter().any(|v| v.vertex == last)
            && t.iter().any(|v| v.vertex == side)
            && t.iter().any(|v| v.vertex == front || v.vertex == back)
    };
    let originals: Vec<_> = g.triangles.iter().copied().filter(cap).collect();
    if originals.len() != 2
        || !originals
            .iter()
            .all(|t| t.iter().all(|v| v.uv.iter().all(|s| *s >= 0. && *s < 1.)))
    {
        return;
    }
    let short = race == 7;
    let hinge = if short {51} else {38};
    if ![front, side, back, last].iter().all(|i| {
        let v = &verts[*i as usize];
        v.iter().any(|a| a.bone == hinge) && v.iter().all(|a| a.bone==hinge || (!short && a.bone==37))
    }) {
        return;
    }
    // Require one adjoining upper face per half-cap. Reject alternate
    // topology before making any changes, including the UV tile markers.
    let joins = |tri: &[Corner;3], a: u16, b: u16| {
        tri.iter().any(|c| c.vertex==a) && tri.iter().any(|c| c.vertex==b)
            && !tri.iter().any(|c| c.vertex==last)
    };
    for edge in [front,back] {
        if g.triangles.iter().filter(|tri| joins(tri,edge,side)).count()!=1 {return;}
    }
    let tip = verts[last as usize].clone();
    if tip.len() != 1 || tip[0].bone != hinge {
        return;
    }
    let prime = face < 8;
    // Store interpolants in disjoint integer tiles. The real fractional UV
    // remains available to both the dye atlas and the depth pass.
    let mark = |mut uv: [f32; 2], across: f32, along: f32| {
        uv[0] += 64. + (96. * across).round();
        uv[1] += 64. + (255. * along).round();
        uv
    };
    let ring = |i| -> Option<(f32, f32)> {
        if i == front {
            return Some((0., start));
        }
        if i == side {
            return Some((0.5, start));
        }
        if i == back {
            return Some((1., start));
        }
        if short {
            return match i {
                70 => Some((0.,0.)), 71 => Some((0.5,0.)), 77 => Some((1.,0.)), _ => None,
            };
        }
        match (prime, i) {
            (true, 97) | (false, 111) => Some((0., 0.)),
            (true, 105) | (false, 92) => Some((0.5, 0.)),
            (true, 96) | (false, 109) => Some((1., 0.)),
            (true, 131) | (false, 105) => Some((0., 0.389)),
            (true, 130) | (false, 89) => Some((0.5, 0.389)),
            (true, 132) | (false, 107) => Some((1., 0.389)),
            _ => None,
        }
    };
    g.triangles.retain(|t| !cap(t));
    for tri in &mut g.triangles {
        if tri.iter().all(|v| ring(v.vertex).is_some()) {
            for v in tri {
                let (across, along) = ring(v.vertex).unwrap();
                v.uv = mark(v.uv, across, along);
            }
        }
    }
    for tri in originals {
        let i = tri.iter().position(|v| v.vertex == last).unwrap();
        let [end, a, b] = [tri[i], tri[(i + 1) % 3], tri[(i + 2) % 3]];
        let at = verts[a.vertex as usize].clone();
        let bt = verts[b.vertex as usize].clone();
        let mix = |u: f32, v: f32, t: f32| u + (v - u) * t;
        // Interpolate the upper segment and the tips over the very
        // same ring. Otherwise normals get normalized at different
        // points along the rim, lighting it like a separate attachment.
        let upper_idx = g.triangles.iter().position(|c| joins(c, a.vertex,b.vertex)).unwrap();
        let upper = g.triangles.remove(upper_idx);
        let o = upper.iter().position(|v| v.vertex!=a.vertex && v.vertex!=b.vertex).unwrap();
        let apex = upper[o];
        let reverse = upper[(o+1)%3].vertex==b.vertex;
        let extra = |mut c: Corner| { c.uv[1] += 256.; c };
        let mut prev_root = None;
        let sa = ring(a.vertex).unwrap().0;
        let sb = ring(b.vertex).unwrap().0;
        for lock in 0..5 {
            let mid = (lock as f32 + 0.5) / 5.;
            let phase =
                (mix(sa, sb, mid) * 10.).floor() * 2.176 + if part.mirrored { 1.46 } else { 0.23 };
            let stop = 0.866 + 0.102 * phase.sin() + 0.025 * (phase * 3.1).cos();
            let mut prev: Option<[Corner;2]> = None;
            for (z, half) in [
                (0., 0.1),
                (0.235, 0.1001),
                (0.46, 0.1001),
                (0.70, 0.101),
                (0.88, 0.089),
                (1., 0.021),
            ] {
                let tail = ((z-0.61f32)/0.39).clamp(0.,1.);
                let e = tail * tail * (3. - 2. * tail);
                let drift = 0.016 * e * (phase + 3.2 * z).cos();
                let row = [-1., 1.].map(|dir| {
                    let q = if z == 0. {
                        (lock as f32 + if dir<0. {0.} else {1.}) / 5.
                    } else {
                        (mid + half * dir + drift).clamp(0., 1.)
                    };
                    if z == 0. && dir<0. {
                        if let Some(c) = prev_root { return c; }
                    }
                    if z == 0. && (q==0. || q==1.) {
                        let v = if q==0. { a } else { b };
                        return Corner {vertex:v.vertex,uv:mark(v.uv,mix(sa,sb,q),start)};
                    }
                    let t = z + tail * (stop - 1.);
                    let uv = std::array::from_fn(|i| mix(mix(a.uv[i], b.uv[i], q), end.uv[i], t));
                    let mut influences = Vec::<Influence>::with_capacity(2);
                    for (batch, frac) in
                        [(&at, (1. - q) * (1. - t)), (&bt, q * (1. - t)), (&tip, t)]
                    {
                        if frac <= 0. {
                            continue;
                        }
                        for bone in batch {
                            let j = match influences.iter().position(|v| v.bone == bone.bone) {
                                Some(j) => j,
                                None => {
                                    influences.push(Influence {
                                        bone: bone.bone,
                                        ..Default::default()
                                    });
                                    influences.len() - 1
                                }
                            };
                            let v = &mut influences[j];
                            v.weight += bone.weight * frac;
                            v.pos += bone.pos * frac;
                            let keep = if std::ptr::eq(batch, &tip) { 0.11 } else { 1. };
                            v.normal += bone.normal * (frac * keep);
                        }
                    }
                    for bone in &mut influences {
                        // Both swing bones use the same lateral axis. Hold the roots
                        // together, split only below the half-way ring.
                        let side_scale = if part.mirrored {1.} else {-1.};
                        let spread = if short {0.0088} else if prime {0.0145} else {0.012};
                        let arc = 1.-(2.*mix(sa,sb,q)-1.).abs();
                        bone.pos.z += side_scale*spread*arc*t*bone.weight;
                        let unit = bone.normal.normalize_or_zero();
                        bone.normal = unit * bone.weight;
                    }
                    let vertex = verts.len() as u16;
                    verts.push(influences);
                    Corner {
                        vertex,
                        uv: mark(uv, mix(sa, sb, q), mix(start, 1., t)),
                    }
                });
                if z==0. {
                    prev_root = Some(row[1]);
                    let p = if lock == 0 { row[0] } else { extra(row[0]) };
                    let q = if lock == 4 { row[1] } else { extra(row[1]) };
                    let v = if lock == 2 { apex } else { extra(apex) };
                    g.triangles.push(if reverse { [v,q,p] } else { [v,p,q] });
                }
                if let Some([p, q]) = prev {
                    // Count each of the original three corners only once in
                    // the portrait median. The remaining samples occupy an
                    // equivalent material tile that the pivot estimator skips.
                    let a = if z < 0.3 && lock == 0 { p } else { extra(p) };
                    let b = if z < 0.3 && lock == 4 { q } else { extra(q) };
                    let c = if z > 0.99 && lock == 2 { row[0] } else { extra(row[0]) };
                    g.triangles.extend([[c, a, b], [extra(row[0]), extra(q), extra(row[1])]]);
                }
                prev = Some(row);
            }
        }
    }
}


pub(crate) mod pinna;

// In Hume M 1 both sides of the jaw use the same skinned vertices,
// but the neck and jaw map vertex 134 to opposite ends of the shading ramp.
// Join all six triangles at one sample inside the neck island. The hair
// uses some of the same vertex indices and must keep its separate UVs.
fn join_hume_neck(part: &mut MeshPart) {
    if part.cloth || part.vertices.len() < 144 { return; }
    for group in &mut part.groups {
        let corners = group.triangles.iter().flatten().filter(|c| c.vertex==134);
        let mut patches=[0,0];
        for c in corners {
            let [u,v]=c.uv.map(|s|s*128.);
            if (u-37.5).abs()<0.02 && (v-50.).abs()<0.02 {patches[0]+=1;}
            if (u-27.).abs()<0.02 && (v-57.5).abs()<0.02 {patches[1]+=1;}
        }
        if patches != [2,4] {continue;}
        for tri in &mut group.triangles {
            if !tri.iter().any(|c|c.vertex==134 || c.vertex==133) { continue; }
            for c in tri {
                let [u,v]=c.uv.map(|s|s*128.);
                let uv=match c.vertex {
                    134 => [30.35,54.65],
                    45 if (u-37.).abs()<0.02 && (v-44.).abs()<0.02 => [36.,45.],
                    133 if (u-23.5).abs()<0.02 && (v-60.).abs()<0.02 => [23.,60.5],
                    _ => continue,
                };
                c.uv=uv.map(|s|s/128.);
            }
        }
    }
}

// Mithra 8. The two hair panels above the band used a collapsed,
// reversed UV edge along the brow boundary. Continue the crown through
// the shared corners and keep filtering inside the fully dyed hair.
fn continue_mithra_crown(part: &mut MeshPart) {
    if part.cloth {return;}
    let key=|tri:&[Corner;3]| {
        let mut ids=tri.map(|c| c.vertex);
        ids.sort_unstable();
        ids
    };
    let panels=[[22,35,41],[22,34,35],[22,41,42],[35,41,44]];
    if !panels.iter().all(|ids|part.groups.iter().flat_map(|g|&g.triangles)
        .any(|t|key(t)==*ids && t.iter().any(|c|
            (c.vertex==35 || c.vertex==41) && (c.uv[1]*1024.-240.).abs()<0.05))) {return;}
    for tri in part.groups.iter_mut().flat_map(|g|&mut g.triangles) {
        if !panels.contains(&key(tri)){continue;}
        for c in tri {
            let uv=match c.vertex {
                41 => [6.,163.],
                44 => [6.,229.],
                35 => [142.,229.],
                _ => continue,
            };
            c.uv=uv.map(|s|s/1024.);
        }
    }
}

// HD Hume M 1. The five triangles under the fringe used a different
// silhouette and ran into the face island. Reuse the ten outer faces in
// reverse, preserving the hair joint, hide group and tips on both sides.
fn fit_hume_m1_bangs(part: &mut MeshPart) {
    const FRONT: [[u16; 3]; 10] = [
        [109,113,114], [109,110,113], [109,114,115], [114,115,118],
        [29,30,113], [29,113,114], [78,109,115], [78,109,110],
        [29,114,118], [28,29,118],
    ];
    const BACK: [[u16; 3]; 5] = [
        [112,116,117], [111,112,116], [27,30,117], [30,112,117], [77,111,116],
    ];
    let ids = |t: &[Corner; 3]| {
        let mut key = t.map(|q| q.vertex);
        key.sort_unstable();
        key
    };
    if part.cloth || part.vertices.len() < 144 || part.vertices.len() > 65000 { return; }
    let Some(group) = part.groups.iter_mut().find(|g| {
        g.part == 8 && FRONT.iter().chain(&BACK).all(|key| {
            g.triangles.iter().filter(|t| ids(t) == *key).count() == 1
        }) && g.triangles.iter().flatten().any(|c| c.vertex == 77 &&
            (128. * c.uv[0] - 38.5).abs() < 0.01 && (128. * c.uv[1] - 42.5).abs() < 0.01)
    }) else { return };
    // One strand field from the part to the chin. Keep a margin below
    // the final sample before the perforations shared with the nape.
    let atlas = |id: u16| -> [f32; 2] {
        let p = match id {
            28 => [42., 28.], 29 => [52., 28.], 30 => [63., 28.],
            118 => [44.8, 38.], 114 => [52.5, 38.], 113 => [62.5, 38.],
            115 => [47.2, 46.], 109 => [51.7, 46.], 110 => [59.8, 46.],
            78 => [49.7, 55.5], _ => unreachable!(),
        };
        p.map(|v| v / 128.)
    };
    let mut reverse = std::collections::BTreeMap::new();
    let mut lining = Vec::with_capacity(FRONT.len());
    group.triangles.retain(|t| !BACK.contains(&ids(t)));
    for t in &mut group.triangles {
        if !FRONT.contains(&ids(t)) { continue; }
        for q in t.iter_mut() { q.uv = atlas(q.vertex); }
        let mut back = t.map(|q| {
            let vertex = *reverse.entry(q.vertex).or_insert_with(|| {
                let mut bones = part.vertices[q.vertex as usize].clone();
                for b in &mut bones { b.normal = -b.normal; }
                let index = part.vertices.len() as u16;
                part.vertices.push(bones);
                index
            });
            Corner { vertex, uv: q.uv }
        });
        back.swap(1, 2);
        lining.push(back);
    }
    group.triangles.extend(lining);
    // The strip immediately above the lock has a split at vertex 29.
    // Share the same strand sample on both sides of that junction.
    for t in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
        if ids(t) == [24, 28, 29] {
            for v in t {
                if v.vertex == 29 && (128. * v.uv[0] - 56.).abs() < 0.01 {
                    v.uv = atlas(29);
                }
            }
        }
    }
}

// Both sides of each face-framing lock now sample the same strand and
// cutout. Preserve the existing bones on the tips so sway cannot open a gap.
fn hume_f2_locks(part: &mut MeshPart) {
    if part.cloth || !(259..=1100).contains(&part.vertices.len()) {return;}
    const LINING:[[u16;3];4] = [[10,75,204],[10,204,205],[199,72,81],[81,200,199]];
    const OUTER:[[u16;3];11] = [
        [232,92,85],[85,233,232],[88,91,230],[88,230,231],
        [85,226,233],[97,231,227],[88,231,97],
        [228,143,231],[227,231,143],[226,142,233],[229,233,142],
    ];
    let Some(group)=part.groups.iter_mut().find(|g| g.part==8 && LINING.iter().chain(&OUTER)
        .all(|t|g.triangles.iter().any(|q|q.map(|c|c.vertex)==*t))) else {return};
    let mut reverse=std::collections::BTreeMap::new();
    let mut lining=Vec::new();
    group.triangles.retain(|t|!LINING.contains(&t.map(|c|c.vertex)));
    for t in &mut group.triangles {
        if !OUTER.contains(&t.map(|q|q.vertex)) {continue;}
        for c in t.iter_mut() {
            let at=match c.vertex {
                85 => [176.,31.],
                88 => [175.,30.],
                91 => [179.,5.],
                92 => [179.,5.],
                97 => [174.,56.],
                142 => [61.,51.],
                143 => [61.,51.],
                226 => [104.,58.],
                227 => [104.,58.],
                228 => [56.,18.],
                229 => [56.,18.],
                230 => [145.,11.],
                231 => [116.,24.],
                232 => [145.,11.],
                233 => [116.,24.],
                _ => unreachable!(),
            };
            c.uv=at.map(|x|x/512.);
        }
        let mut back=t.map(|q|{
            let vertex=*reverse.entry(q.vertex).or_insert_with(||{
                let mut v=part.vertices[q.vertex as usize].clone();
                for joint in &mut v {joint.normal = -joint.normal;}
                let i=part.vertices.len() as u16;
                part.vertices.push(v);
                i
            });
            Corner{vertex,uv:q.uv}
        });
        back.swap(1,2);
        lining.push(back);
    }
    group.triangles.extend(lining);

    // The upper lining is in a separate headgear group and has its
    // own silhouette. Keep its geometry intact. Continue the dye from
    // the first row of the new backs on the two exposed inner panels.
    for g in part.groups.iter_mut().filter(|g|g.part==1) {
        for t in &mut g.triangles {
            let uv=match t.map(|q|q.vertex) {
                [72,71,81] => [[179.,5.],[212.,4.],[174.,56.]],
                [81,71,12] => [[174.,56.],[212.,4.],[214.,58.]],
                [76,75,10] => [[212.,4.],[179.,5.],[176.,31.]],
                [11,76,10] => [[218.,55.],[212.,4.],[176.,31.]],
                _=>continue,
            };
            for (q,v) in t.iter_mut().zip(uv) {q.uv=v.map(|a|a/512.);}
        }
    }
}

// The underside and neck share UV coordinates. Move only the jaw's
// return to a second, continuous run of beard fibres. The two borders
// use identical samples even where separate normals meet at the tips.
fn elvaan_beard_return(part:&mut MeshPart) {
    if part.cloth || !(153..=1100).contains(&part.vertices.len()) {return;}
    // This cut uses part 4. The DAT loader reverses corners 1 and 2
    // on the mirrored half, including the two neck islands.
    let key=|tri:&[Corner;3]| {
        let mut ids=tri.map(|q|q.vertex);
        if part.mirrored {ids.swap(1,2);}
        ids
    };
    let Some(g)=part.groups.iter_mut().find(|g|g.part==4 &&
        [[111,132,135],[112,111,110],[110,141,114],[135,134,31]].iter()
        .all(|ids| g.triangles.iter().any(|t|key(t)==*ids))) else {return};
    for t in &mut g.triangles {
        if !matches!(key(t),
            [126,31,134]|[128,126,134]|[130,116,128]|[116,130,129]|[129,118,116]|
            [144,118,143]|[129,143,118]|[128,116,126]|[111,132,135]|[57,135,31]|
            [135,134,31]|[141,142,114]|[110,141,114]|[110,114,113]|[112,110,113]|
            [112,132,111]|[112,111,110]) {continue;}
        for q in t {
            let uv=match q.vertex {
                110 => [114.,438.],
                111 => [182.,389.],
                112 => [156.,450.],
                113 => [111.,475.],
                114 => [65.,492.],
                128 => [156.,450.],
                129 => [65.,492.],
                130 => [111.,475.],
                132 => [192.,421.],
                134 => [192.,421.],
                135 => [223.,342.],
                141 => [36.,467.],
                142 => [9.,500.],
                143 => [9.,500.],
                _ => continue,
            };
            q.uv=uv.map(|x|x/512.);
        }
    }
}

pub(crate) mod hume_shell;
mod tufts;

#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub vertex: u16,
    pub uv: [f32; 2],
}

#[derive(Clone, Debug)]
pub struct Group {
    pub texture: String,
    pub triangles: Vec<[Corner; 3]>,
    /// The material's light factor (0x8010 record f32 @18; 1 for most, faces up to 1.6).
    pub light: f32,
    /// The body part another mesh can hide (0x8010 record byte @15 low nibble; 0 never hidden).
    pub part: u8,
}

/// One drawable copy of a 0x2A mesh; mirrored meshes yield a second copy for the other side.
#[derive(Clone, Debug)]
pub struct MeshPart {
    pub name: String,
    pub mirrored: bool,
    /// One or two influences per vertex.
    pub vertices: Vec<Vec<Influence>>,
    pub groups: Vec<Group>,
    /// Cloth vertices (position only): retail's FUN_100216a0 path.
    pub cloth: bool,
    /// The cloth simulation's data (mesh class 1, not mirrored).
    pub sim: Option<std::sync::Arc<ClothSpec>>,
    /// Bit n: this mesh hides part n of every mesh of the model (header byte 3, [`hidden_parts`]).
    pub hides: u16,
}

/// FUN_1002dc10's switch on a mesh's header byte 3: the parts it hides on the model (a hat the hair, feet the lower
/// legs, sleeves the wrists).
pub fn hidden_parts(code: u8) -> u16 {
    let parts: &[u8] = match code {
        2 => &[1],
        3 => &[1, 2],
        4 => &[1, 2, 3],
        5 => &[1, 2, 3, 4, 8],
        6 => &[1, 2, 3, 8],
        0x12 => &[5],
        0x22 => &[7],
        0x32 => &[6],
        _ => &[],
    };
    parts.iter().fold(0, |m, p| m | 1 << p)
}

/// One cloth constraint: particle indices (bit 0x8000 = that end stays put) and the rest length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClothEdge {
    pub a: u16,
    pub b: u16,
    pub rest: f32,
}

/// A cloth mesh's simulation header (chunk @0x2a..0x52, FUN_10022470 fixes up the offsets). Particles are the
/// vertices in file order: the one-bone block (`counts[0]`) then the two-bone block; the first `pins[k]` of each
/// block follow the skin, the rest are free.
#[derive(Clone, Debug, PartialEq)]
pub struct ClothSpec {
    pub counts: [usize; 2],
    pub pins: [usize; 2],
    /// Group 1 (stiffness `k[0]`) then group 2 (`k[1]`); `group1` edges are in the first.
    pub edges: Vec<ClothEdge>,
    pub group1: usize,
    pub k: [f32; 2],
    pub damping: f32,
    pub gravity: f32,
    pub inertia: f32,
    /// Indices into the skeleton's sphere table.
    pub spheres: Vec<u16>,
    /// Every triangle of the poly stream, colour-only ones too, as FUN_10024900 walks it for the normals.
    pub tris: Vec<[u16; 3]>,
}

impl ClothSpec {
    pub fn particles(&self) -> usize {
        self.counts[0] + self.counts[1]
    }

    /// A particle the skin places (the first pins of its block).
    pub fn pinned(&self, i: usize) -> bool {
        if i < self.counts[0] { i < self.pins[0] } else { i - self.counts[0] < self.pins[1] }
    }
}

/// The cloth header: pins u16 @0x2a / @0x2c, edges @0x2e (u32 words; u16 words @0x32 in all, group 1 @0x34, group 2
/// @0x36, 4 words an edge: u16 a, u16 b, f32 rest), k1 / k2 @0x38 / @0x3c, damping @0x40, gravity @0x44, inertia
/// @0x48, sphere indices @0x4c (u32 words; u16 count @0x50).
fn parse_cloth(name: &str, d: &[u8], counts: [usize; 2], poly: &[u8]) -> Result<ClothSpec> {
    if d.len() < 0x52 {
        bail!("cloth {name}: header too short");
    }
    let n = counts[0] + counts[1];
    let pins = [u16_at(d, 0x2a) as usize, u16_at(d, 0x2c) as usize];
    let edges_at = u32_at(d, 0x2e) as usize * 2;
    let (g1, g2) = (u16_at(d, 0x34) as usize >> 2, u16_at(d, 0x36) as usize >> 2);
    if edges_at + (g1 + g2) * 8 > d.len() {
        bail!("cloth {name}: edges out of range");
    }
    let edges: Vec<ClothEdge> = (0..g1 + g2)
        .map(|i| edges_at + i * 8)
        .map(|o| ClothEdge { a: u16_at(d, o), b: u16_at(d, o + 2), rest: f32_at(d, o + 4) })
        .collect();
    if edges.iter().any(|e| (e.a & 0x7fff) as usize >= n || (e.b & 0x7fff) as usize >= n) {
        bail!("cloth {name}: an edge refers past {n} particles");
    }
    let sph_at = u32_at(d, 0x4c) as usize * 2;
    let sph_n = u16_at(d, 0x50) as usize;
    if sph_at + sph_n * 2 > d.len() {
        bail!("cloth {name}: sphere list out of range");
    }
    let params = [f32_at(d, 0x38), f32_at(d, 0x3c), f32_at(d, 0x40), f32_at(d, 0x44), f32_at(d, 0x48)];
    if params.iter().chain(edges.iter().map(|e| &e.rest)).any(|f| !f.is_finite()) {
        bail!("cloth {name}: a parameter or rest length is not finite");
    }
    let tris = cloth_tris(poly);
    if tris.iter().flatten().any(|&v| v as usize >= n) {
        bail!("cloth {name}: a triangle refers past {n} particles");
    }
    Ok(ClothSpec {
        counts,
        pins: [pins[0].min(counts[0]), pins[1].min(counts[1])],
        edges,
        group1: g1,
        k: [params[0], params[1]],
        damping: params[2],
        gravity: params[3],
        inertia: params[4],
        spheres: (0..sph_n).map(|i| u16_at(d, sph_at + i * 2)).collect(),
        tris,
    })
}

/// FUN_10024900's walk of the poly stream: "C\0" lists (5 words a triangle), "T\0" lists (15), "SC" strips (first
/// triangle 5 words, then 1 a vertex) and "ST" strips (15, then 5); strips swap the first two corners every other
/// triangle. Material and texture records are skipped; 0xFFFF or a short record ends it.
fn cloth_tris(p: &[u8]) -> Vec<[u16; 3]> {
    let mut out = Vec::new();
    let mut at = 0;
    let idx = |o: usize| u16_at(p, o);
    let strip = |out: &mut Vec<[u16; 3]>, v: Vec<u16>| {
        for i in 0..v.len().saturating_sub(2) {
            let (a, b, c) = (v[i], v[i + 1], v[i + 2]);
            out.push(if i % 2 == 0 { [a, b, c] } else { [b, a, c] });
        }
    };
    while at + 4 <= p.len() {
        let (tag, n) = (u16_at(p, at), u16_at(p, at + 2) as usize);
        let len = match tag {
            0xFFFF => break,
            t if t & 0x80F0 == 0x8010 => 46,
            t if t & 0x80F0 == 0x8000 => 18,
            0x0043 => 4 + n * 10,
            0x0054 => 4 + n * 30,
            0x4353 => 4 + 10 + n.saturating_sub(1) * 2,
            0x5453 => 4 + 30 + n.saturating_sub(1) * 10,
            _ => break,
        };
        if at + len > p.len() {
            break;
        }
        match tag {
            0x0043 | 0x0054 => {
                let size = if tag == 0x0043 { 10 } else { 30 };
                out.extend((0..n).map(|k| at + 4 + k * size).map(|o| [idx(o), idx(o + 2), idx(o + 4)]));
            }
            0x4353 | 0x5453 => {
                let (first, step) = if tag == 0x4353 { (10, 2) } else { (30, 10) };
                let mut v = vec![idx(at + 4), idx(at + 6), idx(at + 8)];
                v.extend((0..n.saturating_sub(1)).map(|k| idx(at + 4 + first + k * step)));
                strip(&mut out, v);
            }
            _ => {}
        }
        at += len;
    }
    out
}

/// Header (offsets and counts in u16 units): flags @2 (0x80 = bone indices go through the table,
/// low 7 bits 1 = cloth), mirror @4, poly @6/@10, bone table @12/@16, weight counts @18,
/// bone refs @24, vertices @30.
pub fn parse_mesh(name: &str, d: &[u8]) -> Result<Vec<MeshPart>> {
    if d.len() < 0x40 {
        bail!("mesh {name}: too short");
    }
    let flags = d[2];
    let mirror = u16_at(d, 4) != 0;
    let words = |o: usize| u32_at(d, o) as usize * 2;
    let (poly, poly_len) = (words(6), u16_at(d, 10) as usize * 2);
    let (table_at, table_len) = (words(12), u16_at(d, 16) as usize);
    let weights_at = words(18);
    let bones_at = words(24);
    let (verts_at, verts_len) = (words(30), u16_at(d, 34) as usize * 2);
    if [poly + poly_len, table_at + table_len * 2, weights_at + 4, verts_at + verts_len].iter().any(|&e| e > d.len()) {
        bail!("mesh {name}: section out of range");
    }
    let table: Vec<u16> = (0..table_len).map(|i| u16_at(d, table_at + i * 2)).collect();
    let (one, two) = (u16_at(d, weights_at) as usize, u16_at(d, weights_at + 2) as usize);
    let count = one + two;
    if bones_at + count * 4 > d.len() {
        bail!("mesh {name}: bone refs out of range");
    }
    // Vertex size tells plain (pos+normal) from cloth (pos only).
    let cloth = if verts_len == one * 24 + two * 56 {
        false
    } else if verts_len == one * 12 + two * 32 {
        true
    } else {
        bail!("mesh {name}: vertex block {verts_len} B fits neither layout for {one}+{two} vertices");
    };
    let groups = parse_polys(name, &d[poly..poly + poly_len])?;

    let mut parts = Vec::new();
    for mirrored in [false, true] {
        if mirrored && !mirror {
            break;
        }
        // Bone ref u16: bits 0-6 bone, 7-13 bone for the mirrored copy, 14-15 axis to negate there.
        let resolve = |r: u16| -> Result<(usize, u16)> {
            let slot = if mirrored { (r >> 7) & 0x7F } else { r & 0x7F } as usize;
            let bone = if flags & 0x80 != 0 {
                *table.get(slot).ok_or_else(|| anyhow::anyhow!("mesh {name}: bone table index {slot} out of range"))?
                    as usize
            } else {
                slot
            };
            Ok((bone, if mirrored { r >> 14 } else { 0 }))
        };
        let flip = |v: Vec3, axis: u16| match axis {
            1 => Vec3::new(-v.x, v.y, v.z),
            2 => Vec3::new(v.x, -v.y, v.z),
            3 => Vec3::new(v.x, v.y, -v.z),
            _ => v,
        };
        let mut vertices = Vec::with_capacity(count);
        for i in 0..count {
            let refs = [u16_at(d, bones_at + i * 4), u16_at(d, bones_at + i * 4 + 2)];
            if i < one {
                let (size, o) = (if cloth { 12 } else { 24 }, verts_at);
                let at = o + i * size;
                let (bone, axis) = resolve(refs[0])?;
                let normal = if cloth { Vec3::ZERO } else { vec3_at(d, at + 12) };
                vertices.push(vec![Influence {
                    bone,
                    pos: flip(vec3_at(d, at), axis),
                    normal: flip(normal, axis),
                    weight: 1.0,
                }]);
            } else {
                let size = if cloth { 32 } else { 56 };
                let at = verts_at + one * if cloth { 12 } else { 24 } + (i - one) * size;
                // Pairs: x1 x2 y1 y2 z1 z2 w1 w2 [nx1 nx2 ny1 ny2 nz1 nz2].
                let mut inf = Vec::with_capacity(2);
                for k in 0..2 {
                    let (bone, axis) = resolve(refs[k])?;
                    let g = |c: usize| f32_at(d, at + c * 8 + k * 4);
                    let pos = Vec3::new(g(0), g(1), g(2));
                    let normal = if cloth { Vec3::ZERO } else { Vec3::new(g(4), g(5), g(6)) };
                    inf.push(Influence { bone, pos: flip(pos, axis), normal: flip(normal, axis), weight: g(3) });
                }
                vertices.push(inf);
            }
        }
        if let Some(bad) = groups.iter().flat_map(|g| &g.triangles).flatten().find(|c| c.vertex as usize >= count) {
            bail!("mesh {name}: corner refers to vertex {} of {count}", bad.vertex);
        }
        let mut groups = groups.clone();
        if mirrored {
            for t in groups.iter_mut().flat_map(|g| g.triangles.iter_mut()) {
                t.swap(1, 2);
            }
        }
        // FUN_10023010: a mirrored cloth mesh draws nothing in retail (no retail cloth chunk is mirrored); ours keeps
        // drawing it skinned, without the simulation.
        let sim = if cloth && !mirror && flags & 0x7f == 1 {
            match parse_cloth(name, d, [one, two], &d[poly..poly + poly_len]) {
                Ok(s) => Some(std::sync::Arc::new(s)),
                Err(e) => {
                    log::warn!("{e:#}");
                    None
                }
            }
        } else {
            None
        };
        parts.push(MeshPart {
            name: name.to_string(),
            mirrored,
            vertices,
            groups,
            cloth,
            sim,
            hides: hidden_parts(d[3]),
        });
    }
    Ok(parts)
}

/// Poly stream of u16-tagged records: 0x8010 material (46 B, light factor f32 @18), 0x8000 texture name (18 B),
/// "ST" strip, "T\0" list; colour-only "SC" strip (3 idx, u32 colour, n-1 idx) and "C\0" list are
/// skipped; 0xFFFF ends it. Corners carry their UV. A material's part is its byte @15's low nibble; in a mesh with
/// face parts (1..4) one with u16 @30 set is part 8 (FUN_1002cb80 at load, FUN_1002dc10 at draw).
fn parse_polys(name: &str, p: &[u8]) -> Result<Vec<Group>> {
    let corner = |o: usize| Corner { vertex: u16_at(p, o), uv: [f32_at(p, o + 2), f32_at(p, o + 6)] };
    let tri = |o: usize| -> [Corner; 3] {
        let uv = |k: usize| [f32_at(p, o + 6 + k * 8), f32_at(p, o + 10 + k * 8)];
        [0, 1, 2].map(|k| Corner { vertex: u16_at(p, o + k * 2), uv: uv(k) })
    };
    let mut groups: Vec<Group> = Vec::new();
    let mut texture = String::new();
    let mut light = 1.0f32;
    let (mut part, mut alt) = (0u8, false);
    let mut alts = Vec::new();
    // FUN_1002cb80's +0x69: any material record with a face part, drawn or not.
    let mut face = false;
    let mut at = 0;
    while at + 4 <= p.len() {
        let (tag, n) = (u16_at(p, at), u16_at(p, at + 2) as usize);
        let need = |len: usize| {
            if at + len > p.len() { bail!("mesh {name}: poly record {tag:#06x} overruns") } else { Ok(()) }
        };
        if tag == 0xFFFF {
            break;
        } else if tag & 0x80F0 == 0x8010 {
            need(46)?;
            light = Some(f32_at(p, at + 18)).filter(|f| f.is_finite()).unwrap_or(1.0);
            (part, alt) = (p[at + 15] & 0xf, u16_at(p, at + 30) != 0);
            face |= (1..=4).contains(&part);
            at += 46;
        } else if tag & 0x80F0 == 0x8000 {
            need(18)?;
            texture = name_at(p, at + 2, 16);
            at += 18;
        } else if tag == 0x5453 {
            need(4 + 30 + n.saturating_sub(1) * 10)?;
            let first = tri(at + 4);
            let mut strip = first.to_vec();
            for k in 0..n.saturating_sub(1) {
                strip.push(corner(at + 34 + k * 10));
            }
            let mut tris = Vec::new();
            for i in 0..strip.len().saturating_sub(2) {
                let (a, b, c) = (strip[i], strip[i + 1], strip[i + 2]);
                if a.vertex == b.vertex || b.vertex == c.vertex || a.vertex == c.vertex {
                    continue;
                }
                tris.push(if i % 2 == 0 { [a, b, c] } else { [b, a, c] });
            }
            groups.push(Group { texture: texture.clone(), triangles: tris, light, part });
            alts.push(alt);
            at += 4 + 30 + n.saturating_sub(1) * 10;
        } else if tag == 0x0054 {
            need(4 + n * 30)?;
            groups.push(Group {
                texture: texture.clone(),
                triangles: (0..n).map(|k| tri(at + 4 + k * 30)).collect(),
                light,
                part,
            });
            alts.push(alt);
            at += 4 + n * 30;
        } else if tag == 0x4353 {
            at += n * 2 + 12;
        } else if tag == 0x0043 {
            at += n * 10 + 4;
        } else {
            bail!("mesh {name}: unknown poly record {tag:#06x} at {at:#x}");
        }
    }
    if face {
        for (g, _) in groups.iter_mut().zip(&alts).filter(|(_, a)| **a) {
            g.part = 8;
        }
    }
    Ok(groups)
}

/// A keyed channel: either one value or one per frame.
#[derive(Clone, Debug)]
pub enum Channel {
    Const(f32),
    Keys(Vec<f32>),
}

impl Channel {
    /// The keys either side of `frame` and the fraction between them (a constant twice, fraction 0).
    fn pair(&self, frame: f32) -> (f32, f32, f32) {
        match self {
            Channel::Const(v) => (*v, *v, 0.0),
            Channel::Keys(k) => {
                let last = k.len() - 1;
                let f = frame.clamp(0.0, last as f32);
                let i = (f as usize).min(last);
                let j = (i + 1).min(last);
                (k[i], k[j], f - i as f32)
            }
        }
    }

    fn at(&self, frame: f32) -> f32 {
        let (a, b, s) = self.pair(frame);
        a + (b - a) * s
    }
}

#[derive(Clone, Debug)]
pub struct Track {
    pub bone: usize,
    /// x y z w
    pub rot: [Channel; 4],
    pub trans: [Channel; 3],
    pub scale: [Channel; 3],
}

#[derive(Clone, Debug)]
pub struct Animation {
    pub name: String,
    /// The frame count as the game plays it: the keys less one (FUN_10018900), the last key closing the cycle.
    pub frames: u16,
    pub speed: f32,
    /// Shared: every look of a race clones its race's motions (`race_file`).
    pub tracks: std::sync::Arc<[Track]>,
    /// Bones whose track has rot index bit 31 in a region 1..6 chunk: the chunk names the bone but keys nothing for
    /// it. Alone it leaves the bone to a lower region (FUN_10019b30); over an older entry of its region that
    /// wrote the bone it blends it back to the rest pose by its weight (FUN_10019ee0, regions 1..4).
    pub unkeyed: std::sync::Arc<[u16]>,
}

impl Track {
    pub fn sample(&self, frame: f32) -> (Quat, Vec3, Vec3) {
        // FUN_10032400: the next key is negated when the dot is negative, then lerped (keys flip sign freely).
        let k = self.rot.each_ref().map(|c| c.pair(frame));
        let f = k.iter().fold(0f32, |m, p| m.max(p.2));
        let (a, b) = (glam::Vec4::from(k.map(|p| p.0)), glam::Vec4::from(k.map(|p| p.1)));
        let b = if a.dot(b) < 0.0 { -b } else { b };
        let t = [0, 1, 2].map(|i| self.trans[i].at(frame));
        let s = [0, 1, 2].map(|i| self.scale[i].at(frame));
        (Quat::from_vec4(a.lerp(b, f)).normalize(), Vec3::from(t), Vec3::from(s))
    }
}

/// 10-byte header (u8 ver, u8 converted, u16 tracks, u16 keys, f32 speed), 84-byte tracks:
/// i32 bone, then rot xyzw, trans xyz, scale xyz as (i32 index, f32 value) blocks. A nonzero
/// index points at `keys` floats at 10 + 4 * index. Rot index bit 31 (FUN_10019b30): in a region 1..6 chunk no track
/// (the bone is left for another region or layer); in a region 0 chunk the flag is masked off and the track still
/// writes the bone, its constants (identity, zero) included.
/// FUN_10018900 turns the key count into the frame count (one less) while the converted byte is 0 (every file).
pub fn parse_animation(name: String, d: &[u8]) -> Result<Animation> {
    if d.len() < 10 {
        bail!("animation {name}: too short");
    }
    let (count, keys, speed) = (u16_at(d, 2) as usize, u16_at(d, 4), f32_at(d, 6));
    if 10 + count * 84 > d.len() || keys == 0 {
        bail!("animation {name}: {count} tracks / {keys} keys do not fit");
    }
    let frames = if d[1] == 0 { keys - 1 } else { keys };
    let legs = name.as_bytes().get(3) == Some(&b'0');
    let mut tracks = Vec::with_capacity(count);
    let mut unkeyed = Vec::new();
    for t in 0..count {
        let o = 10 + t * 84;
        let channels = |idx_at: usize, val_at: usize, n: usize| -> Result<Vec<Channel>> {
            (0..n)
                .map(|i| {
                    let raw = i32_at(d, idx_at + i * 4);
                    let idx = if legs { raw & 0x7fff_ffff } else { raw };
                    if idx <= 0 {
                        return Ok(Channel::Const(f32_at(d, val_at + i * 4)));
                    }
                    let at = 10 + idx as usize * 4;
                    if at + keys as usize * 4 > d.len() {
                        bail!("animation {name}: keys out of range");
                    }
                    Ok(Channel::Keys((0..keys as usize).map(|k| f32_at(d, at + k * 4)).collect()))
                })
                .collect()
        };
        if i32_at(d, o + 4) < 0 && !legs {
            unkeyed.extend(u16::try_from(i32_at(d, o)).ok());
            continue;
        }
        let rot: [Channel; 4] = channels(o + 4, o + 20, 4)?.try_into().unwrap();
        let trans: [Channel; 3] = channels(o + 36, o + 48, 3)?.try_into().unwrap();
        let scale: [Channel; 3] = channels(o + 60, o + 72, 3)?.try_into().unwrap();
        tracks.push(Track { bone: i32_at(d, o) as usize, rot, trans, scale });
    }
    Ok(Animation { name, frames, speed, tracks: tracks.into(), unkeyed: unkeyed.into() })
}

/// Bone 0's translation (rest + motion) through RotY(3 pi / 2) as FUN_10033800 does: (x, y, z) -> (-z, y, x).
pub fn root_turn(t: Vec3) -> Vec3 {
    Vec3::new(-t.z, t.y, t.x)
}

/// A posed bone: model-space rotation and translation, and the scale accumulated down the chain, which its
/// vertices and points take in the bone's frame (FUN_100339b0 pass 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoneXf {
    pub q: Quat,
    pub t: Vec3,
    pub s: Vec3,
}

impl BoneXf {
    pub const IDENTITY: Self = Self { q: Quat::IDENTITY, t: Vec3::ZERO, s: Vec3::ONE };

    /// A point given in the bone's frame, in model space.
    pub fn at(&self, off: Vec3) -> Vec3 {
        self.t + self.q * (self.s * off)
    }
}

/// Model-space bone transforms for a pose (FUN_10033800, FUN_100339b0): a child's translation is scaled by its
/// parent's accumulated scale, in the parent's frame.
pub fn pose(skel: &Skeleton, anims: &[(&Animation, f32)]) -> Vec<BoneXf> {
    pose_held(skel, anims, &[])
}

/// `pose` with drawn weapons held (FUN_10029320 / FUN_100339b0 pass 1): each (carry, grip) pair's carry bone takes
/// the grip bone's rotation and translation, and the carry bone's descendants chain from it.
pub fn pose_held(skel: &Skeleton, anims: &[(&Animation, f32)], grips: &[(u16, u16)]) -> Vec<BoneXf> {
    let mut local: Vec<(Quat, Vec3, Vec3)> = skel.bones.iter().map(|b| (b.rot, b.pos, Vec3::ONE)).collect();
    for (anim, frame) in anims {
        for t in anim.tracks.iter() {
            let Some(b) = skel.bones.get(t.bone) else { continue };
            let (r, tr, s) = t.sample(*frame);
            // Verified visually: r * rest poses correctly (rest * r folds the torso); translation adds
            // unrotated (shield bone 87 lands on the forearm only that way).
            local[t.bone] = (r * b.rot, b.pos + tr, s);
        }
    }
    chain_held(skel, local, grips)
}

/// One queued motion chunk as the poser takes it (motionq::Layer with its animation): `start` opens a region, `over`
/// is 0 for the body regions and 1 / 2 for the overlay regions 5 / 6.
#[derive(Clone, Copy)]
pub struct PoseLayer<'a> {
    pub anim: &'a Animation,
    pub frame: f32,
    pub weight: f32,
    pub start: bool,
    pub over: u8,
}

/// FUN_10033220 and the linear blends beside it (FUN_10019ee0): the rotation goes straight toward the nearer of
/// q and -q, translation and scale linearly.
fn mix(a: (Quat, Vec3, Vec3), b: (Quat, Vec3, Vec3), w: f32) -> (Quat, Vec3, Vec3) {
    let q = if a.0.dot(b.0) < 0.0 { -b.0 } else { b.0 };
    ((a.0 * (1.0 - w) + q * w).normalize(), a.1.lerp(b.1, w), a.2.lerp(b.2, w))
}

/// The pose of a model's motion queues (FUN_1001a420): `layers` in motionq::Queues::layers order. In a body region
/// the first chunk to key a bone sets it and the later ones blend over by their weights; a bone a region wrote is
/// closed to the regions after it. An overlay region is posed apart and blended over the body by its weight
/// (`over`, regions 5 and 6).
pub fn pose_layers(skel: &Skeleton, layers: &[PoseLayer], over: [f32; 2], grips: &[(u16, u16)]) -> Vec<BoneXf> {
    let n = skel.bones.len();
    let rest = |b: usize| (skel.bones[b].rot, skel.bones[b].pos, Vec3::ONE);
    let mut local: Vec<(Quat, Vec3, Vec3)> = (0..n).map(rest).collect();
    let mut taken = vec![false; n];
    let mut k = 0;
    while k < layers.len() {
        let end = layers[k + 1..].iter().position(|l| l.start).map_or(layers.len(), |p| k + 1 + p);
        let group = &layers[k..end];
        let kind = group[0].over;
        let mut wrote: Vec<Option<(Quat, Vec3, Vec3)>> = vec![None; n];
        for l in group {
            for t in l.anim.tracks.iter() {
                if t.bone >= n || (kind == 0 && taken[t.bone]) {
                    continue;
                }
                let b = &skel.bones[t.bone];
                let (r, tr, s) = t.sample(l.frame);
                let v = (r * b.rot, b.pos + tr, s);
                wrote[t.bone] = Some(match wrote[t.bone] {
                    Some(old) => mix(old, v, l.weight),
                    None => v,
                });
            }
            if kind == 0 {
                for &b in l.anim.unkeyed.iter() {
                    let b = b as usize;
                    if b < n
                        && !taken[b]
                        && let Some(old) = wrote[b]
                    {
                        wrote[b] = Some(mix(old, rest(b), l.weight));
                    }
                }
            }
        }
        for (b, w) in wrote.into_iter().enumerate() {
            let Some(w) = w else { continue };
            if kind == 0 {
                local[b] = w;
                taken[b] = true;
            } else {
                local[b] = mix(local[b], w, over[kind as usize - 1]);
            }
        }
        k = end;
    }
    chain_held(skel, local, grips)
}

/// Model-space transforms from the bones' locals, drawn weapons held (see `pose_held`).
fn chain_held(skel: &Skeleton, mut local: Vec<(Quat, Vec3, Vec3)>, grips: &[(u16, u16)]) -> Vec<BoneXf> {
    let n = skel.bones.len();
    let grips: Vec<(usize, usize)> =
        grips.iter().map(|&(c, g)| (c as usize, g as usize)).filter(|&(c, g)| c > 0 && c < n && g < n).collect();
    // Pass 0's set-up: the grip's local scale takes the carry's; the carry's subtree waits for pass 1.
    let mut held = vec![false; n];
    for &(c, g) in &grips {
        let s = local[c].2;
        local[g].2 *= s;
    }
    let chain = |world: &[BoneXf], i: usize| -> BoneXf {
        let (r, t, s) = local[i];
        let p = world[skel.bones[i].parent];
        BoneXf { q: p.q * r, t: p.t + p.q * (p.s * t), s: p.s * s }
    };
    let mut world: Vec<BoneXf> = Vec::with_capacity(n);
    for i in 0..n {
        if i == 0 {
            let (r, t, s) = local[0];
            world.push(BoneXf { q: r, t: root_turn(t), s });
            continue;
        }
        let parent = skel.bones[i].parent;
        held[i] = held[parent] || grips.iter().any(|&(c, _)| c == parent);
        world.push(if held[i] { BoneXf::IDENTITY } else { chain(&world, i) });
    }
    // Pass 1: the carry bone on the grip (its scale kept), then its subtree in order.
    for &(c, g) in &grips {
        world[c] = BoneXf { q: world[g].q, t: world[g].t, s: world[c].s };
    }
    for i in 1..n {
        if held[i] {
            world[i] = chain(&world, i);
        }
    }
    world
}

/// Skinned position and normal per vertex (positions come pre-weighted; normals turn only).
pub fn skin(part: &MeshPart, world: &[BoneXf]) -> Vec<(Vec3, Vec3)> {
    part.vertices
        .iter()
        .map(|inf| {
            let (mut p, mut n) = (Vec3::ZERO, Vec3::ZERO);
            for i in inf {
                let b = world.get(i.bone).copied().unwrap_or(BoneXf::IDENTITY);
                p += b.q * (b.s * i.pos) + b.t * i.weight;
                n += b.q * i.normal;
            }
            (p, n.normalize_or_zero())
        })
        .collect()
}

/// Everything parsed from one DAT that matters for a character.
#[derive(Clone, Default)]
pub struct CharFile {
    pub skeleton: Option<Skeleton>,
    pub parts: Vec<MeshPart>,
    pub textures: Vec<Texture>,
    pub animations: Vec<Animation>,
    /// Payload of the 0x45 "info" chunk: per-part motion selectors, 0xFF = unset.
    pub info: Option<[u8; 16]>,
    /// A mount file's 0x45 "moun" chunk (FUN_100cf210): rider yaw offsets and riding variants by race.
    pub moun: Option<[u8; 16]>,
    /// Type-0x07 schedulers (name, data): attack, damage and death scripts (dat::sched).
    pub schedulers: Vec<(String, Vec<u8>)>,
    pub warnings: Vec<String>,
}

pub fn load_file(file: &[u8]) -> Result<CharFile> {
    let mut out = CharFile::default();
    for c in chunks(file)? {
        let result = match c.kind {
            0x29 => parse_skeleton(c.name(), c.data).map(|s| out.skeleton = Some(s)),
            0x2A => parse_mesh(&c.name(), c.data).map(|p| out.parts.extend(p)),
            0x2B => parse_animation(c.name(), c.data).map(|a| out.animations.push(a)),
            0x20 => parse_img(c.data).map(|t| out.textures.push(t)),
            0x07 => {
                out.schedulers.push((c.name(), c.data.to_vec()));
                Ok(())
            }
            0x45 if c.data.len() >= 16 && c.name() == "moun" => {
                out.moun = c.data[..16].try_into().ok();
                Ok(())
            }
            0x45 if c.data.len() >= 16 && out.info.is_none() => {
                out.info = c.data[..16].try_into().ok();
                Ok(())
            }
            _ => Ok(()),
        };
        if let Err(e) = result {
            out.warnings.push(format!("chunk {} at {:#x}: {e}", c.name(), c.offset));
        }
    }
    Ok(out)
}

/// Model ids as the lobby sends them (GrapIDTbl without the slot nibble); face 0..15 = 1A..8B.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub race: u8,
    pub face: u16,
    pub head: u16,
    pub body: u16,
    pub hands: u16,
    pub legs: u16,
    pub feet: u16,
    pub main: u16,
    pub sub: u16,
    /// The range slot (GrapIDTbl[8]): its file's info byte 0xe is the ranged class (actor +0x886).
    pub range: u16,
}

/// Skeleton + leg motions per race 1..8 (FFXiMain .data 0x10353b70, u16 by race 0..36).
const SKELETON: [u32; 8] = [7072, 10248, 13424, 16600, 19776, 19776, 23176, 26352];

/// NPC-only races from the same tables: 29..31 children (skeleton file carries the motions),
/// 32..36 chocobos. Slots face..feet only; one range each (count 0 = slot unused).
#[rustfmt::skip]
const NPC_RACES: [(u8, u32, [(u32, u32); 6]); 8] = [
    (29, 30696, [(30376, 64), (30568, 64), (30312, 64), (30504, 64), (30632, 64), (30440, 64)]),
    (30, 29912, [(29592, 64), (29784, 64), (29528, 64), (29720, 64), (29848, 64), (29656, 64)]),
    (31, 30304, [(29984, 64), (30176, 64), (29920, 64), (30112, 64), (30240, 64), (30048, 64)]),
    (32, 55295, [(0, 0), (55313, 8), (55297, 8), (55321, 4), (55325, 4), (55305, 8)]),
    (33, 55329, [(0, 0), (55347, 8), (55331, 8), (55355, 4), (55359, 4), (55339, 8)]),
    (34, 55363, [(0, 0), (55381, 8), (55365, 8), (55389, 4), (55393, 4), (55373, 8)]),
    (35, 55397, [(0, 0), (55415, 8), (55399, 8), (55423, 4), (55427, 4), (55407, 8)]),
    (36, 55431, [(0, 0), (55449, 8), (55433, 8), (55457, 4), (55461, 4), (55441, 8)]),
];

/// Race 0 uses the Hume male tables (as the client does).
fn pc_race(race: u8) -> Option<usize> {
    match race {
        0 => Some(0),
        1..=8 => Some(race as usize - 1),
        _ => None,
    }
}

pub fn skeleton_file(race: u8) -> Option<u32> {
    match pc_race(race) {
        Some(r) => Some(SKELETON[r]),
        None => NPC_RACES.iter().find(|n| n.0 == race).map(|n| n.1),
    }
}

pub const SLOTS: [&str; 9] = ["face", "head", "body", "hands", "legs", "feet", "main", "sub", "range"];

/// Per race 1..8, per slot (face head body hands legs feet main sub range): up to six
/// (first file id, count) ranges that model ids walk in order. From FFXiMain .data: pointer per
/// race at 0x1035f378 (retail 30261006_0; 0x10353ad8 in 2019), 9 x 48-byte records; read by the PC model
/// loader FUN_100d2f60 (FUN_100d0ef0 in 2019).
#[rustfmt::skip]
const SLOT_RANGES: [[[(u32, u32); 6]; 9]; 8] = [
    [
        [(7080, 32), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
        [(7112, 256), (63323, 48), (63371, 16), (71247, 256), (98787, 32), (102961, 64)],
        [(7368, 256), (63387, 48), (63435, 16), (71503, 256), (98819, 32), (103025, 64)],
        [(7624, 256), (63451, 48), (63499, 16), (71759, 256), (98851, 32), (103089, 64)],
        [(7880, 256), (63515, 48), (63563, 16), (72015, 256), (98883, 32), (103153, 64)],
        [(8136, 256), (63579, 48), (63627, 16), (72271, 256), (98915, 32), (103217, 64)],
        [(8392, 512), (63643, 128), (0, 0), (72527, 256), (107301, 300), (0, 64)],
        [(41199, 512), (66459, 128), (0, 0), (81999, 256), (105201, 300), (0, 64)],
        [(9416, 256), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
    ],
    [
        [(10256, 32), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
        [(10288, 256), (63771, 48), (63819, 16), (72783, 256), (98947, 32), (103281, 64)],
        [(10544, 256), (63835, 48), (63883, 16), (73039, 256), (98979, 32), (103345, 64)],
        [(10800, 256), (63899, 48), (63947, 16), (73295, 256), (99011, 32), (103409, 64)],
        [(11056, 256), (63963, 48), (64011, 16), (73551, 256), (99043, 32), (103473, 64)],
        [(11312, 256), (64027, 48), (64075, 16), (73807, 256), (99075, 32), (103537, 64)],
        [(11568, 512), (64091, 128), (0, 0), (74063, 256), (107601, 300), (0, 64)],
        [(42479, 512), (66587, 128), (0, 0), (82255, 256), (105501, 300), (0, 64)],
        [(12592, 256), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
    ],
    [
        [(13432, 32), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
        [(13464, 256), (64219, 48), (64267, 16), (74319, 256), (99107, 32), (103601, 64)],
        [(13720, 256), (64283, 48), (64331, 16), (74575, 256), (99139, 32), (103665, 64)],
        [(13976, 256), (64347, 48), (64395, 16), (74831, 256), (99171, 32), (103729, 64)],
        [(14232, 256), (64411, 48), (64459, 16), (75087, 256), (99203, 32), (103793, 64)],
        [(14488, 256), (64475, 48), (64523, 16), (75343, 256), (99235, 32), (103857, 64)],
        [(14744, 512), (64539, 128), (0, 0), (75599, 256), (107901, 300), (0, 64)],
        [(43759, 512), (66715, 128), (0, 0), (82511, 256), (105801, 300), (0, 64)],
        [(15768, 256), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
    ],
    [
        [(16608, 32), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
        [(16640, 256), (64667, 48), (64715, 16), (75855, 256), (99267, 32), (103921, 64)],
        [(16896, 256), (64731, 48), (64779, 16), (76111, 256), (99299, 32), (103985, 64)],
        [(17152, 256), (64795, 48), (64843, 16), (76367, 256), (99331, 32), (104049, 64)],
        [(17408, 256), (64859, 48), (64907, 16), (76623, 256), (99363, 32), (104113, 64)],
        [(17664, 256), (64923, 48), (64971, 16), (76879, 256), (99395, 32), (104177, 64)],
        [(17920, 512), (64987, 128), (0, 0), (77135, 256), (108201, 300), (0, 64)],
        [(45039, 512), (66843, 128), (0, 0), (82767, 256), (106101, 300), (0, 64)],
        [(18944, 256), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
    ],
    [
        [(19784, 32), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
        [(19816, 256), (65115, 48), (65163, 16), (77391, 256), (99427, 32), (104241, 64)],
        [(20072, 256), (65179, 48), (65227, 16), (77647, 256), (99459, 32), (104305, 64)],
        [(20328, 256), (65243, 48), (65291, 16), (77903, 256), (99491, 32), (104369, 64)],
        [(20584, 256), (65307, 48), (65355, 16), (78159, 256), (99523, 32), (104433, 64)],
        [(20840, 256), (65371, 48), (65419, 16), (78415, 256), (99555, 32), (104497, 64)],
        [(21096, 512), (65435, 128), (0, 0), (78671, 256), (108501, 300), (0, 64)],
        [(46319, 512), (66971, 128), (0, 0), (83023, 256), (106401, 300), (0, 64)],
        [(22120, 256), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
    ],
    [
        [(22952, 32), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
        [(19816, 256), (65115, 48), (65171, 16), (77391, 256), (99443, 32), (104241, 64)],
        [(20072, 256), (65179, 48), (65235, 16), (77647, 256), (99475, 32), (104305, 64)],
        [(20328, 256), (65243, 48), (65299, 16), (77903, 256), (99507, 32), (104369, 64)],
        [(20584, 256), (65307, 48), (65363, 16), (78159, 256), (99539, 32), (104433, 64)],
        [(20840, 256), (65371, 48), (65427, 16), (78415, 256), (99571, 32), (104497, 64)],
        [(21096, 512), (65435, 128), (0, 0), (78671, 256), (108501, 300), (0, 64)],
        [(46319, 512), (66971, 128), (0, 0), (83023, 256), (106401, 300), (0, 64)],
        [(22120, 256), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
    ],
    [
        [(23184, 32), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
        [(23216, 256), (65563, 48), (65611, 16), (78927, 256), (99587, 32), (104561, 64)],
        [(23472, 256), (65627, 48), (65675, 16), (79183, 256), (99619, 32), (104625, 64)],
        [(23728, 256), (65691, 48), (65739, 16), (79439, 256), (99651, 32), (104689, 64)],
        [(23984, 256), (65755, 48), (65803, 16), (79695, 256), (99683, 32), (104753, 64)],
        [(24240, 256), (65819, 48), (65867, 16), (79951, 256), (99715, 32), (104817, 64)],
        [(24496, 512), (65883, 128), (0, 0), (80207, 256), (108801, 300), (0, 64)],
        [(47599, 512), (67099, 128), (0, 0), (83279, 256), (106701, 300), (0, 64)],
        [(25520, 256), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
    ],
    [
        [(26360, 32), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
        [(26392, 256), (66011, 48), (66059, 16), (80463, 256), (99747, 32), (104881, 64)],
        [(26648, 256), (66075, 48), (66123, 16), (80719, 256), (99779, 32), (104945, 64)],
        [(26904, 256), (66139, 48), (66187, 16), (80975, 256), (99811, 32), (105009, 64)],
        [(27160, 256), (66203, 48), (66251, 16), (81231, 256), (99843, 32), (105073, 64)],
        [(27416, 256), (66267, 48), (66315, 16), (81487, 256), (99875, 32), (105137, 64)],
        [(27672, 512), (66331, 128), (0, 0), (81743, 256), (109101, 300), (0, 64)],
        [(48879, 512), (67227, 128), (0, 0), (83535, 256), (107001, 300), (0, 64)],
        [(28696, 256), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)],
    ],
];

/// Timeless XI (owner 2026-12-09: "Retail" in Create Character, every style): a face id with this bit is the race's
/// stock face from the install's own file, not the HD face the face patch (timeless-tools Custom_Faces) points the
/// face file id at. Client side only: the server keeps the face without the bit (client/timeless/looks.rs `retail`).
pub const RETAIL_FACE: u16 = 0x4000;
/// Per race 1..8: the stock FTABLE entry (ROM dir << 7 | file) of face 0 before the face patch pointed the face files
/// at ROM\450 and ROM\451 (Custom_Faces/client/patches*.json "old"); faces 0..15 follow on in order.
const STOCK_FACE: [u16; 8] = [3543, 4159, 4772, 5385, 5986, 6583, 6622, 7232];

/// The install's own (stock, retail) file of a player race's face 0..15: ROM dir and file.
pub fn stock_face(race: u8, face: u16) -> Option<(u16, u16)> {
    let r = pc_race(race)?;
    let face = face & !RETAIL_FACE;
    (face <= 15).then(|| {
        let e = STOCK_FACE[r] + face;
        (e >> 7, e & 0x7F)
    })
}


// The HD heads use the original face UV islands. Keep a small, read-only
// reference to each local palette for the hair compositor. Load outside
// the slider path, once per A/B pair. No model or texture replacement.
type FaceGuide = std::sync::OnceLock<Option<Box<[u8]>>>;
static FACE_GUIDES: [FaceGuide; 8*16] = [const { std::sync::OnceLock::new() }; 8*16];

fn face_guide_slot(race:u8,face:u16) -> Option<&'static FaceGuide> {
    if !(1..=8).contains(&race) || face>=16 { return None; }
    FACE_GUIDES.get((race as usize-1)*16+face as usize)
}


// On the larger atlases, the original layout occupies just one quadrant.
// Locate moved sections using corresponding UV triangles before the HD
// mesh is subdivided. Never change vertex, joint, or material data here.
fn guide_layout(hd:&[MeshPart],stock:&[MeshPart],src:&[u8],side:usize)->Box<[u8]> {
    let mut dst=vec![0u8;side*side*4];
    for i in 0..side*side {
        let j=(i/side%128)*128+(i%side)%128;
        dst[4*i..4*i+4].copy_from_slice(&src[4*j..4*j+4]);
    }
    for (a,b) in hd.iter().zip(stock) {
        if a.mirrored || a.vertices.len()!=b.vertices.len() {continue;}
        let tria=a.groups.iter().flat_map(|g|g.triangles.iter());
        let trib=b.groups.iter().flat_map(|g|g.triangles.iter());
        for (t,r) in tria.zip(trib) {
            if !t.iter().zip(r).all(|(u,v)|u.vertex==v.vertex) {continue;}
            let p=t.map(|v| v.uv.map(|c|c*side as f32));
            let q=r.map(|v| v.uv.map(|c|c*128.));
            if p.iter().zip(q).all(|(u,v)| (0..2).all(|k|(u[k].rem_euclid(128.)-v[k]).abs()<2.5)) {continue;}
            let [[x0,y0],[x1,y1],[x2,y2]]=p;
            let det=(x1-x0)*(y2-y0)-(x2-x0)*(y1-y0);
            if !det.is_finite() || det.abs()<0.005 {continue;}
            let extent=|a:f32,b:f32,c:f32| {
                let first=(a.min(b).min(c).floor() as usize).saturating_sub(1);
                let end=(a.max(b).max(c).ceil() as usize).saturating_add(1).min(side);
                first..end
            };
            for y in extent(y0,y1,y2) {
                for x in extent(x0,x1,x2) {
                    let dx=x as f32+0.5-x0;
                    let dy=y as f32+0.5-y0;
                    let u=(dx*(y2-y0)-dy*(x2-x0))/det;
                    let v=(dy*(x1-x0)-dx*(y1-y0))/det;
                    if u< -0.023 || v< -0.023 || u+v>1.023 {continue;}
                    let sample=|k:usize| ((1.-u-v)*q[0][k]+u*q[1][k]+v*q[2][k]-0.5).clamp(0.,127.);
                    let (s,t)=(sample(0),sample(1));
                    let (i,j)=(s as usize,t as usize);
                    let px=|x:usize,y:usize,k:usize|src[4*(128*y.min(127)+x.min(127))+k] as f32;
                    for k in 0..4 {
                        let row=|v:usize| px(i,v,k)+s.fract()*(px(i+1,v,k)-px(i,v,k));
                        dst[4*(y*side+x)+k]=(row(j)+t.fract()*(row(j+1)-row(j))).round() as u8;
                    }
                }
            }
        }
    }
    dst.into_boxed_slice()
}


fn cache_face_guides(index:&DatIndex,race:u8,face:u16,model:&CharFile) {
    let Some(t)=model.textures.iter().find(|t|t.width==t.height && matches!(t.width,1024|2048)) else {return;};
    let side=t.width as usize/8;
    if face>=16 {return;}
    for id in [face & !1, face | 1] {
        let Some(slot)=face_guide_slot(race,id) else {return;};
        slot.get_or_init(|| {
            let (dir,n)=stock_face(race,id)?;
            let data=index.read_rom1(dir,n).ok()?;
            let chunk=chunks(&data).ok()?.into_iter().find(|p| p.kind==0x20)?;
            let img=parse_img(chunk.data).ok()?;
            if img.width!=128 || img.height!=128 || img.rgba().len()!=128*128*4 {return None;}
            // A smaller moved island sits over the headband on Mithra 6.
            // On 8 the two temple locks replace painted skin. They must
            // stay on the HD brush, not project the original skin onto hair.
            // The first four Galka B files rearrange the mane islands,
            // especially the cap, nape, and underside of the side points.
            // Reproject B onto the canonical HD chart by corner identity.
            if side==256 || (race==7 && id/2==5) || (race==8 && matches!(id,1|3|5|7)) {
                let donor=load_file(&data).ok()?;
                return Some(guide_layout(&model.parts,&donor.parts,img.rgba(),side));
            }
            Some(img.rgba().to_vec().into_boxed_slice())
        });
    }
}

pub(crate) fn face_guide(race:u8,face:u16) -> Option<&'static [u8]> {
    face_guide_slot(race,face)?.get()?.as_deref()
}


/// File id of a model id in a slot, or None past the last range.
pub fn part_file(race: u8, slot: usize, id: u16) -> Option<u32> {
    let Some(r) = pc_race(race) else {
        let &(base, count) = NPC_RACES.iter().find(|n| n.0 == race)?.2.get(slot)?;
        return (base != 0 && (id as u32) < count).then_some(base + id as u32);
    };
    let ranges = SLOT_RANGES[r].get(slot)?;
    let mut id = id as u32;
    for &(base, count) in ranges {
        if id < count {
            return (base != 0).then_some(base + id);
        }
        id -= count;
    }
    None
}

/// File ids for a look: skeleton file first, then (slot, model id, file id) per part.
pub fn file_ids(look: &Look) -> Result<(u32, Vec<(&'static str, u16, u32)>)> {
    let Some(skel) = skeleton_file(look.race) else { bail!("race {} has no model tables (0..8, 29..36)", look.race) };
    let npc = pc_race(look.race).is_none();
    let ids =
        [look.face & !RETAIL_FACE, look.head, look.body, look.hands, look.legs, look.feet, look.main, look.sub, look.range];
    let mut parts = Vec::new();
    for (slot, &id) in ids.iter().enumerate() {
        // Weapon id 0 is an empty dummy mesh; skip it rather than draw it. The range slot always loads, id 0 too
        // (retail loads all nine; its class byte drives songs). NPC races stop after feet (FUN_100d0ef0), and
        // chocobos have no face slot.
        if (matches!(slot, 6 | 7) && id == 0) || (npc && (slot >= 6 || (slot == 0 && look.race >= 32))) {
            continue;
        }
        match part_file(look.race, slot, id) {
            Some(f) => parts.push((SLOTS[slot], id, f)),
            None => bail!("{} model id {id} is outside the race {} table", SLOTS[slot], look.race),
        }
    }
    Ok((skel, parts))
}

/// A mount file's riding data (FUN_100cf210 into the actor's info block +0x878: `moun` at +0x14, info[15] / [14] at
/// +0x24 / +0x25).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MountInfo {
    pub moun: [u8; 16],
    pub rate: u8,
    pub cam: u8,
}

impl MountInfo {
    /// DAT_1032a410: the race's column (Hume M, Hume F, Elvaan M, Elvaan F, Taru M, Taru F, Mithra, Galka).
    fn column(race: u8) -> Option<usize> {
        [0, 0, 1, 2, 3, 4, 5, 6, 7].get(race as usize).copied()
    }

    /// FUN_100222b0: the rider's yaw offset, radians (unsigned units of 2 pi / 255.5; 0xff none).
    pub fn yaw(&self, race: u8) -> f32 {
        match Self::column(race).map(|i| self.moun[i]) {
            Some(b) if b != 0xff => b as f32 * 0.024_591_723,
            _ => 0.0,
        }
    }

    /// FUN_10022340: the riding variant digit replacing the first letter of the rider's motions (0 none).
    pub fn variant(&self, race: u8) -> u8 {
        match Self::column(race).map(|i| self.moun[8 + i]) {
            Some(b) if b != 0xff => b,
            _ => 0,
        }
    }

    /// FUN_10022380: the animal's motion rate (info[15] / 100).
    pub fn rate(&self) -> f32 {
        if self.rate == 0xff { 1.0 } else { self.rate as f32 / 100.0 }
    }

    /// FUN_100223b0: added to the third-person look height (info[14] / 100).
    pub fn cam_add(&self) -> f32 {
        if self.cam == 0xff { 0.0 } else { self.cam as f32 / 100.0 }
    }
}

pub struct Character {
    pub skeleton: Skeleton,
    pub parts: Vec<MeshPart>,
    pub textures: Vec<Texture>,
    pub animations: Vec<Animation>,
    /// 0x45 info bytes 10..13: percent scale per GraphSize 0..3, 0xFF = unset (first file wins).
    pub size_info: [u8; 4],
    /// Stand/battle/walk/run motion names, as set by the model's init scheduler.
    pub motions: crate::motion::MotionNames,
    /// Type-0x07 schedulers of the model files, first file first.
    pub schedulers: Vec<(String, Vec<u8>)>,
    /// The model's files in load order, and the equipment part files face..range (actor vtable +0x1ec searches
    /// these; FUN_100cc440 the motion files, then the model's files).
    pub files: Vec<u32>,
    pub part_files: Vec<u32>,
    /// 0x45 "Cib" bytes 0..2 (FUN_100cd1d0, first file wins; the feet part file overwrites 1 and 2): leg mode
    /// (+0x878), footstep kind (+0x879), shoe (+0x87a); -1 = unset.
    pub cib: [i8; 3],
    /// Actor +0x886: the range file's info byte 0xe (FUN_100d0b50 case 8), else the first file's >= 0 (FUN_100cf210);
    /// -1 none. Ops 0x76 / 0x77 pick `lc` / `ls` + this in two digits (0 sing, 1 wind, 2 string, 3..6 shot, 11 bell).
    pub ranged: i8,
    /// PC looks: what picks the battle and event motion files.
    pub pc: Option<super::motionfile::PcMotion>,
    /// A mount (102705..): its `moun` chunk and info bytes 14 / 15.
    pub mount: Option<MountInfo>,
    /// The `wepN` hide bytes 0 / 1 the model's `init` leaves set (ops 0x75 / 0xa3): seeded on the actor so the first
    /// frames before `init` runs do not show them.
    pub init_hidden: [[bool; 2]; 10],
    /// Drawn weapons' (carry, grip) bones, main then sub (FUN_10029320): bone(point main info[6]) on bone(point 127),
    /// bone(point sub info[6]) on bone(point 126).
    pub grips: [Option<(u16, u16)>; 2],
    /// Timeless XI: the face file's texture (custom looks recolour it, client/timeless/looks.rs).
    pub face_texture: Option<String>,
    pub log: Vec<String>,
    /// The animations as GPU words (`prepare`), else packed when first posed.
    pub packed: Option<std::sync::Arc<super::animpack::Packed>>,
    /// The skinned vertices for the GPU (`prepare`).
    pub skin: Option<std::sync::Arc<crate::render::SkinMesh>>,
}

impl Character {
    /// `init_hidden` as a `wepN` bit mask.
    pub fn init_hidden_mask(&self) -> u16 {
        (0..10).filter(|&n| self.init_hidden[n].iter().any(|&h| h)).fold(0, |m, n| m | 1 << n)
    }

    /// Loader-thread work for a world actor: the packed animations and skinned vertices (mips are made on the GPU).
    /// Skeleton +0x14 bit 0x80 (FUN_100251a0 / FUN_10035330): the bones a loaded mesh weights, and their ancestors.
    pub fn geometry_bones(&self) -> Vec<bool> {
        let mut flags = vec![false; self.skeleton.bones.len()];
        for v in self.parts.iter().flat_map(|p| p.vertices.iter()).flatten() {
            let mut b = v.bone;
            while b < flags.len() && !flags[b] {
                flags[b] = true;
                if b == 0 {
                    break;
                }
                b = self.skeleton.bones[b].parent;
            }
        }
        flags
    }

    pub fn prepare(&mut self) {
        self.packed = Some(super::animpack::shared(super::animpack::pack(&self.animations)));
        self.skin = Some(std::sync::Arc::new(crate::render::SkinMesh::build(self)));
    }

    /// Uniform model scale for the 0x00D/0x00E GraphSize (FUN_100212f0: info[10 + size] / 100, unset = 1).
    pub fn scale(&self, graph_size: u8) -> f32 {
        match self.size_info.get(graph_size as usize) {
            Some(&p) if p != 0xFF => p as f32 / 100.0,
            _ => 1.0,
        }
    }

    /// Drops the groups another of the model's meshes covers (hair under a hat, lower legs in boots). Retail skips
    /// them at draw (FUN_1002dc10); a look change reloads the model, so ours drops them once.
    pub fn hide_covered(&mut self) {
        let hidden = self.parts.iter().fold(0u16, |m, p| m | p.hides);
        if hidden == 0 {
            return;
        }
        for p in &mut self.parts {
            p.groups.retain(|g| hidden & 1 << g.part == 0);
        }
    }

    /// Fills unset size bytes from a file's info chunk; the client copies only bytes not yet set.
    pub fn merge_size_info(&mut self, info: Option<[u8; 16]>) {
        let Some(info) = info else { return };
        for (dst, &src) in self.cib.iter_mut().zip(&info[0..3]) {
            if *dst < 0 {
                *dst = src as i8;
            }
        }
        for (dst, &src) in self.size_info.iter_mut().zip(&info[10..14]) {
            if *dst == 0xFF {
                *dst = src;
            }
        }
        if self.ranged < 0 && info[14] as i8 >= 0 {
            self.ranged = info[14] as i8;
        }
    }

    /// The region chunks of a motion (FUN_100cb500): names sharing the first 3 letters, one per region (the 4th
    /// character), the first of each. "idl0" and "idl" both give idl0 idl1 idl2.
    pub fn find_animations(&self, name: &str) -> Vec<&Animation> {
        let prefix = name.get(..3).unwrap_or(name);
        let mut regions = std::collections::HashSet::new();
        self.animations
            .iter()
            .filter(|a| {
                let n = a.name.trim_end().as_bytes();
                n.len() == 4
                    && n.starts_with(prefix.as_bytes())
                    && (b'0'..=b'6').contains(&n[3])
                    && regions.insert(n[3])
            })
            .collect()
    }
}

/// Info byte as the client's signed char, 0xFF (unset) as 0.
fn selector(info: Option<[u8; 16]>, at: usize) -> u32 {
    info.map_or(0, |i| (i[at] as i8).max(0) as u32)
}

/// A PC race's skeleton or motion file, parsed once and shared by every look of the race. Kept by the file's path
/// (another install, or a DAT mod standing in for it, is another file), not its id.
fn race_file(index: &DatIndex, id: u32) -> Result<std::sync::Arc<CharFile>> {
    use std::sync::{Arc, LazyLock, Mutex};
    static FILES: LazyLock<Mutex<std::collections::HashMap<std::path::PathBuf, Arc<CharFile>>>> =
        LazyLock::new(Default::default);
    let path = index.path(id).with_context(|| format!("file id {id} is not in the index"))?;
    if let Some(f) = FILES.lock().ok().and_then(|m| m.get(&path).cloned()) {
        return Ok(f);
    }
    let f = Arc::new(load_file(&std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?)?);
    if let Ok(mut m) = FILES.lock() {
        m.insert(path, f.clone());
    }
    Ok(f)
}

pub fn load_character(index: &DatIndex, look: &Look) -> Result<Character> {
    let mut ch = load_look(index, look)?;
    ch.hide_covered();
    Ok(ch)
}

fn load_look(index: &DatIndex, look: &Look) -> Result<Character> {
    let (skel_id, part_ids) = file_ids(look)?;
    let base = match pc_race(look.race) {
        Some(_) => race_file(index, skel_id)?.as_ref().clone(),
        None => load_file(&index.read(skel_id)?)?,
    };
    let Some(skeleton) = base.skeleton else { bail!("file {skel_id} has no skeleton") };
    let mut log =
        vec![format!("skeleton {skel_id}: {} bones, {} animations", skeleton.bones.len(), base.animations.len())];
    log.extend(base.warnings);
    let mut ch = Character {
        skeleton,
        parts: base.parts,
        textures: base.textures,
        animations: base.animations,
        size_info: [0xFF; 4],
        motions: Default::default(),
        schedulers: base.schedulers,
        pc: None,
        mount: None,
        log,
        packed: None,
        skin: None,
        files: vec![skel_id],
        part_files: Vec::new(),
        cib: [-1; 3],
        ranged: -1,
        init_hidden: Default::default(),
        grips: [None; 2],
        face_texture: None,
    };
    ch.merge_size_info(base.info);
    let (mut body_info, mut sub_info, mut main_info) = (None, None, None);
    for (slot, model, id) in part_ids {
        // Timeless XI: a retail face reads the install's own face file, past the HD face patch and the mods.
        let bytes = match (slot, stock_face(look.race, look.face)) {
            ("face", Some((dir, file))) if look.face & RETAIL_FACE != 0 => index.read_rom1(dir, file).or_else(|_| index.read(id)),
            _ => index.read(id),
        };
        let mut f = match bytes.and_then(|b| load_file(&b)) {
            Ok(f) => f,
            Err(e) => {
                ch.log.push(format!("{slot} {model} -> file {id}: {e}"));
                continue;
            }
        };
        // Only the local Keeper index carries these hand-authored actor faces.
        let keeper_face = slot == "face" && index.local_heads.is_some();
        if keeper_face {
            keeper_faces::prepare(index, look, &ch, &mut f);
        }
        // Galka 1B through 4B have incompatible samples in the HD
        // style masks. Pair the canonical geometry with its own atlas
        // before applying B's colours. Preserve the B texture identifier
        // so simultaneous A and B actors still have independent materials.
        let mut shared_coat = false;
        if !keeper_face && slot == "face" && look.race == 8 && matches!(look.face, 1 | 3 | 5 | 7)
            && std::env::var("TIMELESS_CLASSIC_FACES").as_deref() != Ok("1")
            && let [original] = f.textures.as_slice()
            && original.width >= 512 && original.width == original.height
            && let Some(primary_id) = part_file(8, 0, look.face - 1)
            && let Ok(mut primary) = index.read(primary_id).and_then(|b| load_file(&b))
            && primary.parts.len() == 2
            && let [atlas] = primary.textures.as_mut_slice()
            && atlas.width == 1024 && atlas.height == 1024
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
        // Resolve the atlas first. The shared Galka mesh retains A's
        // UVs even when B is loaded first, so register both guides on A.
        if !keeper_face && slot=="face" && look.face<16 && (1..=8).contains(&look.race)
            && f.textures.iter().any(|t| t.width>=1024 && t.height==t.width)
            && std::env::var("TIMELESS_CLASSIC_FACES").as_deref()!=Ok("1") {
            if look.race!=2 || !matches!(look.face,14|15) || crate::render::hf8_study()==0 {
                cache_face_guides(index,look.race,look.face,&f);
            }
        }
        // The nine extended Mithra shells still use the old ear layout.
        // Transfer just the matching ear corners to the packed HD layout.
        // Require the full patch on both halves before changing either.
        if !keeper_face && slot == "face" && look.race == 7 && (16..=24).contains(&look.face)
            && std::env::var("TIMELESS_CLASSIC_FACES").as_deref() != Ok("1")
            && matches!(f.textures.as_slice(), [tex] if tex.width == 1024 && tex.height == 1024)
            && let Some(id) = part_file(7, 0, [0,2,2,4,6,8,10,12,14][usize::from(look.face - 16)])
            && let Ok(base) = index.read(id).and_then(|bytes| load_file(&bytes))
            && f.parts.len() >= 2 && base.parts.len() == f.parts.len()
            && matches!(base.textures.as_slice(), [tex] if tex.width == 1024 && tex.height == 1024)
        {
            let mut changes = Vec::new();
            for (part, reference) in f.parts.iter().zip(&base.parts).take(2) {
                let mut edits = Vec::new();
                for (i, tri) in part.groups.iter().flat_map(|g| &g.triangles).enumerate() {
                    if !tri.iter().all(|v| v.uv[0] >= 0.5 && v.uv[1] < 0.16) { continue; }
                    if let Some(src) = reference.groups.iter().flat_map(|g| &g.triangles).find(|other|
                        other.iter().zip(tri).all(|(a,b)| a.vertex == b.vertex && a.uv[0] >= 0.5 && a.uv[1] < 0.16)
                    ) && src.iter().zip(tri).any(|(a,b)| a.uv != b.uv) {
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
                        for (corner, uv) in tris[i].iter_mut().zip(coords) { corner.uv = uv; }
                    }
                }
            }
        }
        ch.log.push(format!(
            "{slot} {model} -> file {id}: {} mesh copies, {} textures",
            f.parts.len(),
            f.textures.len()
        ));
        ch.log.extend(f.warnings.into_iter().map(|w| format!("{slot} {id}: {w}")));
        match slot {
            "body" => body_info = f.info,
            "sub" => sub_info = f.info,
            "feet" => {
                if let Some(i) = f.info {
                    ch.cib[1] = i[1] as i8;
                    ch.cib[2] = i[2] as i8;
                }
            }
            "range" => ch.ranged = f.info.map_or(-1, |i| i[14] as i8),
            _ => {}
        }
        ch.merge_size_info(f.info);
        // The range mesh (wep2) starts hidden, as `init`'s hwpc leaves it; ops 0x75 show it to shoot or play.
        if slot == "range" && !f.parts.is_empty() {
            ch.init_hidden[2][0] = true;
        }
        if !keeper_face && slot == "face" {
            // The two centre vertices at the inner lip differ by about
            // 0.07 mm on these two heads. Keep the cavity UVs and normals
            // but skin the seam to the exact lower-lip edge during speech.
            if look.race == 6 && matches!(look.face, 2 | 3 | 10 | 11)
                && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
                && std::env::var("TIMELESS_CLASSIC_FACES").as_deref() != Ok("1")
            {
                for part in &mut f.parts {
                    let Some([lip]) = part.vertices.get(216).map(Vec::as_slice) else { continue };
                    let pos = lip.pos;
                    if lip.bone == 11 && let Some([inner]) = part.vertices.get_mut(217).map(Vec::as_mut_slice)
                        && inner.bone == 11 && inner.pos.distance(pos) < 0.0001
                    {
                        inner.pos = pos;
                    }
                }
            }
            // The nose lives on different mesh parts from the cheek.
            // Bring the opposing half-edges to the same colour on the
            // source gradient, including the collapsed underside on M2.
            if matches!(look.race,5|6) && look.face<16
                && f.textures.first().is_some_and(|t| t.width==1024 && t.height==1024) {
                // The two sides of the nose seam have independent normals.
                // Smooth only the duplicated vertices in this HD island.
                // Keep both UV cuts, animation weights and positions intact.
                let mut seam = Vec::new();
                for (part, mesh) in f.parts.iter().enumerate() {
                    let mut seen = vec![false;mesh.vertices.len()];
                    for corner in mesh.groups.iter().flat_map(|g| &g.triangles).flatten() {
                        let [u,v] = corner.uv.map(|q| q * 512.);
                        let i = corner.vertex as usize;
                        if u >= 33. || !(326.0..395.0).contains(&v) || i >= seen.len() || seen[i] {continue;}
                        seen[i] = true;
                        let [b] = mesh.vertices[i].as_slice() else {continue};
                        if b.bone == 7 && b.weight > 0.999 && b.pos.y < -0.15 && b.pos.z.abs() < 0.021 {
                            seam.push((part,i,b.pos,b.normal));
                        }
                    }
                }
                // Observed split displacements are at most 0.158 mm.
                for &(part,i,at,n) in &seam {
                    let mut sum = n;
                    for &(other,j,q,normal) in &seam {
                        if (part,i) != (other,j) && at.distance_squared(q) < 0.0002_f32.powi(2) {
                            sum += normal;
                        }
                    }
                    if sum != n && let Some(blended) = sum.try_normalize() {
                        f.parts[part].vertices[i][0].normal = blended;
                    }
                }
                let style=look.face/2+1;
                let standard=look.race==5 || style%2==1;
                let compact=look.race==6 && matches!(style,4|8);
                for tri in f.parts.iter_mut().flat_map(|p| &mut p.groups).flat_map(|g| &mut g.triangles) {
                    if !tri.iter().all(|v|v.uv[0]*512.<59. && (310.0..=409.0).contains(&(v.uv[1]*512.))) {continue;}
                    for c in tri {
                        let uv=c.uv.map(|q|q*512.);
                        if uv.iter().any(|q|(*q-q.round()).abs()>0.05) {continue;}
                        let dest=match uv.map(|q|q as i32) {
                            [4,384|392] if standard => [4.,389.],
                            [20|24|28,368] if standard || compact => [25.,368.],
                            [20,380]|[24,384] if standard => [20.,382.],
                            [12,380] if look.race==5 && matches!(style,2|6) => [15.,380.],
                            [12|16,340] if compact => [14.,340.],
                            _=>continue
                        };
                        c.uv=dest.map(|q|q/512.);
                    }
                }
            }
            // Tarutaru F1/5. The neck facets borrow the black edge of the
            // hair card in the shared HD atlas. Use the shaded neck band
            // below it. Leave the hair's own UVs and the retail mesh alone.
            if look.race == 6 && matches!(look.face, 0 | 1 | 8 | 9)
                && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
            {
                for part in &mut f.parts {
                    if part.vertices.len() != 278 { continue; }
                    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                        let mut ids = tri.map(|v| v.vertex);
                        ids.sort_unstable();
                        if !matches!(ids, [71,73,250] | [7,71,250] | [7,233,250] |
                            [69,73,251] | [68,69,251] | [6,8,250] | [6,233,250] |
                            [73,250,251] | [8,9,251] | [8,250,251] | [9,251,275] | [68,251,275]) { continue; }
                        if !tri.iter().all(|p| (198.0..=339.0).contains(&(1024. * p.uv[0]))
                            && (790.0..=931.0).contains(&(1024. * p.uv[1]))) { continue; }
                        for corner in tri {
                            // The two side facets have a separate island.
                            // Join both copies of each shared corner.
                            let sample = match corner.vertex {
                                275 => [199.,901.], 68 => [201.,909.], 69 => [211.,921.],
                                251 => [214.,925.], 9 => [208.,927.], 73 => [232.,925.],
                                250 => [260.,927.], 71 => [277.,928.], 7 => [291.,926.],
                                233 => [293.,928.], 6 => [296.,929.], 8 => [288.,926.],
                                _ => continue,
                            };
                            corner.uv = sample.map(|q| q / 1024.);
                        }
                    }
                }
            }
            // The two male Tarutaru ear layouts use different islands.
            // Limit the repair to their exact shared triangles. The ear
            // shell itself never changes material, position or face index.
            if look.race==5 && matches!(look.face,2..=5|10..=13)
                && f.textures.first().is_some_and(|t|t.width==1024 && t.height==1024) {
                for part in &mut f.parts {
                    let temple=matches!(look.face,2|3|10|11);
                    if part.cloth || part.vertices.len()!=if temple {267} else {259} {continue;}
                    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                        let mut ids=tri.map(|k|k.vertex);
                        ids.sort_unstable();
                        if temple {
                            // The socket under the ear samples a handful
                            // of texels shared with the edge of the lock.
                            if !matches!(ids,[37,205,237]|[37,46,237]|[40,46,237]|[40,46,48]) {continue;}
                            if !tri.iter().all(|q| (37.5..=42.).contains(&(128.*q.uv[0]))
                                && (104.0..=108.).contains(&(128.*q.uv[1]))) {continue;}
                            for q in tri {
                                let sample=match q.vertex {
                                    40=>[35.,101.], 46=>[36.,102.], 48=>[37.,100.],
                                    237=>[33.,106.], 37=>[36.,105.], 205=>[34.,108.],
                                    _=>continue,
                                };
                                q.uv=sample.map(|x|x/128.);
                            }
                        } else if matches!(ids,[19,45,132]|[19,132,253]|[132,133,253]|[9,133,253]|[8,9,133]|[8,53,133]){
                            // Carry the gathered hair down into the neck.
                            // The original tile crosses the eye corner on M3.
                            for q in tri {
                                let sample=match q.vertex {
                                    45=>[46.5,77.],19=>[48.,81.],132=>[57.,85.],
                                    133=>[71.,95.],53=>[82.,102.],
                                    253=>[54.,88.],9=>[65.,93.],8=>[77.,100.],
                                    _=>continue,
                                };
                                q.uv=sample.map(|x|x/128.);
                            }
                        }
                    }
                }
            }
            // Restore the small panel below the Tarutaru ear fold.
            // In these two HD layouts all three corners originally
            // sampled one texel. Use the adjoining fold's skin tones.
            if matches!((look.race,look.face),(5,0|1)|(6,2|3))
                && f.textures.first().is_some_and(|t|t.width==1024 && t.height==1024) {
                let (point,samples)=if look.race==5 {
                    ([414.5,870.5],[[434.,808.],[433.,888.],[439.,883.]])
                } else {
                    ([207.5,973.5],[[907.,916.],[878.,937.],[885.,935.]])
                };
                for part in &mut f.parts {
                    let order=if part.mirrored {[0,2,1]} else {[0,1,2]};
                    for tri in part.groups.iter_mut().flat_map(|g|&mut g.triangles) {
                        if !tri.iter().all(|v|(v.uv[0]*1024.-point[0]).abs()<0.05
                            && (v.uv[1]*1024.-point[1]).abs()<0.05) {continue;}
                        for (c,j) in tri.iter_mut().zip(order) {
                            c.uv=samples[j].map(|v|v/1024.);
                        }
                    }
                }
            }

            // Tarutaru F 6. The lobe on this sheet samples the grey
            // patch of hair next to it. Pull the two exposed corners
            // inside their skin island, including bilinear padding.
            if look.race==6 && matches!(look.face,10|11)
                && f.textures.first().is_some_and(|t|t.width==1024 && t.height==1024) {
                for part in &mut f.parts {
                    for tri in part.groups.iter_mut().flat_map(|g|&mut g.triangles) {
                        let coords=tri.map(|q|q.uv.map(|u|(u*1024.).round() as i32));
                        if !coords.contains(&[944,912]) ||
                            !(coords.contains(&[840,968]) || coords.contains(&[936,888])) {continue;}
                        for (q,at) in tri.iter_mut().zip(coords) {
                            match at {
                                [944,912] => q.uv=[928./1024.,905./1024.],
                                [848,992] => q.uv=[844./1024.,980./1024.],
                                _ => {}
                            }
                        }
                    }
                }
            }

            // Tarutaru twin tails. The old front triangle on each bunch
            // used a tiny patch from the wrap. Split the two UV charts
            // before smoothing so the cuff has an uninterrupted edge.
            if look.race==6 && matches!(look.face,6|7|14|15)
                && f.textures.first().is_some_and(|t|t.width==1024 && t.height==1024)
                && std::env::var("TIMELESS_CLASSIC_FACES").as_deref()!=Ok("1") {
                for part in &mut f.parts { fit_pigtail_wrap(part); }
            }
            // Hume F 6. One temple corner dips into a triangular hole
            // in the dye mask. Stay inside the same painted strand, leaving
            // a gutter for the lower mip levels and the adjacent face UVs.
            if look.race == 2 && matches!(look.face,10|11)
                && f.textures.first().is_some_and(|t|t.width==2048 && t.height==2048) {
                for part in &mut f.parts {
                    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                        let same=|uv:[f32;2],x:f32,y:f32| (uv[0]*2048.-x).abs()<0.05
                            && (uv[1]*2048.-y).abs()<0.05;
                        if tri.iter().any(|c|same(c.uv,1832.,368.))
                            && tri.iter().any(|c|same(c.uv,2000.,360.)) {
                            for c in tri {
                                if same(c.uv,1912.,720.) { c.uv[1]=672./2048.; }
                            }
                        }
                    }
                }
            }
            // Hume F 8. The corner of three cutout cards reaches the
            // first row of skin at 311. Leave a filtering gutter there.
            if look.race == 2 && matches!(look.face,14|15)
                && f.textures.first().is_some_and(|t|t.width == 1024 && t.height == 1024) {
                for part in &mut f.parts {
                    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                        if !tri.iter().any(|v| (v.uv[1]*1024.-152.).abs()<0.05) {continue;}
                        for v in tri {
                            if (v.uv[0]*1024.-168.).abs()<0.05 && (v.uv[1]*1024.-312.).abs()<0.05 {
                                v.uv[1]=306./1024.;
                            }
                        }
                    }
                }
            }
            // Elvaan M 8 HD: a collapsed UV triangle on each side of the neck
            // addressed the transparent edge of the tail. Stitch only this
            // exact atlas and topology to its adjoining neck triangles.
            if look.race == 3 && look.face == 14 && f.textures.first().is_some_and(|t|t.width==1024 && t.height==1024) {
                for part in &mut f.parts {
                    if part.vertices.len()!=153 {continue;}
                    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                        if [112,132,111].iter().all(|n|tri.iter().any(|c|c.vertex==*n))
                            && tri.iter().any(|c|c.vertex==112 && (c.uv[0]-0.4160167).abs()<0.00001) {
                            for c in tri.iter_mut() {
                                c.uv=match c.vertex {
                                    112=>[184./512.,456./512.],
                                    132=>[216./512.,424./512.],
                                    _=>[256./512.,388./512.],
                                };
                            }
                        }
                        if ![135,19,111].iter().all(|n|tri.iter().any(|c|c.vertex==*n))
                            || !tri.iter().all(|c|(c.uv[0]-0.9995117).abs()<0.00001 && (c.uv[1]-0.9526367).abs()<0.00001) {continue;}
                        for c in tri {
                            c.uv=match c.vertex {
                                135=>[256./512.,344./512.],
                                19=>[292./512.,344./512.],
                                _=>[256./512.,388./512.],
                            };
                        }
                    }
                }
            }
            // Keep mirrored rear UVs on the strand side of the iris bleed
            // margin. No change to eye texels or the silhouette.
            if look.race==1 && f.textures.first().is_some_and(|t|t.width==1024 && t.height==1024) {
                for part in &mut f.parts {
                    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                        if look.face==2 {
                            for c in tri {
                                if matches!(c.vertex,75|209) && (c.uv[1]-880./1024.).abs()<0.00001 &&
                                    ((c.uv[0]-824./1024.).abs()<0.00001 || (c.uv[0]-912./1024.).abs()<0.00001) {
                                    c.uv[1]=850./1024.;
                                }
                            }
                        } else if look.face==12 && tri.iter().all(|c|
                            (c.uv[0]-138./256.).abs()<0.00001 && (c.uv[1]-130./256.).abs()<0.00001) {
                            // The underside used the same single sample as the temple.
                            for c in tri { c.uv=[32./256.,215./256.]; }
                        }
                    }
                }
            }
            // Leave the beard points on their original cutout. The crown
            // and nape must end before that tile starts at v=184/256.
            if look.race==8 && (look.face==0 || (shared_coat && look.face==1)) && f.textures.first().is_some_and(|t|t.width==1024 && t.height==1024) {
                for part in &mut f.parts {
                    for (id,tri) in part.groups.iter_mut().flat_map(|g| &mut g.triangles).enumerate() {
                        if matches!(id,99|100|115|116|121) {
                            for c in tri {
                                if c.uv[0]>=0.75 && c.uv[1]>=0.71 && c.uv[1]<=0.735 {
                                    c.uv[1]=178./256.;
                                }
                            }
                        }
                    }
                }
            }
            // The backs of these HD ears share hair texels. Keep the
            // existing vertices and move only ear UVs into adjacent skin.
            if matches!((look.race,look.face),(3,6)|(4,0)) {
                for part in &mut f.parts {
                    let count=part.vertices.len();
                    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                        let mut ids=tri.map(|c| c.vertex as usize);
                        ids.sort_unstable();
                        if look.race==3 && count==133 && matches!(ids,[42,49,53]|[38,42,49]) {
                            for c in tri.iter_mut() {
                                let [u,v]=c.uv;
                                c.uv=[(60.+(u*256.-60.)*0.67)/256.,(107.+(v*256.-99.)*0.52)/256.];
                            }
                        }
                        // Inset the tip and rim samples away from padding shared
                        // with a hair card on the reverse side of Elvaan F1.
                        if look.race==4 && count==269 {
                            if matches!(ids,[217,218,221]|[248,249,252]) {
                                for c in tri.iter_mut() {
                                    c.uv[0]=c.uv[0].max(225./256.);
                                    c.uv[1]=c.uv[1].clamp(75./256.,90./256.);
                                }
                            }
                            if ids==[28,83,217] {
                                for c in tri.iter_mut() {
                                    c.uv[1]=c.uv[1].max(44./256.);
                                    c.uv[0]=c.uv[0].max(4./256.);
                                }
                            }
                        }
                        if look.race==4 && count==269 && matches!(ids,[28,84,219]|[28,218,219]|[218,219,221]|[100,248,251]|[100,103,251]|[248,251,252]|[84,219,220]|[24,84,220]|[103,250,251]|[12,103,250]|[217,220,221]|[219,220,221]|[249,250,252]|[250,251,252]) {
                            for c in tri.iter_mut() {
                                let x=c.uv[0]*256.;
                                if x>118. { c.uv[0]=(118.+0.17*(x-118.))/256.; }
                            }
                        }
                    }
                }
            }
            // These HD brow polygons reuse scalp UVs. Route only their corners
            // to opaque, unused tiles reserved in the local color region table.
            if f.textures.first().is_some_and(|t|t.width==t.height && t.width==if matches!((look.race,look.face),(1,0)|(2,0|2)){2048}else{1024}) {
                let (count,u,v,faces):(usize,f32,f32,&[usize])=match (look.race,look.face) {
                    (1,2)=>(243,48.,113.,&[134, 135, 136, 137, 138, 139, 140, 141, 142, 143]),
                    (1,4)=>(148,148.,184.,&[162, 163, 164, 165]),
                    (1,6)=>(103,180.,244.,&[24, 25, 26, 27]),
                    (2,0)=>(157,152.,162.,&[111, 112, 118, 119]),
                    (2,6)=>(234,125.,129.,&[107, 108, 109, 110, 115, 116, 117, 118]),
                    (2,14)=>(123,181.,84.,&[72, 73, 74, 75, 126, 127]),
                    (3,0)=>(149,118.,102.,&[62, 63, 64, 65]),
                    (3,2)=>(145,118.,75.,&[65, 66, 67, 68, 69]),
                    (3,4)=>(139,161.,197.,&[180, 181, 182, 183]),
                    (3,12)=>(115,113.,72.,&[51, 52, 53, 54]),
                    (4,0)=>(269,230.,63.,&[93, 94, 95, 96, 173, 174, 175, 176]),
                    (4,6)=>(149,247.,6.,&[0, 47, 48, 49, 50]),
                    (4,8)=>(145,94.,39.,&[88, 89, 90, 91, 92, 93]),
                    (4,14)=>(246,144.,81.,&[159, 160, 161, 162, 163, 164, 165, 166]),
                    (1,0)=>(144,101.,160.,&[99,100,101,102,103]),
                    (2,2)=>(259,82.,173.,&[0,1,2,3,4,5,6,7,134,135,136,137]),
                    (2,4)=>(241,135.,202.,&[0,1,2,3,4,5,126,127,128,129,130,131]),
                    (5,12)=>(259,206.,149.,&[167,168,169,170]),
                    (1,10)=>(141,244.,132.,&[80, 81, 82, 87, 88]),
                    (1,14)=>(147,239.,204.,&[87, 88, 89, 90]),
                    (2,8)=>(228,149.,207.,&[139, 140, 141, 142, 153, 154, 155, 156, 273, 274, 279, 280]),
                    (3,8)=>(145,233.,120.,&[94, 95, 96, 97]),
                    (3,10)=>(141,4.,5.,&[104, 105, 106, 107]),
                    (3,14)=>(153,135.,136.,&[98, 99, 100, 101, 102]),
                    (4,2)=>(153,171.,38.,&[117, 118, 119, 120]),
                    (4,10)=>(145,54.,11.,&[89,90,91,92,93]),
                    (4,12)=>(127,141.,158.,&[47, 48, 49, 50]),
                    _=>(0,0.,0.,&[]),
                };
                for part in f.parts.iter_mut().take(2).filter(|p| p.vertices.len()==count && count>0) {
                    for (id,tri) in part.groups.iter_mut().flat_map(|g| &mut g.triangles).enumerate() {
                        if faces.contains(&id) {
                            for c in tri {
                                c.uv=[(u+3.+3.*c.uv[0])/256.,(v+3.+3.*c.uv[1])/256.];
                            }
                        }
                    }
                }
            }
            // Tarutaru M2 HD. Shape only the loose crown and bang panels.
            // Mesh space is head-local: +X up, -Y forward, Z across the brow.
            if (look.race,look.face)==(5,2) && f.textures.first().is_some_and(|t| t.width==1024 && t.height==1024) {
                // Rear and temple strips share UVs. Index by the original
                // triangle corners so both mirrored copies use the same cut.
                const REAR: &[([[u16;2];3],[[u16;2];3])] = &[
                    ([[360,412],[352,456],[432,420]],[[500,444],[504,456],[433,443]]),
                    ([[432,464],[432,420],[352,456]],[[435,464],[433,443],[504,456]]),
                    ([[356,508],[440,508],[352,456]],[[500,508],[440,508],[504,456]]),
                    ([[432,464],[352,456],[440,508]],[[435,464],[504,456],[440,508]]),
                    ([[452, 452], [356, 448], [360, 412]],[[391, 452], [357, 448], [366, 412]]),
                    ([[360, 412], [448, 416], [452, 452]],[[366, 412], [393, 416], [391, 452]]),
                    ([[352, 508], [356, 448], [452, 452]],[[361, 508], [357, 448], [391, 452]]),
                    ([[452, 452], [488, 508], [352, 508]],[[391, 452], [389, 508], [361, 508]]),
                    ([[432, 416], [432, 460], [352, 412]],[[391, 416], [382, 460], [357, 412]]),
                    ([[352, 456], [352, 412], [432, 460]],[[360, 456], [357, 412], [382, 460]]),
                    ([[432, 420], [432, 464], [504, 416]],[[432, 420], [432, 464], [391, 416]]),
                    ([[504, 464], [504, 416], [432, 464]],[[382, 464], [391, 416], [432, 464]]),
                    ([[440, 508], [364, 508], [352, 456]],[[370, 508], [354, 508], [360, 456]]),
                    ([[432, 460], [440, 508], [352, 456]],[[382, 460], [370, 508], [360, 456]]),
                    ([[504, 464], [432, 464], [436, 508]],[[382, 464], [432, 464], [436, 508]]),
                    ([[436, 508], [508, 508], [504, 464]],[[436, 508], [372, 508], [382, 464]]),

                ];
                for part in &mut f.parts {
                    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                        let uv=tri.map(|c| c.uv.map(|v| (512.*v).round() as u16));
                        if !uv.iter().all(|p| p[1]>=410) {continue;}
                        if let Some((src,dst))=REAR.iter().find(|(src,_)|uv.iter().all(|q| src.contains(q))) {
                            for (c,q) in tri.iter_mut().zip(uv) {
                                if let Some(j)=src.iter().position(|a|*a==q) {
                                    c.uv=dst[j].map(|v| v as f32/512.);
                                }
                            }
                        }
                    }
                }
                for part in &mut f.parts {
                    if part.cloth { continue; }
                    let mut locks=vec![false;part.vertices.len()];
                    for group in &part.groups {
                        let count=group.triangles.len();
                        if !matches!(count,4|9|15|71) { continue; }
                        for tri in &group.triangles {
                            for c in tri { locks[c.vertex as usize]=true; }
                        }
                    }
                    for (v,selected) in part.vertices.iter_mut().zip(locks) {
                        if !selected || v.len()!=1 || v[0].bone!=7 { continue; }
                        let b=&mut v[0];
                        let Vec3{x,y,z}=b.pos;
                        let ease=|t:f32| {let t=t.clamp(0.,1.); t*t*(3.-2.*t)};
                        if x>0.322 && y>0. && y<0.07 && z.abs()<0.05 {
                            // Bend the two tips together, leaving the root anchored.
                            let bend=ease((x-0.322)/0.073);
                            b.pos+=Vec3::new(-0.012,0.009,0.036)*bend;
                        } else if y < -0.090 && x>0.090 && z.abs()<0.14 {
                            let front=ease((-y-0.090)/0.054);
                            let sweep=front*ease((0.263-x)/0.149)*ease((0.14-z.abs())/0.09);
                            let lift=0.016+0.019*ease((z+0.014)/0.076);
                            b.pos+=Vec3::new(lift,-0.004,-0.034)*sweep;
                            // The model 14 cap is 171 mm forward at centre,
                            // tapering to 152 mm over the temples. Tuck only
                            // the raised fringe behind its band.
                            if look.head == 14 {
                                let rim = -0.156 + 0.28*b.pos.z.abs();
                                let tuck = ease((b.pos.x-0.109)/0.026);
                                b.pos.y += (rim-b.pos.y).max(0.)*tuck;
                            }
                        }
                    }
                }
            }
            let trial = match (look.race,look.face) {
                (1,0)=>("hm_hed11",2048), (3,0)=>("em_h81_1",1024),
                (7,8)=>("tl_h08hd",1024), (8,0)=>("gl_h_11_",1024),
                // The B atlases use the same lid controls and eye maps.
                (1,1)=>("hm_h11_2",2048), (3,1)=>("em_h81_2",1024),
                (7,9)=>("tl_h09hd",1024), (8,1)=>("gl_h_11_",1024), _=>("",0)
            };
            if trial.1!=0 && f.textures.first().is_some_and(|t|t.width==trial.1 && t.height==trial.1) {
                for part in &mut f.parts {
                    if part.groups.iter().any(|g|g.texture.ends_with(trial.0)) {sculpt_rim(part,look.race as u8);}
                }
            }
            // Hume F1 HD reuses one strip for crown flyaways, short
            // mantle and long ponytail. Give them distinct vertical bands.
            if look.race==2 && look.face==0 && f.textures.first().is_some_and(|t|t.width==2048 && t.height==2048) {
                for part in &mut f.parts {
                    if part.cloth || part.vertices.len()!=157 || part.vertices[90].first().is_none_or(|v|v.bone!=30) ||
                       part.vertices[150].first().is_none_or(|v|v.bone!=37){continue;}
                    for group in &mut part.groups {
                        for tri in &mut group.triangles {
                            if !tri.iter().all(|v|(255.5..=376.5).contains(&(512.*v.uv[0])) && v.uv[1]*512.<89.) {continue;}
                            let crown=tri.iter().any(|v|matches!(v.vertex,89..=92));
                            let upper=tri.iter().any(|v|matches!(v.vertex,150..=153));
                            for v in tri {
                                let [u,y]=v.uv.map(|n|n*512.);
                                let (u,y)=if crown {
                                    (u,2.+(y-26.)*0.19)
                                } else if upper {
                                    (match v.vertex {150|152=>321.,83|84=>350.,_=>u},16.+y*0.48)
                                } else {
                                    let x=match v.vertex {
                                        83|84=>349.,85=>332.,95|98|99|100=>304.,
                                        93|101|102|103|104=>277.,94|105=>257.,_=>u
                                    };
                                    (x,42.+y*0.51)
                                };
                                v.uv=[u/512.,y/512.];
                            }
                        }
                    }
                }
            }
            if matches!((look.race, look.face), (3,6..=9) | (7,12|13|23))
                && f.textures.first().is_some_and(|t|t.width==t.height && matches!(t.width,1024|2048)) {
                for part in &mut f.parts {finish_tail(part,look.race,look.face);}
            }
            // HD ties. The inside of a few tail cards is visible from
            // the back. Its authored normals face the skull and the second
            // tier reads as a dark rectangle under the top layer. Borrow
            // the direction of the adjacent outer lock in each bone's own
            // frame. Preserve positions, weights, mirrored halves and UVs.
            if f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024) {
                for part in &mut f.parts {
                    if part.cloth { continue; }
                    let links: &[(usize, usize, f32)] = match (look.race, look.face, part.vertices.len()) {
                        (1, 10 | 11, 141) => &[
                            (81, 80, 0.71), (86, 85, 0.78), (87, 88, 0.64), (77, 78, 0.48),
                        ],
                        (3, 4 | 5, 139) => &[
                            (89, 84, 0.77), (91, 88, 0.63), (96, 97, 0.73),
                            (99, 98, 0.75), (90, 85, 0.64), (94, 87, 0.44),
                        ],
                        (3, 14 | 15, 153) => &[
                            (102, 85, 0.59), (107, 97, 0.68), (108, 97, 0.47),
                            (139, 87, 0.76), (140, 86, 0.73), (136, 86, 0.50),
                        ],
                        // Tarutaru. The paired faces share each of these meshes.
                        // Blend just the inward normals of the second layer.
                        (5, 4 | 5 | 12 | 13, 259) => &[
                            (152, 150, 0.64), (155, 153, 0.53), (168, 167, 0.53),
                            (171, 174, 0.51), (172, 173, 0.31), (170, 173, 0.48),
                            (151, 150, 0.57), (154, 153, 0.44), (169, 166, 0.34),
                        ],
                        (5, 6 | 7 | 14 | 15, 269) => &[
                            (164, 165, 0.76), (166, 167, 0.79), (170, 171, 0.76),
                            (172, 173, 0.63), (180, 165, 0.72), (181, 165, 0.49), (182, 171, 0.72),
                            (174, 171, 0.62), (178, 177, 0.55),
                        ],
                        (6, 0 | 1 | 8 | 9, 278) => &[
                            (206, 197, 0.66), (180, 179, 0.72), (177, 178, 0.73),
                            (193, 194, 0.64), (152, 154, 0.64), (168, 167, 0.75),
                            (162, 161, 0.83), (165, 166, 0.59), (153, 154, 0.51),
                        ],
                        (6, 6 | 7 | 14 | 15, 243) => &[
                            (188, 177, 0.66), (189, 178, 0.66), (190, 179, 0.66),
                            (191, 183, 0.57), (192, 184, 0.66), (181, 180, 0.48),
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
                                    let (u,t) = match v.vertex {
                                        180 => (436.,450.), 181 => (464.,422.), _ => (424.,416.),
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
                                    v.uv[0] = (429. + (v.uv[0]*512. - 448.) * 0.99) / 512.;
                                }
                            }
                        }
                    }
                    // The Tarutaru knots have coincident corners with different
                    // normals for each layer. Use a common curved envelope,
                    // evaluated in bone 7, across the overlapping sections.
                    // Leave all positions, skin weights and tie jewellery alone.
                    let shape = match (look.race, look.face, part.vertices.len()) {
                        (6, 0 | 1 | 8 | 9, 278) => Some((149..207, Vec3::new(0.236,0.165,0.0),
                            Vec3::new(0.56,1.04,0.98), 0.90)),
                        (5, 4 | 5 | 12 | 13, 259) => Some((146..192, Vec3::new(0.318,0.149,0.0),
                            Vec3::new(0.77,0.93,0.96), 0.69)),
                        (5, 6 | 7 | 14 | 15, 269) => Some((162..183, Vec3::new(-0.068,0.120,0.0),
                            Vec3::new(0.21,1.00,0.70), 0.24)),
                        _ => None,
                    };
                    for &(dst, donor, amount) in links {
                        let guide = part.vertices[donor].clone();
                        for v in &mut part.vertices[dst] {
                            if !matches!((look.race, v.bone), (1, 56) | (3, 30 | 39 | 40) | (5 | 6, 7)) { continue; }
                            let Some(other) = guide.iter().find(|p| p.bone == v.bone) else { continue };
                            if other.normal.length_squared() < 1e-9 { continue; }
                            let n = v.normal.normalize_or_zero().lerp(other.normal.normalize(), amount);
                            if n.length_squared() >= 0.04 { v.normal = n.normalize() * v.weight; }
                        }
                    }
                    if let Some((range, centre, scale, amount)) = shape {
                        for corner in &mut part.vertices[range] {
                            for v in corner {
                                if v.bone != 7 || v.weight < 0.999 { continue; }
                                let pos = v.pos / v.weight;
                                let guide = (pos - centre) * scale;
                                if guide.length_squared() < 0.00018 { continue; }
                                let n = v.normal.normalize_or_zero().lerp(guide.normalize(), amount);
                                if n.length_squared() >= 0.04 { v.normal = n.normalize() * v.weight; }
                            }
                        }
                    }
                }
            }
            // Elvaan M8 HD. The topknot cards reach x=511.5 on the 512
            // atlas. Filtering across the wrap brought the custom beard
            // from x=0 onto the back of the head. Give just the outer
            // edge of these cards room for the mip footprint.
            if look.race == 3 && look.face == 14
                && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
                && f.parts.iter().any(|p| p.vertices.len() == 153)
            {
                for part in &mut f.parts {
                    for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                        if tri.iter().all(|v| v.uv[0] >= 391./512. && v.uv[1] >= 387./512.) {
                            for v in tri {
                                v.uv[0] = v.uv[0].min(503./512.);
                            }
                        }
                    }
                }
            }
            if matches!((look.race, look.face), (3, 4 | 5 | 14 | 15) | (6, 2 | 3 | 10 | 11))
                && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
                && std::env::var("TIMELESS_CLASSIC_FACES").as_deref() != Ok("1")
            {
                for part in &mut f.parts { round_ties(part, look.race, look.face); }
            }
            if matches!((look.race, look.face), (7, 4 | 5) | (6, 2 | 3 | 10 | 11))
                && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024)
                && std::env::var("TIMELESS_CLASSIC_FACES").as_deref() != Ok("1")
            {
                for part in &mut f.parts { free_ends(part, look.race, look.face); }
            }
            // Hume M6 HD ponytail. The inner panel originally sampled a
            // single column of the atlas. Span the fibres across its width.
            if look.race==1 && look.face==10 && f.textures.first().is_some_and(|t|t.width==1024 && t.height==1024) {
                for part in &mut f.parts {
                    if part.cloth || part.vertices.len()!=141 || !(70..=88).all(|i|part.vertices[i].first().is_some_and(|v|v.bone==56)) {continue;}
                    for group in &mut part.groups {
                        for tri in &mut group.triangles {
                            if !tri.iter().all(|v|matches!(v.vertex,70|75|77|81)){continue;}
                            for v in tri {
                                let (u,y)=match v.vertex {70=>(161.,196.),75=>(184.,196.),77=>(196.,216.),_=>(161.,214.)};
                                v.uv=[u/256.,y/256.];
                            }
                        }
                    }
                    // Taper the outer cards and stagger their ends, keeping
                    // shared ring points coincident on both mirrored halves.
                    for (i,dx,dy,scale) in [(76,0.,0.,0.94),(77,0.,0.,0.94),(78,0.,-0.002,0.98),
                        (79,0.,-0.003,1.),(80,0.,-0.003,1.),(82,-0.006,0.003,1.),
                        (83,0.009,0.001,0.77),(84,0.003,0.,0.88),(85,-0.004,0.002,1.),
                        (86,-0.006,-0.001,1.),(87,0.002,0.,0.82),(88,0.003,0.,0.78)] {
                        for v in &mut part.vertices[i] {
                            v.pos+=Vec3::new(dx,dy,0.)*v.weight;
                            v.pos.z*=scale;
                        }
                    }
                }
            }
            // Hume F2 HD. The outer tail is a half-shell. Close the throat
            // and build a shorter inner layer on the same four skinning bones.
            if look.race == 2 && matches!(look.face,2|3) && f.textures.first().is_some_and(|t| t.width==2048 && t.height==2048) {
                for part in &mut f.parts {
                    if part.vertices.len()!=259 || part.cloth { continue; }
                    let Some(group) = part.groups.iter_mut().find(|g|g.triangles.iter().any(|t|
                        t.map(|c|c.vertex)==[125,123,128])) else {continue};
                    let verts=&mut part.vertices;
                    if ![(64,30),(123,37),(128,38),(134,39)].iter().all(|&(j,b):&(usize,usize)| verts[j].first().is_some_and(|i|i.bone==b)) { continue; }
                    // Round the high break where the tied section turns down.
                    // Positions in the DAT are already multiplied by bone weight.
                    for (j,dx,dy) in [(150,-0.003,0.003),(151,-0.014,0.003),(145,-0.006,0.006),(146,-0.006,0.006),
                                      (125,0.,0.004),(126,0.,0.004),(127,0.,0.005),(132,0.,0.003)] {
                        for b in &mut verts[j] {
                            b.pos+=Vec3::new(dx,dy,0.)*b.weight;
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
                                123|124 => c.uv=[95./256.,6./256.],
                                128|129 => c.uv=[57./256.,12./256.],
                                134|137 => c.uv=[27./256.,10./256.],
                                130|131 if c.uv[1]<10./256. => c.uv[1]=13./256.,
                                _=>{}
                            }
                        }
                    }
                    let mut rows=Vec::new();
                    for (ring,(left,right,depth,u)) in [(64usize,66usize,0.004f32,126.),(148,149,0.010,121.),
                            (144,147,0.011,110.),(123,124,0.012,95.),(128,129,0.013,57.),(134,137,0.003,27.)].into_iter().enumerate() {
                        let mut row=Vec::new();
                        for k in 0..=6 {
                            let side=(3.-k as f32)/3.;
                            let arc=(1.0-side*side).sqrt();
                            let vertex=if k==0 {left as u16} else if k==6 {right as u16} else {
                                let mut influences=verts[left].clone();
                                for inf in &mut influences {
                                    let Some(across)=verts[right].iter().find(|b|b.bone==inf.bone) else {continue};
                                    let t=0.5-0.5*side;
                                    inf.pos=inf.pos.lerp(across.pos,t);
                                    inf.weight+=t*(across.weight-inf.weight);
                                    let down=if ring==5 {[0.,0.006,0.010,0.013,0.009,0.004,0.][k]} else {0.};
                                    let d=if ring==5 {-0.014*arc} else {depth*arc};
                                    let (offset,normal)=if inf.bone==30 {
                                        (Vec3::new(-d,0.,0.),Vec3::new(-arc,0.,side))
                                    } else {
                                        (Vec3::new(-down,-d,0.),Vec3::new(0.,-arc,side))
                                    };
                                    inf.pos+=offset*inf.weight;
                                    inf.normal=normal*inf.weight;
                                }
                                let idx=verts.len() as u16;
                                verts.push(influences);
                                idx
                            };
                            // Follow the painted sweep, with one continuous
                            // coordinate across the underlayer (no mirrored fold).
                            let lateral=k as f32/6.;
                            let (low,high)=[(5.,23.),(6.,24.),(8.,28.),(9.,27.),(10.,24.),(8.,24.)][ring];
                            let v=low+(high-low)*lateral;
                            let tip=if ring==5 {[0.,-2.,-1.,-3.,-2.,-1.,0.][k]}else{0.};
                            row.push(Corner{vertex,uv:[(u+tip)/256.,v/256.]});
                        }
                        rows.push(row);
                    }
                    for pair in rows.windows(2) {
                        for j in 0..6 {
                            let (a,b,c,d)=(pair[0][j],pair[0][j+1],pair[1][j],pair[1][j+1]);
                            group.triangles.extend([[a,b,c],[c,b,d]]);
                        }
                    }
                    round_ties(part,look.race,look.face);
                }
            }
            // Hume F5. Both pointed sideburns reached into a brown
            // compressed border. Finish inside the lock, clear of the ear.
            if look.race == 2 && look.face == 8 && f.textures.first().is_some_and(|t| t.width == 1024 && t.height == 1024) {
                for part in &mut f.parts {
                    if part.vertices.len() != 228 || part.cloth { continue; }
                    for group in &mut part.groups {
                        for tri in &mut group.triangles {
                            if !matches!(tri.map(|c| c.vertex), [37,78,77] | [80,41,79]) { continue; }
                            for c in tri {
                                if matches!(c.vertex, 78 | 80) && c.uv == [168./512.,12./512.] {
                                    c.uv = [151./512.,16./512.];
                                }
                            }
                        }
                    }
                }
            }
            // F6 wears one swept lock. Retain the brow patch from the
            // HD layout without duplicating the plait on the other side.
            if look.race==2 && look.face==10 && f.textures.first().is_some_and(|t|t.width==2048 && t.height==2048) {
                for part in &mut f.parts {
                    if part.vertices.len()!=199 {continue;}
                    for (k,tri) in part.groups.iter_mut().flat_map(|g|&mut g.triangles).enumerate() {
                        if matches!(k,0..=3|130..=133) {
                            for c in tri { c.uv=[(132.+6.*c.uv[0])/256.,(178.+6.*c.uv[1])/256.]; }
                        }
                    }
                }
            }

            if look.face<16 && std::env::var("TIMELESS_CLASSIC_FACES").as_deref()!=Ok("1") {
                if let Some(t)=f.textures.first().filter(|t|t.width==t.height) {
                    let style=look.race*10+(look.face/2) as u8+1;
                    if style==21 && t.width==2048 {for p in &mut f.parts {line_tie(p);}}
                    if style==38 && t.width==1024 {for p in &mut f.parts {roll_hair(p,style,false);}}
                    if style==72 && t.width==1024 {for p in &mut f.parts {roll_hair(p,style,false);}}
                    fit_feathers(&mut f.parts,look.race*10+(look.face/2) as u8+1,t.width);
                    if look.race == 8 && t.width == 1024 {
                        // Attach fur to the adjusted cage before refining the shared edges.
                        if style==85 {for p in &mut f.parts {roll_hair(p,style,true);}}
                        tufts::attach(&ch, &mut f.parts, usize::from(look.face/2), &t.name);
                        if style==85 {for p in &mut f.parts {roll_hair(p,style,false);}}
                    }
                }
            }
            if look.race==4 && look.face<16 && f.textures.first().is_some_and(|t| t.width==1024 && t.height==1024) {
                for part in &mut f.parts { pinna::align(part,(look.face/2+1) as u8); }
            }
            // Apply after all lookups keyed on the stock vertex count.
            if look.face < 16 && std::env::var("TIMELESS_CLASSIC_FACES").as_deref()!=Ok("1")
                && let Some(t)=f.textures.first().filter(|t|t.width==t.height && t.width>=1024) {
                let code=look.race*10+(look.face/2) as u8+1;
                for part in &mut f.parts {
                    // Elvaan M 8 has opposite sub-micron offsets on the mirrored
                    // forehead edges. At certain camera distances the gap covers
                    // one sample. Make both halves share the exact sagittal plane.
                    if code == 38 && t.width == 1024 && !part.cloth {
                        let brow = [63usize, 66, 67, 71, 72, 77];
                        if brow.iter().all(|&i| matches!(
                            part.vertices.get(i).map(Vec::as_slice),
                            Some([v]) if v.bone == 30 && v.weight == 1.
                                && (0.045..0.142).contains(&v.pos.x)
                                && (-0.12..-0.07).contains(&v.pos.y)
                                && v.pos.z.abs() < 0.000001
                        )) {
                            for i in brow {
                                part.vertices[i][0].pos.z = 0.;
                            }
                        }
                    }
                    if t.width == 1024 { blend_lower_rim(part, code); }
                    ease_rims(part,code,(look.face&1) as u8,t.width as usize);
                    ease_globe(part,code);
                    soften_globe(part,code);
                    round_nose(part,code,t.width as usize);
                    if code==11 && t.width==2048 {
                        join_hume_neck(part);
                        fit_hume_m1_bangs(part);
                    }
                    if code==78 && t.width==1024 {continue_mithra_crown(part);}
                    if code==22 && t.width==2048 {hume_f2_locks(part);}
                    if code==38 && t.width==1024 {elvaan_beard_return(part);}
                    // Elvaan M 1. The underside of each lock collapsed to
                    // one sample inside the new brow tile. Continue the
                    // adjacent strand UVs across the two affected faces.
                    if code == 31 && t.width == 1024 {
                        for tri in part.groups.iter_mut().flat_map(|g| &mut g.triangles) {
                            let mut ids = tri.map(|v| v.vertex);
                            ids.sort_unstable();
                            if !matches!(ids, [117, 118, 120] | [114, 116, 119])
                                || !tri.iter().all(|v| (v.uv[0]*1024. - 533.5).abs() < 0.02
                                    && (v.uv[1]*1024. - 303.5).abs() < 0.02) { continue; }
                            for v in tri {
                                v.uv = match v.vertex {
                                    118 => [752., 376.],
                                    114 => [904., 424.],
                                    117 | 116 => [696., 448.],
                                    _ => [600., 336.],
                                }.map(|q| q / 1024.);
                            }
                        }
                    }
                    if matches!(code,12|15..=18|21|22|25..=27) && matches!(t.width,1024|2048) {
                        hume_shell::fit_visible(part,code,look.face&1!=0);
                    }
                    if t.width==1024 && matches!(code,13|14|28)
                        && !hume_shell::fit(part,code) && code==28 && crate::render::hf8_study()>0 {
                        hf8_ear(part);
                    }
                }
            }
        }
        // Both the creator and the Keeper prepare their own face. The
        // renderer still needs the name of the resulting atlas in either case.
        if slot == "face" {
            ch.face_texture = f.textures.first().map(|t| t.name.clone());
        }
        ch.parts.extend(f.parts);
        ch.textures.extend(f.textures);
        ch.schedulers.extend(f.schedulers);
        ch.files.push(id);
        ch.part_files.push(id);
    }
    // Motions are split by region: "xxx0" legs (skeleton file), "xxx1" upper body, "xxx2" skirt bones
    // 38-47. Client (FUN_100d0dc0 / FUN_100d0d00): upper = skeleton + 1 + sub info[5],
    // skirt = skeleton + 3 + max(body info[9] - 1, 0). NPC races keep their motions in the skeleton file.
    if pc_race(look.race).is_none() {
        return Ok(ch);
    }
    // Main weapon info[3] / [4] (+0x87b / +0x87c); the empty weapon 0 still has its info chunk.
    if main_info.is_none() {
        main_info = part_file(look.race, 6, look.main)
            .and_then(|id| index.read(id).ok())
            .and_then(|b| load_file(&b).ok())
            .and_then(|f| f.info);
    }
    let byte = |i: Option<[u8; 16]>, at: usize| i.map_or(-1, |i| i[at] as i8);
    // FUN_100cea10 case 7: a weapon in the sub slot gives its info[3] (+0x88a) and zeroes the upper-body pick (+0x87d).
    let dual = super::motionfile::dual_wield(look.sub);
    ch.pc = Some(super::motionfile::PcMotion {
        race: look.race,
        weapon: byte(main_info, 3),
        draw: byte(main_info, 4),
        skirt: byte(body_info, 9),
        dual: dual.then(|| byte(sub_info, 3)),
        sub_draw: byte(sub_info, 4),
    });
    // FUN_10029b90: a point's bone, 0 past 0x7f or without the point. A grip bone 0 means no remap; so does a carry
    // bone 0 *(ours: retail would remap the root)*.
    let point_bone = |p: i8| if p < 0 { 0 } else { ch.skeleton.points.get(p as usize).map_or(0, |x| x.0) };
    for (k, (info, grip_point)) in [(main_info, 127i8), (sub_info, 126)].into_iter().enumerate() {
        let carry = byte(info, 6);
        let (c, g) = (point_bone(carry), point_bone(grip_point));
        if carry != -1 && c != 0 && g != 0 {
            ch.grips[k] = Some((c, g));
        }
    }
    let upper = skel_id + 1 + if dual { 0 } else { selector(sub_info, 5).min(1) };
    let skirt = skel_id + 3 + selector(body_info, 9).saturating_sub(1).min(1);
    for (what, id) in [("upper-body motions", upper), ("skirt motions", skirt)] {
        match race_file(index, id) {
            Ok(f) => {
                ch.log.push(format!("{what}: file {id}, {} animations", f.animations.len()));
                ch.animations.extend(f.animations.iter().cloned());
            }
            Err(e) => ch.log.push(format!("{what} {id}: {e}")),
        }
    }
    Ok(ch)
}

#[cfg(test)]
mod tests {

    #[test]
    #[ignore = "requires the installed HD face set and HUME_SHELL_TEST_GAME"]
    fn hume_m1_fringe() {
        use super::{DatIndex, Look, load_character};
        let game = std::env::var_os("HUME_SHELL_TEST_GAME").unwrap();
        let index = DatIndex::open_stock(std::path::Path::new(&game)).unwrap();
        for face in [0,1] {
            let ch = load_character(&index,&Look {race:1, face, ..Default::default()}).unwrap();
            let mut halves = 0;
            for part in &ch.parts {
                for group in &part.groups {
                    if group.part != 8 || !group.triangles.iter().flatten().any(|q|q.vertex == 78 &&
                        (q.uv[0]*128.-49.7).abs()<0.01) { continue; }
                    let n = group.triangles.len();
                    let (original, lining) = group.triangles.split_at(n-10);
                    for back in lining {
                        let mut reversed = *back;
                        reversed.swap(1,2);
                        let front = original.iter().find(|t|t.map(|v|v.uv)==reversed.map(|v|v.uv)).unwrap();
                        for (outer,inner) in front.iter().zip(reversed) {
                            let a = &part.vertices[outer.vertex as usize];
                            let b = &part.vertices[inner.vertex as usize];
                            assert_eq!(a.len(), b.len());
                            for (u,v) in a.iter().zip(b) {
                                assert_eq!((u.bone,u.weight,u.pos),(v.bone,v.weight,v.pos));
                                assert_eq!(u.normal,-v.normal);
                            }
                        }
                    }
                    halves+=1;
                }
            }
            assert_eq!(halves,2,"missing matching fringe for {face}");
        }
    }

    #[test]
    #[ignore = "requires the installed HD face set and HUME_SHELL_TEST_GAME"]
    fn ear_and_hair_coverage() {
        use super::{DatIndex,Look,load_character};
        let game=std::env::var_os("HUME_SHELL_TEST_GAME").unwrap();
        let index=DatIndex::open_stock(std::path::Path::new(&game)).unwrap();
        let mut failed=Vec::new();
        for code in [11,12,13,14,15,16,17,18,21,22,23,24,25,26,27,28,38] {
            for b in 0..2 {
                let face=2*(code%10-1) as u16+b;
                let ch=load_character(&index,&Look{race:code/10,face,..Default::default()}).unwrap();
                let mut panels=0;
                let mut lining=0;
                let mut beard=0;
                let mut metal=0;
                let mut lid_seams=0;
                for part in &ch.parts {
                    if part.groups.iter().any(|g|g.triangles.len()>=512 && g.triangles.iter().flatten().any(|q|q.uv[0]>=4.)) {
                        panels+=1;
                        let joins: &[(usize,usize)] = match code {
                            13 => &[(141,142),(82,83),(143,144)],
                            18 => &[(140,141),(81,82),(142,143)],
                            27 => &[(74,78),(27,73),(28,77)],
                            _ => &[],
                        };
                        for &(x,y) in joins {
                            for a in &part.vertices[x] {
                                let b=part.vertices[y].iter().find(|b|b.bone==a.bone).unwrap();
                                assert!(a.normal.distance(b.normal)<0.0001,"seam {code}/{x}/{y}");
                            }
                            lid_seams+=1;
                        }
                    }
                    for t in part.groups.iter().flat_map(|g|&g.triangles) {
                        if t.iter().all(|q|(7.01..7.99).contains(&q.uv[0]) && (7.01..7.99).contains(&q.uv[1])) {
                            metal+=1;
                            let q=t.map(|a|part.vertices[a.vertex as usize][0].pos*1000.);
                            assert!((q[2]-q[0]).cross(q[1]-q[0]).length()>0.01);
                        }
                        if matches!(t.map(|q|q.vertex),[111,132,135]|[111,135,132]) && t[0].uv==[182./512.,389./512.] {beard+=1;}
                        if code==22 && matches!(t.map(|q|q.vertex),
                            [232,92,85]|[85,233,232]|[88,91,230]|[88,230,231]|
                            [85,226,233]|[97,231,227]|[88,231,97]|[228,143,231]|
                            [227,231,143]|[226,142,233]|[229,233,142])
                        {
                            // Every point of the reverse face must be attached
                            // to the same bone with precisely the same alpha.
                            let matched=part.groups.iter().flat_map(|g|&g.triangles).any(|b| {
                                [0,2,1].into_iter().enumerate().all(|(i,j)| {
                                    let (x,y)=(t[i],b[j]);
                                    if x.uv!=y.uv || x.vertex==y.vertex {return false;}
                                    let a=&part.vertices[x.vertex as usize];
                                    let r=&part.vertices[y.vertex as usize];
                                    a.len()==r.len() && a.iter().zip(r).all(|(a,b)|
                                        a.pos==b.pos && a.normal== -b.normal && a.bone==b.bone && a.weight==b.weight)
                                })
                            });
                            if matched {lining+=1;}
                        }
                    }
                }
                eprintln!("code {code}/{b} ears {panels}, lining {lining}, beard {beard}");
                if matches!(code,13|18|27) {
                    assert_eq!(lid_seams,6,"{code}/{b}");
                }
                assert_eq!(metal,if (12..=18).contains(&code){480}else{0},"{code}/{b}");
                let ok=match code {
                    38=>beard==2,
                    11|23|24=>panels==0,
                    12|25|26=>panels==1,
                    22=>panels==1 && lining==11,
                    _=>panels==2,
                };
                if !ok {failed.push((code,b));}
            }
        }
        assert!(failed.is_empty(),"{failed:?}");
    }

    #[test]
    #[ignore = "requires the installed HD face set and HUME_SHELL_TEST_GAME"]
    fn hume_ear_equipment() {
        use super::{DatIndex, Look, load_character, load_file, part_file};
        let game = std::env::var_os("HUME_SHELL_TEST_GAME").expect("test game root");
        let index = DatIndex::open_stock(std::path::Path::new(&game)).unwrap();
        for race in [1, 2] {
            let mut masks = std::collections::BTreeMap::<u16, Vec<u16>>::new();
            for id in 1..=4095 {
                let Some(file) = part_file(race, 1, id) else { continue };
                let Ok(data) = index.read(file) else { continue };
                let Ok(asset) = load_file(&data) else { continue };
                if asset.parts.is_empty() { continue; }
                let mask = asset.parts.iter().fold(0u16, |h, p| h | p.hides);
                masks.entry(mask).or_default().push(id);
            }
            assert!(masks.len() >= 3);
            for (&mask, ids) in &masks {
                eprintln!("race {race}, cover {mask:#x}, {} pieces incl {:?}", ids.len(), &ids[..ids.len().min(5)]);
            }
            for face in 0..16 {
                let look = Look {race, face, ..Default::default()};
                let bare = load_character(&index, &look).unwrap();
                let ears = bare.parts.iter().filter(|p| p.groups.iter().any(|g| g.triangles.len() >= 512 &&
                    g.triangles.iter().flatten().any(|v| v.uv[0] >= 4.))).collect::<Vec<_>>();
                let expected=match (race,face/2+1) {
                    (1,1)|(2,3|4)=>0,
                    (1,2)|(2,2|5|6)=>1, // an explicit pair on the one part
                    _=>2,
                };
                eprintln!("Ear check {race}/{face} expected {expected}, found {}",ears.len());
                assert_eq!(ears.len(), expected, "wrong {race}/{face} sculpt count");
                for p in &ears {
                    for v in &p.vertices {
                        assert!(v.iter().all(|b| b.pos.is_finite() && b.normal.is_finite()));
                        assert!((v.iter().map(|b| b.weight).sum::<f32>()-1.).abs()<0.002);
                    }
                }
                for (&mask, ids) in &masks {
                    let hat = load_character(&index, &Look {head:ids[0], ..look}).unwrap();
                    for ear in &ears {
                        let idx = bare.parts.iter().position(|p|std::ptr::eq(p,*ear)).unwrap();
                        let current = &hat.parts[idx];
                        assert_eq!(current.name,ear.name);
                        assert_eq!(current.vertices.len(), ear.vertices.len());
                        let expected = ear.groups.iter().filter(|g| mask & (1 << g.part) == 0)
                            .map(|g|(g.part,g.triangles.len())).collect::<Vec<_>>();
                        let actual = current.groups.iter().map(|g|(g.part,g.triangles.len())).collect::<Vec<_>>();
                        assert_eq!(actual, expected, "head {} face {race}/{face}", ids[0]);
                    }
                }
            }
        }
    }


    /// Point 2 of the PC skeletons anchors the name plate: bone 0, (0, -h, 0) with h by race.
    #[test]
    fn plate_points() {
        let Ok(index) = crate::dat::DatIndex::open(&crate::config::Config::load().ffxi_dir()) else { return };
        for (file, h) in [(7072u32, 2.0f32), (16600, 2.4), (26352, 2.6)] {
            let Ok(d) = index.read(file) else { return };
            let skel = super::load_file(&d).unwrap().skeleton.unwrap();
            let (bone, t) = skel.points[2];
            assert_eq!(bone, 0, "file {file}");
            assert!((t.y + h).abs() < 1e-3 && t.x.abs() < 1e-3, "file {file}: {t}");
        }
    }

    /// The effect sizes (FUN_100d08e0 / 09b0 / 0a80) are box 0's extents over 1.7 / 1.9 / 1.9: about 1 for a Hume.
    #[test]
    fn effect_sizes_near_one_for_a_hume() {
        let Ok(index) = crate::dat::DatIndex::open(&crate::config::Config::load().ffxi_dir()) else { return };
        for file in [7072u32, 16600, 19776, 26352] {
            let Ok(d) = index.read(file) else { return };
            let skel = super::load_file(&d).unwrap().skeleton.unwrap();
            let [b0, b1, b2, b3, b4, b5] = skel.boxes[0];
            println!("file {file}: {:.2} {:.2} {:.2}", (b2 - b3) / 1.7, (b1 - b0) / 1.9, (b4 - b5) / 1.9);
        }
        let skel = super::load_file(&index.read(7072).unwrap()).unwrap().skeleton.unwrap();
        let [b0, b1, b2, b3, ..] = skel.boxes[0];
        assert!(((b2 - b3) / 1.7 - 1.0).abs() < 0.3 && ((b1 - b0) / 1.9 - 1.0).abs() < 0.3, "{:?}", skel.boxes[0]);
    }

    /// First person's eye (FUN_10020ba0): attach point 12 sits at head height in every PC's rest pose.
    #[test]
    fn eye_points() {
        let Ok(index) = crate::dat::DatIndex::open(&crate::config::Config::load().ffxi_dir()) else { return };
        for (file, lo, hi) in [(7072u32, 1.4f32, 2.1), (16600, 1.7, 2.5), (19776, 0.7, 1.4), (26352, 1.8, 2.7)] {
            let Ok(d) = index.read(file) else { return };
            let skel = super::load_file(&d).unwrap().skeleton.unwrap();
            let rest = super::pose(&skel, &[]);
            let (bone, off) = skel.points[12];
            let h = -rest[bone as usize].at(off).y;
            println!("file {file}: point 12 bone {bone} height {h:.2}");
            assert!((lo..hi).contains(&h), "file {file}: {h}");
        }
    }

    /// A Taru's thinking loop (th1, event motion file 32752) over the idle under it: the idle keys bone 2 (its hip
    /// sway) and th10 marks bone 2 with bit 31, which in a legs chunk still writes the bone. The feet stay put
    /// whatever frame the idle is on.
    #[test]
    fn legs_chunk_flagged_tracks_cover_the_idle() {
        let Ok(index) = crate::dat::DatIndex::open(&crate::config::Config::load().ffxi_dir()) else { return };
        let (Ok(skel), Ok(ev)) = (index.read(19776), index.read(32752)) else { return };
        let base = super::load_file(&skel).unwrap();
        let ev = super::load_file(&ev).unwrap();
        let skel = base.skeleton.unwrap();
        let find = |list: &[super::Animation], n: &str| list.iter().find(|a| a.name == n).cloned().unwrap();
        let (idl, th1) = (find(&base.animations, "idl0"), find(&ev.animations, "th10"));
        assert!(th1.tracks.iter().any(|t| t.bone == 2), "th10 keeps its flagged bone 2 track");
        let foot = |f: f32| super::pose(&skel, &[(&idl, f), (&th1, 4.0)])[77].t;
        let first = foot(0.0);
        for f in 1..idl.frames {
            assert!(foot(f as f32).distance(first) < 1e-3, "idle frame {f}: {:?} vs {first:?}", foot(f as f32));
        }
    }

    /// Two looks of a race share its parsed motions and packed set, which match a fresh parse of the skeleton file.
    #[test]
    fn race_files_shared() {
        use super::{Look, load_character, load_file};
        use crate::dat::animpack::pack;
        let Ok(index) = crate::dat::DatIndex::open(&crate::config::Config::load().ffxi_dir()) else { return };
        let (a, b) =
            (Look { race: 1, body: 8, ..Default::default() }, Look { race: 1, head: 3, body: 8, ..Default::default() });
        let (Ok(mut x), Ok(mut y)) = (load_character(&index, &a), load_character(&index, &b)) else { return };
        x.prepare();
        y.prepare();
        assert!(std::sync::Arc::ptr_eq(&x.animations[0].tracks, &y.animations[0].tracks));
        assert!(std::sync::Arc::ptr_eq(x.packed.as_ref().unwrap(), y.packed.as_ref().unwrap()));
        let fresh = load_file(&index.read(7072).unwrap()).unwrap().animations;
        assert_eq!(pack(&fresh).words, pack(&x.animations[..fresh.len()]).words);
    }

    /// Every PC skeleton's head look: head (0.24, 0.16, 0.5), neck (0.16, 0.06, 0.5); points 3 / 7 head / neck.
    #[test]
    fn look_limits() {
        let Ok(index) = crate::dat::DatIndex::open(&crate::config::Config::load().ffxi_dir()) else { return };
        for (file, head) in [(7072u32, 51u16), (10248, 29), (19776, 6), (26352, 39)] {
            let Ok(d) = index.read(file) else { return };
            let skel = super::load_file(&d).unwrap().skeleton.unwrap();
            assert_eq!(skel.look_limits, [[0.24, 0.16, 0.5], [0.16, 0.06, 0.5]], "file {file}");
            assert_eq!((skel.points[3].0, skel.points[7].0), (head, head - 1), "file {file}");
        }
    }

    #[test]
    fn hidden_parts_table() {
        assert_eq!(super::hidden_parts(0), 0);
        assert_eq!(super::hidden_parts(4), 0b1110);
        assert_eq!(super::hidden_parts(5), 0b1_0001_1110);
        assert_eq!(super::hidden_parts(0x32), 1 << 6);
        assert_eq!(super::hidden_parts(0x31), 0);
    }

    /// Hume F face 2 (file 10258: parts 1, 3, 4 and two part-4 records turned 8) and starting gear (hands part 5,
    /// legs part 6, feet part 7, feet 8 = 0x32): each code family drops what it covers and nothing else.
    #[test]
    fn covered_parts_are_dropped() {
        let Ok(index) = crate::dat::DatIndex::open(&crate::config::Config::load().ffxi_dir()) else { return };
        let look = |head, body, legs| super::Look {
            race: 2,
            face: 2,
            head,
            body,
            hands: 8,
            legs,
            feet: 8,
            ..Default::default()
        };
        let parts = |l| -> Vec<u8> {
            let ch = super::load_character(&index, &l).unwrap();
            let mut v: Vec<u8> = ch.parts.iter().flat_map(|p| p.groups.iter().map(|g| g.part)).collect();
            v.sort();
            v.dedup();
            v
        };
        // Feet 8 (0x32) already takes the legs' part 6.
        assert_eq!(parts(look(0, 8, 8)), [0, 1, 3, 4, 5, 7, 8]);
        // Helm 230 (4): face parts 1..3.
        assert_eq!(parts(look(230, 8, 8)), [0, 4, 5, 7, 8]);
        // Head 22 (5): every face part.
        assert_eq!(parts(look(22, 8, 8)), [0, 5, 7]);
        // Body 3 (a hood 4, sleeves 0x12): face parts 1..3 and the hands' part 5.
        assert_eq!(parts(look(0, 3, 8)), [0, 4, 7, 8]);
        // Body 17 (0x12): the hands' part 5.
        assert_eq!(parts(look(0, 17, 8)), [0, 1, 3, 4, 7, 8]);
        // Legs 3 (0x22): the feet's part 7.
        assert_eq!(parts(look(0, 8, 3)), [0, 1, 3, 4, 5, 8]);
    }
}



include!("rim.rs");

include!("feather.rs");

// Copy a single matching patch between two 1024Ãƒâ€šÃ‚Â² HD atlases. Do not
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
                dst[i..i+4].copy_from_slice(&src[i..i+4]);
            }
        }
    }
}
