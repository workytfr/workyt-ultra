//! Les volets de lecture : un cours (sommaire à gauche, feuille au centre, barre d'outils
//! avec fil d'Ariane, précédent / suivant et actions), une fiche, une discussion du forum.
//! Clavier : Échap revient à la liste, ← et → passent d'un élément du cours à l'autre.

use super::lists::{bar, counter, empty_state, forum_status, pane, plural, CounterIcon, BAR_H};
use super::reader::{self, Cache, Images};
use super::{clip_of, error_card, fiche_from, loading, open_url, Action, CourseState, Hub};
use crate::art::ArtCache;
use crate::flow::Piece;
use crate::rich::{self, RBlock, Rich};
use crate::theme;
use crate::ui::site::{self, Status};
use crate::ui::widgets;
use crate::workyt::{self as wk, ItemKind};
use egui::epaint::Shadow;
use egui::{pos2, vec2, Align, Align2, Color32, CornerRadius, Layout, Rect, Sense, Stroke, Ui};
use egui_phosphor::regular as ph;

/// Largeur de la feuille de lecture.
const SHEET_W: f32 = 780.0;
const TOC_W: f32 = 292.0;

/// Aucune saisie en cours : les raccourcis d'une seule touche sont libres.
fn keys_free(ui: &Ui) -> bool {
    !crate::ui::graph::is_open(ui.ctx())
        && ui.ctx().memory(|m| m.focused().is_none())
        && !egui::Popup::is_any_open(ui.ctx())
}

fn key(ui: &Ui, k: egui::Key) -> bool {
    keys_free(ui) && ui.input(|i| i.key_pressed(k) && !i.modifiers.any())
}

/// Icône workyt-icons et nom d'un élément de chapitre.
fn kind(k: &ItemKind) -> (&'static str, &'static str) {
    match k {
        ItemKind::Lesson => ("cours", "Leçon"),
        ItemKind::Exercise => ("exercice", "Exercice"),
        ItemKind::Quiz => ("quiz", "Quiz"),
    }
}

/// Feuille blanche posée sur le papier, comme une page de l'atelier.
fn sheet<R>(
    ui: &mut Ui,
    margin: i8,
    fill: Color32,
    border: Color32,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(14))
        .shadow(Shadow {
            offset: [0, 2],
            blur: 12,
            spread: 0,
            color: site::ink(0.05),
        })
        .inner_margin(egui::Margin::symmetric(margin, margin.saturating_sub(6)))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn divider(ui: &mut Ui, space: f32) {
    ui.add_space(space);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .hline(r.x_range(), r.center().y, Stroke::new(1.0, theme::DIVIDER));
    ui.add_space(space);
}

/// Surtitre « icône + CHAPITRE 1 · LEÇON ».
fn icon_kicker(ui: &mut Ui, art: &mut ArtCache, icon: &str, text: &str) {
    let ctx = ui.ctx().clone();
    let g = site::spaced(
        ui.painter(),
        &text.to_uppercase(),
        site::font_semi(11.0),
        theme::ORANGE_DARK,
        0.1,
    );
    let (r, _) = ui.allocate_exact_size(vec2(26.0 + g.size().x, 20.0), Sense::hover());
    let p = ui.painter();
    site::icon_at(
        p,
        art,
        &ctx,
        icon,
        Rect::from_center_size(pos2(r.left() + 9.0, r.center().y), vec2(18.0, 18.0)),
        theme::ORANGE,
    );
    p.galley(
        pos2(r.left() + 26.0, r.center().y - g.size().y * 0.5),
        g,
        theme::ORANGE_DARK,
    );
}

/// Ligne « icône + texte » grisée (cours d'origine, contexte d'une question).
fn icon_line(ui: &mut Ui, art: &mut ArtCache, icon: &str, text: &str) {
    let ctx = ui.ctx().clone();
    let p = ui.painter().clone();
    let g = site::clamp(
        &p,
        text,
        site::font(14.0),
        theme::INK2,
        ui.available_width() - 26.0,
        2,
        None,
    );
    let (r, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), g.size().y.max(20.0)),
        Sense::hover(),
    );
    let first = g.rows.first().map_or(g.size().y, |row| row.height());
    site::icon_at(
        &p,
        art,
        &ctx,
        icon,
        Rect::from_center_size(
            pos2(r.left() + 8.0, r.top() + first * 0.5),
            vec2(16.0, 16.0),
        ),
        theme::MUTED,
    );
    p.galley(pos2(r.left() + 24.0, r.top()), g, theme::INK2);
}

/// Titre de lecture, plus sobre que les grands titres du site.
fn read_title(ui: &mut Ui, text: &str, size: f32) {
    let spans = title_spans(text);
    if spans.iter().any(|s| matches!(s, rich::Span::Math(_))) {
        reader::show(
            ui,
            "title",
            &[RBlock::Heading(1, spans)],
            &mut Cache::default(),
            &mut Images::default(),
        );
    } else {
        site::title(ui, text, size);
    }
}

fn title_spans(text: &str) -> Vec<rich::Span> {
    rich::split_math(text)
        .into_iter()
        .map(|(s, math, _)| {
            if math {
                rich::Span::Math(s)
            } else {
                rich::Span::Text(s, Default::default())
            }
        })
        .collect()
}

fn plain_title(text: &str) -> String {
    rich::spans_plain(&title_spans(text))
}

/// Petite étiquette de section dans une feuille (« ÉNONCÉ », « SOMMAIRE »).
fn section(ui: &mut Ui, text: &str) {
    site::label(ui, text);
    ui.add_space(10.0);
}

// ───────────── Cours ─────────────

