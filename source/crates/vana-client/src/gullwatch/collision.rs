//! Timeless ground and export geometry, generated from the same decks and
//! solids as the preview's swept walk tests. Moving passengers stay in the
//! deck's local frame and are deliberately absent from the static mesh.
use super::mesh::{Walk, circle, flat, game, rad};
use crate::dat::collision::Collision;
use glam::{Vec3, vec3};

fn side(t: &mut Vec<[Vec3; 3]>, a: Vec3, b: Vec3, h: f32) {
    let up = Vec3::Y * h;
    for tri in [[a, b, b + up], [a, b + up, a + up]] {
        let [p, q, r] = tri.map(game);
        t.push([p, q, r]);
        t.push([p, r, q]);
    }
}
fn floor(t: &mut Vec<[Vec3; 3]>, a: Vec3, b: Vec3, c: Vec3) {
    let [a, b, c] = [a, b, c].map(game);
    t.push(if (c - a).cross(b - a).y < 0. { [a, b, c] } else { [a, c, b] });
}
pub fn make(walk: &Walk) -> Collision {
    let mut ground = Collision::empty((48, 336));
    let mut solids = Vec::new();
    let mut rail = Vec::new();
    for deck in &walk.decks {
        if deck.round {
            let p = deck.a;
            for i in 0..144 {
                let a = p + rad(circle(i, 144)) * deck.width;
                let b = p + rad(circle(i + 1, 144)) * deck.width;
                floor(&mut solids, p, a, b);
                let centre = (a + b) * 0.5;
                let open = walk
                    .decks
                    .iter()
                    .any(|d| !d.round && d.floor(flat(centre), -0.12).is_some_and(|y| (centre.y - y).abs() < 0.65));
                if !open {
                    side(&mut rail, a, b, 1.7);
                }
            }
        } else {
            let (a, b) = (deck.a, deck.b);
            let dir = Vec3::Y.cross(b - a).normalize() * deck.width;
            // Leave a tiny shared seam at the stair landing. At the
            // observatory origin, sin/cos rotated edge coordinates lose
            // several ulps when converted to client space.
            let seam = (b - a).normalize() * 0.009;
            let (a, b) = (a - seam, b + seam);
            floor(&mut solids, a - dir, a + dir, b + dir);
            floor(&mut solids, a - dir, b + dir, b - dir);
            // A level stair apron runs into the island. Stop its invisible
            // side walls where the island floor takes over, leaving diagonal
            // approaches open without exposing the end of the slope.
            let mut end = b;
            if (b.y - a.y).abs() < 0.001 && (b - a).length() < 1.4 {
                for rim in walk.decks.iter().filter(|r| r.round && (r.a.y - b.y).abs() < 0.01) {
                    let axis = (b - a).normalize();
                    let delta = b - rim.a;
                    let along = delta.dot(axis);
                    let half = (rim.width * rim.width - (delta - axis * along).length_squared()).max(0.).sqrt();
                    if along < 0. && half + along > 0. {
                        end = b - axis * (half + along - 0.32).clamp(0., (b - a).length() - 0.01);
                    }
                }
            }
            side(&mut rail, a - dir, end - dir, 1.62);
            side(&mut rail, a + dir, end + dir, 1.62);
        }
    }
    for obstacle in &walk.blocks {
        let x = vec3(obstacle.right.x, 0., obstacle.right.y);
        let z = x.cross(Vec3::Y);
        let point = |j: usize| {
            if obstacle.round {
                obstacle.p + rad(circle(j, 16)) * obstacle.w.x
            } else {
                obstacle.p + x * obstacle.w.x * [-1., 1., 1., -1.][j % 4] + z * obstacle.w.y * [-1., -1., 1., 1.][j % 4]
            }
        };
        for j in 0..if obstacle.round { 16 } else { 4 } {
            side(&mut solids, point(j), point(j + 1), obstacle.h);
        }
    }
    for &(a, b) in &walk.rail_faces {
        side(&mut rail, a, b, 1.24);
    }
    ground.add_tris(&solids, false);
    ground.add_tris(&rail, true);
    ground
}

