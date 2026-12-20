//! Panneau « Langues » : les outils des langues vivantes, sur le moteur `crate::langues`.
//!
//! - clavier : les caractères qui manquent au clavier français (ñ, ß, ə…), tapés là où est le
//!   curseur ; sans texte en cours d'écriture, le caractère est copié ;
//! - conjugaison : un verbe, ses temps, le tableau à insérer dans la fiche ;
//! - vocabulaire : une liste « dog = chien » à insérer, et un petit test qui pardonne les
//!   accents oubliés et les fautes de frappe (en le disant) ;
//! - faux amis de la langue choisie.

use super::widgets;
use crate::editor::Editor;
use crate::langues::{self, Conjugaison, Correction, Langue};
use crate::model::*;
use crate::{motion, theme};
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, Id, Key, Rect, RichText, Sense, Stroke, StrokeKind,
    Ui,
};
use egui_phosphor::regular as ph;

pub struct State {
    pub langue: Langue,
    pub verbe: String,
    pub temps: usize,
    /// Dernière recherche (langue, verbe) et son résultat : la conjugaison n'est pas
    /// recalculée à chaque image.
    cache: Option<(Langue, String, Option<Conjugaison>)>,
    pub vocab: String,
    pub quiz: Option<Quiz>,
    pub faux_amis_tous: bool,
    /// Le champ de réponse du test avait le focus : le clavier y écrit.
    quiz_focus: bool,
    /// Message bref sous le clavier (« é copié »), et son heure.
    note: Option<(String, f64)>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            langue: Langue::Anglais,
            verbe: String::new(),
            temps: 0,
            cache: None,
            vocab: String::new(),
            quiz: None,
            faux_amis_tous: false,
            quiz_focus: false,
            note: None,
        }
    }
}

impl State {
    /// Démo : lance le test sur la liste en cours, la première réponse tapée avec un accent
    /// oublié, déjà corrigée.
    pub fn start_demo_test(&mut self) {
        let paires = langues::lire_vocab(&self.vocab);
        if paires.is_empty() {
            return;
        }
        let mut q = Quiz::new(paires, false, 7);
        let attendu = q.question().1.to_string();
        q.reponse = attendu.replace('è', "e").replace('é', "e");
        let v = langues::correspond(&q.reponse, &attendu);
        if v.acceptee() {
            q.justes += 1;
        }
        q.verdict = Some(v);
        self.quiz = Some(q);
    }
}

pub struct Quiz {
    paires: Vec<(String, String)>,
    ordre: Vec<usize>,
    i: usize,
    reponse: String,
    verdict: Option<Correction>,
    justes: usize,
    /// Faux : on donne le mot étranger, on attend le français. Vrai : l'inverse.
    inverse: bool,
}

impl Quiz {
    fn new(paires: Vec<(String, String)>, inverse: bool, graine: u64) -> Self {
        // Mélange de Fisher-Yates, graine prise sur l'horloge.
        let mut ordre: Vec<usize> = (0..paires.len()).collect();
        let mut x = graine | 1;
        for k in (1..ordre.len()).rev() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            ordre.swap(k, (x % (k as u64 + 1)) as usize);
        }
        Self {
            paires,
            ordre,
            i: 0,
            reponse: String::new(),
            verdict: None,
            justes: 0,
            inverse,
        }
    }
    fn question(&self) -> (&str, &str) {
        let (a, b) = &self.paires[self.ordre[self.i]];
        if self.inverse {
            (b, a)
        } else {
            (a, b)
        }
    }
    fn fini(&self) -> bool {
        self.i >= self.ordre.len()
    }
}

pub fn panel(ui: &mut Ui, st: &mut State, ed: &mut Editor, now: f64) {
    if let Some(l) = choix_langue(ui, st.langue) {
        st.langue = l;
        st.temps = 0;
        st.faux_amis_tous = false;
        st.quiz = None;
    }

    clavier(ui, st, ed, now);
    conjugaison(ui, st, ed, now);
    vocabulaire(ui, st, ed, now);
    faux_amis(ui, st);
}

