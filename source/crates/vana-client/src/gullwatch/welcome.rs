//! The first look belongs to the visitor. A returning regular is noticed
//! a little sooner, then eyes, shoulders and light follow in that order.
//! State here lasts only while the scene is on screen. The source of every
//! variation is one of the existing choices in this character snapshot.
use super::*;

fn ease(t: f32) -> f32 {
    let s = t.clamp(0., 1.);
    s * s * (3. - 2. * s)
}
fn near(distance: f32, core: f32, edge: f32) -> f32 {
    ease((edge - distance) / (edge - core))
}
fn short(x: f32) -> f32 {
    x.sin().atan2(x.cos())
}
#[derive(Clone, Copy, Default)]
pub(super) struct Notice {
    pub yaw: f32,
    pub feet: pivot::Offset,
    pub focus: f32,
    pub gaze: Vec3,
    pub glimmer: f32,
    pub warmth: f32,
    pub greet: Option<f32>,
    pub known: bool,
    pub routine: f32,
    pub present: bool,
}
#[derive(Clone, Copy, Default)]
pub(super) struct Bearing {
    last: Option<f32>,
    pivot: pivot::Pivot,
    attention: f32,
    angle: f32,
    rate: f32,
    recognition: Option<f32>,
    start: Option<f32>,
    present_since: Option<f32>,
    left_at: Option<f32>,
    handoff: f32,
    still: bool,
    previous: Vec3,
    gaze: Vec3,
}
impl Bearing {
    pub fn read(&mut self, v: &Greeting, i: usize, p: Vec3, base: f32, turn: [f32; 3]) -> Notice {
        let t = v.time;
        let dt = t - self.last.unwrap_or(t);
        let conversation = v.speaking;
        let mut direction = v.p - p;
        let distance = direction.length();
        let cold = dt < 0. || dt > 1.25 || self.last.is_none() || v.p.distance_squared(self.previous) > 144.;
        let known = v.familiar;
        let home = match i {
            // Watch the neck of the hourglass, and look out over Lily Pond.
            2 => everglass::CENTRE - p,
            5 => islands::POND - p,
            _ => mesh::rad(base),
        };
        let rest = base + short(home.x.atan2(home.z) - base);
        if distance > 29. {
            *self = Self::default();
            return Notice { yaw: rest, routine: 1., ..Default::default() };
        }
        if cold {
            *self = Self { angle: rest, ..Default::default() };
        }
        // Filter actual player motion once, before both the neck and hips
        // consume it. A step or a correction must not jerk the eyes sideways.
        let eye = v.p + Vec3::Y * v.eyes;
        if cold {
            self.gaze = eye;
        } else {
            let follow = 1. - (-dt.clamp(0., 0.08) * if i == 1 { 6.4 } else { 9.5 }).exp();
            self.gaze = self.gaze.lerp(eye, follow);
        }
        direction = self.gaze - p;
        self.previous = v.p;
        self.last = Some(t);

        let watch = turn[2] > 0. && !conversation;
        let edge = match (i, known) {
            (1, true) => 8.6,
            (2, true) => 7.61,
            (1 | 2, false) => 5.82,
            (_, true) => 5.86,
            _ => 4.73,
        };
        let near_enough = distance < edge && !watch;
        if near_enough || conversation {
            self.left_at = None;
            if self.present_since.is_none() {
                self.present_since = Some(t);
                self.recognition = Some(t + if known { 0.043 } else { 0.243 } + 0.038 * (i % 4) as f32);
            }
        } else if distance > edge + 1.51 {
            let left = *self.left_at.get_or_insert(t);
            if t - left > 3.2 {
                self.present_since = None;
                self.recognition = None;
                self.start = None;
            }
        }
        let notice_time = self.recognition.map_or(-8., |q| t - q);
        let goal = if conversation {
            1.
        } else if watch {
            0.
        } else {
            near(distance, 2.43, edge + 0.411) * ease((notice_time + 0.113) / 0.52)
        };
        let target = direction.x.atan2(direction.z);
        // Ignore the ambiguous direction inside the pivot instead of
        // rotating through a full circle as two people cross.
        let distance_bias = ease((direction.with_y(0.).length() - 0.34) / 0.61);
        let speed = match i {
            2 => 1.27,
            1 => 1.14,
            7 => 1.035,
            5 => 2.483,
            _ => 1.876,
        };
        let settle = if conversation { 0.255 } else { 0.316 };
        let dt = if cold { 0. } else { dt.clamp(0., 0.10) };
        self.attention += (goal - self.attention) * (1. - (-dt / settle).exp());
        let pull = self.attention * ease((notice_time - 0.07) / 0.56) * distance_bias;
        // Smoothly weight the two arcs in the current frame. Interpolating
        // the *two absolute yaws* jumps when a visitor walks behind a back.
        let mut error = short(rest - self.angle) * (1. - pull) + short(target - self.angle) * pull;
        if (target - self.angle).cos() < -0.971 && self.rate.abs() > 0.046 && pull > 0.791 {
            error = error.abs().copysign(self.rate);
        }
        if dt > 0. {
            let n = (dt * 90.).ceil().max(1.) as u32;
            let step = dt / n as f32;
            let response = match i { 1 => 4.18, 2 => 5.5, 7 => 3.81, _ => 6.214 };
            if matches!(i, 1 | 7) {
                let dead = if self.rate.abs() < 0.06 { 0.091 } else { 0.032 };
                error = error.signum() * (error.abs() - dead).max(0.);
            }
            for _ in 0..n {
                // Integrate a critically damped response in short steps even
                // after an expensive shader compile or a dropped frame.
                self.rate += (response * response * error - 2. * response * self.rate) * step;
                self.rate = self.rate.clamp(-speed, speed);
                let turn = step * self.rate;
                error -= turn;
                self.angle = short(self.angle + turn);
            }
        }

        // A single greeting on entry. If a conversation opens during a
        // greeting, let it finish instead of resetting the wave.
        let incoming = distance < if known { edge - 0.98 } else { 3.65 };
        let turned = (target - self.angle).cos() > 0.746;
        let available = (conversation || (incoming && (known || i == 2))) && notice_time > 0.277 && turned;
        if self.start.is_none() && available && !watch {
            self.start = Some(
                t + if conversation {
                    0.
                } else if known {
                    0.079
                } else {
                    0.311
                },
            );
        }
        let age = self.start.map(|s| t - s);
        let greeting = age.filter(|a| *a >= 0. && *a < 4.19);
        let engaged = self.attention.max(if greeting.is_some() { 1. } else { 0. });
        let busy = watch || conversation || engaged > 0.291;
        if !busy {
            self.still = false;
        } else if engaged > 0.453 || watch || conversation {
            self.still = true;
        }
        let quiet = if self.still { 0. } else { 1. };
        self.handoff += (quiet - self.handoff) * (1. - (-dt / 0.286).exp());
        if cold {
            self.handoff = quiet;
        }
        let invitation = ease((notice_time + 0.121) / 0.389) * (1. - ease((notice_time - 1.179) / 1.591));
        let click = if known { 0.193 } else { 0.104 };
        Notice {
            yaw: self.angle,
            gaze: self.gaze,
            feet: self.pivot.advance(t, self.angle, self.rate, i),
            // Fade the look solver out behind the shoulder so crossing the
            // back of the head cannot flip the gaze to the opposite limit.
            focus: self.attention * distance_bias * ease(((target - self.angle).cos() + 0.32) / 0.73),
            glimmer: invitation * click,
            warmth: self.attention * if known { 1. } else { 0.694 },
            greet: greeting,
            known,
            routine: self.handoff,
            present: true,
        }
    }
}
