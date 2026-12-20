//! Dessin d'une page à l'écran (éditeur, miniatures, mode révision).

use crate::art::ArtCache;
use crate::geom;
use crate::lang::{Issue, IssueKind};
use crate::model::{Document, Element, Kind, Page, Paper, Rgba, ShapeProps, MM};
use crate::text::{self, Mode};
use crate::theme;
use egui::emath::Rot2;
use egui::epaint::{Mesh, TextShape};
use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct View {
    /// Position à l'écran du coin haut-gauche de la page.
    pub origin: Pos2,
    pub zoom: f32,
}

impl View {
    pub fn to_screen(&self, p: Pos2) -> Pos2 {
        self.origin + p.to_vec2() * self.zoom
    }
    pub fn to_page(&self, s: Pos2) -> Pos2 {
        pos2(
            (s.x - self.origin.x) / self.zoom,
            (s.y - self.origin.y) / self.zoom,
        )
    }
    pub fn rect(&self, r: Rect) -> Rect {
        Rect::from_min_max(self.to_screen(r.min), self.to_screen(r.max))
    }
}

#[derive(Default)]
pub struct Opts<'a> {
    /// Élément en cours d'édition : son texte est dessiné par le champ de saisie.
    pub editing: Option<u64>,
    pub issues: Option<&'a HashMap<u64, Arc<Vec<Issue>>>>,
    /// Mode révision : avancement de la révélation de chaque élément à cacher (0 caché, 1 révélé).
    pub reveal: Option<&'a dyn Fn(u64) -> f32>,
    pub shadow: bool,
    /// Programme dont le code est saisi par-dessus (on n'en dessine que le fond).
    pub code_editing: Option<u64>,
}

pub fn page(
    painter: &Painter,
    art: &mut ArtCache,
    doc: &Document,
    page: &Page,
    view: View,
    opts: &Opts,
) {
    let page_rect = view.rect(Rect::from_min_size(Pos2::ZERO, vec2(doc.width, doc.height)));
    if opts.shadow {
        // Ombre douce en couches, comme une feuille posée sur le bureau.
        for (i, a) in [(1.0, 10u8), (4.0, 8), (10.0, 6), (18.0, 4)]
            .iter()
            .enumerate()
        {
            let _ = i;
            painter.rect_filled(
                page_rect.translate(vec2(0.0, a.0 * 0.6)).expand(a.0 * 0.5),
                4.0,
                Color32::from_black_alpha(a.1),
            );
        }
    }
    painter.rect_filled(page_rect, 2.0, page.background.to_egui());
    let clip = page_rect.intersect(painter.clip_rect());
    let p = painter.with_clip_rect(clip);
    paper(&p, page.paper, page_rect, view.zoom);
    for e in &page.elements {
        if !e.mask {
            element(&p, art, doc, e, view, opts);
        }
    }
    // Les caches passent toujours au-dessus du contenu, même après réorganisation des calques.
    if let Some(reveal) = opts.reveal {
        for e in page
            .elements
            .iter()
            .filter(|e| e.quiz && !e.hides_highlights())
        {
            cover(&p, e, view, reveal(e.id));
        }
    }
}

