//! Feet turn on separate beats. A small change of interest can happen
//! entirely above the waist. For a larger change the leading foot lifts,
//! takes the new bearing, then carries weight while the other foot moves.
//! Bake the two endpoint poses (contact and passing) as a function of yaw
//! into the model's private animation bank. No per-frame mesh writes.
use super::*;
use crate::dat::character::{self, Animation, Channel, Character, Track};
use crate::render::anim::{AnimSrc, JobLayer};
use glam::Quat;
const LIMIT: f32 = 1.073;
const STEP: usize = 67;
const TRACK: [[&str; 2]; 2] = [["heel0", "heel1"], ["heel2", "heel3"]];
fn angle(a: f32) -> f32 {
    a.sin().atan2(a.cos())
}
fn ease(t: f32) -> f32 {
    let s = t.clamp(0., 1.);
    s * s * (3. - 2. * s)
}

#[derive(Default, Copy, Clone)]
pub(super) struct Offset {
    pub pair: [(f32, f32); 2],
    pub amount: f32,
}
#[derive(Clone, Copy, Default)]
pub(super) struct Pivot {
    feet: [f32; 2],
    current: usize,
    arc: f32,
    from: f32,
    span: f32,
    moving: bool,
    last: Option<f32>,
    weight: f32,
}
impl Pivot {
    pub fn advance(&mut self, t: f32, yaw: f32, rate: f32, i: usize) -> Offset {
        let dt = t - self.last.unwrap_or(t);
        if self.last.is_none() || dt > 0.431 || dt < 0. {
            *self = Self { feet: [yaw; 2], last: Some(t), ..Default::default() };
            return Offset::default();
        }
        self.last = Some(t);
        let stride = if i == 7 {
            0.467
        } else if matches!(i, 2 | 3 | 5) {
            0.244
        } else if i == 4 {
            0.368
        } else {
            0.301
        };
        let mut remain = dt;
        while remain > 0.000001 {
            let step = remain.min(0.016667);
            remain -= step;
            let head = yaw - rate * remain;
            if !self.moving {
                let gaps = self.feet.map(|f| angle(head - f));
                let dist = gaps[0].abs().max(gaps[1].abs());
                let shift = rate.abs() > 0.226;
                let begin = if i == 7 {
                    if shift { 0.443 } else { 0.298 }
                } else if self.weight > 0.42 {
                    if shift { 0.219 } else { 0.063 }
                } else if shift {
                    0.271
                } else {
                    0.369
                };
                if dist >= begin {
                    if (gaps[0].abs() - gaps[1].abs()).abs() < 0.047 {
                        // Favor the outside foot on the first turn.
                        let positive = if matches!(i, 1 | 2) { 0 } else { 1 };
                        self.current = if rate >= 0. { positive } else { 1 - positive };
                    } else {
                        self.current = usize::from(gaps[1].abs() > gaps[0].abs());
                    }
                    self.from = self.feet[self.current];
                    let anticipate = angle(head - self.from) + rate * stride * if i == 7 { 0.69 } else if i == 1 { 0.67 } else { 1.34 };
                    let limit = match i { 1 => 0.51, 2 => 0.62, _ => 1.069 };
                    self.span = anticipate.clamp(-limit, limit);
                    self.arc = 0.;
                    self.moving = true;
                }
            }
            if self.moving {
                let duration = if i == 7 { stride * (0.89 + 0.11 * smooth(self.span.abs())) } else {
                    stride * (0.696 + 0.304 * smooth(self.span.abs())) / (1. + 0.352 * ease(rate.abs() - 1.224))
                };
                self.arc = (self.arc + step / duration).min(1.);
                self.feet[self.current] = angle(self.from + self.span * ease((self.arc - 0.054) * 1.112));
                if self.arc >= 1. {
                    self.moving = false;
                }
            }
            self.weight =
                if self.moving { (self.weight + step / 0.128).min(1.) } else { (self.weight - step / 0.473).max(0.) };
            if self.weight <= 0.00001 && rate.abs() < 0.138 {
                self.feet = [head; 2];
            }
        }
        let rise = if self.moving {
            (std::f32::consts::PI * self.arc).sin().powi(2) * (0.27 + 0.73 * smooth(self.span.abs()))
        } else {
            0.
        };
        let pair = std::array::from_fn(|j| {
            // Oriel's long skirt has very little clearance above the boot.
            let (limit, lift) = match i {
                1 => (0.368, rise * 0.542),
                2 => (0.39, rise * 0.34),
                _ => (LIMIT, rise),
            };
            (angle(self.feet[j] - yaw).clamp(-limit, limit), if j == self.current { lift } else { 0. })
        });
        Offset { pair, amount: ease(self.weight) }
    }
}
fn smooth(d: f32) -> f32 {
    ease((d - 0.091) / 0.821)
}

