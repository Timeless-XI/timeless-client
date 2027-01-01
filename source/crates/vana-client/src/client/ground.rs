//! Movement against the zone collision mesh, the way retail moves the player (CXiCollisionActor,
//! FUN_100a3560): the step is swept as a sphere against the faces (FUN_101679c0), then gravity, then a
//! floor ray. World Y points down.

use crate::dat::zone::ZoneScene;
use glam::Vec3;
use std::cell::Cell;
use std::collections::HashMap;

const CELL: f32 = 4.0;

// Clip the cached shadow receiver in XZ. Interpolating all three axes keeps
// the silhouette on sloped bridges. Physics still uses the uncut triangles.
fn decal_fragment(tri: [Vec3; 3], x: f32, z: f32, out: &mut Vec<Vec3>) {
    let mut polygon = [Vec3::ZERO; 8];
    polygon[..3].copy_from_slice(&tri);
    let mut count = 3;
    for (axis, edge, sign) in [(0, x, 1.), (0, x + CELL, -1.), (2, z, 1.), (2, z + CELL, -1.)] {
        let original = polygon;
        let mut prev = original[count - 1];
        let mut before = (prev[axis] - edge) * sign;
        let len = count;
        count = 0;
        for &v in &original[..len] {
            let after = (v[axis] - edge) * sign;
            if (before > 0. && after < 0.) || (before < 0. && after > 0.) {
                let mut p = prev.lerp(v, before / (before - after));
                p[axis] = edge;
                polygon[count] = p;
                count += 1;
            }
            if after >= 0. {
                polygon[count] = v;
                count += 1;
            }
            prev = v;
            before = after;
        }
        if count < 3 { return; }
    }
    for i in 2..count {
        out.extend_from_slice(&[polygon[0], polygon[i-1], polygon[i]]);
    }
}

#[test]
fn generated_deck_shadow_has_one_layer() {
    let source = [Vec3::ZERO, Vec3::new(12., -3., 0.), Vec3::new(0., 0., 12.)];
    let mut output = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            decal_fragment(source, CELL*i as f32, CELL*j as f32, &mut output);
        }
    }
    let area: f32 = output.chunks_exact(3)
        .map(|t| (t[1]-t[0]).cross(t[2]-t[0]).y.abs() * 0.5).sum();
    assert!((area-72.).abs() < 0.001);
    assert!(output.iter().all(|p| (p.y + p.x/4.).abs() < 0.001));
}
/// Margin a triangle is registered with around its bounds (camera ray sampling).
const MARGIN: f32 = 0.4;
/// The swept sphere: radius, centre this far above the feet (FUN_10167b10).
const R: f32 = 0.5;
/// |n.y| above this is a floor or ceiling to the sweep, else a wall (_DAT_1032af84).
const FLOOR_NY: f32 = 0.708;
/// Fall speed gained per tick (_DAT_10322d74) and its cap.
const GRAVITY: f32 = 0.040833335;
const FALL_MAX: f32 = 1.0;
/// The player's physics step: one retail frame (2 ticks at its 30 fps, FUN_100889d0). The drawn position is
/// interpolated between steps.
pub const STEP_TICKS: f32 = 2.0;
/// walk() simulates steps at run speed 5.0.
const RUN_TICK: f32 = 5.0 / 60.0;
const RUN_STEP: f32 = RUN_TICK * STEP_TICKS;

/// Per-actor movement state of FUN_100a3560.
#[derive(Clone, Copy)]
struct Body {
    /// Where the last step left it; a body found elsewhere starts over.
    at: Option<Vec3>,
    /// Fall speed per frame (+0xf4).
    vel: f32,
    /// The last gravity sweep touched a floor (+0x5e0).
    grounded: bool,
    /// Normal of the floor under the feet (+0x160); only faces with |n.y| > 0.7 replace it.
    normal: Vec3,
    /// +0x5f4: the first fall is clamped to 0.4.
    fell: bool,
    /// +0x5e2: on a lift, with its surface type.
    riding: Option<i8>,
}

impl Body {
    const NEW: Body = Body { at: None, vel: 0.0, grounded: false, normal: Vec3::NEG_Y, fell: false, riding: None };
}

/// The lift test (FUN_10181560 -> FUN_10176620): a lift box holding the frame's start or end gives its height and
/// surface type (client/lifts.rs).
pub type Ride<'a> = &'a dyn Fn(Vec3, Vec3) -> Option<(f32, i8)>;

pub struct Ground {
    tris: Vec<[Vec3; 3]>,
    normals: Vec<Vec3>,
    /// The object's y range (+0xb4 / +0xb8), tested before its triangles in the sweep.
    y_range: Vec<(f32, f32)>,
    /// Zero-length edge: FUN_10161130 marks these and the sweep skips them.
    degenerate: Vec<bool>,
    cells: HashMap<(i32, i32), Vec<u32>>,
    /// The MZB's grid, which sets the sweep's face order.
    grid: Option<Grid>,
    /// The player's body for walk_player().
    body: Cell<Body>,
    /// Per triangle: its object is covered (+0xa4 bit 2), and its surface type (the four bit-15s).
    covers: Vec<bool>,
    /// Per triangle: its object's map sub-key (map_key_of).
    map_keys: Vec<u8>,
    kinds: Vec<u8>,
    /// Per triangle: its object's area 4cc (+0xb0), and its object's index.
    areas: Vec<u32>,
    objs: Vec<u32>,
    /// Per object: its four point lights (table slot + 1, 0 = none or past slot 254), and its type-9 water height.
    obj_lights: Vec<[u8; 4]>,
    obj_water: Vec<f32>,
    /// Per object: its camera list's MZB offset (+0xa8, 0 none).
    obj_vis: Vec<u32>,
    /// Per triangle: the door whose box it is (0 none), and the doors open now (their boxes are skipped).
    doors: Vec<u32>,
    open: std::cell::RefCell<std::collections::HashSet<u32>>,
    /// Per triangle: the camera's rays pass it (cam_ray).
    cam_pass: Vec<bool>,
    /// Per triangle: effect ground projections paint it (Collision::decal); its geometry word is 0 (the silhouette
    /// shadow's faces: the decal rule without the normal test).
    decal: Vec<bool>,
    plain: Vec<bool>,
    /// Mog House furniture boxes (FUN_1016d580): each piece's position and its 12 triangles with normals.
    furniture: Vec<(Vec3, Vec<([Vec3; 3], Vec3)>)>,
    /// The furniture meshes the camera ray tests (FUN_1016b1d0), each with its bounds; while `furcc` (config 0x99 bit 6
    /// clear, /furcc on).
    furn_mesh: Vec<(Vec3, Vec3, Vec<([Vec3; 3], Vec3)>)>,
    pub furcc: bool,
}

/// FUN_1016d580's box: corners c0..c7 at local x0 / x1 (+-width / 2), the fixed top y -1.0 or y1 (+height / 2), z1 /
/// z0, triangles from table 0x103769c8 (the x0 face's second is (2, 6, 5) in the data) with the normals of 0x10376a28,
/// all turned by the piece's matrix.
pub fn furniture_box(m: glam::Mat4, size: Vec3) -> Vec<([Vec3; 3], Vec3)> {
    let (x0, x1, y1, z0, z1) = (-size.x / 2.0, size.x / 2.0, size.y / 2.0, -size.z / 2.0, size.z / 2.0);
    let c = [
        Vec3::new(x0, -1.0, z1),
        Vec3::new(x1, -1.0, z1),
        Vec3::new(x0, -1.0, z0),
        Vec3::new(x1, -1.0, z0),
        Vec3::new(x0, y1, z1),
        Vec3::new(x1, y1, z1),
        Vec3::new(x0, y1, z0),
        Vec3::new(x1, y1, z0),
    ]
    .map(|p| m.transform_point3(p));
    const N: [Vec3; 6] = [Vec3::NEG_Y, Vec3::Y, Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X];
    const T: [(usize, usize, usize, usize); 12] = [
        (0, 1, 2, 0),
        (1, 3, 2, 0),
        (5, 4, 7, 1),
        (4, 6, 7, 1),
        (0, 2, 4, 5),
        (2, 6, 5, 5),
        (1, 0, 5, 2),
        (0, 4, 5, 2),
        (3, 1, 7, 4),
        (1, 5, 7, 4),
        (2, 3, 6, 3),
        (3, 7, 6, 3),
    ];
    T.iter().map(|&(a, b, d, n)| ([c[a], c[b], c[d]], m.transform_vector3(N[n]))).collect()
}

/// 4-unit cells centred on the origin, each listing (first triangle, count, resolved late) runs.
struct Grid {
    // Generated decks list each face in every cell its bounds touch.
    // Project a decal only on the portion inside the current cell.
    clip_decals: bool,
    w: usize,
    h: usize,
    cells: Vec<Vec<u32>>,
    entries: Vec<(u32, u32, bool)>,
    /// Per entry: its triangles' bounds (ours: entries a segment's box misses are skipped, the result is the same).
    bounds: Vec<(Vec3, Vec3)>,
}

impl Grid {
    /// FUN_10167b10's face order: the cells around the start's (row by row, ±1), each list's entries without
    /// object flag 2 and then those with it. A face listed in several cells comes up again each time.
    fn faces(&self, s: Vec3) -> Vec<u32> {
        let (cx, cz) = (((s.x + self.w as f32 * 2.0) * 0.25) as i32, ((s.z + self.h as f32 * 2.0) * 0.25) as i32);
        let mut out = Vec::new();
        if cx < 0 || cz < 0 || cx >= self.w as i32 || cz >= self.h as i32 {
            return out;
        }
        let rows = (cz - 1).max(0)..=(cz + 1).min(self.h as i32 - 1);
        for z in rows {
            for x in (cx - 1).max(0)..=(cx + 1).min(self.w as i32 - 1) {
                let list = &self.cells[z as usize * self.w + x as usize];
                for late in [false, true] {
                    for &e in list {
                        let (first, count, l) = self.entries[e as usize];
                        if l == late {
                            out.extend(first..first + count);
                        }
                    }
                }
            }
        }
        out
    }
}

fn xz(v: Vec3) -> glam::Vec2 {
    glam::Vec2::new(v.x, v.z)
}

fn cell(x: f32, z: f32) -> (i32, i32) {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}

/// FUN_101688a0: `p` (on the plane) inside the triangle, per axis against the face normal.
fn inside(a: Vec3, b: Vec3, c: Vec3, p: Vec3, n: Vec3) -> bool {
    [(a, b), (b, c), (c, a)].iter().all(|&(s, e)| {
        let x = (e - s).cross(p - s);
        x.x * n.x <= 1e-4 && x.y * n.y <= 1e-4 && x.z * n.z <= 1e-4
    })
}

/// FUN_10168af0: the sphere at `p` (radius² `r2`) reaches the edge a-b.
fn touches_edge(a: Vec3, b: Vec3, p: Vec3, r2: f32) -> bool {
    let (d, e) = (p - a, b - a);
    let len = e.length();
    let t = d.dot(e) / len;
    t >= 0.0 && t <= len && r2 - (d.length_squared() - t * t) >= 0.0
}

/// A sweep candidate (FUN_101671b0's 0x68-byte record).
struct Cand {
    v: [Vec3; 3],
    n: Vec3,
    /// n along the move.
    nz: f32,
}

/// FUN_101682c0's working state.
struct Sweep {
    out: Vec3,
    first: bool,
    wall: bool,
    floor_fixed: bool,
    floor_touched: bool,
    best_floor: f32,
    best_wall: f32,
}

impl Sweep {
    /// FUN_10168500: one face against the sphere centred at `p`.
    fn face(&mut self, t: &Cand, p: Vec3) {
        const R2: f32 = R * R;
        let [a, b, c] = t.v;
        let n = t.n;
        if self.first && t.nz > 0.0 {
            return;
        }
        let nn = n.length_squared();
        if nn == 0.0 {
            return;
        }
        let foot = p + n * ((a - p).dot(n) / nn);
        if !(inside(a, b, c, foot, n)
            || touches_edge(a, b, p, R2)
            || touches_edge(b, c, p, R2)
            || touches_edge(c, a, p, R2))
        {
            return;
        }
        let d2 = (foot - p).length_squared();
        if d2 > R2 - 0.001 {
            return;
        }
        if n.y > FLOOR_NY || n.y < -FLOOR_NY {
            // Floor or ceiling, unless the face lies wholly above head height (0.3 over the centre).
            let top = p.y - 0.3;
            if d2 < self.best_floor && (top < a.y || top < b.y || top < c.y) {
                if n.y < 0.0 {
                    self.out.y = foot.y - R;
                    self.floor_touched = true;
                    self.floor_fixed = true;
                }
                self.best_floor = d2;
            }
        } else {
            // Wall, if it reaches above the centre: lower faces are stepped over.
            let top = p.y - 0.002;
            if d2 < self.best_wall && (a.y < top || b.y < top || c.y < top) {
                let away = p - foot;
                let len = away.length();
                if len != 0.0 && (away / len).dot(n) >= 0.0 {
                    let push = (R2 - d2).sqrt();
                    let d = away / len * push;
                    self.out = Vec3::new(p.x + d.x, p.y + d.y * 0.2, p.z + d.z);
                    self.wall = true;
                    self.best_wall = d2;
                }
            }
        }
    }
}

/// The map sub-key in an MZB object's flags (@0xa4): ((f >> 26) & 3) << 3 | ((f >> 3) & 7), matched against the
/// region table's key (the floor or sub-map).
pub fn map_key_of(flags: u32) -> u8 {
    ((((flags >> 26) & 3) << 3) | ((flags >> 3) & 7)) as u8
}

impl Ground {
    /// The furniture boxes of the pieces standing on the floor (FUN_1016e930: pos.y >= -0.1), and every piece's mesh
    /// triangles (world space) for the camera.
    pub fn set_furniture(&mut self, boxes: Vec<(glam::Mat4, Vec3)>, meshes: Vec<Vec<[Vec3; 3]>>) {
        self.furniture = boxes
            .into_iter()
            .filter(|(m, _)| m.w_axis.y >= -0.1)
            .map(|(m, size)| (m.w_axis.truncate(), furniture_box(m, size)))
            .collect();
        // Normals as the zone's: against cross(b - a, c - a), which inside() expects.
        self.furn_mesh = meshes
            .into_iter()
            .filter(|t| !t.is_empty())
            .map(|t| {
                let lo = t.iter().flatten().fold(Vec3::splat(f32::MAX), |a, &p| a.min(p));
                let hi = t.iter().flatten().fold(Vec3::splat(f32::MIN), |a, &p| a.max(p));
                (
                    lo,
                    hi,
                    t.into_iter()
                        .map(|[a, b, c]| ([a, b, c], (c - a).cross(b - a).normalize_or_zero()))
                        .filter(|(_, n)| *n != Vec3::ZERO)
                        .collect(),
                )
            })
            .collect();
    }

    pub fn build(scene: &ZoneScene) -> Self {
        match scene.collision.as_ref() {
            Some(c) => {
                let mut ground = Self::from_collision(c, &scene.light_keys);
                if let Some(grid) = &mut ground.grid {
                    grid.clip_decals = scene.textures.iter().any(|t| t.name == "gullwatch");
                }
                ground
            }
            None => Self {
                tris: Vec::new(),
                normals: Vec::new(),
                y_range: Vec::new(),
                degenerate: Vec::new(),
                cells: HashMap::new(),
                grid: None,
                body: Cell::new(Body::NEW),
                covers: Vec::new(),
                map_keys: Vec::new(),
                kinds: Vec::new(),
                areas: Vec::new(),
                objs: Vec::new(),
                obj_lights: Vec::new(),
                obj_water: Vec::new(),
                obj_vis: Vec::new(),
                doors: Vec::new(),
                open: Default::default(),
                cam_pass: Vec::new(),
                decal: Vec::new(),
                plain: Vec::new(),
                furniture: Vec::new(),
                furn_mesh: Vec::new(),
                furcc: true,
            },
        }
    }

    /// Takes over the player's movement state from the ground it replaces (a sub-area came or went).
    pub fn keep_body(&self, from: &Ground) {
        self.body.set(from.body.get());
    }

