//! Barre latérale : rail d'onglets et bibliothèque (modèles, texte, formes, stickers,
//! icônes Workyt et Foxy, images, page, calques). Tout se clique ou se glisse sur la page.

use super::widgets::{self, section};
use super::{presets, Action};
use crate::art::{self, ArtCache};
use crate::editor::Editor;
use crate::geom;
use crate::model::*;
use crate::motion;
use crate::render::{self, View};
use crate::templates::TEMPLATES;
use crate::theme;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use egui_phosphor::regular as ph;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Composer,
    Templates,
    Text,
    Shapes,
    Stickers,
    Workyt,
    Images,
    Page,
    Layers,
    Sources,
    Ai,
    Formulas,
    Maps,
    Circuits,
    Sciences,
    Code,
    Frises,
    Langues,
}

const TABS: [(Tab, &str, &str); 18] = [
    (Tab::Composer, ph::SQUARES_FOUR, "Composer"),
    (Tab::Templates, ph::LAYOUT, "Modèles"),
    (Tab::Ai, ph::MAGIC_WAND, "IA"),
    (Tab::Sources, ph::BOOKS, "Sources"),
    (Tab::Text, ph::TEXT_T, "Texte"),
    (Tab::Formulas, ph::FUNCTION, "Formules"),
    (Tab::Maps, ph::MAP_TRIFOLD, "Cartes"),
    (Tab::Frises, ph::CALENDAR_DOTS, "Frises"),
    (Tab::Sciences, ph::FLASK, "Sciences"),
    (Tab::Circuits, ph::CIRCUITRY, "Circuits"),
    (Tab::Code, ph::CODE, "Code"),
    (Tab::Langues, ph::TRANSLATE, "Langues"),
    (Tab::Shapes, ph::SHAPES, "Formes"),
    (Tab::Stickers, ph::SMILEY_STICKER, "Stickers"),
    (Tab::Workyt, ph::SPARKLE, "Workyt"),
    (Tab::Images, ph::IMAGE, "Images"),
    (Tab::Page, ph::FILE, "Page"),
    (Tab::Layers, ph::STACK, "Calques"),
];

pub struct SideState {
    pub studio: Option<super::construction::Studio>,
    pub card_style: presets::CardStyle,
    pub card_palette: bool,
    pub shapes: super::shapes::State,
    pub tab: Tab,
    pub composer: super::composer::State,
    pub open: bool,
    pub search: String,
    pub template_query: String,
    pub sticker_cat: Option<&'static str>,
    pub tint: Rgba,
    /// Élément en cours de glisser-déposer depuis la bibliothèque.
    pub dragging: Option<Element>,
    pub sources: super::sources::State,
    pub ai: super::ai::State,
    pub carte: super::carte::State,
    pub langues: super::langues::State,
}

impl Default for SideState {
    fn default() -> Self {
        Self {
            studio: None,
            card_style: Default::default(),
            card_palette: false,
            shapes: Default::default(),
            tab: Tab::Composer,
            composer: Default::default(),
            open: true,
            search: String::new(),
            template_query: String::new(),
            sticker_cat: None,
            tint: Rgba::hex(0xFF6A1A),
            dragging: None,
            sources: Default::default(),
            ai: Default::default(),
            carte: Default::default(),
            langues: Default::default(),
        }
    }
}

