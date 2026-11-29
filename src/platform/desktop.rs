//! The desktop around the app: opening links, the user's default browser.

use std::process::{Command, Stdio};

fn spawn(mut child: std::process::Child) {
    // Reaped in the background, so no zombie stays behind.
    drop(std::thread::spawn(move || child.wait()));
}

/// Open `url` in the default browser.
#[cfg(unix)]
pub(crate) fn open_url(url: &str) -> std::io::Result<()> {
    let child = Command::new("xdg-open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    spawn(child);
    Ok(())
}

#[cfg(not(unix))]
pub(crate) fn open_url(url: &str) -> std::io::Result<()> {
    let child = Command::new("cmd")
        .args(["/C", "start", ""])
        .arg(format!("\"{url}\""))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    spawn(child);
    Ok(())
}

/// Open `url` with the first of `programs` that starts, else in the default browser.
pub(crate) fn open_url_in(programs: &[&str], url: &str) -> std::io::Result<()> {
    for program in programs {
        let name = if cfg!(windows) && !program.ends_with(".exe") { format!("{program}.exe") } else { program.to_string() };
        if let Ok(child) = Command::new(&name)
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            spawn(child);
            return Ok(());
        }
    }
    open_url(url)
}

/// The default browser's yt-dlp spec hint. Linux can ask xdg-settings; Windows opens the default
/// browser through `cmd` and detects installed browsers from PATH in `auth::on_path`.
#[cfg(unix)]
pub(crate) fn default_browser_id() -> Option<String> {
    std::env::var("XDG_DEFAULT_BROWSER").ok().filter(|s| !s.is_empty()).or_else(|| {
        let out = Command::new("xdg-settings").args(["get", "default-web-browser"]).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
    })
}

#[cfg(not(unix))]
pub(crate) fn default_browser_id() -> Option<String> {
    None
}
