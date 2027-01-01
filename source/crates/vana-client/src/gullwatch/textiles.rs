//! Resolve the game artist's materials by source name in the local reader.
//! Nothing gets extracted into a mod folder. The preview only holds the
//! working set in memory and the installed game is always opened read-only.
use super::{atelier::Sheet, library, mesh::*};
use crate::dat::{DatIndex, zone::ZoneScene};
use anyhow::{Context, Result};
use glam::{Vec3, vec3};
pub fn prepare(idx: &DatIndex, palette: &mut Sheet) -> Result<()> {
    for (id, set) in [
        (
            50,
            &[
                (0, "yu"),
                (1, "yy2"),
                (20, "gun_do02"),
                (21, "che"),
                (22, "tap2"),
                (23, "hmon"),
                (24, "seatex"),
                (48, "ga"),
                (49, "shiro"),
                (50, "gun_do00"),
                (71, "gz_w_01"),
                (72, "gz_wf_01"),
                (79, "gun_umi"),
            ][..],
        ),
        (230, &[(2, "kabe"), (28, "jimeni_2"), (29, "yane_0")]),
        (
            231,
            &[
                (3, "san_kaa0"),
                (4, "san_yan0"),
                (5, "san_yan1"),
                (6, "san_d_t2"),
                (19, "sh_w01c"),
                (51, "san_kaa2"),
                (52, "san_kaa4"),
                (53, "san_kaa5"),
                (54, "san_mado"),
                (55, "san_rer3"),
                (56, "san_tetu"),
                (57, "san_siba"),
                (58, "san_ston"),
                (59, "san_g_y1"),
                (60, "san_shp2"),
                (61, "san_funs"),
                (62, "san_kab3"),
                (68, "san_kab0"),
                (69, "san_kab1"),
                (70, "san_yuk0"),
                (78, "san_d_y0"),
            ],
        ),
        (
            238,
            &[
                (7, "t_win20a"),
                (9, "t_win06a"),
                (10, "t_win23a"),
                (12, "win_k04c"),
                (13, "win_ku02"),
                (14, "win_w01c"),
                (15, "t_win02a"),
                (16, "yasi_01c"),
                (17, "win_w08c"),
                (18, "win_w07c"),
                (27, "t_win21a"),
            ],
        ),
        (130, &[(64, "tur_tar2"), (65, "tur_tare"), (66, "tu_wl01c"), (67, "tu_l02")]),
        (108, &[(8, "con_wk1"), (11, "con_frg1"), (26, "con_wk2")]),
    ] {
        let scene = library::scene(idx, id)?;
        for &(tile, name) in set {
            let tex = scene
                .textures
                .iter()
                .find(|t| t.name.split_ascii_whitespace().last() == Some(name))
                .with_context(|| format!("missing local material {id} / {name}"))?;
            palette.sample(tile, tex);
        }
    }
    Ok(())
}
pub fn paradox(idx: &DatIndex, palette: &mut Sheet, town: Option<&mut Builder>) -> Result<()> {
    let src = library::scene(idx, 36)?;
    let tex = src.textures.iter().find(|t| t.name.ends_with("spclr")).context("Empyreal Paradox crystal surface")?;
    palette.sample(25, tex);
    for (tile, name) in [(73, "yuka"), (74, "sin_cube"), (75, "door2"), (76, "eavi"), (77, "epoc")] {
        let t = src
            .textures
            .iter()
            .find(|t| t.name.split_ascii_whitespace().last() == Some(name))
            .with_context(|| format!("missing Paradox surface {name}"))?;
        palette.sample(tile, t);
    }
    if let Some(b) = town {
        set_piece(&src, "bc2crstl", b)?;
    }
    Ok(())
}
fn set_piece(src: &ZoneScene, name: &str, b: &mut Builder) -> Result<()> {
    let m =
        src.meshes.iter().find(|m| m.name.trim() == name).context("Mothercrystal is missing from this installation")?;
    let mut lo = Vec3::splat(1e5);
    let mut hi = -lo;
    for group in &m.models {
        for vert in &group.vertices {
            let point = game(Vec3::from(vert.pos));
            lo = lo.min(point);
            hi = hi.max(point);
        }
    }
    let mid = (lo + hi) * 0.5;
    let dims = hi - lo;
    let size = 6.64 / dims.y;
    let mut count = 0usize;
    for model in &m.models {
        let draw = |tri: &[u16], b: &mut Builder| -> usize {
            if tri.len() != 3 {
                return 0;
            }
            let v = [tri[0], tri[1], tri[2]].map(|j| &model.vertices[j as usize]);
            let points = v.map(|vert| game(Vec3::from(vert.pos)) - mid);
            let Some(mut n) = (points[1] - points[0]).cross(points[2] - points[0]).try_normalize() else { return 0 };
            let bary = (points[0] + points[1] + points[2]) / 3.;
            if n.dot(bary) < 0. {
                n = -n
            }
            let blue = 0.5 + 0.5 * ((bary.x * 1.38 + 0.25 * bary.y + 0.69 * bary.z) * size).sin();
            let c = tint(if n.x > 0. { 0x1ca0d5ec } else { 0x1c84badf }, 0.86 + 0.18 * blue);
            b.mapped(&points.map(|p| p * size + vec3(0., 8.82, 0.)), n, c, &v.map(|v| v.uv));
            1
        };
        if model.strip {
            for tri in model.indices.windows(3) {
                count += draw(tri, b);
            }
        } else {
            for tri in model.indices.chunks_exact(3) {
                count += draw(tri, b);
            }
        }
    }
    anyhow::ensure!(count > 0, "empty Mothercrystal mesh");
    println!("Mothercrystal {name}, {count} faces, original dimensions {dims:.2}, fountain scale {size:.4}");
    Ok(())
}
