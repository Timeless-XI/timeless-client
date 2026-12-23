//! Timeless XI: the Welcome Back card and the Alpha Tester window's data (owner 2026-12-12: "remove the clutter from
//! chat and make that entire update come as its own HUD card the player can dismiss"). The server's welcome module
//! sends what happened while the player was away, the ah_sold module the Auction House sales, and alpha_tools the
//! tester window's state, all on hidden SYSTEM_3 lines kept out of the log:
//!   WB1|B|kind|away|name|alpha    a card starts: kind first / back / quick / again (!welcome); away in seconds;
//!                                 alpha 1 while the Alpha Tester window is on
//!   WB1|S|label|cmd               a row: its label and its command or place (may be empty)
//!   WB1|T|text                    the row's text (more T lines continue it)
//!   WB1|E                         the card ends
//!   WBA|H|count|total             Auction House sales while away (at zone-in): how many, the gil in all
//!   WBA|L|what|price|buyer        one sale
//!   WBA|M|more                    how many more were left out
//!   TT1|on|unstuck|bugs           the Alpha Tester window: seconds until !unstuck is ready, open bug reports
//!   TT1|show|unstuck|bugs         the same, and show the window again (!tester)
//! The server message (servmes.rs) joins the card as its banner in the Modern and Timeless interfaces, once each time
//! its text changes. In the Classic interface the card's lines print to chat as they used to.
//! Drawn by modern/tlwelcome.rs.

use std::time::{Duration, Instant};

use super::super::World;

pub const CARD: &str = "WB1|";
pub const SALES: &str = "WBA|";
pub const TESTER: &str = "TT1|";
/// The line kind the server's SYSTEM_3 lines arrive as.
pub const KIND: u8 = 29;

/// How long sales (or a new server message) wait for the login card before showing on a card of their own.
const WAIT: Duration = Duration::from_secs(9);
/// The tester window's full brightness after login or the pointer leaving it, before it dims.
pub const AWAKE: Duration = Duration::from_secs(15);
/// The tester window's brightness while dimmed (the chat window's idle look).
pub const DIM: f32 = 0.32;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub label: String,
    pub cmd: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sale {
    pub what: String,
    pub price: String,
    pub buyer: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sales {
    pub count: u32,
    pub total: String,
    pub list: Vec<Sale>,
    pub more: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    /// first, back, quick, again; "sales" for sales alone; "notice" for the server message alone.
    pub kind: String,
    pub away: u32,
    pub name: String,
    pub alpha: bool,
    pub rows: Vec<Row>,
    pub sales: Option<Sales>,
    /// The server message's lines, when new to this character.
    pub banner: Vec<String>,
}

impl Card {
    /// The card's title.
    pub fn title(&self) -> String {
        match self.kind.as_str() {
            "first" => format!("Welcome to Timeless XI, {}", self.name),
            "again" => "Here's where things stand".into(),
            "sales" => "While you were away".into(),
            "notice" => "Welcome back".into(),
            _ if self.name.is_empty() => "Welcome back".into(),
            _ => format!("Welcome back, {}", self.name),
        }
    }

    /// The line under the title ("You were away 1 day 6 hours."), if any.
    pub fn subtitle(&self) -> Option<String> {
        match self.kind.as_str() {
            "back" => Some(format!("You were away {}. Here's what happened.", duration(self.away))),
            "first" if self.alpha => Some("Closed Alpha".into()),
            _ => None,
        }
    }

    /// Nothing to show at all.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.sales.is_none() && self.banner.is_empty() && self.kind != "first"
    }

    /// The card as chat lines (the Classic interface), as the server printed them before.
    pub fn chat_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(s) = &self.sales {
            out.push(format!("While you were away, {} of your Auction House listings sold ({} gil in all):", s.count, s.total));
            for x in &s.list {
                out.push(format!("  {} for {} gil to {}.", x.what, x.price, x.buyer));
            }
            if s.more > 0 {
                out.push(format!("  ... and {} more.", s.more));
            }
        }
        match self.kind.as_str() {
            "back" => out.push(format!("Welcome back, {}! You were away {}.", self.name, duration(self.away))),
            "quick" => out.push(format!("Welcome back, {}!", self.name)),
            "first" => out.push(format!("Welcome, {}!", self.name)),
            "again" => out.push(format!("Here's where things stand, {}:", self.name)),
            _ => {}
        }
        if matches!(self.kind.as_str(), "back" | "first" | "again" | "quick") && self.rows.is_empty() {
            out.push("  All quiet. Nothing is waiting for you.".into());
        }
        for r in &self.rows {
            let cmd = if r.cmd.is_empty() { String::new() } else { format!(" ({})", r.cmd) };
            out.push(format!("  - {}: {}{}", r.label, r.text, cmd));
        }
        out
    }
}