    /// `light_keys`: the point-light table the objects' light keys resolve against.
    pub fn from_collision(c: &crate::dat::collision::Collision, light_keys: &[u32]) -> Self {
        let tris = c.tris.clone();
        let y_range = c.object.iter().map(|&o| c.objects[o as usize].y_range).collect();
        let covers = c.object.iter().map(|&o| c.objects[o as usize].flags & 4 != 0).collect();
        let map_keys = c.object.iter().map(|&o| map_key_of(c.objects[o as usize].flags)).collect();
        let areas = c.object.iter().map(|&o| c.objects[o as usize].area).collect();
        // FUN_1017aba0: keys with bytes 1..3 'lgb' are skipped.
        let slot = |key: u32| match light_keys.iter().position(|&k| k == key) {
            Some(s) if key != 0 && key & 0xffff_ff00 != 0x6267_6c00 && s < 255 => s as u8 + 1,
            _ => 0,
        };
        let obj_lights = c.objects.iter().map(|o| o.lights.map(slot)).collect();
        let obj_water = c.objects.iter().map(|o| crate::dat::collision::water_of(o.flags)).collect();
        let obj_vis = c.objects.iter().map(|o| o.vis).collect();
        let degenerate = tris.iter().map(|[a, b, c]| *a == *b || *b == *c || *c == *a).collect();
        let mut cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, t) in tris.iter().enumerate() {
            let lo = t[0].min(t[1]).min(t[2]);
            let hi = t[0].max(t[1]).max(t[2]);
            let (a, b) = (cell(lo.x - MARGIN, lo.z - MARGIN), cell(hi.x + MARGIN, hi.z + MARGIN));
            for cx in a.0..=b.0 {
                for cz in a.1..=b.1 {
                    cells.entry((cx, cz)).or_default().push(i as u32);
                }
            }
        }
        let entries =
            c.entries.iter().map(|e| (e.first, e.count, c.objects[e.object as usize].flags & 2 != 0)).collect();
        let bounds = c
            .entries
            .iter()
            .map(|e| {
                tris[e.first as usize..(e.first + e.count) as usize]
                    .iter()
                    .flatten()
                    .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)))
            })
            .collect();
        let grid = Some(Grid { clip_decals: false, w: c.grid.0, h: c.grid.1, cells: c.cells.clone(), entries, bounds });
        let doors = c.object.iter().map(|&o| c.objects[o as usize].door).collect();
        Self {
            tris,
            normals: c.normals.clone(),
            y_range,
            degenerate,
            cells,
            grid,
            body: Cell::new(Body::NEW),
            covers,
            map_keys,
            kinds: c.kinds.clone(),
            areas,
            objs: c.object.clone(),
            obj_lights,
            obj_water,
            obj_vis,
            doors,
            open: Default::default(),
            cam_pass: c.cam_pass.clone(),
            decal: c.decal.clone(),
            plain: c.flags.iter().zip(&c.object).map(|(&f, &o)| f == 0 && c.objects[o as usize].door == 0).collect(),
            furniture: Vec::new(),
            furn_mesh: Vec::new(),
            furcc: true,
        }
    }

    /// FUN_10182700's cells: the MZB cell of `c` (truncated) and its neighbours clamped to the grid; None without one.
    pub fn decal_range(&self, c: Vec3) -> Option<(usize, usize, usize, usize)> {
        let g = self.grid.as_ref()?;
        let (cx, cz) = (((c.x + g.w as f32 * 2.0) * 0.25) as i32, ((c.z + g.h as f32 * 2.0) * 0.25) as i32);
        let clamp = |v: i32, n: usize| if v < 0 { 0 } else { (v as usize).min(n.saturating_sub(1)) };
        Some((clamp(cx - 1, g.w), clamp(cx + 1, g.w), clamp(cz - 1, g.h), clamp(cz + 1, g.h)))
    }

    /// The cells a ground projection at `c` paints (changes only when `c` moves to another cell).
    pub fn decal_cell(&self, c: Vec3) -> Option<(usize, usize)> {
        self.decal_range(c).map(|(x0, _, z0, _)| (x0, z0))
    }

    /// One cell's faces as the shadows paint them (FUN_1017e0b0 / FUN_1017ecf0): each listed run in order, repeats kept,
    /// at most 1501 per listing; the decal faces, or with `any` every face of geometry word 0 (no normal test). World
    /// vertices, three a triangle.
    pub fn cell_tris(&self, x: usize, z: usize, any: bool) -> Vec<Vec3> {
        let Some(g) = self.grid.as_ref() else { return Vec::new() };
        let flags = if any { &self.plain } else { &self.decal };
        let mut out = Vec::new();
        for &k in g.cells.get(z * g.w + x).map_or(&[][..], |v| &v[..]) {
            let Some(&(first, count, _)) = g.entries.get(k as usize) else { continue };
            let mut n = 0;
            for t in first as usize..(first + count) as usize {
                if flags.get(t) != Some(&true) {
                    continue;
                }
                if g.clip_decals {
                    // The island collision mesh includes invisible vertical surfaces.
                    // Only floors and ramps can receive a projected actor shadow.
                    if !self.decal[t] || self.normals[t].y > -0.5 {
                        continue;
                    }
                    let x0 = x as f32 * CELL - g.w as f32 * 2.0;
                    let z0 = z as f32 * CELL - g.h as f32 * 2.0;
                    decal_fragment(self.tris[t], x0, z0, &mut out);
                } else {
                    out.extend_from_slice(&self.tris[t]);
                }
                n += 1;
                if n > 1500 {
                    break;
                }
            }
        }
        out
    }

    /// FUN_10182700's faces around `c`: z outer, x inner, each cell's listed runs in order (repeats kept), the
    /// eligible triangles of each, at most 1501 per listing; world vertices, three a triangle.
    pub fn decal_tris(&self, c: Vec3) -> Vec<Vec3> {
        let (Some(g), Some((x0, x1, z0, z1))) = (self.grid.as_ref(), self.decal_range(c)) else { return Vec::new() };
        let mut out = Vec::new();
        for z in z0..=z1 {
            for x in x0..=x1 {
                for &k in g.cells.get(z * g.w + x).map_or(&[][..], |v| &v[..]) {
                    let Some(&(first, count, _)) = g.entries.get(k as usize) else { continue };
                    let mut n = 0;
                    for t in first as usize..(first + count) as usize {
                        if self.decal.get(t) != Some(&true) {
                            continue;
                        }
                        out.extend_from_slice(&self.tris[t]);
                        n += 1;
                        if n > 1500 {
                            break;
                        }
                    }
                }
            }
        }
        out
    }

    /// FUN_1017ac40: a door's box is skipped while it is open (state 0), solid while closed.
    pub fn set_door(&self, door: u32, solid: bool) {
        let mut open = self.open.borrow_mut();
        if solid {
            open.remove(&door)
        } else {
            open.insert(door)
        };
    }

    /// Every door's box skipped, but those whose box centre is within `r` of one of `keep` (x, z), which stay solid
    /// (zone-path's --open-doors / --closed). The doors kept, by id.
    pub fn open_doors_except(&self, keep: &[(f32, f32)], r: f32) -> Vec<u32> {
        let kept: std::collections::HashSet<u32> = self
            .door_boxes()
            .into_iter()
            .filter(|(_, c)| keep.iter().any(|&(x, z)| (c.x - x).hypot(c.z - z) < r))
            .map(|(d, _)| d)
            .collect();
        let mut open = self.open.borrow_mut();
        open.extend(self.doors.iter().copied().filter(|d| *d != 0 && !kept.contains(d)));
        kept.into_iter().collect()
    }

    /// Where floor of sub-map key `a` meets floor of key `b` (a corner of one within 0.6 of a corner of the other),
    /// clustered within 8: each meeting's centre and how many corners touch (map-borders). Also the keys present.
    pub fn key_borders(&self, a: u8, b: u8) -> (Vec<(Vec3, usize)>, Vec<(u8, usize)>) {
        let floor = |i: usize| self.normals.get(i).is_some_and(|n| n.y.abs() > 0.6);
        let mut keys: std::collections::BTreeMap<u8, usize> = Default::default();
        for (_, k) in self.map_keys.iter().enumerate().filter(|(i, _)| floor(*i)) {
            *keys.entry(*k).or_default() += 1;
        }
        let cell = |p: Vec3| (p.x.floor() as i32, p.z.floor() as i32);
        let mut grid: HashMap<(i32, i32), Vec<Vec3>> = HashMap::new();
        for i in (0..self.tris.len()).filter(|&i| self.map_keys[i] == b && floor(i)) {
            for p in self.tris[i] {
                grid.entry(cell(p)).or_default().push(p);
            }
        }
        let mut hits: Vec<Vec3> = Vec::new();
        for i in (0..self.tris.len()).filter(|&i| self.map_keys[i] == a && floor(i)) {
            for p in self.tris[i] {
                let (cx, cz) = cell(p);
                let near = (-1..=1).any(|dx| {
                    (-1..=1)
                        .any(|dz| grid.get(&(cx + dx, cz + dz)).is_some_and(|v| v.iter().any(|q| q.distance(p) < 0.6)))
                });
                if near {
                    hits.push(p);
                }
            }
        }
        let mut clusters: Vec<(Vec3, usize)> = Vec::new();
        for p in hits {
            match clusters.iter_mut().find(|(c, n)| (*c / *n as f32).distance(p) < 8.0) {
                Some((c, n)) => {
                    *c += p;
                    *n += 1;
                }
                None => clusters.push((p, 1)),
            }
        }
        (clusters.into_iter().map(|(c, n)| (c / n as f32, n)).collect(), keys.into_iter().collect())
    }

    /// Each door's id and the centre of its box (zone-path's listing).
    pub fn door_boxes(&self) -> Vec<(u32, Vec3)> {
        let mut sum: std::collections::BTreeMap<u32, (Vec3, f32)> = Default::default();
        for (d, t) in self.doors.iter().zip(&self.tris).filter(|(d, _)| **d != 0) {
            let e = sum.entry(*d).or_insert((Vec3::ZERO, 0.0));
            e.0 += t[0] + t[1] + t[2];
            e.1 += 3.0;
        }
        sum.into_iter().map(|(d, (s, n))| (d, s / n)).collect()
    }

    /// FUN_10176dd0(0): every door box solid (a sub-area load starts).
    pub fn close_all_doors(&self) {
        self.open.borrow_mut().clear();
    }

    /// The live triangles with a corner within `r` of (x, z) horizontally (mods: game.collision), with their normals
    /// and surface kinds.
    pub fn tris_near(&self, x: f32, z: f32, r: f32) -> Vec<([Vec3; 3], Vec3, u8)> {
        let (lo, hi) = (cell(x - r, z - r), cell(x + r, z + r));
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for cx in lo.0..=hi.0 {
            for cz in lo.1..=hi.1 {
                for &i in self.cells.get(&(cx, cz)).into_iter().flatten() {
                    let i = i as usize;
                    let t = self.tris[i];
                    if self.live(i)
                        && !self.degenerate[i]
                        && seen.insert(i)
                        && t.iter().any(|v| (v.x - x).powi(2) + (v.z - z).powi(2) <= r * r)
                    {
                        out.push((t, self.normals[i], self.kinds[i]));
                    }
                }
            }
        }
        out
    }

    /// Every live triangle (mods: game.collision_mesh).
    pub fn all_tris(&self) -> impl Iterator<Item = &[Vec3; 3]> + '_ {
        self.tris.iter().enumerate().filter(|&(i, _)| self.live(i) && !self.degenerate[i]).map(|(_, t)| t)
    }

    /// Triangle `i` counts: not the box of an open door.
    fn live(&self, i: usize) -> bool {
        match self.doors.get(i) {
            Some(&d) if d != 0 => !self.open.borrow().contains(&d),
            _ => true,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.tris.is_empty()
    }

    /// The normal of the floor face under feet at `p` (as `surface` finds it), turned to +y (into the floor;
    /// -vt+0x210 *(inf: the sign, from flat ground giving FUN_100d3750 the identity)*).
    pub fn floor_normal(&self, p: Vec3) -> Option<Vec3> {
        let (_, i) = self.floor_face(p)?;
        let n = *self.normals.get(i)?;
        Some(if n.y < 0.0 { -n } else { n })
    }

    /// The face under feet at `p` the floor accessors read (the highest no more than 0.5 above them) and its height.
    pub fn floor_face(&self, p: Vec3) -> Option<(f32, usize)> {
        self.hits(p.x, p.z).filter(|h| h.0 >= p.y - 0.5).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The point lights of the floor under `p` (ground info +0x20..+0x23, FUN_1017aba0).
    pub fn lights(&self, p: Vec3) -> [u8; 4] {
        self.floor_face(p)
            .and_then(|(_, i)| self.objs.get(i))
            .and_then(|&o| self.obj_lights.get(o as usize))
            .copied()
            .unwrap_or([0; 4])
    }

    /// The area 4cc of the floor under `p` (FUN_100a3560: the ground info +0x34), None without a floor.
    pub fn area(&self, p: Vec3) -> Option<u32> {
        let (_, i) = self.floor_face(p)?;
        self.areas.get(i).copied()
    }

    /// The wade height under `p` (FUN_100d4bc0: the floor's type 9 and its object's water, actor +0x174 / +0x178);
    /// None off a type-9 floor (the face `surface` takes).
    pub fn wade(&self, p: Vec3) -> Option<f32> {
        let (h, i) = self.floor_face(p)?;
        (h - p.y <= 0.4 && self.kinds.get(i) == Some(&9))
            .then(|| self.objs.get(i).and_then(|&o| self.obj_water.get(o as usize)).copied().unwrap_or(0.0))
    }

    /// Timeless XI (Water Caustics, client/timeless/daylight.rs): the water surface at (x, z) within `reach` of the
    /// height `y`, from the type-9 (water) faces there and their objects' water heights; the nearest to `y`.
    pub fn water_at(&self, x: f32, z: f32, y: f32, reach: f32) -> Option<f32> {
        self.hits(x, z)
            .filter(|&(h, i)| (h - y).abs() <= reach && self.kinds.get(i) == Some(&9))
            .map(|(h, i)| {
                self.objs.get(i).and_then(|&o| self.obj_water.get(o as usize)).copied().filter(|w| *w != 0.0).unwrap_or(h)
            })
            .min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()))
    }

    /// The floor under feet at `p` (FUN_10162120): its surface type (0 when the face is more than 0.4 below the
    /// feet, FUN_10162470) and whether its object is covered (actor+0x17c).
    pub fn surface(&self, p: Vec3) -> (u8, bool) {
        match self.floor_face(p) {
            Some((h, i)) if h - p.y <= 0.4 => {
                (self.kinds.get(i).copied().unwrap_or(0), self.covers.get(i).copied().unwrap_or(false))
            }
            Some((_, i)) => (0, self.covers.get(i).copied().unwrap_or(false)),
            None => (0, false),
        }
    }

    /// FUN_100136a0 / FUN_1017a4f0(eye, 100): a ray from just above the eye 100 down, else from just below it 15
    /// up; the nearest face hit says whether its object is covered (+0xa4 bit 2), which stops weather.
    pub fn covered(&self, eye: Vec3) -> bool {
        let hits = || self.hits(eye.x, eye.z);
        let down = hits().filter(|h| h.0 >= eye.y - 0.51 && h.0 <= eye.y + 100.0).min_by(|a, b| a.0.total_cmp(&b.0));
        let up = || hits().filter(|h| h.0 <= eye.y + 0.51 && h.0 >= eye.y - 15.0).max_by(|a, b| a.0.total_cmp(&b.0));
        down.or_else(up).is_some_and(|h| self.covers.get(h.1).copied().unwrap_or(false))
    }

    /// FUN_101813f0 / FUN_1016a2d0 for the camera lists (FUN_10179390): a ray from 0.51 above the eye 100 down, else
    /// from 0.51 below it 15 up; the nearest face's object names the list (+0xa8, the MZB offset; 0 none or a miss).
    /// *(inf: door boxes name none; retail links them in separate lists)*
    pub fn camera_list(&self, eye: Vec3) -> u32 {
        let hits = || self.hits(eye.x, eye.z);
        let down = hits().filter(|h| h.0 >= eye.y - 0.51 && h.0 <= eye.y + 100.0).min_by(|a, b| a.0.total_cmp(&b.0));
        let up = || hits().filter(|h| h.0 <= eye.y + 0.51 && h.0 >= eye.y - 15.0).max_by(|a, b| a.0.total_cmp(&b.0));
        down.or_else(up)
            .and_then(|h| self.objs.get(h.1))
            .and_then(|&o| self.obj_vis.get(o as usize))
            .copied()
            .unwrap_or(0)
    }

    /// FUN_101811d0: the map sub-key under a point, from the nearest face a ray from 0.51 above it 10 down hits,
    /// else one from 0.51 below it 15 up; 0 when both miss.
    pub fn map_key(&self, p: Vec3) -> u8 {
        let hits = || self.hits(p.x, p.z);
        let down = hits().filter(|h| h.0 >= p.y - 0.51 && h.0 <= p.y - 0.51 + 10.0).min_by(|a, b| a.0.total_cmp(&b.0));
        let up = || hits().filter(|h| h.0 <= p.y + 0.51 && h.0 >= p.y + 0.51 - 15.0).max_by(|a, b| a.0.total_cmp(&b.0));
        down.or_else(up).and_then(|h| self.map_keys.get(h.1).copied()).unwrap_or(0)
    }

    fn near(&self, x: f32, z: f32) -> impl Iterator<Item = usize> + '_ {
        self.cells.get(&cell(x, z)).into_iter().flatten().map(|&i| i as usize).filter(|&i| self.live(i))
    }

    /// Highest face at (x, z) no more than `step` above `feet_y`, i.e. y >= feet_y - step.
    pub fn floor(&self, x: f32, z: f32, feet_y: f32, step: f32) -> Option<f32> {
        self.ray_down(x, z, feet_y - step, f32::INFINITY).map(|(y, _)| y)
    }

    /// Where a character placed at height `y` lands: the first floor below (zone-in points sit mid-air at the
    /// zone line's centre), allowing a small sink; failing that the nearest surface.
    pub fn settle(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        // FUN_1017a400's segments (from 2 above the feet), not a step's 0.5: a floor a little over the server's height
        // is the one we stand on, not the next one down.
        self.snap(x, z, y)
            .or_else(|| self.hits(x, z).map(|(h, _)| h).min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs())))
    }

    /// FUN_1017a400: a vertical segment from y - 2 down to y + 50, else from y + 2 up to y - 13, against every
    /// collision face near (x, z); the hit nearest the start wins. None when both miss (y stays).
    pub fn snap(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        let hits = || self.hits(x, z).map(|h| h.0);
        let down = hits().filter(|&h| h >= y - 2.0 && h < y + 50.0).min_by(|a, b| a.total_cmp(b));
        down.or_else(|| hits().filter(|&h| h <= y + 2.0 && h > y - 13.0).max_by(|a, b| a.total_cmp(b)))
    }

    /// The highest face over (x, z) from `top` down to `bottom` (y points down), if any.
    pub fn highest_between(&self, x: f32, z: f32, top: f32, bottom: f32) -> Option<f32> {
        self.hits(x, z).map(|h| h.0).filter(|&h| h >= top && h <= bottom).min_by(|a, b| a.total_cmp(b))
    }

    /// The height of the face over (x, z) nearest `y`, at most `within` from it.
    pub fn nearest(&self, x: f32, z: f32, y: f32, within: f32) -> Option<f32> {
        self.hits(x, z)
            .map(|h| h.0)
            .filter(|h| (h - y).abs() <= within)
            .min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()))
    }

    /// The heights of every face over (x, z), top first (diagnostics).
    pub fn floors(&self, x: f32, z: f32) -> Vec<f32> {
        let mut h: Vec<f32> = self.hits(x, z).map(|h| (h.0 * 100.0).round() / 100.0).collect();
        h.sort_by(|a, b| a.total_cmp(b));
        h.dedup();
        h
    }

    /// FUN_101815d0: no wall within 4 ahead of 1 above the feet (FUN_1016b1d0), and the first face under that point
    /// (2 above the feet down to 98 below) is water (type 9).
    pub fn water_ahead(&self, pos: Vec3, forward: Vec3) -> bool {
        let start = pos - Vec3::Y;
        let p = start + forward * 4.0;
        if self.grid.as_ref().is_some_and(|g| self.cam_piece(g, start, p).is_some()) {
            return false;
        }
        self.ray_down(p.x, p.z, p.y - 1.0, p.y + 99.0).is_some_and(|(_, i)| self.kinds.get(i) == Some(&9))
    }

    /// FUN_10162d20 as a vertical ray: the first face below `from_y` down to `to_y` (all faces, both sides).
    fn ray_down(&self, x: f32, z: f32, from_y: f32, to_y: f32) -> Option<(f32, usize)> {
        self.hits(x, z).filter(|&(h, _)| h >= from_y && h <= to_y).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Heights of the faces over (x, z), with their triangle (worked out as read: nothing is collected).
    fn hits(&self, x: f32, z: f32) -> impl Iterator<Item = (f32, usize)> + '_ {
        self.near(x, z).filter_map(move |i| {
            let [a, b, c] = self.tris[i];
            let d = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
            if d.abs() < 1e-8 {
                return None;
            }
            let u = ((x - a.x) * (c.z - a.z) - (c.x - a.x) * (z - a.z)) / d;
            let v = ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / d;
            (u >= 0.0 && v >= 0.0 && u + v <= 1.0).then_some((a.y + u * (b.y - a.y) + v * (c.y - a.y), i))
        })
    }

    /// FUN_10169140: the camera's segment test. A segment of 4 or more goes in 1 + trunc(len / 4) equal pieces, tested
    /// in order; the first piece with a hit gives its point.
    pub fn cam_ray(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        // Ours (seamless zoning): scenery hidden at a seamless border (not drawn: the zone across is there) does not
        // stop the camera, or it bumps in and out on what the player can't see (client/seamless.rs).
        let dir = (to - from).normalize_or_zero();
        let mut start = from;
        let mut own = None;
        for _ in 0..8 {
            let Some(hit) = self.cam_ray_drawn(start, to) else { break };
            if !super::seamless::cam_hidden(hit, to) {
                own = Some(hit);
                break;
            }
            start = hit + dir * 0.05;
            if (to - start).dot(dir) <= 0.0 {
                break;
            }
        }
        // The zone across's drawn walls too, while the camera steps (seamless.rs set_cam_across): the nearer.
        match (own, super::seamless::cam_ray_across(self, from, to)) {
            (Some(a), Some(b)) => Some(if (a - from).length_squared() <= (b - from).length_squared() { a } else { b }),
            (a, b) => a.or(b),
        }
    }

    /// cam_ray_drawn for the seamless border's zone across.
    pub fn cam_ray_drawn_pub(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        self.cam_ray_drawn(from, to)
    }

    fn cam_ray_drawn(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        let g = self.grid.as_ref()?;
        let n = 1 + ((to - from).length() * 0.25) as usize;
        (0..n).find_map(|k| {
            self.cam_piece(g, from.lerp(to, k as f32 / n as f32), from.lerp(to, (k + 1) as f32 / n as f32))
        })
    }

    /// FUN_1016b1d0: the MZB cells within 2 of the start's (none when the start is off the grid), objects whose y range
    /// meets the piece's, closed doors' boxes; faces the camera passes are skipped. Both sides count, 0 <= t < 1, edges
    /// inclusive (FUN_10165570, 1e-4); the hit strictly nearest the start.
    fn cam_piece(&self, g: &Grid, s: Vec3, e: Vec3) -> Option<Vec3> {
        let (cx, cz) = (((s.x + g.w as f32 * 2.0) * 0.25) as i32, ((s.z + g.h as f32 * 2.0) * 0.25) as i32);
        if cx < 0 || cz < 0 || cx >= g.w as i32 || cz >= g.h as i32 {
            return None;
        }
        let (lo, hi) = (s.min(e), s.max(e));
        let mut seen = std::collections::HashSet::new();
        let (mut best, mut hit) = (1e6f32, None);
        for z in (cz - 2).max(0)..=(cz + 2).min(g.h as i32 - 1) {
            for x in (cx - 2).max(0)..=(cx + 2).min(g.w as i32 - 1) {
                for &en in &g.cells[z as usize * g.w + x as usize] {
                    let (bl, bh) = g.bounds[en as usize];
                    if !seen.insert(en)
                        || bh.x < lo.x
                        || bl.x > hi.x
                        || bh.y < lo.y
                        || bl.y > hi.y
                        || bh.z < lo.z
                        || bl.z > hi.z
                    {
                        continue;
                    }
                    let (first, count, _) = g.entries[en as usize];
                    for i in first as usize..(first + count) as usize {
                        let (ylo, yhi) = self.y_range[i];
                        if self.cam_pass[i] || yhi < lo.y || ylo > hi.y || !self.live(i) {
                            continue;
                        }
                        let [a, b, c] = self.tris[i];
                        let n = self.normals[i];
                        let d = n.dot(e - s);
                        if d == 0.0 {
                            continue;
                        }
                        let t = n.dot(a - s) / d;
                        if !(0.0..1.0).contains(&t) {
                            continue;
                        }
                        let p = s + (e - s) * t;
                        let d2 = (p - s).length_squared();
                        if d2 < best && inside(a, b, c, p, n) {
                            (best, hit) = (d2, Some(p));
                        }
                    }
                }
            }
        }
        // Then the furniture meshes (FUN_100c4bc0), both sides.
        if self.furcc {
            for (bl, bh, tris) in &self.furn_mesh {
                if bh.x < lo.x || bl.x > hi.x || bh.y < lo.y || bl.y > hi.y || bh.z < lo.z || bl.z > hi.z {
                    continue;
                }
                for &([a, b, c], n) in tris {
                    let d = n.dot(e - s);
                    if d == 0.0 {
                        continue;
                    }
                    let t = n.dot(a - s) / d;
                    if !(0.0..1.0).contains(&t) {
                        continue;
                    }
                    let p = s + (e - s) * t;
                    let d2 = (p - s).length_squared();
                    if d2 < best && inside(a, b, c, p, n) {
                        (best, hit) = (d2, Some(p));
                    }
                }
            }
        }
        hit
    }

    /// Distance along the segment `from -> to` to the first collision triangle, if any.
    pub fn raycast(&self, from: Vec3, to: Vec3) -> Option<f32> {
        let dir = to - from;
        let len = dir.length();
        if len < 1e-4 {
            return None;
        }
        let d = dir / len;
        let mut checked = std::collections::HashSet::new();
        let mut best: Option<f32> = None;
        let steps = (len / (CELL * 0.5)).ceil() as i32;
        for s in 0..=steps {
            let p = from + d * (len * s as f32 / steps.max(1) as f32);
            for i in self.near(p.x, p.z) {
                if !checked.insert(i) {
                    continue;
                }
                let [a, b, c] = self.tris[i];
                // Moller-Trumbore
                let (e1, e2) = (b - a, c - a);
                let h = d.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-7 {
                    continue;
                }
                let inv = 1.0 / det;
                let sv = from - a;
                let u = inv * sv.dot(h);
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let q = sv.cross(e1);
                let v = inv * d.dot(q);
                if v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let t = inv * e2.dot(q);
                if t > 0.0 && t < len && best.is_none_or(|b| t < b) {
                    best = Some(t);
                }
            }
        }
        best
    }

    /// FUN_101679c0: sweeps the feet from `from` to `to`; true when a floor face was touched. Moves of 4 or more
    /// units go in parts, and the first part that touches a floor ends it there.
    fn sweep(&self, from: Vec3, to: Vec3) -> (Vec3, bool) {
        let n = 1 + (xz(to - from).length() / 4.0) as i32;
        if n < 2 {
            return self.sweep_once(from, to);
        }
        let step = (to - from) / n as f32;
        let mut start = from;
        for _ in 1..n {
            let (out, floor) = self.sweep_once(start, start + step);
            if floor {
                return (out, true);
            }
            start += step;
        }
        self.sweep_once(start, to)
    }

    /// FUN_10167b10 / FUN_101682c0: a radius-0.5 sphere riding 0.5 above the feet, marched along the move in
    /// 0.15 steps until a wall stops it, then resolved in place (up to four rounds, else it stays at `from`).
    fn sweep_once(&self, from: Vec3, to: Vec3) -> (Vec3, bool) {
        let s = from - Vec3::Y * R;
        let mut e = to - Vec3::Y * R;
        if s.y == e.y {
            e.y += 0.001;
        }
        let up = if s.x == e.x && s.z == e.z { Vec3::Z } else { Vec3::NEG_Y };
        let len = (e - s).length();
        let fz = (e - s) / len;
        let fx = up.cross(e - s).normalize();
        let fy = fz.cross(fx);
        let local = |p: Vec3| {
            let d = p - s;
            Vec3::new(d.dot(fx), d.dot(fy), d.dot(fz))
        };
        let (y_lo, y_hi) = (s.y.min(e.y) - R, s.y.max(e.y) + R);
        // FUN_101671b0: faces whose bounds in the move's frame meet the swept box, at most 0x3fc.
        let ids = match &self.grid {
            Some(g) => g.faces(s),
            None => {
                let (lo, hi) = (s.min(e) - Vec3::splat(R * 1.75), s.max(e) + Vec3::splat(R * 1.75));
                let (c0, c1) = (cell(lo.x, lo.z), cell(hi.x, hi.z));
                let mut ids: Vec<u32> = (c0.0..=c1.0)
                    .flat_map(|cx| (c0.1..=c1.1).map(move |cz| (cx, cz)))
                    .flat_map(|k| self.cells.get(&k).into_iter().flatten().copied())
                    .collect();
                ids.sort_unstable();
                ids.dedup();
                ids
            }
        };
        let mut cands = Vec::new();
        for i in ids {
            if cands.len() >= 0x3fc {
                break;
            }
            let i = i as usize;
            let (ymin, ymax) = self.y_range[i];
            if self.degenerate[i] || ymin > y_hi || ymax < y_lo || !self.live(i) {
                continue;
            }
            let v = self.tris[i];
            let l = v.map(local);
            let (bmin, bmax) = (l[0].min(l[1]).min(l[2]), l[0].max(l[1]).max(l[2]));
            let (mid, half) = ((bmin + bmax) * 0.5, (bmax - bmin) * 0.5);
            let (hx, hy) = (half.x + R, half.y + R);
            if mid.x + hx > 0.0
                && mid.y + hy > 0.0
                && mid.z + half.z + R > 0.0
                && hx - mid.x > 0.0
                && hy - mid.y > 0.0
                && half.z + len + R - mid.z > 0.0
            {
                let n = self.normals[i];
                cands.push(Cand { v, n, nz: n.dot(fz) });
            }
        }
        // FUN_1016e930 / FUN_1016d580: the boxes of furniture within 4 units (xz) of the start, 12 each while under 0x3fc.
        for (pos, tris) in &self.furniture {
            if xz(*pos - from).length() > 4.0 {
                continue;
            }
            if cands.len() + 12 > 0x3fc {
                break;
            }
            cands.extend(tris.iter().map(|&(v, n)| Cand { v, n, nz: n.dot(fz) }));
        }
        let mut sw = Sweep {
            out: s,
            first: true,
            wall: false,
            floor_fixed: false,
            floor_touched: false,
            best_floor: 0.0,
            best_wall: 0.0,
        };
        let mut t = 0.0f32;
        loop {
            let p = s + fz * t;
            sw.best_floor = 9999999.0;
            sw.best_wall = 9999999.0;
            sw.out.x = p.x;
            if !sw.floor_fixed {
                sw.out.y = p.y;
            }
            sw.out.z = p.z;
            for c in &cands {
                sw.face(c, p);
            }
            if t >= len || sw.wall {
                break;
            }
            t = (t + R * 0.3).min(len);
        }
        sw.first = false;
        for round in 0.. {
            sw.wall = false;
            sw.floor_fixed = false;
            sw.best_floor = 9999999.0;
            sw.best_wall = 9999999.0;
            let p = sw.out;
            for c in &cands {
                sw.face(c, p);
            }
            if !sw.wall && !sw.floor_fixed {
                break;
            }
            if round > 2 {
                return (from, sw.floor_touched);
            }
        }
        (sw.out + Vec3::Y * R, sw.floor_touched)
    }

    /// One frame of FUN_100a3560 for the player: `to - from` is the frame's horizontal move (FUN_100a48d0),
    /// `ticks` the frame length in 1/60 s.
    /// `ride` is FUN_100a4ed0's step 3: inside a lift box the feet go to its height, grounded, and the missed-floor
    /// undo is skipped.
    fn step(&self, body: &mut Body, from: Vec3, to: Vec3, ticks: f32, ride: Option<Ride>) -> Vec3 {
        if body.at != Some(from) {
            *body = Body::NEW;
        }
        if body.grounded {
            body.vel = 0.0;
        }
        let mut v = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
        let moving = v.length_squared() > 1e-14;
        if !moving && body.grounded {
            let mut pos = from;
            if let Some((h, surf)) = ride.and_then(|r| r(from, from)) {
                pos.y = h;
                body.riding = Some(surf);
            } else {
                body.riding = None;
            }
            body.at = Some(pos);
            return pos;
        }
        // On the ground the move runs along the ground plane at the same length, never downwards.
        if moving && body.grounded {
            let len = v.length();
            let side = v.cross(body.normal).normalize_or_zero();
            let mut t = body.normal.cross(side).normalize_or_zero();
            if t.y > 0.0 {
                t.y = 0.0;
            }
            v = t * len;
        }
        let (mut pos, _) = self.sweep(from, from + v);
        if !pos.is_finite() {
            pos = from + v;
        }
        // Gravity (asm 0x100a3803): the speed grows by GRAVITY x ticks (at least 1, FUN_10014000), lowered to the
        // frame's travel when that is between 0.01 and it, and the fall moves the whole speed.
        let mut g = GRAVITY * ticks.max(1.0);
        let hd = xz(pos - from).length();
        if hd > 0.01 && hd < g {
            g = hd;
        }
        body.vel = (body.vel + g).min(FALL_MAX);
        if !body.fell {
            body.fell = true;
            body.vel = body.vel.min(0.4);
        }
        let (fallen, grounded) = self.sweep(pos, pos + Vec3::Y * body.vel);
        body.grounded = grounded;
        pos = fallen;
        // FUN_1017a5d0 mode 0: no face from 0.5 above the feet to 40 below, and the frame is undone.
        let floor = self.ray_down(pos.x, pos.z, pos.y - 0.5, pos.y + 40.0);
        if let Some((_, i)) = floor {
            let n = self.normals[i];
            if n.y > 0.7 || n.y < -0.7 {
                body.normal = n;
            }
        }
        // Then the lift: its height, grounded, the normal (0, -1, 0) and its surface; the undo only outside one.
        match ride.and_then(|r| r(from, pos)) {
            Some((h, surf)) => {
                pos.y = h;
                (body.grounded, body.normal, body.riding) = (true, Vec3::NEG_Y, Some(surf));
            }
            None => {
                body.riding = None;
                if floor.is_none() {
                    pos = from;
                    body.vel = 0.0;
                }
            }
        }
        body.at = Some(pos);
        pos
    }

    /// The last player step's lift surface type, when it stood on a lift.
    #[cfg(test)]
    pub fn riding(&self) -> Option<i8> {
        self.body.get().riding
    }

    /// The player's frame: walks from `from` towards `to` (horizontal), falling while in the air. Call it every
    /// frame the player could fall, also without input (`to == from`).
    /// The player's ground normal (actor +0x160: y < 0 up, only faces with |y| > 0.7, (0, -1, 0) on a lift).
    pub fn player_normal(&self) -> Vec3 {
        self.body.get().normal
    }

    pub fn walk_player(&self, from: Vec3, to: Vec3, ticks: f32, ride: Option<Ride>) -> Vec3 {
        let mut body = self.body.get();
        let pos = self.step(&mut body, from, to, ticks, ride);
        self.body.set(body);
        pos
    }

    /// Walks from `from` towards `to` as the player would at run speed, a frame at a time, until it gets
    /// there or stops getting closer. `_climb` is unused: retail has no climb limit, only the sweep's.
    pub fn walk(&self, from: Vec3, to: Vec3, _climb: f32) -> Vec3 {
        let mut body = Body::NEW;
        let mut pos = from;
        let mut stuck = 0;
        let frames = (xz(to - from).length() / RUN_STEP) as usize * 3 + 8;
        for _ in 0..frames {
            let left = Vec3::new(to.x - pos.x, 0.0, to.z - pos.z);
            let d = left.length();
            if d < 1e-3 {
                break;
            }
            let next = self.step(&mut body, pos, pos + left * (RUN_STEP.min(d) / d), STEP_TICKS, None);
            let gain = d - Vec3::new(to.x - next.x, 0.0, to.z - next.z).length();
            stuck = if gain < 0.002 { stuck + 1 } else { 0 };
            pos = next;
            if stuck > 4 {
                break;
            }
        }
        pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ground from quads (a b c d), each wound so its stored normal is on the `facing` side.
    fn ground(quads: &[([Vec3; 4], Vec3)]) -> Ground {
        let mut tris = Vec::new();
        let mut normals = Vec::new();
        for &([a, b, c, d], facing) in quads {
            for t in [[a, b, c], [a, c, d]] {
                // Retail data: cross(b - a, c - a) points against the stored normal.
                let g = (t[1] - t[0]).cross(t[2] - t[0]);
                let t = if g.dot(facing) > 0.0 { [t[0], t[2], t[1]] } else { t };
                tris.push(t);
                normals.push(-(t[1] - t[0]).cross(t[2] - t[0]).normalize());
            }
        }
        let mut cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, t) in tris.iter().enumerate() {
            let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            let (a, b) = (cell(lo.x - MARGIN, lo.z - MARGIN), cell(hi.x + MARGIN, hi.z + MARGIN));
            for cx in a.0..=b.0 {
                for cz in a.1..=b.1 {
                    cells.entry((cx, cz)).or_default().push(i as u32);
                }
            }
        }
        let n = tris.len();
        // One MZB entry listed in every cell of a 256-unit grid, for cam_ray.
        let bounds = vec![tris.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)))];
        let grid =
            Some(Grid { clip_decals: false, w: 64, h: 64, cells: vec![vec![0]; 64 * 64], entries: vec![(0, n as u32, false)], bounds });
        Ground {
            tris,
            normals,
            y_range: vec![(f32::MIN, f32::MAX); n],
            degenerate: vec![false; n],
            cells,
            grid,
            body: Cell::new(Body::NEW),
            covers: vec![false; n],
            map_keys: vec![0; n],
            kinds: vec![0; n],
            areas: vec![0; n],
            objs: vec![0; n],
            obj_lights: vec![[0; 4]],
            obj_water: vec![0.0],
            obj_vis: vec![0],
            doors: vec![0; n],
            open: Default::default(),
            cam_pass: vec![false; n],
            decal: vec![true; n],
            plain: vec![true; n],
            furniture: Vec::new(),
            furn_mesh: Vec::new(),
            furcc: true,
        }
    }

    fn quad(x0: f32, x1: f32, y0: f32, y1: f32) -> [Vec3; 4] {
        [Vec3::new(x0, y0, -5.0), Vec3::new(x1, y1, -5.0), Vec3::new(x1, y1, 5.0), Vec3::new(x0, y0, 5.0)]
    }

    /// A type-9 face gives its object's water height within 0.4 below the point; 0.5 above it, none.
    #[test]
    fn wade_on_type9() {
        let mut g = ground(&[(quad(-10.0, 10.0, -6.5, -6.5), Vec3::NEG_Y)]);
        g.obj_water = vec![-7.0];
        assert_eq!(g.wade(Vec3::new(0.0, -6.5, 0.0)), None);
        g.kinds = vec![9; g.kinds.len()];
        assert_eq!(g.wade(Vec3::new(0.0, -6.5, 0.0)), Some(-7.0));
        assert_eq!(g.wade(Vec3::new(0.0, -7.0, 0.0)), None);
    }

    /// Furniture: a bed's box stops a walk into it, its mesh stops the camera ray while /furcc is on.
    #[test]
    fn furniture_box_and_camera() {
        let mut g = ground(&[(quad(-10.0, 10.0, 0.0, 0.0), Vec3::NEG_Y)]);
        let bed = glam::Mat4::from_translation(Vec3::new(-4.8, 0.0, 0.0));
        let wall = vec![
            [Vec3::new(-3.6, -1.0, -1.0), Vec3::new(-3.6, 0.0, -1.0), Vec3::new(-3.6, 0.0, 1.0)],
            [Vec3::new(-3.6, -1.0, -1.0), Vec3::new(-3.6, 0.0, 1.0), Vec3::new(-3.6, -1.0, 1.0)],
        ];
        g.set_furniture(vec![(bed, Vec3::new(2.4, 0.7, 3.6))], vec![wall]);
        let (to, _) = g.sweep(Vec3::new(-2.0, 0.0, 0.0), Vec3::new(-3.4, 0.0, 0.0));
        assert!(to.x > -3.2, "walked into the bed: {to:?}");
        let hit = g.cam_ray(Vec3::new(0.0, -0.5, 0.0), Vec3::new(-6.0, -0.5, 0.0));
        assert!(hit.is_some_and(|h| (h.x + 3.6).abs() < 1e-3), "{hit:?}");
        g.furcc = false;
        assert_eq!(g.cam_ray(Vec3::new(0.0, -0.5, 0.0), Vec3::new(-6.0, -0.5, 0.0)), None);
    }

    /// Floor at y 0 for x < 0, a riser at x 0 and a top at y -h beyond.
    fn step(h: f32) -> Ground {
        let riser =
            [Vec3::new(0.0, 0.0, -5.0), Vec3::new(0.0, -h, -5.0), Vec3::new(0.0, -h, 5.0), Vec3::new(0.0, 0.0, 5.0)];
        ground(&[
            (quad(-10.0, 0.0, 0.0, 0.0), Vec3::NEG_Y),
            (riser, Vec3::NEG_X),
            (quad(0.0, 10.0, -h, -h), Vec3::NEG_Y),
        ])
    }

    /// Floor at y 0 for x < 0, then a slope rising `deg` degrees for 10 units.
    fn slope(deg: f32) -> Ground {
        let rise = 10.0 * deg.to_radians().tan();
        ground(&[(quad(-10.0, 0.0, 0.0, 0.0), Vec3::NEG_Y), (quad(0.0, 10.0, 0.0, -rise), Vec3::new(-1.0, -1.0, 0.0))])
    }

    /// Risers below the sphere's centre are stepped over. (Between 0.5 and 1.0 the result depends on face
    /// order: a wall push and a floor fix can both land in one pass, and the later face sets the height.)
    /// FUN_100136a0: La Theine (102) has covered collision objects (+0xa4 bit 2) near
    /// (-175.5, -509); the open field at the origin is not covered.
    #[test]
    fn la_theine_covered() {
        let cfg = crate::config::Config::load();
        let Ok(index) = crate::dat::DatIndex::open(&cfg.ffxi_dir()) else { return };
        let Ok(dll) = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())) else { return };
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let g = Ground::build(&crate::dat::zone::load_scene(&keys, &index.read(202).unwrap()).unwrap());
        assert!(g.covered(Vec3::new(-175.5, 31.0, -509.0)));
        assert!(!g.covered(Vec3::new(0.0, -4.0, 0.0)));
    }

    #[test]
    fn steps_up_to_half_a_unit() {
        let from = Vec3::new(-3.0, 0.0, 0.0);
        let got = step(0.45).walk(from, Vec3::new(4.0, 0.0, 0.0), 1.2);
        assert!((got.x - 4.0).abs() < 0.05 && (got.y + 0.45).abs() < 0.01, "{got}");
        let got = step(1.2).walk(from, Vec3::new(4.0, 0.0, 0.0), 1.2);
        assert!(got.x < 0.0 && got.y.abs() < 0.05, "{got}");
    }

    /// A 20 degree slope at run speed: uphill grounded every step; downhill (the move stays level, then gravity)
    /// at most one step in the air at a time, always descending. Per-tick gravity probed too little to reach the
    /// slope after a floor fix, so the player bounced.
    #[test]
    fn stays_grounded_on_a_slope() {
        let g = slope(20.0);
        let mut pos = g.walk_player(Vec3::new(2.0, -1.0, 0.0), Vec3::new(2.0, -1.0, 0.0), STEP_TICKS, None);
        for _ in 0..10 {
            pos = g.walk_player(pos, pos, STEP_TICKS, None);
        }
        for dir in [1.0, -1.0] {
            let (mut last, mut air) = (pos.y, 0);
            for i in 0..30 {
                pos = g.walk_player(pos, pos + Vec3::new(dir * RUN_STEP, 0.0, 0.0), STEP_TICKS, None);
                air = if g.body.get().grounded { 0 } else { air + 1 };
                assert!(air <= (dir < 0.0) as usize, "dir {dir} step {i} {pos}");
                assert!((pos.y - last) * dir < 0.0, "dir {dir} step {i}: y {last} -> {}", pos.y);
                last = pos.y;
            }
        }
    }

    /// A lift (FUN_100a4ed0 step 3): no floor under the shaft, yet the feet hold its height without the undo, standing
    /// still too; out of it gravity is back.
    #[test]
    fn rides_a_lift() {
        let g = ground(&[(quad(-10.0, 0.0, 0.0, 0.0), Vec3::NEG_Y)]);
        let shaft = |_: Vec3, b: Vec3| (b.x > -0.5).then_some((-5.0, 3i8));
        let mut pos = g.walk_player(Vec3::new(-2.0, 0.0, 0.0), Vec3::new(-2.0, 0.0, 0.0), STEP_TICKS, Some(&shaft));
        for _ in 0..20 {
            pos = g.walk_player(pos, pos + Vec3::new(RUN_STEP, 0.0, 0.0), STEP_TICKS, Some(&shaft));
        }
        assert!(pos.x > 1.0 && (pos.y + 5.0).abs() < 1e-5, "{pos}");
        assert_eq!(g.riding(), Some(3));
        assert_eq!(g.walk_player(pos, pos, STEP_TICKS, Some(&shaft)), pos);
        for _ in 0..60 {
            pos = g.walk_player(pos, pos + Vec3::new(-RUN_STEP, 0.0, 0.0), STEP_TICKS, Some(&shaft));
        }
        assert!(pos.x < -0.5 && pos.y.abs() < 0.05 && g.riding().is_none(), "{pos}");
    }

    #[test]
    fn slope_limit_is_45_degrees() {
        let from = Vec3::new(-3.0, 0.0, 0.0);
        // The feet ride above a slope: the centre goes 0.5 above the face point nearest it, not the one below.
        let got = slope(40.0).walk(from, Vec3::new(6.0, 0.0, 0.0), 1.2);
        let surface = -6.0 * 40f32.to_radians().tan();
        assert!((got.x - 6.0).abs() < 0.05 && got.y < surface && got.y > surface - 0.4, "{got}");
        let got = slope(50.0).walk(from, Vec3::new(6.0, 0.0, 0.0), 1.2);
        assert!(got.x < 0.6 && got.y > -0.6, "{got}");
    }

    /// Dev probe: P=zone,x,y,z,x2,z2 prints the faces along the line and 120 held frames.
    #[test]
    #[ignore]
    fn trace() {
        let Ok(p) = std::env::var("P") else { return };
        let v: Vec<f32> = p.split(',').map(|s| s.parse().unwrap()).collect();
        let g = zone(v[0] as u32).unwrap();
        let (s, e) = (Vec3::new(v[1], v[2], v[3]), Vec3::new(v[4], v[2], v[5]));
        for i in 0..=20 {
            let p = s + (e - s) * (i as f32 / 20.0);
            let hs: Vec<String> = g
                .hits(p.x, p.z)
                .filter(|h| (h.0 - s.y).abs() < 12.0)
                .map(|(h, t)| format!("{h:.2}({:.2})", g.normals[t].y))
                .collect();
            println!("p {:.2},{:.2}: {}", p.x, p.z, hs.join(" "));
        }
        let mut body = Body::NEW;
        let mut pos = s;
        let dir = (e - s).normalize();
        for f in 0..120 {
            pos = g.step(&mut body, pos, pos + dir * RUN_STEP, STEP_TICKS, None);
            println!("f{f} {pos} grounded {} normal {}", body.grounded, body.normal);
        }
    }

    #[test]
    fn walks_off_a_ledge_and_falls() {
        // Off the top of a 3-unit block: the fall goes on without input and ends on the floor.
        let g = step(3.0);
        let mut pos = Vec3::new(3.0, -3.0, 0.0);
        for _ in 0..30 {
            pos = g.walk_player(pos, pos + Vec3::new(-RUN_STEP, 0.0, 0.0), STEP_TICKS, None);
        }
        for _ in 0..30 {
            pos = g.walk_player(pos, pos, STEP_TICKS, None);
        }
        assert!(pos.x < -0.4 && pos.y.abs() < 0.01, "{pos}");
    }

    /// Crawlers' Nest region c_196, where LSB's height is 2.02 under the floor at (57, -25) and the snap from it finds
    /// the level 27 below: a goal there keeps an actor walking on the floor on it, and an actor drawn below comes
    /// back up when the next goal is sent (the gap is over 12).
    #[test]
    fn remote_actor_keeps_its_level() {
        let Some(g) = zone(197) else { return };
        assert!((g.snap(57.0, -25.0, -36.06).unwrap() + 10.61).abs() < 0.1);
        let run = |mut pos: Vec3, mut goal: Vec3, frames: usize| {
            let (mut remain, sent, mut raw) = (61.0, goal.y, pos.y);
            for _ in 0..frames {
                pos = super::super::slide_frame(pos, &mut goal, &mut remain, 1.0, Some(&g), (sent, &mut raw)).0;
            }
            pos
        };
        let walked = run(Vec3::new(55.5, -37.16, -27.5), Vec3::new(57.0, -36.06, -25.0), 120);
        assert!((walked.y + 38.08).abs() < 0.2, "{walked}");
        let back = run(Vec3::new(57.0, -10.61, -25.0), Vec3::new(55.5, -35.86, -27.5), 2);
        assert!((back.y + 37.16).abs() < 0.2, "{back}");
    }

    /// Garlaige Citadel: LSB's navmesh crosses the rim of a hole at (-299.9, 251) at -0.2, over the floor 20 below; an
    /// actor sent there (standing to fight, so no goal follows) stays at the server's height instead of dropping.
    #[test]
    fn remote_actor_stays_out_of_holes() {
        let Some(g) = zone(200) else { return };
        assert!(g.snap(-299.9, 251.0, -0.2).unwrap() > 19.0);
        let (mut goal, mut remain, mut raw) = (Vec3::new(-299.9, -0.2, 251.0), 61.0, 0.0);
        let mut pos = Vec3::new(-297.0, 0.0, 251.0);
        for _ in 0..240 {
            pos = super::super::slide_frame(pos, &mut goal, &mut remain, 1.0, Some(&g), (-0.2, &mut raw)).0;
        }
        assert!((pos.y + 0.2).abs() < 0.3, "{pos}");
    }

    /// Snaps a TSV of points (id, name, x, y, z) in zone FLOOR_ZONE from FLOOR_POINTS, printing the ones whose snap
    /// leaves the given y by more than 1 (by hand: `cargo test --release snap_points -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn snap_points() {
        let (Ok(zone_id), Ok(path)) = (std::env::var("FLOOR_ZONE"), std::env::var("FLOOR_POINTS")) else { return };
        let g = zone(zone_id.parse().unwrap()).unwrap();
        let (mut n, mut off) = (0, 0);
        for line in std::fs::read_to_string(path).unwrap().lines() {
            let f: Vec<&str> = line.split('\t').collect();
            let [x, y, z] = [2, 3, 4].map(|i| f[i].parse::<f32>().unwrap());
            n += 1;
            let s = g.snap(x, z, y);
            if s.is_none_or(|s| (s - y).abs() > 1.0) {
                off += 1;
                println!("{} {} ({x:.1}, {y:.2}, {z:.1}) -> {s:?}, floors {:?}", f[0], f[1], g.floors(x, z));
            }
        }
        println!("{off} of {n} off by more than 1");
    }

    fn zone(id: u32) -> Option<Ground> {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).ok()?;
        let keys =
            crate::dat::zone::Keys::from_ffximain(&std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).ok()?).ok()?;
        Some(Ground::build(
            &crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(id)).ok()?).ok()?,
        ))
    }

    /// Holds the key from `from` towards `to` for `steps` physics steps.
    fn hold(g: &Ground, from: Vec3, to: Vec3, steps: usize) -> Vec3 {
        let dir = Vec3::new(to.x - from.x, 0.0, to.z - from.z).normalize();
        let mut pos = from;
        for _ in 0..steps {
            pos = g.walk_player(pos, pos + dir * RUN_STEP, STEP_TICKS, None);
        }
        pos
    }

    /// A zone's collision as loaded (by hand: `cargo test --release collision_of -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn collision_of() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let keys =
            crate::dat::zone::Keys::from_ffximain(&std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap())
                .unwrap();
        for id in [194u32, 116] {
            let s = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(id)).unwrap()).unwrap();
            let c = s.collision.as_ref();
            println!(
                "zone {id}: file {}, warnings {:?}, collision tris {:?}",
                crate::dat::zone::file_id(id),
                s.warnings,
                c.map(|c| c.tris.len())
            );
            if let Some(c) = c {
                let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                for t in &c.tris {
                    for v in t {
                        lo = lo.min(*v);
                        hi = hi.max(*v);
                    }
                }
                println!("  bounds {lo} .. {hi}");
            }
            let g = Ground::build(&s);
            println!("  snap at the zone-in: {:?}", g.snap(578.9, -637.0, -25.6));
        }
    }

    /// Every zone's collision parses (by hand: `cargo test --release all_zones_collide -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn all_zones_collide() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let keys =
            crate::dat::zone::Keys::from_ffximain(&std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap())
                .unwrap();
        let mut bad = Vec::new();
        for id in 0..300u32 {
            let Ok(file) = index.read(crate::dat::zone::file_id(id)) else { continue };
            let Ok(s) = crate::dat::zone::load_scene(&keys, &file) else { continue };
            if let Some(w) = s.warnings.iter().find(|w| w.starts_with("collision")) {
                bad.push((id, w.clone()));
            }
        }
        println!("collision failures: {bad:?}");
    }

    #[test]
    fn east_ronfaure_river_is_fishable() {
        let Some(g) = zone(101) else { return };
        // Standing in the river (MODLOG "Fishing"): some facings have water 4 ahead; a dry bank point has none.
        let at = |x: f32, z: f32, y0: f32| {
            let y = g.snap(x, z, y0).unwrap_or(y0);
            let pos = Vec3::new(x, y, z);
            (0..16)
                .filter(|k| {
                    let a = *k as f32 * std::f32::consts::TAU / 16.0;
                    g.water_ahead(pos, Vec3::new(a.sin(), 0.0, a.cos()))
                })
                .collect::<Vec<_>>()
        };
        let river = at(458.558, -316.667, -16.5);
        println!("river facings (k x 22.5 deg from +z): {river:?}");
        assert!(!river.is_empty());
        assert_eq!(at(27.69, 53.10, -52.28), Vec::<i32>::new());
    }

    /// Ru'Aun Gardens' zone-in from Ve'Lugannon Palace (145.6, -25.66, 404.5): the road is at -24.0. From a height a
    /// little under it the settle keeps the road (FUN_1017a400 starts 2 above), not the island's underside far below.
    #[test]
    fn ruaun_zone_in_settles_on_the_road() {
        let Some(g) = zone(130) else { return };
        for y in [-25.66, -24.5, -23.0] {
            let got = g.settle(145.574, 404.53, y).unwrap();
            assert!((got + 24.0).abs() < 0.1, "from {y}: {got}");
        }
    }

    #[test]
    fn east_ronfaure_hillsides_block() {
        let Some(g) = zone(101) else { return };
        // South of the San d'Oria gate: 11 units of 49-64 degree hillside rise beyond these spots.
        // Holding the key slides along the foot of the slope (a wall push each frame) but gains no ground uphill.
        for (from, to) in [
            (Vec3::new(27.69, -52.28, 53.10), Vec3::new(30.16, -52.28, 62.79)),
            (Vec3::new(-48.73, -60.21, 102.19), Vec3::new(-44.25, -60.21, 95.55)),
        ] {
            let dir = (to - from).normalize();
            let got = g.walk(from, to, 1.2);
            assert!(from.y - got.y < 0.8 && (got - from).dot(dir) < 1.5, "walk {from} -> {got}");
            // Retail-rate gravity (per 30 fps frame) lets the slide along the foot carry a little further.
            let got = hold(&g, from, to, 150);
            assert!(from.y - got.y < 0.8 && (got - from).dot(dir) < 2.0, "hold {from} -> {got}");
        }
    }

    #[test]
    fn southern_san_doria_stairs_and_ramps() {
        let Some(g) = zone(230) else { return };
        // Stairs: 0.25 risers every 0.5, from -0.25 up to -3.
        let (from, to) = (Vec3::new(-22.0, -0.25, -36.0), Vec3::new(-14.0, -0.25, -36.0));
        let got = g.walk(from, to, 1.2);
        assert!((got.x - to.x).abs() < 0.2 && (got.y + 3.0).abs() < 0.05, "stairs {got}");
        let got = hold(&g, from, to, 48);
        assert!((got.x - to.x).abs() < 0.2 && (got.y + 3.0).abs() < 0.05, "stairs held {got}");
        // A 39 degree ramp, up 3 units and back down.
        let (top, bottom) = (Vec3::new(72.9, 0.0, 58.0), Vec3::new(80.9, 3.0, 58.0));
        let got = g.walk(bottom, top, 1.2);
        assert!((got.x - top.x).abs() < 0.2 && got.y.abs() < 0.1, "ramp up {got}");
        let got = g.walk(top, bottom, 1.2);
        assert!((got.x - bottom.x).abs() < 0.2 && (got.y - 3.0).abs() < 0.1, "ramp down {got}");
    }
}

