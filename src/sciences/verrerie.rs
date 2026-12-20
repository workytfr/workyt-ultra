//! Verrerie et montages de TP : bécher, erlenmeyer, fiole jaugée, burette sur potence,
//! pipette et poire, ampoule à décanter, chauffage à reflux, distillation…
//!
//! Un montage est une simple liste de pièces (sorte, position, taille, liquide, étiquette)
//! posées sur une scène virtuelle de 1000 unités de large. Les montages prêts ne sont que
//! des listes déjà remplies : l'utilisateur peut tout déplacer, ajouter, supprimer.
//!
//! Vivant : chaque pièce se glisse (poignée carrée au centre) et s'aimante à sa voisine
//! (burette au-dessus du bécher, pipette dans la fiole, bécher sur l'agitateur…) ; le niveau
//! du liquide se glisse ; un clic sur un robinet l'ouvre ou le ferme (le niveau baisse, des
//! gouttes tombent) ; un clic sur une légende la cache ou la révèle.

use super::*;
use crate::ui::widgets::{chip, section, toggle};
use std::fmt::Write as _;

type P = (f32, f32);

/// Largeur de la scène virtuelle.
const LARGE: f32 = 1000.0;
/// Hauteur de la paillasse, en bas de la scène.
const PAILLASSE: f32 = 36.0;

const VERRE: &str = "#4F6272";
const VERRE_FOND: &str = "#EEF6FB";
const METAL: &str = "#A7AFB8";
const METAL_SOMBRE: &str = "#5E646B";

// ─────────────────────────────── Paramètres ───────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Sorte {
    #[default]
    Becher,
    Erlenmeyer,
    FioleJaugee,
    Eprouvette,
    Burette,
    Pipette,
    CompteGouttes,
    TubeEssai,
    PorteTubes,
    Ampoule,
    Entonnoir,
    Ballon,
    Refrigerant,
    TeteDistillation,
    ChauffeBallon,
    Agitateur,
    Barreau,
    Thermometre,
    PhMetre,
    Cristallisoir,
    VerreMontre,
    Spatule,
    Balance,
    BecBunsen,
    TubeDegagement,
    Potence,
    Elevateur,
}

impl Sorte {
    pub const TOUTES: [Sorte; 27] = [
        Sorte::Becher,
        Sorte::Erlenmeyer,
        Sorte::FioleJaugee,
        Sorte::Eprouvette,
        Sorte::Burette,
        Sorte::Pipette,
        Sorte::CompteGouttes,
        Sorte::TubeEssai,
        Sorte::PorteTubes,
        Sorte::Ampoule,
        Sorte::Entonnoir,
        Sorte::Ballon,
        Sorte::Refrigerant,
        Sorte::TeteDistillation,
        Sorte::ChauffeBallon,
        Sorte::Agitateur,
        Sorte::Barreau,
        Sorte::Thermometre,
        Sorte::PhMetre,
        Sorte::Cristallisoir,
        Sorte::VerreMontre,
        Sorte::Spatule,
        Sorte::Balance,
        Sorte::BecBunsen,
        Sorte::TubeDegagement,
        Sorte::Potence,
        Sorte::Elevateur,
    ];

    pub fn nom(self) -> &'static str {
        match self {
            Sorte::Becher => "Bécher",
            Sorte::Erlenmeyer => "Erlenmeyer",
            Sorte::FioleJaugee => "Fiole jaugée",
            Sorte::Eprouvette => "Éprouvette graduée",
            Sorte::Burette => "Burette graduée",
            Sorte::Pipette => "Pipette jaugée",
            Sorte::CompteGouttes => "Compte-gouttes",
            Sorte::TubeEssai => "Tube à essai",
            Sorte::PorteTubes => "Porte-tubes",
            Sorte::Ampoule => "Ampoule à décanter",
            Sorte::Entonnoir => "Entonnoir",
            Sorte::Ballon => "Ballon",
            Sorte::Refrigerant => "Réfrigérant à eau",
            Sorte::TeteDistillation => "Tête de distillation",
            Sorte::ChauffeBallon => "Chauffe-ballon",
            Sorte::Agitateur => "Agitateur magnétique",
            Sorte::Barreau => "Barreau aimanté",
            Sorte::Thermometre => "Thermomètre",
            Sorte::PhMetre => "pH-mètre",
            Sorte::Cristallisoir => "Cristallisoir",
            Sorte::VerreMontre => "Verre de montre",
            Sorte::Spatule => "Spatule",
            Sorte::Balance => "Balance",
            Sorte::BecBunsen => "Bec Bunsen",
            Sorte::TubeDegagement => "Tube à dégagement",
            Sorte::Potence => "Potence",
            Sorte::Elevateur => "Support élévateur",
        }
    }

    /// Étiquette par défaut (en minuscules, comme une légende de schéma).
    fn legende(self) -> String {
        let n = self.nom();
        if n.starts_with("pH") {
            return n.into();
        }
        let mut c = n.chars();
        match c.next() {
            Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
            None => String::new(),
        }
    }

    fn a_liquide(self) -> bool {
        matches!(
            self,
            Sorte::Becher
                | Sorte::Erlenmeyer
                | Sorte::FioleJaugee
                | Sorte::Eprouvette
                | Sorte::Burette
                | Sorte::Pipette
                | Sorte::CompteGouttes
                | Sorte::TubeEssai
                | Sorte::Ampoule
                | Sorte::Entonnoir
                | Sorte::Ballon
                | Sorte::Cristallisoir
        )
    }
    /// Se pose sur un support (agitateur, chauffe-ballon, balance, porte-tubes, élévateur).
    fn se_pose(self) -> bool {
        matches!(
            self,
            Sorte::Becher
                | Sorte::Erlenmeyer
                | Sorte::FioleJaugee
                | Sorte::Eprouvette
                | Sorte::TubeEssai
                | Sorte::Ballon
                | Sorte::Cristallisoir
                | Sorte::VerreMontre
                | Sorte::ChauffeBallon
                | Sorte::Agitateur
                | Sorte::Balance
        )
    }
    fn tourne(self) -> bool {
        matches!(
            self,
            Sorte::Refrigerant
                | Sorte::TubeEssai
                | Sorte::Spatule
                | Sorte::Entonnoir
                | Sorte::Pipette
                | Sorte::CompteGouttes
        )
    }
    /// Libellé du réglage `valeur`, s'il existe : (libellé, min, max, unité).
    fn reglage(self) -> Option<(&'static str, f32, f32, &'static str)> {
        match self {
            Sorte::PhMetre => Some(("pH affiché", 0.0, 14.0, "")),
            Sorte::Balance => Some(("Masse affichée", 0.0, 999.0, " g")),
            Sorte::Thermometre => Some(("Température", -10.0, 110.0, " °C")),
            Sorte::Ampoule => Some(("Part de la phase du bas", 0.05, 0.95, "")),
            Sorte::TubeEssai => Some(("Hauteur du précipité", 0.0, 1.0, "")),
            _ => None,
        }
    }
    /// Libellé de l'interrupteur `ouvert`, s'il existe.
    fn interrupteur(self) -> Option<&'static str> {
        match self {
            Sorte::Burette | Sorte::Ampoule => Some("Robinet ouvert"),
            Sorte::CompteGouttes => Some("Goutte qui tombe"),
            Sorte::ChauffeBallon => Some("Chauffage allumé"),
            Sorte::Agitateur => Some("Agitation en marche"),
            Sorte::BecBunsen => Some("Flamme allumée"),
            Sorte::TubeDegagement => Some("Dégagement gazeux"),
            Sorte::Entonnoir => Some("Papier-filtre"),
            Sorte::Refrigerant => Some("Gouttes de distillat"),
            _ => None,
        }
    }
}

/// Une pièce de verrerie posée sur la scène.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Piece {
    pub sorte: Sorte,
    /// Point d'ancrage (en général le milieu du fond), en unités de scène.
    pub x: f32,
    pub y: f32,
    pub taille: f32,
    /// Inclinaison en degrés (réfrigérant, tube, spatule…).
    pub angle: f32,
    /// Niveau du liquide, de 0 (vide) à 1 (plein ou au trait de jauge).
    pub niveau: f32,
    pub couleur: String,
    /// Seconde couleur (phase du haut de l'ampoule, précipité du tube).
    pub couleur2: String,
    /// Valeur affichée (pH, masse, température) ou proportion.
    pub valeur: f32,
    /// Robinet ouvert, chauffage allumé, flamme…
    pub ouvert: bool,
    /// Second point (sonde du pH-mètre, bout du tube à dégagement), relatif à l'ancrage.
    pub x2: f32,
    pub y2: f32,
    pub etiquette: String,
    /// Légende du contenu (liquide, phase du haut, entrée d'eau…).
    pub contenu: String,
    /// Seconde légende du contenu (phase du bas, sortie d'eau).
    pub contenu2: String,
    /// Légendes cachées (bits : 1 étiquette, 2 contenu, 4 contenu2).
    pub cachees: u8,
}

impl Default for Piece {
    fn default() -> Self {
        Piece::nouvelle(Sorte::Becher, 500.0, 500.0)
    }
}

impl Piece {
    pub fn nouvelle(sorte: Sorte, x: f32, y: f32) -> Piece {
        let mut p = Piece {
            sorte,
            x,
            y,
            taille: 1.0,
            angle: 0.0,
            niveau: if sorte.a_liquide() { 0.5 } else { 0.0 },
            couleur: "#8CC8EA".into(),
            couleur2: String::new(),
            valeur: 0.0,
            ouvert: false,
            x2: 0.0,
            y2: 0.0,
            etiquette: sorte.legende(),
            contenu: String::new(),
            contenu2: String::new(),
            cachees: 0,
        };
        match sorte {
            Sorte::Thermometre => p.valeur = 20.0,
            Sorte::PhMetre => {
                p.valeur = 7.0;
                p.x2 = -170.0;
                p.y2 = -40.0;
            }
            Sorte::Ampoule => {
                p.niveau = 0.7;
                p.valeur = 0.5;
                p.couleur = "#86BFEA".into();
                p.couleur2 = "#F2D37A".into();
                p.contenu = "phase organique".into();
                p.contenu2 = "phase aqueuse".into();
            }
            Sorte::BecBunsen => {
                p.ouvert = true;
                p.couleur = "#3E7BFA".into();
            }
            Sorte::ChauffeBallon | Sorte::Agitateur => p.ouvert = true,
            Sorte::VerreMontre => {
                p.niveau = 0.5;
                p.couleur = "#F4F2EE".into();
            }
            Sorte::Spatule => p.angle = -10.0,
            Sorte::TubeDegagement => {
                p.x2 = 220.0;
                p.y2 = 0.0;
                p.ouvert = true;
            }
            Sorte::Potence => p.niveau = 0.5,
            Sorte::Elevateur => p.niveau = 0.3,
            Sorte::Ballon => {
                p.niveau = 0.45;
                p.couleur = "#E8C07A".into();
            }
            Sorte::Entonnoir => p.niveau = 0.0,
            Sorte::Pipette => p.niveau = 1.0,
            Sorte::Burette => p.niveau = 0.9,
            Sorte::Refrigerant => {
                p.contenu = "entrée d'eau".into();
                p.contenu2 = "sortie d'eau".into();
            }
            _ => {}
        }
        p
    }
    fn avec(mut self, f: impl FnOnce(&mut Piece)) -> Piece {
        f(&mut self);
        self
    }
}

/// Les montages prêts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Montage {
    Libre,
    #[default]
    Titrage,
    Dilution,
    Dissolution,
    Filtration,
    Decantation,
    Reflux,
    Distillation,
    SulfateCuivre,
    EauDeChaux,
    Flamme,
    Precipites,
}

