//! Exécution : valeurs, évaluation des expressions et des instructions,
//! fonctions natives et modules (math, random, turtle).
//!
//! Garde-fous : chaque instruction, tour de boucle et appel coûte un « pas » ;
//! les grosses allocations en coûtent aussi (ce qui borne la mémoire totale).
//! Aucune opération ne panique : dépassements, indices et conversions sont
//! tous vérifiés, et les structures très imbriquées sont libérées sans
//! récursion (voir `bury`).

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::{HashMap, VecDeque};
use std::ops::Deref;
use std::rc::Rc;

use super::parser::{Bin, Cmp, Expr, FPart, FuncDef, Gen, Stmt, S};
use super::{Fault, TurtleSeg, MAX_DEPTH, MAX_LEN, MAX_OUTPUT, MAX_SEGS, MAX_STEPS, MAX_STR};

pub type R<T> = Result<T, Fault>;

fn fail<T>(msg: impl Into<String>) -> R<T> {
    Err(Fault::new(msg))
}

const TOO_LONG: &str = "Le programme tourne trop longtemps (boucle infinie ?)";
const OVERFLOW: &str = "nombre entier trop grand (dépassement de capacité : les entiers sont limités à environ ±9,2 × 10¹⁸)";
const ZERO_DIV: &str = "division par zéro";

/// Fonctions natives disponibles sans import.
pub const BUILTINS: &[&str] = &[
    "print",
    "len",
    "range",
    "int",
    "float",
    "str",
    "bool",
    "abs",
    "min",
    "max",
    "sum",
    "round",
    "sorted",
    "list",
    "tuple",
    "dict",
    "type",
    "input",
    "enumerate",
    "zip",
    "chr",
    "ord",
    "reversed",
    "pow",
    "divmod",
    "isinstance",
    "repr",
];
const TYPE_NAMES: &[&str] = &[
    "int", "float", "str", "bool", "list", "tuple", "dict", "range", "NoneType", "function",
    "module", "method",
];
const MATH: &[&str] = &[
    "math.sqrt",
    "math.floor",
    "math.ceil",
    "math.trunc",
    "math.cos",
    "math.sin",
    "math.tan",
    "math.acos",
    "math.asin",
    "math.atan",
    "math.atan2",
    "math.exp",
    "math.log",
    "math.log10",
    "math.log2",
    "math.fabs",
    "math.gcd",
    "math.factorial",
    "math.radians",
    "math.degrees",
    "math.hypot",
    "math.isqrt",
    "math.pow",
];
const RANDOM: &[&str] = &[
    "random.randint",
    "random.random",
    "random.choice",
    "random.uniform",
    "random.randrange",
    "random.shuffle",
    "random.seed",
];
const TURTLE: &[&str] = &[
    "turtle.forward",
    "turtle.fd",
    "turtle.avance",
    "turtle.backward",
    "turtle.bk",
    "turtle.back",
    "turtle.recule",
    "turtle.left",
    "turtle.lt",
    "turtle.gauche",
    "turtle.tourne_gauche",
    "turtle.right",
    "turtle.rt",
    "turtle.droite",
    "turtle.tourne_droite",
    "turtle.goto",
    "turtle.setpos",
    "turtle.setposition",
    "turtle.setx",
    "turtle.sety",
    "turtle.setheading",
    "turtle.seth",
    "turtle.home",
    "turtle.penup",
    "turtle.pu",
    "turtle.up",
    "turtle.leve_stylo",
    "turtle.pendown",
    "turtle.pd",
    "turtle.down",
    "turtle.pose_stylo",
    "turtle.color",
    "turtle.pencolor",
    "turtle.couleur",
    "turtle.width",
    "turtle.pensize",
    "turtle.epaisseur",
    "turtle.circle",
    "turtle.dot",
    "turtle.position",
    "turtle.pos",
    "turtle.xcor",
    "turtle.ycor",
    "turtle.heading",
    "turtle.clear",
    "turtle.reset",
    "turtle.Turtle",
    "turtle.Screen",
    "turtle.speed",
    "turtle.hideturtle",
    "turtle.ht",
    "turtle.showturtle",
    "turtle.st",
    "turtle.shape",
    "turtle.done",
    "turtle.mainloop",
    "turtle.exitonclick",
    "turtle.bgcolor",
    "turtle.fillcolor",
    "turtle.begin_fill",
    "turtle.end_fill",
    "turtle.tracer",
    "turtle.update",
    "turtle.title",
    "turtle.setup",
];
const LIST_M: &[&str] = &[
    "append", "extend", "insert", "pop", "remove", "index", "count", "sort", "reverse", "copy",
    "clear",
];
const STR_M: &[&str] = &[
    "upper",
    "lower",
    "capitalize",
    "title",
    "strip",
    "lstrip",
    "rstrip",
    "split",
    "join",
    "replace",
    "find",
    "index",
    "count",
    "startswith",
    "endswith",
    "isdigit",
    "isalpha",
    "isalnum",
    "isupper",
    "islower",
    "isspace",
    "format",
    "zfill",
];
const DICT_M: &[&str] = &[
    "keys", "values", "items", "get", "pop", "copy", "clear", "update",
];
const TUPLE_M: &[&str] = &["count", "index"];

// ---------------------------------------------------------------------------
// Valeurs
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub enum Value {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Rc<str>),
    List(Rc<ListCell>),
    Tuple(Rc<Seq>),
    Dict(Rc<RefCell<Dict>>),
    /// range(début, fin, pas), parcouru sans être construit.
    Range(i64, i64, i64),
    Func(Rc<Closure>),
    /// Fonction native ou type, par son nom qualifié (« len », « math.sqrt »…).
    Builtin(&'static str),
    /// Méthode liée : `liste.append` sans l'appeler.
    Method(Rc<(Value, String)>),
    Module(&'static str),
}

pub struct Closure {
    pub def: Rc<FuncDef>,
    /// Valeurs par défaut, évaluées au moment du `def` (une par paramètre).
    pub defaults: Vec<Option<Value>>,
}

impl Value {
    pub fn str(s: &str) -> Value {
        Value::Str(Rc::from(s))
    }
    pub fn list(v: Vec<Value>) -> Value {
        Value::List(Rc::new(ListCell(RefCell::new(v))))
    }
    pub fn tuple(v: Vec<Value>) -> Value {
        Value::Tuple(Rc::new(Seq(v)))
    }
    fn dict(d: Dict) -> Value {
        Value::Dict(Rc::new(RefCell::new(d)))
    }
}

// Libération sans récursion : une liste imbriquée un million de fois
// (`a = [a]` en boucle) ferait déborder la pile avec le Drop naturel. Les
// contenus sont donc déposés dans une « fosse » vidée par une boucle.
thread_local! {
    static GRAVE: RefCell<Vec<Vec<Value>>> = const { RefCell::new(Vec::new()) };
    static DRAINING: Cell<bool> = const { Cell::new(false) };
}

fn bury(v: Vec<Value>) {
    if v.is_empty() {
        return;
    }
    let mut v = Some(v);
    let _ = GRAVE.try_with(|g| {
        if let (Ok(mut g), Some(x)) = (g.try_borrow_mut(), v.take()) {
            g.push(x);
        }
    });
    if v.is_some() || DRAINING.with(|d| d.replace(true)) {
        return;
    }
    loop {
        let next = GRAVE.with(|g| g.borrow_mut().pop());
        match next {
            Some(x) => drop(x),
            None => break,
        }
    }
    DRAINING.with(|d| d.set(false));
}

/// Contenu d'une liste (mutable, partagé).
pub struct ListCell(pub RefCell<Vec<Value>>);
impl Deref for ListCell {
    type Target = RefCell<Vec<Value>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl Drop for ListCell {
    fn drop(&mut self) {
        bury(std::mem::take(self.0.get_mut()));
    }
}

/// Contenu d'un tuple (immuable).
pub struct Seq(pub Vec<Value>);
impl Deref for Seq {
    type Target = Vec<Value>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl Drop for Seq {
    fn drop(&mut self) {
        bury(std::mem::take(&mut self.0));
    }
}

/// Clé de dictionnaire hachable (1, 1.0 et True sont la même clé, comme en Python).
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum HKey {
    None,
    Int(i64),
    Float(u64),
    Str(Rc<str>),
    Tuple(Vec<HKey>),
}

fn hkey(v: &Value) -> R<HKey> {
    Ok(match v {
        Value::None => HKey::None,
        Value::Bool(b) => HKey::Int(*b as i64),
        Value::Int(i) => HKey::Int(*i),
        Value::Float(f) if f.fract() == 0.0 && f.abs() < 9e18 => HKey::Int(*f as i64),
        Value::Float(f) => HKey::Float(f.to_bits()),
        Value::Str(s) => HKey::Str(s.clone()),
        Value::Tuple(t) => HKey::Tuple(t.iter().map(hkey).collect::<R<_>>()?),
        other => {
            return fail(format!(
                "{} ne peut pas servir de clé de dictionnaire",
                type_desc(other)
            ))
        }
    })
}

/// Dictionnaire qui conserve l'ordre d'insertion.
#[derive(Default)]
pub struct Dict {
    pub keys: Vec<Value>,
    pub vals: Vec<Value>,
    idx: HashMap<HKey, usize>,
}

impl Dict {
    pub fn len(&self) -> usize {
        self.keys.len()
    }
    pub fn get(&self, k: &Value) -> R<Option<Value>> {
        let h = hkey(k)?;
        Ok(self.idx.get(&h).map(|&i| self.vals[i].clone()))
    }
    pub fn set(&mut self, k: Value, v: Value) -> R<()> {
        let h = hkey(&k)?;
        match self.idx.get(&h) {
            Some(&i) => self.vals[i] = v,
            None => {
                self.idx.insert(h, self.keys.len());
                self.keys.push(k);
                self.vals.push(v);
            }
        }
        Ok(())
    }
    pub fn remove(&mut self, k: &Value) -> R<Option<Value>> {
        let h = hkey(k)?;
        let Some(i) = self.idx.remove(&h) else {
            return Ok(None);
        };
        self.keys.remove(i);
        let v = self.vals.remove(i);
        for x in self.idx.values_mut() {
            if *x > i {
                *x -= 1;
            }
        }
        Ok(Some(v))
    }
    fn clear(&mut self) {
        bury(std::mem::take(&mut self.keys));
        bury(std::mem::take(&mut self.vals));
        self.idx.clear();
    }
}

impl Drop for Dict {
    fn drop(&mut self) {
        self.clear();
    }
}

pub fn type_name(v: &Value) -> &'static str {
    match v {
        Value::None => "NoneType",
        Value::Bool(_) => "bool",
        Value::Int(_) => "int",
        Value::Float(_) => "float",
        Value::Str(_) => "str",
        Value::List(_) => "list",
        Value::Tuple(_) => "tuple",
        Value::Dict(_) => "dict",
        Value::Range(..) => "range",
        Value::Func(_) => "function",
        Value::Builtin(n) if TYPE_NAMES.contains(n) => "type",
        Value::Builtin(_) => "builtin_function_or_method",
        Value::Method(_) => "method",
        Value::Module(_) => "module",
    }
}

/// Description d'un type pour les messages : « un texte (str) »…
pub fn type_desc(v: &Value) -> String {
    match type_name(v) {
        "int" => "un nombre entier (int)".into(),
        "float" => "un nombre décimal (float)".into(),
        "str" => "un texte (str)".into(),
        "bool" => "un booléen (bool)".into(),
        "list" => "une liste (list)".into(),
        "tuple" => "un tuple".into(),
        "dict" => "un dictionnaire (dict)".into(),
        "NoneType" => "la valeur None".into(),
        "range" => "un range".into(),
        "function" | "builtin_function_or_method" | "method" => "une fonction".into(),
        "module" => "un module".into(),
        t => format!("un objet de type « {t} »"),
    }
}

pub fn truthy(v: &Value) -> bool {
    match v {
        Value::None => false,
        Value::Bool(b) => *b,
        Value::Int(i) => *i != 0,
        Value::Float(f) => *f != 0.0,
        Value::Str(s) => !s.is_empty(),
        Value::List(l) => !l.borrow().is_empty(),
        Value::Tuple(t) => !t.is_empty(),
        Value::Dict(d) => d.borrow().len() > 0,
        Value::Range(a, b, s) => range_len(*a, *b, *s) > 0,
        _ => true,
    }
}

fn range_len(a: i64, b: i64, st: i64) -> u64 {
    let (a, b, st) = (a as i128, b as i128, st as i128);
    let n = if st > 0 && a < b {
        (b - a + st - 1) / st
    } else if st < 0 && a > b {
        (a - b - st - 1) / (-st)
    } else {
        0
    };
    n.clamp(0, u64::MAX as i128) as u64
}

// --- affichage ---------------------------------------------------------------

/// Écriture d'un décimal comme Python (`repr` de float).
pub fn fmt_float(f: f64) -> String {
    if f.is_nan() {
        return "nan".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let a = f.abs();
    if a != 0.0 && !(1e-4..1e16).contains(&a) {
        sci(&format!("{f:e}"))
    } else {
        let s = format!("{f}");
        if s.contains('.') {
            s
        } else {
            s + ".0"
        }
    }
}

/// Convertit l'écriture scientifique de Rust (« 1.5e-7 ») en celle de Python (« 1.5e-07 »).
fn sci(s: &str) -> String {
    match s.split_once('e') {
        Some((m, e)) => {
            let e: i32 = e.parse().unwrap_or(0);
            format!("{m}e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs())
        }
        None => s.to_string(),
    }
}

pub fn to_str(v: &Value) -> String {
    match v {
        Value::Str(s) => s.to_string(),
        _ => repr(v),
    }
}

pub fn repr(v: &Value) -> String {
    let mut out = String::new();
    repr_into(v, &mut out, &mut Vec::new());
    out
}

fn quote_str(s: &str, out: &mut String) {
    let q = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    out.push(q);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c == q => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out.push(q);
}

/// `seen` : conteneurs en cours d'affichage (pour écrire `[...]` sur un cycle).
fn repr_into(v: &Value, out: &mut String, seen: &mut Vec<usize>) {
    if seen.len() > 100 || out.len() > MAX_OUTPUT * 2 {
        out.push_str("...");
        return;
    }
    let seq =
        |items: &[Value], open: &str, close: &str, out: &mut String, seen: &mut Vec<usize>| {
            out.push_str(open);
            for (i, x) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                repr_into(x, out, seen);
            }
            out.push_str(close);
        };
    match v {
        Value::None => out.push_str("None"),
        Value::Bool(b) => out.push_str(if *b { "True" } else { "False" }),
        Value::Int(i) => out.push_str(&i.to_string()),
        Value::Float(f) => out.push_str(&fmt_float(*f)),
        Value::Str(s) => quote_str(s, out),
        Value::List(l) => {
            let id = Rc::as_ptr(l) as usize;
            if seen.contains(&id) {
                return out.push_str("[...]");
            }
            seen.push(id);
            seq(&l.borrow(), "[", "]", out, seen);
            seen.pop();
        }
        Value::Tuple(t) => {
            let close = if t.len() == 1 { ",)" } else { ")" };
            seq(t, "(", close, out, seen);
        }
        Value::Dict(d) => {
            let id = Rc::as_ptr(d) as usize;
            if seen.contains(&id) {
                return out.push_str("{...}");
            }
            seen.push(id);
            out.push('{');
            let d = d.borrow();
            for (i, (k, x)) in d.keys.iter().zip(&d.vals).enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                repr_into(k, out, seen);
                out.push_str(": ");
                repr_into(x, out, seen);
            }
            out.push('}');
            seen.pop();
        }
        Value::Range(a, b, s) if *s == 1 => out.push_str(&format!("range({a}, {b})")),
        Value::Range(a, b, s) => out.push_str(&format!("range({a}, {b}, {s})")),
        Value::Func(c) => out.push_str(&format!("<function {}>", c.def.name)),
        Value::Builtin(n) if TYPE_NAMES.contains(n) => out.push_str(&format!("<class '{n}'>")),
        Value::Builtin(n) => out.push_str(&format!("<built-in function {}>", short(n))),
        Value::Method(m) => out.push_str(&format!("<built-in method {}>", m.1)),
        Value::Module(m) => out.push_str(&format!("<module '{m}'>")),
    }
}

/// « math.sqrt » → « sqrt ».
fn short(n: &str) -> &str {
    n.rsplit('.').next().unwrap_or(n)
}

// --- comparaisons -----------------------------------------------------------

#[derive(Clone, Copy)]
enum Num {
    I(i64),
    F(f64),
}
impl Num {
    fn f(self) -> f64 {
        match self {
            Num::I(i) => i as f64,
            Num::F(f) => f,
        }
    }
}
fn num_of(v: &Value) -> Option<Num> {
    match v {
        Value::Int(i) => Some(Num::I(*i)),
        Value::Bool(b) => Some(Num::I(*b as i64)),
        Value::Float(f) => Some(Num::F(*f)),
        _ => None,
    }
}

pub fn py_eq(a: &Value, b: &Value) -> bool {
    eq_d(a, b, 0)
}

fn eq_d(a: &Value, b: &Value, d: usize) -> bool {
    use Value as V;
    if d > 200 {
        return false;
    }
    if let (Some(x), Some(y)) = (num_of(a), num_of(b)) {
        return match (x, y) {
            (Num::I(x), Num::I(y)) => x == y,
            (x, y) => x.f() == y.f(),
        };
    }
    let seq = |x: &[Value], y: &[Value]| {
        x.len() == y.len() && x.iter().zip(y).all(|(a, b)| eq_d(a, b, d + 1))
    };
    match (a, b) {
        (V::None, V::None) => true,
        (V::Str(x), V::Str(y)) => x == y,
        (V::List(x), V::List(y)) => Rc::ptr_eq(x, y) || seq(&x.borrow(), &y.borrow()),
        (V::Tuple(x), V::Tuple(y)) => seq(x, y),
        (V::Dict(x), V::Dict(y)) => {
            Rc::ptr_eq(x, y) || {
                let (x, y) = (x.borrow(), y.borrow());
                x.len() == y.len()
                    && x.keys
                        .iter()
                        .zip(&x.vals)
                        .all(|(k, v)| matches!(y.get(k), Ok(Some(w)) if eq_d(v, &w, d + 1)))
            }
        }
        (V::Range(a, b, c), V::Range(x, y, z)) => (a, b, c) == (x, y, z),
        (V::Builtin(x), V::Builtin(y)) => x == y,
        (V::Module(x), V::Module(y)) => x == y,
        (V::Func(x), V::Func(y)) => Rc::ptr_eq(x, y),
        _ => false,
    }
}

/// Ordre de Python (`None` pour des décimaux non comparables, comme nan).
pub fn py_cmp(a: &Value, b: &Value) -> R<Option<Ordering>> {
    cmp_d(a, b, 0)
}

fn cmp_d(a: &Value, b: &Value, d: usize) -> R<Option<Ordering>> {
    if d > 200 {
        return fail("structure trop imbriquée pour être comparée");
    }
    if let (Some(x), Some(y)) = (num_of(a), num_of(b)) {
        return Ok(match (x, y) {
            (Num::I(x), Num::I(y)) => Some(x.cmp(&y)),
            (x, y) => x.f().partial_cmp(&y.f()),
        });
    }
    let seq = |x: &[Value], y: &[Value]| -> R<Option<Ordering>> {
        for (a, b) in x.iter().zip(y) {
            if !eq_d(a, b, d + 1) {
                return cmp_d(a, b, d + 1);
            }
        }
        Ok(Some(x.len().cmp(&y.len())))
    };
    match (a, b) {
        (Value::Str(x), Value::Str(y)) => Ok(Some(x.cmp(y))),
        (Value::List(x), Value::List(y)) => seq(&x.borrow(), &y.borrow()),
        (Value::Tuple(x), Value::Tuple(y)) => seq(x, y),
        _ => fail(format!(
            "impossible de comparer {} et {} (avec <, >, <= ou >=)",
            type_desc(a),
            type_desc(b)
        )),
    }
}

fn compare(op: Cmp, a: &Value, b: &Value) -> R<bool> {
    use Ordering::*;
    Ok(match op {
        Cmp::Eq => py_eq(a, b),
        Cmp::Ne => !py_eq(a, b),
        Cmp::Lt => py_cmp(a, b)? == Some(Less),
        Cmp::Le => matches!(py_cmp(a, b)?, Some(Less | Equal)),
        Cmp::Gt => py_cmp(a, b)? == Some(Greater),
        Cmp::Ge => matches!(py_cmp(a, b)?, Some(Greater | Equal)),
        Cmp::In => contains(b, a)?,
        Cmp::NotIn => !contains(b, a)?,
        Cmp::Is => same(a, b),
        Cmp::IsNot => !same(a, b),
    })
}

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::List(x), Value::List(y)) => Rc::ptr_eq(x, y),
        (Value::Dict(x), Value::Dict(y)) => Rc::ptr_eq(x, y),
        (Value::Tuple(x), Value::Tuple(y)) => Rc::ptr_eq(x, y),
        (Value::None, Value::None) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Int(x), Value::Int(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        _ => false,
    }
}

