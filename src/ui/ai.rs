//! Panneau « IA » (Foxy IA) et fenêtre de connexion des fournisseurs.

use super::widgets::{self, section};
use super::Action;
use crate::ai::client::{self, Answer};
use crate::ai::tasks::{self, Output, Request, Task, LEVELS};
use crate::ai::{self, Kind, Provider};
use crate::art::ArtCache;
use crate::editor::Editor;
use crate::flow::{self, Piece};
use crate::model::*;
use crate::net::Job;
use crate::sources::Clip;
use crate::theme;
use egui::{pos2, vec2, Id, RichText, Ui};
use egui_phosphor::regular as ph;

mod consumption;
mod generation;
mod review;
pub use generation::{poll, State};

pub fn panel(
    ui: &mut Ui,
    st: &mut State,
    ed: &mut Editor,
    art: &mut ArtCache,
    actions: &mut Vec<Action>,
) {
    if st.show_preview(ui, art, ed) {
        return;
    }
    let settings = ai::settings();
    let provider = ai::active();

    let Some(p) = provider.filter(|p| p.ready()) else {
        connect_card(ui, art, actions, !settings.providers.is_empty());
        return;
    };

    // Fournisseur en cours.
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0, theme::BORDER))
        .corner_radius(theme::R_MD)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                logo(ui, p.kind, 30.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&p.name)
                            .font(theme::semibold(12.5))
                            .color(theme::INK),
                    );
                    ui.label(RichText::new(&p.model).color(theme::MUTED).size(10.5));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::icon_btn(ui, ph::GEAR_SIX, "Gérer mes IA", false).clicked() {
                        actions.push(Action::AiSettings);
                    }
                });
            });
            consumption::show(ui, &p.id);
        });

    if !p.kind.is_cli() {
        match client::endpoint(&p) {
            Ok(host) => {
                ui.label(
                    RichText::new(format!("{}  {host}", ph::LOCK_SIMPLE))
                        .size(11.)
                        .color(theme::MUTED),
                );
            }
            Err(e) => {
                ui.label(RichText::new(e).color(theme::SPELL));
                return;
            }
        }
    }
    if !settings.consent {
        ui.add_space(8.0);
        egui::Frame::new().fill(theme::ORANGE_WASH).stroke(egui::Stroke::new(1.0, theme::ORANGE_SOFT)).corner_radius(theme::R_MD).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Avant de commencer").font(theme::bold(13.0)).color(theme::INK));
            let where_ = if p.kind.is_cli() {
                format!("Le texte que tu choisis est envoyé à {} avec ton propre compte, par l'outil installé sur ce PC.", p.kind.label())
            } else if p.kind.is_local() {
                "Le texte reste sur ton ordinateur : le modèle tourne en local.".to_string()
            } else {
                format!("Le texte que tu choisis est envoyé à {} pour être traité, avec ton compte.", p.kind.label())
            };
            ui.label(RichText::new(format!("{where_} N'y mets pas d'informations personnelles (nom, adresse, notes…). L'IA peut se tromper : relis toujours ce qu'elle écrit.")).color(theme::INK2).size(12.0));
            ui.add_space(6.0);
            if widgets::primary(ui, "", "J'ai compris").clicked() {
                let mut s = ai::settings();
                s.consent = true;
                ai::save(s);
            }
        });
        return;
    }

    generation::form(ui, st, ed, p);
}

