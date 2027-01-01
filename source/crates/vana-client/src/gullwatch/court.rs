//! Sunfall Chimes and Lily Skip. The game uses the actual court, casting
//! spot and instrument. Practice is local. Private party games use paired results.
use super::{
    festivals::{ARC, BELL, CAST, LILY, REEDS},
    mesh::game,
    render::Camera,
};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    #[default]
    Bell,
    Skip,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    #[default]
    Choose,
    Ready,
    Aim,
    Travel,
    Score,
    End,
}
#[derive(Default, Clone, Copy)]
pub struct Match {
    pub event: Event,
    pub step: Step,
    pub pair: bool,
    pub turn: usize,
    pub theta: f32,
    pub speed: f32,
    pub elapsed: f32,
    pub aim: f32,
    pub power: f32,
    pub mark: u16,
    pub scores: [u16; 2],
    pub improved: bool,
}
impl Match {
    pub fn player(&self) -> usize {
        if self.pair { self.turn % 2 } else { 0 }
    }
    pub fn round(&self) -> usize {
        self.turn / if self.pair { 2 } else { 1 }
    }
    pub fn name(&self) -> &'static str {
        if self.event == Event::Bell {
            "Sunfall Chimes"
        } else {
            "Lily Skip"
        }
    }
    pub fn goal(&self) -> Vec3 {
        if self.event == Event::Bell {
            let (a, _) = ARC[self.round()];
            BELL + vec3(0.25, 1.93 * a.cos(), 1.93 * a.sin())
        } else {
            let (x, z) = REEDS[self.round()];
            LILY + vec3(x, 0.1, z)
        }
    }
    pub fn round_start(&mut self) {
        self.step = Step::Aim;
        self.elapsed = 0.;
        self.mark = 0;
        self.aim = 0.;
        self.power = 0.;
        self.theta = ARC[self.round()].0 - 2.491;
        self.speed = [1.31, 1.69, 2.117][self.round()];
    }
    pub fn landing(&self) -> Vec3 {
        let reach = 2.28 + 6.68 * self.power;
        vec3(
            CAST.x + reach * self.aim.cos(),
            LILY.y + 0.045,
            CAST.z - reach * self.aim.sin(),
        )
    }
    pub fn pebble(&self) -> Vec3 {
        if self.step == Step::Travel {
            let u = (self.elapsed / 1.08).min(1.);
            let z = 1. - (1. - u).powf(1.24);
            let f = (z * 3.).fract();
            let rise = f * (1. - f) * 2.44 * (1. - 0.68 * z);
            CAST.lerp(self.landing(), z) + Vec3::Y * (rise + 0.081)
        } else {
            self.landing()
        }
    }
    // Invert the same eased trajectory used by pebble() so a skip, the
    // release of the spray and its sound all meet at the water surface.
    pub fn impact(&self, i: usize) -> Option<(Vec3, f32)> {
        if self.event != Event::Skip || !matches!(self.step, Step::Travel | Step::Score) {
            return None;
        }
        let z = (i + 1) as f32 / 3.;
        let moment = 1.08 * (1. - (1. - z).powf(1. / 1.24));
        let elapsed = self.elapsed + if self.step == Step::Score { 1.19 } else { 0. };
        (elapsed >= moment).then(|| (CAST.lerp(self.landing(), z), elapsed - moment))
    }
    fn score(&self) -> u16 {
        if self.event == Event::Bell {
            let (goal, half) = ARC[self.round()];
            let delta = ((self.theta - goal + PI).rem_euclid(TAU) - PI).abs();
            if delta <= half * 0.23 {
                100
            } else if delta <= half {
                75
            } else if delta <= half * 1.98 {
                25
            } else {
                0
            }
        } else {
            let miss = self.landing().distance(self.goal());
            if miss <= 0.316 {
                100
            } else if miss <= 0.951 {
                75
            } else if miss < 1.47 {
                25
            } else {
                0
            }
        }
    }
    pub fn camera(&self) -> Camera {
        let (eye, target, fov) = if self.event == Event::Bell {
            (BELL + vec3(6.23, 0.08, 0.), BELL, 54f32)
        } else {
            // Include the full landing ring at both limits of a long 4:3 cast.
            (CAST + vec3(-2.47, 5.13, 0.), LILY - Vec3::X * 1.31, 59f32)
        };
        Camera {
            eye: game(eye),
            target: game(target),
            up: Vec3::NEG_Y,
            fov_y: fov.to_radians(),
        }
    }
    fn advance(&mut self, dt: f32) {
        self.elapsed += dt;
        if self.step == Step::Aim {
            self.theta = (self.theta + dt * self.speed).rem_euclid(TAU);
            self.power = 0.5 - 0.5 * (self.elapsed * 1.65).cos();
        }
        if self.step == Step::Travel && self.elapsed >= 1.19 {
            self.elapsed = 0.;
            self.step = Step::Score;
        }
    }
}

