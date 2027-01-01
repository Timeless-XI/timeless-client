//! Two small joints per digit. The relief and the little nail plates
//! live on the same continuous surface as the palm. Blend across webs.
//! These joints are appended to a resident's private rig in memory.
//! Their parent-relative rest frame is recovered from the same idle
//! pose in which the sculpt was measured.
use super::*;
use crate::dat::character::{self, Animation, Bone, Channel, Character, Track};
use crate::render::anim::{AnimSrc, JobLayer};
use glam::Quat;
pub(super) struct Hand {
    first: usize,
    axes: Vec<Vec3>,
}
const TABLE: [&[u8]; 8] = [
    include_bytes!("watch-coats/1.tnd"),
    include_bytes!("watch-coats/2.tnd"),
    include_bytes!("watch-coats/3.tnd"),
    include_bytes!("watch-coats/4.tnd"),
    include_bytes!("watch-coats/5.tnd"),
    include_bytes!("watch-coats/6.tnd"),
    include_bytes!("watch-coats/7.tnd"),
    include_bytes!("watch-coats/8.tnd"),
];
pub(super) fn extend(ch: &mut Character, i: usize) -> Option<Hand> {
    let first = ch.skeleton.bones.len();
    if first + 20 >= 255 {
        return None;
    }
    let data = TABLE[i.checked_sub(1)?];
    if data.len() != 26 * 20 {
        return None;
    }
    let idle = ch.find_animations("idl");
    let mut frame = character::pose(&ch.skeleton, &idle.iter().map(|&a| (a, 0.)).collect::<Vec<_>>());
    let mut axes = vec![];
    let mut bones = vec![];
    for (j, row) in data.chunks_exact(26).enumerate() {
        let parent = u16::from_le_bytes([row[0], row[1]]) as usize;
        if (j % 2 == 1 && parent + 1 != first + j) || (j % 2 == 0 && parent >= first) {
            return None;
        }
        let x = |k: usize| f32::from_le_bytes(row[k..k + 4].try_into().unwrap());
        let pivot = vec3(x(2), x(6), x(10));
        let axis = vec3(x(14), x(18), x(22)).try_normalize()?;
        let xf = *frame.get(parent)?;
        let pos = (xf.q.conjugate() * (pivot - xf.t)) / xf.s;
        if !pos.is_finite() || pos.length() > 0.342 {
            return None;
        }
        axes.push(xf.q.conjugate() * axis);
        bones.push(Bone { parent, pos, rot: Quat::IDENTITY, term: 0 });
        frame.push(character::BoneXf { t: pivot, ..xf });
    }
    ch.skeleton.bones.extend(bones);
    Some(Hand { first, axes })
}
fn smooth(t: f32) -> f32 {
    let h = t.clamp(0., 1.);
    h * h * (3. - 2. * h)
}
fn arc(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    smooth((t - a) / (b - a)) * smooth((d - t) / (d - c))
}
fn strength(role: usize, j: usize, m: usize, t: f32, duration: f32) -> f32 {
    let left = j >= 10;
    let digit = (j % 10) / 2;
    let knuckle = j % 2 == 0;
    let b = digit as f32;
    let x = if knuckle { 0.67 } else { 1. };
    let thumb = digit == 0;
    let k = b * 0.072 + if left { 0.14 } else { 0. };
    if m == 2 && !left {
        // The thumb and the first finger open before the hand reaches
        // the heart, then relax against the cloth in order.
        let early = arc(t, 0.16 + k, 1.92 + k, 4.72 + k, 7.32 + k);
        let settle = arc(t, 2.41 - k, 3.43 + k, 5.26 - k, 6.46 - k);
        if thumb {
            return x * (-0.052 * early + 0.041 * settle);
        }
        let spread = if role == 4 { 0.343 } else { 0.201 };
        return x * (-(spread + 0.023 * b) * early + 0.084 * settle);
    }
    if m == 1 && left == matches!(role, 1 | 5 | 7) {
        let open = arc(t, 0.19 + k, 1.09 + k, 2.48 + k, 3.71 + k);
        let curl = arc(t, 1.11 + k, 1.67 + k, 2.09 + k, 2.69 + k);
        let fingers = match role {
            1 => -0.252 * open + 0.089 * curl,
            2 => -0.219 * open + 0.045 * curl,
            3 => (if digit == 1 { -0.297 } else { 0.157 }) * open + 0.049 * curl,
            4 => 0.238 * open + 0.071 * curl,
            5 => 0.195 * open - 0.414 * curl,
            6 => (if digit <= 1 { 0.057 } else { 0.268 }) * open + 0.081 * curl,
            7 => -0.195 * open + 0.038 * curl,
            _ => -0.218 * open + 0.106 * curl,
        };
        return if thumb { 0.32 * fingers } else { x * fingers };
    }
    if m == 3 {
        let rest = 0.026 * (8.111 * k + 1.618 * t).sin();
        let first = digit == 1;
        let pair = first || digit == 2;
        let flex = match (role, left) {
            (1, true) => -0.218 * arc(t, 1.04 + k, 2.664 + k, 5.071, 6.714 + k),
            (2, false) => {
                -0.236 * arc(t, 0.913 + k, 2.617 + k, 4.93 - k, 6.924 + k)
                    + 0.193 * arc(t, 3.268 + k, 3.811 + k, 4.397 + k, 5.415 + k)
            }
            (3, false) => {
                (if first {
                    -0.342
                } else if thumb {
                    -0.082
                } else {
                    0.391
                }) * arc(t, 1.384 + k, 2.753 + k, 4.636, 6.243 - k)
                    + if first { 0.19 * arc(t, 3.09, 3.426, 3.69, 3.983) } else { 0. }
            }
            (4, false) => (if pair { -0.448 } else { 0.113 }) * arc(t, 0.67 + k, 1.807 + k, 5.206 + k, 6.762 + k),
            (5, true) => {
                0.317 * arc(t, 0.536 + k, 1.671 + k, 2.784 + k, 3.137 + k)
                    - 0.368 * arc(t, 2.743 + k, 3.121 + k, 3.864 + k, 5.664 + k)
            }
            (6, true) => -0.251 * arc(t, 0.498 + k, 2.017 + k, 5.219 + k, 6.841 + k),
            (6, false) => {
                (if first {
                    -0.292
                } else if thumb {
                    0.004
                } else {
                    0.384
                }) * arc(t, 1.204 + k, 2.664 + k, 5.137, 6.681 + k)
            }
            (7, true) => {
                -0.271 * arc(t, 0.837 + k, 2.394 + k, 4.912 + k, 6.897 + k)
                    + 0.373 * arc(t, 3.679 - k, 4.219 - k, 4.437 + k, 5.719 + k)
            }
            (8, false) => {
                -0.276 * arc(t, 0.49 + k, 1.931 + k, 4.981 + k, 6.107 + k)
                    + 0.297 * arc(t, 2.439 + k, 3.041 + k, 3.39 + k, 4.47 + k)
            }
            _ => rest,
        };
        return if thumb { 0.343 * flex } else { x * flex };
    }
    // Starting any other action blends the independent movement away.
    if m != 0 {
        return 0.;
    }
    let phase = (t / duration) * std::f32::consts::TAU;
    let seed = 0.272 * b + 1.67 * role as f32 + if left { 2.43 } else { 0. };
    let motion = 0.048 * (phase * 3. + seed).sin()
        + 0.033 * (phase * 2. + seed * 1.27).sin()
        + 0.017 * (phase * 7. + seed).sin();
    x * motion * if thumb { 0.41 } else { 1. }
}
pub(super) fn key(ch: &mut Character, i: usize, hand: Hand) {
    let frames = 510 + ((i * 59) % 182);
    for (m, (name, frames)) in [("flx0", frames), ("flx1", 126), ("flx2", 240), ("flx3", 234)].into_iter().enumerate() {
        let mut tracks = vec![];
        for (j, &axis) in hand.axes.iter().enumerate() {
            let mut q: [Vec<f32>; 4] = std::array::from_fn(|_| Vec::with_capacity(frames + 1));
            for k in 0..=frames {
                let r = strength(i, j, m, k as f32 / 30., frames as f32 / 30.);
                let turn = Quat::from_axis_angle(axis, r);
                for (v, c) in q.iter_mut().zip(turn.to_array()) {
                    v.push(c)
                }
            }
            tracks.push(Track {
                bone: hand.first + j,
                rot: q.map(Channel::Keys),
                trans: [0.; 3].map(Channel::Const),
                scale: [1.; 3].map(Channel::Const),
            });
        }
        ch.animations.push(Animation {
            name: name.into(),
            frames: frames as u16,
            speed: 1.,
            tracks: tracks.into(),
            unkeyed: vec![].into(),
        });
    }
}
pub fn play<'a>(ch: &'a Character, t: f32, layers: &mut Vec<JobLayer<'a>>) {
    let cue = layers.last().and_then(|l| {
        if let AnimSrc::Model(a) = l.src { Some((ch.animations.get(a)?.name.as_str(), l.frame)) } else { None }
    });
    let (name, time) = match cue {
        Some(("sig0", f)) => ("flx1", f),
        Some(("vow0", f)) => ("flx2", f),
        Some(("day0", f)) => ("flx3", f),
        _ => ("flx0", t * 30.),
    };
    let Some((i, a)) = ch.animations.iter().enumerate().find(|(_, a)| a.name == name) else { return };
    layers.push(JobLayer {
        src: AnimSrc::Model(i),
        frame: time.rem_euclid(a.frames as f32),
        weight: 1.,
        start: true,
        over: if name == "flx0" { 0 } else { 1 },
    });
}
