use super::{NetCommand, World};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

const AREAS: [(&str, &str); 6] = [
    ("client", "Client & UI"),
    ("combat", "Combat & Jobs"),
    ("quests", "Quests & Missions"),
    ("items", "Items & Crafting"),
    ("server", "Server & Connection"),
    ("other", "Other"),
];
#[derive(Default)]
pub(super) struct Report {
    pub open: bool,
    pub capture: bool,
    pub image: Option<egui::ColorImage>,
    texture: Option<egui::TextureHandle>,
    zoom: bool,
    attach: bool,
    reviewed: bool,
    logs: bool,
    area: usize,
    summary: String,
    what: String,
    steps: String,
    key: String,
    started: Option<Instant>,
    result: Option<Receiver<bool>>,
    id: u32,
    status: String,
    events: Vec<[u16; 3]>,
    start: Option<Instant>,
}
// The map chat field is 128 bytes including the terminator. Leave room
// for packet alignment. The separate HTTPS upload carries the full title.
fn receipt_command(key: &str, summary: &str) -> String {
    let mut cmd = format!("!bug ui59 {key} ");
    let room = 124usize.saturating_sub(cmd.len());
    cmd.extend(summary.trim().chars().take(room).map(|c| if c.is_ascii_graphic() || c == ' ' { c } else { '?' }));
    cmd
}

#[cfg(test)]
#[test]
fn receipt_fits_map_chat() {
    let key = "a".repeat(64);
    for n in 5..=90 {
        for title in ["a".repeat(n), "魚".repeat(n)] {
            let cmd = receipt_command(&key, &title);
            assert!(cmd.is_ascii());
            assert!((6 + cmd.len() + 1 + 3) / 4 * 4 <= 6 + 128);
            let suffix = cmd.strip_prefix(&format!("!bug ui59 {key} ")).unwrap();
            assert_eq!(suffix.len(), n.min(49));
        }
    }
}

