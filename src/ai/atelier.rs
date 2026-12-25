//! Vocabulaire fermé de l'assistant. Aucune désérialisation d'un Document ou d'une
//! action de l'application. Tout est construit en mémoire, avant l'aperçu.
use super::tasks::Output;
use crate::{
    carte, composer,
    flow::{self, Piece},
    frise, geometry,
    model::*,
    theme,
};
use serde::Deserialize;

pub const HEDJAZ: &str = include_str!("hedjaz.json");

pub fn hedjaz_request(subject: &str, prompt: &str) -> bool {
    let words = carte::fold(&format!("{subject} {prompt}"));
    words.split_whitespace().any(|word| {
        matches!(
            word,
            "quraych"
                | "quraysh"
                | "quraish"
                | "qurayshites"
                | "qureish"
                | "qoraych"
                | "koreeich"
                | "koreich"
                | "koreish"
                | "koraich"
                | "kouraich"
                | "qouraich"
                | "qouraych"
                | "قريش"
        )
    }) && (words.contains("carte") || words.contains("batail") || words.contains("battail"))
}

pub fn schema() -> String {
    let years = carte::EPOQUES
        .iter()
        .map(|(k, _)| *k)
        .collect::<Vec<_>>()
        .join(", ");
    let mut s = String::from(
        r##"Compose une proposition Workyt, seulement en JSON strict. Respecte la demande. Si elle est vide, synthétise le cours.
{"palette":"lagon","papier":"uni","actions":[{"type":"titre","texte":"..."}]}
1 à 36 actions. palette facultative (lagon, iris, framboise, mandarine, encre), papier facultatif (uni, points, lignes, carreaux, seyes). Utilise uniquement ces objets, sans autre champ :
{"type":"titre","texte":"..."} ou type section, texte, definition, exemple, propriete, retenir, attention, astuce (800 caractères max par bloc)
{"type":"carte_memoire","question":"...","reponse":"..."} ou type exercice pour un exercice corrigé
{"type":"qcm","question":"...","choix":["a","b","c"],"indice":1,"explication":"..."} (2 à 5 choix, indice dès zéro)
{"type":"forme","nom":"triangle","couleur":"#2086BC"} (rectangle, rond, triangle, étoile, losange, hexagone, flèche, cœur, nuage, polygone)
{"type":"circuit","nom":"serie"} (modèles locaux serie, derivation, del, court-circuit, interrupteur, moteur, mesures, fusible)
{"type":"formule","latex":"x^2"} (LaTeX court sans délimiteurs)
{"type":"repere","fonction":"x^2","points":[[0,0],[1,1]],"segments":[[0,1]]} (champs facultatifs, indices dès zéro, x entre -9 et 9, y entre -5 et 5)
Figure de géométrie : {"type":"repere","points":[[0,0],[4,0],[1,3]],"constructions":[{"objet":"polygone","de":[0,1,2]},{"objet":"mediatrice","de":[0,1]}]} (les indices désignent les points, puis chaque construction dans l'ordre : la première construction a l'indice du nombre de points. Objets : segment, droite, demi-droite, cercle [centre, point], milieu, mediatrice, perpendiculaire [point, droite], parallele [point, droite], bissectrice [point, sommet, point], intersection [objet, objet], polygone (3 à 12 sommets), angle [point, sommet, point], longueur [point, point], aire [polygone ou cercle], symetrie-axiale [objet, droite], symetrie-centrale [objet, point], translation [objet, origine, extrémité]. 48 constructions au plus)
{"type":"frise","titre":"...","jalons":[[1914,"Début"],[1918,"Armistice"]]} (2 à 10 dates, titres brefs)
{"type":"tableau","lignes":[["A","B"],["x","y"]]} (2 à 5 colonnes, 2 à 10 lignes, en-tête inclus, cellules courtes)
{"type":"carte_mentale","centre":"...","branches":["a","b","c","d"]} (exactement 4 branches, chaque texte 20 caractères maximum)
{"type":"schema","nom":"eau"} (eau, carbone, azote ou atome)
{"type":"carte","fond":"Europe","annee":1914,"titre":"...","territoires":[["France","#2879DB","Entente"],["Empire allemand","#ED635E","Empires centraux"]],"villes":["Paris"],"fleches":[["Berlin","Paris"]]} 
Pour une carte, fond obligatoire (Monde, Europe, Asie, Afrique, Méditerranée, Moyen-Orient, Amérique du Nord, Amérique du Sud, Océanie, France). Année facultative, omise pour les frontières actuelles. Pour des frontières politiques, choisis seulement une époque disponible et précise-la dans le titre. Territoires, villes et flèches facultatifs. Nom exact du territoire à cette époque, couleur hexadécimale, légende. En 1914 utilise notamment Empire russe, Empire allemand, Empire ottoman, Royaume-Uni, Autriche-Hongrie. Flèches entre villes, uniquement sur demande.
Pour une carte de lieux ou de batailles à une date sans fond disponible, utilise "sans_frontieres":true, sans territoires, et donne la période dans le titre. N'invente pas de frontières et ne remplace pas une date par une autre. Tu peux placer jusqu'à 16 lieux au total. Pour "batailles", chaque paire contient le nom du lieu puis l'année de l'événement (entier). Ne mets pas la date dans le nom du lieu. Exemple :
{"type":"carte","fond":"Europe","titre":"La campagne de 1815","sans_frontieres":true,"villes":["Bruxelles"],"batailles":[["Waterloo",1815]]}
Une période sans fond exact ne justifie pas une liste vide. Si le lieu précis manque, utilise une ville voisine connue avec une explication séparée, sans inventer de coordonnées. Distingue les villes des batailles. Complète une carte informative par des blocs de texte ou une frise.
{"type":"page"} pour commencer une page après du contenu.
{"type":"reecrire","texte":"..."} uniquement comme unique action pour réécrire un seul texte sélectionné, sinon crée des blocs.
Pour modifier un seul visuel sélectionné, renvoie uniquement une action de même type avec le résultat complet. Ne propose jamais de commandes, adresses, accès à un compte, outils ou fichiers. Pour une action impossible, réponds {"actions":[]}.
Années disponibles : "##,
    );
    s.push_str(&years);
    s
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    #[serde(default)]
    palette: Option<String>,
    #[serde(default)]
    papier: Option<String>,
    actions: Vec<Action>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Construction {
    objet: String,
    de: Vec<usize>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    Titre {
        texte: String,
    },
    Section {
        texte: String,
    },
    Texte {
        texte: String,
    },
    Definition {
        texte: String,
    },
    Exemple {
        texte: String,
    },
    Propriete {
        texte: String,
    },
    Retenir {
        texte: String,
    },
    Attention {
        texte: String,
    },
    Astuce {
        texte: String,
    },
    CarteMemoire {
        question: String,
        reponse: String,
    },
    Exercice {
        question: String,
        reponse: String,
    },
    Qcm {
        question: String,
        choix: Vec<String>,
        indice: usize,
        explication: String,
    },
    Forme {
        nom: String,
        couleur: String,
    },
    Circuit {
        nom: String,
    },
    Formule {
        latex: String,
    },
    Repere {
        #[serde(default)]
        fonction: String,
        #[serde(default)]
        points: Vec<[f32; 2]>,
        #[serde(default)]
        segments: Vec<[usize; 2]>,
        #[serde(default)]
        constructions: Vec<Construction>,
    },
    Frise {
        titre: String,
        jalons: Vec<(i32, String)>,
    },
    Tableau {
        lignes: Vec<Vec<String>>,
    },
    CarteMentale {
        centre: String,
        branches: [String; 4],
    },
    Schema {
        nom: String,
    },
    Carte {
        fond: String,
        annee: Option<i32>,
        titre: String,
        #[serde(default)]
        territoires: Vec<(String, String, String)>,
        #[serde(default)]
        villes: Vec<String>,
        #[serde(default)]
        batailles: Vec<(String, i32)>,
        #[serde(default)]
        sans_frontieres: bool,
        #[serde(default)]
        fleches: Vec<[String; 2]>,
    },
    Page {},
    Reecrire {
        texte: String,
    },
}

fn check(ok: bool, why: &str) -> Result<(), String> {
    if ok {
        Ok(())
    } else {
        Err(why.into())
    }
}
fn text(s: &str, n: usize) -> Result<String, String> {
    let s = s.trim();
    check(
        !s.is_empty()
            && s.chars().count() <= n
            && !s.chars().any(|c| {
                (c.is_control() && c != '\n' && c != '\t')
                    || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            }),
        "Un bloc est vide, trop long ou contient des caractères de contrôle.",
    )?;
    Ok(s.to_owned())
}

pub fn parse(raw: &str) -> Result<Output, String> {
    let raw = raw.trim();
    let raw = raw
        .strip_prefix("\x60\x60\x60json")
        .and_then(|s| s.strip_suffix("\x60\x60\x60"))
        .unwrap_or(raw);
    let plan:Plan=serde_json::from_str(raw).map_err(|_| "Proposition refusée. Format invalide ou action non autorisée. Essaie une demande plus simple.")?;
    check(!plan.actions.is_empty(),
        "L’IA n’a proposé aucun bloc. Précise le contenu et le type de bloc souhaités, puis réessaie.")?;
    check(
        plan.actions.len() <= 36,
        &format!(
            "L’IA a proposé {} blocs. Le maximum est de 36. Demande une fiche plus courte.",
            plan.actions.len()
        ),
    )?;
    if let [Action::Reecrire { texte }] = &plan.actions[..] {
        return Ok(Output::Text(text(texte, 3000)?));
    }
    Ok(Output::Atelier(plan))
}

fn place(name: &str) -> Result<carte::Place, String> {
    let name = text(name, 50)?;
    carte::exact_place(&name)
        .ok_or_else(|| format!("Lieu introuvable dans l’atlas : {name}. Essaie son nom français."))
}

fn map(
    fond: &str,
    annee: Option<i32>,
    titre: &str,
    territoires: &[(String, String, String)],
    villes: &[String],
    batailles: &[(String, i32)],
    sans_frontieres: bool,
    fleches: &[[String; 2]],
) -> Result<carte::MapProps, String> {
    let fond = if carte::fold(fond) == "france" {
        carte::Fond::FranceRegions
    } else {
        carte::Fond::ALL
            .into_iter()
            .find(|f| carte::fold(f.label()) == carte::fold(fond))
            .ok_or("Fond de carte indisponible.")?
    };
    check(
        territoires.len() <= 24 && villes.len() + batailles.len() <= 16 && fleches.len() <= 10,
        "Trop d’éléments sur une carte.",
    )?;
    let mut m = carte::MapProps::new(fond);
    m.title = text(titre, 85)?;
    m.labels = true;
    let key = annee.map(|year| year.to_string());
    let missing = key
        .as_deref()
        .is_some_and(|year| !carte::EPOQUES.iter().any(|(k, _)| *k == year));
    let neutral = sans_frontieres
        || (missing
            && territoires.is_empty()
            && (!villes.is_empty() || !batailles.is_empty() || !fleches.is_empty()));
    if neutral {
        check(!fond.is_france() && territoires.is_empty(), "Un fond sans frontières ne permet pas de colorier des territoires. Choisis une époque de l’atlas.")?;
        m.epoque = Some(carte::SANS_FRONTIERES.into());
        m.labels = false;
    } else if let Some(key) = key {
        check(
            !fond.is_france() && !missing,
            "Époque absente de l’atlas. Choisis une année proposée dans Cartes.",
        )?;
        m.epoque = Some(key);
        m.tints = territoires.is_empty();
    }
    for (name, color, legend) in territoires {
        let name = text(name, 72)?;
        let color = Rgba::parse(color)
            .filter(|c| c.0[3] == 255)
            .ok_or("Couleur de territoire invalide.")?;
        let label = text(legend, 60)?;
        let alias = match (annee, carte::fold(&name).as_str()) {
            (Some(1914), "allemagne") => "Empire allemand",
            (Some(1914), "russie") => "Empire russe",
            (Some(1914), "italie") => "Royaume d'Italie",
            (Some(1914), "autriche-hongrie" | "autriche hongrie" | "empire austro-hongrois") => {
                "Austro-Hungarian Empire"
            }
            (Some(1914), "royaume-uni" | "royaume uni" | "grande-bretagne") => {
                "United Kingdom of Great Britain and Ireland"
            }
            _ => &name,
        };
        let exact: Vec<_> = carte::search_areas(&m, alias)
            .into_iter()
            .filter(|(_, rank)| *rank == 0)
            .collect();
        check(
            !exact.is_empty(),
            &format!("Territoire introuvable à cette époque : {name}. Vérifie son nom ou l’année."),
        )?;
        for (area, _) in exact {
            check(
                !m.fills.iter().any(|a| a.code == area.code),
                "Un même territoire est indiqué deux fois.",
            )?;
            m.fills.push(carte::AreaFill {
                code: area.code.clone(),
                color,
                label: label.clone(),
                pattern: Default::default(),
            });
        }
    }
    for name in villes {
        let p = place(name)?;
        m.pins.push(carte::Pin {
            name: p.name,
            lat: p.lat,
            lon: p.lon,
            color: Rgba::hex(0x422884),
            symbol: if batailles.is_empty() {
                carte::Symbol::Point
            } else {
                carte::Symbol::Ville
            },
        });
    }
    for (name, year) in batailles {
        check(
            (-5000..=3000).contains(year) && *year != 0,
            "Année de bataille invalide.",
        )?;
        let p = place(name)?;
        let date = if *year < 0 {
            format!("{} av. J.-C.", -year)
        } else {
            year.to_string()
        };
        m.pins.push(carte::Pin {
            name: format!("{} · {date}", p.name),
            lat: p.lat,
            lon: p.lon,
            color: Rgba::hex(0xbb3933),
            symbol: carte::Symbol::Bataille,
        });
    }
    for [a, b] in fleches {
        let (a, b) = (place(a)?, place(b)?);
        check(
            (a.lon, a.lat) != (b.lon, b.lat),
            "Les extrémités d’une flèche doivent être distinctes.",
        )?;
        m.zones.push(carte::Zone {
            name: format!("{} → {}", a.name, b.name),
            pts: vec![[a.lon, a.lat], [b.lon, b.lat]],
            color: Rgba::hex(0xb52f31),
            pattern: Default::default(),
            dashed: false,
            arrow: true,
            style: Default::default(),
            route: false,
        });
    }
    if (neutral || !batailles.is_empty()) && m.fills.is_empty() {
        m.frame_content();
    }
    Ok(m)
}

struct Layout<'a> {
    painter: &'a egui::Painter,
    pages: Vec<Page>,
    width: f32,
    bottom: f32,
    y: f32,
    paper: Paper,
    style: composer::Style,
}
impl Layout<'_> {
    fn next(&mut self) -> Result<(), String> {
        check(self.pages.len() < 12, "La proposition dépasse 12 pages.")?;
        self.pages.push(Page::new(theme::PAPER_RGBA, self.paper));
        self.y = 50.;
        Ok(())
    }
    fn place(&mut self, mut els: Vec<Element>) -> Result<(), String> {
        let h = els.iter().map(|e| e.bounds().bottom()).fold(0., f32::max);
        check(
            h.is_finite() && h > 0. && h <= self.bottom - 50.,
            "Un bloc dépasse la page. Demande une version plus courte.",
        )?;
        if self.y + h > self.bottom {
            self.next()?;
        }
        for e in &mut els {
            e.x += 52.;
            e.y += self.y;
        }
        self.pages.last_mut().unwrap().elements.extend(els);
        self.y += h + 15.;
        Ok(())
    }
    fn piece(&mut self, p: Piece) -> Result<(), String> {
        let mut els = flow::piece_elements(&p, self.width);
        for e in &mut els {
            e.h = flow::measure(self.painter, e);
            if let Kind::Text(t) = &mut e.kind {
                if matches!(p, Piece::Title(_) | Piece::Subtitle(_)) {
                    t.color = self.style.accent;
                }
            }
        }
        self.place(els)
    }
    fn group(&mut self, mut els: Vec<Element>) -> Result<(), String> {
        let k = self.width / 682.;
        for e in &mut els {
            e.x *= k;
            e.y *= k;
            e.w *= k;
            e.h *= k;
            match &mut e.kind {
                Kind::Text(t) => t.resize_from(&t.clone(), k),
                Kind::Line(l) => l.width *= k,
                _ => {}
            }
            e.h = flow::measure(self.painter, e);
        }
        // Toutes les cellules d'une ligne prennent la hauteur du texte le plus long.
        let mut y = 0.;
        for row in 0..10 {
            let h = els
                .iter()
                .filter(|e| e.table_row == Some(row))
                .map(|e| e.h)
                .fold(0., f32::max);
            for e in els.iter_mut().filter(|e| e.table_row == Some(row)) {
                e.y = y;
                e.h = h;
            }
            y += h + 2.;
        }
        self.place(els)
    }
    fn visual(&mut self, h: f32, kind: Kind) -> Result<(), String> {
        self.place(vec![Element::new(0., 0., self.width, h, kind)])
    }
    fn action(&mut self, a: &Action) -> Result<(), String> {
        use Action::*;
        match a {
            Titre { texte } => self.piece(Piece::Title(text(texte, 100)?)),
            Section { texte } => self.piece(Piece::Subtitle(text(texte, 110)?)),
            Texte { texte } => self.piece(Piece::Body(text(texte, 800)?)),
            Definition { texte }
            | Exemple { texte }
            | Propriete { texte }
            | Retenir { texte }
            | Attention { texte }
            | Astuce { texte } => {
                let label = match a {
                    Definition { .. } => "Définition",
                    Exemple { .. } => "Exemple",
                    Propriete { .. } => "Propriété",
                    Retenir { .. } => "À retenir",
                    Attention { .. } => "Attention",
                    _ => "Astuce",
                };
                self.piece(Piece::Boxed {
                    label: label.into(),
                    text: text(texte, 800)?,
                    quiz: false,
                })
            }
            CarteMemoire { question, reponse } => self.piece(Piece::Card {
                q: text(question, 300)?,
                a: text(reponse, 400)?,
            }),
            Exercice { question, reponse } => {
                self.piece(Piece::Boxed {
                    label: "Exercice".into(),
                    text: text(question, 600)?,
                    quiz: false,
                })?;
                self.piece(Piece::Boxed {
                    label: "Réponse".into(),
                    text: text(reponse, 800)?,
                    quiz: true,
                })
            }
            Qcm {
                question,
                choix,
                indice,
                explication,
            } => {
                check(
                    (2..=5).contains(&choix.len()) && *indice < choix.len(),
                    "QCM sans bonne réponse valide.",
                )?;
                let mut q = text(question, 240)?;
                for (i, c) in choix.iter().enumerate() {
                    q.push_str(&format!(
                        "\n{}. {}",
                        (b'A' + i as u8) as char,
                        text(c, 120)?
                    ));
                }
                let a = format!(
                    "{}. {} — {}",
                    (b'A' + *indice as u8) as char,
                    choix[*indice],
                    text(explication, 300)?
                );
                self.piece(Piece::Boxed {
                    label: "Question".into(),
                    text: q,
                    quiz: false,
                })?;
                self.piece(Piece::Boxed {
                    label: "Réponse".into(),
                    text: a,
                    quiz: true,
                })
            }
            Forme { nom, couleur } => {
                let shape = match carte::fold(nom).as_str() {
                    "fleche" => ShapeKind::Arrow,
                    "cercle" => ShapeKind::Ellipse,
                    _ => ShapeKind::ALL
                        .into_iter()
                        .find(|k| carte::fold(k.label()) == carte::fold(nom))
                        .ok_or("Forme inconnue.")?,
                };
                let mut e = crate::ui::presets::shape(shape);
                if let Kind::Shape(s) = &mut e.kind {
                    s.fill = Some(
                        Rgba::parse(couleur)
                            .filter(|c| c.0[3] == 255)
                            .ok_or("Couleur invalide.")?,
                    );
                }
                let k = (self.width / e.w).min(1.);
                e.w *= k;
                e.h *= k;
                e.x = (self.width - e.w) / 2.;
                self.place(vec![e])
            }
            Circuit { nom } => {
                let c = crate::circuit::exemple(nom).ok_or("Circuit inconnu.")?;
                let mut e = crate::ui::circuit::new_element(c);
                if let Kind::Circuit(c) = &e.kind {
                    e.w = self.width;
                    e.h = crate::ui::circuit::hauteur(c, e.w);
                }
                self.place(vec![e])
            }
            Formule { latex } => self.piece(Piece::Math(text(latex, 140)?)),
            Repere {
                fonction,
                points,
                segments,
                constructions,
            } => {
                check(
                    fonction.len() <= 96
                        && (!fonction.is_empty() || !points.is_empty())
                        && segments.len() <= 32
                        && constructions.len() <= 48
                        && points.len() <= 26
                        && points.iter().all(|[x, y]| x.abs() <= 9. && y.abs() <= 5.),
                    "Repère invalide ou trop complexe.",
                )?;
                if !fonction.is_empty() {
                    check(
                        crate::plot::read(fonction).is_some(),
                        "Fonction non reconnue.",
                    )?;
                }
                let mut list: Vec<(String, Vec<usize>)> = segments
                    .iter()
                    .map(|&[a, b]| ("segment".to_string(), vec![a, b]))
                    .collect();
                // Les anciens segments ne désignent que des points : ils passent après eux.
                let shift = list.len();
                for c in constructions {
                    check(c.de.len() <= 12, "Construction trop longue.")?;
                    let de =
                        c.de.iter()
                            .map(|&i| if i >= points.len() { i + shift } else { i })
                            .collect();
                    list.push((c.objet.trim().to_lowercase(), de));
                }
                let g = geometry::Plane::from_parts(points, fonction, &list)
                    .map_err(|e| e.to_string())?;
                self.visual(self.width * 0.6, Kind::Geometry(g))
            }
            Frise { titre, jalons } => {
                check(
                    (2..=10).contains(&jalons.len()),
                    "Il faut entre 2 et 10 dates par frise.",
                )?;
                let mut f = frise::FriseProps {
                    titre: text(titre, 80)?,
                    largeur_reference: self.width,
                    ..Default::default()
                };
                for (date, nom) in jalons {
                    check((-10000..=10000).contains(date), "Année hors limites.")?;
                    f.jalons.push(frise::Jalon {
                        date: *date as f64,
                        titre: text(nom, 60)?,
                        texte: String::new(),
                        couleur: self.style.accent,
                        icone: None,
                        image: None,
                    });
                }
                f.jalons.sort_by(|a, b| a.date.total_cmp(&b.date));
                f.debut = f.jalons[0].date - 1.;
                f.fin = f.jalons.last().unwrap().date + 1.;
                self.visual(frise::hauteur(&f, self.width), Kind::Frise(f))
            }
            Tableau { lignes } => {
                let cols = lignes.first().map_or(0, Vec::len);
                check(
                    (2..=5).contains(&cols)
                        && (2..=10).contains(&lignes.len())
                        && lignes.iter().all(|r| r.len() == cols),
                    "Le tableau doit être rectangulaire (2 à 5 colonnes, 2 à 10 lignes).",
                )?;
                for s in lignes.iter().flatten() {
                    text(s, 80)?;
                }
                let rows: Vec<_> = lignes
                    .iter()
                    .map(|row| row.iter().map(String::as_str).collect())
                    .collect();
                self.group(self.style.table(&rows, cols, false))
            }
            CarteMentale { centre, branches } => {
                let mut group = self.style.build(composer::Block::Mind, false);
                for (e, s) in group
                    .iter_mut()
                    .filter(|e| matches!(e.kind, Kind::Text(_)))
                    .zip(branches.iter().chain([centre]))
                {
                    if let Kind::Text(t) = &mut e.kind {
                        t.text = text(s, 20)?;
                    }
                }
                self.group(group)
            }
            Schema { nom } => {
                use composer::Block::*;
                let b = match carte::fold(nom).as_str() {
                    "eau" => Water,
                    "carbone" => Carbon,
                    "azote" => Nitrogen,
                    "atome" => Atom,
                    _ => return Err("Schéma indisponible.".into()),
                };
                self.group(self.style.build(b, false))
            }
            Carte {
                fond,
                annee,
                titre,
                territoires,
                villes,
                batailles,
                sans_frontieres,
                fleches,
            } => {
                let m = map(
                    fond,
                    *annee,
                    titre,
                    territoires,
                    villes,
                    batailles,
                    *sans_frontieres,
                    fleches,
                )?;
                self.visual(
                    (self.width / m.aspect()).clamp(self.width * 0.46, self.width * 0.86),
                    Kind::Map(m),
                )
            }
            Page {} => {
                check(
                    !self.pages.last().unwrap().elements.is_empty(),
                    "Page vide dans la proposition.",
                )?;
                self.next()
            }
            Reecrire { .. } => Err("Une réécriture doit être demandée séparément.".into()),
        }
    }
}

