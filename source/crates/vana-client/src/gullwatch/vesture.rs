//! Parade coats and personal belongings. These are private to the eight
//! residents. The studio fits each pattern to an actual, posed silhouette
//! (including shoulders and the stagger of the feet). Convert back to
//! weighted joint-local coordinates once. This keeps the game's native
//! animation, depth pass, skinning and texture filtering intact.
use crate::dat::{
    character::{self, Character, Corner, Group, Influence, MeshPart},
    zone::Texture,
};
use glam::{Vec3, vec3};
use std::io::Read;

struct Cloth<'a>(&'a [u8]);
impl<'a> Cloth<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn short(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }
    fn float(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?)).filter(|x| x.is_finite())
    }
    fn point(&mut self) -> Option<Vec3> {
        Some(vec3(self.float()?, self.float()?, self.float()?))
    }
}

fn read_cut(ch: &Character, index: usize, code: &str, data: &[u8]) -> Option<(MeshPart, Vec<Texture>)> {
    let mut decompressed = vec![];
    flate2::read::ZlibDecoder::new(data).take(48 * 1024 * 1024).read_to_end(&mut decompressed).ok()?;
    let mut r = Cloth(&decompressed);
    if r.take(4)? != b"WVT1" || r.short()? as usize != index {
        return None;
    }
    let n = r.short()? as usize;
    let groups = r.short()? as usize;
    if n < 3 || !(1..=24).contains(&groups) {
        return None;
    }
    let mut m = MeshPart {
        name: format!("Watch • {code}"),
        mirrored: false,
        vertices: Vec::with_capacity(n),
        groups: vec![],
        cloth: false,
        sim: None,
        hides: 0,
    };
    let idle: Vec<_> = ch.find_animations("idl").into_iter().map(|a| (a, 0.)).collect();
    let bones = character::pose(&ch.skeleton, &idle);
    let mut uv = Vec::with_capacity(n);
    for _ in 0..n {
        let p = r.point()?;
        let dir = r.point()?.try_normalize()?;
        let coords = [r.float()?, r.float()?];
        let mix = r.float()?;
        let joint = r.take(2)?;
        // The optician measures frames directly in the socket's coordinate
        // system. 255 in the unused slot distinguishes this from a fitting
        // on the posed body. No second joint is accessed for those points.
        let direct = joint[1] == 255 && mix == 0.;
        if direct && !(index == 3 && joint[0] == 7) {
            return None;
        }
        if !(0.0..=1.0).contains(&mix) || p.abs().max_element() > 3.5 || coords.iter().any(|x| x.abs() > 512.) {
            return None;
        }
        let mut influences = Vec::with_capacity(if mix > 0. { 2 } else { 1 });
        for (joint, weight) in [(joint[0], 1. - mix), (joint[1], mix)] {
            if weight <= 0. {
                continue;
            }
            let bone = joint as usize;
            let b = bones.get(bone)?;
            let inv = b.q.conjugate();
            let pos = if direct { p / b.s } else { (inv * (p - b.t)) / b.s * weight };
            let normal = if direct { dir } else { inv * dir * weight };
            if !pos.is_finite() {
                return None;
            }
            influences.push(Influence { bone, pos, normal, weight });
        }
        m.vertices.push(influences);
        uv.push(coords);
    }
    let mut atlas = vec![];
    for _ in 0..groups {
        let craft = r.short()?;
        let w = r.short()? as u32;
        let h = r.short()? as u32;
        let nt = r.short()? as usize;
        if !(10..=155).contains(&craft) || craft == 16 || w > 2048 || h > 2048 || nt == 0 {
            return None;
        }
        let texture = format!("Lucent/{craft}");
        // A setting and its dress may use the same enamel.
        if craft >= 17 {
            if !w.is_power_of_two() || !h.is_power_of_two() || m.groups.iter().any(|g| g.texture == texture) {
                return None;
            }
            let t = r.take((w * h * 4) as usize)?;
            atlas.push(Texture::new(texture.clone(), 0, w, h, t.to_vec()));
        } else if w + h != 0 {
            return None;
        }
        let mut triangles = Vec::with_capacity(nt);
        for _ in 0..nt {
            let mut corner = || {
                let vertex = r.short()?;
                Some(Corner { vertex, uv: *uv.get(vertex as usize)? })
            };
            triangles.push([corner()?, corner()?, corner()?]);
        }
        m.groups.push(Group { texture, triangles, light: 1., part: 0 });
    }
    (r.0.is_empty() && atlas.len() + ch.textures.len() < 64).then_some((m, atlas))
}

