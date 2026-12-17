//! Timeless XI: the pinned game files. Every player plays on one FINAL FANTASY XI version (the client manifest's
//! `game_version`, e.g. 30261204_0), served from Timeless XI's own file host rather than Square Enix's patch server,
//! so Square Enix's monthly updates never reach a Timeless install (claude/pinned_version.md).
//!
//! The host holds, per version, `<base><version>/manifest.tsv` (one `path<TAB>size<TAB>sha1` line per file, paths
//! relative to the folder holding `FINAL FANTASY XI`, a `#` header line) and every file at
//! `<base><version>/files/<path>`.
//!
//! [`sync`] brings a game folder to that version: the Timeless patches and the HD faces are taken out (Square Enix's
//! bytes put back), every listed file is checked (its size, and its SHA-1 unless the install already says it is on
//! that version), what is missing or different is downloaded and checked, the patches go back in, and a stamp
//! (`timeless-game.txt`) records the version so later starts don't check again. Files that aren't listed (the
//! Timeless additions, the player's own settings) are left alone.

use anyhow::{Context, Result, bail};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// Where the versions are hosted unless the client manifest names another place (`game_url`).
pub const DEFAULT_BASE: &str = "https://files.timelessxi-files.com/game/";
/// In the folder holding `FINAL FANTASY XI`: the pinned version last checked complete there.
pub const STAMP: &str = "timeless-game.txt";
/// Downloads at once.
const WORKERS: usize = 6;

/// A listed file.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub path: String,
    pub size: u64,
    pub sha1: String,
}

/// The base the files come from: `VANA_GAME_BASE` (a URL or a local folder, for tests), else the manifest's
/// `game_url`, else [`DEFAULT_BASE`]. Always ends in '/' (or the platform's separator for a folder).
pub fn base(manifest_url: &str) -> String {
    let b = std::env::var("VANA_GAME_BASE").ok().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| {
        if manifest_url.trim().is_empty() { DEFAULT_BASE.to_string() } else { manifest_url.trim().to_string() }
    });
    if remote(&b) {
        if b.ends_with('/') { b } else { format!("{b}/") }
    } else {
        b
    }
}

fn remote(base: &str) -> bool {
    base.starts_with("https://") || base.starts_with("http://")
}

/// A listed path: relative, forward slashes, no "..", no drive or root.
pub fn safe_path(p: &str) -> bool {
    !p.is_empty()
        && !p.starts_with('/')
        && !p.contains(['\\', ':'])
        && p.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
}

/// A version as part of an address or a folder name.
fn safe_version(v: &str) -> bool {
    !v.is_empty() && v.len() <= 40 && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')
}

/// The manifest's lines (CRLF or LF; `#` lines skipped). A line that isn't `path, size, 40-hex sha1` fails it all.
pub fn parse(text: &str) -> Result<Vec<Entry>> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut f = line.split('\t');
        let (Some(path), Some(size), Some(sha1), None) = (f.next(), f.next(), f.next(), f.next()) else {
            bail!("game list line {}: not path, size, sha1", n + 1);
        };
        let size: u64 = size.parse().with_context(|| format!("game list line {}: size {size:?}", n + 1))?;
        let sha1 = sha1.to_ascii_lowercase();
        if !safe_path(path) || sha1.len() != 40 || !sha1.bytes().all(|b| b.is_ascii_hexdigit()) {
            bail!("game list line {}: {path:?}", n + 1);
        }
        out.push(Entry { path: path.to_string(), size, sha1 });
    }
    if out.is_empty() {
        bail!("the game list is empty");
    }
    Ok(out)
}

/// A path as part of a URL: each byte outside A-Z a-z 0-9 - . _ ~ (and the '/' between parts) as %XX.
pub fn url_path(p: &str) -> String {
    let mut s = String::with_capacity(p.len() + 8);
    for b in p.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'/') {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent(concat!("vana-client/", env!("CARGO_PKG_VERSION")))
        .timeout_global(Some(std::time::Duration::from_secs(600)))
        .build()
        .into()
}

/// `<base><version>/<rel>`: a URL, or a file under a local folder.
fn location(base: &str, version: &str, rel: &str) -> String {
    if remote(base) {
        format!("{base}{version}/{}", url_path(rel))
    } else {
        Path::new(base).join(version).join(rel).to_string_lossy().into_owned()
    }
}

