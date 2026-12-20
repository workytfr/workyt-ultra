//! Repères modifiables. Les axes, points et légendes restent des objets de la fiche.
use super::{composer::preview, widgets};
use crate::{
    art::ArtCache,
    composer::{circle, line},
    editor::Editor,
    model::*,
    theme,
};
use egui::{vec2, Align2, Ui};

const INK: Rgba = Rgba::hex(0x26314b);
const GRID: Rgba = Rgba::hex(0xcdd8e6);

#[derive(Clone, Copy, PartialEq)]
enum Diagram {
    Plane,
    Axis,
    Circle,
    Triangle,
}

fn label(x: f32, y: f32, width: f32, value: &str, color: Rgba) -> Element {
    let mut props = TextProps::new(value, "Funnel Display", 15., color);
    props.align = Align::Center;
    Element::new(x - width / 2., y - 10., width, 20., Kind::Text(props))
}

fn axis(x: f32, y: f32, dx: f32, dy: f32) -> Element {
    let mut e = line(x, y, dx, dy, INK, 2.);
    if let Kind::Line(l) = &mut e.kind {
        l.arrow_end = true;
    }
    e
}

fn dotted(x: f32, y: f32, dx: f32, dy: f32, color: Rgba) -> Element {
    let mut e = line(x, y, dx, dy, color, 1.7);
    if let Kind::Line(l) = &mut e.kind {
        l.dashed = true;
    }
    e
}

fn build(kind: Diagram, degrees: i32, grid: bool, color: Rgba) -> Vec<Element> {
    let mut els = vec![];
    let angle = (degrees as f32).to_radians();
    match kind {
        Diagram::Plane | Diagram::Axis => {
            let plane = kind == Diagram::Plane;
            if plane && grid {
                for i in -5..=5 {
                    els.push(line(i as f32 * 44., -132., 0., 264., GRID, 1.));
                }
                for i in -3..=3 {
                    els.push(line(-220., i as f32 * 44., 440., 0., GRID, 1.));
                }
            }
            els.push(axis(-240., 0., 480., 0.));
            els.push(label(188., 40., 140., "x · abscisses", INK));
            for i in -5..=5 {
                let x = i as f32 * 44.;
                els.push(line(x, -4., 0., 8., INK, 1.6));
                els.push(label(
                    if i == 0 && plane { -12. } else { x },
                    15.,
                    28.,
                    &i.to_string(),
                    INK,
                ));
            }
            if plane {
                els.push(axis(0., 150., 0., -300.));
                els.push(label(0., -170., 160., "y · ordonnées", INK));
                for i in [-3, -2, -1, 1, 2, 3] {
                    let y = -(i as f32) * 44.;
                    els.push(line(-4., y, 8., 0., INK, 1.6));
                    els.push(label(-16., y, 26., &i.to_string(), INK));
                }
                els.push(dotted(132., 0., 0., -88., color));
                els.push(dotted(0., -88., 132., 0., color));
                els.push(circle(132., -88., 5., Some(color), None));
                els.push(label(146., -106., 88., "A (3 ; 2)", color));
            }
        }
        Diagram::Circle => {
            let r = 138.;
            let (x, y) = (r * angle.cos(), -r * angle.sin());
            els.push(circle(0., 0., r, None, Some(INK)));
            els.push(axis(-173., 0., 346., 0.));
            els.push(axis(0., 173., 0., -346.));
            for (x, y, s) in [
                (197., 0., "0°"),
                (0., -194., "90°"),
                (-202., 0., "180°"),
                (0., 192., "270°"),
            ] {
                els.push(label(x, y, 52., s, INK));
            }
            els.push(dotted(x, 0., 0., y, color));
            els.push(dotted(0., y, x, 0., color));
            els.push(line(0., 0., x, y, color, 2.8));
            els.push(circle(x, y, 5., Some(color), None));
            if degrees % 90 != 0 && (degrees % 90 - 45).abs() <= 32 {
                els.push(label(
                    x * 1.20,
                    y * 1.20,
                    58.,
                    &format!("{degrees}°"),
                    color,
                ));
            }
            let rounded = |v: f32| if v.abs() < 0.005 { 0. } else { v };
            els.push(label(
                0.,
                226.,
                416.,
                &format!(
                    "cos({degrees}°) ≈ {:.2}  ·  sin({degrees}°) ≈ {:.2}",
                    rounded(angle.cos()),
                    rounded(angle.sin())
                )
                .replace('.', ","),
                color,
            ));
        }
        Diagram::Triangle => {
            let (x, h) = (360. * angle.cos(), 360. * angle.sin());
            els.extend([
                line(0., 0., x, 0., INK, 2.),
                line(x, 0., 0., -h, INK, 2.),
                line(0., 0., x, -h, color, 2.5),
                line(x - 14., 0., 0., -14., INK, 1.5),
                line(x - 14., -14., 14., 0., INK, 1.5),
            ]);
            els.push(label(x / 2., 18., 140., "Adjacent", INK));
            els.push(label(x + 49., -h / 2., 90., "Opposé", INK));
            els.push(label(
                x / 2. - 48.,
                -h / 2. - 24.,
                124.,
                "Hypoténuse",
                color,
            ));
            els.push(label(-28., 0., 55., &format!("{degrees}°"), color));
        }
    }
    els
}

