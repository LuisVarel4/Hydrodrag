//! Saved scenarios: JSON files in the user's config directory.
//!
//! | OS      | Folder                                              |
//! |---------|-----------------------------------------------------|
//! | Windows | `%APPDATA%\Hydrodrag\scenarios`                     |
//! | Linux   | `$XDG_CONFIG_HOME/Hydrodrag/scenarios` (`~/.config`) |
//! | macOS   | `~/Library/Application Support/Hydrodrag/scenarios` |

use std::path::{Path, PathBuf};

use hydro_core::Scenario;

/// The app's own folder. On Windows this stays `%APPDATA%\Hydrodrag`, where
/// v0.1 saved scenarios, so existing files are still found.
pub fn app_dir() -> PathBuf {
    directories::BaseDirs::new()
        .map(|d| d.config_dir().join("Hydrodrag"))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn dir() -> PathBuf {
    app_dir().join("scenarios")
}

/// Opens a folder in the system file manager (Explorer, Finder, or the
/// desktop's default on Linux). Returns at once; errors are ignored.
pub fn open_in_file_manager(path: &Path) {
    #[cfg(target_os = "windows")]
    let program = "explorer";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let program = "xdg-open";

    let mut cmd = std::process::Command::new(program);
    cmd.arg(path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // Inside an AppImage, LD_LIBRARY_PATH and friends point at the bundled
    // libraries; the system file manager must not inherit them.
    #[cfg(target_os = "linux")]
    if std::env::var_os("APPIMAGE").is_some() {
        for var in ["LD_LIBRARY_PATH", "LD_PRELOAD", "PYTHONPATH", "PYTHONHOME", "GDK_PIXBUF_MODULE_FILE"] {
            cmd.env_remove(var);
        }
    }
    let _ = cmd.spawn();
}

fn file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let clean = clean.trim();
    format!("{}.json", if clean.is_empty() { "scenario" } else { clean })
}

pub fn save(sc: &Scenario) -> std::io::Result<PathBuf> {
    let d = dir();
    std::fs::create_dir_all(&d)?;
    let path = d.join(file_name(&sc.name));
    std::fs::write(&path, sc.to_json())?;
    Ok(path)
}

pub fn list() -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(dir()) else { return Vec::new() };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let p = e.path();
            if p.extension()? != "json" {
                return None;
            }
            Some(p.file_stem()?.to_string_lossy().into_owned())
        })
        .collect();
    names.sort();
    names
}

pub fn load(name: &str) -> Result<Scenario, String> {
    let text = std::fs::read_to_string(dir().join(format!("{name}.json"))).map_err(|e| e.to_string())?;
    Scenario::from_json(&text).map_err(|e| e.to_string())
}

pub fn delete(name: &str) {
    let _ = std::fs::remove_file(dir().join(format!("{name}.json")));
}
