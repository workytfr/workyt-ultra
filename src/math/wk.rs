//! L'écriture Workyt des formules : ce qui est enregistré dans les fichiers .wkt.
//!
//! Plus légère que le LaTeX, pensée pour être tapée au clavier et relue telle quelle :
//!
//! | On écrit                              | On obtient                        |
//! |---------------------------------------|-----------------------------------|
//! | `Δ = b² - 4ac`                        | Δ = b² − 4ac                      |
//! | `x = (-b +- racine(Δ))/(2a)`          | une fraction, ±, une racine       |
//! | `racine(3; x)`                        | racine cubique                    |
//! | `somme(k=1; n; k²)`                   | ∑ avec ses bornes                 |
//! | `int(0; 1; x² dx)`, `lim(x->0; …)`    | intégrale, limite                 |
//! | `vec(AB)`, `abs(x)`, `norme(u)`       | flèche, valeur absolue, norme     |
//! | `mat(1, 2; 3, 4)`, `syst(x+y=2; x-y=0)` | matrice, système                |
//! | `rouge(x²)`, `couleur(#FF6A1A; x)`    | couleurs                          |
//! | `"km/h"`                              | texte droit                       |
//! | `chimie(2H2 + O2 -> 2H2O)`            | équation chimique                 |
//!
//! Règles :
//! - `/` met en fraction les deux morceaux qui l'entourent ; leurs parenthèses s'effacent ;
//! - `^` et `_` prennent un morceau : `x^2`, `x^(n+1)`, `u_n` ; `²`, `³`, `₁` marchent aussi ;
//! - une virgule entre deux chiffres est décimale (`3,14`) ;
//! - les symboles s'écrivent par leur nom (`alpha`, `pi`, `inf`, `RR`) ou tels quels (α, π, ∞, ℝ) ;
//! - `<=` `>=` `!=` `~=` `->` `=>` `<=>` `+-` `*` donnent ≤ ≥ ≠ ≈ → ⇒ ⇔ ± × ;
//! - `{ … }` groupe sans rien afficher ; `` ` `` devant un caractère l'écrit tel quel.
//!
//! Le LaTeX reste accepté (code collé, anciens fichiers) et on peut toujours en ressortir.

use super::*;

/// Couleurs nommées (palette Workyt).
pub const COLORS: &[(&str, u32)] = &[
    ("rouge", 0xE5484D),
    ("orange", 0xFF6A1A),
    ("jaune", 0xF5B400),
    ("vert", 0x2FA36B),
    ("bleu", 0x2F7FD8),
    ("ciel", 0x6EC1E4),
    ("violet", 0x8B5CF6),
    ("rose", 0xF72585),
    ("marron", 0x9A5B2E),
    ("gris", 0x7A716B),
    ("noir", 0x1A1512),
];

pub fn color_named(n: &str) -> Option<u32> {
    COLORS.iter().find(|(k, _)| *k == n).map(|c| c.1)
}

/// Une formule écrite en LaTeX (anciens fichiers, code collé) plutôt qu'en écriture Workyt.
pub fn looks_like_latex(src: &str) -> bool {
    if src.trim_start().starts_with('$') {
        return true;
    }
    let mut quoted = false;
    let mut esc = false;
    for c in src.chars() {
        if esc {
            esc = false;
            continue;
        }
        match c {
            '`' => esc = true,
            '"' => quoted = !quoted,
            '\\' if !quoted => return true,
            _ => {}
        }
    }
    false
}

// ───────────── Vocabulaire ─────────────

/// Mots propres à Workyt → symbole.
const WORDS: &[(&str, &str)] = &[
    ("infini", "∞"),
    ("inf", "∞"),
    ("pourtout", "∀"),
    ("existe", "∃"),
    ("appartient", "∈"),
    ("napp", "∉"),
    ("inclus", "⊂"),
    ("union", "∪"),
    ("inter", "∩"),
    ("vide", "∅"),
    ("environ", "≈"),
    ("degre", "°"),
    ("degré", "°"),
    ("donc", "⇒"),
    ("equiv", "⇔"),
    ("parallele", "∥"),
    ("perp", "⊥"),
    ("RR", "ℝ"),
    ("NN", "ℕ"),
    ("ZZ", "ℤ"),
    ("QQ", "ℚ"),
    ("CC", "ℂ"),
    ("DD", "𝔻"),
];

/// Noms LaTeX trop courts ou trop proches d'un produit de lettres pour servir de mot.
const NOT_WORDS: &[&str] = &[
    "in", "ni", "le", "ge", "ne", "to", "mp", "pm", "ll", "gg", "Re", "Im", "wp", "S", "mid",
    "vee", "neg", "sim", "land", "lor", "star", "circ", "ast", "vert", "Vert", "prime", "gets",
    "Box", "square", "dots", "div", "cup", "cap", "ell", "ohm", "micro", "euro",
];

fn word_symbol(w: &str) -> Option<&'static str> {
    if let Some((_, s)) = WORDS.iter().find(|(k, _)| *k == w) {
        return Some(s);
    }
    SYMBOLS
        .iter()
        .find(|(k, _)| {
            *k == w
                && k.len() >= 2
                && k.chars().all(|c| c.is_ascii_alphabetic())
                && !NOT_WORDS.contains(k)
        })
        .map(|(_, s)| *s)
}

const BIG: &[(&str, &str)] = &[
    ("somme", "∑"),
    ("sum", "∑"),
    ("produit", "∏"),
    ("prod", "∏"),
    ("int", "∫"),
    ("integrale", "∫"),
    ("iint", "∬"),
    ("iiint", "∭"),
    ("oint", "∮"),
    ("lim", "lim"),
    ("limsup", "lim sup"),
    ("liminf", "lim inf"),
    ("bigcup", "⋃"),
    ("bigcap", "⋂"),
    ("bigoplus", "⨁"),
    ("coprod", "∐"),
];

