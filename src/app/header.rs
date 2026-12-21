//! Barre de l’éditeur. Les zones ont une largeur indépendante du titre et du zoom.
use super::*;
use crate::ui::presets;
use egui::{Rect, Response, Sense, Stroke, StrokeKind};

#[derive(Clone, Copy)]
struct LayoutBar {
    tools: bool,
    mode_labels: bool,
    pen_label: bool,
    actions: bool,
    history: bool,
    right: f32,
    middle: f32,
}

impl LayoutBar {
    fn new(width: f32, review: bool) -> Self {
        let tools = width >= 730.;
        let mode_labels = width >= 895.;
        let pen_label = width >= 1090.;
        let actions = width >= 1020. || (review && width >= 740.);
        let history = width >= 635. && !review;
        let middle = if review {
            0.
        } else {
            (if mode_labels { 192. } else { 76. }) + 6. + if pen_label { 82. } else { 34. }
        };
        // Zoom, relecture, diaporama, séparateur, révision et export.
        let right = (if tools { 124. + 4. + 32. } else { 60. })
            + 6.
            + 32.
            + 4.
            + 32.
            + 17.
            + (if actions {
                if review {
                    151.
                } else {
                    94.
                }
            } else {
                34.
            })
            + 8.
            + if actions { 116. } else { 38. };
        Self {
            tools,
            mode_labels,
            pen_label,
            actions,
            history,
            right,
            middle,
        }
    }
}

fn line(ui: &mut Ui) {
    ui.add_space(8.);
    let (r, _) = ui.allocate_exact_size(vec2(1., 20.), Sense::hover());
    ui.painter().rect_filled(r, 0., theme::BORDER);
    ui.add_space(8.);
}

fn button(
    ui: &mut Ui,
    width: f32,
    icon: &str,
    text: &str,
    fill: Color32,
    color: Color32,
    tip: &str,
) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(width, 32.), Sense::click());
    let active = resp.hovered() || resp.has_focus();
    let bg = if active {
        if fill == Color32::TRANSPARENT {
            theme::HOVER
        } else {
            widgets::lerp(fill, color, 0.08)
        }
    } else {
        fill
    };
    let scale = motion::press(ui.ctx(), resp.id, resp.is_pointer_button_down_on());
    let r = Rect::from_center_size(r.center(), r.size() * scale);
    let pa = ui.painter();
    pa.rect_filled(r, 9., bg);
    if resp.has_focus() {
        pa.rect_stroke(
            r,
            9.,
            Stroke::new(1., theme::ORANGE_DARK),
            StrokeKind::Inside,
        );
    }
    let g = pa.layout_no_wrap(text.to_owned(), theme::semibold(12. * scale), color);
    let offset = if text.is_empty() {
        0.
    } else {
        (g.size().x + 6.) * 0.5
    };
    pa.text(
        r.center() - vec2(offset, 0.),
        Align2::CENTER_CENTER,
        icon,
        egui::FontId::proportional(16. * scale),
        color,
    );
    if !text.is_empty() {
        pa.galley(r.center() + vec2(11., 0.) - g.size() * 0.5, g, color);
    }
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            ui.is_enabled(),
            if text.is_empty() { tip } else { text },
        )
    });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tip)
}