fn contains(container: &Value, item: &Value) -> R<bool> {
    Ok(match container {
        Value::Str(s) => match item {
            Value::Str(x) => s.contains(&**x),
            v => {
                return fail(format!(
                    "« in » avec un texte : on ne peut chercher qu'un texte, pas {}",
                    type_desc(v)
                ))
            }
        },
        Value::List(l) => l.borrow().iter().any(|x| py_eq(x, item)),
        Value::Tuple(t) => t.iter().any(|x| py_eq(x, item)),
        Value::Dict(d) => d.borrow().get(item)?.is_some(),
        Value::Range(a, b, s) => match num_of(item) {
            Some(Num::I(i)) => {
                let k = (i as i128 - *a as i128) / *s as i128;
                (i as i128 - *a as i128) % *s as i128 == 0
                    && k >= 0
                    && (k as u64) < range_len(*a, *b, *s)
            }
            _ => false,
        },
        v => {
            return fail(format!(
                "on ne peut pas chercher dans {} avec « in »",
                type_desc(v)
            ))
        }
    })
}

/// Tri fusion stable qui ne panique jamais (le tri de la bibliothèque standard
/// peut paniquer si la comparaison n'est pas un ordre total).
fn merge_sort(mut v: Vec<Value>, reverse: bool) -> R<Vec<Value>> {
    if v.len() <= 1 {
        return Ok(v);
    }
    let right = v.split_off(v.len() / 2);
    let (l, r) = (merge_sort(v, reverse)?, merge_sort(right, reverse)?);
    let mut out = Vec::with_capacity(l.len() + r.len());
    let (mut li, mut ri) = (l.into_iter().peekable(), r.into_iter().peekable());
    while let (Some(a), Some(b)) = (li.peek(), ri.peek()) {
        let mut o = py_cmp(b, a)?.unwrap_or(Ordering::Equal);
        if reverse {
            o = o.reverse();
        }
        let next = if o == Ordering::Less {
            ri.next()
        } else {
            li.next()
        };
        out.extend(next);
    }
    out.extend(li);
    out.extend(ri);
    Ok(out)
}

// --- formats ------------------------------------------------------------------

