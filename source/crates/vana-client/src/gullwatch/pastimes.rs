//! What a Keeper does between visits. Measured in each resident's quiet
//! pose. Local +X points ahead, Y is down. Times are seconds. The bind
//! step bakes only the occupied limbs, leaving the rest of the installed
//! breathing cycle, weight transfer, ears, tails and planted feet in use.
use super::*;
use crate::dat::character::{self, Animation, Channel, Character, Track};
use crate::render::anim::{AnimSrc, JobLayer};
use glam::{Mat3, Quat};

pub const LENGTH: f32 = 7.8;
const N: usize = 234;

fn ease(t: f32) -> f32 {
    let k = t.clamp(0., 1.);
    k * k * k * (10. - 15. * k + 6. * k * k)
}
fn line(t: f32, a: f32, b: f32) -> f32 {
    ease((t - a) / (b - a))
}
fn hold(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    line(t, a, b) * (1. - line(t, c, d))
}
fn base(forward: Vec3, up: Vec3) -> Quat {
    let f = forward.normalize();
    let n = f.cross(up).normalize();
    Quat::from_mat3(&Mat3::from_cols(f, n.cross(f), n)).normalize()
}

#[derive(Clone, Copy)]
struct Reaching {
    // Wrist and direction of the long finger. Palm normal faces the object.
    wrist: Vec3,
    finger: Vec3,
    palm: Vec3,
    // Flexion, route out from the body, elbow preference.
    amount: f32,
    arc: Vec3,
    pole: Vec3,
}
impl Reaching {
    fn at(wrist: Vec3, finger: Vec3, palm: Vec3, amount: f32, arc: Vec3, pole: Vec3) -> Self {
        Self { wrist: wrist * 0.001, finger, palm, amount, arc: arc * 0.001, pole }
    }
}

// A forearm can turn further than a bent wrist. Transport the rest of the
// hand frame with it, then take up the remaining roll on the way in. Use
// the same quaternion hemisphere for consecutive samples, including on the
// way down past a half turn.
fn rotations(
    s: Vec3,
    e: Vec3,
    w: Vec3,
    fitted: Quat,
    side: f32,
    reach: Reaching,
    reference: &mut Option<Quat>,
) -> [Quat; 3] {
    let k = reach.amount.clamp(0., 1.);
    if k <= 0.00001 {
        *reference = None;
        return [Quat::IDENTITY; 3];
    }
    // Solve the orientation at contact and roll into *that* frame.
    // Re-solving the roll relative to the forearm at each point in the
    // approach gives the wrist an unwanted spin near a vertical elbow.
    let bend_arm = |k: f32| {
        let target = w.lerp(reach.wrist, k) + reach.arc * (std::f32::consts::PI * k).sin();
        let upper = e - s;
        let arm = w - e;
        let a = upper.length();
        let b = arm.length();
        let vector = target - s;
        let unit = vector.normalize_or(Vec3::X);
        let lo = (a - b).abs() + 0.003;
        let hi = a + b - 0.002;
        let r = vector.length().clamp(lo, hi);
        let edge = (a + b) * 0.046;
        let extra = ((r - hi + edge) / edge).clamp(0., 1.);
        let d = r + edge * extra * extra * (1. - extra);
        let q = (a * a - b * b + d * d) / (2. * d);
        let z = (a * a - q * q).max(0.).sqrt();
        let normal = |v: Vec3| (v - unit * unit.dot(v)).normalize_or(Vec3::Z * side);
        let old = normal(upper);
        let pole = normal(reach.pole);
        let bend = normal(old.lerp(pole, ease(k * 2.153)));
        let elbow = s + unit * q + bend * z;
        let wrist = s + unit * d;
        let turn = |p: Vec3, b: Vec3| Quat::from_rotation_arc(p.normalize_or(Vec3::X), b.normalize_or(Vec3::X));
        let shoulder = turn(upper, elbow - s);
        let fore = turn(shoulder * arm, wrist - elbow) * shoulder;
        (shoulder, fore, wrist, elbow)
    };
    let (shoulder, fore, wrist, elbow) = bend_arm(k);
    let (_, contact, _, _) = bend_arm(1.);
    let desired = base(reach.finger, side * reach.palm.cross(reach.finger)) * fitted.conjugate();
    let mut twist = (contact.conjugate() * desired).normalize();
    if reference.map_or(twist.w < 0., |q| q.dot(twist) < 0.) {
        twist = -twist;
    }
    *reference = Some(twist);
    let angle = twist.w.clamp(-1., 1.).acos();
    let delta = Quat::from_axis_angle(twist.xyz().normalize_or(Vec3::X), 2. * angle * ease((k - 0.041) / 0.928));
    // Keep the knuckle line within the wrist's natural range of
    // flexion. Redirect an excess bend gradually into the approach,
    // including the unwinding motion on the way back from the brow.
    let direct = fore * delta * fitted * Vec3::X;
    let from = (wrist - elbow).normalize();
    let angle = direct.dot(from).clamp(-1., 1.).acos();
    let extra = angle - 0.698;
    let lock = extra.max(0.);
    let axis = direct.cross(from).normalize_or(Vec3::Y);
    let limit = Quat::from_axis_angle(axis, lock * lock / (0.278 + lock));
    let wrist = (fore.conjugate() * limit * fore * delta).normalize();
    [shoulder, shoulder.conjugate() * fore, wrist]
}

