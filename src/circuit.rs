//! Le moteur de l'éditeur de circuits électriques (sans l'interface).
//!
//! On place des dipôles sur une grille entière, on les relie par des fils, puis on calcule le
//! régime continu par analyse nodale modifiée (MNA) avec un pivot de Gauss maison. Le même
//! module dessine le schéma en SVG avec les symboles des manuels scolaires français.
//!
//! # API publique
//!
//! **Modèle (sérialisable avec serde)**
//! - [`Point`] `{ x: i32, y: i32 }` : un point de la grille.
//! - [`Composant`] : le type de dipôle et ses paramètres (`Generateur { u, r }`,
//!   `Resistance { r }`, `Lampe { r, p_nom }`, `Interrupteur { ferme }`,
//!   `Del { seuil, inverse, i_max }`, `Diode { seuil, inverse }`, `Moteur { r, i_seuil }`,
//!   `Buzzer { r, i_seuil }`, `Amperemetre`, `Voltmetre`, `Fusible { i_max, fondu }`).
//!   `catalogue()` donne un exemplaire par défaut de chaque type (pour une palette),
//!   `libelle()` son nom en français, `prefixe()` le préfixe des noms (« R », « L »…).
//! - [`Part`] `{ nom, composant, x, y, rot }` : un dipôle posé. Sa borne A est en `(x, y)`,
//!   sa borne B deux cases plus loin dans la direction `rot` (0 = vers la droite, 90 = vers le
//!   bas, 180 = vers la gauche, 270 = vers le haut ; l'axe y descend comme à l'écran).
//!   [`bornes`] / `Part::bornes()` donnent ces deux points.
//!   Pour un générateur, la borne A est le pôle +. Pour une diode ou une DEL, la borne A est
//!   l'anode (la cathode si `inverse`).
//! - [`Wire`] `{ a, b }` : un fil idéal entre deux points de grille. Deux bornes ou extrémités
//!   de fil sur le même point sont reliées (le milieu d'un fil ne relie rien).
//! - [`Circuit`] `{ parts, wires, duree_s }` avec `ajouter()`, `relier()`, `prochain_nom()`,
//!   `completer_noms()`. `duree_s` (60 s par défaut) sert aux calculs d'énergie.
//!
//! **Calcul**
//! - [`resoudre`]`(&Circuit) -> Solution` : tensions, intensités, puissances, énergies et états
//!   de chaque pièce ([`ResultatPiece`], même ordre que `parts`), courant dans chaque fil, bilan
//!   d'énergie, rendement et messages pédagogiques. Ne panique jamais et ne rend pas de NaN.
//!
//! **Mise en forme**
//! - [`formater`]`(valeur, Unite) -> String` : « 0,25 A » → « 250 mA », « 1 500 J » → « 1,5 kJ »…
//! - [`formater_energie`]`(joules)` : « 360 J (0,1 Wh) ». [`formater_pourcent`].
//!
//! **Dessin**
//! - [`svg_body`]`(&Circuit, Option<&Solution>, cell_px) -> String` : fragment SVG.
//! - [`svg`]`(&Circuit, Option<&Solution>, cell_px) -> String` : document complet, viewBox ajusté.
//!
//! **Exemples**
//! - [`exemple`]`(nom) -> Option<Circuit>` pour les noms de [`EXEMPLES`]
//!   (« serie », « derivation », « del », « court-circuit », « interrupteur », « moteur »,
//!   « mesures », « fusible »).
//!
//! # Conventions physiques
//! - Récepteurs : convention récepteur. `tension` = V(A) − V(B), `intensite` = courant de A
//!   vers B dans le dipôle, `puissance` = U·I reçue (positive).
//! - Générateurs : convention générateur. `tension` = V(+) − V(−) aux bornes, `intensite` =
//!   courant qui sort par le pôle +, `puissance` = U·I fournie au reste du circuit.
//! - Ampèremètre, interrupteur fermé et fusible intact : résistance de 1 mΩ. Voltmètre : 10 MΩ.
//! - Diode et DEL : modèle linéaire par morceaux (seuil + petite résistance quand elles
//!   conduisent, 100 MΩ quand elles sont bloquées), itéré jusqu'à un état cohérent.
//!
//! # Énergie « utile » (convention pédagogique)
//! On compte comme utile toute l'énergie reçue par un convertisseur **qui fonctionne** :
//! une lampe qui brille (lumière), une DEL allumée (lumière), un moteur qui tourne (mouvement),
//! un buzzer qui sonne (son). Tout le reste est perdu par effet Joule : résistances, diodes,
//! appareils de mesure, fusibles, convertisseurs qui ne fonctionnent pas, et résistance interne
//! des générateurs. C'est une simplification : une vraie lampe à incandescence chauffe beaucoup
//! plus qu'elle n'éclaire. Le rendement vaut `énergie utile / énergie fournie × 100`.
//!
//! Bilan : `energie_fournie = energie_pertes_internes + energie_recue` (à l'arrondi près),
//! où `energie_fournie` = Σ E·I·t des générateurs et `energie_recue` = Σ des énergies reçues
//! par les autres dipôles (= `energie_utile + energie_joule`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Write as _;

// ---------------------------------------------------------------------------------------------
// Modèle
// ---------------------------------------------------------------------------------------------

/// Un point de la grille.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }
}

fn d_u() -> f64 {
    6.0
}
fn d_r_res() -> f64 {
    100.0
}
fn d_r_lampe() -> f64 {
    60.0
}
fn d_p_lampe() -> f64 {
    0.6
}
fn d_seuil_del() -> f64 {
    2.0
}
fn d_imax_del() -> f64 {
    0.03
}
fn d_seuil_diode() -> f64 {
    0.7
}
fn d_r_moteur() -> f64 {
    10.0
}
fn d_iseuil_moteur() -> f64 {
    0.1
}
fn d_r_buzzer() -> f64 {
    300.0
}
fn d_iseuil_buzzer() -> f64 {
    0.005
}
fn d_imax_fusible() -> f64 {
    0.5
}
fn d_vrai() -> bool {
    true
}
fn d_duree() -> f64 {
    60.0
}

/// Le type d'un dipôle et ses paramètres (unités SI : V, Ω, W, A).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Composant {
    /// Pile ou générateur : force électromotrice `u` (V) et résistance interne `r` (Ω).
    Generateur {
        #[serde(default = "d_u")]
        u: f64,
        #[serde(default)]
        r: f64,
    },
    Resistance {
        #[serde(default = "d_r_res")]
        r: f64,
    },
    /// Lampe : résistance `r` et puissance nominale `p_nom` (pour juger de l'éclat).
    Lampe {
        #[serde(default = "d_r_lampe")]
        r: f64,
        #[serde(default = "d_p_lampe")]
        p_nom: f64,
    },
    Interrupteur {
        #[serde(default = "d_vrai")]
        ferme: bool,
    },
    /// DEL : tension de seuil, sens (`inverse` : l'anode est la borne B), courant maximal.
    Del {
        #[serde(default = "d_seuil_del")]
        seuil: f64,
        #[serde(default)]
        inverse: bool,
        #[serde(default = "d_imax_del")]
        i_max: f64,
    },
    Diode {
        #[serde(default = "d_seuil_diode")]
        seuil: f64,
        #[serde(default)]
        inverse: bool,
    },
    /// Moteur : résistance `r` ; il tourne quand le courant atteint `i_seuil`.
    Moteur {
        #[serde(default = "d_r_moteur")]
        r: f64,
        #[serde(default = "d_iseuil_moteur")]
        i_seuil: f64,
    },
    /// Buzzer : résistance `r` ; il sonne quand le courant atteint `i_seuil`.
    Buzzer {
        #[serde(default = "d_r_buzzer")]
        r: f64,
        #[serde(default = "d_iseuil_buzzer")]
        i_seuil: f64,
    },
    Amperemetre,
    Voltmetre,
    /// Fusible : il fond si le courant dépasse `i_max`. `fondu` permet de le poser déjà fondu.
    Fusible {
        #[serde(default = "d_imax_fusible")]
        i_max: f64,
        #[serde(default)]
        fondu: bool,
    },
}

impl Composant {
    /// Un exemplaire par défaut de chaque type, dans l'ordre d'une palette.
    pub fn catalogue() -> Vec<Composant> {
        vec![
            Composant::Generateur { u: d_u(), r: 0.0 },
            Composant::Resistance { r: d_r_res() },
            Composant::Lampe {
                r: d_r_lampe(),
                p_nom: d_p_lampe(),
            },
            Composant::Interrupteur { ferme: true },
            Composant::Del {
                seuil: d_seuil_del(),
                inverse: false,
                i_max: d_imax_del(),
            },
            Composant::Diode {
                seuil: d_seuil_diode(),
                inverse: false,
            },
            Composant::Moteur {
                r: d_r_moteur(),
                i_seuil: d_iseuil_moteur(),
            },
            Composant::Buzzer {
                r: d_r_buzzer(),
                i_seuil: d_iseuil_buzzer(),
            },
            Composant::Amperemetre,
            Composant::Voltmetre,
            Composant::Fusible {
                i_max: d_imax_fusible(),
                fondu: false,
            },
        ]
    }

    /// Le nom du type, en français (« Lampe », « Ampèremètre »…).
    pub fn libelle(&self) -> &'static str {
        match self {
            Composant::Generateur { .. } => "Générateur",
            Composant::Resistance { .. } => "Résistance",
            Composant::Lampe { .. } => "Lampe",
            Composant::Interrupteur { .. } => "Interrupteur",
            Composant::Del { .. } => "DEL",
            Composant::Diode { .. } => "Diode",
            Composant::Moteur { .. } => "Moteur",
            Composant::Buzzer { .. } => "Buzzer",
            Composant::Amperemetre => "Ampèremètre",
            Composant::Voltmetre => "Voltmètre",
            Composant::Fusible { .. } => "Fusible",
        }
    }

    /// Le préfixe des noms automatiques (« G », « R », « L », « K », « DEL », « D »…).
    pub fn prefixe(&self) -> &'static str {
        match self {
            Composant::Generateur { .. } => "G",
            Composant::Resistance { .. } => "R",
            Composant::Lampe { .. } => "L",
            Composant::Interrupteur { .. } => "K",
            Composant::Del { .. } => "DEL",
            Composant::Diode { .. } => "D",
            Composant::Moteur { .. } => "M",
            Composant::Buzzer { .. } => "B",
            Composant::Amperemetre => "A",
            Composant::Voltmetre => "V",
            Composant::Fusible { .. } => "F",
        }
    }

    /// « la lampe », « le moteur »… (pour les phrases).
    fn article(&self) -> &'static str {
        match self {
            Composant::Generateur { .. } => "le générateur",
            Composant::Resistance { .. } => "la résistance",
            Composant::Lampe { .. } => "la lampe",
            Composant::Interrupteur { .. } => "l'interrupteur",
            Composant::Del { .. } => "la DEL",
            Composant::Diode { .. } => "la diode",
            Composant::Moteur { .. } => "le moteur",
            Composant::Buzzer { .. } => "le buzzer",
            Composant::Amperemetre => "l'ampèremètre",
            Composant::Voltmetre => "le voltmètre",
            Composant::Fusible { .. } => "le fusible",
        }
    }

    fn feminin(&self) -> bool {
        matches!(
            self,
            Composant::Resistance { .. }
                | Composant::Lampe { .. }
                | Composant::Del { .. }
                | Composant::Diode { .. }
        )
    }
}

/// Un dipôle posé sur la grille.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    /// Nom affiché (« R1 », « L2 »…). Vide : à compléter par `Circuit::completer_noms`.
    #[serde(default)]
    pub nom: String,
    pub composant: Composant,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    /// Orientation en degrés : 0, 90, 180 ou 270 (les autres valeurs sont ramenées au quart
    /// de tour inférieur).
    #[serde(default)]
    pub rot: u16,
}