fn connect_card(ui: &mut Ui, art: &mut ArtCache, actions: &mut Vec<Action>, has_providers: bool) {
    ui.add_space(10.0);
    ui.vertical_centered(|ui| {
        if let Some(tex) = art.art(ui.ctx(), ArtSource::Foxy, "reflechit", None, 240.0) {
            ui.add(egui::Image::new(&tex).fit_to_exact_size(vec2(72.0, 72.0)));
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new("Branche ton IA")
                .font(theme::semibold(15.0))
                .color(theme::INK),
        );
    });
    ui.add_space(6.0);
    ui.label(
        RichText::new("Utilise ton propre compte Claude, ChatGPT, Mistral, Gemini ou OpenRouter, ou une IA gratuite installée sur ton PC avec Ollama. Foxy s'en sert pour créer des cartes mémoire, des quiz, des résumés et des fiches complètes à partir de tes cours.")
            .color(theme::INK2)
            .size(12.0),
    );
    ui.add_space(12.0);
    let label = if has_providers {
        "Choisir mon IA"
    } else {
        "Connecter une IA"
    };
    if widgets::primary(ui, ph::PLUG, label).clicked() {
        actions.push(Action::AiSettings);
    }
    ui.add_space(16.0);
    for line in [
        (
            ph::LOCK_SIMPLE,
            "Ta clé reste dans le coffre-fort de ton ordinateur.",
        ),
        (
            ph::ARROW_RIGHT,
            "Tes demandes vont directement chez le fournisseur choisi, sans passer par Workyt.",
        ),
        (
            ph::USERS,
            "Moins de 18 ans ? Demande à un parent ou à un enseignant de configurer la clé.",
        ),
    ] {
        ui.label(
            RichText::new(format!("{}  {}", line.0, line.1))
                .color(theme::MUTED)
                .size(11.0),
        );
        ui.add_space(2.0);
    }
}

// ---------- Fenêtre « Mes IA » ----------

#[derive(Default)]
pub struct Setup {
    draft: Option<Draft>,
    test: Option<Job<Vec<String>>>,
    message: Option<(bool, String)>,
}

struct Draft {
    p: Provider,
    key: String,
    is_new: bool,
    existing_key: Option<String>,
}

