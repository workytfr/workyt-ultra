//! Panneau « Frises » : choisir un modèle, puis régler la frise sélectionnée (titre, bornes,
//! unité, allure), ses jalons et ses périodes. Un clic sur la frise ajoute un jalon à la date
//! cliquée quand l'outil « Jalon au clic » est actif.

mod icones;

use super::widgets;
use crate::art::ArtCache;
use crate::carte;
use crate::editor::Editor;
use crate::frise::{self, FriseProps, Jalon, Orientation, Periode, Style, Unite};
use crate::model::*;
use crate::theme;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
};
use egui_phosphor::regular as ph;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

pub fn new_element(p: FriseProps) -> Element {
    let w = frise::LARGEUR;
    let h = frise::hauteur(&p, w);
    Element::new(0.0, 0.0, w, h, Kind::Frise(p))
}

/// Frise d'exemple (démo et captures).
pub fn demo(which: &str) -> Element {
    let id = match which {
        "svt" | "geologie" => "geologie",
        "revolution" => "revolution",
        "xxe" => "xxe",
        _ => "histoire",
    };
    let mut e = new_element(frise::modele(id).unwrap());
    if which == "verticale" {
        if let Kind::Frise(p) = &mut e.kind {
            p.orientation = Orientation::Verticale;
            e.w = 520.0;
            p.largeur_reference = e.w;
            e.h = frise::hauteur(p, e.w);
        }
    }
    e
}

pub fn key(p: &FriseProps, w: f32) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.key().hash(&mut h);
    w.to_bits().hash(&mut h);
    h.finish()
}

// ---------------------------------------------------------------------------------------------
// Clic sur la frise
// ---------------------------------------------------------------------------------------------

/// Outil « Jalon au clic » actif : un clic ajoute un jalon à la date cliquée.
pub fn pointer(ed: &mut Editor, ui: &Ui, pos: Pos2, ok: bool, pressed: bool, now: f64) -> bool {
    let Some(id) = ed.frise_pick else {
        return false;
    };
    let Some((pi, _)) = ed.doc.locate(id) else {
        ed.frise_pick = None;
        return false;
    };
    let Some(
        e @ Element {
            kind: Kind::Frise(p),
            ..
        },
    ) = ed.doc.get(id)
    else {
        ed.frise_pick = None;
        return false;
    };
    if !ed.sel.contains(&id) {
        ed.frise_pick = None;
        return false;
    }
    let v = ed.page_view(pi);
    let r = v.rect(e.rect());
    if !ok || !r.contains(pos) || e.rotation != 0.0 {
        return false;
    }
    ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    if !pressed {
        return true;
    }
    let (m, k) = frise::composition(p, e.w);
    let local = (v.to_page(pos) - e.rect().min) / k;
    let date = arrondir(m.date_at(local.x, local.y), p);
    ed.checkpoint();
    if let Some(Element {
        kind: Kind::Frise(p),
        ..
    }) = ed.doc.get_mut(id)
    {
        let n = p.jalons.len() + 1;
        p.jalons.push(Jalon {
            date,
            titre: format!("Événement {n}"),
            texte: String::new(),
            couleur: Rgba::hex(0xFF6A1A),
            icone: None,
            image: None,
        });
    }
    ed.touched(now);
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::new(("frise-ouvert", id)), usize::MAX));
    true
}

/// Une date cliquée, arrondie selon l'échelle (année entière, ou 0,1 Ma…).
fn arrondir(d: f64, p: &FriseProps) -> f64 {
    let (a, b) = p.bornes();
    let pas = frise::pas_rond((b - a) / 200.0);
    let pas = if p.unite == Unite::MillionsAnnees {
        pas
    } else {
        pas.max(1.0)
    };
    (d / pas).round() * pas
}

