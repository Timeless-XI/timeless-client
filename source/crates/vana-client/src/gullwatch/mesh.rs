//! Original zone primitives. Authored in yalms, +X east, +Z north, +Y up.
//! Invert Y only at the client boundary. No ROM data is generated or overwritten.
use crate::dat::zone::{Mmb, Model, Placement, Texture, Vertex, ZoneScene, sway_curves};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

// The retained timbers and carved facings are coloured through the client's
// own sheet. This range does not move with the courier.
pub const fn relief(i: u32) -> u32 {
    ((64 + i) << 24) | 0xffffff
}
pub const STONE: u32 = 0x01d4cbb1;
pub const PALE: u32 = 0x02fff5d9;
pub const TRIM: u32 = 0x03b18c5a;
pub const SLATE: u32 = 0x043e5666;
pub const GLOW: u32 = 0x05a0faff;
pub const FLAME: u32 = 0x06ffd88a;
pub const GRASS: u32 = 0x07687846;
pub const LEAF: u32 = 0x08458052;
pub const WATER: u32 = 0x0946c9d9;
pub const FALL: u32 = 0x0a8be3fd;
pub const GLASS: u32 = 0x0b30bde8;
pub const ROCK: u32 = 0x0c756c61;
pub const ROAD: u32 = 0x0dada38c;
pub const WOOD: u32 = 0x0e88543a;
pub const TILE: u32 = 0x0f2a757d;
pub const SAND: u32 = 0x10fff4b7;
pub const LIGHT: u32 = 0x11ffd582;
pub const COLD: u32 = 0x127ae6ff;
pub const BANNER: u32 = 0x14a24736;

pub fn tint(c: u32, k: f32) -> u32 {
    let [a, r, g, b] = c.to_be_bytes();
    u32::from_be_bytes([a, (r as f32 * k) as u8, (g as f32 * k) as u8, (b as f32 * k) as u8])
}
pub fn rad(a: f32) -> Vec3 {
    vec3(a.sin(), 0., a.cos())
}
pub fn game(p: Vec3) -> Vec3 {
    p * vec3(1., -1., 1.)
}
pub fn flat(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}
pub fn circle(i: usize, n: usize) -> f32 {
    TAU * (i as f32) / (n as f32)
}

