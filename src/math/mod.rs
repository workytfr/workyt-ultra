//! Formules : maths, physique, chimie.
//!
//! Une formule est un arbre (`Row` = suite d'`Atom`) qu'on compose à la souris ou au
//! clavier. Elle est enregistrée en LaTeX, le format que la communauté connaît : on peut
//! coller du LaTeX, et en ressortir. Le moteur de mise en page (`layout`) dessine la même
//! formule à l'écran et dans le PDF.

pub mod layout;
pub mod palette;
pub mod wk;

pub use wk::to_wk;

pub type Row = Vec<Atom>;

#[derive(Clone, Debug, PartialEq)]
pub enum Atom {
    /// Un symbole : lettre (en italique), chiffre, opérateur, lettre grecque…
    Sym(String),
    /// Texte droit : unités, mots, symboles chimiques.
    Text(String),
    /// Nom de fonction droit : sin, ln, exp…
    Func(String),
    Frac(Row, Row),
    /// Racine : indice (vide = racine carrée), radicande.
    Root(Row, Row),
    /// Exposant et indice, accrochés à l'atome qui précède.
    Scripts {
        sup: Option<Row>,
        sub: Option<Row>,
    },
    /// Grand opérateur avec bornes : ∑ ∏ ∫ lim…
    BigOp {
        op: String,
        sub: Row,
        sup: Row,
    },
    Accent {
        kind: Accent,
        body: Row,
    },
    /// Délimiteurs qui s'adaptent à la hauteur du contenu.
    Delim {
        l: String,
        r: String,
        body: Row,
    },
    Matrix {
        kind: MatKind,
        rows: Vec<Vec<Row>>,
    },
    /// Flèche extensible avec texte dessus/dessous (réactions chimiques).
    Arrow {
        kind: String,
        over: Row,
        under: Row,
    },
    /// Espace en em.
    Space(f32),
    /// Morceau coloré (0xRRGGBB).
    Color {
        rgb: u32,
        body: Row,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    Vec,
    Bar,
    Hat,
    Dot,
    DDot,
    Tilde,
    Underline,
    Boxed,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatKind {
    Plain,
    Paren,
    Bracket,
    Brace,
    Vbar,
    DVbar,
    Cases,
    Aligned,
}

impl MatKind {
    fn env(self) -> &'static str {
        match self {
            MatKind::Plain => "matrix",
            MatKind::Paren => "pmatrix",
            MatKind::Bracket => "bmatrix",
            MatKind::Brace => "Bmatrix",
            MatKind::Vbar => "vmatrix",
            MatKind::DVbar => "Vmatrix",
            MatKind::Cases => "cases",
            MatKind::Aligned => "aligned",
        }
    }
    fn from_env(s: &str) -> Option<Self> {
        Some(match s {
            "matrix" | "array" | "smallmatrix" => MatKind::Plain,
            "pmatrix" => MatKind::Paren,
            "bmatrix" => MatKind::Bracket,
            "Bmatrix" => MatKind::Brace,
            "vmatrix" => MatKind::Vbar,
            "Vmatrix" => MatKind::DVbar,
            "cases" | "dcases" => MatKind::Cases,
            "aligned" | "align" | "align*" | "gathered" | "split" | "eqnarray" => MatKind::Aligned,
            _ => return None,
        })
    }
    pub fn delims(self) -> (&'static str, &'static str) {
        match self {
            MatKind::Plain | MatKind::Aligned => ("", ""),
            MatKind::Paren => ("(", ")"),
            MatKind::Bracket => ("[", "]"),
            MatKind::Brace => ("{", "}"),
            MatKind::Vbar => ("|", "|"),
            MatKind::DVbar => ("‖", "‖"),
            MatKind::Cases => ("{", ""),
        }
    }
}

impl Atom {
    /// Nombre d'emplacements (cases à remplir) de l'atome.
    pub fn slot_count(&self) -> usize {
        match self {
            Atom::Frac(..)
            | Atom::Root(..)
            | Atom::Scripts { .. }
            | Atom::BigOp { .. }
            | Atom::Arrow { .. } => 2,
            Atom::Accent { .. } | Atom::Delim { .. } | Atom::Color { .. } => 1,
            Atom::Matrix { rows, .. } => rows.len() * rows.first().map_or(0, |r| r.len()),
            _ => 0,
        }
    }

    pub fn slot(&self, i: usize) -> Option<&Row> {
        match self {
            Atom::Frac(a, b) => [a, b].get(i).copied(),
            Atom::Root(idx, body) => [idx, body].get(i).copied(),
            Atom::Scripts { sup, sub } => match i {
                0 => sup.as_ref(),
                1 => sub.as_ref(),
                _ => None,
            },
            Atom::BigOp { sub, sup, .. } => [sup, sub].get(i).copied(),
            Atom::Arrow { over, under, .. } => [over, under].get(i).copied(),
            Atom::Accent { body, .. } | Atom::Delim { body, .. } | Atom::Color { body, .. } => {
                (i == 0).then_some(body)
            }
            Atom::Matrix { rows, .. } => {
                let cols = rows.first().map_or(1, |r| r.len().max(1));
                rows.get(i / cols).and_then(|r| r.get(i % cols))
            }
            _ => None,
        }
    }

    pub fn slot_mut(&mut self, i: usize) -> Option<&mut Row> {
        match self {
            Atom::Frac(a, b) => match i {
                0 => Some(a),
                1 => Some(b),
                _ => None,
            },
            Atom::Root(idx, body) => match i {
                0 => Some(idx),
                1 => Some(body),
                _ => None,
            },
            Atom::Scripts { sup, sub } => match i {
                0 => sup.as_mut(),
                1 => sub.as_mut(),
                _ => None,
            },
            Atom::BigOp { sub, sup, .. } => match i {
                0 => Some(sup),
                1 => Some(sub),
                _ => None,
            },
            Atom::Arrow { over, under, .. } => match i {
                0 => Some(over),
                1 => Some(under),
                _ => None,
            },
            Atom::Accent { body, .. } | Atom::Delim { body, .. } | Atom::Color { body, .. } => {
                (i == 0).then_some(body)
            }
            Atom::Matrix { rows, .. } => {
                let cols = rows.first().map_or(1, |r| r.len().max(1));
                rows.get_mut(i / cols).and_then(|r| r.get_mut(i % cols))
            }
            _ => None,
        }
    }