/// Repère sous la souris (date survolée) quand l'outil est actif.
pub fn paint(ed: &Editor, ui: &Ui, painter: &egui::Painter) {
    let Some(id) = ed.frise_pick else { return };
    let Some((pi, _)) = ed.doc.locate(id) else {
        return;
    };
    let Some(
        e @ Element {
            kind: Kind::Frise(p),
            ..
        },
    ) = ed.doc.get(id)
    else {
        return;
    };
    let v = ed.page_view(pi);
    let r = v.rect(e.rect());
    painter.rect_stroke(
        r.expand(3.0),
        18.0 * v.zoom,
        Stroke::new(2.0, theme::ORANGE),
        StrokeKind::Outside,
    );
    let Some(h) = ui
        .input(|i| i.pointer.hover_pos())
        .filter(|h| r.contains(*h))
    else {
        return;
    };
    let (m, k) = frise::composition(p, e.w);
    let local = (v.to_page(h) - e.rect().min) / k;
    let d = arrondir(m.date_at(local.x, local.y), p);
    let along = m.pos(d);
    let (a, b, axe) = if m.vertical {
        let y = v.to_screen(pos2(e.x, e.y + along * k)).y;
        (
            pos2(r.left() + 8.0, y),
            pos2(r.right() - 8.0, y),
            v.to_screen(pos2(e.x + m.axe * k, e.y + along * k)),
        )
    } else {
        let x = v.to_screen(pos2(e.x + along * k, e.y)).x;
        (
            pos2(x, r.top() + 8.0),
            pos2(x, r.bottom() - 8.0),
            v.to_screen(pos2(e.x + along * k, e.y + m.axe * k)),
        )
    };
    painter.extend(egui::Shape::dashed_line(
        &[a, b],
        Stroke::new(1.5, theme::ORANGE),
        5.0,
        4.0,
    ));
    painter.circle(axe, 6.0, Color32::WHITE, Stroke::new(2.5, theme::ORANGE));
    let g = painter.layout_no_wrap(
        frise::libelle_date(d, p.unite),
        theme::bold(11.5),
        Color32::WHITE,
    );
    let pill = Rect::from_min_size(axe + vec2(10.0, -26.0), g.size() + vec2(14.0, 8.0));
    painter.rect_filled(pill, CornerRadius::same(255), theme::ORANGE);
    painter.galley(pill.min + vec2(7.0, 4.0), g, Color32::WHITE);
}

// ---------------------------------------------------------------------------------------------
// Panneau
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

fn with_frise(
    ed: &mut Editor,
    id: u64,
    now: f64,
    checkpoint: bool,
    f: impl FnOnce(&mut FriseProps),
) {
    if checkpoint {
        ed.checkpoint();
    }
    if let Some(Element {
        kind: Kind::Frise(p),
        ..
    }) = ed.doc.get_mut(id)
    {
        f(p);
    }
    ed.touched(now);
}

fn vignette(
    ui: &mut Ui,
    art: &mut ArtCache,
    images: &std::collections::BTreeMap<String, Arc<ImageData>>,
    p: &FriseProps,
    r: Rect,
) {
    let w = frise::LARGEUR;
    let h = frise::hauteur(p, w);
    let px = r.width() * ui.ctx().pixels_per_point();
    if let Some(t) = art.block(ui.ctx(), key(p, w), w, h, px, || {
        frise::svg(p, w, h, 0, images)
    }) {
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
        .filter(|id| matches!(ed.doc.get(*id).map(|e| &e.kind), Some(Kind::Frise(_))));
    if ed.frise_pick.is_some() && ed.frise_pick != selected {
        ed.frise_pick = None;
    }
    match selected {
        Some(id) => edit(ui, ed, art, id, now),
        None => gallery(ui, ed, art, now),
    }
}

fn gallery(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    ui.label(RichText::new("Des périodes en bandes colorées, des dates en pastilles : choisis un modèle, puis ajoute tes propres jalons.").color(theme::INK2).size(12.5));
    ui.add_space(8.0);
    if widgets::primary(ui, ph::PLUS, "Frise vide").clicked() {
        let p = FriseProps {
            titre: "Ma frise".into(),
            ..Default::default()
        };
        ed.add(new_element(p), now);
    }
    eyebrow(ui, "Modèles");
    let w = ui.available_width();
    let images = ed.doc.images.clone();
    for (id, label) in frise::MODELES {
        let Some(p) = frise::modele(id) else { continue };
        let h = frise::hauteur(&p, w);
        let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        vignette(ui, art, &images, &p, r);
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
            RichText::new(texte_simple(label))
                .font(theme::semibold(12.0))
                .color(theme::INK),
        );
        ui.add_space(6.0);
        if resp.clicked() {
            ed.add(new_element(p), now);
        }
    }
}

