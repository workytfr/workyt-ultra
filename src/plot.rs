//! Le graphique d'une formule. On lit la formule (le même arbre que l'éditeur de formules),
//! on reconnaît la fonction (second degré, affine, trigonométrique, exponentielle…), on la
//! trace et on donne ses repères : racines, sommet, discriminant. Les lettres autres que la
//! variable (a, b, c, k…) deviennent des curseurs.
//!
//! Le même tracé sert à l'aperçu (egui) et à l'image insérée dans la fiche (SVG → PNG).

use crate::math::{self, Atom, Row};
pub mod calculation;
mod course;
pub use course::resolve;
use std::collections::BTreeMap;
use std::f64::consts::{E, PI};

#[derive(Clone, Debug, PartialEq)]
pub enum Ex {
    Num(f64),
    Var(String),
    Neg(Box<Ex>),
    Bin(char, Box<Ex>, Box<Ex>),
    Call(String, Box<Ex>),
    Abs(Box<Ex>),
}

impl Ex {
    pub fn eval(&self, env: &BTreeMap<String, f64>) -> f64 {
        match self {
            Ex::Num(v) => *v,
            Ex::Var(n) => env.get(n).copied().unwrap_or(f64::NAN),
            Ex::Neg(a) => -a.eval(env),
            Ex::Abs(a) => a.eval(env).abs(),
            Ex::Bin(op, a, b) => {
                let (x, y) = (a.eval(env), b.eval(env));
                match op {
                    '+' => x + y,
                    '-' => x - y,
                    '*' => x * y,
                    '/' => x / y,
                    '^' => {
                        // (−8)^(1/3) = −2 : racines impaires des nombres négatifs.
                        if x < 0.0 && y.fract() != 0.0 {
                            let inv = 1.0 / y;
                            if (inv.round() - inv).abs() < 1e-9 && (inv.round() as i64) % 2 != 0 {
                                return -(-x).powf(y);
                            }
                        }
                        x.powf(y)
                    }
                    _ => f64::NAN,
                }
            }
            Ex::Call(f, a) => {
                let v = a.eval(env);
                match f.as_str() {
                    "sin" => v.sin(),
                    "cos" => v.cos(),
                    "tan" => v.tan(),
                    "cotan" | "cot" => 1.0 / v.tan(),
                    "arcsin" | "asin" => v.asin(),
                    "arccos" | "acos" => v.acos(),
                    "arctan" | "atan" => v.atan(),
                    "sinh" | "sh" => v.sinh(),
                    "cosh" | "ch" => v.cosh(),
                    "tanh" | "th" => v.tanh(),
                    "ln" => v.ln(),
                    "log" => v.log10(),
                    "exp" => v.exp(),
                    "sqrt" => v.sqrt(),
                    _ => f64::NAN,
                }
            }
        }
    }

    fn vars(&self, out: &mut Vec<String>) {
        match self {
            Ex::Var(n) => {
                if !out.contains(n) {
                    out.push(n.clone());
                }
            }
            Ex::Neg(a) | Ex::Abs(a) | Ex::Call(_, a) => a.vars(out),
            Ex::Bin(_, a, b) => {
                a.vars(out);
                b.vars(out);
            }
            Ex::Num(_) => {}
        }
    }

    fn uses(&self, v: &str) -> bool {
        let mut out = Vec::new();
        self.vars(&mut out);
        out.iter().any(|x| x == v)
    }

    fn any(&self, f: &dyn Fn(&Ex) -> bool) -> bool {
        if f(self) {
            return true;
        }
        match self {
            Ex::Neg(a) | Ex::Abs(a) | Ex::Call(_, a) => a.any(f),
            Ex::Bin(_, a, b) => a.any(f) || b.any(f),
            _ => false,
        }
    }
}

// ───────────── Lecture de la formule ─────────────

#[derive(Clone, Debug)]
enum Tok {
    Num(f64),
    Id(String),
    Op(char),
    L,
    R,
    Func(String),
    Group(Ex),
}

fn row_ex(row: &Row) -> Option<Ex> {
    let mut toks = Vec::new();
    tokens(row, &mut toks)?;
    let mut p = P { t: &toks, i: 0 };
    let e = p.expr()?;
    (p.i == toks.len()).then_some(e)
}

