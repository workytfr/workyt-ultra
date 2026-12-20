//! Barre flottante du mode Stylet, posée en bas de la page : outil, couleur, épaisseur.
//! Elle apparaît et disparaît sans animation (on l'ouvre et la ferme souvent, souvent au clavier).

use super::widgets;
use crate::editor::{Editor, InkTool};
use crate::model::Rgba;
use crate::theme;
use egui::{vec2, Align2, Color32, CornerRadius, Sense, Stroke, Ui};
use egui_phosphor::regular as ph;

const PEN_COLORS: [(u32, &str); 6] = [
    (0x1A1512, "Encre"),
    (0x2F86B3, "Bleu"),
    (0xE5484D, "Rouge"),
    (0x10B981, "Vert"),
    (0xFF6A1A, "Orange"),
    (0x8B5CF6, "Violet"),
];
const HL_COLORS: [(u32, &str); 5] = [
    (0xFFE14D, "Jaune"),
    (0xFFB547, "Miel"),
    (0x7ED957, "Vert"),
    (0x6EC1E4, "Bleu"),
    (0xF79AC0, "Rose"),
];
const PEN_SIZES: [f32; 3] = [1.6, 3.0, 6.0];
const HL_SIZES: [f32; 3] = [12.0, 18.0, 28.0];

pub fn toolbar(ctx: &egui::Context, ed: &mut Editor) {
    if !ed.ink.on || !ed.canvas_rect.is_positive() {
        return;
    }
    let anchor = ed.canvas_rect.center_bottom() - vec2(0.0, 20.0);
    egui::Area::new(egui::Id::new("ink-toolbar"))
        .order(egui::Order::Foreground)
        .pivot(Align2::CENTER_BOTTOM)
        .fixed_pos(anchor)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(theme::SURFACE)
                .stroke(Stroke::new(1.0, theme::INK.gamma_multiply(0.08)))
                .corner_radius(CornerRadius::same(20))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 10],
                    blur: 30,
                    spread: 0,
                    color: Color32::from_black_alpha(26),
                })
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (tool, icon, label, tip) in [
                            (
                                InkTool::Pen,
                                ph::PEN_NIB,
                                "Stylo",
                                "Écrire et dessiner : le trait suit la pression du stylet",
                            ),
                            (
                                InkTool::Highlighter,
                                ph::HIGHLIGHTER,
                                "Surligneur",
                                "Surligner : passe sous le texte",
                            ),
                            (
                                InkTool::Eraser,
                                ph::ERASER,
                                "Gomme",
                                "Effacer un trait en passant dessus",
                            ),
                        ] {
                            if widgets::ribbon_btn(ui, icon, label, ed.ink.tool == tool)
                                .on_hover_text(tip)
                                .clicked()
                            {
                                ed.ink.tool = tool;
                            }
                        }
                        divider(ui);
                        match ed.ink.tool {
                            InkTool::Pen => {
                                colours(ui, &PEN_COLORS, &mut ed.ink.pen_color);
                                if let Some(c) =
                                    super::colors::more(ui, ed.ink.pen_color, "Couleur du stylo")
                                {
                                    ed.ink.pen_color = c;
                                }
                                divider(ui);
                                let c = ed.ink.pen_color;
                                sizes(ui, &PEN_SIZES, &mut ed.ink.pen_width, c, 2.2);
                            }
                            InkTool::Highlighter => {
                                colours(ui, &HL_COLORS, &mut ed.ink.hl_color);
                                if let Some(c) = super::colors::more(
                                    ui,
                                    ed.ink.hl_color,
                                    "Couleur du surligneur",
                                ) {
                                    ed.ink.hl_color = c;
                                }
                                divider(ui);
                                let c = ed.ink.hl_color;
                                sizes(ui, &HL_SIZES, &mut ed.ink.hl_width, c, 0.55);
                            }
                            InkTool::Eraser => {
                                ui.label(
                                    egui::RichText::new("Passe sur un trait pour l'effacer")
                                        .size(12.0)
                                        .color(theme::INK2),
                                );
                            }
                        }
                        divider(ui);
                        if widgets::ribbon_btn(ui, ph::CHECK, "Terminer", false)
                            .on_hover_text("Quitter le mode Stylet (Échap ou P)")
                            .clicked()
                        {
                            ed.ink.on = false;
                        }
                    });
                });
        });
}

