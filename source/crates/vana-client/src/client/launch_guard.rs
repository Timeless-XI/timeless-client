//! Record only the startup interval. A held file lock distinguishes a second
//! copy from an interrupted run. Never parse or send the player's log.
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, Write},
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU8, Ordering::Relaxed},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const STEPS: [&str; 8] = [
    "Client files",
    "Window setup",
    "Graphics initialization",
    "Adapter selection",
    "Graphics device",
    "Preparing title",
    "Opening movie",
    "First frames",
];
#[repr(usize)]
#[derive(Clone, Copy)]
pub(super) enum Stage {
    Files,
    Window,
    Graphics,
    Adapter,
    Device,
    Title,
    Movie,
    Frames,
}
const MODES: [&str; 5] =
    ["Normal", "Safe / DirectX 12", "Safe / Vulkan", "Compatibility / DirectX 12", "Compatibility / Vulkan"];
const APIS: [&str; 4] = ["Pending", "DirectX 12", "Vulkan", "Other"];
const VENDORS: [&str; 5] = ["Pending", "AMD", "NVIDIA", "Intel", "Other"];
static MODE: AtomicU8 = AtomicU8::new(0);
// Restrict driver probing independently of safe mode. Automatic retries keep
// the player's normal window, mods, controllers and login settings.
static BACKEND: AtomicU8 = AtomicU8::new(0);
pub(crate) fn backend() -> u8 {
    BACKEND.load(Relaxed)
}
static ACTIVE: AtomicBool = AtomicBool::new(false);
static SESSION: Mutex<Option<Session>> = Mutex::new(None);
pub(crate) fn mode() -> u8 {
    MODE.load(Relaxed)
}
pub(crate) fn safe() -> bool {
    matches!(mode(), 1 | 2)
}
pub(crate) fn limited() -> bool {
    mode() != 0
}
pub(super) fn probe_backend(api: u8, reduced: bool) {
    BACKEND.store(api, Relaxed);
    MODE.store(if reduced { api } else { 0 }, Relaxed);
}

