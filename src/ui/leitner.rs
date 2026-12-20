//! Fenêtre de révision espacée (boîtes de Leitner).
//!
//! La logique (cartes, planification, fichier de progression) est dans `crate::leitner` ;
//! ici : la séance du jour (file des cartes, carte courante, bilan) et son affichage.
//!
//! Déroulé d'une séance : le recto s'affiche en grand, « Voir la réponse » (Espace ou
//! Entrée) révèle le verso, puis l'élève se note avec Raté / Difficile / Bien / Facile
//! (touches 1 à 4). La progression est enregistrée après chaque réponse. Une carte ratée
//! revient en fin de séance (au plus `RATTRAPAGES_MAX` fois) ; ces rattrapages servent à
//! fixer la réponse et ne touchent pas à la planification : la carte reste en boîte 1,
//! à revoir demain.

#![allow(dead_code)]

use crate::leitner::{self as lt, Carte, Note, Paquet, Revision, Stats};
use crate::theme;
use crate::ui::widgets;
use egui::{
    vec2, Align2, Color32, CornerRadius, Key, Modifiers, Rect, Response, RichText, Sense, Shape,
    Stroke, StrokeKind, Ui,
};
use egui_phosphor::regular as ph;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use time::Date;

/// Nombre de fois qu'une carte ratée revient pendant la même séance.
pub const RATTRAPAGES_MAX: u8 = 2;

/// Un passage d'une carte dans la file de la séance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tour {
    /// Indice dans `Etat::cartes`.
    pub carte: usize,
    /// 0 pour le premier passage, puis 1, 2… pour les rattrapages après un échec.
    pub rattrapage: u8,
}

/// Bilan de la séance en cours.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bilan {
    /// Cartes prévues au début de la séance.
    pub cartes: usize,
    /// Cartes sorties de la file pour de bon (sues, ou rattrapages épuisés).
    pub terminees: usize,
    /// Premières réponses, par note (Raté, Difficile, Bien, Facile).
    pub par_note: [u32; 4],
    /// Passages de rattrapage joués.
    pub rattrapages: u32,
}

impl Bilan {
    pub fn repondues(&self) -> u32 {
        self.par_note.iter().sum()
    }
    /// Cartes sues du premier coup (tout sauf Raté).
    pub fn reussies(&self) -> u32 {
        self.par_note[1..].iter().sum()
    }
    /// Avancement de 0 à 1 (1 quand il n'y avait rien à revoir).
    pub fn avancement(&self) -> f32 {
        if self.cartes == 0 {
            1.0
        } else {
            (self.terminees as f32 / self.cartes as f32).clamp(0.0, 1.0)
        }
    }
}

/// Ce que montre la fenêtre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ecran {
    /// La fiche ne contient aucune carte : on explique comment en créer.
    AucuneCarte,
    /// Une carte est à l'écran.
    Question,
    /// Plus rien dans la file : bilan (ou « rien à revoir aujourd'hui »).
    Fin,
}

pub struct Etat {
    pub ouvert: bool,
    /// Toutes les cartes de la fiche.
    pub cartes: Vec<Carte>,
    /// Passages à venir (la carte courante n'y est plus).
    pub file: VecDeque<Tour>,
    pub courante: Option<Tour>,
    /// Verso affiché ?
    pub revele: bool,
    pub bilan: Bilan,
    /// Vue récapitulative des 5 boîtes plutôt que la séance.
    pub vue_boites: bool,
    /// Progression de toutes les fiches (fichier `revision-espacee.json`).
    pub revision: Revision,
    /// Clé du paquet de cette fiche dans `revision`.
    pub cle: String,
    pub titre: String,
    /// Où enregistrer la progression ; `None` : pas d'enregistrement (tests).
    pub fichier: Option<PathBuf>,
    /// Jour de la séance.
    pub jour: Date,
    /// Dernière erreur d'enregistrement, affichée discrètement.
    pub erreur: Option<String>,
}

impl Default for Etat {
    fn default() -> Self {
        Self {
            ouvert: false,
            cartes: Vec::new(),
            file: VecDeque::new(),
            courante: None,
            revele: false,
            bilan: Bilan::default(),
            vue_boites: false,
            revision: Revision::default(),
            cle: String::new(),
            titre: String::new(),
            fichier: None,
            jour: Date::MIN,
            erreur: None,
        }
    }
}

impl Etat {
    pub fn paquet(&self) -> Option<&Paquet> {
        self.revision.paquets.get(&self.cle)
    }

    pub fn ecran(&self) -> Ecran {
        if self.cartes.is_empty() {
            Ecran::AucuneCarte
        } else if self.courante.is_some() {
            Ecran::Question
        } else {
            Ecran::Fin
        }
    }

    pub fn carte_courante(&self) -> Option<&Carte> {
        self.courante.and_then(|t| self.cartes.get(t.carte))
    }

