//! Écran d'accueil, en écran de démarrage d'application : une barre fixe (salutation,
//! recherche, Ouvrir, Nouvelle fiche), les modèles filtrables par niveau, les fiches
//! récentes en liste, et à droite un panneau avec Foxy et les accès à Workyt.

use super::hub::{bar, bar_title, pane, search_field, BAR_H};
use super::side::paint_thumb;
use super::{site, widgets, Action};
use crate::art::ArtCache;
use crate::model::*;
use crate::motion;
use crate::storage::Recent;
use crate::templates::TEMPLATES;
use crate::theme;
use egui::emath::TSTransform;
use egui::{
    pos2, vec2, Align, Align2, CornerRadius, Id, Layout, Rect, RichText, Sense, Stroke, Ui,
};
use egui_phosphor::regular as ph;
use std::sync::OnceLock;

pub const WORDMARK: &str = include_str!("../../assets/brand/workyt-ultra-wordmark-light.svg");

/// Panneau de droite (Foxy, accès à Workyt), à partir de cette largeur de fenêtre.
const SIDE_W: f32 = 300.0;
const SIDE_MIN: f32 = 980.0;
const LEVELS: [&str; 4] = ["Tous", "Primaire", "Collège", "Lycée"];

/// Ce que l'accueil retient d'une image à l'autre.
#[derive(Default)]
pub struct HomeState {
    pub query: String,
    pub level: usize,
    /// Tous les modèles, plutôt qu'une seule rangée.
    pub all: bool,
}

/// Les miniatures des modèles ne changent jamais : on construit les documents une fois.
pub(super) fn template_docs() -> &'static Vec<Document> {
    static DOCS: OnceLock<Vec<Document>> = OnceLock::new();
    DOCS.get_or_init(|| TEMPLATES.iter().map(|t| (t.build)()).collect())
}

/// Entrée douce : fondu + 8 px de montée.
fn enter<R>(ui: &mut Ui, id: Id, delay: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let t = motion::appear(ui.ctx(), id, delay);
    let layer = egui::LayerId::new(ui.layer_id().order, id);
    let resp = ui.scope_builder(egui::UiBuilder::new().layer_id(layer), |ui| {
        ui.set_opacity(t);
        add(ui)
    });
    let dy = (1.0 - t) * 8.0;
    ui.ctx()
        .set_transform_layer(layer, TSTransform::from_translation(vec2(0.0, dy)));
    ui.ctx().set_sublayer(ui.layer_id(), layer);
    resp.inner
}