/// The version's file list.
pub fn fetch_list(base: &str, version: &str) -> Result<Vec<Entry>> {
    if !safe_version(version) {
        bail!("game version {version:?}");
    }
    let at = location(base, version, "manifest.tsv");
    let text = if remote(base) {
        agent()
            .get(&at)
            .call()
            .with_context(|| at.clone())?
            .body_mut()
            .with_config()
            .limit(64 << 20)
            .read_to_string()
            .with_context(|| at.clone())?
    } else {
        std::fs::read_to_string(&at).with_context(|| at.clone())?
    };
    parse(&text).with_context(|| at)
}

/// The pinned version last checked complete in `game_dir` (the folder holding `FINAL FANTASY XI`).
pub fn stamped(game_dir: &Path) -> Option<String> {
    std::fs::read_to_string(game_dir.join(STAMP)).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// `game_dir` needs [`sync`] to be on `version`: an install is there and its stamp names another version (or none).
/// An empty `version` (no pinned version known) never needs it.
pub fn needed(game_dir: &Path, version: &str) -> bool {
    !version.trim().is_empty()
        && game_dir.join("FINAL FANTASY XI").join("VTABLE.DAT").is_file()
        && stamped(game_dir).as_deref() != Some(version.trim())
}

/// A file's SHA-1, read in 1 MB pieces.
pub fn file_sha1(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path).with_context(|| path.display().to_string())?;
    let mut ctx = ring::digest::Context::new(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY);
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        ctx.update(&buf[..n]);
    }
    Ok(hex::encode(ctx.finish()))
}

/// What a check found: the listed files whose copy is missing or different.
#[derive(Debug, Default)]
pub struct Plan {
    pub version: String,
    pub listed: usize,
    pub todo: Vec<Entry>,
}

impl Plan {
    pub fn bytes(&self) -> u64 {
        self.todo.iter().map(|e| e.size).sum()
    }
}

/// What [`sync`] did.
#[derive(Debug, Default)]
pub struct Report {
    pub listed: usize,
    pub fetched: usize,
    pub bytes: u64,
}

/// The phases, as `progress` gets them: (what, done, total).
pub type OnProgress<'a> = &'a (dyn Fn(&str, u64, u64) + Sync);

/// Checks every listed file under `game_dir`: missing or another size is to fetch; with `full`, a same-size file whose
/// SHA-1 differs too.
pub fn check(game_dir: &Path, version: &str, list: &[Entry], full: bool, progress: OnProgress) -> Plan {
    let total: u64 = if full { list.iter().map(|e| e.size).sum() } else { list.len() as u64 };
    let mut done = 0u64;
    let mut todo = Vec::new();
    for (i, e) in list.iter().enumerate() {
        let local = game_dir.join(&e.path);
        let same_size = std::fs::metadata(&local).is_ok_and(|m| m.is_file() && m.len() == e.size);
        let good = same_size && (!full || file_sha1(&local).is_ok_and(|h| h == e.sha1));
        if !good {
            todo.push(e.clone());
        }
        done += if full { e.size } else { 1 };
        if i % 200 == 0 || i + 1 == list.len() {
            let what = if full { "Checking the game files" } else { "Checking the game file sizes" };
            progress(&format!("{what}  ·  {} of {}", super::super::updater::thousands(i as u64 + 1), super::super::updater::thousands(list.len() as u64)), done, total);
        }
    }
    Plan { version: version.to_string(), listed: list.len(), todo }
}

/// Fetches one listed file into place: through `<file>.tlnew` (resumed when one is there), its size and SHA-1
/// checked before it replaces the old one.
/// Tries per file. A network error (a dropped connection, the host busy) waits [`retry_wait`] and tries again,
/// picking up where it stopped; so does a file that came down wrong (it starts over).
const TRIES: u32 = 6;

/// 1, 2, 4, 8, 16 s; at least 10 s when the host said it's busy (HTTP 429 / 503).
fn retry_wait(attempt: u32, busy: bool) -> std::time::Duration {
    let s = 1u64 << attempt.min(4);
    std::time::Duration::from_secs(if busy { s.max(10) } else { s })
}

fn busy(err: &anyhow::Error) -> bool {
    err.chain().any(|c| matches!(c.downcast_ref::<ureq::Error>(), Some(ureq::Error::StatusCode(429 | 503))))
}