    pub fn stats(&self) -> Stats {
        self.paquet()
            .map(|p| p.stats(&self.cartes, self.jour))
            .unwrap_or_else(|| Stats {
                nouvelles: self.cartes.len(),
                ..Stats::default()
            })
    }

    /// Délai affiché sur le bouton d'une note (un rattrapage laisse la carte à demain).
    pub fn delai(&self, note: Note) -> u32 {
        match (self.courante, self.carte_courante()) {
            (Some(t), Some(c)) if t.rattrapage == 0 => self
                .paquet()
                .map_or_else(|| lt::apres(0, note).1, |p| p.intervalle(&c.id, note)),
            _ => 1,
        }
    }

    /// Prochain jour où il y aura quelque chose à revoir dans cette fiche.
    pub fn prochaine_revision(&self) -> Option<Date> {
        if self.cartes.is_empty() {
            return None;
        }
        let s = self.stats();
        if s.dues > 0 {
            return Some(self.jour);
        }
        let demain = self.jour.next_day();
        // Nouvelles cartes au-delà du quota du jour : elles arrivent demain.
        let nouvelles = if s.nouvelles > 0 { demain } else { None };
        match (s.prochaine, nouvelles) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Affiche le verso de la carte courante.
    pub fn reveler(&mut self) {
        if self.courante.is_some() {
            self.revele = true;
        }
    }

    /// Note la carte courante (verso révélé), enregistre et passe à la suivante.
    /// Sans carte ou sans verso révélé : rien.
    pub fn repondre(&mut self, note: Note) {
        let Some(tour) = self.courante else { return };
        if !self.revele {
            return;
        }
        if tour.rattrapage == 0 {
            self.bilan.par_note[note as usize] += 1;
            let id = self.cartes[tour.carte].id.clone();
            let (cle, titre) = (self.cle.clone(), self.titre.clone());
            let jour = self.jour;
            self.revision
                .preparer(&cle, &titre, &self.cartes)
                .repondre(&id, note, jour);
            self.enregistrer();
        } else {
            self.bilan.rattrapages += 1;
        }
        if note == Note::Rate && tour.rattrapage < RATTRAPAGES_MAX {
            self.file.push_back(Tour {
                carte: tour.carte,
                rattrapage: tour.rattrapage + 1,
            });
        } else {
            self.bilan.terminees += 1;
        }
        self.suivante();
    }

    fn suivante(&mut self) {
        self.courante = self.file.pop_front();
        self.revele = false;
    }

    fn enregistrer(&mut self) {
        if let Some(f) = &self.fichier {
            self.erreur = self
                .revision
                .enregistrer_vers(f)
                .err()
                .map(|e| format!("Progression non enregistrée : {e}"));
        }
    }

    /// Prépare la séance : cartes du document, paquet de la fiche, file du jour.
    pub fn preparer(
        &mut self,
        doc: &crate::model::Document,
        cle: String,
        revision: Revision,
        fichier: Option<PathBuf>,
        jour: Date,
    ) {
        let cartes = lt::extraire_cartes(doc);
        let mut revision = revision;
        let quota = revision.nouvelles_par_jour;
        let file: VecDeque<Tour> = if cartes.is_empty() {
            VecDeque::new()
        } else {
            revision
                .preparer(&cle, &doc.title, &cartes)
                .a_reviser(&cartes, jour, quota)
                .into_iter()
                .map(|carte| Tour {
                    carte,
                    rattrapage: 0,
                })
                .collect()
        };
        *self = Etat {
            ouvert: true,
            bilan: Bilan {
                cartes: file.len(),
                ..Bilan::default()
            },
            cartes,
            file,
            revision,
            cle,
            titre: doc.title.clone(),
            fichier,
            jour,
            ..Etat::default()
        };
        self.suivante();
    }
}

/// Ouvre la séance du jour pour ce document (paquet rangé sous le titre de la fiche).
pub fn ouvrir(etat: &mut Etat, doc: &crate::model::Document) {
    ouvrir_fichier(etat, doc, None);
}

/// Comme `ouvrir`, avec le chemin du `.wkt` s'il est connu (`Editor::path`) : la progression
/// suit alors le fichier plutôt que son titre.
pub fn ouvrir_fichier(etat: &mut Etat, doc: &crate::model::Document, chemin: Option<&Path>) {
    let cle = lt::cle_document(doc, chemin);
    etat.preparer(
        doc,
        cle,
        Revision::charger(),
        Some(lt::chemin_fichier()),
        lt::aujourdhui(),
    );
}

// ---------- Affichage ----------

const JOURS: [&str; 7] = [
    "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
];
const MOIS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// « aujourd'hui », « demain (lundi 21 décembre) », « jeudi 8 janvier 2027 ».
pub fn date_longue(d: Date, jour: Date) -> String {
    let longue = {
        let base = format!(
            "{} {} {}",
            JOURS[d.weekday().number_days_from_monday() as usize],
            d.day(),
            MOIS[d.month() as usize - 1]
        );
        if d.year() == jour.year() {
            base
        } else {
            format!("{base} {}", d.year())
        }
    };
    if d <= jour {
        "aujourd'hui".into()
    } else if Some(d) == jour.next_day() {
        format!("demain ({longue})")
    } else {
        longue
    }
}

fn couleur(note: Note) -> Color32 {
    match note {
        Note::Rate => theme::SPELL,
        Note::Difficile => theme::HONEY,
        Note::Bien => theme::APPLE,
        Note::Facile => theme::SKY,
    }
}

fn icone(note: Note) -> &'static str {
    match note {
        Note::Rate => ph::X_CIRCLE,
        Note::Difficile => ph::SMILEY_MEH,
        Note::Bien => ph::CHECK_CIRCLE,
        Note::Facile => ph::LIGHTNING,
    }
}

