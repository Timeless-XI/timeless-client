//! Standalone graphics trials. Child runs before CLI, log rotation, game or network setup.
use super::launch_guard;
use anyhow::{Result, ensure};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

const LABELS: [&str; 6] = ["Baseline", "Window size", "Presentation", "GPU features", "Configured display", "Full screen"];
const COUNT: usize = LABELS.len() * 2;
const STEPS: [&str; 7] = ["Window", "Surface", "Device", "Configure", "UI buffers", "Present", "Complete"];
fn mark(step: usize) {
    eprintln!("TX_STAGE={step}");
}
struct Trial {
    kind: usize,
    size: [u32; 2],
    fps: u32,
    ok: bool,
}
impl Trial {
    fn draw(&self, el: &ActiveEventLoop) -> Result<()> {
        mark(0);
        let combined = self.kind >= 4;
        let monitor = super::pick_monitor(&std::env::var("TX_PROBE_MONITOR").unwrap_or_default(),
            el.primary_monitor(), el.available_monitors(), self.size);
        let mode = match self.kind {
            4 => std::env::var("TX_PROBE_MODE").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(1).min(3),
            5 => 0,
            _ => 1,
        };
        let request = match self.kind {
            1 | 4 => self.size,
            5 => monitor.as_ref().map_or(self.size, |m| [m.size().width, m.size().height]),
            _ => [960,540],
        };
        let [w,h] = super::display_size(mode, request, monitor.as_ref());
        let full = super::fullscreen(mode, [w,h], monitor.clone());
        let exclusive = matches!(full, Some(winit::window::Fullscreen::Exclusive(_)));
        if self.kind == 5 { ensure!(exclusive, "No supported exclusive mode"); }
        let mut attrs = Window::default_attributes()
            .with_title("Timeless XI graphics test")
            .with_visible(false)
            .with_active(exclusive)
            .with_decorations(mode == 1)
            .with_inner_size(winit::dpi::PhysicalSize::new(w,h));
        if (full.is_none() || exclusive) && let Some(m) = monitor.as_ref() {
            attrs = attrs.with_position(super::centred(m, [w,h]));
        }
        let attrs = attrs.with_fullscreen(if exclusive { None } else { full.clone() });
        let window = Arc::new(el.create_window(attrs)?);
        if combined && !exclusive {
            eprintln!("TX_PLAN={}", super::display_record(&window, mode, request));
        }
        mark(1);
        let instance = crate::render::create_instance(wgpu::InstanceDescriptor::new_with_display_handle(Box::new(
            el.owned_display_handle(),
        )));
        let surface = instance.create_surface(window.clone())?;
        mark(2);
        let preferred = std::env::var("TX_PROBE_GPU").unwrap_or_default();
        let gpu = crate::render::Gpu::with_adapter(instance, Some(&surface), if combined { &preferred } else { "" })?;
        let info = gpu.adapter.get_info();
        eprintln!(
            "Adapter {} {:?} {:04x}:{:04x} {} {}",
            info.name, info.backend, info.vendor, info.device, info.driver, info.driver_info
        );
        let size = window.inner_size();
        let mut cfg = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .ok_or_else(|| anyhow::anyhow!("Unsupported display"))?;
        let caps = surface.get_capabilities(&gpu.adapter);
        cfg.format = [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm]
            .into_iter()
            .find(|f| caps.formats.contains(f))
            .unwrap_or(caps.formats[0]);
        if caps.usages.contains(wgpu::TextureUsages::COPY_SRC) {
            cfg.usage |= wgpu::TextureUsages::COPY_SRC;
        }
        cfg.present_mode =
            if !exclusive && (self.kind == 2 || combined) { super::normal_present_mode(&caps, self.fps, &window) } else { wgpu::PresentMode::Fifo };
        eprintln!("Display {cfg:?}");
        eprintln!("TX_GPU={:04x}:{:04x}", info.vendor, info.device);
        eprintln!("TX_MODE={:?}", cfg.present_mode);
        mark(3);
        surface.configure(&gpu.device, &cfg);
        mark(4);
        let _depth = super::depth_view(&gpu.device, cfg.width, cfg.height);
        let _renderer = egui_wgpu::Renderer::new(&gpu.device, cfg.format, Default::default());
        if exclusive {
            window.set_fullscreen(full);
            window.set_visible(true);
            eprintln!("TX_PLAN={}", super::display_record(&window, mode, request));
            ensure!(matches!(window.fullscreen(), Some(winit::window::Fullscreen::Exclusive(_))), "Mode not applied");
            let actual = window.inner_size();
            ensure!([actual.width, actual.height] == request, "Requested size did not take effect");
        }
        mark(5);
        let frame = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => anyhow::bail!("Frame unavailable"),
        };
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        }
        gpu.queue.submit([encoder.finish()]);
        gpu.queue.present(frame);
        gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: Some(Duration::from_secs(8)) })?;
        mark(6);
        Ok(())
    }
}
impl ApplicationHandler for Trial {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        match self.draw(el) {
            Ok(()) => self.ok = true,
            Err(e) => eprintln!("{e:#}"),
        }
        el.exit();
    }
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
}
pub(crate) fn probe() -> Result<()> {
    let args =
        std::env::args_os().skip(2).map(|a| a.to_string_lossy().parse::<u32>()).collect::<Result<Vec<_>, _>>()?;
    let [i, w, h, fps] = args[..] else { anyhow::bail!("Invalid probe") };
    ensure!(i < COUNT as u32 && (320..=16384).contains(&w) && (320..=16384).contains(&h));
    let _ = env_logger::Builder::new().filter_level(log::LevelFilter::Info).try_init();
    launch_guard::probe_backend((i % 2 + 1) as u8, i / 2 < 3);
    let mut trial = Trial { kind: (i / 2) as usize, size: [w, h], fps, ok: false };
    EventLoop::new()?.run_app(&mut trial)?;
    ensure!(trial.ok, "Graphics trial incomplete");
    Ok(())
}

