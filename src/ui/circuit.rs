//! Élément « Circuit » : un schéma électrique posé dans la fiche, calculé en direct.
//!
//! - dessin : `circuit::svg_body` avec la solution (lampes allumées, valeurs, flèches du
//!   courant), dans une carte blanche dont le cadre suit le contenu ;
//! - édition (circuit sélectionné) : palette des composants, outil Fil, sélection d'une pièce
//!   pour la tourner (R), la déplacer ou la supprimer, clic sur un interrupteur ;
//! - panneau « Circuits » : paramètres de la pièce, bilan d'énergie, exemples.

use super::widgets;
use crate::art::ArtCache;
use crate::circuit::{self, Circuit, Composant, Point, Unite};
use crate::editor::Editor;
use crate::model::*;
use crate::theme;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, Key, Modifiers, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui,
};
use egui_phosphor::regular as ph;
use std::fmt::Write as _;
use std::hash::{Hash, Hasher};

// ---------------------------------------------------------------------------------------------
// Cadrage : la partie de la grille montrée par l'élément
// ---------------------------------------------------------------------------------------------

/// Fenêtre de grille montrée (en cases).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vue {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Vue {
    pub fn largeur(&self) -> f32 {
        self.x1 - self.x0
    }
    pub fn hauteur(&self) -> f32 {
        self.y1 - self.y0
    }
}

/// Le contenu, plus la place des étiquettes (noms d'un côté, valeurs de l'autre).
pub fn vue(c: &Circuit) -> Vue {
    let mut pts: Vec<Point> = c.wires.iter().flat_map(|w| [w.a, w.b]).collect();
    pts.extend(c.parts.iter().flat_map(|p| p.bornes()));
    if pts.is_empty() {
        return Vue {
            x0: -1.0,
            y0: -1.0,
            x1: 9.0,
            y1: 5.0,
        };
    }
    let f = |v: i32| v as f32;
    let mut x0 = pts.iter().map(|p| f(p.x)).fold(f32::MAX, f32::min) - 1.4;
    let mut y0 = pts.iter().map(|p| f(p.y)).fold(f32::MAX, f32::min) - 1.2;
    let mut x1 = pts.iter().map(|p| f(p.x)).fold(f32::MIN, f32::max) + 1.2;
    let mut y1 = pts.iter().map(|p| f(p.y)).fold(f32::MIN, f32::max) + 1.2;
    for p in &c.parts {
        let (cx, cy) = p.centre();
        if (p.rot / 90) % 2 == 1 {
            // Verticale : valeurs à droite, nom à gauche.
            x1 = x1.max(cx + 3.0);
            x0 = x0.min(cx - 1.5);
        } else {
            y1 = y1.max(cy + 1.95);
            y0 = y0.min(cy - 1.2);
        }
    }
    // Taille minimale : on centre le contenu.
    let (mw, mh) = (8.0, 5.0);
    if x1 - x0 < mw {
        let d = (mw - (x1 - x0)) / 2.0;
        x0 -= d;
        x1 += d;
    }
    if y1 - y0 < mh {
        let d = (mh - (y1 - y0)) / 2.0;
        y0 -= d;
        y1 += d;
    }
    Vue { x0, y0, x1, y1 }
}

/// Taille d'une case (px de page) pour un élément large de `w`.
pub fn case(c: &Circuit, w: f32) -> f32 {
    w / vue(c).largeur()
}

/// Hauteur naturelle de l'élément.
pub fn hauteur(c: &Circuit, w: f32) -> f32 {
    let v = vue(c);
    w * v.hauteur() / v.largeur()
}

// ---------------------------------------------------------------------------------------------
// Dessin
// ---------------------------------------------------------------------------------------------

pub fn svg(c: &Circuit, w: f32, h: f32) -> String {
    let mut s = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.1}" height="{h:.1}" viewBox="0 0 {w:.1} {h:.1}">"#
    );
    body(&mut s, c, w, h);
    s.push_str("</svg>");
    s
}

const LARGEUR: f32 = 520.0;

pub fn body(s: &mut String, c: &Circuit, w: f32, h: f32) {
    let v = vue(c);
    let cell = LARGEUR / v.largeur();
    let k = w.max(0.01) / LARGEUR;
    let _ = write!(s, r#"<g transform="scale({k})">"#);
    let sol = circuit::resoudre(c);
    let _ = write!(
        s,
        r##"<rect x="0.5" y="0.5" width="{:.1}" height="{:.1}" rx="18" fill="#FFFFFF" stroke="#1A1512" stroke-opacity="0.09"/>"##,
        LARGEUR - 1.0,
        h / k - 1.0
    );
    let _ = write!(
        s,
        r#"<g transform="translate({:.2} {:.2})">"#,
        -v.x0 * cell,
        -v.y0 * cell
    );
    s.push_str(&circuit::svg_body(c, Some(&sol), cell));
    s.push_str("</g></g>");
}

pub fn key(c: &Circuit, w: f32) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_string(c).unwrap_or_default().hash(&mut h);
    w.to_bits().hash(&mut h);
    h.finish()
}

/// Un fusible qui fond reste fondu : on recopie l'état calculé dans le modèle.
pub fn maj(c: &mut Circuit) {
    let sol = circuit::resoudre(c);
    for (p, r) in c.parts.iter_mut().zip(&sol.pieces) {
        if let Composant::Fusible { fondu, .. } = &mut p.composant {
            if r.fondu && !*fondu {
                *fondu = true;
            }
        }
    }
}

pub fn new_element(mut c: Circuit) -> Element {
    c.completer_noms();
    maj(&mut c);
    let w = LARGEUR;
    let h = hauteur(&c, w);
    Element::new(0.0, 0.0, w, h, Kind::Circuit(c))
}

/// Circuit d'exemple (démo et captures).
pub fn demo(which: &str) -> Element {
    new_element(circuit::exemple(which).unwrap_or_else(|| circuit::exemple("serie").unwrap()))
}

