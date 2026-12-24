//! Ours: the Controller window's settings (the window is modern/padwin.rs). Retail's Config > Gamepad starts
//! FFXiPadConfig.exe (FUN_101bccb0), which saves padsin000 / padexsin000 / padmode000 in the registry (padreg.rs); this
//! is that tool's XInput page (dialog 147) inside the client: each function's button in padsin's 32 positions, the
//! "Button Combination Settings" (padexsin, used while Button Combination is held), and the tool's options. Its
//! labels and help are the tool's (US string table 102..139, dialog 147). The window writes config.json
//! (gamepad_padsin / gamepad_padexsin); the game reads them through client/gamepad.rs.

use super::gamepad::{self, Capture, Source};

/// What a row sets: one padsin position, or a direction of a directional control device (Movement, Camera, Menus),
/// which also takes a stick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Button,
    /// The sign of its direction in the stick values (up / left -1, down / right +1) and its pair's position.
    Dir(i8, usize),
}

/// A row: the label, the padsin position, its kind, the tool's help.
pub struct Row {
    pub label: &'static str,
    pub pos: usize,
    pub kind: Kind,
    pub help: &'static str,
}

const fn button(label: &'static str, pos: usize, help: &'static str) -> Row {
    Row { label, pos, kind: Kind::Button, help }
}

const fn dir(label: &'static str, pos: usize, sign: i8, pair: usize) -> Row {
    Row { label, pos, kind: Kind::Dir(sign, pair), help: DIR_HELP }
}

const DIR_HELP: &str =
    "Press a button for this direction, or push a stick this way to give the device the whole stick.";

/// The groups and their rows, in the tool's order. Positions from padsin's permutation (gamepad::PERM, MODLOG
/// "Gamepad"): 7 slot 0 A, 5 slot 3 B, ..., 13..16 movement, 17..20 camera, 21..24 the d-pad.
pub const GROUPS: [(&str, &[Row]); 4] = [
    (
        "Buttons",
        &[
            button(
                "Select / Confirm",
                7,
                "Select / Confirm; specify the nearest target / speak to an NPC; open the action command window.",
            ),
            button("Cancel", 5, "Cancel."),
            button("Active Window / Window Options", 8, "Select the active window; open the Options sub-windows, etc."),
            button("Main Menu", 6, "Open the Main Menu."),
            button("Autorun", 0, "Toggle autorun (while moving)."),
            button(
                "Macro Palette (Ctrl)",
                1,
                "Open macro palette #1 (Ctrl). In windows, held: page up and down; with the Alt button: change bags.",
            ),
            button(
                "Macro Palette (Alt)",
                3,
                "Open macro palette #2 (Alt). In windows, held: page up and down; with the Ctrl button: change bags.",
            ),
            button(
                "Logout",
                12,
                "Temporarily exit the game and return to PlayOnline (not a true log out: your character stays in the game world).",
            ),
            button("Hide Menus", 9, "Hide all windows (press once more to show them again)."),
            button("Shutdown", 27, "The shut down prompt."),
            button("Heal / Lock Target", 4, "Heal (with no target); lock on (with a target)."),
            button("Change View", 2, "Toggle the camera view."),
            button(
                "Take Screenshot",
                25,
                "Take a screenshot (only while the menus are hidden). With no window open: the chat line.",
            ),
            button("Target Nearby NPC", 28, "Target the nearest NPC."),
            button(
                "Operate menus with movement controls",
                10,
                "Hold down to operate menu options with the movement controls.",
            ),
            button(
                "Operate camera with movement controls",
                11,
                "Hold down to operate the camera with the movement controls.",
            ),
            button(
                "Toggle movement, menu, and/or camera controls",
                26,
                "Each press toggles the directional control device between movement, camera and/or menu controls.",
            ),
            button("Shortcut modifier", 29, "Choose the modifier on the Button Shortcuts tab."),
            button("Jump (/jump)", 30, "/jump."),
            button("Map (/map)", 31, "/map."),
        ],
    ),
    ("Movement", &[dir("Up", 13, -1, 14), dir("Down", 14, 1, 13), dir("Left", 15, -1, 16), dir("Right", 16, 1, 15)]),
    ("Camera", &[dir("Up", 17, -1, 18), dir("Down", 18, 1, 17), dir("Left", 19, -1, 20), dir("Right", 20, 1, 19)]),
    ("Menus", &[dir("Up", 21, -1, 22), dir("Down", 22, 1, 21), dir("Left", 23, -1, 24), dir("Right", 24, 1, 23)]),
];

/// The rows in order, with their group's name.
pub fn rows() -> impl Iterator<Item = (&'static str, &'static Row)> {
    GROUPS.iter().flat_map(|(g, rows)| rows.iter().map(move |r| (*g, r)))
}

/// The padsin positions of Select / Confirm and Cancel (the Confirm Button setting trades them after the map).
const CONFIRM_POS: usize = 7;
const CANCEL_POS: usize = 5;
/// Button Combination's position: held, the second map's buttons play.
const COMBO_POS: usize = 29;

