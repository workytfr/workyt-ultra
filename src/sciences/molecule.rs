//! Molécules : formule brute, développée, semi-développée, topologique, schéma de Lewis et
//! modèle moléculaire en boules (couleurs CPK).
//!
//! La molécule vient de la bibliothèque ou d'une saisie en SMILES simplifié (chaînes,
//! ramifications entre parenthèses, liaisons `=` et `#`, atomes C H O N S F Cl Br, cycles
//! numérotés, aromatiques en minuscules) lue par un petit analyseur maison : les atomes
//! d'hydrogène implicites sont complétés selon la valence. Les groupes caractéristiques, la
//! famille et la masse molaire sont trouvés tout seuls.
//!
//! Vivant : un clic sur un groupe caractéristique l'entoure et donne sa famille ; un clic
//! ailleurs sur la molécule passe à la représentation suivante ; le survol d'un atome donne
//! son nom et sa valence.

use super::*;
use crate::ui::widgets::{chip, section, toggle};
use std::cmp::Ordering;
use std::collections::{BTreeMap, VecDeque};
use std::f32::consts::PI;
use std::fmt::Write as _;

type P = (f32, f32);

// ─────────────────────────────── Paramètres ───────────────────────────────

/// Représentation d'une molécule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Repr {
    Brute,
    #[default]
    Developpee,
    SemiDeveloppee,
    Topologique,
    Lewis,
    Boules,
}

impl Repr {
    pub const TOUTES: [Repr; 6] = [
        Repr::Brute,
        Repr::Developpee,
        Repr::SemiDeveloppee,
        Repr::Topologique,
        Repr::Lewis,
        Repr::Boules,
    ];

    pub fn nom(self) -> &'static str {
        match self {
            Repr::Brute => "Formule brute",
            Repr::Developpee => "Formule développée",
            Repr::SemiDeveloppee => "Formule semi-développée",
            Repr::Topologique => "Formule topologique",
            Repr::Lewis => "Schéma de Lewis",
            Repr::Boules => "Modèle moléculaire",
        }
    }

    pub fn court(self) -> &'static str {
        match self {
            Repr::Brute => "Brute",
            Repr::Developpee => "Développée",
            Repr::SemiDeveloppee => "Semi-développée",
            Repr::Topologique => "Topologique",
            Repr::Lewis => "Lewis",
            Repr::Boules => "Boules",
        }
    }

    /// Ordre du clic : développée → semi-développée → topologique → Lewis → boules → …
    pub fn suivante(self) -> Repr {
        match self {
            Repr::Brute => Repr::Developpee,
            Repr::Developpee => Repr::SemiDeveloppee,
            Repr::SemiDeveloppee => Repr::Topologique,
            Repr::Topologique => Repr::Lewis,
            Repr::Lewis => Repr::Boules,
            Repr::Boules => Repr::Developpee,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    /// Clé de la bibliothèque (« ethanol »…) ou « perso » pour la saisie SMILES.
    pub molecule: String,
    /// Formule SMILES (celle de la bibliothèque, ou la saisie).
    pub smiles: String,
    /// Nom imposé (sinon : nom de la bibliothèque, ou reconnu).
    pub nom: String,
    pub repr: Repr,
    /// Deux représentations côte à côte.
    pub comparer: bool,
    pub repr2: Repr,
    /// Entourer tous les groupes caractéristiques.
    pub groupes: bool,
    /// Groupes révélés un à un par un clic.
    pub reveles: Vec<u8>,
    pub masse: bool,
    pub brute: bool,
    pub aide: bool,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            molecule: "ethanol".into(),
            smiles: "CCO".into(),
            nom: String::new(),
            repr: Repr::Developpee,
            comparer: false,
            repr2: Repr::Topologique,
            groupes: false,
            reveles: Vec::new(),
            masse: true,
            brute: true,
            aide: true,
        }
    }
}

/// Bibliothèque : (clé, nom, SMILES).
pub const BIBLIO: &[(&str, &str, &str)] = &[
    ("eau", "Eau", "O"),
    ("dihydrogene", "Dihydrogène", "[H][H]"),
    ("dioxygene", "Dioxygène", "O=O"),
    ("diazote", "Diazote", "N#N"),
    ("dichlore", "Dichlore", "ClCl"),
    ("dioxyde-de-carbone", "Dioxyde de carbone", "O=C=O"),
    ("ammoniac", "Ammoniac", "N"),
    ("chlorure-d-hydrogene", "Chlorure d'hydrogène", "Cl"),
    ("sulfure-d-hydrogene", "Sulfure d'hydrogène", "S"),
    ("methane", "Méthane", "C"),
    ("ethane", "Éthane", "CC"),
    ("propane", "Propane", "CCC"),
    ("butane", "Butane", "CCCC"),
    ("methylpropane", "Méthylpropane", "CC(C)C"),
    ("pentane", "Pentane", "CCCCC"),
    ("hexane", "Hexane", "CCCCCC"),
    ("cyclohexane", "Cyclohexane", "C1CCCCC1"),
    ("ethene", "Éthène", "C=C"),
    ("propene", "Propène", "C=CC"),
    ("ethyne", "Éthyne", "C#C"),
    ("benzene", "Benzène", "C1=CC=CC=C1"),
    ("toluene", "Toluène", "CC1=CC=CC=C1"),
    ("chloromethane", "Chlorométhane", "CCl"),
    ("methanol", "Méthanol", "CO"),
    ("ethanol", "Éthanol", "CCO"),
    ("propan-1-ol", "Propan-1-ol", "CCCO"),
    ("propan-2-ol", "Propan-2-ol", "CC(O)C"),
    ("butan-1-ol", "Butan-1-ol", "CCCCO"),
    ("butan-2-ol", "Butan-2-ol", "CCC(O)C"),
    ("methylpropan-2-ol", "2-méthylpropan-2-ol", "CC(C)(C)O"),
    ("phenol", "Phénol", "OC1=CC=CC=C1"),
    ("methanal", "Méthanal", "C=O"),
    ("ethanal", "Éthanal", "CC=O"),
    ("propanal", "Propanal", "CCC=O"),
    ("propanone", "Propanone", "CC(=O)C"),
    ("butanone", "Butanone", "CCC(=O)C"),
    ("acide-methanoique", "Acide méthanoïque", "OC=O"),
    ("acide-ethanoique", "Acide éthanoïque", "CC(=O)O"),
    ("acide-propanoique", "Acide propanoïque", "CCC(=O)O"),
    ("acide-lactique", "Acide lactique", "CC(O)C(=O)O"),
    ("acide-benzoique", "Acide benzoïque", "OC(=O)C1=CC=CC=C1"),
    ("methanamine", "Méthanamine", "CN"),
    ("ethanamine", "Éthanamine", "CCN"),
    ("ethanamide", "Éthanamide", "CC(=O)N"),
    ("uree", "Urée", "NC(=O)N"),
    ("glycine", "Glycine", "NCC(=O)O"),
    ("ethanoate-de-methyle", "Éthanoate de méthyle", "CC(=O)OC"),
    ("ethanoate-d-ethyle", "Éthanoate d'éthyle", "CC(=O)OCC"),
    ("methanoate-d-ethyle", "Méthanoate d'éthyle", "O=COCC"),
    (
        "glucose",
        "Glucose (forme linéaire)",
        "OCC(O)C(O)C(O)C(O)C=O",
    ),
];

fn biblio(cle: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    BIBLIO.iter().find(|e| e.0 == cle)
}

impl Props {
    pub fn de(cle: &str, repr: Repr) -> Props {
        let smiles = biblio(cle).map(|e| e.2).unwrap_or("CCO");
        Props {
            molecule: cle.into(),
            smiles: smiles.into(),
            repr,
            ..Props::default()
        }
    }
    /// La formule SMILES effectivement dessinée.
    fn source(&self) -> &str {
        if self.molecule != "perso" {
            if let Some(e) = biblio(&self.molecule) {
                return e.2;
            }
        }
        &self.smiles
    }
    /// Cache d'un coup plusieurs groupes (ligne de légende cliquée).
    fn cacher(&mut self, ks: &[usize], n: usize) {
        if self.groupes {
            self.groupes = false;
            self.reveles = (0..n.min(255))
                .filter(|x| !ks.contains(x))
                .map(|x| x as u8)
                .collect();
        } else {
            self.reveles.retain(|x| !ks.contains(&(*x as usize)));
        }
    }
    fn basculer(&mut self, k: usize, n: usize) {
        let k8 = k.min(255) as u8;
        if self.groupes {
            self.groupes = false;
            self.reveles = (0..n.min(255) as u8).filter(|&x| x != k8).collect();
        } else if let Some(i) = self.reveles.iter().position(|&x| x == k8) {
            self.reveles.remove(i);
        } else {
            self.reveles.push(k8);
        }
    }
}

// ─────────────────────────────── Éléments ───────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum El {
    C,
    H,
    O,
    N,
    S,
    F,
    Cl,
    Br,
}

impl El {
    const TOUS: [El; 8] = [El::C, El::H, El::O, El::N, El::S, El::F, El::Cl, El::Br];

    fn idx(self) -> usize {
        El::TOUS.iter().position(|&e| e == self).unwrap_or(0)
    }
    fn sym(self) -> &'static str {
        match self {
            El::C => "C",
            El::H => "H",
            El::O => "O",
            El::N => "N",
            El::S => "S",
            El::F => "F",
            El::Cl => "Cl",
            El::Br => "Br",
        }
    }
    fn nom(self) -> &'static str {
        match self {
            El::C => "carbone",
            El::H => "hydrogène",
            El::O => "oxygène",
            El::N => "azote",
            El::S => "soufre",
            El::F => "fluor",
            El::Cl => "chlore",
            El::Br => "brome",
        }
    }
    /// « de carbone », « d'oxygène »…
    fn de(self) -> String {
        let n = self.nom();
        if matches!(
            n.chars().next(),
            Some('a' | 'e' | 'é' | 'i' | 'o' | 'u' | 'h')
        ) {
            format!("d'{n}")
        } else {
            format!("de {n}")
        }
    }
    fn valences(self) -> &'static [u8] {
        match self {
            El::C => &[4],
            El::H | El::F | El::Cl | El::Br => &[1],
            El::O => &[2],
            El::N => &[3],
            El::S => &[2, 4, 6],
        }
    }
    /// Électrons de valence.
    fn electrons(self) -> u8 {
        match self {
            El::C => 4,
            El::H => 1,
            El::O | El::S => 6,
            El::N => 5,
            El::F | El::Cl | El::Br => 7,
        }
    }
    /// Masse molaire atomique (g/mol), valeurs du lycée.
    fn masse(self) -> f64 {
        match self {
            El::C => 12.0,
            El::H => 1.0,
            El::O => 16.0,
            El::N => 14.0,
            El::S => 32.1,
            El::F => 19.0,
            El::Cl => 35.5,
            El::Br => 79.9,
        }
    }
    /// Rayon d'une boule, en longueurs de liaison.
    fn rayon(self) -> f32 {
        match self {
            El::H => 0.24,
            El::C => 0.36,
            El::O => 0.33,
            El::N => 0.34,
            El::F => 0.30,
            El::S | El::Cl => 0.42,
            El::Br => 0.46,
        }
    }
    /// Couleurs CPK : (reflet, couleur, ombre).
    fn teintes(self) -> (&'static str, &'static str, &'static str) {
        match self {
            El::C => ("#8A8A8A", "#2E2E2E", "#0E0E0E"),
            El::H => ("#FFFFFF", "#F2F2F0", "#B9B6B0"),
            El::O => ("#FF9C8F", "#E0301E", "#8E1A0F"),
            El::N => ("#9DB8FF", "#2F5FD0", "#16307A"),
            El::S => ("#FFF1A0", "#E3C21A", "#8F760A"),
            El::F => ("#D6F7B0", "#8FD655", "#4D8A22"),
            El::Cl => ("#A6E59C", "#33A532", "#17611A"),
            El::Br => ("#D9876B", "#8B2E16", "#4A160A"),
        }
    }
}

// ─────────────────────────────── Molécule et analyseur ───────────────────────────────

#[derive(Clone, Debug)]
struct At {
    el: El,
    /// Atomes d'hydrogène implicites.
    h: u8,
    arom: bool,
    /// Nombre de H imposé entre crochets.
    fixe: Option<u8>,
}

#[derive(Clone, Debug)]
struct Li {
    a: usize,
    b: usize,
    /// Ordre : 1, 2 ou 3 (0 = aromatique, avant la kékulisation).
    o: u8,
}

#[derive(Clone, Debug, Default)]
struct Mol {
    at: Vec<At>,
    li: Vec<Li>,
    cycles: Vec<Vec<usize>>,
}

const MAX_ATOMES: usize = 40;

