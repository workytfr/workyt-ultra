//! Les IA « en ligne de commande » déjà installées sur le PC : Claude Code (abonnement
//! Claude), Codex (abonnement ChatGPT) et Gemini CLI (compte Google). Pas de clé à coller :
//! on lance l'outil en mode non interactif, avec son propre compte, et on lit sa réponse.
//!
//! Précautions : l'outil tourne dans un dossier vide qui lui est réservé, sans session
//! enregistrée, et sans le droit de lancer des commandes ni de modifier des fichiers
//! (Claude Code : aucun outil ; Codex : bac à sable en lecture seule ; Gemini : mode « plan »).

use super::client::Answer;
use super::{usage, Kind, Provider};
type Reply = (String, Option<usage::Tokens>);
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Modèle « par défaut » : on laisse l'outil choisir celui de son réglage.
pub const DEFAULT: &str = "défaut";
const TIMEOUT: Duration = Duration::from_secs(600);

/// Noms de l'exécutable selon l'outil.
fn exe_names(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::ClaudeCode => &["claude"],
        Kind::Codex => &["codex"],
        Kind::GeminiCli => &["gemini"],
        _ => &[],
    }
}

/// Modèles proposés (l'outil accepte aussi d'autres noms, à taper à la main).
pub fn models(kind: Kind) -> Vec<String> {
    let v: &[&str] = match kind {
        Kind::ClaudeCode => &["sonnet", "opus", "haiku"],
        Kind::Codex => &[DEFAULT],
        Kind::GeminiCli => &[DEFAULT, "gemini-2.5-pro", "gemini-2.5-flash"],
        _ => &[],
    };
    v.iter().map(|s| s.to_string()).collect()
}

/// Dossiers où ces outils s'installent d'habitude, en plus du PATH (une application
/// lancée depuis le menu Démarrer n'a pas toujours le PATH du terminal).
fn extra_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    if let Some(h) = env("USERPROFILE").or_else(|| env("HOME")) {
        v.push(h.join(".local").join("bin"));
        v.push(h.join(".claude").join("local"));
        v.push(h.join(".npm-global").join("bin"));
    }
    if let Some(a) = env("APPDATA") {
        v.push(a.join("npm"));
    }
    if let Some(l) = env("LOCALAPPDATA") {
        v.push(l.join("Programs").join("OpenAI").join("Codex").join("bin"));
    }
    v.push(PathBuf::from("/usr/local/bin"));
    v.push(PathBuf::from("/opt/homebrew/bin"));
    v
}

/// Chemin de l'outil, s'il est installé.
pub fn find(kind: Kind) -> Option<PathBuf> {
    let exts: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd", ".bat"]
    } else {
        &[""]
    };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    dirs.extend(extra_dirs());
    for name in exe_names(kind) {
        for d in &dirs {
            for e in exts {
                let p = d.join(format!("{name}{e}"));
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}

/// Dossier de travail vide, réservé aux outils (ils ne voient rien d'autre).
fn workdir() -> PathBuf {
    let d = crate::storage::data_dir().join("ia-outils");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Nom de fichier unique (deux demandes peuvent tourner en même temps).
fn unique(prefix: &str) -> PathBuf {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    workdir().join(format!("{prefix}-{n}.txt"))
}

fn command(exe: &Path) -> Command {
    // Les scripts .cmd (installations npm) passent par l'interpréteur de Windows.
    let is_script = exe
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"));
    let mut c = if is_script {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(exe);
        c
    } else {
        Command::new(exe)
    };
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Pas de fenêtre de console qui clignote.
        c.creation_flags(0x0800_0000);
    }
    c.current_dir(workdir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c
}

/// L'outil pose une question (connexion au compte…) : en mode non interactif, il
/// attendrait pour toujours. On l'arrête et on explique.
const PROMPTS: [&str; 5] = [
    "[y/n]",
    "authentication page",
    "do you want to continue",
    "please log in",
    "press enter",
];

/// Lance la commande, envoie `input` sur l'entrée standard, attend la fin (10 min au plus).
fn run(mut cmd: Command, input: &str) -> Result<(bool, String, String), String> {
    use std::sync::{Arc, Mutex};
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Impossible de lancer l'outil : {e}"))?;
    let mut stdin = child.stdin.take();
    let input = input.to_string();
    let writer = std::thread::spawn(move || {
        if let Some(s) = stdin.as_mut() {
            let _ = s.write_all(input.as_bytes());
        }
        drop(stdin);
    });
    // Lecture au fil de l'eau, pour repérer une question posée par l'outil.
    let reader = |src: Option<Box<dyn Read + Send>>, buf: Arc<Mutex<String>>| {
        std::thread::spawn(move || {
            let Some(mut src) = src else { return };
            let mut chunk = [0u8; 4096];
            while let Ok(n) = src.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                if let Ok(mut b) = buf.lock() {
                    if b.len() < 1024 * 1024 {
                        b.push_str(&String::from_utf8_lossy(&chunk[..n]));
                    }
                }
            }
        })
    };
    let out = Arc::new(Mutex::new(String::new()));
    let err = Arc::new(Mutex::new(String::new()));
    let r_out = reader(
        child
            .stdout
            .take()
            .map(|o| Box::new(o) as Box<dyn Read + Send>),
        out.clone(),
    );
    let r_err = reader(
        child
            .stderr
            .take()
            .map(|o| Box::new(o) as Box<dyn Read + Send>),
        err.clone(),
    );
    let start = Instant::now();
    let asks = |b: &Arc<Mutex<String>>| {
        b.lock()
            .map(|s| {
                let l = s.to_lowercase();
                PROMPTS.iter().any(|p| l.contains(p))
            })
            .unwrap_or(false)
    };
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if asks(&out) || asks(&err) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("login: l'outil demande de se connecter à ton compte".into());
            }
            Ok(None) if start.elapsed() > TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("L'outil n'a pas répondu à temps (10 minutes).".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(format!("L'outil s'est arrêté : {e}")),
        }
    };
    let _ = writer.join();
    let _ = r_out.join();
    let _ = r_err.join();
    let take = |b: Arc<Mutex<String>>| b.lock().map(|s| s.clone()).unwrap_or_default();
    Ok((status.success(), take(out), take(err)))
}