// ---------------------------------------------------------------------------------------------
// Édition à la souris
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Outil {
    Selection,
    Fil,
    Poser(Composant),
}

#[derive(Clone, Debug)]
pub struct Glisse {
    piece: usize,
    depart: Point,
    orig: (i32, i32),
    bouge: bool,
}

#[derive(Clone, Debug)]
pub struct Edit {
    pub id: u64,
    pub outil: Outil,
    /// Orientation de la prochaine pièce posée.
    pub rot: u16,
    pub piece: Option<usize>,
    pub fil: Option<usize>,
    /// Début du fil en cours de tracé.
    pub trace: Option<Point>,
    pub glisse: Option<Glisse>,
    pub survol: Option<Point>,
}

impl Edit {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            outil: Outil::Selection,
            rot: 0,
            piece: None,
            fil: None,
            trace: None,
            glisse: None,
            survol: None,
        }
    }
}

/// Passage grille ↔ écran pour un élément circuit.
struct Repere {
    origin: Pos2,
    cell: f32,
    v: Vue,
}

impl Repere {
    fn new(ed: &Editor, e: &Element, c: &Circuit) -> Option<Self> {
        let (pi, _) = ed.doc.locate(e.id)?;
        let view = ed.page_view(pi);
        let v = vue(c);
        let cell = e.w / v.largeur() * view.zoom;
        Some(Self {
            origin: view.to_screen(pos2(e.x, e.y)),
            cell,
            v,
        })
    }
    fn ecran(&self, gx: f32, gy: f32) -> Pos2 {
        self.origin + vec2((gx - self.v.x0) * self.cell, (gy - self.v.y0) * self.cell)
    }
    fn grille(&self, p: Pos2) -> (f32, f32) {
        let d = p - self.origin;
        (d.x / self.cell + self.v.x0, d.y / self.cell + self.v.y0)
    }
    fn point(&self, p: Pos2) -> Point {
        let (x, y) = self.grille(p);
        Point::new(x.round() as i32, y.round() as i32)
    }
}

fn dist_seg(p: (f32, f32), a: Point, b: Point) -> f32 {
    let (ax, ay, bx, by) = (a.x as f32, a.y as f32, b.x as f32, b.y as f32);
    let (dx, dy) = (bx - ax, by - ay);
    let l2 = dx * dx + dy * dy;
    let t = if l2 < 1e-6 {
        0.0
    } else {
        (((p.0 - ax) * dx + (p.1 - ay) * dy) / l2).clamp(0.0, 1.0)
    };
    ((p.0 - ax - t * dx).powi(2) + (p.1 - ay - t * dy).powi(2)).sqrt()
}

fn piece_sous(c: &Circuit, g: (f32, f32)) -> Option<usize> {
    c.parts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let [a, b] = p.bornes();
            (i, dist_seg(g, a, b))
        })
        .filter(|x| x.1 < 0.42)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|x| x.0)
}

fn fil_sous(c: &Circuit, g: (f32, f32)) -> Option<usize> {
    c.wires
        .iter()
        .enumerate()
        .map(|(i, w)| (i, dist_seg(g, w.a, w.b)))
        .filter(|x| x.1 < 0.22)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|x| x.0)
}

fn with_circuit(
    ed: &mut Editor,
    id: u64,
    now: f64,
    checkpoint: bool,
    f: impl FnOnce(&mut Circuit),
) {
    if checkpoint {
        ed.checkpoint();
    }
    if let Some(Element {
        kind: Kind::Circuit(c),
        ..
    }) = ed.doc.get_mut(id)
    {
        f(c);
        maj(c);
    }
    ed.touched(now);
}

fn circuit_of(ed: &Editor, id: u64) -> Option<(Element, Circuit)> {
    match ed.doc.get(id) {
        Some(
            e @ Element {
                kind: Kind::Circuit(c),
                ..
            },
        ) => Some((e.clone(), c.clone())),
        _ => None,
    }
}