impl Mol {
    fn adjacence(&self) -> Vec<Vec<(usize, u8)>> {
        let mut a = vec![Vec::new(); self.at.len()];
        for l in &self.li {
            if l.a < a.len() && l.b < a.len() {
                a[l.a].push((l.b, l.o));
                a[l.b].push((l.a, l.o));
            }
        }
        a
    }
    fn degre(&self, i: usize) -> usize {
        self.li.iter().filter(|l| l.a == i || l.b == i).count()
    }
    fn somme(&self, i: usize) -> u8 {
        self.li
            .iter()
            .filter(|l| l.a == i || l.b == i)
            .map(|l| l.o.max(1))
            .fold(0u8, |s, o| s.saturating_add(o))
    }
    fn lies(&self, a: usize, b: usize) -> bool {
        self.li
            .iter()
            .any(|l| (l.a == a && l.b == b) || (l.a == b && l.b == a))
    }
    /// Valence effective de l'atome (liaisons + H).
    fn valence(&self, i: usize) -> u8 {
        self.somme(i).saturating_add(self.at[i].h)
    }
    fn doublets(&self, i: usize) -> u8 {
        self.at[i].el.electrons().saturating_sub(self.valence(i)) / 2
    }
    fn comptes(&self) -> [u32; 8] {
        let mut c = [0u32; 8];
        for a in &self.at {
            c[a.el.idx()] += 1;
            c[El::H.idx()] += a.h as u32;
        }
        c
    }
    /// Formule brute : C et H d'abord (notation de Hill), sinon l'ordre usuel (NH3, H2O, HCl).
    fn brute(&self) -> Vec<(&'static str, u32)> {
        let c = self.comptes();
        let ordre: &[El] = if c[El::C.idx()] > 0 {
            &[El::C, El::H, El::Br, El::Cl, El::F, El::N, El::O, El::S]
        } else {
            &[El::N, El::H, El::S, El::Br, El::Cl, El::O, El::F, El::C]
        };
        ordre
            .iter()
            .filter(|e| c[e.idx()] > 0)
            .map(|e| (e.sym(), c[e.idx()]))
            .collect()
    }
    fn brute_texte(&self) -> String {
        self.brute()
            .iter()
            .map(|(s, n)| {
                if *n > 1 {
                    format!("{s}{n}")
                } else {
                    s.to_string()
                }
            })
            .collect()
    }
    fn masse(&self) -> f64 {
        let c = self.comptes();
        El::TOUS.iter().map(|e| e.masse() * c[e.idx()] as f64).sum()
    }
    /// Empreinte (indépendante de l'ordre d'écriture) pour reconnaître une molécule connue.
    fn signature(&self) -> String {
        let adj = self.adjacence();
        let mut v: Vec<String> = (0..self.at.len())
            .map(|i| {
                let mut ns: Vec<String> = adj[i]
                    .iter()
                    .map(|&(j, o)| format!("{}{}h{}", self.at[j].el.sym(), o, self.at[j].h))
                    .collect();
                ns.sort();
                format!("{}{}[{}]", self.at[i].el.sym(), self.at[i].h, ns.join(","))
            })
            .collect();
        v.sort();
        v.join(";")
    }
}

fn lire_element(c: &[char], i: usize) -> Result<(El, bool, usize), String> {
    let suiv = c.get(i + 1).copied();
    Ok(match c[i] {
        'C' if suiv == Some('l') => (El::Cl, false, 2),
        'C' => (El::C, false, 1),
        'B' if suiv == Some('r') => (El::Br, false, 2),
        'N' => (El::N, false, 1),
        'O' => (El::O, false, 1),
        'F' => (El::F, false, 1),
        'S' => (El::S, false, 1),
        'H' => (El::H, false, 1),
        'c' => (El::C, true, 1),
        'n' => (El::N, true, 1),
        'o' => (El::O, true, 1),
        's' => (El::S, true, 1),
        x => {
            return Err(format!(
                "Élément « {x} » non pris en charge (C, H, O, N, S, F, Cl, Br)"
            ))
        }
    })
}

fn ajouter(
    m: &mut Mol,
    prev: &mut Option<usize>,
    lien: &mut Option<u8>,
    at: At,
) -> Result<(), String> {
    if m.at.len() >= 80 || m.at.iter().filter(|a| a.el != El::H).count() >= MAX_ATOMES {
        return Err(format!(
            "Molécule trop grande : {MAX_ATOMES} atomes au plus (sans compter H)."
        ));
    }
    let arom = at.arom;
    m.at.push(at);
    let n = m.at.len() - 1;
    if let Some(a) = *prev {
        let o = lien
            .take()
            .unwrap_or(if arom && m.at[a].arom { 0 } else { 1 });
        m.li.push(Li { a, b: n, o });
    }
    *prev = Some(n);
    Ok(())
}

/// Lit une formule SMILES simplifiée. Les erreurs sont des phrases prêtes à afficher.
fn analyser(src: &str) -> Result<Mol, String> {
    let c: Vec<char> = src.trim().chars().collect();
    if c.is_empty() {
        return Err("Formule vide : saisir par exemple CCO (éthanol).".into());
    }
    let mut m = Mol::default();
    let mut prev: Option<usize> = None;
    let mut pile: Vec<usize> = Vec::new();
    let mut lien: Option<u8> = None;
    let mut ouverts: Vec<(u32, usize, Option<u8>)> = Vec::new();
    let mut fermetures: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        let pos = i + 1;
        match ch {
            ' ' | '\t' => {}
            '(' => {
                let Some(a) = prev else {
                    return Err(format!("« ( » sans atome devant (position {pos})."));
                };
                if lien.is_some() {
                    return Err(format!(
                        "Liaison écrite avant « ( » (position {pos}) : l'écrire juste après."
                    ));
                }
                pile.push(a);
            }
            ')' => {
                if lien.is_some() {
                    return Err(format!("Liaison sans atome avant « ) » (position {pos})."));
                }
                match pile.pop() {
                    Some(a) => prev = Some(a),
                    None => {
                        return Err(format!("« ) » sans « ( » correspondante (position {pos})."))
                    }
                }
            }
            '-' | '=' | '#' => {
                if prev.is_none() {
                    return Err(format!(
                        "Liaison « {ch} » sans atome devant (position {pos})."
                    ));
                }
                if lien.is_some() {
                    return Err(format!("Deux liaisons de suite (position {pos})."));
                }
                lien = Some(match ch {
                    '-' => 1,
                    '=' => 2,
                    _ => 3,
                });
            }
            '1'..='9' => {
                let Some(a) = prev else {
                    return Err(format!(
                        "Chiffre de cycle sans atome devant (position {pos})."
                    ));
                };
                let n = ch as u32 - '0' as u32;
                if let Some(k) = ouverts.iter().position(|o| o.0 == n) {
                    let (_, b, l0) = ouverts.remove(k);
                    if a == b || m.lies(a, b) {
                        return Err(format!("Cycle {n} impossible : ces deux atomes sont déjà liés (position {pos})."));
                    }
                    let o = match (lien, l0) {
                        (Some(x), Some(y)) if x != y => {
                            return Err(format!("Cycle {n} : liaisons différentes aux deux bouts."))
                        }
                        (Some(x), _) | (None, Some(x)) => x,
                        (None, None) => {
                            if m.at[a].arom && m.at[b].arom {
                                0
                            } else {
                                1
                            }
                        }
                    };
                    fermetures.push(m.li.len());
                    m.li.push(Li { a: b, b: a, o });
                } else {
                    ouverts.push((n, a, lien));
                }
                lien = None;
            }
            '0' | '%' => {
                return Err(format!(
                    "Numéros de cycle de 1 à 9 seulement (position {pos})."
                ))
            }
            '[' => {
                let fin = c[i..]
                    .iter()
                    .position(|&x| x == ']')
                    .map(|k| i + k)
                    .ok_or_else(|| format!("« [ » non refermé (position {pos})."))?;
                let dedans: Vec<char> = c[i + 1..fin].to_vec();
                let texte: String = dedans.iter().collect();
                if dedans.is_empty() {
                    return Err(format!("Crochets vides (position {pos})."));
                }
                let (el, arom, lu) =
                    lire_element(&dedans, 0).map_err(|e| format!("{e} (position {pos})."))?;
                let mut k = lu;
                let mut hs = 0u8;
                if el != El::H && k < dedans.len() && dedans[k] == 'H' {
                    k += 1;
                    hs = 1;
                    if k < dedans.len() && dedans[k].is_ascii_digit() {
                        hs = dedans[k] as u8 - b'0';
                        k += 1;
                    }
                }
                if k < dedans.len() {
                    return Err(format!(
                        "« [{texte}] » : les charges et les isotopes ne sont pas pris en charge."
                    ));
                }
                ajouter(
                    &mut m,
                    &mut prev,
                    &mut lien,
                    At {
                        el,
                        h: 0,
                        arom,
                        fixe: Some(hs),
                    },
                )?;
                i = fin;
            }
            _ if ch.is_ascii_alphabetic() => {
                let (el, arom, lu) =
                    lire_element(&c, i).map_err(|e| format!("{e} (position {pos})."))?;
                ajouter(
                    &mut m,
                    &mut prev,
                    &mut lien,
                    At {
                        el,
                        h: 0,
                        arom,
                        fixe: None,
                    },
                )?;
                i += lu - 1;
            }
            _ => return Err(format!("Caractère « {ch} » non reconnu (position {pos}).")),
        }
        i += 1;
    }
    if lien.is_some() {
        return Err("La formule se termine par une liaison.".into());
    }
    if !pile.is_empty() {
        return Err("Parenthèse « ( » non refermée.".into());
    }
    if let Some(o) = ouverts.first() {
        return Err(format!("Cycle {} non refermé.", o.0));
    }
    if m.at.is_empty() {
        return Err("Aucun atome dans la formule.".into());
    }
    kekule(&mut m)?;
    for i in 0..m.at.len() {
        let s = m.somme(i);
        let el = m.at[i].el;
        let max = *el.valences().last().unwrap_or(&4);
        match m.at[i].fixe {
            Some(h) => {
                if s.saturating_add(h) > max {
                    return Err(format!(
                        "Trop de liaisons sur l'atome n° {} ({}).",
                        i + 1,
                        el.sym()
                    ));
                }
                m.at[i].h = h;
            }
            None => match el.valences().iter().find(|&&v| v >= s) {
                Some(&v) => m.at[i].h = v - s,
                None => {
                    return Err(format!(
                        "Trop de liaisons sur l'atome n° {} ({}) : {} au lieu de {} au plus.",
                        i + 1,
                        el.sym(),
                        s,
                        max
                    ))
                }
            },
        }
    }
    // Cycles : chemin le plus court entre les deux bouts de chaque fermeture.
    let adj = m.adjacence();
    for &k in &fermetures {
        let (a, b) = (m.li[k].a, m.li[k].b);
        let mut prec = vec![usize::MAX; m.at.len()];
        let mut vu = vec![false; m.at.len()];
        let mut file = VecDeque::from([a]);
        vu[a] = true;
        while let Some(u) = file.pop_front() {
            if u == b {
                break;
            }
            for &(v, _) in &adj[u] {
                if (u == a && v == b) || (u == b && v == a) || vu[v] {
                    continue;
                }
                vu[v] = true;
                prec[v] = u;
                file.push_back(v);
            }
        }
        if vu[b] {
            let mut cyc = vec![b];
            let mut u = b;
            while u != a && prec[u] != usize::MAX && cyc.len() <= m.at.len() {
                u = prec[u];
                cyc.push(u);
            }
            if cyc.len() >= 3 {
                m.cycles.push(cyc);
            }
        }
    }
    Ok(m)
}

/// Kékulisation : les liaisons aromatiques deviennent simples ou doubles en alternance.
fn kekule(m: &mut Mol) -> Result<(), String> {
    let liens: Vec<usize> = (0..m.li.len()).filter(|&k| m.li[k].o == 0).collect();
    if liens.is_empty() {
        return Ok(());
    }
    let n = m.at.len();
    let besoin: Vec<bool> = (0..n)
        .map(|i| {
            let a = &m.at[i];
            if !a.arom || m.li.iter().any(|l| (l.a == i || l.b == i) && l.o == 2) {
                return false;
            }
            match a.el {
                El::C => true,
                El::N => m.degre(i) == 2 && a.fixe.unwrap_or(0) == 0,
                _ => false,
            }
        })
        .collect();
    fn chercher(
        m: &Mol,
        liens: &[usize],
        besoin: &[bool],
        pris: &mut [bool],
        choisis: &mut Vec<usize>,
        essais: &mut usize,
    ) -> bool {
        *essais += 1;
        if *essais > 20_000 {
            return false;
        }
        let Some(u) = (0..besoin.len()).find(|&i| besoin[i] && !pris[i]) else {
            return true;
        };
        for &k in liens {
            let l = &m.li[k];
            let v = if l.a == u {
                l.b
            } else if l.b == u {
                l.a
            } else {
                continue;
            };
            if besoin[v] && !pris[v] {
                pris[u] = true;
                pris[v] = true;
                choisis.push(k);
                if chercher(m, liens, besoin, pris, choisis, essais) {
                    return true;
                }
                choisis.pop();
                pris[u] = false;
                pris[v] = false;
            }
        }
        false
    }
    let mut pris = vec![false; n];
    let mut choisis = Vec::new();
    let mut essais = 0;
    if !chercher(m, &liens, &besoin, &mut pris, &mut choisis, &mut essais) {
        return Err("Cycle aromatique impossible à écrire en liaisons alternées : écrire les « = » explicitement.".into());
    }
    for k in liens {
        m.li[k].o = if choisis.contains(&k) { 2 } else { 1 };
    }
    Ok(())
}

// ─────────────────────────────── Groupes caractéristiques ───────────────────────────────

#[derive(Clone, Debug)]
struct Groupe {
    nom: &'static str,
    famille: String,
    atomes: Vec<usize>,
    /// Atomes dont les H font partie du groupe.
    avec_h: Vec<usize>,
    couleur: &'static str,
}

const TURQUOISE: &str = "#0F9B8E";

