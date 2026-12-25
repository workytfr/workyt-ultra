//! Planche de construction hors ligne : plume vectorielle et géométrie dynamique. Un seul
//! changement dans l'historique de la fiche à la validation.
//!
//! Géométrie : chaque outil dit ce qu'il attend (`Want`) ; un seul code choisit l'objet
//! cliqué, crée au besoin le point (libre, sur un objet ou à un croisement), puis construit
//! l'objet dès que l'outil a tout ce qu'il lui faut (`build`). Le même `build` dessine
//! l'aperçu qui suit la souris avant le dernier clic.
use super::widgets;
use crate::{
    editor::Editor,
    geom::PenPath,
    geometry::{self, Amount, Def, Item, Plane, Transform, Val, SIZE},
    model::*,
    theme,
};
use egui::{pos2, vec2, Align2, Color32, Painter, Pos2, Rect, Shape, Stroke, Ui};
use egui_phosphor::regular as ph;

#[derive(Clone, PartialEq)]
enum Draft {
    Pen(PenPath, ShapeProps),
    Graph(Plane),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tool {
    Move,
    Point,
    Intersect,
    Midpoint,
    Segment,
    Line,
    Ray,
    Perp,
    Parallel,
    Bisector,
    AngleBisector,
    Polygon,
    Circle,
    CircleR,
    Length,
    Angle,
    Area,
    Reflect,
    Center,
    Translate,
    Rotate,
    Dilate,
}
use Tool::*;

/// Six groupes : la barre reste courte, chaque groupe montre son dernier outil utilisé.
const GROUPS: [&[Tool]; 6] = [
    &[Move],
    &[Point, Intersect, Midpoint],
    &[Segment, Line, Ray, Perp, Parallel, Bisector, AngleBisector, Polygon],
    &[Circle, CircleR],
    &[Length, Angle, Area],
    &[Reflect, Center, Translate, Rotate, Dilate],
];

impl Tool {
    fn name(self) -> &'static str {
        match self {
            Move => "Déplacer",
            Point => "Point",
            Intersect => "Intersection",
            Midpoint => "Milieu",
            Segment => "Segment",
            Line => "Droite",
            Ray => "Demi-droite",
            Perp => "Perpendiculaire",
            Parallel => "Parallèle",
            Bisector => "Médiatrice",
            AngleBisector => "Bissectrice",
            Polygon => "Polygone",
            Circle => "Cercle (centre et point)",
            CircleR => "Cercle (centre et rayon)",
            Length => "Longueur",
            Angle => "Angle",
            Area => "Aire",
            Reflect => "Symétrie axiale",
            Center => "Symétrie centrale",
            Translate => "Translation",
            Rotate => "Rotation",
            Dilate => "Homothétie",
        }
    }
    fn key(self) -> Option<egui::Key> {
        use egui::Key;
        Some(match self {
            Move => Key::V,
            Point => Key::P,
            Intersect => Key::I,
            Midpoint => Key::M,
            Segment => Key::S,
            Line => Key::D,
            Circle => Key::C,
            _ => return None,
        })
    }
    fn tip(self) -> String {
        match self.key() {
            Some(k) => format!("{} ({})", self.name(), k.name()),
            None => self.name().into(),
        }
    }
    /// Réglage demandé avant le clic : rayon, angle ou rapport.
    fn amount(self) -> Option<(&'static str, &'static str, &'static str)> {
        match self {
            CircleR => Some(("r =", "2", "")),
            Rotate => Some(("angle =", "90", "°")),
            Dilate => Some(("k =", "2", "")),
            _ => None,
        }
    }
}

/// Ce que l'outil attend au prochain clic.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Want {
    Point,
    Line,
    CurveLike,
    Object,
    AreaShape,
    PointOrLine,
    PointOrSegment,
}

fn accepts(want: Want, g: &Plane, vals: &[Val], i: usize) -> bool {
    let v = &vals[i];
    let point = matches!(v, Val::Point(_));
    match want {
        Want::Point => point,
        Want::Line => v.is_line(),
        Want::CurveLike => v.is_curve_like(),
        Want::Object => {
            point || matches!(v, Val::Line { .. } | Val::Circle { .. } | Val::Polygon(_))
        }
        Want::AreaShape => matches!(v, Val::Polygon(_) | Val::Circle { .. }),
        Want::PointOrLine => point || v.is_line(),
        Want::PointOrSegment => point || matches!(g.items[i].def, Def::Segment { .. }),
    }
}

/// Ce que l'élève tape dans le champ des courbes : une droite ou un cercle s'il écrit leur
/// équation en x et y (`x = 3`, `y = 2x+1`, `(x-1)^2+(y+2)^2=9`), sinon une courbe y = f(x).
/// `f(x) = …` reste toujours une fonction.
fn typed_object(g: &Plane, text: &str) -> Option<Def> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    let mut chars = t.chars();
    let function = chars.next().is_some_and(char::is_alphabetic)
        && chars.find(|c| !c.is_whitespace()) == Some('(');
    if !function {
        if let Some(eq) = crate::plot::read_implicit(t) {
            if g.conic(&eq).is_some() {
                return Some(Def::Equation { f: t.into() });
            }
        }
    }
    crate::plot::read(t).map(|_| Def::Curve { f: t.into() })
}

fn parse_amount(s: &str) -> Option<Amount> {
    let t = s.trim().replace(',', ".").replace('−', "-");
    if let Ok(v) = t.parse::<f64>() {
        return (v.is_finite() && v.abs() <= 1e6).then_some(Amount::Value(v));
    }
    let letters = t.chars().count();
    (letters >= 1 && letters <= 3 && t.chars().all(char::is_alphabetic) && t != "x" && t != "y")
        .then(|| Amount::Param(t))
}

/// Tolérance de la souris, en pixels de la planche.
const R: f32 = 9.;

/// Intersection de `a` et `b` la plus proche de `pos`, à moins de `tol` (sans limite si `None`).
fn inter_near(g: &Plane, vals: &[Val], a: usize, b: usize, pos: Pos2, tol: Option<f32>) -> Option<Def> {
    let (a, b) = (a.min(b), a.max(b));
    if a == b {
        return None;
    }
    let (n, d) = g
        .intersections(&vals[a], &vals[b])
        .iter()
        .enumerate()
        .map(|(n, &p)| (n, g.map(p).distance(pos)))
        .min_by(|x, y| x.1.total_cmp(&y.1))?;
    (tol.is_none_or(|t| d <= t)).then_some(Def::Inter { a, b, n: n as u8 })
}

/// Le point désigné par un clic : un point existant, sinon un croisement, sinon un point sur
/// l'objet survolé, sinon un point libre (aimanté à la grille si l'aimant est actif).
fn resolve_point(g: &mut Plane, vals: &[Val], pos: Pos2, snap: bool) -> Option<usize> {
    let hits = g.hits(vals, pos, R);
    if let Some(&i) = hits.iter().find(|&&i| matches!(vals[i], Val::Point(_))) {
        return Some(i);
    }
    let lines: Vec<usize> = hits
        .iter()
        .copied()
        .filter(|&i| vals[i].is_curve_like())
        .collect();
    for (k, &a) in lines.iter().enumerate() {
        for &b in &lines[k + 1..] {
            if let Some(def) = inter_near(g, vals, a, b, pos, Some(R * 1.6)) {
                return g.add(def);
            }
        }
    }
    let on_edge = |i: usize| {
        !matches!(vals[i], Val::Polygon(_)) || g.edge_distance(&vals[i], pos) <= R
    };
    if let Some(&l) = lines.iter().find(|&&i| on_edge(i)) {
        if let Some(t) = g.project(&vals[l], g.unmap(pos, false)) {
            return g.add(Def::On { of: l, t });
        }
    }
    g.add(Def::Free {
        p: g.unmap(pos, snap),
    })
}

// ───────────── Icônes des outils ─────────────

