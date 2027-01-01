//! Personal details after The Third Light. The seat and lamp stay in the
//! same place for everyone. Neither the answer nor a name goes on a prop.
use super::{
    islands::{LETTER, RISE},
    kiln,
    mesh::*,
};
use glam::{Vec3, vec3};

const INK: u32 = 0x01304558;
const PEACOCK: u32 = 0x01316169;
const BRAID: u32 = 0x01c29a5b;

pub(super) fn dress(b: &mut Builder) {
    let seat = LETTER + vec3(-1.45, 0.551, 4.1);
    b.conditional(1024., |b| {
        // Linen cushion with a stitched welt and small corner tassels.
        for (y, h, w, d, c) in [
            (0., 0.042, 1.315, 0.553, INK),
            (0.042, 0.010, 1.324, 0.558, BRAID),
            (0.052, 0.036, 1.295, 0.538, PEACOCK),
            (0.088, 0.015, 1.243, 0.507, PEACOCK),
        ] {
            b.bx(seat + Vec3::Y * (y + 0.5 * h), vec3(w, h, d), 0., c);
        }
        for k in [-1., 1.] {
            let p = seat + vec3(k * 0.619, 0.068, -0.289);
            b.beam(p, p + vec3(k * 0.041, -0.054, -0.089), 0.014, BRAID);
            b.cone(p + vec3(k * 0.041, -0.178, -0.089), 0.037, 0.014, 0.124, 9, BRAID);
            for i in 0..3 {
                b.bx(seat + vec3(k * (0.445 + i as f32 * 0.04), 0.105, 0.), vec3(0.013, 0.004, 0.49), 0., BRAID);
            }
        }
        // The corner of a private note, with its seal still intact.
        let p = seat + vec3(-0.137, 0.112, -0.029);
        super::keepsakes::letter(b, p, rad(-0.21), 2);
    });

    let lamp = RISE + vec3(3.8, 0., -6.25);
    b.conditional(1536., |b| {
        // A removable tea shelf, hung from the old bronze lamp collar.
        let centre = lamp + vec3(0., 0.886, -0.404);
        b.drum(lamp + Vec3::Y * 0.813, 0.216, 0.088, 16, TRIM);
        for k in [-1., 1.] {
            b.beam(lamp + vec3(k * 0.111, 0.607, -0.121), centre + vec3(k * 0.31, -0.039, -0.129), 0.038, TRIM);
        }
        b.bx(centre, vec3(1.018, 0.061, 0.535), 0., WOOD);
        b.bx(centre + Vec3::Y * 0.016, vec3(1.026, 0.012, 0.543), 0., TRIM);
        b.bx(centre + Vec3::Y * 0.035, vec3(0.968, 0.01, 0.484), 0., INK);
        for k in [-1., 1.] {
            let p = centre + vec3(k * 0.221, 0.042, k * 0.034);
            kiln::dish(b, p, 1.02, if k < 0. { 1 } else { 0 });
            kiln::cup(b, p + Vec3::Y * 0.017, 1.166, vec3(k, 0., -0.18), k > 0.);
        }
    });
}
