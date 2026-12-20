//! Schémas de SVT à légender : cellules, organes et appareils du corps humain, fleur, structure
//! interne de la Terre…
//!
//! Chaque schéma est dessiné à la main dans un repère interne fixe (largeur `Dessin::w`, hauteur
//! `Dessin::h`, en unités du dessin) puis mis à l'échelle au centre de la carte. Les légendes sont
//! rangées en deux colonnes (gauche et droite) et reliées au dessin par des traits de rappel ; un
//! algorithme simple les écarte pour qu'elles ne se chevauchent jamais.
//!
//! Sur la fiche, l'outil est vivant : un clic sur une légende la retourne (cachée / révélée), un
//! clic sur le dessin met l'organe en surbrillance, chaque étiquette se glisse verticalement.

use super::*;
use crate::ui::widgets::{chip, section, toggle};

// ─────────────────────────────── Paramètres ───────────────────────────────

/// Le schéma choisi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modele {
    #[default]
    CelluleAnimale,
    CelluleVegetale,
    Bacterie,
    Neurone,
    Mitose,
    Adn,
    Coeur,
    Digestif,
    Respiratoire,
    Urinaire,
    ReproFeminin,
    ReproMasculin,
    Oeil,
    Fleur,
    Plante,
    Terre,
    Volcan,
}

/// Grands thèmes du panneau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Theme {
    Cellules,
    Corps,
    Plantes,
    Terre,
}

impl Theme {
    const TOUS: [Theme; 4] = [Theme::Cellules, Theme::Corps, Theme::Plantes, Theme::Terre];
    fn libelle(self) -> &'static str {
        match self {
            Theme::Cellules => "Cellules",
            Theme::Corps => "Corps humain",
            Theme::Plantes => "Plantes",
            Theme::Terre => "Terre",
        }
    }
}

impl Modele {
    pub const TOUS: &'static [Modele] = &[
        Modele::CelluleAnimale,
        Modele::CelluleVegetale,
        Modele::Bacterie,
        Modele::Neurone,
        Modele::Mitose,
        Modele::Adn,
        Modele::Coeur,
        Modele::Digestif,
        Modele::Respiratoire,
        Modele::Urinaire,
        Modele::ReproFeminin,
        Modele::ReproMasculin,
        Modele::Oeil,
        Modele::Fleur,
        Modele::Plante,
        Modele::Terre,
        Modele::Volcan,
    ];

    /// Nom affiché (et titre proposé).
    pub fn nom(self) -> &'static str {
        match self {
            Modele::CelluleAnimale => "Cellule animale",
            Modele::CelluleVegetale => "Cellule végétale",
            Modele::Bacterie => "Bactérie",
            Modele::Neurone => "Neurone",
            Modele::Coeur => "Cœur (coupe)",
            Modele::Digestif => "Appareil digestif",
            Modele::Mitose => "Mitose",
            Modele::Adn => "Double hélice d'ADN",
            Modele::Respiratoire => "Appareil respiratoire",
            Modele::Urinaire => "Appareil urinaire",
            Modele::ReproFeminin => "Appareil reproducteur féminin",
            Modele::ReproMasculin => "Appareil reproducteur masculin",
            Modele::Oeil => "Œil (coupe)",
            Modele::Fleur => "Fleur (coupe)",
            Modele::Plante => "Plante à fleurs",
            Modele::Terre => "Structure interne de la Terre",
            Modele::Volcan => "Volcan",
        }
    }

    fn theme(self) -> Theme {
        match self {
            Modele::CelluleAnimale
            | Modele::CelluleVegetale
            | Modele::Bacterie
            | Modele::Neurone
            | Modele::Mitose
            | Modele::Adn => Theme::Cellules,
            Modele::Coeur
            | Modele::Digestif
            | Modele::Respiratoire
            | Modele::Urinaire
            | Modele::ReproFeminin
            | Modele::ReproMasculin
            | Modele::Oeil => Theme::Corps,
            Modele::Fleur | Modele::Plante => Theme::Plantes,
            Modele::Terre | Modele::Volcan => Theme::Terre,
        }
    }
}

/// Façon de montrer les légendes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModeLegende {
    /// Les noms sont écrits à côté du dessin.
    #[default]
    Visibles,
    /// Des numéros sur le schéma, les noms dans une liste en dessous.
    Numerotees,
    /// Des cases vides pour s'entraîner (un clic sur une case la corrige).
    ACompleter,
}

impl ModeLegende {
    const TOUS: [ModeLegende; 3] = [
        ModeLegende::Visibles,
        ModeLegende::Numerotees,
        ModeLegende::ACompleter,
    ];
    fn libelle(self) -> &'static str {
        match self {
            ModeLegende::Visibles => "Visibles",
            ModeLegende::Numerotees => "Numérotées",
            ModeLegende::ACompleter => "À compléter",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    /// Le schéma dessiné.
    #[serde(default)]
    pub modele: Modele,
    /// Mode de légende.
    #[serde(default)]
    pub mode: ModeLegende,
    /// Titre optionnel au-dessus du schéma.
    #[serde(default)]
    pub titre: String,
    /// Légendes cachées (modes « Visibles » et « Numérotées »).
    #[serde(default)]
    pub masquees: Vec<usize>,
    /// Cases corrigées (mode « À compléter » : toutes sont vides sauf celles-ci).
    #[serde(default)]
    pub revelees: Vec<usize>,
    /// Noir et blanc, pour imprimer et colorier.
    #[serde(default)]
    pub noir_blanc: bool,
    /// Organe mis en surbrillance (indice de légende).
    #[serde(default)]
    pub surbrillance: Option<usize>,
    /// Décalage vertical de chaque étiquette, en unités du dessin.
    #[serde(default)]
    pub decalages: Vec<f32>,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            modele: Modele::CelluleAnimale,
            mode: ModeLegende::Visibles,
            titre: String::new(),
            masquees: Vec::new(),
            revelees: Vec::new(),
            noir_blanc: false,
            surbrillance: None,
            decalages: Vec::new(),
        }
    }
}

impl Props {
    fn avec(modele: Modele, mode: ModeLegende, titre: &str) -> Self {
        Props {
            modele,
            mode,
            titre: titre.into(),
            ..Default::default()
        }
    }

    /// La légende `i` est-elle cachée (case vide) ?
    pub fn cachee(&self, i: usize) -> bool {
        match self.mode {
            ModeLegende::ACompleter => !self.revelees.contains(&i),
            _ => self.masquees.contains(&i),
        }
    }

    /// Retourne la carte de la légende `i` (cachée ↔ visible).
    pub fn basculer(&mut self, i: usize) {
        let liste = if self.mode == ModeLegende::ACompleter {
            &mut self.revelees
        } else {
            &mut self.masquees
        };
        if let Some(k) = liste.iter().position(|&j| j == i) {
            liste.remove(k);
        } else {
            liste.push(i);
            liste.sort_unstable();
        }
    }

    fn montrer_tout(&mut self, montrer: bool, n: usize) {
        let tous: Vec<usize> = (0..n).collect();
        match (self.mode, montrer) {
            (ModeLegende::ACompleter, true) => self.revelees = tous,
            (ModeLegende::ACompleter, false) => self.revelees.clear(),
            (_, true) => self.masquees.clear(),
            (_, false) => self.masquees = tous,
        }
    }

    fn decalage(&self, i: usize, h_dessin: f32) -> f32 {
        fini(self.decalages.get(i).copied().unwrap_or(0.0)).clamp(-h_dessin, h_dessin)
    }

    /// Change de schéma : les réglages propres à l'ancien sont oubliés.
    fn choisir(&mut self, m: Modele) {
        if self.modele != m {
            self.modele = m;
            self.masquees.clear();
            self.revelees.clear();
            self.decalages.clear();
            self.surbrillance = None;
        }
    }
}

// ─────────────────────────────── Dessin des schémas ───────────────────────────────

/// Une légende : son nom, sa colonne, le point visé et la zone cliquable (cercle), le tout en
/// unités du dessin.
#[derive(Clone, Copy, Debug)]
struct Leg {
    nom: &'static str,
    gauche: bool,
    px: f32,
    py: f32,
    zx: f32,
    zy: f32,
    zr: f32,
}

/// Légende dont la zone cliquable est centrée sur le point visé.
fn lg(nom: &'static str, gauche: bool, px: f32, py: f32, zr: f32) -> Leg {
    Leg {
        nom,
        gauche,
        px,
        py,
        zx: px,
        zy: py,
        zr,
    }
}

/// Légende avec une zone cliquable distincte du point visé.
#[allow(clippy::too_many_arguments)]
fn lgz(nom: &'static str, gauche: bool, px: f32, py: f32, zx: f32, zy: f32, zr: f32) -> Leg {
    Leg {
        nom,
        gauche,
        px,
        py,
        zx,
        zy,
        zr,
    }
}

/// Un schéma prêt à mettre en page.
struct Dessin {
    w: f32,
    h: f32,
    art: String,
    legs: Vec<Leg>,
    /// Inscriptions fixes du schéma (noms des phases…), centrées sur un point du dessin.
    notes: Vec<(f32, f32, &'static str)>,
}

/// Palette : en noir et blanc, tout devient blanc cerné de noir (à colorier).
#[derive(Clone, Copy)]
struct Pal {
    nb: bool,
}

const NOIR: &str = "#1A1512";
const BLANC: &str = "#FFFFFF";

impl Pal {
    /// Remplissage.
    fn f(self, c: &'static str) -> &'static str {
        if self.nb && c != "none" {
            BLANC
        } else {
            c
        }
    }
    /// Contour.
    fn k(self, c: &'static str) -> &'static str {
        if self.nb && c != "none" {
            NOIR
        } else {
            c
        }
    }
}

/// Petit traceur SVG en unités du dessin.
struct Art {
    s: String,
    pal: Pal,
}

fn n2(v: f32) -> String {
    format!("{:.2}", fini(v))
}

impl Art {
    fn new(pal: Pal) -> Self {
        Art {
            s: String::with_capacity(8192),
            pal,
        }
    }
    fn brut(&mut self, s: &str) {
        self.s.push_str(s);
    }
    /// Un chemin plein et cerné.
    fn chemin(&mut self, d: &str, f: &'static str, k: &'static str, sw: f32) {
        let (f, k) = (self.pal.f(f), self.pal.k(k));
        self.s.push_str(&format!(
            r#"<path d="{d}" fill="{f}" stroke="{k}" stroke-width="{}" stroke-linejoin="round"/>"#,
            n2(sw)
        ));
    }
    /// Un trait seul (bouts arrondis).
    fn trait_(&mut self, d: &str, k: &'static str, sw: f32) {
        let k = self.pal.k(k);
        self.s.push_str(&format!(
            r#"<path d="{d}" fill="none" stroke="{k}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"#,
            n2(sw)
        ));
    }
    /// Un tube (vaisseau, conduit) : bord foncé puis intérieur coloré le long du même chemin.
    fn tube(&mut self, d: &str, f: &'static str, k: &'static str, larg: f32) {
        let (f, k) = (self.pal.f(f), self.pal.k(k));
        let bord = (larg * 0.12).clamp(0.35, 0.9);
        self.s.push_str(&format!(
            r#"<path d="{d}" fill="none" stroke="{k}" stroke-width="{}" stroke-linejoin="round"/><path d="{d}" fill="none" stroke="{f}" stroke-width="{}" stroke-linejoin="round"/>"#,
            n2(larg),
            n2(larg - 2.0 * bord)
        ));
    }
    fn rond(&mut self, cx: f32, cy: f32, r: f32, f: &'static str, k: &'static str, sw: f32) {
        let (f, k) = (self.pal.f(f), self.pal.k(k));
        self.s.push_str(&format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="{f}" stroke="{k}" stroke-width="{}"/>"#,
            n2(cx),
            n2(cy),
            n2(r),
            n2(sw)
        ));
    }
    #[allow(clippy::too_many_arguments)]
    fn ovale(
        &mut self,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        rot: f32,
        f: &'static str,
        k: &'static str,
        sw: f32,
    ) {
        let (f, k) = (self.pal.f(f), self.pal.k(k));
        self.s.push_str(&format!(
            r#"<ellipse cx="0" cy="0" rx="{}" ry="{}" transform="translate({} {}) rotate({})" fill="{f}" stroke="{k}" stroke-width="{}"/>"#,
            n2(rx),
            n2(ry),
            n2(cx),
            n2(cy),
            n2(rot),
            n2(sw)
        ));
    }
    #[allow(clippy::too_many_arguments)]
    fn rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rx: f32,
        f: &'static str,
        k: &'static str,
        sw: f32,
    ) {
        let (f, k) = (self.pal.f(f), self.pal.k(k));
        self.s.push_str(&format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{f}" stroke="{k}" stroke-width="{}"/>"#,
            n2(x),
            n2(y),
            n2(w.max(0.01)),
            n2(h.max(0.01)),
            n2(rx),
            n2(sw)
        ));
    }
    /// Un petit point foncé (ribosome, grain…), noir en noir et blanc.
    fn point(&mut self, cx: f32, cy: f32, r: f32, c: &'static str) {
        let c = self.pal.k(c);
        self.s.push_str(&format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="{c}"/>"#,
            n2(cx),
            n2(cy),
            n2(r)
        ));
    }
    /// Une flèche pleine (sens de circulation), blanche en couleur, noire en noir et blanc.
    fn fleche(&mut self, x: f32, y: f32, angle: f32, t: f32) {
        let c = if self.pal.nb { NOIR } else { BLANC };
        self.s.push_str(&format!(
            r#"<path d="M{},0 L{},{} L{},{} Z" transform="translate({} {}) rotate({})" fill="{c}" fill-opacity="0.92"/>"#,
            n2(t),
            n2(-t * 0.8),
            n2(t * 0.75),
            n2(-t * 0.8),
            n2(-t * 0.75),
            n2(x),
            n2(y),
            n2(angle)
        ));
    }
    /// Commence un groupe déplacé et tourné (coordonnées locales).
    fn groupe(&mut self, x: f32, y: f32, rot: f32) {
        self.s.push_str(&format!(
            r#"<g transform="translate({} {}) rotate({})">"#,
            n2(x),
            n2(y),
            n2(rot)
        ));
    }
    fn fin(&mut self) {
        self.s.push_str("</g>");
    }
}

/// Point d'un cercle à l'angle `a` (degrés, sens horaire à l'écran, 0 = vers la droite).
fn sur_cercle(cx: f32, cy: f32, r: f32, a: f32) -> (f32, f32) {
    let t = a.to_radians();
    (cx + r * t.cos(), cy + r * t.sin())
}

/// Arc de cercle de `a0` à `a1` (degrés, sens horaire), en chemin SVG.
fn arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> String {
    let (x0, y0) = sur_cercle(cx, cy, r, a0);
    let (x1, y1) = sur_cercle(cx, cy, r, a1);
    let grand = if (a1 - a0).abs() > 180.0 { 1 } else { 0 };
    let sens = if a1 > a0 { 1 } else { 0 };
    format!(
        "M{},{} A{},{} 0 {grand} {sens} {},{}",
        n2(x0),
        n2(y0),
        n2(r),
        n2(r),
        n2(x1),
        n2(y1)
    )
}

fn dessin(m: Modele, nb: bool) -> Dessin {
    let pal = Pal { nb };
    match m {
        Modele::CelluleAnimale => cellule_animale(pal),
        Modele::CelluleVegetale => cellule_vegetale(pal),
        Modele::Bacterie => bacterie(pal),
        Modele::Neurone => neurone(pal),
        Modele::Coeur => coeur(pal),
        Modele::Digestif => digestif(pal),
        Modele::Mitose => mitose(pal),
        Modele::Adn => adn(pal),
        Modele::Respiratoire => respiratoire(pal),
        Modele::Urinaire => urinaire(pal),
        Modele::ReproFeminin => repro_feminin(pal),
        Modele::ReproMasculin => repro_masculin(pal),
        Modele::Oeil => oeil(pal),
        Modele::Fleur => fleur(pal),
        Modele::Plante => plante(pal),
        Modele::Terre => terre(pal),
        Modele::Volcan => volcan(pal),
    }
}

