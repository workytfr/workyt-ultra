//! Cours, Fiches et Forum, en application : une barre d'outils fixe en haut, la
//! bibliothèque de cours en tuiles avec les matières dans une colonne à gauche, et les
//! fiches et le forum en deux volets (la liste à gauche, la lecture à droite), comme une
//! messagerie. Couleurs, police et icônes restent celles de Workyt.

use super::{detail, error_card, loading, Hub};
use crate::art::ArtCache;
use crate::theme;
use crate::ui::members::Members;
use crate::ui::site::{self, Status};
use crate::ui::{widgets, Action};
use crate::workyt::members::Member;
use crate::workyt::{CourseCard, FicheCard, QuestionCard};
use egui::epaint::Shadow;
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, Layout, Painter, Rect, Sense, Stroke,
    TextureHandle, Ui, UiBuilder,
};
use egui_phosphor::regular as ph;

/// Hauteur des barres d'outils.
pub const BAR_H: f32 = 60.0;
/// Colonne des matières, dans la bibliothèque de cours.
const FILTERS_W: f32 = 236.0;
/// En dessous, un seul volet à la fois (liste, ou lecture avec un bouton retour).
pub const SPLIT_MIN: f32 = 860.0;

pub const NIVEAUX: [&str; 16] = [
    "6ème",
    "5ème",
    "4ème",
    "3ème",
    "Seconde",
    "Première",
    "Terminale",
    "BTS",
    "Prépa",
    "Licence 1",
    "Licence 2",
    "Licence 3",
    "Master 1",
    "Master 2",
    "Doctorat",
    "Autre",
];

pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n > 1 { many } else { one })
}

// ───────────── Briques d'application ─────────────

/// Barre d'outils fixe : fond papier, filet en bas, contenu aligné au centre.
pub fn bar(ui: &mut Ui, r: Rect, add: impl FnOnce(&mut Ui)) {
    let p = ui.painter();
    p.rect_filled(r, 0.0, theme::PAPER);
    p.hline(
        r.x_range(),
        r.bottom() - 0.5,
        Stroke::new(1.0, theme::BORDER),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(r.shrink2(vec2(18.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.set_clip_rect(r);
            ui.spacing_mut().item_spacing.x = 8.0;
            add(ui);
        },
    );
}

/// Titre de barre : icône Workyt, nom de la rubrique, compteur discret.
pub fn bar_title(ui: &mut Ui, art: &mut ArtCache, icon: &str, title: &str, sub: &str) {
    let ctx = ui.ctx().clone();
    let p = ui.painter().clone();
    let g = p.layout_no_wrap(title.to_string(), site::font_semi(19.0), theme::INK);
    let s = p.layout_no_wrap(sub.to_string(), site::font(13.0), theme::MUTED);
    let w = 30.0
        + g.size().x
        + if sub.is_empty() {
            0.0
        } else {
            10.0 + s.size().x
        };
    let (r, _) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
    site::icon_at(
        &p,
        art,
        &ctx,
        icon,
        Rect::from_center_size(pos2(r.left() + 11.0, r.center().y), vec2(22.0, 22.0)),
        theme::ORANGE,
    );
    p.galley(
        pos2(r.left() + 30.0, r.center().y - g.size().y * 0.5),
        g.clone(),
        theme::INK,
    );
    if !sub.is_empty() {
        p.galley(
            pos2(
                r.left() + 40.0 + g.size().x,
                r.center().y - s.size().y * 0.5 + 1.0,
            ),
            s,
            theme::MUTED,
        );
    }
}

/// Champ de recherche compact, à recherche instantanée : la liste se recharge
/// 400 ms après la dernière frappe, tout de suite sur Entrée ou en vidant le champ.
pub fn search_field(ui: &mut Ui, id: &str, text: &mut String, hint: &str, w: f32) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
    let edit_id = egui::Id::new(("search", id));
    let focused = ui.ctx().memory(|m| m.has_focus(edit_id));
    let p = ui.painter().clone();
    p.rect(
        rect,
        CornerRadius::same(10),
        theme::SURFACE,
        Stroke::new(
            1.0,
            if focused {
                theme::ORANGE
            } else {
                theme::BORDER_STRONG
            },
        ),
        egui::StrokeKind::Inside,
    );
    if focused {
        p.rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(12),
            Stroke::new(2.0, theme::ORANGE.gamma_multiply(0.18)),
            egui::StrokeKind::Inside,
        );
    }
    p.text(
        pos2(rect.left() + 16.0, rect.center().y),
        Align2::CENTER_CENTER,
        ph::MAGNIFYING_GLASS,
        egui::FontId::proportional(15.0),
        theme::MUTED,
    );
    let clear_w = if text.is_empty() { 0.0 } else { 28.0 };
    let inner = Rect::from_min_max(
        pos2(rect.left() + 32.0, rect.top()),
        pos2(rect.right() - 8.0 - clear_w, rect.bottom()),
    );
    // Enfant libre : n'avance pas le curseur du parent (le champ a déjà sa place).
    let (changed, mut go) = {
        let ui = &mut ui.new_child(
            UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let r = ui.add(
            egui::TextEdit::singleline(text)
                .id(edit_id)
                .hint_text(egui::RichText::new(hint).color(theme::MUTED))
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::ZERO)
                .min_size(vec2(0.0, 34.0))
                .vertical_align(Align::Center)
                .desired_width(f32::INFINITY)
                .font(site::font(14.0))
                .text_color(theme::INK),
        );
        (
            r.changed(),
            r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)),
        )
    };
    if !text.is_empty() {
        let cr =
            Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), vec2(22.0, 22.0));
        let resp = ui.interact(cr, edit_id.with("clear"), Sense::click());
        p.circle_filled(
            cr.center(),
            9.0,
            if resp.hovered() {
                theme::BORDER_STRONG
            } else {
                theme::BORDER
            },
        );
        p.text(
            cr.center(),
            Align2::CENTER_CENTER,
            ph::X,
            egui::FontId::proportional(11.0),
            theme::INK2,
        );
        if resp.on_hover_text("Effacer").clicked() {
            text.clear();
            go = true;
        }
    }
    // Recherche instantanée, avec un petit délai pour ne pas interroger à chaque lettre.
    let now = ui.input(|i| i.time);
    let key = edit_id.with("pending");
    if changed {
        ui.ctx().data_mut(|d| d.insert_temp(key, now));
    }
    if let Some(t) = ui.ctx().data(|d| d.get_temp::<f64>(key)) {
        if go || now - t >= 0.4 {
            ui.ctx().data_mut(|d| d.remove::<f64>(key));
            go = true;
        } else {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(80));
        }
    }
    go
}

