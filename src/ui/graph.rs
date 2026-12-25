//! Clic droit sur une formule : son graphique en aperçu, ses repères, des curseurs pour les
//! lettres (a, b, c…) et « Insérer le graphique » qui dépose l'image dans la fiche.

use crate::editor::Editor;
use crate::plot;
use crate::theme;
use egui::{pos2, vec2, Align2, Color32, Rect, Sense, Shape, Stroke, StrokeKind, Ui};
use std::collections::BTreeMap;

const W: f32 = 300.0;
const H: f32 = 180.0;

pub fn formula_at(text: &str, byte: usize) -> Option<String> {
    let start = text.get(..byte)?.rfind('\n').map_or(0, |i| i + 1);
    let end = text[byte..].find('\n').map_or(text.len(), |i| byte + i);
    let line = &text[start..end];
    if line.len() > 1024 {
        return None;
    }
    let mut offset = start;
    for (part, math, _) in crate::rich::split_math(line) {
        let from = offset + text[offset..end].find(&part)?;
        offset = from + part.len();
        if math && (from..=offset).contains(&byte) {
            return Some(part);
        }
    }
    let line = line.trim();
    if line.contains(['$', ':']) || !line.contains(['=', '^', '↦']) {
        return None;
    }
    plot::read(line).map(|_| line.to_owned())
}

fn hex(s: &str) -> Color32 {
    Color32::from_hex(s).unwrap_or(theme::ORANGE)
}

/// Dessine la section graphique ; `false` si la formule n'est pas une fonction qu'on sait tracer.
pub fn menu_section(ui: &mut Ui, ed: &mut Editor, latex: &str) -> bool {
    let Some((f, related)) = plot::resolve(latex, &[]) else {
        return false;
    };
    let key = egui::Id::new(("plot-params", latex));
    let mut values: BTreeMap<String, f64> = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| {
        f.params
            .iter()
            .map(|p| (p.clone(), plot::default_param(p)))
            .collect()
    });
    let scene = plot::scene(&f, &values);

    ui.set_min_width(W + 16.0);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(egui_phosphor::regular::CHART_LINE)
                .color(theme::ORANGE)
                .size(15.0),
        );
        ui.label(
            egui::RichText::new(&scene.title)
                .font(theme::display(17.0))
                .color(theme::INK),
        );
    });
    ui.add_space(4.0);
    if related.is_some() {
        ui.label("Exemple de parabole associée");
    }
    paint(ui, &scene, vec2(W, H));
    ui.add_space(6.0);
    for fact in &scene.facts {
        ui.label(
            egui::RichText::new(fact)
                .font(theme::body(12.5))
                .color(theme::INK2),
        );
    }
    if parameters(ui, &f, &mut values) {
        ui.data_mut(|d| d.insert_temp(key, values.clone()));
    }
    // Actions secondaires en icônes (nom au survol) ; l'insertion reste le bouton principal.
    ui.horizontal(|ui| {
        use egui_phosphor::regular as ph;
        if super::widgets::icon_btn(ui, ph::CORNERS_OUT, "Agrandir le graphique", false).clicked() {
            launch(ui.ctx(), latex, Some((f, related)), values);
            ui.close();
        }
        if super::widgets::icon_btn(
            ui,
            ph::POLYGON,
            "Ouvrir dans la géométrie : points sur la courbe, intersections, curseurs partagés",
            false,
        )
        .clicked()
        {
            crate::ui::construction::request_formula(ui.ctx(), latex);
            ui.close();
        }
    });
    ui.add_space(6.0);
    let btn = egui::Button::new(
        egui::RichText::new(format!(
            "{}  Insérer le graphique",
            egui_phosphor::regular::IMAGE
        ))
        .color(Color32::WHITE)
        .font(theme::semibold(13.0)),
    )
    .fill(theme::ORANGE)
    .corner_radius(10)
    .min_size(vec2(W, 34.0));
    if ui.add(btn).clicked() {
        match plot::png(&scene) {
            Some(bytes) => ed.insert_image = Some(bytes),
            None => ed.toast = Some("Impossible de créer l'image du graphique.".into()),
        }
        ui.close();
    }
    true
}

