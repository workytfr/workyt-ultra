//! Le style de workyt.fr pour les rubriques Cours, Fiches et Forum : papier crème à petits
//! points, surtitres en capitales espacées, grands titres en Funnel Display avec une seconde
//! ligne en italique grisé, cartes blanches très arrondies, et les icônes workyt-icons
//! (matières, statuts du forum, flamme…). Valeurs reprises des classes du site.

use crate::art::ArtCache;
use crate::model::{ArtSource, Rgba};
use crate::theme;
use egui::epaint::Shadow;
use egui::{
    pos2, vec2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind,
    TextureHandle, Ui,
};

pub const PAPER2: Color32 = Color32::from_rgb(0xF5, 0xEF, 0xE3);

/// Encre du site à une opacité donnée (rgba(26,21,18,a)).
pub fn ink(a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(0x1A, 0x15, 0x12, (a * 255.0).round() as u8)
}

/// Funnel Display, la police de tout le site.
pub fn font(size: f32) -> FontId {
    theme::display(size)
}
pub fn font_semi(size: f32) -> FontId {
    FontId::new(
        size,
        egui::FontFamily::Name("Funnel Display SemiBold".into()),
    )
}

/// Petites capitales mono d'une colonne de filtres (« NIVEAU », « MATIÈRE »).
pub fn label(ui: &mut Ui, text: &str) {
    let g = spaced(
        ui.painter(),
        &text.to_uppercase(),
        theme::mono(9.5),
        ink(0.5),
        0.18,
    );
    let (r, _) = ui.allocate_exact_size(g.size(), egui::Sense::hover());
    ui.painter().galley(r.min, g, ink(0.5));
}

/// Texte espacé lettre à lettre (tracking en em).
pub fn spaced(
    p: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    em: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    let fmt = egui::TextFormat {
        font_id: font.clone(),
        color,
        extra_letter_spacing: font.size * em,
        ..Default::default()
    };
    job.append(text, 0.0, fmt);
    p.layout_job(job)
}

/// Grand titre de page en Funnel Display, serré.
pub fn title(ui: &mut Ui, text: &str, size: f32) {
    let mut job = egui::text::LayoutJob::simple(
        text.to_string(),
        font(size),
        theme::INK,
        ui.available_width(),
    );
    job.sections[0].format.line_height = Some(size * 1.04);
    job.sections[0].format.extra_letter_spacing = -size * 0.012;
    let g = ui.painter().layout_job(job);
    let (r, _) = ui.allocate_exact_size(g.size(), egui::Sense::hover());
    ui.painter().galley(r.min, g, theme::INK);
}

/// En-tête de fiche. Les pastilles passent sur la ligne suivante si nécessaire.
pub fn sheet_tags(
    ui: &mut Ui,
    art: &mut ArtCache,
    subject: &str,
    level: &str,
    status: Option<(&str, &str, Status)>,
) {
    let (name, tint) = sheet_style(subject);
    let ctx = ui.ctx().clone();
    let subject = if subject.is_empty() { "Fiche" } else { subject };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 9.0;
        let width = ui.available_width();
        let label = clamp(
            ui.painter(),
            &subject.to_uppercase(),
            font_semi(12.),
            tint,
            (width - 26.).max(40.),
            1,
            None,
        );
        let (r, _) = ui.allocate_exact_size(vec2(24. + label.size().x, 24.), egui::Sense::hover());
        icon_at(
            ui.painter(),
            art,
            &ctx,
            name,
            Rect::from_center_size(r.left_center() + vec2(9., 0.), vec2(18., 18.)),
            tint,
        );
        ui.painter().galley(
            r.left_center() + vec2(24., -label.size().y / 2.),
            label,
            tint,
        );
        if !level.is_empty() {
            let w = ui
                .painter()
                .layout_no_wrap(level.into(), font_semi(11.5), ink(0.7))
                .size()
                .x
                + 20.;
            let (r, _) = ui.allocate_exact_size(vec2(w, 24.), egui::Sense::hover());
            level_pill(ui.painter(), r.left_center(), level);
        }
        if let Some((icon, text, look)) = status {
            let t = icon_tex(art, &ctx, icon, 15., look.colors().1);
            let w = status_width(ui.painter(), t.is_some(), text);
            let (r, _) = ui.allocate_exact_size(vec2(w, 24.), egui::Sense::hover());
            status_pill(ui.painter(), r.right_center(), t.as_ref(), text, look);
        }
    });
}

