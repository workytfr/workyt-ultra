//! Géométrie dynamique : une figure est une liste d'objets construits les uns à partir des
//! autres. Chaque objet ne dépend que d'objets plus anciens : la liste est déjà dans l'ordre
//! de calcul, et un seul passage (`solve`) recalcule toute la figure quand un point bouge.
//!
//! Un objet impossible (deux parallèles qui se coupent, un cercle de rayon nul) vaut
//! `Val::None` : il n'est pas dessiné, ses descendants non plus, et il réapparaît dès que la
//! figure le permet. Le même tracé (`marks`) sert à l'écran et à l'export.
use crate::repere::{self, fmt};
use egui::{pos2, vec2, Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fmt::Write,
    hash::{Hash, Hasher},
};

pub type P = [f64; 2];

pub const SIZE: Vec2 = vec2(720., 432.);
pub const MAX_ITEMS: usize = 256;
const MAX_CURVES: usize = 4;
const UNIT: f32 = 36.;

pub const INK: u32 = 0x342d27;
pub const BLUE: u32 = 0x2563eb;
pub const PURPLE: u32 = 0x7c3aed;
pub const TEAL: u32 = 0x087967;
pub const RED: u32 = 0xd94720;
pub const ANGLE: u32 = 0xc24a0a;
const HIDDEN: u32 = 0xb8b2aa;
/// Couleurs proposées pour un objet.
pub const SWATCHES: [u32; 6] = [RED, BLUE, TEAL, PURPLE, ANGLE, INK];

// ───────────── Modèle ─────────────

/// Une longueur, un angle ou un rapport : un nombre, ou une lettre réglée par un curseur
/// (le même curseur que celui des courbes).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Amount {
    Value(f64),
    Param(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Transform {
    /// Symétrie axiale.
    Reflect { axis: usize },
    /// Symétrie centrale.
    Center { c: usize },
    /// Translation de vecteur AB.
    Translate { a: usize, b: usize },
    /// Rotation de centre c, angle en degrés dans le sens direct.
    Rotate { c: usize, by: Amount },
    /// Homothétie de centre c.
    Dilate { c: usize, by: Amount },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "def", rename_all = "kebab-case")]
pub enum Def {
    Free {
        p: P,
    },
    /// Point sur un objet : paramètre le long d'une ligne, angle sur un cercle, abscisse sur
    /// une courbe.
    On {
        of: usize,
        t: f64,
    },
    /// `n` : laquelle des intersections (dans un ordre stable quand la figure bouge).
    Inter {
        a: usize,
        b: usize,
        n: u8,
    },
    Mid {
        a: usize,
        b: usize,
    },
    Segment {
        a: usize,
        b: usize,
    },
    Line {
        a: usize,
        b: usize,
    },
    Ray {
        a: usize,
        b: usize,
    },
    Perp {
        p: usize,
        l: usize,
    },
    Parallel {
        p: usize,
        l: usize,
    },
    /// Médiatrice.
    Bisector {
        a: usize,
        b: usize,
    },
    AngleBisector {
        a: usize,
        v: usize,
        b: usize,
    },
    Circle {
        c: usize,
        p: usize,
    },
    CircleR {
        c: usize,
        r: Amount,
    },
    Polygon {
        v: Vec<usize>,
    },
    Length {
        a: usize,
        b: usize,
    },
    Angle {
        a: usize,
        v: usize,
        b: usize,
    },
    Area {
        of: usize,
    },
    /// Courbe d'une formule, lue par `plot::read` comme dans l'éditeur de formules.
    Curve {
        f: String,
    },
    /// Équation en x et y d'une droite (`x = 3`, `2x+3y=6`) ou d'un cercle
    /// (`(x-1)^2+(y+2)^2=9`), recalculée à chaque curseur.
    Equation {
        f: String,
    },
    Image {
        of: usize,
        tr: Transform,
    },
}

impl Def {
    pub fn parents(&self) -> Vec<usize> {
        use Def::*;
        match self {
            Free { .. } | Curve { .. } | Equation { .. } => vec![],
            On { of, .. } | Area { of } | CircleR { c: of, .. } => vec![*of],
            Inter { a, b, .. }
            | Mid { a, b }
            | Segment { a, b }
            | Line { a, b }
            | Ray { a, b }
            | Bisector { a, b }
            | Length { a, b } => vec![*a, *b],
            Perp { p, l } | Parallel { p, l } => vec![*p, *l],
            Circle { c, p } => vec![*c, *p],
            AngleBisector { a, v, b } | Angle { a, v, b } => vec![*a, *v, *b],
            Polygon { v } => v.clone(),
            Image { of, tr } => {
                let mut v = vec![*of];
                match tr {
                    Transform::Reflect { axis } => v.push(*axis),
                    Transform::Center { c }
                    | Transform::Rotate { c, .. }
                    | Transform::Dilate { c, .. } => v.push(*c),
                    Transform::Translate { a, b } => v.extend([*a, *b]),
                }
                v
            }
        }
    }

    fn remap(&mut self, f: &impl Fn(usize) -> usize) {
        use Def::*;
        let g = |i: &mut usize| *i = f(*i);
        match self {
            Free { .. } | Curve { .. } | Equation { .. } => {}
            On { of, .. } | Area { of } | CircleR { c: of, .. } => g(of),
            Inter { a, b, .. }
            | Mid { a, b }
            | Segment { a, b }
            | Line { a, b }
            | Ray { a, b }
            | Bisector { a, b }
            | Length { a, b } => {
                g(a);
                g(b)
            }
            Perp { p, l } | Parallel { p, l } => {
                g(p);
                g(l)
            }
            Circle { c, p } => {
                g(c);
                g(p)
            }
            AngleBisector { a, v, b } | Angle { a, v, b } => {
                g(a);
                g(v);
                g(b)
            }
            Polygon { v } => v.iter_mut().for_each(g),
            Image { of, tr } => {
                g(of);
                match tr {
                    Transform::Reflect { axis } => g(axis),
                    Transform::Center { c }
                    | Transform::Rotate { c, .. }
                    | Transform::Dilate { c, .. } => g(c),
                    Transform::Translate { a, b } => {
                        g(a);
                        g(b)
                    }
                }
            }
        }
    }

    fn ok(&self) -> bool {
        let amount = |a: &Amount| match a {
            Amount::Value(v) => v.is_finite() && v.abs() <= 1e6,
            Amount::Param(p) => !p.is_empty() && p.chars().count() <= 3,
        };
        match self {
            Def::Free { p } => p.iter().all(|x| x.is_finite() && x.abs() <= 1000.),
            Def::On { t, .. } => t.is_finite() && t.abs() <= 1e6,
            Def::Inter { n, .. } => *n < 16,
            Def::CircleR { r, .. } => amount(r),
            Def::Polygon { v } => (3..=12).contains(&v.len()),
            Def::Curve { f } | Def::Equation { f } => !f.trim().is_empty() && f.len() <= 256,
            Def::Image {
                tr: Transform::Rotate { by, .. } | Transform::Dilate { by, .. },
                ..
            } => amount(by),
            _ => true,
        }
    }

    /// Point qu'on peut saisir et déplacer à la souris.
    pub fn movable(&self) -> bool {
        matches!(self, Def::Free { .. } | Def::On { .. })
    }

    fn is_point(&self) -> bool {
        matches!(
            self,
            Def::Free { .. } | Def::On { .. } | Def::Inter { .. } | Def::Mid { .. }
        )
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    #[serde(flatten)]
    pub def: Def,
    pub name: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "PlaneFile")]
pub struct Plane {
    pub items: Vec<Item>,
    /// Valeurs des curseurs (lettres des courbes, angles et rapports réglables).
    pub params: BTreeMap<String, f64>,
    pub center: [f32; 2],
    pub scale: f32,
    pub grid: bool,
    pub labels: bool,
    pub measures: bool,
}

impl Default for Plane {
    fn default() -> Self {
        Self {
            items: vec![],
            params: Default::default(),
            center: [0., 0.],
            scale: 1.,
            grid: true,
            labels: true,
            measures: true,
        }
    }
}

/// Les fiches de la version 0.1.1 : des points et des relations entre deux points.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
enum Relation {
    Segment,
    Line,
    Circle,
    Midpoint,
    Bisector,
}

fn yes() -> bool {
    true
}
fn one() -> f32 {
    1.
}

#[derive(Deserialize)]
struct PlaneFile {
    #[serde(default)]
    items: Vec<Item>,
    #[serde(default)]
    points: Vec<[f32; 2]>,
    #[serde(default)]
    objects: Vec<(Relation, usize, usize)>,
    #[serde(default)]
    expression: String,
    #[serde(default)]
    params: BTreeMap<String, f64>,
    #[serde(default)]
    center: [f32; 2],
    #[serde(default = "one")]
    scale: f32,
    #[serde(default = "yes")]
    grid: bool,
    #[serde(default = "yes")]
    labels: bool,
    #[serde(default = "yes")]
    measures: bool,
}

impl From<PlaneFile> for Plane {
    fn from(f: PlaneFile) -> Self {
        let mut g = Plane {
            items: f.items,
            params: f.params,
            center: f.center,
            scale: f.scale,
            grid: f.grid,
            labels: f.labels,
            measures: f.measures,
        };
        if g.items.is_empty() {
            g.upgrade(&f.points, &f.objects, &f.expression);
        }
        g
    }
}

