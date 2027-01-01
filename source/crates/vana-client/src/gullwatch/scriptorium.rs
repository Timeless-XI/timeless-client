//! The sidereal library extends from one bay of the rotunda. Only the
//! southern branch has a stair. Surveying bays remain open to the heavens.
use super::{islands::OBS, mesh::*};
use glam::{Vec3, vec2, vec3};
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
pub const AT: f32 = PI * 5. / 6.;
const GREY: u32 = 0x018e8570;
const TRIMSTONE: u32 = 0x02c2b190;
const DARK: u32 = 0x04363839;
const IRON: u32 = 0x0436373d;
const BRONZE: u32 = 0x03956c42;
const GILT: u32 = 0x03d4a662;
const OAK: u32 = 0x0e704630;
const OXIDE: u32 = 0x03406660;
const CORAL: u32 = 0x0e7b3631;
pub fn landing() -> Vec3 {
    OBS + rad(AT) * 25.4 + Y * 3.46
}
pub fn nook(i: usize) -> Vec3 {
    OBS + rad(circle(i, 12)) * 16.231
}
pub fn roof_spine(b: &mut Builder) {
    // Rebuild the lip at the back of the rotunda, leaving the flight clear.
    for i in 0..12 {
        let a = circle(i, 12);
        let d = rad(a);
        if i == 5 {
            continue;
        }
        for (r, w, h, z, c) in [(17.33, 0.31, 0.421, 0.211, 0x04474747), (17.33, 0.36, 0.043, 0.438, BRONZE)] {
            b.arc(OBS + Y * z, Vec3::X, Vec3::Z, r - w * 0.5, r + w * 0.5, h, a - PI / 12., PI / 6., 12, c);
        }
        let full = matches!(i, 1 | 7);
        if full || i == 2 {
            let p = nook(i);
            let x = Y.cross(d);
            let tall = if full { 8 } else { 3 };
            let angle = a + PI;
            for j in 0..4 {
                b.bookpress(p + x * ((j as f32 - 1.5) * 1.644), angle, tall, (j * 357 + 123 + i * 281) as u32);
            }
            if full {
                let crown = p + Y * 4.914;
                b.bx(crown, vec3(6.834, 0.117, 0.839), a, OAK);
                b.beam(crown - d * 0.513 - x * 3.327, crown - d * 0.513 + x * 3.327, 0.063, BRONZE);
                b.rail_ladder(crown - d * 0.585 + x * if i == 1 { 1.941 } else { -1.196 }, angle, 4.92);
                for s in [-1., 1.] {
                    let end = p + x * 2.952 * s;
                    let bracket = end + Y * 4.876;
                    b.beam(bracket, bracket - d * 1.105, 0.077, BRONZE);
                    b.beam(bracket - d * 0.246 + Y * 0.498, bracket - d * 0.951, 0.052, OXIDE);
                    b.pendant(bracket - d * 1.036, 0.891, 0.884, 0x11ffcb76);
                }
                let pivot = crown + Y * 0.131;
                b.bx(pivot, vec3(6.445, 0.161, 0.245), a, DARK);
                b.arc(pivot, x, Y, 1.115, 1.176, 0.134, -1.57, 3.14, 27, BRONZE);
                for j in 0..18 {
                    let t = circle(j, 34) - PI * 0.5;
                    let u = x * t.sin() + Y * t.cos();
                    b.beam(pivot + u * 1.025, pivot + u * 1.175, 0.027, GILT);
                }
                b.beam(pivot, pivot + Y * 0.811 - x * 0.482, 0.041, GILT);
                b.pin(pivot, -d * 0.129, 0.136, BRONZE);
            } else {
                for j in 0..4 {
                    let pos = p + x * (j as f32 * 1.81 - 2.71) + Y * 2.487;
                    for k in 0..(j + 1) {
                        b.book(pos + Y * 0.103 * k as f32, a + 0.41 * k as f32, if k % 2 == 0 { CORAL } else { OXIDE });
                    }
                }
                b.taper_light(p + Y * 2.49, 1.71);
            }
            let desk = p - d * 2.188
                + x * if i == 1 {
                    -0.751
                } else if i == 7 {
                    1.353
                } else {
                    0.075
                };
            if full {
                b.writing_table(desk, angle, 2.91);
                b.stool(desk + d * 0.688 + x * 0.096, angle + 0.271, true);
                let top = desk + Y * 1.01;
                if i == 7 {
                    super::keepsakes::tray(b, top, d);
                    b.taper_light(top - x * 1.169 - d * 0.093, 1.173);
                    b.stylus(top + x * 1.211 - d * 0.141, a + 0.801);
                    b.roll(top + d * 0.351 + x * 0.297 + Y * 0.055, x, 0.481, 0.052, true);
                    continue;
                }
                b.folio(top, a + 0.037, 1.129);
                for k in 0..3 {
                    b.book(
                        top + x * 1.071 + Y * 0.099 * k as f32,
                        a + 0.23 * k as f32,
                        if k % 2 == 0 { CORAL } else { OXIDE },
                    );
                }
                b.stylus(top + x * 0.527 - d * 0.146, a + 0.222);
                b.roll(top - x * 0.634 + Y * 0.071, d, 0.593, 0.069, false);
                b.taper_light(top - x * 1.156, 1.487);
            }
        }
    }
}

