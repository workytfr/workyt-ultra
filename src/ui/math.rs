//! Éditeur de formules : on compose au clavier ou en glissant des briques
//! (« fraction », « racine », « réaction »…) depuis le catalogue. Le LaTeX reste
//! accessible des deux côtés : on peut le coller, le corriger, le copier.

use super::widgets;
use crate::editor::Editor;
use crate::math::layout::{self, Hit, MBox, Path};
use crate::math::palette::{self, Item, CATEGORIES};
use crate::math::{self, Atom, Row};
use crate::model::*;
use crate::plot::calculation::{self, Hint};
use crate::theme;
use egui::{pos2, vec2, Color32, Id, Pos2, Rect, RichText, Sense, Stroke, Ui};
use egui_phosphor::regular as ph;

/// Taille du corps dans l'éditeur (points d'écran).
const EDIT_SIZE: f32 = 34.0;
/// Taille par défaut d'une formule posée sur la fiche.
pub const PAGE_SIZE: f32 = 22.0;

#[derive(Clone, Default, PartialEq, Debug)]
struct Cursor {
    path: Path,
    pos: usize,
}

pub struct Session {
    root: Row,
    cur: Cursor,
    /// Début de la sélection (dans la même ligne que le curseur).
    anchor: Option<usize>,
    undo: Vec<(Row, Cursor)>,
    redo: Vec<(Row, Cursor)>,
    /// Élément de la fiche à mettre à jour (None = nouvelle formule).
    pub target: Option<u64>,
    color: Rgba,
    size: f32,
    search: String,
    cat: usize,
    latex: String,
    latex_error: bool,
    chem: String,
    /// Commande en cours de frappe après « \ ».
    cmd: Option<String>,
    /// Mode texte : les lettres tapées s'écrivent droit, espaces compris.
    text_mode: bool,
    /// Brique en cours de glisser-déposer.
    drag: Option<&'static str>,
    focus_canvas: bool,
    ignored_calculation: Option<Row>,
}

impl Session {
    pub fn new(latex: &str, target: Option<u64>) -> Self {
        let root = math::parse(latex);
        let mut s = Self {
            cur: Cursor {
                path: Vec::new(),
                pos: root.len(),
            },
            root,
            anchor: None,
            undo: Vec::new(),
            redo: Vec::new(),
            target,
            color: Rgba::hex(0x1A1512),
            size: PAGE_SIZE,
            search: String::new(),
            cat: 0,
            latex: String::new(),
            latex_error: false,
            chem: String::new(),
            cmd: None,
            text_mode: false,
            drag: None,
            focus_canvas: true,
            ignored_calculation: None,
        };
        // Un modèle avec des cases vides : on se place directement dans la première.
        if let Some(c) = first_empty(&s.root, &[], 0, usize::MAX) {
            s.cur = c;
        }
        s.latex = math::to_wk(&s.root);
        s
    }

    pub fn for_element(e: &Element) -> Option<Self> {
        let Kind::Math(m) = &e.kind else { return None };
        let mut s = Self::new(&m.src, Some(e.id));
        s.color = m.color;
        s.size = m.size;
        s.cur = Cursor {
            path: Vec::new(),
            pos: s.root.len(),
        };
        Some(s)
    }

    // ───────────── Accès à l'arbre ─────────────

    fn row(&self, path: &[(usize, usize)]) -> Option<&Row> {
        let mut r = &self.root;
        for (ai, slot) in path {
            r = r.get(*ai)?.slot(*slot)?;
        }
        Some(r)
    }

    fn row_mut(&mut self, path: &[(usize, usize)]) -> Option<&mut Row> {
        let mut r = &mut self.root;
        for (ai, slot) in path {
            r = r.get_mut(*ai)?.slot_mut(*slot)?;
        }
        Some(r)
    }

    fn cur_row(&self) -> &Row {
        static EMPTY: Row = Vec::new();
        self.row(&self.cur.path).unwrap_or(&EMPTY)
    }

    /// Remet le curseur sur une position valide après une modification.
    fn fix_cursor(&mut self) {
        while self.row(&self.cur.path).is_none() {
            if let Some((ai, _)) = self.cur.path.pop() {
                self.cur.pos = ai;
            } else {
                break;
            }
        }
        let len = self.cur_row().len();
        self.cur.pos = self.cur.pos.min(len);
        if let Some(a) = self.anchor {
            self.anchor = Some(a.min(len));
        }
    }