#[cfg(test)]
mod seam_probe {
    use super::*;
    /// Rolanberry's terrain around Jeuno's gate, top-down in the line's frame (along into Jeuno, side, up): per yalm
    /// the highest drawn piece and its placement, and the collision's top floor. Written to /tmp/rolmap.txt.
    /// Rolanberry's terrain tile meshes (pl_moa*, fo_*) in their own frame: per yalm the top, to /tmp/tile_<name>.txt,
    /// and each tile placement's rotation and scale.
    /// Walks around Jeuno's gate in Rolanberry with the dressing (borders.json `dress`): the funnel's walls hold.
    /// Where a player can walk from in front of Jeuno's gate in Rolanberry with the dressing: a flood over a 1-yalm
    /// grid by real walks between neighbours; each reached cell with its height and the top floor over it, to
    /// /tmp/rolreach.txt.

    /// Lower Jeuno's ground at the gatehouse's mouth with its dressing: no stepping out of the door sideways.
    /// The game's own rule from Rolanberry's side: inside the drawn gatehouse's footprint we walk on Lower Jeuno's
    /// ground (seamless::floor_ground), else Rolanberry's; the door's width at the line is the crossing (stop there).
    /// A flood from the funnel over 0.5-yalm cells; reached cells to /tmp/rolreach2.txt (along side up ground).
    /// Lower Jeuno's low square pieces (platforms like the guidestone's base): name, place, size, each model's texture.
    /// Lower Jeuno's floor at the gatehouse's mouth: the models of b_low01 / gete02 and their textures and uv spans.
    /// The dressed scene's slab: its model's texture name, the texture found, written to /tmp/slabtex.png.
    #[test]
    #[ignore]
    fn slab_texture() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let mut sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(110)).unwrap()).unwrap();
        crate::client::seamless::dress(110, &mut sc);
        let m = sc.meshes.iter().find(|m| m.name == "seam_slab0").unwrap();
        let md = &m.models[0];
        println!("slab tex '{}' verts {} idx {} color {:08x} uv0 {:?}", md.texture, md.vertices.len(), md.indices.len(), md.vertices[0].color, md.vertices[0].uv);
        let t = sc.textures.iter().find(|t| t.name == md.texture).unwrap();
        println!("found {} {}x{} fmt {}", t.name, t.width, t.height, t.format);
        let px = t.rgba();
        std::fs::write("/tmp/slabtex.rgba", px).unwrap();
        println!("rgba {}x{}", t.width, t.height);
        let p = sc.placements.iter().find(|p| p.name == "seam_slab0").unwrap();
        println!("placement id {:x} drawn {}", p.id, p.drawn());
    }

    #[test]
    #[ignore]
    fn jeuno_mouth_textures() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(245)).unwrap()).unwrap();
        for n in ["b_low01", "b_low01a", "gete02", "annai"] {
            let Some(m) = sc.meshes.iter().find(|x| x.name == n) else { continue };
            for (k, md) in m.models.iter().enumerate() {
                let (mut lo, mut hi) = (glam::Vec2::splat(1e9), glam::Vec2::splat(-1e9));
                let (mut pl, mut ph) = (Vec3::splat(1e9), Vec3::splat(-1e9));
                let mut flat = 0;
                for v in &md.vertices { lo = lo.min(v.uv.into()); hi = hi.max(v.uv.into()); pl = pl.min(v.pos.into()); ph = ph.max(v.pos.into()); if v.normal[1] < -0.9 { flat += 1; } }
                println!("{n} model {k} '{}' blend {} verts {} up-facing {} uv {lo}..{hi} pos {pl}..{ph}", md.texture, md.blending, md.vertices.len(), flat);
            }
        }
        for t in &sc.textures { if t.name.contains("yuka") || t.name.contains("ishi") || t.name.contains("stone") || t.name.contains("road") || t.name.contains("floor") { println!("tex '{}' {}x{} fmt {}", t.name, t.width, t.height, t.format); } }
    }

    #[test]
    #[ignore]
    fn jeuno_platforms() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(245)).unwrap()).unwrap();
        let mut seen = std::collections::HashSet::new();
        for (i, p) in sc.placements.iter().enumerate() {
            let Some(m) = sc.meshes.iter().find(|x| x.name == p.name) else { continue };
            let sz = (Vec3::from(m.max) - Vec3::from(m.min)) * Vec3::from(p.scale).abs();
            if sz.y < 3.0 && sz.x > 3.0 && sz.z > 3.0 && sz.x < 30.0 && sz.z < 30.0 {
                let tex: Vec<&str> = m.models.iter().map(|x| x.texture.as_str()).collect();
                if p.name == "annai" && seen.contains("annai") == false {
                    for md in &m.models {
                        println!("annai model {} blend {} verts {} idx {} strip {}", md.texture, md.blending, md.vertices.len(), md.indices.len(), md.strip);
                        for v in &md.vertices { println!("  v {:?} n {:?} uv {:?} c {:08x}", v.pos, v.normal, v.uv, v.color); }
                    }
                    println!("annai rotate {:?} scale {:?}", p.rotate, p.scale);
                }
                if seen.insert(p.name.clone()) || std::env::var("ALL").is_ok() {
                    println!("{i:5} {:14} at {:?} size {:.1},{:.1},{:.1} tex {:?}", p.name, p.translate, sz.x, sz.y, sz.z, tex);
                }
            }
        }
    }

    #[test]
    #[ignore]
    fn rol_gate_reach_both() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let mut r = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(110)).unwrap()).unwrap();
        let mut j = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(245)).unwrap()).unwrap();
        crate::client::seamless::dress(110, &mut r);
        crate::client::seamless::dress(245, &mut j);
        let (gr, gj) = (Ground::build(&r), Ground::build(&j));
        let xf = crate::client::seamless::crossing(Some(110), 245).unwrap();
        let ix = xf.inverse();
        let d = crate::client::seamless::dressings()[0].clone();
        let o = Vec3::from(d.origin);
        let dd = Vec3::from(d.along).normalize();
        let sv = Vec3::new(-dd.z, 0.0, dd.x);
        let frame = |p: Vec3| ((p - o).dot(dd), (p - o).dot(sv));
        let step = |from: Vec3, to: Vec3| -> Vec3 {
            if crate::client::seamless::in_footprint(Some(110), from) {
                let (a, b) = (xf.transform_point3(from), xf.transform_point3(to));
                let p = crate::client::seamless::onto_floor(&gj, gj.walk_player(a, b, STEP_TICKS, None));
                ix.transform_point3(p)
            } else {
                gr.walk_player(from, to, STEP_TICKS, None)
            }
        };
        let h = 0.5f32;
        let mut seen: HashMap<(i32, i32), Vec3> = HashMap::new();
        let st = d.point(-30.0, 0.0, 0.0);
        let st = Vec3::new(st.x, gr.settle(st.x, st.z, st.y - 3.0).unwrap(), st.z);
        let key = |p: Vec3| { let (a, s) = frame(p); ((a / h).round() as i32, (s / h).round() as i32) };
        let mut q = std::collections::VecDeque::new();
        let mut parent: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
        seen.insert(key(st), st);
        q.push_back(st);
        let mut n = 0;
        while let Some(p) = q.pop_front() {
            n += 1;
            if n > 400000 { break; }
            let (a, s) = frame(p);
            if a >= -0.5 && s.abs() <= 7.0 { continue; } // the crossing
            for (da, ds) in [(h, 0.0), (-h, 0.0), (0.0, h), (0.0, -h)] {
                let (na, ns) = (((a + da) / h).round() * h, ((s + ds) / h).round() * h);
                if na < -140.0 || na > 100.0 || ns.abs() > 100.0 { continue; }
                let k = ((na / h).round() as i32, (ns / h).round() as i32);
                if seen.contains_key(&k) { continue; }
                let t = d.point(na, ns, 0.0);
                let mut c = p;
                for i in 1..=4 {
                    let u = p + (Vec3::new(t.x, p.y, t.z) - p) * (i as f32 / 4.0);
                    c = step(c, Vec3::new(u.x, c.y, u.z));
                }
                let (ca, cs) = frame(c);
                if (ca - na).abs() < 0.2 && (cs - ns).abs() < 0.2 {
                    seen.insert(k, c);
                    parent.insert(k, key(p));
                    q.push_back(c);
                }
            }
        }
        let mut out = String::new();
        for p in seen.values() {
            let (a, s) = frame(*p);
            out += &format!("{a:.1} {s:.1} {:.2} {}\n", o.y - p.y, crate::client::seamless::in_footprint(Some(110), *p) as u8);
        }
        std::fs::write("/tmp/rolreach2.txt", out).unwrap();
        let beside: Vec<_> = seen.values().map(|p| frame(*p)).filter(|(a, s)| *a > -8.0 && s.abs() > 7.0).collect();
        println!("reached {}, beside the gatehouse {}", seen.len(), beside.len());
        for (a, s) in beside.iter().take(5) { println!("  {a:.1} {s:.1}"); }
        // The path to the first cell beside it, from the funnel, by the cells' keys.
        if let Some(&(a, s)) = beside.iter().min_by(|x, y| (x.0 - 0.0).abs().total_cmp(&(y.0 - 0.0).abs())) {
            let mut k = ((a / h).round() as i32, (s / h).round() as i32);
            let mut path = vec![k];
            while let Some(&pk) = parent.get(&k) { path.push(pk); k = pk; if path.len() > 200000 { break; } }
            path.reverse();
            let pts: Vec<String> = path.iter().map(|(x, y)| format!("({:.1},{:.1}{})", *x as f32 * h, *y as f32 * h, if crate::client::seamless::in_footprint(Some(110), seen[&(*x, *y)]) { "F" } else { "" })).collect();
            println!("path: {}", pts.iter().step_by(6).cloned().collect::<Vec<_>>().join(" "));
        }
    }

    #[test]
    #[ignore]
    fn jeuno_mouth_walls() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let mut sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(245)).unwrap()).unwrap();
        if std::env::var("NODRESS").is_err() {
            crate::client::seamless::dress(245, &mut sc);
        }
        let g = Ground::build(&sc);
        let d = crate::client::seamless::dressings().iter().find(|d| d.zone == 245).unwrap().clone();
        let walk = |pts: &[(f32, f32)]| {
            let p0 = d.point(pts[0].0, pts[0].1, 0.0);
            let mut p = Vec3::new(p0.x, g.settle(p0.x, p0.z, p0.y - 3.0).unwrap_or(p0.y), p0.z);
            for &(a1, s1) in &pts[1..] {
                let to = d.point(a1, s1, 0.0);
                for _ in 0..400 {
                    let dir = Vec3::new(to.x - p.x, 0.0, to.z - p.z);
                    if dir.length() < 0.3 { break; }
                    let next = p + dir.normalize() * 0.25;
                    let q = g.walk_player(p, next, STEP_TICKS, None);
                    if (q - p).length() < 0.01 { break; }
                    p = q;
                }
            }
            let o = p - Vec3::from(d.origin);
            let dd = Vec3::from(d.along).normalize();
            println!("{pts:?}: ended at along {:.1} side {:.1} up {:.1}", o.dot(dd), o.dot(Vec3::new(-dd.z, 0.0, dd.x)), -o.y);
        };
        walk(&[(0.0, 0.0), (-8.7, 0.0), (-8.7, 14.0), (5.0, 14.0)]);
        walk(&[(0.0, 0.0), (-8.7, 0.0), (-8.7, -14.0), (5.0, -14.0)]);
        walk(&[(0.0, 0.0), (-7.6, 0.0), (-7.6, 14.0), (5.0, 14.0)]);
        walk(&[(0.0, 0.0), (-7.6, 0.0), (-7.6, -14.0), (5.0, -14.0)]);
        walk(&[(0.0, 0.0), (-12.0, 0.0)]);
        walk(&[(0.0, 0.0), (-8.7, 5.0), (-8.7, 8.0), (-4.0, 8.0)]);
        walk(&[(0.0, 0.0), (-8.5, 7.5), (-8.0, 7.5), (-4.0, 7.5)]);
        walk(&[(0.0, 0.0), (-8.5, -7.5), (-8.0, -7.5), (-4.0, -7.5)]);
    }

    #[test]
    #[ignore]
    fn rol_gate_reach() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let mut sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(110)).unwrap()).unwrap();
        if std::env::var("NODRESS").is_err() {
            crate::client::seamless::dress(110, &mut sc);
        }
        let g = Ground::build(&sc);
        let d = crate::client::seamless::dressings()[0].clone();
        let o = Vec3::from(d.origin);
        let dd = Vec3::from(d.along).normalize();
        let sv = Vec3::new(-dd.z, 0.0, dd.x);
        let (a0, a1, s0, s1) = (-140i32, 100i32, -100i32, 100i32);
        let mut seen: HashMap<(i32, i32), f32> = HashMap::new();
        let start = d.point(-30.0, 0.0, 0.0);
        let y = g.settle(start.x, start.z, start.y - 3.0).unwrap();
        let mut q = std::collections::VecDeque::new();
        seen.insert((-30, 0), y);
        q.push_back((-30i32, 0i32, y));
        while let Some((a, s, y)) = q.pop_front() {
            for (da, ds) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (na, ns) = (a + da, s + ds);
                if na < a0 || na > a1 || ns < s0 || ns > s1 || seen.contains_key(&(na, ns)) {
                    continue;
                }
                // Through the door is Jeuno's tunnel (its own ground, then the crossing): not this flood's.
                if na >= -8 && ns.abs() <= 14 {
                    continue;
                }
                let from = d.point(a as f32, s as f32, 0.0);
                let mut p = Vec3::new(from.x, y, from.z);
                let to = d.point(na as f32, ns as f32, 0.0);
                for k in 1..=4 {
                    let t = from + (to - from) * (k as f32 / 4.0);
                    p = g.walk_player(p, Vec3::new(t.x, p.y, t.z), STEP_TICKS, None);
                }
                let w = p - o;
                if (w.dot(dd) - na as f32).abs() < 0.3 && (w.dot(sv) - ns as f32).abs() < 0.3 {
                    seen.insert((na, ns), p.y);
                    q.push_back((na, ns, p.y));
                }
            }
        }
        let mut out = String::new();
        for ((a, s), y) in &seen {
            let p = d.point(*a as f32, *s as f32, 0.0);
            let top = g.floors(p.x, p.z).into_iter().fold(f32::MAX, f32::min);
            out += &format!("{a} {s} {:.2} {:.2}\n", o.y - y, o.y - top);
        }
        std::fs::write("/tmp/rolreach.txt", out).unwrap();
        println!("reached {}", seen.len());
    }

    #[test]
    #[ignore]
    fn rol_gate_walls() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let mut sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(110)).unwrap()).unwrap();
        crate::client::seamless::dress(110, &mut sc);
        let g = Ground::build(&sc);
        let d = &crate::client::seamless::dressings()[0];
        let walk = |a0: f32, s0: f32, a1: f32, s1: f32| {
            let p0 = d.point(a0, s0, 0.0);
            let mut p = Vec3::new(p0.x, g.settle(p0.x, p0.z, p0.y - 3.0).unwrap_or(p0.y), p0.z);
            let to = d.point(a1, s1, 0.0);
            for _ in 0..400 {
                let dir = Vec3::new(to.x - p.x, 0.0, to.z - p.z);
                if dir.length() < 0.3 {
                    break;
                }
                let next = p + dir.normalize() * 0.25;
                p = g.walk_player(p, next, STEP_TICKS, None);
            }
            let o = p - Vec3::from(d.origin);
            let dd = Vec3::from(d.along).normalize();
            println!(
                "({a0},{s0}) -> ({a1},{s1}): ended at along {:.1} side {:.1} up {:.1}",
                o.dot(dd),
                o.dot(Vec3::new(-dd.z, 0.0, dd.x)),
                -o.y
            );
        };
        walk(-20.0, 0.0, -20.0, 50.0);
        walk(-20.0, 0.0, -20.0, -50.0);
        walk(-12.0, 9.0, 10.0, 20.0);
        walk(-12.0, -9.0, 10.0, -20.0);
        walk(-15.0, 10.0, 5.0, 10.0);
        walk(-15.0, -10.0, 5.0, -10.0);
        walk(-35.0, 20.0, -35.0, 60.0);
        walk(-35.0, -20.0, -35.0, -60.0);
        walk(-40.0, 0.0, -9.0, 0.0);
        walk(-20.0, 5.0, -9.0, 5.0);
    }

    #[test]
    #[ignore]
    fn rol_tiles() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(110)).unwrap()).unwrap();
        for i in [
            500usize, 590, 591, 592, 593, 678, 680, 701, 702, 705, 707, 708, 709, 711, 714, 715, 716, 720, 721, 722,
            723, 724, 802,
        ] {
            let p = &sc.placements[i];
            println!("{i} {} t {:?} r {:?} s {:?} lod {:?}", p.name, p.translate, p.rotate, p.scale, p.lod);
        }
        let mut names: Vec<&str> = sc
            .meshes
            .iter()
            .map(|m| m.name.as_str())
            .filter(|n| n.starts_with("pl_moa") || n.starts_with("fo_sla") || n.starts_with("pl_mo"))
            .collect();
        names.sort();
        names.dedup();
        for n in names {
            let mesh = sc.meshes.iter().find(|x| x.name == n).unwrap();
            println!("mesh {n} min {:?} max {:?} models {}", mesh.min, mesh.max, mesh.models.len());
            let (x0, z0) = (mesh.min[0].floor() as i32, mesh.min[2].floor() as i32);
            let (w, h) = ((mesh.max[0].ceil() as i32 - x0 + 1) as usize, (mesh.max[2].ceil() as i32 - z0 + 1) as usize);
            let mut top = vec![f32::MIN; w * h];
            for md in &mesh.models {
                for t in crate::client::furniture::model_tris_pub(md) {
                    let lo = t[0].min(t[1]).min(t[2]);
                    let hi = t[0].max(t[1]).max(t[2]);
                    for zz in lo.z.floor() as i32..=hi.z.ceil() as i32 {
                        for xx in lo.x.floor() as i32..=hi.x.ceil() as i32 {
                            let (px, pz) = (xx as f32, zz as f32);
                            let (ax, az, bx, bz, cx, cz) = (t[0].x, t[0].z, t[1].x, t[1].z, t[2].x, t[2].z);
                            let den = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz);
                            if den.abs() < 1e-6 {
                                continue;
                            }
                            let u = ((bz - cz) * (px - cx) + (cx - bx) * (pz - cz)) / den;
                            let v = ((cz - az) * (px - cx) + (ax - cx) * (pz - cz)) / den;
                            if u < -1e-4 || v < -1e-4 || u + v > 1.0001 {
                                continue;
                            }
                            let y = -(u * t[0].y + v * t[1].y + (1.0 - u - v) * t[2].y);
                            let (ix, iz) = ((xx - x0) as usize, (zz - z0) as usize);
                            if ix < w && iz < h && y > top[iz * w + ix] {
                                top[iz * w + ix] = y;
                            }
                        }
                    }
                }
            }
            let mut out = format!("{x0} {z0} {w} {h}\n");
            for v in top {
                out += &format!("{v:.2}\n");
            }
            std::fs::write(format!("/tmp/tile_{n}.txt"), out).unwrap();
        }
    }

    /// Windurst Woods (241) vs East Sarutabaruta (116) across their line: floor heights and wall sides along x.
    #[test]
    #[ignore]
    fn woods_saruta_profile() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let load = |z: u32| {
            Ground::build(&crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(z)).unwrap()).unwrap())
        };
        let (w, s) = (load(241), load(116));
        let off = Vec3::new(-254.818, 0.0, -480.037);
        let wl = Vec3::new(126.748, -9.457, -39.977);
        println!(" along   woods_y   saruta_y   diff   | woods walls z-/z+   saruta walls z-/z+");
        let walls = |g: &Ground, x: f32, z0: f32, y: f32| {
            // first z either side where the floor is gone or jumps by more than 1.5 (a wall)
            let mut lo = f32::NAN;
            let mut hi = f32::NAN;
            for k in 1..60 {
                let d = k as f32 * 0.25;
                let a = g.nearest(x, z0 - d, y, 1.5);
                if lo.is_nan() && a.is_none() { lo = -d; }
                let b = g.nearest(x, z0 + d, y, 1.5);
                if hi.is_nan() && b.is_none() { hi = d; }
            }
            (lo, hi)
        };
        for k in (-24..=24).step_by(4) {
            let a = k as f32;
            let pw = Vec3::new(wl.x + a, -12.5, wl.z);
            let ps = pw + off + Vec3::new(0.0, 1.0, 0.0);
            let up = |g: &Ground, p: Vec3| g.cam_ray(p, p + Vec3::new(0.0, -40.0, 0.0)).map_or(f32::NAN, |h| p.y - h.y);
            let side = |g: &Ground, p: Vec3, s: f32| g.cam_ray(p, p + Vec3::new(0.0, 0.0, s * 20.0)).map_or(f32::NAN, |h| h.z - p.z);
            println!(
                "ceil along {a:5.1}: woods {:6.2} saruta {:6.2}  side woods {:6.2}/{:6.2} saruta {:6.2}/{:6.2}",
                up(&w, pw), up(&s, ps), side(&w, pw, -1.0), side(&w, pw, 1.0), side(&s, ps, -1.0), side(&s, ps, 1.0)
            );
        }
        for k in -30..=30 {
            let a = k as f32;
            let pw = wl + Vec3::new(a, 0.0, 0.0);
            let ps = pw + off;
            let yw = w.nearest(pw.x, pw.z, wl.y + 5.0, 3.0);
            let ys = s.nearest(ps.x, ps.z, -7.903 + 5.0, 3.0);
            let (wa, wb) = yw.map_or((f32::NAN, f32::NAN), |y| walls(&w, pw.x, pw.z, y));
            let (sa, sb) = ys.map_or((f32::NAN, f32::NAN), |y| walls(&s, ps.x, ps.z, y));
            println!(
                "{a:6.1} {:9.3} {:9.3} {:7.3} | {wa:6.2} {wb:6.2}   {sa:6.2} {sb:6.2}",
                yw.unwrap_or(f32::NAN),
                ys.unwrap_or(f32::NAN),
                ys.zip(yw).map_or(f32::NAN, |(a, b)| a - b)
            );
        }
    }

    /// The zone lines of zones PROBE_ZONES (comma list): name, centre, rotation, scale (by hand).
    #[test]
    #[ignore]
    fn zone_line_list() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let zones = std::env::var("PROBE_ZONES").unwrap_or_else(|_| "241,116".into());
        for z in zones.split(',').filter_map(|z| z.trim().parse::<u32>().ok()) {
            let sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(z)).unwrap()).unwrap();
            for r in sc.regions.iter().filter(|r| r.name.starts_with('z')) {
                println!(
                    "zone {z} {} pos {:.3},{:.3},{:.3} rot {:.4},{:.4},{:.4} scale {:.2},{:.2},{:.2}",
                    r.name, r.pos[0], r.pos[1], r.pos[2], r.rot[0], r.rot[1], r.rot[2], r.scale[0], r.scale[1], r.scale[2]
                );
            }
        }
    }

    #[test]
    #[ignore]
    fn rol_gate_map() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let mut sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(110)).unwrap()).unwrap();
        if std::env::var("DRESS").is_ok() {
            crate::client::seamless::dress(110, &mut sc);
        }
        let g = Ground::build(&sc);
        let xf = crate::client::seamless::crossing(Some(110), 245).unwrap().inverse();
        let line = xf.transform_point3(Vec3::new(-123.0, 0.0, -200.5));
        let d = xf.transform_vector3(Vec3::new(0.5, 0.0, 0.866));
        let s = Vec3::new(-d.z, 0.0, d.x);
        let (a0, a1, s0, s1) = (-140i32, 100i32, -100i32, 100i32);
        let (w, h) = ((s1 - s0 + 1) as usize, (a1 - a0 + 1) as usize);
        let mut top = vec![f32::MIN; w * h];
        let mut id = vec![u32::MAX; w * h];
        for (i, p) in sc.placements.iter().enumerate() {
            if !p.drawn() {
                continue;
            }
            let Some(mesh) = sc.meshes.iter().find(|x| x.name == p.name) else { continue };
            if (Vec3::from(mesh.max) - Vec3::from(mesh.min)).max_element() * p.scale[0].abs().max(p.scale[2].abs())
                < 15.0
            {
                continue;
            }
            let m = glam::Mat4::from_cols_array_2d(&p.matrix());
            for md in &mesh.models {
                for t in crate::client::furniture::model_tris_pub(md) {
                    let l = t.map(|v| {
                        let w = m.transform_point3(v) - line;
                        Vec3::new(w.dot(s), -w.y, w.dot(d))
                    });
                    let lo = l[0].min(l[1]).min(l[2]);
                    let hi = l[0].max(l[1]).max(l[2]);
                    for sa in (lo.z.floor() as i32).max(a0)..=(hi.z.ceil() as i32).min(a1) {
                        for ss in (lo.x.floor() as i32).max(s0)..=(hi.x.ceil() as i32).min(s1) {
                            let (px, pz) = (ss as f32, sa as f32);
                            let (x0, z0, x1, z1, x2, z2) = (l[0].x, l[0].z, l[1].x, l[1].z, l[2].x, l[2].z);
                            let den = (z1 - z2) * (x0 - x2) + (x2 - x1) * (z0 - z2);
                            if den.abs() < 1e-6 {
                                continue;
                            }
                            let u = ((z1 - z2) * (px - x2) + (x2 - x1) * (pz - z2)) / den;
                            let v = ((z2 - z0) * (px - x2) + (x0 - x2) * (pz - z2)) / den;
                            if u < -1e-4 || v < -1e-4 || u + v > 1.0001 {
                                continue;
                            }
                            let y = u * l[0].y + v * l[1].y + (1.0 - u - v) * l[2].y;
                            let k = (sa - a0) as usize * w + (ss - s0) as usize;
                            if y > top[k] {
                                top[k] = y;
                                id[k] = i as u32;
                            }
                        }
                    }
                }
            }
        }
        let mut out = String::new();
        for sa in a0..=a1 {
            for ss in s0..=s1 {
                let k = (sa - a0) as usize * w + (ss - s0) as usize;
                let p = line + d * sa as f32 + s * ss as f32;
                let c = g.floors(p.x, p.z).into_iter().fold(f32::MAX, f32::min);
                out += &format!(
                    "{sa} {ss} {:.2} {} {:.2}\n",
                    top[k],
                    id[k] as i64,
                    if c == f32::MAX { -999.0 } else { -c + line.y }
                );
            }
        }
        std::fs::write("/tmp/rolmap.txt", out).unwrap();
        println!("line {line} d {d}");
    }

    #[test]
    #[ignore]
    fn jeuno_gate_pieces() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        for zone in [245u16, 110] {
            let sc = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(zone as u32)).unwrap()).unwrap();
            let (line, d) = if zone == 245 {
                (Vec3::new(-123.0, 0.0, -200.5), Vec3::new(0.5, 0.0, 0.866))
            } else {
                // Rolanberry's line, by the border transform's inverse of Jeuno's.
                let xf = crate::client::seamless::crossing(Some(110), 245).unwrap().inverse();
                (xf.transform_point3(Vec3::new(-123.0, 0.0, -200.5)), xf.transform_vector3(Vec3::new(0.5, 0.0, 0.866)))
            };
            let s = Vec3::new(-d.z, 0.0, d.x);
            println!("zone {zone}: line {line} in {d}");
            for (i, p) in sc.placements.iter().enumerate() {
                let m = glam::Mat4::from_cols_array_2d(&p.matrix());
                let Some(mesh) = sc.meshes.iter().find(|x| x.name == p.name) else { continue };
                let (lo, hi) = (Vec3::from(mesh.min), Vec3::from(mesh.max));
                let mut amin = Vec3::splat(f32::MAX);
                let mut amax = Vec3::splat(f32::MIN);
                for k in 0..8 {
                    let c = Vec3::new(if k & 1 != 0 { hi.x } else { lo.x }, if k & 2 != 0 { hi.y } else { lo.y }, if k & 4 != 0 { hi.z } else { lo.z });
                    let w = m.transform_point3(c) - line;
                    let l = Vec3::new(w.dot(d), -w.y, w.dot(s));
                    amin = amin.min(l);
                    amax = amax.max(l);
                }
                if zone == 245 && std::env::var("PROBE_SLIVER").is_ok() {
                    if amin.x < -7.0 && amax.x > -12.0 && amax.z.abs().max(amin.z.abs()) > 10.0 && amin.z.abs().min(amax.z.abs()).min(if amin.z < 0.0 && amax.z > 0.0 { 0.0 } else { 99.0 }) < 17.0 && amin.y < 2.0 && amax.y > -2.0 {
                        println!("{i:5} {:16} along {:7.1}..{:7.1} side {:7.1}..{:7.1} up {:6.1}..{:6.1}", p.name, amin.x, amax.x, amin.z, amax.z, amin.y, amax.y);
                    }
                    continue;
                }
                if zone == 245 && std::env::var("PROBE_PAST").is_ok() {
                    if amin.x < -9.0 && (amax - amin).max_element() > 8.0 {
                        println!("{i:5} {:16} along {:7.1}..{:7.1} side {:7.1}..{:7.1} up {:6.1}..{:6.1}", p.name, amin.x, amax.x, amin.z, amax.z, amin.y, amax.y);
                    }
                    continue;
                }
                let far = std::env::var("PROBE_FAR").is_ok();
                if far {
                    if zone != 110 || amax.x < 10.0 || amin.x > 700.0 || amax.z < -300.0 || amin.z > 300.0 || (amax - amin).max_element() < 15.0 || p.name.starts_with("pl_") {
                        continue;
                    }
                } else if amax.x < -100.0
                    || amin.x > 140.0
                    || amax.z < -100.0
                    || amin.z > 100.0
                    || (zone == 110 && !((amax.y - amin.y) > 10.0 && (amax.x - amin.x) < 8.0))
                {
                    continue;
                }
                println!("{i:5} {:16} along {:7.1}..{:7.1} side {:7.1}..{:7.1} up {:6.1}..{:6.1}", p.name, amin.x, amax.x, amin.z, amax.z, amin.y, amax.y);
            }
        }
    }

    #[test]
    #[ignore]
    fn jeuno_gate_heights() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let j = Ground::build(&crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(245)).unwrap()).unwrap());
        let line = Vec3::new(-123.0, 0.0, -200.5);
        let d = Vec3::new(0.5, 0.0, 0.866); // into Jeuno
        let s = Vec3::new(-0.866, 0.0, 0.5);
        print!("along\\side");
        for k in -14..=14 { print!("{:>4}", k * 2); }
        println!();
        for a in (-40..=10).rev().step_by(2) {
            print!("{a:>10}");
            for k in -14..=14 {
                let p = line + d * a as f32 + s * (k * 2) as f32;
                let top = j.cam_ray_drawn_pub(Vec3::new(p.x, -60.0, p.z), Vec3::new(p.x, 60.0, p.z)).map(|h| h.y);
                match top { Some(y) => print!("{:>4.0}", -y), None => print!("   ."), }
            }
            println!();
        }
    }
}

