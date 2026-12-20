//! Nuancier commun aux outils. La couleur en cours d’essai ne touche pas à
//! l’historique de la fiche. Seule la validation modifie le document.
use super::widgets;
use crate::{
    composer::{contrast, Style, PALETTES},
    model::Rgba,
    storage, theme,
};
use egui::{
    pos2, vec2, Align2, Color32, Context, Id, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    Ui,
};
use egui_phosphor::regular as ph;
use serde::{Deserialize, Serialize};
use std::path::Path;

const WIDTH: f32 = 300.;
const ORANGE: Rgba = Rgba::hex(0xff6a1a);
const COLUMNS: usize = 10;

#[derive(Default, Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
struct Book {
    favorites: Vec<Rgba>,
    recent: Vec<Rgba>,
    personal: Option<Style>,
}
impl Book {
    fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default()
    }
    fn save(&self, path: &Path) -> Result<(), String> {
        storage::write_atomic(path, &serde_json::to_vec(self).map_err(|e| e.to_string())?)
    }
    fn toggle(&mut self, c: Rgba) {
        if self.favorites.contains(&c) {
            self.favorites.retain(|x| *x != c)
        } else {
            self.favorites.insert(0, c)
        }
    }
    fn remember(&mut self, c: Rgba) {
        self.recent.retain(|x| *x != c);
        self.recent.insert(0, c);
        self.recent.truncate(COLUMNS);
    }
}
fn book_id() -> Id {
    Id::unique("workyt-colors")
}
fn book(ctx: &Context) -> Book {
    ctx.data_mut(|d| d.get_temp(book_id())).unwrap_or_default()
}
pub fn init(ctx: &Context) -> Option<Style> {
    let b = Book::load(&storage::data_dir().join("colors.json"));
    let personal = b.personal;
    ctx.data_mut(|d| d.insert_temp(book_id(), b));
    personal
}
fn update(ctx: &Context, change: impl FnOnce(&mut Book)) {
    let mut b = book(ctx);
    change(&mut b);
    // Ne jamais toucher aux préférences personnelles dans les démos et les tests.
    let failed = !cfg!(test)
        && std::env::var_os("WORKYT_ULTRA_DEMO").is_none()
        && b.save(&storage::data_dir().join("colors.json")).is_err();
    ctx.data_mut(|d| {
        d.insert_temp(book_id(), b);
        d.insert_temp(book_id().with("error"), failed);
    });
}
pub fn demo(ctx: &Context, scope: &str) {
    let b = Book {
        favorites: [0x086864, 0xff6a1a, 0x7045cf, 0xf2bbd9, 0x95dacf, 0x263950]
            .map(Rgba::hex)
            .into(),
        recent: [0x6342aa, 0xffd379, 0xebb838, 0x3984df]
            .map(Rgba::hex)
            .into(),
        ..Default::default()
    };
    ctx.data_mut(|d| d.insert_temp(book_id(), b));
    egui::Popup::open_id(ctx, role_id(scope, 0));
}

fn parse_hex(s: &str) -> Option<Rgba> {
    let s = s.trim();
    let digits = s.strip_prefix('#').unwrap_or(s);
    if !digits.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match digits.len() {
        3 => Rgba::parse(&digits.chars().flat_map(|c| [c, c]).collect::<String>()),
        6 => Rgba::parse(digits),
        _ => None,
    }
}

#[derive(Clone)]
struct Picker {
    color: Rgba,
    hex: String,
    hue: f32,
    saturation: f32,
    value: f32,
    page: usize,
}
impl Picker {
    fn new(color: Rgba) -> Self {
        let mut p = Self {
            color,
            hex: String::new(),
            hue: 0.,
            saturation: 0.,
            value: 0.,
            page: 0,
        };
        p.select(color);
        p
    }
    fn select(&mut self, c: Rgba) {
        let [r, g, b, _] = c.0;
        let (h, s, v) = egui::ecolor::hsv_from_rgb([r, g, b].map(|x| x as f32 / 255.));
        if s > 0. {
            self.hue = h;
        }
        self.saturation = s;
        self.value = v;
        self.color = c.with_alpha(255);
        self.hex = self.color.to_hex();
    }
    fn sample(&mut self) {
        self.color = hsv(self.hue, self.saturation, self.value);
        self.hex = self.color.to_hex();
    }
    fn edit_hex(&mut self) {
        if let Some(c) = parse_hex(&self.hex) {
            let input = self.hex.clone();
            self.select(c);
            self.hex = input;
        }
    }
}
fn hsv(h: f32, s: f32, v: f32) -> Rgba {
    let [r, g, b] = egui::ecolor::rgb_from_hsv((h.fract(), s, v)).map(|x| (x * 255.).round() as u8);
    Rgba::rgb(r, g, b)
}