    fn checkpoint(&mut self) {
        self.undo.push((self.root.clone(), self.cur.clone()));
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn undo(&mut self) {
        if let Some((r, c)) = self.undo.pop() {
            self.redo.push((
                std::mem::replace(&mut self.root, r),
                std::mem::replace(&mut self.cur, c),
            ));
            self.anchor = None;
            self.fix_cursor();
        }
    }

    fn redo(&mut self) {
        if let Some((r, c)) = self.redo.pop() {
            self.undo.push((
                std::mem::replace(&mut self.root, r),
                std::mem::replace(&mut self.cur, c),
            ));
            self.anchor = None;
            self.fix_cursor();
        }
    }

    fn selection(&self) -> Option<(usize, usize)> {
        let a = self.anchor?;
        (a != self.cur.pos).then(|| (a.min(self.cur.pos), a.max(self.cur.pos)))
    }

    fn take_selection(&mut self) -> Option<Row> {
        let (a, b) = self.selection()?;
        let path = self.cur.path.clone();
        let row = self.row_mut(&path)?;
        let taken: Row = row.drain(a..b).collect();
        self.cur.pos = a;
        self.anchor = None;
        Some(taken)
    }

    // ───────────── Insertion ─────────────

    /// Insère des atomes au curseur. Une sélection est placée dans la première case vide
    /// (sélectionner « x+1 » puis choisir « Racine » donne √(x+1)).
    fn insert(&mut self, mut atoms: Row) {
        if atoms.is_empty() {
            return;
        }
        self.checkpoint();
        if let Some(sel) = self.take_selection() {
            if let Some(c) = first_empty(&atoms, &[], 0, usize::MAX) {
                if let Some(r) = row_in(&mut atoms, &c.path) {
                    r.splice(c.pos..c.pos, sel);
                }
            }
        }
        // Exposant/indice : on complète celui qui est déjà là plutôt que d'en empiler un second.
        if let (
            Some(Atom::Scripts {
                sup: nsup,
                sub: nsub,
            }),
            true,
        ) = (atoms.first().cloned(), self.cur.pos > 0)
        {
            let pos = self.cur.pos;
            let path = self.cur.path.clone();
            if let Some(Some(Atom::Scripts { sup, sub })) =
                self.row_mut(&path).map(|r| r.get_mut(pos - 1))
            {
                if (nsup.is_none() || sup.is_none()) && (nsub.is_none() || sub.is_none()) {
                    let slot = if nsup.is_some() { 0 } else { 1 };
                    if nsup.is_some() {
                        *sup = nsup;
                    }
                    if nsub.is_some() {
                        *sub = nsub;
                    }
                    self.cur.path.push((pos - 1, slot));
                    self.cur.pos = 0;
                    return;
                }
            }
        }
        let pos = self.cur.pos;
        let n = atoms.len();
        let empty = first_empty(&atoms, &[], 0, usize::MAX);
        let path = self.cur.path.clone();
        if let Some(r) = self.row_mut(&path) {
            r.splice(pos..pos, atoms);
        }
        match empty {
            Some(c) => {
                let (first, rest) = c.path.split_first().map(|(f, r)| (*f, r.to_vec())).unwrap();
                self.cur.path.push((pos + first.0, first.1));
                self.cur.path.extend(rest);
                self.cur.pos = c.pos;
            }
            None => self.cur.pos = pos + n,
        }
    }

    fn insert_latex(&mut self, latex: &str) {
        let atoms = math::parse(latex);
        self.insert(atoms);
    }

    fn script(&mut self, sup: bool) {
        let slot = if sup { 0 } else { 1 };
        let pos = self.cur.pos;
        let path = self.cur.path.clone();
        // Déjà un exposant juste avant : on y entre.
        if pos > 0 {
            if let Some(Some(Atom::Scripts { sup: s, sub: b })) =
                self.row_mut(&path).map(|r| r.get_mut(pos - 1))
            {
                let target = if sup { s } else { b };
                if target.is_none() {
                    *target = Some(Row::new());
                }
                self.cur.path.push((pos - 1, slot));
                self.cur.pos = self.row(&self.cur.path).map_or(0, |r| r.len());
                return;
            }
        }
        self.insert(vec![if sup {
            Atom::Scripts {
                sup: Some(Row::new()),
                sub: None,
            }
        } else {
            Atom::Scripts {
                sup: None,
                sub: Some(Row::new()),
            }
        }]);
    }

    /// « / » : ce qui précède devient le numérateur.
    fn fraction(&mut self) {
        if self.selection().is_some() {
            self.insert(vec![Atom::Frac(Row::new(), Row::new())]);
            return;
        }
        self.checkpoint();
        let pos = self.cur.pos;
        let path = self.cur.path.clone();
        let Some(row) = self.row_mut(&path) else {
            return;
        };
        let mut start = pos;
        // Exposants accrochés, puis l'atome (ou une suite de chiffres et lettres).
        while start > 0 && matches!(row[start - 1], Atom::Scripts { .. }) {
            start -= 1;
        }
        if start > 0 {
            if row[start - 1].is_compound()
                || matches!(row[start - 1], Atom::Func(_) | Atom::Text(_))
            {
                start -= 1;
            } else {
                while start > 0
                    && matches!(&row[start - 1], Atom::Sym(s) if s.chars().all(|c| c.is_alphanumeric() || c == '.' || c == ','))
                {
                    start -= 1;
                }
            }
        }
        let num: Row = row.drain(start..pos).collect();
        let into_den = !num.is_empty();
        row.insert(start, Atom::Frac(num, Row::new()));
        self.cur.path.push((start, if into_den { 1 } else { 0 }));
        self.cur.pos = 0;
    }

    fn type_char(&mut self, c: char) {
        if let Some(cmd) = &mut self.cmd {
            if c.is_ascii_alphabetic() {
                cmd.push(c);
                return;
            }
            self.finish_command();
            if c == ' ' {
                return;
            }
        }
        if self.text_mode {
            self.checkpoint();
            let pos = self.cur.pos;
            let path = self.cur.path.clone();
            if let Some(row) = self.row_mut(&path) {
                if pos > 0 {
                    if let Atom::Text(t) = &mut row[pos - 1] {
                        t.push(c);
                        return;
                    }
                }
                row.insert(pos, Atom::Text(c.to_string()));
                self.cur.pos += 1;
            }
            return;
        }
        match c {
            ' ' => {}
            '\\' => self.cmd = Some(String::new()),
            '^' => self.script(true),
            '_' => self.script(false),
            '/' => self.fraction(),
            '(' => self.insert(vec![Atom::Delim {
                l: "(".into(),
                r: ")".into(),
                body: Row::new(),
            }]),
            '[' => self.insert(vec![Atom::Delim {
                l: "[".into(),
                r: "]".into(),
                body: Row::new(),
            }]),
            '{' => self.insert(vec![Atom::Delim {
                l: "{".into(),
                r: "}".into(),
                body: Row::new(),
            }]),
            '|' if !self.inside_delim("|") => self.insert(vec![Atom::Delim {
                l: "|".into(),
                r: "|".into(),
                body: Row::new(),
            }]),
            ')' | ']' | '}' | '|'
                if self.inside_delim(&c.to_string()) && self.cur.pos == self.cur_row().len() =>
            {
                let (ai, _) = self.cur.path.pop().unwrap();
                self.cur.pos = ai + 1;
            }
            _ => {
                let s = match c {
                    '*' => "×".to_string(),
                    '-' => "−".to_string(),
                    c => c.to_string(),
                };
                self.insert(vec![Atom::Sym(s)]);
                self.combine();
            }
        }
    }

    fn inside_delim(&self, r: &str) -> bool {
        let Some((ai, _)) = self.cur.path.last() else {
            return false;
        };
        let parent = &self.cur.path[..self.cur.path.len() - 1];
        matches!(self.row(parent).and_then(|row| row.get(*ai)), Some(Atom::Delim { r: rr, .. }) if rr == r)
    }

    /// Combinaisons de touches et mots reconnus : <= ≤, -> →, sqrt, pi, alpha, sin…
    fn combine(&mut self) {
        let pos = self.cur.pos;
        let path = self.cur.path.clone();
        let Some(row) = self.row_mut(&path) else {
            return;
        };
        let sym = |a: &Atom| match a {
            Atom::Sym(s) => Some(s.clone()),
            _ => None,
        };
        if pos >= 2 {
            if let (Some(a), Some(b)) = (sym(&row[pos - 2]), sym(&row[pos - 1])) {
                let merged = match (a.as_str(), b.as_str()) {
                    ("<", "=") => Some("≤"),
                    (">", "=") => Some("≥"),
                    ("!", "=") => Some("≠"),
                    ("−", ">") => Some("→"),
                    ("=", ">") => Some("⇒"),
                    ("<", "−") => Some("←"),
                    ("+", "−") => Some("±"),
                    ("~", "=") => Some("≈"),
                    _ => None,
                };
                if let Some(m) = merged {
                    row.drain(pos - 2..pos);
                    row.insert(pos - 2, Atom::Sym(m.into()));
                    self.cur.pos = pos - 1;
                    return;
                }
            }
        }
        // Mot tapé en lettres ?
        let mut start = pos;
        while start > 0
            && matches!(&row[start - 1], Atom::Sym(s) if s.len() == 1 && s.chars().all(|c| c.is_ascii_alphabetic()))
        {
            start -= 1;
        }
        let word: String = row[start..pos].iter().filter_map(sym).collect();
        const WORDS: &[(&str, &str)] = &[
            ("sqrt", "\\sqrt{}"),
            ("racine", "\\sqrt{}"),
            ("sum", "\\sum_{}^{}"),
            ("int", "\\int_{}^{}"),
            ("lim", "\\lim_{}"),
            ("infty", "\\infty"),
            ("infini", "\\infty"),
            ("alpha", "\\alpha"),
            ("beta", "\\beta"),
            ("gamma", "\\gamma"),
            ("delta", "\\delta"),
            ("Delta", "\\Delta"),
            ("theta", "\\theta"),
            ("lambda", "\\lambda"),
            ("sigma", "\\sigma"),
            ("omega", "\\omega"),
            ("Omega", "\\Omega"),
            ("epsilon", "\\varepsilon"),
            ("rho", "\\rho"),
            ("tau", "\\tau"),
            ("phi", "\\varphi"),
            ("pi", "\\pi"),
            ("arcsin", "\\arcsin"),
            ("arccos", "\\arccos"),
            ("arctan", "\\arctan"),
            ("sin", "\\sin"),
            ("cos", "\\cos"),
            ("tan", "\\tan"),
            ("ln", "\\ln"),
            ("log", "\\log"),
            ("exp", "\\exp"),
            ("vec", "\\vec{}"),
            ("text", "\\text{}"),
        ];
        if let Some((w, latex)) = WORDS.iter().find(|(w, _)| word.ends_with(w)) {
            // « pi » au milieu d'un mot plus long (ex. « pile ») : on ne touche à rien.
            if word.len() > w.len() && matches!(*w, "pi" | "ln" | "rho" | "tau") {
                return;
            }
            let from = pos - w.len();
            row.drain(from..pos);
            self.cur.pos = from;
            if *w == "text" {
                self.text_mode = true;
                return;
            }
            let atoms = math::parse(latex);
            // Pas de point d'annulation intermédiaire : l'insertion en crée un.
            self.insert(atoms);
            self.undo.pop();
        }
    }

    fn finish_command(&mut self) {
        let Some(cmd) = self.cmd.take() else { return };
        if cmd.is_empty() {
            return;
        }
        let latex = match cmd.as_str() {
            "frac" | "dfrac" => "\\frac{}{}".to_string(),
            "sqrt" => "\\sqrt{}".into(),
            "vec" | "overrightarrow" | "bar" | "overline" | "hat" | "widehat" | "dot" | "ddot"
            | "tilde" | "boxed" | "cancel" | "underline" => format!("\\{cmd}{{}}"),
            "text" | "mathrm" => {
                self.text_mode = true;
                return;
            }
            "ce" => {
                self.chem = String::new();
                return;
            }
            "sum" | "prod" | "int" | "iint" | "oint" => format!("\\{cmd}_{{}}^{{}}"),
            "lim" => "\\lim_{}".into(),
            "binom" => "\\binom{}{}".into(),
            "pmatrix" | "matrix" | "bmatrix" | "vmatrix" => {
                format!("\\begin{{{cmd}}}{{}} & {{}} \\\\ {{}} & {{}}\\end{{{cmd}}}")
            }
            "cases" => "\\begin{cases}{} \\\\ {}\\end{cases}".into(),
            "xrightarrow" => "\\xrightarrow{}".into(),
            _ => format!("\\{cmd}"),
        };
        self.insert_latex(&latex);
    }

    // ───────────── Déplacements ─────────────

    fn left(&mut self, select: bool) {
        if select {
            self.anchor.get_or_insert(self.cur.pos);
            self.cur.pos = self.cur.pos.saturating_sub(1);
            return;
        }
        if let Some((a, _)) = self.selection() {
            self.cur.pos = a;
            self.anchor = None;
            return;
        }
        self.anchor = None;
        let pos = self.cur.pos;
        if pos > 0 {
            let a = &self.cur_row()[pos - 1];
            if let Some(&last) = a.slots_in_order().last() {
                self.cur.path.push((pos - 1, last));
                self.cur.pos = self.cur_row().len();
            } else {
                self.cur.pos -= 1;
            }
        } else if let Some(&(ai, slot)) = self.cur.path.last() {
            let parent = self.cur.path[..self.cur.path.len() - 1].to_vec();
            let order = self
                .row(&parent)
                .and_then(|r| r.get(ai))
                .map(|a| a.slots_in_order())
                .unwrap_or_default();
            let k = order.iter().position(|s| *s == slot).unwrap_or(0);
            if k > 0 {
                *self.cur.path.last_mut().unwrap() = (ai, order[k - 1]);
                self.cur.pos = self.cur_row().len();
            } else {
                self.cur.path.pop();
                self.cur.pos = ai;
            }
        }
    }

    fn right(&mut self, select: bool) {
        let len = self.cur_row().len();
        if select {
            self.anchor.get_or_insert(self.cur.pos);
            self.cur.pos = (self.cur.pos + 1).min(len);
            return;
        }
        if let Some((_, b)) = self.selection() {
            self.cur.pos = b;
            self.anchor = None;
            return;
        }
        self.anchor = None;
        let pos = self.cur.pos;
        if pos < len {
            let a = &self.cur_row()[pos];
            if let Some(&first) = a.slots_in_order().first() {
                self.cur.path.push((pos, first));
                self.cur.pos = 0;
            } else {
                self.cur.pos += 1;
            }
        } else if let Some(&(ai, slot)) = self.cur.path.last() {
            let parent = self.cur.path[..self.cur.path.len() - 1].to_vec();
            let order = self
                .row(&parent)
                .and_then(|r| r.get(ai))
                .map(|a| a.slots_in_order())
                .unwrap_or_default();
            let k = order.iter().position(|s| *s == slot).unwrap_or(0);
            if k + 1 < order.len() {
                *self.cur.path.last_mut().unwrap() = (ai, order[k + 1]);
                self.cur.pos = 0;
            } else {
                self.cur.path.pop();
                self.cur.pos = ai + 1;
            }
        }
    }

    /// Haut/bas : numérateur ↔ dénominateur, exposant ↔ indice, lignes d'une matrice.
    fn vertical(&mut self, up: bool) {
        self.anchor = None;
        for level in (0..self.cur.path.len()).rev() {
            let (ai, slot) = self.cur.path[level];
            let parent = self.cur.path[..level].to_vec();
            let Some(atom) = self.row(&parent).and_then(|r| r.get(ai)) else {
                continue;
            };
            let next = match atom {
                Atom::Frac(..) | Atom::BigOp { .. } | Atom::Arrow { .. } | Atom::Scripts { .. } => {
                    let n = if up { 0 } else { 1 };
                    (slot != n && atom.slot(n).is_some()).then_some(n)
                }
                Atom::Matrix { rows, .. } => {
                    let cols = rows.first().map_or(1, |r| r.len().max(1));
                    let (r, c) = (slot / cols, slot % cols);
                    if up && r > 0 {
                        Some((r - 1) * cols + c)
                    } else if !up && r + 1 < rows.len() {
                        Some((r + 1) * cols + c)
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if let Some(n) = next {
                self.cur.path.truncate(level);
                self.cur.path.push((ai, n));
                self.cur.pos = self.cur_row().len();
                return;
            }
        }
    }

    /// Tab : case vide suivante (ou fin de la formule).
    fn next_slot(&mut self) {
        self.anchor = None;
        let mut all = Vec::new();
        collect_rows(&self.root, &mut Vec::new(), &mut all);
        let here = all
            .iter()
            .position(|(p, _)| *p == self.cur.path)
            .unwrap_or(0);
        let n = all.len();
        for k in 1..=n {
            let (p, len) = &all[(here + k) % n];
            if *len == 0 {
                self.cur = Cursor {
                    path: p.clone(),
                    pos: 0,
                };
                return;
            }
        }
        self.cur = Cursor {
            path: Vec::new(),
            pos: self.root.len(),
        };
    }

    fn backspace(&mut self) {
        if let Some(cmd) = &mut self.cmd {
            if cmd.pop().is_none() {
                self.cmd = None;
            }
            return;
        }
        if self.selection().is_some() {
            self.checkpoint();
            self.take_selection();
            return;
        }
        let pos = self.cur.pos;
        if pos > 0 {
            let path = self.cur.path.clone();
            let a = self.cur_row()[pos - 1].clone();
            if a.is_compound() && !a.is_empty_compound() {
                // On entre dans la brique au lieu de tout effacer d'un coup.
                self.left(false);
                return;
            }
            self.checkpoint();
            if let Some(row) = self.row_mut(&path) {
                if let Atom::Text(t) = &mut row[pos - 1] {
                    t.pop();
                    if !t.is_empty() {
                        return;
                    }
                }
                row.remove(pos - 1);
            }
            self.cur.pos -= 1;
        } else if let Some(&(ai, _)) = self.cur.path.last() {
            let parent = self.cur.path[..self.cur.path.len() - 1].to_vec();
            let Some(atom) = self.row(&parent).and_then(|r| r.get(ai)).cloned() else {
                return;
            };
            self.cur.path.pop();
            self.cur.pos = ai;
            if atom.is_empty_compound() {
                self.checkpoint();
                if let Some(r) = self.row_mut(&parent) {
                    r.remove(ai);
                }
            } else if let Atom::Delim { body, .. } | Atom::Accent { body, .. } = atom {
                // Retirer des parenthèses garde ce qu'il y a dedans.
                self.checkpoint();
                if let Some(r) = self.row_mut(&parent) {
                    r.splice(ai..ai + 1, body);
                }
            }
        }
    }

    fn delete(&mut self) {
        if self.selection().is_some() {
            self.backspace();
            return;
        }
        let pos = self.cur.pos;
        if pos >= self.cur_row().len() {
            return;
        }
        if self.cur_row()[pos].is_compound() && !self.cur_row()[pos].is_empty_compound() {
            self.right(false);
            return;
        }
        self.checkpoint();
        let path = self.cur.path.clone();
        if let Some(r) = self.row_mut(&path) {
            r.remove(pos);
        }
    }

    // ───────────── Clavier ─────────────

    fn calculation(&self) -> Option<Hint> {
        if !self.cur.path.is_empty()
            || self.cur.pos != self.root.len()
            || self.selection().is_some()
            || self.cmd.is_some()
            || self.text_mode
            || self.ignored_calculation.as_ref() == Some(&self.root)
        {
            return None;
        }
        calculation::hint(&self.root)
    }

    fn complete_calculation(&mut self) -> bool {
        let Some(Hint::Complete {
            suffix,
            approximate,
        }) = self.calculation()
        else {
            return false;
        };
        self.insert(suffix.chars().map(|c| Atom::Sym(c.to_string())).collect());
        if approximate {
            if let Some(Atom::Sym(s)) = self
                .root
                .iter_mut()
                .find(|a| matches!(a, Atom::Sym(v) if v == "="))
            {
                *s = "≈".into();
            }
        }
        true
    }

    fn keyboard(&mut self, ui: &Ui) {
        let events = ui.input(|i| i.events.clone());
        for ev in events {
            match ev {
                egui::Event::Text(t) => {
                    for c in t.chars() {
                        self.type_char(c);
                    }
                }
                egui::Event::Paste(t) => {
                    let t = t.trim();
                    if !t.is_empty() {
                        let atoms = if t.starts_with("\\ce")
                            || !t.contains('\\')
                                && t.chars().any(|c| c.is_ascii_uppercase())
                                && t.chars().any(|c| c.is_ascii_digit())
                                && !t.contains('=')
                        {
                            // « H2SO4 » collé tel quel : on le lit comme une formule chimique.
                            math::chem(t.trim_start_matches("\\ce{").trim_end_matches('}'))
                        } else {
                            math::parse(t)
                        };
                        self.insert(atoms);
                    }
                }
                egui::Event::Copy | egui::Event::Cut => {
                    let latex = match self.selection() {
                        Some((a, b)) => math::to_latex(&self.cur_row()[a..b]),
                        None => math::to_latex(&self.root),
                    };
                    ui.ctx().copy_text(latex);
                    if matches!(ev, egui::Event::Cut) && self.selection().is_some() {
                        self.checkpoint();
                        self.take_selection();
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    use egui::Key::*;
                    let cmd = modifiers.command;
                    match key {
                        ArrowLeft => self.left(modifiers.shift),
                        ArrowRight => self.right(modifiers.shift),
                        ArrowUp => self.vertical(true),
                        ArrowDown => self.vertical(false),
                        Home => {
                            self.anchor = if modifiers.shift {
                                Some(self.anchor.unwrap_or(self.cur.pos))
                            } else {
                                None
                            };
                            self.cur.pos = 0;
                        }
                        End => {
                            self.anchor = if modifiers.shift {
                                Some(self.anchor.unwrap_or(self.cur.pos))
                            } else {
                                None
                            };
                            self.cur.pos = self.cur_row().len();
                        }
                        Tab if modifiers.is_none() && self.complete_calculation() => {}
                        Tab => {
                            self.finish_command();
                            self.next_slot();
                        }
                        Backspace => self.backspace(),
                        Delete => self.delete(),
                        Escape => {
                            self.cmd = None;
                            self.text_mode = false;
                            self.anchor = None;
                        }
                        Enter => {
                            self.finish_command();
                            self.text_mode = false;
                        }
                        Z if cmd && modifiers.shift => self.redo(),
                        Z if cmd => self.undo(),
                        Y if cmd => self.redo(),
                        A if cmd => {
                            self.cur = Cursor {
                                path: Vec::new(),
                                pos: self.root.len(),
                            };
                            self.anchor = Some(0);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        self.fix_cursor();
    }
}

fn row_in<'a>(root: &'a mut Row, path: &[(usize, usize)]) -> Option<&'a mut Row> {
    let mut r = root;
    for (ai, slot) in path {
        r = r.get_mut(*ai)?.slot_mut(*slot)?;
    }
    Some(r)
}

/// Première case vide (parcours dans l'ordre de lecture).
fn first_empty(row: &[Atom], path: &[(usize, usize)], _from: usize, _to: usize) -> Option<Cursor> {
    for (i, a) in row.iter().enumerate() {
        for s in a.slots_in_order() {
            let child = a.slot(s)?;
            let mut p = path.to_vec();
            p.push((i, s));
            if child.is_empty() {
                return Some(Cursor { path: p, pos: 0 });
            }
            if let Some(c) = first_empty(child, &p, 0, usize::MAX) {
                return Some(c);
            }
        }
    }
    None
}

fn collect_rows(row: &[Atom], path: &mut Path, out: &mut Vec<(Path, usize)>) {
    out.push((path.clone(), row.len()));
    for (i, a) in row.iter().enumerate() {
        for s in a.slots_in_order() {
            if let Some(child) = a.slot(s) {
                path.push((i, s));
                collect_rows(child, path, out);
                path.pop();
            }
        }
    }
}

/// Ligne et position du curseur sous le pointeur : la zone la plus petite qui le contient,
/// sinon la plus proche.
fn hit_test(hits: &[Hit], p: Pos2) -> Option<Cursor> {
    let best = hits
        .iter()
        .filter(|h| h.rect.expand(2.0).contains(p))
        .min_by(|a, b| {
            a.rect
                .area()
                .partial_cmp(&b.rect.area())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .or_else(|| {
            hits.iter().min_by(|a, b| {
                let da = a.rect.distance_sq_to_pos(p);
                let db = b.rect.distance_sq_to_pos(p);
                da.partial_cmp(&db)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then(b.path.len().cmp(&a.path.len()))
            })
        })?;
    let pos = best
        .xs
        .iter()
        .enumerate()
        .min_by(|a, b| {
            (a.1 - p.x)
                .abs()
                .partial_cmp(&(b.1 - p.x).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
        .unwrap_or(0);
    // Une case vide n'a qu'une position.
    Some(Cursor {
        path: best.path.clone(),
        pos: if best.xs.len() == 1 { 0 } else { pos },
    })
}

fn translate_hits(b: &MBox, origin: Pos2, scale: f32) -> Vec<Hit> {
    b.hits
        .iter()
        .map(|h| Hit {
            path: h.path.clone(),
            rect: Rect::from_min_max(
                origin + h.rect.min.to_vec2() * scale,
                origin + h.rect.max.to_vec2() * scale,
            ),
            xs: h.xs.iter().map(|x| origin.x + x * scale).collect(),
        })
        .collect()
}

// ───────────── Fenêtre ─────────────

pub enum Outcome {
    Keep,
    Cancel,
    Commit,
}

/// Fenêtre de l'éditeur de formules.
pub fn window(ctx: &egui::Context, s: &mut Session) -> Outcome {
    let mut out = Outcome::Keep;
    let screen = ctx.content_rect();
    let size = vec2(
        (screen.width() - 80.0).clamp(760.0, 1120.0),
        (screen.height() - 90.0).clamp(520.0, 720.0),
    );
    let modal = egui::Modal::new(Id::new("math-editor")).frame(
        egui::Frame::new()
            .fill(theme::SURFACE)
            .corner_radius(theme::R_MD + 2)
            .inner_margin(egui::Margin::ZERO)
            .stroke(Stroke::new(1.0, theme::BORDER)),
    );
    let resp = modal.show(ctx, |ui| {
        // Une zone fixe, découpée à la main : catalogue à gauche, composition à droite.
        let (full, _) = ui.allocate_exact_size(size, Sense::hover());
        let lib = Rect::from_min_size(full.min, vec2(300.0, size.y));
        let r = theme::R_MD + 2;
        ui.painter().rect_filled(
            lib,
            egui::CornerRadius {
                nw: r,
                sw: r,
                ne: 0,
                se: 0,
            },
            theme::HOVER,
        );
        ui.painter()
            .vline(lib.right(), lib.y_range(), Stroke::new(1.0, theme::BORDER));
        let top_down = egui::Layout::top_down(egui::Align::Min);
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(lib.shrink2(vec2(14.0, 16.0)))
                .layout(top_down),
            |ui| library(ui, s),
        );
        let main =
            Rect::from_min_max(pos2(lib.right(), full.top()), full.max).shrink2(vec2(22.0, 18.0));
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(main).layout(top_down),
            |ui| {
                ui.set_clip_rect(main.expand(4.0));
                out = editor_area(ui, s);
            },
        );
    });
    // Pas de fermeture sur un clic à côté : on perdrait la formule. Échap et les boutons suffisent.
    let _ = resp;
    drag_preview(ctx, s);
    out
}

fn library(ui: &mut Ui, s: &mut Session) {
    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
    ui.label(
        RichText::new("Briques")
            .font(theme::semibold(14.0))
            .color(theme::INK),
    );
    ui.label(
        RichText::new("Clique pour ajouter, ou glisse dans la formule.")
            .color(theme::MUTED)
            .size(11.5),
    );
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(theme::R_SM)
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(ph::MAGNIFYING_GLASS).color(theme::MUTED));
                let r = ui.add(
                    egui::TextEdit::singleline(&mut s.search)
                        .hint_text("fraction, racine, vecteur, réaction…")
                        .frame(egui::Frame::NONE)
                        .desired_width(f32::INFINITY),
                );
                if r.has_focus() {
                    s.focus_canvas = false;
                }
            });
        });
    ui.add_space(6.0);
    let results: Vec<&'static Item> = if s.search.trim().is_empty() {
        Vec::new()
    } else {
        palette::search(&s.search)
    };
    if s.search.trim().is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            for (i, c) in CATEGORIES.iter().enumerate() {
                if widgets::chip(ui, c.label, s.cat == i).clicked() {
                    s.cat = i;
                }
            }
        });
        ui.add_space(8.0);
    }
    egui::ScrollArea::vertical()
        .id_salt("math-lib")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let items: Vec<&'static Item> = if s.search.trim().is_empty() {
                CATEGORIES[s.cat].items.iter().collect()
            } else {
                results
            };
            if items.is_empty() {
                ui.label(
                    RichText::new(
                        "Rien trouvé. Essaie un autre mot, ou tape directement ta formule.",
                    )
                    .color(theme::MUTED)
                    .size(12.0),
                );
            }
            for item in items {
                item_tile(ui, s, item);
            }
        });
}