fn tokens(row: &Row, out: &mut Vec<Tok>) -> Option<()> {
    let mut num = String::new();
    let flush = |num: &mut String, out: &mut Vec<Tok>| -> Option<()> {
        if !num.is_empty() {
            out.push(Tok::Num(num.replace(',', ".").parse().ok()?));
            num.clear();
        }
        Some(())
    };
    let n = row.len();
    for (k, a) in row.iter().enumerate() {
        match a {
            Atom::Sym(s) => {
                let c = s.chars().next().unwrap_or(' ');
                let next_digit = matches!(row.get(k + 1), Some(Atom::Sym(t)) if t.chars().next().is_some_and(|d| d.is_ascii_digit()));
                if s.chars().count() == 1
                    && (c.is_ascii_digit()
                        || (c == '.' && next_digit)
                        || (c == ',' && !num.is_empty() && next_digit))
                {
                    num.push(c);
                    continue;
                }
                flush(&mut num, out)?;
                match s.as_str() {
                    "π" => out.push(Tok::Num(PI)),
                    "+" => out.push(Tok::Op('+')),
                    "-" | "−" => out.push(Tok::Op('-')),
                    "·" | "×" | "*" | "⋅" | "∗" => out.push(Tok::Op('*')),
                    "/" | "÷" => out.push(Tok::Op('/')),
                    "=" => out.push(Tok::Op('=')),
                    ":" => out.push(Tok::Op(':')),
                    "↦" | "⟼" => out.push(Tok::Op('↦')),
                    "(" | "[" => out.push(Tok::L),
                    ")" | "]" => out.push(Tok::R),
                    "′" => {
                        if let Some(Tok::Id(id)) = out.last_mut() {
                            id.push('′');
                        }
                    }
                    _ if c.is_alphabetic() && s.chars().count() == 1 => {
                        out.push(Tok::Id(s.clone()))
                    }
                    _ => return None,
                }
            }
            Atom::Space(_) => flush(&mut num, out)?,
            Atom::Func(f) => {
                flush(&mut num, out)?;
                out.push(Tok::Func(f.clone()));
            }
            Atom::Frac(a, b) => {
                flush(&mut num, out)?;
                out.push(Tok::Group(Ex::Bin(
                    '/',
                    Box::new(row_ex(a)?),
                    Box::new(row_ex(b)?),
                )));
            }
            Atom::Root(i, r) => {
                flush(&mut num, out)?;
                let rad = row_ex(r)?;
                out.push(Tok::Group(if i.is_empty() {
                    Ex::Call("sqrt".into(), Box::new(rad))
                } else {
                    Ex::Bin(
                        '^',
                        Box::new(rad),
                        Box::new(Ex::Bin('/', Box::new(Ex::Num(1.0)), Box::new(row_ex(i)?))),
                    )
                }));
            }
            Atom::Scripts { sup, sub } => {
                flush(&mut num, out)?;
                if let Some(sub) = sub {
                    // x₁, v₀ : un nom à part entière.
                    let txt: String = sub
                        .iter()
                        .filter_map(|a| {
                            if let Atom::Sym(s) = a {
                                Some(s.as_str())
                            } else {
                                None
                            }
                        })
                        .collect();
                    match out.last_mut() {
                        Some(Tok::Id(id)) => id.push_str(&txt),
                        _ => return None,
                    }
                }
                if let Some(sup) = sup {
                    if matches!(sup.as_slice(), [Atom::Sym(s)] if s == "′") {
                        let Some(Tok::Id(id)) = out.last_mut() else {
                            return None;
                        };
                        id.push('′');
                        continue;
                    }
                    out.push(Tok::Op('^'));
                    out.push(Tok::Group(row_ex(sup)?));
                }
            }
            Atom::Accent {
                kind: math::Accent::Boxed | math::Accent::Underline,
                body,
            }
            | Atom::Color { body, .. } => {
                flush(&mut num, out)?;
                tokens(body, out)?;
            }
            Atom::Delim { l, body, .. } if matches!(l.as_str(), "(" | "[" | "|") => {
                flush(&mut num, out)?;
                let inner = row_ex(body)?;
                out.push(Tok::Group(if l == "|" {
                    Ex::Abs(Box::new(inner))
                } else {
                    inner
                }));
            }
            Atom::Text(t) if t.trim().is_empty() => flush(&mut num, out)?,
            _ => return None,
        }
        let _ = n;
    }
    flush(&mut num, out)
}

struct P<'a> {
    t: &'a [Tok],
    i: usize,
}

