//! Composants maison aux couleurs de Workyt : bouton orange en relief (comme sur le
//! site), boutons discrets, pastilles, nuancier, tuiles. Tous répondent à l'appui par
//! un léger rétrécissement (0,97) ; rien n'est animé sur les actions répétées.

use crate::model::Rgba;
use crate::motion;
use crate::theme;
use egui::emath::TSTransform;
use egui::epaint::Mesh;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, Id, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2,
};

/// Ajoute des formes mises à l'échelle autour de `center` (retour d'appui).
pub fn add_scaled(ui: &Ui, center: Pos2, scale: f32, shapes: Vec<Shape>) {
    let painter = ui.painter();
    if (scale - 1.0).abs() < 1e-3 {
        painter.extend(shapes);
        return;
    }
    let t = TSTransform::new(center.to_vec2() * (1.0 - scale), scale);
    for mut s in shapes {
        s.transform(t);
        painter.add(s);
    }
}

fn pressed(ui: &Ui, resp: &Response) -> bool {
    resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down())
}

/// Hauteur commune des commandes : tout s'aligne sur la même ligne de base.
pub const H: f32 = 32.0;

fn label_galley(
    ui: &Ui,
    icon: &str,
    label: &str,
    size: f32,
    color: Color32,
) -> std::sync::Arc<egui::Galley> {
    let text = if label.is_empty() {
        icon.to_string()
    } else if icon.is_empty() {
        label.to_string()
    } else {
        format!("{icon}  {label}")
    };
    ui.painter()
        .layout_no_wrap(text, theme::semibold(size), color)
}

/// Bouton principal : orange Workyt plein, sans relief. Un seul par zone.
pub fn primary(ui: &mut Ui, icon: &str, label: &str) -> Response {
    let galley = label_galley(ui, icon, label, 12.5, Color32::WHITE);
    let size = vec2(galley.size().x + 28.0, H);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let s = motion::press(ui.ctx(), resp.id, pressed(ui, &resp));
    let fill = if resp.hovered() {
        Color32::from_rgb(0xF2, 0x5E, 0x10)
    } else {
        theme::ORANGE
    };
    let r = CornerRadius::same(theme::R_SM);
    let shapes = vec![
        Shape::rect_filled(rect, r, fill),
        // Fin liseré sombre en bas : un relief suggéré, pas un socle.
        Shape::hline(
            rect.x_range().shrink(4.0),
            rect.bottom() - 0.5,
            Stroke::new(1.0, theme::ORANGE_DARK.gamma_multiply(0.55)),
        ),
        Shape::galley(rect.center() - galley.size() * 0.5, galley, Color32::WHITE),
    ];
    add_scaled(ui, rect.center(), s, shapes);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Bouton secondaire : blanc, liseré fin. L'icône peut porter une couleur d'accent.
pub fn secondary(ui: &mut Ui, icon: &str, label: &str, accent: Option<Color32>) -> Response {
    let font = theme::semibold(12.5);
    let mut job = egui::text::LayoutJob::default();
    if !icon.is_empty() {
        job.append(
            icon,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(15.0),
                color: accent.unwrap_or(theme::INK),
                valign: egui::Align::Center,
                ..Default::default()
            },
        );
        job.append(
            "  ",
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color: theme::INK,
                valign: egui::Align::Center,
                ..Default::default()
            },
        );
    }
    job.append(
        label,
        0.0,
        egui::TextFormat {
            font_id: font,
            color: theme::INK,
            valign: egui::Align::Center,
            ..Default::default()
        },
    );
    let galley = ui.painter().layout_job(job);
    let size = vec2(galley.size().x + 26.0, H);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let s = motion::press(ui.ctx(), resp.id, pressed(ui, &resp));
    let r = CornerRadius::same(theme::R_SM);
    let hovered = resp.hovered();
    let shapes = vec![
        Shape::rect_filled(
            rect,
            r,
            if hovered {
                theme::HOVER
            } else {
                theme::SURFACE
            },
        ),
        Shape::rect_stroke(
            rect,
            r,
            Stroke::new(
                1.0,
                if hovered {
                    theme::BORDER_STRONG
                } else {
                    theme::BORDER
                },
            ),
            StrokeKind::Inside,
        ),
        Shape::galley(rect.center() - galley.size() * 0.5, galley, theme::INK),
    ];
    add_scaled(ui, rect.center(), s, shapes);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Bouton aux couleurs « Ultra » (dégradé solaire du logo), pour les moments rares.