fn item_tile(ui: &mut Ui, s: &mut Session, item: &'static Item) {
    let w = ui.available_width();
    let painter = ui.painter().clone();
    let b = layout::cached(item.latex, 17.0, &painter);
    let h = (b.asc + b.desc + 16.0).max(40.0);
    let resp = widgets::tile(ui, vec2(w, h), ("math-item", item.label), |p, r| {
        p.text(
            pos2(r.left() + 12.0, r.center().y),
            egui::Align2::LEFT_CENTER,
            item.label,
            theme::body(12.0),
            theme::INK2,
        );
        let k = ((r.width() * 0.5) / b.w.max(1.0)).min(1.0);
        let x = r.right() - 12.0 - b.w * k;
        let y = r.center().y + (b.asc - b.desc) * 0.5 * k;
        // Les cases vides se voient aussi dans le catalogue.
        let shown = layout::layout(&math::parse(item.latex), 17.0, p, true);
        layout::paint(p, &shown, pos2(x, y), k, theme::INK);
    });
    if resp.drag_started() {
        s.drag = Some(item.latex);
    }
    if resp.clicked() {
        s.insert_latex(item.latex);
        s.focus_canvas = true;
    }
    resp.on_hover_text(item.latex);
}

fn drag_preview(ctx: &egui::Context, s: &mut Session) {
    let Some(latex) = s.drag else { return };
    if ctx.input(|i| i.pointer.any_released()) {
        // Le dépôt a été traité par la zone d'édition ; ailleurs, on abandonne.
        s.drag = None;
        return;
    }
    let Some(p) = ctx.pointer_interact_pos() else {
        return;
    };
    egui::Area::new(Id::new("math-drag"))
        .order(egui::Order::Tooltip)
        .fixed_pos(p + vec2(12.0, 12.0))
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(theme::SURFACE)
                .stroke(Stroke::new(1.0, theme::ORANGE_SOFT))
                .corner_radius(theme::R_SM)
                .inner_margin(8)
                .shadow(ui.visuals().popup_shadow)
                .show(ui, |ui| {
                    let painter = ui.painter().clone();
                    let b = layout::layout(&math::parse(latex), 20.0, &painter, true);
                    let (r, _) = ui.allocate_exact_size(vec2(b.w, b.asc + b.desc), Sense::hover());
                    layout::paint(
                        ui.painter(),
                        &b,
                        pos2(r.left(), r.top() + b.asc),
                        1.0,
                        theme::INK,
                    );
                });
        });
}