/// Résultat du calcul d'un objet.
#[derive(Clone, Debug)]
pub enum Val {
    None,
    Point(P),
    Line {
        p: P,
        d: P,
        kind: Lk,
    },
    Circle {
        c: P,
        r: f64,
    },
    Polygon(Vec<P>),
    Curve(Box<crate::plot::Func>),
    /// Longueur ou aire, écrite à côté de l'objet mesuré.
    Measure {
        at: P,
        normal: P,
        text: String,
    },
    Angle {
        v: P,
        a: P,
        b: P,
        deg: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lk {
    Segment,
    Ray,
    Line,
}

impl Val {
    pub fn point(&self) -> Option<P> {
        match self {
            Val::Point(p) => Some(*p),
            _ => None,
        }
    }
    pub fn is_line(&self) -> bool {
        matches!(self, Val::Line { .. })
    }
    pub fn is_curve_like(&self) -> bool {
        matches!(
            self,
            Val::Line { .. } | Val::Circle { .. } | Val::Curve(_) | Val::Polygon(_)
        )
    }
}

// ───────────── Calcul vectoriel ─────────────

fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
fn mul(a: P, k: f64) -> P {
    [a[0] * k, a[1] * k]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn len(a: P) -> f64 {
    dot(a, a).sqrt()
}
fn norm(a: P) -> P {
    let l = len(a);
    if l < 1e-12 {
        [0., 0.]
    } else {
        mul(a, 1. / l)
    }
}
fn perp(a: P) -> P {
    [-a[1], a[0]]
}
fn mid(a: P, b: P) -> P {
    mul(add(a, b), 0.5)
}
fn finite(p: P) -> bool {
    p[0].is_finite() && p[1].is_finite() && p[0].abs() < 1e7 && p[1].abs() < 1e7
}

fn in_range(kind: Lk, t: f64) -> bool {
    const E: f64 = 1e-9;
    match kind {
        Lk::Segment => (-E..=1. + E).contains(&t),
        Lk::Ray => t >= -E,
        Lk::Line => true,
    }
}

/// Application affine q ↦ M q + o, et le facteur appliqué aux rayons.
struct Affine {
    m: [[f64; 2]; 2],
    o: P,
    k: f64,
}
impl Affine {
    fn apply(&self, q: P) -> P {
        add(
            [
                self.m[0][0] * q[0] + self.m[0][1] * q[1],
                self.m[1][0] * q[0] + self.m[1][1] * q[1],
            ],
            self.o,
        )
    }
    fn around(c: P, m: [[f64; 2]; 2], k: f64) -> Self {
        let mut a = Affine { m, o: [0., 0.], k };
        a.o = sub(c, a.apply(c));
        a
    }
}

// ───────────── Intersections ─────────────

fn segments_of(v: &Val) -> Vec<(P, P, Lk)> {
    match v {
        Val::Line { p, d, kind } => vec![(*p, *d, *kind)],
        Val::Polygon(pts) => (0..pts.len())
            .map(|i| (pts[i], sub(pts[(i + 1) % pts.len()], pts[i]), Lk::Segment))
            .collect(),
        _ => vec![],
    }
}

fn line_line(a: (P, P, Lk), b: (P, P, Lk)) -> Option<P> {
    let den = cross(a.1, b.1);
    if den.abs() < 1e-12 * len(a.1) * len(b.1) {
        return None;
    }
    let w = sub(b.0, a.0);
    let s = cross(w, b.1) / den;
    let t = cross(w, a.1) / den;
    (in_range(a.2, s) && in_range(b.2, t)).then(|| add(a.0, mul(a.1, s)))
}

fn line_circle(l: (P, P, Lk), c: P, r: f64) -> Vec<P> {
    let (p, d, kind) = l;
    let dd = dot(d, d);
    if dd < 1e-18 {
        return vec![];
    }
    let f = sub(p, c);
    let b = dot(f, d) / dd;
    let disc = b * b - (dot(f, f) - r * r) / dd;
    if disc < -1e-9 {
        return vec![];
    }
    let s = disc.max(0.).sqrt();
    [-b - s, -b + s]
        .into_iter()
        .filter(|&t| in_range(kind, t))
        .map(|t| add(p, mul(d, t)))
        .collect()
}

fn circle_circle(c1: P, r1: f64, c2: P, r2: f64) -> Vec<P> {
    let d = len(sub(c2, c1));
    if d < 1e-12 || d > r1 + r2 + 1e-9 || d < (r1 - r2).abs() - 1e-9 {
        return vec![];
    }
    let a = (r1 * r1 - r2 * r2 + d * d) / (2. * d);
    let h = (r1 * r1 - a * a).max(0.).sqrt();
    let u = norm(sub(c2, c1));
    let m = add(c1, mul(u, a));
    vec![add(m, mul(perp(u), h)), sub(m, mul(perp(u), h))]
}

/// Zéros d'une fonction sur [−40 ; 40], dans l'ordre des abscisses.
fn roots(g: impl Fn(f64) -> f64) -> Vec<f64> {
    roots_in(g, -40., 40., 3200)
}

/// Zéros d'une fonction sur [a ; b], cherchés sur `n` intervalles puis affinés par dichotomie.
fn roots_in(g: impl Fn(f64) -> f64, a: f64, b: f64, n: usize) -> Vec<f64> {
    let h = (b - a) / n as f64;
    let mut out: Vec<f64> = vec![];
    let mut x0 = a;
    let mut y0 = g(x0);
    for i in 1..=n {
        let x1 = a + h * i as f64;
        let y1 = g(x1);
        if y0.is_finite() && y1.is_finite() {
            if y0 == 0. {
                out.push(x0);
            } else if y0 * y1 < 0. {
                let (mut lo, mut hi, mut ylo) = (x0, x1, y0);
                for _ in 0..60 {
                    let m = (lo + hi) / 2.;
                    let ym = g(m);
                    if !ym.is_finite() {
                        break;
                    }
                    if ym * ylo <= 0. {
                        hi = m;
                    } else {
                        lo = m;
                        ylo = ym;
                    }
                }
                let x = (lo + hi) / 2.;
                // Un changement de signe à travers une asymptote n'est pas un zéro.
                if g(x).abs() < 1e-6 * (1. + y0.abs().min(y1.abs())) {
                    out.push(x);
                }
            }
        }
        if out.len() >= 16 {
            break;
        }
        x0 = x1;
        y0 = y1;
    }
    out.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
    out
}

impl Plane {
    fn curve_y(&self, f: &crate::plot::Func, x: f64) -> f64 {
        f.curves
            .first()
            .map_or(f64::NAN, |c| c.eval(&f.env(&self.param_values(), x)))
    }

    /// Toutes les intersections de deux objets, dans un ordre stable.
    pub fn intersections(&self, a: &Val, b: &Val) -> Vec<P> {
        match (a, b) {
            (Val::Circle { c: c1, r: r1 }, Val::Circle { c: c2, r: r2 }) => {
                circle_circle(*c1, *r1, *c2, *r2)
            }
            (Val::Curve(f), Val::Circle { c, r }) | (Val::Circle { c, r }, Val::Curve(f)) => {
                // Le cercle parcouru par son angle : f(x(θ)) − y(θ) s'annule aux croisements.
                let at = |t: f64| add(*c, [r * t.cos(), r * t.sin()]);
                let mut ts = roots_in(
                    |t| {
                        let q = at(t);
                        self.curve_y(f, q[0]) - q[1]
                    },
                    0.,
                    std::f64::consts::TAU,
                    720,
                );
                if ts.len() > 1 && (ts[ts.len() - 1] - ts[0] - std::f64::consts::TAU).abs() < 1e-6 {
                    ts.pop();
                }
                ts.into_iter().map(at).collect()
            }
            (Val::Circle { c, r }, l) | (l, Val::Circle { c, r }) if !segments_of(l).is_empty() => {
                segments_of(l)
                    .into_iter()
                    .flat_map(|s| line_circle(s, *c, *r))
                    .collect()
            }
            (Val::Curve(f), Val::Curve(g)) => roots(|x| self.curve_y(f, x) - self.curve_y(g, x))
                .into_iter()
                .map(|x| [x, self.curve_y(f, x)])
                .collect(),
            (Val::Curve(f), l) | (l, Val::Curve(f)) => {
                let mut out = vec![];
                for (p, d, kind) in segments_of(l) {
                    if d[0].abs() < 1e-12 {
                        let y = self.curve_y(f, p[0]);
                        if d[1].abs() > 1e-12 && y.is_finite() && in_range(kind, (y - p[1]) / d[1])
                        {
                            out.push([p[0], y]);
                        }
                        continue;
                    }
                    let slope = d[1] / d[0];
                    out.extend(
                        roots(|x| self.curve_y(f, x) - (p[1] + (x - p[0]) * slope))
                            .into_iter()
                            .filter(|&x| in_range(kind, (x - p[0]) / d[0]))
                            .map(|x| [x, self.curve_y(f, x)]),
                    );
                }
                out
            }
            _ => {
                let mut out = vec![];
                for s in segments_of(a) {
                    for t in segments_of(b) {
                        out.extend(line_line(s, t));
                    }
                }
                out
            }
        }
        .into_iter()
        .filter(|&p| finite(p))
        .collect()
    }

    // ───────────── Évaluation ─────────────

    pub fn param_values(&self) -> BTreeMap<String, f64> {
        let mut v = self.params.clone();
        for name in self.param_names() {
            v.entry(name.clone())
                .or_insert_with(|| crate::plot::default_param(&name));
        }
        v
    }

    fn amount(&self, a: &Amount) -> f64 {
        match a {
            Amount::Value(v) => *v,
            Amount::Param(p) => self
                .params
                .get(p)
                .copied()
                .unwrap_or_else(|| crate::plot::default_param(p)),
        }
    }

    /// Lettres réglables par un curseur : celles des courbes, puis celles des transformations.
    pub fn param_names(&self) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        let mut push = |s: &str| {
            if !out.iter().any(|o| o == s) && out.len() < 8 {
                out.push(s.to_string());
            }
        };
        for it in &self.items {
            match &it.def {
                Def::Curve { f } => {
                    if let Some(func) = crate::plot::read(f) {
                        func.params.iter().for_each(|p| push(p));
                    }
                }
                Def::Equation { f } => {
                    if let Some(eq) = crate::plot::read_implicit(f) {
                        eq.params.iter().for_each(|p| push(p));
                    }
                }
                Def::CircleR {
                    r: Amount::Param(p),
                    ..
                }
                | Def::Image {
                    tr:
                        Transform::Rotate {
                            by: Amount::Param(p),
                            ..
                        }
                        | Transform::Dilate {
                            by: Amount::Param(p),
                            ..
                        },
                    ..
                } => push(p),
                _ => {}
            }
        }
        out
    }

    fn transform(&self, tr: &Transform, vals: &[Val]) -> Option<Affine> {
        let pt = |i: usize| vals.get(i).and_then(Val::point);
        Some(match tr {
            Transform::Reflect { axis } => {
                let Some(Val::Line { p, d, .. }) = vals.get(*axis) else {
                    return None;
                };
                let u = norm(*d);
                let m = [
                    [u[0] * u[0] - u[1] * u[1], 2. * u[0] * u[1]],
                    [2. * u[0] * u[1], u[1] * u[1] - u[0] * u[0]],
                ];
                Affine::around(*p, m, 1.)
            }
            Transform::Center { c } => Affine::around(pt(*c)?, [[-1., 0.], [0., -1.]], 1.),
            Transform::Translate { a, b } => Affine {
                m: [[1., 0.], [0., 1.]],
                o: sub(pt(*b)?, pt(*a)?),
                k: 1.,
            },
            Transform::Rotate { c, by } => {
                let (s, co) = self.amount(by).to_radians().sin_cos();
                Affine::around(pt(*c)?, [[co, -s], [s, co]], 1.)
            }
            Transform::Dilate { c, by } => {
                let k = self.amount(by);
                Affine::around(pt(*c)?, [[k, 0.], [0., k]], k.abs())
            }
        })
    }

    fn eval(&self, def: &Def, vals: &[Val]) -> Val {
        let get = |i: usize| vals.get(i).unwrap_or(&Val::None);
        let pt = |i: usize| get(i).point();
        let two = |a: usize, b: usize| Some((pt(a)?, pt(b)?));
        let line = |a: usize, b: usize, kind| match two(a, b) {
            Some((p, q)) if len(sub(q, p)) > 1e-9 => Val::Line {
                p,
                d: sub(q, p),
                kind,
            },
            _ => Val::None,
        };
        let v = match def {
            Def::Free { p } => Val::Point(*p),
            Def::On { of, t } => match get(*of) {
                Val::Line { p, d, kind } => {
                    let t = match kind {
                        Lk::Segment => t.clamp(0., 1.),
                        Lk::Ray => t.max(0.),
                        Lk::Line => *t,
                    };
                    Val::Point(add(*p, mul(*d, t)))
                }
                Val::Circle { c, r } => Val::Point(add(*c, [r * t.cos(), r * t.sin()])),
                Val::Curve(f) => Val::Point([*t, self.curve_y(f, *t)]),
                Val::Polygon(pts) => Val::Point(on_polygon(pts, *t)),
                _ => Val::None,
            },
            Def::Inter { a, b, n } => self
                .intersections(get(*a), get(*b))
                .get(*n as usize)
                .map_or(Val::None, |p| Val::Point(*p)),
            Def::Mid { a, b } => two(*a, *b).map_or(Val::None, |(p, q)| Val::Point(mid(p, q))),
            Def::Segment { a, b } => line(*a, *b, Lk::Segment),
            Def::Line { a, b } => line(*a, *b, Lk::Line),
            Def::Ray { a, b } => line(*a, *b, Lk::Ray),
            Def::Perp { p, l } | Def::Parallel { p, l } => match (pt(*p), get(*l)) {
                (Some(q), Val::Line { d, .. }) => Val::Line {
                    p: q,
                    d: if matches!(def, Def::Perp { .. }) {
                        perp(*d)
                    } else {
                        *d
                    },
                    kind: Lk::Line,
                },
                _ => Val::None,
            },
            Def::Bisector { a, b } => match two(*a, *b) {
                Some((p, q)) if len(sub(q, p)) > 1e-9 => Val::Line {
                    p: mid(p, q),
                    d: perp(sub(q, p)),
                    kind: Lk::Line,
                },
                _ => Val::None,
            },
            Def::AngleBisector { a, v, b } => match (pt(*a), pt(*v), pt(*b)) {
                (Some(a), Some(v), Some(b)) if len(sub(a, v)) > 1e-9 && len(sub(b, v)) > 1e-9 => {
                    let (u, w) = (norm(sub(a, v)), norm(sub(b, v)));
                    let d = add(u, w);
                    Val::Line {
                        p: v,
                        d: if len(d) < 1e-9 { perp(u) } else { d },
                        kind: Lk::Line,
                    }
                }
                _ => Val::None,
            },
            Def::Circle { c, p } => match two(*c, *p) {
                Some((c, p)) if len(sub(p, c)) > 1e-9 => Val::Circle {
                    c,
                    r: len(sub(p, c)),
                },
                _ => Val::None,
            },
            Def::CircleR { c, r } => {
                let r = self.amount(r);
                match pt(*c) {
                    Some(c) if r > 1e-9 && r.is_finite() => Val::Circle { c, r },
                    _ => Val::None,
                }
            }
            Def::Polygon { v } => {
                let pts: Option<Vec<P>> = v.iter().map(|&i| pt(i)).collect();
                pts.map_or(Val::None, Val::Polygon)
            }
            Def::Length { a, b } => match two(*a, *b) {
                Some((p, q)) => Val::Measure {
                    at: mid(p, q),
                    normal: norm(perp(sub(q, p))),
                    text: fmt(len(sub(q, p))),
                },
                None => Val::None,
            },
            Def::Angle { a, v, b } => match (pt(*a), pt(*v), pt(*b)) {
                (Some(a), Some(v), Some(b)) if len(sub(a, v)) > 1e-9 && len(sub(b, v)) > 1e-9 => {
                    let c = dot(norm(sub(a, v)), norm(sub(b, v))).clamp(-1., 1.);
                    Val::Angle {
                        v,
                        a,
                        b,
                        deg: c.acos().to_degrees(),
                    }
                }
                _ => Val::None,
            },
            Def::Area { of } => match get(*of) {
                Val::Polygon(pts) => {
                    let n = pts.len();
                    let area = (0..n)
                        .map(|i| cross(pts[i], pts[(i + 1) % n]))
                        .sum::<f64>()
                        .abs()
                        / 2.;
                    let c = mul(pts.iter().fold([0., 0.], |s, p| add(s, *p)), 1. / n as f64);
                    Val::Measure {
                        at: c,
                        normal: [0., 0.],
                        text: format!("Aire = {}", fmt(area)),
                    }
                }
                Val::Circle { c, r } => Val::Measure {
                    at: *c,
                    normal: [0., 0.],
                    text: format!("Aire = {}", fmt(std::f64::consts::PI * r * r)),
                },
                _ => Val::None,
            },
            Def::Curve { f } => crate::plot::read(f).map_or(Val::None, |f| Val::Curve(f.into())),
            Def::Equation { f } => crate::plot::read_implicit(f)
                .and_then(|eq| self.conic(&eq))
                .unwrap_or(Val::None),
            Def::Image { of, tr } => {
                let Some(t) = self.transform(tr, vals) else {
                    return Val::None;
                };
                match get(*of) {
                    Val::Point(p) => Val::Point(t.apply(*p)),
                    Val::Line { p, d, kind } => {
                        let q = t.apply(*p);
                        Val::Line {
                            p: q,
                            d: sub(t.apply(add(*p, *d)), q),
                            kind: *kind,
                        }
                    }
                    Val::Circle { c, r } => Val::Circle {
                        c: t.apply(*c),
                        r: r * t.k,
                    },
                    Val::Polygon(pts) => Val::Polygon(pts.iter().map(|&p| t.apply(p)).collect()),
                    _ => Val::None,
                }
            }
        };
        let ok = match &v {
            Val::Point(p) => finite(*p),
            Val::Line { p, d, .. } => finite(*p) && finite(*d) && len(*d) > 1e-12,
            Val::Circle { c, r } => finite(*c) && r.is_finite() && *r > 1e-9 && *r < 1e6,
            Val::Polygon(pts) => pts.iter().all(|&p| finite(p)),
            _ => true,
        };
        if ok {
            v
        } else {
            Val::None
        }
    }

    /// Calcule toute la figure, dans l'ordre de construction.
    pub fn solve(&self) -> Vec<Val> {
        let mut vals: Vec<Val> = Vec::with_capacity(self.items.len());
        for it in &self.items {
            let v = self.eval(&it.def, &vals);
            vals.push(v);
        }
        vals
    }

    // ───────────── Construction ─────────────

    /// L'objet construit est-il un point ?
    pub fn yields_point(&self, def: &Def) -> bool {
        match def {
            Def::Image { of, .. } => self
                .items
                .get(*of)
                .is_some_and(|it| self.yields_point(&it.def)),
            d => d.is_point(),
        }
    }

    /// Nom libre suivant : A…Z puis A₁…Z₁ pour les points, d₁, c₁… pour les autres objets.
    pub fn next_name(&self, def: &Def) -> String {
        let sub = |n: usize| -> String {
            n.to_string()
                .chars()
                .map(|c| char::from_u32(0x2080 + c.to_digit(10).unwrap_or(0)).unwrap_or(c))
                .collect()
        };
        let taken = |s: &str| self.items.iter().any(|it| it.name == s);
        // L'image d'un point A s'appelle A′, comme au tableau.
        if let Def::Image { of, .. } = def {
            if let Some(src) = self.items.get(*of).filter(|it| self.yields_point(&it.def)) {
                let name = format!("{}′", src.name);
                if !taken(&name) && name.chars().count() <= 6 {
                    return name;
                }
            }
        }
        if self.yields_point(def) {
            for round in 0.. {
                for l in b'A'..=b'Z' {
                    let name = format!(
                        "{}{}",
                        l as char,
                        if round == 0 {
                            String::new()
                        } else {
                            sub(round)
                        }
                    );
                    if !taken(&name) {
                        return name;
                    }
                }
            }
        }
        let prefix = match def {
            Def::Curve { f } => {
                for n in ["f", "g", "h", "k", "p", "q"] {
                    if !taken(n) && !f.trim_start().starts_with(&format!("{n}(")) {
                        return n.into();
                    }
                }
                "f"
            }
            Def::Segment { .. }
            | Def::Line { .. }
            | Def::Ray { .. }
            | Def::Perp { .. }
            | Def::Parallel { .. }
            | Def::Bisector { .. }
            | Def::AngleBisector { .. } => "d",
            Def::Circle { .. } | Def::CircleR { .. } => "c",
            Def::Equation { f } => match crate::plot::read_implicit(f).and_then(|e| self.conic(&e))
            {
                Some(Val::Circle { .. }) => "c",
                _ => "d",
            },
            Def::Polygon { .. } => "poly",
            Def::Angle { .. } => "α",
            _ => "m",
        };
        (1..)
            .map(|n| format!("{prefix}{}", sub(n)))
            .find(|s| !taken(s))
            .unwrap_or_default()
    }

    /// Ajoute un objet, sauf s'il existe déjà : renvoie son indice.
    pub fn add(&mut self, def: Def) -> Option<usize> {
        if let Some(i) = self.items.iter().position(|it| it.def == def) {
            return Some(i);
        }
        if self.items.len() >= MAX_ITEMS
            || !def.ok()
            || def.parents().iter().any(|&p| p >= self.items.len())
        {
            return None;
        }
        if matches!(def, Def::Curve { .. })
            && self
                .items
                .iter()
                .filter(|it| matches!(it.def, Def::Curve { .. }))
                .count()
                >= MAX_CURVES
        {
            return None;
        }
        let name = self.next_name(&def);
        self.items.push(Item {
            def,
            name,
            hidden: false,
            color: None,
        });
        Some(self.items.len() - 1)
    }

    /// L'objet `i` et tout ce qui en dépend, dans l'ordre.
    pub fn dependents(&self, i: usize) -> Vec<usize> {
        let mut gone = vec![false; self.items.len()];
        if i >= gone.len() {
            return vec![];
        }
        gone[i] = true;
        for j in i + 1..self.items.len() {
            if self.items[j].def.parents().iter().any(|&p| gone[p]) {
                gone[j] = true;
            }
        }
        (0..gone.len()).filter(|&j| gone[j]).collect()
    }

    /// Supprime l'objet `i` et ses descendants.
    pub fn remove(&mut self, i: usize) {
        let gone = self.dependents(i);
        if gone.is_empty() {
            return;
        }
        let mut map = vec![usize::MAX; self.items.len()];
        let mut next = 0;
        for (j, slot) in map.iter_mut().enumerate() {
            if !gone.contains(&j) {
                *slot = next;
                next += 1;
            }
        }
        let mut k = 0;
        self.items.retain(|_| {
            k += 1;
            !gone.contains(&(k - 1))
        });
        for it in &mut self.items {
            it.def.remap(&|p| map[p]);
        }
        let names = self.param_names();
        self.params.retain(|k, _| names.contains(k));
    }

    /// Paramètre d'un point posé sur un objet, au plus près de `q`.
    pub fn project(&self, v: &Val, q: P) -> Option<f64> {
        match v {
            Val::Line { p, d, kind } => {
                let t = dot(sub(q, *p), *d) / dot(*d, *d);
                Some(match kind {
                    Lk::Segment => t.clamp(0., 1.),
                    Lk::Ray => t.max(0.),
                    Lk::Line => t,
                })
            }
            Val::Circle { c, .. } => {
                let w = sub(q, *c);
                Some(w[1].atan2(w[0]))
            }
            Val::Curve(_) => Some(q[0]),
            Val::Polygon(pts) => {
                let n = pts.len();
                (0..n)
                    .map(|k| {
                        let (a, b) = (pts[k], pts[(k + 1) % n]);
                        let ab = sub(b, a);
                        let u = (dot(sub(q, a), ab) / dot(ab, ab).max(1e-18)).clamp(0., 1.);
                        (k as f64 + u, len(sub(q, add(a, mul(ab, u)))))
                    })
                    .min_by(|x, y| x.1.total_cmp(&y.1))
                    .map(|(t, _)| t)
            }
            _ => None,
        }
    }

    /// Distance de la souris au tracé d'un objet (au bord pour un polygone), en pixels.
    pub fn edge_distance(&self, v: &Val, pos: Pos2) -> f32 {
        self.outline(v)
            .iter()
            .map(|path| polyline_distance(path, pos))
            .fold(f32::INFINITY, f32::min)
    }

    /// Droite ou cercle d'une équation en x et y. Les coefficients de
    /// a x² + b xy + c y² + d x + e y + f sont lus en quelques points, puis vérifiés ailleurs :
    /// une équation qui n'est pas du second degré est refusée.
    pub fn conic(&self, eq: &crate::plot::Implicit) -> Option<Val> {
        let values = self.param_values();
        let g = |x: f64, y: f64| eq.eval(&values, x, y);
        let f = g(0., 0.);
        let (xp, xm, yp, ym) = (g(1., 0.), g(-1., 0.), g(0., 1.), g(0., -1.));
        let (d, a) = ((xp - xm) / 2., (xp + xm) / 2. - f);
        let (e, c) = ((yp - ym) / 2., (yp + ym) / 2. - f);
        let b = g(1., 1.) - a - c - d - e - f;
        let q = |x: f64, y: f64| a * x * x + b * x * y + c * y * y + d * x + e * y + f;
        let scale = [a, b, c, d, e, f].iter().fold(0f64, |m, v| m.max(v.abs()));
        if !scale.is_finite() || scale < 1e-12 {
            return None;
        }
        let fits = [[2., -3.], [-1.5, 2.5], [3., 1.7], [0.3, -2.2], [-2.6, -0.9]]
            .iter()
            .all(|&[x, y]| (g(x, y) - q(x, y)).abs() <= 1e-7 * scale.max(g(x, y).abs()));
        if !fits {
            return None;
        }
        let tiny = |v: f64| v.abs() <= 1e-9 * scale;
        if tiny(a) && tiny(b) && tiny(c) {
            if tiny(d) && tiny(e) {
                return None;
            }
            let p = if e.abs() > d.abs() {
                [0., -f / e]
            } else {
                [-f / d, 0.]
            };
            let mut dir = norm([-e, d]);
            if dir[0] < -1e-12 || dir[0].abs() <= 1e-12 && dir[1] < 0. {
                dir = mul(dir, -1.);
            }
            return Some(Val::Line {
                p,
                d: dir,
                kind: Lk::Line,
            });
        }
        if tiny(b) && (a - c).abs() <= 1e-9 * scale {
            let center = [-d / (2. * a), -e / (2. * a)];
            let r2 = dot(center, center) - f / a;
            return (r2 > 1e-12).then(|| Val::Circle {
                c: center,
                r: r2.sqrt(),
            });
        }
        None
    }

    /// Déplace un point libre ou un point sur objet vers `q`.
    pub fn drag_to(&mut self, i: usize, q: P, vals: &[Val]) {
        let Some(it) = self.items.get(i) else { return };
        let t = match &it.def {
            Def::On { of, .. } => vals.get(*of).and_then(|v| self.project(v, q)),
            _ => None,
        };
        match &mut self.items[i].def {
            Def::Free { p } => *p = [q[0].clamp(-1000., 1000.), q[1].clamp(-1000., 1000.)],
            Def::On { t: old, .. } => {
                if let Some(t) = t.filter(|t| t.is_finite() && t.abs() <= 1e6) {
                    *old = t;
                }
            }
            _ => {}
        }
    }

    fn upgrade(&mut self, points: &[[f32; 2]], objects: &[(Relation, usize, usize)], expr: &str) {
        for &[x, y] in points {
            self.add(Def::Free {
                p: [x as f64, y as f64],
            });
        }
        for &(rel, a, b) in objects {
            self.add(match rel {
                Relation::Segment => Def::Segment { a, b },
                Relation::Line => Def::Line { a, b },
                Relation::Circle => Def::Circle { c: a, p: b },
                Relation::Midpoint => Def::Mid { a, b },
                Relation::Bisector => Def::Bisector { a, b },
            });
        }
        if !expr.trim().is_empty() {
            self.add(Def::Curve { f: expr.into() });
        }
    }

    /// Une figure décrite par l'IA : des points, une fonction, puis des constructions dont
    /// les indices désignent les points puis les constructions précédentes.
    pub fn from_parts(
        points: &[[f32; 2]],
        fonction: &str,
        constructions: &[(String, Vec<usize>)],
    ) -> Result<Plane, String> {
        let mut g = Plane::default();
        for &[x, y] in points {
            g.items.push(Item {
                name: g.next_name(&Def::Free { p: [0., 0.] }),
                def: Def::Free {
                    p: [x as f64, y as f64],
                },
                hidden: false,
                color: None,
            });
        }
        for (kind, args) in constructions {
            let a = |i: usize| args.get(i).copied();
            let need = |n: usize| -> Result<(), String> {
                if args.len() == n {
                    Ok(())
                } else {
                    Err(format!("« {kind} » attend {n} indices."))
                }
            };
            let def = match kind.as_str() {
                "segment" | "droite" | "demi-droite" | "milieu" | "mediatrice" | "cercle"
                | "longueur" | "perpendiculaire" | "parallele" | "symetrie-axiale"
                | "symetrie-centrale" => {
                    need(2)?;
                    let (x, y) = (a(0).unwrap(), a(1).unwrap());
                    match kind.as_str() {
                        "segment" => Def::Segment { a: x, b: y },
                        "droite" => Def::Line { a: x, b: y },
                        "demi-droite" => Def::Ray { a: x, b: y },
                        "milieu" => Def::Mid { a: x, b: y },
                        "mediatrice" => Def::Bisector { a: x, b: y },
                        "cercle" => Def::Circle { c: x, p: y },
                        "longueur" => Def::Length { a: x, b: y },
                        "perpendiculaire" => Def::Perp { p: x, l: y },
                        "parallele" => Def::Parallel { p: x, l: y },
                        "symetrie-axiale" => Def::Image {
                            of: x,
                            tr: Transform::Reflect { axis: y },
                        },
                        _ => Def::Image {
                            of: x,
                            tr: Transform::Center { c: y },
                        },
                    }
                }
                "intersection" => {
                    if !(2..=3).contains(&args.len()) {
                        return Err("« intersection » attend 2 indices.".into());
                    }
                    Def::Inter {
                        a: args[0],
                        b: args[1],
                        n: a(2).unwrap_or(0).min(15) as u8,
                    }
                }
                "bissectrice" | "angle" => {
                    need(3)?;
                    let (x, v, y) = (args[0], args[1], args[2]);
                    if kind == "angle" {
                        Def::Angle { a: x, v, b: y }
                    } else {
                        Def::AngleBisector { a: x, v, b: y }
                    }
                }
                "translation" => {
                    need(3)?;
                    Def::Image {
                        of: args[0],
                        tr: Transform::Translate {
                            a: args[1],
                            b: args[2],
                        },
                    }
                }
                "polygone" => Def::Polygon { v: args.clone() },
                "aire" => {
                    need(1)?;
                    Def::Area { of: args[0] }
                }
                other => return Err(format!("Construction inconnue : {other}.")),
            };
            if !def.ok() || def.parents().iter().any(|&p| p >= g.items.len()) {
                return Err(format!("Indices invalides pour « {kind} »."));
            }
            g.items.push(Item {
                name: g.next_name(&def),
                def,
                hidden: false,
                color: None,
            });
        }
        if !fonction.trim().is_empty() {
            g.add(Def::Curve { f: fonction.into() })
                .ok_or("Fonction non reconnue.")?;
        }
        if g.valid() {
            Ok(g)
        } else {
            Err("Figure trop complexe.".into())
        }
    }

    pub fn example() -> Self {
        let mut g = Self::default();
        let a = g.add(Def::Free { p: [-4., -2.] }).unwrap();
        let b = g.add(Def::Free { p: [3., -2.] }).unwrap();
        let c = g.add(Def::Free { p: [1., 3.] }).unwrap();
        g.add(Def::Polygon { v: vec![a, b, c] });
        g.add(Def::Mid { a, b });
        g
    }

    pub fn valid(&self) -> bool {
        self.items.len() <= MAX_ITEMS
            && self.items.iter().enumerate().all(|(i, it)| {
                it.def.ok()
                    && it.def.parents().iter().all(|&p| p < i)
                    && it.name.chars().count() <= 24
            })
            && self
                .items
                .iter()
                .filter(|it| matches!(it.def, Def::Curve { .. }))
                .count()
                <= MAX_CURVES
            && self
                .center
                .iter()
                .all(|x| x.is_finite() && x.abs() <= 1000.)
            && (0.25..=4.).contains(&self.scale)
            && self.params.len() <= 32
            && self
                .params
                .values()
                .all(|v| v.is_finite() && v.abs() <= 1e6)
    }

    pub fn key(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        "geometry".hash(&mut h);
        serde_json::to_vec(self).unwrap_or_default().hash(&mut h);
        h.finish()
    }

    // ───────────── Écran ─────────────

    fn px(&self) -> f32 {
        UNIT * self.scale
    }
    pub fn map(&self, [x, y]: P) -> Pos2 {
        (SIZE * 0.5).to_pos2()
            + vec2(x as f32 - self.center[0], self.center[1] - y as f32) * self.px()
    }
    pub fn unmap(&self, pos: Pos2, snap: bool) -> P {
        let d = (pos - (SIZE * 0.5).to_pos2()) / self.px();
        let round = |x: f32| if snap { (x * 2.).round() / 2. } else { x };
        [
            round(self.center[0] + d.x) as f64,
            round(self.center[1] - d.y) as f64,
        ]
    }

    /// Zoom de facteur `k` autour d'un point de l'écran, qui reste sous la souris.
    pub fn zoom_at(&mut self, pos: Pos2, k: f32) {
        let before = self.unmap(pos, false);
        self.scale = (self.scale * k).clamp(0.25, 4.);
        let after = self.unmap(pos, false);
        self.center[0] = (self.center[0] + (before[0] - after[0]) as f32).clamp(-900., 900.);
        self.center[1] = (self.center[1] + (before[1] - after[1]) as f32).clamp(-900., 900.);
    }

    fn screen_line(&self, p: P, d: P, kind: Lk) -> Option<(Pos2, Pos2)> {
        let s = self.map(p);
        let e = self.map(add(p, d));
        let dir = (e - s).normalized();
        if !dir.is_finite() || dir.length() < 0.5 {
            return None;
        }
        Some(match kind {
            Lk::Segment => (s, e),
            Lk::Ray => (s, s + dir * 3000.),
            Lk::Line => {
                let c = Rect::from_min_size(Pos2::ZERO, SIZE).center();
                let anchor = s + dir * dir.dot(c - s);
                (anchor - dir * 1500., anchor + dir * 1500.)
            }
        })
    }

    fn curve_paths(&self, f: &crate::plot::Func) -> Vec<Vec<Pos2>> {
        let mut out = vec![];
        let Some(curve) = f.curves.first() else {
            return out;
        };
        let mut env = f.env(&self.param_values(), 0.);
        let mut line: Vec<Pos2> = vec![];
        for i in 0..=(SIZE.x as i32) {
            let x = self.unmap(pos2(i as f32, 0.), false)[0];
            env.insert(f.var.clone(), x);
            let p = self.map([x, curve.eval(&env)]);
            let valid = p.is_finite() && (-SIZE.y..=2. * SIZE.y).contains(&p.y);
            if !valid || line.last().is_some_and(|q| (q.y - p.y).abs() > SIZE.y) {
                if line.len() > 1 {
                    out.push(std::mem::take(&mut line));
                }
                line.clear();
            }
            if valid {
                line.push(p);
            }
        }
        if line.len() > 1 {
            out.push(line);
        }
        out
    }

    /// Les traits d'un objet à l'écran (pour le tracé, la souris et le surlignage).
    pub fn outline(&self, v: &Val) -> Vec<Vec<Pos2>> {
        match v {
            Val::Point(p) => vec![vec![self.map(*p)]],
            Val::Line { p, d, kind } => self
                .screen_line(*p, *d, *kind)
                .map(|(a, b)| vec![vec![a, b]])
                .unwrap_or_default(),
            Val::Circle { c, r } => {
                let c = self.map(*c);
                let r = *r as f32 * self.px();
                let n = (r * 0.6).clamp(48., 256.) as usize;
                vec![(0..=n)
                    .map(|i| {
                        let a = i as f32 / n as f32 * std::f32::consts::TAU;
                        c + vec2(a.cos(), a.sin()) * r
                    })
                    .collect()]
            }
            Val::Polygon(pts) => {
                let mut v: Vec<Pos2> = pts.iter().map(|&p| self.map(p)).collect();
                v.push(v[0]);
                vec![v]
            }
            Val::Curve(f) => self.curve_paths(f),
            _ => vec![],
        }
    }

    /// Objets sous la souris, du plus proche au plus lointain (les points d'abord).
    pub fn hits(&self, vals: &[Val], pos: Pos2, radius: f32) -> Vec<usize> {
        let mut found: Vec<(usize, f32, bool)> = vec![];
        for (i, v) in vals.iter().enumerate() {
            if self.items[i].hidden {
                continue;
            }
            let is_point = matches!(v, Val::Point(_));
            let tol = if is_point { radius + 4. } else { radius };
            let d = match v {
                Val::Polygon(pts)
                    if inside(&pts.iter().map(|&p| self.map(p)).collect::<Vec<_>>(), pos) =>
                {
                    radius * 0.9
                }
                _ => self
                    .outline(v)
                    .iter()
                    .map(|path| polyline_distance(path, pos))
                    .fold(f32::INFINITY, f32::min),
            };
            if d <= tol {
                found.push((i, d, is_point));
            }
        }
        found.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.total_cmp(&b.1)));
        found.into_iter().map(|f| f.0).collect()
    }