/// Sans accents ni majuscules, pour chercher.
fn fold(s: &str) -> String {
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

pub(super) fn matches(q: &str, fields: &[&str]) -> bool {
    let haystack = fold(&fields.join(" "));
    fold(q)
        .split_whitespace()
        .all(|term| haystack.contains(term))
}

/// Un modèle convient au niveau choisi (« Tous niveaux » et « Libre » conviennent à tous).
fn level_ok(level: &str, pick: usize) -> bool {
    pick == 0 || level.contains(LEVELS[pick]) || level == "Tous niveaux" || level == "Libre"
}

/// « il y a 3 h », « hier », « il y a 2 sem. ».
pub fn ago(then: u64, now: u64) -> String {
    let d = now.saturating_sub(then);
    match d {
        0..=59 => "à l'instant".into(),
        60..=3599 => format!("il y a {} min", d / 60),
        3600..=86_399 => format!("il y a {} h", d / 3600),
        86_400..=172_799 => "hier".into(),
        172_800..=604_799 => format!("il y a {} jours", d / 86_400),
        604_800..=2_591_999 => format!("il y a {} sem.", d / 604_800),
        _ => format!("il y a {} mois", (d / 2_592_000).max(1)),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    art: &mut ArtCache,
    recents: &[Recent],
    has_autosave: bool,
    actions: &mut Vec<Action>,
    st: &mut HomeState,
    who: Option<String>,
) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, 0.0, theme::PAPER);
    let bar_r = Rect::from_min_size(full.min, vec2(full.width(), BAR_H));
    let body = Rect::from_min_max(pos2(full.left(), bar_r.bottom()), full.max);

    // ── Barre : salutation, recherche, ouvrir, nouvelle fiche.
    let hello = match &who {
        Some(n) => format!("Bonjour {}", n.split_whitespace().next().unwrap_or(n)),
        None => "Accueil".to_string(),
    };
    bar(ui, bar_r, |ui| {
        bar_title(ui, art, "cartable", &hello, "");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::primary(ui, ph::PLUS, "Nouvelle fiche")
                .on_hover_text("Une page blanche (Ctrl+N)")
                .clicked()
            {
                actions.push(Action::NewBlank);
            }
            if widgets::secondary(ui, ph::FOLDER_OPEN, "Ouvrir", None)
                .on_hover_text("Ouvrir une fiche .wkt (Ctrl+O)")
                .clicked()
            {
                actions.push(Action::Open);
            }
            let w = (ui.available_width() - 260.0).clamp(160.0, 320.0);
            search_field(
                ui,
                "home",
                &mut st.query,
                "Rechercher un modèle ou une fiche…",
                w,
            );
        });
    });

    let side = body.width() >= SIDE_MIN;
    let main = if side {
        Rect::from_min_max(body.min, pos2(body.right() - SIDE_W, body.bottom()))
    } else {
        body
    };

    // ── Contenu principal.
    pane(ui, main, "home", 1180.0, 28.0, false, |ui| {
        if has_autosave {
            enter(ui, Id::new("home-restore"), 0.0, |ui| {
                restore_banner(ui, actions)
            });
            ui.add_space(22.0);
        }

        // Modèles.
        let shown: Vec<usize> = (0..TEMPLATES.len())
            .filter(|&i| {
                level_ok(TEMPLATES[i].level, st.level)
                    && matches(
                        &st.query,
                        &[TEMPLATES[i].title, TEMPLATES[i].blurb, TEMPLATES[i].level],
                    )
            })
            .collect();
        let cols = cols_for(ui.available_width());
        let folded = !st.all && st.query.trim().is_empty() && shown.len() > cols;
        ui.horizontal(|ui| {
            section_title(ui, "Modèles", shown.len());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if shown.len() > cols && st.query.trim().is_empty() {
                    let label = if st.all {
                        "Moins".to_string()
                    } else {
                        "Tout voir".to_string()
                    };
                    if widgets::ghost(
                        ui,
                        if st.all { ph::CARET_UP } else { ph::CARET_DOWN },
                        &label,
                    )
                    .clicked()
                    {
                        st.all = !st.all;
                    }
                }
                let opts: Vec<(&str, &str, &str)> = LEVELS.iter().map(|l| ("", *l, "")).collect();
                if let Some(i) = widgets::segmented(ui, "home-level", &opts, st.level) {
                    st.level = i;
                }
            });
        });
        ui.add_space(14.0);
        if shown.is_empty() {
            hint(ui, "Aucun modèle ne correspond.");
        } else {
            let list = if folded { &shown[..cols] } else { &shown[..] };
            templates(ui, art, list, actions);
        }

        // Fiches récentes.
        let rec: Vec<&Recent> = recents
            .iter()
            .filter(|r| matches(&st.query, &[&r.title, &r.path.to_string_lossy()]))
            .take(12)
            .collect();
        ui.add_space(18.0);
        ui.horizontal(|ui| section_title(ui, "Fiches récentes", rec.len()));
        ui.add_space(12.0);
        if rec.is_empty() {
            hint(
                ui,
                if recents.is_empty() {
                    "Les fiches que tu ouvres ou enregistres apparaîtront ici."
                } else {
                    "Aucune fiche récente ne correspond."
                },
            );
        } else {
            recent_list(ui, art, &rec, actions);
        }
    });

    // ── Panneau de droite.
    if side {
        let sr = Rect::from_min_max(pos2(main.right(), body.top()), body.max);
        ui.painter().rect_filled(sr, 0.0, theme::SURFACE);
        ui.painter().vline(
            sr.left() + 0.5,
            sr.y_range(),
            Stroke::new(1.0, theme::BORDER),
        );
        pane(ui, sr, "home-side", SIDE_W, 20.0, false, |ui| {
            side_panel(ui, art, actions)
        });
    }
}

fn section_title(ui: &mut Ui, title: &str, n: usize) {
    ui.label(
        RichText::new(title)
            .font(site::font_semi(17.0))
            .color(theme::INK),
    );
    ui.label(
        RichText::new(n.to_string())
            .font(site::font(13.0))
            .color(theme::MUTED),
    );
}

fn hint(ui: &mut Ui, text: &str) {
    egui::Frame::new()
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(18, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(text)
                    .font(site::font(14.0))
                    .color(theme::MUTED),
            );
        });
}

