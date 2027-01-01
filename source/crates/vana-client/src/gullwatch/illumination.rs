//! Two inks on curved parchment. A 480 x 640 pair of leaves lives in the
//! quiet corner of the scenery sheet. The sun's depth in B and A remains
//! untouched. The diagrams are legible from the stool in the upper gallery.
use super::mesh::Rng;
use glam::{Vec2, vec2};
use std::f32::consts::TAU;
const INK: usize = 0;
const RUBRIC: usize = 1;
struct Press<'a> {
    sheet: &'a mut [u8],
    pitch: usize,
}
fn polar(th: f32) -> Vec2 {
    vec2(th.sin(), -th.cos())
}
impl Press<'_> {
    fn line(&mut self, a: Vec2, b: Vec2, r: f32, c: usize) {
        let l = (a.min(b) - r - 1.).floor().max(Vec2::ZERO).as_ivec2();
        let h = (a.max(b) + r + 1.).ceil().min(vec2(959., 639.)).as_ivec2();
        let v = b - a;
        let d = v.length_squared().max(0.0001);
        for y in l.y..=h.y {
            for x in l.x..=h.x {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5) - a;
                let t = (p.dot(v) / d).clamp(0., 1.);
                let a = (r + 0.54 - (p - t * v).length()).clamp(0., 1.);
                let index = ((y as usize + 48) * self.pitch + 1056 + x as usize) * 4 + c;
                self.sheet[index] = self.sheet[index].max((a * 255.) as u8);
            }
        }
    }
    fn poly(&mut self, points: &[Vec2], r: f32, c: usize) {
        for pair in points.windows(2) {
            self.line(pair[0], pair[1], r, c);
        }
    }
    fn ring(&mut self, at: Vec2, size: Vec2, weight: f32, c: usize) {
        for j in 0..72 {
            let f = |k| at + polar(TAU * k as f32 / 72.) * size;
            self.line(f(j), f(j + 1), weight, c);
        }
    }
    fn star(&mut self, p: Vec2, r: f32, c: usize) {
        for j in 0..8 {
            let v = polar(TAU * j as f32 / 8.);
            let span = if j % 2 == 0 { r } else { r * 0.647 };
            self.line(p, p + v * span, r * 0.089, c);
        }
        self.line(p, p, 0.288 * r, c)
    }
    fn frame(&mut self, x: f32) {
        let z = vec2(x, 0.);
        for (r, c, w) in [(25., INK, 1.9), (32., RUBRIC, 0.9), (43., INK, 0.7)] {
            let q = vec2(r, r);
            let v = vec2(480. - r, r);
            let rise = vec2(0., 640. - r * 2.);
            self.poly(&[z + q, z + v, z + v + rise, z + q + rise, z + q], w, c);
        }
        for side in [-1., 1.] {
            for k in 0..12 {
                let f = k as f32 * 41.6 + 91.;
                let q = vec2(x + 240. + side * 205., f);
                self.star(q, 6.59, if k % 3 == 0 { RUBRIC } else { INK });
            }
            for end in [-1., 1.] {
                let tip = vec2(x + 240. + side * 191., 320. + end * 271.);
                self.star(tip, 15.6, RUBRIC);
                self.ring(tip, Vec2::splat(11.4), 0.9, INK);
                self.ring(tip, Vec2::splat(16.4), 0.8, RUBRIC);
            }
        }
    }
    // Short hooked strokes in the two weights of a cut quill. The little
    // marks stand for the writer's observation notes, never player data.
    fn linework(&mut self, p: Vec2, size: f32, spacing: f32, count: usize, rng: &mut Rng) {
        for j in 0..count {
            let mut x = 0.;
            let y = p.y + j as f32 * spacing;
            let width = if j + 1 == count { size * 0.64 } else { size * rng.range(0.93, 1.) };
            let c = if j == 0 { RUBRIC } else { INK };
            while x < width - 12. {
                let at = vec2(p.x + x, y + rng.range(-1.1, 0.91));
                let w = rng.range(6.2, 10.3);
                let h = spacing * rng.range(0.292, 0.628);
                let q = at + vec2(2.4, -h);
                let tail = at + vec2(w * 0.67, rng.range(-1.6, 2.6));
                self.line(at, q, 1.49, c);
                match (rng.next() * 6.) as i32 {
                    0 | 2 => self.poly(&[q, q + vec2(w * 0.63, 2.11), tail, at], 0.94, c),
                    1 => self.line(at + vec2(-2.4, -h * 0.377), at + vec2(w, -h * 0.56), 1.23, c),
                    3 => self.poly(&[q, at, at + vec2(w * 0.461, -h * 0.39), tail], 0.829, c),
                    _ => self.poly(&[at, q + vec2(w * 0.46, -0.11), tail, tail + vec2(3., -2.)], 1.11, c),
                }
                if rng.next() > 0.89 {
                    self.line(q - vec2(-1., 4.), q - vec2(-3., 6.), 1.2, c);
                }
                x += w + if rng.next() < 0.185 { 8.94 } else { 0.643 };
            }
        }
    }
    fn hours(&mut self, p: Vec2) {
        self.ring(p, vec2(108., 108.), 1.224, INK);
        self.ring(p, vec2(104., 104.), 0.632, RUBRIC);
        for k in 0..72 {
            let n = polar(TAU * k as f32 / 72.);
            self.line(p + n * 109., p + n * if k % 6 == 0 { 119. } else { 112. }, 0.986, INK);
        }
        for s in [-1., 1.] {
            for (r, h) in [(54., 80.), (46., 84.5), (32., 88.5)] {
                self.line(p + vec2(-r, h * s), p + vec2(r, h * s), 1.351, RUBRIC);
            }
            for d in [-1., 1.] {
                let path = |j| {
                    let u = j as f32 / 31.;
                    let k = 1. - u;
                    p + vec2(
                        s * (40. * k * k * k + 120. * k * k * u + 18. * u * u * k + 3. * u * u * u),
                        d * (78. * k * k * k + 90. * k * k * u + 42. * u * u * k),
                    )
                };
                for i in 0..31 {
                    self.line(path(i), path(i + 1), 1.536, INK);
                }
            }
            self.poly(&[p + vec2(-31., 76.), p + vec2(0., 60.), p + vec2(31., 76.)], 1.097, INK);
            for k in 0..7 {
                let q = p + vec2(s * 0.4, k as f32 * 8.);
                self.line(q, q, 1.83, RUBRIC);
            }
        }
        let top = p - Vec2::Y * 46.;
        self.star(top, 19., RUBRIC);
        self.line(top, top + Vec2::Y * 31., 1.449, RUBRIC);
    }
    fn plate(&mut self, p: Vec2) {
        for (r, c) in [(33., RUBRIC), (96., INK), (119., RUBRIC), (142., INK), (146., INK)] {
            self.ring(p, Vec2::splat(r), 0.829, c);
        }
        self.ring(p, vec2(146., 51.), 0.747, RUBRIC);
        self.ring(p, vec2(51., 146.), 0.741, RUBRIC);
        for i in 0..12 {
            let a = TAU * i as f32 / 12.;
            let n = polar(a);
            self.line(p + n * 33., p + n * 141., 0.681, INK);
            let star = p + n * 109.;
            self.star(star, 10., if i % 3 == 0 { RUBRIC } else { INK });
            self.ring(star, Vec2::splat(12.4), 0.738, INK);
            for k in 0..9 {
                let v = polar(a + TAU * k as f32 / 108.);
                self.line(p + v * 141., p + v * if k == 0 { 131. } else { 137. }, 0.789, INK);
            }
        }
        self.star(p, 27.65, RUBRIC);
        for j in 0..3 {
            let n = polar(TAU * (j as f32 + 0.333) / 3.);
            self.line(p + n * 32., p + n * 143., 2.16, RUBRIC);
        }
    }
}
pub fn print(sheet: &mut [u8], pitch: usize) {
    for row in sheet.chunks_exact_mut(4 * pitch).take(739) {
        for px in row.chunks_exact_mut(4).skip(1036).take(1000) {
            px[0] = 0;
            px[1] = 0;
        }
    }
    let mut t = Press { sheet, pitch };
    let mut rng = Rng(83774);
    t.frame(0.);
    t.frame(480.);
    t.hours(vec2(240., 185.));
    t.linework(vec2(69., 346.), 343., 19.894, 8, &mut rng);
    t.linework(vec2(69., 522.), 343., 18., 4, &mut rng);
    t.plate(vec2(720., 261.));
    t.linework(vec2(563., 71.), 308., 19., 2, &mut rng);
    t.linework(vec2(545., 446.), 351., 18.83, 5, &mut rng);
    for j in 0..3 {
        let at = vec2(611. + j as f32 * 113., 559.);
        t.ring(at, Vec2::splat(20.), 1.563, INK);
        t.star(at, 12.613, RUBRIC);
    }
}