fn editor_area(ui: &mut Ui, s: &mut Session) -> Outcome {
    let mut out = Outcome::Keep;
    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(if s.target.is_some() {
                "Modifier la formule"
            } else {
                "Nouvelle formule"
            })
            .font(theme::semibold(16.0))
            .color(theme::INK),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_btn(ui, ph::X, "Fermer (Échap)", false).clicked() {
                out = Outcome::Cancel;
            }
        });
    });

    // Zone de composition.
    let canvas_h = (ui.available_height() - 250.0).max(150.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), canvas_h), Sense::click());
    let picking = egui::Popup::is_any_open(ui.ctx());
    if s.focus_canvas && !resp.has_focus() && !picking {
        resp.request_focus();
    }
    // Tab et les flèches servent à la formule, pas à passer d'un bouton à l'autre.
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            resp.id,
            egui::EventFilter {
                tab: true,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
            },
        )
    });
    let focused = s.focus_canvas;
    let p = ui.painter_at(rect);
    p.rect_filled(rect, theme::R_SM + 2, theme::PAPER);
    p.rect_stroke(
        rect,
        theme::R_SM + 2,
        Stroke::new(
            if focused { 1.5 } else { 1.0 },
            if focused {
                theme::ORANGE_SOFT
            } else {
                theme::BORDER
            },
        ),
        egui::StrokeKind::Inside,
    );
    let b = layout::layout(&s.root, EDIT_SIZE, &p, true);
    let avail = rect.shrink2(vec2(28.0, 36.0));
    let advice = focused.then(|| s.calculation()).flatten();
    let ghost = match &advice {
        Some(Hint::Complete { suffix, .. }) => Some(layout::layout(
            &math::parse_latex(suffix),
            EDIT_SIZE,
            &p,
            false,
        )),
        _ => None,
    };
    let total_w = b.w + ghost.as_ref().map_or(0.0, |g| g.w + 5.0);
    let scale = (avail.width() / total_w.max(1.0))
        .min(avail.height() / (b.asc + b.desc).max(1.0))
        .min(1.0);
    let origin = pos2(
        avail.left(),
        avail.center().y + (b.asc - b.desc) * 0.5 * scale,
    );
    let hits = translate_hits(&b, origin, scale);

    // Repère : la case où l'on écrit est légèrement teintée.
    if focused && !s.cur.path.is_empty() {
        if let Some(h) = hits.iter().find(|h| h.path == s.cur.path) {
            p.rect_filled(
                h.rect.expand(3.0),
                4.0,
                Color32::from_rgba_unmultiplied(0xFF, 0x6A, 0x1A, 14),
            );
        }
    }
    // Sélection
    if let (Some((a, z)), Some(h)) = (s.selection(), hits.iter().find(|h| h.path == s.cur.path)) {
        if let (Some(x0), Some(x1)) = (h.xs.get(a), h.xs.get(z)) {
            p.rect_filled(
                Rect::from_x_y_ranges(*x0..=*x1, h.rect.y_range()),
                2.0,
                theme::ORANGE_SOFT.gamma_multiply(0.6),
            );
        }
    }
    if let (Some(advice), Some(hit)) = (&advice, hits.iter().find(|h| h.path.is_empty())) {
        let violet = Color32::from_rgb(120, 65, 182);
        let label_at = rect.left_bottom() + vec2(16., -18.);
        match advice {
            Hint::Complete { approximate, .. } => {
                if let Some(g) = ghost {
                    layout::paint(
                        &p,
                        &g,
                        origin + vec2(b.w * scale + 3., 0.),
                        scale,
                        theme::MUTED.gamma_multiply(0.7),
                    );
                }
                let msg = if *approximate {
                    "Tab   Accepter la valeur approchée (≈)"
                } else {
                    "Tab   Compléter le résultat"
                };
                p.text(
                    label_at,
                    egui::Align2::LEFT_CENTER,
                    msg,
                    theme::semibold(12.),
                    theme::ORANGE_DARK,
                );
            }
            Hint::Incorrect { expected } => {
                if let Some(eq) = s
                    .root
                    .iter()
                    .position(|a| matches!(a, Atom::Sym(v) if v=="="))
                {
                    if let (Some(x0), Some(x1)) = (hit.xs.get(eq + 1), hit.xs.last()) {
                        let r = Rect::from_x_y_ranges(*x0..=*x1, hit.rect.y_range());
                        p.rect_filled(r.expand(1.), 4., Color32::from_rgb(236, 222, 255));
                        p.hline(r.x_range(), r.bottom(), Stroke::new(2., violet));
                    }
                }
                p.text(
                    label_at,
                    egui::Align2::LEFT_CENTER,
                    format!("À vérifier   ·   Résultat attendu  {expected}"),
                    theme::semibold(12.),
                    violet,
                );
                let r =
                    Rect::from_center_size(rect.right_bottom() - vec2(46., 18.), vec2(72., 26.));
                let ignore = ui.interact(r, resp.id.with("ignore-calc"), Sense::click());
                p.rect_filled(
                    r,
                    8.,
                    if ignore.hovered() {
                        Color32::from_rgb(225, 202, 255)
                    } else {
                        Color32::from_rgb(242, 231, 255)
                    },
                );
                p.text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    "Ignorer",
                    theme::semibold(12.),
                    violet,
                );
                if ignore.clicked() {
                    s.ignored_calculation = Some(s.root.clone());
                }
            }
        }
    }
    layout::paint(&p, &b, origin, scale, s.color.to_egui());
    if s.root.is_empty() {
        p.text(
            origin + vec2(EDIT_SIZE * 0.7, -EDIT_SIZE * 0.25),
            egui::Align2::LEFT_CENTER,
            "Tape ta formule, ou glisse une brique ici",
            theme::body(13.0),
            theme::MUTED,
        );
    }

    // Curseur (fixe : pas de clignotement animé).
    if focused {
        if let Some(h) = hits.iter().find(|h| h.path == s.cur.path) {
            let x =
                h.xs.get(s.cur.pos)
                    .or(h.xs.last())
                    .copied()
                    .unwrap_or(h.rect.left());
            p.vline(x, h.rect.y_range(), Stroke::new(2.0, theme::ORANGE));
            if let Some(cmd) = &s.cmd {
                let chip = format!("\\{cmd}");
                let g = p.layout_no_wrap(chip, theme::mono(12.0), theme::ORANGE_DARK);
                let r = Rect::from_min_size(
                    pos2(x + 4.0, h.rect.bottom() + 6.0),
                    g.size() + vec2(10.0, 6.0),
                );
                p.rect_filled(r, 4.0, theme::ORANGE_WASH);
                p.galley(r.min + vec2(5.0, 3.0), g, theme::ORANGE_DARK);
            }
        }
    }

    // Souris : placer le curseur ; glisser-déposer depuis le catalogue.
    let pointer = ui.input(|i| i.pointer.interact_pos());
    if let (Some(_), Some(pp)) = (s.drag, pointer) {
        if rect.contains(pp) {
            if let Some(c) = hit_test(&hits, pp) {
                if let Some(h) = hits.iter().find(|h| h.path == c.path) {
                    let x = h.xs.get(c.pos).copied().unwrap_or(h.rect.left());
                    p.vline(x, h.rect.y_range(), Stroke::new(2.0, theme::ULTRA_B));
                    p.rect_stroke(
                        h.rect.expand(3.0),
                        4.0,
                        Stroke::new(1.0, theme::ULTRA_B.gamma_multiply(0.5)),
                        egui::StrokeKind::Outside,
                    );
                }
                if ui.input(|i| i.pointer.any_released()) {
                    s.cur = c;
                    s.anchor = None;
                    let latex = s.drag.take().unwrap();
                    s.insert_latex(latex);
                    s.focus_canvas = true;
                }
            }
        }
    }
    if resp.clicked() {
        s.focus_canvas = true;
        s.finish_command();
        if let Some(pp) = resp.interact_pointer_pos() {
            if let Some(c) = hit_test(&hits, pp) {
                s.cur = c;
                s.anchor = None;
            }
        }
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
    }

    // Barre de briques rapides.
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (latex, tip) in [
            ("\\frac{}{}", "Fraction ( / )"),
            ("{}^{}", "Puissance ( ^ )"),
            ("{}_{}", "Indice ( _ )"),
            ("\\sqrt{}", "Racine"),
            ("\\sqrt[3]{}", "Racine n-ième"),
            ("\\left( {} \\right)", "Parenthèses"),
            ("\\left| {} \\right|", "Valeur absolue"),
            ("\\vec{}", "Vecteur"),
            ("\\sum_{}^{}", "Somme"),
            ("\\int_{}^{}", "Intégrale"),
            ("\\lim_{}", "Limite"),
            ("\\begin{cases}{} \\\\ {}\\end{cases}", "Système"),
            (
                "\\begin{pmatrix}{} & {} \\\\ {} & {}\\end{pmatrix}",
                "Matrice",
            ),
            ("\\times", "Fois ( * )"),
            ("\\div", "Divisé"),
            ("\\pm", "Plus ou moins"),
            ("\\leq", "Inférieur ou égal ( <= )"),
            ("\\geq", "Supérieur ou égal ( >= )"),
            ("\\neq", "Différent ( != )"),
            ("\\approx", "Environ"),
            ("\\rightarrow", "Flèche ( -> )"),
            ("\\rightleftharpoons", "Équilibre"),
            ("\\pi", "Pi"),
            ("\\infty", "Infini"),
            ("\\Delta", "Delta"),
        ] {
            if quick_button(ui, latex, tip).clicked() {
                s.insert_latex(latex);
                s.focus_canvas = true;
            }
        }
        let t = widgets::icon_btn(
            ui,
            ph::TEXT_AA,
            "Mode texte : écrire des mots et des unités en droit",
            s.text_mode,
        );
        if t.clicked() {
            s.text_mode = !s.text_mode;
            s.focus_canvas = true;
        }
    });

    // Chimie
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(ph::FLASK).size(16.0).color(theme::INK2))
            .on_hover_text("Formule chimique");
        let r = ui.add(
            egui::TextEdit::singleline(&mut s.chem)
                .hint_text("Chimie : écris 2H2 + O2 -> 2H2O, Cu^2+, SO4^2-, <=> …")
                .desired_width(ui.available_width() - 110.0),
        );
        if r.has_focus() {
            s.focus_canvas = false;
        }
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if (widgets::secondary(ui, ph::PLUS, "Ajouter", None).clicked() || enter)
            && !s.chem.trim().is_empty()
        {
            let atoms = math::chem(s.chem.trim());
            s.insert(atoms);
            s.chem.clear();
            s.focus_canvas = true;
        }
    });

    // Écriture Workyt (le LaTeX collé est compris aussi).
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("ÉCRITURE WORKYT  {}", ph::QUESTION))
                .font(theme::bold(10.5))
                .color(theme::MUTED),
        )
        .on_hover_text(WK_HELP);
        // Colorer : la sélection, ou ce qui sera tapé ensuite (rouge(…) en écriture Workyt).
        ui.add_space(10.0);
        ui.label(
            RichText::new(if s.selection().is_some() {
                "Colorer la sélection"
            } else {
                "Colorer"
            })
            .color(theme::MUTED)
            .size(11.0),
        );
        ui.spacing_mut().item_spacing.x = 5.0;
        if let Some(c) = super::colors::more(ui, s.color, "Couleur de la sélection") {
            let [r, g, b, _] = c.0;
            s.insert(vec![Atom::Color {
                rgb: u32::from_be_bytes([0, r, g, b]),
                body: Row::new(),
            }]);
            s.focus_canvas = true;
        }
        // Conserver les raccourcis qui tiennent à côté des boutons de copie.
        let count = ((ui.available_width() - 184.).max(0.) / 23.) as usize;
        for (name, rgb) in math::wk::COLORS.iter().take(count) {
            let c = Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, *rgb as u8);
            let resp = widgets::swatch_dot(ui, c, ("wk-color", *rgb), false);
            if resp.on_hover_text(*name).clicked() {
                s.insert(vec![Atom::Color {
                    rgb: *rgb,
                    body: Row::new(),
                }]);
                s.focus_canvas = true;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::ghost(ui, ph::COPY, "LaTeX")
                .on_hover_text("Copier en LaTeX (pour un autre logiciel)")
                .clicked()
            {
                ui.ctx().copy_text(math::to_latex(&s.root));
            }
            if widgets::ghost(ui, ph::COPY, "Copier")
                .on_hover_text("Copier l'écriture Workyt")
                .clicked()
            {
                ui.ctx().copy_text(math::to_wk(&s.root));
            }
        });
    });
    let latex_id = Id::new("math-latex");
    let latex_focused = ui.memory(|m| m.has_focus(latex_id));
    if !latex_focused {
        s.latex = math::to_wk(&s.root);
    }
    let r = ui.add(
        egui::TextEdit::multiline(&mut s.latex)
            .id(latex_id)
            .font(theme::mono(13.0))
            .desired_rows(2)
            .desired_width(f32::INFINITY)
            .text_color(if s.latex_error {
                theme::SPELL
            } else {
                theme::INK
            }),
    );
    if r.has_focus() {
        s.focus_canvas = false;
    }
    if r.changed() {
        let parsed = math::parse(&s.latex);
        s.latex_error = s.latex.matches('{').count() != s.latex.matches('}').count()
            || s.latex.matches('(').count() != s.latex.matches(')').count();
        if !s.latex_error {
            s.checkpoint();
            s.root = parsed;
            s.cur = Cursor {
                path: Vec::new(),
                pos: s.root.len(),
            };
            s.anchor = None;
        }
    }

    // Pied : aide, couleur, valider.
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("/ fraction · ^ puissance · _ indice · \\ commande · Tab case suivante · ↑↓ changer de case")
                .color(theme::MUTED)
                .size(11.0),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if s.target.is_some() { "Mettre à jour" } else { "Ajouter à la fiche" };
            let ok = ui.add_enabled_ui(!s.root.is_empty(), |ui| widgets::primary(ui, ph::CHECK, label)).inner;
            if ok.clicked() {
                out = Outcome::Commit;
            }
            if widgets::ghost(ui, "", "Annuler").clicked() {
                out = Outcome::Cancel;
            }
            if let Some(Some(c)) = widgets::color_button(ui, Id::new("math-color"), Some(s.color), "Couleur de la formule", false, None) {
                s.color = c;
            }
        });
    });

    // Le clavier va à la formule tant qu'aucun champ texte n'a la main.
    let other_focus = ui.memory(|m| m.focused().is_some_and(|f| f != resp.id));
    if s.focus_canvas && !other_focus && !picking {
        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if esc && s.cmd.is_none() && !s.text_mode && s.selection().is_none() {
            out = Outcome::Cancel;
        } else {
            s.keyboard(ui);
        }
    }
    if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter)) && !s.root.is_empty() {
        out = Outcome::Commit;
    }
    out
}

