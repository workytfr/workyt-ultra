//! Réglages d'une forme, indépendants du zoom et du format de papier.
use super::{
    presets,
    side::{SideState, Tab},
    widgets,
};
use crate::{
    editor::Editor,
    model::*,
    render::{self, View},
    theme,
};
use egui::{vec2, Id, Rect, RichText, Ui};
use egui_phosphor::regular as ph;

#[derive(Default)]
pub struct State {
    pub library_for: Option<u64>,
    tab: usize,
    drag: Option<(u64, Id)>,
}

impl State {
    pub fn scroll_id(&self, ed: &Editor) -> usize {
        if ed.sel.len() == 1
            && self.library_for != Some(ed.sel[0])
            && ed
                .first_selected()
                .is_some_and(|e| !e.mask && matches!(e.kind, Kind::Shape(_)))
        {
            self.tab + 1
        } else {
            0
        }
    }
}

pub fn thumbnail(p: &egui::Painter, area: Rect, e: &Element, s: &ShapeProps) {
    let mut el = e.clone();
    el.x = 0.;
    el.y = 0.;
    let b = el.bounds().expand(
        if s.stroke.is_some() {
            s.stroke_width * 0.5
        } else {
            0.
        } + s.options.shadow,
    );
    let zoom = (area.width() / b.width().max(1.)).min(area.height() / b.height().max(1.));
    let view = View {
        origin: area.center() - b.center().to_vec2() * zoom,
        zoom,
    };
    render::paint_shape(
        &p.with_clip_rect(area.intersect(p.clip_rect())),
        &el,
        view,
        s,
    );
}
fn label(ui: &mut Ui, name: &str) {
    ui.label(
        RichText::new(name)
            .font(theme::semibold(12.))
            .color(theme::INK),
    );
}
fn hint(ui: &mut Ui, name: &str) {
    ui.label(
        RichText::new(name)
            .font(theme::body(11.5))
            .color(theme::INK2),
    );
}
fn control(ui: &mut Ui, name: &str, slider: egui::Slider<'_>) {
    ui.horizontal(|ui| {
        ui.allocate_ui(vec2(90., 22.), |ui| {
            ui.set_min_width(90.);
            label(ui, name)
        });
        ui.spacing_mut().slider_width = (ui.available_width() - 78.).max(48.);
        let visuals = ui.visuals_mut();
        visuals.selection.bg_fill = theme::ORANGE;
        visuals.widgets.inactive.bg_fill = theme::BORDER;
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.5, theme::ORANGE);
        visuals.override_text_color = Some(theme::INK);
        visuals.widgets.inactive.weak_bg_fill = theme::PAPER2;
        ui.add(
            slider
                .clamping(egui::SliderClamping::Edits)
                .handle_shape(egui::style::HandleShape::Circle)
                .trailing_fill(true),
        );
    });
}
fn slider(ui: &mut Ui, name: &str, v: &mut f32, range: std::ops::RangeInclusive<f32>, unit: &str) {
    control(
        ui,
        name,
        egui::Slider::new(v, range).max_decimals(1).suffix(unit),
    );
}
fn integer(ui: &mut Ui, name: &str, v: &mut u8, range: std::ops::RangeInclusive<u8>, unit: &str) {
    control(ui, name, egui::Slider::new(v, range).suffix(unit));
}
fn color(ui: &mut Ui, key: &str, label_text: &str, c: &mut Option<Rgba>, optional: bool) {
    ui.horizontal(|ui| {
        if let Some(value) = widgets::color_button(
            ui,
            Id::unique(("shape", key)),
            *c,
            label_text,
            optional,
            None,
        ) {
            *c = value;
        }
        label(ui, label_text);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(c.map_or("Aucun".into(), |c| c.to_hex()))
                    .font(theme::mono(11.))
                    .color(theme::INK2),
            );
        });
    });
}