/// "1 day 6 hours", "42 minutes" (as the server's welcome module says it).
pub fn duration(seconds: u32) -> String {
    let (d, h, m) = (seconds / 86400, seconds % 86400 / 3600, seconds % 3600 / 60);
    let unit = |n: u32, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    if d > 0 {
        if h > 0 { format!("{} {}", unit(d, "day"), unit(h, "hour")) } else { unit(d, "day") }
    } else if h > 0 {
        if m > 0 { format!("{} {}", unit(h, "hour"), unit(m, "minute")) } else { unit(h, "hour") }
    } else {
        unit(m.max(1), "minute")
    }
}

#[derive(Default)]
pub struct Tester {
    /// The server has the window on (alpha_tools sent its line).
    pub on: bool,
    /// Hide: gone until this character logs in again (the world is made anew at each login).
    pub hidden: bool,
    /// Folded to its pill.
    pub folded: bool,
    /// When !unstuck is ready again; the player's open bug reports.
    pub unstuck_ready: Option<Instant>,
    /// Valid only for an explicit click on this character's tester panel.
    pub confirm_home_until: Option<Instant>,
    pub bugs: u32,
    /// When the window was last woken (shown, hovered, used); it dims AWAKE after.
    pub woke: Option<Instant>,
    /// Where it was drawn last frame (the pointer over it wakes it).
    pub rect: Option<egui::Rect>,
}

impl Tester {
    /// The window's brightness now.
    pub fn alpha(&self, now: Instant) -> f32 {
        match self.woke {
            Some(t) if now.duration_since(t) < AWAKE => 1.0,
            _ => DIM,
        }
    }

    /// !unstuck's note: "Ready", or "4:12" until it is.
    pub fn unstuck_note(&self, now: Instant) -> Option<String> {
        let left = self.unstuck_ready.map_or(0, |t| {
            let d = t.saturating_duration_since(now);
            d.as_secs() + u64::from(d.subsec_nanos() != 0)
        });
        (left > 0).then(|| format!("{}:{:02}", left / 60, left % 60))
    }
}

#[derive(Default)]
pub struct Welcome {
    /// The card showing (None: dismissed or none yet).
    pub card: Option<Card>,
    building: Option<Card>,
    /// Sales or a new server message waiting for the login card (since when).
    waiting: Option<(Card, Instant)>,
    pub tester: Tester,
}

/// The fields after a mark and its kind ("S|label|cmd" -> ["label", "cmd"]).
fn fields(rest: &str) -> Vec<&str> {
    rest.split('|').collect()
}

impl Welcome {
    /// A line from the server (the mark at its start). Returns the card's chat lines when one finished and the
    /// interface is Classic (`classic`): the caller prints them.
    pub fn line(&mut self, text: &str, classic: bool, now: Instant) -> Vec<String> {
        if let Some(rest) = text.strip_prefix(CARD) {
            let f = fields(rest);
            match f.first().copied() {
                Some("B") => {
                    let mut c = Card {
                        kind: f.get(1).unwrap_or(&"back").to_string(),
                        away: f.get(2).and_then(|v| v.parse().ok()).unwrap_or(0),
                        name: f.get(3).unwrap_or(&"").to_string(),
                        alpha: f.get(4) == Some(&"1"),
                        ..Default::default()
                    };
                    // Sales or a server message that came first join it.
                    if let Some((w, _)) = self.waiting.take() {
                        c.sales = w.sales;
                        c.banner = w.banner;
                    }
                    self.building = Some(c);
                }
                Some("S") => {
                    if let Some(c) = self.building.as_mut() {
                        c.rows.push(Row {
                            label: f.get(1).unwrap_or(&"").to_string(),
                            cmd: f.get(2).unwrap_or(&"").to_string(),
                            text: String::new(),
                        });
                    }
                }
                Some("T") => {
                    if let Some(r) = self.building.as_mut().and_then(|c| c.rows.last_mut()) {
                        let piece = f[1..].join("|");
                        if !r.text.is_empty() {
                            r.text.push(' ');
                        }
                        r.text.push_str(&piece);
                    }
                }
                Some("E") => {
                    if let Some(c) = self.building.take() {
                        return self.show(c, classic);
                    }
                }
                _ => {}
            }
        } else if let Some(rest) = text.strip_prefix(SALES) {
            let f = fields(rest);
            let sales = self.sales_target(now);
            match f.first().copied() {
                Some("H") => {
                    *sales = Sales {
                        count: f.get(1).and_then(|v| v.parse().ok()).unwrap_or(0),
                        total: f.get(2).unwrap_or(&"0").to_string(),
                        ..Default::default()
                    }
                }
                Some("L") => sales.list.push(Sale {
                    what: f.get(1).unwrap_or(&"").to_string(),
                    price: f.get(2).unwrap_or(&"").to_string(),
                    buyer: f.get(3).unwrap_or(&"").to_string(),
                }),
                Some("M") => sales.more = f.get(1).and_then(|v| v.parse().ok()).unwrap_or(0),
                _ => {}
            }
        } else if let Some(rest) = text.strip_prefix(TESTER) {
            let f = fields(rest);
            let t = &mut self.tester;
            let first = !t.on;
            t.on = true;
            let secs: u64 = f.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
            t.unstuck_ready = (secs > 0).then(|| now + Duration::from_secs(secs));
            t.bugs = f.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
            if f.first() == Some(&"show") {
                t.hidden = false;
                t.folded = false;
            }
            if first || f.first() == Some(&"show") {
                t.woke = Some(now);
            }
        }
        Vec::new()
    }