const WK_HELP: &str = "L'écriture Workyt\n\
  1/2  (a+b)/(c+d)   fractions\n\
  x^2  x²  x^(n+1)  u_n   puissances, indices\n\
  racine(x)  racine(3; x)   racines\n\
  somme(k=1; n; k²)  int(0; 1; x² dx)  lim(x->0; sin x / x)\n\
  vec(AB)  abs(x)  norme(u)  barre(z)\n\
  mat(1, 2; 3, 4)  syst(x+y=2; x-y=0)\n\
  alpha  pi  Delta  inf  RR   ou directement α π Δ ∞ ℝ\n\
  <=  >=  !=  ~=  ->  =>  <=>  +-  *\n\
  \"km/h\"   texte droit\n\
  rouge(x)  bleu(…)  vert(…)  couleur(#FF6A1A; …)\n\
  chimie(2H2 + O2 -> 2H2O)";

fn quick_button(ui: &mut Ui, latex: &str, tip: &str) -> egui::Response {
    let painter = ui.painter().clone();
    let b = layout::cached(latex, 15.0, &painter);
    let w = (b.w + 14.0).max(30.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    let p = ui.painter();
    p.rect_filled(
        rect,
        theme::R_SM,
        if resp.hovered() {
            theme::HOVER
        } else {
            theme::SURFACE
        },
    );
    p.rect_stroke(
        rect,
        theme::R_SM,
        Stroke::new(1.0, theme::BORDER),
        egui::StrokeKind::Inside,
    );
    let shown = layout::layout(&math::parse(latex), 15.0, p, true);
    let k = ((rect.height() - 8.0) / (shown.asc + shown.desc).max(1.0)).min(1.0);
    let x = rect.center().x - shown.w * k * 0.5;
    let y = rect.center().y + (shown.asc - shown.desc) * 0.5 * k;
    layout::paint(p, &shown, pos2(x, y), k, theme::INK);
    resp.on_hover_text(tip)
}

/// Applique le résultat de l'éditeur à la fiche.
pub fn commit(s: &Session, ed: &mut Editor, painter: &egui::Painter, now: f64) {
    let src = math::to_wk(&s.root);
    if src.is_empty() {
        return;
    }
    let nat = layout::natural_size(&src, s.size, painter);
    let props = MathProps {
        src,
        size: s.size,
        color: s.color,
    };
    match s
        .target
        .and_then(|id| ed.doc.get(id).map(|e| (id, e.x, e.y, e.w, e.h)))
    {
        Some((id, x, y, w, h)) => {
            // On garde l'échelle choisie par l'élève et le centre de la formule.
            let old = match ed.doc.get(id).map(|e| &e.kind) {
                Some(Kind::Math(m)) => layout::natural_size(&m.src, m.size, painter),
                _ => nat,
            };
            let k = (w / old.x).min(h / old.y).max(0.05);
            let (nw, nh) = (nat.x * k, nat.y * k);
            let c = pos2(x + w * 0.5, y + h * 0.5);
            ed.checkpoint();
            if let Some(e) = ed.doc.get_mut(id) {
                e.kind = Kind::Math(props);
                e.x = c.x - nw * 0.5;
                e.y = c.y - nh * 0.5;
                e.w = nw;
                e.h = nh;
            }
            ed.touched(now);
            ed.sel = vec![id];
        }
        None => {
            ed.add(Element::new(0.0, 0.0, nat.x, nat.y, Kind::Math(props)), now);
        }
    }
}

/// Élément « formule » prêt à poser (catalogue du panneau latéral).
pub fn element_for(latex: &str, painter: &egui::Painter) -> Element {
    let nat = layout::natural_size(latex, PAGE_SIZE, painter);
    Element::new(
        0.0,
        0.0,
        nat.x,
        nat.y,
        Kind::Math(MathProps {
            src: math::to_wk(&math::parse(latex)),
            size: PAGE_SIZE,
            color: Rgba::hex(0x1A1512),
        }),
    )
}

/// Le modèle contient-il des cases à remplir ? (alors on l'ouvre dans l'éditeur)
pub fn has_blanks(latex: &str) -> bool {
    first_empty(&math::parse(latex), &[], 0, usize::MAX).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(keys: &str) -> String {
        let mut s = Session::new("", None);
        for c in keys.chars() {
            s.type_char(c);
        }
        math::to_latex(&s.root)
    }

    #[test]
    fn calculation_completion_and_ignore() {
        let mut s = Session::new("", None);
        for c in "12*12=1".chars() {
            s.type_char(c);
        }
        assert!(s.complete_calculation());
        assert_eq!(math::plain(&s.root), "12×12=144");
        s.undo();
        assert_eq!(math::plain(&s.root), "12×12=1");
        s.type_char('5');
        assert!(matches!(s.calculation(), Some(Hint::Incorrect { .. })));
        s.ignored_calculation = Some(s.root.clone());
        assert!(s.calculation().is_none());
        s.backspace();
        assert!(matches!(s.calculation(), Some(Hint::Complete { .. })));
    }

    #[test]
    fn tab_in_math_canvas_accepts_suffix_only() {
        let ctx = egui::Context::default();
        crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut s = Session::new("12*12=1", None);
        let mut frame = |events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 800.))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    window(ui.ctx(), &mut s);
                },
            );
            output.textures_delta.clear();
        };
        frame(vec![]);
        frame(vec![]);
        frame(vec![egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]);
        assert_eq!(math::plain(&s.root), "12×12=144");
    }

    #[test]
    fn typing_builds_structure() {
        assert_eq!(typed("1/2"), "\\frac{1}{2}");
        assert_eq!(typed("x^2"), "x^{2}");
        assert_eq!(typed("a<=b"), "a\\leq b");
        assert_eq!(typed("2*3"), "2\\times3");
        assert_eq!(typed("sqrtx"), "\\sqrt{x}");
        assert_eq!(typed("\\alpha "), "\\alpha");
        assert_eq!(typed("sinx"), "\\sin x");
        assert_eq!(typed("(a+b)"), "\\left( a+b \\right)");
    }

    #[test]
    fn navigation_and_delete() {
        let mut s = Session::new("", None);
        for c in "1/2".chars() {
            s.type_char(c);
        }
        // Sortir du dénominateur puis continuer.
        s.right(false);
        s.type_char('+');
        s.type_char('x');
        assert_eq!(math::to_latex(&s.root), "\\frac{1}{2}+x");
        s.backspace();
        s.backspace();
        assert_eq!(math::to_latex(&s.root), "\\frac{1}{2}");
        s.undo();
        assert_eq!(math::to_latex(&s.root), "\\frac{1}{2}+");
    }

    #[test]
    fn template_cursor_goes_to_first_blank() {
        let mut s = Session::new("", None);
        s.insert_latex("\\frac{}{}");
        assert_eq!(s.cur.path, vec![(0, 0)]);
        s.type_char('a');
        s.next_slot();
        assert_eq!(s.cur.path, vec![(0, 1)]);
    }

    #[test]
    fn wraps_selection() {
        let mut s = Session::new("x+1", None);
        s.cur = Cursor {
            path: Vec::new(),
            pos: 3,
        };
        s.anchor = Some(0);
        s.insert_latex("\\sqrt{}");
        assert_eq!(math::to_latex(&s.root), "\\sqrt{x+1}");
    }
}
