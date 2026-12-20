//! Analyse syntaxique : transforme la suite de jetons en arbre (AST).
//!
//! Analyseur descendant récursif classique. La profondeur d'imbrication
//! (parenthèses, chaînes d'opérateurs, blocs) est bornée pour qu'aucune
//! entrée ne puisse faire déborder la pile, ni ici ni à l'exécution.

use std::collections::HashSet;
use std::rc::Rc;

use super::interp::Value;
use super::lexer::{lex, Token, T};
use super::{Fault, KEYWORDS};

/// Profondeur maximale d'imbrication (expressions et blocs confondus).
const MAX_NEST: usize = 200;

/// Mots-clés reconnus mais non pris en charge par cet éditeur.
const UNSUPPORTED: &[&str] = &[
    "class", "try", "except", "finally", "with", "lambda", "yield", "raise", "nonlocal", "async",
    "await",
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bin {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cmp {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    In,
    NotIn,
    Is,
    IsNot,
}

/// Un `for … in … if …` de compréhension.
pub struct Gen {
    pub target: Expr,
    pub iter: Expr,
    pub conds: Vec<Expr>,
}

/// Morceau de f-string : texte littéral ou champ `{expr!r:spec}`.
pub enum FPart {
    Lit(String),
    /// `label` : texte « expr= » pour la forme `{x=}`.
    Field {
        expr: Expr,
        spec: String,
        repr: bool,
        label: Option<String>,
    },
}

pub enum Expr {
    Const(Value),
    Name(String),
    List(Vec<Expr>),
    Tuple(Vec<Expr>),
    Dict(Vec<(Expr, Expr)>),
    Bin(Box<Expr>, Bin, Box<Expr>),
    Neg(Box<Expr>),
    Pos(Box<Expr>),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    /// Comparaisons enchaînées : `a < b <= c`.
    Cmp(Box<Expr>, Vec<(Cmp, Expr)>),
    Call(Box<Expr>, Vec<Expr>, Vec<(String, Expr)>),
    Attr(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    /// N'apparaît que comme indice d'un `Index`.
    Slice(Option<Box<Expr>>, Option<Box<Expr>>, Option<Box<Expr>>),
    /// `a if cond else b` : (cond, a, b).
    IfElse(Box<Expr>, Box<Expr>, Box<Expr>),
    FStr(Vec<FPart>),
    ListComp(Box<Expr>, Vec<Gen>),
    DictComp(Box<Expr>, Box<Expr>, Vec<Gen>),
}

pub struct FuncDef {
    pub name: String,
    pub params: Vec<(String, Option<Expr>)>,
    pub body: Vec<Stmt>,
    /// Noms affectés dans le corps (donc locaux), comme le décide Python.
    pub locals: HashSet<String>,
    /// Noms déclarés `global`.
    pub globals: HashSet<String>,
}

pub struct Stmt {
    pub line: usize,
    pub k: S,
}

pub enum S {
    Expr(Expr),
    /// `a = b = valeur` : toutes les cibles, puis la valeur.
    Assign(Vec<Expr>, Expr),
    Aug(Expr, Bin, Expr),
    If(Vec<(Expr, Vec<Stmt>)>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    For(Expr, Expr, Vec<Stmt>),
    Break,
    Continue,
    Pass,
    Return(Option<Expr>),
    Def(Rc<FuncDef>),
    Import(Vec<(String, Option<String>)>),
    /// Liste vide : `from m import *`.
    FromImport(String, Vec<(String, Option<String>)>),
    Global(Vec<String>),
    Assert(Expr, Option<Expr>),
    Del(Vec<Expr>),
}

struct Parser {
    toks: Vec<Token>,
    pos: usize,
    depth: usize,
    loops: usize,
    funcs: usize,
}

pub fn parse_program(src: &str) -> Result<Vec<Stmt>, Fault> {
    let mut p = Parser::new(lex(src)?);
    let mut out = Vec::new();
    while !matches!(p.peek(), T::Eof) {
        p.stmt(&mut out)?;
    }
    Ok(out)
}

/// Analyse l'expression d'un champ de f-string.
fn parse_sub_expr(code: &str, line: usize) -> Result<Expr, Fault> {
    let mut toks = lex(code).map_err(|f| Fault::at(line, f.msg))?;
    for t in &mut toks {
        t.line = line;
    }
    let mut p = Parser::new(toks);
    let e = p.exprlist()?;
    if !matches!(p.peek(), T::Newline | T::Eof) {
        return p.err("expression incorrecte entre accolades dans la f-string");
    }
    Ok(e)
}

impl Parser {
    fn new(toks: Vec<Token>) -> Self {
        Parser {
            toks,
            pos: 0,
            depth: 0,
            loops: 0,
            funcs: 0,
        }
    }

    // --- outils -----------------------------------------------------------

    fn peek(&self) -> &T {
        &self.toks[self.pos.min(self.toks.len() - 1)].t
    }
    fn peek2(&self) -> &T {
        &self.toks[(self.pos + 1).min(self.toks.len() - 1)].t
    }
    fn line(&self) -> usize {
        self.toks[self.pos.min(self.toks.len() - 1)].line
    }
    fn bump(&mut self) -> T {
        let t = self.peek().clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }
    fn is_op(&self, op: &str) -> bool {
        matches!(self.peek(), T::Op(o) if *o == op)
    }
    fn eat_op(&mut self, op: &str) -> bool {
        let ok = self.is_op(op);
        if ok {
            self.bump();
        }
        ok
    }
    fn is_kw(&self, kw: &str) -> bool {
        matches!(self.peek(), T::Name(n) if n == kw)
    }
    fn eat_kw(&mut self, kw: &str) -> bool {
        let ok = self.is_kw(kw);
        if ok {
            self.bump();
        }
        ok
    }
    fn err<X>(&self, msg: impl Into<String>) -> Result<X, Fault> {
        Err(Fault::at(self.line(), msg))
    }
    fn enter(&mut self) -> Result<(), Fault> {
        self.depth += 1;
        if self.depth > MAX_NEST {
            return self.err("programme trop imbriqué ou expression trop longue");
        }
        Ok(())
    }
    fn leave(&mut self, n: usize) {
        self.depth = self.depth.saturating_sub(n);
    }
    fn name(&mut self, what: &str) -> Result<String, Fault> {
        match self.peek().clone() {
            T::Name(n) if !KEYWORDS.contains(&n.as_str()) => {
                self.bump();
                Ok(n)
            }
            t => self.err(format!("{what} attendu, mais « {} » trouvé", t.describe())),
        }
    }

    // --- instructions -----------------------------------------------------

    fn stmt(&mut self, out: &mut Vec<Stmt>) -> Result<(), Fault> {
        let line = self.line();
        let kw = match self.peek() {
            T::Indent => {
                return self
                    .err("indentation inattendue : cette ligne est plus décalée que la précédente")
            }
            T::Dedent | T::Newline => {
                self.bump();
                return Ok(());
            }
            T::Name(n) => n.clone(),
            _ => String::new(),
        };
        let k = match kw.as_str() {
            "if" => {
                self.bump();
                self.if_stmt(line)?
            }
            "while" => {
                self.bump();
                let c = self.expr()?;
                self.colon("while", line)?;
                S::While(c, self.loop_body("while")?)
            }
            "for" => {
                self.bump();
                self.for_stmt(line)?
            }
            "def" => {
                self.bump();
                self.def_stmt(line)?
            }
            "elif" | "else" => {
                return self.err(format!(
                    "« {kw} » sans « if » juste au-dessus (vérifie l'indentation)"
                ))
            }
            _ => return self.simple_line(out),
        };
        out.push(Stmt { line, k });
        Ok(())
    }

    fn loop_body(&mut self, kw: &str) -> Result<Vec<Stmt>, Fault> {
        self.loops += 1;
        let b = self.block(kw);
        self.loops -= 1;
        b
    }

    fn colon(&mut self, kw: &str, line: usize) -> Result<(), Fault> {
        if self.eat_op(":") {
            return Ok(());
        }
        let msg = if self.is_op("=") {
            "pour comparer deux valeurs, écris « == » (le signe « = » sert à donner une valeur à une variable)".to_string()
        } else {
            format!("il manque « : » à la fin du {kw}")
        };
        Err(Fault::at(line, msg))
    }

    /// Corps d'un bloc après « : » : sur la même ligne, ou indenté dessous.
    fn block(&mut self, kw: &str) -> Result<Vec<Stmt>, Fault> {
        let mut body = Vec::new();
        if !matches!(self.peek(), T::Newline | T::Eof) {
            self.simple_line(&mut body)?;
            return Ok(body);
        }
        self.bump();
        if !matches!(self.peek(), T::Indent) {
            return self.err(format!(
                "le contenu du {kw} doit être indenté (décalé vers la droite) sous la ligne qui se termine par « : »"
            ));
        }
        self.bump();
        self.enter()?;
        while !matches!(self.peek(), T::Dedent | T::Eof) {
            self.stmt(&mut body)?;
        }
        self.leave(1);
        if matches!(self.peek(), T::Dedent) {
            self.bump();
        }
        Ok(body)
    }

    fn if_stmt(&mut self, line: usize) -> Result<S, Fault> {
        let c = self.expr()?;
        self.colon("if", line)?;
        let mut branches = vec![(c, self.block("if")?)];
        let mut els = Vec::new();
        loop {
            let l = self.line();
            if self.eat_kw("elif") {
                let c = self.expr()?;
                self.colon("elif", l)?;
                branches.push((c, self.block("elif")?));
            } else if self.eat_kw("else") {
                if self.is_kw("if") {
                    return self.err("écris « elif » au lieu de « else if »");
                }
                self.colon("else", l)?;
                els = self.block("else")?;
                break;
            } else {
                break;
            }
        }
        Ok(S::If(branches, els))
    }

    fn for_stmt(&mut self, line: usize) -> Result<S, Fault> {
        let target = self.target_list()?;
        self.check_target(&target)?;
        if !self.eat_kw("in") {
            return self.err("il manque « in » dans la boucle for (exemple : for i in range(10):)");
        }
        let it = self.exprlist()?;
        self.colon("for", line)?;
        let body = self.loop_body("for")?;
        Ok(S::For(target, it, body))
    }

    fn def_stmt(&mut self, line: usize) -> Result<S, Fault> {
        let name = self.name("nom de fonction")?;
        if !self.eat_op("(") {
            return self.err(format!("il manque « ( » après « def {name} »"));
        }
        let mut params: Vec<(String, Option<Expr>)> = Vec::new();
        loop {
            if self.eat_op(")") {
                break;
            }
            let p = self.name("nom de paramètre")?;
            if params.iter().any(|(q, _)| *q == p) {
                return self.err(format!("le paramètre « {p} » apparaît deux fois"));
            }
            if self.eat_op(":") {
                self.expr()?; // annotation de type, ignorée
            }
            let d = if self.eat_op("=") {
                Some(self.expr()?)
            } else {
                None
            };
            if d.is_none() && params.iter().any(|(_, d)| d.is_some()) {
                return self.err("un paramètre sans valeur par défaut ne peut pas suivre un paramètre qui en a une");
            }
            params.push((p, d));
            if !self.eat_op(",") {
                if !self.eat_op(")") {
                    return self.err(format!(
                        "il manque « ) » ou « , » dans la définition de « {name} »"
                    ));
                }
                break;
            }
        }
        if self.eat_op("->") {
            self.expr()?;
        }
        self.colon("def", line)?;
        let (sl, sf) = (self.loops, self.funcs);
        self.loops = 0;
        self.funcs += 1;
        let body = self.block("def");
        self.loops = sl;
        self.funcs = sf;
        let body = body?;
        let (mut globals, mut locals) = (HashSet::new(), HashSet::new());
        scan_names(&body, &mut globals, &mut locals);
        for (p, _) in &params {
            locals.insert(p.clone());
        }
        locals.retain(|n| !globals.contains(n));
        Ok(S::Def(Rc::new(FuncDef {
            name,
            params,
            body,
            locals,
            globals,
        })))
    }

    /// Instructions simples d'une ligne, séparées par « ; ».
    fn simple_line(&mut self, out: &mut Vec<Stmt>) -> Result<(), Fault> {
        loop {
            let line = self.line();
            let k = self.simple()?;
            out.push(Stmt { line, k });
            if self.eat_op(";") && !matches!(self.peek(), T::Newline | T::Eof) {
                continue;
            }
            break;
        }
        match self.peek() {
            T::Newline => {
                self.bump();
                Ok(())
            }
            T::Eof => Ok(()),
            _ => {
                let prev = self.pos.checked_sub(1).map(|k| &self.toks[k].t);
                if matches!(prev, Some(T::Name(n)) if n == "print") {
                    return self.err("il faut des parenthèses : écris print(...)");
                }
                self.err(format!(
                    "syntaxe incorrecte près de « {} » (il manque peut-être un opérateur, une virgule ou des parenthèses)",
                    self.peek().describe()
                ))
            }
        }
    }

    fn simple(&mut self) -> Result<S, Fault> {
        let kw = if let T::Name(n) = self.peek() {
            n.clone()
        } else {
            String::new()
        };
        Ok(match kw.as_str() {
            "pass" => {
                self.bump();
                S::Pass
            }
            "break" | "continue" => {
                self.bump();
                if self.loops == 0 {
                    return self.err(format!(
                        "« {kw} » ne peut s'utiliser que dans une boucle (for ou while)"
                    ));
                }
                if kw == "break" {
                    S::Break
                } else {
                    S::Continue
                }
            }
            "return" => {
                self.bump();
                if self.funcs == 0 {
                    return self.err("« return » ne peut s'utiliser que dans une fonction (def)");
                }
                if matches!(self.peek(), T::Newline | T::Eof) || self.is_op(";") {
                    S::Return(None)
                } else {
                    S::Return(Some(self.exprlist()?))
                }
            }
            "import" => {
                self.bump();
                let mut v = Vec::new();
                loop {
                    let m = self.name("nom de module")?;
                    let a = if self.eat_kw("as") {
                        Some(self.name("alias")?)
                    } else {
                        None
                    };
                    v.push((m, a));
                    if !self.eat_op(",") {
                        break;
                    }
                }
                S::Import(v)
            }
            "from" => {
                self.bump();
                let m = self.name("nom de module")?;
                if !self.eat_kw("import") {
                    return self.err(format!(
                        "il manque « import » : écris par exemple « from {m} import * »"
                    ));
                }
                if self.eat_op("*") {
                    S::FromImport(m, Vec::new())
                } else {
                    let paren = self.eat_op("(");
                    let mut v = Vec::new();
                    loop {
                        let n = self.name("nom à importer")?;
                        let a = if self.eat_kw("as") {
                            Some(self.name("alias")?)
                        } else {
                            None
                        };
                        v.push((n, a));
                        if !self.eat_op(",") || (paren && self.is_op(")")) {
                            break;
                        }
                    }
                    if paren && !self.eat_op(")") {
                        return self.err("il manque « ) » à la fin de la liste importée");
                    }
                    S::FromImport(m, v)
                }
            }
            "global" => {
                self.bump();
                let mut v = Vec::new();
                loop {
                    v.push(self.name("nom de variable")?);
                    if !self.eat_op(",") {
                        break;
                    }
                }
                S::Global(v)
            }
            "assert" => {
                self.bump();
                let c = self.expr()?;
                let m = if self.eat_op(",") {
                    Some(self.expr()?)
                } else {
                    None
                };
                S::Assert(c, m)
            }
            "del" => {
                self.bump();
                let ts = match self.exprlist()? {
                    Expr::Tuple(v) => v,
                    e => vec![e],
                };
                if ts
                    .iter()
                    .any(|t| !matches!(t, Expr::Name(_) | Expr::Index(..)))
                {
                    return self.err(
                        "del s'utilise avec une variable ou un élément, par exemple : del liste[0]",
                    );
                }
                S::Del(ts)
            }
            _ => self.expr_stmt()?,
        })
    }

    fn expr_stmt(&mut self) -> Result<S, Fault> {
        let e = self.exprlist()?;
        if self.is_op("=") {
            let mut targets = vec![e];
            let value = loop {
                self.bump();
                let v = self.exprlist()?;
                if self.is_op("=") {
                    targets.push(v);
                } else {
                    break v;
                }
            };
            for t in &targets {
                self.check_target(t)?;
            }
            return Ok(S::Assign(targets, value));
        }
        let aug = match self.peek() {
            T::Op("+=") => Some(Bin::Add),
            T::Op("-=") => Some(Bin::Sub),
            T::Op("*=") => Some(Bin::Mul),
            T::Op("/=") => Some(Bin::Div),
            T::Op("//=") => Some(Bin::FloorDiv),
            T::Op("%=") => Some(Bin::Mod),
            T::Op("**=") => Some(Bin::Pow),
            _ => None,
        };
        if let Some(op) = aug {
            let sym = self.peek().describe();
            self.bump();
            if !matches!(e, Expr::Name(_) | Expr::Index(..)) {
                return self.err(format!("à gauche de « {sym} » il faut une variable"));
            }
            let v = self.exprlist()?;
            return Ok(S::Aug(e, op, v));
        }
        Ok(S::Expr(e))
    }

    fn check_target(&self, t: &Expr) -> Result<(), Fault> {
        match t {
            Expr::Name(_) | Expr::Index(..) => Ok(()),
            Expr::Tuple(v) | Expr::List(v) => v.iter().try_for_each(|x| self.check_target(x)),
            Expr::Call(..) => {
                self.err("on ne peut pas donner une valeur à un appel de fonction : à gauche du « = » il faut un nom de variable")
            }
            _ => self.err("on ne peut pas donner une valeur à cette expression : à gauche du « = » il faut un nom de variable"),
        }
    }

    // --- expressions ------------------------------------------------------

    /// Une ou plusieurs expressions séparées par des virgules (tuple implicite).
    fn exprlist(&mut self) -> Result<Expr, Fault> {
        let first = self.expr()?;
        if !self.is_op(",") {
            return Ok(first);
        }
        let mut items = vec![first];
        while self.eat_op(",") {
            let end = matches!(self.peek(), T::Newline | T::Eof)
                || matches!(self.peek(), T::Op(o) if [")", "=", ":", ";", "]", "}"].contains(o) || o.ends_with('='))
                || self.is_kw("in");
            if end {
                break;
            }
            items.push(self.expr()?);
        }
        Ok(Expr::Tuple(items))
    }

    /// Expression complète, y compris `a if c else b`.
    fn expr(&mut self) -> Result<Expr, Fault> {
        self.enter()?;
        let r = self.ternary();
        self.leave(1);
        r
    }

    fn ternary(&mut self) -> Result<Expr, Fault> {
        let a = self.or()?;
        if !self.eat_kw("if") {
            return Ok(a);
        }
        let c = self.or()?;
        if !self.eat_kw("else") {
            return self
                .err("il manque « else » dans l'expression « valeur if condition else autre »");
        }
        let b = self.expr()?;
        Ok(Expr::IfElse(Box::new(c), Box::new(a), Box::new(b)))
    }

    fn or(&mut self) -> Result<Expr, Fault> {
        let mut a = self.and()?;
        let mut n = 0;
        while self.eat_kw("or") {
            self.enter()?;
            n += 1;
            let b = self.and()?;
            a = Expr::Or(Box::new(a), Box::new(b));
        }
        self.leave(n);
        Ok(a)
    }

    fn and(&mut self) -> Result<Expr, Fault> {
        let mut a = self.not()?;
        let mut n = 0;
        while self.eat_kw("and") {
            self.enter()?;
            n += 1;
            let b = self.not()?;
            a = Expr::And(Box::new(a), Box::new(b));
        }
        self.leave(n);
        Ok(a)
    }

    fn not(&mut self) -> Result<Expr, Fault> {
        if self.eat_kw("not") {
            self.enter()?;
            let e = self.not();
            self.leave(1);
            return Ok(Expr::Not(Box::new(e?)));
        }
        self.cmp()
    }

    fn cmp(&mut self) -> Result<Expr, Fault> {
        let a = self.arith()?;
        let mut ops = Vec::new();
        loop {
            let op = match self.peek() {
                T::Op("<") => Cmp::Lt,
                T::Op("<=") => Cmp::Le,
                T::Op(">") => Cmp::Gt,
                T::Op(">=") => Cmp::Ge,
                T::Op("==") => Cmp::Eq,
                T::Op("!=") => Cmp::Ne,
                T::Name(n) if n == "in" => Cmp::In,
                T::Name(n) if n == "not" && matches!(self.peek2(), T::Name(m) if m == "in") => {
                    self.bump();
                    Cmp::NotIn
                }
                T::Name(n) if n == "is" => {
                    if matches!(self.peek2(), T::Name(m) if m == "not") {
                        self.bump();
                        Cmp::IsNot
                    } else {
                        Cmp::Is
                    }
                }
                _ => break,
            };
            self.bump();
            ops.push((op, self.arith()?));
        }
        Ok(if ops.is_empty() {
            a
        } else {
            Expr::Cmp(Box::new(a), ops)
        })
    }

    fn arith(&mut self) -> Result<Expr, Fault> {
        let mut a = self.term()?;
        let mut n = 0;
        loop {
            let op = match self.peek() {
                T::Op("+") => Bin::Add,
                T::Op("-") => Bin::Sub,
                _ => break,
            };
            self.bump();
            self.enter()?;
            n += 1;
            let b = self.term()?;
            a = Expr::Bin(Box::new(a), op, Box::new(b));
        }
        self.leave(n);
        Ok(a)
    }

    fn term(&mut self) -> Result<Expr, Fault> {
        let mut a = self.unary()?;
        let mut n = 0;
        loop {
            let op = match self.peek() {
                T::Op("*") => Bin::Mul,
                T::Op("/") => Bin::Div,
                T::Op("//") => Bin::FloorDiv,
                T::Op("%") => Bin::Mod,
                _ => break,
            };
            self.bump();
            self.enter()?;
            n += 1;
            let b = self.unary()?;
            a = Expr::Bin(Box::new(a), op, Box::new(b));
        }
        self.leave(n);
        Ok(a)
    }

    fn unary(&mut self) -> Result<Expr, Fault> {
        let neg = self.is_op("-");
        if neg || self.is_op("+") {
            self.bump();
            self.enter()?;
            let e = self.unary();
            self.leave(1);
            let e = Box::new(e?);
            return Ok(if neg { Expr::Neg(e) } else { Expr::Pos(e) });
        }
        self.power()
    }

    fn power(&mut self) -> Result<Expr, Fault> {
        let base = self.postfix()?;
        if !self.eat_op("**") {
            return Ok(base);
        }
        self.enter()?;
        let exp = self.unary();
        self.leave(1);
        Ok(Expr::Bin(Box::new(base), Bin::Pow, Box::new(exp?)))
    }

    fn postfix(&mut self) -> Result<Expr, Fault> {
        let mut e = self.atom()?;
        let mut n = 0;
        let r = loop {
            let open = self.line();
            if self.eat_op("(") {
                let (args, kws) = match self.call_args(open) {
                    Ok(x) => x,
                    Err(f) => break Err(f),
                };
                e = Expr::Call(Box::new(e), args, kws);
            } else if self.eat_op("[") {
                let idx = match self.subscript() {
                    Ok(x) => x,
                    Err(f) => break Err(f),
                };
                if let Err(f) = self.close("]", "[", open) {
                    break Err(f);
                }
                e = Expr::Index(Box::new(e), Box::new(idx));
            } else if self.eat_op(".") {
                match self.name("nom de méthode ou d'attribut") {
                    Ok(name) => e = Expr::Attr(Box::new(e), name),
                    Err(f) => break Err(f),
                }
            } else {
                break Ok(e);
            }
            n += 1;
            if let Err(f) = self.enter() {
                break Err(f);
            }
        };
        self.leave(n);
        r
    }

    /// Fin d'un groupe ouvert ligne `open_line` : message adapté si oubli.
    fn close(&mut self, op: &str, open_ch: &str, open_line: usize) -> Result<(), Fault> {
        if self.eat_op(op) {
            return Ok(());
        }
        if self.line() > open_line || matches!(self.peek(), T::Newline | T::Eof) {
            return Err(Fault::at(
                open_line,
                format!("il manque « {op} » pour fermer le « {open_ch} » ouvert sur cette ligne"),
            ));
        }
        self.err(format!(
            "il manque « {op} » ou une virgule « , » près de « {} »",
            self.peek().describe()
        ))
    }

    #[allow(clippy::type_complexity)]
    fn call_args(&mut self, open: usize) -> Result<(Vec<Expr>, Vec<(String, Expr)>), Fault> {
        let mut args = Vec::new();
        let mut kws: Vec<(String, Expr)> = Vec::new();
        loop {
            if self.eat_op(")") {
                break;
            }
            let kwname = match (self.peek(), self.peek2()) {
                (T::Name(n), T::Op("=")) if !KEYWORDS.contains(&n.as_str()) => Some(n.clone()),
                _ => None,
            };
            if let Some(n) = kwname {
                self.bump();
                self.bump();
                if kws.iter().any(|(k, _)| *k == n) {
                    return self.err(format!("l'argument « {n} » est donné deux fois"));
                }
                let v = self.expr()?;
                kws.push((n, v));
            } else {
                if !kws.is_empty() {
                    return self.err(
                        "un argument sans nom ne peut pas suivre un argument nommé (comme sep=...)",
                    );
                }
                let mut e = self.expr()?;
                if self.is_kw("for") {
                    let g = self.comp_gens()?;
                    e = Expr::ListComp(Box::new(e), g);
                }
                args.push(e);
            }
            if !self.eat_op(",") {
                self.close(")", "(", open)?;
                break;
            }
        }
        Ok((args, kws))
    }

    fn subscript(&mut self) -> Result<Expr, Fault> {
        let lo = if self.is_op(":") {
            None
        } else {
            Some(Box::new(self.expr()?))
        };
        if !self.eat_op(":") {
            return match lo {
                Some(e) => Ok(*e),
                None => self.err("indice manquant entre [ ]"),
            };
        }
        let hi = if self.is_op(":") || self.is_op("]") {
            None
        } else {
            Some(Box::new(self.expr()?))
        };
        let step = if self.eat_op(":") && !self.is_op("]") {
            Some(Box::new(self.expr()?))
        } else {
            None
        };
        Ok(Expr::Slice(lo, hi, step))
    }

    /// Cible de boucle `for` : nom, élément ou tuple de cibles (sans `in`).
    fn target_list(&mut self) -> Result<Expr, Fault> {
        let first = self.postfix()?;
        if !self.is_op(",") {
            return Ok(first);
        }
        let mut items = vec![first];
        while self.eat_op(",") {
            if self.is_kw("in") {
                break;
            }
            items.push(self.postfix()?);
        }
        Ok(Expr::Tuple(items))
    }

    fn comp_gens(&mut self) -> Result<Vec<Gen>, Fault> {
        let mut gens = Vec::new();
        while self.eat_kw("for") {
            let target = self.target_list()?;
            self.check_target(&target)?;
            if !self.eat_kw("in") {
                return self.err(
                    "il manque « in » dans la compréhension (exemple : [x * 2 for x in liste])",
                );
            }
            let iter = self.or()?;
            let mut conds = Vec::new();
            while self.eat_kw("if") {
                conds.push(self.or()?);
            }
            gens.push(Gen {
                target,
                iter,
                conds,
            });
        }
        Ok(gens)
    }

    fn atom(&mut self) -> Result<Expr, Fault> {
        let line = self.line();
        let t = self.bump();
        Ok(match t {
            T::Int(i) => Expr::Const(Value::Int(i)),
            T::Float(f) => Expr::Const(Value::Float(f)),
            T::Str(_) | T::FStr(_) => {
                // Chaînes adjacentes concaténées : "a" "b" f"{c}".
                let mut parts = Vec::new();
                let mut lit = String::new();
                let mut is_f = false;
                let mut tok = t;
                loop {
                    match tok {
                        T::Str(s) => lit.push_str(&s),
                        T::FStr(s) => {
                            is_f = true;
                            if !lit.is_empty() {
                                parts.push(FPart::Lit(std::mem::take(&mut lit)));
                            }
                            fstring_parts(&s, line, &mut parts)?;
                        }
                        _ => {}
                    }
                    if matches!(self.peek(), T::Str(_) | T::FStr(_)) {
                        tok = self.bump();
                    } else {
                        break;
                    }
                }
                if !is_f {
                    Expr::Const(Value::str(&lit))
                } else {
                    if !lit.is_empty() {
                        parts.push(FPart::Lit(lit));
                    }
                    Expr::FStr(parts)
                }
            }
            T::Name(n) => match n.as_str() {
                "True" => Expr::Const(Value::Bool(true)),
                "False" => Expr::Const(Value::Bool(false)),
                "None" => Expr::Const(Value::None),
                k if UNSUPPORTED.contains(&k) => {
                    return Err(Fault::at(
                        line,
                        format!("« {k} » n'est pas pris en charge dans cet éditeur"),
                    ))
                }
                k if KEYWORDS.contains(&k) => {
                    return Err(Fault::at(line, format!("mot-clé « {k} » mal placé")))
                }
                _ => Expr::Name(n),
            },
            T::Op("(") => {
                if self.eat_op(")") {
                    return Ok(Expr::Tuple(Vec::new()));
                }
                let e = self.expr()?;
                if self.is_kw("for") {
                    let g = self.comp_gens()?;
                    self.close(")", "(", line)?;
                    Expr::ListComp(Box::new(e), g)
                } else if self.is_op(",") {
                    let mut items = vec![e];
                    while self.eat_op(",") {
                        if self.is_op(")") {
                            break;
                        }
                        items.push(self.expr()?);
                    }
                    self.close(")", "(", line)?;
                    Expr::Tuple(items)
                } else {
                    self.close(")", "(", line)?;
                    e
                }
            }
            T::Op("[") => {
                if self.eat_op("]") {
                    return Ok(Expr::List(Vec::new()));
                }
                let e = self.expr()?;
                if self.is_kw("for") {
                    let g = self.comp_gens()?;
                    self.close("]", "[", line)?;
                    Expr::ListComp(Box::new(e), g)
                } else {
                    let mut items = vec![e];
                    while self.eat_op(",") {
                        if self.is_op("]") {
                            break;
                        }
                        items.push(self.expr()?);
                    }
                    self.close("]", "[", line)?;
                    Expr::List(items)
                }
            }
            T::Op("{") => {
                if self.eat_op("}") {
                    return Ok(Expr::Dict(Vec::new()));
                }
                let k = self.expr()?;
                if !self.eat_op(":") {
                    return self.err(
                        "les ensembles { } ne sont pas pris en charge : utilise une liste [ ], ou écris clé: valeur pour un dictionnaire",
                    );
                }
                let v = self.expr()?;
                if self.is_kw("for") {
                    let g = self.comp_gens()?;
                    self.close("}", "{", line)?;
                    Expr::DictComp(Box::new(k), Box::new(v), g)
                } else {
                    let mut pairs = vec![(k, v)];
                    while self.eat_op(",") {
                        if self.is_op("}") {
                            break;
                        }
                        let k = self.expr()?;
                        if !self.eat_op(":") {
                            return self
                                .err("il manque « : » entre la clé et la valeur du dictionnaire");
                        }
                        let v = self.expr()?;
                        pairs.push((k, v));
                    }
                    self.close("}", "{", line)?;
                    Expr::Dict(pairs)
                }
            }
            T::Newline | T::Eof => {
                return Err(Fault::at(
                    line,
                    "expression incomplète : il manque quelque chose en fin de ligne",
                ))
            }
            T::Indent | T::Dedent => return Err(Fault::at(line, "indentation inattendue")),
            t => {
                return Err(Fault::at(
                    line,
                    format!("syntaxe incorrecte près de « {} »", t.describe()),
                ))
            }
        })
    }
}

/// Découpe le contenu d'une f-string en littéraux et champs `{…}`.
fn fstring_parts(s: &str, line: usize, parts: &mut Vec<FPart>) -> Result<(), Fault> {
    let c: Vec<char> = s.chars().collect();
    let mut lit = String::new();
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '{' if c.get(i + 1) == Some(&'{') => {
                lit.push('{');
                i += 2;
            }
            '}' if c.get(i + 1) == Some(&'}') => {
                lit.push('}');
                i += 2;
            }
            '}' => {
                return Err(Fault::at(
                    line,
                    "accolade « } » seule dans la f-string (écris « }} »)",
                ))
            }
            '{' => {
                // Cherche l'accolade fermante en tenant compte des parenthèses et chaînes.
                let (mut depth, mut j) = (0usize, i + 1);
                let (mut quote, mut colon, mut bang) = (None, None, None);
                while j < c.len() {
                    let ch = c[j];
                    if let Some(q) = quote {
                        if ch == q {
                            quote = None;
                        }
                    } else if ch == '\'' || ch == '"' {
                        quote = Some(ch);
                    } else if "([{".contains(ch) {
                        depth += 1;
                    } else if ")]".contains(ch) || (ch == '}' && depth > 0) {
                        depth = depth.saturating_sub(1);
                    } else if ch == '}' {
                        break;
                    } else if ch == ':' && depth == 0 && colon.is_none() {
                        colon = Some(j);
                    } else if ch == '!'
                        && depth == 0
                        && colon.is_none()
                        && c.get(j + 1) != Some(&'=')
                    {
                        bang = Some(j);
                    }
                    j += 1;
                }
                if j >= c.len() {
                    return Err(Fault::at(
                        line,
                        "accolade « { » non fermée dans la f-string",
                    ));
                }
                let code_end = bang.or(colon).unwrap_or(j);
                let mut code: String = c[i + 1..code_end].iter().collect();
                let spec: String = colon
                    .map(|k| c[k + 1..j].iter().collect())
                    .unwrap_or_default();
                let bang_r = bang.is_some_and(|b| c.get(b + 1) == Some(&'r'));
                let mut label = None;
                let trimmed = code.trim_end().to_string();
                if trimmed.ends_with('=')
                    && !["==", "!=", "<=", ">="]
                        .iter()
                        .any(|o| trimmed.ends_with(o))
                {
                    label = Some(code.clone());
                    code = trimmed[..trimmed.len() - 1].to_string();
                }
                if code.trim().is_empty() {
                    return Err(Fault::at(
                        line,
                        "expression vide entre accolades dans la f-string",
                    ));
                }
                let expr = parse_sub_expr(code.trim(), line)?;
                if !lit.is_empty() {
                    parts.push(FPart::Lit(std::mem::take(&mut lit)));
                }
                let repr = bang_r || (label.is_some() && spec.is_empty());
                parts.push(FPart::Field {
                    expr,
                    spec,
                    repr,
                    label,
                });
                i = j + 1;
            }
            ch => {
                lit.push(ch);
                i += 1;
            }
        }
    }
    if !lit.is_empty() {
        parts.push(FPart::Lit(lit));
    }
    Ok(())
}

/// Relève les noms affectés (locaux) et déclarés `global` d'un corps de fonction.
fn scan_names(body: &[Stmt], g: &mut HashSet<String>, l: &mut HashSet<String>) {
    for s in body {
        match &s.k {
            S::Assign(ts, _) => ts.iter().for_each(|t| target_names(t, l)),
            S::Aug(t, _, _) => target_names(t, l),
            S::For(t, _, b) => {
                target_names(t, l);
                scan_names(b, g, l);
            }
            S::While(_, b) => scan_names(b, g, l),
            S::If(br, els) => {
                br.iter().for_each(|(_, b)| scan_names(b, g, l));
                scan_names(els, g, l);
            }
            S::Def(f) => {
                l.insert(f.name.clone());
            }
            S::Import(v) | S::FromImport(_, v) => {
                for (n, a) in v {
                    l.insert(a.clone().unwrap_or_else(|| n.clone()));
                }
            }
            S::Global(v) => g.extend(v.iter().cloned()),
            S::Del(ts) => ts.iter().for_each(|t| target_names(t, l)),
            _ => {}
        }
    }
}

fn target_names(t: &Expr, l: &mut HashSet<String>) {
    match t {
        Expr::Name(n) => {
            l.insert(n.clone());
        }
        Expr::Tuple(v) | Expr::List(v) => v.iter().for_each(|x| target_names(x, l)),
        _ => {}
    }
}
