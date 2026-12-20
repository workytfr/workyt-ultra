//! Mise en page automatique : une suite de morceaux (titres, encadrés, cartes…)
//! devient des pages A4 bien remplies. Les hauteurs sont mesurées avec le vrai moteur
//! de texte, donc rien ne se chevauche, et une nouvelle page commence quand il le faut.

use crate::model::*;
use crate::text::{self, Mode};
use crate::theme;
use crate::ui::presets;

#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Title(String),
    Subtitle(String),
    Body(String),
    Bullets(Vec<String>),
    /// Encadré de cours : « Définition », « À retenir », « Exemple », « Question »…
    Boxed {
        label: String,
        text: String,
        quiz: bool,
    },
    /// Carte mémoire : question à gauche, réponse cachée en révision à droite.
    Card {
        q: String,
        a: String,
    },
    /// Mention de la source, en petit.
    Caption(String),
    /// Formule (LaTeX), centrée.
    Math(String),
}

const MARGIN_X: f32 = 52.0;
const MARGIN_Y: f32 = 56.0;
const GAP: f32 = 14.0;

fn ink() -> Rgba {
    Rgba::hex(0x1A1512)
}

fn text_el(s: &str, font: &str, size: f32, w: f32) -> Element {
    Element::new(
        0.0,
        0.0,
        w,
        size * 1.4,
        Kind::Text(TextProps::new(s, font, size, ink())),
    )
}

fn boxed(label: &str, s: &str, w: f32, quiz: bool) -> Element {
    let preset = presets::BOXES
        .iter()
        .find(|b| b.label.eq_ignore_ascii_case(label))
        .unwrap_or(&presets::BOXES[1]);
    let mut e = presets::boxed(preset);
    if let Kind::Text(t) = &mut e.kind {
        t.text = s.to_string();
        if !presets::BOXES
            .iter()
            .any(|b| b.label.eq_ignore_ascii_case(label))
        {
            t.label = Some(label.to_string());
        }
    }
    e.w = w;
    e.quiz = quiz || preset.label == "Réponse";
    e
}

pub fn measure(painter: &egui::Painter, e: &Element) -> f32 {
    match &e.kind {
        Kind::Text(t) => {
            let lay = text::layout(painter, t, e.w, 1.0, Mode::Display);
            text::block_height(t, lay.galley.rect.height(), 1.0)
        }
        // Hauteur naturelle (réduite si la formule est plus large que la colonne).
        Kind::Math(m) => {
            let nat = crate::math::layout::natural_size(&m.src, m.size, painter);
            nat.y * (e.w / nat.x).min(1.0)
        }
        _ => e.h,
    }
}

/// Éléments d'un morceau, posés en (0, 0), largeur `w`.
pub fn piece_elements(p: &Piece, w: f32) -> Vec<Element> {
    match p {
        Piece::Title(s) => {
            let mut e = text_el(s, "Funnel Display", 34.0, w);
            if let Kind::Text(t) = &mut e.kind {
                t.line_height = 1.15;
            }
            vec![e]
        }
        Piece::Subtitle(s) => {
            let mut e = text_el(s, "Montserrat", 19.0, w);
            if let Kind::Text(t) = &mut e.kind {
                t.bold = true;
                t.color = Rgba::hex(0xC24A0A);
                t.line_height = 1.2;
            }
            vec![e]
        }
        Piece::Body(s) => {
            let mut e = text_el(s, "Montserrat", 14.0, w);
            if let Kind::Text(t) = &mut e.kind {
                t.line_height = 1.5;
            }
            vec![e]
        }
        Piece::Bullets(items) => {
            let s = items
                .iter()
                .map(|i| format!("- {}", i.trim_start_matches(['-', '*', '•', ' '])))
                .collect::<Vec<_>>()
                .join("\n");
            let mut e = text_el(&s, "Montserrat", 14.0, w);
            if let Kind::Text(t) = &mut e.kind {
                t.line_height = 1.55;
            }
            vec![e]
        }
        Piece::Boxed { label, text, quiz } => vec![boxed(label, text, w, *quiz)],
        Piece::Card { q, a } => {
            let half = (w - GAP) * 0.5;
            let mut qe = boxed("Question", q, half, false);
            let mut ae = boxed("Réponse", a, half, true);
            qe.x = 0.0;
            ae.x = half + GAP;
            vec![qe, ae]
        }
        Piece::Caption(s) => {
            let mut e = text_el(s, "Montserrat", 9.5, w);
            if let Kind::Text(t) = &mut e.kind {
                t.color = Rgba::hex(0x8C8883);
                t.italic = true;
            }
            vec![e]
        }
        Piece::Math(latex) => {
            let props = MathProps {
                src: crate::math::to_wk(&crate::math::parse(latex)),
                size: 22.0,
                color: ink(),
            };
            vec![Element::new(0.0, 0.0, w, 40.0, Kind::Math(props))]
        }
    }
}