const TOUCHES: [Key; 4] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4];

/// Raccourcis de la séance, lus (et consommés) avant l'affichage.
fn clavier(ctx: &egui::Context, etat: &mut Etat) {
    if etat.vue_boites || etat.ecran() != Ecran::Question {
        return;
    }
    if !etat.revele {
        let voir = ctx.input_mut(|i| {
            i.consume_key(Modifiers::NONE, Key::Space) || i.consume_key(Modifiers::NONE, Key::Enter)
        });
        if voir {
            etat.reveler();
        }
        return;
    }
    let note = ctx.input_mut(|i| {
        let mut n = None;
        for (k, key) in TOUCHES.iter().enumerate() {
            if i.consume_key(Modifiers::NONE, *key) {
                n = Some(k);
            }
        }
        // Repli : chiffres tapés (pavé numérique, dispositions exotiques).
        if n.is_none() {
            n = i.events.iter().find_map(|e| match e {
                egui::Event::Text(t) => ["1", "2", "3", "4"].iter().position(|c| c == t),
                _ => None,
            });
        }
        n
    });
    if let Some(k) = note {
        etat.repondre(Note::TOUTES[k]);
    }
}

/// À appeler à chaque image : ne fait rien tant que la fenêtre est fermée.
pub fn fenetre(ctx: &egui::Context, etat: &mut Etat) {
    if !etat.ouvert {
        return;
    }
    clavier(ctx, etat);
    let ecran = ctx.content_rect().size();
    let w = (ecran.x - 80.0).clamp(320.0, 640.0);
    let mut fermer = false;
    let modal = egui::Modal::new(egui::Id::unique("revision-espacee")).frame(
        egui::Frame::popup(&ctx.global_style())
            .corner_radius(theme::R_LG)
            .inner_margin(egui::Margin::same(22)),
    );
    let resp = modal.show(ctx, |ui| {
        ui.set_width(w);
        fermer |= entete(ui, etat);
        ui.add_space(12.0);
        if etat.vue_boites {
            vue_boites(ui, etat, w);
            ui.add_space(14.0);
            ui.vertical_centered(|ui| {
                let label = if etat.ecran() == Ecran::Question {
                    "Reprendre la séance"
                } else {
                    "Retour"
                };
                if widgets::secondary(ui, ph::ARROW_COUNTER_CLOCKWISE, label, None).clicked() {
                    etat.vue_boites = false;
                }
            });
        } else {
            match etat.ecran() {
                Ecran::AucuneCarte => fermer |= aucune_carte(ui, w),
                Ecran::Question => question(ui, etat, w),
                Ecran::Fin => fermer |= fin(ui, etat),
            }
        }
        if let Some(e) = &etat.erreur {
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!("{}  {e}", ph::WARNING))
                    .font(theme::body(11.5))
                    .color(theme::SPELL),
            );
        }
    });
    if fermer || resp.should_close() {
        etat.ouvert = false;
    }
}

/// Titre, choix Séance / Boîtes, bouton Fermer. Renvoie vrai pour fermer.
fn entete(ui: &mut Ui, etat: &mut Etat) -> bool {
    let mut fermer = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(ph::CARDS).size(22.0).color(theme::ORANGE));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(
                RichText::new("Révision espacée")
                    .font(theme::bold(19.0))
                    .color(theme::INK),
            );
            let titre = if etat.titre.trim().is_empty() {
                "Fiche sans titre"
            } else {
                etat.titre.trim()
            };
            ui.label(
                RichText::new(titre)
                    .font(theme::body(11.5))
                    .color(theme::MUTED),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            fermer = widgets::icon_btn(ui, ph::X, "Fermer (Échap)", false).clicked();
            if !etat.cartes.is_empty() {
                let options = [
                    (ph::CARDS, "Séance", "La séance du jour"),
                    (ph::STACK, "Boîtes", "Où en sont mes cartes"),
                ];
                if let Some(i) =
                    widgets::segmented(ui, "leitner-vue", &options, etat.vue_boites as usize)
                {
                    etat.vue_boites = i == 1;
                }
            }
        });
    });
    fermer
}