/// Contenu de la fenêtre. Renvoie vrai pour la fermer.
pub fn setup_ui(ui: &mut Ui, s: &mut Setup) -> bool {
    if let Some(r) = s.test.as_ref().and_then(|j| j.take()) {
        s.test = None;
        match r {
            Ok(models) => {
                if let Some(d) = s.draft.as_mut() {
                    if d.p.model.is_empty() || !models.contains(&d.p.model) {
                        d.p.model = pick_default(&d.p, &models);
                    }
                    d.p.models = models.clone();
                }
                let cli = s.draft.as_ref().is_some_and(|d| d.p.kind.is_cli());
                s.message = Some((
                    true,
                    if cli {
                        "Ça marche : l'outil a répondu avec ton compte.".to_string()
                    } else {
                        format!("Connexion réussie : {} modèles disponibles.", models.len())
                    },
                ));
            }
            Err(e) => s.message = Some((false, e)),
        }
    }
    let mut close = false;
    ui.set_width(560.0);
    ui.label(
        RichText::new("Mes IA")
            .font(theme::semibold(17.0))
            .color(theme::INK),
    );
    ui.add_space(2.0);
    ui.label(RichText::new("Branche ton propre compte d'IA : ton abonnement Claude, ChatGPT ou Google passe par l'outil installé sur ce PC, sinon une clé. Les clés sont rangées dans le trousseau sécurisé de ton système, jamais dans un fichier, et tes demandes vont directement chez le fournisseur.").color(theme::INK2).size(12.0));
    ui.add_space(10.0);

    if s.draft.is_none() {
        let mut settings = ai::settings();
        let mut changed = false;
        let mut edit: Option<Provider> = None;
        let mut remove: Option<String> = None;
        if settings.providers.is_empty() {
            ui.label(RichText::new("Aucune IA connectée pour l'instant.").color(theme::MUTED));
        }
        for p in &settings.providers {
            egui::Frame::new()
                .fill(theme::SURFACE)
                .stroke(egui::Stroke::new(1.0, theme::BORDER))
                .corner_radius(theme::R_MD)
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let active = settings.active.as_deref() == Some(&p.id);
                        if ui
                            .radio(active, "")
                            .on_hover_text("Utiliser cette IA")
                            .clicked()
                            && !active
                        {
                            settings.active = Some(p.id.clone());
                            changed = true;
                        }
                        logo(ui, p.kind, 32.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(&p.name)
                                    .font(theme::semibold(13.0))
                                    .color(theme::INK),
                            );
                            let status = if p.ready() {
                                if p.kind.is_cli() {
                                    format!("Ton compte · modèle {}", p.model)
                                } else {
                                    p.model.clone()
                                }
                            } else if p.kind.is_cli() {
                                format!("{} est introuvable sur ce PC", p.kind.label())
                            } else {
                                "À terminer : clé ou modèle manquant".into()
                            };
                            ui.label(
                                RichText::new(status)
                                    .color(if p.ready() {
                                        theme::MUTED
                                    } else {
                                        theme::SPELL
                                    })
                                    .size(11.0),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::icon_btn(
                                ui,
                                ph::TRASH,
                                "Supprimer (et effacer la clé)",
                                false,
                            )
                            .clicked()
                            {
                                remove = Some(p.id.clone());
                            }
                            if widgets::icon_btn(ui, ph::PENCIL_SIMPLE, "Modifier", false).clicked()
                            {
                                edit = Some(p.clone());
                            }
                        });
                    });
                    consumption::show(ui, &p.id);
                });
            ui.add_space(4.0);
        }
        if let Some(id) = remove {
            ai::delete_key(&id);
            settings.providers.retain(|p| p.id != id);
            if settings.active.as_deref() == Some(&id) {
                settings.active = settings.providers.first().map(|p| p.id.clone());
            }
            changed = true;
        }
        if changed {
            ai::save(settings);
        }
        if let Some(p) = edit {
            let existing_key = ai::get_key(&p.id);
            s.draft = Some(Draft {
                p,
                key: String::new(),
                is_new: false,
                existing_key,
            });
            s.message = None;
        }

        widgets::section(ui, "Ajouter une IA");
        let col = (ui.available_width() - 16.0) / 3.0;
        egui::Grid::new("ai-kinds")
            .spacing(vec2(8.0, 8.0))
            .show(ui, |ui| {
                for (i, k) in Kind::ALL.iter().enumerate() {
                    let tex = logo_tex(ui.ctx(), *k);
                    let resp = widgets::tile(ui, vec2(col, 72.0), ("kind", i), |pa, r| {
                        let inner = r;
                        let badge = egui::Rect::from_min_size(
                            inner.left_top() + vec2(10.0, 9.0),
                            vec2(26.0, 26.0),
                        );
                        paint_logo(pa, badge, *k, tex.as_ref());
                        let tx = badge.right() + 8.0;
                        pa.text(
                            pos2(tx, badge.center().y),
                            egui::Align2::LEFT_CENTER,
                            k.label(),
                            theme::semibold(12.0),
                            theme::INK,
                        );
                        let g = pa.layout(
                            k.blurb().to_string(),
                            theme::body(9.5),
                            theme::MUTED,
                            inner.right() - 10.0 - tx,
                        );
                        pa.with_clip_rect(inner).galley(
                            pos2(tx, badge.bottom() + 3.0),
                            g,
                            theme::MUTED,
                        );
                    });
                    if resp.clicked() {
                        s.draft = Some(Draft {
                            p: Provider::new(*k),
                            key: String::new(),
                            is_new: true,
                            existing_key: None,
                        });
                        s.message = None;
                    }
                    if i % 3 == 2 {
                        ui.end_row();
                    }
                }
            });
        ui.add_space(14.0);
        if widgets::primary(ui, "", "Fermer").clicked() {
            close = true;
        }
        return close;
    }

    // Formulaire d'un fournisseur.
    let d = s.draft.as_mut().unwrap();
    let kind = d.p.kind;
    ui.horizontal(|ui| {
        logo(ui, kind, 34.0);
        ui.label(
            RichText::new(kind.label())
                .font(theme::bold(15.0))
                .color(theme::INK),
        );
        if let Some(url) = kind.key_page() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if kind.is_local() || kind.is_cli() {
                    "Télécharger"
                } else {
                    "Créer une clé"
                };
                if widgets::ghost(ui, ph::ARROW_SQUARE_OUT, label).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                }
            });
        }
    });
    if kind.is_cli() {
        let (login, found) = (
            match kind {
                Kind::ClaudeCode => "« claude » puis /login",
                Kind::Codex => "« codex login »",
                _ => "« gemini »",
            },
            ai::cli::find(kind),
        );
        let state = match &found {
            Some(path) => format!("{}  Trouvé : {}", ph::CHECK_CIRCLE, path.display()),
            None => format!(
                "{}  Introuvable sur ce PC : installe-le d'abord.",
                ph::WARNING
            ),
        };
        ui.label(RichText::new(format!("Pas de clé : Workyt Ultra utilise l'outil déjà installé, avec ton abonnement. Connecte-toi une fois dans un terminal ({login}), puis teste. Workyt utilise un dossier de travail dédié et demande à l’outil de limiter ses accès. Utilise uniquement un outil de confiance.")).color(theme::INK2).size(12.0));
        ui.label(
            RichText::new(state)
                .color(if found.is_some() {
                    theme::SUCCESS
                } else {
                    theme::SPELL
                })
                .size(12.0),
        );
    }
    if kind.is_local() {
        ui.label(RichText::new("Installe le logiciel, télécharge un modèle (par ex. « ollama pull llama3.2 » ou « mistral »), puis teste la connexion. Rien ne quitte ton ordinateur.").color(theme::INK2).size(12.0));
    }
    ui.add_space(8.0);
    egui::Grid::new("ai-form")
        .num_columns(2)
        .spacing(vec2(12.0, 10.0))
        .show(ui, |ui| {
            ui.label("Nom");
            ui.add(egui::TextEdit::singleline(&mut d.p.name).desired_width(380.0));
            ui.end_row();
            if !kind.is_cli() {
                ui.label("Adresse");
                ui.add(
                    egui::TextEdit::singleline(&mut d.p.base_url)
                        .hint_text("https://…/v1")
                        .desired_width(380.0),
                );
                ui.end_row();
            }
            if kind.needs_key() || kind == Kind::Custom {
                ui.label("Clé d'API");
                let hint = match &d.existing_key {
                    Some(k) => format!(
                        "Enregistrée : {} (laisse vide pour la garder)",
                        ai::masked(k)
                    ),
                    None => "Colle ta clé ici".into(),
                };
                ui.add(
                    egui::TextEdit::singleline(&mut d.key)
                        .password(true)
                        .hint_text(hint)
                        .desired_width(380.0),
                );
                ui.end_row();
            }
            ui.label("Modèle");
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut d.p.model)
                        .hint_text("Teste la connexion pour voir la liste")
                        .desired_width(250.0),
                );
                if !d.p.models.is_empty() {
                    egui::ComboBox::from_id_salt("ai-models")
                        .width(120.0)
                        .selected_text("Choisir…")
                        .height(320.0)
                        .show_ui(ui, |ui| {
                            for m in d.p.models.clone() {
                                ui.selectable_value(&mut d.p.model, m.clone(), m);
                            }
                        });
                }
            });
            ui.end_row();
        });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let testing = s.test.is_some();
        ui.add_enabled_ui(
            !testing && (kind.is_cli() || !d.p.base_url.trim().is_empty()),
            |ui| {
                if widgets::ghost(ui, ph::PLUGS_CONNECTED, "Tester la connexion").clicked() {
                    let p = d.p.clone();
                    let key = if d.key.trim().is_empty() {
                        d.existing_key.clone()
                    } else {
                        Some(d.key.clone())
                    };
                    s.message = None;
                    s.test = Some(Job::spawn(ui.ctx(), move || {
                        client::list_models(&p, key.as_deref())
                    }));
                }
            },
        );
        if testing {
            ui.spinner();
        }
    });
    if let Some((ok, m)) = &s.message {
        ui.label(
            RichText::new(format!(
                "{}  {m}",
                if *ok { ph::CHECK_CIRCLE } else { ph::WARNING }
            ))
            .color(if *ok { theme::SUCCESS } else { theme::SPELL })
            .size(12.0),
        );
    }
    if kind.needs_key() {
        ui.add_space(6.0);
        ui.label(RichText::new("Les fournisseurs demandent souvent d'avoir 18 ans pour créer une clé : un adulte peut la configurer pour toi. L'usage de la clé est facturé sur son compte.").color(theme::MUTED).size(11.0));
    }
    ui.add_space(14.0);
    let d = s.draft.as_mut().unwrap();
    let mut done = false;
    let mut cancel = false;
    ui.horizontal(|ui| {
        let can_save = (kind.is_cli() || !d.p.base_url.trim().is_empty())
            && !d.p.model.trim().is_empty()
            && (!kind.needs_key() || !d.key.trim().is_empty() || d.existing_key.is_some());
        ui.add_enabled_ui(can_save, |ui| {
            if widgets::primary(ui, ph::CHECK, "Enregistrer").clicked() {
                done = true;
            }
        });
        if widgets::ghost(ui, "", "Retour").clicked() {
            cancel = true;
        }
    });
    if done {
        let d = s.draft.take().unwrap();
        if !d.key.trim().is_empty() {
            if let Err(e) = ai::set_key(&d.p.id, &d.key) {
                s.message = Some((false, e));
                s.draft = Some(d);
                return false;
            }
        }
        let mut settings = ai::settings();
        settings.providers.retain(|p| p.id != d.p.id);
        settings.providers.push(d.p.clone());
        if d.is_new || settings.active.is_none() {
            settings.active = Some(d.p.id.clone());
        }
        ai::save(settings);
        s.message = Some((true, format!("{} est prête.", d.p.name)));
    } else if cancel {
        s.draft = None;
        s.message = None;
    }
    let _ = Id::NULL;
    close
}

