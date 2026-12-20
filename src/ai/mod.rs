//! IA « apporte ta clé » : chaque utilisateur branche son propre fournisseur
//! (Claude, ChatGPT, Mistral, Gemini, OpenRouter, ou un modèle local avec Ollama).
//! Workyt Ultra ne passe par aucun serveur intermédiaire : la demande part directement
//! du PC vers le fournisseur choisi. Les clés sont rangées dans le trousseau du système
//! (Gestionnaire d'identification Windows, Secret Service sous Linux), jamais dans un fichier.

pub mod atelier;
pub mod cli;
pub mod client;
pub mod design;
pub mod tasks;
pub mod usage;

use crate::storage;
use serde::{Deserialize, Serialize};
use std::sync::{LazyLock, RwLock};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Anthropic,
    OpenAi,
    Mistral,
    Gemini,
    OpenRouter,
    Ollama,
    LmStudio,
    Custom,
    /// Outils en ligne de commande, avec l'abonnement de l'utilisateur (pas de clé).
    ClaudeCode,
    Codex,
    GeminiCli,
}

impl Kind {
    pub const ALL: [Kind; 11] = [
        Kind::ClaudeCode,
        Kind::Codex,
        Kind::GeminiCli,
        Kind::Anthropic,
        Kind::OpenAi,
        Kind::Mistral,
        Kind::Gemini,
        Kind::OpenRouter,
        Kind::Ollama,
        Kind::LmStudio,
        Kind::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Anthropic => "Claude (Anthropic)",
            Kind::OpenAi => "ChatGPT (OpenAI)",
            Kind::Mistral => "Mistral AI",
            Kind::Gemini => "Gemini (Google)",
            Kind::OpenRouter => "OpenRouter",
            Kind::Ollama => "Ollama (sur ce PC)",
            Kind::LmStudio => "LM Studio (sur ce PC)",
            Kind::Custom => "Autre service",
            Kind::ClaudeCode => "Claude Code",
            Kind::Codex => "Codex (OpenAI)",
            Kind::GeminiCli => "Gemini CLI",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Kind::Anthropic => "Les modèles Claude, avec une clé API.",
            Kind::OpenAi => "Les modèles GPT, avec une clé API.",
            Kind::Mistral => "Une IA française, hébergée en Europe.",
            Kind::Gemini => "Les modèles Gemini, avec une clé API.",
            Kind::OpenRouter => "Une seule clé pour des centaines de modèles.",
            Kind::Ollama => "Gratuit et privé, sur ton ordinateur.",
            Kind::LmStudio => "Gratuit et privé, sur ton ordinateur.",
            Kind::Custom => "Tout service au format de l'API OpenAI.",
            Kind::ClaudeCode => "Ton abonnement Claude, sans clé.",
            Kind::Codex => "Ton abonnement ChatGPT, sans clé.",
            Kind::GeminiCli => "Ton compte Google, sans clé.",
        }
    }

    pub fn default_url(self) -> &'static str {
        match self {
            Kind::Anthropic => "https://api.anthropic.com/v1",
            Kind::OpenAi => "https://api.openai.com/v1",
            Kind::Mistral => "https://api.mistral.ai/v1",
            Kind::Gemini => "https://generativelanguage.googleapis.com/v1beta/openai",
            Kind::OpenRouter => "https://openrouter.ai/api/v1",
            Kind::Ollama => "http://localhost:11434/v1",
            Kind::LmStudio => "http://localhost:1234/v1",
            Kind::Custom | Kind::ClaudeCode | Kind::Codex | Kind::GeminiCli => "",
        }
    }

    /// Modèle proposé d'office (modifiable ; « Tester » charge la liste réelle).
    pub fn default_model(self) -> &'static str {
        match self {
            Kind::Anthropic => "claude-sonnet-5-5",
            Kind::Mistral => "mistral-small-latest",
            Kind::ClaudeCode => "sonnet",
            Kind::Codex | Kind::GeminiCli => cli::DEFAULT,
            _ => "",
        }
    }

    pub fn needs_key(self) -> bool {
        !matches!(self, Kind::Ollama | Kind::LmStudio) && !self.is_cli()
    }

    /// Outil installé sur le PC, utilisé avec le compte de l'utilisateur (pas d'adresse ni de clé).
    pub fn is_cli(self) -> bool {
        matches!(self, Kind::ClaudeCode | Kind::Codex | Kind::GeminiCli)
    }

    pub fn is_local(self) -> bool {
        matches!(self, Kind::Ollama | Kind::LmStudio)
    }

    /// Page où créer une clé.
    pub fn key_page(self) -> Option<&'static str> {
        Some(match self {
            Kind::Anthropic => "https://console.anthropic.com/settings/keys",
            Kind::OpenAi => "https://platform.openai.com/api-keys",
            Kind::Mistral => "https://console.mistral.ai/api-keys",
            Kind::Gemini => "https://aistudio.google.com/apikey",
            Kind::OpenRouter => "https://openrouter.ai/keys",
            Kind::Ollama => "https://ollama.com/download",
            Kind::LmStudio => "https://lmstudio.ai",
            Kind::ClaudeCode => "https://claude.com/claude-code",
            Kind::Codex => "https://developers.openai.com/codex/cli",
            Kind::GeminiCli => "https://github.com/google-gemini/gemini-cli",
            Kind::Custom => return None,
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub models: Vec<String>,
}

impl Provider {
    pub fn new(kind: Kind) -> Self {
        let id = format!(
            "{:?}-{}",
            kind,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0)
        )
        .to_lowercase();
        Self {
            id,
            kind,
            name: kind.label().to_string(),
            base_url: kind.default_url().to_string(),
            model: kind.default_model().to_string(),
            models: if kind.is_cli() {
                cli::models(kind)
            } else {
                Vec::new()
            },
        }
    }

    pub fn ready(&self) -> bool {
        if self.kind.is_cli() {
            return !self.model.trim().is_empty() && cli::find(self.kind).is_some();
        }
        !self.base_url.trim().is_empty()
            && !self.model.trim().is_empty()
            && (!self.kind.needs_key() || has_key(&self.id))
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    pub providers: Vec<Provider>,
    pub active: Option<String>,
    /// L'utilisateur a lu l'avertissement sur les données envoyées.
    #[serde(default)]
    pub consent: bool,
}

static SETTINGS: LazyLock<RwLock<Settings>> = LazyLock::new(|| RwLock::new(load()));

fn path() -> std::path::PathBuf {
    storage::data_dir().join("ia.json")
}

fn load() -> Settings {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn settings() -> Settings {
    SETTINGS.read().map(|s| s.clone()).unwrap_or_default()
}

pub fn save(s: Settings) {
    if let Ok(json) = serde_json::to_vec_pretty(&s) {
        let _ = storage::write_atomic(&path(), &json);
    }
    if let Ok(mut g) = SETTINGS.write() {
        *g = s;
    }
}

/// Le fournisseur choisi, s'il est prêt à servir.
pub fn active() -> Option<Provider> {
    let s = settings();
    let id = s.active.clone()?;
    s.providers.into_iter().find(|p| p.id == id)
}

// ---------- Clés (trousseau du système) ----------

const SERVICE: &str = "Workyt Ultra";

fn entry(id: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE, &format!("ia-{id}"))
        .map_err(|e| format!("Trousseau indisponible : {e}"))
}

pub fn set_key(id: &str, key: &str) -> Result<(), String> {
    entry(id)?
        .set_password(key.trim())
        .map_err(|e| format!("Impossible d'enregistrer la clé : {e}"))
}

pub fn get_key(id: &str) -> Option<String> {
    entry(id)
        .ok()?
        .get_password()
        .ok()
        .filter(|k| !k.is_empty())
}

pub fn has_key(id: &str) -> bool {
    get_key(id).is_some()
}

pub fn delete_key(id: &str) {
    if let Ok(e) = entry(id) {
        let _ = e.delete_credential();
    }
}

/// « sk-ant-…a1b2 » : de quoi reconnaître la clé sans l'afficher.
pub fn masked(key: &str) -> String {
    let k: Vec<char> = key.chars().collect();
    if k.len() <= 10 {
        return "•".repeat(k.len());
    }
    format!(
        "{}…{}",
        k[..6].iter().collect::<String>(),
        k[k.len() - 4..].iter().collect::<String>()
    )
}