fn folder() -> PathBuf {
    crate::config::log_path().with_file_name("Graphics checks")
}
pub(super) struct Check {
    size: [u32; 2],
    fps: u32,
    index: usize,
    display: u32,
    monitor: String,
    gpu: String,
    passed: u8,
    running: Option<(Child, Instant)>,
    path: PathBuf,
    offset: u64,
    log: Option<File>,
    faults: String,
    report: String,
    pub(super) startup: String,
    inventory: Option<std::sync::mpsc::Receiver<Option<String>>>,
    preview: String,
    pending: Option<std::sync::mpsc::Receiver<Option<String>>>,
    sent: Option<String>,
}
impl Check {
    pub(super) fn new(cfg: &crate::config::Config) -> Self {
        Self {
            size: cfg.window_size(),
            fps: cfg.frame_limit(),
            index: 0,
            display: cfg.window_mode(),
            monitor: cfg.monitor.clone(),
            gpu: cfg.gpu.clone(),
            passed: 0,
            running: None,
            path: PathBuf::new(),
            offset: 0,
            log: None,
            faults: String::new(),
            report: format!("Timeless XI {} | Graphics check not run", env!("CARGO_PKG_VERSION")),
            startup: String::new(),
            inventory: None,
            preview: String::new(),
            pending: None,
            sent: None,
        }
    }
    fn stop(&mut self) {
        if let Some((mut p, _)) = self.running.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
        self.log.take();
    }
    fn start(&mut self) -> Result<()> {
        self.stop();
        self.inventory = None;
        self.faults.clear();
        self.index = 0;
        self.passed = 0;
        self.report = format!(
            "Timeless XI {} | Graphics check | {} x {} | FPS limit {}\r\n",
            env!("CARGO_PKG_VERSION"),
            self.size[0],
            self.size[1],
            self.fps
        );
        fs::create_dir_all(folder())?;
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        self.path = folder().join(format!("Graphics-{stamp}-{}.log", std::process::id()));
        let mut f = File::create_new(&self.path)?;
        f.write_all(self.report.as_bytes())?;
        self.log = Some(f);
        Ok(())
    }
    fn tick(&mut self) -> Result<i32> {
        let f = self.log.as_mut().ok_or_else(|| anyhow::anyhow!("Log unavailable"))?;
        let label = format!("{} / {}", if self.index % 2 == 0 { "DX12" } else { "Vulkan" }, LABELS[self.index / 2]);
        if let Some((p, t)) = &mut self.running {
            let status = p.try_wait()?;
            if status.is_none() && t.elapsed() < Duration::from_secs(25) {
                return Ok(-2);
            }
            if status.is_none() {
                p.kill()?;
                p.wait()?;
            }
            // Read only our own fixed stage markers. Keep driver output out of Copy details.
            let mut output = String::new();
            let mut reader = File::open(&self.path)?;
            use std::io::{Seek, SeekFrom};
            reader.seek(SeekFrom::Start(self.offset))?;
            reader.take(262144).read_to_string(&mut output).ok();
            let stage = output.lines().filter_map(|s| s.strip_prefix("TX_STAGE=")?.parse::<usize>().ok()).last();
            let result = if status.is_some_and(|s| s.success()) && stage == Some(6) {
                if self.index < 2 && self.passed == 0 {
                    self.passed = self.index as u8 + 1;
                }
                "PASS".to_string()
            } else {
                format!(
                    "{} at {}",
                    if status.is_none() { "Timeout" } else { "Failed" },
                    stage.and_then(|i| STEPS.get(i)).unwrap_or(&"Startup")
                )
            };
            if result != "PASS" {
                self.faults.push_str(&format!("Probe {} | {}\r\n", self.index + 1, classify(&output)));
            }
            self.running = None;
            let gpu = output
                .lines()
                .find_map(|l| l.strip_prefix("TX_GPU="))
                .filter(|v| v.len() <= 17 && v.bytes().all(|c| c == b':' || c.is_ascii_hexdigit()))
                .unwrap_or("unknown");
            let mode = output
                .lines()
                .find_map(|l| l.strip_prefix("TX_MODE="))
                .filter(|v| matches!(*v, "Fifo" | "AutoVsync" | "Immediate" | "Mailbox"))
                .unwrap_or("unknown");
            let plan = output.lines().find_map(|l| l.strip_prefix("TX_PLAN="))
                .and_then(super::display_plan::parse).map(super::display_plan::describe).unwrap_or_default();
            self.report.push_str(&format!("{label} - {result} | {gpu} | {mode}{plan}\r\n"));
            writeln!(f, "{label} - {result}")?;
            self.index += 1;
            if self.index == COUNT {
                self.log.take();
                return Ok(self.passed.into());
            }
            return Ok(-1);
        }
        writeln!(f, "\n--- {label} ---")?;
        self.offset = f.metadata()?.len();
        let child = Command::new(std::env::current_exe()?)
            .arg("--tx-graphics-probe")
            .args([self.index.to_string(), self.size[0].to_string(), self.size[1].to_string(), self.fps.to_string()])
            .env("TX_PROBE_MODE", self.display.to_string())
            .env("TX_PROBE_MONITOR", &self.monitor)
            .env("TX_PROBE_GPU", &self.gpu)
            .env_remove("WGPU_BACKEND")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(f.try_clone()?))
            .spawn()?;
        self.running = Some((child, Instant::now()));
        Ok(-1)
    }
}
impl Drop for Check {
    fn drop(&mut self) {
        self.stop();
    }
}

