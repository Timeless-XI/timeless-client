//! Individual paving stones for the treads of the sixteen bridges. The
//! visitor walks on the same ramp; only the visible masonry is segmented.
//! Broken joints keep the bond continuous across the central walk.
use super::mesh::*;
use glam::Vec3;
const Y: Vec3 = Vec3::Y;
const CALCITE: u32 = 0x01d4c9b8;
const SHELL: u32 = 0x01dacdb4;
const GREY: u32 = 0x01a8a598;
const WEATHER: u32 = 0x019d9c93;
const MORTAR: u32 = 0x016e6e62;
const KEY: u32 = 0x03886442;
const BRASS: u32 = 0x03ecbe79;

fn flake(b: &mut Builder, base: Vec3, r: f32, angle: f32, cream: bool) {
    let d = rad(angle);
    let u = Y.cross(d);
    let h = d * r;
    let w = u * (r * 0.41);
    let stem = base - h * 0.68;
    let tip = base + h * 0.69 + Y * r * 0.119;
    let c = if cream { 0x13eedeb8 } else { 0x13e19a91 };
    for side in [-1., 1.] {
        let mid = base + side * w * 0.796 + h * 0.136 + Y * r * 0.029;
        let t = tip + side * w * 0.463;
        b.poly(&[stem, mid, t, tip], (Y + side * u * 0.357).normalize(), tint(c, 0.98 + 0.071 * side));
    }
}

pub(super) fn stair(b: &mut Builder, centre: Vec3, row: usize, f: Vec3, side: Vec3, w: f32, depth: f32, yaw: f32) {
    let mut rng = Rng((centre.x * 48263. + centre.z * 7546.41).abs() as u32 | 1);
    let available = w - 1.316;
    let n = (available / 0.819).round() as usize;
    let end = available * 0.5;
    let course = available / n as f32;
    let half = depth * 0.5;
    let broken = row % 2 == 1;
    let count = if broken { n + 1 } else { n };
    let mut left = -end;
    let hue = if row % 6 == 0 {
        GREY
    } else if row % 3 == 2 {
        SHELL
    } else {
        CALCITE
    };
    // Body is slightly below both the inlaid borders and the paving.
    b.bx(centre - Y * 0.151, glam::vec3(w - 0.25, 0.299, depth + 0.002), yaw, if row % 4 == 0 { PALE } else { STONE });
    b.panel(centre, side * end, -f * half, MORTAR, 1., 1.);
    for j in 0..count {
        let right = if j + 1 == count {
            end
        } else {
            -end + (j as f32 + if broken { 0.5 } else { 1. }) * course + rng.range(-0.058, 0.067)
        };
        let shade = tint(hue, rng.range(0.917, 1.029));
        let s = (left + right) * 0.5;
        let point = centre + side * s;
        let width = right - left;
        let hx = width * 0.5 - 0.0043;
        let hz = half - 0.0041;
        let bevel = rng.range(0.008, 0.0189);
        let rise = rng.range(0.0066, 0.0113);
        let crown = point + Y * rise;
        let rim = |x: f32, z: f32, c: Vec3| {
            [c - side * x - f * z, c - side * x + f * z, c + side * x + f * z, c + side * x - f * z]
        };
        let under = rim(hx, hz, point - Y * 0.0019);
        let top = rim(hx - bevel, hz - bevel, crown);
        let sidewash = rng.range(0.927, 1.04);
        let face = tint(shade, sidewash);
        let code = if row % 3 == 0 { 71. } else { 73. };
        let uv = |x: f32, z: f32| [code + x, z];
        b.mapped(&top, Y, face, &[uv(0., 0.), uv(0., 1.), uv(1., 1.), uv(1., 0.)]);
        for k in 0..4 {
            let next = (k + 1) % 4;
            let d = [-side, f, side, -f][k];
            let n = (d * rise + bevel * Y).normalize_or(Y);
            b.poly(&[under[k], top[k], top[next], under[next]], n, tint(shade, 0.823));
        }
        // Occasional copper dog bridging a split joint. Never an arrow
        // or another emblem competing with the procession of lanterns.
        if j > 0 && rng.next() < 0.054 {
            let distance = rng.range(-0.098, 0.119);
            let c = centre + side * left + f * distance + Y * 0.0138;
            for k in [-1., 1.] {
                let end = c + side * k * 0.089;
                b.poly(&[c - f * 0.009, c + f * 0.009, end + f * 0.027, end - f * 0.027], Y, KEY);
                b.poly(
                    &[
                        end - f * 0.024,
                        end + f * 0.024,
                        end + side * k * 0.012 + f * 0.027,
                        end + side * k * 0.012 - f * 0.027,
                    ],
                    Y,
                    BRASS,
                );
            }
        }
        left = right;
    }
    for k in [-1., 1.] {
        let border = centre + side * k * (end + 0.015) + Y * 0.0087;
        b.box_axes(border, side * 0.013, Y * 0.003, f * (half - 0.004), WEATHER);
        if centre.x.abs() > 12. && rng.next() < 0.431 {
            for _ in 0..4 {
                let p = border + f * rng.range(-0.183, 0.187) - side * k * rng.range(0.032, 0.587) + Y * 0.011;
                flake(b, p, rng.range(0.023, 0.057), rng.angle(), centre.x > 0.);
            }
        }
    }
}