/// Rail d'onglets (icône + libellé), indicateur orange qui glisse vers l'onglet actif.
pub fn rail(ui: &mut Ui, st: &mut SideState) {
    ui.add_space(8.0);
    let height = ui.available_height();
    if height >= 47.0 * TABS.len() as f32 + 20.0 {
        rail_items(ui, st);
    } else {
        // Deux colonnes sur les petits écrans, sans masquer les derniers outils.
        let rows = TABS.len().div_ceil(2);
        let step = ((height - 10.) / rows as f32).clamp(24., 48.);
        let (area, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), step * rows as f32 + 8.),
            Sense::hover(),
        );
        for (i, (tab, icon, label)) in TABS.into_iter().enumerate() {
            let col = area.width() * 0.5;
            let center = area.min
                + vec2(
                    (i % 2) as f32 * col + col * 0.5,
                    (i / 2) as f32 * step + step * 0.5 + if i >= 4 { 8. } else { 0. },
                );
            let r = Rect::from_center_size(center, vec2(col - 3., (step - 2.).min(34.)));
            let resp = ui
                .interact(r, ui.id().with(("compact-tool", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(label);
            let active = st.open && st.tab == tab;
            let color = if active {
                theme::ORANGE_DARK
            } else {
                theme::INK2
            };
            if active || resp.hovered() {
                ui.painter().rect_filled(
                    r,
                    8.,
                    if active {
                        theme::ORANGE_WASH
                    } else {
                        theme::HOVER
                    },
                );
            }
            ui.painter().text(
                center,
                Align2::CENTER_CENTER,
                icon,
                egui::FontId::proportional(18.),
                color,
            );
            if resp.clicked() {
                st.open = st.tab != tab || !st.open;
                st.tab = tab;
            }
        }
        ui.painter().hline(
            area.x_range().shrink(10.),
            area.top() + step * 2. + 4.,
            Stroke::new(1., theme::DIVIDER),
        );
    }
}

fn rail_items(ui: &mut Ui, st: &mut SideState) {
    ui.spacing_mut().item_spacing.y = 2.;
    let mut active_y = None;
    // Outils : sur un petit écran, les tuiles se tassent un peu.
    let tile_h = ((ui.available_height() - 20.0) / TABS.len() as f32 - 2.).clamp(44.0, 52.0);
    for (i, (tab, icon, label)) in TABS.into_iter().enumerate() {
        // Les outils de contenu (IA, Sources) forment un groupe à part.
        if i == 4 {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
            ui.painter().hline(
                r.x_range().shrink(18.0),
                r.center().y,
                Stroke::new(1.0, theme::DIVIDER),
            );
        }
        let (rect, resp) =
            ui.allocate_exact_size(vec2(ui.available_width(), tile_h), Sense::click());
        let active = st.tab == tab && st.open;
        let hovered = resp.hovered();
        let s = motion::press(ui.ctx(), resp.id, resp.is_pointer_button_down_on());
        let mut shapes = Vec::new();
        let tile = Rect::from_center_size(rect.center() - vec2(0.0, 7.0), vec2(36.0, 28.0));
        if active {
            shapes.push(egui::Shape::rect_filled(
                tile,
                theme::R_SM as f32,
                theme::ORANGE_WASH,
            ));
            active_y = Some(tile.center().y);
        } else if hovered {
            shapes.push(egui::Shape::rect_filled(
                tile,
                theme::R_SM as f32,
                theme::HOVER,
            ));
        }
        let color = if active {
            theme::ORANGE_DARK
        } else if hovered {
            theme::INK
        } else {
            theme::INK2
        };
        let ig =
            ui.painter()
                .layout_no_wrap(icon.to_string(), egui::FontId::proportional(18.0), color);
        shapes.push(egui::Shape::galley(
            tile.center() - ig.size() * 0.5,
            ig,
            color,
        ));
        let lg = ui.painter().layout_no_wrap(
            label.to_string(),
            theme::semibold(10.0),
            if active {
                theme::ORANGE_DARK
            } else {
                theme::MUTED
            },
        );
        shapes.push(egui::Shape::galley(
            pos2(rect.center().x - lg.size().x * 0.5, tile.bottom() + 3.0),
            lg,
            color,
        ));
        widgets::add_scaled(ui, rect.center(), s, shapes);
        if resp.clicked() {
            if st.tab == tab {
                st.open = !st.open;
            } else {
                st.tab = tab;
                st.open = true;
            }
        }
    }
    if let Some(y) = active_y {
        // L'indicateur glisse d'un onglet à l'autre (ease-in-out : il se déplace à l'écran).
        let y = motion::animate(
            ui.ctx(),
            Id::new("rail-indicator"),
            y,
            0.18,
            motion::ease_in_out,
        );
        let left = ui.max_rect().left();
        ui.painter().rect_filled(
            Rect::from_center_size(pos2(left + 1.5, y), vec2(3.0, 20.0)),
            1.5,
            theme::ORANGE,
        );
    }
}

pub fn panel(
    ui: &mut Ui,
    st: &mut SideState,
    ed: &mut Editor,
    art: &mut ArtCache,
    actions: &mut Vec<Action>,
) {
    let now = ui.input(|i| i.time);
    let title = TABS
        .iter()
        .find(|t| t.0 == st.tab)
        .map(|t| t.2)
        .unwrap_or("");
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.set_min_height(widgets::H);
        if let Some((_, icon, _)) = TABS.iter().find(|t| t.0 == st.tab) {
            ui.label(
                egui::RichText::new(*icon)
                    .size(19.)
                    .color(theme::ORANGE_DARK),
            );
        }
        ui.label(
            egui::RichText::new(title)
                .font(theme::semibold(14.0))
                .color(theme::INK),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_btn(ui, ph::CARET_DOUBLE_LEFT, "Replier le panneau", false).clicked() {
                st.open = false;
            }
        });
    });
    ui.add_space(8.0);
    if st.tab == Tab::Templates {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(ph::MAGNIFYING_GLASS)
                    .size(16.)
                    .color(theme::MUTED),
            );
            let w = ui.available_width() - 42.;
            ui.add(
                egui::TextEdit::singleline(&mut st.template_query)
                    .hint_text("Matière, titre, niveau…")
                    .desired_width(w),
            );
            if !st.template_query.is_empty()
                && widgets::icon_btn(ui, ph::X, "Effacer", false).clicked()
            {
                st.template_query.clear();
            }
        });
        ui.add_space(6.);
    }
    egui::ScrollArea::vertical()
        .id_salt((
            title,
            if st.tab == Tab::Templates {
                st.template_query.as_str()
            } else {
                ""
            },
            if st.tab == Tab::Shapes {
                st.shapes.scroll_id(ed)
            } else {
                0
            },
        ))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 6.0);
            match st.tab {
                Tab::Composer => super::composer::panel(ui, &mut st.composer, ed, art, now),
                Tab::Templates => templates(ui, art, actions, &st.template_query),
                Tab::Text => text_tab(ui, st, ed, art, now),
                Tab::Shapes => shapes_tab(ui, st, ed, now),
                Tab::Stickers => stickers_tab(ui, st, ed, art, now),
                Tab::Workyt => workyt_tab(ui, st, ed, art, now),
                Tab::Images => images_tab(ui, ed, art, actions),
                Tab::Page => page_tab(ui, ed, now),
                Tab::Layers => layers_tab(ui, ed, art, now),
                Tab::Sources => {
                    let mut to_ai = None;
                    super::sources::panel(ui, &mut st.sources, ed, &mut to_ai);
                    if let Some(clip) = to_ai {
                        st.ai.receive(clip);
                        st.tab = Tab::Ai;
                    }
                }
                Tab::Ai => super::ai::panel(ui, &mut st.ai, ed, art, actions),
                Tab::Formulas => formulas_tab(ui, st, ed, art, actions, now),
                Tab::Maps => super::carte::panel(ui, &mut st.carte, ed, art, now),
                Tab::Circuits => super::circuit::panel(ui, ed, art, now),
                Tab::Sciences => super::sciences::panel(ui, ed, art, now),
                Tab::Code => super::code::panel(ui, ed, now),
                Tab::Frises => super::frise::panel(ui, ed, art, now),
                Tab::Langues => super::langues::panel(ui, &mut st.langues, ed, now),
            }
            ui.add_space(24.0);
        });
}

/// Clic : ajoute au centre. Glisser : pose à l'endroit du lâcher.
fn place(
    resp: &egui::Response,
    st: &mut SideState,
    ed: &mut Editor,
    make: impl FnOnce() -> Element,
    now: f64,
) {
    if resp.drag_started() {
        st.dragging = Some(make());
    } else if resp.clicked() {
        ed.add(make(), now);
    }
}

