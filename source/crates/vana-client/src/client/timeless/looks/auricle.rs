//! Unify the discontinuous UVs on the small HD Hume ears. Coordinates
//! are expressed on the ear, with x towards the rear and y down.
use super::{smoothstep, RaceFace};

type V = [f32; 4]; // texture u,v and surface x,y
fn project(p: [f32; 2], tri: &[V; 3]) -> Option<(f32, f32, f32)> {
    let [a, b, c] = *tri;
    let (s, t) = (p[0] - a[0], p[1] - a[1]);
    let (ax, ay, bx, by) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
    let det = ax * by - ay * bx;
    let u = (s * by - t * bx) / det;
    let v = (t * ax - s * ay) / det;
    let w = 1. - u - v;
    let edge = u.min(v).min(w);
    if edge < -0.045 {
        return None;
    }
    Some((
        w * a[2] + u * b[2] + v * c[2],
        w * a[3] + u * b[3] + v * c[3],
        edge,
    ))
}
fn stroke(x: f32, y: f32, line: &[[f32; 2]], width: f32) -> f32 {
    let mut best = 100.;
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let t = (((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
        let d2 = (x - a[0] - t * dx).powi(2) + (y - a[1] - t * dy).powi(2);
        if d2 < best {
            best = d2;
        }
    }
    (-best / (width * width)).exp()
}
fn relief(x: f32, y: f32) -> f32 {
    let oval =
        |u: f32, v: f32, r: f32, h: f32| (-((x - u) / r).powi(2) - ((y - v) / h).powi(2)).exp();
    let rim = stroke(
        x,
        y,
        &[
            [0.12, 0.36],
            [0.135, 0.26],
            [0.21, 0.175],
            [0.34, 0.115],
            [0.51, 0.089],
            [0.66, 0.115],
            [0.774, 0.179],
            [0.822, 0.277],
            [0.819, 0.40],
            [0.757, 0.536],
            [0.665, 0.67],
            [0.59, 0.74],
        ],
        0.048,
    );
    let inner = stroke(
        x,
        y,
        &[
            [0.235, 0.69],
            [0.398, 0.68],
            [0.531, 0.601],
            [0.593, 0.502],
            [0.565, 0.38],
            [0.47, 0.264],
        ],
        0.049,
    );
    let fork = stroke(
        x,
        y,
        &[[0.563, 0.405], [0.638, 0.328], [0.679, 0.269]],
        0.043,
    );
    let root = stroke(
        x,
        y,
        &[[0.12, 0.32], [0.204, 0.305], [0.341, 0.355], [0.398, 0.423]],
        0.045,
    );
    0.91 - 0.35 * oval(0.49, 0.365, 0.32, 0.245)
        - 0.43 * oval(0.343, 0.537, 0.18, 0.126)
        - 0.16 * oval(0.46, 0.76, 0.22, 0.075)
        + 0.275 * rim
        + 0.30 * inner
        + 0.217 * fork
        + 0.126 * root
        + 0.204 * oval(0.17, 0.536, 0.079, 0.091)
        + 0.159 * oval(0.39, 0.823, 0.18, 0.114)
        - 0.108 * oval(0.58, 0.889, 0.23, 0.084)
}
pub(super) fn prepare(f: &RaceFace, w: usize, tex: &mut [u8], a: &mut [[u8; 4]], g: &mut [u8]) {
    if (f.race,f.style,w)==(2,8,1024) && crate::render::hf8_study()>0 {return hf8_skin(tex,a);}
    if matches!(f.race, 5..=7) && w == 1024 {
        return small_ears(f, tex, a);
    }
    if matches!(f.race, 3 | 4) {
        return shells(f, w, tex, a);
    }
    let (triangles, tiles, skin): (&[[V; 3]], &[[usize; 4]], [f32; 3]) = match (f.race, f.style, w)
    {
        (1, 5, 1024) => {
            const A: V = [440., 28., 0., 0.11];
            const B: V = [464., 4., 0.69, 0.0];
            const C: V = [508., 24., 1., 0.46];
            const D: V = [496., 100., 0.75, 1.];
            const E: V = [468., 96., 0.03, 0.93];
            (
                &[[A, C, D], [A, D, E], [A, B, C]],
                &[[437, 1, 511, 104]],
                [154., 112., 81.],
            )
        }
        (2, 6, 2048) => {
            const A: V = [192., 254., 0., 0.];
            const B: V = [194., 206., 1., 0.];
            const C: V = [254., 214., 1., 1.];
            const D: V = [254., 254., 0., 1.];
            (
                &[[A, C, D], [A, B, C]],
                &[[190, 204, 256, 256]],
                [163., 120., 94.],
            )
        }
        (2, 7, 1024) => (
            &[
                [[4., 108., 0., 1.], [4., 4., 0., 0.], [80., 8., 1., 0.]],
                [[416., 8., 1., 0.], [508., 24., 1., 1.], [508., 84., 0., 1.]],
            ],
            &[[1, 1, 84, 112], [412, 4, 512, 89]],
            [159., 114., 84.],
        ),
        _ => return,
    };
    let step = w / 512;
    // Pairs of perimeter edges, from the ear and the adjoining face.
    // The lower edge lies on a separate UV island near the jaw.
    let edges = [
        ([440., 28.], [464., 4.], [492., 184.], [500., 124.]),
        ([464., 4.], [508., 24.], [500., 124.], [508., 184.]),
        ([508., 24.], [496., 100.], [264., 288.], [272., 344.]),
        ([496., 100.], [468., 96.], [52., 360.], [24., 344.]),
        ([468., 96.], [440., 28.], [216., 368.], [256., 288.]),
    ];
    for &[x0, y0, x1, y1] in tiles {
        for iy in y0 * step..y1 * step {
            for ix in x0 * step..x1 * step {
                let i = iy * w + ix;
                let uv = [
                    (ix as f32 + 0.5) / step as f32,
                    (iy as f32 + 0.5) / step as f32,
                ];
                let Some((x, y, edge)) = triangles
                    .iter()
                    .filter_map(|tri| project(uv, tri))
                    .max_by(|a, b| a.2.total_cmp(&b.2))
                else {
                    continue;
                };
                let mut border = [0.; 3];
                let mut total = 0.;
                if f.race == 1 {
                    for (a, b, c, d) in edges {
                        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                        let t = ((uv[0] - a[0]) * dx + (uv[1] - a[1]) * dy) / (dx * dx + dy * dy);
                        let t = t.clamp(0., 1.);
                        let dist = (uv[0] - a[0] - t * dx).hypot(uv[1] - a[1] - t * dy);
                        if dist > 10. {
                            continue;
                        }
                        let wgt = 1. - smoothstep(1., 10., dist);
                        let (mut u, mut v) = (c[0] + t * (d[0] - c[0]), c[1] + t * (d[1] - c[1]));
                        // Sample just inside the adjacent island, clear of its padding.
                        if c[0] == 52. {
                            u = 91. + 15. * t;
                            v = 373. + 4. * t;
                        } else if c[0] == 216. {
                            u -= 3.;
                        } else if c[0] == 264. {
                            u += 2.;
                        } else if c[0] == 492. {
                            u += 1.4;
                        } else {
                            u -= 1.4;
                        }
                        let j = (u * 2.) as usize + (v * 2.) as usize * w;
                        for k in 0..3 {
                            border[k] += wgt
                                * (if c[0] == 52. { 0.78 } else { 1. })
                                * (tex[j * 4 + k] as f32 * 0.5
                                    + tex[(j - 2) * 4 + k] as f32 * 0.25
                                    + tex[(j + 2) * 4 + k] as f32 * 0.25);
                        }
                        total += wgt;
                    }
                }
                let px = &mut tex[i * 4..i * 4 + 4];
                if px[3] < 77 || a[i][2] > 0 || a[i][3] > 0 {
                    continue;
                }
                let blend = smoothstep(-0.045, -0.005, edge);
                let (across, down) = (x, y);
                // The two female islands have a narrow, rectangular UV
                // footprint. Give the lobe room below the antihelix.
                let (x, y) = if f.race == 2 {
                    (0.023 + 0.915 * x + 0.064 * (y - 0.48), -0.015 + y * 1.008)
                } else {
                    (x + 0.09 * (y - 0.48), y)
                };
                let tone = relief(x, y);
                let grain = ((ix * 97 + iy * 151 + ix * iy * 37) % 127) as f32 / 127. - 0.5;
                let (backing, source) = if f.race == 2 {
                    let rim = ((x - 0.444 + 0.17 * (y - 0.5)).powi(2)
                        + ((y - 0.461) * 1.05).powi(2))
                    .sqrt();
                    let fall = smoothstep(0.38, 0.52, across + 0.25 * (0.3 - down));
                    // Curve the lobe into the natural sideburn, and carry
                    // the actual dyed hair down over the two upper corners.
                    let top = (1. - smoothstep(0.02, 0.164, down))
                        * (1.
                            - 0.80
                                * smoothstep(
                                    0.02,
                                    0.20,
                                    down + 0.085 - 0.6 * (across - 0.53).powi(2),
                                ));
                    let lobe = smoothstep(0.79, 0.994, down) * smoothstep(0.39, 0.70, across);
                    let into_hair = (smoothstep(0.382, 0.471, rim) * fall)
                        .max(top)
                        .max(lobe)
                        .max(smoothstep(0.858, 1., down) * smoothstep(0.22, 0.49, across));
                    let (u, v) = if f.style == 6 {
                        (158. + 30. * (across - 0.7), 87. + 71. * down)
                    } else {
                        (346. + 52. * (across - 0.76), 246. + 99. * down)
                    };
                    let j = (v * step as f32) as usize * w + (u * step as f32) as usize;
                    (into_hair, j)
                } else {
                    (0., i)
                };
                for k in 0..3 {
                    let warm = [1.034, 0.99, 0.981][k];
                    let contour = if f.race == 2 {
                        0.75 * smoothstep(0.02, 0.29, across) * (1. - smoothstep(0.79, 1.0, down))
                    } else {
                        1.
                    };
                    let mut target = skin[k]
                        * ((0.87 + (tone - 0.87) * (0.56 + 0.55 * contour)) * warm + grain * 0.021);
                    if f.race == 2 {
                        // Both panels fan into skin on the forward edge.
                        let join = 1. - smoothstep(0.006, 0.255, across);
                        let relief = skin[k] * (0.84 + 0.11 * smoothstep(0.4, 0.75, down));
                        target += (relief - target) * join;
                        target *= 1. - 0.24 * smoothstep(0.84, 1., down);
                    }
                    let amount = blend * if f.race == 1 { 0.89 } else { 0.991 };
                    let mut val = px[k] as f32 + (target - px[k] as f32) * amount;
                    if f.race == 1 && down > 0.75 {
                        let shade = skin[k] * (0.9 - 0.19 * smoothstep(0.8, 0.995, down));
                        val += (shade - val) * smoothstep(0.75, 0.99, down) * 0.66;
                    }
                    if total > 0. {
                        val += (border[k] / total - val) * total.min(1.) * blend;
                    }
                    px[k] = val.round() as u8;
                }
                if f.race == 2 {
                    a[i][0] =
                        ((1. - blend) * a[i][0] as f32 + blend * backing * 255.).round() as u8;
                    if a[i][0] > 0 {
                        g[i] = g[source].clamp(108, 154);
                        a[i][1] = a[source][1];
                    }
                }
            }
        }
    }
}

// A continuous helix and recessed channel across the open side. Coordinates
// are distances from the tip and upper rim, both in ear-length units.
fn elvaan(x: f32, y: f32) -> f32 {
    let band = |d: f32, r: f32| (-(d / r).powi(2)).exp();
    let q = x.max(0.12);
    let rim = band(y - 0.044 - 0.012 * (x * 5.).sin(), 0.04);
    let low = band(x - y - 0.065, 0.056);
    let back = band(0.95 - x - 0.12 * y * y, 0.055);
    let shelf = (0.63 + 0.138 * (x * 5.).sin()) * x - 0.021;
    let fold = band(y - shelf, 0.038) * smoothstep(0.31, 0.67, x);
    let concha = band(x - 0.8, 0.21) * band(y - 0.4, 0.168);
    let fork = band(x - 0.68 + 0.14 * y, 0.042) * band(y - 0.29, 0.142);
    let depth = smoothstep(0.11, 0.4, x)
        * smoothstep(0.02, 0.22, y / q)
        * (1. - smoothstep(0.64, 0.96, y / q));
    let tip = 1. - smoothstep(0., 0.32, x);
    let inside = 0.752 - 0.31 * depth - 0.197 * concha
        + 0.265 * rim
        + 0.172 * low
        + 0.14 * back
        + 0.271 * fold
        + 0.133 * fork;
    (inside * (1. - tip) + tip * 0.91).clamp(0.14, 1.08)
}

fn shells(f: &RaceFace, w: usize, tex: &mut [u8], a: &[[u8; 4]]) {
    let m = crate::dat::character::pinna::panels(f.race, f.style, w);
    if m.len() != 3 {
        return;
    }
    let scale = w as f32 / 512.;
    let coords = [
        [[0., 0.], [0.53, 0.53], [0.53, 0.]],
        [[0.53, 0.53], [1., 1.], [0.53, 0.]],
        [[1., 0.], [0.53, 0.], [1., 1.]],
    ];
    let mut cells = Vec::new();
    for (triangle, xy) in m.iter().zip(coords) {
        let tri: [V; 3] =
            std::array::from_fn(|j| [triangle[j][0], triangle[j][1], xy[j][0], xy[j][1]]);
        let bounds = |j: usize| {
            let d = tri.map(|v| v[j] * scale);
            ((d.into_iter().fold(w as f32, f32::min) - 3.).max(0.) as usize)
                ..((d.into_iter().fold(0., f32::max) + 4.).min(w as f32) as usize)
        };
        for iy in bounds(1) {
            for ix in bounds(0) {
                let i = iy * w + ix;
                if a[i][0] > 8 || a[i][2] > 0 || a[i][3] > 0 || tex[4 * i + 3] < 225 {
                    continue;
                }
                let uv = [(ix as f32 + 0.5) / scale, (iy as f32 + 0.5) / scale];
                let Some((x, y, edge)) = project(uv, &tri) else {
                    continue;
                };
                cells.push((i, edge, x, y));
            }
        }
    }
    // Give the interior sample priority over padding shared at an edge.
    cells.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.total_cmp(&a.1)));
    cells.dedup_by_key(|p| p.0);
    for (i, edge, x, y) in cells {
        let tone = elvaan(x, y);
        let colour: [f32; 3] = if f.race == 3 {
            [141., 99., 71.]
        } else {
            [148., 104., 75.]
        };
        let warm = (1. - tone) * 0.075;
        let grain = (((i as u32).wrapping_mul(0xacc63923) >> 24) as f32 - 128.) / 110.;
        let paint = 0.883 * smoothstep(-0.042, -0.004, edge);
        for k in 0..3 {
            let q = &mut tex[4 * i + k];
            let target = colour[k] * tone * [1. + warm, 1. - warm, 1. - 0.4 * warm][k] + grain;
            *q = (*q as f32 + (target - *q as f32) * paint).round() as u8;
        }
    }
}