// The visible noses and the continuous controller slope share both
// endpoints. All their y values are relative to the same stone datum.
pub fn stair_start() -> Vec3 {
    OBS + rad(AT) * 16.78
}
pub fn stair_top() -> Vec3 {
    landing() - rad(AT) * 1.126
}
pub fn stair(b: &mut Builder) {
    let d = rad(AT);
    let x = Y.cross(d);
    let foot = stair_start();
    let top = stair_top();
    b.walk.decks.push(Deck { a: foot - d * 0.056, b: top + d * 0.088, width: 1.932, round: false });
    let k = 22;
    let rise = (top.y - foot.y) / k as f32;
    let run = (top - foot).dot(d) / k as f32;
    let slope = |i: f32| foot.lerp(top, i / k as f32);
    // Paired nosing strips and the darker, dished middle tread.
    for j in 0..k {
        let p = slope(j as f32 + 0.5);
        super::regalia::runner(b, p, run, rise, j);
        super::regalia::nosing(b, p, run);
        let wear = 0.841 + ((23 * j) % 9) as f32 * 0.029;
        b.bx(p - Y * 0.291, vec3(3.81, 0.579, run + 0.003), AT, tint(GREY, wear));
        b.bx(p - d * (run * 0.5 - 0.024) - Y * 0.036, vec3(3.79, 0.071, 0.092), AT, tint(TRIMSTONE, wear));
        let n = p - d * run * 0.5 - Y * rise * 0.689;
        b.panel(n - d * 0.004, -x * 1.777, Y * 0.034, relief(51), 4., 1.);
        for s in [-1., 1.] {
            b.bx(p + x * s * 1.63 + Y * 0.001, vec3(0.218, 0.009, run * 0.989), AT, 0x046c5d45);
        }
    }
    for s in [-1., 1.] {
        let v = x * s;
        b.bx(foot + v * 2.893 + Y * 0.197 + d * 0.13, vec3(2.003, 0.401, 0.446), AT, GREY);
        b.bx(foot + v * 2.893 + Y * 0.432 + d * 0.13, vec3(2.09, 0.086, 0.541), AT, BRONZE);
        b.wall(foot + v * 2.931 + d * 0.073, 1.75, 0.421, 0.574, AT);
        let rail = |q: f32| slope(q) + v * 1.796;
        super::regalia::handrail(b, rail(0.), rail(k as f32), s);
        for (y, h, c) in [(-0.223, 0.483, DARK), (0.081, 0.161, TRIMSTONE), (0.207, 0.05, BRONZE), (0.891, 0.071, IRON)]
        {
            let off = Y * y;
            b.beam(rail(0.) + off, rail(k as f32) + off, h, c);
        }
        for j in 0..=k {
            let q = rail(j as f32);
            if j % 11 == 0 {
                b.course(q - Y * 0.347, AT, 1.423, 0.337, 0.352, 0.041, GREY);
                for y in [0.142, 0.343, 0.918, 1.12] {
                    b.course(q + Y * y, AT, 0.065, 0.372, 0.381, 0.054, BRONZE);
                }
                b.hewn(q + Y * 1.179, AT, vec2(0.434, 0.434), vec2(0.217, 0.217), 0.139, 0.057, TRIMSTONE);
                b.drum(q + Y * 1.316, 0.161, 0.083, 8, BRONZE);
                super::regalia::post_lamp(b, q);
                b.walk.lamps.push((q + Y * 1.617, 3.181));
                b.wall(q, 0.342, 0.347, 1.654, AT);
            } else {
                b.beam(q + Y * 0.216, q + Y * 0.926, 0.037, IRON);
                if j % 2 == 0 {
                    b.bx(q + Y * 0.547, vec3(0.071, 0.179, 0.063), AT, BRONZE);
                    for k in [-1., 1.] {
                        let p = q + d * k * run * 0.5;
                        b.beam(q + Y * 0.322, p + Y * 0.596, 0.019, BRONZE);
                        b.beam(p + Y * 0.596, q + Y * 0.852, 0.019, BRONZE);
                    }
                }
            }
        }
    }
}