    /// Emplacements présents, dans l'ordre de lecture (gauche → droite, haut → bas).
    pub fn slots_in_order(&self) -> Vec<usize> {
        let order: Vec<usize> = match self {
            // Pour une racine n-ième on lit l'indice d'abord ; pour une racine carrée, le seul radicande.
            Atom::Root(idx, _) if idx.is_empty() => vec![1],
            Atom::BigOp { op, .. } if op == "lim" => vec![1],
            Atom::BigOp { .. } => vec![1, 0],
            _ => (0..self.slot_count()).collect(),
        };
        order
            .into_iter()
            .filter(|i| self.slot(*i).is_some())
            .collect()
    }

    pub fn is_compound(&self) -> bool {
        self.slot_count() > 0
    }

    pub fn is_empty_compound(&self) -> bool {
        self.is_compound()
            && (0..self.slot_count()).all(|i| self.slot(i).is_none_or(|r| r.is_empty()))
    }
}

// ───────────────────────────── Symboles ─────────────────────────────

/// Commandes LaTeX → caractère. L'ordre compte : la première commande d'un caractère est
/// celle qu'on écrit en sortie.
pub const SYMBOLS: &[(&str, &str)] = &[
    // Grec
    ("alpha", "α"),
    ("beta", "β"),
    ("gamma", "γ"),
    ("delta", "δ"),
    ("epsilon", "ε"),
    ("varepsilon", "ε"),
    ("zeta", "ζ"),
    ("eta", "η"),
    ("theta", "θ"),
    ("vartheta", "ϑ"),
    ("iota", "ι"),
    ("kappa", "κ"),
    ("lambda", "λ"),
    ("mu", "μ"),
    ("nu", "ν"),
    ("xi", "ξ"),
    ("pi", "π"),
    ("varpi", "ϖ"),
    ("rho", "ρ"),
    ("varrho", "ϱ"),
    ("sigma", "σ"),
    ("varsigma", "ς"),
    ("tau", "τ"),
    ("upsilon", "υ"),
    ("phi", "φ"),
    ("varphi", "φ"),
    ("chi", "χ"),
    ("psi", "ψ"),
    ("omega", "ω"),
    ("Gamma", "Γ"),
    ("Delta", "Δ"),
    ("Theta", "Θ"),
    ("Lambda", "Λ"),
    ("Xi", "Ξ"),
    ("Pi", "Π"),
    ("Sigma", "Σ"),
    ("Upsilon", "Υ"),
    ("Phi", "Φ"),
    ("Psi", "Ψ"),
    ("Omega", "Ω"),
    // Opérations
    ("times", "×"),
    ("div", "÷"),
    ("pm", "±"),
    ("mp", "∓"),
    ("cdot", "·"),
    ("ast", "∗"),
    ("star", "⋆"),
    ("circ", "∘"),
    ("bullet", "•"),
    ("oplus", "⊕"),
    ("otimes", "⊗"),
    ("wedge", "∧"),
    ("land", "∧"),
    ("vee", "∨"),
    ("lor", "∨"),
    ("neg", "¬"),
    ("lnot", "¬"),
    ("setminus", "∖"),
    // Relations
    ("leq", "≤"),
    ("le", "≤"),
    ("geq", "≥"),
    ("ge", "≥"),
    ("neq", "≠"),
    ("ne", "≠"),
    ("approx", "≈"),
    ("simeq", "≃"),
    ("sim", "∼"),
    ("cong", "≅"),
    ("equiv", "≡"),
    ("propto", "∝"),
    ("ll", "≪"),
    ("gg", "≫"),
    ("in", "∈"),
    ("notin", "∉"),
    ("ni", "∋"),
    ("subset", "⊂"),
    ("subseteq", "⊆"),
    ("supset", "⊃"),
    ("supseteq", "⊇"),
    ("not\\subset", "⊄"),
    ("perp", "⊥"),
    ("parallel", "∥"),
    ("mid", "∣"),
    ("triangleq", "≜"),
    ("doteq", "≐"),
    ("coloneqq", "≔"),
    // Flèches
    ("rightarrow", "→"),
    ("to", "→"),
    ("leftarrow", "←"),
    ("gets", "←"),
    ("leftrightarrow", "↔"),
    ("Rightarrow", "⇒"),
    ("implies", "⇒"),
    ("Leftarrow", "⇐"),
    ("Leftrightarrow", "⇔"),
    ("iff", "⇔"),
    ("mapsto", "↦"),
    ("longrightarrow", "⟶"),
    ("longleftarrow", "⟵"),
    ("longmapsto", "⟼"),
    ("uparrow", "↑"),
    ("downarrow", "↓"),
    ("updownarrow", "↕"),
    ("nearrow", "↗"),
    ("searrow", "↘"),
    ("rightleftharpoons", "⇌"),
    ("leftrightharpoons", "⇋"),
    ("rightleftarrows", "⇄"),
    ("hookrightarrow", "↪"),
    // Ensembles et logique
    ("forall", "∀"),
    ("exists", "∃"),
    ("nexists", "∄"),
    ("emptyset", "∅"),
    ("varnothing", "∅"),
    ("cup", "∪"),
    ("cap", "∩"),
    ("infty", "∞"),
    ("partial", "∂"),
    ("nabla", "∇"),
    ("aleph", "ℵ"),
    ("therefore", "∴"),
    ("because", "∵"),
    // Divers
    ("degree", "°"),
    ("prime", "′"),
    ("hbar", "ℏ"),
    ("ell", "ℓ"),
    ("Re", "ℜ"),
    ("Im", "ℑ"),
    ("wp", "℘"),
    ("angle", "∠"),
    ("measuredangle", "∡"),
    ("triangle", "△"),
    ("square", "□"),
    ("Box", "□"),
    ("diamond", "◇"),
    ("dots", "…"),
    ("ldots", "…"),
    ("cdots", "⋯"),
    ("vdots", "⋮"),
    ("ddots", "⋱"),
    ("langle", "⟨"),
    ("rangle", "⟩"),
    ("lfloor", "⌊"),
    ("rfloor", "⌋"),
    ("lceil", "⌈"),
    ("rceil", "⌉"),
    ("vert", "|"),
    ("Vert", "‖"),
    ("|", "‖"),
    ("lbrace", "{"),
    ("rbrace", "}"),
    ("{", "{"),
    ("}", "}"),
    ("%", "%"),
    ("$", "$"),
    ("#", "#"),
    ("&", "&"),
    ("_", "_"),
    ("backslash", "∖"),
    ("checkmark", "✓"),
    ("dagger", "†"),
    ("S", "§"),
    ("euro", "€"),
    ("permil", "‰"),
    ("Angstrom", "Å"),
    ("ohm", "Ω"),
    ("micro", "µ"),
];

/// Lettres ajourées et caligraphiques courantes.
const BB: &[(char, &str)] = &[
    ('N', "ℕ"),
    ('Z', "ℤ"),
    ('D', "𝔻"),
    ('Q', "ℚ"),
    ('R', "ℝ"),
    ('C', "ℂ"),
    ('P', "ℙ"),
    ('K', "𝕂"),
    ('E', "𝔼"),
];

pub const FUNCS: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh",
    "ln", "log", "lg", "exp", "det", "dim", "ker", "deg", "gcd", "max", "min", "sup", "inf", "arg",
    "Pr", "mod", "ch", "sh", "th",
];