/// Surtitre en capitales espacées (style `widgets::section`, sans marges).
fn surtitre(ui: &mut Ui, texte: &str, couleur: Color32) {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &texte.to_uppercase(),
        0.0,
        egui::TextFormat {
            font_id: theme::bold(10.0),
            extra_letter_spacing: 0.9,
            color: couleur,
            ..Default::default()
        },
    );
    ui.label(job);
}

fn barre(ui: &mut Ui, etat: &Etat, w: f32) {
    let b = &etat.bilan;
    ui.horizontal(|ui| {
        let restantes = b.cartes.saturating_sub(b.terminees);
        let texte = match etat.courante {
            Some(t) if t.rattrapage > 0 => format!(
                "Rattrapage · encore {restantes} carte{}",
                if restantes > 1 { "s" } else { "" }
            ),
            _ => format!("Carte {} sur {}", (b.terminees + 1).min(b.cartes), b.cartes),
        };
        ui.label(
            RichText::new(texte)
                .font(theme::semibold(11.5))
                .color(theme::INK2),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{} %", (b.avancement() * 100.0).round()))
                    .font(theme::semibold(11.5))
                    .color(theme::MUTED),
            );
        });
    });
    let (rect, _) = ui.allocate_exact_size(vec2(w, 6.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(3), theme::PAPER2);
    let plein = Rect::from_min_size(rect.min, vec2(rect.width() * b.avancement(), rect.height()));
    if plein.width() > 0.5 {
        p.rect_filled(plein, CornerRadius::same(3), theme::ORANGE);
    }
}

fn question(ui: &mut Ui, etat: &mut Etat, w: f32) {
    barre(ui, etat, w);
    ui.add_space(14.0);
    let Some(carte) = etat.carte_courante().cloned() else {
        return;
    };
    let rattrapage = etat.courante.is_some_and(|t| t.rattrapage > 0);
    let h = (ui.ctx().content_rect().height() - 360.0).clamp(160.0, 420.0);
    egui::Frame::new()
        .fill(theme::PAPER)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(theme::R_MD)
        .inner_margin(egui::Margin::same(22))
        .show(ui, |ui| {
            let iw = w - 44.0;
            ui.set_width(iw);
            ui.set_min_height(h.min(220.0));
            ui.horizontal(|ui| {
                let mut s = carte.source.label().to_string();
                if carte.page > 0 {
                    s.push_str(&format!(" · page {}", carte.page));
                }
                surtitre(ui, &s, theme::MUTED);
                if rattrapage {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        surtitre(ui, "Rattrapage", theme::ORANGE_DARK)
                    });
                }
            });
            egui::ScrollArea::vertical()
                .id_salt("leitner-carte")
                .max_height(h)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(iw);
                    ui.add_space(14.0);
                    ui.vertical_centered(|ui| {
                        let taille = if carte.recto.chars().count() > 140 {
                            18.0
                        } else {
                            24.0
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(&carte.recto)
                                    .font(theme::display_bold(taille))
                                    .color(theme::INK),
                            )
                            .wrap(),
                        );
                    });
                    if etat.revele {
                        ui.add_space(16.0);
                        let (r, _) = ui.allocate_exact_size(vec2(iw, 1.0), Sense::hover());
                        ui.painter().hline(
                            r.x_range().shrink(iw * 0.2),
                            r.center().y,
                            Stroke::new(1.0, theme::BORDER_STRONG),
                        );
                        ui.add_space(14.0);
                        ui.vertical_centered(|ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&carte.verso)
                                        .font(theme::body(17.0))
                                        .color(theme::INK),
                                )
                                .wrap(),
                            );
                        });
                    }
                    ui.add_space(10.0);
                });
        });
    ui.add_space(14.0);
    if !etat.revele {
        ui.vertical_centered(|ui| {
            if widgets::primary(ui, ph::EYE, "Voir la réponse").clicked() {
                etat.reveler();
            }
            ui.add_space(2.0);
            ui.label(
                RichText::new("Espace ou Entrée")
                    .font(theme::body(11.0))
                    .color(theme::MUTED),
            );
        });
        return;
    }
    let gap = 8.0;
    let bw = (w - gap * 3.0) / 4.0;
    let mut choix = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (k, note) in Note::TOUTES.into_iter().enumerate() {
            let tip = match note {
                Note::Rate => "Je ne savais pas : retour en boîte 1",
                Note::Difficile => "Trouvé avec peine : la carte reste dans sa boîte",
                Note::Bien => "Su : boîte suivante",
                Note::Facile => "Évident : saute une boîte",
            };
            if bouton_note(ui, note, &lt::dans(etat.delai(note)), k + 1, bw)
                .on_hover_text(tip)
                .clicked()
            {
                choix = Some(note);
            }
        }
    });
    if let Some(n) = choix {
        etat.repondre(n);
    }
}