fn not_found(kind: Kind) -> String {
    format!("{} n'est pas installé sur ce PC (ou introuvable). Installe-le, connecte-toi une fois dans un terminal, puis réessaie.", kind.label())
}

/// Message d'erreur lisible, avec un conseil quand il s'agit de la connexion au compte.
fn explain(kind: Kind, msg: &str) -> String {
    let m = msg.trim();
    let l = m.to_lowercase();
    if [
        "login",
        "log in",
        "logged in",
        "authenticat",
        "unauthorized",
        "401",
        "api key",
        "credentials",
    ]
    .iter()
    .any(|k| l.contains(k))
    {
        let how = match kind {
            Kind::ClaudeCode => {
                "lance « claude » dans un terminal et connecte-toi avec ton compte Claude"
            }
            Kind::Codex => "lance « codex login » dans un terminal",
            _ => "lance « gemini » dans un terminal et connecte-toi avec ton compte Google",
        };
        return format!(
            "{} n'est pas connecté à ton compte : {how}, puis réessaie.",
            kind.label()
        );
    }
    let short: String = m
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or(m)
        .chars()
        .take(300)
        .collect();
    if short.is_empty() {
        format!("{} n'a rien répondu.", kind.label())
    } else {
        format!("{} : {short}", kind.label())
    }
}

fn model_arg(p: &Provider) -> Option<&str> {
    let m = p.model.trim();
    (!m.is_empty() && m != DEFAULT).then_some(m)
}

/// Une demande : consignes + message, réponse en texte.
pub fn complete(p: &Provider, system: &str, user: &str) -> Result<Answer, String> {
    if let Some(m) = model_arg(p) {
        if m.len() > 128
            || m.starts_with('-')
            || !m
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-/:".contains(&b))
        {
            return Err("Nom de modèle non valide pour un outil local.".into());
        }
    }
    let exe = find(p.kind).ok_or_else(|| not_found(p.kind))?;
    let (text, tokens) = match p.kind {
        Kind::ClaudeCode => claude(&exe, p, system, user)?,
        Kind::Codex => codex(&exe, p, system, user)?,
        Kind::GeminiCli => gemini(&exe, p, system, user)?,
        _ => return Err("Fournisseur inconnu.".into()),
    };
    if text.trim().is_empty() {
        return Err(format!("{} n'a rien répondu : réessaie.", p.kind.label()));
    }
    Ok(Answer {
        text,
        truncated: false,
        tokens,
    })
}