#[cfg(test)]
pub fn verify(scene: &crate::dat::zone::ZoneScene, walk: &Walk) -> anyhow::Result<()> {
    let collision = scene.collision.as_ref().unwrap();
    let ground = crate::client::ground::Ground::build(scene);
    // Sample both ends and the centre of each straight span, with the
    // same body sweep used by the network client. Also check both shadow modes.
    // Export the exact same town collision the client sweeps, including stair
    // landings and camera-pass rails. Never mix the hall's displaced origin in.
    if let Some(path) = std::env::var_os("AEVORA_TEST_TOWN") {
        use std::io::Write;
        let mut out = std::io::BufWriter::new(std::fs::File::create_new(path)?);
        for (i, tri) in collision.tris.iter().enumerate() {
            if tri[0].z < -300. { continue; }
            let class = if collision.cam_pass[i] { 2 } else if collision.normals[i].y < -0.49 { 0 } else { 1 };
            out.write_all(&[class])?;
            for p in tri {
                for component in p.to_array() { out.write_all(&component.to_le_bytes())?; }
            }
        }
        out.flush()?;
    }
    let mut barriers = 0;
    for &(a, b) in &walk.rail_faces {
        if a.distance(b) < 1. {
            continue;
        }
        let dir = Vec3::Y.cross(b - a).normalize();
        let centre = (a + b) * 0.5;
        let deck = walk
            .decks
            .iter()
            .filter(|d| d.round)
            .min_by(|x, y| x.a.distance_squared(centre).total_cmp(&y.a.distance_squared(centre)))
            .unwrap();
        let out = if dir.dot(centre - deck.a) > 0. { dir } else { -dir };
        for f in [0.1, 0.5, 0.9] {
            let p = game(a.lerp(b, f));
            let stop = ground.walk(p - out * 1.13, p + out * 0.86, 0.5);
            anyhow::ensure!((stop - p).dot(out) <= -0.44, "crossed a railing at {p:?}: {stop:?}");
            barriers += 1;
        }
    }
    anyhow::ensure!(barriers > 100);
    // A connected bridge graph alone missed the two bottlenecks behind
    // the houses. Sweep from both sides of each building out on to the span.
    let traverse = |a: Vec3, b: Vec3| -> anyhow::Result<()> {
        let mut at = a;
        let n = (a.distance(b) * 16.).ceil() as usize;
        for j in 1..=n {
            let target = a.lerp(b, j as f32 / n as f32);
            at = ground.walk(at, target, 0.5);
            anyhow::ensure!(flat(at - target).length() < 0.045,
                "obstructed passage {a:?} to {b:?} at {at:?}, expected {target:?}");
        }
        Ok(())
    };
    for hand in [-1., 1.] {
        let o = vec3(25. * hand, -1., -26.);
        for side in [-1., 1.] {
            let mut prev = o + vec3(5.25 * hand, 0., 6.71 * side);
            for i in 1..=32 {
                let (s, c) = (0.907 * (1. - i as f32 / 32.)).sin_cos();
                let q = o + vec3(8.54 * c * hand, 0., 8.54 * s * side);
                traverse(prev, q)?;
                traverse(q, prev)?;
                prev = q;
            }
            let span = o + vec3(10.03 * hand, 0., 0.);
            traverse(prev, span)?;
            traverse(span, prev)?;
        }
    }
    for z in [32.14, 32.38] {
        let a = vec3(27.07, -6., z);
        let b = vec3(24.05, -6., z);
        traverse(a, b)?;
        traverse(b, a)?;
    }
    println!("Checked both approaches behind the inn and post office and the lamp passage at Rill");
    let mut shadow_faces = 0;
    for (x, z) in [(0., -39.), (14.728, -655.51), (1., -50.), (-2.7, -638.2)] {
        let (a, b, c, d) = ground.decal_range(vec3(x, 0., z)).unwrap();
        for j in c..=d {
            for i in a..=b {
                for any in [true, false] {
                    let faces = ground.cell_tris(i, j, any);
                    for t in faces.chunks_exact(3) {
                        let n = (t[2] - t[0]).cross(t[1] - t[0]);
                        if n.length_squared() < 1e-9 {
                            continue;
                        }
                        anyhow::ensure!(n.normalize().y < -0.49, "vertical shadow at {:?}", t[0]);
                        shadow_faces += 1;
                    }
                }
            }
        }
    }
    anyhow::ensure!(shadow_faces > 0);
    println!("Verified {barriers} rail stops and {shadow_faces} shadow receiver triangles");
    let maera = game(super::town::points()[0].p);
    for start in [super::islands::QUAY, vec3(1.7, 0., -36.4)] {
        let stop = ground.walk(start, maera, 0.5);
        anyhow::ensure!(stop.distance(maera) < 1.5, "Maera approach blocked at {stop:?} from {start:?}");
    }
    let mut checks = 0;
    for d in &walk.decks {
        let mut probe = |p: Vec3| -> anyhow::Result<()> {
            let p = game(p);
            anyhow::ensure!(ground.nearest(p.x, p.z, p.y, 0.055).is_some(), "missing client ground at {p:?}");
            checks += 1;
            Ok(())
        };
        if d.round {
            for i in 0..48 {
                probe(d.a + rad(circle(i, 48)) * d.width * 0.87)?;
            }
        } else {
            for i in 0..=32 {
                let p = d.a.lerp(d.b, i as f32 / 32.);
                let side = Vec3::Y.cross(d.b - d.a).normalize() * d.width * 0.63;
                for q in [p, p - side, p + side] {
                    probe(q)?
                }
            }
        }
    }
    for a in super::town::points() {
        let p = game(a.p);
        anyhow::ensure!(ground.nearest(p.x, p.z, p.y, 0.055).is_some(), "missing floor for {}", a.title);
    }
    anyhow::ensure!(ground.floors(63., 49.).is_empty(), "unexpected floor in the sky");
    println!(
        "Timeless Ground verified {checks} deck probes and all interaction floors on {} collision faces",
        collision.tris.len()
    );
    Ok(())
}
