//! The Timeless hourglass, in the website's design coordinates. One unit
//! below is one SVG unit before conversion to yalms. All 13 vessels share
//! the profile, tiers and the installed Telepoint's animated star.
use super::{atelier::*, islands::OBS, mesh::*};
use crate::dat::{
    DatIndex,
    generator::{D3m, kind},
    npc,
};
use anyhow::{Context, Result};
use glam::{Vec3, vec3};
use std::f32::consts::PI;
pub const CENTRE: Vec3 = vec3(0., 4.87, -630.);
pub const UNIT: f32 = 0.044;
pub const SMALL: f32 = 0.00845;
const SILVER: u32 = 0xf3cfddec;
const BED: u32 = 0xf56096c8;
const Y: Vec3 = Vec3::Y;
pub fn vessel(i: usize) -> (Vec3, f32) {
    if i == 0 {
        return (CENTRE, UNIT);
    }
    let a = circle(i - 1, 12) + PI / 12.;
    (OBS + rad(a) * 11.6 + Y * 1.792, SMALL)
}
pub fn profile(t: f32) -> (f32, f32) {
    let a = 1. - t;
    let r = 40. * a * a * a + 3. * 40. * a * a * t + 3. * 6. * a * t * t + 3. * t * t * t;
    let y = 78. * a * a * a + 3. * 30. * a * a * t + 3. * 14. * a * t * t;
    (r, y)
}
pub struct Star {
    pub(super) points: Vec<Vec3>,
    core: f32,
}
// Ordinary Telepoint look ID in the zone records for La Theine Plateau,
// Konschtat, Tahrongi, Xarcabard, Yhoator and Eastern Altepa. The hard
// surface in the zone is the plinth. The star is in the actor's D3M.
const TELEPOINT: u16 = 55;
fn source(index: &DatIndex, actor: u16) -> Result<Vec<Vec3>> {
    let data = index.read(npc::model_file(actor))?;
    let chunks = crate::dat::chunks(&data)?;
    let gate = chunks
        .iter()
        .find(|c| c.kind == kind::D3M && c.name().trim() == "gate")
        .with_context(|| format!("missing Telepoint crystal for actor {actor}"))?;
    let model = D3m::parse(gate.data)?;
    anyhow::ensure!(model.vertices.len() == 240, "unexpected gate crystal geometry");
    Ok(model.vertices.iter().map(|v| Vec3::from(v.pos)).collect())
}
// QA only. Compare the unmodified triangle positions to the blue
// Shattered Telepoint used for the first visual study. Do not export data.
#[cfg(test)]
pub fn check_source(index: &DatIndex) -> Result<()> {
    let ordinary = source(index, TELEPOINT)?;
    let blue = source(index, 57)?;
    let matching = ordinary.iter().zip(&blue).filter(|(a, b)| a == b).count();
    let delta = ordinary.iter().zip(&blue).map(|(a, b)| a.distance(*b)).fold(0f32, f32::max);
    println!(
        "Raw Telepoint positions compared with Shattered Telepoint: {matching}/{} identical in triangle order, max displacement {delta:.9}",
        ordinary.len()
    );
    anyhow::ensure!(ordinary.iter().all(|v| v.is_finite()), "invalid Telepoint source");
    let star = Star::load(index)?;
    let tip = star.points.iter().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
    println!("Long point offset from sand axis {:.6} design units at height {:.3}", flat(*tip).length(), 35. + tip.y);
    for (rows, sides, unit) in [(36, 96, UNIT), (16, 24, SMALL)] {
        // Each band in veil.wgsl is a polygonal frustum. Its inscribed
        // radius is linear in height and safe at *every* angle around Y.
        // Subtract radial distance, a convex norm. On each clipped
        // triangle this clearance attains its minimum at a corner.
        let mut gap = f32::INFINITY;
        for j in 0..rows {
            let (r1, y1) = profile(j as f32 / rows as f32);
            let (r0, y0) = profile((j + 1) as f32 / rows as f32);
            for tri in star.points.chunks_exact(3) {
                for k in 0..3 {
                    let a = tri[k] + Y * 35.;
                    let b = tri[(k + 1) % 3] + Y * 35.;
                    anyhow::ensure!((0.0..=78.0).contains(&a.y), "Telepoint outside upper bowl");
                    let mut test = |v: Vec3| {
                        let r = r0 + (r1 - r0) * (v.y - y0) / (y1 - y0);
                        gap = gap.min(r * (PI / sides as f32).cos() - flat(v).length());
                    };
                    if (y0..=y1).contains(&a.y) {
                        test(a);
                    }
                    if b.y != a.y {
                        for y in [y0, y1] {
                            let t = (y - a.y) / (b.y - a.y);
                            if (0.0..=1.0).contains(&t) {
                                test(a.lerp(b, t));
                            }
                        }
                    }
                }
            }
        }
        anyhow::ensure!(gap.is_finite() && gap > 0., "Telepoint crosses glass");
        println!("{}-sided bowl, guaranteed radial clearance at all angles {:.5} yalms", sides, unit * gap);
    }
    Ok(())
}
impl Star {
    pub fn load(index: &DatIndex) -> Result<Self> {
        let file = npc::model_file(TELEPOINT);
        let mut points: Vec<Vec3> = source(index, TELEPOINT)?.into_iter().map(game).collect();
        let lo = points.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
        let hi = points.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
        let widest =
            points.iter().max_by(|a, b| flat(**a).length_squared().total_cmp(&flat(**b).length_squared())).unwrap().y;
        let centre = 0.5 * (lo + hi);
        let sign = if widest > centre { 1. } else { -1. };
        let scale = 46. / (hi - lo);
        for p in &mut points {
            *p = (*p - Y * centre) * vec3(1., sign, sign) * scale;
        }
        // The furthest extremity is one of the upper prongs. Illuminate
        // the body where all the prongs meet rather than that single tip.
        let mut levels = points.iter().map(|p| p.y).collect::<Vec<f32>>();
        levels.sort_by(f32::total_cmp);
        let core = 35. + levels[levels.len() / 2];
        println!(
            "Telepoint model {TELEPOINT}, gate file {file}, {} facets, height {:.3}, core {:.2} units, main scale {:.3}",
            points.len() / 3,
            hi - lo,
            core,
            scale * UNIT
        );
        Ok(Self { points, core })
    }
    fn draw(&self, b: &mut Builder, p: Vec3, s: f32) {
        for tri in self.points.chunks_exact(3) {
            let pts = [tri[0], tri[1], tri[2]].map(|pt| p + (pt + Y * 35.) * s);
            let norm = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or(Y);
            let avg = (pts[0] + pts[1] + pts[2]) / 3.;
            let front = norm.dot(avg - (p + Y * (self.core * s))) >= 0.;
            b.poly(&pts, if front { norm } else { -norm }, 0xf47cbef0);
        }
    }
}
pub fn place(b: &mut Builder, star: &Star, i: usize, rng: &mut Rng) {
    let (p, s) = vessel(i);
    let main = i == 0;
    b.walk.core = star.core;
    let n = if main { 112 } else { 28 };
    // Separate silver bars, each undercut to stay very fine in silhouette.
    for k in [-1., 1.] {
        for (y, r, w) in [(80., 54., 2.07), (84.5, 46., 1.33), (88.5, 32., 1.07)] {
            let q = p + Y * (s * y * k);
            let width = if y == 80. { 14. } else { 3.32 };
            b.ring(q, (r - width * 0.5) * s, s * width, w * s, n, SILVER);
            if main {
                // Seat the structural silver hoop behind the turned lapis
                // face. The old hoop at r+0.41 was flush with the enamel.
                // Its 112 facets cut back through the 144-sided inlay.
                // The inner edge still overlaps the broad seating ring.
                b.ring(q, (r - 0.22) * s, s * 0.64, s * (w + 0.31), n, 0xf3eff7ff);
                b.ring(q - Y * s * 0.21, r * s - s * 0.72, s * 1.37, s * (w + 0.19), n, 0xf38eaec6);
                b.border(q + Y * (w * 0.5 + 0.06) * s, (r - 3.26) * s, 2.17 * s, n, paint(40), 56.);
            }
        }
        b.ring(p + Y * 78. * s * k, 40.01 * s, 0.97 * s, 0.89 * s, n, SILVER);
        if main {
            let lift = Y * k;
            for j in 0..24 {
                let a = circle(j, 24);
                let d = rad(a);
                let outer = p + (lift * 80. + d * 50.) * s;
                let mid = p + (lift * 84.5 + d * 44.) * s;
                let inner = p + (lift * 88.5 + d * 31.) * s;
                b.beam(outer, mid, s * 0.96, 0xf3bcd5ec);
                b.beam(mid, inner, s * 0.8, 0xf37e99b1);
                if j % 2 == 0 {
                    let q = p + (lift * 85.11 + d * 38.19) * s;
                    b.crystal(q - Y * 1.97 * s, 1.18 * s, 4.17 * s, 0xf3d8eeff);
                }
            }
            // A pierced silver ribbon of sigmoids under both lids. Set
            // into the recess between the broad lip and the first step.
            let edge = p + lift * 79.97 * s;
            let guide = |a: f32, r: f32, y: f32| edge + (rad(a) * r + lift * y) * s;
            let d = PI / 24.;
            for j in 0..48 {
                let az = circle(j, 48);
                let at = |t: f32, sign: f32| {
                    guide(az + t * d, 49.13 + sign * 1.69 * (PI * t).sin(), -1.24 + sign * 0.11 * (t * PI * 2.).cos())
                };
                for k in [-1., 1.] {
                    for m in 0..7 {
                        let t = m as f32 / 7.;
                        b.beam(at(t, k), at(t + 1. / 7., k), s * 0.375, if k > 0. { 0xf3f1fbff } else { 0xf3678fc3 });
                    }
                }
                let pin = guide(az + d * 0.5, 49.17, -1.73);
                b.crystal(pin - Y * s * 0.66, s * 0.76, s * 1.32, if j % 4 == 0 { 0x15fff1c2 } else { 0xf3cedff7 });
                let cut = guide(az, 54.32, 0.);
                let face = rad(az);
                b.box_axes(cut, Y.cross(face) * s * 0.48, Y * s * 1.27, face * s * 0.19, 0xf37ba6d8);
                if j % 4 == 0 {
                    let stone = cut + face * s * 0.245;
                    b.box_axes(
                        stone,
                        (Y.cross(face) + Y) * s * 0.824,
                        (Y.cross(face) - Y) * s * 0.824,
                        face * s * 0.348,
                        0xf3e2efff,
                    );
                    b.box_axes(
                        stone + face * s * 0.43,
                        (Y.cross(face) + Y) * s * 0.534,
                        (Y.cross(face) - Y) * s * 0.534,
                        face * s * 0.14,
                        0x15aee7fc,
                    );
                }
            }
            let cap = p + lift * 80.03 * s;
            b.ring(cap, 41.76 * s, 2.1 * s, 2.73 * s, n, 0xf3698198);
            b.ring(cap, 46.7 * s, 0.97 * s, 2.86 * s, n, 0xf393c6ea);
        } else {
            // The tiny lids also have three distinct tiers when seen low.
            for j in 0..12 {
                let d = rad(circle(j, 12));
                let at = |r: f32, h: f32| p + (Y * k * h + d * r) * s;
                b.beam(at(51., 80.), at(44., 84.5), 0.011, SILVER);
                b.beam(at(44., 84.5), at(31., 88.5), 0.009, SILVER);
            }
            b.ring(p + Y * 80. * s * k, 53.9 * s, 1.03 * s, 3.23 * s, 36, 0xf39bcdf4);
            b.ring(p + Y * 80. * s * k, 40.9 * s, 1.37 * s, 3.96 * s, 36, 0xf37e91ae);
        }
    }
    star.draw(b, p, s);
    let pool = p - Y * 78.42 * s;
    // A soft mound of blue-white star sand, flattened near its rim.
    for j in 0..12 {
        let a = j as f32 / 12.;
        let c = (j + 1) as f32 / 12.;
        let r = |q: f32| 34.2 * s * (1. - q.powf(0.73));
        b.cone(pool + Y * a * 17.41 * s, r(a), r(c), 17.41 * s / 12., n, tint(BED, 0.82 + 0.53 * a));
    }
    b.drum(pool - Y * s * 0.4, s * 38.1, 0.77 * s, n, 0xf589bbd4);
    for j in 0..if main { 230 } else { 18 } {
        let d = rad(rng.angle());
        let u = rng.range(0., 1.);
        let y = 17.41 * (1. - u).powf(1. / 0.73);
        let q = pool + (d * (u * 34.) + Y * y) * s;
        let color = if j % 14 == 0 { 0x15ffdfae } else { 0x15ddf8ff };
        b.crystal(q, s * rng.range(0.11, 0.32), s * rng.range(0.32, 0.91), color);
    }
    // Each falling grain has a separate trajectory. Thin beam visible through
    // the throat, scattered wisps and reflection are in the optical pass.
    for j in 0..if main { 31 } else { 18 } {
        // A regular thread falls from the tip, accompanied by a few
        // wandering grains in the upper bowl. Avoid gaps as time advances.
        let count = if main { 17 } else { 12 };
        let phase = if j < count { (j as f32 + 0.31) / count as f32 } else { 1. + j as f32 * 0.618034 };
        let w = s * rng.range(0.093, if j < count { 0.212 } else { 0.163 });
        let color = match j % 9 {
            0 => 0xf6ffe1a0,
            1 | 2 | 3 => 0xf6b4dfff,
            _ => 0xf6fcfcff,
        };
        for k in 0..4 {
            let a = rad(circle(k, 4)) * w;
            let d = rad(circle(k + 1, 4)) * w;
            for sign in [-1., 1.] {
                let top = Y * w * 1.28 * sign;
                b.mapped(&[p + a, p + d, p + top], (a + d + top).normalize(), color, &[[phase, s]; 3]);
            }
        }
    }
    if main {
        // Phase 21..22 is reserved for the finer stream. Its own seed keeps
        // the rest of the islands deterministic from one capture to the next.
        let mut r = Rng(0xf33504);
        for j in 0..121 {
            let phase = 21. + (j as f32 + r.next()) / 121.;
            let w = s * r.range(0.062, 0.179);
            let color = match j % 13 {
                0 | 2 => 0xf6ffd89b,
                1 | 3 | 7 => 0xf69cdbff,
                _ => 0xf6e4f2ff,
            };
            for k in 0..4 {
                let a = rad(circle(k, 4)) * w;
                let d = rad(circle(k + 1, 4)) * w;
                for sign in [-1., 1.] {
                    let tip = Y * w * 1.85 * sign;
                    b.mapped(&[p + a, p + d, p + tip], (a + d + tip).normalize(), color, &[[phase, s]; 3]);
                }
            }
        }
        // Stray sand catches between glass and metal once each midnight.
        for j in 0..56 {
            let phase = 24. + j as f32 * 0.618034;
            let u = rad(circle(j, 56));
            let x = Y.cross(u);
            let top = Y * (if j % 3 == 0 { 0.017 } else { 0.012 });
            let w = x * 0.006;
            for side in [-1., 1.] {
                let edge = u * 0.0055 * side;
                for sign in [-1., 1.] {
                    for k in [-1., 1.] {
                        b.mapped(
                            &[p + edge, p + w * sign, p + top * k],
                            (u * side + x * sign + Y * k).normalize(),
                            if j % 5 == 0 { 0xf6ffcd8b } else { 0xf6ade6fc },
                            &[[phase, s]; 3],
                        );
                    }
                }
            }
        }
    }
    b.walk.lamps.push((p + Y * s * star.core, -s * 128.));
}