/// Souris sur un circuit. Rend `true` quand l'événement est pris.
#[allow(clippy::too_many_arguments)]
pub fn pointer(
    ed: &mut Editor,
    ui: &Ui,
    pos: Pos2,
    ok: bool,
    pressed: bool,
    down: bool,
    released: bool,
    now: f64,
) -> bool {
    let Some(mut ce) = ed.circuit_edit.clone() else {
        // Sans édition en cours : un clic sur un interrupteur l'ouvre ou le ferme quand même.
        if pressed && ok {
            return clic_interrupteur(ed, pos, now);
        }
        return false;
    };
    let Some((e, c)) = circuit_of(ed, ce.id) else {
        ed.circuit_edit = None;
        return false;
    };
    if e.rotation != 0.0 {
        return false;
    }
    let Some(rep) = Repere::new(ed, &e, &c) else {
        return false;
    };
    let screen_rect = Rect::from_min_size(
        rep.origin,
        vec2(rep.v.largeur() * rep.cell, rep.v.hauteur() * rep.cell),
    );
    let inside = ok && screen_rect.contains(pos);
    let g = rep.grille(pos);
    let pt = rep.point(pos);
    let mut pris = false;

    if released {
        if let Some(a) = ce.trace.take() {
            if pt != a {
                with_circuit(ed, ce.id, now, true, |c| {
                    if a.x == pt.x || a.y == pt.y {
                        c.relier(a, pt);
                    } else {
                        c.relier_chemin(&[a, Point::new(pt.x, a.y), pt]);
                    }
                });
            }
            pris = true;
        }
        if let Some(gl) = ce.glisse.take() {
            if !gl.bouge {
                if let Some(Composant::Interrupteur { ferme }) =
                    c.parts.get(gl.piece).map(|p| p.composant.clone())
                {
                    with_circuit(ed, ce.id, now, true, |c| {
                        c.parts[gl.piece].composant = Composant::Interrupteur { ferme: !ferme }
                    });
                }
            }
            pris = true;
        }
    }
    ce.survol = inside.then_some(pt);
    if down {
        if let Some(gl) = ce.glisse.as_mut() {
            let (nx, ny) = (
                gl.orig.0 + pt.x - gl.depart.x,
                gl.orig.1 + pt.y - gl.depart.y,
            );
            let cur = c.parts.get(gl.piece).map(|p| (p.x, p.y));
            if cur.is_some_and(|q| q != (nx, ny)) {
                let first = !gl.bouge;
                gl.bouge = true;
                let k = gl.piece;
                with_circuit(ed, ce.id, now, first, |c| {
                    c.parts[k].x = nx;
                    c.parts[k].y = ny;
                });
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            ed.circuit_edit = Some(ce);
            return true;
        }
    }
    if inside {
        match &ce.outil {
            Outil::Fil | Outil::Poser(_) => ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair),
            Outil::Selection => {
                if piece_sous(&c, g).is_some() || fil_sous(&c, g).is_some() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
        }
    }
    if pressed && inside {
        match ce.outil.clone() {
            Outil::Poser(comp) => {
                let rot = ce.rot;
                let mut idx = 0;
                with_circuit(ed, ce.id, now, true, |c| {
                    idx = c.ajouter(comp, pt.x, pt.y, rot)
                });
                ce.piece = Some(idx);
                ce.fil = None;
                pris = true;
            }
            Outil::Fil => {
                ce.trace = Some(pt);
                pris = true;
            }
            Outil::Selection => {
                if let Some(i) = piece_sous(&c, g) {
                    ce.piece = Some(i);
                    ce.fil = None;
                    ce.glisse = Some(Glisse {
                        piece: i,
                        depart: pt,
                        orig: (c.parts[i].x, c.parts[i].y),
                        bouge: false,
                    });
                    pris = true;
                } else if let Some(i) = fil_sous(&c, g) {
                    ce.fil = Some(i);
                    ce.piece = None;
                    pris = true;
                } else {
                    ce.piece = None;
                    ce.fil = None;
                }
            }
        }
    }
    let outil_actif = inside && !matches!(ce.outil, Outil::Selection);
    pris |= ce.trace.is_some() || outil_actif;
    ed.circuit_edit = Some(ce);
    pris
}

fn clic_interrupteur(ed: &mut Editor, pos: Pos2, now: f64) -> bool {
    for (pi, page) in ed.doc.pages.iter().enumerate() {
        let v = ed.page_view(pi);
        let pp = v.to_page(pos);
        for e in page.elements.iter().rev() {
            if !e.hit(pp, 0.0) {
                continue;
            }
            let Kind::Circuit(c) = &e.kind else {
                return false;
            };
            if e.rotation != 0.0 || e.locked {
                return false;
            }
            let Some(rep) = Repere::new(ed, e, c) else {
                return false;
            };
            let g = rep.grille(pos);
            let Some(i) = piece_sous(c, g) else {
                return false;
            };
            let Composant::Interrupteur { ferme } = c.parts[i].composant else {
                return false;
            };
            let id = e.id;
            with_circuit(ed, id, now, true, |c| {
                c.parts[i].composant = Composant::Interrupteur { ferme: !ferme }
            });
            ed.sel = vec![id];
            let mut ce = Edit::new(id);
            ce.piece = Some(i);
            ed.circuit_edit = Some(ce);
            return true;
        }
    }
    false
}

/// Touches de l'édition : R tourne, Suppr supprime, Échap annule.
pub fn keys(ed: &mut Editor, ui: &Ui, now: f64) {
    let Some(mut ce) = ed.circuit_edit.clone() else {
        return;
    };
    if ed.keyboard_blocked || ui.ctx().memory(|m| m.focused().is_some()) {
        return;
    }
    if !ed.sel.contains(&ce.id) {
        return;
    }
    let ctx = ui.ctx();
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::R)) {
        tourner(ed, &mut ce, now);
    }
    if ce.piece.is_some() || ce.fil.is_some() {
        let del = ctx.input_mut(|i| {
            i.consume_key(Modifiers::NONE, Key::Delete)
                || i.consume_key(Modifiers::NONE, Key::Backspace)
        });
        if del {
            supprimer(ed, &mut ce, now);
        }
    }
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        if ce.trace.is_some() {
            ce.trace = None;
        } else if ce.outil != Outil::Selection {
            ce.outil = Outil::Selection;
        } else if ce.piece.is_some() || ce.fil.is_some() {
            ce.piece = None;
            ce.fil = None;
        } else {
            ed.sel.clear();
        }
    }
    ed.circuit_edit = Some(ce);
}

fn tourner(ed: &mut Editor, ce: &mut Edit, now: f64) {
    match (ce.piece, &ce.outil) {
        (_, Outil::Poser(_)) => ce.rot = (ce.rot + 90) % 360,
        (Some(i), _) => with_circuit(ed, ce.id, now, true, |c| {
            if let Some(p) = c.parts.get_mut(i) {
                p.rot = (p.rot + 90) % 360;
            }
        }),
        _ => ce.rot = (ce.rot + 90) % 360,
    }
}

fn supprimer(ed: &mut Editor, ce: &mut Edit, now: f64) {
    if let Some(i) = ce.piece.take() {
        with_circuit(ed, ce.id, now, true, |c| {
            if i < c.parts.len() {
                c.parts.remove(i);
            }
        });
    } else if let Some(i) = ce.fil.take() {
        with_circuit(ed, ce.id, now, true, |c| {
            if i < c.wires.len() {
                c.wires.remove(i);
            }
        });
    }
}