    // ───────────── Tracé ─────────────

    fn grid_marks(&self, out: &mut Vec<Mark>) {
        use Mark::*;
        let orig = self.map([0., 0.]);
        let [left, top] = self.unmap(Pos2::ZERO, false);
        let [right, bottom] = self.unmap(SIZE.to_pos2(), false);
        // Un repère tous les 40 pixels au moins : les nombres ne se chevauchent jamais.
        for x in repere::ticks_n(left, right, SIZE.x as f64 / 40.) {
            let u = self.map([x, 0.]).x;
            if self.grid {
                out.push(Path(vec![pos2(u, 0.), pos2(u, SIZE.y)], repere::GRID, 1.));
            }
            if u > 12. && u < SIZE.x - 23. && orig.y >= 0. && orig.y < SIZE.y - 16. {
                out.push(Text(
                    pos2(u - if x == 0. { 10. } else { 0. }, orig.y + 14.),
                    fmt(x),
                    repere::LABEL,
                ));
            }
        }
        for y in repere::ticks_n(bottom, top, SIZE.y as f64 / 36.) {
            let v = self.map([0., y]).y;
            if self.grid {
                out.push(Path(vec![pos2(0., v), pos2(SIZE.x, v)], repere::GRID, 1.));
            }
            if v > 24. && v < SIZE.y - 10. && y != 0. && orig.x > 15. && orig.x <= SIZE.x {
                out.push(Text(pos2(orig.x - 14., v), fmt(y), repere::LABEL));
            }
        }
        if (0.0..SIZE.y).contains(&orig.y) {
            out.push(Path(
                vec![pos2(0., orig.y), pos2(SIZE.x, orig.y)],
                repere::AXIS,
                1.5,
            ));
            out.push(Text(
                pos2(SIZE.x - 12., orig.y - 12.),
                "x".into(),
                repere::AXIS,
            ));
        }
        if (0.0..SIZE.x).contains(&orig.x) {
            out.push(Path(
                vec![pos2(orig.x, 0.), pos2(orig.x, SIZE.y)],
                repere::AXIS,
                1.5,
            ));
            out.push(Text(pos2(orig.x + 12., 12.), "y".into(), repere::AXIS));
        }
    }

