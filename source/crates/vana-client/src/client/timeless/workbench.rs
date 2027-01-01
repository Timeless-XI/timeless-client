// Drafts live only while this character creator is open. A/B retail
// variants share their HD style's draft. Never store names or account data.
use super::Settings;
use std::collections::BTreeMap;
type Key = (u8, u16);
fn key(r: u8, f: u16) -> Key {
    (r, f & !1)
}
#[derive(Default)]
pub(crate) struct Session {
    drafts: BTreeMap<Key, Draft>,
    pub light: u8,
    pub compare: bool,
    pub palette: Option<Palette>,
}
#[derive(Default)]
pub(crate) struct Draft {
    last: Option<Settings>,
    past: Vec<Settings>,
    future: Vec<Settings>,
    pub pin: Option<Settings>,
    dragging: bool,
}
#[derive(Clone)]
pub(crate) struct Palette {
    hair: [u8; 3],
    eyes: [u8; 3],
    lips: Option<[u8; 3]>,
    tip: [u8; 3],
    duo: bool,
    origin: (u8,u8),
    center: f32,
    blend: f32,
}
impl Palette {
    pub fn from(s: &Settings, source: super::super::looks::Has) -> Self {
        Self {
            hair: s.hair,
            eyes: s.eyes,
            lips: source.lips.then_some(s.lips),
            tip: s.tip,
            duo: s.two_tone,
            origin: (source.race,source.style),
            center: s.tip_start,
            blend: s.tip_blend,
        }
    }
    pub fn apply(&self, s: &mut Settings, has: super::super::looks::Has) {
        s.hair = self.hair;
        if (has.race, has.style) != (1, 5) {
            s.tip = self.tip;
            s.two_tone = self.duo && super::super::looks::TWO_TONE;
            if s.two_tone {
                // Preserve hand-set transitions on this style. On a
                // different cut, follow its own lock lengths.
                s.tip_start=if self.origin==(has.race,has.style) {
                    self.center.clamp(0.15,0.95)
                } else { super::super::looks::gradient_center(has) };
                s.tip_blend = self.blend.clamp(0.14, 0.45);
            }
        }
        if has.iris {
            s.eyes = self.eyes;
        }
        if has.lips
            && let Some(lips) = self.lips
        {
            s.lips = lips;
        }
    }
}
fn normalized(s: &Settings) -> Settings {
    let mut v = s.clone();
    v.retail = false;
    while v.mark_levels.last() == Some(&None) {
        v.mark_levels.pop();
    }
    while v.mark_colours.last() == Some(&None) {
        v.mark_colours.pop();
    }
    v
}
impl Session {
    pub fn draft(&mut self, r: u8, f: u16) -> &mut Draft {
        self.drafts.entry(key(r, f)).or_default()
    }
    pub fn restore(&self, r: u8, f: u16) -> Option<Settings> {
        self.drafts.get(&key(r, f))?.last.clone()
    }
    pub fn pinned(&self, r: u8, f: u16) -> Option<Settings> {
        self.drafts.get(&key(r, f))?.pin.clone()
    }
    pub fn edited(&self, r: u8, f: u16) -> bool {
        self.drafts
            .get(&key(r, f))
            .is_some_and(|d| !d.past.is_empty() || d.pin.is_some())
    }
}
impl Draft {
    pub fn record(&mut self, s: &Settings, down: bool) {
        let v = normalized(s);
        if self.last.as_ref() != Some(&v) {
            if !self.dragging {
                if let Some(old) = self.last.take() {
                    if self.past.len() >= 32 {
                        self.past.remove(0);
                    }
                    self.past.push(old);
                }
            }
            self.last = Some(v);
            self.future.clear();
            self.dragging = down;
        }
        if !down {
            self.dragging = false;
        }
    }
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    pub fn step(&mut self, s: &mut Settings, redo: bool) {
        let (src, dst) = if redo {
            (&mut self.future, &mut self.past)
        } else {
            (&mut self.past, &mut self.future)
        };
        if let Some(value) = src.pop() {
            dst.push(normalized(s));
            self.last = Some(value.clone());
            *s = value;
            self.dragging = false;
        }
    }
}
#[cfg(test)]
mod workbench_tests {
    use super::*;
    #[test]
    fn visits_are_isolated() {
        let mut book = Session::default();
        for race in 1..=8 {
            for style in 0..8 {
                let mut s = Settings::default();
                s.eyes = [race, style, 99];
                s.retail = true;
                book.draft(race, 2 * style as u16).record(&s, false);
            }
        }
        for race in 1..=8 {
            for style in 0..8 {
                let s = book.restore(race, 2 * style as u16 + 1).unwrap();
                assert!(!s.retail);
                assert_eq!(s.eyes, [race, style, 99]);
            }
        }
        assert!(Session::default().restore(1, 0).is_none());
    }
    #[test]
    fn drag_undo_and_branch() {
        let mut d = Draft::default();
        let mut s = Settings::default();
        let old = s.clone();
        d.record(&s, false);
        s.mark_colours.resize(40, None);
        d.record(&s, false);
        assert!(!d.can_undo());
        for x in 1..100 {
            s.eyes = [x, 5, 6];
            d.record(&s, true);
        }
        d.record(&s, false);
        assert_eq!(d.past.len(), 1);
        d.step(&mut s, false);
        assert_eq!(normalized(&s), normalized(&old));
        d.step(&mut s, true);
        assert_eq!(s.eyes, [99, 5, 6]);
        d.step(&mut s, false);
        s.blush = 0.83;
        d.record(&s, false);
        assert!(!d.can_redo());
        for x in 0..45 {
            s.hair = [x, 7, 22];
            d.record(&s, false);
        }
        assert_eq!(d.past.len(), 32);
    }
}
