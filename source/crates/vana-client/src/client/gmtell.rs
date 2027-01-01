//! GM prompts: s2c 0x017 kind 0x0c (FUN_100a40a0) queues a question with its answers; the frame step (FUN_100a3d00)
//! opens "menu    gmtell" on the first and answers it with a tell to its sender (group 9 0x84..0x86, FUN_100e3570).
//! LSB's custom menus (!menu, !quest, !mission, !afkcheck) come this way from "_CUSTOM_MENU".

use super::World;
use crate::client::net::NetCommand;

pub const WINDOW: &str = "menu    gmtell";
/// The queue's slots (DAT_10485a78, 0x140 bytes each); an open prompt keeps its slot.
const SLOTS: usize = 4;
/// FUN_100a3f10 reads at most 8 answers (ids 1..8).
const ANSWERS: usize = 8;
/// Rows the window shows (children 1..3).
const ROWS: usize = 3;

#[derive(Default)]
pub struct GmTell {
    /// Waiting prompts: the sender and the text.
    queue: std::collections::VecDeque<(String, String)>,
    pub open: Option<Prompt>,
    sand: Option<SandClock>,
}

#[derive(Clone, Copy)]
struct SandClock {
    phase: u8,
    zone: u16,
    id: u32,
    deadline: std::time::Instant,
}

impl GmTell {
    fn clear_sand_prompt(&mut self) {
        if self.sand_open() { self.open = None; }
        self.queue.retain(|(from, text)| !words(text).first().is_some_and(|title| sand_offer(from,title)));
    }

    pub(super) fn sand_open(&self) -> bool {
        self.open.as_ref().is_some_and(|p| sand_offer(&p.from,&p.question))
    }

    // S | phase (0 clear, 1 offer, 2 departure, 3 visit) | zone | token | seconds.
    // Never extend an offer when a player reopens the same choice.
    pub(super) fn update_sand(&mut self, zone:u16, fields:&[&str]) {
        let ["S", phase, area, token, seconds] = fields else {return};
        let (Ok(phase),Ok(area),Ok(id),Ok(left))=(phase.parse::<u8>(),area.parse::<u16>(),token.parse::<u32>(),seconds.parse::<u64>()) else {return};
        if area!=zone || phase>3 || left>86400 {return;}
        if phase==0 {
            if self.sand.is_some_and(|c| c.id==id || id==0) {
                self.clear_sand_prompt();
                self.sand=None;
            }
            return;
        }
        let mut deadline=std::time::Instant::now()+std::time::Duration::from_secs(left);
        if let Some(old)=self.sand {
            if phase==1 && old.phase==1 && old.zone==zone && old.id==id {
                deadline=deadline.min(old.deadline);
            } else if old.phase==1 {
                self.clear_sand_prompt();
            }
        }
        self.sand=Some(SandClock{phase,zone,id,deadline});
    }

    pub(super) fn sand_label(&self, zone:u16)->Option<(u8,String)> {
        let c=self.sand.filter(|c|c.zone==zone)?;
        let secs=c.deadline.saturating_duration_since(std::time::Instant::now()).as_millis().div_ceil(1000);
        if secs==0 {return None;}
        let title=match c.phase {1=>"Expires",2=>"Departure in",_=>"Time Remaining"};
        Some((c.phase,format!("{title}  {:02}:{:02}",secs/60,secs%60)))
    }
}

pub struct Prompt {
    from: String,
    pub question: String,
    pub options: Vec<String>,
    pub cursor: usize,
    pub scroll: usize,
    // Absolute chat index. Later party messages must not inherit the cue.
    pub page_line: Option<usize>,
    // Do not take the killing blow's held confirm as consent to travel.
    confirm_after: Option<std::time::Instant>,
}

pub fn open(w: &World) -> bool {
    w.gmtell.open.is_some()
}

pub(super) fn reading(w: &World) -> bool {
    w.gmtell.open.as_ref().is_some_and(|p| {
        p.page_line.is_some()
            || (p.from == "_CUSTOM_MENU"
                && matches!(p.question.as_str(), "A letter from the Observatory" | "Oriel, Keeper of the Glass"))
    })
}

fn is_page(from: &str, question: &str, options: &[String]) -> bool {
    // New story pages identify themselves. Accept the original titles during a rolling update.
    from == "_CUSTOM_MENU"
        && matches!(options, [next, leave] if next == "Continue" && leave == "Another time")
        && (question.starts_with("Aevora / ")
            || matches!(question, "The hourglass seal" | "Oriel, Keeper of the Glass" | "The last ferry"
                | "Maera of Lantern Quay" | "Lantern Quay"))
}

pub(super) fn page_line(w: &World) -> Option<usize> {
    w.gmtell.open.as_ref()?.page_line
}

