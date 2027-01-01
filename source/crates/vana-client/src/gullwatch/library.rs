use super::*;
use crate::dat::zone::{self, ZoneScene};
pub fn scene(index: &dat::DatIndex, zone_id: u32) -> Result<ZoneScene> {
    let env = zone::Keys::from_ffximain(&std::fs::read(dat::ffximain(&index.game_dir().join("FINAL FANTASY XI")))?)?;
    zone::load_scene(&env, &index.read(zone::file_id(zone_id))?)
}