// Synchronous WM_TIMER calls on the dialog thread. The caller owns a 2048-wide-char output buffer.
#[unsafe(no_mangle)]
unsafe extern "C" fn tx_graphics_tick(ptr: *mut std::ffi::c_void, action: i32, out: *mut u16) -> i32 {
    let check = unsafe { &mut *ptr.cast::<Check>() };
    match action {
        1 => {
            if check.start().is_err() {
                check.log = None;
            }
            return -1;
        }
        2 => {
            check.stop();
            return 0;
        }
        3 => {
            let _ = fs::create_dir_all(folder());
            let _ = Command::new("explorer.exe").arg(folder()).spawn();
            return 0;
        }
        _ => {}
    }
    let result = check.tick().unwrap_or_else(|_| {
        check.stop();
        // The report records how many tests completed, even on a launch error.
        0
    });
    if result != -2 {
        let mut s = check.report.clone();
        if check.running.is_some() {
            s.push_str(&format!("Running test {} of {COUNT}...", check.index + 1));
        }
        for (i, c) in s.encode_utf16().take(2047).chain(Some(0)).enumerate() {
            unsafe {
                *out.add(i) = c;
            }
        }
    }
    result
}

// Retain only recognized error categories from the previous startup. No free-form
// log lines, paths, login data, screenshots, or crash dumps cross this boundary.
fn previous_signal() -> &'static str {
    use std::io::{Seek, SeekFrom};
    let path = crate::config::log_path();
    let Some(dir) = path.parent() else { return "Unknown" };
    let file = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|f| {
            let name = f.file_name();
            let name = name.to_string_lossy();
            name.starts_with("vana-client.20") && name.ends_with(".log") && f.file_type().is_ok_and(|t| t.is_file())
        })
        .max_by_key(|f| f.metadata().ok().and_then(|m| m.modified().ok()));
    let Some(mut f) = file.and_then(|e| File::open(e.path()).ok()) else { return "Unknown" };
    if let Ok(meta) = f.metadata() {
        let _ = f.seek(SeekFrom::Start(meta.len().saturating_sub(131072)));
    }
    let mut bytes = Vec::new();
    let _ = f.take(131072).read_to_end(&mut bytes);
    classify(&String::from_utf8_lossy(&bytes))
}
fn classify(s: &str) -> &'static str {
    for (needle, label) in [
        ("egui_uniform_buffer", "UI buffer"),
        ("swapchain creation", "Swapchain"),
        ("In Surface::configure", "Surface"),
        ("DeviceLost", "Device lost"),
        ("OutOfMemory", "Memory"),
        ("panicked at", "Panic"),
    ] {
        if s.contains(needle) {
            return label;
        }
    }
    "Unknown"
}
fn send(url: &str, body: String) -> Option<String> {
    let agent: ureq::Agent =
        ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(25))).max_redirects(0).build().into();
    let mut r = agent
        .post(url)
        .header("Content-Type", "text/plain")
        .header("X-Timeless-Crash", "1")
        .send(body.as_bytes())
        .ok()?;
    if r.status().as_u16() != 200 {
        return None;
    }
    let json: serde_json::Value =
        serde_json::from_str(&r.body_mut().with_config().limit(1024).read_to_string().ok()?).ok()?;
    let id = json["id"].as_str()?;
    (json["posted"] == true && id.len() == 12 && id.bytes().all(|b| b.is_ascii_hexdigit())).then(|| id.to_owned())
}

