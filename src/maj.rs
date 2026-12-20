//! Mises à jour par les versions publiées sur GitHub (`workytfr/workyt-ultra`).
//!
//! Au démarrage, l'application lit la dernière version publiée. Si elle est plus récente :
//! - installée avec l'installeur : l'installeur est téléchargé en arrière-plan, vérifié avec
//!   `SHA256SUMS.txt`, puis lancé en mode silencieux quand l'application se ferme (ou tout de
//!   suite avec « Installer et redémarrer ») ;
//! - version portable : on propose seulement d'ouvrir la page de téléchargement ;
//! - version du Microsoft Store : rien, c'est le Store qui met à jour (règle du Store).
//!
//! Un installeur dont l'empreinte ne correspond pas n'est jamais lancé.

use crate::net;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub const DEPOT: &str = "workytfr/workyt-ultra";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const SETUP: &str = "-x64-Setup.exe";
const SOMMES: &str = "SHA256SUMS.txt";
const TAILLE_MAX: u64 = 300 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Installation {
    /// Installée par `Setup.exe` (dossier avec `Uninstall.exe`).
    Installeur,
    Portable,
    Store,
}

pub fn installation() -> Installation {
    let Ok(exe) = std::env::current_exe() else {
        return Installation::Portable;
    };
    if exe
        .to_string_lossy()
        .to_lowercase()
        .contains("\\windowsapps\\")
    {
        return Installation::Store;
    }
    match exe.parent() {
        Some(d) if d.join("Uninstall.exe").exists() => Installation::Installeur,
        _ => Installation::Portable,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Nouvelle {
    pub version: String,
    /// Page de la version sur GitHub.
    pub page: String,
    /// (nom du fichier, adresse) de l'installeur.
    pub setup: Option<(String, String)>,
    pub sommes: Option<String>,
}

/// « v1.2.3 » ou « 1.2.3 » → (1, 2, 3). Les préversions (« 1.2.3-beta ») sont refusées.
pub fn numero(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    let mut it = s.split('.');
    let a = it.next()?.parse().ok()?;
    let b = it.next()?.parse().ok()?;
    let c = it.next()?.parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    Some((a, b, c))
}

pub fn plus_recente(candidate: &str, actuelle: &str) -> bool {
    match (numero(candidate), numero(actuelle)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// Lit la réponse de `GET /repos/{depot}/releases/latest`.
pub fn lire_version(v: &Value, actuelle: &str) -> Option<Nouvelle> {
    if v.get("draft").and_then(Value::as_bool).unwrap_or(false)
        || v.get("prerelease")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    {
        return None;
    }
    let tag = v.get("tag_name")?.as_str()?;
    if !plus_recente(tag, actuelle) {
        return None;
    }
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    let mut setup = None;
    let mut sommes = None;
    for a in v
        .get("assets")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let (Some(nom), Some(url)) = (
            a.get("name").and_then(Value::as_str),
            a.get("browser_download_url").and_then(Value::as_str),
        ) else {
            continue;
        };
        if !url.starts_with("https://github.com/") {
            continue;
        }
        if nom == SOMMES {
            sommes = Some(url.to_string());
        } else if nom.ends_with(SETUP) && nom.contains(&version) {
            setup = Some((nom.to_string(), url.to_string()));
        }
    }
    let page = v
        .get("html_url")
        .and_then(Value::as_str)
        .filter(|u| u.starts_with("https://github.com/"))
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://github.com/{DEPOT}/releases/latest"));
    Some(Nouvelle {
        version,
        page,
        setup,
        sommes,
    })
}

/// Cherche une version plus récente que celle-ci.
pub fn chercher() -> Result<Option<Nouvelle>, String> {
    let url = format!("https://api.github.com/repos/{DEPOT}/releases/latest");
    let v = net::send_json(
        "GET",
        &url,
        &[
            ("Accept", "application/vnd.github+json".into()),
            ("X-GitHub-Api-Version", "2022-11-28".into()),
        ],
        None,
        15,
    )?;
    Ok(lire_version(&v, VERSION))
}

/// L'empreinte de `nom` dans un fichier `SHA256SUMS.txt`.
pub fn empreinte(sommes: &str, nom: &str) -> Option<String> {
    sommes.lines().find_map(|l| {
        let (h, f) = l.trim().split_once(char::is_whitespace)?;
        let f = f.trim().trim_start_matches('*');
        (f == nom && h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| h.to_ascii_lowercase())
    })
}

pub fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn dossier() -> PathBuf {
    std::env::temp_dir().join("workyt-ultra-maj")
}

/// Télécharge l'installeur et vérifie son empreinte. Renvoie son chemin.
pub fn telecharger(n: &Nouvelle) -> Result<PathBuf, String> {
    let (nom, url) = n
        .setup
        .clone()
        .ok_or("Pas d'installeur dans cette version.")?;
    let sommes = n
        .sommes
        .as_deref()
        .ok_or("Pas de fichier d'empreintes dans cette version.")?;
    let (_, texte) = net::get_text(sommes)?;
    let attendu = empreinte(&texte, &nom).ok_or("Empreinte de l'installeur introuvable.")?;

    let mut resp = net::agent(600)
        .get(&url)
        .header("Accept", "application/octet-stream")
        .call()
        .map_err(|e| format!("Téléchargement impossible : {e}"))?;
    let status = resp.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(net::http_error(status, ""));
    }
    let data = resp
        .body_mut()
        .with_config()
        .limit(TAILLE_MAX)
        .read_to_vec()
        .map_err(|e| format!("Téléchargement interrompu : {e}"))?;
    if sha256_hex(&data) != attendu {
        return Err("L'installeur téléchargé est abîmé : mise à jour annulée.".into());
    }
    let dir = dossier();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let chemin = dir.join(&nom);
    std::fs::write(&chemin, &data).map_err(|e| e.to_string())?;
    Ok(chemin)
}

/// Chaîne PowerShell entre apostrophes.
fn ps(s: &Path) -> String {
    format!("'{}'", s.to_string_lossy().replace('\'', "''"))
}

/// Lance l'installeur en silence une fois l'application fermée, puis la relance si demandé.
pub fn installer(setup: &Path, relancer: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut script = format!(
            "$ErrorActionPreference='SilentlyContinue'; Wait-Process -Id {} -Timeout 120; \
             Start-Process -FilePath {} -ArgumentList '/S' -Wait; ",
            std::process::id(),
            ps(setup)
        );
        if relancer {
            script.push_str(&format!("Start-Process -FilePath {}; ", ps(&exe)));
        }
        script.push_str(&format!("Remove-Item -LiteralPath {} -Force", ps(setup)));
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &script,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Impossible de lancer la mise à jour : {e}"))
    }
    #[cfg(not(windows))]
    {
        let _ = (setup, relancer);
        Err("La mise à jour automatique n'existe que sous Windows.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn version(tag: &str) -> Value {
        json!({
            "tag_name": tag,
            "draft": false,
            "prerelease": false,
            "html_url": format!("https://github.com/{DEPOT}/releases/tag/{tag}"),
            "assets": [
                {"name": format!("Workyt-Ultra-{}-x64-Setup.exe", tag.trim_start_matches('v')),
                 "browser_download_url": "https://github.com/workytfr/workyt-ultra/releases/download/x/Setup.exe"},
                {"name": "SHA256SUMS.txt",
                 "browser_download_url": "https://github.com/workytfr/workyt-ultra/releases/download/x/SHA256SUMS.txt"},
                {"name": "Workyt-Ultra-0.2.0-x64-Store.msix",
                 "browser_download_url": "https://github.com/workytfr/workyt-ultra/releases/download/x/a.msix"}
            ]
        })
    }

    #[test]
    fn comparaison_des_versions() {
        assert!(plus_recente("v0.1.2", "0.1.1"));
        assert!(plus_recente("1.0.0", "0.9.9"));
        assert!(plus_recente("0.10.0", "0.9.0"));
        assert!(!plus_recente("v0.1.1", "0.1.1"));
        assert!(!plus_recente("0.1.0", "0.1.1"));
        assert!(!plus_recente("0.2.0-beta", "0.1.1"));
        assert!(!plus_recente("n'importe quoi", "0.1.1"));
    }

    #[test]
    fn lecture_de_la_derniere_version() {
        let n = lire_version(&version("v0.2.0"), "0.1.1").unwrap();
        assert_eq!(n.version, "0.2.0");
        assert_eq!(n.setup.unwrap().0, "Workyt-Ultra-0.2.0-x64-Setup.exe");
        assert!(n.sommes.is_some());
        assert!(lire_version(&version("v0.1.1"), "0.1.1").is_none());
        let mut pre = version("v0.3.0");
        pre["prerelease"] = json!(true);
        assert!(lire_version(&pre, "0.1.1").is_none());
    }

    #[test]
    fn fichiers_hors_github_ignores() {
        let mut v = version("v0.2.0");
        v["assets"][0]["browser_download_url"] = json!("https://exemple.com/Setup.exe");
        assert!(lire_version(&v, "0.1.1").unwrap().setup.is_none());
    }

    #[test]
    fn empreintes() {
        let h = "b170958fe55460075f3929cfd7ad6e422bb45a000c42e305ca1ade9e7b42f812";
        let txt = format!("{h}  Workyt-Ultra-0.1.1-x64-Setup.exe\r\nabc  autre.zip\r\n");
        assert_eq!(
            empreinte(&txt, "Workyt-Ultra-0.1.1-x64-Setup.exe").as_deref(),
            Some(h)
        );
        assert!(empreinte(&txt, "autre.zip").is_none());
        assert!(empreinte(&txt, "absent.exe").is_none());
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
