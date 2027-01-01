//! Shared directional visibility atlases for the coast, archive and optional
//! standing stones. BA hold the original 2048x2048 projections. The lower
//! part of RG held repeated copies of one 512x512 pigment swatch. Keep
//! that swatch, and use the space to register three extra views without
//! creating another texture or additional binding on the regular client.
use crate::dat::zone::Mmb;
use glam::{Vec2, Vec3, vec2};
pub const RES: usize = 2048;
pub const SPAN: f32 = 130.;
#[derive(Clone, Copy, PartialEq)]
enum Sector {
    Coast,
    Stones,
    Hall,
}
struct Projection {
    sector: Sector,
    origin_z: f32,
    angle: Vec2,
    span: f32,
    side: usize,
    height: f32,
    offset: (usize, usize),
    channel: usize,
}
impl Projection {
    fn include(&self, point: Vec3, code: u32, staged: bool) -> bool {
        let hall = point.z < -300.;
        if (self.sector == Sector::Hall) != hall || (self.sector == Sector::Stones) != staged {
            return false;
        }
        if code >= 28 && !(staged && code == 243)
            || matches!(code, 5 | 6 | 9 | 10 | 11 | 16 | 17 | 18 | 21 | 22 | 23 | 25 | 27)
        {
            return false;
        }
        if hall {
            return (point.z + 630.).abs() < 43. && point.x.abs() < 36. && -point.y < 26.;
        }
        point.x.abs() < 58. && point.z.abs() < 63.
    }
    fn bake(&self, meshes: &[Mmb], data: &mut [u8]) {
        let s = self.side;
        let scale = s as f32 / self.span;
        let project =
            |v: Vec3| (vec2(v.x, v.z - self.origin_z) + self.angle * v.y) * scale + Vec2::splat(s as f32 * 0.5);
        let mut elevations = vec![-1f32; s * s];
        for model in meshes.iter().flat_map(|m| &m.models) {
            for tri in model.indices.chunks_exact(3) {
                let v = &model.vertices[tri[0] as usize];
                let a = Vec3::from(v.pos);
                if (v.uv[0] + 177.).abs() < 0.092 || !self.include(a, v.color >> 24, v.uv[1] > 240.) {
                    continue;
                }
                let b = Vec3::from(model.vertices[tri[1] as usize].pos);
                let c = Vec3::from(model.vertices[tri[2] as usize].pos);
                if a.y.min(b.y).min(c.y) > 0.1 {
                    continue;
                }
                let (p, q, r) = (project(a), project(b), project(c));
                let lo = p.min(q).min(r).max(Vec2::ZERO).floor().as_uvec2();
                let hi = p.max(q).max(r).min(Vec2::splat(s as f32)).ceil().as_uvec2();
                if lo.x >= hi.x || lo.y >= hi.y {
                    continue;
                }
                let (e, f) = (q - p, r - p);
                let det = e.perp_dot(f);
                if det.abs() < 1e-6 {
                    continue;
                }
                let (u, v) = (-f.perp() / det, e.perp() / det);
                for y in lo.y..hi.y {
                    for x in lo.x..hi.x {
                        let pixel = vec2(x as f32 + 0.5, y as f32 + 0.5) - p;
                        let (k, j) = (pixel.dot(u), pixel.dot(v));
                        if k >= 0. && j >= 0. && k + j <= 1. {
                            let h = -a.y + (a.y - b.y) * k + (a.y - c.y) * j;
                            let at = y as usize * s + x as usize;
                            elevations[at] = elevations[at].max(h);
                        }
                    }
                }
            }
        }
        for (i, h) in elevations.into_iter().enumerate() {
            let lum = ((h + 1.) / self.height).clamp(0., 1.);
            let level = if self.channel == 3 {
                lum
            } else if lum < 0.0031308 {
                lum * 12.92
            } else {
                1.055 * lum.powf(1. / 2.4) - 0.055
            };
            let at = (self.offset.1 + i / s) * RES + self.offset.0 + i % s;
            data[at * 4 + self.channel] = (level * 255. + 0.5) as u8;
        }
    }
}
pub fn atlas(meshes: &[Mmb], pigment: &[u8]) -> Vec<u8> {
    let mut data = vec![0; RES * RES * 4];
    for (n, p) in data.chunks_exact_mut(4).enumerate() {
        let i = (((n / RES) % 512) * 512 + n % 512) * 4;
        p[..2].copy_from_slice(&pigment[i..i + 2]);
    }
    for (channel, angle) in [(0, vec2(0.57, 0.35) / 0.78), (1, vec2(0.5, 0.83) / 0.25)] {
        Projection {
            sector: Sector::Coast,
            origin_z: 0.,
            angle,
            span: SPAN,
            side: RES,
            height: 52.,
            offset: (0, 0),
            channel: channel + 2,
        }
        .bake(meshes, &mut data);
        Projection {
            sector: Sector::Stones,
            origin_z: 0.,
            angle,
            span: 52.,
            side: 1024,
            height: 13.,
            offset: (0, 768),
            channel,
        }
        .bake(meshes, &mut data);
    }
    Projection {
        sector: Sector::Hall,
        origin_z: -630.,
        angle: vec2(-0.616, 0.33) / 0.724,
        span: 86.,
        side: 1024,
        height: 24.,
        offset: (1024, 768),
        channel: 0,
    }
    .bake(meshes, &mut data);
    data
}