#[unsafe(no_mangle)]
unsafe extern "C" fn tx_crash(ptr: *mut std::ffi::c_void, action: i32, out: *mut u16) -> i32 {
    let c = unsafe { &mut *ptr.cast::<Check>() };
    let (status, msg) = match action {
        0 => {
            c.preview.clear();
            let (tx, rx) = std::sync::mpsc::channel();
            c.inventory = Some(rx);
            let _ = std::thread::Builder::new().spawn(move || {
                let _ = tx.send(super::crash_evidence::inventory());
            });
            return -1;
        }
        3 => {
            let Some(rx) = c.inventory.as_ref() else { return -1 };
            let hardware = match rx.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => return -1,
                v => v.ok().flatten().unwrap_or_else(|| "Inventory unavailable\r\n".into()),
            };
            c.inventory = None;
            let evidence = super::crash_evidence::evidence();
            c.preview = format!(
                "{}\r\nPrevious log signal: {}\r\n{}\r\nHardware snapshot\r\n{}{}Recent crash evidence\r\n{}",
                c.startup,
                previous_signal(),
                c.report.trim_end(),
                hardware,
                c.faults,
                evidence
            );
            let hint = super::crash_evidence::advice(&c.preview);
            c.preview.push_str(&format!("Suggested check: {hint}"));
            if c.preview.len() > 12288 || !c.preview.is_ascii() {
                c.preview.clear();
                (-2, "Could not prepare a complete preview.".to_owned())
            } else {
                (0, c.preview.clone())
            }
        }
        1 if !c.preview.is_empty() && c.pending.is_none() && c.sent.is_none() => {
            let body = c.preview.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            let url = if crate::config::is_copy()
                && std::env::var_os("TIMELESS_QA_CRASH").as_deref() == Some(std::ffi::OsStr::new("loopback"))
            {
                "http://127.0.0.1:18764/api/beta/crash-report"
            } else {
                "https://api.timelessxi.gg/api/beta/crash-report"
            };
            if std::thread::Builder::new()
                .spawn(move || {
                    let _ = tx.send(send(url, body));
                })
                .is_ok()
            {
                c.pending = Some(rx);
                return -1;
            }
            (0, "Could not start reporting.".to_owned())
        }
        _ => {
            if let Some(rx) = &c.pending {
                match rx.try_recv() {
                    Err(std::sync::mpsc::TryRecvError::Empty) => return -1,
                    result => {
                        c.sent = result.ok().flatten();
                        c.pending = None;
                    }
                }
            }
            if let Some(id) = &c.sent {
                (1, format!("Sent to staff. Reference TX-{id}"))
            } else {
                (0, "Delivery unconfirmed. Copy details for a private Discord ticket.".to_owned())
            }
        }
    };
    for (i, b) in msg.encode_utf16().take(12288).chain(Some(0)).enumerate() {
        unsafe {
            *out.add(i) = b;
        }
    }
    status
}