// Keep the first 32 retail positions intact. The suffix travels with each
// device's alternate layout and is ignored by the retail button decoder.
pub const MODIFIER: usize = 32;
pub const SHORTCUTS: &[Row] = &[
    button("Modifier", MODIFIER, "Hold this button first, then press a second button. Try LB or View. Tap it alone for its usual action."),
    button("Artisan", 33, "Open Artisan to craft or manage storage."),
    button("Journal", 34, "Resume your Journal."),
    button("Companions", 35, "Open the Companion Manager."),
    button("Quick Chat", 36, "Choose a message and channel. Nothing is sent until you confirm."),
    button("NM Atlas", 37, "Browse notorious monsters and their locations."),
    button("Fishing Almanac", 38, "Open the Fishing Almanac."),
    button("Journey", 39, "Open Adventurer’s Journey in the Journal."),
];

pub fn extended(s:&str)->Vec<i32>{
    let mut v=parse(s);
    v.extend(s.split([',',' ']).filter(|t| !t.is_empty()).skip(32).take(SHORTCUTS.len()).map(|s|s.trim().parse().unwrap_or(-1)));
    v.resize(32+SHORTCUTS.len(),-1);
    v
}

pub fn modifier(main:&[i32],alt:&[i32])->i32 {
    if (0..32).contains(&main[COMBO_POS]) {main[COMBO_POS]} else {alt.get(MODIFIER).copied().unwrap_or(-1)}
}

fn conflict(map:&[i32],b:i32,skip:usize)->Option<&'static str>{
    rows().map(|(_,r)|r).chain(SHORTCUTS[1..].iter()).find(|r|r.pos!=skip && map.get(r.pos)==Some(&b)).map(|r|r.label)
}

pub fn protected(main:&[i32],b:i32)->bool{
    [1,3,5,6,7,8,10,11,13,14,15,16,17,18,19,20,21,22,23,24].iter().any(|&i| main[i]==b)
}


/// Timeless XI (the live view): whether the pad as it is now does this row's function on `map`. A button row: its
/// button is down. A direction: its button is down, or its stick axis is pushed that way past the dead zone (`dead`,
/// 0 ..= 1). `swap`: the Confirm Button setting, which trades Confirm and Cancel after the map.
pub fn row_held(r: &Row, map: &[i32], live: &gamepad::Pad, dead: f32, swap: bool) -> bool {
    let pos = match r.pos {
        CONFIRM_POS if swap => CANCEL_POS,
        CANCEL_POS if swap => CONFIRM_POS,
        p => p,
    };
    let Some(&v) = map.get(pos) else { return false };
    match v {
        0..=15 => live.buttons.contains(&(v as u8)),
        _ if v.abs() >= 32 => {
            let a = match v.abs() - 31 {
                1 => live.axes[0],
                2 => live.axes[1],
                4 => live.axes[2],
                5 => live.axes[3],
                _ => 0.0,
            } * v.signum() as f32;
            matches!(r.kind, Kind::Dir(sign, _) if a * sign as f32 > dead.max(0.05))
        }
        _ => false,
    }
}

impl PadCfg {
    /// Timeless XI (the live view): what the game reads from the pad now, by function: the main map's, or the
    /// Button Combination map's while that button is held.
    pub fn reads(&self) -> Vec<&'static str> {
        let Some(live) = &self.live else { return Vec::new() };
        if self.tab == 1 {
            let map = self.display_map();
            if !live.buttons.contains(&(map[MODIFIER] as u8)) {return Vec::new();}
            return self.visible_rows().iter().filter(|(_,r)|row_held(r,&map,live,0.,false)).map(|(_,r)|r.label).collect();
        }
        if self.tab == 2 {
            let map = self.display_map();
            return MENU.iter().filter(|r| row_held(r, &map, live, self.dead as f32 / 100., false)).map(|r| r.label).collect();
        }
        if self.chat_box.is_some_and(|b| live.buttons == [b]) { return vec!["Chat Box"]; }
        let maps = self.maps();
        let dead = self.dead as f32 / 100.0;
        let combo = live.buttons.contains(&(modifier(&maps[0],&maps[1]) as u8));
        let map = &maps[combo as usize];
        let mut v: Vec<&'static str> = rows()
            .filter(|(_, r)| r.pos != COMBO_POS && row_held(r, map, live, dead, self.swap))
            .map(|(g, r)| if matches!(r.kind, Kind::Dir(..)) { dir_name(g, r.label) } else { r.label })
            .collect();
        if combo {
            v.insert(0, "Shortcut modifier");
            v.extend(SHORTCUTS[1..].iter().filter(|r|row_held(r,map,live,dead,false)).map(|r|r.label));
        }
        v
    }
}

/// A direction row's name for the live view ("Movement Up", "Camera Left", "Menus Down").
fn dir_name(group: &str, label: &str) -> &'static str {
    const NAMES: [[&str; 4]; 3] = [
        ["Movement Up", "Movement Down", "Movement Left", "Movement Right"],
        ["Camera Up", "Camera Down", "Camera Left", "Camera Right"],
        ["Menus Up", "Menus Down", "Menus Left", "Menus Right"],
    ];
    let g = match group {
        "Movement" => 0,
        "Camera" => 1,
        _ => 2,
    };
    let d = match label {
        "Up" => 0,
        "Down" => 1,
        "Left" => 2,
        _ => 3,
    };
    NAMES[g][d]
}

