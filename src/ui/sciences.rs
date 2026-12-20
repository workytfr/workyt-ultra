//! Élément « Sciences » : SVT, physique, chimie et graphiques, vivants sur la fiche.
//!
//! - panneau « Sciences » : catalogue rangé par matière (exemples prêts à poser), puis, quand un
//!   élément est sélectionné, ses réglages (le panneau propre à l'outil) ;
//! - manipulation directe, comme le circuit : les poignées orange de l'outil se glissent sur la
//!   fiche (l'objet devant la lentille, le volume versé, la pointe d'une force…), un clic révèle
//!   une légende ou bascule un état, et tout est recalculé en direct.

use super::widgets;
use crate::art::ArtCache;
use crate::editor::Editor;
use crate::model::*;
use crate::sciences::{FormePoignee, Matiere, Outil, Poignee, Science};
use crate::theme;
use egui::{
    pos2, vec2, Color32, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, Ui,
};
use egui_phosphor::regular as ph;
use std::cell::RefCell;
use std::collections::HashMap;

/// Largeur d'un nouvel élément (px de page).
const LARGEUR: f32 = 560.0;
/// Rayon de prise d'une poignée, en pixels d'écran.
const PRISE: f32 = 11.0;

/// Poignée en cours de glissement.
#[derive(Clone, Debug)]
pub struct Glisse {
    pub id: u64,
    pub poignee: usize,
    pub bouge: bool,
}

thread_local! {
    /// Info-bulle à montrer près du pointeur (posée par `pointer`, dessinée par `paint`).
    static BULLE: RefCell<Option<(Pos2, String)>> = const { RefCell::new(None) };
    /// Poignée survolée : (élément, poignée).
    static SURVOL: RefCell<Option<(u64, usize)>> = const { RefCell::new(None) };
    /// Dernière modification par le panneau : (élément, instant), pour regrouper l'historique.
    static PANNEAU: RefCell<Option<(u64, f64)>> = const { RefCell::new(None) };
    /// Clic en attente : (élément, point d'appui). Il part au lâcher si la souris n'a pas bougé,
    /// pour qu'attraper le bloc afin de le déplacer ne déclenche rien.
    static CLIC: RefCell<Option<(u64, Pos2)>> = const { RefCell::new(None) };
    /// Vignettes du catalogue (cache à part, pour ne pas vider celui de la fiche).
    static VIGNETTES: RefCell<HashMap<(u64, u32), TextureHandle>> = RefCell::new(HashMap::new());
}

pub fn new_element(s: Science) -> Element {
    let w = LARGEUR;
    let h = s.hauteur(w);
    Element::new(0.0, 0.0, w, h, Kind::Science(s))
}

fn science_of(ed: &Editor, id: u64) -> Option<(usize, Element, Science)> {
    for (pi, page) in ed.doc.pages.iter().enumerate() {
        if let Some(
            e @ Element {
                kind: Kind::Science(s),
                ..
            },
        ) = page.find(id)
        {
            return Some((pi, e.clone(), s.clone()));
        }
    }
    None
}

fn selection(ed: &Editor) -> Option<u64> {
    (ed.sel.len() == 1)
        .then(|| ed.sel[0])
        .filter(|id| matches!(ed.doc.get(*id).map(|e| &e.kind), Some(Kind::Science(_))))
}

/// Modifie l'outil. `checkpoint` : point d'historique avant la modification.
fn with_science(
    ed: &mut Editor,
    id: u64,
    now: f64,
    checkpoint: bool,
    f: impl FnOnce(&mut Science) -> bool,
) -> bool {
    let Some((_, _, mut s)) = science_of(ed, id) else {
        return false;
    };
    if !f(&mut s) {
        return false;
    }
    if checkpoint {
        ed.checkpoint();
    }
    if let Some(e) = ed.doc.get_mut(id) {
        let h = s.hauteur(e.w);
        e.kind = Kind::Science(s);
        if h.is_finite() {
            e.h = h;
        }
    }
    ed.touched(now);
    true
}

// ─────────────────────────────── Manipulation directe ───────────────────────────────

/// Point local de l'élément (coordonnées du SVG) sous le pointeur.
fn local(ed: &Editor, pi: usize, e: &Element, pos: Pos2) -> (f32, f32) {
    let p = ed.page_view(pi).to_page(pos);
    (p.x - e.x, p.y - e.y)
}