/// Le pas (en cases) entre les deux bornes d'une pièce.
pub const LONGUEUR_PIECE: i32 = 2;

fn quart(rot: u16) -> u8 {
    ((rot % 360) / 90) as u8
}

fn direction(rot: u16) -> (i32, i32) {
    match quart(rot) {
        0 => (1, 0),
        1 => (0, 1),
        2 => (-1, 0),
        _ => (0, -1),
    }
}

impl Part {
    pub fn new(composant: Composant, x: i32, y: i32, rot: u16) -> Self {
        Part {
            nom: String::new(),
            composant,
            x,
            y,
            rot,
        }
    }

    /// Les deux bornes : A en (x, y), B à deux cases dans la direction `rot`.
    pub fn bornes(&self) -> [Point; 2] {
        bornes(self)
    }

    /// Le milieu de la pièce, en cases.
    pub fn centre(&self) -> (f32, f32) {
        let [a, b] = self.bornes();
        ((a.x + b.x) as f32 / 2.0, (a.y + b.y) as f32 / 2.0)
    }

    /// Le nom affiché, ou le préfixe si le nom est vide.
    pub fn nom_affiche(&self) -> &str {
        if self.nom.is_empty() {
            self.composant.prefixe()
        } else {
            &self.nom
        }
    }
}

/// Les deux bornes d'une pièce : `[A, B]`.
pub fn bornes(p: &Part) -> [Point; 2] {
    let (dx, dy) = direction(p.rot);
    [
        Point::new(p.x, p.y),
        Point::new(p.x + dx * LONGUEUR_PIECE, p.y + dy * LONGUEUR_PIECE),
    ]
}

/// Un fil idéal entre deux points de grille.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wire {
    pub a: Point,
    pub b: Point,
}

/// Le circuit complet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Circuit {
    #[serde(default)]
    pub parts: Vec<Part>,
    #[serde(default)]
    pub wires: Vec<Wire>,
    /// Durée de fonctionnement pour les énergies (s).
    #[serde(default = "d_duree")]
    pub duree_s: f64,
}

impl Default for Circuit {
    fn default() -> Self {
        Circuit {
            parts: Vec::new(),
            wires: Vec::new(),
            duree_s: d_duree(),
        }
    }
}

impl Circuit {
    pub fn nouveau() -> Self {
        Self::default()
    }

    /// Le prochain nom libre pour ce type (« L3 » s'il existe déjà L1 et L2).
    pub fn prochain_nom(&self, composant: &Composant) -> String {
        let pre = composant.prefixe();
        let max = self
            .parts
            .iter()
            .filter_map(|p| p.nom.strip_prefix(pre))
            .filter(|reste| !reste.is_empty() && reste.chars().all(|ch| ch.is_ascii_digit()))
            .filter_map(|reste| reste.parse::<u32>().ok())
            .max()
            .unwrap_or(0);
        format!("{pre}{}", max + 1)
    }

    /// Ajoute une pièce nommée automatiquement ; rend son indice.
    pub fn ajouter(&mut self, composant: Composant, x: i32, y: i32, rot: u16) -> usize {
        let nom = self.prochain_nom(&composant);
        self.parts.push(Part {
            nom,
            composant,
            x,
            y,
            rot,
        });
        self.parts.len() - 1
    }

    /// Ajoute un fil (ignoré si les deux extrémités sont confondues) ; rend son indice.
    pub fn relier(&mut self, a: Point, b: Point) -> Option<usize> {
        if a == b {
            return None;
        }
        self.wires.push(Wire { a, b });
        Some(self.wires.len() - 1)
    }

    /// Ajoute plusieurs fils bout à bout le long d'une ligne brisée.
    pub fn relier_chemin(&mut self, points: &[Point]) {
        for w in points.windows(2) {
            self.relier(w[0], w[1]);
        }
    }

    /// Donne un nom automatique aux pièces qui n'en ont pas.
    pub fn completer_noms(&mut self) {
        for i in 0..self.parts.len() {
            if self.parts[i].nom.trim().is_empty() {
                let nom = self.prochain_nom(&self.parts[i].composant);
                self.parts[i].nom = nom;
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Résultats
// ---------------------------------------------------------------------------------------------

/// Le résultat du calcul pour une pièce (voir les conventions en tête du module).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResultatPiece {
    pub nom: String,
    /// Tension (V).
    pub tension: f64,
    /// Intensité (A).
    pub intensite: f64,
    /// Puissance reçue (récepteurs) ou fournie au circuit (générateurs), en W.
    pub puissance: f64,
    /// Énergie sur la durée du circuit (J) : E = P·t.
    pub energie: f64,
    /// État lisible : « brille », « éteinte », « tourne », « fondu », « bloquée »…
    pub etat: String,
    /// La pièce remplit sa fonction (lampe qui brille, moteur qui tourne, DEL allumée…).
    pub actif: bool,
    /// Éclat de 0 à 1 (lampes et DEL), pour le halo.
    pub luminosite: f32,
    /// Ses deux bornes sont reliées par un chemin sans résistance.
    pub court_circuitee: bool,
    /// Pour un fusible : il a fondu.
    pub fondu: bool,
    /// Une de ses bornes n'est reliée à rien.
    pub borne_libre: bool,
}

/// Le régime continu d'un circuit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Solution {
    /// Une entrée par pièce, dans l'ordre de `Circuit::parts`.
    pub pieces: Vec<ResultatPiece>,
    /// Courant dans chaque fil, compté de `a` vers `b` (A). Dans une boucle de fils, le
    /// partage est arbitraire (un seul fil de la boucle porte le courant).
    pub courants_fils: Vec<f64>,
    /// Les fils qui portent le courant d'un court-circuit (à dessiner en rouge).
    pub fils_court_circuit: Vec<bool>,
    /// Durée utilisée pour les énergies (s).
    pub duree_s: f64,
    /// Σ E·I·t des générateurs (J).
    pub energie_fournie: f64,
    /// Σ r·I²·t dans les résistances internes (J).
    pub energie_pertes_internes: f64,
    /// Σ des énergies reçues par les dipôles autres que les générateurs (J).
    pub energie_recue: f64,
    /// Part « utile » de `energie_recue` (lumière, mouvement, son) (J).
    pub energie_utile: f64,
    /// Part perdue par effet Joule dans les dipôles (J).
    pub energie_joule: f64,
    /// `energie_utile / energie_fournie × 100` (0 si rien n'est fourni).
    pub rendement: f64,
    pub court_circuit: bool,
    pub circuit_ouvert: bool,
    /// Messages pédagogiques, en français.
    pub messages: Vec<String>,
}

// ---------------------------------------------------------------------------------------------
// Résolution
// ---------------------------------------------------------------------------------------------

/// Résistance des conducteurs « parfaits » : ampèremètre, interrupteur fermé, fusible intact.
const R_CONDUCTEUR: f64 = 1e-3;
/// Conductance d'une diode bloquée (100 MΩ).
const G_BLOQUEE: f64 = 1e-8;
/// Conductance d'un voltmètre (10 MΩ).
const G_VOLTMETRE: f64 = 1e-7;
/// Résistance des diodes passantes.
const R_DEL_ON: f64 = 15.0;
const R_DIODE_ON: f64 = 0.5;
/// Résistance interne minimale utilisée si deux sources idéales se contredisent.
const R_MIN_GEN: f64 = 1e-3;
/// En dessous, un courant est considéré comme nul (A).
const I_NUL: f64 = 1e-6;
/// Plus grande résistance prise en compte (au-delà, le calcul serait mal conditionné).
const R_MAX: f64 = 1e9;

#[derive(Clone, Copy, Debug)]
enum Modele {
    /// i_AB = g·(V_A − V_B) + i0
    Conductance {
        g: f64,
        i0: f64,
    },
    /// V_+ − V_− = e − r·I_sortant (borne A = +)
    Source {
        e: f64,
        r: f64,
    },
    Ouvert,
}

fn fini(v: f64, defaut: f64) -> f64 {
    if v.is_finite() {
        v
    } else {
        defaut
    }
}

fn r_sure(r: f64) -> f64 {
    fini(r, R_MAX).clamp(R_CONDUCTEUR, R_MAX)
}

/// (anode, cathode) sous forme de signe : +1 si l'anode est la borne A.
fn sens_diode(inverse: bool) -> f64 {
    if inverse {
        -1.0
    } else {
        1.0
    }
}

fn modele(p: &Part, diode_on: bool, fondu: bool, r_min_gen: f64) -> Modele {
    let cond = |r: f64| Modele::Conductance {
        g: 1.0 / r_sure(r),
        i0: 0.0,
    };
    match &p.composant {
        Composant::Generateur { u, r } => Modele::Source {
            e: fini(*u, 0.0),
            r: fini(*r, 0.0).max(0.0).max(r_min_gen).min(R_MAX),
        },
        Composant::Resistance { r } | Composant::Lampe { r, .. } => cond(*r),
        Composant::Moteur { r, .. } | Composant::Buzzer { r, .. } => cond(*r),
        Composant::Interrupteur { ferme } => {
            if *ferme {
                cond(R_CONDUCTEUR)
            } else {
                Modele::Ouvert
            }
        }
        Composant::Amperemetre => cond(R_CONDUCTEUR),
        Composant::Voltmetre => Modele::Conductance {
            g: G_VOLTMETRE,
            i0: 0.0,
        },
        Composant::Fusible { .. } => {
            if fondu {
                Modele::Ouvert
            } else {
                cond(R_CONDUCTEUR)
            }
        }
        Composant::Del { seuil, inverse, .. } | Composant::Diode { seuil, inverse } => {
            if diode_on {
                let r_on = if matches!(p.composant, Composant::Del { .. }) {
                    R_DEL_ON
                } else {
                    R_DIODE_ON
                };
                let g = 1.0 / r_on;
                let vs = fini(*seuil, 0.0).max(0.0);
                // i_AK = g·(V_AK − Vs) ; i_AB = s·i_AK avec V_AK = s·V_AB.
                Modele::Conductance {
                    g,
                    i0: -sens_diode(*inverse) * g * vs,
                }
            } else {
                Modele::Conductance {
                    g: G_BLOQUEE,
                    i0: 0.0,
                }
            }
        }
    }
}

/// Union-find sur des indices.
struct Dsu {
    p: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Dsu {
            p: (0..n).collect(),
        }
    }
    fn find(&mut self, mut x: usize) -> usize {
        while self.p[x] != x {
            self.p[x] = self.p[self.p[x]];
            x = self.p[x];
        }
        x
    }
    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.p[rb] = ra;
        }
    }
}

