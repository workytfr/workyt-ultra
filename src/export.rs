//! Export : chaque page devient un SVG fidèle à l'écran (positions de glyphes comprises),
//! rendu par resvg en PNG ou assemblé en PDF. Le travail lourd tourne hors de l'interface.

use crate::art;
use crate::fonts;
use crate::geom;
use crate::model::{Document, Element, Kind, Page, Paper, MM};
use crate::pdf;
use crate::storage;
use crate::text::{self, Mode};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use egui::{pos2, Painter, Pos2};
use resvg::{tiny_skia, usvg};
use std::fmt::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Pdf,
    /// Fiche « à trous » : les éléments à cacher deviennent des cadres vides.
    PdfHoles,
    Png,
}

#[derive(Clone, Default)]
pub enum Status {
    #[default]
    Idle,
    Running(String),
    Done(String),
    Failed(String),
}

pub type Shared = Arc<Mutex<Status>>;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn color(c: crate::model::Rgba) -> String {
    let [r, g, b, _] = c.0;
    format!("#{r:02x}{g:02x}{b:02x}")
}
fn opacity(c: crate::model::Rgba) -> f32 {
    c.0[3] as f32 / 255.0
}

fn path_d(pts: &[Pos2], ox: f32, oy: f32) -> String {
    let mut d = String::new();
    for (i, p) in pts.iter().enumerate() {
        let _ = write!(
            d,
            "{}{:.2} {:.2} ",
            if i == 0 { "M" } else { "L" },
            p.x + ox,
            p.y + oy
        );
    }
    d.push('Z');
    d
}

/// Construit le SVG d'une page (sur le fil de l'interface : il faut les polices d'egui).
pub fn page_svg(painter: &Painter, doc: &Document, page: &Page, holes: bool) -> String {
    page_svg_with(painter, doc, page, holes, false)
}

/// SVG d'une page pour la lecture sur Workyt (voir `web.rs`). Le dessin est le même qu'à
/// l'export ; s'y ajoutent des repères que le site rend interactifs :
/// - `data-wk-id` sur chaque élément ;
/// - `.wk-cache` : le cache « ? » d'un élément à révéler (ou d'un cache posé à la main) ;
/// - `.wk-trou` : un passage surligné d'un bloc « à trous », avec son `.wk-trou-cache` ;
/// - `.wk-carte` / `.wk-lieu` : les régions, zones, flèches et lieux nommés d'une carte ;
/// - `.wk-nom` : les noms écrits sur une carte (masqués pendant le jeu de la carte).
/// Les images restent dans `images` du .wkt : `href="wkimg:<clé>"` les désigne.
pub fn page_svg_web(painter: &Painter, doc: &Document, page: &Page) -> String {
    page_svg_with(painter, doc, page, false, true)
}

fn page_svg_with(painter: &Painter, doc: &Document, page: &Page, holes: bool, web: bool) -> String {
    let (w, h) = (doc.width, doc.height);
    let mut s = String::with_capacity(16 * 1024);
    let _ = write!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#
    );
    let _ = write!(
        s,
        r#"<rect width="{w}" height="{h}" fill="{}"/>"#,
        color(page.background)
    );
    paper_svg(&mut s, page.paper, w, h);
    for e in &page.elements {
        if !e.mask && (!holes || !e.quiz || e.hides_highlights()) {
            element_svg(&mut s, painter, doc, e, holes, web);
        }
    }
    if web {
        for e in page
            .elements
            .iter()
            .filter(|e| e.quiz && !e.hides_highlights())
        {
            let b = if e.mask {
                e.bounds()
            } else {
                e.bounds().expand(4.0)
            };
            let radius = if e.mask { 0 } else { 10 };
            let q = (b.height().min(b.width()) * 0.45).clamp(12.0, 44.0);
            let _ = write!(
                s,
                r##"<g class="wk-cache" data-wk-for="{}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{radius}"/><text x="{:.1}" y="{:.1}" font-size="{q:.1}" text-anchor="middle">?</text></g>"##,
                e.id,
                b.min.x,
                b.min.y,
                b.width(),
                b.height(),
                b.center().x,
                b.center().y + q * 0.35
            );
        }
    }
    if holes {
        for e in page
            .elements
            .iter()
            .filter(|e| e.quiz && !e.hides_highlights())
        {
            let b = if e.mask {
                e.bounds()
            } else {
                e.bounds().expand(4.0)
            };
            let radius = if e.mask { 0 } else { 10 };
            let _ = write!(
                s,
                r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{radius}" fill="#fffaf5" stroke="#ffb547" stroke-width="1.5" stroke-dasharray="6 5"/>"##,
                b.min.x,
                b.min.y,
                b.width(),
                b.height()
            );
        }
    }
    s.push_str("</svg>");
    s
}