    /// Couleur d'un objet : la sienne, sinon celle de sa famille.
    pub fn color_of(&self, i: usize) -> u32 {
        let it = &self.items[i];
        if let Some(c) = it.color {
            return c;
        }
        match &it.def {
            Def::Free { .. } | Def::On { .. } => RED,
            Def::Segment { .. } | Def::Line { .. } | Def::Ray { .. } | Def::Polygon { .. } => BLUE,
            Def::Circle { .. } | Def::CircleR { .. } => TEAL,
            Def::Equation { f } => {
                match crate::plot::read_implicit(f).and_then(|e| self.conic(&e)) {
                    Some(Val::Circle { .. }) => TEAL,
                    _ => BLUE,
                }
            }
            Def::Angle { .. } => ANGLE,
            Def::Length { .. } | Def::Area { .. } => INK,
            Def::Curve { .. } => {
                let k = self.items[..i]
                    .iter()
                    .filter(|it| matches!(it.def, Def::Curve { .. }))
                    .count();
                repere::CURVES[k % repere::CURVES.len()]
            }
            _ => PURPLE,
        }
    }

    /// Le tracé d'un seul objet (les points à part, dessinés en dernier).
    pub fn item_marks(&self, vals: &[Val], i: usize, out: &mut Vec<Mark>) {
        use Mark::*;
        let v = &vals[i];
        let hidden = self.items[i].hidden;
        let c = if hidden { HIDDEN } else { self.color_of(i) };
        let path = |pts: Vec<Pos2>, w: f32| {
            if hidden {
                Dashed(pts, c, 1.5)
            } else {
                Path(pts, c, w)
            }
        };
        match v {
            Val::Line { p, d, kind } => {
                let thin = !matches!(
                    self.items[i].def,
                    Def::Segment { .. } | Def::Line { .. } | Def::Ray { .. } | Def::Equation { .. }
                );
                for pts in self.outline(v) {
                    out.push(path(pts, if thin { 2. } else { 2.5 }));
                }
                if self.measures && *kind == Lk::Segment && !hidden {
                    if let (Some((a, b)), Def::Segment { .. }) =
                        (self.screen_line(*p, *d, *kind), &self.items[i].def)
                    {
                        let n = (b - a).normalized().rot90();
                        out.push(Text(a.lerp(b, 0.5) + n * 16., fmt(len(*d)), c));
                    }
                }
            }
            Val::Circle { c: o, r } => {
                if hidden {
                    for pts in self.outline(v) {
                        out.push(Dashed(pts, c, 1.5));
                    }
                } else {
                    let r_px = *r as f32 * self.px();
                    out.push(Dot(self.map(*o), r_px, c, false));
                    if self.measures {
                        out.push(Text(
                            self.map(*o) + vec2(0., -r_px - 14.),
                            format!("r = {}", fmt(*r)),
                            c,
                        ));
                    }
                }
            }
            Val::Polygon(pts) => {
                let screen: Vec<Pos2> = pts.iter().map(|&p| self.map(p)).collect();
                if !hidden {
                    out.push(Fill(screen.clone(), c, 0x22));
                }
                let mut closed = screen;
                closed.push(closed[0]);
                out.push(path(closed, 2.5));
            }
            Val::Curve(f) => {
                for pts in self.curve_paths(f) {
                    out.push(path(pts, 2.7));
                }
            }
            Val::Measure { at, normal, text } if !hidden => {
                let n = vec2(normal[0] as f32, -normal[1] as f32);
                out.push(Text(self.map(*at) + n * 18., text.clone(), c));
            }
            Val::Angle { v: o, a, b, deg } if !hidden => {
                let o = self.map(*o);
                let u = (self.map(*a) - o).normalized();
                let w = (self.map(*b) - o).normalized();
                if (deg - 90.).abs() < 0.05 {
                    let s = 13.;
                    out.push(Path(vec![o + u * s, o + (u + w) * s, o + w * s], c, 1.8));
                } else {
                    let (a0, mut a1) = (u.y.atan2(u.x), w.y.atan2(w.x));
                    let mut sweep = a1 - a0;
                    while sweep > std::f32::consts::PI {
                        sweep -= std::f32::consts::TAU;
                    }
                    while sweep < -std::f32::consts::PI {
                        sweep += std::f32::consts::TAU;
                    }
                    a1 = a0 + sweep;
                    let r = 18.;
                    let arc = (0..=24)
                        .map(|k| {
                            let t = a0 + (a1 - a0) * k as f32 / 24.;
                            o + vec2(t.cos(), t.sin()) * r
                        })
                        .collect();
                    out.push(Path(arc, c, 1.8));
                }
                let bis = (u + w).normalized();
                let bis = if bis.is_finite() && bis.length() > 0.5 {
                    bis
                } else {
                    u.rot90()
                };
                // Le texte au-delà de l'arc, à distance de sa demi-largeur : il ne le couvre pas.
                let text = format!("{}°", fmt(*deg));
                let half = text.chars().count() as f32 * 4.3 + 3.;
                let reach = 28. + half * bis.x.abs() + 9. * bis.y.abs();
                out.push(Text(o + bis * reach, text, c));
            }
            _ => {}
        }
    }