impl Montage {
    pub const TOUS: [Montage; 12] = [
        Montage::Libre,
        Montage::Titrage,
        Montage::Dilution,
        Montage::Dissolution,
        Montage::Filtration,
        Montage::Decantation,
        Montage::Reflux,
        Montage::Distillation,
        Montage::SulfateCuivre,
        Montage::EauDeChaux,
        Montage::Flamme,
        Montage::Precipites,
    ];
    pub fn nom(self) -> &'static str {
        match self {
            Montage::Libre => "Montage libre",
            Montage::Titrage => "Titrage pH-métrique",
            Montage::Dilution => "Dilution d'une solution",
            Montage::Dissolution => "Préparation par dissolution",
            Montage::Filtration => "Filtration",
            Montage::Decantation => "Extraction par décantation",
            Montage::Reflux => "Chauffage à reflux",
            Montage::Distillation => "Distillation simple",
            Montage::SulfateCuivre => "Test au sulfate de cuivre anhydre",
            Montage::EauDeChaux => "Test à l'eau de chaux",
            Montage::Flamme => "Test de flamme",
            Montage::Precipites => "Tests des ions à la soude",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Montage::Libre => "Composer son propre schéma",
            Montage::Titrage => "Burette, bécher sur agitateur magnétique et pH-mètre",
            Montage::Dilution => {
                "Prélever la solution mère à la pipette jaugée, compléter en fiole jaugée"
            }
            Montage::Dissolution => {
                "Peser le solide, l'introduire dans la fiole jaugée avec un entonnoir"
            }
            Montage::Filtration => "Séparer un solide d'un liquide avec un papier-filtre",
            Montage::Decantation => "Deux liquides non miscibles se séparent dans l'ampoule",
            Montage::Reflux => {
                "Chauffer sans perte de matière : les vapeurs se condensent et retombent"
            }
            Montage::Distillation => {
                "Séparer les constituants d'un mélange par leur température d'ébullition"
            }
            Montage::SulfateCuivre => "Le sulfate de cuivre anhydre blanc bleuit en présence d'eau",
            Montage::EauDeChaux => "L'eau de chaux se trouble en présence de dioxyde de carbone",
            Montage::Flamme => "La couleur de la flamme révèle certains ions métalliques",
            Montage::Precipites => "Précipités colorés des ions cuivre, fer(II) et fer(III)",
        }
    }
    fn ratio(self) -> f32 {
        match self {
            Montage::Titrage => 0.74,
            Montage::Dilution => 0.62,
            Montage::Dissolution => 0.58,
            Montage::Filtration => 0.55,
            Montage::Decantation => 0.66,
            Montage::Reflux => 0.72,
            Montage::Distillation => 0.74,
            Montage::SulfateCuivre => 0.45,
            Montage::EauDeChaux => 0.52,
            Montage::Flamme => 0.5,
            Montage::Precipites => 0.56,
            Montage::Libre => 0.6,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub titre: String,
    pub montage: Montage,
    pub pieces: Vec<Piece>,
    pub legendes: bool,
    pub paillasse: bool,
    /// Hauteur de la scène rapportée à sa largeur.
    pub ratio: f32,
}

impl Default for Props {
    fn default() -> Self {
        Props::montage(Montage::Titrage)
    }
}

impl Props {
    pub fn montage(m: Montage) -> Props {
        let ratio = m.ratio();
        Props {
            titre: String::new(),
            montage: m,
            pieces: pieces_du_montage(m, ratio),
            legendes: true,
            paillasse: true,
            ratio,
        }
    }
    fn ratio_sain(&self) -> f32 {
        if self.ratio.is_finite() {
            self.ratio.clamp(0.3, 1.5)
        } else {
            0.6
        }
    }
    fn table(&self) -> f32 {
        table(self.ratio_sain())
    }
}

fn table(ratio: f32) -> f32 {
    ratio * LARGE - PAILLASSE
}

// ─────────────────────────────── Géométrie des pièces ───────────────────────────────

/// Géométrie d'une pièce dans son repère propre (ancrage en (0, 0), y vers le bas).
#[derive(Clone, Debug, Default)]
struct Geo {
    boite: [f32; 4],
    /// Liquide : abscisse de la poignée, y à niveau 0, y à niveau 1.
    liq: Option<(f32, f32, f32)>,
    bouche: Option<P>,
    pointe: Option<P>,
    robinet: Option<(P, f32)>,
    supports: Vec<P>,
    ancre_g: P,
    ancre_d: P,
    contenu: Option<P>,
    contenu2: Option<P>,
    /// Second point manipulable (sonde, bout du tube à dégagement).
    sonde: Option<P>,
    /// Sortie latérale (tête de distillation) et haut (réfrigérant).
    sortie: Option<P>,
    haut: Option<P>,
    /// Interface entre les deux phases (ampoule).
    interface: Option<f32>,
}

fn niv(p: &Piece) -> f32 {
    if p.niveau.is_finite() {
        p.niveau.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn val(p: &Piece) -> f32 {
    fini(p.valeur)
}

fn y_niveau(l: (f32, f32, f32), n: f32) -> f32 {
    l.1 + (l.2 - l.1) * n
}

fn yc_potence(p: &Piece) -> f32 {
    -60.0 - niv(p) * 420.0
}

/// Haut de la tige de la potence : un peu au-dessus de la pince.
fn haut_potence(p: &Piece) -> f32 {
    (yc_potence(p) - 110.0).min(-180.0)
}

fn h_elevateur(p: &Piece) -> f32 {
    40.0 + niv(p) * 160.0
}

fn y_thermo(v: f32) -> f32 {
    -30.0 - ((v.clamp(-10.0, 110.0) + 10.0) / 120.0) * 220.0
}

fn geo(p: &Piece) -> Geo {
    let mut g = Geo::default();
    match p.sorte {
        Sorte::Becher => {
            g.boite = [-65.0, -153.0, 65.0, 0.0];
            g.liq = Some((0.0, -2.0, -140.0));
            g.bouche = Some((0.0, -150.0));
            g.ancre_g = (-60.0, -95.0);
            g.ancre_d = (60.0, -95.0);
        }
        Sorte::Erlenmeyer => {
            g.boite = [-66.0, -173.0, 66.0, 0.0];
            g.liq = Some((0.0, -2.0, -115.0));
            g.bouche = Some((0.0, -170.0));
            g.ancre_g = (-36.0, -75.0);
            g.ancre_d = (36.0, -75.0);
        }
        Sorte::FioleJaugee => {
            g.boite = [-61.0, -251.0, 61.0, 0.0];
            g.liq = Some((0.0, -2.0, -205.0));
            g.bouche = Some((0.0, -250.0));
            g.ancre_g = (-9.0, -180.0);
            g.ancre_d = (9.0, -180.0);
        }
        Sorte::Eprouvette => {
            g.boite = [-44.0, -263.0, 44.0, 0.0];
            g.liq = Some((0.0, -12.0, -242.0));
            g.bouche = Some((0.0, -258.0));
            g.ancre_g = (-17.0, -200.0);
            g.ancre_d = (17.0, -200.0);
        }
        Sorte::Burette => {
            g.boite = [-215.0, -640.0, 30.0, 0.0];
            g.liq = Some((0.0, -320.0, -580.0));
            g.pointe = Some((0.0, -232.0));
            g.robinet = Some(((0.0, -272.0), 22.0));
            g.ancre_g = (-9.0, -540.0);
            g.ancre_d = (9.0, -540.0);
        }
        Sorte::Pipette => {
            g.boite = [-26.0, -400.0, 26.0, 0.0];
            g.liq = Some((0.0, -1.0, -285.0));
            g.pointe = Some((0.0, 0.0));
            g.ancre_g = (-15.0, -160.0);
            g.ancre_d = (15.0, -160.0);
        }
        Sorte::CompteGouttes => {
            g.boite = [-8.0, -130.0, 8.0, 0.0];
            g.liq = Some((0.0, -1.0, -80.0));
            g.pointe = Some((0.0, 0.0));
            g.robinet = Some(((0.0, -108.0), 18.0));
            g.ancre_g = (-7.0, -110.0);
            g.ancre_d = (7.0, -110.0);
        }
        Sorte::TubeEssai => {
            g.boite = [-19.0, -153.0, 19.0, 0.0];
            g.liq = Some((0.0, -2.0, -138.0));
            g.bouche = Some((0.0, -150.0));
            g.ancre_g = (-15.0, -120.0);
            g.ancre_d = (15.0, -120.0);
        }
        Sorte::PorteTubes => {
            g.boite = [-112.0, -110.0, 112.0, 0.0];
            g.supports = vec![(-81.0, -14.0), (-27.0, -14.0), (27.0, -14.0), (81.0, -14.0)];
            g.ancre_g = (-112.0, -60.0);
            g.ancre_d = (112.0, -60.0);
        }
        Sorte::Ampoule => {
            g.boite = [-265.0, -580.0, 60.0, 0.0];
            let l = (0.0, -240.0, -420.0);
            g.liq = Some(l);
            let yn = y_niveau(l, niv(p));
            let yi = -240.0 + (yn + 240.0) * val(p).clamp(0.05, 0.95);
            g.interface = Some(yi);
            g.contenu = Some((30.0, (yn + yi) / 2.0));
            g.contenu2 = Some((14.0, (yi - 240.0) / 2.0));
            g.pointe = Some((0.0, -158.0));
            g.robinet = Some(((0.0, -228.0), 22.0));
            g.ancre_g = (-9.0, -452.0);
            g.ancre_d = (9.0, -452.0);
        }
        Sorte::Entonnoir => {
            g.boite = [-62.0, -158.0, 62.0, 0.0];
            g.liq = Some((0.0, -90.0, -148.0));
            g.pointe = Some((0.0, 0.0));
            g.contenu = Some((10.0, -112.0));
            g.ancre_g = (-58.0, -150.0);
            g.ancre_d = (58.0, -150.0);
        }
        Sorte::Ballon => {
            g.boite = [-61.0, -183.0, 61.0, 0.0];
            g.liq = Some((0.0, -2.0, -112.0));
            g.bouche = Some((0.0, -180.0));
            g.ancre_g = (-56.0, -82.0);
            g.ancre_d = (56.0, -82.0);
        }
        Sorte::Refrigerant => {
            g.boite = [-19.0, -320.0, 66.0, 0.0];
            g.pointe = Some((0.0, 0.0));
            g.haut = Some((0.0, -320.0));
            g.contenu = Some((44.0, -52.0));
            g.contenu2 = Some((44.0, -268.0));
            g.ancre_g = (-18.0, -160.0);
            g.ancre_d = (18.0, -160.0);
        }
        Sorte::TeteDistillation => {
            g.boite = [-10.0, -120.0, 70.0, 0.0];
            g.bouche = Some((0.0, -118.0));
            g.pointe = Some((0.0, 0.0));
            g.sortie = Some((64.0, -49.0));
            g.ancre_g = (-9.0, -40.0);
            g.ancre_d = (9.0, -40.0);
        }
        Sorte::ChauffeBallon => {
            g.boite = [-82.0, -76.0, 82.0, 0.0];
            g.supports = vec![(0.0, -30.0)];
            g.robinet = Some(((58.0, -34.0), 16.0));
            g.ancre_g = (-82.0, -36.0);
            g.ancre_d = (82.0, -36.0);
        }
        Sorte::Agitateur => {
            g.boite = [-86.0, -56.0, 86.0, 0.0];
            g.supports = vec![(0.0, -56.0)];
            g.robinet = Some(((52.0, -25.0), 15.0));
            g.ancre_g = (-86.0, -25.0);
            g.ancre_d = (86.0, -25.0);
        }
        Sorte::Barreau => {
            g.boite = [-15.0, -9.0, 15.0, 1.0];
            g.ancre_g = (-14.0, -4.0);
            g.ancre_d = (14.0, -4.0);
        }
        Sorte::Thermometre => {
            g.boite = [-8.0, -298.0, 30.0, 0.0];
            g.liq = Some((0.0, -30.0, -250.0));
            g.pointe = Some((0.0, 0.0));
            g.ancre_g = (-5.0, -230.0);
            g.ancre_d = (5.0, -230.0);
        }
        Sorte::PhMetre => {
            let (x2, y2) = (fini(p.x2), fini(p.y2));
            g.boite = [
                (-60.0f32).min(x2 - 9.0),
                (-96.0f32).min(y2 - 236.0),
                60.0f32.max(x2 + 9.0),
                0.0f32.max(y2 + 1.0),
            ];
            g.sonde = Some((x2, y2));
            g.contenu = Some((x2 - 7.0, y2 - 120.0));
            g.ancre_g = (-60.0, -45.0);
            g.ancre_d = (60.0, -45.0);
        }
        Sorte::Cristallisoir => {
            g.boite = [-113.0, -75.0, 113.0, 0.0];
            g.liq = Some((0.0, -2.0, -64.0));
            g.bouche = Some((0.0, -72.0));
            g.ancre_g = (-108.0, -45.0);
            g.ancre_d = (108.0, -45.0);
        }
        Sorte::VerreMontre => {
            g.boite = [-65.0, -30.0, 65.0, 1.0];
            g.bouche = Some((0.0, -6.0));
            g.contenu = Some((0.0, -8.0 - niv(p) * 14.0));
            g.ancre_g = (-62.0, -12.0);
            g.ancre_d = (62.0, -12.0);
        }
        Sorte::Spatule => {
            g.boite = [-83.0, -14.0, 81.0, 4.0];
            g.contenu = Some((60.0, -8.0));
            g.ancre_g = (-70.0, -3.0);
            g.ancre_d = (70.0, -3.0);
        }
        Sorte::Balance => {
            g.boite = [-97.0, -64.0, 97.0, 0.0];
            g.supports = vec![(0.0, -64.0)];
            g.ancre_g = (-95.0, -26.0);
            g.ancre_d = (95.0, -26.0);
        }
        Sorte::BecBunsen => {
            g.boite = [-42.0, if p.ouvert { -262.0 } else { -152.0 }, 42.0, 0.0];
            g.robinet = Some(((0.0, -41.0), 16.0));
            if p.ouvert {
                g.contenu = Some((10.0, -205.0));
            }
            g.ancre_g = (-9.0, -100.0);
            g.ancre_d = (9.0, -100.0);
        }
        Sorte::TubeDegagement => {
            let (x2, y2) = (fini(p.x2), fini(p.y2));
            let yt = y2.min(0.0) - 70.0;
            g.boite = [
                x2.min(0.0) - 14.0,
                yt - 6.0,
                x2.max(0.0) + 14.0,
                y2.max(0.0) + 12.0,
            ];
            g.pointe = Some((0.0, 0.0));
            g.sonde = Some((x2, y2));
            g.robinet = Some(((x2, y2 - 22.0), 18.0));
            g.contenu = Some((x2 * 0.5, yt));
            g.ancre_g = (x2.min(0.0), yt + 30.0);
            g.ancre_d = (x2.max(0.0), yt + 30.0);
        }
        Sorte::Potence => {
            g.boite = [-75.0, haut_potence(p), 108.0, 0.0];
            g.liq = Some((0.0, -60.0, -480.0));
            g.ancre_g = (-5.0, haut_potence(p) + 40.0);
            g.ancre_d = (5.0, haut_potence(p) + 40.0);
        }
        Sorte::Elevateur => {
            let h = h_elevateur(p);
            g.boite = [-72.0, -h, 92.0, 0.0];
            g.liq = Some((0.0, -40.0, -200.0));
            g.supports = vec![(0.0, -h)];
            g.ancre_g = (-72.0, -h / 2.0);
            g.ancre_d = (72.0, -h / 2.0);
        }
    }
    if g.contenu.is_none() {
        if let Some(l) = g.liq {
            if p.sorte.a_liquide() && niv(p) > 0.02 {
                let yn = y_niveau(l, niv(p));
                g.contenu = Some((l.0 + 6.0, (l.1 + yn) / 2.0));
            }
        }
    }
    g
}

fn taille(p: &Piece) -> f32 {
    if p.taille.is_finite() {
        p.taille.clamp(0.2, 3.0)
    } else {
        1.0
    }
}

fn angle_de(p: &Piece) -> f32 {
    if p.angle.is_finite() {
        p.angle.clamp(-180.0, 180.0)
    } else {
        0.0
    }
}

/// Repère propre → scène.
fn monde(p: &Piece, l: P) -> P {
    let t = taille(p);
    let a = angle_de(p).to_radians();
    let (s, c) = a.sin_cos();
    (
        fini(p.x) + t * (l.0 * c - l.1 * s),
        fini(p.y) + t * (l.0 * s + l.1 * c),
    )
}

/// Scène → repère propre.
fn propre(p: &Piece, w: P) -> P {
    let t = taille(p);
    let a = angle_de(p).to_radians();
    let (s, c) = a.sin_cos();
    let (dx, dy) = ((w.0 - fini(p.x)) / t, (w.1 - fini(p.y)) / t);
    (dx * c + dy * s, -dx * s + dy * c)
}

/// Boîte de la pièce dans la scène.
fn boite_monde(p: &Piece, g: &Geo) -> [f32; 4] {
    let b = g.boite;
    let coins = [(b[0], b[1]), (b[2], b[1]), (b[0], b[3]), (b[2], b[3])].map(|c| monde(p, c));
    let mut r = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for c in coins {
        r[0] = r[0].min(c.0);
        r[1] = r[1].min(c.1);
        r[2] = r[2].max(c.0);
        r[3] = r[3].max(c.1);
    }
    r
}

fn prof(s: Sorte) -> f32 {
    match s {
        Sorte::Pipette => 40.0,
        Sorte::CompteGouttes => -24.0,
        Sorte::Entonnoir => 32.0,
        Sorte::Thermometre => 32.0,
        Sorte::Refrigerant => 12.0,
        Sorte::TeteDistillation => 14.0,
        Sorte::TubeDegagement => 4.0,
        _ => 0.0,
    }
}

// ─────────────────────────────── Aimantation ───────────────────────────────

fn deplacer_de(p: &mut Piece, d: P) {
    p.x = fini(p.x + d.0);
    p.y = fini(p.y + d.1);
}

/// Pièces portées par `k` (posées dessus, plongées dedans), de proche en proche.
fn portees(ps: &[Piece], k: usize) -> Vec<usize> {
    let mut res: Vec<usize> = Vec::new();
    let mut file = vec![k];
    while let Some(i) = file.pop() {
        let gi = geo(&ps[i]);
        for (j, pj) in ps.iter().enumerate() {
            if j == k || res.contains(&j) {
                continue;
            }
            let gj = geo(pj);
            let ancre = (fini(pj.x), fini(pj.y));
            let mut lie = pj.sorte.se_pose()
                && gi
                    .supports
                    .iter()
                    .any(|&s| dist(monde(&ps[i], s), ancre) < 2.0);
            if pj.sorte == Sorte::Barreau
                && gi.bouche.is_some()
                && dist(monde(&ps[i], (0.0, -3.0)), ancre) < 2.0
            {
                lie = true;
            }
            if let (Some(b), Some(t)) = (gi.bouche, gj.pointe) {
                if !matches!(pj.sorte, Sorte::Burette | Sorte::Ampoule) {
                    let m = monde(&ps[i], b);
                    if dist(monde(pj, t), (m.0, m.1 + prof(pj.sorte) * taille(pj))) < 2.0 {
                        lie = true;
                    }
                }
            }
            if let (Some(s), Some(h)) = (gi.sortie, gj.haut) {
                if dist(monde(&ps[i], s), monde(pj, h)) < 2.0 {
                    lie = true;
                }
            }
            if lie {
                res.push(j);
                file.push(j);
            }
        }
    }
    res
}

fn dist(a: P, b: P) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// Aimante la pièce `k` à une voisine si elle en est assez près. Renvoie le décalage appliqué.
fn aimanter(ps: &mut [Piece], k: usize) -> Option<P> {
    let seuil = 45.0;
    let g = geo(&ps[k]);
    let sorte = ps[k].sorte;
    // Pointe au-dessus ou dans une ouverture.
    if let Some(t) = g.pointe {
        let tw = monde(&ps[k], t);
        let mut best: Option<(f32, P)> = None;
        for (j, pj) in ps.iter().enumerate() {
            if j == k {
                continue;
            }
            let Some(b) = geo(pj).bouche else { continue };
            let m = monde(pj, b);
            if matches!(sorte, Sorte::Burette | Sorte::Ampoule) {
                let dy = m.1 - tw.1;
                if (tw.0 - m.0).abs() < 55.0 && dy > -10.0 && dy < 170.0 {
                    let d = (tw.0 - m.0).abs();
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, (m.0 - tw.0, 0.0)));
                    }
                }
            } else {
                if sorte == Sorte::TeteDistillation && pj.sorte != Sorte::Ballon {
                    continue;
                }
                if sorte == Sorte::Refrigerant
                    && !matches!(pj.sorte, Sorte::Ballon | Sorte::Erlenmeyer)
                {
                    continue;
                }
                let cible = (m.0, m.1 + prof(sorte) * taille(&ps[k]));
                let d = dist(tw, cible);
                if d < seuil && best.is_none_or(|b| d < b.0) {
                    best = Some((d, (cible.0 - tw.0, cible.1 - tw.1)));
                }
            }
        }
        if let Some((_, d)) = best {
            deplacer_de(&mut ps[k], d);
            return Some(d);
        }
    }
    // Haut du réfrigérant contre la sortie d'une tête de distillation.
    if let Some(h) = g.haut {
        let hw = monde(&ps[k], h);
        for j in 0..ps.len() {
            if j == k {
                continue;
            }
            if let Some(s) = geo(&ps[j]).sortie {
                let sw = monde(&ps[j], s);
                if dist(hw, sw) < seuil {
                    let d = (sw.0 - hw.0, sw.1 - hw.1);
                    deplacer_de(&mut ps[k], d);
                    return Some(d);
                }
            }
        }
    }
    let ancre = (fini(ps[k].x), fini(ps[k].y));
    // Posée sur un support.
    if sorte.se_pose() {
        let mut best: Option<(f32, P)> = None;
        for (j, pj) in ps.iter().enumerate() {
            if j == k {
                continue;
            }
            for &s in &geo(pj).supports {
                let sw = monde(pj, s);
                let d = dist(sw, ancre);
                if d < 40.0 && best.is_none_or(|b| d < b.0) {
                    best = Some((d, (sw.0 - ancre.0, sw.1 - ancre.1)));
                }
            }
        }
        if let Some((_, d)) = best {
            deplacer_de(&mut ps[k], d);
            return Some(d);
        }
    }
    // Barreau au fond d'un récipient.
    if sorte == Sorte::Barreau {
        for j in 0..ps.len() {
            if j == k || !ps[j].sorte.a_liquide() || geo(&ps[j]).bouche.is_none() {
                continue;
            }
            let f = monde(&ps[j], (0.0, -3.0));
            if dist(f, ancre) < 50.0 {
                let d = (f.0 - ancre.0, f.1 - ancre.1);
                deplacer_de(&mut ps[k], d);
                return Some(d);
            }
        }
    }
    // Récipient glissé sous une burette.
    if let Some(b) = g.bouche {
        let m = monde(&ps[k], b);
        for j in 0..ps.len() {
            if j == k || !matches!(ps[j].sorte, Sorte::Burette | Sorte::Ampoule) {
                continue;
            }
            if let Some(t) = geo(&ps[j]).pointe {
                let tw = monde(&ps[j], t);
                let dy = m.1 - tw.1;
                if (tw.0 - m.0).abs() < 55.0 && dy > -10.0 && dy < 170.0 {
                    let d = (tw.0 - m.0, 0.0);
                    deplacer_de(&mut ps[k], d);
                    return Some(d);
                }
            }
        }
    }
    None
}