fn detecter(m: &Mol) -> Vec<Groupe> {
    let adj = m.adjacence();
    let n = m.at.len();
    let el = |i: usize| m.at[i].el;
    let a_h = |i: usize| m.at[i].h > 0 || adj[i].iter().any(|&(j, _)| el(j) == El::H);
    let mut pris = vec![false; n];
    let mut g = Vec::new();
    let carbonyle = |c: usize| adj[c].iter().any(|&(j, o)| o == 2 && el(j) == El::O);
    for c in 0..n {
        if el(c) != El::C {
            continue;
        }
        let o2: Vec<usize> = adj[c]
            .iter()
            .filter(|&&(j, o)| o == 2 && el(j) == El::O)
            .map(|x| x.0)
            .collect();
        if o2.len() != 1 {
            continue;
        }
        let o1 = o2[0];
        let so: Vec<usize> = adj[c]
            .iter()
            .filter(|&&(j, o)| o == 1 && el(j) == El::O && !pris[j])
            .map(|x| x.0)
            .collect();
        let sn: Vec<usize> = adj[c]
            .iter()
            .filter(|&&(j, o)| o == 1 && el(j) == El::N && !pris[j])
            .map(|x| x.0)
            .collect();
        let autres = adj[c].iter().all(|&(j, o)| {
            j == o1
                || so.contains(&j)
                || sn.contains(&j)
                || (o == 1 && matches!(el(j), El::C | El::H))
        });
        if !autres || so.len() > 1 {
            continue;
        }
        if let Some(&os) = so.first() {
            if a_h(os) && sn.is_empty() {
                g.push(Groupe {
                    nom: "carboxyle",
                    famille: "acide carboxylique".into(),
                    atomes: vec![c, o1, os],
                    avec_h: vec![os],
                    couleur: VIOLET,
                });
            } else if adj[os].iter().any(|&(j, _)| j != c && el(j) == El::C) && sn.is_empty() {
                g.push(Groupe {
                    nom: "ester",
                    famille: "ester".into(),
                    atomes: vec![c, o1, os],
                    avec_h: vec![],
                    couleur: VERT,
                });
            } else {
                continue;
            }
            pris[c] = true;
            pris[o1] = true;
            pris[os] = true;
        } else if !sn.is_empty() {
            let mut atomes = vec![c, o1];
            atomes.extend(&sn);
            for &x in &atomes {
                pris[x] = true;
            }
            g.push(Groupe {
                nom: "amide",
                famille: "amide".into(),
                atomes,
                avec_h: sn.clone(),
                couleur: TURQUOISE,
            });
        } else {
            let nc = adj[c].iter().filter(|&&(j, _)| el(j) == El::C).count();
            let (fam, avec_h) = if a_h(c) {
                ("aldéhyde", vec![c])
            } else if nc >= 2 {
                ("cétone", vec![])
            } else {
                continue;
            };
            pris[c] = true;
            pris[o1] = true;
            g.push(Groupe {
                nom: "carbonyle",
                famille: fam.into(),
                atomes: vec![c, o1],
                avec_h,
                couleur: ORANGE,
            });
        }
    }
    for o in 0..n {
        if el(o) != El::O || pris[o] || !a_h(o) || adj[o].iter().any(|x| x.1 != 1) {
            continue;
        }
        let cs: Vec<usize> = adj[o]
            .iter()
            .filter(|&&(j, _)| el(j) == El::C)
            .map(|x| x.0)
            .collect();
        if cs.len() != 1 || carbonyle(cs[0]) {
            continue;
        }
        let c = cs[0];
        let en_cycle = m.cycles.iter().any(|cy| cy.contains(&c));
        let double_c = adj[c].iter().any(|&(j, x)| x == 2 && el(j) == El::C);
        let famille = if en_cycle && double_c {
            "phénol".to_string()
        } else {
            let nc = adj[c].iter().filter(|&&(j, _)| el(j) == El::C).count();
            match nc {
                0 | 1 => "alcool primaire",
                2 => "alcool secondaire",
                _ => "alcool tertiaire",
            }
            .to_string()
        };
        pris[o] = true;
        g.push(Groupe {
            nom: "hydroxyle",
            famille,
            atomes: vec![o],
            avec_h: vec![o],
            couleur: ROUGE,
        });
    }
    for a in 0..n {
        if el(a) != El::N || pris[a] || adj[a].iter().any(|x| x.1 != 1) {
            continue;
        }
        let cs: Vec<usize> = adj[a]
            .iter()
            .filter(|&&(j, _)| el(j) == El::C)
            .map(|x| x.0)
            .collect();
        if cs.is_empty() || cs.iter().any(|&c| carbonyle(c)) {
            continue;
        }
        let famille = match cs.len() {
            1 => "amine primaire",
            2 => "amine secondaire",
            _ => "amine tertiaire",
        };
        pris[a] = true;
        g.push(Groupe {
            nom: "amine",
            famille: famille.into(),
            atomes: vec![a],
            avec_h: vec![a],
            couleur: CIEL,
        });
    }
    g
}

/// Famille d'un hydrocarbure (seulement C et H).
fn famille_hc(m: &Mol) -> Option<&'static str> {
    if m.at.iter().any(|a| !matches!(a.el, El::C | El::H)) || !m.at.iter().any(|a| a.el == El::C) {
        return None;
    }
    let doubles = |cy: &Vec<usize>| {
        m.li.iter()
            .filter(|l| l.o == 2 && cy.contains(&l.a) && cy.contains(&l.b))
            .count()
    };
    if m.cycles.iter().any(|cy| cy.len() == 6 && doubles(cy) == 3) {
        return Some("hydrocarbure aromatique");
    }
    if m.li.iter().any(|l| l.o == 3) {
        Some("alcyne")
    } else if m.li.iter().any(|l| l.o == 2) {
        Some("alcène")
    } else if !m.cycles.is_empty() {
        Some("cycloalcane")
    } else {
        Some("alcane")
    }
}

// ─────────────────────────────── Géométrie ───────────────────────────────

fn dir(a: f32) -> P {
    let r = a.to_radians();
    (r.cos(), r.sin())
}
fn plus(p: P, d: P, k: f32) -> P {
    (p.0 + d.0 * k, p.1 + d.1 * k)
}
fn dist(a: P, b: P) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}
fn angle(a: P, b: P) -> f32 {
    (b.1 - a.1).atan2(b.0 - a.0).to_degrees().rem_euclid(360.0)
}
fn ecart_angle(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

/// Répartit `n` directions dans les plus grands espaces laissés libres par `utilises`.
fn directions_libres(utilises: &[f32], n: usize, defaut: &[f32]) -> Vec<f32> {
    if n == 0 {
        return Vec::new();
    }
    if utilises.is_empty() {
        if n <= defaut.len() {
            return defaut[..n].to_vec();
        }
        return (0..n).map(|k| 360.0 * k as f32 / n as f32).collect();
    }
    let mut a: Vec<f32> = utilises
        .iter()
        .map(|x| fini(*x).rem_euclid(360.0))
        .collect();
    a.sort_by(|x, y| x.partial_cmp(y).unwrap_or(Ordering::Equal));
    let m = a.len();
    let mut ecarts: Vec<(f32, f32, usize)> = (0..m)
        .map(|k| {
            let f = if k + 1 < m { a[k + 1] } else { a[0] + 360.0 };
            (a[k], f - a[k], 0)
        })
        .collect();
    for _ in 0..n {
        let mut best = 0;
        let mut v = f32::MIN;
        for (k, e) in ecarts.iter().enumerate() {
            let s = e.1 / (e.2 as f32 + 2.0);
            if s > v + 1e-4 {
                v = s;
                best = k;
            }
        }
        ecarts[best].2 += 1;
    }
    let mut out = Vec::new();
    for (d, t, c) in ecarts {
        for j in 0..c {
            out.push(d + t * (j + 1) as f32 / (c + 1) as f32);
        }
    }
    out
}

/// Disposition des atomes (repère mathématique, y vers le haut). En grille : angles droits
/// des manuels, liaisons de longueur 2 (place pour les H à 1). Sinon : zigzag à 120°,
/// liaisons de longueur 1, cycles en polygones réguliers.
struct Placeur<'a> {
    m: &'a Mol,
    adj: Vec<Vec<(usize, u8)>>,
    pos: Vec<Option<P>>,
    grille: bool,
    l: f32,
}

impl Placeur<'_> {
    fn libre(&self, c: P) -> bool {
        let seuil = if self.grille { 1.6 } else { 0.62 };
        self.pos.iter().flatten().all(|q| dist(*q, c) >= seuil)
    }
    fn choisir(&self, depuis: P, pref: f32) -> (P, f32) {
        let essais: &[f32] = if self.grille {
            &[0.0, 90.0, -90.0, 180.0]
        } else {
            &[
                0.0, 30.0, -30.0, 60.0, -60.0, 90.0, -90.0, 120.0, -120.0, 150.0, -150.0, 180.0,
            ]
        };
        let longueurs: &[f32] = if self.grille {
            &[1.0, 2.0]
        } else {
            &[1.0, 1.6]
        };
        for &k in longueurs {
            for &d in essais {
                let a = pref + d;
                let c = plus(depuis, dir(a), self.l * k);
                if self.libre(c) {
                    return (c, a);
                }
            }
        }
        (plus(depuis, dir(pref), self.l), pref)
    }
    fn profondeur(&self, j: usize, exclu: usize) -> usize {
        let n = self.m.at.len();
        let mut d = vec![usize::MAX; n];
        d[exclu] = 0;
        d[j] = 1;
        let mut file = VecDeque::from([j]);
        let mut max = 1;
        while let Some(u) = file.pop_front() {
            for &(v, _) in &self.adj[u] {
                if d[v] == usize::MAX {
                    d[v] = d[u] + 1;
                    max = max.max(d[v]);
                    file.push_back(v);
                }
            }
        }
        max
    }
    fn sp(&self, i: usize) -> bool {
        let t = self.adj[i].iter().filter(|x| x.1 == 3).count();
        let d = self.adj[i].iter().filter(|x| x.1 == 2).count();
        t > 0 || d >= 2
    }
    fn cycle_libre(&self, j: usize) -> Option<Vec<usize>> {
        if self.grille {
            return None;
        }
        for c in &self.m.cycles {
            if let Some(k) = c.iter().position(|&x| x == j) {
                if c.iter().all(|&x| x == j || self.pos[x].is_none()) {
                    let mut r = c[k..].to_vec();
                    r.extend_from_slice(&c[..k]);
                    return Some(r);
                }
            }
        }
        None
    }
    fn placer_cycle(&mut self, cyc: &[usize], centre: P, a0: f32) {
        let n = cyc.len().max(3) as f32;
        let r = self.l / (2.0 * (PI / n).sin());
        for (k, &x) in cyc.iter().enumerate() {
            self.pos[x] = Some(plus(centre, dir(a0 - 360.0 * k as f32 / n), r));
        }
        for &x in cyc {
            let rad = angle(centre, self.pos[x].unwrap_or(centre));
            self.etendre(x, rad, 1.0, true);
        }
    }
    /// Place l'enfant `j` dans la direction `a` depuis `p`, puis poursuit.
    fn poser(&mut self, p: P, j: usize, pref: f32, signe: f32) {
        let (c, a) = self.choisir(p, pref);
        self.pos[j] = Some(c);
        if let Some(cyc) = self.cycle_libre(j) {
            let n = cyc.len().max(3) as f32;
            let r = self.l / (2.0 * (PI / n).sin());
            self.placer_cycle(&cyc, plus(c, dir(a), r), a + 180.0);
        } else {
            self.etendre(j, a, signe, false);
        }
    }
    fn etendre(&mut self, i: usize, theta: f32, signe: f32, radial: bool) {
        let Some(p) = self.pos[i] else { return };
        let mut enfants: Vec<(usize, u8)> = self.adj[i]
            .iter()
            .copied()
            .filter(|&(j, _)| self.pos[j].is_none())
            .collect();
        enfants.dedup_by_key(|x| x.0);
        if enfants.is_empty() {
            return;
        }
        // La chaîne principale d'abord : la plus longue, puis liaison simple, puis carbone.
        let mut cles: Vec<(usize, usize, bool, bool)> = enfants
            .iter()
            .map(|&(j, o)| (j, self.profondeur(j, i), o == 1, self.m.at[j].el == El::C))
            .collect();
        cles.sort_by(|a, b| (b.1, b.2, b.3).cmp(&(a.1, a.2, a.3)).then(a.0.cmp(&b.0)));
        let k = cles.len();
        let angles: Vec<f32> = if self.grille {
            match k {
                1 => vec![theta],
                2 => vec![theta, theta + signe * 90.0],
                _ => vec![theta, theta + 90.0, theta - 90.0],
            }
        } else if radial {
            match k {
                1 => vec![theta],
                2 => vec![theta + 35.0, theta - 35.0],
                _ => vec![theta, theta + 70.0, theta - 70.0],
            }
        } else {
            match k {
                1 if self.sp(i) => vec![theta],
                1 => vec![theta + signe * 60.0],
                2 => vec![theta + signe * 60.0, theta - signe * 60.0],
                _ => vec![theta, theta + 90.0, theta - 90.0],
            }
        };
        for (n, c) in cles.iter().enumerate() {
            let j = c.0;
            if self.pos[j].is_some() {
                continue;
            }
            let pref = angles[n.min(angles.len() - 1)];
            let s2 = if n == 0 { -signe } else { signe };
            self.poser(p, j, pref, s2);
        }
    }
}

