//! Fichiers .wkt, fichiers récents, sauvegarde automatique, dictionnaire perso, réglages.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const EXT: &str = "wkt";

pub fn data_dir() -> PathBuf {
    // Dossier de données à part, pour les captures et les essais (« WORKYT_ULTRA_DONNEES »).
    if let Some(d) = std::env::var_os("WORKYT_ULTRA_DONNEES") {
        let dir = PathBuf::from(d);
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    let dir = directories::ProjectDirs::from("fr", "Workyt", "Workyt Ultra")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| std::env::temp_dir().join("workyt-ultra"));
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Écriture atomique : fichier temporaire puis renommage. Un plantage pendant
/// l'enregistrement ne laisse jamais une fiche à moitié écrite.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, bytes).map_err(|e| format!("Écriture impossible : {e}"))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Écriture impossible : {e}")
    })
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Recent {
    pub path: PathBuf,
    pub title: String,
    pub opened_at: u64,
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn recents() -> Vec<Recent> {
    fs::read_to_string(data_dir().join("recent.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<Recent>>(&s).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|r| r.path.exists())
        .collect()
}

pub fn touch_recent(path: &Path, title: &str) {
    let mut list = recents();
    list.retain(|r| r.path != path);
    list.insert(
        0,
        Recent {
            path: path.to_path_buf(),
            title: title.to_string(),
            opened_at: now(),
        },
    );
    list.truncate(12);
    if let Ok(json) = serde_json::to_vec(&list) {
        let _ = write_atomic(&data_dir().join("recent.json"), &json);
    }
}

pub fn autosave_path() -> PathBuf {
    data_dir().join(format!("autosave.{EXT}"))
}

pub fn write_autosave(json: &str) {
    let _ = write_atomic(&autosave_path(), json.as_bytes());
}

pub fn clear_autosave() {
    let _ = fs::remove_file(autosave_path());
}

pub fn read_autosave() -> Option<String> {
    fs::read_to_string(autosave_path()).ok()
}

pub fn personal_dictionary() -> Vec<String> {
    fs::read_to_string(data_dir().join("mots.txt"))
        .map(|s| {
            s.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

pub fn save_personal_dictionary(words: &[String]) {
    let _ = write_atomic(&data_dir().join("mots.txt"), words.join("\n").as_bytes());
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub reduced_motion: bool,
    pub spellcheck: bool,
    pub grammar: bool,
    pub ui_scale: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            reduced_motion: false,
            spellcheck: true,
            grammar: true,
            ui_scale: 1.0,
        }
    }
}

pub fn load_settings() -> Settings {
    fs::read_to_string(data_dir().join("settings.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(s: &Settings) {
    if let Ok(json) = serde_json::to_vec_pretty(s) {
        let _ = write_atomic(&data_dir().join("settings.json"), &json);
    }
}

pub fn file_title(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Fiche".into())
}

/// Nom de fichier sûr pour Windows et Linux à partir d'un titre.
pub fn safe_name(title: &str) -> String {
    let s: String = title
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() {
                '-'
            } else {
                c
            }
        })
        .collect();
    let s = s.trim().trim_end_matches('.').to_string();
    if s.is_empty() {
        "fiche".into()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_replaces() {
        let dir = std::env::temp_dir().join(format!("wkt-test-{}", std::process::id()));
        let p = dir.join("a.wkt");
        write_atomic(&p, b"un").unwrap();
        write_atomic(&p, b"deux").unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "deux");
        assert!(!dir.join("a.wkt.tmp").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn safe_names() {
        assert_eq!(safe_name("Leçon: les fractions?"), "Leçon- les fractions-");
        assert_eq!(safe_name("  ."), "fiche");
    }
}
