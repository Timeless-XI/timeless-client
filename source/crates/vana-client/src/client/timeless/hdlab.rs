//! Timeless XI: HD Lab, a GM's bench for judging the HD work fairly (owner 2026-12-14). Its window
//! (modern/tlhdlab.rs) opens from the Command Menu for a GM (the server's GM level) or on the developer's PC:
//!
//! - One switch for all the HD work: off shows the world as retail draws it (config::HdLook::RETAIL), on puts back
//!   the player's own settings. The settings are held in the config while off and never saved that way.
//! - Saved viewpoints: the camera goes to the same place and angle every time (our view only; the character stays),
//!   so pictures taken days apart line up. Five in West Ronfaure to start; any can be set to the current view.
//! - The hour on this screen only (dawn, noon, dusk, night), as an event's held clock: the server's clock and other
//!   players are untouched.
//! - The frame rate and frame time (client/perf.rs's two-second window), and readings logged to a CSV.
//! - A before / after picture: the view with the HD work off and on, side by side in one PNG, the HUD hidden.
//!
//! Closing the window puts everything back: the HD settings, the game's camera and the live hour.

use super::super::World;
use crate::render::Camera;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The four test lights: (label, minute of the Vana'diel day).
pub const HOURS: [(&str, u32); 4] = [("Dawn", 6 * 60), ("Noon", 12 * 60), ("Dusk", 18 * 60), ("Night", 23 * 60)];

/// Seconds a before / after picture waits after each switch, so the lighting and the grass have settled.
const SETTLE: f32 = 1.5;

/// A saved view. With `above_ground`, the eye's and the look point's y are heights above the ground at their x, z
/// (found when the view is taken, so a default needs no exact height); otherwise they are the zone's own (y down).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub name: String,
    pub zone: u16,
    pub eye: [f32; 3],
    pub look: [f32; 3],
    #[serde(default)]
    pub above_ground: bool,
}

/// The five West Ronfaure (zone 100) views to start with, placed from the zone's own model and collision:
/// - the castle gate: on the road that runs east along z 377 to San d'Oria's gate (the ron_gate meshes at x -180);
/// - the road: the north-south stretch at x -541 (ron_ro's road texels);
/// - the pond: the spring's bank (the izu meshes, x -440..-280, z -480..-400), looking across it;
/// - the forest: the trees' densest stretch (x -320..-200, z -160..-80);
/// - the cliffs: below the rock ridge along z 0 (gake_6_m, about 16 yalms over the meadow), looking up at it.
/// Heights are above the ground there.
pub fn default_spots() -> Vec<Spot> {
    let s = |name: &str, eye: [f32; 3], look: [f32; 3]| Spot {
        name: name.to_string(),
        zone: 100,
        eye,
        look,
        above_ground: true,
    };
    vec![
        s("Castle gate", DEFAULTS[0].0, DEFAULTS[0].1),
        s("The road", DEFAULTS[1].0, DEFAULTS[1].1),
        s("The pond", DEFAULTS[2].0, DEFAULTS[2].1),
        s("The forest", DEFAULTS[3].0, DEFAULTS[3].1),
        s("The cliffs", DEFAULTS[4].0, DEFAULTS[4].1),
    ]
}

/// (eye, look) of the default spots: x, height above the ground, z.
const DEFAULTS: [([f32; 3], [f32; 3]); 5] = [
    ([-235.0, 2.2, 377.0], [-180.0, 6.0, 377.0]),
    ([-541.0, 3.5, 222.0], [-538.0, 1.5, 275.0]),
    ([-290.0, 6.0, -470.0], [-360.0, 0.0, -440.0]),
    ([-250.0, 1.8, -150.0], [-215.0, 2.5, -112.0]),
    ([-420.0, 4.0, -30.0], [-420.0, 0.0, 0.0]),
];

/// One logged reading.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub at: String,
    pub spot: String,
    pub hour: String,
    pub hd: bool,
    pub fps: f32,
    pub ms: f32,
    pub cpu_ms: f32,
}

impl Reading {
    pub fn csv(&self) -> String {
        format!(
            "{},{},{},{},{:.1},{:.2},{:.2}",
            self.at,
            self.spot.replace(',', " "),
            self.hour,
            if self.hd { "HD" } else { "Retail" },
            self.fps,
            self.ms,
            self.cpu_ms
        )
    }
}

