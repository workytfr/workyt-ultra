//! Moteur « Code » de Workyt Ultra : un petit interpréteur Python scolaire.
//!
//! Le langage est un sous-ensemble de Python 3, celui des programmes de
//! mathématiques, de SNT et de NSI, interprété en Rust pur. Il n'a aucun accès
//! aux fichiers, au réseau ni au système. L'exécution est bornée (nombre de
//! pas, profondeur de récursion, taille de la sortie et des données) et ne
//! panique jamais : toute erreur devient un message en français, avec son
//! numéro de ligne, pensé pour des élèves.
//!
//! Organisation :
//! - `lexer` : découpage en jetons (indentation, chaînes, f-strings) ;
//! - `parser` : arbre syntaxique ;
//! - `interp` : valeurs, exécution, fonctions natives, modules math/random/turtle ;
//! - ce fichier : API publique, coloration syntaxique, export SVG de la tortue, exemples.
#![allow(dead_code)]

mod interp;
mod lexer;
mod parser;
#[cfg(test)]
mod tests;

use std::fmt::Write as _;
use std::ops::Range;

/// Nombre maximal de pas d'exécution (instructions, tours de boucle, appels).
pub const MAX_STEPS: u64 = 2_000_000;
/// Profondeur maximale d'appels de fonctions imbriqués.
pub const MAX_DEPTH: usize = 1000;
/// Taille maximale de la sortie (en octets).
pub const MAX_OUTPUT: usize = 100_000;
/// Nombre maximal d'éléments d'une liste, d'un tuple ou d'un range parcouru.
pub const MAX_LEN: usize = 2_000_000;
/// Longueur maximale d'un texte (en octets).
pub const MAX_STR: usize = 10_000_000;
/// Nombre maximal de traits de tortue.
pub const MAX_SEGS: usize = 200_000;
/// Pile du fil d'exécution : large, pour que la récursion autorisée tienne.
const STACK: usize = 256 << 20;

/// Erreur rendue à l'élève. `message` est la phrase complète à afficher,
/// préfixée par « Ligne N : » quand la ligne est connue (`line` > 0).
#[derive(Debug, Clone, PartialEq)]
pub struct CodeError {
    pub line: usize,
    pub message: String,
}

/// Un trait de la tortue, en coordonnées « tortue » (origine au centre,
/// axe des y vers le haut, une unité = un pixel de l'écran turtle).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurtleSeg {
    pub from: [f32; 2],
    pub to: [f32; 2],
    /// Couleur 0xRRGGBB.
    pub color: u32,
    pub width: f32,
}

/// Résultat d'une exécution : la sortie produite (même partielle en cas
/// d'erreur), l'erreur éventuelle, le dessin de la tortue et le nombre de pas.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunResult {
    pub output: String,
    pub error: Option<CodeError>,
    pub turtle: Vec<TurtleSeg>,
    pub steps: u64,
}

/// Classe d'un jeton pour la coloration syntaxique.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok {
    Keyword,
    Builtin,
    String,
    Number,
    Comment,
    Operator,
    Ident,
    Function,
}

/// Mots réservés de Python (y compris ceux qu'on ne prend pas en charge,
/// pour les colorer et donner un message clair).
pub(crate) const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

/// Erreur interne (avant mise en forme) : `line` vaut 0 tant que l'instruction
/// en cours ne l'a pas renseignée.
#[derive(Debug, Clone)]
pub(crate) struct Fault {
    pub line: usize,
    pub msg: String,
}

impl Fault {
    pub fn new(msg: impl Into<String>) -> Self {
        Fault {
            line: 0,
            msg: msg.into(),
        }
    }
    pub fn at(line: usize, msg: impl Into<String>) -> Self {
        Fault {
            line,
            msg: msg.into(),
        }
    }
    fn into_error(self) -> CodeError {
        let message = if self.line > 0 {
            format!("Ligne {} : {}", self.line, self.msg)
        } else {
            self.msg
        };
        CodeError {
            line: self.line,
            message,
        }
    }
}

/// Exécute un programme. `inputs` fournit à l'avance les réponses aux
/// `input()`, dans l'ordre. L'exécution a lieu sur un fil dédié à grande pile :
/// même une panique imprévue devient une erreur, jamais un plantage.
pub fn run(src: &str, inputs: &[String]) -> RunResult {
    let (s, i) = (src.to_owned(), inputs.to_vec());
    let job = std::thread::Builder::new()
        .name("workyt-code".into())
        .stack_size(STACK)
        .spawn(move || run_here(&s, &i));
    match job {
        Ok(h) => h.join().unwrap_or_else(|_| RunResult {
            error: Some(CodeError {
                line: 0,
                message: "Erreur interne de l'interpréteur (désolé !)".into(),
            }),
            ..Default::default()
        }),
        Err(_) => run_here(src, inputs),
    }
}