/// Les langues en grille de 2 × 3 : une pastille de couleur à l'initiale de la langue (dans
/// son écriture pour l'arabe) et le nom en entier, jamais tassé. Le choix courant prend le
/// lavis orange des autres grilles de choix (cartes, symboles).
fn choix_langue(ui: &mut Ui, courante: Langue) -> Option<Langue> {
    let (cols, gap, h) = (2usize, 6.0, 40.0);
    let w = ((ui.available_width() - gap * (cols - 1) as f32) / cols as f32).floor();
    let mut out = None;
    for rangee in Langue::TOUTES.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for l in rangee {
                if langue_tile(ui, *l, vec2(w, h), *l == courante).clicked() && *l != courante {
                    out = Some(*l);
                }
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
    out
}

/// Couleur et initiale de chaque langue.
fn pastille(l: Langue) -> (Color32, &'static str) {
    match l {
        Langue::Anglais => (Color32::from_rgb(0x2F, 0x7F, 0xD8), "EN"),
        Langue::Espagnol => (Color32::from_rgb(0xE5, 0x48, 0x4D), "ES"),
        Langue::Allemand => (Color32::from_rgb(0x1A, 0x15, 0x12), "DE"),
        Langue::Italien => (Color32::from_rgb(0x2F, 0xA3, 0x6B), "IT"),
        Langue::Arabe => (Color32::from_rgb(0x0E, 0x8F, 0x7E), "ع"),
        Langue::Francais => (Color32::from_rgb(0x8B, 0x5C, 0xF6), "FR"),
    }
}

/// Case d'une langue : survol en fondu (150 ms), appui à 0,97 ; le choix ne bouge pas, il
/// change de couleur (on en change rarement, rien ne doit danser).
fn langue_tile(ui: &mut Ui, l: Langue, size: egui::Vec2, choisie: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let id = Id::new(("langue-case", l.code()));
    let hover = motion::animate(
        ui.ctx(),
        id.with("h"),
        if resp.hovered() && !choisie { 1.0 } else { 0.0 },
        0.15,
        motion::ease_out,
    );
    let s = motion::press(ui.ctx(), id, resp.is_pointer_button_down_on());
    let r = Rect::from_center_size(rect.center(), rect.size() * s);
    let p = ui.painter();
    if choisie {
        p.rect_filled(r, 11.0, theme::ORANGE_WASH);
        p.rect_stroke(r, 11.0, Stroke::new(1.5, theme::ORANGE), StrokeKind::Inside);
    } else {
        p.rect_filled(r, 11.0, widgets::lerp(theme::SURFACE, theme::HOVER, hover));
        p.rect_stroke(r, 11.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    }
    let (couleur, initiale) = pastille(l);
    let badge = Rect::from_center_size(
        pos2(r.left() + 8.0 + 12.0 * s, r.center().y),
        vec2(24.0, 24.0) * s,
    );
    p.rect_filled(badge, 7.0, couleur);
    let f = if l == Langue::Arabe {
        egui::FontId::proportional(15.0 * s)
    } else {
        theme::bold(9.5 * s)
    };
    p.text(
        badge.center(),
        Align2::CENTER_CENTER,
        initiale,
        f,
        Color32::WHITE,
    );
    p.text(
        pos2(badge.right() + 8.0, r.center().y),
        Align2::LEFT_CENTER,
        l.nom(),
        theme::semibold(12.5 * s),
        if choisie {
            theme::ORANGE_DARK
        } else {
            theme::INK
        },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Texte prêt à dessiner : l'arabe dans sa police, de droite à gauche (voir `crate::arabe`).
fn v(s: &str, font: egui::FontId, color: Color32) -> egui::text::LayoutJob {
    crate::arabe::job(s, font, color)
}

/// Dessine une ligne de texte (arabe compris) ancrée en `pos` ; renvoie son rectangle.
fn peindre(
    p: &egui::Painter,
    pos: egui::Pos2,
    align: Align2,
    s: &str,
    font: egui::FontId,
    color: Color32,
) -> Rect {
    let g = p.layout_job(v(s, font, color));
    let r = align.anchor_size(pos, g.size());
    p.galley(r.min, g, color);
    r
}

// ---------------------------------------------------------------------------------------------
// Clavier
// ---------------------------------------------------------------------------------------------

fn clavier(ui: &mut Ui, st: &mut State, ed: &mut Editor, now: f64) {
    widgets::section(
        ui,
        if st.langue == Langue::Anglais {
            "Phonétique"
        } else {
            "Clavier"
        },
    );
    let touches = langues::clavier(st.langue);
    let mut tape = None;
    // L'arabe se lit de droite à gauche : son alphabet aussi.
    let sens = if st.langue == Langue::Arabe {
        egui::Layout::right_to_left(egui::Align::Min)
    } else {
        egui::Layout::left_to_right(egui::Align::Min)
    };
    ui.with_layout(sens.with_main_wrap(true), |ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        for (c, info) in touches {
            // Une voyelle seule se pose sur un cercle pointillé, pour se voir.
            let etiquette = if crate::arabe::est_signe(c.chars().next().unwrap_or(' ')) {
                format!("\u{25CC}{c}")
            } else {
                c.to_string()
            };
            if key_tile(ui, &etiquette, ("touche", st.langue, *c))
                .on_hover_text(*info)
                .clicked()
            {
                tape = Some(*c);
            }
        }
    });
    if let Some(c) = tape {
        if st.quiz_focus && st.quiz.is_some() {
            if let Some(q) = &mut st.quiz {
                q.reponse.push_str(c);
                ui.ctx()
                    .memory_mut(|m| m.request_focus(Id::new("langues-reponse")));
            }
        } else if !ed.insert_text(ui.ctx(), c, now) {
            ui.ctx().copy_text(c.to_string());
            st.note = Some((format!("« {c} » copié : colle-le où tu veux."), now));
        }
    }
    let hint = match &st.note {
        Some((t, at)) if now - at < 2.5 => t.clone(),
        _ => "Clique dans un texte, puis sur une touche.".into(),
    };
    ui.add_space(2.0);
    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED));
}

/// Touche du clavier : survol en fondu (150 ms), appui à 0,97. Ni ombre ni rebond : on en
/// tape beaucoup d'affilée.
fn key_tile(
    ui: &mut Ui,
    label: &str,
    salt: impl std::hash::Hash + std::fmt::Debug,
) -> egui::Response {
    let arabe = crate::arabe::contient_arabe(label);
    let font = egui::FontId::proportional(if arabe { 20.0 } else { 16.0 });
    let g = ui.painter().layout_job(v(label, font, theme::INK));
    // Touches arabes toutes de même largeur : la grille reste droite.
    let w = if arabe {
        44.0
    } else {
        (g.size().x + 16.0).max(34.0)
    };
    let (rect, resp) =
        ui.allocate_exact_size(vec2(w, if arabe { 40.0 } else { 34.0 }), Sense::click());
    let id = Id::new(("langues-key", salt));
    let hover = motion::animate(
        ui.ctx(),
        id.with("h"),
        if resp.hovered() { 1.0 } else { 0.0 },
        0.15,
        motion::ease_out,
    );
    let s = motion::press(ui.ctx(), id, resp.is_pointer_button_down_on());
    let r = Rect::from_center_size(rect.center(), rect.size() * s);
    let p = ui.painter();
    p.rect_filled(
        r,
        9.0,
        widgets::lerp(theme::SURFACE, theme::ORANGE_WASH, hover),
    );
    p.rect_stroke(
        r,
        9.0,
        Stroke::new(1.0, widgets::lerp(theme::BORDER, theme::ORANGE_SOFT, hover)),
        StrokeKind::Inside,
    );
    let size = g.size() * s;
    p.galley(r.center() - size * 0.5, g, theme::INK);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

// ---------------------------------------------------------------------------------------------
// Conjugaison
// ---------------------------------------------------------------------------------------------

fn conjugaison(ui: &mut Ui, st: &mut State, ed: &mut Editor, now: f64) {
    widgets::section(ui, "Conjugaison");
    let exemple = match st.langue {
        Langue::Anglais => "go, take, give up…",
        Langue::Espagnol => "tener, ir, levantarse…",
        Langue::Allemand => "fahren, aufstehen…",
        Langue::Italien => "essere, andare, finire…",
        Langue::Francais => "aller, finir, prendre…",
        Langue::Arabe => "كتب، يدرس, écrire…",
    };
    champ(ui, ph::MAGNIFYING_GLASS, |ui, w| {
        ui.add(
            egui::TextEdit::singleline(&mut st.verbe)
                .hint_text(exemple)
                .frame(egui::Frame::NONE)
                .vertical_align(egui::Align::Center)
                .desired_width(w),
        );
    });
    let q = st.verbe.trim().to_string();
    if q.is_empty() {
        return;
    }
    let fresh = !matches!(&st.cache, Some((l, v, _)) if *l == st.langue && *v == q);
    if fresh {
        st.cache = Some((st.langue, q.clone(), langues::conjuguer(st.langue, &q)));
        st.temps = 0;
    }
    let Some((_, _, Some(c))) = &st.cache else {
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "Je ne connais pas « {q} » en {}.",
                st.langue.nom().to_lowercase()
            ))
            .size(12.0)
            .color(theme::INK2),
        );
        return;
    };
    let c = c.clone();
    ui.add_space(10.0);
    // En-tête : infinitif, traduction, groupe.
    ui.horizontal_wrapped(|ui| {
        let taille = if c.langue == Langue::Arabe {
            24.0
        } else {
            18.0
        };
        ui.label(v(&c.infinitif, theme::bold(taille), theme::INK));
        if let Some(fr) = &c.traduction_fr {
            ui.label(
                RichText::new(format!("· {fr}"))
                    .size(14.0)
                    .color(theme::INK2),
            );
        }
    });
    ui.label(v(&c.groupe, egui::FontId::proportional(11.5), theme::MUTED));
    ui.add_space(8.0);
    // Temps : une liste déroulante (les noms espagnols ou allemands sont longs).
    st.temps = st.temps.min(c.temps.len().saturating_sub(1));
    let Some(t) = c.temps.get(st.temps) else {
        return;
    };
    egui::ComboBox::from_id_salt("langues-temps")
        .width(ui.available_width() - 4.0)
        .selected_text(v(&t.nom, theme::semibold(13.0), theme::INK))
        .show_ui(ui, |ui| {
            for (k, tt) in c.temps.iter().enumerate() {
                ui.selectable_value(
                    &mut st.temps,
                    k,
                    v(&tt.nom, egui::FontId::proportional(13.0), theme::INK),
                );
            }
        });
    ui.add_space(8.0);
    // Le tableau, sur une carte blanche.
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(theme::R_MD))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            let col = t
                .formes
                .iter()
                .map(|(p, _)| {
                    ui.painter()
                        .layout_no_wrap(p.clone(), egui::FontId::proportional(13.0), theme::MUTED)
                        .size()
                        .x
                })
                .fold(0.0f32, f32::max)
                + 14.0;
            if c.langue == Langue::Arabe {
                // Tableau arabe, de droite à gauche : pronom à droite, forme au milieu, sens
                // en français à gauche, en petit.
                for (pronom, forme) in &t.formes {
                    let (ar, fr) = pronom.split_once(" · ").unwrap_or((pronom, ""));
                    let (r, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
                    let p = ui.painter();
                    let pr = peindre(
                        p,
                        pos2(r.right(), r.center().y),
                        Align2::RIGHT_CENTER,
                        ar,
                        egui::FontId::proportional(16.0),
                        theme::MUTED,
                    );
                    peindre(
                        p,
                        pos2(pr.left() - 18.0, r.center().y),
                        Align2::RIGHT_CENTER,
                        forme,
                        egui::FontId::proportional(21.0),
                        theme::INK,
                    );
                    p.text(
                        pos2(r.left(), r.center().y),
                        Align2::LEFT_CENTER,
                        fr,
                        egui::FontId::proportional(11.5),
                        theme::MUTED,
                    );
                }
            } else {
                for (pronom, forme) in &t.formes {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(col, 26.0), Sense::hover());
                        ui.painter().text(
                            pos2(r.left(), r.center().y),
                            Align2::LEFT_CENTER,
                            pronom,
                            egui::FontId::proportional(13.0),
                            theme::MUTED,
                        );
                        ui.label(
                            RichText::new(forme)
                                .font(theme::semibold(14.0))
                                .color(theme::INK),
                        );
                    });
                }
            }
        });
    for n in &c.notes {
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("{}  {n}", ph::INFO))
                .size(11.5)
                .color(theme::INK2),
        );
    }
    ui.add_space(10.0);
    if widgets::secondary(ui, ph::TABLE, "Insérer le tableau", Some(theme::ORANGE))
        .on_hover_text("Ajoute ce temps dans la fiche, verbes en gras")
        .clicked()
    {
        ed.add(tableau(&c, t), now);
    }
}