/// Aimante le second point (sonde du pH-mètre, bout du tube à dégagement).
fn aimanter_sonde(ps: &mut [Piece], k: usize) {
    let Some(sd) = geo(&ps[k]).sonde else { return };
    let sw = monde(&ps[k], sd);
    for j in 0..ps.len() {
        if j == k || !ps[j].sorte.a_liquide() {
            continue;
        }
        let gj = geo(&ps[j]);
        let Some(b) = gj.bouche else { continue };
        let bm = boite_monde(&ps[j], &gj);
        let m = monde(&ps[j], b);
        let dedans =
            sw.0 > bm[0] - 20.0 && sw.0 < bm[2] + 20.0 && sw.1 > m.1 - 40.0 && sw.1 < bm[3] + 20.0;
        if dedans {
            let t = taille(&ps[j]);
            let cible = match ps[k].sorte {
                Sorte::PhMetre => (m.0 + 24.0 * t, bm[3] - 16.0 * t),
                _ => (m.0, (m.1 + bm[3]) / 2.0 + 10.0 * t),
            };
            let l = propre(&ps[k], cible);
            ps[k].x2 = fini(l.0);
            ps[k].y2 = fini(l.1);
            return;
        }
    }
}

// ─────────────────────────────── Montages prêts ───────────────────────────────

fn poser_sur(p: &mut Piece, support: &Piece, i: usize) {
    if let Some(&s) = geo(support).supports.get(i) {
        let w = monde(support, s);
        p.x = w.0;
        p.y = w.1;
    }
}

fn poser_pointe(p: &mut Piece, recipient: &Piece) {
    let (Some(t), Some(b)) = (geo(p).pointe, geo(recipient).bouche) else {
        return;
    };
    let m = monde(recipient, b);
    let tw = monde(p, t);
    let pr = if matches!(p.sorte, Sorte::Burette | Sorte::Ampoule) {
        0.0
    } else {
        prof(p.sorte) * taille(p)
    };
    p.x += m.0 - tw.0;
    if !matches!(p.sorte, Sorte::Burette | Sorte::Ampoule) {
        p.y += m.1 + pr - tw.1;
    }
}

fn pieces_du_montage(m: Montage, ratio: f32) -> Vec<Piece> {
    let t = table(ratio);
    let mut v: Vec<Piece> = Vec::new();
    match m {
        Montage::Libre => {}
        Montage::Titrage => {
            let ag = Piece::nouvelle(Sorte::Agitateur, 420.0, t);
            let mut be = Piece::nouvelle(Sorte::Becher, 0.0, 0.0).avec(|p| {
                p.niveau = 0.32;
                p.couleur = "#CFE6F3".into();
                p.contenu = "solution à titrer".into();
            });
            poser_sur(&mut be, &ag, 0);
            let ba = Piece::nouvelle(Sorte::Barreau, be.x, be.y - 3.0);
            let mut bu = Piece::nouvelle(Sorte::Burette, 0.0, t).avec(|p| {
                p.niveau = 0.86;
                p.couleur = "#F3B38A".into();
                p.contenu = "solution titrante".into();
            });
            poser_pointe(&mut bu, &be);
            let ph = Piece::nouvelle(Sorte::PhMetre, 700.0, t).avec(|p| {
                p.valeur = 4.76;
                p.x2 = be.x + 24.0 - 700.0;
                p.y2 = be.y - 16.0 - t;
                p.etiquette = "pH-mètre".into();
                p.contenu = "sonde pH-métrique".into();
            });
            v.extend([ag, be, ba, bu, ph]);
        }
        Montage::Dilution => {
            let be = Piece::nouvelle(Sorte::Becher, 200.0, t).avec(|p| {
                p.niveau = 0.55;
                p.couleur = "#E7A44A".into();
                p.contenu = "solution mère".into();
            });
            let fi = Piece::nouvelle(Sorte::FioleJaugee, 600.0, t).avec(|p| {
                p.niveau = 0.22;
                p.couleur = "#F6DDB5".into();
                p.contenu = "solution fille".into();
            });
            let mut pi = Piece::nouvelle(Sorte::Pipette, 0.0, 0.0).avec(|p| {
                p.taille = 0.85;
                p.niveau = 1.0;
                p.couleur = "#E7A44A".into();
                p.etiquette = "pipette jaugée et poire".into();
            });
            poser_pointe(&mut pi, &fi);
            v.extend([be, fi, pi]);
        }
        Montage::Dissolution => {
            let ba = Piece::nouvelle(Sorte::Balance, 220.0, t).avec(|p| p.valeur = 2.50);
            let mut vm = Piece::nouvelle(Sorte::VerreMontre, 0.0, 0.0).avec(|p| {
                p.niveau = 0.55;
                p.couleur = "#3A78C9".into();
                p.contenu = "solide pesé".into();
            });
            poser_sur(&mut vm, &ba, 0);
            let sp = Piece::nouvelle(Sorte::Spatule, 400.0, t - 210.0).avec(|p| {
                p.niveau = 0.4;
                p.couleur = "#3A78C9".into();
            });
            let fi = Piece::nouvelle(Sorte::FioleJaugee, 680.0, t).avec(|p| {
                p.niveau = 0.3;
                p.couleur = "#BFD8F2".into();
            });
            let mut en = Piece::nouvelle(Sorte::Entonnoir, 0.0, 0.0).avec(|p| {
                p.taille = 0.8;
                p.etiquette = "entonnoir".into();
            });
            poser_pointe(&mut en, &fi);
            v.extend([ba, vm, sp, fi, en]);
        }
        Montage::Filtration => {
            let er = Piece::nouvelle(Sorte::Erlenmeyer, 500.0, t).avec(|p| {
                p.niveau = 0.22;
                p.couleur = "#CFE6F3".into();
                p.contenu = "filtrat".into();
            });
            let mut en = Piece::nouvelle(Sorte::Entonnoir, 0.0, 0.0).avec(|p| {
                p.niveau = 0.55;
                p.couleur = "#B89B6E".into();
                p.ouvert = true;
                p.contenu = "papier-filtre".into();
            });
            poser_pointe(&mut en, &er);
            let po = Piece::nouvelle(Sorte::Potence, 500.0 - 106.0, t).avec(|p| {
                p.niveau = ((t - (en.y - 130.0) - 60.0) / 420.0).clamp(0.0, 1.0);
                p.etiquette = String::new();
            });
            let be = Piece::nouvelle(Sorte::Becher, 780.0, t).avec(|p| {
                p.niveau = 0.3;
                p.couleur = "#B89B6E".into();
                p.contenu = "mélange à filtrer".into();
            });
            v.extend([po, er, en, be]);
        }
        Montage::Decantation => {
            let be = Piece::nouvelle(Sorte::Becher, 520.0, t).avec(|p| {
                p.niveau = 0.12;
                p.couleur = "#86BFEA".into();
            });
            let mut am = Piece::nouvelle(Sorte::Ampoule, 0.0, t);
            poser_pointe(&mut am, &be);
            v.extend([am, be]);
        }
        Montage::Reflux => {
            let ch = Piece::nouvelle(Sorte::ChauffeBallon, 480.0, t);
            let mut bal = Piece::nouvelle(Sorte::Ballon, 0.0, 0.0)
                .avec(|p| p.contenu = "mélange réactionnel et pierre ponce".into());
            poser_sur(&mut bal, &ch, 0);
            let mut re = Piece::nouvelle(Sorte::Refrigerant, 0.0, 0.0)
                .avec(|p| p.etiquette = "réfrigérant à eau".into());
            poser_pointe(&mut re, &bal);
            let po = Piece::nouvelle(Sorte::Potence, re.x - 18.0 - 102.0, t).avec(|p| {
                p.niveau = ((t - (re.y - 170.0) - 60.0) / 420.0).clamp(0.0, 1.0);
                p.etiquette = String::new();
            });
            v.extend([po, ch, bal, re]);
        }
        Montage::Distillation => {
            let el = Piece::nouvelle(Sorte::Elevateur, 220.0, t).avec(|p| {
                p.niveau = 0.55;
                p.etiquette = String::new();
            });
            let mut ch = Piece::nouvelle(Sorte::ChauffeBallon, 0.0, 0.0);
            poser_sur(&mut ch, &el, 0);
            let mut bal = Piece::nouvelle(Sorte::Ballon, 0.0, 0.0)
                .avec(|p| p.contenu = "mélange à distiller".into());
            poser_sur(&mut bal, &ch, 0);
            let mut te = Piece::nouvelle(Sorte::TeteDistillation, 0.0, 0.0);
            poser_pointe(&mut te, &bal);
            let mut th = Piece::nouvelle(Sorte::Thermometre, 0.0, 0.0).avec(|p| {
                p.valeur = 78.0;
                p.taille = 0.8;
            });
            poser_pointe(&mut th, &te);
            let mut re = Piece::nouvelle(Sorte::Refrigerant, 0.0, 0.0).avec(|p| {
                p.angle = -70.0;
                p.taille = 1.15;
                p.ouvert = true;
                p.couleur = "#E8C07A".into();
                p.etiquette = "réfrigérant droit".into();
            });
            let s = monde(&te, (64.0, -49.0));
            let h = monde(&re, (0.0, -320.0));
            re.x += s.0 - h.0;
            re.y += s.1 - h.1;
            let bout = monde(&re, (0.0, 0.0));
            let er = Piece::nouvelle(Sorte::Erlenmeyer, bout.0, t).avec(|p| {
                p.taille = 1.0;
                p.niveau = 0.15;
                p.couleur = "#F3E3B8".into();
                p.contenu = "distillat".into();
            });
            v.extend([el, ch, bal, te, th, re, er]);
        }
        Montage::SulfateCuivre => {
            let v1 = Piece::nouvelle(Sorte::VerreMontre, 280.0, t).avec(|p| {
                p.taille = 1.6;
                p.niveau = 0.6;
                p.couleur = "#F4F2EE".into();
                p.etiquette = "sulfate de cuivre anhydre (blanc)".into();
            });
            let v2 = Piece::nouvelle(Sorte::VerreMontre, 680.0, t).avec(|p| {
                p.taille = 1.6;
                p.niveau = 0.6;
                p.couleur = "#2F7FD1".into();
                p.etiquette = "bleu : présence d'eau".into();
            });
            let mut cg = Piece::nouvelle(Sorte::CompteGouttes, 0.0, 0.0).avec(|p| {
                p.taille = 1.6;
                p.niveau = 0.5;
                p.ouvert = true;
                p.couleur = "#CFE6F3".into();
                p.etiquette = "liquide testé".into();
            });
            poser_pointe(&mut cg, &v2);
            v.extend([v1, v2, cg]);
        }
        Montage::EauDeChaux => {
            let pt = Piece::nouvelle(Sorte::PorteTubes, 500.0, t).avec(|p| {
                p.etiquette = String::new();
                p.taille = 1.6;
            });
            let mut t1 = Piece::nouvelle(Sorte::TubeEssai, 0.0, 0.0).avec(|p| {
                p.taille = 1.6;
                p.niveau = 0.35;
                p.couleur = "#D9EEF7".into();
                p.contenu = "réaction produisant un gaz".into();
                p.etiquette = String::new();
            });
            poser_sur(&mut t1, &pt, 0);
            let mut t2 = Piece::nouvelle(Sorte::TubeEssai, 0.0, 0.0).avec(|p| {
                p.taille = 1.6;
                p.niveau = 0.45;
                p.couleur = "#D3D7DB".into();
                p.contenu = "eau de chaux troublée".into();
                p.etiquette = String::new();
            });
            poser_sur(&mut t2, &pt, 3);
            let mut td = Piece::nouvelle(Sorte::TubeDegagement, 0.0, 0.0).avec(|p| p.taille = 1.6);
            poser_pointe(&mut td, &t1);
            let b2 = monde(&t2, (0.0, -150.0));
            let l = propre(&td, (b2.0, b2.1 + 150.0));
            td.x2 = l.0;
            td.y2 = l.1;
            v.extend([pt, t1, t2, td]);
        }
        Montage::Flamme => {
            let bb = Piece::nouvelle(Sorte::BecBunsen, 300.0, t).avec(|p| {
                p.taille = 1.5;
                p.couleur = "#F5B320".into();
                p.contenu = "flamme jaune-orangé : ions sodium".into();
            });
            let b2 = Piece::nouvelle(Sorte::BecBunsen, 700.0, t).avec(|p| {
                p.taille = 1.5;
                p.couleur = "#3FBF6A".into();
                p.etiquette = String::new();
                p.contenu = "flamme verte : ions cuivre".into();
            });
            v.extend([bb, b2]);
        }
        Montage::Precipites => {
            let pt = Piece::nouvelle(Sorte::PorteTubes, 500.0, t).avec(|p| {
                p.etiquette = String::new();
                p.taille = 1.6;
            });
            let teintes = [
                ("#BFE0F5", "#2F86D6", "Cu²⁺ : précipité bleu"),
                ("#DCEFD9", "#5E9E50", "Fe²⁺ : précipité vert"),
                ("#F7E6C8", "#B8642A", "Fe³⁺ : précipité rouille"),
            ];
            v.push(pt.clone());
            for (i, (c, c2, txt)) in teintes.iter().enumerate() {
                let mut tu = Piece::nouvelle(Sorte::TubeEssai, 0.0, 0.0).avec(|p| {
                    p.taille = 1.6;
                    p.niveau = 0.4;
                    p.couleur = (*c).into();
                    p.couleur2 = (*c2).into();
                    p.valeur = 0.35;
                    p.etiquette = String::new();
                    p.contenu = (*txt).into();
                });
                poser_sur(&mut tu, &pt, i);
                v.push(tu);
            }
            let mut cg = Piece::nouvelle(Sorte::CompteGouttes, 0.0, 0.0).avec(|p| {
                p.taille = 1.6;
                p.niveau = 0.6;
                p.ouvert = true;
                p.couleur = "#F2F4F5".into();
                p.etiquette = "soude (hydroxyde de sodium)".into();
            });
            let haut = monde(&v[1], (0.0, -150.0));
            cg.x = haut.0;
            cg.y = haut.1 - 40.0;
            v.push(cg);
        }
    }
    v
}