fn bfs(adj: &[Vec<(usize, u8)>], s: usize) -> Vec<usize> {
    let mut d = vec![usize::MAX; adj.len()];
    if s >= adj.len() {
        return d;
    }
    d[s] = 0;
    let mut file = VecDeque::from([s]);
    while let Some(u) = file.pop_front() {
        for &(v, _) in &adj[u] {
            if d[v] == usize::MAX {
                d[v] = d[u] + 1;
                file.push_back(v);
            }
        }
    }
    d
}

fn disposer(m: &Mol, grille: bool) -> Vec<P> {
    let n = m.at.len();
    if n == 0 {
        return Vec::new();
    }
    let adj = m.adjacence();
    let grille = grille && m.cycles.is_empty();
    let mut pl = Placeur {
        m,
        adj,
        pos: vec![None; n],
        grille,
        l: if grille { 2.0 } else { 1.0 },
    };
    if !grille && !m.cycles.is_empty() {
        let cyc = m.cycles[0].clone();
        pl.placer_cycle(&cyc, (0.0, 0.0), 90.0);
    } else {
        // Une extrémité de la plus longue chaîne, à gauche.
        let simple_bout = |i: usize| pl.adj[i].len() <= 1 && pl.adj[i].iter().all(|x| x.1 == 1);
        let loin = |d: &[usize]| {
            (0..n)
                .filter(|&i| d[i] != usize::MAX)
                .max_by(|&a, &b| {
                    (
                        d[a],
                        simple_bout(a),
                        m.at[a].el == El::C,
                        std::cmp::Reverse(a),
                    )
                        .cmp(&(
                            d[b],
                            simple_bout(b),
                            m.at[b].el == El::C,
                            std::cmp::Reverse(b),
                        ))
                })
                .unwrap_or(0)
        };
        let a = loin(&bfs(&pl.adj, 0));
        let b = loin(&bfs(&pl.adj, a));
        let cle = |i: usize| (m.at[i].el == El::C, simple_bout(i), std::cmp::Reverse(i));
        let racine = if cle(b) > cle(a) { b } else { a };
        pl.pos[racine] = Some((0.0, 0.0));
        let enfants: Vec<usize> = pl.adj[racine].iter().map(|x| x.0).collect();
        if enfants.len() == 1 {
            let j = enfants[0];
            let a0 = if grille || pl.sp(racine) || pl.sp(j) {
                0.0
            } else {
                30.0
            };
            pl.pos[j] = Some(plus((0.0, 0.0), dir(a0), pl.l));
            pl.etendre(j, a0, if grille { 1.0 } else { -1.0 }, false);
        } else if !enfants.is_empty() {
            let k = enfants.len();
            for (t, &j) in enfants.iter().enumerate() {
                if pl.pos[j].is_some() {
                    continue;
                }
                let a = if grille {
                    [0.0, 180.0, 90.0, 270.0][t.min(3)]
                } else {
                    30.0 + 360.0 * t as f32 / k as f32
                };
                pl.poser((0.0, 0.0), j, a, 1.0);
            }
        }
    }
    let mut res = Vec::with_capacity(n);
    let mut reste = 0.0;
    for p in pl.pos.iter() {
        match p {
            Some(q) => res.push((fini(q.0), fini(q.1))),
            None => {
                res.push((reste, -3.0 * pl.l));
                reste += pl.l;
            }
        }
    }
    res
}

/// Positions des H d'un atome (repère du dessin), en évitant liaisons et voisins.
fn positions_h(
    adj: &[Vec<(usize, u8)>],
    pos: &[P],
    i: usize,
    n: usize,
    dh: f32,
    grille: bool,
    occ: &mut Vec<P>,
) -> Vec<P> {
    let p = pos[i];
    let mut utilises: Vec<f32> = adj[i].iter().map(|&(j, _)| angle(p, pos[j])).collect();
    let prefs = directions_libres(&utilises, n, &[180.0, 0.0, 90.0, 270.0]);
    let mut out = Vec::new();
    for mut a in prefs {
        if grille {
            let s = (a / 90.0).round() * 90.0;
            if !utilises.iter().any(|u| ecart_angle(*u, s) < 1.0) {
                a = s;
            }
        }
        let mut choix = None;
        for d in [0.0, 45.0, -45.0, 90.0, -90.0, 135.0, -135.0, 180.0] {
            let b = a + d;
            if utilises.iter().any(|u| ecart_angle(*u, b) < 25.0) {
                continue;
            }
            let c = plus(p, dir(b), dh);
            if occ.iter().all(|q| dist(*q, c) > dh * 0.72) {
                choix = Some((b, c));
                break;
            }
        }
        let (b, c) = choix.unwrap_or((a, plus(p, dir(a), dh)));
        utilises.push(b);
        occ.push(c);
        out.push(c);
    }
    out
}

// ─────────────────────────────── Dessins (unités : taille de police) ───────────────────────────────

fn largeur_car(c: char) -> f32 {
    match c {
        'C' => 0.74,
        'H' => 0.78,
        'O' => 0.82,
        'N' => 0.78,
        'S' => 0.62,
        'F' => 0.58,
        'B' => 0.68,
        'M' | 'W' | 'm' | 'w' => 0.88,
        'l' | 'i' | 'j' | 'I' | '\'' | '.' | ',' | ':' | '·' => 0.27,
        'r' | 't' | 'f' => 0.40,
        ' ' => 0.28,
        '0'..='9' => 0.66,
        _ if c.is_uppercase() => 0.70,
        _ => 0.56,
    }
}
fn largeur_txt(s: &str) -> f32 {
    s.chars().map(largeur_car).sum()
}

const DEMI_H: f32 = 0.42;

#[derive(Clone, Debug)]
struct Lab {
    p: P,
    /// "" pour un sommet non écrit (topologique).
    sym: &'static str,
    h: u8,
    gauche: bool,
}

impl Lab {
    fn largeurs(&self) -> (f32, f32) {
        if self.sym.is_empty() {
            return (0.0, 0.0);
        }
        let ws = largeur_txt(self.sym) / 2.0;
        let wh = if self.h == 0 {
            0.0
        } else {
            largeur_txt("H")
                + if self.h > 1 {
                    0.68 * largeur_txt(&self.h.to_string())
                } else {
                    0.0
                }
        };
        if self.gauche {
            (ws + wh, ws)
        } else {
            (ws, ws + wh)
        }
    }
    fn boite(&self) -> [f32; 4] {
        if self.sym.is_empty() {
            return [self.p.0, self.p.1, self.p.0, self.p.1];
        }
        let (g, d) = self.largeurs();
        [
            self.p.0 - g,
            self.p.1 - DEMI_H,
            self.p.0 + d,
            self.p.1 + DEMI_H + if self.h > 1 { 0.12 } else { 0.0 },
        ]
    }
}

#[derive(Clone, Debug, Default)]
struct Dessin {
    traits: Vec<(P, P, f32)>,
    labs: Vec<Lab>,
    boules: Vec<(P, f32, El)>,
    batons: Vec<(P, P, f32)>,
    doublets: Vec<(P, P)>,
    /// Zones de survol : centre, rayon, atome, est un H.
    cibles: Vec<(P, f32, usize, bool)>,
    boite: Vec<[f32; 4]>,
    boite_h: Vec<[f32; 4]>,
}

fn union(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

impl Dessin {
    fn cadre(&self) -> [f32; 4] {
        let mut b: Option<[f32; 4]> = None;
        let mut ajoute = |r: [f32; 4]| b = Some(b.map_or(r, |x| union(x, r)));
        for (a, c, _) in self.traits.iter().chain(self.batons.iter()) {
            ajoute([a.0.min(c.0), a.1.min(c.1), a.0.max(c.0), a.1.max(c.1)]);
        }
        for l in &self.labs {
            ajoute(l.boite());
        }
        for (c, r, _) in &self.boules {
            ajoute([c.0 - r, c.1 - r, c.0 + r, c.1 + r]);
        }
        for (a, c) in &self.doublets {
            ajoute([a.0.min(c.0), a.1.min(c.1), a.0.max(c.0), a.1.max(c.1)]);
        }
        let b = b.unwrap_or([0.0, 0.0, 1.0, 1.0]);
        let r = [fini(b[0]), fini(b[1]), fini(b[2]), fini(b[3])];
        [
            r[0] - 0.3,
            r[1] - 0.3,
            r[2].max(r[0] + 0.4) + 0.3,
            r[3].max(r[1] + 0.4) + 0.3,
        ]
    }
}

/// Distance du centre au bord de la boîte dans la direction `d` (unitaire), plus `pad`.
fn sortie(c: P, d: P, b: [f32; 4], pad: f32) -> f32 {
    if b[2] - b[0] < 1e-4 {
        return 0.0;
    }
    let tx = if d.0 > 1e-6 {
        (b[2] - c.0) / d.0
    } else if d.0 < -1e-6 {
        (b[0] - c.0) / d.0
    } else {
        f32::INFINITY
    };
    let ty = if d.1 > 1e-6 {
        (b[3] - c.1) / d.1
    } else if d.1 < -1e-6 {
        (b[1] - c.1) / d.1
    } else {
        f32::INFINITY
    };
    let t = tx.min(ty);
    if t.is_finite() {
        t.max(0.0) + pad
    } else {
        pad
    }
}

fn rogner(a: P, ba: [f32; 4], b: P, bb: [f32; 4], pad: f32) -> (P, P) {
    let l = dist(a, b).max(1e-4);
    let d = ((b.0 - a.0) / l, (b.1 - a.1) / l);
    let ta = sortie(a, d, ba, pad).min(l * 0.45);
    let tb = sortie(b, (-d.0, -d.1), bb, pad).min(l * 0.45);
    (plus(a, d, ta), plus(b, d, -tb))
}

fn liaison(
    traits: &mut Vec<(P, P, f32)>,
    a: P,
    b: P,
    o: u8,
    ecart: f32,
    ep: f32,
    interieur: Option<P>,
) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = (dx * dx + dy * dy).sqrt().max(1e-4);
    let (nx, ny) = (-dy / l, dx / l);
    let dec = |e: f32, r: f32| -> (P, P, f32) {
        (
            (a.0 + nx * e + dx * r, a.1 + ny * e + dy * r),
            (b.0 + nx * e - dx * r, b.1 + ny * e - dy * r),
            ep,
        )
    };
    match o {
        2 => {
            if let Some(c) = interieur {
                let mx = (a.0 + b.0) / 2.0;
                let my = (a.1 + b.1) / 2.0;
                let cote = if (c.0 - mx) * nx + (c.1 - my) * ny >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                traits.push((a, b, ep));
                traits.push(dec(cote * ecart * 2.0, 0.14));
            } else {
                traits.push(dec(ecart, 0.0));
                traits.push(dec(-ecart, 0.0));
            }
        }
        3 => {
            traits.push(dec(0.0, 0.0));
            traits.push(dec(ecart * 1.6, 0.0));
            traits.push(dec(-ecart * 1.6, 0.0));
        }
        _ => traits.push((a, b, ep)),
    }
}

fn centre_cycle(m: &Mol, pos: &[P], a: usize, b: usize) -> Option<P> {
    let cy = m
        .cycles
        .iter()
        .find(|cy| cy.contains(&a) && cy.contains(&b))?;
    let n = cy.len() as f32;
    let (sx, sy) = cy
        .iter()
        .fold((0.0, 0.0), |s, &i| (s.0 + pos[i].0, s.1 + pos[i].1));
    Some((sx / n, sy / n))
}

fn mettre_a_l_echelle(lay: &[P], k: f32) -> Vec<P> {
    lay.iter().map(|p| (p.0 * k, -p.1 * k)).collect()
}

/// Développée (et Lewis) : tous les atomes et toutes les liaisons.
fn dessin_developpee(m: &Mol, lewis: bool) -> Dessin {
    let n = m.at.len();
    let grille = m.cycles.is_empty();
    let k = if grille { 1.75 } else { 2.9 };
    let dh = 1.75;
    let adj = m.adjacence();
    let pos = mettre_a_l_echelle(&disposer(m, grille), k);
    let mut d = Dessin::default();
    let mut occ = pos.clone();
    let hs: Vec<Vec<P>> = (0..n)
        .map(|i| positions_h(&adj, &pos, i, m.at[i].h as usize, dh, grille, &mut occ))
        .collect();
    let labs: Vec<Lab> = (0..n)
        .map(|i| Lab {
            p: pos[i],
            sym: m.at[i].el.sym(),
            h: 0,
            gauche: false,
        })
        .collect();
    for l in &m.li {
        let (a, b) = rogner(
            pos[l.a],
            labs[l.a].boite(),
            pos[l.b],
            labs[l.b].boite(),
            0.16,
        );
        liaison(&mut d.traits, a, b, l.o, 0.13, 0.075, None);
    }
    for i in 0..n {
        let bx = labs[i].boite();
        let mut bh = bx;
        for &q in &hs[i] {
            let lh = Lab {
                p: q,
                sym: "H",
                h: 0,
                gauche: false,
            };
            let (a, b) = rogner(pos[i], bx, q, lh.boite(), 0.16);
            d.traits.push((a, b, 0.075));
            bh = union(bh, lh.boite());
            d.cibles.push((q, 0.55, i, true));
            d.labs.push(lh);
        }
        d.cibles.push((pos[i], 0.62, i, false));
        d.boite.push(bx);
        d.boite_h.push(bh);
        if lewis {
            let nd = m.doublets(i) as usize;
            if nd > 0 {
                let mut utilises: Vec<f32> =
                    adj[i].iter().map(|&(j, _)| angle(pos[i], pos[j])).collect();
                utilises.extend(hs[i].iter().map(|&q| angle(pos[i], q)));
                for phi in directions_libres(&utilises, nd, &[270.0, 90.0, 180.0, 0.0]) {
                    let u = dir(phi);
                    let r = sortie(pos[i], u, bx, 0.4);
                    let c = plus(pos[i], u, r);
                    let perp = (-u.1, u.0);
                    let seg = (plus(c, perp, -0.34), plus(c, perp, 0.34));
                    d.boite[i] = union(
                        d.boite[i],
                        [
                            seg.0 .0.min(seg.1 .0),
                            seg.0 .1.min(seg.1 .1),
                            seg.0 .0.max(seg.1 .0),
                            seg.0 .1.max(seg.1 .1),
                        ],
                    );
                    d.boite_h[i] = union(d.boite_h[i], d.boite[i]);
                    d.doublets.push(seg);
                }
            }
        }
    }
    d.labs.extend(labs);
    d
}

