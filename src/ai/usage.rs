//! Statistiques locales des générations. Ne jamais lire les chiffres dans le texte produit.
use super::Kind;
use crate::storage;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    sync::{LazyLock, Mutex},
};
use time::OffsetDateTime;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    pub total: u64,
    // Certains services ne donnent que le total.
    pub split: Option<(u64, u64)>,
}

impl Tokens {
    fn read(total: Option<u64>, input: Option<u64>, output: Option<u64>) -> Option<Self> {
        let split = input.zip(output);
        let sum = split.and_then(|(i, o)| i.checked_add(o));
        let total = total.or(sum)?;
        Some(Self {
            total,
            split: split.filter(|_| sum == Some(total)),
        })
    }
    fn merge(self, other: Self) -> Self {
        Self {
            total: self.total.saturating_add(other.total),
            split: self
                .split
                .zip(other.split)
                .map(|((i, o), (j, p))| (i.saturating_add(j), o.saturating_add(p))),
        }
    }
}

/// Les champs du cache Claude s'ajoutent à l'entrée. Pour Codex et les
/// services compatibles Chat Completions, ils en font déjà partie.
pub fn reported(kind: Kind, v: &Value) -> Option<Tokens> {
    let u = &v["usage"];
    match kind {
        Kind::Anthropic | Kind::ClaudeCode => {
            let mut input = u["input_tokens"].as_u64()?;
            for key in ["cache_read_input_tokens", "cache_creation_input_tokens"] {
                if let Some(n) = u.get(key) {
                    input = input.checked_add(n.as_u64()?)?;
                }
            }
            Tokens::read(None, Some(input), u["output_tokens"].as_u64())
        }
        Kind::Codex => Tokens::read(
            u["total_tokens"].as_u64(),
            u["input_tokens"].as_u64(),
            u["output_tokens"].as_u64(),
        ),
        Kind::Ollama => Tokens::read(
            None,
            v["prompt_eval_count"].as_u64(),
            v["eval_count"].as_u64(),
        ),
        Kind::GeminiCli => {
            let models = v.pointer("/stats/models")?.as_object()?;
            if models.is_empty() {
                return None;
            }
            models.values().try_fold(
                Tokens {
                    total: 0,
                    split: Some((0, 0)),
                },
                |sum, m| {
                    let t = &m["tokens"];
                    let input = t["prompt"]
                        .as_u64()?
                        .checked_add(t["tool"].as_u64().unwrap_or(0))?;
                    let output = t["candidates"]
                        .as_u64()?
                        .checked_add(t["thoughts"].as_u64().unwrap_or(0))?;
                    Some(sum.merge(Tokens::read(
                        t["total"].as_u64(),
                        Some(input),
                        Some(output),
                    )?))
                },
            )
        }
        _ => Tokens::read(
            u["total_tokens"].as_u64(),
            u["prompt_tokens"].as_u64(),
            u["completion_tokens"].as_u64(),
        ),
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    pub requests: u64,
    pub measured: u64,
    pub tokens: Tokens,
}

impl Period {
    pub fn add(&mut self, value: Option<Tokens>) {
        self.requests = self.requests.saturating_add(1);
        if let Some(t) = value {
            self.tokens = if self.measured == 0 {
                t
            } else {
                self.tokens.merge(t)
            };
            self.measured = self.measured.saturating_add(1);
        }
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    day: i32,
    pub today: Period,
    pub month: Period,
    pub last: Period,
}

impl Stats {
    fn roll(&mut self, day: i32) {
        if self.day / 100 != day / 100 {
            self.month = Period::default();
        }
        if self.day != day {
            self.today = Period::default();
        }
        self.day = day;
    }
    fn add(&mut self, day: i32, tokens: Option<Tokens>) {
        self.roll(day);
        self.today.add(tokens);
        self.month.add(tokens);
        self.last = Period::default();
        self.last.add(tokens);
    }
}

fn day_key() -> i32 {
    let (y, m, d) = OffsetDateTime::now_local()
        .unwrap_or_else(|_| OffsetDateTime::now_utc())
        .to_calendar_date();
    y * 10000 + m as i32 * 100 + d as i32
}

type Book = BTreeMap<String, Stats>;

fn load(path: &Path) -> std::io::Result<Book> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Book::new()),
        Err(e) => Err(e),
    }
}

// Les fenêtres peuvent appartenir à des processus distincts.
fn update(path: &Path, id: &str, day: i32, tokens: Option<Tokens>) -> Result<Book, String> {
    let guard = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))
        .map_err(|e| e.to_string())?;
    guard.lock().map_err(|e| e.to_string())?;
    let mut book = load(path).map_err(|e| e.to_string())?;
    book.entry(id.to_owned()).or_default().add(day, tokens);
    storage::write_atomic(path, &serde_json::to_vec(&book).map_err(|e| e.to_string())?)?;
    Ok(book)
}

// La lecture se fait à l'ouverture du panneau puis au plus une fois toutes les
// trois secondes. Une panne d'écriture ne doit pas faire passer un ancien total pour le nouveau.
#[derive(Default)]
struct Cache {
    book: Book,
    failed: std::collections::BTreeSet<String>,
    refreshed: Option<std::time::Instant>,
}
static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(|| Mutex::new(Cache::default()));

