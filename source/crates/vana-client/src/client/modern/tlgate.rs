//! Timeless XI: the title's update gate (client/timeless/manifest.rs). While the client manifest is read (at most
//! manifest::CHECK_SECS) a small card says so; a client older than the manifest's `required` gets the Update Required
//! card in place of the login and the character menu, with Update Now (the signed release, then a restart) and Exit
//! Game. Nothing else on the title answers until it has updated.
//!
//! Timeless XI (pinned game files): an install whose game files aren't on the manifest's `game_version` gets the same
//! card for them, with the same Update Now (client/timeless/pinned.rs), then a restart. A client that has just
//! updated itself goes straight on to the game files, so one click at the title does both.

use super::super::timeless::manifest::{self, Manifest, Server, Verdict};
use super::super::timeless::pinned;
use std::cell::RefCell;
use std::path::PathBuf;
use super::tlsetup::{
    ALERT, FOCUS, Look, MUTED, SILVER, TEXT, body, button, bytes, card, font, para, sand_bar, serif, spaced,
};
use egui::{Context, Id, Order, Rect, pos2, vec2};
use std::sync::{Arc, Mutex};
use std::time::Instant;

enum Job {
    Running(u64, u64),
    Done,
    Failed(String),
}

/// What the app does after a frame of the gate.
#[derive(PartialEq, Debug)]
pub enum GateOut {
    None,
    Exit,
    /// The new client is in place: start it and close this one.
    Restart,
}

pub struct Gate {
    verdict: manifest::Shared,
    started: Instant,
    job: Option<Arc<Mutex<Job>>>,
    /// The manifest's server, handed to the app once.
    server_given: bool,
    /// The folder holding `FINAL FANTASY XI` (None: no game files to keep on the pinned version).
    game_dir: Option<PathBuf>,
    /// The game files' update, once started.
    game_job: Option<Arc<Mutex<pinned::Job>>>,
    /// (version, whether this install needs bringing to it), read once per version.
    game_cache: RefCell<Option<(String, bool)>>,
    /// The game files' update was started by itself (after a client update) once already.
    auto_tried: bool,
    /// modern-shot's sample: the game files' card without an install.
    mock_game: Option<(String, String)>,
}

impl Gate {
    /// Starts reading the manifest.
    pub fn new(game_dir: PathBuf, early: Option<manifest::Shared>) -> Self {
        Self {
            verdict: early.unwrap_or_else(manifest::start),
            started: Instant::now(),
            job: None,
            server_given: false,
            game_dir: Some(game_dir),
            game_job: None,
            game_cache: RefCell::new(None),
            auto_tried: false,
            mock_game: None,
        }
    }

    /// No gate (test drives, the setup).
    pub fn off() -> Self {
        Self {
            verdict: Arc::new(Mutex::new(Verdict::Clear(None))),
            started: Instant::now(),
            job: None,
            server_given: true,
            game_dir: None,
            game_job: None,
            game_cache: RefCell::new(None),
            auto_tried: false,
            mock_game: None,
        }
    }

    fn manifest(&self) -> Option<Manifest> {
        match &*self.verdict.lock().unwrap() {
            Verdict::Required(m) => Some(m.clone()),
            Verdict::Clear(m) => m.clone(),
            Verdict::Checking => None,
        }
    }

    /// The manifest's Timeless XI server, the first frame it is known (the app points its config at it).
    pub fn take_server(&mut self) -> Option<Server> {
        if self.server_given {
            return None;
        }
        let checking = matches!(*self.verdict.lock().unwrap(), Verdict::Checking);
        if checking {
            return None;
        }
        self.server_given = true;
        self.manifest().and_then(|m| m.server)
    }

    fn checking(&self) -> bool {
        matches!(*self.verdict.lock().unwrap(), Verdict::Checking)
            && self.started.elapsed().as_secs_f32() < manifest::CHECK_SECS
    }

    fn required(&self) -> Option<Manifest> {
        match &*self.verdict.lock().unwrap() {
            Verdict::Required(m) => Some(m.clone()),
            _ => None,
        }
    }

    /// The game files' pinned version and where they come from, when this install isn't on it (or its update is
    /// running: the card stays up until the restart).
    fn game(&self) -> Option<(String, String)> {
        if let Some(g) = &self.mock_game {
            return Some(g.clone());
        }
        let m = self.manifest()?;
        let v = m.game_version.trim().to_string();
        let dir = self.game_dir.as_ref()?;
        if v.is_empty() {
            return None;
        }
        let base = pinned::base(&m.game_url);
        if self.game_job.is_some() {
            return Some((v, base));
        }
        let mut c = self.game_cache.borrow_mut();
        if c.as_ref().map(|x| x.0.as_str()) != Some(v.as_str()) {
            let needed = pinned::needed(dir, &v);
            if needed {
                log::info!("timeless: game files not on {v} yet ({}); held at the update card", pinned::stamped(dir).unwrap_or_else(|| "no stamp".into()));
            }
            *c = Some((v.clone(), needed));
        }
        c.as_ref().is_some_and(|x| x.1).then_some((v, base))
    }

