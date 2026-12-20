use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Src {
    Page,
    Selection,
    Document,
    Clip,
    Nothing,
}

struct Pending {
    job: Job<Answer>,
    task: Task,
    // La sélection, le contenu importé et le formulaire peuvent changer pendant l'attente.
    target: Option<review::Target>,
    citation: Option<String>,
}

pub struct State {
    task: Task,
    level: usize,
    count: usize,
    src: Src,
    subject: String,
    extra: String,
    design_prompt: String,
    clip: Option<Clip>,
    pending: Option<Pending>,
    preview: Option<review::Preview>,
    error: Option<String>,
    success: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            task: Task::Assistant,
            level: 2,
            count: 10,
            src: Src::Nothing,
            subject: String::new(),
            extra: String::new(),
            design_prompt: String::new(),
            clip: None,
            pending: None,
            preview: None,
            error: None,
            success: None,
        }
    }
}

impl State {
    pub fn open_design(&mut self) {
        if self.task != Task::Design {
            std::mem::swap(&mut self.extra, &mut self.design_prompt);
            self.task = Task::Design;
        }
    }
    pub fn receive(&mut self, clip: Clip) {
        self.subject.clear();
        self.clip = Some(clip);
        self.src = Src::Clip;
        if self.task == Task::Design {
            std::mem::swap(&mut self.extra, &mut self.design_prompt);
        }
        if self.task.rewrites() || self.task == Task::Design {
            self.task = Task::Fiche;
        }
        self.error = None;
        self.success = None;
    }

    fn request(&self, ed: &Editor, max_source: usize) -> Result<Request, &'static str> {
        if self.task == Task::Design {
            if self.extra.trim().is_empty() {
                return Err("Décris les changements à apporter.");
            }
            if self.extra.chars().count() > max_source {
                return Err("Consigne trop longue.");
            }
            return Ok(Request {
                task: Task::Design,
                level: self.level,
                count: self.count,
                source: ai::design::summary(&ed.doc),
                title_hint: String::new(),
                extra: self.extra.trim().into(),
                max_source,
            });
        }
        let source = match self.src {
            Src::Selection if self.task == Task::Assistant => review::selection_source(ed),
            Src::Selection => ed.selection_text(),
            Src::Page => ed.page_text(ed.page),
            Src::Document => (0..ed.doc.pages.len())
                .map(|i| ed.page_text(i))
                .collect::<Vec<_>>()
                .join("\n\n"),
            Src::Clip => self.clip.as_ref().map(|c| c.plain()).unwrap_or_default(),
            Src::Nothing => String::new(),
        };
        let empty = source.trim().is_empty();
        let subject = self.subject.trim();
        let extra = self.extra.trim();
        if self.task.rewrites()
            && (self.src != Src::Selection || ed.single_text_selected().is_none() || empty)
        {
            return Err("Sélectionne un seul bloc de texte modifiable à simplifier.");
        }
        if empty {
            match self.src {
                Src::Selection => return Err("Sélectionne du texte ou choisis une autre source."),
                Src::Clip => return Err("Le contenu importé est vide. Choisis une autre source."),
                Src::Document => {
                    return Err("La fiche ne contient pas de texte. Choisis « Sujet seul ».")
                }
                _ if subject.is_empty() && extra.is_empty() => {
                    return Err("Écris un sujet ou une consigne pour commencer.")
                }
                _ => {}
            }
        }
        if extra.chars().count() + subject.chars().count() > max_source {
            return Err(
                "Consigne trop longue. Mets le cours dans la fiche et utilise-le comme source.",
            );
        }
        if self.task == Task::Libre && extra.is_empty() && subject.is_empty() {
            return Err("Écris ce que tu souhaites obtenir.");
        }
        Ok(Request {
            task: self.task,
            level: self.level,
            count: self.count,
            source,
            title_hint: if self.src == Src::Clip && subject.is_empty() {
                self.clip
                    .as_ref()
                    .map(|c| c.title.clone())
                    .unwrap_or_default()
            } else {
                subject.into()
            },
            extra: extra.into(),
            max_source,
        })
    }

    fn start(&mut self, ctx: &egui::Context, ed: &mut Editor, p: Provider, req: Request) {
        if self.pending.is_some() || self.preview.is_some() {
            return;
        }
        ed.finish_editing(ctx.input(|i| i.time));
        let (system, user) = tasks::prompts(&req);
        let max = match req.task {
            Task::Assistant | Task::Fiche | Task::Quiz | Task::Exercices => 8000,
            Task::Flashcards | Task::Vocabulaire => 6000,
            _ => 3000,
        };
        let target = if req.task == Task::Design {
            Some(review::Target::Sheet(Box::new(ed.doc.clone())))
        } else if req.task.rewrites() || (req.task == Task::Assistant && self.src == Src::Selection)
        {
            review::Target::selected(ed)
        } else {
            None
        };
        let citation = if self.src == Src::Clip && req.task != Task::Design {
            self.clip
                .as_ref()
                .map(|c| format!("D'après : {} — {}", c.source, c.url))
        } else {
            None
        };
        if self.src == Src::Page && req.source.trim().is_empty() {
            self.src = Src::Nothing;
        }
        if req.source.chars().count() > req.max_source {
            ed.toast = Some(format!(
                "Seuls les {} premiers caractères de la source sont envoyés.",
                req.max_source
            ));
        }
        self.error = None;
        self.success = None;
        self.pending = Some(Pending {
            task: req.task,
            target,
            citation,
            job: Job::spawn(ctx, move || client::complete(&p, &system, &user, max)),
        });
        ctx.request_repaint();
    }
}

