//! Appels aux fournisseurs : l'API Messages d'Anthropic, et le format « chat
//! completions » d'OpenAI, que suivent aussi Mistral, Gemini, OpenRouter, Ollama et LM Studio.

use super::{get_key, usage, Kind, Provider};
use crate::net;
use serde_json::{json, Value};

const ANTHROPIC_VERSION: &str = "2023-06-01";
/// Contexte demandé à Ollama (4 096 par défaut, trop peu pour une page de cours).
pub const OLLAMA_CTX: u32 = 12_288;

/// Taille maximale de la source envoyée, en caractères, selon le fournisseur.
pub fn max_source_chars(p: &Provider) -> usize {
    if p.kind.is_local() {
        24_000
    } else {
        60_000
    }
}

fn base(p: &Provider) -> String {
    p.base_url.trim().trim_end_matches('/').to_string()
}

/// Les fournisseurs locaux restent sur la boucle locale. Une autre passerelle
/// se déclare explicitement comme fournisseur personnalisé.
pub fn endpoint(p: &Provider) -> Result<String, String> {
    let url = base(p);
    let uri = url
        .parse::<ureq::http::Uri>()
        .map_err(|_| "Adresse du fournisseur incorrecte.")?;
    let authority = uri
        .authority()
        .ok_or("Adresse du fournisseur incomplète.")?;
    if authority.as_str().contains('@') || uri.query().is_some() || url.contains(['#', '\\']) {
        return Err("Utilise une adresse sans identifiant, paramètres ni fragment.".into());
    }
    let local = matches!(uri.host(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if p.kind.is_local() && !local {
        return Err("Une IA locale doit utiliser localhost, 127.0.0.1 ou [::1].".into());
    }
    if !(uri.scheme_str() == Some("https") || local && uri.scheme_str() == Some("http")) {
        return Err("HTTPS est obligatoire pour un fournisseur distant.".into());
    }
    if !p.kind.is_local() && p.kind != Kind::Custom && url != p.kind.default_url() {
        return Err("Adresse différente du fournisseur choisi. Utilise un fournisseur personnalisé pour une autre adresse.".into());
    }
    Ok(authority.as_str().to_owned())
}

fn headers(p: &Provider, key: Option<&str>) -> Vec<(&'static str, String)> {
    let mut h = Vec::new();
    match (p.kind, key) {
        (Kind::Anthropic, Some(k)) => {
            h.push(("x-api-key", k.to_string()));
            h.push(("anthropic-version", ANTHROPIC_VERSION.to_string()));
        }
        (_, Some(k)) => h.push(("Authorization", format!("Bearer {k}"))),
        _ => {}
    }
    if p.kind == Kind::OpenRouter {
        // Recommandé par OpenRouter pour identifier l'application.
        h.push(("HTTP-Referer", "https://workyt.fr".into()));
        h.push(("X-Title", "Workyt Ultra".into()));
    }
    h
}

fn key_for(p: &Provider, key_override: Option<&str>) -> Result<Option<String>, String> {
    if let Some(k) = key_override.filter(|k| !k.trim().is_empty()) {
        return Ok(Some(k.trim().to_string()));
    }
    match get_key(&p.id) {
        Some(k) => Ok(Some(k)),
        None if p.kind.needs_key() => Err("Aucune clé enregistrée pour ce fournisseur.".into()),
        None => Ok(None),
    }
}

/// Liste des modèles disponibles : sert aussi de test de connexion.
pub fn list_models(p: &Provider, key_override: Option<&str>) -> Result<Vec<String>, String> {
    if p.kind.is_cli() {
        return super::cli::check(p);
    }
    endpoint(p)?;
    let key = key_for(p, key_override)?;
    let v = net::ai_json(
        "GET",
        &format!("{}/models", base(p)),
        &headers(p, key.as_deref()),
        None,
        20,
    )?;
    let mut ids: Vec<String> = v
        .get("data")
        .or_else(|| v.get("models"))
        .and_then(|d| d.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|m| {
                    m.get("id")
                        .or_else(|| m.get("name"))
                        .and_then(|x| x.as_str())
                        .map(|s| s.trim_start_matches("models/").to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    // On écarte ce qui ne sait pas écrire du texte (images, voix, vecteurs, modération).
    ids.retain(|id| {
        let l = id.to_lowercase();
        ![
            "embed",
            "whisper",
            "tts",
            "dall-e",
            "image",
            "moderation",
            "audio",
            "transcribe",
            "realtime",
            "search",
            "rerank",
            "ocr",
            "imagen",
            "veo",
        ]
        .iter()
        .any(|w| l.contains(w))
    });
    ids.sort();
    ids.dedup();
    if ids.is_empty() {
        return Err("Connexion réussie, mais aucun modèle de texte n'est disponible.".into());
    }
    Ok(ids)
}

pub struct Answer {
    pub text: String,
    /// Réponse coupée par la limite de longueur.
    pub truncated: bool,
    pub tokens: Option<usage::Tokens>,
}

/// Une demande simple : consignes système + message, réponse en texte.
pub fn complete(p: &Provider, system: &str, user: &str, max_tokens: u32) -> Result<Answer, String> {
    if p.kind.is_cli() {
        let answer = super::cli::complete(p, system, user)?;
        usage::record(&p.id, answer.tokens);
        return Ok(answer);
    }
    endpoint(p)?;
    let key = key_for(p, None)?;
    let h = headers(p, key.as_deref());
    if p.kind == Kind::Anthropic {
        let body = json!({
            "model": p.model,
            "max_tokens": max_tokens,
            "system": system,
            "messages": [{ "role": "user", "content": user }],
        });
        let v = net::ai_json(
            "POST",
            &format!("{}/messages", base(p)),
            &h,
            Some(&body),
            180,
        )?;
        let text: String = v
            .get("content")
            .and_then(|c| c.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
                    .collect::<Vec<_>>()
                    .join("")
            })
            .unwrap_or_default();
        let truncated = v.get("stop_reason").and_then(|s| s.as_str()) == Some("max_tokens");
        return finish(p, text, truncated, &v);
    }
    if p.kind == Kind::Ollama {
        // API native : fenêtre de contexte plus grande et sortie JSON garantie.
        let root = base(p).trim_end_matches("/v1").to_string();
        let mut body = json!({
            "model": p.model,
            "stream": false,
            "format": "json",
            // Pas de « réflexion à voix haute » : bien plus rapide sur un PC.
            "think": false,
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user },
            ],
            "options": { "num_ctx": OLLAMA_CTX, "num_predict": max_tokens },
        });
        let url = format!("{root}/api/chat");
        let v = match net::ai_json("POST", &url, &h, Some(&body), 900) {
            // Ancien Ollama ou modèle qui refuse l'option : on réessaie sans.
            Err(e) if e.contains("think") => {
                body.as_object_mut().map(|o| o.remove("think"));
                net::ai_json("POST", &url, &h, Some(&body), 900)?
            }
            other => other?,
        };
        let text = v
            .pointer("/message/content")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        let truncated = v.get("done_reason").and_then(|d| d.as_str()) == Some("length");
        return finish(p, text, truncated, &v);
    }
    let mut body = json!({
        "model": p.model,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ],
    });
    // Les modèles récents d'OpenAI n'acceptent plus « max_tokens ».
    let field = if p.kind == Kind::OpenAi {
        "max_completion_tokens"
    } else {
        "max_tokens"
    };
    body[field] = json!(max_tokens);
    let v = net::ai_json(
        "POST",
        &format!("{}/chat/completions", base(p)),
        &h,
        Some(&body),
        240,
    )?;
    let choice = v.pointer("/choices/0");
    let text = choice
        .and_then(|c| c.pointer("/message/content"))
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_string();
    let truncated = choice
        .and_then(|c| c.get("finish_reason"))
        .and_then(|f| f.as_str())
        == Some("length");
    finish(p, text, truncated, &v)
}

fn finish(p: &Provider, text: String, truncated: bool, raw: &Value) -> Result<Answer, String> {
    let tokens = usage::reported(p.kind, raw);
    usage::record(&p.id, tokens);
    if text.trim().is_empty() {
        let reason = raw
            .pointer("/choices/0/finish_reason")
            .or_else(|| raw.get("stop_reason"))
            .and_then(|s| s.as_str())
            .unwrap_or("");
        return Err(if reason.contains("filter") || reason == "refusal" {
            "L'IA a refusé de répondre à cette demande.".into()
        } else {
            "L'IA n'a rien répondu : réessaie, ou choisis un autre modèle.".into()
        });
    }
    Ok(Answer {
        text,
        truncated,
        tokens,
    })
}

#[cfg(test)]
mod endpoint_tests {
    use super::*;
    #[test]
    fn adresse_verifiee_avant_envoi() {
        for kind in [
            Kind::Ollama,
            Kind::LmStudio,
            Kind::Mistral,
            Kind::Gemini,
            Kind::OpenAi,
            Kind::Anthropic,
            Kind::OpenRouter,
        ] {
            let mut p = Provider::new(kind);
            assert!(endpoint(&p).is_ok());
            p.base_url = "https://localhost.example.com/v1".into();
            assert!(endpoint(&p).is_err());
        }
        let mut p = Provider::new(Kind::Custom);
        for url in [
            "https://user@site.test",
            "http://site.test/v1",
            "https://host/?key=x",
            "file:///data",
            "http://localhost.evil.test",
        ] {
            p.base_url = url.into();
            assert!(endpoint(&p).is_err(), "{url}");
        }
        p.base_url = "https://gateway.test/v1".into();
        assert_eq!(endpoint(&p).unwrap(), "gateway.test");
    }
}