pub(super) fn dot(ui: &mut Ui, c: Rgba, selected: bool, size: f32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let p = ui.painter();
    let radius = size / 2. - 3.;
    p.circle_filled(r.center(), radius, c.to_egui());
    p.circle_stroke(
        r.center(),
        radius,
        Stroke::new(0.8, Color32::from_black_alpha(30)),
    );
    if selected || resp.hovered() {
        p.circle_stroke(
            r.center(),
            radius + 2.,
            Stroke::new(
                1.5,
                if selected {
                    theme::INK
                } else {
                    theme::BORDER_STRONG
                },
            ),
        );
    }
    if selected {
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            ph::CHECK,
            egui::FontId::proportional(13.),
            contrast(c).to_egui(),
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

// Couleurs interpolées en sRGB, comme les valeurs saisies en hexadécimal.
fn gradient(ui: &mut Ui, picker: &mut Picker, hue: bool) {
    let size = vec2(ui.available_width() - 6., if hue { 13. } else { 116. });
    let (r, resp) = ui.allocate_exact_size(vec2(size.x + 6., size.y + 4.), Sense::click_and_drag());
    let r = r.shrink2(vec2(3., 2.));
    if let Some(pos) = resp
        .interact_pointer_pos()
        .filter(|_| resp.is_pointer_button_down_on() || resp.clicked())
    {
        let x = ((pos.x - r.left()) / r.width()).clamp(0., 1.);
        if hue {
            picker.hue = x;
        } else {
            picker.saturation = x;
            picker.value = 1. - ((pos.y - r.top()) / r.height()).clamp(0., 1.);
        }
        picker.sample();
    }
    let mut mesh = egui::Mesh::default();
    let (nx, ny) = if hue { (36u32, 1u32) } else { (24, 14) };
    for j in 0..=ny {
        for i in 0..=nx {
            let (s, t) = (i as f32 / nx as f32, j as f32 / ny as f32);
            let col = if hue {
                hsv(s, 1., 1.)
            } else {
                hsv(picker.hue, s, 1. - t)
            };
            mesh.colored_vertex(r.min + vec2(r.width() * s, r.height() * t), col.to_egui());
            if i < nx && j < ny {
                let k = j * (nx + 1) + i;
                mesh.add_triangle(k, k + 1, k + nx + 1);
                mesh.add_triangle(k + 1, k + nx + 2, k + nx + 1);
            }
        }
    }
    let p = ui.painter();
    p.add(mesh);
    let radius = if hue { 6. } else { 9. };
    p.rect_stroke(
        r.expand(4.),
        radius + 4.,
        Stroke::new(4., theme::SURFACE),
        StrokeKind::Inside,
    );
    let center = if hue {
        pos2(r.left() + picker.hue * r.width(), r.center().y)
    } else {
        r.min
            + vec2(
                picker.saturation * r.width(),
                (1. - picker.value) * r.height(),
            )
    };
    p.circle_filled(center, 7.8, Color32::from_black_alpha(72));
    p.circle_filled(center, 6.8, Color32::WHITE);
    p.circle_filled(
        center,
        4.6,
        if hue {
            hsv(picker.hue, 1., 1.)
        } else {
            picker.color
        }
        .to_egui(),
    );
    resp.on_hover_cursor(egui::CursorIcon::Crosshair);
}
fn heading(ui: &mut Ui, label: &str) {
    ui.label(
        RichText::new(label)
            .font(theme::semibold(12.))
            .color(theme::INK2),
    );
}
fn row(ui: &mut Ui, colors: &[Rgba], picker: &mut Picker, favorites: bool) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.;
        let size = ui.available_width() / COLUMNS as f32;
        for &c in colors {
            let resp = dot(ui, c, picker.color == c, size);
            if resp.clicked() {
                picker.select(c);
            }
            if favorites && resp.secondary_clicked() {
                update(ui.ctx(), |b| b.toggle(c));
            }
            resp.on_hover_text(if favorites {
                format!("{} · Clic droit pour retirer", c.to_hex())
            } else {
                c.to_hex()
            });
        }
    });
}

