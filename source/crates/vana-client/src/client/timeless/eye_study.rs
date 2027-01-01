use super::{Tone, tone, unit};
fn ease(a: f32, b: f32, t: f32) -> f32 {
    let f = ((t - a) / (b - a)).clamp(0., 1.);
    f * f * (3. - 2. * f)
}
pub(super) fn supported(race: u8, style: u8, w: usize, h: usize) -> bool {
    w == h
        && (1..=8).contains(&race)
        && (1..=8).contains(&style)
        && MAP.iter().any(|m| m.0 == race * 10 + style && m.1 == w)
}
// Measured on the projected globe, in hundredths of an iris radius.
// Rows follow the stock races, columns follow the eight face styles.
// Slope and intercept align the lid contact. Last two values track the
// inner corner. These stay fixed when the iris is adjusted independently.
#[rustfmt::skip]
const SOCKETS: [[[i16; 4]; 8]; 8] = [
    [[6, 12, 152, 31], [7, -11, 163, 9], [8, 15, 155, 39], [2, -10, 173, 22], [3, 9, 152, 23], [0, 3, 155, 16], [-2, -7, 139, 4], [12, 3, 157, 25]],
    [[0, 7, 163, 35], [4, -6, 155, 16], [4, 8, 155, 33], [0, -1, 155, 23], [1, 7, 160, 26], [8, 5, 144, 27], [4, -1, 155, 18], [5, -3, 152, 24]],
    [[12, 6, 181, 33], [12, 23, 176, 53], [9, 30, 186, 60], [14, 3, 171, 37], [18, 15, 189, 47], [7, 2, 168, 28], [6, -7, 163, 18], [10, -8, 184, 16]],
    [[11, 7, 165, 40], [9, -13, 171, 16], [11, 10, 150, 37], [2, -9, 155, 12], [10, 39, 147, 75], [11, 4, 186, 35], [6, 5, 157, 31], [10, 3, 173, 31]],
    [[6, 4, 106, 8], [6, 4, 106, 8], [2, 5, 106, 7], [6, 4, 106, 8], [6, 4, 106, 8], [6, 4, 106, 8], [2, 5, 106, 5], [6, 4, 106, 7]],
    [[6, 4, 106, 8], [3, 6, 106, 9], [4, 1, 106, 0], [5, 5, 106, 7], [6, 4, 106, 8], [3, 6, 106, 9], [4, 1, 106, 0], [5, 5, 106, 8]],
    [[16, 0, 106, 37], [16, 4, 106, 42], [16, -11, 110, 26], [18, -7, 115, 29], [12, -8, 106, 19], [16, -6, 113, 23], [15, -7, 107, 31], [15, -2, 106, 29]],
    [[12, -13, 171, 12], [12, -4, 155, 19], [16, 23, 163, 54], [15, 50, 168, 81], [17, 5, 163, 37], [9, 23, 157, 39], [18, 22, 181, 55], [9, 9, 186, 25]],
];