fn restore_banner(ui: &mut Ui, actions: &mut Vec<Action>) {
    egui::Frame::new()
        .fill(theme::ORANGE_WASH)
        .stroke(Stroke::new(1.0, theme::ORANGE_SOFT))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(ph::CLOCK_COUNTER_CLOCKWISE)
                        .size(20.0)
                        .color(theme::ORANGE_DARK),
                );
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Une fiche n'a pas été enregistrée")
                            .font(site::font_semi(14.0))
                            .color(theme::INK),
                    );
                    ui.label(
                        RichText::new("Workyt Ultra l'a gardée au chaud. Tu veux la reprendre ?")
                            .font(site::font(13.0))
                            .color(theme::INK2),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::primary(ui, "", "Reprendre").clicked() {
                        actions.push(Action::RestoreAutosave);
                    }
                    if widgets::ghost(ui, "", "Oublier").clicked() {
                        actions.push(Action::DiscardAutosave);
                    }
                });
            });
        });
}

/// Colonnes de la grille des modèles.
fn cols_for(w: f32) -> usize {
    ((w + 16.0) / (140.0 + 16.0)).floor().clamp(2.0, 7.0) as usize
}

fn templates(ui: &mut Ui, art: &mut ArtCache, shown: &[usize], actions: &mut Vec<Action>) {
    let docs = template_docs();
    let gap = 16.0;
    let cols = cols_for(ui.available_width());
    let col_w = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
    let thumb_h = (col_w * 1.1).round();
    for chunk in shown.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &i in chunk {
                let t = &TEMPLATES[i];
                let doc = &docs[i];
                enter(
                    ui,
                    Id::new(("home-tpl", i)),
                    0.04 + i as f32 * motion::STAGGER * 0.5,
                    |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(col_w);
                            let resp = widgets::tile(
                                ui,
                                vec2(col_w, thumb_h),
                                ("home-tile", i),
                                |p, r| {
                                    p.rect_filled(r.shrink(1.0), theme::R_SM + 1, theme::CANVAS);
                                    paint_thumb(p, art, doc, r.shrink(12.0));
                                },
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(t.title)
                                    .font(site::font_semi(14.0))
                                    .color(theme::INK),
                            );
                            ui.label(
                                RichText::new(t.level)
                                    .font(site::font(12.0))
                                    .color(theme::MUTED),
                            );
                            if resp.on_hover_text(t.blurb).clicked() {
                                actions.push(Action::OpenTemplate(i));
                            }
                        });
                    },
                );
            }
        });
        ui.add_space(gap + 4.0);
    }
}

/// Les fiches récentes, en liste dans un cadre blanc (titre, dossier, ouverte il y a…).
fn recent_list(ui: &mut Ui, art: &mut ArtCache, rec: &[&Recent], actions: &mut Vec<Action>) {
    let ctx = ui.ctx().clone();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let icon = site::icon_tex(art, &ctx, "fiche", 18.0, theme::ORANGE);
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, r) in rec.iter().enumerate() {
                let (row, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
                let p = ui.painter();
                if resp.hovered() {
                    p.rect_filled(row, CornerRadius::same(9), theme::HOVER);
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if i + 1 < rec.len() && !resp.hovered() {
                    p.hline(
                        row.left() + 60.0..=row.right() - 12.0,
                        row.bottom() - 0.5,
                        Stroke::new(1.0, theme::DIVIDER),
                    );
                }
                let ir = Rect::from_center_size(
                    pos2(row.left() + 30.0, row.center().y),
                    vec2(34.0, 34.0),
                );
                p.rect_filled(ir, CornerRadius::same(9), theme::ORANGE_WASH);
                if let Some(t) = &icon {
                    p.image(
                        t.id(),
                        Rect::from_center_size(ir.center(), vec2(18.0, 18.0)),
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                }
                let when = p.layout_no_wrap(ago(r.opened_at, now), site::font(12.5), theme::MUTED);
                let right = row.right() - 16.0 - if resp.hovered() { 26.0 } else { 0.0 };
                p.galley(
                    pos2(right - when.size().x, row.center().y - when.size().y * 0.5),
                    when.clone(),
                    theme::MUTED,
                );
                let tw = right - when.size().x - 24.0 - (row.left() + 60.0);
                let title =
                    site::clamp(p, &r.title, site::font_semi(14.5), theme::INK, tw, 1, None);
                p.galley(
                    pos2(row.left() + 60.0, row.center().y - 1.0 - title.size().y),
                    title,
                    theme::INK,
                );
                let folder = r
                    .path
                    .parent()
                    .map(|d| d.to_string_lossy().to_string())
                    .unwrap_or_default();
                let fg = site::clamp(p, &folder, site::font(12.0), theme::MUTED, tw, 1, None);
                p.galley(
                    pos2(row.left() + 60.0, row.center().y + 3.0),
                    fg,
                    theme::MUTED,
                );
                if resp.hovered() {
                    p.text(
                        pos2(row.right() - 22.0, row.center().y),
                        Align2::CENTER_CENTER,
                        ph::ARROW_RIGHT,
                        egui::FontId::proportional(15.0),
                        theme::INK2,
                    );
                }
                if resp.on_hover_text(r.path.to_string_lossy()).clicked() {
                    actions.push(Action::OpenPath(r.path.clone()));
                }
            }
        });
}