/// Seamless border auto-fit (ours, 2026-12-16): for each pair of zone lines in SEAM_PAIRS (a file of lines
/// "zoneA tagA zoneB tagB"), find the transform A -> B (b = rotY(yaw) * a + offset, x' = x cos - z sin,
/// z' = x sin + z cos) two ways: from the line boxes (yaw from their rotations, offset from their centres) and by
/// votes of meshes placed near both lines (same name, same relative turn); then score each on the ground: A's floor
/// on a grid within 40 of its line, carried into B, against B's floor there. Prints one block per pair and a TSV
/// row to SEAM_FIT_OUT (default /tmp/seam_fit.tsv). `cargo test --release seam_fit -- --ignored --nocapture`.
#[cfg(test)]
mod seam_fit {
    use super::*;
    use std::collections::HashMap;

    struct Side {
        scene: crate::dat::zone::ZoneScene,
        ground: Ground,
    }

    fn rot(yaw: f32, p: Vec3) -> Vec3 {
        let (s, c) = yaw.sin_cos();
        Vec3::new(p.x * c - p.z * s, p.y, p.x * s + p.z * c)
    }

    fn wrap(a: f32) -> f32 {
        let t = std::f32::consts::TAU;
        let mut a = a.rem_euclid(t);
        if a > std::f32::consts::PI {
            a -= t;
        }
        a
    }

