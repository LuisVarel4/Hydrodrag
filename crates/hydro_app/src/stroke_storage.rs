//! Saved strokes: JSON files in a `strokes` folder next to the scenarios.

use std::path::PathBuf;

use hydro_core::Stroke;

pub fn dir() -> PathBuf {
    crate::storage::app_dir().join("strokes")
}

fn file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let clean = clean.trim();
    format!("{}.json", if clean.is_empty() { "stroke" } else { clean })
}

pub fn save(st: &Stroke) -> std::io::Result<PathBuf> {
    let d = dir();
    std::fs::create_dir_all(&d)?;
    let path = d.join(file_name(&st.name));
    std::fs::write(&path, st.to_json())?;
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

pub fn load(name: &str) -> Result<Stroke, String> {
    let text = std::fs::read_to_string(dir().join(format!("{name}.json"))).map_err(|e| e.to_string())?;
    Stroke::from_json(&text).map_err(|e| e.to_string())
}

pub fn delete(name: &str) {
    let _ = std::fs::remove_file(dir().join(format!("{name}.json")));
}