pub fn ultra(ui: &mut Ui, icon: &str, label: &str) -> Response {
    let galley = label_galley(ui, icon, label, 12.5, Color32::WHITE);
    let size = vec2(galley.size().x + 30.0, H + 2.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let s = motion::press(ui.ctx(), resp.id, pressed(ui, &resp));
    let mut shapes = vec![gradient_pill(
        rect,
        &[theme::ULTRA_A, theme::ULTRA_B, theme::ULTRA_C],
    )];
    if resp.hovered() {
        shapes.push(Shape::rect_filled(
            rect,
            CornerRadius::same(255),
            Color32::from_white_alpha(18),
        ));
    }
    shapes.push(Shape::galley(
        rect.center() - galley.size() * 0.5,
        galley,
        Color32::WHITE,
    ));
    add_scaled(ui, rect.center(), s, shapes);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Pilule en dégradé horizontal (mesh, coins arrondis approchés).
pub fn gradient_pill(rect: Rect, stops: &[Color32]) -> Shape {
    let r = rect.height() * 0.5;
    let mut mesh = Mesh::default();
    let n = 48;
    // Contour de la pilule, puis éventail depuis le centre, couleur selon x.
    let mut pts = Vec::with_capacity(n * 2 + 2);
    for i in 0..=n {
        let a = std::f32::consts::FRAC_PI_2 + i as f32 / n as f32 * std::f32::consts::PI;
        pts.push(pos2(
            rect.left() + r + a.cos() * r,
            rect.center().y + a.sin() * r,
        ));
    }
    for i in 0..=n {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 / n as f32 * std::f32::consts::PI;
        pts.push(pos2(
            rect.right() - r + a.cos() * r,
            rect.center().y + a.sin() * r,
        ));
    }
    let color_at = |x: f32| -> Color32 {
        let t = ((x - rect.left()) / rect.width()).clamp(0.0, 1.0) * (stops.len() - 1) as f32;
        let i = (t.floor() as usize).min(stops.len() - 2);
        lerp(stops[i], stops[i + 1], t - i as f32)
    };
    mesh.colored_vertex(rect.center(), color_at(rect.center().x));
    for p in &pts {
        mesh.colored_vertex(*p, color_at(p.x));
    }
    for i in 0..pts.len() {
        let a = 1 + i as u32;
        let b = 1 + ((i + 1) % pts.len()) as u32;
        mesh.add_triangle(0, a, b);
    }
    Shape::mesh(mesh)
}

pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        l(a.r(), b.r()),
        l(a.g(), b.g()),
        l(a.b(), b.b()),
        l(a.a(), b.a()),
    )
}

/// Bouton discret (fond papier au survol).
pub fn ghost(ui: &mut Ui, icon: &str, label: &str) -> Response {
    let galley = label_galley(ui, icon, label, 12.5, theme::INK);
    let size = vec2(
        galley.size().x + if label.is_empty() { 16.0 } else { 22.0 },
        H,
    );
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let s = motion::press(ui.ctx(), resp.id, pressed(ui, &resp));
    let mut shapes = Vec::new();
    if resp.hovered() || resp.has_focus() {
        shapes.push(Shape::rect_filled(
            rect,
            CornerRadius::same(theme::R_SM),
            theme::HOVER,
        ));
    }
    shapes.push(Shape::galley(
        rect.center() - galley.size() * 0.5,
        galley,
        theme::INK,
    ));
    add_scaled(ui, rect.center(), s, shapes);
    resp
}

/// Bouton-icône carré, avec état actif.
pub fn icon_btn(ui: &mut Ui, icon: &str, tip: &str, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(H, H), Sense::click());
    let s = motion::press(ui.ctx(), resp.id, pressed(ui, &resp));
    let enabled = ui.is_enabled();
    let hovered = resp.hovered() && enabled;
    let mut shapes = Vec::new();
    if active {
        shapes.push(Shape::rect_filled(
            rect,
            CornerRadius::same(theme::R_SM),
            theme::ORANGE_WASH,
        ));
    } else if hovered {
        shapes.push(Shape::rect_filled(
            rect,
            CornerRadius::same(theme::R_SM),
            theme::HOVER,
        ));
    }
    // Icônes au repos en gris encre : la barre reste calme, le survol les réveille.
    let color = if !enabled {
        theme::MUTED.gamma_multiply(0.45)
    } else if active {
        theme::ORANGE_DARK
    } else if hovered {
        theme::INK
    } else {
        theme::INK2
    };
    let galley =
        ui.painter()
            .layout_no_wrap(icon.to_string(), egui::FontId::proportional(16.0), color);
    shapes.push(Shape::galley(
        rect.center() - galley.size() * 0.5,
        galley,
        color,
    ));
    add_scaled(ui, rect.center(), s, shapes);
    if tip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tip)
    }
}