    /// The top walkable floor under (x, z) within 60 of y0 (Y down: smaller is higher).
    fn floor(g: &Ground, x: f32, z: f32, y0: f32) -> Option<f32> {
        let from = Vec3::new(x, y0 - 30.0, z);
        let to = Vec3::new(x, y0 + 40.0, z);
        g.cam_ray_drawn_pub(from, to).map(|h| h.y)
    }

    /// Agreement of a transform inside the passage: A's floor on a band 30 either side of its line and its box's
    /// width, carried into B, and the walls either side (horizontal rays 1.5 over the floor).
    /// (floor samples, median |dy - mean|, share within 0.3, mean dy, wall samples, median wall miss).
    fn band_score(a: &Side, b: &Side, ra: &crate::dat::zone::Region, along: Vec3, yaw: f32, off: Vec3) -> (usize, f32, f32, f32, usize, f32) {
        let ca = Vec3::from(ra.pos);
        let side = Vec3::new(-along.z, 0.0, along.x);
        let hw = (ra.scale[2] * 0.5).clamp(3.0, 12.0);
        let mut d = Vec::new();
        let mut w = Vec::new();
        for i in -30..=30 {
            let base = ca + along * i as f32;
            let mut s = -hw;
            while s <= hw + 1e-3 {
                let p = base + side * s;
                if let Some(ya) = floor(&a.ground, p.x, p.z, ca.y) {
                    let pb = rot(yaw, Vec3::new(p.x, ya, p.z)) + off;
                    if let Some(yb) = floor(&b.ground, pb.x, pb.z, pb.y) {
                        d.push(yb - pb.y);
                    }
                }
                s += 1.0;
            }
            if let Some(ya) = floor(&a.ground, base.x, base.z, ca.y) {
                let o = Vec3::new(base.x, ya - 1.5, base.z);
                for dir in [side, -side] {
                    let ha = a.ground.cam_ray_drawn_pub(o, o + dir * 25.0).map(|h| (h - o).length());
                    let ob = rot(yaw, o) + off;
                    let hb = b.ground.cam_ray_drawn_pub(ob, ob + rot(yaw, dir) * 25.0).map(|h| (h - ob).length());
                    if let (Some(x), Some(y)) = (ha, hb) {
                        w.push((x - y).abs());
                    }
                }
            }
        }
        let med = |v: &mut Vec<f32>| {
            if v.is_empty() {
                return f32::NAN;
            }
            v.sort_by(|p, q| p.partial_cmp(q).unwrap());
            v[v.len() / 2]
        };
        let wn = w.len();
        let wm = med(&mut w);
        if d.is_empty() {
            return (0, f32::NAN, 0.0, f32::NAN, wn, wm);
        }
        let mut sorted = d.clone();
        let mean = med(&mut sorted);
        let mut ad: Vec<f32> = d.iter().map(|v| (v - mean).abs()).collect();
        let within = ad.iter().filter(|v| **v < 0.3).count() as f32 / ad.len() as f32;
        (d.len(), med(&mut ad), within, mean, wn, wm)
    }

