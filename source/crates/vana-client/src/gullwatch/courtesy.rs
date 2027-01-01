//! Upper-body motion layered over the installed idle. The lower body,
//! breathing and planted soles keep their usual animation throughout.
//! Only residents, never the player or the Keeper on the stair, use this.
use super::*;
use crate::dat::character::{self, Animation, Channel, Character, Track};
use crate::render::anim::{AnimSrc, JobLayer};
use glam::Quat;
fn ease(x: f32) -> f32 {
    let u = x.clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn curve(t: f32, start: f32, hold: f32, release: f32, finish: f32) -> f32 {
    ease((t - start) / (hold - start)) * ease((finish - t) / (finish - release))
}
pub(super) fn reach(ch: &Character, point: usize) -> Option<[usize; 3]> {
    let mut b = ch.skeleton.points.get(point)?.0 as usize;
    let mut chain = Vec::new();
    let transforms = character::pose(&ch.skeleton, &[]);
    // Some hands have an extra twist joint. Select the elbow and
    // shoulder by physical separation instead of a shared index.
    for _ in 0..8 {
        let parent = ch.skeleton.bones.get(b)?.parent;
        if parent == 0 {
            break;
        }
        let d = transforms.get(parent)?.t.distance(transforms.get(b)?.t);
        if d > 0.014 {
            chain.push((parent, d));
        }
        b = parent;
    }
    if chain.len() < 3 {
        return None;
    }
    let total = chain.iter().take(4).map(|x| x.1).sum::<f32>();
    let wrist = chain[0].0;
    let arm = chain.iter().skip(1).position(|&(_, len)| len > 0.179 * total)? + 1;
    Some([chain.get(arm + 1)?.0, chain[arm].0, wrist])
}
pub fn make(ch: &mut Character, i: usize) {
    if !(1..=8).contains(&i) {
        return;
    }
    let idle = ch.find_animations("idl");
    let Some(&(head, _)) = ch.skeleton.points.get(3) else { return };
    let parent = head as usize;
    let pose = character::pose(&ch.skeleton, &idle.iter().map(|&a| (a, 0.)).collect::<Vec<_>>());
    let mut tracks = vec![];
    let left = if matches!(i, 1 | 5 | 7) { 127 } else { 126 };
    // A greeting, in the arm's neutral frame. X is front, Y points down.
    // Maera waves, Oriel presents a hand, Iorin shades the little lamp,
    // Copper counts the beat, Kekeli skips a pebble, Nara writes a line,
    // Avelain sights the horizon and Tem feels for rain.
    let (shoulder, bend, fold, wrist, tilt) = match i {
        1 => (0.639, 1.787, 0.192, 0.61, 0.072),
        2 => (0.334, 0.842, 0.268, 0.067, 0.079),
        3 => (0.374, 0.853, 0.548, 0.292, 0.141),
        4 => (0.132, 0.973, 0.398, 0.21, 0.078),
        5 => (0.531, 0.371, 0.208, 0.121, 0.091),
        6 => (0.351, 1.282, 0.407, 0.101, 0.133),
        7 => (1.14, 1.338, 0.441, 0.41, 0.086),
        _ => (0.382, 0.923, 0.16, 0.137, 0.122),
    };
    let Some(chain) = reach(ch, left) else { return };
    let sign = if left == 126 { 1. } else { -1. };
    let mut plan = vec![(parent, 0usize, 1.), (chain[0], 1, sign), (chain[1], 2, sign), (chain[2], 3, sign)];
    if matches!(i, 3 | 6 | 8) {
        if let Some(b) = reach(ch, 253 - left) {
            plan.extend([(b[0], 4, -sign), (b[1], 5, -sign), (b[2], 6, -sign)]);
        }
    }
    let wave = (i == 1 && pose.len() > 77).then(|| {
        pastimes::quay_wave(chain.map(|j| pose[j].t), [75, 76, 77].map(|j| pose[j].t))
    });
    for (joint, part, side) in plan {
        let Some(bone) = ch.skeleton.bones.get(joint) else { continue };
        let rest = idle
            .iter()
            .rev()
            .find_map(|a| a.tracks.iter().find(|q| q.bone == joint))
            .map_or((Quat::IDENTITY, Vec3::ZERO, Vec3::ONE), |tr| tr.sample(0.));
        let basis = pose[bone.parent].q;
        let mut keys: [Vec<f32>; 4] = std::array::from_fn(|_| Vec::with_capacity(127));
        let mut previous = rest.0;
        for n in 0..=126 {
            let t = n as f32 / 30.;
            let hand = curve(t, 0.23, 1.29, 2.41, 3.946);
            let lift = curve(t, 0.071, 1.015, 2.414, 3.72);
            let soft = curve(t, 0.624, 1.351, 2.669, 3.881);
            let dip = curve(t, 0.074, 0.771, 0.869, 1.79);
            let tick = (t * 7.719).sin() * curve(t, 1.04, 1.38, 2.39, 2.84);
            let turn = match part {
                0 => vec3(
                    -0.031 * dip,
                    0.064 * sign * hand,
                    tilt * dip + if matches!(i, 3 | 6) { 0.148 * soft } else { 0. },
                ),
                1 => vec3(0.132 * side * lift, 0., -lift * shoulder - if i == 5 { 0.243 * tick } else { 0. }),
                2 => vec3(
                    -0.197 * side * hand,
                    side * hand * fold,
                    -bend * hand - if i == 4 { 0.076 * tick } else { 0. },
                ),
                3 => vec3(
                    side * tick * if i == 1 { 0.291 } else { 0.063 },
                    side * soft * 0.149,
                    -wrist * soft + if i == 4 { 0.101 * tick } else { 0. },
                ),
                4 => vec3(0.091 * side * lift, 0., -0.176 * lift),
                5 => vec3(-0.168 * side * hand, 0.26 * side * hand, if i == 8 { -0.615 } else { -0.801 } * hand),
                _ => vec3(0.136 * side * soft, 0., -0.18 * soft),
            };
            let arc = if let Some(wave) = &wave && (1..=3).contains(&part) {
                wave[n][part - 1]
            } else {
                Quat::from_rotation_y(turn.y) * Quat::from_rotation_x(turn.x) * Quat::from_rotation_z(turn.z)
            };
            let mut local = (basis.conjugate() * arc * basis * rest.0).normalize();
            if local.dot(previous) < 0. { local = -local; }
            previous = local;
            for (k, value) in keys.iter_mut().zip(local.to_array()) {
                k.push(value)
            }
        }
        tracks.push(Track {
            bone: joint,
            rot: keys.map(Channel::Keys),
            trans: rest.1.to_array().map(Channel::Const),
            scale: rest.2.to_array().map(Channel::Const),
        });
    }
    ch.animations.push(Animation {
        name: "sig0".into(),
        frames: 126,
        speed: 1.,
        tracks: tracks.into(),
        unkeyed: Vec::new().into(),
    });
}
pub fn play<'a>(
    layers: &mut Vec<JobLayer<'a>>,
    ch: &'a Character,
    v: &Greeting,
    i: usize,
    t: f32,
    sitter: Option<(usize, f32)>,
    turn: [f32; 3],
    notice: welcome::Notice,
) -> f32 {
    if i == 0 || i > 8 {
        return 0.;
    }
    let Some((k, _)) = ch.animations.iter().enumerate().find(|(_, a)| a.name == "sig0") else { return 0. };
    let near = v.speaking;
    let glimpse = sitter.filter(|(j, _)| *j == i).map(|(_, q)| q);
    let clock = pastimes::schedule(i, t);
    if notice.present && !near && turn[2] > 0. && turn[1] < 2.0 {
        return pastimes::play(layers, ch, clock, notice.routine * (1. - ease(turn[1] * 0.5)));
    }
    if !near && let Some(weight) = observance::play(layers, ch, i, turn) {
        return weight;
    }
    if !near && glimpse.is_some_and(|v| v < 0.) {
        return pastimes::play(layers, ch, t - v.salute, 1.);
    }
    let (at, strength) = if notice.present {
        if let Some(time) = notice.greet {
            (time, if notice.known { 1. } else { 0.916 })
        } else {
            return pastimes::play(layers, ch, clock, notice.routine);
        }
    } else if near {
        ((v.time - v.salute).max(0.).rem_euclid(21.4), 0.934)
    } else if glimpse.is_some() {
        (t - v.salute, [0., 0.969, 0.924, 0.885, 0.86, 0.972, 0.963, 1., 0.926][i])
    } else {
        return pastimes::play(layers, ch, clock, 1.);
    };
    if !(0.0..4.19).contains(&at) {
        return 0.;
    }
    layers.push(JobLayer { src: AnimSrc::Model(k), frame: at * 30., weight: 1., start: true, over: 1 });
    strength * curve(at, 0., 0.793, 3.12, 4.18)
}
