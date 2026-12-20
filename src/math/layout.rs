//! Mise en page des formules, à la manière de TeX (styles display/texte/indice,
//! axe mathématique, espacements selon la classe des symboles), en version simplifiée.
//!
//! Le résultat est une liste de primitives (glyphes, filets, tracés) en unités du
//! document, que l'on peint à l'écran (egui) ou que l'on écrit en SVG pour le PDF.
//! En mode édition, les cases vides deviennent des carrés pointillés et chaque ligne
//! de la formule laisse une zone cliquable (`Hit`) avec les positions du curseur.

use super::{side_limits, Accent, Atom, MatKind, Row};
use egui::{pos2, vec2, Color32, Pos2, Rect, Stroke};
use std::fmt::Write;

/// Famille egui de la police mathématique (STIX Two Math).
pub const FAMILY: &str = "Math";
/// Nom de la police dans les SVG exportés.
pub const SVG_FAMILY: &str = "STIX Two Math";

/// Mesure la largeur d'un texte dans la police mathématique.
pub trait Measure {
    fn width(&self, text: &str, size: f32) -> f32;
}

impl Measure for egui::Painter {
    fn width(&self, text: &str, size: f32) -> f32 {
        self.layout_no_wrap(
            text.to_string(),
            egui::FontId::new(size, egui::FontFamily::Name(FAMILY.into())),
            Color32::BLACK,
        )
        .size()
        .x
    }
}

#[derive(Clone, Debug)]
pub enum Prim {
    /// `pos` = début de la ligne de base.
    Glyph {
        pos: Pos2,
        text: String,
        size: f32,
    },
    Rule {
        rect: Rect,
    },
    Path {
        pts: Vec<Pos2>,
        width: f32,
        closed: bool,
    },
    Dot {
        center: Pos2,
        r: f32,
    },
    /// Case vide (mode édition seulement).
    Placeholder {
        rect: Rect,
    },
}

/// Chemin vers une ligne de la formule : (indice de l'atome, numéro de case) à chaque niveau.
pub type Path = Vec<(usize, usize)>;

#[derive(Clone, Debug)]
pub struct Hit {
    pub path: Path,
    pub rect: Rect,
    /// Abscisses possibles du curseur (une de plus que d'atomes).
    pub xs: Vec<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct MBox {
    pub w: f32,
    /// Hauteur au-dessus de la ligne de base (positive).
    pub asc: f32,
    /// Profondeur sous la ligne de base (positive).
    pub desc: f32,
    pub prims: Vec<Prim>,
    pub hits: Vec<Hit>,
    /// Morceaux colorés : (premier, dernier+1) des `prims`, couleur 0xRRGGBB.
    pub tints: Vec<(usize, usize, u32)>,
}

impl MBox {
    fn add(&mut self, mut other: MBox, dx: f32, dy: f32) {
        let d = vec2(dx, dy);
        for p in &mut other.prims {
            match p {
                Prim::Glyph { pos, .. } => *pos += d,
                Prim::Rule { rect } | Prim::Placeholder { rect } => *rect = rect.translate(d),
                Prim::Path { pts, .. } => pts.iter_mut().for_each(|q| *q += d),
                Prim::Dot { center, .. } => *center += d,
            }
        }
        for h in &mut other.hits {
            h.rect = h.rect.translate(d);
            h.xs.iter_mut().for_each(|x| *x += dx);
        }
        let base = self.prims.len();
        self.tints.extend(
            other
                .tints
                .into_iter()
                .map(|(a, b, c)| (a + base, b + base, c)),
        );
        self.prims.extend(other.prims);
        self.hits.extend(other.hits);
    }

