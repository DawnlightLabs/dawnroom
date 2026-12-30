//! Old update installers. On Windows the updater plugin (2.14.1, `make_temp_dir` and `write_to_temp`)
//! writes each update to `%TEMP%\Dawnroom-<version>-updater-<6 random>\Dawnroom-<version>-installer.exe`
//! and exits into it, so nobody deletes it. Studio does, a little after it starts.
//! On Linux and macOS the plugin removes its own folders, and their names (`tauri_current_app…`) are
//! shared by every Tauri app, so nothing is touched there.

use std::path::Path;
use std::time::{Duration, SystemTime};

/// The installer reopens Studio just before it closes itself: give it time to let go of its file.
const WAIT: Duration = Duration::from_secs(30);

/// Cleans the temp folder in the background. `app` is the name the plugin puts in front (productName).
pub fn clean_later(app: String) {
    if !cfg!(windows) {
        return;
    }
    let started = SystemTime::now();
    std::thread::spawn(move || {
        std::thread::sleep(WAIT);
        clean(&std::env::temp_dir(), &app, started);
    });
}

/// Deletes the updater folders directly inside `temp` that were made before `started` (a newer one is
/// this Studio's own update, being installed). A folder goes only if it holds its installer and nothing
/// else, or nothing at all. A locked installer is still running: it's left for the next start.
fn clean(temp: &Path, app: &str, started: SystemTime) {
    let Ok(entries) = std::fs::read_dir(temp) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(version) = name.to_str().and_then(|n| updater_version(n, app)) else { continue };
        // DirEntry's metadata doesn't follow links, and a link (or junction) isn't a dir here.
        let old = entry.metadata().is_ok_and(|m| m.is_dir() && m.modified().is_ok_and(|t| t < started));
        if !old {
            continue;
        }
        let dir = entry.path();
        let Ok(files) = std::fs::read_dir(&dir).and_then(|d| d.collect::<Result<Vec<_>, _>>()) else { continue };
        let installer = format!("{app}-{version}-installer.exe");
        let removed = match files.as_slice() {
            [] => true,
            [f] if f.file_name() == installer.as_str() && f.file_type().is_ok_and(|t| t.is_file()) => std::fs::remove_file(f.path()).is_ok(),
            _ => false,
        };
        if removed {
            let _ = std::fs::remove_dir(&dir); // only ever removes an empty folder
        }
    }
}