fn fetch_one(
    agent: &ureq::Agent,
    base: &str,
    version: &str,
    game_dir: &Path,
    e: &Entry,
    on_bytes: &(dyn Fn(u64) + Sync),
) -> Result<()> {
    let dest = game_dir.join(&e.path);
    if let Some(d) = dest.parent() {
        std::fs::create_dir_all(d).with_context(|| d.display().to_string())?;
    }
    let tmp = PathBuf::from(format!("{}.tlnew", dest.display()));
    let src = location(base, version, &format!("files/{}", e.path));
    let last = std::cell::Cell::new(0u64);
    let mut wrong = 0;
    for attempt in 0..TRIES {
        if remote(base) {
            if let Err(err) = super::super::updater::download_with(agent, &src, &tmp, &|d, _| {
                on_bytes(d.saturating_sub(last.get()));
                last.set(d);
            }) {
                if attempt + 1 == TRIES {
                    return Err(err.context(e.path.clone()));
                }
                let wait = retry_wait(attempt, busy(&err));
                log::warn!("game files: {} (attempt {}): {err:#}; again in {wait:?}", e.path, attempt + 1);
                std::thread::sleep(wait);
                continue;
            }
        } else {
            std::fs::copy(&src, &tmp).with_context(|| src.clone())?;
            on_bytes(e.size);
        }
        let len = std::fs::metadata(&tmp).map_or(0, |m| m.len());
        if len == e.size && file_sha1(&tmp)? == e.sha1 {
            // A read-only game file (some copies of retail installs) can't be replaced as it is.
            if let Ok(m) = std::fs::metadata(&dest)
                && m.permissions().readonly()
            {
                let mut p = m.permissions();
                #[allow(clippy::permissions_set_readonly_false)]
                p.set_readonly(false);
                let _ = std::fs::set_permissions(&dest, p);
            }
            std::fs::rename(&tmp, &dest)
                .or_else(|_| std::fs::copy(&tmp, &dest).map(|_| ()).and_then(|_| std::fs::remove_file(&tmp)))
                .with_context(|| dest.display().to_string())?;
            return Ok(());
        }
        let _ = std::fs::remove_file(&tmp);
        log::warn!("game files: {} came down wrong (attempt {})", e.path, attempt + 1);
        wrong += 1;
        if wrong >= 2 {
            break;
        }
    }
    bail!("{} didn't download correctly", e.path)
}

/// Fetches every file of `plan`, [`WORKERS`] at a time.
pub fn fetch(base: &str, game_dir: &Path, plan: &Plan, progress: OnProgress) -> Result<u64> {
    let total = plan.bytes();
    let n = plan.todo.len();
    let next = AtomicUsize::new(0);
    let files_done = AtomicUsize::new(0);
    let bytes = AtomicU64::new(0);
    let failed: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    let report = |b: u64| {
        let d = bytes.fetch_add(b, Ordering::Relaxed) + b;
        progress(
            &format!(
                "Downloading game files  ·  {} of {}",
                super::super::updater::thousands(files_done.load(Ordering::Relaxed) as u64),
                super::super::updater::thousands(n as u64)
            ),
            d.min(total),
            total,
        );
    };
    // One agent for every worker: its connections are kept open and reused instead of a new one per file
    let agent = agent();
    let agent = &agent;
    std::thread::scope(|s| {
        for _ in 0..WORKERS.min(n.max(1)) {
            s.spawn(|| {
                loop {
                    if failed.lock().unwrap().is_some() {
                        return;
                    }
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(e) = plan.todo.get(i) else { return };
                    match fetch_one(agent, base, &plan.version, game_dir, e, &report) {
                        Ok(()) => {
                            files_done.fetch_add(1, Ordering::Relaxed);
                            report(0);
                        }
                        Err(err) => {
                            failed.lock().unwrap().get_or_insert(err);
                            return;
                        }
                    }
                }
            });
        }
    });
    if let Some(e) = failed.into_inner().unwrap() {
        return Err(e);
    }
    Ok(total)
}

