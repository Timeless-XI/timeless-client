//! Timeless XI: mod updates while playing (owner 2026-12-10: "as much ability to update without player interruption
//! as possible"). The standard Lua mods come from the catalogue on GitHub (client/catalogue.rs); the client used to
//! check them only when it started. Now it checks every CHECK in the world too, and at once when the server asks
//! (a SYSTEM_3 line `TLU|mods`, timeless-server `!modsupdate`): an installed mod with a newer version is fetched on a
//! worker thread and reloaded in place by the mod host (lua::Host::live_reload), with a line in the chat.

use super::super::World;
use super::super::catalogue;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

/// How often the catalogue is checked while playing.
const CHECK: Duration = Duration::from_secs(10 * 60);
/// The server's marker (SYSTEM_3 line, kept out of the log).
pub const KIND: u8 = 29;
pub const MARK: &str = "TLU|";

#[derive(Default)]
pub struct LiveMods {
    next: Option<Instant>,
    /// The server asked for a check now.
    asked: bool,
    job: Option<Receiver<Vec<(String, String)>>>,
}

/// The mods installed here with a newer version in the catalogue, fetched and placed: (id, version).
fn fetch_updates() -> Vec<(String, String)> {
    let root = crate::config::mods_dir();
    let list = match catalogue::fetch(catalogue::List::Mods) {
        Ok(l) => l,
        Err(e) => {
            log::info!("live mods: the catalogue: {e:#}");
            return Vec::new();
        }
    };
    let mut out = Vec::new();
    for e in &list {
        let have = catalogue::installed(&root, &e.id);
        // Installed and older: brought up to date. Not installed: left alone (the player's choice).
        if have.is_some() && catalogue::offer(e, have.as_deref()) == Some(true) {
            match catalogue::install(e, &root, &std::sync::atomic::AtomicU32::new(0)) {
                Ok(_) => {
                    log::info!("live mods: {} updated to {}", e.id, e.version);
                    out.push((e.id.clone(), e.version.clone()));
                }
                Err(err) => log::warn!("live mods: {}: {err:#}", e.id),
            }
        }
    }
    out
}

/// A line from the server: `TLU|mods` asks for a check now.
pub fn line(w: &mut World, text: &str) {
    if text[MARK.len()..].starts_with("mods") {
        w.tl_live_mods.asked = true;
    }
}

/// Each frame in the world: a check when due (one at a time), and the updated mods handed to the mod host.
pub fn tick(w: &mut World) {
    if !w.lua.started() {
        return;
    }
    let now = Instant::now();
    let l = &mut w.tl_live_mods;
    if let Some(rx) = &l.job {
        match rx.try_recv() {
            Ok(done) => {
                l.job = None;
                w.lua.live_reload.extend(done.into_iter().map(|(id, _)| id));
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => l.job = None,
        }
        return;
    }
    // The first check one CHECK after the world starts (the start already brought the mods up to date).
    let due = *l.next.get_or_insert(now + CHECK);
    if now < due && !l.asked {
        return;
    }
    l.asked = false;
    l.next = Some(now + CHECK);
    let (tx, rx) = channel();
    std::thread::Builder::new()
        .name("live-mods".into())
        .spawn(move || {
            let _ = tx.send(fetch_updates());
        })
        .ok();
    l.job = Some(rx);
}

#[cfg(test)]
mod tests {
    #[test]
    fn marker() {
        assert!("TLU|mods".starts_with(super::MARK));
        assert!("TLU|mods"[super::MARK.len()..].starts_with("mods"));
    }
}
