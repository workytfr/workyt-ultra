//! Barre d'outils contextuelle (au-dessus de la page) et menu du clic droit.
//! Elle s'affiche sans animation : on sélectionne des éléments des centaines de fois.

use super::widgets;
use crate::editor::Editor;
use crate::fonts::{self, FontBook};
use crate::model::*;
use crate::theme;
use egui::{vec2, Id, RichText, Ui};
use egui_phosphor::regular as ph;

fn sep(ui: &mut Ui) {
    ui.add_space(2.0);
    let (r, _) = ui.allocate_exact_size(vec2(1.0, 22.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 0.0, theme::BORDER);
    ui.add_space(2.0);
}

pub fn toolbar(
    ui: &mut Ui,
    ed: &mut Editor,
    fontbook: &mut FontBook,
    side: &mut super::side::SideState,
) {
    let now = ui.input(|i| i.time);
    let Some(first) = ed.first_selected().cloned() else {
        return;
    };
    let all_text = ed
        .selected()
        .iter()
        .all(|e| matches!(e.kind, Kind::Text(_)));
    let all_shape = ed
        .selected()
        .iter()
        .all(|e| matches!(e.kind, Kind::Shape(_)));
    let all_line = ed
        .selected()
        .iter()
        .all(|e| matches!(e.kind, Kind::Line(_)));
    let all_art = ed.selected().iter().all(|e| matches!(e.kind, Kind::Art(_)));
    let all_math = ed
        .selected()
        .iter()
        .all(|e| matches!(e.kind, Kind::Math(_)));
    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
    let width = ui.available_width();
    let compact = width < 950.;
    let minimum = if ed.sel.len() > 1 { 740. } else { 600. };
    let specific = |ui: &mut Ui,
                    ed: &mut Editor,
                    side: &mut super::side::SideState,
                    fontbook: &mut FontBook| {
        if !ed.flow_mode() && ed.sel.len() > 1 {
            let grouped = ed.is_group();
            let label = if grouped { "Dissocier" } else { "Grouper" };
            let tip = if grouped {
                "Ctrl+Maj+G · Alt+clic pour choisir un seul élément"
            } else {
                "Ctrl+G"
            };
            if widgets::secondary(ui, ph::STACK, label, None)
                .on_hover_text(tip)
                .clicked()
            {
                ed.set_group(!grouped, now);
            }
            sep(ui);
        }
        if ed.is_group() {
            if !super::groups::controls(ui, ed, now) && !compact {
                ui.label(
                    RichText::new("Double-clic pour écrire · Alt+clic pour isoler un élément")
                        .size(11.5)
                        .color(theme::MUTED),
                );
            }
        } else if all_text {
            if let Kind::Text(t) = &first.kind {
                text_controls(ui, ed, fontbook, t, now);
            }
        } else if first.mask {
            ui.label("Cache de révision");
        } else if ed.sel.len() == 1 && matches!(first.kind, Kind::Geometry(_)) {
            if !first.locked
                && widgets::secondary(ui, ph::CHART_LINE, "Modifier la construction", None)
                    .clicked()
            {
                side.studio = Some(super::construction::Studio::graph(Some(&first)));
            }
        } else if all_shape {
            if ed.sel.len() == 1 {
                if widgets::secondary(ui, ph::SLIDERS_HORIZONTAL, "Personnaliser", None).clicked() {
                    side.tab = super::side::Tab::Shapes;
                    side.open = true;
                    side.shapes.library_for = None;
                }
            }
            if let Kind::Shape(s) = &first.kind {
                let can_edit = ed.selected().iter().all(|e| !e.mask && !e.locked);
                ui.add_enabled_ui(can_edit, |ui| shape_controls(ui, ed, s, now));
            }
        } else if all_line {
            if let Kind::Line(l) = &first.kind {
                line_controls(ui, ed, l, now);
            }
        } else if all_math {
            if let Kind::Math(m) = &first.kind {
                if ed.sel.len() == 1
                    && widgets::secondary(ui, ph::PENCIL_SIMPLE, "Modifier la formule", None)
                        .clicked()
                {
                    ed.math_request = Some(first.id);
                }
                if let Some(Some(c)) = widgets::color_button(
                    ui,
                    Id::new("tb-math-color"),
                    Some(m.color),
                    "Couleur de la formule",
                    false,
                    None,
                ) {
                    ed.edit_selected(now, |e| {
                        if let Kind::Math(m) = &mut e.kind {
                            m.color = c;
                        }
                    });
                }
                // Taille : on agrandit le cadre autour de son centre, la formule suit.
                for (icon, tip, k) in [
                    (ph::MINUS, "Plus petit", 1.0 / 1.12),
                    (ph::PLUS, "Plus grand", 1.12),
                ] {
                    if widgets::icon_btn(ui, icon, tip, false).clicked() {
                        ed.edit_selected(now, |e| {
                            let c = e.center();
                            e.w *= k;
                            e.h *= k;
                            e.x = c.x - e.w * 0.5;
                            e.y = c.y - e.h * 0.5;
                        });
                    }
                }
                sep(ui);
            }
        } else if matches!(first.kind, Kind::Image(_)) && !first.locked && ed.sel.len() == 1 {
            if widgets::secondary(ui, ph::CROP, "Recadrer et filtrer", None).clicked() {
                super::photo::open(ed, first.id);
            }
            sep(ui);
        } else if all_art {
            if let Kind::Art(a) = &first.kind {
                if a.source == ArtSource::Workyt {
                    if let Some(Some(c)) = widgets::color_button(
                        ui,
                        Id::new("tb-tint"),
                        a.tint,
                        "Couleur de l'icône",
                        false,
                        None,
                    ) {
                        ed.edit_selected(now, |e| {
                            if let Kind::Art(a) = &mut e.kind {
                                a.tint = Some(c);
                            }
                        });
                    }
                }
                if widgets::icon_btn(ui, ph::FLIP_HORIZONTAL, "Retourner", a.flip).clicked() {
                    ed.edit_selected(now, |e| {
                        if let Kind::Art(a) = &mut e.kind {
                            a.flip = !a.flip;
                        }
                    });
                }
                sep(ui);
            }
        }
    };
    ui.horizontal(|ui| {
        if width < minimum {
            let settings = if width >= 210. {
                widgets::secondary(ui, ph::SLIDERS_HORIZONTAL, "Mise en forme", None)
            } else {
                widgets::icon_btn(ui, ph::SLIDERS_HORIZONTAL, "Mise en forme", false)
            };
            egui::Popup::from_toggle_button_response(&settings)
                .id(Id::unique("tb-format"))
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    ui.set_width((ui.ctx().content_rect().width() - 50.).clamp(230., 560.));
                    ui.horizontal_wrapped(|ui| specific(ui, ed, side, fontbook));
                });
        } else {
            specific(ui, ed, side, fontbook);
        }
        let remaining = ui.available_width();
        if remaining < 350. {
            if remaining >= 123. {
                ui.add_space(remaining - 112.);
                duplicate_delete(ui, ed, now);
            } else if remaining > 37. {
                ui.add_space(remaining - 36.);
            }
            let resp = widgets::icon_btn(ui, ph::DOTS_THREE, "Plus d'options", false);
            egui::Popup::from_toggle_button_response(&resp)
                .id(Id::new("tb-more"))
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    ui.horizontal(|ui| common_controls(ui, ed, &first, now, remaining < 123.));
                });
        } else {
            ui.add_space(remaining - 348.);
            common_controls(ui, ed, &first, now, true);
        }
    });
}