    /// The title is held: the manifest still being read, or an update required (the client's or the game files').
    pub fn holds(&self) -> bool {
        self.checking() || self.required().is_some() || self.game().is_some()
    }

    fn update(&mut self, m: &Manifest) {
        let job = Arc::new(Mutex::new(Job::Running(0, 0)));
        self.job = Some(job.clone());
        let r = super::super::updater::release_for(&m.target());
        std::thread::spawn(move || {
            let j = job.clone();
            let out = super::super::updater::install_release(&r, &move |d, t| *j.lock().unwrap() = Job::Running(d, t));
            *job.lock().unwrap() = match out {
                Ok(()) => {
                    log::info!("timeless: updated to {}", r.tag);
                    Job::Done
                }
                Err(e) => {
                    log::warn!("timeless: update to {}: {e:#}", r.tag);
                    Job::Failed(format!("{e:#}"))
                }
            };
        });
    }

    /// A frame of the gate over the title (call only while `holds`).
    pub fn ui(&mut self, ctx: &Context) -> GateOut {
        let screen = ctx.content_rect();
        let t = ctx.input(|i| i.time);
        let mut out = GateOut::None;
        let game = self.game();
        if self.required().is_none()
            && let Some((version, base)) = game.clone()
        {
            return self.game_ui(ctx, &version, &base);
        }
        let Some(m) = self.required() else {
            // Still reading the manifest: a quiet card where the login goes.
            let r = Rect::from_center_size(
                pos2(screen.center().x, screen.min.y + screen.height() * 0.72),
                vec2(360.0, 86.0),
            );
            egui::Area::new(Id::unique("tl gate checking")).order(Order::Foreground).fixed_pos(r.min).show(ctx, |ui| {
                ui.set_min_size(r.size());
                let p = ui.painter();
                card(p, r);
                spaced(
                    p,
                    pos2(r.center().x, r.min.y + 20.0),
                    "CHECKING FOR UPDATES",
                    font(ctx, body(12.5)),
                    SILVER,
                    2.5,
                    true,
                );
                sand_bar(
                    p,
                    Rect::from_min_size(pos2(r.min.x + 40.0, r.min.y + 52.0), vec2(r.width() - 80.0, 8.0)),
                    None,
                    t,
                );
            });
            ctx.request_repaint();
            return out;
        };
        let w = (screen.width() * 0.46).clamp(460.0, 620.0);
        let r = Rect::from_center_size(pos2(screen.center().x, screen.min.y + screen.height() * 0.72), vec2(w, 272.0));
        let job = self.job.as_ref().map(|j| match &*j.lock().unwrap() {
            Job::Running(d, t) => Job::Running(*d, *t),
            Job::Done => Job::Done,
            Job::Failed(e) => Job::Failed(e.clone()),
        });
        let mut start = false;
        egui::Area::new(Id::unique("tl gate")).order(Order::Foreground).fixed_pos(r.min).show(ctx, |ui| {
            ui.set_min_size(r.size());
            card(ui.painter(), r);
            let inner = r.shrink2(vec2(34.0, 26.0));
            let target = m.target();
            let p = ui.painter();
            spaced(p, pos2(inner.center().x, inner.min.y), &format!("NEW VERSION  ·  {}", manifest::shown(&target).to_uppercase()), font(ctx, body(11.5)), FOCUS, 3.0, true);
            let title = match &job {
                Some(Job::Done) => "Updated",
                Some(Job::Running(..)) => "Updating Timeless XI",
                _ => "An update is required",
            };
            p.text(pos2(inner.center().x, inner.min.y + 22.0), egui::Align2::CENTER_TOP, title, font(ctx, serif(31.0)), SILVER);
            super::borders::fade_rule(p, inner.min.x, inner.max.x, inner.min.y + 72.0, super::tlsetup::PEWTER.gamma_multiply(0.7));
            let body_y = inner.min.y + 86.0;
            match &job {
                Some(Job::Running(d, total)) => {
                    let line = if *total > 0 { format!("Downloading  ·  {} of {}", bytes(*d), bytes(*total)) } else { "Downloading…".into() };
                    p.text(pos2(inner.min.x, body_y), egui::Align2::LEFT_TOP, line, font(ctx, body(14.5)), TEXT);
                    sand_bar(p, Rect::from_min_size(pos2(inner.min.x, body_y + 30.0), vec2(inner.width(), 12.0)), (*total > 0).then(|| *d as f32 / *total as f32), t);
                    ctx.request_repaint();
                }
                Some(Job::Done) => {
                    para(p, pos2(inner.min.x, body_y), "The update is in place. Timeless XI is restarting now.", font(ctx, body(15.0)), TEXT, inner.width());
                    out = GateOut::Restart;
                }
                Some(Job::Failed(e)) => {
                    let h = para(p, pos2(inner.min.x, body_y), "The update didn't finish. Check your internet connection, then choose Try Again.", font(ctx, body(15.0)), TEXT, inner.width());
                    para(p, pos2(inner.min.x, body_y + h + 6.0), e, font(ctx, body(12.5)), ALERT, inner.width());
                }
                None => {
                    let text = if m.message.trim().is_empty() {
                        "A new version of Timeless XI is out, and you'll need it to play. Updating takes a moment, and \
                         your settings and hotbars stay just as they are."
                    } else {
                        m.message.trim()
                    };
                    let h = para(p, pos2(inner.min.x, body_y), text, font(ctx, body(15.0)), TEXT, inner.width());
                    let mut line = format!("This computer has {}.", manifest::shown(manifest::current()));
                    if let Some((v, _)) = &game {
                        line.push_str(&format!(" Your game files go to version {v} right after."));
                    }
                    para(p, pos2(inner.min.x, body_y + h + 6.0), &line, font(ctx, body(12.5)), MUTED, inner.width());
                }
            }
            let running = matches!(job, Some(Job::Running(..)) | Some(Job::Done));
            let (bh, bw) = (38.0, 180.0);
            let y = inner.max.y - bh;
            let upd = egui::Rect::from_min_size(pos2(inner.max.x - bw, y), vec2(bw, bh));
            let exit = egui::Rect::from_min_size(pos2(inner.max.x - bw - 14.0 - 150.0, y), vec2(150.0, bh));
            let label = if matches!(job, Some(Job::Failed(_))) { "Try Again" } else { "Update Now" };
            let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
            if button(ui, upd, "gate update", label, Look::Primary, !running) || (enter && !running) {
                start = true;
            }
            if button(ui, exit, "gate exit", "Exit Game", Look::Secondary, !running) {
                out = GateOut::Exit;
            }
        });
        if start {
            self.update(&m);
        }
        out
    }
}