pub const PS_BUTTONS: [&str;16] = ["Circle","Square","Triangle","Cross","D-pad right","D-pad left","D-pad up","D-pad down","L1","L2","L3","R1","R2","R3","Options","Create"];
pub const BUTTONS: [&str; 16] = [
    "B",
    "X",
    "Y",
    "A",
    "D-pad right",
    "D-pad left",
    "D-pad up",
    "D-pad down",
    "LB",
    "LT",
    "L3",
    "RB",
    "RT",
    "R3",
    "Start",
    "Back",
];

/// A padsin value as shown: unassigned, a button, or a stick axis (32 + code; negative inverted).
pub fn name(v: i32) -> String {
    match v {
        -1 => "Unassigned".into(),
        0..=15 => BUTTONS[v as usize].into(),
        _ if v.abs() >= 32 => {
            let axis = match v.abs() - 31 {
                1 => "Left stick X",
                2 => "Left stick Y",
                3 => "Z axis",
                4 => "Right stick X",
                5 => "Right stick Y",
                6 => "Rz axis",
                7 | 8 => "Slider",
                _ => "Hat switch",
            };
            if v < 0 { format!("{axis} (inverted)") } else { axis.into() }
        }
        _ => format!("Button {v}"),
    }
}

/// A padsin string's 32 values (missing ones -1), as FUN_10005130 reads it.
pub fn parse(s: &str) -> Vec<i32> {
    let mut v: Vec<i32> =
        s.split([',', ' ']).filter(|t| !t.is_empty()).map(|t| t.trim().parse().unwrap_or(-1)).collect();
    v.resize(32, -1);
    v
}

pub fn join(v: &[i32]) -> String {
    v.iter().map(i32::to_string).collect::<Vec<_>>().join(",")
}

/// Gives row `r` of `map` what the pad did: the first button pressed, else a stick pushed past `PUSH` (a direction
/// row only: the device's pair of positions take the axis, signed so that pushing this way goes this way). The
/// button or axis leaves any other position it held, as one button does one thing (FUN_10005130 keeps the last).
/// False when the pad did nothing usable (`sticks`: the map reads axes; the combination map does not).
pub fn assign(map: &mut [i32], r: &Row, cap: &Capture, sticks: bool) -> bool {
    if let Some(&b) = cap.pressed.first() {
        let b = b as i32;
        for v in map.iter_mut() {
            if *v == b {
                *v = -1;
            }
        }
        // A direction that had its device's stick: the pair lets go of it too (read() takes the axis from either).
        if let Kind::Dir(_, pair) = r.kind
            && map[r.pos].abs() >= 32
            && map[pair] == map[r.pos]
        {
            map[pair] = -1;
        }
        map[r.pos] = b;
        return true;
    }
    let Kind::Dir(sign, pair) = r.kind else { return false };
    if !sticks {
        return false;
    }
    let Some((k, a)) = cap.axes.iter().copied().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())) else {
        return false;
    };
    if a.abs() < PUSH {
        return false;
    }
    let code = [1, 2, 4, 5][k];
    // read(): the destination gets axis * sign(value); pushed this way (a's sign) it must come out as `sign`.
    let v = (31 + code) * if (a > 0.0) == (sign > 0) { 1 } else { -1 };
    for x in map.iter_mut() {
        if x.abs() == 31 + code {
            *x = -1;
        }
    }
    (map[r.pos], map[pair]) = (v, v);
    true
}

/// How far a stick must go to be taken (of 127).
pub const PUSH: f32 = 90.0;

/// Fill gaps only. Preserve existing shortcuts, the modifier and hotbar triggers.
pub fn copy_assignment(main: &[i32], alt: &mut [i32]) {
    for p in 0..main.len().min(alt.len()) {
        let b = main[p];
        if matches!(p,1|3|29) || alt[p] != -1 || !(0..32).contains(&b) || alt.contains(&b) {
            continue;
        }
        alt[p] = b;
    }
}

/// The window's state, on World. The app fills `set` and `pads` each frame from config.json and the gamepad, and
/// takes `save` / `retail` / `reread` back (client/mod.rs).
#[derive(Default)]
pub struct PadCfg {
    pub side: Option<usize>,
    pub pending_reset: Option<usize>,
    pub device_row: usize,
    pub device_col: Option<usize>,
    pub device_press: bool,
    pub device_step: i32,
    pub menu_map: String,
    pub chat_box: Option<u8>,
    pub bindings_dirty: bool,
    #[cfg(windows)]
    pub devices: super::devices::Panel,
    pub open: bool,
    /// The settings in use (gamepad::settings).
    pub set: Option<gamepad::Settings>,
    /// The stick dead zone in % (config gamepad_deadzone).
    pub dead: u32,
    /// Retail's registry values' source, when found.
    pub retail: Option<String>,
    /// The connected pads, the one that plays first.
    pub pads: Vec<String>,
    /// 0 Button Settings (padsin), 1 Button Combination Settings (padexsin).
    pub tab: usize,
    /// The row the cursor is on (rows()), or one of the option rows after them (OPTS).
    pub row: usize,
    /// Waiting for the pad on the cursor's row: seconds left.
    pub listening: Option<f32>,
    /// To store: the maps, on, background, dead zone.
    pub save: Option<(String, String, bool, bool, u32)>,
    /// To store: the rumble option (config gamepad_rumble).
    pub save_rumble: Option<bool>,
    /// Clear config.json's maps (retail's or the default then play).
    pub use_retail: bool,
    /// Read the registry again.
    pub reread: bool,
    /// What the last assignment did (shown under the list).
    pub note: String,
    /// The list scrolls the cursor's row into view on the next frame (it moved by key, or the window opened).
    pub follow: std::cell::Cell<bool>,
    /// Bring the window in front on the next frame (it was just opened, over the Settings window it is opened from).
    pub raise: bool,
    /// Timeless XI: the controller as it is now, for the live view (buttons, sticks, triggers); None with no pad.
    pub live: Option<gamepad::Pad>,
    /// Controller Options: confirm and cancel traded; PlayStation names and marks.
    pub swap: bool,
    pub ps: bool,
}