/// Ligne de menu déroulant, cochée quand elle est choisie.
fn menu_item(ui: &mut Ui, text: &str, on: bool) -> egui::Response {
    let (r, resp) =
        ui.allocate_exact_size(vec2(ui.available_width().max(180.0), 30.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(r, CornerRadius::same(6), theme::HOVER);
    }
    if on {
        p.text(
            pos2(r.left() + 14.0, r.center().y),
            Align2::CENTER_CENTER,
            ph::CHECK,
            egui::FontId::proportional(14.0),
            theme::ORANGE_DARK,
        );
    }
    p.text(
        pos2(r.left() + 30.0, r.center().y),
        Align2::LEFT_CENTER,
        text,
        if on {
            site::font_semi(13.5)
        } else {
            site::font(13.5)
        },
        theme::INK,
    );
    resp
}

/// Menu « Niveau » de la barre d'outils. Vrai si le choix change.
fn level_menu(ui: &mut Ui, cur: &mut String) -> bool {
    let label = if cur.is_empty() {
        "Tous les niveaux".to_string()
    } else {
        cur.clone()
    };
    let resp = widgets::secondary(
        ui,
        ph::GRADUATION_CAP,
        &format!("{label}   {}", ph::CARET_DOWN),
        Some(theme::ORANGE_DARK),
    );
    let mut changed = false;
    egui::Popup::from_toggle_button_response(&resp)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_min_width(200.0);
            for l in std::iter::once("").chain(NIVEAUX[..15].iter().copied()) {
                if menu_item(
                    ui,
                    if l.is_empty() { "Tous les niveaux" } else { l },
                    *cur == l,
                )
                .clicked()
                    && *cur != l
                {
                    *cur = l.to_string();
                    changed = true;
                }
            }
        });
    changed
}

/// Volet défilant, avec une colonne centrée de largeur maximale.
pub fn pane(
    ui: &mut Ui,
    r: Rect,
    id: &str,
    max_w: f32,
    pad: f32,
    to_top: bool,
    add: impl FnOnce(&mut Ui),
) {
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(r)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_clip_rect(r);
            let mut sa = egui::ScrollArea::vertical()
                .id_salt(id)
                .auto_shrink([false, false]);
            if to_top {
                sa = sa.vertical_scroll_offset(0.0);
            }
            sa.show(ui, |ui| {
                let w = (ui.available_width() - pad * 2.0).min(max_w).max(240.0);
                let side = ((ui.available_width() - w) * 0.5).max(0.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(side);
                    ui.vertical(|ui| {
                        ui.set_width(w);
                        ui.add_space(pad.min(28.0));
                        add(ui);
                        ui.add_space(40.0);
                    });
                });
            });
        },
    );
}