    /// The sales being read: the card building or showing, else the waiting card (made now).
    fn sales_target(&mut self, now: Instant) -> &mut Sales {
        if self.building.is_some() {
            return self.building.as_mut().unwrap().sales.get_or_insert_with(Sales::default);
        }
        if self.card.is_some() {
            return self.card.as_mut().unwrap().sales.get_or_insert_with(Sales::default);
        }
        let (c, _) = self.waiting.get_or_insert_with(|| (Card { kind: "sales".into(), ..Default::default() }, now));
        c.sales.get_or_insert_with(Sales::default)
    }

    /// The server message's lines, new to this character: they ride the next card.
    pub fn banner(&mut self, lines: Vec<String>, now: Instant) {
        if let Some(c) = self.card.as_mut().or(self.building.as_mut()) {
            c.banner = lines;
            return;
        }
        let (c, _) = self.waiting.get_or_insert_with(|| (Card { kind: "notice".into(), ..Default::default() }, now));
        c.banner = lines;
    }

    fn show(&mut self, c: Card, classic: bool) -> Vec<String> {
        if classic {
            return c.chat_lines();
        }
        if !c.is_empty() {
            self.card = Some(c);
        }
        Vec::new()
    }

    /// Each frame: sales or a server message that waited long enough for a login card get one of their own.
    pub fn tick(&mut self, classic: bool, now: Instant) -> Vec<String> {
        if self.building.is_none() && self.waiting.as_ref().is_some_and(|(_, at)| now.duration_since(*at) >= WAIT) {
            let (c, _) = self.waiting.take().unwrap();
            return self.show(c, classic);
        }
        Vec::new()
    }

    pub fn dismiss(&mut self) {
        self.card = None;
    }
}

/// A SYSTEM_3 line for us: read it, print what Classic needs.
pub fn line(w: &mut World, text: &str) {
    let classic = !w.modern;
    if text.starts_with("WB1|B|first|") {w.tour.pending=true;}
    let out = w.welcome.line(text, classic, Instant::now());
    print(w, out);
}

/// Each frame.
pub fn tick(w: &mut World) {
    let classic = !w.modern;
    let out = w.welcome.tick(classic, Instant::now());
    print(w, out);
}

/// Lines into chat in the server message's colour (mode 200), as the server's system lines read.
pub fn print(w: &mut World, lines: Vec<String>) {
    if lines.is_empty() {
        return;
    }
    let Some(bt) = w.battle.clone() else { return };
    let colour = bt.colour_in(200, &w.game);
    for l in lines {
        w.chat.push_colour(l, colour);
    }
}