// ─────────────────────────────── Dessin des pièces ───────────────────────────────

fn couleur_ok(s: &str, defaut: &str) -> String {
    let t = s.trim();
    if t.len() == 7 && t.starts_with('#') && t[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        t.to_uppercase()
    } else {
        defaut.into()
    }
}

fn rgb(s: &str) -> Option<[u8; 3]> {
    let t = s.trim();
    if t.len() != 7 || !t.starts_with('#') {
        return None;
    }
    let v = |i: usize| u8::from_str_radix(&t[i..i + 2], 16).ok();
    Some([v(1)?, v(3)?, v(5)?])
}

fn assombrir(s: &str, f: f32) -> String {
    let c = rgb(s).unwrap_or([120, 120, 120]);
    let m = |x: u8| ((x as f32) * (1.0 - f)).clamp(0.0, 255.0) as u8;
    format!("#{:02X}{:02X}{:02X}", m(c[0]), m(c[1]), m(c[2]))
}

/// Pinceau dans le repère propre d'une pièce ; `e` = un pixel en unités propres.
struct Pn<'a> {
    o: &'a mut String,
    e: f32,
    id: usize,
}

impl Pn<'_> {
    fn verre(&mut self, d: &str) {
        let _ = write!(
            self.o,
            r#"<path d="{d}" fill="{VERRE_FOND}" fill-opacity="0.55" stroke="{VERRE}" stroke-width="{:.3}" stroke-linejoin="round" stroke-linecap="round"/>"#,
            1.5 * self.e
        );
    }
    fn contour(&mut self, d: &str) {
        let _ = write!(
            self.o,
            r#"<path d="{d}" fill="none" stroke="{VERRE}" stroke-width="{:.3}" stroke-linejoin="round" stroke-linecap="round"/>"#,
            1.6 * self.e
        );
    }
    fn plein(&mut self, d: &str, fond: &str, trait_: &str, px: f32) {
        let _ = write!(
            self.o,
            r#"<path d="{d}" fill="{fond}" stroke="{trait_}" stroke-width="{:.3}" stroke-linejoin="round"/>"#,
            px * self.e
        );
    }
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, rx: f32, fond: &str, trait_: &str) {
        let _ = write!(
            self.o,
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{rx:.2}" fill="{fond}" stroke="{trait_}" stroke-width="{:.3}"/>"#,
            x0.min(x1),
            y0.min(y1),
            (x1 - x0).abs().max(0.1),
            (y1 - y0).abs().max(0.1),
            self.e
        );
    }
    fn rond(&mut self, cx: f32, cy: f32, r: f32, fond: &str, trait_: &str) {
        let _ = write!(
            self.o,
            r#"<circle cx="{cx:.2}" cy="{cy:.2}" r="{:.2}" fill="{fond}" stroke="{trait_}" stroke-width="{:.3}"/>"#,
            r.max(0.1),
            self.e
        );
    }
    fn ligne(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, c: &str, px: f32) {
        let _ = write!(
            self.o,
            r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="{c}" stroke-width="{:.3}" stroke-linecap="round"/>"#,
            px * self.e
        );
    }
    fn reflet(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        let _ = write!(
            self.o,
            r##"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="#FFFFFF" stroke-opacity="0.85" stroke-width="{:.3}" stroke-linecap="round"/>"##,
            2.6 * self.e
        );
    }
    fn txt(&mut self, x: f32, y: f32, taille: f32, c: &str, ancre: &str, gras: bool, t: &str) {
        self.o.push_str(&texte(x, y, taille, c, ancre, gras, t));
    }
    /// Tube de verre épais le long d'un chemin.
    fn tube(&mut self, d: &str, ep: f32) {
        let _ = write!(
            self.o,
            r#"<path d="{d}" fill="none" stroke="{VERRE}" stroke-width="{:.3}" stroke-linejoin="round"/><path d="{d}" fill="none" stroke="{VERRE_FOND}" stroke-width="{:.3}" stroke-linejoin="round"/>"#,
            ep,
            (ep - 3.2 * self.e).max(0.5)
        );
    }
    /// Liquide découpé par l'intérieur `int`, du fond `yf` jusqu'au niveau `yn`.
    fn liquide(
        &mut self,
        suffixe: &str,
        int: &str,
        x0: f32,
        x1: f32,
        yf: f32,
        yn: f32,
        couleur: &str,
    ) {
        if yn >= yf - 0.05 {
            return;
        }
        let id = format!("verrerie-c{}{suffixe}", self.id);
        let sombre = assombrir(couleur, 0.28);
        let _ = write!(
            self.o,
            r#"<clipPath id="{id}"><path d="{int}"/></clipPath><g clip-path="url(#{id})"><rect x="{x0:.2}" y="{yn:.2}" width="{:.2}" height="{:.2}" fill="{couleur}" fill-opacity="0.8"/><line x1="{x0:.2}" y1="{yn:.2}" x2="{x1:.2}" y2="{yn:.2}" stroke="{sombre}" stroke-width="{:.3}"/></g>"#,
            (x1 - x0).max(0.1),
            (yf - yn).max(0.1),
            1.4 * self.e
        );
    }
}

fn goutte(o: &mut String, x: f32, y: f32, r: f32, couleur: &str, opacite: f32) {
    let _ = write!(
        o,
        r#"<path d="M{x:.2} {:.2} C{:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} C{:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} Z" fill="{couleur}" fill-opacity="{opacite:.2}" stroke="{}" stroke-width="{:.2}"/>"#,
        y - r * 1.6,
        x + r * 0.8,
        y - r * 0.4,
        x + r,
        y + r * 0.9,
        y + r,
        x - r,
        y + r * 0.9,
        x - r * 0.8,
        y - r * 0.4,
        y - r * 1.6,
        assombrir(couleur, 0.3),
        (r * 0.18).max(0.4)
    );
}

fn robinet(pn: &mut Pn, y: f32, ouvert: bool) {
    let _ = write!(
        pn.o,
        r#"<ellipse cx="0" cy="{y:.2}" rx="9" ry="7" fill="{VERRE_FOND}" stroke="{VERRE}" stroke-width="{:.3}"/>"#,
        1.4 * pn.e
    );
    if ouvert {
        pn.rect(-2.6, y - 13.0, 2.6, y + 13.0, 1.5, "#2F6FB0", "#1D4C7D");
        pn.rond(0.0, y - 15.0, 4.0, "#2F6FB0", "#1D4C7D");
    } else {
        pn.rect(-17.0, y - 2.6, 17.0, y + 2.6, 1.5, "#2F6FB0", "#1D4C7D");
        pn.rond(19.0, y, 4.0, "#2F6FB0", "#1D4C7D");
    }
}

