use super::{
    Vec3,
    town::{self, Id},
};

pub(super) fn height(race: u8) -> f32 {
    const HEIGHTS: [f32; 8] = [1.63, 1.52, 1.92, 1.82, 0.96, 0.96, 1.57, 2.15];
    HEIGHTS.get(usize::from(race.saturating_sub(1))).copied().unwrap_or(HEIGHTS[0])
}

#[derive(Default)]
pub(super) struct Greeting {
    pub p: Vec3,
    pub time: f32,
    pub salute: f32,
    pub speaking: bool,
    pub eyes: f32,
    pub familiar: bool,
}

type Station = (Vec3, f32, u8, u16, u16);

pub fn cast() -> &'static [Station] {
    static CAST: std::sync::LazyLock<Vec<Station>> = std::sync::LazyLock::new(|| {
        std::iter::once((Vec3::ZERO, 0., 1, 2, 8))
            .chain(town::points().into_iter().filter_map(|p| {
                p.person.map(|(a, r, f, s)| {
                    let platform = if matches!(p.id, Id::Mog | Id::Goods) { 0.61 } else { 0. };
                    (p.p + Vec3::Y * platform, a, r, f, s)
                })
            }))
            .collect()
    });
    &CAST
}