pub fn course_view(ui: &mut Ui, hub: &mut Hub, art: &mut ArtCache, actions: &mut Vec<Action>) {
    let ctx = ui.ctx().clone();
    let full = ui.max_rect();
    let bar_r = Rect::from_min_size(full.min, vec2(full.width(), BAR_H));
    let body = Rect::from_min_max(pos2(full.left(), bar_r.bottom()), full.max);

    if hub.course.value.is_none() {
        let mut retry = false;
        let mut leave = !hub.members.is_open() && key(ui, egui::Key::Escape);
        bar(ui, bar_r, |ui| {
            leave |=
                widgets::icon_btn(ui, ph::ARROW_LEFT, "Tous les cours (Échap)", false).clicked();
            ui.label(
                egui::RichText::new("Cours")
                    .font(site::font_semi(14.5))
                    .color(theme::INK2),
            );
        });
        pane(
            ui,
            body,
            "course-loading",
            SHEET_W,
            32.0,
            false,
            |ui| match hub.course.error.clone() {
                Some(e) => retry = error_card(ui, &e),
                None => loading(ui, "Ouverture du cours…"),
            },
        );
        if leave {
            hub.course.close();
        } else if retry {
            let id = hub.course.id.clone();
            hub.open_course(&ctx, &id);
        }
        return;
    }

    let sel = hub.cs.sel;
    let flat: Vec<(usize, usize)> = {
        let course = hub.course.value.as_ref().unwrap();
        course
            .chapters
            .iter()
            .enumerate()
            .flat_map(|(c, ch)| (0..ch.items.len()).map(move |i| (c, i)))
            .collect()
    };
    let at = sel.and_then(|s| flat.iter().position(|x| *x == s));
    let prev = match at {
        Some(k) if k > 0 => Some(flat[k - 1]),
        _ => None,
    };
    let next = match at {
        Some(k) => flat.get(k + 1).copied(),
        None => flat.first().copied(),
    };

    let mut leave = !hub.members.is_open() && key(ui, egui::Key::Escape);
    let mut nav: Option<(usize, usize)> = None;
    let mut intro = false;
    if !hub.members.is_open() && key(ui, egui::Key::ArrowLeft) {
        if let Some(p) = prev {
            nav = Some(p);
        } else if sel.is_some() {
            intro = true;
        }
    }
    if !hub.members.is_open() && key(ui, egui::Key::ArrowRight) {
        nav = nav.or(next);
    }

    // ── Barre : retour, fil d'Ariane, position, actions de l'élément ouvert.
    {
        let Hub { course, cs, .. } = &mut *hub;
        let course = course.value.as_ref().unwrap();
        bar(ui, bar_r, |ui| {
            leave |=
                widgets::icon_btn(ui, ph::ARROW_LEFT, "Tous les cours (Échap)", false).clicked();
            ui.add_space(4.0);
            // Les actions d'abord (à droite), le fil d'Ariane prend la place qui reste.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let credit = format!("Workyt · cours « {} »", course.card.title);
                match sel {
                    None => {
                        if let Some(f) = next {
                            if widgets::primary(ui, ph::PLAY, "Commencer").clicked() {
                                nav = Some(f);
                            }
                        }
                        if widgets::icon_btn(ui, ph::ARROW_SQUARE_OUT, "Voir sur workyt.fr", false).clicked() {
                            open_url(ui, &course.url());
                        }
                    }
                    Some((ci, ii)) => {
                        let item = &course.chapters[ci].items[ii];
                        let content = cs.chapters.get(&course.chapters[ci].id).cloned();
                        match (&item.kind, content) {
                            (ItemKind::Lesson, Some(c)) => {
                                if let Some(l) = c.lessons.iter().find(|l| l.id == item.id) {
                                    if widgets::primary(ui, ph::FILE_PLUS, "Faire une fiche").on_hover_text("Crée une fiche de révision à partir de cette leçon").clicked() {
                                        actions.push(fiche_from(clip_of(&l.title, credit.clone(), course.url(), &l.body)));
                                    }
                                    if widgets::icon_btn(ui, ph::COPY, "Copier le texte", false).clicked() {
                                        ui.ctx().copy_text(reader::plain(&l.body));
                                    }
                                }
                            }
                            (ItemKind::Exercise, Some(c)) => {
                                if let Some(e) = c.exercises.iter().find(|e| e.id == item.id) {
                                    if widgets::primary(ui, ph::FILE_PLUS, "Faire une fiche").on_hover_text("L'énoncé, puis la correction cachée en mode révision").clicked() {
                                        actions.push(exercise_fiche(e, &credit, &course.url()));
                                    }
                                }
                            }
                            (ItemKind::Quiz, Some(c)) => {
                                if let Some(q) = c.quizzes.iter().find(|q| q.id == item.id) {
                                    if widgets::primary(ui, ph::CARDS, "En faire des cartes").on_hover_text("Une carte question / réponse par question, à réviser en mode révision").clicked() {
                                        actions.push(quiz_cards(q, &credit, &course.url()));
                                    }
                                }
                            }
                            _ => {}
                        }
                        if widgets::icon_btn(ui, ph::ARROW_SQUARE_OUT, "Voir sur workyt.fr", false).clicked() {
                            open_url(ui, &course.url());
                        }
                    }
                }
                // Précédent / suivant, avec la position.
                let (sep, _) = ui.allocate_exact_size(vec2(9.0, 22.0), Sense::hover());
                ui.painter().vline(sep.center().x, sep.y_range(), Stroke::new(1.0, theme::BORDER));
                ui.add_enabled_ui(next.is_some(), |ui| {
                    if widgets::icon_btn(ui, ph::CARET_RIGHT, "Suivant (→)", false).clicked() {
                        nav = next;
                    }
                });
                ui.add_enabled_ui(sel.is_some(), |ui| {
                    if widgets::icon_btn(ui, ph::CARET_LEFT, "Précédent (←)", false).clicked() {
                        match prev {
                            Some(p) => nav = Some(p),
                            None => intro = true,
                        }
                    }
                });
                if let Some(k) = at {
                    ui.label(egui::RichText::new(format!("{} / {}", k + 1, flat.len())).font(site::font(13.0)).color(theme::MUTED));
                }
                // Fil d'Ariane.
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let w = ui.available_width();
                    let p = ui.painter().clone();
                    let course_g = site::clamp(&p, &course.card.title, site::font_semi(14.5), if sel.is_some() { theme::INK2 } else { theme::INK }, if sel.is_some() { (w * 0.45).max(60.0) } else { w }, 1, None);
                    let (cr, cresp) = ui.allocate_exact_size(course_g.size() + vec2(8.0, 10.0), Sense::click());
                    if cresp.hovered() && sel.is_some() {
                        p.rect_filled(cr, CornerRadius::same(6), theme::HOVER);
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    p.galley(cr.min + vec2(4.0, 5.0), course_g, theme::INK);
                    if cresp.on_hover_text("Présentation du cours").clicked() && sel.is_some() {
                        intro = true;
                    }
                    if let Some((ci, ii)) = sel {
                        ui.label(egui::RichText::new(ph::CARET_RIGHT).size(12.0).color(theme::MUTED));
                        let t = &course.chapters[ci].items[ii].title;
                        let g = site::clamp(&p, &plain_title(t), site::font_semi(14.5), theme::INK, ui.available_width().max(40.0), 1, None);
                        let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                        p.galley(r.min, g, theme::INK);
                    }
                });
            });
        });
    }

    // ── Sommaire à gauche.
    let narrow = body.width() < 820.0;
    let toc = Rect::from_min_size(
        body.min,
        vec2(
            if narrow {
                0.0
            } else {
                TOC_W.min(body.width() * 0.34)
            },
            body.height(),
        ),
    );
    let main = Rect::from_min_max(pos2(toc.right(), body.top()), body.max);
    let mut pick: Option<(usize, usize)> = None;
    if !narrow {
        let p = ui.painter();
        p.rect_filled(toc, 0.0, theme::SURFACE);
        p.vline(
            toc.right() - 0.5,
            toc.y_range(),
            Stroke::new(1.0, theme::BORDER),
        );
        let course = hub.course.value.as_ref().unwrap();
        pane(ui, toc, "toc", TOC_W, 12.0, false, |ui| {
            if toc_head(ui, art, course, sel.is_none(), at, flat.len()).clicked() {
                intro = true;
            }
            let ctx = ui.ctx().clone();
            ui.spacing_mut().item_spacing.y = 1.0;
            for (ci, ch) in course.chapters.iter().enumerate() {
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    site::label(ui, &format!("Chapitre {}", ci + 1));
                });
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&ch.title)
                                .font(site::font_semi(14.0))
                                .color(theme::INK),
                        )
                        .wrap(),
                    );
                });
                ui.add_space(4.0);
                if ch.items.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("Bientôt disponible")
                                .font(site::font(12.5))
                                .color(theme::MUTED),
                        );
                    });
                }
                let series = ch.exercises();
                for (ii, it) in ch.items.iter().enumerate() {
                    let grouped = it.kind == ItemKind::Exercise;
                    if grouped && series.first() != Some(&ii) {
                        continue;
                    }
                    let on = sel.is_some_and(|(c, i)| {
                        c == ci && (i == ii || grouped && series.contains(&i))
                    });
                    let title = if grouped {
                        format!("Exercices · {}", series.len())
                    } else {
                        plain_title(&it.title)
                    };
                    let (r, resp) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
                    let p = ui.painter();
                    if on {
                        p.rect_filled(
                            r,
                            CornerRadius::same(8),
                            if grouped {
                                Color32::from_rgb(236, 253, 245)
                            } else {
                                theme::ORANGE_WASH
                            },
                        );
                    } else if resp.hovered() {
                        p.rect_filled(r, CornerRadius::same(8), theme::HOVER);
                    }
                    let (icon, _) = kind(&it.kind);
                    site::icon_at(
                        p,
                        art,
                        &ctx,
                        icon,
                        Rect::from_center_size(r.left_center() + vec2(18.0, 0.0), vec2(16.0, 16.0)),
                        if grouped {
                            Color32::from_rgb(5, 150, 105)
                        } else if on {
                            theme::ORANGE
                        } else {
                            theme::MUTED
                        },
                    );
                    let g = site::clamp(
                        p,
                        &title,
                        if on {
                            site::font_semi(13.5)
                        } else {
                            site::font(13.5)
                        },
                        if on { theme::INK } else { theme::INK2 },
                        r.width() - 44.0,
                        1,
                        None,
                    );
                    p.galley(
                        pos2(r.left() + 36.0, r.center().y - g.size().y * 0.5),
                        g,
                        theme::INK,
                    );
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        pick = if on { sel } else { Some((ci, ii)) };
                    }
                }
            }
        });
    }

    // ── Lecture.
    let to_top = hub.to_top;
    let mut retry = false;
    {
        let Hub {
            course,
            cs,
            cache,
            imgs,
            members,
            ..
        } = &mut *hub;
        let course = course.value.as_ref().unwrap();
        pane(
            ui,
            main,
            "course-read",
            SHEET_W,
            32.0,
            to_top,
            |ui| match sel {
                None => course_intro(ui, art, course, cache, imgs, members, &mut nav),
                Some((ci, ii)) => {
                    let Some(ch) = course.chapters.get(ci) else {
                        return;
                    };
                    let Some(item) = ch.items.get(ii) else { return };
                    let content = cs.chapters.get(&ch.id).cloned();
                    let (icon, label) = kind(&item.kind);
                    match (&item.kind, content) {
                        (_, None) => {
                            sheet(ui, 40, theme::SURFACE, theme::BORDER, |ui| {
                                icon_kicker(
                                    ui,
                                    art,
                                    icon,
                                    &format!("Chapitre {} · {label}", ci + 1),
                                );
                                ui.add_space(10.0);
                                read_title(ui, &item.title, 30.0);
                                divider(ui, 18.0);
                                match &cs.error {
                                    Some(e) if cs.job.is_none() => retry = error_card(ui, e),
                                    _ => loading(ui, "Chargement du chapitre…"),
                                }
                            });
                        }
                        (ItemKind::Lesson, Some(c)) => {
                            if let Some(l) = c.lessons.iter().find(|l| l.id == item.id) {
                                sheet(ui, 44, theme::SURFACE, theme::BORDER, |ui| {
                                    icon_kicker(
                                        ui,
                                        art,
                                        icon,
                                        &format!("Chapitre {} · {label}", ci + 1),
                                    );
                                    ui.add_space(10.0);
                                    read_title(ui, &item.title, 32.0);
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(&ch.title)
                                            .font(site::font(14.0))
                                            .color(theme::MUTED),
                                    );
                                    divider(ui, 20.0);
                                    reader::show(
                                        ui,
                                        &format!("lesson:{}", l.id),
                                        &l.body,
                                        cache,
                                        imgs,
                                    );
                                });
                            }
                        }
                        (ItemKind::Exercise, Some(c)) => {
                            if let Some(e) = c.exercises.iter().find(|e| e.id == item.id) {
                                let series = ch.exercises();
                                if let Some(target) =
                                    exercise(ui, art, ci, ch, &series, ii, e, cs, cache, imgs)
                                {
                                    nav = Some((ci, target));
                                }
                            }
                        }
                        (ItemKind::Quiz, Some(c)) => {
                            if let Some(q) = c.quizzes.iter().find(|q| q.id == item.id) {
                                quiz(ui, art, ci, q, cs, cache, imgs);
                            }
                        }
                    }
                    // Bas de page : on enchaîne.
                    ui.add_space(22.0);
                    ui.horizontal(|ui| {
                        if let Some(pv) = prev {
                            let t = &course.chapters[pv.0].items[pv.1].title;
                            if widgets::secondary(ui, ph::ARROW_LEFT, &short(t), None).clicked() {
                                nav = Some(pv);
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| match next {
                            Some(nx) => {
                                let t = &course.chapters[nx.0].items[nx.1].title;
                                if widgets::primary(
                                    ui,
                                    ph::ARROW_RIGHT,
                                    &format!("Suite : {}", short(t)),
                                )
                                .clicked()
                                {
                                    nav = Some(nx);
                                }
                            }
                            None => finish(ui, art),
                        });
                    });
                }
            },
        );
    }

    if leave {
        hub.course.close();
        hub.to_top = true;
        return;
    }
    if retry {
        hub.cs.error = None;
        if let Some((c, i)) = hub.cs.sel {
            hub.select(&ctx, c, i);
        }
    }
    if intro {
        hub.cs.sel = None;
        hub.to_top = true;
    }
    if let Some((c, i)) = pick.or(nav) {
        hub.select(&ctx, c, i);
    }
}