pub const BIG_OPS: &[(&str, &str)] = &[
    ("sum", "∑"),
    ("prod", "∏"),
    ("coprod", "∐"),
    ("int", "∫"),
    ("iint", "∬"),
    ("iiint", "∭"),
    ("oint", "∮"),
    ("bigcup", "⋃"),
    ("bigcap", "⋂"),
    ("bigoplus", "⨁"),
    ("lim", "lim"),
    ("limsup", "lim sup"),
    ("liminf", "lim inf"),
];

/// Opérateurs dont les bornes s'écrivent à droite (intégrales).
pub fn side_limits(op: &str) -> bool {
    matches!(op, "∫" | "∬" | "∭" | "∮")
}

pub fn symbol_for(cmd: &str) -> Option<&'static str> {
    SYMBOLS.iter().find(|(c, _)| *c == cmd).map(|(_, s)| *s)
}

fn command_for(sym: &str) -> Option<&'static str> {
    SYMBOLS.iter().find(|(_, s)| *s == sym).map(|(c, _)| *c)
}

// ───────────────────────────── Lecture du LaTeX ─────────────────────────────

struct Parser<'a> {
    s: &'a [char],
    i: usize,
}

/// Lit une formule : écriture Workyt, ou LaTeX (anciens fichiers, code collé).
pub fn parse(src: &str) -> Row {
    if wk::looks_like_latex(src) {
        parse_latex(src)
    } else {
        wk::parse(src)
    }
}