    /// One number to rank fits by: floor share within 0.3, less the wall miss (capped), needing samples.
    fn rank(sc: &(usize, f32, f32, f32, usize, f32)) -> f32 {
        if sc.0 < 20 {
            return -10.0;
        }
        let wall = if sc.5.is_nan() { 1.0 } else { (sc.5 / 3.0).min(1.0) };
        sc.2 - 0.5 * wall
    }

    /// Mesh votes: same-name placements within `r` of each line; each A/B pair proposes a yaw (both sign
    /// conventions) and offset; the biggest cluster wins. (votes, yaw, offset, names in it).
    #[allow(dead_code)]
    fn mesh_votes(a: &Side, b: &Side, ca: Vec3, cb: Vec3, r: f32) -> Vec<(usize, f32, Vec3, Vec<String>)> {
        let near = |s: &Side, c: Vec3| -> HashMap<String, Vec<(Vec3, f32)>> {
            let mut m: HashMap<String, Vec<(Vec3, f32)>> = HashMap::new();
            for p in &s.scene.placements {
                let t = Vec3::from(p.translate);
                if glam::Vec2::new(t.x - c.x, t.z - c.z).length() <= r {
                    m.entry(p.name.clone()).or_default().push((t, p.rotate[1]));
                }
            }
            m
        };
        let (na, nb) = (near(a, ca), near(b, cb));
        let mut cands: Vec<(f32, Vec3, String)> = Vec::new();
        for (name, pa) in &na {
            let Some(pb) = nb.get(name) else { continue };
            if pa.len() * pb.len() > 400 {
                continue; // tiles everywhere: no information
            }
            for (ta, ra) in pa {
                for (tb, rb) in pb {
                    for yaw in [wrap(rb - ra), wrap(ra - rb)] {
                        cands.push((yaw, *tb - rot(yaw, *ta), name.clone()));
                    }
                }
            }
        }
        // cluster: yaw within 0.02, offset within 0.75
        let mut out: Vec<(usize, f32, Vec3, Vec<String>)> = Vec::new();
        for (yaw, off, _) in &cands {
            let members: Vec<&(f32, Vec3, String)> = cands
                .iter()
                .filter(|(y2, o2, _)| wrap(y2 - yaw).abs() < 0.02 && (*o2 - *off).length() < 0.75)
                .collect();
            let mut names: Vec<String> = members.iter().map(|m| m.2.clone()).collect();
            names.sort();
            names.dedup();
            if out.iter().any(|(_, y, o, _)| wrap(y - yaw).abs() < 0.02 && (*o - *off).length() < 0.75) {
                continue;
            }
            out.push((members.len(), *yaw, *off, names));
        }
        out.sort_by(|p, q| q.0.cmp(&p.0).then(q.3.len().cmp(&p.3.len())));
        out.truncate(3);
        out
    }

