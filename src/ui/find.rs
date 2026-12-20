//! Barre « Rechercher dans la fiche » (Ctrl+F), en haut à droite de la toile : les
//! occurrences sont surlignées en miel, la courante en orange, et l'on peut les remplacer.

use super::widgets;
use crate::editor::Editor;
use crate::find::{self, Hit};
use crate::model::{Element, Kind};
use crate::render;
use crate::text::{self, Mode};
use crate::theme;
use egui::emath::Rot2;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, Id, Key, Modifiers, Pos2, Rect, Shape, Stroke, Ui,
};
use egui_phosphor::regular as ph;

const QUERY_ID: &str = "find-query";
const WITH_ID: &str = "find-with";

pub struct Bar {
    pub query: String,
    pub with: String,
    /// Majuscules et accents comptent.
    pub strict: bool,
    pub replace: bool,
    pub cur: usize,
    pub hits: Vec<Hit>,
    /// Donner la main au champ de recherche (texte tout sélectionné) à la prochaine image.
    focus: bool,
    /// Amener l'occurrence courante à l'écran.
    reveal: bool,
    last: Option<(String, bool)>,
}

impl Bar {
    fn new(query: String) -> Self {
        Self {
            query,
            with: String::new(),
            strict: false,
            replace: false,
            cur: 0,
            hits: Vec::new(),
            focus: true,
            reveal: true,
            last: None,
        }
    }

    fn refresh(&mut self, ed_page: usize, doc: &crate::model::Document) {
        self.hits = find::search(doc, &self.query, self.strict);
        let key = (self.query.clone(), self.strict);
        if self.last.as_ref() != Some(&key) {
            // Nouvelle recherche : première occurrence à partir de la page affichée.
            self.cur = self
                .hits
                .iter()
                .position(|h| h.page >= ed_page)
                .unwrap_or(0);
            self.reveal = true;
            self.last = Some(key);
        }
        if self.cur >= self.hits.len() {
            self.cur = 0;
        }
    }

    fn step(&mut self, d: isize) {
        let n = self.hits.len() as isize;
        if n > 0 {
            self.cur = (self.cur as isize + d).rem_euclid(n) as usize;
            self.reveal = true;
        }
    }
}

/// Ctrl+F : ouvre la barre (ou y revient), avec le texte sélectionné dans le bloc en cours d'écriture.
pub fn open(ed: &mut Editor, ctx: &egui::Context, now: f64) {
    let mut picked = None;
    if let Some(id) = ed.editing {
        if let (
            Some(state),
            Some(Element {
                kind: Kind::Text(t),
                ..
            }),
        ) = (
            egui::TextEdit::load_state(ctx, Id::new(("edit", id))),
            ed.doc.get(id),
        ) {
            if let Some(r) = state.cursor.char_range() {
                let (a, b) = (
                    r.primary.index.0.min(r.secondary.index.0),
                    r.primary.index.0.max(r.secondary.index.0),
                );
                let s: String = t.text.chars().skip(a).take(b - a).collect();
                let s = text::display_text(&s).0;
                if !s.trim().is_empty() && !s.contains('\n') {
                    picked = Some(s);
                }
            }
        }
        ed.finish_editing(now);
        ctx.memory_mut(|m| m.stop_text_input());
    }
    match ed.find.as_mut() {
        Some(bar) => {
            if let Some(s) = picked {
                bar.query = s;
            }
            bar.focus = true;
        }
        None => ed.find = Some(Bar::new(picked.unwrap_or_default())),
    }
}

/// Captures : barre ouverte sur `query`, avec la ligne « Remplacer » si `with` est donné.
pub fn demo(ed: &mut Editor, query: &str, with: Option<String>) {
    let mut bar = Bar::new(query.to_string());
    bar.focus = false;
    if let Some(w) = with {
        bar.replace = true;
        bar.with = w;
    }
    ed.find = Some(bar);
}

