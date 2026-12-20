//! Compte Workyt : connexion par e-mail et mot de passe, comme l'app mobile
//! (`POST /api/auth/login` → jeton, puis `GET /api/auth/me` avec ce jeton).
//!
//! Le jeton est gardé dans le trousseau du système (jamais dans un fichier). Le profil
//! (nom, rôle, points) est recopié dans `compte.json` pour s'afficher même hors ligne.
//! Seule une réponse 401 du site fait oublier la session : une coupure réseau, non.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const API: &str = "https://workyt.fr/api";
const SERVICE: &str = "Workyt Ultra";
const ENTRY: &str = "compte-workyt";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Profil {
    pub id: String,
    pub username: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub points: u64,
    pub image: Option<String>,
    pub verified: bool,
}

impl Profil {
    fn from_json(v: &Value) -> Option<Self> {
        let s = |k: &str| {
            v.get(k)
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let p = Self {
            id: if s("id").is_empty() {
                s("_id")
            } else {
                s("id")
            },
            username: s("username"),
            name: s("name"),
            email: s("email"),
            role: s("role"),
            points: v.get("points").and_then(Value::as_u64).unwrap_or(0),
            image: v
                .get("image")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|u| !u.is_empty())
                .map(String::from),
            verified: v.get("verified").and_then(Value::as_bool).unwrap_or(false),
        };
        (!p.id.is_empty() || !p.username.is_empty()).then_some(p)
    }

    /// Nom à afficher : le nom complet, sinon le pseudo.
    pub fn display(&self) -> &str {
        if self.name.is_empty() {
            &self.username
        } else {
            &self.name
        }
    }