fn short(t: &str) -> String {
    let t = plain_title(t);
    if t.chars().count() > 30 {
        format!("{}…", t.chars().take(28).collect::<String>().trim_end())
    } else {
        t.to_string()
    }
}

/// Tête du sommaire : le cours (retour à la présentation) et la progression.
fn toc_head(
    ui: &mut Ui,
    art: &mut ArtCache,
    course: &wk::Course,
    on: bool,
    at: Option<usize>,
    total: usize,
) -> egui::Response {
    let ctx = ui.ctx().clone();
    let w = ui.available_width();
    let p = ui.painter().clone();
    let t = site::clamp(
        &p,
        &course.card.title,
        site::font_semi(16.0),
        theme::INK,
        w - 24.0,
        3,
        Some(20.0),
    );
    let h = 34.0 + t.size().y + 56.0;
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    if on {
        p.rect_filled(r, CornerRadius::same(10), theme::ORANGE_WASH);
    } else if resp.hovered() {
        p.rect_filled(r, CornerRadius::same(10), theme::HOVER);
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let x = r.left() + 12.0;
    let icon = site::icon_tex(
        art,
        &ctx,
        site::subject_icon(&course.card.matiere),
        18.0,
        theme::ORANGE,
    );
    let kick = if course.card.matiere.is_empty() {
        "Cours".to_string()
    } else {
        course.card.matiere.clone()
    };
    site::subject_kicker(&p, icon.as_ref(), pos2(x, r.top() + 20.0), &kick, w - 24.0);
    let ty = r.top() + 34.0;
    let th = t.size().y;
    p.galley(pos2(x, ty), t, theme::INK);
    // Progression dans le cours (position de l'élément ouvert).
    let done = at.map_or(0, |k| k + 1);
    let by = ty + th + 18.0;
    let track = Rect::from_min_size(pos2(x, by), vec2(w - 24.0, 4.0));
    p.rect_filled(track, CornerRadius::same(2), theme::DIVIDER);
    if total > 0 && done > 0 {
        let f = Rect::from_min_size(
            track.min,
            vec2(track.width() * done as f32 / total as f32, 4.0),
        );
        p.rect_filled(f, CornerRadius::same(2), theme::ORANGE);
    }
    let label = if done == 0 {
        format!(
            "{} · {}",
            plural(course.chapters.len(), "chapitre", "chapitres"),
            course.card.niveau
        )
    } else {
        format!("{done} sur {total}")
    };
    p.text(
        pos2(x, by + 16.0),
        Align2::LEFT_CENTER,
        label.trim_end_matches(" · "),
        site::font(12.0),
        theme::MUTED,
    );
    resp.on_hover_text("Présentation du cours")
}

fn course_intro(
    ui: &mut Ui,
    art: &mut ArtCache,
    course: &wk::Course,
    cache: &mut Cache,
    imgs: &mut Images,
    members: &mut crate::ui::members::Members,
    nav: &mut Option<(usize, usize)>,
) {
    let ctx = ui.ctx().clone();
    sheet(ui, 44, theme::SURFACE, theme::BORDER, |ui| {
        // Bandeau de couverture.
        let tex = course.card.image.as_ref().and_then(|u| imgs.get(&ctx, u).0);
        if let Some(t) = tex {
            let w = ui.available_width();
            let [tw, th] = t.size();
            let h = (w * th as f32 / tw.max(1) as f32).min(220.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
            let (ta, ra) = (tw as f32 / th.max(1) as f32, r.width() / r.height());
            let uv = if ta > ra {
                let k = ra / ta;
                Rect::from_min_max(pos2((1.0 - k) * 0.5, 0.0), pos2((1.0 + k) * 0.5, 1.0))
            } else {
                let k = ta / ra;
                Rect::from_min_max(pos2(0.0, (1.0 - k) * 0.5), pos2(1.0, (1.0 + k) * 0.5))
            };
            ui.painter().add(
                egui::epaint::RectShape::filled(r, CornerRadius::same(10), Color32::WHITE)
                    .with_texture(t.id(), uv),
            );
            ui.add_space(22.0);
        }
        site::tags(ui, art, &course.card.matiere, &course.card.niveau, None);
        ui.add_space(12.0);
        read_title(ui, &course.card.title, 34.0);
        if !course.card.description.is_empty() {
            ui.add_space(10.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&course.card.description)
                        .font(site::font(16.0))
                        .color(theme::INK2),
                )
                .wrap(),
            );
        }
        ui.add_space(16.0);
        let items: usize = course.chapters.iter().map(|c| c.items.len()).sum();
        let info = format!(
            "{} · {}",
            plural(course.chapters.len(), "chapitre", "chapitres"),
            plural(items, "contenu", "contenus")
        );
        if course.card.authors.is_empty() {
            members.byline(ui, &"Workyt".into(), &info, 0.);
        }
        for (i, author) in course.card.authors.iter().enumerate() {
            members.byline(ui, author, if i == 0 { &info } else { "" }, 0.);
        }
        if !course.intro.is_empty() {
            divider(ui, 20.0);
            reader::show(
                ui,
                &format!("course:{}", course.card.id),
                &course.intro,
                cache,
                imgs,
            );
        }
        divider(ui, 20.0);
        section(ui, "Sommaire");
        for (ci, ch) in course.chapters.iter().enumerate() {
            if chapter_row(ui, ci, ch).clicked() && !ch.items.is_empty() {
                *nav = Some((ci, 0));
            }
        }
    });
}