pub(super) fn form(ui: &mut Ui, st: &mut State, ed: &mut Editor, p: Provider) {
    if let Some(pending) = &st.pending {
        let secs = ui.input(|i| i.time) - pending.job.started;
        section(ui, pending.task.label());
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(format!("Génération en cours… {secs:.0} s"));
        });
        ui.label(
            RichText::new(
                "Tu peux replier le panneau. Garde la fiche ouverte pour examiner l’aperçu.",
            )
            .color(theme::INK2)
            .size(12.),
        );
        if widgets::ghost(ui, ph::X, "Ignorer la réponse")
            .on_hover_text("La demande déjà envoyée peut continuer chez le fournisseur.")
            .clicked()
        {
            st.pending = None;
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(250));
        return;
    }
    let width = ui.available_width();
    let label = |task: Task| format!("{}   {}", task.icon(), task.label());
    let previous = st.task;
    let design = st.task == Task::Design;
    ui.add_space(8.);
    if let Some(i) = widgets::segmented(
        ui,
        "ai-intent",
        &[
            (
                ph::MAGIC_WAND,
                "Créer",
                "Ajouter des pages ou réécrire un bloc",
            ),
            (
                ph::PALETTE,
                "Modifier la fiche",
                "Mise en page, couleurs et formes de toute la fiche",
            ),
        ],
        design as usize,
    ) {
        if i == 1 {
            st.open_design();
        } else if design {
            std::mem::swap(&mut st.extra, &mut st.design_prompt);
            st.task = Task::Assistant;
        }
    }
    ui.add_space(5.);
    if st.task != Task::Design {
        egui::ComboBox::from_id_salt("ai-task")
            .width(width)
            .selected_text(label(st.task))
            .show_ui(ui, |ui| {
                for task in Task::ALL {
                    if task == Task::Design {
                        continue;
                    }
                    ui.selectable_value(&mut st.task, task, label(task))
                        .on_hover_text(task.hint());
                }
            });
    }
    if previous != st.task {
        st.success = None;
        st.error = None;
        if st.task.rewrites() {
            st.src = Src::Selection;
        } else if previous.rewrites() {
            st.src = Src::Page;
        }
    }
    ui.label(RichText::new(st.task.hint()).size(11.5).color(theme::MUTED));
    ui.add_space(5.);
    let prompt_id = ui.make_persistent_id("ai-consigne");
    let shortcut = ui.memory(|m| m.has_focus(prompt_id))
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter));
    let hint = if st.task == Task::Design {
        "Ex. Deux colonnes, titres violets, fond crème et rectangles arrondis"
    } else if st.task.rewrites() {
        "Précisions facultatives…"
    } else if st.task == Task::Assistant {
        "Ex. Europe en 1914, avec une carte des alliances et une frise"
    } else {
        "Ex. Les volcans, avec un exemple et les mots clés"
    };
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(
            1.,
            if ui.memory(|m| m.has_focus(prompt_id)) {
                theme::ORANGE
            } else {
                theme::BORDER
            },
        ))
        .corner_radius(theme::R_SM)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical()
                .id_salt("prompt-scroll")
                .max_height(106.)
                .min_scrolled_height(48.)
                .show(ui, |ui| {
                    if ui
                        .add(
                            egui::TextEdit::multiline(&mut st.extra)
                                .id(prompt_id)
                                .frame(egui::Frame::NONE)
                                .desired_width(f32::INFINITY)
                                .desired_rows(3)
                                .hint_text(hint),
                        )
                        .changed()
                    {
                        st.success = None;
                        st.error = None;
                    }
                });
        });
    ui.add_space(4.);
    if st.task == Task::Design {
        ui.horizontal(|ui| {
            ui.label(RichText::new(ph::FILES).color(theme::ORANGE_DARK));
            ui.label(RichText::new("Toute la fiche").font(theme::semibold(12.)));
            ui.label(
                RichText::new(format!("· {} p.", ed.doc.pages.len()))
                    .color(theme::MUTED)
                    .size(11.),
            );
        });
        ui.label(RichText::new("Seuls ta consigne et un résumé visuel sont envoyés. Les textes et images restent ici.").size(11.5).color(theme::INK2));
    } else {
        let options = [
            (Src::Page, "Cette page"),
            (Src::Nothing, "Sujet seul"),
            (Src::Selection, "Ma sélection"),
            (Src::Document, "Toute la fiche"),
            (Src::Clip, "Import"),
        ];
        ui.horizontal(|ui| {
            ui.label("Source");
            ui.add_enabled_ui(!st.task.rewrites(), |ui| {
                let name = options.iter().find(|o| o.0 == st.src).unwrap().1;
                egui::ComboBox::from_id_salt("ai-source")
                    .width(ui.available_width())
                    .selected_text(name)
                    .show_ui(ui, |ui| {
                        for (src, label) in options {
                            if src != Src::Clip || st.clip.is_some() {
                                ui.selectable_value(&mut st.src, src, label);
                            }
                        }
                    });
            });
        });
        if st.src == Src::Clip {
            if let Some(c) = &st.clip {
                ui.label(
                    RichText::new(format!("{}  {} — {}", ph::LINK, c.title, c.source))
                        .color(theme::INK2)
                        .size(11.0),
                );
            }
        }
        ui.horizontal(|ui| {
            ui.label("Niveau");
            egui::ComboBox::from_id_salt("ai-level")
                .width(ui.available_width())
                .selected_text(LEVELS[st.level])
                .show_ui(ui, |ui| {
                    for (i, l) in LEVELS.iter().enumerate() {
                        ui.selectable_value(&mut st.level, i, *l);
                    }
                });
        });
        if st.task.has_count() {
            ui.horizontal(|ui| {
                ui.label("Nombre");
                ui.add(egui::Slider::new(&mut st.count, 3..=30));
            });
        }
    }
    ui.add_space(8.);
    let request = st.request(ed, client::max_source_chars(&p));
    if request.as_ref().is_ok_and(|req| {
        req.task == Task::Assistant
            && req.source.trim().is_empty()
            && ai::atelier::hedjaz_request(&req.title_hint, &req.extra)
    }) {
        if widgets::secondary(ui, ph::MAP_TRIFOLD, "Voir la carte des Quraych", None)
            .on_hover_text(
                "Modèle local du Hedjaz avec Badr, Uhud et le Fossé. Aucun envoi à l’IA.",
            )
            .clicked()
        {
            st.success = None;
            st.error = None;
            match review::Preview::hedjaz(ui, ed) {
                Ok(preview) => st.preview = Some(preview),
                Err(e) => st.error = Some(e),
            }
            return;
        }
        ui.label(
            RichText::new("Modèle local · VIIᵉ siècle · sans envoi à l’IA")
                .size(11.)
                .color(theme::INK2),
        );
        ui.add_space(4.);
    }
    let clicked = ui
        .add_enabled_ui(request.is_ok(), |ui| {
            widgets::ultra(
                ui,
                ph::MAGIC_WAND,
                if st.error.is_some() {
                    "Réessayer"
                } else {
                    "Générer"
                },
            )
            .on_hover_text("Ctrl + Entrée")
            .clicked()
        })
        .inner;
    match request {
        Ok(req) => {
            if clicked || shortcut {
                st.start(ui.ctx(), ed, p, req);
                return;
            }
            if !req.source.trim().is_empty() {
                let n = req.source.chars().count().min(req.max_source);
                ui.collapsing(format!("Voir la source · {n} caractères"), |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("ai-sent")
                        .max_height(110.)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(req.source.chars().take(n).collect::<String>())
                                    .size(11.),
                            );
                        });
                });
            } else {
                ui.label(
                    RichText::new("Seule ta demande sera utilisée.")
                        .color(theme::MUTED)
                        .size(11.5),
                );
            }
        }
        Err(reason) => {
            ui.label(RichText::new(reason).color(theme::INK2).size(11.5));
        }
    }
    if let Some(e) = &st.error {
        ui.add_space(6.);
        ui.label(
            RichText::new(format!("{}  {e}", ph::WARNING))
                .color(theme::SPELL)
                .size(12.0),
        );
    } else if let Some(message) = &st.success {
        ui.label(
            RichText::new(format!("{}  {message}", ph::CHECK_CIRCLE))
                .color(theme::INK2)
                .size(12.),
        );
    }
    ui.add_space(8.);
    if st.task == Task::Design {
        return;
    }
    ui.collapsing("Sujet complémentaire", |ui| {
        ui.add(
            egui::TextEdit::singleline(&mut st.subject)
                .hint_text("Sujet facultatif")
                .desired_width(f32::INFINITY),
        );
    });
    ui.add_space(8.);
    ui.label(
        RichText::new("Relis la réponse de l’IA avant de réviser.")
            .color(theme::MUTED)
            .size(11.),
    );
}