/// Brings `game_dir` (the folder holding `FINAL FANTASY XI`) to `version` from `base` (see the module's notes).
/// `full`: check every file's SHA-1 even when the install says it is on `version` already. `patches`: this is the
/// client's own install, so the Timeless patches come out first and go back in after (their records are the
/// client's, beside its config: never for another folder).
pub fn sync(game_dir: &Path, version: &str, base: &str, full: bool, patches: bool, progress: OnProgress) -> Result<Report> {
    let ffxi = game_dir.join("FINAL FANTASY XI");
    progress("Reading the game file list", 0, 0);
    let list = fetch_list(base, version)?;
    // The Timeless patches and the HD faces out first: the files are checked as Square Enix made them.
    if patches && ffxi.join("VTABLE.DAT").is_file() {
        progress("Taking out Timeless XI's game file changes", 0, 0);
        if let Err(e) = super::server::unpatch_all(&ffxi) {
            log::warn!("game files: taking out the Timeless patches: {e:#}");
        }
    }
    // Square Enix's own record of the version these files are on: the same version needs only the sizes checked.
    let on_version = crate::patch::applied_version(&ffxi).is_some_and(|v| v == version);
    let plan = check(game_dir, version, &list, full || !on_version, progress);
    log::info!(
        "game files {version}: {} listed, {} to fetch ({:.1} MB; {} check)",
        plan.listed,
        plan.todo.len(),
        plan.bytes() as f64 / 1e6,
        if full || !on_version { "full" } else { "size" }
    );
    let bytes = if plan.todo.is_empty() { 0 } else { fetch(base, game_dir, &plan, progress)? };
    std::fs::write(game_dir.join(STAMP), format!("{version}\n")).context("writing the game version stamp")?;
    // The Timeless patches and the HD faces back in (the next start writes them anyway if this can't).
    if patches {
        progress("Putting Timeless XI's game file changes back", 0, 0);
        match super::server::repatch(&ffxi) {
            Ok(r) => log::info!("game files: Timeless patches back in ({} written)", r.written),
            Err(e) => log::warn!("game files: Timeless patches (the next start adds them): {e:#}"),
        }
    }
    Ok(Report { listed: plan.listed, fetched: plan.todo.len(), bytes })
}

/// The running sync, for a window to show.
#[derive(Clone, Debug)]
pub enum Job {
    Running(String, u64, u64),
    Done(Report2),
    Failed(String),
}

/// [`Report`] as a window keeps it.
#[derive(Clone, Debug, Default)]
pub struct Report2 {
    pub fetched: usize,
    pub bytes: u64,
}