impl Plan {
    pub fn pages(
        self,
        doc: &Document,
        painter: &egui::Painter,
        citation: Option<String>,
    ) -> Result<Vec<Page>, String> {
        check(
            (260.0..=4200.).contains(&doc.width) && (240.0..=5000.).contains(&doc.height),
            "Format de page incompatible.",
        )?;
        let palette = carte::fold(self.palette.as_deref().unwrap_or("lagon"));
        let style = composer::PALETTES
            .iter()
            .find(|(n, _)| carte::fold(n) == palette)
            .ok_or("Palette inconnue.")?
            .1;
        let paper = match carte::fold(self.papier.as_deref().unwrap_or("uni")).as_str() {
            "uni" => Paper::Blank,
            "points" => Paper::Dots,
            "lignes" => Paper::Lines,
            "carreaux" => Paper::Grid,
            "seyes" => Paper::Seyes,
            _ => return Err("Papier inconnu.".into()),
        };
        let mut layout = Layout {
            painter,
            pages: vec![],
            width: doc.width - 104.,
            bottom: doc.height - 50.,
            y: 0.,
            paper,
            style,
        };
        layout.next()?;
        let mut visuals = 0;
        for a in &self.actions {
            if matches!(
                a,
                Action::Carte { .. }
                    | Action::Repere { .. }
                    | Action::Tableau { .. }
                    | Action::Frise { .. }
                    | Action::Circuit { .. }
                    | Action::Forme { .. }
                    | Action::Schema { .. }
                    | Action::CarteMentale { .. }
            ) {
                visuals += 1;
                check(visuals <= 8, "Limite de huit visuels par proposition.")?;
            }
            layout.action(a)?;
        }
        check(
            !layout.pages.last().unwrap().elements.is_empty(),
            "La dernière page est vide.",
        )?;
        if let Some(c) = citation {
            layout.piece(Piece::Caption(c))?;
        }
        Ok(layout.pages)
    }
}
