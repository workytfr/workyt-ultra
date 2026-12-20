//! Profils publics du catalogue, des fiches et du forum.
use super::{reader::Images, site, widgets};
use crate::{
    art::ArtCache,
    net::Job,
    theme,
    workyt::members::{self, Member, Portrait, Profile},
};
use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, RichText, Sense, TextureHandle, Ui};
use egui_phosphor::regular as ph;
use std::collections::{HashMap, HashSet};

struct Avatar {
    generated: Option<TextureHandle>,
    photo: Option<String>,
    frame: Option<String>,
}

struct Panel {
    member: Member,
    job: Option<Job<Profile>>,
    result: Option<Result<Profile, String>>,
}

#[derive(Default)]
pub(super) struct Members {
    cache: HashMap<String, Avatar>,
    images: Images,
    pending: HashSet<String>,
    batch: Option<Job<Vec<(String, Portrait)>>>,
    retry_at: f64,
    panel: Option<Panel>,
}

fn draw(p: &Painter, c: Pos2, r: f32, t: &TextureHandle, round: bool) {
    let rect = Rect::from_center_size(c, vec2(2. * r, 2. * r));
    let aspect = t.aspect_ratio();
    let half = vec2((0.5 / aspect).min(0.5), (0.5 * aspect).min(0.5));
    let uv = Rect::from_center_size(pos2(0.5, 0.5), half * 2.);
    p.add(
        egui::epaint::RectShape::filled(rect, if round { r as u8 } else { 0 }, Color32::WHITE)
            .with_texture(t.id(), uv),
    );
}

impl Members {
    pub fn is_open(&self) -> bool {
        self.panel.is_some()
    }

    pub fn open(&mut self, ctx: &egui::Context, m: &Member) {
        if !members::valid_id(&m.id) {
            return;
        }
        let id = m.id.clone();
        self.panel = Some(Panel {
            member: m.clone(),
            job: Some(Job::spawn(ctx, move || members::profile(&id))),
            result: None,
        });
    }

    pub fn avatar(&mut self, p: &Painter, c: Pos2, r: f32, m: &Member) {
        if !p
            .clip_rect()
            .intersects(Rect::from_center_size(c, vec2(2. * r, 2. * r)))
        {
            return;
        }
        let ctx = p.ctx();
        let entry = self.cache.get(&m.id);
        if entry.is_none() && members::valid_id(&m.id) {
            self.pending.insert(m.id.clone());
        }
        let photo = entry
            .and_then(|e| e.photo.as_deref())
            .or_else(|| (!m.image.is_empty()).then_some(m.image.as_str()));
        let texture = photo.and_then(|u| self.images.get_sized(ctx, u, 192).0);
        if let Some(t) = texture
            .as_ref()
            .or_else(|| entry.and_then(|e| e.generated.as_ref()))
        {
            draw(p, c, r, t, true);
        } else {
            p.circle_filled(c, r, theme::ORANGE_SOFT);
            let initial = m
                .label()
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            p.text(
                c,
                egui::Align2::CENTER_CENTER,
                initial,
                site::font_semi(r * 1.1),
                theme::ORANGE_DARK,
            );
        }
        if let Some(t) = entry
            .and_then(|e| e.frame.as_ref())
            .and_then(|u| self.images.get_sized(ctx, u, 192).0)
        {
            draw(p, c, r * 1.08, &t, false);
        }
    }

