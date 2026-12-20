//! Panneau « Sources » : chercher dans les cours, fiches et forum de Workyt, ou
//! récupérer une page web, puis poser des passages sur la fiche (toujours avec leur source).

use super::widgets::{self, section};
use crate::editor::Editor;
use crate::flow::{self, Piece};
use crate::net::Job;
use crate::sources::{self, Block, Clip, Found};
use crate::theme;
use egui::{vec2, RichText, Ui};
use egui_phosphor::regular as ph;

const CATEGORIES: [(&str, &str); 4] = [
    ("all", "Tout"),
    ("cours", "Cours"),
    ("fiches", "Fiches"),
    ("forum", "Forum"),
];

#[derive(Default)]
pub struct State {
    query: String,
    category: usize,
    url: String,
    results: Vec<Found>,
    searched: bool,
    search_job: Option<Job<Vec<Found>>>,
    clip_job: Option<Job<Clip>>,
    pub clip: Option<Clip>,
    /// La source du passage a déjà été mentionnée sur la fiche.
    credited: bool,
    error: Option<String>,
}

/// Morceaux de page pour tout un contenu récupéré.
pub fn clip_pieces(c: &Clip) -> Vec<Piece> {
    let mut out = vec![Piece::Title(c.title.clone()), Piece::Caption(c.credit())];
    let mut items: Vec<String> = Vec::new();
    for b in &c.blocks {
        if let Block::Item(t) = b {
            items.push(t.clone());
            continue;
        }
        if !items.is_empty() {
            out.push(Piece::Bullets(std::mem::take(&mut items)));
        }
        out.push(block_piece(b));
    }
    if !items.is_empty() {
        out.push(Piece::Bullets(items));
    }
    out
}

fn block_piece(b: &Block) -> Piece {
    match b {
        Block::Heading(t) => Piece::Subtitle(t.clone()),
        Block::Para(t) => Piece::Body(t.clone()),
        Block::Item(t) => Piece::Bullets(vec![t.clone()]),
        Block::Quote(t) => Piece::Boxed {
            label: "Exemple".into(),
            text: t.clone(),
            quiz: false,
        },
        Block::Math(t) => Piece::Math(t.clone()),
    }
}

