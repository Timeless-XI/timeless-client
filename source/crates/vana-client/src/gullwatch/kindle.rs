//! Separate phases at rest. A greeting travels from the iris to the fingers
//! and dies away after a Keeper turns back to work. Only the Turning
//! synchronises the eight hearths. None of this becomes a saved preference.
use super::*;
use crate::dat::character::Character;
use crate::render::anim::HeadLook;
fn ramp(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn response(t: f32, index: usize, visit: &Greeting, d: f32, turn: [f32; 3], walking: f32, mirror: bool) -> f32 {
    let seed = index as f32 * 2.399963;
    let breath = 0.051 * (t * (1.01 + 0.088 * seed.sin()) + seed).sin() + 0.016 * (t * 2.07 + seed * 1.88).sin();
    let social = !mirror && index > 0;
    let speaking = social && visit.speaking;
    let approaching = if social { ramp((4.8 - d) / 2.63) } else { 0. };
    let quiet = 0.527 * approaching;
    let engage = if speaking { ramp((t - visit.salute) / 0.67) } else { 0. };
    let greet = quiet + engage * (0.628 + 0.054 * (t * 1.63).cos() - quiet);
    let transit = (turn[1] - 9.827 - if index == 2 { 3.10 } else { 3.34 + 0.137 * (seed.cos() + 1.) }).abs();
    let call = turn[2] * (0.16 + 0.63 * (-1.87 * transit * transit).exp());
    let pace = walking * (0.589 + 0.063 * (t * 7.421).cos());
    (0.702 + breath + pace + greet + call + if mirror { 0.28 } else { 0. }).min(1.59)
}
pub fn attention(
    ch: &Character,
    model: Mat4,
    v: &Greeting,
    cam: &render::Camera,
    index: usize,
    d: f32,
    turn: [f32; 3],
    sitter: Option<(usize, f32)>,
    notice: welcome::Notice,
) -> Option<HeadLook> {
    if index == 0 || index > 8 {
        return None;
    }
    let sk = &ch.skeleton;
    let point = |p: usize| sk.points.get(p).copied();
    let who = v.speaking;
    let near = if notice.present { notice.focus } else { ramp((4.25 - d) / 1.96) };
    let ceremony = turn[2] > 0. && !who;
    let look = sitter.filter(|p| p.0 == index).map_or(0., |p| p.1);
    let (weight, goal) = if look > 0.001 {
        (look * 0.61, cam.eye)
    } else if ceremony {
        let listen = observance::time(index, turn[1]);
        let bow = ramp((listen - 0.163) / 1.9) * (1. - ramp((listen - 4.271) / 2.594));
        let marker = if index == 2 { game(everglass::CENTRE) } else { game(islands::GREEN + Vec3::Y * 5.84) };
        let race = ch.pc.as_ref().map_or(1, |pc| pc.race) as usize;
        let head = state::height(race as u8);
        let focus = model.transform_point3(vec3(1.06, -head * 0.718, 0.015));
        // Interpolate directions, so a star many metres away does not
        // snap the head past the nearer point at the end of a bow.
        let at = model.transform_point3(vec3(0., -head * 0.87, 0.));
        let bearing = (marker - at).normalize_or_zero();
        let near = (focus - at).normalize_or_zero();
        let target = at + bearing.lerp(near, bow).normalize_or(near) * 2.178;
        let level = if index == 2 { 0.67 } else { 0.279 };
        (turn[2] * (level + (0.784 - level) * bow), target)
    } else if near > 0.001 {
        {
            let gaze = if notice.present { notice.gaze } else { v.p + Vec3::Y * v.eyes };
            let weight = if index == 1 { 0.511 } else { 0.677 };
            (near * (weight + 0.109 * notice.warmth), game(gaze))
        }
    } else if index == 2 && notice.present {
        (0.387 * notice.routine, game(everglass::CENTRE))
    } else {
        return None;
    };
    let mut p = model.inverse().transform_point3(goal);
    let phase = v.time + index as f32 * 2.123;
    let drift = (phase * 1.638).sin() * 0.022 + 0.04 * (phase * 0.762).cos();
    p.z += drift;
    p.y += 0.012 * (phase * 1.7).sin();
    Some(HeadLook {
        bones: [point(3).map(|p| p.0), point(7).map(|p| p.0)],
        two: true,
        weight,
        point: p,
        p3: point(3)?.1,
        p4: point(4)?,
        drop: 0.,
        limits: sk.look_limits,
    })
}

pub fn blink(t: f32, i: usize, sitter: Option<(usize, f32)>, turn: [f32; 3]) -> f32 {
    let beat = |s: f32| ramp(s / 0.093) * (1. - ramp((s - 0.132) / 0.169));
    if let Some((j, weight)) = sitter.filter(|(j, _)| *j == i) {
        // Hold the opening portrait and the iris insert. One blink as the
        // visitor comes into focus, never on a looped single-frame pose.
        if j == 2 && turn[2] > 0. {
            return beat(turn[1] - 14.217);
        }
        if weight <= 0.01 || weight > 0.97 {
            return 0.;
        }
        return beat(t - 16.934 - 0.047 * (j % 4) as f32);
    }
    if (1..=8).contains(&i) && turn[2] > 0. {
        let listen = observance::time(i, turn[1]);
        return beat(listen - 1.947);
    }
    let seed = i as f32 * 2.394;
    let k = (t + seed * 1.573).rem_euclid(19.621 + 1.537 * seed.cos());
    beat(k - 1.617) + beat(k - 5.471 - 0.513 * seed.sin()) + beat(k - 12.121) + beat(k - 17.493)
}

// Only the Watch use this channel. Keep both the guest and neutral
// characters on the exact original colour path. A costume can therefore
// respond to the action even when its actor is blended out part way.
pub fn presence(
    ch: &Character,
    layers: &[crate::render::anim::JobLayer],
    i: usize,
    notice: welcome::Notice,
    t: f32,
    sitter: Option<(usize, f32)>,
    turn: [f32; 3],
    amount: f32,
) -> [f32; 4] {
    let mut age = -1.;
    let mut greeting = 0.;
    for layer in layers {
        if let crate::render::anim::AnimSrc::Model(j) = layer.src {
            match ch.animations[j].name.as_str() {
                "day0" => age = layer.frame / 30.,
                "sig0" => greeting = amount,
                _ => {}
            }
        }
    }
    let moment = sitter.filter(|(j, _)| *j == i).map_or(0., |p| p.1.max(0.));
    let ease = notice.warmth.max(moment) * (1. - turn[2]);
    let seed = i as f32 * 2.394;
    let light = 0.834 + 0.136 * (1.711 * t + seed).sin() + 0.03 * (3.92 * t - seed).cos();
    let smile = (0.617 * ease
        + 0.429 * greeting
        + if i == 5 && age > 0. { 0.573 * ramp((age - 3.621) / 0.526) * ramp((6.941 - age) / 1.1) } else { 0. })
        * light;
    [age, amount, ease, 0.001 + smile.clamp(0., 1.)]
}