fn values(ui: &mut Ui, picker: &mut Picker, before: Rgba) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.;
        let (r, resp) = ui.allocate_exact_size(vec2(49., 30.), Sense::click());
        let p = ui.painter();
        p.rect_filled(r, 8., before.to_egui());
        p.rect_filled(
            Rect::from_min_max(r.center_top(), r.max),
            egui::CornerRadius {
                nw: 0,
                ne: 8,
                sw: 0,
                se: 8,
            },
            picker.color.to_egui(),
        );
        p.rect_stroke(
            r,
            8.,
            Stroke::new(1., Color32::from_black_alpha(36)),
            StrokeKind::Inside,
        );
        p.vline(r.center().x, r.y_range(), Stroke::new(1., Color32::WHITE));
        if resp
            .on_hover_text("Avant / après · Cliquer pour rétablir")
            .clicked()
        {
            picker.select(before);
        }
        let resp = ui.add(
            egui::TextEdit::singleline(&mut picker.hex)
                .desired_width(68.)
                .font(theme::mono(12.))
                .margin(egui::Margin::symmetric(6, 6)),
        );
        if resp.changed() {
            picker.edit_hex();
        }
        resp.on_hover_text("Code HEX · #FF6A1A ou #F80");
        if widgets::icon_btn(ui, ph::COPY, "Copier le code HEX", false).clicked() {
            ui.ctx().copy_text(picker.color.to_hex())
        }
        let [r, g, b, _] = picker.color.0;
        let mut rgb = [r, g, b];
        let mut changed = false;
        for (val, label) in rgb.iter_mut().zip(["Rouge", "Vert", "Bleu"]) {
            changed |= ui
                .add_sized(vec2(36., 28.), egui::DragValue::new(val).range(0..=255))
                .on_hover_text(label)
                .changed();
        }
        if changed {
            picker.select(Rgba::rgb(rgb[0], rgb[1], rgb[2]));
        }
    });
}