fn bouton_note(ui: &mut Ui, note: Note, delai: &str, touche: usize, largeur: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(largeur, 62.0), Sense::click());
    let appui = resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
    let s = crate::motion::press(ui.ctx(), resp.id, appui);
    let c = couleur(note);
    let fond = widgets::lerp(theme::SURFACE, c, if resp.hovered() { 0.22 } else { 0.10 });
    let r = CornerRadius::same(theme::R_SM + 2);
    let p = ui.painter();
    let titre = p.layout_no_wrap(
        format!("{}  {}", icone(note), note.label()),
        theme::semibold(13.5),
        theme::INK,
    );
    let sous = p.layout_no_wrap(delai.to_string(), theme::body(11.5), theme::INK2);
    let cle = p.layout_no_wrap(touche.to_string(), theme::mono(10.0), theme::MUTED);
    let shapes = vec![
        Shape::rect_filled(rect, r, fond),
        Shape::rect_stroke(
            rect,
            r,
            Stroke::new(1.0, widgets::lerp(theme::BORDER, c, 0.6)),
            StrokeKind::Inside,
        ),
        Shape::galley(
            rect.center() - vec2(titre.size().x * 0.5, titre.size().y + 1.0),
            titre,
            theme::INK,
        ),
        Shape::galley(
            rect.center() + vec2(-sous.size().x * 0.5, 3.0),
            sous,
            theme::INK2,
        ),
        Shape::galley(
            rect.right_top() + vec2(-cle.size().x - 7.0, 5.0),
            cle,
            theme::MUTED,
        ),
    ];
    widgets::add_scaled(ui, rect.center(), s, shapes);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Écran de fin (ou « rien à revoir »). Renvoie vrai pour fermer.
fn fin(ui: &mut Ui, etat: &mut Etat) -> bool {
    let mut fermer = false;
    let b = etat.bilan.clone();
    let stats = etat.stats();
    ui.vertical_centered(|ui| {
        ui.add_space(10.0);
        if b.cartes == 0 {
            ui.label(
                RichText::new(ph::CALENDAR_CHECK)
                    .size(44.0)
                    .color(theme::SUCCESS),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("Rien à revoir aujourd'hui")
                    .font(theme::display_bold(24.0))
                    .color(theme::INK),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Toutes les cartes de cette fiche sont à jour. Bravo !")
                    .font(theme::body(13.0))
                    .color(theme::INK2),
            );
        } else {
            ui.label(RichText::new(ph::CONFETTI).size(44.0).color(theme::ORANGE));
            ui.add_space(6.0);
            ui.label(
                RichText::new("Séance terminée !")
                    .font(theme::display_bold(24.0))
                    .color(theme::INK),
            );
            ui.add_space(4.0);
            let n = b.repondues();
            let pct = if n > 0 {
                (b.reussies() as f32 / n as f32 * 100.0).round()
            } else {
                0.0
            };
            ui.label(
                RichText::new(format!(
                    "{n} carte{} revue{} · {pct} % sues du premier coup",
                    if n > 1 { "s" } else { "" },
                    if n > 1 { "s" } else { "" }
                ))
                .font(theme::body(13.0))
                .color(theme::INK2),
            );
            ui.add_space(12.0);
            // Une pastille par note.
            let pw = 92.0;
            let total = pw * 4.0 + 8.0 * 3.0;
            ui.allocate_ui_with_layout(
                vec2(total, 54.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (k, note) in Note::TOUTES.into_iter().enumerate() {
                        let (rect, _) = ui.allocate_exact_size(vec2(pw, 54.0), Sense::hover());
                        let p = ui.painter();
                        p.rect_filled(
                            rect,
                            CornerRadius::same(theme::R_SM + 2),
                            widgets::lerp(theme::SURFACE, couleur(note), 0.12),
                        );
                        p.text(
                            rect.center() - vec2(0.0, 8.0),
                            Align2::CENTER_CENTER,
                            b.par_note[k].to_string(),
                            theme::display_bold(20.0),
                            theme::INK,
                        );
                        p.text(
                            rect.center() + vec2(0.0, 13.0),
                            Align2::CENTER_CENTER,
                            note.label(),
                            theme::semibold(11.0),
                            theme::INK2,
                        );
                    }
                },
            );
            if b.rattrapages > 0 {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "Plus {} rattrapage{} des cartes ratées.",
                        b.rattrapages,
                        if b.rattrapages > 1 { "s" } else { "" }
                    ))
                    .font(theme::body(11.5))
                    .color(theme::MUTED),
                );
            }
        }
        ui.add_space(14.0);
        if let Some(d) = etat.prochaine_revision() {
            ui.label(
                RichText::new(format!(
                    "{}  Prochaine révision : {}",
                    ph::CALENDAR_BLANK,
                    date_longue(d, etat.jour)
                ))
                .font(theme::semibold(13.0))
                .color(theme::INK),
            );
        }
        if stats.serie > 0 {
            ui.add_space(2.0);
            ui.label(
                RichText::new(format!(
                    "{}  Série : {} jour{} de suite",
                    ph::FIRE,
                    stats.serie,
                    if stats.serie > 1 { "s" } else { "" }
                ))
                .font(theme::semibold(12.0))
                .color(theme::ORANGE_DARK),
            );
        }
        if stats.nouvelles > 0 {
            ui.add_space(2.0);
            ui.label(
                RichText::new(format!(
                    "{} nouvelle{} carte{} arrivera demain (au plus {} par jour).",
                    stats.nouvelles,
                    pl(stats.nouvelles),
                    pl(stats.nouvelles),
                    etat.revision.nouvelles_par_jour
                ))
                .font(theme::body(11.5))
                .color(theme::MUTED),
            );
        }
        ui.add_space(16.0);
        let bouton_w = 300.0;
        ui.allocate_ui_with_layout(
            vec2(bouton_w, widgets::H),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                if widgets::secondary(ui, ph::STACK, "Voir mes boîtes", None).clicked() {
                    etat.vue_boites = true;
                }
                if widgets::primary(ui, ph::CHECK, "Fermer").clicked() {
                    fermer = true;
                }
            },
        );
    });
    fermer
}