/// Dessine l'aide à l'édition : grille, point survolé, aperçu de la pièce, sélection.
pub fn paint(ed: &Editor, ui: &Ui, painter: &egui::Painter) {
    let Some(ce) = &ed.circuit_edit else { return };
    let Some((e, c)) = circuit_of(ed, ce.id) else {
        return;
    };
    if e.rotation != 0.0 || !ed.sel.contains(&ce.id) {
        return;
    }
    let Some(rep) = Repere::new(ed, &e, &c) else {
        return;
    };
    let r = Rect::from_min_size(
        rep.origin,
        vec2(rep.v.largeur() * rep.cell, rep.v.hauteur() * rep.cell),
    );
    let z = rep.cell / 40.0;
    // Points de grille (discrets).
    if rep.cell > 9.0 {
        let p = painter.with_clip_rect(r.shrink(4.0));
        for gx in rep.v.x0.ceil() as i32..=rep.v.x1.floor() as i32 {
            for gy in rep.v.y0.ceil() as i32..=rep.v.y1.floor() as i32 {
                p.circle_filled(
                    rep.ecran(gx as f32, gy as f32),
                    1.3,
                    theme::INK.gamma_multiply(0.16),
                );
            }
        }
    }
    let orange = theme::ORANGE;
    // Pièce sélectionnée.
    if let Some(p) = ce.piece.and_then(|i| c.parts.get(i)) {
        let [a, b] = p.bornes();
        let (sa, sb) = (
            rep.ecran(a.x as f32, a.y as f32),
            rep.ecran(b.x as f32, b.y as f32),
        );
        let sel = Rect::from_two_pos(sa, sb).expand(rep.cell * 0.48);
        painter.rect_stroke(sel, 8.0, Stroke::new(1.8, orange), StrokeKind::Outside);
        painter.rect_filled(sel, 8.0, theme::ORANGE.gamma_multiply(0.06));
    }
    if let Some(w) = ce.fil.and_then(|i| c.wires.get(i)) {
        painter.line_segment(
            [
                rep.ecran(w.a.x as f32, w.a.y as f32),
                rep.ecran(w.b.x as f32, w.b.y as f32),
            ],
            Stroke::new(6.0, orange.gamma_multiply(0.45)),
        );
    }
    let Some(h) = ce.survol else { return };
    let hp = rep.ecran(h.x as f32, h.y as f32);
    match &ce.outil {
        Outil::Poser(comp) => {
            let (dx, dy) = match (ce.rot / 90) % 4 {
                0 => (1, 0),
                1 => (0, 1),
                2 => (-1, 0),
                _ => (0, -1),
            };
            let b = rep.ecran((h.x + 2 * dx) as f32, (h.y + 2 * dy) as f32);
            painter.line_segment(
                [hp, b],
                Stroke::new(2.0 * z.max(0.6), orange.gamma_multiply(0.7)),
            );
            let m = hp + (b - hp) * 0.5;
            let lab = comp.prefixe();
            let g = painter.layout_no_wrap(
                lab.to_string(),
                theme::bold((11.0 * z.max(0.7)).max(9.0)),
                Color32::WHITE,
            );
            let pill = Rect::from_center_size(m, g.size() + vec2(12.0, 6.0));
            painter.rect_filled(pill, CornerRadius::same(255), orange.gamma_multiply(0.9));
            painter.galley(pill.center() - g.size() * 0.5, g, Color32::WHITE);
            painter.circle(hp, 4.0, Color32::WHITE, Stroke::new(2.0, orange));
            painter.circle(b, 4.0, Color32::WHITE, Stroke::new(2.0, orange));
        }
        Outil::Fil => {
            if let Some(a) = ce.trace {
                let sa = rep.ecran(a.x as f32, a.y as f32);
                let coin = rep.ecran(h.x as f32, a.y as f32);
                let pts = if a.x == h.x || a.y == h.y {
                    vec![sa, hp]
                } else {
                    vec![sa, coin, hp]
                };
                painter.extend(egui::Shape::dashed_line(
                    &pts,
                    Stroke::new(2.0, orange),
                    6.0,
                    4.0,
                ));
                painter.circle(sa, 4.0, Color32::WHITE, Stroke::new(2.0, orange));
            }
            painter.circle(hp, 4.5, Color32::WHITE, Stroke::new(2.0, orange));
        }
        Outil::Selection => {
            let _ = ui;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Panneau « Circuits »
// ---------------------------------------------------------------------------------------------

fn eyebrow(ui: &mut Ui, text: &str) {
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(24.0, 10.0), Sense::hover());
        ui.painter().line_segment(
            [r.left_center(), r.right_center()],
            Stroke::new(1.0, theme::INK.gamma_multiply(0.35)),
        );
        ui.label(
            RichText::new(text.to_uppercase())
                .font(theme::mono(10.5))
                .color(theme::INK.gamma_multiply(0.6)),
        );
    });
    ui.add_space(4.0);
}