pub fn text_controls(
    ui: &mut Ui,
    ed: &mut Editor,
    fontbook: &mut FontBook,
    t: &TextProps,
    now: f64,
) {
    // Police
    let (bundled, system) = fonts::all_names();
    let mut chosen: Option<String> = None;
    egui::ComboBox::from_id_salt("tb-font")
        .width(146.0)
        .truncate()
        .height(360.0)
        .selected_text(
            RichText::new(fonts::label(&t.font))
                .font(egui::FontId::new(13.0, fonts::family(&t.font, false))),
        )
        .show_ui(ui, |ui| {
            widgets::section(ui, "Workyt et école");
            for b in bundled {
                let r = ui.selectable_label(
                    t.font == b.name,
                    RichText::new(b.label)
                        .font(egui::FontId::new(16.0, fonts::family(b.name, false))),
                );
                if r.on_hover_text(b.hint).clicked() {
                    chosen = Some(b.name.to_string());
                }
            }
            if system.is_empty() {
                ui.label(
                    RichText::new("Polices du PC : chargement…")
                        .color(theme::MUTED)
                        .size(11.5),
                );
            } else {
                widgets::section(ui, "Polices du PC");
                for name in system {
                    // Aperçu dans la police elle-même seulement si elle est déjà chargée.
                    let font = if fonts::is_active(&name) {
                        fonts::family(&name, false)
                    } else {
                        egui::FontFamily::Proportional
                    };
                    if ui
                        .selectable_label(
                            t.font == name,
                            RichText::new(&name).font(egui::FontId::new(14.0, font)),
                        )
                        .clicked()
                    {
                        chosen = Some(name);
                    }
                }
            }
        });
    if let Some(name) = chosen {
        fontbook.ensure(ui.ctx(), &name);
        ed.edit_selected(now, |e| {
            if let Kind::Text(t) = &mut e.kind {
                t.font = name.clone();
            }
        });
    }
    // Taille
    let mut size = t.size;
    let stepper = ui
        .scope(|ui| {
            ui.spacing_mut().item_spacing.x = 0.;
            if widgets::icon_btn(ui, ph::MINUS, "Réduire le texte", false).clicked() {
                size = (size - 1.0).max(4.0);
            }
            ui.add(
                egui::DragValue::new(&mut size)
                    .range(4.0..=400.0)
                    .clamp_existing_to_range(false)
                    .speed(0.3)
                    .max_decimals(0)
                    .suffix(" px"),
            )
            .on_hover_text("Taille du texte · clique pour saisir ou glisse pour ajuster");
            if widgets::icon_btn(ui, ph::PLUS, "Agrandir le texte", false).clicked() {
                size = (size + 1.0).min(400.);
            }
        })
        .response
        .rect;
    ui.painter().rect_stroke(
        egui::Rect::from_center_size(stepper.center(), vec2(stepper.width(), widgets::H)),
        theme::R_SM,
        egui::Stroke::new(1., theme::BORDER),
        egui::StrokeKind::Inside,
    );
    if (size - t.size).abs() > 0.01 {
        ed.edit_selected(now, |e| {
            if let Kind::Text(t) = &mut e.kind {
                t.size = size;
            }
        });
    }
    sep(ui);
    // Couleur du texte
    if let Some(Some(c)) = widgets::color_button(
        ui,
        Id::new("tb-color"),
        Some(t.color),
        "Couleur du texte",
        false,
        Some(ph::TEXT_A_UNDERLINE),
    ) {
        ed.edit_selected(now, |e| {
            if let Kind::Text(t) = &mut e.kind {
                t.color = c;
            }
        });
    }
    // Gras / italique : sur la sélection pendant la saisie, sinon sur tout le bloc.
    let editing = ed.editing.is_some();
    if widgets::icon_btn(
        ui,
        ph::TEXT_B,
        if editing { "Gras (Ctrl+B)" } else { "Gras" },
        t.bold && !editing,
    )
    .clicked()
    {
        if editing {
            ed.wrap_selection(ui.ctx(), "**", now);
        } else {
            ed.edit_selected(now, |e| {
                if let Kind::Text(t) = &mut e.kind {
                    t.bold = !t.bold;
                }
            });
        }
    }
    if widgets::icon_btn(ui, ph::TEXT_ITALIC, "Italique", t.italic).clicked() {
        ed.edit_selected(now, |e| {
            if let Kind::Text(t) = &mut e.kind {
                t.italic = !t.italic;
            }
        });
    }
    if editing {
        if widgets::icon_btn(ui, ph::TEXT_UNDERLINE, "Souligner (Ctrl+U)", false).clicked() {
            ed.wrap_selection(ui.ctx(), "__", now);
        }
        if widgets::icon_btn(ui, ph::HIGHLIGHTER, "Surligner (Ctrl+H)", false).clicked() {
            ed.wrap_selection(ui.ctx(), "==", now);
        }
    } else if let Some(Some(c)) = widgets::color_button(
        ui,
        Id::new("tb-mark"),
        Some(t.mark),
        "Couleur du surligneur",
        false,
        Some(ph::HIGHLIGHTER),
    ) {
        ed.edit_selected(now, |e| {
            if let Kind::Text(t) = &mut e.kind {
                t.mark = c;
            }
        });
    }
    sep(ui);
    let options = [
        (Align::Left, ph::TEXT_ALIGN_LEFT, "À gauche"),
        (Align::Center, ph::TEXT_ALIGN_CENTER, "Centrer"),
        (Align::Right, ph::TEXT_ALIGN_RIGHT, "À droite"),
        (Align::Justify, ph::TEXT_ALIGN_JUSTIFY, "Justifier"),
    ];
    let icon = options
        .iter()
        .find(|(align, _, _)| *align == t.align)
        .unwrap()
        .1;
    let align = widgets::icon_btn(ui, icon, "Alignement du texte", false);
    egui::Popup::menu(&align)
        .id(Id::unique("text-alignment"))
        .show(|ui| {
            for (value, icon, name) in options {
                if ui
                    .selectable_label(t.align == value, format!("{icon}   {name}"))
                    .clicked()
                    && t.align != value
                {
                    ed.edit_selected(now, |e| {
                        if let Kind::Text(t) = &mut e.kind {
                            t.align = value;
                        }
                    });
                }
            }
        });
    // Encadré : fond, liseré, barre d'accent, pastille.
    let resp = widgets::icon_btn(
        ui,
        ph::SQUARE_HALF,
        "Encadré et espacement",
        t.fill.is_some() || t.accent.is_some(),
    );
    egui::Popup::from_toggle_button_response(&resp)
        .id(Id::new("tb-box"))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(300.0);
            let (picking, change) = super::colors::box_fields(ui, t.fill, t.accent, resp.clicked());
            if let Some((fill, c)) = change {
                ed.edit_selected(now, |e| {
                    if let Kind::Text(t) = &mut e.kind {
                        if fill {
                            t.fill = c;
                            if c.is_some() && t.padding < 8.0 * t.decor_scale {
                                t.padding = 14.0 * t.decor_scale;
                                t.radius = t.radius.max(12.0 * t.decor_scale);
                            }
                        } else {
                            t.accent = c;
                        }
                    }
                });
            }
            if picking {
                return;
            }
            widgets::section(ui, "Pastille");
            let mut label = t.label.clone().unwrap_or_default();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut label)
                        .hint_text("ex. Définition")
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                ed.edit_selected(now, |e| {
                    if let Kind::Text(t) = &mut e.kind {
                        t.label = (!label.is_empty()).then(|| label.clone());
                    }
                });
            }
            widgets::section(ui, "Espacement");
            let (mut lh, mut ls, mut pad, mut rad) =
                (t.line_height, t.letter_spacing, t.padding, t.radius);
            let mut changed = false;
            egui::Grid::new("spacing").num_columns(2).show(ui, |ui| {
                ui.label("Interligne");
                changed |= ui
                    .add(egui::Slider::new(&mut lh, 0.9..=2.4).max_decimals(2))
                    .changed();
                ui.end_row();
                ui.label("Lettres");
                changed |= ui
                    .add(egui::Slider::new(&mut ls, -2.0..=12.0).max_decimals(1))
                    .changed();
                ui.end_row();
                ui.label("Marge");
                changed |= ui
                    .add(egui::Slider::new(&mut pad, 0.0..=48.0).max_decimals(0))
                    .changed();
                ui.end_row();
                ui.label("Arrondi");
                changed |= ui
                    .add(egui::Slider::new(&mut rad, 0.0..=40.0).max_decimals(0))
                    .changed();
                ui.end_row();
            });
            if changed {
                ed.edit_selected(now, |e| {
                    if let Kind::Text(t) = &mut e.kind {
                        t.line_height = lh;
                        t.letter_spacing = ls;
                        t.padding = pad;
                        t.radius = rad;
                    }
                });
            }
        });
}