/// Bouton carré à icône dessinée (pour les icônes que la police n'a pas), même allure
/// qu'`icon_btn` : fond au survol, teinte orange quand il est actif, léger enfoncement.
pub fn glyph_btn(
    ui: &mut Ui,
    tip: &str,
    active: bool,
    glyph: impl FnOnce(Rect, Color32, &mut Vec<Shape>),
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(H, H), Sense::click());
    let s = motion::press(ui.ctx(), resp.id, pressed(ui, &resp));
    let enabled = ui.is_enabled();
    let hovered = resp.hovered() && enabled;
    let mut shapes = Vec::new();
    if active || hovered {
        shapes.push(Shape::rect_filled(
            rect,
            CornerRadius::same(theme::R_SM),
            if active {
                theme::ORANGE_WASH
            } else {
                theme::HOVER
            },
        ));
    }
    let color = if !enabled {
        theme::MUTED.gamma_multiply(0.45)
    } else if active {
        theme::ORANGE_DARK
    } else if hovered {
        theme::INK
    } else {
        theme::INK2
    };
    glyph(rect, color, &mut shapes);
    add_scaled(ui, rect.center(), s, shapes);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tip));
    if tip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tip)
    }
}

/// Pastille sélectionnable (filtres).
pub fn chip(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let font = theme::semibold(11.5);
    let color = if selected {
        Color32::WHITE
    } else {
        theme::INK2
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, color);
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 20.0, 26.0), Sense::click());
    let s = motion::press(ui.ctx(), resp.id, pressed(ui, &resp));
    let fill = if selected {
        theme::INK
    } else if resp.hovered() {
        theme::BORDER
    } else {
        theme::HOVER
    };
    let mut shapes = vec![Shape::rect_filled(rect, CornerRadius::same(255), fill)];
    shapes.push(Shape::galley(
        rect.center() - galley.size() * 0.5,
        galley,
        color,
    ));
    add_scaled(ui, rect.center(), s, shapes);
    resp
}

/// Surtitre de section, façon « mono » du site : capitales espacées.
pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(14.0);
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &title.to_uppercase(),
        0.0,
        egui::TextFormat {
            font_id: theme::bold(10.0),
            extra_letter_spacing: 0.9,
            color: theme::MUTED,
            ..Default::default()
        },
    );
    ui.label(job);
    ui.add_space(4.0);
}

/// Nuancier : renvoie Some(nouvelle couleur) au clic. `None` = « sans couleur ».
pub fn swatches(ui: &mut Ui, current: Option<Rgba>, allow_none: bool) -> Option<Option<Rgba>> {
    let mut out = None;
    let size = 24.0;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        if allow_none {
            let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
            let p = ui.painter();
            p.circle_filled(rect.center(), size * 0.5, Color32::WHITE);
            p.circle_stroke(
                rect.center(),
                size * 0.5 - 0.5,
                Stroke::new(1.0, theme::BORDER),
            );
            p.line_segment(
                [
                    rect.left_bottom() + vec2(5.0, -5.0),
                    rect.right_top() + vec2(-5.0, 5.0),
                ],
                Stroke::new(1.5, theme::SPELL),
            );
            if current.is_none() {
                p.circle_stroke(
                    rect.center(),
                    size * 0.5 + 2.5,
                    Stroke::new(2.0, theme::ORANGE),
                );
            }
            if resp.on_hover_text("Aucune").clicked() {
                out = Some(None);
            }
        }
        for c in theme::SWATCHES {
            let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
            let p = ui.painter();
            let grow = if resp.hovered() { 1.5 } else { 0.0 };
            p.circle_filled(rect.center(), size * 0.5 + grow, c.to_egui());
            if c.luminance() > 0.85 {
                p.circle_stroke(
                    rect.center(),
                    size * 0.5 - 0.5,
                    Stroke::new(1.0, theme::BORDER),
                );
            }
            if current.map(|x| x.with_alpha(255)) == Some(c) {
                p.circle_stroke(
                    rect.center(),
                    size * 0.5 + 2.5,
                    Stroke::new(2.0, theme::ORANGE),
                );
            }
            if resp.on_hover_text(c.to_hex()).clicked() {
                out = Some(Some(c));
            }
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let c = current.unwrap_or(Rgba::hex(0xFF6A1A));
        let resp = secondary(
            ui,
            egui_phosphor::regular::PALETTE,
            "Couleur personnalisée",
            None,
        );
        if let Some(value) = super::colors::popup(
            &resp,
            resp.id.with("custom"),
            Some(c),
            "Couleur du papier",
            false,
        ) {
            out = Some(value);
        }
    });
    out
}