    pub fn byline(&mut self, ui: &mut Ui, m: &Member, sub: &str, reserve: f32) -> Rect {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.), Sense::hover());
        let p = ui.painter();
        let cy = r.center().y;
        self.avatar(p, pos2(r.left() + 22., cy), 22., m);
        let x = r.left() + 54.;
        let w = (r.width() - 54. - reserve).max(24.);
        let name = site::clamp(p, m.label(), site::font_semi(14.5), theme::INK, w, 1, None);
        let target = Rect::from_min_size(r.min, vec2(54. + name.size().x, 44.));
        let mut color = theme::INK;
        if members::valid_id(&m.id) {
            let response = ui
                .interact(
                    target,
                    ui.next_auto_id().with(("member", &m.id)),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!("Voir le profil de {}", m.label()));
            if response.hovered() {
                color = theme::ORANGE_DARK;
            }
            if response.clicked() {
                self.open(ui.ctx(), m);
            }
        }
        let offset = if sub.is_empty() { 0. } else { 9. };
        p.galley_with_override_text_color(pos2(x, cy - offset - name.size().y / 2.), name, color);
        if !sub.is_empty() {
            let subtitle = site::clamp(p, sub, site::font(12.5), theme::MUTED, w, 1, None);
            p.galley(
                pos2(x, cy + 10. - subtitle.size().y / 2.),
                subtitle,
                theme::MUTED,
            );
        }
        r
    }

    fn flush(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if let Some(result) = self.batch.as_ref().and_then(Job::take) {
            self.batch = None;
            match result {
                Ok(list) => {
                    for (id, portrait) in list {
                        let generated = portrait.fallback.map(|im| {
                            ctx.load_texture(
                                format!("avatar:{id}"),
                                im,
                                egui::TextureOptions::LINEAR,
                            )
                        });
                        self.cache.insert(
                            id,
                            Avatar {
                                generated,
                                photo: portrait.photo,
                                frame: portrait.frame,
                            },
                        );
                    }
                }
                Err(_) => self.retry_at = now + 30.,
            }
            ctx.request_repaint();
        }
        if self.batch.is_none() && now >= self.retry_at {
            let ids: Vec<_> = self
                .pending
                .drain()
                .filter(|id| !self.cache.contains_key(id))
                .take(100)
                .collect();
            if !ids.is_empty() {
                self.batch = Some(Job::spawn(ctx, move || members::portraits(&ids)));
            }
        }
        // Les éléments encore visibles seront redemandés au prochain passage.
        self.pending.clear();
    }

    pub fn show(&mut self, ctx: &egui::Context, art: &mut ArtCache) -> Option<String> {
        self.flush(ctx);
        let mut panel = self.panel.take()?;
        if let Some(result) = panel.job.as_ref().and_then(Job::take) {
            panel.job = None;
            panel.result = Some(result);
        }
        let mut close = false;
        let mut retry = false;
        let mut open = None;
        let response = egui::Modal::new(egui::Id::unique("workyt-public-profile"))
            .frame(
                egui::Frame::popup(&ctx.global_style())
                    .corner_radius(theme::R_LG)
                    .inner_margin(24),
            )
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 90.).clamp(210., 420.));
                ui.horizontal(|ui| {
                    site::label(ui, "Profil Workyt");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close = widgets::icon_btn(ui, ph::X, "Fermer", false).clicked();
                    });
                });
                let profile = panel.result.as_ref().and_then(|r| r.as_ref().ok());
                let m = profile.map(|p| &p.user).unwrap_or(&panel.member);
                ui.add_space(8.);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(68., 68.), Sense::hover());
                    self.avatar(ui.painter(), r.center(), 33., m);
                    ui.add_space(6.);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(m.label())
                                .font(site::font_semi(23.))
                                .color(theme::INK),
                        );
                        if let Some(p) = profile {
                            let points = format!(
                                "{} point{}",
                                p.points,
                                if p.points > 1 { "s" } else { "" }
                            );
                            let info = if p.role.is_empty() {
                                points
                            } else {
                                format!("{}  ·  {points}", p.role)
                            };
                            ui.label(
                                RichText::new(info)
                                    .font(site::font(14.))
                                    .color(theme::ORANGE_DARK),
                            );
                        }
                    });
                });
                ui.add_space(14.);
                match &panel.result {
                    None => {
                        ui.spinner();
                    }
                    Some(Err(e)) => {
                        ui.label(e);
                        retry = widgets::secondary(ui, ph::ARROW_CLOCKWISE, "Réessayer", None)
                            .clicked();
                    }
                    Some(Ok(p)) => {
                        // La fenêtre mesurée pendant le chargement est plus courte que les résultats.
                        let height = (ctx.content_rect().height() - 230.).max(96.);
                        egui::ScrollArea::vertical()
                            .id_salt(("profile-content", &m.id))
                            .min_scrolled_height(height)
                            .max_height(height)
                            .show(ui, |ui| {
                                if !p.bio.is_empty() {
                                    ui.label(
                                        RichText::new(&p.bio)
                                            .font(site::font(14.))
                                            .color(theme::INK2),
                                    );
                                    ui.add_space(12.);
                                }
                                ui.columns(3, |columns| {
                                    for ((ui, n), label) in columns
                                        .iter_mut()
                                        .zip(p.totals)
                                        .zip(["fiche", "question", "réponse"])
                                    {
                                        ui.label(
                                            RichText::new(n.to_string())
                                                .font(site::font_semi(20.))
                                                .color(theme::INK),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{label}{}",
                                                if n > 1 { "s" } else { "" }
                                            ))
                                            .font(site::font(13.))
                                            .color(theme::MUTED),
                                        );
                                    }
                                });
                                if !p.sheets.is_empty() {
                                    ui.add_space(18.);
                                    site::label(ui, "Dernières fiches");
                                    ui.add_space(6.);
                                    for (id, title, subject) in &p.sheets {
                                        if site::sheet_row(ui, art, subject, title)
                                            .on_hover_text(title)
                                            .clicked()
                                        {
                                            open = Some(id.clone());
                                        }
                                    }
                                }
                            });
                    }
                }
            });
        if retry {
            self.open(ctx, &panel.member);
        } else if !close && !response.should_close() && open.is_none() {
            self.panel = Some(panel);
        }
        open
    }
}