fn paper(p: &Painter, kind: Paper, r: Rect, zoom: f32) {
    let line = |y: f32, c: Color32, w: f32| {
        p.line_segment([pos2(r.left(), y), pos2(r.right(), y)], Stroke::new(w, c))
    };
    let vline = |x: f32, c: Color32, w: f32| {
        p.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], Stroke::new(w, c))
    };
    let light = Color32::from_rgba_unmultiplied(110, 160, 210, 70);
    let strong = Color32::from_rgba_unmultiplied(90, 135, 195, 120);
    let margin = Color32::from_rgba_unmultiplied(229, 72, 77, 150);
    let step = |mm: f32| mm * MM * zoom;
    match kind {
        Paper::Blank => {}
        Paper::Seyes => {
            let top = r.top() + step(20.0);
            let mut i = 0;
            let mut y = top;
            while y < r.bottom() {
                line(
                    y,
                    if i % 4 == 0 { strong } else { light },
                    if i % 4 == 0 { 1.0 } else { 0.6 },
                );
                y += step(2.0);
                i += 1;
            }
            let mut x = r.left() + step(32.0);
            while x < r.right() {
                vline(x, light, 0.6);
                x += step(8.0);
            }
            vline(r.left() + step(32.0), margin, 1.2);
        }
        Paper::Grid => {
            let s = step(5.0);
            let mut y = r.top() + s;
            while y < r.bottom() {
                line(y, light, 0.6);
                y += s;
            }
            let mut x = r.left() + s;
            while x < r.right() {
                vline(x, light, 0.6);
                x += s;
            }
        }
        Paper::Lines => {
            let mut y = r.top() + step(24.0);
            while y < r.bottom() - step(8.0) {
                line(y, strong, 0.8);
                y += step(8.0);
            }
            vline(r.left() + step(25.0), margin, 1.2);
        }
        Paper::Dots => {
            let s = step(5.0);
            let mut y = r.top() + s;
            while y < r.bottom() {
                let mut x = r.left() + s;
                while x < r.right() {
                    p.circle_filled(pos2(x, y), (0.9 * zoom).max(0.7), strong);
                    x += s;
                }
                y += s;
            }
        }
    }
}

/// Transforme un point local (0..w, 0..h) de l'élément en point écran, rotation comprise.
pub fn local_to_screen(e: &Element, view: View, local: Pos2) -> Pos2 {
    let r = e.rect();
    let c = r.center();
    let world = r.min + local.to_vec2();
    let rot = Rot2::from_angle(e.rotation.to_radians());
    view.to_screen(c + rot * (world - c))
}

fn alpha(c: Color32, opacity: f32) -> Color32 {
    if opacity >= 1.0 {
        c
    } else {
        c.gamma_multiply(opacity)
    }
}

fn fill_polygon(p: &Painter, pts: Vec<Pos2>, convex: bool, fill: Color32) {
    if fill.a() == 0 || pts.len() < 3 {
        return;
    }
    if convex {
        p.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
    } else {
        let mut mesh = Mesh::default();
        for q in &pts {
            mesh.colored_vertex(*q, fill);
        }
        for t in geom::triangulate(&pts) {
            mesh.add_triangle(t[0], t[1], t[2]);
        }
        p.add(Shape::mesh(mesh));
        // Liseré de même couleur : lisse le bord du maillage (pas d'anticrénelage sinon).
        p.add(Shape::closed_line(pts, Stroke::new(0.8, fill)));
    }
}

fn stroke_polygon(p: &Painter, mut pts: Vec<Pos2>, stroke: Stroke, dashed: bool) {
    if stroke.width <= 0.0 || stroke.color.a() == 0 {
        return;
    }
    if dashed {
        pts.push(pts[0]);
        let d = stroke.width * 3.0 + 3.0;
        p.extend(Shape::dashed_line(&pts, stroke, d, d * 0.7));
    } else {
        p.add(Shape::closed_line(pts, stroke));
    }
}

// Le joint d’une boucle fermée d’egui s’allonge sans limite sur les
// angles aigus. Un tracé ouvert refermé au milieu d’un côté garde des
// pointes courtes, même pour le creux du cœur et les étoiles très fines.
fn shape_border(p: &Painter, mut pts: Vec<Pos2>, stroke: Stroke) {
    let seam = pts[0].lerp(*pts.last().unwrap(), 0.5);
    pts.insert(0, seam);
    pts.push(seam);
    p.add(Shape::line(pts, stroke));
}

