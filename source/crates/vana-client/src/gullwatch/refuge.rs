//! An inhabited room, open to the Green. Retain the footprint and upper
//! storey of the original house, including its seaward facade.
use super::{atelier::*, mesh::*, ornament::*};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const ROSE: u32 = 0x0e5f3529;
const OX: u32 = 0x0e40261e;
const GREEN: u32 = 0x0e355855;
const BLUE: u32 = 0x0352857a;
const SUN: u32 = 0x03d9ae69;
const INK: u32 = 0x042a2630;
const A: f32 = 0.49;
const FLOOR: f32 = 3.186;
pub fn at(u: f32, y: f32, v: f32) -> Vec3 {
    let f = rad(A);
    vec3(-10., FLOOR, -19.79) + f * v + Y.cross(f) * u + Y * y
}
// Work in the same rotated coordinates as the room. The ordinary camera
// ray can miss a thin beam, or follow the doorway outside during an orbit.
pub(crate) fn room_eye(feet: Vec3, look: Vec3, eye: Vec3) -> Vec3 {
    let origin = game(at(0., 0., 0.));
    let delta = feet - origin;
    if delta.length_squared() > 27. {
        return eye;
    }
    let front = rad(A);
    let right = Y.cross(front);
    let local = |p: Vec3| vec3(right.dot(p - origin), origin.y - p.y, front.dot(p - origin));
    let player = local(feet);
    if player.x.abs() > 3.595 || player.z.abs() > 2.8 || player.y.abs() > 0.45 {
        return eye;
    }
    // Inset the boom for the near plane, rear star window, curtains and rafters.
    let low = vec3(-3.09, 0.24, -2.03);
    let high = vec3(3.09, 2.76, 2.30);
    let start = local(look).clamp(low, high);
    let ray = local(eye) - start;
    let mut t = 1.0_f32;
    for axis in 0..3 {
        let d = ray[axis];
        if d.abs() > 0.00001 {
            let end = if d > 0. { high[axis] } else { low[axis] };
            t = t.min((end - start[axis]) / d);
        }
    }
    let tip = (start + ray * t.clamp(0., 1.)).clamp(low, high);
    let safe = game(at(tip.x, tip.y, tip.z));
    if safe.distance_squared(look) < 0.0001 {
        // Keep a nonzero view vector if the focus is flush against a wall.
        return safe.lerp(origin - Y * 1.4, 0.04);
    }
    safe
}

