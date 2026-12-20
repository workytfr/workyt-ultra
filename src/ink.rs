//! Écriture et dessin à main levée (mode Stylet) : un trait par élément, avec la pression du
//! stylet de la tablette graphique (ou, à la souris, une pression simulée par la vitesse).
//!
//! Les points sont rangés en coordonnées relatives au cadre de l'élément (0..1) : on peut
//! déplacer et agrandir un trait comme n'importe quel élément.

use crate::model::Rgba;
use egui::{pos2, Color32, Painter, Pos2, Shape, Stroke};
use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Pen {
    /// Stylo : épaisseur selon la pression.
    #[default]
    Pen,
    /// Surligneur : large, translucide, à bout plat, sous le texte.
    Highlighter,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct InkProps {
    pub pen: Pen,
    pub color: Rgba,
    /// Épaisseur de base (unités de page) à la taille d'origine.
    pub width: f32,
    /// Points : x, y relatifs au cadre (0..1), pression (0..1).
    pub pts: Vec<[f32; 3]>,
    /// Taille du cadre à la création : l'épaisseur suit les agrandissements.
    pub base: [f32; 2],
}

impl InkProps {
    pub fn opacity(&self) -> f32 {
        match self.pen {
            Pen::Pen => 1.0,
            Pen::Highlighter => 0.38,
        }
    }
    /// Facteur d'épaisseur quand le cadre a été agrandi ou réduit.
    fn scale(&self, w: f32, h: f32) -> f32 {
        let sx = w / self.base[0].max(1e-3);
        let sy = h / self.base[1].max(1e-3);
        (sx * sy).abs().sqrt().max(0.05)
    }
    fn radius(&self, pressure: f32) -> f32 {
        match self.pen {
            // Même un effleurement laisse un trait lisible.
            Pen::Pen => self.width * (0.35 + 0.75 * pressure.clamp(0.0, 1.0)) * 0.5,
            Pen::Highlighter => self.width * 0.5,
        }
    }
}

/// Un trait terminé : lissage léger, points serrés retirés, cadre calculé.
/// `pts` en coordonnées de page. Rend (x, y, largeur, hauteur, props).
pub fn finish(
    raw: &[[f32; 3]],
    pen: Pen,
    color: Rgba,
    width: f32,
) -> Option<(f32, f32, f32, f32, InkProps)> {
    if raw.is_empty() {
        return None;
    }
    // Lissage : moyenne glissante sur 3 points (les extrémités restent en place).
    let mut pts: Vec<[f32; 3]> = raw.to_vec();
    if pts.len() > 3 {
        for _ in 0..2 {
            let prev = pts.clone();
            for i in 1..prev.len() - 1 {
                for k in 0..3 {
                    pts[i][k] = (prev[i - 1][k] + 2.0 * prev[i][k] + prev[i + 1][k]) / 4.0;
                }
            }
        }
    }
    // Points à moins d'un demi-point du précédent : inutiles.
    let mut kept: Vec<[f32; 3]> = Vec::with_capacity(pts.len());
    for p in pts {
        if kept
            .last()
            .is_none_or(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > 0.5)
        {
            kept.push(p);
        }
    }
    if pen == Pen::Highlighter {
        // Le surligneur garde une épaisseur constante.
        for p in &mut kept {
            p[2] = 1.0;
        }
    }
    let pad = width * 0.6 + 1.0;
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in &kept {
        x0 = x0.min(p[0]);
        y0 = y0.min(p[1]);
        x1 = x1.max(p[0]);
        y1 = y1.max(p[1]);
    }
    let (x, y) = (x0 - pad, y0 - pad);
    let (w, h) = (x1 - x0 + 2.0 * pad, y1 - y0 + 2.0 * pad);
    let rel = kept
        .iter()
        .map(|p| [(p[0] - x) / w, (p[1] - y) / h, p[2]])
        .collect();
    Some((
        x,
        y,
        w,
        h,
        InkProps {
            pen,
            color,
            width,
            pts: rel,
            base: [w, h],
        },
    ))
}

/// Morceaux d'épaisseur constante : (épaisseur, points). Les épaisseurs sont arrondies au
/// quart de point pour regrouper les segments (moins de formes, rendu identique).
fn runs(ink: &InkProps, pts: &[(Pos2, f32)], unit: f32) -> Vec<(f32, Vec<Pos2>)> {
    let mut out: Vec<(f32, Vec<Pos2>)> = Vec::new();
    for (i, (p, pressure)) in pts.iter().enumerate() {
        let w = (ink.radius(*pressure) * 2.0 * unit * 4.0).round() / 4.0;
        match out.last_mut() {
            Some((lw, run)) if (*lw - w).abs() < 0.01 => run.push(*p),
            _ => {
                let mut run = Vec::new();
                if i > 0 {
                    run.push(pts[i - 1].0);
                }
                run.push(*p);
                out.push((w.max(0.3), run));
            }
        }
    }
    out
}

/// Dessin à l'écran. `to_screen` passe des coordonnées relatives (0..1) à l'écran ;
/// `unit` : pixels d'écran par unité de page.
pub fn paint(
    p: &Painter,
    ink: &InkProps,
    w: f32,
    h: f32,
    unit: f32,
    alpha: f32,
    to_screen: impl Fn(f32, f32) -> Pos2,
) {
    let k = ink.scale(w, h);
    let pts: Vec<(Pos2, f32)> = ink
        .pts
        .iter()
        .map(|q| (to_screen(q[0], q[1]), q[2]))
        .collect();
    paint_points(p, ink, &pts, unit * k, alpha);
}

/// Dessin d'un trait en coordonnées d'écran (aussi pour le trait en cours).
pub fn paint_points(p: &Painter, ink: &InkProps, pts: &[(Pos2, f32)], unit: f32, alpha: f32) {
    let c = ink.color.to_egui();
    let col =
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (255.0 * ink.opacity() * alpha) as u8);
    if pts.len() == 1 {
        p.circle_filled(pts[0].0, ink.radius(pts[0].1) * unit, col);
        return;
    }
    if ink.pen == Pen::Highlighter {
        // Un seul tracé : pas de surépaisseur aux jointures d'un trait translucide.
        let line: Vec<Pos2> = pts.iter().map(|q| q.0).collect();
        p.add(Shape::line(line, Stroke::new(ink.width * unit, col)));
        return;
    }
    let all = runs(ink, pts, unit);
    for (w, run) in &all {
        if run.len() >= 2 {
            p.add(Shape::line(run.clone(), Stroke::new(*w, col)));
        }
        // Bouts arrondis et jointures sans cassure.
        if let Some(first) = run.first() {
            p.circle_filled(*first, w * 0.5, col);
        }
    }
    if let (Some((w, run)), Some(last)) = (all.last(), pts.last()) {
        let _ = run;
        p.circle_filled(last.0, w * 0.5, col);
    }
}