/// Ligne du sommaire : numéro orange, titre, contenu du chapitre.
fn chapter_row(ui: &mut Ui, ci: usize, ch: &wk::Chapter) -> egui::Response {
    let count = |k: ItemKind| {
        ch.items
            .iter()
            .filter(|i| std::mem::discriminant(&i.kind) == std::mem::discriminant(&k))
            .count()
    };
    let mut parts = Vec::new();
    for (n, one, many) in [
        (count(ItemKind::Lesson), "leçon", "leçons"),
        (count(ItemKind::Exercise), "exercice", "exercices"),
        (count(ItemKind::Quiz), "quiz", "quiz"),
    ] {
        if n > 0 {
            parts.push(plural(n, one, many));
        }
    }
    let sub = if parts.is_empty() {
        "Bientôt disponible".to_string()
    } else {
        parts.join(" · ")
    };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 62.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() && !ch.items.is_empty() {
        p.rect_filled(r, CornerRadius::same(10), theme::HOVER);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    p.text(
        pos2(r.left() + 14.0, r.center().y),
        Align2::LEFT_CENTER,
        format!("{:02}", ci + 1),
        site::font(22.0),
        theme::ORANGE,
    );
    let x = r.left() + 58.0;
    let g = site::clamp(
        p,
        &ch.title,
        site::font_semi(15.5),
        theme::INK,
        r.width() - 100.0,
        1,
        None,
    );
    p.galley(pos2(x, r.center().y - 2.0 - g.size().y), g, theme::INK);
    p.text(
        pos2(x, r.center().y + 10.0),
        Align2::LEFT_CENTER,
        sub,
        site::font(12.5),
        theme::MUTED,
    );
    p.text(
        pos2(r.right() - 18.0, r.center().y),
        Align2::CENTER_CENTER,
        ph::CARET_RIGHT,
        egui::FontId::proportional(14.0),
        theme::MUTED,
    );
    resp
}

fn finish(ui: &mut Ui, art: &mut ArtCache) {
    let ctx = ui.ctx().clone();
    let cup = site::icon_tex(art, &ctx, "trophee", 20.0, theme::ORANGE);
    let g = ui.painter().layout_no_wrap(
        "Fin du cours, bravo !".into(),
        site::font_semi(14.0),
        theme::ORANGE_DARK,
    );
    let (r, _) = ui.allocate_exact_size(vec2(g.size().x + 54.0, widgets::H + 4.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(255), theme::ORANGE_WASH);
    if let Some(t) = cup {
        p.image(
            t.id(),
            Rect::from_center_size(pos2(r.left() + 22.0, r.center().y), vec2(20.0, 20.0)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    p.galley(
        pos2(r.left() + 38.0, r.center().y - g.size().y * 0.5),
        g,
        theme::ORANGE_DARK,
    );
}

fn exercise_fiche(e: &wk::Exercise, credit: &str, url: &str) -> Action {
    let mut pieces = vec![
        Piece::Title(e.title.clone()),
        Piece::Caption(format!("Source : {credit} — {url}")),
    ];
    pieces.extend(
        super::super::sources::clip_pieces(&clip_of("", String::new(), String::new(), &e.body))
            .into_iter()
            .skip(2),
    );
    let corr = reader::plain(&e.correction);
    if !corr.is_empty() {
        pieces.push(Piece::Boxed {
            label: "Réponse".into(),
            text: corr,
            quiz: true,
        });
    }
    Action::FicheFrom {
        title: e.title.clone(),
        pieces,
        clip: None,
    }
}

fn quiz_cards(q: &wk::Quiz, credit: &str, url: &str) -> Action {
    let mut pieces = vec![
        Piece::Title(q.title.clone()),
        Piece::Caption(format!("Source : {credit} — {url}")),
    ];
    for qq in &q.questions {
        let a = if qq.correct.is_empty() {
            qq.correct_text.clone()
        } else {
            qq.correct
                .iter()
                .filter_map(|&i| qq.answers.get(i).cloned())
                .collect::<Vec<_>>()
                .join(" ; ")
        };
        pieces.push(Piece::Card {
            q: reader::plain(&qq.question),
            a,
        });
    }
    Action::FicheFrom {
        title: q.title.clone(),
        pieces,
        clip: None,
    }
}

// Même échelle et mêmes badges que ManualExercise du site Workyt.
fn difficulty(level: &str) -> (Color32, Color32, &'static str, usize, &'static str) {
    let (tone, soft, title) = if level.starts_with("Moyen") {
        (0xf59e0b, 0xfffbeb, "Pour s’entraîner")
    } else if level.starts_with("Difficile") {
        (0xef4444, 0xfef2f2, "Pour approfondir")
    } else if matches!(level, "Élite" | "Elite") {
        (0x8b5cf6, 0xf5f3ff, "Défi")
    } else {
        (0x10b981, 0xecfdf5, "Pour démarrer")
    };
    let (n, svg) = match level {
        "Facile 1" | "Facile" => (1, include_str!("../../assets/badges/facile_1.svg")),
        "Facile 2" => (2, include_str!("../../assets/badges/facile_2.svg")),
        "Moyen 1" | "Moyen" => (3, include_str!("../../assets/badges/moyen_1.svg")),
        "Moyen 2" => (4, include_str!("../../assets/badges/moyen_2.svg")),
        "Difficile 1" | "Difficile" => (5, include_str!("../../assets/badges/difficile_1.svg")),
        "Difficile 2" => (6, include_str!("../../assets/badges/difficile_2.svg")),
        "Élite" | "Elite" => (7, include_str!("../../assets/badges/elite.svg")),
        _ => (0, ""),
    };
    (
        crate::model::Rgba::hex(tone).to_egui(),
        crate::model::Rgba::hex(soft).to_egui(),
        title,
        n,
        svg,
    )
}

fn exercise(
    ui: &mut Ui,
    art: &mut ArtCache,
    ci: usize,
    ch: &wk::Chapter,
    series: &[usize],
    active: usize,
    e: &wk::Exercise,
    cs: &mut CourseState,
    cache: &mut Cache,
    imgs: &mut Images,
) -> Option<usize> {
    let mut target = None;
    let ctx = ui.ctx().clone();
    sheet(ui, 44, theme::SURFACE, theme::BORDER, |ui| {
        ui.horizontal_wrapped(|ui| {
            let n = series.iter().position(|&i| i == active).unwrap_or(0) + 1;
            let (tone, soft, title, rank, svg) = difficulty(&e.difficulty);
            let (r, _) = ui.allocate_exact_size(vec2(42., 42.), Sense::hover());
            ui.painter().rect_filled(r, 13., tone);
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                n,
                site::font_semi(21.),
                Color32::WHITE,
            );
            ui.add_space(5.);
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(18., 18.), Sense::hover());
                    site::icon_at(ui.painter(), art, &ctx, "exercice", r, tone);
                    ui.label(
                        egui::RichText::new(format!(
                            "CHAPITRE {} · EXERCICE {n} SUR {}",
                            ci + 1,
                            series.len()
                        ))
                        .font(site::font_semi(11.5))
                        .color(theme::INK2),
                    );
                    if rank > 0 {
                        ui.label(
                            egui::RichText::new(title.to_uppercase())
                                .font(site::font_semi(11.5))
                                .color(tone),
                        );
                    }
                });
                if !e.difficulty.is_empty() {
                    ui.horizontal(|ui| {
                        if rank > 0 {
                            if let Some(tex) = art.misc(&ctx, &format!("exercise-{rank}"), svg, 52)
                            {
                                ui.add(egui::Image::new(&tex).fit_to_exact_size(vec2(19., 19.)));
                            }
                        }
                        ui.label(
                            egui::RichText::new(&e.difficulty)
                                .font(site::font_semi(13.))
                                .color(theme::INK2),
                        );
                        if rank > 0 {
                            let (bars, resp) =
                                ui.allocate_exact_size(vec2(75., 8.), Sense::hover());
                            for j in 0..7 {
                                let bar = Rect::from_min_size(
                                    bars.min + vec2(j as f32 * 11., 0.),
                                    vec2(9., 8.),
                                );
                                ui.painter().rect_filled(
                                    bar,
                                    2.,
                                    if j < rank { tone } else { soft },
                                );
                                if j >= rank {
                                    ui.painter().rect_stroke(
                                        bar,
                                        2.,
                                        Stroke::new(1., theme::BORDER),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                            }
                            resp.on_hover_text(format!("Difficulté {rank} sur 7"));
                        }
                    });
                }
            });
        });
        ui.add_space(10.0);
        if series.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5., 5.);
                for (index, &ii) in series.iter().enumerate() {
                    let it = &ch.items[ii];
                    let on = ii == active;
                    let level = if on { &e.difficulty } else { &it.note };
                    let (tone, soft, _, _, _) = difficulty(level);
                    let label = egui::RichText::new((index + 1).to_string())
                        .font(site::font_semi(14.))
                        .color(if on { Color32::WHITE } else { theme::INK2 });
                    let button = egui::Button::new(label)
                        .fill(if on { tone } else { soft })
                        .stroke(Stroke::new(1., if on { tone } else { theme::BORDER }))
                        .corner_radius(8);
                    let tip = format!("{}  {}", plain_title(&it.title), it.note);
                    if ui
                        .add_sized([34., 32.], button)
                        .on_hover_text(tip.trim())
                        .clicked()
                    {
                        target = Some(ii);
                    }
                }
            });
            ui.add_space(14.);
        }
        read_title(ui, &e.title, 30.0);
        divider(ui, 20.0);
        section(ui, "Énoncé");
        reader::show(ui, &format!("ex:{}", e.id), &e.body, cache, imgs);
        if let Some(img) = &e.image {
            ui.add_space(12.0);
            reader::show(
                ui,
                &format!("ex-img:{}", e.id),
                &vec![RBlock::Image {
                    url: img.clone(),
                    alt: String::new(),
                }],
                cache,
                imgs,
            );
        }
        // Indices, un par un : on cherche avant de regarder.
        let has_corr = !e.correction.is_empty() || e.correction_image.is_some();
        if e.hints.is_empty() && !has_corr {
            return;
        }
        divider(ui, 20.0);
        let shown = cs.hints.get(&e.id).copied().unwrap_or(0);
        let (abg, afg, aborder) = Status::Amber.colors();
        for (i, h) in e.hints.iter().take(shown).enumerate() {
            egui::Frame::new()
                .fill(abg)
                .stroke(Stroke::new(1.0, aborder))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(16, 12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(format!("{}  Indice {}", ph::LIGHTBULB, i + 1))
                            .font(site::font_semi(13.0))
                            .color(afg),
                    );
                    reader::show(
                        ui,
                        &format!("hint:{}:{i}", e.id),
                        &rich::course(h),
                        cache,
                        imgs,
                    );
                });
            ui.add_space(8.0);
        }
        let open = cs.corrections.contains(&e.id);
        ui.horizontal_wrapped(|ui| {
            if shown < e.hints.len()
                && widgets::secondary(
                    ui,
                    ph::LIGHTBULB,
                    &format!("Indice {} / {}", shown + 1, e.hints.len()),
                    Some(theme::HONEY),
                )
                .clicked()
            {
                cs.hints.insert(e.id.clone(), shown + 1);
            }
            if has_corr
                && widgets::secondary(
                    ui,
                    if open { ph::EYE_SLASH } else { ph::EYE },
                    if open {
                        "Cacher la correction"
                    } else {
                        "Voir la correction"
                    },
                    Some(theme::SUCCESS),
                )
                .clicked()
            {
                if open {
                    cs.corrections.remove(&e.id);
                } else {
                    cs.corrections.insert(e.id.clone());
                }
            }
        });
        if open {
            ui.add_space(12.0);
            let (bg, fg, border) = Status::Green.colors();
            egui::Frame::new()
                .fill(bg)
                .stroke(Stroke::new(1.0, border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(format!("{}  Correction", ph::CHECK_CIRCLE))
                            .font(site::font_semi(14.5))
                            .color(fg),
                    );
                    ui.add_space(8.0);
                    reader::show(ui, &format!("corr:{}", e.id), &e.correction, cache, imgs);
                    if let Some(img) = &e.correction_image {
                        ui.add_space(10.0);
                        reader::show(
                            ui,
                            &format!("corr-img:{}", e.id),
                            &vec![RBlock::Image {
                                url: img.clone(),
                                alt: String::new(),
                            }],
                            cache,
                            imgs,
                        );
                    }
                });
        }
    });
    target
}