fn divider(ui: &mut Ui) {
    ui.add_space(4.0);
    let (r, _) = ui.allocate_exact_size(vec2(1.0, 36.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, theme::BORDER);
    ui.add_space(4.0);
}

fn colours(ui: &mut Ui, list: &[(u32, &str)], current: &mut Rgba) {
    for (hex, name) in list {
        let c = Rgba::hex(*hex);
        let (r, resp) = ui.allocate_exact_size(vec2(28.0, 52.0), Sense::click());
        let p = ui.painter();
        p.circle_filled(r.center(), 10.0, c.to_egui());
        if *current == c {
            p.circle_stroke(r.center(), 13.5, Stroke::new(2.0, theme::INK));
        } else if resp.hovered() {
            p.circle_stroke(r.center(), 13.5, Stroke::new(1.5, theme::BORDER_STRONG));
        }
        if resp.on_hover_text(*name).clicked() {
            *current = c;
        }
    }
}

/// Trois épaisseurs, dessinées comme de petits traits.
fn sizes(ui: &mut Ui, list: &[f32; 3], current: &mut f32, color: Rgba, k: f32) {
    for (i, w) in list.iter().enumerate() {
        let (r, resp) = ui.allocate_exact_size(vec2(34.0, 52.0), Sense::click());
        let p = ui.painter();
        let on = (*current - w).abs() < 0.01;
        if on {
            p.rect_filled(r.shrink2(vec2(1.0, 8.0)), 10.0, theme::ORANGE_WASH);
        } else if resp.hovered() {
            p.rect_filled(r.shrink2(vec2(1.0, 8.0)), 10.0, theme::HOVER);
        }
        let c = color.to_egui();
        let col = if k < 1.0 {
            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 150)
        } else {
            c
        };
        p.line_segment(
            [r.center() - vec2(9.0, 0.0), r.center() + vec2(9.0, 0.0)],
            Stroke::new((w * k).clamp(1.5, 14.0), col),
        );
        let tip = ["Fin", "Moyen", "Épais"][i];
        if resp.on_hover_text(tip).clicked() {
            *current = *w;
        }
    }
}

/// Démo : quelques traits manuscrits (soulignement, flèche, entourage, surlignage).
pub fn demo(ed: &mut Editor) {
    use crate::ink::{finish, Pen};
    use crate::model::{Element, Kind};
    let page = &mut ed.doc.pages[0].elements;
    let mut strokes: Vec<(Vec<[f32; 3]>, Pen, Rgba, f32)> = Vec::new();
    // Surlignage d'une ligne.
    strokes.push((
        (0..60)
            .map(|i| {
                [
                    140.0 + i as f32 * 6.0,
                    335.0 + (i as f32 * 0.3).sin() * 0.8,
                    1.0,
                ]
            })
            .collect(),
        Pen::Highlighter,
        Rgba::hex(0xFFE14D),
        18.0,
    ));
    // Entourage à main levée.
    strokes.push((
        (0..90)
            .map(|i| {
                let t = i as f32 / 84.0 * std::f32::consts::TAU + 0.3;
                [
                    560.0 + t.cos() * 90.0 + (t * 3.0).sin() * 3.0,
                    520.0 + t.sin() * 34.0,
                    0.45 + 0.5 * (t * 0.5).sin().abs(),
                ]
            })
            .collect(),
        Pen::Pen,
        Rgba::hex(0xE5484D),
        3.0,
    ));
    // Flèche.
    strokes.push((
        (0..40)
            .map(|i| {
                [
                    430.0 - i as f32 * 3.0,
                    600.0 + (i as f32).powf(1.3) * 0.9,
                    0.4 + i as f32 / 60.0,
                ]
            })
            .collect(),
        Pen::Pen,
        Rgba::hex(0x2F86B3),
        3.0,
    ));
    strokes.push((
        vec![
            [310.0, 655.0, 0.9],
            [318.0, 640.0, 0.7],
            [322.0, 628.0, 0.5],
        ],
        Pen::Pen,
        Rgba::hex(0x2F86B3),
        3.0,
    ));
    strokes.push((
        vec![
            [310.0, 655.0, 0.9],
            [326.0, 652.0, 0.7],
            [338.0, 650.0, 0.5],
        ],
        Pen::Pen,
        Rgba::hex(0x2F86B3),
        3.0,
    ));
    for (pts, pen, c, w) in strokes {
        if let Some((x, y, ww, hh, props)) = finish(&pts, pen, c, w) {
            let e = Element::new(x, y, ww, hh, Kind::Ink(props));
            if pen == Pen::Highlighter {
                page.insert(0, e);
            } else {
                page.push(e);
            }
        }
    }
}