impl P<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn expr(&mut self) -> Option<Ex> {
        let mut a = self.term()?;
        while let Some(Tok::Op(c @ ('+' | '-'))) = self.peek().cloned() {
            self.i += 1;
            let b = self.term()?;
            a = Ex::Bin(c, Box::new(a), Box::new(b));
        }
        Some(a)
    }
    fn term(&mut self) -> Option<Ex> {
        let mut a = self.unary()?;
        loop {
            match self.peek() {
                Some(Tok::Op(c @ ('*' | '/'))) => {
                    let c = *c;
                    self.i += 1;
                    let b = self.unary()?;
                    a = Ex::Bin(c, Box::new(a), Box::new(b));
                }
                // Multiplication implicite : 2x, a(x−1), x sin x.
                Some(Tok::Num(_) | Tok::Id(_) | Tok::L | Tok::Func(_) | Tok::Group(_)) => {
                    let b = self.power()?;
                    a = Ex::Bin('*', Box::new(a), Box::new(b));
                }
                _ => return Some(a),
            }
        }
    }
    fn unary(&mut self) -> Option<Ex> {
        match self.peek() {
            Some(Tok::Op('-')) => {
                self.i += 1;
                Some(Ex::Neg(Box::new(self.unary()?)))
            }
            Some(Tok::Op('+')) => {
                self.i += 1;
                self.unary()
            }
            _ => self.power(),
        }
    }
    fn power(&mut self) -> Option<Ex> {
        let base = self.primary()?;
        if let Some(Tok::Op('^')) = self.peek() {
            self.i += 1;
            let e = self.unary()?;
            return Some(Ex::Bin('^', Box::new(base), Box::new(e)));
        }
        Some(base)
    }
    fn primary(&mut self) -> Option<Ex> {
        let t = self.peek()?.clone();
        self.i += 1;
        match t {
            Tok::Num(v) => Some(Ex::Num(v)),
            Tok::Id(n) if n == "e" => Some(Ex::Num(E)),
            // Une référence à une fonction n'est pas un produit f × x.
            Tok::Id(n)
                if matches!(n.as_str(), "f" | "g" | "h" | "f′" | "g′" | "h′")
                    && matches!(self.peek(), Some(Tok::L | Tok::Group(_))) =>
            {
                None
            }
            Tok::Id(n) => Some(Ex::Var(n)),
            Tok::Group(e) => Some(e),
            Tok::L => {
                let e = self.expr()?;
                matches!(self.peek(), Some(Tok::R)).then(|| self.i += 1)?;
                Some(e)
            }
            Tok::Func(f) => {
                // sin²(x) : la puissance porte sur le résultat.
                let mut pow = None;
                if let Some(Tok::Op('^')) = self.peek() {
                    self.i += 1;
                    pow = Some(self.primary()?);
                }
                let delimited = matches!(self.peek(), Some(Tok::L | Tok::Group(_)));
                let mut arg = self.unary()?;
                // sin 2x et sin πx, mais sin(2) x reste un produit.
                if !delimited {
                    while matches!(self.peek(), Some(Tok::Id(_))) {
                        arg = Ex::Bin('*', Box::new(arg), Box::new(self.power()?));
                    }
                }
                let call = Ex::Call(f, Box::new(arg));
                Some(match pow {
                    Some(p) => Ex::Bin('^', Box::new(call), Box::new(p)),
                    None => call,
                })
            }
            _ => None,
        }
    }
}

// ───────────── Reconnaissance ─────────────

#[derive(Clone, Debug, PartialEq)]
pub enum Family {
    Constant,
    Linear,
    Affine,
    Quadratic { a: f64, b: f64, c: f64 },
    Polynomial(usize),
    Trig,
    Exp,
    Log,
    Sqrt,
    Rational,
    Other,
}

impl Family {
    pub fn title(&self) -> String {
        match self {
            Family::Constant => "Fonction constante".into(),
            Family::Linear => "Fonction linéaire".into(),
            Family::Affine => "Fonction affine".into(),
            Family::Quadratic { .. } => "Fonction du second degré".into(),
            Family::Polynomial(3) => "Fonction du troisième degré".into(),
            Family::Polynomial(d) => format!("Polynôme de degré {d}"),
            Family::Trig => "Fonction trigonométrique".into(),
            Family::Exp => "Fonction exponentielle".into(),
            Family::Log => "Fonction logarithme".into(),
            Family::Sqrt => "Fonction racine".into(),
            Family::Rational => "Fonction rationnelle".into(),
            Family::Other => "Fonction".into(),
        }
    }
}

/// Une formule qu'on sait tracer.
#[derive(Clone, Debug)]
pub struct Func {
    /// Courbes tracées (une en général, deux pour une équation f(x) = g(x)).
    pub curves: Vec<Ex>,
    pub var: String,
    /// Lettres réglables, dans l'ordre d'apparition.
    pub params: Vec<String>,
    /// Nom de la fonction, ex. « f », pour les légendes.
    pub name: String,
}