fn claude(exe: &Path, p: &Provider, system: &str, user: &str) -> Result<Reply, String> {
    let sys = unique("consignes");
    std::fs::write(&sys, system).map_err(|e| format!("Impossible d'écrire les consignes : {e}"))?;
    let mut c = command(exe);
    c.args([
        "-p",
        "--output-format",
        "json",
        "--tools",
        "",
        "--no-session-persistence",
        "--strict-mcp-config",
        "--disable-slash-commands",
        "--setting-sources",
        "",
    ]);
    c.arg("--system-prompt-file").arg(&sys);
    if let Some(m) = model_arg(p) {
        c.args(["--model", m]);
    }
    let r = run(c, user).map_err(|e| explain(Kind::ClaudeCode, &e));
    let _ = std::fs::remove_file(&sys);
    let (ok, out, err) = r?;
    let v: Option<serde_json::Value> = out
        .lines()
        .rev()
        .find_map(|l| serde_json::from_str(l.trim()).ok())
        .or_else(|| serde_json::from_str(out.trim()).ok());
    match v {
        Some(v) => {
            let result = v
                .get("result")
                .and_then(|r| r.as_str())
                .unwrap_or("")
                .to_string();
            if v.get("is_error").and_then(|b| b.as_bool()).unwrap_or(false) || !ok {
                return Err(explain(
                    Kind::ClaudeCode,
                    if result.is_empty() { &err } else { &result },
                ));
            }
            Ok((result, usage::reported(Kind::ClaudeCode, &v)))
        }
        None => Err(explain(
            Kind::ClaudeCode,
            if err.trim().is_empty() { &out } else { &err },
        )),
    }
}

fn codex(exe: &Path, p: &Provider, system: &str, user: &str) -> Result<Reply, String> {
    let dir = workdir();
    let last = unique("reponse-codex");
    let mut c = command(exe);
    // Un bac à sable en lecture seule ne suffit pas pour isoler une source importée.
    // Les options ne concernent que ce processus. Ne pas réessayer avec plus de droits.
    c.args([
        "exec",
        "--json",
        "--skip-git-repo-check",
        "--ephemeral",
        "--sandbox",
        "read-only",
        "--color",
        "never",
        "--ignore-user-config",
        "-c",
        "web_search=\"disabled\"",
        "-c",
        "approval_policy=\"never\"",
    ]);
    for feature in [
        "shell_tool",
        "unified_exec",
        "apps",
        "hooks",
        "plugins",
        "computer_use",
        "multi_agent",
        "image_generation",
    ] {
        c.args(["--disable", feature]);
    }
    c.arg("-C").arg(&dir).arg("-o").arg(&last);
    if let Some(m) = model_arg(p) {
        c.args(["-m", m]);
    }
    c.arg("-");
    let result = run(c, &format!("{system}\n\n---\n\n{user}"));
    let answer = std::fs::metadata(&last).and_then(|info| {
        if info.len() <= 1024 * 1024 {
            std::fs::read_to_string(&last)
        } else {
            Err(std::io::ErrorKind::InvalidData.into())
        }
    });
    let _ = std::fs::remove_file(&last);
    let (ok, out, err) = result.map_err(|e| explain(Kind::Codex, &e))?;
    codex_reply(ok, answer.ok(), &out, &err)
}

fn codex_reply(ok: bool, file: Option<String>, out: &str, err: &str) -> Result<Reply, String> {
    let mut message = None;
    let mut tokens = None;
    let mut error = None;
    for line in out.lines() {
        let Ok(event) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        match event["type"].as_str() {
            Some("turn.completed") => tokens = usage::reported(Kind::Codex, &event),
            Some("item.completed") if event["item"]["type"] == "agent_message" => {
                message = event["item"]["text"].as_str().map(str::to_owned);
            }
            Some("turn.failed" | "error") => {
                error = event["error"]["message"]
                    .as_str()
                    .or_else(|| event["message"].as_str())
                    .map(str::to_owned);
            }
            _ => {}
        }
    }
    if !ok {
        return Err(explain(Kind::Codex, error.as_deref().unwrap_or(err)));
    }
    let text = file
        .filter(|t| !t.trim().is_empty())
        .or(message)
        .unwrap_or_default();
    Ok((text, tokens))
}

