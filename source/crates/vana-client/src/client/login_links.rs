//! The official closed alpha uses the website for registration and recovery.
//! Never construct a URL from an account, password or server text field.
pub const CREATE: &str = "https://timelessxi.gg/account.html#tester";
pub const LINKS: [(&str, &str); 3] = [
    ("Forgot password?", "https://timelessxi.gg/getting-started.html#password-help"),
    ("Application status", "https://timelessxi.gg/apply.html"),
    ("Get help", "https://timelessxi.gg/getting-started.html#help"),
];

pub fn enabled(timeless_form: bool, server: &str) -> bool {
    timeless_form && server.trim().eq_ignore_ascii_case(super::timeless::manifest::DEFAULT_HOST)
}

pub fn open(url: &'static str) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    let opener = "explorer.exe";
    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let opener = "xdg-open";
    let mut child = std::process::Command::new(opener).arg(url).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_form_only() {
        assert!(enabled(true, "PLAY.timelessxi.gg"));
        assert!(!enabled(false, "play.timelessxi.gg"));
        assert!(!enabled(true, "localhost"));
        assert!(!enabled(true, "play.timelessxi.gg.example"));
    }

    #[test]
    fn fixed_destinations() {
        for url in LINKS.iter().map(|l| l.1).chain([CREATE]) {
            assert!(url.starts_with("https://timelessxi.gg/"));
            assert!(!url.contains('?'));
        }
    }
}