// The travelling Elvaan shares the 99-joint Elvaan frame. Her lower
// boot and gauntlet cells differ from Oriel's. Check both sides before
// modifying this single private copy of the character.
fn traveller(ch: &mut Character) {
    if ch.skeleton.bones.len() != 99 || !ch.face_texture.as_deref().is_some_and(|s| s.ends_with("ef_h61_2")) {
        return;
    }
    let Some(pair) = ch.parts.get(9..=10) else { return };
    for part in pair {
        if !part.groups.iter().all(|g| g.texture == "Lucent/4")
            || part.groups.iter().map(|g| g.triangles.len()).collect::<Vec<_>>() != [12, 1, 28, 24]
        {
            eprintln!("Traveller boot registration changed.");
            return;
        }
    }
    let data = include_bytes!("watch-coats/9.wlt");
    let Some((piece, atlas)) = read_cut(ch, 9, "Keeper of the high stair", data) else { return };
    if piece.groups.len() != 4
        || piece
            .groups
            .iter()
            .any(|p| !matches!(p.texture.as_str(), "Lucent/76" | "Lucent/77" | "Lucent/78" | "Lucent/79"))
        || atlas.iter().any(|t| ch.textures.iter().any(|a| a.name == t.name))
    {
        return;
    }
    // Both lasts in one mesh with their own ankle, toe and calf handles.
    // Tests still measure every drawn edge using the same two part slots.
    println!("Traveller fitted, {} vertices, two walking boots.", piece.vertices.len());
    ch.parts[9] = piece;
    ch.parts[10].vertices.clear();
    ch.parts[10].groups.clear();
    ch.textures.extend(atlas);
    gloves(ch, 2, "Traveller");
}
// Take in the coat and its trim in one common rest pose. Scaling the
// skeleton would resize the portrait and gloves, and move the wrists.
fn fit_oriel(ch: &mut Character) {
    let idle: Vec<_> = ch.find_animations("idl").into_iter().map(|a| (a, 0.)).collect();
    let bones = character::pose(&ch.skeleton, &idle);
    let smooth = |v: f32| {
        let t = v.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    for part in &mut ch.parts {
        if !part.name.starts_with("Watch • ") && part.name != "Keeper seal"
            && !part.groups.iter().any(|g| g.texture == "Lucent/1") {
            continue;
        }
        for vertex in &mut part.vertices {
            if vertex.iter().any(|v| v.bone >= bones.len() || v.weight <= 0.) { continue; }
            let p: Vec3 = vertex.iter().map(|v| bones[v.bone].at(v.pos / v.weight) * v.weight).sum();
            let h = -p.y;
            let fit = smooth((h - 0.59) / 0.46) * smooth((1.73 - h) / 0.18);
            let fore = smooth((1.29 - h) / 0.31);
            let sleeve = smooth((p.z.abs() - 0.181 - 0.081 * fore) / 0.083);
            let axis = vec3(0.081 * fore, p.y, p.z.signum() * (0.233 + 0.134 * fore));
            let waist = vec3(p.x * 0.115, 0., p.z * 0.089) * fit;
            let taper = smooth((h - 0.86) / 0.145) * smooth((1.64 - h) / 0.14);
            let arm = (p - axis) * (0.144 * taper);
            let change = -waist.lerp(arm, sleeve);
            for v in vertex {
                let b = &bones[v.bone];
                v.pos += (b.q.conjugate() * change) / b.s * v.weight;
            }
        }
    }
}

pub(super) fn dress(ch: &mut Character, i: usize) {
    if i == 9 {
        traveller(ch);
        return;
    }
    let (name, code, coat): (&str, &str, &[u8]) = match i {
        1 => ("Maera", "tl_h04hd", include_bytes!("watch-coats/1.wvt")),
        2 => ("Oriel", "ef_h81_1", include_bytes!("watch-coats/2.wvt")),
        3 => ("Iorin", "tl_h81_1", include_bytes!("watch-coats/3.wvt")),
        4 => ("Copper Palm", "gl_hed_4", include_bytes!("watch-coats/4.wvt")),
        5 => ("Kekeli", "tl_h61_1", include_bytes!("watch-coats/5.wvt")),
        6 => ("Nara", "hf_h21_1", include_bytes!("watch-coats/6.wvt")),
        7 => ("Avelain", "em_h31_2", include_bytes!("watch-coats/7.wvt")),
        8 => ("Tem", "hm_h71_2", include_bytes!("watch-coats/8.wvt")),
        _ => return,
    };
    if !ch.face_texture.as_deref().is_some_and(|t| t.ends_with(code)) {
        return;
    }
    let data = coat;
    if data.is_empty() {
        return;
    }
    if let Some((m, atlas)) = read_cut(ch, i, name, data) {
        println!(
            "Vesture: {name}, {} vertices, {} triangles in {} materials",
            m.vertices.len(),
            m.groups.iter().map(|g| g.triangles.len()).sum::<usize>(),
            m.groups.len()
        );
        if i == 2 && atlas.iter().any(|t| t.name == "Lucent/80") {
            let mut fitted = vec![];
            let mut counts = [0; 2];
            for (a, part) in ch.parts.iter().enumerate() {
                for (b, group) in part.groups.iter().enumerate() {
                    if group.texture != "Lucent/1" {
                        continue;
                    }
                    let mut kept = Vec::new();
                    for &triangle in &group.triangles {
                        let side = [72, 86].iter().position(|&j| {
                            triangle.iter().all(|c| {
                                part.vertices[c.vertex as usize]
                                    .first()
                                    .is_some_and(|bone| bone.bone == j || bone.bone == j + 1)
                            })
                        });
                        if let Some(h) = side {
                            counts[h] += 1;
                        } else {
                            kept.push(triangle);
                        }
                    }
                    if kept.len() != group.triangles.len() {
                        fitted.push((a, b, kept));
                    }
                }
            }
            // Protect against a different costume sharing the face slot.
            if counts != [145, 145] {
                eprintln!("Original sleeve measurements changed, {counts:?}");
                return;
            }
            for (a, b, kept) in fitted {
                ch.parts[a].groups[b].triangles = kept;
            }
            println!("Double sleeves fitted at both original shoulder seams.");
        }
        ch.parts.push(m);
        ch.textures.extend(atlas);
        if i == 2 { fit_oriel(ch); }
        gloves(ch, i, name);
        welts(ch, i, name);
    } else {
        eprintln!("Invalid pattern on {name}, original coat kept.")
    }
}

// Keep the existing cuff. Only the resident's two separate hand sections
// get fitted pieces. Check the two forearm anchors, material and triangle
// counts before altering either one. A different body or failed load is
// deliberately a no-op. This code is never called on a visitor.
fn gloves(ch: &mut Character, i: usize, name: &str) {
    let (fore, total, expected, data): ([usize; 2], usize, usize, &[u8]) = match i {
        1 => ([57, 72], 174, 14, include_bytes!("watch-coats/1.glv")),
        2 if name == "Traveller" => ([87, 73], 173, 9, include_bytes!("watch-coats/2.glv")),
        2 => ([87, 73], 172, 14, include_bytes!("watch-coats/2.glv")),
        3 => ([21, 35], 130, 38, include_bytes!("watch-coats/3.glv")),
        4 => ([65, 52], 223, 68, include_bytes!("watch-coats/4.glv")),
        5 => ([21, 35], 130, 38, include_bytes!("watch-coats/5.glv")),
        6 => ([46, 61], 204, 46, include_bytes!("watch-coats/6.glv")),
        7 => ([60, 46], 204, 46, include_bytes!("watch-coats/7.glv")),
        8 => ([79, 65], 172, 12, include_bytes!("watch-coats/8.glv")),
        _ => return,
    };
    if data.is_empty() {
        return;
    }
    let mut fixes = vec![];
    for (j, &anchor) in fore.iter().enumerate() {
        let mut count = 0;
        let mut include = 0;
        for (m, part) in ch.parts.iter().enumerate() {
            for (g, group) in part.groups.iter().enumerate() {
                if group.texture != "Lucent/2" || group.triangles.is_empty() {
                    continue;
                }
                let is_fore = |c: &Corner| part.vertices[c.vertex as usize].first().is_some_and(|b| b.bone == anchor);
                // Different lighting groups can separate the knuckles
                // from the cuff. Match the forearm once on the whole
                // section, then include all its glove groups.
                if !part
                    .groups
                    .iter()
                    .filter(|p| p.texture == "Lucent/2")
                    .flat_map(|p| p.triangles.iter())
                    .flatten()
                    .any(is_fore)
                {
                    continue;
                }
                let kept: Vec<_> = group.triangles.iter().filter(|t| t.iter().all(is_fore)).copied().collect();
                count += group.triangles.len();
                include += kept.len();
                fixes.push((m, g, kept));
            }
        }
        if count != total || include != expected {
            eprintln!("Glove registration on {name} side {j} changed ({count}, {include}), keeping original");
            return;
        }
    }
    let n = ch.skeleton.bones.len();
    let Some(hand) = super::tendons::extend(ch, i) else {
        eprintln!("Hand joint mismatch on {name}");
        return;
    };
    let Some((mut piece, atlas)) = read_cut(ch, i, name, data) else {
        ch.skeleton.bones.truncate(n);
        eprintln!("Incomplete hand fit on {name}");
        return;
    };
    if atlas.iter().any(|t| ch.textures.iter().any(|s| s.name == t.name)) {
        ch.skeleton.bones.truncate(n);
        return;
    }
    // The fitted gloves replace the native hands. Scale the local offsets
    // of both the new digit joints and the weighted surface around each
    // wrist. Keep the stock wrists, sleeves, arm lengths and other rigs.
    if i == 2 && n == 99 && ch.skeleton.bones.len() == n + 20
        && piece.vertices.iter().flatten().all(|v| matches!(v.bone, 74 | 88 | 99..=118))
    {
        const SCALE: f32 = 1.105;
        for bone in &mut ch.skeleton.bones[n..] {
            bone.pos *= SCALE;
        }
        for v in piece.vertices.iter_mut().flatten() {
            v.pos *= SCALE;
        }
        log::debug!("Oriel: fitted both gloves and their twenty finger joints");
    }
    super::tendons::key(ch, i, hand);
    for (m, g, tris) in fixes {
        ch.parts[m].groups[g].triangles = tris;
    }
    piece.name = format!("Watch gloves • {name}");
    println!("Fitted hands: {name}, {} vertices", piece.vertices.len());
    ch.parts.push(piece);
    ch.textures.extend(atlas);
}

// The welts have their own articulation between the ankle and the toe.
// The sole and upper that were already on the model remain in place.
fn welts(ch: &mut Character, i: usize, name: &str) {
    let data: &[u8] = match i {
        1 => include_bytes!("watch-coats/1.wlt"),
        2 => include_bytes!("watch-coats/2.wlt"),
        3 => include_bytes!("watch-coats/3.wlt"),
        4 => include_bytes!("watch-coats/4.wlt"),
        5 => include_bytes!("watch-coats/5.wlt"),
        6 => include_bytes!("watch-coats/6.wlt"),
        7 => include_bytes!("watch-coats/7.wlt"),
        8 => include_bytes!("watch-coats/8.wlt"),
        _ => return,
    };
    if data.is_empty() {
        return;
    }
    if let Some((m, atlas)) = read_cut(ch, i, &format!("{name} footwear"), data)
        && m.groups.len() == 4
        && m.groups.iter().all(|g| matches!(g.texture.as_str(), "Lucent/76" | "Lucent/77" | "Lucent/78" | "Lucent/79"))
    {
        println!("Last: {name}, {} vertices", m.vertices.len());
        ch.parts.push(m);
        ch.textures.extend(atlas);
    } else {
        eprintln!("Unrecognized fittings for {name}");
    }
}