pub fn paint_shape(p: &Painter, e: &Element, view: View, s: &ShapeProps) {
    let op = e.opacity.clamp(0., 1.);
    let local = geom::shape_outline(s, e.w, e.h);
    if local.len() < (if s.open_path() { 2 } else { 3 }) || view.zoom <= 0. || op <= 0. {
        return;
    }
    let pts: Vec<_> = local.iter().map(|q| local_to_screen(e, view, *q)).collect();
    if let Some(f) = s.fill.filter(|_| !s.open_path()) {
        // Un seul découpage dans le repère local pour le fond et l’ombre.
        let triangles: Vec<_> = if geom::is_convex(s.shape) {
            (2..pts.len() as u32).map(|i| [0, i - 1, i]).collect()
        } else {
            geom::triangulate(&local)
        };
        let layer = |offset: egui::Vec2, start: Rgba, end: Option<Rgba>| {
            let (a, b) = geom::gradient_axis(e.w, e.h, s.options.angle);
            let axis = b - a;
            let mut mesh = Mesh::default();
            for (&q, &screen) in local.iter().zip(&pts) {
                let color = if let Some(end) = end {
                    let t = ((q - a).dot(axis) / axis.length_sq().max(1e-8)).clamp(0., 1.);
                    Rgba(std::array::from_fn(|i| {
                        egui::lerp(start.0[i] as f32..=end.0[i] as f32, t).round() as u8
                    }))
                } else {
                    start
                };
                mesh.colored_vertex(screen + offset, alpha(color.to_egui(), op));
            }
            for &[a, b, c] in &triangles {
                mesh.add_triangle(a, b, c);
            }
            p.add(Shape::mesh(mesh));
        };
        if s.options.shadow > 0. {
            layer(
                vec2(0.6, 1.) * s.options.shadow * view.zoom,
                Rgba([0, 0, 0, 45]),
                None,
            );
        }
        layer(egui::Vec2::ZERO, f, s.options.gradient);
        if s.options.gradient.is_none()
            && f.0[3] == 255
            && op == 1.
            && (s.stroke.is_none() || s.stroke_width <= 0.)
        {
            shape_border(p, pts.clone(), Stroke::new(0.7, f.to_egui()));
        }
    }
    if let Some(st) = s.stroke.filter(|_| s.stroke_width > 0.) {
        let stroke = Stroke::new(s.stroke_width * view.zoom, alpha(st.to_egui(), op));
        if s.dashed {
            let [len, gap] = s.safe_dash_pattern(&local);
            let mut path = pts;
            if !s.open_path() {
                path.push(path[0]);
            }
            p.extend(Shape::dashed_line(
                &path,
                stroke,
                len * view.zoom,
                gap * view.zoom,
            ));
        } else if s.open_path() {
            p.add(Shape::line(pts, stroke));
        } else {
            shape_border(p, pts, stroke);
        }
    }
}

