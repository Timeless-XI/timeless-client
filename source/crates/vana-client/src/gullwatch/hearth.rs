use std::time::{SystemTime, UNIX_EPOCH};
const EPOCH: u64 = 1_009_810_800;
pub fn seconds() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs().saturating_sub(EPOCH)
}
pub fn clock_hands() -> f32 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    (now.as_secs().saturating_sub(EPOCH) % 3456) as f32 + now.subsec_nanos() as f32 * 1.0e-9f32
}
pub fn phase() -> f32 {
    let day = ((seconds() / 3456) % 84) as f32;
    (day - 4.) * std::f32::consts::TAU / 84.
}
