//! Ruban du mode Document, comme dans un traitement de texte : quatre onglets (Accueil,
//! Insertion, Mise en page, Révision) et des groupes légendés. Rien n'y est animé, sauf le
//! soulignement de l'onglet actif qui glisse (180 ms, on change d'onglet de temps en temps).

use super::side::{SideState, Tab};
use super::{presets, props, widgets, Action};
use crate::docflow;
use crate::editor::Editor;
use crate::fonts::FontBook;
use crate::model::*;
use crate::motion;
use crate::theme;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use egui_phosphor::regular as ph;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum RTab {
    #[default]
    Home,
    Insert,
    Layout,
    Review,
}

const TABS: [(RTab, &str); 4] = [
    (RTab::Home, "Accueil"),
    (RTab::Insert, "Insertion"),
    (RTab::Layout, "Mise en page"),
    (RTab::Review, "Révision"),
];
const TAB_H: f32 = 34.0;
pub const H: f32 = TAB_H + 78.0;

pub struct Ctx<'a> {
    pub ed: &'a mut Editor,
    pub fontbook: &'a mut FontBook,
    pub side: &'a mut SideState,
    pub proof_open: &'a mut bool,
    pub words: usize,
    pub actions: &'a mut Vec<Action>,
}

pub fn show(ui: &mut Ui, tab: &mut RTab, c: Ctx) {
    let full = ui.max_rect();
    let p = ui.painter().clone();
    // Onglets
    let mut x = full.left() + 16.0;
    let mut active = None;
    for (t, label) in TABS {
        let sel = *tab == t;
        let g = p.layout_no_wrap(label.to_string(), theme::semibold(12.5), theme::INK);
        let r = Rect::from_min_size(pos2(x, full.top()), vec2(g.size().x + 24.0, TAB_H));
        let resp = ui.interact(r, Id::new(("rtab", label)), Sense::click());
        let col = if sel || resp.hovered() {
            theme::INK
        } else {
            theme::INK2
        };
        p.galley(r.center() - g.size() * 0.5, g, col);
        if resp.clicked() {
            *tab = t;
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if sel {
            active = Some(r);
        }
        x = r.right() + 2.0;
    }
    if let Some(r) = active {
        let ux = motion::animate(
            ui.ctx(),
            Id::new("rtab-x"),
            r.left() + 12.0,
            0.18,
            motion::ease_in_out,
        );
        let uw = motion::animate(
            ui.ctx(),
            Id::new("rtab-w"),
            r.width() - 24.0,
            0.18,
            motion::ease_in_out,
        );
        p.rect_filled(
            Rect::from_min_size(pos2(ux, r.bottom() - 3.0), vec2(uw, 3.0)),
            1.5,
            theme::ORANGE,
        );
    }
    p.hline(
        full.x_range(),
        full.top() + TAB_H - 0.5,
        Stroke::new(1.0, theme::DIVIDER),
    );

    let body = Rect::from_min_max(
        pos2(full.left() + 10.0, full.top() + TAB_H + 4.0),
        pos2(full.right() - 10.0, full.bottom() - 2.0),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(body)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
        |ui| {
            ui.set_clip_rect(body);
            egui::ScrollArea::horizontal()
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 2.0);
                        match *tab {
                            RTab::Home => home(ui, c),
                            RTab::Insert => insert(ui, c),
                            RTab::Layout => layout(ui, c),
                            RTab::Review => review(ui, c),
                        }
                    });
                });
        },
    );
}

/// Un groupe du ruban : son contenu, puis sa légende dessous, puis un trait.
fn group(ui: &mut Ui, caption: &str, add: impl FnOnce(&mut Ui)) {
    let r = ui
        .vertical(|ui| {
            ui.set_min_height(66.0);
            ui.horizontal(|ui| {
                ui.set_min_height(52.0);
                add(ui)
            });
            ui.add_space(1.0);
        })
        .response
        .rect;
    ui.painter().text(
        pos2(r.center().x, r.bottom() + 4.0),
        Align2::CENTER_BOTTOM,
        caption,
        theme::body(10.0),
        theme::MUTED,
    );
    ui.add_space(6.0);
    let (sr, _) = ui.allocate_exact_size(vec2(1.0, 62.0), Sense::hover());
    ui.painter()
        .rect_filled(sr.translate(vec2(0.0, 4.0)), 0.0, theme::DIVIDER);
    ui.add_space(6.0);
}