/// L'encadré « tableau de conjugaison » inséré dans la fiche (verbes en gras).
pub fn tableau(c: &Conjugaison, t: &langues::Temps) -> Element {
    let mut texte = String::new();
    for (pronom, forme) in &t.formes {
        if c.langue == Langue::Arabe {
            let ar = pronom.split(" · ").next().unwrap_or(pronom);
            texte.push_str(&format!("{ar}\u{2003}**{forme}**\n"));
        } else {
            texte.push_str(&format!("{pronom}\u{2003}**{forme}**\n"));
        }
    }
    // L'arabe vocalisé a besoin d'un corps plus grand pour que les harakat se lisent.
    let corps = if c.langue == Langue::Arabe {
        19.0
    } else {
        15.0
    };
    let mut tp = TextProps::new(texte.trim_end(), "Montserrat", corps, Rgba::hex(0x1A1512));
    tp.fill = Some(Rgba::hex(0xFFF0E4));
    tp.accent = Some(Rgba::hex(0xFF6A1A));
    tp.label = Some(match (&c.traduction_fr, c.langue) {
        (Some(fr), Langue::Arabe) => format!(
            "Arabe · {fr} · {}",
            t.nom.split(" · ").next().unwrap_or(&t.nom)
        ),
        _ => format!("{} · {}", c.infinitif, t.nom),
    });
    tp.radius = 14.0;
    tp.padding = 16.0;
    tp.line_height = 1.5;
    let h = 56.0 + t.formes.len() as f32 * corps * 1.55;
    Element::new(0.0, 0.0, 360.0, h, Kind::Text(tp))
}

