use super::Vec3;
pub(super) const COUNT: usize = 31;
const LO: f32 = 18.89;
const HI: f32 = 46. - 12.89 - 1.338;
pub(super) fn flight(a: Vec3, b: Vec3) -> bool {
    a.x.abs() < 0.01 && (a.z - LO).abs() < 0.01 && (b.z - 1.338 - HI).abs() < 0.01
}