/// Surligne les occurrences sur la toile (après le rendu des pages).
pub fn paint(ed: &mut Editor, ui: &Ui, painter: &egui::Painter) {
    let Some(mut bar) = ed.find.take() else {
        return;
    };
    if ed.review.is_some() {
        return; // fermée en mode révision
    }
    bar.refresh(ed.page, &ed.doc);
    let z = ed.zoom;
    let clip = ed.canvas_rect;
    let mut cur_rect: Option<Rect> = None;
    let mut k = 0;
    while k < bar.hits.len() {
        // Les occurrences d'un même bloc se suivent : une seule mise en page par bloc.
        let id = bar.hits[k].id;
        let end = k + bar.hits[k..].iter().take_while(|h| h.id == id).count();
        let group = k..end;
        k = end;
        let page = bar.hits[group.start].page;
        let has_cur = group.contains(&bar.cur);
        let visible = ed.page_rect(page).intersects(clip);
        if ed.editing == Some(id) || !(visible || (has_cur && bar.reveal)) {
            continue;
        }
        let Some(e) = ed.doc.get(id) else { continue };
        let Kind::Text(t) = &e.kind else { continue };
        let lay = text::layout(painter, t, e.w, z, Mode::Display);
        let rot = Rot2::from_angle(e.rotation.to_radians());
        let origin = render::local_to_screen(
            e,
            ed.page_view(page),
            pos2(t.inner_left(), t.padding + t.label_height()),
        ) + rot * vec2(lay.anchor_dx, 0.0);
        let boxes = text::char_boxes(&lay.galley);
        for hi in group {
            let h = &bar.hits[hi];
            let (a, b) = (
                text::char_of_byte(&lay.map, h.range.start),
                text::char_of_byte(&lay.map, h.range.end),
            );
            // Un rectangle par rangée touchée.
            let mut rows: Vec<Rect> = Vec::new();
            for (ci, r, _) in &boxes {
                if *ci < a || *ci >= b.max(a + 1) {
                    continue;
                }
                match rows.last_mut() {
                    Some(last) if (last.center().y - r.center().y).abs() < 0.5 => {
                        *last = last.union(*r)
                    }
                    _ => rows.push(*r),
                }
            }
            let current = hi == bar.cur;
            for r in rows {
                let quad: Vec<Pos2> = [
                    r.left_top(),
                    r.right_top(),
                    r.right_bottom(),
                    r.left_bottom(),
                ]
                .iter()
                .map(|p| origin + rot * p.to_vec2())
                .collect();
                if current {
                    let screen = Rect::from_points(&quad);
                    cur_rect = Some(cur_rect.map_or(screen, |c| c.union(screen)));
                }
                if visible {
                    let (fill, stroke) = if current {
                        (
                            theme::ORANGE.gamma_multiply(0.42),
                            Stroke::new(1.5, theme::ORANGE_DARK),
                        )
                    } else {
                        (theme::HONEY.gamma_multiply(0.38), Stroke::NONE)
                    };
                    painter.add(Shape::convex_polygon(quad, fill, stroke));
                }
            }
        }
    }
    if bar.reveal {
        if let Some(h) = bar.hits.get(bar.cur) {
            ed.page = h.page;
            match cur_rect {
                Some(r) => ed.reveal(r.expand(8.0)),
                None => ed.scroll_to = Some(h.id),
            }
            ui.ctx().request_repaint();
        }
        bar.reveal = false;
    }
    ed.find = Some(bar);
}

