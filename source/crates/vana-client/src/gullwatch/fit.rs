//! Local atlas registration for Hume 3. Two small triangles by the jaw
//! on the positive half of this head borrow a patch of white hair.
//! Confirm model, material, topology and both old UVs before reconciling
//! the two halves. Keep the original indices, orientation and vertices.
use crate::dat::character::Character;
pub(super) fn jaw(ch: &mut Character) {
    let Some(face) = ch.face_texture.as_ref() else {
        return;
    };
    if !face.ends_with("hm_h71_2") || ch.parts.len() < 2 {
        return;
    }
    let (left, rest) = ch.parts.split_at_mut(1);
    let (Some(source), Some(dest)) = (left[0].groups.get(2), rest[0].groups.get_mut(2)) else {
        return;
    };
    if &source.texture != face || &dest.texture != face {
        return;
    }
    let patch = [
        (14, [78, 127, 126], [[379., 530.], [447., 773.], [500., 545.]], [[304., 760.], [392., 888.], [240., 864.]]),
        (27, [137, 6, 126], [[305., 525.], [373., 525.], [289., 427.]], [[432., 912.], [392., 888.], [448., 784.]]),
    ];
    for (i, verts, uv, before) in patch {
        let (Some(src), Some(dst)) = (source.triangles.get(i), dest.triangles.get(i)) else { return };
        if dst.map(|v| v.vertex) != verts || src.map(|v| v.vertex) != [verts[0], verts[2], verts[1]] {
            return;
        }
        for j in 0..3 {
            for k in 0..2 {
                if (dst[j].uv[k] * 1024. - uv[j][k]).abs() > 1.2 || (src[j].uv[k] * 1024. - before[j][k]).abs() > 1.2 {
                    return;
                }
            }
        }
    }
    for (i, _, _, _) in patch {
        for (j, l) in [0, 2, 1].into_iter().enumerate() {
            dest.triangles[i][j].uv = source.triangles[i][l].uv;
        }
    }
    println!("Hume 3 jaw aligned to cheek UV, both panels verified.");
}