/// Résout A·x = b par élimination de Gauss avec pivot partiel (A carrée n×n, stockée à plat).
/// Rend `None` si le système est singulier ou si le résultat n'est pas fini.
fn gauss(mut a: Vec<f64>, mut b: Vec<f64>, n: usize) -> Option<Vec<f64>> {
    if n == 0 {
        return Some(Vec::new());
    }
    let echelle = a.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-300);
    for col in 0..n {
        let mut piv = col;
        let mut val = a[col * n + col].abs();
        for r in col + 1..n {
            let v = a[r * n + col].abs();
            if v > val {
                val = v;
                piv = r;
            }
        }
        if !(val > echelle * 1e-14) {
            return None;
        }
        if piv != col {
            for k in 0..n {
                a.swap(piv * n + k, col * n + k);
            }
            b.swap(piv, col);
        }
        let d = a[col * n + col];
        for r in col + 1..n {
            let f = a[r * n + col] / d;
            if f == 0.0 {
                continue;
            }
            for k in col..n {
                a[r * n + k] -= f * a[col * n + k];
            }
            b[r] -= f * b[col];
        }
    }
    let mut x = vec![0.0; n];
    for r in (0..n).rev() {
        let mut s = b[r];
        for k in r + 1..n {
            s -= a[r * n + k] * x[k];
        }
        x[r] = s / a[r * n + r];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// Une résolution linéaire : potentiels des nœuds et courant A→B dans chaque pièce.
fn resoudre_mna(
    modeles: &[Modele],
    pins: &[[usize; 2]],
    nn: usize,
) -> Option<(Vec<f64>, Vec<f64>)> {
    // Chaque morceau de circuit relié reçoit sa propre masse (potentiel 0).
    let mut dsu = Dsu::new(nn);
    for (m, p) in modeles.iter().zip(pins) {
        if !matches!(m, Modele::Ouvert) {
            dsu.union(p[0], p[1]);
        }
    }
    let mut masse_de = vec![usize::MAX; nn];
    let mut est_masse = vec![false; nn];
    // De préférence le pôle − d'un générateur.
    for (m, p) in modeles.iter().zip(pins) {
        if matches!(m, Modele::Source { .. }) {
            let r = dsu.find(p[1]);
            if masse_de[r] == usize::MAX {
                masse_de[r] = p[1];
                est_masse[p[1]] = true;
            }
        }
    }
    for n in 0..nn {
        let r = dsu.find(n);
        if masse_de[r] == usize::MAX {
            masse_de[r] = n;
            est_masse[n] = true;
        }
    }
    let mut idx = vec![usize::MAX; nn];
    let mut nv = 0;
    for n in 0..nn {
        if !est_masse[n] {
            idx[n] = nv;
            nv += 1;
        }
    }
    let sources: Vec<usize> = (0..modeles.len())
        .filter(|&k| matches!(modeles[k], Modele::Source { .. }))
        .collect();
    let total = nv + sources.len();
    let mut a = vec![0.0; total * total];
    let mut b = vec![0.0; total];
    let ajoute = |a: &mut Vec<f64>, r: usize, c: usize, v: f64| {
        if r != usize::MAX && c != usize::MAX {
            a[r * total + c] += v;
        }
    };
    for (m, p) in modeles.iter().zip(pins) {
        if let Modele::Conductance { g, i0 } = *m {
            let (ia, ib) = (idx[p[0]], idx[p[1]]);
            ajoute(&mut a, ia, ia, g);
            ajoute(&mut a, ib, ib, g);
            ajoute(&mut a, ia, ib, -g);
            ajoute(&mut a, ib, ia, -g);
            if ia != usize::MAX {
                b[ia] -= i0;
            }
            if ib != usize::MAX {
                b[ib] += i0;
            }
        }
    }
    for (s, &k) in sources.iter().enumerate() {
        let Modele::Source { e, r } = modeles[k] else {
            continue;
        };
        let j = nv + s; // inconnue : courant de A (+) vers B (−) à travers la source
        let (ia, ib) = (idx[pins[k][0]], idx[pins[k][1]]);
        ajoute(&mut a, ia, j, 1.0);
        ajoute(&mut a, ib, j, -1.0);
        ajoute(&mut a, j, ia, 1.0);
        ajoute(&mut a, j, ib, -1.0);
        a[j * total + j] -= r;
        b[j] = e;
    }
    let x = gauss(a, b, total)?;
    let v: Vec<f64> = (0..nn)
        .map(|n| if est_masse[n] { 0.0 } else { x[idx[n]] })
        .collect();
    let mut i_ab = vec![0.0; modeles.len()];
    let mut s = 0;
    for (k, m) in modeles.iter().enumerate() {
        i_ab[k] = match *m {
            Modele::Conductance { g, i0 } => g * (v[pins[k][0]] - v[pins[k][1]]) + i0,
            Modele::Source { .. } => {
                let val = x[nv + s];
                s += 1;
                val
            }
            Modele::Ouvert => 0.0,
        };
    }
    Some((v, i_ab))
}

fn majuscule(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(c) => c.to_uppercase().collect::<String>() + ch.as_str(),
        None => String::new(),
    }
}

/// « la lampe L1 »
fn designation(p: &Part) -> String {
    format!("{} {}", p.composant.article(), p.nom_affiche())
}