fn word_bigop(w: &str) -> Option<&'static str> {
    BIG.iter().find(|(k, _)| *k == w).map(|(_, s)| *s)
}

fn bigop_word(op: &str) -> &'static str {
    BIG.iter()
        .find(|(_, s)| *s == op)
        .map(|(k, _)| *k)
        .unwrap_or("somme")
}

const ACCENTS: &[(&str, Accent)] = &[
    ("vec", Accent::Vec),
    ("barre", Accent::Bar),
    ("bar", Accent::Bar),
    ("chapeau", Accent::Hat),
    ("hat", Accent::Hat),
    ("point", Accent::Dot),
    ("dot", Accent::Dot),
    ("pointpoint", Accent::DDot),
    ("ddot", Accent::DDot),
    ("tilde", Accent::Tilde),
    ("souligne", Accent::Underline),
    ("underline", Accent::Underline),
    ("encadre", Accent::Boxed),
    ("boxed", Accent::Boxed),
    ("raye", Accent::Cancel),
    ("cancel", Accent::Cancel),
];

const MATRICES: &[(&str, MatKind)] = &[
    ("mat", MatKind::Plain),
    ("pmat", MatKind::Paren),
    ("bmat", MatKind::Bracket),
    ("Bmat", MatKind::Brace),
    ("vmat", MatKind::Vbar),
    ("Vmat", MatKind::DVbar),
    ("syst", MatKind::Cases),
    ("aligne", MatKind::Aligned),
];

/// Délimiteurs nommés : `abs(x)` → |x|.
const DELIMS: &[(&str, &str, &str)] = &[
    ("abs", "|", "|"),
    ("norme", "‖", "‖"),
    ("norm", "‖", "‖"),
    ("ent", "⌊", "⌋"),
    ("accolades", "{", "}"),
    ("chevrons", "⟨", "⟩"),
];

/// Les mots qui demandent une parenthèse juste après : `racine(…)`, `rouge(…)`…
fn is_construct(w: &str) -> bool {
    matches!(
        w,
        "racine"
            | "sqrt"
            | "frac"
            | "binom"
            | "chimie"
            | "ce"
            | "op"
            | "couleur"
            | "color"
            | "espace"
            | "fleche"
            | "entre"
            | "texte"
            | "text"
    ) || ACCENTS.iter().any(|a| a.0 == w)
        || MATRICES.iter().any(|a| a.0 == w)
        || DELIMS.iter().any(|a| a.0 == w)
        || color_named(w).is_some()
        || word_bigop(w).is_some()
}

/// Un mot qui ne se lit pas comme une suite de lettres.
fn is_keyword(w: &str) -> bool {
    is_construct(w) || word_symbol(w).is_some() || FUNCS.contains(&w) || func_prefix(w).is_some()
}

/// « sinx » → sin + x. Pas pour les fonctions de deux lettres trop courantes (ch, sh, th).
fn func_prefix(w: &str) -> Option<&'static str> {
    FUNCS
        .iter()
        .filter(|f| {
            !matches!(**f, "ch" | "sh" | "th" | "Pr" | "inf")
                && w.len() > f.len()
                && w.starts_with(**f)
        })
        .max_by_key(|f| f.len())
        .copied()
}

/// Opérateurs de plusieurs caractères (les plus longs d'abord).
const OPS: &[(&str, &str)] = &[
    ("<=>", "⇔"),
    ("<->", "↔"),
    ("...", "…"),
    ("->", "→"),
    ("=>", "⇒"),
    ("<=", "≤"),
    (">=", "≥"),
    ("!=", "≠"),
    ("~=", "≈"),
    ("+-", "±"),
    ("*", "×"),
    ("-", "−"),
];

const SUP: &[(char, char)] = &[
    ('⁰', '0'),
    ('¹', '1'),
    ('²', '2'),
    ('³', '3'),
    ('⁴', '4'),
    ('⁵', '5'),
    ('⁶', '6'),
    ('⁷', '7'),
    ('⁸', '8'),
    ('⁹', '9'),
    ('⁺', '+'),
    ('⁻', '−'),
    ('ⁿ', 'n'),
];
const SUB: &[(char, char)] = &[
    ('₀', '0'),
    ('₁', '1'),
    ('₂', '2'),
    ('₃', '3'),
    ('₄', '4'),
    ('₅', '5'),
    ('₆', '6'),
    ('₇', '7'),
    ('₈', '8'),
    ('₉', '9'),
];

fn unit_char(c: char) -> bool {
    c.is_alphanumeric() || "∞∅ℏℓ∂∇°%′…ℝℕℤℚℂ𝔻".contains(c)
}

// ───────────── Lecture ─────────────

#[derive(Clone, Copy)]
enum Stop {
    None,
    Char(char),
    /// Arguments d'un mot : `)`, `;` ou `,`.
    Args,
}

struct P {
    s: Vec<char>,
    i: usize,
}

/// Lit une formule en écriture Workyt. Tolérant : rien ne panique, rien n'est perdu.
pub fn parse(src: &str) -> Row {
    let mut p = P {
        s: src.chars().collect(),
        i: 0,
    };
    let mut out = Row::new();
    // Une parenthèse fermante orpheline ne doit pas arrêter la lecture.
    while p.i < p.s.len() {
        out.extend(p.row(Stop::None));
        if p.i < p.s.len() {
            out.push(Atom::Sym(p.s[p.i].to_string()));
            p.i += 1;
        }
    }
    out
}