fn run_here(src: &str, inputs: &[String]) -> RunResult {
    let mut res = RunResult::default();
    let prog = match parser::parse_program(src) {
        Ok(p) => p,
        Err(f) => {
            res.error = Some(f.into_error());
            return res;
        }
    };
    let mut it = interp::Interp::new(inputs);
    let r = it.exec_program(&prog);
    res.output = std::mem::take(&mut it.out);
    res.turtle = std::mem::take(&mut it.turtle.segs);
    res.steps = it.steps;
    if let Err(f) = r {
        res.error = Some(f.into_error());
    }
    res
}

// ---------------------------------------------------------------------------
// Coloration syntaxique
// ---------------------------------------------------------------------------

/// Découpe le source en plages d'octets colorables. Tolérant : ne échoue
/// jamais, même sur du code incomplet (chaîne non fermée, etc.).
pub fn highlight(src: &str) -> Vec<(Range<usize>, Tok)> {
    let cs: Vec<(usize, char)> = src.char_indices().collect();
    let n = cs.len();
    let at = |k: usize| if k < n { cs[k].0 } else { src.len() };
    let mut out = Vec::new();
    let mut after_def = false;
    let mut i = 0;
    while i < n {
        let (b, c) = cs[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        let tok = if c == '#' {
            while i < n && cs[i].1 != '\n' {
                i += 1;
            }
            Tok::Comment
        } else if c == '"' || c == '\'' {
            i = scan_string(&cs, i);
            Tok::String
        } else if c.is_ascii_digit() || (c == '.' && i + 1 < n && cs[i + 1].1.is_ascii_digit()) {
            while i < n {
                let d = cs[i].1;
                let sign = (d == '+' || d == '-') && i > start && matches!(cs[i - 1].1, 'e' | 'E');
                if d.is_ascii_alphanumeric() || d == '.' || d == '_' || sign {
                    i += 1;
                } else {
                    break;
                }
            }
            Tok::Number
        } else if c.is_alphabetic() || c == '_' {
            while i < n && (cs[i].1.is_alphanumeric() || cs[i].1 == '_') {
                i += 1;
            }
            let w = &src[b..at(i)];
            let prefix = matches!(
                w.to_ascii_lowercase().as_str(),
                "f" | "r" | "b" | "u" | "fr" | "rf"
            );
            if prefix && i < n && (cs[i].1 == '"' || cs[i].1 == '\'') {
                i = scan_string(&cs, i);
                Tok::String
            } else {
                let next = cs[i..].iter().map(|x| x.1).find(|ch| !ch.is_whitespace());
                let t = if KEYWORDS.contains(&w) {
                    Tok::Keyword
                } else if after_def {
                    Tok::Function
                } else if interp::BUILTINS.contains(&w) || matches!(w, "math" | "random" | "turtle")
                {
                    Tok::Builtin
                } else if next == Some('(') {
                    Tok::Function
                } else {
                    Tok::Ident
                };
                after_def = w == "def";
                out.push((b..at(i), t));
                continue;
            }
        } else {
            while i < n && "+-*/%=<>!&|^~@:;,.()[]{}".contains(cs[i].1) {
                i += 1;
            }
            if i == start {
                i += 1;
            }
            Tok::Operator
        };
        after_def = false;
        out.push((b..at(i), tok));
    }
    out
}

/// Renvoie l'indice (en caractères) juste après la chaîne qui commence en `i`.
fn scan_string(cs: &[(usize, char)], i: usize) -> usize {
    let n = cs.len();
    let q = cs[i].1;
    let triple = i + 2 < n && cs[i + 1].1 == q && cs[i + 2].1 == q;
    let mut j = i + if triple { 3 } else { 1 };
    while j < n {
        let c = cs[j].1;
        if c == '\\' {
            j += 2;
            continue;
        }
        if triple {
            if c == q && j + 2 < n && cs[j + 1].1 == q && cs[j + 2].1 == q {
                return j + 3;
            }
        } else if c == q {
            return j + 1;
        } else if c == '\n' {
            return j;
        }
        j += 1;
    }
    n
}

// ---------------------------------------------------------------------------
// Export SVG de la tortue
// ---------------------------------------------------------------------------

/// Document SVG complet du dessin : fond blanc, cadré sur les traits, le plus
/// grand côté mesurant `size_px` pixels.
pub fn turtle_svg(segs: &[TurtleSeg], size_px: f32) -> String {
    let size = if size_px.is_finite() {
        size_px.clamp(16.0, 8192.0)
    } else {
        400.0
    };
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    let mut wmax: f32 = 1.0;
    for s in segs {
        for p in [s.from, s.to] {
            if p[0].is_finite() && p[1].is_finite() {
                x0 = x0.min(p[0]);
                y0 = y0.min(p[1]);
                x1 = x1.max(p[0]);
                y1 = y1.max(p[1]);
            }
        }
        if s.width.is_finite() {
            wmax = wmax.max(s.width);
        }
    }
    if x0 > x1 {
        (x0, y0, x1, y1) = (-100.0, -100.0, 100.0, 100.0);
    }
    let span = (x1 - x0).max(y1 - y0).max(1.0);
    let margin = span * 0.05 + wmax;
    (x0, y0, x1, y1) = (x0 - margin, y0 - margin, x1 + margin, y1 + margin);
    let (w, h) = (x1 - x0, y1 - y0);
    let scale = size / w.max(h);
    let (pw, ph) = (w * scale, h * scale);
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{pw:.0}" height="{ph:.0}" viewBox="0 0 {pw:.2} {ph:.2}"><rect width="100%" height="100%" fill="#ffffff"/><g fill="none" stroke-linecap="round" stroke-linejoin="round">"##
    );
    // Les traits consécutifs de même style deviennent une seule polyligne.
    let mut i = 0;
    while i < segs.len() {
        let s = segs[i];
        let mut pts = vec![s.from, s.to];
        let mut j = i + 1;
        while j < segs.len()
            && segs[j].color == s.color
            && segs[j].width == s.width
            && Some(&segs[j].from) == pts.last()
        {
            pts.push(segs[j].to);
            j += 1;
        }
        let lw = (s.width * scale.clamp(0.5, 2.0)).max(0.75);
        svg.push_str("<polyline points=\"");
        for (k, q) in pts.iter().enumerate() {
            if k > 0 {
                svg.push(' ');
            }
            let _ = write!(svg, "{:.2},{:.2}", (q[0] - x0) * scale, (y1 - q[1]) * scale);
        }
        let _ = write!(
            svg,
            "\" stroke=\"#{:06x}\" stroke-width=\"{lw:.2}\"/>",
            s.color & 0xff_ffff
        );
        i = j;
    }
    svg.push_str("</g></svg>");
    svg
}