/// « XXᵉ » → « XXe » pour l'interface (les exposants n'existent pas dans toutes les polices).
fn texte_simple(s: &str) -> String {
    s.replace('ᵉ', "e").replace('ʳ', "r").replace('ᵈ', "d")
}

/// Champ de date dans l'unité de la frise (en Ma, on écrit « il y a 66 Ma »).
fn champ_date(ui: &mut Ui, ed: &mut Editor, v: f64, unite: Unite, largeur: f32) -> Option<f64> {
    let ma = unite == Unite::MillionsAnnees;
    let mut x = if ma { -v } else { v };
    let resp = ui.add_sized(
        vec2(largeur, 24.0),
        egui::DragValue::new(&mut x)
            .speed(if ma { 0.5 } else { 1.0 })
            .max_decimals(if ma { 2 } else { 2 })
            .custom_formatter(move |n, _| {
                if ma {
                    format!("{} Ma", fr(n + 0.0))
                } else if n < 0.0 {
                    format!("{} av. J.-C.", fr(-n))
                } else {
                    fr(n)
                }
            })
            .custom_parser(move |s| {
                let t = s.to_lowercase();
                let neg = t.contains("av");
                let num: String = t
                    .chars()
                    .filter(|c| c.is_ascii_digit() || *c == ',' || *c == '.' || *c == '-')
                    .collect();
                let n: f64 = num.replace(',', ".").parse().ok()?;
                Some(if neg { -n.abs() } else { n })
            }),
    );
    if resp.drag_started() || resp.gained_focus() {
        ed.checkpoint();
    }
    if resp.changed() {
        let y = if ma { -x } else { x };
        if y != v {
            return Some(y);
        }
    }
    None
}

fn fr(v: f64) -> String {
    let s = format!("{:.2}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.replace('.', ",")
    }
}

fn palette(ui: &mut Ui, current: Rgba) -> Option<Rgba> {
    let mut out = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for (hex, name) in carte::PALETTE
            .iter()
            .chain([(0x2F7FD8u32, "Bleu"), (0x2E7D32, "Vert")].iter())
        {
            let c = Rgba::hex(*hex);
            let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
            let p = ui.painter();
            p.circle_filled(r.center(), 8.0, c.to_egui());
            if c == current.with_alpha(255) {
                p.circle_stroke(r.center(), 10.0, Stroke::new(2.0, theme::INK));
            }
            if resp.on_hover_text(*name).clicked() {
                out = Some(c);
            }
        }
        if let Some(c) = super::colors::more(ui, current, "Couleur du jalon") {
            out = Some(c);
        }
    });
    out
}

/// Pastilles de couleurs claires pour les périodes (en plus de la palette).
fn palette_periode(ui: &mut Ui, current: Rgba) -> Option<Rgba> {
    let mut out = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        for hex in [
            0xFFB547u32,
            0x6EC1E4,
            0x7ED957,
            0xFF6A1A,
            0xE5484D,
            0x8B5CF6,
            0xC9A27E,
            0xFFD7A8,
            0xFFF1B8,
            0xD6F0FB,
            0xDDF5D0,
            0xF3E8FF,
            0xFFE0E6,
            0x1A1512,
        ] {
            let c = Rgba::hex(hex);
            let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
            let p = ui.painter();
            p.circle_filled(r.center(), 8.0, c.to_egui());
            if c.luminance() > 0.8 {
                p.circle_stroke(r.center(), 8.0, Stroke::new(1.0, theme::BORDER));
            }
            if c == current.with_alpha(255) {
                p.circle_stroke(r.center(), 10.0, Stroke::new(2.0, theme::INK));
            }
            if resp.clicked() {
                out = Some(c);
            }
        }
        if let Some(c) = super::colors::more(ui, current, "Couleur de la période") {
            out = Some(c);
        }
    });
    out
}

