use super::widgets;
use crate::{
    art::ArtCache,
    editor::Editor,
    model::*,
    notes::{Draft, Method},
    theme,
};
use egui::{vec2, RichText, TextEdit, Ui};
use egui_phosphor::regular as ph;

#[derive(Default)]
pub struct State {
    pub open: bool,
    pub draft: Draft,
    saved: Option<Draft>,
    preview: Option<(Draft, Result<Document, String>)>,
    index: usize,
}
fn blank(ed: &Editor) -> bool {
    ed.doc.pages.len() == 1 && ed.doc.pages[0].elements.is_empty()
}
// Récupérer le balisage (notamment les ==mots==) pour la fiche à trous.
fn source(ed: &Editor, selection: bool) -> String {
    let mut els: Vec<_> = if selection {
        ed.selected()
    } else {
        ed.doc.pages[ed.page].elements.iter().collect()
    };
    els.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    els.into_iter()
        .filter_map(|e| match &e.kind {
            Kind::Text(t) if !t.text.trim().is_empty() => Some(match &t.label {
                Some(label) => format!("{label} : {}", t.text),
                None => t.text.clone(),
            }),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(
            "

",
        )
}

impl State {
    pub fn start(&mut self, ed: &Editor, palette: crate::composer::Style, hand: bool) {
        if self.preview.is_none() {
            self.draft.palette = palette;
            self.draft.hand = hand;
            self.draft.paper = ed.doc.pages[ed.page].paper;
            self.draft.width = ed.doc.width;
            self.draft.height = ed.doc.height;
            self.draft.notes = source(ed, true);
        }
        self.open = true;
    }
    fn insert(&mut self, ed: &mut Editor, now: f64) {
        if let Some((_, Ok(doc))) = self.preview.take() {
            let replace = blank(ed);
            ed.insert_pages(doc.pages, now);
            if replace {
                ed.doc.width = doc.width;
                ed.doc.height = doc.height;
                if !self.draft.title.trim().is_empty() {
                    ed.doc.title = doc.title;
                }
                ed.fit_pending = true;
            }
            *self = Self::default();
        }
    }
}

fn label(ui: &mut Ui, s: &str) {
    ui.label(
        RichText::new(s)
            .font(theme::semibold(12.5))
            .color(theme::INK),
    );
}
fn hint(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).font(theme::body(12.)).color(theme::INK2));
}

