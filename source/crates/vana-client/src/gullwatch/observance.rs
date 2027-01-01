//! The Keepers answer the glass together once at midnight. Each places
//! the right hand below their own badge, listens and lowers it again.
//! Paths are solved on the actual rig, including the Galka twist joint.
//! Only the arm is keyed. Legs, balance and breathing stay on the idle.
use super::*;
use crate::dat::character::{self, Animation, Channel, Character, Track};
use crate::render::anim::{AnimSrc, JobLayer};
use glam::Quat;
const FRAMES: usize = 240;
fn smooth(x: f32) -> f32 {
    let k = x.clamp(0., 1.);
    k * k * k * (10. - 15. * k + 6. * k * k)
}
fn solve(s: Vec3, e: Vec3, w: Vec3, _hand: Vec3, aim: Vec3, palm_pose: Quat, t: f32) -> [Quat; 3] {
    if t < 0.00001 {
        return [Quat::IDENTITY; 3];
    }
    let upper = e - s;
    let arm = w - e;
    let a = upper.length();
    let b = arm.length();
    let lift = (t * std::f32::consts::PI).sin();
    let flight = vec3(0.343, 0.004, 0.081) * ((a + b) * lift);
    let goal = w.lerp(aim, t) + flight;
    let direct = goal - s;
    let d = direct.length().clamp((a - b).abs() + 0.001, a + b - 0.002);
    let unit = direct.normalize_or(Vec3::X);
    let delta = (a * a - b * b + d * d) / (2. * d);
    let alt = (a * a - delta * delta).max(0.).sqrt();
    let normal = |v: Vec3| (v - unit * unit.dot(v)).normalize_or(Vec3::Z);
    let old = normal(upper);
    let pole = normal(vec3(0.02, 1., 0.83));
    let bend = normal(old.lerp(pole, smooth(t * 2.37)));
    let elbow = s + unit * delta + bend * alt;
    let wrist = s + unit * d;
    let arc = |p: Vec3, q: Vec3| Quat::from_rotation_arc(p.normalize_or(Vec3::X), q.normalize_or(Vec3::X));
    let shoulder = arc(upper, elbow - s);
    let fore = arc(shoulder * arm, wrist - elbow) * shoulder;
    let ease = smooth((t - 0.13) / 0.87);
    let palm = fore.slerp(palm_pose, ease);
    [shoulder, shoulder.conjugate() * fore, fore.conjugate() * palm]
}