fn texte_champ(ui: &mut Ui, ed: &mut Editor, s: &mut String, hint: &str, multi: bool) -> bool {
    let w = ui.available_width();
    let te = if multi {
        egui::TextEdit::multiline(s).desired_rows(2)
    } else {
        egui::TextEdit::singleline(s)
    };
    let r = ui.add(te.hint_text(hint).desired_width(w));
    if r.gained_focus() {
        ed.checkpoint();
    }
    r.changed()
}

fn edit(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, id: u64, now: f64) {
    let Some(Element {
        kind: Kind::Frise(p),
        ..
    }) = ed.doc.get(id)
    else {
        return;
    };
    let mut p = p.clone();
    let orig = p.clone();

    ui.label(
        RichText::new("Frise")
            .font(theme::display(22.0))
            .color(theme::INK),
    );
    if texte_champ(
        ui,
        ed,
        &mut p.titre,
        "Titre (ex. La Révolution française)",
        false,
    ) {
        with_frise(ed, id, now, false, |x| x.titre = p.titre.clone());
    }

    // Outil.
    ui.add_space(6.0);
    let actif = ed.frise_pick == Some(id);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if widgets::ribbon_btn(ui, ph::CURSOR, "Déplacer", !actif)
            .on_hover_text("Sélectionner et déplacer la frise")
            .clicked()
        {
            ed.frise_pick = None;
        }
        if widgets::ribbon_btn(ui, ph::MAP_PIN, "Jalon au clic", actif)
            .on_hover_text("Clique sur la frise : un jalon à cette date")
            .clicked()
        {
            ed.frise_pick = Some(id);
        }
        if widgets::ribbon_btn(ui, ph::ARROWS_HORIZONTAL, "Cadrer", false)
            .on_hover_text("Ajuster le début et la fin aux jalons et aux périodes")
            .clicked()
        {
            with_frise(ed, id, now, true, |x| x.cadrer());
        }
    });

    // Échelle.
    eyebrow(ui, "Échelle");
    egui::Grid::new("frise-bornes")
        .num_columns(2)
        .spacing(vec2(10.0, 6.0))
        .show(ui, |ui| {
            let largeur = (ui.available_width() - 70.0).max(120.0);
            ui.label(RichText::new("Début").size(12.0).color(theme::INK2));
            if let Some(d) = champ_date(ui, ed, p.debut, p.unite, largeur) {
                with_frise(ed, id, now, false, |x| x.debut = d);
            }
            ui.end_row();
            ui.label(RichText::new("Fin").size(12.0).color(theme::INK2));
            if let Some(d) = champ_date(ui, ed, p.fin, p.unite, largeur) {
                with_frise(ed, id, now, false, |x| x.fin = d);
            }
            ui.end_row();
        });
    ui.add_space(6.0);
    let opts: Vec<(&str, &str, &str)> = vec![
        (ph::CALENDAR, "Années", ""),
        (ph::CALENDAR_DOTS, "Siècles", ""),
        (ph::GLOBE_HEMISPHERE_WEST, "Ma", "Millions d'années (SVT)"),
    ];
    let cur = Unite::ALL.iter().position(|u| *u == p.unite).unwrap_or(0);
    if let Some(i) = widgets::segmented(ui, "frise-unite", &opts, cur) {
        let u = Unite::ALL[i];
        with_frise(ed, id, now, true, |x| {
            // Passer aux Ma (ou en revenir) : les dates n'ont plus le même sens, on recadre.
            if (u == Unite::MillionsAnnees) != (x.unite == Unite::MillionsAnnees) {
                if u == Unite::MillionsAnnees {
                    x.debut = -600.0;
                    x.fin = 0.0;
                } else {
                    x.debut = 1700.0;
                    x.fin = 2000.0;
                }
                x.cadrer();
            }
            x.unite = u;
        });
    }
    ui.add_space(6.0);
    let opts = vec![
        (ph::ARROWS_HORIZONTAL, "Horizontale", ""),
        (ph::ARROWS_VERTICAL, "Verticale", ""),
    ];
    let cur = if p.orientation == Orientation::Horizontale {
        0
    } else {
        1
    };
    if let Some(i) = widgets::segmented(ui, "frise-orientation", &opts, cur) {
        with_frise(ed, id, now, true, |x| {
            x.orientation = if i == 0 {
                Orientation::Horizontale
            } else {
                Orientation::Verticale
            }
        });
    }
    ui.add_space(6.0);
    let opts = vec![
        (ph::ARROW_RIGHT, "Flèche", ""),
        (ph::RECTANGLE, "Bande", ""),
        (ph::MINUS, "Trait fin", ""),
    ];
    let cur = Style::ALL.iter().position(|s| *s == p.style).unwrap_or(0);
    if let Some(i) = widgets::segmented(ui, "frise-style", &opts, cur) {
        with_frise(ed, id, now, true, |x| x.style = Style::ALL[i]);
    }

    // Jalons.
    eyebrow(ui, "Jalons");
    let ouvert_id = egui::Id::new(("frise-ouvert", id));
    let mut ouvert: usize = ui.data(|d| d.get_temp(ouvert_id)).unwrap_or(usize::MAX - 1);
    if ouvert == usize::MAX {
        // Un jalon vient d'être ajouté au clic : on l'ouvre.
        ouvert = p.jalons.len().saturating_sub(1);
    }
    let mut ordre: Vec<usize> = (0..p.jalons.len()).collect();
    ordre.sort_by(|a, b| p.jalons[*a].date.total_cmp(&p.jalons[*b].date));
    let mut supprimer = None;
    let images: Vec<String> = ed.doc.images.keys().cloned().collect();
    for i in ordre {
        let j = p.jalons[i].clone();
        let ouvre = ouvert == i;
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
        let pa = ui.painter();
        if ouvre {
            pa.rect_filled(r, theme::R_SM as f32, theme::ORANGE_WASH);
        } else if resp.hovered() {
            pa.rect_filled(r, theme::R_SM as f32, theme::HOVER);
        }
        pa.circle_filled(r.left_center() + vec2(12.0, 0.0), 5.5, j.couleur.to_egui());
        let date = texte_simple(&frise::libelle_date(j.date, p.unite));
        let dg = pa.layout_no_wrap(
            date,
            theme::bold(11.5),
            frise::encre_de(j.couleur).to_egui(),
        );
        let dw = dg.size().x;
        pa.galley(
            r.left_center() + vec2(26.0, -dg.size().y / 2.0),
            dg,
            Color32::WHITE,
        );
        let titre: String = j.titre.chars().take(30).collect();
        pa.text(
            r.left_center() + vec2(34.0 + dw, 0.0),
            Align2::LEFT_CENTER,
            titre,
            theme::body(12.0),
            theme::INK,
        );
        pa.text(
            r.right_center() - vec2(10.0, 0.0),
            Align2::RIGHT_CENTER,
            if ouvre { ph::CARET_UP } else { ph::CARET_DOWN },
            egui::FontId::proportional(13.0),
            theme::MUTED,
        );
        if resp.clicked() {
            ouvert = if ouvre { usize::MAX - 1 } else { i };
        }
        if !ouvre {
            continue;
        }
        egui::Frame::new()
            .inner_margin(egui::Margin {
                left: 8,
                right: 4,
                top: 4,
                bottom: 8,
            })
            .show(ui, |ui| {
                let mut jj = j.clone();
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Date").size(12.0).color(theme::INK2));
                    let lw = ui.available_width() - 40.0;
                    if let Some(d) = champ_date(ui, ed, jj.date, p.unite, lw) {
                        jj.date = d;
                        changed = true;
                    }
                    if widgets::icon_btn(ui, ph::TRASH, "Supprimer ce jalon", false).clicked() {
                        supprimer = Some(i);
                    }
                });
                changed |= texte_champ(ui, ed, &mut jj.titre, "Titre", false);
                changed |= texte_champ(ui, ed, &mut jj.texte, "Petit texte (facultatif)", true);
                if let Some(c) = palette(ui, jj.couleur) {
                    ed.checkpoint();
                    jj.couleur = c;
                    changed = true;
                }
                ui.horizontal(|ui| {
                    if let Some(icone) =
                        icones::choisir(ui, art, egui::Id::unique(("frise-icone", id, i)), &jj)
                    {
                        let remplace_image = icone.is_some() && jj.image.is_some();
                        if icone != jj.icone || remplace_image {
                            ed.checkpoint();
                            jj.icone = icone;
                            if remplace_image {
                                jj.image = None;
                            }
                            changed = true;
                        }
                    }
                    // Image.
                    let img_label = if jj.image.is_some() {
                        "Image choisie"
                    } else {
                        "Sans image"
                    };
                    egui::ComboBox::from_id_salt(("frise-image", id, i))
                        .width(110.0)
                        .selected_text(img_label)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(jj.image.is_none(), "Sans image")
                                .clicked()
                            {
                                ed.checkpoint();
                                jj.image = None;
                                changed = true;
                            }
                            for (n, im) in images.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    if let Some(t) = art.image(ui.ctx(), &ed.doc.images, im) {
                                        ui.image((t.id(), vec2(22.0, 22.0)));
                                    }
                                    if ui
                                        .selectable_label(
                                            jj.image.as_deref() == Some(im.as_str()),
                                            format!("Image {}", n + 1),
                                        )
                                        .clicked()
                                    {
                                        ed.checkpoint();
                                        jj.image = Some(im.clone());
                                        changed = true;
                                    }
                                });
                            }
                            if ui
                                .button(format!("{}  Importer…", ph::UPLOAD_SIMPLE))
                                .clicked()
                            {
                                if let Some(im) = importer_image(ed) {
                                    ed.checkpoint();
                                    jj.image = Some(im);
                                    changed = true;
                                }
                            }
                        });
                });
                if changed {
                    with_frise(ed, id, now, false, |x| {
                        if let Some(t) = x.jalons.get_mut(i) {
                            *t = jj;
                        }
                    });
                }
            });
    }
    ui.data_mut(|d| d.insert_temp(ouvert_id, ouvert));
    if let Some(i) = supprimer {
        with_frise(ed, id, now, true, |x| {
            if i < x.jalons.len() {
                x.jalons.remove(i);
            }
        });
    }
    if ui
        .add(
            egui::Button::new(RichText::new(format!("{}  Ajouter un jalon", ph::PLUS)).size(12.5))
                .frame(false),
        )
        .clicked()
    {
        let (a, b) = p.bornes();
        let d = arrondir((a + b) / 2.0, &p);
        with_frise(ed, id, now, true, |x| {
            let n = x.jalons.len() + 1;
            x.jalons.push(Jalon {
                date: d,
                titre: format!("Événement {n}"),
                texte: String::new(),
                couleur: Rgba::hex(0xFF6A1A),
                icone: None,
                image: None,
            });
        });
        ui.data_mut(|dd| dd.insert_temp(ouvert_id, p.jalons.len()));
    }

    // Périodes.
    eyebrow(ui, "Périodes");
    let mut supprimer = None;
    for i in 0..p.periodes.len() {
        let q = p.periodes[i].clone();
        let mut qq = q.clone();
        let mut changed = false;
        egui::Frame::new()
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::INK.gamma_multiply(0.08)))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(10.0, 22.0), Sense::hover());
                    ui.painter()
                        .rect_filled(r.shrink2(vec2(0.0, 3.0)), 3.0, qq.couleur.to_egui());
                    let w = ui.available_width() - 40.0;
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut qq.nom)
                            .hint_text("Nom")
                            .desired_width(w),
                    );
                    if resp.gained_focus() {
                        ed.checkpoint();
                    }
                    changed |= resp.changed();
                    if widgets::icon_btn(ui, ph::TRASH, "Supprimer cette période", false).clicked()
                    {
                        supprimer = Some(i);
                    }
                });
                ui.horizontal(|ui| {
                    let lw = ((ui.available_width() - 120.0) / 2.0).max(60.0);
                    if let Some(d) = champ_date(ui, ed, qq.debut, p.unite, lw) {
                        qq.debut = d;
                        changed = true;
                    }
                    ui.label(RichText::new("→").color(theme::MUTED));
                    if let Some(d) = champ_date(ui, ed, qq.fin, p.unite, lw) {
                        qq.fin = d;
                        changed = true;
                    }
                    let mut rg = qq.rangee as u32 + 1;
                    let resp = ui.add(egui::DragValue::new(&mut rg).range(1..=4).prefix("rangée "));
                    if resp.drag_started() || resp.gained_focus() {
                        ed.checkpoint();
                    }
                    if resp.changed() {
                        qq.rangee = (rg - 1) as u8;
                        changed = true;
                    }
                });
                if let Some(c) = palette_periode(ui, qq.couleur) {
                    ed.checkpoint();
                    qq.couleur = c;
                    changed = true;
                }
            });
        ui.add_space(4.0);
        if changed {
            with_frise(ed, id, now, false, |x| {
                if let Some(t) = x.periodes.get_mut(i) {
                    *t = qq;
                }
            });
        }
    }
    if let Some(i) = supprimer {
        with_frise(ed, id, now, true, |x| {
            if i < x.periodes.len() {
                x.periodes.remove(i);
            }
        });
    }
    if ui
        .add(
            egui::Button::new(
                RichText::new(format!("{}  Ajouter une période", ph::PLUS)).size(12.5),
            )
            .frame(false),
        )
        .clicked()
    {
        let (a, b) = p.bornes();
        let (d0, d1) = (
            arrondir(a + (b - a) * 0.3, &p),
            arrondir(a + (b - a) * 0.6, &p),
        );
        with_frise(ed, id, now, true, |x| {
            let n = x.periodes.len() + 1;
            x.periodes.push(Periode {
                debut: d0,
                fin: d1,
                nom: format!("Période {n}"),
                couleur: Rgba::hex(0xFFB547),
                rangee: 0,
            });
        });
    }
    let _ = orig;
}

/// Choisit une image sur le disque et l'ajoute aux images du document. Rend son identifiant.
fn importer_image(ed: &mut Editor) -> Option<String> {
    let f = rfd::FileDialog::new()
        .set_title("Image du jalon")
        .add_filter("Images", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
        .pick_file()?;
    let bytes = std::fs::read(&f).ok()?;
    let img = image::load_from_memory(&bytes).ok()?;
    // Vignette ronde : une image de 256 px suffit (le .wkt reste léger).
    let small = img.thumbnail(256, 256);
    let mut out = std::io::Cursor::new(Vec::new());
    small.write_to(&mut out, image::ImageFormat::Png).ok()?;
    let id = format!("img{}", new_id());
    ed.doc.images.insert(
        id.clone(),
        Arc::new(ImageData {
            mime: "image/png".into(),
            data: B64.encode(out.into_inner()),
        }),
    );
    Some(id)
}