fn pl(n: usize) -> &'static str {
    if n > 1 {
        "s"
    } else {
        ""
    }
}

/// Récapitulatif des 5 boîtes.
fn vue_boites(ui: &mut Ui, etat: &Etat, w: f32) {
    let s = etat.stats();
    let max = s.par_boite.iter().copied().max().unwrap_or(0).max(1);
    let gap = 10.0;
    let bw = (w - gap * 4.0) / 5.0;
    let h = 150.0;
    ui.label(RichText::new("Une carte sue monte d'une boîte ; une carte ratée retourne dans la boîte 1. Plus la boîte est haute, plus on attend avant de la revoir.").font(theme::body(12.0)).color(theme::INK2));
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (k, &n) in s.par_boite.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(vec2(bw, h), Sense::hover());
            let p = ui.painter();
            let c = widgets::lerp(theme::ORANGE_SOFT, theme::ORANGE, k as f32 / 4.0);
            p.rect_filled(rect, CornerRadius::same(theme::R_SM + 2), theme::PAPER);
            p.rect_stroke(
                rect,
                CornerRadius::same(theme::R_SM + 2),
                Stroke::new(1.0, theme::BORDER),
                StrokeKind::Inside,
            );
            // Jauge proportionnelle au nombre de cartes.
            let zone = Rect::from_min_max(rect.min + vec2(10.0, 54.0), rect.max - vec2(10.0, 30.0));
            let hj = if n == 0 {
                0.0
            } else {
                (zone.height() * n as f32 / max as f32).max(4.0)
            };
            let jauge = Rect::from_min_max(egui::pos2(zone.left(), zone.bottom() - hj), zone.max);
            p.rect_filled(zone, CornerRadius::same(4), theme::PAPER2);
            if hj > 0.0 {
                p.rect_filled(jauge, CornerRadius::same(4), c);
            }
            p.text(
                rect.center_top() + vec2(0.0, 10.0),
                Align2::CENTER_TOP,
                format!("Boîte {}", k + 1),
                theme::semibold(11.5),
                theme::INK2,
            );
            p.text(
                rect.center_top() + vec2(0.0, 26.0),
                Align2::CENTER_TOP,
                n.to_string(),
                theme::display_bold(20.0),
                theme::INK,
            );
            let rythme = match lt::INTERVALLES[k] {
                1 => "chaque jour".to_string(),
                j => format!("tous les {j} j"),
            };
            p.text(
                rect.center_bottom() - vec2(0.0, 9.0),
                Align2::CENTER_BOTTOM,
                rythme,
                theme::body(10.5),
                theme::MUTED,
            );
            resp.on_hover_text(format!("{n} carte{} en boîte {}", pl(n), k + 1));
        }
    });
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        let mut info = |icone: &str, texte: String| {
            ui.label(
                RichText::new(format!("{icone}  {texte}"))
                    .font(theme::semibold(12.0))
                    .color(theme::INK2),
            );
            ui.add_space(10.0);
        };
        info(
            ph::SPARKLE,
            format!("{} nouvelle{}", s.nouvelles, pl(s.nouvelles)),
        );
        info(ph::CARDS, format!("{} à revoir aujourd'hui", s.dues));
        if let Some(t) = s.taux_reussite {
            info(
                ph::CHECK_CIRCLE,
                format!("{} % de réussite", (t * 100.0).round()),
            );
        }
        info(
            ph::FIRE,
            format!(
                "série de {} jour{}",
                s.serie,
                if s.serie > 1 { "s" } else { "" }
            ),
        );
        if let Some(d) = etat.prochaine_revision() {
            info(
                ph::CALENDAR_BLANK,
                format!("prochaine : {}", date_longue(d, etat.jour)),
            );
        }
    });
}