/// Le tracé, peint directement (pas d'image intermédiaire : il suit les curseurs sans délai).
fn paint(ui: &mut Ui, s: &plot::Scene, size: egui::Vec2) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter_at(rect);
    p.rect(
        rect,
        12,
        Color32::WHITE,
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );
    let plot = rect.shrink(10.0);
    let sx = |x: f64| plot.left() + ((x - s.x0) / (s.x1 - s.x0)) as f32 * plot.width();
    let sy = |y: f64| plot.top() + ((s.y1 - y) / (s.y1 - s.y0)) as f32 * plot.height();
    let grid = Stroke::new(1.0, theme::DIVIDER);
    let (xt, yt) = (plot::ticks(s.x0, s.x1), plot::ticks(s.y0, s.y1));
    for &x in &xt {
        p.line_segment([pos2(sx(x), plot.top()), pos2(sx(x), plot.bottom())], grid);
    }
    for &y in &yt {
        p.line_segment([pos2(plot.left(), sy(y)), pos2(plot.right(), sy(y))], grid);
    }
    let ax = sx(0.0f64.clamp(s.x0, s.x1));
    let ay = sy(0.0f64.clamp(s.y0, s.y1));
    let axis = Stroke::new(1.3, theme::INK2);
    p.line_segment([pos2(plot.left(), ay), pos2(plot.right(), ay)], axis);
    if s.x0 <= 0.0 && s.x1 >= 0.0 {
        p.line_segment([pos2(ax, plot.top()), pos2(ax, plot.bottom())], axis);
    }
    let small = theme::body(10.0);
    for &x in xt.iter().filter(|x| **x != 0.0).step_by(2) {
        p.text(
            pos2(sx(x), (ay + 3.0).min(plot.bottom() - 11.0)),
            Align2::CENTER_TOP,
            plot::fmt(x),
            small.clone(),
            theme::MUTED,
        );
    }
    for &y in yt.iter().filter(|y| **y != 0.0).step_by(2) {
        p.text(
            pos2((ax - 4.0).max(plot.left() + 18.0), sy(y)),
            Align2::RIGHT_CENTER,
            plot::fmt(y),
            small.clone(),
            theme::MUTED,
        );
    }
    let clip = ui.painter_at(plot.expand(1.0));
    for (ci, segs) in s.curves.iter().enumerate() {
        let col = hex(plot::CURVE[ci % 2]);
        for seg in segs {
            let pts: Vec<_> = seg.iter().map(|q| pos2(sx(q[0]), sy(q[1]))).collect();
            clip.add(Shape::line(pts, Stroke::new(2.4, col)));
        }
    }
    if let Some(mouse) = response.hover_pos().filter(|m| plot.contains(*m)) {
        let nearest = s
            .curves
            .iter()
            .enumerate()
            .flat_map(|(i, segments)| segments.iter().flatten().map(move |q| (i, q)))
            .filter_map(|(i, q)| {
                let at = pos2(sx(q[0]), sy(q[1]));
                (plot.contains(at) && (at.x - mouse.x).abs() < 2.0).then_some((i, q, at))
            })
            .min_by(|a, b| a.2.distance_sq(mouse).total_cmp(&b.2.distance_sq(mouse)));
        if let Some((i, q, at)) = nearest {
            let color = hex(plot::CURVE[i % 2]);
            clip.vline(at.x, plot.y_range(), Stroke::new(1.0, color));
            p.circle(at, 4.5, color, Stroke::new(1.5, Color32::WHITE));
            let label = format!("({} ; {})", plot::fmt(q[0]), plot::fmt(q[1]));
            let text = p.layout_no_wrap(label, theme::semibold(12.0), Color32::WHITE);
            let x = (at.x + 10.0).min(plot.right() - text.size().x);
            let y = (at.y - 28.0).max(plot.top());
            p.rect_filled(
                Rect::from_min_size(pos2(x, y), text.size()).expand(5.0),
                6,
                theme::INK,
            );
            p.galley(pos2(x, y), text, Color32::WHITE);
        }
    }
    for (q, label) in &s.marks {
        let c = pos2(sx(q[0]), sy(q[1]));
        if !Rect::from_center_size(c, vec2(1.0, 1.0)).intersects(plot) {
            continue;
        }
        p.circle(c, 3.8, theme::INK, Stroke::new(1.6, Color32::WHITE));
        if !label.is_empty() {
            p.text(
                c + vec2(6.0, -6.0),
                Align2::LEFT_BOTTOM,
                label,
                theme::bold(11.0),
                theme::INK,
            );
        }
    }
}

