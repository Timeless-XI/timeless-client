//! A physical relief of the same places and crossings as the guest map.
//! It reads only the old visited bitset. Never confers a Sand or records
//! who visited with you. One familiar place lights on the very first visit.
use super::{
    islands,
    mesh::*,
    scriptorium::{AT, landing},
    town::DISTRICTS,
};
use glam::{Vec3, vec3};
const Y: Vec3 = Vec3::Y;
const OAK: u32 = 0x0e795038;
const BRASS: u32 = 0x03cf9f59;
const BRONZE: u32 = 0x03855934;
const VERDIGRIS: u32 = 0x03427065;
const MARBLE: u32 = 0x01535454;
pub fn stand() -> Vec3 {
    landing() + rad(AT) * 4.056
}
fn diamond(b: &mut Builder, p: Vec3, r: f32, h: f32, i: usize) {
    let m = 0xf9c19a68;
    // A separate cut for each side of the jewel. Read the same visited bit
    // at every vertex, and the height along the face in the other channel.
    b.drum(p, 0.714 * r, h * 0.085, 8, BRONZE);
    b.ring(p + Y * h * 0.081, 0.701 * r, 0.177 * r, 0.027 * h, 8, SUN);
    let at = |j: usize, y: f32, radius: f32| p + Y * h * y + rad(circle(j, 8) + i as f32 * 0.31) * r * radius;
    let uv = |j: usize, y: f32| [i as f32 + 0.273 * j as f32 / 8., y + 2.];
    for j in 0..8 {
        let v = j + 1;
        let n = rad(circle(j, 8) + i as f32 * 0.31 + TAU / 16.);
        let a = at(j, 0.081, 0.617);
        let b0 = at(v, 0.081, 0.617);
        let c = at(j, 0.441, 0.965);
        let d = at(v, 0.441, 0.965);
        let e = p + Y * h;
        let low = (n - Y * 0.43).normalize();
        let high = (n + Y * (1.74 * r / h)).normalize();
        b.mapped(&[a, b0, d, c], low, m, &[uv(j, 0.), uv(v, 0.), uv(v, 0.441), uv(j, 0.441)]);
        b.mapped(&[c, d, e], high, m, &[uv(j, 0.441), uv(v, 0.441), uv(j, 1.)]);
        if j % 2 == 0 {
            b.beam(a, c, r * 0.073, BRASS);
        }
    }
}
pub fn build(b: &mut Builder) {
    let p = stand();
    let z = rad(AT);
    let x = Y.cross(z);
    b.block(p, 1.347, 1.374);
    for j in 0..6 {
        let a = circle(j, 6) + AT;
        let q = p + rad(a) * 0.974;
        // Turned oak, with brass collars and a splayed foot.
        for (y, r, t, h, c) in [
            (0., 0.183, 0.149, 0.094, BRONZE),
            (0.094, 0.157, 0.157, 0.037, BRASS),
            (0.131, 0.149, 0.111, 0.163, OAK),
            (0.294, 0.111, 0.084, 0.277, OAK),
            (0.571, 0.084, 0.151, 0.107, OAK),
            (0.678, 0.158, 0.173, 0.039, BRASS),
            (0.717, 0.162, 0.205, 0.074, BRONZE),
        ] {
            b.cone(q + Y * y, r, t, h, 32, c);
        }
        for j in 0..12 {
            let d = rad(circle(j, 12));
            b.beam(q + d * 0.115 + Y * 0.273, q + d * 0.084 + Y * 0.569, 0.013, 0x0e563221);
        }
        b.beam(q - rad(a) * 0.061 + Y * 0.274, p + Y * 0.282, 0.122, 0x0e573628);
    }
    for (r, y, h, c) in [
        (1.309, 0.786, 0.121, 0x0e432d22),
        (1.363, 0.907, 0.046, BRONZE),
        (1.394, 0.953, 0.042, VERDIGRIS),
    ] {
        b.drum(p + Y * y, r, h, 128, c);
    }
    let origin = p + Y * 1.019;
    b.frieze(p + Y * 0.795, 1.322, 0.103, 128, relief(51), 18.);
    // Open bezel. Only the chart owns the top surface inside the scale.
    b.ring(p + Y * 1.005, 1.32, 0.111, 0.026, 128, BRONZE);
    b.ring(p + Y * 1.021, 1.282, 0.022, 0.019, 128, BRASS);
    b.ring(p + Y * 1.022, 1.365, 0.014, 0.024, 128, BRASS);
    b.ring(p + Y * 0.962, 1.394, 0.016, 0.014, 128, BRASS);
    for i in 0..12 {
        let a = AT + circle(i, 12);
        let seat = origin + rad(a) * 1.3369;
        b.cone(seat - Y * 0.005, 0.043, 0.032, 0.022, 24, VERDIGRIS);
        for side in [-1., 1.] {
            b.pin(origin + rad(a + side * 0.042) * 1.318, Y * 0.015, 0.008, BRASS);
        }
    }
    // Inlaid sea chart laid flat under the sunken islands.
    for i in 0..96 {
        let a = circle(i, 96);
        let u = x * a.cos() + z * a.sin();
        let v = x * (a + TAU / 96.).cos() + z * (a + TAU / 96.).sin();
        let rose = origin + Y * 0.001;
        let uv = |d: Vec3| [32. + d.dot(x), 46. + d.dot(z)];
        b.mapped(&[rose, rose + u * 1.28, rose + v * 1.28], Y, 0xf9163d5b, &[uv(Vec3::ZERO), uv(u), uv(v)]);
    }
    let seat = |i: usize| {
        if i == 9 {
            return origin - z * 1.034 + Y * 0.098;
        }
        let q = DISTRICTS[i].1;
        origin + (x * q.x + z * q.z) * 0.0181 + Y * (0.098 + q.y * 0.0113)
    };
    for (a, bay) in islands::crossings() {
        let (l, r) = (seat(a), seat(bay));
        let course = r - l;
        let breadth = Y.cross(course).normalize();
        let deck = |v: f32| l + v * course - Y * 0.034;
        b.beam(deck(0.), deck(1.), 0.033, BRONZE);
        let q = Y * 0.022;
        let e = breadth * 0.016;
        // A brass filament warms to silver only if both places have been
        // visited. Reuse the same two bits the map and its little gems use.
        let shade = |s: f32| [a as f32, 16. + bay as f32 + 0.49 * s];
        b.mapped(
            &[deck(0.) + q - e, deck(0.) + q + e, deck(1.) + q + e, deck(1.) + q - e],
            Y,
            0xf9bb8447,
            &[shade(0.), shade(0.), shade(1.), shade(1.)],
        );
        for k in [-1., 1.] {
            let edge = |u: f32| deck(u) + breadth * k * 0.021;
            let foot = |u: f32| edge(u) - Y * (0.083 - 0.077 * (u * TAU * 0.5).sin());
            b.beam(edge(0.) + q, edge(1.) + q, 0.005, SUN);
            b.beam(edge(0.) - Y * 0.003, edge(1.) - Y * 0.003, 0.006, BRASS);
            for j in 0..10 {
                let u = j as f32 * 0.1;
                b.beam(edge(u) + q, foot(u), 0.004, CREAM);
                b.beam(foot(u), foot(u + 0.1), 0.007, BRASS);
            }
        }
    }
    for (i, &(_, _, r)) in DISTRICTS.iter().enumerate() {
        let q = seat(i);
        let size = if i == 9 { 0.104 } else { r * 0.0124 };
        let height = q.y - origin.y;
        // Hammered, tapered cliffs with three different profiles. The
        // high points line up with the small brass ferrules on the rim.
        for j in 0..28 {
            let profile = |k: usize, t: f32| {
                let angle = circle(k, 28);
                let lobe = (angle * 5. + i as f32 * 0.71).sin();
                let cut = (angle * 9. - i as f32).cos();
                let width = 0.23 + 0.72 * t.sqrt() + (0.087 * lobe + 0.043 * cut) * (1. - t);
                q - Y * height * (1. - t) + rad(angle) * size * width
            };
            for (lo, hi) in [(0.,0.22),(0.22,0.68),(0.68,0.91)] {
                let a = profile(j, lo);
                let b0 = profile(j+1, lo);
                let c = profile(j+1, hi);
                let colour = if (j+i)%5 == 1 { VERDIGRIS } else { MARBLE };
                b.poly(&[a,b0,c,profile(j,hi)], (b0-a).cross(c-a).normalize_or(Y), colour);
            }
        }
        let rim = q - Y * height * 0.105;
        b.drum(rim, size, height * 0.105, 48, VERDIGRIS);
        b.ring(rim, size * 0.968, 0.006, 0.004, 48, BRONZE);
        b.ring(q, size * 0.923, 0.006, 0.008, 48, BRASS);
        b.drum(q, size * 0.411, 0.039, 24, BRONZE);
        let h = match i {
            1 => 0.223,
            2 => 0.311,
            9 => 0.135,
            _ => 0.114,
        };
        domain(b, q, i, size, z, x);
        if i == 2 {
            diamond(b, q + Y * 0.242, 0.038, 0.153, i);
        } else {
            diamond(b, q + Y * 0.039, size * 0.341, h, i);
        }
        // Matching stations on the outside rim register the same visits.
        let notch = origin + rad(AT + circle(i, 12)) * 1.3369;
        diamond(b, notch + Y * 0.017, 0.025, 0.041, i);
    }
}