/// Pastille de couleur cliquable qui ouvre un nuancier.
pub fn color_button(
    ui: &mut Ui,
    id: Id,
    current: Option<Rgba>,
    tip: &str,
    allow_none: bool,
    icon: Option<&str>,
) -> Option<Option<Rgba>> {
    let (rect, resp) = ui.allocate_exact_size(vec2(H, H), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, theme::R_SM as f32, theme::HOVER);
    }
    match icon {
        Some(icon) => {
            p.text(
                rect.center() - vec2(0.0, 3.0),
                Align2::CENTER_CENTER,
                icon,
                egui::FontId::proportional(16.0),
                theme::INK,
            );
            let bar = Rect::from_center_size(rect.center() + vec2(0.0, 9.0), vec2(18.0, 4.0));
            p.rect_filled(
                bar,
                2.0,
                current.map(|c| c.to_egui()).unwrap_or(Color32::TRANSPARENT),
            );
            p.rect_stroke(
                bar,
                2.0,
                Stroke::new(0.5, theme::BORDER),
                StrokeKind::Outside,
            );
        }
        None => {
            let c = current.map(|c| c.to_egui()).unwrap_or(Color32::WHITE);
            p.circle_filled(rect.center(), 10.0, c);
            p.circle_stroke(rect.center(), 10.0, Stroke::new(1.0, theme::BORDER));
            if current.is_none() {
                p.line_segment(
                    [
                        rect.center() + vec2(-6.0, 6.0),
                        rect.center() + vec2(6.0, -6.0),
                    ],
                    Stroke::new(1.5, theme::SPELL),
                );
            }
        }
    }
    super::colors::popup(&resp.on_hover_text(tip), id, current, tip, allow_none)
}

/// Tuile de bibliothèque : se soulève au survol (150 ms), se tasse à l'appui.
pub fn tile(
    ui: &mut Ui,
    size: Vec2,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    paint: impl FnOnce(&egui::Painter, Rect),
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let id = Id::new(("tile", id_salt));
    let hover = motion::animate(
        ui.ctx(),
        id.with("h"),
        if resp.hovered() { 1.0 } else { 0.0 },
        0.15,
        motion::ease_out,
    );
    let s = motion::press(ui.ctx(), id, pressed(ui, &resp));
    let r = rect;
    let painter = ui.painter();
    let t = TSTransform::new(r.center().to_vec2() * (1.0 - s), s);
    // Au survol : la tuile se fonce à peine et son liseré se précise. Pas de saut.
    let mut shapes = vec![
        Shape::rect_filled(
            r,
            CornerRadius::same(theme::R_SM + 2),
            lerp(theme::SURFACE, theme::HOVER, hover),
        ),
        Shape::rect_stroke(
            r,
            CornerRadius::same(theme::R_SM + 2),
            Stroke::new(1.0, lerp(theme::BORDER, theme::BORDER_STRONG, hover)),
            StrokeKind::Inside,
        ),
    ];
    for sh in &mut shapes {
        sh.transform(t);
    }
    painter.extend(shapes);
    let inner = Rect::from_center_size(r.center(), r.size() * s);
    paint(painter, inner);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Petit interrupteur.
pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let mut resp = ui
        .horizontal(|ui| {
            let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 16.0), Sense::click());
            let t = motion::animate(
                ui.ctx(),
                resp.id,
                if *on { 1.0 } else { 0.0 },
                0.16,
                motion::ease_out,
            );
            let p = ui.painter();
            p.rect_filled(rect, 8.0, lerp(theme::BORDER_STRONG, theme::ORANGE, t));
            p.circle_filled(
                pos2(rect.left() + 8.0 + t * 12.0, rect.center().y),
                6.0,
                Color32::WHITE,
            );
            let l = ui
                .add(egui::Label::new(egui::RichText::new(label).size(12.5)).sense(Sense::click()));
            resp.union(l)
        })
        .inner;
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    resp
}