fn parameters(ui: &mut Ui, f: &plot::Func, values: &mut BTreeMap<String, f64>) -> bool {
    let mut changed = false;
    if !f.params.is_empty() {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Exemple • paramètres réglables")
                .font(theme::semibold(12.0))
                .color(theme::MUTED),
        );
        for p in &f.params {
            let v = values
                .entry(p.clone())
                .or_insert_with(|| plot::default_param(p));
            ui.horizontal(|ui| {
                ui.add_sized(
                    [20.0, 18.0],
                    egui::Label::new(
                        egui::RichText::new(p)
                            .font(theme::semibold(13.0))
                            .italics()
                            .color(theme::INK),
                    ),
                );
                changed |= ui
                    .add(
                        egui::Slider::new(v, -5.0..=5.0)
                            .step_by(0.1)
                            .max_decimals(1),
                    )
                    .changed();
            });
        }
    }
    changed
}

#[derive(Clone)]
struct Preview {
    source: String,
    graph: Option<(plot::Func, Option<String>)>,
    values: BTreeMap<String, f64>,
    notice: String,
}

fn key() -> egui::Id {
    egui::Id::new("workyt-formula-preview")
}

fn launch(
    ctx: &egui::Context,
    src: &str,
    graph: Option<(plot::Func, Option<String>)>,
    values: BTreeMap<String, f64>,
) {
    let state = Preview {
        source: src.into(),
        graph,
        values,
        notice: String::new(),
    };
    ctx.data_mut(|d| d.insert_temp(key(), state));
    ctx.request_repaint();
}

pub fn open(ctx: &egui::Context, src: &str, doc: &[crate::rich::RBlock]) {
    launch(ctx, src, plot::resolve(src, doc), BTreeMap::new());
}

pub fn is_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<Preview>(key()).is_some())
}

fn formula(ui: &mut Ui, src: &str) {
    use crate::math::{self, layout};
    let b = layout::layout(&math::parse(src), 21.0, ui.painter(), false);
    let k = (ui.available_width() / b.w.max(1.0)).min(1.0);
    let (r, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), (b.asc + b.desc) * k + 14.0),
        Sense::hover(),
    );
    layout::paint(
        ui.painter(),
        &b,
        r.center() + vec2(-b.w, b.asc - b.desc) * (k * 0.5),
        k,
        theme::INK,
    );
}