/// Dessine la pièce `p` dans son repère propre.
fn dessiner(pn: &mut Pn, p: &Piece, g: &Geo) {
    let n = niv(p);
    let c = couleur_ok(&p.couleur, "#8CC8EA");
    let e = pn.e;
    match p.sorte {
        Sorte::Becher => {
            let int = "M-58 -147 L-58 -6 Q-58 -2 -54 -2 L54 -2 Q58 -2 58 -6 L58 -147 Z";
            pn.verre("M-60 -147 L-60 -6 Q-60 0 -54 0 L54 0 Q60 0 60 -6 L60 -147 Z");
            let l = g.liq.unwrap_or((0.0, -2.0, -140.0));
            pn.liquide("", int, -60.0, 60.0, -2.0, y_niveau(l, n), &c);
            for j in 1..=4 {
                let y = -2.0 - j as f32 * 27.6;
                pn.ligne(-58.0, y, -46.0, y, VERRE, 1.1);
                pn.txt(
                    -43.0,
                    y + 3.0,
                    8.5,
                    VERRE,
                    "start",
                    false,
                    &format!("{}", j * 50),
                );
            }
            pn.txt(-43.0, -132.0, 7.5, VERRE, "start", false, "mL");
            pn.contour(
                "M-64 -152 L-60 -147 L-60 -6 Q-60 0 -54 0 L54 0 Q60 0 60 -6 L60 -147 L64 -152",
            );
            pn.reflet(48.0, -128.0, 48.0, -20.0);
        }
        Sorte::Erlenmeyer => {
            let int = "M-16 -168 L-16 -122 L-61 -10 Q-64 -2 -56 -2 L56 -2 Q64 -2 61 -10 L16 -122 L16 -168 Z";
            pn.verre(
                "M-18 -168 L-18 -122 L-64 -9 Q-68 0 -58 0 L58 0 Q68 0 64 -9 L18 -122 L18 -168 Z",
            );
            let l = g.liq.unwrap_or((0.0, -2.0, -115.0));
            pn.liquide("", int, -66.0, 66.0, -2.0, y_niveau(l, n), &c);
            for (j, y) in [-32.0f32, -58.0, -84.0].iter().enumerate() {
                pn.ligne(-7.0, *y, 7.0, *y, VERRE, 1.1);
                pn.txt(
                    10.0,
                    y + 3.0,
                    8.0,
                    VERRE,
                    "start",
                    false,
                    &format!("{}", (j + 1) * 50),
                );
            }
            pn.contour("M-21 -172 L-18 -168 L-18 -122 L-64 -9 Q-68 0 -58 0 L58 0 Q68 0 64 -9 L18 -122 L18 -168 L21 -172");
            pn.reflet(44.0, -30.0, 22.0, -100.0);
        }
        Sorte::FioleJaugee => {
            let int = "M-7 -250 L-7 -120 C-7 -102 -58 -97 -58 -52 Q-58 -2 -40 -2 L40 -2 Q58 -2 58 -52 C58 -97 7 -102 7 -120 L7 -250 Z";
            let ext = "M-9 -250 L-9 -120 C-9 -104 -60 -98 -60 -52 Q-60 0 -40 0 L40 0 Q60 0 60 -52 C60 -98 9 -104 9 -120 L9 -250";
            pn.verre(&format!("{ext} Z"));
            let l = g.liq.unwrap_or((0.0, -2.0, -205.0));
            pn.liquide("", int, -60.0, 60.0, -2.0, y_niveau(l, n), &c);
            let _ = write!(
                pn.o,
                r#"<path d="M-11 -205 Q0 -209 11 -205" fill="none" stroke="{ENCRE}" stroke-opacity="0.45" stroke-width="{:.3}"/><path d="M-11 -205 Q0 -201 11 -205" fill="none" stroke="{ENCRE}" stroke-width="{:.3}"/>"#,
                1.2 * e,
                1.6 * e
            );
            pn.txt(0.0, -30.0, 11.0, VERRE, "middle", true, "100 mL");
            pn.contour(ext);
            pn.reflet(44.0, -78.0, 50.0, -40.0);
        }
        Sorte::Eprouvette => {
            pn.verre("M-44 0 L44 0 L36 -10 L-36 -10 Z");
            let int = "M-15 -256 L-15 -12 L15 -12 L15 -256 Z";
            pn.verre("M-17 -256 L-17 -10 L17 -10 L17 -256 Z");
            let l = g.liq.unwrap_or((0.0, -12.0, -242.0));
            pn.liquide("", int, -17.0, 17.0, -12.0, y_niveau(l, n), &c);
            for j in 1..=20 {
                let y = -12.0 - j as f32 * 11.5;
                let long = j % 2 == 0;
                pn.ligne(-15.0, y, if long { -4.0 } else { -9.0 }, y, VERRE, 1.0);
                if j % 4 == 0 {
                    pn.txt(
                        -1.0,
                        y + 3.0,
                        8.0,
                        VERRE,
                        "start",
                        false,
                        &format!("{}", j * 5),
                    );
                }
            }
            pn.contour("M-22 -262 L-17 -256 L-17 -10 M17 -10 L17 -256 L21 -261");
            pn.reflet(11.0, -240.0, 11.0, -30.0);
        }
        Sorte::Burette => {
            pn.rect(-215.0, -14.0, -85.0, 0.0, 4.0, METAL_SOMBRE, "#3E434A");
            pn.rect(-154.0, -640.0, -146.0, -14.0, 2.0, METAL, "#6E767F");
            pn.rect(-140.0, -473.0, -12.0, -467.0, 1.5, "#8D959E", "#5E646B");
            pn.rect(-160.0, -480.0, -140.0, -460.0, 2.0, "#4B5158", "#2E3237");
            let int =
                "M-7 -606 L-7 -300 L-3.5 -289 L-3.5 -282 L3.5 -282 L3.5 -289 L7 -300 L7 -606 Z";
            pn.verre("M-9 -606 L-9 -300 L-5 -288 L-5 -282 L5 -282 L5 -288 L9 -300 L9 -606 Z");
            let l = g.liq.unwrap_or((0.0, -320.0, -580.0));
            pn.liquide("", int, -9.0, 9.0, -282.0, y_niveau(l, n), &c);
            for v in 0..=25 {
                let y = -580.0 + v as f32 * 10.4;
                let long = v % 5 == 0;
                pn.ligne(7.0, y, if long { -2.0 } else { 3.0 }, y, VERRE, 0.9);
                if long {
                    pn.txt(13.0, y + 3.5, 10.0, VERRE, "start", false, &format!("{v}"));
                }
            }
            pn.txt(13.0, -594.0, 8.0, VERRE, "start", false, "mL");
            pn.contour("M-11 -612 L-9 -606 L-9 -300 L-5 -288 L-5 -282 M5 -282 L5 -288 L9 -300 L9 -606 L11 -612");
            // Pince devant le tube.
            pn.rect(-15.0, -478.0, -9.0, -462.0, 1.5, "#4B5158", "#2E3237");
            pn.rect(9.0, -478.0, 15.0, -462.0, 1.5, "#4B5158", "#2E3237");
            pn.verre("M-4 -265 L-4 -258 L-1.6 -232 L1.6 -232 L4 -258 L4 -265 Z");
            if n > 0.0 {
                pn.rect(-2.2, -265.0, 2.2, -240.0, 0.0, &c, "none");
            }
            robinet(pn, -272.0, p.ouvert);
        }
        Sorte::Pipette => {
            let int = "M-0.8 -1 L-2.2 -14 L-2.2 -118 C-2.2 -125 -13.5 -129 -13.5 -160 C-13.5 -191 -2.2 -195 -2.2 -202 L-2.2 -330 L2.2 -330 L2.2 -202 C2.2 -195 13.5 -191 13.5 -160 C13.5 -129 2.2 -125 2.2 -118 L2.2 -14 L0.8 -1 Z";
            let ext = "M-1.4 0 L-3.5 -14 L-3.5 -118 C-3.5 -124 -15 -128 -15 -160 C-15 -192 -3.5 -196 -3.5 -202 L-3.5 -330 L3.5 -330 L3.5 -202 C3.5 -196 15 -192 15 -160 C15 -128 3.5 -124 3.5 -118 L3.5 -14 L1.4 0 Z";
            pn.verre(ext);
            let l = g.liq.unwrap_or((0.0, -1.0, -285.0));
            pn.liquide("", int, -15.0, 15.0, 0.0, y_niveau(l, n), &c);
            pn.ligne(-7.0, -285.0, 7.0, -285.0, ENCRE, 1.5);
            pn.txt(0.0, -156.0, 7.0, VERRE, "middle", true, "10 mL");
            pn.contour(ext);
            pn.rect(-6.0, -352.0, 6.0, -326.0, 2.0, "#B8322E", "#7E1D1A");
            pn.rond(0.0, -376.0, 25.0, "#D23B35", "#8E1F1B");
            let _ = write!(
                pn.o,
                r##"<ellipse cx="-8" cy="-386" rx="7" ry="10" fill="#FFFFFF" fill-opacity="0.25"/>"##
            );
            for (x, y) in [(0.0, -392.0), (-12.0, -366.0), (12.0, -366.0)] {
                pn.rond(x, y, 3.6, "#6E1512", "#4A0D0B");
            }
        }
        Sorte::CompteGouttes => {
            let ext = "M-1.5 0 L-5 -24 L-5 -88 L5 -88 L5 -24 L1.5 0 Z";
            pn.verre(ext);
            let l = g.liq.unwrap_or((0.0, -1.0, -80.0));
            pn.liquide(
                "",
                "M-0.8 -1 L-3.8 -24 L-3.8 -88 L3.8 -88 L3.8 -24 L0.8 -1 Z",
                -5.0,
                5.0,
                0.0,
                y_niveau(l, n),
                &c,
            );
            pn.contour(ext);
            pn.plein(
                "M-7 -86 L7 -86 L7 -102 Q7 -128 0 -128 Q-7 -128 -7 -102 Z",
                "#2E2B29",
                "#141210",
                1.0,
            );
            pn.reflet(-3.0, -120.0, -3.0, -100.0);
        }
        Sorte::TubeEssai => {
            let int = "M-13 -147 L-13 -15 A13 13 0 0 0 13 -15 L13 -147 Z";
            pn.verre("M-15 -147 L-15 -15 A15 15 0 0 0 15 -15 L15 -147 Z");
            let l = g.liq.unwrap_or((0.0, -2.0, -138.0));
            let yn = y_niveau(l, n);
            pn.liquide("", int, -15.0, 15.0, -2.0, yn, &c);
            let c2 = p.couleur2.trim();
            if !c2.is_empty() && val(p) > 0.0 {
                let c2 = couleur_ok(c2, "#2F86D6");
                let yp = -2.0 + (yn + 2.0) * val(p).clamp(0.0, 1.0);
                pn.liquide("p", int, -15.0, 15.0, -2.0, yp, &c2);
                for k in 0..7 {
                    let x = -9.0 + (k as f32 * 7.3) % 18.0;
                    let y = yp - 4.0 - (k as f32 * 5.7) % 12.0;
                    if y > yn + 2.0 {
                        pn.rond(x, y, 1.6, &c2, "none");
                    }
                }
            }
            pn.contour("M-18 -152 L-15 -147 L-15 -15 A15 15 0 0 0 15 -15 L15 -147 L18 -152");
            pn.reflet(9.0, -135.0, 9.0, -25.0);
        }
        Sorte::PorteTubes => {
            let bois = "#C99A5B";
            let bord = "#8E6532";
            pn.rect(-108.0, -110.0, -96.0, 0.0, 2.0, bois, bord);
            pn.rect(96.0, -110.0, 108.0, 0.0, 2.0, bois, bord);
            pn.rect(-112.0, -14.0, 112.0, -4.0, 2.0, bois, bord);
            pn.rect(-112.0, -110.0, 112.0, -98.0, 2.0, bois, bord);
            for x in [-81.0, -27.0, 27.0, 81.0] {
                let _ = write!(
                    pn.o,
                    r##"<ellipse cx="{x}" cy="-104" rx="16" ry="3.5" fill="#5A3E22"/>"##
                );
            }
        }
        Sorte::Ampoule => {
            pn.rect(-265.0, -14.0, -125.0, 0.0, 4.0, METAL_SOMBRE, "#3E434A");
            pn.rect(-199.0, -580.0, -191.0, -14.0, 2.0, METAL, "#6E767F");
            pn.rect(-185.0, -333.0, -48.0, -327.0, 1.5, "#8D959E", "#5E646B");
            pn.rect(-205.0, -340.0, -185.0, -320.0, 2.0, "#4B5158", "#2E3237");
            let _ = write!(
                pn.o,
                r##"<path d="M-48 -330 A48 8 0 0 1 48 -330" fill="none" stroke="#59616A" stroke-width="3.5"/>"##
            );
            let ext = "M-9 -464 L-9 -442 C-9 -428 -56 -424 -56 -372 C-56 -326 -18 -280 -6 -246 L-6 -238 L6 -238 L6 -246 C18 -280 56 -326 56 -372 C56 -424 9 -428 9 -442 L9 -464 Z";
            let int = "M-7 -464 L-7 -442 C-7 -426 -54 -422 -54 -372 C-54 -327 -16 -281 -4 -246 L-4 -238 L4 -238 L4 -246 C16 -281 54 -327 54 -372 C54 -422 7 -426 7 -442 L7 -464 Z";
            pn.verre(ext);
            let l = g.liq.unwrap_or((0.0, -240.0, -420.0));
            let yn = y_niveau(l, n);
            let yi = g.interface.unwrap_or(-240.0);
            let c2 = couleur_ok(&p.couleur2, "#F2D37A");
            pn.liquide("h", int, -56.0, 56.0, -238.0, yn, &c2);
            pn.liquide("b", int, -56.0, 56.0, -238.0, yi, &c);
            pn.contour(ext);
            pn.rect(-10.0, -482.0, 10.0, -464.0, 2.0, "#3A6EA5", "#244A73");
            pn.reflet(38.0, -400.0, 44.0, -360.0);
            let _ = write!(
                pn.o,
                r##"<path d="M-48 -330 A48 8 0 0 0 48 -330" fill="none" stroke="#59616A" stroke-width="3.5"/>"##
            );
            pn.verre("M-3 -218 L-3 -170 L-1.2 -158 L1.2 -158 L3 -170 L3 -218 Z");
            robinet(pn, -228.0, p.ouvert);
        }
        Sorte::Entonnoir => {
            pn.verre("M-4 -74 L-4 -4 L-1.5 0 L4 -3 L4 -74 Z");
            pn.verre("M-58 -150 L-4 -74 L4 -74 L58 -150 Z");
            if p.ouvert {
                pn.plein("M-50 -156 L0 -84 L50 -156 Z", "#FFFFFF", "#B8B2A8", 1.0);
            }
            let l = g.liq.unwrap_or((0.0, -90.0, -148.0));
            pn.liquide(
                "",
                "M-48 -154 L0 -86 L48 -154 Z",
                -50.0,
                50.0,
                -86.0,
                y_niveau(l, n),
                &c,
            );
            if p.ouvert {
                let _ = write!(
                    pn.o,
                    r##"<path d="M0 -84 L-9 -156 M0 -84 L15 -156" fill="none" stroke="#B8B2A8" stroke-width="{:.3}" stroke-dasharray="{:.2} {:.2}"/>"##,
                    e,
                    4.0 * e,
                    3.0 * e
                );
            }
            pn.contour("M-62 -154 L-58 -150 L-4 -74 L-4 -4 L-1.5 0 M4 -3 L4 -74 L58 -150 L62 -154");
        }
        Sorte::Ballon => {
            let ext = "M-12 -178 L-12 -118.8 A60 60 0 1 0 12 -118.8 L12 -178";
            let int = "M-10 -178 L-10 -117.13 A58 58 0 1 0 10 -117.13 L10 -178 Z";
            pn.verre(&format!("{ext} Z"));
            let l = g.liq.unwrap_or((0.0, -2.0, -112.0));
            pn.liquide("", int, -60.0, 60.0, -1.0, y_niveau(l, n), &c);
            if n > 0.05 {
                for (x, y) in [(-16.0, -9.0), (2.0, -6.0), (19.0, -11.0)] {
                    let _ = write!(
                        pn.o,
                        r##"<path d="M{} {} l5 -3 l4 3 l-2 4 l-6 0 Z" fill="#9A938A" stroke="#6E6860" stroke-width="{:.3}"/>"##,
                        x - 4.0,
                        y,
                        e
                    );
                }
            }
            pn.contour("M-14 -182 L-12 -178 L-12 -118.8 A60 60 0 1 0 12 -118.8 L12 -178 L14 -182");
            let _ = write!(
                pn.o,
                r##"<path d="M-42 -86 A44 44 0 0 1 -22 -106" fill="none" stroke="#FFFFFF" stroke-opacity="0.85" stroke-width="{:.3}" stroke-linecap="round"/>"##,
                2.6 * e
            );
        }
        Sorte::Refrigerant => {
            let _ = write!(
                pn.o,
                r##"<rect x="-18" y="-290" width="36" height="260" rx="9" fill="#CFE9F8" fill-opacity="0.85" stroke="{VERRE}" stroke-width="{:.3}"/>"##,
                1.5 * e
            );
            pn.verre("M-6 0 L-6 -320 L6 -320 L6 0 Z");
            pn.verre("M18 -57 L44 -57 L44 -47 L18 -47 Z");
            pn.verre("M18 -273 L44 -273 L44 -263 L18 -263 Z");
            pn.rect(-9.0, -12.0, 9.0, -4.0, 1.0, "#DCE6EE", VERRE);
            pn.rect(-9.0, -316.0, 9.0, -308.0, 1.0, "#DCE6EE", VERRE);
            let fl = |o: &mut String, x1: f32, y: f32, x2: f32| {
                let s = if x2 > x1 { 1.0 } else { -1.0 };
                let _ = write!(
                    o,
                    r#"<path d="M{x1} {y} L{x2} {y} M{} {} L{x2} {y} L{} {}" fill="none" stroke="{CIEL}" stroke-width="{:.3}" stroke-linecap="round" stroke-linejoin="round"/>"#,
                    x2 - 7.0 * s,
                    y - 5.0,
                    x2 - 7.0 * s,
                    y + 5.0,
                    2.2 * e
                );
            };
            fl(pn.o, 64.0, -52.0, 48.0);
            fl(pn.o, 48.0, -268.0, 64.0);
        }
        Sorte::TeteDistillation => {
            pn.tube("M0 0 L0 -118", 18.0);
            pn.tube("M0 -86 L64 -49", 14.0);
            pn.rect(-10.0, -12.0, 10.0, -4.0, 1.0, "#DCE6EE", VERRE);
        }
        Sorte::ChauffeBallon => {
            pn.plein(
                "M-82 -72 L82 -72 L82 -8 Q82 0 74 0 L-74 0 Q-82 0 -82 -8 Z",
                "#6E747C",
                "#3E434A",
                1.2,
            );
            pn.rect(-82.0, -76.0, 82.0, -68.0, 3.0, "#8A9099", "#3E434A");
            pn.plein(
                "M-64 -72 A64 44 0 0 0 64 -72 Z",
                if p.ouvert { "#C84B24" } else { "#3A3D42" },
                "#2B2E33",
                1.0,
            );
            if p.ouvert {
                let _ = write!(
                    pn.o,
                    r##"<path d="M-50 -72 A50 30 0 0 0 50 -72 Z" fill="#F08A3C" fill-opacity="0.6"/>"##
                );
            }
            pn.rond(58.0, -34.0, 10.0, "#2B2E33", "#141618");
            pn.ligne(58.0, -34.0, 58.0 + 6.0, -34.0 - 6.0, "#DDDDDD", 1.6);
            pn.rond(
                -58.0,
                -34.0,
                4.0,
                if p.ouvert { "#FF8A2B" } else { "#55585C" },
                "#2B2E33",
            );
        }
        Sorte::Agitateur => {
            pn.plein(
                "M-86 -50 L86 -50 L86 -6 Q86 0 80 0 L-80 0 Q-86 0 -86 -6 Z",
                "#ECEAE5",
                "#9C978F",
                1.2,
            );
            pn.rect(-80.0, -56.0, 80.0, -50.0, 2.0, "#D2CDC5", "#9C978F");
            pn.rond(-52.0, -25.0, 9.0, "#3B3F45", "#1E2125");
            pn.rond(52.0, -25.0, 9.0, "#3B3F45", "#1E2125");
            pn.ligne(52.0, -25.0, 52.0, -32.0, "#DDDDDD", 1.4);
            pn.rond(
                0.0,
                -25.0,
                3.5,
                if p.ouvert { VERT } else { "#9A968F" },
                "#5E5A55",
            );
        }
        Sorte::Barreau => {
            pn.rect(-14.0, -8.0, 14.0, 0.0, 4.0, "#FFFFFF", "#8E8A84");
        }
        Sorte::Thermometre => {
            pn.verre("M-5 -16 L-5 -268 Q-5 -274 0 -274 Q5 -274 5 -268 L5 -16 Z");
            pn.ligne(0.0, -16.0, 0.0, -262.0, "#FAFAFA", 2.6);
            let yt = y_thermo(val(p));
            pn.ligne(0.0, -14.0, 0.0, yt, ROUGE, 2.6);
            pn.rond(0.0, -9.0, 8.5, ROUGE, VERRE);
            for k in 0..=12 {
                let v = -10.0 + k as f32 * 10.0;
                let y = y_thermo(v);
                pn.ligne(-5.0, y, -1.5, y, VERRE, 0.9);
                if k % 2 == 1 {
                    pn.txt(
                        8.0,
                        y + 3.0,
                        8.5,
                        VERRE,
                        "start",
                        false,
                        &format!("{}", v as i32),
                    );
                }
            }
            pn.txt(
                0.0,
                -284.0,
                13.0,
                ENCRE,
                "middle",
                true,
                &format!("{} °C", nombre(val(p) as f64, 1)),
            );
        }
        Sorte::PhMetre => {
            let (x2, y2) = (fini(p.x2), fini(p.y2));
            let _ = write!(
                pn.o,
                r##"<path d="M30 -90 C30 -170 {x2:.2} {:.2} {x2:.2} {:.2}" fill="none" stroke="#2A2A2A" stroke-width="3"/>"##,
                y2 - 236.0,
                y2 - 150.0
            );
            pn.plein(
                "M-60 -90 L60 -90 L60 -6 Q60 0 54 0 L-54 0 Q-60 0 -60 -6 Z",
                "#2F3B47",
                "#1B232B",
                1.2,
            );
            pn.rect(-48.0, -82.0, 48.0, -44.0, 4.0, "#CDE8C8", "#1B232B");
            pn.txt(-42.0, -70.0, 9.0, "#2D4A2B", "start", true, "pH");
            pn.txt(
                8.0,
                -52.0,
                24.0,
                "#1E3A1E",
                "middle",
                true,
                &format!("{:.2}", val(p).clamp(-99.0, 99.0)).replace('.', ","),
            );
            for x in [-30.0, 0.0, 30.0] {
                pn.rect(x - 9.0, -30.0, x + 9.0, -20.0, 3.0, "#5C6B79", "#1B232B");
            }
            pn.rect(
                x2 - 7.0,
                y2 - 150.0,
                x2 + 7.0,
                y2 - 13.0,
                4.0,
                "#2F3B47",
                "#1B232B",
            );
            pn.rect(
                x2 - 4.0,
                y2 - 16.0,
                x2 + 4.0,
                y2 - 10.0,
                0.0,
                VERRE_FOND,
                VERRE,
            );
            pn.rond(x2, y2 - 6.0, 6.0, VERRE_FOND, VERRE);
        }
        Sorte::Cristallisoir => {
            let int = "M-106 -70 L-106 -8 Q-106 -2 -100 -2 L100 -2 Q106 -2 106 -8 L106 -70 Z";
            pn.verre("M-108 -70 L-108 -8 Q-108 0 -100 0 L100 0 Q108 0 108 -8 L108 -70 Z");
            let l = g.liq.unwrap_or((0.0, -2.0, -64.0));
            pn.liquide("", int, -110.0, 110.0, -2.0, y_niveau(l, n), &c);
            pn.contour("M-112 -74 L-108 -70 L-108 -8 Q-108 0 -100 0 L100 0 Q108 0 108 -8 L108 -70 L112 -74");
            pn.reflet(96.0, -58.0, 96.0, -14.0);
        }
        Sorte::VerreMontre => {
            if n > 0.02 {
                let a = 22.0 + n * 14.0;
                pn.plein(
                    &format!("M{:.2} -4 Q0 {:.2} {a:.2} -4 Z", -a, -4.0 - n * 44.0),
                    &c,
                    &assombrir(&c, 0.25),
                    1.0,
                );
            }
            pn.verre("M-64 -14 Q0 14 64 -14 Q0 6 -64 -14 Z");
        }
        Sorte::Spatule => {
            pn.plein("M-82 -5 L36 -4 L36 -1 L-82 -1 Z", "#B7BEC6", "#6E767F", 1.0);
            pn.plein(
                "M36 -6 Q64 -12 80 -4 Q66 4 36 1 Z",
                "#C5CBD2",
                "#6E767F",
                1.0,
            );
            if n > 0.02 {
                pn.plein(
                    &format!("M46 -5 Q60 {:.2} 74 -5 Z", -5.0 - n * 24.0),
                    &c,
                    &assombrir(&c, 0.25),
                    1.0,
                );
            }
        }
        Sorte::Balance => {
            pn.plein(
                "M-92 -52 L92 -52 L97 -6 Q97 0 91 0 L-91 0 Q-97 0 -97 -6 Z",
                "#F1EFEB",
                "#9C978F",
                1.2,
            );
            pn.rect(-10.0, -58.0, 10.0, -52.0, 0.0, "#B9B4AC", "#9C978F");
            pn.rect(-66.0, -64.0, 66.0, -58.0, 3.0, "#D7D3CC", "#9C978F");
            pn.rect(-50.0, -44.0, 50.0, -14.0, 3.0, "#1F2B24", "#121915");
            pn.txt(
                0.0,
                -23.0,
                15.0,
                "#7CF29B",
                "middle",
                true,
                &format!(
                    "{} g",
                    format!("{:.2}", val(p).clamp(-9999.0, 9999.0)).replace('.', ",")
                ),
            );
            pn.rect(64.0, -34.0, 84.0, -24.0, 3.0, "#C9C5BE", "#9C978F");
        }
        Sorte::BecBunsen => {
            if p.ouvert {
                let _ = write!(
                    pn.o,
                    r##"<path d="M0 -150 C-24 -176 -18 -218 0 -262 C18 -218 24 -176 0 -150 Z" fill="{c}" fill-opacity="0.6"/><path d="M0 -150 C-10 -164 -7 -186 0 -202 C7 -186 10 -164 0 -150 Z" fill="#7FB7FF" fill-opacity="0.85"/>"##
                );
            }
            pn.plein("M-42 0 L42 0 L34 -14 L-34 -14 Z", "#4B5158", "#2E3237", 1.0);
            pn.rect(-9.0, -150.0, 9.0, -14.0, 1.5, METAL, "#6E767F");
            pn.rect(-34.0, -24.0, -9.0, -17.0, 1.0, "#7D858E", "#5E646B");
            pn.rect(-12.0, -48.0, 12.0, -34.0, 2.0, "#7D858E", "#5E646B");
            pn.rect(-4.0, -45.0, 4.0, -37.0, 1.0, "#2B2E33", "#2B2E33");
        }
        Sorte::TubeDegagement => {
            let (x2, y2) = (fini(p.x2), fini(p.y2));
            let yt = y2.min(0.0) - 70.0;
            let s = if x2 >= 0.0 { 1.0 } else { -1.0 };
            let r = 16.0f32.min(x2.abs() / 2.0);
            let d = format!(
                "M0 0 L0 {:.2} Q0 {yt:.2} {:.2} {yt:.2} L{:.2} {yt:.2} Q{x2:.2} {yt:.2} {x2:.2} {:.2} L{x2:.2} {y2:.2}",
                yt + r,
                s * r,
                x2 - s * r,
                yt + r
            );
            pn.tube(&d, 8.0);
            pn.plein(
                "M-13 10 L13 10 L11 -14 L-11 -14 Z",
                "#8B5A3C",
                "#5E3B25",
                1.0,
            );
            if p.ouvert {
                for (k, (dx, dy, r)) in [(-3.0, -14.0, 3.0), (3.0, -28.0, 3.8), (-2.0, -44.0, 4.5)]
                    .iter()
                    .enumerate()
                {
                    let _ = write!(
                        pn.o,
                        r##"<circle cx="{:.2}" cy="{:.2}" r="{r}" fill="#FFFFFF" fill-opacity="{:.2}" stroke="#7A8A99" stroke-width="{:.3}"/>"##,
                        x2 + dx,
                        y2 + dy,
                        0.8 - k as f32 * 0.15,
                        e
                    );
                }
            }
        }
        Sorte::Potence => {
            let yc = yc_potence(p);
            pn.rect(-75.0, -14.0, 55.0, 0.0, 4.0, METAL_SOMBRE, "#3E434A");
            pn.rect(-5.0, haut_potence(p), 5.0, -14.0, 2.0, METAL, "#6E767F");
            pn.rect(11.0, yc - 3.0, 96.0, yc + 3.0, 1.5, "#8D959E", "#5E646B");
            pn.rect(-11.0, yc - 10.0, 11.0, yc + 10.0, 2.0, "#4B5158", "#2E3237");
            let _ = write!(
                pn.o,
                r##"<path d="M96 {:.2} L106 {:.2} L106 {:.2} L96 {:.2}" fill="none" stroke="#4B5158" stroke-width="3.5" stroke-linejoin="round"/>"##,
                yc - 12.0,
                yc - 12.0,
                yc + 12.0,
                yc + 12.0
            );
        }
        Sorte::Elevateur => {
            let h = h_elevateur(p);
            let _ = write!(
                pn.o,
                r#"<path d="M-58 -10 L58 {:.2} M58 -10 L-58 {:.2}" fill="none" stroke="{METAL_SOMBRE}" stroke-width="4"/>"#,
                -h + 10.0,
                -h + 10.0
            );
            pn.rect(-72.0, -10.0, 72.0, 0.0, 2.0, "#8D959E", "#5E646B");
            pn.rect(-72.0, -h, 72.0, -h + 10.0, 2.0, METAL, "#5E646B");
            pn.ligne(0.0, -h / 2.0, 84.0, -h / 2.0, "#5E646B", 2.0);
            pn.rond(0.0, -h / 2.0, 4.0, "#4B5158", "#2E3237");
            pn.rond(84.0, -h / 2.0, 6.0, "#3B3F45", "#1E2125");
        }
    }
}