/// Le trait en SVG, en coordonnées de page (export PDF / PNG).
pub fn svg(s: &mut String, ink: &InkProps, x: f32, y: f32, w: f32, h: f32) {
    let k = ink.scale(w, h);
    let c = ink.color;
    let hex = format!("#{:02X}{:02X}{:02X}", c.0[0], c.0[1], c.0[2]);
    let pts: Vec<(Pos2, f32)> = ink
        .pts
        .iter()
        .map(|q| (pos2(x + q[0] * w, y + q[1] * h), q[2]))
        .collect();
    let pl = |run: &[Pos2]| {
        run.iter()
            .map(|q| format!("{:.2},{:.2}", q.x, q.y))
            .collect::<Vec<_>>()
            .join(" ")
    };
    if ink.pen == Pen::Highlighter {
        let line: Vec<Pos2> = pts.iter().map(|q| q.0).collect();
        let _ = write!(
            s,
            r#"<polyline points="{}" fill="none" stroke="{hex}" stroke-opacity="{:.2}" stroke-width="{:.2}" stroke-linecap="butt" stroke-linejoin="round"/>"#,
            pl(&line),
            ink.opacity(),
            ink.width * k
        );
        return;
    }
    if pts.len() == 1 {
        let _ = write!(
            s,
            r#"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{hex}"/>"#,
            pts[0].0.x,
            pts[0].0.y,
            ink.radius(pts[0].1) * k
        );
        return;
    }
    for (wd, run) in runs(ink, &pts, k) {
        if run.len() >= 2 {
            let _ = write!(
                s,
                r#"<polyline points="{}" fill="none" stroke="{hex}" stroke-width="{wd:.2}" stroke-linecap="round" stroke-linejoin="round"/>"#,
                pl(&run)
            );
        }
    }
}

/// Le trait passe-t-il à moins de `r` (unités de page) du point ? Pour la gomme.
pub fn touches(ink: &InkProps, x: f32, y: f32, w: f32, h: f32, at: Pos2, r: f32) -> bool {
    let k = ink.scale(w, h);
    let pts: Vec<Pos2> = ink
        .pts
        .iter()
        .map(|q| pos2(x + q[0] * w, y + q[1] * h))
        .collect();
    let reach = r + ink.width * k * 0.5;
    if pts.len() == 1 {
        return pts[0].distance(at) <= reach;
    }
    pts.windows(2).any(|s| {
        let (a, b) = (s[0], s[1]);
        let ab = b - a;
        let t = ((at - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0.0, 1.0);
        (a + ab * t).distance(at) <= reach
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stroke_keeps_its_shape_and_box() {
        let raw: Vec<[f32; 3]> = (0..50)
            .map(|i| {
                [
                    100.0 + i as f32 * 2.0,
                    200.0 + (i as f32 * 0.2).sin() * 10.0,
                    0.5,
                ]
            })
            .collect();
        let (x, y, w, h, ink) = finish(&raw, Pen::Pen, Rgba::hex(0x1A1512), 3.0).unwrap();
        assert!(x < 100.0 && y < 191.0 && x + w > 198.0 && y + h > 209.0);
        assert!(ink
            .pts
            .iter()
            .all(|p| (0.0..=1.0).contains(&p[0]) && (0.0..=1.0).contains(&p[1])));
        assert!(touches(
            &ink,
            x,
            y,
            w,
            h,
            pos2(150.0, 200.0 + (25.0f32 * 0.2).sin() * 10.0),
            2.0
        ));
        assert!(!touches(&ink, x, y, w, h, pos2(150.0, 260.0), 2.0));
        let mut s = String::new();
        svg(&mut s, &ink, x, y, w, h);
        assert!(s.contains("<polyline"));
    }

    #[test]
    fn a_dot_is_a_stroke_too() {
        let (_, _, w, h, ink) = finish(&[[10.0, 10.0, 1.0]], Pen::Pen, Rgba::hex(0), 4.0).unwrap();
        assert!(w > 0.0 && h > 0.0 && ink.pts.len() == 1);
    }
}