use std::time::{Duration, Instant};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(crate) struct Court {
    game: Option<Session>,
    outgoing: Option<String>,
}

struct Session {
    play: Match,
    duet: Option<Duet>,
    started: Instant,
    pressed: Instant,
    last: Instant,
    best: [u16; 2],
    records: PathBuf,
    unsaved: bool,
}

fn near(event: Event, zone: u16, pos: Vec3) -> bool {
    let keeper = match event {
        Event::Bell => vec3(-46.81, -2., -28.61),
        Event::Skip => vec3(43.29, -1.035, -27.06),
    };
    zone == super::online::CITY && pos.distance_squared(keeper) <= 7.5 * 7.5
}

fn read_records(path: &Path) -> io::Result<[u16; 2]> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_file() && m.len() <= 64 => {}
        Ok(_) => return Err(io::Error::other("unexpected score file")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok([0; 2]),
        Err(e) => return Err(e),
    }
    let scores: [u16; 2] = serde_json::from_slice(&fs::read(path)?).map_err(io::Error::other)?;
    if scores.iter().any(|n| *n > 300 || *n % 25 != 0) {
        return Err(io::Error::other("invalid practice score"));
    }
    Ok(scores)
}

// No score is sent to the server. A pair shares a controller for this
// particular mode, so neither player can replace the character's solo best.
fn save_record(path: &Path, event: Event, score: u16) -> io::Result<[u16; 2]> {
    let pending = path.with_extension("saving");
    let mut file = fs::File::create_new(&pending)?;
    let result = (move || -> io::Result<[u16; 2]> {
        let mut a = read_records(path)?;
        a[event as usize] = a[event as usize].max(score);
        serde_json::to_writer(&mut file, &a).map_err(io::Error::other)?;
        file.flush()?;
        file.sync_all()?;
        Ok(a)
    })()
    .and_then(|a| fs::rename(&pending, path).map(|_| a));
    if result.is_err() {
        // Only this call can own the file just created with create_new.
        let _ = fs::remove_file(pending);
    }
    result
}

impl Court {
    pub(crate) fn active(&self) -> bool {
        self.game.is_some()
    }

    pub(crate) fn clear(&mut self) {
        if let Some(g) = self.game.take() {
            if let Some(d) = g.duet {
                if g.play.step != Step::End {
                    self.outgoing = Some(format!("!avduet {}.0.0.0", d.tag));
                }
            }
        }
    }

    pub(crate) fn open(&mut self, text: &str, zone: u16, pos: Vec3, id: u32) {
        let event = match text {
            "AVP|1|C" => Event::Bell,
            "AVP|1|L" => Event::Skip,
            _ => return,
        };
        if self.active() || id == 0 || !near(event, zone, pos) {
            return;
        }
        let now = Instant::now();
        let config = crate::config::config_path();
        let profile = config.file_stem().unwrap_or_default().to_string_lossy();
        let records = config.with_file_name(format!("{profile}-aevora-games-{id}.json"));
        let best = read_records(&records);
        self.game = Some(Session {
            duet: None,
            play: Match {
                event,
                ..Default::default()
            },
            started: now,
            last: now,
            pressed: now,
            unsaved: best.is_err(),
            best: best.unwrap_or_default(),
            records,
        });
    }