impl Gate {
    fn start_game(&mut self, version: &str, base: &str) {
        let Some(dir) = self.game_dir.clone() else { return };
        log::info!("timeless: bringing the game files to {version} from {base}");
        self.game_job = Some(pinned::start(dir, version.to_string(), base.to_string(), false));
    }

    /// The card for the game files: what's out of date, then the check and the downloads, then the restart.
    fn game_ui(&mut self, ctx: &Context, version: &str, base: &str) -> GateOut {
        // Just updated itself (the player's click at the old client's card): straight on with the game files.
        if self.game_job.is_none() && !self.auto_tried && super::super::updater::just_updated() {
            self.auto_tried = true;
            self.start_game(version, base);
        }
        let screen = ctx.content_rect();
        let t = ctx.input(|i| i.time);
        let mut out = GateOut::None;
        let w = (screen.width() * 0.46).clamp(460.0, 620.0);
        let r = Rect::from_center_size(pos2(screen.center().x, screen.min.y + screen.height() * 0.72), vec2(w, 272.0));
        let job = self.game_job.as_ref().map(|j| j.lock().unwrap().clone());
        let have = self.game_dir.as_ref().and_then(|d| crate::patch::applied_version_cached(&d.join("FINAL FANTASY XI")));
        let mut start = false;
        egui::Area::new(Id::unique("tl gate game")).order(Order::Foreground).fixed_pos(r.min).show(ctx, |ui| {
            ui.set_min_size(r.size());
            card(ui.painter(), r);
            let inner = r.shrink2(vec2(34.0, 26.0));
            let p = ui.painter();
            spaced(p, pos2(inner.center().x, inner.min.y), &format!("GAME FILES  ·  VERSION {version}"), font(ctx, body(11.5)), FOCUS, 3.0, true);
            let title = match &job {
                Some(pinned::Job::Done(_)) => "Updated",
                Some(pinned::Job::Running(..)) => "Updating your game files",
                _ => "An update is required",
            };
            p.text(pos2(inner.center().x, inner.min.y + 22.0), egui::Align2::CENTER_TOP, title, font(ctx, serif(31.0)), SILVER);
            super::borders::fade_rule(p, inner.min.x, inner.max.x, inner.min.y + 72.0, super::tlsetup::PEWTER.gamma_multiply(0.7));
            let body_y = inner.min.y + 86.0;
            match &job {
                Some(pinned::Job::Running(what, d, total)) => {
                    p.text(pos2(inner.min.x, body_y), egui::Align2::LEFT_TOP, what, font(ctx, body(14.5)), TEXT);
                    sand_bar(p, Rect::from_min_size(pos2(inner.min.x, body_y + 30.0), vec2(inner.width(), 12.0)), (*total > 0).then(|| *d as f32 / *total as f32), t);
                    if *total > 0 && what.starts_with("Downloading") {
                        p.text(pos2(inner.min.x, body_y + 52.0), egui::Align2::LEFT_TOP, format!("{} of {}", bytes(*d), bytes(*total)), font(ctx, body(12.5)), MUTED);
                    }
                    ctx.request_repaint();
                }
                Some(pinned::Job::Done(r)) => {
                    let got = if r.fetched == 0 {
                        "Nothing needed downloading.".to_string()
                    } else {
                        format!("{} files downloaded ({}).", super::super::updater::thousands(r.fetched as u64), bytes(r.bytes))
                    };
                    para(p, pos2(inner.min.x, body_y), &format!("Your game files are on version {version}. {got} Timeless XI is restarting now."), font(ctx, body(15.0)), TEXT, inner.width());
                    out = GateOut::Restart;
                }
                Some(pinned::Job::Failed(e)) => {
                    let h = para(p, pos2(inner.min.x, body_y), "The update didn't finish. Check your internet connection, then choose Try Again: it picks up where it stopped.", font(ctx, body(15.0)), TEXT, inner.width());
                    para(p, pos2(inner.min.x, body_y + h + 6.0), e, font(ctx, body(12.5)), ALERT, inner.width());
                }
                None => {
                    let h = para(
                        p,
                        pos2(inner.min.x, body_y),
                        "Every Timeless XI player now plays on the same version of the game files. This checks yours \
                         and downloads only what's needed. The first time can take a few minutes; your settings, \
                         hotbars and characters stay just as they are.",
                        font(ctx, body(15.0)),
                        TEXT,
                        inner.width(),
                    );
                    if let Some(have) = &have {
                        p.text(pos2(inner.min.x, body_y + h + 6.0), egui::Align2::LEFT_TOP, format!("This computer has game version {have}."), font(ctx, body(12.5)), MUTED);
                    }
                }
            }
            let running = matches!(job, Some(pinned::Job::Running(..)) | Some(pinned::Job::Done(_)));
            let (bh, bw) = (38.0, 180.0);
            let y = inner.max.y - bh;
            let upd = egui::Rect::from_min_size(pos2(inner.max.x - bw, y), vec2(bw, bh));
            let exit = egui::Rect::from_min_size(pos2(inner.max.x - bw - 14.0 - 150.0, y), vec2(150.0, bh));
            let label = if matches!(job, Some(pinned::Job::Failed(_))) { "Try Again" } else { "Update Now" };
            let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
            if button(ui, upd, "gate game update", label, Look::Primary, !running) || (enter && !running) {
                start = true;
            }
            if button(ui, exit, "gate game exit", "Exit Game", Look::Secondary, !running) {
                out = GateOut::Exit;
            }
        });
        if start {
            self.start_game(version, base);
        }
        out
    }
}