/// Rien d'ouvert : une grande icône Workyt et deux lignes.
pub fn empty_state(ui: &mut Ui, r: Rect, art: &mut ArtCache, icon: &str, title: &str, sub: &str) {
    let ctx = ui.ctx().clone();
    let p = ui.painter();
    let c = r.center() - vec2(0.0, 30.0);
    site::icon_at(
        p,
        art,
        &ctx,
        icon,
        Rect::from_center_size(c, vec2(72.0, 72.0)),
        widgets::lerp(theme::PAPER2, theme::ORANGE, 0.4),
    );
    p.text(
        c + vec2(0.0, 62.0),
        Align2::CENTER_CENTER,
        title,
        site::font_semi(17.0),
        theme::INK,
    );
    p.text(
        c + vec2(0.0, 88.0),
        Align2::CENTER_CENTER,
        sub,
        site::font(13.5),
        theme::MUTED,
    );
}

/// Bas de liste : charge la page suivante dès qu'il devient visible.
fn more_sentinel(ui: &mut Ui, more: bool, busy: bool) -> bool {
    if !more {
        return false;
    }
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
    if busy {
        ui.put(
            Rect::from_center_size(r.center(), vec2(20.0, 20.0)),
            egui::Spinner::new(),
        );
        return false;
    }
    ui.is_rect_visible(r)
}