// The model uses the real districts, not a second discovery table. Small
// pieces in brass and tinted ivory recall the silhouettes visible outside.
const CREAM: u32 = 0x02ecd09e;
const MINT: u32 = 0x0387c59a;
const GREEN: u32 = 0x035c989a;
const ROSE: u32 = 0x03e3988c;
const BLUE: u32 = 0x0436577b;
const SUN: u32 = 0x03ffe6ae;
const RUST: u32 = 0x03da6d42;
const INK: u32 = 0x041b2837;
const TAU: f32 = std::f32::consts::TAU;

fn house(b: &mut Builder, p: Vec3, a: f32, s: f32, high: f32, roof: u32) {
    let d = rad(a);
    let x = Y.cross(d);
    b.course(p, a, high, s, s * 0.933, 0.007, CREAM);
    let q = p + Y * high;
    b.bx(q + Y * 0.004, vec3(s * 1.183, 0.009, s * 1.167), a, BRONZE);
    for k in [-1., 1.] {
        let e = q + Y * 0.008 + d * (k * s * 0.607);
        let t = q + Y * s * 0.678;
        let l = x * s * 0.596;
        let normal = (d * k + Y).normalize();
        let tile = |u: f32, v: f32| e.lerp(t, v) + l * u;
        for row in 0..4 {
            let v = row as f32 * 0.25;
            let a = tile(-1.,v);
            let b0 = tile(1.,v);
            let ridge = normal * (s * 0.028);
            b.poly(&[a+ridge, b0+ridge, tile(1.,v+0.25), tile(-1.,v+0.25)], normal,
                tint(roof, 0.91 + row as f32 * 0.047));
            b.poly(&[a,b0,b0+ridge,a+ridge], d*k, BRONZE);
        }
        for j in [-1., 1.] {
            let post = p + d * (k * s * 0.481) + x * (s * 0.453 * j);
            b.beam(post, post + Y * high, 0.003, BRONZE);
        }
        b.beam(e-l, e+l, 0.0038, BRASS);
        b.poly(&[t + l * k, q + x * (k * s * 0.594) - d * s * 0.547, e + l * k], k * x, CREAM);
        let w = p + Y * (high * 0.49) + d * (s * 0.48 * k);
        b.panel(w, x * s * 0.124, Y * high * 0.297, INK, 1., 1.);
        for dir in [-1., 1.] {
            let window = w + x * dir * s * 0.287 + Y * 0.004;
            b.panel(window, x * s * 0.096, Y * high * 0.18, INK, 1., 1.);
            let glass = window + d * k * 0.001;
            b.panel(glass, x * s * 0.073, Y * high * 0.153, 0x11e1ab67, 1., 1.);
            b.beam(glass - Y * high * 0.16, glass + Y * high * 0.16, 0.0016, BRONZE);
        }
    }
    b.beam(q + Y * s * 0.689 - x * s * 0.612, q + Y * s * 0.689 + x * s * 0.612, 0.004, SUN);
    b.bx(q + x * s * 0.232 + d * s * 0.253 + Y * s * 0.491, vec3(0.011, s * 0.609, 0.011), a, BRONZE);
}