impl State {
    pub(super) fn show_preview(
        &mut self,
        ui: &mut Ui,
        art: &mut ArtCache,
        ed: &mut Editor,
    ) -> bool {
        let Some(preview) = &mut self.preview else {
            return false;
        };
        match preview.show(ui, art, ed) {
            review::Choice::Wait => {}
            review::Choice::Discard => {
                self.preview = None;
            }
            review::Choice::Apply(replace) => {
                let now = ui.input(|i| i.time);
                ed.finish_editing(now);
                match self.preview.take().unwrap().apply(ed, now, replace) {
                    Ok(msg) => {
                        self.success = Some(msg.clone());
                        ed.toast = Some(msg);
                    }
                    Err(e) => self.error = Some(e),
                }
            }
        }
        true
    }
}

/// Même panneau fermé, prépare la proposition sans toucher au document ou à la sélection.
pub fn poll(ui: &Ui, st: &mut State, ed: &mut Editor, _now: f64) {
    let Some(result) = st.pending.as_ref().and_then(|p| p.job.take()) else {
        return;
    };
    let pending = st.pending.take().unwrap();
    match result.and_then(|a| {
        review::Preview::build(ui, ed, pending.task, a, pending.target, pending.citation)
    }) {
        Ok(preview) => {
            st.preview = Some(preview);
            ed.toast = Some(
                "Proposition prête. Ouvre le panneau IA pour la vérifier et la valider.".into(),
            );
        }
        Err(e) => {
            st.error = Some(e);
            ed.toast =
                Some("Aucune modification. Ouvre le panneau IA pour voir le problème.".into());
        }
    }
}

