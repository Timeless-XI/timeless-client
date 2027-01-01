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
pub(super) fn prepare(f: &RaceFace, w: usize, tex: &mut [u8], a: &mut [[u8; 4]], _g: &mut [u8]) {
    if matches!(w,1024|2048) && matches!(f.race,1|2) {
        return sculpted(f.race*10+f.style,w,tex,a);
    }
    if matches!(f.race, 5..=7) && w == 1024 {
        return small_ears(f, tex, a);
    }
    if matches!(f.race, 3 | 4) {
        return shells(f, w, tex, a);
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
fn hume_patch(code:u8) -> &'static [[V;3]] {
    match code {
        12 => &[
            [[104.0, 44.0, 0.0, 0.0], [104.0, 57.0, 1.0, 0.0], [127.0, 42.0, 0.0, 1.0]],
            [[127.0, 55.0, 1.0, 1.0], [127.0, 42.0, 0.0, 1.0], [104.0, 57.0, 1.0, 0.0]],
        ],
        13 => &[
            [[80.0, 97.0, 0.0, 0.0], [97.0, 104.0, 1.0, 0.435], [90.0, 122.0, 1.0, 1.0]],
            [[80.0, 97.0, 0.0, 0.0], [90.0, 122.0, 1.0, 1.0], [79.0, 125.0, 0.0, 1.0]],
            [[90.0, 95.0, 1.0, 0.0], [97.0, 104.0, 1.0, 0.435], [80.0, 97.0, 0.0, 0.0]],
        ],
        14 => &[
            [[35.0, 60.0, 0.0, 0.0], [40.0, 46.0, 1.0, 0.0], [60.0, 54.0, 1.0, 1.0]],
            [[35.0, 60.0, 0.0, 0.0], [60.0, 54.0, 1.0, 1.0], [56.0, 68.0, 0.0, 1.0]],
        ],
        15 => &[
            [[110.0, 7.0, 0.0, 0.0], [127.0, 6.0, 1.0, 0.435], [124.0, 25.0, 1.0, 1.0]],
            [[110.0, 7.0, 0.0, 0.0], [124.0, 25.0, 1.0, 1.0], [117.0, 24.0, 0.0, 1.0]],
            [[110.0, 7.0, 0.0, 0.0], [116.0, 1.0, 1.0, 0.0], [127.0, 6.0, 1.0, 0.435]],
        ],
        16 => &[
            [[105.0, 9.0, 0.0, 0.0], [116.0, 3.0, 1.0, 0.435], [125.0, 13.0, 1.0, 1.0]],
            [[105.0, 9.0, 0.0, 0.0], [125.0, 13.0, 1.0, 1.0], [121.0, 23.0, 0.0, 1.0]],
            [[105.0, 9.0, 0.0, 0.0], [107.0, 2.0, 1.0, 0.0], [116.0, 3.0, 1.0, 0.435]],
        ],
        17 => &[
            [[123.0, 25.0, 1.0, 1.0], [116.0, 24.0, 0.0, 1.0], [127.0, 9.0, 1.0, 0.435]],
            [[127.0, 9.0, 1.0, 0.435], [116.0, 24.0, 0.0, 1.0], [111.0, 5.0, 0.0, 0.0]],
            [[111.0, 5.0, 0.0, 0.0], [121.0, 0.125, 1.0, 0.0], [127.0, 9.0, 1.0, 0.435]],
        ],
        18 => &[
            [[66.0, 80.0, 0.0, 0.0], [80.0, 87.0, 1.0, 0.435], [75.0, 103.0, 1.0, 1.0]],
            [[66.0, 80.0, 0.0, 0.0], [75.0, 103.0, 1.0, 1.0], [64.0, 102.0, 0.0, 1.0]],
            [[66.0, 80.0, 0.0, 0.0], [76.0, 78.0, 1.0, 0.0], [80.0, 87.0, 1.0, 0.435]],
        ],
        21 => &[
            [[63.0, 52.5, 0.0, 0.0], [50.5, 60.5, 1.0, 1.0], [49.5, 52.5, 0.0, 1.0]],
            [[63.0, 52.5, 0.0, 0.0], [61.5, 63.5, 1.0, 0.0], [50.5, 60.5, 1.0, 1.0]],
        ],
        22 => &[
            [[8.5, 2.0, 1.0, 0.0], [0.5, 0.5, 0.0, 0.0], [0.5, 12.5, 0.0, 1.0]],
            [[8.5, 2.0, 1.0, 0.0], [0.5, 12.5, 0.0, 1.0], [6.5, 12.5, 1.0, 1.0]],
        ],
        25 => &[
            [[83.0, 70.0, 1.0, 0.0], [63.0, 95.0, 0.0, 1.0], [77.0, 95.0, 1.0, 1.0]],
            [[83.0, 70.0, 1.0, 0.0], [67.0, 68.0, 0.0, 0.0], [63.0, 95.0, 0.0, 1.0]],
        ],
        26 => &[
            [[48.0, 63.5, 0.0, 0.0], [63.5, 53.5, 1.0, 1.0], [63.5, 63.5, 0.0, 1.0]],
            [[48.0, 63.5, 0.0, 0.0], [48.5, 51.5, 1.0, 0.0], [63.5, 53.5, 1.0, 1.0]],
        ],
        27 => &[
            [[1.0, 27.0, 0.0, 1.0], [1.0, 1.0, 0.0, 0.0], [20.0, 2.0, 1.0, 0.0]],
            [[104.0, 2.0, 1.0, 0.0], [127.0, 6.0, 1.0, 1.0], [127.0, 21.0, 0.0, 1.0]],
        ],
        28 => &[
            [[73.0, 60.0, 0.0, 0.0], [65.0, 42.0, 1.0, 0.0], [81.0, 41.0, 1.0, 1.0]],
            [[73.0, 60.0, 0.0, 0.0], [81.0, 41.0, 1.0, 1.0], [88.0, 48.0, 0.0, 1.0]],
        ],
        _ => &[],
    }
}

// Measure skin colour from the temple triangle where it is actually exposed.
// Hair can cover some or all of the edge. Reject it even before recolouring.
fn temple(code:u8,w:usize,tex:&[u8],a:&[[u8;4]]) -> [[f32;3];9] {
    let (p,q,r): ([f32;2],[f32;2],[f32;2]) = match code {
        12 => ([52.0, 59.0], [51.0, 86.0], [48.0, 55.0]),
        13 => ([62.6198, 68.2234], [55.9698, 96.7234], [47.4198, 66.3234]),
        14 => ([62.0, 75.0], [54.0, 101.0], [55.0, 69.0]),
        15 => ([64.0, 72.0], [54.0, 92.0], [58.0, 73.0]),
        16 => ([55.0, 55.0], [53.0, 88.0], [48.0, 56.0]),
        17 => ([67.0, 72.0], [64.0, 93.0], [53.0, 91.0]),
        18 => ([68.5587, 65.259], [57.1587, 94.709], [55.2587, 62.409]),
        21 => ([34.5, 33.5], [30.0, 46.5], [29.0, 30.5]),
        22 => ([96.625, 28.0], [102.625, 49.5], [105.625, 25.5]),
        25 => ([67.0, 68.0], [63.0, 95.0], [49.0, 63.0]),
        26 => ([35.0, 18.0], [18.0, 11.0], [35.0, 3.5]),
        27 => ([68.6306, 64.3677], [62.9306, 91.9177], [54.3806, 64.3677]),
        28 => ([69.6002, 60.3059], [65.1002, 82.8059], [63.3002, 52.2059]),
        _ => unreachable!(),
    };
    let neutral: [f32;3] = match code {
        12 => [141.,100.,74.], 13 => [145.,103.,76.], 14 => [148.,104.,78.],
        15 => [148.,105.,78.], 16|18 => [133.,92.,65.], 17 => [141.,101.,74.],
        25 => [142.,105.,78.], 26|27 => [161.,117.,88.], 28 => [146.,100.,72.],
        _ => [153.,110.,83.],
    };
    std::array::from_fn(|row| {
        let mut color = neutral.map(|c|c*6.);
        let mut total=6.;
        for j in -2..=2 {
            for k in 1..=6 {
                let v=(row as f32*0.125+j as f32*0.03).clamp(0.035,0.965);
                let u=k as f32*0.041;
                let xy=|i:usize| (((p[i]*(1.-v)+q[i]*v)*(1.-u)+r[i]*u)*w as f32/128.) as usize;
                let i=xy(1)*w+xy(0);
                let px=&tex[4*i..][..4];
                if a[i][0]>12 || a[i][2]>0 || a[i][3]>0 || px[3]<247 || px[0]<94 || px[0]>196
                    || (px[0] as i32-px[2] as i32) < 37 || px[1] <= px[2] {continue;}
                for ch in 0..3 {color[ch]+=px[ch] as f32;}
                total+=1.;
            }
        }
        color.map(|c|c/total)
    })
}

fn bounds(tri:&[V;3],axis:usize,scale:f32,w:usize) -> std::ops::Range<usize> {
    let vs=tri.map(|v|v[axis]*scale);
    let lo=vs.into_iter().fold(w as f32,f32::min)-2.;
    let hi=vs.into_iter().fold(0.,f32::max)+3.;
    lo.max(0.) as usize..hi.min(w as f32) as usize
}

fn sculpted(code:u8,w:usize,tex:&mut [u8],a:&mut [[u8;4]]) {
    let faces=hume_patch(code);
    if faces.is_empty() {return;}
    let mut skin=temple(code,w,tex,a);
    if code==22 && w==2048 {
        // The temple strip on this ponytail is mostly in hair shadow.
        // Derive the exposed rim from the same atlas as the cheek and
        // jaw, easing toward the neck on the way down to the lobe.
        for (row, sample) in skin.iter_mut().enumerate() {
            let v = row as f32 / 8.;
            let x = ((24.8 - 2.8*v)*16.) as usize;
            let y = ((36.5 + 8.0*v)*16.) as usize;
            let mut sum = [0.; 3];
            let mut count = 0;
            for j in (y-10..=y+10).step_by(2) {
                for k in (x-10..=x+10).step_by(2) {
                    let i = j*w+k;
                    let p = &tex[i*4..i*4+4];
                    if p[3]<245 || p[0].saturating_sub(p[2])<42 || p[1]<=p[2]
                        || a[i][0]>8 || a[i][2]>0 || a[i][3]>0 { continue; }
                    for ch in 0..3 { sum[ch]+=p[ch] as f32; }
                    count+=1;
                }
            }
            if count>=12 {
                for ch in 0..3 { sample[ch]=sum[ch]/count as f32; }
            }
        }
    }
    let step=w as f32/128.;
    for (id,face) in faces.iter().enumerate() {
      for y in bounds(face,1,step,w) {
        for x in bounds(face,0,step,w) {
            let p=[(x as f32+0.5)/step,(y as f32+0.5)/step];
            let Some((u,v,e))=project(p,face) else {continue};
            if e < -0.009 || faces.iter().enumerate().any(|(k,tri)| k!=id && project(p,tri).is_some_and(|q|q.2>e || (q.2==e && k<id))) {continue;}
            let i=y*w+x;
            if e<0. && (a[i][0]>16 || tex[4*i+3]<232) {continue;}
            let row=8.*v.clamp(0.,1.);
            let k=(row as usize).min(7);
            let pigment:[f32;3]=std::array::from_fn(|ch|{
                let join=skin[k][ch]+(skin[k+1][ch]-skin[k][ch])*(row-k as f32);
                let mean=(skin[3][ch]+skin[5][ch]+skin[7][ch])/3.;
                if code==22 {
                    // Keep local skin chroma even in the shaded cartilage.
                    join+(mean-join)*0.26*smoothstep(0.,0.45,u)
                } else {
                    join+(mean*1.058-join)*smoothstep(0.,0.36,u)
                }
            });
            let (_,shade)=crate::dat::character::hume_shell::cartilage([u,v]);
            let edge=smoothstep(0.84,1.,u);
            let underside=smoothstep(0.78,1.,v);
            let join=1.-smoothstep(0.,0.19,u);
            let grain=(((x*97+y*151+x*y*37)%127) as f32/127.-0.5)*0.017;
            // Keep the canal small. The broad concha stays skin-coloured.
            // Skin tint and the lighting pass still act on the entire ear.
            let tint=match code {26=>0.946,28=>0.983, _=>1.};
            let relief=0.88*shade+grain-0.117*edge-underside*(0.117+0.043*u)-0.015;
            let tone=tint+(1.-join)*relief.clamp(-0.71,0.139);
            let flush=if code==22 {0.} else {
                (0.008+0.022*u+0.046*(-shade).max(0.))*(1.-join)
            };
            for (ch,z) in pigment.into_iter().enumerate(){
                let warm=[1.+flush,1.-flush*0.34,1.-flush*0.24][ch];
                tex[i*4+ch]=(tone*z*warm).round() as u8;
            }
            tex[4*i+3]=255;
            a[i][0]=0;
        }
      }
    }
    if code==13 && w==1024 {
        // A triangular highlight baked into the neck is exposed
        // under the new lobe. Restore the local skin gradient between
        // clean texels above and below, leaving UV borders untouched.
        for y in 802..855 {
            for x in 438..469 {
                let i=1024*y+x;
                if a[i][0]>0 || a[i][2]>0 || a[i][3]>0 || tex[i*4+3]<245 {continue;}
                let t=(y-801) as f32/54.;
                let weight=smoothstep(438.,445.,x as f32)*(1.-smoothstep(460.,469.,x as f32))
                    *smoothstep(802.,814.,y as f32)*(1.-smoothstep(841.,854.,y as f32));
                for ch in 0..3 {
                    let at=|row:usize|tex[4*(row*1024+x)+ch] as f32;
                    let skin=at(801)*(1.-t)+at(855)*t;
                    let old=at(y);
                    tex[i*4+ch]=(old+weight*(skin-old)).round() as u8;
                }
            }
        }

    }
}

// Surface-set stones follow the same skinned, hideable triangles as the
// ear. Work in local coordinates to keep scale independent of the UV seams.
pub(super) fn jewel_pixels(race:u8,style:u8,w:usize,choice:u8,mut put:impl FnMut(usize,f32,f32)) {
    if choice==0 || choice==4 || !super::earring_options(race,style).iter().any(|x|x.0==choice) {return;}
    let mut owned=Vec::new();
    let faces=match race {
        1|2=>hume_patch(race*10+style),
        3|4=>{
            let panels=crate::dat::character::pinna::panels(race,style,w);
            let coords=[
                [[0.,0.],[0.53,0.53],[0.53,0.]],
                [[0.53,0.53],[1.,1.],[0.53,0.]],
                [[1.,0.],[0.53,0.],[1.,1.]],
            ];
            for (panel,uv) in panels.iter().zip(coords) {
                owned.push(std::array::from_fn(|k| [panel[k][0]/4.,panel[k][1]/4.,uv[k][0],uv[k][1]]));
            }
            &owned
        }
        5..=7=>{
            for panel in super::ear_uv::panels(race,style) {
                owned.push(panel.map(|[x,y,u,v]| {
                    // These four cuts have the same ear shape but different
                    // atlas islands. Position the mount in a common lobe frame.
                    let xy=if race==6 && matches!(style,1|2|5|6) {
                        match (u,v) {
                            (21,0)=>(-5.5,-0.9), (35,11)=>(6.6,10.3),
                            (74,0)=>(46.1,-2.), (29,32)=>(-0.6,32.),
                            (71,49|51)=>(38.9,49.3), (70,43)=>(44.7,41.4),
                            (22,16)=>(-1.6,15.2), (0,0)=>(-30.8,1.),
                            _=>(u as f32,v as f32),
                        }
                    } else {(u as f32,v as f32)};
                    [x as f32/8.,y as f32/8.,xy.0/100.,xy.1/100.]
                }));
            }
            &owned
        }
        _=>return,
    };
    let step=w as f32/128.;
    // Local width, height and shear depend on the inclination of the ear.
    let (cx,cy,sx,sy,drift,tilt):(f32,f32,f32,f32,f32,f32)=match race {
        1=>(0.356,0.828,0.086,0.043,0.37,0.022),
        // A low lock crosses the front half of F1's lobe. Set the post
        // slightly further back, leaving the front lock free to cover it.
        2 if style==1=>(0.486,0.797,0.086,0.052,0.24,0.16),
        2=>(0.36,0.805,0.086,0.052,0.24,0.16),
        3|4=>(0.75,0.605,0.034,0.047,0.21,-0.15),
        // F2 reserves only eight pixels across the lower triangle.
        // Seat the inlay on the denser surface above the fold instead.
        6 if style==2=>(0.054,0.164,0.024,0.025,0.,0.),
        6 if matches!(style,1|5|6)=>(0.066,0.296,0.035,0.0348,0.,0.),
        // Keep all three stones on the same plane. The taru lobes have
        // three different slopes where they turn towards the head.
        5 if matches!(style,2|6)=>(0.3332,0.2913,0.0230,0.0287,0.399,-0.068),
        5 if matches!(style,3|7)=>(0.3150,0.3291,0.0238,0.0277,0.337,-0.091),
        // M4 and M8 fold the ear tip back across the lobe in UV space.
        // Keep the full bezel and each of the three studs on the single-use strip.
        5 if matches!(style,4|8)=>(0.4500,0.3320,0.0252,0.0288,0.388,-0.056),
        5=>(0.3503,0.2852,0.0252,0.0288,0.388,-0.056),
        6=>(0.41,0.286,0.032,0.034,0.,-0.37),
        7 if style<=2=>(0.365,0.59,0.037,0.037,0.,0.),
        7 if style==5=>(0.282,0.502,0.035,0.035,0.,0.),
        _=>(0.244,0.586,0.037,0.037,0.,0.),
    };
    let mounts:&[[f32;3]]=match choice {
        3 if race==5=>&[[-1.32,-0.33,0.81],[0.62,0.19,0.67],[2.19,0.61,0.51]],
        3=>&[[-1.26,0.55,0.81],[0.68,-0.2,0.67],[2.24,-1.12,0.51]],
        5|6=>&[[0.35,-0.51,1.79]],
        _=>&[[0.,0.,1.]],
    };
    for (idx,face) in faces.iter().enumerate() {
        for y in bounds(face,1,step,w) {
            for x in bounds(face,0,step,w) {
                let p=[(x as f32+0.5)/step,(y as f32+0.5)/step];
                let Some((u,v,e))=project(p,face) else {continue};
                if e < 0. {continue;}
                let dx=((u-cx)-drift*(v-cy))/sx;
                let dy=((v-cy)+tilt*(u-cx))/sy;
                if dx.abs()>4.1 || dy.abs()>4.6 {continue;}
                if e<0.001 && faces[..idx].iter().any(|f| project(p,f).is_some_and(|t|t.2>=0.)) {continue;}
                for &[ox,oy,k] in mounts {
                    let (x1,y1)=((dx-ox)/k,(dy-oy)/k);
                    if x1*x1+y1*y1<=1.88 {put(y*w+x,x1,y1);}
                }
            }
        }
    }
}

fn facet(px:&mut [u8],choice:u8,x:f32,y:f32) {
    let theta=y.atan2(x);
    let radius=x.hypot(y);
    let silver=[210.,222.,240.];
    let gold=[252.,196.,104.];
    let mut metal=if choice==1 {gold} else {silver};
    let mut stone=if choice==1 {[255.,218.,133.]} else {[209.,239.,255.]};
    let mut d=radius;
    let mut rim=0.65;
    let mut inlay=0.;
    let inset=[254.,232.,165.];
    match choice {
        5=>{
            // Antique-gold eight-ray wayfinder with a cool opal heart.
            let (a,b)=(x.abs(),y.abs());
            let rays=(a+2.85*b).min(0.89*b+3.05*a);
            let diagonals=(a+b)*1.19+(a-b).abs()*1.88;
            d=rays.min(diagonals).min(radius*2.45);
            metal=gold;
            stone=[113.,199.,252.];
            rim=0.62;
        }
        6=>{
            // Timeless. Midnight enamel, a fine hourglass and a halo.
            metal=gold;
            stone=[42.,69.,122.];
            rim=0.72;
            let line=(x.abs()-0.74*y.abs()).abs();
            let glass=line.max(y.abs()-0.41).min((y.abs()-0.43).abs().max(x.abs()-0.365));
            inlay=1.-smoothstep(0.039,0.116,glass);
        }
        _=>{}
    }
    let contact=0.38*(1.-smoothstep(0.74,1.27,d-0.12*y));
    let alpha=1.-smoothstep(0.892,1.075,d);
    let bezel=smoothstep(rim-0.065,rim+0.055,d);
    let facet=0.5+0.5*(theta*8.+0.42).cos();
    let shoulder=(0.80-0.48*y-0.18*x+facet*0.17).clamp(0.30,1.27);
    let cut=0.55+facet*0.47+0.29*(1.-smoothstep(0.04,0.53,d));
    let glint=0.77*(-((x+0.255)/0.175).powi(2)-((y+0.33)/0.193).powi(2)).exp();
    let bevel=1.-0.33*smoothstep(0.87,1.,d);
    for ch in 0..3 {
        let body=(1.-bezel)*cut*stone[ch]+bezel*metal[ch]*shoulder;
        let light=bevel*(body+(inset[ch]-body)*inlay)+255.*glint;
        let skin=px[ch] as f32*(1.-contact);
        px[ch]=(skin+(light.clamp(0.,255.)-skin)*alpha).round() as u8;
    }
}

pub(super) fn studs(race:u8,style:u8,w:usize,choice:u8,tex:&mut [u8]) {
    jewel_pixels(race,style,w,choice,|i,x,y| facet(&mut tex[4*i..4*i+3],choice,x,y));
}


#[cfg(test)]
mod lobe_tests {
    use super::*;
    #[test]
    fn only_hd_lobe_pixels_change() {
        for race in 1..=8 {
            for style in 1..=8 {
                let w = match (race,style) { (1,1)|(2,1|2|6)|(3,4) => 2048, _=>1024 };
                let opts=super::super::earring_options(race,style);
                let mut tex=vec![111;w*w*4];
                for choice in 0..=7 {
                    let mut changed=Vec::new();
                    jewel_pixels(race,style,w,choice,|i,dx,dy| {
                        let px=&mut tex[4*i..4*i+4];
                        facet(&mut px[..3],choice,dx,dy);
                        assert_eq!(px[3],111);
                        if px[..3]!=[111;3] {changed.push(i);}
                    });
                    let visible=choice!=0 && choice!=4 && opts.iter().any(|&(n,_)| n==choice);
                    assert_eq!(changed.len()>9,visible,"{race}/{style}, setting {choice}, changed {}",changed.len());
                    for i in changed {tex[4*i..4*i+3].fill(111);}
                }
            }
        }
    }
}