/// Dessine l'icône d'un outil dans un carré de 20 × 20 au centre de `r`.
fn glyph(tool: Tool, r: Rect, c: Color32, out: &mut Vec<Shape>, more: bool) {
    let o = r.center();
    let p = |x: f32, y: f32| o + vec2(x, y);
    let st = Stroke::new(1.6, c);
    let thin = Stroke::new(1.2, c.gamma_multiply(0.55));
    let dot = |out: &mut Vec<Shape>, q: Pos2, rad: f32| out.push(Shape::circle_filled(q, rad, c));
    let line = |out: &mut Vec<Shape>, a: Pos2, b: Pos2| out.push(Shape::line_segment([a, b], st));
    let poly = |out: &mut Vec<Shape>, pts: Vec<Pos2>, s: Stroke| out.push(Shape::closed_line(pts, s));
    match tool {
        Move => out.push(Shape::convex_polygon(
            vec![p(-5., -8.), p(5., 2.), p(0.5, 2.5), p(-5., 7.)],
            Color32::TRANSPARENT,
            st,
        )),
        Point => {
            out.push(Shape::circle_stroke(p(0., 0.), 6., thin));
            dot(out, p(0., 0.), 3.5);
        }
        Intersect => {
            line(out, p(-8., 6.), p(8., -6.));
            line(out, p(-8., -6.), p(8., 6.));
            out.push(Shape::circle_filled(p(0., 0.), 3.2, c));
        }
        Midpoint => {
            line(out, p(-8., 3.), p(8., 3.));
            dot(out, p(-8., 3.), 2.);
            dot(out, p(8., 3.), 2.);
            dot(out, p(0., 3.), 3.2);
            out.push(Shape::line_segment([p(-4.5, 0.), p(-3.5, 6.)], thin));
            out.push(Shape::line_segment([p(3.5, 0.), p(4.5, 6.)], thin));
        }
        Segment => {
            line(out, p(-7., 5.), p(7., -5.));
            dot(out, p(-7., 5.), 2.4);
            dot(out, p(7., -5.), 2.4);
        }
        Line => {
            line(out, p(-10., 6.), p(10., -6.));
            dot(out, p(-4., 2.4), 2.4);
            dot(out, p(4., -2.4), 2.4);
        }
        Ray => {
            line(out, p(-7., 6.), p(10., -6.));
            dot(out, p(-7., 6.), 2.6);
        }
        Perp => {
            line(out, p(-9., 6.), p(9., 6.));
            line(out, p(0., 6.), p(0., -9.));
            out.push(Shape::line(vec![p(0., 2.), p(4., 2.), p(4., 6.)], thin));
        }
        Parallel => {
            line(out, p(-9., 2.), p(3., -8.));
            line(out, p(-3., 8.), p(9., -2.));
        }
        Bisector => {
            line(out, p(-8., 4.), p(8., 4.));
            dot(out, p(-8., 4.), 2.);
            dot(out, p(8., 4.), 2.);
            line(out, p(0., -9.), p(0., 9.));
            out.push(Shape::line(vec![p(0., 1.), p(3., 1.), p(3., 4.)], thin));
        }
        AngleBisector => {
            line(out, p(-8., 7.), p(9., 7.));
            line(out, p(-8., 7.), p(4., -8.));
            out.push(Shape::line_segment([p(-8., 7.), p(9., -4.)], thin));
            dot(out, p(-8., 7.), 2.);
        }
        Polygon => {
            let pts = vec![p(-8., 6.), p(-3., -8.), p(8., -4.), p(6., 7.)];
            for &q in &pts {
                dot(out, q, 2.);
            }
            poly(out, pts, st);
        }
        Circle => {
            out.push(Shape::circle_stroke(p(0., 0.), 8., st));
            dot(out, p(0., 0.), 2.);
            dot(out, p(5.66, -5.66), 2.4);
        }
        CircleR => {
            out.push(Shape::circle_stroke(p(0., 0.), 8., st));
            dot(out, p(0., 0.), 2.);
            out.push(Shape::line_segment([p(0., 0.), p(8., 0.)], thin));
        }
        Length => {
            line(out, p(-8., 3.), p(8., 3.));
            line(out, p(-8., -1.), p(-8., 7.));
            line(out, p(8., -1.), p(8., 7.));
            for x in [-4., 0., 4.] {
                out.push(Shape::line_segment([p(x, 3.), p(x, 0.)], thin));
            }
        }
        Angle => {
            line(out, p(-8., 7.), p(9., 7.));
            line(out, p(-8., 7.), p(5., -8.));
            let arc = (0..=10)
                .map(|k| {
                    let t = -(k as f32) / 10. * 0.86;
                    p(-8. + 9. * t.cos(), 7. + 9. * t.sin())
                })
                .collect();
            out.push(Shape::line(arc, st));
        }
        Area => {
            let pts = vec![p(-8., 7.), p(-2., -8.), p(8., 5.)];
            out.push(Shape::convex_polygon(
                pts.clone(),
                c.gamma_multiply(0.3),
                Stroke::NONE,
            ));
            poly(out, pts, st);
        }
        Reflect => {
            out.extend(Shape::dashed_line(&[p(0., -10.), p(0., 10.)], thin, 2.5, 2.));
            poly(out, vec![p(-9., 6.), p(-3., 6.), p(-3., -5.)], st);
            poly(out, vec![p(9., 6.), p(3., 6.), p(3., -5.)], thin);
        }
        Center => {
            dot(out, p(0., 0.), 2.2);
            poly(out, vec![p(-9., -2.), p(-3., -2.), p(-3., -8.)], st);
            poly(out, vec![p(9., 2.), p(3., 2.), p(3., 8.)], thin);
        }
        Translate => {
            poly(out, vec![p(-9., 8.), p(-4., 8.), p(-4., 3.)], thin);
            poly(out, vec![p(3., -1.), p(8., -1.), p(8., -6.)], st);
            line(out, p(-6., 1.), p(1., -6.));
            out.push(Shape::line(vec![p(-2.5, -6.), p(1., -6.), p(1., -2.5)], st));
        }
        Rotate => {
            dot(out, p(0., 0.), 2.2);
            let arc = (0..=14)
                .map(|k| {
                    let t = -0.4 - k as f32 / 14. * 4.2;
                    p(8. * t.cos(), 8. * t.sin())
                })
                .collect::<Vec<_>>();
            let end = *arc.last().unwrap();
            out.push(Shape::line(arc, st));
            out.push(Shape::line(vec![end + vec2(-3.5, -0.5), end, end + vec2(0.5, -3.5)], st));
        }
        Dilate => {
            dot(out, p(-8., 7.), 2.);
            poly(out, vec![p(-4., 5.), p(0., 5.), p(-2., 1.)], thin);
            poly(out, vec![p(0., 3.), p(9., 3.), p(4.5, -6.)], st);
        }
    }
    if more {
        let q = r.right_bottom() + vec2(-6., -6.);
        out.push(Shape::convex_polygon(
            vec![q + vec2(3., 0.), q + vec2(3., 3.), q + vec2(0., 3.)],
            c.gamma_multiply(0.7),
            Stroke::NONE,
        ));
    }
}

pub struct Studio {
    draft: Draft,
    target: Option<u64>,
    undo: Vec<Draft>,
    redo: Vec<Draft>,
    tool: Tool,
    /// Dernier outil choisi dans chaque groupe.
    last: [Tool; 6],
    selected: Option<usize>,
    /// Objets déjà choisis pour l'outil en cours.
    picks: Vec<usize>,
    drag: Option<(usize, i8)>,
    pan: bool,
    snap: bool,
    moving: bool,
    gesture: bool,
    show_hidden: bool,
    amount: String,
    curve: String,
    /// La souris survole la corbeille : on montre ce qui va disparaître.
    trash: bool,
    /// Formule à déposer dans la fiche.
    formula: Option<String>,
}