enum Choice {
    Pending,
    Cancel,
    Apply(Option<Rgba>),
}
fn picker_ui(
    ui: &mut Ui,
    id: Id,
    current: Option<Rgba>,
    tip: &str,
    allow_none: bool,
    reset: bool,
) -> Choice {
    let before = current.unwrap_or(ORANGE).with_alpha(255);
    let mut picker = if reset {
        None
    } else {
        ui.data_mut(|d| d.get_temp::<Picker>(id))
    }
    .unwrap_or_else(|| Picker::new(before));
    let mut choice = Choice::Pending;
    ui.set_width(WIDTH);
    ui.spacing_mut().item_spacing = vec2(6., 4.);
    ui.horizontal(|ui| {
        ui.label(RichText::new(tip).font(theme::bold(15.)).color(theme::INK));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_btn(ui, ph::X, "Fermer sans appliquer", false).clicked() {
                choice = Choice::Cancel;
            }
            let active = book(ui.ctx()).favorites.contains(&picker.color);
            let (r, resp) = ui.allocate_exact_size(vec2(32., 32.), Sense::click());
            let p = ui.painter();
            if active || resp.hovered() {
                p.rect_filled(
                    r,
                    10.,
                    if active {
                        theme::ORANGE
                    } else {
                        theme::ORANGE_WASH
                    },
                );
            }
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                ph::HEART,
                egui::FontId::proportional(19.),
                if active { Color32::WHITE } else { theme::INK },
            );
            if resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(if active {
                    "Retirer des favoris"
                } else {
                    "Ajouter aux favoris"
                })
                .clicked()
                && parse_hex(&picker.hex).is_some()
            {
                update(ui.ctx(), |b| b.toggle(picker.color));
                picker.page = 0;
            }
        });
    });
    gradient(ui, &mut picker, false);
    ui.add_space(3.);
    gradient(ui, &mut picker, true);
    ui.add_space(4.);
    let (labels, _) = ui.allocate_exact_size(vec2(WIDTH, 13.), Sense::hover());
    for (x, label) in [
        (25., "Aperçu"),
        (92., "HEX"),
        (184., "R"),
        (226., "V"),
        (270., "B"),
    ] {
        ui.painter().text(
            labels.left_center() + vec2(x, 0.),
            Align2::CENTER_CENTER,
            label,
            theme::semibold(10.5),
            theme::INK2,
        );
    }
    values(ui, &mut picker, before);
    let valid = parse_hex(&picker.hex).is_some();
    if !valid {
        ui.label(
            RichText::new("Saisis 3 ou 6 caractères de 0 à 9 ou de A à F.")
                .size(11.)
                .color(theme::SPELL),
        );
    }
    let b = book(ui.ctx());
    let pages = b.favorites.len().div_ceil(COLUMNS).max(1);
    picker.page = picker.page.min(pages - 1);
    ui.horizontal(|ui| {
        heading(ui, "Favoris");
        if pages > 1 {
            if ui.small_button(ph::CARET_LEFT).clicked() {
                picker.page = (picker.page + pages - 1) % pages;
            }
            heading(ui, &format!("{} / {pages}", picker.page + 1));
            if ui.small_button(ph::CARET_RIGHT).clicked() {
                picker.page = (picker.page + 1) % pages;
            }
        }
        if b.favorites.is_empty() {
            ui.label(
                RichText::new("Ajoute une couleur avec le cœur.")
                    .size(11.5)
                    .color(theme::INK2),
            );
        }
    });
    if !b.favorites.is_empty() {
        row(
            ui,
            &b.favorites
                [picker.page * COLUMNS..((picker.page + 1) * COLUMNS).min(b.favorites.len())],
            &mut picker,
            true,
        );
    }
    if !b.recent.is_empty() {
        heading(ui, "Récentes");
        row(ui, &b.recent, &mut picker, false);
    }
    heading(ui, "Nuancier Workyt");
    for colors in theme::SWATCHES.chunks(COLUMNS) {
        row(ui, colors, &mut picker, false);
    }
    if ui
        .data_mut(|d| d.get_temp::<bool>(book_id().with("error")))
        .unwrap_or(false)
    {
        ui.label(
            RichText::new(
                "Sauvegarde impossible. Les couleurs restent disponibles pour cette session.",
            )
            .size(11.)
            .color(theme::SPELL),
        );
    }
    ui.add_space(2.);
    ui.horizontal(|ui| {
        if allow_none && widgets::ghost(ui, ph::PROHIBIT, "Aucune").clicked() {
            choice = Choice::Apply(None);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let valid = parse_hex(&picker.hex).is_some();
            let clicked = ui
                .add_enabled_ui(valid, |ui| {
                    widgets::primary(ui, ph::CHECK, "Appliquer").clicked()
                })
                .inner;
            if valid
                && (clicked
                    || ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)))
            {
                update(ui.ctx(), |b| b.remember(picker.color));
                choice = Choice::Apply(Some(picker.color));
            }
            if widgets::ghost(ui, "", "Annuler").clicked() {
                choice = Choice::Cancel;
            }
        });
    });
    ui.data_mut(|d| d.insert_temp(id, picker));
    choice
}

pub fn popup(
    resp: &Response,
    id: Id,
    current: Option<Rgba>,
    tip: &str,
    allow_none: bool,
) -> Option<Option<Rgba>> {
    popup_at(resp, id, current, tip, allow_none, Placement::Tool)
}

enum Placement {
    Tool,
    Sidebar(f32),
    Notes,
}