fn templates(ui: &mut Ui, art: &mut ArtCache, actions: &mut Vec<Action>, query: &str) {
    let results: Vec<_> = TEMPLATES
        .iter()
        .enumerate()
        .filter(|(_, t)| super::home::matches(query, &[t.title, t.blurb, t.level]))
        .collect();
    if results.is_empty() {
        ui.label("Aucun modèle trouvé. Essaie une matière ou un niveau.");
        return;
    }
    ui.label(
        egui::RichText::new(format!(
            "{} modèle{}",
            results.len(),
            if results.len() > 1 { "s" } else { "" }
        ))
        .size(12.)
        .color(theme::MUTED),
    );
    ui.add_space(5.);
    let w = ui.available_width();
    let col = (w - 10.0) * 0.5;
    egui::Grid::new("tpl-grid")
        .spacing(vec2(10.0, 12.0))
        .show(ui, |ui| {
            for (index, (i, t)) in results.into_iter().enumerate() {
                ui.vertical(|ui| {
                    ui.set_width(col);
                    let doc = &super::home::template_docs()[i];
                    let h = col * doc.height / doc.width;
                    let resp =
                        widgets::tile(ui, vec2(col, h.min(col * 1.45)), ("tpl", i), |p, r| {
                            if p.clip_rect().intersects(r) {
                                paint_thumb(p, art, doc, r.shrink(6.0));
                            }
                        });
                    ui.label(egui::RichText::new(t.title).font(theme::semibold(12.0)));
                    ui.label(egui::RichText::new(t.level).color(theme::INK2).size(11.0));
                    if resp.clicked() {
                        actions.push(Action::OpenTemplate(i));
                    }
                });
                if index % 2 == 1 {
                    ui.end_row();
                }
            }
        });
}

/// Miniature d'une première page, dessinée avec le vrai moteur de rendu.
pub fn paint_thumb(p: &egui::Painter, art: &mut ArtCache, doc: &Document, r: Rect) {
    paint_page(p, art, doc, 0, r);
}

pub fn paint_page(p: &egui::Painter, art: &mut ArtCache, doc: &Document, index: usize, r: Rect) {
    if !r.is_positive() {
        return;
    }
    let z = (r.width() / doc.width).min(r.height() / doc.height);
    let size = vec2(doc.width, doc.height) * z;
    let origin = pos2(r.center().x - size.x * 0.5, r.center().y - size.y * 0.5);
    let clip = Rect::from_min_size(origin, size);
    let pc = p.with_clip_rect(clip.intersect(p.clip_rect()));
    render::page(
        &pc,
        art,
        doc,
        &doc.pages[index],
        View { origin, zoom: z },
        &render::Opts::default(),
    );
    p.rect_stroke(
        clip,
        2.0,
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Outside,
    );
}