/// Calcule le régime continu du circuit.
pub fn resoudre(c: &Circuit) -> Solution {
    let duree = if c.duree_s.is_finite() && c.duree_s > 0.0 {
        c.duree_s
    } else {
        0.0
    };
    let np = c.parts.len();

    // --- Points de grille et nœuds électriques -------------------------------------------
    let mut pts: HashMap<Point, usize> = HashMap::new();
    let mut liste: Vec<Point> = Vec::new();
    let id = |p: Point, pts: &mut HashMap<Point, usize>, liste: &mut Vec<Point>| -> usize {
        *pts.entry(p).or_insert_with(|| {
            liste.push(p);
            liste.len() - 1
        })
    };
    let pins_pt: Vec<[usize; 2]> = c
        .parts
        .iter()
        .map(|p| {
            let [a, b] = p.bornes();
            [id(a, &mut pts, &mut liste), id(b, &mut pts, &mut liste)]
        })
        .collect();
    let fils_pt: Vec<[usize; 2]> = c
        .wires
        .iter()
        .map(|w| [id(w.a, &mut pts, &mut liste), id(w.b, &mut pts, &mut liste)])
        .collect();
    let npts = liste.len();
    let mut par_fils = Dsu::new(npts);
    for f in &fils_pt {
        par_fils.union(f[0], f[1]);
    }
    let mut noeud_de_racine = vec![usize::MAX; npts];
    let mut noeud_pt = vec![0usize; npts];
    let mut nn = 0;
    for p in 0..npts {
        let r = par_fils.find(p);
        if noeud_de_racine[r] == usize::MAX {
            noeud_de_racine[r] = nn;
            nn += 1;
        }
        noeud_pt[p] = noeud_de_racine[r];
    }
    let pins: Vec<[usize; 2]> = pins_pt
        .iter()
        .map(|p| [noeud_pt[p[0]], noeud_pt[p[1]]])
        .collect();

    let mut sol = Solution {
        pieces: c
            .parts
            .iter()
            .map(|p| ResultatPiece {
                nom: p.nom_affiche().to_string(),
                ..Default::default()
            })
            .collect(),
        courants_fils: vec![0.0; c.wires.len()],
        fils_court_circuit: vec![false; c.wires.len()],
        duree_s: duree,
        ..Default::default()
    };
    let mut messages: Vec<String> = Vec::new();

    // Bornes libres : un nœud qui ne touche qu'une seule borne de pièce.
    let mut bornes_par_noeud = vec![0usize; nn];
    for p in &pins {
        bornes_par_noeud[p[0]] += 1;
        bornes_par_noeud[p[1]] += 1;
    }
    for (k, p) in pins.iter().enumerate() {
        if p[0] != p[1] && (bornes_par_noeud[p[0]] == 1 || bornes_par_noeud[p[1]] == 1) {
            sol.pieces[k].borne_libre = true;
        }
    }

    let a_generateur = c
        .parts
        .iter()
        .any(|p| matches!(p.composant, Composant::Generateur { .. }));
    if np == 0 {
        sol.messages
            .push("Le circuit est vide : ajoute un générateur et des dipôles.".into());
        return sol;
    }

    // --- Itérations : diodes (état cohérent) puis fusibles (qui fondent) -----------------
    let est_diode =
        |p: &Part| matches!(p.composant, Composant::Del { .. } | Composant::Diode { .. });
    let mut diode_on = vec![false; np];
    let mut fondu: Vec<bool> = c
        .parts
        .iter()
        .map(|p| matches!(p.composant, Composant::Fusible { fondu: true, .. }))
        .collect();
    let mut courant_fusion = vec![0.0f64; np];
    let mut r_min_gen = 0.0;
    let mut resultat: Option<(Vec<f64>, Vec<f64>)> = None;
    let mut modeles: Vec<Modele> = Vec::new();

    'fusibles: for _ in 0..=np + 1 {
        let mut stable = false;
        for _ in 0..(4 * np + 20) {
            modeles = c
                .parts
                .iter()
                .enumerate()
                .map(|(k, p)| modele(p, diode_on[k], fondu[k], r_min_gen))
                .collect();
            let r = match resoudre_mna(&modeles, &pins, nn) {
                Some(r) => r,
                None if r_min_gen == 0.0 => {
                    // Sources idéales en boucle : on leur donne une petite résistance interne.
                    r_min_gen = R_MIN_GEN;
                    continue;
                }
                None => {
                    resultat = None;
                    break 'fusibles;
                }
            };
            let (v, i_ab) = &r;
            let mut change = false;
            // On ne bascule qu'une diode à la fois (la plus incohérente) pour éviter les
            // oscillations entre diodes en parallèle.
            let mut pire: Option<(usize, f64)> = None;
            for (k, p) in c.parts.iter().enumerate() {
                if !est_diode(p) {
                    continue;
                }
                let (seuil, inverse) = match p.composant {
                    Composant::Del { seuil, inverse, .. } | Composant::Diode { seuil, inverse } => {
                        (seuil, inverse)
                    }
                    _ => unreachable!(),
                };
                let s = sens_diode(inverse);
                let vak = s * (v[pins[k][0]] - v[pins[k][1]]);
                let iak = s * i_ab[k];
                let ecart = if diode_on[k] {
                    -iak
                } else {
                    vak - fini(seuil, 0.0).max(0.0)
                };
                if ecart > 1e-9 && pire.is_none_or(|(_, e)| ecart > e) {
                    pire = Some((k, ecart));
                }
            }
            if let Some((k, _)) = pire {
                diode_on[k] = !diode_on[k];
                change = true;
            }
            resultat = Some(r);
            if !change {
                stable = true;
                break;
            }
        }
        if !stable {
            messages.push(
                "Les diodes n'ont pas trouvé d'état stable : le résultat est approché.".into(),
            );
        }
        let Some((_, i_ab)) = &resultat else { break };
        let mut fond = false;
        for (k, p) in c.parts.iter().enumerate() {
            if let Composant::Fusible { i_max, .. } = p.composant {
                if !fondu[k] && i_ab[k].abs() > fini(i_max, f64::INFINITY).max(0.0) {
                    fondu[k] = true;
                    courant_fusion[k] = i_ab[k].abs();
                    fond = true;
                }
            }
        }
        if !fond {
            break;
        }
    }

    let Some((v, i_ab)) = resultat else {
        sol.messages
            .push("Le calcul n'a pas abouti : vérifie les branchements du circuit.".into());
        return sol;
    };

    // --- Chemins sans résistance (fils, ampèremètres, interrupteurs fermés, fusibles intacts)
    let mut sans_r = Dsu::new(npts);
    for f in &fils_pt {
        sans_r.union(f[0], f[1]);
    }
    for (k, p) in c.parts.iter().enumerate() {
        let conducteur = match p.composant {
            Composant::Amperemetre => true,
            Composant::Interrupteur { ferme } => ferme,
            Composant::Fusible { .. } => !fondu[k],
            _ => false,
        };
        if conducteur {
            sans_r.union(pins_pt[k][0], pins_pt[k][1]);
        }
    }

    // --- Résultats par pièce ------------------------------------------------------------
    let mut ensembles_cc: Vec<usize> = Vec::new();
    for (k, p) in c.parts.iter().enumerate() {
        let (va, vb) = (v[pins[k][0]], v[pins[k][1]]);
        let u_ab = va - vb;
        let i = i_ab[k];
        let res = &mut sol.pieces[k];
        res.fondu = fondu[k];
        let nom = designation(p);
        let court = sans_r.find(pins_pt[k][0]) == sans_r.find(pins_pt[k][1]);
        match &p.composant {
            Composant::Generateur { u, .. } => {
                let e = fini(*u, 0.0);
                let r = match modeles[k] {
                    Modele::Source { r, .. } => r,
                    _ => 0.0,
                };
                let i_sort = -i;
                res.tension = u_ab;
                res.intensite = i_sort;
                res.puissance = u_ab * i_sort;
                sol.energie_fournie += e * i_sort * duree;
                sol.energie_pertes_internes += r * i_sort * i_sort * duree;
                let effondre =
                    e.abs() > 1e-9 && i_sort.abs() > I_NUL && u_ab.abs() < 0.02 * e.abs();
                res.court_circuitee = court || effondre;
                if res.court_circuitee && e.abs() > 1e-9 {
                    sol.court_circuit = true;
                    res.etat = "court-circuit".into();
                    ensembles_cc.push(sans_r.find(pins_pt[k][0]));
                    messages.push(format!(
                        "Court-circuit : le générateur {} est relié à lui-même par un fil.",
                        p.nom_affiche()
                    ));
                    if i_sort.abs() > 1.0 {
                        messages.push(format!(
                            "Le courant est énorme ({}) : le générateur chauffe et s'use très vite. C'est dangereux !",
                            formater(i_sort.abs(), Unite::Ampere)
                        ));
                    }
                } else if i_sort.abs() > I_NUL {
                    res.etat = "débite".into();
                    res.actif = true;
                } else {
                    res.etat = "à vide".into();
                }
            }
            _ => {
                res.tension = u_ab;
                res.intensite = i;
                res.puissance = u_ab * i;
                res.court_circuitee = court
                    && !matches!(
                        p.composant,
                        Composant::Amperemetre
                            | Composant::Interrupteur { .. }
                            | Composant::Fusible { .. }
                    );
                let ia = i.abs();
                match &p.composant {
                    Composant::Resistance { .. } => {
                        res.etat = if ia > I_NUL {
                            "chauffe".into()
                        } else {
                            "aucun courant".into()
                        };
                    }
                    Composant::Lampe { p_nom, .. } => {
                        let pn = fini(*p_nom, 0.0);
                        let ratio = if pn > 0.0 {
                            res.puissance / pn
                        } else if ia > I_NUL {
                            1.0
                        } else {
                            0.0
                        };
                        res.luminosite = if ratio >= 0.1 {
                            ratio.min(1.0).sqrt() as f32
                        } else {
                            0.0
                        };
                        res.actif = ratio >= 0.1;
                        res.etat = if ratio < 0.1 {
                            "éteinte".into()
                        } else if ratio < 0.6 {
                            "brille faiblement".into()
                        } else if ratio <= 1.3 {
                            "brille normalement".into()
                        } else {
                            "brille trop fort".into()
                        };
                        if ratio > 1.3 {
                            messages.push(format!(
                                "{} est en surtension : elle brille trop et risque de griller.",
                                majuscule(&nom)
                            ));
                        }
                    }
                    Composant::Interrupteur { ferme } => {
                        res.etat = if *ferme {
                            "fermé".into()
                        } else {
                            "ouvert".into()
                        };
                    }
                    Composant::Del { inverse, .. } | Composant::Diode { inverse, .. } => {
                        let is_del = matches!(p.composant, Composant::Del { .. });
                        let i_max = match p.composant {
                            Composant::Del { i_max, .. } => fini(i_max, f64::INFINITY),
                            _ => f64::INFINITY,
                        };
                        let s = sens_diode(*inverse);
                        let vak = s * u_ab;
                        let iak = s * i;
                        if diode_on[k] && iak > I_NUL {
                            if is_del {
                                let imax = i_max.max(1e-6);
                                res.luminosite = (iak / 0.02).min(1.0) as f32;
                                res.actif = true;
                                if iak > imax {
                                    res.etat = "allumée, courant trop fort".into();
                                    messages.push(format!(
                                        "La DEL {} est traversée par un courant trop fort ({}) : ajoute une résistance de protection.",
                                        p.nom_affiche(),
                                        formater(iak, Unite::Ampere)
                                    ));
                                } else {
                                    res.etat = "allumée".into();
                                }
                            } else {
                                res.etat = "passante".into();
                                res.actif = true;
                            }
                        } else if vak < -0.1 {
                            res.etat = "bloquée".into();
                            if is_del {
                                messages.push(format!(
                                    "La DEL {} est branchée à l'envers : elle ne s'allume pas.",
                                    p.nom_affiche()
                                ));
                            } else {
                                messages.push(format!(
                                    "La diode {} est branchée en sens inverse : elle est bloquée et ne laisse pas passer le courant.",
                                    p.nom_affiche()
                                ));
                            }
                        } else if is_del {
                            res.etat = "éteinte".into();
                        } else {
                            res.etat = "bloquée".into();
                        }
                    }
                    Composant::Moteur { i_seuil, .. } => {
                        if ia >= fini(*i_seuil, 0.0).max(I_NUL) {
                            res.actif = true;
                            res.etat = if i >= 0.0 {
                                "tourne".into()
                            } else {
                                "tourne (dans l'autre sens)".into()
                            };
                        } else if ia > I_NUL {
                            res.etat = "ne tourne pas".into();
                            messages.push(format!(
                                "Le moteur {} est parcouru par un courant trop faible pour tourner.",
                                p.nom_affiche()
                            ));
                        } else {
                            res.etat = "à l'arrêt".into();
                        }
                    }
                    Composant::Buzzer { i_seuil, .. } => {
                        if ia >= fini(*i_seuil, 0.0).max(I_NUL) {
                            res.actif = true;
                            res.etat = "sonne".into();
                        } else {
                            res.etat = "muet".into();
                        }
                    }
                    Composant::Amperemetre => {
                        res.etat = format!("mesure {}", formater(i, Unite::Ampere));
                    }
                    Composant::Voltmetre => {
                        res.etat = format!("mesure {}", formater(u_ab, Unite::Volt));
                    }
                    Composant::Fusible { i_max, .. } => {
                        if fondu[k] {
                            res.etat = "fondu".into();
                            if courant_fusion[k] > 0.0 {
                                messages.push(format!(
                                    "Le fusible {} a fondu : le courant ({}) dépassait son calibre ({}). Il protège le circuit.",
                                    p.nom_affiche(),
                                    formater(courant_fusion[k], Unite::Ampere),
                                    formater(*i_max, Unite::Ampere)
                                ));
                            } else {
                                messages.push(format!(
                                    "Le fusible {} est fondu : il coupe le circuit.",
                                    p.nom_affiche()
                                ));
                            }
                        } else {
                            res.etat = "intact".into();
                        }
                    }
                    Composant::Generateur { .. } => unreachable!(),
                }
                if res.court_circuitee {
                    res.actif = false;
                    res.luminosite = 0.0;
                    messages.push(format!(
                        "{} est court-circuité{} : le courant passe par le fil et l'évite.",
                        majuscule(&nom),
                        if p.composant.feminin() { "e" } else { "" }
                    ));
                }
                sol.energie_recue += res.puissance * duree;
                if res.actif
                    && matches!(
                        p.composant,
                        Composant::Lampe { .. }
                            | Composant::Del { .. }
                            | Composant::Moteur { .. }
                            | Composant::Buzzer { .. }
                    )
                {
                    sol.energie_utile += res.puissance * duree;
                }
            }
        }
        res.energie = res.puissance * duree;
    }

    // --- Courants dans les fils (arbre couvrant de chaque nœud) --------------------------
    let mut injection = vec![0.0f64; npts]; // courant qui entre dans le point depuis les pièces
    for k in 0..np {
        injection[pins_pt[k][1]] += i_ab[k];
        injection[pins_pt[k][0]] -= i_ab[k];
    }
    let mut voisins: Vec<Vec<(usize, usize)>> = vec![Vec::new(); npts];
    for (w, f) in fils_pt.iter().enumerate() {
        if f[0] != f[1] {
            voisins[f[0]].push((f[1], w));
            voisins[f[1]].push((f[0], w));
        }
    }
    let mut vu = vec![false; npts];
    let mut parent: Vec<Option<(usize, usize)>> = vec![None; npts]; // (point parent, fil)
    let mut ordre = Vec::with_capacity(npts);
    for depart in 0..npts {
        if vu[depart] {
            continue;
        }
        vu[depart] = true;
        let debut = ordre.len();
        ordre.push(depart);
        let mut t = debut;
        while t < ordre.len() {
            let p = ordre[t];
            t += 1;
            for &(q, w) in &voisins[p] {
                if !vu[q] {
                    vu[q] = true;
                    parent[q] = Some((p, w));
                    ordre.push(q);
                }
            }
        }
    }
    let mut flux = injection;
    for &p in ordre.iter().rev() {
        if let Some((q, w)) = parent[p] {
            // Le courant qui sort du sous-arbre de p part vers q par le fil w.
            let f = flux[p];
            sol.courants_fils[w] = if fils_pt[w][0] == p { f } else { -f };
            flux[q] += f;
        }
    }
    for (w, f) in fils_pt.iter().enumerate() {
        let r = sans_r.find(f[0]);
        sol.fils_court_circuit[w] = ensembles_cc.contains(&r) && sol.courants_fils[w].abs() > I_NUL;
    }

    // --- Bilan et messages globaux -------------------------------------------------------
    sol.energie_joule = sol.energie_recue - sol.energie_utile;
    sol.rendement = if sol.energie_fournie > 1e-12 {
        (sol.energie_utile / sol.energie_fournie * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    if !a_generateur {
        messages.push("Il n'y a pas de générateur : aucun courant ne peut circuler.".into());
    } else if !sol.court_circuit {
        let debit = c.parts.iter().zip(&sol.pieces).any(|(p, r)| {
            matches!(p.composant, Composant::Generateur { .. }) && r.intensite.abs() > I_NUL
        });
        if !debit {
            sol.circuit_ouvert = true;
            messages.push("Le circuit est ouvert : aucun courant ne circule.".into());
            for p in &c.parts {
                if matches!(p.composant, Composant::Interrupteur { ferme: false }) {
                    messages.push(format!(
                        "L'interrupteur {} est ouvert : il coupe le circuit.",
                        p.nom_affiche()
                    ));
                }
            }
        }
    }
    for (p, r) in c.parts.iter().zip(&sol.pieces) {
        if r.borne_libre {
            messages.push(format!(
                "Une borne de {} n'est reliée à rien.",
                designation(p)
            ));
        }
    }

    // Garde-fou : aucune valeur non finie ne sort du module.
    let propre = |x: &mut f64| {
        if !x.is_finite() {
            *x = 0.0;
        }
    };
    for r in &mut sol.pieces {
        propre(&mut r.tension);
        propre(&mut r.intensite);
        propre(&mut r.puissance);
        propre(&mut r.energie);
    }
    sol.courants_fils.iter_mut().for_each(propre);
    for x in [
        &mut sol.energie_fournie,
        &mut sol.energie_pertes_internes,
        &mut sol.energie_recue,
        &mut sol.energie_utile,
        &mut sol.energie_joule,
        &mut sol.rendement,
    ] {
        propre(x);
    }

    for m in messages {
        if !sol.messages.contains(&m) {
            sol.messages.push(m);
        }
    }
    sol
}

// ---------------------------------------------------------------------------------------------
// Mise en forme à la française
// ---------------------------------------------------------------------------------------------

/// Les unités reconnues par [`formater`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unite {
    Volt,
    Ampere,
    Watt,
    Joule,
    /// La valeur est déjà en wattheures.
    WattHeure,
    Ohm,
    Seconde,
}