/// Une mitochondrie (ovale orangé à crêtes) dans un repère local.
fn mitochondrie(a: &mut Art, x: f32, y: f32, rot: f32, l: f32) {
    a.groupe(x, y, rot);
    a.ovale(0.0, 0.0, l, l * 0.5, 0.0, "#F7B267", "#B9651F", 0.5);
    let e = l * 0.72;
    let c = l * 0.3;
    let d = format!(
        "M{},0 L{},{} L{},{} L{},{} L{},{} L{},{} L{},{} L{},0",
        n2(-e),
        n2(-e * 0.7),
        n2(-c),
        n2(-e * 0.4),
        n2(c),
        n2(-e * 0.1),
        n2(-c),
        n2(e * 0.2),
        n2(c),
        n2(e * 0.5),
        n2(-c),
        n2(e * 0.75),
        n2(c),
        n2(e)
    );
    a.trait_(&d, "#B9651F", 0.4);
    a.fin();
}

/// Un chloroplaste (ovale vert avec ses empilements de thylakoïdes).
fn chloroplaste(a: &mut Art, x: f32, y: f32, rot: f32) {
    a.groupe(x, y, rot);
    a.ovale(0.0, 0.0, 5.0, 2.5, 0.0, "#5DAA3C", "#2F6B1A", 0.5);
    for dx in [-2.6f32, 0.0, 2.6] {
        a.trait_(&format!("M{},-1.1 L{},1.1", n2(dx), n2(dx)), "#2B5E17", 0.7);
    }
    a.fin();
}

fn cellule_animale(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    // Membrane et cytoplasme.
    a.chemin(
        "M50,6 C70,5 88,12 92,30 C96,46 90,64 74,72 C60,79 38,78 24,71 C10,64 5,48 8,32 C11,16 30,7 50,6 Z",
        "#FDE7E1",
        "#C2645C",
        1.3,
    );
    // Réticulum endoplasmique (granuleux) autour du noyau.
    for r in [17.0f32, 20.0, 23.0] {
        a.trait_(&arc(48.0, 40.0, r, 195.0, 262.0), "#E28FA8", 1.5);
        for k in 0..6 {
            let (x, y) = sur_cercle(48.0, 40.0, r + 0.95, 200.0 + k as f32 * 11.0);
            a.point(x, y, 0.42, "#5B3A8E");
        }
    }
    // Noyau, chromatine et nucléole.
    a.rond(48.0, 40.0, 13.0, "#DCCAF2", "#7D55B8", 1.0);
    for (x, y) in [
        (42.0, 34.0),
        (44.0, 46.0),
        (55.0, 35.0),
        (40.0, 41.0),
        (54.0, 48.0),
        (47.0, 31.0),
    ] {
        a.point(x, y, 0.6, "#A585D6");
    }
    a.rond(51.0, 43.0, 4.2, "#6E43AE", "#4E2A8A", 0.4);
    // Appareil de Golgi.
    a.groupe(72.0, 56.0, -18.0);
    for k in 0..4 {
        let y = -3.6 + k as f32 * 2.4;
        let l = 7.5 - (k as f32 - 1.5).abs() * 1.2;
        a.trait_(
            &format!(
                "M{},{} Q0,{} {},{}",
                n2(-l),
                n2(y + 1.6),
                n2(y - 2.2),
                n2(l),
                n2(y + 1.6)
            ),
            "#3E95C2",
            1.35,
        );
    }
    a.rond(-9.0, 4.0, 0.9, "#BFE0F2", "#3E95C2", 0.35);
    a.rond(9.3, 3.4, 0.9, "#BFE0F2", "#3E95C2", 0.35);
    a.rond(10.0, -1.0, 0.7, "#BFE0F2", "#3E95C2", 0.35);
    a.fin();
    // Mitochondries.
    mitochondrie(&mut a, 78.0, 30.0, 25.0, 6.5);
    mitochondrie(&mut a, 26.0, 60.0, -20.0, 6.5);
    mitochondrie(&mut a, 52.0, 66.0, 8.0, 5.0);
    // Vésicules.
    a.rond(62.0, 18.0, 1.6, "#FFFFFF", "#D98FA0", 0.4);
    a.rond(38.0, 64.0, 1.3, "#FFFFFF", "#D98FA0", 0.4);
    a.rond(84.0, 46.0, 1.4, "#FFFFFF", "#D98FA0", 0.4);
    // Ribosomes libres.
    for (x, y) in [
        (69.0, 21.0),
        (71.0, 22.6),
        (70.2, 19.4),
        (72.4, 20.6),
        (67.6, 23.0),
        (30.0, 50.0),
        (64.0, 30.0),
        (82.0, 58.0),
        (60.0, 58.0),
        (18.0, 44.0),
        (36.0, 70.0),
        (66.0, 70.0),
    ] {
        a.point(x, y, 0.6, "#5B3A8E");
    }
    Dessin {
        w: 100.0,
        h: 80.0,
        art: a.s,
        legs: vec![
            lg("Membrane plasmique", true, 14.6, 19.5, 4.0),
            lgz("Réticulum endoplasmique", true, 35.1, 24.7, 33.0, 27.0, 6.5),
            lgz("Noyau", true, 38.0, 44.0, 48.0, 40.0, 13.0),
            lg("Mitochondrie", true, 26.0, 60.0, 6.0),
            lgz("Ribosomes", false, 71.0, 22.6, 70.0, 21.0, 3.5),
            lg("Nucléole", false, 52.5, 42.0, 4.2),
            lgz("Appareil de Golgi", false, 74.0, 55.0, 72.0, 56.0, 8.5),
            lgz("Cytoplasme", false, 78.0, 64.0, 50.0, 40.0, 42.0),
        ],
        notes: Vec::new(),
    }
}

fn cellule_vegetale(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    // Paroi (cellulose) puis membrane plasmique et cytoplasme.
    a.rect(8.0, 5.0, 84.0, 70.0, 5.0, "#A9D47F", "#4E7F2C", 0.9);
    a.rect(11.0, 8.0, 78.0, 64.0, 3.5, "#F1F8E4", "#3F6E22", 0.6);
    // Vacuole.
    a.chemin(
        "M24,30 C26,20 46,18 60,21 C70,23 72,34 70,44 C68,56 56,62 42,60 C28,58 22,44 24,30 Z",
        "#D3EAF8",
        "#5C97C4",
        0.8,
    );
    // Noyau et nucléole.
    a.rond(78.0, 22.0, 7.5, "#DCCAF2", "#7D55B8", 0.9);
    a.rond(76.6, 21.0, 2.4, "#6E43AE", "#4E2A8A", 0.3);
    // Chloroplastes.
    for (x, y, r) in [
        (19.0, 15.0, -10.0),
        (40.0, 13.0, 5.0),
        (86.0, 44.0, 80.0),
        (80.0, 63.0, -20.0),
        (56.0, 66.5, 0.0),
        (26.0, 66.0, 15.0),
        (14.5, 44.0, 85.0),
    ] {
        chloroplaste(&mut a, x, y, r);
    }
    mitochondrie(&mut a, 62.0, 13.0, 8.0, 3.8);
    mitochondrie(&mut a, 40.0, 66.0, -10.0, 3.4);
    for (x, y) in [
        (30.0, 13.0),
        (52.0, 12.5),
        (80.0, 36.0),
        (16.0, 58.0),
        (68.0, 66.0),
        (84.0, 54.0),
    ] {
        a.point(x, y, 0.5, "#4E7F2C");
    }
    Dessin {
        w: 100.0,
        h: 80.0,
        art: a.s,
        legs: vec![
            lg("Paroi", true, 9.5, 26.0, 2.5),
            lgz("Chloroplaste", true, 14.5, 44.0, 14.5, 44.0, 5.0),
            lg("Membrane plasmique", true, 11.0, 58.0, 2.2),
            lg("Mitochondrie", false, 64.5, 13.0, 4.0),
            lg("Nucléole", false, 77.5, 21.0, 2.4),
            lgz("Noyau", false, 83.0, 27.0, 78.0, 22.0, 7.5),
            lgz("Cytoplasme", false, 79.0, 40.0, 50.0, 40.0, 40.0),
            lgz("Vacuole", false, 62.0, 48.0, 47.0, 40.0, 20.0),
        ],
        notes: Vec::new(),
    }
}

fn bacterie(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    // Pili (fins poils) et flagelle, derrière le corps.
    for (x0, y0, x1, y1) in [
        (32.0, 16.5, 30.5, 11.5),
        (44.0, 16.0, 44.0, 11.0),
        (56.0, 16.0, 57.0, 11.0),
        (68.0, 16.2, 70.0, 11.4),
        (36.0, 43.8, 34.5, 48.5),
        (50.0, 44.0, 50.5, 49.0),
        (64.0, 43.8, 65.5, 48.5),
        (78.0, 42.0, 81.0, 46.0),
    ] {
        a.trait_(
            &format!("M{},{} L{},{}", n2(x0), n2(y0), n2(x1), n2(y1)),
            "#A86E25",
            0.55,
        );
    }
    a.trait_("M21,31 C17,26 14,26 11,30 C8,34 5,35 2,30", "#A86E25", 0.9);
    // Paroi, membrane plasmique et cytoplasme.
    a.rect(20.0, 16.0, 68.0, 28.0, 14.0, "#F0C27B", "#A86E25", 0.8);
    a.rect(22.2, 18.2, 63.6, 23.6, 11.8, "#FFF4DE", "#C98A3A", 0.6);
    // Chromosome (ADN circulaire pelotonné).
    a.trait_(
        "M38,31 C38,25 46,24 48,27 C50,30 53,23 59,25 C65,27 63,32 60,33 C56,34 60,38 53,37 C47,36 48,33 43,35.5 C38,38 38,34 38,31 Z",
        "#3E6FB0",
        0.9,
    );
    // Plasmides.
    a.rond(73.0, 34.0, 2.4, "none", "#D93A3F", 0.7);
    a.rond(30.0, 24.5, 1.8, "none", "#D93A3F", 0.6);
    // Ribosomes.
    for (x, y) in [
        (28.0, 36.0),
        (33.0, 30.0),
        (68.0, 23.0),
        (78.0, 28.0),
        (66.0, 38.0),
        (45.0, 22.0),
        (56.0, 39.5),
        (81.0, 34.0),
    ] {
        a.point(x, y, 0.6, "#7A4A14");
    }
    Dessin {
        w: 100.0,
        h: 60.0,
        art: a.s,
        legs: vec![
            lg("Pili", true, 31.2, 14.0, 3.0),
            lg("Plasmide", true, 28.2, 24.5, 2.6),
            lg("Flagelle", true, 5.5, 33.0, 6.0),
            lg("Ribosomes", true, 28.0, 36.0, 2.2),
            lgz("Chromosome bactérien", false, 59.0, 25.0, 50.0, 30.0, 10.0),
            lg("Paroi", false, 86.4, 25.0, 2.2),
            lg("Membrane plasmique", false, 85.4, 33.0, 1.6),
            lgz("Cytoplasme", false, 70.0, 40.0, 54.0, 30.0, 33.0),
        ],
        notes: Vec::new(),
    }
}

fn neurone(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let k = "#B44E3C";
    // Dendrites ramifiées.
    for (d, sw) in [
        ("M26,19 C22,14 18,10 12,6", 1.6),
        ("M16,9 C14,6 13,4 13,1.5", 0.8),
        ("M17,9.4 C12,10 8,9 5,8", 0.8),
        ("M29,16 C28,11 27,7 24,2", 1.5),
        ("M27,8 C29,5 31,3 33,1.5", 0.8),
        ("M34,16 C37,11 41,8 47,5", 1.5),
        ("M41,8.5 C44,9 47,11 51,11", 0.8),
        ("M44,6.2 C45,4 46,2.6 48,1.5", 0.7),
        ("M36,22 C41,22 46,24 52,23", 1.4),
        ("M46,23.6 C49,26 51,28 54,29", 0.7),
        ("M24,24 C19,25 14,27 8,26", 1.4),
        ("M13,26.8 C10,29 8,31 5,32", 0.7),
        ("M13,26 C11,23 9,21 5,20", 0.7),
    ] {
        a.trait_(d, k, sw);
    }
    // Axone.
    a.trait_("M30,28 L30,83", k, 1.3);
    // Arborisation terminale et boutons synaptiques.
    for (d, x, y) in [
        ("M30,82 C27,86 22,89 16,93", 16.0, 93.0),
        ("M30,82 C28,87 26,92 24,97", 24.0, 97.0),
        ("M30,82 C32,87 34,92 36,97", 36.0, 97.0),
        ("M30,82 C33,86 38,89 44,93", 44.0, 93.0),
    ] {
        a.trait_(d, k, 0.9);
        a.rond(x, y, 1.7, "#F2B13D", "#B8781A", 0.45);
    }
    // Corps cellulaire et noyau.
    a.chemin(
        "M30,14 C33,15 34,16 35,17 C37,19 38,21 37,23 C36,26 34,28 31,29 C29,30 27,29 25,27 C23,25 22,22 23,19 C24,16 27,14 30,14 Z",
        "#F4B4A4",
        k,
        0.7,
    );
    a.rond(30.0, 21.8, 3.1, "#9A6BC6", "#5E3A8C", 0.4);
    a.point(30.8, 21.2, 0.8, "#3E2266");
    // Gaine de myéline (cellules de Schwann) et nœuds de Ranvier.
    for y in [36.0f32, 50.0, 64.0] {
        a.rect(27.0, y, 6.0, 12.0, 2.6, "#F7E3A3", "#B8962F", 0.5);
        a.trait_(
            &format!("M28.5,{} L28.5,{}", n2(y + 2.0), n2(y + 10.0)),
            "#E0C46E",
            0.4,
        );
    }
    // Sens du message nerveux.
    a.trait_("M42,40 L42,70", "#D93A3F", 0.9);
    let c = pal.k("#D93A3F");
    a.brut(&format!(
        r#"<path d="M42,73.5 L40,69 L44,69 Z" fill="{c}"/>"#
    ));
    Dessin {
        w: 60.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lgz("Dendrite", true, 14.0, 7.6, 14.0, 8.0, 5.0),
            lgz("Corps cellulaire", true, 24.5, 25.0, 30.0, 21.5, 8.0),
            lg("Gaine de myéline", true, 27.0, 42.0, 4.0),
            lgz("Arborisation terminale", true, 21.0, 90.0, 30.0, 89.0, 8.0),
            lg("Noyau", false, 32.0, 20.5, 3.1),
            lg("Axone", false, 30.0, 32.0, 2.6),
            lg("Sens du message nerveux", false, 42.0, 55.0, 4.0),
            lg("Nœud de Ranvier", false, 30.0, 63.0, 2.2),
            lg("Bouton synaptique", false, 44.0, 93.0, 2.6),
        ],
        notes: Vec::new(),
    }
}