pub const CSV_HEADER: &str = "time,view,hour,look,fps,frame ms,cpu ms";

/// A before / after picture in progress.
#[derive(Clone, Debug, PartialEq)]
pub struct Compare {
    pub stage: Stage,
    since: Instant,
    pub off_path: PathBuf,
    pub on_path: PathBuf,
    pub out: PathBuf,
    /// The HUD and the switch as they were.
    hud: bool,
    was_off: bool,
    /// Frames waited for the files.
    waited: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Retail's look asked for: settling.
    SettleOff,
    /// Its picture asked for.
    ShootOff,
    /// HD asked for: settling.
    SettleOn,
    ShootOn,
    /// Both taken: back as it was, the two put side by side once written.
    Join,
}

#[derive(Default)]
pub struct HdLab {
    pub open: bool,
    /// The world shows retail's look (the switch off); what the window shows, App::hd_switch keeps it true to the config.
    pub hd_off: bool,
    /// A switch asked for (true: retail's look), for App::hd_switch.
    pub switch: Option<bool>,
    /// How many HD settings are on (the player's own), for the switch's label.
    pub hd_count: usize,
    /// The view in force (an index into `spots`) and where it resolved to (eye, look).
    pub spot: Option<usize>,
    pub view: Option<(Vec3, Vec3)>,
    /// The test light in force (an index into HOURS).
    pub hour: Option<usize>,
    pub spots: Vec<Spot>,
    loaded: bool,
    /// From client/perf.rs's last window, copied each frame by the app.
    pub fps: f32,
    pub cpu_ms: f32,
    pub worst_ms: f32,
    /// The frame limit in force ("unlimited" or "60 fps"), so a capped number isn't taken for the cost.
    pub limit: String,
    pub readings: Vec<Reading>,
    pub compare: Option<Compare>,
    /// The picture due this frame (App::shot_requests takes it).
    shoot: Option<PathBuf>,
    pub note: Option<(String, Instant)>,
}

fn spots_path() -> PathBuf {
    crate::config::config_path().with_file_name("timeless-hdlab.json")
}

/// Where the pictures and the readings go: Pictures \ Timeless XI \ HD Lab.
pub fn out_dir() -> PathBuf {
    super::director::photo_dir().join("HD Lab")
}

fn stamp() -> String {
    let t = jiff::Zoned::now();
    format!("{:04}-{:02}-{:02} {:02}.{:02}.{:02}", t.year(), t.month(), t.day(), t.hour(), t.minute(), t.second())
}

/// Whether this player may use HD Lab: a GM (the server's level, client/gm.rs) or the developer's PC.
pub fn allowed(w: &World) -> bool {
    w.gm.level > 0 || super::looks::dev_enabled()
}

impl HdLab {
    pub fn say(&mut self, s: impl Into<String>) {
        self.note = Some((s.into(), Instant::now()));
    }

    fn load(&mut self) {
        if std::mem::replace(&mut self.loaded, true) {
            return;
        }
        self.spots = std::fs::read_to_string(spots_path())
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<Spot>>(&s).ok())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(default_spots);
    }

    fn save(&mut self) {
        let path = spots_path();
        let saved = serde_json::to_vec_pretty(&self.spots)
            .map_err(anyhow::Error::from)
            .and_then(|b| std::fs::write(&path, b).map_err(anyhow::Error::from));
        if let Err(e) = saved {
            log::warn!("hd lab: saving the views to {}: {e:#}", path.display());
            self.say("Couldn't save the views.");
        }
    }

    /// The window is up and nothing is being pictured.
    pub fn panel_shown(&self) -> bool {
        self.open && self.compare.is_none()
    }

    /// The label of the hour in force.
    pub fn hour_label(&self) -> &'static str {
        self.hour.and_then(|h| HOURS.get(h)).map_or("Live", |h| h.0)
    }

    pub fn spot_label(&self) -> String {
        self.spot.and_then(|k| self.spots.get(k)).map_or_else(|| "Free".to_string(), |s| s.name.clone())
    }
}

