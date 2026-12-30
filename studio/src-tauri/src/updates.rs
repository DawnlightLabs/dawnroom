//! Updates through Tauri's updater: Studio checks the release's latest.json once a day (the window
//! decides when, and whether updates are on), downloads the signed installer in the background and
//! keeps it. "Restart to update" installs it and reopens Studio; otherwise Quit from the tray
//! installs it without reopening. The installer's own hook stops the engine first, and it replaces
//! Studio, the engine (`dawnroom`) and the registry together; the data folder is never touched.

use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Manager, Url};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::log;

/// The downloaded update, waiting to be installed.
#[derive(Default)]
pub struct Pending {
    update: Mutex<Option<(Update, Vec<u8>)>>,
    /// Held during a check, so a second one (the window reloaded, or Tauri sent the command again)
    /// waits for the first and gets its answer instead of downloading twice.
    checking: tauri::async_runtime::Mutex<()>,
}

/// The plugin has no timeouts of its own: without these, a connection that goes quiet would leave
/// the check waiting for as long as Studio runs. The download may take as long as it keeps moving.
const CONNECT: Duration = Duration::from_secs(20);
const QUIET: Duration = Duration::from_secs(60);

/// Tests point Studio at a fake release with `DAWNROOM_UPDATE_JSON` (a latest.json URL). Only a
/// loopback https address is taken, and only then is its self-signed certificate accepted; the
/// update's signature is checked either way.
fn test_endpoint() -> Option<Url> {
    let url = Url::parse(&std::env::var("DAWNROOM_UPDATE_JSON").ok()?).ok()?;
    let loopback = matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
    (url.scheme() == "https" && loopback).then_some(url)
}

/// Checks for a newer version and downloads it. Returns its version when one is ready. Every answer
/// leaves a line in Studio's log.
#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<String>, String> {
    let pending = app.state::<Pending>();
    let _one_at_a_time = pending.checking.lock().await;
    if let Some(v) = update_ready(app.clone()) {
        return Ok(Some(v));
    }
    match download(&app).await {
        Ok(Some((update, bytes))) => {
            let version = update.version.clone();
            *pending.update.lock().unwrap() = Some((update, bytes));
            log::line(&app, &format!("Update {version} downloaded, ready to install."));
            Ok(Some(version))
        }
        Ok(None) => {
            log::line(&app, &format!("Checked for updates: nothing newer than {}.", app.package_info().version));
            Ok(None)
        }
        Err(e) => {
            let why = explain(&e);
            log::line(&app, &format!("Update check failed: {why}"));
            Err(why)
        }
    }
}

/// Asks the latest release for a newer version and downloads it (the plugin checks its signature).
async fn download(app: &AppHandle) -> tauri_plugin_updater::Result<Option<(Update, Vec<u8>)>> {
    let mut builder = app.updater_builder();
    let test = test_endpoint();
    let self_signed = test.is_some();
    if let Some(url) = test {
        builder = builder.endpoints(vec![url])?;
    }
    let updater = builder.configure_client(move |c| c.connect_timeout(CONNECT).read_timeout(QUIET).danger_accept_invalid_certs(self_signed)).build()?;
    let Some(update) = updater.check().await? else { return Ok(None) };
    // A .deb install can only take a .deb. When the release lists no `linux-x86_64-deb`, the plugin
    // falls back to the AppImage, which it would download and then refuse to install: skip it.
    if wrong_package(&update) {
        return Ok(None);
    }
    let bytes = update.download(|_, _| {}, || {}).await?;
    Ok(Some((update, bytes)))
}

/// An error with its causes: reqwest's own text stops at "error sending request".
fn explain(e: &dyn std::error::Error) -> String {
    let mut text = e.to_string();
    let mut cause = e.source();
    while let Some(c) = cause {
        let c_text = c.to_string();
        if !text.contains(&c_text) {
            text = format!("{text}: {c_text}");
        }
        cause = c.source();
    }
    text
}

/// The version that's downloaded and waiting, if any.
#[tauri::command]
pub fn update_ready(app: AppHandle) -> Option<String> {
    app.state::<Pending>().update.lock().unwrap().as_ref().map(|(u, _)| u.version.clone())
}

/// "Restart to update": stops the engine, installs and reopens Studio.
#[tauri::command]
pub fn update_install(app: AppHandle) -> Result<(), String> {
    install(&app, true)
}

/// Installs the waiting update, if any. On Windows the installer takes over and Studio exits here.
/// If it can't start, the update goes back to waiting: the next try, or Quit, installs it.
pub fn install(app: &AppHandle, restart: bool) -> Result<(), String> {
    let Some((update, bytes)) = app.state::<Pending>().update.lock().unwrap().take() else { return Ok(()) };
    crate::stop_engine();
    log::line(app, &format!("Installing update {}.", update.version));
    if let Err(e) = update.clone().restart_after_install(restart).install(&bytes) {
        let why = explain(&e);
        log::line(app, &format!("Update {} not installed: {why}", update.version));
        *app.state::<Pending>().update.lock().unwrap() = Some((update, bytes));
        return Err(why);
    }
    // Linux (AppImage): the file was replaced in place; reopen it or just leave.
    if restart {
        app.restart();
    }
    Ok(())
}

/// True when this is a .deb install and the update on offer is an AppImage.
fn wrong_package(update: &Update) -> bool {
    use tauri::utils::{config::BundleType, platform::bundle_type};
    bundle_type() == Some(BundleType::Deb) && update.download_url.path().to_ascii_lowercase().ends_with(".appimage")
}

#[cfg(test)]
mod tests {
    use super::explain;

    #[derive(Debug)]
    struct Failed(&'static str, Option<Box<Failed>>);
    impl std::fmt::Display for Failed {
        fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str(self.0)
        }
    }
    impl std::error::Error for Failed {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            self.1.as_deref().map(|e| e as _)
        }
    }

    #[test]
    fn a_logged_error_says_why() {
        let e = Failed("error sending request", Some(Box::new(Failed("operation timed out", None))));
        assert_eq!(explain(&e), "error sending request: operation timed out");
        // Causes the text already names aren't repeated.
        let e = Failed("download failed: timed out", Some(Box::new(Failed("timed out", None))));
        assert_eq!(explain(&e), "download failed: timed out");
    }
}