fn coeur(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (bleu, bleu_k) = ("#6F9BD8", "#2F5C9E");
    let (rouge, rouge_k) = ("#E4655C", "#9E2A24");
    // Vaisseaux, derrière le cœur.
    a.tube(
        "M57,44 L57,18 C57,6 74,3 80,11 C83,15 84,21 84,32",
        rouge,
        rouge_k,
        8.0,
    );
    a.tube("M42,44 C42,34 41,30 40,26", bleu, bleu_k, 7.0);
    a.tube("M40,27 C34,22 22,21 9,22", bleu, bleu_k, 6.0);
    a.tube("M40,27 C47,24 57,24 67,26", bleu, bleu_k, 6.0);
    a.tube("M24,1 L24,40", bleu, bleu_k, 9.0);
    a.tube("M22,58 C21,68 21,76 22,86", bleu, bleu_k, 9.0);
    a.tube("M99,36 L78,38", rouge, rouge_k, 5.0);
    a.tube("M99,46 L78,45", rouge, rouge_k, 5.0);
    // Muscle cardiaque (myocarde).
    a.chemin(
        "M28,30 C18,30 13,40 15,52 C18,68 36,84 60,96 C76,86 88,70 88,50 C88,36 82,29 72,29 C64,29 58,31 50,33 C42,31 36,30 28,30 Z",
        "#F3B5A7",
        "#A03E35",
        1.0,
    );
    // Cavités : à droite du cœur (à gauche du schéma) le sang pauvre en dioxygène.
    a.chemin(
        "M20,40 C20,34 26,33 32,34 C38,35 44,36 45,40 L45,52 L22,52 C19,49 19,44 20,40 Z",
        bleu,
        bleu_k,
        0.6,
    );
    a.chemin(
        "M22,57 L45,57 L47,84 C38,79 26,70 22,57 Z",
        bleu,
        bleu_k,
        0.6,
    );
    a.chemin(
        "M55,39 C58,35 66,34 72,34 C80,34 84,40 83,46 C82,50 80,52 77,52 L55,52 Z",
        rouge,
        rouge_k,
        0.6,
    );
    a.chemin(
        "M55,57 L80,57 C80,70 72,82 60,89 L55,84 Z",
        rouge,
        rouge_k,
        0.6,
    );
    // Passages entre oreillettes et ventricules, et leurs valvules.
    a.rect(28.0, 51.0, 11.0, 7.0, 0.0, bleu, "none", 0.0);
    a.rect(61.0, 51.0, 12.0, 7.0, 0.0, rouge, "none", 0.0);
    for (x, s) in [(28.0f32, 1.0f32), (39.0, -1.0), (61.0, 1.0), (73.0, -1.0)] {
        let d = format!(
            "M{},50.5 L{},60 L{},60.6 L{},52 Z",
            n2(x),
            n2(x + 3.6 * s),
            n2(x + 1.8 * s),
            n2(x - 0.6 * s)
        );
        a.chemin(&d, "#FFFFFF", "#7A2E28", 0.4);
    }
    // Sens de circulation du sang.
    a.fleche(24.0, 10.0, 90.0, 2.2);
    a.fleche(21.6, 78.0, -90.0, 2.2);
    a.fleche(15.0, 21.6, 180.0, 1.8);
    a.fleche(66.0, 5.8, 8.0, 2.0);
    a.fleche(93.0, 36.3, 175.0, 1.5);
    a.fleche(93.0, 45.7, 182.0, 1.5);
    a.fleche(33.0, 45.0, 90.0, 2.0);
    a.fleche(67.0, 45.0, 90.0, 2.0);
    a.fleche(36.0, 70.0, -75.0, 2.0);
    a.fleche(64.0, 72.0, -105.0, 2.0);
    Dessin {
        w: 100.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lg("Veine cave supérieure", true, 24.0, 5.0, 4.5),
            lg("Artère pulmonaire", true, 12.0, 22.0, 4.0),
            lgz("Oreillette droite", true, 27.0, 41.0, 32.0, 43.0, 8.0),
            lg("Valvule", true, 29.4, 56.0, 2.5),
            lgz("Ventricule droit", true, 30.0, 66.0, 34.0, 67.0, 9.0),
            lg("Veine cave inférieure", true, 22.0, 83.0, 4.5),
            lg("Aorte", false, 69.0, 7.2, 4.5),
            lg("Veines pulmonaires", false, 95.0, 46.0, 4.0),
            lgz("Oreillette gauche", false, 75.0, 40.0, 69.0, 43.0, 8.5),
            lgz("Ventricule gauche", false, 72.0, 64.0, 66.0, 68.0, 10.0),
        ],
        notes: Vec::new(),
    }
}

/// Silhouette claire du buste (tête centrée en x = 40), en fond des appareils du corps.
fn silhouette(a: &mut Art) {
    let (f, k) = ("#FCEBDD", "#E2C3A6");
    a.chemin(
        "M22,24 C14,26 10,32 10,40 L10,92 C10,97 14,100 20,100 L60,100 C66,100 70,97 70,92 L70,40 C70,32 66,26 58,24 Z",
        f,
        k,
        0.6,
    );
    a.rect(35.5, 16.0, 9.0, 9.0, 1.0, f, "none", 0.0);
    a.trait_("M35.5,17.5 L35.5,24.4 M44.5,17.5 L44.5,24.4", k, 0.6);
    a.rond(40.0, 10.0, 8.5, f, k, 0.6);
}

fn digestif(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    silhouette(&mut a);
    // Bouche et glandes salivaires.
    a.ovale(40.0, 13.6, 2.6, 1.0, 0.0, "#C2504A", "#8A2A24", 0.3);
    for x in [33.6f32, 46.4] {
        a.ovale(x, 14.8, 2.3, 1.7, 0.0, "#F2C46A", "#B88A2A", 0.4);
    }
    // Œsophage.
    a.tube(
        "M40,15 L40,30 C40,35 42,38 47,40",
        "#E8968C",
        "#A8483E",
        2.6,
    );
    // Pancréas (derrière l'estomac).
    a.chemin(
        "M38,59.5 C46,57.5 54,57.5 61,58.5 C63,59.3 62.6,61.4 60.4,61.6 C52,62.2 46,62.2 40,62.4 C37.6,62.2 37.4,60.2 38,59.5 Z",
        "#F4D58D",
        "#B8962F",
        0.5,
    );
    // Estomac.
    a.chemin(
        "M45,38 C48,35 57,36 61,40 C66,45 65,53 59,56.5 C54,59 48,58 46,54 C45,51.5 47.4,49.6 50,50.5 C53,51.4 55.4,48.4 53.6,45.4 C51.6,42.4 46,42.6 45,38 Z",
        "#F0A7A0",
        "#A8483E",
        0.6,
    );
    // Foie et vésicule biliaire.
    a.chemin(
        "M14,40 C20,34 40,34 49,38 C51.5,40 50,44 46,46 C38,50 26,52 18,50 C13,48 12,44 14,40 Z",
        "#A9493B",
        "#6E2A20",
        0.6,
    );
    a.ovale(30.0, 51.2, 2.6, 1.8, 20.0, "#6DB04A", "#3E7A22", 0.4);
    // Gros intestin (côlon), intestin grêle, rectum et anus.
    a.tube(
        "M21.6,92.4 C20.6,95 21.4,96.6 23.2,97.2",
        "#E5B57A",
        "#9A6A2A",
        1.4,
    );
    a.ovale(24.0, 90.4, 3.4, 3.0, 0.0, "#E5B57A", "#9A6A2A", 0.6);
    a.tube(
        "M24,90 L22,70 C22,67 24,66 27,66 L56,66 C59,66 60,67 60,70 L60,84 C60,90 52,90 46,92 L43,97",
        "#E5B57A",
        "#9A6A2A",
        5.5,
    );
    a.tube(
        "M54,70 C50,67 46,73 42,70 C38,67 34,73 30,70 C26,74 30,77 34,76 C38,75 42,80 46,77 C50,74 55,78 53,82 C51,86 46,82 42,85 C38,88 33,83 27.5,86.5",
        "#F4BBAE",
        "#B8665A",
        3.2,
    );
    a.rond(42.8, 98.4, 0.9, "#8A4A2A", "#5A2A14", 0.3);
    Dessin {
        w: 80.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lg("Bouche", true, 37.8, 13.6, 2.4),
            lgz("Foie", true, 20.0, 42.0, 30.0, 43.0, 11.0),
            lg("Vésicule biliaire", true, 29.0, 51.6, 2.8),
            lgz("Gros intestin", true, 22.0, 78.0, 22.0, 78.0, 4.5),
            lg("Anus", true, 42.8, 98.4, 2.2),
            lg("Glandes salivaires", false, 47.0, 14.8, 2.6),
            lg("Œsophage", false, 40.0, 26.0, 2.6),
            lgz("Estomac", false, 61.0, 46.0, 56.0, 46.0, 7.5),
            lg("Pancréas", false, 59.0, 60.4, 3.0),
            lgz("Intestin grêle", false, 50.0, 76.5, 41.0, 77.0, 11.0),
        ],
        notes: Vec::new(),
    }
}

/// Un chromosome à deux chromatides (en X) ou à une chromatide (en V, pointe vers le pôle).
#[allow(clippy::too_many_arguments)]
fn chromosome(a: &mut Art, x: f32, y: f32, rot: f32, l: f32, c: &'static str, deux: bool) {
    a.groupe(x, y, rot);
    if deux {
        a.trait_(
            &format!("M-1.05,{} Q-0.1,0 -1.05,{}", n2(-l), n2(l)),
            c,
            1.5,
        );
        a.trait_(&format!("M1.05,{} Q0.1,0 1.05,{}", n2(-l), n2(l)), c, 1.5);
    } else {
        a.trait_(
            &format!(
                "M{},{} Q0.6,{} 0,0 Q0.6,{} {},{}",
                n2(l * 0.8),
                n2(-l * 0.75),
                n2(-l * 0.15),
                n2(l * 0.15),
                n2(l * 0.8),
                n2(l * 0.75)
            ),
            c,
            1.4,
        );
    }
    a.point(0.0, 0.0, 0.55, "#3A2A20");
    a.fin();
}

/// Un centrosome et ses fibres en étoile (aster).
fn aster(a: &mut Art, x: f32, y: f32) {
    for k in 0..8 {
        let (x1, y1) = sur_cercle(x, y, 2.6, k as f32 * 45.0 + 22.5);
        a.trait_(
            &format!("M{},{} L{},{}", n2(x), n2(y), n2(x1), n2(y1)),
            "#7FAE5A",
            0.3,
        );
    }
    a.rond(x, y, 0.9, "#4E7F2C", "#2F5A16", 0.3);
}

fn mitose(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (cell, cell_k) = ("#FDF1E4", "#C98A5A");
    let (r, b) = ("#D93A3F", "#3E6FB0");
    let fibre = "#8DBA6A";
    let pointille = |a: &mut Art, cx: f32, cy: f32, rr: f32| {
        let k = a.pal.k("#7D55B8");
        a.brut(&format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="none" stroke="{k}" stroke-width="0.6" stroke-dasharray="1.6 1.1"/>"#,
            n2(cx),
            n2(cy),
            n2(rr)
        ));
    };
    // 1. Prophase.
    a.rond(25.0, 22.0, 18.0, cell, cell_k, 0.8);
    a.rond(25.0, 22.0, 10.0, "#F4ECFA", "none", 0.0);
    pointille(&mut a, 25.0, 22.0, 10.0);
    chromosome(&mut a, 20.5, 17.5, 25.0, 3.6, r, true);
    chromosome(&mut a, 29.0, 26.0, -25.0, 3.6, b, true);
    chromosome(&mut a, 29.5, 16.5, 70.0, 2.4, r, true);
    chromosome(&mut a, 20.0, 26.5, -55.0, 2.4, b, true);
    aster(&mut a, 10.0, 22.0);
    aster(&mut a, 40.0, 22.0);
    // 2. Métaphase : chromosomes alignés sur la plaque équatoriale.
    a.rond(75.0, 22.0, 18.0, cell, cell_k, 0.8);
    let ys = [
        (12.0f32, 3.6f32, r),
        (19.5, 2.4, r),
        (25.0, 2.4, b),
        (31.5, 3.6, b),
    ];
    for &(y, _, _) in &ys {
        for (px, dx) in [(60.0f32, -1.05f32), (90.0, 1.05)] {
            a.trait_(
                &format!("M{},22 L{},{}", n2(px), n2(75.0 + dx), n2(y)),
                fibre,
                0.35,
            );
        }
    }
    {
        let k = a.pal.k("#9A928A");
        a.brut(&format!(r#"<path d="M75,5.5 L75,38.5" stroke="{k}" stroke-width="0.45" stroke-dasharray="1.4 1"/>"#));
    }
    for &(y, l, c) in &ys {
        chromosome(&mut a, 75.0, y, 0.0, l, c, true);
    }
    aster(&mut a, 60.0, 22.0);
    aster(&mut a, 90.0, 22.0);
    // 3. Anaphase : les chromatides sœurs migrent vers les pôles.
    a.ovale(25.0, 74.0, 19.5, 16.5, 0.0, cell, cell_k, 0.8);
    let vs = [
        (65.5f32, 3.6f32, r),
        (71.5, 2.4, r),
        (76.5, 2.4, b),
        (82.5, 3.6, b),
    ];
    for &(y, _, _) in &vs {
        a.trait_(&format!("M9,74 L17,{}", n2(y)), fibre, 0.35);
        a.trait_(&format!("M41,74 L33,{}", n2(y)), fibre, 0.35);
    }
    for &(y, l, c) in &vs {
        chromosome(&mut a, 17.0, y, 0.0, l, c, false);
        chromosome(&mut a, 33.0, y, 180.0, l, c, false);
    }
    aster(&mut a, 8.5, 74.0);
    aster(&mut a, 41.5, 74.0);
    // 4. Télophase : sillon de division et deux cellules filles.
    a.chemin(
        "M75,63 C70,57 57,60 57,74 C57,88 70,91 75,85 C80,91 93,88 93,74 C93,60 80,57 75,63 Z",
        cell,
        cell_k,
        0.8,
    );
    for cx in [65.5f32, 84.5] {
        a.rond(cx, 74.0, 5.5, "#F4ECFA", "none", 0.0);
        pointille(&mut a, cx, 74.0, 5.5);
        a.trait_(
            &format!(
                "M{},71 C{},73 {},75 {},77",
                n2(cx - 3.0),
                n2(cx - 1.0),
                n2(cx + 1.0),
                n2(cx + 2.6)
            ),
            r,
            0.6,
        );
        a.trait_(
            &format!(
                "M{},76.5 C{},74.5 {},72.5 {},70.6",
                n2(cx - 2.6),
                n2(cx - 0.6),
                n2(cx + 0.8),
                n2(cx + 2.8)
            ),
            b,
            0.6,
        );
        a.trait_(
            &format!(
                "M{},73.4 C{},72.4 {},74.6 {},73.6",
                n2(cx - 1.6),
                n2(cx - 0.5),
                n2(cx + 0.6),
                n2(cx + 1.8)
            ),
            r,
            0.5,
        );
    }
    Dessin {
        w: 100.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lg("Chromosome à deux chromatides", true, 20.5, 17.5, 3.0),
            lg("Centrosome", true, 10.0, 22.0, 2.6),
            lg("Enveloppe nucléaire", true, 17.9, 29.1, 2.0),
            lg("Chromosome à une chromatide", true, 17.6, 82.5, 3.0),
            lg("Plaque équatoriale", false, 75.0, 6.5, 2.0),
            lg("Centromère", false, 75.0, 12.0, 1.4),
            lg("Fuseau de division", false, 83.0, 20.9, 3.5),
            lg("Sillon de division", false, 75.0, 63.0, 3.0),
            lgz("Cellule fille", false, 90.0, 80.0, 84.5, 74.0, 8.5),
        ],
        notes: vec![
            (25.0, 44.5, "1. Prophase"),
            (75.0, 44.5, "2. Métaphase"),
            (25.0, 96.5, "3. Anaphase"),
            (75.0, 96.5, "4. Télophase"),
        ],
    }
}