impl P {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }
    fn at(&self, k: usize) -> Option<char> {
        self.s.get(self.i + k).copied()
    }
    fn starts_with(&self, t: &str) -> bool {
        t.chars().enumerate().all(|(k, c)| self.at(k) == Some(c))
    }
    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn skip_ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.i += 1;
        }
    }

    fn stops(&self, stop: Stop, c: char) -> bool {
        match stop {
            Stop::None => false,
            Stop::Char(x) => c == x,
            Stop::Args => matches!(c, ')' | ';' | ','),
        }
    }

    fn row(&mut self, stop: Stop) -> Row {
        let mut out = Row::new();
        // Début du dernier morceau : ce que `/` met au numérateur.
        let mut unit: Option<usize> = None;
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.i += 1;
                continue;
            }
            if self.stops(stop, c) {
                break;
            }
            if let Some((tok, sym)) = OPS.iter().find(|(t, _)| self.starts_with(t)) {
                self.i += tok.chars().count();
                out.push(Atom::Sym((*sym).into()));
                unit = None;
                continue;
            }
            match c {
                '/' => {
                    self.i += 1;
                    let num = match unit {
                        Some(u) if u <= out.len() => unparen(out.split_off(u)),
                        _ => Row::new(),
                    };
                    let den = self.operand_with_scripts();
                    unit = Some(out.len());
                    out.push(Atom::Frac(num, den));
                }
                '^' | '_' => {
                    self.i += 1;
                    let arg = self.operand();
                    attach_script(&mut out, c == '^', arg);
                }
                '\'' => {
                    self.i += 1;
                    attach_script(&mut out, true, vec![Atom::Sym("′".into())]);
                }
                '~' => {
                    self.i += 1;
                    out.push(Atom::Space(0.33));
                    unit = None;
                }
                c if SUP.iter().any(|s| s.0 == c) || SUB.iter().any(|s| s.0 == c) => {
                    let up = SUP.iter().any(|s| s.0 == c);
                    let table = if up { SUP } else { SUB };
                    let mut r = Row::new();
                    while let Some(m) = self.peek().and_then(|c| table.iter().find(|s| s.0 == c)) {
                        r.push(Atom::Sym(m.1.to_string()));
                        self.i += 1;
                    }
                    attach_script(&mut out, up, r);
                }
                _ => {
                    unit = self.primary(&mut out);
                    // « sin x / x » : la fonction fait partie du morceau.
                    if let Some(u) = unit {
                        if u > 0 && matches!(out[u - 1], Atom::Func(_)) {
                            unit = Some(u - 1);
                        }
                    }
                }
            }
        }
        out
    }

    /// Un morceau, puis ses exposants et indices (dénominateur d'une fraction).
    fn operand_with_scripts(&mut self) -> Row {
        let mut r = self.operand();
        loop {
            match self.peek() {
                Some(c @ ('^' | '_')) => {
                    self.i += 1;
                    let a = self.operand();
                    attach_script(&mut r, c == '^', a);
                }
                Some('\'') => {
                    self.i += 1;
                    attach_script(&mut r, true, vec![Atom::Sym("′".into())]);
                }
                Some(c) if SUP.iter().any(|s| s.0 == c) => {
                    let mut s = Row::new();
                    while let Some(m) = self.peek().and_then(|c| SUP.iter().find(|s| s.0 == c)) {
                        s.push(Atom::Sym(m.1.to_string()));
                        self.i += 1;
                    }
                    attach_script(&mut r, true, s);
                }
                _ => break,
            }
        }
        r
    }

    /// Un seul morceau : `(…)` (parenthèses effacées), `{…}`, un nombre, une lettre, un mot.
    fn operand(&mut self) -> Row {
        self.skip_ws();
        let Some(c) = self.peek() else {
            return Row::new();
        };
        match c {
            '(' | '{' => {
                self.i += 1;
                let close = if c == '(' { ')' } else { '}' };
                let r = self.row(Stop::Char(close));
                self.eat(close);
                r
            }
            '-' | '+' => {
                self.i += 1;
                let mut r = vec![Atom::Sym(if c == '-' { "−" } else { "+" }.into())];
                r.extend(self.operand());
                r
            }
            c if c.is_alphabetic() => {
                let run = self.run_len();
                let w: String = self.s[self.i..self.i + run].iter().collect();
                let mut r = Row::new();
                if is_keyword(&w) && func_prefix(&w).is_none() {
                    self.primary(&mut r);
                } else {
                    self.i += 1;
                    r.push(Atom::Sym(c.to_string()));
                }
                r
            }
            _ => {
                let mut r = Row::new();
                self.primary(&mut r);
                r
            }
        }
    }

    fn run_len(&self) -> usize {
        self.s[self.i..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count()
    }

    /// Lit un élément et l'ajoute ; rend le début du dernier morceau (pour `/`).
    fn primary(&mut self, out: &mut Row) -> Option<usize> {
        let c = self.peek()?;
        let start = out.len();
        if c.is_ascii_digit() {
            while let Some(d) = self.peek() {
                let decimal = matches!(d, ',' | '.')
                    && self.at(1).is_some_and(|n| n.is_ascii_digit())
                    && self.i > 0
                    && self.s[self.i - 1].is_ascii_digit();
                if d.is_ascii_digit() || decimal {
                    out.push(Atom::Sym(d.to_string()));
                    self.i += 1;
                } else {
                    break;
                }
            }
            return Some(start);
        }
        match c {
            '`' => {
                self.i += 1;
                let e = self.peek()?;
                self.i += 1;
                out.push(Atom::Sym(e.to_string()));
                Some(start)
            }
            '"' => {
                self.i += 1;
                let mut t = String::new();
                while let Some(x) = self.peek() {
                    self.i += 1;
                    if x == '"' {
                        break;
                    }
                    t.push(x);
                }
                out.push(Atom::Text(t));
                Some(start)
            }
            '(' | '[' => {
                self.i += 1;
                let close = if c == '(' { ')' } else { ']' };
                let body = self.row(Stop::Char(close));
                let r = if self.eat(close) {
                    close.to_string()
                } else {
                    String::new()
                };
                out.push(Atom::Delim {
                    l: c.to_string(),
                    r,
                    body,
                });
                Some(start)
            }
            '{' => {
                self.i += 1;
                let body = self.row(Stop::Char('}'));
                self.eat('}');
                out.extend(body);
                Some(start)
            }
            '√' => {
                self.i += 1;
                let body = self.operand();
                out.push(Atom::Root(Row::new(), body));
                Some(start)
            }
            c if c.is_alphabetic() => {
                let run = self.run_len();
                let w: String = self.s[self.i..self.i + run].iter().collect();
                self.i += run;
                self.word(&w, out)
            }
            c => {
                self.i += 1;
                if let Some((_, op)) = BIG_OPS
                    .iter()
                    .find(|(_, s)| s.chars().count() == 1 && s.starts_with(c))
                {
                    out.push(Atom::BigOp {
                        op: (*op).into(),
                        sub: Row::new(),
                        sup: Row::new(),
                    });
                    return None;
                }
                out.push(Atom::Sym(c.to_string()));
                unit_char(c).then_some(start)
            }
        }
    }

    fn word(&mut self, w: &str, out: &mut Row) -> Option<usize> {
        let start = out.len();
        if self.peek() == Some('(') && is_construct(w) {
            self.i += 1;
            return self.construct(w, out);
        }
        if let Some(s) = word_symbol(w) {
            out.push(Atom::Sym(s.into()));
            return Some(start);
        }
        if let Some(op) = word_bigop(w) {
            out.push(Atom::BigOp {
                op: op.into(),
                sub: Row::new(),
                sup: Row::new(),
            });
            return None;
        }
        if FUNCS.contains(&w) {
            out.push(Atom::Func(w.into()));
            return None;
        }
        if let Some(f) = func_prefix(w) {
            out.push(Atom::Func(f.into()));
            let rest = &w[f.len()..];
            return self.word_plain(rest, out);
        }
        self.word_plain(w, out)
    }

    /// Le reste d'un mot coupé : symboles nommés, sinon des lettres.
    fn word_plain(&mut self, w: &str, out: &mut Row) -> Option<usize> {
        if let Some(s) = word_symbol(w) {
            out.push(Atom::Sym(s.into()));
            return Some(out.len() - 1);
        }
        for ch in w.chars() {
            out.push(Atom::Sym(ch.to_string()));
        }
        (!w.is_empty()).then(|| out.len() - 1)
    }

    /// Texte brut jusqu'à `;`/`,` (si `seps`) ou `)` au même niveau de parenthèses.
    fn raw(&mut self, seps: bool) -> String {
        let mut depth = 0;
        let mut t = String::new();
        while let Some(c) = self.peek() {
            if depth == 0 && (c == ')' || seps && (c == ';' || c == ',')) {
                break;
            }
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            t.push(c);
            self.i += 1;
        }
        t.trim().to_string()
    }

    /// Passe le séparateur d'arguments ; `false` à la parenthèse fermante (consommée).
    fn next_arg(&mut self) -> bool {
        self.skip_ws();
        if self.eat(';') || self.eat(',') {
            return true;
        }
        self.eat(')');
        false
    }

    fn args(&mut self) -> Vec<Row> {
        let mut v = Vec::new();
        loop {
            v.push(self.row(Stop::Args));
            if !self.next_arg() {
                break;
            }
        }
        v
    }

    /// Le corps d'un mot à un seul argument : virgules et points-virgules y restent du texte.
    fn body(&mut self) -> Row {
        let r = self.row(Stop::Char(')'));
        self.eat(')');
        r
    }

    fn construct(&mut self, w: &str, out: &mut Row) -> Option<usize> {
        let start = out.len();
        if let Some((_, kind)) = ACCENTS.iter().find(|a| a.0 == w) {
            let body = self.body();
            out.push(Atom::Accent { kind: *kind, body });
            return Some(start);
        }
        if let Some((_, l, r)) = DELIMS.iter().find(|a| a.0 == w) {
            let body = self.body();
            out.push(Atom::Delim {
                l: (*l).into(),
                r: (*r).into(),
                body,
            });
            return Some(start);
        }
        if let Some(rgb) = color_named(w) {
            let body = self.body();
            out.push(Atom::Color { rgb, body });
            return Some(start);
        }
        if let Some((_, kind)) = MATRICES.iter().find(|a| a.0 == w) {
            let mut rows: Vec<Vec<Row>> = vec![Vec::new()];
            loop {
                let cell = self.row(Stop::Args);
                rows.last_mut().unwrap().push(cell);
                self.skip_ws();
                if self.eat(',') {
                    continue;
                }
                if self.eat(';') {
                    rows.push(Vec::new());
                    continue;
                }
                self.eat(')');
                break;
            }
            let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
            for r in &mut rows {
                r.resize(cols, Row::new());
            }
            out.push(Atom::Matrix { kind: *kind, rows });
            return Some(start);
        }
        if let Some(op) = word_bigop(w) {
            let mut a = self.args().into_iter();
            if op == "lim" {
                let sub = a.next().unwrap_or_default();
                out.push(Atom::BigOp {
                    op: op.into(),
                    sub,
                    sup: Row::new(),
                });
            } else {
                let sub = a.next().unwrap_or_default();
                let sup = a.next().unwrap_or_default();
                out.push(Atom::BigOp {
                    op: op.into(),
                    sub,
                    sup,
                });
            }
            for (k, rest) in a.enumerate() {
                if k > 0 {
                    out.push(Atom::Sym(",".into()));
                }
                out.extend(rest);
            }
            return None;
        }
        match w {
            "racine" | "sqrt" => {
                let mut a = self.args();
                let body = a.pop().unwrap_or_default();
                let idx = a.pop().unwrap_or_default();
                out.push(Atom::Root(idx, body));
            }
            "frac" => {
                let mut a = self.args().into_iter();
                let n = a.next().unwrap_or_default();
                let d = a.next().unwrap_or_default();
                out.push(Atom::Frac(n, d));
            }
            "binom" => {
                let mut a = self.args().into_iter();
                let n = a.next().unwrap_or_default();
                let k = a.next().unwrap_or_default();
                out.push(Atom::Matrix {
                    kind: MatKind::Paren,
                    rows: vec![vec![n], vec![k]],
                });
            }
            "chimie" | "ce" => {
                let t = self.raw(false);
                self.eat(')');
                out.extend(chem(&t));
            }
            "op" => {
                let t = self.raw(false);
                self.eat(')');
                out.push(Atom::Func(t));
                return None;
            }
            "texte" | "text" => {
                let t = self.raw(false);
                self.eat(')');
                out.push(Atom::Text(t.trim_matches('"').to_string()));
            }
            "espace" => {
                let t = self.raw(false);
                self.eat(')');
                out.push(Atom::Space(t.replace(',', ".").parse().unwrap_or(1.0)));
                return None;
            }
            "couleur" | "color" => {
                let name = self.raw(true);
                let rgb = color_named(&name)
                    .or_else(|| u32::from_str_radix(name.trim_start_matches('#'), 16).ok())
                    .unwrap_or(0x1A1512);
                self.skip_ws();
                let body = if self.eat(';') || self.eat(',') {
                    self.body()
                } else {
                    self.eat(')');
                    Row::new()
                };
                out.push(Atom::Color { rgb, body });
            }
            "fleche" => {
                let k = self.raw(true);
                let kind = match k.as_str() {
                    "->" | "" => "→",
                    "<-" => "←",
                    "<->" => "↔",
                    "=>" => "⇒",
                    "<=>" => "⇔",
                    "eq" => "⇌",
                    other => other,
                }
                .to_string();
                let mut over = Row::new();
                let mut under = Row::new();
                if self.next_arg() {
                    over = self.row(Stop::Args);
                    if self.next_arg() {
                        under = self.row(Stop::Args);
                        while self.next_arg() {
                            let _ = self.row(Stop::Args);
                        }
                    }
                }
                out.push(Atom::Arrow { kind, over, under });
            }
            "entre" => {
                let l = self.raw(true);
                self.skip_ws();
                let _ = self.eat(';') || self.eat(',');
                let r = self.raw(true);
                self.skip_ws();
                let body = if self.eat(';') || self.eat(',') {
                    self.body()
                } else {
                    self.eat(')');
                    Row::new()
                };
                let d = |s: String| if s == "." { String::new() } else { s };
                out.push(Atom::Delim {
                    l: d(l),
                    r: d(r),
                    body,
                });
            }
            _ => {}
        }
        Some(start)
    }
}

