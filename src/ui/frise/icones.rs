//! Recherche locale des icônes de jalon. Le titre ne sert qu'à suggérer des choix.
use crate::art::ArtCache;
use crate::carte::{fold, symbol_icon_svg, Symbol};
use crate::frise::Jalon;
use crate::{langues::levenshtein, theme};
use egui::{vec2, Button, Id, RichText, Ui};
use egui_phosphor::regular as ph;

fn mots_cles(s: Symbol) -> &'static str {
    use Symbol::*;
    match s {
        Point => "lieu date marqueur localisation",
        Capitale => "métropole siège gouvernement",
        Etoile => "étoile événement découverte exploit",
        Ville => "cité commune urbanisation",
        Drapeau => "drapeau pays indépendance nation colonisation",
        Montagne => "montagne relief montagneux alpes",
        Bataille => "combat épées conflit affrontement",
        Siege => "blocus encerclement",
        Victoire => "succès triomphe vainqueur",
        Defaite => "reddition capitulation déroute",
        Armee => "soldat militaire troupes infanterie",
        Flotte => "navire mer marine bateau",
        Avion => "avion vol aérien transport",
        Bombardement => "bombe explosion attaque",
        Camp => "tente campement réfugiés",
        Fortification => "fortification mur rempart défense frontière",
        Front => "tranchées ligne combat",
        Revolte => "révolution feu flamme insurrection soulèvement",
        Traite => "paix signature pacte diplomatie alliance armistice convention sceau rome europe cee 1957",
        Chateau => "forteresse citadelle médiéval moyen âge",
        Palais => "roi reine monarchie empire gouvernement",
        Temple => "antiquité rome romain grèce antique colonnes",
        Eglise => "cathédrale christianisme chrétien monastère",
        Mosquee => "islam musulman minaret",
        Synagogue => "judaïsme juif",
        Universite => "école études science éducation livre",
        Pyramide => "égypte pharaon antiquité",
        Population => "habitants démographie migration peuple",
        Usine => "usine industrielle production manufacture",
        Mine => "charbon minerai extraction",
        Agriculture => "culture champ blé récolte ferme",
        Peche => "poisson mer bateau",
        Petrole => "hydrocarbures forage carburant",
        Centrale => "centrale nucléaire électricité",
        Barrage => "eau fleuve hydroélectricité",
        Port => "ancre navire maritime mer bateau",
        Commerce => "échanges marché argent monnaie",
        Tourisme => "voyage vacances",
        Volcan => "éruption lave",
        Seisme => "tremblement terre catastrophe",
        Foret => "arbre bois nature végétation",
    }
}

fn pertinence(mot: &str, candidat: &str, suggestion: bool) -> usize {
    if mot == candidat {
        4
    } else if suggestion {
        0
    } else if candidat.starts_with(mot) {
        3
    } else if mot.len() >= 5
        && mot.len().abs_diff(candidat.len()) <= 1
        && levenshtein(mot, candidat) == 1
    {
        1
    } else {
        0
    }
}

fn rechercher(texte: &str, suggestion: bool) -> Vec<Symbol> {
    let texte = fold(texte);
    const MOTS_VIDES: &[&str] = &[
        "de", "du", "des", "la", "le", "les", "et", "en", "au", "aux", "un", "une", "d", "l",
    ];
    let seul = !texte.contains(' ');
    let mots: Vec<_> = texte
        .split(|c: char| !c.is_alphanumeric())
        .filter(|m| !m.is_empty() && (seul || !MOTS_VIDES.contains(m)))
        .filter(|m| !suggestion || m.len() >= 3)
        .take(16)
        .collect();
    let mut scores = Vec::new();
    for (groupe, symboles) in Symbol::GROUPS {
        let groupe = fold(groupe);
        for &s in symboles {
            let nom = fold(s.label());
            let mots_cles = fold(mots_cles(s));
            let mut score = 0;
            for mot in &mots {
                let nom_score = nom
                    .split_whitespace()
                    .map(|c| pertinence(mot, c, suggestion) * 2)
                    .max()
                    .unwrap_or(0);
                let alias = mots_cles
                    .split_whitespace()
                    .map(|c| pertinence(mot, c, suggestion))
                    .max()
                    .unwrap_or(0);
                let theme = usize::from(
                    !suggestion && groupe.split_whitespace().any(|c| c.starts_with(mot)),
                );
                let points = nom_score.max(alias).max(theme);
                // Une requête filtre sur tous les mots, un titre peut contenir des noms propres.
                if points == 0 && !suggestion {
                    score = 0;
                    break;
                }
                score += points;
            }
            if score > 0 {
                scores.push((score, s));
            }
        }
    }
    scores.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    scores.into_iter().map(|(_, s)| s).collect()
}