/// Un modèle raisonnable par défaut dans la liste renvoyée.
fn pick_default(p: &Provider, models: &[String]) -> String {
    let prefs: &[&str] = match p.kind {
        Kind::Anthropic => &["claude-sonnet", "claude-opus", "claude"],
        Kind::OpenAi => &["gpt-5-mini", "gpt-5", "gpt-4.1-mini", "gpt-4o-mini", "gpt"],
        Kind::Mistral => &[
            "mistral-small-latest",
            "mistral-medium-latest",
            "mistral-large-latest",
        ],
        Kind::Gemini => &["gemini-2.5-flash", "gemini-flash", "gemini"],
        _ => &[],
    };
    for pref in prefs {
        // Le plus récent d'abord : les identifiants triés finissent par les versions hautes.
        if let Some(m) = models
            .iter()
            .rev()
            .find(|m| m.contains(pref) && !m.contains("preview"))
        {
            return m.clone();
        }
    }
    models.first().cloned().unwrap_or_default()
}

/// Logo du fournisseur (icônes Simple Icons, domaine public) et sa couleur.
fn logo_svg(k: Kind) -> Option<(&'static str, u32)> {
    Some(match k {
        Kind::ClaudeCode | Kind::Anthropic => {
            (include_str!("../../assets/ai/claude.svg"), 0xD97757)
        }
        Kind::Codex | Kind::OpenAi => (include_str!("../../assets/ai/openai.svg"), 0x1A1512),
        Kind::GeminiCli | Kind::Gemini => {
            (include_str!("../../assets/ai/googlegemini.svg"), 0x4E7CF0)
        }
        Kind::Mistral => (include_str!("../../assets/ai/mistralai.svg"), 0xFA520F),
        Kind::OpenRouter => (include_str!("../../assets/ai/openrouter.svg"), 0x6566F1),
        Kind::Ollama => (include_str!("../../assets/ai/ollama.svg"), 0x1A1512),
        Kind::LmStudio => (include_str!("../../assets/ai/lmstudio.svg"), 0x4F46E5),
        Kind::Custom => return None,
    })
}