/// Fit the greeting to Maera's left hand using its thumb and knuckles.
/// The palm faces local +X even as the wrist sways to either side.
pub(super) fn quay_wave(arm: [Vec3; 3], knuckles: [Vec3; 3]) -> Vec<[Quat; 3]> {
    let [s, e, w] = arm;
    let [ring, index, thumb] = knuckles;
    let fitted = base((ring + index) * 0.5 - w, thumb - w);
    let mut last = None;
    (0..=126).map(|sample| {
        let t = sample as f32 / 30.;
        let k = hold(t, 0.16, 1.31, 2.62, 3.99);
        let wave = (6.09 * (t - 1.18)).sin() * hold(t, 1.02, 1.43, 2.42, 2.87);
        let posed = Reaching::at(
            vec3(244., -1498., -392. + 41. * wave),
            vec3(0.084, -1., 0.236 * wave),
            vec3(1., 0.074, 0.044 * wave),
            k,
            vec3(129., 12., -81.),
            vec3(-0.28, 1.18, -0.61),
        );
        rotations(s, e, w, fitted, -1., posed, &mut last)
    }).collect()
}

fn reach(i: usize, left: bool, t: f32) -> Option<Reaching> {
    use Reaching as R;
    let x = Vec3::X;
    let y = Vec3::Y;
    let up = -y;
    let z = Vec3::Z;
    Some(match (i, left) {
        (1, true) => {
            // Maera looks under the low edge of the sun for a familiar sail.
            let k = hold(t, 0.81, 2.691, 5.031, 7.128);
            let scan = line(t, 2.613, 4.938);
            R::at(
                vec3(171., -1608., -148.) + vec3(-20., 8., -44.) * scan,
                vec3(0.066, -0.163, 1.),
                vec3(-0.319, 1., 0.051),
                k,
                vec3(141., 7., -66.),
                vec3(-0.078, 0.547, -1.47),
            )
        }
        (2, false) => {
            // Oriel follows the last falling grain with her eyes. A slight
            // rotation of the hand lets a second point of light escape.
            let k = hold(t, 0.624, 2.887, 4.667, 7.283);
            let slip = line(t, 3.09, 5.221);
            let after = hold(t, 2.981, 3.854, 4.289, 5.127);
            R::at(
                vec3(429., -1362., 149.) + vec3(64., 73., -48.) * slip + up * (14. * after),
                vec3(1., -0.206 + 0.418 * slip, -0.375),
                up + z * (-0.527 + 0.64 * slip),
                k,
                vec3(81., -26., 76.),
                vec3(-0.15, 1., 0.518),
            )
        }
        (3, false) => {
            // Touch the brass fine adjustment outside the right lens.
            let k = hold(t, 1.449, 2.931, 4.611, 6.185);
            let nudge = hold(t, 2.907, 3.257, 3.422, 3.927) + 0.57 * hold(t, 3.764, 3.962, 4.133, 4.407);
            R::at(
                vec3(174., -622., 179.) + vec3(-5., -7., -3.3) * nudge,
                vec3(0.317, -0.865, -0.455),
                vec3(-0.42, 0.256, -1.),
                k,
                vec3(78., 8., 52.),
                vec3(-0.316, 1., 0.94),
            )
        }
        (4, false) => {
            // Three descending brass bells on the apron. Sound them with
            // two fingers, listen, then catch the shortest one's decay.
            let k = hold(t, 0.113, 1.974, 5.386, 7.087);
            let note = hold(t, 1.931, 2.131, 2.256, 2.741)
                + hold(t, 2.742, 2.945, 3.012, 3.417)
                + hold(t, 3.649, 3.888, 3.971, 4.512)
                + 0.917 * hold(t, 4.767, 5.047, 5.271, 5.512);
            let first = line(t, 2.217, 2.88);
            let last = line(t, 3.017, 3.895);
            R::at(
                vec3(481., -1161., 587.)
                    + vec3(52., 5., -91.) * first
                    + vec3(35., 3., -56.) * last
                    + vec3(-32., 29., -17.) * note,
                vec3(0.051, 0.561 + 0.113 * note, -1.),
                vec3(-0.887, 0.621, 0.06),
                k,
                vec3(125., 13., 111.),
                vec3(0.219, 0.591, 1.247),
            )
        }
        (5, true) => {
            // A tiny sidearm practice throw. Windup, release and check the
            // landing. Avoid a fully straight elbow on the short Taru arm.
            let k = hold(t, 0.361, 1.883, 4.087, 5.935);
            let ready = hold(t, 1.926, 2.764, 2.888, 3.412);
            let arc = line(t, 2.916, 3.459);
            let ease_out = line(t, 3.495, 4.811);
            R::at(
                vec3(145., -396., -169.)
                    + vec3(-96., -51., -86.) * ready
                    + vec3(64., -69., 106.) * arc
                    + vec3(-19., 62., -13.) * ease_out,
                vec3(0.897 - 0.212 * ready, 0.251 - 0.326 * arc, 0.322 + 0.602 * arc - 1.09 * ready),
                vec3(-0.371, -0.381 + 1.104 * arc, 1.),
                k,
                vec3(59., 1., -18.),
                vec3(-0.341, 1., -1.09),
            )
        }
        (6, true) => {
            let k = hold(t, 0.184, 2.044, 5.686, 7.497);
            let open = line(t, 1.857, 2.673);
            R::at(
                vec3(277., -1088., -143.) + vec3(30., -44., -37.) * open,
                vec3(0.356, -0.125, 1.),
                vec3(-0.422, -1., -0.12),
                k,
                vec3(117., 7., -48.),
                vec3(-0.159, 1., -0.716),
            )
        }
        (6, false) => {
            // Recall the stroke order of an old signature in the other palm.
            let k = hold(t, 1.071, 2.979, 5.197, 6.935);
            let ink = hold(t, 2.935, 3.181, 4.635, 4.966);
            let trace = line(t, 3.017, 4.627);
            let dip = (trace * 12.566).sin();
            R::at(
                vec3(343., -1292., 92.)
                    + vec3(4., 30., -41.) * ink
                    + vec3(-9., 2., 36.) * trace
                    + vec3(13., 1., -4.) * (dip * ink),
                vec3(0.142, 0.667, -1.),
                vec3(-0.375, 1., 0.047),
                k,
                vec3(89., -19., 78.),
                vec3(0.294, 0.254, 1.372),
            )
        }
        (7, true) => {
            // Avelain holds a hand at arm's length to count how many
            // finger-widths of daylight are left under the sun.
            let k = hold(t, 0.659, 2.63, 5.045, 7.221);
            let arc = line(t, 2.316, 5.068);
            let bearing = hold(t, 2.591, 3.183, 3.591, 4.481);
            R::at(
                vec3(702., -1755., -241.) + vec3(15., 48., 86.) * arc,
                vec3(0.151, -0.147 + 0.214 * bearing, 1.),
                x + up * 0.193,
                k,
                vec3(54., -21., -32.),
                vec3(-0.118, 1., -0.807),
            )
        }
        (8, false) => {
            // Check the rain. He turns his bare palm over, weighs a drop
            // for a moment and lets it run off the first finger.
            let k = hold(t, 0.266, 2.203, 4.894, 7.31);
            let pour = line(t, 3.796, 5.329);
            R::at(
                vec3(402., -1321., 133.)
                    + vec3(12., -33., -16.) * hold(t, 2.16, 2.847, 3.221, 4.31)
                    + vec3(42., 75., 37.) * pour,
                vec3(1., -0.174 + 0.58 * pour, -0.232),
                vec3(-0.116, -1. + 0.92 * pour, -0.129 - 1.012 * pour),
                k,
                vec3(61., 2., 48.),
                vec3(-0.103, 1., 0.458),
            )
        }
        _ => return None,
    })
}