/// `(a+b)/c` : les parenthèses d'un morceau mis en fraction s'effacent.
fn unparen(mut r: Row) -> Row {
    if r.len() == 1 {
        if let Atom::Delim { l, r: rr, .. } = &r[0] {
            if l == "(" && rr == ")" {
                if let Some(Atom::Delim { body, .. }) = r.pop() {
                    return body;
                }
            }
        }
    }
    r
}

// ───────────── Écriture ─────────────

/// Écrit une formule en écriture Workyt (ce qui part dans le fichier).
pub fn to_wk(row: &[Atom]) -> String {
    if let Some(src) = chem_source(row) {
        return format!("chimie({src})");
    }
    let row = pair_parens(row.to_vec());
    let mut w = W {
        s: String::new(),
        compact: false,
    };
    w.row(&row, false);
    w.s.trim().to_string()
}

struct W {
    s: String,
    /// Sans espaces autour des signes (bornes, exposants).
    compact: bool,
}

fn is_op_char(c: char) -> bool {
    "-<>=!~+.*".contains(c)
}

impl W {
    /// Ajoute un morceau en évitant qu'il se colle au précédent (« pi » ≠ « p i », « 2 3 » ≠ « 23 »).
    fn push(&mut self, piece: &str) {
        let Some(first) = piece.chars().next() else {
            return;
        };
        if let Some(last) = self.s.chars().last() {
            let both_alpha = last.is_alphabetic() && first.is_alphabetic();
            let both_digit = last.is_ascii_digit() && first.is_ascii_digit();
            let ops = is_op_char(last) && is_op_char(first) && {
                let pair: String = [last, first].iter().collect();
                OPS.iter().any(|(t, _)| t.len() > 1 && t.starts_with(&pair)) || pair == ".."
            };
            // « somme (x) » : sinon la parenthèse deviendrait les arguments du mot.
            let call = first == '(' && {
                let tail: String = self
                    .s
                    .chars()
                    .rev()
                    .take_while(|c| c.is_alphabetic())
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                !tail.is_empty() && is_construct(&tail)
            };
            if both_alpha || both_digit || ops || call {
                self.s.push(' ');
            }
        }
        self.s.push_str(piece);
    }