pub fn element(
    p: &Painter,
    art: &mut ArtCache,
    doc: &Document,
    e: &Element,
    view: View,
    opts: &Opts,
) {
    let z = view.zoom;
    let op = e.opacity.clamp(0.0, 1.0);
    let to_screen = |pts: Vec<Pos2>| -> Vec<Pos2> {
        pts.into_iter()
            .map(|q| local_to_screen(e, view, q))
            .collect()
    };
    match &e.kind {
        Kind::Shape(s) => paint_shape(p, e, view, s),
        Kind::Line(l) => {
            let a = view.to_screen(pos2(e.x, e.y));
            let b = view.to_screen(pos2(e.x + e.w, e.y + e.h));
            let color = alpha(l.color.to_egui(), op);
            let stroke = Stroke::new(l.width * z, color);
            let head = |from: Pos2, tip: Pos2| geom::arrow_head(from, tip, l.width * z);
            // Le trait s'arrête à la base de la pointe, pour une pointe nette.
            let shorten = |from: Pos2, tip: Pos2| {
                tip - (tip - from).normalized() * (l.width * z * 2.4).max(6.0)
            };
            let a2 = if l.arrow_start && (b - a).length() > 1.0 {
                shorten(b, a)
            } else {
                a
            };
            let b2 = if l.arrow_end && (b - a).length() > 1.0 {
                shorten(a, b)
            } else {
                b
            };
            if l.dashed {
                let d = l.width * z * 3.0 + 3.0;
                p.extend(Shape::dashed_line(&[a2, b2], stroke, d, d * 0.7));
            } else {
                p.line_segment([a2, b2], stroke);
            }
            if l.arrow_end && (b - a).length() > 1.0 {
                p.add(Shape::convex_polygon(
                    head(a, b).to_vec(),
                    color,
                    Stroke::NONE,
                ));
            }
            if l.arrow_start && (b - a).length() > 1.0 {
                p.add(Shape::convex_polygon(
                    head(b, a).to_vec(),
                    color,
                    Stroke::NONE,
                ));
            }
        }
        Kind::Art(a) => {
            let px = e.w.max(e.h) * z * p.ctx().pixels_per_point();
            if let Some(tex) = art.art(p.ctx(), a.source, &a.id, a.tint, px) {
                textured(p, e, view, tex.id(), a.flip, op);
            }
        }
        Kind::Math(m) => {
            let (b, origin, s) = crate::math::layout::fit(p, m, e);
            crate::math::layout::paint(
                p,
                &b,
                view.to_screen(origin),
                s * z,
                alpha(m.color.to_egui(), op),
            );
        }
        Kind::Ink(k) => {
            crate::ink::paint(p, k, e.w, e.h, z, op, |u, v| {
                local_to_screen(e, view, pos2(u * e.w, v * e.h))
            });
        }
        Kind::Map(m) => {
            let px = e.w.max(e.h) * z * p.ctx().pixels_per_point();
            if let Some(tex) = art.map(p.ctx(), m, e.w, e.h, px) {
                textured(p, e, view, tex.id(), false, op);
            } else {
                let pts = to_screen(geom::rounded_rect(e.w, e.h, 14.0));
                fill_polygon(p, pts, true, Color32::from_rgb(0xE6, 0xF2, 0xF8));
            }
        }
        Kind::Geometry(g) => {
            let px = e.w.max(e.h) * z * p.ctx().pixels_per_point();
            if let Some(tex) = art.block(p.ctx(), g.key(), e.w, e.h, px, || g.svg(e.w, e.h)) {
                textured(p, e, view, tex.id(), false, op);
            }
        }
        Kind::Circuit(c) => {
            let px = e.w.max(e.h) * z * p.ctx().pixels_per_point();
            let key = crate::ui::circuit::key(c, e.w) ^ (e.h.to_bits() as u64).rotate_left(29);
            if let Some(tex) = art.block(p.ctx(), key, e.w, e.h, px, || {
                crate::ui::circuit::svg(c, e.w, e.h)
            }) {
                textured(p, e, view, tex.id(), false, op);
            }
        }
        Kind::Science(sc) => {
            let px = e.w.max(e.h) * z * p.ctx().pixels_per_point();
            if let Some(tex) =
                art.block(p.ctx(), sc.key(e.w, e.h), e.w, e.h, px, || sc.svg(e.w, e.h))
            {
                textured(p, e, view, tex.id(), false, op);
            }
        }
        Kind::Code(c) => {
            let px = e.w.max(e.h) * z * p.ctx().pixels_per_point();
            let o = crate::ui::code::Opts {
                boutons: opts.reveal.is_none(),
                en_cours: crate::ui::code::running(e.id),
                edition: opts.code_editing == Some(e.id),
            };
            let key = crate::ui::code::key(c, e.w, o) ^ (e.h.to_bits() as u64).rotate_left(29);
            if let Some(tex) = art.block(p.ctx(), key, e.w, e.h, px, || {
                crate::ui::code::svg(c, e.w, e.h, o)
            }) {
                textured(p, e, view, tex.id(), false, op);
            }
        }
        Kind::Frise(f) => {
            let px = e.w.max(e.h) * z * p.ctx().pixels_per_point();
            let mut key = crate::ui::frise::key(f, e.w) ^ (e.h.to_bits() as u64).rotate_left(29);
            // Les vignettes d'images comptent aussi.
            for j in &f.jalons {
                if let Some(im) = &j.image {
                    key ^= doc
                        .images
                        .get(im)
                        .map(|d| d.data.len() as u64)
                        .unwrap_or(1)
                        .rotate_left(7);
                }
            }
            if let Some(tex) = art.block(p.ctx(), key, e.w, e.h, px, || {
                crate::frise::svg(f, e.w, e.h, 0, &doc.images)
            }) {
                textured(p, e, view, tex.id(), false, op);
            }
        }
        Kind::Image(img) => {
            if let Some(tex) = art.image(p.ctx(), &doc.images, &img.image) {
                textured(p, e, view, tex.id(), false, op);
            } else {
                let pts = to_screen(geom::rounded_rect(e.w, e.h, 6.0));
                fill_polygon(p, pts, true, theme::PAPER2);
            }
        }
        Kind::Text(t) => {
            let rot = e.rotation.to_radians();
            let k = t.decor_scale;
            // Encadré
            if t.fill.is_some() || t.stroke.is_some() || t.accent.is_some() {
                let pts = to_screen(geom::rounded_rect(e.w, e.h, t.radius));
                if let Some(f) = t.fill {
                    fill_polygon(p, pts.clone(), true, alpha(f.to_egui(), op));
                }
                if let Some(acc) = t.accent {
                    let bar = geom::rounded_rect(
                        5.0 * k,
                        (e.h - t.radius.min(8.0 * k)).max(4.0 * k),
                        2.5 * k,
                    )
                    .into_iter()
                    .map(|q| q + vec2(0.0, t.radius.min(8.0 * k) * 0.5))
                    .collect();
                    fill_polygon(p, to_screen(bar), true, alpha(acc.to_egui(), op));
                }
                if let Some(st) = t.stroke {
                    stroke_polygon(
                        p,
                        pts,
                        Stroke::new(1.5 * k * z, alpha(st.to_egui(), op)),
                        false,
                    );
                }
            }
            if let Some(label) = t.label.as_deref().filter(|l| !l.is_empty()) {
                let color = t.accent.or(t.stroke).unwrap_or(t.color).to_egui();
                let galley = p.layout_job(text::label_job(label, z * k, alpha(color, op)));
                let pos = local_to_screen(e, view, pos2(t.inner_left(), t.padding.max(4.0 * k)));
                p.add(TextShape::new(pos, galley, color).with_angle(rot));
            }
            if opts.editing == Some(e.id) {
                return;
            }
            let lay = text::layout(p, t, e.w, z, Mode::Display);
            let local = pos2(t.inner_left(), t.padding + t.label_height());
            let pos =
                local_to_screen(e, view, local) + Rot2::from_angle(rot) * vec2(lay.anchor_dx, 0.0);
            // Conserve les mêmes glyphes, positions et retours à la ligne en masquant les mots.
            let galley = if opts.reveal.is_some_and(|show| show(e.id) == 0.) && e.hides_highlights()
            {
                let mut job = (*lay.galley.job).clone();
                for section in &mut job.sections {
                    let f = &mut section.format;
                    if f.background != Color32::TRANSPARENT {
                        f.color = Color32::TRANSPARENT;
                        f.background = theme::ORANGE_SOFT;
                        f.underline = Stroke::new(1., theme::ORANGE);
                        f.strikethrough = Stroke::NONE;
                    }
                }
                p.layout_job(job)
            } else {
                lay.galley.clone()
            };
            let mut shape = TextShape::new(pos, galley, t.color.to_egui()).with_angle(rot);
            shape.opacity_factor = op;
            p.add(shape);
            if let Some(issues) = opts.issues.and_then(|m| m.get(&e.id)) {
                squiggles(p, &lay, issues, pos, rot, z);
            }
        }
    }
}