// Sparse per-style atlas. Low 20 bits are the UV cell, upper byte
// measures distance from lid margin. RG encode the projected eye
// plane, B identifies globe or lash, A carries the orbital crease.
// The old preset was averaged over the dark pupil and white glint.
// Match only the original picks to the visible iris band. This does not
// change the saved colour value or replace the procedural iris detail.
fn starting_iris(race:u8, style:u8, color:[u8;3]) -> Option<[f32;3]> {
    const PIGMENT:[[[u8;3];16];8]=[
    [[54,63,78], [54,63,78], [75,51,34], [48,68,87], [48,68,87], [48,68,87], [54,63,78], [54,63,78], [53,53,65], [67,56,50], [71,45,32], [71,45,32], [61,41,35], [48,68,87], [54,63,78], [54,63,78]],
    [[48,68,87], [48,68,87], [75,51,34], [75,51,34], [67,56,50], [48,68,87], [75,51,34], [48,68,87], [54,63,78], [54,63,78], [75,51,34], [75,51,34], [75,51,34], [48,68,87], [75,51,34], [54,63,78]],
    [[75,51,34], [75,51,34], [54,63,78], [53,53,65], [75,51,34], [75,51,34], [100,77,36], [100,77,36], [61,41,35], [48,68,87], [0,0,0], [0,0,0], [75,51,34], [75,51,34], [75,51,34], [75,51,34]],
    [[75,51,34], [75,51,34], [75,51,34], [75,51,34], [71,45,32], [71,45,32], [48,68,87], [48,68,87], [67,56,50], [67,56,50], [71,45,32], [71,45,32], [71,45,32], [71,45,32], [71,45,32], [48,68,87]],
    [[70,39,23], [70,39,23], [71,45,32], [71,45,32], [71,45,32], [50,55,78], [53,53,65], [53,53,65], [70,39,23], [44,74,74], [71,45,32], [71,45,32], [50,55,78], [50,55,78], [50,55,78], [50,55,78]],
    [[71,45,32], [71,45,32], [71,45,32], [71,45,32], [51,52,52], [51,52,52], [71,45,32], [71,45,32], [44,74,74], [70,39,23], [71,45,32], [71,45,32], [51,52,52], [51,52,52], [71,45,32], [71,45,32]],
    [[51,52,52], [51,52,52], [94,65,39], [94,65,39], [54,63,78], [48,68,87], [48,68,87], [48,68,87], [53,53,65], [53,53,65], [51,52,52], [51,52,52], [48,68,87], [94,65,39], [53,53,65], [54,63,78]],
    [[48,68,87], [48,68,87], [48,68,87], [48,68,87], [70,39,23], [70,39,23], [48,68,87], [48,68,87], [48,68,87], [48,68,87], [51,52,52], [51,52,52], [61,41,35], [54,63,78], [67,77,82], [93,88,80]],
    ];
    if !(1..=8).contains(&race) || !(1..=8).contains(&style) {return None;}
    let a=(style as u16-1)*2;
    let id=(a..=a+1).find(|&i|super::race_face(race,i).is_some_and(|f|f.eyes==color))?;
    let pigment=PIGMENT[race as usize-1][id as usize];
    if pigment==[0;3] { return None; }
    Some(unit(pigment))
}
pub(super) fn paint(out: &mut [u8], w: usize, race: u8, style: u8, color: [u8; 3], sockets: bool) {
    let refined = sockets && matches!((race,style),(1,1)|(3,1)|(7,5)|(8,1));
    let mut tint = tone(unit(color), Tone::Eyes);
    let lum = tint[0] * 0.299 + tint[1] * 0.587 + tint[2] * 0.114;
    // Dark stock Tarutaru eyes need a visible lower iris in portrait light.
    let lift = if matches!(race, 5 | 6) {
        (0.291 - lum).max(0.) * 0.53
    } else { (0.24 - lum).max(0.) * 0.34 };
    if matches!(race, 5 | 6) {
        // Keep the character's seed hue as the dark iris is lifted.
        // Even very dark brown and blue eyes should remain distinct.
        for c in &mut tint {
            *c += (*c - lum) * (1. - ease(0.10, 0.25, lum)) * 1.38;
        }
    }
    for c in &mut tint {
        *c = (*c + lift + 0.18 * (*c - lum)).max(0.025)
    }
    if sockets && let Some(pigment)=starting_iris(race,style,color) {
        let weight=if matches!(race,5|6){0.82}else{0.70};
        // Deep upper lid under the Hume fringe. Shape and specular
        // response stay fixed so the eye still tracks the room light.
        let shade=match (race,style) {
            (1,1|4) | (2,1|3|4|8) =>0.81,
            (2,_) | (7,_) =>0.88,
            (3|4,_) =>0.94,
            _=>1.,
        };
        tint=std::array::from_fn(|k|shade*(tint[k]+weight*(pigment[k]-tint[k])));
    }
    let h = out.len() / 4 / w;
    if !supported(race, style, w, h) {
        return;
    }
    let [slope, center, corner_x, corner_y] =
        SOCKETS[(race - 1) as usize][(style - 1) as usize].map(|v| v as f32 * 0.01);
    let mut data = &include_bytes!("orbit.bin")[..];
    let word = |b: &[u8]| u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    for _ in 0..(race as usize - 1) * 8 + style as usize - 1 {
        data = &data[4 + 8 * word(data)..];
    }
    let rows = &data[4..4 + 8 * word(data)];
    let mut field = vec![[128u8, 128, 0, 128, 0]; 512 * 512];
    for rec in rows.chunks_exact(8) {
        field[word(rec) & 0xfffff] = [rec[4], rec[5], rec[6], rec[7], (word(rec) >> 20) as u8];
    }
    let step = w / 512;
    let taru = matches!(race, 5 | 6);
    let cat = race == 7;
    let gentle=matches!((race,style),(1,3|8)|(2,7));

    for rec in rows.chunks_exact(8) {
        // The standalone legacy Mithra preview shares the eyeball UVs,
        // but its face and marking layers do not use the HD socket atlas.
        if !sockets && rec[6] != 255 {
            continue;
        }
        let n = word(rec) & 0xfffff;
        for j in n / 512 * step..(n / 512 + 1) * step {
            for i in n % 512 * step..(n % 512 + 1) * step {
                let p = &mut out[4 * (j * w + i)..][..4];
                if p[3] < 77 || p[3] == 238 {
                    continue;
                }
                let u = ((i as f32 + 0.5) / step as f32 - 0.5).max(0.);
                let v = ((j as f32 + 0.5) / step as f32 - 0.5).max(0.);
                let at = |ch: usize| {
                    let row = |y: usize| {
                        let a = field[y * 512 + u as usize][ch] as f32;
                        a + (field[y * 512 + (u as usize + 1).min(511)][ch] as f32 - a) * u.fract()
                    };
                    let a = row(v as usize);
                    a + (row((v as usize + 1).min(511)) - a) * v.fract()
                };
                if rec[6] != 255 {
                    // The orbit already contains diffuse shading. Preserve the
                    // thin lash but let cheek colour reach the lower rim.
                    let (below,part)=match (race,style) {
                        (1,3)=>(v-302.+0.068*(u-84.),u<161.),
                        (1,8)=>(v-280.+0.061*(u-97.),u<171.),
                        (2,7)=>(v-291.+0.029*(u-97.),u<168.),
                        _=>(0.,false),
                    };
                    let low=if part {ease(-1.,11.,below)} else {0.};
                    let gain = (at(3) - 128.) / 700.;
                    let gain=if gentle {gain*(0.68-0.48*low)} else {gain};
                    for k in 0..3 {
                        let warmth = if k == 0 { gain.abs() * 0.16 } else { 0. };
                        let base = p[k] as f32 * (1. + gain + warmth);
                        let lash = (at(2) / 180.).min(1.);
                        let lash = lash * (1.-0.67*low) * match race {
                            1 if refined => 0.66,
                            1 | 8 => 0.86,
                            2 | 4 | 7 => 0.936,
                            _ => 0.97,
                        };
                        p[k] = (base + ([22., 16., 17.][k] + base * 0.10 - base) * lash * 0.94)
                            .round() as u8;
                    }
                    continue;
                }
                let x = (at(0) - 128.) / 38.;
                let y = (at(1) - 128.) / 38.;
                let socket = (x, y);
                // Reproject the iris for the four reshaped sockets. X points
                // toward the temple on either side. Preserve the original
                // lid contact map, which is in texture space.
                let (x,y) = match (race,style) {
                    (1,1) => (x*0.96 + 0.02, y*0.97 + 0.045*x + 0.03),
                    (3,1) => (x*0.99 + 0.04, y*1.10 + 0.09*x + 0.13),
                    // Both halves use positive X toward the temple. Move
                    // the pigment on the globe, leaving the lid and corneal
                    // reflection anchored to the original head.
                    (5 | 6, _) => ((x - 0.086) * 1.071, (y + 0.145) * 0.875),
                    (7,5) => (x*0.916 + 0.013, y*0.863 - 0.055*x + 0.049),
                    (8,1) => (x*0.84 + 0.055, y*0.74 + 0.10*x + 0.09),
                    // Broader human openings need the upper edge of
                    // the iris underneath the lid even in a neutral pose.
                    // Fit the ellipse to the per-style centre, retaining
                    // the socket coordinates for lid contact and lashes.
                    (1,4) => (x*0.946,(y-center*0.42+0.032)*0.916),
                    (1,_) => (x*0.985,(y-center*0.37+0.021)*0.973),
                    (2,1|3|4|8) => ((x-0.012)*0.921,(y-center*0.39+0.018)*0.898),
                    (2,_) => (x*0.969,(y-center*0.42+0.017)*0.955),
                    (3,_) => (x*0.982,y-center.clamp(-0.14,0.36)*0.42),
                    (4,5) => ((x-0.030)*0.923,(y-0.303)*0.928),
                    (4,_) => (x*0.979,(y-center*0.42)*0.973),
                    (7,_) => (x*0.935,(y-center*0.27)*0.915),
                    (8,4) => (x*0.974,(y-0.274)*0.932),
                    (8,_) => (x*0.978,(y-center*0.40)*0.964),
                    _ => (x,y),
                };
                let border = at(4) / 255.;
                let phase = style as f32 * 1.91 + race as f32 * 0.37;
                let above = socket.1 + slope * socket.0 - center;
                let lower = ease(-0.08, 0.64, above);
                let r = x.hypot(y) * (1. + 0.012 * phase.cos());
                let a = y.atan2(x);
                let fiber = (a * 63. + (a * 19.).sin() * 2. + r * 5.).sin() * 0.054
                    + (a * 107. + (a * 23. + r * 3.).cos() * 3.).cos() * 0.035
                    + (a * 28. + r * 2.).sin() * 0.055;
                let edge = if cat {
                    (if style==5 {0.217} else {0.191}) * (1. - (y / 0.705).powi(2)).max(0.).powf(0.78)
                } else {
                    0.
                };
                let iris = if cat {
                    ease(-0.030, 0.037, x.abs() - edge).max(ease(0.61, 0.71, y.abs()))
                } else {
                    let pupil = if refined && race==1 {0.506} else if taru {
                        0.424 + 0.012 * (style as f32 * 2.2).sin()
                    } else {
                        (if race==8 && style==1 {0.50} else if race==2 {0.486} else {0.474}) + 0.021 * (style as f32 * 1.87).cos()
                    };
                    let feather = if taru { 0.051 } else { 0.034 };
                    ease(pupil - feather, pupil + feather, r)
                };
                // Fade the fine fibers before the broad Tarutaru limbal transition.
                let detail = if taru { 1. - ease(0.71, 0.91, r) } else { 1. };
                // Curved radial fibres lose contrast near the edge of the iris.
                // Keep them below the lid shadow and out of the pupil.
                let fiber = fiber * detail * (0.56 + 0.38 * ease(0.33, 0.61, r));
                let rim = if taru {
                    1. - 0.74 * ease(0.72, 0.979, r)
                } else {
                    1. - 0.76 * ease(0.72, 0.982, r)
                };
                let light =
                    (0.765 + 0.215 * y + 0.116 * (-((r - 0.68) * 6.).powi(2)).exp()
                        + fiber + 0.051 * lower) * rim;
                let gloss = (if taru { 0.023 } else { 0.035 })
                    * (-((x + 0.03) * 1.7).powi(2) - ((y + 0.45) * 3.8).powi(2)).exp();
                let seed = phase;
                let crypt = (a * 8. + seed + 0.82 * (a * 5. + r * 7.).sin()).cos();
                let grain = 0.062 * crypt
                    + (a * 13. + seed + 2. * r).sin() * 0.066
                    + (a * 41. - r * 9. + seed).cos() * 0.05;
                let freckles =
                    (a * 37. + (r * 18.).sin() + seed).cos().max(0.).powi(8) * ease(0.55, 0.68, r);
                // The inner ruff is interrupted, with a less saturated limbus.
                // Use large and fine structures so it survives mip reduction.
                let wave=0.033*(a*9.+seed).sin()+0.014*(a*19.-phase).cos();
                let ring = (-((r-0.626-wave)*13.2).powi(2)).exp()
                    * (0.75+0.23*crypt+0.13*(a*17.-seed).sin());
                let strands=0.5*(a*17.+0.48*(a*7.+seed).sin()+2.2*r+seed).cos()
                    +0.5*(a*29.-4.9*r+0.92*crypt).sin();
                let radial=strands*ease(0.45,0.60,r)*(1.-ease(0.76,0.95,r));
                let stroma=(1.-ease(0.59,0.80,r))*ease(0.39,0.54,r);
                let limb = ease(0.70,0.90,r)*(1.-ease(0.91,1.02,r));
                let lid = if race == 3 || race == 4 {
                    ease(-0.05, -0.68, y)
                } else {
                    0.
                };
                let bounce =
                    0.025 * (-((x - 0.29) / 0.32).powi(2) - ((y - 0.65) / 0.15).powi(2)).exp();
                // Lid contact belongs to the eye opening, independent of the pigment.
                // The lower tear line is narrow and interrupted in both corners.
                let upper_side = ease(0.22,-0.23,above);
                let taper = ease(-corner_x-0.06, -corner_x+0.48, socket.0);
                let occlusion = (1. - ease(0.02,0.56,border))*upper_side*taper;
                let line = (1. - ease(0.018,0.142,border))*upper_side*taper;
                let wet = (-((border-0.115)/0.067).powi(2)).exp()
                    * (1.-upper_side) * taper * (1.-ease(1.03,1.78,socket.0));
                let duct = (-((socket.0+corner_x)/0.288).powi(2)
                    - ((socket.1-corner_y)/0.257).powi(2)).exp();
                let iris_weight = 1. - ease(0.895, 1.098, r);
                let outer = if taru { 1.18 } else { 2.33 };
                let lid_y = above;
                let shade = 0.44 + 0.56 * ease(-0.93, 0.26, lid_y);
                let corner = 1. - ease(0.97, outer, r);
                let white = if taru { 0.17 + 0.075 * corner } else if cat {0.132+0.112*corner} else { 0.180 + 0.167 * corner };
                let contour = 1. - ease(0.80,1.43,r);
                let tint_weight = (0.06 + 0.10*ease(0.20,0.445,lum))*contour;
                let depth = if taru { 0.901 - 0.06*ease(0.29,0.45,lum) } else if race==3 { 0.98 } else { 0.946 };
                let depth = depth + 0.081 * (1.-ease(0.11,0.29,lum));
                let contact = 0.29 + 0.71 * ease(-0.04, if taru { 0.28 } else { 0.37 }, border);
                let contact=if gentle {contact+(1.-contact)*(0.105+0.235*lower)} else {contact};
                let upper = 0.47 + 0.53 * ease(-0.93, 0.26, lid_y);
                let curve = 1.
                    - ease(
                        0.86,
                        1.22,
                        (x / if taru { 1.02 } else { 2.22 })
                            .hypot((y - 0.045) / if taru { 1.23 } else { 1.035 }),
                    );
                let edge = if taru {
                    1. - ease(1.35, 1.65, r)
                } else {
                    1. - ease(1.75, 2.58, r)
                };
                for k in 0..3 {
                    let old = p[k] as f32 / 255.;
                    let base =
                        (0.021 + 0.005 * k as f32) * (1. - iris) + iris * (tint[k] * light + 0.012);
                    let organic = if iris > 0. {
                        iris * detail
                            * ((grain * 0.87 - 0.12 * freckles + 0.115*radial) * tint[k]
                                + (0.040*stroma + 0.058*ring) * [1.,0.61,0.24][k]
                                + limb * [0.012,0.016,0.022][k])
                    } else {
                        0.
                    };
                    let pigment = (base * depth * (1. - tint_weight * (1.-0.32*lower)) + organic)
                        * (1. - 0.31 * lid)
                        + gloss * (0.88 + 0.09 * k as f32)
                        + bounce * iris;
                    let sclera = white * shade * [1.03, 0.976, 0.944][k];
                    let sclera = (0.10 * old + 0.90 * sclera) * (0.76 + 0.24 * corner);
                    let border_light = if taru { 1. } else { 0.54 + 0.46 * curve };
                    let sheen = (if taru { 0.048 } else { 0.021 })
                        * (-((y + 0.44 - 0.20 * x * x) * 4.6).powi(2) - (x * 1.55).powi(4)).exp();
                    let mut value =
                        (sheen * iris_weight + sclera + (pigment * upper - sclera) * iris_weight)
                            * contact
                            * border_light;
                    if sockets && !taru {
                        let shadow = match race { 1 => 0.176, 3 | 4 => 0.132, 7 if style==5 => 0.155, 7 => 0.23, _ => 0.207 };
                        // Keep the lash shadow on the spherical eye, independent of the
                        // picked dye. A small reflected band warms the lower lid.
                        let shade = if gentle {0.169} else {shadow+if race<=2 {0.085} else {0.032}};
                        value *= 1. - occlusion * shade;
                        let reflected = ease(0.02,0.2,border)*(1.-ease(0.2,0.54,border))*(1.-upper_side);
                        value+=reflected*(1.-iris_weight)*[0.042,0.021,0.012][k];
                        let liner = if gentle {0.59} else if cat && style==5 {0.52} else {0.73};
                        value += ([0.067,0.051,0.046][k]-value)*line*liner;
                        let flesh = if race==8 {[0.331,0.245,0.215]} else {[0.416,0.218,0.176]};
                        value += (flesh[k]-value)*duct*(1.-iris_weight)*0.56;
                        value += wet*[0.122,0.088,0.073][k];
                    }
                    if taru {
                        // The full circular limbal ring used to show through
                        // to the very top of the eye. Let the upper lid rest
                        // over it. The lower arc stays open and reflects a
                        // little warm light from the cheek.
                        let (u,v) = socket;
                        // A higher arch with a slight temporal lift. Keep the lower lid
                        // close to the iris so the gaze remains level.
                        let top = v + 0.947 - 0.269*u*u + 0.045*u;
                        let bottom = 0.886 - 0.354*u*u - 0.048*u - v;
                        // Preserve an oval iris with a lit crescent and a warm lower lid.
                        // Keep all of this diffuse so the room light still controls it.
                        let crescent = ease(-0.16, 0.62, y) * iris_weight * iris;
                        value *= 1. - 0.29 * iris_weight * iris * (1. - ease(-0.28,0.62,y));
                        value += [0.026, 0.016, 0.014][k] * crescent;
                        value *= 0.74 + 0.26 * ease(-0.03, 0.40, top);
                        let shadow = [0.088,0.056,0.046][k];
                        let fold = [0.256,0.149,0.091][k];
                        let lid = shadow + (fold-shadow) * ease(0.042,0.44,-top);
                        value += (lid-value) * (1.-ease(-0.095,0.095,top));
                        let cheek = [0.224,0.131,0.083][k];
                        value += (cheek-value) * (1.-ease(-0.24,0.04,bottom)) * 0.86;
                        value += (shadow-value) * (1.-ease(0.0,0.15,bottom.abs())) * 0.55;
                        // Feather the dark square corners into the skin, without
                        // moving the pupil or its animated catchlight.
                        let arc = ((u/1.135).powi(2) + ((v + 0.04)/1.18).powi(2)).sqrt();
                        let corners = ease(0.833,1.10,arc) * (0.35 + 0.65 * ease(0.18,0.74,u.abs()));
                        let surround = fold * (1.32 + 0.28 * ease(-0.82, 0.93, v));
                        value += (surround - value) * 0.97 * corners;
                    }
                    let extent = if taru {1. - ease(1.35,1.65,socket.0.hypot(socket.1))} else {edge};
                    p[k] = ((old + (value - old) * extent) * 255.)
                        .round()
                        .clamp(0., 255.) as u8;
                }
            }
        }
    }
}
include!("eye_map.rs");