/// Lit une formule LaTeX. Tolérant : une commande inconnue devient du texte, rien ne panique.
pub fn parse_latex(src: &str) -> Row {
    let src = src.trim();
    let src = src
        .strip_prefix("$$")
        .and_then(|s| s.strip_suffix("$$"))
        .unwrap_or(src);
    let src = src
        .strip_prefix("\\[")
        .and_then(|s| s.strip_suffix("\\]"))
        .unwrap_or(src);
    let src = src
        .strip_prefix('$')
        .and_then(|s| s.strip_suffix('$'))
        .unwrap_or(src);
    let chars: Vec<char> = src.chars().collect();
    let mut p = Parser { s: &chars, i: 0 };
    let row = p.row(&[]);
    normalize(row)
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    fn skip_ws(&mut self) {
        while self.peek().is_some_and(|c| c.is_whitespace()) {
            self.i += 1;
        }
    }

    fn starts_with(&self, t: &str) -> bool {
        let mut j = self.i;
        for c in t.chars() {
            if self.s.get(j) != Some(&c) {
                return false;
            }
            j += 1;
        }
        true
    }

    /// Lit jusqu'à `}` / `&` / `\\` / `\right` / `\end` selon le contexte.
    fn row(&mut self, stops: &[&str]) -> Row {
        let mut out = Row::new();
        loop {
            self.skip_ws();
            let Some(c) = self.peek() else { break };
            if stops.iter().any(|s| self.starts_with(s)) {
                break;
            }
            match c {
                '}' => break,
                '{' => {
                    self.i += 1;
                    let inner = self.row(&[]);
                    self.eat('}');
                    out.extend(inner);
                }
                '^' | '_' => {
                    self.i += 1;
                    let arg = self.arg();
                    attach_script(&mut out, c == '^', arg);
                }
                '\'' => {
                    self.i += 1;
                    attach_script(&mut out, true, vec![Atom::Sym("′".into())]);
                }
                '\\' => self.command(&mut out),
                '~' => {
                    self.i += 1;
                    out.push(Atom::Space(0.33));
                }
                c => {
                    self.i += 1;
                    out.push(Atom::Sym(c.to_string()));
                }
            }
        }
        out
    }

    fn eat(&mut self, c: char) -> bool {
        self.skip_ws();
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    /// Un argument : `{...}`, une commande, ou un seul caractère.
    fn arg(&mut self) -> Row {
        self.skip_ws();
        match self.peek() {
            Some('{') => {
                self.i += 1;
                let r = self.row(&[]);
                self.eat('}');
                r
            }
            Some('\\') => {
                let mut r = Row::new();
                self.command(&mut r);
                r
            }
            Some(c) => {
                self.i += 1;
                vec![Atom::Sym(c.to_string())]
            }
            None => Row::new(),
        }
    }

    /// Argument texte brut `{...}` (pour \text, \ce, \begin).
    fn raw_arg(&mut self) -> String {
        self.skip_ws();
        if self.peek() != Some('{') {
            return self
                .peek()
                .map(|c| {
                    self.i += 1;
                    c.to_string()
                })
                .unwrap_or_default();
        }
        self.i += 1;
        let mut depth = 1;
        let mut s = String::new();
        while let Some(c) = self.peek() {
            self.i += 1;
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            s.push(c);
        }
        s
    }

    fn opt_raw(&mut self) -> Option<String> {
        self.skip_ws();
        if self.peek() != Some('[') {
            return None;
        }
        self.i += 1;
        let mut t = String::new();
        while let Some(c) = self.peek() {
            self.i += 1;
            if c == ']' {
                break;
            }
            t.push(c);
        }
        Some(t)
    }

    fn opt_arg(&mut self) -> Option<Row> {
        self.skip_ws();
        if self.peek() == Some('[') {
            self.i += 1;
            let r = self.row(&["]"]);
            self.eat(']');
            Some(r)
        } else {
            None
        }
    }

    fn name(&mut self) -> String {
        let mut n = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_alphabetic() {
                n.push(c);
                self.i += 1;
            } else {
                break;
            }
        }
        if n.is_empty() {
            if let Some(c) = self.peek() {
                self.i += 1;
                n.push(c);
            }
        }
        n
    }

    fn delim_token(&mut self) -> String {
        self.skip_ws();
        match self.peek() {
            Some('\\') => {
                self.i += 1;
                let n = self.name();
                match n.as_str() {
                    "{" | "lbrace" => "{".into(),
                    "}" | "rbrace" => "}".into(),
                    "|" | "Vert" => "‖".into(),
                    "vert" => "|".into(),
                    other => symbol_for(other).unwrap_or("").into(),
                }
            }
            Some('.') => {
                self.i += 1;
                String::new()
            }
            Some(c) => {
                self.i += 1;
                c.to_string()
            }
            None => String::new(),
        }
    }

    fn command(&mut self, out: &mut Row) {
        self.i += 1; // '\'
        let name = self.name();
        match name.as_str() {
            "frac" | "dfrac" | "tfrac" | "cfrac" => {
                let a = self.arg();
                let b = self.arg();
                out.push(Atom::Frac(a, b));
            }
            "binom" | "dbinom" | "tbinom" => {
                let a = self.arg();
                let b = self.arg();
                out.push(Atom::Matrix {
                    kind: MatKind::Paren,
                    rows: vec![vec![a], vec![b]],
                });
            }
            "sqrt" => {
                let idx = self.opt_arg().unwrap_or_default();
                let body = self.arg();
                out.push(Atom::Root(idx, body));
            }
            "text" | "textrm" | "mathrm" | "textup" | "mbox" | "operatorname" | "textnormal"
            | "mathbf" | "textbf" | "mathsf" | "unit" | "si" => {
                let t = self.raw_arg();
                if name == "operatorname" {
                    out.push(Atom::Func(t));
                } else if name == "mathrm" || name == "mathbf" || name == "mathsf" {
                    // \mathrm{H} : contenu mathématique en droit (souvent de la chimie).
                    out.push(Atom::Text(strip_braces(&t)));
                } else {
                    out.push(Atom::Text(t));
                }
            }
            "mathbb" | "Bbb" => {
                let t = self.raw_arg();
                for ch in t.chars() {
                    let s = BB
                        .iter()
                        .find(|(c, _)| *c == ch)
                        .map(|(_, s)| s.to_string())
                        .unwrap_or_else(|| ch.to_string());
                    out.push(Atom::Sym(s));
                }
            }
            "mathcal" | "mathscr" | "mathit" | "boldsymbol" | "bm" | "mathnormal" => {
                let r = self.arg();
                out.extend(r);
            }
            "textcolor" | "color" | "colorbox" => {
                // \textcolor{red}{x}, \textcolor[HTML]{FF6A1A}{x} ; \color{red} colore la suite du groupe.
                let model = self.opt_raw();
                let cname = self.raw_arg();
                let rgb = latex_color(&cname, model.as_deref()).unwrap_or(0x1A1512);
                let body = if name == "color" {
                    self.row(&[])
                } else {
                    self.arg()
                };
                out.push(Atom::Color { rgb, body });
            }
            "ce" | "pu" => {
                let t = self.raw_arg();
                out.extend(chem(&t));
            }
            "vec" | "overrightarrow" | "bar" | "overline" | "hat" | "widehat" | "dot" | "ddot"
            | "tilde" | "widetilde" | "underline" | "boxed" | "cancel" | "bcancel" | "xcancel" => {
                let kind = match name.as_str() {
                    "vec" | "overrightarrow" => Accent::Vec,
                    "bar" | "overline" => Accent::Bar,
                    "hat" | "widehat" => Accent::Hat,
                    "dot" => Accent::Dot,
                    "ddot" => Accent::DDot,
                    "tilde" | "widetilde" => Accent::Tilde,
                    "underline" => Accent::Underline,
                    "boxed" => Accent::Boxed,
                    _ => Accent::Cancel,
                };
                let body = self.arg();
                out.push(Atom::Accent { kind, body });
            }
            "left" => {
                let l = self.delim_token();
                let body = self.row(&["\\right"]);
                let mut r = String::new();
                if self.starts_with("\\right") {
                    self.i += 6;
                    r = self.delim_token();
                }
                out.push(Atom::Delim { l, r, body });
            }
            "right" => {
                let _ = self.delim_token();
            }
            "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr" | "Bigl" | "Bigr" | "biggl"
            | "biggr" | "middle" | "displaystyle" | "textstyle" | "limits" | "nolimits"
            | "mathstrut" | "relax" => {}
            "begin" => {
                let env = self.raw_arg();
                if env == "array" {
                    let _ = self.raw_arg();
                }
                let kind = MatKind::from_env(&env).unwrap_or(MatKind::Plain);
                let end = format!("\\end{{{env}}}");
                let mut rows: Vec<Vec<Row>> = vec![Vec::new()];
                loop {
                    let cell = self.row(&["&", "\\\\", &end, "\\end"]);
                    rows.last_mut().unwrap().push(cell);
                    self.skip_ws();
                    if self.starts_with("&") {
                        self.i += 1;
                    } else if self.starts_with("\\\\") {
                        self.i += 2;
                        rows.push(Vec::new());
                    } else {
                        if self.starts_with("\\end") {
                            self.i += 4;
                            let _ = self.raw_arg();
                        }
                        break;
                    }
                }
                // Dernière ligne vide après un \\ final.
                if rows.len() > 1 && rows.last().is_some_and(|r| r.iter().all(|c| c.is_empty())) {
                    rows.pop();
                }
                let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
                for r in &mut rows {
                    r.resize(cols, Row::new());
                }
                out.push(Atom::Matrix { kind, rows });
            }
            "end" => {
                let _ = self.raw_arg();
            }
            "xrightarrow" | "xleftarrow" | "xleftrightarrow" | "xrightleftharpoons"
            | "xRightarrow" | "xLeftrightarrow" => {
                let under = self.opt_arg().unwrap_or_default();
                let over = self.arg();
                let kind = match name.as_str() {
                    "xrightarrow" => "→",
                    "xleftarrow" => "←",
                    "xleftrightarrow" => "↔",
                    "xRightarrow" => "⇒",
                    "xLeftrightarrow" => "⇔",
                    _ => "⇌",
                };
                out.push(Atom::Arrow {
                    kind: kind.into(),
                    over,
                    under,
                });
            }
            "," | "thinspace" => out.push(Atom::Space(0.17)),
            ":" | ">" | "medspace" => out.push(Atom::Space(0.22)),
            ";" | "thickspace" => out.push(Atom::Space(0.28)),
            " " => out.push(Atom::Space(0.33)),
            "quad" => out.push(Atom::Space(1.0)),
            "qquad" => out.push(Atom::Space(2.0)),
            "!" | "negthinspace" => {}
            "\\" => out.push(Atom::Space(1.0)),
            n => {
                if let Some((_, op)) = BIG_OPS.iter().find(|(c, _)| *c == n) {
                    out.push(Atom::BigOp {
                        op: (*op).into(),
                        sub: Row::new(),
                        sup: Row::new(),
                    });
                } else if FUNCS.contains(&n) {
                    out.push(Atom::Func(n.into()));
                } else if let Some(s) = symbol_for(n) {
                    out.push(Atom::Sym(s.into()));
                } else if n == "not" {
                    // \not= → ≠ ; sinon on ignore la négation.
                    self.skip_ws();
                    if self.peek() == Some('=') {
                        self.i += 1;
                        out.push(Atom::Sym("≠".into()));
                    }
                } else {
                    out.push(Atom::Text(format!("\\{n}")));
                }
            }
        }
    }
}

