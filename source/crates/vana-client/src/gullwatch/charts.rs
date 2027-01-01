//! Chart plates for the normal area map, minimap and waypoint system.
//! Draw in the same coordinates as the architecture, on the existing map
//! decoder thread. No dependency on a replacement map DAT or a key item.
use super::{
    islands,
    online::{CITY, HALL},
    scriptorium, town,
};
use glam::{Vec2, Vec3, vec2};

pub(crate) const LOCAL: u32 = 0x7f10_0000;
pub(crate) const PAGES: [(u16, i8, i16, i16); 2] = [(HALL, 45, -256, 5468), (CITY, 19, -256, -275)];
const EDGE: i32 = 512;
type Ink = [u8; 3];
const GILT: Ink = [211, 177, 112];
const COPPER: Ink = [153, 120, 75];
const WALL: Ink = [34, 44, 52];
const AQUA: Ink = [111, 188, 190];
const IVORY: Ink = [244, 222, 169];
const PAVING: Ink = [86, 101, 103];
const MOSS: Ink = [71, 106, 93];
const DEEP: Ink = [24, 56, 71];
const SEA: Ink = [39, 82, 97];

struct Plate {
    pixels: Vec<u8>,
    scale: f32,
    origin: Vec2,
}
impl Plate {
    fn project(&self, p: Vec3) -> Vec2 {
        vec2(p.x, -p.z) * self.scale - self.origin
    }

    // Edge signed distance gives the thin copper lines subpixel coverage.
    fn ink(&mut self, lo: Vec2, hi: Vec2, c: Ink, dist: impl Fn(Vec2) -> f32) {
        let lo = (lo - Vec2::ONE).floor().as_ivec2();
        let hi = (hi + Vec2::ONE).ceil().as_ivec2();
        for y in lo.y.max(0)..hi.y.min(EDGE) {
            for x in lo.x.max(0)..hi.x.min(EDGE) {
                let a = (0.5 - dist(vec2(x as f32 + 0.5, y as f32 + 0.5))).clamp(0., 1.);
                if a == 0. {
                    continue;
                }
                let i = ((y * EDGE + x) * 4) as usize;
                for (target, value) in self.pixels[i..i + 3].iter_mut().zip(c) {
                    *target = (*target as f32 + a * (value as f32 - *target as f32)).round() as u8;
                }
            }
        }
    }
    fn disc(&mut self, p: Vec2, radius: f32, c: Ink) {
        let r = Vec2::splat(radius);
        self.ink(p - r, p + r, c, |q| q.distance(p) - radius);
    }
    fn ring(&mut self, p: Vec2, radius: f32, width: f32, c: Ink) {
        let r = Vec2::splat(radius + width);
        self.ink(p - r, p + r, c, |q| (q.distance(p) - radius).abs() - width * 0.5);
    }
    fn stroke(&mut self, a: Vec2, b: Vec2, width: f32, c: Ink) {
        let d = b - a;
        let r = Vec2::splat(width * 0.5);
        let n = d / d.length_squared().max(0.0001);
        self.ink(a.min(b) - r, a.max(b) + r, c, |q| {
            let u = q - a;
            (u - d * n.dot(u).clamp(0., 1.)).length() - width * 0.5
        });
    }
    fn terrace(&mut self, p: Vec2, r: f32, base: Ink) {
        self.disc(p, r + 1.5, WALL);
        self.disc(p, r - 0.3, base);
        self.ring(p, r - 0.6, 1.35, GILT);
        self.ring(p, r - 3., 0.8, WALL);
        self.ring(p, r - 5., 0.6, COPPER);
    }
    fn bridge(&mut self, a: Vec2, b: Vec2, width: f32, steps: bool) {
        self.stroke(a, b, width + 2., WALL);
        self.stroke(a, b, width, GILT);
        self.stroke(a, b, width - 2.5, PAVING);
        if steps {
            let axis = (b - a).normalize_or_zero();
            let side = axis.perp() * (width * 0.43);
            let n = ((b - a).length() / 3.).floor() as usize;
            for i in 1..n {
                let p = a.lerp(b, i as f32 / n as f32);
                self.stroke(p - side, p + side, 0.8, WALL);
            }
        }
    }
    fn compass(&mut self, p: Vec2, r: f32) {
        self.disc(p, r, DEEP);
        self.ring(p, r, 1.3, GILT);
        for i in 0..16 {
            let d = Vec2::from_angle(std::f32::consts::TAU * i as f32 / 16.);
            let length = if i % 4 == 0 {
                0.96
            } else if i % 2 == 0 {
                0.70
            } else {
                0.53
            };
            let tip = p + d * r * length;
            self.stroke(p + d.perp() * r * 0.13, tip, 1.1, GILT);
            self.stroke(p - d.perp() * r * 0.13, tip, 1.0, AQUA);
        }
        self.disc(p, r * 0.21, DEEP);
        self.ring(p, r * 0.21, 1.2, IVORY);
    }
    fn city(&mut self) {
        for (i, &(_, p, r)) in town::DISTRICTS.iter().enumerate() {
            if i == 9 {
                continue;
            }
            let p = self.project(p);
            for k in 1..=3 {
                self.ring(p, r * self.scale + k as f32 * 3.5, 0.75, SEA);
            }
        }
        for (i, &(_, p, r)) in town::DISTRICTS.iter().enumerate() {
            if i == 9 {
                continue;
            }
            self.terrace(self.project(p), r * self.scale, if matches!(i, 4 | 7 | 8 | 11) { MOSS } else { PAVING });
        }
        for (i, j, w) in islands::BRIDGES {
            let idx = |n: usize| if n >= 9 { n + 1 } else { n };
            let (_, a, r) = town::DISTRICTS[idx(i)];
            let (_, b, t) = town::DISTRICTS[idx(j)];
            let dir = (b - a).with_y(0.).normalize();
            self.bridge(
                self.project(a + dir * (r - 1.65)),
                self.project(b - dir * (t - 1.65)),
                w * self.scale,
                (b.y - a.y).abs() > 1.5,
            );
        }
        let green = self.project(islands::GREEN);
        self.ring(green, 8.6 * self.scale, 1.2, COPPER);
        self.compass(green, 3.35 * self.scale);
        self.compass(self.project(islands::QUAY), 4.74 * self.scale);
        self.compass(self.project(islands::RISE + Vec3::Z * 3.), 15.);
        self.ring(self.project(islands::COURT), 20., 1.4, GILT);
        self.disc(self.project(islands::POND), 21., SEA);
        self.ring(self.project(islands::POND), 21., 1.2, AQUA);
    }
    fn hall(&mut self) {
        let o = self.project(islands::OBS);
        let s = self.scale;
        for n in [19., 20., 21.] {
            self.ring(o, n * s, 0.6, SEA);
        }
        self.terrace(o, 17.8 * s, [62, 77, 97]);
        for (r, c) in [(16.2, COPPER), (14., WALL), (13.7, GILT), (9.7, GILT), (9.4, WALL), (6.8, COPPER), (4.0, GILT)]
        {
            self.ring(o, r * s, 1., c);
        }
        for i in 0..96 {
            let d = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 96.);
            self.stroke(o + d * s * 8.9, o + d * s * (if i % 8 == 0 { 9.55 } else { 9.12 }), 1., GILT);
        }
        for i in 1..=12 {
            let p = self.project(super::everglass::vessel(i).0);
            self.disc(p, 8., WALL);
            self.ring(p, 8., 1., GILT);
            self.disc(p, 2., AQUA);
        }
        let d = super::mesh::rad(scriptorium::AT);
        let centre = self.project(scriptorium::landing() + d * 2.639);
        let along = vec2(d.x, -d.z);
        let side = along.perp();
        let slab = |p: Vec2| {
            let v = p - centre;
            (v.dot(along).abs() - 3.765 * s).max(v.dot(side).abs() - 7.412 * s)
        };
        let extent = Vec2::splat(8.5 * s);
        self.ink(centre - extent, centre + extent, GILT, slab);
        self.ink(centre - extent, centre + extent, PAVING, |p| slab(p) + 2.);
        self.bridge(self.project(scriptorium::stair_start()), self.project(scriptorium::stair_top()), 3.864 * s, true);
        self.compass(o, 3.23 * s);
        // The glass and its suspended star, engraved into the hub.
        self.disc(o, 16., DEEP);
        for sign in [-1., 1.] {
            let a = o + vec2(-8., sign * 11.);
            let b = o + vec2(8., sign * 11.);
            self.stroke(a, b, 2., IVORY);
            self.stroke(a, o, 1.2, GILT);
            self.stroke(b, o, 1.2, GILT);
            self.disc(o + vec2(0., sign * 7.), 1.5, AQUA);
        }
    }
}