fn textured(p: &Painter, e: &Element, view: View, tex: egui::TextureId, flip: bool, op: f32) {
    let mut mesh = Mesh::with_texture(tex);
    let r = Rect::from_min_size(view.to_screen(e.rect().min), e.rect().size() * view.zoom);
    let uv = if flip {
        Rect::from_min_max(pos2(1.0, 0.0), pos2(0.0, 1.0))
    } else {
        Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0))
    };
    mesh.add_rect_with_uv(r, uv, Color32::WHITE.gamma_multiply(op));
    if e.rotation != 0.0 {
        mesh.rotate(Rot2::from_angle(e.rotation.to_radians()), r.center());
    }
    p.add(Shape::mesh(mesh));
}

/// Vaguelettes sous les fautes : rouge pour l'orthographe, bleu pour la grammaire.
pub fn squiggles(
    p: &Painter,
    lay: &text::TextLayout,
    issues: &[Issue],
    pos: Pos2,
    rot: f32,
    z: f32,
) {
    let boxes = text::char_boxes(&lay.galley);
    let r = Rot2::from_angle(rot);
    for issue in issues {
        let a = text::char_of_byte(&lay.map, issue.range.start);
        let b = text::char_of_byte(&lay.map, issue.range.end);
        let color = match issue.kind {
            IssueKind::Spelling => theme::SPELL,
            _ => theme::GRAMMAR,
        };
        // Une vaguelette par rangée touchée.
        let mut rows: Vec<(f32, f32, f32)> = Vec::new();
        for (ci, rect, baseline) in &boxes {
            if *ci < a || *ci >= b.max(a + 1) {
                continue;
            }
            match rows.last_mut() {
                Some(last) if (last.2 - baseline).abs() < 0.5 => last.1 = rect.right(),
                _ => rows.push((rect.left(), rect.right(), *baseline)),
            }
        }
        for (x0, x1, y) in rows {
            let amp = (1.3 * z).clamp(0.8, 2.5);
            let period = (4.0 * z).clamp(3.0, 7.0);
            let y = y + amp * 2.2;
            let mut pts = Vec::new();
            let mut x = x0;
            let mut up = true;
            while x <= x1 + 0.1 {
                pts.push(pos + r * vec2(x, if up { y - amp } else { y + amp }));
                x += period * 0.5;
                up = !up;
            }
            if pts.len() >= 2 {
                p.add(Shape::line(
                    pts,
                    Stroke::new((1.1 * z).clamp(1.0, 1.8), color),
                ));
            }
        }
    }
}