// Une seule entrée d'historique par glissement, même si la première trame
// n'a pas encore modifié la valeur arrondie du champ.
fn drag_edit(
    response: egui::Response,
    ed: &mut Editor,
    now: f64,
    mut change: impl FnMut(&mut Element),
) {
    let key = response.id.with("undo-drag");
    let continuing = response.ctx.data_mut(|d| {
        if !response.dragged() || response.drag_started() {
            d.remove::<bool>(key);
        }
        let active = d.get_temp::<bool>(key).unwrap_or(false);
        if response.changed() && response.dragged() {
            d.insert_temp(key, true);
        }
        active
    });
    if !response.changed() {
        return;
    }
    if !continuing {
        ed.edit_selected(now, change);
    } else {
        for &id in &ed.sel {
            if let Some(e) = ed.doc.get_mut(id) {
                change(e);
            }
        }
        ed.touched(now);
    }
}

fn shape_controls(ui: &mut Ui, ed: &mut Editor, s: &ShapeProps, now: f64) {
    if let Some(c) = widgets::color_button(
        ui,
        Id::new("tb-fill"),
        s.fill,
        "Remplissage",
        true,
        Some(ph::PAINT_BUCKET),
    ) {
        ed.edit_selected(now, |e| {
            if let Kind::Shape(s) = &mut e.kind {
                s.fill = c;
            }
        });
    }
    if let Some(c) = widgets::color_button(
        ui,
        Id::new("tb-stroke"),
        s.stroke,
        "Contour",
        true,
        Some(ph::CIRCLE_DASHED),
    ) {
        ed.edit_selected(now, |e| {
            if let Kind::Shape(s) = &mut e.kind {
                s.stroke = c;
                if c.is_some() && s.stroke_width < 0.5 {
                    s.stroke_width = 2.0;
                }
            }
        });
    }
    if ui.available_width() < 290. {
        return;
    }
    let mut w = s.stroke_width;
    let width = ui.add(
        egui::DragValue::new(&mut w)
            .range(0.0..=40.0)
            .clamp_existing_to_range(false)
            .speed(0.1)
            .max_decimals(1)
            .prefix("trait "),
    );
    drag_edit(width, ed, now, |e| {
        if let Kind::Shape(s) = &mut e.kind {
            s.stroke_width = w;
            if w > 0. {
                s.stroke.get_or_insert(Rgba::hex(0x252039));
            }
        }
    });
    if widgets::icon_btn(ui, ph::LINE_SEGMENTS, "Pointillés", s.dashed).clicked() {
        ed.edit_selected(now, |e| {
            if let Kind::Shape(s) = &mut e.kind {
                s.dashed = !s.dashed;
                if s.dashed {
                    s.stroke.get_or_insert(Rgba::hex(0x252039));
                    if s.stroke_width <= 0. {
                        s.stroke_width = 2.;
                    }
                }
            }
        });
    }
    if s.shape == ShapeKind::Bubble || (s.shape == ShapeKind::Rect && s.options.corners.is_none()) {
        let mut r = s.radius;
        let radius = ui.add(
            egui::DragValue::new(&mut r)
                .range(0.0..=200.0)
                .clamp_existing_to_range(false)
                .speed(0.3)
                .max_decimals(0)
                .prefix("arrondi "),
        );
        drag_edit(radius, ed, now, |e| {
            if let Kind::Shape(s) = &mut e.kind {
                s.radius = r;
            }
        });
    }
    sep(ui);
}