/// Panneau de droite : Foxy et une astuce, puis les rubriques de Workyt.
fn side_panel(ui: &mut Ui, art: &mut ArtCache, actions: &mut Vec<Action>) {
    use super::hub::Section;
    let ctx = ui.ctx().clone();
    // Foxy et une astuce, qui change chaque jour.
    egui::Frame::new().fill(theme::PAPER).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::same(16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            if let Some(tex) = art.art(&ctx, ArtSource::Foxy, "bonjour", None, 240.0) {
                ui.add(egui::Image::new(&tex).fit_to_exact_size(vec2(112.0, 112.0)));
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new("L'astuce de Foxy").font(site::font_semi(14.5)).color(theme::INK));
        ui.add_space(2.0);
        const TIPS: [&str; 6] = [
            "Ctrl+F cherche un mot dans ta fiche, et peut le remplacer partout.",
            "En mode révision, les réponses cachées se dévoilent d'un clic.",
            "Tape une formule comme sur un cahier : Workyt Ultra la met en forme.",
            "Depuis un cours ou une fiche de Workyt, « Faire une fiche » la reprend dans l'atelier.",
            "Un double-clic sur un fichier .wkt l'ouvre directement ici.",
            "Foxy souligne les fautes : clic droit pour voir les corrections.",
        ];
        let day = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0) as usize;
        ui.label(RichText::new(TIPS[day % TIPS.len()]).font(site::font(13.5)).color(theme::INK2));
    });
    ui.add_space(22.0);
    site::label(ui, "Explorer Workyt");
    ui.add_space(8.0);
    for (s, icon, title, sub) in [
        (
            Section::Courses,
            "cours",
            "Cours",
            "Leçons, exercices corrigés, quiz",
        ),
        (
            Section::Fiches,
            "fiche",
            "Fiches",
            "Les fiches de la communauté",
        ),
        (
            Section::Forum,
            "forum",
            "Forum",
            "Des questions, des réponses",
        ),
    ] {
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(r, CornerRadius::same(10), theme::HOVER);
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let ir = Rect::from_center_size(pos2(r.left() + 26.0, r.center().y), vec2(38.0, 38.0));
        p.rect_filled(ir, CornerRadius::same(10), theme::ORANGE_WASH);
        site::icon_at(
            p,
            art,
            &ctx,
            icon,
            Rect::from_center_size(ir.center(), vec2(22.0, 22.0)),
            theme::ORANGE,
        );
        p.text(
            pos2(r.left() + 56.0, r.center().y - 9.0),
            Align2::LEFT_CENTER,
            title,
            site::font_semi(14.5),
            theme::INK,
        );
        p.text(
            pos2(r.left() + 56.0, r.center().y + 10.0),
            Align2::LEFT_CENTER,
            sub,
            site::font(12.5),
            theme::MUTED,
        );
        p.text(
            pos2(r.right() - 14.0, r.center().y),
            Align2::CENTER_CENTER,
            ph::CARET_RIGHT,
            egui::FontId::proportional(13.0),
            theme::MUTED,
        );
        if resp.clicked() {
            actions.push(Action::Browse(s));
        }
    }
    ui.add_space(26.0);
    ui.label(RichText::new("Workyt Ultra · fait par Workyt, l'association d'aide aux devoirs. Polices, stickers et dictionnaire libres : voir Crédits.").font(site::font(11.5)).color(theme::MUTED));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtres_de_l_accueil() {
        assert!(matches("carte", &["Carte mentale"]));
        assert!(matches("frise", &["Frise chronologique"]));
        assert!(matches(
            "ecole",
            &["Sur cahier Seyès, en écriture d'école."]
        ));
        assert!(!matches("chimie", &["Fiche de leçon"]));
        assert!(level_ok("Collège · Lycée", 3));
        assert!(level_ok("Libre", 1));
        assert!(!level_ok("Primaire", 2));
        assert_eq!(ago(1000, 1030), "à l'instant");
        assert_eq!(ago(0, 7200), "il y a 2 h");
        assert_eq!(ago(0, 90_000), "hier");
    }
}