fn popup_at(
    resp: &Response,
    id: Id,
    current: Option<Rgba>,
    tip: &str,
    allow_none: bool,
    placement: Placement,
) -> Option<Option<Rgba>> {
    let mut out = None;
    let ctx = &resp.ctx;
    let screen = ctx.content_rect().shrink(10.);
    let height = 540_f32.min(screen.height());
    let max_height = (height - 36.).max(140.);
    let width = WIDTH + 34.;
    let rect = resp.rect;
    // Laisser l’échantillon ou la page visible pendant le choix.
    let (x, y) = match placement {
        Placement::Sidebar(right) => (right + 18., rect.center().y - 210.),
        Placement::Notes => (rect.right() - width, rect.top() - height - 5.),
        Placement::Tool => (
            rect.left(),
            if rect.top() > screen.center().y {
                rect.top() - height - 6.
            } else {
                rect.bottom() + 6.
            },
        ),
    };
    let origin = pos2(
        x.clamp(screen.left(), (screen.right() - width).max(screen.left())),
        y.clamp(screen.top(), (screen.bottom() - height).max(screen.top())),
    );
    egui::Popup::from_toggle_button_response(resp)
        .id(id)
        .anchor(origin)
        .align(egui::RectAlign::BOTTOM_START)
        .align_alternatives(&[])
        .width(WIDTH + 32.)
        .frame(
            egui::Frame::popup(&ctx.global_style())
                .fill(theme::SURFACE)
                .inner_margin(egui::Margin::same(16))
                .corner_radius(theme::R_LG),
        )
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(WIDTH);
            ui.set_max_height(max_height);
            let answer = egui::ScrollArea::vertical()
                .max_height(max_height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    picker_ui(
                        ui,
                        id.with("draft"),
                        current,
                        tip,
                        allow_none,
                        resp.clicked(),
                    )
                })
                .inner;
            match answer {
                Choice::Pending => {}
                Choice::Cancel => ui.close(),
                Choice::Apply(c) => {
                    out = Some(c);
                    ui.close();
                }
            }
        });
    out
}