/// Couleur LaTeX (xcolor) : nom usuel, `#RRGGBB`, ou `[HTML]{RRGGBB}`.
fn latex_color(name: &str, model: Option<&str>) -> Option<u32> {
    let n = name.trim();
    if model.is_some_and(|m| m.eq_ignore_ascii_case("html")) || n.starts_with('#') {
        return u32::from_str_radix(n.trim_start_matches('#'), 16).ok();
    }
    Some(match n {
        "red" => 0xE5484D,
        "blue" => 0x2F7FD8,
        "green" => 0x2FA36B,
        "orange" => 0xFF6A1A,
        "purple" | "violet" => 0x8B5CF6,
        "magenta" | "pink" => 0xF72585,
        "yellow" => 0xF5B400,
        "gray" | "grey" => 0x7A716B,
        "black" => 0x1A1512,
        "cyan" => 0x6EC1E4,
        "brown" => 0x9A5B2E,
        _ => return wk::color_named(n),
    })
}

fn strip_braces(s: &str) -> String {
    s.chars().filter(|c| *c != '{' && *c != '}').collect()
}

/// Accroche un exposant/indice au dernier atome, ou à un grand opérateur.
fn attach_script(out: &mut Row, sup: bool, arg: Row) {
    if let Some(Atom::BigOp { sub: s, sup: p, .. }) = out.last_mut() {
        let slot = if sup { p } else { s };
        if slot.is_empty() {
            *slot = arg;
            return;
        }
    }
    if let Some(Atom::Scripts { sup: p, sub: s }) = out.last_mut() {
        let slot = if sup { p } else { s };
        if slot.is_none() {
            *slot = Some(arg);
            return;
        }
    }
    out.push(if sup {
        Atom::Scripts {
            sup: Some(arg),
            sub: None,
        }
    } else {
        Atom::Scripts {
            sup: None,
            sub: Some(arg),
        }
    });
}

/// Petites retouches après lecture : `lim` et `->` deviennent de vrais symboles.
fn normalize(row: Row) -> Row {
    let mut out: Row = Vec::with_capacity(row.len());
    for a in row {
        let a = map_slots(a, normalize);
        if let Atom::Sym(s) = &a {
            let prev = match out.last() {
                Some(Atom::Sym(p)) => p.clone(),
                _ => String::new(),
            };
            let merged = match (prev.as_str(), s.as_str()) {
                ("-", ">") => Some("→"),
                ("<", "=") => Some("≤"),
                (">", "=") => Some("≥"),
                ("!", "=") => Some("≠"),
                ("=", ">") => Some("⇒"),
                _ => None,
            };
            if let Some(m) = merged {
                out.pop();
                out.push(Atom::Sym(m.into()));
                continue;
            }
            if s == "-" {
                out.push(Atom::Sym("−".into()));
                continue;
            }
            if s == "*" {
                out.push(Atom::Sym("∗".into()));
                continue;
            }
        }
        out.push(a);
    }
    out
}

pub fn map_slots(mut a: Atom, f: fn(Row) -> Row) -> Atom {
    for i in 0..a.slot_count() {
        if let Some(r) = a.slot_mut(i) {
            *r = f(std::mem::take(r));
        }
    }
    a
}

// ───────────────────────────── Écriture du LaTeX ─────────────────────────────

pub fn to_latex(row: &[Atom]) -> String {
    let mut s = String::new();
    write_row(&mut s, row);
    s.trim().to_string()
}

fn group(s: &mut String, row: &[Atom]) {
    s.push('{');
    write_row(s, row);
    s.push('}');
}

fn push_cmd(s: &mut String, cmd: &str) {
    s.push('\\');
    s.push_str(cmd);
    // Un espace protège la commande si une lettre suit (ajouté à la demande, voir write_row).
}