fn text_tab(ui: &mut Ui, st: &mut SideState, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    for (i, p) in presets::TEXTS.iter().enumerate() {
        let e = (p.build)();
        let Kind::Text(t) = &e.kind else { continue };
        let size = match i {
            0 => 20.0,
            1 => 15.0,
            _ => 13.5,
        };
        let font = egui::FontId::new(size, crate::fonts::family(&t.font, t.bold));
        let resp = widgets::tile(
            ui,
            vec2(ui.available_width(), size + 22.0),
            ("txt", i),
            |pa, r| {
                let lw = pa
                    .text(
                        pos2(r.left() + 12.0, r.center().y),
                        Align2::LEFT_CENTER,
                        p.label,
                        font.clone(),
                        theme::INK,
                    )
                    .width();
                // L'indication ne s'affiche que si elle a la place : jamais de chevauchement.
                let hint = pa.layout_no_wrap(p.hint.to_string(), theme::body(10.5), theme::MUTED);
                if lw + hint.size().x + 40.0 < r.width() {
                    pa.galley(
                        pos2(
                            r.right() - 12.0 - hint.size().x,
                            r.center().y - hint.size().y * 0.5,
                        ),
                        hint,
                        theme::MUTED,
                    );
                }
            },
        );
        place(&resp, st, ed, p.build, now);
        ui.add_space(4.0);
    }
    section(ui, "Style des encadrés");
    widgets::toggle(ui, &mut st.card_palette, "Utiliser ma palette");
    if st.card_palette {
        super::colors::style_controls(ui, "cards", &mut st.composer.palette, false);
    }
    let palette = st.composer.palette;
    let demo = &presets::BOXES[5];
    let custom = st.card_palette;
    let colors = |b: &presets::BoxPreset| {
        if custom {
            (palette.accent, palette.wash)
        } else {
            (b.accent, b.fill)
        }
    };
    let (accent, wash) = colors(demo);
    let width = (ui.available_width() - 12.) / 3.;
    egui::Grid::new("card-design")
        .spacing(vec2(6., 6.))
        .show(ui, |ui| {
            for (i, (style, name)) in presets::CardStyle::ALL.iter().copied().enumerate() {
                let resp = widgets::tile(ui, vec2(width, 63.), ("card-design", i), |p, r| {
                    let mut t = TextProps::new("", "Montserrat", 12., accent);
                    style.apply(&mut t, accent, wash);
                    let card = Rect::from_min_max(r.min + vec2(6., 6.), r.max - vec2(6., 22.));
                    let radius = t.radius * 0.36;
                    if let Some(bg) = t.fill {
                        p.rect_filled(card, radius, bg.to_egui());
                    }
                    if let Some(c) = t.stroke {
                        p.rect_stroke(
                            card,
                            radius,
                            Stroke::new(1., c.to_egui()),
                            StrokeKind::Inside,
                        );
                    }
                    if let Some(c) = t.accent {
                        p.rect_filled(
                            Rect::from_min_size(
                                card.min + vec2(0., 1.),
                                vec2(3., card.height() - 2.),
                            ),
                            2.,
                            c.to_egui(),
                        );
                    }
                    let ink = t.color.to_egui();
                    p.text(
                        card.min + vec2(7., 4.),
                        Align2::LEFT_TOP,
                        "ASTUCE",
                        theme::semibold(8.),
                        t.accent.or(t.stroke).unwrap_or(t.color).to_egui(),
                    );
                    for (dy, frac) in [(18., 0.75), (24., 0.55)] {
                        p.line_segment(
                            [
                                card.min + vec2(7., dy),
                                card.min + vec2(card.width() * frac, dy),
                            ],
                            Stroke::new(1.4, ink.gamma_multiply(0.75)),
                        );
                    }
                    p.text(
                        r.center_bottom() - vec2(0., 11.),
                        Align2::CENTER_CENTER,
                        name,
                        theme::semibold(10.5),
                        theme::INK,
                    );
                    if st.card_style == style {
                        p.rect_stroke(r, 9., Stroke::new(1.6, theme::ORANGE), StrokeKind::Inside);
                    }
                });
                if resp.clicked() {
                    st.card_style = style;
                }
                if i % 3 == 2 {
                    ui.end_row();
                }
            }
        });
    let style = st.card_style;
    if !ed.sel.is_empty()
        && ed
            .selected()
            .iter()
            .all(|e| !e.locked && e.table_row.is_none() && matches!(e.kind, Kind::Text(_)))
    {
        if widgets::secondary(ui, ph::PAINT_BRUSH, "Appliquer à la sélection", None).clicked() {
            ed.edit_selected(now, |e| {
                if let Kind::Text(t) = &mut e.kind {
                    let preset = presets::BOXES
                        .iter()
                        .find(|b| Some(b.label) == t.label.as_deref())
                        .unwrap_or(demo);
                    let (a, b) = colors(preset);
                    style.apply(t, a, b);
                    e.palette = st.card_palette.then_some(palette);
                }
            });
        }
    }
    section(ui, "Encadrés de cours");
    let col = (ui.available_width() - 8.0) * 0.5;
    egui::Grid::new("boxes")
        .spacing(vec2(8.0, 8.0))
        .show(ui, |ui| {
            for (i, b) in presets::BOXES.iter().enumerate() {
                let resp = widgets::tile(ui, vec2(col, 40.0), ("box", i), |p, r| {
                    // Pastille de couleur + filet d'accent : on reconnaît l'encadré sans le crier.
                    let chip = Rect::from_min_size(
                        pos2(r.left() + 8.0, r.center().y - 12.0),
                        vec2(24.0, 24.0),
                    );
                    p.rect_filled(chip, 6.0, b.fill.to_egui());
                    p.rect_filled(
                        Rect::from_min_size(chip.min, vec2(3.0, chip.height())),
                        egui::CornerRadius {
                            nw: 6,
                            sw: 6,
                            ne: 0,
                            se: 0,
                        },
                        b.accent.to_egui(),
                    );
                    if let Some(tex) =
                        art.art(p.ctx(), ArtSource::Workyt, b.icon, Some(b.accent), 40.0)
                    {
                        p.image(
                            tex.id(),
                            Rect::from_center_size(
                                chip.center() + vec2(1.5, 0.0),
                                vec2(14.0, 14.0),
                            ),
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    p.text(
                        pos2(chip.right() + 8.0, r.center().y),
                        Align2::LEFT_CENTER,
                        b.label,
                        theme::semibold(12.0),
                        theme::INK,
                    );
                });
                place(
                    &resp,
                    st,
                    ed,
                    || {
                        let mut e = presets::boxed(b);
                        if let Kind::Text(t) = &mut e.kind {
                            let (a, b) = colors(b);
                            style.apply(t, a, b);
                            if custom {
                                e.palette = Some(palette);
                            }
                        }
                        e
                    },
                    now,
                );
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    section(ui, "Mise en forme rapide");
    let tips = [
        ("**mot**", "gras", "Ctrl+B"),
        ("==mot==", "surligné", "Ctrl+H"),
        ("__mot__", "souligné", "Ctrl+U"),
        ("!!mot!!", "en orange", "Ctrl+K"),
        ("~~mot~~", "barré", ""),
        ("- texte", "puce", ""),
    ];
    egui::Grid::new("markup")
        .spacing(vec2(10.0, 4.0))
        .show(ui, |ui| {
            for (code, what, key) in tips {
                ui.label(
                    egui::RichText::new(code)
                        .monospace()
                        .color(theme::ORANGE_DARK),
                );
                ui.label(egui::RichText::new(what).size(12.0));
                ui.label(egui::RichText::new(key).size(11.0).color(theme::MUTED));
                ui.end_row();
            }
        });
}

/// Formules : on cherche une brique ou une formule toute faite, on la pose ou on la compose.
fn formulas_tab(
    ui: &mut Ui,
    st: &mut SideState,
    ed: &mut Editor,
    art: &mut ArtCache,
    actions: &mut Vec<Action>,
    now: f64,
) {
    use crate::math::{layout, palette};
    let current = ed
        .first_selected()
        .filter(|e| !e.locked && matches!(e.kind, Kind::Geometry(_)) && ed.sel.len() == 1);
    if widgets::primary(
        ui,
        ph::CHART_LINE,
        if current.is_some() {
            "Modifier la construction"
        } else {
            "Géométrie dynamique"
        },
    )
    .clicked()
    {
        st.studio = Some(super::construction::Studio::graph(current));
    }
    ui.add_space(4.);
    if widgets::secondary(ui, ph::PLUS, "Nouvelle formule", None).clicked() {
        actions.push(Action::Formula(String::new()));
    }
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Maths, physique, chimie. Tu connais LaTeX ? Colle ton code dans l'éditeur.",
        )
        .color(theme::MUTED)
        .size(11.5),
    );
    ui.add_space(8.0);
    egui::CollapsingHeader::new("Repères et trigonométrie")
        .default_open(!ed.flow_mode())
        .show(ui, |ui| {
            super::diagrams::panel(ui, ed, art, now, &mut st.composer);
        });
    search_box(ui, st, "fraction, Pythagore, réaction…");
    let painter = ui.painter().clone();
    let mut tile_for = |ui: &mut Ui, st: &mut SideState, item: &'static palette::Item| {
        let blanks = super::math::has_blanks(item.latex);
        let b = layout::layout(&crate::math::parse(item.latex), 16.0, &painter, true);
        let h = (b.asc + b.desc + 14.0).max(38.0);
        let resp = widgets::tile(
            ui,
            vec2(ui.available_width(), h),
            ("formula", item.label),
            |p, r| {
                p.text(
                    pos2(r.left() + 12.0, r.center().y),
                    Align2::LEFT_CENTER,
                    item.label,
                    theme::body(11.5),
                    theme::INK2,
                );
                let k = ((r.width() * 0.55) / b.w.max(1.0)).min(1.0);
                let x = r.right() - 12.0 - b.w * k;
                let y = r.center().y + (b.asc - b.desc) * 0.5 * k;
                layout::paint(p, &b, pos2(x, y), k, theme::INK);
            },
        );
        let resp = resp.on_hover_text(if blanks {
            "Cliquer pour compléter dans l'éditeur"
        } else {
            "Cliquer ou glisser sur la page"
        });
        if blanks {
            if resp.clicked() || resp.drag_started() {
                actions.push(Action::Formula(item.latex.to_string()));
            }
        } else {
            let latex = item.latex;
            place(
                &resp,
                st,
                ed,
                || super::math::element_for(latex, &painter),
                now,
            );
        }
    };
    let q = st.search.clone();
    if !q.trim().is_empty() {
        let found = palette::search(&q);
        if found.is_empty() {
            ui.label(
                egui::RichText::new("Rien trouvé. Ouvre l'éditeur et tape ta formule directement.")
                    .color(theme::MUTED)
                    .size(12.0),
            );
        }
        for item in found {
            tile_for(ui, st, item);
        }
        return;
    }
    for c in palette::CATEGORIES {
        section(ui, c.label);
        for item in c.items {
            tile_for(ui, st, item);
        }
    }
}

fn shapes_tab(ui: &mut Ui, st: &mut SideState, ed: &mut Editor, now: f64) {
    let pen = ed.first_selected().filter(|e| {
        !e.locked
            && ed.sel.len() == 1
            && matches!(&e.kind,Kind::Shape(s) if s.shape==ShapeKind::Pen)
    });
    if widgets::primary(
        ui,
        ph::PEN_NIB,
        if pen.is_some() {
            "Modifier le tracé"
        } else {
            "Dessiner à la plume"
        },
    )
    .clicked()
    {
        st.studio = Some(super::construction::Studio::pen(pen));
    }
    if pen.is_some() && widgets::ghost(ui, ph::PLUS, "Nouveau tracé").clicked() {
        st.studio = Some(super::construction::Studio::pen(None));
    }
    ui.add_space(6.);
    if super::shapes::panel(ui, &mut st.shapes, ed, now) {
        return;
    }
    let col = (ui.available_width() - 16.0) / 3.0;
    egui::Grid::new("shapes")
        .spacing(vec2(8.0, 8.0))
        .show(ui, |ui| {
            for (i, k) in ShapeKind::ALL.iter().enumerate() {
                let e = presets::shape(*k);
                let Kind::Shape(sp) = &e.kind else { continue };
                let resp = widgets::tile(ui, vec2(col, 71.), ("shape", i), |p, r| {
                    let mut area = r.shrink2(vec2(11., 8.));
                    area.max.y -= 17.;
                    super::shapes::thumbnail(p, area, &e, sp);
                    let label = match k {
                        ShapeKind::Arrow => "Flèche",
                        ShapeKind::Parallelogram => "Parallélogr.",
                        _ => k.label(),
                    };
                    p.text(
                        r.center_bottom() - vec2(0., 13.),
                        Align2::CENTER_CENTER,
                        label,
                        theme::semibold(10.5),
                        theme::INK,
                    );
                });
                let resp = resp.on_hover_text(k.label());
                place(&resp, st, ed, || presets::shape(*k), now);
                if i % 3 == 2 {
                    ui.end_row();
                }
            }
        });
    section(ui, "Traits et flèches");
    let lines: [(&str, fn() -> Element); 4] = [
        ("Flèche", || presets::arrow(true)),
        ("Double flèche", presets::double_arrow),
        ("Trait", || presets::arrow(false)),
        ("Pointillés", presets::dashed_line),
    ];
    let col = (ui.available_width() - 8.0) * 0.5;
    egui::Grid::new("lines")
        .spacing(vec2(8.0, 8.0))
        .show(ui, |ui| {
            for (i, (label, make)) in lines.iter().enumerate() {
                let e = make();
                let resp = widgets::tile(ui, vec2(col, 56.0), ("line", i), |p, r| {
                    let a = pos2(r.left() + 16.0, r.center().y - 6.0);
                    let b = pos2(r.right() - 16.0, r.center().y - 6.0);
                    if let Kind::Line(l) = &e.kind {
                        let st = Stroke::new(2.5, l.color.to_egui());
                        if l.dashed {
                            p.extend(egui::Shape::dashed_line(&[a, b], st, 6.0, 4.0));
                        } else {
                            p.line_segment([a, b], st);
                        }
                        if l.arrow_end {
                            p.add(egui::Shape::convex_polygon(
                                geom::arrow_head(a, b, 2.5).to_vec(),
                                l.color.to_egui(),
                                Stroke::NONE,
                            ));
                        }
                        if l.arrow_start {
                            p.add(egui::Shape::convex_polygon(
                                geom::arrow_head(b, a, 2.5).to_vec(),
                                l.color.to_egui(),
                                Stroke::NONE,
                            ));
                        }
                    }
                    p.text(
                        pos2(r.center().x, r.bottom() - 12.0),
                        Align2::CENTER_CENTER,
                        *label,
                        theme::body(11.0),
                        theme::INK2,
                    );
                });
                place(&resp, st, ed, *make, now);
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
}

fn search_box(ui: &mut Ui, st: &mut SideState, hint: &str) {
    let frame = egui::Frame::new()
        .fill(theme::HOVER)
        .corner_radius(theme::R_SM)
        .inner_margin(egui::Margin::symmetric(10, 7));
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(ph::MAGNIFYING_GLASS).color(theme::MUTED));
            ui.add(
                egui::TextEdit::singleline(&mut st.search)
                    .hint_text(hint)
                    .frame(egui::Frame::NONE)
                    .desired_width(f32::INFINITY),
            );
        });
    });
    ui.add_space(6.0);
}