pub fn platform(b: &mut Builder) {
    // Brass and timber at the working elevation. Beyond the lectern a
    // narrow open loggia gives a reciprocal view of the turning instrument.
    let d = rad(AT);
    let x = Y.cross(d);
    let c = landing() + d * 2.639;
    let w = 14.824;
    let l = 7.53;
    b.walk.decks.push(Deck { a: c - d * (l * 0.5), b: c + d * (l * 0.5), width: w * 0.5, round: false });
    b.bx(c - Y * 0.574, vec3(w, 1.072, l), AT, GREY);
    b.bx(c - Y * 1.135, vec3(w + 0.301, 0.296, l + 0.231), AT, DARK);
    b.bx(c - Y * 1.288, vec3(w + 0.179, 0.084, l + 0.147), AT, BRONZE);
    b.bx(c - Y * 0.014, vec3(w, 0.024, l), AT, IRON);
    let planks = 18;
    for i in 0..planks {
        let width = l / planks as f32;
        let mid = c + d * (width * (0.5 + i as f32) - l * 0.5);
        let cut = w * (-0.332 + 0.053 * ((i * 7) % 13) as f32);
        for (left, right) in [(-w * 0.5, cut), (cut, w * 0.5)] {
            let q = mid + x * (left + right) * 0.5 - Y * 0.017;
            b.bx(
                q,
                vec3(right - left - 0.014, 0.041, width - 0.009),
                AT,
                tint(OAK, 0.813 + 0.037 * ((i * 17) % 11) as f32),
            );
            b.panel(
                q + Y * 0.023,
                x * ((right - left) * 0.5 - 0.009),
                -d * (width * 0.49),
                tint(relief(59), 0.837 + 0.018 * ((i * 7) % 11) as f32),
                ((right - left) * 0.23).ceil(),
                1.,
            );
        }
    }
    for side in [-1., 1.] {
        let v = x * side;
        for i in 0..4 {
            let q = c + v * (i as f32 * 1.731 + 1.183);
            b.bx(q - Y * 1.451, vec3(0.451, 0.421, l + 0.349), AT, DARK);
            for sign in [-1., 1.] {
                let s = q + d * (l * 0.5 + 0.064) * sign;
                b.bx(s - Y * 0.661, vec3(0.367, 1.264, 0.201), AT, TRIMSTONE);
                b.cone(s - Y * 1.631, 0.267, 0., -1.611, 6, BRONZE);
            }
        }
        let at = c + v * 6.914;
        // Two bays in each aisle, back panelling between pilasters.
        b.bx(at + Y * 3.267, vec3(0.23, 6.534, 7.386), AT, DARK);
        // Relief and abutments visible from the adjacent rotunda.
        for i in 0..3 {
            let q = at + d * (i as f32 - 1.) * 3.39 + v * 0.143;
            b.hewn(q - Y * 0.98, AT, vec2(0.711, 0.655), vec2(0.391, 0.444), 7.11, 0.058, GREY);
            for y in [0., 1.195, 4.74, 5.92] {
                b.course(q + Y * y, AT, 0.194, 0.69, 0.684, 0.058, TRIMSTONE);
            }
        }
        for s in [-1., 1.] {
            let q = at + v * 0.137 + d * s * 1.691;
            b.panel(q + Y * 3.297, -d * side * 1.37, Y * 2.416, relief(54), 1., 1.);
            b.bx(q + Y * 0.81, vec3(0.349, 0.171, 2.861), AT, BRONZE);
            b.beam(q - Y * 0.122, c + v * 2.384 + d * s * 1.691 - Y * 3.417, 0.25, BRONZE);
        }
        b.wall(at, 0.28, 7.444, 6.65, AT);
        let face = AT - side * PI * 0.5;
        for i in 0..4 {
            b.bookpress(
                at - v * 0.431 + d * ((i as f32 - 1.5) * 1.646),
                face,
                10,
                (i * 77 + if side > 0. { 759 } else { 15 }) as u32,
            );
        }
        b.rail_ladder(at - v * 0.983 + d * side * 1.371 + Y * 5.574, face, 5.574);
        b.beam(at - v * 0.941 - d * 3.344 + Y * 5.532, at - v * 0.941 + d * 3.344 + Y * 5.532, 0.064, BRONZE);
        let head = c + v * 4.157;
        let rear = head + d * 3.434;
        b.bx(rear + Y * 2.847, vec3(4.648, 5.694, 0.531), AT, GREY);
        b.wall(rear, 4.67, 0.557, 5.694, AT);
        for i in 0..2 {
            b.bookpress(
                rear - d * 0.581 + x * (i as f32 - 0.5) * 1.638,
                AT + PI,
                8,
                (i * 19 + if side > 0. { 799 } else { 644 }) as u32,
            );
        }
        for i in 0..3 {
            let level = i as f32;
            let bay = at - v * 0.269 + d * (3.52 * (level - 1.));
            let inner = c + v * 2.219 + d * (3.54 * (level - 1.));
            if i != 1 {
                for q in [bay, inner] {
                    b.wall(q, 0.53, 0.541, 6.75, AT);
                    b.hewn(q, AT, vec2(0.59, 0.61), vec2(0.414, 0.44), 6.321, 0.063, GREY);
                    for (y, width, h, col) in [
                        (0., 0.767, 0.211, DARK),
                        (0.215, 0.707, 0.139, TRIMSTONE),
                        (0.48, 0.62, 0.067, BRONZE),
                        (3.452, 0.599, 0.099, IRON),
                        (3.562, 0.637, 0.08, GILT),
                        (5.918, 0.668, 0.262, TRIMSTONE),
                        (6.222, 0.719, 0.14, BRONZE),
                    ] {
                        b.course(q + Y * y, AT, h, width, width, 0.077, col);
                    }
                }
                b.ogive(
                    head + Y * 3.607 + d * 3.537 * (level - 1.) + v * 0.253,
                    AT,
                    1.965,
                    0.524,
                    0.394,
                    0.372,
                    12,
                    TRIMSTONE,
                    i,
                );
            }
            let p = bay + Y * 6.164;
            let q = inner + Y * 6.164;
            b.beam(p, q, 0.311, OAK);
            b.beam(q - Y * 0.136, p - Y * 0.136, 0.071, BRONZE);
            if i != 1 {
                b.beam(p - Y * 1.133, p - v * 1.477, 0.176, OAK);
                b.beam(q - Y * 1.133, q + v * 1.477, 0.176, OAK);
            } else {
                b.pendant(q + v * 2.331, 1.427, 1.33, 0x11ffca7c);
            }
        }
        // A sloping, leaded canopy below the high open skylight.
        for j in 0..13 {
            let z0 = d * (j as f32 * 0.622 - 4.043);
            let z1 = z0 + d * 0.618;
            let q = c + v * 1.985 + Y * 7.118;
            let p = c + v * 7.573 + Y * 6.428;
            let poly = [q + z0, q + z1, p + z1, p + z0];
            b.ashlar(poly, Y * 0.111, if j % 3 == 0 { OXIDE } else { 0x0e56382f });
            b.beam(p + z0 - Y * 0.125, q + z0 - Y * 0.125, 0.089, BRONZE);
        }
        for (r, h) in [(7.201, 6.213), (2.203, 6.69)] {
            let end = c + v * r + Y * h;
            b.bx(end, vec3(0.327, 0.472, 8.132), AT, DARK);
            b.bx(end - Y * 0.249, vec3(0.379, 0.067, 8.263), AT, BRONZE);
        }
        let guard = c + v * 4.524 - d * 3.619;
        b.wall(guard, 4.317, 0.231, 1.216, AT);
        b.bx(guard + Y * 0.179, vec3(4.619, 0.358, 0.382), AT, GREY);
        b.bx(guard + Y * 1.137, vec3(4.536, 0.114, 0.264), AT, BRONZE);
        for j in 0..10 {
            let q = guard + x * (j as f32 - 4.5) * 0.448;
            b.bx(q + Y * 0.729, vec3(0.089, 0.75, 0.11), AT, DARK);
            b.crystal(q + Y * 0.541, 0.117, 0.312, BRONZE);
        }
    }
    for z in [-3.53, 3.53] {
        let q = c + d * z;
        b.ogive(q + Y * 3.615, AT, 1.939, 0.477, 0.347, 0.406, 13, TRIMSTONE, 43);
        b.beam(q + Y * 6.398 - x * 2.257, q + Y * 6.398 + x * 2.257, 0.169, BRONZE);
    }
    for j in 0..6 {
        let q = c + d * ((j as f32 - 2.5) * 1.417) + Y * 6.737;
        b.arc(q, x, Y, 2.114, 2.236, 0.123, -PI * 0.5, PI, 23, BRONZE);
        b.arc(q, x, Y, 2.016, 2.073, 0.063, -PI * 0.5, PI, 23, DARK);
    }
    let crest = c + Y * 8.905;
    b.beam(crest - d * 4.096, crest + d * 4.096, 0.171, BRONZE);
    let low = c + d * 3.511;
    b.wall(low, 4.24, 0.406, 0.962, AT);
    b.bx(low + Y * 0.388, vec3(4.301, 0.776, 0.408), AT, GREY);
    b.bx(low + Y * 0.821, vec3(4.318, 0.119, 0.507), AT, BRONZE);
    b.framed_rug(c + Y * 0.02, d, 3.361, 5.962, true);
    b.framed_rug(c - x * 4.139 + Y * 0.017, d, 1.991, 4.631, false);
    let table = c + x * 3.653 - d * 0.064;
    b.writing_table(table, AT - PI * 0.5, 3.724);
    b.stool(table - x * 0.717 + d * 0.471, AT + 1.477, true);
    b.folio(table + Y * 1.009 - d * 0.115, AT - 1.619, 1.31);
    b.stylus(table + Y * 1.009 - d * 0.746, AT + 1.351);
    b.taper_light(table + Y * 1.009 + d * 1.583, 1.742);
    b.roll(table + Y * 1.094 + d * 0.817, x, 0.671, 0.077, false);
    for k in 0..5 {
        b.book(
            table + Y * (1.006 + 0.098 * k as f32) - d * 1.406,
            AT + 0.161 * k as f32,
            if k % 2 == 0 { CORAL } else { OXIDE },
        );
    }
    super::gazetteer::build(b);
    b.stool(c - x * 3.386 - d * 2.086, AT + 0.561, false);
}
