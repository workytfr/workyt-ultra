//! Carte « Nouvelle version » en bas à droite, et suivi de la mise à jour en arrière-plan.

use super::widgets;
use crate::maj::{self, Installation, Nouvelle};
use crate::net::Job;
use crate::theme;
use egui::{vec2, Align2, RichText};
use egui_phosphor::regular as ph;
use std::path::PathBuf;

#[derive(Default)]
enum Etape {
    #[default]
    Rien,
    Recherche(Job<Option<Nouvelle>>),
    Telechargement(Nouvelle, Job<PathBuf>),
    /// Installeur vérifié, prêt à être lancé à la fermeture.
    Prete(Nouvelle, PathBuf),
    /// Version portable : seulement un lien vers la page.
    Disponible(Nouvelle),
}

#[derive(Default)]
pub struct Maj {
    etape: Etape,
    installation: Option<Installation>,
    masquee: bool,
    /// Relancer l'application après l'installation.
    pub relancer: bool,
}

pub enum Choix {
    /// Fermer l'application pour installer, puis la relancer.
    InstallerMaintenant,
}

impl Maj {
    /// Lance la recherche, sauf pour la version du Store et en mode démo.
    pub fn demarrer(&mut self, ctx: &egui::Context) {
        if std::env::var_os("WORKYT_ULTRA_DEMO").is_some()
            || std::env::var_os("WORKYT_ULTRA_SANS_MAJ").is_some()
        {
            return;
        }
        let inst = maj::installation();
        self.installation = Some(inst);
        if inst == Installation::Store {
            return;
        }
        self.etape = Etape::Recherche(Job::spawn(ctx, maj::chercher));
    }

    /// L'installeur prêt à lancer, s'il y en a un.
    pub fn prete(&self) -> Option<&PathBuf> {
        match &self.etape {
            Etape::Prete(_, p) => Some(p),
            _ => None,
        }
    }

    fn avancer(&mut self, ctx: &egui::Context) {
        match std::mem::take(&mut self.etape) {
            Etape::Recherche(job) => match job.take() {
                None => self.etape = Etape::Recherche(job),
                Some(Ok(Some(n))) => {
                    if self.installation == Some(Installation::Installeur) && n.setup.is_some() {
                        let n2 = n.clone();
                        self.etape = Etape::Telechargement(
                            n,
                            Job::spawn(ctx, move || maj::telecharger(&n2)),
                        );
                    } else {
                        self.etape = Etape::Disponible(n);
                    }
                }
                // Pas de réseau ou déjà à jour : on n'embête personne.
                Some(_) => {}
            },
            Etape::Telechargement(n, job) => match job.take() {
                None => self.etape = Etape::Telechargement(n, job),
                Some(Ok(p)) => self.etape = Etape::Prete(n, p),
                Some(Err(_)) => self.etape = Etape::Disponible(n),
            },
            autre => self.etape = autre,
        }
    }

    pub fn ui(&mut self, ctx: &egui::Context) -> Option<Choix> {
        self.avancer(ctx);
        if self.masquee {
            return None;
        }
        let (n, prete) = match &self.etape {
            Etape::Prete(n, _) => (n.clone(), true),
            Etape::Disponible(n) => (n.clone(), false),
            _ => return None,
        };
        let mut choix = None;
        egui::Area::new(egui::Id::new("maj-carte"))
            .order(egui::Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-20.0, -20.0))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(theme::PAPER)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
                    .corner_radius(theme::R_LG)
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_max_width(320.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(ph::ARROW_CIRCLE_UP)
                                    .size(22.0)
                                    .color(theme::ORANGE),
                            );
                            ui.label(
                                RichText::new(format!("Workyt Ultra {}", n.version))
                                    .font(theme::display_bold(17.0))
                                    .color(theme::INK),
                            );
                        });
                        ui.add_space(4.0);
                        let texte = if prete {
                            "La nouvelle version est téléchargée. Elle s'installera toute seule quand tu fermeras Workyt Ultra."
                        } else {
                            "Une nouvelle version est disponible."
                        };
                        ui.label(
                            RichText::new(texte)
                                .font(theme::body(13.0))
                                .color(theme::INK2),
                        );
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if prete {
                                if widgets::primary(ui, ph::ARROW_CLOCKWISE, "Installer et redémarrer")
                                    .clicked()
                                {
                                    choix = Some(Choix::InstallerMaintenant);
                                }
                            } else if widgets::primary(ui, ph::DOWNLOAD_SIMPLE, "Télécharger")
                                .clicked()
                            {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(&n.page));
                            }
                            if widgets::ghost(ui, ph::X, "Plus tard").clicked() {
                                self.masquee = true;
                            }
                        });
                        if prete {
                            ui.add_space(2.0);
                            if ui
                                .link(
                                    RichText::new("Voir les nouveautés")
                                        .font(theme::body(12.0))
                                        .color(theme::ORANGE_DARK),
                                )
                                .clicked()
                            {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(&n.page));
                            }
                        }
                    });
            });
        choix
    }

    /// À la fermeture : lance l'installeur prêt, s'il y en a un.
    pub fn a_la_fermeture(&self) {
        if let Some(p) = self.prete() {
            let _ = maj::installer(p, self.relancer);
        }
    }
}
