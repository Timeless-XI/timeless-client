use super::mesh::*;
use crate::dat::zone::ZoneScene;
use glam::{Vec3, vec3};
use std::f32::consts::PI;
pub const QUAY: Vec3 = vec3(0., 0., -39.);
pub const GREEN: Vec3 = vec3(0., 3., 0.);
pub const RISE: Vec3 = vec3(0., 9., 46.);
pub const MARKET: Vec3 = vec3(-39., 3., 0.);
pub const GARDEN: Vec3 = vec3(39., 3., 0.);
pub const LETTER: Vec3 = vec3(25., 1., -26.);
// Keep a usable promenade between the rear pillars and the bridge posts.
// The same radius drives the landing, collision deck and district map.
pub const PROMENADE: f32 = 11.18;
pub const TIDE: Vec3 = vec3(-25., 1., -26.);
pub const HOLLOW: Vec3 = vec3(30., 6., 31.);
pub const MEADOW: Vec3 = vec3(-30., 6., 31.);
pub const COURT: Vec3 = vec3(-48., 2., -26.);
pub const POND: Vec3 = vec3(48., 1., -26.);
pub const OBS: Vec3 = vec3(0., 0., -630.);
pub const PASTURE: Vec3 = vec3(-48., -3., 116.);
const Y: Vec3 = Vec3::Y;
// The layout here skips district 9 (the Observatory) so its saved bit stays stable.
pub const BRIDGES: [(usize, usize, f32); 16] = [
    (0, 1, 6.),
    (1, 2, 6.),
    (1, 3, 5.),
    (1, 4, 5.),
    (0, 5, 3.6),
    (0, 6, 3.6),
    (5, 3, 3.6),
    (6, 4, 3.6),
    (3, 8, 3.6),
    (4, 7, 3.6),
    (7, 2, 3.6),
    (8, 2, 3.6),
    (9, 3, 3.83),
    (10, 4, 3.84),
    (5, 9, 3.71),
    (6, 10, 3.71),
];
pub fn crossings() -> impl Iterator<Item = (usize, usize)> {
    let idx = |i| if i >= 9 { i + 1 } else { i };
    BRIDGES.into_iter().map(move |(a, b, _)| (idx(a), idx(b))).chain([(0, 9)])
}
#[cfg(test)]
pub fn make(index: &crate::dat::DatIndex) -> anyhow::Result<(ZoneScene, Walk)> {
    district(index, None)
}
pub(super) fn district(index: &crate::dat::DatIndex, hall: Option<bool>) -> anyhow::Result<(ZoneScene, Walk)> {
    let start = std::time::Instant::now();
    let mut b = Builder::default();
    let star = super::everglass::Star::load(index)?;
    let mut sheet = super::atelier::Sheet::new(&star);
    let art = start.elapsed();
    super::textiles::prepare(index, &mut sheet)?;
    let materials = start.elapsed();
    log::info!("Aevora pigments {:?}, materials {:?}", art, materials - art);
    // Separate random streams, seeded at the approved layout's boundaries.
    // A lantern or book added to one area cannot move the other area's trees.
    const GLASS_SEED: u32 = 2_753_566_326;
    const VILLAGE_SEED: u32 = 3_739_550_983;
    if hall == Some(true) {
        super::textiles::paradox(index, &mut sheet, None)?;
        // The quay's gate and two beacon dials occupy slots 0..3 in the shader.
        b.walk.wheels.resize(3, (Vec3::ZERO, Vec3::Y, 0.));
        super::observatory::build(&mut b, &mut Rng(GLASS_SEED), &star);
        anyhow::ensure!(b.walk.wheels.len() == 7, "unexpected Observatory dial count");
        super::clockwork::install(&mut b);
        return Ok(b.finish_zone(sheet, hall));
    }
    let mut rng = Rng(7498);
    let layout = [
        (QUAY, 12., ROAD),
        (GREEN, 20., ROAD),
        (RISE, 14., ROAD),
        (MARKET, 14., ROAD),
        (GARDEN, 14., GRASS),
        (TIDE, PROMENADE, ROAD),
        (LETTER, PROMENADE, ROAD),
        (HOLLOW, 9., GRASS),
        (MEADOW, 9., GRASS),
        (COURT, 10.9, ROAD),
        (POND, 10.9, GRASS),
    ];
    let mut gaps = vec![vec![]; layout.len()];
    for &(p, r, s) in &layout {
        b.isle(p, r, s, true, &mut rng)
    }
    for (i, j, w) in BRIDGES {
        let (p, r, _) = layout[i];
        let (q, t, _) = layout[j];
        let d = (q - p).with_y(0.).normalize();
        let a = d.x.atan2(d.z);
        gaps[i].push((a, w * 0.5 + 0.19));
        gaps[j].push((a + PI, w * 0.5 + 0.19));
        let lo = p + d * (r - 1.11);
        let hi = q - d * (t - 1.11);
        let steps = ((hi.y - lo.y).abs() * 5.8).max(lo.distance(hi) * 1.82).ceil() as usize;
        b.bridge(lo, hi, w, if super::stairs::flight(lo, hi) { super::stairs::COUNT } else { steps });
    }
    for (i, a) in [(1, -0.82), (1, 0.82), (2, -2.56), (2, 2.56), (4, 1.56)] {
        let (p, r, _) = layout[i];
        b.spill(p + rad(a) * r, a, 3.);
        gaps[i].push((a, 2.1))
    }
    // Remove only the rails inside the new street fronts.
    for (i, a, r) in [(1, 2.654, 3.2), (1, -2.672, 3.2), (3, -1.562, 9.63), (3, -0.413, 4.9)] {
        gaps[i].push((a, r));
    }
    for (i, &(p, r, _)) in layout.iter().enumerate() {
        b.rail(p, r - 0.4, &gaps[i], i != 7 && i != 8)
    }
    b.gate(QUAY - Vec3::Z * 7.9, 0.);
    b.compass(QUAY + Y * 0.012, 4.74);
    b.arch(QUAY + Vec3::Z * 8.59, 0., 4.02, 4.15, 1.32);
    b.compass(GREEN + Y * 0.012, 8.6);
    b.fountain(GREEN, 3.26);
    super::shrine::build(&mut b);
    super::raceway::build(&mut b);
    super::textiles::paradox(index, &mut sheet, Some(&mut b))?;
    b.beacon(RISE + Vec3::Z * 3.);
    for k in [-1., 1.] {
        b.spire(RISE + vec3(k * 9.1, 0., -2.), 1.36, 14.);
        b.block(RISE + vec3(k * 9.1, 0., -2.), 1.6, 14.);
        b.spire(QUAY + vec3(k * 6.1, 0., 7.1), 1.05, 9.);
        b.block(QUAY + vec3(k * 6.1, 0., 7.1), 1.2, 9.);
        b.arch(GREEN + vec3(k * 17.7, 0., 0.), PI * 0.5, 3.26, 3.66, 1.12);
        super::cloister::arcade(&mut b, k);
    }
    super::portico::dress(&mut b, &mut Rng(548572));
    super::hills::horizon(&mut b, &mut Rng(71167));
    super::festivals::build(&mut b, &mut Rng(27613));
    if hall.is_none() {
        super::observatory::build(&mut b, &mut Rng(GLASS_SEED), &star);
    }
    let mut rng = Rng(VILLAGE_SEED);
    super::garden::build(&mut b, &mut rng);
    super::market::build(&mut b, &mut rng);
    super::houses::build(&mut b, &mut rng);
    super::horizon::build(&mut b, &mut rng);
    super::port::build(&mut b, &mut rng);
    super::interior::dress(&mut b, &mut Rng(55687));
    super::village::build(&mut b, &mut Rng(287231));
    super::ridge::build(&mut b, &mut Rng(874687));
    super::stock::build(&mut b);
    super::ginnel::build(&mut b);
    super::silk::dress(&mut b, &mut Rng(7747));
    super::bloom::build(&mut b, &mut Rng(441497));
    if hall == Some(false) {
        super::late_boat::dress(&mut b);
    }
    if hall.is_none() {
        super::clockwork::install(&mut b);
    }
    log::info!("Aevora layout total {:?}", start.elapsed() - materials);
    Ok(b.finish_zone(sheet, hall))
}