/// Gouttes qui tombent (dessinées dans la scène, toujours à la verticale).
fn gouttes(p: &Piece, g: &Geo) -> Option<(P, String, usize)> {
    let c = couleur_ok(&p.couleur, "#8CC8EA");
    match p.sorte {
        Sorte::Burette | Sorte::Ampoule if p.ouvert && niv(p) > 0.0 => {
            Some((monde(p, g.pointe?), c, 3))
        }
        Sorte::CompteGouttes if p.ouvert => Some((monde(p, g.pointe?), c, 1)),
        Sorte::Entonnoir if niv(p) > 0.02 => Some((monde(p, g.pointe?), "#CFE6F3".into(), 1)),
        Sorte::Refrigerant if p.ouvert => Some((monde(p, g.pointe?), c, 2)),
        _ => None,
    }
}

// ─────────────────────────────── Scène et légendes ───────────────────────────────

struct Leg {
    piece: usize,
    bit: u8,
    lignes: Vec<String>,
    cachee: bool,
    ancre: P,
    gauche: bool,
    rect: [f32; 4],
}

struct Scene {
    s: f32,
    w: f32,
    h: f32,
    pad: f32,
    k: f32,
    ox: f32,
    oy: f32,
    vh: f32,
    fs: f32,
    legs: Vec<Leg>,
    geos: Vec<Geo>,
}

impl Scene {
    fn px(&self, v: P) -> P {
        (fini(self.ox + v.0 * self.k), fini(self.oy + v.1 * self.k))
    }
    fn virt(&self, x: f32, y: f32) -> P {
        (fini((x - self.ox) / self.k), fini((y - self.oy) / self.k))
    }
}

fn largeur_txt(t: &str, fs: f32) -> f32 {
    t.chars()
        .map(|c| match c {
            'i' | 'l' | 'j' | 't' | 'f' | 'r' | '\'' | ' ' | '.' | ',' | ':' | '(' | ')' => 0.32,
            'm' | 'w' | 'M' | 'W' => 0.85,
            _ if c.is_uppercase() => 0.72,
            _ => 0.61,
        })
        .sum::<f32>()
        * fs
}

fn couper(t: &str, max: f32, fs: f32) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut cur = String::new();
    for mot in t.split_whitespace() {
        let essai = if cur.is_empty() {
            mot.to_string()
        } else {
            format!("{cur} {mot}")
        };
        if largeur_txt(&essai, fs) > max && !cur.is_empty() {
            lignes.push(std::mem::take(&mut cur));
            cur = mot.to_string();
        } else {
            cur = essai;
        }
    }
    if !cur.is_empty() {
        lignes.push(cur);
    }
    lignes
}

fn titre_de(p: &Props) -> String {
    if p.titre.trim().is_empty() {
        p.montage.nom().to_string()
    } else {
        p.titre.trim().to_string()
    }
}

