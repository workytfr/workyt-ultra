//! « Relecture avec Foxy » : la liste des fautes de la fiche, expliquées simplement,
//! et le menu de correction du clic droit (comme dans un traitement de texte).

use super::widgets;
use crate::art::ArtCache;
use crate::editor::Editor;
use crate::lang::{self, Issue, IssueKind};
use crate::model::*;
use crate::{storage, theme};
use egui::{vec2, Color32, RichText, Ui};
use egui_phosphor::regular as ph;

fn kind_color(k: IssueKind) -> Color32 {
    match k {
        IssueKind::Spelling => theme::SPELL,
        IssueKind::Grammar => theme::GRAMMAR,
        IssueKind::Typography => theme::MUTED,
    }
}

fn text_of(ed: &Editor, id: u64) -> Option<String> {
    match ed.doc.get(id) {
        Some(Element {
            kind: Kind::Text(t),
            ..
        }) => Some(t.text.clone()),
        _ => None,
    }
}

/// Propositions pour une faute : remplacements de la règle, ou suggestions du dictionnaire.
fn proposals(word: &str, issue: &Issue) -> Vec<String> {
    if !issue.replacements.is_empty() {
        issue.replacements.clone()
    } else if issue.kind == IssueKind::Spelling {
        lang::suggest(word)
    } else {
        Vec::new()
    }
}

fn learn(word: &str) {
    lang::add_to_personal(word);
    storage::save_personal_dictionary(&lang::personal_words());
}

/// Menu du clic droit sur un mot souligné.
pub fn issue_menu(ui: &mut Ui, ed: &mut Editor, id: u64, issue: &Issue, now: f64) {
    let Some(text) = text_of(ed, id) else { return };
    let Some(word) = text.get(issue.range.clone()).map(str::to_string) else {
        return;
    };
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
        ui.painter()
            .circle_filled(r.center(), 4.0, kind_color(issue.kind));
        ui.label(
            RichText::new(&issue.title)
                .font(theme::bold(13.0))
                .color(theme::INK),
        );
    });
    let props = proposals(&word, issue);
    if props.is_empty() {
        ui.label(
            RichText::new("Pas de proposition : vérifie le mot dans ton dictionnaire.")
                .color(theme::INK2)
                .size(12.0),
        );
    }
    for p in props.iter().take(6) {
        let shown = if p.is_empty() {
            "(supprimer)".to_string()
        } else {
            p.clone()
        };
        if ui
            .add(egui::Button::new(
                RichText::new(shown)
                    .font(theme::semibold(14.0))
                    .color(theme::ORANGE_DARK),
            ))
            .clicked()
        {
            ed.apply_fix(id, issue, p, now);
            ui.close();
        }
    }
    ui.separator();
    if issue.kind == IssueKind::Spelling {
        if ui
            .button(format!(
                "{}  Ajouter « {} » au dictionnaire",
                ph::BOOK_BOOKMARK,
                word
            ))
            .clicked()
        {
            learn(&word);
            ui.close();
        }
        if ui
            .button(format!("{}  Ignorer ce mot", ph::EYE_SLASH))
            .clicked()
        {
            lang::ignore(&word);
            ui.close();
        }
    }
    ui.label(RichText::new(&issue.message).color(theme::INK2).size(11.5));
}