fn matches_search(q: &str, label: &str, id: &str) -> bool {
    if q.trim().is_empty() {
        return true;
    }
    let fold = |s: &str| -> String {
        s.to_lowercase()
            .chars()
            .map(|c| match c {
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'à' | 'â' | 'ä' => 'a',
                'î' | 'ï' => 'i',
                'ô' | 'ö' => 'o',
                'ù' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                c => c,
            })
            .collect()
    };
    let q = fold(q.trim());
    fold(label).contains(&q) || fold(id).contains(&q)
}

fn art_grid(
    ui: &mut Ui,
    st: &mut SideState,
    ed: &mut Editor,
    art: &mut ArtCache,
    source: ArtSource,
    items: Vec<&'static crate::assets_gen::Asset>,
    cols: usize,
    tint: Option<Rgba>,
    now: f64,
) {
    let gap = 6.0;
    let col = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
    egui::Grid::new(("art-grid", source as u8))
        .spacing(vec2(gap, gap))
        .show(ui, |ui| {
            for (i, a) in items.iter().enumerate() {
                let ppp = ui.ctx().pixels_per_point();
                let resp = widgets::tile(ui, vec2(col, col), (source as u8, a.id), |p, r| {
                    if let Some(tex) = art.art(p.ctx(), source, a.id, tint, col * ppp) {
                        let inner = r.shrink(col * 0.16);
                        let s = tex.size_vec2();
                        let k = (inner.width() / s.x).min(inner.height() / s.y);
                        let rr = Rect::from_center_size(inner.center(), s * k);
                        p.image(
                            tex.id(),
                            rr,
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                });
                let resp = resp.on_hover_text(a.label);
                place(&resp, st, ed, || presets::art(source, a.id, tint), now);
                if i % cols == cols - 1 {
                    ui.end_row();
                }
            }
        });
}

fn stickers_tab(ui: &mut Ui, st: &mut SideState, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    search_box(ui, st, "Chercher : chat, livre, fusée…");
    let cats = [
        "École",
        "Sciences",
        "Nature",
        "Animaux",
        "Nourriture",
        "Émotions",
        "Symboles",
        "Monde",
    ];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        if widgets::chip(ui, "Tous", st.sticker_cat.is_none()).clicked() {
            st.sticker_cat = None;
        }
        for c in cats {
            if widgets::chip(ui, c, st.sticker_cat == Some(c)).clicked() {
                st.sticker_cat = if st.sticker_cat == Some(c) {
                    None
                } else {
                    Some(c)
                };
            }
        }
    });
    ui.add_space(8.0);
    let q = st.search.clone();
    let items: Vec<_> = art::library(ArtSource::Sticker)
        .iter()
        .filter(|a| st.sticker_cat.is_none_or(|c| a.category == c))
        .filter(|a| matches_search(&q, a.label, a.id))
        .collect();
    if items.is_empty() {
        ui.label(egui::RichText::new("Aucun sticker ne correspond.").color(theme::INK2));
    }
    art_grid(ui, st, ed, art, ArtSource::Sticker, items, 4, None, now);
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Stickers Fluent Emoji © Microsoft, licence MIT : libres d'usage, même pour publier tes fiches.").size(10.5).color(theme::MUTED));
}