/// La barre elle-même, posée en haut à droite de la toile.
pub fn bar(ctx: &egui::Context, ed: &mut Editor, now: f64) {
    if ed.review.is_some() {
        ed.find = None;
        return;
    }
    let Some(mut bar) = ed.find.take() else {
        return;
    };
    if !ed.canvas_rect.is_positive() {
        ed.find = Some(bar);
        return;
    }
    let qid = Id::new(QUERY_ID);
    let wid = Id::new(WITH_ID);
    let (q_focus, w_focus, nothing_focused) =
        ctx.memory(|m| (m.has_focus(qid), m.has_focus(wid), m.focused().is_none()));
    let mut close = false;
    let mut replace_one = false;
    let mut replace_all = false;
    ctx.input_mut(|i| {
        if q_focus && i.consume_key(Modifiers::SHIFT, Key::Enter) {
            bar.step(-1);
        } else if q_focus && i.consume_key(Modifiers::NONE, Key::Enter) {
            bar.step(1);
        }
        if w_focus && i.consume_key(Modifiers::NONE, Key::Enter) {
            replace_one = true;
        }
        if i.consume_key(Modifiers::SHIFT, Key::F3) {
            bar.step(-1);
        } else if i.consume_key(Modifiers::NONE, Key::F3) {
            bar.step(1);
        }
        if (q_focus || w_focus || (nothing_focused && ed.editing.is_none()))
            && i.consume_key(Modifiers::NONE, Key::Escape)
        {
            close = true;
        }
    });

    let anchor = ed.canvas_rect.right_top() + vec2(-16.0, 12.0);
    egui::Area::new(Id::new("find-bar"))
        .order(egui::Order::Foreground)
        .pivot(Align2::RIGHT_TOP)
        .fixed_pos(anchor)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(theme::SURFACE)
                .stroke(Stroke::new(1.0, theme::INK.gamma_multiply(0.08)))
                .corner_radius(CornerRadius::same(theme::R_MD))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: Color32::from_black_alpha(22),
                })
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 6.0);
                    ui.horizontal(|ui| {
                        let chevron = if bar.replace {
                            ph::CARET_DOWN
                        } else {
                            ph::CARET_RIGHT
                        };
                        if widgets::icon_btn(ui, chevron, "Remplacer", bar.replace).clicked() {
                            bar.replace = !bar.replace;
                        }
                        let resp = field(
                            ui,
                            qid,
                            &mut bar.query,
                            "Rechercher dans la fiche",
                            ph::MAGNIFYING_GLASS,
                        );
                        if bar.focus {
                            select_all(ui, qid, &bar.query);
                            resp.request_focus();
                            bar.focus = false;
                        }
                        let (label, color) = match (bar.query.trim().is_empty(), bar.hits.len()) {
                            (true, _) => (String::new(), theme::MUTED),
                            (false, 0) => ("Aucun résultat".to_string(), theme::SPELL),
                            (false, n) => (format!("{} / {}", bar.cur + 1, n), theme::INK2),
                        };
                        ui.add_sized(
                            vec2(92.0, 28.0),
                            egui::Label::new(
                                egui::RichText::new(label)
                                    .font(theme::semibold(11.5))
                                    .color(color),
                            ),
                        );
                        if widgets::icon_btn(
                            ui,
                            "Aa",
                            "Respecter les majuscules et les accents",
                            bar.strict,
                        )
                        .clicked()
                        {
                            bar.strict = !bar.strict;
                        }
                        let some = !bar.hits.is_empty();
                        if ui
                            .add_enabled_ui(some, |ui| {
                                widgets::icon_btn(ui, ph::ARROW_UP, "Précédent (Maj+Entrée)", false)
                            })
                            .inner
                            .clicked()
                        {
                            bar.step(-1);
                        }
                        if ui
                            .add_enabled_ui(some, |ui| {
                                widgets::icon_btn(ui, ph::ARROW_DOWN, "Suivant (Entrée)", false)
                            })
                            .inner
                            .clicked()
                        {
                            bar.step(1);
                        }
                        if widgets::icon_btn(ui, ph::X, "Fermer (Échap)", false).clicked() {
                            close = true;
                        }
                    });
                    if bar.replace {
                        ui.horizontal(|ui| {
                            ui.add_space(32.0);
                            field(ui, wid, &mut bar.with, "Remplacer par", ph::SWAP);
                            let some = !bar.hits.is_empty();
                            ui.add_enabled_ui(some, |ui| {
                                if widgets::ghost(ui, "", "Remplacer")
                                    .on_hover_text("Remplacer cette occurrence (Entrée)")
                                    .clicked()
                                {
                                    replace_one = true;
                                }
                                if widgets::ghost(ui, "", "Tout")
                                    .on_hover_text("Remplacer toutes les occurrences")
                                    .clicked()
                                {
                                    replace_all = true;
                                }
                            });
                        });
                    }
                });
        });

    if replace_one {
        if let Some(h) = bar.hits.get(bar.cur).cloned() {
            if ed.doc.get(h.id).is_some_and(|e| e.locked) {
                ed.toast =
                    Some("Ce bloc est verrouillé : déverrouille-le pour le modifier.".into());
            } else {
                ed.checkpoint();
                if let Some(Element {
                    kind: Kind::Text(t),
                    ..
                }) = ed.doc.get_mut(h.id)
                {
                    find::replace_in(&mut t.text, h.shown.clone(), &bar.with);
                }
                ed.touched(now);
                // On passe à l'occurrence suivante, sans retomber sur le texte qu'on vient de poser.
                let old = bar.cur;
                bar.refresh(ed.page, &ed.doc);
                let span = h.range.start..h.range.start + bar.with.len();
                let inside = bar
                    .hits
                    .iter()
                    .filter(|x| x.id == h.id && span.contains(&x.range.start))
                    .count();
                bar.cur = if bar.hits.is_empty() {
                    0
                } else {
                    (old + inside) % bar.hits.len()
                };
                bar.reveal = true;
            }
        }
    }
    if replace_all && !bar.hits.is_empty() {
        ed.checkpoint();
        let n = find::replace_all(&mut ed.doc, &bar.hits, &bar.with);
        let locked = bar.hits.len() - n;
        ed.touched(now);
        bar.refresh(ed.page, &ed.doc);
        let s = if n > 1 { "s" } else { "" };
        ed.toast = Some(match locked {
            0 => format!("{n} occurrence{s} remplacée{s}."),
            l => format!("{n} occurrence{s} remplacée{s} ({l} dans des blocs verrouillés, laissée{} telle{}).", if l > 1 { "s" } else { "" }, if l > 1 { "s" } else { "" }),
        });
    }
    if !close {
        ed.find = Some(bar);
    }
}

fn field(ui: &mut Ui, id: Id, s: &mut String, hint: &str, icon: &str) -> egui::Response {
    egui::Frame::new()
        .fill(theme::HOVER)
        .corner_radius(CornerRadius::same(theme::R_SM))
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                vec2(224.0, 22.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.label(egui::RichText::new(icon).size(14.0).color(theme::MUTED));
                    ui.add(
                        egui::TextEdit::singleline(s)
                            .id(id)
                            .frame(egui::Frame::NONE)
                            .margin(egui::Margin::ZERO)
                            .vertical_align(egui::Align::Center)
                            .min_size(vec2(0.0, 22.0))
                            .desired_width(200.0)
                            .hint_text(hint)
                            .font(theme::body(13.0)),
                    )
                },
            )
            .inner
        })
        .inner
}

fn select_all(ui: &Ui, id: Id, s: &str) {
    let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
    let n = s.chars().count();
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(n),
        )));
    state.store(ui.ctx(), id);
}