/// Un nombre à `sig` chiffres significatifs, virgule décimale, sans zéros inutiles.
fn nombre_fr(v: f64, sig: i32) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    if v.abs() < 1e-12 {
        return "0".into();
    }
    let mag = v.abs().log10().floor() as i32;
    let dec = (sig - 1 - mag).clamp(0, 6) as usize;
    let mut s = format!("{:.*}", dec, v);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" {
        s = "0".into();
    }
    // Espace fine entre les milliers pour les grands nombres entiers.
    let (signe, corps) = match s.strip_prefix('-') {
        Some(r) => ("−", r.to_string()),
        None => ("", s.clone()),
    };
    let (entier, frac) = match corps.split_once('.') {
        Some((e, f)) => (e.to_string(), Some(f.to_string())),
        None => (corps, None),
    };
    let mut groupe = String::new();
    let n = entier.len();
    for (i, ch) in entier.chars().enumerate() {
        if i > 0 && (n - i) % 3 == 0 && n > 4 {
            groupe.push('\u{202F}');
        }
        groupe.push(ch);
    }
    match frac {
        Some(f) => format!("{signe}{groupe},{f}"),
        None => format!("{signe}{groupe}"),
    }
}

/// Formate une valeur physique à la française avec un multiple adapté
/// (V/mV, A/mA/µA, W/mW/kW, J/mJ/kJ/MJ, Wh/mWh/kWh, Ω/kΩ/MΩ, s).
pub fn formater(v: f64, unite: Unite) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let a = v.abs();
    let (val, u) = match unite {
        Unite::Volt => {
            if a > 0.0 && a < 0.1 {
                (v * 1e3, "mV")
            } else if a >= 1e4 {
                (v / 1e3, "kV")
            } else {
                (v, "V")
            }
        }
        Unite::Ampere => {
            if a < 1e-9 {
                (0.0, "A")
            } else if a < 1e-3 {
                (v * 1e6, "µA")
            } else if a < 1.0 {
                (v * 1e3, "mA")
            } else {
                (v, "A")
            }
        }
        Unite::Watt => {
            if a > 0.0 && a < 0.1 {
                (v * 1e3, "mW")
            } else if a >= 1e3 {
                (v / 1e3, "kW")
            } else {
                (v, "W")
            }
        }
        Unite::Joule => {
            if a > 0.0 && a < 0.1 {
                (v * 1e3, "mJ")
            } else if a >= 1e6 {
                (v / 1e6, "MJ")
            } else if a >= 1e3 {
                (v / 1e3, "kJ")
            } else {
                (v, "J")
            }
        }
        Unite::WattHeure => {
            if a > 0.0 && a < 0.1 {
                (v * 1e3, "mWh")
            } else if a >= 1e3 {
                (v / 1e3, "kWh")
            } else {
                (v, "Wh")
            }
        }
        Unite::Ohm => {
            if a >= 1e6 {
                (v / 1e6, "MΩ")
            } else if a >= 1e3 {
                (v / 1e3, "kΩ")
            } else {
                (v, "Ω")
            }
        }
        Unite::Seconde => (v, "s"),
    };
    format!("{} {u}", nombre_fr(val, 3))
}

/// Une énergie en joules, suivie de son équivalent en wattheures : « 360 J (0,1 Wh) ».
pub fn formater_energie(joules: f64) -> String {
    format!(
        "{} ({})",
        formater(joules, Unite::Joule),
        formater(joules / 3600.0, Unite::WattHeure)
    )
}

/// Un pourcentage : « 45,2 % ».
pub fn formater_pourcent(p: f64) -> String {
    format!("{}\u{00A0}%", nombre_fr(p, 3))
}

// ---------------------------------------------------------------------------------------------
// Dessin SVG
// ---------------------------------------------------------------------------------------------

const ENCRE: &str = "#1A1512";
const HALO: &str = "#FFE14D";
const COURANT: &str = "#FF6A1A";
const DANGER: &str = "#E5484D";
const POLICE: &str = "Montserrat";

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            _ => o.push(ch),
        }
    }
    o
}