fn workyt_tab(ui: &mut Ui, st: &mut SideState, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    search_box(ui, st, "Chercher : maths, histoire, quiz…");
    let q = st.search.clone();
    section(ui, "Foxy, la mascotte");
    let foxy: Vec<_> = art::library(ArtSource::Foxy)
        .iter()
        .filter(|a| matches_search(&q, a.label, a.id))
        .collect();
    art_grid(ui, st, ed, art, ArtSource::Foxy, foxy, 3, None, now);
    section(ui, "Icônes Workyt");
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Couleur").size(12.0).color(theme::INK2));
        if let Some(Some(c)) = widgets::color_button(
            ui,
            Id::new("icon-tint"),
            Some(st.tint),
            "Couleur des icônes",
            false,
            None,
        ) {
            st.tint = c;
        }
    });
    ui.add_space(4.0);
    let icons: Vec<_> = art::library(ArtSource::Workyt)
        .iter()
        .filter(|a| matches_search(&q, a.label, a.id))
        .collect();
    let tint = Some(st.tint);
    art_grid(ui, st, ed, art, ArtSource::Workyt, icons, 5, tint, now);
}

fn images_tab(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, actions: &mut Vec<Action>) {
    if widgets::primary(ui, ph::UPLOAD_SIMPLE, "Importer une image").clicked() {
        actions.push(Action::ImportImage);
    }
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(
            "Tu peux aussi glisser une image sur la page, ou la coller avec Ctrl+V.",
        )
        .color(theme::INK2)
        .size(12.5),
    );
    if ed.doc.images.is_empty() {
        return;
    }
    section(ui, "Dans cette fiche");
    let col = (ui.available_width() - 8.0) * 0.5;
    let ids: Vec<String> = ed.doc.images.keys().cloned().collect();
    let now = ui.input(|i| i.time);
    egui::Grid::new("imgs")
        .spacing(vec2(8.0, 8.0))
        .show(ui, |ui| {
            for (i, id) in ids.iter().enumerate() {
                let tex = art.image(ui.ctx(), &ed.doc.images, id);
                let resp = widgets::tile(ui, vec2(col, col * 0.75), ("img", id), |p, r| {
                    if let Some(t) = &tex {
                        let s = t.size_vec2();
                        let inner = r.shrink(6.0);
                        let k = (inner.width() / s.x).min(inner.height() / s.y);
                        p.image(
                            t.id(),
                            Rect::from_center_size(inner.center(), s * k),
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                });
                if resp.clicked() {
                    if let Some(t) = &tex {
                        let s = t.size_vec2();
                        ed.add(presets::image(id, s.x, s.y), now);
                    }
                }
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
}

fn page_tab(ui: &mut Ui, ed: &mut Editor, now: f64) {
    let pi = ed.page;
    section(ui, &format!("Papier · page {}", pi + 1));
    let col = (ui.available_width() - 16.0) / 3.0;
    egui::Grid::new("papers")
        .spacing(vec2(8.0, 8.0))
        .show(ui, |ui| {
            for (i, paper) in Paper::ALL.iter().enumerate() {
                let current = ed.doc.pages[pi].paper == *paper;
                let bg = ed.doc.pages[pi].background;
                ui.vertical(|ui| {
                    let resp = widgets::tile(ui, vec2(col, 57.), ("paper", i), |p, r| {
                        let inner = r.shrink(8.0);
                        let doc = Document {
                            width: inner.width() / 0.25,
                            height: inner.height() / 0.25,
                            ..Document::new("", 1.0, 1.0)
                        };
                        let mut page = Page::new(bg, *paper);
                        page.elements.clear();
                        render::page(
                            &p.with_clip_rect(inner),
                            &mut ArtCache::default(),
                            &doc,
                            &page,
                            View {
                                origin: inner.min,
                                zoom: 0.25,
                            },
                            &render::Opts::default(),
                        );
                        if current {
                            p.rect_stroke(
                                r.shrink(2.0),
                                10.0,
                                Stroke::new(2.0, theme::ORANGE),
                                StrokeKind::Inside,
                            );
                        }
                    });
                    ui.label(
                        egui::RichText::new(if *paper == Paper::Grid {
                            "Carreaux"
                        } else {
                            paper.label()
                        })
                        .size(11.5),
                    );
                    if resp.clicked() {
                        ed.checkpoint();
                        ed.doc.pages[pi].paper = *paper;
                        ed.touched(now);
                    }
                });
                if i % 3 == 2 {
                    ui.end_row();
                }
            }
        });
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(ph::PAINT_BUCKET)
                .color(theme::ORANGE_DARK)
                .size(17.),
        );
        ui.label(egui::RichText::new("Couleur du fond").font(theme::semibold(13.)));
        if let Some(Some(c)) = widgets::color_button(
            ui,
            Id::new("page-bg"),
            Some(ed.doc.pages[pi].background),
            "Personnaliser la couleur du papier",
            false,
            None,
        ) {
            ed.checkpoint();
            ed.doc.pages[pi].background = c;
            ed.touched(now);
        }
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.;
        for c in theme::SWATCHES[2..4]
            .iter()
            .chain(&theme::SWATCHES[13..])
            .copied()
        {
            if super::colors::dot(ui, c, ed.doc.pages[pi].background == c, 25.)
                .on_hover_text(c.to_hex())
                .clicked()
            {
                ed.checkpoint();
                ed.doc.pages[pi].background = c;
                ed.touched(now);
            }
        }
    });
    if ed.doc.pages.len() > 1
        && widgets::ghost(ui, ph::PAINT_BRUSH, "Appliquer à toutes les pages").clicked()
    {
        let (paper, background) = (ed.doc.pages[pi].paper, ed.doc.pages[pi].background);
        ed.checkpoint();
        for page in &mut ed.doc.pages {
            page.paper = paper;
            page.background = background;
        }
        ed.touched(now);
    }
    section(ui, "Pages");
    ui.horizontal(|ui| {
        if widgets::ghost(ui, ph::FILE_PLUS, "Ajouter")
            .on_hover_text("Ajouter une page")
            .clicked()
        {
            if ed.flow_mode() {
                crate::docflow::insert_break(ed, ui.ctx(), now);
            } else {
                ed.add_page(now);
            }
        }
        if widgets::ghost(ui, ph::COPY, "Dupliquer").clicked() {
            ed.duplicate_page(pi, now);
        }
    });
    section(ui, "Format");
    let portrait = ed.doc.height >= ed.doc.width;
    ui.horizontal(|ui| {
        if widgets::chip(ui, "Portrait", portrait).clicked() && !portrait {
            ed.checkpoint();
            std::mem::swap(&mut ed.doc.width, &mut ed.doc.height);
            ed.fit_pending = true;
            ed.touched(now);
        }
        if widgets::chip(ui, "Paysage", !portrait).clicked() && portrait {
            ed.checkpoint();
            std::mem::swap(&mut ed.doc.width, &mut ed.doc.height);
            ed.fit_pending = true;
            ed.touched(now);
        }
    });
}

fn layers_tab(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    let pi = ed.page;
    ui.label(
        egui::RichText::new(format!(
            "Page {} : du premier plan à l'arrière-plan.",
            pi + 1
        ))
        .color(theme::INK2)
        .size(12.5),
    );
    ui.add_space(6.0);
    let ids: Vec<u64> = ed.doc.pages[pi]
        .elements
        .iter()
        .rev()
        .map(|e| e.id)
        .collect();
    if ids.is_empty() {
        ui.label(egui::RichText::new("Cette page est vide.").color(theme::MUTED));
    }
    if !ed.flow_mode() && !ids.is_empty() {
        ui.label(
            egui::RichText::new("Ctrl ou Maj + clic pour sélectionner plusieurs calques.")
                .size(12.)
                .color(theme::MUTED),
        );
        let grouped = ed.is_group();
        let enabled = ed.sel.len() > 1
            && ed.sel.iter().all(|id| ids.contains(id))
            && !ed.selected().iter().any(|e| e.locked);
        ui.add_enabled_ui(enabled, |ui| {
            let label = if grouped { "Dissocier" } else { "Grouper" };
            if widgets::secondary(ui, ph::STACK, &format!("{label} ({})", ed.sel.len()), None)
                .clicked()
            {
                ed.finish_editing(now);
                ed.set_group(!grouped, now);
            }
        });
    }
    let mut shown = std::collections::HashSet::new();
    let mut collapsed = std::collections::HashSet::new();
    for id in ids {
        let Some(e) = ed.doc.get(id).cloned() else {
            continue;
        };
        if let Some(group) = e.group {
            if shown.insert(group) {
                let members: Vec<_> = ed.doc.pages[pi]
                    .elements
                    .iter()
                    .filter(|e| e.group == Some(group))
                    .map(|e| e.id)
                    .collect();
                let key = Id::new(("layer-fold", group));
                let mut folded = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(true);
                ui.horizontal(|ui| {
                    if widgets::icon_btn(
                        ui,
                        if folded {
                            ph::CARET_RIGHT
                        } else {
                            ph::CARET_DOWN
                        },
                        "Afficher ou masquer les calques du groupe",
                        false,
                    )
                    .clicked()
                    {
                        folded = !folded;
                        ui.data_mut(|d| d.insert_temp(key, folded));
                    }
                    let selected = members.iter().all(|id| ed.sel.contains(id));
                    if widgets::chip(ui, &format!("Groupe · {} calques", members.len()), selected)
                        .clicked()
                    {
                        ed.finish_editing(now);
                        ed.sel = members;
                    }
                });
                if folded {
                    collapsed.insert(group);
                }
            }
            if collapsed.contains(&group) {
                continue;
            }
        }
        let selected = ed.sel.contains(&id);
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
        let p = ui.painter();
        if selected {
            p.rect_filled(rect, theme::R_SM as f32, theme::ORANGE_WASH);
        } else if resp.hovered() {
            p.rect_filled(rect, theme::R_SM as f32, theme::HOVER);
        }
        // Vignette
        let thumb = Rect::from_min_size(rect.min + vec2(6.0, 5.0), vec2(26.0, 26.0));
        p.rect_filled(thumb, 6.0, theme::HOVER);
        match &e.kind {
            Kind::Art(a) => {
                if let Some(t) = art.art(ui.ctx(), a.source, &a.id, a.tint, 64.0) {
                    p.image(
                        t.id(),
                        thumb.shrink(3.0),
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
            }
            _ => {
                let icon = match &e.kind {
                    Kind::Text(_) => ph::TEXT_T,
                    Kind::Shape(_) => ph::SHAPES,
                    Kind::Line(_) => ph::ARROW_RIGHT,
                    Kind::Image(_) => ph::IMAGE,
                    Kind::Math(_) => ph::FUNCTION,
                    Kind::Map(_) => ph::MAP_TRIFOLD,
                    Kind::Geometry(_) => ph::CHART_LINE,
                    Kind::Circuit(_) => ph::CIRCUITRY,
                    Kind::Code(_) => ph::CODE,
                    Kind::Frise(_) => ph::CALENDAR_DOTS,
                    Kind::Ink(_) => ph::PEN_NIB,
                    Kind::Art(_) => ph::SPARKLE,
                    Kind::Science(_) => ph::FLASK,
                };
                p.text(
                    thumb.center(),
                    Align2::CENTER_CENTER,
                    icon,
                    egui::FontId::proportional(15.0),
                    theme::INK2,
                );
            }
        }
        let name = match &e.kind {
            Kind::Text(t) => {
                let (shown, _) = crate::text::display_text(&t.text);
                let first = shown
                    .lines()
                    .next()
                    .unwrap_or("")
                    .chars()
                    .take(26)
                    .collect::<String>();
                if first.is_empty() {
                    e.kind_label().to_string()
                } else {
                    first
                }
            }
            Kind::Art(a) => art::find(a.source, &a.id)
                .map(|x| x.label.to_string())
                .unwrap_or_else(|| e.kind_label().into()),
            _ => e.kind_label().to_string(),
        };
        let clip = Rect::from_min_max(rect.min, rect.max - vec2(64., 0.));
        p.with_clip_rect(clip).text(
            pos2(thumb.right() + 10.0, rect.center().y),
            Align2::LEFT_CENTER,
            name,
            theme::body(12.5),
            theme::INK,
        );
        // Interrupteurs : cacher en révision, verrouiller.
        let mut x = rect.right() - 20.0;
        for (on, icon_on, icon_off, tip, which) in [
            (
                e.locked,
                ph::LOCK_SIMPLE,
                ph::LOCK_SIMPLE_OPEN,
                "Verrouiller",
                0u8,
            ),
            (
                e.quiz,
                ph::EYE_SLASH,
                ph::EYE,
                "Cacher en mode révision",
                1u8,
            ),
        ] {
            let r = Rect::from_center_size(pos2(x, rect.center().y), vec2(26.0, 26.0));
            x -= 28.0;
            let b = ui.interact(r, Id::new(("layer-toggle", id, which)), Sense::click());
            let col = if on {
                theme::ORANGE_DARK
            } else if b.hovered() {
                theme::INK
            } else {
                theme::MUTED
            };
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                if on { icon_on } else { icon_off },
                egui::FontId::proportional(15.0),
                col,
            );
            if b.on_hover_text(tip).clicked() {
                ed.checkpoint();
                if let Some(el) = ed.doc.get_mut(id) {
                    if which == 0 {
                        el.locked = !el.locked;
                    } else {
                        el.quiz = !el.quiz;
                    }
                }
                ed.touched(now);
            }
        }
        if resp.clicked() {
            ed.finish_editing(now);
            if ui.input(|i| i.modifiers.shift || i.modifiers.command) {
                if let Some(k) = ed.sel.iter().position(|s| *s == id) {
                    ed.sel.remove(k);
                } else {
                    ed.sel.push(id);
                }
            } else {
                ed.sel = vec![id];
            }
        }
    }
}