/// Interrupteur à segments (ex. « Libre | Document »). L'indicateur glisse vers le choix
/// (ease-in-out, 180 ms : on change rarement de mode). Renvoie le nouvel index cliqué.
pub fn segmented(
    ui: &mut Ui,
    id_salt: &str,
    options: &[(&str, &str, &str)],
    selected: usize,
) -> Option<usize> {
    let font = theme::semibold(12.0);
    let galleys: Vec<_> = options
        .iter()
        .map(|(icon, label, _)| {
            ui.painter()
                .layout_no_wrap(format!("{icon}  {label}"), font.clone(), theme::INK)
        })
        .collect();
    let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 22.0).collect();
    let total: f32 = widths.iter().sum::<f32>() + 6.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, H), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(255), theme::PAPER2);
    let mut x = rect.left() + 3.0;
    let mut rects = Vec::new();
    for w in &widths {
        rects.push(Rect::from_min_size(
            pos2(x, rect.top() + 3.0),
            vec2(*w, H - 6.0),
        ));
        x += w;
    }
    let id = Id::new(("segmented", id_salt));
    let tx = motion::animate(
        ui.ctx(),
        id.with("x"),
        rects[selected].left(),
        0.18,
        motion::ease_in_out,
    );
    let tw = motion::animate(
        ui.ctx(),
        id.with("w"),
        rects[selected].width(),
        0.18,
        motion::ease_in_out,
    );
    let ind = Rect::from_min_size(pos2(tx, rects[selected].top()), vec2(tw, H - 6.0));
    p.rect_filled(ind, CornerRadius::same(255), theme::SURFACE);
    p.rect_stroke(
        ind,
        CornerRadius::same(255),
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );
    let mut out = None;
    for (i, (r, g)) in rects.iter().zip(galleys).enumerate() {
        let resp = ui.interact(*r, id.with(i), Sense::click());
        let c = if i == selected {
            theme::INK
        } else if resp.hovered() {
            theme::INK
        } else {
            theme::INK2
        };
        p.galley(r.center() - g.size() * 0.5, g, c);
        let tip = options[i].2;
        let resp = if tip.is_empty() {
            resp
        } else {
            resp.on_hover_text(tip)
        };
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() && i != selected {
            out = Some(i);
        }
    }
    out
}