fn line_controls(ui: &mut Ui, ed: &mut Editor, l: &LineProps, now: f64) {
    if let Some(Some(c)) = widgets::color_button(
        ui,
        Id::new("tb-line"),
        Some(l.color),
        "Couleur du trait",
        false,
        None,
    ) {
        ed.edit_selected(now, |e| {
            if let Kind::Line(l) = &mut e.kind {
                l.color = c;
            }
        });
    }
    let mut w = l.width;
    if ui
        .add(
            egui::DragValue::new(&mut w)
                .range(0.5..=40.0)
                .speed(0.1)
                .max_decimals(1)
                .prefix("épaisseur "),
        )
        .changed()
    {
        ed.edit_selected(now, |e| {
            if let Kind::Line(l) = &mut e.kind {
                l.width = w;
            }
        });
    }
    if widgets::icon_btn(ui, ph::ARROW_LEFT, "Pointe au début", l.arrow_start).clicked() {
        ed.edit_selected(now, |e| {
            if let Kind::Line(l) = &mut e.kind {
                l.arrow_start = !l.arrow_start;
            }
        });
    }
    if widgets::icon_btn(ui, ph::ARROW_RIGHT, "Pointe à la fin", l.arrow_end).clicked() {
        ed.edit_selected(now, |e| {
            if let Kind::Line(l) = &mut e.kind {
                l.arrow_end = !l.arrow_end;
            }
        });
    }
    if widgets::icon_btn(ui, ph::LINE_SEGMENTS, "Pointillés", l.dashed).clicked() {
        ed.edit_selected(now, |e| {
            if let Kind::Line(l) = &mut e.kind {
                l.dashed = !l.dashed;
            }
        });
    }
    sep(ui);
}