/// How long the window waits for a button.
pub const LISTEN: f32 = 6.0;

const CHAT: Row = button("Chat Box", 32, "Open the chat line and keyboard in the field. This button takes priority over its field action when pressed alone. Unassign to restore it.");
const MENU: &[Row] = &[
    button("Confirm", 7, "Select the highlighted control or open its options."),
    button("Back", 5, "Leave the current layer and return to its parent."),
    button("Previous tab", 0, "Switch tabs in Items, Journal, Artisan and other tabbed menus."),
    button("Next tab", 25, "Move to the next tab. In Items, either tab button switches between Inventory and Key Items."),
    button("Filters / Tools", 6, "Open Inventory filters, map tools or Journey controls."),
    button("Search / Alternate", 8, "Open Inventory or map search. Other menus use their secondary action."),
    button("Page up / Zoom out", 1, "Move up a page or zoom out on the map."),
    button("Page down / Zoom in", 3, "Move down a page or zoom in on the map."),
    button("Find / Recenter", 9, "Find in searchable Journal chapters or recenter the map."),
    button("Menu pointer", 2, "Toggle precision pointing in supported windows."),
    button("Up", 21, "Move up."),
    button("Down", 22, "Move down."),
    button("Left", 23, "Move left."),
    button("Right", 24, "Move right."),
];

impl PadCfg {
    pub fn button_name(&self, button:i32) -> String {
        if self.ps && let Some(label) = PS_BUTTONS.get(button as usize) {return label.to_string();}
        if button==15 {return "View".into();}
        name(button)
    }

    fn actual_slot(&self, pos:usize) -> usize {
        match pos {
            CONFIRM_POS if self.swap => CANCEL_POS,
            CANCEL_POS if self.swap => CONFIRM_POS,
            _ => pos,
        }
    }

    pub fn visible_rows(&self) -> Vec<(&'static str, &'static Row)> {
        if self.tab == 2 { return MENU.iter().enumerate().map(|(i,r)| (if i<10 {"Menu actions"}else{"Navigation"}, r)).collect(); }
        if self.tab == 1 {
            let mut all=vec![("Hold first",&SHORTCUTS[0])];
            all.extend(SHORTCUTS[1..].iter().map(|r|("Timeless XI",r)));
            all.extend(rows().filter(|(_,r)|r.pos!=COMBO_POS));
            return all;
        }
        let mut all: Vec<_> = rows().filter(|(_,r)| r.pos!=COMBO_POS).collect();
        if self.tab == 0 { all.insert(4, ("Buttons", &CHAT)); }
        all
    }

    pub fn current_row(&self) -> Option<(&'static str, &'static Row)> {
        self.visible_rows().get(self.row).copied()
    }

    pub fn change_tab(&mut self, tab: usize) {
        self.side = None;
        self.pending_reset = None;
        self.tab = tab;
        self.row = 0;
        self.listening = None;
        self.follow.set(true);
        self.note.clear();
    }

    pub fn display_map(&self) -> Vec<i32> {
        let mut map = if self.tab == 2 && !self.menu_map.is_empty() {
            parse(&self.menu_map)
        } else {
            self.maps()[usize::from(self.tab == 1)].clone()
        };
        if self.swap { map.swap(CONFIRM_POS, CANCEL_POS); }
        if self.tab == 1 { map[MODIFIER]=modifier(&self.maps()[0],&map); }
        if self.tab == 0 { map.push(self.chat_box.map(i32::from).unwrap_or(-1)); }
        map
    }

