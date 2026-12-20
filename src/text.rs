//! Texte enrichi léger et mise en page partagée (écran, édition, export).
//!
//! Balisage, pensé pour être tapé par un élève sans menu :
//! **gras**  __souligné__  ==surligné==  ~~barré~~  !!en couleur!!  et « - » en début
//! de ligne pour une puce.

use crate::fonts;
use crate::model::{Align, TextProps};
use crate::theme;
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Color32, FontId, Galley, Stroke};
use std::ops::Range;
use std::sync::Arc;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Style {
    pub bold: bool,
    pub underline: bool,
    pub highlight: bool,
    pub strike: bool,
    pub accent: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Seg {
    Text { range: Range<usize>, style: Style },
    Marker { range: Range<usize> },
}

pub const MARKERS: [(&str, &str); 5] = [
    ("**", "gras"),
    ("__", "souligné"),
    ("==", "surligné"),
    ("~~", "barré"),
    ("!!", "couleur"),
];

/// Découpe le texte brut en morceaux stylés et en balises.
pub fn parse(raw: &str) -> Vec<Seg> {
    let mut out = Vec::new();
    let mut style = Style::default();
    let bytes = raw.as_bytes();
    let mut i = 0;
    let mut start = 0;
    while i + 1 < bytes.len() {
        let toggle = match &bytes[i..i + 2] {
            b"**" => Some(0),
            b"__" => Some(1),
            b"==" => Some(2),
            b"~~" => Some(3),
            b"!!" => Some(4),
            _ => None,
        };
        if let Some(t) = toggle {
            if start < i {
                out.push(Seg::Text {
                    range: start..i,
                    style,
                });
            }
            out.push(Seg::Marker { range: i..i + 2 });
            match t {
                0 => style.bold = !style.bold,
                1 => style.underline = !style.underline,
                2 => style.highlight = !style.highlight,
                3 => style.strike = !style.strike,
                _ => style.accent = !style.accent,
            }
            i += 2;
            start = i;
        } else {
            // avance d'un caractère entier (UTF-8)
            i += raw[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        }
    }
    if start < raw.len() {
        out.push(Seg::Text {
            range: start..raw.len(),
            style,
        });
    }
    out
}

/// Texte affiché sans balises, avec la table « caractère affiché → octet du brut ».
pub fn display_text(raw: &str) -> (String, Vec<usize>) {
    let mut s = String::with_capacity(raw.len());
    let mut map = Vec::with_capacity(raw.len());
    for seg in parse(raw) {
        if let Seg::Text { range, .. } = seg {
            for (off, ch) in raw[range.clone()].char_indices() {
                s.push(ch);
                map.push(range.start + off);
            }
        }
    }
    (bullets(&s), map)
}

/// « - » ou « * » en début de ligne devient une puce (même longueur : indices inchangés).
fn bullets(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, line) in s.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            out.push_str("• ");
            out.push_str(rest);
        } else {
            out.push_str(line);
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Rendu final, balises masquées.
    Display,
    /// Édition : balises visibles mais estompées, indices identiques au brut.
    Edit,
}

pub struct TextLayout {
    pub galley: Arc<Galley>,
    /// Pour chaque caractère du galley : octet correspondant dans le texte brut.
    pub map: Vec<usize>,
    /// Décalage horizontal (en px écran) à ajouter à la colonne de texte selon l'alignement.
    pub anchor_dx: f32,
    /// Plages d'octets du job → style, pour l'export SVG.
    pub sections: Vec<(Range<usize>, Style, bool)>,
}

pub fn accent_color() -> Color32 {
    theme::ORANGE_DARK
}

fn format(p: &TextProps, style: Style, zoom: f32, dim: bool) -> TextFormat {
    let bold = p.bold || style.bold;
    let size = p.size * zoom;
    let mut color = if style.accent {
        accent_color()
    } else {
        p.color.to_egui()
    };
    if dim {
        color = color.gamma_multiply(0.35);
    }
    let line = Stroke::new((p.size * 0.07).max(p.decor_scale) * zoom, color);
    TextFormat {
        font_id: FontId::new(size, fonts::family(&p.font, bold)),
        extra_letter_spacing: p.letter_spacing * zoom,
        line_height: Some(size * p.line_height),
        color,
        background: if style.highlight && !dim {
            p.mark.to_egui()
        } else {
            Color32::TRANSPARENT
        },
        italics: p.italic,
        underline: if style.underline && !dim {
            line
        } else {
            Stroke::NONE
        },
        strikethrough: if style.strike && !dim {
            line
        } else {
            Stroke::NONE
        },
        ..Default::default()
    }
}

/// Largeur disponible pour le texte (px de page).
pub fn wrap_width(p: &TextProps, w: f32) -> f32 {
    (w - p.inner_left() - p.padding).max(8.0 * p.decor_scale)
}

pub fn build_job(
    p: &TextProps,
    raw: &str,
    w: f32,
    zoom: f32,
    mode: Mode,
) -> (LayoutJob, Vec<usize>, Vec<(Range<usize>, Style, bool)>) {
    let mut job = LayoutJob::default();
    let wrap = wrap_width(p, w) * zoom;
    job.wrap = TextWrapping {
        max_width: wrap,
        ..Default::default()
    };
    job.halign = match p.align {
        Align::Left | Align::Justify => egui::Align::LEFT,
        Align::Center => egui::Align::Center,
        Align::Right => egui::Align::RIGHT,
    };
    job.justify = p.align == Align::Justify;
    job.round_output_to_gui = mode == Mode::Edit;
    let map;
    let mut sections = Vec::new();
    match mode {
        Mode::Edit => {
            for seg in parse(raw) {
                let (range, style, dim) = match seg {
                    Seg::Text { range, style } => (range, style, false),
                    Seg::Marker { range } => (range, Style::default(), true),
                };
                let start = job.text.len();
                job.append(&raw[range.clone()], 0.0, format(p, style, zoom, dim));
                sections.push((start..job.text.len(), style, dim));
            }
            map = raw.char_indices().map(|(i, _)| i).collect();
        }
        Mode::Display => {
            let (shown, m) = display_text(raw);
            map = m;
            // Reconstitue les sections sur le texte affiché.
            let mut di = 0usize; // octet dans `shown`
            for seg in parse(raw) {
                if let Seg::Text { range, style } = seg {
                    let n_chars = raw[range].chars().count();
                    let end = shown[di..]
                        .char_indices()
                        .nth(n_chars)
                        .map(|(o, _)| di + o)
                        .unwrap_or(shown.len());
                    let start = job.text.len();
                    job.append(&shown[di..end], 0.0, format(p, style, zoom, false));
                    sections.push((start..job.text.len(), style, false));
                    di = end;
                }
            }
        }
    }
    if job.text.is_empty() {
        // Ligne vide : garde la hauteur d'une ligne pour le curseur et la boîte.
        job.append("", 0.0, format(p, Style::default(), zoom, false));
    }
    // Arabe en écriture : la police arabe pour chaque passage (l'ordre ne bouge pas).
    if mode == Mode::Edit {
        if let Some((j, origines)) = crate::arabe::polices(&job) {
            let sections = origines
                .into_iter()
                .filter_map(|(r, f)| sections.get(f).map(|s| (r, s.1, s.2)))
                .collect();
            return (j, map, sections);
        }
    }
    (job, map, sections)
}

pub fn anchor_dx(p: &TextProps, w: f32, zoom: f32) -> f32 {
    let wrap = wrap_width(p, w) * zoom;
    match p.align {
        Align::Left | Align::Justify => 0.0,
        Align::Center => wrap * 0.5,
        Align::Right => wrap,
    }
}

pub fn layout(
    painter_fonts: &egui::Painter,
    p: &TextProps,
    w: f32,
    zoom: f32,
    mode: Mode,
) -> TextLayout {
    let (job, map, sections) = build_job(p, &p.text, w, zoom, mode);
    let galley = painter_fonts.layout_job(job.clone());
    // Arabe (affichage seulement) : lettres liées, lignes de droite à gauche.
    if mode == Mode::Display {
        if let Some((job2, map2, origines)) = crate::arabe::mettre_en_forme(&job, &galley, &map) {
            let sections = origines
                .into_iter()
                .filter_map(|(r, f)| sections.get(f).map(|s| (r, s.1, s.2)))
                .collect();
            let rtl = job2.halign == egui::Align::RIGHT && job.halign == egui::Align::LEFT;
            let galley = painter_fonts.layout_job(job2);
            let anchor_dx = if rtl {
                wrap_width(p, w) * zoom
            } else {
                anchor_dx(p, w, zoom)
            };
            return TextLayout {
                galley,
                map: map2,
                anchor_dx,
                sections,
            };
        }
    }
    TextLayout {
        galley,
        map,
        anchor_dx: anchor_dx(p, w, zoom),
        sections,
    }
}

/// Hauteur totale d'un bloc de texte (px de page), boîte comprise.
pub fn block_height(p: &TextProps, galley_h_screen: f32, zoom: f32) -> f32 {
    p.label_height() + p.padding * 2.0 + galley_h_screen / zoom
}

/// Position (dans le galley) de chaque caractère : (rangée, glyphe) → index de caractère.
/// Les retours à la ligne ne sont pas des glyphes : on les compte à part.
pub fn char_boxes(galley: &Galley) -> Vec<(usize, egui::Rect, f32)> {
    let mut out = Vec::new();
    let mut ci = 0usize;
    for row in &galley.rows {
        for g in &row.row.glyphs {
            let r = g.logical_rect().translate(row.pos.to_vec2());
            let baseline = row.pos.y + g.pos.y;
            out.push((ci, r, baseline));
            ci += 1;
        }
        if row.ends_with_newline {
            ci += 1;
        }
    }
    out
}

/// Inverse d'une table caractère → octet : premier caractère dont l'octet ≥ `byte`.
pub fn char_of_byte(map: &[usize], byte: usize) -> usize {
    map.partition_point(|&b| b < byte)
}

/// Enveloppe la sélection [a, b) (en caractères) d'une balise ; la retire si déjà présente.
pub fn toggle_marker(raw: &str, a: usize, b: usize, marker: &str) -> (String, usize, usize) {
    let idx: Vec<usize> = raw
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(raw.len()))
        .collect();
    let (a, b) = (a.min(b).min(idx.len() - 1), a.max(b).min(idx.len() - 1));
    let (ba, bb) = (idx[a], idx[b]);
    let m = marker.len();
    let before = &raw[..ba];
    let after = &raw[bb..];
    if before.ends_with(marker) && after.starts_with(marker) {
        let s = format!(
            "{}{}{}",
            &before[..before.len() - m],
            &raw[ba..bb],
            &after[m..]
        );
        return (s, a - 2, b - 2);
    }
    let s = format!("{before}{marker}{}{marker}{after}", &raw[ba..bb]);
    (s, a + 2, b + 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_markers() {
        let segs = parse("Le **chat** dort");
        assert_eq!(segs.len(), 5);
        assert!(matches!(&segs[2], Seg::Text { style, .. } if style.bold));
        let (shown, map) = display_text("Le **chat** dort");
        assert_eq!(shown, "Le chat dort");
        assert_eq!(map[3], 5); // « c » est à l'octet 5 du brut
    }

    #[test]
    fn bullets_keep_length() {
        let (shown, map) = display_text("- un\n- deux");
        assert_eq!(shown, "• un\n• deux");
        assert_eq!(shown.chars().count(), map.len());
    }

    #[test]
    fn accents_survive() {
        let (shown, _) = display_text("==élève== à l'école");
        assert_eq!(shown, "élève à l'école");
    }

    #[test]
    fn toggle_wraps_and_unwraps() {
        let (s, a, b) = toggle_marker("un mot ici", 3, 6, "**");
        assert_eq!(s, "un **mot** ici");
        assert_eq!((a, b), (5, 8));
        let (s2, _, _) = toggle_marker(&s, a, b, "**");
        assert_eq!(s2, "un mot ici");
    }

    #[test]
    fn char_of_byte_inverse() {
        let map = vec![0, 1, 3, 4];
        assert_eq!(char_of_byte(&map, 3), 2);
        assert_eq!(char_of_byte(&map, 2), 2);
    }
}

pub const LABEL_SIZE: f32 = 10.5;
pub const LABEL_SPACING: f32 = 1.3;

/// Pastille d'encadré (« DÉFINITION ») : Montserrat grasse, capitales espacées.
pub fn label_job(label: &str, zoom: f32, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.append(
        &label.to_uppercase(),
        0.0,
        TextFormat {
            font_id: FontId::new(
                LABEL_SIZE * zoom,
                egui::FontFamily::Name("Montserrat Bold".into()),
            ),
            extra_letter_spacing: LABEL_SPACING * zoom,
            color,
            ..Default::default()
        },
    );
    job
}