/// Aucune carte dans la fiche : comment en fabriquer. Renvoie vrai pour fermer.
fn aucune_carte(ui: &mut Ui, w: f32) -> bool {
    let mut fermer = false;
    ui.vertical_centered(|ui| {
        ui.add_space(6.0);
        ui.label(RichText::new(ph::TRAY).size(40.0).color(theme::MUTED));
        ui.add_space(4.0);
        ui.label(RichText::new("Aucune carte dans cette fiche").font(theme::display_bold(22.0)).color(theme::INK));
        ui.add_space(2.0);
        ui.label(RichText::new("Workyt fabrique les cartes tout seul à partir de ta fiche. Trois façons d'en créer :").font(theme::body(12.5)).color(theme::INK2));
    });
    ui.add_space(12.0);
    let conseils: [(&str, &str, &str, &str); 3] = [
        (ph::QUESTION, "Encadrés Question / Réponse", "Pose un encadré « Question », puis juste en dessous un encadré « Réponse » (ou « Solution »).", "Question : Que vaut 1/2 + 1/4 ?   →   Réponse : 3/4"),
        (ph::LIST_DASHES, "Lignes « terme | définition »", "Dans un bloc de texte, écris une carte par ligne, le recto et le verso séparés par une barre verticale.", "photosynthèse | fabrication de matière par la plante grâce à la lumière"),
        (ph::HIGHLIGHTER, "Passages surlignés en mode trous", "Surligne les mots à retenir, puis active le mode trous du bloc : chaque passage surligné devient une carte.", "La [ … ] compare à l'aide d'un outil (comme, tel…)."),
    ];
    for (icone, titre, texte, exemple) in conseils {
        egui::Frame::new()
            .fill(theme::PAPER)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(theme::R_MD)
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(w - 28.0);
                ui.horizontal_top(|ui| {
                    ui.label(RichText::new(icone).size(22.0).color(theme::ORANGE));
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(titre)
                                .font(theme::bold(13.5))
                                .color(theme::INK),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(texte)
                                    .font(theme::body(12.0))
                                    .color(theme::INK2),
                            )
                            .wrap(),
                        );
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(exemple)
                                    .font(theme::mono(11.5))
                                    .color(theme::ORANGE_DARK),
                            )
                            .wrap(),
                        );
                    });
                });
            });
        ui.add_space(8.0);
    }
    ui.label(RichText::new("Astuce : un élément caché en révision devient aussi une carte, avec pour question le texte posé juste au-dessus.").font(theme::body(11.5)).color(theme::MUTED));
    ui.add_space(12.0);
    ui.vertical_centered(|ui| {
        if widgets::primary(ui, ph::CHECK, "Compris").clicked() {
            fermer = true;
        }
    });
    fermer
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Document, Element, Kind, Rgba, TextProps};

    fn jour(s: &str) -> Date {
        lt::lire_date(s).unwrap()
    }

    fn doc(lignes: &str) -> Document {
        let mut d = Document::new("Vocabulaire", 794.0, 1123.0);
        d.pages[0].elements.push(Element::new(
            40.0,
            40.0,
            300.0,
            200.0,
            Kind::Text(TextProps::new(lignes, "Montserrat", 16.0, Rgba::hex(0))),
        ));
        d
    }

    fn seance(lignes: &str, revision: Revision, j: Date) -> Etat {
        let mut e = Etat::default();
        e.preparer(&doc(lignes), "titre:vocabulaire".into(), revision, None, j);
        e
    }

    const TROIS: &str = "chat | cat\nchien | dog\noiseau | bird";

    #[test]
    fn file_de_la_seance() {
        let e = seance(TROIS, Revision::default(), jour("2026-12-20"));
        assert!(e.ouvert);
        assert_eq!(e.cartes.len(), 3);
        assert_eq!(e.ecran(), Ecran::Question);
        assert_eq!(e.carte_courante().unwrap().recto, "chat");
        assert_eq!(e.file.len(), 2);
        assert!(!e.revele);
        assert_eq!(e.bilan.cartes, 3);
        assert_eq!(e.bilan.avancement(), 0.0);
        // Nouvelle carte : Bien → boîte 1 (demain), Facile → boîte 2.
        assert_eq!(e.delai(Note::Bien), 1);
        assert_eq!(e.delai(Note::Facile), 2);
    }

    #[test]
    fn quota_de_nouvelles_cartes() {
        let mut r = Revision::default();
        r.nouvelles_par_jour = 2;
        let e = seance(TROIS, r, jour("2026-12-20"));
        assert_eq!(e.bilan.cartes, 2);
        assert_eq!(e.file.len(), 1);
    }

    #[test]
    fn passage_a_la_carte_suivante() {
        let j = jour("2026-12-20");
        let mut e = seance(TROIS, Revision::default(), j);
        // Pas de réponse sans avoir vu le verso.
        e.repondre(Note::Bien);
        assert_eq!(e.carte_courante().unwrap().recto, "chat");
        e.reveler();
        assert!(e.revele);
        e.repondre(Note::Bien);
        assert_eq!(e.carte_courante().unwrap().recto, "chien");
        assert!(!e.revele, "le verso de la carte suivante est caché");
        assert_eq!(e.bilan.terminees, 1);
        assert_eq!(e.bilan.par_note, [0, 0, 1, 0]);
        let id = &e.cartes[0].id;
        let p = &e.paquet().unwrap().cartes[id];
        assert_eq!((p.boite, p.prochaine), (1, jour("2026-12-21")));
    }

    #[test]
    fn carte_ratee_revient_en_fin_de_seance() {
        let j = jour("2026-12-20");
        let mut e = seance("chat | cat\nchien | dog", Revision::default(), j);
        e.reveler();
        e.repondre(Note::Rate);
        assert_eq!(
            e.file.back(),
            Some(&Tour {
                carte: 0,
                rattrapage: 1
            })
        );
        e.reveler();
        e.repondre(Note::Bien);
        // Le rattrapage de « chat ».
        assert_eq!(
            e.courante,
            Some(Tour {
                carte: 0,
                rattrapage: 1
            })
        );
        assert_eq!(
            e.delai(Note::Facile),
            1,
            "un rattrapage laisse la carte à demain"
        );
        e.reveler();
        e.repondre(Note::Rate);
        e.reveler();
        e.repondre(Note::Rate);
        // Rattrapages épuisés : fin de séance.
        assert_eq!(e.ecran(), Ecran::Fin);
        assert_eq!(e.bilan.rattrapages, 2);
        assert_eq!(e.bilan.par_note, [1, 0, 1, 0]);
        assert_eq!(e.bilan.terminees, 2);
        // Les rattrapages ne changent pas la planification : un seul échec compté.
        let p = &e.paquet().unwrap().cartes[&e.cartes[0].id];
        assert_eq!((p.boite, p.echecs, p.reussites), (1, 1, 0));
    }

    #[test]
    fn fin_de_seance_et_prochaine_revision() {
        let j = jour("2026-12-20");
        let mut e = seance(TROIS, Revision::default(), j);
        for note in [Note::Bien, Note::Facile, Note::Difficile] {
            e.reveler();
            e.repondre(note);
        }
        assert_eq!(e.ecran(), Ecran::Fin);
        assert_eq!(e.bilan.avancement(), 1.0);
        assert_eq!(e.bilan.reussies(), 3);
        assert_eq!(e.prochaine_revision(), Some(jour("2026-12-21")));
        assert_eq!(e.stats().par_boite, [2, 1, 0, 0, 0]);
        // Réponses ignorées une fois la séance finie.
        e.reveler();
        e.repondre(Note::Bien);
        assert_eq!(e.bilan.repondues(), 3);
        // Rouvrir le même jour : rien à revoir.
        let r = e.revision.clone();
        let e2 = seance(TROIS, r, j);
        assert_eq!(e2.ecran(), Ecran::Fin);
        assert_eq!(e2.bilan.cartes, 0);
        // Le lendemain, les deux cartes de la boîte 1 reviennent.
        let e3 = seance(TROIS, e.revision.clone(), jour("2026-12-21"));
        assert_eq!(e3.bilan.cartes, 2);
    }

    #[test]
    fn aucune_carte() {
        let e = seance(
            "Un texte sans séparateur.",
            Revision::default(),
            jour("2026-12-20"),
        );
        assert_eq!(e.ecran(), Ecran::AucuneCarte);
        assert_eq!(e.prochaine_revision(), None);
        assert!(e.revision.paquets.is_empty(), "pas de paquet vide créé");
    }

    #[test]
    fn progression_enregistree_apres_chaque_reponse() {
        let dir = std::env::temp_dir().join(format!("wkt-ui-leitner-{}", std::process::id()));
        let f = dir.join(lt::FICHIER);
        let j = jour("2026-12-20");
        let mut e = Etat::default();
        e.preparer(
            &doc(TROIS),
            "titre:vocabulaire".into(),
            Revision::default(),
            Some(f.clone()),
            j,
        );
        e.reveler();
        e.repondre(Note::Facile);
        assert_eq!(e.erreur, None);
        let relu = Revision::charger_depuis(&f);
        let p = &relu.paquets["titre:vocabulaire"].cartes[&e.cartes[0].id];
        assert_eq!((p.boite, p.prochaine), (2, jour("2026-12-22")));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn dates_en_francais() {
        let j = jour("2026-12-20");
        assert_eq!(date_longue(j, j), "aujourd'hui");
        assert_eq!(
            date_longue(jour("2026-12-21"), j),
            "demain (lundi 21 décembre)"
        );
        assert_eq!(date_longue(jour("2027-01-07"), j), "jeudi 7 janvier 2027");
    }
}
