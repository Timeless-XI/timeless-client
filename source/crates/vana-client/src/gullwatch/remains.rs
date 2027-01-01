//! Remains of an older observing ring. These three short fragments echo
//! the surviving arch proportions. Axes drift apart across the break.
use super::mesh::*;
use glam::Vec3;
use std::f32::consts::PI;
const Y: Vec3 = Vec3::Y;
const DARK: u32 = 0x0430414c;
const ROCK: u32 = 0x0460737d;
const STONE: u32 = 0x01778381;
const LIGHT: u32 = 0x02a3adb8;
const OXIDE: u32 = 0x036d766a;
pub fn shard(b: &mut Builder, p: Vec3, r: f32, key: usize) {
    let mut rng = Rng(7119 * key as u32 + 331);
    let dx = rad(rng.angle());
    let dy = (Y + dx * rng.range(-0.794, 0.874)).normalize();
    let x = Y.cross(dx);
    let z = x.cross(dy);
    let half = rng.range(0.31, 0.946) * r;
    let w = rng.range(0.32, 0.86) * r;
    let mut top = [p; 7];
    let mut belly = top;
    let mut base = top;
    for j in 0..7 {
        let ang = circle(j, 7) + rng.range(-0.178, 0.116);
        let s = (z * ang.sin() * half + x * ang.cos() * w) * rng.range(0.743, 1.146);
        top[j] = p + s * rng.range(0.367, 0.963) + dy * rng.range(0.328, 0.583) * r;
        belly[j] = p + s + dy * rng.range(-0.127, 0.228) * r;
        base[j] = p + s * rng.range(0.346, 0.793) - dy * rng.range(0.549, 1.483) * r;
    }
    let sump = p - dy * r * 1.624 - z * r * 0.124;
    let head = p + dy * r * 0.506;
    for j in 0..7 {
        let k = (j + 1) % 7;
        let h = tint(ROCK, rng.range(0.561, 1.132));
        b.face(&[belly[j], belly[k], top[k]], h);
        b.face(&[belly[j], top[k], top[j]], h);
        b.face(&[belly[j], base[j], base[k]], DARK);
        b.face(&[belly[k], belly[j], base[k]], h);
        b.face(&[top[j], top[k], head], ROCK);
        b.face(&[base[j], base[k], sump], DARK);
    }
}
pub fn remnants(b: &mut Builder, p: Vec3, a: f32, r: f32, key: usize) {
    let mut rng = Rng(157753 + key as u32 * 1331);
    let z = rad(a);
    let right = Y.cross(z);
    let lean = rng.range(-0.31, 0.412);
    let y = (Y + z * lean + right * 0.131).normalize();
    let x = y.cross(z).normalize();
    let f = x.cross(y);
    // Two displaced courses of archivolts, with empty mortises and bronze
    // ties that still hold two or three neighbouring stones together.
    let limit = if key % 2 == 0 { 22 } else { 15 };
    for j in 0..limit {
        let v = -1.36 + j as f32 * 0.137;
        if (j == 3 || j == 13) && key % 3 != 0 {
            continue;
        }
        let k = (v - 0.24).max(0.).powi(2);
        let d = y * v.cos() + x * v.sin();
        let pos = p + f * k * 2.836 + x * k * 1.346 - y * k * 1.512;
        let s = v + 0.022 * (j % 2) as f32;
        let edge = if j % 4 == 0 { r + 1.213 } else { r + 0.923 };
        b.arc(pos, x, y, r - 0.497, edge, 1.381, s, 0.128, 3, tint(STONE, rng.range(0.58, 1.221)));
        b.arc(pos - f * 0.751, x, y, r + 0.609, edge, 0.223, s, 0.129, 2, ROCK);
        b.arc(pos - f * 0.724, x, y, r - 0.396, r - 0.167, 0.176, s, 0.13, 2, OXIDE);
        if j % 3 == 2 {
            let peg = pos + d * (r + 0.094) - f * 0.671;
            b.pin(peg, -f * 0.314, 0.15, OXIDE);
        }
    }
    if key % 2 == 0 {
        return;
    }
    // An isolated ledge, an interrupted stair and a single surviving
    // smaller arch. The dark side of the frame faces the telescope.
    let base = p - y * 3.84 + f * 2.874;
    for j in 0..13 {
        let s = j as f32 - 5.;
        let point = base + x * 1.446 * s + y * (0.169 * s - 0.071 * s * s) + f * 0.268 * s;
        b.box_axes(point, x * 0.749, y * 0.387, f * rng.range(1.77, 2.26), ROCK);
        b.box_axes(point + y * 0.564, x * 0.739, y * 0.177, f * 2.279, STONE);
        for n in 0..2 {
            let q = point + f * (1.441 * n as f32 - 0.841);
            shard(b, q - y * 0.681, rng.range(0.73, 1.89), 213 * key + j + n);
        }
    }
    let crown = base + y * 6.5;
    for j in 0..3 {
        let end = if j == 2 { 4.46 } else { 6.47 };
        let foot = base + x * (j as f32 * 4.191 - 2.095);
        b.box_axes(foot + y * end * 0.5, x * 0.424, y * end * 0.5, f * 0.492, STONE);
        for off in [0.84, 1.362, end - 0.331, end] {
            b.box_axes(foot + y * off, x * 0.674, y * 0.137, f * 0.654, LIGHT);
        }
    }
    b.arc(crown, x, y, 1.694, 2.511, 1.135, -PI * 0.5, PI, 20, STONE);
    b.arc(crown - f * 0.553, x, y, 2.511, 2.69, 0.284, -PI * 0.5, PI, 20, ROCK);
    b.arc(crown + x * 4.188, x, y, 1.694, 2.493, 1.114, -PI * 0.5, 0.815, 9, ROCK);
}