impl Report {
    pub fn begin(&mut self) {
        if self.open {
            return;
        }
        *self = Self { open: true, capture: true, attach: true, logs: true, ..Default::default() };
    }
    pub fn tick(&mut self, zone: u16, dt: f32) {
        if self.open {
            return;
        }
        let seconds = self.start.get_or_insert_with(Instant::now).elapsed().as_secs();
        let sample = [(seconds % 65536) as u16, zone, (dt * 1000.0) as u16];
        if let Some(prev) = self.events.last_mut()
            && prev[..2] == sample[..2]
        {
            prev[2] = prev[2].max(sample[2]);
            return;
        }
        if self.events.len() >= 24 {
            self.events.remove(0);
        }
        self.events.push(sample);
    }
    pub fn ack(&mut self, text: &str) {
        let Some((id, nonce)) = text.strip_prefix("BR1|").and_then(|v| v.split_once('|')) else { return };
        if self.started.is_none() || self.id != 0 || nonce.len() != 12 || !self.key.starts_with(nonce) {
            return;
        }
        let Ok(id) = id.parse::<u32>() else { return };
        self.id = id;
        let image = self.image.as_ref().filter(|_| self.attach && self.reviewed);
        let [w, h] = image.map(|i| i.size).unwrap_or_default();
        let mut body=serde_json::to_vec(&serde_json::json!({"area":AREAS[self.area].0,"summary":self.summary,"what":self.what,"steps":self.steps,"version":env!("CARGO_PKG_VERSION"),"w":w,"h":h,"events":if self.logs{self.events.clone()}else{vec![]}})).unwrap();
        body.push(b'\n');
        if let Some(img) = image {
            for px in &img.pixels {
                body.extend_from_slice(&px.to_array()[..3]);
            }
        }
        let key = std::mem::take(&mut self.key);
        let (tx, rx) = mpsc::channel();
        self.result = Some(rx);
        self.status = format!("Game #{id} saved. Sending to Discord…");
        std::thread::spawn(move || {
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(30)))
                .max_redirects(0)
                .build()
                .into();
            let ok = agent
                .post("https://api.timelessxi.gg/api/beta/game-report")
                .header("X-Game-Report", &key)
                .header("Content-Type", "application/octet-stream")
                .send(body.as_slice())
                .ok()
                .filter(|r| r.status().is_success())
                .and_then(|mut r| r.body_mut().read_to_string().ok())
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                .is_some_and(|j| j["id"] == id && j["posted"] == true);
            let _ = tx.send(ok);
        });
    }
}
pub(super) fn begin(w: &mut World) {
    if !w.report.open {
        let events = std::mem::take(&mut w.report.events);
        w.report.begin();
        w.report.events = events;
    }
}
pub(super) fn draw(w: &mut World, ctx: &egui::Context, live: bool, skin: super::modern::pewter::Skin<'_>) {
    use super::modern::pewter;
    let r = &mut w.report;
    if !r.open || r.capture {
        return;
    }
    if let Some(rx) = &r.result
        && let Ok(ok) = rx.try_recv()
    {
        r.status = if ok {
            format!("Posted in #bug-reports · Game #{}", r.id)
        } else {
            format!("Game #{} saved. Discord delivery unconfirmed. Give staff this number.", r.id)
        };
        r.result = None;
    }
    if r.started.is_some_and(|t| t.elapsed() > Duration::from_secs(12)) && r.id == 0 {
        r.status = "No receipt. Check !bug list before submitting again.".into();
    }
    let mut close = false;
    let mut request = None;
    pewter::dialog(ctx,egui::Id::unique("game bug report")).show(ctx,|ui|{
 pewter::panel(ui, skin, egui::Frame::popup(ui.style()), 15, |ui|{
 let size=ctx.content_rect().size();
 ui.set_width((size.x-42.).clamp(200.,if r.zoom{1000.}else{510.}));
 ui.set_max_height((size.y-if skin.is_some(){96.}else{55.}).max(120.));
 pewter::grip(ui,15.,skin.is_some());
 let can_close=r.result.is_none()&&(r.started.is_none()||r.id!=0||r.started.is_some_and(|t|t.elapsed()>Duration::from_secs(12)));
 if let Some(m)=skin {
     close=pewter::header(ui,m,"game_report","Report a bug",can_close);
     if close && !m.took_header_back("game_report") { w.tour.cancel_return(); }
 }
 egui::ScrollArea::vertical().max_height((size.y-if skin.is_some(){96.}else{55.}).max(120.)).show(ui,|ui|{
 if skin.is_none(){ui.heading("Timeless XI  /  Report a bug");}
 ui.label(format!("Zone {}  ·  {}   ·   Visible in #bug-reports",w.pos_zone,env!("CARGO_PKG_VERSION")));
 if !live {ui.label("Local preview. Discord delivery disabled.");}
 ui.add_enabled_ui(r.started.is_none(),|ui|{
 egui::ComboBox::from_label("Area").selected_text(AREAS[r.area].1).show_ui(ui,|ui|{for (i,(_,name)) in AREAS.iter().enumerate(){ui.selectable_value(&mut r.area,i,*name);}});
 ui.label("Summary (5–90 characters)");
 ui.add(egui::TextEdit::singleline(&mut r.summary).desired_width(f32::INFINITY).char_limit(90));
 ui.label("What happened? What did you expect? (15 or more characters)");
 ui.add(egui::TextEdit::multiline(&mut r.what).desired_width(f32::INFINITY).desired_rows(3).char_limit(1000));
 ui.label("Steps to reproduce (optional)");
 ui.add(egui::TextEdit::multiline(&mut r.steps).desired_width(f32::INFINITY).desired_rows(2).char_limit(1000));
 if let Some(img)=&r.image {
 let tex=r.texture.get_or_insert_with(||ctx.load_texture("bug preview",img.clone(),Default::default()));
 ui.checkbox(&mut r.attach,"Include game screenshot in the tester forum");
 if r.attach{
 let width=ui.available_width().min(if r.zoom{1000.}else{300.});
 ui.image((tex.id(),tex.size_vec2()*(width/tex.size_vec2().x)));
 if ui.button(if r.zoom{"Smaller preview"}else{"Enlarge preview"}).clicked(){r.zoom=!r.zoom;}
 ui.checkbox(&mut r.reviewed,"I checked this image for chat, names and private information");
 }
 }else{ui.label("Screenshot unavailable. You can still submit text.");}
 ui.checkbox(&mut r.logs,"Staff only · recent zone and frame timing log");
 ui.small("Character, job, position and target stay with staff. Keep private details out of the text and image.");
 let valid=r.summary.trim().chars().count()>=5&&r.what.trim().chars().count()>=15&&(!r.attach||r.image.is_none()||r.reviewed);
 if !live && ui.add_enabled(valid,egui::Button::new("Test submission")).clicked(){r.status="Form validated locally. Nothing was sent.".into();}
 if live && ui.add_enabled(valid,egui::Button::new("Submit to #bug-reports")).clicked(){
 let mut bytes=[0u8;32];
 if getrandom::fill(&mut bytes).is_ok(){
 r.key=hex::encode(bytes);
 request=Some(receipt_command(&r.key, &r.summary));
 r.started=Some(Instant::now());r.status="Waiting for game receipt…".into();
 }else{r.status="Unable to prepare upload. Please try again.".into();}
 }
 });
 ui.label(&r.status);
 if can_close {
 close|=ui.button(if r.started.is_none(){"Cancel"}else{"Close"}).clicked()||ctx.input(|i|i.key_pressed(egui::Key::Escape));
 }
 });
 });
    });
    if let Some(text) = request {
        let _ = w.net.commands.send(NetCommand::Chat { kind: 0, text });
    }
    if close {
        w.report = Default::default();
    }
}