pub fn demo(ed: &mut Editor) {
    for kind in [Diagram::Plane, Diagram::Circle, Diagram::Triangle] {
        ed.add_composition(build(kind, 30, true, Rgba::hex(0x086864)), None, 0.);
    }
    ed.sel.clear();
    ed.page = 0;
    ed.scroll_to = None;
}

pub fn panel(
    ui: &mut Ui,
    ed: &mut Editor,
    art: &mut ArtCache,
    now: f64,
    state: &mut super::composer::State,
) {
    if ed.flow_mode() {
        ui.label("Les repères modifiables sont disponibles en mode Libre.");
        return;
    }
    let id = egui::Id::new("diagram-settings");
    let (mut angle, mut grid) = ui.data(|d| d.get_temp(id)).unwrap_or((30_i32, true));
    widgets::toggle(ui, &mut grid, "Quadrillage du repère");
    ui.add(
        egui::Slider::new(&mut angle, 0..=360)
            .suffix("°")
            .text("Angle"),
    );
    ui.data_mut(|d| d.insert_temp(id, (angle, grid)));
    let width = (ui.available_width() - 8.) * 0.5;
    egui::Grid::new("graphical-elements")
        .spacing(vec2(8., 8.))
        .show(ui, |ui| {
            for (kind, name) in [
                (Diagram::Plane, "Repère"),
                (Diagram::Axis, "Axe gradué"),
                (Diagram::Circle, "Cercle trigo."),
                (Diagram::Triangle, "Triangle rectangle"),
            ] {
                let triangle = kind == Diagram::Triangle;
                let degrees = if triangle { angle.clamp(15, 75) } else { angle };
                let cache = id.with(name);
                let key = (degrees, grid, state.palette);
                type Sample = (
                    (i32, bool, crate::composer::Style),
                    std::sync::Arc<Vec<Element>>,
                );
                let els = ui.data_mut(|d| {
                    let entry = d.get_temp::<Sample>(cache);
                    if let Some((k, els)) = entry {
                        if k == key {
                            return els;
                        }
                    }
                    let mut els = build(kind, degrees, grid, state.palette.accent);
                    state.palette.tag(&mut els);
                    let els = std::sync::Arc::new(els);
                    d.insert_temp(cache, (key, els.clone()));
                    els
                });
                let resp = widgets::tile(ui, vec2(width, 110.), ("diagram", name), |p, r| {
                    let mut area = r.shrink(9.);
                    area.max.y -= 18.;
                    preview(p, area, art, &ed.doc, &els);
                    p.text(
                        r.center_bottom() - vec2(0., 13.),
                        Align2::CENTER_CENTER,
                        name,
                        theme::semibold(10.5),
                        theme::INK,
                    );
                });
                let resp = if triangle {
                    resp.on_hover_text(format!("Triangle rectangle · {degrees}° (de 15° à 75°)"))
                } else {
                    resp
                };
                if resp.clicked() {
                    ed.add_composition((*els).clone(), None, now);
                } else if resp.drag_started() {
                    state.dragging = Some((*els).clone());
                }
                if matches!(kind, Diagram::Axis | Diagram::Triangle) {
                    ui.end_row();
                }
            }
        });
    ui.label(
        egui::RichText::new(
            "Clique ou glisse sur la page. Alt + clic pour déplacer un point ou une légende.",
        )
        .size(11.5)
        .color(theme::MUTED),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigonometry_quadrants_and_axes_survive_saving() {
        for angle in [0, 30, 90, 135, 180, 225, 270, 330, 360] {
            let circle = build(Diagram::Circle, angle, false, INK);
            let point = circle
                .iter()
                .find(|e| matches!(e.kind, Kind::Shape(_)) && e.w == 10.)
                .unwrap()
                .center();
            let rad = (angle as f32).to_radians();
            assert!(
                (point.x - 138. * rad.cos()).abs() < 0.01
                    && (point.y + 138. * rad.sin()).abs() < 0.01
            );
        }
        let mut ed = Editor::new(Document::new("", 794., 1123.), None);
        demo(&mut ed);
        let doc = Document::from_json(&ed.doc.to_json()).unwrap();
        let page = &doc.pages[0];
        assert!(page.elements.iter().all(|e| e.group.is_some()
            && e.bounds().top() > 0.
            && e.bounds().bottom() < doc.height));
        assert!(page
            .elements
            .iter()
            .any(|e| matches!(&e.kind,Kind::Text(t) if t.text.contains("ordonnées"))));
    }
}