pub fn open(w: &mut World) {
    if !allowed(w) {
        return;
    }
    w.hdlab.load();
    w.hdlab.open = true;
}

/// Closes the window: the HD settings, the camera and the hour back as they were.
pub fn close(w: &mut World) {
    let h = &mut w.hdlab;
    if let Some(c) = h.compare.take() {
        w.ui_hidden = c.hud;
    }
    let h = &mut w.hdlab;
    h.open = false;
    h.spot = None;
    h.view = None;
    h.hour = None;
    h.shoot = None;
    if h.hd_off {
        h.switch = Some(false);
    }
}

/// Asks for the HD work off (retail's look) or on.
pub fn set_hd(w: &mut World, off: bool) {
    if w.hdlab.hd_off != off {
        w.hdlab.switch = Some(off);
    }
}

/// Takes a saved view (None: the game's camera back).
pub fn go_to(w: &mut World, k: Option<usize>) {
    w.hdlab.spot = k.filter(|&k| k < w.hdlab.spots.len());
    w.hdlab.view = None;
    if let Some(k) = w.hdlab.spot {
        let spot = w.hdlab.spots[k].clone();
        if w.zone != Some(spot.zone) {
            w.hdlab.spot = None;
            w.hdlab.say(format!("{} is in another zone.", spot.name));
            return;
        }
        w.hdlab.view = resolve(w, &spot);
        if w.hdlab.view.is_none() {
            // The ground isn't loaded yet: step() tries again.
            log::debug!("hd lab: {} waits for the ground", spot.name);
        }
    }
}

/// Holds the test light `k` (None: the live hour).
pub fn set_hour(w: &mut World, k: Option<usize>) {
    w.hdlab.hour = k.filter(|&k| k < HOURS.len());
}

/// Sets saved view `k` to the camera as it is now (the game's camera, or the view in force).
pub fn set_here(w: &mut World, k: usize, cam: &Camera) {
    let Some(zone) = w.zone else { return };
    let Some(s) = w.hdlab.spots.get_mut(k) else { return };
    s.zone = zone;
    s.eye = cam.eye.to_array();
    // 20 yalms along the view: far enough that the view's angle survives the save's rounding.
    s.look = (cam.eye + (cam.target - cam.eye).normalize_or(Vec3::Z) * 20.0).to_array();
    s.above_ground = false;
    let name = s.name.clone();
    w.hdlab.save();
    w.hdlab.say(format!("{name} now shows this view."));
    if w.hdlab.spot == Some(k) {
        go_to(w, Some(k));
    }
}

/// Puts the five West Ronfaure views back as they came.
pub fn reset_spots(w: &mut World) {
    w.hdlab.spots = default_spots();
    w.hdlab.save();
    w.hdlab.say("The views are back to the first five.");
    let k = w.hdlab.spot;
    go_to(w, k);
}

/// Where a spot's eye and look point are in this zone, its heights above the ground found now.
pub fn resolve(w: &World, s: &Spot) -> Option<(Vec3, Vec3)> {
    if !s.above_ground {
        return Some((Vec3::from(s.eye), Vec3::from(s.look)));
    }
    on_ground(w.ground.as_ref()?, s)
}

/// A spot's eye and look point over this ground.
pub fn on_ground(g: &super::super::ground::Ground, s: &Spot) -> Option<(Vec3, Vec3)> {
    let (eye, look) = (Vec3::from(s.eye), Vec3::from(s.look));
    if !s.above_ground {
        return Some((eye, look));
    }
    // y points down: the highest face is the smallest y.
    let top = |x: f32, z: f32| g.highest_between(x, z, -100_000.0, 100_000.0);
    let ey = top(eye.x, eye.z)?;
    let ly = top(look.x, look.z).unwrap_or(ey);
    Some((Vec3::new(eye.x, ey - eye.y, eye.z), Vec3::new(look.x, ly - look.y, look.z)))
}

/// HD Lab's camera while a view is in force, with the game camera's field of view.
pub fn camera(w: &World) -> Option<Camera> {
    let h = &w.hdlab;
    if !h.open || h.spot.is_none() {
        return None;
    }
    let (eye, look) = h.view?;
    let dir = (look - eye).normalize_or(Vec3::Z);
    let game = super::super::camera::view(w);
    Some(Camera { eye, target: eye + dir * 10.0, up: super::director::up_of(dir, 0.0), fov_y: game.fov_y })
}