pub fn panel(ui: &mut Ui, st: &mut State, ed: &mut Editor, send_to_ai: &mut Option<Clip>) {
    let now = ui.input(|i| i.time);
    poll(st);

    ui.label(RichText::new("Récupère un cours, une leçon, un exercice, une fiche ou une discussion du forum, ou le texte d'une page web.").color(theme::INK2).size(12.5));

    section(ui, "Dans Workyt");
    let resp = ui.add(
        egui::TextEdit::singleline(&mut st.query)
            .hint_text(format!(
                "{}  Ex. : théorème de Pythagore",
                ph::MAGNIFYING_GLASS
            ))
            .desired_width(f32::INFINITY),
    );
    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    ui.horizontal_wrapped(|ui| {
        for (i, (_, label)) in CATEGORIES.iter().enumerate() {
            if widgets::chip(ui, label, st.category == i).clicked() {
                st.category = i;
            }
        }
    });
    ui.add_space(4.0);
    let busy = st.search_job.is_some() || st.clip_job.is_some();
    ui.add_enabled_ui(!busy && !st.query.trim().is_empty(), |ui| {
        if (widgets::primary(ui, ph::MAGNIFYING_GLASS, "Chercher").clicked() || enter)
            && !st.query.trim().is_empty()
        {
            let (q, cat) = (st.query.clone(), CATEGORIES[st.category].0);
            st.error = None;
            st.search_job = Some(Job::spawn(ui.ctx(), move || {
                sources::workyt_search(&q, cat)
            }));
        }
    });
    if st.search_job.is_some() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new("Recherche…").color(theme::INK2));
        });
    }
    for (i, f) in st.results.clone().iter().enumerate() {
        if f.kind == "blog" && f.url.is_empty() {
            continue;
        }
        let resp = widgets::tile(
            ui,
            vec2(ui.available_width(), 52.0),
            ("found", i),
            |p, r| {
                let inner = r.shrink(4.0);
                p.rect_filled(inner, theme::R_SM, theme::SURFACE);
                let badge = p.layout_no_wrap(
                    f.kind_label().to_uppercase(),
                    theme::bold(9.0),
                    theme::ORANGE_DARK,
                );
                let br = egui::Rect::from_min_size(
                    inner.min + vec2(10.0, 9.0),
                    badge.size() + vec2(10.0, 4.0),
                );
                p.rect_filled(br, 4.0, theme::ORANGE_WASH);
                p.galley(br.min + vec2(5.0, 2.0), badge, theme::ORANGE_DARK);
                let title = p.layout(
                    f.title.clone(),
                    theme::semibold(12.5),
                    theme::INK,
                    inner.width() - br.width() - 26.0,
                );
                let tr = title
                    .rows
                    .first()
                    .map(|r| r.rect().height())
                    .unwrap_or(14.0);
                p.with_clip_rect(inner).galley(
                    egui::pos2(br.right() + 8.0, inner.top() + 8.0),
                    title,
                    theme::INK,
                );
                let sub = if f.subtitle.is_empty() {
                    f.url.trim_start_matches("https://").to_string()
                } else {
                    f.subtitle.clone()
                };
                p.with_clip_rect(inner).text(
                    egui::pos2(inner.left() + 10.0, inner.top() + 14.0 + tr),
                    egui::Align2::LEFT_TOP,
                    sub,
                    theme::body(10.5),
                    theme::MUTED,
                );
            },
        );
        if resp.clicked() && !busy {
            let f = f.clone();
            st.error = None;
            st.clip_job = Some(Job::spawn(ui.ctx(), move || sources::workyt_fetch(&f)));
        }
    }
    if st.searched && st.results.is_empty() && st.search_job.is_none() && st.error.is_none() {
        ui.label(
            RichText::new("Aucun résultat : essaie d'autres mots.")
                .color(theme::MUTED)
                .size(12.0),
        );
    }

    section(ui, "Une page web");
    let resp = ui.add(
        egui::TextEdit::singleline(&mut st.url)
            .hint_text("https://…")
            .desired_width(f32::INFINITY),
    );
    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    ui.add_space(4.0);
    ui.add_enabled_ui(!busy && !st.url.trim().is_empty(), |ui| {
        if (widgets::ghost(ui, ph::GLOBE, "Récupérer le texte").clicked() || enter)
            && !st.url.trim().is_empty()
        {
            let url = st.url.clone();
            st.error = None;
            st.clip_job = Some(Job::spawn(ui.ctx(), move || sources::fetch_web(&url)));
        }
    });
    ui.add_space(6.0);
    egui::Frame::new().fill(theme::PAPER2).corner_radius(theme::R_SM).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
        ui.label(
            RichText::new(format!(
                "{}  Les textes restent la propriété de leurs auteurs. Workyt Ultra ajoute toujours la source sur ta fiche : garde-la, et utilise ces passages pour réviser, pas pour les republier.",
                ph::SCALES
            ))
            .color(theme::INK2)
            .size(11.0),
        );
    });

    if st.clip_job.is_some() {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new("Récupération du contenu…").color(theme::INK2));
        });
    }
    if let Some(e) = &st.error {
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!("{}  {e}", ph::WARNING))
                .color(theme::SPELL)
                .size(12.0),
        );
    }

    let Some(clip) = st.clip.clone() else { return };
    section(ui, "Contenu récupéré");
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0, theme::BORDER))
        .corner_radius(theme::R_MD)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(&clip.title)
                    .font(theme::bold(14.0))
                    .color(theme::INK),
            );
            ui.label(
                RichText::new(&clip.source)
                    .color(theme::ORANGE_DARK)
                    .size(11.0),
            );
            ui.label(
                RichText::new(format!("{} passages", clip.blocks.len()))
                    .color(theme::MUTED)
                    .size(11.0),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if widgets::primary(ui, ph::FILE_PLUS, "Tout ajouter")
                    .on_hover_text("Ajoute le contenu sur de nouvelles pages, avec la source")
                    .clicked()
                {
                    let pages = flow::pages(&ed.doc, ui.painter(), &clip_pieces(&clip));
                    let n = pages.len();
                    ed.insert_pages(pages, now);
                    st.credited = true;
                    ed.toast = Some(format!(
                        "{n} page{} ajoutée{} avec la source.",
                        if n > 1 { "s" } else { "" },
                        if n > 1 { "s" } else { "" }
                    ));
                }
                if widgets::ghost(ui, ph::MAGIC_WAND, "Envoyer à l'IA")
                    .on_hover_text("Fais-en une fiche, des cartes mémoire ou un quiz")
                    .clicked()
                {
                    *send_to_ai = Some(clip.clone());
                }
            });
        });
    ui.add_space(6.0);
    ui.label(
        RichText::new("Clique sur un passage pour l'ajouter seul.")
            .color(theme::MUTED)
            .size(11.0),
    );
    for (i, b) in clip.blocks.iter().enumerate().take(300) {
        let (font, color) = match b {
            Block::Heading(_) => (theme::bold(12.5), theme::ORANGE_DARK),
            _ => (theme::body(12.0), theme::INK),
        };
        let shown = match b {
            Block::Item(t) => format!("• {}", t.replace("**", "")),
            Block::Quote(t) => format!("« {} »", t.replace("**", "")),
            Block::Math(t) => format!(
                "{}  {}",
                ph::FUNCTION,
                crate::math::plain(&crate::math::parse(t))
            ),
            other => other.text().replace("**", ""),
        };
        let shown: String = shown.chars().take(260).collect();
        let resp = ui
            .add(
                egui::Button::new(RichText::new(shown).font(font).color(color))
                    .wrap()
                    .fill(egui::Color32::TRANSPARENT)
                    .min_size(vec2(ui.available_width(), 0.0)),
            )
            .on_hover_text("Ajouter ce passage sur la page");
        if resp.clicked() {
            let w = (ed.doc.width - 104.0).min(560.0);
            let mut pieces = vec![block_piece(b)];
            if !st.credited {
                pieces.push(Piece::Caption(clip.credit()));
                st.credited = true;
            }
            for p in pieces {
                for mut e in flow::piece_elements(&p, w) {
                    e.h = flow::measure(ui.painter(), &e);
                    ed.add(e, now);
                }
            }
        }
        let _ = i;
    }
}

fn poll(st: &mut State) {
    if let Some(r) = st.search_job.as_ref().and_then(|j| j.take()) {
        st.search_job = None;
        st.searched = true;
        match r {
            Ok(list) => st.results = list,
            Err(e) => {
                st.results.clear();
                st.error = Some(e);
            }
        }
    }
    if let Some(r) = st.clip_job.as_ref().and_then(|j| j.take()) {
        st.clip_job = None;
        match r {
            Ok(c) => {
                st.clip = Some(c);
                st.credited = false;
            }
            Err(e) => st.error = Some(e),
        }
    }
}