fn form(ui: &mut Ui, st: &mut State, ed: &Editor) {
    let d = &mut st.draft;
    ui.spacing_mut().item_spacing = vec2(5., 7.);
    for group in Method::ALL.chunks(4) {
        ui.horizontal_wrapped(|ui| {
            for &method in group {
                if widgets::chip(ui, method.name(), d.method == method).clicked() {
                    let mut sample = Draft {
                        method: d.method,
                        ..Default::default()
                    };
                    sample.example();
                    let untouched = st.saved.is_some()
                        && d.notes == sample.notes
                        && d.title == sample.title
                        && d.recap == sample.recap
                        && d.subject == sample.subject;
                    d.method = method;
                    if untouched {
                        d.example();
                    }
                }
            }
        });
    }
    ui.add_space(3.);
    ui.horizontal(|ui| {
        let w = ui.available_width();
        ui.add(
            TextEdit::singleline(&mut d.subject)
                .hint_text("Matière · niveau")
                .desired_width(w * 0.44),
        );
        ui.add(
            TextEdit::singleline(&mut d.title)
                .hint_text("Titre du chapitre")
                .desired_width(ui.available_width() - 12.),
        );
    });
    ui.horizontal_wrapped(|ui| {
        label(ui, "Mes notes");
        if st.saved.is_some() {
            if widgets::chip(ui, "Rétablir mes notes", false).clicked() {
                *d = st.saved.take().unwrap();
            }
        } else if widgets::chip(ui, "Essayer un exemple", false).clicked() {
            st.saved = Some(d.clone());
            d.example();
        }
        for (name, selection) in [("Sélection", true), ("Page", false)] {
            if selection && ed.sel.is_empty() || !selection && blank(ed) {
                continue;
            }
            if widgets::chip(ui, name, false)
                .on_hover_text("Ajouter le texte à la fin des notes")
                .clicked()
            {
                let source = source(ed, selection);
                if !source.is_empty() {
                    if !d.notes.is_empty() {
                        d.notes.push('\n');
                    }
                    d.notes.push_str(&source);
                }
            }
        }
    });
    let (a, b) = d.method.labels();
    if d.method == Method::Cloze {
        hint(
            ui,
            "Entoure les mots à cacher de == comme dans « L’eau bout à ==100 °C== à pression normale. »",
        );
    } else {
        hint(
            ui,
            &format!("Une ligne par idée. Sépare « {a} » et « {b} » par | ou une tabulation."),
        );
    }
    egui::ScrollArea::vertical()
        .id_salt("note-lines")
        .max_height(136.)
        .min_scrolled_height(110.)
        .show(ui, |ui| {
            ui.add(
                TextEdit::multiline(&mut d.notes)
                    .desired_rows(6)
                    .desired_width(f32::INFINITY)
                    .hint_text(if d.method == Method::Cloze {
                        "Une phrase par ligne. Les mots ==surlignés== se révèlent ensemble.".into()
                    } else {
                        format!("{a} | {b}\nTu peux aussi coller un texte ou deux colonnes d’un tableau.")
                    }),
            );
        });
    ui.add(
        TextEdit::multiline(&mut d.recap)
            .desired_rows(2)
            .desired_width(f32::INFINITY)
            .hint_text("À retenir · résumé personnel (facultatif)"),
    );
    ui.horizontal_wrapped(|ui| {
        label(ui, "Format");
        if blank(ed) {
            for (name, w, h) in [("A4", 210., 297.), ("A5", 148., 210.), ("A6", 105., 148.)] {
                if widgets::chip(ui, name, (d.width - w * MM).abs() < 1.).clicked() {
                    d.width = w * MM;
                    d.height = h * MM;
                }
            }
        } else {
            hint(
                ui,
                &format!("{:.0} × {:.0} mm", d.width / MM, d.height / MM),
            );
        }
        egui::ComboBox::from_id_salt("notes-paper")
            .selected_text(d.paper.label())
            .show_ui(ui, |ui| {
                for p in Paper::ALL {
                    ui.selectable_value(&mut d.paper, p, p.label());
                }
            });
    });
    super::colors::style_controls(ui, "notes", &mut d.palette, true);
    ui.horizontal_wrapped(|ui| {
        widgets::toggle(ui, &mut d.hand, "Titre manuscrit");
        widgets::toggle(ui, &mut d.hide, "Cacher les réponses en révision");
        if d.method == Method::Cards {
            widgets::toggle(ui, &mut d.reverse, "Inverser les cartes");
        }
    });
}