// ---------------------------------------------------------------------------
// Exemples
// ---------------------------------------------------------------------------

/// Programmes d'exemple (titre, code), prêts à être chargés dans l'éditeur.
pub fn exemples() -> &'static [(&'static str, &'static str)] {
    EXEMPLES
}

const EXEMPLES: &[(&str, &str)] = &[
    (
        "Bonjour",
        r#"# Ton premier programme : afficher du texte
prenom = "Ada"
print("Bonjour", prenom, "!")
print(f"Ton prénom contient {len(prenom)} lettres.")
"#,
    ),
    (
        "Table de multiplication",
        r#"n = 7
for i in range(1, 11):
    print(f"{n} x {i} = {n * i}")
"#,
    ),
    (
        "Suite de Syracuse",
        r#"# On part d'un entier et on applique la règle jusqu'à atteindre 1
n = 27
etapes = 0
maximum = n
while n != 1:
    if n % 2 == 0:
        n = n // 2
    else:
        n = 3 * n + 1
    etapes += 1
    maximum = max(maximum, n)
print("Nombre d'étapes :", etapes)
print("Altitude maximale :", maximum)
"#,
    ),
    (
        "Fonction et racines du second degré",
        r#"from math import sqrt

def racines(a, b, c):
    """Renvoie la liste des solutions de ax² + bx + c = 0."""
    delta = b**2 - 4*a*c
    if delta > 0:
        x1 = (-b - sqrt(delta)) / (2*a)
        x2 = (-b + sqrt(delta)) / (2*a)
        return [x1, x2]
    elif delta == 0:
        return [-b / (2*a)]
    else:
        return []

print("Discriminant positif :", racines(1, -3, 2))
print("Discriminant nul :", racines(1, 2, 1))
print("Discriminant négatif :", racines(1, 0, 1))
"#,
    ),
    (
        "Moyenne d'une liste",
        r#"notes = [12, 15.5, 9, 17, 14]
total = 0
for note in notes:
    total += note
moyenne = total / len(notes)
print("Notes :", notes)
print(f"Moyenne : {moyenne:.2f}")
print("Meilleure note :", max(notes))
"#,
    ),
    (
        "Tortue : étoile",
        r#"from turtle import *

couleur("orange")
width(3)
for i in range(5):
    avance(150)
    tourne_droite(144)
"#,
    ),
    (
        "Simulation d'un dé",
        r#"from random import randint

lancers = 600
effectifs = [0, 0, 0, 0, 0, 0]
for i in range(lancers):
    de = randint(1, 6)
    effectifs[de - 1] += 1

for face in range(1, 7):
    frequence = effectifs[face - 1] / lancers
    print(f"Face {face} : {effectifs[face - 1]} fois (fréquence {frequence:.3f})")
"#,
    ),
    (
        "Fonction récursive : factorielle",
        r#"def factorielle(n):
    if n == 0:
        return 1
    return n * factorielle(n - 1)

for k in range(11):
    print(f"{k}! = {factorielle(k)}")
"#,
    ),
    (
        "Compter les lettres (dictionnaire)",
        r#"texte = "abracadabra"
compte = {}
for lettre in texte:
    if lettre in compte:
        compte[lettre] += 1
    else:
        compte[lettre] = 1
for lettre, n in compte.items():
    print(lettre, ":", n)
"#,
    ),
    (
        "Tortue : spirale colorée",
        r#"import turtle

couleurs = ["red", "orange", "gold", "green", "blue", "purple"]
for i in range(72):
    turtle.color(couleurs[i % 6])
    turtle.forward(i * 3)
    turtle.left(59)
"#,
    ),
];