/// Starts [`sync`] on a worker thread.
pub fn start(game_dir: PathBuf, version: String, base: String, full: bool) -> Arc<Mutex<Job>> {
    let job = Arc::new(Mutex::new(Job::Running("Starting".into(), 0, 0)));
    let j = job.clone();
    std::thread::spawn(move || {
        let set = |what: &str, d: u64, t: u64| *j.lock().unwrap() = Job::Running(what.to_string(), d, t);
        let out = sync(&game_dir, &version, &base, full, true, &set);
        *j.lock().unwrap() = match out {
            Ok(r) => {
                log::info!("game files: on {version} ({} fetched, {:.1} MB)", r.fetched, r.bytes as f64 / 1e6);
                Job::Done(Report2 { fetched: r.fetched, bytes: r.bytes })
            }
            Err(e) => {
                log::warn!("game files: {e:#}");
                Job::Failed(format!("{e:#}"))
            }
        };
    });
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sha(b: &[u8]) -> String {
        hex::encode(ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, b))
    }

    #[test]
    fn list_parses_crlf_and_refuses_bad_lines() {
        let t = "# Timeless XI game 30261204_0\tpath\tsize\tsha1\r\nFINAL FANTASY XI/arw_e.ani\t9052\ta793cbabc1c56ad8bba7d6304ee25c983e92528a\r\n";
        let l = parse(t).unwrap();
        assert_eq!(l, vec![Entry { path: "FINAL FANTASY XI/arw_e.ani".into(), size: 9052, sha1: "a793cbabc1c56ad8bba7d6304ee25c983e92528a".into() }]);
        assert!(parse("../evil\t1\ta793cbabc1c56ad8bba7d6304ee25c983e92528a\n").is_err());
        assert!(parse("C:/evil\t1\ta793cbabc1c56ad8bba7d6304ee25c983e92528a\n").is_err());
        assert!(parse("ok\tx\ta793cbabc1c56ad8bba7d6304ee25c983e92528a\n").is_err());
        assert!(parse("ok\t1\tnothex\n").is_err());
        assert!(parse("# only a header\n").is_err());
    }

    #[test]
    fn paths_become_urls() {
        assert_eq!(url_path("FINAL FANTASY XI/ROM/118/109.DAT"), "FINAL%20FANTASY%20XI/ROM/118/109.DAT");
        assert_eq!(location("https://h/game/", "30261204_0", "files/a b"), "https://h/game/30261204_0/files/a%20b");
    }

    #[test]
    fn needed_follows_the_stamp() {
        let d = std::env::temp_dir().join(format!("tl-pinned-needed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("FINAL FANTASY XI")).unwrap();
        assert!(!needed(&d, "30261204_0"), "no install there");
        std::fs::write(d.join("FINAL FANTASY XI/VTABLE.DAT"), b"x").unwrap();
        assert!(needed(&d, "30261204_0"));
        assert!(!needed(&d, ""), "no pinned version known");
        std::fs::write(d.join(STAMP), "30261204_0\n").unwrap();
        assert!(!needed(&d, "30261204_0"));
        assert!(needed(&d, "30270101_0"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A local "host" folder: missing, short and same-size-but-wrong files are fetched (the last only with `full`),
    /// unlisted files are left alone, and a file that comes down wrong fails the run.
    #[test]
    fn check_and_fetch_from_a_folder() {
        let root = std::env::temp_dir().join(format!("tl-pinned-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (host, game) = (root.join("host"), root.join("game"));
        let files: [(&str, &[u8]); 4] =
            [("FINAL FANTASY XI/a.DAT", b"aaaa"), ("FINAL FANTASY XI/ROM/1/b.DAT", b"bbbb"), ("FINAL FANTASY XI/c.DAT", b"cc"), ("PlayOnlineViewer/data/dic/d", b"d")];
        let mut list = String::from("# test\tpath\tsize\tsha1\r\n");
        for (p, b) in files {
            let f = host.join("v1/files").join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(&f, b).unwrap();
            list.push_str(&format!("{p}\t{}\t{}\r\n", b.len(), sha(b)));
        }
        std::fs::write(host.join("v1/manifest.tsv"), &list).unwrap();
        // The install: a.DAT right, b.DAT same size but different, c.DAT short, d missing, one unlisted file.
        std::fs::create_dir_all(game.join("FINAL FANTASY XI/ROM/1")).unwrap();
        std::fs::write(game.join("FINAL FANTASY XI/a.DAT"), b"aaaa").unwrap();
        std::fs::write(game.join("FINAL FANTASY XI/ROM/1/b.DAT"), b"BBBB").unwrap();
        std::fs::write(game.join("FINAL FANTASY XI/c.DAT"), b"c").unwrap();
        std::fs::write(game.join("FINAL FANTASY XI/mine.DAT"), b"keep").unwrap();
        let base = format!("{}{}", host.display(), std::path::MAIN_SEPARATOR);
        let l = fetch_list(&base, "v1").unwrap();
        let none = |_: &str, _: u64, _: u64| {};
        let quick = check(&game, "v1", &l, false, &none);
        assert_eq!(quick.todo.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(), ["FINAL FANTASY XI/c.DAT", "PlayOnlineViewer/data/dic/d"]);
        let plan = check(&game, "v1", &l, true, &none);
        assert_eq!(plan.todo.len(), 3, "the same-size wrong file too");
        fetch(&base, &game, &plan, &none).unwrap();
        assert!(check(&game, "v1", &l, true, &none).todo.is_empty());
        assert_eq!(std::fs::read(game.join("FINAL FANTASY XI/mine.DAT")).unwrap(), b"keep");
        // The host's copy damaged: the download is refused and the old file stays.
        std::fs::write(host.join("v1/files/FINAL FANTASY XI/a.DAT"), b"zzzz").unwrap();
        std::fs::write(game.join("FINAL FANTASY XI/a.DAT"), b"aaa").unwrap();
        let p = check(&game, "v1", &l, true, &none);
        assert!(fetch(&base, &game, &p, &none).is_err());
        assert_eq!(std::fs::read(game.join("FINAL FANTASY XI/a.DAT")).unwrap(), b"aaa");
        let _ = std::fs::remove_dir_all(&root);
    }
}
