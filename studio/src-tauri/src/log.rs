//! Studio's own log: `studio.log`, beside the engine's `engine.log` in the app's log folder. For
//! things that happen in the background, where nobody sees an error.

use std::io::Write;

use tauri::{AppHandle, Manager};

/// Adds one line with the time (UTC). A log that can't be written is ignored.
pub fn line(app: &AppHandle, text: &str) {
    let Ok(dir) = app.path().app_log_dir() else { return };
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("studio.log");
    crate::rotate_log(&path, 10_000_000, 3);
    let now = time::OffsetDateTime::now_utc().replace_nanosecond(0).ok();
    let now = now.and_then(|t| t.format(&time::format_description::well_known::Rfc3339).ok()).unwrap_or_default();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{now} {text}");
    }
}