/// Champ de saisie arrondi avec une icône, comme la recherche des cartes.
fn champ(ui: &mut Ui, icon: &str, add: impl FnOnce(&mut Ui, f32)) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::INK.gamma_multiply(0.12)))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(egui::Margin::symmetric(12, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(icon).color(theme::MUTED));
                let w = ui.available_width();
                add(ui, w);
            });
        });
}

// ---------------------------------------------------------------------------------------------
// Vocabulaire
// ---------------------------------------------------------------------------------------------

fn vocabulaire(ui: &mut Ui, st: &mut State, ed: &mut Editor, now: f64) {
    widgets::section(ui, "Vocabulaire");
    if st.quiz.is_some() {
        test(ui, st);
        return;
    }
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::INK.gamma_multiply(0.12)))
        .corner_radius(CornerRadius::same(theme::R_MD))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            let hint = match st.langue {
                Langue::Anglais => "dog = chien\nto borrow = emprunter",
                Langue::Espagnol => "el perro = le chien\nla playa = la plage",
                Langue::Allemand => "der Hund = le chien\ndie Schule = l'école",
                Langue::Italien => "il cane = le chien\nla scuola = l'école",
                Langue::Francais => "le chien = dog",
                Langue::Arabe => "كِتاب = livre",
            };
            ui.add(
                egui::TextEdit::multiline(&mut st.vocab)
                    .hint_text(v(hint, egui::FontId::proportional(14.0), theme::MUTED))
                    .frame(egui::Frame::NONE)
                    .desired_rows(5)
                    .desired_width(f32::INFINITY),
            );
        });
    let paires = langues::lire_vocab(&st.vocab);
    ui.add_space(4.0);
    ui.label(
        RichText::new(match paires.len() {
            0 => "Un mot par ligne : « mot = traduction ».".to_string(),
            1 => "1 mot".to_string(),
            n => format!("{n} mots"),
        })
        .size(11.5)
        .color(theme::MUTED),
    );
    if paires.is_empty() {
        return;
    }
    // Le champ montre les lettres telles qu'on les tape ; l'aperçu, l'arabe tel qu'il se lit.
    if paires
        .iter()
        .any(|(a, b)| crate::arabe::contient_arabe(a) || crate::arabe::contient_arabe(b))
    {
        ui.add_space(6.0);
        for (a, b) in paires.iter().take(8) {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
            let p = ui.painter();
            peindre(
                p,
                pos2(r.right() - 4.0, r.center().y),
                Align2::RIGHT_CENTER,
                a,
                egui::FontId::proportional(19.0),
                theme::INK,
            );
            peindre(
                p,
                pos2(r.left() + 4.0, r.center().y),
                Align2::LEFT_CENTER,
                b,
                egui::FontId::proportional(13.0),
                theme::INK2,
            );
        }
        if paires.len() > 8 {
            ui.label(
                RichText::new(format!("… et {} autres", paires.len() - 8))
                    .size(11.5)
                    .color(theme::MUTED),
            );
        }
    }
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if widgets::primary(ui, ph::LIGHTNING, "Se tester").clicked() {
            st.quiz = Some(Quiz::new(paires.clone(), false, (now * 1000.0) as u64));
        }
        if widgets::secondary(ui, ph::LIST_BULLETS, "Insérer la liste", None)
            .on_hover_text("Ajoute la liste dans la fiche")
            .clicked()
        {
            let texte: String = paires
                .iter()
                .map(|(a, b)| format!("**{a}** — {b}\n"))
                .collect();
            let mut tp = TextProps::new(texte.trim_end(), "Montserrat", 15.0, Rgba::hex(0x1A1512));
            tp.fill = Some(Rgba::hex(0xFFFFFF));
            tp.accent = Some(Rgba::hex(0x6EC1E4));
            tp.label = Some(format!("Vocabulaire · {}", st.langue.nom()));
            tp.radius = 14.0;
            tp.padding = 16.0;
            tp.line_height = 1.5;
            let h = 56.0 + paires.len() as f32 * 23.0;
            ed.add(Element::new(0.0, 0.0, 420.0, h, Kind::Text(tp)), now);
        }
    });
}

