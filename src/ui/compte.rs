//! Le compte Workyt dans l'application : encart en bas de la colonne de gauche (pastille,
//! nom, rôle et points) et fenêtre de connexion.

use super::members::Members;
use super::widgets;
use crate::compte::{self as c, Erreur, Profil};
use crate::net::Job;
use crate::theme;
use egui::{vec2, Align2, Color32, Id, Key, RichText, Sense, Stroke, Ui};
use egui_phosphor::regular as ph;

type Reponse<T> = Result<T, Erreur>;

#[derive(Default)]
pub struct Compte {
    pub profil: Option<Profil>,
    /// Le site n'a pas pu confirmer la session (réseau) : on affiche le profil gardé.
    hors_ligne: bool,
    demarre: bool,
    verif: Option<Job<Reponse<Profil>>>,
    login: Option<Job<Reponse<(String, Profil)>>>,
    reset: Option<Job<Reponse<String>>>,
    pub fenetre: bool,
    email: String,
    mdp: String,
    erreur: Option<String>,
    info: Option<String>,
    focus: bool,
    /// Message pour l'application (session expirée, connecté…), affiché en toast.
    pub annonce: Option<String>,
}

impl Compte {
    /// Au premier affichage : profil gardé, puis vérification du jeton en arrière-plan.
    fn demarrer(&mut self, ctx: &egui::Context) {
        if self.demarre {
            return;
        }
        self.demarre = true;
        match c::jeton() {
            Some(j) => {
                self.profil = c::profil_garde();
                self.verif = Some(Job::spawn(ctx, move || Ok(c::moi(&j))));
            }
            None => {
                if c::profil_garde().is_some() {
                    c::oublier();
                }
            }
        }
    }

    fn poll(&mut self) {
        if let Some(r) = self.verif.as_ref().and_then(|j| j.take()) {
            self.verif = None;
            match r {
                Ok(Ok(p)) => {
                    c::garder_profil(&p);
                    self.profil = Some(p);
                    self.hors_ligne = false;
                }
                Ok(Err(Erreur::Refus(_))) => {
                    c::oublier();
                    if self.profil.take().is_some() {
                        self.annonce = Some("Ta session Workyt a expiré : reconnecte-toi.".into());
                    }
                }
                _ => self.hors_ligne = true,
            }
        }
        if let Some(r) = self.login.as_ref().and_then(|j| j.take()) {
            self.login = None;
            match r {
                Ok(Ok((jeton, p))) => match c::garder(&jeton, &p) {
                    Ok(()) => {
                        self.annonce =
                            Some(format!("Connecté à Workyt : bienvenue {} !", p.display()));
                        self.profil = Some(p);
                        self.hors_ligne = false;
                        self.fenetre = false;
                        self.mdp.clear();
                        self.erreur = None;
                    }
                    Err(e) => self.erreur = Some(e),
                },
                Ok(Err(e)) => self.erreur = Some(e.message().to_string()),
                Err(e) => self.erreur = Some(e),
            }
        }
        if let Some(r) = self.reset.as_ref().and_then(|j| j.take()) {
            self.reset = None;
            match r {
                Ok(Ok(m)) => {
                    self.info = Some(m);
                    self.erreur = None;
                }
                Ok(Err(e)) => self.erreur = Some(e.message().to_string()),
                Err(e) => self.erreur = Some(e),
            }
        }
    }

    /// Captures : fenêtre de connexion ouverte, ou profil fictif (rien n'est enregistré).
    pub fn demo(&mut self, nom: &str) {
        self.demarre = true;
        if nom.is_empty() {
            self.ouvrir();
            self.email = "eleve@exemple.fr".into();
            self.erreur = Some("Identifiants incorrects.".into());
        } else {
            self.profil = Some(Profil {
                name: nom.replace('_', " "),
                username: "camille".into(),
                role: "Helpeur".into(),
                points: 1240,
                ..Default::default()
            });
        }
    }

    pub fn ouvrir(&mut self) {
        self.fenetre = true;
        self.focus = true;
        self.erreur = None;
        self.info = None;
    }

    fn deconnecter(&mut self) {
        c::oublier();
        self.profil = None;
        self.hors_ligne = false;
        self.annonce = Some("Déconnecté de Workyt.".into());
    }