pub fn default_param(p: &str) -> f64 {
    match p {
        "a" => 1.0,
        "b" => -1.0,
        "c" => -2.0,
        "k" => 2.0,
        "ω" => 1.0,
        "φ" => 0.0,
        _ => 1.0,
    }
}

/// Lit une formule LaTeX ; `None` si ce n'est pas une fonction qu'on sait tracer.
fn tokenize(latex: &str) -> Option<Vec<Tok>> {
    let row = math::parse(latex);
    let mut toks = Vec::new();
    tokens(&row, &mut toks)?;
    Some(toks)
}

fn signature(ts: &[Tok]) -> Option<(&str, &str, &[Tok])> {
    match ts {
        [Tok::Id(n), Tok::L, Tok::Id(v), Tok::R, Tok::Op('='), rhs @ ..]
        | [Tok::Id(n), Tok::Group(Ex::Var(v)), Tok::Op('='), rhs @ ..]
        | [Tok::Id(n), Tok::Op(':'), Tok::Id(v), Tok::Op('↦'), rhs @ ..] => Some((n, v, rhs)),
        [Tok::Id(v), Tok::Op('↦'), rhs @ ..] => Some(("f", v, rhs)),
        _ => None,
    }
}

/// Une équation à deux inconnues x et y (droite `x = 3`, cercle `x^2+y^2=4`…) : ses deux
/// membres et ses lettres réglables. La géométrie en tire une droite ou un cercle.
#[derive(Clone, Debug)]
pub struct Implicit {
    lhs: Ex,
    rhs: Ex,
    pub params: Vec<String>,
}

impl Implicit {
    /// Membre de gauche moins membre de droite, en (x ; y).
    pub fn eval(&self, values: &BTreeMap<String, f64>, x: f64, y: f64) -> f64 {
        let mut env = values.clone();
        for p in &self.params {
            env.entry(p.clone()).or_insert_with(|| default_param(p));
        }
        env.insert("x".into(), x);
        env.insert("y".into(), y);
        self.lhs.eval(&env) - self.rhs.eval(&env)
    }
}

pub fn read_implicit(latex: &str) -> Option<Implicit> {
    let toks = tokenize(latex)?;
    let parts: Vec<&[Tok]> = toks.split(|t| matches!(t, Tok::Op('='))).collect();
    let [l, r] = parts.as_slice() else {
        return None;
    };
    let parse = |ts: &[Tok]| -> Option<Ex> {
        let mut p = P { t: ts, i: 0 };
        let e = p.expr()?;
        (p.i == ts.len()).then_some(e)
    };
    let (lhs, rhs) = (parse(l)?, parse(r)?);
    let mut ids = Vec::new();
    lhs.vars(&mut ids);
    rhs.vars(&mut ids);
    if !ids.iter().any(|v| v == "x" || v == "y") {
        return None;
    }
    let params: Vec<String> = ids.into_iter().filter(|v| v != "x" && v != "y").collect();
    (params.len() <= 4).then_some(Implicit { lhs, rhs, params })
}

pub fn read(latex: &str) -> Option<Func> {
    let toks = tokenize(latex)?;
    read_tokens(&toks)
}

fn read_tokens(toks: &[Tok]) -> Option<Func> {
    let parts: Vec<&[Tok]> = toks.split(|t| matches!(t, Tok::Op('='))).collect();
    let parse = |ts: &[Tok]| -> Option<Ex> {
        let mut p = P { t: ts, i: 0 };
        let e = p.expr()?;
        (p.i == ts.len()).then_some(e)
    };
    let (curves, name, var) = if let Some((name, var, rhs)) = signature(toks) {
        (vec![parse(rhs)?], name.to_owned(), Some(var.to_owned()))
    } else {
        match parts.as_slice() {
            [one] => (vec![parse(one)?], "f".into(), None),
            [[Tok::Id(n)], r] if n != "x" && n != "t" => (
                vec![parse(r)?],
                n.clone(),
                (n == "y"
                    && !r
                        .iter()
                        .any(|t| matches!(t, Tok::Id(v) if v == "t" || v == "θ")))
                .then(|| "x".to_owned()),
            ),
            [l, r] => {
                let (a, b) = (parse(l)?, parse(r)?);
                let curves = match (&a, &b) {
                    (_, Ex::Num(0.0)) => vec![a],
                    (Ex::Num(0.0), _) => vec![b],
                    _ => vec![a, b],
                };
                (curves, "f".into(), None)
            }
            _ => return None,
        }
    };
    let mut ids = Vec::new();
    for c in &curves {
        c.vars(&mut ids);
    }
    if ids.iter().any(|i| i == "y") && var.as_deref() != Some("y") {
        return None; // Équation implicite à deux inconnues.
    }
    let var = var.or_else(|| {
        ["x", "t", "θ"]
            .iter()
            .find(|v| ids.iter().any(|i| i == *v))
            .map(|s| s.to_string())
    })?;
    let params: Vec<String> = ids.into_iter().filter(|i| *i != var).collect();
    if params.len() > 4 {
        return None;
    }
    if params.iter().any(|p| p == "x") {
        return None;
    }
    Some(Func {
        curves,
        var,
        params,
        name,
    })
}