    fn custom_binding(&mut self, r: &Row, value: Option<u8>) -> bool {
        if self.tab == 1 {
            let mut maps=self.maps();
            let b=value.map(i32::from).unwrap_or(-1);
            let pos=self.actual_slot(r.pos);
            let hold=modifier(&maps[0],&maps[1]);
            if b>=0 {
                if pos==MODIFIER {
                    if b==hold {self.note="Already selected.".into();return true;}
                    if protected(&maps[0],b) || matches!(b,0..=7|9|12) || self.chat_box==value {
                        self.note="Reserved control. Try LB or View.".into();return true;
                    }
                } else if [1,3].iter().any(|&pos|maps[0][pos]==b) {
                    self.note="Reserved for the cross hotbar.".into();return true;
                } else if hold<0 {
                    self.note="Choose a modifier at the top first.".into();return true;
                } else if b==hold {
                    self.note="Choose a different second button.".into();return true;
                }
                if let Some(label)=conflict(&self.display_map(),b,r.pos){
                    self.note=format!("Already used by {label}. Unassign it first.");return true;
                }
            }
            if pos==MODIFIER { maps[0][COMBO_POS]=-1; }
            maps[1][pos]=b;
            self.note=if b<0 {format!("{} cleared.",r.label)} else if pos==MODIFIER {
                format!("Hold {} for shortcuts.",self.button_name(b))
            } else {format!("{} + {} · {}",self.button_name(hold),self.button_name(b),r.label)};
            self.store(maps);
            return true;
        }
        if r.pos == CHAT.pos {
            if let Some(b) = value {
                let maps=self.maps();
                if modifier(&maps[0],&maps[1])==i32::from(b){self.note="That button is the shortcut modifier.".into();return true;}
                let field = &maps[0];
                if [CONFIRM_POS,CANCEL_POS,6,21,22,23,24].iter().any(|&i|field[i]==i32::from(b)) {
                    self.note = "Choose a button other than Confirm, Back, Main Menu or navigation.".into();
                    return true;
                }
            }
            self.chat_box = value;
        } else if self.tab == 2 {
            let mut map = self.display_map();
            let old = map[r.pos];
            if let Some(b) = value {
                for (pos,v) in map.iter_mut().enumerate() {
                    if *v == i32::from(b) { *v = if MENU.iter().any(|row| row.pos==pos) && (0..32).contains(&old) { old } else { -1 }; }
                }
            } else if matches!(r.pos, CONFIRM_POS | CANCEL_POS) {
                self.note = "Assign another button to keep Confirm and Back available.".into();
                return true;
            }
            map[r.pos] = value.map(i32::from).unwrap_or(-1);
            if map[CONFIRM_POS] < 0 || map[CANCEL_POS] < 0 {
                self.note = "Choose a free button or reassign Confirm and Back first.".into();
                return true;
            }
            // Store the same pre-swap slots as the field layout, even when edited while swapped.
            if self.swap { map.swap(CONFIRM_POS, CANCEL_POS); }
            self.menu_map = join(&map);
        } else { return false; }
        self.bindings_dirty = true;
        self.note = format!("{} · {}", r.label, self.button_name(value.map(i32::from).unwrap_or(-1)));
        true
    }

    /// The maps shown: padsin and padexsin.
    pub fn maps(&self) -> [Vec<i32>; 2] {
        match &self.set {
            Some(s) => [parse(&s.padsin), extended(&s.padexsin)],
            None => [parse(gamepad::DEFAULT_PADSIN), extended(gamepad::DEFAULT_PADEXSIN)],
        }
    }

    fn store(&mut self, maps: [Vec<i32>; 2]) {
        let (on, bg) = self.set.as_ref().map_or((true, false), |s| (s.on, s.background));
        self.save = Some((join(&maps[0]), join(&maps[1]), on, bg, self.dead));
        if let Some(s) = self.set.as_mut() {
            (s.padsin, s.padexsin, s.source) = (join(&maps[0]), join(&maps[1]), Source::Config);
        }
    }

    /// Stores the options (the maps as they are).
    pub fn set_options(&mut self, on: bool, background: bool, dead: u32) {
        if let Some(s) = self.set.as_mut() {
            (s.on, s.background) = (on, background);
        }
        self.dead = dead;
        self.store(self.maps());
    }

    /// Stores the rumble option. Retail's setting (padmode000) stops deciding it once config.json has maps, so
    /// the maps are stored with it.
    pub fn set_rumble(&mut self, on: bool) {
        if let Some(s) = self.set.as_mut() {
            s.rumble = on;
        }
        self.save_rumble = Some(on);
        self.store(self.maps());
    }

    /// The pad's input while listening: assigns the cursor's row, or keeps waiting.
    pub fn feed(&mut self, cap: &Capture, dt: f32) -> bool {
        let Some(left) = self.listening else { return false };
        let Some((_, r)) = self.current_row() else {
            self.listening = None;
            return false;
        };
        let mut maps = self.maps();
        let tab = self.tab.min(1);
        if self.tab == 1 {
            let hold=self.display_map()[MODIFIER];
            if let Some(&b)=cap.pressed.iter().find(|&&b| b<32 && (r.pos==MODIFIER || i32::from(b)!=hold)) {
                self.custom_binding(r,Some(b));
                self.listening=None;
                return true;
            }
        } else if self.tab == 2 || r.pos == CHAT.pos {
            if let Some(&b) = cap.pressed.first().filter(|&&b| b < 32) {
                self.custom_binding(r, Some(b));
                self.listening = None;
                return true;
            }
        } else {
            let r = &Row { pos:self.actual_slot(r.pos), ..*r };
            if assign(&mut maps[tab], r, cap, tab == 0) {
            if tab == 0 {
                let old = self.maps();
                for pos in [CONFIRM_POS,CANCEL_POS,6,21,22,23,24] {
                    if old[0][pos] != -1 && maps[0][pos] == -1 && pos != r.pos {
                        if old[0][r.pos] < 0 || old[0][r.pos] >= 32 || matches!(r.kind,Kind::Dir(..)) && r.pos < 21 {
                            self.note = "Reassign that navigation button first.".into();
                            self.listening = None;
                            return true;
                        }
                        maps[0][pos] = old[0][r.pos];
                    }
                }
            }
            let hold=modifier(&maps[0],&maps[1]);
            if hold>=0 && [1,3].iter().any(|&pos| maps[0][pos]>=0 && maps[0][pos]!=self.maps()[0][pos] && maps[1].contains(&maps[0][pos])) {
                self.note="Clear the shortcut on that button first.".into();
                self.listening=None;
                return true;
            }
            if hold>=0 && (protected(&maps[0],hold) || self.maps()[0][COMBO_POS]==hold && hold==maps[0][r.pos]) {
                self.note="Change the shortcut modifier first.".into();
                self.listening=None;
                return true;
            }
            if tab == 0 && self.chat_box.is_some_and(|b| [CONFIRM_POS,CANCEL_POS,6,21,22,23,24].iter().any(|&i|maps[0][i]==i32::from(b))) {
                self.note = "Unassign Chat Box from that button first.".into();
                self.listening = None;
                return true;
            }
            self.note = format!("{} · {}", r.label, self.button_name(maps[tab][r.pos]));
            self.listening = None;
            self.store(maps);
            return true;
            }
        }
        let left = left - dt;
        self.listening = (left > 0.0).then_some(left);
        if self.listening.is_none() {
            self.note = "Nothing pressed: left as it was.".into();
        }
        false
    }