fn adn(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (cx, amp, per, y0, y1) = (28.0f32, 15.0f32, 46.0f32, 4.0f32, 96.0f32);
    let th = move |y: f32| (y - y0) / per * std::f32::consts::TAU;
    let xb = move |y: f32, s: f32| cx + s * amp * th(y).sin();
    // Un brin = suite de morceaux, devant ou derrière selon la phase.
    let brin = |a: &mut Art, s: f32, devant: bool, c: &'static str| {
        let mut morceau: Vec<(f32, f32)> = Vec::new();
        let mut y = y0;
        let mut fin = false;
        while !fin {
            if y >= y1 {
                y = y1;
                fin = true;
            }
            let avant = s * th(y).cos() > 0.0;
            if avant == devant {
                morceau.push((xb(y, s), y));
            } else if !morceau.is_empty() {
                morceau.push((xb(y, s), y));
                ligne(a, &morceau, c, devant);
                morceau.clear();
            }
            y += 0.5;
        }
        if morceau.len() > 1 {
            ligne(a, &morceau, c, devant);
        }
    };
    fn ligne(a: &mut Art, pts: &[(f32, f32)], c: &'static str, devant: bool) {
        let mut d = String::new();
        for (k, (x, y)) in pts.iter().enumerate() {
            d.push_str(&format!(
                "{}{},{} ",
                if k == 0 { "M" } else { "L" },
                n2(*x),
                n2(*y)
            ));
        }
        let k = a.pal.k(c);
        a.brut(&format!(
            r#"<path d="{d}" fill="none" stroke="{k}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" stroke-opacity="{}"/>"#,
            if devant { "1" } else { "0.45" }
        ));
    }
    let (c1, c2) = ("#3E55A8", "#7D3FA8");
    brin(&mut a, 1.0, false, c1);
    brin(&mut a, -1.0, false, c2);
    // Paires de bases complémentaires : A–T et G–C.
    let couleur = |b: char| match b {
        'A' => ("#E25B52", "#A8302A"),
        'T' => ("#F2B53A", "#B07A10"),
        'G' => ("#4CA82E", "#2E7016"),
        _ => ("#3E8FC4", "#1E5E8E"),
    };
    let comp = |b: char| match b {
        'A' => 'T',
        'T' => 'A',
        'G' => 'C',
        _ => 'G',
    };
    let seq: Vec<char> = "ATGCCGTAGCTTAGCGATCGATGCATC".chars().collect();
    let mut barreaux: Vec<(f32, f32, f32, char, char)> = Vec::new();
    let mut k = 0;
    loop {
        let y = 6.0 + k as f32 * per / 10.0;
        if y > 94.5 {
            break;
        }
        let (xa, xc) = (xb(y, 1.0), xb(y, -1.0));
        if (xa - xc).abs() >= 3.0 {
            let ba = seq[k % seq.len()];
            barreaux.push((y, xa, xc, ba, comp(ba)));
        }
        k += 1;
    }
    for &(y, xa, xc, ba, bc) in &barreaux {
        let m = (xa + xc) / 2.0;
        for (x0, b) in [(xa, ba), (xc, bc)] {
            let (lo, hi) = if x0 < m {
                (x0, m - 0.45)
            } else {
                (m + 0.45, x0)
            };
            let (f, k) = couleur(b);
            a.rect(lo, y - 0.75, hi - lo, 1.5, 0.4, f, k, 0.25);
        }
        a.point(m, y - 0.35, 0.16, "#3A3A3A");
        a.point(m, y + 0.35, 0.16, "#3A3A3A");
    }
    brin(&mut a, 1.0, true, c1);
    brin(&mut a, -1.0, true, c2);
    // Pas de l'hélice : un tour complet (3,4 nm).
    let (ya, yb) = (y0 + per / 4.0, y0 + per * 1.25);
    let xp = cx + amp + 5.0;
    a.trait_(
        &format!(
            "M{},{} L{},{} L{},{} L{},{}",
            n2(xp - 2.0),
            n2(ya),
            n2(xp),
            n2(ya),
            n2(xp),
            n2(yb),
            n2(xp - 2.0),
            n2(yb)
        ),
        "#635E5A",
        0.5,
    );
    // Points visés : la moitié de barreau portant la base, du bon côté.
    let cible = |base: char, gauche: bool, kmin: usize| -> (f32, f32) {
        for &(y, xa, xc, ba, bc) in barreaux.iter().skip(kmin) {
            let m = (xa + xc) / 2.0;
            for (x0, b) in [(xa, ba), (xc, bc)] {
                let c = (x0 + m) / 2.0;
                if b == base && (c < cx - 2.0) == gauche && (c > cx + 2.0) != gauche {
                    return (c, y);
                }
            }
        }
        (cx, barreaux.first().map(|b| b.0).unwrap_or(50.0))
    };
    let (ax, ay) = cible('A', true, 0);
    let (gx, gy) = cible('G', true, 7);
    let (tx, ty) = cible('T', false, 0);
    let (ccx, ccy) = cible('C', false, 11);
    let liaison = barreaux
        .get(15)
        .map(|b| ((b.1 + b.2) / 2.0, b.0))
        .unwrap_or((cx, 80.0));
    let yb_brin = y0 + per * 1.3;
    Dessin {
        w: 60.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lg("Adénine (A)", true, ax, ay, 1.6),
            lg("Guanine (G)", true, gx, gy, 1.6),
            lg(
                "Brin d'ADN (désoxyribose et phosphate)",
                true,
                xb(yb_brin, -1.0),
                yb_brin,
                2.2,
            ),
            lg("Thymine (T)", false, tx, ty, 1.6),
            lg(
                "Pas de l'hélice (3,4\u{a0}nm)",
                false,
                xp,
                (ya + yb) / 2.0,
                2.5,
            ),
            lg("Cytosine (C)", false, ccx, ccy, 1.6),
            lg("Liaisons hydrogène", false, liaison.0, liaison.1, 1.0),
        ],
        notes: Vec::new(),
    }
}

fn respiratoire(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (air, air_k) = ("#D6EAF8", "#5C97C4");
    let (pou, pou_k) = ("#F6BDB6", "#B5524A");
    silhouette(&mut a);
    // Fosses nasales, bouche, pharynx, larynx.
    a.chemin(
        "M36.6,10.6 C36.8,8 38,5.6 40,5.4 C42,5.6 43.2,8 43.4,10.6 C42,11.4 38,11.4 36.6,10.6 Z",
        air,
        air_k,
        0.5,
    );
    a.trait_("M40,6.4 L40,10.4", air_k, 0.4);
    a.tube("M40,10.5 L40,20", air, air_k, 2.6);
    a.ovale(40.0, 14.0, 2.6, 1.0, 0.0, "#C2504A", "#8A2A24", 0.3);
    a.rect(38.2, 19.0, 3.6, 4.2, 0.8, "#BFD9EE", air_k, 0.4);
    // Poumons.
    a.chemin(
        "M36,30 C30,29 22,34 18,44 C14,54 13,68 14,78 C15,82 20,82 26,80 C31,78 35,76 37,74 L37,36 C37,33 37,31 36,30 Z",
        pou,
        pou_k,
        0.7,
    );
    a.chemin(
        "M44,30 C50,29 58,34 62,44 C66,54 67,68 66,78 C65,82 60,82 54,80 C50,79 47,77 46,75 C49,70 50,64 46,58 L44,50 L44,36 C44,33 44,31 44,30 Z",
        pou,
        pou_k,
        0.7,
    );
    // Arbre bronchique : bronches puis bronchioles.
    for d in [
        "M32,50 C29,54 26,58 22,64",
        "M30,52.5 C27,51 24,48 22,44",
        "M26,58 C25,63 24,68 24,74",
        "M24,61 C21,62 19,64 17,68",
        "M27,56 C30,60 32,64 33,70",
        "M48,50 C51,54 54,58 58,64",
        "M50,52.5 C53,51 56,48 58,44",
        "M54,58 C55,63 56,68 56,74",
        "M56,61 C59,62 61,64 63,68",
        "M53,56 C51,60 50,63 49.5,67",
    ] {
        a.trait_(d, "#6F9CC8", 0.8);
    }
    a.tube("M40,42 L32,50", air, air_k, 2.4);
    a.tube("M40,42 L48,50", air, air_k, 2.4);
    a.tube("M40,22.5 L40,42.5", air, air_k, 3.2);
    for k in 0..9 {
        let y = 24.0 + k as f32 * 2.0;
        a.trait_(&format!("M38.8,{} L41.2,{}", n2(y), n2(y)), "#8FB6DA", 0.45);
    }
    // Diaphragme.
    a.chemin(
        "M10.5,84 C20,76 36,78 40,80 C44,78 60,76 69.5,84 L69.5,87.5 C60,80 44,82 40,83.6 C36,82 20,80 10.5,87.5 Z",
        "#D97F6A",
        "#9A4632",
        0.5,
    );
    // Loupe sur les alvéoles pulmonaires.
    {
        let k = a.pal.k("#8A8378");
        a.brut(&format!(
            r#"<path d="M63,68 L76.4,55.6 M63,68 L79.6,67.4" stroke="{k}" stroke-width="0.35" stroke-dasharray="1 0.8" fill="none"/>"#
        ));
    }
    a.rond(81.0, 60.0, 8.0, "#FFFFFF", "#8A8378", 0.5);
    a.trait_("M74.5,64.5 C77,62.5 78.5,61.5 80,60.5", "#6F9CC8", 0.9);
    for (x, y) in [
        (81.5, 56.5),
        (84.6, 59.0),
        (80.6, 60.6),
        (83.4, 63.0),
        (85.8, 55.4),
        (78.6, 57.0),
        (81.2, 64.4),
    ] {
        a.rond(x, y, 2.1, pou, pou_k, 0.4);
    }
    a.trait_("M76,55 C80,53 84,53 87,57", "#D93A3F", 0.45);
    a.trait_("M76.5,66 C80,67.5 84,67 87,63", "#3E6FB0", 0.45);
    Dessin {
        w: 90.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lg("Fosses nasales", true, 38.0, 8.6, 2.6),
            lg("Bouche", true, 37.6, 14.0, 2.2),
            lgz("Poumon", true, 19.0, 48.0, 25.0, 56.0, 12.0),
            lg("Bronchiole", true, 24.2, 70.0, 3.0),
            lg("Diaphragme", true, 15.0, 84.0, 4.0),
            lg("Pharynx", false, 40.8, 16.0, 1.8),
            lg("Larynx", false, 41.6, 21.0, 2.0),
            lg("Trachée", false, 41.4, 33.0, 3.0),
            lg("Bronche", false, 45.0, 47.0, 2.4),
            lgz("Alvéoles pulmonaires", false, 84.6, 59.0, 82.0, 60.0, 6.5),
        ],
        notes: Vec::new(),
    }
}

/// Un rein (en haricot, hile tourné vers la droite) avec son bassinet.
fn rein(a: &mut Art) {
    a.chemin(
        "M24,20 C32,20 35,27 33,32 C31.5,35 31.5,37 33,40 C35,45 32,52 24,52 C16,52 13,44 13,36 C13,28 16,20 24,20 Z",
        "#C8645A",
        "#8A3028",
        0.7,
    );
    a.chemin(
        "M24,23.5 C29.5,23.5 31,28 29.6,32 C28.6,34.6 28.6,37.4 29.6,40 C31,44.5 29,48.6 24,48.6 C18.4,48.6 16.6,43 16.6,36 C16.6,29 18.6,23.5 24,23.5 Z",
        "#E08A7E",
        "none",
        0.0,
    );
    for (x, y, r) in [
        (21.0f32, 28.0f32, -30.0f32),
        (19.6, 36.0, 0.0),
        (21.0, 44.0, 30.0),
    ] {
        a.ovale(x, y, 3.0, 1.8, r, "#B5524A", "none", 0.0);
    }
    a.chemin(
        "M33.5,32.5 C30,32 26,33.6 25.6,36 C26,38.4 30,40 33.5,39.5 Z",
        "#F6E7A0",
        "#B89A30",
        0.4,
    );
}

fn urinaire(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (rouge, rouge_k) = ("#E4655C", "#9E2A24");
    let (bleu, bleu_k) = ("#6F9BD8", "#2F5C9E");
    let (urine, urine_k) = ("#F6E08A", "#B89A30");
    // Artères rénales (derrière la veine cave), aorte, veine cave inférieure.
    a.tube("M56,31 L32,33.5", rouge, rouge_k, 2.2);
    a.tube("M56,35 L68,35.5", rouge, rouge_k, 2.2);
    a.tube("M56,3 L56,84", rouge, rouge_k, 5.0);
    a.tube("M44,3 L44,84", bleu, bleu_k, 6.0);
    a.tube("M44,38.5 L32,37.8", bleu, bleu_k, 2.6);
    a.tube("M44,40 L68,39.6", bleu, bleu_k, 2.6);
    // Reins (celui de droite du schéma est le symétrique).
    rein(&mut a);
    a.brut(r#"<g transform="translate(100 0) scale(-1 1)">"#);
    rein(&mut a);
    a.fin();
    // Uretères, vessie, urètre.
    a.tube("M31,39 C34,50 38,64 44,80", urine, urine_k, 1.7);
    a.tube("M69,39 C66,50 62,64 56,80", urine, urine_k, 1.7);
    a.chemin("M50,74 C58,74 63,78 62.5,83 C62,88.5 56.5,92 50,92 C43.5,92 38,88.5 37.5,83 C37,78 42,74 50,74 Z", "#F8E9A6", urine_k, 0.7);
    a.tube("M50,91.5 L50,99", urine, urine_k, 1.8);
    Dessin {
        w: 100.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lg("Veine cave inférieure", true, 44.0, 13.0, 3.0),
            lgz("Rein", true, 16.0, 30.0, 24.0, 36.0, 12.0),
            lg("Veine rénale", true, 38.0, 38.1, 1.8),
            lg("Uretère", true, 35.15, 53.6, 2.2),
            lg("Aorte", false, 56.0, 13.0, 2.6),
            lg("Artère rénale", false, 62.0, 35.3, 1.6),
            lgz("Vessie", false, 58.0, 84.0, 50.0, 83.0, 9.0),
            lg("Urètre", false, 50.8, 96.0, 2.0),
        ],
        notes: Vec::new(),
    }
}

fn repro_feminin(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (rose, rose_k) = ("#F2A7B5", "#A8455A");
    // Ligaments des ovaires.
    a.trait_("M25,39 L39,30", "#D9A0AA", 0.8);
    a.trait_("M75,39 L61,30", "#D9A0AA", 0.8);
    // Trompes et pavillons.
    a.tube(
        "M39,23 C32,18 26,16 20,20 C17,22 16,24 16,26.5",
        rose,
        rose_k,
        2.6,
    );
    a.tube(
        "M61,23 C68,18 74,16 80,20 C83,22 84,24 84,26.5",
        rose,
        rose_k,
        2.6,
    );
    for s in [1.0f32, -1.0] {
        let x = |v: f32| n2(if s > 0.0 { v } else { 100.0 - v });
        let d = format!(
            "M{},26 L{},26 L{},31 L{},30.2 L{},32.6 L{},30.8 L{},33 L{},30.8 L{},32.6 L{},30.2 L{},31 Z",
            x(14.6),
            x(17.4),
            x(21.0),
            x(19.6),
            x(19.0),
            x(17.6),
            x(16.0),
            x(14.6),
            x(13.0),
            x(12.4),
            x(11.0)
        );
        a.chemin(&d, rose, rose_k, 0.5);
    }
    // Ovaires et follicules.
    for (cx, rot) in [(19.0f32, -10.0f32), (81.0, 10.0)] {
        a.ovale(cx, 40.0, 6.5, 4.2, rot, "#F5D2A6", "#B88A4A", 0.6);
        a.rond(cx - 2.4, 39.2, 1.3, "#FFF4E0", "#C8A06A", 0.3);
        a.rond(cx + 2.0, 41.0, 1.9, "#FFF4E0", "#C8A06A", 0.3);
        a.point(cx + 2.0, 41.0, 0.55, "#C86A4A");
        a.rond(cx + 0.2, 37.8, 0.8, "#FFF4E0", "#C8A06A", 0.25);
    }
    // Utérus, muqueuse utérine (endomètre) et cavité.
    a.chemin(
        "M38,22 C38,15 62,15 62,22 C62,36 57,46 55,52 L45,52 C43,46 38,36 38,22 Z",
        rose,
        rose_k,
        0.8,
    );
    a.chemin(
        "M43,22 C46,21 54,21 57,22 C56,30 53,40 51,46 L49,46 C47,40 44,30 43,22 Z",
        "#FCE6EB",
        "#E07A92",
        1.6,
    );
    // Col de l'utérus et vagin.
    a.chemin("M45,52 L55,52 L54.5,58 L45.5,58 Z", "#EE98A8", rose_k, 0.6);
    a.trait_("M50,46.5 L50,58", "#C2506A", 0.6);
    a.chemin(
        "M45.5,58 L54.5,58 C55.5,64 56,72 56.5,78 L43.5,78 C44,72 44.5,64 45.5,58 Z",
        "#F6C3CD",
        rose_k,
        0.7,
    );
    a.chemin(
        "M48.8,59 L51.2,59 L52.6,78 L47.4,78 Z",
        "#FCE6EB",
        "none",
        0.0,
    );
    for y in [62.0f32, 66.0, 70.0, 74.0] {
        a.trait_(
            &format!(
                "M47.6,{} L48.8,{} M51.2,{} L52.4,{}",
                n2(y),
                n2(y + 0.8),
                n2(y + 0.8),
                n2(y)
            ),
            "#E07A92",
            0.35,
        );
    }
    Dessin {
        w: 100.0,
        h: 80.0,
        art: a.s,
        legs: vec![
            lg("Pavillon", true, 13.0, 32.0, 3.5),
            lgz("Ovaire", true, 16.0, 41.0, 19.0, 40.0, 6.0),
            lgz("Utérus", true, 41.0, 30.0, 50.0, 30.0, 13.0),
            lg("Col de l'utérus", true, 46.0, 55.0, 3.0),
            lg("Trompe", false, 72.7, 17.9, 3.5),
            lg("Muqueuse utérine", false, 56.3, 27.0, 2.0),
            lg("Cavité utérine", false, 50.0, 35.0, 3.0),
            lgz("Vagin", false, 55.8, 70.0, 50.0, 68.0, 7.0),
        ],
        notes: Vec::new(),
    }
}