    fn point_marks(&self, vals: &[Val], i: usize, out: &mut Vec<Mark>) {
        let Val::Point(p) = vals[i] else { return };
        let it = &self.items[i];
        let q = self.map(p);
        if it.hidden {
            out.push(Mark::Dot(q, 3.5, HIDDEN, false));
            return;
        }
        let c = self.color_of(i);
        out.push(Mark::Dot(
            q,
            if it.def.movable() { 5.5 } else { 4.5 },
            c,
            true,
        ));
        if self.labels {
            out.push(Mark::Text(q + vec2(11., -14.), it.name.clone(), INK));
        }
    }

    /// Tout le tracé : repère, objets, puis points et leurs noms au-dessus.
    pub fn marks_with(&self, vals: &[Val], show_hidden: bool) -> Vec<Mark> {
        let mut out = vec![];
        if !self.valid() {
            return out;
        }
        self.grid_marks(&mut out);
        let shown = |i: usize| show_hidden || !self.items[i].hidden;
        for i in (0..vals.len()).filter(|&i| shown(i)) {
            self.item_marks(vals, i, &mut out);
        }
        for i in (0..vals.len()).filter(|&i| shown(i)) {
            self.point_marks(vals, i, &mut out);
        }
        out
    }

    pub fn marks(&self) -> Vec<Mark> {
        self.marks_with(&self.solve(), false)
    }