fn common_controls(ui: &mut Ui, ed: &mut Editor, first: &Element, now: f64, with_edit: bool) {
    // Mode révision : cet élément sera caché, à révéler d'un clic.
    if widgets::icon_btn(
        ui,
        if first.quiz { ph::EYE_SLASH } else { ph::EYE },
        "Cacher en mode révision",
        first.quiz,
    )
    .clicked()
    {
        let v = !first.quiz;
        ed.edit_selected(now, |e| e.quiz = v);
    }
    let resp = widgets::icon_btn(ui, ph::DROP_HALF, "Transparence", first.opacity < 1.0);
    egui::Popup::from_toggle_button_response(&resp)
        .id(Id::new("tb-opacity"))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            widgets::section(ui, "Opacité");
            let mut o = first.opacity * 100.0;
            let min = if matches!(first.kind, Kind::Shape(_)) {
                0.
            } else {
                5.
            };
            let opacity = ui.add(
                egui::Slider::new(&mut o, min..=100.0)
                    .clamping(egui::SliderClamping::Edits)
                    .suffix(" %")
                    .max_decimals(0),
            );
            drag_edit(opacity, ed, now, |e| {
                if !e.locked {
                    e.opacity = o / 100.;
                }
            });
        });
    let resp = widgets::icon_btn(ui, ph::STACK_SIMPLE, "Position", false);
    egui::Popup::from_toggle_button_response(&resp)
        .id(Id::new("tb-pos"))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(230.0);
            position_menu(ui, ed, now);
        });
    if widgets::icon_btn(
        ui,
        if first.locked {
            ph::LOCK_SIMPLE
        } else {
            ph::LOCK_SIMPLE_OPEN
        },
        if first.locked {
            "Déverrouiller"
        } else {
            "Verrouiller"
        },
        first.locked,
    )
    .clicked()
    {
        let v = !first.locked;
        ed.edit_selected(now, |e| e.locked = v);
    }
    sep(ui);
    if super::atelier::can_pick(ed)
        && widgets::icon_btn(
            ui,
            ph::EYEDROPPER,
            "Pipette · prélever une couleur dans la fenêtre",
            false,
        )
        .clicked()
    {
        super::atelier::pick(ed, ui.ctx(), now);
        if egui::Popup::is_any_open(ui.ctx()) {
            ui.close_kind(egui::UiKind::Popup);
        }
    }
    if widgets::icon_btn(ui, ph::PAINT_BRUSH, "Copier le style · Ctrl+Alt+C", false).clicked() {
        ed.copy_style();
    }
    ui.add_enabled_ui(ed.style_clip.is_some(), |ui| {
        if widgets::icon_btn(ui, ph::PAINT_ROLLER, "Coller le style · Ctrl+Alt+V", false).clicked()
        {
            ed.paste_style(now);
        }
    });
    if with_edit {
        duplicate_delete(ui, ed, now);
    }
}