    /// Rectangle englobant (origine = début de ligne de base).
    pub fn rect(&self) -> Rect {
        Rect::from_min_max(pos2(0.0, -self.asc), pos2(self.w, self.desc))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Style {
    Display,
    Text,
    Script,
    ScriptScript,
}

impl Style {
    fn scale(self) -> f32 {
        match self {
            Style::Display | Style::Text => 1.0,
            Style::Script => 0.72,
            Style::ScriptScript => 0.56,
        }
    }
    fn sup(self) -> Style {
        match self {
            Style::Display | Style::Text => Style::Script,
            _ => Style::ScriptScript,
        }
    }
    fn frac(self) -> Style {
        match self {
            Style::Display => Style::Text,
            Style::Text => Style::Script,
            _ => Style::ScriptScript,
        }
    }
    fn cramped_text(self) -> Style {
        if self == Style::Display {
            Style::Text
        } else {
            self
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Class {
    Ord,
    Op,
    Bin,
    Rel,
    Open,
    Close,
    Punct,
}

const RELS: &str = "=<>≤≥≠≈≡∼≃≅∝∈∉∋⊂⊆⊃⊇⊄→←↔⇒⇐⇔↦⟶⟵⟼↑↓⇌⇋⇄↪∥⊥≪≫:≔≜≐∣";
const BINS: &str = "+−×÷±∓·∗⋆∘•∪∩∧∨⊕⊗∖";

fn class_of(a: &Atom) -> Class {
    match a {
        Atom::Sym(s) => {
            let mut it = s.chars();
            let (Some(c), None) = (it.next(), it.next()) else {
                return Class::Ord;
            };
            if RELS.contains(c) {
                Class::Rel
            } else if BINS.contains(c) {
                Class::Bin
            } else if "([{⟨⌊⌈".contains(c) {
                Class::Open
            } else if ")]}⟩⌋⌉!".contains(c) {
                Class::Close
            } else if ",;".contains(c) {
                Class::Punct
            } else {
                Class::Ord
            }
        }
        Atom::Func(_) | Atom::BigOp { .. } => Class::Op,
        Atom::Arrow { .. } => Class::Rel,
        Atom::Delim { .. } => Class::Ord,
        _ => Class::Ord,
    }
}

/// Espace (en em) entre deux classes, d'après la table de TeX, simplifiée.
fn spacing(prev: Class, next: Class, st: Style) -> f32 {
    use Class::*;
    let tight = st >= Style::Script;
    let thin = 0.17;
    let med = 0.22;
    let thick = 0.28;
    match (prev, next) {
        (Ord, Op) | (Op, Ord) | (Op, Op) | (Close, Op) => thin,
        (Punct, _) if !tight => thin,
        (Bin, _) | (_, Bin) if !tight => med,
        (Rel, _) | (_, Rel) if !tight => thick,
        _ => 0.0,
    }
}

// ───────────── Glyphes ─────────────

/// Lettres latines et grecques en italique mathématique (plan Unicode des maths).
fn italic(c: char) -> char {
    let u = c as u32;
    let m = match c {
        'h' => 0x210E,
        'a'..='z' => 0x1D44E + (u - 'a' as u32),
        'A'..='Z' => 0x1D434 + (u - 'A' as u32),
        'α'..='ω' => 0x1D6FC + (u - 'α' as u32),
        _ => u,
    };
    char::from_u32(m).unwrap_or(c)
}

fn is_italic_sym(s: &str) -> bool {
    let mut it = s.chars();
    matches!((it.next(), it.next()), (Some(c), None) if c.is_ascii_alphabetic() || ('α'..='ω').contains(&c))
}

/// Hauteur et profondeur approchées d'un texte (en em).
fn metrics(s: &str) -> (f32, f32) {
    let short = "acemnorsuvwxzıαεικνοπστυω+−=×÷·∗<>≤≥≈∼~-•∘";
    let deep = "gjpqyβγζημξρφχψςϕ(),;[]{}|/∫∬∮∑∏Q⟨⟩⌊⌋⌈⌉‖µ";
    let mut asc: f32 = 0.0;
    let mut desc: f32 = 0.0;
    for c in s.chars() {
        if c == ' ' {
            continue;
        }
        asc = asc.max(if short.contains(c) { 0.48 } else { 0.72 });
        desc = desc.max(if deep.contains(c) { 0.22 } else { 0.02 });
        if "=+−×÷<>≤≥".contains(c) {
            asc = asc.max(0.55);
        }
    }
    if asc == 0.0 {
        asc = 0.5;
    }
    (asc, desc)
}

struct L<'a> {
    m: &'a dyn Measure,
    base: f32,
    editing: bool,
}

/// Met en page une formule. `size` = taille du corps (unités du document).
pub fn layout(row: &[Atom], size: f32, m: &dyn Measure, editing: bool) -> MBox {
    let l = L {
        m,
        base: size,
        editing,
    };
    l.row(row, Vec::new(), Style::Display)
}

/// Formule dans une phrase (style « texte » de TeX) : fractions et limites plus compactes,
/// pour ne pas écarter les lignes du paragraphe.
pub fn layout_inline(latex: &str, size: f32, m: &dyn Measure) -> MBox {
    let l = L {
        m,
        base: size,
        editing: false,
    };
    l.row(&super::parse_latex(latex), Vec::new(), Style::Text)
}

impl L<'_> {
    fn sz(&self, st: Style) -> f32 {
        self.base * st.scale()
    }

    fn glyph(&self, text: &str, sz: f32, display: &str) -> MBox {
        let w = self.m.width(display, sz);
        let (a, d) = metrics(text);
        MBox {
            w,
            asc: a * sz,
            desc: d * sz,
            prims: vec![Prim::Glyph {
                pos: pos2(0.0, 0.0),
                text: display.into(),
                size: sz,
            }],
            hits: Vec::new(),
            tints: Vec::new(),
        }
    }

    fn row(&self, row: &[Atom], path: Path, st: Style) -> MBox {
        let sz = self.sz(st);
        let mut out = MBox::default();
        if row.is_empty() {
            if self.editing {
                let w = 0.55 * sz;
                let rect =
                    Rect::from_min_max(pos2(0.06 * sz, -0.62 * sz), pos2(w - 0.06 * sz, 0.08 * sz));
                out = MBox {
                    w,
                    asc: 0.66 * sz,
                    desc: 0.1 * sz,
                    prims: vec![Prim::Placeholder { rect }],
                    hits: Vec::new(),
                    tints: Vec::new(),
                };
            } else {
                out.asc = 0.5 * sz;
            }
            out.hits.push(Hit {
                path,
                rect: Rect::from_min_max(
                    pos2(0.0, -out.asc.max(0.6 * sz)),
                    pos2(out.w.max(0.3 * sz), out.desc.max(0.15 * sz)),
                ),
                xs: vec![out.w * 0.5],
            });
            return out;
        }
        let mut x = 0.0;
        let mut xs = Vec::with_capacity(row.len() + 1);
        let mut prev_class: Option<Class> = None;
        // Hauteur/profondeur de l'atome précédent, pour placer exposants et indices.
        let mut prev_metrics = (0.72 * sz, 0.0);
        for (i, a) in row.iter().enumerate() {
            let mut cls = class_of(a);
            // Un « − » en début de ligne ou après un opérateur est un signe, pas une opération.
            if cls == Class::Bin
                && matches!(
                    prev_class,
                    None | Some(Class::Bin | Class::Rel | Class::Open | Class::Punct | Class::Op)
                )
            {
                cls = Class::Ord;
            }
            if !matches!(a, Atom::Scripts { .. }) {
                if let Some(p) = prev_class {
                    x += spacing(p, cls, st) * sz;
                }
            }
            xs.push(x);
            let mut p = path.clone();
            p.push((i, 0));
            let b = match a {
                Atom::Scripts { sup, sub } => {
                    self.scripts(sup.as_ref(), sub.as_ref(), &path, i, st, prev_metrics)
                }
                _ => self.atom(a, &path, i, st),
            };
            if !matches!(a, Atom::Scripts { .. }) {
                prev_metrics = (b.asc, b.desc);
                prev_class = Some(cls);
            }
            out.asc = out.asc.max(b.asc);
            out.desc = out.desc.max(b.desc);
            let w = b.w;
            out.add(b, x, 0.0);
            x += w;
        }
        xs.push(x);
        out.w = x;
        out.hits.push(Hit {
            path,
            rect: Rect::from_min_max(pos2(0.0, -out.asc), pos2(x, out.desc)),
            xs,
        });
        out
    }

    fn child(path: &Path, i: usize, slot: usize) -> Path {
        let mut p = path.clone();
        p.push((i, slot));
        p
    }

    fn atom(&self, a: &Atom, path: &Path, i: usize, st: Style) -> MBox {
        let sz = self.sz(st);
        let axis = 0.25 * sz;
        let rule = (0.055 * sz).max(0.5);
        match a {
            Atom::Sym(s) => {
                let shown: String = if is_italic_sym(s) {
                    s.chars().map(italic).collect()
                } else {
                    s.clone()
                };
                self.glyph(s, sz, &shown)
            }
            Atom::Text(t) | Atom::Func(t) => {
                let mut b = self.glyph(t, sz, t);
                // Texte : un peu d'air après une fonction (sin x).
                if matches!(a, Atom::Func(_)) {
                    b.w += 0.04 * sz;
                }
                b
            }
            Atom::Space(em) => MBox {
                w: em * sz,
                asc: 0.0,
                desc: 0.0,
                ..Default::default()
            },
            Atom::Color { rgb, body } => {
                let mut b = self.row(body, Self::child(path, i, 0), st);
                let n = b.prims.len();
                b.tints.push((0, n, *rgb));
                b
            }
            Atom::Frac(n, d) => {
                let fs = st.frac();
                let nb = self.row(n, Self::child(path, i, 0), fs);
                let db = self.row(d, Self::child(path, i, 1), fs);
                let gap = if st == Style::Display {
                    0.16 * sz
                } else {
                    0.1 * sz
                };
                let pad = 0.12 * sz;
                let w = nb.w.max(db.w) + 2.0 * pad;
                let mut b = MBox {
                    w,
                    ..Default::default()
                };
                let n_base = -(axis + rule * 0.5 + gap + nb.desc);
                let d_base = -axis + rule * 0.5 + gap + db.asc;
                b.asc = -n_base + nb.asc;
                b.desc = d_base + db.desc;
                let (nw, dw) = (nb.w, db.w);
                b.add(nb, (w - nw) * 0.5, n_base);
                b.add(db, (w - dw) * 0.5, d_base);
                b.prims.push(Prim::Rule {
                    rect: Rect::from_min_max(
                        pos2(0.04 * sz, -axis - rule * 0.5),
                        pos2(w - 0.04 * sz, -axis + rule * 0.5),
                    ),
                });
                b
            }
            Atom::Root(idx, body) => {
                let bb = self.row(body, Self::child(path, i, 1), st.cramped_text().max(st));
                let clear = 0.14 * sz;
                let top = -(bb.asc.max(0.62 * sz) + clear);
                let bottom = bb.desc.max(0.12 * sz);
                let rw = 0.62 * sz;
                let ya = bottom - (bottom - top) * 0.42;
                let mut b = MBox::default();
                let mut dx = 0.0;
                let show_index = !idx.is_empty() || (self.editing && body_is_root_n(idx));
                if show_index {
                    let ib = self.row(idx, Self::child(path, i, 0), Style::ScriptScript);
                    let ix = (0.5 * rw - ib.w).min(0.0);
                    dx = -ix;
                    let iy = ya - 0.12 * sz;
                    b.asc = b.asc.max(-iy + ib.asc);
                    let w = ib.w;
                    b.add(ib, 0.5 * rw - w + dx, iy);
                }
                let t = rule;
                let x0 = dx;
                let pts = vec![
                    pos2(x0, ya + 0.04 * sz),
                    pos2(x0 + 0.16 * rw, ya - 0.03 * sz),
                    pos2(x0 + 0.48 * rw, bottom),
                    pos2(x0 + 0.92 * rw, top + t * 0.5),
                    pos2(x0 + rw + bb.w + 0.08 * sz, top + t * 0.5),
                ];
                b.prims.push(Prim::Path {
                    pts,
                    width: t,
                    closed: false,
                });
                let w = bb.w;
                b.add(bb, x0 + rw, 0.0);
                b.w = x0 + rw + w + 0.12 * sz;
                b.asc = b.asc.max(-top + t);
                b.desc = b.desc.max(bottom + 0.02 * sz);
                b
            }
            Atom::Scripts { .. } => unreachable!(),
            Atom::BigOp { op, sub, sup } => self.big_op(op, sub, sup, path, i, st),
            Atom::Accent { kind, body } => {
                let bb = self.row(body, Self::child(path, i, 0), st);
                let mut b = MBox {
                    w: bb.w,
                    asc: bb.asc,
                    desc: bb.desc,
                    ..Default::default()
                };
                let top = -bb.asc - 0.1 * sz;
                let t = rule;
                let w = bb.w;
                // Les lettres italiques penchent : l'accent se décale un peu à droite.
                let slant =
                    if body.len() == 1 && matches!(&body[0], Atom::Sym(s) if is_italic_sym(s)) {
                        0.08 * sz
                    } else {
                        0.0
                    };
                match kind {
                    Accent::Vec => {
                        let aw = w.max(0.5 * sz);
                        let x1 = slant + (w - aw) * 0.5;
                        let y = top - 0.08 * sz;
                        let x2 = x1 + aw;
                        let hs = 0.13 * sz;
                        b.prims.push(Prim::Path {
                            pts: vec![pos2(x1, y), pos2(x2, y)],
                            width: t,
                            closed: false,
                        });
                        b.prims.push(Prim::Path {
                            pts: vec![
                                pos2(x2 - hs, y - hs * 0.75),
                                pos2(x2, y),
                                pos2(x2 - hs, y + hs * 0.75),
                            ],
                            width: t,
                            closed: false,
                        });
                        b.asc = -y + hs;
                    }
                    Accent::Bar => {
                        let y = top - 0.04 * sz;
                        b.prims.push(Prim::Rule {
                            rect: Rect::from_min_max(
                                pos2(slant + 0.02 * sz, y - t),
                                pos2(slant + w.max(0.4 * sz), y),
                            ),
                        });
                        b.asc = -y + t + 0.02 * sz;
                    }
                    Accent::Hat => {
                        let y = top - 0.02 * sz;
                        let cx = slant + w * 0.5;
                        let hw = (w * 0.5).clamp(0.18 * sz, 2.0 * sz);
                        b.prims.push(Prim::Path {
                            pts: vec![pos2(cx - hw, y), pos2(cx, y - 0.16 * sz), pos2(cx + hw, y)],
                            width: t,
                            closed: false,
                        });
                        b.asc = -y + 0.18 * sz;
                    }
                    Accent::Tilde => {
                        let y = top - 0.08 * sz;
                        let cx = slant + w * 0.5;
                        let hw = (w * 0.5).clamp(0.2 * sz, 2.0 * sz);
                        let pts = (0..=16)
                            .map(|k| {
                                let u = k as f32 / 16.0;
                                pos2(
                                    cx - hw + 2.0 * hw * u,
                                    y - (u * std::f32::consts::TAU).sin() * 0.05 * sz,
                                )
                            })
                            .collect();
                        b.prims.push(Prim::Path {
                            pts,
                            width: t,
                            closed: false,
                        });
                        b.asc = -y + 0.1 * sz;
                    }
                    Accent::Dot | Accent::DDot => {
                        let y = top - 0.06 * sz;
                        let cx = slant + w * 0.5;
                        let r = 0.05 * sz;
                        if *kind == Accent::Dot {
                            b.prims.push(Prim::Dot {
                                center: pos2(cx, y),
                                r,
                            });
                        } else {
                            b.prims.push(Prim::Dot {
                                center: pos2(cx - 0.11 * sz, y),
                                r,
                            });
                            b.prims.push(Prim::Dot {
                                center: pos2(cx + 0.11 * sz, y),
                                r,
                            });
                        }
                        b.asc = -y + r + 0.02 * sz;
                    }
                    Accent::Underline => {
                        let y = bb.desc + 0.08 * sz;
                        b.prims.push(Prim::Rule {
                            rect: Rect::from_min_max(pos2(0.0, y), pos2(w, y + t)),
                        });
                        b.desc = y + t;
                    }
                    Accent::Boxed => {
                        let pad = 0.18 * sz;
                        let r = Rect::from_min_max(
                            pos2(0.0, -bb.asc - pad),
                            pos2(w + 2.0 * pad, bb.desc + pad),
                        );
                        b.prims.push(Prim::Path {
                            pts: vec![
                                r.left_top(),
                                r.right_top(),
                                r.right_bottom(),
                                r.left_bottom(),
                            ],
                            width: t,
                            closed: true,
                        });
                        let mut inner = std::mem::take(&mut b.prims);
                        b.add(bb, pad, 0.0);
                        b.prims.append(&mut inner);
                        b.w = w + 2.0 * pad;
                        b.asc = bb_asc_plus(&b, -r.top());
                        b.desc = r.bottom() + t;
                        return b;
                    }
                    Accent::Cancel => {
                        b.prims.push(Prim::Path {
                            pts: vec![pos2(0.0, bb.desc), pos2(w, -bb.asc)],
                            width: t,
                            closed: false,
                        });
                    }
                }
                b.add(bb, 0.0, 0.0);
                b
            }
            Atom::Delim { l, r, body } => {
                let bb = self.row(body, Self::child(path, i, 0), st);
                let half = (bb.asc - axis).max(bb.desc + axis).max(0.5 * sz) + 0.08 * sz;
                let (top, bot) = (-axis - half, -axis + half);
                let mut b = MBox::default();
                let (lw, lp) = self.delim(l, top, bot, sz, false);
                let mut x = 0.0;
                for p in lp {
                    b.prims.push(p);
                }
                x += lw;
                let w = bb.w;
                b.asc = bb.asc.max(-top);
                b.desc = bb.desc.max(bot);
                b.add(bb, x + 0.04 * sz, 0.0);
                x += w + 0.08 * sz;
                let (rw, rp) = self.delim(r, top, bot, sz, true);
                for mut p in rp {
                    shift_prim(&mut p, x);
                    b.prims.push(p);
                }
                b.w = x + rw;
                b
            }
            Atom::Matrix { kind, rows } => self.matrix(*kind, rows, path, i, st),
            Atom::Arrow { kind, over, under } => {
                let ss = st.sup();
                let ob = self.row(over, Self::child(path, i, 0), ss);
                let ub = self.row(under, Self::child(path, i, 1), ss);
                let w = ob.w.max(ub.w).max(0.9 * sz) + 0.7 * sz;
                let y = -axis;
                let mut b = MBox {
                    w,
                    ..Default::default()
                };
                arrow_prims(&mut b.prims, kind, 0.08 * sz, w - 0.08 * sz, y, sz, rule);
                let ob_base = y - 0.2 * sz - ob.desc;
                let ub_base = y + 0.22 * sz + ub.asc;
                b.asc = (-ob_base + ob.asc).max(axis + 0.25 * sz);
                b.desc = if under.is_empty() && !self.editing {
                    0.1 * sz
                } else {
                    ub_base + ub.desc
                };
                let (ow, uw) = (ob.w, ub.w);
                b.add(ob, (w - ow) * 0.5, ob_base);
                if !under.is_empty() || self.editing {
                    b.add(ub, (w - uw) * 0.5, ub_base);
                }
                b
            }
        }
    }

    fn scripts(
        &self,
        sup: Option<&Row>,
        sub: Option<&Row>,
        path: &Path,
        i: usize,
        st: Style,
        prev: (f32, f32),
    ) -> MBox {
        let sz = self.sz(st);
        let ss = st.sup();
        let mut b = MBox::default();
        let sp = sup.map(|r| self.row(r, Self::child(path, i, 0), ss));
        let sb = sub.map(|r| self.row(r, Self::child(path, i, 1), ss));
        let mut up = (prev.0 - 0.28 * sz).max(0.38 * sz);
        let mut down = (prev.1 + 0.08 * sz).max(0.18 * sz);
        if let (Some(p), Some(s)) = (&sp, &sb) {
            // Exposant et indice ne doivent pas se toucher.
            let gap = (down - s.asc) - (-up + p.desc);
            if gap < 0.12 * sz {
                let fix = 0.12 * sz - gap;
                up += fix * 0.5;
                down += fix * 0.5;
            }
        }
        let x0 = 0.03 * sz;
        let mut w: f32 = 0.0;
        if let Some(p) = sp {
            b.asc = b.asc.max(up + p.asc);
            w = w.max(p.w);
            b.add(p, x0 + 0.04 * sz, -up);
        }
        if let Some(s) = sb {
            b.desc = b.desc.max(down + s.desc);
            w = w.max(s.w);
            b.add(s, x0, down);
        }
        b.w = x0 + w + 0.06 * sz;
        b
    }

    fn big_op(&self, op: &str, sub: &Row, sup: &Row, path: &Path, i: usize, st: Style) -> MBox {
        let sz = self.sz(st);
        let axis = 0.25 * sz;
        let ss = st.sup();
        let display = st == Style::Display;
        let is_word = op.chars().all(|c| c.is_ascii_alphabetic() || c == ' ');
        let integral = side_limits(op);
        // Le symbole, agrandi en display, centré sur l'axe.
        let mut ob = if is_word {
            self.glyph(op, sz, op)
        } else {
            let k = if integral {
                if display {
                    1.9
                } else {
                    1.35
                }
            } else if display {
                1.55
            } else {
                1.15
            };
            let osz = sz * k;
            let mut g = self.glyph(op, osz, op);
            let (a, d) = if integral { (0.86, 0.3) } else { (0.76, 0.24) };
            // Recentre le glyphe sur l'axe.
            let dy = (a - d) * 0.5 * osz - axis;
            for p in &mut g.prims {
                if let Prim::Glyph { pos, .. } = p {
                    pos.y += dy;
                }
            }
            g.asc = a * osz - dy;
            g.desc = d * osz + dy;
            g
        };
        if integral {
            ob.w += 0.02 * sz;
        }
        let show_sub = !sub.is_empty() || self.editing;
        let show_sup = (!sup.is_empty() || self.editing) && op != "lim" && !op.starts_with("lim ");
        let spb = show_sup.then(|| self.row(sup, Self::child(path, i, 0), ss));
        let sbb = show_sub.then(|| self.row(sub, Self::child(path, i, 1), ss));
        let mut b = MBox::default();
        if (display || is_word) && !integral {
            // Bornes au-dessus et au-dessous.
            let w =
                ob.w.max(spb.as_ref().map_or(0.0, |x| x.w))
                    .max(sbb.as_ref().map_or(0.0, |x| x.w));
            let (oasc, odesc, ow) = (ob.asc, ob.desc, ob.w);
            b.asc = oasc;
            b.desc = odesc;
            b.add(ob, (w - ow) * 0.5, 0.0);
            if let Some(p) = spb {
                let y = -oasc - 0.1 * sz - p.desc;
                b.asc = -y + p.asc;
                let pw = p.w;
                b.add(p, (w - pw) * 0.5, y);
            }
            if let Some(s) = sbb {
                let y = odesc + 0.1 * sz + s.asc;
                b.desc = y + s.desc;
                let sw = s.w;
                b.add(s, (w - sw) * 0.5, y);
            }
            b.w = w;
        } else {
            let (oasc, odesc, ow) = (ob.asc, ob.desc, ob.w);
            b.asc = oasc;
            b.desc = odesc;
            b.add(ob, 0.0, 0.0);
            let mut w = ow;
            if let Some(p) = spb {
                let y = -oasc + p.asc * 0.6;
                b.asc = b.asc.max(-y + p.asc);
                w = w.max(ow + p.w);
                b.add(p, ow - if integral { 0.02 * sz } else { 0.0 }, y);
            }
            if let Some(s) = sbb {
                let y = odesc - s.desc * 0.3;
                b.desc = b.desc.max(y + s.desc);
                let x = if integral { ow * 0.55 } else { ow };
                w = w.max(x + s.w);
                b.add(s, x, y);
            }
            b.w = w + 0.04 * sz;
        }
        b
    }

    fn matrix(&self, kind: MatKind, rows: &[Vec<Row>], path: &Path, i: usize, st: Style) -> MBox {
        let sz = self.sz(st);
        let axis = 0.25 * sz;
        let cs = if kind == MatKind::Aligned || kind == MatKind::Cases {
            st.cramped_text().max(Style::Text)
        } else {
            st.cramped_text().max(Style::Text)
        };
        let cols = rows.first().map_or(0, |r| r.len());
        let mut cells: Vec<Vec<MBox>> = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            cells.push(
                row.iter()
                    .enumerate()
                    .map(|(c, cell)| self.row(cell, Self::child(path, i, r * cols + c), cs))
                    .collect(),
            );
        }
        let col_w: Vec<f32> = (0..cols)
            .map(|c| {
                cells
                    .iter()
                    .map(|r| r.get(c).map_or(0.0, |b| b.w))
                    .fold(0.0, f32::max)
            })
            .collect();
        let row_a: Vec<f32> = cells
            .iter()
            .map(|r| r.iter().map(|b| b.asc).fold(0.6 * sz, f32::max))
            .collect();
        let row_d: Vec<f32> = cells
            .iter()
            .map(|r| r.iter().map(|b| b.desc).fold(0.2 * sz, f32::max))
            .collect();
        let row_gap = if kind == MatKind::Aligned {
            0.3 * sz
        } else {
            0.22 * sz
        };
        let col_gap = match kind {
            MatKind::Aligned => 0.0,
            MatKind::Cases => 1.0 * sz,
            _ => 0.8 * sz,
        };
        let total_h: f32 = row_a.iter().zip(&row_d).map(|(a, d)| a + d).sum::<f32>()
            + row_gap * (rows.len().saturating_sub(1)) as f32;
        let top = -axis - total_h * 0.5;
        let (ld, rd) = kind.delims();
        let (dtop, dbot) = (top - 0.06 * sz, top + total_h + 0.06 * sz);
        let (lw, lp) = self.delim(ld, dtop, dbot, sz, false);
        let mut b = MBox::default();
        b.prims.extend(lp);
        let x0 = lw + if ld.is_empty() { 0.0 } else { 0.1 * sz };
        let mut y = top;
        for (r, row) in cells.into_iter().enumerate() {
            let base = y + row_a[r];
            let mut x = x0;
            for (c, cell) in row.into_iter().enumerate() {
                let cw = col_w[c];
                let dx = match kind {
                    MatKind::Cases => 0.0,
                    MatKind::Aligned if c % 2 == 0 => cw - cell.w,
                    MatKind::Aligned => 0.0,
                    _ => (cw - cell.w) * 0.5,
                };
                b.add(cell, x + dx, base);
                x += cw + col_gap;
            }
            y = base + row_d[r] + row_gap;
        }
        let inner_w: f32 = col_w.iter().sum::<f32>() + col_gap * (cols.saturating_sub(1)) as f32;
        let x_end = x0 + inner_w + if rd.is_empty() { 0.0 } else { 0.1 * sz };
        let (rw, rp) = self.delim(rd, dtop, dbot, sz, true);
        for mut p in rp {
            shift_prim(&mut p, x_end);
            b.prims.push(p);
        }
        b.w = x_end + rw;
        b.asc = -dtop;
        b.desc = dbot;
        b
    }

    /// Délimiteur extensible : glyphe de la police s'il est petit, tracé sinon.
    /// Renvoie la largeur et les primitives (origine x = 0).
    fn delim(&self, d: &str, top: f32, bot: f32, sz: f32, _right: bool) -> (f32, Vec<Prim>) {
        if d.is_empty() {
            return (0.0, Vec::new());
        }
        let h = bot - top;
        if h <= 1.2 * sz {
            let w = self.m.width(d, sz);
            return (
                w,
                vec![Prim::Glyph {
                    pos: pos2(0.0, bot - 0.2 * sz - (h - 0.95 * sz).max(0.0) * 0.5),
                    text: d.into(),
                    size: sz,
                }],
            );
        }
        let t = (0.055 * sz + h * 0.008).max(0.5);
        let w = (0.32 * sz + h * 0.04).min(0.6 * sz);
        let mid = (top + bot) * 0.5;
        let p = |x: f32, y: f32| pos2(x, y);
        let path = |pts: Vec<Pos2>| Prim::Path {
            pts,
            width: t,
            closed: false,
        };
        let prims = match d {
            "(" | ")" => {
                let left = d == "(";
                let pts: Vec<Pos2> = (0..=20)
                    .map(|k| {
                        let u = k as f32 / 20.0;
                        let bulge = (u * std::f32::consts::PI).sin();
                        let x = if left {
                            w * 0.85 - w * 0.6 * bulge
                        } else {
                            w * 0.15 + w * 0.6 * bulge
                        };
                        p(x, top + u * h)
                    })
                    .collect();
                vec![path(pts)]
            }
            "[" => vec![path(vec![
                p(w * 0.8, top),
                p(w * 0.3, top),
                p(w * 0.3, bot),
                p(w * 0.8, bot),
            ])],
            "]" => vec![path(vec![
                p(w * 0.2, top),
                p(w * 0.7, top),
                p(w * 0.7, bot),
                p(w * 0.2, bot),
            ])],
            "⌊" => vec![path(vec![
                p(w * 0.3, top),
                p(w * 0.3, bot),
                p(w * 0.8, bot),
            ])],
            "⌋" => vec![path(vec![
                p(w * 0.7, top),
                p(w * 0.7, bot),
                p(w * 0.2, bot),
            ])],
            "⌈" => vec![path(vec![
                p(w * 0.8, top),
                p(w * 0.3, top),
                p(w * 0.3, bot),
            ])],
            "⌉" => vec![path(vec![
                p(w * 0.2, top),
                p(w * 0.7, top),
                p(w * 0.7, bot),
            ])],
            "{" | "}" => {
                let left = d == "{";
                let f = |x: f32| if left { x } else { w - x };
                let q = h * 0.5;
                let mut pts = Vec::new();
                // Deux demi-accolades lissées (courbes de Bézier quadratiques).
                let curve = |pts: &mut Vec<Pos2>, a: Pos2, c: Pos2, b: Pos2| {
                    for k in 0..=8 {
                        let u = k as f32 / 8.0;
                        let v = 1.0 - u;
                        pts.push(pos2(
                            v * v * a.x + 2.0 * v * u * c.x + u * u * b.x,
                            v * v * a.y + 2.0 * v * u * c.y + u * u * b.y,
                        ));
                    }
                };
                curve(
                    &mut pts,
                    p(f(w * 0.85), top),
                    p(f(w * 0.45), top),
                    p(f(w * 0.45), top + q * 0.3),
                );
                pts.push(p(f(w * 0.45), mid - q * 0.25));
                curve(
                    &mut pts,
                    p(f(w * 0.45), mid - q * 0.25),
                    p(f(w * 0.45), mid),
                    p(f(w * 0.1), mid),
                );
                curve(
                    &mut pts,
                    p(f(w * 0.1), mid),
                    p(f(w * 0.45), mid),
                    p(f(w * 0.45), mid + q * 0.25),
                );
                pts.push(p(f(w * 0.45), bot - q * 0.3));
                curve(
                    &mut pts,
                    p(f(w * 0.45), bot - q * 0.3),
                    p(f(w * 0.45), bot),
                    p(f(w * 0.85), bot),
                );
                vec![path(pts)]
            }
            "⟨" => vec![path(vec![
                p(w * 0.8, top),
                p(w * 0.2, mid),
                p(w * 0.8, bot),
            ])],
            "⟩" => vec![path(vec![
                p(w * 0.2, top),
                p(w * 0.8, mid),
                p(w * 0.2, bot),
            ])],
            "‖" => vec![
                path(vec![p(w * 0.35, top), p(w * 0.35, bot)]),
                path(vec![p(w * 0.65, top), p(w * 0.65, bot)]),
            ],
            _ => vec![path(vec![p(w * 0.5, top), p(w * 0.5, bot)])],
        };
        (w, prims)
    }
}

fn body_is_root_n(_idx: &Row) -> bool {
    false
}

fn bb_asc_plus(b: &MBox, v: f32) -> f32 {
    b.asc.max(v)
}

fn shift_prim(p: &mut Prim, dx: f32) {
    let d = vec2(dx, 0.0);
    match p {
        Prim::Glyph { pos, .. } => *pos += d,
        Prim::Rule { rect } | Prim::Placeholder { rect } => *rect = rect.translate(d),
        Prim::Path { pts, .. } => pts.iter_mut().for_each(|q| *q += d),
        Prim::Dot { center, .. } => *center += d,
    }
}

/// Flèches de réaction : →, ←, ↔, ⇒, ⇔, ⇌.
fn arrow_prims(out: &mut Vec<Prim>, kind: &str, x1: f32, x2: f32, y: f32, sz: f32, t: f32) {
    let hs = 0.16 * sz;
    let line = |a: Pos2, b: Pos2| Prim::Path {
        pts: vec![a, b],
        width: t,
        closed: false,
    };
    let head_r = |x: f32, y: f32| Prim::Path {
        pts: vec![
            pos2(x - hs, y - hs * 0.7),
            pos2(x, y),
            pos2(x - hs, y + hs * 0.7),
        ],
        width: t,
        closed: false,
    };
    let head_l = |x: f32, y: f32| Prim::Path {
        pts: vec![
            pos2(x + hs, y - hs * 0.7),
            pos2(x, y),
            pos2(x + hs, y + hs * 0.7),
        ],
        width: t,
        closed: false,
    };
    match kind {
        "←" => {
            out.push(line(pos2(x1, y), pos2(x2, y)));
            out.push(head_l(x1, y));
        }
        "↔" => {
            out.push(line(pos2(x1, y), pos2(x2, y)));
            out.push(head_l(x1, y));
            out.push(head_r(x2, y));
        }
        "⇒" | "⇔" => {
            let g = 0.07 * sz;
            out.push(line(
                pos2(x1 + if kind == "⇔" { hs * 0.5 } else { 0.0 }, y - g),
                pos2(x2 - hs * 0.5, y - g),
            ));
            out.push(line(
                pos2(x1 + if kind == "⇔" { hs * 0.5 } else { 0.0 }, y + g),
                pos2(x2 - hs * 0.5, y + g),
            ));
            out.push(Prim::Path {
                pts: vec![
                    pos2(x2 - hs, y - hs * 0.9),
                    pos2(x2, y),
                    pos2(x2 - hs, y + hs * 0.9),
                ],
                width: t,
                closed: false,
            });
            if kind == "⇔" {
                out.push(Prim::Path {
                    pts: vec![
                        pos2(x1 + hs, y - hs * 0.9),
                        pos2(x1, y),
                        pos2(x1 + hs, y + hs * 0.9),
                    ],
                    width: t,
                    closed: false,
                });
            }
        }
        "⇌" => {
            let g = 0.08 * sz;
            out.push(line(pos2(x1, y - g), pos2(x2, y - g)));
            out.push(Prim::Path {
                pts: vec![pos2(x2 - hs, y - g - hs * 0.7), pos2(x2, y - g)],
                width: t,
                closed: false,
            });
            out.push(line(pos2(x1, y + g), pos2(x2, y + g)));
            out.push(Prim::Path {
                pts: vec![pos2(x1 + hs, y + g + hs * 0.7), pos2(x1, y + g)],
                width: t,
                closed: false,
            });
        }
        _ => {
            out.push(line(pos2(x1, y), pos2(x2, y)));
            out.push(head_r(x2, y));
        }
    }
}

// ───────────── Éléments de la fiche ─────────────

thread_local! {
    /// Mises en page déjà calculées (formule, taille) : on ne refait rien tant que rien ne change.
    static CACHE: std::cell::RefCell<std::collections::HashMap<(String, u32), std::sync::Arc<MBox>>> = Default::default();
}

/// Mise en page d'une formule de la fiche, gardée en cache.
pub fn cached(latex: &str, size: f32, m: &dyn Measure) -> std::sync::Arc<MBox> {
    let key = (latex.to_string(), size.to_bits());
    if let Some(b) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return b;
    }
    let b = std::sync::Arc::new(layout(&super::parse(latex), size, m, false));
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 400 {
            c.clear();
        }
        c.insert(key, b.clone());
    });
    b
}

