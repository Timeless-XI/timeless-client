//! One draw-compatible sheet shared by the preview's scenery. Upper left is
//! reserved for noise and both shadow projections. Each other tile carries a
//! wrapping gutter so the minified stonework is clean at oblique angles.
use crate::dat::zone::Texture;
use glam::{Vec2, Vec3, vec2, vec3};
const WIDTH: usize = 4096;
const HEIGHT: usize = 8192;
const STEP: usize = 512;
const EDGE: usize = 16;
const INNER: usize = STEP - 2 * EDGE;
pub struct Sheet {
    pixels: Vec<u8>,
}
pub const fn paint(i: u32) -> u32 {
    ((192 + i) << 24) | 0xffffff
}
pub const BRAID: u32 = paint(32);
pub const INLAY: u32 = paint(33);
pub const SCREEN: u32 = paint(34);
pub const PENNANT: u32 = paint(35);
pub const ROSACE: u32 = paint(36);
pub const CANOPY: u32 = paint(37);
pub const MARQUETRY: u32 = paint(38);
pub const CASEMENT: u32 = paint(39);
impl Sheet {
    pub fn new(star: &super::everglass::Star) -> Self {
        let crystal = Embroidery::project(star);
        let mut s = Self { pixels: vec![0; WIDTH * HEIGHT * 4] };
        for i in 32..48 {
            s.fill(i, |uv| enamel(i, uv, &crystal));
        }
        s.fill(63, |uv| calf(uv, &crystal));
        // The sky is seamless in longitude. Index it by ray, not screen UV.
        // Keep all the original texture, light-field and shadow offsets.
        let bytes = include_bytes!("dust.png");
        let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("dust field");
        let mut data = vec![0u8; WIDTH * 2048 * 3];
        let info = decoder.next_frame(&mut data).expect("celestial field RGB");
        assert_eq!((info.width, info.height, info.color_type), (4096, 2048, png::ColorType::Rgb));
        // The fourth channel is linear height. The stratified stones, wood,
        // brass and twill are independent from the colour of the star field.
        let relief = include_bytes!("relief.png");
        let mut reader = png::Decoder::new(std::io::Cursor::new(relief)).read_info().expect("relief field");
        let mut table = vec![0; WIDTH * 2048];
        let tile = reader.next_frame(&mut table).expect("relief field Y");
        assert_eq!((tile.width, tile.height, tile.color_type), (4096, 2048, png::ColorType::Grayscale));
        for ((dst, src), &height) in
            s.pixels[4 * 6144 * WIDTH..].chunks_exact_mut(4).zip(data.chunks_exact(3)).zip(&table)
        {
            dst[..3].copy_from_slice(src);
            dst[3] = height;
        }
        s
    }
    fn fill(&mut self, i: usize, painter: impl Fn(Vec2) -> [u8; 4]) {
        assert!(i < 80);
        let x0 = STEP * if i >= 48 { (i - 48) % 8 } else { i % 4 + if i < 32 { 4 } else { 0 } };
        let y0 = STEP
            * if i >= 48 {
                8 + (i - 48) / 8
            } else if i < 32 {
                i / 4
            } else {
                4 + (i - 32) / 4
            };
        for y in 0..STEP {
            let dest = 4 * (x0 + WIDTH * (y0 + y));
            for x in 0..STEP {
                let uv = vec2(((x + INNER - EDGE) % INNER) as f32 + 0.5, ((y + INNER - EDGE) % INNER) as f32 + 0.5)
                    / INNER as f32;
                let at = dest + x * 4;
                self.pixels[at..at + 4].copy_from_slice(&painter(uv));
            }
        }
    }
    pub fn sample(&mut self, i: usize, tex: &Texture) {
        let (w, h) = (tex.width as usize, tex.height as usize);
        let raw = tex.rgba();
        assert!(w > 0 && h > 0 && raw.len() >= w * h * 4);
        self.fill(i, |uv| {
            let bounds = match i {
                11 => (0.504, 0.002, 0.492, 0.996),
                14 => (0.512, 0.0, 0.48, 1.),
                19 => (0.5, 0.50, 0.50, 0.50),
                21 => (0.259, 0.0, 0.74, 1.),
                _ => (0., 0., 1., 1.),
            };
            let uv = vec2(bounds.0, bounds.1) + uv * vec2(bounds.2, bounds.3);
            let p = uv * vec2(w as f32, h as f32) - Vec2::splat(0.5);
            let a = p.floor();
            let f = p - a;
            let (x, y) = ((a.x as isize + w as isize) as usize, (a.y as isize + h as isize) as usize);
            let at = |i: usize, j: usize, c: usize| raw[((j % h) * w + (i % w)) * 4 + c] as f32;
            std::array::from_fn(|c| {
                let row = |j| at(x, j, c) * (1. - f.x) + at(x + 1, j, c) * f.x;
                (row(y) * (1. - f.y) + row(y + 1) * f.y + 0.5) as u8
            })
        });
    }
    /// Two spare atlas tiles hold eighteen slices of the warm and cool
    /// lighting. Moving the camera cannot extinguish a distant window.
    pub fn lamplight(&mut self, lights: &[(Vec3, f32)]) {
        const N: usize = 160;
        let mut light = vec![Vec3::ZERO; 18 * N * N];
        for &(p, k) in lights {
            if p.z.abs() > 67. || p.x.abs() > 67. {
                continue;
            }
            let (channel, r, power) = if k == 0. {
                (Vec3::Z, 6.1, 0.595)
            } else if k < 0. {
                (Vec3::Y, k.abs() * 1.35, 0.982)
            } else {
                (Vec3::X, k * 1.24, if k < 2. { 0.342 } else { 0.487 })
            };
            let pos = vec3((p.x + 63.6) / 0.8, (p.z + 63.6) / 0.8, p.y + 1.);
            let span = Vec3::splat(r * 1.25);
            let min = (pos - span).max(Vec3::ZERO).as_uvec3();
            let max = (pos + span).ceil().min(vec3(159., 159., 17.)).as_uvec3();
            for j in min.z..=max.z {
                for v in min.y..=max.y {
                    for u in min.x..=max.x {
                        let delta = (vec3(u as f32, v as f32, j as f32) - pos) * vec3(0.8, 0.8, 1.);
                        let t = (1. - delta.length() / r).max(0.);
                        light[(j as usize * N + v as usize) * N + u as usize] +=
                            channel * (t * t * (3. - 2. * t)) * power;
                    }
                }
            }
        }
        for m in 0..2 {
            self.fill(30 + m, |uv| {
                let x = (INNER as f32 * uv.x) as usize;
                let y = (INNER as f32 * uv.y) as usize;
                let z = 9 * m + x / N + 3 * (y / N);
                let v = light[(z * N + y % N) * N + x % N];
                let v = Vec3::ONE - Vec3::ONE / (Vec3::ONE + v);
                [(v.x * 255.) as u8, (v.y * 255.) as u8, (v.z * 255.) as u8, 255]
            });
        }
    }
    pub fn finish(mut self, shadow: &[u8]) -> Texture {
        let pitch = super::shadow::RES * 4;
        for (src, row) in shadow.chunks_exact(pitch).zip(self.pixels.chunks_exact_mut(4 * WIDTH)) {
            row[..pitch].copy_from_slice(src)
        }
        super::illumination::print(&mut self.pixels, WIDTH);
        Texture::new("gullwatch".into(), 0, WIDTH as u32, HEIGHT as u32, self.pixels)
    }
}
fn repeat(a: f32) -> f32 {
    (a + 0.5).rem_euclid(1.) - 0.5
}
fn line(q: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    (q - a - d * ((q - a).dot(d) / d.length_squared()).clamp(0., 1.)).length()
}
fn edge(x: f32, w: f32) -> f32 {
    ((w - x) * 330. + 0.5).clamp(0., 1.)
}
// An orthographic impression of the installed Telepoint, shared by the
// banners, mosaic and bindings. The bowl and thread keep their original paths.
// The small depth buffer exists only while the texture sheet is being made.
const STITCH: usize = 192;
struct Embroidery(Vec<Vec3>);
impl Embroidery {
    fn project(star: &super::everglass::Star) -> Self {
        let mut pixels = vec![Vec3::ZERO; STITCH * STITCH];
        let mut depth = vec![f32::NEG_INFINITY; pixels.len()];
        let turn = glam::Quat::from_rotation_y(0.38);
        let light = vec3(-0.56, 0.74, 0.36).normalize();
        for tri in star.points.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|p| turn * p);
            let face = (b - a).cross(c - a).normalize_or_zero();
            let normal = if face.z < 0. { -face } else { face };
            let shade = normal.dot(light).max(0.);
            let thread = vec3(62., 137., 203.).lerp(vec3(235., 252., 255.), shade);
            let [u, v, w] = [a, b, c].map(|p| p.truncate() * vec2(3., -3.) + Vec2::splat(STITCH as f32 * 0.5));
            let det = (v - u).perp_dot(w - u);
            if det.abs() < 0.0001 {
                continue;
            }
            let lo = u.min(v).min(w).max(Vec2::ZERO);
            let hi = u.max(v).max(w).ceil().min(Vec2::splat(STITCH as f32));
            for y in lo.y as usize..hi.y as usize {
                for x in lo.x as usize..hi.x as usize {
                    let r = vec2(x as f32 + 0.5, y as f32 + 0.5) - u;
                    let s = r.perp_dot(w - u) / det;
                    let t = (v - u).perp_dot(r) / det;
                    if s < 0. || t < 0. || s + t > 1. {
                        continue;
                    }
                    let z = a.z + s * (b.z - a.z) + t * (c.z - a.z);
                    let k = y * STITCH + x;
                    if z > depth[k] {
                        depth[k] = z;
                        pixels[k] = thread + Vec3::splat(24. * (1. - normal.z));
                    }
                }
            }
        }
        Self(pixels)
    }

    fn sew(&self, p: Vec2, ground: Vec3) -> Vec3 {
        let uv = p * 3. + Vec2::splat(STITCH as f32 * 0.5);
        if uv.min_element() < 1. || uv.max_element() >= (STITCH - 1) as f32 {
            return ground;
        }
        let at = uv.y as usize * STITCH + uv.x as usize;
        let mut color = Vec3::ZERO;
        for i in [at, at - 1, at + 1, at - STITCH, at + STITCH] {
            color += if self.0[i] == Vec3::ZERO { ground } else { self.0[i] };
        }
        color * 0.2
    }
}
fn mark(crystal: &Embroidery, p: Vec2, base: Vec3) -> Vec3 {
    let a = p.abs();
    let mut art = base;
    let silver = vec3(216., 228., 244.);
    let ice = vec3(143., 198., 233.);
    let spark = p + vec2(0., 45.);
    let glow = (-spark.length_squared() / 642.).exp();
    art += vec3(21., 63., 93.) * glow;
    // Use the very same glassmaker's curve as the revolved 3D vessels.
    if a.y <= 78. {
        let (mut lo, mut hi) = (0., 1.);
        for _ in 0..10 {
            let t = 0.5 * (lo + hi);
            if super::everglass::profile(t).1 > a.y { lo = t } else { hi = t }
        }
        let r = super::everglass::profile(lo).0;
        let edge = r - a.x;
        if edge > 0. {
            art += vec3(5., 11., 15.);
        }
        art = art.lerp(silver, (2.12 - edge.abs()).clamp(0., 1.) * (0.52 + 0.48 * a.y / 78.));
        if p.y < -16. && p.y > -69. && p.x < 0. {
            art = art.lerp(ice, 0.49 * (1.44 - (edge - 7.41).abs()).clamp(0., 1.));
        }
    }
    for (h, w, k) in [(80., 54., 2.17), (84.5, 46., 1.58), (88.5, 32., 1.42)] {
        let t = (k + 0.31 - (a.y - h).abs()).clamp(0., 1.) * (w - a.x + 0.51).clamp(0., 1.);
        art = art.lerp(silver, t);
    }
    if (61.7..78.6).contains(&p.y) && a.x < 1.96 * (p.y - 61.1) {
        art = silver.lerp(vec3(108., 154., 198.), (p.y - 61.) / 17.62);
    }
    if p.y > -23. && p.y < 63. {
        let glint = vec2(a.x, repeat((p.y + 2.) / 7.) * 7.).length();
        art = art.lerp(silver, (1.56 - glint).clamp(0., 1.));
    }
    crystal.sew(spark, art)
}
fn enamel(i: usize, uv: Vec2, crystal: &Embroidery) -> [u8; 4] {
    let p = uv - Vec2::splat(0.5);
    let q = p.abs();
    let r = p.length();
    let u = q.max_element();
    let v = q.min_element();
    let phi = q.x.atan2(q.y);
    let bole = vec3(40., 54., 65.);
    let deep = vec3(29., 62., 76.);
    let teal = vec3(52., 122., 126.);
    let jade = vec3(93., 173., 158.);
    let ivory = vec3(237., 215., 166.);
    let gold = vec3(198., 149., 79.);
    let shade = vec3(114., 78., 52.);
    let azure = vec3(153., 219., 215.);
    let mut ink = deep;
    let mut alpha = 1.;
    let diamonds = repeat(uv.x * 4.).abs() + repeat(uv.y * 4.).abs();
    let seam = (diamonds - 0.5).abs();
    let rosette = 0.305 + 0.072 * (8. * phi).cos();
    match i {
        32 | 37 => {
            let d = q.x + q.y * 0.86;
            let border = q.y;
            ink = if i == 32 { teal } else { vec3(146., 65., 43.) };
            ink = ink.lerp(bole, edge(d, 0.31));
            ink = ink.lerp(if i == 32 { deep } else { shade }, edge((d - 0.5).abs(), 0.12));
            let curl = (q - vec2(0.25, 0.15)).length();
            ink = ink.lerp(gold, edge((curl - 0.178).abs(), 0.02));
            ink = ink.lerp(ivory, edge((d - 0.308).abs(), 0.016));
            ink = ink.lerp(jade, edge((d - 0.195).abs(), 0.029));
            ink = ink.lerp(ivory, edge(d, 0.101));
            if border > 0.339 {
                ink = deep;
            }
            if border > 0.371 && border < 0.42 {
                ink = gold;
            }
            if border > 0.448 {
                ink = shade;
            }
            if border > 0.467 {
                ink = ivory;
            }
        }
        33 | 36 => {
            let star = u.min((q.x + q.y) * 0.7071);
            ink = if i == 33 { vec3(193., 175., 135.) } else { deep };
            if u > 0.43 {
                ink = teal;
            }
            if u > 0.453 {
                ink = bole;
            }
            if u > 0.473 {
                ink = gold;
            }
            if u > 0.492 {
                ink = shade;
            }
            ink = ink.lerp(jade, edge((q - vec2(0.37, 0.37)).length(), 0.046));
            ink = ink.lerp(shade, edge(star, 0.319));
            ink = ink.lerp(ivory, edge(star, 0.302));
            ink = ink.lerp(deep, edge(star, 0.289));
            ink = ink.lerp(teal, edge((r - rosette * 0.65).abs(), 0.065));
            ink = ink.lerp(gold, edge((r - rosette * 0.65).abs(), 0.017));
            let leaf = vec2(u - 0.2, v * 2.85).length();
            ink = ink.lerp(azure, edge(leaf, 0.064));
            ink = ink.lerp(ivory, edge(r, 0.108));
            ink = ink.lerp(bole, edge(r, 0.09));
            ink = ink.lerp(if i == 36 { azure } else { gold }, edge(u + v, 0.072));
            if i == 36 {
                alpha = edge(r, 0.49);
            }
        }
        34 | 39 => {
            let p = (uv * 2.).fract() - Vec2::splat(0.5);
            let a = p.abs().max_element();
            let b = p.abs().element_sum() * 0.7071;
            let bar = (a.min(b) - 0.246).abs();
            let wood = edge(bar, 0.039).max(edge(seam, 0.068));
            ink = if i == 34 { shade } else { vec3(244., 181., 89.).lerp(azure, edge(a.min(b), 0.197)) };
            ink = ink.lerp(bole, wood);
            ink = ink.lerp(if i == 34 { vec3(133., 84., 45.) } else { shade }, edge(bar, 0.023).max(edge(seam, 0.035)));
            ink = ink.lerp(gold, edge(p.length(), 0.084));
            if i == 34 {
                alpha = wood.max(edge(p.length(), 0.094));
            }
        }
        35 => {
            alpha = edge(p.y + 0.38 * q.x, 0.495);
            let border = (q.x - 0.442).max(p.y + 0.38 * q.x - 0.45);
            ink = vec3(23., 35., 53.).lerp(deep, edge(seam, 0.058) * 0.36);
            // Needlework follows the slope of the two lower hems. The
            // three horizontal bars and the whole waist are left unbroken.
            let ornament = if p.y + 0.38 * q.x > q.x + 0.008 { q.x } else { p.y * 1.879 };
            let braid = vec2((border - 0.021) * 0.88, repeat(ornament * 18.) * 0.054);
            let plait = braid.abs().dot(Vec2::ONE);
            let outer = border.max(0.036 - uv.y);
            let silver = vec3(188., 207., 222.);
            ink = ink.lerp(vec3(38., 58., 80.), edge(-outer, 0.022));
            ink = ink.lerp(vec3(13., 22., 37.), edge(outer.abs(), 0.021));
            ink = ink.lerp(silver, edge(outer.abs(), 0.006));
            if outer == border && border > 0.004 {
                ink = ink.lerp(vec3(60., 89., 111.), 0.491);
                ink = ink.lerp(gold, edge((plait - 0.017).abs(), 0.0035) * 0.94);
                ink = ink.lerp(silver, edge(plait, 0.007));
            }
            ink = ink.lerp(azure, edge((border - 0.043).abs(), 0.0046) * 0.812);
            let cords = vec2(q.x - 0.399, repeat((uv.y - 0.15) * 17.) * 0.111);
            if p.y < 0.226 && p.y > -0.363 {
                ink = ink.lerp(vec3(92., 114., 141.), edge(cords.x.abs(), 0.003));
                ink = ink.lerp(silver, edge(cords.x.abs() + 0.6 * cords.y.abs(), 0.009));
            }
            let st = vec2(p.x * 152., (p.y + 0.046) * 278.);
            ink = mark(crystal, st, ink);
            for bottom in [-1., 1.] {
                let at = q.x + 1.86 * (p.y + 0.046 - bottom * 0.376).abs();
                ink = ink.lerp(shade, edge(at, 0.047));
                ink = ink.lerp(gold, edge((at - 0.043).abs(), 0.0051));
                ink = ink.lerp(azure, edge(at, 0.025));
            }
        }
        47 => {
            // Quay enamel. A travelling Everglass, its two wings cut into
            // thirds like a gull in flight. Wavy cancellation lines below.
            let night = vec3(17., 33., 58.);
            let silver = vec3(219., 228., 224.);
            ink = night.lerp(deep, edge(seam, 0.064) * 0.39).lerp(teal, 0.21 * r);
            let corner = (q - vec2(0.411, 0.407)).length();
            if u > 0.413 {
                ink = deep;
            }
            if u > 0.468 {
                ink = shade;
            }
            for (border, w, c) in [(0.443, 0.012, gold), (0.417, 0.004, ivory), (0.476, 0.005, ivory)] {
                ink = ink.lerp(c, edge((u - border).abs(), w));
            }
            ink = ink.lerp(gold, edge((corner - 0.047).abs(), 0.011));
            ink = ink.lerp(ivory, edge(corner, 0.024));
            for j in 0..3 {
                let f = j as f32;
                let t = (q.x - 0.095) / (0.299 - 0.043 * f);
                let y = -0.194 + f * 0.102 - 0.164 * t * t;
                if (0.0..1.).contains(&t) {
                    let d = (p.y - y).abs();
                    ink = ink.lerp(gold, edge(d, 0.044 * (1. - t * t)));
                    ink = ink.lerp(
                        if j == 0 { silver } else { ivory },
                        edge((p.y - y + 0.011 * (1. - t)).abs(), 0.021 * (1. - t * t)),
                    );
                }
                let wave = p.y - 0.221 - f * 0.054 + 0.022 * (26. * p.x + f * 0.89).sin();
                ink = ink
                    .lerp(if j == 0 { silver } else { jade }, edge(wave.abs(), 0.013) * edge(q.x, 0.337 - 0.053 * f));
            }
            let h = (p + vec2(0., 0.108)) * vec2(1.84, 1.);
            let d = h.length();
            ink = ink.lerp(night, edge(d, 0.277));
            ink = ink.lerp(gold, edge((d - 0.264).abs(), 0.009));
            if d < 0.242 {
                ink = mark(crystal, h * 413., ink);
            }
            for sign in [-1., 1.] {
                let glint = vec2(q.x - 0.294, p.y - 0.06 + 0.039 * sign).abs();
                ink = ink.lerp(azure, edge(glint.x * 2. + glint.y, 0.031));
            }
        }
        46 => {
            // A compass flower in the auction pavement, made of individual
            // tesserae. The bright and dark halves turn with each point.
            alpha = edge(r, 0.496);
            let a = repeat(phi * 4. / std::f32::consts::PI) * std::f32::consts::FRAC_PI_4;
            let t = vec2(r * a.cos(), r * a.sin());
            let limestone = vec3(204., 189., 154.);
            let umber = vec3(135., 77., 43.);
            ink = limestone;
            let stem = t.y.abs() + 0.316 * t.x;
            let star = stem.min(0.341 - 0.319 * t.x + t.y.abs());
            if star < 0.119 {
                ink = gold;
            }
            if star < 0.109 {
                ink = if a < 0. { deep } else { teal };
            }
            if star < 0.087 {
                ink = if a < 0. { jade } else { azure };
            }
            let almond = vec2(0.296, 0.106);
            let petal = (t.abs() - almond).length();
            let petal2 = (t.abs() - vec2(0.239, 0.066)).length();
            if petal < 0.072 && petal2 < 0.084 {
                ink = deep;
            }
            if petal < 0.06 && petal2 < 0.071 {
                ink = umber;
            }
            if petal < 0.044 && petal2 < 0.055 {
                ink = gold;
            }
            if (r - 0.375).abs() < 0.009 || (r - 0.464).abs() < 0.02 {
                ink = gold;
            }
            if (r - 0.418).abs() < 0.034 {
                ink = deep;
                let h = repeat(24. * phi / std::f32::consts::PI);
                let d = h.abs() * 0.071 + (r - 0.418).abs();
                if d < 0.032 {
                    ink = jade;
                }
                if d < 0.022 {
                    ink = teal;
                }
                if d < 0.012 {
                    ink = ivory;
                }
            }
            if r > 0.467 {
                ink = deep;
            }
            if (r - 0.48).abs() < 0.006 {
                ink = teal;
            }
            if r < 0.115 {
                ink = gold;
            }
            if r < 0.105 {
                ink = deep;
            }
            if r < 0.087 {
                ink = teal;
            }
            if r < 0.076 {
                ink = jade;
            }
            if t.y.abs() + 0.593 * t.x < 0.051 {
                ink = if a < 0. { ivory } else { gold };
            }
            let ring = (r * 58.).round().max(1.);
            let grout = repeat(r * 58. + 0.5).abs().min(repeat(p.y.atan2(p.x) * ring + ring * 0.33).abs());
            ink =
                ink * (1. + 0.089 * (47. * ring + 18. * (phi * ring).round()).cos()) * (1. - 0.34 * edge(grout, 0.061));
        }
        45 => {
            // Leaded twelve-petal rose at the Keeper's beacon. Rendered through
            // a circle mask, the silver mark is set back from the brass tracery.
            alpha = edge(r, 0.497);
            let sky = vec3(24., 43., 81.);
            let sea = vec3(27., 116., 161.);
            let dawn = vec3(230., 139., 68.);
            let glass = vec3(98., 202., 223.);
            let lead = vec3(34., 42., 49.);
            let k = repeat(phi * 6. / std::f32::consts::PI) * std::f32::consts::PI / 6.;
            let t = vec2(k.cos(), k.sin()) * r;
            let oval = (t - vec2(0.356, 0.)) * vec2(0.73, 1.);
            let radius = oval.length();
            ink = sky.lerp(sea, 0.24 + 0.32 * (phi * 12.).cos() + 0.29 * (phi * 24.).cos());
            if k.abs() > 0.24 {
                ink = lead;
            }
            if radius < 0.078 {
                ink = gold;
            }
            if radius < 0.073 {
                ink = lead;
            }
            if radius < 0.066 {
                ink = if t.x > 0.363 { glass } else { sea };
            }
            if radius < 0.053 {
                ink = sky;
            }
            let gem = (t.x - 0.366).abs() * 0.62 + t.y.abs();
            if gem < 0.051 {
                ink = gold;
            }
            if gem < 0.045 {
                ink = lead;
            }
            if gem < 0.038 {
                ink = if k > 0. { ivory } else { dawn };
            }
            let teardrop = (vec2((0.2618 - k.abs()).sin(), (0.2618 - k.abs()).cos()) * r - vec2(0., 0.414)).length();
            if teardrop < 0.041 {
                ink = lead;
            }
            if teardrop < 0.034 {
                ink = teal;
            }
            if teardrop < 0.027 {
                ink = jade;
            }
            if (r - 0.456).abs() < 0.006 {
                ink = lead;
            }
            if (r - 0.47).abs() < 0.008 {
                ink = dawn;
            }
            if r < 0.264 {
                ink = gold;
            }
            if r < 0.25 {
                ink = lead;
            }
            if r < 0.238 {
                ink = glass;
            }
            if r < 0.229 {
                let panes = (r * 12.).fract();
                let mut mid = sky.lerp(sea, (0.18 + 0.071 * (phi * 8.).cos()) * (0.47 + panes));
                if (phi * 6.).sin().abs() < 0.046 && r > 0.161 {
                    mid = lead;
                }
                ink = mark(crystal, p * 455., mid);
            }
        }
        43 | 44 => {
            let steel = vec3(173., 193., 213.);
            let cloud = vec3(62., 78., 111.);
            let nickel = vec3(115., 162., 199.);
            let sky = vec3(21., 34., 62.);
            ink = sky.lerp(cloud, edge(r, 0.46) * 0.21);
            if i == 43 {
                alpha = edge(r, 0.498);
                let g = phi * 24.;
                let t = vec2(r - 0.423, 0.052 * g.sin()).length();
                ink = ink.lerp(nickel, edge((t - 0.021).abs(), 0.0043));
                if q.y < 0.38 && r > 0.311 {
                    let crossed =
                        line(q, vec2(0.27, 0.), vec2(0.19, 0.34)).min(line(q, vec2(0.264, 0.1), vec2(0.117, 0.362)));
                    ink = ink.lerp(cloud, edge(crossed, 0.004));
                }
                ink = ink.lerp(steel, edge((r - 0.391).abs(), 0.0041).max(edge((r - 0.46).abs(), 0.006)));
                if (r - 0.466).abs() < 0.012 && (phi * 60.).sin().abs() < 0.318 {
                    ink = gold;
                }
                ink = ink.lerp(gold, edge((r - 0.493).abs(), 0.0067));
                ink = mark(crystal, p * vec2(259., 258.), ink);
            } else {
                if u > 0.446 {
                    ink = steel;
                }
                if u > 0.467 {
                    ink = deep;
                }
                if u > 0.482 {
                    ink = gold;
                }
                ink = mark(crystal, vec2(p.x * 153., p.y * 224.), ink);
            }
        }
        41 | 42 => {
            let silver = vec3(191., 210., 235.);
            let cool = vec3(94., 142., 203.);
            let dark = vec3(16., 31., 55.);
            ink = dark.lerp(vec3(54., 73., 104.), edge(seam, 0.1) * 0.48);
            // Tangent almond curves repeat continuously in the engraved frieze.
            let d = (vec2(q.x, 0.562 - q.y) * vec2(0.82, 0.791)).length();
            let a = (vec2(0.5 - q.x, 0.496 - q.y) * vec2(0.84, 0.883)).length();
            ink = ink.lerp(cool, edge((d - 0.41).abs(), 0.094));
            ink = ink.lerp(dark, edge((d - 0.41).abs(), 0.081));
            ink = ink.lerp(silver, edge((d - 0.41).abs(), 0.018));
            ink = ink.lerp(cool, edge((a - 0.351).abs(), 0.03));
            ink = ink.lerp(silver, edge((a - 0.351).abs(), 0.011));
            let star = (u * 0.76 + v * 2.91).min((u + v) * 1.98);
            ink = ink.lerp(silver, edge(star, 0.264));
            ink = ink.lerp(cool, edge(star, 0.172));
            if q.y > 0.412 {
                ink = cool;
            }
            if q.y > 0.438 {
                ink = dark;
            }
            if q.y > 0.467 {
                ink = silver;
            }
            if i == 42 {
                let shield = vec2(p.x * 1.73, p.y).length();
                if shield < 0.392 {
                    ink = dark;
                }
                if (shield - 0.363).abs() < 0.006 {
                    ink = silver;
                }
                if shield < 0.339 {
                    ink = mark(crystal, p * vec2(489., 282.), ink);
                }
            }
        }
        40 => {
            ink = vec3(67., 87., 114.).lerp(vec3(173., 205., 227.), edge(seam, 0.048));
            if q.y > 0.401 {
                ink = vec3(207., 224., 245.);
            }
        }
        38 => {
            ink = shade.lerp(vec3(90., 51., 33.), 0.57);
            if u > 0.4 {
                ink = bole;
            }
            if (u - 0.444).abs() < 0.015 {
                ink = gold;
            }
            if (u - 0.394).abs() < 0.012 {
                ink = ivory;
            }
            if (r - rosette * 0.91).abs() < 0.017 {
                ink = gold;
            }
            if (r - 0.179).abs() < 0.015 {
                ink = jade;
            }
            if u + v < 0.17 {
                ink = teal;
            }
            if u + v < 0.091 {
                ink = ivory;
            }
        }
        _ => {}
    }
    // Tiny tesserae, uneven copper oxidation and the alternating weft.
    let joints = if matches!(i, 32 | 33 | 36) {
        let cell = (uv * vec2(26., 26.)).fract();
        0.20 * edge(cell.min_element(), 0.057)
    } else {
        0.
    };
    let grain = ((174.1 * uv.x).sin() * (207.5 * uv.y).cos()).abs() * 0.067;
    let wear = 0.964 + grain + 0.047 * (19.6 * uv.y + 4. * (21.6 * uv.x).sin()).sin() - joints;
    let c = ink * wear;
    [c.x as u8, c.y as u8, c.z as u8, (alpha * 255.) as u8]
}

