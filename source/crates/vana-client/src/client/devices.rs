//! Separate physical control calibration from retail action assignments.
use super::gamepad::{DEFAULT_PADEXSIN, DEFAULT_PADSIN, Pad, Settings, Source};
use crate::{config::Config, padreg::Retail};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
#[repr(C)]
struct Sample {
    guid: [u8; 16],
    name: [u16; 260],
    buttons: [u8; 132],
    axes: [f32; 8],
    slot: u32,
}
const _: () = assert!(std::mem::size_of::<Sample>() == 704);
unsafe extern "C" {
    fn tx_pad_open() -> *mut std::ffi::c_void;
    fn tx_pad_close(r: *mut std::ffi::c_void);
    fn tx_pad_read(r: *mut std::ffi::c_void, out: *mut Sample) -> i32;
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Raw {
    pub id: String,
    pub name: String,
    pub keys: Vec<u8>,
    pub axes: [f32; 8],
    pub kind: Mode,
}
fn guid(bytes: [u8; 16]) -> String {
    [3, 2, 1, 0, 5, 4, 7, 6, 8, 9, 10, 11, 12, 13, 14, 15].iter().map(|&i| format!("{:02x}", bytes[i])).collect()
}
fn compatible(raw: &Raw, r: &Retail) -> bool {
    raw.kind == Mode::Direct
        && r.padguid.as_deref().filter(|s| !s.trim().is_empty()).is_none_or(|s| {
            let id = s.chars().filter(char::is_ascii_hexdigit).collect::<String>();
            raw.id[3..].eq_ignore_ascii_case(&id)
        })
}
impl Sample {
    fn raw(&self) -> Raw {
        let (id, name, kind) = if self.slot != 0 {
            (format!("xi:{}", self.slot), format!("XInput slot {}", self.slot), Mode::Xbox)
        } else {
            let n = self.name.iter().position(|v| *v == 0).unwrap_or(self.name.len());
            (format!("di:{}", guid(self.guid)), String::from_utf16_lossy(&self.name[..n]), Mode::Direct)
        };
        Raw {
            id,
            name,
            kind,
            axes: self.axes,
            keys: self.buttons.iter().enumerate().filter_map(|(i, &v)| (v != 0).then_some(i as u8)).collect(),
        }
    }
}
type Feed = Arc<Mutex<Option<(Instant, Vec<Raw>)>>>;
fn start() -> Feed {
    let feed: Feed = Arc::default();
    let weak = Arc::downgrade(&feed);
    let _ = std::thread::Builder::new().name("controller".into()).spawn(move || {
        // SAFETY: one worker owns the reader. The native function fills at most
        // eight DI and four XI records. Sample contains only integer/float fields.
        let r = unsafe { tx_pad_open() };
        if r.is_null() {
            return;
        }
        let mut samples: [Sample; 12] = unsafe { std::mem::zeroed() };
        while weak.strong_count() != 0 {
            let count = unsafe { tx_pad_read(r, samples.as_mut_ptr()) } as usize;
            let Some(shared) = weak.upgrade() else { break };
            if let Ok(mut guard) = shared.lock() {
                *guard = Some((Instant::now(), samples[..count].iter().map(Sample::raw).collect()));
            }
            drop(shared);
            std::thread::sleep(Duration::from_millis(if count == 0 { 100 } else { 6 }));
        }
        unsafe { tx_pad_close(r) }
    });
    feed
}

#[derive(Serialize, Deserialize, Default, Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Auto,
    Xbox,
    Direct,
}
impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Automatic",
            Self::Xbox => "XInput",
            Self::Direct => "DirectInput",
        }
    }
}
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Store {
    pub mode: Mode,
    pub preferred: String,
    pub profiles: BTreeMap<String, Profile>,
}
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Profile {
    pub layout: u8,
    pub bindings: Option<Bindings>,
    pub actions: Option<(String, String)>,
    pub retail: bool,
    pub dead: Option<f32>,
    pub threshold: Option<[f32; 2]>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Bind {
    Button(u8),
    Axis(usize, f32, f32),
}
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Bindings(pub [Option<Bind>; 20]);
pub const AXES: [&str; 8] = ["X", "Y", "Z", "Rx", "Ry", "Rz", "S1", "S2"];
pub const LABEL: [&str; 20] = [
    "Circle / B",
    "Square / X",
    "Triangle / Y",
    "Cross / A",
    "D-pad right",
    "D-pad left",
    "D-pad up",
    "D-pad down",
    "L1 / LB",
    "L2 / LT",
    "Left stick click",
    "R1 / RB",
    "R2 / RT",
    "Right stick click",
    "Start / Options",
    "Select / Back",
    "Left stick right",
    "Left stick up",
    "Right stick right",
    "Right stick up",
];
const STEPS: [usize; 20] = [3, 0, 1, 2, 4, 5, 6, 7, 8, 11, 15, 14, 10, 13, 16, 17, 18, 19, 9, 12];
impl Bind {
    fn value(&self, r: &Raw) -> f32 {
        match *self {
            Self::Button(n) => {
                if r.keys.contains(&n) {
                    1.
                } else {
                    0.
                }
            }
            Self::Axis(i, rest, span) => {
                r.axes.get(i).filter(|_| span.abs() > 0.05).map_or(0., |v| ((v - rest) / span).clamp(-1., 1.))
            }
        }
    }
    fn conflicts(&self, other: &Self, split: bool) -> bool {
        match (self, other) {
            (Self::Button(a), Self::Button(b)) => a == b,
            (Self::Axis(a, _, s), Self::Axis(b, _, t)) => a == b && (!split || s * t > 0.),
            _ => false,
        }
    }
}
impl Bindings {
    fn xbox() -> Self {
        Self(std::array::from_fn(|i| {
            Some(match i {
                9 => Bind::Axis(4, 0., 1.),
                12 => Bind::Axis(5, 0., 1.),
                16.. => Bind::Axis(i - 16, 0., 1.),
                _ => Bind::Button(i as u8),
            })
        }))
    }
    fn pad(&self, r: &Raw, threshold: [f32; 2]) -> Pad {
        let mut p = Pad::default();
        for (i, b) in self.0.iter().enumerate() {
            let Some(b) = b else { continue };
            let v = b.value(r);
            if i >= 16 {
                p.axes[i - 16] = v;
                continue;
            }
            let limit = if i == 9 || i == 12 {
                let k = usize::from(i == 12);
                p.axes[4 + k] = v.max(0.);
                threshold[k].clamp(0.05, 0.95)
            } else {
                0.5
            };
            if v >= limit {
                p.buttons.push(i as u8);
            }
        }
        p
    }
    // Translate retail DI button indices only when every assignment can
    // be represented. Never guess what an unrecognized POV/slider code means.
    fn translate(&self, line: &str) -> Option<String> {
        let mut out = Vec::new();
        for t in line.split([',', ' ']).filter(|s| !s.is_empty()) {
            let n = t.trim().parse::<i32>().ok()?;
            let v = match n {
                -1 => -1,
                0..=31 => self.0[..16].iter().position(|b| *b == Some(Bind::Button(n as u8)))? as i32,
                _ => {
                    let axis = n.unsigned_abs().checked_sub(32)? as usize;
                    let mut found = None;
                    for (i, b) in self.0[16..].iter().enumerate() {
                        if let Some(Bind::Axis(k, _, s)) = b
                            && *k == axis
                        {
                            found = Some([32, 33, 35, 36][i] * n.signum() * if *s < 0. { -1 } else { 1 });
                        }
                    }
                    found?
                }
            };
            out.push(v.to_string());
        }
        (out.len() == 32).then(|| out.join(","))
    }
}
#[derive(Default)]
pub struct Wizard {
    pub begin_when_released: bool,
    cancel_since: Option<std::time::Instant>,
    pub index: usize,
    pub map: Bindings,
    rest: Option<[f32; 8]>,
    released: bool,
    pub message: String,
    candidate: Option<Bind>,
    pub id: String,
}
impl Wizard {
    pub fn new(id: String) -> Self {
        Self { id, ..Default::default() }
    }
    pub fn step(&self) -> Option<usize> {
        STEPS.get(self.index).copied()
    }
    pub fn neutral(&mut self, r: &Raw) {
        if r.keys.is_empty() {
            self.rest = Some(r.axes);
            self.released = true;
            self.message.clear()
        } else {
            self.message = "Release all buttons first.".into()
        }
    }
    pub fn started(&self) -> bool {
        self.rest.is_some()
    }
    pub fn skip(&mut self) {
        if self.index < 20 {
            self.index += 1;
            self.candidate = None;
            self.released = false;
            self.message.clear();
        }
    }
    pub fn preview(&self, r: &Raw) -> Pad {
        self.map.pad(r, [0.2; 2])
    }
    pub fn undo(&mut self) {
        self.index = self.index.saturating_sub(1);
        self.map.0[STEPS[self.index]] = None;
        self.candidate = None;
        self.released = false;
        self.message.clear();
    }
    pub fn feed(&mut self, r: &Raw) {
        if self.id != r.id {
            return;
        }
        if self.begin_when_released && r.keys.is_empty() {
            self.begin_when_released = false;
            self.neutral(r);
        }
        let (Some(rest), Some(step)) = (self.rest, self.step()) else { return };
        let (axis, delta) = r
            .axes
            .iter()
            .zip(rest)
            .enumerate()
            .map(|(i, (v, b))| (i, *v - b))
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .unwrap();
        if r.keys.is_empty() && delta.abs() < 0.22 {
            self.released = true;
            if let Some(b) = self.candidate.take() {
                self.map.0[step] = Some(b);
                self.index += 1;
                self.message.clear();
            }
            return;
        }
        if !self.released {
            return;
        }
        let trigger = matches!(step, 9 | 12);
        let input = if (trigger || step >= 16) && delta.abs() > 0.55 {
            Bind::Axis(axis, rest[axis], delta)
        } else if step < 16 && r.keys.len() == 1 {
            Bind::Button(r.keys[0])
        } else {
            return;
        };
        if self
            .map
            .0
            .iter()
            .enumerate()
            .any(|(i, b)| b.as_ref().is_some_and(|b| b.conflicts(&input, trigger && matches!(i, 9 | 12))))
        {
            self.released = false;
            self.candidate = None;
            self.message = "Already assigned. Release and try again.".into();
            return;
        }
        match (&self.candidate, &input) {
            (Some(Bind::Axis(_, _, s)), Bind::Axis(_, _, d)) if s.abs() >= d.abs() => return,
            (Some(Bind::Axis(..)), Bind::Button(_)) => return,
            _ => {}
        }
        self.candidate = Some(input);
        self.message = "Detected. Release to continue.".into();
    }
}

#[derive(Default)]
pub struct Runtime {
    pub inspecting: bool,
    feed: Option<Feed>,
    loaded: bool,
    pub store: Store,
    pub raw: Option<Raw>,
    pub list: Vec<Raw>,
    pub detected: String,
    pub warning: String,
    previous: Vec<Raw>,
    last: String,
    pub effective: Option<Settings>,
    pub dead: Option<f32>,
}
fn select<'a>(store: &Store, list: &'a [Raw], last: &str) -> Option<&'a Raw> {
    let eligible = |r: &&Raw| store.mode == Mode::Auto || store.mode == r.kind;
    let mut all = list.iter().filter(eligible);
    if !store.preferred.is_empty() {
        return all.find(|r| r.id == store.preferred);
    }
    all.clone().find(|r| r.id == last).or_else(|| all.clone().find(|r| r.kind == Mode::Xbox)).or_else(|| all.next())
}
fn retail_maps(retail: &Retail, b: &Bindings) -> Option<(String, String)> {
    let main = b.translate(retail.padsin.as_deref()?)?;
    let alt = match retail.padexsin.as_deref() {
        None | Some("") => String::new(),
        Some(s) => b.translate(s)?,
    };
    Some((main, alt))
}
impl Runtime {
    pub fn load(&mut self, cfg: &Config) {
        if !self.loaded {
            self.store = serde_json::from_value(cfg.controller_devices.clone()).unwrap_or_default();
            self.loaded = true;
        }
    }
    pub fn profile(&self) -> Option<&Profile> {
        self.store.profiles.get(&self.raw.as_ref()?.id)
    }
    pub fn poll(&mut self, cfg: &Config, legacy: Option<Pad>, native_ps: bool) -> Option<Pad> {
        self.load(cfg);
        // The existing controller stack is the fast path. Only inspect a second
        // API while configuring a pad, resolving a profile or missing input.
        if !self.inspecting
            && self.store.mode == Mode::Auto
            && self.store.preferred.is_empty()
            && self.store.profiles.is_empty()
            && legacy.is_some()
        {
            self.feed = None;
            self.raw = None;
            self.list.clear();
            self.previous.clear();
            self.last.clear();
            return legacy;
        }
        let feed = self.feed.get_or_insert_with(start);
        if let Ok(mut lock) = feed.lock() {
            if let Some((at, _)) = &*lock
                && at.elapsed() > Duration::from_millis(350)
            {
                *lock = None;
            }
            self.list = lock.as_ref().map(|(_, v)| v.clone()).unwrap_or_default();
        }
        if self.list != self.previous {
            for r in &self.list {
                if let Some(old) = self.previous.iter().find(|o| o.id == r.id)
                    && (r.keys.iter().any(|k| !old.keys.contains(k))
                        || r.axes.iter().zip(old.axes).any(|(a, b)| (a - b).abs() > 0.35))
                {
                    self.last = r.id.clone();
                }
            }
            self.previous.clone_from(&self.list);
        }
        self.raw = select(&self.store, &self.list, &self.last).cloned();
        self.detected.clear();
        if self.store.mode == Mode::Auto
            && self.store.preferred.is_empty()
            && native_ps
            && self.raw.as_ref().is_none_or(|r| r.kind != Mode::Xbox)
            && self.profile().is_none_or(|p| p.bindings.is_none())
        {
            self.raw = None;
            self.detected = "PlayStation HID".into();
            return legacy;
        }
        let Some(raw) = &self.raw else {
            if self.store.mode == Mode::Auto && self.store.preferred.is_empty() && legacy.is_some() {
                self.detected = "System mapping".into();
                return legacy;
            }
            self.detected = "Waiting for controller".into();
            return None;
        };
        let p = self.profile().cloned().unwrap_or_default();
        let threshold = p.threshold.unwrap_or([0.2; 2]);
        self.detected = raw.kind.label().into();
        if let Some(b) = &p.bindings {
            return Some(b.pad(raw, threshold));
        }
        if self.store.mode == Mode::Auto && self.store.preferred.is_empty() && legacy.is_some() && p.threshold.is_none() && raw.kind != Mode::Xbox
        {
            self.detected = format!("{} device · system mapping", raw.kind.label());
            return legacy;
        }
        if raw.kind == Mode::Xbox {
            return Some(Bindings::xbox().pad(raw, threshold));
        }

        self.detected = "DirectInput · setup needed".into();
        None
    }
    pub fn apply(&mut self, s: &mut Settings, retail: Option<&Retail>) {
        self.warning.clear();
        let p = self.profile().cloned().unwrap_or_default();
        self.dead = p.dead;
        if let Some((main, alt)) = p.actions {
            s.padsin = main;
            s.padexsin = alt;
            s.source = Source::Config;
            s.saved = true;
        } else if (matches!(s.source, Source::Retail) || p.retail)
            && let Some(r) = retail
            && r.mode(5) == Some(false)
        {
            if let Some((main, alt)) = p
                .bindings
                .as_ref()
                .filter(|_| self.raw.as_ref().is_some_and(|v| compatible(v, r)))
                .and_then(|b| retail_maps(r, b))
            {
                s.padsin = main;
                s.padexsin = alt;
                s.source = Source::Retail;
                s.saved = false;
            } else {
                self.warning =
                    "Retail DirectInput assignments need a matching calibration. Using standard actions.".into();
                s.padsin = DEFAULT_PADSIN.into();
                s.padexsin = DEFAULT_PADEXSIN.into();
                s.source = Source::Default;
            }
        } else if p.retail
            && let Some(r) = retail
            && let Some(map) = &r.padsin
        {
            s.padsin = map.clone();
            s.padexsin = r.padexsin.clone().unwrap_or_default();
            s.source = Source::Retail;
            s.saved = false;
        }
        self.effective = Some(s.clone());
    }
}
#[derive(Default)]
pub struct Panel {
    pub page: bool,
    pub store: Store,
    pub list: Vec<Raw>,
    pub raw: Option<Raw>,
    pub detected: String,
    pub warning: String,
    pub wizard: Option<Wizard>,
    pub dirty: bool,
    pub status: String,
    pub reset: bool,
}
impl Panel {
    pub fn sync(&mut self, cfg: &mut Config, rt: &mut Runtime, save: &mut bool) {
        rt.load(cfg);
        if self.dirty {
            self.dirty = false;
            rt.store = self.store.clone();
            cfg.controller_devices = serde_json::to_value(&rt.store).expect("serializable profile");
            *save = true;
        } else {
            self.store.clone_from(&rt.store);
        }
        if self.raw.as_ref().map(|r| &r.id) != rt.raw.as_ref().map(|r| &r.id) {
            self.reset = false;
            self.status.clear();
        }
        self.list.clone_from(&rt.list);
        self.raw.clone_from(&rt.raw);
        self.detected.clone_from(&rt.detected);
        self.warning.clone_from(&rt.warning);
        if let Some(w) = self.wizard.as_mut() {
            if let Some(raw) = self.raw.as_ref().filter(|r| r.id == w.id) {
                if w.started() && w.step().is_some() && raw.keys.len() >= 3 {
                    if w.cancel_since.get_or_insert_with(std::time::Instant::now).elapsed().as_secs() >= 2 {
                        self.wizard = None;
                        self.status = "Calibration canceled. Your previous profile is unchanged.".into();
                    }
                    return;
                }
                w.cancel_since = None;
                w.feed(raw)
            } else {
                self.wizard = None;
                self.status = "Controller changed. Previous setup kept.".into()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn raw() -> Raw {
        Raw { id: "di:abc".into(), kind: Mode::Direct, ..Default::default() }
    }
    #[test]
    fn wizard_waits_for_begin_button_release() {
        let mut r = raw();
        let mut w = Wizard::new(r.id.clone());
        r.keys.push(0);
        w.begin_when_released=true;
        w.feed(&r);
        assert!(!w.started());
        r.keys.clear();
        w.feed(&r);
        assert!(w.started());
        assert_eq!(w.index,0);
    }
    #[test]
    fn mayflash_style_reordering() {
        let mut r = raw();
        r.axes[2] = -1.;
        r.axes[5] = 1.;
        let mut w = Wizard::new(r.id.clone());
        w.neutral(&r);
        let buttons = [1, 0, 3, 2, 128, 129, 130, 131, 4, 99, 8, 5, 99, 9, 11, 10];
        for step in STEPS {
            let mut a = r.clone();
            match step {
                9 => a.axes[2] = 1.,
                12 => a.axes[5] = -1.,
                16 => a.axes[0] = 1.,
                17 => a.axes[1] = -1.,
                18 => a.axes[3] = 1.,
                19 => a.axes[4] = -1.,
                _ => a.keys.push(buttons[step]),
            }
            w.feed(&a);
            w.feed(&a);
            assert_eq!(w.step(), Some(step));
            w.feed(&r);
        }
        assert_eq!(w.step(), None);
        for i in [10, 13, 14, 15, 3, 4, 6] {
            r.keys = vec![buttons[i]];
            assert_eq!(w.preview(&r).buttons, vec![i as u8]);
        }
        r.keys.clear();
        r.axes[5] = -1.;
        assert_eq!(w.preview(&r).buttons, vec![12]);
        r.axes[2] = 1.;
        assert_eq!(w.preview(&r).buttons, vec![9, 12]);
        r.axes[5] = 1.;
        assert_eq!(w.preview(&r).buttons, vec![9]);
        r.axes[1] = -0.6;
        assert_eq!(w.preview(&r).axes[1], 0.6);
        w.undo();
        assert_eq!(w.step(), Some(12));
    }
    #[test]
    fn rejects_duplicates_and_other_devices() {
        let mut r = raw();
        let mut w = Wizard::new(r.id.clone());
        w.neutral(&r);
        for _ in 0..2 {
            r.keys = vec![4];
            w.feed(&r);
            r.keys.clear();
            w.feed(&r);
        }
        assert_eq!(w.index, 1);
        r.id = "unrelated".into();
        r.keys = vec![5];
        w.feed(&r);
        r.keys.clear();
        w.feed(&r);
        assert_eq!(w.index, 1);
    }
    #[test]
    fn opposite_split_trigger_and_digital() {
        let mut r = raw();
        let mut b = Bindings::default();
        b.0[9] = Some(Bind::Axis(5, 0., 1.));
        b.0[12] = Some(Bind::Axis(5, 0., -1.));
        r.axes[5] = -0.5;
        assert_eq!(b.pad(&r, [0.2, 0.3]).buttons, vec![12]);
        assert!(b.pad(&r, [0.2, 0.6]).buttons.is_empty());
        b.0[9] = Some(Bind::Button(6));
        r.keys.push(6);
        assert_eq!(b.pad(&r, [0.2, 0.3]).buttons, vec![9, 12]);
    }
    #[test]
    fn retail_directinput_guard() {
        let mut r =
            Retail { padmode: Some("1,1,0,0,0,0".into()), padsin: Some(DEFAULT_PADSIN.into()), ..Default::default() };
        let mut b = Bindings::xbox();
        b.0[9] = Some(Bind::Button(9));
        b.0[12] = Some(Bind::Button(12));
        b.0[10] = Some(Bind::Button(15));
        b.0[15] = Some(Bind::Button(10));
        // Z is absent from the stick pair on this DI layout. Do not
        // silently import Rx/Ry with XInput's compact LX/LY/RX/RY indices.
        assert!(retail_maps(&r, &b).is_none());
        b.0[18] = Some(Bind::Axis(3, 0., 1.));
        b.0[19] = Some(Bind::Axis(4, 0., 1.));
        let (s, _) = retail_maps(&r, &b).unwrap();
        assert_eq!(s.split(',').nth(4), Some("15"));
        r.padsin = Some("bogus".into());
        assert!(retail_maps(&r, &b).is_none());
        r.padguid = Some("{55DDF31E-8F9C-11F1-8001-000044455354}".into());
        assert!(!compatible(&raw(), &r));
        let mut a = raw();
        a.id = format!(
            "di:{}",
            guid([0x1e, 0xf3, 0xdd, 0x55, 0x9c, 0x8f, 0xf1, 0x11, 0x80, 1, 0, 0, 0x44, 0x45, 0x53, 0x54])
        );
        assert!(compatible(&a, &r));
    }
    #[test]
    fn selection_and_profiles() {
        let a = raw();
        let x = Raw { kind: Mode::Xbox, id: "xi:1".into(), ..Default::default() };
        let list = [a.clone(), x];
        let mut s = Store::default();
        assert_eq!(select(&s, &list, "").unwrap().kind, Mode::Xbox);
        assert_eq!(select(&s, &list, &a.id), Some(&a));
        s.mode = Mode::Direct;
        assert_eq!(select(&s, &list, "xi:1"), Some(&a));
        s.preferred = a.id.clone();
        assert!(select(&s, &list[1..], "").is_none());
        s.profiles.entry(a.id.clone()).or_default().bindings = Some(Bindings::xbox());
        assert_eq!(serde_json::from_str::<Store>(&serde_json::to_string(&s).unwrap()).unwrap(), s);
    }
    #[test]
    fn auto_preserves_existing_input_and_manual_mode_never_falls_through() {
        let cfg = Config::default();
        let mut rt = Runtime::default();
        let legacy = Pad { buttons: vec![2], ..Default::default() };
        assert_eq!(rt.poll(&cfg, Some(legacy.clone()), false).unwrap().buttons, vec![2]);
        assert!(rt.feed.is_none());
        rt.store.mode = Mode::Direct;
        rt.feed = Some(Arc::new(Mutex::new(Some((Instant::now(), vec![raw()])))));
        assert!(rt.poll(&cfg, Some(legacy.clone()), false).is_none());
        rt.store.mode = Mode::Xbox;
        assert!(rt.poll(&cfg, Some(legacy), false).is_none());
    }
    #[test]
    fn save_reconnect_and_cancel() {
        let mut cfg = Config::default();
        let mut rt = Runtime::default();
        let mut p = Panel::default();
        rt.raw = Some(raw());
        let mut save = false;
        p.sync(&mut cfg, &mut rt, &mut save);
        p.store.profiles.insert(
            raw().id,
            Profile { layout: 2, threshold: Some([0.4, 0.6]), bindings: Some(Bindings::xbox()), ..Default::default() },
        );
        p.dirty = true;
        p.sync(&mut cfg, &mut rt, &mut save);
        assert!(save);
        let mut restored = Runtime::default();
        restored.load(&cfg);
        restored.raw = Some(raw());
        assert_eq!(restored.profile().unwrap().threshold, Some([0.4, 0.6]));
        p.wizard = Some(Wizard::new(raw().id));
        save = false;
        rt.raw = None;
        p.sync(&mut cfg, &mut rt, &mut save);
        assert!(!save && p.wizard.is_none());
        assert_eq!(restored.store, rt.store);
    }
    #[test]
    fn windows_reader_smoke() {
        unsafe {
            let r = tx_pad_open();
            assert!(!r.is_null());
            let mut s: [Sample; 12] = std::mem::zeroed();
            let n = tx_pad_read(r, s.as_mut_ptr());
            assert!((0..=12).contains(&n));
            eprintln!("Windows controller count: {n}");
            for a in &s[..n as usize] {
                assert!(a.raw().axes.iter().all(|v| v.is_finite()))
            }
            tx_pad_close(r)
        }
    }
}