fn role_id(scope: &str, index: usize) -> Id {
    Id::unique(("role-color", scope, index))
}
fn field(ui: &mut Ui, width: f32, label: &str, c: Option<Rgba>, open: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(width, 32.), Sense::click());
    let p = ui.painter();
    p.rect_filled(
        r,
        9.,
        if open {
            theme::ORANGE_WASH
        } else if resp.hovered() {
            theme::HOVER
        } else {
            theme::SURFACE
        },
    );
    p.rect_stroke(
        r,
        9.,
        Stroke::new(
            1.,
            if open {
                theme::ORANGE
            } else {
                theme::BORDER_STRONG
            },
        ),
        StrokeKind::Inside,
    );
    let center = r.left_center() + vec2(15., 0.);
    p.circle_filled(
        center,
        8.5,
        c.map(|x| x.to_egui()).unwrap_or(Color32::WHITE),
    );
    p.circle_stroke(center, 8.5, Stroke::new(0.8, Color32::from_black_alpha(38)));
    if c.is_none() {
        p.line_segment(
            [center + vec2(-6., 6.), center + vec2(6., -6.)],
            Stroke::new(1.5, theme::SPELL),
        );
    }
    p.text(
        r.left_center() + vec2(28., 0.),
        Align2::LEFT_CENTER,
        label,
        theme::semibold(11.5),
        theme::INK,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
pub fn style_controls(ui: &mut Ui, scope: &str, style: &mut Style, wide: bool) {
    let saved = book(ui.ctx()).personal;
    let presets = |ui: &mut Ui, s: &mut Style| {
        ui.spacing_mut().item_spacing.x = 4.;
        for (label, preset) in PALETTES {
            if dot(ui, preset.accent, *s == preset, 26.)
                .on_hover_text(label)
                .clicked()
            {
                *s = preset;
            }
        }
        if !wide {
            let active = s.custom().is_some();
            if let Some(last) = saved {
                if widgets::chip(ui, "Ma palette", active)
                    .on_hover_text("Retrouver mes trois dernières couleurs personnalisées")
                    .clicked()
                {
                    *s = last;
                }
            } else {
                let name = PALETTES
                    .iter()
                    .find(|(_, v)| v == s)
                    .map_or("Perso", |p| p.0);
                ui.label(
                    RichText::new(name)
                        .font(theme::semibold(12.))
                        .color(s.accent.to_egui()),
                );
            }
        }
    };
    if !wide {
        ui.horizontal(|ui| presets(ui, style));
        ui.add_space(4.);
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.;
        if wide {
            presets(ui, style);
            ui.add_space(5.);
        }
        let w = if wide {
            91.
        } else {
            ((ui.available_width() - 10.) / 3.).floor()
        };
        for (i, (label, tip)) in [
            ("Titres", "Titres et traits"),
            ("Fond", "Fond des blocs"),
            ("Surligné", "Surlignage"),
        ]
        .iter()
        .enumerate()
        {
            let c = [style.accent, style.wash, style.mark][i];
            let id = role_id(scope, i);
            let open = egui::Popup::is_id_open(ui.ctx(), id);
            let resp = field(ui, w, label, Some(c), open).on_hover_text(format!(
                "{} · {}",
                tip,
                c.to_hex()
            ));
            let placement = if wide {
                Placement::Notes
            } else {
                Placement::Sidebar(ui.max_rect().right())
            };
            if let Some(Some(chosen)) = popup_at(&resp, id, Some(c), tip, false, placement) {
                match i {
                    0 => style.accent = chosen,
                    1 => style.wash = chosen,
                    _ => style.mark = chosen,
                }
                if let Some(custom) = style.custom() {
                    update(ui.ctx(), |b| b.personal = Some(custom));
                }
            }
        }
        if let Some(last) = saved.filter(|last| wide && style != last) {
            if widgets::icon_btn(
                ui,
                ph::ARROW_COUNTER_CLOCKWISE,
                "Retrouver ma palette",
                false,
            )
            .clicked()
            {
                *style = last;
            }
        }
    });
    // L’aperçu suit le curseur avant validation, sans changer les valeurs choisies.
    if !wide {
        let shown = preview(ui.ctx(), scope, *style);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 43.), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, 9., shown.wash.to_egui());
        p.rect_filled(
            Rect::from_min_size(r.left_top() + vec2(6., 6.), vec2(3., 31.)),
            2.,
            shown.accent.to_egui(),
        );
        p.text(
            r.left_center() + vec2(17., 0.),
            Align2::LEFT_CENTER,
            "À retenir",
            theme::bold(13.),
            shown.accent.to_egui(),
        );
        let mark = Rect::from_center_size(r.right_center() - vec2(53., 0.), vec2(80., 19.));
        p.rect_filled(mark, 3., shown.mark.to_egui());
        p.text(
            mark.center(),
            Align2::CENTER_CENTER,
            "Mot clé",
            theme::semibold(12.),
            theme::INK,
        );
    }
}
pub fn preview(ctx: &Context, scope: &str, mut style: Style) -> Style {
    for (i, c) in [&mut style.accent, &mut style.wash, &mut style.mark]
        .into_iter()
        .enumerate()
    {
        let id = role_id(scope, i);
        if egui::Popup::is_id_open(ctx, id) {
            if let Some(p) = ctx.data_mut(|d| d.get_temp::<Picker>(id.with("draft"))) {
                *c = p.color;
            }
        }
    }
    style
}

// Les options d'encadré sont déjà dans une fenêtre contextuelle. On utilise
// cette même fenêtre pour choisir une couleur sans fermer le menu parent.
pub fn box_fields(
    ui: &mut Ui,
    fill: Option<Rgba>,
    accent: Option<Rgba>,
    reset: bool,
) -> (bool, Option<(bool, Option<Rgba>)>) {
    let key = Id::unique("box-color-role");
    let mut edit = if reset {
        None
    } else {
        ui.data_mut(|d| d.get_temp::<bool>(key))
    };
    let mut out = None;
    let active = edit.is_some();
    if let Some(bg) = edit {
        let tip = if bg {
            "Fond de l’encadré"
        } else {
            "Barre de couleur"
        };
        ui.set_max_height(ui.ctx().content_rect().height() - 60.);
        let result = egui::ScrollArea::vertical()
            .max_height(ui.ctx().content_rect().height() - 60.)
            .show(ui, |ui| {
                picker_ui(
                    ui,
                    key.with(bg),
                    if bg { fill } else { accent },
                    tip,
                    true,
                    false,
                )
            })
            .inner;
        match result {
            Choice::Pending => {}
            Choice::Cancel => edit = None,
            Choice::Apply(c) => {
                out = Some((bg, c));
                edit = None;
            }
        }
    } else {
        ui.horizontal(|ui| {
            for (is_bg, title, c) in [
                (true, "Fond de l’encadré", fill),
                (false, "Barre de couleur", accent),
            ] {
                if field(ui, 145., title, c, false).clicked() {
                    ui.data_mut(|d| {
                        d.insert_temp(key.with(is_bg), Picker::new(c.unwrap_or(ORANGE)))
                    });
                    edit = Some(is_bg);
                }
            }
        });
    }
    ui.data_mut(|d| {
        if let Some(bg) = edit {
            d.insert_temp(key, bg);
        } else {
            d.remove::<bool>(key);
        }
    });
    (active, out)
}