fn scene(p: &Props, w: f32, h: Option<f32>) -> Scene {
    let w = sain(w, 520.0);
    let s = (w / 520.0).clamp(0.62, 1.35);
    let pad = 14.0 * s;
    let vh = p.ratio_sain() * LARGE;
    let geos: Vec<Geo> = p.pieces.iter().map(geo).collect();
    let entete = pad
        + 15.0 * s
        + if p.montage != Montage::Libre && p.titre.trim().is_empty() {
            18.0 * s
        } else {
            0.0
        }
        + 12.0 * s;
    // Légendes : de quel côté ?
    let mut items: Vec<(usize, u8, String, P, P)> = Vec::new();
    if p.legendes {
        for (i, pc) in p.pieces.iter().enumerate() {
            let g = &geos[i];
            for (bit, t, a) in [
                (1u8, &pc.etiquette, Some((g.ancre_g, g.ancre_d))),
                (2, &pc.contenu, g.contenu.map(|c| (c, c))),
                (4, &pc.contenu2, g.contenu2.map(|c| (c, c))),
            ] {
                if t.trim().is_empty() {
                    continue;
                }
                if let Some((ag, ad)) = a {
                    items.push((i, bit, t.trim().to_string(), monde(pc, ag), monde(pc, ad)));
                }
            }
        }
    }
    let cote_g = |it: &(usize, u8, String, P, P)| it.3 .0 < LARGE / 2.0;
    let a_g = items.iter().any(cote_g);
    let a_d = items.iter().any(|it| !cote_g(it));
    let colw = (w * 0.21).clamp(54.0, 170.0);
    let col_g = if a_g { colw } else { pad };
    let col_d = if a_d { colw } else { pad };
    let aw = (w - col_g - col_d).max(20.0);
    let bas = 10.0 * s;
    let mut k = aw / LARGE;
    let hh = match h {
        Some(hh) => {
            let dispo = (hh - entete - bas).max(10.0);
            k = k.min(dispo / vh);
            hh
        }
        None => entete + vh * k + bas,
    };
    let k = sain(k, 0.1);
    let ox = col_g + (aw - LARGE * k) / 2.0;
    let oy = entete;
    let px = |v: P| (ox + v.0 * k, oy + v.1 * k);
    // Mise en place des légendes.
    let fs = (11.0 * s).clamp(7.0, 13.0);
    let lh = fs * 1.22;
    let mut legs: Vec<Leg> = Vec::new();
    for (i, bit, t, ag, ad) in items {
        let gauche = ag.0 < LARGE / 2.0;
        let ancre = px(if gauche { ag } else { ad });
        let lignes: Vec<String> = couper(&t, colw - 16.0 * s, fs)
            .into_iter()
            .take(3)
            .collect();
        let cachee = p.pieces[i].cachees & bit != 0;
        legs.push(Leg {
            piece: i,
            bit,
            lignes,
            cachee,
            ancre: (fini(ancre.0), fini(ancre.1)),
            gauche,
            rect: [0.0; 4],
        });
    }
    let (haut, bas_y) = (entete, hh - bas);
    for gauche in [true, false] {
        let mut idx: Vec<usize> = (0..legs.len())
            .filter(|&i| legs[i].gauche == gauche)
            .collect();
        idx.sort_by(|&a, &b| {
            legs[a]
                .ancre
                .1
                .partial_cmp(&legs[b].ancre.1)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let hauteurs: Vec<f32> = idx
            .iter()
            .map(|&i| legs[i].lignes.len().max(1) as f32 * lh + 4.0 * s)
            .collect();
        let mut ys: Vec<f32> = idx.iter().map(|&i| legs[i].ancre.1).collect();
        for j in 0..ys.len() {
            let min = if j == 0 {
                haut + hauteurs[0] / 2.0
            } else {
                ys[j - 1] + (hauteurs[j - 1] + hauteurs[j]) / 2.0 + 2.0 * s
            };
            ys[j] = ys[j].max(min);
        }
        for j in (0..ys.len()).rev() {
            let max = if j + 1 == ys.len() {
                bas_y - hauteurs[j] / 2.0
            } else {
                ys[j + 1] - (hauteurs[j + 1] + hauteurs[j]) / 2.0 - 2.0 * s
            };
            ys[j] = ys[j].min(max);
        }
        for (j, &i) in idx.iter().enumerate() {
            let larg = legs[i]
                .lignes
                .iter()
                .map(|l| largeur_txt(l, fs))
                .fold(fs, f32::max)
                .min(colw - 8.0 * s);
            let y0 = fini(ys[j] - hauteurs[j] / 2.0);
            let r = if gauche {
                let x1 = col_g - 6.0 * s;
                [x1 - larg - 4.0 * s, y0, x1 + 2.0 * s, y0 + hauteurs[j]]
            } else {
                let x0 = w - col_d + 6.0 * s;
                [x0 - 2.0 * s, y0, x0 + larg + 4.0 * s, y0 + hauteurs[j]]
            };
            legs[i].rect = r;
        }
    }
    Scene {
        s,
        w,
        h: hh,
        pad,
        k,
        ox,
        oy,
        vh,
        fs,
        legs,
        geos,
    }
}

fn svg_legende(o: &mut String, sc: &Scene, l: &Leg) {
    let s = sc.s;
    let r = l.rect;
    let cy = (r[1] + r[3]) / 2.0;
    let bord = if l.gauche { r[2] } else { r[0] };
    let _ = write!(
        o,
        r#"<line x1="{:.2}" y1="{cy:.2}" x2="{:.2}" y2="{:.2}" stroke="{ENCRE2}" stroke-width="{:.2}"/><circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{ENCRE}"/>"#,
        bord,
        l.ancre.0,
        l.ancre.1,
        0.9 * s.max(0.8),
        l.ancre.0,
        l.ancre.1,
        1.9 * s.max(0.8)
    );
    if l.cachee {
        let _ = write!(
            o,
            r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="#F6F3EE" stroke="{ENCRE2}" stroke-width="1" stroke-dasharray="3 2"/>"##,
            r[0],
            r[1] + 1.0,
            (r[2] - r[0]).max(1.0),
            (r[3] - r[1] - 2.0).max(1.0),
            4.0 * s
        );
        o.push_str(&texte(
            (r[0] + r[2]) / 2.0,
            cy + sc.fs * 0.35,
            sc.fs,
            ENCRE2,
            "middle",
            true,
            "?",
        ));
        return;
    }
    let lh = sc.fs * 1.22;
    let n = l.lignes.len() as f32;
    let y0 = cy - (n - 1.0) * lh / 2.0 + sc.fs * 0.35;
    let (x, ancre) = if l.gauche {
        (r[2] - 3.0 * s, "end")
    } else {
        (r[0] + 3.0 * s, "start")
    };
    for (j, t) in l.lignes.iter().enumerate() {
        o.push_str(&texte(x, y0 + j as f32 * lh, sc.fs, ENCRE, ancre, false, t));
    }
}

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let sc = scene(p, w, Some(h));
    let (s, pad) = (sc.s, sc.pad);
    let mut o = carte(sc.w, sc.h);
    let _ = write!(
        o,
        r#"<text x="{pad:.2}" y="{:.2}" font-family="{TITRES}" font-size="{:.2}" font-weight="bold" fill="{ENCRE}">{}</text>"#,
        pad + 15.0 * s,
        17.0 * s,
        esc(&titre_de(p))
    );
    if p.montage != Montage::Libre && p.titre.trim().is_empty() {
        let d = p.montage.description();
        let max = sc.w - 2.0 * pad;
        let fs = (11.0 * s)
            .min(max / (largeur_txt(d, 1.0) * 1.02).max(1.0))
            .max(6.0);
        o.push_str(&texte(pad, pad + 33.0 * s, fs, ENCRE2, "start", false, d));
    }
    if p.paillasse {
        let a = sc.px((-20.0, sc.vh - PAILLASSE));
        let b = sc.px((LARGE + 20.0, sc.vh - 4.0));
        let _ = write!(
            o,
            r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="#EFE8DD"/><line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#CDBFAE" stroke-width="{:.2}"/>"##,
            a.0,
            a.1,
            (b.0 - a.0).max(1.0),
            (b.1 - a.1).max(1.0),
            3.0 * s,
            a.0,
            a.1,
            b.0,
            a.1,
            1.2 * s
        );
    }
    let _ = write!(
        o,
        r#"<clipPath id="verrerie-scene"><rect x="0" y="{:.2}" width="{:.2}" height="{:.2}"/></clipPath><g clip-path="url(#verrerie-scene)">"#,
        sc.oy - 6.0 * s,
        sc.w,
        (sc.h - sc.oy + 6.0 * s).max(1.0)
    );
    for (i, pc) in p.pieces.iter().enumerate() {
        let g = &sc.geos[i];
        let t = taille(pc);
        let (x, y) = sc.px((fini(pc.x), fini(pc.y)));
        let e = 1.0 / (t * sc.k).max(1e-3);
        let _ = write!(
            o,
            r#"<g transform="translate({x:.2} {y:.2}) rotate({:.2}) scale({:.4})">"#,
            angle_de(pc),
            t * sc.k
        );
        {
            let mut pn = Pn {
                o: &mut o,
                e,
                id: i,
            };
            dessiner(&mut pn, pc, g);
        }
        o.push_str("</g>");
        // Barreau qui tourne sur un agitateur en marche.
        if pc.sorte == Sorte::Barreau {
            let tourne = p.pieces.iter().any(|a| {
                a.sorte == Sorte::Agitateur
                    && a.ouvert
                    && (a.x - pc.x).abs() < 90.0
                    && a.y > pc.y
                    && a.y - pc.y < 260.0
            });
            if tourne {
                let (cx, cy) = sc.px((pc.x, pc.y - 4.0 * t));
                let r = 24.0 * t * sc.k;
                let _ = write!(
                    o,
                    r#"<path d="M{:.2} {:.2} A{r:.2} {:.2} 0 0 0 {:.2} {:.2}" fill="none" stroke="{ENCRE2}" stroke-width="{:.2}" stroke-linecap="round"/><path d="M{:.2} {:.2} A{r:.2} {:.2} 0 0 0 {:.2} {:.2}" fill="none" stroke="{ENCRE2}" stroke-width="{:.2}" stroke-linecap="round"/>"#,
                    cx + r,
                    cy - r * 0.15,
                    r * 0.35,
                    cx + r * 0.2,
                    cy - r * 0.4,
                    1.2 * s,
                    cx - r,
                    cy + r * 0.05,
                    r * 0.35,
                    cx - r * 0.2,
                    cy + r * 0.3,
                    1.2 * s
                );
            }
        }
        if let Some((pt, c, nb)) = gouttes(pc, g) {
            let r = 4.2 * t * sc.k;
            for j in 0..nb {
                let (gx, gy) = sc.px((pt.0, pt.1 + (12.0 + j as f32 * 26.0) * t));
                goutte(&mut o, gx, gy, r.max(0.8), &c, 0.9 - j as f32 * 0.2);
            }
        }
    }
    o.push_str("</g>");
    for l in &sc.legs {
        svg_legende(&mut o, &sc, l);
    }
    if p.pieces.is_empty() {
        let (cx, cy) = sc.px((LARGE / 2.0, sc.vh / 2.0));
        o.push_str(&texte(
            cx,
            cy,
            12.0 * s,
            ENCRE2,
            "middle",
            false,
            "Ajouter des pièces depuis le panneau",
        ));
    }
    o
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    sain(scene(p, w, None).h, w * 0.6)
}

// ─────────────────────────────── Panneau ───────────────────────────────

fn couleur_ui(ui: &mut egui::Ui, libelle: &str, c: &mut String) -> bool {
    let mut v = rgb(c).unwrap_or([140, 200, 234]);
    let mut ch = false;
    ui.horizontal(|ui| {
        ui.label(libelle);
        if egui::color_picker::color_edit_button_srgb(ui, &mut v).changed() {
            *c = format!("#{:02X}{:02X}{:02X}", v[0], v[1], v[2]);
            ch = true;
        }
        for (nom, hex) in [
            ("eau", "#8CC8EA"),
            ("cuivre", "#2F7FD1"),
            ("permanganate", "#8E2C8A"),
            ("orange", "#E7A44A"),
            ("incolore", "#E6EEF2"),
        ] {
            let col = rgb(hex)
                .map(|x| egui::Color32::from_rgb(x[0], x[1], x[2]))
                .unwrap_or(egui::Color32::GRAY);
            let (r, resp) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::click());
            ui.painter().circle_filled(r.center(), 6.5, col);
            if resp.on_hover_text(nom).clicked() {
                *c = hex.into();
                ch = true;
            }
        }
    });
    ch
}

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Montage");
    egui::ComboBox::from_id_salt("verrerie-montage")
        .width(250.0)
        .selected_text(p.montage.nom())
        .show_ui(ui, |ui| {
            for m in Montage::TOUS {
                if ui.selectable_label(p.montage == m, m.nom()).clicked() {
                    let titre = std::mem::take(&mut p.titre);
                    *p = Props {
                        titre,
                        legendes: p.legendes,
                        paillasse: p.paillasse,
                        ..Props::montage(m)
                    };
                    ch = true;
                }
            }
        });
    ui.horizontal(|ui| {
        ui.label("Titre");
        ch |= ui
            .add(
                egui::TextEdit::singleline(&mut p.titre)
                    .hint_text(p.montage.nom())
                    .desired_width(200.0),
            )
            .changed();
    });
    let mut r = p.ratio_sain();
    if champ(ui, "Hauteur de la scène", &mut r, 0.3, 1.5, "") {
        let d = table(r) - p.table();
        for pc in &mut p.pieces {
            pc.y += d;
        }
        p.ratio = r;
        ch = true;
    }
    ch |= toggle(ui, &mut p.paillasse, "Paillasse").changed();

    section(ui, "Légendes");
    ch |= toggle(ui, &mut p.legendes, "Afficher les légendes").changed();
    ui.horizontal(|ui| {
        if chip(ui, "Tout cacher", false).clicked() {
            for pc in &mut p.pieces {
                pc.cachees = 7;
            }
            ch = true;
        }
        if chip(ui, "Tout révéler", false).clicked() {
            for pc in &mut p.pieces {
                pc.cachees = 0;
            }
            ch = true;
        }
    });
    ui.label(
        egui::RichText::new("Sur la fiche : clic sur une légende pour la cacher ou la révéler.")
            .size(11.0),
    );

    section(ui, "Pièces");
    let id = ui.make_persistent_id("verrerie-selection");
    let mut sel: usize = ui.data(|d| d.get_temp(id)).unwrap_or(0);
    let mut ajout: Option<Sorte> = None;
    egui::ComboBox::from_id_salt("verrerie-ajout")
        .width(250.0)
        .selected_text("Ajouter une pièce…")
        .show_ui(ui, |ui| {
            for s in Sorte::TOUTES {
                if ui.selectable_label(false, s.nom()).clicked() {
                    ajout = Some(s);
                }
            }
        });
    if let Some(s) = ajout {
        let t = p.table();
        p.pieces.push(Piece::nouvelle(s, LARGE / 2.0, t));
        if p.montage != Montage::Libre && p.titre.trim().is_empty() {
            p.titre = p.montage.nom().into();
        }
        p.montage = Montage::Libre;
        sel = p.pieces.len() - 1;
        ch = true;
    }
    for (i, pc) in p.pieces.iter().enumerate() {
        let lib = if pc.etiquette.trim().is_empty() {
            pc.sorte.nom().to_string()
        } else {
            format!("{} — {}", pc.sorte.nom(), pc.etiquette.trim())
        };
        if ui.selectable_label(sel == i, lib).clicked() {
            sel = i;
        }
    }
    if sel < p.pieces.len() {
        ui.horizontal(|ui| {
            if chip(ui, "Supprimer", false).clicked() {
                p.pieces.remove(sel);
                sel = sel.saturating_sub(1);
                ch = true;
            } else {
                if chip(ui, "Devant", false).clicked() && sel + 1 < p.pieces.len() {
                    p.pieces.swap(sel, sel + 1);
                    sel += 1;
                    ch = true;
                }
                if chip(ui, "Derrière", false).clicked() && sel > 0 {
                    p.pieces.swap(sel, sel - 1);
                    sel -= 1;
                    ch = true;
                }
                if chip(ui, "Dupliquer", false).clicked() {
                    let mut c = p.pieces[sel].clone();
                    c.x += 60.0;
                    p.pieces.push(c);
                    sel = p.pieces.len() - 1;
                    ch = true;
                }
            }
        });
    }
    if let Some(pc) = p.pieces.get_mut(sel) {
        section(ui, pc.sorte.nom());
        ui.horizontal(|ui| {
            ui.label("Légende");
            ch |= ui
                .add(egui::TextEdit::singleline(&mut pc.etiquette).desired_width(190.0))
                .changed();
        });
        let (l1, l2) = match pc.sorte {
            Sorte::Ampoule => ("Phase du haut", Some("Phase du bas")),
            Sorte::Refrigerant => ("Eau (bas)", Some("Eau (haut)")),
            Sorte::PhMetre => ("Sonde", None),
            Sorte::BecBunsen => ("Flamme", None),
            _ => ("Contenu", None),
        };
        ui.horizontal(|ui| {
            ui.label(l1);
            ch |= ui
                .add(egui::TextEdit::singleline(&mut pc.contenu).desired_width(180.0))
                .changed();
        });
        if let Some(l2) = l2 {
            ui.horizontal(|ui| {
                ui.label(l2);
                ch |= ui
                    .add(egui::TextEdit::singleline(&mut pc.contenu2).desired_width(180.0))
                    .changed();
            });
        }
        ch |= champ(ui, "x", &mut pc.x, -100.0, LARGE + 100.0, "");
        ch |= champ(ui, "y", &mut pc.y, 0.0, 1500.0, "");
        ch |= champ(ui, "Taille", &mut pc.taille, 0.2, 3.0, "×");
        if pc.sorte.tourne() {
            ch |= champ(ui, "Inclinaison", &mut pc.angle, -90.0, 90.0, "°");
        }
        if pc.sorte.a_liquide() || matches!(pc.sorte, Sorte::VerreMontre | Sorte::Spatule) {
            let mut v = niv(pc) * 100.0;
            if champ(
                ui,
                if pc.sorte.a_liquide() {
                    "Niveau"
                } else {
                    "Quantité"
                },
                &mut v,
                0.0,
                100.0,
                " %",
            ) {
                pc.niveau = v / 100.0;
                ch = true;
            }
        }
        if matches!(pc.sorte, Sorte::Potence | Sorte::Elevateur) {
            let mut v = niv(pc) * 100.0;
            if champ(ui, "Hauteur", &mut v, 0.0, 100.0, " %") {
                pc.niveau = v / 100.0;
                ch = true;
            }
        }
        if pc.sorte.a_liquide()
            || matches!(
                pc.sorte,
                Sorte::VerreMontre | Sorte::Spatule | Sorte::BecBunsen | Sorte::Refrigerant
            )
        {
            ch |= couleur_ui(ui, "Couleur", &mut pc.couleur);
        }
        if matches!(pc.sorte, Sorte::Ampoule | Sorte::TubeEssai) {
            let lib = if pc.sorte == Sorte::Ampoule {
                "Phase du haut"
            } else {
                "Précipité"
            };
            ch |= couleur_ui(ui, lib, &mut pc.couleur2);
        }
        if let Some((lib, min, max, u)) = pc.sorte.reglage() {
            ch |= champ(ui, lib, &mut pc.valeur, min, max, u);
        }
        if let Some(lib) = pc.sorte.interrupteur() {
            ch |= toggle(ui, &mut pc.ouvert, lib).changed();
        }
    }
    ui.data_mut(|d| d.insert_temp(id, sel));
    ch
}

pub fn exemples() -> Vec<Exemple<Props>> {
    Montage::TOUS
        .iter()
        .filter(|m| **m != Montage::Libre)
        .map(|&m| exemple(m.nom(), m.description(), Props::montage(m)))
        .collect()
}

// ─────────────────────────────── Vivant ───────────────────────────────

fn dans(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]
}

/// Point de la poignée de déplacement (centre de la boîte), dans la scène.
fn centre(p: &Piece, g: &Geo) -> P {
    let b = boite_monde(p, g);
    ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0)
}

impl Vivant for Props {
    fn poignees(&self, w: f32, h: f32) -> Vec<Poignee> {
        let sc = scene(self, w, Some(h));
        let mut v = Vec::new();
        for (i, pc) in self.pieces.iter().enumerate() {
            let g = &sc.geos[i];
            let (x, y) = sc.px(centre(pc, g));
            v.push(Poignee::new(
                i * 4,
                x,
                y,
                FormePoignee::Carre,
                format!("Déplacer : {}", pc.sorte.nom().to_lowercase()),
            ));
            if let Some(l) = g.liq {
                let n = if pc.sorte == Sorte::Thermometre {
                    ((val(pc) + 10.0) / 120.0).clamp(0.0, 1.0)
                } else {
                    niv(pc)
                };
                let (x, y) = sc.px(monde(pc, (l.0, y_niveau(l, n))));
                let aide = match pc.sorte {
                    Sorte::Thermometre => "Température",
                    Sorte::Potence => "Hauteur de la pince",
                    Sorte::Elevateur => "Hauteur du support",
                    _ => "Niveau du liquide",
                };
                v.push(Poignee::new(i * 4 + 1, x, y, FormePoignee::Vertical, aide));
            }
            if let Some(sd) = g.sonde {
                let (x, y) = sc.px(monde(pc, sd));
                let aide = if pc.sorte == Sorte::PhMetre {
                    "Déplacer la sonde"
                } else {
                    "Déplacer le bout du tube"
                };
                v.push(Poignee::new(i * 4 + 2, x, y, FormePoignee::Rond, aide));
            }
            if let Some(yi) = g.interface {
                let (x, y) = sc.px(monde(pc, (0.0, yi)));
                v.push(Poignee::new(
                    i * 4 + 3,
                    x,
                    y,
                    FormePoignee::Vertical,
                    "Séparation des deux phases",
                ));
            }
        }
        v
    }

    fn deplacer(&mut self, id: usize, x: f32, y: f32, w: f32, h: f32) -> bool {
        let sc = scene(self, w, Some(h));
        let (i, sorte_poignee) = (id / 4, id % 4);
        if i >= self.pieces.len() {
            return false;
        }
        let cible = sc.virt(x, y);
        let avant = self.pieces.clone();
        match sorte_poignee {
            0 => {
                let c = centre(&self.pieces[i], &sc.geos[i]);
                let mut d = (cible.0 - c.0, cible.1 - c.1);
                // Rester dans la scène.
                let a = (fini(self.pieces[i].x), fini(self.pieces[i].y));
                d.0 = (a.0 + d.0).clamp(-60.0, LARGE + 60.0) - a.0;
                d.1 = (a.1 + d.1).clamp(0.0, sc.vh + 40.0) - a.1;
                let portees = portees(&self.pieces, i);
                deplacer_de(&mut self.pieces[i], d);
                let extra = aimanter(&mut self.pieces, i).unwrap_or((0.0, 0.0));
                for j in portees {
                    deplacer_de(&mut self.pieces[j], (d.0 + extra.0, d.1 + extra.1));
                }
            }
            1 => {
                let pc = &mut self.pieces[i];
                if let Some(l) = sc.geos[i].liq {
                    let lp = propre(pc, cible);
                    let n = ((l.1 - lp.1) / (l.1 - l.2)).clamp(0.0, 1.0);
                    if pc.sorte == Sorte::Thermometre {
                        pc.valeur = (-10.0 + n * 120.0).round();
                    } else {
                        pc.niveau = n;
                    }
                }
            }
            2 => {
                if sc.geos[i].sonde.is_some() {
                    let lp = propre(&self.pieces[i], cible);
                    self.pieces[i].x2 = fini(lp.0);
                    self.pieces[i].y2 = fini(lp.1);
                    aimanter_sonde(&mut self.pieces, i);
                }
            }
            _ => {
                let pc = &mut self.pieces[i];
                if let Some(l) = sc.geos[i].liq {
                    let lp = propre(pc, cible);
                    let yn = y_niveau(l, niv(pc));
                    if yn < l.1 - 1.0 {
                        pc.valeur = ((l.1 - lp.1) / (l.1 - yn)).clamp(0.05, 0.95);
                    }
                }
            }
        }
        self.pieces != avant
    }