pub(crate) fn decode(file: u32) -> Option<(String, u32, u32, Vec<u8>)> {
    let (zone, scale, x, y) = PAGES.into_iter().find(|&(zone, _, _, _)| LOCAL + zone as u32 == file)?;
    let mut plate = Plate {
        pixels: vec![255; (EDGE * EDGE * 4) as usize],
        origin: vec2(x as f32, y as f32),
        scale: scale as f32 / 5.,
    };
    for (n, px) in plate.pixels.chunks_exact_mut(4).enumerate() {
        let x = n as i32 % EDGE;
        let y = n as i32 / EDGE;
        let grid = if x % 32 == 16 || y % 32 == 16 { 5 } else { 0 };
        let wash = 9 - ((x - 256) * (x - 256) + (y - 256) * (y - 256)) / 14700;
        for (v, base) in px[..3].iter_mut().zip(DEEP) {
            *v = (base as i32 + grid + wash) as u8;
        }
    }
    if zone == HALL {
        plate.hall()
    } else {
        plate.city()
    }
    for (n, px) in plate.pixels.chunks_exact_mut(4).enumerate() {
        let noise = ((n as u32).wrapping_mul(2654435761) >> 29) as i16 - 3;
        for v in &mut px[..3] {
            *v = (*v as i16 + noise).clamp(0, 255) as u8;
        }
    }
    Some((format!("aevora-chart-{zone}"), EDGE as u32, EDGE as u32, plate.pixels))
}