fn glance(i: usize, t: f32) -> Quat {
    let up = hold(t, 0., 1.981, 5.142, 7.411);
    let peak = hold(t, 0.543, 2.473, 4.681, 6.419);
    let scan = hold(t, 2.479, 4.523, 5.361, 7.241);
    let (pitch, yaw, tilt) = match i {
        1 => (-0.088 * up, 0.239 * up - 0.482 * scan, -0.032 * peak),
        2 => (-0.173 * up + 0.393 * scan, -0.176 * up + 0.053 * scan, 0.062 * peak),
        3 => (
            -0.241 * hold(t, 0., 0.981, 1.322, 2.993) - 0.264 * hold(t, 4.786, 5.919, 6.417, 7.609),
            -0.163 * hold(t, 0., 1.356, 1.423, 2.517) + 0.296 * hold(t, 4.811, 5.987, 6.232, 7.556),
            -0.063 * peak,
        ),
        4 => (0.236 * up, -0.229 * up + 0.048 * scan, -0.116 * peak),
        5 => (
            0.098 * up - 0.242 * hold(t, 2.87, 3.716, 4.356, 5.826),
            0.248 * up - 0.527 * hold(t, 2.871, 3.916, 5.101, 6.991),
            0.089 * peak - 0.099 * scan,
        ),
        6 => (0.319 * up, 0.147 * peak - 0.052 * scan, 0.053 * up),
        7 => (-0.157 * up, 0.171 * up - 0.219 * scan, -0.102 * peak),
        _ => (-0.201 * up + 0.534 * hold(t, 2.441, 3.45, 4.625, 6.183), -0.191 * peak, 0.092 * up),
    };
    Quat::from_rotation_y(yaw) * Quat::from_rotation_z(pitch) * Quat::from_rotation_x(tilt)
}
pub fn bind(ch: &mut Character, i: usize) {
    if !(1..=8).contains(&i) {
        return;
    }
    let idle = ch.find_animations("idl");
    let Some(&(head, _)) = ch.skeleton.points.get(3) else { return };
    let frame = character::pose(&ch.skeleton, &idle.iter().map(|&a| (a, 0.)).collect::<Vec<_>>());
    let mut joints = Vec::new();
    for (left, point, side) in [(false, 126, 1.), (true, 127, -1.)] {
        if reach(i, left, 0.).is_none() {
            continue;
        }
        let Some(arm) = courtesy::reach(ch, point) else { return };
        let [s, e, w] = arm.map(|j| frame[j].t);
        let both = [
            [(0, 0, 0); 2],
            [(61, 62, 60), (76, 75, 77)],
            [(91, 92, 90), (77, 78, 76)],
            [(25, 25, 24), (39, 39, 38)],
            [(70, 71, 69), (57, 56, 58)],
            [(25, 25, 24), (39, 39, 38)],
            [(50, 51, 49), (65, 64, 66)],
            [(64, 65, 63), (50, 49, 51)],
            [(83, 84, 82), (70, 71, 69)],
        ][i];
        let (b, c, thumb) = both[left as usize];
        if b >= frame.len() || c >= frame.len() || thumb >= frame.len() {
            return;
        }
        let d = (frame[b].t + frame[c].t) * 0.5 - w;
        let j = if c == b { frame[thumb].t - w } else { frame[b].t - frame[c].t };
        let fitted = base(d, j);
        let mut last = None;
        let mut palm = Quat::IDENTITY;
        let mut samples: [Vec<_>; 3] = std::array::from_fn(|_| Vec::with_capacity(N + 1));
        for n in 0..=N {
            let t = n as f32 / 30.;
            let mut keys = rotations(s, e, w, fitted, side, reach(i, left, t).unwrap(), &mut last);
            if i == 6 {
                // Bring both wrists back through neutral as the pen leaves
                // the page. Keep most of the gesture in the elbows.
                let (axis, angle) = keys[2].to_axis_angle();
                let signed = (angle.sin()).atan2(angle.cos());
                let flex = 0.59 * (signed / 0.79).tanh();
                let aim = Quat::from_axis_angle(axis, flex);
                let step = palm.angle_between(aim);
                palm = palm.slerp(aim, (0.060 / step.max(0.060)).min(1.)).normalize();
                keys[2] = palm;
            }
            for (j, k) in samples.iter_mut().zip(keys) {
                j.push(k);
            }
        }
        joints.extend(arm.into_iter().zip(samples));
    }
    joints.push((head as usize, (0..=N).map(|k| glance(i, k as f32 / 30.)).collect()));
    let mut tracks = vec![];
    let mut fastest = 0f32;
    for (j, rotations) in joints {
        let bone = &ch.skeleton.bones[j];
        let basis = frame[bone.parent].q;
        let rest = (basis.conjugate() * frame[j].q * bone.rot.conjugate()).normalize();
        let (_, pos, scale) = idle
            .iter()
            .rev()
            .find_map(|a| a.tracks.iter().find(|q| q.bone == j))
            .map_or((Quat::IDENTITY, Vec3::ZERO, Vec3::ONE), |tr| tr.sample(0.));
        let mut old = rest;
        let mut samples: [Vec<f32>; 4] = std::array::from_fn(|_| Vec::with_capacity(N + 1));
        for (k, q) in rotations.into_iter().enumerate() {
            let mut rot = (basis.conjugate() * q * basis * rest).normalize();
            if rot.dot(old) < 0. {
                rot = -rot;
            }
            let increment = rot.angle_between(old);
            if !rot.is_finite() || increment > 0.406 {
                eprintln!("Routine {i}, rejected joint {j} discontinuity at {k}: {increment:.5}");
                return;
            }
            fastest = fastest.max(increment);
            old = rot;
            for (out, r) in samples.iter_mut().zip(rot.to_array()) {
                out.push(r);
            }
        }
        tracks.push(Track {
            bone: j,
            rot: samples.map(Channel::Keys),
            trans: pos.to_array().map(Channel::Const),
            scale: scale.to_array().map(Channel::Const),
        });
    }
    println!("Routine {i}: {} tracks, peak angular step {fastest:.4} rad", tracks.len());
    ch.animations.push(Animation {
        name: "day0".to_owned(),
        frames: N as u16,
        speed: 1.,
        tracks: tracks.into(),
        unkeyed: vec![].into(),
    });
}
pub fn schedule(i: usize, t: f32) -> f32 {
    let period = [0., 29.691, 38.928, 24.311, 28.222, 21.125, 31.973, 38.339, 32.104][i];
    (t + 8.715 * i as f32).rem_euclid(period)
}

pub fn play<'a>(layers: &mut Vec<JobLayer<'a>>, ch: &'a Character, age: f32, influence: f32) -> f32 {
    if !(0.0..LENGTH).contains(&age) || influence <= 0.001 {
        return 0.;
    }
    let Some((k, _)) = ch.animations.iter().enumerate().find(|(_, a)| a.name == "day0") else { return 0. };
    layers.push(JobLayer { src: AnimSrc::Model(k), frame: age * 30., weight: 1., start: true, over: 1 });
    hold(age, 0., 0.738, 6.892, LENGTH) * influence
}