    fn cliquer(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let sc = scene(self, w, Some(h));
        for l in &sc.legs {
            if dans(l.rect, x, y) {
                if let Some(pc) = self.pieces.get_mut(l.piece) {
                    pc.cachees ^= l.bit;
                    return true;
                }
            }
        }
        let v = sc.virt(x, y);
        for i in (0..self.pieces.len()).rev() {
            let g = &sc.geos[i];
            let Some((c, r)) = g.robinet else { continue };
            let cw = monde(&self.pieces[i], c);
            if dist(cw, v) <= r * taille(&self.pieces[i]) + 6.0 / sc.k.max(1e-3) {
                let pc = &mut self.pieces[i];
                pc.ouvert = !pc.ouvert;
                // On verse une dose en ouvrant le robinet.
                if pc.ouvert && matches!(pc.sorte, Sorte::Burette | Sorte::Ampoule) && niv(pc) > 0.0
                {
                    let dose: f32 = if pc.sorte == Sorte::Burette {
                        0.08
                    } else {
                        0.06
                    };
                    let verse = dose.min(niv(pc));
                    pc.niveau = (niv(pc) - verse).max(0.0);
                    if let Some(t) = g.pointe {
                        let tw = monde(&self.pieces[i], t);
                        let mut best: Option<(f32, usize)> = None;
                        for (j, pj) in self.pieces.iter().enumerate() {
                            if j == i || !pj.sorte.a_liquide() {
                                continue;
                            }
                            if let Some(b) = geo(pj).bouche {
                                let m = monde(pj, b);
                                let dy = m.1 - tw.1;
                                if (m.0 - tw.0).abs() < 60.0
                                    && dy > -20.0
                                    && dy < 200.0
                                    && best.is_none_or(|b| dy < b.0)
                                {
                                    best = Some((dy, j));
                                }
                            }
                        }
                        if let Some((_, j)) = best {
                            let q = &mut self.pieces[j];
                            q.niveau = (niv(q) + verse * 0.4).min(1.0);
                        }
                    }
                }
                return true;
            }
        }
        false
    }

    fn survol(&self, x: f32, y: f32, w: f32, h: f32) -> Option<String> {
        let sc = scene(self, w, Some(h));
        for l in &sc.legs {
            if dans(l.rect, x, y) {
                return Some(if l.cachee {
                    "Légende cachée — clic pour la révéler".into()
                } else {
                    "Clic pour cacher la légende (réviser)".into()
                });
            }
        }
        let v = sc.virt(x, y);
        for i in (0..self.pieces.len()).rev() {
            let pc = &self.pieces[i];
            let g = &sc.geos[i];
            if let Some((c, r)) = g.robinet {
                if dist(monde(pc, c), v) <= r * taille(pc) + 6.0 / sc.k.max(1e-3) {
                    let (nom, etat) = match pc.sorte {
                        Sorte::Burette => (
                            "Robinet de la burette",
                            if pc.ouvert { "ouvert" } else { "fermé" },
                        ),
                        Sorte::Ampoule => (
                            "Robinet de l'ampoule",
                            if pc.ouvert { "ouvert" } else { "fermé" },
                        ),
                        Sorte::CompteGouttes => (
                            "Poire du compte-gouttes",
                            if pc.ouvert { "pressée" } else { "relâchée" },
                        ),
                        Sorte::ChauffeBallon => (
                            "Chauffe-ballon",
                            if pc.ouvert { "allumé" } else { "éteint" },
                        ),
                        Sorte::Agitateur => (
                            "Agitateur",
                            if pc.ouvert {
                                "en marche"
                            } else {
                                "à l'arrêt"
                            },
                        ),
                        Sorte::BecBunsen => (
                            "Virole du bec Bunsen",
                            if pc.ouvert {
                                "flamme allumée"
                            } else {
                                "flamme éteinte"
                            },
                        ),
                        _ => (
                            "Dégagement gazeux",
                            if pc.ouvert { "visible" } else { "arrêté" },
                        ),
                    };
                    return Some(format!("{nom} : {etat} — clic pour basculer"));
                }
            }
        }
        for i in (0..self.pieces.len()).rev() {
            let pc = &self.pieces[i];
            if dans(boite_monde(pc, &sc.geos[i]), v.0, v.1) {
                let mut t = pc.sorte.nom().to_string();
                if pc.sorte == Sorte::Burette {
                    t = format!(
                        "{t} : {} mL versés",
                        nombre(((1.0 - niv(pc)) * 25.0) as f64, 1)
                    );
                }
                return Some(t);
            }
        }
        None
    }
}

// ─────────────────────────────── Tests ───────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn verifier(p: &Props) {
        for w in [180.0, 520.0, 900.0] {
            let h = hauteur(p, w);
            assert!(h.is_finite() && h > 0.0);
            verifier_svg(&svg(p, w, h), w, h);
        }
        verifier_svg(&svg(p, 400.0, 120.0), 400.0, 120.0);
    }

    #[test]
    fn montages_prets() {
        for m in Montage::TOUS {
            let p = Props::montage(m);
            if m != Montage::Libre {
                assert!(!p.pieces.is_empty(), "{m:?}");
            }
            verifier(&p);
            let mut cache = p.clone();
            for pc in &mut cache.pieces {
                pc.cachees = 7;
            }
            verifier(&cache);
            let sans = Props {
                legendes: false,
                ..p.clone()
            };
            verifier(&sans);
        }
        assert!(exemples().len() >= 4);
    }

    #[test]
    fn chaque_piece() {
        for s in Sorte::TOUTES {
            for (n, ouvert) in [(0.0, false), (0.5, true), (1.0, false)] {
                let mut pc = Piece::nouvelle(s, 500.0, 560.0);
                pc.niveau = n;
                pc.ouvert = ouvert;
                if s == Sorte::TubeEssai {
                    pc.couleur2 = "#2F86D6".into();
                    pc.valeur = 0.4;
                }
                let p = Props {
                    pieces: vec![pc],
                    montage: Montage::Libre,
                    ..Props::default()
                };
                verifier(&p);
            }
            // Valeurs absurdes : rien ne casse.
            let mut pc = Piece::nouvelle(s, f32::NAN, f32::INFINITY);
            pc.taille = f32::NAN;
            pc.niveau = f32::NAN;
            pc.valeur = f32::INFINITY;
            pc.angle = f32::NAN;
            pc.x2 = f32::NAN;
            pc.couleur = "pas une couleur".into();
            let p = Props {
                pieces: vec![pc],
                montage: Montage::Libre,
                ratio: f32::NAN,
                ..Props::default()
            };
            verifier(&p);
        }
    }

    #[test]
    fn montage_vide() {
        let p = Props {
            pieces: vec![],
            montage: Montage::Libre,
            ..Props::default()
        };
        verifier(&p);
        assert!(p.clone().poignees(520.0, 300.0).is_empty());
        let mut q = p.clone();
        assert!(!q.cliquer(100.0, 100.0, 520.0, 300.0));
        assert!(!q.deplacer(0, 100.0, 100.0, 520.0, 300.0));
    }

    #[test]
    fn titrage_bien_monte() {
        let p = Props::montage(Montage::Titrage);
        let be = p.pieces.iter().find(|x| x.sorte == Sorte::Becher).unwrap();
        let bu = p.pieces.iter().find(|x| x.sorte == Sorte::Burette).unwrap();
        let pointe = monde(bu, geo(bu).pointe.unwrap());
        let bouche = monde(be, geo(be).bouche.unwrap());
        assert!((pointe.0 - bouche.0).abs() < 0.5);
        assert!(
            pointe.1 < bouche.1,
            "la pointe de la burette est au-dessus du bécher"
        );
    }

    #[test]
    fn robinet_de_la_burette() {
        let mut p = Props::montage(Montage::Titrage);
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let i = p
            .pieces
            .iter()
            .position(|x| x.sorte == Sorte::Burette)
            .unwrap();
        let j = p
            .pieces
            .iter()
            .position(|x| x.sorte == Sorte::Becher)
            .unwrap();
        let sc = scene(&p, w, Some(h));
        let (c, _) = sc.geos[i].robinet.unwrap();
        let (x, y) = sc.px(monde(&p.pieces[i], c));
        let n0 = p.pieces[i].niveau;
        let b0 = p.pieces[j].niveau;
        assert!(p.survol(x, y, w, h).unwrap().contains("Robinet"));
        assert!(p.cliquer(x, y, w, h));
        assert!(p.pieces[i].ouvert);
        assert!(p.pieces[i].niveau < n0);
        assert!(p.pieces[j].niveau > b0);
        let body = svg(&p, w, h);
        verifier_svg(&body, w, h);
        assert!(p.cliquer(x, y, w, h));
        assert!(!p.pieces[i].ouvert);
    }

    #[test]
    fn legende_cliquable() {
        let mut p = Props::montage(Montage::Dilution);
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let sc = scene(&p, w, Some(h));
        assert!(!sc.legs.is_empty());
        let l = &sc.legs[0];
        let (x, y) = ((l.rect[0] + l.rect[2]) / 2.0, (l.rect[1] + l.rect[3]) / 2.0);
        let (pi, bit) = (l.piece, l.bit);
        assert!(p.cliquer(x, y, w, h));
        assert!(p.pieces[pi].cachees & bit != 0);
        assert!(scene(&p, w, Some(h)).legs.iter().any(|l| l.cachee));
        assert!(p.cliquer(x, y, w, h));
        assert_eq!(p.pieces[pi].cachees & bit, 0);
    }

    #[test]
    fn niveau_qui_glisse() {
        let mut p = Props::montage(Montage::Decantation);
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let i = p
            .pieces
            .iter()
            .position(|x| x.sorte == Sorte::Becher)
            .unwrap();
        let ph = p.poignees(w, h);
        let pg = ph.iter().find(|q| q.id == i * 4 + 1).unwrap();
        assert_eq!(pg.forme, FormePoignee::Vertical);
        let n0 = p.pieces[i].niveau;
        assert!(p.deplacer(pg.id, pg.x, pg.y - 30.0, w, h));
        assert!(p.pieces[i].niveau > n0);
        assert!(p.deplacer(pg.id, pg.x, pg.y + 500.0, w, h));
        assert_eq!(p.pieces[i].niveau, 0.0);
    }

    #[test]
    fn aimantation_pipette_dans_la_fiole() {
        let fi = Piece::nouvelle(Sorte::FioleJaugee, 600.0, 584.0);
        let pi = Piece::nouvelle(Sorte::Pipette, 300.0, 200.0).avec(|p| p.taille = 0.85);
        let mut p = Props {
            pieces: vec![fi, pi],
            montage: Montage::Libre,
            ratio: 0.62,
            ..Props::default()
        };
        let (w, h) = (520.0, hauteur(&p, 520.0));
        // Amener la pointe près du goulot.
        let sc = scene(&p, w, Some(h));
        let pip = &p.pieces[1];
        let c = centre(pip, &sc.geos[1]);
        let pointe = monde(pip, (0.0, 0.0));
        let bouche = monde(&p.pieces[0], (0.0, -250.0));
        let visee = (
            c.0 + bouche.0 - pointe.0 + 12.0,
            c.1 + bouche.1 - pointe.1 + 15.0,
        );
        let (x, y) = sc.px(visee);
        assert!(p.deplacer(4, x, y, w, h));
        let pointe = monde(&p.pieces[1], (0.0, 0.0));
        assert!(
            (pointe.0 - bouche.0).abs() < 0.5,
            "pointe aimantée au milieu du col"
        );
        assert!(pointe.1 > bouche.1, "pointe dans le col");
    }

    #[test]
    fn becher_aimante_sur_agitateur_et_emporte() {
        let ag = Piece::nouvelle(Sorte::Agitateur, 400.0, 584.0);
        let be = Piece::nouvelle(Sorte::Becher, 700.0, 584.0);
        let mut p = Props {
            pieces: vec![ag, be],
            montage: Montage::Libre,
            ratio: 0.62,
            ..Props::default()
        };
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let sc = scene(&p, w, Some(h));
        let c = centre(&p.pieces[1], &sc.geos[1]);
        let sup = (400.0, 584.0 - 56.0);
        let (x, y) = sc.px((c.0 + sup.0 - 700.0 + 10.0, c.1 + sup.1 - 584.0 - 8.0));
        assert!(p.deplacer(4, x, y, w, h));
        assert!((p.pieces[1].x - 400.0).abs() < 0.01 && (p.pieces[1].y - sup.1).abs() < 0.01);
        // Déplacer l'agitateur emporte le bécher.
        let sc = scene(&p, w, Some(h));
        let c = centre(&p.pieces[0], &sc.geos[0]);
        let (x, y) = sc.px((c.0 - 100.0, c.1));
        assert!(p.deplacer(0, x, y, w, h));
        assert!((p.pieces[1].x - 300.0).abs() < 0.5);
    }

    #[test]
    fn sonde_du_ph_metre() {
        let mut p = Props::montage(Montage::Titrage);
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let i = p
            .pieces
            .iter()
            .position(|x| x.sorte == Sorte::PhMetre)
            .unwrap();
        let pg = p
            .poignees(w, h)
            .into_iter()
            .find(|q| q.id == i * 4 + 2)
            .unwrap();
        assert!(p.deplacer(pg.id, pg.x - 200.0, pg.y - 200.0, w, h));
        verifier(&p);
    }

    #[test]
    fn serde_aller_retour() {
        for e in exemples() {
            let j = serde_json::to_string(&e.props).unwrap();
            let r: Props = serde_json::from_str(&j).unwrap();
            assert_eq!(r, e.props);
        }
        let r: Props = serde_json::from_str("{}").unwrap();
        assert_eq!(r, Props::default());
        let r: Piece = serde_json::from_str(r#"{"sorte":"burette"}"#).unwrap();
        assert_eq!(r.sorte, Sorte::Burette);
    }

    #[test]
    fn apercu_png() {
        let Ok(dir) = std::env::var("APERCU") else {
            return;
        };
        let db = crate::fonts::export_db();
        for (k, e) in exemples().into_iter().enumerate() {
            for w in [260.0, 700.0] {
                let s = Science::Verrerie(e.props.clone());
                let h = s.hauteur(w);
                let px = crate::export::rasterize(&s.svg(w, h), 1.5, &db).unwrap();
                px.save_png(format!("{dir}/ver_{k:02}_{w}.png")).unwrap();
            }
        }
        let tous: Vec<Piece> = Sorte::TOUTES
            .iter()
            .enumerate()
            .map(|(i, s)| {
                Piece::nouvelle(
                    *s,
                    60.0 + (i % 7) as f32 * 140.0,
                    260.0 + (i / 7) as f32 * 300.0,
                )
                .avec(|p| p.etiquette = String::new())
            })
            .collect();
        let p = Props {
            pieces: tous,
            montage: Montage::Libre,
            ratio: 1.3,
            ..Props::default()
        };
        let s = Science::Verrerie(p);
        let h = s.hauteur(900.0);
        let px = crate::export::rasterize(&s.svg(900.0, h), 1.5, &db).unwrap();
        px.save_png(format!("{dir}/ver_toutes.png")).unwrap();
    }
}