impl Studio {
    fn new(draft: Draft, target: Option<u64>) -> Self {
        let graph = matches!(draft, Draft::Graph(_));
        Self {
            draft,
            target,
            undo: vec![],
            redo: vec![],
            tool: Move,
            last: [Move, Point, Segment, Circle, Length, Reflect],
            selected: None,
            picks: vec![],
            drag: None,
            pan: false,
            snap: graph,
            moving: false,
            gesture: false,
            show_hidden: false,
            amount: String::new(),
            curve: String::new(),
            trash: false,
            formula: None,
        }
    }
    pub fn pen(selected: Option<&Element>) -> Self {
        if let Some(Element {
            id,
            kind: Kind::Shape(s),
            ..
        }) = selected
        {
            if s.shape == ShapeKind::Pen {
                if let Some(p) = &s.options.path {
                    return Self::new(Draft::Pen(p.clone(), s.clone()), Some(*id));
                }
            }
        }
        let Kind::Shape(mut s) = super::presets::shape(ShapeKind::Pen).kind else {
            unreachable!()
        };
        s.fill = Some(Rgba::hex(0xefe6ff));
        s.stroke = Some(Rgba::hex(0x7c3aed));
        s.stroke_width = 3.;
        Self::new(Draft::Pen(PenPath::default(), s), None)
    }
    pub fn graph(selected: Option<&Element>) -> Self {
        if let Some(Element {
            id,
            kind: Kind::Geometry(g),
            ..
        }) = selected
        {
            return Self::new(Draft::Graph(g.clone()), Some(*id));
        }
        Self::new(Draft::Graph(Plane::example()), None)
    }
    /// Une formule de la fiche, ouverte dans la géométrie avec ses curseurs.
    pub fn formula(latex: &str) -> Self {
        let mut g = Plane::default();
        if let Some(def) = typed_object(&g, latex) {
            g.add(def);
        }
        Self::new(Draft::Graph(g), None)
    }
    /// Des points de données (un nuage), ouverts dans la géométrie.
    pub fn points(pts: &[[f64; 2]]) -> Self {
        let mut g = Plane::default();
        for &p in pts.iter().take(geometry::MAX_ITEMS / 2) {
            if p.iter().all(|x| x.is_finite() && x.abs() <= 1000.) {
                g.add(Def::Free { p });
            }
        }
        // Le repère s'ajuste aux données.
        if !pts.is_empty() {
            let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
            for p in pts {
                for k in 0..2 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
            g.center = [((lo[0] + hi[0]) / 2.) as f32, ((lo[1] + hi[1]) / 2.) as f32];
            let span = ((hi[0] - lo[0]) / 18.).max((hi[1] - lo[1]) / 10.).max(1e-3);
            g.scale = (1. / span as f32).clamp(0.25, 4.);
            g.center = g.center.map(|x| x.clamp(-900., 900.));
        }
        Self::new(Draft::Graph(g), None)
    }
    /// Démo des passerelles : une formule avec curseur, une droite, leurs intersections.
    pub fn demo_curve() -> Self {
        let mut s = Self::formula("f(x)=ax^2-3");
        if let Draft::Graph(g) = &mut s.draft {
            g.params.insert("a".into(), 0.5);
            let a = g.add(Def::Free { p: [-4., -2.] }).unwrap();
            let b = g.add(Def::Free { p: [4., 2.] }).unwrap();
            let l = g.add(Def::Line { a, b }).unwrap();
            let i = g.add(Def::Inter { a: 0, b: l, n: 0 }).unwrap();
            let j = g.add(Def::Inter { a: 0, b: l, n: 1 }).unwrap();
            g.add(Def::Segment { a: i, b: j });
            // Un cercle tapé comme une équation, et ses croisements avec la courbe.
            let c = g
                .add(Def::Equation {
                    f: "x^2+y^2=16".into(),
                })
                .unwrap();
            g.add(Def::Inter { a: 0, b: c, n: 0 });
            g.add(Def::Inter { a: 0, b: c, n: 1 });
            s.selected = Some(c);
            s.set_tool(Intersect);
        }
        s
    }
    pub fn demo(pen: bool) -> Self {
        if !pen {
            // Le cercle circonscrit : trois points, deux médiatrices, leur intersection.
            let mut g = Plane::default();
            let a = g.add(Def::Free { p: [-5., -2.] }).unwrap();
            let b = g.add(Def::Free { p: [3., -3.] }).unwrap();
            let c = g.add(Def::Free { p: [0., 4.] }).unwrap();
            g.add(Def::Polygon { v: vec![a, b, c] });
            let m1 = g.add(Def::Bisector { a, b }).unwrap();
            let m2 = g.add(Def::Bisector { a: b, b: c }).unwrap();
            let o = g.add(Def::Inter { a: m1, b: m2, n: 0 }).unwrap();
            g.items[o].name = "O".into();
            let circle = g.add(Def::Circle { c: o, p: a }).unwrap();
            g.add(Def::Angle { a: b, v: a, b: c });
            g.measures = false;
            let mut s = Self::new(Draft::Graph(g), None);
            s.selected = Some(circle);
            return s;
        }
        let mut s = Self::pen(None);
        if let Draft::Pen(p, _) = &mut s.draft {
            p.nodes = vec![
                [0.19, 0.69, 0., 0.],
                [0.37, 0.23, 0.15, -0.12],
                [0.79, 0.19, 0., 0.],
                [0.64, 0.73, -0.14, 0.18],
                [0.36, 0.8, -0.08, -0.01],
            ];
            p.closed = true;
        }
        s.selected = Some(1);
        s
    }

    fn clear_selection(&mut self) {
        self.picks.clear();
        self.selected = None;
        self.drag = None;
    }
    fn history(&mut self, redo: bool) {
        let (src, dst) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(old) = src.pop() {
            dst.push(std::mem::replace(&mut self.draft, old));
            self.clear_selection();
        }
    }
    fn valid(&self) -> bool {
        match &self.draft {
            Draft::Pen(p, s) => {
                p.valid()
                    && (s.stroke.is_some() || p.closed && s.fill.is_some())
                    && (!p.closed || {
                        let mut pts = p.samples();
                        pts.pop();
                        crate::geom::triangulate(&pts).len() + 2 == pts.len()
                    })
            }
            Draft::Graph(g) => g.valid() && !g.items.is_empty(),
        }
    }
    fn insert(&self, ed: &mut Editor, now: f64) {
        if !self.valid() {
            return;
        }
        let (kind, w, h) = match &self.draft {
            Draft::Graph(g) => (Kind::Geometry(g.clone()), 600., 360.),
            Draft::Pen(path, s) => {
                let mut style = s.clone();
                style.options.path = Some(path.clone());
                let r = Rect::from_points(&path.samples());
                let ratio =
                    (r.width() * SIZE.x / (r.height() * SIZE.y).max(0.001)).clamp(0.05, 20.);
                (
                    Kind::Shape(style),
                    300. * ratio.min(1.),
                    300. / ratio.max(1.),
                )
            }
        };
        if let Some(id) = self.target {
            if !ed.doc.get(id).is_some_and(|e| !e.locked) {
                return;
            }
            ed.checkpoint();
            ed.doc.get_mut(id).unwrap().kind = kind;
            ed.sel = vec![id];
            ed.touched(now);
        } else {
            let k = (ed.doc.width * 0.9 / w)
                .min(ed.doc.height * 0.85 / h)
                .min(1.);
            ed.add(Element::new(0., 0., w * k, h * k, kind), now);
        }
    }

    // ───────────── Géométrie : outils ─────────────

    fn set_tool(&mut self, t: Tool) {
        if self.tool != t {
            self.picks.clear();
            if let Some((_, default, _)) = t.amount() {
                if t.amount() != self.tool.amount() || self.amount.is_empty() {
                    self.amount = default.into();
                }
            }
        }
        self.tool = t;
        if let Some(gi) = GROUPS.iter().position(|g| g.contains(&t)) {
            self.last[gi] = t;
        }
    }

    fn want(&self, vals: &[Val]) -> Want {
        let n = self.picks.len();
        match self.tool {
            Intersect => Want::CurveLike,
            Midpoint if n == 0 => Want::PointOrSegment,
            Perp | Parallel if n == 0 => Want::PointOrLine,
            Perp | Parallel => {
                if vals.get(self.picks[0]).is_some_and(Val::is_line) {
                    Want::Point
                } else {
                    Want::Line
                }
            }
            Area => Want::AreaShape,
            Reflect | Center | Translate | Rotate | Dilate if n == 0 => Want::Object,
            Reflect => Want::Line,
            _ => Want::Point,
        }
    }

    /// L'objet que l'outil construit avec ces choix, s'il a tout ce qu'il lui faut.
    fn build(&self, g: &Plane, vals: &[Val], picks: &[usize], at: Pos2) -> Option<Def> {
        let n = picks.len();
        let p = |k: usize| picks[k];
        let amount = || parse_amount(&self.amount);
        Some(match (self.tool, n) {
            (Segment, 2) => Def::Segment { a: p(0), b: p(1) },
            (Line, 2) => Def::Line { a: p(0), b: p(1) },
            (Ray, 2) => Def::Ray { a: p(0), b: p(1) },
            (Bisector, 2) => Def::Bisector { a: p(0), b: p(1) },
            (Circle, 2) => Def::Circle { c: p(0), p: p(1) },
            (Length, 2) => Def::Length { a: p(0), b: p(1) },
            (Midpoint, 2) => Def::Mid { a: p(0), b: p(1) },
            (Midpoint, 1) => match g.items.get(p(0))?.def {
                Def::Segment { a, b } => Def::Mid { a, b },
                _ => return None,
            },
            (Perp | Parallel, 2) => {
                let (pt, l) = if vals.get(p(0))?.is_line() {
                    (p(1), p(0))
                } else {
                    (p(0), p(1))
                };
                if self.tool == Perp {
                    Def::Perp { p: pt, l }
                } else {
                    Def::Parallel { p: pt, l }
                }
            }
            (AngleBisector, 3) => Def::AngleBisector {
                a: p(0),
                v: p(1),
                b: p(2),
            },
            (Angle, 3) => Def::Angle {
                a: p(0),
                v: p(1),
                b: p(2),
            },
            (CircleR, 1) => Def::CircleR {
                c: p(0),
                r: amount()?,
            },
            (Intersect, 2) => inter_near(g, vals, p(0), p(1), at, None)?,
            (Area, 1) => Def::Area { of: p(0) },
            (Reflect, 2) => Def::Image {
                of: p(0),
                tr: Transform::Reflect { axis: p(1) },
            },
            (Center, 2) => Def::Image {
                of: p(0),
                tr: Transform::Center { c: p(1) },
            },
            (Translate, 3) => Def::Image {
                of: p(0),
                tr: Transform::Translate { a: p(1), b: p(2) },
            },
            (Rotate, 2) => Def::Image {
                of: p(0),
                tr: Transform::Rotate {
                    c: p(1),
                    by: amount()?,
                },
            },
            (Dilate, 2) => Def::Image {
                of: p(0),
                tr: Transform::Dilate {
                    c: p(1),
                    by: amount()?,
                },
            },
            _ => return None,
        })
    }

    /// L'objet survolé qui compte pour l'outil en cours.
    fn target(&self, g: &Plane, vals: &[Val], pos: Pos2) -> Option<usize> {
        let hits = g.hits(vals, pos, R);
        if self.tool == Move {
            return hits.first().copied();
        }
        let want = self.want(vals);
        let direct = hits.iter().copied().find(|&i| accepts(want, g, vals, i));
        match want {
            Want::Point | Want::PointOrLine | Want::PointOrSegment => direct.or_else(|| {
                hits.iter()
                    .copied()
                    .find(|&i| {
                        vals[i].is_curve_like()
                            && (!matches!(vals[i], Val::Polygon(_))
                                || g.edge_distance(&vals[i], pos) <= R)
                    })
            }),
            _ => direct,
        }
    }

    /// Un clic sur la planche avec un outil de construction.
    fn click(&mut self, g: &mut Plane, pos: Pos2) {
        let vals = g.solve();
        let at = pos;
        if self.tool == Intersect && self.picks.is_empty() {
            let lines: Vec<usize> = g
                .hits(&vals, pos, R)
                .into_iter()
                .filter(|&i| vals[i].is_curve_like())
                .collect();
            for (k, &a) in lines.iter().enumerate() {
                for &b in &lines[k + 1..] {
                    if let Some(def) = inter_near(g, &vals, a, b, pos, Some(R * 2.)) {
                        self.selected = g.add(def);
                        return;
                    }
                }
            }
        }
        let want = self.want(&vals);
        let pick = match want {
            Want::Point => resolve_point(g, &vals, pos, self.snap),
            Want::PointOrLine | Want::PointOrSegment => {
                match g
                    .hits(&vals, pos, R)
                    .into_iter()
                    .find(|&i| accepts(want, g, &vals, i))
                {
                    Some(i) => Some(i),
                    None => resolve_point(g, &vals, pos, self.snap),
                }
            }
            _ => self.target(g, &vals, pos),
        };
        let Some(i) = pick else { return };
        if self.tool == Point {
            self.selected = Some(i);
            return;
        }
        if self.tool == Polygon {
            if self.picks.len() >= 3 && self.picks[0] == i {
                self.selected = g.add(Def::Polygon {
                    v: std::mem::take(&mut self.picks),
                });
                return;
            }
            if !self.picks.contains(&i) {
                self.picks.push(i);
            }
            if self.picks.len() == 12 {
                self.selected = g.add(Def::Polygon {
                    v: std::mem::take(&mut self.picks),
                });
            }
            return;
        }
        if self.picks.contains(&i) {
            return;
        }
        self.picks.push(i);
        let vals = g.solve();
        if let Some(def) = self.build(g, &vals, &self.picks, at) {
            self.picks.clear();
            self.selected = g.add(def);
        }
    }

    fn help(&self, vals: &[Val]) -> String {
        let n = self.picks.len();
        let text = match (self.tool, n) {
            (Move, _) => "Glisse un point rouge pour le déplacer, clique un objet pour le régler. Glisse le fond pour déplacer le repère, molette pour zoomer.",
            (Point, _) => "Clique sur la grille, sur un objet ou à un croisement.",
            (Intersect, 0) => "Clique au croisement de deux objets, ou choisis-les l'un après l'autre.",
            (Intersect, _) => "Choisis le second objet.",
            (Midpoint, 0) => "Choisis un segment, ou deux points.",
            (Segment | Line | Ray | Bisector | Length | Midpoint, 0) => "Choisis le premier point.",
            (Segment | Line | Ray | Bisector | Length | Midpoint, _) => "Choisis le second point.",
            (Perp | Parallel, 0) => "Choisis un point et une droite.",
            (Perp | Parallel, _) if vals.get(self.picks[0]).is_some_and(Val::is_line) => {
                "Choisis le point."
            }
            (Perp | Parallel, _) => "Choisis la droite.",
            (AngleBisector | Angle, 0) => "Choisis un point du premier côté.",
            (AngleBisector | Angle, 1) => "Choisis le sommet.",
            (AngleBisector | Angle, _) => "Choisis un point du second côté.",
            (Polygon, 0) => "Clique les sommets un à un.",
            (Polygon, _) => "Clique le premier sommet pour fermer (12 sommets au plus).",
            (Circle, 0) => "Choisis le centre.",
            (Circle, _) => "Choisis un point du cercle.",
            (CircleR, _) => "Règle le rayon, puis choisis le centre.",
            (Area, _) => "Choisis un polygone ou un cercle.",
            (Reflect | Center | Translate | Rotate | Dilate, 0) => "Choisis l'objet à transformer.",
            (Reflect, _) => "Choisis l'axe de symétrie.",
            (Center, _) => "Choisis le centre de symétrie.",
            (Translate, 1) => "Choisis l'origine du vecteur.",
            (Translate, _) => "Choisis l'extrémité du vecteur.",
            (Rotate, _) => "Règle l'angle, puis choisis le centre.",
            (Dilate, _) => "Règle le rapport, puis choisis le centre.",
        };
        format!("{} · {text}", self.tool.name())
    }

    /// Raccourcis clavier de la géométrie (jamais pendant une saisie).
    fn keys(&mut self, ctx: &egui::Context) {
        let Draft::Graph(g) = &mut self.draft else {
            return;
        };
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if esc && (!self.picks.is_empty() || self.tool != Move || self.selected.is_some()) {
            ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            if !self.picks.is_empty() {
                self.picks.clear();
            } else if self.tool != Move {
                self.tool = Move;
            } else {
                self.selected = None;
            }
            return;
        }
        let del = ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)
                || i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
        });
        if del {
            if let Some(i) = self.selected.take() {
                g.remove(i);
                self.picks.clear();
            }
            return;
        }
        for group in GROUPS {
            for &t in group {
                if let Some(k) = t.key() {
                    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k)) {
                        self.set_tool(t);
                        return;
                    }
                }
            }
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        if let Draft::Graph(slot) = &mut self.draft {
            let mut g = std::mem::take(slot);
            self.graph_controls(ui, &mut g);
            if let Draft::Graph(slot) = &mut self.draft {
                *slot = g;
            }
            return;
        }
        match &mut self.draft {
            Draft::Graph(_) => {}
            Draft::Pen(p, s) => {
                ui.horizontal_wrapped(|ui| {
                    if widgets::chip(ui, "Plume", !self.moving).clicked() {
                        self.moving = false;
                    }
                    if widgets::chip(ui, "Déplacer", self.moving).clicked() {
                        self.moving = true;
                    }
                    if widgets::chip(ui, "Fermer", p.closed).clicked() && p.nodes.len() >= 3 {
                        p.closed = !p.closed;
                    }
                    if let Some(i) = self.selected.filter(|&i| i < p.nodes.len()) {
                        if widgets::chip(ui, "Angle vif", false).clicked() {
                            p.nodes[i][2] = 0.;
                            p.nodes[i][3] = 0.;
                        }
                        if widgets::chip(ui, "Lisser", false).clicked() && p.nodes.len() > 1 {
                            let n = p.nodes.len();
                            let a = p.nodes[if i == 0 && !p.closed {
                                i
                            } else {
                                (i + n - 1) % n
                            }];
                            let b = p.nodes[if i + 1 == n && !p.closed {
                                i
                            } else {
                                (i + 1) % n
                            }];
                            p.nodes[i][2] = (b[0] - a[0]) / 6.;
                            p.nodes[i][3] = (b[1] - a[1]) / 6.;
                        }
                        if widgets::icon_btn(ui, ph::TRASH, "Supprimer le point", false).clicked() {
                            p.nodes.remove(i);
                            if p.nodes.len() < 3 {
                                p.closed = false;
                            }
                            self.selected = None;
                        }
                    }
                    widgets::toggle(ui, &mut self.snap, "Grille aimantée");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Fond");
                    if let Some(c) = widgets::color_button(
                        ui,
                        egui::Id::new("pen-fill"),
                        s.fill,
                        "Fond du tracé",
                        true,
                        None,
                    ) {
                        s.fill = c;
                    }
                    ui.label("Trait");
                    if let Some(c) = widgets::color_button(
                        ui,
                        egui::Id::new("pen-stroke"),
                        s.stroke,
                        "Contour du tracé",
                        p.closed,
                        None,
                    ) {
                        s.stroke = c;
                    }
                    ui.add(egui::Slider::new(&mut s.stroke_width, 0.5..=16.).suffix(" px"));
                    if widgets::ghost(ui, ph::ERASER, "Effacer").clicked() {
                        p.nodes.clear();
                        p.closed = false;
                        self.selected = None;
                    }
                });
            }
        }
    }

    fn graph_controls(&mut self, ui: &mut Ui, g: &mut Plane) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            for (gi, group) in GROUPS.iter().enumerate() {
                let active = group.contains(&self.tool);
                let shown = if active { self.tool } else { self.last[gi] };
                let resp = widgets::glyph_btn(ui, &shown.tip(), active, |r, c, s| {
                    glyph(shown, r, c, s, group.len() > 1)
                });
                if resp.clicked() {
                    self.set_tool(shown);
                }
                if group.len() > 1 {
                    egui::Popup::menu(&resp)
                        .id(egui::Id::new(("geo-tools", gi)))
                        .show(|ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.;
                                for &t in group.iter() {
                                    if widgets::glyph_btn(ui, &t.tip(), t == self.tool, |r, c, s| {
                                        glyph(t, r, c, s, false)
                                    })
                                    .clicked()
                                    {
                                        self.set_tool(t);
                                        ui.close();
                                    }
                                }
                            });
                        });
                }
                if gi == 0 || gi == GROUPS.len() - 1 {
                    ui.add_space(6.);
                }
            }
            ui.separator();
            if widgets::icon_btn(ui, ph::MAGNIFYING_GLASS_MINUS, "Dézoomer", false).clicked() {
                g.zoom_at((SIZE * 0.5).to_pos2(), 1. / 1.25);
            }
            if widgets::icon_btn(ui, ph::MAGNIFYING_GLASS_PLUS, "Zoomer", false).clicked() {
                g.zoom_at((SIZE * 0.5).to_pos2(), 1.25);
            }
            if widgets::icon_btn(ui, ph::CROSSHAIR, "Recentrer le repère", false).clicked() {
                g.center = [0., 0.];
                g.scale = 1.;
            }
            ui.separator();
            if widgets::icon_btn(ui, ph::GRID_FOUR, "Quadrillage", g.grid).clicked() {
                g.grid = !g.grid;
            }
            if widgets::icon_btn(ui, ph::MAGNET, "Aimanter à la grille", self.snap).clicked() {
                self.snap = !self.snap;
            }
            if widgets::icon_btn(ui, ph::TEXT_AA, "Noms des points", g.labels).clicked() {
                g.labels = !g.labels;
            }
            if widgets::icon_btn(ui, ph::RULER, "Longueurs et rayons", g.measures).clicked() {
                g.measures = !g.measures;
            }
            if widgets::icon_btn(ui, ph::EYE, "Afficher les objets masqués", self.show_hidden)
                .clicked()
            {
                self.show_hidden = !self.show_hidden;
            }
            ui.separator();
            if widgets::icon_btn(ui, ph::ERASER, "Vider le repère", false).clicked() {
                *g = Plane::default();
                self.clear_selection();
                self.tool = Move;
            }
        });

        // Courbes et curseurs : le même lecteur de formules que l'éditeur.
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(ph::FUNCTION)
                    .size(16.)
                    .color(theme::INK2),
            )
            .on_hover_text("Ajouter une courbe y = f(x), une droite (x = 3, 2x+3y=6) ou un cercle (x^2+y^2=4)");
            let edit = ui.add(
                egui::TextEdit::singleline(&mut self.curve)
                    .hint_text("x^2, x = 3, x^2+y^2=4…")
                    .char_limit(120)
                    .desired_width(170.),
            );
            let entry = typed_object(g, &self.curve);
            let readable = entry.is_some();
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let add = ui
                .add_enabled_ui(readable, |ui| {
                    widgets::icon_btn(ui, ph::PLUS, "Ajouter la courbe, la droite ou le cercle", false)
                })
                .inner
                .clicked();
            if let Some(def) = entry.filter(|_| add || enter) {
                self.selected = g.add(def);
                self.curve.clear();
            } else if !self.curve.trim().is_empty() && !readable {
                ui.colored_label(theme::SPELL, "Expression à vérifier");
            }
            if let Some((label, _, unit)) = self.tool.amount() {
                ui.add_space(8.);
                ui.strong(label);
                ui.add(
                    egui::TextEdit::singleline(&mut self.amount)
                        .char_limit(8)
                        .desired_width(48.),
                )
                .on_hover_text("Un nombre, ou une lettre réglée par un curseur");
                if !unit.is_empty() {
                    ui.label(unit);
                }
                if parse_amount(&self.amount).is_none() {
                    ui.colored_label(theme::SPELL, "Nombre ou lettre");
                }
            }
            let angles: Vec<String> = g
                .items
                .iter()
                .filter_map(|it| match &it.def {
                    Def::Image {
                        tr:
                            Transform::Rotate {
                                by: Amount::Param(p),
                                ..
                            },
                        ..
                    } => Some(p.clone()),
                    _ => None,
                })
                .collect();
            let names = g.param_names();
            g.params.retain(|k, _| names.contains(k));
            for k in names {
                let v = g
                    .params
                    .entry(k.clone())
                    .or_insert_with(|| crate::plot::default_param(&k));
                let slider = if angles.contains(&k) {
                    egui::Slider::new(v, -360.0..=360.0).step_by(1.).suffix("°")
                } else {
                    egui::Slider::new(v, -5.0..=5.0).step_by(0.1)
                };
                ui.add(
                    slider
                        .text(k)
                        .custom_formatter(|v, _| crate::repere::fmt(v))
                        .custom_parser(|t| t.replace(',', ".").replace('−', "-").parse().ok()),
                );
            }
        });

        // L'objet choisi : nom, couleur, visibilité, équation, passerelle vers les formules.
        self.trash = false;
        let vals = g.solve();
        if let Some(i) = self.selected.filter(|&i| i < g.items.len()) {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut g.items[i].name)
                        .char_limit(6)
                        .desired_width(40.)
                        .font(theme::semibold(13.)),
                )
                .on_hover_text("Nom");
                let current = g.color_of(i);
                for c in geometry::SWATCHES {
                    let (r, resp) = ui.allocate_exact_size(vec2(20., 20.), egui::Sense::click());
                    let p = ui.painter();
                    p.circle_filled(r.center(), 7., geometry::color(c));
                    if c == current {
                        p.circle_stroke(r.center(), 9., Stroke::new(1.5, theme::INK));
                    } else if resp.hovered() {
                        p.circle_stroke(r.center(), 9., Stroke::new(1., theme::BORDER_STRONG));
                    }
                    if resp.on_hover_text("Couleur").clicked() {
                        g.items[i].color = Some(c);
                    }
                }
                let hidden = g.items[i].hidden;
                if widgets::icon_btn(
                    ui,
                    if hidden { ph::EYE_SLASH } else { ph::EYE },
                    if hidden { "Afficher" } else { "Masquer" },
                    hidden,
                )
                .clicked()
                {
                    g.items[i].hidden = !hidden;
                }
                if let Def::Free { p } = &mut g.items[i].def {
                    for v in p.iter_mut() {
                        ui.add(
                            egui::DragValue::new(v)
                                .speed(0.05)
                                .range(-1000.0..=1000.0)
                                .max_decimals(2),
                        );
                    }
                }
                if let Def::Curve { f } = &mut g.items[i].def {
                    let mut text = f.clone();
                    ui.add(
                        egui::TextEdit::singleline(&mut text)
                            .char_limit(120)
                            .desired_width(150.),
                    );
                    if text != *f && crate::plot::read(&text).is_some() {
                        *f = text;
                    }
                }
                let equation = match &g.items[i].def {
                    Def::Equation { f } => Some(f.clone()),
                    _ => None,
                };
                if let Some(f) = equation {
                    let mut text = f.clone();
                    ui.add(
                        egui::TextEdit::singleline(&mut text)
                            .char_limit(120)
                            .desired_width(150.),
                    );
                    // On garde un cercle ou une droite : l'équation modifiée doit en rester une.
                    if text != f && matches!(typed_object(g, &text), Some(Def::Equation { .. })) {
                        g.items[i].def = Def::Equation { f: text };
                    }
                }
                if let Some((text, latex)) = g.describe(&vals, i) {
                    ui.label(egui::RichText::new(text).color(theme::INK2));
                    if let Some(latex) = latex {
                        if widgets::icon_btn(ui, ph::MATH_OPERATIONS, "Insérer comme formule dans la fiche", false)
                            .clicked()
                        {
                            self.formula = Some(latex);
                        }
                    }
                }
                let n = g.dependents(i).len();
                let tip = if n > 1 {
                    format!("Supprimer, avec les {} objets qui en dépendent", n - 1)
                } else {
                    "Supprimer".into()
                };
                let del = widgets::icon_btn(ui, ph::TRASH, &tip, false);
                self.trash = del.hovered();
                if del.clicked() {
                    g.remove(i);
                    self.selected = None;
                    self.picks.clear();
                    self.trash = false;
                }
            });
        }
        // Les objets choisis ont pu disparaître (annulation, suppression).
        let n = g.items.len();
        self.picks.retain(|&i| i < n);
        if self.selected.is_some_and(|i| i >= n) {
            self.selected = None;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn graph_canvas(
        &mut self,
        ui: &mut Ui,
        p: &Painter,
        rect: Rect,
        k: f32,
        resp: &egui::Response,
        pos: Pos2,
        press: bool,
        down: bool,
        g: &mut Plane,
    ) {
        let screen = |q: Pos2| rect.min + q.to_vec2() * k;
        let local = ((pos - rect.min) / k).to_pos2();
        let hovered = resp.hovered() && rect.contains(pos);
        // Molette : zoom centré sur la souris (la page ne défile pas sous la planche).
        if hovered {
            let scroll = ui.input_mut(|i| {
                let d = i.smooth_scroll_delta.y;
                i.smooth_scroll_delta = egui::Vec2::ZERO;
                d
            });
            if scroll.abs() > 0.1 {
                g.zoom_at(local, (scroll * 0.0025).exp());
            }
        }
        let vals = g.solve();
        if press {
            if self.tool == Move {
                let hits = g.hits(&vals, local, R);
                if let Some(&i) = hits.iter().find(|&&i| g.items[i].def.movable()) {
                    self.drag = Some((i, 0));
                    self.selected = Some(i);
                } else if let Some(&i) = hits.first() {
                    self.selected = Some(i);
                } else {
                    self.selected = None;
                    self.pan = true;
                }
            } else {
                self.click(g, local);
            }
        }
        if !down {
            self.pan = false;
        }
        let vals = g.solve();
        if down && !press {
            if let Some((i, _)) = self.drag {
                let free = matches!(g.items.get(i).map(|it| &it.def), Some(Def::Free { .. }));
                let q = g.unmap(local, self.snap && free);
                g.drag_to(i, q, &vals);
            }
        }
        let right = hovered && ui.input(|i| i.pointer.secondary_down());
        if (self.pan && down) || right {
            let d = ui.input(|i| i.pointer.delta()) / (36. * g.scale * k);
            g.center[0] = (g.center[0] - d.x).clamp(-900., 900.);
            g.center[1] = (g.center[1] + d.y).clamp(-900., 900.);
        }
        let vals = g.solve();
        let hover = hovered
            .then(|| self.target(g, &vals, local))
            .flatten()
            .filter(|_| self.drag.is_none() && !self.pan);
        if hovered {
            let icon = if self.drag.is_some() || self.pan && down {
                egui::CursorIcon::Grabbing
            } else if hover.is_some_and(|i| self.tool == Move && g.items[i].def.movable()) {
                egui::CursorIcon::Grab
            } else if hover.is_some() {
                egui::CursorIcon::PointingHand
            } else if self.tool == Move {
                egui::CursorIcon::Default
            } else {
                egui::CursorIcon::Crosshair
            };
            ui.ctx().set_cursor_icon(icon);
        }

        // Halos sous les objets : survol, choix en cours, sélection, ce que la corbeille emporte.
        let halo = |i: usize, color: Color32, w: f32| {
            for path in g.outline(&vals[i]) {
                let pts: Vec<Pos2> = path.into_iter().map(screen).collect();
                if pts.len() == 1 {
                    p.circle_filled(pts[0], 10., color);
                } else {
                    p.add(Shape::line(pts, Stroke::new(w * k, color)));
                }
            }
        };
        if self.trash {
            if let Some(s) = self.selected {
                for i in g.dependents(s) {
                    halo(i, theme::SPELL.gamma_multiply(0.45), 9.);
                }
            }
        }
        if let Some(s) = self.selected.filter(|&s| s < vals.len()) {
            halo(s, theme::ORANGE.gamma_multiply(0.35), 8.);
        }
        for &i in &self.picks {
            halo(i, theme::ORANGE.gamma_multiply(0.5), 8.);
        }
        if let Some(h) = hover {
            halo(h, geometry::color(g.color_of(h)).gamma_multiply(0.25), 7.);
        }
        draw_marks(p, &g.marks_with(&vals, self.show_hidden), screen, k, 1.);

        // Aperçu : ce que le prochain clic construira, sous la souris.
        let next_is_point = matches!(self.want(&vals), Want::Point);
        if hovered && !self.picks.is_empty() && next_is_point && self.tool != Move {
            let mut tmp = g.clone();
            let extra = match hover.filter(|&i| matches!(vals[i], Val::Point(_))) {
                Some(i) => i,
                None => {
                    tmp.items.push(Item {
                        def: Def::Free {
                            p: tmp.unmap(local, self.snap),
                        },
                        name: String::new(),
                        hidden: false,
                        color: None,
                    });
                    tmp.items.len() - 1
                }
            };
            let tv = tmp.solve();
            if self.tool == Polygon {
                let mut pts: Vec<Pos2> = self
                    .picks
                    .iter()
                    .chain([&extra])
                    .filter_map(|&i| tv.get(i).and_then(Val::point))
                    .map(|q| screen(tmp.map(q)))
                    .collect();
                if pts.len() >= 3 {
                    pts.push(pts[0]);
                }
                p.extend(Shape::dashed_line(&pts, Stroke::new(1.5, theme::ORANGE), 6., 4.));
            } else {
                let mut picks = self.picks.clone();
                picks.push(extra);
                if let Some(def) = self.build(&tmp, &tv, &picks, local) {
                    tmp.items.push(Item {
                        def,
                        name: String::new(),
                        hidden: false,
                        color: None,
                    });
                    let tv = tmp.solve();
                    let last = tmp.items.len() - 1;
                    let mut marks = vec![];
                    tmp.item_marks(&tv, last, &mut marks);
                    if let Some(q) = tv[last].point() {
                        marks.push(geometry::Mark::Dot(tmp.map(q), 4.5, geometry::PURPLE, true));
                    }
                    draw_marks(p, &marks, screen, k, 0.45);
                }
            }
        }
    }

    fn canvas(&mut self, ui: &mut Ui, w: f32, available_height: f32) {
        let k = (w / SIZE.x).min(available_height.max(215.) / SIZE.y);
        let (outer, resp) =
            ui.allocate_exact_size(vec2(w, SIZE.y * k), egui::Sense::click_and_drag());
        let rect = Rect::from_center_size(outer.center(), SIZE * k);
        let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        p.rect_filled(rect, 8., Color32::WHITE);
        let screen = |q: Pos2| rect.min + q.to_vec2() * k;
        let pos = ui.input(|i| i.pointer.interact_pos()).unwrap_or(rect.min);
        let pt = ((pos.clamp(rect.min, rect.max) - rect.min) / k).to_pos2();
        let press =
            rect.contains(pos) && resp.hovered() && ui.input(|i| i.pointer.primary_pressed());
        let down = ui.input(|i| i.pointer.primary_down());
        if !down {
            self.drag = None;
        }
        if let Draft::Graph(slot) = &mut self.draft {
            let mut g = std::mem::take(slot);
            self.graph_canvas(ui, &p, rect, k, &resp, pos, press, down, &mut g);
            if let Draft::Graph(slot) = &mut self.draft {
                *slot = g;
            }
        } else {
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
            }
            match &mut self.draft {
                Draft::Graph(_) => {}
            Draft::Pen(path, shape) => {
                for x in 1..30 {
                    for y in 1..18 {
                        p.circle_filled(
                            screen(pos2(24. * x as f32, 24. * y as f32)),
                            1.,
                            theme::BORDER_STRONG,
                        );
                    }
                }
                let xy = |q: Pos2| screen((q.to_vec2() * SIZE).to_pos2());
                let anchor = |n: [f32; 4]| xy(pos2(n[0], n[1]));
                let handle = |n: [f32; 4], sign: i8| {
                    xy(pos2(n[0] + n[2] * sign as f32, n[1] + n[3] * sign as f32))
                };
                let mut q = pt.to_vec2();
                if self.snap {
                    q.x = (q.x / 24.).round() * 24.;
                    q.y = (q.y / 24.).round() * 24.;
                }
                q = vec2(q.x / SIZE.x, q.y / SIZE.y);
                if press {
                    let tangent = self.selected.and_then(|i| {
                        let n = *path.nodes.get(i)?;
                        if (anchor(n) - handle(n, 1)).length() < 7. {
                            return None;
                        }
                        [-1, 1]
                            .into_iter()
                            .find(|&s| handle(n, s).distance(pos) < 9.)
                            .map(|sign| (i, sign))
                    });
                    if let Some(h) = tangent {
                        self.drag = Some(h);
                    } else if let Some(i) = path
                        .nodes
                        .iter()
                        .position(|&n| anchor(n).distance(pos) < 10.)
                    {
                        if i == 0 && !self.moving && !path.closed && path.nodes.len() >= 3 {
                            path.closed = true;
                        } else {
                            self.drag = Some((i, 0));
                        }
                        self.selected = Some(i);
                    } else if !self.moving && !path.closed && path.nodes.len() < 64 {
                        let i = path.nodes.len();
                        path.nodes.push([q.x, q.y, 0., 0.]);
                        self.selected = Some(i);
                        self.drag = Some((i, 1));
                    } else {
                        self.selected = None;
                    }
                }
                if down && !press {
                    if let Some((i, sign)) = self.drag {
                        if let Some(n) = path.nodes.get_mut(i) {
                            if sign == 0 {
                                n[0] = q.x;
                                n[1] = q.y;
                            } else {
                                n[2] = (q.x - n[0]) * sign as f32;
                                n[3] = (q.y - n[1]) * sign as f32;
                            }
                        }
                    }
                }
                let mut pts: Vec<_> = path.samples().into_iter().map(xy).collect();
                if path.closed && pts.len() >= 4 {
                    if let Some(fill) = shape.fill {
                        pts.pop();
                        let mut mesh = egui::Mesh::default();
                        for q in &pts {
                            mesh.colored_vertex(*q, fill.to_egui());
                        }
                        for [a, b, c] in crate::geom::triangulate(&pts) {
                            mesh.add_triangle(a, b, c);
                        }
                        p.add(egui::Shape::mesh(mesh));
                        pts.push(pts[0]);
                    }
                }
                if pts.len() > 1 {
                    let col = shape.stroke.map(Rgba::to_egui).unwrap_or(theme::MUTED);
                    p.add(egui::Shape::line(
                        pts,
                        Stroke::new(shape.stroke_width * k, col),
                    ));
                }
                if !path.closed && !self.moving && !down && resp.hovered() {
                    if let Some(&last) = path.nodes.last() {
                        p.line_segment([anchor(last), pos], Stroke::new(1., theme::MUTED));
                    }
                }
                for (i, &node) in path.nodes.iter().enumerate() {
                    let selected = Some(i) == self.selected;
                    if selected && handle(node, 1).distance(anchor(node)) > 5. {
                        p.line_segment(
                            [handle(node, -1), handle(node, 1)],
                            Stroke::new(1., theme::ORANGE),
                        );
                        for side in [-1, 1] {
                            p.circle_filled(handle(node, side), 5., theme::ORANGE);
                        }
                    }
                    p.circle(
                        anchor(node),
                        if i == 0 { 6. } else { 5. },
                        if selected {
                            theme::ORANGE
                        } else {
                            Color32::WHITE
                        },
                        Stroke::new(2., theme::ORANGE),
                    );
                }
            }
        }
        }
        p.rect_stroke(
            rect,
            8.,
            Stroke::new(1., theme::BORDER),
            egui::StrokeKind::Inside,
        );
    }

    #[cfg(test)]
    fn click_world(&mut self, q: geometry::P) {
        if let Draft::Graph(slot) = &mut self.draft {
            let mut g = std::mem::take(slot);
            let pos = g.map(q);
            self.click(&mut g, pos);
            if let Draft::Graph(slot) = &mut self.draft {
                *slot = g;
            }
        }
    }
}