    pub fn svg(&self, w: f32, h: f32) -> String {
        use Mark::*;
        let mut s = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 720 432"><rect width="720" height="432" fill="white"/>"#
        );
        let poly = |s: &mut String, pts: &[Pos2]| {
            for p in pts {
                let _ = write!(s, "{:.2},{:.2} ", p.x, p.y);
            }
        };
        for m in self.marks() {
            let dashed = matches!(m, Dashed(..));
            match m {
                Path(points, c, stroke) | Dashed(points, c, stroke) => {
                    let dash = if dashed {
                        r#" stroke-dasharray="6 5""#
                    } else {
                        ""
                    };
                    let _ = write!(
                        s,
                        r##"<polyline fill="none" stroke="#{c:06x}" stroke-width="{stroke}" stroke-linejoin="round"{dash} points=""##
                    );
                    poly(&mut s, &points);
                    s.push_str("\"/>");
                }
                Fill(points, c, alpha) => {
                    let _ = write!(
                        s,
                        r##"<polygon fill="#{c:06x}" fill-opacity="{:.3}" stroke="none" points=""##,
                        alpha as f32 / 255.
                    );
                    poly(&mut s, &points);
                    s.push_str("\"/>");
                }
                Dot(p, r, c, fill) => {
                    let bg = if fill {
                        format!("#{c:06x}")
                    } else {
                        "none".into()
                    };
                    let _ = write!(
                        s,
                        r##"<circle cx="{}" cy="{}" r="{r}" fill="{bg}" stroke="#{c:06x}" stroke-width="2"/>"##,
                        p.x, p.y
                    );
                }
                Text(p, t, c) => {
                    let t = t.replace('&', "&amp;").replace('<', "&lt;");
                    let _ = write!(
                        s,
                        r##"<text x="{}" y="{}" font-size="14" font-weight="600" font-family="Montserrat" paint-order="stroke" stroke="white" stroke-width="3" text-anchor="middle" fill="#{c:06x}">{t}</text>"##,
                        p.x,
                        p.y + 5.
                    );
                }
            }
        }
        s.push_str("</svg>");
        s
    }

    // ───────────── Passerelles vers les formules ─────────────

    /// Ce qu'on sait dire d'un objet : texte lisible et, si possible, formule LaTeX.
    pub fn describe(&self, vals: &[Val], i: usize) -> Option<(String, Option<String>)> {
        let it = self.items.get(i)?;
        let name = &it.name;
        let tex = |v: f64| fmt(v).replace(',', "{,}").replace('−', "-");
        let lin = |m: f64, p: f64| -> (String, String) {
            let mut text = String::from("y = ");
            let mut latex = String::from("y=");
            let m_part = if m.abs() < 1e-9 {
                None
            } else if (m - 1.).abs() < 1e-9 {
                Some(("x".to_string(), "x".to_string()))
            } else if (m + 1.).abs() < 1e-9 {
                Some(("−x".into(), "-x".into()))
            } else {
                Some((format!("{}x", fmt(m)), format!("{}x", tex(m))))
            };
            match m_part {
                Some((t, l)) => {
                    text += &t;
                    latex += &l;
                    if p.abs() >= 0.005 {
                        let sign = if p > 0. { " + " } else { " − " };
                        text += &format!("{sign}{}", fmt(p.abs()));
                        latex += &format!("{}{}", if p > 0. { "+" } else { "-" }, tex(p.abs()));
                    }
                }
                None => {
                    text += &fmt(p);
                    latex += &tex(p);
                }
            }
            (text, latex)
        };
        let shifted = |v: &str, c: f64| -> (String, String) {
            if c.abs() < 0.005 {
                (format!("{v}²"), format!("{v}^{{2}}"))
            } else {
                let sign = if c > 0. { "−" } else { "+" };
                (
                    format!("({v} {sign} {})²", fmt(c.abs())),
                    format!(
                        "\\left({v}{}{}\\right)^{{2}}",
                        if c > 0. { "-" } else { "+" },
                        tex(c.abs())
                    ),
                )
            }
        };
        Some(match vals.get(i)? {
            Val::Point(p) => (
                format!("{name}({} ; {})", fmt(p[0]), fmt(p[1])),
                Some(format!("{name}\\left({};{}\\right)", tex(p[0]), tex(p[1]))),
            ),
            Val::Line { p, d, kind } => {
                if *kind == Lk::Segment {
                    let pts: Vec<&str> = it
                        .def
                        .parents()
                        .iter()
                        .filter_map(|&j| self.items.get(j).map(|x| x.name.as_str()))
                        .collect();
                    let label = pts.concat();
                    return Some((
                        format!("{label} = {}", fmt(len(*d))),
                        Some(format!("{label}={}", tex(len(*d)))),
                    ));
                }
                if d[0].abs() < 1e-9 {
                    (
                        format!("{name} : x = {}", fmt(p[0])),
                        Some(format!("x={}", tex(p[0]))),
                    )
                } else {
                    let m = d[1] / d[0];
                    let (t, l) = lin(m, p[1] - m * p[0]);
                    (format!("{name} : {t}"), Some(l))
                }
            }
            Val::Circle { c, r } => {
                let (tx, lx) = shifted("x", c[0]);
                let (ty, ly) = shifted("y", c[1]);
                let r2 = r * r;
                (
                    format!("{name} : {tx} + {ty} = {}", fmt(r2)),
                    Some(format!("{lx}+{ly}={}", tex(r2))),
                )
            }
            Val::Curve(_) => {
                let Def::Curve { f } = &it.def else {
                    return None;
                };
                (f.clone(), Some(f.clone()))
            }
            Val::Polygon(pts) => {
                let n = pts.len();
                let per: f64 = (0..n).map(|k| len(sub(pts[(k + 1) % n], pts[k]))).sum();
                (format!("Périmètre = {}", fmt(per)), None)
            }
            Val::Measure { text, .. } => (text.clone(), None),
            Val::Angle { deg, .. } => {
                let p = it.def.parents();
                let n: Vec<&str> = p.iter().map(|&j| self.items[j].name.as_str()).collect();
                (
                    format!("angle {} = {}°", n.concat(), fmt(*deg)),
                    Some(format!(
                        "\\widehat{{{}}}={}^{{\\circ}}",
                        n.concat(),
                        tex(*deg)
                    )),
                )
            }
            Val::None => (format!("{name} : n'existe pas pour cette position"), None),
        })
    }
}