/// Place les morceaux sur autant de pages que nécessaire.
pub fn pages(doc: &Document, painter: &egui::Painter, pieces: &[Piece]) -> Vec<Page> {
    let w = doc.width - 2.0 * MARGIN_X;
    let bottom = doc.height - MARGIN_Y;
    let mut pages = vec![Page::new(theme::PAPER_RGBA, Paper::Blank)];
    let mut y = MARGIN_Y;
    for (i, piece) in pieces.iter().enumerate() {
        let mut els = piece_elements(piece, w);
        let mut h = 0.0f32;
        for e in &mut els {
            e.h = measure(painter, e);
            h = h.max(e.h);
        }
        // Un titre ne reste jamais seul en bas de page.
        let keep_with_next =
            matches!(piece, Piece::Subtitle(_) | Piece::Title(_)) && i + 1 < pieces.len();
        let need = if keep_with_next { h + 90.0 } else { h };
        if y + need > bottom && y > MARGIN_Y + 1.0 {
            pages.push(Page::new(theme::PAPER_RGBA, Paper::Blank));
            y = MARGIN_Y;
        }
        let page = pages.last_mut().unwrap();
        for mut e in els {
            e.id = new_id();
            e.x += MARGIN_X;
            e.y = y;
            page.elements.push(e);
        }
        let extra = match piece {
            Piece::Title(_) => 10.0,
            Piece::Subtitle(_) => -4.0,
            _ => 0.0,
        };
        y += h + GAP + extra;
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_content_flows_onto_new_pages() {
        let ctx = egui::Context::default();
        let mut frame = || {
            ctx.run_ui(Default::default(), |_| {})
                .textures_delta
                .clear()
        };
        frame();
        crate::fonts::FontBook::install(&ctx);
        frame();
        let painter = egui::Painter::new(
            ctx.clone(),
            egui::LayerId::background(),
            egui::Rect::EVERYTHING,
        );
        let doc = Document::new("Test", 794.0, 1123.0);
        let mut pieces = vec![Piece::Title("Les fractions".into())];
        for i in 0..30 {
            pieces.push(Piece::Card { q: format!("Question {i} ?"), a: format!("Réponse {i}, avec une phrase un peu plus longue pour tester le retour à la ligne.") });
        }
        let pages = pages(&doc, &painter, &pieces);
        assert!(pages.len() >= 2, "{} pages", pages.len());
        for p in &pages {
            for e in &p.elements {
                assert!(
                    e.y + e.h <= doc.height - MARGIN_Y + 0.5,
                    "élément qui déborde : y={} h={}",
                    e.y,
                    e.h
                );
            }
            // Pas de chevauchement vertical entre éléments d'une même colonne.
            let mut col: Vec<&Element> = p.elements.iter().filter(|e| e.x < 100.0).collect();
            col.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap());
            for pair in col.windows(2) {
                assert!(pair[0].y + pair[0].h <= pair[1].y + 0.5);
            }
        }
        // Les réponses des cartes sont cachées en mode révision.
        assert!(
            pages
                .iter()
                .flat_map(|p| &p.elements)
                .filter(|e| e.quiz)
                .count()
                == 30
        );
    }
}