fn ligne(ui: &mut Ui, art: &mut ArtCache, j: &Jalon, s: Symbol) -> bool {
    let px = (22.0 * ui.ctx().pixels_per_point()) as u32;
    let image = art
        .misc(
            ui.ctx(),
            &format!("sym-{s:?}-{}", j.couleur.to_hex()),
            &symbol_icon_svg(s, j.couleur),
            px,
        )
        .map(|t| egui::Image::new((t.id(), vec2(18.0, 18.0))));
    let selected = j.icone == Some(s) && j.image.is_none();
    let button = Button::opt_image_and_text(image, Some(s.label().into()))
        .selected(selected)
        .frame_when_inactive(selected);
    ui.add(button).clicked()
}

#[derive(Clone, Default)]
struct Recherche {
    texte: String,
    resultats: Vec<Symbol>,
}

/// Une réponse explicite « Sans icône » se distingue de la fermeture sans sélection.
pub(super) fn choisir(
    ui: &mut Ui,
    art: &mut ArtCache,
    id: Id,
    j: &Jalon,
) -> Option<Option<Symbol>> {
    let nom = j.icone.map_or("Sans icône", Symbol::label);
    let bouton = ui
        .add_sized(
            [120., 26.],
            Button::new(format!("{}  {nom}", ph::MAGNIFYING_GLASS)).truncate(),
        )
        .on_hover_text(format!("Rechercher une icône · {nom}"));
    let mut choix = None;
    egui::Popup::from_toggle_button_response(&bouton)
        .id(id)
        .width(270.)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(252.);
            let key = id.with("recherche");
            let etat = ui.data_mut(|d| d.remove_temp::<Recherche>(key));
            let debut = bouton.clicked() || etat.is_none();
            let Recherche {
                mut texte,
                mut resultats,
            } = etat.filter(|_| !debut).unwrap_or_default();
            let avant = texte.clone();
            let entrer = ui
                .horizontal(|ui| {
                    let champ = ui.add(
                        egui::TextEdit::singleline(&mut texte)
                            .id(key.with("champ"))
                            .hint_text("Rechercher une icône…")
                            .desired_width(202.)
                            .char_limit(100),
                    );
                    let effacer =
                        super::widgets::icon_btn(ui, ph::X, "Effacer la recherche", false)
                            .clicked();
                    if effacer {
                        texte.clear();
                    }
                    let entrer =
                        champ.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if debut || effacer || entrer {
                        champ.request_focus();
                    }
                    entrer
                })
                .inner;
            if j.image.is_some() {
                ui.small("Choisir une icône remplacera l’image du jalon.");
            }
            let vide = texte.trim().is_empty();
            let mut liste = egui::ScrollArea::vertical()
                .id_salt(id)
                .max_height(230.)
                .auto_shrink([false, false]);
            if debut || texte != avant {
                resultats = if vide {
                    rechercher(&j.titre, true)
                } else {
                    rechercher(&texte, false)
                };
                liste = liste.vertical_scroll_offset(0.);
            }
            liste.show(ui, |ui| {
                let titre = |ui: &mut Ui, texte: &str| {
                    ui.label(
                        RichText::new(texte)
                            .font(theme::bold(11.))
                            .color(theme::MUTED),
                    );
                };
                if vide {
                    if !resultats.is_empty() {
                        titre(ui, "Pour ce jalon");
                        for &s in resultats.iter().take(3) {
                            if ligne(ui, art, j, s) {
                                choix = Some(Some(s));
                            }
                        }
                        ui.separator();
                    }
                    if ui
                        .selectable_label(j.icone.is_none(), "Sans icône")
                        .clicked()
                    {
                        choix = Some(None);
                    }
                    for (groupe, symboles) in Symbol::GROUPS {
                        titre(ui, groupe);
                        for &s in symboles {
                            if ligne(ui, art, j, s) {
                                choix = Some(Some(s));
                            }
                        }
                    }
                } else {
                    if resultats.is_empty() {
                        ui.label("Aucune icône trouvée.");
                        ui.small("Essayez « paix », « étoile » ou « révolution ».");
                    } else {
                        ui.small("Entrée pour choisir le premier résultat");
                    }
                    for (i, &s) in resultats.iter().enumerate() {
                        if ligne(ui, art, j, s) || (i == 0 && entrer) {
                            choix = Some(Some(s));
                        }
                    }
                }
            });
            if choix.is_some() {
                ui.memory_mut(|m| m.surrender_focus(key.with("champ")));
                ui.close();
            } else {
                ui.data_mut(|d| d.insert_temp(key, Recherche { texte, resultats }));
            }
        });
    choix
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect};

    #[test]
    fn titres_accents_mots_cles_et_fautes() {
        for q in [
            "Traité de Rome",
            "TRAITE DE ROME",
            "traitée de romme",
            "rome",
            "paix",
            "accord",
            "CEE",
            "trai",
        ] {
            assert_eq!(rechercher(q, false).first(), Some(&Symbol::Traite), "{q}");
        }
        assert_eq!(rechercher("Traité de Rome", true)[0], Symbol::Traite);
        assert_eq!(rechercher("révolution russe", true)[0], Symbol::Revolte);
        assert_eq!(rechercher("etoile", false)[0], Symbol::Etoile);
        assert!(rechercher("guerre", false).contains(&Symbol::Bataille));
        assert!(rechercher("introuvable", false).is_empty());
        for s in Symbol::ALL {
            assert!(rechercher(s.label(), false).contains(&s), "{s:?}");
        }
    }

    #[test]
    fn ouvrir_filtrer_effacer_et_choisir() {
        let ctx = egui::Context::default();
        crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut art = ArtCache::default();
        use crate::{
            editor::Editor,
            model::{Document, Kind},
        };
        let mut p = crate::frise::modele("xxe").unwrap();
        let i = p
            .jalons
            .iter()
            .position(|j| j.titre == "Traité de Rome")
            .unwrap();
        p.jalons[i].icone = None;
        p.jalons[i].image = Some("illustration".into());
        let original = p.clone();
        let mut ed = Editor::new(Document::new("", 794., 1123.), None);
        ed.add(super::super::new_element(p), 0.);
        let id = ed.sel[0];
        let frise = |ed: &Editor| {
            let Kind::Frise(p) = &ed.doc.get(id).unwrap().kind else {
                panic!()
            };
            p.clone()
        };
        let mut frame = |events| {
            let mut sortie = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 1080.))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.set_width(264.);
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        super::super::edit(ui, &mut ed, &mut art, id, 1.);
                    });
                },
            );
            sortie.textures_delta.clear();
            let textes = sortie
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t) if s.clip_rect.contains(t.pos + t.galley.size() * 0.5) => {
                        Some((t.galley.job.text.clone(), t.pos + t.galley.size() * 0.5))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            (frise(&ed).jalons[i].icone, textes)
        };
        macro_rules! clic {
            ($nom:expr) => {{
                for _ in 0..3 {
                    frame(vec![]);
                }
                let (_, textes) = frame(vec![]);
                let pos = textes
                    .iter()
                    .rev()
                    .find(|(s, _)| s.ends_with($nom))
                    .unwrap_or_else(|| panic!("{} absent {textes:?}", $nom))
                    .1;
                let souris = |pressed| Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                };
                frame(vec![Event::PointerMoved(pos), souris(true)]);
                frame(vec![souris(false)]).0
            }};
        }
        clic!("Traité de Rome");
        assert_eq!(clic!("Sans icône"), None);
        frame(vec![]);
        assert!(frame(vec![]).1.iter().any(|(s, _)| s == "Pour ce jalon"));
        let (choix, textes) = frame(vec![Event::Text("introuvable".into())]);
        assert_eq!(choix, None);
        assert!(
            textes.iter().any(|(s, _)| s == "Aucune icône trouvée."),
            "{textes:?}"
        );
        assert_eq!(clic!(ph::X), None);
        frame(vec![Event::Text("paix".into())]);
        assert_eq!(clic!("Traité, accord"), Some(Symbol::Traite));
        assert!(!egui::Popup::is_any_open(&ctx));
        assert_eq!(clic!("Traité, accord"), Some(Symbol::Traite));
        frame(vec![]);
        frame(vec![Event::Text("etoile".into())]);
        let entree = Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        assert_eq!(frame(vec![entree]).0, Some(Symbol::Etoile));
        ed.undo(2.);
        assert_eq!(frise(&ed).jalons[i].icone, Some(Symbol::Traite));
        assert!(frise(&ed).jalons[i].image.is_none());
        ed.undo(3.);
        assert_eq!(frise(&ed), original);
    }
}