/// Petit surtitre de matière : icône et nom en capitales orange.
fn mini_kicker(
    p: &Painter,
    icon: Option<&TextureHandle>,
    left_center: egui::Pos2,
    text: &str,
    max_w: f32,
) -> f32 {
    let mut x = left_center.x;
    if let Some(t) = icon {
        p.image(
            t.id(),
            Rect::from_center_size(pos2(x + 7.0, left_center.y), vec2(15.0, 15.0)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        x += 20.0;
    }
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &text.to_uppercase(),
        0.0,
        egui::TextFormat {
            font_id: site::font_semi(10.5),
            color: theme::ORANGE_DARK,
            extra_letter_spacing: 1.1,
            ..Default::default()
        },
    );
    job.wrap.max_width = (max_w - (x - left_center.x)).max(30.0);
    job.wrap.max_rows = 1;
    job.wrap.overflow_character = Some('…');
    let g = p.layout_job(job);
    let w = g.size().x;
    p.galley(
        pos2(x, left_center.y - g.size().y * 0.5),
        g,
        theme::ORANGE_DARK,
    );
    x + w - left_center.x
}

/// Compteur « icône nombre » aligné à droite ; renvoie le bord gauche.
pub(super) fn counter(p: &Painter, right: f32, cy: f32, icon: CounterIcon, n: u64) -> f32 {
    let g = p.layout_no_wrap(n.to_string(), site::font(12.5), theme::INK2);
    let x = right - g.size().x;
    p.galley(pos2(x, cy - g.size().y * 0.5), g, theme::INK2);
    match icon {
        CounterIcon::Glyph(s) => {
            p.text(
                pos2(x - 4.0, cy),
                Align2::RIGHT_CENTER,
                s,
                egui::FontId::proportional(15.0),
                theme::MUTED,
            );
        }
        CounterIcon::Tex(t) => {
            p.image(
                t.id(),
                Rect::from_center_size(pos2(x - 11.0, cy), vec2(15.0, 15.0)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    }
    x - 22.0
}

pub(super) enum CounterIcon<'a> {
    Glyph(&'a str),
    Tex(&'a TextureHandle),
}

/// Ligne de liste : surlignée quand elle est ouverte (liseré orange à gauche).
fn row(
    ui: &mut Ui,
    h: f32,
    selected: bool,
    paint: impl FnOnce(&Painter, Rect) -> Rect,
) -> (egui::Response, Rect) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(r, 0.0, theme::ORANGE_WASH);
        p.rect_filled(Rect::from_min_size(r.min, vec2(3.0, h)), 0.0, theme::ORANGE);
    } else if resp.hovered() {
        p.rect_filled(r, 0.0, theme::HOVER);
    }
    p.hline(
        r.left() + 18.0..=r.right(),
        r.bottom() - 0.5,
        Stroke::new(1.0, theme::DIVIDER),
    );
    let author = if ui.is_rect_visible(r) {
        paint(p, r.shrink2(vec2(16.0, 14.0)))
    } else {
        Rect::NOTHING
    };
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    (resp, author)
}

fn author_line(
    p: &Painter,
    members: &mut Members,
    member: &Member,
    level: &str,
    left: f32,
    right: f32,
    y: f32,
) -> Rect {
    if right - left < 22. {
        return Rect::NOTHING;
    }
    members.avatar(p, pos2(left + 10., y), 11., member);
    let name = member.label();
    let x = left + 26.;
    let width = (right - x).max(1.);
    let text = site::clamp(p, name, site::font_semi(12.5), theme::INK2, width, 1, None);
    let end = x + text.size().x;
    p.galley(pos2(x, y - text.size().y * 0.5), text, theme::INK2);
    if !level.is_empty() && right - end > 36. {
        let detail = site::clamp(
            p,
            &format!(" · {level}"),
            site::font(12.5),
            theme::MUTED,
            right - end,
            1,
            None,
        );
        p.galley(pos2(end, y - detail.size().y * 0.5), detail, theme::MUTED);
    }
    Rect::from_min_max(pos2(left, y - 12.), pos2(end, y + 12.))
}

// Le nom et le portrait ouvrent le profil. Le reste de la ligne ouvre le contenu.
fn open_content(resp: egui::Response, area: Rect, member: &Member, members: &mut Members) -> bool {
    if !member.id.is_empty()
        && resp
            .interact_pointer_pos()
            .or_else(|| resp.hover_pos())
            .is_some_and(|p| area.contains(p))
    {
        if resp.clicked() {
            members.open(&resp.ctx, member);
        }
        resp.on_hover_text(format!("Voir le profil de {}", member.label()));
        false
    } else {
        resp.clicked()
    }
}

// ───────────── Cours : bibliothèque ─────────────

pub fn courses(ui: &mut Ui, hub: &mut Hub, art: &mut ArtCache, actions: &mut Vec<Action>) {
    if hub.course.active() {
        detail::course_view(ui, hub, art, actions);
        return;
    }
    let ctx = ui.ctx().clone();
    let full = ui.max_rect();
    let bar_r = Rect::from_min_size(full.min, vec2(full.width(), BAR_H));
    let body = Rect::from_min_max(pos2(full.left(), bar_r.bottom()), full.max);
    let mut reload = false;
    let mut more = false;
    let mut open: Option<String> = None;

    let n = hub.courses.total.max(hub.courses.items.len() as u64) as usize;
    let sub = if hub.courses.loaded {
        plural(n, "cours", "cours")
    } else {
        String::new()
    };
    bar(ui, bar_r, |ui| {
        bar_title(ui, art, "cours", "Cours", &sub);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let w = (ui.available_width() - 200.0).clamp(180.0, 340.0);
            reload |= search_field(ui, "courses", &mut hub.c_query, "Rechercher un cours…", w);
            reload |= level_menu(ui, &mut hub.c_level);
        });
    });

    // Colonne des matières, qui défile à part.
    let narrow = body.width() < 760.0;
    let filters = Rect::from_min_size(
        body.min,
        vec2(if narrow { 0.0 } else { FILTERS_W }, body.height()),
    );
    let main = Rect::from_min_max(pos2(filters.right(), body.top()), body.max);
    if !narrow {
        ui.painter().rect_filled(filters, 0.0, theme::PAPER);
        ui.painter().vline(
            filters.right() - 0.5,
            filters.y_range(),
            Stroke::new(1.0, theme::BORDER),
        );
        let subjects = hub.subjects.clone();
        pane(
            ui,
            filters.shrink2(vec2(10.0, 0.0)),
            "c-subjects",
            FILTERS_W,
            0.0,
            false,
            |ui| {
                ui.add_space(14.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    site::label(ui, "Matières");
                });
                ui.add_space(8.0);
                if site::subject_row(
                    ui,
                    art,
                    "revelation",
                    "Toutes les matières",
                    hub.c_subject.is_empty(),
                )
                .clicked()
                    && !hub.c_subject.is_empty()
                {
                    hub.c_subject.clear();
                    reload = true;
                }
                for s in &subjects {
                    if site::subject_row(ui, art, site::subject_icon(s), s, hub.c_subject == *s)
                        .clicked()
                    {
                        hub.c_subject = if hub.c_subject == *s {
                            String::new()
                        } else {
                            s.clone()
                        };
                        reload = true;
                    }
                }
            },
        );
    }
    let to_top = hub.to_top;
    pane(ui, main, "c-grid", 1600.0, 24.0, to_top, |ui| {
        if let Some(e) = hub.courses.error.clone() {
            reload |= error_card(ui, &e);
            return;
        }
        if !hub.courses.loaded {
            loading(ui, "Chargement des cours…");
            return;
        }
        if hub.courses.items.is_empty() {
            ui.label(
                egui::RichText::new(
                    "Aucun cours ne correspond : essaie d'autres mots ou un autre niveau.",
                )
                .font(site::font(14.5))
                .color(theme::INK2),
            );
        }
        let items = hub.courses.items.clone();
        let avail = ui.available_width();
        let gap = 18.0;
        let cols = ((avail + gap) / (230.0 + gap)).floor().clamp(1.0, 6.0) as usize;
        let cw = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
        let cover_h = (cw * 0.56).round();
        let h = cover_h + 122.0;
        for (ri, chunk) in items.chunks(cols).enumerate() {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (j, c) in chunk.iter().enumerate() {
                    let i = ri * cols + j;
                    let tex = c.image.as_ref().and_then(|u| hub.imgs.get(&ctx, u).0);
                    let icon = site::icon_tex(
                        art,
                        &ctx,
                        site::subject_icon(&c.matiere),
                        15.0,
                        theme::ORANGE,
                    );
                    let big = if tex.is_none() {
                        site::icon_tex(
                            art,
                            &ctx,
                            site::subject_icon(&c.matiere),
                            64.0,
                            widgets::lerp(site::PAPER2, theme::ORANGE, 0.45),
                        )
                    } else {
                        None
                    };
                    if course_tile(
                        ui,
                        &mut hub.members,
                        vec2(cw, h),
                        cover_h,
                        i,
                        c,
                        tex.as_ref(),
                        icon.as_ref(),
                        big.as_ref(),
                    ) {
                        open = Some(c.id.clone());
                    }
                }
            });
            ui.add_space(gap);
        }
        more = more_sentinel(ui, hub.courses.more(), hub.courses.busy());
    });
    if reload {
        hub.courses.error = None;
        hub.to_top = true;
        hub.load_courses(&ctx, 1);
    } else if more {
        let next = hub.courses.page + 1;
        hub.load_courses(&ctx, next);
    }
    if let Some(id) = open {
        hub.open_course(&ctx, &id);
    }
}