#[cfg(test)]
#[test]
fn aevora_only_hides_paging_controls() {
    let page = ["Continue".to_owned(), "Another time".to_owned()];
    for title in [
        "The hourglass seal", "Oriel, Keeper of the Glass", "The last ferry",
        "Maera of Lantern Quay", "Lantern Quay", "Aevora / Another story",
    ] {
        assert!(is_page("_CUSTOM_MENU", title, &page));
        assert!(!is_page("GM", title, &page));
        assert!(!is_page("_CUSTOM_MENU", title, &["Stay".into(), "Another time".into()]));
    }
    assert!(!is_page("_CUSTOM_MENU", "Other", &page));
    assert!(!is_page("_CUSTOM_MENU", "Lantern Quay", &["Continue".into(), "Travel".into()]));
    assert!(!is_page("_CUSTOM_MENU", "Aevora / Choice", &["Continue".into(), "Another time".into(), "Stay".into()]));
}

fn sand_offer(from: &str, title: &str) -> bool {
    from == "_CUSTOM_MENU"
        && matches!(title, "Grain of Eternal Sand" | "Vial of Eternal Sand" | "Hourglass of Eternal Sand")
}

fn already_open(g: &GmTell, from: &str, text: &str) -> bool {
    if from != "_CUSTOM_MENU" {
        return false;
    }
    let fields = words(text);
    let Some(title) = fields.first() else { return false };
    sand_offer(from, title)
        && (g.open.as_ref().is_some_and(|p| p.from == from && &p.question == title && p.options == fields[1..])
            || g.queue.iter().any(|(sender, queued)| sender == from && queued == text))
}

/// FUN_100a40a0: refused in an event (0x82) or with every slot taken (0x83), else queued.
pub fn receive(w: &mut World, from: &str, text: &str) {
    if already_open(&w.gmtell, from, text) {
        return;
    }
    if super::event::active(w) {
        reply(w, from, 0x82, &[]);
    } else if w.gmtell.queue.len() + open(w) as usize >= SLOTS {
        reply(w, from, 0x83, &[]);
    } else {
        w.gmtell.queue.push_back((from.to_string(), text.to_string()));
    }
}

/// FUN_100a3d00, each frame: an event cancels the prompts (0x84); else the first waiting one opens. Retail repeats
/// the open slot's 0x84 each frame while another waits; ours answers each prompt once.
pub fn step(w: &mut World) {
    if w.gmtell.sand.is_some_and(|c| c.zone!=w.pos_zone || c.deadline<=std::time::Instant::now()) {
        w.gmtell.clear_sand_prompt();
        w.gmtell.sand=None;
    }
    if super::event::active(w) {
        if let Some(p) = w.gmtell.open.take() {
            reply(w, &p.from, 0x84, &[&p.question]);
        }
        while let Some((from, text)) = w.gmtell.queue.pop_front() {
            let question = words(&text).into_iter().next().unwrap_or_default();
            reply(w, &from, 0x84, &[&question]);
        }
        return;
    }
    if open(w) {
        return;
    }
    let Some((from, text)) = w.gmtell.queue.pop_front() else { return };
    // FUN_100a3f10: the first word the question, up to 8 more the answers; without both it closes unanswered.
    let mut it = words(&text).into_iter();
    let question = it.next().unwrap_or_default();
    let options: Vec<String> = it.take(ANSWERS).collect();
    if question.is_empty() || options.is_empty() {
        return;
    }
    let page_line = is_page(&from, &question, &options).then(|| {
        (w.chat.start()..w.chat.len()).rev().take(12).find(|&k| w.chat.mode(k) == Some(121))
    }).flatten();
    let delay = if sand_offer(&from, &question) { 350 } else if page_line.is_some() { 140 } else { 0 };
    let confirm_after = (delay > 0).then(|| std::time::Instant::now() + std::time::Duration::from_millis(delay));
    w.gmtell.open = Some(Prompt { from, question, options, cursor: 0, scroll: 0, confirm_after, page_line });
}

/// FUN_100a3fe0's words: a quoted run up to its closing quote, else up to a space or tab; the spaces and tabs after
/// it skipped.
fn words(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < c.len() {
        let quoted = c[i] == '"';
        let start = i + quoted as usize;
        let mut j = start;
        while j < c.len() && !(if quoted { c[j] == '"' } else { c[j] == ' ' || c[j] == '\t' }) {
            j += 1;
        }
        out.push(c[start..j].iter().collect());
        j += 1;
        while j < c.len() && (c[j] == ' ' || c[j] == '\t') {
            j += 1;
        }
        i = j;
    }
    out
}

/// The answer tell: group 9 `id` with the player's name, then `args`, sent to `to` (no echo in the log).
fn reply(w: &World, to: &str, id: usize, args: &[&str]) {
    let Some(f) = w.battle.as_ref().and_then(|b| b.group9(id)) else { return };
    let mut all = vec![super::monstrosity::my_name(w)];
    all.extend_from_slice(args);
    let text = super::select::printf(&f, &all);
    let _ = w.net.commands.send(NetCommand::Tell { name: to.to_string(), text });
}