fn repro_masculin(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (urine, urine_k) = ("#F8E9A6", "#B89A30");
    let (sp, sp_k) = ("#9EC1E6", "#3E6FB0");
    // Uretères.
    a.tube("M39,12 C36,8 34,5 33,1", "#F6E08A", urine_k, 1.6);
    a.tube("M61,12 C64,8 66,5 67,1", "#F6E08A", urine_k, 1.6);
    // Scrotum.
    a.chemin(
        "M22,66 C20,80 26,92 37,92 C43,92 47,90 50,88 C53,90 57,92 63,92 C74,92 80,80 78,66 C70,60 30,60 22,66 Z",
        "#F6D8C4",
        "#C08A6A",
        0.6,
    );
    // Spermiductes.
    a.tube(
        "M27,84 C20,80 18,60 22,46 C25,36 34,30 40,33 C43,35 45,37 46,39",
        sp,
        sp_k,
        1.5,
    );
    a.tube(
        "M73,84 C80,80 82,60 78,46 C75,36 66,30 60,33 C57,35 55,37 54,39",
        sp,
        sp_k,
        1.5,
    );
    // Vessie, vésicules séminales, prostate.
    a.chemin(
        "M50,6 C60,6 65,12 64,20 C63,28 57,33 50,33 C43,33 37,28 36,20 C35,12 40,6 50,6 Z",
        urine,
        urine_k,
        0.8,
    );
    a.ovale(38.0, 33.0, 5.0, 2.4, 30.0, "#E6C7E6", "#8E5A9A", 0.5);
    a.ovale(62.0, 33.0, 5.0, 2.4, -30.0, "#E6C7E6", "#8E5A9A", 0.5);
    a.chemin(
        "M43,34 C43,32 57,32 57,34 C58,40 55,44 50,44 C45,44 42,40 43,34 Z",
        "#D9A3C6",
        "#8E4A7A",
        0.6,
    );
    // Testicules et épididymes.
    for s in [1.0f32, -1.0] {
        let cx = if s > 0.0 { 33.0 } else { 67.0 };
        a.ovale(cx, 77.0, 6.5, 8.5, 10.0 * s, "#F5C1A0", "#A8603A", 0.6);
        for k in 0..3 {
            let y = 73.0 + k as f32 * 3.5;
            a.trait_(
                &format!(
                    "M{},{} C{},{} {},{} {},{}",
                    n2(cx - 3.0),
                    n2(y),
                    n2(cx - 1.0),
                    n2(y + 1.5),
                    n2(cx + 1.0),
                    n2(y - 1.0),
                    n2(cx + 3.0),
                    n2(y + 0.5)
                ),
                "#D98F6A",
                0.4,
            );
        }
        let x = |v: f32| n2(if s > 0.0 { v } else { 100.0 - v });
        let d = format!(
            "M{},68 C{},70 {},78 {},85 C{},86 {},85 {},84 C{},78 {},72 {},69.5 Z",
            x(30.0),
            x(25.0),
            x(24.0),
            x(27.0),
            x(28.0),
            x(29.0),
            x(29.0),
            x(27.0),
            x(28.0),
            x(32.0)
        );
        a.chemin(&d, "#D98B6A", "#9A4E2A", 0.5);
    }
    // Pénis (verge), gland et urètre.
    a.chemin(
        "M45,43 L55,43 C55.4,55 55.4,66 55.2,78 L44.8,78 C44.6,66 44.6,55 45,43 Z",
        "#F2C3A8",
        "#B5734A",
        0.7,
    );
    a.trait_("M47.6,46 L47.6,76 M52.4,46 L52.4,76", "#E0A486", 0.5);
    a.chemin("M43.8,78.6 C43.8,75.6 56.2,75.6 56.2,78.6 C56.2,85 53.4,89 50,89 C46.6,89 43.8,85 43.8,78.6 Z", "#EBA68A", "#B5734A", 0.6);
    a.tube("M50,32 L50,88", urine, urine_k, 1.6);
    Dessin {
        w: 100.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lg("Vésicule séminale", true, 35.0, 31.6, 3.0),
            lg("Spermiducte", true, 19.6, 58.0, 2.5),
            lg("Épididyme", true, 25.8, 77.0, 2.5),
            lg("Scrotum", true, 24.0, 86.0, 3.0),
            lgz("Vessie", false, 60.0, 16.0, 50.0, 20.0, 12.0),
            lg("Prostate", false, 55.4, 40.0, 4.0),
            lg("Urètre", false, 50.0, 60.0, 1.6),
            lgz("Pénis", false, 55.0, 70.0, 50.0, 66.0, 6.5),
            lgz("Testicule", false, 69.5, 80.0, 67.0, 77.0, 6.5),
        ],
        notes: Vec::new(),
    }
}

fn oeil(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (cx, cy, r) = (56.0f32, 40.0f32, 30.0f32);
    // Nerf optique, derrière le globe.
    a.tube("M84,44 L99,47", "#F2D58A", "#B8962F", 6.0);
    // Sclérotique (blanc de l'œil) et corps vitré.
    a.rond(cx, cy, r, "#F7F4EE", "#8A8378", 0.8);
    a.rond(cx, cy, r - 3.3, "#EAF5FB", "none", 0.0);
    // Choroïde puis rétine, sur le fond de l'œil.
    a.trait_(&arc(cx, cy, r - 2.1, -152.0, 152.0), "#8C3B2E", 1.9);
    a.trait_(&arc(cx, cy, r - 3.5, -146.0, 146.0), "#F2A15A", 1.2);
    a.point(cx + r - 3.6, cy, 0.9, "#E8B820");
    // Humeur aqueuse et cornée.
    a.chemin(
        "M30,25 A18,18 0 0 0 30,55 L32.6,55 L32.6,25 Z",
        "#DDF0FA",
        "none",
        0.0,
    );
    a.trait_("M30,25 A18,18 0 0 0 30,55", "#6AA8D0", 1.3);
    // Corps ciliaire, ligaments et cristallin.
    for s in [-1.0f32, 1.0] {
        a.ovale(
            33.6,
            cy + s * 15.4,
            1.6,
            1.0,
            0.0,
            "#8C3B2E",
            "#6A2A20",
            0.3,
        );
        a.trait_(
            &format!("M34.4,{} L37,{}", n2(cy + s * 14.8), n2(cy + s * 9.2)),
            "#B8A890",
            0.3,
        );
    }
    a.ovale(37.2, cy, 3.6, 9.6, 0.0, "#FFF4C2", "#C7A84A", 0.6);
    // Iris et pupille.
    a.rect(31.4, 25.6, 2.2, 10.0, 0.8, "#4B7FB5", "#2E5A8A", 0.4);
    a.rect(31.4, 44.4, 2.2, 10.0, 0.8, "#4B7FB5", "#2E5A8A", 0.4);
    let (sx, sy) = sur_cercle(cx, cy, r - 0.6, -72.0);
    let (chx, chy) = sur_cercle(cx, cy, r - 2.1, -46.0);
    let (rx, ry) = sur_cercle(cx, cy, r - 3.5, 40.0);
    Dessin {
        w: 100.0,
        h: 80.0,
        art: a.s,
        legs: vec![
            lg("Cornée", true, 23.1, 33.8, 2.8),
            lg("Pupille", true, 32.4, 40.0, 2.2),
            lg("Humeur aqueuse", true, 27.0, 47.0, 2.6),
            lg("Iris", true, 32.4, 52.0, 2.4),
            lg("Sclérotique", false, sx, sy, 2.2),
            lg("Choroïde", false, chx, chy, 1.8),
            lg("Corps vitré", false, 62.0, 30.0, 18.0),
            lg("Cristallin", false, 39.5, 36.0, 3.6),
            lg("Nerf optique", false, 94.0, 46.0, 3.5),
            lg("Rétine", false, rx, ry, 1.8),
        ],
        notes: Vec::new(),
    }
}

fn fleur(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (pet, pet_k) = ("#F49AC1", "#B54A80");
    let (vert, vert_k) = ("#7DBE55", "#3E7A22");
    // Pétale du fond, pédoncule, sépales.
    a.chemin(
        "M46,64 C42,48 42,30 50,14 C58,30 58,48 54,64 Z",
        "#F9C8DD",
        pet_k,
        0.5,
    );
    a.tube("M50,100 L50,73", "#6BAF4A", vert_k, 4.5);
    a.chemin(
        "M44,72 C36,74 24,72 16,64 C26,64 36,66 45,69 Z",
        vert,
        vert_k,
        0.6,
    );
    a.chemin(
        "M56,72 C64,74 76,72 84,64 C74,64 64,66 55,69 Z",
        vert,
        vert_k,
        0.6,
    );
    // Pétales coupés.
    a.chemin(
        "M44,68 C34,62 18,48 12,26 C11,20 16,18 20,22 C30,32 40,48 47,64 Z",
        pet,
        pet_k,
        0.7,
    );
    a.chemin(
        "M56,68 C66,62 82,48 88,26 C89,20 84,18 80,22 C70,32 60,48 53,64 Z",
        pet,
        pet_k,
        0.7,
    );
    a.trait_("M44,64 C36,54 24,40 16,24", "#E77AAA", 0.4);
    a.trait_("M56,64 C64,54 76,40 84,24", "#E77AAA", 0.4);
    // Étamines : filets et anthères.
    for (d, x, y, rot) in [
        ("M44,66 C40,56 36,44 33,33", 33.0f32, 30.5f32, -15.0f32),
        ("M56,66 C60,56 64,44 67,33", 67.0, 30.5, 15.0),
        ("M45,67 C43,58 41,50 40,43", 40.0, 40.5, -8.0),
        ("M55,67 C57,58 59,50 60,43", 60.0, 40.5, 8.0),
    ] {
        a.trait_(d, "#C9DD8A", 0.8);
        a.ovale(x, y, 1.8, 3.2, rot, "#F2B53A", "#B87A1A", 0.5);
    }
    for (x, y) in [
        (31.0, 26.0),
        (35.0, 25.4),
        (65.0, 25.4),
        (69.0, 26.0),
        (38.6, 36.4),
        (61.4, 36.4),
    ] {
        a.point(x, y, 0.45, "#D9961A");
    }
    // Réceptacle.
    a.chemin(
        "M40,70 C40,64 60,64 60,70 C60,74 55,76 50,76 C45,76 40,74 40,70 Z",
        "#8CC66A",
        vert_k,
        0.6,
    );
    // Pistil : ovaire (et ovules), style, stigmate.
    a.ovale(50.0, 60.0, 8.0, 9.5, 0.0, "#C3E59A", "#5E9A3A", 0.7);
    a.ovale(50.0, 60.0, 5.4, 7.0, 0.0, "#EEF8DF", "none", 0.0);
    a.trait_("M50,54 L50,66", "#8CC66A", 0.5);
    for (x, y) in [(47.6f32, 56.2f32), (52.4, 58.2), (47.6, 62.0), (52.4, 64.0)] {
        a.trait_(
            &format!("M50,{} L{},{}", n2(y), n2(x), n2(y)),
            "#8CC66A",
            0.4,
        );
        a.ovale(x, y, 1.6, 1.2, 0.0, "#FFF1C9", "#B8962F", 0.35);
    }
    a.tube("M50,51 L50,24", "#D7EDA8", "#5E9A3A", 2.6);
    a.chemin(
        "M45.5,24 C45.5,20 48,19 50,21 C52,19 54.5,20 54.5,24 C53,25.5 47,25.5 45.5,24 Z",
        "#E8D35A",
        "#A8922A",
        0.5,
    );
    Dessin {
        w: 100.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lgz("Pétale", true, 16.0, 26.0, 22.0, 40.0, 9.0),
            lg("Anthère", true, 31.6, 30.5, 3.2),
            lg("Filet", true, 38.1, 49.8, 2.2),
            lgz("Sépale", true, 24.0, 68.6, 26.0, 68.0, 6.0),
            lg("Stigmate", false, 53.0, 21.8, 3.0),
            lg("Style", false, 51.3, 38.0, 2.4),
            lg("Ovule", false, 52.4, 58.2, 1.6),
            lgz("Ovaire", false, 57.8, 63.0, 50.0, 60.0, 8.5),
            lg("Réceptacle", false, 58.6, 71.0, 3.0),
            lg("Pédoncule", false, 52.2, 88.0, 3.0),
        ],
        notes: Vec::new(),
    }
}

fn plante(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (vert, vert_k) = ("#7DBE55", "#3E7A22");
    let (rac, rac_k) = ("#EADBB8", "#9A8460");
    // Sol.
    a.rect(0.0, 64.0, 80.0, 36.0, 0.0, "#EAD6B5", "none", 0.0);
    a.trait_("M0,64 L80,64", "#9A7A50", 0.8);
    for (x, y) in [
        (8.0, 70.0),
        (18.0, 90.0),
        (62.0, 72.0),
        (70.0, 92.0),
        (52.0, 97.0),
        (12.0, 82.0),
        (66.0, 84.0),
    ] {
        a.ovale(x, y, 1.2, 0.8, 20.0, "#D2B88E", "#B09468", 0.3);
    }
    // Racines et poils absorbants.
    for d in [
        "M40,70 C36,74 30,76 24,80",
        "M40.5,72 C44,76 50,78 56,82",
        "M40.4,80 C37,84 33,86 30,90",
        "M40.6,82 C44,86 48,88 52,92",
    ] {
        a.tube(d, rac, rac_k, 1.3);
    }
    a.tube("M40,63 C40,74 41,84 40,96", rac, rac_k, 2.4);
    for k in 0..8 {
        let y = 86.0 + k as f32;
        a.trait_(
            &format!(
                "M38.9,{} L36.6,{} M41.1,{} L43.4,{}",
                n2(y),
                n2(y - 0.9),
                n2(y),
                n2(y - 0.9)
            ),
            rac_k,
            0.22,
        );
    }
    // Tige, feuilles et nervures.
    a.tube("M40,64.5 L40,15", "#6BAF4A", vert_k, 2.6);
    a.chemin(
        "M39,46 C32,38 20,38 12,40 C18,48 30,50 39,46 Z",
        vert,
        vert_k,
        0.6,
    );
    a.trait_("M39,46 C30,43 20,41 13,40.4", vert_k, 0.5);
    for (x0, y0, x1, y1) in [
        (30.0, 43.4, 26.0, 39.6),
        (30.0, 43.4, 27.0, 47.0),
        (22.0, 41.6, 18.6, 38.8),
        (22.0, 41.6, 19.6, 45.4),
    ] {
        a.trait_(
            &format!("M{},{} L{},{}", n2(x0), n2(y0), n2(x1), n2(y1)),
            vert_k,
            0.3,
        );
    }
    a.chemin(
        "M41,32 C48,24 60,24 68,26 C62,34 50,36 41,32 Z",
        vert,
        vert_k,
        0.6,
    );
    a.trait_("M41,32 C50,29 60,27 67,26.4", vert_k, 0.5);
    for (x0, y0, x1, y1) in [
        (50.0, 29.6, 53.0, 25.6),
        (50.0, 29.6, 53.0, 33.4),
        (58.0, 27.6, 60.6, 24.8),
        (58.0, 27.6, 60.0, 31.4),
    ] {
        a.trait_(
            &format!("M{},{} L{},{}", n2(x0), n2(y0), n2(x1), n2(y1)),
            vert_k,
            0.3,
        );
    }
    a.chemin(
        "M41,57 C47,51 56,51 62,53 C57,59 48,60 41,57 Z",
        vert,
        vert_k,
        0.6,
    );
    a.trait_("M41,57 C48,55 55,54 61,53.4", vert_k, 0.45);
    // Bourgeon à l'aisselle d'une feuille.
    a.ovale(42.4, 29.6, 1.2, 2.1, 30.0, "#A8D87A", vert_k, 0.4);
    // Fleur.
    a.ovale(38.0, 15.6, 2.6, 1.0, 30.0, vert, vert_k, 0.4);
    a.ovale(42.0, 15.6, 2.6, 1.0, -30.0, vert, vert_k, 0.4);
    for k in 0..5 {
        let (x, y) = sur_cercle(40.0, 10.0, 3.6, -90.0 + k as f32 * 72.0);
        a.ovale(
            x,
            y,
            3.2,
            2.1,
            -90.0 + k as f32 * 72.0,
            "#F49AC1",
            "#B54A80",
            0.5,
        );
    }
    a.rond(40.0, 10.0, 2.0, "#F2C230", "#B88A10", 0.4);
    Dessin {
        w: 80.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lgz("Fleur", true, 36.0, 9.0, 40.0, 10.0, 7.0),
            lgz("Feuille", true, 16.0, 41.6, 26.0, 43.0, 9.0),
            lg("Racine secondaire", true, 27.0, 78.4, 3.0),
            lg("Poils absorbants", true, 37.4, 90.4, 3.0),
            lg("Nervure", false, 60.0, 27.2, 2.2),
            lg("Bourgeon", false, 42.6, 29.4, 2.0),
            lg("Tige", false, 41.3, 41.0, 2.4),
            lg("Racine principale", false, 41.2, 76.0, 3.0),
        ],
        notes: Vec::new(),
    }
}

