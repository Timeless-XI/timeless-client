//! Suggested goals are optional. No commands to accept, warp or craft.
use crate::client::padnav::{PadClick,Panel::Details};
use super::*;
pub(super) type Recipe = (usize, u16, String, Vec<(u16, u32, String)>, u32);
pub(super) const CAMP: u32 = 1 << 29;
pub(super) const JOBS: [&str; 19] = [
    "", "WAR", "MNK", "WHM", "BLM", "RDM", "THF", "PLD", "DRK", "BST", "BRD", "RNG", "SAM", "NIN", "DRG", "SMN", "BLU",
    "COR", "PUP",
];
const AF: [(usize, u32); 19] = [
    (0, 0),
    (1, 54),
    (1, 51),
    (0, 87),
    (2, 66),
    (0, 84),
    (2, 69),
    (0, 90),
    (1, 57),
    (3, 60),
    (3, 63),
    (2, 72),
    (5, 140),
    (5, 143),
    (0, 94),
    (2, 81),
    (6, 21),
    (6, 24),
    (6, 27),
];
const JOB_PATHS: [(usize, u32); 12] =
    [(0, 10), (1, 28), (3, 5), (3, 11), (2, 31), (5, 129), (1, 60), (0, 93), (2, 75), (6, 5), (6, 6), (6, 7)];
fn walk(from: u16, to: u16) -> Option<Vec<u16>> {
    if from == to { Some(vec![]) } else { tlmap::walking_route(from, to) }
}
pub(super) fn travel(w: &World, dest: u16) -> Option<String> {
    let (_, bits) = w.mguide.journal_info?;
    let known = |i: usize| bits.get(i / 32).is_some_and(|v| v & (1 << (i % 32)) != 0);
    let points = &index().hps;
    if !points.iter().any(|(i, z, _)| *z == w.pos_zone && known(*i)) {
        return None;
    }
    let limit = walk(w.pos_zone, dest).map_or(usize::MAX, |p| p.len());
    let (hops, hp) = points
        .iter()
        .filter(|(i, z, _)| known(*i) && *z != w.pos_zone)
        .filter_map(|(_, z, hp)| Some((walk(*z, dest)?.len(), hp)))
        .filter(|(n, _)| *n < limit)
        .min()?;
    Some(if hops == 0 {
        format!("Home Point → {hp} · unlocked")
    } else {
        format!("Home Point → {hp} · then {hops} zone crossing{}", if hops == 1 { "" } else { "s" })
    })
}
pub(super) const CRAFTS: [&str; 9] = [
    "Any craft",
    "Woodworking",
    "Smithing",
    "Goldsmithing",
    "Clothcraft",
    "Leathercraft",
    "Bonecraft",
    "Alchemy",
    "Cooking",
];