pub fn build(b: &mut Builder, w: f32, d: f32, h: f32) {
    let f = rad(A);
    let x = Y.cross(f);
    let centre = at(0., 0., 0.);
    let s = w * -0.5;
    let door = at(s, 0., d);
    let width = 0.968;
    let height = h - (FLOOR - 2.89);
    let front = centre + f * d;
    // The room runs beyond the island's original arc. The lower sill
    // overlaps the street and contains two shallow risers.
    b.walk.decks.push(Deck { a: centre - f * d, b: front + f * 0.414, width: w, round: false });
    b.walk.decks.push(Deck { a: door + f * 0.259, b: (door + f * 1.642).with_y(3.0), width: 1.392, round: false });
    for j in 0..2 {
        b.course(
            door - f * 0.031 + f * (0.373 + j as f32 * 0.446) - Y * (0.414 + j as f32 * 0.087),
            A,
            0.408,
            2.332 + 0.191 * j as f32,
            0.967,
            0.11,
            STONE,
        );
    }
    // A lintel on the street face. Open both leaves flush against the wall.
    for sign in [-1., 1.] {
        let side = x * sign;
        let corner = front + side * (w - 0.111);
        let edge = door + side * width;
        let span = corner.distance(edge) + 0.162;
        let sidewall = centre + side * (w - 0.117);
        let wall = (corner + edge) * 0.5 - f * 0.105;
        for (p, w, depth) in [(wall, span, 0.267), (sidewall, 0.235, d * 2.)] {
            b.wall(p, w, depth, height + 4., A);
            b.box_axes(p + Y * height * 0.5, x * (w * 0.5), Y * (height * 0.5), f * (depth * 0.5), STONE);
        }
        let post = edge + f * 0.096;
        b.box_axes(post + Y * 1.237, x * 0.114, Y * 1.237, f * 0.291, OX);
        b.box_axes(post + Y * 1.214 + f * 0.289, x * 0.087, Y * 1.209, f * 0.027, ROSE);
        for y in [0., 0.204, 2.17, 2.331] {
            b.course(post + Y * y, A, 0.125, 0.279, 0.639, 0.049, if y == 0. { SLATE } else { TRIM });
        }
        // Each leaf sits just shy of the face, conserving the view into
        // the home and letting the dents and bronze knocker catch the light.
        let wing = if sign < 0. { 0.552 } else { 0.914 };
        let fx = (f + side * (1.004 - wing) * -0.989).normalize();
        let sx = Y.cross(fx) * sign;
        let hinge = post + side * 0.154 + f * 0.311;
        let leaf = hinge + sx * (wing * 0.5) + Y * 1.158;
        for plank in 0..5 {
            let p = leaf + sx * (wing * (plank as f32 - 2.) / 5.);
            b.box_axes(p, sx * wing * 0.099, Y * 1.146, fx * 0.068, tint(GREEN, 0.87 + (plank % 3) as f32 * 0.071));
        }
        for j in [-1., 1.] {
            b.box_axes(leaf + sx * j * wing * 0.447, sx * 0.047, Y * 1.15, fx * 0.083, OX);
        }
        for y in [-0.974, -0.143, 0.951] {
            let p = leaf + Y * y;
            b.box_axes(p, sx * wing * 0.474, Y * 0.059, fx * 0.093, ROSE);
            b.box_axes(p + fx * 0.101, sx * wing * 0.362, Y * 0.031, fx * 0.019, INK);
            for i in [-1., 1.] {
                b.pin(p + sx * i * wing * 0.296 + fx * 0.118, fx * 0.035, 0.027, SUN);
            }
        }
        let knocker = leaf + fx * 0.126 + sx * wing * 0.209 + Y * 0.073;
        b.arc(knocker, sx, Y, 0.078, 0.107, 0.016, 0., TAU, 16, SUN);
        b.pin(knocker + Y * 0.091, fx * 0.048, 0.047, SUN);
    }
    b.wall(centre - f * (d - 0.11), 2. * w, 0.229, height + 3.7, A);
    b.wall(centre + Y * (height + 1.331), 2. * w, d * 2., 4., A);
    b.box_axes(centre - f * (d - 0.108) + Y * (height * 0.5), x * w, Y * (height * 0.5), f * 0.11, STONE);
    b.box_axes(door + Y * ((height + 2.412) * 0.5) - f * 0.11, x * 1.11, Y * ((height - 2.412) * 0.5), f * 0.139, MARL);
    b.box_axes(door + Y * 2.424, x * 1.205, Y * 0.112, f * 0.383, ROSE);
    b.star_clock(door + Y * 2.68 + f * 0.371, f, 0.313);
    b.box_axes(centre + Y * height, x * w, Y * 0.064, f * d, ROSE);
    let mut rng = Rng(67153);
    for j in 0..23 {
        let offset = d * ((j as f32 + 0.5) / 11.5 - 1.);
        let mid = centre + f * offset;
        let cut = rng.range(-1.13, 1.44);
        for sign in [-1., 1.] {
            let width = (w - sign * cut) * 0.5;
            let plank = mid + x * (cut + sign * width);
            b.box_axes(
                plank - Y * 0.017,
                x * (width - 0.004),
                Y * 0.026,
                f * (d / 23. - 0.0037),
                tint(OAK, rng.range(0.768, 1.068)),
            );
        }
        if j % 5 == 1 {
            b.box_axes(mid + Y * (height - 0.114), x * w, Y * 0.097, f * 0.108, OX);
        }
    }
    for sign in [-1., 1.] {
        for (j, (p, f, w)) in
            [(centre + x * sign * (w - 0.242), -x * sign, d - 0.202), (centre - f * (d - 0.225), f, w - 0.236)]
                .into_iter()
                .enumerate()
        {
            if j == 1 && sign > 0. {
                continue;
            }
            let x = Y.cross(f);
            b.box_axes(p + Y * 0.397, x * w, Y * 0.389, f * 0.044, ROSE);
            b.box_axes(p + Y * 0.784, x * w, Y * 0.051, f * 0.083, OX);
            b.panel(p + Y * 0.633 + f * 0.061, x * w, Y * 0.095, BRAID, (w * 4.).round(), 1.);
            b.box_axes(p + Y * 2.94, x * w, Y * 0.077, f * 0.091, ROSE);
            let n = (w * 3.).ceil() as usize;
            for j in 0..=n {
                let place = p + x * w * (j as f32 * 2. / n as f32 - 1.);
                b.box_axes(place + Y * 0.312, x * 0.033, Y * 0.246, f * 0.066, OAK);
            }
            for j in [-1., 1.] {
                let post = p + x * j * (w - 0.111);
                b.box_axes(post + Y * 1.581, x * 0.093, Y * 1.561, f * 0.095, OX);
                b.beam(post + Y * 2.28, post + Y * 2.967 - x * j * 0.549, 0.124, ROSE);
            }
        }
    }
    b.framed_rug(at(1.571, 0.021, -0.072), f, 2.654, 3.244, true);
    b.framed_rug(at(-1.37, 0.023, 0.039), f, 1.989, 3.818, false);
    b.pendant(at(1.546, height, -0.51), 0.638, 0.698, FLAME);
    b.pendant(at(-2.581, height, 0.915), 0.381, 0.539, FLAME);
    b.settle(at(2.904, 0., -0.313), A - PI * 0.5, 2.416);
    b.bookpress(at(-2.88, 0., -1.453), A + PI * 0.5, 3, 913);
    b.stool(at(0.765, 0., 0.042), A + PI * 0.394, false);
    b.herbpot(at(2.854, 0.019, 1.814), 0.341, 2, &mut rng);
    furniture(b);
}
fn furniture(b: &mut Builder) {
    super::haberdashery::casement(b);
    let f = rad(A);
    let x = Y.cross(f);
    let centre = at(-0.759, 1.837, -2.475);
    // The view sits deep in a masonry reveal. The glazing is the only part
    // of the opening that isn't worked wood, brass or old stone.
    let mut pane = vec![];
    let mut uv = vec![];
    for i in 0..64 {
        let (u, v) = circle(i, 64).sin_cos();
        pane.push(centre + (x * u + Y * v) * 0.893);
        uv.push([-182. + 0.5 * (u + 1.), 0.5 * (v + 1.)]);
    }
    b.mapped(&pane, f, TILE, &uv);
    for k in 0..22 {
        b.arc(
            centre + f * 0.048,
            x,
            Y,
            0.934,
            1.092,
            0.176,
            circle(k, 22) + 0.002,
            TAU / 22. - 0.004,
            3,
            tint(STONE, 0.69 + 0.053 * ((k + 2) % 5) as f32),
        );
    }
    for (inner, outer, depth, thick, mat) in [
        (0.861, 0.941, 0.071, 0.221, OX),
        (0.898, 0.983, 0.149, 0.101, BLUE),
        (0.881, 0.909, 0.196, 0.052, SUN),
        (0.972, 0.996, 0.178, 0.084, TRIM),
        (0.808, 0.822, 0.056, 0.022, TRIM),
    ] {
        b.arc(centre + f * depth, x, Y, inner, outer, thick, 0., TAU, 64, mat);
    }
    for j in 0..48 {
        let (a, c) = circle(j, 48).sin_cos();
        let r = x * a + Y * c;
        if j % 4 == 0 {
            let p = centre + r * 0.949 + f * 0.207;
            b.pin(p, f * 0.031, 0.028, SUN);
            b.pin(p + f * 0.039, f * 0.017, 0.013, OX);
            b.beam(centre + f * 0.064 + r * 0.739, centre + f * 0.064 + r * 0.872, 0.026, HONEY);
        } else {
            b.beam(centre + f * 0.064 + r * 0.79, centre + f * 0.064 + r * 0.871, 0.009, TRIM);
        }
    }
    for sign in [-1., 1.] {
        let jamb = centre + x * sign * 1.032;
        b.arc(jamb + f * 0.063, x, Y, 0.297, 0.317, 0.03, sign * PI + 0.06, PI - 0.12, 18, TRIM);
        b.beam(jamb - Y * 0.822, jamb + Y * 0.724, 0.071, OX);
        b.course(jamb - Y * 0.948, A, 0.268, 0.217, 0.258, 0.028, TRIM);
    }
    let sill = at(-0.759, 0.824, -2.306);
    b.course(sill, A, 0.094, 2.515, 0.608, 0.092, OX);
    b.course(sill + Y * 0.094, A, 0.036, 2.536, 0.616, 0.091, OAK);
    b.herbpot(sill + Y * 0.131 + x * 0.93 + f * 0.019, 0.149, 2, &mut Rng(75213));
    b.roll(sill + Y * 0.186 - x * 0.849 + f * 0.104, x, 0.619, 0.063, true);
    b.roll(sill + Y * 0.184 - x * 0.865 - f * 0.113, x, 0.51, 0.06, false);
    b.wall(sill - Y * 0.83, 2.51, 0.516, 0.961, A);
    service(b);
    longcase(b);
    hearth(b);
}
fn service(b: &mut Builder) {
    let f = rad(A);
    let x = Y.cross(f);
    let centre = at(1.837, 0.036, -0.283);
    b.wall(centre, 0.879, 1.86, 0.871, A);
    for i in [-1., 1.] {
        for j in [-1., 1.] {
            let leg = centre + x * i * 0.362 + f * j * 0.793;
            b.course(leg, A, 0.703, 0.116, 0.116, 0.02, ROSE);
            for h in [0.057, 0.459, 0.61] {
                b.course(leg + Y * h, A, 0.051, 0.129, 0.129, 0.018, TRIM);
            }
        }
        b.beam(
            centre + x * i * 0.362 + Y * 0.584 + f * 0.84,
            centre + x * i * 0.362 + Y * 0.584 - f * 0.84,
            0.129,
            ROSE,
        );
    }
    let top = centre + Y * 0.766;
    b.course(top - Y * 0.088, A, 0.084, 1.014, 1.978, 0.081, ROSE);
    b.course(top - Y * 0.054, A, 0.012, 1.017, 1.981, 0.079, TRIM);
    for j in 0..6 {
        b.box_axes(
            top + x * (j as f32 - 2.5) * 0.159,
            x * 0.078,
            Y * 0.008,
            f * 0.96,
            tint(OAK, 0.871 + (j % 3) as f32 * 0.075),
        );
    }
    b.panel(top + Y * 0.014, x * 0.219, -f * 0.918, BRAID, 1., 4.);
    for k in [-1., 1.] {
        let plate = top + f * 0.417 * k + x * 0.222 * k + Y * 0.021;
        super::kiln::dish(b, plate, 0.842, 1);
        super::kiln::cup(b, plate + Y * 0.016, 0.976, x * k, k > 0.);
        let saucer = top + Y * 0.019 + f * k * 0.351 - x * k * 0.164;
        super::kiln::dish(b, saucer, 0.767, 0);
        super::kiln::pear(b, saucer + Y * 0.016, 0.814, if k < 0. { 2 } else { 1 });
        let o = top + f * 0.155 * k + x * 0.24 * k + Y * 0.028;
        for j in [-1., 1.] {
            b.beam(o - x * 0.139 + f * j * 0.021, o + x * 0.139 + f * j * 0.014, 0.012, TRIM);
        }
    }
    let base = top + Y * 0.015 - f * 0.717 + x * 0.033;
    super::kiln::kettle(b, base, -f * 0.251 + x * 0.968, 0.918, false);
    b.breakfast(top + Y * 0.015 + f * 0.725, 0.764);
}
// A longcase, driven by the same Vana'diel date as the journal. The
// pendulum is independent of the faster hands and hangs from its fulcrum.
pub fn dial() -> Vec3 {
    at(1.738, 2.104, -1.789)
}
fn longcase(b: &mut Builder) {
    let f = rad(A);
    let x = Y.cross(f);
    let face = dial();
    let base = face - Y * 2.104 - f * 0.29;
    b.wall(base, 1.13, 0.607, 2.953, A);
    for (y, h, w, d, mat) in [
        (0.02, 0.142, 1.12, 0.742, OX),
        (0.162, 0.058, 1.01, 0.67, TRIM),
        (0.22, 0.184, 0.933, 0.58, OAK),
        (0.409, 0.101, 0.99, 0.596, ROSE),
        (0.51, 1.063, 0.821, 0.438, OX),
        (1.559, 0.093, 0.994, 0.692, TRIM),
        (1.652, 0.667, 0.971, 0.563, ROSE),
        (2.31, 0.183, 0.83, 0.514, OX),
        (2.493, 0.071, 0.617, 0.364, TRIM),
    ] {
        b.course(base + Y * y, A, h, w, d, 0.064, mat);
    }
    b.box_axes(base + Y * 1.071 + f * 0.224, x * 0.36, Y * 0.526, f * 0.009, INK);
    for sign in [-1., 1.] {
        let p = base + x * sign * 0.415 + f * 0.25;
        b.drum(p + Y * 0.497, 0.064, 1.048, 10, ROSE);
        for y in [0.491, 0.621, 1.429, 1.537] {
            b.drum(p + Y * y, 0.079, 0.041, 10, TRIM);
        }
        let head = p + Y * 1.648;
        b.drum(head, 0.052, 0.637, 10, OAK);
        b.drum(head + Y * 0.603, 0.069, 0.057, 10, TRIM);
        b.crystal(head + Y * 0.799, 0.074, 0.212, HONEY);
        let cord = p - x * sign * 0.204 - f * 0.009;
        let len = if sign < 0. { 0.541 } else { 0.296 };
        b.beam(cord + Y * 1.56, cord + Y * (1.561 - len), 0.014, HONEY);
        b.drum(cord + Y * (1.348 - len), 0.044, 0.213, 9, TRIM);
        b.pin(p + Y * 0.301, f * 0.032, 0.04, HONEY);
    }
    let pivot = face - Y * 0.568;
    b.mechanism(3, |b| {
        let medallion = pivot - Y * 0.677 + f * 0.039;
        b.beam(pivot + f * 0.03, medallion, 0.026, SUN);
        b.pin(medallion - f * 0.026, f * 0.058, 0.142, TRIM);
        b.pin(medallion + f * 0.032, f * 0.017, 0.124, BLUE);
        super::asterism::seal(b, medallion + f * 0.063, f, x, Y, 0.104);
    });
    b.arc(face - f * 0.236, x, Y, 0.002, 0.48, 0.49, 0., TAU, 42, ROSE);
    b.arc(face + f * 0.019, x, Y, 0.435, 0.492, 0.088, 0., TAU, 48, OX);
    b.arc(face + f * 0.069, x, Y, 0.39, 0.451, 0.077, 0., TAU, 52, TRIM);
    b.arc(face + f * 0.101, x, Y, 0.417, 0.431, 0.039, 0., TAU, 52, SUN);
    b.arc(face + f * 0.057, x, Y, 0.004, 0.399, 0.047, 0., TAU, 48, 0x02f6e7c2);
    b.arc(face + f * 0.082, x, Y, 0.24, 0.248, 0.011, 0., TAU, 48, TRIM);
    b.arc(face + f * 0.083, x, Y, 0.002, 0.103, 0.009, 0., TAU, 29, BLUE);
    b.arc(face + f * 0.086, x, Y, 0.116, 0.124, 0.01, 0., TAU, 32, TRIM);
    for j in 0..60 {
        let (s, c) = circle(j, 60).sin_cos();
        let o = x * s + Y * c;
        let loc = face + f * 0.084;
        let (inner, w) = if j % 5 == 0 { (0.292, 0.026) } else { (0.351, 0.009) };
        b.beam(loc + o * inner, loc + o * 0.376, w, INK);
        if j % 5 == 0 {
            b.pin(loc + o * 0.27, f * 0.013, 0.011, TRIM);
        }
    }
    for (kind, len, w, col) in [(1, 0.225, 0.024, INK), (2, 0.327, 0.017, INK)] {
        let o = face + f * (0.105 + kind as f32 * 0.019);
        b.mechanism(kind, |b| {
            b.beam(o - Y * 0.064, o + Y * len, w, col);
            b.poly(
                &[
                    o + Y * len * 0.619,
                    o + Y * len * 0.758 + x * w * 1.68,
                    o + Y * len * 1.033,
                    o + Y * len * 0.758 - x * w * 1.68,
                ],
                f,
                col,
            );
            b.arc(o - Y * 0.083, x, Y, w * 0.7, w * 1.43, w, 0., TAU, 10, INK);
        });
    }
    b.pin(face + f * 0.101, f * 0.069, 0.039, SUN);
    let crest = base + Y * 2.618 + f * 0.107;
    b.arc(crest, x, Y, 0.187, 0.238, 0.208, -1.44, 2.88, 22, ROSE);
    b.arc(crest + f * 0.107, x, Y, 0.189, 0.211, 0.028, -1.46, 2.92, 22, HONEY);
    b.star_clock(crest + f * 0.079, f, 0.161);
    for sign in [-1., 1.] {
        b.arc(crest + x * 0.314 * sign, x, Y, 0.067, 0.104, 0.115, -1.152, 2.29, 15, OAK);
    }
}