pub struct Rng(pub u32);
impl Rng {
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    pub fn range(&mut self, l: f32, h: f32) -> f32 {
        l + (h - l) * self.next()
    }
    pub fn angle(&mut self) -> f32 {
        self.next() * TAU
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Deck {
    pub a: Vec3,
    pub b: Vec3,
    pub width: f32,
    pub round: bool,
}
impl Deck {
    pub fn floor(&self, p: Vec2, margin: f32) -> Option<f32> {
        let d = flat(self.b - self.a);
        let v = p - flat(self.a);
        let t = v.dot(d) / d.length_squared().max(0.0001);
        if !self.round && !(0. ..=1.).contains(&t) {
            return None;
        }
        let t = t.clamp(0., 1.);
        ((v - d * t).length() <= self.width - margin).then_some(self.a.y + (self.b.y - self.a.y) * t)
    }
}
#[derive(Clone, Copy)]
pub struct Block {
    pub p: Vec3,
    pub w: Vec2,
    pub right: Vec2,
    pub h: f32,
    pub round: bool,
}
#[cfg(test)]
impl Block {
    pub fn hit(&self, p: Vec3, margin: f32) -> bool {
        if p.y > self.p.y + self.h || p.y < self.p.y - 1.55 {
            return false;
        }
        let v = flat(p - self.p);
        if self.round {
            v.length() < self.w.x + margin
        } else {
            let d = vec2(v.dot(self.right), v.dot(self.right.perp())).abs() - self.w;
            d.max(Vec2::ZERO).length() < margin
        }
    }
}
#[derive(Clone, Default)]
pub struct Walk {
    pub stones: std::ops::Range<usize>,
    pub decks: Vec<Deck>,
    pub rail_faces: Vec<(Vec3, Vec3)>,
    pub blocks: Vec<Block>,
    pub lamps: Vec<(Vec3, f32)>,
    pub chimneys: Vec<(Vec3, f32)>,
    pub core: f32,
    pub wheels: Vec<(Vec3, Vec3, f32)>,
}
#[cfg(test)]
impl Walk {
    pub fn floor(&self, p: Vec3) -> Option<Vec3> {
        let h = self
            .decks
            .iter()
            .filter_map(|d| d.floor(flat(p), 0.48))
            .filter(|y| (y - p.y).abs() < 0.36)
            .max_by(f32::total_cmp)?;
        let v = p.with_y(h);
        (!self.blocks.iter().any(|b| b.hit(v, 0.33))).then_some(v)
    }
    pub fn step(&self, p: Vec3, d: Vec3) -> Vec3 {
        self.floor(p + d)
            .or_else(|| self.floor(p + d.with_z(0.)))
            .filter(|q| *q != p)
            .or_else(|| self.floor(p + d.with_x(0.)))
            .unwrap_or(p)
    }
    pub fn camera(&self, target: Vec3, eye: Vec3, sanctuary: bool) -> Vec3 {
        let dir = (eye - target).normalize_or_zero();
        let mut at = 0.55;
        while at < eye.distance(target) {
            let q = target + dir * at;
            if self
                .blocks
                .iter()
                .enumerate()
                .any(|(j, b)| (sanctuary || q.y < b.p.y + 0.834 || !self.stones.contains(&j)) && b.hit(q, 0.13))
                || self.decks.iter().any(|d| d.floor(flat(q), 0.).is_some_and(|h| q.y < h + 0.26 && q.y > h - 6.))
            {
                return target + dir * (at - 0.2).max(0.5);
            }
            at += 0.14;
        }
        eye
    }
}
#[derive(Default)]
pub struct Builder {
    pub sanctuary: bool,
    mechanism: u8,
    pub walk: Walk,
    pub models: Vec<Model>,
    verts: Vec<Vertex>,
    inds: Vec<u16>,
}
impl Builder {
    pub fn mechanism(&mut self, code: u8, create: impl FnOnce(&mut Self)) {
        self.mechanism = code;
        create(self);
        self.mechanism = 0;
    }
    pub(super) fn after_supper(&mut self, draw: impl FnOnce(&mut Self)) {
        self.conditional(512., draw)
    }
    /// Use distinct UV bands for keepsakes, matching the depth and colour
    /// passes in sky.wgsl. These objects never enter shared collision.
    pub(super) fn conditional(&mut self, band: f32, draw: impl FnOnce(&mut Self)) {
        // Isolate the optional pieces from the table, including if one
        // emission crosses the u16 mesh limit. Mark them for the lighting,
        // depth and colour passes together.
        self.flush();
        let start = self.models.len();
        draw(self);
        self.flush();
        for model in &mut self.models[start..] {
            for v in &mut model.vertices {
                v.uv[1] += band;
            }
        }
    }
    pub fn block(&mut self, p: Vec3, r: f32, h: f32) {
        self.walk.blocks.push(Block { p, w: Vec2::splat(r), right: Vec2::X, h, round: true })
    }
    pub fn wall(&mut self, p: Vec3, width: f32, depth: f32, h: f32, angle: f32) {
        self.walk.blocks.push(Block {
            p,
            w: vec2(width, depth) * 0.5,
            right: flat(rad(angle)).perp() * -1.,
            h,
            round: false,
        })
    }
    fn flush(&mut self) {
        if self.inds.is_empty() {
            return;
        }
        self.models.push(Model {
            texture: "gullwatch".into(),
            blending: 0x2000,
            vertices: std::mem::take(&mut self.verts),
            indices: std::mem::take(&mut self.inds),
            strip: false,
        });
    }
    pub fn poly(&mut self, p: &[Vec3], n: Vec3, c: u32) {
        if self.verts.len() + p.len() > 64000 {
            self.flush()
        }
        let i = self.verts.len() as u16;
        let ax = n.abs();
        for (j, &q) in p.iter().enumerate() {
            let uv = if matches!(c >> 24, 16 | 21) {
                flat(q)
            } else if ax.y >= ax.x.max(ax.z) {
                flat(q)
            } else if ax.x > ax.z {
                vec2(q.z, q.y)
            } else {
                vec2(q.x, q.y)
            };
            self.verts.push(Vertex {
                pos: game(q).to_array(),
                normal: game(n).to_array(),
                color: c,
                uv: if self.mechanism > 0 {
                    [-166., self.mechanism as f32]
                } else {
                    (uv * 0.125 + if self.sanctuary { vec2(0., 256.) } else { Vec2::ZERO }).to_array()
                },
                delta: [0.; 3],
            });
            if j > 1 {
                self.inds.extend_from_slice(&[i, i + j as u16 - 1, i + j as u16]);
            }
        }
    }
    pub fn mapped(&mut self, p: &[Vec3], n: Vec3, c: u32, coords: &[[f32; 2]]) {
        assert_eq!(p.len(), coords.len());
        self.poly(p, n, c);
        let base = self.verts.len() - p.len();
        for (v, &st) in self.verts[base..].iter_mut().zip(coords) {
            v.uv = [st[0], st[1] + if self.sanctuary { 256. } else { 0. }];
        }
    }
    // Smooth adjacent strips without sharing an edge across different
    // materials. Handle the handedness change in the same place as poly().
    pub fn smooth(&mut self, p: &[Vec3], n: &[Vec3], c: u32, coords: &[[f32; 2]]) {
        assert_eq!(p.len(), n.len());
        self.mapped(p, n[0], c, coords);
        let first = self.verts.len() - n.len();
        for (v, &norm) in self.verts[first..].iter_mut().zip(n) {
            v.normal = game(norm.normalize_or(Vec3::Y)).to_array();
        }
    }
    // x and y are the half spans of the textile. The origin is its centre.
    pub fn panel(&mut self, p: Vec3, x: Vec3, y: Vec3, c: u32, across: f32, down: f32) {
        self.mapped(
            &[p - x - y, p + x - y, p + x + y, p - x + y],
            x.cross(y).normalize_or(Vec3::Y),
            c,
            &[[0., down], [across, down], [across, 0.], [0., 0.]],
        )
    }
    pub fn border(&mut self, p: Vec3, r: f32, w: f32, n: usize, c: u32, repeat: f32) {
        for j in 0..n {
            let d = rad(circle(j, n));
            let e = rad(circle(j + 1, n));
            let a = j as f32 * repeat / n as f32;
            let b = (j + 1) as f32 * repeat / n as f32;
            self.mapped(
                &[p + d * r, p + e * r, p + e * (r + w), p + d * (r + w)],
                Vec3::Y,
                c,
                &[[a, 1.], [b, 1.], [b, 0.], [a, 0.]],
            );
        }
    }
    pub fn frieze(&mut self, p: Vec3, r: f32, h: f32, n: usize, c: u32, repeat: f32) {
        for j in 0..n {
            let d = rad(circle(j, n));
            let e = rad(circle(j + 1, n));
            let a = j as f32 * repeat / n as f32;
            let b = (j + 1) as f32 * repeat / n as f32;
            self.mapped(
                &[p + d * r, p + e * r, p + e * r + Vec3::Y * h, p + d * r + Vec3::Y * h],
                (d + e).normalize(),
                c,
                &[[a, 1.], [b, 1.], [b, 0.], [a, 0.]],
            );
        }
    }
    pub fn face(&mut self, p: &[Vec3], c: u32) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        self.poly(p, n, c)
    }
    // Smooth rings on living branches. A bias towards the face normal
    // still picks out the old fluted roots and the ridges in the bark.
    pub(super) fn stave(&mut self, p: [Vec3; 4], normals: [Vec3; 4], c: u32, coords: [[f32; 2]; 4]) {
        let n = normals.iter().copied().sum::<Vec3>().normalize_or(Vec3::Y);
        self.mapped(&p, n, c, &coords);
        let start = self.verts.len() - 4;
        for (vert, dir) in self.verts[start..].iter_mut().zip(normals) {
            vert.normal = game(dir.lerp(n, 0.166).normalize_or(n)).to_array();
        }
    }
    pub fn spray(&mut self, p: Vec3, x: Vec3, y: Vec3, n: Vec3, c: u32) {
        self.poly(&[p - x, p + x, p + x + y, p - x + y], n, (c & 0x00ffffff) | (27 << 24));
        let count = self.verts.len();
        for (v, uv) in self.verts[count - 4..].iter_mut().zip([[-1., 0.], [1., 0.], [1., 1.], [-1., 1.]]) {
            let variant = (p.x * 167.451 + p.y * 723.17 + p.z * 941.729).abs().fract();
            v.uv = [uv[0], uv[1] + 2. * (variant * 79.).floor()];
        }
    }
    pub fn bx(&mut self, p: Vec3, s: Vec3, a: f32, c: u32) {
        self.box_axes(p, rad(a + TAU * 0.25) * s.x * 0.5, Vec3::Y * s.y * 0.5, rad(a) * s.z * 0.5, c)
    }
    pub fn box_axes(&mut self, p: Vec3, x: Vec3, y: Vec3, z: Vec3, c: u32) {
        for (l, u, v) in [(x, y, z), (y, z, x), (z, x, y)] {
            for s in [-1., 1.] {
                let k = p + l * s;
                self.poly(&[k - u - v, k + u - v, k + u + v, k - u + v], l.normalize_or_zero() * s, c);
            }
        }
    }
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, c: u32) {
        let d = (b - a) * 0.5;
        let x = d.normalize_or_zero().any_orthonormal_vector() * (w * 0.5);
        let z = x.cross(d.normalize_or_zero());
        self.box_axes((a + b) * 0.5, x, d, z, c);
    }
    pub fn cone(&mut self, p: Vec3, r: f32, t: f32, h: f32, n: usize, c: u32) {
        let top = p + Vec3::Y * h;
        for i in 0..n {
            let a = rad(circle(i, n));
            let b = rad(circle(i + 1, n));
            let nm = ((a + b).normalize() * h.abs() + Vec3::Y * (r - t) * h.signum()).normalize_or(Vec3::Y);
            self.poly(&[p + a * r, p + b * r, top + b * t, top + a * t], nm, c);
        }
        if t > 0.001 {
            self.poly(&(0..n).map(|i| top + rad(circle(i, n)) * t).collect::<Vec<_>>(), Vec3::Y * h.signum(), c);
        }
    }
    pub fn drum(&mut self, p: Vec3, r: f32, h: f32, n: usize, c: u32) {
        self.cone(p, r, r, h, n, c)
    }
    pub fn arc(&mut self, p: Vec3, x: Vec3, z: Vec3, r: f32, t: f32, h: f32, start: f32, span: f32, n: usize, c: u32) {
        let normal = z.cross(x).normalize();
        let half = normal * (0.5 * h);
        let d = |i| {
            let a = start + span * circle(i, n) / TAU;
            x * a.sin() + z * a.cos()
        };
        for i in 0..n {
            let a = d(i);
            let b = d(i + 1);
            let (a0, a1, b0, b1) = (p + a * r, p + a * t, p + b * r, p + b * t);
            for k in [-1., 1.] {
                let f = half * k;
                self.poly(&[a0 + f, b0 + f, b1 + f, a1 + f], normal * k, c);
            }
            for (u, v, s) in [(a0, b0, -1.), (a1, b1, 1.)] {
                self.poly(&[u - half, v - half, v + half, u + half], (a + b).normalize() * s, c)
            }
            if i == 0 && span < TAU {
                self.face(&[a0 - half, a0 + half, a1 + half, a1 - half], c)
            }
            if i == n - 1 && span < TAU {
                self.face(&[b1 - half, b1 + half, b0 + half, b0 - half], c)
            }
        }
    }
    pub fn ring(&mut self, p: Vec3, r: f32, w: f32, h: f32, n: usize, c: u32) {
        self.arc(p, Vec3::X, Vec3::Z, r - w * 0.5, r + w * 0.5, h, 0., TAU, n, c)
    }
    pub fn band(&mut self, p: Vec3, r: f32, w: f32, n: usize, c: u32) {
        for i in 0..n {
            let a = rad(circle(i, n));
            let b = rad(circle(i + 1, n));
            self.poly(&[p + a * r, p + b * r, p + b * (r + w), p + a * (r + w)], Vec3::Y, c)
        }
    }
    // Weld exact copies *after* spatial partitioning. A hard edge or a
    // fold in the material map must keep its own vertex even if the points
    // coincide. All attributes are compared, the table only locates candidates.
    fn indexed(groups: &mut [(bool, Model)]) {
        let mut total = 0usize;
        let mut saved = 0usize;
        let mut remap = Vec::with_capacity(65536);
        let mut table = Vec::with_capacity(131072);
        let key = |v: &Vertex| {
            let [a, b, c] = v.pos.map(f32::to_bits);
            let mix = a.wrapping_mul(0x5bd1e995) ^ b.rotate_left(11) ^ c.rotate_right(9) ^ v.color;
            let s = mix ^ (mix >> 14);
            let t = s.wrapping_mul(0x27d4eb2d);
            (t ^ (t >> 15)) as usize
        };
        let same = |old: &Vertex, v: &Vertex| {
            old.pos.map(f32::to_bits) == v.pos.map(f32::to_bits)
                && old.normal.map(f32::to_bits) == v.normal.map(f32::to_bits)
                && old.color == v.color
                && old.uv.map(f32::to_bits) == v.uv.map(f32::to_bits)
                && old.delta.map(f32::to_bits) == v.delta.map(f32::to_bits)
        };
        for (_, model) in groups {
            let src = &mut model.vertices;
            let count = src.len();
            assert!(count < 65535);
            let size = (2 * count).next_power_of_two();
            table.clear();
            table.resize(size, u16::MAX);
            remap.clear();
            let mut keep = 0;
            for i in 0..count {
                let mut slot = key(&src[i]) & (size - 1);
                loop {
                    let candidate = table[slot];
                    if candidate == u16::MAX {
                        table[slot] = keep as u16;
                        remap.push(keep as u16);
                        if keep != i {
                            src[keep] = src[i].clone();
                        }
                        keep += 1;
                        break;
                    }
                    if same(&src[candidate as usize], &src[i]) {
                        remap.push(candidate);
                        break;
                    }
                    slot = (slot + 1) & (size - 1);
                }
            }
            src.truncate(keep);
            for index in &mut model.indices {
                *index = remap[*index as usize];
            }
            saved += count - keep;
            total += keep;
        }
        println!("{} indexed vertices ({} duplicates shared), {:.2} MiB", total, saved, total as f64 * 40. / 1048576.);
    }
    // MMB culling is per placement. Keep spatial neighbours together
    // even though they were built by different crafts. A polygon fan must
    // stay intact, including its custom UVs. Never let a moving ship, bird
    // or gear disappear because its original rest point left the frustum.
    fn parcels(mut input: Vec<Model>, hall: Option<bool>) -> Vec<(bool, Model)> {
        use std::collections::BTreeMap;
        let mut all = Vec::new();
        let mut active = BTreeMap::<(bool, i32, i32), usize>::new();
        let mut lifted = 0usize;
        super::relief::settle(&mut input);
        for src in input {
            let mut start = 0;
            while start < src.indices.len() {
                let base = src.indices[start];
                let mut stop = start + 3;
                while stop < src.indices.len() && src.indices[stop] == base {
                    stop += 3;
                }
                let count = (stop - start) / 3 + 2;
                let vertices = &src.vertices[base as usize..base as usize + count];
                let first = &vertices[0];
                let [x, _, z] = first.pos;
                if hall.is_some_and(|target| (z < -300.) != target) {
                    start = stop;
                    continue;
                }
                let movable = super::relief::moving(first);
                let key = if movable {
                    (true, 0, if z < -300. { 1 } else { 0 })
                } else {
                    (false, (x * 0.09375).floor() as i32, (z * 0.09375).floor() as i32)
                };
                let mut slot = active.get(&key).copied().unwrap_or(all.len());
                if slot == all.len() || {
                    let (_, m): &(bool, Model) = &all[slot];
                    m.vertices.len() + count > 64000
                } {
                    slot = all.len();
                    active.insert(key, slot);
                    all.push((
                        movable,
                        Model {
                            texture: src.texture.clone(),
                            blending: src.blending,
                            strip: false,
                            vertices: Vec::new(),
                            indices: Vec::new(),
                        },
                    ));
                }
                let (_, m) = &mut all[slot];
                let offset = m.vertices.len() as u16;
                m.vertices.extend_from_slice(vertices);
                m.indices.extend(src.indices[start..stop].iter().map(|i| offset + (*i - base)));
                start = stop;
                lifted += count;
            }
        }
        println!("{} authored vertices in {} geographical groups", lifted, all.len());
        Self::indexed(&mut all);
        all
    }
    pub fn finish_zone(mut self, mut sheet: super::atelier::Sheet, hall: Option<bool>) -> (ZoneScene, Walk) {
        let start = std::time::Instant::now();
        sheet.lamplight(&self.walk.lamps);
        self.flush();
        let mut meshes = Vec::new();
        let mut placements = Vec::new();
        for (i, (movable, m)) in Self::parcels(self.models, hall).into_iter().enumerate() {
            let name = if movable { format!("gwmotion{i}") } else { format!("gw{i}") };
            let (mut lo, mut hi) = (Vec3::splat(1e5), Vec3::splat(-1e5));
            for v in &m.vertices {
                let p = Vec3::from(v.pos);
                lo = lo.min(p);
                hi = hi.max(p)
            }
            meshes.push(Mmb {
                name: name.clone(),
                min: lo.to_array(),
                max: hi.to_array(),
                models: vec![m],
                animated: false,
                mesh_type: 0,
            });
            placements.push(Placement {
                name,
                translate: [0.; 3],
                rotate: [0.; 3],
                scale: [1.; 3],
                lights: [0; 4],
                link: 0,
                area: 0,
                id: 0,
                lod: [0.; 2],
                world: false,
                own_dist: None,
                normalize: false,
                deferred: false,
            });
        }
        let geometry = start.elapsed();
        let pigment = texture(&meshes, sheet);
        log::info!("Aevora packing {:?}, shading {:?}", geometry, start.elapsed() - geometry);
        let collision = Some(super::collision::make(&self.walk));
        let scene = ZoneScene {
            regions: vec![],
            collision,
            placements,
            meshes,
            textures: vec![pigment],
            warnings: vec![],
            light_keys: vec![],
            paths: Default::default(),
            camera_lists: Default::default(),
            list_base: 0,
            sway: sway_curves(&[]),
            bumps: vec![],
        };
        (scene, self.walk)
    }
}