/// Point du bord d'un polygone : `t` = numéro du côté + avancée sur ce côté.
fn on_polygon(pts: &[P], t: f64) -> P {
    let n = pts.len();
    let t = t.rem_euclid(n as f64);
    let k = (t.floor() as usize).min(n - 1);
    let (a, b) = (pts[k], pts[(k + 1) % n]);
    add(a, mul(sub(b, a), t - k as f64))
}

fn polyline_distance(path: &[Pos2], q: Pos2) -> f32 {
    if path.len() == 1 {
        return path[0].distance(q);
    }
    path.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let ab = b - a;
            let t = ((q - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0., 1.);
            (a + ab * t).distance(q)
        })
        .fold(f32::INFINITY, f32::min)
}

fn inside(poly: &[Pos2], q: Pos2) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + n - 1) % n]);
        if (a.y > q.y) != (b.y > q.y) && q.x < (b.x - a.x) * (q.y - a.y) / (b.y - a.y) + a.x {
            c = !c;
        }
    }
    c
}

pub enum Mark {
    Path(Vec<Pos2>, u32, f32),
    Dashed(Vec<Pos2>, u32, f32),
    /// Surface : couleur et opacité (0–255).
    Fill(Vec<Pos2>, u32, u8),
    Dot(Pos2, f32, u32, bool),
    Text(Pos2, String, u32),
}