fn paper_svg(s: &mut String, paper: Paper, w: f32, h: f32) {
    let light = r##"stroke="#6ea0d2" stroke-opacity="0.27" stroke-width="0.6""##;
    let strong = r##"stroke="#5a87c3" stroke-opacity="0.47" stroke-width="1""##;
    let margin = r##"stroke="#e5484d" stroke-opacity="0.6" stroke-width="1.2""##;
    let hl = |s: &mut String, y: f32, st: &str| {
        let _ = write!(s, r#"<line x1="0" y1="{y:.2}" x2="{w}" y2="{y:.2}" {st}/>"#);
    };
    let vl = |s: &mut String, x: f32, st: &str| {
        let _ = write!(s, r#"<line x1="{x:.2}" y1="0" x2="{x:.2}" y2="{h}" {st}/>"#);
    };
    match paper {
        Paper::Blank => {}
        Paper::Seyes => {
            let mut y = 20.0 * MM;
            let mut i = 0;
            while y < h {
                hl(s, y, if i % 4 == 0 { strong } else { light });
                y += 2.0 * MM;
                i += 1;
            }
            let mut x = 32.0 * MM;
            while x < w {
                vl(s, x, light);
                x += 8.0 * MM;
            }
            vl(s, 32.0 * MM, margin);
        }
        Paper::Grid => {
            let st = 5.0 * MM;
            let mut y = st;
            while y < h {
                hl(s, y, light);
                y += st;
            }
            let mut x = st;
            while x < w {
                vl(s, x, light);
                x += st;
            }
        }
        Paper::Lines => {
            let mut y = 24.0 * MM;
            while y < h - 8.0 * MM {
                hl(s, y, strong);
                y += 8.0 * MM;
            }
            vl(s, 25.0 * MM, margin);
        }
        Paper::Dots => {
            let st = 5.0 * MM;
            let mut y = st;
            while y < h {
                let mut x = st;
                while x < w {
                    let _ = write!(
                        s,
                        r##"<circle cx="{x:.2}" cy="{y:.2}" r="0.9" fill="#5a87c3" fill-opacity="0.47"/>"##
                    );
                    x += st;
                }
                y += st;
            }
        }
    }
}

fn element_svg(
    s: &mut String,
    painter: &Painter,
    doc: &Document,
    e: &Element,
    holes: bool,
    web: bool,
) {
    let c = e.center();
    let _ = write!(s, r#"<g opacity="{:.3}""#, e.opacity.clamp(0.0, 1.0));
    if web {
        // Type et cadre de l'élément : le site s'en sert pour l'ouvrir en grand.
        let kind = match &e.kind {
            Kind::Text(_) => "texte",
            Kind::Shape(_) => "forme",
            Kind::Line(_) => "trait",
            Kind::Art(_) => "dessin",
            Kind::Image(_) => "image",
            Kind::Math(_) => "formule",
            Kind::Map(_) => "carte",
            Kind::Ink(_) => "stylet",
            Kind::Circuit(_) => "circuit",
            Kind::Code(_) => "code",
            Kind::Frise(_) => "frise",
            Kind::Geometry(_) => "geometrie",
            Kind::Science(_) => "science",
        };
        let b = e.bounds();
        let _ = write!(
            s,
            r#" data-wk-id="{}" data-wk-kind="{kind}" data-wk-box="{:.1} {:.1} {:.1} {:.1}""#,
            e.id,
            b.min.x,
            b.min.y,
            b.width(),
            b.height()
        );
    }
    if e.rotation != 0.0 && !e.is_line() {
        let _ = write!(
            s,
            r#" transform="rotate({:.3} {:.2} {:.2})""#,
            e.rotation, c.x, c.y
        );
    }
    s.push('>');
    match &e.kind {
        Kind::Shape(sh) => {
            let outline = geom::shape_outline(sh, e.w, e.h);
            let d = if sh.shape == crate::model::ShapeKind::Pen {
                sh.options
                    .path
                    .as_ref()
                    .map(|p| p.svg_path(e, sh))
                    .unwrap_or_default()
            } else {
                path_d(&outline, e.x, e.y)
            };
            if !sh.open_path() && sh.options.shadow > 0. && sh.fill.is_some() {
                let v = egui::emath::Rot2::from_angle(-e.rotation.to_radians())
                    * egui::vec2(0.6, 1.)
                    * sh.options.shadow;
                let _ = write!(
                    s,
                    r#"<path d="{d}" fill="black" fill-opacity="0.17647" transform="translate({} {})"/>"#,
                    v.x, v.y
                );
            }
            let fill = sh
                .fill
                .map(|f| format!(r#"fill="{}" fill-opacity="{:.3}""#, color(f), opacity(f)))
                .unwrap_or_else(|| "fill=\"none\"".into());
            let fill = if let (Some(start), Some(end)) = (sh.fill, sh.options.gradient) {
                let (a, b) = geom::gradient_axis(e.w, e.h, sh.options.angle);
                let id = e.id;
                let _ = write!(
                    s,
                    r#"<defs><linearGradient id="grad{id}" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}"><stop offset="0" stop-color="{}" stop-opacity="{}"/><stop offset="1" stop-color="{}" stop-opacity="{}"/></linearGradient></defs>"#,
                    e.x + a.x,
                    e.y + a.y,
                    e.x + b.x,
                    e.y + b.y,
                    color(start),
                    opacity(start),
                    color(end),
                    opacity(end)
                );
                format!(r#"fill="url(#grad{id})""#)
            } else {
                fill
            };
            let stroke = sh
                .stroke
                .map(|st| {
                    let dash = if sh.dashed { let [a,b]=sh.safe_dash_pattern(&outline); format!(r#" stroke-dasharray="{a} {b}""#) } else { String::new() };
                    format!(r#"stroke="{}" stroke-opacity="{:.3}" stroke-width="{}" stroke-linejoin="round"{dash}"#, color(st), opacity(st), sh.stroke_width)
                })
                .unwrap_or_default();
            let fill = if sh.open_path() {
                "fill=\"none\"".to_string()
            } else {
                fill
            };
            let _ = write!(s, r#"<path d="{d}" {fill} {stroke}/>"#);
        }
        Kind::Line(l) => {
            let a = pos2(e.x, e.y);
            let b = pos2(e.x + e.w, e.y + e.h);
            let len = (b - a).length();
            let shorten =
                |from: Pos2, tip: Pos2| tip - (tip - from).normalized() * (l.width * 2.4).max(6.0);
            let a2 = if l.arrow_start && len > 1.0 {
                shorten(b, a)
            } else {
                a
            };
            let b2 = if l.arrow_end && len > 1.0 {
                shorten(a, b)
            } else {
                b
            };
            let dash = if l.dashed {
                format!(
                    r#" stroke-dasharray="{:.1} {:.1}""#,
                    l.width * 3.0 + 3.0,
                    (l.width * 3.0 + 3.0) * 0.7
                )
            } else {
                String::new()
            };
            let _ = write!(
                s,
                r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{}" stroke-opacity="{:.3}" stroke-width="{}"{dash}/>"#,
                a2.x,
                a2.y,
                b2.x,
                b2.y,
                color(l.color),
                opacity(l.color),
                l.width
            );
            for (on, from, tip) in [(l.arrow_end, a, b), (l.arrow_start, b, a)] {
                if on && len > 1.0 {
                    let pts = geom::arrow_head(from, tip, l.width);
                    let _ = write!(
                        s,
                        r#"<path d="{}" fill="{}" fill-opacity="{:.3}"/>"#,
                        path_d(&pts, 0.0, 0.0),
                        color(l.color),
                        opacity(l.color)
                    );
                }
            }
        }
        Kind::Art(a) => {
            if let Some(svg) = art::svg_text(a.source, &a.id, a.tint) {
                let flip = if a.flip {
                    format!(
                        r#" transform="translate({:.2} 0) scale(-1 1)""#,
                        2.0 * e.x + e.w
                    )
                } else {
                    String::new()
                };
                let _ = write!(
                    s,
                    r#"<image x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" preserveAspectRatio="none"{flip} xlink:href="data:image/svg+xml;base64,{}"/>"#,
                    e.x,
                    e.y,
                    e.w,
                    e.h,
                    B64.encode(svg.as_bytes())
                );
            }
        }
        Kind::Image(img) => {
            if web && doc.images.contains_key(&img.image) {
                let _ = write!(
                    s,
                    r#"<image x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" preserveAspectRatio="none" xlink:href="wkimg:{}"/>"#,
                    e.x,
                    e.y,
                    e.w,
                    e.h,
                    esc(&img.image)
                );
            } else if let Some(data) = doc.images.get(&img.image) {
                let _ = write!(
                    s,
                    r#"<image x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" preserveAspectRatio="none" xlink:href="data:{};base64,{}"/>"#,
                    e.x,
                    e.y,
                    e.w,
                    e.h,
                    esc(&data.mime),
                    data.data
                );
            }
        }
        Kind::Ink(k) => crate::ink::svg(s, k, e.x, e.y, e.w, e.h),
        Kind::Map(m) => {
            let _ = write!(
                s,
                r#"<svg x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" viewBox="0 0 {:.2} {:.2}">"#,
                e.x, e.y, e.w, e.h, e.w, e.h
            );
            crate::carte::body(s, m, e.w, e.h, e.id);
            if web {
                crate::carte::hits(s, m, e.w, e.h);
            }
            s.push_str("</svg>");
        }
        Kind::Geometry(g) => {
            let _ = write!(
                s,
                r#"<g transform="translate({} {})">{}</g>"#,
                e.x,
                e.y,
                g.svg(e.w, e.h)
            );
        }
        Kind::Circuit(c) => {
            let _ = write!(
                s,
                r#"<svg x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" viewBox="0 0 {:.2} {:.2}">"#,
                e.x, e.y, e.w, e.h, e.w, e.h
            );
            crate::ui::circuit::body(s, c, e.w, e.h);
            s.push_str("</svg>");
        }
        Kind::Science(sc) => {
            let _ = write!(
                s,
                r#"<svg x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" viewBox="0 0 {:.2} {:.2}">"#,
                e.x, e.y, e.w, e.h, e.w, e.h
            );
            s.push_str(&sc.svg_body(e.w, e.h));
            s.push_str("</svg>");
        }
        Kind::Code(c) => {
            let _ = write!(
                s,
                r#"<svg x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" viewBox="0 0 {:.2} {:.2}">"#,
                e.x, e.y, e.w, e.h, e.w, e.h
            );
            crate::ui::code::body(s, c, e.w, e.h, e.id, crate::ui::code::Opts::default());
            s.push_str("</svg>");
        }
        Kind::Frise(f) => {
            let _ = write!(
                s,
                r#"<svg x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" viewBox="0 0 {:.2} {:.2}">"#,
                e.x, e.y, e.w, e.h, e.w, e.h
            );
            crate::frise::body(s, f, e.w, e.h, e.id, &doc.images);
            s.push_str("</svg>");
        }
        Kind::Text(t) => text_svg(
            s,
            painter,
            e,
            t,
            holes && e.hides_highlights(),
            web && e.hides_highlights(),
        ),
        Kind::Math(m) => {
            let (b, origin, k) = crate::math::layout::fit(painter, m, e);
            crate::math::layout::svg(s, &b, origin, k, &color(m.color));
        }
    }
    s.push_str("</g>");
}

fn text_svg(
    s: &mut String,
    painter: &Painter,
    e: &Element,
    t: &crate::model::TextProps,
    cloze: bool,
    trous: bool,
) {
    let k = t.decor_scale;
    let border = 1.5 * k;
    if let Some(f) = t.fill {
        let d = path_d(&geom::rounded_rect(e.w, e.h, t.radius), e.x, e.y);
        let stroke = t
            .stroke
            .map(|st| format!(r#" stroke="{}" stroke-width="{border}""#, color(st)))
            .unwrap_or_default();
        let _ = write!(
            s,
            r#"<path d="{d}" fill="{}" fill-opacity="{:.3}"{stroke}/>"#,
            color(f),
            opacity(f)
        );
    } else if let Some(st) = t.stroke {
        let d = path_d(&geom::rounded_rect(e.w, e.h, t.radius), e.x, e.y);
        let _ = write!(
            s,
            r#"<path d="{d}" fill="none" stroke="{}" stroke-width="{border}"/>"#,
            color(st)
        );
    }
    if let Some(acc) = t.accent {
        let off = t.radius.min(8.0 * k) * 0.5;
        let d = path_d(
            &geom::rounded_rect(5.0 * k, (e.h - 2.0 * off).max(4.0 * k), 2.5 * k),
            e.x,
            e.y + off,
        );
        let _ = write!(s, r#"<path d="{d}" fill="{}"/>"#, color(acc));
    }
    if let Some(label) = t.label.as_deref().filter(|l| !l.is_empty()) {
        let col = t.accent.or(t.stroke).unwrap_or(t.color);
        let galley = painter.layout_job(text::label_job(label, k, col.to_egui()));
        let origin = pos2(e.x + t.inner_left(), e.y + t.padding.max(4.0 * k));
        glyphs_svg(
            s,
            &galley,
            origin,
            &[(
                0..galley.job.text.len(),
                text::Style {
                    bold: true,
                    ..Default::default()
                },
                false,
            )],
            "Montserrat",
            true,
            col,
            col,
            text::LABEL_SIZE * k,
            k,
            false,
            false,
        );
    }
    let lay = text::layout(painter, t, e.w, 1.0, Mode::Display);
    let origin = pos2(
        e.x + t.inner_left() + lay.anchor_dx,
        e.y + t.padding + t.label_height(),
    );
    glyphs_svg(
        s,
        &lay.galley,
        origin,
        &lay.sections,
        &t.font,
        t.bold,
        t.color,
        t.mark,
        t.size,
        k,
        cloze,
        trous,
    );
}

/// Écrit chaque morceau de texte avec la position exacte de chaque glyphe (x="…").
#[allow(clippy::too_many_arguments)]
fn glyphs_svg(
    s: &mut String,
    galley: &egui::Galley,
    origin: Pos2,
    sections: &[(std::ops::Range<usize>, text::Style, bool)],
    font: &str,
    base_bold: bool,
    base_color: crate::model::Rgba,
    mark: crate::model::Rgba,
    size: f32,
    decor_scale: f32,
    cloze: bool,
    trous: bool,
) {
    let job_text = &galley.job.text;
    let char_bytes: Vec<usize> = job_text.char_indices().map(|(b, _)| b).collect();
    let section_of = |ci: usize| -> usize {
        char_bytes
            .get(ci)
            .and_then(|b| sections.iter().position(|(r, _, _)| r.contains(b)))
            .unwrap_or(0)
    };
    let mut ci = 0usize;
    let cursive = font == "Playwrite FR Moderne";
    for row in &galley.rows {
        // Regroupe les glyphes de la rangée par section (même style).
        let mut runs: Vec<(usize, Vec<&egui::epaint::text::Glyph>)> = Vec::new();
        for g in &row.row.glyphs {
            // Playwrite dessine plusieurs glyphes par lettre, notamment aux liaisons.
            // egui attribue à chaque glyphe la lettre du groupe typographique.
            // Ne pas réécrire cette lettre pour chaque liaison.
            if cursive
                && !char_bytes
                    .get(ci)
                    .is_some_and(|&b| job_text[b..].starts_with(g.chr))
                && runs
                    .last()
                    .and_then(|(_, run)| run.last())
                    .is_some_and(|prev| prev.chr == g.chr)
            {
                continue;
            }
            let sec = section_of(ci);
            match runs.last_mut() {
                Some((s0, v)) if *s0 == sec => v.push(g),
                _ => runs.push((sec, vec![g])),
            }
            ci += 1;
        }
        if row.ends_with_newline {
            ci += 1;
        }
        for (sec, glyphs) in runs {
            let style = sections.get(sec).map(|x| x.1).unwrap_or_default();
            let bold = base_bold || style.bold;
            let col = if style.accent {
                crate::model::Rgba::from_egui(text::accent_color())
            } else {
                base_color
            };
            let first = glyphs[0];
            let last = glyphs[glyphs.len() - 1];
            let x0 = origin.x + row.pos.x + first.pos.x;
            let x1 = origin.x + row.pos.x + last.pos.x + last.advance_width;
            let baseline = origin.y + row.pos.y + first.pos.y;
            if style.highlight && cloze {
                let y = baseline + size * 0.15;
                let _ = write!(
                    s,
                    r##"<line x1="{x0:.2}" x2="{x1:.2}" y1="{y:.2}" y2="{y:.2}" stroke="#c24a0a" stroke-width="1.3"/>"##
                );
                continue;
            }
            // Lecture web d'un bloc à trous : le passage et son cache vont ensemble.
            let trou = style.highlight && trous;
            if trou {
                s.push_str(r#"<g class="wk-trou">"#);
            }
            if style.highlight {
                let top = origin.y + row.pos.y;
                let _ = write!(
                    s,
                    r#"<rect x="{x0:.2}" y="{top:.2}" width="{:.2}" height="{:.2}" fill="{}"/>"#,
                    x1 - x0,
                    row.row.size.y,
                    color(mark)
                );
            }
            let close_trou = |s: &mut String| {
                if trou {
                    let top = origin.y + row.pos.y;
                    let _ = write!(
                        s,
                        r#"<rect class="wk-trou-cache" x="{:.2}" y="{top:.2}" width="{:.2}" height="{:.2}" rx="3"/></g>"#,
                        x0 - 1.0,
                        x1 - x0 + 2.0,
                        row.row.size.y
                    );
                }
            };
            let content: String = glyphs.iter().map(|g| g.chr).collect();
            if content.trim().is_empty() && !style.underline {
                close_trou(s);
                continue;
            }
            let weight = if bold && fonts::has_bold(font) {
                700
            } else {
                400
            };
            // Une ligature (fi, fl…) a une seule avance et des glyphes de
            // continuation sans largeur. Imposer un x par lettre superpose alors
            // la dernière lettre à la suivante. Laisser SVG façonner ce passage.
            let xs = if cursive || glyphs.iter().any(|g| g.advance_width == 0.) {
                format!("{x0:.2}")
            } else {
                glyphs
                    .iter()
                    .map(|g| format!("{:.2}", origin.x + row.pos.x + g.pos.x))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let _ = write!(
                s,
                r#"<text xml:space="preserve" x="{xs}" y="{baseline:.2}" font-family="'{}', Montserrat, Andika, sans-serif" font-size="{size}" font-weight="{weight}" fill="{}">{}</text>"#,
                esc(font),
                color(col),
                esc(&content)
            );
            let lw = (size * 0.07).max(decor_scale);
            if style.underline {
                let y = baseline + size * 0.12;
                let _ = write!(
                    s,
                    r#"<line x1="{x0:.2}" y1="{y:.2}" x2="{x1:.2}" y2="{y:.2}" stroke="{}" stroke-width="{lw:.2}"/>"#,
                    color(col)
                );
            }
            if style.strike {
                let y = baseline - size * 0.3;
                let _ = write!(
                    s,
                    r#"<line x1="{x0:.2}" y1="{y:.2}" x2="{x1:.2}" y2="{y:.2}" stroke="{}" stroke-width="{lw:.2}"/>"#,
                    color(col)
                );
            }
            close_trou(s);
        }
    }
}

/// Rend un SVG de page en pixels (fond opaque).
pub fn rasterize(
    svg: &str,
    scale: f32,
    db: &Arc<usvg::fontdb::Database>,
) -> Result<tiny_skia::Pixmap, String> {
    let db = db.clone();
    let resolver = usvg::FontdbResolver::new(move || db);
    let resolvers = usvg::Resolvers {
        font: &resolver,
        ..Default::default()
    };
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers)
        .map_err(|e| format!("Rendu impossible : {e}"))?;
    let size = tree.size();
    let w = (size.width() * scale).round().max(1.0) as u32;
    let h = (size.height() * scale).round().max(1.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(w, h).ok_or("Page trop grande")?;
    pixmap.fill(tiny_skia::Color::WHITE);
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap)
}

fn to_rgb(p: &tiny_skia::Pixmap) -> pdf::RgbImage {
    let mut rgb = Vec::with_capacity((p.width() * p.height() * 3) as usize);
    for px in p.pixels() {
        let c = px.demultiply();
        rgb.extend_from_slice(&[c.red(), c.green(), c.blue()]);
    }
    pdf::RgbImage {
        width: p.width(),
        height: p.height(),
        rgb,
    }
}

/// Lance l'export en arrière-plan. Les SVG sont préparés ici, le rendu ailleurs.
pub fn start(
    ctx: &egui::Context,
    painter: &Painter,
    doc: &Document,
    format: Format,
    page_index: usize,
    path: PathBuf,
    status: Shared,
) {
    let svgs: Vec<String> = match format {
        Format::Png => doc
            .pages
            .get(page_index)
            .map(|p| vec![page_svg(painter, doc, p, false)])
            .unwrap_or_default(),
        Format::Pdf => doc
            .pages
            .iter()
            .map(|p| page_svg(painter, doc, p, false))
            .collect(),
        Format::PdfHoles => doc
            .pages
            .iter()
            .map(|p| page_svg(painter, doc, p, true))
            .collect(),
    };
    let (w, h, title) = (doc.width, doc.height, doc.title.clone());
    *status.lock().unwrap() = Status::Running(if format == Format::Png {
        "Image en cours…".into()
    } else {
        format!("PDF : 0 / {}", svgs.len())
    });
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let db = fonts::export_db();
        let result = (|| -> Result<String, String> {
            match format {
                Format::Png => {
                    let pix = rasterize(&svgs[0], 300.0 / 96.0, &db)?;
                    let png = pix.encode_png().map_err(|e| e.to_string())?;
                    storage::write_atomic(&path, &png)?;
                }
                _ => {
                    let mut pages = Vec::new();
                    for (i, svg) in svgs.iter().enumerate() {
                        *status.lock().unwrap() =
                            Status::Running(format!("PDF : {} / {}", i + 1, svgs.len()));
                        ctx.request_repaint();
                        // 200 ppp : net à l'impression, fichier raisonnable.
                        pages.push(to_rgb(&rasterize(svg, 200.0 / 96.0, &db)?));
                    }
                    let to_pt = 72.0 / 96.0;
                    let bytes =
                        pdf::build_pdf(&pages, (w * to_pt) as f64, (h * to_pt) as f64, &title);
                    storage::write_atomic(&path, &bytes)?;
                }
            }
            Ok(path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default())
        })();
        *status.lock().unwrap() = match result {
            Ok(name) => Status::Done(name),
            Err(e) => Status::Failed(e),
        };
        ctx.request_repaint();
    });
}

/// Petite image de la première page (pour l'écran d'accueil et les tests).
#[allow(dead_code)]
pub fn thumbnail(svg: &str, width_px: u32, page_w: f32) -> Option<tiny_skia::Pixmap> {
    rasterize(svg, width_px as f32 / page_w, &fonts::export_db()).ok()
}