#[allow(clippy::too_many_arguments)]
fn course_tile(
    ui: &mut Ui,
    members: &mut Members,
    size: egui::Vec2,
    cover_h: f32,
    i: usize,
    c: &CourseCard,
    tex: Option<&TextureHandle>,
    icon: Option<&TextureHandle>,
    big: Option<&TextureHandle>,
) -> bool {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let h = crate::motion::animate(
        ui.ctx(),
        egui::Id::new(("course-tile", i)),
        if resp.hovered() { 1.0 } else { 0.0 },
        0.15,
        crate::motion::ease_out,
    );
    let p = ui.painter();
    let radius = CornerRadius::same(14);
    if h > 0.01 {
        p.add(
            Shadow {
                offset: [0, 6],
                blur: 20,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(26, 21, 18, (22.0 * h) as u8),
            }
            .as_shape(r, radius),
        );
    }
    p.rect_filled(r, radius, theme::SURFACE);
    // Couverture : image recadrée, ou grande icône de la matière.
    let img = Rect::from_min_size(r.min, vec2(r.width(), cover_h)).shrink(1.0);
    let rr = CornerRadius {
        nw: 13,
        ne: 13,
        sw: 0,
        se: 0,
    };
    match tex {
        Some(t) => {
            let [tw, th] = t.size();
            let (ta, ra) = (tw as f32 / th.max(1) as f32, img.width() / img.height());
            let uv = if ta > ra {
                let k = ra / ta;
                Rect::from_min_max(pos2((1.0 - k) * 0.5, 0.0), pos2((1.0 + k) * 0.5, 1.0))
            } else {
                let k = ta / ra;
                Rect::from_min_max(pos2(0.0, (1.0 - k) * 0.5), pos2(1.0, (1.0 + k) * 0.5))
            };
            p.add(
                egui::epaint::RectShape::filled(img, rr, Color32::WHITE).with_texture(t.id(), uv),
            );
        }
        None => {
            p.rect_filled(img, rr, site::PAPER2);
            if let Some(b) = big {
                p.image(
                    b.id(),
                    Rect::from_center_size(img.center(), vec2(64.0, 64.0)),
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
        }
    }
    if !c.niveau.is_empty() {
        let g = p.layout_no_wrap(c.niveau.clone(), site::font_semi(11.0), theme::INK);
        let pr = Rect::from_min_size(img.min + vec2(10.0, 10.0), g.size() + vec2(16.0, 8.0));
        p.rect_filled(pr, CornerRadius::same(255), Color32::from_white_alpha(235));
        p.galley(pr.center() - g.size() * 0.5, g, theme::INK);
    }
    let x = r.left() + 16.0;
    let w = r.width() - 32.0;
    let mut y = img.bottom() + 20.0;
    if !c.matiere.is_empty() {
        mini_kicker(p, icon, pos2(x, y), &c.matiere, w);
    }
    y += 14.0;
    let t = site::clamp(
        p,
        &c.title,
        site::font_semi(15.5),
        theme::INK,
        w,
        2,
        Some(20.0),
    );
    p.galley(pos2(x, y), t, theme::INK);
    // Pied : chapitres et auteur.
    let fy = r.bottom() - 20.0;
    let fallback = Member::from("Workyt");
    let author = c.authors.first().unwrap_or(&fallback);
    let area = author_line(p, members, author, "", x, r.right() - 72., fy);
    if c.chapters > 0 {
        counter(
            p,
            r.right() - 16.0,
            fy,
            CounterIcon::Glyph(ph::STACK),
            c.chapters as u64,
        );
    }
    p.rect_stroke(
        r,
        radius,
        Stroke::new(1.0, widgets::lerp(theme::BORDER, theme::BORDER_STRONG, h)),
        egui::StrokeKind::Inside,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    open_content(resp, area, author, members)
}

// ───────────── Deux volets : liste à gauche, lecture à droite ─────────────

/// Découpe la zone en volet liste et volet lecture. En fenêtre étroite, un seul des deux.
fn split(full: Rect, open: bool) -> (Option<Rect>, Option<Rect>, bool) {
    if full.width() < SPLIT_MIN {
        return if open {
            (None, Some(full), true)
        } else {
            (Some(full), None, true)
        };
    }
    let w = (full.width() * 0.38).clamp(340.0, 440.0);
    let list = Rect::from_min_size(full.min, vec2(w, full.height()));
    (
        Some(list),
        Some(Rect::from_min_max(pos2(list.right(), full.top()), full.max)),
        false,
    )
}

/// En-tête du volet liste : titre et compteur, réglage à droite, puis la recherche.
#[allow(clippy::too_many_arguments)]
fn list_head(
    ui: &mut Ui,
    r: Rect,
    art: &mut ArtCache,
    icon: &str,
    title: &str,
    sub: &str,
    right: impl FnOnce(&mut Ui),
    search: impl FnOnce(&mut Ui),
) -> Rect {
    let head = Rect::from_min_size(r.min, vec2(r.width(), BAR_H + 50.0));
    let p = ui.painter();
    p.rect_filled(head, 0.0, theme::PAPER);
    p.hline(
        head.x_range(),
        head.bottom() - 0.5,
        Stroke::new(1.0, theme::BORDER),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(
                head.min + vec2(18.0, 0.0),
                vec2(head.width() - 36.0, BAR_H),
            ))
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            bar_title(ui, art, icon, title, sub);
            ui.with_layout(Layout::right_to_left(Align::Center), right);
        },
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(
                head.min + vec2(18.0, BAR_H - 6.0),
                vec2(head.width() - 36.0, 44.0),
            ))
            .layout(Layout::left_to_right(Align::Min)),
        search,
    );
    Rect::from_min_max(pos2(r.left(), head.bottom()), r.max)
}