    pub(crate) fn camera(&self) -> Option<Camera> {
        self.game.as_ref().map(|g| g.play.camera())
    }

    pub(crate) fn update(&mut self, zone: u16, pos: Vec3, allowed: bool) {
        let Some(g) = &mut self.game else {
            return;
        };
        if !allowed
            || !near(g.play.event, zone, pos)
            || g.started.elapsed() > Duration::from_secs(900)
        {
            self.clear();
            return;
        }
        let tick = Instant::now();
        let delta = tick.saturating_duration_since(g.last).as_secs_f32();
        g.last = tick;
        // Large stalls and a window switch mustn't consume a player's turn.
        if delta < 0.25 {
            g.play.advance(delta);
        }
    }

    pub(crate) fn input(&mut self, events: &[egui::Event]) {
        use egui::Key::*;
        for event in events {
            let egui::Event::Key { key, pressed: true, repeat, .. } = *event else {
                continue;
            };
            // Holding a direction can steer. Holding Confirm must never
            // start a second turn or replay the round.
            if repeat && !matches!(key, ArrowLeft | ArrowRight | ArrowUp | ArrowDown) {
                continue;
            }
            self.key(key);
            if !self.active() {
                break;
            }
        }
    }

    fn key(&mut self, key: egui::Key) {
        use egui::Key::*;
        if key == Escape {
            self.clear();
            return;
        }
        let Some(g) = &mut self.game else {
            return;
        };
        let m = &mut g.play;
        if matches!(key, ArrowLeft | ArrowRight | ArrowDown | ArrowUp) {
            if m.step == Step::Choose {
                m.pair = matches!(key, ArrowRight | ArrowDown);
            } else if m.step == Step::Aim
                && m.event == Event::Skip
                && matches!(key, ArrowLeft | ArrowRight)
            {
                let d = if key == ArrowRight { 0.065 } else { -0.065 };
                m.aim = (m.aim + d).clamp(-0.846, 0.846);
            }
            return;
        }
        if !matches!(key, Enter | Space) || g.pressed.elapsed().as_millis() < 175 {
            return;
        }
        if let Some(d) = &g.duet {
            if m.step == Step::End {
                self.clear();
                return;
            }
            if d.pending {
                return;
            }
        }
        g.pressed = Instant::now();
        match m.step {
            Step::Choose | Step::Ready => m.round_start(),
            Step::Aim => {
                if let Some(d) = &mut g.duet {
                    self.outgoing = Some(d.cast(m));
                    m.mark = 0;
                } else {
                    m.mark = m.score();
                    let who = m.player();
                    m.scores[who] += m.mark;
                }
                m.step = if m.event == Event::Skip {
                    Step::Travel
                } else {
                    Step::Score
                };
                m.elapsed = 0.;
            }
            Step::Travel => {}
            Step::Score => {
                if m.turn + 1 == if m.pair { 6 } else { 3 } {
                    m.step = Step::End;
                    if g.duet.is_none() && !m.pair && m.scores[0] > g.best[m.event as usize] {
                        match save_record(&g.records, m.event, m.scores[0]) {
                            Ok(best) => {
                                g.best = best;
                                g.unsaved = false;
                                m.improved = best[m.event as usize] == m.scores[0];
                            }
                            Err(_) => g.unsaved = true,
                        }
                    }
                } else {
                    m.turn += 1;
                    m.step = Step::Ready;
                    m.elapsed = 0.;
                    m.theta = 0.;
                }
            }
            Step::End => {
                *m = Match {
                    event: m.event,
                    pair: m.pair,
                    ..Default::default()
                }
            }
        }
    }