/// Dessine le tracé d'une figure sur la planche (`alpha` < 1 pour un aperçu).
fn draw_marks(p: &Painter, marks: &[geometry::Mark], screen: impl Fn(Pos2) -> Pos2, k: f32, alpha: f32) {
    use geometry::Mark::*;
    let col = |c: u32| geometry::color(c).gamma_multiply(alpha);
    for mark in marks {
        match mark {
            Path(pts, c, sz) => {
                p.add(Shape::line(
                    pts.iter().map(|&q| screen(q)).collect(),
                    Stroke::new(sz * k, col(*c)),
                ));
            }
            Dashed(pts, c, sz) => {
                let pts: Vec<Pos2> = pts.iter().map(|&q| screen(q)).collect();
                p.extend(Shape::dashed_line(&pts, Stroke::new(sz * k, col(*c)), 6. * k, 5. * k));
            }
            Fill(pts, c, a) => {
                let pts: Vec<Pos2> = pts.iter().map(|&q| screen(q)).collect();
                let fill = geometry::color(*c).gamma_multiply(*a as f32 / 255. * alpha);
                let mut mesh = egui::Mesh::default();
                for q in &pts {
                    mesh.colored_vertex(*q, fill);
                }
                for [a, b, c] in crate::geom::triangulate(&pts) {
                    mesh.add_triangle(a, b, c);
                }
                p.add(Shape::mesh(mesh));
            }
            Dot(q, r, c, fill) => {
                p.circle(
                    screen(*q),
                    r * k,
                    if *fill { col(*c) } else { Color32::TRANSPARENT },
                    Stroke::new(2. * k, col(*c)),
                );
            }
            Text(q, t, c) => {
                if !matches!(*c, crate::repere::LABEL | crate::repere::AXIS) {
                    let width = t.chars().count() as f32 * 8.5 + 6.;
                    p.rect_filled(
                        Rect::from_center_size(screen(*q), vec2(width, 17.) * k),
                        3.,
                        Color32::from_white_alpha((235. * alpha) as u8),
                    );
                }
                p.text(
                    screen(*q),
                    Align2::CENTER_CENTER,
                    t,
                    theme::semibold(14. * k),
                    col(*c),
                );
            }
        }
    }
}