    /// Une ou deux initiales pour la pastille.
    pub fn initials(&self) -> String {
        let words: Vec<&str> = self.display().split_whitespace().collect();
        let first = |w: &str| {
            w.chars()
                .next()
                .map(|c| c.to_uppercase().collect::<String>())
                .unwrap_or_default()
        };
        match words.as_slice() {
            [] => "?".into(),
            [one] => first(one),
            [a, .., b] => format!("{}{}", first(a), first(b)),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Erreur {
    /// Le site refuse le jeton ou les identifiants (401) : message à afficher.
    Refus(String),
    /// Réseau, serveur indisponible, réponse illisible : on garde la session.
    Reseau(String),
}

impl Erreur {
    pub fn message(&self) -> &str {
        match self {
            Erreur::Refus(m) | Erreur::Reseau(m) => m,
        }
    }
}

/// Lecture d'une réponse du site : JSON attendu, même en erreur (`{"error": "…"}`).
fn lire(status: u16, body: &str) -> Result<Value, Erreur> {
    let v: Option<Value> = serde_json::from_str(body).ok();
    let msg = v
        .as_ref()
        .and_then(|v| v.get("error").or_else(|| v.get("message")))
        .and_then(Value::as_str)
        .map(str::to_string);
    match (status, v) {
        (200..=299, Some(v)) => Ok(v),
        // Le proxy du site renvoie parfois une page HTML avec un code 200.
        (200..=299, None) => Err(Erreur::Reseau(
            "Le site Workyt ne répond pas correctement. Réessaie dans un moment.".into(),
        )),
        (401 | 403, _) => Err(Erreur::Refus(
            msg.unwrap_or_else(|| "Identifiants incorrects.".into()),
        )),
        (429, _) => Err(Erreur::Refus(msg.unwrap_or_else(|| {
            "Trop de tentatives : patiente quelques minutes.".into()
        }))),
        (400..=499, _) => {
            Err(Erreur::Refus(msg.unwrap_or_else(|| {
                format!("Demande refusée (code {status}).")
            })))
        }
        _ => Err(Erreur::Reseau(format!(
            "Le site Workyt a un souci de son côté (code {status}). Réessaie dans un moment."
        ))),
    }
}

fn appel(
    method: &str,
    chemin: &str,
    jeton: Option<&str>,
    corps: Option<Value>,
) -> Result<Value, Erreur> {
    let a = crate::net::agent(20);
    let url = format!("{API}{chemin}");
    let bearer = jeton.map(|j| format!("Bearer {j}"));
    let res = if method == "POST" {
        let mut r = a.post(&url).header("Accept", "application/json");
        if let Some(b) = &bearer {
            r = r.header("Authorization", b.as_str());
        }
        r.send_json(corps.unwrap_or(Value::Null))
    } else {
        let mut r = a.get(&url).header("Accept", "application/json");
        if let Some(b) = &bearer {
            r = r.header("Authorization", b.as_str());
        }
        r.call()
    };
    let mut resp = res.map_err(|e| {
        Erreur::Reseau(match e {
            ureq::Error::Timeout(_) => "Le site Workyt met trop de temps à répondre.".into(),
            ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => {
                "Pas de connexion à Internet, ou le site Workyt est injoignable.".into()
            }
            other => format!("Erreur réseau : {other}"),
        })
    })?;
    let status = resp.status().as_u16();
    let body = resp
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_to_string()
        .unwrap_or_default();
    lire(status, &body)
}

/// Connexion : renvoie le jeton et le profil.
pub fn connexion(email: &str, mot_de_passe: &str) -> Result<(String, Profil), Erreur> {
    let v = appel(
        "POST",
        "/auth/login",
        None,
        Some(json!({ "email": email.trim(), "password": mot_de_passe })),
    )?;
    let jeton = v
        .get("accessToken")
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| Erreur::Reseau("Réponse inattendue du site Workyt.".into()))?;
    let profil = v
        .get("user")
        .and_then(Profil::from_json)
        .ok_or_else(|| Erreur::Reseau("Réponse inattendue du site Workyt.".into()))?;
    Ok((jeton.to_string(), profil))
}

/// Profil à jour pour un jeton enregistré.
pub fn moi(jeton: &str) -> Result<Profil, Erreur> {
    let v = appel("GET", "/auth/me", Some(jeton), None)?;
    v.get("user")
        .and_then(Profil::from_json)
        .ok_or_else(|| Erreur::Reseau("Réponse inattendue du site Workyt.".into()))
}

/// Mot de passe oublié : le site envoie un lien par e-mail (même réponse si l'adresse est inconnue).
pub fn reinitialiser(email: &str) -> Result<String, Erreur> {
    let v = appel(
        "POST",
        "/auth/reset",
        None,
        Some(json!({ "email": email.trim() })),
    )?;
    Ok(v.get("message")
        .and_then(Value::as_str)
        .unwrap_or("Si un compte existe avec cette adresse, un e-mail vient de partir.")
        .to_string())
}

// ---------- Jeton (trousseau) et profil (fichier) ----------

fn entree() -> Option<keyring::Entry> {
    keyring::Entry::new(SERVICE, ENTRY).ok()
}

pub fn jeton() -> Option<String> {
    entree()?.get_password().ok().filter(|t| !t.is_empty())
}

pub fn garder(jeton: &str, profil: &Profil) -> Result<(), String> {
    entree()
        .ok_or("Trousseau du système indisponible.")?
        .set_password(jeton)
        .map_err(|e| format!("Impossible d'enregistrer la session : {e}"))?;
    garder_profil(profil);
    Ok(())
}

pub fn garder_profil(profil: &Profil) {
    if let Ok(s) = serde_json::to_string_pretty(profil) {
        let _ = crate::storage::write_atomic(&fichier(), s.as_bytes());
    }
}

pub fn profil_garde() -> Option<Profil> {
    serde_json::from_str(&std::fs::read_to_string(fichier()).ok()?).ok()
}

/// Déconnexion : le jeton et le profil disparaissent de l'ordinateur.
pub fn oublier() {
    if let Some(e) = entree() {
        let _ = e.delete_credential();
    }
    let _ = std::fs::remove_file(fichier());
}

fn fichier() -> std::path::PathBuf {
    crate::storage::data_dir().join("compte.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profil_tolerant() {
        let p = Profil::from_json(&json!({"id": "1", "username": "nadir", "name": "", "points": 120, "image": "", "role": "Admin"})).unwrap();
        assert_eq!(p.display(), "nadir");
        assert_eq!(p.image, None);
        assert_eq!(p.initials(), "N");
        let p = Profil {
            name: "Marie Curie Sklodowska".into(),
            ..p
        };
        assert_eq!(p.initials(), "MS");
        assert!(Profil::from_json(&json!({"points": 3})).is_none());
    }

    #[test]
    fn reponses() {
        assert_eq!(
            lire(401, r#"{"error":"Identifiants incorrects."}"#),
            Err(Erreur::Refus("Identifiants incorrects.".into()))
        );
        assert!(matches!(
            lire(200, "<!DOCTYPE html>"),
            Err(Erreur::Reseau(_))
        ));
        assert!(matches!(lire(502, ""), Err(Erreur::Reseau(_))));
        assert!(lire(200, r#"{"user":{}}"#).is_ok());
    }

    /// Contre le vrai site : `cargo test compte -- --ignored`.
    #[test]
    #[ignore]
    fn vrai_site_refuse_mauvais_identifiants() {
        assert!(matches!(
            connexion("personne@example.invalid", "x"),
            Err(Erreur::Refus(_))
        ));
    }
}