fn gemini(exe: &Path, p: &Provider, system: &str, user: &str) -> Result<Reply, String> {
    let mut c = command(exe);
    c.args([
        "-p",
        "Réponds maintenant, en suivant les consignes ci-dessus.",
        "-o",
        "json",
        "--approval-mode",
        "plan",
    ]);
    if let Some(m) = model_arg(p) {
        c.args(["-m", m]);
    }
    let policy = unique("regles-gemini").with_extension("toml");
    std::fs::write(
        &policy,
        "[[rule]]\ntoolName = \"*\"\ndecision = \"deny\"\npriority = 999\n",
    )
    .map_err(|_| "Impossible de configurer les restrictions Gemini.")?;
    c.arg("--admin-policy").arg(&policy);
    let result = run(c, &format!("{system}\n\n---\n\n{user}"));
    let _ = std::fs::remove_file(&policy);
    let (ok, out, err) = result.map_err(|e| explain(Kind::GeminiCli, &e))?;
    let start = out.find('{').unwrap_or(0);
    match serde_json::from_str::<serde_json::Value>(&out[start..]) {
        Ok(v) => {
            if let Some(e) = v.pointer("/error/message").and_then(|e| e.as_str()) {
                return Err(explain(Kind::GeminiCli, e));
            }
            Ok((
                v.get("response")
                    .and_then(|r| r.as_str())
                    .unwrap_or("")
                    .to_string(),
                usage::reported(Kind::GeminiCli, &v),
            ))
        }
        Err(_) if !ok => Err(explain(
            Kind::GeminiCli,
            if err.trim().is_empty() { &out } else { &err },
        )),
        Err(_) => Ok((out, None)),
    }
}

/// Test de connexion : un tout petit échange, qui vérifie l'installation et le compte.
pub fn check(p: &Provider) -> Result<Vec<String>, String> {
    let a = complete(p, "Tu réponds en un seul mot.", "Réponds simplement : OK")?;
    if a.text.trim().is_empty() {
        return Err(format!("{} n'a rien répondu.", p.kind.label()));
    }
    Ok(models(p.kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_separe_le_texte_et_la_consommation() {
        let events = r#"{"type":"thread.started"}
{"type":"item.completed","item":{"type":"agent_message","text":"{\"usage\":{\"total_tokens\":9999}}"}}
{"type":"turn.completed","usage":{"input_tokens":120,"cached_input_tokens":100,"output_tokens":13}}"#;
        let (msg, tokens) = codex_reply(true, None, events, "").unwrap();
        assert_eq!(msg, r#"{"usage":{"total_tokens":9999}}"#);
        assert_eq!(tokens.unwrap().total, 133);
        let (msg, tokens) = codex_reply(true, Some("réponse".into()), "invalid", "").unwrap();
        assert_eq!(msg, "réponse");
        assert!(tokens.is_none());
        assert!(codex_reply(
            false,
            None,
            r#"{"type":"turn.failed","error":{"message":"quota"}}"#,
            ""
        )
        .unwrap_err()
        .contains("quota"));
    }

    #[test]
    fn erreurs_de_connexion_expliquees() {
        let m = explain(Kind::Codex, "Error: Not logged in. Please run codex login");
        assert!(m.contains("codex login"), "{m}");
        let m = explain(Kind::ClaudeCode, "Invalid API key · Please run /login");
        assert!(m.contains("compte Claude"), "{m}");
        assert!(explain(Kind::GeminiCli, "quota exceeded\n").contains("quota exceeded"));
    }

    #[test]
    fn modele_par_defaut_non_transmis() {
        let mut p = Provider::new(Kind::Codex);
        p.model = DEFAULT.into();
        assert_eq!(model_arg(&p), None);
        p.model = "gpt-5.5".into();
        assert_eq!(model_arg(&p), Some("gpt-5.5"));
    }

    /// Demande réelle aux outils installés (abonnement de l'utilisateur) : à lancer à la main.
    #[test]
    #[ignore]
    fn vrais_outils() {
        for k in [Kind::ClaudeCode, Kind::Codex, Kind::GeminiCli] {
            if find(k).is_none() {
                eprintln!("{k:?} : absent");
                continue;
            }
            let mut p = Provider::new(k);
            if k == Kind::ClaudeCode {
                p.model = "haiku".into();
            }
            let r = complete(
                &p,
                "Tu réponds en un seul mot, en français.",
                "Quelle est la capitale de la France ?",
            );
            eprintln!(
                "{k:?} : {:?}",
                r.as_ref().map(|a| a.text.trim().to_string())
            );
        }
    }
}