/// Is this a line of ours?
pub fn ours(text: &str) -> bool {
    text.starts_with(CARD) || text.starts_with(SALES) || text.starts_with(TESTER)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(w: &mut Welcome, lines: &[&str], classic: bool, now: Instant) -> Vec<String> {
        lines.iter().flat_map(|l| w.line(l, classic, now)).collect()
    }

    #[test]
    fn the_card_reads_the_server_lines() {
        let now = Instant::now();
        let mut w = Welcome::default();
        let out = feed(
            &mut w,
            &[
                "WBA|H|3|48,200",
                "WBA|L|Mythril Sword|32,000|Raven",
                "WBA|L|stack of 12 Cotton Cloth|9,600|Lenon",
                "WBA|M|1",
                "WB1|B|back|108000|Koru|1",
                "WB1|S|Errands|",
                "WB1|T|Brokk is back from an errand",
                "WB1|T|with their finds.",
                "WB1|S|Garden|!garden pots",
                "WB1|T|2 ready to harvest.",
                "WB1|E",
            ],
            false,
            now,
        );
        assert!(out.is_empty());
        let c = w.card.clone().unwrap();
        assert_eq!(c.title(), "Welcome back, Koru");
        assert_eq!(c.subtitle().unwrap(), "You were away 1 day 6 hours. Here's what happened.");
        assert!(c.alpha);
        assert_eq!(c.rows.len(), 2);
        assert_eq!(c.rows[0].text, "Brokk is back from an errand with their finds.");
        assert_eq!((c.rows[1].label.as_str(), c.rows[1].cmd.as_str()), ("Garden", "!garden pots"));
        let s = c.sales.unwrap();
        assert_eq!((s.count, s.total.as_str(), s.list.len(), s.more), (3, "48,200", 2, 1));
        assert_eq!(s.list[1].what, "stack of 12 Cotton Cloth");
        w.dismiss();
        assert!(w.card.is_none());
    }

    #[test]
    fn classic_prints_the_lines_instead() {
        let now = Instant::now();
        let mut w = Welcome::default();
        let out = feed(&mut w, &["WB1|B|back|3600|Koru|0", "WB1|S|Garden|!garden pots", "WB1|T|2 ready to harvest.", "WB1|E"], true, now);
        assert!(w.card.is_none());
        assert_eq!(out, vec!["Welcome back, Koru! You were away 1 hour.", "  - Garden: 2 ready to harvest. (!garden pots)"]);
    }

    #[test]
    fn sales_alone_wait_then_show() {
        let now = Instant::now();
        let mut w = Welcome::default();
        feed(&mut w, &["WBA|H|1|1,200,000", "WBA|L|Kraken Club|1,200,000|Lenon"], false, now);
        assert!(w.card.is_none());
        assert!(w.tick(false, now + Duration::from_secs(2)).is_empty());
        assert!(w.card.is_none());
        w.tick(false, now + WAIT);
        let c = w.card.clone().unwrap();
        assert_eq!(c.kind, "sales");
        assert_eq!(c.title(), "While you were away");
        assert_eq!(c.sales.unwrap().list[0].what, "Kraken Club");
    }

    #[test]
    fn a_quiet_card_isnt_shown_but_a_first_one_is() {
        let now = Instant::now();
        let mut w = Welcome::default();
        feed(&mut w, &["WB1|B|quick|60|Koru|0", "WB1|E"], false, now);
        assert!(w.card.is_none());
        feed(&mut w, &["WB1|B|first|0|Koru|1", "WB1|E"], false, now);
        let c = w.card.clone().unwrap();
        assert_eq!(c.title(), "Welcome to Timeless XI, Koru");
        assert_eq!(c.subtitle().as_deref(), Some("Closed Alpha"));
    }

    #[test]
    fn the_banner_rides_the_next_card() {
        let now = Instant::now();
        let mut w = Welcome::default();
        w.banner(vec!["Thank you for testing with us.".into()], now);
        feed(&mut w, &["WB1|B|back|7200|Koru|1", "WB1|E"], false, now);
        assert_eq!(w.card.as_ref().unwrap().banner, vec!["Thank you for testing with us."]);
    }

    #[test]
    fn the_tester_window_follows_its_line() {
        let now = Instant::now();
        let mut w = Welcome::default();
        feed(&mut w, &["TT1|on|0|2"], false, now);
        let t = &w.tester;
        assert!(t.on && !t.hidden && t.bugs == 2);
        assert_eq!(t.alpha(now), 1.0);
        assert_eq!(t.alpha(now + AWAKE), DIM);
        assert_eq!(t.unstuck_note(now), None);
        w.tester.hidden = true;
        w.tester.folded = true;
        feed(&mut w, &["TT1|on|252|3"], false, now);
        assert!(w.tester.hidden, "an update doesn't bring it back");
        assert_eq!(w.tester.unstuck_note(now).as_deref(), Some("4:12"));
        feed(&mut w, &["TT1|show|0|3"], false, now);
        assert!(!w.tester.hidden && !w.tester.folded, "!tester brings it back, open");
    }

    #[test]
    fn durations_read_like_the_server() {
        assert_eq!(duration(108000), "1 day 6 hours");
        assert_eq!(duration(86400), "1 day");
        assert_eq!(duration(3660), "1 hour 1 minute");
        assert_eq!(duration(30), "1 minute");
        assert_eq!(duration(42 * 60), "42 minutes");
    }
}