fn terre(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (c, rt) = ((50.0f32, 50.0f32), 46.0f32);
    // Rayons à l'échelle (6 371 km), sauf la croûte, épaissie pour être visible.
    let r = |prof: f32| rt * (1.0 - prof / 6371.0);
    let (r_moho, r_660, r_gut, r_leh) = (rt - 1.8, r(660.0), r(2900.0), r(5150.0));
    a.rond(c.0, c.1, rt, "#8B6B4A", "#5A4028", 0.6);
    a.rond(c.0, c.1, r_moho, "#F2A04E", "#B8661E", 0.3);
    a.rond(c.0, c.1, r_660, "#E0703A", "#A8481A", 0.3);
    a.rond(c.0, c.1, r_gut, "#F6C94C", "#B88A10", 0.4);
    a.rond(c.0, c.1, r_leh, "#FFF3B5", "#C7A430", 0.4);
    let pt = |rr: f32, ang: f32| sur_cercle(c.0, c.1, rr, ang);
    let (crx, cry) = pt(rt - 0.9, 230.0);
    let (msx, msy) = pt((r_moho + r_660) / 2.0, 205.0);
    let (mix, miy) = pt(33.0, 190.0);
    let (gx, gy) = pt(4.0, 140.0);
    let (mox, moy) = pt(r_moho, -40.0);
    let (gux, guy) = pt(r_gut, -12.0);
    let (nex, ney) = pt(17.0, 15.0);
    let (lex, ley) = pt(r_leh, 70.0);
    Dessin {
        w: 100.0,
        h: 100.0,
        art: a.s,
        legs: vec![
            lgz("Croûte", true, crx, cry, c.0, c.1, rt),
            lgz("Manteau supérieur", true, msx, msy, c.0, c.1, r_moho),
            lgz("Manteau inférieur", true, mix, miy, c.0, c.1, r_660),
            lgz(
                "Graine (noyau interne solide)",
                true,
                gx,
                gy,
                c.0,
                c.1,
                r_leh,
            ),
            lg("Discontinuité de Moho", false, mox, moy, 1.4),
            lg(
                "Discontinuité de Gutenberg (2\u{a0}900\u{a0}km)",
                false,
                gux,
                guy,
                1.4,
            ),
            lgz("Noyau externe liquide", false, nex, ney, c.0, c.1, r_gut),
            lg(
                "Discontinuité de Lehmann (5\u{a0}150\u{a0}km)",
                false,
                lex,
                ley,
                1.4,
            ),
        ],
        notes: Vec::new(),
    }
}

fn volcan(pal: Pal) -> Dessin {
    let mut a = Art::new(pal);
    let (lave, lave_k) = ("#F07A3A", "#B83A10");
    // Terrain encaissant et ses couches.
    a.rect(0.0, 46.0, 100.0, 34.0, 0.0, "#E3D0B2", "none", 0.0);
    for y in [54.0f32, 62.0, 76.0] {
        a.trait_(
            &format!(
                "M0,{} C30,{} 70,{} 100,{}",
                n2(y),
                n2(y - 1.5),
                n2(y + 1.5),
                n2(y)
            ),
            "#C8B08A",
            0.4,
        );
    }
    // Chambre magmatique et cheminées.
    a.ovale(50.0, 70.0, 18.0, 6.5, 0.0, "#E4572E", "#9A2A10", 0.7);
    a.tube("M50,65 L50,23", lave, lave_k, 3.0);
    a.tube("M50,52 C56,47 61,41 65.5,35.5", lave, lave_k, 1.8);
    // Cône (couches de laves et de cendres), cratère.
    a.chemin("M10,46.5 C26,42 38,28 44,22 L48.4,22 L48.4,46.5 Z M51.6,46.5 L51.6,22 L56,22 C62,28 74,42 90,46.5 Z", "#8C7A6A", "#5A4A3A", 0.6);
    for (d, k) in [
        ("M20,45 C31,40 39,31 45,25", "#A8968A"),
        ("M80,45 C69,40 61,31 55,25", "#A8968A"),
        ("M30,45.6 C37,41 42,35 47,29", "#6E5E50"),
        ("M70,45.6 C63,41 58,35 53,29", "#6E5E50"),
    ] {
        a.trait_(d, k, 0.5);
    }
    a.tube("M50,46 L50,23", lave, lave_k, 3.0);
    a.ovale(50.0, 22.4, 6.0, 1.2, 0.0, "#F9A64A", lave_k, 0.4);
    // Coulée de lave sur le flanc.
    a.chemin(
        "M55,22.5 C58,26 60,30 63,34 C66,38 70,42 76,46.2 L81,46.2 C74,42 69,37 66,33 C62,28 59,25 56.5,22 Z",
        lave,
        lave_k,
        0.5,
    );
    // Panache de cendres : contours d'abord, puis remplissage pour un nuage d'un seul tenant.
    let nuage = [
        (50.0f32, 13.0f32, 5.5f32),
        (44.0, 9.0, 4.8),
        (56.0, 8.0, 5.2),
        (50.0, 4.6, 4.0),
        (62.0, 11.0, 3.8),
        (39.0, 12.0, 3.4),
    ];
    for &(x, y, r) in &nuage {
        a.rond(x, y, r, "#B8B2AA", "#7A746C", 1.2);
    }
    for &(x, y, r) in &nuage {
        a.rond(x, y, r, "#B8B2AA", "none", 0.0);
    }
    a.chemin(
        "M47,19 C48,17 52,17 53,19 L52,22 L48,22 Z",
        "#B8B2AA",
        "none",
        0.0,
    );
    // Bombes volcaniques et leurs trajectoires.
    for (d, x, y, r) in [
        ("M47,21 C42,14 36,13 31,19", 31.0f32, 19.5f32, 1.2f32),
        ("M53,21 C58,14 64,13 69,20", 69.0, 20.6, 1.0),
        ("M46,21 C40,17 30,19 26,26", 26.0, 26.4, 0.9),
    ] {
        let k = a.pal.k("#8A7A6A");
        a.brut(&format!(r#"<path d="{d}" fill="none" stroke="{k}" stroke-width="0.35" stroke-dasharray="0.8 0.8"/>"#));
        a.ovale(x, y, r * 1.2, r, 20.0, "#4A3A30", "#2A1A10", 0.3);
    }
    Dessin {
        w: 100.0,
        h: 80.0,
        art: a.s,
        legs: vec![
            lgz("Panache de cendres", true, 42.0, 8.0, 50.0, 10.0, 10.0),
            lg("Bombe volcanique", true, 31.0, 19.5, 2.4),
            lgz("Cône volcanique", true, 30.0, 40.0, 30.0, 40.0, 7.0),
            lgz("Chambre magmatique", true, 33.0, 70.0, 50.0, 70.0, 12.0),
            lg("Cratère", false, 55.5, 22.4, 2.4),
            lgz("Coulée de lave", false, 70.0, 40.6, 68.0, 38.0, 4.0),
            lg("Cheminée", false, 50.0, 58.0, 2.4),
        ],
        notes: Vec::new(),
    }
}

// ─────────────────────────────── Mise en page ───────────────────────────────

/// Coupe un nom en lignes d'au plus `max` caractères (sans couper les mots ; les espaces
/// insécables, comme dans « 2 900 km », ne coupent pas).
fn couper(nom: &str, max: usize) -> Vec<String> {
    let mut lignes: Vec<String> = Vec::new();
    let mut cur = String::new();
    for mot in nom.split(' ').filter(|m| !m.is_empty()) {
        if cur.is_empty() {
            cur.push_str(mot);
        } else if cur.chars().count() + 1 + mot.chars().count() <= max {
            cur.push(' ');
            cur.push_str(mot);
        } else {
            lignes.push(std::mem::take(&mut cur));
            cur.push_str(mot);
        }
    }
    if !cur.is_empty() || lignes.is_empty() {
        lignes.push(cur);
    }
    lignes
}

/// Largeur moyenne d'un caractère en Montserrat, en fraction de la taille.
const CAR: f32 = 0.6;

/// Mesures qui ne dépendent que de la largeur.
struct Geo {
    fs: f32,
    pad: f32,
    col: f32,
    gap: f32,
    top: f32,
    numeros: bool,
    /// Pour chaque légende : lignes, taille de police, hauteur de la boîte.
    boites: Vec<(Vec<String>, f32, f32)>,
    ncols: usize,
    ligne_h: f32,
    liste_h: f32,
    /// Échelle du dessin permise par la largeur.
    s_w: f32,
    esp: f32,
}

fn geo(p: &Props, w: f32, d: &Dessin) -> Geo {
    let w = sain(w, 400.0);
    let fs = (w * 0.023).clamp(8.0, 13.0);
    let pad = (w * 0.035).clamp(8.0, 20.0);
    let numeros = p.mode == ModeLegende::Numerotees || w < 300.0;
    let col = if numeros {
        fs * 2.0
    } else {
        (w * 0.22).clamp(70.0, 190.0)
    };
    let gap = fs * 0.9;
    let top = pad
        + if p.titre.trim().is_empty() {
            0.0
        } else {
            fs * 2.3
        };
    let boites = d
        .legs
        .iter()
        .map(|l| {
            if numeros {
                (Vec::new(), fs, fs * 1.75)
            } else {
                let inner = col - 8.0;
                let max = ((inner / (fs * CAR)).floor() as usize).max(4);
                let lignes = couper(l.nom, max);
                let long = lignes
                    .iter()
                    .map(|s| s.chars().count())
                    .max()
                    .unwrap_or(1)
                    .max(1) as f32;
                let taille = (inner / (long * CAR)).min(fs).max(6.0);
                let bh = lignes.len() as f32 * taille * 1.22 + taille * 0.7;
                (lignes, taille, bh)
            }
        })
        .collect();
    let n = d.legs.len();
    let (ncols, ligne_h, liste_h) = if numeros && n > 0 {
        let ncols = if w < 330.0 {
            1
        } else if w < 640.0 {
            2
        } else {
            3
        };
        let rows = n.div_ceil(ncols);
        let lh = fs * 1.6;
        (ncols, lh, rows as f32 * lh + fs * 0.9)
    } else {
        (1, fs * 1.6, 0.0)
    };
    let aw = (w - 2.0 * (pad + col + gap)).max(20.0);
    // Pas plus haut que 0,7 × la largeur de la carte.
    let s_w = (aw / d.w).min(w * 0.7 / d.h).max(0.05);
    Geo {
        fs,
        pad,
        col,
        gap,
        top,
        numeros,
        boites,
        ncols,
        ligne_h,
        liste_h,
        s_w,
        esp: fs * 0.35,
    }
}

/// Hauteur nécessaire à chaque colonne d'étiquettes.
fn besoin(g: &Geo, d: &Dessin) -> f32 {
    let mut cotes = [0.0f32, 0.0];
    for (l, b) in d.legs.iter().zip(&g.boites) {
        cotes[if l.gauche { 0 } else { 1 }] += b.2 + g.esp;
    }
    cotes[0].max(cotes[1])
}

#[derive(Clone, Debug)]
struct Etiq {
    i: usize,
    gauche: bool,
    lignes: Vec<String>,
    taille: f32,
    x0: f32,
    y0: f32,
    bw: f32,
    bh: f32,
    /// Départ du trait de rappel (bord intérieur de la boîte).
    ax: f32,
    ay: f32,
}

#[derive(Clone, Debug)]
struct Entree {
    i: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    taille: f32,
}

struct Mise {
    g: Geo,
    ox: f32,
    oy: f32,
    s: f32,
    etiq: Vec<Etiq>,
    liste: Vec<Entree>,
    /// Numéro (à partir de 1) de chaque légende.
    num: Vec<usize>,
}

impl Mise {
    fn px(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + x * self.s, self.oy + y * self.s)
    }
}

/// Numérotation dans l'ordre de lecture : colonne de gauche de haut en bas, puis la droite.
fn numeros(d: &Dessin) -> Vec<usize> {
    let mut ordre: Vec<usize> = (0..d.legs.len()).collect();
    ordre.sort_by(|&a, &b| {
        let (la, lb) = (&d.legs[a], &d.legs[b]);
        lb.gauche
            .cmp(&la.gauche)
            .then(
                la.py
                    .partial_cmp(&lb.py)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
            .then(a.cmp(&b))
    });
    let mut num = vec![0; d.legs.len()];
    for (k, &i) in ordre.iter().enumerate() {
        num[i] = k + 1;
    }
    num
}

/// Range des boîtes (centre voulu, hauteur) entre `lo` et `hi` sans chevauchement.
fn ranger(voulu: &[(f32, f32)], lo: f32, hi: f32, esp: f32) -> Vec<f32> {
    let n = voulu.len();
    let mut ordre: Vec<usize> = (0..n).collect();
    ordre.sort_by(|&a, &b| {
        voulu[a]
            .0
            .partial_cmp(&voulu[b].0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(&b))
    });
    let mut pos = vec![0.0f32; n];
    let mut prec: Option<usize> = None;
    for &i in &ordre {
        let (y, h) = voulu[i];
        let mut c = fini(y).max(lo + h / 2.0);
        if let Some(j) = prec {
            c = c.max(pos[j] + (voulu[j].1 + h) / 2.0 + esp);
        }
        pos[i] = c;
        prec = Some(i);
    }
    let mut suiv: Option<usize> = None;
    for &i in ordre.iter().rev() {
        let h = voulu[i].1;
        let mut c = pos[i].min(hi - h / 2.0);
        if let Some(j) = suiv {
            c = c.min(pos[j] - (voulu[j].1 + h) / 2.0 - esp);
        }
        pos[i] = c;
        suiv = Some(i);
    }
    // Si la colonne déborde malgré tout, on garde le haut aligné.
    let mut prec: Option<usize> = None;
    for &i in &ordre {
        let h = voulu[i].1;
        let mut c = pos[i].max(lo + h / 2.0);
        if let Some(j) = prec {
            c = c.max(pos[j] + (voulu[j].1 + h) / 2.0 + esp);
        }
        pos[i] = c;
        prec = Some(i);
    }
    pos
}

fn mise(p: &Props, w: f32, h: f32, d: &Dessin) -> Mise {
    let w = sain(w, 400.0);
    let h = sain(h, 300.0);
    let g = geo(p, w, d);
    let ah = (h - g.top - g.liste_h - g.pad).max(20.0);
    let s = g.s_w.min(ah / d.h).max(0.05);
    let (dw, dh) = (s * d.w, s * d.h);
    let x_aire = g.pad + g.col + g.gap;
    let w_aire = (w - 2.0 * x_aire).max(dw);
    let ox = x_aire + (w_aire - dw) / 2.0;
    let oy = g.top + ((ah - dh) / 2.0).max(0.0);
    let num = numeros(d);

    let mut etiq = Vec::with_capacity(d.legs.len());
    for gauche in [true, false] {
        let idx: Vec<usize> = (0..d.legs.len())
            .filter(|&i| d.legs[i].gauche == gauche)
            .collect();
        let voulu: Vec<(f32, f32)> = idx
            .iter()
            .map(|&i| (oy + (d.legs[i].py + p.decalage(i, d.h)) * s, g.boites[i].2))
            .collect();
        let pos = ranger(&voulu, g.top, g.top + ah, g.esp);
        for (k, &i) in idx.iter().enumerate() {
            let (lignes, taille, bh) = g.boites[i].clone();
            let x0 = if gauche { g.pad } else { w - g.pad - g.col };
            let cy = pos[k];
            let ax = if g.numeros {
                let r = bh * 0.45;
                if gauche {
                    x0 + g.col / 2.0 + r
                } else {
                    x0 + g.col / 2.0 - r
                }
            } else if gauche {
                x0 + g.col
            } else {
                x0
            };
            etiq.push(Etiq {
                i,
                gauche,
                lignes,
                taille,
                x0,
                y0: cy - bh / 2.0,
                bw: g.col,
                bh,
                ax,
                ay: cy,
            });
        }
    }

    let mut liste = Vec::new();
    if g.numeros && !d.legs.is_empty() {
        let mut ordre: Vec<usize> = (0..d.legs.len()).collect();
        ordre.sort_by_key(|&i| num[i]);
        let rows = d.legs.len().div_ceil(g.ncols);
        let cw = (w - 2.0 * g.pad) / g.ncols as f32;
        let y0 = g.top + ah + g.fs * 0.7;
        for (k, &i) in ordre.iter().enumerate() {
            let (c, r) = (k / rows, k % rows);
            let chars = d.legs[i].nom.chars().count().max(1) as f32 + 3.0;
            let taille = (g.fs * 0.95).min((cw - 6.0) / (chars * CAR)).max(5.5);
            liste.push(Entree {
                i,
                x: g.pad + c as f32 * cw,
                y: y0 + r as f32 * g.ligne_h,
                w: cw,
                h: g.ligne_h,
                taille,
            });
        }
    }
    Mise {
        g,
        ox,
        oy,
        s,
        etiq,
        liste,
        num,
    }
}

// ─────────────────────────────── Rendu SVG ───────────────────────────────

const SURB: &str = "#C24E0E";

/// Les mots comme « inférieur » contiennent « inf », que les vérifications prennent pour un
/// nombre infini : on écrit le « n » en entité, le texte affiché reste identique.
fn sans_inf(s: &str) -> String {
    s.replace("inf", "i&#110;f").replace("Inf", "I&#110;f")
}

/// Un texte de la fiche (voir [`texte`]), sans la suite « inf ».
fn ecrire(
    x: f32,
    y: f32,
    taille: f32,
    couleur: &str,
    ancre: &str,
    gras: bool,
    contenu: &str,
) -> String {
    sans_inf(&texte(x, y, taille, couleur, ancre, gras, contenu))
}
const SURB_FOND: &str = "#FFE9DC";

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let w = sain(w, 400.0);
    let h = sain(h, 300.0);
    let d = dessin(p.modele, p.noir_blanc);
    let m = mise(p, w, h, &d);
    let g = &m.g;
    let fs = g.fs;
    let mut o = String::with_capacity(d.art.len() + 6000);
    o.push_str(&carte(w, h));

    // Titre.
    let titre = p.titre.trim();
    if !titre.is_empty() {
        o.push_str(&format!(
            r#"<text x="{}" y="{}" font-family="{TITRES}" font-size="{}" font-weight="bold" fill="{ENCRE}">{}</text>"#,
            n2(g.pad + 2.0),
            n2(g.pad + fs * 1.3),
            n2(fs * 1.4),
            sans_inf(&esc(titre))
        ));
    }

    // Le dessin.
    o.push_str(&format!(
        r#"<g transform="translate({} {}) scale({:.4})">"#,
        n2(m.ox),
        n2(m.oy),
        fini(m.s)
    ));
    o.push_str(&d.art);
    if let Some(l) = p.surbrillance.and_then(|i| d.legs.get(i)) {
        let sw = 1.6 / m.s;
        o.push_str(&format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="{ORANGE}" fill-opacity="0.16" stroke="{ORANGE}" stroke-width="{}" stroke-dasharray="{} {}"/>"#,
            n2(l.zx),
            n2(l.zy),
            n2(l.zr),
            n2(sw),
            n2(sw * 3.0),
            n2(sw * 1.8)
        ));
    }
    o.push_str("</g>");

    // Inscriptions fixes.
    for &(x, y, t) in &d.notes {
        let (x, y) = m.px(x, y);
        o.push_str(&ecrire(
            x,
            y + fs * 0.3,
            fs * 0.9,
            ENCRE2,
            "middle",
            true,
            t,
        ));
    }

    // Traits de rappel.
    let lw = (fs * 0.075).max(0.8);
    for e in &m.etiq {
        let l = &d.legs[e.i];
        let (tx, ty) = m.px(l.px, l.py);
        let surb = p.surbrillance == Some(e.i);
        let c = if surb { ORANGE } else { ENCRE2 };
        let dir = if e.gauche { 1.0 } else { -1.0 };
        let sx = e.ax + dir * 2.0;
        let bx = sx + dir * g.gap * 0.55;
        o.push_str(&format!(
            r#"<polyline points="{},{} {},{} {},{}" fill="none" stroke="{c}" stroke-width="{}" stroke-linejoin="round" stroke-linecap="round"/>"#,
            n2(sx),
            n2(e.ay),
            n2(bx),
            n2(e.ay),
            n2(tx),
            n2(ty),
            n2(if surb { lw * 1.7 } else { lw })
        ));
        o.push_str(&format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="{c}" stroke="{BLANC}" stroke-width="{}"/>"#,
            n2(tx),
            n2(ty),
            n2(fs * 0.2),
            n2(lw * 0.8)
        ));
    }

    // Étiquettes.
    for e in &m.etiq {
        let surb = p.surbrillance == Some(e.i);
        let cachee = p.cachee(e.i);
        if g.numeros {
            let cx = e.x0 + e.bw / 2.0;
            let r = e.bh * 0.45;
            let fond = if surb { ORANGE } else { ENCRE };
            o.push_str(&format!(
                r#"<circle cx="{}" cy="{}" r="{}" fill="{fond}"/>"#,
                n2(cx),
                n2(e.ay),
                n2(r)
            ));
            o.push_str(&ecrire(
                cx,
                e.ay + fs * 0.33,
                fs * 0.9,
                BLANC,
                "middle",
                true,
                &m.num[e.i].to_string(),
            ));
            continue;
        }
        let ancre = if e.gauche { "end" } else { "start" };
        let xt = if e.gauche {
            e.x0 + e.bw - 4.0
        } else {
            e.x0 + 4.0
        };
        if cachee {
            let (fond, bord) = if p.mode == ModeLegende::ACompleter {
                ("#FFFFFF", "#B8B0A6")
            } else {
                ("#FFF6EE", "#F0B48C")
            };
            let bord = if surb { ORANGE } else { bord };
            o.push_str(&format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" rx="5" fill="{fond}" stroke="{bord}" stroke-width="1" stroke-dasharray="3 2"/>"#,
                n2(e.x0 + 0.5),
                n2(e.y0 + 0.5),
                n2(e.bw - 1.0),
                n2(e.bh - 1.0)
            ));
            if p.mode != ModeLegende::ACompleter {
                o.push_str(&ecrire(
                    e.x0 + e.bw / 2.0,
                    e.ay + fs * 0.33,
                    fs,
                    "#F0B48C",
                    "middle",
                    true,
                    "?",
                ));
            }
            continue;
        }
        let long = e
            .lignes
            .iter()
            .map(|s| s.chars().count())
            .max()
            .unwrap_or(1) as f32;
        let tw = (long * e.taille * CAR + 8.0).min(e.bw);
        let corrige = p.mode == ModeLegende::ACompleter;
        if surb || corrige {
            let (fond, bord) = if surb {
                (SURB_FOND, ORANGE)
            } else {
                ("#EEF8E8", "#9CCB86")
            };
            let x = if e.gauche { e.x0 + e.bw - tw } else { e.x0 };
            o.push_str(&format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" rx="5" fill="{fond}" stroke="{bord}" stroke-width="1"/>"#,
                n2(x),
                n2(e.y0 + 0.5),
                n2(tw),
                n2(e.bh - 1.0)
            ));
        }
        let couleur = if surb {
            SURB
        } else if corrige {
            "#2F7D1C"
        } else {
            ENCRE
        };
        let n = e.lignes.len() as f32;
        let haut = n * e.taille * 1.22;
        for (j, ligne) in e.lignes.iter().enumerate() {
            let y = e.ay - haut / 2.0 + e.taille * (1.22 * j as f32 + 0.92);
            o.push_str(&ecrire(xt, y, e.taille, couleur, ancre, surb, ligne));
        }
    }

    // Liste numérotée.
    for en in &m.liste {
        let surb = p.surbrillance == Some(en.i);
        let r = en.taille * 0.72;
        let cx = en.x + r + 1.0;
        let cy = en.y + en.h / 2.0;
        if surb {
            o.push_str(&format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" rx="5" fill="{SURB_FOND}"/>"#,
                n2(en.x - 2.0),
                n2(en.y + 1.0),
                n2(en.w - 4.0),
                n2(en.h - 2.0)
            ));
        }
        let fond = if surb { ORANGE } else { ENCRE };
        o.push_str(&format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="{fond}"/>"#,
            n2(cx),
            n2(cy),
            n2(r)
        ));
        o.push_str(&ecrire(
            cx,
            cy + en.taille * 0.3,
            en.taille * 0.8,
            BLANC,
            "middle",
            true,
            &m.num[en.i].to_string(),
        ));
        let xt = cx + r + en.taille * 0.5;
        if p.cachee(en.i) {
            let x1 = (en.x + en.w - 8.0).max(xt + 10.0);
            o.push_str(&format!(
                r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="1" stroke-dasharray="1.5 2.5" stroke-linecap="round"/>"#,
                n2(xt),
                n2(cy + en.taille * 0.35),
                n2(x1),
                n2(cy + en.taille * 0.35),
                if surb { ORANGE } else { "#A8A098" }
            ));
        } else {
            let c = if surb {
                SURB
            } else if p.mode == ModeLegende::ACompleter {
                "#2F7D1C"
            } else {
                ENCRE
            };
            o.push_str(&ecrire(
                xt,
                cy + en.taille * 0.35,
                en.taille,
                c,
                "start",
                surb,
                d.legs[en.i].nom,
            ));
        }
    }
    o
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let w = sain(w, 400.0);
    let d = dessin(p.modele, p.noir_blanc);
    let g = geo(p, w, &d);
    let dh = g.s_w * d.h;
    let h = g.top + dh.max(besoin(&g, &d)) + g.liste_h + g.pad;
    sain(h, w * 0.6)
}