    /// The DAT paths of zones SEAM_ZONES (comma list), relative to the game folder, one per line to /tmp/zone_dats.txt.
    #[test]
    #[ignore]
    fn zone_dat_paths() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let mut out = String::new();
        for z in std::env::var("SEAM_ZONES").unwrap().split(',').filter_map(|z| z.trim().parse::<u32>().ok()) {
            if let Some(p) = index.path(crate::dat::zone::file_id(z)) {
                let rel = p.strip_prefix(index.game_dir()).unwrap_or(&p).to_string_lossy().replace('/', "\\");
                out += &format!("{z}\t{rel}\n");
            }
        }
        std::fs::write("/tmp/zone_dats.txt", out).unwrap();
    }

    /// PROBE="zone,x,z;...": the collision heights under each point and on a 5-yalm grid around it.
    #[test]
    #[ignore]
    fn floor_probe() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        for p in std::env::var("PROBE").unwrap().split(';') {
            let v: Vec<f32> = p.split(',').map(|x| x.trim().parse().unwrap()).collect();
            let file = index.read(crate::dat::zone::file_id(v[0] as u32)).unwrap();
            let scene = crate::dat::zone::load_scene(&keys, &file).unwrap();
            let g = Ground::build(&scene);
            println!("zone {} at {},{}:", v[0], v[1], v[2]);
            for dz in [-10.0f32, -5.0, 0.0, 5.0, 10.0] {
                let row: Vec<String> = [-10.0f32, -5.0, 0.0, 5.0, 10.0]
                    .iter()
                    .map(|dx| {
                        let h: Vec<String> = g.hits(v[1] + dx, v[2] + dz).map(|h| format!("{:.1}", h.0)).collect();
                        if h.is_empty() { "-".into() } else { h.join("/") }
                    })
                    .collect();
                println!("  dz {dz:+}: {}", row.join(" | "));
            }
        }
    }

    #[test]
    #[ignore]
    fn seam_fit() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let mut cache: HashMap<u32, Option<std::rc::Rc<Side>>> = HashMap::new();
        let mut load = |z: u32| -> Option<std::rc::Rc<Side>> {
            cache
                .entry(z)
                .or_insert_with(|| {
                    let file = index.read(crate::dat::zone::file_id(z)).ok()?;
                    let scene = crate::dat::zone::load_scene(&keys, &file).ok()?;
                    let ground = Ground::build(&scene);
                    Some(std::rc::Rc::new(Side { scene, ground }))
                })
                .clone()
        };
        let path = std::env::var("SEAM_PAIRS").unwrap_or_else(|_| "/tmp/seam_pairs.txt".into());
        let out_path = std::env::var("SEAM_FIT_OUT").unwrap_or_else(|_| "/tmp/seam_fit.tsv".into());
        let mut tsv = String::from(
            "a\ttag_a\tb\ttag_b\tverdict\tyaw\tline_offset\tfloors\tfloor_med\tfloor_in\twall_med\tshift\tshift_offset\tshift_floors\tshift_in\tshift_wall\twidth_a\twidth_b\tnames\tcentre_a\tcentre_b\ta_out\tb_in\tface\tface_q\n",
        );
        for l in std::fs::read_to_string(&path).unwrap().lines() {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() < 6 || l.starts_with('#') {
                continue;
            }
            let (za, ta, zb, tb) = (f[0].parse::<u32>().unwrap(), f[1], f[2].parse::<u32>().unwrap(), f[3]);
            let (Some(a), Some(b)) = (load(za), load(zb)) else {
                println!("\n{za} {ta} <-> {zb} {tb}: zone files not readable here");
                tsv += &format!("{za}\t{ta}\t{zb}\t{tb}\tNO-DATA\n");
                continue;
            };
            let ra = a.scene.regions.iter().find(|r| r.name.get(..4) == Some(ta));
            let rb = b.scene.regions.iter().find(|r| r.name.get(..4) == Some(tb));
            let (Some(ra), Some(rb)) = (ra, rb) else {
                println!("{za} {ta} <-> {zb} {tb}: line box missing");
                continue;
            };
            let (ca, cb) = (Vec3::from(ra.pos), Vec3::from(rb.pos));
            // Walk directions from the arrival points: into A at A's line (from B), into B at B's line (from A).
            let v3 = |s: &str| {
                let v: Vec<f32> = s.split(',').map(|x| x.parse().unwrap()).collect();
                Vec3::new(v[0], v[1], v[2])
            };
            let (at_a, at_b) = (v3(f[4]), v3(f[5]));
            let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z).normalize_or_zero();
            // The line's plane from its box (the thin axis), its sign from the arrival point: the arrival points sit off
            // to the side often enough to turn the estimate by 0.1-0.4 (East / West Sarutabaruta).
            let box_normal = |r: &crate::dat::zone::Region, hint: Vec3| -> Vec3 {
                let (sn, cs) = r.rot[1].sin_cos();
                let (lx, lz) = (Vec3::new(cs, 0.0, -sn), Vec3::new(sn, 0.0, cs));
                let n = if (r.scale[0] - r.scale[2]).abs() < 0.25 {
                    return hint;
                } else if r.scale[0] < r.scale[2] {
                    lx
                } else {
                    lz
                };
                if n.dot(hint) < 0.0 { -n } else { n }
            };
            let a_out = box_normal(ra, -flat(at_a - ca));
            let b_in = box_normal(rb, flat(at_b - cb));
            let ang = |v: Vec3| v.z.atan2(v.x);
            let yaw = wrap(ang(b_in) - ang(a_out));
            let off0 = cb - rot(yaw, ca);
            println!(
                "\n{za} {ta} <-> {zb} {tb} {}: A line {:.1},{:.1},{:.1} out {:.2},{:.2} width {:.1} | B line {:.1},{:.1},{:.1} in {:.2},{:.2} width {:.1} | yaw {yaw:.4}",
                f.get(7).copied().unwrap_or(""), ca.x, ca.y, ca.z, a_out.x, a_out.z, ra.scale[2], cb.x, cb.y, cb.z, b_in.x, b_in.z, rb.scale[2]
            );
            // SEAM_TRY=yaw,ox,oy,oz: score one given transform on this pair's band and print it
            if let Ok(t) = std::env::var("SEAM_TRY") {
                let v: Vec<f32> = t.split(',').filter_map(|x| x.parse().ok()).collect();
                if v.len() == 4 {
                    let sc = band_score(&a, &b, ra, a_out, v[0], Vec3::new(v[1], v[2], v[3]));
                    let land = rot(v[0], ca) + Vec3::new(v[1], v[2], v[3]);
                    println!(
                        "  TRY yaw {} off {},{},{}: floors {} med {:.2} in {:.0}% dy {:.2} walls {}/{:.2}; A's line lands {:+.1} along B's way in",
                        v[0], v[1], v[2], v[3], sc.0, sc.1, sc.2 * 100.0, sc.3, sc.4, sc.5, (land - cb).dot(b_in)
                    );
                    continue;
                }
            }
            // floors' height difference at the line itself, then a scan along the passage
            let at0 = band_score(&a, &b, ra, a_out, yaw, off0);
            let mut off = off0;
            if at0.3.is_finite() {
                off.y += at0.3;
            }
            let mut scan = Vec::new();
            let mut deep_best: Option<(f32, Vec3, f32)> = None; // (yaw, offset at shift 0, rank)
            for k in -40..=40 {
                let s = k as f32;
                let mut o = off + b_in * s;
                let sc = band_score(&a, &b, ra, a_out, yaw, o);
                if sc.3.is_finite() {
                    o.y += sc.3;
                }
                let sc = band_score(&a, &b, ra, a_out, yaw, o);
                scan.push((s, o, sc));
            }
            // SEAM_DEEP: the turn and the shift searched together (yaw +-0.15 in 0.01, shift +-40 in 2): the walking
            // directions from the arrival points can be off by 0.06 (Rolanberry: -0.463 vs -0.524).
            if std::env::var_os("SEAM_DEEP").is_some() {
                let pivot0 = rot(yaw, ca) + off;
                for j in -15..=15 {
                    let y = yaw + j as f32 * 0.01;
                    if j == 0 {
                        continue;
                    }
                    let base = pivot0 - rot(y, ca);
                    for k in (-40..=40).step_by(2) {
                        let mut o = base + rot(y - yaw, b_in) * k as f32;
                        let sc = band_score(&a, &b, ra, a_out, y, o);
                        if sc.3.is_finite() {
                            o.y += sc.3;
                        }
                        let sc = band_score(&a, &b, ra, a_out, y, o);
                        if rank(&sc) > rank(&scan.iter().map(|x| x.2.clone()).max_by(|p, q| rank(p).partial_cmp(&rank(q)).unwrap()).unwrap()) {
                            println!("  deep: yaw {y:.4} shift {k:+} floors {} in {:.0}% walls {:.2}", sc.0, sc.2 * 100.0, sc.5);
                            deep_best = Some((y, o - rot(y - yaw, b_in) * k as f32, rank(&sc)));
                            scan.push((k as f32, o, sc));
                        }
                    }
                }
            }
            let zero = scan.iter().find(|x| x.0 == 0.0).cloned().unwrap();
            let best = scan.iter().cloned().max_by(|p, q| rank(&p.2).partial_cmp(&rank(&q.2)).unwrap()).unwrap();
            // the deep search's turn won: go on from it
            let (yaw, off) = match deep_best {
                Some((y, o, r)) if (r - rank(&best.2)).abs() < 1e-6 => (y, o),
                _ => (yaw, off),
            };
            // fine shift around the best, 0.1 steps
            let mut fine = best.clone();
            for k in -10..=10 {
                let s = best.0 + k as f32 * 0.1;
                let mut o = off + b_in * s;
                let sc = band_score(&a, &b, ra, a_out, yaw, o);
                if sc.3.is_finite() {
                    o.y += sc.3;
                }
                let sc = band_score(&a, &b, ra, a_out, yaw, o);
                if rank(&sc) > rank(&fine.2) {
                    fine = (s, o, sc);
                }
            }
            // the turn: pivot on where A's line lands, +-0.06 in 0.004 steps, then the shift again +-2
            let pivot = rot(yaw, ca) + fine.1;
            let mut tuned = (yaw, fine.1, fine.2.clone());
            for k in -15..=15 {
                let y = yaw + k as f32 * 0.004;
                let mut o = pivot - rot(y, ca);
                let sc = band_score(&a, &b, ra, a_out, y, o);
                if sc.3.is_finite() {
                    o.y += sc.3;
                }
                let sc = band_score(&a, &b, ra, a_out, y, o);
                if rank(&sc) > rank(&tuned.2) + 1e-4 {
                    tuned = (y, o, sc);
                }
            }
            for k in -20..=20 {
                let o0 = tuned.1 + rot(tuned.0, a_out) * (k as f32 * 0.1);
                let mut o = o0;
                let sc = band_score(&a, &b, ra, a_out, tuned.0, o);
                if sc.3.is_finite() {
                    o.y += sc.3;
                }
                let sc = band_score(&a, &b, ra, a_out, tuned.0, o);
                if rank(&sc) > rank(&tuned.2) + 1e-4 {
                    tuned = (tuned.0, o, sc);
                }
            }
            // the same coordinates on both sides? (always tried: East / West Ronfaure share theirs)
            let ident = band_score(&a, &b, ra, a_out, 0.0, Vec3::ZERO);
            println!("  identity floors {} in {:.0}% walls {}/{:.2}", ident.0, ident.2 * 100.0, ident.4, ident.5);
            if rank(&ident) > rank(&tuned.2) + 0.05 {
                tuned = (0.0, Vec3::ZERO, ident.clone());
            }
            if rank(&ident) >= rank(&tuned.2) - 0.02 && tuned.0.abs() < 0.05 && glam::Vec2::new(tuned.1.x, tuned.1.z).length() < 6.0 {
                tuned = (0.0, Vec3::ZERO, ident);
            }
            // Snap to the clean numbers the game's builders used (East / West Ronfaure: identity; North / South
            // Gustaberg: (0, 0, 160); Rolanberry / Jeuno: -30 degrees): yaw to a multiple of 15 degrees, the offset
            // to whole yalms (y to 0.5), kept when it scores no worse.
            {
                let step = std::f32::consts::PI / 12.0;
                let y = (tuned.0 / step).round() * step;
                if (y - tuned.0).abs() < 0.03 {
                    let o0 = tuned.1;
                    let mut best_snap: Option<(f32, Vec3, (usize, f32, f32, f32, usize, f32))> = None;
                    for dx in [-1.0f32, 0.0, 1.0] {
                        for dz in [-1.0f32, 0.0, 1.0] {
                            let o = Vec3::new((o0.x).round() + dx, (o0.y * 2.0).round() / 2.0, (o0.z).round() + dz);
                            let sc = band_score(&a, &b, ra, a_out, y, o);
                            if best_snap.as_ref().map_or(true, |b| rank(&sc) > rank(&b.2)) {
                                best_snap = Some((y, o, sc));
                            }
                        }
                    }
                    if let Some(bs) = best_snap {
                        if rank(&bs.2) >= rank(&tuned.2) - 0.01 {
                            println!("  snapped yaw {:.4} off {:.1},{:.1},{:.1}", bs.0, bs.1.x, bs.1.y, bs.1.z);
                            tuned = bs;
                        }
                    }
                }
            }
            // the shift implied by the tuned fit: where A's line lands, along B's way in, from B's line
            let shift_t = (rot(tuned.0, ca) + tuned.1 - cb).dot(b_in);
            println!(
                "  tuned yaw {:.4} off {:.3},{:.3},{:.3} shift {shift_t:+.1} floors {} med {:.2} in {:.0}% walls {}/{:.2}",
                tuned.0, tuned.1.x, tuned.1.y, tuned.1.z, tuned.2 .0, tuned.2 .1, tuned.2 .2 * 100.0, tuned.2 .4, tuned.2 .5
            );
            // Where along the overlap the two floors agree best: the face goes there (Batallia / Jugner agree on
            // average but differ by 3 yalms mid-overlap: the crossing there popped us up 3 yalms). Per yalm along A's
            // way out (t from A's line), the median |dy| across the line's width; best within the overlap.
            let (lo, hi) = if shift_t > 2.0 { (-shift_t, 0.0) } else if shift_t < -2.0 { (0.0, -shift_t) } else { (-4.0, 4.0) };
            let side = Vec3::new(-a_out.z, 0.0, a_out.x);
            let hw = (ra.scale[2] * 0.5).clamp(3.0, 12.0);
            let mut face_t = (lo + hi) / 2.0;
            let mut face_q = f32::MAX;
            let mut prof = Vec::new();
            let mut t = lo;
            while t <= hi + 1e-3 {
                let mut d = Vec::new();
                let mut k = -hw;
                while k <= hw {
                    let p = ca + a_out * t + side * k;
                    if let Some(ya) = floor(&a.ground, p.x, p.z, ca.y) {
                        let pb = rot(tuned.0, Vec3::new(p.x, ya, p.z)) + tuned.1;
                        if let Some(yb) = floor(&b.ground, pb.x, pb.z, pb.y) {
                            d.push((yb - pb.y).abs());
                        }
                    }
                    k += 1.0;
                }
                if d.len() >= 3 {
                    d.sort_by(|p, q| p.partial_cmp(q).unwrap());
                    let q = d[d.len() / 2] + 0.25 * d[d.len() * 9 / 10] + 0.002 * (t - (lo + hi) / 2.0).abs();
                    prof.push(format!("{t:.0}:{:.2}", d[d.len() / 2]));
                    if q < face_q {
                        face_q = q;
                        face_t = t;
                    }
                }
                t += 1.0;
            }
            // the face in B's terms: along B's way out (towards A) from B's line
            let pf = rot(tuned.0, ca + a_out * face_t) + tuned.1;
            let face_b = (pf - cb).dot(-b_in);
            println!("  floor |dy| by t: {}", prof.join(" "));
            println!("  FACE at t {face_t:+.1} from A's line (median |dy| + tail {face_q:.2}); door face {face_b:+.2} past B's line");
            let fine = (shift_t, tuned.1, tuned.2.clone());
            let yaw_t = tuned.0;
            let good = |sc: &(usize, f32, f32, f32, usize, f32)| sc.0 >= 40 && sc.2 >= 0.7 && sc.5 < 0.75;
            let verdict = if good(&zero.2) {
                "COINCIDENT".to_string()
            } else if good(&fine.2) {
                format!("SHIFTED {:+.1}", fine.0)
            } else if fine.2 .0 >= 40 && fine.2 .2 >= 0.4 {
                format!("PARTIAL {:+.1}", fine.0)
            } else {
                "NONE".to_string()
            };
            let pr = |n: &str, s: f32, o: Vec3, sc: &(usize, f32, f32, f32, usize, f32)| {
                println!(
                    "  {n:5} shift {s:+6.1} off {:9.3},{:7.3},{:9.3} floors {:4} med {:5.2} in {:3.0}% walls {:3}/{:5.2}",
                    o.x, o.y, o.z, sc.0, sc.1, sc.2 * 100.0, sc.4, sc.5
                );
            };
            pr("line", 0.0, zero.1, &zero.2);
            pr("best", fine.0, fine.1, &fine.2);
            let curve: Vec<String> = scan.iter().step_by(4).map(|x| format!("{:.0}", x.2 .2 * 100.0)).collect();
            println!("  floor match % by shift -40..40 step 4: {}", curve.join(" "));
            println!("  VERDICT {verdict}");
            let (src, byaw, boff, sc) = (format!("{verdict}"), yaw_t, zero.1, zero.2.clone());
            let shift = fine.0;
            // each line's width across the way through: its box's extent along the side axis
            let width = |r: &crate::dat::zone::Region, out: Vec3| {
                let (sn, cs) = r.rot[1].sin_cos();
                let (lx, lz) = (Vec3::new(cs, 0.0, -sn), Vec3::new(sn, 0.0, cs));
                let side = Vec3::new(-out.z, 0.0, out.x);
                side.dot(lx).abs() * r.scale[0] + side.dot(lz).abs() * r.scale[2]
            };
            let (wa, wb) = (width(ra, a_out), width(rb, b_in));
            let (fsc, foff) = (fine.2.clone(), fine.1);
            tsv += &format!(
                "{za}\t{ta}\t{zb}\t{tb}\t{src}\t{byaw:.4}\t{:.3},{:.3},{:.3}\t{}\t{:.2}\t{:.2}\t{:.2}\t{shift:.1}\t{:.3},{:.3},{:.3}\t{}\t{:.2}\t{:.2}\t{:.1}\t{:.1}\t{}\t{:.3},{:.3},{:.3}\t{:.3},{:.3},{:.3}\t{:.4},{:.4}\t{:.4},{:.4}\t{face_b:.2}\t{face_q:.2}\n",
                boff.x, boff.y, boff.z, sc.0, sc.1, sc.2, sc.5, foff.x, foff.y, foff.z, fsc.0, fsc.2, fsc.5, wa, wb, f.get(7).copied().unwrap_or(""),
                ca.x, ca.y, ca.z, cb.x, cb.y, cb.z, a_out.x, a_out.z, b_in.x, b_in.z
            );
            std::fs::write(&out_path, &tsv).unwrap();
        }
    }
}