fn appearance(ui: &mut Ui, s: &mut ShapeProps, opacity: &mut f32) {
    let mut mode = if s.fill.is_none() {
        0
    } else if s.options.gradient.is_none() {
        1
    } else {
        2
    };
    let old = mode;
    ui.horizontal(|ui| {
        for (i, name) in ["Vide", "Uni", "Dégradé"].iter().enumerate() {
            if widgets::chip(ui, name, mode == i).clicked() {
                mode = i;
            }
        }
    });
    if old != mode {
        if mode == 0 {
            s.fill = None;
            if s.stroke.is_none() || s.stroke_width <= 0. {
                s.stroke = Some(Rgba::hex(0x282134));
                s.stroke_width = 2.;
            }
        } else {
            s.fill.get_or_insert(Rgba::hex(0xffb547));
        }
        s.options.gradient = (mode == 2).then_some(Rgba::hex(0xff5376));
    }
    if mode != 0 {
        color(
            ui,
            "fill",
            if mode == 2 { "Départ" } else { "Remplissage" },
            &mut s.fill,
            false,
        );
    }
    if mode == 2 {
        color(ui, "end", "Arrivée", &mut s.options.gradient, false);
        slider(ui, "Angle", &mut s.options.angle, 0.0..=360., "°");
    }
    let mut pct = *opacity * 100.;
    let before = pct;
    slider(ui, "Opacité", &mut pct, 0.0..=100., " %");
    if before != pct {
        *opacity = pct / 100.;
    }
    if mode != 0 {
        slider(ui, "Ombre", &mut s.options.shadow, 0.0..=50., " px");
    }
    widgets::section(ui, "Contour");
    let stroke_mode = if s.stroke.is_none() || s.stroke_width <= 0. {
        0
    } else if s.dashed {
        2
    } else {
        1
    };
    ui.horizontal(|ui| {
        for (i, name) in ["Aucun", "Plein", "Tirets"].iter().enumerate() {
            if widgets::chip(ui, name, i == stroke_mode).clicked() {
                if i == 0 {
                    s.stroke = None;
                } else {
                    s.stroke.get_or_insert(Rgba::hex(0x252039));
                    if s.stroke_width <= 0. {
                        s.stroke_width = 2.;
                    }
                }
                s.dashed = i == 2;
            }
        }
    });
    if s.stroke.is_some() && s.stroke_width > 0. {
        color(ui, "stroke", "Couleur du trait", &mut s.stroke, false);
        slider(ui, "Épaisseur", &mut s.stroke_width, 0.5..=40., " px");
        if s.dashed {
            let mut pattern = s.dash_pattern();
            let initial = pattern;
            slider(ui, "Tirets", &mut pattern[0], 1.0..=80., " px");
            slider(ui, "Espaces", &mut pattern[1], 1.0..=80., " px");
            if pattern != initial {
                s.options.dash = Some(pattern);
            }
            if s.options.dash.is_some()
                && widgets::chip(ui, "Longueur automatique", false).clicked()
            {
                s.options.dash = None;
            }
        }
    }
    if s.fill.is_none() && (s.stroke.is_none() || s.stroke_width <= 0.) || *opacity == 0. {
        hint(
            ui,
            "Cette forme est invisible. Ajoute un fond ou un contour et vérifie l’opacité.",
        );
    }
}