fn trim_zeros(s: String) -> String {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

/// Format « g » : `p` chiffres significatifs.
fn fmt_g(x: f64, p: usize) -> String {
    if x == 0.0 || !x.is_finite() {
        return if x == 0.0 { "0".into() } else { fmt_float(x) };
    }
    let p = p.max(1);
    let s = format!("{:.*e}", p - 1, x);
    let exp: i32 = s
        .split_once('e')
        .and_then(|(_, e)| e.parse().ok())
        .unwrap_or(0);
    if exp < -4 || exp >= p as i32 {
        let (m, _) = s.split_once('e').unwrap_or((&s, ""));
        format!(
            "{}e{}{:02}",
            trim_zeros(m.to_string()),
            if exp < 0 { '-' } else { '+' },
            exp.abs()
        )
    } else {
        trim_zeros(format!("{:.*}", (p as i32 - 1 - exp).max(0) as usize, x))
    }
}

/// Mini-langage de format de Python : `[[remplissage]alignement][signe][0][largeur][,][.précision][type]`.
pub fn format_spec(v: &Value, spec: &str) -> R<String> {
    let c: Vec<char> = spec.chars().collect();
    let bad = || fail(format!("format « {spec} » non reconnu"));
    let mut i = 0;
    let (mut fill, mut align) = (' ', None);
    if c.len() >= 2 && "<>^=".contains(c[1]) {
        (fill, align, i) = (c[0], Some(c[1]), 2);
    } else if !c.is_empty() && "<>^=".contains(c[0]) {
        (align, i) = (Some(c[0]), 1);
    }
    let mut sign = '-';
    if i < c.len() && "+- ".contains(c[i]) {
        sign = c[i];
        i += 1;
    }
    if i < c.len() && c[i] == '0' {
        if align.is_none() {
            (fill, align) = ('0', Some('='));
        }
        i += 1;
    }
    let mut width = 0usize;
    while i < c.len() && c[i].is_ascii_digit() {
        width = (width * 10 + c[i] as usize - '0' as usize).min(10_000);
        i += 1;
    }
    let group = i < c.len() && (c[i] == ',' || c[i] == '_');
    if group {
        i += 1;
    }
    let mut prec = None;
    if i < c.len() && c[i] == '.' {
        i += 1;
        let mut p = 0usize;
        while i < c.len() && c[i].is_ascii_digit() {
            p = (p * 10 + c[i] as usize - '0' as usize).min(100);
            i += 1;
        }
        prec = Some(p);
    }
    let ty = c.get(i).copied();
    if i + 1 < c.len() {
        return bad();
    }
    let is_num = num_of(v).is_some();
    let float_of = |v: &Value| match num_of(v) {
        Some(n) => Ok(n.f()),
        None => fail(format!(
            "le format « {spec} » attend un nombre, pas {}",
            type_desc(v)
        )),
    };
    let mut body = match ty {
        Some('f' | 'F') => {
            let x = float_of(v)?;
            if x.is_finite() {
                format!("{:.*}", prec.unwrap_or(6), x)
            } else {
                fmt_float(x)
            }
        }
        Some('%') => format!("{:.*}%", prec.unwrap_or(6), float_of(v)? * 100.0),
        Some('e' | 'E') => sci(&format!("{:.*e}", prec.unwrap_or(6), float_of(v)?)),
        Some('g' | 'G') => fmt_g(float_of(v)?, prec.unwrap_or(6)),
        Some('d') => match v {
            Value::Int(_) | Value::Bool(_) => match num_of(v) {
                Some(Num::I(i)) => i.to_string(),
                _ => return bad(),
            },
            _ => {
                return fail(format!(
                    "le format « d » attend un nombre entier, pas {}",
                    type_desc(v)
                ))
            }
        },
        Some('x' | 'b' | 'o') => match num_of(v) {
            Some(Num::I(i)) => {
                let a = i.unsigned_abs();
                let s = match ty {
                    Some('x') => format!("{a:x}"),
                    Some('b') => format!("{a:b}"),
                    _ => format!("{a:o}"),
                };
                if i < 0 {
                    format!("-{s}")
                } else {
                    s
                }
            }
            _ => {
                return fail(format!(
                    "ce format attend un nombre entier, pas {}",
                    type_desc(v)
                ))
            }
        },
        Some('s') | None => match (v, prec) {
            (Value::Float(x), Some(p)) => fmt_g(*x, p),
            (Value::Str(s), Some(p)) => s.chars().take(p).collect(),
            _ => to_str(v),
        },
        Some(_) => return bad(),
    };
    if is_num {
        if group {
            let neg = body.starts_with('-');
            let digits: String = body.trim_start_matches('-').to_string();
            let (int, rest) = match digits.find(|c: char| !c.is_ascii_digit()) {
                Some(k) => digits.split_at(k),
                None => (digits.as_str(), ""),
            };
            let mut g = String::new();
            for (k, ch) in int.chars().enumerate() {
                if k > 0 && (int.len() - k) % 3 == 0 {
                    g.push(',');
                }
                g.push(ch);
            }
            body = format!("{}{g}{rest}", if neg { "-" } else { "" });
        }
        if !body.starts_with('-') {
            match sign {
                '+' => body.insert(0, '+'),
                ' ' => body.insert(0, ' '),
                _ => {}
            }
        }
    }
    let len = body.chars().count();
    if width <= len {
        return Ok(body);
    }
    let pad = width - len;
    let fills = |n: usize| fill.to_string().repeat(n);
    Ok(match align.unwrap_or(if is_num { '>' } else { '<' }) {
        '<' => body + &fills(pad),
        '^' => format!("{}{body}{}", fills(pad / 2), fills(pad - pad / 2)),
        '=' if body.starts_with(['-', '+', ' ']) => {
            let (s, rest) = body.split_at(1);
            format!("{s}{}{rest}", fills(pad))
        }
        _ => fills(pad) + &body,
    })
}

// ---------------------------------------------------------------------------
// Tortue
// ---------------------------------------------------------------------------

pub struct Turtle {
    pub x: f64,
    pub y: f64,
    /// Cap en degrés : 0 = vers la droite, sens inverse des aiguilles d'une montre.
    pub heading: f64,
    pub down: bool,
    pub color: u32,
    pub width: f32,
    pub segs: Vec<TurtleSeg>,
}

impl Default for Turtle {
    fn default() -> Self {
        Turtle {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
            down: true,
            color: 0,
            width: 1.0,
            segs: Vec::new(),
        }
    }
}

impl Turtle {
    fn line_to(&mut self, nx: f64, ny: f64) -> R<()> {
        if !nx.is_finite() || !ny.is_finite() || nx.abs() > 1e9 || ny.abs() > 1e9 {
            return fail("la tortue est partie beaucoup trop loin (coordonnées invalides)");
        }
        if self.down {
            if self.segs.len() >= MAX_SEGS {
                return fail("le dessin contient trop de traits");
            }
            self.segs.push(TurtleSeg {
                from: [self.x as f32, self.y as f32],
                to: [nx as f32, ny as f32],
                color: self.color,
                width: self.width,
            });
        }
        self.x = nx;
        self.y = ny;
        Ok(())
    }
    fn go(&mut self, d: f64) -> R<()> {
        let a = self.heading.to_radians();
        self.line_to(self.x + d * a.cos(), self.y + d * a.sin())
    }
    /// Cercle approché par des segments, comme le module turtle de Python.
    fn circle(&mut self, r: f64, extent: f64) -> R<()> {
        if !r.is_finite() || !extent.is_finite() {
            return fail("circle() attend des nombres");
        }
        let frac = extent.abs() / 360.0;
        let steps = 1 + ((11.0 + r.abs() / 6.0).min(59.0) * frac).min(10_000.0) as usize;
        let mut w = extent / steps as f64;
        let mut w2 = 0.5 * w;
        let mut l = 2.0 * r * w2.to_radians().sin();
        if r < 0.0 {
            (l, w, w2) = (-l, -w, -w2);
        }
        self.heading += w2;
        for _ in 0..steps {
            self.go(l)?;
            self.heading += w;
        }
        self.heading -= w2;
        Ok(())
    }
}

fn named_color(s: &str) -> Option<u32> {
    Some(match s {
        "black" | "noir" => 0x000000,
        "white" | "blanc" => 0xffffff,
        "red" | "rouge" => 0xff0000,
        "green" | "vert" => 0x008000,
        "blue" | "bleu" => 0x0000ff,
        "yellow" | "jaune" => 0xffff00,
        "orange" => 0xffa500,
        "purple" | "violet" => 0x800080,
        "pink" | "rose" => 0xffc0cb,
        "brown" | "marron" => 0xa52a2a,
        "gray" | "grey" | "gris" => 0x808080,
        "cyan" => 0x00ffff,
        "magenta" => 0xff00ff,
        "gold" | "or" => 0xffd700,
        "lime" => 0x00ff00,
        "navy" => 0x000080,
        "turquoise" => 0x40e0d0,
        "darkgreen" => 0x006400,
        "darkblue" => 0x00008b,
        "darkred" => 0x8b0000,
        "lightblue" => 0xadd8e6,
        "lightgreen" => 0x90ee90,
        "indigo" => 0x4b0082,
        "beige" => 0xf5f5dc,
        _ => return None,
    })
}

fn parse_color(args: &[Value]) -> R<u32> {
    let rgb = |vals: &[Value]| -> R<u32> {
        let mut f = [0.0; 3];
        for (k, v) in vals.iter().enumerate().take(3) {
            f[k] = match num_of(v) {
                Some(n) => n.f(),
                None => return fail("une couleur (r, g, b) s'écrit avec trois nombres"),
            };
        }
        let scale = if f.iter().all(|x| *x <= 1.0) {
            255.0
        } else {
            1.0
        };
        let c = |x: f64| (x * scale).round().clamp(0.0, 255.0) as u32;
        Ok(c(f[0]) << 16 | c(f[1]) << 8 | c(f[2]))
    };
    match args {
        [Value::Str(s)] => {
            let t = s.trim().to_lowercase();
            if let Some(c) = named_color(&t) {
                return Ok(c);
            }
            if let Some(h) = t.strip_prefix('#') {
                let ok = h.chars().all(|c| c.is_ascii_hexdigit());
                if ok && h.len() == 6 {
                    return Ok(u32::from_str_radix(h, 16).unwrap_or(0));
                }
                if ok && h.len() == 3 {
                    let v = u32::from_str_radix(h, 16).unwrap_or(0);
                    let (r, g, b) = (v >> 8 & 0xf, v >> 4 & 0xf, v & 0xf);
                    return Ok((r * 17) << 16 | (g * 17) << 8 | (b * 17));
                }
            }
            fail(format!(
                "couleur « {s} » inconnue (essaie \"red\", \"bleu\" ou \"#ff8800\")"
            ))
        }
        [Value::Tuple(t)] if t.len() == 3 => rgb(t),
        [Value::List(l)] if l.borrow().len() == 3 => rgb(&l.borrow()),
        [a, _] => parse_color(std::slice::from_ref(a)),
        [_, _, _] => rgb(args),
        _ => fail("couleur incorrecte : écris par exemple color(\"red\")"),
    }
}

// ---------------------------------------------------------------------------
// Interpréteur
// ---------------------------------------------------------------------------

struct Frame {
    vars: HashMap<String, Value>,
    def: Rc<FuncDef>,
}

enum Ctl {
    Normal,
    Break,
    Continue,
    Return(Value),
}

pub struct Interp {
    globals: HashMap<String, Value>,
    frames: Vec<Frame>,
    pub out: String,
    inputs: VecDeque<String>,
    pub steps: u64,
    pub turtle: Turtle,
    rng: u64,
}

/// Exécute le corps d'une boucle et propage break / return.
macro_rules! body {
    ($self:ident, $b:expr) => {
        match $self.block($b)? {
            Ctl::Break => break,
            Ctl::Return(v) => return Ok(Ctl::Return(v)),
            _ => {}
        }
    };
}

fn nargs(f: &str, args: &[Value], min: usize, max: usize) -> R<()> {
    let n = args.len();
    if n < min || n > max {
        let attendu = if min == max {
            format!("{min}")
        } else {
            format!("entre {min} et {max}")
        };
        return fail(format!(
            "{f}() attend {attendu} argument(s), mais en a reçu {n}"
        ));
    }
    Ok(())
}

fn no_kw(f: &str, kws: &[(String, Value)]) -> R<()> {
    match kws.first() {
        Some((k, _)) => fail(format!("{f}() n'accepte pas l'argument nommé « {k} »")),
        None => Ok(()),
    }
}

fn take_kw(kws: &mut Vec<(String, Value)>, name: &str) -> Option<Value> {
    let i = kws.iter().position(|(k, _)| k == name)?;
    Some(kws.remove(i).1)
}

fn as_f64(f: &str, v: &Value) -> R<f64> {
    match num_of(v) {
        Some(n) => Ok(n.f()),
        None => fail(format!("{f}() attend un nombre, pas {}", type_desc(v))),
    }
}

fn as_int(f: &str, v: &Value) -> R<i64> {
    match v {
        Value::Int(i) => Ok(*i),
        Value::Bool(b) => Ok(*b as i64),
        Value::Float(_) => fail(format!(
            "{f}() attend un nombre entier, pas un nombre décimal : utilise int(...)"
        )),
        _ => fail(format!(
            "{f}() attend un nombre entier, pas {}",
            type_desc(v)
        )),
    }
}

/// Décimal → entier (troncature), avec contrôle de la plage.
fn f2i(x: f64) -> R<i64> {
    if !x.is_finite() {
        return fail("impossible de convertir l'infini ou nan en nombre entier");
    }
    if x.abs() >= 9.2e18 {
        return fail(OVERFLOW);
    }
    Ok(x as i64)
}

/// Indice Python (négatifs acceptés) → position dans [0, len).
fn norm_index(len: usize, i: &Value, what: &str) -> R<usize> {
    let k = match i {
        Value::Int(k) => *k,
        Value::Bool(b) => *b as i64,
        _ => {
            return fail(format!(
                "l'indice doit être un nombre entier, pas {}",
                type_desc(i)
            ))
        }
    };
    let kk = if k < 0 {
        k as i128 + len as i128
    } else {
        k as i128
    };
    if kk < 0 || kk >= len as i128 {
        let lieu = match what {
            "liste" => "de la liste",
            "chaîne" => "de la chaîne",
            "tuple" => "du tuple",
            _ => "des limites",
        };
        let detail = if len == 0 {
            format!("la {what} est vide")
        } else {
            format!(
                "indice {k} demandé, mais les indices vont de 0 à {}",
                len - 1
            )
        };
        return fail(format!("indice hors {lieu} ({detail})"));
    }
    Ok(kk as usize)
}

/// Positions d'une tranche `[lo:hi:step]` sur une séquence de longueur `len`.
fn slice_indices(len: usize, lo: &Value, hi: &Value, step: &Value) -> R<Vec<usize>> {
    let opt = |v: &Value| -> R<Option<i128>> {
        match v {
            Value::None => Ok(None),
            Value::Int(i) => Ok(Some(*i as i128)),
            Value::Bool(b) => Ok(Some(*b as i128)),
            _ => fail(format!(
                "les bornes d'une tranche doivent être des entiers, pas {}",
                type_desc(v)
            )),
        }
    };
    let n = len as i128;
    let st = opt(step)?.unwrap_or(1);
    if st == 0 {
        return fail("le pas d'une tranche ne peut pas être 0");
    }
    let fix = |x: Option<i128>, def: i128, lo_b: i128, hi_b: i128| match x {
        None => def,
        Some(x) => (if x < 0 { x + n } else { x }).clamp(lo_b, hi_b),
    };
    let mut out = Vec::new();
    if st > 0 {
        let (mut a, b) = (fix(opt(lo)?, 0, 0, n), fix(opt(hi)?, n, 0, n));
        while a < b {
            out.push(a as usize);
            a += st;
        }
    } else {
        let (mut a, b) = (
            fix(opt(lo)?, n - 1, -1, n - 1),
            fix(opt(hi)?, -1, -1, n - 1),
        );
        while a > b {
            out.push(a as usize);
            a += st;
        }
    }
    Ok(out)
}

fn not_iterable(v: &Value) -> String {
    let hint = if matches!(v, Value::Int(_)) {
        " (pour répéter n fois, écris for i in range(n))"
    } else {
        ""
    };
    format!(
        "{} n'est pas itérable : on ne peut pas le parcourir avec for{hint}",
        type_desc(v)
    )
}

fn module(m: &str) -> R<&'static str> {
    match m {
        "math" => Ok("math"),
        "random" => Ok("random"),
        "turtle" => Ok("turtle"),
        _ => fail(format!("le module « {m} » n'est pas disponible ici (modules disponibles : math, random, turtle)")),
    }
}

fn module_list(m: &str) -> &'static [&'static str] {
    match m {
        "math" => MATH,
        "random" => RANDOM,
        _ => TURTLE,
    }
}

fn module_attr(m: &str, name: &str) -> R<Value> {
    if m == "math" {
        let c = match name {
            "pi" => Some(std::f64::consts::PI),
            "e" => Some(std::f64::consts::E),
            "tau" => Some(std::f64::consts::TAU),
            "inf" => Some(f64::INFINITY),
            _ => None,
        };
        if let Some(c) = c {
            return Ok(Value::Float(c));
        }
    }
    match module_list(m).iter().find(|q| short(q) == name) {
        Some(q) => Ok(Value::Builtin(q)),
        None => fail(format!("le module « {m} » ne contient pas « {name} »")),
    }
}

fn type_error(op: Bin, a: &Value, b: &Value) -> String {
    let verb = match op {
        Bin::Add => "d'additionner",
        Bin::Sub => "de soustraire",
        Bin::Mul => "de multiplier",
        Bin::Div | Bin::FloorDiv => "de diviser",
        Bin::Mod => "d'utiliser « % » avec",
        Bin::Pow => "d'utiliser « ** » avec",
    };
    let mut m = format!("impossible {verb} {} et {}", type_desc(a), type_desc(b));
    let (sa, sb) = (matches!(a, Value::Str(_)), matches!(b, Value::Str(_)));
    let (na, nb) = (num_of(a).is_some(), num_of(b).is_some());
    if (sa && nb) || (na && sb) {
        if op == Bin::Add {
            m.push_str(" : pour coller un nombre à un texte, convertis-le avec str(...) ou utilise une f-string");
        } else {
            m.push_str(" (input() renvoie toujours un texte : écris int(input(...)) pour obtenir un nombre)");
        }
    }
    m
}