/// Un nombre pour un attribut SVG (jamais NaN).
fn n(v: f32) -> String {
    let v = if v.is_finite() { v } else { 0.0 };
    let s = format!("{:.2}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" {
        "0".into()
    } else {
        s.to_string()
    }
}

/// Repère local d'une pièce : x le long de la pièce (0 en A, 2·cell en B), y à sa gauche.
struct Repere {
    ox: f32,
    oy: f32,
    cos: f32,
    sin: f32,
    deg: u16,
}

impl Repere {
    fn new(p: &Part, c: f32) -> Self {
        let (dx, dy) = direction(p.rot);
        Repere {
            ox: p.x as f32 * c,
            oy: p.y as f32 * c,
            cos: dx as f32,
            sin: dy as f32,
            deg: quart(p.rot) as u16 * 90,
        }
    }
    fn global(&self, lx: f32, ly: f32) -> (f32, f32) {
        (
            self.ox + self.cos * lx - self.sin * ly,
            self.oy + self.sin * lx + self.cos * ly,
        )
    }
}

fn texte(
    out: &mut String,
    x: f32,
    y: f32,
    taille: f32,
    ancre: &str,
    poids: u16,
    couleur: &str,
    contenu: &str,
) {
    let _ = write!(
        out,
        r#"<text x="{}" y="{}" font-family="{POLICE}" font-size="{}" font-weight="{poids}" text-anchor="{ancre}" fill="{couleur}" stroke="none">{}</text>"#,
        n(x),
        n(y),
        n(taille),
        esc(contenu)
    );
}

fn ligne(out: &mut String, x1: f32, y1: f32, x2: f32, y2: f32) {
    let _ = write!(
        out,
        r#"<line x1="{}" y1="{}" x2="{}" y2="{}"/>"#,
        n(x1),
        n(y1),
        n(x2),
        n(y2)
    );
}

/// Le symbole d'une pièce, dans son repère local (la transformation est posée par l'appelant).
fn symbole(out: &mut String, p: &Part, c: f32) {
    let m = c; // milieu
    let l = 2.0 * c;
    let fils = |out: &mut String, demi: f32| {
        ligne(out, 0.0, 0.0, m - demi, 0.0);
        ligne(out, m + demi, 0.0, l, 0.0);
    };
    let cercle = |out: &mut String, fond: &str| {
        let _ = write!(
            out,
            r#"<circle cx="{}" cy="0" r="{}" fill="{fond}"/>"#,
            n(m),
            n(0.4 * c)
        );
    };
    match &p.composant {
        Composant::Generateur { .. } => {
            let e = 0.1 * c;
            fils(out, e);
            // Grand trait mince : pôle + (borne A) ; petit trait épais : pôle −.
            ligne(out, m - e, -0.45 * c, m - e, 0.45 * c);
            let _ = write!(
                out,
                r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke-width="5"/>"#,
                n(m + e),
                n(-0.22 * c),
                n(m + e),
                n(0.22 * c)
            );
        }
        Composant::Resistance { .. } => {
            fils(out, 0.45 * c);
            let _ = write!(
                out,
                r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#FFFFFF"/>"##,
                n(m - 0.45 * c),
                n(-0.18 * c),
                n(0.9 * c),
                n(0.36 * c)
            );
        }
        Composant::Lampe { .. } => {
            fils(out, 0.4 * c);
            cercle(out, "none");
            let d = 0.4 * c * std::f32::consts::FRAC_1_SQRT_2;
            ligne(out, m - d, -d, m + d, d);
            ligne(out, m - d, d, m + d, -d);
        }
        Composant::Interrupteur { ferme } => {
            let d = 0.45 * c;
            fils(out, d);
            if *ferme {
                ligne(out, m - d, 0.0, m + d, 0.0);
            } else {
                ligne(out, m - d, 0.0, m + d * 0.9, -0.45 * c);
            }
            for x in [m - d, m + d] {
                let _ = write!(
                    out,
                    r##"<circle cx="{}" cy="0" r="2.5" fill="#FFFFFF"/>"##,
                    n(x)
                );
            }
        }
        Composant::Del { inverse, .. } | Composant::Diode { inverse, .. } => {
            let s = if *inverse { -1.0 } else { 1.0 };
            let h = 0.3 * c;
            ligne(out, 0.0, 0.0, l, 0.0);
            let _ = write!(
                out,
                r##"<polygon points="{},{} {},{} {},0" fill="#FFFFFF"/>"##,
                n(m - s * h),
                n(-h),
                n(m - s * h),
                n(h),
                n(m + s * h)
            );
            ligne(out, m + s * h, -h, m + s * h, h);
            if matches!(p.composant, Composant::Del { .. }) {
                // Deux flèches qui sortent : la DEL émet de la lumière.
                for dx in [-0.12 * c, 0.12 * c] {
                    let (x1, y1) = (m + dx, -0.38 * c);
                    let (x2, y2) = (x1 + 0.25 * c, y1 - 0.3 * c);
                    ligne(out, x1, y1, x2, y2);
                    let _ = write!(
                        out,
                        r#"<polyline points="{},{} {},{} {},{}" fill="none"/>"#,
                        n(x2 - 0.13 * c),
                        n(y2 + 0.01 * c),
                        n(x2),
                        n(y2),
                        n(x2 - 0.02 * c),
                        n(y2 + 0.13 * c)
                    );
                }
            }
        }
        Composant::Moteur { .. } | Composant::Amperemetre | Composant::Voltmetre => {
            fils(out, 0.4 * c);
            cercle(out, "#FFFFFF");
        }
        Composant::Buzzer { .. } => {
            let d = 0.35 * c;
            fils(out, d);
            // Dôme posé sur le fil, et deux petites ondes sonores.
            let _ = write!(
                out,
                r##"<path d="M {} 0 A {} {} 0 0 1 {} 0 Z" fill="#FFFFFF"/>"##,
                n(m - d),
                n(d),
                n(d),
                n(m + d)
            );
            for r in [0.5 * c, 0.65 * c] {
                let _ = write!(
                    out,
                    r#"<path d="M {} {} A {} {} 0 0 1 {} {}" fill="none"/>"#,
                    n(m + r * 0.5),
                    n(-r * 0.866),
                    n(r),
                    n(r),
                    n(m + r * 0.866),
                    n(-r * 0.5)
                );
            }
        }
        Composant::Fusible { .. } => {
            ligne(out, 0.0, 0.0, l, 0.0);
            let _ = write!(
                out,
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="none"/>"#,
                n(m - 0.45 * c),
                n(-0.15 * c),
                n(0.9 * c),
                n(0.3 * c)
            );
        }
    }
}

/// Le corps du dessin SVG (sans la balise `<svg>`), coordonnées en pixels :
/// le point de grille (x, y) est en (x·cell_px, y·cell_px).
pub fn svg_body(c: &Circuit, sol: Option<&Solution>, cell_px: f32) -> String {
    let cell = if cell_px.is_finite() && cell_px > 1.0 {
        cell_px
    } else {
        40.0
    };
    let sol =
        sol.filter(|s| s.pieces.len() == c.parts.len() && s.courants_fils.len() == c.wires.len());
    let mut out = String::new();
    let _ = write!(
        out,
        r#"<g fill="none" stroke="{ENCRE}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#
    );

    // Fils.
    for (w, f) in c.wires.iter().enumerate() {
        let rouge = sol.is_some_and(|s| s.fils_court_circuit.get(w).copied().unwrap_or(false));
        let _ = write!(
            out,
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}"{}/>"#,
            n(f.a.x as f32 * cell),
            n(f.a.y as f32 * cell),
            n(f.b.x as f32 * cell),
            n(f.b.y as f32 * cell),
            if rouge {
                format!(r#" stroke="{DANGER}" stroke-width="3""#)
            } else {
                String::new()
            }
        );
    }

    // Points de jonction (au moins trois branchements).
    let mut compte: HashMap<Point, u32> = HashMap::new();
    for f in &c.wires {
        if f.a != f.b {
            *compte.entry(f.a).or_default() += 1;
            *compte.entry(f.b).or_default() += 1;
        }
    }
    for p in &c.parts {
        for b in p.bornes() {
            *compte.entry(b).or_default() += 1;
        }
    }
    let mut jonctions: Vec<Point> = compte
        .into_iter()
        .filter(|&(_, k)| k >= 3)
        .map(|(p, _)| p)
        .collect();
    jonctions.sort_by_key(|p| (p.y, p.x));
    for p in jonctions {
        let _ = write!(
            out,
            r#"<circle cx="{}" cy="{}" r="3.5" fill="{ENCRE}" stroke="none"/>"#,
            n(p.x as f32 * cell),
            n(p.y as f32 * cell)
        );
    }

    // Halos des lampes et DEL allumées (sous les symboles).
    if let Some(s) = sol {
        for (p, r) in c.parts.iter().zip(&s.pieces) {
            if r.luminosite > 0.0
                && matches!(p.composant, Composant::Lampe { .. } | Composant::Del { .. })
            {
                let (cx, cy) = p.centre();
                let (cx, cy) = (cx * cell, cy * cell);
                let o = 0.25 + 0.55 * r.luminosite.clamp(0.0, 1.0);
                let _ = write!(
                    out,
                    r#"<circle cx="{}" cy="{}" r="{}" fill="{HALO}" fill-opacity="{}" stroke="none"/>"#,
                    n(cx),
                    n(cy),
                    n(0.85 * cell),
                    n(o * 0.45)
                );
                let _ = write!(
                    out,
                    r#"<circle cx="{}" cy="{}" r="{}" fill="{HALO}" fill-opacity="{}" stroke="none"/>"#,
                    n(cx),
                    n(cy),
                    n(0.6 * cell),
                    n(o)
                );
            }
        }
    }

    // Symboles.
    for (k, p) in c.parts.iter().enumerate() {
        let rep = Repere::new(p, cell);
        let rouge = sol.is_some_and(|s| {
            matches!(p.composant, Composant::Generateur { .. }) && s.pieces[k].court_circuitee
        });
        let _ = write!(
            out,
            r#"<g transform="translate({} {}) rotate({})"{}>"#,
            n(rep.ox),
            n(rep.oy),
            rep.deg,
            if rouge {
                format!(r#" stroke="{DANGER}""#)
            } else {
                String::new()
            }
        );
        symbole(&mut out, p, cell);
        out.push_str("</g>");
        // Textes jamais tournés : lettres dans les cercles, signes du générateur.
        let couleur = if rouge { DANGER } else { ENCRE };
        let lettre = match p.composant {
            Composant::Moteur { .. } => Some("M"),
            Composant::Amperemetre => Some("A"),
            Composant::Voltmetre => Some("V"),
            _ => None,
        };
        if let Some(lt) = lettre {
            let (x, y) = rep.global(cell, 0.0);
            texte(
                &mut out,
                x,
                y + 0.15 * cell,
                0.42 * cell,
                "middle",
                700,
                couleur,
                lt,
            );
        }
        if matches!(p.composant, Composant::Generateur { .. }) {
            let (x, y) = rep.global(cell - 0.38 * cell, -0.42 * cell);
            texte(
                &mut out,
                x,
                y + 0.1 * cell,
                0.34 * cell,
                "middle",
                700,
                couleur,
                "+",
            );
            let (x, y) = rep.global(cell + 0.38 * cell, -0.42 * cell);
            texte(
                &mut out,
                x,
                y + 0.1 * cell,
                0.34 * cell,
                "middle",
                700,
                couleur,
                "−",
            );
        }
    }

    // Flèches de courant sur les fils (sens conventionnel).
    if let Some(s) = sol {
        for (w, f) in c.wires.iter().enumerate() {
            let i = s.courants_fils[w];
            if !(i.abs() > I_NUL) {
                continue;
            }
            let (ax, ay) = (f.a.x as f32 * cell, f.a.y as f32 * cell);
            let (bx, by) = (f.b.x as f32 * cell, f.b.y as f32 * cell);
            let long = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
            if long < 1.0 {
                continue;
            }
            let sg = if i > 0.0 { 1.0 } else { -1.0 };
            let (ux, uy) = (sg * (bx - ax) / long, sg * (by - ay) / long);
            let nb = ((long / (3.0 * cell)).floor() as usize).max(1);
            let t = 0.16 * cell;
            let couleur = if s.fils_court_circuit.get(w).copied().unwrap_or(false) {
                DANGER
            } else {
                COURANT
            };
            for j in 0..nb {
                let f = (j as f32 + 0.5) / nb as f32;
                let (mx, my) = (ax + (bx - ax) * f, ay + (by - ay) * f);
                let _ = write!(
                    out,
                    r#"<polygon points="{},{} {},{} {},{}" fill="{couleur}" stroke="none"/>"#,
                    n(mx + ux * t),
                    n(my + uy * t),
                    n(mx - ux * t - uy * t * 0.75),
                    n(my - uy * t + ux * t * 0.75),
                    n(mx - ux * t + uy * t * 0.75),
                    n(my - uy * t - ux * t * 0.75)
                );
            }
        }
    }

    // Étiquettes : nom d'un côté, valeurs de l'autre.
    let petite = 0.26 * cell;
    for (k, p) in c.parts.iter().enumerate() {
        let (cx, cy) = p.centre();
        let (cx, cy) = (cx * cell, cy * cell);
        let horizontal = quart(p.rot) % 2 == 0;
        let res = sol.map(|s| &s.pieces[k]);
        let cc_gen = res.is_some_and(|r| {
            r.court_circuitee && matches!(p.composant, Composant::Generateur { .. })
        });
        let couleur_nom = if cc_gen { DANGER } else { ENCRE };
        let mut lignes: Vec<(String, &str)> = Vec::new();
        if let Some(r) = res {
            let signe = matches!(p.composant, Composant::Amperemetre | Composant::Voltmetre);
            let val = |x: f64| if signe { x } else { x.abs() };
            let montre_u = !matches!(p.composant, Composant::Amperemetre);
            let montre_i = !matches!(p.composant, Composant::Voltmetre);
            if montre_u {
                lignes.push((
                    format!("U = {}", formater(val(r.tension), Unite::Volt)),
                    ENCRE,
                ));
            }
            if montre_i {
                lignes.push((
                    format!("I = {}", formater(val(r.intensite), Unite::Ampere)),
                    ENCRE,
                ));
            }
            if cc_gen {
                lignes.push(("Court-circuit !".into(), DANGER));
            } else if r.fondu {
                lignes.push(("fondu".into(), DANGER));
            }
        }
        if horizontal {
            texte(
                &mut out,
                cx,
                cy - 0.62 * cell,
                0.3 * cell,
                "middle",
                700,
                couleur_nom,
                p.nom_affiche(),
            );
            for (j, (t, col)) in lignes.iter().enumerate() {
                texte(
                    &mut out,
                    cx,
                    cy + 0.78 * cell + j as f32 * petite * 1.2,
                    petite,
                    "middle",
                    500,
                    col,
                    t,
                );
            }
        } else {
            texte(
                &mut out,
                cx - 0.62 * cell,
                cy + 0.1 * cell,
                0.3 * cell,
                "end",
                700,
                couleur_nom,
                p.nom_affiche(),
            );
            let h = lignes.len() as f32 * petite * 1.2;
            for (j, (t, col)) in lignes.iter().enumerate() {
                let y = cy - h / 2.0 + petite + j as f32 * petite * 1.2;
                texte(&mut out, cx + 0.62 * cell, y, petite, "start", 500, col, t);
            }
        }
    }

    out.push_str("</g>");
    out
}

/// Un document SVG complet, avec un viewBox ajusté au contenu (plus une marge).
pub fn svg(c: &Circuit, sol: Option<&Solution>, cell_px: f32) -> String {
    let cell = if cell_px.is_finite() && cell_px > 1.0 {
        cell_px
    } else {
        40.0
    };
    let mut pts: Vec<Point> = c.wires.iter().flat_map(|w| [w.a, w.b]).collect();
    pts.extend(c.parts.iter().flat_map(|p| p.bornes()));
    let (x0, y0, x1, y1) = if pts.is_empty() {
        (0.0, 0.0, 10.0 * cell, 6.0 * cell)
    } else {
        let minx = pts.iter().map(|p| p.x).min().unwrap_or(0) as f32;
        let maxx = pts.iter().map(|p| p.x).max().unwrap_or(0) as f32;
        let miny = pts.iter().map(|p| p.y).min().unwrap_or(0) as f32;
        let maxy = pts.iter().map(|p| p.y).max().unwrap_or(0) as f32;
        let marge = 1.5 * cell;
        (
            minx * cell - marge,
            miny * cell - marge,
            maxx * cell + marge + cell * 0.5,
            maxy * cell + marge,
        )
    };
    let (w, h) = (x1 - x0, y1 - y0);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}" width="{}" height="{}">{}</svg>"#,
        n(x0),
        n(y0),
        n(w),
        n(h),
        n(w),
        n(h),
        svg_body(c, sol, cell)
    )
}

// ---------------------------------------------------------------------------------------------
// Exemples
// ---------------------------------------------------------------------------------------------

/// Les exemples prêts : (nom pour [`exemple`], libellé).
pub const EXEMPLES: &[(&str, &str)] = &[
    ("serie", "Circuit en série"),
    ("derivation", "Lampes en dérivation"),
    ("del", "DEL et résistance de protection"),
    ("court-circuit", "Court-circuit"),
    ("interrupteur", "Interrupteur ouvert"),
    ("moteur", "Moteur"),
    ("mesures", "Ampèremètre et voltmètre"),
    ("fusible", "Fusible qui protège"),
];

fn p(x: i32, y: i32) -> Point {
    Point::new(x, y)
}

/// Boucle simple : générateur vertical à gauche (+ en haut), `haut` en série sur le fil du haut
/// (deux pièces horizontales au plus, en x = 2 et x = 5), `droite` verticale à droite.
fn boucle(haut: Vec<Composant>, droite: Composant) -> Circuit {
    let mut c = Circuit::nouveau();
    c.ajouter(Composant::Generateur { u: 6.0, r: 1.0 }, 0, 1, 90);
    let mut x = 0;
    let mut chemin = vec![p(0, 1), p(0, 0)];
    for (j, comp) in haut.into_iter().enumerate() {
        let debut = 2 + 3 * j as i32;
        chemin.push(p(debut, 0));
        c.relier_chemin(&chemin);
        c.ajouter(comp, debut, 0, 0);
        x = debut + 2;
        chemin = vec![p(x, 0)];
    }
    let xd = (x + 2).max(6);
    chemin.extend([p(xd, 0), p(xd, 1)]);
    c.relier_chemin(&chemin);
    c.ajouter(droite, xd, 1, 90);
    c.relier_chemin(&[p(xd, 3), p(xd, 4), p(0, 4), p(0, 3)]);
    c
}