// A soft, shallow fold on the small Tarutaru ears. The lighting here
// describes the relief, so it still follows the light on the head.
fn soft_fold(x: f32, y: f32) -> f32 {
    let oval =
        |a: f32, b: f32, r: f32, h: f32| (-((x - a) / r).powi(2) - ((y - b) / h).powi(2)).exp();
    let rim = stroke(
        x,
        y,
        &[
            [5., 4.],
            [17., 4.],
            [27., 5.],
            [33., 9.],
            [38., 16.],
            [40., 22.],
        ],
        2.9,
    );
    let fold = stroke(
        x,
        y,
        &[[24., 12.], [29., 18.], [29., 23.], [25., 25.], [21., 24.]],
        2.6,
    );
    let root = stroke(x, y, &[[47., 31.], [45., 26.], [40., 25.], [38., 28.]], 3.);
    1. + 0.148 * rim + 0.186 * fold + 0.114 * root
        - 0.31 * oval(31., 16., 13., 9.)
        - 0.24 * oval(37., 28., 10., 7.)
        + 0.087 * oval(27., 31., 8., 5.)
        - 0.09 * oval(21., 37., 10., 6.)
}

// Work along the axis of the ear, so both sides of a UV split retain
// the same fur direction. Keep the darker original points and guard hairs.
fn inner_coat(x: f32, y: f32) -> f32 {
    let width = (x + y * 0.14) / (y + 22.);
    let arc = (width - 0.66).abs();
    let density = (1. - smoothstep(0.26, 0.71, arc))
        * smoothstep(7., 28., y)
        * (1. - smoothstep(62., 85., y));
    let phase = width * 117. + 0.12 * y + (0.075 * y + width * 26.).sin() * 0.86;
    let texture = (phase.sin() * 0.067
        + (phase * 1.67 + 0.045 * y).sin() * 0.062
        + (phase * 0.45 - 0.19 * y).cos() * 0.061)
        .clamp(-0.15, 0.18);
    1. + density
        * (texture + 0.17 * (-((width - 0.79) / 0.1).powi(2)).exp()
            - 0.14 * (-((width - 0.49) / 0.2).powi(2)).exp())
}
fn small_ears(f: &RaceFace, tex: &mut [u8], a: &[[u8; 4]]) {
    let mut selected = Vec::new();
    for panel in super::ear_uv::panels(f.race, f.style) {
        let tri = panel.map(|v| v.map(|i| i as f32));
        let bounds = |n: usize| {
            let vs = panel.map(|v| v[n] as usize);
            vs.into_iter().min().unwrap()..vs.into_iter().max().unwrap()
        };
        for y in bounds(1) {
            for x in bounds(0) {
                let i = 1024 * y + x;
                if a[i][0] >= 84 || a[i][2] > 0 || a[i][3] > 0 || tex[4 * i + 3] < 235 {
                    continue;
                }
                let Some((u, v, edge)) = project([x as f32 + 0.5, y as f32 + 0.5], &tri) else {
                    continue;
                };
                if edge < 0. {
                    continue;
                }
                selected.push((i, u, v));
            }
        }
    }
    selected.sort_unstable_by_key(|t| t.0);
    selected.dedup_by_key(|t| t.0);
    let mithra = f.race == 7;
    for (i, u, v) in selected {
        let px = &mut tex[i * 4..i * 4 + 3];
        let amt = smoothstep(8., 38., px[0] as f32 - px[2] as f32)
            * (1. - smoothstep(12., 84., a[i][0] as f32));
        if amt <= 0. {
            continue;
        }
        let form = if mithra {
            inner_coat(u, v)
        } else {
            soft_fold(u, v)
        };
        let warmth = if mithra { 0. } else { (1. - form) * 0.177 };
        for k in 0..3 {
            let value = px[k] as f32;
            let target = value * form * [1. + warmth, 1. - warmth, 1. - 0.45 * warmth][k];
            px[k] = (value + (target - value) * amt).round() as u8;
        }
    }
}

