//! Windows startup runs before the mod pack, window creation and graphics drivers.
//! The title screen takes over the same background checks on a slow connection.
use super::{
    timeless::{manifest, setup},
    updater,
};
use anyhow::{Context, Result};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

static CHECKS: Mutex<Option<(updater::Shared, manifest::Shared)>> = Mutex::new(None);
pub(super) fn take_checks() -> Option<(updater::Shared, manifest::Shared)> {
    CHECKS.lock().unwrap().take()
}
fn installed(exe: &Path, isolated: bool) -> bool {
    !isolated && exe.file_name().is_some_and(|s| s.eq_ignore_ascii_case(setup::EXE))
}
fn target(client: &updater::Client, verdict: &manifest::Verdict, current: &str) -> Option<String> {
    let github = match client {
        updater::Client::Available(r) if r.sig_url.is_some() => Some(r.tag.clone()),
        _ => None,
    };
    let catalogue = match verdict {
        manifest::Verdict::Required(m) | manifest::Verdict::Clear(Some(m)) => Some(m.target()),
        _ => None,
    };
    [github, catalogue]
        .into_iter()
        .flatten()
        .filter(|v| !v.is_empty() && updater::newer(v, current))
        .reduce(|a, b| if updater::newer(&b, &a) { b } else { a })
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

// A native text window needs no WGPU surface or third-party display driver probe.
struct Notice(HWND);
impl Notice {
    fn open() -> Self {
        unsafe {
            let (w, h) = (440, 104);
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                wide("STATIC").as_ptr(),
                wide("Timeless XI").as_ptr(),
                WS_POPUP | WS_BORDER | WS_VISIBLE | 0x201, // SS_CENTER | SS_CENTERIMAGE
                (GetSystemMetrics(SM_CXSCREEN) - w) / 2,
                (GetSystemMetrics(SM_CYSCREEN) - h) / 2,
                w,
                h,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            Self(hwnd)
        }
    }
    fn show(&self, text: &str) {
        if self.0.is_null() {
            return;
        }
        unsafe {
            SetWindowTextW(self.0, wide(text).as_ptr());
            let mut msg = std::mem::zeroed();
            while PeekMessageW(&mut msg, self.0, 0, 0, PM_REMOVE) != 0 {
                if msg.message != WM_CLOSE {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
    }
}
impl Drop for Notice {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                DestroyWindow(self.0);
            }
        }
    }
}
fn update(tag: &str, exe: &Path) -> Result<()> {
    let notice = Notice::open();
    let release = updater::release_for(tag);
    let progress = Arc::new(Mutex::new((0u64, 0u64)));
    let sink = progress.clone();
    let task = std::thread::spawn(move || updater::install_release(&release, &|n, t| *sink.lock().unwrap() = (n, t)));
    while !task.is_finished() {
        let (n, t) = *progress.lock().unwrap();
        let status = if t == 0 {
            "Connecting…".to_owned()
        } else if n >= t {
            "Verifying download…".into()
        } else {
            format!("{}%", n.saturating_mul(100) / t)
        };
        notice.show(&format!("Timeless XI   ·   Updating to {}   ·   {status}", manifest::shown(tag)));
        std::thread::sleep(Duration::from_millis(60));
    }
    task.join().map_err(|_| anyhow::anyhow!("update worker stopped"))??;
    setup::launch(exe).context("restarting the updated client")
}

pub(super) fn before_graphics(cfg: &crate::config::Config) -> bool {
    let Some(exe) = updater::exe() else { return false };
    let isolated = crate::config::is_copy()
        || ["VANA_TIMELESS_MANIFEST", "VANA_RELEASE_API", "VANA_SETUP"].iter().any(|n| std::env::var_os(n).is_some());
    if !installed(&exe, isolated) {
        return false;
    }
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT};
    // Shift deliberately waits for the network without touching the GPU.
    let recovery = unsafe { GetAsyncKeyState(VK_SHIFT as i32) } < 0;
    if !recovery && exe.with_extension("old").is_file() {
        return false;
    }
    log::info!("startup: checking for client updates before graphics");
    let status = updater::start(cfg.ffxi_dir(), super::uses_playonline(cfg));
    let gate = manifest::start();
    let start = Instant::now();
    let budget = if recovery { Duration::from_secs(15) } else { Duration::from_millis(2500) };
    let mut notice = None;
    loop {
        let done = !matches!(status.lock().unwrap().client, updater::Client::Checking)
            && !matches!(*gate.lock().unwrap(), manifest::Verdict::Checking);
        if done || start.elapsed() >= budget {
            break;
        }
        if start.elapsed() >= Duration::from_millis(500) {
            notice.get_or_insert_with(Notice::open).show("Timeless XI   ·   Checking for updates…");
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    drop(notice);
    let mut verdict = gate.lock().unwrap().clone();
    if matches!(verdict, manifest::Verdict::Checking) {
        verdict = manifest::judge(Err("still checking".into()), manifest::cached(), manifest::current());
    }
    let tag = target(&status.lock().unwrap().client, &verdict, manifest::current());
    if let Some(tag) = tag {
        log::info!("startup: signed update {tag} before graphics");
        match update(&tag, &exe) {
            Ok(()) => return true,
            Err(e) => {
                log::warn!("startup update: {e:#}");
                let msg = "The update could not finish. Close other copies of Timeless XI and try again. If this persists, download the latest setup from timelessxi.gg.\n\nTry opening the client anyway?";
                let proceed = unsafe {
                    MessageBoxW(
                        std::ptr::null_mut(),
                        wide(msg).as_ptr(),
                        wide("Timeless XI update").as_ptr(),
                        MB_YESNO | MB_ICONWARNING,
                    )
                } == IDYES;
                if !proceed {
                    return true;
                }
            }
        }
    } else if recovery {
        let checked = matches!(status.lock().unwrap().client, updater::Client::Current);
        let msg = if checked {
            "No newer client was found. Start Timeless XI now?"
        } else {
            "The latest release could not be confirmed. Try again later or download setup from timelessxi.gg. Start the installed game now?"
        };
        if unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                wide(msg).as_ptr(),
                wide("Timeless XI recovery").as_ptr(),
                MB_YESNO | MB_DEFBUTTON2,
            )
        } != IDYES
        {
            return true;
        }
    }
    *CHECKS.lock().unwrap() = Some((status, gate));
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_installed_client() {
        assert!(installed(Path::new("TimelessXI.exe"), false));
        for name in ["TimelessXI-Setup.exe", "vana-client.exe"] {
            assert!(!installed(Path::new(name), false));
        }
        assert!(!installed(Path::new("TimelessXI.exe"), true));
    }
    #[test]
    fn preflight_selects_newest_and_never_downgrades() {
        let v = "1.0.14-timeless.60";
        let r = updater::Client::Available(updater::release_for("1.0.14-timeless.61"));
        let mut m: manifest::Manifest =
            serde_json::from_str(r#"{"format":1,"latest":"1.0.14-timeless.59","required":"1.0.14-timeless.59"}"#)
                .unwrap();
        assert!(target(&updater::Client::Current, &manifest::Verdict::Clear(Some(m.clone())), v).is_none());
        assert_eq!(target(&r, &manifest::Verdict::Checking, v).unwrap(), "v1.0.14-timeless.61");
        m.required = "1.0.14-timeless.62".into();
        assert_eq!(target(&r, &manifest::Verdict::Required(m), v).unwrap(), "1.0.14-timeless.62");
        assert!(
            target(&updater::Client::Unsigned("v1.0.14-timeless.61".into()), &manifest::Verdict::Checking, v).is_none()
        );
    }
}