/// Un circuit d'exemple, ou `None` si le nom est inconnu (voir [`EXEMPLES`]).
pub fn exemple(nom: &str) -> Option<Circuit> {
    let lampe = || Composant::Lampe {
        r: d_r_lampe(),
        p_nom: d_p_lampe(),
    };
    let c = match nom {
        "serie" => boucle(vec![lampe()], Composant::Resistance { r: 20.0 }),
        "derivation" => {
            let mut c = Circuit::nouveau();
            c.ajouter(Composant::Generateur { u: 6.0, r: 1.0 }, 0, 1, 90);
            c.ajouter(lampe(), 4, 1, 90);
            c.ajouter(lampe(), 8, 1, 90);
            c.relier_chemin(&[p(0, 1), p(0, 0), p(4, 0), p(4, 1)]);
            c.relier_chemin(&[p(4, 0), p(8, 0), p(8, 1)]);
            c.relier_chemin(&[p(0, 3), p(0, 4), p(4, 4), p(4, 3)]);
            c.relier_chemin(&[p(4, 4), p(8, 4), p(8, 3)]);
            c
        }
        "del" => boucle(
            vec![Composant::Resistance { r: 220.0 }],
            Composant::Del {
                seuil: d_seuil_del(),
                inverse: false,
                i_max: d_imax_del(),
            },
        ),
        "court-circuit" => {
            let mut c = Circuit::nouveau();
            c.ajouter(Composant::Generateur { u: 6.0, r: 1.0 }, 0, 1, 90);
            c.ajouter(lampe(), 7, 1, 90);
            c.relier_chemin(&[p(0, 1), p(0, 0), p(4, 0), p(7, 0), p(7, 1)]);
            c.relier_chemin(&[p(0, 3), p(0, 4), p(4, 4), p(7, 4), p(7, 3)]);
            // Le fil qui court-circuite le générateur.
            c.relier(p(4, 0), p(4, 4));
            c
        }
        "interrupteur" => boucle(vec![Composant::Interrupteur { ferme: false }], lampe()),
        "moteur" => boucle(
            vec![Composant::Interrupteur { ferme: true }],
            Composant::Moteur {
                r: d_r_moteur(),
                i_seuil: d_iseuil_moteur(),
            },
        ),
        "mesures" => {
            let mut c = boucle(vec![Composant::Amperemetre], lampe());
            // Voltmètre en dérivation aux bornes de la lampe (x = 6, de y = 1 à y = 3), posé en x = 10.
            c.ajouter(Composant::Voltmetre, 10, 1, 90);
            c.relier_chemin(&[p(6, 1), p(10, 1)]);
            c.relier_chemin(&[p(6, 3), p(10, 3)]);
            c
        }
        "fusible" => {
            let mut c = boucle(
                vec![Composant::Fusible {
                    i_max: 0.5,
                    fondu: false,
                }],
                lampe(),
            );
            // Un fil posé par erreur aux bornes de la lampe : sans le fusible, court-circuit.
            c.ajouter(Composant::Interrupteur { ferme: true }, 10, 1, 90);
            c.relier_chemin(&[p(6, 1), p(10, 1)]);
            c.relier_chemin(&[p(6, 3), p(10, 3)]);
            c
        }
        _ => return None,
    };
    Some(c)
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn proche(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    /// Générateur + une liste de dipôles en série (boucle de fils autour).
    fn serie(u: f64, r: f64, pieces: Vec<Composant>) -> Circuit {
        // Pôle + en (2, 0) : le courant traverse les pièces de A vers B.
        let mut c = Circuit::nouveau();
        c.ajouter(Composant::Generateur { u, r }, 2, 0, 180);
        let mut x = 2;
        for comp in pieces {
            c.relier(p(x, 0), p(x + 1, 0));
            c.ajouter(comp, x + 1, 0, 0);
            x += 3;
        }
        c.relier_chemin(&[p(x, 0), p(x, 2), p(0, 2), p(0, 0)]);
        c
    }

    fn indice(c: &Circuit, nom: &str) -> usize {
        c.parts.iter().position(|p| p.nom == nom).expect(nom)
    }

    #[test]
    fn circuit_bornes_et_noms() {
        let mut c = Circuit::nouveau();
        let i = c.ajouter(Composant::Resistance { r: 10.0 }, 1, 1, 90);
        assert_eq!(c.parts[i].bornes(), [p(1, 1), p(1, 3)]);
        c.ajouter(Composant::Resistance { r: 10.0 }, 0, 0, 270);
        assert_eq!(c.parts[1].bornes(), [p(0, 0), p(0, -2)]);
        assert_eq!(c.parts[0].nom, "R1");
        assert_eq!(c.parts[1].nom, "R2");
        c.ajouter(
            Composant::Del {
                seuil: 2.0,
                inverse: false,
                i_max: 0.03,
            },
            0,
            0,
            0,
        );
        c.ajouter(
            Composant::Diode {
                seuil: 0.7,
                inverse: false,
            },
            0,
            0,
            0,
        );
        assert_eq!(c.parts[2].nom, "DEL1");
        assert_eq!(c.parts[3].nom, "D1");
        let mut d = c.clone();
        d.parts[0].nom.clear();
        d.completer_noms();
        assert_eq!(d.parts[0].nom, "R3");
        // Sérialisation aller-retour, et valeurs par défaut.
        let json = serde_json::to_string(&c).unwrap();
        let relu: Circuit = serde_json::from_str(&json).unwrap();
        assert_eq!(relu, c);
        let minimal: Circuit =
            serde_json::from_str(r#"{"parts":[{"composant":{"type":"lampe"}}]}"#).unwrap();
        assert_eq!(minimal.duree_s, 60.0);
        assert_eq!(
            minimal.parts[0].composant,
            Composant::Lampe {
                r: 60.0,
                p_nom: 0.6
            }
        );
    }

    #[test]
    fn circuit_loi_d_ohm() {
        let c = serie(6.0, 0.0, vec![Composant::Resistance { r: 100.0 }]);
        let s = resoudre(&c);
        let r = &s.pieces[indice(&c, "R1")];
        assert!(proche(r.intensite.abs(), 0.06, 1e-9), "{}", r.intensite);
        assert!(proche(r.tension.abs(), 6.0, 1e-9));
        assert!(proche(r.tension.abs(), 100.0 * r.intensite.abs(), 1e-9));
        let g = &s.pieces[0];
        assert!(
            proche(g.intensite, 0.06, 1e-9),
            "le courant sort par le + : {}",
            g.intensite
        );
        assert!(proche(g.tension, 6.0, 1e-9));
        assert!(!s.court_circuit && !s.circuit_ouvert);
    }

    #[test]
    fn circuit_serie() {
        let c = serie(
            12.0,
            2.0,
            vec![
                Composant::Resistance { r: 10.0 },
                Composant::Resistance { r: 20.0 },
                Composant::Amperemetre,
            ],
        );
        let s = resoudre(&c);
        let i = 12.0 / (2.0 + 10.0 + 20.0 + R_CONDUCTEUR);
        for nom in ["R1", "R2", "A1"] {
            assert!(
                proche(s.pieces[indice(&c, nom)].intensite.abs(), i, 1e-9),
                "{nom}"
            );
        }
        // Additivité des tensions : U_G = U_R1 + U_R2 + U_A.
        let somme: f64 = ["R1", "R2", "A1"]
            .iter()
            .map(|n| s.pieces[indice(&c, n)].tension)
            .sum();
        assert!(proche(s.pieces[0].tension, somme, 1e-9));
        assert!(proche(s.pieces[0].tension, 12.0 - 2.0 * i, 1e-9));
        // Courant identique dans tous les fils.
        for f in &s.courants_fils {
            assert!(proche(f.abs(), i, 1e-9), "{f}");
        }
    }

    #[test]
    fn circuit_derivation_loi_des_noeuds() {
        let mut c = Circuit::nouveau();
        c.ajouter(Composant::Generateur { u: 6.0, r: 0.0 }, 0, 1, 90);
        c.ajouter(Composant::Resistance { r: 30.0 }, 4, 1, 90);
        c.ajouter(Composant::Resistance { r: 60.0 }, 8, 1, 90);
        c.relier_chemin(&[p(0, 1), p(0, 0), p(4, 0), p(4, 1)]);
        c.relier_chemin(&[p(4, 0), p(8, 0), p(8, 1)]);
        c.relier_chemin(&[p(0, 3), p(0, 4), p(4, 4), p(4, 3)]);
        c.relier_chemin(&[p(4, 4), p(8, 4), p(8, 3)]);
        let s = resoudre(&c);
        let (i1, i2) = (s.pieces[1].intensite.abs(), s.pieces[2].intensite.abs());
        assert!(proche(i1, 0.2, 1e-9) && proche(i2, 0.1, 1e-9), "{i1} {i2}");
        // Loi des nœuds : I_G = I_1 + I_2.
        assert!(proche(s.pieces[0].intensite, i1 + i2, 1e-9));
        // Même tension aux bornes des branches en dérivation.
        assert!(proche(
            s.pieces[1].tension.abs(),
            s.pieces[2].tension.abs(),
            1e-9
        ));
        // Dans les fils : le fil (0,0)→(4,0) porte 0,3 A, le fil (4,0)→(8,0) porte 0,1 A.
        let fil = |a: Point, b: Point| c.wires.iter().position(|w| w.a == a && w.b == b).unwrap();
        assert!(proche(
            s.courants_fils[fil(p(0, 0), p(4, 0))].abs(),
            0.3,
            1e-9
        ));
        assert!(proche(
            s.courants_fils[fil(p(4, 0), p(8, 0))].abs(),
            0.1,
            1e-9
        ));
    }

    #[test]
    fn circuit_del_a_l_envers() {
        let droite = serie(
            6.0,
            0.0,
            vec![
                Composant::Resistance { r: 200.0 },
                Composant::Del {
                    seuil: 2.0,
                    inverse: false,
                    i_max: 0.03,
                },
            ],
        );
        let s = resoudre(&droite);
        let d = &s.pieces[indice(&droite, "DEL1")];
        assert!(d.actif, "{:?}", d);
        assert!(
            proche(d.intensite, 4.0 / (200.0 + R_DEL_ON), 1e-6),
            "{}",
            d.intensite
        );
        let envers = serie(
            6.0,
            0.0,
            vec![
                Composant::Resistance { r: 200.0 },
                Composant::Del {
                    seuil: 2.0,
                    inverse: true,
                    i_max: 0.03,
                },
            ],
        );
        let s = resoudre(&envers);
        let d = &s.pieces[indice(&envers, "DEL1")];
        assert!(!d.actif);
        assert_eq!(d.etat, "bloquée");
        assert!(d.intensite.abs() < 1e-6);
        assert!(
            s.messages.iter().any(|m| m.contains("branchée à l'envers")),
            "{:?}",
            s.messages
        );
        assert!(s.circuit_ouvert);
        // Le même résultat en tournant la DEL de 180° au lieu de cocher « inverse ».
        let mut tournee = droite.clone();
        let k = indice(&tournee, "DEL1");
        let [a, b] = tournee.parts[k].bornes();
        tournee.parts[k].x = b.x;
        tournee.parts[k].y = b.y;
        tournee.parts[k].rot = 180;
        assert_eq!(tournee.parts[k].bornes(), [b, a]);
        assert!(!resoudre(&tournee).pieces[k].actif);
    }

    #[test]
    fn circuit_diodes_en_parallele_stables() {
        // Deux diodes tête-bêche en parallèle : une seule conduit.
        let mut c = Circuit::nouveau();
        c.ajouter(Composant::Generateur { u: 5.0, r: 0.0 }, 2, 0, 180);
        c.relier(p(2, 0), p(3, 0));
        c.ajouter(Composant::Resistance { r: 100.0 }, 3, 0, 0);
        c.ajouter(
            Composant::Diode {
                seuil: 0.7,
                inverse: false,
            },
            5,
            0,
            0,
        );
        c.ajouter(
            Composant::Diode {
                seuil: 0.7,
                inverse: true,
            },
            5,
            0,
            0,
        );
        c.relier_chemin(&[p(7, 0), p(7, 2), p(0, 2), p(0, 0)]);
        let s = resoudre(&c);
        assert!(s.pieces[2].actif && !s.pieces[3].actif, "{:?}", s.pieces);
        assert!(proche(
            s.pieces[2].intensite,
            4.3 / (100.0 + R_DIODE_ON),
            1e-6
        ));
        assert!(
            s.messages
                .iter()
                .any(|m| m.contains("D2") && m.contains("sens inverse")),
            "{:?}",
            s.messages
        );
    }

    #[test]
    fn circuit_court_circuit() {
        let c = exemple("court-circuit").unwrap();
        let s = resoudre(&c);
        assert!(s.court_circuit);
        assert!(
            s.messages.iter().any(|m| m.contains("Court-circuit")),
            "{:?}",
            s.messages
        );
        let g = &s.pieces[0];
        assert!(
            proche(g.intensite, 6.0, 1e-6),
            "I = U/r = 6 A : {}",
            g.intensite
        );
        assert!(g.tension.abs() < 1e-9);
        let l = &s.pieces[1];
        assert!(l.court_circuitee && !l.actif && l.intensite.abs() < 1e-9);
        assert!(s.fils_court_circuit.iter().any(|&x| x));
        // Générateur idéal (r = 0) court-circuité : pas de panique, pas de NaN.
        let mut ideal = c.clone();
        ideal.parts[0].composant = Composant::Generateur { u: 6.0, r: 0.0 };
        let s = resoudre(&ideal);
        assert!(s.court_circuit);
        assert!(s
            .pieces
            .iter()
            .all(|r| r.intensite.is_finite() && r.tension.is_finite()));
        assert!(s.energie_fournie.is_finite());
        // Générateur relié par un simple ampèremètre.
        let a = serie(6.0, 0.0, vec![Composant::Amperemetre]);
        assert!(resoudre(&a).court_circuit);
    }

    #[test]
    fn circuit_interrupteur_ouvert() {
        let c = exemple("interrupteur").unwrap();
        let s = resoudre(&c);
        assert!(s.circuit_ouvert && !s.court_circuit);
        assert!(s.pieces.iter().all(|r| r.intensite.abs() < 1e-6));
        let k = indice(&c, "K1");
        assert!(
            proche(s.pieces[k].tension.abs(), 6.0, 1e-6),
            "toute la tension aux bornes de K1"
        );
        assert!(s
            .messages
            .iter()
            .any(|m| m.contains("L'interrupteur K1 est ouvert")));
        let mut ferme = c.clone();
        ferme.parts[k].composant = Composant::Interrupteur { ferme: true };
        let s = resoudre(&ferme);
        assert!(!s.circuit_ouvert && s.pieces[indice(&ferme, "L1")].actif);
    }

    #[test]
    fn circuit_noeud_flottant_et_vide() {
        let mut c = Circuit::nouveau();
        c.ajouter(
            Composant::Lampe {
                r: 10.0,
                p_nom: 1.0,
            },
            0,
            0,
            0,
        );
        let s = resoudre(&c);
        assert!(s.pieces[0].borne_libre);
        assert!(s.messages.iter().any(|m| m.contains("pas de générateur")));
        let s = resoudre(&Circuit::nouveau());
        assert!(s.pieces.is_empty() && !s.messages.is_empty());
        // Un générateur seul : circuit ouvert, sans NaN.
        let mut g = Circuit::nouveau();
        g.ajouter(Composant::Generateur { u: 4.5, r: 0.0 }, 0, 0, 0);
        let s = resoudre(&g);
        assert!(s.circuit_ouvert);
        assert!(proche(s.pieces[0].tension, 4.5, 1e-9));
    }

    #[test]
    fn circuit_fusible_fond() {
        let c = exemple("fusible").unwrap();
        let s = resoudre(&c);
        let f = &s.pieces[indice(&c, "F1")];
        assert!(f.fondu && f.etat == "fondu");
        assert!(
            s.messages.iter().any(|m| m.contains("a fondu")),
            "{:?}",
            s.messages
        );
        assert!(!s.court_circuit && s.circuit_ouvert);
    }

    #[test]
    fn circuit_bilan_d_energie() {
        for nom in EXEMPLES.iter().map(|e| e.0) {
            let c = exemple(nom).unwrap();
            let s = resoudre(&c);
            let ecart = s.energie_fournie - (s.energie_recue + s.energie_pertes_internes);
            assert!(ecart.abs() < 1e-6, "{nom} : écart {ecart}");
            assert!(proche(
                s.energie_recue,
                s.energie_utile + s.energie_joule,
                1e-9
            ));
            let somme: f64 = c
                .parts
                .iter()
                .zip(&s.pieces)
                .filter(|(p, _)| !matches!(p.composant, Composant::Generateur { .. }))
                .map(|(_, r)| r.energie)
                .sum();
            assert!(proche(somme, s.energie_recue, 1e-6), "{nom}");
            assert!((0.0..=100.0).contains(&s.rendement));
        }
        // Valeurs connues : 6 V, r = 1 Ω, R = 5 Ω, 60 s → I = 1 A.
        let c = serie(6.0, 1.0, vec![Composant::Resistance { r: 5.0 }]);
        let s = resoudre(&c);
        assert!(proche(s.energie_fournie, 360.0, 1e-6));
        assert!(proche(s.energie_pertes_internes, 60.0, 1e-6));
        assert!(proche(s.energie_recue, 300.0, 1e-6));
        assert!(proche(s.energie_utile, 0.0, 1e-12));
        // Une lampe : énergie utile.
        let c = serie(
            6.0,
            0.0,
            vec![Composant::Lampe {
                r: 60.0,
                p_nom: 0.6,
            }],
        );
        let s = resoudre(&c);
        assert!(proche(s.energie_utile, 36.0, 1e-6) && proche(s.rendement, 100.0, 1e-6));
        assert_eq!(s.pieces[1].etat, "brille normalement");
    }

    #[test]
    fn circuit_exemples() {
        for (nom, _) in EXEMPLES {
            let c = exemple(nom).unwrap_or_else(|| panic!("{nom}"));
            assert!(c.parts.iter().all(|p| !p.nom.is_empty()));
            let s = resoudre(&c);
            assert!(
                s.pieces.iter().all(|r| !r.borne_libre),
                "{nom} : {:?}",
                s.messages
            );
        }
        assert!(exemple("inconnu").is_none());
        let s = resoudre(&exemple("serie").unwrap());
        assert!(proche(s.pieces[0].intensite, 6.0 / 81.0, 1e-6));
        let s = resoudre(&exemple("derivation").unwrap());
        assert!(s.pieces[1].actif && s.pieces[2].actif);
        assert!(proche(
            s.pieces[1].intensite.abs(),
            s.pieces[2].intensite.abs(),
            1e-9
        ));
        let s = resoudre(&exemple("del").unwrap());
        assert!(
            s.pieces[2].actif && s.messages.is_empty(),
            "{:?}",
            s.messages
        );
        let s = resoudre(&exemple("moteur").unwrap());
        assert_eq!(s.pieces[2].etat, "tourne");
        let c = exemple("mesures").unwrap();
        let s = resoudre(&c);
        let (a, v, l) = (indice(&c, "A1"), indice(&c, "V1"), indice(&c, "L1"));
        assert!(proche(
            s.pieces[a].intensite.abs(),
            s.pieces[l].intensite.abs(),
            1e-6
        ));
        assert!(proche(
            s.pieces[v].tension.abs(),
            s.pieces[l].tension.abs(),
            1e-9
        ));
    }

    #[test]
    fn circuit_formatage() {
        assert_eq!(formater(0.25, Unite::Ampere), "250 mA");
        assert_eq!(formater(1.5, Unite::Ampere), "1,5 A");
        assert_eq!(formater(0.0741, Unite::Ampere), "74,1 mA");
        assert_eq!(formater(6.0, Unite::Volt), "6 V");
        assert_eq!(formater(5.926, Unite::Volt), "5,93 V");
        assert_eq!(formater(-2.5, Unite::Volt), "−2,5 V");
        assert_eq!(formater(1500.0, Unite::Joule), "1,5 kJ");
        assert_eq!(formater(360.0, Unite::Joule), "360 J");
        assert_eq!(formater(220.0, Unite::Ohm), "220 Ω");
        assert_eq!(formater(4700.0, Unite::Ohm), "4,7 kΩ");
        assert_eq!(formater(0.6, Unite::Watt), "0,6 W");
        assert_eq!(formater(0.1, Unite::WattHeure), "0,1 Wh");
        assert_eq!(formater(f64::NAN, Unite::Volt), "—");
        assert_eq!(formater(0.0, Unite::Ampere), "0 A");
        assert_eq!(formater_energie(360.0), "360 J (0,1 Wh)");
        assert_eq!(formater_pourcent(45.0), "45\u{00A0}%");
        assert_eq!(nombre_fr(12345.0, 3), "12\u{202F}345");
    }

    /// Vérifie que les balises ouvrantes et fermantes s'équilibrent.
    fn balises_equilibrees(s: &str) -> Result<(), String> {
        let mut pile: Vec<String> = Vec::new();
        let mut reste = s;
        while let Some(i) = reste.find('<') {
            let apres = &reste[i + 1..];
            let fin = apres.find('>').ok_or("balise non fermée")?;
            let balise = &apres[..fin];
            if balise.contains('<') {
                return Err(format!("« < » dans une balise : {balise}"));
            }
            if let Some(nom) = balise.strip_prefix('/') {
                let ouvert = pile.pop().ok_or(format!("</{nom}> sans ouverture"))?;
                if ouvert != nom.trim() {
                    return Err(format!("<{ouvert}> fermé par </{nom}>"));
                }
            } else if !balise.ends_with('/') && !balise.starts_with('?') && !balise.starts_with('!')
            {
                let nom = balise.split_whitespace().next().unwrap_or("").to_string();
                pile.push(nom);
            }
            reste = &apres[fin + 1..];
        }
        if reste.contains('>') {
            return Err("« > » isolé".into());
        }
        if pile.is_empty() {
            Ok(())
        } else {
            Err(format!("non fermées : {pile:?}"))
        }
    }

    #[test]
    fn circuit_svg_bien_forme() {
        let mut tous = Circuit::nouveau();
        for (j, comp) in Composant::catalogue().into_iter().enumerate() {
            tous.ajouter(
                comp,
                (j as i32 % 4) * 4,
                (j as i32 / 4) * 3,
                ((j % 4) * 90) as u16,
            );
        }
        tous.parts[0].nom = "<G&\"1'>".into();
        let mut cas: Vec<Circuit> = EXEMPLES.iter().map(|e| exemple(e.0).unwrap()).collect();
        cas.push(tous);
        cas.push(Circuit::nouveau());
        for c in &cas {
            let s = resoudre(c);
            for doc in [
                svg(c, None, 40.0),
                svg(c, Some(&s), 40.0),
                svg(c, Some(&s), f32::NAN),
            ] {
                assert!(!doc.contains("NaN") && !doc.contains("inf"), "{doc}");
                assert!(doc.starts_with("<svg") && doc.ends_with("</svg>"));
                balises_equilibrees(&doc).unwrap_or_else(|e| panic!("{e}\n{doc}"));
            }
            let corps = svg_body(c, Some(&s), 32.0);
            balises_equilibrees(&corps).unwrap();
        }
        // Le dessin résolu montre les halos, les flèches et le court-circuit.
        let c = exemple("derivation").unwrap();
        let d = svg(&c, Some(&resoudre(&c)), 40.0);
        assert!(
            d.contains(HALO)
                && d.contains(COURANT)
                && d.contains("U = ")
                && d.contains("Montserrat")
        );
        let c = exemple("court-circuit").unwrap();
        let d = svg(&c, Some(&resoudre(&c)), 40.0);
        assert!(d.contains(DANGER));
        // Une solution qui ne correspond pas au circuit est ignorée sans panique.
        let autre = resoudre(&exemple("serie").unwrap());
        let _ = svg(&c, Some(&autre), 40.0);
    }
}