fn hearth(b: &mut Builder) {
    let f = -Y.cross(rad(A));
    let x = Y.cross(f);
    let p = at(3.176, 2.71, -0.254);
    // A woven hanging covers the cold east wall above the settle. Narrow
    // folds ease out toward the bottom, where the fringe restarts each repeat.
    b.beam(p - x * 1.552, p + x * 1.552, 0.068, OX);
    for side in [-1., 1.] {
        b.pin(p + x * 1.531 * side, x * 0.071 * side, 0.084, TRIM);
        b.beam(p + x * 1.413 * side, p + x * 1.413 * side - f * 0.223, 0.054, HONEY);
    }
    let strip = |k: usize, y: f32| {
        let across = k as f32 / 42.;
        let rise = y * 1.286;
        let sway = 0.029 * (across * 53.46).sin() + 0.019 * (across * 17.73 + 0.8 * y).sin();
        p + x * (across - 0.5) * 2.571 - Y * (0.041 + rise + 0.021 * y * (across * 11.34).cos()) + f * (sway + 0.011)
    };
    for j in 0..42 {
        let tex = |k: usize, y: f32| [k as f32 / 42. * 2.0, y];
        let normal = Y.cross(strip(j, 0.) - strip(j + 1, 0.)).normalize();
        let pt = strip(j, 1.);
        b.mapped(
            &[strip(j, 0.), strip(j + 1, 0.), strip(j + 1, 1.), pt],
            normal,
            paint(22),
            &[tex(j, 0.), tex(j + 1, 0.), tex(j + 1, 1.), tex(j, 1.)],
        );
        for y in [0.036, 0.943] {
            b.beam(strip(j, y) + f * 0.017, strip(j + 1, y) + f * 0.017, 0.027, HONEY);
        }
        if j % 3 == 0 {
            let tie = strip(j, 0.);
            b.beam(tie - Y * 0.071, tie + Y * 0.096, 0.044, 0x14ce9b56);
            b.beam(pt, pt - Y * 0.096, 0.025, 0x14ca9954);
            b.cone(pt - Y * 0.178, 0.034, 0.016, 0.091, 8, 0x14b77b43);
        }
    }
    // Three panelled emblems, the centre silk worked after the great glass.
    let c = p - Y * 0.696 + f * 0.086;
    b.arc(c, x, Y, 0.001, 0.431, 0.019, 0., TAU, 36, 0x14354e59);
    b.arc(c + f * 0.014, x, Y, 0.406, 0.433, 0.014, 0., TAU, 36, TRIM);
    super::asterism::seal(b, c + f * 0.026, f, x, Y, 0.318);
    for sign in [-1., 1.] {
        b.panel(c + x * sign * 0.891, x * 0.284, Y * 0.291, ROSACE, 1., 1.);
    }
    // Shallow cupboard opposite the night window.
    let f = -rad(A);
    let x = Y.cross(f);
    let p = at(1.757, 0., 2.177);
    b.wall(p, 2.392, 0.59, 1.04, A);
    b.course(p + Y * 0.133, A, 0.761, 2.287, 0.537, 0.027, OX);
    for j in -1..=1 {
        let q = p + x * j as f32 * 0.734;
        b.course(q, A, 0.185, 0.284, 0.422, 0.023, ROSE);
        b.box_axes(q + Y * 0.526 + f * 0.27, x * 0.342, Y * 0.329, f * 0.032, OAK);
        b.panel(q + Y * 0.526 + f * 0.309, x * 0.284, Y * 0.278, MARQUETRY, 1., 1.);
        b.pin(q + Y * 0.724 + f * 0.311, f * 0.059, 0.037, TRIM);
    }
    let top = p + Y * 0.962;
    b.course(top - Y * 0.077, A, 0.072, 2.455, 0.691, 0.039, OAK);
    b.folio(top + x * 0.491, A + 2.88, 0.813);
    b.stylus(top + x * 0.174, A + 2.77);
    b.herbpot(top - x * 0.868, 0.168, 1, &mut Rng(1189));
    // Timber casement with a fine inner screen and warm paper blinds.
    let win = p + Y * 1.761 - f * 0.288;
    b.panel(win, x * 0.623, Y * 0.696, CASEMENT, 1., 1.);
    for sign in [-1., 1.] {
        let upright = win + x * sign * 0.671;
        b.box_axes(upright, x * 0.065, Y * 0.781, f * 0.086, ROSE);
        b.box_axes(win + Y * sign * 0.707, x * 0.782, Y * 0.057, f * 0.127, OX);
    }
    b.fanlight(win + Y * 0.717, x, f, 1.311, 1);
}