fn test(ui: &mut Ui, st: &mut State) {
    let langue = st.langue;
    let Some(q) = &mut st.quiz else { return };
    let total = q.ordre.len();
    // Avancement : une barre fine, orange pour ce qui est fait.
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    let fait = motion::animate(
        ui.ctx(),
        Id::new("langues-avance"),
        q.i as f32 / total.max(1) as f32,
        0.25,
        motion::ease_out,
    );
    ui.painter().rect_filled(r, 3.0, theme::PAPER2);
    ui.painter().rect_filled(
        Rect::from_min_size(r.min, vec2(r.width() * fait, r.height())),
        3.0,
        theme::ORANGE,
    );
    ui.add_space(10.0);

    if q.fini() {
        let bien = q.justes * 100 / total.max(1);
        ui.label(
            RichText::new(format!("{} / {total}", q.justes))
                .font(theme::bold(28.0))
                .color(theme::INK),
        );
        ui.label(
            RichText::new(match bien {
                100 => "Sans faute, bravo !",
                80..=99 => "Très bien, presque tout est su.",
                50..=79 => "C'est en bonne voie : refais le test demain.",
                _ => "Relis la liste et retente : ça rentre à force de revoir.",
            })
            .size(13.0)
            .color(theme::INK2),
        );
        ui.add_space(10.0);
        let mut quitter = false;
        let mut refaire = None;
        ui.horizontal_wrapped(|ui| {
            if widgets::primary(ui, ph::ARROW_CLOCKWISE, "Recommencer").clicked() {
                refaire = Some(q.inverse);
            }
            if widgets::secondary(ui, ph::ARROWS_LEFT_RIGHT, "Dans l'autre sens", None).clicked() {
                refaire = Some(!q.inverse);
            }
            if widgets::ghost(ui, ph::X, "Fermer").clicked() {
                quitter = true;
            }
        });
        if let Some(inv) = refaire {
            let graine = ui.input(|i| (i.time * 1000.0) as u64);
            *q = Quiz::new(std::mem::take(&mut q.paires), inv, graine);
        }
        if quitter {
            st.quiz = None;
        }
        return;
    }

    let (mot, attendu) = q.question();
    let (mot, attendu) = (mot.to_string(), attendu.to_string());
    ui.label(
        RichText::new(format!(
            "{} / {total}  ·  {}",
            q.i + 1,
            if q.inverse {
                format!("en {}", langue.nom().to_lowercase())
            } else {
                "en français".into()
            }
        ))
        .size(11.5)
        .color(theme::MUTED),
    );
    ui.add_space(2.0);
    let taille = if crate::arabe::contient_arabe(&mot) {
        28.0
    } else {
        22.0
    };
    ui.label(v(&mot, theme::bold(taille), theme::INK));
    ui.add_space(8.0);

    let rid = Id::new("langues-reponse");
    let mut valider = false;
    let reponse = champ_reponse(ui, rid, &mut q.reponse, q.verdict);
    if crate::arabe::contient_arabe(&q.reponse) {
        ui.label(v(
            &format!("Tu as écrit : {}", q.reponse),
            egui::FontId::proportional(15.0),
            theme::INK2,
        ));
    }
    st.quiz_focus =
        reponse.has_focus() || (st.quiz_focus && !ui.input(|i| i.pointer.any_pressed()));
    if reponse.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        valider = true;
    }
    if q.verdict.is_none() && !reponse.has_focus() && q.reponse.is_empty() {
        ui.ctx().memory_mut(|m| m.request_focus(rid));
    }

    if let Some(verdict) = q.verdict {
        let (couleur, texte) = match verdict {
            Correction::Exact => (theme::SUCCESS, "Juste !".to_string()),
            Correction::PresqueAccents if crate::arabe::contient_arabe(&attendu) => (
                theme::ORANGE_DARK,
                format!("Juste, mais attention à la hamza : {attendu}"),
            ),
            Correction::PresqueAccents => (
                theme::ORANGE_DARK,
                format!("Juste, mais attention aux accents : {attendu}"),
            ),
            Correction::FauteDeFrappe => (theme::ORANGE_DARK, format!("Presque : {attendu}")),
            Correction::Faux => (theme::SPELL, format!("La réponse : {attendu}")),
        };
        ui.add_space(6.0);
        // Le verdict apparaît en fondu (180 ms) : il remplace le champ dans le regard.
        let a = motion::animate(
            ui.ctx(),
            Id::new(("langues-verdict", q.i)),
            1.0,
            0.18,
            motion::ease_out,
        );
        ui.label(v(
            &texte,
            theme::semibold(13.5),
            couleur.gamma_multiply(a.max(0.01)),
        ));
        ui.add_space(8.0);
        if widgets::primary(
            ui,
            ph::ARROW_RIGHT,
            if q.i + 1 == total {
                "Voir le score"
            } else {
                "Suivant"
            },
        )
        .clicked()
        {
            valider = true;
        }
    } else {
        ui.add_space(8.0);
        if widgets::primary(ui, ph::CHECK, "Vérifier").clicked() {
            valider = true;
        }
    }
    ui.add_space(4.0);
    ui.label(
        RichText::new("Entrée pour valider · les accents oubliés sont signalés, pas comptés faux.")
            .size(11.0)
            .color(theme::MUTED),
    );
    if widgets::ghost(ui, ph::X, "Arrêter le test").clicked() {
        st.quiz = None;
        return;
    }

    if valider {
        if q.verdict.is_none() {
            if !q.reponse.trim().is_empty() {
                let v = langues::correspond(&q.reponse, &attendu);
                if v.acceptee() {
                    q.justes += 1;
                }
                q.verdict = Some(v);
            }
        } else {
            q.i += 1;
            q.reponse.clear();
            q.verdict = None;
        }
        ui.ctx().memory_mut(|m| m.request_focus(rid));
    }
}