/// Une formule de la fiche à ouvrir dans la géométrie (demandée depuis un menu).
pub fn request_formula(ctx: &egui::Context, latex: &str) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("geometry-open-formula"), latex.to_string()));
}
/// Des points de données à ouvrir dans la géométrie.
pub fn request_points(ctx: &egui::Context, pts: Vec<[f64; 2]>) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("geometry-open-points"), pts));
}
/// Ouvre la géométrie si un autre outil l'a demandé.
pub fn take_request(ctx: &egui::Context) -> Option<Studio> {
    let latex: Option<String> =
        ctx.data_mut(|d| d.remove_temp(egui::Id::new("geometry-open-formula")));
    if let Some(l) = latex {
        return Some(Studio::formula(&l));
    }
    let pts: Option<Vec<[f64; 2]>> =
        ctx.data_mut(|d| d.remove_temp(egui::Id::new("geometry-open-points")));
    pts.map(|p| Studio::points(&p))
}

pub fn show(ctx: &egui::Context, slot: &mut Option<Studio>, ed: &mut Editor, now: f64) {
    if let Some(st) = take_request(ctx) {
        *slot = Some(st);
    }
    let Some(st) = slot else { return };
    let mut close = false;
    let mut save = false;
    let graph = matches!(st.draft, Draft::Graph(_));
    let area = ctx.content_rect().size();
    let w = (area.x - 64.)
        .min(930.)
        .min(((area.y - 245.) * SIZE.x / SIZE.y).max(490.))
        .max(260.);
    let modal = egui::Modal::new(egui::Id::new("workyt-studio")).frame(
        egui::Frame::popup(&ctx.global_style())
            .corner_radius(18)
            .inner_margin(18),
    );
    st.keys(ctx);
    modal.show(ctx,|ui|{
        ui.set_width(w);
        ui.horizontal_wrapped(|ui|{
            ui.label(egui::RichText::new(if graph {"Géométrie dynamique"} else {"Plume vectorielle"}).font(theme::bold(20.)));
            if ui.add_enabled_ui(!st.undo.is_empty(),|ui|widgets::icon_btn(ui,ph::ARROW_COUNTER_CLOCKWISE,"Annuler (Ctrl+Z)",false)).inner.clicked() {st.history(false);}
            if ui.add_enabled_ui(!st.redo.is_empty(),|ui|widgets::icon_btn(ui,ph::ARROW_CLOCKWISE,"Rétablir",false)).inner.clicked() {st.history(true);}
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|close=widgets::icon_btn(ui,ph::X,"Fermer sans modifier",false).clicked());
        });
        if !ctx.egui_wants_keyboard_input() && ui.input_mut(|i|i.consume_key(egui::Modifiers::COMMAND,egui::Key::Z)){st.history(false);}
        let before=st.draft.clone();
        egui::ScrollArea::vertical().max_height((area.y-170.).max(100.)).auto_shrink([false,true]).show(ui, |ui| {
            ui.set_width(w);
            let top = ui.cursor().top();
            st.controls(ui);
            ui.add_space(6.);
            let help=match &st.draft {
                Draft::Pen(p,_) if p.closed=>"Déplace les points et les poignées orange. Désactive Fermer pour prolonger le tracé.".to_string(),
                Draft::Pen(_,_)=>"Clique pour un angle, clique et glisse pour une courbe. Rejoins le premier point pour fermer.".to_string(),
                Draft::Graph(g)=>st.help(&g.solve()),
            };
            ui.label(egui::RichText::new(help).size(12.).color(theme::INK2));
            ui.add_space(6.);
            let remaining=area.y-182.-(ui.cursor().top()-top);
            st.canvas(ui,w,remaining);
        });
        let down=ui.input(|i|i.pointer.primary_down()||i.pointer.secondary_down());
        // Zoomer ou déplacer le repère ne compte pas comme une modification à annuler.
        let changed = match (&before, &st.draft) {
            (Draft::Graph(a), Draft::Graph(b)) => {
                let mut a = a.clone();
                a.center = b.center;
                a.scale = b.scale;
                a != *b
            }
            _ => before != st.draft,
        };
        if changed {
            if !st.gesture {
                if st.undo.len()>=80 {st.undo.remove(0);}
                st.undo.push(before); st.redo.clear();
            }
            st.gesture=down;
        }
        if !down {st.gesture=false;}
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            let valid=st.valid();
            let label=if st.target.is_some() {"Appliquer"} else {"Insérer dans la fiche"};
            save=ui.add_enabled_ui(valid,|ui|widgets::primary(ui,ph::CHECK,label)).inner.clicked();
            close|=widgets::ghost(ui,ph::X,"Annuler").clicked();
            if let Draft::Pen(p,_) = &st.draft {ui.label(format!("{} / 64 points",p.nodes.len()));}
            if let Draft::Graph(g) = &st.draft {ui.label(egui::RichText::new(format!("{} / {} objets",g.items.len(),geometry::MAX_ITEMS)).color(theme::MUTED));}
        });
    });
    if let Some(latex) = st.formula.take() {
        insert_formula(ed, &latex, now);
    }
    if save {
        st.insert(ed, now);
    }
    if save || close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *slot = None;
    }
}

