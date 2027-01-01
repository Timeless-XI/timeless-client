//! Per-character job snapshots. All previews are inert, including imported macros.
use super::*;
use std::{
    io::{self, Read, Write},
    path::Path,
};
const MAX: usize = 1024 * 1024;

#[derive(Default)]
pub struct Library {
    pub tab: usize,
    pub preset: usize,
    pub confirm: Option<(String, Instant)>,
    pub preview: Option<Shared>,
    pub local: bool,
    pub include_pad: bool,
    pub scope: Scope,
    pub conflict: Option<(usize, u8)>,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Scope {
    pub skip_keys: bool,
    pub pad: bool,
    pub replace: bool,
}
pub const NAMES: [&str; 3] = ["Solo", "Party", "Custom"];

pub fn bind(looks: &mut [BarLook; BARS], bar: usize, key: u8, swap: bool) {
    let previous = key_set(looks, bar);
    let mut give = if swap && previous != key && !(0..BARS).any(|b| b != bar && key_set(looks, b) == previous) {
        previous
    } else {
        NO_KEYS
    };
    for b in 0..BARS {
        if key != NO_KEYS && b != bar && key_set(looks, b) == key {
            looks[b].keys = Some(give);
            give = NO_KEYS;
        }
    }
    looks[bar].keys = Some(key);
}

fn atomic_write(path: &Path, data: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension(format!(
        "{}.{}.tmp",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()
    ));
    let mut file = std::fs::OpenOptions::new().create_new(true).write(true).open(&tmp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        if std::fs::read(&tmp)? != data {
            return Err(io::Error::other("Verification failed"));
        }
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result
}

impl Shared {
    fn valid(&self) -> bool {
        self.v == 1
            && self.rows.len() == ROWS
            && self.rows.iter().all(|r| r.len() == SLOTS)
            && self.pages.iter().all(|&p| p < PAGES)
            && self
                .rows
                .iter()
                .flatten()
                .chain(self.pad.iter().flat_map(|j| j.sets.iter().flatten().chain(j.ex.iter())))
                .flatten()
                .all(|s| match s {
                    Slot::Gear { pieces, name } => {
                        pieces.len() <= 16 && pieces.iter().all(|(slot, _)| *slot < 16) && name.len() <= 256
                    }
                    Slot::Macro { name, lines, icon } => {
                        name.len() <= 256
                            && lines.len() <= MACRO_LINES
                            && lines.iter().all(|l| l.len() <= 512 && !l.contains(['\r', '\n', '\0']))
                            && icon.as_ref().is_none_or(|i| i.len() <= 256)
                    }
                    Slot::Command { line } => line.len() <= 1024 && !line.contains(['\r', '\n', '\0']),
                    Slot::Misc { key } => key.len() <= 256,
                    _ => target_tag(s).is_none_or(|tag| tag.len() <= 64 && !tag.chars().any(char::is_control)),
                })
            && self.pad.as_ref().is_none_or(|j| {
                j.set < PAD_SETS
                    && j.ex.len() == PAD_SLOTS
                    && j.sets.len() == PAD_SETS
                    && j.sets.iter().all(|r| r.len() == PAD_SLOTS)
            })
    }
    pub fn has_pad(&self) -> bool {
        self.pad.is_some()
    }
    pub fn decode(code: &str) -> Result<Self, String> {
        if code.len() > 2 * MAX {
            return Err("Code too large.".into());
        }
        let raw = unb64(code.trim().strip_prefix(CODE).ok_or("Expected a TLXI1 code.")?).ok_or("Incomplete code.")?;
        let mut json = Vec::new();
        let mut d = flate2::read::DeflateDecoder::new(&raw[..]);
        Read::by_ref(&mut d).take(MAX as u64 + 1).read_to_end(&mut json).map_err(|_| "Damaged code.")?;
        if json.len() > MAX || d.total_in() != raw.len() as u64 {
            return Err("Invalid code length.".into());
        }
        let data: Self = serde_json::from_slice(&json).map_err(|_| "Invalid code. Copy the complete layout.")?;
        if !data.valid() {
            return Err("Unsupported version or incomplete layout.".into());
        }
        Ok(data)
    }
}

pub struct Plan {
    pub changes: Vec<(String, Option<Slot>, Option<Slot>)>,
    pub pages: bool,
    keys: Rows,
    pad: Option<PadJob>,
}
impl Plan {
    fn row(&mut self, label: String, dst: &mut [Option<Slot>], src: &[Option<Slot>], replace: bool) {
        for (i, (a, b)) in dst.iter_mut().zip(src).enumerate() {
            if a != b && (replace || a.is_none()) {
                self.changes.push((format!("{label} · {}", i + 1), a.clone(), b.clone()));
                *a = b.clone();
            }
        }
    }
}
impl Hotbar {
    pub(super) fn write_layout(&self, p: &Path) -> bool {
        match serde_json::to_vec_pretty(&self.file()).map_err(io::Error::other).and_then(|v| atomic_write(p, &v)) {
            Ok(()) => true,
            Err(e) => {
                log::error!("hotbar write {}: {e}", p.display());
                false
            }
        }
    }
    pub fn unsaved(&self) -> bool {
        self.unsaved.load(std::sync::atomic::Ordering::Relaxed)
    }
    pub(super) fn commit_layout(&mut self, before: SaveFile) -> Result<(), String> {
        let dirty = self.unsaved();
        self.save();
        if !self.unsaved() {
            return Ok(());
        }
        self.load(before);
        self.unsaved.store(dirty, std::sync::atomic::Ordering::Relaxed);
        Err("Save failed. No changes applied.".into())
    }
    fn snapshot(&self, include_pad: bool) -> Shared {
        let mine = self.jobs.get(&self.job).cloned().unwrap_or_default();
        let rows = (0..ROWS)
            .map(|r| if self.shared_on[r / PAGES] { self.shared[r].to_vec() } else { mine[r].to_vec() })
            .collect();
        Shared {
            v: 1,
            rows,
            pages: self.page,
            pad: include_pad.then(|| self.pad.get(&self.job).cloned().unwrap_or_else(|| PadJob::from_bars(&self.bars))),
        }
    }
    pub fn export(&self, pad: bool) -> Result<String, String> {
        let json = serde_json::to_vec(&self.snapshot(pad)).map_err(|_| "Cannot encode layout.")?;
        if json.len() > MAX {
            return Err("Layout too large to share.".into());
        }
        let mut z = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
        let bytes = z.write_all(&json).and_then(|_| z.finish()).map_err(|_| "Cannot compress layout.")?;
        Ok(format!("{CODE}{}", b64(&bytes)))
    }
    pub fn preset(&self, i: usize) -> Option<&Shared> {
        self.presets.get(&format!("{}-{i}", self.job))
    }
    pub fn save_preset(&mut self, i: usize) -> Result<(), String> {
        if self.job == 0 || i >= NAMES.len() {
            return Err("Select a job first.".into());
        }
        if self.preset(i).is_some() && !self.backup() {
            return Err("Backup failed. Preset preserved.".into());
        }
        let before = self.file();
        self.presets.insert(format!("{}-{i}", self.job), self.snapshot(true));
        self.commit_layout(before)
    }
    pub fn plan(&self, data: &Shared, scope: Scope) -> Result<Plan, String> {
        if !data.valid() || self.job == 0 {
            return Err("Layout or job unavailable.".into());
        }
        let mut keys = self.jobs.get(&self.job).cloned().unwrap_or_default();
        let mut plan = Plan { changes: Vec::new(), pages: false, keys: Default::default(), pad: None };
        if !scope.skip_keys {
            for (r, row) in keys.iter_mut().enumerate() {
                if !self.shared_on[r / PAGES] && !self.looks[r / PAGES].protected {
                    plan.row(format!("{} p{}", BAR_NAMES[r / PAGES], r % PAGES + 1), row, &data.rows[r], scope.replace);
                    plan.pages |= scope.replace && self.page[r / PAGES] != data.pages[r / PAGES];
                }
            }
        }
        plan.keys = keys;
        if scope.pad {
            let src = data.pad.as_ref().ok_or("No controller sets in this code.")?;
            let mut pad = self.pad.get(&self.job).cloned().unwrap_or_else(|| PadJob::from_bars(&self.bars));
            for (i, row) in pad.sets.iter_mut().enumerate() {
                plan.row(format!("Set {}", i + 1), row, &src.sets[i], scope.replace);
            }
            plan.row("Expanded".into(), &mut pad.ex, &src.ex, scope.replace);
            if scope.replace {
                plan.pages |= pad.set != src.set;
                pad.set = src.set;
            }
            plan.pad = Some(pad);
        }
        Ok(plan)
    }
    pub fn apply_layout(&mut self, data: &Shared, scope: Scope) -> Result<usize, String> {
        if self.locked {
            return Err("Unlock the bars first.".into());
        }
        let plan = self.plan(data, scope)?;
        if plan.changes.is_empty() && !plan.pages {
            return Err("No changes.".into());
        }
        if !self.backup() {
            return Err("Backup failed. No changes applied.".into());
        }
        let before = self.file();
        self.cancel_pending();
        self.picking = None;
        self.drag = None;
        self.carry = None;
        if !scope.skip_keys {
            self.jobs.insert(self.job, plan.keys);
            if scope.replace {
                for b in 0..BARS {
                    if !self.shared_on[b] && !self.looks[b].protected {
                        self.page[b] = data.pages[b];
                    }
                }
            }
        }
        if let Some(pad) = plan.pad {
            self.pad.insert(self.job, pad);
        }
        self.recasting = Default::default();
        self.refresh();
        self.commit_layout(before)?;
        Ok(plan.changes.len())
    }
    #[cfg(test)]
    pub(super) fn import_replace(&mut self, code: &str) -> Result<usize, String> {
        let mut data = Shared::decode(code)?;
        data.pages = self.page;
        self.apply_layout(&data, Scope { replace: true, ..Default::default() })
    }
}

impl Hotbar {
    pub fn can_undo(&self) -> bool {
        !self.locked && self.undo_slots.as_ref().is_some_and(|(old, new)| **new == self.bars && (0..BARS).all(|b| !self.looks[b].protected || old[b]==new[b]))
    }
    pub fn undo(&mut self) -> Result<String, String> {
        if !self.can_undo() {
            return Err("These pages have changed.".into());
        }
        let (old, new) = self.undo_slots.take().unwrap();
        let before = self.file();
        self.cancel_pending();
        for b in 0..BARS {
            if old[b] != new[b] {
                *self.store(b) = old[b].clone();
                self.recasting[b] = Default::default();
                self.ready_at[b] = Default::default();
            }
        }
        self.refresh();
        if let Err(e) = self.commit_layout(before) {
            self.undo_slots = Some((old, new));
            return Err(e);
        }
        Ok("Last keyboard edit undone.".into())
    }
    pub fn pending_pad_change(&self, view: usize, k: usize) -> Option<&Option<Slot>> {
        let (time, v, i, old, new) = self.pad_guard.as_ref()?;
        let j = self.pad.get(&self.job)?;
        (time.elapsed().as_secs() < 5 && *v == view && *i == k && j.get(view, k) == old.as_ref()).then_some(new)
    }
    pub(super) fn change_pad(&mut self, view: usize, k: usize, s: Option<Slot>) -> Result<bool, String> {
        if self.job == 0 || self.locked || view >= PAD_VIEWS || k >= 8 {
            return Err("Unlock the bars to assign a slot.".into());
        }
        let old = self.pad_job().get(view, k).cloned();
        if old == s {
            self.pad_guard = None;
            return Ok(true);
        }
        if old.is_some() && self.pending_pad_change(view, k) != Some(&s) {
            self.pad_guard = Some((Instant::now(), view, k, old, s));
            return Ok(false);
        }
        let before = self.file();
        self.pad_guard = None;
        self.cancel_bar(PAD_BAR + view, Some(k));
        self.pad_job().put(view, k, s);
        self.commit_layout(before)?;
        Ok(true)
    }
}

pub fn detail(w: &World, s: &Slot) -> String {
    let mut parts = Vec::new();
    if let Some(mp) = mp_cost(w, s) {
        let missing = w.vitals.map_or(0, |v| (mp as u32).saturating_sub(v.1));
        parts.push(if missing > 0 && why(w, s) == Some(Why::Mp) {
            format!("{mp} MP · need {missing} more")
        } else {
            format!("{mp} MP")
        });
    }
    if let Slot::Ability { id, .. } = s
        && let Some(i) = ability_index(w, *id)
        && let Some(a) = w.actions.as_ref().and_then(|db| db.abilities.get(i as usize))
    {
        let tp = match magic::ability_kind(a.kind) {
            4 => 1000,
            3 if a.tp != 255 => a.tp as u32,
            9 => a.tp16 as u32,
            _ => 0,
        };
        if tp > 0 {
            let missing = w.vitals.map_or(0, |v| tp.saturating_sub(v.2));
            parts.push(if missing > 0 && why(w, s) == Some(Why::Tp) {
                format!("{tp} TP · need {missing} more")
            } else {
                format!("{tp} TP")
            });
        }
    }
    if let Some(reason) = why(w, s)
        && !(matches!(reason, Why::Mp | Why::Tp) && !parts.is_empty())
    {
        parts.push(reason.text().to_owned());
    }
    if let Some(lv) = need_level(w, s) {
        parts.push(format!("Requires Lv. {lv}"));
    }
    if takes_target(s) {
        let tag = match s {
            Slot::Ability { to, .. } | Slot::Spell { to, .. } | Slot::Item { to, .. } => to.as_deref(),
            _ => None,
        };
        parts.push(format!("Target · {}", target_label(tag)));
    }
    parts.join("  ·  ")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bar() -> Hotbar {
        let mut h = Hotbar { scale: 1., opacity: 1., ..Default::default() };
        h.set_job(3);
        h
    }
    fn spell(id: u16) -> Option<Slot> {
        Some(Slot::Spell { id, to: Some("<me>".into()) })
    }
    #[test]
    fn private_presets_survive_reload_without_touching_shared_or_another_job() {
        let mut h = bar();
        h.set_page(1, 2);
        h.set(1, 8, spell(10));
        h.pad_job().set = 2;
        h.pad_job().put(3, 4, spell(13));
        h.save_preset(1).unwrap();
        h.set(1, 8, None);
        h.set_page(1, 0);
        h.pad_job().put(3, 4, None);
        h.pad_job().set = 0;
        h.toggle_shared(0);
        h.set(0, 0, spell(33));
        h.set_job(4);
        assert!(h.preset(1).is_none());
        h.set(1, 1, spell(28));
        let mut back = bar();
        back.load(serde_json::from_slice(&serde_json::to_vec(&h.file()).unwrap()).unwrap());
        let preset = back.preset(1).unwrap().clone();
        let scope = Scope { pad: true, replace: true, ..Default::default() };
        assert!(back.plan(&preset, scope).unwrap().pages);
        assert_eq!(back.apply_layout(&preset, scope), Ok(2));
        assert_eq!(back.page[1], 2);
        assert_eq!(back.bars[1][8], spell(10));
        assert_eq!(back.bars[0][0], spell(33));
        assert_eq!(back.pad_job().set, 2);
        assert_eq!(back.pad_job().get(3, 4), spell(13).as_ref());
        back.set_job(4);
        back.set_page(1, 0);
        assert_eq!(back.bars[1][1], spell(28));
    }
    #[test]
    fn default_import_fills_only_empty_private_slots() {
        let mut h = bar();
        h.set(0, 1, spell(3));
        h.set(1, 0, spell(1));
        h.set(2, 1, spell(2));
        h.pad_job().put(0, 3, spell(5));
        let mut dest = bar();
        dest.set(0, 1, spell(77));
        dest.toggle_shared(1);
        dest.pad_job().put(0, 3, spell(4));
        let data = Shared::decode(&h.export(true).unwrap()).unwrap();
        assert!(data.has_pad());
        assert!(!Shared::decode(&h.export(false).unwrap()).unwrap().has_pad());
        assert_eq!(dest.plan(&data, Scope::default()).unwrap().changes.len(), 1);
        assert!(dest.bars[2][1].is_none());
        assert_eq!(dest.apply_layout(&data, Scope::default()), Ok(1));
        assert_eq!(dest.bars[0][1], spell(77));
        assert!(dest.bars[1][0].is_none());
        assert_eq!(dest.bars[2][1], spell(2));
        assert_eq!(dest.pad_job().get(0, 3), spell(4).as_ref());
        let scope = Scope { pad: true, replace: true, skip_keys: true };
        dest.locked = true;
        assert!(dest.apply_layout(&data, scope).is_err());
        dest.locked = false;
        // Set 1 inherits Ctrl on LT and Alt on RT before this test assigns LT-left.
        let plan = dest.plan(&data, scope).unwrap();
        assert_eq!(
            plan.changes.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(),
            ["Set 1 · 1", "Set 1 · 4", "Set 1 · 10"]
        );
        assert_eq!(dest.apply_layout(&data, scope), Ok(3));
        assert_eq!(dest.pad_job().get(0, 0), spell(1).as_ref());
        assert_eq!(dest.pad_job().get(1, 1), spell(2).as_ref());
        assert_eq!(dest.bars[0][1], spell(77));
        assert_eq!(dest.pad_job().get(0, 3), spell(5).as_ref());
    }
    #[test]
    fn undo_is_scoped_to_shown_pages_and_active_job() {
        let mut h = bar();
        h.set(0, 1, spell(8));
        h.set(1, 2, spell(32));
        h.swap((0, 1), (1, 2));
        h.undo().unwrap();
        assert_eq!(h.bars[0][1], spell(8));
        assert_eq!(h.bars[1][2], spell(32));
        assert!(h.undo().is_err());
        h.copy((0, 1), (1, 2));
        h.set_page(1, 1);
        assert!(!h.can_undo());
        h.set(0, 1, None);
        h.set_job(4);
        assert!(!h.can_undo());
    }
    #[test]
    fn controller_confirm_is_bound_to_action_and_slot() {
        let mut h = bar();
        assert_eq!(h.change_pad(1, 3, spell(4)), Ok(true));
        assert_eq!(h.change_pad(1, 3, None), Ok(false));
        assert_eq!(h.change_pad(1, 3, spell(6)), Ok(false));
        assert_eq!(h.pad_job().get(1, 3), spell(4).as_ref());
        assert_eq!(h.change_pad(1, 3, spell(6)), Ok(true));
        assert_eq!(h.change_pad(1, 3, None), Ok(false));
        h.set_locked(true);
        assert!(h.change_pad(1, 3, None).is_err());
        h.set_locked(false);
        assert_eq!(h.change_pad(1, 3, None), Ok(false));
        assert_eq!(h.change_pad(1, 3, None), Ok(true));
        assert!(h.pad_job().get(1, 3).is_none());
    }
    #[test]
    fn preset_navigation_returns_one_level_at_a_time() {
        let mut h = bar();
        let mut data = h.snapshot(true);
        data.pad.as_mut().unwrap().ex[5] = Some(Slot::Gear { name: "Bad slot".into(), pieces: vec![(16, 5)] });
        assert!(!data.valid());
        data.pad = None;
        h.preset_book = Some(Library { tab: 3, preview: Some(data), ..Default::default() });
        assert!(h.back_from_presets());
        assert!(h.preset_book.as_ref().unwrap().preview.is_none());
        assert!(h.back_from_presets());
        assert!(!h.back_from_presets());
    }
    #[test]
    fn reject_truncated_and_unknown_layouts() {
        let h = bar();
        let mut data = h.snapshot(true);
        data.v = 2;
        assert!(!data.valid());
        data.v = 1;
        data.pad.as_mut().unwrap().ex.clear();
        assert!(!data.valid());
        data.pad = None;
        data.rows.pop();
        assert!(!data.valid());
        assert!(Shared::decode(&"A".repeat(MAX * 2 + 1)).is_err());
        let old = serde_json::json!({"v":1,"rows":h.snapshot(false).rows});
        assert!(serde_json::from_value::<Shared>(old).unwrap().valid());
    }
    #[test]
    fn deleted_macro_name_never_hijacks_old_slot() {
        let mut h = bar();
        let mut def = MacroDef { name: "Hello".into(), lines: vec!["/wave".into()], icon: None };
        h.save_macro(None, def.clone()).unwrap();
        let old = Some(def.slot());
        h.set(0, 3, old.clone());
        h.pad_job().put(3, 7, old.clone());
        assert_eq!(h.macro_uses("Hello"), 2);
        assert!(h.delete_macro("Hello"));
        def.lines = vec!["/bow".into()];
        h.save_macro(None, def.clone()).unwrap();
        assert_eq!(h.macro_uses("Hello"), 0);
        def.lines = vec!["/salute".into()];
        h.save_macro(Some("Hello"), def).unwrap();
        assert_eq!(h.bars[0][3], old);
        assert_eq!(h.pad_job().get(3, 7), old.as_ref());
    }
    #[test]
    fn swap_or_unbind_preserves_unique_keysets() {
        let mut looks = [BarLook::default(); BARS];
        bind(&mut looks, 0, 2, true);
        assert_eq!([0, 1, 2].map(|b| key_set(&looks, b)), [2, 1, 0]);
        bind(&mut looks, 1, 2, false);
        assert_eq!([0, 1, 2].map(|b| key_set(&looks, b)), [NO_KEYS, 2, 0]);
        bind(&mut looks, 2, NO_KEYS, true);
        assert_eq!([0, 1, 2].map(|b| key_set(&looks, b)), [NO_KEYS, 2, NO_KEYS]);
    }
    #[test]
    fn atomic_replace_preserves_prior_file_when_staging_fails() {
        let p = std::env::temp_dir().join(format!("tl68-bar-{}-{}", std::process::id(), now_secs()));
        std::fs::create_dir(&p).unwrap();
        let file = p.join("layout.json");
        atomic_write(&file, b"one").unwrap();
        atomic_write(&file, b"two").unwrap();
        assert!(atomic_write(&file.join("bad"), b"three").is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"two");
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(p).unwrap();
    }
}