    fn row(&mut self, row: &[Atom], args: bool) {
        let mut i = 0;
        while i < row.len() {
            // Lettres d'affilée : « ab » si on les relit pareil, sinon « p i ».
            if let Some(run) = letter_run(&row[i..]) {
                let n = run.chars().count();
                if n > 1 && !is_keyword(&run) {
                    self.push(&run);
                } else {
                    for ch in run.chars() {
                        self.push(&ch.to_string());
                        if n > 1 {
                            self.s.push(' ');
                        }
                    }
                    if n > 1 {
                        self.s.pop();
                    }
                }
                i += n;
                continue;
            }
            let next_is_scripts = matches!(row.get(i + 1), Some(Atom::Scripts { .. }));
            if let Atom::Frac(..) = &row[i] {
                if next_is_scripts {
                    // (a/b)² : on groupe sans parenthèses visibles.
                    self.push("{");
                    self.atom(&row[i], args);
                    self.s.push('}');
                    i += 1;
                    continue;
                }
            }
            self.atom(&row[i], args);
            i += 1;
        }
    }

    fn atom(&mut self, a: &Atom, args: bool) {
        match a {
            Atom::Sym(x) => self.sym(x, args),
            Atom::Text(t) => self.push(&format!("\"{}\"", t.replace('"', "″"))),
            Atom::Func(f) => {
                if FUNCS.contains(&f.as_str()) && word_symbol(f).is_none() {
                    self.push(f);
                } else {
                    self.push(&format!("op({f})"));
                }
            }
            Atom::Frac(n, d) => {
                let n = self.operand(n, true);
                let d = self.operand(d, true);
                self.push(&format!("{n}/{d}"));
            }
            Atom::Root(idx, body) => {
                let b = sub(body, false);
                if idx.is_empty() {
                    self.push(&format!("racine({b})"));
                } else {
                    self.push(&format!("racine({}; {b})", sub(idx, true)));
                }
            }
            Atom::Scripts { sup, sub: lo } => {
                if let Some(b) = lo {
                    let o = self.operand(b, false);
                    self.s.push('_');
                    self.s.push_str(&o);
                }
                if let Some(p) = sup {
                    match p.as_slice() {
                        [Atom::Sym(x)] if x == "′" => self.s.push('\''),
                        [Atom::Sym(x)] if x == "2" => self.s.push('²'),
                        [Atom::Sym(x)] if x == "3" => self.s.push('³'),
                        _ => {
                            let o = self.operand(p, false);
                            self.s.push('^');
                            self.s.push_str(&o);
                        }
                    }
                }
            }
            Atom::BigOp { op, sub: lo, sup } => {
                self.push(bigop_word(op));
                if !lo.is_empty() {
                    let o = self.operand(lo, false);
                    self.s.push('_');
                    self.s.push_str(&o);
                }
                if !sup.is_empty() {
                    let o = self.operand(sup, false);
                    self.s.push('^');
                    self.s.push_str(&o);
                }
            }
            Atom::Accent { kind, body } => {
                let name = ACCENTS
                    .iter()
                    .find(|a| a.1 == *kind)
                    .map(|a| a.0)
                    .unwrap_or("vec");
                self.push(&format!("{name}({})", sub(body, false)));
            }
            Atom::Delim { l, r, body } => {
                let b = sub(body, false);
                match (l.as_str(), r.as_str()) {
                    ("(", ")") => self.push(&format!("({b})")),
                    ("[", "]") => self.push(&format!("[{b}]")),
                    _ => match DELIMS.iter().find(|d| d.1 == l && d.2 == r) {
                        Some((name, ..)) => self.push(&format!("{name}({b})")),
                        None => {
                            let d = |s: &str| {
                                if s.is_empty() {
                                    ".".to_string()
                                } else {
                                    s.to_string()
                                }
                            };
                            self.push(&format!("entre({}; {}; {b})", d(l), d(r)));
                        }
                    },
                }
            }
            Atom::Matrix { kind, rows } => {
                if *kind == MatKind::Paren && rows.len() == 2 && rows.iter().all(|r| r.len() == 1) {
                    self.push(&format!(
                        "binom({}; {})",
                        sub(&rows[0][0], true),
                        sub(&rows[1][0], true)
                    ));
                    return;
                }
                let name = MATRICES
                    .iter()
                    .find(|m| m.1 == *kind)
                    .map(|m| m.0)
                    .unwrap_or("mat");
                let body = rows
                    .iter()
                    .map(|r| {
                        r.iter()
                            .map(|c| sub(c, true))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                self.push(&format!("{name}({body})"));
            }
            Atom::Arrow { kind, over, under } => {
                let mut t = format!("fleche({kind}; {}", sub(over, true));
                if !under.is_empty() {
                    t.push_str(&format!("; {}", sub(under, true)));
                }
                t.push(')');
                self.push(&t);
            }
            Atom::Space(w) => {
                if (*w - 0.33).abs() < 0.01 {
                    self.s.push('~');
                } else {
                    let v = format!("{w:.2}");
                    let v = v.trim_end_matches('0').trim_end_matches('.');
                    self.push(&format!("espace({v})"));
                }
            }
            Atom::Color { rgb, body } => {
                let b = sub(body, false);
                match COLORS.iter().find(|c| c.1 == *rgb) {
                    Some((name, _)) => self.push(&format!("{name}({b})")),
                    None => self.push(&format!("couleur(#{rgb:06X}; {b})")),
                }
            }
        }
    }

    fn sym(&mut self, x: &str, args: bool) {
        let ascii = match x {
            "−" => Some("-"),
            "×" => Some("*"),
            "≤" => Some("<="),
            "≥" => Some(">="),
            "≠" => Some("!="),
            "≈" => Some("~="),
            "→" => Some("->"),
            "⇒" => Some("=>"),
            "⇔" => Some("<=>"),
            "↔" => Some("<->"),
            "±" => Some("+-"),
            "…" => Some("..."),
            "\\" => Some("∖"),
            _ => None,
        };
        // Relations et opérations entre deux termes : espacées, pour se relire facilement.
        let relation = matches!(
            x,
            "=" | "≤"
                | "≥"
                | "≠"
                | "≈"
                | "→"
                | "⇒"
                | "⇔"
                | "↔"
                | "<"
                | ">"
                | "∈"
                | "∉"
                | "⊂"
                | "≡"
        );
        let binary = matches!(x, "+" | "−" | "±" | "×")
            && self.s.trim_end().chars().last().is_some_and(|c| {
                c.is_alphanumeric() || matches!(c, ')' | ']' | '"' | '²' | '³' | '\'' | '∞')
            });
        if (relation || binary) && !self.compact {
            let t = ascii.unwrap_or(x);
            let t = if SUP.iter().any(|s| t.starts_with(s.0)) {
                format!("`{t}")
            } else {
                t.to_string()
            };
            if !self.s.is_empty() && !self.s.ends_with(' ') {
                self.s.push(' ');
            }
            self.s.push_str(&t);
            self.s.push(' ');
            return;
        }
        if let Some(a) = ascii {
            self.push(a);
            return;
        }
        let mut t = String::new();
        for c in x.chars() {
            let special = matches!(
                c,
                '(' | ')' | '[' | ']' | '{' | '}' | '"' | '`' | '~' | '^' | '_' | '/' | '\'' | ' '
            ) || (args && matches!(c, ',' | ';'))
                || SUP.iter().any(|s| s.0 == c)
                || SUB.iter().any(|s| s.0 == c)
                || OPS.iter().any(|(o, _)| o.len() == 1 && o.starts_with(c));
            if special {
                t.push('`');
            }
            t.push(c);
        }
        self.push(&t);
    }

    /// Un morceau après `^`, `_` ou autour de `/` : tel quel s'il est simple, sinon entre parenthèses.
    fn operand(&mut self, r: &[Atom], frac: bool) -> String {
        let mut w = W {
            s: String::new(),
            compact: !frac,
        };
        w.row(&pair_parens(r.to_vec()), false);
        if simple_operand(r, frac) {
            w.s
        } else {
            format!("({})", w.s)
        }
    }
}

fn sub(r: &[Atom], args: bool) -> String {
    let mut w = W {
        s: String::new(),
        compact: false,
    };
    w.row(&pair_parens(r.to_vec()), args);
    w.s
}

/// Un nombre, une lettre, un symbole… (avec ses exposants pour une fraction).
fn simple_operand(r: &[Atom], frac: bool) -> bool {
    let unit = |a: &Atom| match a {
        Atom::Sym(s) => {
            s.chars().count() == 1 && s.chars().all(unit_char) && !matches!(s.as_str(), "−" | "′")
        }
        Atom::Text(_)
        | Atom::Root(..)
        | Atom::Accent { .. }
        | Atom::Color { .. }
        | Atom::Matrix { .. } => frac,
        Atom::Delim { l, .. } => frac && l != "(",
        _ => false,
    };
    let digits = !r.is_empty()
        && r.iter()
            .all(|a| matches!(a, Atom::Sym(s) if s.chars().all(|c| c.is_ascii_digit())));
    if digits {
        return true;
    }
    match r {
        [a] => unit(a),
        [a, Atom::Scripts { .. }] if frac => unit(a),
        _ => false,
    }
}

/// Suite de lettres seules (Sym d'une lettre) en tête de `row`.
fn letter_run(row: &[Atom]) -> Option<String> {
    let mut s = String::new();
    for a in row {
        match a {
            Atom::Sym(x)
                if x.chars().count() == 1
                    && x.chars().all(char::is_alphabetic)
                    && word_symbol(x).is_none() =>
            {
                s.push_str(x)
            }
            _ => break,
        }
    }
    (!s.is_empty()).then_some(s)
}

/// Les « ( » et « ) » simples (venues du LaTeX) deviennent des parenthèses Workyt.
fn pair_parens(row: Row) -> Row {
    let mut out: Row = Vec::with_capacity(row.len());
    let mut opens: Vec<(usize, &'static str, &'static str)> = Vec::new();
    for a in row {
        match &a {
            Atom::Sym(s) if s == "(" || s == "[" => {
                let (l, r) = if s == "(" { ("(", ")") } else { ("[", "]") };
                opens.push((out.len(), l, r));
                out.push(a);
            }
            Atom::Sym(s) if (s == ")" || s == "]") && opens.last().is_some_and(|o| o.2 == s) => {
                let (at, l, r) = opens.pop().unwrap();
                let body: Row = out.drain(at + 1..).collect();
                out.pop();
                out.push(Atom::Delim {
                    l: l.into(),
                    r: r.into(),
                    body,
                });
            }
            _ => out.push(a),
        }
    }
    out
}

/// Une équation chimique entière s'écrit `chimie(…)` si on la relit à l'identique.
fn chem_source(row: &[Atom]) -> Option<String> {
    if !row
        .iter()
        .any(|a| matches!(a, Atom::Text(t) if t.starts_with(|c: char| c.is_ascii_uppercase())))
    {
        return None;
    }
    let mut s = String::new();
    for a in row {
        match a {
            Atom::Text(t) => s.push_str(t),
            Atom::Sym(x) if x.chars().all(|c| c.is_ascii_digit() || c == '.') => s.push_str(x),
            Atom::Sym(x) => match x.as_str() {
                "+" => s.push_str(" + "),
                "=" => s.push_str(" = "),
                "→" => s.push_str(" -> "),
                "←" => s.push_str(" <- "),
                "↔" => s.push_str(" <-> "),
                "⇌" => s.push_str(" <=> "),
                "e" => s.push_str(" e"),
                _ => return None,
            },
            Atom::Scripts { sup, sub } => {
                if let Some(b) = sub {
                    match b.as_slice() {
                        [Atom::Sym(d)] if d.chars().all(|c| c.is_ascii_digit()) => s.push_str(d),
                        [Atom::Sym(d)] => s.push_str(&format!("_{{{d}}}")),
                        _ => return None,
                    }
                }
                if let Some(p) = sup {
                    match p.as_slice() {
                        [Atom::Sym(d)] => s.push_str(&format!("^{{{}}}", d.replace('−', "-"))),
                        _ => return None,
                    }
                }
            }
            Atom::Arrow { kind, over, under } if under.is_empty() => {
                let k = match kind.as_str() {
                    "→" => "->",
                    "←" => "<-",
                    "↔" => "<->",
                    "⇌" => "<=>",
                    _ => return None,
                };
                let t = match over.as_slice() {
                    [Atom::Text(t)] => t.clone(),
                    _ => return None,
                };
                s.push_str(&format!(" {k}[{t}] "));
            }
            _ => return None,
        }
    }
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    (chem(&s) == row).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Écriture Workyt → arbre → écriture Workyt.
    fn rt(src: &str) -> String {
        to_wk(&parse(src))
    }

    #[test]
    fn reads_like_it_is_written() {
        assert_eq!(rt("Δ = b² - 4ac"), "Δ = b² - 4ac");
        assert_eq!(
            to_latex(&parse("x = (-b +- racine(Δ))/(2a)")),
            "x=\\frac{-b\\pm\\sqrt{\\Delta}}{2a}"
        );
        assert_eq!(to_latex(&parse("1/2")), "\\frac{1}{2}");
        assert_eq!(to_latex(&parse("x^(n+1)")), "x^{n+1}");
        assert_eq!(to_latex(&parse("u_n")), "u_{n}");
        assert_eq!(to_latex(&parse("pi r²")), "\\pi r^{2}");
        assert_eq!(to_latex(&parse("a <= b")), "a\\leq b");
        assert_eq!(to_latex(&parse("3,14")), "3,14");
        assert_eq!(to_latex(&parse("sin x")), "\\sin x");
        assert_eq!(to_latex(&parse("vec(AB)")), "\\overrightarrow{AB}");
        assert_eq!(to_latex(&parse("racine(3; x)")), "\\sqrt[3]{x}");
        assert_eq!(to_latex(&parse("x ∈ RR")), "x\\in\\mathbb{R}");
    }

    #[test]
    fn big_operators_and_structures() {
        assert_eq!(
            to_latex(&parse("somme(k=1; n; k²)")),
            "\\sum_{k=1}^{n}k^{2}"
        );
        assert_eq!(
            to_latex(&parse("lim(x->0; sin x / x)")),
            "\\lim_{x\\rightarrow0}\\frac{\\sin x}{x}"
        );
        assert_eq!(
            to_latex(&parse("mat(1, 2; 3, 4)")),
            "\\begin{matrix}1 & 2 \\\\ 3 & 4\\end{matrix}"
        );
        assert_eq!(to_latex(&parse("abs(x)")), "\\left| x \\right|");
        assert!(matches!(
            parse("rouge(x²)").as_slice(),
            [Atom::Color { rgb: 0xE5484D, .. }]
        ));
        assert!(matches!(
            parse("couleur(#123456; x)").as_slice(),
            [Atom::Color { rgb: 0x123456, .. }]
        ));
        assert_eq!(plain(&parse("chimie(2H2 + O2 -> 2H2O)")), "2H₂+O₂→2H₂O");
    }

    #[test]
    fn latex_still_opens() {
        assert!(looks_like_latex("\\frac{1}{2}"));
        assert!(!looks_like_latex("1/2"));
        assert!(!looks_like_latex("\"a\\b\""));
        assert_eq!(
            to_wk(&super::super::parse("\\frac{-b\\pm\\sqrt{\\Delta}}{2a}")),
            "(-b +- racine(Δ))/(2a)"
        );
        assert_eq!(
            to_wk(&super::super::parse("\\sum_{k=1}^{n} k^2")),
            "somme_(k=1)^n k²"
        );
        assert_eq!(to_wk(&super::super::parse("\\ce{H2O}")), "chimie(H2O)");
        assert_eq!(
            to_wk(&super::super::parse("\\textcolor{red}{x}")),
            "rouge(x)"
        );
    }

    /// Ce qu'on écrit se relit à l'identique : l'arbre ne change plus après un aller-retour.
    #[test]
    fn stable_roundtrip() {
        let latex = [
            "\\frac{a}{b}",
            "x^2+y^2=z^2",
            "\\sqrt[3]{x}",
            "\\alpha x",
            "\\sum_{i=1}^{n} i",
            "\\vec{F}=m\\vec{a}",
            "\\left( \\frac{1}{2} \\right)",
            "\\mathbb{R}",
            "a-b",
            "\\int_{0}^{1} x\\,dx",
            "\\begin{pmatrix}1 & 0 \\\\ 0 & 1\\end{pmatrix}",
            "\\begin{cases}x+y=1 \\\\ x-y=0\\end{cases}",
            "\\lim_{x \\to 0} \\frac{\\sin x}{x}",
            "\\binom{n}{k}",
            "f(x)=3x^{2}-\\frac{1}{x}",
            "\\left(\\frac{a}{b}\\right)^{2}",
            "\\frac{a}{b}^{2}",
            "e^{-x}",
            "\\pi i",
            "p i",
            "\\ln x",
            "l n",
            "x_{1}^{2}",
            "f'(x)",
            "]0;1[",
            "[0;1]",
            "\\overline{z}",
            "\\left|x\\right|",
            "\\xrightarrow[\\Delta]{chaleur}",
            "\\ce{Cu^2+ + 2e- -> Cu(s)}",
            "1{,}5",
            "a \\times b",
            "x \\leq -1",
            "a \\Rightarrow b",
            "\\infty",
            "\\text{km/h}",
            "\\textcolor[HTML]{123456}{x+1}",
            "2\\frac{3}{4}",
            "\\frac{1}{2}x",
            "x\\frac{1}{2}",
            "\\sum f(x)",
            "a/b",
            "\\{x\\}",
            "\\ldots",
        ];
        for src in latex {
            let tree = super::super::parse(src);
            let once = to_wk(&tree);
            let again = to_wk(&parse(&once));
            assert_eq!(again, once, "{src} → {once}");
            // Hors parenthèses simples rendues « vraies », l'arbre est le même.
            if !src.contains('(') && !src.contains('[') && !src.contains(']') {
                assert_eq!(parse(&once), tree, "{src} → {once}");
            }
        }
    }

    #[test]
    fn tolerant() {
        for src in [
            "(", ")", "racine(", "1/", "/", "^", "x_", "mat(1,", "couleur(", "\"abc", "`",
            "somme(", "))((", "entre(", "fleche(",
        ] {
            let _ = to_wk(&parse(src));
        }
    }
}