fn write_row(s: &mut String, row: &[Atom]) {
    for a in row {
        // Sépare une commande de la lettre qui suit : « \alpha x » et pas « \alphax ».
        let needs_space = {
            let tail: String = s
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_alphabetic())
                .collect();
            !tail.is_empty() && s[..s.len() - tail.len()].ends_with('\\')
        };
        let mut piece = String::new();
        write_atom(&mut piece, a);
        if needs_space
            && piece
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
        {
            s.push(' ');
        }
        s.push_str(&piece);
    }
}

fn write_atom(s: &mut String, a: &Atom) {
    match a {
        Atom::Sym(x) => {
            if let Some(c) = BB.iter().find(|(_, v)| *v == x).map(|(c, _)| *c) {
                s.push_str(&format!("\\mathbb{{{c}}}"));
            } else if x == "−" {
                s.push('-');
            } else if x == "∗" {
                s.push('*');
            } else if x == "′" {
                s.push('\'');
            } else if let Some(cmd) = command_for(x).filter(|c| !matches!(*c, "{" | "}")) {
                // Pour les caractères ASCII spéciaux, la commande est la forme échappée.
                if cmd.len() == 1 {
                    s.push('\\');
                    s.push_str(cmd);
                } else {
                    push_cmd(s, cmd);
                }
            } else if x == "{" {
                s.push_str("\\{");
            } else if x == "}" {
                s.push_str("\\}");
            } else {
                s.push_str(x);
            }
        }
        Atom::Text(t) => {
            if t.starts_with('\\') {
                s.push_str(t);
            } else {
                s.push_str("\\text{");
                s.push_str(t);
                s.push('}');
            }
        }
        Atom::Func(f) => {
            if FUNCS.contains(&f.as_str()) {
                push_cmd(s, f);
            } else {
                s.push_str(&format!("\\operatorname{{{f}}}"));
            }
        }
        Atom::Frac(a, b) => {
            s.push_str("\\frac");
            group(s, a);
            group(s, b);
        }
        Atom::Root(i, b) => {
            s.push_str("\\sqrt");
            if !i.is_empty() {
                s.push('[');
                write_row(s, i);
                s.push(']');
            }
            group(s, b);
        }
        Atom::Scripts { sup, sub } => {
            if let Some(b) = sub {
                s.push('_');
                group(s, b);
            }
            if let Some(p) = sup {
                s.push('^');
                group(s, p);
            }
        }
        Atom::BigOp { op, sub, sup } => {
            let cmd = BIG_OPS
                .iter()
                .find(|(_, o)| o == op)
                .map(|(c, _)| *c)
                .unwrap_or("sum");
            push_cmd(s, cmd);
            if !sub.is_empty() {
                s.push('_');
                group(s, sub);
            }
            if !sup.is_empty() {
                s.push('^');
                group(s, sup);
            }
        }
        Atom::Accent { kind, body } => {
            let single = body.len() == 1 && matches!(body[0], Atom::Sym(_));
            let cmd = match kind {
                Accent::Vec if single => "vec",
                Accent::Vec => "overrightarrow",
                Accent::Bar if single => "bar",
                Accent::Bar => "overline",
                Accent::Hat if single => "hat",
                Accent::Hat => "widehat",
                Accent::Dot => "dot",
                Accent::DDot => "ddot",
                Accent::Tilde if single => "tilde",
                Accent::Tilde => "widetilde",
                Accent::Underline => "underline",
                Accent::Boxed => "boxed",
                Accent::Cancel => "cancel",
            };
            push_cmd(s, cmd);
            group(s, body);
        }
        Atom::Delim { l, r, body } => {
            s.push_str("\\left");
            s.push_str(&delim_latex(l));
            s.push(' ');
            write_row(s, body);
            s.push_str(" \\right");
            s.push_str(&delim_latex(r));
        }
        Atom::Matrix { kind, rows } => {
            if *kind == MatKind::Paren && rows.len() == 2 && rows[0].len() == 1 {
                // Coefficient binomial.
                s.push_str("\\binom");
                group(s, &rows[0][0]);
                group(s, &rows[1][0]);
                return;
            }
            let env = kind.env();
            s.push_str(&format!("\\begin{{{env}}}"));
            for (ri, r) in rows.iter().enumerate() {
                if ri > 0 {
                    s.push_str(" \\\\ ");
                }
                for (ci, c) in r.iter().enumerate() {
                    if ci > 0 {
                        s.push_str(" & ");
                    }
                    write_row(s, c);
                }
            }
            s.push_str(&format!("\\end{{{env}}}"));
        }
        Atom::Arrow { kind, over, under } => {
            let cmd = match kind.as_str() {
                "←" => "xleftarrow",
                "↔" => "xleftrightarrow",
                "⇒" => "xRightarrow",
                "⇔" => "xLeftrightarrow",
                "⇌" => "xrightleftharpoons",
                _ => "xrightarrow",
            };
            push_cmd(s, cmd);
            if !under.is_empty() {
                s.push('[');
                write_row(s, under);
                s.push(']');
            }
            group(s, over);
        }
        Atom::Color { rgb, body } => {
            s.push_str(&format!("\\textcolor[HTML]{{{rgb:06X}}}"));
            group(s, body);
        }
        Atom::Space(w) => {
            s.push_str(if *w >= 1.9 {
                "\\qquad "
            } else if *w >= 0.9 {
                "\\quad "
            } else if *w >= 0.3 {
                "\\ "
            } else if *w >= 0.25 {
                "\\;"
            } else if *w >= 0.2 {
                "\\:"
            } else {
                "\\,"
            });
        }
    }
}

fn delim_latex(d: &str) -> String {
    match d {
        "" => ".".into(),
        "{" => "\\{".into(),
        "}" => "\\}".into(),
        "‖" => "\\|".into(),
        "⟨" => "\\langle".into(),
        "⟩" => "\\rangle".into(),
        "⌊" => "\\lfloor".into(),
        "⌋" => "\\rfloor".into(),
        "⌈" => "\\lceil".into(),
        "⌉" => "\\rceil".into(),
        x => x.into(),
    }
}

// ───────────────────────────── Chimie ─────────────────────────────

