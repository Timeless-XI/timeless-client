//! Suggested goals are optional. No commands to accept, warp or craft.
use super::*;
pub(super) type Camp = (u16, Vec<[f32; 2]>, Vec<[u8; 2]>);
pub(super) type Recipe = (usize, u16, String, Vec<(u16, u32, String)>, u32);
pub(super) const CAMP: u32 = 1 << 29;
const JOBS: [&str; 19] = [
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
pub(super) fn page_step(id: u32, n: usize) -> Option<Step> {
    let zone = id as u16;
    let (_, sites, pages) = index().camps.iter().find(|r| r.0 == zone)?;
    let page = (id >> 16 & 255) as usize;
    let [lo, hi] = *pages.get(page.checked_sub(1)?)?;
    let [x, z] = *sites.get(n)?;
    Some(Step {
        log: 252,
        zone,
        at: Some((x, z)),
        number: "Field training".into(),
        text: format!("Field Manual · Page {page} (Lv. {lo}–{hi}). Check enemies before engaging."),
        ..Default::default()
    })
}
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
fn training(w: &World, lv: u8, job: u8) -> Option<(u32, usize)> {
    let party = w.party.party().filter(|m| m.away == 0 && m.hp > 0 && m.id != w.my_id);
    let count = party.count();
    let healing = w.party.party().any(|m| m.away == 0 && m.hp > 0 && matches!(m.jobs[0], 3 | 5));
    let target = lv as i32
        + if count >= 3 && healing {
            2
        } else if count > 0 {
            0
        } else if matches!(job, 3 | 4 | 10) {
            -2
        } else {
            -1
        };
    let mut best = None;
    for (z, sites, pages) in &index().camps {
        let mut distance = None;
        for (i, &[lo, hi]) in pages.iter().enumerate() {
            if hi < lv.saturating_sub(4)
                || lo > lv.saturating_add(3)
                || hi > lv.saturating_add(if count >= 3 { 10 } else { 6 })
            {
                continue;
            }
            let d = *distance.get_or_insert_with(|| walk(w.pos_zone, *z).map_or(15, |p| p.len().min(15)));
            let score = (lo as i32 + hi as i32 - 2 * target).abs() as usize + d * 2;
            if best.is_none_or(|(s, _, _)| score < s) {
                let site = if *z == w.pos_zone {
                    sites
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, v)| ((v[0] - w.pos.x).hypot(v[1] - w.pos.z) * 100.) as i32)
                        .map_or(0, |v| v.0)
                } else {
                    0
                };
                best = Some((score, CAMP | ((i as u32 + 1) << 16) | *z as u32, site));
            }
        }
    }
    best.map(|(_, i, n)| (i, n))
}
fn craft(w: &World, chosen: usize) -> Option<(String, u32)> {
    let skills = w.skill_base.as_ref()?;
    let mut items = std::collections::HashMap::<u16, u32>::new();
    for (&(bag, _), &(id, n)) in &w.inv.slots {
        if bag == super::super::super::items::INVENTORY {
            *items.entry(id).or_default() += n;
        }
    }
    let (skill, cap, name, needs, rid) = index()
        .recipes
        .iter()
        .filter(|(skill, cap, _, _, _)| {
            let n = skills[*skill];
            let lv = (n >> 5) & 1023;
            n != 65535 && (chosen == 0 || *skill == chosen + 48) && *cap > lv && *cap <= lv + 5
        })
        .min_by_key(|(skill, cap, name, needs, _)| {
            let missing: u32 = needs.iter().map(|(i, q, _)| q.saturating_sub(*items.get(i).unwrap_or(&0))).sum();
            // Prefer a synth the player can make now. When bags are empty,
            // suggest common guild supplies before rare or distant ingredients.
            let basic = matches!(
                name.as_str(),
                "Arrowwood Lumber" | "Grass Thread" | "Sheep Leather" | "Bone Hairpin" | "Antidote" | "Hard-boiled Egg"
            ) || (name == "Bronze Ingot" && needs.iter().any(|v| v.0 == 641))
                || (name == "Copper Ingot" && needs.iter().any(|v| v.0 == 640));
            let started = needs.iter().any(|(id, _, _)| items.get(id).copied().unwrap_or(0) > 0);
            (missing > 0, !started, !basic, missing, *cap - ((skills[*skill] >> 5) & 1023), needs.len())
        })?;
    let list = needs
        .iter()
        .filter_map(|(i, q, label)| {
            let missing = q.saturating_sub(*items.get(i).unwrap_or(&0));
            (missing > 0).then(|| format!("{missing} × {label}"))
        })
        .collect::<Vec<_>>();
    let detail = if list.is_empty() {
        "Materials in inventory".to_owned()
    } else {
        format!("Missing from bags · {}", list.join(", "))
    };
    Some((format!("{} {} · {name} (cap {cap})\n{detail}", CRAFTS[skill - 48], skills[*skill] >> 5 & 1023), *rid))
}
const CRAFTS: [&str; 9] = [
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
fn visit(b: &mut Book, e: &Entry) {
    let tab = usize::from(!e.mission());
    b.tab(tab);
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
    if row.clicked() || (selected && enter) {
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
    let tabs = ["For you", "Train", "Craft", "Support job", "Rank", "New jobs", "Artifact gear", "Limit breaks"];
    b.topic = b.topic.saturating_add_signed(b.move_by).min(tabs.len() - 1);
    if b.topic == 2 {
        b.craft = b.craft.saturating_add_signed(b.pick).min(CRAFTS.len() - 1);
    }
    b.choice = b.choice.saturating_add_signed(b.pick).min(b.choice_count.saturating_sub(1));
    b.choice_count = 0;
    ui.horizontal_wrapped(|ui| {
        ui.heading("Adventurer’s Journey");
        label(ui, &format!("{main}  Lv. {lv}   ·   {}   ·   {size} here", place_name(p, w, w.pos_zone)), accent);
        if b.saved.route.is_some() && ui.button("Stop tracking").clicked() {
            b.stop()
        }
    });
    ui.horizontal_wrapped(|ui| {
        for (i, name) in tabs.iter().enumerate() {
            if ui.selectable_label(i == b.topic, *name).clicked() {
                b.topic = i
            }
        }
    });
    ui.separator();
    let enter = b.confirm;
    let topic = b.topic;
    if b.last_topic != topic {
        b.choice = 0;
        b.last_topic = topic;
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
 if button(ui,Some(p.m),Icon::Map,"Show on map","",None).clicked()||enter{*act=Some(Action::Resume);}
 }else if let Some(r)=p.gu.and_then(|g|pages(g.map_regions(),s.zone).into_iter().next()){
 if ui.button("Preview destination").clicked()||enter{*act=Some(Action::Preview(r,None));}
 }else{approach(ui,p,w,s.zone,act);}
 });
 }
 ui.separator();
 }
 if let Some(e)=b.saved.marks.iter().filter_map(|id|entry(*id)).find(|e|e.review(w).0!=Status::Done && !b.tracks(e.key())){
 label(ui,"From your bookmarks",accent);goal(ui,p,w,b,e,enter);ui.separator();
 }
 }
 if topic==1 || (topic==0 && b.route.as_ref().is_none_or(|s|s.log!=252)){
 label(ui,"Field training",accent);
 if let Some((id,n))=training(w,lv,job) && let Some(s)=page_step(id,n){
 ui.label(format!("{} · {}",place_name(p,w,s.zone),s.text));
 if s.zone!=w.pos_zone {if let Some(h)=travel(w,s.zone){ui.weak(h);}}
 ui.horizontal_wrapped(|ui|{let chosen=if topic==0{pick_action(ui,b)}else{enter};
 if button(ui,Some(p.m),Icon::Map,"Track manual","",None).clicked()||chosen{*act=Some(Action::Guide(id,n));}
 });

 if topic==1{ui.weak("Pick the page at the manual. Check enemy strength first. The suggestion considers your job, nearby party members, healing and travel distance.");}
 }else{ui.weak("No nearby Field Manual page matches this level. Try a Grounds Tome in a dungeon.");}
 ui.separator();
 }
 if topic==2{
 label(ui,"At the workbench",accent);
 {ui.horizontal_wrapped(|ui|{for(i,t)in CRAFTS.iter().enumerate(){if ui.selectable_label(b.craft==i,*t).clicked(){b.craft=i;}}});}
 let recipe=craft(w,b.craft);if let Some((hint,_))=&recipe{ui.label(hint);}else{ui.weak("No simple recipe within five skill levels. Browse Recipes for more options.");}
 ui.weak("Check shared Storage and success chances in Artisan before buying materials.");
 let card=recipe.filter(|_|w.lua.takes("/journeyrecipe"));if super::super::super::getting_started::loaded(w,"//artisan recipes") && (button(ui,Some(p.m),Icon::Artisan,if card.is_some(){"View recipe"}else{"Artisan · Recipes"},"",None).clicked()||(enter&&topic==2)){*act=Some(card.map_or(Action::Legacy("//artisan recipes"),|(_,id)|Action::Recipe(id)))}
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
 else {ui.label(super::super::tlguide::objective(w,s));if s.zone!=0&&(ui.button("Track nation guard").clicked()||enter){*act=Some(Action::Nation(s.log));}}
 }
 if ui.button("Browse missions").clicked(){b.tab(0)}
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
 if ui.button("Explore artifact gear").clicked() || enter {b.topic=6;}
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