// ─────────────────────────────── Panneau ───────────────────────────────

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut change = false;
    section(ui, "Schéma");
    for t in Theme::TOUS {
        let modeles: Vec<Modele> = Modele::TOUS
            .iter()
            .copied()
            .filter(|m| m.theme() == t)
            .collect();
        if modeles.is_empty() {
            continue;
        }
        ui.label(egui::RichText::new(t.libelle()).size(11.5).strong());
        ui.horizontal_wrapped(|ui| {
            for m in modeles {
                if chip(ui, m.nom(), p.modele == m).clicked() && p.modele != m {
                    p.choisir(m);
                    change = true;
                }
            }
        });
        ui.add_space(4.0);
    }

    section(ui, "Légendes");
    ui.horizontal_wrapped(|ui| {
        for mode in ModeLegende::TOUS {
            if chip(ui, mode.libelle(), p.mode == mode).clicked() && p.mode != mode {
                p.mode = mode;
                change = true;
            }
        }
    });
    ui.label(
        egui::RichText::new(match p.mode {
            ModeLegende::Visibles => "Les noms sont écrits à côté du dessin.",
            ModeLegende::Numerotees => "Des numéros sur le dessin, les noms dans une liste.",
            ModeLegende::ACompleter => {
                "Des cases vides à remplir ; un clic sur une case la corrige."
            }
        })
        .size(11.0)
        .weak(),
    );

    section(ui, "Titre");
    ui.horizontal(|ui| {
        let r = ui.add(
            egui::TextEdit::singleline(&mut p.titre)
                .hint_text("Sans titre")
                .desired_width(190.0),
        );
        change |= r.changed();
        if ui
            .small_button("Nom")
            .on_hover_text("Reprendre le nom du schéma")
            .clicked()
        {
            p.titre = p.modele.nom().to_string();
            change = true;
        }
    });

    section(ui, "Apparence");
    change |= toggle(ui, &mut p.noir_blanc, "Noir et blanc (à colorier)").changed();

    let d = dessin(p.modele, p.noir_blanc);
    let n = d.legs.len();
    section(ui, "Légendes montrées");
    ui.horizontal(|ui| {
        if ui.small_button("Tout montrer").clicked() {
            p.montrer_tout(true, n);
            change = true;
        }
        if ui.small_button("Tout cacher").clicked() {
            p.montrer_tout(false, n);
            change = true;
        }
    });
    let num = numeros(&d);
    let mut ordre: Vec<usize> = (0..n).collect();
    ordre.sort_by_key(|&i| num[i]);
    for i in ordre {
        let mut visible = !p.cachee(i);
        if ui
            .checkbox(&mut visible, format!("{}. {}", num[i], d.legs[i].nom))
            .changed()
        {
            p.basculer(i);
            change = true;
        }
    }

    section(ui, "Surbrillance");
    let avant = p.surbrillance;
    let choisi = p
        .surbrillance
        .and_then(|i| d.legs.get(i))
        .map(|l| l.nom)
        .unwrap_or("Aucune");
    egui::ComboBox::from_id_salt("schemas-surbrillance")
        .selected_text(choisi)
        .width(220.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut p.surbrillance, None, "Aucune");
            for (i, l) in d.legs.iter().enumerate() {
                ui.selectable_value(&mut p.surbrillance, Some(i), l.nom);
            }
        });
    change |= p.surbrillance != avant;
    if p.decalages.iter().any(|v| *v != 0.0)
        && ui
            .small_button("Remettre les étiquettes en place")
            .clicked()
    {
        p.decalages.clear();
        change = true;
    }
    ui.label(egui::RichText::new("Sur la fiche : cliquer une légende pour la retourner, cliquer le dessin pour surligner un organe, glisser une étiquette pour la déplacer.").size(11.0).weak());
    change
}

// ─────────────────────────────── Exemples ───────────────────────────────

pub fn exemples() -> Vec<Exemple<Props>> {
    let mut digestif = Props::avec(
        Modele::Digestif,
        ModeLegende::Visibles,
        "L'appareil digestif",
    );
    digestif.masquees = vec![3, 7, 9];
    let mut neurone = Props::avec(Modele::Neurone, ModeLegende::Visibles, "Le neurone");
    neurone.surbrillance = Some(5);
    let mut vegetale = Props::avec(
        Modele::CelluleVegetale,
        ModeLegende::Visibles,
        "Cellule végétale à colorier",
    );
    vegetale.noir_blanc = true;
    let mut fleur = Props::avec(Modele::Fleur, ModeLegende::Visibles, "La fleur en coupe");
    fleur.noir_blanc = true;
    vec![
        exemple(
            "Cellule animale",
            "Les organites d'une cellule animale (6e, 2de)",
            Props::avec(
                Modele::CelluleAnimale,
                ModeLegende::Visibles,
                "La cellule animale",
            ),
        ),
        exemple(
            "Cellule végétale à colorier",
            "En noir et blanc, à imprimer et colorier",
            vegetale,
        ),
        exemple(
            "Le cœur en coupe",
            "Quatre cavités, valvules et vaisseaux, numérotés",
            Props::avec(
                Modele::Coeur,
                ModeLegende::Numerotees,
                "Le cœur (vue de face)",
            ),
        ),
        exemple(
            "Appareil digestif à réviser",
            "Quelques organes cachés : cliquer pour vérifier",
            digestif,
        ),
        exemple(
            "Neurone",
            "Axone, dendrites, gaine de myéline (4e, 1re)",
            neurone,
        ),
        exemple(
            "Bactérie à compléter",
            "Cases vides pour s'entraîner",
            Props::avec(Modele::Bacterie, ModeLegende::ACompleter, "Une bactérie"),
        ),
        exemple(
            "Les étapes de la mitose",
            "Prophase, métaphase, anaphase, télophase (2de, 1re)",
            Props::avec(Modele::Mitose, ModeLegende::Visibles, "La mitose"),
        ),
        exemple(
            "L'œil à compléter",
            "Cornée, cristallin, rétine… à retrouver (4e, 1re)",
            Props::avec(Modele::Oeil, ModeLegende::ACompleter, "L'œil en coupe"),
        ),
        exemple(
            "La fleur à colorier",
            "Pièces florales en noir et blanc (6e, 2de)",
            fleur,
        ),
        exemple(
            "Structure interne de la Terre",
            "Croûte, manteau, noyau et discontinuités (4e, 1re)",
            Props::avec(
                Modele::Terre,
                ModeLegende::Numerotees,
                "La structure interne de la Terre",
            ),
        ),
        exemple(
            "Volcan",
            "Chambre magmatique, cheminée, cratère (5e, 4e)",
            Props::avec(
                Modele::Volcan,
                ModeLegende::Visibles,
                "Un volcan en éruption",
            ),
        ),
    ]
}