/// Marge autour d'une formule, en fraction de sa taille.
const PAD_X: f32 = 0.2;
const PAD_Y: f32 = 0.15;

/// Taille naturelle du cadre d'une formule (marges comprises).
pub fn natural_size(latex: &str, size: f32, m: &dyn Measure) -> egui::Vec2 {
    let b = cached(latex, size, m);
    vec2(
        b.w + 2.0 * PAD_X * size,
        b.asc + b.desc + 2.0 * PAD_Y * size,
    )
    .max(vec2(size, size))
}

/// Place une formule dans le cadre de l'élément : elle s'agrandit avec lui, sans se déformer.
/// Renvoie la mise en page, l'origine (ligne de base, coordonnées de la page) et l'échelle.
pub fn fit(
    m: &dyn Measure,
    p: &crate::model::MathProps,
    e: &crate::model::Element,
) -> (std::sync::Arc<MBox>, Pos2, f32) {
    let b = cached(&p.src, p.size, m);
    let nat = vec2(
        b.w + 2.0 * PAD_X * p.size,
        b.asc + b.desc + 2.0 * PAD_Y * p.size,
    );
    let s = (e.w / nat.x).min(e.h / nat.y).max(0.01);
    let x = e.x + (e.w - nat.x * s) * 0.5 + PAD_X * p.size * s;
    let y = e.y + (e.h - nat.y * s) * 0.5 + (PAD_Y * p.size + b.asc) * s;
    (b, pos2(x, y), s)
}