fn quiz(
    ui: &mut Ui,
    art: &mut ArtCache,
    ci: usize,
    q: &wk::Quiz,
    cs: &mut CourseState,
    cache: &mut Cache,
    imgs: &mut Images,
) {
    let answered = (0..q.questions.len())
        .filter(|i| cs.answers.contains_key(&(q.id.clone(), *i)))
        .count();
    let good = (0..q.questions.len())
        .filter(|i| {
            cs.answers
                .get(&(q.id.clone(), *i))
                .is_some_and(|a| q.questions[*i].correct.contains(a))
        })
        .count();
    let (ok_bg, ok_fg, ok_border) = Status::Green.colors();
    let (ko_bg, ko_fg, ko_border) = (
        Color32::from_rgb(0xFE, 0xF2, 0xF2),
        Color32::from_rgb(0x99, 0x1B, 0x1B),
        Color32::from_rgb(0xFE, 0xCA, 0xCA),
    );
    sheet(ui, 44, theme::SURFACE, theme::BORDER, |ui| {
        icon_kicker(ui, art, "quiz", &format!("Chapitre {} · Quiz", ci + 1));
        ui.add_space(10.0);
        read_title(ui, &q.title, 32.0);
        ui.add_space(12.0);
        // Score et progression du quiz.
        ui.horizontal(|ui| {
            let n = q.questions.len();
            let (r, _) = ui.allocate_exact_size(vec2(160.0, 20.0), Sense::hover());
            let p = ui.painter();
            let track = Rect::from_center_size(r.center(), vec2(r.width(), 6.0));
            p.rect_filled(track, CornerRadius::same(3), theme::DIVIDER);
            if n > 0 {
                let w = track.width() * answered as f32 / n as f32;
                p.rect_filled(
                    Rect::from_min_size(track.min, vec2(w, 6.0)),
                    CornerRadius::same(3),
                    theme::ORANGE,
                );
            }
            ui.add_space(6.0);
            let text = if answered == 0 {
                plural(n, "question", "questions")
            } else {
                format!(
                    "{good} bonne{} sur {answered}",
                    if good > 1 { "s" } else { "" }
                )
            };
            ui.label(
                egui::RichText::new(text)
                    .font(site::font_semi(13.5))
                    .color(if answered == 0 { theme::INK2 } else { ok_fg }),
            );
            if answered > 0 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::ghost(ui, ph::ARROW_COUNTER_CLOCKWISE, "Recommencer").clicked() {
                        cs.answers.retain(|k, _| k.0 != q.id);
                    }
                });
            }
        });
        for (i, qq) in q.questions.iter().enumerate() {
            divider(ui, 18.0);
            let key = (q.id.clone(), i);
            let chosen = cs.answers.get(&key).copied();
            section(ui, &format!("Question {}", i + 1));
            reader::show(ui, &format!("qq:{}:{i}", q.id), &qq.question, cache, imgs);
            ui.add_space(10.0);
            for (ai, a) in qq.answers.iter().enumerate() {
                let right = qq.correct.contains(&ai);
                let (fill, stroke, fg, mark) = match chosen {
                    Some(_) if right => (ok_bg, ok_border, ok_fg, ph::CHECK_CIRCLE),
                    Some(c) if c == ai => (ko_bg, ko_border, ko_fg, ph::X_CIRCLE),
                    _ => (
                        theme::SURFACE,
                        theme::BORDER_STRONG,
                        theme::MUTED,
                        ph::CIRCLE,
                    ),
                };
                let frame = egui::Frame::new()
                    .corner_radius(10)
                    .fill(fill)
                    .stroke(Stroke::new(1., stroke))
                    .inner_margin(egui::Margin {
                        left: 40,
                        right: 14,
                        top: 9,
                        bottom: 9,
                    });
                let area = frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    reader::show(
                        ui,
                        &format!("answer:{}:{i}:{ai}", q.id),
                        &rich::course(a),
                        cache,
                        imgs,
                    );
                });
                let r = area.response.rect;
                let resp = area.response.interact(Sense::click());
                let hover = chosen.is_none() && resp.hovered();
                let p = ui.painter();
                if hover {
                    p.rect_stroke(
                        r,
                        10.,
                        Stroke::new(1., theme::ORANGE),
                        egui::StrokeKind::Inside,
                    );
                }
                let pos = r.left_center() + vec2(20., 0.);
                if chosen.is_none() {
                    p.text(
                        pos,
                        Align2::CENTER_CENTER,
                        (b'A' + (ai % 26) as u8) as char,
                        site::font_semi(13.),
                        theme::MUTED,
                    );
                } else {
                    p.text(
                        pos,
                        Align2::CENTER_CENTER,
                        mark,
                        egui::FontId::proportional(17.),
                        fg,
                    );
                }
                if hover {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if chosen.is_none() && resp.clicked() {
                    cs.answers.insert(key.clone(), ai);
                }
                ui.add_space(6.0);
            }
            if chosen.is_some() && !qq.explanation.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(format!("{}  Explication", ph::INFO))
                        .font(site::font_semi(13.5))
                        .color(theme::INK2),
                );
                ui.add_space(4.0);
                reader::show(
                    ui,
                    &format!("qx:{}:{i}", q.id),
                    &qq.explanation,
                    cache,
                    imgs,
                );
            }
        }
    });
}