fn duplicate_delete(ui: &mut Ui, ed: &mut Editor, now: f64) {
    if widgets::icon_btn(ui, ph::COPY, "Dupliquer (Ctrl+D)", false).clicked() {
        ed.duplicate_selected(now);
    }
    if widgets::icon_btn(ui, ph::TRASH, "Supprimer (Suppr)", false).clicked() {
        ed.delete_selected(now);
    }
}

fn position_menu(ui: &mut Ui, ed: &mut Editor, now: f64) {
    widgets::section(ui, "Plan");
    ui.horizontal(|ui| {
        if widgets::icon_btn(ui, ph::ARROW_LINE_UP, "Premier plan", false).clicked() {
            ed.reorder(2, now);
        }
        if widgets::icon_btn(ui, ph::ARROW_UP, "Avancer (Ctrl+])", false).clicked() {
            ed.reorder(1, now);
        }
        if widgets::icon_btn(ui, ph::ARROW_DOWN, "Reculer (Ctrl+[)", false).clicked() {
            ed.reorder(-1, now);
        }
        if widgets::icon_btn(ui, ph::ARROW_LINE_DOWN, "Arrière-plan", false).clicked() {
            ed.reorder(-2, now);
        }
    });
    widgets::section(
        ui,
        if ed.sel.len() > 1 {
            "Aligner entre eux"
        } else {
            "Aligner sur la page"
        },
    );
    ui.horizontal(|ui| {
        for (icon, how, tip) in [
            (ph::ALIGN_LEFT, "left", "À gauche"),
            (ph::ALIGN_CENTER_HORIZONTAL, "hcenter", "Au centre"),
            (ph::ALIGN_RIGHT, "right", "À droite"),
            (ph::ALIGN_TOP, "top", "En haut"),
            (ph::ALIGN_CENTER_VERTICAL, "vcenter", "Au milieu"),
            (ph::ALIGN_BOTTOM, "bottom", "En bas"),
        ] {
            if widgets::icon_btn(ui, icon, tip, false).clicked() {
                ed.align(how, now);
            }
        }
    });
    if ed.sel.len() >= 3 && !ed.flow_mode() {
        widgets::section(ui, "Répartir les espaces");
        ui.horizontal(|ui| {
            for (horizontal, label) in [(true, "Horizontal"), (false, "Vertical")] {
                if widgets::chip(ui, label, false).clicked() {
                    ed.distribute(horizontal, now);
                    ui.close();
                }
            }
        });
    }
}