/// The hour HD Lab holds on this screen, read as an event's held clock is.
pub fn clock(w: &World) -> Option<super::super::event::HeldClock> {
    let h = &w.hdlab;
    let k = h.hour.filter(|_| h.open)?;
    Some(super::super::event::HeldClock { day: None, minute: HOURS[k].1, moon: false })
}

/// Logs a reading of the frame rate with the view, the hour and the look in force.
pub fn log_reading(w: &mut World) {
    let h = &mut w.hdlab;
    if h.fps <= 0.0 {
        h.say("No frame rate yet: give it two seconds.");
        return;
    }
    let r = Reading {
        at: stamp(),
        spot: h.spot_label(),
        hour: h.hour_label().to_string(),
        hd: !h.hd_off,
        fps: h.fps,
        ms: 1000.0 / h.fps,
        cpu_ms: h.cpu_ms,
    };
    let dir = out_dir();
    let path = dir.join("readings.csv");
    let fresh = !path.exists();
    let written = std::fs::create_dir_all(&dir).and_then(|_| {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
        if fresh {
            writeln!(f, "{CSV_HEADER}")?;
        }
        writeln!(f, "{}", r.csv())
    });
    match written {
        Ok(()) => h.say(format!("Logged to {}", path.display())),
        Err(e) => {
            log::warn!("hd lab: {}: {e}", path.display());
            h.say("Logged here, but the CSV couldn't be written.");
        }
    }
    h.readings.push(r);
    if h.readings.len() > 40 {
        h.readings.remove(0);
    }
}

/// Starts a before / after picture of the view as it is.
pub fn compare(w: &mut World) {
    if w.hdlab.compare.is_some() {
        return;
    }
    let dir = out_dir();
    let name = format!("{} {} {}", super::director::file_name(&w.hdlab.spot_label()), w.hdlab.hour_label(), stamp());
    let c = Compare {
        stage: Stage::SettleOff,
        since: Instant::now(),
        off_path: dir.join(format!("{name} retail.png")),
        on_path: dir.join(format!("{name} HD.png")),
        out: dir.join(format!("{name} retail vs HD.png")),
        hud: w.ui_hidden,
        was_off: w.hdlab.hd_off,
        waited: 0,
    };
    w.ui_hidden = true;
    w.hdlab.compare = Some(c);
    set_hd(w, true);
}

/// The picture due this frame, if one is (App::shot_requests).
pub fn photo_due(w: &mut World) -> Option<PathBuf> {
    w.hdlab.shoot.take()
}

/// Each frame: a view waiting for the ground, and the before / after picture's steps.
pub fn step(w: &mut World) {
    if !w.hdlab.open {
        return;
    }
    if let Some(k) = w.hdlab.spot
        && w.hdlab.view.is_none()
        && let Some(s) = w.hdlab.spots.get(k).cloned()
    {
        w.hdlab.view = resolve(w, &s);
    }
    let Some(mut c) = w.hdlab.compare.take() else { return };
    let settled = c.since.elapsed().as_secs_f32() >= SETTLE && w.hdlab.switch.is_none();
    match c.stage {
        Stage::SettleOff if settled && w.hdlab.hd_off => {
            w.hdlab.shoot = Some(c.off_path.clone());
            c.stage = Stage::ShootOff;
        }
        // Taken (the app took the path this frame): HD on, then settle again.
        Stage::ShootOff if w.hdlab.shoot.is_none() => {
            set_hd(w, false);
            (c.stage, c.since) = (Stage::SettleOn, Instant::now());
        }
        Stage::SettleOn if settled && !w.hdlab.hd_off => {
            w.hdlab.shoot = Some(c.on_path.clone());
            c.stage = Stage::ShootOn;
        }
        Stage::ShootOn if w.hdlab.shoot.is_none() => {
            set_hd(w, c.was_off);
            w.ui_hidden = c.hud;
            c.stage = Stage::Join;
        }
        Stage::Join => {
            c.waited += 1;
            if c.off_path.exists() && c.on_path.exists() {
                match side_by_side(&c.off_path, &c.on_path, &c.out) {
                    Ok(()) => w.hdlab.say(format!("Saved {}", c.out.display())),
                    Err(e) => {
                        log::warn!("hd lab: joining the pictures: {e:#}");
                        w.hdlab.say(format!("Saved the two pictures in {}", out_dir().display()));
                    }
                }
                return;
            }
            // About five seconds at 60 fps: the pictures are written in the frame they're taken, so they failed.
            if c.waited > 300 {
                w.hdlab.say("The pictures weren't written: see the client log.");
                return;
            }
        }
        _ => {}
    }
    w.hdlab.compare = Some(c);
}