fn cleared_cap(highest: u8, cap: u8) -> bool {
    highest > cap && highest <= 75
}
#[test]
fn milestone_at_exact_cap_is_still_relevant() {
    for cap in [50, 55, 60, 65, 70] {
        assert!(!cleared_cap(cap, cap));
        assert!(cleared_cap(cap + 1, cap));
        assert!(!cleared_cap(255, cap));
    }
}
pub(super) fn visit(b: &mut Book, e: &Entry) {
    let tab = usize::from(!e.mission());
    b.tab(tab);
    b.filter=0; b.query.clear(); b.reveal_selected=true; b.live.restore_detail=false;
    b.saved.selected[tab] = Some(e.key());
    b.saved.hidden.remove(&format!("{tab}-{}", e.group));
    b.reset_scroll = true;
}
fn pick_action(ui: &mut Ui, b: &mut Book) -> bool {
    let selected = b.choice_count == b.choice;
    b.choice_count += 1;
    if selected {
        let r = ui.colored_label(ui.visuals().hyperlink_color, "▸");
        if b.pick != 0 {
            r.scroll_to_me(Some(egui::Align::Center));
        }
    }
    selected && b.confirm
}
fn goal(ui: &mut Ui, p: &View, w: &World, b: &mut Book, e: &Entry, enter: bool) {
    let (status, hint) = e.review(w);
    let l = e.suggested(w).checked_sub(1).and_then(|i| e.guide.get(i)).unwrap_or_else(|| e.target(w));
    let n = b.choice_count;
    b.choice_count += 1;
    let selected = b.choice == n;
    let row = ui.selectable_label(selected, format!("{}  ·  {}  ›", e.name, status.label()));
    if selected && b.pick != 0 {
        row.scroll_to_me(Some(egui::Align::Center));
    }
    if row.pad_click(Details) || (selected && enter) {
        visit(b, e);
    }
    ui.label(hint);
    if l.zone > 0 {
        ui.weak(format!("{}  ·  {} {}", l.npc, place_name(p, w, l.zone), grid(p, l)));
    }
}
pub(super) fn draw(ui: &mut Ui, p: &View, w: &World, b: &mut Book, act: &mut Option<Action>, height: f32) {
    use super::super::super::tool_button::{Icon, button};
    let accent = p.m.theme.color("focus");
    let (job, lv) = w.stats.as_ref().map_or((0, 0), |st| st.main);
    let main = JOBS.get(job as usize).unwrap_or(&"");
    let size = w.party.party().filter(|m| m.away == 0).count().max(1);
    let tabs = TOPICS;
    b.topic = b.topic.saturating_add_signed(b.move_by).min(tabs.len() - 1);
    b.choice = b.choice.saturating_add_signed(b.pick).min(b.choice_count.saturating_sub(1));
    b.choice_count = 0;
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new("Adventurer’s Journey").font(egui::FontId::new(p.m.theme.ui*1.24,super::super::menu_family())).color(p.m.theme.color("gold")));
        label(ui, &format!("{main}  Lv. {lv}   ·   {}   ·   {size} here", place_name(p, w, w.pos_zone)), accent);
        if b.saved.route.is_some() && ui.button("Stop tracking").pad_click(Details) {
            b.stop()
        }
    });
    ui.horizontal_wrapped(|ui| {
        for (i,name) in tabs.iter().enumerate(){
            if i==3 {
                let selected=(3..=7).contains(&b.topic);
                let title = if selected && w.padx.used {
                    format!("{} · {}/5", tabs[b.topic], b.topic - 2)
                } else if selected { tabs[b.topic].to_owned() } else { "Milestones".to_owned() };
                ui.menu_button(egui::RichText::new(title).color(if selected{accent}else{p.m.theme.color("text")}),|ui|{
                    for n in 3..=7 {if ui.selectable_value(&mut b.topic,n,tabs[n]).clicked(){ui.close();}}
                });
            } else if !(4..=7).contains(&i) {
                let title=egui::RichText::new(*name).color(if i==b.topic {accent} else {p.m.theme.color("text")});
                if ui.add(egui::Button::new(title).selected(i==b.topic).corner_radius(2.)).clicked(){b.topic=i;}
            }
        }
    });
    ui.separator();
    let enter = b.confirm;
    let topic = b.topic;
    if b.last_topic != topic {
        b.choice = 0;
        b.last_topic = topic;
        b.typing = false;
        b.query.clear();
        b.restore_section();
    }
    if topic == 9 {
        expedition::draw(ui,p,w,b,act,height);
        return;
    }
    if topic == 2 {
        planning::craft(ui, p, w, b, act, (height - 103.).max(104.));
        return;
    }
    if topic == 8 {
        planning::loadout(ui, p, w, b, act, (height - 126.).max(104.));
        return;
    }
    egui::ScrollArea::vertical().id_salt(("journey",topic)).max_height((height-35.).max(92.)).auto_shrink([false,false]).show(ui,|ui|{
 let active=b.route.as_ref().or_else(||super::super::tlguide::tracked(w)).cloned();
 if topic==0{
 if let Some(s)=active.as_ref(){
 label(ui,&format!("Continue  ·  {}",s.number),accent);
 ui.label(super::super::tlguide::objective(w,s));
 if s.zone!=0{
 ui.label(place_name(p,w,s.zone));
 if s.zone!=w.pos_zone {if let Some(h)=travel(w,s.zone){ui.weak(h);}}
 ui.horizontal_wrapped(|ui|{
 let enter=pick_action(ui,b);
 if (s.zone==w.pos_zone&&s.at.is_some())||tlmap::exit_toward(w,s.zone).is_some(){
 if button(ui,Some(p.m),Icon::Map,"Show on map","",None).pad_click(Details)||enter{*act=Some(Action::Resume);}
 }else if let Some(r)=p.gu.and_then(|g|pages(g.map_regions(),s.zone).into_iter().next()){
 if ui.button("Preview destination").pad_click(Details)||enter{*act=Some(Action::Preview(r,None));}
 }else{approach(ui,p,w,s.zone,act);}
 });
 }
 ui.separator();
 }
 if let Some(e)=b.saved.marks.iter().filter_map(|id|entry(*id)).find(|e|e.review(w).0!=Status::Done && !b.tracks(e.key())){
 label(ui,"From your bookmarks",accent);goal(ui,p,w,b,e,enter);ui.separator();
 }
 }
 if topic==1 {
 label(ui,"Records of Eminence",accent);
 ui.label("Choose a record for the area you’re exploring. Check its targets before you head out.");
 if button(ui,Some(p.m),Icon::Records,"Open Records of Eminence","",None).pad_click(Details)||enter {
     *act=Some(Action::Records);
 }
 }
 match topic{
 3=>{
 if w.job_info.is_some_and(|j|j.sub_ok){ui.label("Support job unlocked. Set it in your Mog House.");}
 else{ui.label("At level 18, choose one path. Check your inventory before hunting.");for id in [24,10]{if let Some(e)=prereq(4,id){goal(ui,p,w,b,e,enter);ui.separator();}}}
 }
 4=>{
 if let Some(st)=w.stats.as_ref(){label(ui,&format!("Nation rank {}",st.rank),accent);}
 if let Some(s)=w.mguide.of(w.journal.nation){
 if let Some(e)=index().entries.iter().find(|e|e.mission()&&e.log==s.log&&e.id==s.mission){goal(ui,p,w,b,e,enter);}
 else {ui.label(super::super::tlguide::objective(w,s));if s.zone!=0&&(ui.button("Track nation guard").pad_click(Details)||enter){*act=Some(Action::Nation(s.log));}}
 }
 if ui.button("Browse missions").pad_click(Details){b.tab(0)}
 }
 5=>{
 ui.label("Explore job paths. Some begin before level 30.");
 let mut first=true;
 for (i,&(log,id)) in JOB_PATHS.iter().enumerate(){
 let job=i+7;
 if w.job_info.is_some_and(|j|j.flags&(1<<job)!=0){continue}
 let mut next=(log,id);
 for _ in 0..3{
 if !prereq(next.0,next.1).is_some_and(|e|e.review(w).0==Status::Done){break}
 next=match next{(0,10)=>(0,19),(0,19)=>(0,29),(3,5)=>(3,19),(3,11)=>(3,12),(3,12)=>(3,20),_=>break};
 }
 if let Some(e)=prereq(next.0,next.1){label(ui,JOBS[job],accent);goal(ui,p,w,b,e,enter);first=false;ui.separator();}
 }
 if first{ui.label("All featured jobs are unlocked.");}
 }
 6=>{
 ui.label(format!("{main} · Artifact quest line. Check each job requirement before you travel."));
 if let Some(&(log,start))=AF.get(job as usize).filter(|_|job!=0){
 for id in start..start+3{if let Some(e)=prereq(log,id){goal(ui,p,w,b,e,enter);ui.separator();}else{ui.weak("No verified walkthrough for this stage.");}}
 }
 }
 7=>{
 let highest=w.job_info.as_ref().map(|j| j.levels[1..=18].iter().copied().filter(|l|*l<=75).max().unwrap_or(0)).unwrap_or(0).max(w.real_level.unwrap_or(lv));
 if cleared_cap(highest,70) {
 label(ui,"Level 75 cap unlocked",accent);
 ui.label("You’ve passed all five limit breaks. You can level other jobs without repeating them.");
 if ui.button("Explore artifact gear").pad_click(Details) || enter {b.topic=6;}
 return;
 }
 ui.label("Upcoming limit breaks · Check your current cap with the quest giver.");
 let mut first=true;
 for id in 128..=132{
 if cleared_cap(highest,50+(id-128) as u8*5){continue;}
 let (log,quest)=match (id,job){(132,16)=>(6,40),(132,17)=>(6,41),(132,18)=>(1,85),_=>(3,id)};
 if let Some(e)=prereq(log,quest){if e.review(w).0==Status::Done{continue}
 label(ui,&format!("Raise the level {} cap",50+(id-128)*5),accent);goal(ui,p,w,b,e,enter);first=false;ui.separator();}}
 if first{ui.label("The five standard limit breaks are recorded.");}
 }
 _=>{}
 }
 });
}

pub(super) const TOPICS: [&str; 10] = ["For you", "RoE", "Craft", "Support job", "Rank", "New jobs", "Artifact gear", "Limit breaks", "Loadout", "Together"];