pub(super) fn bind(ch: &mut Character, i: usize) {
    if !(1..=8).contains(&i) {
        return;
    }
    let Some(arm) = courtesy::reach(ch, 126) else { return };
    let idle = ch.find_animations("idl");
    let neutral = character::pose(&ch.skeleton, &idle.iter().map(|&a| (a, 0.)).collect::<Vec<_>>());
    let [shoulder, elbow, wrist] = arm.map(|j| neutral[j].t);
    let (bone, off) = ch.skeleton.points[126];
    let hand = neutral[bone as usize].at(off);
    if hand.distance(wrist) < 0.02 {
        return;
    }
    let (front, height, size, fall, yaw, _) = enamel::mount(i);
    let low = [0., 2.85, 2.86, 2.151, 3.06, 2.179, 2.93, 2.78, 2.89][i];
    let side = enamel::lateral(i);
    let pin = vec3(front, -height, side);
    let lateral = vec3(yaw, 0., 1.).normalize();
    let upright = vec3(1., -fall, -yaw).normalize();
    let down = lateral.cross(upright);
    let (j1, j2, thumb) = [
        (0, 0, 0),
        (61, 62, 60),
        (91, 92, 90),
        (25, 25, 24),
        (70, 71, 69),
        (25, 25, 24),
        (50, 51, 49),
        (64, 65, 63),
        (83, 84, 82),
    ][i];
    let delta = (neutral[j1].t + neutral[j2].t) * 0.5 - wrist;
    let spread = if j1 == j2 { neutral[thumb].t - wrist } else { neutral[j1].t - neutral[j2].t };
    // Orient the palm as well as the direction of the fingertips. This
    // keeps the thumb above the hand and accommodates each rest frame.
    let basis = |x: Vec3, y: Vec3| {
        let d = x.normalize();
        let z = d.cross(y).normalize();
        Quat::from_mat3(&glam::Mat3::from_cols(d, z.cross(d), z)).normalize()
    };
    let fitted = basis(delta, spread);
    let lift = if matches!(i, 3 | 5) { -0.103 } else { 0.185 };
    let facing = vec3(1., -fall * 0.27, -yaw).normalize();
    let finger = (-lateral - down * lift + facing * 0.163).normalize();
    let desired = basis(finger, (-facing).cross(finger));
    let palm_pose = (desired * fitted.conjugate()).normalize();
    // Bring the heel of the hand to the coat, leaving the drop free.
    let gap = [0., 0.701, 0.493, 0.872, 1.124, 0.902, 0.713, 0.662, 0.728][i];
    let offset = if matches!(i, 3 | 5) { 0.881 } else { 0.582 };
    let target = pin + (facing * gap + down * low + lateral * offset) * size;
    let aim = target - palm_pose * (delta * 0.792);
    let roll = upright;
    let mut turns: Vec<[Quat; 3]> = Vec::with_capacity(FRAMES + 1);
    for j in 0..=FRAMES {
        let t = j as f32 / 30.;
        let enter = if i == 5 { 1.797 } else { 2.49 + 0.17 * (i as f32).sin() };
        let k = smooth((t - 0.37) / enter) * (1. - smooth((t - 4.71) / 2.87));
        let breath = 0.027 * (t * 2.693 + 0.61 * i as f32).sin();
        let shift = (down * breath + roll * 0.32 * breath) * k * size;
        turns.push(solve(shoulder, elbow, wrist, hand, aim + shift, palm_pose, k));
    }
    let mut tracks = Vec::new();
    for (n, joint) in arm.into_iter().enumerate() {
        let bone = &ch.skeleton.bones[joint];
        let basis = neutral[bone.parent].q;
        let rest = (basis.conjugate() * neutral[joint].q * bone.rot.conjugate()).normalize();
        let (_, trans, scale) = idle
            .iter()
            .find_map(|a| a.tracks.iter().find(|tr| tr.bone == joint))
            .map_or((Quat::IDENTITY, Vec3::ZERO, Vec3::ONE), |tr| tr.sample(0.));
        let mut previous = rest;
        let mut keys: [Vec<f32>; 4] = std::array::from_fn(|_| Vec::with_capacity(FRAMES + 1));
        let mut fastest = 0f32;
        for rotation in &turns {
            let mut local = (basis.conjugate() * rotation[n] * basis * rest).normalize();
            if local.dot(previous) < 0. {
                local = -local;
            }
            fastest = fastest.max(local.angle_between(previous));
            previous = local;
            for (key, v) in keys.iter_mut().zip(local.to_array()) {
                key.push(v);
            }
        }
        if !fastest.is_finite() || fastest > 0.39 {
            println!("Watch: rejected arm {i} joint {joint}, discontinuity {fastest:.4}");
            return;
        }
        tracks.push(Track {
            bone: joint,
            rot: keys.map(Channel::Keys),
            trans: trans.to_array().map(Channel::Const),
            scale: scale.to_array().map(Channel::Const),
        });
    }
    let motion = Animation {
        name: "vow0".into(),
        frames: FRAMES as u16,
        speed: 1.,
        tracks: tracks.into(),
        unkeyed: Vec::new().into(),
    };
    let mut posed = idle.iter().map(|&a| (a, 0.)).collect::<Vec<_>>();
    posed.push((&motion, 109.));
    let base = posed
        .iter()
        .enumerate()
        .map(|(j, &(anim, frame))| character::PoseLayer {
            anim,
            frame,
            weight: 1.,
            start: true,
            over: if j == idle.len() { 1 } else { 0 },
        })
        .collect::<Vec<_>>();
    let check = character::pose_layers(&ch.skeleton, &base, [1., 0.], &[]);
    let refpoint = neutral[arm[2]].q.conjugate() * (delta * 0.792);
    let diff = check[arm[2]].at(refpoint) - target;
    println!(
        "Watch: keeper {i}, measured hand offset {:.1} mm, clasp separation {:.1} mm",
        diff.length() * 1000.,
        check[bone as usize].at(off).distance(pin) * 1000.
    );
    ch.animations.push(motion);
}
pub(super) fn time(i: usize, age: f32) -> f32 {
    // The Observatory gives the cue. The answer passes through the town.
    age - [0., 8.43, 7.63, 7.95, 8.17, 8.59, 8.03, 8.34, 8.72][i]
}
pub(super) fn play<'a>(layers: &mut Vec<JobLayer<'a>>, ch: &'a Character, i: usize, turn: [f32; 3]) -> Option<f32> {
    if turn[2] <= 0. || !(1..=8).contains(&i) {
        return None;
    }
    let age = time(i, turn[1]);
    let (k, _) = ch.animations.iter().enumerate().find(|(_, a)| a.name == "vow0")?;
    if age < 0. || age >= 7.999 {
        return Some(0.);
    }
    layers.push(JobLayer { src: AnimSrc::Model(k), frame: age * 30., weight: 1., start: true, over: 1 });
    Some(smooth(age / 1.32) * (1. - smooth((age - 6.43) / 1.55)))
}