fn path() -> std::path::PathBuf {
    storage::data_dir().join("ia-conso.json")
}

pub fn record(id: &str, tokens: Option<Tokens>) {
    if cfg!(test) {
        return;
    }
    if let Ok(mut cache) = CACHE.lock() {
        match update(&path(), id, day_key(), tokens) {
            Ok(book) => {
                cache.book = book;
                cache.refreshed = Some(std::time::Instant::now());
            }
            Err(_) => {
                cache.failed.insert(id.to_owned());
            }
        }
    }
}

pub fn stats(id: &str) -> Option<Stats> {
    let mut cache = CACHE.try_lock().ok()?;
    if cache.failed.contains(id) {
        return None;
    }
    if cache.refreshed.is_none_or(|ts| ts.elapsed().as_secs() >= 3) {
        cache.book = load(&path()).ok()?;
        cache.refreshed = Some(std::time::Instant::now());
    }
    let mut stats = cache.book.get(id).copied().unwrap_or_default();
    stats.roll(day_key());
    Some(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tokens_fournisseurs_et_cache_sans_double_compte() {
        let expected = Some(Tokens {
            total: 104,
            split: Some((100, 4)),
        });
        for k in [
            Kind::OpenAi,
            Kind::Mistral,
            Kind::Gemini,
            Kind::OpenRouter,
            Kind::LmStudio,
            Kind::Custom,
        ] {
            let raw = json!({"usage":{"prompt_tokens":100,"completion_tokens":4,"total_tokens":104,"prompt_tokens_details":{"cached_tokens":50}}});
            assert_eq!(reported(k, &raw), expected);
        }
        for k in [Kind::Anthropic, Kind::ClaudeCode] {
            let raw = json!({"usage":{"input_tokens":20,"cache_creation_input_tokens":30,"cache_read_input_tokens":50,"output_tokens":4}});
            assert_eq!(reported(k, &raw), expected);
        }
        assert_eq!(
            reported(
                Kind::Ollama,
                &json!({"prompt_eval_count":100,"eval_count":4})
            ),
            expected
        );
        assert_eq!(
            reported(
                Kind::GeminiCli,
                &json!({"stats":{"models":{
                    "one":{"tokens":{"prompt":20,"cached":10,"input":10,"candidates":1,"thoughts":1,"total":22}},
                    "two":{"tokens":{"prompt":80,"candidates":2,"total":82}}
                }}})
            ),
            expected
        );
        assert_eq!(
            reported(
                Kind::Codex,
                &json!({"usage":{"input_tokens":100,"cached_input_tokens":50,"output_tokens":4,"reasoning_output_tokens":1}})
            ),
            expected
        );
    }

    #[test]
    fn donnees_absentes_partielles_et_invalides() {
        assert_eq!(
            reported(Kind::GeminiCli, &json!({"stats":{"models":{}}})),
            None
        );
        for raw in [
            json!({}),
            json!({"usage":{"prompt_tokens":2}}),
            json!({"usage":{"total_tokens":-1}}),
            json!({"usage":{"prompt_tokens":u64::MAX,"completion_tokens":1}}),
        ] {
            assert_eq!(reported(Kind::Custom, &raw), None);
        }
        let total = reported(Kind::Custom, &json!({"usage":{"total_tokens":42}})).unwrap();
        assert_eq!(
            total,
            Tokens {
                total: 42,
                split: None
            }
        );
        let mut stats = Stats::default();
        stats.add(20261201, Some(total));
        stats.add(20261201, None);
        assert_eq!(
            (
                stats.today.requests,
                stats.today.measured,
                stats.today.tokens.total
            ),
            (2, 1, 42)
        );
        assert_eq!(stats.last.measured, 0);
        stats.add(20261202, Some(total));
        assert_eq!(stats.today.tokens.total, 42);
        assert_eq!(stats.month.tokens.total, 84);
        stats.roll(20270101);
        assert_eq!(stats.month.requests, 0);
        assert_eq!(stats.today.requests, 0);
        assert_eq!(stats.last.tokens.total, 42);
    }

    #[test]
    fn compteurs_persistants_par_fournisseur_et_par_fenetre() {
        let path = std::env::temp_dir().join(format!(
            "usage-workyt-test-{}-{}.json",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        let tokens = Some(Tokens {
            total: 10,
            split: Some((7, 3)),
        });
        std::thread::scope(|s| {
            for id in ["a", "b", "a", "a"] {
                let path = &path;
                s.spawn(move || update(path, id, 20261130, tokens).unwrap());
            }
        });
        let book = load(&path).unwrap();
        assert_eq!(book["a"].month.tokens.split, Some((21, 9)));
        assert_eq!(book["b"].last.tokens.total, 10);
        fs::write(&path, b"invalide").unwrap();
        assert!(update(&path, "a", 20261130, tokens).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"invalide");
        fs::remove_file(&path).unwrap();
        fs::remove_file(path.with_extension("lock")).unwrap();
    }
}
