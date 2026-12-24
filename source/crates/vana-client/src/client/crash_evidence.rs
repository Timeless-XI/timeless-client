//! No arbitrary log text crosses the report boundary. Preserve recognized events,
//! HRESULTs and client-relative stack offsets independently of ordinary log rotation.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
unsafe extern "C" {
    fn tx_inventory();
    fn tx_frames(out: *mut u32) -> u32;
}
pub(crate) fn inventory_child() {
    unsafe { tx_inventory() }
}
pub(crate) fn trace() {
    let mut frames = [0u32; 32];
    let n = unsafe { tx_frames(frames.as_mut_ptr()) } as usize;
    log::error!(
        "TX65_STACK {} {}",
        env!("CARGO_PKG_VERSION"),
        frames[..n.min(32)].iter().map(|x| format!("{x:08x}")).collect::<Vec<_>>().join(" ")
    );
}
pub(super) fn inventory() -> Option<String> {
    let mut p = Command::new(std::env::current_exe().ok()?)
        .arg("--tx-inventory")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let start = Instant::now();
    loop {
        match p.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() < Duration::from_secs(6) => std::thread::sleep(Duration::from_millis(80)),
            _ => {
                let _ = p.kill();
                let _ = p.wait();
                break;
            }
        }
    }
    let mut out = String::new();
    p.stdout.take()?.take(4096).read_to_string(&mut out).ok()?;
    // Ignore a partial final line after an interrupted driver query.
    let complete = out.get(..=out.rfind('\n')?)?;
    Some(complete.lines().map(|line| format!("{line}\r\n")).collect())
}
const EVENTS: &[&str] = &[
    "surface format",
    "startup display",
    "pipelines ready",
    "opening: the movie starts",
    "swapchain creation",
    "Surface::configure",
    "Invalid surface",
    "DeviceLost",
    "OutOfMemory",
    "egui_uniform_buffer",
    "Validation Error",
    "Failed to get mapped range for buffer created with mapped_at_creation",
    "panicked at",
    "device lost",
    "DXGI_ERROR_DEVICE_REMOVED",
    "DXGI_ERROR_DEVICE_HUNG",
    "DXGI_ERROR_DEVICE_RESET",
    "VK_ERROR_DEVICE_LOST",
    "VK_ERROR_OUT_OF_DEVICE_MEMORY",
    "VK_ERROR_OUT_OF_HOST_MEMORY",
    "VK_ERROR_INITIALIZATION_FAILED",
    "VK_ERROR_INCOMPATIBLE_DRIVER",
    "MapRangeError",
    "Buffer with 'egui_uniform_buffer' label is invalid",
    "DXGI_ERROR_INVALID_CALL",
    "DXGI_ERROR_UNSUPPORTED",
    "Device is lost",
    "surface configuration failed",
    "failed to create device",
    "No suitable adapter",
    "Out of memory",
    "Access violation",
];
#[derive(Serialize, Deserialize, Default)]
struct Incident {
    time: u64,
    build: Option<u32>,
    #[serde(default)]
    display: Option<[u32; 6]>,
    events: Vec<usize>,
    codes: Vec<u32>,
    frames: Vec<u32>,
}
fn parse(text: &str, time: u64) -> Option<Incident> {
    let mut e = Incident { time, ..Default::default() };
    for line in text.lines() {
        if line.contains("::chat") || line.contains("::tell") {
            continue;
        }
        if let Some((_, record)) = line.split_once("TX_DISPLAY ") {
            e.display = super::display_plan::parse(record);
        }
        if let Some(s) = line.split_once("TX65_STACK 1.0.14-timeless.").map(|p| p.1) {
            let mut words = s.split_ascii_whitespace();
            e.build = words.next().and_then(|w| w.parse().ok());
            e.frames =
                words.take(32).filter(|w| w.len() == 8).filter_map(|w| u32::from_str_radix(w, 16).ok()).collect();
        }
        for (i, &pattern) in EVENTS.iter().enumerate() {
            if line.contains(pattern) && !e.events.contains(&i) {
                e.events.push(i)
            }
        }
        if line.contains("ERROR") || line.contains("HRESULT") || line.contains("DXGI") || line.contains("0x887") {
            for v in line.match_indices("0x").map(|(i, _)| &line[i + 2..]) {
                if let Some(code) = v.get(..8).and_then(|h| u32::from_str_radix(h, 16).ok())
                    && (code >> 16 == 0x887a || code >> 16 == 0x8007 || code >> 16 == 0x8000 || code == 0xc0000005)
                    && e.codes.len() < 5
                    && !e.codes.contains(&code)
                {
                    e.codes.push(code)
                }
            }
        }
    }
    (e.events.iter().any(|i| *i >= 4) || !e.frames.is_empty() || !e.codes.is_empty()).then_some(e)
}
fn history(path: &Path) -> Vec<Incident> {
    fs::File::open(path.with_file_name("startup-incidents.json"))
        .ok()
        .and_then(|f| serde_json::from_reader::<_, Vec<Incident>>(f.take(32768)).ok())
        .unwrap_or_default()
}
pub(crate) fn preserve(path: &Path) {
    let Ok(mut f) = fs::File::open(path) else { return };
    let Ok(m) = f.metadata() else { return };
    if f.seek(SeekFrom::Start(m.len().saturating_sub(262144))).is_err() {
        return;
    }
    let mut bytes = Vec::new();
    if f.take(262144).read_to_end(&mut bytes).is_err() {
        return;
    }
    let time = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |v| v.as_secs());
    if let Some(e) = parse(&String::from_utf8_lossy(&bytes), time) {
        let mut h = history(path);
        h.insert(0, e);
        h.truncate(3);
        if let Ok(bytes) = serde_json::to_vec(&h) {
            let _ = fs::write(path.with_file_name("startup-incidents.json"), bytes);
        }
    }
}
pub(super) fn evidence() -> String {
    let mut out = String::new();
    for e in history(&crate::config::log_path()).into_iter().take(3) {
        let build = e.build.map_or("unknown".into(), |v| v.to_string());
        out += &format!("Incident UTC epoch {} | build {build}\r\n", e.time);
        if let Some(plan) = e.display.filter(|p| p[0] < 4 && p[3] < 4 && p.iter().all(|&x| x <= 65535)) {
            out += &format!("Display plan{}\r\n", super::display_plan::describe(plan));
        }
        for &i in e.events.iter().take(32) {
            if let Some(event) = EVENTS.get(i) {
                out += &format!("Event {event}\r\n")
            }
        }
        for code in e.codes.iter().take(5) {
            out += &format!("Code 0x{code:08X}\r\n")
        }
        if !e.frames.is_empty() {
            out += "Stack client RVA";
            for frame in e.frames.iter().take(32) {
                out += &format!(" {frame:08x}")
            }
            out += "\r\n";
        } else {
            out += "Stack unavailable\r\n"
        }
    }
    if out.is_empty() {
        out += "No retained crash evidence\r\n"
    }
    out
}
pub(super) fn advice(report: &str) -> &'static str {
    let pass = |api: &str| report.contains(&format!("{api} / Baseline - PASS"));
    let (dx, vk) = (pass("DX12"), pass("Vulkan"));
    if dx != vk {
        return if dx {
            "Only DX12 baseline passed. Try DirectX 12 Compatibility Mode."
        } else {
            "Only Vulkan baseline passed. Try Vulkan Compatibility Mode."
        };
    }
    if !dx && report.matches(" / Baseline - ").count() == 2 {
        return "Both baselines failed. Check graphics drivers and adapter selection.";
    }
    for (test, hint) in [
        ("Window size", "Window size test failed. Try a smaller window."),
        ("Presentation", "Presentation test failed. Try VSync in Compatibility Mode."),
        ("GPU features", "Feature test failed. Try reduced graphics in Compatibility Mode."),
    ] {
        if report.lines().any(|l| l.contains(test) && !l.contains(" - PASS")) {
            return hint;
        }
    }
    if report.lines().any(|l| (l.contains(" / Full screen - ") || l.contains(" / Configured display - ")) && !l.contains(" - PASS")) {
        return "Display test failed. Try Borderless at desktop resolution.";
    }
    if report.contains("UI buffer") || report.contains("egui_uniform_buffer") {
        return "UI buffer failure recorded. Compare driver versions and try Compatibility Mode.";
    }
    if report.contains("Swapchain") || report.contains("Invalid surface") {
        return "Surface failure recorded. Try windowed Compatibility Mode with VSync.";
    }
    if report.contains("Device lost") || report.contains("DEVICE_LOST") || report.contains("DEVICE_REMOVED") {
        return "Device loss recorded. Check the active adapter and graphics driver.";
    }
    if report.contains("Memory") || report.contains("OUT_OF_") {
        return "Memory error recorded. Check memory pressure and reduce graphics settings.";
    }
    if report.matches(" - PASS").count() == 12 {
        "All probes passed. Compare startup events and try one session in Safe Mode."
    } else {
        "Incomplete tests. Review the last startup stage before retrying."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognized_only() {
        let text = "[chat] fake_private_login 192.0.2.4\n[ERROR] Invalid surface DXGI_ERROR_INVALID_CALL 0x887A0001\n[ERROR] TX65_STACK 1.0.14-timeless.65 00001234 12345678 bad\n";
        let e = parse(text, 123).unwrap();
        assert_eq!(e.frames, [0x1234, 0x12345678]);
        assert_eq!(e.codes, [0x887A0001]);
        assert_eq!(e.build, Some(65));
        assert!(e.events.iter().any(|i| EVENTS[*i] == "Invalid surface"));
        let s = serde_json::to_string(&e).unwrap();
        assert!(!s.contains("fake_private_login") && !s.contains("192.0.2.4"));
        assert!(parse("normal startup display\npipelines ready", 1).is_none());
        assert!(parse("client::chat egui_uniform_buffer", 1).is_none());
    }

    #[test]
    fn native_stack_is_bounded() {
        let mut frames = [0u32; 32];
        let n = unsafe { tx_frames(frames.as_mut_ptr()) } as usize;
        assert!((1..=32).contains(&n));
        assert!(frames[..n].iter().all(|rva| *rva > 0));
    }

    #[test]
    fn advice_matches_evidence() {
        let all = "DX12 / Baseline - PASS\nVulkan / Baseline - PASS\n";
        assert!(advice("DX12 / Baseline - PASS\nVulkan / Baseline - Failed at Configure").contains("Only DX12"));
        assert!(advice("Vulkan / Baseline - PASS\nDX12 / Baseline - Failed at Configure").contains("Only Vulkan"));
        assert!(advice(&format!("{all}DX12 / Presentation - Timeout at Present")).contains("VSync"));
        assert!(advice(&format!("{all}Event egui_uniform_buffer")).contains("UI buffer"));
        assert!(
            advice("DX12 / Baseline - Failed at Surface\nVulkan / Baseline - Failed at Configure")
                .contains("Both baselines")
        );
    }
}