/// Gros bouton de ruban : icône au-dessus, libellé dessous.
pub fn ribbon_btn(ui: &mut Ui, icon: &str, label: &str, active: bool) -> Response {
    let g = ui
        .painter()
        .layout_no_wrap(label.to_string(), theme::semibold(11.0), theme::INK);
    let size = vec2((g.size().x + 16.0).max(52.0), 52.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let s = motion::press(ui.ctx(), resp.id, pressed(ui, &resp));
    let enabled = ui.is_enabled();
    let mut shapes = Vec::new();
    if active {
        shapes.push(Shape::rect_filled(
            rect,
            CornerRadius::same(theme::R_SM),
            theme::ORANGE_WASH,
        ));
    } else if resp.hovered() && enabled {
        shapes.push(Shape::rect_filled(
            rect,
            CornerRadius::same(theme::R_SM),
            theme::HOVER,
        ));
    }
    let ic = if !enabled {
        theme::MUTED.gamma_multiply(0.5)
    } else if active {
        theme::ORANGE_DARK
    } else {
        theme::INK
    };
    let ig = ui
        .painter()
        .layout_no_wrap(icon.to_string(), egui::FontId::proportional(21.0), ic);
    shapes.push(Shape::galley(
        pos2(rect.center().x - ig.size().x * 0.5, rect.top() + 6.0),
        ig,
        ic,
    ));
    let lc = if enabled {
        theme::INK2
    } else {
        theme::MUTED.gamma_multiply(0.6)
    };
    shapes.push(Shape::galley(
        pos2(
            rect.center().x - g.size().x * 0.5,
            rect.bottom() - g.size().y - 5.0,
        ),
        g,
        lc,
    ));
    add_scaled(ui, rect.center(), s, shapes);
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Bouton de ruban à pictogramme dessiné (mini-page, marges…) avec sa légende en petit dessous.
/// `paint` reçoit le cadre de 24×24 du pictogramme et la couleur du trait.
pub fn ribbon_pict(
    ui: &mut Ui,
    label: &str,
    active: bool,
    paint: impl FnOnce(&mut Vec<Shape>, Rect, Color32),
) -> Response {
    let g = ui
        .painter()
        .layout_no_wrap(label.to_string(), theme::semibold(11.0), theme::INK);
    let size = vec2((g.size().x + 14.0).max(50.0), 52.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let s = motion::press(ui.ctx(), resp.id, pressed(ui, &resp));
    let enabled = ui.is_enabled();
    let mut shapes = Vec::new();
    if active {
        shapes.push(Shape::rect_filled(
            rect,
            CornerRadius::same(theme::R_SM),
            theme::ORANGE_WASH,
        ));
    } else if resp.hovered() && enabled {
        shapes.push(Shape::rect_filled(
            rect,
            CornerRadius::same(theme::R_SM),
            theme::HOVER,
        ));
    }
    let ic = if !enabled {
        theme::MUTED.gamma_multiply(0.5)
    } else if active {
        theme::ORANGE_DARK
    } else {
        theme::INK
    };
    let icon = Rect::from_center_size(pos2(rect.center().x, rect.top() + 18.0), vec2(24.0, 24.0));
    paint(&mut shapes, icon, ic);
    let lc = if active {
        theme::ORANGE_DARK
    } else if enabled {
        theme::INK2
    } else {
        theme::MUTED.gamma_multiply(0.6)
    };
    shapes.push(Shape::galley(
        pos2(
            rect.center().x - g.size().x * 0.5,
            rect.bottom() - g.size().y - 5.0,
        ),
        g,
        lc,
    ));
    add_scaled(ui, rect.center(), s, shapes);
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Mini-page (pictogrammes du ruban) : renvoie l'intérieur de la feuille.
pub fn mini_page(shapes: &mut Vec<Shape>, r: Rect, ink: Color32, landscape: bool) -> Rect {
    let size = if landscape {
        vec2(24.0, 18.0)
    } else {
        vec2(18.0, 24.0)
    };
    let page = Rect::from_center_size(r.center(), size);
    shapes.push(Shape::rect_filled(
        page,
        CornerRadius::same(2),
        Color32::WHITE,
    ));
    shapes.push(Shape::rect_stroke(
        page,
        CornerRadius::same(2),
        Stroke::new(1.4, ink),
        StrokeKind::Inside,
    ));
    page.shrink(3.0)
}

/// Case d'une grille de choix (symbole, motif, flèche) : survol en 150 ms, appui à 0,97,
/// choix courant en orange. Rien ne grossit ni ne saute : la grille reste immobile.
pub fn pick_tile(
    ui: &mut Ui,
    size: Vec2,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    selected: bool,
    image: Option<(egui::TextureId, Vec2)>,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let id = Id::new(("pick", id_salt));
    let hover = motion::animate(
        ui.ctx(),
        id.with("h"),
        if resp.hovered() && !selected {
            1.0
        } else {
            0.0
        },
        0.15,
        motion::ease_out,
    );
    let s = motion::press(ui.ctx(), id, pressed(ui, &resp));
    let r = Rect::from_center_size(rect.center(), rect.size() * s);
    let p = ui.painter();
    if selected {
        p.rect_filled(r, 9.0, theme::ORANGE_WASH);
        p.rect_stroke(r, 9.0, Stroke::new(1.5, theme::ORANGE), StrokeKind::Inside);
    } else if hover > 0.01 {
        p.rect_filled(r, 9.0, theme::HOVER.gamma_multiply(hover));
    }
    if let Some((tex, img)) = image {
        p.image(
            tex,
            Rect::from_center_size(r.center(), img * s),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Pastille de couleur : un anneau d'encre se dessine au survol (pas de changement de
/// taille, qui ferait danser la rangée), le cercle se tasse à l'appui.
pub fn swatch_dot(
    ui: &mut Ui,
    color: Color32,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    selected: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
    let id = Id::new(("dot", id_salt));
    let hover = motion::animate(
        ui.ctx(),
        id.with("h"),
        if resp.hovered() { 1.0 } else { 0.0 },
        0.15,
        motion::ease_out,
    );
    let s = motion::press(ui.ctx(), id, pressed(ui, &resp));
    let c = rect.center();
    let p = ui.painter();
    p.circle_filled(c, 6.5 * s, color);
    if selected {
        p.circle_stroke(c, 8.8, Stroke::new(1.8, theme::INK));
    } else if hover > 0.01 {
        p.circle_stroke(
            c,
            8.8,
            Stroke::new(1.4, theme::INK.gamma_multiply(0.35 * hover)),
        );
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