// Lower limb chain is recovered from each fitted boot. Tarutaru have no
// extra joint on the lower leg. Keep the intermediary joint where present.
fn angles(hip: Vec3, knee: Vec3, foot: Vec3, yaw: f32, rise: f32) -> [Quat; 3] {
    let pivot = Quat::from_rotation_y(yaw);
    let upper = knee - hip;
    let lower = foot - knee;
    let a = upper.length();
    let b = lower.length();
    let axis = foot - hip;
    let target = pivot * (foot + vec3(0.494, -1., 0.) * rise);
    let wish = target - hip;
    let d = wish.length().clamp((a - b).abs() + 0.0001, a + b - 0.00004);
    let dir = wish.normalize();
    let alt = (a * a - b * b + d * d) / (2. * d);
    let height = (a * a - alt * alt).max(0.).sqrt();
    let along = axis.normalize();
    let old = (upper - along * along.dot(upper)).normalize_or(Vec3::X);
    let turn = Quat::from_rotation_y(0.65 * yaw);
    let pole = turn * old;
    let bend = (pole - dir * dir.dot(pole)).normalize_or(Vec3::X);
    let mid = hip + dir * alt + bend * height;
    let top = Quat::from_rotation_arc(upper.normalize(), (mid - hip).normalize());
    let boot = Quat::from_rotation_arc((top * lower).normalize(), (hip + dir * d - mid).normalize()) * top;
    [top, top.conjugate() * boot, boot.conjugate() * pivot * Quat::from_rotation_z(rise * 1.8)]
}
pub fn fit(ch: &mut Character, i: usize) {
    if !(1..=8).contains(&i) {
        return;
    }
    let pair = [[0, 0], [8, 14], [8, 14], [76, 81], [9, 16], [76, 81], [10, 16], [8, 14], [30, 36]][i];
    let idle = ch.find_animations("idl");
    let sk = &ch.skeleton;
    let pose = character::pose(sk, &idle.iter().map(|&a| (a, 0.)).collect::<Vec<_>>());
    let mut tracks = Vec::new();
    for (side, foot) in pair.into_iter().enumerate() {
        if sk.bones.len() <= foot {
            return;
        }
        let hip = if matches!(i, 3 | 5) { foot - 2 } else { foot - 3 };
        let knee = hip + 1;
        let upper = pose[hip].t;
        let joint = pose[knee].t;
        let ankle = pose[foot].t;
        if !(0.163..1.172).contains(&(ankle.y - upper.y)) {
            return;
        }
        for (k, label) in TRACK[side].into_iter().enumerate() {
            let rise = [0., 0.048, 0.049, 0.023, 0.063, 0.026, 0.046, 0.057, 0.052][i] * k as f32;
            let mut keys = vec![];
            for (j, b) in [hip, knee, foot].into_iter().enumerate() {
                let bone = &sk.bones[b];
                let basis = pose[bone.parent].q;
                let rest = (basis.conjugate() * pose[b].q * bone.rot.conjugate()).normalize();
                let (_, trans, scale) = idle
                    .iter()
                    .rev()
                    .find_map(|a| a.tracks.iter().find(|l| l.bone == b))
                    .map_or((Quat::IDENTITY, Vec3::ZERO, Vec3::ONE), |t| t.sample(0.));
                let mut axes: [Vec<f32>; 4] = std::array::from_fn(|_| Vec::with_capacity(STEP + 1));
                let mut prev = rest;
                for n in 0..=STEP {
                    let yaw = ((n.min(STEP - 1) as f32) / ((STEP - 1) as f32) * 2. - 1.) * LIMIT;
                    let rot = angles(upper, joint, ankle, yaw, rise)[j];
                    let mut q = (basis.conjugate() * rot * basis * rest).normalize();
                    if !q.is_finite() {
                        return;
                    }
                    if prev.dot(q) < 0. {
                        q = -q;
                    }
                    prev = q;
                    for (axis, z) in axes.iter_mut().zip(q.to_array()) {
                        axis.push(z);
                    }
                }
                keys.push(Track {
                    bone: b,
                    rot: axes.map(Channel::Keys),
                    trans: trans.to_array().map(Channel::Const),
                    scale: scale.to_array().map(Channel::Const),
                });
            }
            tracks.push(Animation {
                name: label.to_string(),
                frames: STEP as u16,
                speed: 1.,
                tracks: keys.into(),
                unkeyed: vec![].into(),
            });
        }
    }
    ch.animations.extend(tracks);
}
pub fn play<'a>(layers: &mut Vec<JobLayer<'a>>, ch: &'a Character, offset: Offset) -> f32 {
    if offset.amount < 0.0001 {
        return 0.;
    }
    let Some(a) = ch.animations.iter().position(|a| a.name == TRACK[0][0]) else { return 0. };
    for (j, (yaw, lift)) in offset.pair.into_iter().enumerate() {
        let frame = (yaw / LIMIT + 1.) * 0.5 * (STEP - 1) as f32;
        layers.push(JobLayer { src: AnimSrc::Model(a + 2 * j), frame, weight: 1., start: true, over: 2 });
        if lift > 0.0001 {
            layers.push(JobLayer { src: AnimSrc::Model(a + 2 * j + 1), frame, weight: lift, start: false, over: 2 });
        }
    }
    offset.amount
}