    fn envoyer(&mut self, ctx: &egui::Context) {
        if self.login.is_some() {
            return;
        }
        let (email, mdp) = (self.email.trim().to_string(), self.mdp.clone());
        if !email.contains('@') {
            self.erreur = Some("Écris l'adresse e-mail de ton compte Workyt.".into());
            return;
        }
        if mdp.is_empty() {
            self.erreur = Some("Écris ton mot de passe.".into());
            return;
        }
        self.erreur = None;
        self.info = None;
        self.login = Some(Job::spawn(ctx, move || Ok(c::connexion(&email, &mdp))));
    }

    fn oublie(&mut self, ctx: &egui::Context) {
        let email = self.email.trim().to_string();
        if !email.contains('@') {
            self.erreur = Some(
                "Écris d'abord ton adresse e-mail, puis clique sur « Mot de passe oublié ».".into(),
            );
            return;
        }
        self.erreur = None;
        self.reset = Some(Job::spawn(ctx, move || Ok(c::reinitialiser(&email))));
    }
}

/// Encart du compte, en bas de la colonne de gauche.
pub(super) fn encart(ui: &mut Ui, compte: &mut Compte, members: &mut Members) {
    let ctx = ui.ctx().clone();
    compte.demarrer(&ctx);
    compte.poll();
    let Some(p) = compte.profil.clone() else {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
        let fill = if resp.hovered() {
            theme::ORANGE_SOFT
        } else {
            theme::ORANGE_WASH
        };
        let painter = ui.painter();
        painter.rect_filled(rect, theme::R_SM, fill);
        painter.text(
            rect.left_center() + vec2(12.0, 0.0),
            Align2::LEFT_CENTER,
            ph::USER_CIRCLE,
            egui::FontId::proportional(20.0),
            theme::ORANGE_DARK,
        );
        painter.text(
            rect.left_center() + vec2(40.0, 0.0),
            Align2::LEFT_CENTER,
            "Se connecter à Workyt",
            theme::semibold(13.0),
            theme::INK,
        );
        if resp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp
            .on_hover_text("Avec le même compte que sur workyt.fr et l'app mobile")
            .clicked()
        {
            compte.ouvrir();
        }
        fenetre(&ctx, compte);
        return;
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
    let painter = ui.painter();
    if resp.hovered() || egui::Popup::is_id_open(&ctx, Id::new("compte-menu")) {
        painter.rect_filled(rect, theme::R_SM, theme::HOVER);
    }
    // Pastille : la photo du profil si elle est là, sinon les initiales.
    let center = rect.left_center() + vec2(26.0, 0.0);
    let r = 16.0;
    if crate::workyt::members::valid_id(&p.id) || p.image.is_some() {
        let user = crate::workyt::members::Member {
            id: p.id.clone(),
            name: p.display().into(),
            image: p.image.clone().unwrap_or_default(),
        };
        members.avatar(painter, center, r, &user);
    } else {
        painter.circle_filled(center, r, theme::ORANGE);
        painter.text(
            center,
            Align2::CENTER_CENTER,
            p.initials(),
            theme::bold(12.5),
            Color32::WHITE,
        );
    }
    if compte.hors_ligne {
        painter.circle(
            center + vec2(r * 0.72, r * 0.72),
            5.0,
            theme::MUTED,
            Stroke::new(2.0, theme::SURFACE),
        );
    }
    let x = rect.left() + 52.0;
    let w = rect.right() - x - 8.0;
    let name = painter.layout(
        p.display().to_string(),
        theme::semibold(13.0),
        theme::INK,
        w,
    );
    painter.galley(
        egui::pos2(x, rect.center().y - 17.0),
        name.clone(),
        theme::INK,
    );
    let sub = if compte.hors_ligne {
        "Hors ligne".to_string()
    } else {
        let pts = if p.points == 1 {
            "1 point".to_string()
        } else {
            format!("{} points", p.points)
        };
        if p.role.is_empty() {
            pts
        } else {
            format!("{} · {pts}", p.role)
        }
    };
    painter.text(
        egui::pos2(x, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        sub,
        theme::body(11.5),
        theme::MUTED,
    );
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hover = if compte.hors_ligne {
        "Le site Workyt n'a pas pu être joint : tu restes connecté."
    } else {
        "Ton compte Workyt"
    };
    let resp = resp.on_hover_text(hover);
    egui::Popup::menu(&resp)
        .id(Id::new("compte-menu"))
        .show(|ui| {
            ui.set_min_width(220.0);
            if !p.username.is_empty() {
                ui.label(RichText::new(format!("@{}", p.username)).color(theme::INK2));
            }
            if !p.email.is_empty() {
                ui.label(RichText::new(&p.email).size(11.5).color(theme::MUTED));
            }
            ui.separator();
            if ui
                .button(format!("{}  Se déconnecter", ph::SIGN_OUT))
                .clicked()
            {
                compte.deconnecter();
            }
        });
}

fn fenetre(ctx: &egui::Context, compte: &mut Compte) {
    if !compte.fenetre {
        return;
    }
    let modal = egui::Modal::new(Id::new("compte-connexion")).frame(
        egui::Frame::popup(&ctx.global_style())
            .corner_radius(theme::R_LG)
            .inner_margin(egui::Margin::same(24)),
    );
    let busy = compte.login.is_some() || compte.reset.is_some();
    let mut fermer = false;
    let resp = modal.show(ctx, |ui| {
        ui.set_width(360.0);
        ui.label(RichText::new("Se connecter à Workyt").font(theme::display_bold(22.0)).color(theme::INK));
        ui.add_space(2.0);
        ui.label(RichText::new("Avec le même compte que sur workyt.fr et l'app mobile.").color(theme::INK2));
        ui.add_space(16.0);
        ui.label(RichText::new("Adresse e-mail").font(theme::semibold(12.0)).color(theme::INK2));
        let email = ui.add(egui::TextEdit::singleline(&mut compte.email).desired_width(f32::INFINITY).hint_text("prenom@exemple.fr").margin(egui::Margin::symmetric(10, 8)));
        if compte.focus {
            email.request_focus();
            compte.focus = false;
        }
        ui.add_space(8.0);
        ui.label(RichText::new("Mot de passe").font(theme::semibold(12.0)).color(theme::INK2));
        let mdp = ui.add(egui::TextEdit::singleline(&mut compte.mdp).password(true).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(10, 8)));
        let entree = (mdp.lost_focus() || email.lost_focus()) && ui.input(|i| i.key_pressed(Key::Enter));
        ui.add_space(4.0);
        if ui.add_enabled(!busy, egui::Link::new(RichText::new("Mot de passe oublié ?").size(12.0).color(theme::ORANGE_DARK))).clicked() {
            compte.oublie(ui.ctx());
        }
        if let Some(e) = &compte.erreur {
            ui.add_space(8.0);
            ui.label(RichText::new(format!("{}  {e}", ph::WARNING_CIRCLE)).color(theme::SPELL));
        }
        if let Some(m) = &compte.info {
            ui.add_space(8.0);
            ui.label(RichText::new(format!("{}  {m}", ph::ENVELOPE_SIMPLE)).color(theme::SUCCESS));
        }
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            let label = if compte.login.is_some() { "Connexion…" } else { "Se connecter" };
            let ok = ui.add_enabled_ui(!busy, |ui| widgets::primary(ui, ph::SIGN_IN, label)).inner.clicked();
            if (ok || (entree && !busy)) && !busy {
                compte.envoyer(ui.ctx());
            }
            if busy {
                ui.spinner();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::ghost(ui, "", "Annuler").clicked() {
                    fermer = true;
                }
            });
        });
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Pas encore de compte ?").size(12.0).color(theme::INK2));
            if ui.add(egui::Link::new(RichText::new("En créer un sur workyt.fr").size(12.0).color(theme::ORANGE_DARK))).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(crate::workyt::SITE));
            }
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!("{}  Ton mot de passe n'est pas enregistré : seul un jeton de session est gardé, dans le trousseau sécurisé du système.", ph::LOCK_SIMPLE))
                .size(11.0)
                .color(theme::MUTED),
        );
    });
    if fermer || (resp.should_close() && !busy) {
        compte.fenetre = false;
        compte.mdp.clear();
    }
}