fn willow(b: &mut Builder, foot: Vec3, h: f32, c: u32) {
    let top = foot + Y * h;
    b.cone(foot, 0.009, 0.004, h, 7, BRONZE);
    for j in 0..5 {
        let d = rad(circle(j, 5));
        let pos = top + d * h * 0.171 - Y * h * (0.118 + 0.211 * ((j % 2) as f32));
        b.cone(pos, h * 0.313, h * 0.247, h * 0.181, 7, c);
        b.cone(pos + Y * h * 0.181, h * 0.247, 0.002, h * 0.151, 7, MINT);
        b.cone(pos - Y * h * 0.168, h * 0.157, h * 0.309, h * 0.168, 7, c);
    }
}
fn rotunda(b: &mut Builder, p: Vec3, r: f32, h: f32, open: bool) {
    for j in 0..8 {
        let u = rad(circle(j, 8));
        let root = p + u * r;
        b.drum(root, 0.006, h, 6, CREAM);
        b.drum(root + Y * (h - 0.015), 0.009, 0.015, 6, SUN);
        b.drum(root, 0.009, 0.015, 6, BRASS);
        if open {
            b.arc(p + Y * h, u, Y, r - 0.003, r + 0.003, 0.006, 0.0, TAU * 0.25, 9, BRASS);
        }
    }
    b.ring(p + Y * h, r, 0.023, 0.011, 24, SUN);
    if !open {
        let base = p + Y * (h + 0.011);
        for j in 0..5 {
            let t = j as f32 * 0.2;
            let radius = |x: f32| r * (1.16 - 0.414 * x - 0.57 * x*x);
            b.cone(base + Y * t * r, radius(t), radius(t+0.2), r * 0.2, 24, GREEN);
        }
        for j in 0..8 {
            let spoke = rad(circle(j,8));
            let point = |k: f32| base + Y * k * r + spoke * r * (1.16 - 0.414*k - 0.57*k*k);
            for m in 0..5 {
                b.beam(point(m as f32*0.2),point((m+1) as f32*0.2),0.0028,BRASS);
            }
        }
        b.drum(base + Y*r,0.011,0.018,12,BRASS);
        b.crystal(base + Y*(r+0.016),0.008,0.023,SUN);
    }
}
fn domain(b: &mut Builder, q: Vec3, i: usize, r: f32, d: Vec3, x: Vec3) {
    let at = |u: f32, v: f32| q + r * (u * x + v * d);
    match i {
        0 => {
            // Quay and the twin banner posts.
            let o = q - d * r * 0.293;
            b.arc(o + Y * 0.081, x, Y, 0.09, 0.106, 0.016, 0., TAU * 0.5, 19, BRASS);
            b.arc(o + Y * 0.081, x, Y, 0.078, 0.089, 0.018, 0., TAU * 0.5, 19, GREEN);
            for k in [-1., 1.] {
                let p = o + x * k * 0.093;
                b.drum(p, 0.023, 0.087, 8, CREAM);
                b.cone(p + Y * 0.085, 0.029, 0., 0.062, 6, GREEN);
                b.bx(p - d * 0.021 + Y * 0.062, vec3(0.019, 0.063, 0.006), AT, BLUE);
            }
        }
        1 => {
            b.drum(q, 0.119, 0.026, 20, BLUE);
            b.ring(q + Y * 0.027, 0.117, 0.017, 0.009, 24, SUN);
            for j in 0..12 {
                let p = q + rad(circle(j, 12)) * r * 0.749;
                b.drum(p, 0.014, 0.008, 12, BRASS);
                b.drum(p + Y * 0.008, 0.01, 0.003, 12, BLUE);
            }
        }
        2 => {
            // The banded tower and both arms of its great dial.
            b.cone(q, 0.071, 0.041, 0.237, 12, CREAM);
            b.drum(q + Y * 0.211, 0.063, 0.024, 12, BRASS);
            b.drum(q + Y * 0.233, 0.046, 0.016, 12, GREEN);
            for j in 0..10 {
                let y = q + rad(circle(j, 10)) * 0.043;
                b.drum(y + Y * 0.225, 0.005, 0.056, 6, BRONZE);
            }
            b.ring(q + Y * 0.281, 0.047, 0.009, 0.009, 12, SUN);
            b.arc(q + Y * 0.225, x, Y, 0.104, 0.118, 0.014, 0., TAU, 28, BRASS);
            b.arc(q + Y * 0.225, x, Y, 0.124, 0.128, 0.006, 0., TAU, 28, GREEN);
            for j in 0..8 {
                let p = q + rad(circle(j, 8)) * r * 0.749;
                b.cone(p, 0.024, 0.016, 0.085, 7, CREAM);
                b.cone(p + Y * 0.085, 0.021, 0.003, 0.061, 7, GREEN);
            }
        }
        3 => {
            for j in 0..4 {
                let a = AT + circle(j, 4) + 0.67;
                house(
                    b,
                    q + rad(a) * r * 0.627,
                    a + TAU * 0.5,
                    0.072,
                    if j % 2 == 0 { 0.072 } else { 0.091 },
                    if j % 2 == 0 { RUST } else { GREEN },
                );
            }
        }
        4 | 11 => {
            willow(b, at(-0.527, 0.305), 0.119, if i == 4 { ROSE } else { GREEN });
            willow(b, at(0.593, 0.213), 0.091, if i == 4 { GREEN } else { ROSE });
            b.drum(at(0., -0.306), r * 0.416, 0.01, 16, BLUE);
            b.ring(at(0., -0.306) + Y * 0.011, r * 0.41, 0.007, 0.005, 16, SUN);
        }
        5 | 6 => {
            house(b, at(-0.493, 0.03), AT - 0.671, 0.057, 0.073, if i == 5 { RUST } else { GREEN });
            house(b, at(0.342, 0.43), AT, 0.047, 0.051, BRONZE);
            b.drum(at(0.481, -0.322), 0.009, 0.118, 6, BRASS);
            b.crystal(at(0.481, -0.322) + Y * 0.115, 0.017, 0.039, SUN);
        }
        7 => {
            willow(b, at(-0.53, 0.273), 0.095, ROSE);
            willow(b, at(0.53, -0.291), 0.088, GREEN);
            b.arc(q, x, Y, r * 0.791, r * 0.891, 0.019, 0., TAU * 0.5, 14, SUN);
        }
        8 => {
            let base = at(0., 0.301);
            b.cone(base, 0.033, 0.023, 0.123, 10, CREAM);
            b.cone(base + Y * 0.123, 0.029, 0., 0.039, 10, RUST);
            let hub = base + Y * 0.107 - d * 0.034;
            b.beam(base + Y * 0.107, hub - d * 0.012, 0.011, BRASS);
            b.ring(base + Y * 0.043, 0.031, 0.004, 0.008, 16, BRONZE);
            for j in 0..4 {
                let t = circle(j, 4) + 0.49;
                let ray = x * t.sin() + Y * t.cos();
                let side = x * t.cos() - Y * t.sin();
                b.beam(hub, hub + ray * 0.093, 0.004, SUN);
                b.panel(hub + ray * 0.059 + side * 0.009, ray * 0.032, side * 0.009, CREAM, 1., 1.);
            }
        }
        9 => rotunda(b, q, r * 0.697, 0.129, true),
        _ => rotunda(b, q, r * 0.627, 0.092, false),
    }
}