pub fn show(ctx: &egui::Context, mut editor: Option<&mut Editor>) {
    use egui_phosphor::regular as ph;
    let Some(mut state) = ctx.data(|d| d.get_temp::<Preview>(key())) else {
        return;
    };
    let screen = ctx.content_rect();
    let width = (screen.width() - 80.0).clamp(220.0, 580.0);
    let mut close = false;
    let modal = egui::Modal::new(key().with("modal"))
        .frame(egui::Frame::popup(&ctx.global_style()).corner_radius(theme::R_LG).inner_margin(20))
        .show(ctx, |ui| {
            let room = (screen.height()-178.0).max(100.0);
            ui.set_max_height(room + 86.);
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(ph::CHART_LINE).size(22.0).color(theme::ORANGE));
                ui.label(egui::RichText::new("Explorer la formule").font(theme::display(20.0)).color(theme::INK));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close |= super::widgets::icon_btn(ui, ph::X, "Fermer", false).clicked();
                    if super::widgets::icon_btn(ui, ph::COPY, "Copier la formule", false).clicked() {
                        ctx.copy_text(state.source.clone());
                        state.notice = "Formule copiée".into();
                    }
                });
            });
            let scene = state.graph.as_ref().map(|(f,_)|plot::scene(f,&state.values));
            egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.;
                formula(ui, &state.source);
                if let (Some((f, related)),Some(s)) = (&state.graph,&scene) {
                    if let Some(other) = related {
                        ui.label(egui::RichText::new(if other == "ax^2+bx+c" { "Parabole associée" } else { "Définition du cours" }).color(theme::MUTED));
                        formula(ui, other);
                    }
                    let w = ui.available_width();
                    ui.label(egui::RichText::new(&s.title).font(theme::semibold(15.0)).color(theme::INK));
                    if s.curves.iter().all(Vec::is_empty) {
                        ui.label("Aucune valeur réelle à afficher dans cette fenêtre.");
                    } else {
                        let controls = 235.0 + f.params.len() as f32 * 36.0 + if related.is_some() { 65.0 } else { 0.0 };
                        let h = (w*0.53).min(room-controls).max(150.0);
                        paint(ui, s, vec2(w,h));
                        ui.horizontal_wrapped(|ui| {
                            if f.curves.len() == 2 {
                                for (i, side) in ["Membre gauche","Membre droit"].iter().enumerate() {
                                    ui.label(egui::RichText::new(format!("●  {side}")).color(hex(plot::CURVE[i])).font(theme::semibold(12.0)));
                                }
                            } else {
                                ui.label(egui::RichText::new(format!("Abscisse  ·  {}", f.var)).font(theme::semibold(12.0)).color(theme::INK2));
                            }
                            ui.label(egui::RichText::new("Survole la courbe pour lire les coordonnées").color(theme::MUTED).font(theme::body(12.0)));
                        });
                        ui.add_space(4.0);
                        for fact in &s.facts {
                            ui.label(egui::RichText::new(fact).font(theme::body(14.0)).color(theme::INK2));
                        }
                    }
                    parameters(ui, f, &mut state.values);
                    ui.add_space(6.0);
                } else {
                    ui.label("Cette formule ne permet pas de tracer une courbe unique. Essaie une fonction explicite comme f(x) = x² ou une équation en x.");
                }
            });
            if let Some(s) = scene.as_ref().filter(|s| !s.curves.iter().all(Vec::is_empty)) {
                ui.add_space(6.);
                ui.horizontal_wrapped(|ui| {
                    let button = egui::Button::new(egui::RichText::new(format!("{}  Copier le graphique", ph::COPY)).color(Color32::WHITE).font(theme::semibold(13.0)))
                        .fill(theme::ORANGE).corner_radius(9).min_size(vec2(160.0,34.0));
                    if ui.add(button).clicked() {
                        if let Some(img) = plot::png(s).and_then(|b| image::load_from_memory(&b).ok()) {
                            let rgba = img.into_rgba8();
                            ctx.copy_image(egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba));
                            state.notice = "Graphique copié".into();
                        } else { state.notice = "Échec de la copie du graphique".into(); }
                    }
                    if let Some(ed) = editor.as_deref_mut() {
                        if ui.button("Insérer dans la fiche").clicked() {
                            if let Some(bytes) = plot::png(s) {
                                ed.insert_image = Some(bytes);
                                close = true;
                            } else {state.notice = "Impossible de créer le graphique".into();}
                        }
                    }
                    ui.label(egui::RichText::new(&state.notice).color(theme::INK2));
                });
            } else if !state.notice.is_empty() {
                ui.label(egui::RichText::new(&state.notice).color(theme::INK2));
            }
        });
    if close || modal.should_close() {
        ctx.data_mut(|d| d.remove::<Preview>(key()));
    } else {
        ctx.data_mut(|d| d.insert_temp(key(), state));
    }
}

#[cfg(test)]
pub(super) fn take_test_source(ctx: &egui::Context) -> Option<String> {
    ctx.data_mut(|d| {
        let source = d.get_temp::<Preview>(key()).map(|p| p.source);
        d.remove::<Preview>(key());
        source
    })
}

#[test]
fn graph_modal_copy_is_visible_and_escape_closes() {
    use egui::{Event, Key, Modifiers, OutputCommand, PointerButton, Pos2};
    let ctx = egui::Context::default();
    crate::fonts::FontBook::install(&ctx);
    theme::apply(&ctx);
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(1280., 730.));
    let frame = |events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| show(ui.ctx(), None),
        );
        out.textures_delta.clear();
        out
    };
    frame(vec![]);
    for src in ["x^2=4", "f(x)=ax^2+bx+c", r"\Delta=b^2-4ac"] {
        open(&ctx, src, &[]);
        for _ in 0..3 {
            frame(vec![]);
        }
        let out = frame(vec![]);
        let pos = out
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(t) if t.galley.job.text.contains("Copier le graphique") => {
                    let r = Rect::from_min_size(t.pos, t.galley.size());
                    assert!(
                        shape.clip_rect.contains_rect(r) && screen.contains_rect(r),
                        "{src} {r:?} {:?}",
                        shape.clip_rect
                    );
                    Some(r.center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Copier le graphique absent pour {src}"));
        let mouse = |pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        };
        frame(vec![Event::PointerMoved(pos), mouse(true)]);
        let out = frame(vec![mouse(false)]);
        assert!(out
            .platform_output
            .commands
            .iter()
            .any(|cmd| matches!(cmd,OutputCommand::CopyImage(img) if img.width()>300)));
        let esc = |pressed| Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        frame(vec![esc(true)]);
        assert!(!is_open(&ctx));
        frame(vec![esc(false)]);
    }
}