// ───────────── Fiches ─────────────

pub fn fiche_view(
    ui: &mut Ui,
    r: Rect,
    hub: &mut Hub,
    art: &mut ArtCache,
    actions: &mut Vec<Action>,
    narrow: bool,
) {
    let ctx = ui.ctx().clone();
    let bar_r = Rect::from_min_size(r.min, vec2(r.width(), BAR_H));
    let body = Rect::from_min_max(pos2(r.left(), bar_r.bottom()), r.max);
    ui.painter().rect_filled(r, 0.0, theme::PAPER);
    let mut leave = hub.fiche.active() && !hub.members.is_open() && key(ui, egui::Key::Escape);
    let mut retry = false;
    let to_top = hub.to_top;
    let Hub {
        fiche,
        cache,
        imgs,
        attachment,
        members,
        ..
    } = &mut *hub;
    if !fiche.active() {
        empty_state(
            ui,
            body,
            art,
            "fiche",
            "Aucune fiche ouverte",
            "Choisis une fiche dans la liste pour la lire ici.",
        );
        return;
    }
    bar(ui, bar_r, |ui| {
        if narrow {
            leave |=
                widgets::icon_btn(ui, ph::ARROW_LEFT, "Toutes les fiches (Échap)", false).clicked();
        }
        let Some(f) = fiche.value.as_ref() else {
            return;
        };
        let c = &f.card;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if widgets::primary(ui, ph::PENCIL_SIMPLE, "Reprendre dans l'atelier")
                .on_hover_text("Une fiche modifiable, avec la source, à ta façon")
                .clicked()
            {
                let who = if c.author.name.is_empty() {
                    "Workyt · fiche".to_string()
                } else {
                    format!("Workyt · fiche de {}", c.author.name)
                };
                actions.push(fiche_from(clip_of(&c.title, who, f.url(), &f.body)));
            }
            if widgets::icon_btn(ui, ph::ARROW_SQUARE_OUT, "Voir sur workyt.fr", false).clicked() {
                open_url(ui, &f.url());
            }
            if widgets::icon_btn(ui, ph::COPY, "Copier le texte", false).clicked() {
                ui.ctx().copy_text(reader::plain(&f.body));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let label = if c.has_pdf {
                    "Fiche PDF"
                } else {
                    "Fiche de révision"
                };
                if ui.available_width() > 152.0 {
                    icon_line(ui, art, "fiche", label);
                }
            });
        });
    });
    pane(ui, body, "fiche-read", SHEET_W, 28.0, to_top, |ui| {
        let Some(f) = fiche.value.as_ref() else {
            match fiche.error.clone() {
                Some(e) => retry = error_card(ui, &e),
                None => loading(ui, "Ouverture de la fiche…"),
            }
            return;
        };
        let c = &f.card;
        sheet(ui, 44, theme::SURFACE, theme::BORDER, |ui| {
            let status = match c.status.as_str() {
                "Certifiée" => Some(("medaille", "Certifiée", Status::Green)),
                "Vérifiée" => Some(("valide", "Vérifiée", Status::Sky)),
                _ => None,
            };
            site::sheet_tags(ui, art, &c.subject, &c.level, status);
            ui.add_space(10.0);
            read_title(ui, &c.title, 32.0);
            if !f.course.is_empty() {
                ui.add_space(10.0);
                icon_line(
                    ui,
                    art,
                    "cours",
                    &format!("Tirée du cours « {} »", f.course),
                );
            }
            ui.add_space(14.0);
            let br = members.byline(ui, &c.author, &c.date, 112.);
            let p = ui.painter();
            let flame = site::icon_tex(art, &ctx, "flamme", 15.0, theme::ORANGE);
            let left = counter(
                p,
                br.right(),
                br.center().y,
                CounterIcon::Glyph(ph::CHAT_CIRCLE),
                c.comments,
            );
            match &flame {
                Some(t) => counter(p, left - 6.0, br.center().y, CounterIcon::Tex(t), c.likes),
                None => counter(
                    p,
                    left - 6.0,
                    br.center().y,
                    CounterIcon::Glyph(ph::FIRE),
                    c.likes,
                ),
            };
            divider(ui, 20.0);
            reader::show(ui, &format!("fiche:{}", c.id), &f.body, cache, imgs);
            if !f.documents.is_empty() {
                divider(ui, 20.0);
                section(ui, "Fichiers joints");
                ui.horizontal_wrapped(|ui| {
                    for (i, (d, url)) in f.documents.iter().enumerate() {
                        let name = d
                            .split('?')
                            .next()
                            .unwrap_or(d)
                            .rsplit('/')
                            .next()
                            .unwrap_or("fichier")
                            .to_string();
                        let name = name
                            .split_once('-')
                            .filter(|(a, _)| a.len() >= 32)
                            .map(|(_, b)| b.to_string())
                            .unwrap_or(name);
                        let name = if name.is_empty() {
                            format!("Fichier {}", i + 1)
                        } else {
                            name
                        };
                        let format = crate::ui::attachment::kind(d);
                        let icon = match format {
                            Some("PDF") => ph::FILE_PDF,
                            Some(_) => ph::FILE_TEXT,
                            None => ph::ARROW_SQUARE_OUT,
                        };
                        let label = if let Some(fmt) = format {
                            format!("Lire le {fmt} · {}", short(&name))
                        } else {
                            short(&name)
                        };
                        if widgets::secondary(ui, icon, &label, Some(theme::SPELL))
                            .on_hover_text(&name)
                            .clicked()
                        {
                            if format.is_some() {
                                attachment.open(&ctx, url);
                            } else {
                                open_url(ui, url);
                            }
                        }
                    }
                });
                attachment.show(ui);
            }
        });
    });
    if leave {
        *attachment = Default::default();
        fiche.close();
        hub.to_top = true;
    } else if retry {
        let id = hub.fiche.id.clone();
        hub.open_fiche(&ctx, &id);
    }
}