    pub(crate) fn paint(&mut self, ctx: &egui::Context) {
        let Some(g) = &self.game else {
            return;
        };
        let m = &g.play;
        use egui::{Align2, Color32 as C, FontId, Rect, Stroke, Vec2, pos2, vec2};
        let p = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("aevora.site"),
        ));
        let scr = ctx.content_rect();
        let k = (scr.width() / 980.)
            .min(scr.height() / 670.)
            .clamp(0.67, 1.25);
        let navy = C::from_rgba_unmultiplied(8, 21, 35, 237);
        let gold = C::from_rgb(240, 202, 138);
        let sea = C::from_rgb(131, 224, 246);
        let ink = C::from_rgb(242, 246, 254);
        let edge = C::from_rgb(112, 112, 109);
        let text = |at, align, s: &str, px: f32, c| {
            p.text(at, align, s, FontId::proportional(px * k), c);
        };
        let panel = |r: Rect| {
            p.rect_filled(r.expand(1.), 4., edge);
            p.rect_filled(r, 4., navy);
            p.line_segment(
                [r.left_top() + vec2(12., 0.), r.right_top() - vec2(12., 0.)],
                Stroke::new(1.4, gold),
            );
        };
        let top = pos2(scr.center().x, scr.top() + 53. * k);
        panel(Rect::from_center_size(top, vec2(362., 64.) * k));
        text(
            top - vec2(0., 14.) * k,
            Align2::CENTER_CENTER,
            m.name(),
            19.,
            gold,
        );
        let score_line = if let Some(d) = &g.duet {
            format!(
                "You  {}      Round {} / 3      {}  {}",
                m.scores[0],
                m.round() + 1,
                d.partner,
                m.scores[1]
            )
        } else if m.pair {
            format!(
                "First   {}        Round {} / 3        Second   {}",
                m.scores[0],
                m.round() + 1,
                m.scores[1]
            )
        } else {
            let record = if g.unsaved {
                "unavailable".to_owned()
            } else {
                g.best[m.event as usize].to_string()
            };
            format!(
                "Round {} / 3        Score   {}        Best   {}",
                m.round() + 1,
                m.scores[0],
                record
            )
        };
        text(
            top + vec2(0., 12.) * k,
            Align2::CENTER_CENTER,
            &score_line,
            14.,
            ink,
        );
        let centre = pos2(scr.center().x, scr.top() + scr.height() * 0.738);
        let bell = m.event == Event::Bell;
        let seat = if m.player() == 0 {
            "First player"
        } else {
            "Second player"
        };
        let (lead, hint) = match m.step {
            Step::Choose => (
                if m.pair {
                    "Two players   /   Pass the controller"
                } else {
                    "Solo   /   Three rounds"
                }
                .to_string(),
                "Left or right to choose    ·    Confirm to begin",
            ),
            Step::Ready => (
                if m.pair {
                    format!("{seat}   ·   Round {}", m.round() + 1)
                } else {
                    format!("Round {}", m.round() + 1)
                },
                "Confirm when ready",
            ),
            Step::Aim => (
                if bell {
                    "Stop the hand in the gold arc"
                } else {
                    "Aim for the bright lily"
                }
                .to_string(),
                if bell {
                    "Confirm to strike the bell"
                } else {
                    "Left or right to aim    ·    Confirm to cast"
                },
            ),
            Step::Travel => ("Watch the last skip".into(), ""),
            Step::Score if g.duet.is_some() => {
                let d = g.duet.as_ref().unwrap();
                if d.pending {
                    (
                        format!("Waiting for {}", d.partner),
                        "Both turns are revealed together",
                    )
                } else {
                    (
                        format!("You  +{}      {}  +{}", m.mark, d.partner, d.last),
                        "Confirm to continue",
                    )
                }
            }
            Step::Score => (
                match m.mark {
                    100 => "Right on the mark   +100",
                    75 => "Well placed   +75",
                    25 => "Just at the edge   +25",
                    _ => "A little wide",
                }
                .to_string(),
                "Confirm to continue",
            ),
            Step::End => {
                let line = if let Some(d) = &g.duet {
                    match m.scores[0].cmp(&m.scores[1]) {
                        std::cmp::Ordering::Greater => "You win".to_owned(),
                        std::cmp::Ordering::Less => format!("{} wins", d.partner),
                        std::cmp::Ordering::Equal => "A draw".to_owned(),
                    }
                } else if m.pair {
                    match m.scores[0].cmp(&m.scores[1]) {
                        std::cmp::Ordering::Greater => "First player wins",
                        std::cmp::Ordering::Less => "Second player wins",
                        _ => "A draw",
                    }
                    .to_owned()
                } else if g.unsaved {
                    format!("{} points   ·   Record unavailable", m.scores[0])
                } else if m.improved {
                    format!("New personal best   ·   {} points", m.scores[0])
                } else {
                    format!("{} of 300 points", m.scores[0])
                };
                (
                    line,
                    if g.duet.is_some() {
                        "Confirm to leave"
                    } else {
                        "Confirm to play again"
                    },
                )
            }
        };
        let base = Rect::from_center_size(centre, vec2(412., 70.) * k);
        panel(base);
        text(
            centre - vec2(0., 15.) * k,
            Align2::CENTER_CENTER,
            &lead,
            18.,
            ink,
        );
        text(
            centre + vec2(0., 12.) * k,
            Align2::CENTER_CENTER,
            hint,
            14.,
            sea,
        );
        let exit = Rect::from_center_size(base.right_top() + vec2(-60., -16.) * k, vec2(120., 26.) * k);
        let (hover, clicked) = ctx.input(|i| {
            let over = i.pointer.interact_pos().is_some_and(|pos| exit.contains(pos));
            (over, over && i.pointer.primary_clicked())
        });
        if clicked {
            self.clear();
            return;
        }
        p.rect_filled(exit, 3., navy);
        text(
            exit.center(),
            Align2::CENTER_CENTER,
            "Leave  ·  Esc / Back",
            12.,
            if hover { gold } else { ink },
        );
        if m.step != Step::Aim {
            return;
        }
        let mid = centre - vec2(0., 56.) * k;
        if bell {
            let (a, width) = ARC[m.round()];
            // This second dial is a high-contrast timing aid for small screens.
            let delta = ((m.theta - a + PI).rem_euclid(TAU) - PI).clamp(-1.25, 1.25);
            p.rect_filled(Rect::from_center_size(mid, vec2(252., 13.) * k), 5., navy);
            p.rect_filled(
                Rect::from_center_size(mid, vec2(width * 192., 7.) * k),
                2.,
                gold,
            );
            p.rect_filled(
                Rect::from_center_size(mid, vec2(width * 44., 7.) * k),
                2.,
                ink,
            );
            p.circle_filled(mid + Vec2::X * delta * 96. * k, k * 5., sea);
        } else {
            // Project a ring through the very same camera as the pond.
            // This keeps the predicted splash visible over reeds and lilies.
            let vp = m.camera().view_proj(scr.width() / scr.height());
            let splash = m.landing();
            let project = |point| {
                let ndc = vp.project_point3(game(point));
                scr.center() + vec2(ndc.x * scr.width(), -ndc.y * scr.height()) * 0.5
            };
            let point = project(splash);
            let rim: Vec<_> = (0..40).map(|i| {
                let angle = TAU * i as f32 / 40.;
                project(splash + vec3(angle.cos(), 0., angle.sin()) * 0.235)
            }).collect();
            p.add(egui::Shape::closed_line(rim.clone(), Stroke::new(4.5 * k, navy)));
            p.add(egui::Shape::closed_line(rim, Stroke::new(2.1 * k, ink)));
            p.circle_filled(point, 4.3 * k, navy);
            p.circle_filled(point, 2.7 * k, gold);
            let x = mid - vec2(121., 0.) * k;
            p.rect_filled(Rect::from_center_size(mid, vec2(262., 16.) * k), 4., navy);
            p.line_segment([x, x + vec2(242., 0.) * k], Stroke::new(3. * k, edge));
            let target = m.goal() - CAST;
            let aim = -target.z.atan2(target.x);
            let reach = ((target.x.hypot(target.z) - 2.28) / 6.68).clamp(0., 1.);
            p.line_segment(
                [
                    x + vec2(reach * 242. - 7., 0.) * k,
                    x + vec2(reach * 242. + 7., 0.) * k,
                ],
                Stroke::new(6. * k, gold),
            );
            p.circle_filled(x + vec2(242. * m.power, 0.) * k, 5. * k, sea);
            let here = mid - vec2(0., 24.) * k;
            p.rect_filled(Rect::from_center_size(here, vec2(118., 20.) * k), 3., navy);
            let tip = if m.aim > aim + 0.05 {
                "Aim left"
            } else if m.aim < aim - 0.05 {
                "Aim right"
            } else {
                "On course"
            };
            text(here, Align2::CENTER_CENTER, tip, 13., gold);
        }
    }
    pub(crate) fn stage(&self, slots: &mut [f32]) {
        let Some(session) = &self.game else {
            return;
        };
        let m = &session.play;
        let court = m.event == Event::Bell;
        if court {
            slots[137] = m.theta;
        }
        // A short ripple of reflected light runs over the instrument on a good strike.
        if court && m.step == Step::Score && m.mark >= 75 {
            slots[188] = m.elapsed + 0.0001;
            slots[189] = m.round() as f32;
            slots[190] = m.mark as f32 / 100.;
        }
        {
            if matches!(m.step, Step::Aim | Step::Score | Step::Travel | Step::Ready) {
                slots[138] = if court { 1. } else { 2. };
                slots[139] = m.round() as f32;
            }
            slots[140..143].copy_from_slice(&game(m.pebble() - CAST).to_array());
            slots[143] = if m.step == Step::Travel { 1. } else { 0. };
            for (i, start) in [180, 184, 144].into_iter().enumerate() {
                if let Some((point, age)) = m.impact(i) {
                    slots[start..start + 4]
                        .copy_from_slice(&game(point).extend(age + 0.001).to_array());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn close_up_routes_direction_confirm_and_escape_without_world_hud() {
        use egui::Key::*;
        let key = |key, pressed, repeat| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat,
            modifiers: Default::default(),
        };
        for (site, pos) in [
            ("AVP|1|L", vec3(41.783, -1., -26.988)),
            ("AVP|1|C", vec3(-46.81, -2., -28.61)),
        ] {
            let mut c = Court::default();
            c.open(site, 301, pos, 1);
            c.input(&[key(Escape, true, false)]);
            assert!(!c.active());
            c.open(site, 301, pos, 1);
            c.game.as_mut().unwrap().pressed = Instant::now() - Duration::from_secs(1);
            c.input(&[key(ArrowRight, true, false), key(Enter, false, false), key(Enter, true, true)]);
            assert!(c.game.as_ref().unwrap().play.pair);
            assert_eq!(c.game.as_ref().unwrap().play.step, Step::Choose);
            c.input(&[key(ArrowLeft, true, false), key(Enter, true, false)]);
            assert!(!c.game.as_ref().unwrap().play.pair);
            assert_eq!(c.game.as_ref().unwrap().play.step, Step::Aim);
            c.input(&[key(Escape, true, false), key(Enter, true, false)]);
            assert!(c.camera().is_none() && c.next_command().is_none());
        }
    }

    #[test]
    fn physical_targets_are_reachable_in_three_rounds() {
        let mut m = Match::default();
        for (round, (centre, width)) in ARC.iter().copied().enumerate() {
            m.turn = round;
            m.event = Event::Bell;
            m.round_start();
            assert_eq!(m.score(), 0);
            m.theta = centre;
            assert_eq!(m.score(), 100);
            m.theta = centre - width * 0.75;
            assert_eq!(m.score(), 75);
            m.theta = centre + width * 1.4;
            assert_eq!(m.score(), 25);
            m.event = Event::Skip;
            let target = m.goal() - CAST;
            m.power = (target.x.hypot(target.z) - 2.28) / 6.68;
            m.aim = -target.z.atan2(target.x);
            assert!((0.0..=1.0).contains(&m.power) && m.aim.abs() <= 0.846);
            assert_eq!(m.score(), 100);
        }
    }
    #[test]
    fn invalid_invitations_and_leaving_never_hold_the_camera() {
        let mut c = Court::default();
        let p = vec3(-46.81, -2., -28.61);
        for (text, z, at) in [
            ("AVP|1|C", 300, p),
            ("AVP|1|C", 301, Vec3::ZERO),
            ("AVP|1|L", 301, p),
            ("AVP|1|C|x", 301, p),
        ] {
            c.open(text, z, at, 1);
            assert!(c.camera().is_none());
        }
        assert!(near(Event::Bell, 301, p));
        assert!(!near(Event::Bell, 301, p + Vec3::X * 8.0));
        assert!(near(Event::Skip, 301, vec3(43.29, -1.035, -27.06)));
    }
    #[test]
    fn shared_controller_has_separate_turns_and_does_not_persist() {
        let now = Instant::now() - Duration::from_secs(4);
        let mut c = Court {
            outgoing: None,
            game: Some(Session {
                duet: None,
                play: Match {
                    pair: true,
                    ..Default::default()
                },
                started: now,
                pressed: now,
                last: now,
                best: [250, 125],
                records: PathBuf::new(),
                unsaved: false,
            }),
        };
        let next = |c: &mut Court| {
            c.game.as_mut().unwrap().pressed = now;
            c.key(egui::Key::Enter);
        };
        for i in 0..6 {
            next(&mut c);
            let m = &mut c.game.as_mut().unwrap().play;
            assert_eq!(m.step, Step::Aim);
            assert_eq!(m.player(), i % 2);
            assert_eq!(m.round(), i / 2);
            if m.player() == 0 {
                m.theta = ARC[m.round()].0;
            }
            next(&mut c);
            c.key(egui::Key::Enter);
            assert_eq!(c.game.as_ref().unwrap().play.step, Step::Score);
            next(&mut c);
        }
        let g = c.game.as_ref().unwrap();
        assert_eq!(g.play.step, Step::End);
        assert_eq!(g.play.scores, [300, 0]);
        assert_eq!(g.best, [250, 125]);
        assert!(!g.unsaved);
        next(&mut c);
        assert_eq!(c.game.as_ref().unwrap().play.scores, [0, 0]);
        c.key(egui::Key::Escape);
        assert!(!c.active());
    }
}

// A duet is unranked. Keep the other player's name only while playing.
// Never reveal a round early or use either score as a personal record.
struct Duet {
    tag: u32,
    partner: String,
    pending: bool,
    last: u16,
}

impl Duet {
    fn cast(&mut self, m: &Match) -> String {
        let (a, b) = match m.event {
            Event::Bell => ((m.theta.rem_euclid(TAU) * 10_000.).round() as u32, 0),
            Event::Skip => (
                ((m.aim + 0.846) * 10_000.).round() as u32,
                (m.power * 10_000.).round() as u32,
            ),
        };
        self.pending = true;
        format!("!avduet {}.{}.{}.{}", self.tag, m.round() + 1, a, b)
    }
}

impl Court {
    pub(crate) fn next_command(&mut self) -> Option<String> {
        self.outgoing.take()
    }

    pub(crate) fn message(&mut self, text: &str, zone: u16, pos: Vec3, player: u32) {
        if text.len() > 72 || zone != super::online::CITY || player == 0 {
            return;
        }
        let Some(payload) = text.strip_prefix("AVD|1|") else {
            return;
        };
        let fields: Vec<_> = payload.split('|').collect();
        let Some(tag) = fields
            .get(1)
            .and_then(|t| t.parse::<u32>().ok())
            .filter(|t| (1..=1_000_000_000).contains(t))
        else {
            return;
        };
        match fields.as_slice() {
            ["S", _, code, name]
                if !self.active()
                    && (1..=15).contains(&name.len())
                    && name.bytes().all(|c| c.is_ascii_alphabetic()) =>
            {
                let event = match *code {
                    "C" => Event::Bell,
                    "L" => Event::Skip,
                    _ => return,
                };
                if !near(event, zone, pos) {
                    return;
                }
                let now = Instant::now();
                self.game = Some(Session {
                    play: Match {
                        event,
                        step: Step::Ready,
                        ..Default::default()
                    },
                    duet: Some(Duet {
                        tag,
                        partner: name.to_string(),
                        pending: false,
                        last: 0,
                    }),
                    started: now,
                    last: now,
                    pressed: now,
                    best: [0; 2],
                    records: PathBuf::new(),
                    unsaved: false,
                });
            }
            ["R", _, r, first, second] => {
                let Some(g) = self.game.as_mut() else { return };
                let Some(d) = g.duet.as_mut() else { return };
                let m = &mut g.play;
                let mark = |s: &str| {
                    s.parse::<u16>()
                        .ok()
                        .filter(|n| matches!(*n, 0 | 25 | 75 | 100))
                };
                let (Some(ours), Some(theirs)) = (mark(first), mark(second)) else {
                    return;
                };
                if tag != d.tag
                    || !d.pending
                    || r.parse::<usize>() != Ok(m.round() + 1)
                    || !matches!(m.step, Step::Travel | Step::Score)
                {
                    return;
                }
                m.scores[0] += ours;
                m.scores[1] += theirs;
                m.mark = ours;
                d.last = theirs;
                d.pending = false;
                g.pressed = Instant::now();
            }
            ["X", _] => {
                if self
                    .game
                    .as_ref()
                    .and_then(|g| g.duet.as_ref())
                    .is_some_and(|d| d.tag == tag)
                {
                    self.outgoing = None;
                    self.game = None;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod paired_tests {
    use super::*;
    fn press(c: &mut Court) {
        c.game.as_mut().unwrap().pressed = Instant::now() - Duration::from_secs(1);
        c.key(egui::Key::Enter);
    }
    #[test]
    fn paired_scores_only_advance_once_and_never_save() {
        let mut c = Court::default();
        let at = vec3(-46.81, -2., -28.61);
        let start = "AVD|1|S|72|C|Beryl";
        for r in [
            "AVD|1|S|0|C|Beryl",
            "AVD|1|S|72|C|..",
            "AVD|1|S|72|L|Beryl",
            "AVD|2|S|72|C|Beryl",
        ] {
            c.message(r, 301, at, 6);
            assert!(!c.active());
        }
        c.message(start, 301, at, 6);
        for round in 1..=3 {
            press(&mut c);
            press(&mut c);
            let cmd = c.next_command().unwrap();
            assert!(cmd.starts_with(&format!("!avduet 72.{round}.")));
            assert_eq!(c.next_command(), None);
            let result = format!("AVD|1|R|72|{round}|100|25");
            press(&mut c);
            c.message(&format!("AVD|1|R|72|{round}|101|25"), 301, at, 6);
            c.message("AVD|1|X|73", 301, at, 6);
            assert!(c.game.as_ref().unwrap().duet.as_ref().unwrap().pending);
            c.message(&result, 301, at, 6);
            c.message(&result, 301, at, 6);
            assert_eq!(
                c.game.as_ref().unwrap().play.scores,
                [100 * round, 25 * round]
            );
            press(&mut c);
        }
        let g = c.game.as_ref().unwrap();
        assert_eq!(g.play.step, Step::End);
        assert_eq!(g.best, [0, 0]);
        assert!(!g.unsaved);
        press(&mut c);
        assert!(!c.active());
        assert_eq!(c.next_command(), None);
        c.message(start, 301, at, 6);
        c.key(egui::Key::Escape);
        assert!(!c.active());
        assert_eq!(c.next_command().as_deref(), Some("!avduet 72.0.0.0"));
    }
}
