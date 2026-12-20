//! Saved scenarios: JSON files in the user's config directory.

use std::path::PathBuf;

use hydro_core::Scenario;

pub fn dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Hydrodrag").join("scenarios")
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