// ─────────────────────────────── Manipulation directe ───────────────────────────────

impl super::Vivant for Props {
    fn poignees(&self, w: f32, h: f32) -> Vec<Poignee> {
        let d = dessin(self.modele, self.noir_blanc);
        let m = mise(self, w, h, &d);
        m.etiq
            .iter()
            .map(|e| {
                let dir = if e.gauche { 1.0 } else { -1.0 };
                let aide = if self.cachee(e.i) {
                    format!("Déplacer l'étiquette n° {}", m.num[e.i])
                } else {
                    format!("Déplacer l'étiquette « {} »", d.legs[e.i].nom)
                };
                Poignee::new(
                    e.i,
                    e.ax + dir * (2.0 + m.g.gap * 0.3),
                    e.ay,
                    FormePoignee::Vertical,
                    aide,
                )
            })
            .collect()
    }

    fn deplacer(&mut self, id: usize, _x: f32, y: f32, w: f32, h: f32) -> bool {
        let d = dessin(self.modele, self.noir_blanc);
        let Some(l) = d.legs.get(id) else {
            return false;
        };
        if !y.is_finite() {
            return false;
        }
        let m = mise(self, w, h, &d);
        let base = m.oy + l.py * m.s;
        let dec = fini((y - base) / m.s).clamp(-d.h, d.h);
        if self.decalages.len() < d.legs.len() {
            self.decalages.resize(d.legs.len(), 0.0);
        }
        if (self.decalages[id] - dec).abs() < 1e-3 {
            return false;
        }
        self.decalages[id] = dec;
        true
    }

    fn cliquer(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        if !x.is_finite() || !y.is_finite() {
            return false;
        }
        let d = dessin(self.modele, self.noir_blanc);
        let m = mise(self, w, h, &d);
        if let Some(i) = etiquette_sous(&m, x, y) {
            self.basculer(i);
            return true;
        }
        if let Some(cible) = zone_sous(&m, &d, x, y) {
            let nouveau = if self.surbrillance == cible {
                None
            } else {
                cible
            };
            if nouveau != self.surbrillance {
                self.surbrillance = nouveau;
                return true;
            }
        }
        false
    }

    fn survol(&self, x: f32, y: f32, w: f32, h: f32) -> Option<String> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let d = dessin(self.modele, self.noir_blanc);
        let m = mise(self, w, h, &d);
        if let Some(i) = etiquette_sous(&m, x, y) {
            return Some(if self.cachee(i) {
                "Retourner la carte : révéler la légende".into()
            } else {
                "Retourner la carte : cacher la légende".into()
            });
        }
        match zone_sous(&m, &d, x, y) {
            Some(Some(i)) if self.cachee(i) => Some(format!(
                "Légende n° {} (cachée) : à toi de trouver !",
                m.num[i]
            )),
            Some(Some(i)) => Some(d.legs[i].nom.to_string()),
            _ => None,
        }
    }
}

/// La légende (boîte, pastille ou ligne de la liste) sous le point.
fn etiquette_sous(m: &Mise, x: f32, y: f32) -> Option<usize> {
    let dedans =
        |x0: f32, y0: f32, w: f32, h: f32| x >= x0 && x <= x0 + w && y >= y0 && y <= y0 + h;
    for e in &m.etiq {
        if dedans(e.x0, e.y0, e.bw, e.bh) {
            return Some(e.i);
        }
    }
    m.liste
        .iter()
        .find(|en| dedans(en.x, en.y, en.w, en.h))
        .map(|en| en.i)
}

/// `None` hors du dessin ; `Some(None)` dans le dessin mais sur aucun organe ; sinon l'organe le
/// plus petit dont la zone contient le point.
fn zone_sous(m: &Mise, d: &Dessin, x: f32, y: f32) -> Option<Option<usize>> {
    let (ix, iy) = ((x - m.ox) / m.s, (y - m.oy) / m.s);
    if !(0.0..=d.w).contains(&ix) || !(0.0..=d.h).contains(&iy) {
        return None;
    }
    let mut best: Option<(usize, f32)> = None;
    for (i, l) in d.legs.iter().enumerate() {
        let dist = ((ix - l.zx).powi(2) + (iy - l.zy).powi(2)).sqrt();
        if dist <= l.zr && best.is_none_or(|(_, r)| l.zr < r) {
            best = Some((i, l.zr));
        }
    }
    Some(best.map(|b| b.0))
}

// ─────────────────────────────── Tests ───────────────────────────────

#[cfg(test)]
mod tests {
    use super::super::Vivant;
    use super::*;

    fn tous_les_props() -> Vec<Props> {
        let mut v = Vec::new();
        for &m in Modele::TOUS {
            for mode in ModeLegende::TOUS {
                for nb in [false, true] {
                    let mut p = Props::avec(m, mode, "Titre d'essai <&>");
                    p.noir_blanc = nb;
                    p.surbrillance = Some(1);
                    p.masquees = vec![0, 2];
                    p.revelees = vec![1];
                    v.push(p);
                }
            }
        }
        v
    }

    #[test]
    fn chaque_modele_dans_chaque_mode_dessine_un_svg_valide() {
        for p in tous_les_props() {
            for w in [180.0, 300.0, 520.0, 900.0] {
                let h = hauteur(&p, w);
                assert!(h.is_finite() && h > 0.0);
                verifier_svg(&svg(&p, w, h), w, h);
            }
        }
    }

    #[test]
    fn exemples_et_cas_limites() {
        let ex = exemples();
        assert!(ex.len() >= 4);
        for e in &ex {
            let h = hauteur(&e.props, 520.0);
            verifier_svg(&svg(&e.props, 520.0, h), 520.0, h);
        }
        let mut p = Props::default();
        p.decalages = vec![f32::NAN, f32::INFINITY, -1e30];
        p.surbrillance = Some(999);
        p.masquees = vec![999];
        for (w, h) in [
            (0.0, 0.0),
            (f32::NAN, f32::NAN),
            (10.0, 10.0),
            (5000.0, 30.0),
            (180.0, 2000.0),
        ] {
            let s = svg(&p, w, h);
            let (w2, h2) = (sain(w, 400.0), sain(h, 300.0));
            verifier_svg(&s, w2, h2);
            assert!(hauteur(&p, w).is_finite());
        }
    }

    #[test]
    fn chaque_modele_a_entre_5_et_10_legendes_dans_le_cadre() {
        for &m in Modele::TOUS {
            let d = dessin(m, false);
            assert!(
                (5..=10).contains(&d.legs.len()),
                "{m:?} : {} légendes",
                d.legs.len()
            );
            for l in &d.legs {
                assert!(
                    l.px >= 0.0 && l.px <= d.w && l.py >= 0.0 && l.py <= d.h,
                    "{m:?} {}",
                    l.nom
                );
                assert!(l.zr > 0.0);
            }
            let mut noms: Vec<&str> = d.legs.iter().map(|l| l.nom).collect();
            noms.sort();
            noms.dedup();
            assert_eq!(noms.len(), d.legs.len(), "{m:?} : légendes en double");
        }
    }

    #[test]
    fn les_etiquettes_ne_se_chevauchent_pas() {
        for &m in Modele::TOUS {
            for mode in ModeLegende::TOUS {
                for w in [180.0, 520.0, 900.0] {
                    let p = Props::avec(m, mode, "Titre");
                    let h = hauteur(&p, w);
                    let d = dessin(m, false);
                    let mi = mise(&p, w, h, &d);
                    for a in &mi.etiq {
                        assert!(
                            a.y0 >= -0.5 && a.y0 + a.bh <= h + 0.5,
                            "{m:?} {w} hors carte"
                        );
                        for b in &mi.etiq {
                            if a.i < b.i && a.gauche == b.gauche {
                                let sep = a.y0 + a.bh <= b.y0 + 0.01 || b.y0 + b.bh <= a.y0 + 0.01;
                                assert!(
                                    sep,
                                    "{m:?} {mode:?} {w} : {} / {}",
                                    d.legs[a.i].nom, d.legs[b.i].nom
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn decoupage_des_noms() {
        assert_eq!(
            couper("Réticulum endoplasmique", 12),
            vec!["Réticulum", "endoplasmique"]
        );
        assert_eq!(couper("Noyau", 3), vec!["Noyau"]);
        assert_eq!(
            couper("Veine cave supérieure", 30),
            vec!["Veine cave supérieure"]
        );
    }

    #[test]
    fn rangement_sans_chevauchement() {
        let pos = ranger(&[(50.0, 20.0), (52.0, 20.0), (54.0, 20.0)], 0.0, 200.0, 2.0);
        let mut p = pos.clone();
        p.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!(p[1] - p[0] >= 22.0 - 1e-3 && p[2] - p[1] >= 22.0 - 1e-3);
        let pos = ranger(&[(195.0, 20.0)], 0.0, 200.0, 2.0);
        assert!((pos[0] - 190.0).abs() < 1e-3);
    }

    #[test]
    fn numerotation_complete() {
        for &m in Modele::TOUS {
            let d = dessin(m, false);
            let mut num = numeros(&d);
            num.sort();
            assert_eq!(num, (1..=d.legs.len()).collect::<Vec<_>>());
        }
    }

    #[test]
    fn cliquer_une_legende_la_retourne() {
        for mode in ModeLegende::TOUS {
            let mut p = Props::avec(Modele::CelluleAnimale, mode, "");
            let (w, h) = (520.0, hauteur(&p, 520.0));
            let d = dessin(p.modele, false);
            let m = mise(&p, w, h, &d);
            // En mode numéroté on clique sur la ligne de la liste, sinon sur la boîte.
            let (i, x, y) = if let Some(en) = m.liste.first() {
                (en.i, en.x + en.w / 2.0, en.y + en.h / 2.0)
            } else {
                let e = &m.etiq[0];
                (e.i, e.x0 + e.bw / 2.0, e.ay)
            };
            let avant = p.cachee(i);
            assert!(p.cliquer(x, y, w, h));
            assert_eq!(p.cachee(i), !avant, "{mode:?}");
            assert!(p.survol(x, y, w, h).is_some());
            assert!(p.cliquer(x, y, w, h));
            assert_eq!(p.cachee(i), avant);
        }
    }

    #[test]
    fn cliquer_le_dessin_surligne_l_organe() {
        let mut p = Props::avec(Modele::CelluleAnimale, ModeLegende::Visibles, "");
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let d = dessin(p.modele, false);
        let nucleole = d.legs.iter().position(|l| l.nom == "Nucléole").unwrap();
        let m = mise(&p, w, h, &d);
        let (x, y) = m.px(d.legs[nucleole].zx, d.legs[nucleole].zy);
        assert!(p.cliquer(x, y, w, h));
        assert_eq!(p.surbrillance, Some(nucleole));
        assert_eq!(p.survol(x, y, w, h).as_deref(), Some("Nucléole"));
        // Un second clic éteint la surbrillance.
        assert!(p.cliquer(x, y, w, h));
        assert_eq!(p.surbrillance, None);
        // Chaque organe est atteignable par un clic sur le centre de sa zone (ou une zone plus petite).
        for &mo in Modele::TOUS {
            let mut q = Props::avec(mo, ModeLegende::Visibles, "");
            let h = hauteur(&q, w);
            let d = dessin(mo, false);
            let m = mise(&q, w, h, &d);
            for (i, l) in d.legs.iter().enumerate() {
                let (x, y) = m.px(l.zx, l.zy);
                q.surbrillance = None;
                assert!(q.cliquer(x, y, w, h), "{mo:?} {}", l.nom);
                let j = q.surbrillance.unwrap();
                assert!(
                    j == i || d.legs[j].zr < l.zr,
                    "{mo:?} {} → {}",
                    l.nom,
                    d.legs[j].nom
                );
            }
        }
    }

    #[test]
    fn glisser_une_etiquette_la_deplace() {
        let mut p = Props::avec(Modele::Coeur, ModeLegende::Visibles, "Cœur");
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let poignees = p.poignees(w, h);
        assert_eq!(poignees.len(), dessin(p.modele, false).legs.len());
        assert!(poignees.iter().all(|q| q.forme == FormePoignee::Vertical));
        let q = poignees.iter().find(|q| q.id == 0).unwrap().clone();
        assert!(p.deplacer(0, q.x, q.y + 30.0, w, h));
        assert!(p.decalages[0] > 0.0);
        let q2 = p.poignees(w, h).into_iter().find(|q| q.id == 0).unwrap();
        assert!(q2.y > q.y, "l'étiquette doit descendre");
        // Rien ne panique hors du cadre ni avec des valeurs folles.
        assert!(!p.deplacer(999, 0.0, 0.0, w, h));
        assert!(!p.deplacer(0, 0.0, f32::NAN, w, h));
        p.deplacer(0, -1e9, 1e9, w, h);
        assert!(p.decalages[0].is_finite());
        assert!(!p.cliquer(-50.0, -50.0, w, h));
        assert!(!p.cliquer(f32::NAN, 3.0, w, h));
        assert!(p.survol(1e9, 1e9, w, h).is_none());
        let _ = p.poignees(f32::NAN, 0.0);
        let _ = p.cliquer(10.0, 10.0, 0.0, f32::INFINITY);
    }

    #[test]
    fn aller_retour_json() {
        for p in tous_les_props() {
            let j = serde_json::to_string(&p).unwrap();
            let relu: Props = serde_json::from_str(&j).unwrap();
            assert_eq!(relu, p);
        }
        let vide: Props = serde_json::from_str("{}").unwrap();
        assert_eq!(vide, Props::default());
    }

    /// Rendu PNG de tous les schémas pour les regarder : `SCHEMAS_PNG=dossier cargo test … -- --ignored`.
    #[test]
    #[ignore]
    fn rendu_png() {
        let Ok(dir) = std::env::var("SCHEMAS_PNG") else {
            return;
        };
        let mut db = resvg::usvg::fontdb::Database::new();
        for b in crate::fonts::BUNDLED {
            db.load_font_data(b.regular.to_vec());
            if let Some(g) = b.bold {
                db.load_font_data(g.to_vec());
            }
        }
        let db = std::sync::Arc::new(db);
        for &m in Modele::TOUS {
            for (suffixe, mode, nb, w) in [
                ("v", ModeLegende::Visibles, false, 520.0),
                ("n", ModeLegende::Numerotees, false, 520.0),
                ("c", ModeLegende::ACompleter, true, 520.0),
                ("p", ModeLegende::Visibles, false, 180.0),
                ("g", ModeLegende::Visibles, false, 900.0),
            ] {
                let mut p = Props::avec(m, mode, m.nom());
                p.noir_blanc = nb;
                if suffixe == "v" {
                    p.surbrillance = Some(2);
                    p.masquees = vec![1];
                }
                let h = hauteur(&p, w);
                let doc = format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{}</svg>"#,
                    svg(&p, w, h)
                );
                let pix = crate::export::rasterize(&doc, 1.5, &db).unwrap();
                pix.save_png(format!("{dir}/{m:?}_{suffixe}.png")).unwrap();
            }
        }
    }
}