impl Func {
    pub fn env(&self, values: &BTreeMap<String, f64>, x: f64) -> BTreeMap<String, f64> {
        let mut env = values.clone();
        for p in &self.params {
            env.entry(p.clone()).or_insert_with(|| default_param(p));
        }
        env.insert(self.var.clone(), x);
        env
    }

    pub fn family(&self, values: &BTreeMap<String, f64>) -> Family {
        let e = &self.curves[0];
        let v = self.var.as_str();
        let calls =
            |names: &[&str]| e.any(&|n| matches!(n, Ex::Call(f, _) if names.contains(&f.as_str())));
        if calls(&["sin", "cos", "tan", "cotan", "cot"]) {
            return Family::Trig;
        }
        if calls(&["exp"]) || e.any(&|n| matches!(n, Ex::Bin('^', _, b) if b.uses(v))) {
            return Family::Exp;
        }
        if calls(&["ln", "log"]) {
            return Family::Log;
        }
        if calls(&["sqrt"]) || e.any(&|n| matches!(n, Ex::Bin('^', a, b) if a.uses(v) && matches!(**b, Ex::Bin('/', _, _)))) {
            return Family::Sqrt;
        }
        if e.any(&|n| matches!(n, Ex::Bin('/', _, b) if b.uses(v))) {
            return Family::Rational;
        }
        if calls(&["arcsin", "arccos", "arctan", "sinh", "cosh", "tanh"])
            || e.any(&|n| matches!(n, Ex::Abs(_)))
        {
            return Family::Other;
        }
        // Polynôme : degré par différences finies.
        let f = |x: f64| e.eval(&self.env(values, x));
        let ys: Vec<f64> = (-3..=4).map(|k| f(k as f64)).collect();
        if ys.iter().any(|y| !y.is_finite()) {
            return Family::Other;
        }
        let scale = ys.iter().fold(1.0f64, |m, y| m.max(y.abs()));
        let mut d = ys.clone();
        let mut degree = 0;
        for k in 1..d.len() {
            if d.iter().all(|y| (y - d[0]).abs() < 1e-9 * scale) {
                break;
            }
            d = d.windows(2).map(|w| w[1] - w[0]).collect();
            degree = k;
        }
        match degree {
            0 => Family::Constant,
            1 => {
                if f(0.0).abs() < 1e-12 {
                    Family::Linear
                } else {
                    Family::Affine
                }
            }
            2 => {
                let c = f(0.0);
                Family::Quadratic {
                    a: (f(1.0) + f(-1.0) - 2.0 * c) / 2.0,
                    b: (f(1.0) - f(-1.0)) / 2.0,
                    c,
                }
            }
            n => Family::Polynomial(n),
        }
    }
}

// ───────────── Tracé ─────────────

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
    /// Par courbe : morceaux continus de points.
    pub curves: Vec<Vec<Vec<[f64; 2]>>>,
    /// Points remarquables : position et étiquette.
    pub marks: Vec<([f64; 2], String)>,
    pub title: String,
    /// Repères en clair (discriminant, racines, sommet…).
    pub facts: Vec<String>,
    pub legend: String,
}

pub use crate::repere::{fmt, ticks};