/// An 8-bit PNG as RGBA.
fn read_rgba(path: &Path) -> anyhow::Result<(u32, u32, Vec<u8>)> {
    let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path)?));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info()?;
    let mut buf = vec![0; r.output_buffer_size().unwrap_or(0)];
    let info = r.next_frame(&mut buf)?;
    let (w, h) = (info.width, info.height);
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf[..(w * h * 4) as usize].to_vec(),
        png::ColorType::Rgb => {
            buf[..(w * h * 3) as usize].chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect()
        }
        png::ColorType::Grayscale => buf[..(w * h) as usize].iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => {
            buf[..(w * h * 2) as usize].chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect()
        }
        other => anyhow::bail!("{}: colour type {other:?}", path.display()),
    };
    Ok((w, h, rgba))
}

/// Two pictures of one size as one PNG: `left` and `right` each at half size, side by side, a thin gap between.
pub fn side_by_side(left: &Path, right: &Path, out: &Path) -> anyhow::Result<()> {
    let (lw, lh, l) = read_rgba(left)?;
    let (rw, rh, r) = read_rgba(right)?;
    anyhow::ensure!((lw, lh) == (rw, rh), "the pictures differ in size");
    let (hw, hh) = ((lw / 2).max(1), (lh / 2).max(1));
    const GAP: u32 = 4;
    let ow = hw * 2 + GAP;
    let mut o = vec![0u8; (ow * hh * 4) as usize];
    for (k, src) in [&l, &r].into_iter().enumerate() {
        let x0 = k as u32 * (hw + GAP);
        for y in 0..hh {
            for x in 0..hw {
                // A 2 x 2 average.
                let mut sum = [0u32; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (sx, sy) = ((x * 2 + dx).min(lw - 1), (y * 2 + dy).min(lh - 1));
                    let i = ((sy * lw + sx) * 4) as usize;
                    for c in 0..4 {
                        sum[c] += src[i + c] as u32;
                    }
                }
                let o_i = ((y * ow + x0 + x) * 4) as usize;
                for c in 0..3 {
                    o[o_i + c] = (sum[c] / 4) as u8;
                }
                o[o_i + 3] = 255;
            }
        }
    }
    // The gap: the Timeless dark.
    for y in 0..hh {
        for x in hw..hw + GAP {
            let i = ((y * ow + x) * 4) as usize;
            o[i..i + 4].copy_from_slice(&[17, 20, 29, 255]);
        }
    }
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), ow, hh);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header()?.write_image_data(&o)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_spots_are_five_in_west_ronfaure() {
        let s = default_spots();
        assert_eq!(s.len(), 5);
        assert!(s.iter().all(|s| s.zone == 100 && s.above_ground));
        assert_eq!(
            s.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
            ["Castle gate", "The road", "The pond", "The forest", "The cliffs"]
        );
        // Each looks somewhere other than where it stands
        assert!(s.iter().all(|s| Vec3::from(s.eye).distance(Vec3::from(s.look)) > 10.0));
    }

    /// Needs the game (FFXI_CONFIG): each West Ronfaure view stands over the ground, a person's height or more up,
    /// and nothing of the ground is in front of it on the way to its look point.
    #[test]
    #[ignore]
    fn default_spots_see_west_ronfaure() {
        let cfg = crate::config::Config::load();
        let dir = cfg.ffxi_dir();
        let dll = std::fs::read(crate::dat::ffximain(&dir)).unwrap();
        let index = crate::dat::DatIndex::open_stock(&dir).unwrap();
        let keys = crate::dat::zone::Keys::from_ffximain(&dll).unwrap();
        let scene = crate::dat::zone::load_scene(&keys, &index.read(crate::dat::zone::file_id(100)).unwrap()).unwrap();
        let g = super::super::super::ground::Ground::build(&scene);
        let top = |x: f32, z: f32| g.highest_between(x, z, -100_000.0, 100_000.0);
        let mut bad = Vec::new();
        for s in default_spots() {
            let (eye, look) = on_ground(&g, &s).unwrap_or_else(|| panic!("{}: no ground", s.name));
            let under = top(eye.x, eye.z).unwrap();
            assert!(under - eye.y >= 1.5, "{}: eye {:.1} over ground {under:.1}", s.name, eye.y);
            let mut hidden = 0;
            for k in 1..40 {
                let p = eye.lerp(look, k as f32 / 40.0);
                // y down: ground above the line (smaller y) by more than a step hides the look point
                if let Some(y) = top(p.x, p.z).filter(|y| *y < p.y - 0.5) {
                    hidden += 1;
                    println!("  {} hidden at {p:?} by {y:.1}", s.name);
                }
            }
            println!("{}: eye {eye:?} look {look:?} hidden {hidden}/39", s.name);
            if hidden > 2 {
                bad.push(s.name);
            }
        }
        assert!(bad.is_empty(), "the ground hides {bad:?}");
    }

    #[test]
    fn spots_round_trip_through_json() {
        let s = default_spots();
        let back: Vec<Spot> = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(s, back);
        // An older file without above_ground reads as the zone's own heights
        let old: Spot = serde_json::from_str(r#"{"name":"x","zone":100,"eye":[1,2,3],"look":[4,5,6]}"#).unwrap();
        assert!(!old.above_ground);
    }

    #[test]
    fn readings_as_csv() {
        let r = Reading {
            at: "2026-12-14 13.00.00".into(),
            spot: "Castle gate, north".into(),
            hour: "Dawn".into(),
            hd: true,
            fps: 98.04,
            ms: 10.2,
            cpu_ms: 4.567,
        };
        assert_eq!(r.csv(), "2026-12-14 13.00.00,Castle gate  north,Dawn,HD,98.0,10.20,4.57");
        assert_eq!(CSV_HEADER.split(',').count(), r.csv().split(',').count());
    }

    #[test]
    fn hours_are_the_four_lights() {
        assert_eq!(HOURS.map(|h| h.0), ["Dawn", "Noon", "Dusk", "Night"]);
        assert!(HOURS.iter().all(|h| h.1 < 1440));
    }

    /// Two 4 x 2 pictures make one 2 x 2 + gap + 2 x 1 picture: each halved, retail's on the left.
    #[test]
    fn pictures_side_by_side() {
        let dir = std::env::temp_dir().join(format!("hdlab-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let write = |name: &str, c: [u8; 3]| {
            let p = dir.join(name);
            let mut e = png::Encoder::new(std::fs::File::create(&p).unwrap(), 4, 2);
            e.set_color(png::ColorType::Rgb);
            e.set_depth(png::BitDepth::Eight);
            e.write_header().unwrap().write_image_data(&c.repeat(8)).unwrap();
            p
        };
        let (l, r) = (write("l.png", [200, 10, 10]), write("r.png", [10, 200, 10]));
        let out = dir.join("out.png");
        side_by_side(&l, &r, &out).unwrap();
        let (w, h, px) = read_rgba(&out).unwrap();
        assert_eq!((w, h), (2 + 4 + 2, 1));
        assert_eq!(&px[0..4], &[200, 10, 10, 255]);
        assert_eq!(&px[(6 * 4)..(6 * 4 + 4)], &[10, 200, 10, 255]);
        assert_eq!(&px[(2 * 4)..(2 * 4 + 4)], &[17, 20, 29, 255]);
        // Different sizes are refused
        let a = dir.join("a.png");
        let mut e = png::Encoder::new(std::fs::File::create(&a).unwrap(), 2, 2);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&[0; 12]).unwrap();
        assert!(side_by_side(&a, &l, &dir.join("o.png")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
