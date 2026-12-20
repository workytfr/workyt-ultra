//! Direction artistique Workyt : papier chaud, encre brun-noir, orange Workyt,
//! Funnel Display pour les titres, Montserrat pour le texte.

use crate::model::Rgba;
use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, Visuals};

pub const PAPER: Color32 = Color32::from_rgb(0xFD, 0xFA, 0xF4);
pub const PAPER_RGBA: Rgba = Rgba::hex(0xFDFAF4);
pub const PAPER2: Color32 = Color32::from_rgb(0xF5, 0xEF, 0xE3);
/// Fond de travail neutre : la page papier ressort, l'interface se fait oublier.
pub const CANVAS: Color32 = Color32::from_rgb(0xEC, 0xEA, 0xE6);
/// Survol discret des commandes (gris chaud très clair).
pub const HOVER: Color32 = Color32::from_rgb(0xF3, 0xF1, 0xED);
/// Bordure un peu plus marquée, pour le survol des tuiles et les champs.
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0xDD, 0xD8, 0xD0);
pub const SURFACE: Color32 = Color32::WHITE;
pub const INK: Color32 = Color32::from_rgb(0x1A, 0x15, 0x12);
pub const INK2: Color32 = Color32::from_rgb(0x63, 0x5E, 0x5A);
pub const MUTED: Color32 = Color32::from_rgb(0x8C, 0x88, 0x83);
pub const BORDER: Color32 = Color32::from_rgb(0xE9, 0xE5, 0xDE);
pub const DIVIDER: Color32 = Color32::from_rgb(0xF0, 0xEC, 0xE5);
pub const ORANGE: Color32 = Color32::from_rgb(0xFF, 0x6A, 0x1A);
pub const ORANGE_DARK: Color32 = Color32::from_rgb(0xC2, 0x4A, 0x0A);
pub const ORANGE_SOFT: Color32 = Color32::from_rgb(0xFF, 0xD7, 0xA8);
pub const ORANGE_WASH: Color32 = Color32::from_rgb(0xFF, 0xF0, 0xE4);
pub const HONEY: Color32 = Color32::from_rgb(0xFF, 0xB5, 0x47);
pub const SKY: Color32 = Color32::from_rgb(0x6E, 0xC1, 0xE4);
pub const APPLE: Color32 = Color32::from_rgb(0x7E, 0xD9, 0x57);
pub const SPELL: Color32 = Color32::from_rgb(0xE5, 0x48, 0x4D);
pub const GRAMMAR: Color32 = Color32::from_rgb(0x3E, 0x63, 0xDD);
/// Dégradé « solaire » du logo Workyt Ultra : orange → magenta → violet.
pub const ULTRA_A: Color32 = Color32::from_rgb(0xFF, 0x6A, 0x1A);
pub const ULTRA_B: Color32 = Color32::from_rgb(0xF7, 0x25, 0x85);
pub const ULTRA_C: Color32 = Color32::from_rgb(0x7B, 0x2F, 0xF7);
/// Fond « obsidienne » de l'icône Ultra.
pub const OBSIDIAN: Color32 = Color32::from_rgb(0x14, 0x10, 0x1F);
pub const SUCCESS: Color32 = Color32::from_rgb(0x2E, 0x7D, 0x32);

/// Nuancier proposé dans les sélecteurs de couleur : charte Workyt + pastels d'école.
pub const SWATCHES: [Rgba; 20] = [
    Rgba::hex(0x1A1512),
    Rgba::hex(0x635E5A),
    Rgba::hex(0xFFFFFF),
    Rgba::hex(0xFDFAF4),
    Rgba::hex(0xFF6A1A),
    Rgba::hex(0xC24A0A),
    Rgba::hex(0xFFB547),
    Rgba::hex(0x6EC1E4),
    Rgba::hex(0x7ED957),
    Rgba::hex(0xE5484D),
    Rgba::hex(0x3E63DD),
    Rgba::hex(0x8E4EC6),
    Rgba::hex(0x2E7D32),
    Rgba::hex(0xFFD7A8),
    Rgba::hex(0xFFF1B8),
    Rgba::hex(0xD6F0FB),
    Rgba::hex(0xDDF5D0),
    Rgba::hex(0xF3E8FF),
    Rgba::hex(0xFFE0E6),
    Rgba::hex(0xF5EFE3),
];

pub const R_SM: u8 = 8;
pub const R_MD: u8 = 12;
pub const R_LG: u8 = 18;

pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Funnel Display".into()))
}
pub fn display_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Funnel Display Bold".into()))
}
pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Montserrat SemiBold".into()))
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Montserrat Bold".into()))
}
/// Surtitres du site : capitales espacées.
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn apply(ctx: &egui::Context) {
    let mut v = Visuals::light();
    v.panel_fill = SURFACE;
    v.window_fill = SURFACE;
    v.extreme_bg_color = SURFACE;
    v.faint_bg_color = HOVER;
    v.override_text_color = Some(INK);
    v.hyperlink_color = ORANGE_DARK;
    v.selection.bg_fill = ORANGE_SOFT;
    v.selection.stroke = Stroke::new(1.0, ORANGE_DARK);
    v.window_corner_radius = CornerRadius::same(R_MD + 2);
    v.menu_corner_radius = CornerRadius::same(R_SM + 2);
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.window_shadow = egui::Shadow {
        offset: [0, 10],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(22),
    };
    v.popup_shadow = egui::Shadow {
        offset: [0, 6],
        blur: 20,
        spread: 0,
        color: Color32::from_black_alpha(20),
    };
    v.text_cursor.stroke = Stroke::new(2.0, ORANGE);

    let r = CornerRadius::same(R_SM);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = SURFACE;
    w.noninteractive.weak_bg_fill = SURFACE;
    w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0, INK);
    w.noninteractive.corner_radius = r;
    w.inactive.bg_fill = SURFACE;
    w.inactive.weak_bg_fill = SURFACE;
    w.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    w.inactive.fg_stroke = Stroke::new(1.0, INK);
    w.inactive.corner_radius = r;
    w.hovered.bg_fill = HOVER;
    w.hovered.weak_bg_fill = HOVER;
    w.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    w.hovered.fg_stroke = Stroke::new(1.0, INK);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;
    w.active.bg_fill = ORANGE_WASH;
    w.active.weak_bg_fill = ORANGE_WASH;
    w.active.bg_stroke = Stroke::new(1.0, ORANGE_SOFT);
    w.active.fg_stroke = Stroke::new(1.0, INK);
    w.active.corner_radius = r;
    w.active.expansion = 0.0;
    w.open = w.hovered;

    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.icon_width = 16.0;
        s.spacing.icon_width_inner = 10.0;
        s.spacing.menu_margin = Margin::same(6);
        s.spacing.window_margin = Margin::same(16);
        s.spacing.combo_height = 320.0;
        s.spacing.slider_width = 140.0;
        // Les transitions internes d'egui (survols, panneaux) restent brèves.
        s.animation_time = 0.14;
        s.interaction.tooltip_delay = 0.45;
        s.text_styles.insert(egui::TextStyle::Body, body(13.0));
        s.text_styles.insert(
            egui::TextStyle::Button,
            FontId::new(12.5, FontFamily::Name("Montserrat SemiBold".into())),
        );
        s.text_styles.insert(egui::TextStyle::Small, body(11.0));
        s.text_styles
            .insert(egui::TextStyle::Heading, display_bold(18.0));
        s.text_styles.insert(egui::TextStyle::Monospace, mono(12.0));
    });
}