/// Cache du mode révision : carte orange hachurée « ? » qui s'efface en se révélant.
fn cover(p: &Painter, e: &Element, view: View, t: f32) {
    if t >= 1.0 {
        return;
    }
    let k = 1.0 - t;
    let b = if e.mask {
        e.bounds()
    } else {
        e.bounds().expand(4.0)
    };
    let r = view.rect(b);
    // Se replie vers le haut en s'effaçant (ease-out appliqué par l'appelant).
    let shown = Rect::from_min_max(
        r.min,
        pos2(r.max.x, r.min.y + r.height() * (0.15 + 0.85 * k)),
    );
    let fill = Color32::from_rgb(0xFF, 0xF0, 0xE4).gamma_multiply(k.max(0.0));
    let radius = if e.mask {
        0.0
    } else {
        10.0 * view.zoom.min(1.5)
    };
    p.rect_filled(shown, radius, fill);
    let pc = p.with_clip_rect(shown.intersect(p.clip_rect()));
    let gap = 14.0 * view.zoom;
    let mut x = shown.left() - shown.height();
    while x < shown.right() {
        pc.line_segment(
            [
                pos2(x, shown.bottom()),
                pos2(x + shown.height(), shown.top()),
            ],
            Stroke::new(1.0, theme::ORANGE_SOFT.gamma_multiply(k)),
        );
        x += gap;
    }
    p.rect_stroke(
        shown,
        radius,
        Stroke::new(1.5, theme::ORANGE.gamma_multiply(k)),
        egui::StrokeKind::Inside,
    );
    if k > 0.3 {
        let s = (shown.height().min(shown.width()) * 0.45).clamp(12.0, 44.0);
        p.text(
            shown.center(),
            egui::Align2::CENTER_CENTER,
            "?",
            theme::display_bold(s),
            theme::ORANGE_DARK.gamma_multiply(k),
        );
    }
}