/// Un nombre à la française pour les champs (virgule, sans zéros inutiles).
fn fr(v: f64) -> String {
    let s = format!("{:.4}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.replace('.', ",")
}

/// Champ numérique avec unité. Rend `Some(valeur)` quand elle change ; l'historique est pris
/// au début de la saisie.
fn champ(
    ui: &mut Ui,
    ed: &mut Editor,
    label: &str,
    v: f64,
    unite: &str,
    min: f64,
    max: f64,
) -> Option<f64> {
    let mut x = v;
    let mut out = None;
    ui.label(RichText::new(label).size(12.0).color(theme::INK2));
    let speed = (v.abs() * 0.01).max(0.01);
    let resp = ui.add(
        egui::DragValue::new(&mut x)
            .range(min..=max)
            .speed(speed)
            .suffix(format!(" {unite}"))
            .custom_formatter(|n, _| fr(n))
            .custom_parser(|s| {
                s.replace(',', ".")
                    .replace(' ', "")
                    .trim_end_matches(|c: char| c.is_alphabetic() || c == 'Ω')
                    .parse()
                    .ok()
            }),
    );
    if resp.drag_started() || resp.gained_focus() {
        ed.checkpoint();
    }
    if resp.changed() && x != v {
        out = Some(x);
    }
    ui.end_row();
    out
}

fn pictogramme(ui: &mut Ui, art: &mut ArtCache, comp: &Composant, r: Rect) {
    let mut c = Circuit::nouveau();
    c.parts.push(circuit::Part::new(comp.clone(), 0, 0, 0));
    let svg = circuit::svg(&c, None, 20.0);
    let (w, h) = (110.0, 60.0);
    let mut hs = std::collections::hash_map::DefaultHasher::new();
    ("pict", comp.libelle()).hash(&mut hs);
    let px = r.width() * ui.ctx().pixels_per_point();
    if let Some(t) = art.block(ui.ctx(), hs.finish(), w, h, px, || svg) {
        let k = (r.width() / w).min(r.height() / h);
        ui.painter().image(
            t.id(),
            Rect::from_center_size(r.center(), vec2(w, h) * k),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

pub fn panel(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    let selected = (ed.sel.len() == 1)
        .then(|| ed.sel[0])
        .filter(|id| matches!(ed.doc.get(*id).map(|e| &e.kind), Some(Kind::Circuit(_))));
    if ed
        .circuit_edit
        .as_ref()
        .is_some_and(|ce| Some(ce.id) != selected)
    {
        ed.circuit_edit = None;
    }
    match selected {
        Some(id) => {
            if ed.circuit_edit.is_none() {
                ed.circuit_edit = Some(Edit::new(id));
            }
            edit(ui, ed, art, id, now)
        }
        None => gallery(ui, ed, art, now),
    }
}

fn gallery(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    ui.label(RichText::new("Pose des piles, des lampes, des interrupteurs… le circuit se calcule tout seul : intensités, tensions et bilan d'énergie.").color(theme::INK2).size(12.5));
    ui.add_space(8.0);
    if widgets::primary(ui, ph::PLUS, "Circuit vide").clicked() {
        let e = new_element(Circuit::nouveau());
        ed.add(e, now);
    }
    eyebrow(ui, "Exemples");
    let col = (ui.available_width() - 10.0) / 2.0;
    egui::Grid::new("circuits-exemples")
        .spacing(vec2(10.0, 10.0))
        .show(ui, |ui| {
            for (i, (nom, libelle)) in circuit::EXEMPLES.iter().enumerate() {
                let Some(mut c) = circuit::exemple(nom) else {
                    continue;
                };
                c.completer_noms();
                maj(&mut c);
                let w = 400.0;
                let h = hauteur(&c, w);
                let th = col * h / w;
                ui.vertical(|ui| {
                    let (r, resp) =
                        ui.allocate_exact_size(vec2(col, th.min(col * 0.9)), Sense::click());
                    let px = col * ui.ctx().pixels_per_point();
                    let key = key(&c, w);
                    if let Some(t) = art.block(ui.ctx(), key, w, h, px, || svg(&c, w, h)) {
                        let k = (r.width() / w).min(r.height() / h);
                        ui.painter().image(
                            t.id(),
                            Rect::from_center_size(r.center(), vec2(w, h) * k),
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    if resp.hovered() {
                        ui.painter().rect_stroke(
                            r,
                            14.0,
                            Stroke::new(2.0, theme::INK.gamma_multiply(0.18)),
                            StrokeKind::Outside,
                        );
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    ui.label(
                        RichText::new(*libelle)
                            .font(theme::semibold(12.0))
                            .color(theme::INK),
                    );
                    if resp.clicked() {
                        ed.add(new_element(c.clone()), now);
                    }
                });
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
}

fn edit(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, id: u64, now: f64) {
    let Some((_, c)) = circuit_of(ed, id) else {
        return;
    };
    let Some(mut ce) = ed.circuit_edit.clone() else {
        return;
    };
    let sol = circuit::resoudre(&c);

    ui.label(
        RichText::new("Circuit")
            .font(theme::display(22.0))
            .color(theme::INK),
    );

    // Outils.
    eyebrow(ui, "Outils");
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if widgets::ribbon_btn(ui, ph::CURSOR, "Sélection", ce.outil == Outil::Selection).on_hover_text("Clique une pièce pour la régler, glisse-la pour la déplacer, clique un interrupteur pour l'ouvrir ou le fermer").clicked() {
            ce.outil = Outil::Selection;
        }
        if widgets::ribbon_btn(ui, ph::LINE_SEGMENT, "Fil", ce.outil == Outil::Fil).on_hover_text("Glisse d'un point de la grille à un autre").clicked() {
            ce.outil = Outil::Fil;
            ce.piece = None;
        }
        if widgets::ribbon_btn(ui, ph::ARROW_CLOCKWISE, "Tourner", false).on_hover_text("Tourner d'un quart de tour (touche R)").clicked() {
            tourner(ed, &mut ce, now);
        }
        ui.add_enabled_ui(ce.piece.is_some() || ce.fil.is_some(), |ui| {
            if widgets::ribbon_btn(ui, ph::TRASH, "Supprimer", false).on_hover_text("Supprimer la pièce ou le fil (Suppr)").clicked() {
                supprimer(ed, &mut ce, now);
            }
        });
    });

    // Pièce sélectionnée.
    if let Some(i) = ce.piece.filter(|i| *i < c.parts.len()) {
        let part = c.parts[i].clone();
        eyebrow(
            ui,
            &format!("{} · {}", part.nom_affiche(), part.composant.libelle()),
        );
        let mut comp = part.composant.clone();
        let mut nom = part.nom.clone();
        let mut changed = false;
        egui::Grid::new("circuit-params")
            .num_columns(2)
            .spacing(vec2(10.0, 6.0))
            .show(ui, |ui| {
                ui.label(RichText::new("Nom").size(12.0).color(theme::INK2));
                let r = ui.add(egui::TextEdit::singleline(&mut nom).desired_width(110.0));
                if r.gained_focus() {
                    ed.checkpoint();
                }
                if r.changed() {
                    changed = true;
                }
                ui.end_row();
                match &mut comp {
                    Composant::Generateur { u, r } => {
                        if let Some(x) = champ(ui, ed, "Tension U", *u, "V", 0.0, 1000.0) {
                            *u = x;
                            changed = true;
                        }
                        if let Some(x) =
                            champ(ui, ed, "Résistance interne r", *r, "Ω", 0.0, 10_000.0)
                        {
                            *r = x;
                            changed = true;
                        }
                    }
                    Composant::Resistance { r } => {
                        if let Some(x) = champ(ui, ed, "Résistance R", *r, "Ω", 0.01, 1e8) {
                            *r = x;
                            changed = true;
                        }
                    }
                    Composant::Lampe { r, p_nom } => {
                        if let Some(x) = champ(ui, ed, "Résistance R", *r, "Ω", 0.01, 1e6) {
                            *r = x;
                            changed = true;
                        }
                        if let Some(x) =
                            champ(ui, ed, "Puissance nominale", *p_nom, "W", 0.001, 10_000.0)
                        {
                            *p_nom = x;
                            changed = true;
                        }
                    }
                    Composant::Interrupteur { ferme } => {
                        ui.label(RichText::new("État").size(12.0).color(theme::INK2));
                        let mut f = *ferme;
                        let label = if f { "Fermé" } else { "Ouvert" };
                        if widgets::toggle(ui, &mut f, label).changed() {
                            ed.checkpoint();
                            *ferme = f;
                            changed = true;
                        }
                        ui.end_row();
                    }
                    Composant::Del {
                        seuil,
                        inverse,
                        i_max,
                    } => {
                        if let Some(x) = champ(ui, ed, "Tension de seuil", *seuil, "V", 0.0, 10.0) {
                            *seuil = x;
                            changed = true;
                        }
                        if let Some(x) = champ(
                            ui,
                            ed,
                            "Intensité maximale",
                            *i_max * 1000.0,
                            "mA",
                            0.1,
                            10_000.0,
                        ) {
                            *i_max = x / 1000.0;
                            changed = true;
                        }
                        ui.label(RichText::new("Sens").size(12.0).color(theme::INK2));
                        let mut inv = *inverse;
                        if widgets::toggle(ui, &mut inv, "Sens inversé").changed() {
                            ed.checkpoint();
                            *inverse = inv;
                            changed = true;
                        }
                        ui.end_row();
                    }
                    Composant::Diode { seuil, inverse } => {
                        if let Some(x) = champ(ui, ed, "Tension de seuil", *seuil, "V", 0.0, 10.0) {
                            *seuil = x;
                            changed = true;
                        }
                        ui.label(RichText::new("Sens").size(12.0).color(theme::INK2));
                        let mut inv = *inverse;
                        if widgets::toggle(ui, &mut inv, "Sens inversé").changed() {
                            ed.checkpoint();
                            *inverse = inv;
                            changed = true;
                        }
                        ui.end_row();
                    }
                    Composant::Moteur { r, i_seuil } | Composant::Buzzer { r, i_seuil } => {
                        if let Some(x) = champ(ui, ed, "Résistance R", *r, "Ω", 0.01, 1e6) {
                            *r = x;
                            changed = true;
                        }
                        if let Some(x) = champ(
                            ui,
                            ed,
                            "Démarre à",
                            *i_seuil * 1000.0,
                            "mA",
                            0.01,
                            100_000.0,
                        ) {
                            *i_seuil = x / 1000.0;
                            changed = true;
                        }
                    }
                    Composant::Fusible { i_max, fondu } => {
                        if let Some(x) = champ(ui, ed, "Calibre", *i_max, "A", 0.001, 1000.0) {
                            *i_max = x;
                            changed = true;
                        }
                        if *fondu {
                            ui.label(RichText::new("État").size(12.0).color(theme::INK2));
                            if ui.button(format!("{}  Réparer", ph::WRENCH)).clicked() {
                                ed.checkpoint();
                                *fondu = false;
                                changed = true;
                            }
                            ui.end_row();
                        }
                    }
                    Composant::Amperemetre | Composant::Voltmetre => {}
                }
            });
        if changed {
            with_circuit(ed, id, now, false, |c| {
                if let Some(p) = c.parts.get_mut(i) {
                    p.composant = comp;
                    p.nom = nom;
                }
            });
        }
        if let Some(r) = sol.pieces.get(i) {
            ui.add_space(6.0);
            let etat = if r.etat.is_empty() {
                String::new()
            } else {
                format!(" · {}", r.etat)
            };
            ui.label(
                RichText::new(format!(
                    "U = {}   I = {}   P = {}{etat}",
                    circuit::formater(r.tension.abs(), Unite::Volt),
                    circuit::formater(r.intensite.abs(), Unite::Ampere),
                    circuit::formater(r.puissance, Unite::Watt)
                ))
                .font(theme::mono(11.0))
                .color(theme::INK2),
            );
        }
    } else if ce.fil.is_some() {
        eyebrow(ui, "Fil");
        ui.label(
            RichText::new("Suppr pour l'enlever.")
                .size(12.0)
                .color(theme::INK2),
        );
    }

    // Palette.
    eyebrow(ui, "Composants");
    let col = (ui.available_width() - 12.0) / 3.0;
    egui::Grid::new("circuit-palette")
        .spacing(vec2(6.0, 6.0))
        .show(ui, |ui| {
            for (i, comp) in Composant::catalogue().into_iter().enumerate() {
                let actif = matches!(&ce.outil, Outil::Poser(x) if x.libelle() == comp.libelle());
                let (r, resp) = ui.allocate_exact_size(vec2(col, 50.0), Sense::click());
                let p = ui.painter();
                let fill = if actif {
                    theme::ORANGE_WASH
                } else if resp.hovered() {
                    theme::HOVER
                } else {
                    theme::SURFACE
                };
                p.rect_filled(r, theme::R_MD as f32, fill);
                p.rect_stroke(
                    r,
                    theme::R_MD as f32,
                    Stroke::new(
                        1.0,
                        if actif {
                            theme::ORANGE_SOFT
                        } else {
                            theme::BORDER
                        },
                    ),
                    StrokeKind::Inside,
                );
                pictogramme(
                    ui,
                    art,
                    &comp,
                    Rect::from_min_size(r.min + vec2(6.0, 2.0), vec2(r.width() - 12.0, 30.0)),
                );
                ui.painter().text(
                    pos2(r.center().x, r.bottom() - 11.0),
                    Align2::CENTER_CENTER,
                    comp.libelle(),
                    theme::semibold(10.0),
                    if actif {
                        theme::ORANGE_DARK
                    } else {
                        theme::INK2
                    },
                );
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp
                    .on_hover_text(format!("Poser : {}", comp.libelle()))
                    .clicked()
                {
                    ce.outil = if actif {
                        Outil::Selection
                    } else {
                        Outil::Poser(comp)
                    };
                    ce.piece = None;
                    ce.fil = None;
                }
                if i % 3 == 2 {
                    ui.end_row();
                }
            }
        });
    let hint = match &ce.outil {
        Outil::Selection => {
            "Clique une pièce pour la régler · glisse pour la déplacer · R pour tourner."
        }
        Outil::Fil => {
            "Glisse d'un point à un autre : le fil fait un coude si besoin. Échap pour finir."
        }
        Outil::Poser(_) => {
            "Clique sur la grille pour poser la pièce · R pour la tourner · Échap pour finir."
        }
    };
    ui.add_space(4.0);
    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED));

    if c.parts
        .iter()
        .any(|p| matches!(p.composant, Composant::Fusible { fondu: true, .. }))
    {
        ui.add_space(8.0);
        if widgets::secondary(
            ui,
            ph::WRENCH,
            "Réparer les fusibles",
            Some(theme::ORANGE_DARK),
        )
        .clicked()
        {
            with_circuit(ed, id, now, true, |c| {
                for p in &mut c.parts {
                    if let Composant::Fusible { fondu, .. } = &mut p.composant {
                        *fondu = false;
                    }
                }
            });
        }
    }

    bilan(ui, ed, id, &c, &sol, now);
    ed.circuit_edit = Some(ce);
}

/// Le texte du bilan (inséré dans la fiche).
pub fn texte_bilan(c: &Circuit, sol: &circuit::Solution) -> String {
    let mut t = String::new();
    let _ = writeln!(t, "**Durée :** {}", duree_lisible(c.duree_s));
    let _ = writeln!(
        t,
        "**Énergie fournie :** {}",
        circuit::formater_energie(sol.energie_fournie)
    );
    let _ = writeln!(
        t,
        "**Énergie utile :** {}",
        circuit::formater_energie(sol.energie_utile)
    );
    let _ = writeln!(
        t,
        "**Effet Joule :** {}",
        circuit::formater_energie(sol.energie_joule + sol.energie_pertes_internes)
    );
    let _ = writeln!(
        t,
        "**Rendement :** {}",
        circuit::formater_pourcent(sol.rendement)
    );
    for (p, r) in c.parts.iter().zip(&sol.pieces) {
        if matches!(p.composant, Composant::Amperemetre | Composant::Voltmetre) {
            continue;
        }
        let _ = writeln!(
            t,
            "- {} ({}) : U = {}, I = {}, P = {}, E = {}",
            p.nom_affiche(),
            p.composant.libelle().to_lowercase(),
            circuit::formater(r.tension.abs(), Unite::Volt),
            circuit::formater(r.intensite.abs(), Unite::Ampere),
            circuit::formater(r.puissance.abs(), Unite::Watt),
            circuit::formater(r.energie.abs(), Unite::Joule)
        );
    }
    for m in &sol.messages {
        let _ = writeln!(t, "!!{m}!!");
    }
    t.trim_end().to_string()
}

fn duree_lisible(s: f64) -> String {
    if s >= 3600.0 && (s / 3600.0).fract().abs() < 1e-9 {
        format!("{} h", fr(s / 3600.0))
    } else if s >= 60.0 && (s / 60.0).fract().abs() < 1e-9 {
        format!("{} min", fr(s / 60.0))
    } else {
        format!("{} s", fr(s))
    }
}

fn bilan(ui: &mut Ui, ed: &mut Editor, id: u64, c: &Circuit, sol: &circuit::Solution, now: f64) {
    ui.add_space(14.0);
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::INK.gamma_multiply(0.08)))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("Bilan d'énergie")
                    .font(theme::display(18.0))
                    .color(theme::INK),
            );
            ui.add_space(6.0);
            // Durée : valeur + unité.
            let unit_id = egui::Id::new(("circuit-duree-unite", id));
            let mut unite: usize =
                ui.data(|d| d.get_temp(unit_id))
                    .unwrap_or(if c.duree_s >= 3600.0 {
                        2
                    } else if c.duree_s >= 60.0 {
                        1
                    } else {
                        0
                    });
            let k = [1.0, 60.0, 3600.0][unite];
            ui.horizontal(|ui| {
                ui.label(RichText::new("Durée").size(12.0).color(theme::INK2));
                let mut v = c.duree_s / k;
                let speed = (v * 0.01).max(0.1);
                let resp = ui.add(
                    egui::DragValue::new(&mut v)
                        .range(0.0..=1e6)
                        .speed(speed)
                        .custom_formatter(|n, _| fr(n))
                        .custom_parser(|s| s.replace(',', ".").parse().ok()),
                );
                if resp.drag_started() || resp.gained_focus() {
                    ed.checkpoint();
                }
                if resp.changed() {
                    with_circuit(ed, id, now, false, |c| c.duree_s = v * k);
                }
                for (i, u) in ["s", "min", "h"].iter().enumerate() {
                    if widgets::chip(ui, u, unite == i).clicked() {
                        unite = i;
                    }
                }
            });
            ui.data_mut(|d| d.insert_temp(unit_id, unite));
            ui.add_space(8.0);
            let joule = sol.energie_joule + sol.energie_pertes_internes;
            egui::Grid::new(("bilan", id))
                .num_columns(2)
                .spacing(vec2(12.0, 5.0))
                .show(ui, |ui| {
                    for (label, val, col) in [
                        (
                            "Énergie fournie",
                            circuit::formater_energie(sol.energie_fournie),
                            theme::INK,
                        ),
                        (
                            "Énergie utile",
                            circuit::formater_energie(sol.energie_utile),
                            theme::ORANGE_DARK,
                        ),
                        ("Effet Joule", circuit::formater_energie(joule), theme::INK2),
                        (
                            "Rendement",
                            circuit::formater_pourcent(sol.rendement),
                            theme::INK,
                        ),
                    ] {
                        ui.label(RichText::new(label).size(12.0).color(theme::INK2));
                        ui.label(RichText::new(val).font(theme::semibold(12.5)).color(col));
                        ui.end_row();
                    }
                });
            // Barre utile / Joule.
            if sol.energie_fournie > 1e-12 {
                ui.add_space(6.0);
                let (r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
                let t = (sol.energie_utile / sol.energie_fournie).clamp(0.0, 1.0) as f32;
                ui.painter().rect_filled(r, 4.0, theme::DIVIDER);
                if t > 0.0 {
                    ui.painter().rect_filled(
                        Rect::from_min_size(r.min, vec2(r.width() * t, r.height())),
                        4.0,
                        theme::ORANGE,
                    );
                }
            }
            // Tableau par dipôle.
            if !c.parts.is_empty() {
                ui.add_space(10.0);
                egui::Grid::new(("dipoles", id))
                    .num_columns(5)
                    .spacing(vec2(10.0, 4.0))
                    .striped(false)
                    .show(ui, |ui| {
                        for h in ["Dipôle", "U", "I", "P", "E"] {
                            ui.label(RichText::new(h).font(theme::bold(10.5)).color(theme::MUTED));
                        }
                        ui.end_row();
                        for (p, r) in c.parts.iter().zip(&sol.pieces) {
                            ui.label(
                                RichText::new(p.nom_affiche())
                                    .font(theme::semibold(11.5))
                                    .color(theme::INK),
                            );
                            for v in [
                                circuit::formater(r.tension.abs(), Unite::Volt),
                                circuit::formater(r.intensite.abs(), Unite::Ampere),
                                circuit::formater(r.puissance.abs(), Unite::Watt),
                                circuit::formater(r.energie.abs(), Unite::Joule),
                            ] {
                                ui.label(RichText::new(v).size(11.0).color(theme::INK2));
                            }
                            ui.end_row();
                        }
                    });
            }
            // Messages.
            for m in &sol.messages {
                ui.add_space(6.0);
                let danger = sol.court_circuit
                    || m.to_lowercase().contains("court-circuit")
                    || m.contains("fondu")
                    || m.contains("grille");
                let (fill, ink, icon) = if danger {
                    (
                        Color32::from_rgb(0xFD, 0xEC, 0xEC),
                        Color32::from_rgb(0xB4, 0x23, 0x18),
                        ph::WARNING,
                    )
                } else {
                    (theme::ORANGE_WASH, theme::ORANGE_DARK, ph::LIGHTBULB)
                };
                egui::Frame::new()
                    .fill(fill)
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(icon).color(ink));
                            ui.label(RichText::new(m).size(12.0).color(ink));
                        });
                    });
            }
            ui.add_space(10.0);
            if widgets::secondary(ui, ph::TEXT_T, "Insérer le bilan", Some(theme::ORANGE))
                .on_hover_text("Ajoute un encadré qui reprend ce bilan")
                .clicked()
            {
                let mut t = TextProps::new(
                    &texte_bilan(c, sol),
                    "Montserrat",
                    14.0,
                    Rgba::hex(0x1A1512),
                );
                t.fill = Some(Rgba::hex(0xFFF0E4));
                t.accent = Some(Rgba::hex(0xFF6A1A));
                t.label = Some("Bilan d'énergie".into());
                t.radius = 14.0;
                t.padding = 16.0;
                t.line_height = 1.45;
                ed.add(Element::new(0.0, 0.0, 520.0, 160.0, Kind::Text(t)), now);
                ed.sel = vec![id];
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_des_exemples_bien_forme() {
        for (nom, _) in circuit::EXEMPLES {
            let e = demo(nom);
            let Kind::Circuit(c) = &e.kind else { panic!() };
            let s = svg(c, e.w, e.h);
            let opt = resvg::usvg::Options::default();
            resvg::usvg::Tree::from_str(&s, &opt, &resvg::usvg::Resolvers::default())
                .unwrap_or_else(|err| panic!("{nom} : {err}"));
            assert!((hauteur(c, e.w) - e.h).abs() < 0.01);
        }
    }

    #[test]
    fn fusible_reste_fondu() {
        let e = demo("fusible");
        let Kind::Circuit(c) = &e.kind else { panic!() };
        assert!(
            c.parts
                .iter()
                .any(|p| matches!(p.composant, Composant::Fusible { fondu: true, .. })),
            "le fusible de l'exemple fond"
        );
        // On ouvre l'interrupteur qui faisait court-circuit : le fusible reste fondu.
        let mut c = c.clone();
        for p in &mut c.parts {
            if let Composant::Interrupteur { ferme } = &mut p.composant {
                *ferme = false;
            }
        }
        maj(&mut c);
        assert!(c
            .parts
            .iter()
            .any(|p| matches!(p.composant, Composant::Fusible { fondu: true, .. })));
    }

    #[test]
    fn bilan_texte() {
        let e = demo("serie");
        let Kind::Circuit(c) = &e.kind else { panic!() };
        let t = texte_bilan(c, &circuit::resoudre(c));
        assert!(
            t.contains("Énergie fournie") && t.contains("Rendement") && t.contains("1 min"),
            "{t}"
        );
    }
}
