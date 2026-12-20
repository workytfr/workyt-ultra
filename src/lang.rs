//! Correcteur hors ligne : orthographe (dictionnaire Grammalecte via spellbook) et
//! règles de grammaire et de typographie, expliquées simplement pour les élèves.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::{LazyLock, Mutex, OnceLock, RwLock};

static DICT: OnceLock<spellbook::Dictionary> = OnceLock::new();
static PERSONAL: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(Default::default);
static IGNORED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(Default::default);
static SUGGESTIONS: LazyLock<Mutex<HashMap<String, Vec<String>>>> = LazyLock::new(Default::default);
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Charge le dictionnaire en arrière-plan (quelques dizaines de ms en release).
pub fn load_async(ctx: egui::Context, personal: Vec<String>) {
    if let Ok(mut p) = PERSONAL.write() {
        p.extend(personal.into_iter().map(|w| w.to_lowercase()));
    }
    std::thread::spawn(move || {
        let aff = include_str!("../assets/dict/fr.aff");
        let dic = include_str!("../assets/dict/fr.dic");
        if let Ok(d) = spellbook::Dictionary::new(aff, dic) {
            let _ = DICT.set(d);
            bump();
            ctx.request_repaint();
        }
    });
}

pub fn ready() -> bool {
    DICT.get().is_some()
}