impl App {
    pub(super) fn top_bar(&mut self, ui: &mut Ui, now: f64) {
        let r = ui.max_rect();
        let spec = LayoutBar::new(r.width(), self.ed.review.is_some());
        let margin = if r.width() < 730. { 6. } else { 14. };
        let right = r.right() - margin - spec.right;
        let center = (r.center().x - spec.middle * 0.5).min(right - spec.middle - 14.);
        let row = |x: f32, end: f32| {
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(pos2(x, r.top()), pos2(end, r.bottom())))
                .layout(egui::Layout::left_to_right(egui::Align::Center))
        };
        ui.painter().hline(
            r.x_range(),
            r.bottom() - 0.5,
            Stroke::new(1., theme::BORDER),
        );
        let end = if self.ed.review.is_some() {
            right - 8.
        } else {
            center - 8.
        };
        ui.scope_builder(row(r.left() + margin, end), |ui| {
            ui.spacing_mut().item_spacing.x = 0.;
            if let Some(tex) = self
                .art
                .misc(ui.ctx(), "app-icon", ICON_SVG, 96)
                .filter(|_| r.width() >= 525.)
            {
                let resp = ui.add(
                    egui::Image::new(&tex)
                        .fit_to_exact_size(vec2(28., 28.))
                        .corner_radius(8)
                        .sense(Sense::click()),
                );
                if resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Retour à l’accueil")
                    .clicked()
                {
                    self.guarded(Then::Home, now);
                }
            }
            ui.add_space(5.);
            file_menu(self, ui, now);
            ui.add_space(6.);
            let width =
                (ui.available_width() - if spec.history { 81. } else { 0. }).clamp(42., 320.);
            self.document_title(ui, width, now);
            if spec.history {
                line(ui);
                ui.add_enabled_ui(self.ed.can_undo(), |ui| {
                    if widgets::icon_btn(ui, ph::ARROW_COUNTER_CLOCKWISE, "Annuler (Ctrl+Z)", false)
                        .clicked()
                    {
                        self.ed.undo(now);
                    }
                });
                ui.add_enabled_ui(self.ed.can_redo(), |ui| {
                    if widgets::icon_btn(ui, ph::ARROW_CLOCKWISE, "Rétablir (Ctrl+Y)", false)
                        .clicked()
                    {
                        self.ed.redo(now);
                    }
                });
            }
        });
        if self.ed.review.is_none() {
            ui.scope_builder(row(center, center + spec.middle), |ui| {
                ui.spacing_mut().item_spacing.x = 0.;
                self.mode_controls(ui, spec, now);
            });
        }
        ui.scope_builder(row(right, r.right() - margin), |ui| {
            ui.spacing_mut().item_spacing.x = 0.;
            self.zoom_controls(ui, spec.tools);
            ui.add_space(6.);
            self.proof_button(ui);
            ui.add_space(4.);
            if widgets::icon_btn(ui, ph::PRESENTATION, "Diaporama · F5", false).clicked() {
                crate::ui::atelier::present(&mut self.ed, ui.ctx(), now);
            }
            line(ui);
            self.review_button(ui, spec.actions, now);
            ui.add_space(8.);
            let export_text = format!("Exporter  {}", ph::CARET_DOWN);
            let resp = button(
                ui,
                if spec.actions { 116. } else { 38. },
                ph::DOWNLOAD_SIMPLE,
                if spec.actions { &export_text } else { "" },
                theme::ORANGE,
                Color32::WHITE,
                "Exporter ou enregistrer sous…",
            );
            self.export_menu(ui, resp, now);
        });
    }

    fn document_title(&mut self, ui: &mut Ui, width: f32, now: f64) {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 43.), Sense::hover());
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                ui.spacing_mut().interact_size.y = 18.;
                let title = ui.add(
                    egui::TextEdit::singleline(&mut self.ed.doc.title)
                        .id(Id::unique("editor-title"))
                        .font(theme::semibold(14.))
                        .text_color(theme::INK)
                        .frame(egui::Frame::NONE)
                        .margin(egui::Margin::symmetric(3, 1))
                        .min_size(vec2(0., 22.))
                        .align(Align2::LEFT_CENTER)
                        .desired_width((width - 6.).max(1.))
                        .hint_text("Titre de la fiche"),
                );
                if title.changed() {
                    self.ed.dirty = true;
                }
                if title.hovered() || title.has_focus() {
                    ui.painter().rect_stroke(
                        title.rect,
                        5.,
                        Stroke::new(
                            1.,
                            if title.has_focus() {
                                theme::ORANGE_SOFT
                            } else {
                                theme::BORDER
                            },
                        ),
                        StrokeKind::Inside,
                    );
                }
                title.on_hover_text(format!(
                    "{}\nClique pour renommer la fiche",
                    self.ed.doc.title
                ));
                let (icon, label, color) = if self.ed.dirty {
                    (
                        ph::FLOPPY_DISK,
                        "Enregistrer les modifications",
                        theme::ORANGE_DARK,
                    )
                } else if self.ed.path.is_some() {
                    (ph::CHECK_CIRCLE, "Enregistrée", theme::SUCCESS)
                } else {
                    (ph::FLOPPY_DISK, "Enregistrer la fiche", theme::INK2)
                };
                let label = if width < 92. {
                    ""
                } else if (width < 185. && self.ed.dirty)
                    || (width < 130. && self.ed.path.is_none())
                {
                    "Enregistrer"
                } else {
                    label
                };
                let (r, resp) = ui.allocate_exact_size(vec2(width, 20.), Sense::click());
                resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, "Enregistrer la fiche")
                });
                let color = if resp.hovered() {
                    theme::ORANGE_DARK
                } else {
                    color
                };
                let pa = ui.painter().with_clip_rect(r);
                pa.text(
                    r.left_center() + vec2(10., 0.),
                    Align2::CENTER_CENTER,
                    icon,
                    egui::FontId::proportional(13.),
                    color,
                );
                pa.text(
                    r.left_center() + vec2(21., 0.),
                    Align2::LEFT_CENTER,
                    label,
                    theme::body(10.5),
                    color,
                );
                if resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Enregistrer la fiche (Ctrl+S)")
                    .clicked()
                {
                    self.save(false, now);
                }
            },
        );
    }

    fn mode_controls(&mut self, ui: &mut Ui, spec: LayoutBar, now: f64) {
        let (group, _) = ui.allocate_exact_size(
            vec2(spec.middle - if spec.pen_label { 88. } else { 40. }, 36.),
            Sense::hover(),
        );
        ui.painter().rect_filled(group, 11., theme::HOVER);
        let mut x = group.left() + 3.;
        for (layout, icon, title, width, tip) in [
            (
                Layout::Free,
                ph::CURSOR_CLICK,
                "Libre",
                76.,
                "Libre · place chaque élément où tu veux",
            ),
            (
                Layout::Flow,
                ph::TEXT_ALIGN_LEFT,
                "Document",
                110.,
                "Document · le texte se poursuit sur les pages suivantes",
            ),
        ] {
            let width = if spec.mode_labels { width } else { 35. };
            let r = Rect::from_min_size(pos2(x, group.top() + 3.), vec2(width, 30.));
            let resp = ui.interact(r, ui.scope_id().with(title), Sense::click());
            let active = self.ed.doc.layout == layout;
            let color = if active {
                theme::ORANGE_DARK
            } else if resp.hovered() {
                theme::INK
            } else {
                theme::INK2
            };
            if active {
                ui.painter().rect_filled(r, 8., theme::SURFACE);
                ui.painter()
                    .rect_stroke(r, 8., Stroke::new(1., theme::BORDER), StrokeKind::Inside);
            }
            let label = if spec.mode_labels {
                format!("{icon}  {title}")
            } else {
                icon.into()
            };
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                if spec.mode_labels {
                    theme::semibold(12.)
                } else {
                    egui::FontId::proportional(16.)
                },
                color,
            );
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
            if resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(tip)
                .clicked()
                && !active
            {
                self.set_layout(layout, now);
            }
            x += width;
        }
        ui.add_space(6.);
        let on = self.ed.ink.on;
        if button(
            ui,
            if spec.pen_label { 82. } else { 34. },
            ph::PEN_NIB,
            if spec.pen_label { "Stylet" } else { "" },
            if on {
                theme::ORANGE_WASH
            } else {
                Color32::TRANSPARENT
            },
            if on { theme::ORANGE_DARK } else { theme::INK2 },
            "Stylet (P) · écrire, dessiner et surligner",
        )
        .clicked()
        {
            self.ed.ink.on = !on;
        }
    }

    fn zoom_controls(&mut self, ui: &mut Ui, full: bool) {
        let center = self.ed.canvas_rect.center();
        let x = ui.next_widget_position().x;
        if full && widgets::icon_btn(ui, ph::MINUS, "Zoom arrière", false).clicked() {
            self.ed.set_zoom_at(self.ed.zoom / 1.2, center);
        }
        let label = format!("{:.0} %  {}", self.ed.zoom * 100., ph::CARET_DOWN);
        let (r, resp) = ui.allocate_exact_size(vec2(60., 32.), Sense::click());
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            label,
            theme::semibold(11.5),
            if resp.hovered() {
                theme::ORANGE_DARK
            } else {
                theme::INK
            },
        );
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Choisir le zoom"));
        let resp = resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Choisir le zoom");
        egui::Popup::menu(&resp)
            .id(Id::unique("zoom-menu"))
            .show(|ui| {
                ui.set_width(170.);
                if ui
                    .button(format!("{}  Ajuster à l’écran", ph::FRAME_CORNERS))
                    .clicked()
                {
                    self.ed.fit();
                }
                if ui
                    .button(format!("{}  Pleine largeur", ph::ARROWS_HORIZONTAL))
                    .clicked()
                {
                    self.ed.fit_width();
                }
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height((ui.ctx().content_rect().height() - 175.).max(92.))
                    .show(ui, |ui| {
                        for n in [25, 50, 75, 100, 125, 150, 200, 300, 400, 500] {
                            if ui
                                .selectable_label(
                                    (100. * self.ed.zoom).round() == n as f32,
                                    format!("{n} %"),
                                )
                                .clicked()
                            {
                                self.ed.set_zoom_at(n as f32 / 100., center);
                            }
                        }
                    });
            });
        if full && widgets::icon_btn(ui, ph::PLUS, "Zoom avant", false).clicked() {
            self.ed.set_zoom_at(self.ed.zoom * 1.2, center);
        }
        let group = Rect::from_center_size(
            pos2(x + if full { 62. } else { 30. }, r.center().y),
            vec2(if full { 124. } else { 60. }, 32.),
        );
        ui.painter().rect_stroke(
            group,
            9.,
            Stroke::new(1., theme::BORDER),
            StrokeKind::Inside,
        );
        if full {
            ui.add_space(4.);
            if widgets::icon_btn(ui, ph::FRAME_CORNERS, "Ajuster à l’écran (Ctrl+0)", false)
                .clicked()
            {
                self.ed.fit();
            }
        }
    }

    fn proof_button(&mut self, ui: &mut Ui) {
        let n = self.ed.issue_count();
        let r = widgets::icon_btn(
            ui,
            ph::TEXT_A_UNDERLINE,
            "Relecture avec Foxy (F7)",
            self.proof_open,
        );
        if n > 0 {
            let c = r.rect.right_top() + vec2(-4., 5.);
            let txt = if n > 99 {
                "99+".to_string()
            } else {
                n.to_string()
            };
            let g = ui
                .painter()
                .layout_no_wrap(txt, theme::bold(9.), Color32::WHITE);
            let badge = Rect::from_center_size(c, vec2((g.size().x + 6.).max(14.), 14.));
            ui.painter().rect_filled(badge, 7., theme::SPELL);
            ui.painter().galley(c - g.size() * 0.5, g, Color32::WHITE);
        }
        if r.clicked() {
            self.proof_open = !self.proof_open;
        }
    }

    fn review_button(&mut self, ui: &mut Ui, labels: bool, now: f64) {
        let reviewing = self.ed.review.is_some();
        let (label, icon, tip) = if reviewing {
            ("Quitter la révision", ph::X, "Quitter la révision")
        } else {
            ("Réviser", ph::LIGHTNING, "Réviser les éléments cachés")
        };
        let width = if !labels {
            34.
        } else if reviewing {
            151.
        } else {
            94.
        };
        if button(
            ui,
            width,
            icon,
            if labels { label } else { "" },
            Color32::from_rgb(251, 240, 255),
            Color32::from_rgb(126, 46, 176),
            tip,
        )
        .clicked()
        {
            if reviewing {
                self.ed.review = None;
            } else {
                self.ed.finish_editing(now);
                self.ed.sel.clear();
                self.ed.review = Some(Review::default());
                if self.ed.quiz_total() == 0 {
                    self.toast(
                        ph::INFO,
                        "Rien n'est caché : choisis un élément puis l'œil de la barre d'outils.",
                        now,
                    );
                }
            }
        }
    }

    fn export_menu(&mut self, ui: &mut Ui, resp: Response, now: f64) {
        let mut chosen = None;
        egui::Popup::menu(&resp)
            .id(Id::unique("export-menu"))
            .show(|ui| {
                ui.set_width(270.0);
                widgets::section(ui, "Exporter la fiche");
                for (f, icon, title, sub) in [
                    (
                        Some(Format::Pdf),
                        ph::FILE_PDF,
                        "PDF",
                        "Pour imprimer ou partager",
                    ),
                    (
                        Some(Format::PdfHoles),
                        ph::EYE_SLASH,
                        "PDF à trous",
                        "Les éléments à cacher deviennent des cadres vides",
                    ),
                    (
                        Some(Format::Png),
                        ph::IMAGE,
                        "Image PNG",
                        "La page en cours, en haute définition",
                    ),
                    (
                        None,
                        ph::FLOPPY_DISK,
                        "Fiche .wkt",
                        "Pour la modifier plus tard",
                    ),
                ] {
                    let r = ui.add(
                        egui::Button::new(egui::text::LayoutJob::simple_format(
                            String::new(),
                            Default::default(),
                        ))
                        .min_size(vec2(ui.available_width(), 46.0)),
                    );
                    let rr = r.rect;
                    ui.painter().text(
                        rr.left_center() + vec2(12.0, 0.0),
                        Align2::LEFT_CENTER,
                        icon,
                        egui::FontId::proportional(20.0),
                        theme::ORANGE_DARK,
                    );
                    ui.painter().text(
                        rr.left_center() + vec2(44.0, -8.0),
                        Align2::LEFT_CENTER,
                        title,
                        theme::semibold(13.5),
                        theme::INK,
                    );
                    ui.painter().text(
                        rr.left_center() + vec2(44.0, 9.0),
                        Align2::LEFT_CENTER,
                        sub,
                        theme::body(11.0),
                        theme::INK2,
                    );
                    if r.clicked() {
                        chosen = Some(f);
                    }
                }
            });
        match chosen {
            Some(Some(f)) => self.start_export(ui, f, now),
            Some(None) => {
                self.save(true, now);
            }
            None => {}
        }
    }
}

