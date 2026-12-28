//! Read-only view over the existing Gathering Expeditions service. No new protocol,
//! polling, hidden messages or changes to contribution and reward rules.
use crate::client::padnav::{PadClick,Panel::Details};
use super::*;
use std::time::{Duration, Instant};

pub(super) const DEST: u32 = 1 << 27;
// modules/ai_crafters/lua/expeditions_config.lua, including the three grand destinations.
const SITES: [(&str, u16); 12] = [
    ("Giddeus", 145),
    ("Palborough Mines", 143),
    ("Ghelsba Outpost", 140),
    ("Beadeaux", 147),
    ("Davoi", 149),
    ("Castle Oztroja", 151),
    ("Halvung", 62),
    ("Mamook", 65),
    ("Arrapago Reef", 54),
    ("Ifrit's Cauldron", 205),
    ("Ro'Maeve", 122),
    ("The Boyahda Tree", 153),
];
const SUPPLY: [(&str, u16, (f32, f32)); 3] = [
    ("Gaudierre", 230, (-82.968, -66.454)),
    ("Bargrudd", 235, (-291.291, -102.539)),
    ("Jhenna Pashro", 241, (11.588, -0.383)),
];
pub(super) fn step(id: u32, n: usize) -> Option<Step> {
    if id != DEST {
        return None;
    }
    let (zone, at, text) = if n < SITES.len() {
        let (name, zone) = SITES[n];
        (zone, None, format!("Meet in {name}. Check Together for the current expedition."))
    } else {
        let (name, zone, pos) = *SUPPLY.get(n - SITES.len())?;
        (zone, Some(pos), format!("Quartermaster · {name}"))
    };
    Some(Step { zone, at, text, log: 254, number: "Expedition".into(), ..Default::default() })
}
#[derive(Debug)]
struct Trip {
    site: usize,
    minutes: u32,
    start: Instant,
    report: String,
    share: String,
}
fn trip(s: &str) -> Option<Trip> {
    let s = s.strip_prefix("Expedition #")?;
    let (number, s) = s.split_once(" is in ")?;
    number.parse::<u64>().ok()?;
    let (name, s) = s.split_once(" (")?;
    let site = SITES.iter().position(|(x, _)| *x == name)?;
    let (_, end) = s.split_once(". Back in ")?;
    let (m, unit) = end.split_once(' ')?;
    let minutes = m.parse::<u32>().ok()?;
    if !matches!(unit, "minute." | "minutes.") || minutes > 1440 {
        return None;
    }
    Some(Trip { site, minutes, start: Instant::now(), report: String::new(), share: String::new() })
}
#[derive(Default)]
pub(super) struct Crew {
    pending: Option<Instant>,
    trip: Option<Trip>,
    notice: &'static str,
    preview: bool,
    plan: usize,
    sent: Option<Instant>,
}
fn plan(site:&str, goal:usize)->String {
    let purpose=match goal {
        1=>"Wait at the entrance until everyone arrives.",
        2=>"Check supplies with a quartermaster before leaving.",
        _=>"Clear the way together. Check targets before pulling.",
    };
    format!("Expedition: Meet in {site}. {purpose} Journal > Journey > Together.")
}
impl Crew {
    fn receive(&mut self, line: &str) {
        if self.pending.is_none_or(|t| t.elapsed() > Duration::from_secs(12)) {
            return;
        }
        let s = line.trim();
        if s.starts_with("Expedition #") {
            if self.trip.is_some(){return;}
            self.preview=false;
            self.trip = trip(s);
            self.notice =
                if self.trip.is_some() { "" } else { "Check the guild message in chat for this destination." };
        } else if s.starts_with("The crew is between")
            || s.starts_with("The expeditions are suspended")
            || s.starts_with("The expeditions C++")
        {
            self.notice = "No active expedition. Check back later.";
            self.trip = None;
            self.pending = None;
        } else if s.starts_with("Donate at the quartermasters:") {
            self.pending = None;
            if self.trip.is_none() && self.notice.is_empty(){self.notice="See the guild message in chat."; }
        } else if let Some(t) = &mut self.trip {
            if s.starts_with("Chance of success: ") {
                t.report = s.to_owned();
            }
            if s.starts_with("Your share: ") {
                t.share = s.to_owned();
            }
        }
    }
}
pub(crate) fn receive(w: &mut World, s: &str) {
    w.tlmap.book.crew.receive(s);
}
pub(super) fn draw(ui: &mut Ui, p: &View, w: &World, b: &mut Book, act: &mut Option<Action>, height: f32) {
    let c = &mut b.crew;
    let busy = c.pending.is_some_and(|t| t.elapsed() <= Duration::from_secs(12));
    let accent = p.m.theme.color("focus");
    egui::ScrollArea::vertical().id_salt("crew").max_height((height-56.).max(100.)).auto_shrink([false,false]).show(ui,|ui|{
 ui.horizontal_wrapped(|ui|{
   ui.strong("Gathering Expeditions");
   if (ui.add_enabled(!busy,egui::Button::new(if busy{"Checking…"}else if c.trip.is_none(){"Check expedition"}else{"Refresh"})).pad_click(Details)||b.confirm)&& !busy{
    c.pending=Some(Instant::now());c.trip=None;c.preview=false;c.notice="";
    *act=Some(Action::Dispatch("/say !expedition".to_string()));
   }
 });
 if let Some(t)=&c.trip{
  let (site,zone)=SITES[t.site];
  let left=t.minutes.saturating_sub((t.start.elapsed().as_secs()/60) as u32);
  if left==0||t.start.elapsed()>=Duration::from_secs(300){
   ui.label("Refresh before setting out. The crew may have moved.");
   c.preview=false;
  }else{
   ui.colored_label(accent,format!("{site} · about {left} min left"));
   let level=w.party.party().find(|m|m.id==w.my_id).map_or(1,|m|m.jobs[1]);
   let minimum=level.saturating_sub(10).max(1);
   let foe=if t.site>=9{"monsters"}else{"beastmen"};
   ui.label(format!("Clear the way together. Defeat {foe} of level {minimum} or higher for your current level. Check each target first."));
   let others=w.party.party().filter(|m|m.id!=0&&m.id!=w.my_id&&m.id<0x01000000).collect::<Vec<_>>();
   let players=!others.is_empty();
   let here=w.pos_zone==zone;
   let arrived=others.iter().filter(|m|if m.away==0{here}else{m.zone==zone}).count()+usize::from(here);
   ui.weak(format!("At destination · {arrived}/{} players · {}",others.len()+1,if here{"You’re here"}else{"Check the route before leaving"}));
   if players && !c.preview {
    ui.horizontal_wrapped(|ui|{
     ui.label("Party plan");
     for (i,label) in ["Clear the way","Regroup","Resupply"].iter().enumerate(){
      if ui.selectable_label(c.plan==i,*label).pad_click(Details){c.plan=i;}
     }
    });
   }
   ui.horizontal_wrapped(|ui|{
    if ui.button("Track destination").pad_click(Details){*act=Some(Action::Guide(DEST,t.site));}
    if players && !c.preview && c.sent.is_none_or(|x|x.elapsed()>Duration::from_secs(15)) && ui.button("Share with party…").pad_click(Details){c.preview=true;}
   });
   if !players{c.preview=false;ui.weak("Join another player to share a meeting point in party chat.");}
   if c.preview{
    let message=plan(site,c.plan);
    ui.label(&message);
    ui.horizontal_wrapped(|ui|{
     if ui.button("Send to party").pad_click(Details){*act=Some(Action::Dispatch(format!("/p {message}")));c.preview=false;c.sent=Some(Instant::now());}
     if ui.button("Cancel").pad_click(Details){c.preview=false;}
    });
   }
   if let Some(at)=c.sent.filter(|x|x.elapsed()<Duration::from_secs(15)){
    ui.weak(format!("Check party chat · Share again in {}s",15u64.saturating_sub(at.elapsed().as_secs())));
   }
   if !t.report.is_empty(){ui.weak(&t.report);}
   if !t.share.is_empty(){ui.weak(&t.share);}
  }
 }else if !c.notice.is_empty(){ui.label(c.notice);}
 else if c.pending.is_some(){ui.weak(if busy{"Asking the guild…"}else{"No reply yet. Refresh or check the guild message in chat."});}
 else{ui.label("Join the guild’s current expedition with friends or on your own. Check the destination and time left before you leave.");}
 ui.separator();
 ui.strong("Help from town");
 ui.label("Trade gear, meals or gil to a quartermaster to earn Everglass and help the crew succeed.");
 for (i,(npc,z,_)) in SUPPLY.iter().enumerate(){
  if ui.button(format!("Track {npc} · {}",place_name(p,w,*z))).pad_click(Details){*act=Some(Action::Guide(DEST,SITES.len()+i));}
 }
 });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refresh_never_reuses_private_progress_or_sends_it_to_party() {
        let mut c=Crew::default();
        let line="Expedition #12 is in Giddeus (Orcs lands) for Mining. Back in 4 minutes.";
        c.receive(line);
        assert!(c.trip.is_none());
        c.pending=Some(Instant::now());
        c.receive(line);
        c.receive("Your share: confidential");
        c.receive("Donate at the quartermasters: ...");
        assert!(c.pending.is_none());
        assert_eq!(c.trip.as_ref().unwrap().share,"Your share: confidential");
        for n in 0..3 {assert!(!plan("Giddeus",n).contains("confidential"));}
        c.pending=Some(Instant::now());
        c.receive("The crew is between expeditions.");
        assert!(c.trip.is_none());
    }
    #[test]
    fn validates_destinations() {
        for (i, (site, zone)) in SITES.iter().enumerate() {
            let s = format!("Expedition #12 is in {site} (Orcs lands) for Mining. Back in 1 minute.");
            assert_eq!(trip(&s).unwrap().site, i);
            assert_eq!(step(DEST, i).unwrap().zone, *zone);
            assert!(s.len() < 128);
            for n in 0..3 {assert!(plan(site,n).len()+3<128); }
        }
        assert!(trip("Expedition #1 is in Unknown (x lands) for X. Back in 2 minutes.").is_none());
        assert!(step(DEST, 15).is_none());
    }
}