/// Champ de réponse : son contour prend la couleur du verdict.
fn champ_reponse(
    ui: &mut Ui,
    id: Id,
    texte: &mut String,
    verdict: Option<Correction>,
) -> egui::Response {
    let bord = match verdict {
        None => theme::INK.gamma_multiply(0.18),
        Some(Correction::Exact) => theme::SUCCESS,
        Some(Correction::Faux) => theme::SPELL,
        Some(_) => theme::HONEY,
    };
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.5, bord))
        .corner_radius(CornerRadius::same(theme::R_MD))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.add_enabled(
                verdict.is_none(),
                egui::TextEdit::singleline(texte)
                    .id(id)
                    .hint_text("Ta réponse")
                    .font(egui::FontId::proportional(16.0))
                    .frame(egui::Frame::NONE)
                    .desired_width(f32::INFINITY),
            )
        })
        .inner
}

// ---------------------------------------------------------------------------------------------
// Faux amis
// ---------------------------------------------------------------------------------------------

fn faux_amis(ui: &mut Ui, st: &mut State) {
    let liste = langues::faux_amis(st.langue);
    if liste.is_empty() {
        return;
    }
    widgets::section(ui, "Faux amis");
    let n = if st.faux_amis_tous {
        liste.len()
    } else {
        liste.len().min(5)
    };
    for (mot, sens, piege) in &liste[..n] {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(
                RichText::new(*mot)
                    .font(theme::semibold(13.5))
                    .color(theme::INK),
            );
            ui.label(
                RichText::new(format!("= {sens}"))
                    .size(13.0)
                    .color(theme::INK2),
            );
        });
        ui.label(
            RichText::new(format!("et non « {piege} »"))
                .size(11.5)
                .color(theme::SPELL.gamma_multiply(0.85)),
        );
        ui.add_space(6.0);
    }
    if liste.len() > 5 {
        let texte = if st.faux_amis_tous {
            "Moins".to_string()
        } else {
            format!("Les {} faux amis", liste.len())
        };
        if widgets::ghost(
            ui,
            if st.faux_amis_tous {
                ph::CARET_UP
            } else {
                ph::CARET_DOWN
            },
            &texte,
        )
        .clicked()
        {
            st.faux_amis_tous = !st.faux_amis_tous;
        }
    }
}