    /// The cursor's row unassigned.
    pub fn clear(&mut self) {
        let Some((_, r)) = self.current_row() else { return };
        if self.custom_binding(r, None) { return; }
        let mut maps = self.maps();
        let tab = self.tab.min(1);
        if tab == 0 && matches!(r.pos, CONFIRM_POS | CANCEL_POS | 6 | 21..=24) {
            self.note = "Assign a replacement to keep navigation available.".into();
            return;
        }
        maps[tab][self.actual_slot(r.pos)] = -1;
        if let Kind::Dir(_, pair) = r.kind
            && maps[tab][pair].abs() >= 32
        {
            maps[tab][pair] = -1;
        }
        self.note = format!("{}: unassigned.", r.label);
        self.store(maps);
    }

    /// FFXiPadConfig's XInput setup (its "XInput" predefined setup, the default).
    pub fn defaults(&mut self) {
        self.note = "The XInput setup.".into();
        self.store([parse(gamepad::DEFAULT_PADSIN), parse(gamepad::DEFAULT_PADEXSIN)]);
    }

    pub fn copy(&mut self) {
        let [main, mut alt] = self.maps();
        copy_assignment(&main, &mut alt);
        self.note = "Filled unused shortcuts. Existing shortcuts kept.".into();
        self.store([main, alt]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor() -> PadCfg {
        let mut p=PadCfg{set:Some(gamepad::settings(&Default::default(),None)), ..Default::default()};
        p.change_tab(1);
        p
    }

    #[test]
    fn shared_modifier_preserves_field_menu_and_hotbar() {
        let mut p=editor();
        let base=p.maps()[0].clone();
        let menu=p.menu_map.clone();
        for b in [0,1,2,3,4,5,6,7,9,12] {
            p.custom_binding(&SHORTCUTS[0],Some(b));
            assert_eq!(p.display_map()[MODIFIER],-1);
        }
        p.custom_binding(&SHORTCUTS[0],Some(8));
        for b in [8,9,12,4,5,6,7] {
            p.custom_binding(&SHORTCUTS[1],Some(b));
            assert_eq!(p.display_map()[33],-1);
        }
        p.custom_binding(&SHORTCUTS[1],Some(3));
        p.custom_binding(&SHORTCUTS[2],Some(3));
        assert!(p.note.contains("Artisan"));
        assert_eq!(p.display_map()[34],-1);
        p.copy();
        assert_eq!(p.display_map()[33],3);
        assert_eq!(p.maps()[0],base);
        assert_eq!(p.menu_map,menu);
        p.change_tab(0);
        p.custom_binding(&CHAT,Some(8));
        assert_eq!(p.chat_box,None);
    }

    #[test]
    fn shortcut_capture_preview_and_resume() {
        let mut p=editor();
        p.custom_binding(&SHORTCUTS[0],Some(15));
        for (i,b) in [3,0,1,2,8,11,13].into_iter().enumerate() {
            p.row=i+1;
            p.listening=Some(LISTEN);
            assert!(p.feed(&Capture{pressed:vec![15,b],..Default::default()},0.01));
            p.live=Some(gamepad::Pad{buttons:vec![b],..Default::default()});
            assert!(p.reads().is_empty());
            p.live.as_mut().unwrap().buttons.push(15);
            assert_eq!(p.reads(),vec!["Modifier",SHORTCUTS[i+1].label]);
        }
        let (_,alt,_,_,_)=p.save.clone().unwrap();
        assert_eq!(extended(&alt),p.maps()[1]);
        p.row=0;
        p.clear();
        assert_eq!(p.display_map()[MODIFIER],-1);
        assert_eq!(p.display_map()[33],3);
        p.custom_binding(&SHORTCUTS[0],Some(8));
        assert_eq!(p.display_map()[MODIFIER],-1);
        p.custom_binding(&SHORTCUTS[0],Some(15));
        assert_eq!(p.display_map()[MODIFIER],15);
    }

    #[test]
    fn legacy_modifier_and_alternate_actions_survive() {
        let mut p=editor();
        let mut maps=p.maps();
        maps[0][9]=-1;
        maps[0][29]=15;
        maps[1][31]=3;
        p.store(maps);
        assert_eq!(p.display_map()[MODIFIER],15);
        p.custom_binding(&SHORTCUTS[1],Some(3));
        assert!(p.note.contains("Map"));
        p.custom_binding(&SHORTCUTS[1],Some(2));
        assert_eq!(p.maps()[1][31],3);
        assert_eq!(p.maps()[0][29],15);
        p.change_tab(0);
        assert_eq!(p.display_map()[29],15);
    }


    /// Every position but the stick-only ones has a row, once; the default map reads as the tool's XInput layout.
    #[test]
    fn live_rows_follow_the_pad() {
        let mut p = PadCfg { dead: 33, ..Default::default() };
        let pad = |buttons: Vec<u8>, axes: [f32; 6]| Some(gamepad::Pad { buttons, axes });
        // A (virtual 3) on the XInput setup: Select / Confirm.
        p.live = pad(vec![3], [0.0; 6]);
        assert_eq!(p.reads(), vec!["Select / Confirm"]);
        // Confirm Button swapped: the same A is Cancel.
        p.swap = true;
        assert_eq!(p.reads(), vec!["Cancel"]);
        p.swap = false;
        // The left stick pushed up past the dead zone is Movement Up; inside it, nothing.
        p.live = pad(vec![], [0.0, 0.8, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(p.reads(), vec!["Movement Up"]);
        p.live = pad(vec![], [0.0, 0.2, 0.0, 0.0, 0.0, 0.0]);
        assert!(p.reads().is_empty());
        // The right stick left is Camera Left; the d-pad down is Menus Down.
        p.live = pad(vec![7], [0.0, 0.0, -0.9, 0.0, 0.0, 0.0]);
        assert_eq!(p.reads(), vec!["Camera Left", "Menus Down"]);
        // No pad: nothing.
        p.live = None;
        assert!(p.reads().is_empty());
    }

    #[test]
    fn rows_cover_padsin() {
        let mut seen = [0; 32];
        for (_, r) in rows() {
            seen[r.pos] += 1;
        }
        assert!(seen.iter().all(|&n| n == 1), "{seen:?}");
        let m = parse(gamepad::DEFAULT_PADSIN);
        let of = |label: &str| name(m[rows().find(|r| r.1.label == label).unwrap().1.pos]);
        assert_eq!(of("Select / Confirm"), "A");
        assert_eq!(of("Cancel"), "B");
        assert_eq!(of("Main Menu"), "X");
        assert_eq!(of("Active Window / Window Options"), "Y");
        assert_eq!(of("Autorun"), "LB");
        assert_eq!(of("Take Screenshot"), "RB");
        assert_eq!(of("Logout"), "Start");
        assert_eq!(of("Hide Menus"), "Back");
        assert_eq!(m[13], -33);
        assert_eq!(join(&m), gamepad::DEFAULT_PADSIN);
    }

    /// A button moves to the row it is given; a stick pushed up on Movement Up gives forward and back the left stick's
    /// Y axis inverted (up is positive in XInput, forward negative), as the default.
    #[test]
    fn assigning() {
        let mut m = parse(gamepad::DEFAULT_PADSIN);
        let r = |label: &str, group: &str| rows().find(|r| r.0 == group && r.1.label == label).unwrap().1;
        let cap = |pressed: Vec<u8>, axes: [f32; 4]| Capture { pressed, axes };
        // A (3) on Cancel: Select / Confirm loses it.
        assert!(assign(&mut m, r("Cancel", "Buttons"), &cap(vec![3], [0.0; 4]), true));
        assert_eq!((m[5], m[7]), (3, -1));
        // A button on Movement Up: Down lets go of the left stick too (it would still move forward).
        assert!(assign(&mut m, r("Up", "Movement"), &cap(vec![8], [0.0; 4]), true));
        assert_eq!((m[13], m[14]), (8, -1));
        // A stick on a button row does nothing.
        assert!(!assign(&mut m, r("Cancel", "Buttons"), &cap(vec![], [127.0, 0.0, 0.0, 0.0]), true));
        let mut m = vec![-1; 32];
        assert!(assign(&mut m, r("Up", "Movement"), &cap(vec![], [10.0, 127.0, 0.0, 0.0]), true));
        assert_eq!((m[13], m[14]), (-33, -33));
        // Right stick pushed right on Camera Right: lRx as is; pushed left on Camera Right: inverted.
        assert!(assign(&mut m, r("Right", "Camera"), &cap(vec![], [0.0, 0.0, 120.0, 0.0]), true));
        assert_eq!((m[19], m[20]), (35, 35));
        assert!(assign(&mut m, r("Right", "Camera"), &cap(vec![], [0.0, 0.0, -120.0, 0.0]), true));
        assert_eq!((m[19], m[20]), (-35, -35));
        // Under the push, and sticks in the combination map: nothing.
        assert!(!assign(&mut m, r("Up", "Menus"), &cap(vec![], [0.0, 50.0, 0.0, 0.0]), true));
        assert!(!assign(&mut m, r("Up", "Menus"), &cap(vec![], [0.0, 127.0, 0.0, 0.0]), false));
        // The pushes come out the right way through gamepad::read: forward (move Y -127) for the stick up.
        let s = join(&{
            let mut d = parse(gamepad::DEFAULT_PADSIN);
            assign(&mut d, r("Up", "Movement"), &cap(vec![], [0.0, -127.0, 0.0, 0.0]), true);
            d
        });
        let map = gamepad::PadMap::parse(&s);
        let up = |c: u8| if c == 2 { -127.0 } else { 0.0 };
        let v = gamepad::read(&map, &map, &gamepad::Device { buttons: &[], axis: &up }, 0, (false, false), 0.33).1;
        assert_eq!(v[3], -127.0, "stick pulled down, given as Up: it moves forward");
    }

    #[test]
    fn copy_assignment_fills_gaps() {
        let main = parse(gamepad::DEFAULT_PADSIN);
        let mut alt = parse(gamepad::DEFAULT_PADEXSIN);
        alt[0] = 3; // A on Autorun in the combination map.
        copy_assignment(&main, &mut alt);
        // Filling gaps never displaces an existing shortcut.
        assert_eq!((alt[7], alt[0], alt[5]), (-1, 3, 0));
        assert_eq!(alt[29], -1);
    }

    /// config.json's combination map counts alone, whatever the main map's source.
    #[test]
    fn combination_override_alone() {
        let cfg = crate::config::Config { gamepad_padexsin: "3".into(), ..Default::default() };
        let r = crate::padreg::Retail { padsin: Some("8".into()), padexsin: Some("9".into()), ..Default::default() };
        let s = gamepad::settings(&cfg, Some(&r));
        assert_eq!((s.padsin.as_str(), s.padexsin.as_str(), s.source, s.saved), ("8", "3", Source::Retail, true));
        let s = gamepad::settings(&cfg, None);
        assert_eq!((s.padexsin.as_str(), s.source), ("3", Source::Default));
    }

    #[test]
    fn menu_and_chat_assignments_leave_field_and_combo_intact() {
        let mut p = PadCfg::default();
        let field = p.maps();
        p.change_tab(2);
        p.row = 2;
        p.listening = Some(LISTEN);
        assert!(p.feed(&Capture { pressed: vec![11], ..Default::default() }, 0.1));
        assert_eq!((p.display_map()[0],p.display_map()[25]),(11,8));
        p.row = 0;
        p.clear();
        assert_eq!(p.display_map()[7], 3);
        p.change_tab(0);
        p.row = p.visible_rows().iter().position(|(_,r)| r.label=="Chat Box").unwrap();
        p.listening = Some(LISTEN);
        assert!(p.feed(&Capture { pressed: vec![15], ..Default::default() }, 0.1));
        assert_eq!(p.chat_box, Some(15));
        assert_eq!(p.maps(),field);
        p.clear();
        assert_eq!(p.chat_box,None);
        p.custom_binding(&CHAT,Some(3));
        assert_eq!(p.chat_box,None);
        assert!(p.save.is_none());
        assert!(p.bindings_dirty);
    }

    #[test]
    fn custom_menu_respects_confirm_preference() {
        let mut p = PadCfg::default();
        p.change_tab(2);
        p.custom_binding(&MENU[2], Some(1));
        p.swap = true;
        assert_eq!(p.display_map()[7],0);
        p.custom_binding(&MENU[0], Some(2));
        assert_eq!(p.display_map()[7],2);
        assert_eq!(parse(&p.menu_map)[5],2);
        p.swap = false;
        assert_eq!(p.display_map()[7],3);
        assert_eq!(p.display_map()[5],2);
        p.change_tab(0);
        p.clear();
        assert!(p.save.is_none());
    }

    #[test]
    fn swapped_field_edits_assign_the_displayed_button() {
        // Controller receives its active settings before input. Without them maps() returns factory defaults.
        let mut p = PadCfg { swap:true, ps:true, set:Some(gamepad::settings(&Default::default(),None)), ..Default::default() };
        assert_eq!(p.button_name(p.display_map()[7]),"Circle");
        p.listening = Some(LISTEN);
        assert!(p.feed(&Capture {pressed:vec![3], ..Default::default()},0.01));
        let saved=parse(&p.save.as_ref().unwrap().0);
        assert_eq!((saved[5],saved[7]),(3,0));
        assert_eq!(p.button_name(p.display_map()[7]),"Cross");
        assert_eq!(p.button_name(p.display_map()[5]),"Circle");
    }

    #[test]
    fn window_state() {
        let mut p = PadCfg { dead: 33, ..Default::default() };
        p.set = Some(gamepad::settings(&crate::config::Config::default(), None));
        p.row = rows().position(|r| r.1.label == "Main Menu").unwrap();
        p.listening = Some(LISTEN);
        assert!(!p.feed(&Capture::default(), 1.0));
        assert_eq!(p.listening, Some(LISTEN - 1.0));
        assert!(p.feed(&Capture { pressed: vec![2], axes: [0.0; 4] }, 0.1));
        let (padsin, _, on, bg, dead) = p.save.clone().unwrap();
        assert_eq!((parse(&padsin)[6], parse(&padsin)[8], on, bg, dead), (2, -1, true, false, 33));
        assert_eq!(p.set.as_ref().unwrap().source, Source::Config);
        p.listening = Some(0.5);
        assert!(!p.feed(&Capture::default(), 1.0));
        assert!(p.listening.is_none());
    }
}