// Use the curved surface, not either flat UV island, to place the
// helix, fork and concha. Skin customization still runs afterwards.
fn hf8_skin(tex:&mut [u8], a:&mut [[u8;4]]) {
    const A:V=[73.,60.,1.,0.];
    const B:V=[65.,42.,0.,1.];
    const C:V=[81.,41.,0.,0.];
    const D:V=[88.,48.,0.,1.];
    for y in 327..482 {
        for x in 519..706 {
            let pos=[(x as f32+0.5)/8.,(y as f32+0.5)/8.];
            let left=project(pos,&[A,B,C]);
            let right=project(pos,&[A,D,C]);
            let (w,e)=match (left,right) {
                (Some((u,v,e)),r) if r.is_none_or(|m| m.2<=e) => ([u,v,1.-u-v,0.],e),
                (_,Some((u,v,e))) => ([u,0.,1.-u-v,v],e),
                _=>continue,
            };
            if e < -0.006 {continue;}
            let i=x+y*1024;
            if tex[i*4+3]<77 || a[i][2]>0 || a[i][3]>0 {continue;}
            let p=crate::dat::character::hf8_ear_patch(w);
            let u=(p.y+26.)/30.;
            let v=(54.-p.x)/51.;
            let join=smoothstep(0.,0.20,u+0.075)*(1.-0.28*smoothstep(0.82,1.,v));
            let grain=(((x*97+y*151+x*y*37)%127) as f32/127.-0.5)*0.019;
            // Fit the relief to the wider curved helix. A finer inner
            // ridge, canal, tragus and fork remain legible on a profile.
            let x=(u-0.487)*0.83+0.47-0.115*(v-0.48);
            let y=(v-0.45)*0.926+0.44;
            let oval=|a:f32,b:f32,r:f32,h:f32|(-((x-a)/r).powi(2)-((y-b)/h).powi(2)).exp();
            let channel=stroke(x,y,&[[0.15,0.291],[0.209,0.221],[0.32,0.18],[0.49,0.148],
                [0.623,0.17],[0.708,0.22],[0.747,0.304],[0.736,0.39],[0.666,0.526],[0.57,0.66]],0.033);
            let ridge=stroke(x,y,&[[0.38,0.657],[0.512,0.592],[0.567,0.499],[0.532,0.379],[0.442,0.263]],0.034);
            let notch=stroke(x,y,&[[0.29,0.29],[0.409,0.351],[0.465,0.445],[0.428,0.545],[0.359,0.586]],0.052);
            let shadow=0.154*channel+0.138*notch+0.122*oval(0.308,0.514,0.096,0.079)
                      +0.134*oval(0.40,0.746,0.127,0.048)+0.144*smoothstep(0.78,0.91,x);
            let highlight=0.119*ridge+0.174*oval(0.212,0.563,0.068,0.06)
                         +0.125*oval(0.41,0.302,0.089,0.036)+0.092*oval(0.364,0.815,0.115,0.069);
            let shade=0.88+(relief(x,y)-0.88)*0.80+highlight-shadow+grain;
            let tone=shade.clamp(0.321,1.19)*(1.-0.16*smoothstep(0.81,1.,v));
            for (k,base) in [157.,110.,82.].into_iter().enumerate() {
                let old=tex[4*i+k] as f32;
                tex[4*i+k]=(old+(tone*base-old)*join).round() as u8;
            }
            a[i][0]=0;
        }
    }
}