/// Menu du clic droit sur un élément.
pub fn element_menu(ui: &mut Ui, ed: &mut Editor, now: f64) {
    let first = ed.first_selected().cloned();
    let item = |ui: &mut Ui, icon: &str, label: &str, key: &str| -> bool {
        ui.add(egui::Button::new(format!("{icon}  {label}")).shortcut_text(key))
            .clicked()
    };
    if !ed.flow_mode() && ed.sel.len() > 1 {
        let grouped = ed.is_group();
        let (label, key) = if grouped {
            ("Dissocier", "Ctrl+Maj+G")
        } else {
            ("Grouper", "Ctrl+G")
        };
        if item(ui, ph::STACK, label, key) {
            ed.set_group(!grouped, now);
            ui.close();
        }
    }
    if let Some(e) = first
        .as_ref()
        .filter(|e| matches!(e.kind, Kind::Image(_)) && !e.locked && ed.sel.len() == 1)
    {
        if item(ui, ph::CROP, "Recadrer et filtrer", "") {
            super::photo::open(ed, e.id);
            ui.close();
        }
    }
    if super::atelier::can_pick(ed) && item(ui, ph::EYEDROPPER, "Pipette", "") {
        super::atelier::pick(ed, ui.ctx(), now);
        ui.close();
    }
    if item(ui, ph::COPY_SIMPLE, "Copier", "Ctrl+C") {
        ed.copy();
        ui.close();
    }
    if ed.has_clipboard() && item(ui, ph::CLIPBOARD, "Coller", "Ctrl+V") {
        ed.paste(now);
        ui.close();
    }
    if item(ui, ph::COPY, "Dupliquer", "Ctrl+D") {
        ed.duplicate_selected(now);
        ui.close();
    }
    if item(ui, ph::TRASH, "Supprimer", "Suppr") {
        ed.delete_selected(now);
        ui.close();
    }
    ui.separator();
    if let Some(f) = &first {
        if item(
            ui,
            if f.quiz { ph::EYE } else { ph::EYE_SLASH },
            if f.quiz {
                "Ne plus cacher en révision"
            } else {
                "Cacher en mode révision"
            },
            "",
        ) {
            let v = !f.quiz;
            ed.edit_selected(now, |e| e.quiz = v);
            ui.close();
        }
        if item(
            ui,
            if f.locked {
                ph::LOCK_SIMPLE_OPEN
            } else {
                ph::LOCK_SIMPLE
            },
            if f.locked {
                "Déverrouiller"
            } else {
                "Verrouiller"
            },
            "",
        ) {
            let v = !f.locked;
            ed.edit_selected(now, |e| e.locked = v);
            ui.close();
        }
        if matches!(f.kind, Kind::Text(_))
            && item(ui, ph::PENCIL_SIMPLE, "Modifier le texte", "Entrée")
        {
            let id = f.id;
            ed.start_editing(id);
            ui.close();
        }
    }
    ui.separator();
    if item(ui, ph::PAINT_BRUSH, "Copier le style", "Ctrl+Alt+C") {
        ed.copy_style();
        ui.close();
    }
    if ed.style_clip.is_some() && item(ui, ph::PAINT_ROLLER, "Coller le style", "Ctrl+Alt+V") {
        ed.paste_style(now);
        ui.close();
    }
    ui.menu_button(format!("{}  Position", ph::STACK_SIMPLE), |ui| {
        ui.set_width(230.0);
        position_menu(ui, ed, now);
    });
}