#[test]
fn all_eye_maps_are_bounded_and_recolorable() {
    let mut data = &include_bytes!("orbit.bin")[..];
    for race in 1..=8 {
        for style in 1..=8 {
            let size = MAP.iter().find(|v| v.0 == race * 10 + style).unwrap().1;
            assert!(supported(race, style, size, size));
            let count = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
            let (rows, next) = data[4..].split_at(count * 8);
            data = next;
            let mut globe = vec![false; 512 * 512];
            let mut previous = None;
            for row in rows.chunks_exact(8) {
                let id = u32::from_le_bytes(row[..4].try_into().unwrap()) & 0xfffff;
                assert!(id < 512 * 512 && previous.is_none_or(|p| id > p));
                globe[id as usize] = row[6] == 255;
                previous = Some(id);
            }
            let mut a = vec![132; size * size * 4];
            let mut b = a.clone();
            paint(&mut a, size, race, style, [160, 88, 38], true);
            paint(&mut b, size, race, style, [68, 101, 166], true);
            let mut changed = 0;
            for (i, (x, y)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
                assert_eq!(x[3], 132);
                if x != y {
                    changed += 1;
                    let uv = ((i / size) * 512 / size) * 512 + (i % size) * 512 / size;
                    assert!(globe[uv]);
                }
            }
            assert!(changed > 100);
        }
    }
    assert!(data.is_empty());
}