pub fn show(ctx: &egui::Context, st: &mut State, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    if !st.open {
        return;
    }
    if !blank(ed) {
        st.draft.width = ed.doc.width;
        st.draft.height = ed.doc.height;
    }
    let size = ctx.content_rect().size();
    let w = (size.x - 86.).min(960.);
    let h = (size.y - 176.).min(550.);
    let mut close = false;
    let mut insert = false;
    let modal = egui::Modal::new(egui::Id::unique("create-notes")).frame(
        egui::Frame::popup(&ctx.global_style())
            .corner_radius(theme::R_LG)
            .inner_margin(egui::Margin::same(20)),
    );
    let resp = modal.show(ctx, |ui| {
        ui.set_width(w);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Créer avec mes notes")
                    .font(theme::bold(21.))
                    .color(theme::INK),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                close = widgets::icon_btn(ui, ph::X, "Fermer", false).clicked();
            });
        });
        ui.add_space(10.);
        ui.horizontal_top(|ui| {
            let left = w * 0.54;
            ui.allocate_ui_with_layout(
                vec2(left, h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(left);
                    egui::ScrollArea::vertical()
                        .id_salt("notes-form")
                        .max_height(h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| form(ui, st, ed));
                },
            );
            let preview_palette = super::colors::preview(ctx, "notes", st.draft.palette);
            let chosen = std::mem::replace(&mut st.draft.palette, preview_palette);
            if st
                .preview
                .as_ref()
                .is_none_or(|(prev, _)| *prev != st.draft)
            {
                st.preview = Some((st.draft.clone(), st.draft.build(ui.painter())));
            }
            st.draft.palette = chosen;
            ui.add_space(8.);
            let (r, _) = ui.allocate_exact_size(vec2(w - left - 24., h), egui::Sense::hover());
            ui.painter().rect_filled(r, 12., theme::CANVAS);
            match &st.preview.as_ref().unwrap().1 {
                Ok(doc) => {
                    let n = doc.pages.len();
                    st.index = st.index.min(n - 1);
                    let mut area = r.shrink(14.);
                    area.max.y -= 36.;
                    super::side::paint_page(ui.painter(), art, doc, st.index, area);
                    let foot = egui::Rect::from_center_size(
                        r.center_bottom() - vec2(0., 25.),
                        vec2(154., 32.),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(foot), |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.add_enabled_ui(n > 1, |ui| {
                                if widgets::icon_btn(ui, ph::CARET_LEFT, "Page précédente", false)
                                    .clicked()
                                {
                                    st.index = (st.index + n - 1) % n;
                                }
                            });
                            let (r, _) =
                                ui.allocate_exact_size(vec2(65., 28.), egui::Sense::hover());
                            ui.painter().text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("{}  /  {n}", st.index + 1),
                                theme::semibold(12.5),
                                theme::INK,
                            );
                            ui.add_enabled_ui(n > 1, |ui| {
                                if widgets::icon_btn(ui, ph::CARET_RIGHT, "Page suivante", false)
                                    .clicked()
                                {
                                    st.index = (st.index + 1) % n;
                                }
                            });
                        });
                    });
                }
                Err(reason) => {
                    ui.scope_builder(
                        egui::UiBuilder::new().max_rect(r.shrink(25.)).layout(
                            egui::Layout::centered_and_justified(egui::Direction::TopDown),
                        ),
                        |ui| {
                            ui.add(
                                egui::Label::new(RichText::new(reason).color(theme::INK2)).wrap(),
                            );
                        },
                    );
                }
            }
        });
        ui.add_space(10.);
        ui.horizontal(|ui| {
            let empty = blank(ed);
            hint(
                ui,
                if empty {
                    "Tu pourras déplacer et modifier chaque bloc."
                } else {
                    "Les nouvelles pages seront ajoutées après la page active."
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let valid = st
                    .preview
                    .as_ref()
                    .is_some_and(|x| x.1.is_ok() && x.0.palette == st.draft.palette);
                ui.add_enabled_ui(valid, |ui| {
                    insert = widgets::primary(
                        ui,
                        ph::PLUS,
                        if empty {
                            "Créer la fiche"
                        } else {
                            "Insérer les pages"
                        },
                    )
                    .clicked();
                });
                if widgets::ghost(ui, ph::X, "Annuler").clicked() {
                    close = true;
                }
            });
        });
    });
    if insert {
        st.insert(ed, now)
    } else if close || resp.should_close() {
        st.open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composer::PALETTES;
    use egui::{Event, Modifiers, PointerButton, Rect};
    fn painter() -> egui::Painter {
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        crate::fonts::FontBook::install(&ctx);
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        egui::Painter::new(ctx, egui::LayerId::background(), Rect::EVERYTHING)
    }
    #[test]
    fn all_methods_paginate_keep_groups_and_answers() {
        let p = painter();
        for method in Method::ALL {
            for (w, h) in [(210., 297.), (148., 210.), (105., 148.)] {
                let mut d = Draft {
                    method,
                    width: w * MM,
                    height: h * MM,
                    hand: true,
                    ..Default::default()
                };
                d.example();
                d.notes = (d.notes + "\n").repeat(4);
                let doc = d.build(&p).unwrap();
                let json = doc.to_json();
                let doc = Document::from_json(&json).unwrap();
                let mut ids = std::collections::HashSet::new();
                let mut n = 0;
                for page in &doc.pages {
                    assert!(ids.insert(page.id));
                    for el in &page.elements {
                        assert!(ids.insert(el.id));
                        assert!(
                            el.x >= 0.
                                && el.y >= 0.
                                && el.x + el.w <= doc.width + 0.01
                                && el.y + el.h <= doc.height + 0.01,
                            "{method:?} {w} {:?}",
                            el.bounds()
                        );
                        if el.quiz {
                            n += 1;
                            if let Some(id) = el.group {
                                assert!(page.elements.iter().any(|q| q.group == Some(id)
                                    && !q.quiz
                                    && matches!(q.kind, Kind::Text(_))))
                            }
                        }
                    }
                }
                assert_eq!(
                    n,
                    d.notes.lines().count() + usize::from(!d.recap.is_empty())
                );
            }
        }
    }
    #[test]
    fn selected_text_reverse_and_undo() {
        let p = painter();
        let d = Draft {
            method: Method::Cards,
            width: 105. * MM,
            height: 148. * MM,
            title: "Langues".into(),
            reverse: true,
            notes: "bonjour\thello\nmerci | thanks\nà demain : see you tomorrow".into(),
            ..Default::default()
        };
        let mut ed = Editor::new(Document::new("Origine", 794., 1123.), None);
        let original = ed.doc.to_json();
        let mut st = State {
            draft: d.clone(),
            preview: Some((d.clone(), d.build(&p))),
            ..Default::default()
        };
        st.insert(&mut ed, 0.);
        assert_eq!(ed.doc.width, d.width);
        assert_eq!(ed.doc.title, "Langues");
        assert_eq!(ed.quiz_total(), 3);
        ed.sel = ed.doc.pages[0]
            .elements
            .iter()
            .filter(|e| e.quiz)
            .map(|e| e.id)
            .collect();
        st.start(&ed, PALETTES[1].1, false);
        assert_eq!(st.draft.notes, "bonjour\n\nmerci\n\nà demain");
        ed.undo(1.);
        assert_eq!(original, ed.doc.to_json());
        ed.redo(2.);
        let old = ed.doc.to_json();
        let first = ed.doc.pages[0].id;
        st.preview = Some((d.clone(), d.build(&p)));
        st.insert(&mut ed, 3.);
        assert_eq!(ed.doc.pages[0].id, first);
        assert_eq!(ed.quiz_total(), 6);
        ed.undo(4.);
        assert_eq!(old, ed.doc.to_json());
    }
    #[test]
    fn highlighted_passages_survive_import_and_export() {
        let p = painter();
        let d = Draft {
            method: Method::Cloze,
            notes: "La ==métaphore== rapproche deux éléments.\nLa ==**comparaison**== utilise un ==outil==.\nIndice visible".into(),
            ..Default::default()
        };
        let doc = d.build(&p).unwrap();
        let mut ed = Editor::new(Document::from_json(&doc.to_json()).unwrap(), None);
        assert_eq!(ed.quiz_total(), 2);
        ed.sel = ed.doc.pages[0]
            .elements
            .iter()
            .filter(|e| e.quiz)
            .map(|e| e.id)
            .collect();
        assert!(source(&ed, true).contains("==métaphore=="));
        let full = crate::export::page_svg(&p, &ed.doc, &ed.doc.pages[0], false);
        let holes = crate::export::page_svg(&p, &ed.doc, &ed.doc.pages[0], true);
        for word in ["métaphore", "comparaison", "outil"] {
            assert!(full.contains(word));
            assert!(!holes.contains(word));
        }
        assert!(holes.contains("rapproche") && holes.contains("Indice visible"));
        assert_eq!(holes.matches("#c24a0a").count(), 3);
    }
    #[test]
    fn palette_keeps_the_content_and_custom_colors() {
        let mut el = Element::new(
            0.,
            0.,
            120.,
            32.,
            Kind::Text(TextProps::new(
                "==Mot==",
                "Funnel Display",
                16.,
                Rgba::hex(0x234567),
            )),
        );
        if let Kind::Text(t) = &mut el.kind {
            t.mark = PALETTES[0].1.mark;
            t.fill = Some(PALETTES[0].1.wash);
        }
        crate::composer::recolor(&mut el, PALETTES[2].1);
        let Kind::Text(t) = el.kind else { panic!() };
        assert_eq!(t.mark, PALETTES[2].1.mark);
        assert_eq!(t.fill, Some(PALETTES[2].1.wash));
        assert_eq!(t.text, "==Mot==");
        assert_eq!(t.color, Rgba::hex(0x234567));
    }
    #[test]
    fn create_from_paste_on_small_window() {
        let p = painter();
        let ctx = p.ctx();
        crate::theme::apply(ctx);
        let mut ed = Editor::new(Document::new("Essai", 794., 1123.), None);
        let mut art = ArtCache::default();
        let mut state = State::default();
        state.start(&ed, PALETTES[0].1, true);
        let mut time = 1.;
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(960., 600.));
        let mut frame = |events: Vec<Event>| {
            time += 0.1;
            let input = egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                show(ui.ctx(), &mut state, &mut ed, &mut art, time)
            });
            output.textures_delta.clear();
            output.shapes
        };
        let pointer = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for _ in 0..3 {
            frame(vec![]);
        }
        for target in ["Une phrase", "Créer la fiche"] {
            let shapes = frame(vec![]);
            let pos = shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t)
                        if (target == "Une phrase"
                            && t.galley.job.text.contains("Question | Notes"))
                            || t.galley.job.text.contains(target) =>
                    {
                        Some(t.pos + vec2(15., 6.))
                    }
                    _ => None,
                })
                .expect(target);
            assert!(screen.contains(pos));
            frame(vec![Event::PointerMoved(pos), pointer(pos, true)]);
            frame(vec![pointer(pos, false)]);
            if target == "Une phrase" {
                frame(vec![Event::Paste("Paris\tFrance\nMadrid\tEspagne".into())]);
            }
        }
        assert!(!state.open);
        assert_eq!(ed.quiz_total(), 2);
        assert!(ed.page_text(0).contains("Madrid"));
    }

    #[test]
    fn export_keeps_fi_ligatures_together() {
        let p = painter();
        let d = Draft {
            method: Method::Cloze,
            notes: "La ==personnification==".into(),
            ..Default::default()
        };
        let doc = d.build(&p).unwrap();
        let svg = crate::export::page_svg(&p, &doc, &doc.pages[0], false);
        let run = svg
            .split(">personnification</text>")
            .next()
            .unwrap()
            .rsplit("<text ")
            .next()
            .unwrap();
        assert!(svg.contains(">personnification</text>"));
        let positions = run
            .split(" x=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        assert_eq!(positions.split_whitespace().count(), 1);
    }
    #[test]
    fn no_silent_truncation() {
        let p = painter();
        let mut d = Draft {
            notes: "une ligne\n".repeat(501),
            ..Default::default()
        };
        assert!(d.build(&p).is_err());
        d.notes = "Question | ".to_string() + &"une réponse interminable ".repeat(350);
        assert!(d.build(&p).err().unwrap().contains("Ligne 1"));
    }
    #[test]
    fn draw_mask_save_export_and_retry() {
        let p = painter();
        let ctx = p.ctx();
        let mut art = ArtCache::default();
        let mut time = 0.;
        let mut frame = |ed: &mut Editor, events: Vec<Event>| {
            time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1200., 900.))),
                events,
                time: Some(time),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| ed.canvas(ui, &mut art))
                .textures_delta
                .clear();
        };
        let mut ed = Editor::new(Document::new("", 794., 1123.), None);
        frame(&mut ed, vec![]);
        let center = ed.page_rect(0).center();
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for y in [80., -80.] {
            let start = center + vec2(60., y);
            let end = start - vec2(120., 25.);
            ed.mask_tool = true;
            frame(
                &mut ed,
                vec![Event::PointerMoved(start), button(start, true)],
            );
            frame(&mut ed, vec![Event::PointerMoved(end)]);
            frame(&mut ed, vec![button(end, false)]);
            assert!(!ed.mask_tool);
        }
        assert_eq!(ed.quiz_total(), 2);
        ed.undo(1.);
        assert_eq!(ed.quiz_total(), 1);
        ed.redo(2.);
        let doc = Document::from_json(&ed.doc.to_json()).unwrap();
        assert!(doc.pages[0].elements.iter().all(|e| e.mask));
        let full = crate::export::page_svg(&p, &doc, &doc.pages[0], false);
        let holes = crate::export::page_svg(&p, &doc, &doc.pages[0], true);
        assert!(!full.contains("#fffaf5"));
        assert_eq!(holes.matches("#fffaf5").count(), 2);
        let saved = ed.doc.to_json();
        ed.start_practice();
        let r = ed.review.as_mut().unwrap();
        let first = doc.pages[0].elements[1].id;
        assert_eq!(r.current(), Some(first));
        assert_eq!(r.grade(true), Some(first));
        r.revealed.insert(first, 2.);
        let second = r.grade(false).unwrap();
        assert_ne!(first, second);
        r.revealed.insert(second, 3.);
        assert_eq!(r.grade(true), None);
        assert_eq!(r.retry(), Some(first));
        assert!(r.revealed.is_empty());
        r.revealed.insert(first, 4.);
        assert_eq!(r.grade(true), None);
        assert!(r.practice.as_ref().unwrap().missed.is_empty());
        assert_eq!(saved, ed.doc.to_json());
    }
}
