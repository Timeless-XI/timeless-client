//! Timeless XI, the developer's PC only (`timeless-dev.txt` beside the config): live shader reload (owner 2026-12-17,
//! "do 1 and 3").
//!
//! A WGSL file in `dev-shaders\` beside the config stands in for a built-in shader once it has been written after the
//! game started (so a fresh build always starts from its own shaders, and a leftover file never hides a newer one):
//!
//! | file | replaces |
//! |---|---|
//! | `zone.wgsl` | render/zone.wgsl: the scenery, the ground, people and monsters |
//! | `cover.wgsl` | render/cover.rs `WGSL`: the grass, flowers and the rest of the ground cover |
//! | `mud.wgsl` | render/mud.rs `WGSL`: the custom monsters' effects and the wildlife |
//! | `atmos.wgsl` | render/atmos.rs `WGSL`: the morning mist and the distance haze |
//!
//! The app looks every half second (`Watch::poll`); a changed file is checked with naga first, then built on the GPU
//! inside an error scope (`App`'s reload, client/mod.rs `dev_shaders`); a file that doesn't build is reported and
//! the shader in use stays. The renderers ask [`source`] for their source whenever they build.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Instant, SystemTime};

pub const NAMES: [&str; 4] = ["zone", "cover", "mud", "atmos"];

/// The folder: `dev-shaders` beside the config.
pub fn dir() -> PathBuf {
    crate::config::config_path().with_file_name("dev-shaders")
}

/// The overrides in force, by name.
static ACTIVE: Mutex<Option<HashMap<&'static str, String>>> = Mutex::new(None);

/// The source to build `name` from: the override in force, else the built-in.
pub fn source(name: &str, builtin: &str) -> String {
    ACTIVE
        .lock()
        .ok()
        .and_then(|a| a.as_ref().and_then(|m| m.get(name).cloned()))
        .unwrap_or_else(|| builtin.to_string())
}

/// Puts an override in force (Some) or takes it away (None).
pub fn set(name: &'static str, src: Option<String>) {
    if let Ok(mut a) = ACTIVE.lock() {
        let m = a.get_or_insert_with(HashMap::new);
        match src {
            Some(s) => {
                m.insert(name, s);
            }
            None => {
                m.remove(name);
            }
        }
    }
}

/// The names with an override in force.
pub fn active() -> Vec<&'static str> {
    let mut v: Vec<&'static str> =
        ACTIVE.lock().ok().and_then(|a| a.as_ref().map(|m| m.keys().copied().collect())).unwrap_or_default();
    v.sort();
    v
}

/// naga's word on a source: None if it parses and validates.
pub fn check(src: &str) -> Option<String> {
    use wgpu::naga;
    let module = match naga::front::wgsl::parse_str(src) {
        Ok(m) => m,
        Err(e) => return Some(e.emit_to_string(src)),
    };
    let mut v = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
    v.validate(&module).err().map(|e| e.emit_to_string(src))
}

/// Watches the folder.
pub struct Watch {
    started: SystemTime,
    last: Instant,
    seen: HashMap<&'static str, SystemTime>,
}

impl Default for Watch {
    fn default() -> Self {
        Self { started: SystemTime::now(), last: Instant::now(), seen: HashMap::new() }
    }
}

impl Watch {
    /// The files written since the game started and changed since last seen, with their text (every half second).
    pub fn poll(&mut self) -> Vec<(&'static str, String)> {
        if self.last.elapsed().as_secs_f32() < 0.5 {
            return Vec::new();
        }
        self.last = Instant::now();
        let d = dir();
        let mut out = Vec::new();
        for name in NAMES {
            let path = d.join(format!("{name}.wgsl"));
            let Ok(t) = std::fs::metadata(&path).and_then(|m| m.modified()) else { continue };
            if t <= self.started || self.seen.get(name) == Some(&t) {
                continue;
            }
            // A file still being written: wait for its time to settle
            if SystemTime::now().duration_since(t).is_ok_and(|a| a.as_secs_f32() < 0.2) {
                continue;
            }
            self.seen.insert(name, t);
            if let Ok(src) = std::fs::read_to_string(&path) {
                out.push((name, src));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The built-in shaders pass the check the overrides go through; a broken one is caught with its message.
    #[test]
    fn check_catches_errors() {
        assert_eq!(check(super::super::mud::WGSL), None);
        assert_eq!(check(super::super::cover::WGSL), None);
        assert_eq!(check(super::super::atmos::WGSL), None);
        assert_eq!(check(include_str!("zone.wgsl")), None);
        assert!(check("fn f( {").is_some());
        set("mud", Some("x".into()));
        assert_eq!(source("mud", "built in"), "x");
        assert_eq!(active(), vec!["mud"]);
        set("mud", None);
        assert_eq!(source("mud", "built in"), "built in");
    }
}