fn geometry(ui: &mut Ui, s: &mut ShapeProps, el: &Element) {
    use ShapeKind::*;
    let o = &mut s.options;
    match s.shape {
        Pen => hint(
            ui,
            "Utilise Modifier le tracé pour déplacer les points et les poignées.",
        ),
        Rect => {
            let max = (el.w.min(el.h) * 0.5).max(1.);
            let mut split = o.corners.is_some();
            if widgets::toggle(ui, &mut split, "Coins indépendants").changed() {
                if split {
                    o.corners = Some([s.radius; 4]);
                } else {
                    s.radius = o.corners.take().unwrap()[0];
                }
            }
            if let Some(r) = &mut o.corners {
                for (name, v) in ["Haut gauche", "Haut droit", "Bas droit", "Bas gauche"]
                    .iter()
                    .zip(r.iter_mut())
                {
                    slider(ui, name, v, 0.0..=max, " px");
                }
            } else {
                slider(ui, "Arrondi", &mut s.radius, 0.0..=max, " px");
            }
        }
        Triangle => integer(ui, "Sommet", &mut o.position, 0..=100, " %"),
        Diamond => integer(ui, "Hauteur", &mut o.position, 5..=95, " %"),
        Star => {
            integer(ui, "Branches", &mut o.points, 3..=24, "");
            integer(ui, "Rayon interne", &mut o.depth, 5..=90, " %");
        }
        Polygon => integer(ui, "Côtés", &mut o.points, 3..=24, ""),
        Arrow => {
            integer(ui, "Pointe", &mut o.depth, 5..=90, " %");
            integer(ui, "Corps", &mut o.thickness, 5..=95, " %");
        }
        Cross => integer(ui, "Épaisseur", &mut o.thickness, 5..=95, " %"),
        Cloud => {
            integer(ui, "Ondulations", &mut o.points, 3..=18, "");
            integer(ui, "Relief", &mut o.depth, 5..=90, " %");
        }
        Bubble => {
            integer(ui, "Position", &mut o.position, 0..=100, " %");
            integer(ui, "Pointe", &mut o.depth, 5..=90, " %");
            slider(
                ui,
                "Arrondi",
                &mut s.radius,
                0.0..=el.w.min(el.h) * 0.5,
                " px",
            );
        }
        Parallelogram | Trapezoid => integer(ui, "Inclinaison", &mut o.depth, 5..=90, " %"),
        Shield | Chevron | Ribbon => integer(ui, "Profondeur", &mut o.depth, 5..=90, " %"),
        Heart => integer(ui, "Creux", &mut o.depth, 5..=90, " %"),
        Ellipse => hint(
            ui,
            "Pour obtenir un cercle, choisis le rapport 1:1 dans Taille.",
        ),
        Capsule => hint(
            ui,
            "Les extrémités restent arrondies quelle que soit la taille.",
        ),
        Hexagon => hint(ui, "Choisis Polygone pour régler le nombre de côtés."),
    }
    widgets::section(ui, "Orientation");
    ui.horizontal_wrapped(|ui| {
        if widgets::chip(ui, "Miroir horizontal", o.flip_x).clicked() {
            o.flip_x = !o.flip_x;
        }
        if widgets::chip(ui, "Vertical", o.flip_y).clicked() {
            o.flip_y = !o.flip_y;
        }
    });
    ui.add_space(6.);
    if widgets::ghost(ui, ph::ARROW_COUNTER_CLOCKWISE, "Réinitialiser le tracé").clicked() {
        let Kind::Shape(default) = presets::shape(s.shape).kind else {
            unreachable!()
        };
        s.radius = default.radius;
        o.points = default.options.points;
        o.depth = default.options.depth;
        o.thickness = default.options.thickness;
        o.position = default.options.position;
        o.corners = None;
        o.flip_x = false;
        o.flip_y = false;
    }
}

fn set_size(el: &mut Element, s: &mut ShapeProps, w: f32, h: f32) {
    let k = w.min(h) / el.w.min(el.h).max(0.001);
    s.resize_style(k);
    el.x += (el.w - w) * 0.5;
    el.y += (el.h - h) * 0.5;
    el.w = w;
    el.h = h;
}
fn dimensions(ui: &mut Ui, s: &mut ShapeProps, el: &mut Element, page: egui::Vec2) {
    let (mut w, mut h) = (el.w, el.h);
    let mut ratio = s.options.keep_ratio;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.;
        ui.add_sized(
            vec2(93., 30.),
            egui::DragValue::new(&mut w)
                .prefix("L  ")
                .range(8.0..=10000.)
                .clamp_existing_to_range(false)
                .speed(0.5)
                .max_decimals(1),
        )
        .on_hover_text("Largeur en pixels");
        if widgets::icon_btn(ui, ph::LINK, "Conserver les proportions", ratio).clicked() {
            ratio = !ratio;
        }
        ui.add_sized(
            vec2(93., 30.),
            egui::DragValue::new(&mut h)
                .prefix("H  ")
                .range(8.0..=10000.)
                .clamp_existing_to_range(false)
                .speed(0.5)
                .max_decimals(1),
        )
        .on_hover_text("Hauteur en pixels");
    });
    if w != el.w || h != el.h {
        if ratio && el.w > 0. && el.h > 0. {
            let k = if w != el.w { w / el.w } else { h / el.h };
            let k = k.max(8. / el.w.min(el.h)).min(10000. / el.w.max(el.h));
            w = el.w * k;
            h = el.h * k;
        }
        set_size(el, s, w, h);
    }
    ui.horizontal_wrapped(|ui| {
        for (name, aspect) in [
            ("1:1", 1.),
            ("4:3", 4. / 3.),
            ("16:9", 16. / 9.),
            ("3:4", 0.75),
        ] {
            if widgets::chip(ui, name, (el.w / el.h - aspect).abs() < 0.001).clicked() {
                let width = el.w.max(8. * aspect).min(10000. * aspect);
                set_size(el, s, width, width / aspect);
                ratio = true;
            }
        }
    });
    widgets::toggle(ui, &mut ratio, "Garder les proportions");
    s.options.keep_ratio = ratio;
    widgets::toggle(
        ui,
        &mut s.options.scale_style,
        "Adapter le trait et les arrondis",
    )
    .on_hover_text("Adapte aussi les tirets et l’ombre à la plus petite dimension.");
    hint(
        ui,
        "Maintiens Maj pendant le redimensionnement pour inverser le verrouillage.",
    );
    widgets::section(ui, "Placement");
    ui.horizontal(|ui| {
        ui.add_sized(
            vec2(105., 28.),
            egui::DragValue::new(&mut el.x)
                .range(-100000.0..=100000.)
                .clamp_existing_to_range(false)
                .speed(0.5)
                .prefix("X   ")
                .max_decimals(1),
        );
        ui.add_sized(
            vec2(105., 28.),
            egui::DragValue::new(&mut el.y)
                .range(-100000.0..=100000.)
                .clamp_existing_to_range(false)
                .speed(0.5)
                .prefix("Y   ")
                .max_decimals(1),
        );
    });
    ui.horizontal_wrapped(|ui| {
        if widgets::chip(ui, "Centrer en X", false).clicked() {
            el.x = (page.x - el.w) / 2.;
        }
        if widgets::chip(ui, "Centrer en Y", false).clicked() {
            el.y = (page.y - el.h) / 2.;
        }
    });
    slider(ui, "Rotation", &mut el.rotation, 0.0..=360., "°");
    ui.horizontal_wrapped(|ui| {
        for (label, angle) in [("−90°", -90.), ("+90°", 90.), ("Redresser", 0.)] {
            if widgets::chip(ui, label, false).clicked() {
                el.rotation = if angle == 0. {
                    0.
                } else {
                    (el.rotation + angle).rem_euclid(360.)
                };
            }
        }
    });
    if widgets::secondary(ui, ph::FRAME_CORNERS, "Ajuster à la page", None).clicked() {
        fit_to_page(el, s, page);
    }
}

