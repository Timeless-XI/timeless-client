// Offsets in millimetres, in the local head and lid bone planes.
// Duplicate rim points on the skin, lash and eye must travel together.
fn sculpt_rim(part: &mut MeshPart, race: u8) {
    let (count, edits, arcs): (
        usize,
        &[(&[usize], f32, f32)],
        &[(&[usize], &[usize], f32, f32)],
    ) = match race {
        1 => (
            144,
            &[
                (&[69, 70, 71], 0.45, 1.65),
                (&[72, 73, 74], -0.45, 1.25),
                (&[88, 89, 90], -2.1, 1.4),
                (&[22, 23], 0.85, 1.75),
                (&[105, 106], 1.6, 1.5),
                (&[107, 108], 1.9, 1.4),
                (&[68], 0.4, 1.2),
                (&[135], -0.3, -0.65),
                (&[136], 1.65, 0.15),
                // Separate eyebrow strip. Ease its pitch at the nose.
                (&[95], 3.35, -0.7),
                (&[93, 94], 2.2, -0.65),
                (&[91, 92], -0.45, -0.1),
                (&[49], 0.2, -0.6),
            ],
            &[
                (&[69, 70, 71], &[88, 89, 90], 1.25, -0.85),
                (&[69, 70, 71], &[72, 73, 74], 0.95, -0.6),
                (&[22, 23], &[105, 106], -0.85, -0.55),
                (&[22, 23], &[107, 108], -1.0, -0.8),
                (&[69, 70, 71], &[22, 23], 0.0, -1.08),
                (&[69, 70, 71], &[135], 0.0, 0.85),
                (&[22, 23], &[49], 0.0, 0.45),
                (&[69, 70, 71], &[68], 0.25, -0.6),
            ],
        ),
        3 => (
            149,
            &[
                (&[139, 140, 141], 2.0, 1.9),
                (&[142, 143, 144], -1.9, 2.4),
                (&[136, 137, 138], -0.7, 1.1),
                (&[53, 54], 0.5, 1.8),
                (&[55, 56], 1.9, 1.8),
                (&[57, 58], 1.0, 1.0),
                (&[146], 2.1, 1.6),
                (&[30, 32], 0.8, -1.0),
                (&[8, 9], 0.0, 0.0),
            ],
            &[
                (&[139, 140, 141], &[136, 137, 138], 1.25, -0.85),
                (&[139, 140, 141], &[142, 143, 144], 0.95, -0.6),
                (&[53, 54], &[55, 56], -0.85, -0.55),
                (&[53, 54], &[57, 58], -1.0, -0.8),
                (&[139, 140, 141], &[53, 54], 0.0, -1.08),
                (&[139, 140, 141], &[30, 32], 0.0, 0.85),
                (&[53, 54], &[8, 9], 0.0, 0.45),
                (&[139, 140, 141], &[146], 0.25, -0.6),
            ],
        ),
        7 => (
            150,
            &[
                (&[123, 124, 125], -1.1, 2.8),
                (&[126, 127, 128], -3.0, 1.9),
                (&[120, 121, 122], -1.7, 1.4),
                (&[107, 108], 2.1, 2.3),
                (&[139, 140], 2.6, 1.8),
                (&[137, 138], 3.3, 1.2),
                (&[129], -1.0, 2.0),
                (&[18], 0.3, -0.7),
            ],
            &[
                (&[123, 124, 125], &[120, 121, 122], 1.25, -0.85),
                (&[123, 124, 125], &[126, 127, 128], 0.95, -0.6),
                (&[107, 108], &[139, 140], -0.85, -0.55),
                (&[107, 108], &[137, 138], -1.0, -0.8),
                (&[123, 124, 125], &[107, 108], 0.0, -1.08),
                (&[123, 124, 125], &[18], 0.0, 0.85),
                (&[123, 124, 125], &[129], 0.25, -0.6),
                (&[123, 124, 125], &[137, 138], 0.3, -0.95),
            ],
        ),
        8 => (
            113,
            &[
                (&[74, 75], -0.8, 2.7),
                (&[96, 110], -4.4, 2.0),
                (&[107, 111], -4.7, 1.6),
                (&[57, 66], 0.2, 2.1),
                (&[56, 67], 1.2, 1.7),
                (&[58, 68], -1.1, 1.3),
                (&[45], 0.3, -0.7),
            ],
            &[
                (&[74, 75], &[107, 111], 1.25, -0.85),
                (&[74, 75], &[96, 110], 0.95, -0.6),
                (&[57, 66], &[56, 67], -0.85, -0.55),
                (&[57, 66], &[58, 68], -1.0, -0.8),
                (&[74, 75], &[57, 66], 0.0, -1.08),
                (&[57, 66], &[45], 0.0, 0.45),
            ],
        ),
        _ => return,
    };
    if part.cloth || part.vertices.len() != count {
        return;
    }
    for &(ids, x, y) in edits {
        for &id in ids {
            for v in &mut part.vertices[id] {
                v.pos += Vec3::new(x, y, 0.) * (0.001 * v.weight);
            }
        }
    }
    // Retract the tip of the lash card along its local lateral axis.
    // Scaling keeps the opposite side mirrored.
    if race == 1 || race == 7 {
        let tip = if race == 1 { 76 } else { 54 };
        for v in &mut part.vertices[tip] {
            v.pos.z *= if race == 1 { 0.72 } else { 0.80 };
            v.pos.x += 0.002 * v.weight;
        }
    }
    // Raise the lip of the opening relative to the cornea. Move all
    // copies together, tapering the relief toward the two canthi.
    for (set, relief) in edits
        .iter()
        .take(6)
        .zip([0.74, 0.22, 0.27, 0.48, 0.16, 0.18])
    {
        for &id in set.0 {
            for v in &mut part.vertices[id] {
                v.pos.y -= relief * 0.001 * v.weight;
            }
        }
    }
    // Evaluate a quadratic triangular patch at uniform barycentric intervals.
    // This keeps the iris parameterization continuous across the lid arcs.
    for group in &mut part.groups {
        for tri in std::mem::take(&mut group.triangles) {
            let bends: [Vec3; 3] = std::array::from_fn(|i| {
                let a = tri[i].vertex as usize;
                let b = tri[(i + 1) % 3].vertex as usize;
                arcs.iter()
                    .find_map(|&(l, r, x, y)| {
                        ((l.contains(&a) && r.contains(&b)) || (r.contains(&a) && l.contains(&b)))
                            .then_some(Vec3::new(x, y, 0.) * 0.004)
                    })
                    .unwrap_or(Vec3::ZERO)
            });
            if bends.iter().all(|v| *v == Vec3::ZERO) {
                group.triangles.push(tri);
                continue;
            }
            let mut bones = vec![];
            for corner in tri {
                for inf in &part.vertices[corner.vertex as usize] {
                    if !bones.contains(&inf.bone) {
                        bones.push(inf.bone)
                    }
                }
            }
            if bones.len() > 2 {
                group.triangles.push(tri);
                continue;
            }
            const N: usize = 4;
            let mut grid = [[tri[0]; N + 1]; N + 1];
            for i in 0..=N {
                for j in 0..=N - i {
                    let b = [N - i - j, i, j].map(|v| v as f32 / N as f32);
                    if let Some(k) = b.iter().position(|w| *w == 1.) {
                        grid[i][j] = tri[k];
                        continue;
                    }
                    let delta =
                        bends[0] * b[0] * b[1] + bends[1] * b[1] * b[2] + bends[2] * b[2] * b[0];
                    let mut out = vec![];
                    for &bone in &bones {
                        let mut v = Influence {
                            bone,
                            ..Default::default()
                        };
                        for k in 0..3 {
                            for s in &part.vertices[tri[k].vertex as usize] {
                                if s.bone != bone {
                                    continue;
                                }
                                v.pos += s.pos * b[k];
                                v.weight += s.weight * b[k];
                                v.normal += s.normal * b[k];
                            }
                        }
                        v.pos += delta * v.weight;
                        if v.weight > 0. {
                            out.push(v)
                        }
                    }
                    let vertex = part.vertices.len() as u16;
                    part.vertices.push(out);
                    grid[i][j] = Corner {
                        vertex,
                        uv: std::array::from_fn(|axis| {
                            (0..3).map(|k| tri[k].uv[axis] * b[k]).sum()
                        }),
                    };
                }
            }
            // Preserve straight boundary edges intact where the adjoining
            // cheek or brow triangle has no tessellation. Avoid raster cracks.
            let mut emit = |t: [Corner; 3]| {
                if (0..3).all(|k| t[k].vertex != t[(k + 1) % 3].vertex) {
                    group.triangles.push(t)
                }
            };
            let edge = |k: usize, j: usize| match k {
                0 => (j, 0),
                1 => (N - j, j),
                _ => (0, N - j),
            };
            if bends.iter().filter(|v| **v != Vec3::ZERO).count() == 1 {
                let k = bends.iter().position(|v| *v != Vec3::ZERO).unwrap();
                for j in 0..N {
                    let (x, y) = edge(k, j);
                    let (u, v) = edge(k, j + 1);
                    emit([grid[x][y], grid[u][v], tri[(k + 2) % 3]]);
                }
                continue;
            }
            for k in 0..3 {
                if bends[k] != Vec3::ZERO {
                    continue;
                }
                for j in 1..N {
                    let (x, y) = edge(k, j);
                    grid[x][y] = tri[(k + usize::from(j > N / 2)) % 3];
                }
            }
            for i in 0..N {
                for j in 0..N - i {
                    emit([grid[i][j], grid[i + 1][j], grid[i][j + 1]]);
                    if i + j + 1 < N {
                        emit([grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]])
                    }
                }
            }
        }
    }
}