/// Écriture chimique simple, à la façon de `\ce{}` : « 2H2 + O2 -> 2H2O »,
/// « Cu^2+ », « SO4^2- », « Na+ », « H2O(l) », « ->[chaleur] », « <=> ».
pub fn chem(src: &str) -> Row {
    let c: Vec<char> = src.chars().collect();
    let mut out = Row::new();
    let mut i = 0;
    // Après un élément, un ')' ou un ']' : les chiffres deviennent des indices.
    let mut after_species = false;
    let push_sub =
        |out: &mut Row, digits: String| attach_script(out, false, vec![Atom::Sym(digits)]);
    while i < c.len() {
        let ch = c[i];
        let rest: String = c[i..].iter().collect();
        // Flèches
        if let Some((tok, kind)) = [
            ("<=>", "⇌"),
            ("<->", "↔"),
            ("<-", "←"),
            ("->", "→"),
            ("=", "="),
        ]
        .iter()
        .find(|(t, _)| rest.starts_with(*t))
        {
            i += tok.chars().count();
            let mut over = Row::new();
            if c.get(i) == Some(&'[') {
                let mut j = i + 1;
                let mut t = String::new();
                while j < c.len() && c[j] != ']' {
                    t.push(c[j]);
                    j += 1;
                }
                i = (j + 1).min(c.len());
                over = vec![Atom::Text(t)];
            }
            if *kind == "=" {
                out.push(Atom::Sym("=".into()));
            } else if over.is_empty() {
                out.push(Atom::Sym((*kind).into()));
            } else {
                out.push(Atom::Arrow {
                    kind: (*kind).into(),
                    over,
                    under: Row::new(),
                });
            }
            after_species = false;
            continue;
        }
        if ch.is_ascii_uppercase() {
            let mut el = ch.to_string();
            i += 1;
            while i < c.len() && c[i].is_ascii_lowercase() {
                el.push(c[i]);
                i += 1;
            }
            // On fusionne avec le texte précédent pour garder « H » « O » serrés.
            match out.last_mut() {
                Some(Atom::Text(t)) if after_species && !t.ends_with(' ') => t.push_str(&el),
                _ => out.push(Atom::Text(el)),
            }
            after_species = true;
            continue;
        }
        if ch.is_ascii_digit() {
            let mut d = String::new();
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') {
                d.push(c[i]);
                i += 1;
            }
            if after_species {
                push_sub(&mut out, d);
            } else {
                out.push(Atom::Sym(d));
            }
            continue;
        }
        match ch {
            '^' => {
                i += 1;
                let mut t = String::new();
                if c.get(i) == Some(&'{') {
                    i += 1;
                    while i < c.len() && c[i] != '}' {
                        t.push(c[i]);
                        i += 1;
                    }
                    i += 1;
                } else {
                    while i < c.len()
                        && (c[i].is_ascii_digit()
                            || c[i] == '+'
                            || c[i] == '-'
                            || c[i] == 'I'
                            || c[i] == 'V')
                    {
                        t.push(c[i]);
                        i += 1;
                    }
                }
                attach_script(&mut out, true, vec![Atom::Sym(t.replace('-', "−"))]);
            }
            '_' => {
                i += 1;
                let mut t = String::new();
                if c.get(i) == Some(&'{') {
                    i += 1;
                    while i < c.len() && c[i] != '}' {
                        t.push(c[i]);
                        i += 1;
                    }
                    i += 1;
                } else if i < c.len() {
                    t.push(c[i]);
                    i += 1;
                }
                push_sub(&mut out, t);
            }
            '+' | '-'
                if after_species
                    && c.get(i + 1)
                        .is_none_or(|n| n.is_whitespace() || *n == ')' || *n == '(') =>
            {
                // Charge collée à l'espèce : Na+ , Cl-
                attach_script(
                    &mut out,
                    true,
                    vec![Atom::Sym(if ch == '-' { "−" } else { "+" }.into())],
                );
                i += 1;
            }
            '(' if c[i..].iter().collect::<String>().starts_with("(aq)")
                || ["(s)", "(l)", "(g)"]
                    .iter()
                    .any(|t| c[i..].iter().collect::<String>().starts_with(t)) =>
            {
                let len = if c[i..].iter().collect::<String>().starts_with("(aq)") {
                    4
                } else {
                    3
                };
                let t: String = c[i..i + len].iter().collect();
                out.push(Atom::Text(t));
                i += len;
                after_species = false;
            }
            '(' | '[' => {
                out.push(Atom::Text(ch.to_string()));
                i += 1;
                after_species = false;
            }
            ')' | ']' => {
                match out.last_mut() {
                    Some(Atom::Text(t)) => t.push(ch),
                    _ => out.push(Atom::Text(ch.to_string())),
                }
                i += 1;
                after_species = true;
            }
            ' ' => {
                i += 1;
                after_species = false;
            }
            '+' => {
                out.push(Atom::Sym("+".into()));
                i += 1;
                after_species = false;
            }
            'e' if c.get(i + 1) == Some(&'-') || c.get(i + 1) == Some(&'^') => {
                out.push(Atom::Sym("e".into()));
                i += 1;
                if c.get(i) == Some(&'-') {
                    attach_script(&mut out, true, vec![Atom::Sym("−".into())]);
                    i += 1;
                }
                after_species = false;
            }
            _ => {
                out.push(Atom::Text(ch.to_string()));
                i += 1;
                after_species = ch.is_alphabetic();
            }
        }
    }
    out
}