// A private bindery. Sixteen original spine stamps, eight leather dyes,
// vegetable sizing, raised sewing stations and the owner's glass colophon.
// Reserved tile 63. Used on physical volumes, never as a flat shelf.
fn calf(uv: Vec2, crystal: &Embroidery) -> [u8; 4] {
    let s = uv * vec2(8., 2.);
    let n = s.x.floor() as usize + 8 * s.y.floor() as usize;
    let Vec2 { x, y } = s.fract();
    let fade = ((x - 0.5).abs() * 2.).powi(3);
    let d = y.min(1. - y);
    let cells = uv * 480.;
    let mut state = (cells.x as u32 * 37 + cells.y as u32 * 431).wrapping_mul(0x9e3779b9);
    state ^= state >> 16;
    state = state.wrapping_mul(0x21f0aaad);
    let pit = (state >> 8) as f32 / 16777216.;
    let dye = [
        vec3(112., 43., 32.),
        vec3(41., 85., 80.),
        vec3(91., 54., 39.),
        vec3(123., 74., 40.),
        vec3(48., 57., 78.),
        vec3(73., 40., 41.),
        vec3(123., 92., 53.),
        vec3(71., 84., 68.),
    ][n % 8];
    let spot = (s.x * 13. + 1.7 * (s.y * 11.).sin()).cos() * (s.y * 19.3 + s.x * 5.31).sin();
    let wear = 0.955 + 0.121 * spot + 0.261 * pit - 0.033 * (s.x * 131.).cos();
    let bright = vec3(242., 199., 120.) * (0.711 + 0.363 * pit);
    let mut tone = dye;
    let band = (d - 0.093).abs().min((d - 0.371).abs());
    if band < 0.034 {
        tone *= 0.641 + 0.658 * ((band + 0.011) * 59.).cos().max(0.);
    }
    if (band - 0.024).abs() < 0.0043 || (d - 0.057).abs() < 0.006 {
        tone = bright;
    }
    let x = x - 0.5;
    if x.abs() < 0.349 && (y - 0.231).abs() < 0.083 {
        tone *= 0.63;
        if x.abs() > 0.317 || (y - 0.231).abs() > 0.074 {
            tone = bright;
        }
        let p = vec2(x, (y - 0.231) * 4.);
        if n % 3 == 0 {
            tone = mark(crystal, p * 327., tone);
        } else {
            let r = p.length();
            if (r - 0.191).abs() < 0.017 || (p.x.abs() * 0.89 + p.y.abs() - 0.154).abs() < 0.021 || r < 0.034 {
                tone = bright;
            }
        }
    }
    if (y - 0.808).abs() < 0.047 && x.abs() < 0.229 {
        let div = (1 + n % 4) as f32;
        if ((x * 2.18 + 0.5) * div).fract() < 0.183 {
            tone = bright;
        }
    }
    if n >= 8 && (y - 0.501).abs() < 0.083 && x.abs() < 0.301 {
        tone = vec3(193., 162., 108.);
        if x.abs() < 0.202 && (y * 117.).sin() > 0.67 {
            tone *= 0.521;
        }
    }
    tone *= wear * (1. - 0.621 * fade) * (0.47 + 0.53 * (d * 32.).min(1.));
    if pit < 0.029 && tone.x > 156. {
        tone = tone.lerp(dye, 0.84);
    }
    [tone.x as u8, tone.y as u8, tone.z as u8, 255]
}