fn list_pane_bg(ui: &Ui, r: Rect) {
    ui.painter().rect_filled(r, 0.0, theme::SURFACE);
    ui.painter().vline(
        r.right() - 0.5,
        r.y_range(),
        Stroke::new(1.0, theme::BORDER),
    );
}

// ───────────── Fiches ─────────────

pub fn fiches(ui: &mut Ui, hub: &mut Hub, art: &mut ArtCache, actions: &mut Vec<Action>) {
    let ctx = ui.ctx().clone();
    let full = ui.max_rect();
    let (list, read, narrow) = split(full, hub.fiche.active());
    let mut reload = false;
    let mut more = false;
    let mut open: Option<String> = None;
    if let Some(lr) = list {
        list_pane_bg(ui, lr);
        let n = hub.fiches.total.max(hub.fiches.items.len() as u64) as usize;
        let sub = if hub.fiches.loaded {
            n.to_string()
        } else {
            String::new()
        };
        let mut popular = hub.f_popular;
        let rows = list_head(
            ui,
            lr,
            art,
            "fiche",
            "Fiches",
            &sub,
            |ui| {
                let sel = if popular { 1 } else { 0 };
                if let Some(i) = widgets::segmented(
                    ui,
                    "f-sort",
                    &[
                        (ph::CLOCK, "Récentes", "Les plus récentes d'abord"),
                        (ph::FIRE, "Populaires", "Les plus aimées d'abord"),
                    ],
                    sel,
                ) {
                    popular = i == 1;
                }
            },
            |ui| {
                let w = ui.available_width();
                reload |= search_field(ui, "fiches", &mut hub.f_query, "Rechercher une fiche…", w);
            },
        );
        if popular != hub.f_popular {
            hub.f_popular = popular;
            reload = true;
        }
        let sel_id = hub.fiche.id.clone();
        pane(ui, rows, "f-list", f32::INFINITY, 0.0, false, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some(e) = hub.fiches.error.clone() {
                ui.add_space(12.0);
                reload |= error_card(ui, &e);
                return;
            }
            if !hub.fiches.loaded {
                ui.add_space(12.0);
                loading(ui, "Chargement des fiches…");
                return;
            }
            if hub.fiches.items.is_empty() {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Aucune fiche ne correspond.")
                            .font(site::font(14.0))
                            .color(theme::MUTED),
                    )
                });
            }
            let flame = site::icon_tex(art, &ctx, "flamme", 15.0, theme::ORANGE);
            for f in &hub.fiches.items {
                let (resp, area) = row(ui, 120.0, f.id == sel_id, |p, r| {
                    fiche_row(p, r, f, art, &mut hub.members, flame.as_ref())
                });
                if open_content(resp, area, &f.author, &mut hub.members) {
                    open = Some(f.id.clone());
                }
            }
            more = more_sentinel(ui, hub.fiches.more(), hub.fiches.busy());
        });
    }
    if let Some(rr) = read {
        detail::fiche_view(ui, rr, hub, art, actions, narrow);
    }
    if reload {
        hub.fiches.error = None;
        hub.load_fiches(&ctx, 1);
    } else if more {
        let n = hub.fiches.page + 1;
        hub.load_fiches(&ctx, n);
    }
    if let Some(id) = open {
        if id != hub.fiche.id || !hub.fiche.active() {
            hub.open_fiche(&ctx, &id);
        }
    }
}