pub fn scene(f: &Func, values: &BTreeMap<String, f64>) -> Scene {
    // Pour A = B, les solutions sont les zéros de A − B.
    let difference = if let [a, b] = f.curves.as_slice() {
        Some(Func {
            curves: vec![Ex::Bin('-', Box::new(a.clone()), Box::new(b.clone()))],
            ..f.clone()
        })
    } else {
        None
    };
    let study = difference.as_ref().unwrap_or(f);
    let fam = study.family(values);
    let ev = |c: &Ex, x: f64| c.eval(&f.env(values, x));
    let n = &f.name;
    let v = &f.var;
    let mut s = Scene {
        title: fam.title(),
        ..Default::default()
    };
    // Fenêtre selon la famille.
    let (mut x0, mut x1) = match &fam {
        Family::Trig => (-2.0 * PI, 2.0 * PI),
        Family::Log | Family::Sqrt => (-1.0, 10.0),
        Family::Exp => (-4.0, 4.0),
        _ => (-10.0, 10.0),
    };
    match &fam {
        Family::Quadratic { a, b, c } => {
            let alpha = -b / (2.0 * a);
            let beta = ev(&study.curves[0], alpha);
            let delta = b * b - 4.0 * a * c;
            s.facts.push(format!("Δ = b² − 4ac = {}", fmt(delta)));
            // Demi-largeur : les racines bien dans le cadre, et une parabole ni écrasée ni aplatie.
            let mut spread: f64 = ((beta.abs().max(1.0)) / a.abs()).sqrt() * 1.6;
            if delta > 1e-12 {
                let r1 = (-b - delta.sqrt()) / (2.0 * a);
                let r2 = (-b + delta.sqrt()) / (2.0 * a);
                let (r1, r2) = (r1.min(r2), r1.max(r2));
                s.facts.push(format!(
                    "Δ > 0 : deux racines, {v}₁ = {} et {v}₂ = {}",
                    fmt(r1),
                    fmt(r2)
                ));
                s.marks.push(([r1, 0.0], format!("{v}₁")));
                s.marks.push(([r2, 0.0], format!("{v}₂")));
                spread = spread.max((r2 - r1) * 0.9);
            } else if delta.abs() <= 1e-12 {
                s.facts
                    .push(format!("Δ = 0 : une racine double, {v}₀ = {}", fmt(alpha)));
            } else {
                s.facts.push("Δ < 0 : pas de racine réelle".into());
            }
            s.facts.push(format!(
                "Sommet S({} ; {}), parabole tournée vers le {}",
                fmt(alpha),
                fmt(beta),
                if *a > 0.0 { "haut" } else { "bas" }
            ));
            s.marks.push(([alpha, beta], "S".into()));
            let spread = spread.max(1.0);
            x0 = alpha - spread;
            x1 = alpha + spread;
        }
        Family::Affine | Family::Linear => {
            let b = ev(&study.curves[0], 0.0);
            let a = ev(&study.curves[0], 1.0) - b;
            s.facts.push(format!("Coefficient directeur : {}", fmt(a)));
            if fam == Family::Affine {
                s.facts.push(format!("Ordonnée à l'origine : {}", fmt(b)));
                s.marks.push(([0.0, b], String::new()));
            }
            if a.abs() > 1e-12 {
                let r = -b / a;
                s.facts.push(format!("S'annule en {v} = {}", fmt(r)));
                x0 = x0.min(r - 2.0);
                x1 = x1.max(r + 2.0);
                s.marks.push(([r, 0.0], String::new()));
            }
        }
        Family::Trig => s.facts.push("Fenêtre de −2π à 2π".into()),
        Family::Log => s
            .facts
            .push("Le logarithme exige un argument strictement positif.".into()),
        _ => {}
    }
    if difference.is_some() {
        s.title = "Intersection des courbes".into();
        s.facts.clear();
        s.marks.clear();
        let mut mark = |x: f64| {
            let y = ev(&f.curves[0], x);
            s.facts
                .push(format!("Intersection en ({} ; {})", fmt(x), fmt(y)));
            s.marks.push(([x, y], format!("{v} = {}", fmt(x))));
        };
        match fam {
            Family::Quadratic { a, b, c } => {
                let delta = b * b - 4.0 * a * c;
                if delta < -1e-12 {
                    s.facts.push("Aucune intersection réelle".into());
                } else if delta.abs() <= 1e-12 {
                    mark(-b / (2.0 * a));
                } else {
                    mark((-b - delta.sqrt()) / (2.0 * a));
                    mark((-b + delta.sqrt()) / (2.0 * a));
                }
            }
            Family::Linear | Family::Affine => {
                let d = &study.curves[0];
                let b = ev(d, 0.0);
                mark(-b / (ev(d, 1.0) - b));
            }
            _ => {}
        }
    }
    s.legend = if f.curves.len() == 1 {
        format!("{n}({v})")
    } else {
        "Les deux membres de l'équation".into()
    };
    // Échantillonnage : 600 points, coupé aux discontinuités.
    let steps = 600;
    let mut all_y = Vec::new();
    let mut curves = Vec::new();
    for c in &f.curves {
        let mut segs: Vec<Vec<[f64; 2]>> = vec![Vec::new()];
        let mut prev: Option<f64> = None;
        for i in 0..=steps {
            let x = x0 + (x1 - x0) * i as f64 / steps as f64;
            let y = ev(c, x);
            if !y.is_finite() {
                if !segs.last().unwrap().is_empty() {
                    segs.push(Vec::new());
                }
                prev = None;
                continue;
            }
            if let Some(p) = prev {
                if (y - p).abs() > 1.0 && {
                    let mid = ev(c, x - (x1 - x0) / (2.0 * steps as f64));
                    !mid.is_finite() || mid < p.min(y) || mid > p.max(y)
                } {
                    segs.push(Vec::new());
                }
            }
            segs.last_mut().unwrap().push([x, y]);
            all_y.push(y);
            prev = Some(y);
        }
        segs.retain(|s| s.len() > 1);
        curves.push(segs);
    }
    // Hauteur : les valeurs « courantes » (on écarte les asymptotes).
    all_y.sort_by(|a, b| a.total_cmp(b));
    let (mut y0, mut y1) = if all_y.is_empty() {
        (-5.0, 5.0)
    } else {
        let q = |p: f64| all_y[((all_y.len() - 1) as f64 * p) as usize];
        (q(0.04), q(0.96))
    };
    for (p, _) in &s.marks {
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    // Toujours l'axe des abscisses dans le cadre, et un peu d'air.
    y0 = y0.min(0.0);
    y1 = y1.max(0.0);
    if y1 - y0 < 1e-6 {
        y0 -= 1.0;
        y1 += 1.0;
    }
    let pad = (y1 - y0) * 0.12;
    s.x0 = x0;
    s.x1 = x1;
    s.y0 = y0 - pad;
    s.y1 = y1 + pad;
    s.curves = curves;
    s
}

/// Couleurs des deux membres d'une équation (les deux premières du repère commun).
pub const CURVE: [&str; 2] = ["#FF6A1A", "#2F86B3"];

/// Le graphique en SVG (pour l'image insérée dans la fiche).
pub fn svg(s: &Scene, w: f64, h: f64) -> String {
    let (ml, mr, mt, mb) = (16.0, 16.0, 16.0, 16.0);
    use crate::repere::{hex, AXIS, GRID, LABEL};
    let (grid, axis, label) = (hex(GRID), hex(AXIS), hex(LABEL));
    let pw = w - ml - mr;
    let ph = h - mt - mb;
    let sx = |x: f64| ml + (x - s.x0) / (s.x1 - s.x0) * pw;
    let sy = |y: f64| mt + (s.y1 - y) / (s.y1 - s.y0) * ph;
    let mut o = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" rx="14" fill="#FFFFFF"/>"##
    );
    let (xt, yt) = (ticks(s.x0, s.x1), ticks(s.y0, s.y1));
    for &x in &xt {
        o += &format!(
            r##"<line x1="{0:.1}" y1="{1:.1}" x2="{0:.1}" y2="{2:.1}" stroke="{grid}" stroke-width="1"/>"##,
            sx(x),
            mt,
            mt + ph
        );
    }
    for &y in &yt {
        o += &format!(
            r##"<line x1="{1:.1}" y1="{0:.1}" x2="{2:.1}" y2="{0:.1}" stroke="{grid}" stroke-width="1"/>"##,
            sy(y),
            ml,
            ml + pw
        );
    }
    let (ax, ay) = (sx(0.0f64.clamp(s.x0, s.x1)), sy(0.0f64.clamp(s.y0, s.y1)));
    o += &format!(
        r##"<line x1="{ml}" y1="{ay:.1}" x2="{:.1}" y2="{ay:.1}" stroke="{axis}" stroke-width="1.6"/>"##,
        ml + pw
    );
    if s.x0 <= 0.0 && s.x1 >= 0.0 {
        o += &format!(
            r##"<line x1="{ax:.1}" y1="{mt}" x2="{ax:.1}" y2="{:.1}" stroke="{axis}" stroke-width="1.6"/>"##,
            mt + ph
        );
    }
    for &x in &xt {
        if x != 0.0 {
            o += &format!(
                r##"<text x="{:.1}" y="{:.1}" font-family="Montserrat" font-size="11" fill="{label}" text-anchor="middle">{}</text>"##,
                sx(x),
                (ay + 15.0).min(mt + ph - 2.0),
                fmt(x)
            );
        }
    }
    for &y in &yt {
        if y != 0.0 {
            o += &format!(
                r##"<text x="{:.1}" y="{:.1}" font-family="Montserrat" font-size="11" fill="{label}" text-anchor="end">{}</text>"##,
                (ax - 5.0).max(ml + 22.0),
                sy(y) + 4.0,
                fmt(y)
            );
        }
    }
    o += &format!(
        r#"<clipPath id="c"><rect x="{ml}" y="{mt}" width="{pw}" height="{ph}"/></clipPath><g clip-path="url(#c)">"#
    );
    for (ci, segs) in s.curves.iter().enumerate() {
        for seg in segs {
            let pts: Vec<String> = seg
                .iter()
                .map(|p| format!("{:.1},{:.1}", sx(p[0]), sy(p[1])))
                .collect();
            o += &format!(
                r#"<polyline points="{}" fill="none" stroke="{}" stroke-width="3" stroke-linejoin="round" stroke-linecap="round"/>"#,
                pts.join(" "),
                CURVE[ci % 2]
            );
        }
    }
    o += "</g>";
    for (p, label) in &s.marks {
        let (x, y) = (sx(p[0]), sy(p[1]));
        o += &format!(
            r##"<circle cx="{x:.1}" cy="{y:.1}" r="4.5" fill="#1A1512" stroke="#FFFFFF" stroke-width="2"/>"##
        );
        if !label.is_empty() {
            o += &format!(
                r##"<text x="{:.1}" y="{:.1}" font-family="Montserrat" font-weight="700" font-size="13" fill="#1A1512">{label}</text>"##,
                x + 7.0,
                y - 7.0
            );
        }
    }
    o += "</svg>";
    o
}