/// Pour les listes : la formule en texte brut, lisible (« a² + b² = c² » approximatif).
pub fn plain(row: &[Atom]) -> String {
    /// Exposant ou indice en caractères Unicode (x², x₁), si chaque caractère existe.
    fn script(t: &str, up: bool) -> Option<String> {
        const SUP: [(char, char); 17] = [
            ('0', '⁰'),
            ('1', '¹'),
            ('2', '²'),
            ('3', '³'),
            ('4', '⁴'),
            ('5', '⁵'),
            ('6', '⁶'),
            ('7', '⁷'),
            ('8', '⁸'),
            ('9', '⁹'),
            ('+', '⁺'),
            ('-', '⁻'),
            ('−', '⁻'),
            ('n', 'ⁿ'),
            ('i', 'ⁱ'),
            ('(', '⁽'),
            (')', '⁾'),
        ];
        const SUB: [(char, char); 22] = [
            ('0', '₀'),
            ('1', '₁'),
            ('2', '₂'),
            ('3', '₃'),
            ('4', '₄'),
            ('5', '₅'),
            ('6', '₆'),
            ('7', '₇'),
            ('8', '₈'),
            ('9', '₉'),
            ('+', '₊'),
            ('-', '₋'),
            ('−', '₋'),
            ('a', 'ₐ'),
            ('e', 'ₑ'),
            ('i', 'ᵢ'),
            ('n', 'ₙ'),
            ('k', 'ₖ'),
            ('x', 'ₓ'),
            ('m', 'ₘ'),
            ('p', 'ₚ'),
            ('t', 'ₜ'),
        ];
        let table: &[(char, char)] = if up { &SUP } else { &SUB };
        t.chars()
            .map(|c| table.iter().find(|(a, _)| *a == c).map(|(_, b)| *b))
            .collect()
    }
    /// Un seul « mot » (x, 2a, Δ) : pas besoin de parenthèses.
    fn simple(t: &str) -> bool {
        !t.is_empty()
            && t.chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '²' | '³' | '√' | ',' | '.'))
    }
    let mut s = String::new();
    for a in row {
        match a {
            Atom::Sym(x) | Atom::Text(x) | Atom::Func(x) => s.push_str(x),
            Atom::Frac(a, b) => {
                let (n, d) = (plain(a), plain(b));
                let n = if simple(&n) { n } else { format!("({n})") };
                let d = if simple(&d) { d } else { format!("({d})") };
                s.push_str(&format!("{n}/{d}"));
            }
            Atom::Root(_, b) => {
                let t = plain(b);
                s.push_str(&if simple(&t) {
                    format!("√{t}")
                } else {
                    format!("√({t})")
                });
            }
            Atom::Scripts { sup, sub } => {
                if let Some(b) = sub {
                    let t = plain(b);
                    s.push_str(&script(&t, false).unwrap_or_else(|| format!("_{t}")));
                }
                if let Some(p) = sup {
                    let t = plain(p);
                    s.push_str(&script(&t, true).unwrap_or_else(|| {
                        if t.chars().count() == 1 {
                            format!("^{t}")
                        } else {
                            format!("^({t})")
                        }
                    }));
                }
            }
            Atom::BigOp { op, .. } => s.push_str(op),
            Atom::Accent { body, .. } | Atom::Color { body, .. } => s.push_str(&plain(body)),
            Atom::Delim { l, r, body } => s.push_str(&format!("{l}{}{r}", plain(body))),
            Atom::Matrix { .. } => s.push_str("[…]"),
            Atom::Arrow { kind, .. } => s.push_str(kind),
            Atom::Space(_) => s.push(' '),
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rt(src: &str) -> String {
        to_latex(&parse(src))
    }

    #[test]
    fn roundtrip_basics() {
        assert_eq!(rt("\\frac{a}{b}"), "\\frac{a}{b}");
        assert_eq!(rt("x^2+y^2=z^2"), "x^{2}+y^{2}=z^{2}");
        assert_eq!(rt("\\sqrt[3]{x}"), "\\sqrt[3]{x}");
        assert_eq!(rt("\\alpha x"), "\\alpha x");
        assert_eq!(rt("\\sum_{i=1}^{n} i"), "\\sum_{i=1}^{n}i");
        assert_eq!(rt("\\vec{F}=m\\vec{a}"), "\\vec{F}=m\\vec{a}");
        assert_eq!(
            rt("\\left( \\frac{1}{2} \\right)"),
            "\\left( \\frac{1}{2} \\right)"
        );
        assert_eq!(rt("\\mathbb{R}"), "\\mathbb{R}");
        assert_eq!(rt("a-b"), "a-b");
        // Une deuxième passe ne change plus rien.
        for src in [
            "\\int_{0}^{1} x\\,dx",
            "\\begin{pmatrix}1 & 0 \\\\ 0 & 1\\end{pmatrix}",
            "\\begin{cases}x+y=1 \\\\ x-y=0\\end{cases}",
            "\\lim_{x \\to 0} \\frac{\\sin x}{x}",
            "\\binom{n}{k}",
        ] {
            let once = rt(src);
            assert_eq!(rt(&once), once, "{src}");
        }
    }

    #[test]
    fn matrix_shape() {
        let r = parse("\\begin{pmatrix}1 & 2 \\\\ 3 & 4\\end{pmatrix}");
        match &r[0] {
            Atom::Matrix { kind, rows } => {
                assert_eq!(*kind, MatKind::Paren);
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[0].len(), 2);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn chemistry() {
        let r = chem("2H2 + O2 -> 2H2O");
        assert_eq!(plain(&r), "2H₂+O₂→2H₂O");
        let r = chem("Cu^2+ + 2e- -> Cu(s)");
        assert_eq!(plain(&r), "Cu²⁺+2e⁻→Cu(s)");
        let r = chem("Na+");
        assert_eq!(plain(&r), "Na⁺");
        // Par \ce{} dans du LaTeX.
        let r = parse("\\ce{CO2}");
        assert_eq!(plain(&r), "CO₂");
    }

    #[test]
    fn tolerant() {
        // Rien ne doit paniquer sur du LaTeX bancal.
        for src in [
            "\\frac{a",
            "}}}",
            "\\left(",
            "\\begin{pmatrix}1&",
            "^",
            "\\unknown{x}",
            "x_",
            "\\sqrt[",
        ] {
            let _ = to_latex(&parse(src));
        }
    }
}

#[cfg(test)]
mod plain_tests {
    #[test]
    fn readable_plain_text() {
        let p = |s: &str| super::plain(&super::parse(s));
        assert_eq!(p("ax^2+bx+c"), "ax²+bx+c");
        assert_eq!(p("x_1=\\frac{-b-\\sqrt{\\Delta}}{2a}"), "x₁=(−b−√Δ)/2a");
        assert_eq!(p("\\frac{1}{2}"), "1/2");
        assert_eq!(p("e^{i\\pi}"), "e^(iπ)");
    }
}