// Seamless multiscale noise for the stone, moss, glaze and flecks in the brass.
fn texture(meshes: &[Mmb], sheet: super::atelier::Sheet) -> Texture {
    const S: usize = 512;
    let mut rng = Rng(711);
    let mut pixels = vec![0.; S * S];
    for (n, amp) in [(4, 0.24), (8, 0.18), (16, 0.15), (32, 0.13), (64, 0.13), (128, 0.12), (256, 0.12), (512, 0.16)] {
        let a: Vec<_> = (0..n * n).map(|_| rng.next() - 0.5).collect();
        let f = |x: usize, y: usize| a[(y % n) * n + x % n];
        for y in 0..S {
            for x in 0..S {
                let (i, j) = (x * n / S, y * n / S);
                let (u, v) = ((x * n % S) as f32 / S as f32, (y * n % S) as f32 / S as f32);
                pixels[y * S + x] += amp
                    * ((1. - v) * ((1. - u) * f(i, j) + u * f(i + 1, j))
                        + v * ((1. - u) * f(i, j + 1) + u * f(i + 1, j + 1)))
            }
        }
    }
    let data: Vec<u8> = pixels
        .iter()
        .enumerate()
        .flat_map(|(i, &k)| {
            [
                (128. + k * 350.) as u8,
                (128. + pixels[(i + 12171) % (S * S)] * 350.) as u8,
                (rng.next() * 255.) as u8,
                255,
            ]
        })
        .collect();
    let atlas = super::shadow::atlas(meshes, &data);
    sheet.finish(&atlas)
}