#[cfg(test)]
mod place_probe {
    /// PLACES="zone,x,z,r;...": placements within r of (x, z), with their mesh size.
    #[test]
    #[ignore]
    fn place_probe() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        for p in std::env::var("PLACES").unwrap().split(';') {
            let v: Vec<f32> = p.split(',').map(|x| x.trim().parse().unwrap()).collect();
            let file = index.read(crate::dat::zone::file_id(v[0] as u32)).unwrap();
            let scene = crate::dat::zone::load_scene(&keys, &file).unwrap();
            println!("zone {} near {},{} r {}:", v[0], v[1], v[2], v[3]);
            for (i, pl) in scene.placements.iter().enumerate() {
                let (dx, dz) = (pl.translate[0] - v[1], pl.translate[2] - v[2]);
                if (dx * dx + dz * dz).sqrt() > v[3] {
                    continue;
                }
                let size = scene.meshes.iter().find(|m| m.name == pl.name).map_or(-1.0, |m| {
                    (glam::Vec3::from(m.max) - glam::Vec3::from(m.min)).length()
                });
                println!("  {i} {:?} at {:.1},{:.1},{:.1} size {:.1} id {:x}", pl.name, pl.translate[0], pl.translate[1], pl.translate[2], size, pl.id);
            }
        }
    }
}

#[cfg(test)]
mod tex_probe {
    /// TEXPROBE="zone,mesh;...": each model of the mesh, its texture name, triangle count and bounds.
    #[test]
    #[ignore]
    fn tex_probe() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        for p in std::env::var("TEXPROBE").unwrap().split(';') {
            let (z, name) = p.split_once(',').unwrap();
            let file = index.read(crate::dat::zone::file_id(z.parse().unwrap())).unwrap();
            let scene = crate::dat::zone::load_scene(&keys, &file).unwrap();
            for m in scene.meshes.iter().filter(|m| m.name.trim() == name) {
                println!("zone {z} mesh {:?} bounds {:?}..{:?}", m.name, m.min, m.max);
                for (i, md) in m.models.iter().enumerate() {
                    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
                    for v in &md.vertices { for k in 0..3 { lo[k] = lo[k].min(v.pos[k]); hi[k] = hi[k].max(v.pos[k]); } }
                    // Texture repeats a yalm (median over neighbouring vertices) and the mean colour of upright faces.
                    let mut r: Vec<f32> = md.vertices.windows(2).filter_map(|w| {
                        let dp = glam::Vec3::from(w[0].pos).distance(glam::Vec3::from(w[1].pos));
                        let du = glam::Vec2::from(w[0].uv).distance(glam::Vec2::from(w[1].uv));
                        (dp > 0.3 && du > 0.0).then_some(du / dp)
                    }).collect();
                    r.sort_by(|a, b| a.partial_cmp(b).unwrap());
                    let per = r.get(r.len() / 2).copied().unwrap_or(0.0);
                    let (mut acc, mut n) = ([0f32; 4], 0f32);
                    for v in md.vertices.iter().filter(|v| v.normal[1].abs() < 0.3) {
                        for (k, b) in v.color.to_le_bytes().iter().enumerate() { acc[k] += *b as f32; }
                        n += 1.0;
                    }
                    let col = acc.map(|a| (a / n.max(1.0)).round());
                    println!("  model {i} tex {:?} verts {} lo {:?} hi {:?} per {per:.3} wallcol {col:?}", md.texture, md.vertices.len(), lo, hi);
                }
            }
        }
    }
}

#[cfg(test)]
mod box_probe {
    /// BOXPROBE="zone,x0,x1,y0,y1,z0,z1": every placement's model with any vertex inside the box: mesh, model,
    /// texture, how many vertices inside.
    #[test]
    #[ignore]
    fn box_probe() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        for p in std::env::var("BOXPROBE").unwrap().split(';') {
            let v: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect();
            let file = index.read(crate::dat::zone::file_id(v[0] as u32)).unwrap();
            let scene = crate::dat::zone::load_scene(&keys, &file).unwrap();
            println!("zone {} box {:?}", v[0], &v[1..]);
            for (pi, pl) in scene.placements.iter().enumerate() {
                let Some(m) = scene.meshes.iter().find(|m| m.name == pl.name) else { continue };
                let mat = glam::Mat4::from_cols_array_2d(&pl.matrix());
                for (mi, md) in m.models.iter().enumerate() {
                    let n = md.vertices.iter().filter(|vx| {
                        let w = mat.transform_point3(glam::Vec3::from(vx.pos));
                        w.x >= v[1] && w.x <= v[2] && w.y >= v[3] && w.y <= v[4] && w.z >= v[5] && w.z <= v[6]
                    }).count();
                    if n > 0 {
                        println!("  pl {pi} {:?} model {mi} tex {:?} {n}/{}", pl.name, md.texture, md.vertices.len());
                    }
                }
            }
        }
    }

    /// Ours (12-17): wall distances across a gate's hallway: SLICE="zone,ox,oy,oz,ax,az,a0,a1,astep;..." (origin, the
    /// along direction, the along range): at each along, for heights 1..10 above the origin, the first collision
    /// hit to the left (+side) and right of the axis.
    #[test]
    #[ignore]
    fn slice_probe() {
        let cfg = crate::config::Config::load();
        let index = crate::dat::DatIndex::open(&cfg.ffxi_dir()).unwrap();
        let dll = std::fs::read(crate::dat::ffximain(&cfg.ffxi_dir())).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        use glam::Vec3;
        let hit = |o: Vec3, d: Vec3, t: &[Vec3; 3]| -> Option<f32> {
            let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
            let p = d.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-7 { return None; }
            let inv = 1.0 / det;
            let s = o - t[0];
            let u = s.dot(p) * inv;
            if !(0.0..=1.0).contains(&u) { return None; }
            let q = s.cross(e1);
            let v = d.dot(q) * inv;
            if v < 0.0 || u + v > 1.0 { return None; }
            let k = e2.dot(q) * inv;
            (k > 0.0).then_some(k)
        };
        for p in std::env::var("SLICE").unwrap().split(';') {
            let v: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect();
            let file = index.read(crate::dat::zone::file_id(v[0] as u32)).unwrap();
            let scene = crate::dat::zone::load_scene(&keys, &file).unwrap();
            let tris = scene.collision.as_ref().map(|c| c.tris.clone()).unwrap_or_default();
            let o = Vec3::new(v[1], v[2], v[3]);
            let al = Vec3::new(v[4], 0.0, v[5]).normalize();
            let side = Vec3::new(-al.z, 0.0, al.x);
            println!("zone {} slice (left +side, right -side) by height 1..10 up", v[0]);
            let mut a = v[6];
            while a <= v[7] + 1e-3 {
                let mut row = format!("  along {a:6.1}:");
                for h in [1.0f32, 3.0, 5.0, 7.0, 9.0, 11.0] {
                    let c = o + al * a + Vec3::new(0.0, -h, 0.0);
                    let l = tris.iter().filter_map(|t| hit(c, side, t)).fold(f32::INFINITY, f32::min);
                    let r = tris.iter().filter_map(|t| hit(c, -side, t)).fold(f32::INFINITY, f32::min);
                    let up = tris.iter().filter_map(|t| hit(c, Vec3::NEG_Y, t)).fold(f32::INFINITY, f32::min);
                    row += &format!(" h{h:.0} {l:5.1}/{r:5.1}{}", if up < 30.0 { format!("^{:.0}", up + h) } else { String::new() });
                }
                println!("{row}");
                a += v[8];
            }
        }
    }
}