/// `modern-shot --setup gate|gate-updating|gate-checking|gate-game|gate-game-updating`: the gate with a sample manifest.
pub fn mock(what: &str) -> Gate {
    let mock_game = what.starts_with("gate-game").then(|| ("30261204_0".to_string(), pinned::DEFAULT_BASE.to_string()));
    let game_job = (what == "gate-game-updating")
        .then(|| Arc::new(Mutex::new(pinned::Job::Running("Downloading game files  ·  1,204 of 3,880".into(), 412_000_000, 1_310_000_000))));
    let m = Manifest {
        format: 1,
        latest: "1.0.15-timeless.1".into(),
        required: "1.0.15-timeless.1".into(),
        ..Default::default()
    };
    let v = if what == "gate-checking" {
        Verdict::Checking
    } else if mock_game.is_some() {
        Verdict::Clear(Some(m))
    } else {
        Verdict::Required(m)
    };
    let job = (what == "gate-updating").then(|| Arc::new(Mutex::new(Job::Running(31_400_000, 73_000_000))));
    Gate {
        verdict: Arc::new(Mutex::new(v)),
        started: Instant::now(),
        job,
        server_given: true,
        game_dir: None,
        game_job,
        game_cache: RefCell::new(None),
        auto_tried: true,
        mock_game,
    }
}