/// Une étiquette « OH », « CH3 », écrite « HO » quand la liaison part vers la droite.
fn gauche_ou_pas(m: &Mol, adj: &[Vec<(usize, u8)>], pos: &[P], i: usize) -> bool {
    let a = &m.at[i];
    if a.h == 0 || a.el == El::C {
        return false;
    }
    if adj[i].is_empty() {
        return matches!(a.el, El::O | El::S | El::F | El::Cl | El::Br);
    }
    adj[i].iter().all(|&(j, _)| pos[j].0 > pos[i].0 + 0.1)
}

/// Semi-développée : CH3–CH2–OH, seules les liaisons entre atomes lourds sont écrites.
fn dessin_semi(m: &Mol) -> Dessin {
    let n = m.at.len();
    let adj = m.adjacence();
    let grille = m.cycles.is_empty();
    let lay = disposer(m, grille);
    let gauche: Vec<bool> = (0..n).map(|i| gauche_ou_pas(m, &adj, &lay, i)).collect();
    let mut labs: Vec<Lab> = (0..n)
        .map(|i| Lab {
            p: (0.0, 0.0),
            sym: m.at[i].el.sym(),
            h: m.at[i].h,
            gauche: gauche[i],
        })
        .collect();
    let pos: Vec<P> = if grille {
        let col = |i: usize| (lay[i].0 / 2.0).round() as i32;
        let mut ext: BTreeMap<i32, (f32, f32)> = BTreeMap::new();
        for (i, l) in labs.iter().enumerate() {
            let (g, d) = l.largeurs();
            let e = ext.entry(col(i)).or_insert((0.0, 0.0));
            e.0 = e.0.max(g);
            e.1 = e.1.max(d);
        }
        let mut xs: BTreeMap<i32, f32> = BTreeMap::new();
        let mut prec: Option<(i32, f32, f32)> = None;
        for (&c, &(g, d)) in &ext {
            let x = match prec {
                None => 0.0,
                Some((pc, px, pd)) => px + pd + g + 1.25 * (c - pc).max(1) as f32,
            };
            xs.insert(c, x);
            prec = Some((c, x, d));
        }
        (0..n)
            .map(|i| (*xs.get(&col(i)).unwrap_or(&0.0), -lay[i].1 * 1.05))
            .collect()
    } else {
        mettre_a_l_echelle(&lay, 3.3)
    };
    for (i, l) in labs.iter_mut().enumerate() {
        l.p = pos[i];
    }
    let mut d = Dessin::default();
    for l in &m.li {
        let (a, b) = rogner(
            pos[l.a],
            labs[l.a].boite(),
            pos[l.b],
            labs[l.b].boite(),
            0.2,
        );
        liaison(&mut d.traits, a, b, l.o, 0.12, 0.075, None);
    }
    for (i, l) in labs.iter().enumerate() {
        let b = l.boite();
        d.boite.push(b);
        d.boite_h.push(b);
        d.cibles.push((pos[i], 0.7, i, false));
    }
    d.labs = labs;
    d
}

/// Topologique : squelette carboné en zigzag, hétéroatomes et leurs H écrits.
fn dessin_topo(m: &Mol) -> Dessin {
    let n = m.at.len();
    let adj = m.adjacence();
    let pos = mettre_a_l_echelle(&disposer(m, false), 2.4);
    let labs: Vec<Lab> = (0..n)
        .map(|i| {
            let a = &m.at[i];
            if a.el == El::C && !adj[i].is_empty() {
                Lab {
                    p: pos[i],
                    sym: "",
                    h: 0,
                    gauche: false,
                }
            } else {
                Lab {
                    p: pos[i],
                    sym: a.el.sym(),
                    h: a.h,
                    gauche: gauche_ou_pas(m, &adj, &pos, i),
                }
            }
        })
        .collect();
    let mut d = Dessin::default();
    for l in &m.li {
        let (a, b) = rogner(
            pos[l.a],
            labs[l.a].boite(),
            pos[l.b],
            labs[l.b].boite(),
            0.14,
        );
        liaison(
            &mut d.traits,
            a,
            b,
            l.o,
            0.15,
            0.085,
            centre_cycle(m, &pos, l.a, l.b),
        );
    }
    for (i, l) in labs.iter().enumerate() {
        let b = l.boite();
        let b = if l.sym.is_empty() {
            [b[0] - 0.25, b[1] - 0.25, b[2] + 0.25, b[3] + 0.25]
        } else {
            b
        };
        d.boite.push(b);
        d.boite_h.push(b);
        d.cibles
            .push((pos[i], if l.sym.is_empty() { 0.55 } else { 0.7 }, i, false));
    }
    d.labs = labs;
    d
}

/// H du modèle moléculaire : géométrie plus proche de la réalité (eau coudée, ammoniac
/// pyramidal, méthane tétraédrique en projection), les doublets non liants comptant.
fn positions_h_boules(
    m: &Mol,
    adj: &[Vec<(usize, u8)>],
    pos: &[P],
    i: usize,
    dh: f32,
    occ: &mut Vec<P>,
) -> Vec<P> {
    let n = m.at[i].h as usize;
    let nd = m.doublets(i) as usize;
    let p = pos[i];
    let angles: Vec<(f32, f32)> = if adj[i].is_empty() {
        match (n, nd) {
            (2, d) if d > 0 => vec![(142.25, 1.0), (37.75, 1.0)],
            (3, _) => vec![(155.0, 1.0), (25.0, 1.0), (95.0, 0.72)],
            (4, _) => vec![(270.0, 1.0), (30.0, 1.0), (150.0, 1.0), (95.0, 0.7)],
            _ => return positions_h(adj, pos, i, n, dh, false, occ),
        }
    } else if nd > 0 && n > 0 && m.at[i].el != El::C {
        let utilises: Vec<f32> = adj[i].iter().map(|&(j, _)| angle(p, pos[j])).collect();
        let mut dirs = directions_libres(&utilises, n + 1, &[]);
        let milieu = dirs.len() / 2;
        if dirs.len() > n {
            dirs.remove(milieu);
        }
        dirs.into_iter().map(|a| (a, 1.0)).collect()
    } else {
        return positions_h(adj, pos, i, n, dh, false, occ);
    };
    let mut out = Vec::new();
    for (a, k) in angles {
        let c = plus(p, dir(a), dh * k);
        occ.push(c);
        out.push(c);
    }
    out
}

/// Modèle moléculaire éclaté : boules CPK et bâtonnets.
fn dessin_boules(m: &Mol) -> Dessin {
    let n = m.at.len();
    let adj = m.adjacence();
    let l = 2.6;
    let pos = mettre_a_l_echelle(&disposer(m, false), l);
    let mut occ = pos.clone();
    let mut d = Dessin::default();
    for li in &m.li {
        liaison(
            &mut d.batons,
            pos[li.a],
            pos[li.b],
            li.o,
            0.1 * l,
            if li.o == 1 { 0.14 * l } else { 0.08 * l },
            None,
        );
    }
    let mut boules_h = Vec::new();
    for i in 0..n {
        let r = m.at[i].el.rayon() * l;
        let mut b = [pos[i].0 - r, pos[i].1 - r, pos[i].0 + r, pos[i].1 + r];
        let bx = b;
        for q in positions_h_boules(m, &adj, &pos, i, 0.74 * l, &mut occ) {
            let rh = El::H.rayon() * l;
            d.batons.push((pos[i], q, 0.14 * l));
            boules_h.push((q, rh, El::H));
            b = union(b, [q.0 - rh, q.1 - rh, q.0 + rh, q.1 + rh]);
            d.cibles.push((q, rh, i, true));
        }
        d.boules.push((pos[i], r, m.at[i].el));
        d.cibles.push((pos[i], r, i, false));
        d.boite.push(bx);
        d.boite_h.push(b);
    }
    d.boules.extend(boules_h);
    d
}

fn dessin(m: &Mol, r: Repr) -> Option<Dessin> {
    match r {
        Repr::Brute => None,
        Repr::Developpee => Some(dessin_developpee(m, false)),
        Repr::Lewis => Some(dessin_developpee(m, true)),
        Repr::SemiDeveloppee => Some(dessin_semi(m)),
        Repr::Topologique => Some(dessin_topo(m)),
        Repr::Boules => Some(dessin_boules(m)),
    }
}

/// Taille de police maximale par représentation (avant le facteur d'échelle de la carte).
fn f_max(r: Repr) -> f32 {
    match r {
        Repr::Developpee | Repr::Lewis => 17.0,
        Repr::SemiDeveloppee => 16.0,
        Repr::Topologique => 20.0,
        Repr::Boules => 15.0,
        Repr::Brute => 40.0,
    }
}

// ─────────────────────────────── Scène (géométrie partagée) ───────────────────────────────

struct Vue {
    repr: Repr,
    rect: [f32; 4],
    dessin: Option<Dessin>,
    f: f32,
    o: P,
    second: bool,
}

impl Vue {
    fn px(&self, p: P) -> P {
        (fini(self.o.0 + p.0 * self.f), fini(self.o.1 + p.1 * self.f))
    }
    /// Zone d'un groupe en pixels.
    fn zone(&self, g: &Groupe, s: f32) -> Option<[f32; 4]> {
        let d = self.dessin.as_ref()?;
        let mut b: Option<[f32; 4]> = None;
        for &a in &g.atomes {
            let r = if g.avec_h.contains(&a) {
                d.boite_h.get(a)
            } else {
                d.boite.get(a)
            };
            if let Some(&r) = r {
                b = Some(b.map_or(r, |x| union(x, r)));
            }
        }
        let b = b?;
        let pad = (0.32 * self.f).max(3.0 * s);
        let a = self.px((b[0], b[1]));
        let c = self.px((b[2], b[3]));
        Some([a.0 - pad, a.1 - pad, c.0 + pad, c.1 + pad])
    }
}

enum Ligne {
    Groupe(Vec<usize>),
    Famille(String),
    Aide(String),
    Erreur(String),
}

struct Scene {
    s: f32,
    w: f32,
    h: f32,
    pad: f32,
    mol: Result<Mol, String>,
    nom: String,
    groupes: Vec<Groupe>,
    visibles: Vec<bool>,
    titre_y: f32,
    sous_y: f32,
    pastille: [f32; 4],
    vues: Vec<Vue>,
    lignes: Vec<(f32, Ligne)>,
    fs_pied: f32,
}

fn dans(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]
}