// ───────────── Peinture ─────────────

/// Peint une formule : `origin` = début de la ligne de base, à l'échelle `scale`.
/// Couleur de chaque primitive : la teinte la plus proche (la plus courte qui la contient).
fn tint_of(b: &MBox, k: usize) -> Option<u32> {
    b.tints
        .iter()
        .filter(|(a, z, _)| *a <= k && k < *z)
        .min_by_key(|(a, z, _)| z - a)
        .map(|t| t.2)
}

pub fn paint(painter: &egui::Painter, b: &MBox, origin: Pos2, scale: f32, base_color: Color32) {
    let tr = |p: Pos2| origin + p.to_vec2() * scale;
    for (k, p) in b.prims.iter().enumerate() {
        let color = match tint_of(b, k) {
            Some(c) => Color32::from_rgba_unmultiplied(
                (c >> 16) as u8,
                (c >> 8) as u8,
                c as u8,
                base_color.a(),
            ),
            None => base_color,
        };
        match p {
            Prim::Glyph { pos, text, size } => {
                let galley = painter.layout_no_wrap(
                    text.clone(),
                    egui::FontId::new(size * scale, egui::FontFamily::Name(FAMILY.into())),
                    color,
                );
                let base = galley
                    .rows
                    .first()
                    .and_then(|r| r.row.glyphs.first().map(|g| r.pos.y + g.pos.y))
                    .unwrap_or(size * scale * 0.8);
                let at = tr(*pos) - vec2(0.0, base);
                painter.galley(at, galley, color);
            }
            Prim::Rule { rect } => {
                painter.rect_filled(Rect::from_min_max(tr(rect.min), tr(rect.max)), 0.0, color);
            }
            Prim::Path { pts, width, closed } => {
                let pts: Vec<Pos2> = pts.iter().map(|q| tr(*q)).collect();
                let st = Stroke::new((width * scale).max(0.8), color);
                if *closed {
                    painter.add(egui::Shape::closed_line(pts, st));
                } else {
                    painter.add(egui::Shape::line(pts, st));
                }
            }
            Prim::Dot { center, r } => {
                painter.circle_filled(tr(*center), (r * scale).max(0.8), color);
            }
            Prim::Placeholder { rect } => {
                let r = Rect::from_min_max(tr(rect.min), tr(rect.max));
                painter.rect_filled(
                    r,
                    2.0,
                    Color32::from_rgba_unmultiplied(0xFF, 0x6A, 0x1A, 18),
                );
                let pts = vec![
                    r.left_top(),
                    r.right_top(),
                    r.right_bottom(),
                    r.left_bottom(),
                    r.left_top(),
                ];
                painter.extend(egui::Shape::dashed_line(
                    &pts,
                    Stroke::new(1.0, Color32::from_rgb(0xE0, 0x8A, 0x5A)),
                    3.0,
                    2.0,
                ));
            }
        }
    }
}