pub fn more(ui: &mut Ui, c: Rgba, title: &str) -> Option<Rgba> {
    let id = ui.next_auto_id().with("picker");
    let (r, resp) = ui.allocate_exact_size(vec2(25., 25.), Sense::click());
    let p = ui.painter();
    for i in 0..24 {
        let angle = i as f32 * std::f32::consts::TAU / 24.;
        let v = vec2(angle.cos(), angle.sin());
        p.circle_filled(
            r.center() + v * 9.,
            2.,
            hsv(i as f32 / 24., 0.8, 0.94).to_egui(),
        );
    }
    p.circle_filled(r.center(), 6., c.to_egui());
    p.circle_stroke(r.center(), 6., Stroke::new(0.5, theme::BORDER_STRONG));
    popup(
        &resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(title),
        id,
        Some(c),
        title,
        false,
    )
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        composer::{self, Block},
        model::{Document, Kind},
    };
    #[test]
    fn parse_and_edit_rgb() {
        assert_eq!(parse_hex(" #Fa1 "), Some(Rgba::hex(0xffaa11)));
        assert_eq!(parse_hex("12fEe1"), Some(Rgba::hex(0x12fee1)));
        for s in ["#GG11AF", "####123", "11223344", "éèe", ""] {
            assert_eq!(parse_hex(s), None);
        }
        for c in theme::SWATCHES {
            let mut p = Picker::new(c);
            p.sample();
            assert_eq!(p.color, c);
        }
        let mut p = Picker::new(Rgba::hex(0x1492ff));
        let hue = p.hue;
        p.select(Rgba::hex(0x888888));
        assert_eq!(p.hue, hue);
        p.hex = "invalide".into();
        p.edit_hex();
        assert_eq!(p.color, Rgba::hex(0x888888));
        p.hex = "#def".into();
        p.edit_hex();
        assert_eq!(p.color, Rgba::hex(0xddeeff));
    }
    #[test]
    fn favorites_roundtrip_without_touching_preferences() {
        let mut b = Book::default();
        let path = std::env::temp_dir().join(format!(
            "workyt-colors-{}-{}.json",
            std::process::id(),
            crate::model::new_id()
        ));
        for c in theme::SWATCHES {
            b.toggle(c);
            b.remember(c);
        }
        b.remember(ORANGE);
        b.remember(ORANGE);
        assert_eq!(b.recent.len(), COLUMNS);
        assert_eq!(b.recent[0], ORANGE);
        assert_eq!(b.recent.iter().filter(|x| **x == ORANGE).count(), 1);
        b.personal = Some(Style {
            accent: ORANGE,
            ..PALETTES[1].1
        });
        b.save(&path).unwrap();
        let mut loaded = Book::load(&path);
        assert_eq!(b, loaded);
        loaded.toggle(ORANGE);
        loaded.save(&path).unwrap();
        assert_eq!(Book::load(&path).favorites.len(), 19);
        assert!(!Book::load(&path).favorites.contains(&ORANGE));
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn custom_palette_roundtrip_and_recolor() {
        let custom = Style {
            accent: Rgba::hex(0x7c092b),
            wash: Rgba::hex(0xfff4de),
            mark: Rgba::hex(0xabdcfe),
        };
        let mut doc = Document::new("Couleurs", 794., 1123.);
        doc.pages[0].elements = custom.build(Block::Note, false);
        doc.pages[0].elements.extend(custom.table(
            &[vec!["Terme", "Exemple"], vec!["a", "b"]],
            2,
            true,
        ));
        let mut loaded = Document::from_json(&doc.to_json()).unwrap();
        let target = Style {
            accent: Rgba::hex(0xffee99),
            ..PALETTES[2].1
        };
        for e in &mut loaded.pages[0].elements {
            assert_eq!(e.palette, Some(custom));
            composer::recolor(e, target);
        }
        let Kind::Text(note) = &loaded.pages[0].elements[0].kind else {
            panic!()
        };
        assert_eq!(note.mark, target.mark);
        assert_eq!(note.fill, Some(target.wash));
        let Kind::Text(cell) = &loaded.pages[0].elements[1].kind else {
            panic!()
        };
        assert_eq!(cell.fill, Some(target.accent));
        assert_eq!(cell.color, contrast(target.accent));
    }
}