/// Le paragraphe visé : celui où l'on écrit, sinon le texte sélectionné.
fn target(ed: &Editor) -> Option<(u64, TextProps, Option<String>)> {
    let id = ed.editing.or_else(|| ed.sel.first().copied())?;
    match ed.doc.get(id) {
        Some(e) => match &e.kind {
            Kind::Text(t) if !e.locked => Some((id, t.clone(), e.para.clone())),
            _ => None,
        },
        None => None,
    }
}

fn set_style(ed: &mut Editor, key: &str, now: f64) {
    if ed.sel.is_empty() {
        if let Some(id) = ed.editing {
            ed.sel = vec![id];
        }
    }
    ed.edit_selected(now, |e| {
        if matches!(e.kind, Kind::Text(_)) && e.flow {
            docflow::apply_style(e, key);
        }
    });
}

/// Carte de la galerie de styles, dessinée dans le style qu'elle applique.
fn style_card(ui: &mut Ui, key: &str, label: &str, current: bool, enabled: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(
        vec2(78.0, 52.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let s = motion::press(ui.ctx(), resp.id, resp.is_pointer_button_down_on());
    let p = ui.painter();
    let hovered = resp.hovered() && enabled;
    let mut shapes = vec![
        egui::Shape::rect_filled(
            rect,
            theme::R_SM,
            if hovered {
                theme::HOVER
            } else {
                theme::SURFACE
            },
        ),
        egui::Shape::rect_stroke(
            rect,
            theme::R_SM,
            if current {
                Stroke::new(1.5, theme::INK)
            } else {
                Stroke::new(1.0, theme::BORDER)
            },
            StrokeKind::Inside,
        ),
    ];
    let (font, color) = match key {
        "titre" => (theme::display(19.0), theme::INK),
        "titre1" => (theme::display(15.5), theme::INK),
        "titre2" => (theme::bold(12.5), theme::ORANGE_DARK),
        "citation" => (theme::body(12.0), theme::INK2),
        _ => (theme::body(12.5), theme::INK),
    };
    let text = match key {
        "liste" => "•  Liste",
        "citation" => "« Citation »",
        _ => label,
    };
    if key == "citation" {
        shapes.push(egui::Shape::rect_filled(
            Rect::from_min_size(rect.min + vec2(9.0, 15.0), vec2(2.5, 22.0)),
            1.0,
            theme::ORANGE,
        ));
    }
    let color = if enabled {
        color
    } else {
        color.gamma_multiply(0.4)
    };
    let g = p.layout_no_wrap(text.to_string(), font, color);
    shapes.push(egui::Shape::galley(
        rect.center() - g.size() * 0.5 + vec2(if key == "citation" { 4.0 } else { 0.0 }, 0.0),
        g,
        color,
    ));
    widgets::add_scaled(ui, rect.center(), s, shapes);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn box_menu(ui: &mut Ui, id: &str, label: &str, mut pick: impl FnMut(&presets::BoxPreset)) {
    let resp = widgets::ribbon_btn(ui, ph::SQUARE_HALF, label, false);
    egui::Popup::menu(&resp).id(Id::new(id)).show(|ui| {
        ui.set_width(210.0);
        widgets::section(ui, "Encadrés de cours");
        for b in presets::BOXES {
            let (r, resp) =
                ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
            let p = ui.painter();
            if resp.hovered() {
                p.rect_filled(r, 6.0, theme::HOVER);
            }
            let sw = Rect::from_min_size(r.left_center() + vec2(8.0, -9.0), vec2(18.0, 18.0));
            p.rect_filled(sw, 5.0, b.fill.to_egui());
            p.rect_filled(
                Rect::from_min_size(sw.min, vec2(4.0, 18.0)),
                2.0,
                b.accent.to_egui(),
            );
            p.text(
                r.left_center() + vec2(36.0, 0.0),
                Align2::LEFT_CENTER,
                b.label,
                theme::semibold(12.5),
                theme::INK,
            );
            if resp.clicked() {
                pick(b);
                ui.close();
            }
        }
    });
}

/// Mode Document : blocs de texte côte à côte. Chaque choix montre sa mise en page en
/// miniature, pour choisir d'un coup d'œil.
fn blocs_menu(ui: &mut Ui, ed: &mut crate::editor::Editor, now: f64) {
    let resp = widgets::ribbon_btn(ui, ph::TEXT_COLUMNS, "Blocs de texte", false)
        .on_hover_text("Des blocs de texte côte à côte ; tire le bord droit d'un paragraphe pour régler sa largeur");
    egui::Popup::menu(&resp)
        .id(Id::new("blocs-texte"))
        .show(|ui| {
            ui.set_width(220.0);
            widgets::section(ui, "Blocs de texte");
            for (n, label) in [
                (1usize, "Un bloc étroit"),
                (2, "Deux colonnes"),
                (3, "Trois colonnes"),
            ] {
                let (r, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
                let p = ui.painter();
                let t = crate::motion::animate(
                    ui.ctx(),
                    Id::new(("bloc-hover", n)),
                    if resp.hovered() { 1.0 } else { 0.0 },
                    0.15,
                    crate::motion::ease_out,
                );
                if t > 0.01 {
                    p.rect_filled(r, 6.0, theme::HOVER.gamma_multiply(t));
                }
                // Miniature : une page, ses blocs en orange.
                let page =
                    Rect::from_min_size(r.left_center() + vec2(8.0, -11.0), vec2(30.0, 22.0));
                p.rect_filled(page, 3.0, theme::SURFACE);
                p.rect_stroke(
                    page,
                    3.0,
                    Stroke::new(1.0, theme::INK.gamma_multiply(0.15)),
                    egui::StrokeKind::Inside,
                );
                let inner = page.shrink(4.0);
                let gap = 2.0;
                let k = n.max(2) as f32;
                let w = (inner.width() - gap * (k - 1.0)) / k;
                for i in 0..n {
                    let b = Rect::from_min_size(
                        inner.min + vec2(i as f32 * (w + gap), 0.0),
                        vec2(w, inner.height()),
                    );
                    p.rect_filled(b, 1.5, theme::ORANGE.gamma_multiply(0.75));
                }
                p.text(
                    r.left_center() + vec2(48.0, 0.0),
                    Align2::LEFT_CENTER,
                    label,
                    theme::semibold(12.5),
                    theme::INK,
                );
                if resp.clicked() {
                    ed.insert_text_blocks(n, now);
                    ui.close();
                }
            }
        });
}

fn home(ui: &mut Ui, c: Ctx) {
    let now = ui.input(|i| i.time);
    let t = target(c.ed);
    let current = t.as_ref().and_then(|x| x.2.clone()).unwrap_or_default();
    group(ui, "Styles", |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (key, label) in docflow::STYLES {
            if style_card(ui, key, label, current == *key, t.is_some())
                .on_hover_text(format!("Style « {label} »"))
                .clicked()
            {
                set_style(c.ed, key, now);
            }
        }
        ui.add_enabled_ui(t.is_some(), |ui| {
            box_menu(
                ui,
                "style-box",
                if current.starts_with("box:") {
                    "Encadré ▾"
                } else {
                    "Encadrés ▾"
                },
                |b| {
                    set_style(c.ed, &format!("box:{}", b.label), now);
                },
            );
        });
    });
    group(ui, "Police et paragraphe", |ui| match &t {
        Some((_, props, _)) => {
            if c.ed.sel.is_empty() {
                if let Some(id) = c.ed.editing {
                    c.ed.sel = vec![id];
                }
            }
            ui.vertical(|ui| {
                ui.add_space(10.0);
                ui.horizontal(|ui| props::text_controls(ui, c.ed, c.fontbook, props, now));
            });
        }
        None => {
            ui.vertical(|ui| {
                ui.add_space(18.0);
                ui.label(
                    RichText::new("Clique dans le texte pour le mettre en forme.")
                        .color(theme::MUTED)
                        .size(12.0),
                );
            });
        }
    });
    group(ui, "Insérer", |ui| {
        if widgets::ribbon_btn(ui, ph::FUNCTION, "Formule", false)
            .on_hover_text("Écrire une formule de maths, de physique ou de chimie")
            .clicked()
        {
            c.actions.push(Action::Formula(String::new()));
        }
        if c.ed.flow_mode() {
            blocs_menu(ui, c.ed, now);
        }
    });
}

fn insert(ui: &mut Ui, c: Ctx) {
    let now = ui.input(|i| i.time);
    group(ui, "Contenu", |ui| {
        if widgets::ribbon_btn(ui, ph::FUNCTION, "Formule", false)
            .on_hover_text("Maths, physique, chimie : tape « fraction », glisse, remplis")
            .clicked()
        {
            c.actions.push(Action::Formula(String::new()));
        }
        if widgets::ribbon_btn(ui, ph::IMAGE, "Image", false).clicked() {
            c.actions.push(Action::ImportImage);
        }
        box_menu(ui, "insert-box", "Encadré", |b| {
            c.ed.add(presets::boxed(b), now)
        });
        if c.ed.flow_mode() {
            blocs_menu(ui, c.ed, now);
        }
        if widgets::ribbon_btn(ui, ph::CARDS, "Carte Q/R", false)
            .on_hover_text("Une question, et sa réponse cachée en mode révision")
            .clicked()
        {
            let q = presets::BOXES
                .iter()
                .find(|b| b.label == "Question")
                .unwrap();
            let a = presets::BOXES
                .iter()
                .find(|b| b.label == "Réponse")
                .unwrap();
            c.ed.add(presets::boxed(q), now);
            c.ed.add(presets::boxed(a), now);
        }
        let on = c.side.open && c.side.tab == Tab::Maps;
        if widgets::ribbon_btn(ui, ph::MAP_TRIFOLD, "Carte", on)
            .on_hover_text("Carte d'histoire ou de géographie : lieux, pays coloriés, zones")
            .clicked()
        {
            c.side.open = !on;
            c.side.tab = Tab::Maps;
        }
        for (tab, icon, label, tip) in [
            (Tab::Frises, ph::CALENDAR_DOTS, "Frise", "Frise chronologique : périodes, dates, images"),
            (Tab::Sciences, ph::FLASK, "Sciences", "SVT, physique, chimie, graphiques : schémas à légender et outils qui calculent en direct"),
            (Tab::Circuits, ph::CIRCUITRY, "Circuit", "Circuit électrique calculé en direct, avec son bilan d'énergie"),
            (Tab::Code, ph::CODE, "Code", "Programme Python qui s'exécute dans la fiche"),
            (Tab::Langues, ph::TRANSLATE, "Langues", "Accents, conjugaison, vocabulaire à tester, faux amis"),
        ] {
            let on = c.side.open && c.side.tab == tab;
            if widgets::ribbon_btn(ui, icon, label, on).on_hover_text(tip).clicked() {
                c.side.open = !on;
                c.side.tab = tab;
            }
        }
        if widgets::ribbon_btn(ui, ph::FILE_DASHED, "Saut de page", false)
            .on_hover_text("La suite commence sur une nouvelle page")
            .clicked()
        {
            docflow::insert_break(c.ed, ui.ctx(), now);
        }
    });
    group(ui, "Illustrations (posées librement)", |ui| {
        for (tab, icon, label) in [
            (Tab::Stickers, ph::SMILEY_STICKER, "Stickers"),
            (Tab::Workyt, ph::SPARKLE, "Icônes Workyt"),
            (Tab::Shapes, ph::SHAPES, "Formes"),
        ] {
            let on = c.side.open && c.side.tab == tab;
            if widgets::ribbon_btn(ui, icon, label, on).clicked() {
                c.side.open = !on;
                c.side.tab = tab;
            }
        }
    });
    group(ui, "Assistants", |ui| {
        for (tab, icon, label) in [
            (Tab::Formulas, ph::MATH_OPERATIONS, "Catalogue"),
            (Tab::Sources, ph::BOOKS, "Sources"),
            (Tab::Ai, ph::MAGIC_WAND, "IA"),
        ] {
            let on = c.side.open && c.side.tab == tab;
            if widgets::ribbon_btn(ui, icon, label, on).clicked() {
                c.side.open = !on;
                c.side.tab = tab;
            }
        }
    });
}

fn chip_row(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.add_space(13.0);
        ui.horizontal(add);
    });
}

fn layout(ui: &mut Ui, c: Ctx) {
    let now = ui.input(|i| i.time);
    let ed = c.ed;
    group(ui, "Papier (toutes les pages)", |ui| {
        let cur = ed.doc.pages[0].paper;
        for paper in Paper::ALL {
            let label = if paper == Paper::Grid {
                "Carreaux"
            } else {
                paper.label()
            };
            let resp = widgets::ribbon_pict(ui, label, cur == paper, |sh, r, ink| {
                paper_glyph(sh, r, ink, paper)
            })
            .on_hover_text(paper.label());
            if resp.clicked() && cur != paper {
                ed.checkpoint();
                for p in &mut ed.doc.pages {
                    p.paper = paper;
                }
                ed.touched(now);
            }
        }
    });
    group(ui, "Fond", |ui| {
        ui.vertical(|ui| {
            ui.add_space(4.0);
            if let Some(Some(col)) = widgets::color_button(
                ui,
                Id::new("rb-bg"),
                Some(ed.doc.pages[0].background),
                "Couleur des pages",
                false,
                None,
            ) {
                ed.checkpoint();
                for p in &mut ed.doc.pages {
                    p.background = col;
                }
                ed.touched(now);
            }
            ui.label(
                RichText::new("Couleur")
                    .font(theme::semibold(11.0))
                    .color(theme::INK2),
            );
        });
    });
    group(ui, "Marges", |ui| {
        for (label, m, inset) in [
            ("Étroites", 44.0, 1.5),
            ("Normales", 72.0, 3.0),
            ("Larges", 104.0, 4.5),
        ] {
            let on = (ed.doc.margin - m).abs() < 1.0;
            let resp = widgets::ribbon_pict(ui, label, on, |sh, r, ink| {
                let inner = widgets::mini_page(sh, r, ink, false)
                    .expand(3.0)
                    .shrink(inset);
                sh.extend(egui::Shape::dashed_line(
                    &[
                        inner.left_top(),
                        inner.right_top(),
                        inner.right_bottom(),
                        inner.left_bottom(),
                        inner.left_top(),
                    ],
                    Stroke::new(1.0, ink.gamma_multiply(0.7)),
                    2.0,
                    1.5,
                ));
            });
            if resp.clicked() && !on {
                ed.checkpoint();
                ed.doc.margin = m;
                ed.touched(now);
            }
        }
    });
    group(ui, "Orientation", |ui| {
        let portrait = ed.doc.height >= ed.doc.width;
        for (label, want) in [("Portrait", true), ("Paysage", false)] {
            let resp = widgets::ribbon_pict(ui, label, portrait == want, |sh, r, ink| {
                let inner = widgets::mini_page(sh, r, ink, !want);
                for k in 0..3 {
                    let y = inner.top() + 1.0 + k as f32 * 4.0;
                    let w = if k == 2 {
                        inner.width() * 0.6
                    } else {
                        inner.width()
                    };
                    sh.push(egui::Shape::line_segment(
                        [pos2(inner.left(), y), pos2(inner.left() + w, y)],
                        Stroke::new(1.2, ink.gamma_multiply(0.55)),
                    ));
                }
            });
            if resp.clicked() && portrait != want {
                ed.checkpoint();
                std::mem::swap(&mut ed.doc.width, &mut ed.doc.height);
                ed.fit_pending = true;
                ed.touched(now);
            }
        }
    });
}

/// Pictogramme d'un papier : une mini-feuille avec sa réglure.
fn paper_glyph(sh: &mut Vec<egui::Shape>, r: Rect, ink: Color32, paper: Paper) {
    use egui::Shape;
    let inner = widgets::mini_page(sh, r, ink, false);
    let thin = Stroke::new(0.8, theme::SKY);
    match paper {
        Paper::Blank => {}
        Paper::Lines => {
            let mut y = inner.top() + 2.0;
            while y < inner.bottom() {
                sh.push(Shape::line_segment(
                    [pos2(inner.left() - 1.0, y), pos2(inner.right() + 1.0, y)],
                    thin,
                ));
                y += 3.5;
            }
        }
        Paper::Grid => {
            let mut t = 0.0;
            while t <= inner.width() + 0.1 {
                sh.push(Shape::line_segment(
                    [
                        pos2(inner.left() + t, inner.top()),
                        pos2(inner.left() + t, inner.bottom()),
                    ],
                    thin,
                ));
                t += 3.0;
            }
            let mut t = 0.0;
            while t <= inner.height() + 0.1 {
                sh.push(Shape::line_segment(
                    [
                        pos2(inner.left(), inner.top() + t),
                        pos2(inner.right(), inner.top() + t),
                    ],
                    thin,
                ));
                t += 3.0;
            }
        }
        Paper::Seyes => {
            let mut y = inner.top() + 1.0;
            let mut k = 0;
            while y < inner.bottom() {
                let st = if k % 4 == 0 {
                    Stroke::new(1.0, Color32::from_rgb(0x8E, 0x7C, 0xC3))
                } else {
                    Stroke::new(0.6, theme::SKY.gamma_multiply(0.7))
                };
                sh.push(Shape::line_segment(
                    [pos2(inner.left() - 1.0, y), pos2(inner.right() + 1.0, y)],
                    st,
                ));
                y += 1.6;
                k += 1;
            }
            let x = inner.left() + 3.0;
            sh.push(Shape::line_segment(
                [pos2(x, inner.top() - 2.0), pos2(x, inner.bottom() + 2.0)],
                Stroke::new(1.0, theme::SPELL),
            ));
        }
        Paper::Dots => {
            let mut y = inner.top() + 1.0;
            while y < inner.bottom() {
                let mut x = inner.left() + 1.0;
                while x < inner.right() {
                    sh.push(Shape::circle_filled(
                        pos2(x, y),
                        0.8,
                        ink.gamma_multiply(0.6),
                    ));
                    x += 3.5;
                }
                y += 3.5;
            }
        }
    }
}

fn review(ui: &mut Ui, c: Ctx) {
    let n = c.ed.issue_count();
    group(ui, "Relecture", |ui| {
        let label = if n == 0 {
            "Relecture".to_string()
        } else {
            format!("Relecture ({n})")
        };
        if widgets::ribbon_btn(ui, ph::TEXT_A_UNDERLINE, &label, *c.proof_open)
            .on_hover_text("Foxy relit l'orthographe et la grammaire (F7)")
            .clicked()
        {
            *c.proof_open = !*c.proof_open;
        }
        if widgets::ribbon_btn(ui, ph::TEXT_AA, "Orthographe", c.ed.spell)
            .on_hover_text("Souligner les fautes d'orthographe")
            .clicked()
        {
            c.ed.spell = !c.ed.spell;
        }
        if widgets::ribbon_btn(ui, ph::PARAGRAPH, "Grammaire", c.ed.grammar)
            .on_hover_text("Souligner les fautes de grammaire")
            .clicked()
        {
            c.ed.grammar = !c.ed.grammar;
        }
    });
    group(ui, "Statistiques", |ui| {
        ui.vertical(|ui| {
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!(
                    "{} mot{}",
                    c.words,
                    if c.words > 1 { "s" } else { "" }
                ))
                .font(theme::display(20.0))
                .color(theme::INK),
            );
            let pages = c.ed.doc.pages.len();
            ui.label(
                RichText::new(format!("{pages} page{}", if pages > 1 { "s" } else { "" }))
                    .size(11.5)
                    .color(theme::MUTED),
            );
        });
    });
    group(ui, "Révision active", |ui| {
        let first = c.ed.first_selected().cloned();
        ui.add_enabled_ui(first.is_some(), |ui| {
            let on = first.as_ref().is_some_and(|e| e.quiz);
            let tip = "Cache l'élément choisi : le bouton « Réviser » le fait apparaître au clic.";
            if widgets::ribbon_btn(ui, ph::EYE_SLASH, "Cacher", on)
                .on_hover_text(tip)
                .on_disabled_hover_text("Choisis d'abord un élément à cacher.")
                .clicked()
            {
                let now = ui.input(|i| i.time);
                c.ed.edit_selected(now, |e| e.quiz = !on);
            }
        });
        if widgets::ribbon_btn(ui, ph::CARDS, "Flashcards", false)
            .on_hover_text("Révision espacée : les cartes de la fiche, rangées en 5 boîtes")
            .clicked()
        {
            c.actions.push(Action::RevisionEspacee);
        }
    });
    let _ = Color32::WHITE;
}
