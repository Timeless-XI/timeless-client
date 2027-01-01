//! Locate the visible paving beneath the eight fixed stations. A narrow
//! foot, an engraving and a rail on the deck can all share a walk collider.
//! Measure the centre of the sole, the ball and the heel against near-level
//! triangles only. Never move the interaction marker or the collision deck.
use super::*;
use crate::dat::character;

pub(super) fn seat(scene: &dat::zone::ZoneScene, ch: &character::Character, index: usize, p: Vec3, yaw: f32) -> Vec3 {
    if !(1..=8).contains(&index) {
        return p;
    }
    let Some(last) = ch.parts.iter().find(|part| part.name.ends_with(" footwear")) else {
        return p;
    };
    let idle: Vec<_> = ch.find_animations("idl").into_iter().map(|a| (a, 0.)).collect();
    let bones = character::pose(&ch.skeleton, &idle);
    // Use actual contact vertices. Ignore the top guard, sloping arch and rim.
    let rotation = Mat4::from_rotation_y(yaw - std::f32::consts::FRAC_PI_2);
    let posed = character::skin(last, &bones);
    let mut tests: Vec<_> = posed
        .iter()
        .step_by(3)
        .filter(|(v, _)| v.y > -0.0045)
        .map(|(v, _)| (p + game(rotation.transform_vector3(*v)), f32::NEG_INFINITY))
        .collect();
    if tests.is_empty() {
        return p;
    }
    let mut count = 0;
    for m in &scene.meshes {
        let excludes =
            |a: Vec3, b: Vec3| a.x > p.x + 0.551 || b.x < p.x - 0.551 || a.z > p.z + 0.551 || b.z < p.z - 0.551;
        if excludes(Vec3::from(m.min), Vec3::from(m.max)) {
            continue;
        }
        for model in &m.models {
            for idx in model.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| game(Vec3::from(model.vertices[idx[k] as usize].pos)));
                let lo = a.min(b).min(c);
                let hi = a.max(b).max(c);
                if excludes(lo, hi) || lo.y > p.y + 0.086 || hi.y < p.y - 0.04 {
                    continue;
                }
                let d = b - a;
                let e = c - a;
                let nd = d.cross(e);
                if nd.y.abs() < 0.000001 || nd.y * nd.y < 0.964 * nd.length_squared() {
                    continue;
                }
                count += 1;
                for (sample, level) in &mut tests {
                    if sample.x < lo.x || sample.x > hi.x || sample.z < lo.z || sample.z > hi.z {
                        continue;
                    }
                    let q = *sample - a;
                    let u = (e.x * q.z - e.z * q.x) / nd.y;
                    let v = (q.x * d.z - q.z * d.x) / nd.y;
                    if u >= -0.00001 && v >= -0.00001 && u + v <= 1.00001 {
                        let floor = a.y + u * d.y + v * e.y;
                        *level = level.max(floor - sample.y);
                    }
                }
            }
        }
    }
    let mut samples: Vec<_> = tests.iter().map(|v| v.1).filter(|y| y.is_finite()).collect();
    if samples.len() * 3 < tests.len() * 2 {
        eprintln!("Footing {index}: no broad support at the station");
        return p;
    }
    samples.sort_by(|a, b| a.total_cmp(b));
    let low = samples[0];
    let mid = samples[samples.len() / 2];
    let upper = samples[samples.len() * 97 / 100];
    let high = *samples.last().unwrap();
    let lift = (upper.min(mid + 0.019) + 0.0003).clamp(-0.004, 0.076);
    println!(
        "Footing {index}: {} samples on {count} faces, mm {:.2}/{:.2}/{:.2}/{:.2}, applied {:.2}",
        samples.len(),
        low * 1000.,
        mid * 1000.,
        upper * 1000.,
        high * 1000.,
        lift * 1000.
    );
    p + Vec3::Y * lift
}
