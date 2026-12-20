//! Réseau : un client HTTP unique et des tâches de fond qui ne bloquent jamais l'interface.

use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const UA: &str = concat!(
    "WorkytUltra/",
    env!("CARGO_PKG_VERSION"),
    " (+https://workyt.fr)"
);

pub fn agent(timeout_s: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout_s)))
        .http_status_as_error(false)
        .user_agent(UA)
        .build()
        .into()
}

/// Message clair pour un code HTTP en échec.
pub fn http_error(status: u16, body: &str) -> String {
    let detail = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| {
            v.pointer("/error/message")
                .or_else(|| v.pointer("/error"))
                .or_else(|| v.pointer("/message"))
                .and_then(|m| m.as_str().map(str::to_string))
        })
        .unwrap_or_default();
    let base = match status {
        400 => "La demande a été refusée",
        401 => "La clé n'est pas valide",
        402 => "Le crédit de ce compte est épuisé",
        403 => "Accès refusé",
        404 => "Introuvable (adresse ou modèle inconnu)",
        408 | 504 => "Le serveur a mis trop de temps à répondre",
        413 => "Le texte envoyé est trop long",
        429 => "Trop de demandes d'un coup, ou crédit épuisé : réessaie dans un moment",
        500..=599 => "Le service a un souci de son côté",
        _ => "Erreur réseau",
    };
    if detail.is_empty() {
        format!("{base} (code {status}).")
    } else {
        format!(
            "{base} (code {status}) : {}",
            detail.chars().take(240).collect::<String>()
        )
    }
}

fn transport_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Timeout(_) => "Le serveur a mis trop de temps à répondre.".into(),
        ureq::Error::HostNotFound => "Adresse introuvable : vérifie ta connexion Internet.".into(),
        ureq::Error::ConnectionFailed => "Connexion impossible : le service est-il lancé ?".into(),
        other => format!("Erreur réseau : {other}"),
    }
}

/// Télécharge une page ou un document. Renvoie (type MIME, contenu en texte, adresse finale).
pub fn get_text(url: &str) -> Result<(String, String), String> {
    let mut resp = agent(25)
        .get(url)
        .header("Accept", "text/html,application/json;q=0.9,*/*;q=0.5")
        .call()
        .map_err(transport_error)?;
    let status = resp.status().as_u16();
    let mime = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_lowercase();
    let bytes = resp
        .body_mut()
        .with_config()
        .limit(12 * 1024 * 1024)
        .read_to_vec()
        .map_err(transport_error)?;
    let body = String::from_utf8_lossy(&bytes).into_owned();
    if !(200..300).contains(&status) {
        return Err(http_error(status, &body));
    }
    Ok((mime, body))
}

/// Télécharge un fichier binaire (image…), 20 Mo au plus.
pub fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let mut resp = agent(30)
        .get(url)
        .header("Accept", "image/*,*/*;q=0.5")
        .call()
        .map_err(transport_error)?;
    let status = resp.status().as_u16();
    let bytes = resp
        .body_mut()
        .with_config()
        .limit(20 * 1024 * 1024)
        .read_to_vec()
        .map_err(transport_error)?;
    if !(200..300).contains(&status) {
        return Err(http_error(status, ""));
    }
    Ok(bytes)
}

pub fn get_json(url: &str) -> Result<serde_json::Value, String> {
    let (_, body) = get_text(url)?;
    serde_json::from_str(&body).map_err(|_| "Réponse inattendue du serveur.".to_string())
}

/// Requête JSON avec en-têtes ; renvoie le corps décodé.
pub fn send_json(
    method: &str,
    url: &str,
    headers: &[(&str, String)],
    body: Option<&serde_json::Value>,
    timeout_s: u64,
) -> Result<serde_json::Value, String> {
    send_json_with(&agent(timeout_s), method, url, headers, body)
}

/// Ne jamais relayer une clé ou le contenu d'une fiche vers une redirection.
pub fn ai_json(
    method: &str,
    url: &str,
    headers: &[(&str, String)],
    body: Option<&serde_json::Value>,
    timeout_s: u64,
) -> Result<serde_json::Value, String> {
    let mut builder = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout_s)))
        .http_status_as_error(false)
        .max_redirects(0)
        .user_agent(UA);
    if matches!(
        url.parse::<ureq::http::Uri>()
            .ok()
            .as_ref()
            .and_then(|u| u.host()),
        Some("127.0.0.1" | "localhost" | "[::1]")
    ) {
        builder = builder.proxy(None);
    }
    send_json_with(&builder.build().into(), method, url, headers, body)
}

fn send_json_with(
    a: &ureq::Agent,
    method: &str,
    url: &str,
    headers: &[(&str, String)],
    body: Option<&serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let result = match (method, body) {
        ("POST", Some(b)) => {
            let mut req = a.post(url);
            for (k, v) in headers {
                req = req.header(*k, v.as_str());
            }
            req.send_json(b)
        }
        _ => {
            let mut req = a.get(url);
            for (k, v) in headers {
                req = req.header(*k, v.as_str());
            }
            req.call()
        }
    };
    let mut resp = result.map_err(transport_error)?;
    let status = resp.status().as_u16();
    let text = resp
        .body_mut()
        .with_config()
        .limit(16 * 1024 * 1024)
        .read_to_string()
        .map_err(transport_error)?;
    if !(200..300).contains(&status) {
        return Err(http_error(status, &text));
    }
    serde_json::from_str(&text).map_err(|_| "Réponse inattendue du service.".to_string())
}

/// Tâche lancée en arrière-plan ; l'interface vient chercher le résultat quand il est prêt.
pub struct Job<T> {
    slot: Arc<Mutex<Option<Result<T, String>>>>,
    pub started: f64,
}

impl<T: Send + 'static> Job<T> {
    pub fn spawn(
        ctx: &egui::Context,
        f: impl FnOnce() -> Result<T, String> + Send + 'static,
    ) -> Self {
        let slot = Arc::new(Mutex::new(None));
        let out = slot.clone();
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
                .unwrap_or_else(|_| Err("Erreur interne pendant la tâche.".into()));
            if let Ok(mut s) = out.lock() {
                *s = Some(r);
            }
            ctx2.request_repaint();
        });
        Self {
            slot,
            started: ctx.input(|i| i.time),
        }
    }

    /// Le résultat, une seule fois, quand la tâche est finie.
    pub fn take(&self) -> Option<Result<T, String>> {
        self.slot.lock().ok()?.take()
    }
}