/// The version in `<app>-<version>-updater-<6 letters or digits>`, or None for any other name.
fn updater_version<'a>(name: &'a str, app: &str) -> Option<&'a str> {
    let (version, random) = name.strip_prefix(app)?.strip_prefix('-')?.rsplit_once("-updater-")?;
    let random_ok = random.len() == 6 && random.bytes().all(|b| b.is_ascii_alphanumeric());
    (random_ok && semver::Version::parse(version).is_ok()).then_some(version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn later() -> SystemTime {
        SystemTime::now() + Duration::from_secs(60)
    }

    /// An updater folder like the plugin's, with its installer.
    fn leftover(temp: &Path, folder: &str, version: &str) -> PathBuf {
        let dir = temp.join(folder);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join(format!("Dawnroom-{version}-installer.exe")), b"MZ").unwrap();
        dir
    }

    #[test]
    fn removes_old_updater_folders() {
        let temp = tempfile::tempdir().unwrap();
        leftover(temp.path(), "Dawnroom-0.1.1-updater-iLcjWh", "0.1.1");
        leftover(temp.path(), "Dawnroom-0.2.0-beta.1-updater-a1B2c3", "0.2.0-beta.1");
        fs::create_dir(temp.path().join("Dawnroom-0.1.2-updater-Empty1")).unwrap();
        clean(temp.path(), "Dawnroom", later());
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 0);
    }

    #[test]
    fn look_alikes_survive() {
        let temp = tempfile::tempdir().unwrap();
        let t = temp.path();
        for name in [
            "Dawnroom-0.1.1-updater-iLcjW",         // 5 random characters
            "Dawnroom-0.1.1-updater-iLcjWh7",       // 7
            "Dawnroom-0.1.1-updater-iLc-Wh",        // not a letter or digit
            "Dawnroom-0.1.1-updater-iLcjWh-backup", // more after it
            "My-Dawnroom-0.1.1-updater-iLcjWh",     // more before it
            "Dawnroom2-0.1.1-updater-iLcjWh",       // another app
            "dawnroom-0.1.1-updater-iLcjWh",        // another app (the plugin writes the name exactly)
            "Dawnroom-latest-updater-iLcjWh",       // not a version
            "Dawnroom-0.1-updater-iLcjWh",
            "Dawnroom-0.1.1-installer-iLcjWh",
            "Dawnroom",
            "tauri_current_appiLcjWh",
        ] {
            // One folder each: some names differ only by case, which Windows can't hold side by side.
            let own = t.join(name.len().to_string() + name);
            fs::create_dir(&own).unwrap();
            let dir = leftover(&own, name, "0.1.1");
            clean(&own, "Dawnroom", later());
            assert!(dir.join("Dawnroom-0.1.1-installer.exe").exists(), "{name} was touched");
        }
        // The right name, but not what the updater leaves inside.
        let extra = leftover(t, "Dawnroom-0.1.1-updater-Extra1", "0.1.1");
        fs::write(extra.join("notes.txt"), b"mine").unwrap();
        let other_version = leftover(t, "Dawnroom-0.1.1-updater-Other1", "0.1.0");
        let nested = t.join("Dawnroom-0.1.1-updater-Nested");
        fs::create_dir_all(nested.join("Dawnroom-0.1.1-installer.exe")).unwrap();
        // A file with the folder's name, and a real leftover one level down.
        let file = t.join("Dawnroom-0.1.1-updater-aFile1");
        fs::write(&file, b"mine").unwrap();
        fs::create_dir(t.join("deeper")).unwrap();
        let deeper = leftover(&t.join("deeper"), "Dawnroom-0.1.1-updater-iLcjWh", "0.1.1");
        clean(t, "Dawnroom", later());
        assert_eq!(fs::read_dir(&extra).unwrap().count(), 2);
        assert_eq!(fs::read_dir(&other_version).unwrap().count(), 1);
        assert!(nested.join("Dawnroom-0.1.1-installer.exe").is_dir());
        assert!(file.is_file());
        assert_eq!(fs::read_dir(&deeper).unwrap().count(), 1);
    }

    #[test]
    fn an_update_made_since_studio_started_survives() {
        let temp = tempfile::tempdir().unwrap();
        let started = SystemTime::now() - Duration::from_secs(5);
        let dir = leftover(temp.path(), "Dawnroom-0.1.2-updater-iLcjWh", "0.1.2");
        clean(temp.path(), "Dawnroom", started);
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    }

    #[test]
    fn links_are_never_followed() {
        let temp = tempfile::tempdir().unwrap();
        let away = tempfile::tempdir().unwrap();
        let target = leftover(away.path(), "Dawnroom-0.1.1-updater-iLcjWh", "0.1.1");
        let link = temp.path().join("Dawnroom-0.1.1-updater-iLcjWh");
        // A junction on Windows: making one needs no special rights.
        #[cfg(windows)]
        assert!(std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&link).arg(&target).output().unwrap().status.success());
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &link).unwrap();
        clean(temp.path(), "Dawnroom", later());
        assert!(link.join("Dawnroom-0.1.1-installer.exe").exists());
        assert_eq!(fs::read_dir(target).unwrap().count(), 1);
    }

    #[cfg(windows)]
    #[test]
    fn a_locked_installer_waits_for_the_next_start() {
        use std::os::windows::fs::OpenOptionsExt;
        let temp = tempfile::tempdir().unwrap();
        let dir = leftover(temp.path(), "Dawnroom-0.1.1-updater-iLcjWh", "0.1.1");
        let exe = dir.join("Dawnroom-0.1.1-installer.exe");
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(&exe).unwrap(); // FILE_SHARE_READ
        clean(temp.path(), "Dawnroom", later());
        assert!(exe.exists());
        drop(held);
        clean(temp.path(), "Dawnroom", later());
        assert!(!dir.exists());
    }
}