fn ecran(ed: &Editor, pi: usize, e: &Element, x: f32, y: f32) -> Pos2 {
    ed.page_view(pi).to_screen(pos2(e.x + x, e.y + y))
}

fn poignee_sous(ed: &Editor, pi: usize, e: &Element, hs: &[Poignee], pos: Pos2) -> Option<usize> {
    hs.iter()
        .map(|h| (h.id, ecran(ed, pi, e, h.x, h.y).distance(pos)))
        .filter(|x| x.1 <= PRISE)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|x| x.0)
}

/// Souris sur un élément de sciences sélectionné. Rend `true` quand l'événement est pris.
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
    BULLE.with(|b| *b.borrow_mut() = None);
    SURVOL.with(|s| *s.borrow_mut() = None);
    // Glissement en cours : il garde la souris jusqu'au lâcher.
    if let Some(mut g) = ed.science_drag.clone() {
        let Some((pi, e, _)) = science_of(ed, g.id) else {
            ed.science_drag = None;
            return false;
        };
        if down && !released {
            let (x, y) = local(ed, pi, &e, pos);
            let (w, h) = (e.w, e.h);
            let first = !g.bouge;
            if with_science(ed, g.id, now, first, |s| s.deplacer(g.poignee, x, y, w, h)) {
                g.bouge = true;
            }
            if let Some((_, e2, s2)) = science_of(ed, g.id) {
                if let Some(hd) = s2
                    .poignees(e2.w, e2.h)
                    .into_iter()
                    .find(|h| h.id == g.poignee)
                {
                    BULLE.with(|b| *b.borrow_mut() = Some((pos, hd.aide)));
                }
            }
            SURVOL.with(|s| *s.borrow_mut() = Some((g.id, g.poignee)));
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            ed.science_drag = Some(g);
        } else {
            ed.science_drag = None;
        }
        return true;
    }
    // Lâcher : le clic en attente part s'il n'y a pas eu de glissement.
    if released {
        if let Some((cid, depart)) = CLIC.with(|c| c.borrow_mut().take()) {
            if depart.distance(pos) < 5.0 && selection(ed) == Some(cid) {
                if let Some((pi, e, _)) = science_of(ed, cid) {
                    let (x, y) = local(ed, pi, &e, depart);
                    let (w, h) = (e.w, e.h);
                    if with_science(ed, cid, now, true, |s| s.cliquer(x, y, w, h)) {
                        return true;
                    }
                }
            }
        }
    }
    if !down {
        CLIC.with(|c| *c.borrow_mut() = None);
    }
    if !ok {
        return false;
    }
    let Some(id) = selection(ed) else {
        return false;
    };
    let Some((pi, e, s)) = science_of(ed, id) else {
        return false;
    };
    if e.rotation != 0.0 || e.locked {
        return false;
    }
    let (x, y) = local(ed, pi, &e, pos);
    let marge = PRISE / ed.page_view(pi).zoom.max(0.01);
    if x < -marge || y < -marge || x > e.w + marge || y > e.h + marge {
        return false;
    }
    let hs = s.poignees(e.w, e.h);
    if let Some(k) = poignee_sous(ed, pi, &e, &hs, pos) {
        SURVOL.with(|sv| *sv.borrow_mut() = Some((id, k)));
        if let Some(hd) = hs.iter().find(|h| h.id == k) {
            BULLE.with(|b| *b.borrow_mut() = Some((pos, hd.aide.clone())));
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        if pressed {
            ed.science_drag = Some(Glisse {
                id,
                poignee: k,
                bouge: false,
            });
            return true;
        }
        return false;
    }
    if let Some(t) = s.survol(x, y, e.w, e.h) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        BULLE.with(|b| *b.borrow_mut() = Some((pos, t)));
    }
    if pressed {
        CLIC.with(|c| *c.borrow_mut() = Some((id, pos)));
    }
    false
}