fn brand(k: Kind) -> egui::Color32 {
    let c = logo_svg(k).map(|(_, c)| c).unwrap_or(0x635E5A);
    egui::Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// Texture du logo, rendue une fois puis gardée en mémoire.
fn logo_tex(ctx: &egui::Context, k: Kind) -> Option<egui::TextureHandle> {
    let id = Id::new(("ai-logo", k.label()));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let (svg, color) = logo_svg(k)?;
    let svg = svg.replacen("<svg ", &format!("<svg fill=\"#{color:06X}\" "), 1);
    let img = crate::art::rasterize(&svg, 96)?;
    let tex = ctx.load_texture(
        format!("ai-logo-{}", k.label()),
        img,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}

/// Pastille carrée arrondie avec le logo au centre.
fn paint_logo(pa: &egui::Painter, r: egui::Rect, k: Kind, tex: Option<&egui::TextureHandle>) {
    pa.rect_filled(
        r,
        egui::CornerRadius::same((r.width() * 0.28) as u8),
        brand(k).gamma_multiply(0.12),
    );
    let icon = egui::Rect::from_center_size(r.center(), r.size() * 0.62);
    match tex {
        Some(t) => {
            pa.image(
                t.id(),
                icon,
                egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        None => {
            pa.text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                ph::PLUGS_CONNECTED,
                egui::FontId::proportional(r.width() * 0.55),
                brand(k),
            );
        }
    }
}

fn logo(ui: &mut Ui, k: Kind, size: f32) {
    let tex = logo_tex(ui.ctx(), k);
    let (r, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    paint_logo(ui.painter(), r, k, tex.as_ref());
}