#[cfg(test)]
mod toolbar_tests {
    use super::*;

    #[test]
    fn outils_accessibles_avec_un_ou_deux_panneaux() {
        let ctx = egui::Context::default();
        let mut fonts = FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut side = crate::ui::side::SideState::default();
        let mut ed = Editor::new(Document::new("Essai", 794., 1123.), None);
        for item in [
            crate::ui::presets::shape(ShapeKind::Rect),
            crate::ui::presets::arrow(true),
            crate::ui::presets::body_text(),
        ] {
            ed.add(item, 0.);
            let before = ed.doc.to_json();
            for width in [238., 450., 570., 600., 660., 880., 940., 1280.] {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(width, 44.),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        toolbar(ui, &mut ed, &mut fonts, &mut side);
                        assert!(
                            ui.min_rect().width() <= width + 1.,
                            "Largeur {width}, {:?}",
                            ui.min_rect()
                        );
                    });
                });
                out.textures_delta.clear();
                for c in out.shapes {
                    if let egui::Shape::Text(t) = c.shape {
                        let r = egui::Rect::from_min_size(t.pos, t.galley.size());
                        assert!(
                            c.clip_rect.expand(1.).contains_rect(r),
                            "{} {r:?}, largeur {width}",
                            t.galley.text()
                        );
                    }
                }
            }
            assert_eq!(before, ed.doc.to_json());
        }
    }
}