/// Écrit une formule en SVG (export PDF/PNG). `origin` = début de la ligne de base.
pub fn svg(s: &mut String, b: &MBox, origin: Pos2, scale: f32, base_color: &str) {
    let tr = |p: Pos2| origin + p.to_vec2() * scale;
    for (k, p) in b.prims.iter().enumerate() {
        let tinted = tint_of(b, k).map(|c| format!("#{c:06X}"));
        let color = tinted.as_deref().unwrap_or(base_color);
        match p {
            Prim::Glyph { pos, text, size } => {
                let at = tr(*pos);
                let _ = write!(
                    s,
                    r#"<text xml:space="preserve" x="{:.2}" y="{:.2}" font-family="'{SVG_FAMILY}', serif" font-size="{:.2}" fill="{color}">{}</text>"#,
                    at.x,
                    at.y,
                    size * scale,
                    esc(text)
                );
            }
            Prim::Rule { rect } => {
                let (a, z) = (tr(rect.min), tr(rect.max));
                let _ = write!(
                    s,
                    r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="{color}"/>"#,
                    a.x,
                    a.y,
                    z.x - a.x,
                    z.y - a.y
                );
            }
            Prim::Path { pts, width, closed } => {
                let mut d = String::new();
                for (k, q) in pts.iter().enumerate() {
                    let q = tr(*q);
                    let _ = write!(
                        d,
                        "{}{:.2} {:.2} ",
                        if k == 0 { "M" } else { "L" },
                        q.x,
                        q.y
                    );
                }
                if *closed {
                    d.push('Z');
                }
                let _ = write!(
                    s,
                    r#"<path d="{d}" fill="none" stroke="{color}" stroke-width="{:.2}" stroke-linejoin="round" stroke-linecap="round"/>"#,
                    width * scale
                );
            }
            Prim::Dot { center, r } => {
                let c = tr(*center);
                let _ = write!(
                    s,
                    r#"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{color}"/>"#,
                    c.x,
                    c.y,
                    r * scale
                );
            }
            Prim::Placeholder { .. } => {}
        }
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Mono;
    impl Measure for Mono {
        fn width(&self, text: &str, size: f32) -> f32 {
            text.chars().count() as f32 * size * 0.5
        }
    }

    #[test]
    fn frac_is_taller_than_text() {
        let a = layout(&super::super::parse("x"), 20.0, &Mono, false);
        let f = layout(&super::super::parse("\\frac{x}{y}"), 20.0, &Mono, false);
        assert!(f.asc > a.asc && f.desc > a.desc);
        assert!(f.w > 0.0);
    }

    #[test]
    fn hits_cover_every_slot() {
        let b = layout(
            &super::super::parse("\\frac{}{}+\\sqrt{x}"),
            20.0,
            &Mono,
            true,
        );
        // racine + numérateur + dénominateur + radicande
        assert_eq!(b.hits.len(), 4);
        assert!(b.hits.iter().any(|h| h.path == vec![(0, 0)]));
        assert!(b.hits.iter().any(|h| h.path == vec![(0, 1)]));
        assert!(b.hits.iter().any(|h| h.path == vec![(2, 1)]));
    }

    #[test]
    fn everything_lays_out() {
        for src in [
            "\\sum_{k=0}^{n} \\binom{n}{k} = 2^n",
            "\\int_a^b f(x)\\,dx",
            "\\lim_{x\\to+\\infty} \\left(1+\\frac{1}{x}\\right)^x = e",
            "\\begin{cases} x+y=2 \\\\ x-y=0 \\end{cases}",
            "\\vec{F} = m\\vec{a}",
            "\\ce{2H2 + O2 -> 2H2O}",
            "\\xrightarrow[\\Delta]{catalyseur}",
            "\\boxed{E=mc^2}",
        ] {
            let b = layout(&super::super::parse(src), 20.0, &Mono, false);
            assert!(b.w > 0.0 && b.w.is_finite(), "{src}");
            assert!(b.asc.is_finite() && b.desc.is_finite(), "{src}");
        }
    }
}