/// Ligne d'étiquettes d'une page : matière (icône Workyt), niveau, statut.
pub fn tags(
    ui: &mut Ui,
    art: &mut ArtCache,
    subject: &str,
    level: &str,
    status: Option<(&str, &str, Status)>,
) {
    if subject.is_empty() && level.is_empty() && status.is_none() {
        return;
    }
    let ctx = ui.ctx().clone();
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), egui::Sense::hover());
    let p = ui.painter();
    let y = r.center().y;
    let mut x = r.left();
    if !subject.is_empty() {
        let icon = icon_tex(art, &ctx, subject_icon(subject), 18.0, theme::ORANGE);
        x += subject_kicker(p, icon.as_ref(), pos2(x, y), subject, r.width() * 0.6) + 12.0;
    }
    if !level.is_empty() {
        x = level_pill(p, pos2(x, y), level).right() + 8.0;
    }
    if let Some((icon, text, look)) = status {
        let t = icon_tex(art, &ctx, icon, 15.0, look.colors().1);
        let w = status_width(p, t.is_some(), text);
        status_pill(p, pos2(x + w, y), t.as_ref(), text, look);
    }
}

/// Ligne de la liste des matières : icône Workyt et nom ; la ligne choisie est une carte blanche.
pub fn subject_row(
    ui: &mut Ui,
    art: &mut ArtCache,
    icon: &str,
    text: &str,
    on: bool,
) -> egui::Response {
    icon_row(
        ui,
        art,
        icon,
        text,
        on,
        if on { theme::ORANGE } else { ink(0.45) },
    )
}

pub fn sheet_row(ui: &mut Ui, art: &mut ArtCache, subject: &str, title: &str) -> egui::Response {
    let (icon, tint) = sheet_style(subject);
    icon_row(ui, art, icon, title, false, tint)
}