/// Dépose une formule (équation d'une droite, d'un cercle, coordonnées…) dans la fiche.
fn insert_formula(ed: &mut Editor, latex: &str, now: f64) {
    let src = crate::math::to_wk(&crate::math::parse(latex));
    ed.add(
        Element::new(
            0.,
            0.,
            260.,
            48.,
            Kind::Math(MathProps {
                src,
                size: 22.,
                color: Rgba::hex(crate::repere::INK),
            }),
        ),
        now,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton};

    #[test]
    fn pen_and_graph_are_editable_after_save_and_undo() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        let painter = egui::Painter::new(ctx, egui::LayerId::background(), Rect::EVERYTHING);
        for pen in [true, false] {
            let mut ed = Editor::new(Document::new("", 794., 1123.), None);
            let st = Studio::demo(pen);
            assert!(st.valid());
            st.insert(&mut ed, 1.);
            assert_eq!(ed.doc.pages[0].elements.len(), 1);
            let json = ed.doc.to_json();
            let doc = Document::from_json(&json).unwrap();
            let e = &doc.pages[0].elements[0];
            let svg = crate::export::page_svg(&painter, &doc, &doc.pages[0], false);
            assert!(crate::art::rasterize_with_fonts(&svg, 800).is_some());
            let mut edit = if pen {
                assert!(svg.contains(" C"));
                Studio::pen(Some(e))
            } else {
                assert!(svg.contains("<polygon"));
                Studio::graph(Some(e))
            };
            match &mut edit.draft {
                Draft::Pen(path, _) => path.nodes[1][0] += 0.02,
                Draft::Graph(g) => g.items[0].def = Def::Free { p: [0., 1.] },
            }
            assert!(edit.valid());
            edit.insert(&mut ed, 2.);
            assert_eq!(ed.doc.pages[0].elements.len(), 1);
            assert_ne!(ed.doc.to_json(), json);
            ed.undo(3.);
            assert_eq!(ed.doc.to_json(), json);
        }
    }

    #[test]
    fn pointer_creates_a_curve_closes_it_and_moves_points() {
        let ctx = egui::Context::default();
        let mut time = 0.;
        let mut frame = |st: &mut Studio, events| {
            time += 0.1;
            let input = egui::RawInput {
                time: Some(time),
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 650.))),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| st.canvas(ui, 720., 432.))
                .textures_delta
                .clear();
        };
        let mut st = Studio::pen(None);
        frame(&mut st, vec![]);
        let mut drag = |st: &mut Studio, a, b| {
            let click = |pos, pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(st, vec![Event::PointerMoved(a)]);
            frame(st, vec![click(a, true)]);
            frame(st, vec![Event::PointerMoved(b)]);
            frame(st, vec![click(b, false)]);
        };
        let a = pos2(70., 300.);
        let b = pos2(310., 100.);
        let c = pos2(600., 300.);
        drag(&mut st, a, a);
        drag(&mut st, b, b + vec2(75., 0.));
        drag(&mut st, c, c);
        drag(&mut st, a, a);
        let Draft::Pen(path, _) = &st.draft else {
            panic!()
        };
        assert_eq!(path.nodes.len(), 3);
        assert!(path.closed && path.nodes[1][2] > 0.05 && st.valid());
        let mut st = Studio::graph(None);
        let point = Plane::example().map([-4., -2.]);
        drag(&mut st, point, point + vec2(36., 0.));
        let Draft::Graph(g) = &st.draft else { panic!() };
        assert_eq!(g.items.len(), 5);
        assert_eq!(g.items[0].def, Def::Free { p: [-3., -2.] });
    }

    #[test]
    fn tools_build_dependent_constructions() {
        let mut st = Studio::new(Draft::Graph(Plane::default()), None);
        st.set_tool(Segment);
        st.click_world([0., 0.]);
        assert_eq!(st.picks.len(), 1);
        st.click_world([4., 0.]);
        let g = |st: &Studio| match &st.draft {
            Draft::Graph(g) => g.clone(),
            _ => unreachable!(),
        };
        assert_eq!(g(&st).items.len(), 3);
        assert!(st.picks.is_empty());
        // Perpendiculaire : la droite d'abord, puis un point libre.
        st.set_tool(Perp);
        st.click_world([2., 0.]);
        st.click_world([1., 3.]);
        let plane = g(&st);
        assert!(matches!(plane.items[4].def, Def::Perp { p: 3, l: 2 }));
        // Intersection au croisement, d'un seul clic.
        st.set_tool(Intersect);
        st.click_world([1., 0.]);
        let plane = g(&st);
        let vals = plane.solve();
        assert_eq!(vals[5].point(), Some([1., 0.]));
        // Un point cliqué sur le segment est un point sur objet.
        st.set_tool(Point);
        st.click_world([3., 0.1]);
        assert!(matches!(g(&st).items[6].def, Def::On { of: 2, .. }));
        // Symétrie centrale du segment par rapport au point (1 ; 3).
        st.set_tool(Center);
        st.click_world([0.5, 0.]);
        st.click_world([1., 3.]);
        let plane = g(&st);
        assert!(matches!(plane.items[7].def, Def::Image { of: 2, .. }));
        assert!(matches!(plane.solve()[7], Val::Line { p, .. } if p == [2., 6.]));
        // Polygone fermé en recliquant le premier sommet.
        st.set_tool(Polygon);
        for q in [[0., 0.], [4., 0.], [1., 3.], [0., 0.]] {
            st.click_world(q);
        }
        assert!(matches!(&g(&st).items.last().unwrap().def, Def::Polygon { v } if v.len() == 3));
        // Échap annule le choix en cours.
        st.set_tool(Circle);
        st.click_world([0., 0.]);
        assert_eq!(st.picks.len(), 1);
        let ctx = egui::Context::default();
        ctx.begin_pass(egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        });
        st.keys(&ctx);
        ctx.end_pass().textures_delta.clear();
        assert!(st.picks.is_empty() && st.tool == Circle);
    }

    #[test]
    fn amounts_accept_numbers_and_sliders() {
        assert_eq!(parse_amount("2,5"), Some(Amount::Value(2.5)));
        assert_eq!(parse_amount("k"), Some(Amount::Param("k".into())));
        assert_eq!(parse_amount("x"), None);
        assert_eq!(parse_amount(""), None);
    }

    #[test]
    fn typing_an_equation_gives_the_right_object() {
        let g = Plane::default();
        assert!(matches!(typed_object(&g, "x = 3"), Some(Def::Equation { .. })));
        assert!(matches!(typed_object(&g, "x^2+y^2=4"), Some(Def::Equation { .. })));
        assert!(matches!(typed_object(&g, "y=2x+1"), Some(Def::Equation { .. })));
        assert!(matches!(typed_object(&g, "f(x)=2x+1"), Some(Def::Curve { .. })));
        assert!(matches!(typed_object(&g, "sin(x)"), Some(Def::Curve { .. })));
        assert!(matches!(typed_object(&g, "x^2"), Some(Def::Curve { .. })));
        assert!(typed_object(&g, "x^2+2y^2=4").is_none());
        assert!(typed_object(&g, "").is_none());
    }
}