// ───────────── Forum ─────────────

pub fn thread_view(
    ui: &mut Ui,
    r: Rect,
    hub: &mut Hub,
    art: &mut ArtCache,
    actions: &mut Vec<Action>,
    narrow: bool,
) {
    let ctx = ui.ctx().clone();
    let bar_r = Rect::from_min_size(r.min, vec2(r.width(), BAR_H));
    let body = Rect::from_min_max(pos2(r.left(), bar_r.bottom()), r.max);
    ui.painter().rect_filled(r, 0.0, theme::PAPER);
    let mut leave = hub.thread.active() && !hub.members.is_open() && key(ui, egui::Key::Escape);
    let mut retry = false;
    let to_top = hub.to_top;
    let Hub {
        thread,
        cache,
        imgs,
        members,
        ..
    } = &mut *hub;
    if !thread.active() {
        empty_state(
            ui,
            body,
            art,
            "forum",
            "Aucune discussion ouverte",
            "Choisis une question dans la liste pour lire les réponses.",
        );
        return;
    }
    bar(ui, bar_r, |ui| {
        if narrow {
            leave |= widgets::icon_btn(ui, ph::ARROW_LEFT, "Toutes les questions (Échap)", false)
                .clicked();
        }
        let Some(t) = thread.value.as_ref() else {
            return;
        };
        let c = &t.card;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if widgets::primary(ui, ph::CHAT_CIRCLE_TEXT, "Répondre")
                .on_hover_text("Répondre sur workyt.fr (connecté à ton compte Workyt)")
                .clicked()
            {
                open_url(ui, &t.url());
            }
            if widgets::icon_btn(
                ui,
                ph::FILE_PLUS,
                "Faire une fiche de la question et de sa meilleure réponse",
                false,
            )
            .clicked()
            {
                let mut body: Rich = Vec::new();
                body.push(RBlock::Heading(
                    2,
                    vec![rich::Span::Text("La question".into(), Default::default())],
                ));
                body.extend(t.need.iter().cloned());
                if let Some(best) = t
                    .answers
                    .iter()
                    .find(|a| a.validated())
                    .or(t.answers.first())
                {
                    body.push(RBlock::Heading(
                        2,
                        vec![rich::Span::Text("La réponse".into(), Default::default())],
                    ));
                    body.extend(best.body.iter().cloned());
                }
                actions.push(fiche_from(clip_of(
                    &c.title,
                    "Workyt · forum".into(),
                    t.url(),
                    &body,
                )));
            }
            if widgets::icon_btn(ui, ph::ARROW_SQUARE_OUT, "Voir sur workyt.fr", false).clicked() {
                open_url(ui, &t.url());
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                site::tags(ui, art, &c.subject, &c.level, Some(forum_status(c)));
            });
        });
    });
    pane(ui, body, "thread-read", SHEET_W, 28.0, to_top, |ui| {
        let Some(t) = thread.value.as_ref() else {
            match thread.error.clone() {
                Some(e) => retry = error_card(ui, &e),
                None => loading(ui, "Ouverture de la discussion…"),
            }
            return;
        };
        let c = &t.card;
        sheet(ui, 40, theme::SURFACE, theme::BORDER, |ui| {
            read_title(ui, &c.title, 30.0);
            if !t.context.is_empty() {
                ui.add_space(10.0);
                icon_line(ui, art, "cours", &format!("À propos de « {} »", t.context));
            }
            ui.add_space(14.0);
            let br = members.byline(ui, &c.author, &c.date, 80.);
            if c.points > 0 {
                let medal = site::icon_tex(art, &ctx, "medaille", 14.0, theme::ORANGE);
                points_pill(
                    ui.painter(),
                    br.right(),
                    br.center().y,
                    c.points,
                    medal.as_ref(),
                );
            }
            for (label, body) in [
                ("Ce que j'ai fait", &t.did),
                ("Ce dont j'ai besoin", &t.need),
            ] {
                if body.is_empty() {
                    continue;
                }
                divider(ui, 18.0);
                section(ui, label);
                reader::show(ui, &format!("q:{}:{label}", c.id), body, cache, imgs);
            }
            if !t.attachments.is_empty() {
                ui.add_space(12.0);
                let imgs_doc: Rich = t
                    .attachments
                    .iter()
                    .map(|u| RBlock::Image {
                        url: u.clone(),
                        alt: "pièce jointe".into(),
                    })
                    .collect();
                reader::show(ui, &format!("q-att:{}", c.id), &imgs_doc, cache, imgs);
            }
        });
        ui.add_space(26.0);
        let n = t.answers.len();
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(if n == 0 {
                    "Pas encore de réponse".to_string()
                } else {
                    plural(n, "réponse", "réponses")
                })
                .font(site::font_semi(17.0))
                .color(theme::INK),
            );
        });
        ui.add_space(12.0);
        let flame = site::icon_tex(art, &ctx, "flamme", 15.0, theme::ORANGE);
        for (i, a) in t.answers.iter().enumerate() {
            let status = if a.best() {
                Some(("forum-meilleure", "Meilleure réponse", Status::Green))
            } else if a.validated() {
                Some(("forum-validee", "Validée", Status::Sky))
            } else {
                None
            };
            let (fill, border) = if a.validated() {
                (
                    Color32::from_rgb(0xF7, 0xFD, 0xFA),
                    Status::Green.colors().2,
                )
            } else {
                (theme::SURFACE, theme::BORDER)
            };
            let st_tex = status
                .and_then(|(icon, _, look)| site::icon_tex(art, &ctx, icon, 14.0, look.colors().1));
            sheet(ui, 28, fill, border, |ui| {
                let br = members.byline(
                    ui,
                    &a.author,
                    &a.date,
                    if status.is_some() { 205. } else { 60. },
                );
                let p = ui.painter();
                let left = match &flame {
                    Some(tx) => {
                        counter(p, br.right(), br.center().y, CounterIcon::Tex(tx), a.likes)
                    }
                    None => counter(
                        p,
                        br.right(),
                        br.center().y,
                        CounterIcon::Glyph(ph::FIRE),
                        a.likes,
                    ),
                };
                if let Some((_, label, look)) = status {
                    site::status_pill(
                        p,
                        pos2(left - 4.0, br.center().y),
                        st_tex.as_ref(),
                        label,
                        look,
                    );
                }
                ui.add_space(10.0);
                reader::show(ui, &format!("a:{}:{i}", c.id), &a.body, cache, imgs);
            });
            ui.add_space(12.0);
        }
    });
    if leave {
        thread.close();
        hub.to_top = true;
    } else if retry {
        let id = hub.thread.id.clone();
        hub.open_thread(&ctx, &id);
    }
}

/// Pastille orange des points d'une question ; renvoie son bord gauche.
fn points_pill(
    p: &egui::Painter,
    right: f32,
    cy: f32,
    points: u64,
    medal: Option<&egui::TextureHandle>,
) -> f32 {
    let g = p.layout_no_wrap(
        format!("{points} pts"),
        site::font_semi(12.5),
        theme::ORANGE_DARK,
    );
    let pr = Rect::from_min_max(
        pos2(right - g.size().x - 36.0, cy - 13.0),
        pos2(right, cy + 13.0),
    );
    p.rect_filled(pr, CornerRadius::same(255), theme::ORANGE_WASH);
    if let Some(m) = medal {
        p.image(
            m.id(),
            Rect::from_center_size(pos2(pr.left() + 15.0, cy), vec2(14.0, 14.0)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    p.galley(
        pos2(pr.right() - 11.0 - g.size().x, cy - g.size().y * 0.5),
        g,
        theme::ORANGE_DARK,
    );
    pr.left()
}