pub fn color(c: u32) -> egui::Color32 {
    crate::model::Rgba::hex(c).to_egui()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: P, b: P) -> bool {
        (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
    }

    #[test]
    fn old_files_open_and_keep_their_constructions() {
        let old = r#"{"points":[[-4,-2],[3,-2],[1,3]],"objects":[["Segment",0,1],["Midpoint",0,1],["Circle",0,2]],"expression":"x^2/5-3","params":{},"center":[0,0],"scale":1,"grid":true,"labels":true,"measures":true}"#;
        let g: Plane = serde_json::from_str(old).unwrap();
        assert!(g.valid());
        assert_eq!(g.items.len(), 7);
        assert_eq!(g.items[4].name, "D");
        let vals = g.solve();
        assert!(close(vals[4].point().unwrap(), [-0.5, -2.]));
        assert!(matches!(vals[6], Val::Curve(_)));
        let again: Plane = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(again, g);
        assert!(crate::art::rasterize_with_fonts(&g.svg(600., 360.), 800).is_some());
    }

    #[test]
    fn moving_a_point_moves_what_depends_on_it() {
        let mut g = Plane::default();
        let a = g.add(Def::Free { p: [0., 0.] }).unwrap();
        let b = g.add(Def::Free { p: [4., 0.] }).unwrap();
        let m = g.add(Def::Mid { a, b }).unwrap();
        let c = g.add(Def::Circle { c: m, p: b }).unwrap();
        assert_eq!(g.add(Def::Mid { a, b }), Some(m), "pas de doublon");
        let vals = g.solve();
        g.drag_to(b, [8., 0.], &vals);
        let vals = g.solve();
        assert!(close(vals[m].point().unwrap(), [4., 0.]));
        assert!(matches!(vals[c], Val::Circle { r, .. } if (r - 4.).abs() < 1e-9));
    }

    #[test]
    fn intersections_vanish_and_come_back() {
        let mut g = Plane::default();
        let a = g.add(Def::Free { p: [0., 0.] }).unwrap();
        let b = g.add(Def::Free { p: [4., 0.] }).unwrap();
        let c = g.add(Def::Free { p: [0., 2.] }).unwrap();
        let d = g.add(Def::Free { p: [4., 3.] }).unwrap();
        let l1 = g.add(Def::Line { a, b }).unwrap();
        let l2 = g.add(Def::Line { a: c, b: d }).unwrap();
        let x = g.add(Def::Inter { a: l1, b: l2, n: 0 }).unwrap();
        let s = g.add(Def::Segment { a: x, b: c }).unwrap();
        assert!(close(g.solve()[x].point().unwrap(), [-8., 0.]));
        // Parallèles : l'intersection et le segment disparaissent…
        let vals = g.solve();
        g.drag_to(d, [4., 2.], &vals);
        let vals = g.solve();
        assert!(matches!(vals[x], Val::None) && matches!(vals[s], Val::None));
        // … et reviennent.
        g.drag_to(d, [4., 1.], &vals);
        assert!(close(g.solve()[x].point().unwrap(), [8., 0.]));
    }

    #[test]
    fn circles_lines_and_curves_meet() {
        let mut g = Plane::default();
        let o = g.add(Def::Free { p: [0., 0.] }).unwrap();
        let r = g.add(Def::Free { p: [5., 0.] }).unwrap();
        let c = g.add(Def::Circle { c: o, p: r }).unwrap();
        let p = g.add(Def::Free { p: [-10., 3.] }).unwrap();
        let q = g.add(Def::Free { p: [10., 3.] }).unwrap();
        let l = g.add(Def::Line { a: p, b: q }).unwrap();
        let i0 = g.add(Def::Inter { a: l, b: c, n: 0 }).unwrap();
        let i1 = g.add(Def::Inter { a: l, b: c, n: 1 }).unwrap();
        let f = g.add(Def::Curve { f: "x^2".into() }).unwrap();
        let k = g.add(Def::Inter { a: f, b: l, n: 1 }).unwrap();
        let o2 = g.add(Def::Free { p: [6., 0.] }).unwrap();
        let c2 = g
            .add(Def::CircleR {
                c: o2,
                r: Amount::Value(5.),
            })
            .unwrap();
        let j = g.add(Def::Inter { a: c, b: c2, n: 0 }).unwrap();
        let vals = g.solve();
        assert!(close(vals[i0].point().unwrap(), [-4., 3.]));
        assert!(close(vals[i1].point().unwrap(), [4., 3.]));
        assert!(close(vals[k].point().unwrap(), [3f64.sqrt(), 3.]));
        assert!(
            close(vals[j].point().unwrap(), [3., 4.]) || close(vals[j].point().unwrap(), [3., -4.])
        );
    }

    #[test]
    fn perpendiculars_measures_and_transformations() {
        let mut g = Plane::default();
        let a = g.add(Def::Free { p: [0., 0.] }).unwrap();
        let b = g.add(Def::Free { p: [3., 0.] }).unwrap();
        let c = g.add(Def::Free { p: [0., 4.] }).unwrap();
        let ab = g.add(Def::Segment { a, b }).unwrap();
        let h = g.add(Def::Perp { p: c, l: ab }).unwrap();
        let foot = g.add(Def::Inter { a: h, b: ab, n: 0 }).unwrap();
        let tri = g.add(Def::Polygon { v: vec![a, b, c] }).unwrap();
        let area = g.add(Def::Area { of: tri }).unwrap();
        let ang = g.add(Def::Angle { a: b, v: a, b: c }).unwrap();
        let len_bc = g.add(Def::Length { a: b, b: c }).unwrap();
        let img = g
            .add(Def::Image {
                of: tri,
                tr: Transform::Reflect { axis: h },
            })
            .unwrap();
        let rot = g
            .add(Def::Image {
                of: b,
                tr: Transform::Rotate {
                    c: a,
                    by: Amount::Param("k".into()),
                },
            })
            .unwrap();
        g.params.insert("k".into(), 90.);
        let vals = g.solve();
        assert!(close(vals[foot].point().unwrap(), [0., 0.]));
        assert!(matches!(&vals[area], Val::Measure { text, .. } if text == "Aire = 6"));
        assert!(matches!(vals[ang], Val::Angle { deg, .. } if (deg - 90.).abs() < 1e-9));
        assert!(matches!(&vals[len_bc], Val::Measure { text, .. } if text == "5"));
        assert!(matches!(&vals[img], Val::Polygon(p) if close(p[1], [-3., 0.])));
        assert!(close(vals[rot].point().unwrap(), [0., 3.]));
        assert_eq!(g.param_names(), vec!["k"]);
        let (text, latex) = g.describe(&vals, h).unwrap();
        assert_eq!(text, format!("{} : x = 0", g.items[h].name));
        assert_eq!(latex.unwrap(), "x=0");
        // Supprimer A emporte tout ce qui en dépend, et renumérote le reste.
        let n = g.dependents(a).len();
        g.remove(a);
        assert_eq!(g.items.len(), 12 - n);
        assert!(g.valid());
    }

    #[test]
    fn mouse_finds_points_before_lines() {
        let mut g = Plane::default();
        let a = g.add(Def::Free { p: [0., 0.] }).unwrap();
        let b = g.add(Def::Free { p: [4., 0.] }).unwrap();
        let s = g.add(Def::Segment { a, b }).unwrap();
        let vals = g.solve();
        assert_eq!(g.hits(&vals, g.map([0., 0.]) + vec2(3., 3.), 8.)[0], a);
        assert_eq!(g.hits(&vals, g.map([2., 0.]) + vec2(0., 4.), 8.), vec![s]);
        assert!(g.hits(&vals, g.map([2., 3.]), 8.).is_empty());
        let mut z = g.clone();
        let before = z.unmap(pos2(100., 100.), false);
        z.zoom_at(pos2(100., 100.), 2.);
        let after = z.unmap(pos2(100., 100.), false);
        assert!(close(before, after));
    }

    #[test]
    fn ai_figures_are_checked() {
        let g = Plane::from_parts(
            &[[0., 0.], [4., 0.], [1., 3.]],
            "",
            &[
                ("polygone".into(), vec![0, 1, 2]),
                ("mediatrice".into(), vec![0, 1]),
                ("mediatrice".into(), vec![1, 2]),
                ("intersection".into(), vec![4, 5]),
                ("cercle".into(), vec![6, 0]),
            ],
        )
        .unwrap();
        let vals = g.solve();
        let o = vals[6].point().unwrap();
        assert!((len(sub(o, [0., 0.])) - len(sub(o, [1., 3.]))).abs() < 1e-9);
        assert!(Plane::from_parts(&[[0., 0.]], "", &[("segment".into(), vec![0, 3])]).is_err());
        assert!(Plane::from_parts(&[[0., 0.]], "", &[("pirate".into(), vec![0])]).is_err());
    }

    #[test]
    fn equations_become_lines_and_circles() {
        let mut g = Plane::default();
        let v = g.add(Def::Equation { f: "x=3".into() }).unwrap();
        let l = g.add(Def::Equation { f: "y=ax+1".into() }).unwrap();
        let c = g
            .add(Def::Equation {
                f: "(x-1)^2+(y+2)^2=9".into(),
            })
            .unwrap();
        let o = g
            .add(Def::Equation {
                f: "x^2+y^2=r".into(),
            })
            .unwrap();
        let k = g.add(Def::Inter { a: v, b: l, n: 0 }).unwrap();
        assert_eq!(g.items[v].name, "d₁");
        assert_eq!(g.items[c].name, "c₁");
        assert_eq!(g.param_names(), vec!["a", "r"]);
        g.params.insert("a".into(), 2.);
        g.params.insert("r".into(), 16.);
        let vals = g.solve();
        assert!(close(vals[k].point().unwrap(), [3., 7.]));
        assert!(
            matches!(vals[c], Val::Circle { c, r } if close(c, [1., -2.]) && (r - 3.).abs() < 1e-9)
        );
        assert!(matches!(vals[o], Val::Circle { r, .. } if (r - 4.).abs() < 1e-9));
        assert_eq!(g.describe(&vals, v).unwrap().1.unwrap(), "x=3");
        assert_eq!(g.describe(&vals, l).unwrap().1.unwrap(), "y=2x+1");
        // Ni droite ni cercle : refusé (la parabole reste une courbe y = f(x)).
        let none = |t: &str| {
            crate::plot::read_implicit(t)
                .and_then(|e| g.conic(&e))
                .is_none()
        };
        assert!(none("y=x^2") && none("x^2+2y^2=4") && none("x=x"));
    }

    #[test]
    fn curves_meet_circles_and_points_slide_on_polygons() {
        let mut g = Plane::default();
        let f = g.add(Def::Curve { f: "x".into() }).unwrap();
        let o = g.add(Def::Free { p: [0., 0.] }).unwrap();
        let c = g
            .add(Def::CircleR {
                c: o,
                r: Amount::Value(2.),
            })
            .unwrap();
        let i0 = g.add(Def::Inter { a: f, b: c, n: 0 }).unwrap();
        let i1 = g.add(Def::Inter { a: f, b: c, n: 1 }).unwrap();
        let vals = g.solve();
        let s = 2f64.sqrt();
        let (p0, p1) = (vals[i0].point().unwrap(), vals[i1].point().unwrap());
        assert!(close(p0, [s, s]) && close(p1, [-s, -s]), "{p0:?} {p1:?}");
        let a = g.add(Def::Free { p: [0., 0.] }).unwrap();
        let b = g.add(Def::Free { p: [4., 0.] }).unwrap();
        let t = g.add(Def::Free { p: [0., 3.] }).unwrap();
        let tri = g.add(Def::Polygon { v: vec![a, b, t] }).unwrap();
        let vals = g.solve();
        let u = g.project(&vals[tri], [2., 1.5]).unwrap();
        let m = g.add(Def::On { of: tri, t: u }).unwrap();
        assert!(close(g.solve()[m].point().unwrap(), [2., 1.5]));
        // Le point suit le triangle quand on le déforme.
        let vals = g.solve();
        g.drag_to(t, [0., 6.], &vals);
        assert!(close(g.solve()[m].point().unwrap(), [2., 3.]));
    }
}