fn icon_row(
    ui: &mut Ui,
    art: &mut ArtCache,
    icon: &str,
    text: &str,
    on: bool,
    color: Color32,
) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), egui::Sense::click());
    let ctx = ui.ctx().clone();
    let p = ui.painter();
    if on {
        p.add(
            Shadow {
                offset: [0, 1],
                blur: 3,
                spread: 0,
                color: ink(0.06),
            }
            .as_shape(r, CornerRadius::same(12)),
        );
        p.rect_filled(r, CornerRadius::same(12), theme::SURFACE);
    } else if resp.hovered() {
        p.rect_filled(r, CornerRadius::same(12), ink(0.04));
    }
    icon_at(
        p,
        art,
        &ctx,
        icon,
        Rect::from_center_size(r.left_center() + vec2(18.0, 0.0), vec2(17.0, 17.0)),
        color,
    );
    let g = p.layout(
        text.to_string(),
        if on { font_semi(14.0) } else { font(14.0) },
        if on { theme::INK } else { ink(0.72) },
        r.width() - 48.0,
    );
    let mut job = (*g.job).clone();
    job.wrap.max_rows = 1;
    job.wrap.overflow_character = Some('…');
    let g = p.layout_job(job);
    p.galley(
        pos2(r.left() + 36.0, r.center().y - g.size().y * 0.5),
        g,
        theme::INK,
    );
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Icône workyt-icons teintée, dessinée dans `r`.
pub fn icon_at(
    p: &Painter,
    art: &mut ArtCache,
    ctx: &egui::Context,
    name: &str,
    r: Rect,
    color: Color32,
) {
    if let Some(t) = icon_tex(art, ctx, name, r.width(), color) {
        p.image(
            t.id(),
            r,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

pub fn icon_tex(
    art: &mut ArtCache,
    ctx: &egui::Context,
    name: &str,
    size: f32,
    color: Color32,
) -> Option<TextureHandle> {
    let px = size * ctx.pixels_per_point() * 1.5;
    art.art(
        ctx,
        ArtSource::Workyt,
        name,
        Some(Rgba([color.r(), color.g(), color.b(), 255])),
        px,
    )
}

/// Surtitre de matière d'une carte : icône orange et nom en capitales espacées. Renvoie sa largeur.
pub fn subject_kicker(
    p: &Painter,
    icon: Option<&TextureHandle>,
    at: Pos2,
    text: &str,
    max_w: f32,
) -> f32 {
    let mut x = at.x;
    if let Some(t) = icon {
        p.image(
            t.id(),
            Rect::from_center_size(pos2(x + 9.0, at.y), vec2(18.0, 18.0)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        x += 24.0;
    }
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &text.to_uppercase(),
        0.0,
        egui::TextFormat {
            font_id: font_semi(11.5),
            color: theme::ORANGE,
            extra_letter_spacing: 11.5 * 0.12,
            ..Default::default()
        },
    );
    job.wrap.max_width = (max_w - (x - at.x)).max(40.0);
    job.wrap.max_rows = 1;
    job.wrap.overflow_character = Some('…');
    let g = p.layout_job(job);
    let w = g.size().x;
    p.galley(pos2(x, at.y - g.size().y * 0.5), g, theme::ORANGE);
    x + w - at.x
}

/// Pastille de niveau (« Première ») sur papier crème.
pub fn level_pill(p: &Painter, left_center: Pos2, text: &str) -> Rect {
    let g = p.layout_no_wrap(text.to_string(), font_semi(11.5), ink(0.7));
    let r = Rect::from_min_size(
        pos2(left_center.x, left_center.y - 12.0),
        vec2(g.size().x + 20.0, 24.0),
    );
    p.rect_filled(r, CornerRadius::same(255), PAPER2);
    p.galley(r.center() - g.size() * 0.5, g, ink(0.7));
    r
}

/// Pastille de statut alignée à droite (Résolue, En attente, Validée, Certifiée).
pub fn status_pill(
    p: &Painter,
    right_center: Pos2,
    icon: Option<&TextureHandle>,
    text: &str,
    look: Status,
) -> Rect {
    let (bg, fg, border) = look.colors();
    let g = p.layout_no_wrap(text.to_string(), font_semi(11.0), fg);
    let iw = if icon.is_some() { 20.0 } else { 0.0 };
    let w = status_width(p, icon.is_some(), text);
    let r = Rect::from_min_size(
        pos2(right_center.x - w, right_center.y - 12.0),
        vec2(w, 24.0),
    );
    p.rect(
        r,
        CornerRadius::same(255),
        bg,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    if let Some(t) = icon {
        p.image(
            t.id(),
            Rect::from_center_size(pos2(r.left() + 18.0, r.center().y), vec2(15.0, 15.0)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    p.galley(
        pos2(r.left() + 10.0 + iw, r.center().y - g.size().y * 0.5),
        g,
        fg,
    );
    r
}

pub fn status_width(p: &Painter, icon: bool, text: &str) -> f32 {
    p.layout_no_wrap(text.to_string(), font_semi(11.0), Color32::BLACK)
        .size()
        .x
        + 20.0
        + if icon { 20.0 } else { 0.0 }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Status {
    Green,
    Amber,
    Sky,
}

impl Status {
    /// (fond, texte, liseré), comme les classes emerald / amber / bleu du site.
    pub fn colors(self) -> (Color32, Color32, Color32) {
        match self {
            Status::Green => (
                Color32::from_rgb(0xEC, 0xFD, 0xF5),
                Color32::from_rgb(0x06, 0x5F, 0x46),
                Color32::from_rgb(0xA7, 0xF3, 0xD0),
            ),
            Status::Amber => (
                Color32::from_rgb(0xFF, 0xFB, 0xEB),
                Color32::from_rgb(0x92, 0x40, 0x0E),
                Color32::from_rgb(0xFD, 0xE6, 0x8A),
            ),
            Status::Sky => (
                Color32::from_rgb(0xEA, 0xF6, 0xFB),
                Color32::from_rgb(0x2F, 0x86, 0xB3),
                Color32::from_rgb(0xBF, 0xE3, 0xF2),
            ),
        }
    }
}

/// Texte limité à `rows` lignes, avec « … ».
pub fn clamp(
    p: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    w: f32,
    rows: usize,
    line_h: Option<f32>,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_string(), font, color, w);
    job.sections[0].format.line_height = line_h;
    job.wrap.max_rows = rows;
    job.wrap.break_anywhere = false;
    job.wrap.overflow_character = Some('…');
    p.layout_job(job)
}

/// Sans accents ni majuscules, pour reconnaître une matière.
fn plain(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Icône workyt-icons d'une matière (même dessin que sur le site).
pub fn sheet_icon(subject: &str) -> &'static str {
    match subject_icon(subject) {
        "cours" => "fiche",
        icon => icon,
    }
}

pub fn sheet_style(subject: &str) -> (&'static str, Color32) {
    let name = sheet_icon(subject);
    let tint = match name {
        "mathematiques" | "nsi" | "ordinateur" => Color32::from_rgb(50, 99, 194),
        "svt" | "biologie" | "sante" => Color32::from_rgb(29, 135, 86),
        "physique" | "physique-chimie" | "chimie" | "philosophie" => {
            Color32::from_rgb(123, 76, 200)
        }
        "francais" | "langues" | "litterature" => Color32::from_rgb(192, 59, 94),
        "histoire-geo" | "geographie" | "histoire" => Color32::from_rgb(174, 100, 22),
        _ => theme::ORANGE_DARK,
    };
    (name, tint)
}

pub fn subject_icon(subject: &str) -> &'static str {
    let s = plain(subject);
    let has = |k: &str| s.contains(k);
    let word = |k: &str| s.split(|c: char| !c.is_alphanumeric()).any(|w| w == k);
    if has("hggsp") || has("geopolitique") {
        "hggsp"
    } else if word("ses") || has("economiques et sociales") {
        "ses"
    } else if has("math") {
        "mathematiques"
    } else if has("physique") && has("chimie") {
        "physique-chimie"
    } else if has("chimie") {
        "chimie"
    } else if has("physique") {
        "physique"
    } else if word("svt") || has("vie et de la terre") {
        "svt"
    } else if has("histoire") && has("geo") {
        "histoire-geo"
    } else if has("histoire des arts") || has("arts plastiques") {
        "arts-plastiques"
    } else if has("histoire") {
        "histoire"
    } else if has("geographie") {
        "geographie"
    } else if has("philosoph") || word("hlp") {
        "philosophie"
    } else if has("linguisti") {
        "linguistique"
    } else if has("latin") || has("grec") {
        "latin-grec"
    } else if has("francais") {
        "francais"
    } else if has("litterature") {
        "litterature"
    } else if [
        "anglais",
        "espagnol",
        "allemand",
        "italien",
        "chinois",
        "japonais",
        "arabe",
        "portugais",
        "russe",
        "langue",
        "llcer",
    ]
    .iter()
    .any(|k| has(k))
    {
        "langues"
    } else if word("nsi") || has("numerique et sciences informatiques") {
        "nsi"
    } else if word("snt") || has("informatique") {
        "ordinateur"
    } else if has("techno") {
        "technologie"
    } else if has("ingenieur") || word("si") || has("sti2d") {
        "si"
    } else if word("emc") || has("moral et civique") {
        "emc"
    } else if word("eps") || has("sport") {
        "eps"
    } else if has("musique") || has("musicale") {
        "education-musicale"
    } else if has("art") {
        "art"
    } else if has("droit") {
        "droit"
    } else if has("gestion") || has("management") || word("stmg") {
        "gestion"
    } else if has("economie") {
        "economie"
    } else if has("biologie") {
        "biologie"
    } else if has("geologie") {
        "geologie"
    } else if has("psycho") {
        "psychologie"
    } else if has("astronomie") {
        "astronomie"
    } else if has("sante") || has("medecine") {
        "sante"
    } else if has("orientation") {
        "orientation-scolaire"
    } else if has("science") {
        "sciences"
    } else {
        "cours"
    }
}

#[cfg(test)]
mod tests {
    use super::subject_icon;

    #[test]
    fn matieres_du_site() {
        for (m, i) in [
            ("Mathématiques", "mathematiques"),
            ("Français", "francais"),
            ("Physique-Chimie", "physique-chimie"),
            ("Sciences de la Vie et de la Terre (SVT)", "svt"),
            ("Histoire-Géographie", "histoire-geo"),
            ("Géopolitique (HGGSP)", "hggsp"),
            ("Sciences économiques et sociales (SES)", "ses"),
            ("Enseignement moral et civique (EMC)", "emc"),
            ("Linguistique", "linguistique"),
            ("Anglais", "langues"),
            ("Technologie", "technologie"),
            ("NSI", "nsi"),
            ("", "cours"),
        ] {
            assert_eq!(subject_icon(m), i, "{m}");
        }
        for (_, i) in [("x", subject_icon("Espagnol"))] {
            assert!(crate::art::find(crate::model::ArtSource::Workyt, i).is_some());
        }
    }

    #[test]
    fn toutes_les_icones_existent() {
        for m in [
            "hggsp",
            "ses",
            "mathematiques",
            "physique-chimie",
            "chimie",
            "physique",
            "svt",
            "histoire-geo",
            "arts-plastiques",
            "histoire",
            "geographie",
            "philosophie",
            "linguistique",
            "latin-grec",
            "francais",
            "litterature",
            "langues",
            "nsi",
            "ordinateur",
            "technologie",
            "si",
            "emc",
            "eps",
            "education-musicale",
            "art",
            "droit",
            "gestion",
            "economie",
            "biologie",
            "geologie",
            "psychologie",
            "astronomie",
            "sante",
            "orientation-scolaire",
            "sciences",
            "cours",
            "fiche",
            "forum",
            "flamme",
            "forum-resolue",
            "forum-attente",
            "forum-validee",
            "forum-meilleure",
            "valide",
            "sceau",
        ] {
            assert!(
                crate::art::find(crate::model::ArtSource::Workyt, m).is_some(),
                "icône absente : {m}"
            );
        }
    }
}