fn int_op(op: Bin, a: i64, b: i64) -> R<Value> {
    let of = || Fault::new(OVERFLOW);
    Ok(match op {
        Bin::Add => Value::Int(a.checked_add(b).ok_or_else(of)?),
        Bin::Sub => Value::Int(a.checked_sub(b).ok_or_else(of)?),
        Bin::Mul => Value::Int(a.checked_mul(b).ok_or_else(of)?),
        Bin::Div => {
            if b == 0 {
                return fail(ZERO_DIV);
            }
            Value::Float(a as f64 / b as f64)
        }
        Bin::FloorDiv => {
            if b == 0 {
                return fail(ZERO_DIV);
            }
            let q = a.checked_div(b).ok_or_else(of)?;
            let r = a.checked_rem(b).unwrap_or(0);
            Value::Int(if r != 0 && ((r < 0) != (b < 0)) {
                q - 1
            } else {
                q
            })
        }
        Bin::Mod => {
            if b == 0 {
                return fail(ZERO_DIV);
            }
            let r = a.checked_rem(b).unwrap_or(0);
            Value::Int(if r != 0 && ((r < 0) != (b < 0)) {
                r + b
            } else {
                r
            })
        }
        Bin::Pow => {
            if b < 0 {
                if a == 0 {
                    return fail(
                        "0 ne peut pas être élevé à une puissance négative (division par zéro)",
                    );
                }
                Value::Float((a as f64).powf(b as f64))
            } else if a == 0 || a == 1 {
                Value::Int(if b == 0 { 1 } else { a })
            } else if a == -1 {
                Value::Int(if b % 2 == 0 { 1 } else { -1 })
            } else {
                let e = u32::try_from(b).map_err(|_| of())?;
                Value::Int(a.checked_pow(e).ok_or_else(of)?)
            }
        }
    })
}

fn float_op(op: Bin, a: f64, b: f64) -> R<Value> {
    Ok(Value::Float(match op {
        Bin::Add => a + b,
        Bin::Sub => a - b,
        Bin::Mul => a * b,
        Bin::Div | Bin::FloorDiv | Bin::Mod if b == 0.0 => return fail(ZERO_DIV),
        Bin::Div => a / b,
        Bin::FloorDiv => (a / b).floor(),
        Bin::Mod => {
            let r = a % b;
            if r != 0.0 && ((r < 0.0) != (b < 0.0)) {
                r + b
            } else {
                r
            }
        }
        Bin::Pow => {
            if a < 0.0 && b.fract() != 0.0 {
                return fail("puissance impossible : un nombre négatif ne peut pas être élevé à une puissance non entière");
            }
            if a == 0.0 && b < 0.0 {
                return fail(
                    "0 ne peut pas être élevé à une puissance négative (division par zéro)",
                );
            }
            let r = a.powf(b);
            if r.is_infinite() && a.is_finite() && b.is_finite() {
                return fail("nombre trop grand (dépassement de capacité)");
            }
            r
        }
    }))
}