#[cfg(test)]
mod interaction {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, Pos2};
    #[test]
    fn choosing_adding_and_removing_in_one_session() {
        check_picker(false);
    }
    #[test]
    fn colors_in_notes_modal_survive_creation() {
        check_picker(true);
    }
    fn check_picker(notes: bool) {
        use crate::{art::ArtCache, editor::Editor, model::Document};
        let mut ed = Editor::new(Document::new("", 794., 1123.), None);
        let mut art = ArtCache::default();
        let mut st = crate::ui::notes::State::default();
        st.start(&ed, PALETTES[0].1, false);
        st.draft.notes = "Un mot | Sa définition".into();
        let ctx = Context::default();
        crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut style = PALETTES[0].1;
        let mut time = 0.;
        let screen = Rect::from_min_size(
            Pos2::ZERO,
            if notes {
                vec2(1280., 730.)
            } else {
                vec2(960., 600.)
            },
        );
        let mut frame = |events: Vec<Event>| {
            time += 0.08;
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                time: Some(time),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                if notes {
                    crate::ui::notes::show(ui.ctx(), &mut st, &mut ed, &mut art, time);
                } else {
                    ui.set_width(270.);
                    style_controls(ui, "composer", &mut style, false);
                }
            });
            output.textures_delta.clear();
            output
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t) if s.clip_rect.contains(t.pos + t.galley.size() * 0.5) => {
                        Some((t.galley.job.text.clone(), t.pos + t.galley.size() * 0.5))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        };
        let mut click = |target: &str| {
            for _ in 0..3 {
                frame(vec![]);
            }
            let shapes = frame(vec![]);
            let pos = shapes
                .iter()
                .rev()
                .find(|(text, _)| text.trim() == target || text.ends_with(&format!("  {target}")))
                .unwrap_or_else(|| panic!("{target} absent {shapes:?}"))
                .1;
            assert!(screen.contains(pos));
            frame(vec![Event::PointerMoved(pos), button(pos, true)]);
            frame(vec![button(pos, false)]);
            if target.starts_with('#') {
                let modifiers = Modifiers {
                    ctrl: true,
                    command: true,
                    ..Default::default()
                };
                frame(vec![
                    Event::Key {
                        key: egui::Key::A,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers,
                    },
                    Event::Paste("#1163DE".into()),
                ]);
            }
        };
        click("Titres");
        click("#086864");
        click(ph::HEART);
        assert_eq!(book(&ctx).favorites, vec![Rgba::hex(0x1163de)]);
        click("Appliquer");
        assert_eq!(book(&ctx).recent, vec![Rgba::hex(0x1163de)]);
        click("Fond");
        click(ph::HEART);
        assert_eq!(book(&ctx).favorites.len(), 2);
        click(ph::HEART);
        // Les deux panneaux ont un bouton « Annuler ». Le sélecteur est au premier plan.
        click(ph::X);
        if notes {
            click("Créer la fiche");
            assert!(!st.open);
            style = ed.doc.pages[0].elements[0].palette.unwrap();
            let svg = crate::export::page_svg(
                &egui::Painter::new(ctx.clone(), egui::LayerId::background(), Rect::EVERYTHING),
                &ed.doc,
                &ed.doc.pages[0],
                false,
            );
            assert!(svg.to_ascii_lowercase().contains("#1163de"));
        }
        assert_eq!(book(&ctx).favorites, vec![Rgba::hex(0x1163de)]);
        assert_eq!(style.accent, Rgba::hex(0x1163de));
        assert_eq!(style.wash, PALETTES[0].1.wash);
        assert_eq!(book(&ctx).personal, Some(style));
    }
}
