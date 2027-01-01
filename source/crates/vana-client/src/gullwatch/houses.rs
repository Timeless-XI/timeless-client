//! Local life around the old stone shells. Furniture shares the same collision
//! layer as the main walkways. Each pavilion has an open side facing the town.
use super::{islands::*, mesh::*};
use glam::{Vec3, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const ROOF: u32 = 0x0f33787d;
const WINE: u32 = 0x1482302f;
const PLATE: u32 = 0x02fcf2d5;
const RIBBON: u32 = 0x19afddff;
const VELLUM: u32 = 0x02e9d2a1;
const BOOKS: [u32; 5] = [0x023c6760, 0x02784332, 0x02263154, 0x02b7894e, 0x02593550];
impl Builder {
    fn rotunda(&mut self, p: Vec3, r: f32, a: f32, tavern: bool, rng: &mut Rng) {
        let h = 4.58;
        self.drum(p, r, 0.014, 48, STONE);
        self.band(p + Y * 0.024, r - 0.88, 0.28, 48, TRIM);
        self.band(p + Y * 0.024, r - 0.56, 0.12, 48, SLATE);
        for i in 0..10 {
            let theta = circle(i, 10) + a;
            let u = rad(theta);
            let o = p + u * r * 0.912;
            if i == 0 || i == 1 || i == 9 {
                continue;
            }
            let width = r * 0.61;
            self.wall(o, width, 0.24, h, theta);
            self.sash(o, -u, width, i, tavern);
            self.wall_panel(o, u, width, i, tavern, rng);
            if tavern && i == 4 {
                continue;
            }
            if tavern && i == 3 {
                self.barrel_rack(o - u * 0.817, -u, width * 0.721);
            }
            if tavern && i == 7 {
                self.settle(o - u * 0.832, theta + PI, width * 0.711);
            }
            if !tavern && (i == 3 || i == 7) {
                let mut herbs = Rng(i as u32 * 196);
                self.herbpot(o - u * 0.301 + Y * 1.536 + Y.cross(u) * 0.662, 0.153, i + 1, &mut herbs);
            }
            self.walk.lamps.push((o - u * 0.62 + Y * 2.56, if i == 5 { 4.87 } else { 3.94 }));
        }
        for i in 0..10 {
            let d = rad(a + circle(i, 10) + PI / 10.);
            if i != 0 && i != 9 {
                self.column(p + d * (r * 0.94), 0.35, h)
            }
        }
        let cap = p + Y * h;
        self.ring(cap, r, 0.72, 0.37, 40, SLATE);
        self.ring(cap + Y * 0.24, r, 0.84, 0.13, 40, TRIM);
        self.ring(cap + Y * 0.35, r, 0.68, 0.076, 40, GLOW);
        self.drum(cap + Y * 0.39, r * 1.13, 0.15, 40, WOOD);
        self.cone(cap + Y * 0.52, r * 1.16, r * 0.67, 1.08, 40, ROOF);
        self.cone(cap + Y * 1.6, r * 0.67, r * 0.43, 1.47, 40, ROOF);
        self.cone(cap + Y * 3.06, r * 0.43, r * 0.17, 0.77, 40, ROOF);
        for i in 0..10 {
            let d = rad(circle(i, 10) + a);
            let mut prev = cap + d * r * 1.16 + Y * 0.53;
            for (dr, height) in [(0.67, 1.6), (0.43, 3.07), (0.17, 3.85)] {
                let next = cap + d * dr * r + Y * height;
                self.beam(prev, next, 0.088, TRIM);
                prev = next;
            }
            self.crystal(cap + d * r * 1.15 + Y * 0.38, 0.15, 0.46, TRIM);
            let seed = cap + d * r;
            for j in 0..7 {
                let neck = seed + d * rng.range(0.01, 0.29) + Y.cross(d) * (j as f32 - 3.) * 0.18;
                let len = rng.range(0.21, 0.97);
                self.poly(&[neck - Y.cross(d) * 0.16, neck + Y.cross(d) * 0.16, neck - Y * len], d, LEAF)
            }
        }
        self.spire(cap + Y * 3.78, r * 0.165, 3.2);
        // Underside of roof and timbers.
        self.cone(cap + Y * 0.53, r * 1.13, r * 1.13, -0.06, 40, 0x0e58382f);
        for i in 0..5 {
            let d = rad(circle(i, 10) + a);
            self.beam(cap - d * r, cap + d * r, 0.19, WOOD);
        }
        self.chandelier(cap, r, a, tavern);
        self.walk.lamps.push((cap - Y * 1.82, 6.2));
        for k in [-1., 1.] {
            let q = p + rad(a) * r * 0.47 + Y.cross(rad(a)) * r * 0.78 * k;
            self.pennant(q + Y * 4.13 + rad(a) * 0.44, a, if tavern { WINE } else { 0x14306980 }, 1.06);
        }
    }
    fn table(&mut self, p: Vec3, guest: bool) {
        self.block(p, 0.84, 1.21);
        self.drum(p, 0.37, 0.14, 12, SLATE);
        self.drum(p + Y * 0.14, 0.14, 0.65, 12, WOOD);
        self.drum(p + Y * 0.75, 0.82, 0.13, 24, WOOD);
        self.ring(p + Y * 0.84, 0.819, 0.021, 0.067, 24, TRIM);
        self.border(p + Y * 0.883, 0.677, 0.103, 32, super::atelier::CANOPY, 16.);
        self.ring(p + Y * 0.892, 0.277, 0.021, 0.029, 24, TRIM);
        self.drum(p + Y * 0.88, 0.28, 0.02, 24, PLATE);
        if guest {
            self.after_supper(|b| super::bakehouse::supper(b, p));
        } else {
            self.breakfast(p + Y * 0.907, 0.934);
        }
        for k in [-1., 1.] {
            let o = p + Vec3::Z * k * 0.55 + Y * 0.882;
            super::kiln::dish(self, o, 1.038, 1);
            for j in [-1., 1.] {
                self.beam(
                    o + Vec3::Z * 0.089 + Vec3::X * (0.24 + j * 0.016),
                    o - Vec3::Z * 0.132 + Vec3::X * (0.24 + j * 0.012),
                    0.014,
                    TRIM,
                );
            }
            super::kiln::cup(self, o - Vec3::X * 0.311, 0.98, Vec3::X * (-k), k > 0.);
            let stool = p + Vec3::Z * k * 1.21;
            self.drum(stool, 0.17, 0.43, 10, WOOD);
            self.drum(stool + Y * 0.42, 0.32, 0.093, 12, TRIM);
            self.drum(stool + Y * 0.51, 0.29, 0.064, 12, WINE);
            self.block(stool, 0.31, 0.62)
        }
    }
}
pub fn build(b: &mut Builder, rng: &mut Rng) {
    let inn = TIDE - Vec3::X * 2.1;
    b.rotunda(inn, 5.34, PI / 2., true, rng);
    b.desk(TIDE + vec3(-1.45, 0., -1.52), PI / 2., 3.29, false);
    for i in 0..5 {
        b.jar(TIDE + vec3(-1.5, 1., -2.68 + 0.29 * i as f32), rng.range(0.092, 0.125), BOOKS[i]);
    }
    b.table(TIDE + vec3(1.46, 0., 1.), true);
    b.table(TIDE + vec3(-4.56, 0., -0.31), false);
    for i in 0..3 {
        let d = rad(0.471 + 0.263 * i as f32);
        b.cask(inn + d * 4.167, 0.387);
    }
    let bell = TIDE + vec3(3.4, 0., -2.9);
    b.block(bell, 0.46, 2.36);
    b.drum(bell, 0.39, 0.12, 10, SLATE);
    b.drum(bell + Y * 0.12, 0.112, 2.26, 10, WOOD);
    b.beam(bell + Y * 2.32, bell + Y * 2.32 + Vec3::Z * 0.82, 0.13, WOOD);
    b.cone(bell + Y * 1.65 + Vec3::Z * 0.52, 0.31, 0.14, 0.59, 12, TRIM);
    b.drum(bell + Y * 1.61 + Vec3::Z * 0.52, 0.33, 0.097, 12, TRIM);
    b.crystal(bell + Y * 1.44 + Vec3::Z * 0.52, 0.081, 0.27, SLATE);
    b.lamp(TIDE + vec3(4.12, 0., 3.41), 1., true);
    b.planter(TIDE + vec3(-0.42, 0., -5.76), 1.21, false, false, rng);
    let post = LETTER + Vec3::X * 2.41;
    let counter = LETTER + vec3(-4.95, 0., 0.84);
    b.desk(counter, PI * 0.5, 1.93, true);
    b.jar(counter + Y * 1.01 - Vec3::Z * 0.63, 0.096, TILE);
    b.beam(counter + Y * 1.19 - Vec3::Z * 0.63, counter + Y * 1.61 - Vec3::Z * 0.76, 0.024, PALE);
    for i in 0..3 {
        let card = counter + Y * 1.014 + Vec3::Z * (0.67 - i as f32 * 0.414);
        let a = 0.14 * (i as f32 - 1.);
        b.bx(card, vec3(0.42, 0.035, 0.298), a, VELLUM);
        b.bx(card + Y * 0.02 + Vec3::Z * 0.041, vec3(0.27, 0.006, 0.018), a, WOOD);
        b.drum(card + vec3(-0.12, 0.023, 0.088), 0.039, 0.014, 8, [WINE, SLATE, TILE][i]);
    }
    b.lamp(LETTER + vec3(-5.14, 0., -0.62), 0.82, true);
    b.rotunda(post, 4.8, -PI * 0.5, false, rng);
    let desk = LETTER + vec3(-0.1, 0., -1.16);
    b.desk(desk, -PI * 0.5, 3.11, true);
    super::postmaster::delivery(b, post, desk);
    b.jar(desk + Y * 1.01 + Vec3::Z * 0.84, 0.1, SLATE);
    b.bench(LETTER + vec3(-1.45, 0., 4.1), PI);
    let ribbon = LETTER + vec3(-2.47, 1.36, 4.43);
    for i in 0..9 {
        let at = |k: f32| ribbon - Vec3::X * 0.16 * k + Y * 0.11 * (k * 0.68).sin() + Vec3::Z * k * 0.036;
        let q = at(i as f32);
        let t = at(i as f32 + 1.);
        b.poly(&[q, t, t - Y * 0.12, q - Y * 0.12], Vec3::NEG_Z, RIBBON);
    }
    b.tree(LETTER + vec3(-4.11, 0., 4.17), 0.85, true, rng);
    b.lamp(LETTER + vec3(-3.66, 0., -3.48), 0.9, true);
    b.crate_box(LETTER + vec3(2., 0., -3.04), 0.1, 0.75);
    b.crate_box(LETTER + vec3(2., 0.75, -3.04), -0.05, 0.63);
}