/// Recalcule la hauteur des textes (la boîte suit son contenu).
/// Ajuste la hauteur des blocs de texte à leur contenu. Seuls les blocs modifiés
/// depuis l'image précédente sont remesurés (`cache` : élément → empreinte).
pub fn sync_text_heights(
    p: &Painter,
    doc: &mut Document,
    cache: &mut std::collections::HashMap<u64, (u64, f32)>,
) {
    use std::hash::{Hash, Hasher};
    for page in &mut doc.pages {
        let mut rows = std::collections::BTreeMap::<(u64, u8), (f32, Vec<usize>)>::new();
        for (i, e) in page.elements.iter_mut().enumerate() {
            if let Kind::Text(t) = &e.kind {
                let mut h = std::collections::hash_map::DefaultHasher::new();
                t.text.hash(&mut h);
                t.font.hash(&mut h);
                t.label.hash(&mut h);
                (t.bold, t.italic, t.accent.is_some()).hash(&mut h);
                for f in [
                    t.size,
                    t.line_height,
                    t.letter_spacing,
                    t.padding,
                    t.decor_scale,
                    e.w,
                ] {
                    f.to_bits().hash(&mut h);
                }
                crate::fonts::is_active(&t.font).hash(&mut h);
                let key = h.finish();
                // Garder la hauteur naturelle, même quand une cellule voisine est plus haute.
                let bh = match cache.get(&e.id) {
                    Some(&(old, bh)) if old == key => bh,
                    _ => {
                        let bh = crate::flow::measure(p, e);
                        cache.insert(e.id, (key, bh));
                        bh
                    }
                };
                if let (Some(g), Some(row)) = (e.group, e.table_row) {
                    let entry = rows.entry((g, row)).or_default();
                    entry.0 = entry.0.max(bh);
                    entry.1.push(i);
                } else if (e.h - bh).abs() > 0.25 {
                    e.h = bh;
                }
            }
        }
        let mut previous = None;
        let mut y = 0.0;
        for ((group, _), (height, cells)) in rows {
            if previous != Some(group) {
                y = page.elements[cells[0]].y;
                previous = Some(group);
            }
            let gap = match &page.elements[cells[0]].kind {
                Kind::Text(t) => 2.0 * t.decor_scale,
                _ => 2.0,
            };
            for i in cells {
                page.elements[i].y = y;
                page.elements[i].h = height;
            }
            y += height + gap;
        }
    }
}

/// Circuits, programmes et frises : la hauteur suit le contenu (à largeur donnée).
pub fn sync_block_heights(doc: &mut Document, code_editing: Option<u64>) {
    for page in &mut doc.pages {
        for e in &mut page.elements {
            let h = match &e.kind {
                Kind::Circuit(c) => crate::ui::circuit::hauteur(c, e.w),
                Kind::Code(c) => crate::ui::code::hauteur(c, e.w, code_editing == Some(e.id)),
                Kind::Frise(f) => crate::frise::hauteur(f, e.w),
                Kind::Science(s) => s.hauteur(e.w),
                _ => continue,
            };
            if h.is_finite() && (e.h - h).abs() > 0.25 {
                e.h = h;
            }
        }
    }
}

pub fn page_size_vec(doc: &Document) -> Vec2 {
    vec2(doc.width, doc.height)
}

#[cfg(test)]
#[test]
fn shape_tessellation_keeps_sharp_strokes_close_to_the_frame() {
    use crate::model::ShapeKind;
    use egui::epaint::Primitive;

    let ctx = egui::Context::default();
    for (kind, w, h) in [
        (ShapeKind::Heart, 97., 84.),
        (ShapeKind::Star, 180., 180.),
        (ShapeKind::Triangle, 8., 500.),
        (ShapeKind::Diamond, 500., 8.),
    ] {
        let mut e = crate::ui::presets::shape(kind);
        e.w = w;
        e.h = h;
        let Kind::Shape(s) = &mut e.kind else {
            unreachable!()
        };
        s.stroke = Some(Rgba::hex(0));
        s.stroke_width = 6.;
        s.options.points = 24;
        s.options.depth = 5;
        s.options.position = 5;
        let Kind::Shape(s) = &e.kind else {
            unreachable!()
        };
        for zoom in [0.25, 1., 3.] {
            let view = View {
                origin: pos2(60., 60.),
                zoom,
            };
            let mut output = ctx.run_ui(Default::default(), |ui| {
                paint_shape(ui.painter(), &e, view, s);
            });
            output.textures_delta.clear();
            let meshes = ctx.tessellate(output.shapes, output.pixels_per_point);
            let limit = view.rect(e.rect()).expand(s.stroke_width * zoom + 2.);
            let mut count = 0;
            for primitive in meshes {
                if let Primitive::Mesh(mesh) = primitive.primitive {
                    for v in mesh.vertices {
                        count += 1;
                        assert!(
                            limit.contains(v.pos),
                            "{kind:?} ×{zoom} {:?} outside {limit:?}",
                            v.pos
                        );
                    }
                }
            }
            assert!(count > 0);
        }
    }
}