/// Image PNG du graphique (2× pour l'impression).
pub fn png(s: &Scene) -> Option<Vec<u8>> {
    let svg = svg(s, 640.0, 400.0);
    let pix = crate::export::rasterize(&svg, 2.0, &crate::fonts::export_db()).ok()?;
    pix.encode_png().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vals() -> BTreeMap<String, f64> {
        BTreeMap::new()
    }

    #[test]
    fn reads_and_evaluates() {
        let f = read("f(x)=2x^{2}-3x+1").unwrap();
        assert_eq!(f.var, "x");
        assert!(f.params.is_empty());
        assert_eq!(f.curves[0].eval(&f.env(&vals(), 2.0)), 3.0);
        let g = read("y=\\frac{1}{x}").unwrap();
        assert_eq!(g.family(&vals()), Family::Rational);
        let h = read("\\sin(2x)+\\cos x").unwrap();
        assert_eq!(h.family(&vals()), Family::Trig);
        let r = read("\\sqrt{x+1}").unwrap();
        assert_eq!(r.family(&vals()), Family::Sqrt);
        assert!(
            (read("e^{x}").unwrap().curves[0].eval(&read("e^{x}").unwrap().env(&vals(), 1.0)) - E)
                .abs()
                < 1e-12
        );
    }

    #[test]
    fn second_degree_is_recognised_with_its_roots() {
        let f = read("f(x)=2x^{2}-3x+1").unwrap();
        match f.family(&vals()) {
            Family::Quadratic { a, b, c } => assert_eq!((a, b, c), (2.0, -3.0, 1.0)),
            other => panic!("{other:?}"),
        }
        let s = scene(&f, &vals());
        assert_eq!(s.title, "Fonction du second degré");
        assert!(
            s.facts
                .iter()
                .any(|t| t.contains("x₁ = 0,5") && t.contains("x₂ = 1")),
            "{:?}",
            s.facts
        );
    }

    #[test]
    fn letters_become_sliders() {
        let f = read("f(x)=ax^{2}+bx+c").unwrap();
        assert_eq!(f.params, vec!["a", "b", "c"]);
        // a = 1, b = −1, c = −2 : racines −1 et 2.
        let s = scene(&f, &vals());
        assert!(
            s.facts
                .iter()
                .any(|t| t.contains("−1") && t.contains("x₂ = 2")),
            "{:?}",
            s.facts
        );
    }

    #[test]
    fn not_a_function() {
        assert!(read("\\Delta=b^{2}-4ac").is_none());
        assert!(read("\\ce{H2O}").is_none());
        assert!(read("\\int_{0}^{1}x\\,dx").is_none());
    }

    #[test]
    fn affine_and_svg() {
        let f = read("y=3x-6").unwrap();
        assert_eq!(f.family(&vals()), Family::Affine);
        let s = scene(&f, &vals());
        assert!(s.facts.iter().any(|t| t.contains("x = 2")));
        let svg = svg(&s, 640.0, 400.0);
        assert!(svg.contains("<polyline"));
    }
}