fn fiche_row(
    p: &Painter,
    mut r: Rect,
    f: &FicheCard,
    art: &mut ArtCache,
    members: &mut Members,
    flame: Option<&TextureHandle>,
) -> Rect {
    let (name, tint) = site::sheet_style(&f.subject);
    let tile = Rect::from_min_size(r.min, vec2(40., 40.));
    p.rect_filled(tile, 12., widgets::lerp(theme::SURFACE, tint, 0.12));
    site::icon_at(p, art, p.ctx(), name, tile.shrink(8.), tint);
    if f.has_pdf || f.files > 0 {
        let (glyph, text) = if f.has_pdf {
            (ph::FILE_PDF, "PDF".into())
        } else {
            (ph::PAPERCLIP, f.files.to_string())
        };
        let at = pos2(tile.center().x, tile.bottom() + 15.);
        p.text(
            at - vec2(3., 0.),
            Align2::RIGHT_CENTER,
            glyph,
            egui::FontId::proportional(14.),
            theme::MUTED,
        );
        p.text(
            at,
            Align2::LEFT_CENTER,
            text,
            site::font_semi(10.5),
            theme::INK2,
        );
    }
    r.min.x += 51.;
    let date = p.layout_no_wrap(f.date.clone(), site::font(11.5), theme::MUTED);
    let ky = r.top() + 8.0;
    p.galley(
        pos2(r.right() - date.size().x, ky - date.size().y * 0.5),
        date.clone(),
        theme::MUTED,
    );
    let subject = if f.subject.is_empty() {
        "Fiche"
    } else {
        &f.subject
    };
    let label = site::clamp(
        p,
        &subject.to_uppercase(),
        site::font_semi(11.0),
        tint,
        (r.width() - date.size().x - 32.).max(20.),
        1,
        None,
    );
    let x = r.left() + label.size().x;
    p.galley(pos2(r.left(), ky - label.size().y / 2.), label, tint);
    if f.certified() {
        let (icon, status) = if f.status == "Certifiée" {
            ("medaille", Status::Green)
        } else {
            ("valide", Status::Sky)
        };
        site::icon_at(
            p,
            art,
            p.ctx(),
            icon,
            Rect::from_center_size(pos2(x + 12., ky), vec2(15., 15.)),
            status.colors().1,
        );
    }
    let title = site::clamp(
        p,
        &f.title,
        site::font_semi(15.5),
        theme::INK,
        r.width(),
        2,
        Some(20.),
    );
    let single = title.rows.len() == 1;
    p.galley(pos2(r.left(), r.top() + 21.), title, theme::INK);
    if single && !f.excerpt.is_empty() {
        let e = site::clamp(
            p,
            &f.excerpt,
            site::font(13.0),
            theme::MUTED,
            r.width(),
            1,
            None,
        );
        p.galley(pos2(r.left(), r.top() + 43.0), e, theme::MUTED);
    }
    let fy = r.bottom() - 9.0;
    let right = counter(
        p,
        r.right(),
        fy,
        CounterIcon::Glyph(ph::CHAT_CIRCLE),
        f.comments,
    );
    let right = match flame {
        Some(t) => counter(p, right - 4.0, fy, CounterIcon::Tex(t), f.likes),
        None => counter(p, right - 4.0, fy, CounterIcon::Glyph(ph::FIRE), f.likes),
    };
    author_line(p, members, &f.author, &f.level, r.left(), right - 8., fy)
}

// ───────────── Forum ─────────────