#[derive(Clone, Debug, PartialEq)]
struct Record {
    build: String,
    time: u64,
    step: usize,
    mode: usize,
    api: usize,
    vendor: usize,
}
impl Record {
    fn new(mode: u8) -> Self {
        Self {
            build: VERSION.into(),
            time: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(),
            step: Stage::Files as usize,
            mode: mode as usize,
            api: 0,
            vendor: 0,
        }
    }
    fn encode(&self) -> String {
        format!("{} {} {} {} {} {}", self.build, self.time, self.step, self.mode, self.api, self.vendor)
    }
    fn decode(s: &str) -> Option<Self> {
        let mut it = s.split_ascii_whitespace();
        let build = it.next()?;
        if build.len() > 38 || !build.replace("-timeless.", "").bytes().all(|b| b.is_ascii_digit() || b == b'.') {
            return None;
        }
        let r = Self {
            build: build.into(),
            time: it.next()?.parse().ok()?,
            step: it.next()?.parse().ok()?,
            mode: it.next()?.parse().ok()?,
            api: it.next()?.parse().ok()?,
            vendor: it.next()?.parse().ok()?,
        };
        (it.next().is_none()
            && r.step < STEPS.len()
            && r.mode < MODES.len()
            && r.api < APIS.len()
            && r.vendor < VENDORS.len())
        .then_some(r)
    }
    fn summary(&self) -> String {
        format!(
            "Timeless XI {}  /  Windows  /  Ref TX-{}\r\nLast stage: {}  /  {}\r\nGraphics: {}  /  {}",
            self.build, self.time, STEPS[self.step], MODES[self.mode], APIS[self.api], VENDORS[self.vendor]
        )
    }
    fn try_vulkan(&self) -> bool {
        self.mode == 1 || (self.mode == 0 && self.api == 1)
    }
}
struct Session {
    file: File,
    current: Record,
    last: Option<Record>,
    first: Option<Instant>,
    compatible: u8,
    preferred: u8,
    retrying: bool,
}
impl Session {
    fn open(path: &Path) -> Option<(Self, bool)> {
        let mut file = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(path).ok()?;
        file.try_lock().ok()?;
        let mut text = String::new();
        let _ = Read::by_ref(&mut file).take(256).read_to_string(&mut text);
        let mut lines = text.lines();
        let text = lines.next().unwrap_or_default();
        let preferred = match lines.next() {
            Some("preferred 1") => 1,
            Some("preferred 2") => 2,
            _ => 0,
        };
        let compatible = match lines.next() {
            Some("compatibility 1") => 1,
            Some("compatibility 2") => 2,
            _ => 0,
        };
        let retrying = text.starts_with("retrying ");
        let active = text.strip_prefix("starting ").or_else(|| text.strip_prefix("retrying ")).and_then(Record::decode);
        let interrupted = active.is_some();
        let last = active.or_else(|| text.strip_prefix("ready ").and_then(Record::decode));
        Some((Self { file, current: Record::new(0), last, first: None, compatible, preferred, retrying }, interrupted))
    }
    fn alternate(&self) -> Option<u8> {
        let r = self.last.as_ref()?;
        // A second failure goes to the dialog, never into a retry loop.
        if self.compatible != 0
            || self.retrying
            || r.mode != 0
            || !(Stage::Graphics as usize..=Stage::Title as usize).contains(&r.step)
        {
            return None;
        }
        match r.api {
            1 => Some(2),
            2 => Some(1),
            _ => None,
        }
    }
    fn stable(&mut self) -> std::io::Result<()> {
        if self.retrying && matches!(self.current.api, 1 | 2) {
            self.preferred = self.current.api as u8;
        }
        self.checkpoint(true)
    }
    fn checkpoint(&mut self, ready: bool) -> std::io::Result<()> {
        let mut line = if ready {
            self.last.as_ref().map_or_else(String::new, |r| format!("ready {}", r.encode()))
        } else if self.retrying {
            format!("retrying {}", self.current.encode())
        } else {
            format!("starting {}", self.current.encode())
        };
        if self.preferred != 0 || self.compatible != 0 {
            line.push_str(&format!("\npreferred {}", self.preferred));
        }
        if self.compatible != 0 {
            line.push_str(&format!("\ncompatibility {}", self.compatible));
        }
        self.file.rewind()?;
        self.file.write_all(line.as_bytes())?;
        self.file.set_len(line.len() as u64)
    }
}
unsafe extern "C" {
    fn tx_launch_help(
        summary: *const u16,
        vulkan: i32,
        manual: i32,
        test: i32,
        check: *mut std::ffi::c_void,
        saved: i32,
    ) -> i32;
}
fn dialog(record: Option<&Record>, manual: bool, test: i32, cfg: &crate::config::Config, saved: i32) -> i32 {
    let mut check = super::graphics_check::Check::new(cfg);
    let suggest = if saved > 0 { saved == 2 } else { record.is_some_and(Record::try_vulkan) };
    let text = record.map_or_else(
        || format!("Timeless XI {VERSION}  /  Windows\r\nNo previous interrupted startup recorded."),
        Record::summary,
    );
    check.startup = text.clone();
    let text: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    // The modal dialog consumes the string synchronously and retains no pointer.
    unsafe {
        tx_launch_help(
            text.as_ptr(),
            i32::from(suggest),
            i32::from(manual),
            test,
            std::ptr::from_mut(&mut check).cast(),
            saved.into(),
        )
    }
}
pub(super) fn requested() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F8};
    std::env::var_os("TIMELESS_STARTUP_HELP").as_deref()==Some(std::ffi::OsStr::new("1"))
        || unsafe { GetAsyncKeyState(VK_F8 as i32) < 0 }
}
pub(super) fn begin(manual: bool, cfg: &mut crate::config::Config) -> bool {
    let path = crate::config::config_path().with_extension("startup");
    let mut state = Session::open(&path);
    let failed = state.as_ref().is_some_and(|s| s.1);
    let explicit = std::env::var_os("WGPU_BACKEND").is_some();
    // A driver can terminate the process before wgpu returns a validation error.
    // Recover the display before switching APIs. Never override an explicit F8 choice.
    let borderless = failed && !manual && state.as_ref().is_some_and(|(s, _)| {
        s.compatible == 0 && s.last.as_ref().is_some_and(|r|
            super::display_plan::retry(cfg.window_mode(), r.step, r.mode == 0))
    });
    if borderless {
        log::warn!("Interrupted Full Screen launch. Retrying Borderless at normal quality.");
        cfg.set_tool("0034", 2);
        if let Err(e) = cfg.save() { log::warn!("Saving recovered display: {e}"); }
    }
    let alternate =
        state.as_ref().and_then(|(s, failed)| if *failed && !manual && !explicit && !borderless { s.alternate() } else { None });
    let mut compatible = state.as_ref().map_or(0, |(s, _)| s.compatible);
    if manual || (failed && !borderless && alternate.is_none()) {
        let last = state.as_ref().and_then(|(s, _)| s.last.as_ref());
        match dialog(last, !failed, 0, cfg, if state.is_none() { -1 } else { compatible.into() }) {
            1 => {
                compatible = 0;
                // "Start normally" also lets F8 reset a remembered backend.
                if let Some((s, _)) = state.as_mut() {
                    s.preferred = 0;
                }
            }
            n @ (2 | 3) => MODE.store((n - 1) as u8, Relaxed),
            n @ (4 | 5) => compatible = (n - 3) as u8,
            _ => return false, // Keep the interrupted record for next time.
        }
    }
    if !safe() && compatible != 0 {
        MODE.store(compatible + 2, Relaxed);
    }
    log::info!("Startup profile: {}", MODES[mode() as usize]);
    let preferred = state.as_ref().map_or(0, |(s, _)| s.preferred);
    let selected = if safe() {
        mode()
    } else if compatible != 0 {
        compatible
    } else if explicit {
        0
    } else {
        alternate.unwrap_or(preferred)
    };
    BACKEND.store(selected, Relaxed);
    if let Some((mut s, _)) = state.take() {
        s.compatible = compatible;
        s.retrying = alternate.is_some();
        s.current = Record::new(mode());
        s.current.api = selected as usize;
        if s.checkpoint(false).is_ok() {
            *SESSION.lock().unwrap() = Some(s);
            ACTIVE.store(true, Relaxed);
        }
    }
    true
}
pub(super) fn stage(step: Stage) {
    if !ACTIVE.load(Relaxed) {
        return;
    }
    if let Some(s) = SESSION.lock().unwrap().as_mut() {
        s.current.step = step as usize;
        let _ = s.checkpoint(false);
    }
}
pub(crate) fn device(api: wgpu::Backend, vendor: u32) {
    if let Some(s) = SESSION.lock().unwrap().as_mut() {
        s.current.api = match api {
            wgpu::Backend::Dx12 => 1,
            wgpu::Backend::Vulkan => 2,
            _ => 3,
        };
        s.current.vendor = match vendor {
            0x1002 | 0x1022 => 1,
            0x10de => 2,
            0x8086 => 3,
            _ => 4,
        };
        s.current.step = Stage::Device as usize;
        let _ = s.checkpoint(false);
    }
}
pub(super) fn presented() {
    if !ACTIVE.load(Relaxed) {
        return;
    }
    let mut guard = SESSION.lock().unwrap();
    let Some(s) = guard.as_mut() else { return };
    if let Some(t) = s.first {
        if t.elapsed() < Duration::from_secs(3) {
            return;
        }
        let _ = s.stable();
        guard.take();
        ACTIVE.store(false, Relaxed);
    } else {
        s.first = Some(Instant::now());
        s.current.step = Stage::Frames as usize;
        let _ = s.checkpoint(false);
    }
}
pub(super) fn clean_exit() {
    if let Some(mut s) = SESSION.lock().unwrap().take() {
        let _ = s.checkpoint(true);
    }
    ACTIVE.store(false, Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_then_successful() {
        let path = std::env::temp_dir().join(format!(
            "tx-launch-{}-{}.test",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let (mut a, failed) = Session::open(&path).unwrap();
        assert!(!failed);
        a.current.step = Stage::Device as usize;
        a.checkpoint(false).unwrap();
        assert!(Session::open(&path).is_none());
        let expected = a.current.clone();
        drop(a);
        let (mut b, failed) = Session::open(&path).unwrap();
        assert!(failed);
        assert_eq!(b.last, Some(expected.clone()));
        b.checkpoint(false).unwrap();
        b.checkpoint(true).unwrap();
        drop(b);
        let (c, failed) = Session::open(&path).unwrap();
        assert!(!failed);
        assert_eq!(c.last, Some(expected));
    }
    #[test]
    fn alternate_once_and_remember_only_stable_frames() {
        let path = std::env::temp_dir().join(format!(
            "tx-backend-{}-{}.test",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let (mut s, _) = Session::open(&path).unwrap();
        let mut r = Record::new(0);
        r.api = 2;
        for stage in [Stage::Files, Stage::Window, Stage::Movie, Stage::Frames] {
            r.step = stage as usize;
            s.last = Some(r.clone());
            assert_eq!(s.alternate(), None);
        }
        r.step = Stage::Title as usize;
        s.last = Some(r.clone());
        assert_eq!(s.alternate(), Some(1));
        r.api = 1;
        s.last = Some(r.clone());
        assert_eq!(s.alternate(), Some(2));
        r.mode = 1;
        s.last = Some(r.clone());
        assert_eq!(s.alternate(), None);
        r.mode = 0;
        s.current = r;
        s.retrying = true;
        s.checkpoint(false).unwrap();
        drop(s);
        let (mut s, failed) = Session::open(&path).unwrap();
        assert!(failed);
        assert_eq!(s.alternate(), None);
        assert_eq!(s.preferred, 0);
        s.current.api = 1;
        s.stable().unwrap();
        drop(s);
        let (s, failed) = Session::open(&path).unwrap();
        assert!(!failed);
        assert_eq!(s.preferred, 1);
    }
    #[test]
    fn only_known_fields() {
        for s in ["account 1 2 3 4 5", "1.2 1 2 0 0 999", "1.2 1 2 0 0 0 extra", "1.2 0 300 0 0 0", ""] {
            assert!(Record::decode(s).is_none());
        }
        let mut r = Record::new(1);
        assert!(r.try_vulkan());
        r.mode = 2;
        assert!(!r.try_vulkan());
        assert_eq!(Record::decode(&r.encode()), Some(r));
    }
    #[test]
    fn native_dialog_buttons() {
        assert_eq!(dialog(None, true, 107, &Default::default(), 2), 5);
        assert_eq!(dialog(None, true, 107, &Default::default(), 0), 4);
        assert_eq!(dialog(None, true, 1, &Default::default(), 0), 2);
        assert_eq!(dialog(Some(&Record::new(1)), false, 1, &Default::default(), 0), 3);
        assert_eq!(dialog(None, true, 106, &Default::default(), 0), 1);
        assert_eq!(dialog(None, true, 2, &Default::default(), 0), 0);
    }
}