/// Dessine les poignées de l'élément sélectionné et l'info-bulle.
pub fn paint(ed: &Editor, ui: &Ui, painter: &egui::Painter) {
    let Some(id) = selection(ed) else { return };
    let Some((pi, e, s)) = science_of(ed, id) else {
        return;
    };
    if e.rotation != 0.0 {
        return;
    }
    let survol = SURVOL.with(|s| *s.borrow());
    for h in s.poignees(e.w, e.h) {
        let c = ecran(ed, pi, &e, h.x, h.y);
        let actif = survol == Some((id, h.id));
        let r = if actif { 7.5 } else { 6.0 };
        let fond = if actif { theme::ORANGE } else { Color32::WHITE };
        let trait_ = Stroke::new(2.0, theme::ORANGE);
        painter.circle_filled(c + vec2(0.0, 1.0), r + 1.5, Color32::from_black_alpha(28));
        match h.forme {
            FormePoignee::Rond => {
                painter.circle(c, r, fond, trait_);
            }
            FormePoignee::Carre => {
                let rr = Rect::from_center_size(c, vec2(r * 2.0, r * 2.0));
                painter.rect(rr, 3.0, fond, trait_, StrokeKind::Middle);
            }
            FormePoignee::Horizontal | FormePoignee::Vertical => {
                let horiz = h.forme == FormePoignee::Horizontal;
                let taille = if horiz {
                    vec2(r * 3.2, r * 2.0)
                } else {
                    vec2(r * 2.0, r * 3.2)
                };
                painter.rect(
                    Rect::from_center_size(c, taille),
                    r,
                    fond,
                    trait_,
                    StrokeKind::Middle,
                );
                let encre = if actif { Color32::WHITE } else { theme::ORANGE };
                let d = if horiz {
                    vec2(r * 0.9, 0.0)
                } else {
                    vec2(0.0, r * 0.9)
                };
                let n = if horiz {
                    vec2(0.0, r * 0.45)
                } else {
                    vec2(r * 0.45, 0.0)
                };
                for sg in [-1.0, 1.0] {
                    let tip = c + d * sg;
                    let base = c + d * sg * 0.35;
                    painter.add(egui::Shape::convex_polygon(
                        vec![tip, base + n, base - n],
                        encre,
                        Stroke::NONE,
                    ));
                }
            }
        }
    }
    let _ = ui;
    if let Some((p, t)) = BULLE.with(|b| b.borrow().clone()) {
        if t.is_empty() {
            return;
        }
        let galley = painter.layout(t, egui::FontId::proportional(12.5), Color32::WHITE, 260.0);
        let taille = galley.size() + vec2(16.0, 10.0);
        let mut r = Rect::from_min_size(p + vec2(14.0, 16.0), taille);
        let clip = painter.clip_rect();
        if r.right() > clip.right() {
            r = r.translate(vec2(clip.right() - r.right() - 4.0, 0.0));
        }
        if r.bottom() > clip.bottom() {
            r = r.translate(vec2(0.0, -taille.y - 30.0));
        }
        painter.rect_filled(r, 8.0, theme::INK.gamma_multiply(0.92));
        painter.galley(r.min + vec2(8.0, 5.0), galley, Color32::WHITE);
    }
}

// ─────────────────────────────── Panneau ───────────────────────────────

pub fn panel(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    match selection(ed) {
        Some(id) => edit(ui, ed, art, id, now),
        None => gallery(ui, ed, art),
    }
}

/// Icône Workyt d'un outil (monochrome, `currentColor`).
fn icone_outil(o: Outil) -> (&'static str, &'static str) {
    match o {
        Outil::Schema => (
            "sc-schema",
            include_str!("../../assets/icons/sciences/schema.svg"),
        ),
        Outil::Genetique => (
            "sc-genetique",
            include_str!("../../assets/icons/sciences/genetique.svg"),
        ),
        Outil::Ecologie => (
            "sc-ecologie",
            include_str!("../../assets/icons/sciences/ecologie.svg"),
        ),
        Outil::Optique => (
            "sc-optique",
            include_str!("../../assets/icons/sciences/optique.svg"),
        ),
        Outil::Mecanique => (
            "sc-mecanique",
            include_str!("../../assets/icons/sciences/mecanique.svg"),
        ),
        Outil::Ondes => (
            "sc-ondes",
            include_str!("../../assets/icons/sciences/ondes.svg"),
        ),
        Outil::Mesures => (
            "sc-mesures",
            include_str!("../../assets/icons/sciences/mesures.svg"),
        ),
        Outil::Periodique => (
            "sc-periodique",
            include_str!("../../assets/icons/sciences/periodique.svg"),
        ),
        Outil::Molecule => (
            "sc-molecule",
            include_str!("../../assets/icons/sciences/molecule.svg"),
        ),
        Outil::Avancement => (
            "sc-avancement",
            include_str!("../../assets/icons/sciences/avancement.svg"),
        ),
        Outil::Titrage => (
            "sc-titrage",
            include_str!("../../assets/icons/sciences/titrage.svg"),
        ),
        Outil::Verrerie => (
            "sc-verrerie",
            include_str!("../../assets/icons/sciences/verrerie.svg"),
        ),
        Outil::Graphique => (
            "sc-graphique",
            include_str!("../../assets/icons/sciences/graphique.svg"),
        ),
    }
}