#[cfg(test)]
mod generation_tests {
    use super::*;

    fn blank() -> Editor {
        Editor::new(Document::new("Nouvelle fiche", 794., 1123.), None)
    }

    #[test]
    fn sujet_sans_page_et_sources_explicites() {
        let mut ed = blank();
        let mut st = State::default();
        assert!(st.request(&ed, 100).is_err());
        st.extra = "Les volcans".into();
        let r = st.request(&ed, 100).unwrap();
        assert_eq!(r.task, Task::Assistant);
        assert!(r.source.is_empty() && r.title_hint.is_empty());
        assert!(tasks::prompts(&r).1.contains("Les volcans"));
        for src in [Src::Selection, Src::Clip, Src::Document] {
            st.src = src;
            assert!(st.request(&ed, 100).is_err());
        }
        st.src = Src::Nothing;
        st.task = Task::Libre;
        assert!(st.request(&ed, 100).is_ok());
        st.task = Task::Simplifier;
        assert!(st.request(&ed, 100).is_err());
        ed.add(crate::docflow::paragraph("normal", "La lave"), 0.);
        st.src = Src::Selection;
        assert!(st.request(&ed, 100).unwrap().source.contains("La lave"));
    }

    fn result_frame(
        ed: &mut Editor,
        task: Task,
        target: Option<(u64, String)>,
        answer: &str,
    ) -> State {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut st = State::default();
        let text = answer.to_string();
        st.pending = Some(Pending {
            task,
            target: target.map(|(id, s)| review::Target::Text(id, s)),
            citation: None,
            job: Job::spawn(&ctx, move || {
                Ok(Answer {
                    text,
                    truncated: false,
                    tokens: None,
                })
            }),
        });
        for _ in 0..100 {
            ctx.run_ui(Default::default(), |ui| poll(ui, &mut st, ed, 1.))
                .textures_delta
                .clear();
            if st.pending.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(st.pending.is_none());
        st
    }

    #[test]
    fn reponse_sans_panneau_annulable_et_erreur_visible() {
        let mut ed = blank();
        let invalid = result_frame(
            &mut ed,
            Task::Fiche,
            None,
            r#"{"sections":[{"heading":"Seul"}]}"#,
        );
        assert!(invalid.error.is_some() && ed.toast.is_some() && !ed.dirty);
        let mut valid = result_frame(
            &mut ed,
            Task::Fiche,
            None,
            r#"{"sections":[{"heading":"Les volcans","blocks":[{"type":"definition","text":"La lave"}]}]}"#,
        );
        assert!(valid.preview.is_some() && !ed.dirty && ed.page_text(0).is_empty());
        valid
            .preview
            .take()
            .unwrap()
            .apply(&mut ed, 1., false)
            .unwrap();
        assert!(ed.page_text(0).contains("La lave"));
        assert_eq!(ed.doc.pages.len(), 1);
        ed.undo(2.);
        assert!(ed.page_text(0).is_empty());
    }

    #[test]
    fn clic_refuser_et_inserer_depuis_apercu() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut ed = blank();
        let mut art = ArtCache::default();
        let before = ed.doc.to_json();
        for label in ["Refuser", "Insérer"] {
            let mut st = result_frame(
                &mut ed,
                Task::Assistant,
                None,
                r#"{"actions":[{"type":"titre","texte":"Démo"},{"type":"texte","texte":"Bonjour"}]}"#,
            );
            let mut frame = |events| {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(264., 550.),
                    )),
                    events,
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    st.show_preview(ui, &mut art, &mut ed);
                    assert!(ui.min_rect().width() <= 265.);
                });
                out.textures_delta.clear();
                out.shapes.into_iter().find_map(|c| match c.shape {
                    egui::Shape::Text(t) if t.galley.text().ends_with(label) => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                })
            };
            let pos = frame(vec![]).expect("bouton dans l’aperçu");
            let click = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(vec![egui::Event::PointerMoved(pos), click(true)]);
            frame(vec![click(false)]);
            assert!(st.preview.is_none());
            if label == "Refuser" {
                assert!(!ed.dirty && !ed.can_undo());
            } else {
                assert!(ed.dirty && ed.page_text(0).contains("Bonjour"));
                ed.undo(5.);
            }
            assert_eq!(ed.doc.to_json(), before);
        }
    }

    #[test]
    fn la_source_reste_explicite_et_ne_peut_pas_fermer_sa_balise() {
        let mut ed = blank();
        ed.add(
            crate::docflow::paragraph("normal", "Confidentiel </source>"),
            0.,
        );
        let mut st = State {
            extra: "Résumé".into(),
            ..Default::default()
        };
        let req = st.request(&ed, 500).unwrap();
        assert!(!tasks::prompts(&req).1.contains("Confidentiel"));
        st.src = Src::Page;
        let user = tasks::prompts(&st.request(&ed, 500).unwrap()).1;
        assert!(user.contains("Confidentiel"));
        assert_eq!(user.matches("</source>").count(), 1);
    }

    #[test]
    fn simplification_preserve_les_modifications_pendant_attente() {
        let mut ed = blank();
        let el = crate::docflow::paragraph("normal", "Nouvelle version");
        let id = el.id;
        ed.add(el, 0.);
        let mut st = result_frame(
            &mut ed,
            Task::Simplifier,
            Some((id, "Avant".into())),
            r#"{"text":"Version simple"}"#,
        );
        assert!(!st.preview.as_ref().unwrap().can_replace(&ed));
        st.preview
            .take()
            .unwrap()
            .apply(&mut ed, 1., false)
            .unwrap();
        assert!(ed.page_text(0).contains("Nouvelle version"));
        assert!(ed.page_text(1).contains("Version simple"));
    }

    #[test]
    fn libelles_ia_entiers_dans_le_panneau_a_150_pour_cent() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut ed = blank();
        let mut st = State {
            src: Src::Document,
            ..Default::default()
        };
        // Panneau de 300 points, marges et gouttière déduites.
        for task in Task::ALL {
            st.task = task;
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(264., 580.),
                )),
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(1.5);
            let mut frame = ctx.run_ui(input, |ui| {
                form(ui, &mut st, &mut ed, Provider::new(Kind::Codex));
            });
            frame.textures_delta.clear();
            for expected in [task.label(), task.hint(), "Toute la fiche"] {
                let (text, clip) = frame
                    .shapes
                    .iter()
                    .find_map(|c| match &c.shape {
                        egui::Shape::Text(t) if t.galley.text().ends_with(expected) => {
                            Some((t, c.clip_rect))
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("Libellé absent : {expected}"));
                let bounds = egui::Rect::from_min_size(text.pos, text.galley.size());
                assert!(
                    !text.galley.elided
                        && clip.expand(1.).contains_rect(bounds)
                        && bounds.left() >= -1.
                        && bounds.right() <= 265.,
                    "Libellé tronqué : {expected} ({bounds:?}, {clip:?})"
                );
            }
        }
    }

    #[test]
    fn consigne_longue_bouton_visible_dans_tous_les_modes() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut ed = blank();
        let mut st = State {
            extra: "Un exemple de demande longue\n".repeat(80),
            ..Default::default()
        };
        for task in Task::ALL {
            st.task = task;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(264., 520.),
                )),
                ..Default::default()
            };
            let mut frame = ctx.run_ui(input, |ui| {
                form(ui, &mut st, &mut ed, Provider::new(Kind::Codex));
                assert!(ui.min_rect().width() <= 265., "{task:?}");
            });
            frame.textures_delta.clear();
            assert!(frame.shapes.iter().any(|c| matches!(&c.shape, egui::Shape::Text(t) if t.galley.text().contains("Générer") && t.pos.y<450.)), "{task:?}");
        }
        assert!(!ed.dirty && st.pending.is_none());
    }

    fn design_case() -> (Editor, State) {
        let mut ed = blank();
        ed.doc.title = "Titre privé".into();
        ed.doc
            .pages
            .push(Page::new(Rgba::hex(0xffffff), Paper::Blank));
        for page in &mut ed.doc.pages {
            let mut shape = crate::ui::presets::shape(ShapeKind::Rect);
            shape.x = 45.;
            shape.y = 240.;
            let mut t = crate::ui::presets::text_with("Texte privé");
            t.x = 40.;
            t.y = 40.;
            t.w = 300.;
            t.h = 55.;
            page.elements.extend([t, shape]);
        }
        (ed,State{task:Task::Design,src:Src::Document,subject:"Sujet privé".into(),
            extra:"Toutes les pages en deux colonnes. Fond #FFF8E1. Remplace les rectangles par des capsules violettes #7733AA.".into(),..Default::default()})
    }
    #[test]
    fn avant_apres_et_validation_par_clic() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let (mut ed, mut st) = design_case();
        let original = ed.doc.to_json();
        let mut art = ArtCache::default();
        ctx.run_ui(Default::default(), |ui| {
            st.preview = Some(
                review::Preview::build(
                    ui,
                    &ed,
                    Task::Design,
                    Answer {
                        text: r##"{"fond":"#FDEBEF"}"##.into(),
                        truncated: false,
                        tokens: None,
                    },
                    Some(review::Target::Sheet(Box::new(ed.doc.clone()))),
                    None,
                )
                .unwrap(),
            );
        })
        .textures_delta
        .clear();
        for label in ["Avant", "Après", "Appliquer"] {
            let mut frame = |events| {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(264., 580.),
                    )),
                    events,
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    st.show_preview(ui, &mut art, &mut ed);
                    assert!(ui.min_rect().width() <= 265.);
                });
                out.textures_delta.clear();
                out.shapes.into_iter().find_map(|c| match c.shape {
                    egui::Shape::Text(t) if t.galley.text().ends_with(label) => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                })
            };
            let pos = frame(vec![]).expect("bouton de comparaison ou de validation");
            let click = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(vec![egui::Event::PointerMoved(pos), click(true)]);
            frame(vec![click(false)]);
            if label != "Appliquer" {
                assert_eq!(ed.doc.to_json(), original);
                assert!(st.preview.is_some());
            }
        }
        assert!(
            ed.dirty
                && ed
                    .doc
                    .pages
                    .iter()
                    .all(|p| p.background == Rgba::hex(0xfdebef))
        );
        ed.undo(4.);
        assert_eq!(ed.doc.to_json(), original);
    }

    #[test]
    fn changement_de_fiche_protege_et_annulable() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let (mut ed, st) = design_case();
        let r = st.request(&ed, 24_000).unwrap();
        assert!(!tasks::prompts(&r).1.contains("privé"));
        let original = ed.doc.clone();
        let build = |ed: &Editor| {
            let mut result = None;
            ctx.run_ui(Default::default(), |ui| {
                result = Some(review::Preview::build(
                    ui,
                    ed,
                    Task::Design,
                    Answer {
                        text: r##"{"fond":"#FFF8E1","disposition":"deux_colonnes"}"##.into(),
                        truncated: false,
                        tokens: None,
                    },
                    Some(review::Target::Sheet(Box::new(original.clone()))),
                    None,
                ));
            })
            .textures_delta
            .clear();
            result.unwrap()
        };
        let preview = build(&ed).unwrap();
        assert_eq!(original.to_json(), ed.doc.to_json());
        ed.doc.pages[1].elements[1].locked = true;
        assert!(build(&ed).is_err());
        assert!(preview.apply(&mut ed, 1., false).is_err());
        assert!(ed.doc.pages[1].elements[1].locked && !ed.can_undo());
        ed.doc.pages[1].elements[1].locked = false;
        build(&ed).unwrap().apply(&mut ed, 2., false).unwrap();
        assert_eq!(ed.doc.pages.len(), 2);
        assert!(ed
            .doc
            .pages
            .iter()
            .all(|p| p.background == Rgba::hex(0xfff8e1)));
        ed.undo(3.);
        assert_eq!(ed.doc.to_json(), original.to_json());
    }

    #[test]
    #[ignore = "Consigne et inventaire fictifs envoyés au compte Codex actif"]
    fn live_workyt_design() {
        assert!(ai::settings().consent);
        let p = ai::active().unwrap();
        assert!(p.kind == Kind::Codex && p.ready());
        let (mut ed, mut st) = design_case();
        let before = ed.doc.to_json();
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let req = st.request(&ed, client::max_source_chars(&p)).unwrap();
        assert!(!tasks::prompts(&req).1.contains("privé"));
        st.start(&ctx, &mut ed, p, req);
        let start = std::time::Instant::now();
        while st.pending.is_some() {
            assert!(start.elapsed().as_secs() < 180);
            std::thread::sleep(std::time::Duration::from_millis(100));
            ctx.run_ui(Default::default(), |ui| poll(ui, &mut st, &mut ed, 1.))
                .textures_delta
                .clear();
        }
        assert!(st.error.is_none(), "{:?}", st.error);
        assert_eq!(before, ed.doc.to_json());
        st.preview
            .take()
            .unwrap()
            .apply(&mut ed, 2., false)
            .unwrap();
        assert_eq!(ed.doc.pages.len(), 2);
        for p in &ed.doc.pages {
            assert_eq!(p.background, Rgba::hex(0xfff8e1));
            assert!(p.elements[1].x > p.elements[0].x);
            assert!(
                matches!(&p.elements[1].kind,crate::model::Kind::Shape(s) if s.shape==ShapeKind::Capsule && s.fill==Some(Rgba::hex(0x7733aa)))
            );
        }
        ed.undo(3.);
        assert_eq!(before, ed.doc.to_json());
    }

    #[test]
    #[ignore = "Envoie seulement un sujet de démonstration au compte Codex actif"]
    fn live_workyt_codex() {
        assert!(ai::settings().consent);
        let p = ai::active().unwrap();
        assert!(p.kind == Kind::Codex && p.ready());
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut ed = Editor::new(Document::new("Sans titre", 794., 1123.), None);
        let mut st = State::default();
        let mut frame = |events| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(264., 520.),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                form(ui, &mut st, &mut ed, p.clone());
                assert!(ui.min_rect().width() <= 265.);
            });
            out.textures_delta.clear();
            out.shapes
                .into_iter()
                .filter_map(|c| match c.shape {
                    egui::Shape::Text(t) => {
                        Some((t.galley.text().to_owned(), t.pos + t.galley.size() * 0.5))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        use egui::Event;
        let click = |pos, pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let shapes = frame(vec![]);
        let prompt = shapes
            .iter()
            .find(|(t, _)| t.contains("Europe en 1914"))
            .unwrap()
            .1;
        frame(vec![Event::PointerMoved(prompt), click(prompt, true)]);
        frame(vec![click(prompt, false)]);
        let shapes = frame(vec![Event::Text(
            "Une carte de l’Europe en 1914 coloriant la France et l’Empire allemand avec légende et les villes Paris et Berlin, puis une frise 1914-1918 de trois dates. Aucun autre bloc.".into(),
        )]);
        let button = shapes
            .iter()
            .find(|(t, _)| t.contains("Générer"))
            .unwrap()
            .1;
        assert!(button.y < 450.);
        frame(vec![Event::PointerMoved(button), click(button, true)]);
        frame(vec![click(button, false)]);
        assert!(st.pending.is_some());
        let start = std::time::Instant::now();
        while st.pending.is_some() {
            assert!(start.elapsed().as_secs() < 180, "Codex ne répond pas");
            std::thread::sleep(std::time::Duration::from_millis(100));
            ctx.run_ui(Default::default(), |ui| poll(ui, &mut st, &mut ed, 1.0))
                .textures_delta
                .clear();
        }
        assert!(st.error.is_none(), "{:?}", st.error);
        assert!(!ed.dirty && ed.page_text(0).is_empty());
        st.preview
            .take()
            .unwrap()
            .apply(&mut ed, 1., false)
            .unwrap();
        let els = ed
            .doc
            .pages
            .iter()
            .flat_map(|p| &p.elements)
            .collect::<Vec<_>>();
        assert!(ed.dirty && els.iter().any(|e|matches!(&e.kind,crate::model::Kind::Map(m) if m.epoque.as_deref()==Some("1914") && m.fills.len()>=2 && m.pins.len()==2)));
        assert!(els
            .iter()
            .any(|e| matches!(&e.kind,crate::model::Kind::Frise(f) if f.jalons.len()==3)));
        println!(
            "{} pages, {} blocs insérés",
            ed.doc.pages.len(),
            ed.doc.pages[0].elements.len()
        );
    }
}