// Sample each column of cheek on the *current* atlas. Do this before
// custom marks, blush and iris painting, with no colour constant in
// the transition. Coordinates are expressed in 512-unit atlas space.
pub(super) fn cheek_light(code:u8,w:usize,tex:&mut [u8],mask:&[[u8;4]]) {
    let (cx,cy,half,tilt,source,weight):(f32,f32,f32,f32,usize,f32)=match code {
        13=>(88.,301.,71.,0.072,356,0.73),
        18=>(96.,280.,74.,0.066,329,0.74),
        27=>(98.,291.,78.,0.035,341,0.75),
        _=>return,
    };
    if w!=1024 || tex.len()!=w*w*4 {return;}
    let usable=|i:usize,px:&[u8]| {
        mask[i][0]<13 && mask[i][2]==0 && mask[i][3]==0 && px[3]>=246
            && px[0]>59 && px[0]>px[1] && (px[0] as i32-px[2] as i32)>20
    };
    for ix in ((cx-half)*2.) as usize..((cx+half)*2.) as usize {
        let x=(ix as f32+0.5)*0.5-cx;
        let dx=x/half;
        let mut colour=[0.;3];
        let mut n=0.;
        for j in (2*source-6..=2*source+6).step_by(2) {
            for i in (ix-8..=ix+8).step_by(2) {
                let k=j*w+i;
                let px=&tex[4*k..4*k+4];
                if !usable(k,px) || px[0]<103 {continue;}
                for ch in 0..3 {colour[ch]+=px[ch] as f32;}
                n+=1.;
            }
        }
        if n<8. {continue;}
        let cheek=colour.map(|p|p/n);
        for iy in ((cy-35.)*2.) as usize..2*source-6 {
            let i=iy*w+ix;
            let px=&mut tex[4*i..4*i+4];
            // Disconnected dabs of baked liner survive below the eye strip
            // on these three atlases. Use the subject's own cheek, leaving
            // the lash, the eyeball island and player markings independent.
            let px_x=ix as f32+0.5;
            let px_y=iy as f32+0.5;
            let (left,right,base,slope,offset)=match code {
                13=>(146.,227.,627.,-0.058,13.),
                18=>(144.,225.,587.,-0.053,10.),
                _ =>(143.,229.,611.,-0.023,15.),
            };
            let delta=px_y-base-(px_x-187.)*slope;
            let strip=ease(left-9.,left+10.,px_x)*(1.-ease(right-7.,right+5.,px_x))
                *ease(-11.,-4.,delta)*(1.-ease(2.,offset,delta));
            if strip>0. && px[3]>=246 && mask[i][0]<13 && mask[i][2]==0
                && mask[i][3]==0 && px[0]>=22 && px[0]>px[1] {
                let contact=0.72+0.18*ease(-5.,11.,delta);
                let strength=(1.-ease(0.58,contact+0.075,px[0] as f32/cheek[0]))*strip;
                for c in 0..3 {
                    let original=px[c] as f32;
                    px[c]=(original+(cheek[c]*contact-original)*strength).round() as u8;
                }
            }
            if !usable(i,px) {continue;}
            let y=(iy as f32+0.5)*0.5-cy+tilt*x;
            let fold=y+5.*dx*dx;
            let lower=ease(5.8,14.5,fold)*(1.-ease(20.,44.,fold));
            let temple=ease(0.35,0.70,dx.abs())*ease(-31.,-9.,y)*(1.-ease(5.,26.,y));
            let reach=(1.-ease(0.53,1.,dx.abs()))*ease(57.,105.,px[0] as f32);
            let gain=(lower*weight).max(temple*0.32)*reach;
            // Hue follows nearby skin. Keep local texture and a shallow
            // change in value, especially at the nose and upper lashes.
            let lum=0.299*px[0] as f32+0.587*px[1] as f32+0.114*px[2] as f32;
            let sample=0.299*cheek[0]+0.587*cheek[1]+0.114*cheek[2];
            let target=(0.884+0.114*ease(9.,45.,fold))*sample;
            let lift=(target-lum).clamp(-12.,43.);
            let value=(lum+lift)/sample.max(1.);
            for k in 0..3 {
                let old=px[k] as f32;
                let target=cheek[k]*value;
                px[k]=(old+(target-old)*gain).round() as u8;
            }
        }
    }
}