fn couper(t: &str, largeur: f32, fs: f32) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut cur = String::new();
    for mot in t.split_whitespace() {
        let essai = if cur.is_empty() {
            mot.to_string()
        } else {
            format!("{cur} {mot}")
        };
        if largeur_txt(&essai) * fs * 0.9 > largeur && !cur.is_empty() {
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

fn nom_de(p: &Props, mol: &Result<Mol, String>) -> String {
    if !p.nom.trim().is_empty() {
        return p.nom.trim().to_string();
    }
    let Ok(m) = mol else {
        return "Formule à corriger".into();
    };
    if p.molecule != "perso" {
        if let Some(e) = biblio(&p.molecule) {
            return e.1.into();
        }
    }
    let sig = m.signature();
    for e in BIBLIO {
        if let Ok(b) = analyser(e.2) {
            if b.signature() == sig {
                return e.1.into();
            }
        }
    }
    "Molécule".into()
}

fn scene(p: &Props, w: f32, h: Option<f32>) -> Scene {
    let w = sain(w, 520.0);
    let s = (w / 520.0).clamp(0.62, 1.35);
    let pad = 16.0 * s;
    let mol = analyser(p.source());
    let nom = nom_de(p, &mol);
    let groupes = mol.as_ref().map(detecter).unwrap_or_default();
    let visibles: Vec<bool> = (0..groupes.len())
        .map(|k| p.groupes || p.reveles.contains(&(k.min(255) as u8)))
        .collect();

    // En-tête.
    let titre_y = pad + 15.0 * s;
    let sous_y = titre_y + 19.0 * s;
    let fs_p = 11.0 * s;
    let pw = largeur_txt(p.repr.nom()) * fs_p * 1.08 + 36.0 * s;
    let ph = 22.0 * s;
    let tw = largeur_txt(&nom) * 17.0 * s * 0.95;
    let (pastille, mut entete) = if mol.is_err() {
        ([0.0; 4], sous_y + 12.0 * s)
    } else if pad + tw + 14.0 * s + pw <= w - pad {
        (
            [w - pad - pw, pad - 1.0 * s, w - pad, pad - 1.0 * s + ph],
            sous_y + 12.0 * s,
        )
    } else {
        let y = sous_y + 9.0 * s;
        ([pad, y, pad + pw, y + ph], y + ph + 10.0 * s)
    };
    if !p.brute && !p.masse && mol.is_ok() && pastille[1] < titre_y {
        entete -= 10.0 * s;
    }

    // Pied.
    let mut textes: Vec<(Ligne, String)> = Vec::new();
    match &mol {
        Err(e) => {
            for l in couper(e, w - 2.0 * pad, 12.0 * s) {
                textes.push((Ligne::Erreur(l.clone()), l));
            }
            let a = "Exemples : CCO (éthanol), CC(=O)O (acide éthanoïque), C1=CC=CC=C1 (benzène)."
                .to_string();
            for l in couper(&a, w - 2.0 * pad, 11.0 * s) {
                textes.push((Ligne::Aide(l.clone()), l));
            }
        }
        Ok(m) => {
            let mut vus: Vec<(&str, &str, Vec<usize>)> = Vec::new();
            for (k, g) in groupes.iter().enumerate() {
                if visibles[k] {
                    match vus.iter_mut().find(|v| v.0 == g.nom && v.1 == g.famille) {
                        Some(v) => v.2.push(k),
                        None => vus.push((g.nom, g.famille.as_str(), vec![k])),
                    }
                }
            }
            for (nom, fam, ks) in vus {
                let t = format!("Groupe {nom} (×{}) — famille : {fam}", ks.len());
                textes.push((Ligne::Groupe(ks), t));
            }
            if p.groupes {
                if let Some(f) = famille_hc(m) {
                    let t = format!("Famille : {f}");
                    textes.push((Ligne::Famille(t.clone()), t));
                } else if groupes.is_empty() {
                    let t = "Aucun groupe caractéristique au programme".to_string();
                    textes.push((Ligne::Famille(t.clone()), t));
                }
            }
            if p.aide {
                let t = if groupes.is_empty() {
                    "Clic : représentation suivante · survol : nom et valence de l'atome"
                        .to_string()
                } else {
                    "Clic sur un groupe : l'entourer · ailleurs : représentation suivante"
                        .to_string()
                };
                textes.push((Ligne::Aide(t.clone()), t));
            }
        }
    }
    let plus_long = textes
        .iter()
        .map(|t| largeur_txt(&t.1) + 1.6)
        .fold(1.0f32, f32::max);
    let fs_pied = (11.5 * s)
        .min((w - 2.0 * pad) / (plus_long * 0.92))
        .max(6.0);
    let pas = (fs_pied * 1.5).max(12.0 * s);
    let pied_h = if textes.is_empty() {
        0.0
    } else {
        textes.len() as f32 * pas + 4.0 * s
    };

    // Vues.
    let mut reprs = vec![(p.repr, false)];
    if p.comparer {
        reprs.push((p.repr2, true));
    }
    let cote = reprs.len() == 2 && w >= 400.0;
    let gap = 10.0 * s;
    let bw = w - 2.0 * pad;
    let vw = if cote { (bw - gap) / 2.0 } else { bw };
    let marge = 12.0 * s;
    let cap = if p.comparer { 18.0 * s } else { 0.0 };
    let haut = 12.0 * s + cap;
    let mut dessins: Vec<(Repr, bool, Option<Dessin>)> = Vec::new();
    if let Ok(m) = &mol {
        for &(r, sec) in &reprs {
            dessins.push((r, sec, dessin(m, r)));
        }
    }
    let naturelle = |r: Repr, d: &Option<Dessin>| -> f32 {
        match d {
            Some(d) => {
                let b = d.cadre();
                let (cw, ch) = ((b[2] - b[0]).max(0.5), (b[3] - b[1]).max(0.5));
                let f = ((vw - 2.0 * marge) / cw).min(f_max(r) * s).max(1.0);
                ch * f + 2.0 * marge + haut
            }
            None => 84.0 * s + haut,
        }
    };
    let pied_bas = pad * 0.75;
    let corps = match h {
        None => {
            if dessins.is_empty() {
                0.0
            } else {
                let hs: Vec<f32> = dessins.iter().map(|(r, _, d)| naturelle(*r, d)).collect();
                let t = if cote {
                    hs.iter().fold(0.0f32, |a, b| a.max(*b))
                } else {
                    hs.iter().sum::<f32>() + gap * (hs.len() as f32 - 1.0)
                };
                t.clamp(90.0 * s, w * 1.6)
            }
        }
        Some(hh) => {
            (hh - entete - pied_h - pied_bas).max(if dessins.is_empty() { 0.0 } else { 40.0 })
        }
    };
    let total = entete + corps + pied_h + pied_bas;
    let mut vues = Vec::new();
    let nv = dessins.len().max(1) as f32;
    for (k, (r, sec, d)) in dessins.into_iter().enumerate() {
        let rect = if cote {
            let x = pad + k as f32 * (vw + gap);
            [x, entete, x + vw, entete + corps]
        } else {
            let vh = (corps - gap * (nv - 1.0)) / nv;
            let y = entete + k as f32 * (vh + gap);
            [pad, y, pad + bw, y + vh.max(1.0)]
        };
        let (f, o) = match &d {
            Some(dd) => {
                let b = dd.cadre();
                let (cw, ch) = ((b[2] - b[0]).max(0.5), (b[3] - b[1]).max(0.5));
                let rw = rect[2] - rect[0] - 2.0 * marge;
                let rh = rect[3] - rect[1] - 2.0 * marge - haut;
                let f = (rw / cw).min(rh / ch).min(f_max(r) * s).max(0.5);
                let cx = (rect[0] + rect[2]) / 2.0;
                let cy = rect[1] + haut + marge + rh.max(0.0) / 2.0;
                (f, (cx - (b[0] + cw / 2.0) * f, cy - (b[1] + ch / 2.0) * f))
            }
            None => (1.0, (0.0, 0.0)),
        };
        vues.push(Vue {
            repr: r,
            rect,
            dessin: d,
            f: sain(f, 1.0),
            o: (fini(o.0), fini(o.1)),
            second: sec,
        });
    }
    let hh = h.unwrap_or(total);
    let y0 = (entete + corps + 4.0 * s).min(hh);
    let lignes = textes
        .into_iter()
        .enumerate()
        .map(|(k, (l, _))| (y0 + pas * (k as f32 + 0.75), l))
        .collect();
    Scene {
        s,
        w,
        h: hh.max(total.min(hh)),
        pad,
        mol,
        nom,
        groupes,
        visibles,
        titre_y,
        sous_y,
        pastille,
        vues,
        lignes,
        fs_pied,
    }
}

// ─────────────────────────────── Rendu SVG ───────────────────────────────

/// Contenu d'un `<text>` avec indices : renvoie aussi si la ligne de base est restée basse.
fn tspans(parts: &[(&str, u32)], fs: f32) -> (String, bool) {
    let d = fs * 0.28;
    let fsub = fs * 0.68;
    let mut o = String::new();
    let mut bas = false;
    for (sym, n) in parts {
        if bas {
            let _ = write!(o, r#"<tspan dy="{:.2}">{}</tspan>"#, -d, esc(sym));
            bas = false;
        } else {
            o.push_str(&esc(sym));
        }
        if *n > 1 {
            let _ = write!(o, r#"<tspan dy="{d:.2}" font-size="{fsub:.2}">{n}</tspan>"#);
            bas = true;
        }
    }
    (o, bas)
}

fn svg_lab(o: &mut String, l: &Lab, v: &Vue, couleur: &str) {
    if l.sym.is_empty() {
        return;
    }
    let fs = v.f;
    let (x, y) = v.px(l.p);
    let ws = largeur_txt(l.sym) * fs / 2.0;
    let base = y + fs * 0.36;
    let mut parts: Vec<(&str, u32)> = Vec::new();
    if l.gauche && l.h > 0 {
        parts.push(("H", l.h as u32));
    }
    parts.push((l.sym, 1));
    if !l.gauche && l.h > 0 {
        parts.push(("H", l.h as u32));
    }
    let (c, _) = tspans(&parts, fs);
    let (ax, anc) = if l.gauche {
        (x + ws, "end")
    } else {
        (x - ws, "start")
    };
    let _ = write!(
        o,
        r#"<text x="{ax:.2}" y="{base:.2}" font-family="{POLICE}" font-size="{fs:.2}" fill="{couleur}" text-anchor="{anc}">{c}</text>"#
    );
}

fn svg_vue(o: &mut String, sc: &Scene, v: &Vue, p: &Props) {
    let s = sc.s;
    let r = v.rect;
    let _ = write!(
        o,
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="#FAF8F5" stroke="#EFEBE5" stroke-width="1"/>"##,
        r[0],
        r[1],
        (r[2] - r[0]).max(1.0),
        (r[3] - r[1]).max(1.0),
        10.0 * s
    );
    if p.comparer {
        o.push_str(&texte(
            r[0] + 10.0 * s,
            r[1] + 15.0 * s,
            10.0 * s,
            ENCRE2,
            "start",
            true,
            &v.repr.court().to_uppercase(),
        ));
    }
    let Ok(m) = &sc.mol else { return };
    let Some(d) = &v.dessin else {
        // Formule brute en grand.
        let parts = m.brute();
        let larg: f32 = parts
            .iter()
            .map(|(sy, n)| {
                largeur_txt(sy)
                    + if *n > 1 {
                        0.68 * largeur_txt(&n.to_string())
                    } else {
                        0.0
                    }
            })
            .sum();
        let cap = if p.comparer { 18.0 * s } else { 0.0 };
        let hh = r[3] - r[1] - cap;
        let fs = (hh * 0.42)
            .min((r[2] - r[0]) * 0.8 / larg.max(0.5))
            .min(44.0 * s)
            .max(8.0);
        let (c, _) = tspans(&parts, fs);
        let _ = write!(
            o,
            r#"<text x="{:.2}" y="{:.2}" font-family="{POLICE}" font-size="{fs:.2}" font-weight="bold" fill="{ENCRE}" text-anchor="middle">{c}</text>"#,
            (r[0] + r[2]) / 2.0,
            r[1] + cap + hh / 2.0 + fs * 0.32
        );
        return;
    };
    // Zones des groupes (fond).
    let mut etiquettes = String::new();
    let cadre = d.cadre();
    let milieu = v.px((0.0, (cadre[1] + cadre[3]) / 2.0)).1;
    for (k, g) in sc.groupes.iter().enumerate() {
        if !sc.visibles[k] {
            continue;
        }
        let Some(z) = v.zone(g, s) else { continue };
        let _ = write!(
            o,
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{c}" fill-opacity="0.10" stroke="{c}" stroke-width="{:.2}"/>"#,
            z[0],
            z[1],
            (z[2] - z[0]).max(1.0),
            (z[3] - z[1]).max(1.0),
            (6.0 * s).min((z[3] - z[1]) / 2.0),
            1.6 * s.max(0.8),
            c = g.couleur
        );
        let fs = (0.62 * v.f).clamp(8.0, 12.0 * s.max(0.8));
        let dessous = (z[1] + z[3]) / 2.0 > milieu + 0.5 * v.f && z[3] + fs * 1.1 < r[3];
        let ly = if !dessous && z[1] - fs * 1.1 > r[1] + 2.0 {
            z[1] - fs * 0.35
        } else {
            z[3] + fs * 0.95
        };
        etiquettes.push_str(&texte(
            (z[0] + z[2]) / 2.0,
            ly,
            fs,
            g.couleur,
            "middle",
            true,
            g.nom,
        ));
    }
    // Bâtonnets puis boules.
    for (a, b, ep) in &d.batons {
        let (a, b) = (v.px(*a), v.px(*b));
        let e = (ep * v.f).max(1.0);
        let _ = write!(
            o,
            r##"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#8E877F" stroke-width="{e:.2}" stroke-linecap="round"/><line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#C9C3BB" stroke-width="{:.2}" stroke-linecap="round"/>"##,
            a.0,
            a.1,
            b.0,
            b.1,
            a.0,
            a.1 - e * 0.18,
            b.0,
            b.1 - e * 0.18,
            e * 0.35
        );
    }
    for (c, rr, el) in &d.boules {
        let (x, y) = v.px(*c);
        let rp = (rr * v.f).max(1.0);
        let (_, _, sombre) = el.teintes();
        let _ = write!(
            o,
            r##"<circle cx="{:.2}" cy="{:.2}" r="{rp:.2}" fill="#000000" fill-opacity="0.13"/><circle cx="{x:.2}" cy="{y:.2}" r="{rp:.2}" fill="url(#molecule-cpk-{})" stroke="{sombre}" stroke-width="{:.2}"/>"##,
            x + rp * 0.1,
            y + rp * 0.16,
            el.sym(),
            (0.03 * v.f).max(0.6)
        );
    }
    for (a, b, ep) in &d.traits {
        let (a, b) = (v.px(*a), v.px(*b));
        let _ = write!(
            o,
            r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{ENCRE}" stroke-width="{:.2}" stroke-linecap="round"/>"#,
            a.0,
            a.1,
            b.0,
            b.1,
            (ep * v.f).max(0.9)
        );
    }
    for (a, b) in &d.doublets {
        let (a, b) = (v.px(*a), v.px(*b));
        let _ = write!(
            o,
            r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{ENCRE}" stroke-width="{:.2}" stroke-linecap="round"/>"#,
            a.0,
            a.1,
            b.0,
            b.1,
            (0.09 * v.f).max(1.0)
        );
    }
    for l in &d.labs {
        svg_lab(o, l, v, ENCRE);
    }
    o.push_str(&etiquettes);
}

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let sc = scene(p, w, Some(h));
    let (w, s, pad) = (sc.w, sc.s, sc.pad);
    let mut o = carte(w, sc.h);
    if sc.vues.iter().any(|v| v.repr == Repr::Boules) {
        o.push_str("<defs>");
        for el in El::TOUS {
            let (clair, base, sombre) = el.teintes();
            let _ = write!(
                o,
                r#"<radialGradient id="molecule-cpk-{}" cx="0.36" cy="0.32" r="0.72"><stop offset="0" stop-color="{clair}"/><stop offset="0.55" stop-color="{base}"/><stop offset="1" stop-color="{sombre}"/></radialGradient>"#,
                el.sym()
            );
        }
        o.push_str("</defs>");
    }
    // Titre.
    let _ = write!(
        o,
        r#"<text x="{pad:.2}" y="{:.2}" font-family="{TITRES}" font-size="{:.2}" font-weight="bold" fill="{ENCRE}">{}</text>"#,
        sc.titre_y,
        17.0 * s,
        esc(&sc.nom)
    );
    // Sous-titre : formule brute et masse molaire.
    match &sc.mol {
        Ok(m) => {
            let fs = 12.0 * s;
            let mut c = String::new();
            let mut bas = false;
            if p.brute {
                let (t, b) = tspans(&m.brute(), fs);
                c.push_str(&t);
                bas = b;
            }
            if p.masse {
                let reset = if bas {
                    format!(r#" dy="{:.2}""#, -fs * 0.28)
                } else {
                    String::new()
                };
                let sep = if p.brute { "   ·   " } else { "" };
                let mm = format!("{:.1}", m.masse()).replace('.', ",");
                let _ = write!(
                    c,
                    r#"<tspan{reset}>{sep}M = {mm} g·mol</tspan><tspan dy="{:.2}" font-size="{:.2}">−1</tspan>"#,
                    -fs * 0.38,
                    fs * 0.68
                );
            }
            if !c.is_empty() {
                let _ = write!(
                    o,
                    r#"<text x="{pad:.2}" y="{:.2}" font-family="{POLICE}" font-size="{fs:.2}" fill="{ENCRE2}">{c}</text>"#,
                    sc.sous_y
                );
            }
            // Pastille de la représentation.
            let pp = sc.pastille;
            let ph = pp[3] - pp[1];
            let _ = write!(
                o,
                r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{ph:.2}" rx="{:.2}" fill="#FFF3EB" stroke="{ORANGE}" stroke-width="1"/>"##,
                pp[0],
                pp[1],
                (pp[2] - pp[0]).max(1.0),
                ph / 2.0
            );
            o.push_str(&texte(
                pp[0] + 12.0 * s,
                pp[1] + ph / 2.0 + 3.9 * s,
                11.0 * s,
                ORANGE,
                "start",
                true,
                p.repr.nom(),
            ));
            let (cx, cy, k) = (pp[2] - 12.0 * s, pp[1] + ph / 2.0, 3.2 * s);
            let _ = write!(
                o,
                r#"<path d="M{:.2} {:.2} L{:.2} {:.2} L{:.2} {:.2}" fill="none" stroke="{ORANGE}" stroke-width="{:.2}" stroke-linecap="round" stroke-linejoin="round"/>"#,
                cx - k * 0.6,
                cy - k,
                cx + k * 0.4,
                cy,
                cx - k * 0.6,
                cy + k,
                1.6 * s
            );
        }
        Err(_) => {
            let src = p.source();
            let t: String = src.chars().take(60).collect();
            o.push_str(&texte(
                pad,
                sc.sous_y,
                12.0 * s,
                ENCRE2,
                "start",
                false,
                &format!("Saisie : {t}"),
            ));
        }
    }
    for v in &sc.vues {
        svg_vue(&mut o, &sc, v, p);
    }
    // Pied.
    let fs = sc.fs_pied;
    for (y, l) in &sc.lignes {
        match l {
            Ligne::Groupe(ks) => {
                let g = &sc.groupes[ks[0]];
                let fois = if ks.len() > 1 {
                    format!(" (×{})", ks.len())
                } else {
                    String::new()
                };
                let _ = write!(
                    o,
                    r#"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{}"/>"#,
                    pad + fs * 0.35,
                    y - fs * 0.33,
                    fs * 0.33,
                    g.couleur
                );
                let _ = write!(
                    o,
                    r#"<text x="{:.2}" y="{y:.2}" font-family="{POLICE}" font-size="{fs:.2}" fill="{ENCRE}">Groupe <tspan font-weight="bold" fill="{}">{}</tspan>{} — famille : <tspan font-weight="bold">{}</tspan></text>"#,
                    pad + fs * 1.1,
                    g.couleur,
                    esc(g.nom),
                    fois,
                    esc(&g.famille)
                );
            }
            Ligne::Famille(t) => o.push_str(&texte(pad, *y, fs, ENCRE, "start", true, t)),
            Ligne::Aide(t) => o.push_str(&texte(pad, *y, fs * 0.92, ENCRE2, "start", false, t)),
            Ligne::Erreur(t) => o.push_str(&texte(pad, *y, fs, ROUGE, "start", true, t)),
        }
    }
    o
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let sc = scene(p, w, None);
    sain(sc.h, w * 0.6)
}

// ─────────────────────────────── Panneau ───────────────────────────────

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Molécule");
    let actuel = biblio(&p.molecule)
        .map(|e| e.1)
        .unwrap_or("Saisie libre (SMILES)");
    egui::ComboBox::from_id_salt("molecule-biblio")
        .width(250.0)
        .selected_text(actuel)
        .show_ui(ui, |ui| {
            for e in BIBLIO {
                if ui.selectable_label(p.molecule == e.0, e.1).clicked() && p.molecule != e.0 {
                    p.molecule = e.0.into();
                    p.smiles = e.2.into();
                    p.reveles.clear();
                    ch = true;
                }
            }
        });
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Formule SMILES (C H O N S F Cl Br, = #, ( ), cycles 1-9)").size(11.0),
    );
    let r = ui.add(
        egui::TextEdit::singleline(&mut p.smiles)
            .hint_text("CC(=O)O")
            .desired_width(260.0),
    );
    if r.changed() {
        p.molecule = "perso".into();
        p.reveles.clear();
        ch = true;
    }
    match analyser(p.source()) {
        Err(e) => {
            ui.colored_label(egui::Color32::from_rgb(0xD9, 0x3A, 0x3F), e);
        }
        Ok(m) => {
            ui.label(
                egui::RichText::new(format!(
                    "{} · M = {} g/mol",
                    m.brute_texte(),
                    format!("{:.1}", m.masse()).replace('.', ",")
                ))
                .size(11.5),
            );
        }
    }
    ui.horizontal(|ui| {
        ui.label("Nom");
        ch |= ui
            .add(
                egui::TextEdit::singleline(&mut p.nom)
                    .hint_text("automatique")
                    .desired_width(200.0),
            )
            .changed();
    });

    section(ui, "Représentation");
    ui.horizontal_wrapped(|ui| {
        for r in Repr::TOUTES {
            if chip(ui, r.court(), p.repr == r).clicked() && p.repr != r {
                p.repr = r;
                ch = true;
            }
        }
    });
    ui.add_space(4.0);
    ch |= toggle(ui, &mut p.comparer, "Deux représentations côte à côte").changed();
    if p.comparer {
        ui.horizontal_wrapped(|ui| {
            for r in Repr::TOUTES {
                if chip(ui, r.court(), p.repr2 == r).clicked() && p.repr2 != r {
                    p.repr2 = r;
                    ch = true;
                }
            }
        });
    }

    section(ui, "Groupes caractéristiques");
    let groupes = analyser(p.source())
        .map(|m| detecter(&m))
        .unwrap_or_default();
    ch |= toggle(ui, &mut p.groupes, "Entourer tous les groupes").changed();
    if groupes.is_empty() {
        ui.label(egui::RichText::new("Aucun groupe caractéristique.").size(11.5));
    } else if !p.groupes {
        ui.horizontal_wrapped(|ui| {
            for (k, g) in groupes.iter().enumerate() {
                let on = p.reveles.contains(&(k.min(255) as u8));
                if chip(ui, g.nom, on).clicked() {
                    p.basculer(k, groupes.len());
                    ch = true;
                }
            }
        });
    }

    section(ui, "Affichage");
    ch |= toggle(ui, &mut p.brute, "Formule brute").changed();
    ch |= toggle(ui, &mut p.masse, "Masse molaire").changed();
    ch |= toggle(ui, &mut p.aide, "Aide à la manipulation").changed();
    ch
}

pub fn exemples() -> Vec<Exemple<Props>> {
    vec![
        exemple(
            "Éthanol",
            "Formule développée, puis clic pour les autres écritures",
            Props::de("ethanol", Repr::Developpee),
        ),
        exemple(
            "Acide éthanoïque",
            "Semi-développée et topologique, groupe carboxyle entouré",
            Props {
                comparer: true,
                repr2: Repr::Topologique,
                groupes: true,
                ..Props::de("acide-ethanoique", Repr::SemiDeveloppee)
            },
        ),
        exemple(
            "Benzène",
            "Cycle aromatique en formule topologique",
            Props {
                comparer: true,
                repr2: Repr::Developpee,
                ..Props::de("benzene", Repr::Topologique)
            },
        ),
        exemple(
            "Schéma de Lewis de l'eau",
            "Doublets liants et non liants",
            Props {
                comparer: true,
                repr2: Repr::Boules,
                ..Props::de("eau", Repr::Lewis)
            },
        ),
        exemple(
            "Méthane en boules",
            "Modèle moléculaire et schéma de Lewis",
            Props {
                comparer: true,
                repr2: Repr::Lewis,
                ..Props::de("methane", Repr::Boules)
            },
        ),
        exemple(
            "Éthanoate d'éthyle",
            "Un ester : groupe à retrouver d'un clic",
            Props::de("ethanoate-d-ethyle", Repr::Developpee),
        ),
        exemple(
            "Propanone ou propanal ?",
            "Cétone : le groupe carbonyle en milieu de chaîne",
            Props {
                groupes: true,
                comparer: true,
                repr2: Repr::Topologique,
                ..Props::de("propanone", Repr::SemiDeveloppee)
            },
        ),
        exemple(
            "Glucose (forme linéaire)",
            "Cinq groupes hydroxyle et un groupe carbonyle",
            Props {
                groupes: true,
                ..Props::de("glucose", Repr::SemiDeveloppee)
            },
        ),
    ]
}

// ─────────────────────────────── Vivant ───────────────────────────────

fn qualif(v: u8) -> &'static str {
    match v {
        1 => " (monovalent)",
        2 => " (divalent)",
        3 => " (trivalent)",
        4 => " (tétravalent)",
        6 => " (hexavalent)",
        _ => "",
    }
}

impl Vivant for Props {
    fn cliquer(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let sc = scene(self, w, Some(h));
        let n = sc.groupes.len();
        for v in &sc.vues {
            if !dans(v.rect, x, y) {
                continue;
            }
            for (k, g) in sc.groupes.iter().enumerate() {
                if v.zone(g, sc.s).is_some_and(|z| dans(z, x, y)) {
                    self.basculer(k, n);
                    return true;
                }
            }
        }
        let pas = sc.fs_pied * 0.8;
        for (yl, l) in &sc.lignes {
            if let Ligne::Groupe(ks) = l {
                if y > yl - pas * 1.3 && y < yl + pas * 0.5 && x < sc.w - sc.pad {
                    self.cacher(ks, n);
                    return true;
                }
            }
        }
        if sc.mol.is_ok() && dans(sc.pastille, x, y) {
            self.repr = self.repr.suivante();
            return true;
        }
        for v in &sc.vues {
            if dans(v.rect, x, y) {
                if v.second {
                    self.repr2 = self.repr2.suivante();
                } else {
                    self.repr = self.repr.suivante();
                }
                return true;
            }
        }
        false
    }

    fn survol(&self, x: f32, y: f32, w: f32, h: f32) -> Option<String> {
        let sc = scene(self, w, Some(h));
        let m = sc.mol.as_ref().ok()?;
        for v in &sc.vues {
            if !dans(v.rect, x, y) {
                continue;
            }
            if let Some(d) = &v.dessin {
                let mut meilleur: Option<(f32, usize, bool)> = None;
                for &(c, r, i, est_h) in &d.cibles {
                    let (cx, cy) = v.px(c);
                    let dd = dist((cx, cy), (x, y));
                    if dd <= (r * v.f).max(6.0) && meilleur.is_none_or(|b| dd < b.0) {
                        meilleur = Some((dd, i, est_h));
                    }
                }
                if let Some((_, i, est_h)) = meilleur {
                    if i < m.at.len() {
                        let a = &m.at[i];
                        if est_h {
                            return Some(format!("Atome d'hydrogène (H) · valence 1 (monovalent) · lié à l'atome {} ({})", a.el.de(), a.el.sym()));
                        }
                        let v = m.valence(i);
                        let nd = m.doublets(i);
                        let dbl = match nd {
                            0 => "aucun doublet non liant".to_string(),
                            1 => "1 doublet non liant".to_string(),
                            k => format!("{k} doublets non liants"),
                        };
                        let hs = match a.h {
                            0 => String::new(),
                            1 => " · porte 1 H".to_string(),
                            k => format!(" · porte {k} H"),
                        };
                        return Some(format!(
                            "Atome {} ({}) · valence {v}{} · {dbl}{hs}",
                            a.el.de(),
                            a.el.sym(),
                            qualif(v)
                        ));
                    }
                }
            }
            for (k, g) in sc.groupes.iter().enumerate() {
                if v.zone(g, sc.s).is_some_and(|z| dans(z, x, y)) {
                    return Some(if sc.visibles[k] {
                        format!("Groupe {} ({}) — clic : le cacher", g.nom, g.famille)
                    } else {
                        format!("Groupe caractéristique — clic : l'entourer et voir sa famille")
                    });
                }
            }
            let r = if v.second { self.repr2 } else { self.repr };
            return Some(format!("Clic : {}", r.suivante().nom().to_lowercase()));
        }
        if dans(sc.pastille, x, y) {
            return Some(format!(
                "Représentation suivante : {}",
                self.repr.suivante().nom().to_lowercase()
            ));
        }
        for (yl, l) in &sc.lignes {
            if let Ligne::Groupe(ks) = l {
                if (y - (yl - sc.fs_pied * 0.35)).abs() < sc.fs_pied * 0.8 {
                    return Some(format!(
                        "Groupe {} — clic : le cacher",
                        sc.groupes[ks[0]].nom
                    ));
                }
            }
        }
        None
    }
}

// ─────────────────────────────── Tests ───────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn mol(s: &str) -> Mol {
        analyser(s).unwrap_or_else(|e| panic!("{s} : {e}"))
    }

    #[test]
    fn formules_brutes() {
        assert_eq!(mol("CCO").brute_texte(), "C2H6O");
        assert_eq!(mol("CC(=O)O").brute_texte(), "C2H4O2");
        assert_eq!(mol("C1=CC=CC=C1").brute_texte(), "C6H6");
        assert_eq!(mol("c1ccccc1").brute_texte(), "C6H6");
        assert_eq!(mol("O").brute_texte(), "H2O");
        assert_eq!(mol("N").brute_texte(), "NH3");
        assert_eq!(mol("Cl").brute_texte(), "HCl");
        assert_eq!(mol("O=C=O").brute_texte(), "CO2");
        assert_eq!(mol("[H][H]").brute_texte(), "H2");
        assert_eq!(mol("OCC(O)C(O)C(O)C(O)C=O").brute_texte(), "C6H12O6");
        assert_eq!(mol("CC(=O)OCC").brute_texte(), "C4H8O2");
        assert!((mol("CCO").masse() - 46.0).abs() < 1e-9);
        assert!((mol("OCC(O)C(O)C(O)C(O)C=O").masse() - 180.0).abs() < 1e-9);
    }

    #[test]
    fn bibliotheque_valide() {
        for e in BIBLIO {
            let m = mol(e.2);
            assert!(!m.at.is_empty(), "{}", e.0);
        }
    }

    fn familles(s: &str) -> Vec<String> {
        detecter(&mol(s)).into_iter().map(|g| g.famille).collect()
    }

    #[test]
    fn familles_detectees() {
        assert_eq!(familles("CCO"), vec!["alcool primaire"]);
        assert_eq!(familles("CC(O)C"), vec!["alcool secondaire"]);
        assert_eq!(familles("CC(C)(C)O"), vec!["alcool tertiaire"]);
        assert_eq!(familles("CC=O"), vec!["aldéhyde"]);
        assert_eq!(familles("CC(=O)C"), vec!["cétone"]);
        assert_eq!(familles("CC(=O)O"), vec!["acide carboxylique"]);
        assert_eq!(familles("OC=O"), vec!["acide carboxylique"]);
        assert_eq!(familles("CC(=O)OCC"), vec!["ester"]);
        assert_eq!(familles("CN"), vec!["amine primaire"]);
        assert_eq!(familles("CC(=O)N"), vec!["amide"]);
        assert_eq!(familles("OC1=CC=CC=C1"), vec!["phénol"]);
        let g = familles("NCC(=O)O");
        assert!(
            g.contains(&"acide carboxylique".to_string())
                && g.contains(&"amine primaire".to_string())
        );
        let glu = detecter(&mol("OCC(O)C(O)C(O)C(O)C=O"));
        assert_eq!(glu.iter().filter(|g| g.nom == "hydroxyle").count(), 5);
        assert_eq!(glu.iter().filter(|g| g.famille == "aldéhyde").count(), 1);
        assert!(familles("CCC").is_empty());
        assert_eq!(famille_hc(&mol("CCC")), Some("alcane"));
        assert_eq!(famille_hc(&mol("C=C")), Some("alcène"));
        assert_eq!(famille_hc(&mol("C#C")), Some("alcyne"));
        assert_eq!(
            famille_hc(&mol("C1=CC=CC=C1")),
            Some("hydrocarbure aromatique")
        );
    }

    #[test]
    fn lewis_doublets() {
        let eau = mol("O");
        assert_eq!(eau.doublets(0), 2);
        assert_eq!(mol("N").doublets(0), 1);
        assert_eq!(mol("Cl").doublets(0), 3);
        assert_eq!(mol("C").doublets(0), 0);
        let d = dessin_developpee(&eau, true);
        assert_eq!(d.doublets.len(), 2);
        assert_eq!(dessin_developpee(&mol("O=C=O"), true).doublets.len(), 4);
    }

    #[test]
    fn smiles_invalides() {
        for s in [
            "",
            "CC(",
            "C)C",
            "C1CC",
            "X",
            "C=",
            "=C",
            "C==C",
            "CC(C)(C)(C)C",
            "C[NH4+]",
            "C%12",
            "[",
            "C(=)C",
            "B",
            "c1cccc1",
            "C11",
        ] {
            let r = analyser(s);
            assert!(r.is_err(), "« {s} » devrait être refusé");
            let p = Props {
                molecule: "perso".into(),
                smiles: s.into(),
                ..Props::default()
            };
            for w in [180.0, 520.0] {
                let h = hauteur(&p, w);
                let body = svg(&p, w, h);
                verifier_svg(&body, w, h);
            }
        }
        assert!(analyser("CC(C)(C)(C)C")
            .unwrap_err()
            .contains("Trop de liaisons"));
    }

    #[test]
    fn smiles_varies() {
        for s in [
            "C1CCCCC1",
            "c1ccncc1",
            "c1cc[nH]c1",
            "CC(C)CC(=O)O",
            "ClC(Cl)(Cl)Cl",
            "BrCCBr",
            "FC(F)F",
            "CS",
            "OS(=O)(=O)O",
            "C=CC=C",
            "CC#N",
            "C1CC1",
            "CC1=CC=CC=C1O",
        ] {
            let m = mol(s);
            let p = Props {
                molecule: "perso".into(),
                smiles: s.into(),
                ..Props::default()
            };
            for r in Repr::TOUTES {
                let p = Props {
                    repr: r,
                    ..p.clone()
                };
                let h = hauteur(&p, 400.0);
                verifier_svg(&svg(&p, 400.0, h), 400.0, h);
            }
            assert!(!m.brute_texte().is_empty());
        }
    }

    #[test]
    fn tout_dessine() {
        let mut cas: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        cas.push(Props::default());
        for e in BIBLIO {
            for r in Repr::TOUTES {
                cas.push(Props {
                    groupes: true,
                    comparer: r == Repr::Lewis,
                    repr2: Repr::Boules,
                    ..Props::de(e.0, r)
                });
            }
        }
        for p in &cas {
            for w in [180.0, 520.0, 900.0] {
                let h = hauteur(p, w);
                assert!(h.is_finite() && h > 0.0);
                verifier_svg(&svg(p, w, h), w, h);
            }
            // Hauteur imposée plus petite ou plus grande.
            verifier_svg(&svg(p, 300.0, 80.0), 300.0, 80.0);
            verifier_svg(&svg(p, 600.0, 900.0), 600.0, 900.0);
        }
    }

    #[test]
    fn sans_chevauchement() {
        for e in BIBLIO {
            let m = mol(e.2);
            if m.at.len() > 12 {
                continue;
            }
            for grille in [true, false] {
                let pos = disposer(&m, grille);
                let seuil = if grille && m.cycles.is_empty() {
                    1.5
                } else {
                    0.6
                };
                for i in 0..pos.len() {
                    for j in i + 1..pos.len() {
                        assert!(
                            dist(pos[i], pos[j]) >= seuil,
                            "{} : atomes {i} et {j} superposés",
                            e.0
                        );
                    }
                }
            }
            // Les H de la développée ne se superposent pas non plus.
            let d = dessin_developpee(&m, false);
            let pts: Vec<P> = d.labs.iter().map(|l| l.p).collect();
            for i in 0..pts.len() {
                for j in i + 1..pts.len() {
                    assert!(
                        dist(pts[i], pts[j]) > 0.8,
                        "{} : étiquettes {i} et {j} superposées",
                        e.0
                    );
                }
            }
        }
    }

    #[test]
    fn clic_change_de_representation() {
        let mut p = Props::de("propane", Repr::Developpee);
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let sc = scene(&p, w, Some(h));
        let r = sc.vues[0].rect;
        let ordre = [
            Repr::SemiDeveloppee,
            Repr::Topologique,
            Repr::Lewis,
            Repr::Boules,
            Repr::Developpee,
        ];
        for attendu in ordre {
            assert!(p.cliquer(r[0] + 4.0, r[1] + 4.0, w, h));
            assert_eq!(p.repr, attendu);
        }
        // La pastille aussi.
        let pp = scene(&p, w, Some(h)).pastille;
        assert!(p.cliquer((pp[0] + pp[2]) / 2.0, (pp[1] + pp[3]) / 2.0, w, h));
        assert_eq!(p.repr, Repr::SemiDeveloppee);
        assert!(!p.cliquer(-50.0, -50.0, w, h));
    }

    #[test]
    fn clic_sur_un_groupe() {
        let mut p = Props::de("ethanol", Repr::Developpee);
        let w = 520.0;
        let h = hauteur(&p, w);
        let sc = scene(&p, w, Some(h));
        let z = sc.vues[0].zone(&sc.groupes[0], sc.s).unwrap();
        let (x, y) = ((z[0] + z[2]) / 2.0, (z[1] + z[3]) / 2.0);
        assert!(p.survol(x, y, w, h).is_some());
        assert!(p.cliquer(x, y, w, h));
        assert_eq!(p.reveles, vec![0]);
        assert_eq!(p.repr, Repr::Developpee);
        let h2 = hauteur(&p, w);
        let body = svg(&p, w, h2);
        assert!(body.contains("alcool primaire"));
        verifier_svg(&body, w, h2);
        // Second clic : caché.
        let sc = scene(&p, w, Some(h2));
        let z = sc.vues[0].zone(&sc.groupes[0], sc.s).unwrap();
        assert!(p.cliquer((z[0] + z[2]) / 2.0, (z[1] + z[3]) / 2.0, w, h2));
        assert!(p.reveles.is_empty());
    }

    #[test]
    fn survol_d_un_atome() {
        let p = Props::de("eau", Repr::Lewis);
        let w = 520.0;
        let h = hauteur(&p, w);
        let sc = scene(&p, w, Some(h));
        let v = &sc.vues[0];
        let d = v.dessin.as_ref().unwrap();
        let (c, _, _, _) = d.cibles.iter().find(|c| !c.3).copied().unwrap();
        let (x, y) = v.px(c);
        let t = p.survol(x, y, w, h).unwrap();
        assert!(
            t.contains("oxygène") && t.contains("valence 2") && t.contains("2 doublets"),
            "{t}"
        );
        let (c, _, _, _) = d.cibles.iter().find(|c| c.3).copied().unwrap();
        let (x, y) = v.px(c);
        assert!(p.survol(x, y, w, h).unwrap().contains("hydrogène"));
    }

    #[test]
    fn nom_reconnu_depuis_smiles() {
        let p = Props {
            molecule: "perso".into(),
            smiles: "OCC".into(),
            ..Props::default()
        };
        assert_eq!(nom_de(&p, &analyser(p.source())), "Éthanol");
        let p = Props {
            molecule: "perso".into(),
            smiles: "CCCCCCCC".into(),
            ..Props::default()
        };
        assert_eq!(nom_de(&p, &analyser(p.source())), "Molécule");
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
    }

    #[test]
    fn apercu_png() {
        let Ok(dir) = std::env::var("APERCU") else {
            return;
        };
        let db = crate::fonts::export_db();
        let mut cas: Vec<(String, Props)> = exemples()
            .into_iter()
            .enumerate()
            .map(|(k, e)| (format!("ex{k:02}"), e.props))
            .collect();
        for cle in [
            "glucose",
            "ethanoate-d-ethyle",
            "benzene",
            "acide-benzoique",
            "methylpropan-2-ol",
            "uree",
            "dioxyde-de-carbone",
            "ammoniac",
            "glycine",
        ] {
            for r in [
                Repr::Developpee,
                Repr::SemiDeveloppee,
                Repr::Topologique,
                Repr::Lewis,
                Repr::Boules,
            ] {
                cas.push((
                    format!("{cle}-{}", r.court()),
                    Props {
                        groupes: true,
                        ..Props::de(cle, r)
                    },
                ));
            }
        }
        cas.push((
            "erreur".into(),
            Props {
                molecule: "perso".into(),
                smiles: "CC(C".into(),
                ..Props::default()
            },
        ));
        for (nom, p) in cas {
            for w in [260.0, 640.0] {
                let s = Science::Molecule(p.clone());
                let h = s.hauteur(w);
                let px = crate::export::rasterize(&s.svg(w, h), 1.5, &db).unwrap();
                px.save_png(format!("{dir}/mol_{nom}_{w}.png")).unwrap();
            }
        }
    }
}