/// Panneau de droite.
pub fn panel(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache) {
    let now = ui.input(|i| i.time);
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.set_min_height(widgets::H);
        ui.label(
            RichText::new("Relecture")
                .font(theme::semibold(14.0))
                .color(theme::INK),
        );
        ui.label(RichText::new("avec Foxy").color(theme::MUTED).size(12.0));
    });
    ui.add_space(6.0);
    let mut spell = ed.spell;
    let mut grammar = ed.grammar;
    widgets::toggle(ui, &mut spell, "Orthographe");
    widgets::toggle(ui, &mut grammar, "Grammaire et ponctuation");
    if spell != ed.spell || grammar != ed.grammar {
        ed.spell = spell;
        ed.grammar = grammar;
        ed.refresh_issues();
    }
    ui.add_space(8.0);

    if !lang::ready() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new("Foxy ouvre son dictionnaire…").color(theme::INK2));
        });
        return;
    }

    // Toutes les fautes, page par page, dans l'ordre de lecture.
    let mut items: Vec<(usize, u64, Issue)> = Vec::new();
    for (pi, p) in ed.doc.pages.iter().enumerate() {
        let mut els: Vec<&Element> = p
            .elements
            .iter()
            .filter(|e| matches!(e.kind, Kind::Text(_)))
            .collect();
        els.sort_by(|a, b| {
            (a.y, a.x)
                .partial_cmp(&(b.y, b.x))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for e in els {
            if let Some(list) = ed.issues.get(&e.id) {
                for i in list.iter() {
                    items.push((pi, e.id, i.clone()));
                }
            }
        }
    }

    if items.is_empty() {
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            if let Some(tex) = art.art(ui.ctx(), ArtSource::Foxy, "bravo", None, 160.0) {
                ui.add(egui::Image::new(&tex).fit_to_exact_size(vec2(76.0, 76.0)));
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new("Aucune faute repérée")
                    .font(theme::semibold(14.0))
                    .color(theme::INK),
            );
            ui.label(
                RichText::new("Bravo, ta fiche est prête à être révisée.")
                    .color(theme::INK2)
                    .size(12.5),
            );
        });
        return;
    }

    let n_spell = items
        .iter()
        .filter(|i| i.2.kind == IssueKind::Spelling)
        .count();
    let n_other = items.len() - n_spell;
    ui.horizontal(|ui| {
        pill(ui, theme::SPELL, &format!("{n_spell} orthographe"));
        pill(ui, theme::GRAMMAR, &format!("{n_other} grammaire"));
    });
    ui.add_space(8.0);

    let mut action: Option<(u64, Issue, String)> = None;
    let mut learn_word: Option<String> = None;
    let mut ignore_word: Option<String> = None;
    let mut goto: Option<(usize, u64)> = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (k, (pi, id, issue)) in items.iter().enumerate().take(80) {
                let text = text_of(ed, *id).unwrap_or_default();
                let word = text.get(issue.range.clone()).unwrap_or("").to_string();
                let selected = ed.sel.contains(id);
                let frame = egui::Frame::new()
                    .fill(if selected {
                        theme::ORANGE_WASH
                    } else {
                        theme::PAPER
                    })
                    .stroke(egui::Stroke::new(
                        1.0,
                        if selected {
                            theme::ORANGE_SOFT
                        } else {
                            theme::BORDER
                        },
                    ))
                    .corner_radius(theme::R_MD)
                    .inner_margin(egui::Margin::same(12));
                let resp = frame
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (r, _) =
                                ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
                            ui.painter()
                                .circle_filled(r.center(), 4.0, kind_color(issue.kind));
                            ui.label(
                                RichText::new(issue.kind.label().to_uppercase())
                                    .font(theme::bold(10.0))
                                    .color(kind_color(issue.kind)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!("page {}", pi + 1))
                                            .color(theme::MUTED)
                                            .size(10.5),
                                    );
                                },
                            );
                        });
                        // Le mot en contexte.
                        let ctx_start = text[..issue.range.start]
                            .char_indices()
                            .rev()
                            .nth(18)
                            .map(|(b, _)| b)
                            .unwrap_or(0);
                        let ctx_end = text[issue.range.end..]
                            .char_indices()
                            .nth(18)
                            .map(|(b, _)| issue.range.end + b)
                            .unwrap_or(text.len());
                        let mut job = egui::text::LayoutJob::default();
                        let base = egui::TextFormat {
                            font_id: theme::body(13.0),
                            color: theme::INK2,
                            ..Default::default()
                        };
                        let clean = |s: &str| crate::text::display_text(s).0.replace('\n', " ");
                        job.append(
                            &format!(
                                "{}{}",
                                if ctx_start > 0 { "…" } else { "" },
                                clean(&text[ctx_start..issue.range.start])
                            ),
                            0.0,
                            base.clone(),
                        );
                        job.append(
                            if word.is_empty() { "␣" } else { &word },
                            0.0,
                            egui::TextFormat {
                                font_id: theme::bold(13.0),
                                color: theme::INK,
                                underline: egui::Stroke::new(1.5, kind_color(issue.kind)),
                                ..Default::default()
                            },
                        );
                        job.append(
                            &format!(
                                "{}{}",
                                clean(&text[issue.range.end..ctx_end]),
                                if ctx_end < text.len() { "…" } else { "" }
                            ),
                            0.0,
                            base,
                        );
                        job.wrap.max_width = ui.available_width();
                        ui.label(job);
                        ui.add_space(2.0);
                        ui.label(RichText::new(&issue.message).color(theme::INK2).size(12.0));
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            // Suggestions orthographiques calculées seulement pour la carte choisie (coûteuses).
                            let props = if issue.kind == IssueKind::Spelling
                                && issue.replacements.is_empty()
                                && !selected
                            {
                                Vec::new()
                            } else {
                                proposals(&word, issue)
                            };
                            for p in props.iter().take(4) {
                                let label = if p.is_empty() {
                                    "supprimer".to_string()
                                } else {
                                    p.clone()
                                };
                                if widgets::chip(ui, &label, false).clicked() {
                                    action = Some((*id, issue.clone(), p.clone()));
                                }
                            }
                            if issue.kind == IssueKind::Spelling {
                                if !selected
                                    && issue.replacements.is_empty()
                                    && widgets::chip(
                                        ui,
                                        &format!("{} propositions", ph::MAGIC_WAND),
                                        false,
                                    )
                                    .clicked()
                                {
                                    goto = Some((*pi, *id));
                                }
                                if widgets::icon_btn(
                                    ui,
                                    ph::BOOK_BOOKMARK,
                                    "Ajouter au dictionnaire",
                                    false,
                                )
                                .clicked()
                                {
                                    learn_word = Some(word.clone());
                                }
                                if widgets::icon_btn(ui, ph::EYE_SLASH, "Ignorer", false).clicked()
                                {
                                    ignore_word = Some(word.clone());
                                }
                            }
                        });
                    })
                    .response;
                if resp.interact(egui::Sense::click()).clicked() {
                    goto = Some((*pi, *id));
                }
                let _ = k;
                ui.add_space(6.0);
            }
            if items.len() > 80 {
                ui.label(
                    RichText::new(format!("… et {} autres.", items.len() - 80)).color(theme::MUTED),
                );
            }
        });

    if let Some((id, issue, repl)) = action {
        ed.apply_fix(id, &issue, &repl, now);
    }
    if let Some(w) = learn_word {
        learn(&w);
    }
    if let Some(w) = ignore_word {
        lang::ignore(&w);
    }
    if let Some((pi, id)) = goto {
        if ed.editing.is_some_and(|e| e != id) {
            ed.finish_editing(now);
        }
        ed.sel = vec![id];
        ed.page = pi;
        ed.scroll_to = Some(id);
    }
}

fn pill(ui: &mut Ui, c: Color32, text: &str) {
    egui::Frame::new()
        .fill(c.gamma_multiply(0.12))
        .corner_radius(99)
        .inner_margin(egui::Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).font(theme::semibold(11.5)).color(c));
        });
}