pub fn forum(ui: &mut Ui, hub: &mut Hub, art: &mut ArtCache, actions: &mut Vec<Action>) {
    let ctx = ui.ctx().clone();
    let full = ui.max_rect();
    let (list, read, narrow) = split(full, hub.thread.active());
    let mut reload = false;
    let mut more = false;
    let mut open: Option<String> = None;
    if let Some(lr) = list {
        list_pane_bg(ui, lr);
        let n = hub.questions.total.max(hub.questions.items.len() as u64) as usize;
        let sub = if hub.questions.loaded {
            n.to_string()
        } else {
            String::new()
        };
        let rows = list_head(
            ui,
            lr,
            art,
            "forum",
            "Forum",
            &sub,
            |ui| {
                if widgets::icon_btn(ui, ph::PLUS, "Poser une question sur workyt.fr", false)
                    .clicked()
                {
                    ui.ctx()
                        .open_url(egui::OpenUrl::new_tab("https://workyt.fr/forum"));
                }
            },
            |ui| {
                let w = ui.available_width();
                reload |=
                    search_field(ui, "forum", &mut hub.q_query, "Rechercher une question…", w);
            },
        );
        let sel_id = hub.thread.id.clone();
        pane(ui, rows, "q-list", f32::INFINITY, 0.0, false, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some(e) = hub.questions.error.clone() {
                ui.add_space(12.0);
                reload |= error_card(ui, &e);
                return;
            }
            if !hub.questions.loaded {
                ui.add_space(12.0);
                loading(ui, "Chargement des questions…");
                return;
            }
            if hub.questions.items.is_empty() {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Aucune question ne correspond.")
                            .font(site::font(14.0))
                            .color(theme::MUTED),
                    )
                });
            }
            for q in hub.questions.items.clone() {
                let icon = site::icon_tex(
                    art,
                    &ctx,
                    site::subject_icon(&q.subject),
                    15.0,
                    theme::ORANGE,
                );
                let (st_icon, label, look) = forum_status(&q);
                let st = site::icon_tex(art, &ctx, st_icon, 13.0, look.colors().1);
                let (resp, area) = row(ui, 112.0, q.id == sel_id, |p, r| {
                    question_row(
                        p,
                        r,
                        &q,
                        icon.as_ref(),
                        st.as_ref(),
                        label,
                        look,
                        &mut hub.members,
                    )
                });
                if open_content(resp, area, &q.author, &mut hub.members) {
                    open = Some(q.id.clone());
                }
            }
            more = more_sentinel(ui, hub.questions.more(), hub.questions.busy());
        });
    }
    if let Some(rr) = read {
        detail::thread_view(ui, rr, hub, art, actions, narrow);
    }
    if reload {
        hub.questions.error = None;
        hub.load_questions(&ctx, 1);
    } else if more {
        let n = hub.questions.page + 1;
        hub.load_questions(&ctx, n);
    }
    if let Some(id) = open {
        if id != hub.thread.id || !hub.thread.active() {
            hub.open_thread(&ctx, &id);
        }
    }
}

/// Icône, libellé et couleurs du statut d'une question, comme sur le site.
pub fn forum_status(q: &QuestionCard) -> (&'static str, &'static str, Status) {
    match q.status.as_str() {
        "Résolue" => ("forum-resolue", "Résolue", Status::Green),
        "Validée" => ("forum-validee", "Validée", Status::Sky),
        "Meilleure" | "Meilleure réponse" => {
            ("forum-meilleure", "Meilleure réponse", Status::Green)
        }
        _ => ("forum-attente", "En attente", Status::Amber),
    }
}

fn question_row(
    p: &Painter,
    r: Rect,
    q: &QuestionCard,
    icon: Option<&TextureHandle>,
    st: Option<&TextureHandle>,
    label: &str,
    look: Status,
    members: &mut Members,
) -> Rect {
    let date = p.layout_no_wrap(q.date.clone(), site::font(11.5), theme::MUTED);
    let ky = r.top() + 8.0;
    p.galley(
        pos2(r.right() - date.size().x, ky - date.size().y * 0.5),
        date.clone(),
        theme::MUTED,
    );
    if !q.subject.is_empty() {
        mini_kicker(
            p,
            icon,
            pos2(r.left(), ky),
            &q.subject,
            r.width() - date.size().x - 16.0,
        );
    }
    let t = site::clamp(
        p,
        &q.title,
        site::font_semi(15.0),
        theme::INK,
        r.width(),
        1,
        None,
    );
    p.galley(pos2(r.left(), r.top() + 20.0), t, theme::INK);
    let e = site::clamp(
        p,
        &q.excerpt,
        site::font(13.0),
        theme::MUTED,
        r.width(),
        1,
        None,
    );
    p.galley(pos2(r.left(), r.top() + 42.0), e, theme::MUTED);
    let fy = r.bottom() - 6.0;
    let mut right = counter(
        p,
        r.right(),
        fy,
        CounterIcon::Glyph(ph::CHAT_CIRCLE),
        q.answers,
    );
    // Statut : icône et libellé colorés, plus discret qu'une pastille dans une liste.
    let (_, fg, _) = look.colors();
    let g = p.layout_no_wrap(label.to_string(), site::font_semi(11.5), fg);
    let x = right - 4.0 - g.size().x;
    p.galley(pos2(x, fy - g.size().y * 0.5), g, fg);
    match st {
        Some(t) => {
            p.image(
                t.id(),
                Rect::from_center_size(pos2(x - 10.0, fy), vec2(13.0, 13.0)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        None => {
            p.circle_filled(pos2(x - 9.0, fy), 3.5, fg);
        }
    }
    right = x - 26.0;
    if q.points > 0 {
        let g = p.layout_no_wrap(
            format!("{} pts", q.points),
            site::font_semi(11.5),
            theme::ORANGE_DARK,
        );
        let gw = g.size().x;
        p.galley(
            pos2(right - gw, fy - g.size().y * 0.5),
            g,
            theme::ORANGE_DARK,
        );
        right -= gw + 12.0;
    }
    author_line(p, members, &q.author, &q.level, r.left(), right - 4., fy)
}