impl Interp {
    pub fn new(inputs: &[String]) -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x5eed);
        Interp {
            globals: HashMap::new(),
            frames: Vec::new(),
            out: String::new(),
            inputs: inputs.iter().cloned().collect(),
            steps: 0,
            turtle: Turtle::default(),
            rng: seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    pub fn exec_program(&mut self, prog: &[Stmt]) -> R<()> {
        self.block(prog).map(|_| ())
    }

    // --- garde-fous -------------------------------------------------------

    fn charge(&mut self, n: u64) -> R<()> {
        self.steps = self.steps.saturating_add(n);
        if self.steps > MAX_STEPS {
            return fail(TOO_LONG);
        }
        Ok(())
    }
    fn check_len(&mut self, n: usize) -> R<()> {
        if n > MAX_LEN {
            return fail("liste trop grande (plus de 2 millions d'éléments)");
        }
        self.charge(n as u64 / 8)
    }
    fn check_str(&mut self, n: usize) -> R<()> {
        if n > MAX_STR {
            return fail("texte trop long (plus de 10 millions de caractères)");
        }
        self.charge(n as u64 / 64)
    }
    fn write(&mut self, s: &str) -> R<()> {
        if self.out.len() + s.len() > MAX_OUTPUT {
            return fail("la sortie est trop longue (plus de 100 000 caractères) : le programme a été arrêté");
        }
        self.out.push_str(s);
        Ok(())
    }

    // --- variables --------------------------------------------------------

    fn get_var(&self, n: &str) -> R<Value> {
        if let Some(f) = self.frames.last() {
            if !f.def.globals.contains(n) {
                if let Some(v) = f.vars.get(n) {
                    return Ok(v.clone());
                }
                if f.def.locals.contains(n) {
                    return fail(format!(
                        "la variable « {n} » est utilisée dans la fonction « {} » avant d'avoir reçu une valeur \
                         (si c'est une variable du programme principal, ajoute « global {n} » au début de la fonction)",
                        f.def.name
                    ));
                }
            }
        }
        if let Some(v) = self.globals.get(n) {
            return Ok(v.clone());
        }
        if let Some(b) = BUILTINS.iter().find(|b| **b == n) {
            return Ok(Value::Builtin(b));
        }
        fail(undefined_msg(n))
    }

    fn set_var(&mut self, n: &str, v: Value) {
        if let Some(f) = self.frames.last_mut() {
            if !f.def.globals.contains(n) {
                f.vars.insert(n.to_string(), v);
                return;
            }
        }
        self.globals.insert(n.to_string(), v);
    }

    /// Valeur d'un nom dans la portée courante seulement (sans repli).
    fn scope_get(&self, n: &str) -> Option<Value> {
        match self.frames.last() {
            Some(f) if !f.def.globals.contains(n) => f.vars.get(n).cloned(),
            _ => self.globals.get(n).cloned(),
        }
    }

    fn scope_remove(&mut self, n: &str) -> Option<Value> {
        match self.frames.last_mut() {
            Some(f) if !f.def.globals.contains(n) => f.vars.remove(n),
            _ => self.globals.remove(n),
        }
    }

    fn assign(&mut self, t: &Expr, v: Value) -> R<()> {
        match t {
            Expr::Name(n) => {
                self.set_var(n, v);
                Ok(())
            }
            Expr::Index(obj, idx) => {
                let o = self.eval(obj)?;
                if let Expr::Slice(..) = **idx {
                    return fail(
                        "modifier une tranche (liste[a:b] = ...) n'est pas pris en charge",
                    );
                }
                let i = self.eval(idx)?;
                self.set_item(&o, i, v)
            }
            Expr::Tuple(ts) | Expr::List(ts) => {
                let items = self.items_of(&v)?;
                if items.len() != ts.len() {
                    return fail(format!(
                        "impossible de répartir {} valeur(s) dans {} variable(s)",
                        items.len(),
                        ts.len()
                    ));
                }
                for (t, x) in ts.iter().zip(items) {
                    self.assign(t, x)?;
                }
                Ok(())
            }
            _ => fail("affectation impossible"),
        }
    }

    fn set_item(&mut self, o: &Value, i: Value, v: Value) -> R<()> {
        match o {
            Value::List(l) => {
                let len = l.borrow().len();
                let k = norm_index(len, &i, "liste")?;
                let old = std::mem::replace(&mut l.borrow_mut()[k], v);
                drop(old);
                Ok(())
            }
            Value::Dict(d) => {
                let mut d = d.borrow_mut();
                d.set(i, v)
            }
            Value::Str(_) => fail("on ne peut pas modifier une lettre d'un texte (les chaînes str ne sont pas modifiables)"),
            Value::Tuple(_) => fail("on ne peut pas modifier un élément d'un tuple (un tuple n'est pas modifiable)"),
            _ => fail(format!("on ne peut pas modifier un élément de {}", type_desc(o))),
        }
    }

    fn get_item(&mut self, o: &Value, i: &Value) -> R<Value> {
        match o {
            Value::List(l) => {
                let l = l.borrow();
                Ok(l[norm_index(l.len(), i, "liste")?].clone())
            }
            Value::Tuple(t) => Ok(t[norm_index(t.len(), i, "tuple")?].clone()),
            Value::Str(s) => {
                let k = norm_index(s.chars().count(), i, "chaîne")?;
                Ok(s.chars()
                    .nth(k)
                    .map(|c| Value::str(c.encode_utf8(&mut [0; 4])))
                    .unwrap_or(Value::None))
            }
            Value::Dict(d) => match d.borrow().get(i)? {
                Some(v) => Ok(v),
                None => fail(format!(
                    "la clé {} n'existe pas dans le dictionnaire",
                    repr(i)
                )),
            },
            Value::Range(a, b, s) => {
                let n = range_len(*a, *b, *s);
                let k = norm_index(n.min(usize::MAX as u64) as usize, i, "range")?;
                Ok(Value::Int((*a as i128 + k as i128 * *s as i128) as i64))
            }
            _ => fail(format!("{} ne peut pas être indexé avec [ ]", type_desc(o))),
        }
    }

    fn get_slice(&mut self, o: &Value, lo: &Value, hi: &Value, st: &Value) -> R<Value> {
        Ok(match o {
            Value::List(l) => {
                let l = l.borrow();
                Value::list(
                    slice_indices(l.len(), lo, hi, st)?
                        .into_iter()
                        .map(|k| l[k].clone())
                        .collect(),
                )
            }
            Value::Tuple(t) => Value::tuple(
                slice_indices(t.len(), lo, hi, st)?
                    .into_iter()
                    .map(|k| t[k].clone())
                    .collect(),
            ),
            Value::Str(s) => {
                let cs: Vec<char> = s.chars().collect();
                let r: String = slice_indices(cs.len(), lo, hi, st)?
                    .into_iter()
                    .map(|k| cs[k])
                    .collect();
                Value::str(&r)
            }
            Value::Range(..) => {
                let v = self.items_of(o)?;
                let r: Vec<Value> = slice_indices(v.len(), lo, hi, st)?
                    .into_iter()
                    .map(|k| v[k].clone())
                    .collect();
                Value::list(r)
            }
            _ => {
                return fail(format!(
                    "on ne peut pas prendre une tranche de {}",
                    type_desc(o)
                ))
            }
        })
    }

    fn del(&mut self, t: &Expr) -> R<()> {
        match t {
            Expr::Name(n) => match self.scope_remove(n) {
                Some(_) => Ok(()),
                None => fail(undefined_msg(n)),
            },
            Expr::Index(obj, idx) => {
                let o = self.eval(obj)?;
                let i = self.eval(idx)?;
                match &o {
                    Value::List(l) => {
                        let len = l.borrow().len();
                        let k = norm_index(len, &i, "liste")?;
                        let old = l.borrow_mut().remove(k);
                        drop(old);
                        Ok(())
                    }
                    Value::Dict(d) => {
                        let old = d.borrow_mut().remove(&i)?;
                        match old {
                            Some(_) => Ok(()),
                            None => fail(format!(
                                "la clé {} n'existe pas dans le dictionnaire",
                                repr(&i)
                            )),
                        }
                    }
                    _ => fail(format!(
                        "on ne peut pas supprimer un élément de {}",
                        type_desc(&o)
                    )),
                }
            }
            _ => fail("del s'utilise avec une variable ou un élément"),
        }
    }

    /// Tous les éléments d'un itérable.
    fn items_of(&mut self, v: &Value) -> R<Vec<Value>> {
        Ok(match v {
            Value::List(l) => l.borrow().clone(),
            Value::Tuple(t) => t.0.clone(),
            Value::Str(s) => s
                .chars()
                .map(|c| Value::str(c.encode_utf8(&mut [0; 4])))
                .collect(),
            Value::Dict(d) => d.borrow().keys.clone(),
            Value::Range(a, b, st) => {
                let n = range_len(*a, *b, *st);
                if n > MAX_LEN as u64 {
                    return fail("range trop grand pour être transformé en liste (plus de 2 millions d'éléments)");
                }
                self.charge(n / 8)?;
                (0..n)
                    .map(|k| Value::Int((*a as i128 + k as i128 * *st as i128) as i64))
                    .collect()
            }
            _ => return fail(not_iterable(v)),
        })
    }

    // --- instructions -----------------------------------------------------

    fn block(&mut self, body: &[Stmt]) -> R<Ctl> {
        for s in body {
            match self.exec(s)? {
                Ctl::Normal => {}
                c => return Ok(c),
            }
        }
        Ok(Ctl::Normal)
    }

    fn exec(&mut self, s: &Stmt) -> R<Ctl> {
        self.exec_inner(s).map_err(|mut f| {
            if f.line == 0 {
                f.line = s.line;
            }
            f
        })
    }

    fn exec_inner(&mut self, s: &Stmt) -> R<Ctl> {
        self.charge(1)?;
        match &s.k {
            S::Expr(e) => {
                self.eval(e)?;
            }
            S::Assign(ts, e) => {
                let v = self.eval(e)?;
                for t in ts {
                    self.assign(t, v.clone())?;
                }
            }
            S::Aug(t, op, e) => self.aug(t, *op, e)?,
            S::If(brs, els) => {
                for (c, b) in brs {
                    let cv = self.eval(c)?;
                    if truthy(&cv) {
                        return self.block(b);
                    }
                }
                return self.block(els);
            }
            S::While(c, b) => loop {
                let cv = self.eval(c)?;
                if !truthy(&cv) {
                    break;
                }
                body!(self, b);
                self.charge(1)?;
            },
            S::For(t, it, b) => {
                let iv = self.eval(it)?;
                return self.for_loop(t, iv, b);
            }
            S::Break => return Ok(Ctl::Break),
            S::Continue => return Ok(Ctl::Continue),
            S::Pass | S::Global(_) => {}
            S::Return(e) => {
                let v = match e {
                    Some(e) => self.eval(e)?,
                    None => Value::None,
                };
                return Ok(Ctl::Return(v));
            }
            S::Def(f) => {
                let mut defaults = Vec::with_capacity(f.params.len());
                for (_, d) in &f.params {
                    defaults.push(match d {
                        Some(e) => Some(self.eval(e)?),
                        None => None,
                    });
                }
                self.set_var(
                    &f.name,
                    Value::Func(Rc::new(Closure {
                        def: f.clone(),
                        defaults,
                    })),
                );
            }
            S::Import(v) => {
                for (m, a) in v {
                    let mv = module(m)?;
                    self.set_var(a.as_deref().unwrap_or(m), Value::Module(mv));
                }
            }
            S::FromImport(m, names) => {
                let mv = module(m)?;
                if names.is_empty() {
                    for q in module_list(mv) {
                        self.set_var(short(q), Value::Builtin(q));
                    }
                    if mv == "math" {
                        for c in ["pi", "e", "tau", "inf"] {
                            let v = module_attr(mv, c)?;
                            self.set_var(c, v);
                        }
                    }
                } else {
                    for (n, a) in names {
                        let v = module_attr(mv, n)?;
                        self.set_var(a.as_deref().unwrap_or(n), v);
                    }
                }
            }
            S::Assert(c, m) => {
                let cv = self.eval(c)?;
                if !truthy(&cv) {
                    let detail = match m {
                        Some(e) => format!(" : {}", to_str(&self.eval(e)?)),
                        None => String::new(),
                    };
                    return fail(format!("l'assertion est fausse (assert){detail}"));
                }
            }
            S::Del(ts) => {
                for t in ts {
                    self.del(t)?;
                }
            }
        }
        Ok(Ctl::Normal)
    }

    fn for_loop(&mut self, t: &Expr, iv: Value, b: &[Stmt]) -> R<Ctl> {
        match iv {
            Value::Range(a, stop, st) => {
                let mut i = a;
                while (st > 0 && i < stop) || (st < 0 && i > stop) {
                    self.charge(1)?;
                    self.assign(t, Value::Int(i))?;
                    body!(self, b);
                    match i.checked_add(st) {
                        Some(n) => i = n,
                        None => break,
                    }
                }
            }
            // Parcours par indice : la liste peut changer pendant la boucle.
            Value::List(l) => {
                let mut k = 0;
                loop {
                    let item = match l.borrow().get(k) {
                        Some(x) => x.clone(),
                        None => break,
                    };
                    k += 1;
                    self.charge(1)?;
                    self.assign(t, item)?;
                    body!(self, b);
                }
            }
            other => {
                for item in self.items_of(&other)? {
                    self.charge(1)?;
                    self.assign(t, item)?;
                    body!(self, b);
                }
            }
        }
        Ok(Ctl::Normal)
    }

    fn aug(&mut self, t: &Expr, op: Bin, e: &Expr) -> R<()> {
        match t {
            Expr::Name(n) => {
                let cur = self.get_var(n)?;
                let rhs = self.eval(e)?;
                // `liste += autre` modifie la liste sur place, comme en Python.
                if let (Bin::Add, Value::List(a), Value::List(b)) = (op, &cur, &rhs) {
                    let add = b.borrow().clone();
                    self.check_len(a.borrow().len() + add.len())?;
                    a.borrow_mut().extend(add);
                    return Ok(());
                }
                let nv = self.binop(op, cur, rhs)?;
                self.set_var(n, nv);
                Ok(())
            }
            Expr::Index(obj, idx) => {
                if let Expr::Slice(..) = **idx {
                    return fail("modifier une tranche n'est pas pris en charge");
                }
                let o = self.eval(obj)?;
                let i = self.eval(idx)?;
                let cur = self.get_item(&o, &i)?;
                let rhs = self.eval(e)?;
                let nv = self.binop(op, cur, rhs)?;
                self.set_item(&o, i, nv)
            }
            _ => fail("affectation impossible"),
        }
    }

    // --- expressions ------------------------------------------------------

    fn eval(&mut self, e: &Expr) -> R<Value> {
        Ok(match e {
            Expr::Const(v) => v.clone(),
            Expr::Name(n) => self.get_var(n)?,
            Expr::List(items) | Expr::Tuple(items) => {
                let mut v = Vec::with_capacity(items.len());
                for x in items {
                    v.push(self.eval(x)?);
                }
                if matches!(e, Expr::List(_)) {
                    Value::list(v)
                } else {
                    Value::tuple(v)
                }
            }
            Expr::Dict(pairs) => {
                let mut d = Dict::default();
                for (k, v) in pairs {
                    let k = self.eval(k)?;
                    let v = self.eval(v)?;
                    d.set(k, v)?;
                }
                Value::dict(d)
            }
            Expr::Bin(a, op, b) => {
                let a = self.eval(a)?;
                let b = self.eval(b)?;
                self.binop(*op, a, b)?
            }
            Expr::Neg(a) => match self.eval(a)? {
                Value::Int(i) => Value::Int(i.checked_neg().ok_or_else(|| Fault::new(OVERFLOW))?),
                Value::Bool(b) => Value::Int(-(b as i64)),
                Value::Float(f) => Value::Float(-f),
                v => {
                    return fail(format!(
                        "impossible de prendre l'opposé de {}",
                        type_desc(&v)
                    ))
                }
            },
            Expr::Pos(a) => match self.eval(a)? {
                Value::Bool(b) => Value::Int(b as i64),
                v @ (Value::Int(_) | Value::Float(_)) => v,
                v => return fail(format!("« + » ne s'applique pas à {}", type_desc(&v))),
            },
            Expr::Not(a) => Value::Bool(!truthy(&self.eval(a)?)),
            Expr::And(a, b) => {
                let x = self.eval(a)?;
                if truthy(&x) {
                    self.eval(b)?
                } else {
                    x
                }
            }
            Expr::Or(a, b) => {
                let x = self.eval(a)?;
                if truthy(&x) {
                    x
                } else {
                    self.eval(b)?
                }
            }
            Expr::Cmp(a, ops) => {
                let mut left = self.eval(a)?;
                for (op, re) in ops {
                    let right = self.eval(re)?;
                    if !compare(*op, &left, &right)? {
                        return Ok(Value::Bool(false));
                    }
                    left = right;
                }
                Value::Bool(true)
            }
            Expr::Call(f, args, kws) => self.call_expr(f, args, kws)?,
            Expr::Attr(o, name) => {
                let ov = self.eval(o)?;
                self.get_attr(ov, name)?
            }
            Expr::Index(o, idx) => {
                let ov = self.eval(o)?;
                if let Expr::Slice(a, b, c) = &**idx {
                    let mut bound = |x: &Option<Box<Expr>>| match x {
                        Some(x) => self.eval(x),
                        None => Ok(Value::None),
                    };
                    let (a, b, c) = (bound(a)?, bound(b)?, bound(c)?);
                    self.get_slice(&ov, &a, &b, &c)?
                } else {
                    let i = self.eval(idx)?;
                    self.get_item(&ov, &i)?
                }
            }
            Expr::Slice(..) => return fail("tranche [a:b] mal placée"),
            Expr::IfElse(c, a, b) => {
                if truthy(&self.eval(c)?) {
                    self.eval(a)?
                } else {
                    self.eval(b)?
                }
            }
            Expr::FStr(parts) => {
                let mut s = String::new();
                for p in parts {
                    match p {
                        FPart::Lit(t) => s.push_str(t),
                        FPart::Field {
                            expr,
                            spec,
                            repr: r,
                            label,
                        } => {
                            let v = self.eval(expr)?;
                            if let Some(l) = label {
                                s.push_str(l);
                            }
                            let txt = if *r {
                                repr(&v)
                            } else if spec.is_empty() {
                                to_str(&v)
                            } else {
                                format_spec(&v, spec)?
                            };
                            s.push_str(&txt);
                        }
                    }
                    self.check_str(s.len())?;
                }
                Value::str(&s)
            }
            Expr::ListComp(elt, gens) => {
                let mut out = Vec::new();
                self.comp_scope(gens, |me| {
                    me.comp(gens, 0, &mut |me2| {
                        let v = me2.eval(elt)?;
                        out.push(v);
                        Ok(())
                    })
                })?;
                Value::list(out)
            }
            Expr::DictComp(k, v, gens) => {
                let mut d = Dict::default();
                self.comp_scope(gens, |me| {
                    me.comp(gens, 0, &mut |me2| {
                        let kv = me2.eval(k)?;
                        let vv = me2.eval(v)?;
                        d.set(kv, vv)
                    })
                })?;
                Value::dict(d)
            }
        })
    }

    /// Les variables d'une compréhension ne débordent pas sur le programme.
    fn comp_scope(&mut self, gens: &[Gen], f: impl FnOnce(&mut Self) -> R<()>) -> R<()> {
        let mut names = std::collections::HashSet::new();
        for g in gens {
            crate_target_names(&g.target, &mut names);
        }
        let saved: Vec<(String, Option<Value>)> = names
            .into_iter()
            .map(|n| (n.clone(), self.scope_get(&n)))
            .collect();
        let r = f(self);
        for (n, old) in saved {
            match old {
                Some(v) => self.set_var(&n, v),
                None => {
                    self.scope_remove(&n);
                }
            }
        }
        r
    }

    fn comp(&mut self, gens: &[Gen], k: usize, f: &mut dyn FnMut(&mut Interp) -> R<()>) -> R<()> {
        let Some(g) = gens.get(k) else { return f(self) };
        let it = self.eval(&g.iter)?;
        let items = self.items_of(&it)?;
        'items: for item in items {
            self.charge(1)?;
            self.assign(&g.target, item)?;
            for c in &g.conds {
                if !truthy(&self.eval(c)?) {
                    continue 'items;
                }
            }
            self.comp(gens, k + 1, f)?;
        }
        Ok(())
    }

    fn binop(&mut self, op: Bin, a: Value, b: Value) -> R<Value> {
        if let (Some(x), Some(y)) = (num_of(&a), num_of(&b)) {
            return match (x, y) {
                (Num::I(x), Num::I(y)) => int_op(op, x, y),
                (x, y) => float_op(op, x.f(), y.f()),
            };
        }
        let count = |v: &Value| match v {
            Value::Int(n) => Some((*n).max(0) as usize),
            Value::Bool(b) => Some(*b as usize),
            _ => None,
        };
        match (op, &a, &b) {
            (Bin::Add, Value::Str(x), Value::Str(y)) => {
                self.check_str(x.len() + y.len())?;
                let mut s = String::with_capacity(x.len() + y.len());
                s.push_str(x);
                s.push_str(y);
                Ok(Value::str(&s))
            }
            (Bin::Add, Value::List(x), Value::List(y)) => {
                let (x, y) = (x.borrow(), y.borrow());
                self.check_len(x.len() + y.len())?;
                Ok(Value::list(x.iter().chain(y.iter()).cloned().collect()))
            }
            (Bin::Add, Value::Tuple(x), Value::Tuple(y)) => {
                self.check_len(x.len() + y.len())?;
                Ok(Value::tuple(x.iter().chain(y.iter()).cloned().collect()))
            }
            (Bin::Mul, Value::Str(s), n) | (Bin::Mul, n, Value::Str(s)) if count(n).is_some() => {
                let k = count(n).unwrap_or(0);
                let total = s.len().saturating_mul(k);
                self.check_str(total)?;
                Ok(Value::str(&s.repeat(k)))
            }
            (Bin::Mul, Value::List(l), n) | (Bin::Mul, n, Value::List(l)) if count(n).is_some() => {
                let k = count(n).unwrap_or(0);
                let items = l.borrow().clone();
                self.check_len(items.len().saturating_mul(k))?;
                let mut v = Vec::with_capacity(items.len() * k);
                for _ in 0..k {
                    v.extend(items.iter().cloned());
                }
                Ok(Value::list(v))
            }
            (Bin::Mul, Value::Tuple(t), n) | (Bin::Mul, n, Value::Tuple(t))
                if count(n).is_some() =>
            {
                let k = count(n).unwrap_or(0);
                self.check_len(t.len().saturating_mul(k))?;
                let mut v = Vec::with_capacity(t.len() * k);
                for _ in 0..k {
                    v.extend(t.iter().cloned());
                }
                Ok(Value::tuple(v))
            }
            _ => fail(type_error(op, &a, &b)),
        }
    }

    fn get_attr(&mut self, ov: Value, name: &str) -> R<Value> {
        let ok = match &ov {
            Value::Module(m) => return module_attr(m, name),
            Value::List(_) => LIST_M.contains(&name),
            Value::Str(_) => STR_M.contains(&name),
            Value::Dict(_) => DICT_M.contains(&name),
            Value::Tuple(_) => TUPLE_M.contains(&name),
            _ => false,
        };
        if !ok {
            return fail(format!(
                "{} n'a pas d'attribut ni de méthode « {name} »",
                type_desc(&ov)
            ));
        }
        Ok(Value::Method(Rc::new((ov, name.to_string()))))
    }

    // --- appels -----------------------------------------------------------

    fn call_expr(&mut self, f: &Expr, args: &[Expr], kws: &[(String, Expr)]) -> R<Value> {
        // `objet.methode(...)` : appel direct, sans créer de méthode liée.
        let target = if let Expr::Attr(o, name) = f {
            Some((self.eval(o)?, name))
        } else {
            None
        };
        let fv = if target.is_none() {
            Some(self.eval(f)?)
        } else {
            None
        };
        let mut a = Vec::with_capacity(args.len());
        for x in args {
            a.push(self.eval(x)?);
        }
        let mut k = Vec::with_capacity(kws.len());
        for (n, x) in kws {
            k.push((n.clone(), self.eval(x)?));
        }
        match (target, fv) {
            (Some((ov, name)), _) => self.call_method(ov, name, a, k),
            (None, Some(fv)) => self.call(fv, a, k),
            _ => fail("appel impossible"),
        }
    }

    fn call(&mut self, fv: Value, args: Vec<Value>, kws: Vec<(String, Value)>) -> R<Value> {
        match fv {
            Value::Func(c) => self.call_func(&c, args, kws),
            Value::Builtin(n) => self.builtin(n, args, kws),
            Value::Method(m) => self.call_method(m.0.clone(), &m.1, args, kws),
            Value::Int(_) | Value::Float(_) => fail(format!(
                "{} n'est pas une fonction (pour multiplier, il faut écrire « * » : 2*(x+1) et non 2(x+1))",
                type_desc(&fv)
            )),
            other => fail(format!("{} n'est pas une fonction : on ne peut pas l'appeler avec ( )", type_desc(&other))),
        }
    }

    fn call_func(&mut self, c: &Closure, args: Vec<Value>, kws: Vec<(String, Value)>) -> R<Value> {
        let d = &c.def;
        if self.frames.len() >= MAX_DEPTH {
            return fail(format!(
                "trop d'appels de fonction imbriqués (plus de {MAX_DEPTH}) : récursion infinie ? \
                 Vérifie que la fonction « {} » a un cas de base qui arrête les appels",
                d.name
            ));
        }
        self.charge(1)?;
        let np = d.params.len();
        if args.len() > np {
            return fail(format!(
                "la fonction « {} » attend {np} argument(s), mais en a reçu {}",
                d.name,
                args.len()
            ));
        }
        let mut slots: Vec<Option<Value>> = vec![None; np];
        for (i, a) in args.into_iter().enumerate() {
            slots[i] = Some(a);
        }
        for (k, v) in kws {
            match d.params.iter().position(|(p, _)| *p == k) {
                Some(i) if slots[i].is_some() => {
                    return fail(format!(
                        "l'argument « {k} » est donné deux fois à « {} »",
                        d.name
                    ))
                }
                Some(i) => slots[i] = Some(v),
                None => {
                    return fail(format!(
                        "la fonction « {} » n'a pas de paramètre nommé « {k} »",
                        d.name
                    ))
                }
            }
        }
        let mut vars = HashMap::with_capacity(np);
        for (i, (p, _)) in d.params.iter().enumerate() {
            let v = match slots[i]
                .take()
                .or_else(|| c.defaults.get(i).cloned().flatten())
            {
                Some(v) => v,
                None => {
                    return fail(format!(
                        "il manque l'argument « {p} » pour appeler la fonction « {} »",
                        d.name
                    ))
                }
            };
            vars.insert(p.clone(), v);
        }
        self.frames.push(Frame {
            vars,
            def: d.clone(),
        });
        let r = self.block(&d.body);
        self.frames.pop();
        Ok(match r? {
            Ctl::Return(v) => v,
            _ => Value::None,
        })
    }

    fn call_method(
        &mut self,
        obj: Value,
        name: &str,
        args: Vec<Value>,
        kws: Vec<(String, Value)>,
    ) -> R<Value> {
        match &obj {
            Value::Module(m) => {
                let f = module_attr(m, name)?;
                self.call(f, args, kws)
            }
            Value::List(l) => self.list_method(l.clone(), name, args, kws),
            Value::Str(s) => self.str_method(s.clone(), name, args, kws),
            Value::Dict(d) => self.dict_method(d.clone(), name, args, kws),
            Value::Tuple(t) if TUPLE_M.contains(&name) => {
                no_kw(name, &kws)?;
                nargs(name, &args, 1, 1)?;
                let pos = t.iter().position(|x| py_eq(x, &args[0]));
                if name == "count" {
                    return Ok(Value::Int(
                        t.iter().filter(|x| py_eq(x, &args[0])).count() as i64
                    ));
                }
                match pos {
                    Some(p) => Ok(Value::Int(p as i64)),
                    None => fail(format!(
                        "index() : {} n'est pas dans le tuple",
                        repr(&args[0])
                    )),
                }
            }
            _ => fail(format!("{} n'a pas de méthode « {name} »", type_desc(&obj))),
        }
    }

    fn list_method(
        &mut self,
        l: Rc<ListCell>,
        name: &str,
        args: Vec<Value>,
        mut kws: Vec<(String, Value)>,
    ) -> R<Value> {
        let reverse = if name == "sort" {
            take_kw(&mut kws, "reverse")
        } else {
            None
        };
        no_kw(name, &kws)?;
        let a = &args;
        let len = l.borrow().len();
        Ok(match name {
            "append" => {
                nargs(name, a, 1, 1)?;
                self.check_len(len + 1)?;
                l.borrow_mut().push(a[0].clone());
                Value::None
            }
            "extend" => {
                nargs(name, a, 1, 1)?;
                let items = self.items_of(&a[0])?;
                self.check_len(len + items.len())?;
                l.borrow_mut().extend(items);
                Value::None
            }
            "insert" => {
                nargs(name, a, 2, 2)?;
                let i = as_int(name, &a[0])? as i128;
                let i = (if i < 0 { i + len as i128 } else { i }).clamp(0, len as i128) as usize;
                self.check_len(len + 1)?;
                l.borrow_mut().insert(i, a[1].clone());
                Value::None
            }
            "pop" => {
                nargs(name, a, 0, 1)?;
                if len == 0 {
                    return fail("pop() : la liste est vide");
                }
                let k = norm_index(len, a.first().unwrap_or(&Value::Int(-1)), "liste")?;
                let v = l.borrow_mut().remove(k);
                v
            }
            "remove" | "index" | "count" => {
                nargs(name, a, 1, 1)?;
                let pos = l.borrow().iter().position(|x| py_eq(x, &a[0]));
                match (name, pos) {
                    ("count", _) => {
                        Value::Int(l.borrow().iter().filter(|x| py_eq(x, &a[0])).count() as i64)
                    }
                    ("index", Some(p)) => Value::Int(p as i64),
                    ("remove", Some(p)) => {
                        let old = l.borrow_mut().remove(p);
                        drop(old);
                        Value::None
                    }
                    _ => {
                        return fail(format!(
                            "{name}() : {} n'est pas dans la liste",
                            repr(&a[0])
                        ))
                    }
                }
            }
            "sort" => {
                nargs(name, a, 0, 0)?;
                let items = l.borrow().clone();
                self.charge(len as u64 / 8)?;
                let sorted = merge_sort(items, reverse.as_ref().is_some_and(truthy))?;
                let old = std::mem::replace(&mut *l.borrow_mut(), sorted);
                drop(old);
                Value::None
            }
            "reverse" => {
                nargs(name, a, 0, 0)?;
                l.borrow_mut().reverse();
                Value::None
            }
            "copy" => {
                nargs(name, a, 0, 0)?;
                self.check_len(len)?;
                Value::list(l.borrow().clone())
            }
            "clear" => {
                nargs(name, a, 0, 0)?;
                let old = std::mem::take(&mut *l.borrow_mut());
                drop(old);
                Value::None
            }
            _ => return fail(format!("les listes n'ont pas de méthode « {name} »")),
        })
    }

    fn str_method(
        &mut self,
        s: Rc<str>,
        name: &str,
        args: Vec<Value>,
        kws: Vec<(String, Value)>,
    ) -> R<Value> {
        if name != "format" {
            no_kw(name, &kws)?;
        }
        let a = &args;
        let sarg = |i: usize| -> R<Rc<str>> {
            match a.get(i) {
                Some(Value::Str(x)) => Ok(x.clone()),
                Some(v) => fail(format!(
                    "{name}() attend un texte (str), pas {}",
                    type_desc(v)
                )),
                None => fail(format!("{name}() : il manque un argument")),
            }
        };
        let st = |x: String| Value::str(&x);
        Ok(match name {
            "upper" => {
                nargs(name, a, 0, 0)?;
                st(s.to_uppercase())
            }
            "lower" => {
                nargs(name, a, 0, 0)?;
                st(s.to_lowercase())
            }
            "capitalize" => {
                nargs(name, a, 0, 0)?;
                let mut c = s.chars();
                st(match c.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
                    None => String::new(),
                })
            }
            "title" => {
                nargs(name, a, 0, 0)?;
                let mut prev = false;
                let mut r = String::new();
                for ch in s.chars() {
                    if prev {
                        r.extend(ch.to_lowercase());
                    } else {
                        r.extend(ch.to_uppercase());
                    }
                    prev = ch.is_alphabetic();
                }
                st(r)
            }
            "strip" | "lstrip" | "rstrip" => {
                nargs(name, a, 0, 1)?;
                let set: Option<Vec<char>> = match a.first() {
                    None | Some(Value::None) => None,
                    Some(_) => Some(sarg(0)?.chars().collect()),
                };
                let pred = |c: char| match &set {
                    Some(cs) => cs.contains(&c),
                    None => c.is_whitespace(),
                };
                Value::str(match name {
                    "strip" => s.trim_matches(pred),
                    "lstrip" => s.trim_start_matches(pred),
                    _ => s.trim_end_matches(pred),
                })
            }
            "split" => {
                nargs(name, a, 0, 1)?;
                let parts: Vec<Value> = match a.first() {
                    None | Some(Value::None) => s.split_whitespace().map(Value::str).collect(),
                    Some(_) => {
                        let sep = sarg(0)?;
                        if sep.is_empty() {
                            return fail("split() : le séparateur ne peut pas être vide");
                        }
                        s.split(&*sep).map(Value::str).collect()
                    }
                };
                self.check_len(parts.len())?;
                Value::list(parts)
            }
            "join" => {
                nargs(name, a, 1, 1)?;
                let items = self.items_of(&a[0])?;
                let mut parts = Vec::with_capacity(items.len());
                let mut total = 0usize;
                for x in &items {
                    match x {
                        Value::Str(t) => {
                            total = total.saturating_add(t.len() + s.len());
                            parts.push(t.to_string());
                        }
                        v => {
                            return fail(format!(
                                "join() attend une liste de textes (str), mais elle contient {} : convertis avec str(...)",
                                type_desc(v)
                            ))
                        }
                    }
                }
                self.check_str(total)?;
                st(parts.join(&s))
            }
            "replace" => {
                nargs(name, a, 2, 2)?;
                let (x, y) = (sarg(0)?, sarg(1)?);
                let n = if x.is_empty() {
                    s.chars().count() + 1
                } else {
                    s.matches(&*x).count()
                };
                self.check_str(s.len().saturating_add(n.saturating_mul(y.len())))?;
                st(s.replace(&*x, &y))
            }
            "find" | "index" => {
                nargs(name, a, 1, 1)?;
                let x = sarg(0)?;
                match s.find(&*x) {
                    Some(b) => Value::Int(s[..b].chars().count() as i64),
                    None if name == "find" => Value::Int(-1),
                    None => {
                        return fail(format!("index() : {} n'est pas dans le texte", repr(&a[0])))
                    }
                }
            }
            "count" => {
                nargs(name, a, 1, 1)?;
                let x = sarg(0)?;
                Value::Int(if x.is_empty() {
                    s.chars().count() + 1
                } else {
                    s.matches(&*x).count()
                } as i64)
            }
            "startswith" => {
                nargs(name, a, 1, 1)?;
                Value::Bool(s.starts_with(&*sarg(0)?))
            }
            "endswith" => {
                nargs(name, a, 1, 1)?;
                Value::Bool(s.ends_with(&*sarg(0)?))
            }
            "isdigit" | "isalpha" | "isalnum" | "isspace" | "isupper" | "islower" => {
                nargs(name, a, 0, 0)?;
                let all = |f: fn(char) -> bool| !s.is_empty() && s.chars().all(f);
                Value::Bool(match name {
                    "isdigit" => all(|c| c.is_ascii_digit()),
                    "isalpha" => all(|c| c.is_alphabetic()),
                    "isalnum" => all(|c| c.is_alphanumeric()),
                    "isspace" => all(|c| c.is_whitespace()),
                    "isupper" => {
                        s.chars().any(|c| c.is_uppercase()) && !s.chars().any(|c| c.is_lowercase())
                    }
                    _ => {
                        s.chars().any(|c| c.is_lowercase()) && !s.chars().any(|c| c.is_uppercase())
                    }
                })
            }
            "format" => {
                let r = self.str_format(&s, a, &kws)?;
                st(r)
            }
            "zfill" => {
                nargs(name, a, 1, 1)?;
                let w = as_int(name, &a[0])?.clamp(0, 10_000) as usize;
                let n = s.chars().count();
                if n >= w {
                    Value::Str(s.clone())
                } else {
                    let (sign, rest) = if s.starts_with(['-', '+']) {
                        s.split_at(1)
                    } else {
                        ("", &*s)
                    };
                    st(format!("{sign}{}{rest}", "0".repeat(w - n)))
                }
            }
            _ => return fail(format!("les textes (str) n'ont pas de méthode « {name} »")),
        })
    }

    fn dict_method(
        &mut self,
        d: Rc<RefCell<Dict>>,
        name: &str,
        args: Vec<Value>,
        kws: Vec<(String, Value)>,
    ) -> R<Value> {
        no_kw(name, &kws)?;
        let a = &args;
        Ok(match name {
            "keys" => {
                nargs(name, a, 0, 0)?;
                Value::list(d.borrow().keys.clone())
            }
            "values" => {
                nargs(name, a, 0, 0)?;
                Value::list(d.borrow().vals.clone())
            }
            "items" => {
                nargs(name, a, 0, 0)?;
                let d = d.borrow();
                Value::list(
                    d.keys
                        .iter()
                        .zip(&d.vals)
                        .map(|(k, v)| Value::tuple(vec![k.clone(), v.clone()]))
                        .collect(),
                )
            }
            "get" => {
                nargs(name, a, 1, 2)?;
                let found = d.borrow().get(&a[0])?;
                found.unwrap_or_else(|| a.get(1).cloned().unwrap_or(Value::None))
            }
            "pop" => {
                nargs(name, a, 1, 2)?;
                let found = d.borrow_mut().remove(&a[0])?;
                match (found, a.get(1)) {
                    (Some(v), _) => v,
                    (None, Some(def)) => def.clone(),
                    (None, None) => {
                        return fail(format!(
                            "la clé {} n'existe pas dans le dictionnaire",
                            repr(&a[0])
                        ))
                    }
                }
            }
            "copy" => {
                nargs(name, a, 0, 0)?;
                let src = d.borrow();
                let mut n = Dict::default();
                for (k, v) in src.keys.iter().zip(&src.vals) {
                    n.set(k.clone(), v.clone())?;
                }
                Value::dict(n)
            }
            "clear" => {
                nargs(name, a, 0, 0)?;
                let mut old = std::mem::take(&mut *d.borrow_mut());
                old.clear();
                Value::None
            }
            "update" => {
                nargs(name, a, 1, 1)?;
                let Value::Dict(other) = &a[0] else {
                    return fail("update() attend un dictionnaire");
                };
                let pairs: Vec<(Value, Value)> = {
                    let o = other.borrow();
                    o.keys.iter().cloned().zip(o.vals.iter().cloned()).collect()
                };
                for (k, v) in pairs {
                    d.borrow_mut().set(k, v)?;
                }
                Value::None
            }
            _ => return fail(format!("les dictionnaires n'ont pas de méthode « {name} »")),
        })
    }

    /// `"{} a {:.1f} ans".format(nom, age)`.
    fn str_format(&mut self, tpl: &str, args: &[Value], kws: &[(String, Value)]) -> R<String> {
        let c: Vec<char> = tpl.chars().collect();
        let mut out = String::new();
        let (mut i, mut auto) = (0, 0);
        while i < c.len() {
            match c[i] {
                '{' if c.get(i + 1) == Some(&'{') => {
                    out.push('{');
                    i += 2;
                }
                '}' if c.get(i + 1) == Some(&'}') => {
                    out.push('}');
                    i += 2;
                }
                '}' => return fail("format() : accolade « } » seule (écris « }} »)"),
                '{' => {
                    let Some(end) = c[i..].iter().position(|&x| x == '}') else {
                        return fail("format() : accolade « { » non fermée");
                    };
                    let field: String = c[i + 1..i + end].iter().collect();
                    let (name, spec) = field.split_once(':').unwrap_or((&field, ""));
                    let (name, conv_r) = match name.split_once('!') {
                        Some((n, cv)) => (n, cv == "r"),
                        None => (name, false),
                    };
                    let v = if name.is_empty() {
                        auto += 1;
                        args.get(auto - 1).cloned()
                    } else if let Ok(k) = name.parse::<usize>() {
                        args.get(k).cloned()
                    } else {
                        kws.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
                    };
                    let Some(v) = v else {
                        return fail(format!(
                            "format() : il manque une valeur pour « {{{field}}} »"
                        ));
                    };
                    let txt = if conv_r {
                        repr(&v)
                    } else if spec.is_empty() {
                        to_str(&v)
                    } else {
                        format_spec(&v, spec)?
                    };
                    out.push_str(&txt);
                    self.check_str(out.len())?;
                    i += end + 1;
                }
                ch => {
                    out.push(ch);
                    i += 1;
                }
            }
        }
        Ok(out)
    }

    // --- fonctions natives ------------------------------------------------

    fn builtin(
        &mut self,
        name: &'static str,
        args: Vec<Value>,
        mut kws: Vec<(String, Value)>,
    ) -> R<Value> {
        if let Some(f) = name.strip_prefix("math.") {
            no_kw(f, &kws)?;
            return self.math(f, &args);
        }
        if let Some(f) = name.strip_prefix("random.") {
            no_kw(f, &kws)?;
            return self.random(f, &args);
        }
        if let Some(f) = name.strip_prefix("turtle.") {
            return self.turtle_cmd(f, &args);
        }
        let a = &args;
        if !matches!(name, "print" | "sorted" | "sum") {
            no_kw(name, &kws)?;
        }
        Ok(match name {
            "print" => {
                let sep = take_kw(&mut kws, "sep");
                let end = take_kw(&mut kws, "end");
                no_kw(name, &kws)?;
                let text = |v: Option<Value>, d: &str| match v {
                    None | Some(Value::None) => d.to_string(),
                    Some(v) => to_str(&v),
                };
                let (sep, end) = (text(sep, " "), text(end, "\n"));
                let mut line = String::new();
                for (i, v) in a.iter().enumerate() {
                    if i > 0 {
                        line.push_str(&sep);
                    }
                    line.push_str(&to_str(v));
                    if line.len() > MAX_OUTPUT {
                        break;
                    }
                }
                line.push_str(&end);
                self.write(&line)?;
                Value::None
            }
            "input" => {
                nargs(name, a, 0, 1)?;
                if let Some(p) = a.first() {
                    self.write(&to_str(p))?;
                }
                match self.inputs.pop_front() {
                    Some(s) => {
                        self.write(&s)?;
                        self.write("\n")?;
                        Value::str(&s)
                    }
                    None => {
                        return fail(
                            "le programme attend une saisie avec input(), mais aucune valeur n'a été fournie : \
                             écris les valeurs dans la zone « Entrées », une par ligne",
                        )
                    }
                }
            }
            "len" => {
                nargs(name, a, 1, 1)?;
                Value::Int(match &a[0] {
                    Value::Str(s) => s.chars().count() as i64,
                    Value::List(l) => l.borrow().len() as i64,
                    Value::Tuple(t) => t.len() as i64,
                    Value::Dict(d) => d.borrow().len() as i64,
                    Value::Range(x, y, z) => range_len(*x, *y, *z).min(i64::MAX as u64) as i64,
                    v => return fail(format!("len() ne s'applique pas à {}", type_desc(v))),
                })
            }
            "range" => {
                nargs(name, a, 1, 3)?;
                let mut n = [0i64, 0, 1];
                for (k, v) in a.iter().enumerate() {
                    n[k] = as_int(name, v)?;
                }
                let (x, y, z) = match a.len() {
                    1 => (0, n[0], 1),
                    2 => (n[0], n[1], 1),
                    _ => (n[0], n[1], n[2]),
                };
                if z == 0 {
                    return fail("range() : le pas ne peut pas être 0");
                }
                Value::Range(x, y, z)
            }
            "int" => {
                nargs(name, a, 0, 2)?;
                match (a.first(), a.get(1)) {
                    (None, _) => Value::Int(0),
                    (Some(Value::Str(s)), base) => {
                        let t = s.trim().replace('_', "");
                        let b = match base {
                            Some(b) => as_int(name, b)?,
                            None => 10,
                        };
                        if !(2..=36).contains(&b) {
                            return fail("int() : la base doit être comprise entre 2 et 36");
                        }
                        match i64::from_str_radix(&t, b as u32) {
                            Ok(v) => Value::Int(v),
                            Err(_) if b == 10 && t.parse::<f64>().is_ok() && !t.is_empty() => {
                                if t.chars()
                                    .all(|c| c.is_ascii_digit() || c == '-' || c == '+')
                                {
                                    return fail(OVERFLOW);
                                }
                                return fail(format!(
                                    "« {t} » n'est pas un nombre entier : utilise float(...) pour un nombre décimal"
                                ));
                            }
                            Err(_) => {
                                return fail(format!(
                                    "impossible de convertir « {} » en nombre entier",
                                    s.trim()
                                ))
                            }
                        }
                    }
                    (Some(v), None) => match v {
                        Value::Int(i) => Value::Int(*i),
                        Value::Bool(b) => Value::Int(*b as i64),
                        Value::Float(f) => Value::Int(f2i(*f)?),
                        v => {
                            return fail(format!(
                                "impossible de convertir {} en nombre entier",
                                type_desc(v)
                            ))
                        }
                    },
                    _ => return fail("int() avec une base attend un texte"),
                }
            }
            "float" => {
                nargs(name, a, 0, 1)?;
                match a.first() {
                    None => Value::Float(0.0),
                    Some(Value::Str(s)) => {
                        let t = s.trim().replace('_', "");
                        match t.parse::<f64>() {
                            Ok(f) => Value::Float(f),
                            Err(_) if t.replace(',', ".").parse::<f64>().is_ok() => {
                                return fail(format!(
                                    "« {t} » : en Python, les nombres décimaux s'écrivent avec un point ({})",
                                    t.replace(',', ".")
                                ))
                            }
                            Err(_) => return fail(format!("impossible de convertir « {} » en nombre décimal", s.trim())),
                        }
                    }
                    Some(v) => match num_of(v) {
                        Some(n) => Value::Float(n.f()),
                        None => {
                            return fail(format!(
                                "impossible de convertir {} en nombre décimal",
                                type_desc(v)
                            ))
                        }
                    },
                }
            }
            "str" => {
                nargs(name, a, 0, 1)?;
                Value::str(&a.first().map(to_str).unwrap_or_default())
            }
            "repr" => {
                nargs(name, a, 1, 1)?;
                Value::str(&repr(&a[0]))
            }
            "bool" => {
                nargs(name, a, 0, 1)?;
                Value::Bool(a.first().is_some_and(truthy))
            }
            "abs" => {
                nargs(name, a, 1, 1)?;
                match &a[0] {
                    Value::Int(i) => {
                        Value::Int(i.checked_abs().ok_or_else(|| Fault::new(OVERFLOW))?)
                    }
                    Value::Bool(b) => Value::Int(*b as i64),
                    Value::Float(f) => Value::Float(f.abs()),
                    v => return fail(format!("abs() attend un nombre, pas {}", type_desc(v))),
                }
            }
            "min" | "max" => {
                if a.is_empty() {
                    return fail(format!("{name}() attend au moins un argument"));
                }
                let items = if a.len() == 1 {
                    self.items_of(&a[0])?
                } else {
                    args.clone()
                };
                let Some(mut best) = items.first().cloned() else {
                    return fail(format!("{name}() d'une liste vide"));
                };
                let want = if name == "min" {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
                for x in &items[1..] {
                    if py_cmp(x, &best)? == Some(want) {
                        best = x.clone();
                    }
                }
                best
            }
            "sum" => {
                let start = take_kw(&mut kws, "start");
                no_kw(name, &kws)?;
                nargs(name, a, 1, 2)?;
                let mut acc = a.get(1).cloned().or(start).unwrap_or(Value::Int(0));
                for x in self.items_of(&a[0])? {
                    acc = self.binop(Bin::Add, acc, x)?;
                }
                acc
            }
            "round" => {
                nargs(name, a, 1, 2)?;
                let x = as_f64(name, &a[0])?;
                match a.get(1) {
                    None | Some(Value::None) => match &a[0] {
                        Value::Int(i) => Value::Int(*i),
                        _ => Value::Int(f2i(x.round_ties_even())?),
                    },
                    Some(n) => {
                        let n = as_int(name, n)?.clamp(-300, 300) as i32;
                        if let Value::Int(i) = &a[0] {
                            if n >= 0 {
                                return Ok(Value::Int(*i));
                            }
                        }
                        let m = 10f64.powi(n);
                        Value::Float((x * m).round_ties_even() / m)
                    }
                }
            }
            "sorted" => {
                let rev = take_kw(&mut kws, "reverse");
                no_kw(name, &kws)?;
                nargs(name, a, 1, 1)?;
                let items = self.items_of(&a[0])?;
                self.charge(items.len() as u64 / 8)?;
                Value::list(merge_sort(items, rev.as_ref().is_some_and(truthy))?)
            }
            "list" | "tuple" => {
                nargs(name, a, 0, 1)?;
                let v = match a.first() {
                    Some(x) => self.items_of(x)?,
                    None => Vec::new(),
                };
                if name == "list" {
                    Value::list(v)
                } else {
                    Value::tuple(v)
                }
            }
            "dict" => {
                nargs(name, a, 0, 1)?;
                let mut d = Dict::default();
                if let Some(src) = a.first() {
                    if let Value::Dict(o) = src {
                        let o = o.borrow();
                        for (k, v) in o.keys.iter().zip(&o.vals) {
                            d.set(k.clone(), v.clone())?;
                        }
                    } else {
                        for pair in self.items_of(src)? {
                            let kv = self.items_of(&pair)?;
                            if kv.len() != 2 {
                                return fail("dict() attend une liste de couples (clé, valeur)");
                            }
                            let mut it = kv.into_iter();
                            if let (Some(k), Some(v)) = (it.next(), it.next()) {
                                d.set(k, v)?;
                            }
                        }
                    }
                }
                Value::dict(d)
            }
            "type" => {
                nargs(name, a, 1, 1)?;
                Value::Builtin(type_name(&a[0]))
            }
            "isinstance" => {
                nargs(name, a, 2, 2)?;
                let t = type_name(&a[0]);
                let ok = |c: &Value| match c {
                    Value::Builtin(n) => *n == t || (*n == "int" && t == "bool"),
                    _ => false,
                };
                Value::Bool(match &a[1] {
                    Value::Tuple(ts) => ts.iter().any(ok),
                    c => ok(c),
                })
            }
            "enumerate" => {
                nargs(name, a, 1, 2)?;
                let start = match a.get(1) {
                    Some(v) => as_int(name, v)?,
                    None => 0,
                };
                let items = self.items_of(&a[0])?;
                Value::list(
                    items
                        .into_iter()
                        .enumerate()
                        .map(|(i, x)| {
                            Value::tuple(vec![Value::Int(start.saturating_add(i as i64)), x])
                        })
                        .collect(),
                )
            }
            "zip" => {
                let mut cols = Vec::new();
                for x in a {
                    cols.push(self.items_of(x)?);
                }
                let n = cols.iter().map(|c| c.len()).min().unwrap_or(0);
                Value::list(
                    (0..n)
                        .map(|i| Value::tuple(cols.iter().map(|c| c[i].clone()).collect()))
                        .collect(),
                )
            }
            "reversed" => {
                nargs(name, a, 1, 1)?;
                let mut v = self.items_of(&a[0])?;
                v.reverse();
                Value::list(v)
            }
            "chr" => {
                nargs(name, a, 1, 1)?;
                let i = as_int(name, &a[0])?;
                match u32::try_from(i).ok().and_then(char::from_u32) {
                    Some(c) => Value::str(c.encode_utf8(&mut [0; 4])),
                    None => {
                        return fail(format!("chr() : {i} n'est pas un code de caractère valide"))
                    }
                }
            }
            "ord" => {
                nargs(name, a, 1, 1)?;
                match &a[0] {
                    Value::Str(s) if s.chars().count() == 1 => {
                        Value::Int(s.chars().next().map_or(0, |c| c as i64))
                    }
                    _ => return fail("ord() attend un seul caractère, par exemple ord(\"A\")"),
                }
            }
            "pow" => {
                nargs(name, a, 2, 3)?;
                match a.get(2) {
                    None => self.binop(Bin::Pow, a[0].clone(), a[1].clone())?,
                    Some(m) => {
                        let (b, e, m) =
                            (as_int(name, &a[0])?, as_int(name, &a[1])?, as_int(name, m)?);
                        if m == 0 {
                            return fail(ZERO_DIV);
                        }
                        if e < 0 {
                            return fail("pow(a, b, m) : l'exposant doit être positif");
                        }
                        let (mut r, mut b, mut e, m) =
                            (1i128, (b as i128).rem_euclid(m as i128), e, m as i128);
                        while e > 0 {
                            if e & 1 == 1 {
                                r = r * b % m;
                            }
                            b = b * b % m;
                            e >>= 1;
                        }
                        Value::Int(r.rem_euclid(m) as i64)
                    }
                }
            }
            "divmod" => {
                nargs(name, a, 2, 2)?;
                let q = self.binop(Bin::FloorDiv, a[0].clone(), a[1].clone())?;
                let r = self.binop(Bin::Mod, a[0].clone(), a[1].clone())?;
                Value::tuple(vec![q, r])
            }
            _ => {
                return fail(format!(
                    "« {name} » ne peut pas être appelé comme une fonction"
                ))
            }
        })
    }

    fn math(&mut self, f: &str, a: &[Value]) -> R<Value> {
        let one = |a: &[Value]| -> R<f64> {
            nargs(f, a, 1, 1)?;
            as_f64(f, &a[0])
        };
        let domain = |ok: bool, msg: &str| if ok { Ok(()) } else { fail(msg.to_string()) };
        let flt = |x: f64| -> R<Value> {
            if x.is_infinite() {
                return fail("nombre trop grand (dépassement de capacité)");
            }
            Ok(Value::Float(x))
        };
        match f {
            "sqrt" => {
                let x = one(a)?;
                domain(
                    x >= 0.0,
                    "racine carrée d'un nombre négatif : sqrt attend un nombre positif ou nul",
                )?;
                Ok(Value::Float(x.sqrt()))
            }
            "floor" | "ceil" | "trunc" => {
                if let [Value::Int(i)] = a {
                    return Ok(Value::Int(*i));
                }
                let x = one(a)?;
                Ok(Value::Int(f2i(match f {
                    "floor" => x.floor(),
                    "ceil" => x.ceil(),
                    _ => x.trunc(),
                })?))
            }
            "cos" => Ok(Value::Float(one(a)?.cos())),
            "sin" => Ok(Value::Float(one(a)?.sin())),
            "tan" => Ok(Value::Float(one(a)?.tan())),
            "atan" => Ok(Value::Float(one(a)?.atan())),
            "acos" | "asin" => {
                let x = one(a)?;
                domain(
                    (-1.0..=1.0).contains(&x),
                    &format!("{f}() attend un nombre entre -1 et 1"),
                )?;
                Ok(Value::Float(if f == "acos" { x.acos() } else { x.asin() }))
            }
            "exp" => flt(one(a)?.exp()),
            "radians" => Ok(Value::Float(one(a)?.to_radians())),
            "degrees" => Ok(Value::Float(one(a)?.to_degrees())),
            "fabs" => Ok(Value::Float(one(a)?.abs())),
            "log" | "log10" | "log2" => {
                nargs(f, a, 1, if f == "log" { 2 } else { 1 })?;
                let x = as_f64(f, &a[0])?;
                domain(
                    x > 0.0,
                    &format!("logarithme d'un nombre négatif ou nul : {f} attend un nombre strictement positif"),
                )?;
                Ok(Value::Float(match (f, a.get(1)) {
                    ("log10", _) => x.log10(),
                    ("log2", _) => x.log2(),
                    (_, Some(b)) => {
                        let b = as_f64(f, b)?;
                        domain(
                            b > 0.0 && b != 1.0,
                            "log(x, base) : la base doit être positive et différente de 1",
                        )?;
                        x.ln() / b.ln()
                    }
                    _ => x.ln(),
                }))
            }
            "atan2" | "hypot" | "pow" => {
                nargs(f, a, 2, 2)?;
                let (x, y) = (as_f64(f, &a[0])?, as_f64(f, &a[1])?);
                match f {
                    "atan2" => Ok(Value::Float(x.atan2(y))),
                    "hypot" => flt(x.hypot(y)),
                    _ => float_op(Bin::Pow, x, y),
                }
            }
            "gcd" => {
                let mut g: i64 = 0;
                for v in a {
                    let mut x = as_int(f, v)?.unsigned_abs() as i128;
                    let mut y = g as i128;
                    while x != 0 {
                        (x, y) = (y % x, x);
                    }
                    g = i64::try_from(y).map_err(|_| Fault::new(OVERFLOW))?;
                }
                Ok(Value::Int(g))
            }
            "factorial" => {
                nargs(f, a, 1, 1)?;
                let n = as_int(f, &a[0])?;
                domain(n >= 0, "factorial() attend un entier positif ou nul")?;
                let mut r: i64 = 1;
                for k in 2..=n {
                    r = r.checked_mul(k).ok_or_else(|| Fault::new(OVERFLOW))?;
                }
                Ok(Value::Int(r))
            }
            "isqrt" => {
                nargs(f, a, 1, 1)?;
                let n = as_int(f, &a[0])?;
                domain(n >= 0, "isqrt() attend un entier positif ou nul")?;
                let mut r = (n as f64).sqrt() as i64;
                while r > 0 && r.checked_mul(r).is_none_or(|s| s > n) {
                    r -= 1;
                }
                while (r + 1).checked_mul(r + 1).is_some_and(|s| s <= n) {
                    r += 1;
                }
                Ok(Value::Int(r))
            }
            _ => fail(format!("math.{f} n'est pas disponible")),
        }
    }

    fn next_u64(&mut self) -> u64 {
        // splitmix64 : simple, rapide et de bonne qualité pour des simulations.
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn rand01(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: u128) -> u128 {
        if n == 0 {
            0
        } else {
            self.next_u64() as u128 % n
        }
    }

    fn random(&mut self, f: &str, a: &[Value]) -> R<Value> {
        match f {
            "seed" => {
                nargs(f, a, 0, 1)?;
                self.rng = match a.first() {
                    Some(Value::Str(s)) => s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
                    }),
                    Some(v) => num_of(v).map_or(0, |n| n.f().to_bits()) ^ 0x5DEECE66D,
                    None => self.rng ^ 0xA5A5,
                };
                Ok(Value::None)
            }
            "random" => {
                nargs(f, a, 0, 0)?;
                Ok(Value::Float(self.rand01()))
            }
            "uniform" => {
                nargs(f, a, 2, 2)?;
                let (x, y) = (as_f64(f, &a[0])?, as_f64(f, &a[1])?);
                Ok(Value::Float(x + (y - x) * self.rand01()))
            }
            "randint" => {
                nargs(f, a, 2, 2)?;
                let (x, y) = (as_int(f, &a[0])?, as_int(f, &a[1])?);
                if x > y {
                    return fail(format!("randint({x}, {y}) : le premier nombre doit être inférieur ou égal au second"));
                }
                let span = (y as i128 - x as i128 + 1) as u128;
                Ok(Value::Int((x as i128 + self.below(span) as i128) as i64))
            }
            "randrange" => {
                nargs(f, a, 1, 3)?;
                let mut n = [0i64, 0, 1];
                for (k, v) in a.iter().enumerate() {
                    n[k] = as_int(f, v)?;
                }
                let (x, y, s) = if a.len() == 1 {
                    (0, n[0], 1)
                } else {
                    (n[0], n[1], n[2])
                };
                if s == 0 {
                    return fail("randrange() : le pas ne peut pas être 0");
                }
                let len = range_len(x, y, s);
                if len == 0 {
                    return fail("randrange() : l'intervalle est vide");
                }
                let k = self.below(len as u128) as i128;
                Ok(Value::Int((x as i128 + k * s as i128) as i64))
            }
            "choice" => {
                nargs(f, a, 1, 1)?;
                let items = self.items_of(&a[0])?;
                if items.is_empty() {
                    return fail("choice() : la liste est vide");
                }
                let k = self.below(items.len() as u128) as usize;
                Ok(items[k].clone())
            }
            "shuffle" => {
                nargs(f, a, 1, 1)?;
                let Value::List(l) = &a[0] else {
                    return fail("shuffle() attend une liste");
                };
                let mut v = l.borrow().clone();
                for i in (1..v.len()).rev() {
                    let j = self.below(i as u128 + 1) as usize;
                    v.swap(i, j);
                }
                *l.borrow_mut() = v;
                Ok(Value::None)
            }
            _ => fail(format!("random.{f} n'est pas disponible")),
        }
    }

    fn turtle_cmd(&mut self, f: &str, a: &[Value]) -> R<Value> {
        let num = |k: usize| -> R<f64> {
            match a.get(k) {
                Some(v) => as_f64(f, v),
                None => fail(format!("{f}() : il manque un nombre")),
            }
        };
        let t = &mut self.turtle;
        match f {
            "forward" | "fd" | "avance" => t.go(num(0)?)?,
            "backward" | "bk" | "back" | "recule" => t.go(-num(0)?)?,
            "left" | "lt" | "gauche" | "tourne_gauche" => t.heading += num(0)?,
            "right" | "rt" | "droite" | "tourne_droite" => t.heading -= num(0)?,
            "goto" | "setpos" | "setposition" => {
                let (x, y) = match a {
                    [Value::Tuple(p)] if p.len() == 2 => (as_f64(f, &p[0])?, as_f64(f, &p[1])?),
                    [Value::List(p)] if p.borrow().len() == 2 => {
                        let p = p.borrow();
                        (as_f64(f, &p[0])?, as_f64(f, &p[1])?)
                    }
                    _ => {
                        nargs(f, a, 2, 2)?;
                        (num(0)?, num(1)?)
                    }
                };
                t.line_to(x, y)?;
            }
            "setx" => {
                let y = t.y;
                t.line_to(num(0)?, y)?
            }
            "sety" => {
                let x = t.x;
                t.line_to(x, num(0)?)?
            }
            "setheading" | "seth" => t.heading = num(0)?,
            "home" => {
                t.line_to(0.0, 0.0)?;
                t.heading = 0.0;
            }
            "penup" | "pu" | "up" | "leve_stylo" => t.down = false,
            "pendown" | "pd" | "down" | "pose_stylo" => t.down = true,
            "color" | "pencolor" | "couleur" => {
                if !a.is_empty() {
                    t.color = parse_color(a)?;
                }
            }
            "width" | "pensize" | "epaisseur" => {
                if !a.is_empty() {
                    t.width = num(0)?.clamp(0.0, 1000.0) as f32;
                }
            }
            "circle" => {
                let r = num(0)?;
                let extent = if a.len() > 1 { num(1)? } else { 360.0 };
                t.circle(r, extent)?;
            }
            "dot" => {
                let size = if a.is_empty() || matches!(a[0], Value::None) {
                    (t.width + 4.0).max(t.width * 2.0)
                } else {
                    num(0)?.clamp(0.0, 1000.0) as f32
                };
                let color = if a.len() > 1 {
                    parse_color(&a[1..])?
                } else {
                    t.color
                };
                if t.segs.len() >= MAX_SEGS {
                    return fail("le dessin contient trop de traits");
                }
                let p = [t.x as f32, t.y as f32];
                t.segs.push(TurtleSeg {
                    from: p,
                    to: p,
                    color,
                    width: size,
                });
            }
            "position" | "pos" => {
                return Ok(Value::tuple(vec![Value::Float(t.x), Value::Float(t.y)]))
            }
            "xcor" => return Ok(Value::Float(t.x)),
            "ycor" => return Ok(Value::Float(t.y)),
            "heading" => return Ok(Value::Float(t.heading.rem_euclid(360.0))),
            "clear" => t.segs.clear(),
            "reset" => *t = Turtle::default(),
            "Turtle" | "Screen" => return Ok(Value::Module("turtle")),
            // Commandes sans effet ici (vitesse, forme, remplissage…).
            _ => {}
        }
        Ok(Value::None)
    }
}

fn crate_target_names(t: &Expr, out: &mut std::collections::HashSet<String>) {
    match t {
        Expr::Name(n) => {
            out.insert(n.clone());
        }
        Expr::Tuple(v) | Expr::List(v) => v.iter().for_each(|x| crate_target_names(x, out)),
        _ => {}
    }
}

/// Message pour un nom inconnu, avec une piste quand on peut deviner.
fn undefined_msg(n: &str) -> String {
    let low = n.to_lowercase();
    if let Some(b) = BUILTINS
        .iter()
        .chain(super::KEYWORDS)
        .find(|b| b.to_lowercase() == low && **b != n)
    {
        return format!(
            "« {n} » n'existe pas : voulais-tu écrire « {b} » ? (Python fait la différence entre majuscules et minuscules)"
        );
    }
    for m in ["math", "random", "turtle"] {
        if module_list(m).iter().any(|q| short(q) == n) || (m == "math" && n == "pi") {
            return format!(
                "« {n} » n'existe pas : ajoute « from {m} import {n} » (ou « from {m} import * ») au début du programme"
            );
        }
    }
    format!("la variable « {n} » n'existe pas (as-tu oublié de lui donner une valeur ?)")
}