fn fit_to_page(el: &mut Element, s: &mut ShapeProps, page: egui::Vec2) {
    let bounds = el.bounds().size();
    let stroke = if s.stroke.is_some() {
        s.stroke_width
    } else {
        0.
    };
    let shadow = if s.fill.is_some() {
        s.options.shadow
    } else {
        0.
    };
    let padding = egui::Vec2::splat(stroke.max(0.) + 2. * shadow.max(0.));
    let space = page - egui::Vec2::splat(page.min_elem() * 0.12);
    let scale = if s.options.scale_style {
        space / (bounds + padding)
    } else {
        (space - padding) / bounds
    };
    let k = scale.min_elem();
    if k.is_finite() && k > 0. {
        set_size(el, s, el.w * k, el.h * k);
    }
    el.x = (page.x - el.w) * 0.5;
    el.y = (page.y - el.h) * 0.5;
}

pub fn panel(ui: &mut Ui, st: &mut State, ed: &mut Editor, now: f64) -> bool {
    let Some(first) = ed
        .first_selected()
        .filter(|e| ed.sel.len() == 1 && !e.mask && !e.flow)
    else {
        return false;
    };
    let Kind::Shape(initial) = &first.kind else {
        return false;
    };
    let mut s = initial.clone();
    let mut el = first.clone();
    let mut library = st.library_for == Some(first.id);
    ui.horizontal(|ui| {
        if widgets::chip(ui, "Bibliothèque", library).clicked() {
            library = true;
        }
        if widgets::chip(ui, "Personnaliser", !library).clicked() {
            library = false;
        }
    });
    st.library_for = library.then_some(first.id);
    ui.add_space(7.);
    if library {
        return false;
    }
    if el.locked {
        hint(ui, "Cette forme est verrouillée.");
        if widgets::secondary(ui, ph::LOCK_SIMPLE_OPEN, "Déverrouiller", None).clicked() {
            ed.edit_selected(now, |e| e.locked = false);
        }
        return true;
    }
    ui.spacing_mut().item_spacing = vec2(6., 7.);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(56., 48.), egui::Sense::hover());
        ui.painter().rect_filled(r, 10., theme::PAPER2);
        thumbnail(ui.painter(), r.shrink(6.), &el, &s);
        ui.vertical(|ui| {
            egui::ComboBox::from_id_salt("replace-shape")
                .width(185.)
                .selected_text(s.shape.label())
                .show_ui(ui, |ui| {
                    for kind in ShapeKind::ALL {
                        ui.selectable_value(&mut s.shape, kind, kind.label());
                    }
                });
            hint(
                ui,
                &format!("{:.0} × {:.0} px   ·   {:.0}°", el.w, el.h, el.rotation),
            );
        });
    });
    if let Some(tab) = widgets::segmented(
        ui,
        "shape-settings",
        &[
            ("", "Style", "Couleurs et contour"),
            ("", "Tracé", "Modifier la silhouette"),
            ("", "Taille", "Dimensions et placement"),
        ],
        st.tab,
    ) {
        st.tab = tab;
    }
    ui.add_space(3.);
    ui.push_id((first.id, st.tab), |ui| match st.tab {
        0 => appearance(ui, &mut s, &mut el.opacity),
        1 => geometry(ui, &mut s, &el),
        _ => dimensions(ui, &mut s, &mut el, vec2(ed.doc.width, ed.doc.height)),
    });
    let active = ui.ctx().dragged_id().map(|id| (el.id, id));
    if active.is_none() {
        st.drag = None;
    }
    if *initial != s
        || (el.x, el.y, el.w, el.h, el.rotation, el.opacity)
            != (
                first.x,
                first.y,
                first.w,
                first.h,
                first.rotation,
                first.opacity,
            )
    {
        el.kind = Kind::Shape(s);
        if active.is_none() || st.drag != active {
            ed.checkpoint();
        }
        st.drag = active;
        let id = el.id;
        if let Some(dest) = ed.doc.get_mut(id) {
            *dest = el;
        }
        ed.touched(now);
    }
    true
}

