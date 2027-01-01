//! Houses beyond the shop counters. The lower walls follow the slope of
//! the rock. Deep windows, curved balconies and separate eaves are legible
//! from both the street below and a seat on the courier.
use super::{atelier::*, mesh::*, ornament::*};
use glam::{Vec3, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const OX: u32 = 0x0e533a2a;
const IRON: u32 = 0x042d4348;
const FERN: u32 = 0x087da564;
const ROSE: u32 = 0x13da8c83;
const WHITE: u32 = 0x13fff2c7;
impl Builder {
    // A hopper box with planted aubrieta spilling over its front lip.
    pub fn sill(&mut self, p: Vec3, f: Vec3, w: f32, rng: &mut Rng) {
        let x = Y.cross(f);
        self.box_axes(p, x * w * 0.5, Y * 0.107, f * 0.175, OAK);
        self.box_axes(p + Y * 0.097, x * w * 0.527, Y * 0.034, f * 0.204, TRIM);
        self.box_axes(p + Y * 0.13, x * w * 0.496, Y * 0.012, f * 0.147, OX);
        for k in [-1., 1.] {
            self.box_axes(p + x * k * w * 0.41 - Y * 0.101, x * 0.047, Y * 0.072, f * 0.22, IRON);
        }
        for j in 0..(w * 5.) as usize {
            let q = p + x * (rng.next() - 0.5) * w + Y * 0.125 + f * 0.051;
            let s = rng.range(0.315, 0.543);
            self.tuft(q, s, FERN, rng);
            self.flower(q, rng.range(0.33, 0.57), if j % 3 == 0 { WHITE } else { ROSE }, rng);
            if j % 2 == 0 {
                self.spray(q + f * 0.154, x * 0.141, -Y * s * 0.76 + f * 0.083, f, LEAF);
            }
        }
    }
    pub fn window_bay(&mut self, p: Vec3, f: Vec3, w: f32, h: f32, style: usize, rng: &mut Rng) {
        let x = Y.cross(f);
        let w = w * 0.5;
        self.box_axes(p, x * (w + 0.126), Y * (h * 0.5 + 0.107), f * 0.089, OX);
        self.box_axes(p + f * 0.102, x * w, Y * h * 0.5, f * 0.018, SLATE);
        if style % 3 != 2 {
            self.grille(p + f * 0.125, x * w * 0.951, Y * h * 0.481, true);
        } else {
            for k in [-1., 1.] {
                self.box_axes(p + x * w * k * 0.5 + f * 0.147, x * w * 0.49, Y * h * 0.48, f * 0.04, OAK);
                for j in 0..9 {
                    let r = p + x * w * k * 0.5 + f * 0.205 + Y * h * (j as f32 - 4.) * 0.097;
                    self.box_axes(r, x * w * 0.409, Y * 0.033 - f * 0.024, Y * 0.017 + f * 0.021, OX);
                }
            }
        }
        for k in [-1., 1.] {
            let q = p + x * (w + 0.11) * k;
            self.box_axes(q + f * 0.048, x * 0.064, Y * (h * 0.53 + 0.082), f * 0.119, MARL);
            self.box_axes(q + f * 0.161, x * 0.014, Y * h * 0.457, f * 0.017, TRIM);
            self.box_axes(p + Y * (h * 0.5 + 0.082) * k + f * 0.06, x * (w + 0.217), Y * 0.078, f * 0.194, STONE);
            if style % 3 == 1 {
                self.shutters(q, f, h, w, k);
            }
        }
        let apex = p + Y * (h * 0.5 + 0.099) + f * 0.074;
        self.fanlight(apex, x, f, w, style % 3);
        if style % 3 == 0 {
            self.sill(p - Y * (h * 0.5 + 0.193) + f * 0.29, f, w * 2.17, rng);
        }
    }
    fn balcony(&mut self, p: Vec3, f: Vec3, w: f32) {
        let x = Y.cross(f);
        let nose = p + f * 1.01;
        self.box_axes(p + f * 0.55, x * w * 0.51, Y * 0.105, f * 0.59, OX);
        self.panel(p + f * 1.151, x * w * 0.512, Y * 0.09, BRAID, (w * 2.).round(), 1.);
        self.box_axes(nose + Y * 1.017, x * w * 0.52, Y * 0.066, f * 0.084, HONEY);
        for k in [-1., 1.] {
            let q = nose + x * k * w * 0.483;
            self.beam(q - Y * 0.048, q - f * 1.04 - Y * 0.93, 0.14, OX);
            self.beam(q + Y * 1.02, q - f * 1.1 + Y * 1.02, 0.116, OAK);
            self.box_axes(q + Y * 0.57, Y * 0.66, x * 0.078, f * 0.083, OX);
            self.crystal(q + Y * 1.137, 0.091, 0.29, HONEY);
        }
        let n = (w * 2.47) as usize;
        for j in 0..n {
            let q = nose + x * w * ((j as f32 + 0.5) / n as f32 - 0.5);
            self.baluster(q + Y * 0.099, 1.);
        }
    }
    pub fn hip(&mut self, p: Vec3, f: Vec3, w: f32, r: f32, h: f32, colour: u32) {
        let x = Y.cross(f);
        // A length of tile courses with an upturned drip edge at the hip.
        let half = (w - r * 0.85).max(0.19);
        let at = |k: f32, t: f32, s: f32| {
            p + x * (w - (w - half) * t) * k
                + f * r * (1. - t) * s
                + Y * (h * (t * 0.82 + t * t * 0.18) + 0.18 * (1. - t).powi(11))
        };
        for s in [-1., 1.] {
            let n = (h / 0.355).ceil().max(5.) as usize;
            for j in 0..n {
                let t = j as f32 / n as f32;
                let m = (j + 1) as f32 / n as f32;
                let bias = 0.;
                let row = |k: f32, d: f32| at(k, d, s) + Y * bias;
                let a = row(-1., t);
                let b = row(1., t);
                let c = row(1., m);
                let d = row(-1., m);
                self.slates(
                    [a, b, c, d],
                    (Y * r + f * h * s).normalize(),
                    tint(colour, 0.943 + 0.035 * (j % 4) as f32),
                    j,
                );
                self.slates(
                    [at(s, t, -1.), at(s, t, 1.), at(s, m, 1.), at(s, m, -1.)],
                    (Y * r + x * h * s).normalize(),
                    colour,
                    j,
                );
                self.beam(a, b, 0.082, tint(colour, 0.641));
                if j > 0 {
                    self.beam(at(s, t, 1.) + Y * bias, at(s, t, -1.) + Y * bias, 0.082, tint(colour, 0.61));
                }
            }
            self.box_axes(p + f * s * r, x * w, Y * 0.149, f * 0.114, OX);
            self.box_axes(p + x * s * w, x * 0.114, Y * 0.149, f * r, OX);
            self.panel(p + f * (r + 0.121) * s, x * w, Y * 0.121, BRAID, (w * 2.73).round(), 1.);
            for k in [-1., 1.] {
                let a = at(k, 0., s);
                for j in 0..6 {
                    let edge = |t: f32| at(k, t, s) + Y * 0.057;
                    self.beam(edge(j as f32 / 6.), edge((j + 1) as f32 / 6.), 0.147, TRIM);
                }
                self.crystal(a - Y * 0.059, 0.097, 0.431, TRIM);
                self.beam(a - Y * 0.364, a - Y * 0.97 - (x * k + f * s) * 0.82, 0.173, OX);
            }
        }
        self.beam(p + Y * (h + 0.11) - x * (half + 0.226), p + Y * (h + 0.11) + x * (half + 0.226), 0.219, OX);
    }
}
// A row of houses backs onto a single long rock shelf. Eaves overhang
// on both sides so that the skyline works when looking in from the sea.
fn house(b: &mut Builder, p: Vec3, a: f32, width: f32, d: f32, storeys: usize, form: usize, rng: &mut Rng) {
    let f = rad(a);
    let x = Y.cross(f);
    let ochre = 0x02ebc093;
    let plaster = [MARL, PALE, ochre, 0x02ca9985, 0x02ced4bf, 0x02ded0ac][form % 6];
    let roof = [VERMILION, LAPIS, JADE, 0x0f6f4141, 0x0f42807e, 0x0fbc744d][form % 6];
    let frame = if form % 3 == 2 { 0x0e325960 } else { OX };
    let w = width * 0.5;
    let d = d * 0.5;
    let h = if form % 2 == 0 { 3.36 } else { 3.61 };
    let top = p + Y * (h * storeys as f32);
    let refuge = form == 1 && p.z < -18.0;
    if !refuge {
        b.wall(p - Y * 3., width + 0.38, d * 2. + 0.41, h * storeys as f32 + 4.3, a);
    } else {
        super::refuge::build(b, w, d, h);
    }
    b.box_axes(p - Y * 2.32, x * (w + 0.09), Y * 2.57, f * (d + 0.09), STONE);
    for (y, r, c) in [(0.13, 0.21, SLATE), (-0.09, 0.25, MARL), (-0.39, 0.21, TRIM), (-3.72, 0.19, SLATE)] {
        b.box_axes(p + Y * y, x * (w + r), Y * 0.127, f * (d + r), c);
    }
    let bays = if width > 7.3 { 3 } else { 2 };
    for tier in 0..storeys {
        let root = p + Y * h * tier as f32;
        let extra = if tier == 0 { 0. } else { 0.18 };
        let d = d + extra;
        let w = w + extra * 0.53;
        let face = root + f * d;
        if !(tier == 0 && refuge) {
            b.box_axes(root + Y * h * 0.5, x * w, Y * (h * 0.5), f * d, if tier == 0 { STONE } else { plaster });
        }
        b.box_axes(root + Y * 0.11, x * (w + 0.152), Y * 0.11, f * (d + 0.16), frame);
        b.box_axes(root + Y * 0.21, x * (w + 0.191), Y * 0.053, f * (d + 0.19), TRIM);
        b.box_axes(root + Y * (h - 0.224), x * (w + 0.06), Y * 0.08, f * (d + 0.059), OAK);
        b.panel(
            face + f * 0.078 + Y * (h - 0.345),
            x * w,
            Y * 0.099,
            if form % 2 == 0 { BRAID } else { CANOPY },
            (w * 3.1).ceil(),
            1.,
        );
        for k in [-1., 1.] {
            let corner = face + x * w * k;
            for o in [corner, corner - f * d * 2.] {
                b.box_axes(o + Y * h * 0.5, x * 0.109, Y * h * 0.49, f * 0.11, frame);
                b.box_axes(o + Y * 0.59, x * 0.158, Y * 0.307, f * 0.157, if tier == 0 { MARL } else { frame });
                b.box_axes(o + Y * 0.91, x * 0.184, Y * 0.061, f * 0.174, TRIM);
            }
            b.beam(corner - x * k * 0.72 + Y * (h - 0.13), corner + Y * (h - 1.08), 0.14, frame);
            let side = root + x * w * k + Y * 1.58;
            if (k < 0.) == (form % 2 == 0) && tier > 0 {
                for j in [-1., 1.] {
                    let q = side + f * d * 0.4 * j;
                    if form == 0 && p.z > 15. && p.x < 0. {
                        // The ledge here is seen at eye level on the
                        // descent from the meadow. Pick out this one home.
                        let front = x * k;
                        let box_centre = q + front * 0.281 - Y * 0.923;
                        let mut seed = Rng(if j < 0. { 7659 } else { 2651 });
                        b.sill(box_centre, front, 1.456, &mut seed);
                        for flank in [-1., 1.] {
                            let prop = box_centre + f * 0.519 * flank - Y * 0.16;
                            b.beam(prop + front * 0.117, prop - front * 0.322 - Y * 0.302, 0.058, frame);
                            b.pin(prop + front * 0.177 + Y * 0.133, front * 0.037, 0.046, TRIM);
                        }
                        let head = q + Y * 0.873 + front * 0.048;
                        b.box_axes(head, f * 0.743, Y * 0.039, front * 0.123, OX);
                        b.box_axes(head + Y * 0.041, f * 0.782, Y * 0.021, front * 0.131, TRIM);
                    }
                    b.grille(q + x * k * 0.067, -f * k * 0.54, Y * 0.73, true);
                }
            } else {
                b.grille(side + x * k * 0.068, -f * k * 0.62, Y * 0.72, true);
            }
            if p.z < -18. && tier == 0 {
                let head = side + x * k * 0.11 + Y * 0.867;
                b.box_axes(head, x * 0.156, Y * 0.091, f * 1.071, frame);
                b.sill(side + x * k * 0.37 - Y * 0.927, x * k, 1.59, &mut Rng(8723 + form as u32));
            }
        }
        sea_wall(b, root - f * d, -f, w, h, tier, form);
        for j in 0..bays {
            let offset = w * ((2 * j + 1) as f32 / bays as f32 - 1.);
            let centre = face + x * offset;
            let style = (form + tier + j) % 3;
            if tier == 0 && j == (bays - 1) / 2 {
                if p.x > 45. {
                    // The garden overlooks the back of these houses. Their
                    // lower floors sit below the rail, with no public landing.
                    b.window_bay(centre + Y * 1.98, f, 1.177, 1.135, style, &mut Rng(7821 + form as u32));
                } else if !refuge {
                    super::doorstone::stoop(b, centre, f, form);
                }
            } else {
                b.window_bay(centre + Y * 1.52, f, 1.177, 1.345, style, rng);
            }
            if j > 0 {
                b.box_axes(centre - x * w / (bays as f32) + Y * h * 0.5, x * 0.078, Y * h * 0.49, f * 0.097, frame);
            }
        }
        if tier > 0 && tier % 2 == 1 {
            if form % 2 == 0 {
                b.balcony(face + Y * 0.06, f, w * 1.62);
            } else {
                let z = face + Y * 0.1;
                b.box_axes(z + f * 0.51, x * (w + 0.2), Y * 0.093 - f * 0.043, Y * 0.208 + f * 0.751, roof);
                b.panel(z + f * 1.282 + Y * 0.198, x * (w + 0.22), Y * 0.101, CANOPY, (w * 1.73).round(), 1.);
                for j in 0..4 {
                    let v = z + x * w * (j as f32 / 1.5 - 1.);
                    b.beam(v - Y * 0.83, v + f * 1.129 + Y * 0.068, 0.142, frame);
                }
            }
        }
    }
    super::doorstone::doorstep(b, p + f * d, f, w, d, h, storeys, form);
    super::attic::finish(b, top, f, w, d, form, roof);
}

fn belvedere(b: &mut Builder, p: Vec3, r: f32, h: f32, colour: u32) {
    b.block(p - Y * 3., r, h + 6.61);
    b.cone(p - Y * 4.36, r * 1.048, r * 0.87, h + 4.36, 12, STONE);
    for (q, r1, r2, height, c) in [
        (-0.09, 1.17, 1.17, 0.22, SLATE),
        (0.12, 1.149, 1.087, 0.13, TRIM),
        (h - 3.44, 1., 0.907, 0.21, TRIM),
        (h - 1., 0.902, 1.042, 0.74, PALE),
        (h - 0.26, 1.081, 1.081, 0.227, TRIM),
        (h - 0.04, 1.116, 1.116, 0.183, SLATE),
        (h + 0.14, 1.012, 1., 0.516, MARL),
    ] {
        b.cone(p + Y * q, r * r1, r * r2, height, 12, c);
    }
    let q = p + Y * h;
    b.frieze(q + Y * 0.164, r * 1.022, 0.473, 12, BRAID, 12.);
    b.ring(q + Y * 0.71, r * 0.979, 0.173, 0.126, 12, HONEY);
    for j in 0..12 {
        let k = circle(j, 12);
        let d = rad(k);
        let u = rad(k + PI / 12.);
        let x = Y.cross(u);
        let side = q + d * r * 0.916;
        b.drum(side + Y * 0.678, 0.119, 3.22, 8, MARL);
        b.drum(side + Y * 2.901, 0.182, 0.221, 8, TRIM);
        let cap = q + u * r * 0.885;
        b.arcade(cap + Y * 3.07, x, r * 0.237, 0.661, 0.19, PALE);
        if j % 2 == 1 {
            b.pendant(cap + Y * 3.73, 0.791, 0.911, LIGHT);
            let s = p + u * r * 0.923 + Y * (h - 2.36);
            b.panel(s, x * r * 0.219, Y * 0.689, CASEMENT, 1., 1.);
            b.box_axes(s - Y * 0.737, x * r * 0.24, Y * 0.055, u * 0.097, TRIM);
        } else {
            let len = h - 4.;
            let start = p + u * r * 1.013 + Y * len;
            b.beam(start - u * 0.513, start + u * 0.424, 0.137, OX);
            b.pennant(start + u * 0.333, k, 0x148d8269, 1.184);
        }
    }
    b.tiled_roof(q + Y * 4.04, r * 1.191, r * 1.077, 24, colour, true);
    b.drum(q + Y * 0.65, 0.41, 3.39, 10, OAK);
}
pub fn build(b: &mut Builder, rng: &mut Rng) {
    // The hearths follow the west wall. The long views need a gap in the
    // skyline for the observation deck of the bell tower.
    for (p, a, w, d, n, id) in [
        (vec3(-55.2, 2.71, 0.), 1.57, 7.7, 6.13, 2, 3),
        (vec3(-53.25, 2.95, -8.06), 1.084, 6.7, 5.61, 3, 2),
        (vec3(-53.18, 2.77, 8.44), 2.036, 7.4, 5.3, 2, 5),
        (vec3(-46.48, 3.57, 14.36), 2.71, 6.71, 5.39, 3, 4),
        (vec3(-40.02, 3.013, 16.74), 3.04, 5.83, 5.54, 2, 0),
        (vec3(-10., 2.89, -19.79), 0.49, 7.19, 5.6, 2, 1),
        (vec3(10.67, 2.79, -19.71), -0.43, 6.7, 5.1, 2, 5),
        (vec3(53.88, 2.42, 8.41), -2.14, 7.3, 5.7, 2, 0),
        (vec3(47.11, 2.24, 15.71), -2.78, 6.72, 5.9, 2, 2),
    ] {
        house(b, p, a, w, d, n, id, rng);
    }
    belvedere(b, vec3(-56.22, 3., 14.76), 2.82, 9.82, LAPIS);
    belvedere(b, vec3(56.49, 2., -7.84), 2.566, 7.6, VERMILION);
    for (p, r) in [
        (vec3(-53., 2.52, 1.), 10.78),
        (vec3(-48.2, 1.94, 13.1), 12.16),
        (vec3(-53., 2.52, -8.9), 6.38),
        (vec3(53., 1.81, 9.63), 9.9),
        (vec3(55., 1.74, -6.1), 6.831),
        (vec3(47., 1.93, 15.04), 7.166),
        (vec3(-9.45, 2.7, -18.85), 5.47),
        (vec3(10.29, 2.61, -19.), 5.67),
    ] {
        super::hills::ledge(b, p, r, rng);
    }
    for (p, s) in [
        (vec3(-56.2, 2.86, -12.31), 1.46),
        (vec3(-46.2, 2.16, 18.81), 1.56),
        (vec3(-51.42, 2.67, 18.82), 0.87),
        (vec3(55., 1.93, 13.4), 1.24),
        (vec3(57.21, 1.88, 2.03), 1.97),
        (vec3(-14.33, 2.68, -17.51), 0.68),
        (vec3(6.58, 2.597, -21.), 1.13),
    ] {
        b.tree(p, s, false, rng);
    }
}
// The back of the town houses can be seen at eye level on the way in.
// Deep windward loggias keep out the salt. On the sunnier side there is a
// short bracketed awning with boxes of flowers under the windows.
fn sea_wall(b: &mut Builder, origin: Vec3, f: Vec3, w: f32, h: f32, tier: usize, form: usize) {
    let mut foliage = Rng(45_972 + form as u32 * 863 + tier as u32);
    let x = Y.cross(f);
    let apron = if form % 2 == 0 || form == 1 { LAPIS } else { VERMILION };
    let brick = if form % 2 == 0 || form == 1 { BRAID } else { CANOPY };
    let wood = if form == 1 { 0x0e3c5859 } else { OX };
    let bay = form % 3 == 1 && tier == 1;
    let rib = if bay { 0.899 } else { 0.33 };
    let depth = if bay { 0.847 } else { 0. };
    let front = origin + f * (depth + 0.004);
    let lintel = front + Y * (h - 0.241);
    if bay {
        b.box_axes(origin + f * 0.422 + Y * 1.568, x * (w - 0.233), Y * 1.32, f * 0.429, 0x02b9956d);
        b.box_axes(origin + f * 0.496 + Y * 0.271, x * (w - 0.151), Y * 0.166, f * 0.503, wood);
        b.panel(front + f * 0.161 + Y * 0.276, x * (w - 0.14), Y * 0.135, brick, 14., 1.);
    }
    let span = if bay { w - 0.259 } else { w };
    for s in [-1., 1.] {
        let q = origin + x * span * s;
        if bay {
            b.beam(q + f * 0.942 + Y * 0.268, q - Y * 0.916, 0.158, OX);
            b.beam(q + f * 0.913 + Y * 0.203, q + f * 0.913 + Y * (h - 0.229), 0.143, wood);
            b.lodging(q + f * 0.419 + x * 0.033 * s + Y * 1.629, -f * 0.362 * s, Y * 0.66);
            b.drift(q + Y * 0.347 + f * 0.816, f, 1.791, FERN, &mut foliage);
        }
        let win = front + x * span * 0.459 * s;
        let style = if form == 1 && tier == 0 { 2 } else { (form + tier * 2 + 1) % 2 };
        // Frame each window in a different combination of shutter, shade
        // and planter. A narrower opening upstairs leaves room for ribs.
        let centre = win + Y * 1.562;
        b.window_bay(centre, f, 1.155, 1.318, style, &mut foliage);
        if bay {
            let mut shade = win + Y * 0.717;
            for k in [-1., 1.] {
                let a = shade + x * k * 0.96;
                b.beam(a + Y * 0.013, a + Y * (h - 1.136), 0.149, wood);
                b.crystal(a + Y * 1.622, 0.071, 0.137, TRIM);
            }
            shade += f * 0.188;
            b.box_axes(shade, x * 0.998, Y * 0.082, f * 0.238, wood);
            for j in -4..=4 {
                let a = shade + x * 0.201 * j as f32 + f * 0.183 + Y * 0.048;
                b.baluster(a, 0.675);
            }
            b.beam(shade + f * 0.181 + Y * 0.716 - x, shade + f * 0.181 + Y * 0.716 + x, 0.08, TRIM);
        }
        if !bay && form == 5 && tier == 1 {
            b.sill(centre - Y * 0.914 + f * 0.357, f, 1.421, &mut foliage);
            b.drift(win + Y * 0.693 + f * 0.331, f, 1.186, FERN, &mut foliage);
        }
        // A shallow hood over the sea-facing arches casts a shadow and
        // makes the two storeys read separately from the ship.
        let a = lintel + x * span * s;
        b.beam(a - Y * 0.98, a - x * s * 0.718, 0.149, wood);
        b.beam(a + f * 0.11 - Y * 0.696, a + f * rib, 0.129, wood);
        b.pendant(a + f * (rib - 0.096) - x * 0.287 * s, 0.17, 0.591, LIGHT);
        if tier == 0 && s == 1. {
            b.drift(win + x * s * 1.021 + Y * 0.279, f, 1.916, FERN, &mut foliage);
        }
    }
    b.box_axes(
        lintel + Y * 0.063 + f * (rib * 0.5),
        x * (span + 0.19),
        Y * 0.058 + f * 0.026,
        f * (rib * 0.59) - Y * 0.174,
        apron,
    );
    b.panel(
        lintel + f * (1.09 * rib + 0.052) - Y * 0.117,
        x * (span + 0.195),
        Y * 0.088,
        brick,
        (span * 3.782).round(),
        1.,
    );
    b.beam(front + Y * 0.273, front + Y * (h - 0.413), 0.151, wood);
    let q = front + f * 0.101 + Y * 1.768;
    b.panel(q, x * 0.311, Y * 0.311, if tier == 0 { MARQUETRY } else { ROSACE }, 1., 1.);
}