fn icone_matiere(m: Matiere) -> (&'static str, &'static str) {
    match m {
        Matiere::Svt => (
            "sc-m-svt",
            include_str!("../../assets/icons/sciences/matiere-svt.svg"),
        ),
        Matiere::Physique => (
            "sc-m-physique",
            include_str!("../../assets/icons/sciences/matiere-physique.svg"),
        ),
        Matiere::Chimie => (
            "sc-m-chimie",
            include_str!("../../assets/icons/sciences/matiere-chimie.svg"),
        ),
        Matiere::Donnees => (
            "sc-m-graphiques",
            include_str!("../../assets/icons/sciences/matiere-graphiques.svg"),
        ),
    }
}

/// Dessine une icône orange de `taille` points.
fn icone(ui: &mut Ui, art: &mut ArtCache, (cle, svg): (&str, &str), taille: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(taille, taille), Sense::hover());
    let px = (taille * ui.ctx().pixels_per_point() * 2.0).ceil() as u32;
    let svg = svg.replace("currentColor", "#FF6A1A");
    if let Some(t) = art.misc(ui.ctx(), cle, &svg, px) {
        ui.painter().image(
            t.id(),
            r,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

fn eyebrow(ui: &mut Ui, text: &str) {
    ui.add_space(10.0);
    ui.label(
        RichText::new(text.to_uppercase())
            .font(theme::semibold(10.5))
            .color(theme::MUTED),
    );
    ui.add_space(4.0);
}

fn vignette(ui: &Ui, s: &Science, largeur_px: f32) -> Option<(TextureHandle, f32)> {
    let w = 400.0;
    let h = s.hauteur(w);
    let px = (largeur_px * ui.ctx().pixels_per_point()).clamp(64.0, 1024.0) as u32;
    let key = (s.key(w, h), px);
    if let Some(t) = VIGNETTES.with(|v| v.borrow().get(&key).cloned()) {
        return Some((t, h / w));
    }
    let img = crate::art::rasterize_with_fonts(&s.svg(w, h), px.max((px as f32 * h / w) as u32))?;
    let tex = ui.ctx().load_texture(
        format!("science-{:x}-{px}", key.0),
        img,
        egui::TextureOptions::LINEAR,
    );
    VIGNETTES.with(|v| {
        let mut v = v.borrow_mut();
        if v.len() > 160 {
            v.clear();
        }
        v.insert(key, tex.clone());
    });
    Some((tex, h / w))
}

/// Une grille de vignettes cliquables. Rend l'élément choisi.
fn grille(
    ui: &mut Ui,
    sel: &str,
    items: Vec<(&'static str, &'static str, Science)>,
) -> Option<Science> {
    let mut choisi = None;
    let col = ((ui.available_width() - 10.0) / 2.0).max(60.0);
    egui::Grid::new(("sciences-grille", sel))
        .spacing(vec2(10.0, 10.0))
        .show(ui, |ui| {
            for (i, (titre, desc, s)) in items.into_iter().enumerate() {
                ui.vertical(|ui| {
                    ui.set_width(col);
                    let th = (col * 0.62).max(40.0);
                    let (r, resp) = ui.allocate_exact_size(vec2(col, th), Sense::click());
                    ui.painter().rect_filled(r, 12.0, theme::PAPER2);
                    if let Some((t, ratio)) = vignette(ui, &s, col) {
                        let (w, h) = (r.width() - 8.0, (r.width() - 8.0) * ratio);
                        let k = (1.0f32).min((r.height() - 8.0) / h.max(1.0));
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
                            12.0,
                            Stroke::new(2.0, theme::ORANGE),
                            StrokeKind::Outside,
                        );
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let resp = resp.on_hover_text(desc);
                    ui.label(
                        RichText::new(titre)
                            .font(theme::semibold(12.0))
                            .color(theme::INK),
                    );
                    if resp.clicked() {
                        choisi = Some(s.clone());
                    }
                });
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    choisi
}

fn gallery(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache) {
    let now = ui.input(|i| i.time);
    ui.label(
        RichText::new("Des schémas et des outils qui calculent tout seuls. Une fois posés sur la fiche, ils se manipulent directement : glisse les poignées orange, clique pour révéler.")
            .color(theme::INK2)
            .size(12.5),
    );
    ui.add_space(8.0);
    let id = egui::Id::new("sciences-matiere");
    let mut m: usize = ui.data(|d| d.get_temp(id)).unwrap_or(0);
    ui.horizontal_wrapped(|ui| {
        for (i, mat) in Matiere::TOUTES.iter().enumerate() {
            icone(ui, art, icone_matiere(*mat), 18.0);
            if widgets::chip(ui, mat.libelle(), m == i).clicked() {
                m = i;
            }
            ui.add_space(4.0);
        }
    });
    ui.data_mut(|d| d.insert_temp(id, m));
    let mat = Matiere::TOUTES[m.min(Matiere::TOUTES.len() - 1)];
    let mut poser = None;
    for o in Outil::TOUS.iter().filter(|o| o.matiere() == mat) {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            icone(ui, art, icone_outil(*o), 20.0);
            ui.label(
                RichText::new(o.libelle())
                    .font(theme::semibold(13.5))
                    .color(theme::INK),
            );
        });
        ui.label(RichText::new(o.description()).color(theme::INK2).size(12.0));
        ui.add_space(4.0);
        let mut items = o.exemples();
        if items.is_empty() {
            items.push((o.libelle(), o.description(), o.defaut()));
        }
        if let Some(s) = grille(ui, o.libelle(), items) {
            poser = Some(s);
        }
    }
    if let Some(s) = poser {
        ed.add(new_element(s), now);
    }
}

fn edit(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, id: u64, now: f64) {
    let Some((_, _, s)) = science_of(ed, id) else {
        return;
    };
    let o = s.outil();
    ui.horizontal(|ui| {
        icone(ui, art, icone_outil(o), 28.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(o.libelle())
                    .font(theme::bold(15.0))
                    .color(theme::INK),
            );
            ui.label(
                RichText::new(o.matiere().libelle())
                    .size(11.5)
                    .color(theme::MUTED),
            );
        });
    });
    if !s.poignees(400.0, s.hauteur(400.0)).is_empty() {
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "{}  Glisse les poignées orange directement sur la fiche.",
                ph::HAND_GRABBING
            ))
            .size(12.0)
            .color(theme::INK2),
        );
    }
    ui.add_space(6.0);
    let mut s2 = s.clone();
    if s2.panneau(ui) && s2 != s {
        // Un seul point d'historique pour une suite de petits réglages (curseur que l'on tire).
        let regroupe = PANNEAU.with(|p| p.borrow().is_some_and(|(i, t)| i == id && now - t < 0.8));
        PANNEAU.with(|p| *p.borrow_mut() = Some((id, now)));
        with_science(ed, id, now, !regroupe, move |s| {
            *s = s2;
            true
        });
    }
    let exemples = o.exemples();
    if !exemples.is_empty() {
        eyebrow(ui, "Repartir d'un exemple");
        if let Some(n) = grille(ui, "remplacer", exemples) {
            with_science(ed, id, now, true, move |s| {
                *s = n;
                true
            });
        }
    }
    ui.add_space(10.0);
    if widgets::ghost(ui, ph::PLUS, "Poser un autre outil").clicked() {
        ed.sel.clear();
    }
}

/// Élément d'exemple (démo et captures).
#[allow(dead_code)]
pub fn demo(outil: &str) -> Element {
    let o = Outil::TOUS
        .iter()
        .find(|o| format!("{o:?}").eq_ignore_ascii_case(outil))
        .copied()
        .unwrap_or(Outil::Schema);
    new_element(
        o.exemples()
            .into_iter()
            .next()
            .map(|e| e.2)
            .unwrap_or_else(|| o.defaut()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nouvel_element_a_une_taille() {
        for o in Outil::TOUS {
            let e = new_element(o.defaut());
            assert!(e.w > 0.0 && e.h > 0.0 && e.h.is_finite());
        }
    }
}