pub fn demo(ed: &mut Editor, side: &mut SideState, which: &str) {
    side.open = true;
    side.tab = Tab::Shapes;
    side.shapes.tab = match which {
        "trace" => 1,
        "taille" => 2,
        _ => 0,
    };
    if let Some(e) = ed.doc.pages[0]
        .elements
        .iter()
        .find(|e| matches!(&e.kind,Kind::Shape(s) if s.shape == ShapeKind::Star))
    {
        ed.sel = vec![e.id];
        return;
    }
    let mut e = presets::shape(ShapeKind::Star);
    e.w = 360.;
    e.h = 340.;
    e.x = (ed.doc.width - e.w) * 0.5;
    e.y = ed.doc.height * 0.32;
    if let Kind::Shape(s) = &mut e.kind {
        s.fill = Some(Rgba::hex(0xffb547));
        s.options.gradient = Some(Rgba::hex(0xff4e76));
        s.options.angle = 70.;
        s.options.shadow = 13.;
        s.stroke = Some(Rgba::hex(0x9b354a));
        s.stroke_width = 3.;
        s.options.points = 9;
        s.options.depth = 66;
    }
    ed.sel = vec![e.id];
    ed.doc.pages[0].elements.push(e);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, Pos2};

    fn sample() -> (Editor, SideState) {
        let mut ed = Editor::new(Document::new("Formes", 794., 1123.), None);
        let mut side = SideState::default();
        demo(&mut ed, &mut side, "trace");
        (ed, side)
    }

    #[test]
    fn shape_fit_rotated_including_scaled_shadow_and_border() {
        for scale_style in [true, false] {
            let mut el = presets::shape(ShapeKind::Arrow);
            el.rotation = 43.;
            let Kind::Shape(mut s) = el.kind.clone() else {
                unreachable!()
            };
            s.stroke = Some(Rgba::hex(0));
            s.options.shadow = 25.;
            s.stroke_width = 30.;
            s.options.scale_style = scale_style;
            let page = vec2(794., 1123.);
            fit_to_page(&mut el, &mut s, page);
            let b = el.bounds().expand(s.stroke_width * 0.5 + s.options.shadow);
            assert!(b.min.x >= 47.5 && b.min.y >= 47.5);
            assert!(b.center().distance((page * 0.5).to_pos2()) < 0.01);
            assert!((el.w / el.h - 2.).abs() < 0.001);
        }
    }

    #[test]
    fn shape_settings_wkt_and_export() {
        let (mut ed, _) = sample();
        let Kind::Shape(s) = &mut ed.doc.pages[0].elements[0].kind else {
            unreachable!()
        };
        s.options.keep_ratio = true;
        s.options.flip_x = true;
        s.options.dash = Some([10., 4.]);
        s.dashed = true;
        let json = ed.doc.to_json();
        let doc = Document::from_json(&json).unwrap();
        assert_eq!(doc.to_json(), json);
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| {
            let svg = crate::export::page_svg(ui.painter(), &doc, &doc.pages[0], false);
            for token in [
                "linearGradient",
                "url(#grad",
                "translate(",
                "stroke-dasharray=\"10 4\"",
            ] {
                assert!(svg.contains(token), "{token}");
            }
            let pix = crate::export::thumbnail(&svg, 397, doc.width).unwrap();
            let pixel = pix.pixel(198, 260).unwrap();
            assert!(pixel.red() > pixel.green() + 20);
        })
        .textures_delta
        .clear();
        let mut legacy = Document::new("Ancien", 794., 1123.);
        legacy.pages[0]
            .elements
            .push(presets::shape(ShapeKind::Rect));
        let json = legacy.to_json();
        assert!(!json.contains("\"options\""));
        assert_eq!(Document::from_json(&json).unwrap().to_json(), json);
        legacy.pages[0].elements[0].w = 1e30;
        assert!(Document::from_json(&legacy.to_json()).is_err());
    }

    #[test]
    fn gallery_panels_fit_and_do_not_change_the_document() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let doc =
            Document::from_json(include_str!("../../docs/exemples/formes-workyt.wkt")).unwrap();
        let ids: Vec<_> = doc.pages[0]
            .elements
            .iter()
            .filter_map(|e| match &e.kind {
                Kind::Shape(s) => Some((e.id, s.shape)),
                _ => None,
            })
            .collect();
        assert_eq!(ids.len(), 18);
        let initial = doc.to_json();
        let mut ed = Editor::new(doc, None);
        let mut st = State::default();
        for (id, kind) in ids {
            ed.sel = vec![id];
            for tab in 0..3 {
                st.tab = tab;
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(264., 480.))),
                    ..Default::default()
                };
                ctx.run_ui(input, |ui| {
                    assert!(panel(ui, &mut st, &mut ed, 0.));
                    assert!(
                        ui.min_rect().width() <= 265.,
                        "{kind:?} tab {tab} width {}",
                        ui.min_rect().width()
                    );
                })
                .textures_delta
                .clear();
                assert_eq!(ed.doc.to_json(), initial, "{kind:?} tab {tab}");
            }
        }
        assert!(!ed.can_undo());
    }

    #[test]
    fn shape_panel_does_not_edit_on_open_and_slider_undo_is_atomic() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let (mut ed, mut side) = sample();
        let el = &mut ed.doc.pages[0].elements[0];
        el.rotation = -35.;
        let Kind::Shape(s) = &mut el.kind else {
            unreachable!()
        };
        s.stroke_width = 60.;
        s.options.shadow = 75.;
        let initial = ed.doc.to_json();
        let mut time = 0.;
        let mut frame = |ed: &mut Editor, st: &mut State, events: Vec<Event>| {
            time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(264., 740.))),
                time: Some(time),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                assert!(panel(ui, st, ed, time));
                assert!(
                    ui.min_rect().width() <= 265.,
                    "width {} tab {}",
                    ui.min_rect().width(),
                    st.tab
                );
            });
            out.textures_delta.clear();
            out.shapes
                .into_iter()
                .find_map(|clipped| match clipped.shape {
                    egui::Shape::Circle(c) if c.stroke.color == theme::ORANGE => Some(c.center),
                    _ => None,
                })
        };
        for tab in [0, 2, 1] {
            side.shapes.tab = tab;
            frame(&mut ed, &mut side.shapes, vec![]);
            assert_eq!(ed.doc.to_json(), initial, "tab {tab}");
        }
        let p = frame(&mut ed, &mut side.shapes, vec![]).expect("curseur du nombre de branches");
        let click = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(&mut ed, &mut side.shapes, vec![Event::PointerMoved(p)]);
        frame(&mut ed, &mut side.shapes, vec![click(p, true)]);
        for x in [10., 20., 30.] {
            frame(
                &mut ed,
                &mut side.shapes,
                vec![Event::PointerMoved(p + vec2(x, 0.))],
            );
        }
        frame(
            &mut ed,
            &mut side.shapes,
            vec![click(p + vec2(30., 0.), false)],
        );
        assert_ne!(ed.doc.to_json(), initial);
        ed.undo(2.);
        assert_eq!(ed.doc.to_json(), initial);
        assert!(!ed.can_undo());
    }
}