impl App {
    pub(super) fn quick_insert(&mut self, ui: &mut Ui, actions: &mut Vec<Action>, now: f64) {
        ui.spacing_mut().item_spacing.x = 2.;
        let room = ui.available_width();
        let labels = room >= 640.;
        let page = room >= 340.;
        let tools = [
            (
                ph::TEXT_T,
                "Texte",
                76.,
                "Ajouter du texte (T) · double-clic sur la page",
            ),
            (ph::SHAPES, "Forme", 84., "Ajouter un rectangle (R)"),
            (ph::ARROW_UP_RIGHT, "Flèche", 82., "Ajouter une flèche (L)"),
            (ph::IMAGE, "Image", 82., "Importer une image"),
            (ph::FUNCTION, "Formule", 96., "Écrire une formule"),
            (
                ph::MAGIC_WAND,
                "Assistant IA",
                118.,
                "Ouvrir l’assistant IA",
            ),
        ];
        let mut chosen = None;
        if room < 219. {
            let plus = widgets::icon_btn(ui, ph::PLUS, "Insérer", false);
            egui::Popup::menu(&plus).show(|ui| {
                for (i, (icon, name, _, _)) in tools.iter().enumerate() {
                    if ui.button(format!("{icon}  {name}")).clicked() {
                        chosen = Some(i);
                    }
                }
            });
        } else {
            for (i, (icon, name, width, tip)) in tools.into_iter().enumerate() {
                let ai = i == 5;
                let active = ai && self.side.open && self.side.tab == side::Tab::Ai;
                let color = if ai { theme::ULTRA_C } else { theme::INK2 };
                if button(
                    ui,
                    if labels { width } else { 34. },
                    icon,
                    if labels { name } else { "" },
                    if active {
                        Color32::from_rgb(245, 238, 255)
                    } else {
                        Color32::TRANSPARENT
                    },
                    color,
                    tip,
                )
                .clicked()
                {
                    chosen = Some(i);
                }
            }
        }
        match chosen {
            Some(0) => self.ed.add(presets::body_text(), now),
            Some(1) => self.ed.add(presets::shape(ShapeKind::Rect), now),
            Some(2) => self.ed.add(presets::arrow(true), now),
            Some(3) => actions.push(Action::ImportImage),
            Some(4) => actions.push(Action::Formula(String::new())),
            Some(5) => {
                self.side.open = !(self.side.open && self.side.tab == side::Tab::Ai);
                self.side.tab = side::Tab::Ai;
            }
            _ => {}
        }
        if page {
            let n = self.ed.doc.pages.len();
            let g = ui.painter().layout_no_wrap(
                format!("Page {} / {n}", self.ed.page + 1),
                theme::semibold(11.5),
                theme::INK2,
            );
            if g.size().x + 8. <= ui.available_width() {
                let pos = ui.max_rect().right_center() - vec2(g.size().x, g.size().y * 0.5);
                ui.painter().galley(pos, g, theme::INK2);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn window() -> (egui::Context, App) {
        let ctx = egui::Context::default();
        // Sans profil, récupération de brouillon ni inventaire asynchrone des polices du PC.
        theme::apply(&ctx);
        let fontbook = FontBook::install(&ctx);
        let app = App {
            home: false,
            ed: Editor::new(Document::new("Les dérivées", 794., 1123.), None),
            art: ArtCache::default(),
            fontbook,
            side: SideState::default(),
            proof_open: false,
            ribbon_tab: Default::default(),
            leitner: Default::default(),
            maj: Default::default(),
            words: (u64::MAX, 0),
            settings: Settings::default(),
            recents: vec![],
            has_autosave: false,
            last_autosave: 0.0,
            export: Arc::new(Mutex::new(Status::Idle)),
            toasts: Vec::new(),
            dialog: None,
            allow_close: false,
            window_title: String::new(),
            perf: None,
            shot: None,
            ai_setup: None,
            math: None,
            demo_formulas: false,
            last_map_sel: None,
            demo_map: None,
            last_block_sel: None,
            demo_blocks: Vec::new(),
            demo_graph: None,
            demo_place: None,
            demo_zoom: None,
            demo_export: None,
            hub: Default::default(),
            ctx: ctx.clone(),
            demo_actions: Vec::new(),
        };
        (ctx, app)
    }
    fn frame(
        ctx: &egui::Context,
        app: &mut App,
        width: f32,
        events: Vec<egui::Event>,
    ) -> Vec<(String, Rect)> {
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 610.))),
            events,
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(1.5);
        let mut out = ctx.run_ui(input, |ui| {
            egui::Panel::top("top")
                .exact_size(54.)
                .frame(egui::Frame::NONE)
                .show(ui, |ui| app.top_bar(ui, 0.));
            let r = Rect::from_min_size(pos2(0., 54.), vec2(width, 44.));
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(r)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| {
                    app.quick_insert(ui, &mut vec![], 0.);
                },
            );
        });
        out.textures_delta.clear();
        out.shapes
            .into_iter()
            .filter_map(|c| {
                if let egui::Shape::Text(t) = c.shape {
                    let bounds = Rect::from_min_size(t.pos, t.galley.size());
                    let value = t.galley.text();
                    if !value.starts_with("Les dérivées") {
                        assert!(
                            bounds.left() >= -1.
                                && bounds.right() <= width + 1.
                                && c.clip_rect.expand(1.).contains_rect(bounds),
                            "width={width} {value} {bounds:?} clip {:?}",
                            c.clip_rect
                        );
                    }
                    Some((value.to_string(), bounds.intersect(c.clip_rect)))
                } else {
                    None
                }
            })
            .collect()
    }

    #[test]
    fn titre_long_modes_et_relecture_a_150_pour_cent() {
        let (ctx, mut app) = window();
        app.ed.doc.title = "Les dérivées et les fonctions réciproques ".repeat(12);
        app.ed.zoom = 5.;
        for review in [false, true] {
            app.ed.review = review.then(Review::default);
            for width in [
                480., 525., 635., 730., 740., 895., 960., 1020., 1090., 1280., 1920.,
            ] {
                app.ed.dirty = true;
                let labels = frame(&ctx, &mut app, width, vec![]);
                if width >= 1020. {
                    assert!(labels.iter().any(|(s, _)| s.starts_with("Exporter")));
                    assert!(labels.iter().any(|(s, _)| s
                        == if review {
                            "Quitter la révision"
                        } else {
                            "Réviser"
                        }));
                }
                for (i, (s, r)) in labels.iter().enumerate() {
                    if !r.is_positive() || s.is_empty() {
                        continue;
                    }
                    for (other, b) in labels.iter().take(i) {
                        if b.is_positive() && !other.is_empty() {
                            assert!(
                                !r.shrink(1.).intersects(b.shrink(1.)),
                                "{width} {s} {r:?} / {other} {b:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn clic_outils_rapides_zoom_et_revision() {
        let (ctx, mut app) = window();
        let click = |app: &mut App, label: &str| {
            let labels = frame(&ctx, app, 1280., vec![]);
            let pos = labels
                .iter()
                .find(|(s, _)| s == label)
                .unwrap_or_else(|| panic!("Introuvable {label}"))
                .1
                .center();
            let event = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(
                &ctx,
                app,
                1280.,
                vec![egui::Event::PointerMoved(pos), event(true)],
            );
            frame(&ctx, app, 1280., vec![event(false)]);
        };
        click(&mut app, "Forme");
        assert!(matches!(
            app.ed.first_selected().unwrap().kind,
            Kind::Shape(_)
        ));
        click(&mut app, "Stylet");
        assert!(app.ed.ink.on);
        click(&mut app, "Stylet");
        click(&mut app, "Assistant IA");
        assert!(app.side.open && app.side.tab == side::Tab::Ai);
        let z = app.ed.zoom;
        click(&mut app, ph::PLUS);
        assert!(app.ed.zoom > z);
        click(&mut app, "Réviser");
        assert!(app.ed.review.is_some());
        click(&mut app, "Quitter la révision");
        assert!(app.ed.review.is_none());
    }
}