/// The answer (Enter: the cursor's, 0x86) or the cancel (Escape, 0x85); the window closes.
fn answer(w: &mut World, pick: Option<usize>) {
    let Some(p) = w.gmtell.open.take() else { return };
    match pick.and_then(|k| p.options.get(k)) {
        Some(o) => reply(w, &p.from, 0x86, &[&p.question, o]),
        None => reply(w, &p.from, 0x85, &[&p.question]),
    }
}

/// FUN_1014e550: Down / Up one answer (no wrap, no pages), the view following inside 3 rows, SE 0001 when it moved;
/// Enter picks (SE 0002, the generic handler's), Escape cancels (SE 0003).
pub fn key(w: &mut World, key: egui::Key) {
    let Some(p) = w.gmtell.open.as_mut() else { return };
    if p.page_line.is_some() && !matches!(key, egui::Key::Enter | egui::Key::Escape) {
        return;
    }
    let was = p.cursor;
    match key {
        egui::Key::ArrowDown => move_to(p, was + 1),
        egui::Key::ArrowUp => move_to(p, was.saturating_sub(1)),
        egui::Key::Enter if p.confirm_after.is_some_and(|t| std::time::Instant::now() < t) => return,
        egui::Key::Enter => {
            w.sounds.push(crate::audio::Ui::Select as u32);
            answer(w, Some(was));
            return;
        }
        egui::Key::Escape => {
            w.sounds.push(crate::audio::Ui::Cancel as u32);
            answer(w, None);
            return;
        }
        _ => {}
    }
    if w.gmtell.open.as_ref().is_some_and(|p| p.cursor != was) {
        w.sounds.push(crate::audio::Ui::Cursor as u32);
    }
}

fn move_to(p: &mut Prompt, k: usize) {
    p.cursor = k.min(p.options.len() - 1);
    crate::client::scrollbar::keep_in_view(&mut p.scroll, p.cursor, ROWS);
}

/// The mouse (ours, as the query's): hovering row `k` moves the cursor there, a click picks it.
pub fn pointer(w: &mut World, k: usize, click: bool) {
    let Some(p) = w.gmtell.open.as_mut().filter(|p| k < p.options.len()) else { return };
    if p.cursor != k {
        move_to(p, k);
        w.sounds.push(crate::audio::Ui::Cursor as u32);
    }
    if click {
        key(w, egui::Key::Enter);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sand_clock_keeps_deadline_and_does_not_clear_other_prompts() {
        let mut g=GmTell::default();
        g.update_sand(101,&["S","1","101","11","12"]);
        let end=g.sand.unwrap().deadline;
        g.update_sand(101,&["S","1","101","11","60"]);
        assert_eq!(end,g.sand.unwrap().deadline);
        g.queue.push_back(("_CUSTOM_MENU".into(),r#""Vial of Eternal Sand""Yes""No""#.into()));
        g.queue.push_back(("GM".into(),r#""Test""OK""#.into()));
        g.update_sand(101,&["S","2","101","77","10"]);
        assert_eq!(g.queue.len(),1);
        assert_eq!(g.queue[0].0,"GM");
        g.update_sand(101,&["S","0","101","11","0"]);
        assert_eq!(g.sand_label(101).unwrap().0,2);
        assert!(g.sand_label(81).is_none());
        g.update_sand(81,&["S","3","81","77","1800"]);
        assert!(g.sand_label(81).unwrap().1.contains("Time Remaining"));
    }
    #[test]
    fn sand_reopen_only_deduplicates_the_same_offer() {
        let from = "_CUSTOM_MENU";
        let text = r#""Vial of Eternal Sand""Step into the past (30 min)""Let it scatter""#;
        let mut g = GmTell::default();
        assert!(!already_open(&g, from, text));
        g.queue.push_back((from.into(), text.into()));
        assert!(already_open(&g, from, text));
        assert!(!already_open(&g, from, "Other"));
        g.queue.clear();
        g.open = Some(Prompt {
            from: from.into(),
            question: "Vial of Eternal Sand".into(),
            options: words(text)[1..].to_vec(),
            cursor: 0,
            scroll: 0,
            confirm_after: None,
            page_line: None,
        });
        assert!(already_open(&g, from, text));
        assert!(!already_open(&g, "GM", text));
        assert!(!already_open(&g, from, &text.replace("Vial", "Grain")));
    }

    #[test]
    fn lsb_menu_words() {
        assert_eq!(words("\"Pick one\"\"Yes\"\"No thanks\""), ["Pick one", "Yes", "No thanks"]);
        assert_eq!(words("Title  a\tb"), ["Title", "a", "b"]);
        assert_eq!(words("\"open"), ["open"]);
        assert_eq!(words(" x"), ["", "x"]);
    }
}