/// Change à chaque modification du dictionnaire perso : invalide les caches.
pub fn generation() -> u64 {
    GENERATION.load(std::sync::atomic::Ordering::Relaxed)
}
fn bump() {
    GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub fn add_to_personal(word: &str) {
    if let Ok(mut p) = PERSONAL.write() {
        p.insert(norm(word).to_lowercase());
    }
    bump();
}
pub fn ignore(word: &str) {
    if let Ok(mut p) = IGNORED.write() {
        p.insert(norm(word).to_lowercase());
    }
    bump();
}
pub fn personal_words() -> Vec<String> {
    let mut v: Vec<String> = PERSONAL
        .read()
        .map(|p| p.iter().cloned().collect())
        .unwrap_or_default();
    v.sort();
    v
}

fn norm(w: &str) -> String {
    w.replace('’', "'")
}

/// Mots de Workyt et de l'école absents du dictionnaire général.
const BUILTIN: &[&str] = &[
    "workyt", "foxy", "lewis", "wkt", "seyès", "seyes", "cp", "ce1", "ce2", "cm1", "cm2", "6e",
    "5e", "4e", "3e", "2de", "1re", "brevet", "bac", "ent", "pronote", "edt", "svt", "eps", "emc",
    "qcm", "pdf", "png",
];

pub fn word_ok(word: &str) -> bool {
    let w = norm(word);
    let lower = w.to_lowercase();
    if BUILTIN.contains(&lower.as_str()) {
        return true;
    }
    if PERSONAL.read().map(|p| p.contains(&lower)).unwrap_or(false)
        || IGNORED.read().map(|p| p.contains(&lower)).unwrap_or(false)
    {
        return true;
    }
    match DICT.get() {
        Some(d) => d.check(&w) || d.check(&lower),
        None => true,
    }
}

/// Suggestions (lent : 20-150 ms), mises en cache.
pub fn suggest(word: &str) -> Vec<String> {
    let w = norm(word);
    if let Some(s) = SUGGESTIONS.lock().ok().and_then(|c| c.get(&w).cloned()) {
        return s;
    }
    let mut out = Vec::new();
    if let Some(d) = DICT.get() {
        d.suggest(&w, &mut out);
    }
    // Garde la majuscule initiale du mot tapé.
    if w.chars().next().is_some_and(char::is_uppercase) {
        out = out.into_iter().map(|s| capitalize(&s)).collect();
    }
    out.dedup();
    out.truncate(6);
    if let Ok(mut c) = SUGGESTIONS.lock() {
        c.insert(w, out.clone());
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IssueKind {
    Spelling,
    Grammar,
    Typography,
}

impl IssueKind {
    pub fn label(self) -> &'static str {
        match self {
            IssueKind::Spelling => "Orthographe",
            IssueKind::Grammar => "Grammaire",
            IssueKind::Typography => "Ponctuation",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Issue {
    /// Octets dans le texte brut.
    pub range: Range<usize>,
    pub kind: IssueKind,
    pub title: String,
    /// Explication à hauteur d'élève.
    pub message: String,
    /// Remplacements de toute la plage ; vide pour l'orthographe (suggestions à la demande).
    pub replacements: Vec<String>,
}

#[derive(Clone, Debug)]
struct Tok<'a> {
    text: &'a str,
    lower: String,
    range: Range<usize>,
    sentence_start: bool,
}

fn is_word_char(c: char) -> bool {
    // Les voyelles arabes (harakat) font partie du mot.
    c.is_alphabetic() || crate::arabe::est_signe(c)
}

fn tokenize(raw: &str) -> Vec<Tok<'_>> {
    let mut toks = Vec::new();
    let chars: Vec<(usize, char)> = raw.char_indices().collect();
    let mut i = 0;
    let mut sentence_start = true;
    while i < chars.len() {
        let (b, c) = chars[i];
        if is_word_char(c) {
            let start = b;
            let mut j = i + 1;
            while j < chars.len() {
                let cj = chars[j].1;
                let joins = (cj == '\'' || cj == '’' || cj == '-')
                    && j + 1 < chars.len()
                    && is_word_char(chars[j + 1].1);
                if is_word_char(cj) || joins {
                    j += 1;
                } else {
                    break;
                }
            }
            let end = if j < chars.len() {
                chars[j].0
            } else {
                raw.len()
            };
            let text = &raw[start..end];
            toks.push(Tok {
                text,
                lower: norm(text).to_lowercase(),
                range: start..end,
                sentence_start,
            });
            sentence_start = false;
            i = j;
        } else {
            if matches!(c, '.' | '!' | '?' | '…') {
                sentence_start = true;
            }
            if c.is_ascii_digit() {
                sentence_start = false;
            }
            i += 1;
        }
    }
    toks
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Recopie la majuscule du mot d'origine sur la correction.
fn keep_case(original: &str, fix: &str) -> String {
    if original.chars().next().is_some_and(char::is_uppercase) {
        capitalize(fix)
    } else {
        fix.to_string()
    }
}

const SUBJECTS: &[&str] = &[
    "je", "j'", "tu", "il", "elle", "on", "nous", "vous", "ils", "elles",
];
const AUX_AVOIR: &[&str] = &["ai", "as", "a", "avons", "avez", "ont"];
const MOTION_VERBS: &[&str] = &[
    "va",
    "vais",
    "vas",
    "vont",
    "allons",
    "allez",
    "aller",
    "habite",
    "habites",
    "habitons",
    "habitez",
    "habitent",
    "suis",
    "es",
    "sommes",
    "êtes",
    "sont",
    "rentre",
    "rentres",
    "arrive",
    "arrives",
    "pense",
    "penses",
    "commence",
    "commences",
    "commencent",
    "apprend",
    "apprends",
    "joue",
    "joues",
    "jouent",
    "jouons",
    "réussi",
    "aide",
    "aides",
    "parle",
    "parles",
    "pensent",
    "continue",
    "continues",
];
const FIXED_A: &[&str] = &[
    "cause", "côté", "partir", "pied", "vélo", "bientôt", "demain", "travers", "propos", "l'heure",
    "moitié", "gauche", "droite",
];
const PREPS: &[&str] = &[
    "de", "à", "dans", "sur", "sous", "avec", "pour", "par", "chez", "vers", "entre", "contre",
    "sans",
];
const PLURAL_DETS: &[&str] = &[
    "des",
    "mes",
    "tes",
    "ses",
    "nos",
    "vos",
    "leurs",
    "ces",
    "plusieurs",
    "quelques",
    "deux",
    "trois",
    "quatre",
    "cinq",
    "six",
    "sept",
    "huit",
    "neuf",
    "dix",
    "cent",
    "mille",
    "beaucoup de",
];
const INF_TRIGGERS: &[&str] = &[
    "pour",
    "sans",
    "de",
    "à",
    "faut",
    "va",
    "vais",
    "vas",
    "vont",
    "allons",
    "allez",
    "peux",
    "peut",
    "pouvons",
    "pouvez",
    "peuvent",
    "veux",
    "veut",
    "voulons",
    "voulez",
    "veulent",
    "dois",
    "doit",
    "devons",
    "devez",
    "doivent",
    "aime",
    "aimes",
    "aimons",
    "aimez",
    "aiment",
    "sais",
    "sait",
    "savons",
    "savez",
    "savent",
    "adore",
    "adores",
    "préfère",
    "préfères",
];
const NOT_NOUNS: &[&str] = &[
    "et",
    "ou",
    "où",
    "de",
    "du",
    "le",
    "la",
    "les",
    "un",
    "une",
    "en",
    "y",
    "ne",
    "pas",
    "plus",
    "très",
    "bien",
    "mal",
    "fois",
    "autres",
    "autre",
    "mêmes",
    "même",
    "petits",
    "grands",
    "beaux",
    "fois",
    "jours",
    "ans",
    "heures",
    "minutes",
    "premier",
    "première",
    "dernier",
    "dernière",
    "qui",
    "que",
    "quoi",
    "dont",
    "a",
    "à",
    "au",
    "aux",
    "est",
    "sont",
    "ont",
    "fait",
    "font",
    "peu",
    "trop",
    "assez",
    "tout",
    "tous",
    "toutes",
    "jamais",
    "souvent",
    "toujours",
    "aussi",
    "encore",
    "alors",
    "si",
    "mais",
    "car",
    "donc",
    "or",
    "ni",
    "fois",
    "gens",
];
const NOT_ER_VERBS: &[&str] = &[
    "hier",
    "premier",
    "dernier",
    "cher",
    "fier",
    "super",
    "léger",
    "entier",
    "papier",
    "cahier",
    "panier",
    "goûter",
    "dîner",
    "déjeuner",
    "souper",
    "hiver",
    "mer",
    "fer",
    "ver",
    "amer",
    "boucher",
    "boulanger",
    "étranger",
    "danger",
    "rocher",
    "clocher",
    "plancher",
    "escalier",
    "pommier",
    "poirier",
    "cerisier",
    "écolier",
    "chevalier",
    "policier",
    "pompier",
    "fermier",
    "sorcier",
    "laser",
    "poster",
    "hamster",
    "soccer",
    "chantier",
    "quartier",
    "sentier",
    "métier",
    "février",
    "janvier",
    "dossier",
    "clavier",
    "fichier",
    "atelier",
];

pub fn check(raw: &str) -> Vec<Issue> {
    let mut issues = Vec::new();
    let toks = tokenize(raw);
    spelling(&toks, &mut issues);
    grammar(raw, &toks, &mut issues);
    typography(raw, &toks, &mut issues);
    // Une seule remarque par endroit : la grammaire passe avant l'orthographe.
    issues.sort_by_key(|i| (i.range.start, i.kind != IssueKind::Grammar));
    let mut out: Vec<Issue> = Vec::new();
    for i in issues {
        if out.last().is_some_and(|l| l.range.end > i.range.start) {
            continue;
        }
        out.push(i);
    }
    out
}

fn spelling(toks: &[Tok], issues: &mut Vec<Issue>) {
    if !ready() {
        return;
    }
    for t in toks {
        let n = t.text.chars().count();
        let caps = t.text.chars().all(|c| !c.is_lowercase());
        // Le correcteur est français : l'arabe n'est pas vérifié.
        if n < 2 || (caps && n <= 5) || crate::arabe::contient_arabe(t.text) {
            continue;
        }
        if !word_ok(t.text) {
            issues.push(Issue {
                range: t.range.clone(),
                kind: IssueKind::Spelling,
                title: format!("« {} » ?", t.text),
                message: "Foxy ne connaît pas ce mot. Vérifie lettre par lettre, ou choisis une proposition. Si c'est un prénom ou un mot de ton cours, ajoute-le à ton dictionnaire.".into(),
                replacements: Vec::new(),
            });
        }
    }
}

fn push(
    issues: &mut Vec<Issue>,
    range: Range<usize>,
    kind: IssueKind,
    title: &str,
    message: &str,
    fix: Vec<String>,
) {
    issues.push(Issue {
        range,
        kind,
        title: title.into(),
        message: message.into(),
        replacements: fix,
    });
}

fn only_spaces_between(raw: &str, a: &Tok, b: &Tok) -> bool {
    raw[a.range.end..b.range.start]
        .chars()
        .all(|c| c == ' ' || c == '\u{a0}')
}

fn grammar(raw: &str, toks: &[Tok], issues: &mut Vec<Issue>) {
    let g = IssueKind::Grammar;
    for i in 0..toks.len() {
        let t = &toks[i];
        let w = t.lower.as_str();
        let prev = if i > 0 && only_spaces_between(raw, &toks[i - 1], t) {
            Some(toks[i - 1].lower.as_str())
        } else {
            None
        };
        let prev2 =
            if i > 1 && prev.is_some() && only_spaces_between(raw, &toks[i - 2], &toks[i - 1]) {
                Some(toks[i - 2].lower.as_str())
            } else {
                None
            };
        let next = toks.get(i + 1).filter(|n| only_spaces_between(raw, t, n));
        let next_w = next.map(|n| n.lower.as_str());

        // Mot répété : « le le »
        if let Some(n) = next {
            if n.lower == w
                && !matches!(w, "nous" | "vous" | "si" | "très")
                && w.chars().count() > 1
            {
                push(
                    issues,
                    t.range.start..n.range.end,
                    g,
                    "Mot en double",
                    "Tu as écrit deux fois le même mot à la suite. On en garde un seul.",
                    vec![t.text.to_string()],
                );
                continue;
            }
        }

        match w {
            // a / à
            "à" if prev.is_some_and(|p| matches!(p, "il" | "elle" | "on" | "qui" | "y")) => push(
                issues, t.range.clone(), g, "a ou à ?",
                "Ici, c'est le verbe avoir : on écrit « a » sans accent. Astuce de Foxy : si tu peux dire « avait » à la place, c'est « a ».",
                vec![keep_case(t.text, "a")],
            ),
            "a" if next_w.is_some_and(|n| FIXED_A.contains(&n)) && !prev.is_some_and(|p| SUBJECTS.contains(&p)) => push(
                issues, t.range.clone(), g, "a ou à ?",
                "Ici, on ne peut pas dire « avait » : c'est le petit mot « à », avec un accent.",
                vec![keep_case(t.text, "à")],
            ),
            "a" if prev.is_some_and(|p| MOTION_VERBS.contains(&p) || p == "grâce" || p == "jusqu") => push(
                issues, t.range.clone(), g, "a ou à ?",
                "Après ce verbe, on ne peut pas dire « avait » : c'est « à », avec un accent (« je vais à l'école »).",
                vec!["à".into()],
            ),
            // et / est
            "et" if prev.is_some_and(|p| matches!(p, "il" | "elle" | "on" | "ce" | "ça" | "cela" | "qui"))
                && !next_w.is_some_and(|n| matches!(n, "elle" | "elles" | "il" | "ils" | "moi" | "toi" | "lui" | "nous" | "vous" | "eux" | "sa" | "son" | "ses" | "le" | "la" | "les" | "un" | "une" | "des" | "mon" | "ma" | "mes" | "ton" | "ta" | "tes")) =>
            {
                push(issues, t.range.clone(), g, "et ou est ?",
                    "Ici, c'est le verbe être : on écrit « est ». Astuce de Foxy : si tu peux dire « était », c'est « est ». « Et » sert à ajouter (« un chat et un chien »).",
                    vec!["est".into()]);
            }
            "c'et" => push(issues, t.range.clone(), g, "c'est", "On écrit « c'est » avec un « s » : c'est le verbe être (« c'était »).", vec![keep_case(t.text, "c'est")]),
            // ou / où
            "ou" if prev == Some("là") => push(issues, t.range.clone(), g, "ou ou où ?", "Quand on parle d'un lieu, on écrit « où » avec un accent. « Ou » sans accent veut dire « ou bien ».", vec!["où".into()]),
            "d'ou" => push(issues, t.range.clone(), g, "d'où", "On écrit « d'où » avec un accent : on parle d'un lieu.", vec![keep_case(t.text, "d'où")]),
            "ou" if (t.sentence_start
                && next_w.is_some_and(|n| matches!(n, "est" | "sont" | "es" | "va" | "vas" | "vont" | "habite" | "habites" | "habitent" | "se" | "sommes" | "êtes" | "allons" | "allez" | "vit" | "vis" | "vivent")))
                || raw[t.range.end..].trim_start_matches([' ', '\u{a0}']).starts_with('?') =>
            {
                push(issues, t.range.clone(), g, "ou ou où ?", "Pour demander un lieu, on écrit « où » avec un accent. Si tu peux dire « ou bien », c'est « ou » sans accent.", vec![keep_case(t.text, "où")]);
            }
            // son / sont
            "son" if prev.is_some_and(|p| matches!(p, "ils" | "elles")) => push(
                issues, t.range.clone(), g, "son ou sont ?",
                "Ici, c'est le verbe être : on écrit « sont ». Astuce : si tu peux dire « étaient », c'est « sont ».",
                vec!["sont".into()],
            ),
            "sont" if prev.is_some_and(|p| PREPS.contains(&p) || p == "et") => push(
                issues, t.range.clone(), g, "son ou sont ?",
                "Ici, on parle de quelque chose qui est à lui : on écrit « son ». Astuce : si tu peux dire « mon », c'est « son ».",
                vec!["son".into()],
            ),
            // on / ont
            "on" if prev.is_some_and(|p| matches!(p, "ils" | "elles")) => push(
                issues, t.range.clone(), g, "on ou ont ?",
                "Après « ils » ou « elles », c'est le verbe avoir : « ont ». Astuce : si tu peux dire « avaient », c'est « ont ».",
                vec!["ont".into()],
            ),
            "ont" if t.sentence_start && !raw[t.range.end..].starts_with('-') => push(
                issues, t.range.clone(), g, "on ou ont ?",
                "En début de phrase, « on » veut dire « quelqu'un » ou « nous ». « Ont » est le verbe avoir (« ils ont »).",
                vec!["On".into()],
            ),
            // ce / se
            "ce" if prev.is_some_and(|p| matches!(p, "il" | "elle" | "on" | "ils" | "elles" | "qui")) => push(
                issues, t.range.clone(), g, "ce ou se ?",
                "Devant un verbe, on écrit « se » (« il se lave »). « Ce » va devant un nom (« ce chat »).",
                vec!["se".into()],
            ),
            // c'est / ces / ses / s'est
            "ces" | "ses" | "sais" | "sait" | "s'est"
                if next_w.is_some_and(|n| matches!(n, "un" | "une" | "très" | "vrai" | "faux" | "facile" | "difficile" | "super" | "génial" | "important" | "normal" | "beau" | "joli" | "mon" | "ma" | "ton" | "ta"))
                    && (t.sentence_start || prev.is_some_and(|p| matches!(p, "et" | "mais" | "car" | "donc" | "oui" | "non" | "que" | "quand" | "parce"))) =>
            {
                push(issues, t.range.clone(), g, "c'est ?",
                    "Pour dire « cela est », on écrit « c'est ». « Ces » et « ses » vont devant un nom au pluriel (« ses livres »).",
                    vec![keep_case(t.text, "c'est")]);
            }
            "quand" if next_w == Some("à") => push(issues, t.range.clone(), g, "quant à", "« Quant à » (avec un t) veut dire « pour ce qui est de ».", vec![keep_case(t.text, "quant")]),
            "peut" if prev == Some("un") => push(issues, t.range.clone(), g, "peu ou peut ?", "« Un peu » veut dire « une petite quantité » : sans t. « Il peut » vient du verbe pouvoir.", vec!["peu".into()]),
            "peu-être" => push(issues, t.range.clone(), g, "peut-être", "On écrit « peut-être » avec un t : il vient de « il peut être ».", vec![keep_case(t.text, "peut-être")]),
            _ => {}
        }

        // Pluriel après un déterminant pluriel : « des chat » → « des chats »
        let plural_trigger = prev.is_some_and(|p| PLURAL_DETS.contains(&p))
            || (prev == Some("les")
                && (i < 2
                    || toks[i - 1].sentence_start
                    || prev2.is_some_and(|p| PREPS.contains(&p))));
        if plural_trigger && ready() {
            let n = w.chars().count();
            if n >= 3
                && !w.ends_with(['s', 'x', 'z'])
                && !NOT_NOUNS.contains(&w)
                && !w.contains('\'')
                && word_ok(t.text)
                && !t.text.chars().next().is_some_and(char::is_uppercase)
            {
                let candidates: Vec<String> = if let Some(stem) = w.strip_suffix("al") {
                    vec![format!("{stem}aux"), format!("{w}s")]
                } else if w.ends_with("eau") || w.ends_with("au") || w.ends_with("eu") {
                    vec![format!("{w}x"), format!("{w}s")]
                } else {
                    vec![format!("{w}s")]
                };
                if let Some(fix) = candidates
                    .into_iter()
                    .find(|c| DICT.get().is_some_and(|d| d.check(c)))
                {
                    let p = prev.unwrap_or("les");
                    push(issues, t.range.clone(), g, "Pluriel",
                        &format!("Après « {p} », on parle de plusieurs choses : le nom se met au pluriel. On ajoute souvent un « s » (parfois un « x »)."),
                        vec![fix]);
                }
            }
        }

        // Infinitif après « pour », « il faut »… : « pour mangé » → « pour manger »
        if prev.is_some_and(|p| INF_TRIGGERS.contains(&p)) && ready() && w != "été" {
            let stem = w
                .strip_suffix("ées")
                .or_else(|| w.strip_suffix("és"))
                .or_else(|| w.strip_suffix("ée"))
                .or_else(|| w.strip_suffix('é'))
                .or_else(|| w.strip_suffix("ez"));
            if let Some(stem) = stem {
                let inf = format!("{stem}er");
                if stem.chars().count() >= 2 && DICT.get().is_some_and(|d| d.check(&inf)) {
                    push(issues, t.range.clone(), g, "Infinitif",
                        "Après ce mot, le verbe reste à l'infinitif, en « -er ». Astuce de Foxy : remplace par « mordre » ; si ça marche (« pour mordre »), c'est « -er ».",
                        vec![inf]);
                }
            }
        }

        // Participe après avoir : « j'ai manger » → « j'ai mangé »
        let after_aux = prev == Some("j'ai")
            || (prev.is_some_and(|p| AUX_AVOIR.contains(&p))
                && prev2.is_some_and(|p| SUBJECTS.contains(&p)));
        if after_aux && ready() {
            if let Some(stem) = w.strip_suffix("er") {
                let part = format!("{stem}é");
                if !NOT_ER_VERBS.contains(&w)
                    && stem.chars().count() >= 2
                    && DICT.get().is_some_and(|d| d.check(&part))
                {
                    push(issues, t.range.clone(), g, "-er ou -é ?",
                        "Après « avoir » (j'ai, il a, ils ont…), on écrit « -é ». Astuce de Foxy : remplace par « mordu » ; si ça marche (« j'ai mordu »), c'est « -é ».",
                        vec![part]);
                }
            }
        }
    }
}

fn typography(raw: &str, toks: &[Tok], issues: &mut Vec<Issue>) {
    let ty = IssueKind::Typography;
    // Majuscule en début de phrase (après . ! ?)
    for t in toks.iter().skip(1) {
        if t.sentence_start && t.text.chars().next().is_some_and(char::is_lowercase) {
            push(
                issues,
                t.range.clone(),
                ty,
                "Majuscule",
                "Une phrase commence toujours par une majuscule.",
                vec![capitalize(t.text)],
            );
        }
    }
    if let Some(first) = toks.first() {
        let prose = raw.trim_end().ends_with(['.', '!', '?']) && raw.contains(' ');
        if prose
            && first.text.chars().next().is_some_and(char::is_lowercase)
            && raw[..first.range.start].trim().is_empty()
        {
            push(
                issues,
                first.range.clone(),
                ty,
                "Majuscule",
                "Une phrase commence toujours par une majuscule.",
                vec![capitalize(first.text)],
            );
        }
    }
    let chars: Vec<(usize, char)> = raw.char_indices().collect();
    for k in 0..chars.len() {
        let (b, c) = chars[k];
        let prev = if k > 0 { Some(chars[k - 1].1) } else { None };
        let next = chars.get(k + 1).map(|x| x.1);
        let line_start = prev.is_none() || prev == Some('\n');
        match c {
            ' ' if next == Some(' ') && !line_start && prev != Some(' ') => {
                let mut e = k + 1;
                while e < chars.len() && chars[e].1 == ' ' {
                    e += 1;
                }
                let end = chars.get(e).map(|x| x.0).unwrap_or(raw.len());
                if e < chars.len() && chars[e].1 != '\n' {
                    push(
                        issues,
                        b..end,
                        ty,
                        "Espaces en trop",
                        "Il y a plusieurs espaces à la suite : une seule suffit entre deux mots.",
                        vec![" ".into()],
                    );
                }
            }
            ',' | '.'
                if prev == Some(' ')
                    && k >= 2
                    && chars[k - 2].1 != ' '
                    && !(c == '.' && next == Some('.')) =>
            {
                push(
                    issues,
                    chars[k - 1].0..b + 1,
                    ty,
                    "Espace avant la ponctuation",
                    "On ne met pas d'espace avant une virgule ou un point.",
                    vec![c.to_string()],
                );
            }
            ',' if next.is_some_and(char::is_alphabetic) => {
                push(
                    issues,
                    b..b + 1,
                    ty,
                    "Espace après la virgule",
                    "Après une virgule, on met une espace.",
                    vec![", ".into()],
                );
            }
            '?' | '!' | ';' | ':'
                if prev.is_some_and(|p| p.is_alphanumeric() || p == '»' || p == ')') =>
            {
                let digits = prev.is_some_and(|p| p.is_ascii_digit())
                    && next.is_some_and(|n| n.is_ascii_digit());
                let url = c == ':' && raw[b..].starts_with("://");
                let repeated = k >= 1 && matches!(prev, Some('?' | '!'));
                if !digits && !url && !repeated {
                    let pb = chars[k - 1].0;
                    let pc = chars[k - 1].1;
                    push(
                        issues,
                        pb..b + c.len_utf8(),
                        ty,
                        "Espace avant « ? ! : ; »",
                        &format!("En français, on met une espace avant « {c} »."),
                        vec![format!("{pc} {c}")],
                    );
                }
            }
            _ => {}
        }
    }
}

/// Applique un remplacement (octets) et renvoie le nouveau texte.
pub fn apply(raw: &str, range: &Range<usize>, replacement: &str) -> String {
    format!(
        "{}{}{}",
        &raw[..range.start],
        replacement,
        &raw[range.end..]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load() {
        if DICT.get().is_none() {
            let d = spellbook::Dictionary::new(
                include_str!("../assets/dict/fr.aff"),
                include_str!("../assets/dict/fr.dic"),
            )
            .unwrap();
            let _ = DICT.set(d);
        }
    }

    fn fixes(text: &str) -> Vec<(String, Vec<String>)> {
        load();
        check(text)
            .into_iter()
            .map(|i| (text[i.range.clone()].to_string(), i.replacements))
            .collect()
    }

    #[test]
    fn spelling_flags_unknown_words() {
        load();
        let i = check("La maisom est grande.");
        assert_eq!(i.len(), 1);
        assert_eq!(i[0].kind, IssueKind::Spelling);
        assert!(suggest("maisom").contains(&"maison".to_string()));
        assert!(
            check("Aujourd'hui, l'élève va à l'école.").is_empty(),
            "{:?}",
            check("Aujourd'hui, l'élève va à l'école.")
        );
    }

    #[test]
    fn homophones() {
        assert_eq!(fixes("Il à un chat."), vec![("à".into(), vec!["a".into()])]);
        assert_eq!(
            fixes("Je vais a la plage."),
            vec![("a".into(), vec!["à".into()])]
        );
        assert_eq!(
            fixes("Elle et grande."),
            vec![("et".into(), vec!["est".into()])]
        );
        assert!(fixes("Lui et elle jouent.").is_empty());
        assert_eq!(
            fixes("Ils son partis."),
            vec![("son".into(), vec!["sont".into()])]
        );
        assert_eq!(
            fixes("Ils on faim."),
            vec![("on".into(), vec!["ont".into()])]
        );
        assert_eq!(fixes("Il ce lave."), vec![("ce".into(), vec!["se".into()])]);
        assert_eq!(
            fixes("Ses un ami."),
            vec![("Ses".into(), vec!["C'est".into()])]
        );
    }

    #[test]
    fn verbs() {
        assert_eq!(
            fixes("J'ai manger une pomme."),
            vec![("manger".into(), vec!["mangé".into()])]
        );
        assert_eq!(
            fixes("Il faut mangé."),
            vec![("mangé".into(), vec!["manger".into()])]
        );
        assert!(fixes("J'ai un cahier.").is_empty());
    }

    #[test]
    fn plurals() {
        assert_eq!(
            fixes("Il a des chat."),
            vec![("chat".into(), vec!["chats".into()])]
        );
        assert_eq!(
            fixes("Je vois deux cheval."),
            vec![("cheval".into(), vec!["chevaux".into()])]
        );
        assert!(fixes("Il les mange.").is_empty());
    }

    #[test]
    fn typography_rules() {
        assert_eq!(
            fixes("Tu viens? oui."),
            vec![
                ("s?".into(), vec!["s ?".into()]),
                ("oui".into(), vec!["Oui".into()])
            ]
        );
        assert_eq!(
            fixes("Un chat , un chien."),
            vec![(" ,".into(), vec![",".into()])]
        );
        assert_eq!(
            fixes("Il est 10:30 ."),
            vec![(" .".into(), vec![".".into()])]
        );
        assert_eq!(fixes("Le  chat."), vec![("  ".into(), vec![" ".into()])]);
        assert_eq!(
            fixes("Le le chat."),
            vec![("Le le".into(), vec!["Le".into()])]
        );
    }
}
