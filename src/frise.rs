//! Le moteur des frises chronologiques (sans l'interface).
//!
//! Une frise est un axe du temps borné (`debut` → `fin`), des **périodes** (bandes colorées
//! posées sur des rangées) et des **jalons** (une date, un titre, un petit texte, une icône ou
//! une vignette d'image). Le module calcule la mise en page (graduations « rondes », jalons
//! disposés au-dessus et en dessous de l'axe sans se chevaucher) et dessine le tout en SVG,
//! dans la direction artistique Workyt.
//!
//! Les dates sont des nombres :
//! - en années (`Unite::Annee`, `Unite::Siecle`) : les dates négatives sont « av. J.-C. » ;
//! - en millions d'années (`Unite::MillionsAnnees`, pour la SVT) : −66 veut dire « il y a
//!   66 Ma » ; l'axe va du passé (négatif) vers aujourd'hui (0).

use crate::carte::Symbol;
use crate::model::{ImageData, Rgba};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Arc;

// ---------------------------------------------------------------------------------------------
// Modèle
// ---------------------------------------------------------------------------------------------

/// L'unité des graduations (les dates restent des années, ou des Ma).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Unite {
    #[default]
    Annee,
    /// Graduations par siècles : « XVIIIᵉ s. ».
    Siecle,
    /// Millions d'années (ères géologiques) : « 66 Ma ».
    MillionsAnnees,
}

impl Unite {
    pub const ALL: [Unite; 3] = [Unite::Annee, Unite::Siecle, Unite::MillionsAnnees];
    pub fn label(self) -> &'static str {
        match self {
            Unite::Annee => "Années",
            Unite::Siecle => "Siècles",
            Unite::MillionsAnnees => "Millions d'années",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Orientation {
    #[default]
    Horizontale,
    Verticale,
}

/// L'allure de l'axe.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Style {
    /// Une flèche épaisse à l'encre.
    #[default]
    Fleche,
    /// Une large bande dans laquelle se posent les périodes de la première rangée.
    Bande,
    /// Un trait fin, discret.
    Fine,
}

impl Style {
    pub const ALL: [Style; 3] = [Style::Fleche, Style::Bande, Style::Fine];
    pub fn label(self) -> &'static str {
        match self {
            Style::Fleche => "Flèche",
            Style::Bande => "Bande",
            Style::Fine => "Trait fin",
        }
    }
}

/// Un événement daté.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Jalon {
    pub date: f64,
    pub titre: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub texte: String,
    pub couleur: Rgba,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icone: Option<Symbol>,
    /// Identifiant d'une image du document (`Document::images`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

/// Une période : une bande colorée de `debut` à `fin`, sur la rangée `rangee` (0 = contre l'axe).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Periode {
    pub debut: f64,
    pub fin: f64,
    pub nom: String,
    pub couleur: Rgba,
    #[serde(default)]
    pub rangee: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FriseProps {
    /// Largeur de composition avant redimensionnement (0 pour un ancien fichier).
    #[serde(default)]
    pub largeur_reference: f32,
    #[serde(default)]
    pub titre: String,
    pub debut: f64,
    pub fin: f64,
    #[serde(default)]
    pub unite: Unite,
    #[serde(default)]
    pub jalons: Vec<Jalon>,
    #[serde(default)]
    pub periodes: Vec<Periode>,
    #[serde(default)]
    pub orientation: Orientation,
    #[serde(default)]
    pub style: Style,
}

impl Default for FriseProps {
    fn default() -> Self {
        FriseProps {
            largeur_reference: LARGEUR,
            titre: String::new(),
            debut: 1700.0,
            fin: 2000.0,
            unite: Unite::Annee,
            jalons: Vec::new(),
            periodes: Vec::new(),
            orientation: Orientation::Horizontale,
            style: Style::Fleche,
        }
    }
}

impl FriseProps {
    /// Empreinte (cache des textures).
    pub fn key(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        serde_json::to_string(self).unwrap_or_default().hash(&mut h);
        h.finish()
    }
    /// Bornes dans l'ordre, jamais confondues.
    pub fn bornes(&self) -> (f64, f64) {
        let (a, b) = if self.debut.is_finite() && self.fin.is_finite() {
            (self.debut, self.fin)
        } else {
            (0.0, 1.0)
        };
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        if b - a < 1e-6 {
            (a - 0.5, a + 0.5)
        } else {
            (a, b)
        }
    }
    /// Recadre les bornes sur les jalons et les périodes (avec un peu de marge).
    pub fn cadrer(&mut self) {
        let mut v: Vec<f64> = self.jalons.iter().map(|j| j.date).collect();
        v.extend(self.periodes.iter().flat_map(|p| [p.debut, p.fin]));
        v.retain(|x| x.is_finite());
        if v.is_empty() {
            return;
        }
        let a = v.iter().cloned().fold(f64::MAX, f64::min);
        let b = v.iter().cloned().fold(f64::MIN, f64::max);
        let m = ((b - a) * 0.05).max(if self.unite == Unite::MillionsAnnees {
            0.1
        } else {
            1.0
        });
        self.debut = a - m;
        self.fin = b + m;
    }
}

// ---------------------------------------------------------------------------------------------
// Dates et graduations
// ---------------------------------------------------------------------------------------------

/// Un nombre à la française : virgule décimale, espace insécable entre les milliers (≥ 10 000).
fn nombre(v: f64, decimales: usize) -> String {
    let mut s = format!("{:.*}", decimales, v.abs());
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    let (ent, frac) = match s.split_once('.') {
        Some((e, f)) => (e.to_string(), Some(f.to_string())),
        None => (s, None),
    };
    let mut g = String::new();
    let n = ent.len();
    for (i, ch) in ent.chars().enumerate() {
        if i > 0 && n > 4 && (n - i) % 3 == 0 {
            g.push('\u{A0}');
        }
        g.push(ch);
    }
    match frac {
        Some(f) => format!("{g},{f}"),
        None => g,
    }
}

/// Chiffres romains (1 → I, 18 → XVIII).
pub fn romain(mut n: u32) -> String {
    const T: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut s = String::new();
    for (v, r) in T {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

/// Une année : « 1789 », « 500 av. J.-C. ».
pub fn libelle_annee(v: f64) -> String {
    let y = v.round();
    if y < 0.0 {
        format!("{} av. J.-C.", nombre(-y, 0))
    } else {
        nombre(y, 0)
    }
}

/// Le siècle qui commence à l'année `debut` (multiple de 100) : 1700 → « XVIIIᵉ s. »,
/// −500 → « Vᵉ s. av. J.-C. ».
pub fn libelle_siecle(debut: f64) -> String {
    let t = (debut / 100.0).round() as i64;
    if t >= 0 {
        let n = (t + 1) as u32;
        format!("{}{} s.", romain(n), if n == 1 { "ᵉʳ" } else { "ᵉ" })
    } else {
        let n = (-t) as u32;
        format!(
            "{}{} s. av. J.-C.",
            romain(n),
            if n == 1 { "ᵉʳ" } else { "ᵉ" }
        )
    }
}

/// Une date en millions d'années : −66 → « 66 Ma », −2.6 → « 2,6 Ma ».
pub fn libelle_ma(v: f64) -> String {
    let a = v.abs();
    let dec = if a >= 100.0 || (a - a.round()).abs() < 1e-9 {
        0
    } else if a >= 1.0 {
        1
    } else {
        2
    };
    format!("{} Ma", nombre(a, dec))
}

/// La date d'un jalon, telle qu'elle s'écrit en gras sur la frise.
pub fn libelle_date(v: f64, unite: Unite) -> String {
    match unite {
        Unite::MillionsAnnees => libelle_ma(v),
        _ => libelle_annee(v),
    }
}

/// Un pas « rond » (1, 2 ou 5 × 10ⁿ) proche de `brut`.
pub fn pas_rond(brut: f64) -> f64 {
    if !(brut.is_finite() && brut > 0.0) {
        return 1.0;
    }
    let e = brut.log10().floor();
    let base = 10f64.powf(e);
    let f = brut / base;
    let m = if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    };
    m * base
}

/// Le pas des graduations pour une frise longue de `longueur_px`.
pub fn pas_graduation(p: &FriseProps, longueur_px: f32) -> f64 {
    let (a, b) = p.bornes();
    let cible = ((longueur_px / 85.0).floor() as f64).clamp(2.0, 14.0);
    let brut = (b - a) / cible;
    match p.unite {
        Unite::Annee => pas_rond(brut).max(1.0),
        Unite::Siecle => pas_rond(brut).max(100.0),
        Unite::MillionsAnnees => pas_rond(brut).max(0.01),
    }
}

/// Une graduation : sa date et son libellé (déjà mis en forme).
#[derive(Clone, Debug, PartialEq)]
pub struct Graduation {
    /// Date du trait.
    pub date: f64,
    /// Date où centrer le libellé (au milieu du siècle pour les siècles).
    pub date_libelle: f64,
    pub libelle: String,
}

/// Les graduations entre les bornes, avec leur libellé selon l'unité.
pub fn graduations(p: &FriseProps, longueur_px: f32) -> Vec<Graduation> {
    let (a, b) = p.bornes();
    let pas = pas_graduation(p, longueur_px);
    let eps = pas * 1e-6;
    let mut out = Vec::new();
    let mut k = (a / pas - 1e-9).ceil();
    let mut garde = 0;
    while k * pas <= b + eps && garde < 400 {
        let d = k * pas;
        let (date_libelle, libelle) = match p.unite {
            Unite::Annee => (d, libelle_annee(d)),
            Unite::MillionsAnnees => (d, libelle_ma(d)),
            Unite::Siecle => {
                if (pas - 100.0).abs() < 1e-9 {
                    // Un siècle par intervalle : le nom au milieu.
                    (d + 50.0, libelle_siecle(d))
                } else {
                    (d, libelle_siecle(d))
                }
            }
        };
        let date_libelle = if date_libelle > b {
            f64::NAN
        } else {
            date_libelle
        };
        out.push(Graduation {
            date: d,
            date_libelle,
            libelle,
        });
        k += 1.0;
        garde += 1;
    }
    // Siècles : l'intervalle avant la première graduation porte aussi son nom.
    if p.unite == Unite::Siecle && (pas - 100.0).abs() < 1e-9 {
        if let Some(first) = out.first() {
            let d = first.date - 100.0;
            if d + 50.0 >= a {
                out.insert(
                    0,
                    Graduation {
                        date: f64::NAN,
                        date_libelle: d + 50.0,
                        libelle: libelle_siecle(d),
                    },
                );
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Mesure du texte (approchée : Montserrat)
// ---------------------------------------------------------------------------------------------

/// Largeur approchée d'un texte en Montserrat (en px).
pub fn largeur_texte(s: &str, taille: f32, gras: bool) -> f32 {
    let mut w = 0.0;
    for c in s.chars() {
        w += match c {
            'i' | 'l' | 'j' | '.' | ',' | '\'' | '’' | ':' | ';' | '!' | '|' | 'I' => 0.29,
            'f' | 't' | 'r' | ' ' | '\u{A0}' | '(' | ')' | '-' | 'ᵉ' | 'ʳ' | 'ᵈ' => 0.4,
            'm' | 'w' | 'M' | 'W' => 0.9,
            'A'..='Z' | 'À'..='Ý' => 0.72,
            '0'..='9' => 0.64,
            _ => 0.6,
        };
    }
    w * taille * if gras { 1.07 } else { 1.0 }
}

/// Coupe un texte en lignes d'au plus `largeur` px ; au-delà de `max` lignes, la dernière finit par « … ».
pub fn couper(s: &str, taille: f32, gras: bool, largeur: f32, max: usize) -> Vec<String> {
    let mut lignes: Vec<String> = Vec::new();
    for para in s.split('\n') {
        let mut cur = String::new();
        for mot in para.split_whitespace() {
            let essai = if cur.is_empty() {
                mot.to_string()
            } else {
                format!("{cur} {mot}")
            };
            if largeur_texte(&essai, taille, gras) <= largeur || cur.is_empty() {
                cur = essai;
            } else {
                lignes.push(std::mem::take(&mut cur));
                cur = mot.to_string();
            }
        }
        if !cur.is_empty() {
            lignes.push(cur);
        }
    }
    // Un mot trop long : on le tronque.
    for l in &mut lignes {
        if largeur_texte(l, taille, gras) > largeur {
            *l = tronquer(l, taille, gras, largeur);
        }
    }
    if lignes.len() > max {
        lignes.truncate(max);
        if let Some(last) = lignes.last_mut() {
            let l = format!("{last}…");
            *last = if largeur_texte(&l, taille, gras) > largeur {
                tronquer(&l, taille, gras, largeur)
            } else {
                l
            };
        }
    }
    lignes
}

/// Raccourcit un texte avec « … » pour tenir dans `largeur` (vide si rien ne tient).
pub fn tronquer(s: &str, taille: f32, gras: bool, largeur: f32) -> String {
    if largeur_texte(s, taille, gras) <= largeur {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    for n in (1..chars.len()).rev() {
        let t: String = chars[..n].iter().collect::<String>().trim_end().to_string() + "…";
        if largeur_texte(&t, taille, gras) <= largeur {
            return t;
        }
    }
    String::new()
}

/// Les périodes courtes gardent leur longueur réelle. On réserve une place pour
/// le libellé en dessous, sans recouvrir les jalons ni une autre légende.
fn placer_legendes(m: &mut Mise, mut bas: f32) -> f32 {
    let mut lignes: Vec<f32> = Vec::new();
    let mut ordre: Vec<_> = (0..m.bandes.len()).collect();
    ordre.sort_by(|&a, &b| m.bandes[a].r.x.total_cmp(&m.bandes[b].r.x));
    for i in ordre {
        let b = &mut m.bandes[i];
        let longueur = if m.vertical { b.r.h } else { b.r.w };
        let largeur = largeur_texte(&b.texte, 10.5, true) + 14.;
        if largeur <= longueur || b.texte.is_empty() {
            continue;
        }
        let w = (if m.vertical { largeur + 85. } else { largeur }).min(m.w - 2. * PAD);
        let centre = if m.vertical {
            PAD + w / 2.
        } else {
            b.r.x + b.r.w / 2.
        };
        let x = (centre - w / 2.).clamp(PAD, (m.w - PAD - w).max(PAD));
        let n = lignes
            .iter()
            .position(|&fin| fin + 5. <= x)
            .unwrap_or(lignes.len());
        if n == lignes.len() {
            lignes.push(0.);
        }
        lignes[n] = x + w;
        b.legende = Some(R {
            x,
            y: bas + 6. + n as f32 * 24.,
            w,
            h: 20.,
        });
    }
    if !lignes.is_empty() {
        bas += lignes.len() as f32 * 24. + 2.;
    }
    bas
}

// ---------------------------------------------------------------------------------------------
// Mise en page
// ---------------------------------------------------------------------------------------------

const PAD: f32 = 16.0;
const CP: f32 = 9.0;
const DATE_S: f32 = 13.0;
const TITRE_S: f32 = 12.0;
const TEXTE_S: f32 = 10.5;
const THUMB: f32 = 30.0;
const RANG_H: f32 = 22.0;
const RANG_GAP: f32 = 5.0;
const TIGE: f32 = 26.0;
const GRAD_H: f32 = 20.0;
const TITRE_H: f32 = 32.0;
/// Écart horizontal minimal entre deux étiquettes, et leur largeur minimale.
const GAP_H: f32 = 8.0;
const CW_MIN: f32 = 84.0;

/// Place des étiquettes de largeur `cw` au plus près des abscisses `xs` (triées), sans
/// chevauchement, entre `lo` et `hi` : les groupes trop serrés s'écartent autour de leur centre.
pub fn etaler(xs: &[f32], cw: f32, lo: f32, hi: f32) -> Vec<f32> {
    // Chaque groupe : (indice du premier, nombre, position du bord gauche).
    let mut groupes: Vec<(usize, usize, f32)> = Vec::new();
    let place = |debut: usize, n: usize| -> f32 {
        let total = n as f32 * cw + (n as f32 - 1.0) * GAP_H;
        let centre = xs[debut..debut + n].iter().sum::<f32>() / n as f32;
        (centre - total / 2.0).min(hi - total).max(lo)
    };
    for i in 0..xs.len() {
        groupes.push((i, 1, place(i, 1)));
        // Fusionne tant que le nouveau groupe chevauche le précédent.
        while groupes.len() > 1 {
            let (d1, n1, x1) = groupes[groupes.len() - 2];
            let (_, n2, x2) = groupes[groupes.len() - 1];
            if x1 + n1 as f32 * (cw + GAP_H) <= x2 + 0.01 {
                break;
            }
            groupes.pop();
            groupes.pop();
            groupes.push((d1, n1 + n2, place(d1, n1 + n2)));
        }
    }
    let mut out = Vec::with_capacity(xs.len());
    for (_, n, x) in groupes {
        for k in 0..n {
            out.push(x + k as f32 * (cw + GAP_H));
        }
    }
    out
}

/// Un rectangle (x, y, largeur, hauteur).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl R {
    pub fn inter(&self, o: &R) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
    fn contient(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }
}

/// Une étiquette de jalon placée.
#[derive(Clone, Debug)]
pub struct Etiquette {
    /// Indice du jalon dans `FriseProps::jalons`.
    pub idx: usize,
    pub r: R,
    /// Point d'attache sur l'axe.
    pub point: [f32; 2],
    /// Tracé du trait, du point de l'axe au bord de l'étiquette.
    pub tige: Vec<[f32; 2]>,
    pub date: String,
    pub titre: Vec<String>,
    pub texte: Vec<String>,
    pub vignette: bool,
}

/// Une bande et la position éventuelle de sa légende extérieure.
#[derive(Clone, Debug)]
pub struct Bande {
    pub legende: Option<R>,
    pub idx: usize,
    pub r: R,
    pub texte: String,
}

/// Une graduation placée.
#[derive(Clone, Debug)]
pub struct Trait {
    /// Position du trait sur l'axe (NaN : pas de trait, libellé seul).
    pub pos: f32,
    pub libelle: String,
    /// Centre du libellé le long de l'axe.
    pub pos_libelle: f32,
}

/// La frise mise en page dans un cadre de largeur `w`.
#[derive(Clone, Debug)]
pub struct Mise {
    pub w: f32,
    pub h: f32,
    pub vertical: bool,
    /// Position de l'axe sur l'autre direction (y d'un axe horizontal, x d'un axe vertical).
    pub axe: f32,
    /// Épaisseur de l'axe.
    pub epaisseur: f32,
    /// Coordonnée (le long de l'axe) de `debut` et de `fin`.
    pub a0: f32,
    pub a1: f32,
    pub d0: f64,
    pub d1: f64,
    pub titre: Option<R>,
    pub etiquettes: Vec<Etiquette>,
    pub bandes: Vec<Bande>,
    pub traits: Vec<Trait>,
    /// Zone des libellés de graduation (pour les tests de chevauchement).
    pub zone_axe: R,
}

impl Mise {
    /// Position le long de l'axe d'une date.
    pub fn pos(&self, d: f64) -> f32 {
        let t = ((d - self.d0) / (self.d1 - self.d0)) as f32;
        self.a0 + t * (self.a1 - self.a0)
    }
    /// Date sous un point du cadre (local), bornée à la frise.
    pub fn date_at(&self, x: f32, y: f32) -> f64 {
        let v = if self.vertical { y } else { x };
        let t = ((v - self.a0) / (self.a1 - self.a0)).clamp(0.0, 1.0) as f64;
        self.d0 + t * (self.d1 - self.d0)
    }
    fn point(&self, along: f32) -> [f32; 2] {
        if self.vertical {
            [self.axe, along]
        } else {
            [along, self.axe]
        }
    }
}

fn nb_rangees(p: &FriseProps) -> usize {
    p.periodes
        .iter()
        .map(|q| q.rangee as usize + 1)
        .max()
        .unwrap_or(0)
}

fn epaisseur(style: Style) -> f32 {
    match style {
        Style::Fleche => 4.0,
        Style::Bande => 26.0,
        Style::Fine => 1.6,
    }
}

/// Contenu (lignes) et taille d'une étiquette de largeur `cw`.
fn contenu(p: &FriseProps, j: &Jalon, cw: f32) -> (String, Vec<String>, Vec<String>, bool, f32) {
    let vignette = j.icone.is_some() || j.image.is_some();
    let tw = cw - 2.0 * CP - if vignette { THUMB + 8.0 } else { 0.0 };
    let date = tronquer(&libelle_date(j.date, p.unite), DATE_S, true, tw);
    let titre = couper(&j.titre, TITRE_S, true, tw, 5);
    let texte = couper(&j.texte, TEXTE_S, false, tw, 4);
    let mut h = CP + DATE_S * 1.3 + titre.len() as f32 * TITRE_S * 1.3;
    if !texte.is_empty() {
        h += 3.0 + texte.len() as f32 * TEXTE_S * 1.35;
    }
    h += CP;
    if vignette {
        h = h.max(THUMB + 2.0 * CP);
    }
    (date, titre, texte, vignette, h)
}

/// Les jalons triés par date (indices), les dates hors bornes rabattues sur les bords.
fn ordre(p: &FriseProps) -> Vec<usize> {
    let mut v: Vec<usize> = (0..p.jalons.len())
        .filter(|&i| p.jalons[i].date.is_finite())
        .collect();
    v.sort_by(|&a, &b| p.jalons[a].date.total_cmp(&p.jalons[b].date));
    v
}

/// Met la frise en page pour une largeur `w`.
pub fn mise_en_page(p: &FriseProps, w: f32) -> Mise {
    let w = if w.is_finite() { w.max(160.0) } else { 600.0 };
    match p.orientation {
        Orientation::Horizontale => horizontale(p, w),
        Orientation::Verticale => verticale(p, w),
    }
}

/// La mise en page reste stable pendant un redimensionnement. Les dates, les
/// cartes et leurs illustrations partagent le même repère avec l’outil de saisie.
pub const LARGEUR: f32 = 680.0;

pub fn composition(p: &FriseProps, w: f32) -> (Mise, f32) {
    let m = mise_en_page(p, p.largeur_reference);
    let k = w.max(0.01) / m.w;
    (m, k)
}

pub fn hauteur(p: &FriseProps, w: f32) -> f32 {
    let (m, k) = composition(p, w);
    m.h * k
}

fn titre_rect(p: &FriseProps, w: f32) -> Option<R> {
    if p.titre.trim().is_empty() {
        return None;
    }
    let tw = (largeur_texte(&p.titre, 16.0, true) + 30.0).min(w - 2.0 * PAD);
    Some(R {
        x: PAD,
        y: PAD,
        w: tw,
        h: TITRE_H,
    })
}

fn traits(p: &FriseProps, m: &Mise) -> Vec<Trait> {
    let long = (m.a1 - m.a0).abs();
    let mut out: Vec<Trait> = Vec::new();
    // Libellés qui se chevaucheraient : on en saute.
    let mut dernier_fin = f32::MIN;
    for g in graduations(p, long) {
        let pos = if g.date.is_finite() {
            m.pos(g.date)
        } else {
            f32::NAN
        };
        let (mut pl, lib) = if g.date_libelle.is_finite() {
            (m.pos(g.date_libelle), g.libelle)
        } else {
            (f32::NAN, String::new())
        };
        let mut lib = lib;
        if !lib.is_empty() {
            let lw = if m.vertical {
                14.0
            } else {
                largeur_texte(&lib, 10.5, false)
            };
            // Recentrer le texte des bornes dans le cadre, sans déplacer la graduation.
            if !m.vertical {
                let marge = (lw * 0.5 + 8.0).min(m.w * 0.5);
                pl = pl.clamp(marge, m.w - marge);
            }
            let (a, b) = (pl - lw / 2.0, pl + lw / 2.0);
            if a < dernier_fin + 8.0 {
                lib.clear();
            } else {
                dernier_fin = b;
            }
        }
        out.push(Trait {
            pos,
            libelle: lib,
            pos_libelle: pl,
        });
    }
    out
}

fn horizontale(p: &FriseProps, w: f32) -> Mise {
    let (d0, d1) = p.bornes();
    let titre = titre_rect(p, w);
    let top = titre.map(|t| t.y + t.h + 12.0).unwrap_or(PAD);
    let e = epaisseur(p.style);
    let fleche = if p.style == Style::Fine { 10.0 } else { 16.0 };
    let (a0, a1) = (PAD + 8.0, w - PAD - fleche - 4.0);
    let mut m = Mise {
        w,
        h: 0.0,
        vertical: false,
        axe: 0.0,
        epaisseur: e,
        a0,
        a1,
        d0,
        d1,
        titre,
        etiquettes: Vec::new(),
        bandes: Vec::new(),
        traits: Vec::new(),
        zone_axe: R::default(),
    };
    // Côtés : un jalon sur deux au-dessus de l'axe, l'autre en dessous.
    let ordre = ordre(p);
    let mut cotes: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
    for (n, &i) in ordre.iter().enumerate() {
        cotes[n % 2].push(i);
    }
    let (lo, hi) = (PAD, w - PAD);
    let dispo = hi - lo;
    let cw_max = (dispo / 3.4).clamp(120.0, 220.0).min(dispo);
    // Jamais de date tronquée : l'étiquette est au moins assez large pour la plus longue.
    let cw_date = p
        .jalons
        .iter()
        .map(|j| {
            let vignette = j.icone.is_some() || j.image.is_some();
            largeur_texte(&libelle_date(j.date, p.unite), DATE_S, true)
                + 2.0 * CP
                + if vignette { THUMB + 8.0 } else { 0.0 }
                + 2.0
        })
        .fold(CW_MIN, f32::max);
    // Pour chaque côté : largeur des étiquettes, rangées et positions horizontales.
    struct Cote {
        cw: f32,
        rangees: Vec<Vec<(usize, f32)>>,
    }
    let mut plans: Vec<Cote> = Vec::new();
    for liste in &cotes {
        let n = liste.len().max(1) as f32;
        let cw = cw_max
            .min((dispo - (n - 1.0) * GAP_H) / n)
            .max(cw_date)
            .min(dispo);
        let par_rangee = (((dispo + GAP_H) / (cw + GAP_H)).floor() as usize).max(1);
        let nr = liste.len().div_ceil(par_rangee).max(1);
        let mut rangees = Vec::new();
        for r in 0..nr {
            let membres: Vec<usize> = liste
                .iter()
                .enumerate()
                .filter(|(k, _)| k % nr == r)
                .map(|(_, i)| *i)
                .collect();
            let xs: Vec<f32> = membres
                .iter()
                .map(|&i| m.pos(p.jalons[i].date.clamp(d0, d1)))
                .collect();
            let pos = etaler(&xs, cw, lo, hi);
            rangees.push(membres.into_iter().zip(pos).collect());
        }
        plans.push(Cote { cw, rangees });
    }
    // Contenu et hauteur de chaque rangée.
    let mut contenus: std::collections::HashMap<
        usize,
        (String, Vec<String>, Vec<String>, bool, f32),
    > = Default::default();
    let mut hauteurs: [Vec<f32>; 2] = [Vec::new(), Vec::new()];
    for (c, plan) in plans.iter().enumerate() {
        for r in &plan.rangees {
            let mut h: f32 = 0.0;
            for &(i, _) in r {
                let ct = contenu(p, &p.jalons[i], plan.cw);
                h = h.max(ct.4);
                contenus.insert(i, ct);
            }
            hauteurs[c].push(h);
        }
    }
    const GAP: f32 = 10.0;
    let dessus: f32 =
        hauteurs[0].iter().sum::<f32>() + GAP * hauteurs[0].len().saturating_sub(1) as f32;
    let a_dessus = !cotes[0].is_empty();
    m.axe = top + if a_dessus { dessus + TIGE } else { 6.0 } + e / 2.0;
    // Sous l'axe : graduations, rangées de périodes, puis les étiquettes du dessous.
    let sous_axe = m.axe + e / 2.0;
    let grad_bas = sous_axe + GRAD_H;
    m.zone_axe = R {
        x: 0.0,
        y: m.axe - e / 2.0 - 6.0,
        w,
        h: grad_bas - (m.axe - e / 2.0 - 6.0),
    };
    let rangees = nb_rangees(p);
    let dans_bande = p.style == Style::Bande;
    let hors = if dans_bande {
        rangees.saturating_sub(1)
    } else {
        rangees
    };
    let mut y_rang = grad_bas + 2.0;
    for (k, q) in p.periodes.iter().enumerate() {
        let (a, b) = (q.debut.min(q.fin).max(d0), q.debut.max(q.fin).min(d1));
        if !(b > a) {
            continue;
        }
        let (xa, xb) = (m.pos(a), m.pos(b));
        let r = if dans_bande && q.rangee == 0 {
            R {
                x: xa,
                y: m.axe - e / 2.0,
                w: xb - xa,
                h: e,
            }
        } else {
            let k2 = if dans_bande {
                q.rangee as usize - 1
            } else {
                q.rangee as usize
            };
            R {
                x: xa,
                y: y_rang + k2 as f32 * (RANG_H + RANG_GAP),
                w: xb - xa,
                h: RANG_H,
            }
        };
        m.bandes.push(Bande {
            idx: k,
            r,
            texte: q.nom.clone(),
            legende: None,
        });
    }
    if hors > 0 {
        y_rang += hors as f32 * (RANG_H + RANG_GAP) - RANG_GAP;
    }
    let fin_axe = if hors > 0 { y_rang } else { grad_bas };
    let fin_axe = placer_legendes(&mut m, fin_axe);
    m.zone_axe.h = fin_axe - m.zone_axe.y;
    let dessous_y0 = fin_axe + TIGE;
    // Positions finales ; la tige monte droit jusqu'au coude, puis rejoint l'étiquette.
    let mut bas = fin_axe;
    for (c, plan) in plans.iter().enumerate() {
        for (niveau, r) in plan.rangees.iter().enumerate() {
            for &(i, x0) in r {
                let (date, titre, texte, vignette, h) = contenus.remove(&i).unwrap_or_default();
                let x = m.pos(p.jalons[i].date.clamp(d0, d1));
                let y = if c == 0 {
                    let mut b = m.axe - e / 2.0 - TIGE;
                    for k in 0..niveau {
                        b -= hauteurs[0][k] + GAP;
                    }
                    b - h
                } else {
                    let mut t = dessous_y0;
                    for k in 0..niveau {
                        t += hauteurs[1][k] + GAP;
                    }
                    t
                };
                let rect = R {
                    x: x0,
                    y,
                    w: plan.cw,
                    h,
                };
                bas = bas.max(y + h);
                let point = [x, m.axe];
                let ax = x.clamp(x0 + 12.0, x0 + plan.cw - 12.0);
                let tige = if c == 0 {
                    let coude = m.axe - e / 2.0 - 6.0;
                    vec![point, [x, coude], [ax, y + h]]
                } else {
                    let coude = fin_axe + 6.0;
                    vec![point, [x, coude], [ax, y]]
                };
                m.etiquettes.push(Etiquette {
                    idx: i,
                    r: rect,
                    point,
                    tige,
                    date,
                    titre,
                    texte,
                    vignette,
                });
            }
        }
    }
    m.h = bas + PAD;
    m.traits = traits(p, &m);
    m
}

fn verticale(p: &FriseProps, w: f32) -> Mise {
    let (d0, d1) = p.bornes();
    let titre = titre_rect(p, w);
    let top = titre.map(|t| t.y + t.h + 16.0).unwrap_or(PAD + 4.0);
    let e = epaisseur(p.style);
    let rangees = nb_rangees(p);
    let dans_bande = p.style == Style::Bande;
    let hors = if dans_bande {
        rangees.saturating_sub(1)
    } else {
        rangees
    };
    // À gauche de l'axe : libellés des graduations ; à droite : colonnes des périodes.
    const LIB: f32 = 78.0;
    let col_droite = e / 2.0 + 8.0 + hors as f32 * (RANG_H + RANG_GAP);
    let axe = ((w + LIB - col_droite) / 2.0)
        .min(w - PAD - col_droite - 40.0)
        .max(PAD + LIB + 40.0);
    let cw_g = (axe - e / 2.0 - LIB - PAD).max(60.0);
    let cw_d = (w - PAD - (axe + col_droite + 18.0)).max(60.0);
    let cw = cw_g.min(cw_d).min(240.0);
    let fleche = if p.style == Style::Fine { 10.0 } else { 16.0 };
    let mut longueur = (w * 1.1).max(420.0);
    let mut m = Mise {
        w,
        h: 0.0,
        vertical: true,
        axe,
        epaisseur: e,
        a0: top,
        a1: top + longueur,
        d0,
        d1,
        titre,
        etiquettes: Vec::new(),
        bandes: Vec::new(),
        traits: Vec::new(),
        zone_axe: R::default(),
    };
    let contenus: Vec<(usize, (String, Vec<String>, Vec<String>, bool, f32))> = ordre(p)
        .into_iter()
        .map(|i| (i, contenu(p, &p.jalons[i], cw)))
        .collect();
    for _ in 0..8 {
        m.a1 = top + longueur;
        m.etiquettes.clear();
        let mut bas = [f32::MIN, f32::MIN];
        let mut deborde: f32 = 0.0;
        for (n, (i, c)) in contenus.iter().enumerate() {
            let j = &p.jalons[*i];
            let y = m.pos(j.date.clamp(d0, d1));
            let cote = n % 2;
            let h = c.4;
            let ty = (y - h / 2.0).max(bas[cote] + 10.0).max(top - 8.0);
            bas[cote] = ty + h;
            let (x, bord) = if cote == 0 {
                (axe - e / 2.0 - LIB - cw, axe - e / 2.0 - LIB)
            } else {
                (axe + col_droite + 18.0, axe + col_droite + 18.0)
            };
            let r = R { x, y: ty, w: cw, h };
            let yc = y.clamp(ty + 10.0, ty + h - 10.0);
            let coude = if cote == 0 {
                axe - e / 2.0 - 10.0
            } else {
                axe + e / 2.0 + 10.0
            };
            let tige = vec![[axe, y], [coude, y], [bord, yc]];
            deborde = deborde.max(ty + h - (m.a1 + 4.0));
            m.etiquettes.push(Etiquette {
                idx: *i,
                r,
                point: [axe, y],
                tige,
                date: c.0.clone(),
                titre: c.1.clone(),
                texte: c.2.clone(),
                vignette: c.3,
            });
        }
        if deborde <= 0.5 {
            break;
        }
        longueur += deborde * 1.15 + 10.0;
    }
    m.zone_axe = R {
        x: axe - e / 2.0 - LIB + 4.0,
        y: m.a0 - 6.0,
        w: LIB - 4.0 + col_droite + e / 2.0 + 6.0,
        h: m.a1 - m.a0 + fleche + 10.0,
    };
    for (k, q) in p.periodes.iter().enumerate() {
        let (a, b) = (q.debut.min(q.fin).max(d0), q.debut.max(q.fin).min(d1));
        if !(b > a) {
            continue;
        }
        let (ya, yb) = (m.pos(a), m.pos(b));
        let r = if dans_bande && q.rangee == 0 {
            R {
                x: axe - e / 2.0,
                y: ya,
                w: e,
                h: yb - ya,
            }
        } else {
            let k2 = if dans_bande {
                q.rangee as usize - 1
            } else {
                q.rangee as usize
            };
            R {
                x: axe + e / 2.0 + 8.0 + k2 as f32 * (RANG_H + RANG_GAP),
                y: ya,
                w: RANG_H,
                h: yb - ya,
            }
        };
        m.bandes.push(Bande {
            idx: k,
            r,
            texte: q.nom.clone(),
            legende: None,
        });
    }
    let bas_cartes = m
        .etiquettes
        .iter()
        .map(|c| c.r.y + c.r.h)
        .fold(0.0, f32::max);
    let bas = (m.a1 + fleche + 8.0).max(bas_cartes);
    m.h = placer_legendes(&mut m, bas) + PAD;
    m.traits = traits(p, &m);
    m
}

// ---------------------------------------------------------------------------------------------
// Dessin SVG
// ---------------------------------------------------------------------------------------------

const ENCRE: &str = "#1A1512";
const ENCRE2: &str = "#635E5A";
const FOND: &str = "#F8F4EC";
const POLICE: &str = "Montserrat";
const TITRES: &str = "Funnel Display";

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Texte échappé, avec les « ᵉ » et « ʳ » en vrais exposants.
fn texte_svg(s: &str) -> String {
    let mut o = String::new();
    let mut sup = String::new();
    let flush = |o: &mut String, sup: &mut String| {
        if !sup.is_empty() {
            let _ = write!(
                o,
                r#"<tspan baseline-shift="super" font-size="68%">{}</tspan>"#,
                esc(sup)
            );
            sup.clear();
        }
    };
    for c in s.chars() {
        match c {
            'ᵉ' => sup.push('e'),
            'ʳ' => sup.push('r'),
            'ᵈ' => sup.push('d'),
            _ => {
                flush(&mut o, &mut sup);
                o.push_str(&esc(&c.to_string()));
            }
        }
    }
    flush(&mut o, &mut sup);
    o
}

fn hex(c: Rgba) -> String {
    format!("#{:02X}{:02X}{:02X}", c.0[0], c.0[1], c.0[2])
}

/// Couleur lisible pour écrire une date sur fond blanc (les teintes claires sont foncées).
pub fn encre_de(c: Rgba) -> Rgba {
    if c.luminance() > 0.35 {
        let k = |v: u8| (v as f32 * 0.6) as u8;
        Rgba::rgb(k(c.0[0]), k(c.0[1]), k(c.0[2]))
    } else {
        c
    }
}

fn texte(
    s: &mut String,
    x: f32,
    y: f32,
    taille: f32,
    poids: u16,
    couleur: &str,
    ancre: &str,
    contenu: &str,
) {
    let _ = write!(
        s,
        r#"<text x="{x:.1}" y="{y:.1}" font-family="{POLICE}" font-size="{taille}" font-weight="{poids}" fill="{couleur}" text-anchor="{ancre}">{}</text>"#,
        texte_svg(contenu)
    );
}

/// La frise en SVG autonome, `w` × `h`. `uid` rend les identifiants uniques dans une page.
pub fn svg(
    p: &FriseProps,
    w: f32,
    h: f32,
    uid: u64,
    images: &BTreeMap<String, Arc<ImageData>>,
) -> String {
    let mut s = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w:.1}" height="{h:.1}" viewBox="0 0 {w:.1} {h:.1}">"#
    );
    body(&mut s, p, w, h, uid, images);
    s.push_str("</svg>");
    s
}

/// Le dessin (sans la balise `<svg>`), mis à l'échelle si le cadre n'a pas la hauteur naturelle.
pub fn body(
    s: &mut String,
    p: &FriseProps,
    w: f32,
    h: f32,
    uid: u64,
    images: &BTreeMap<String, Arc<ImageData>>,
) {
    let (m, k) = composition(p, w);
    let _ = write!(s, r#"<g transform="scale({k})">"#);
    let _ = write!(
        s,
        r##"<rect x="0.5" y="0.5" width="{:.1}" height="{:.1}" rx="16" fill="{FOND}" stroke="#1A1512" stroke-opacity="0.08"/>"##,
        m.w - 1.0,
        h / k - 1.0
    );
    dessin(s, p, &m, uid, images);
    s.push_str("</g>");
}

fn dessin(
    s: &mut String,
    p: &FriseProps,
    m: &Mise,
    uid: u64,
    images: &BTreeMap<String, Arc<ImageData>>,
) {
    let e = m.epaisseur;
    let v = m.vertical;
    // Tiges (sous tout le reste).
    for c in &m.etiquettes {
        let j = &p.jalons[c.idx];
        let pts: Vec<String> = c
            .tige
            .iter()
            .map(|q| format!("{:.1},{:.1}", q[0], q[1]))
            .collect();
        let _ = write!(
            s,
            r#"<polyline points="{}" fill="none" stroke="{}" stroke-opacity="0.55" stroke-width="1.5" stroke-linejoin="round"/>"#,
            pts.join(" "),
            hex(j.couleur)
        );
    }
    // L'axe.
    let (a0, a1) = (m.a0 - 8.0, m.a1);
    let ax = m.axe;
    match p.style {
        Style::Fleche | Style::Fine => {
            let (lw, op, tete) = if p.style == Style::Fleche {
                (4.0, 1.0, 16.0)
            } else {
                (1.6, 0.7, 10.0)
            };
            let (x1, y1, x2, y2) = if v {
                (ax, a0, ax, a1)
            } else {
                (a0, ax, a1, ax)
            };
            let _ = write!(
                s,
                r#"<line x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{ENCRE}" stroke-opacity="{op}" stroke-width="{lw}" stroke-linecap="round"/>"#
            );
            let lg = tete * 0.62;
            let d = if v {
                format!(
                    "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z",
                    ax - lg,
                    a1 - 2.0,
                    ax + lg,
                    a1 - 2.0,
                    ax,
                    a1 + tete
                )
            } else {
                format!(
                    "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z",
                    a1 - 2.0,
                    ax - lg,
                    a1 - 2.0,
                    ax + lg,
                    a1 + tete,
                    ax
                )
            };
            let _ = write!(
                s,
                r#"<path d="{d}" fill="{ENCRE}" fill-opacity="{op}" stroke="{ENCRE}" stroke-opacity="{op}" stroke-width="1" stroke-linejoin="round"/>"#
            );
        }
        Style::Bande => {
            let r = e / 2.0;
            let d = if v {
                format!(
                    "M{:.1} {:.1}A{r} {r} 0 0 1 {:.1} {:.1}V{:.1}L{:.1} {:.1}L{:.1} {:.1}Z",
                    ax - r,
                    a0 + r,
                    ax + r,
                    a0 + r,
                    a1,
                    ax,
                    a1 + 14.0,
                    ax - r,
                    a1
                )
            } else {
                format!(
                    "M{:.1} {:.1}A{r} {r} 0 0 0 {:.1} {:.1}H{:.1}L{:.1} {:.1}L{:.1} {:.1}Z",
                    a0 + r,
                    ax - r,
                    a0 + r,
                    ax + r,
                    a1,
                    a1 + 14.0,
                    ax,
                    a1,
                    ax - r
                )
            };
            let _ = write!(s, r##"<path d="{d}" fill="#1A1512" fill-opacity="0.07"/>"##);
        }
    }
    // Les traits de rappel passent sous les autres périodes.
    for b in &m.bandes {
        let Some(l) = &b.legende else { continue };
        let c = hex(p.periodes[b.idx].couleur);
        if !v {
            let _ = write!(
                s,
                r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{c}" stroke-width="1.4"/>"#,
                b.r.x + b.r.w / 2.,
                b.r.y + b.r.h / 2.,
                l.x + l.w / 2.,
                l.y
            );
        }
    }
    // Périodes.
    for b in &m.bandes {
        let q = &p.periodes[b.idx];
        let r = b.r;
        let rx = (r.w.min(r.h) / 2.0).min(11.0);
        let _ = write!(
            s,
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rx:.1}" fill="{}"/>"#,
            r.x,
            r.y,
            r.w.max(0.5),
            r.h.max(0.5),
            hex(q.couleur)
        );
        if !b.texte.is_empty() {
            let col = if q.couleur.luminance() > 0.45 {
                ENCRE
            } else {
                "#FFFFFF"
            };
            let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            if let Some(l) = &b.legende {
                let couleur = hex(q.couleur);
                let _ = write!(
                    s,
                    r#"<rect x="{}" y="{}" width="{}" height="{}" rx="6" fill="{FOND}" stroke="{couleur}" stroke-width="1.2"/>"#,
                    l.x, l.y, l.w, l.h
                );
                let caption = if v {
                    format!("{} · {}–{}", b.texte, q.debut, q.fin)
                } else {
                    b.texte.clone()
                };
                let caption = tronquer(&caption, 10.5, true, l.w - 8.);
                texte(
                    s,
                    l.x + l.w / 2.,
                    l.y + 13.8,
                    10.5,
                    700,
                    ENCRE,
                    "middle",
                    &caption,
                );
            } else if v {
                let _ = write!(
                    s,
                    r#"<text x="{cx:.1}" y="{:.1}" transform="rotate(-90 {cx:.1} {cy:.1})" font-family="{POLICE}" font-size="10.5" font-weight="700" fill="{col}" text-anchor="middle">{}</text>"#,
                    cy + 3.8,
                    texte_svg(&b.texte)
                );
            } else {
                texte(s, cx, cy + 3.8, 10.5, 700, col, "middle", &b.texte);
            }
        }
    }
    // Graduations.
    for t in &m.traits {
        if t.pos.is_finite() {
            let (t0, t1) = match p.style {
                Style::Bande => (e / 2.0, e / 2.0 + 5.0),
                Style::Fleche => (-5.0, 5.0),
                Style::Fine => (-3.5, 3.5),
            };
            let (x1, y1, x2, y2) = if v {
                (ax - t1, t.pos, ax - t0, t.pos)
            } else {
                (t.pos, ax + t0, t.pos, ax + t1)
            };
            let x1b = if v && p.style == Style::Bande {
                ax - e / 2.0 - 5.0
            } else {
                x1
            };
            let x2b = if v && p.style == Style::Bande {
                ax - e / 2.0
            } else {
                x2
            };
            let _ = write!(
                s,
                r#"<line x1="{x1b:.1}" y1="{y1:.1}" x2="{x2b:.1}" y2="{y2:.1}" stroke="{ENCRE}" stroke-opacity="0.6" stroke-width="1.2"/>"#
            );
        }
        if !t.libelle.is_empty() && t.pos_libelle.is_finite() {
            if v {
                texte(
                    s,
                    ax - e / 2.0 - 10.0,
                    t.pos_libelle + 3.6,
                    10.5,
                    500,
                    ENCRE2,
                    "end",
                    &t.libelle,
                );
            } else {
                texte(
                    s,
                    t.pos_libelle,
                    ax + e / 2.0 + 15.0,
                    10.5,
                    500,
                    ENCRE2,
                    "middle",
                    &t.libelle,
                );
            }
        }
    }
    // Points des jalons sur l'axe.
    for c in &m.etiquettes {
        let j = &p.jalons[c.idx];
        let _ = write!(
            s,
            r##"<circle cx="{:.1}" cy="{:.1}" r="6" fill="{}" stroke="#FFFFFF" stroke-width="2.5"/>"##,
            c.point[0],
            c.point[1],
            hex(j.couleur)
        );
    }
    // Étiquettes.
    for (n, c) in m.etiquettes.iter().enumerate() {
        let j = &p.jalons[c.idx];
        let r = c.r;
        let _ = write!(
            s,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="12" fill="#FFFFFF" stroke="#1A1512" stroke-opacity="0.08"/>"##,
            r.x, r.y, r.w, r.h
        );
        let mut tx = r.x + CP;
        if c.vignette {
            let (cx, cy) = (r.x + CP + THUMB / 2.0, r.y + CP + THUMB / 2.0);
            let img = j.image.as_ref().and_then(|id| images.get(id));
            if let Some(data) = img {
                let id = format!("frise-{uid}-v{n}");
                let _ = write!(
                    s,
                    r#"<clipPath id="{id}"><circle cx="{cx:.1}" cy="{cy:.1}" r="{:.1}"/></clipPath><image x="{:.1}" y="{:.1}" width="{THUMB}" height="{THUMB}" preserveAspectRatio="xMidYMid slice" clip-path="url(#{id})" xlink:href="data:{};base64,{}"/>"#,
                    THUMB / 2.0,
                    cx - THUMB / 2.0,
                    cy - THUMB / 2.0,
                    esc(&data.mime),
                    data.data
                );
                let _ = write!(
                    s,
                    r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{:.1}" fill="none" stroke="{}" stroke-width="2"/>"##,
                    THUMB / 2.0,
                    hex(j.couleur)
                );
            } else if let Some(sym) = j.icone {
                let _ = write!(
                    s,
                    r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="{:.1}" fill="{}" fill-opacity="0.14"/>"#,
                    THUMB / 2.0,
                    hex(j.couleur)
                );
                crate::carte::symbol_svg(s, sym, cx, cy, j.couleur);
            } else {
                let _ = write!(
                    s,
                    r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="{:.1}" fill="{}" fill-opacity="0.14"/>"#,
                    THUMB / 2.0,
                    hex(j.couleur)
                );
            }
            tx += THUMB + 8.0;
        }
        let mut y = r.y + CP;
        texte(
            s,
            tx,
            y + DATE_S * 0.98,
            DATE_S,
            800,
            &hex(encre_de(j.couleur)),
            "start",
            &c.date,
        );
        y += DATE_S * 1.3;
        for l in &c.titre {
            texte(s, tx, y + TITRE_S * 0.98, TITRE_S, 700, ENCRE, "start", l);
            y += TITRE_S * 1.3;
        }
        if !c.texte.is_empty() {
            y += 3.0;
            for l in &c.texte {
                texte(s, tx, y + TEXTE_S * 0.98, TEXTE_S, 400, ENCRE2, "start", l);
                y += TEXTE_S * 1.35;
            }
        }
    }
    // Titre dans sa pastille.
    if let Some(t) = m.titre {
        let _ = write!(
            s,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" fill="#FFFFFF" stroke="#1A1512" stroke-opacity="0.08"/>"##,
            t.x,
            t.y,
            t.w,
            t.h,
            t.h / 2.0
        );
        let titre = tronquer(&p.titre, 16.0, true, t.w - 30.0);
        let _ = write!(
            s,
            r#"<text x="{:.1}" y="{:.1}" font-family="{TITRES}" font-size="16" font-weight="700" fill="{ENCRE}">{}</text>"#,
            t.x + 15.0,
            t.y + t.h / 2.0 + 5.5,
            texte_svg(&titre)
        );
    }
}

/// Image de la frise (fond transparent hors des coins arrondis), `px` pour le plus grand côté.
pub fn rasterize(
    p: &FriseProps,
    w: f32,
    h: f32,
    px: u32,
    images: &BTreeMap<String, Arc<ImageData>>,
) -> Option<egui::ColorImage> {
    crate::art::rasterize_with_fonts(&svg(p, w, h, 0, images), px)
}

// ---------------------------------------------------------------------------------------------
// Modèles
// ---------------------------------------------------------------------------------------------

/// Les modèles prêts : (identifiant pour [`modele`], libellé).
pub const MODELES: &[(&str, &str)] = &[
    ("histoire", "Grandes périodes de l'histoire"),
    ("revolution", "Révolution française"),
    ("xxe", "XXᵉ siècle"),
    ("geologie", "Ères géologiques"),
];

fn jalon(date: f64, titre: &str, texte: &str, couleur: u32, icone: Option<Symbol>) -> Jalon {
    Jalon {
        date,
        titre: titre.into(),
        texte: texte.into(),
        couleur: Rgba::hex(couleur),
        icone,
        image: None,
    }
}

fn periode(debut: f64, fin: f64, nom: &str, couleur: u32, rangee: u8) -> Periode {
    Periode {
        debut,
        fin,
        nom: nom.into(),
        couleur: Rgba::hex(couleur),
        rangee,
    }
}

/// Une frise d'exemple, ou `None` si l'identifiant est inconnu (voir [`MODELES`]).
pub fn modele(id: &str) -> Option<FriseProps> {
    let p = match id {
        "histoire" => FriseProps {
            largeur_reference: LARGEUR,
            titre: "Les grandes périodes de l'histoire".into(),
            debut: -5000.0,
            fin: 2100.0,
            unite: Unite::Annee,
            style: Style::Bande,
            orientation: Orientation::Horizontale,
            periodes: vec![
                periode(-5000.0, -3300.0, "Préhistoire", 0xC9A27E, 0),
                periode(-3300.0, 476.0, "Antiquité", 0xFFB547, 0),
                periode(476.0, 1492.0, "Moyen Âge", 0x6EC1E4, 0),
                periode(1492.0, 1789.0, "Temps modernes", 0x7ED957, 0),
                periode(1789.0, 2100.0, "Époque contemporaine", 0xFF6A1A, 0),
            ],
            jalons: vec![
                jalon(
                    -3300.0,
                    "Invention de l'écriture",
                    "En Mésopotamie",
                    0xC24A0A,
                    Some(Symbol::Universite),
                ),
                jalon(
                    476.0,
                    "Chute de l'Empire romain d'Occident",
                    "",
                    0x2F7FD8,
                    Some(Symbol::Defaite),
                ),
                jalon(
                    1492.0,
                    "Christophe Colomb en Amérique",
                    "",
                    0x2E7D32,
                    Some(Symbol::Flotte),
                ),
                jalon(
                    1789.0,
                    "Révolution française",
                    "",
                    0xE5484D,
                    Some(Symbol::Revolte),
                ),
            ],
        },
        "revolution" => FriseProps {
            largeur_reference: LARGEUR,
            titre: "La Révolution française".into(),
            debut: 1789.0,
            fin: 1800.0,
            unite: Unite::Annee,
            style: Style::Fleche,
            orientation: Orientation::Horizontale,
            periodes: vec![
                periode(1789.0, 1792.6, "Monarchie constitutionnelle", 0x6EC1E4, 0),
                periode(1792.7, 1795.8, "Convention", 0xFF6A1A, 0),
                periode(1795.8, 1799.85, "Directoire", 0xFFB547, 0),
                periode(1799.85, 1800.0, "Consulat", 0x8B5CF6, 0),
                periode(1793.7, 1794.6, "Terreur", 0xE5484D, 1),
            ],
            jalons: vec![
                jalon(
                    1789.35,
                    "États généraux",
                    "5 mai 1789",
                    0x1A1512,
                    Some(Symbol::Palais),
                ),
                jalon(
                    1789.53,
                    "Prise de la Bastille",
                    "14 juillet 1789",
                    0xE5484D,
                    Some(Symbol::Revolte),
                ),
                jalon(
                    1789.65,
                    "Déclaration des droits de l'homme",
                    "26 août 1789",
                    0x2F7FD8,
                    Some(Symbol::Traite),
                ),
                jalon(
                    1792.72,
                    "Proclamation de la République",
                    "21 septembre 1792",
                    0xFF6A1A,
                    Some(Symbol::Drapeau),
                ),
                jalon(
                    1793.06,
                    "Exécution de Louis XVI",
                    "21 janvier 1793",
                    0x1A1512,
                    None,
                ),
                jalon(
                    1799.86,
                    "Coup d'État de Bonaparte",
                    "18 brumaire an VIII",
                    0x8B5CF6,
                    Some(Symbol::Armee),
                ),
            ],
        },
        "xxe" => FriseProps {
            largeur_reference: LARGEUR,
            titre: "Le XXᵉ siècle".into(),
            debut: 1900.0,
            fin: 2005.0,
            unite: Unite::Annee,
            style: Style::Fleche,
            orientation: Orientation::Horizontale,
            periodes: vec![
                periode(1914.0, 1918.0, "1ʳᵉ GM", 0xE5484D, 0),
                periode(1918.0, 1939.0, "Entre-deux-guerres", 0xFFB547, 0),
                periode(1939.0, 1945.0, "2ᵈᵉ GM", 0xE5484D, 0),
                periode(1947.0, 1991.0, "Guerre froide", 0x6EC1E4, 0),
                periode(1945.0, 1973.0, "Trente Glorieuses", 0x7ED957, 1),
            ],
            jalons: vec![
                jalon(
                    1917.0,
                    "Révolution russe",
                    "",
                    0xE5484D,
                    Some(Symbol::Revolte),
                ),
                jalon(
                    1929.0,
                    "Krach de Wall Street",
                    "Début de la crise",
                    0xC24A0A,
                    None,
                ),
                jalon(1933.0, "Hitler au pouvoir", "", 0x1A1512, None),
                jalon(
                    1945.0,
                    "Fin de la guerre, création de l'ONU",
                    "",
                    0x2F7FD8,
                    Some(Symbol::Traite),
                ),
                jalon(
                    1957.0,
                    "Traité de Rome",
                    "Naissance de la CEE",
                    0x2F7FD8,
                    Some(Symbol::Traite),
                ),
                jalon(
                    1969.0,
                    "Premiers pas sur la Lune",
                    "",
                    0x8B5CF6,
                    Some(Symbol::Etoile),
                ),
                jalon(
                    1989.0,
                    "Chute du mur de Berlin",
                    "",
                    0xFF6A1A,
                    Some(Symbol::Defaite),
                ),
                jalon(1991.0, "Fin de l'URSS", "", 0xE5484D, None),
            ],
        },
        "geologie" => FriseProps {
            largeur_reference: LARGEUR,
            titre: "Les ères géologiques".into(),
            debut: -600.0,
            fin: 0.0,
            unite: Unite::MillionsAnnees,
            style: Style::Bande,
            orientation: Orientation::Horizontale,
            periodes: vec![
                periode(-600.0, -541.0, "Précambrien", 0xC9A27E, 0),
                periode(-541.0, -252.0, "Paléozoïque", 0x7ED957, 0),
                periode(-252.0, -66.0, "Mésozoïque", 0x6EC1E4, 0),
                periode(-66.0, 0.0, "Cénozoïque", 0xFFB547, 0),
                periode(-541.0, -485.0, "Cambrien", 0xDDF5D0, 1),
                periode(-485.0, -443.0, "Ordovicien", 0xC6EBB4, 1),
                periode(-443.0, -419.0, "Silurien", 0xDDF5D0, 1),
                periode(-419.0, -359.0, "Dévonien", 0xC6EBB4, 1),
                periode(-359.0, -299.0, "Carbonifère", 0xDDF5D0, 1),
                periode(-299.0, -252.0, "Permien", 0xC6EBB4, 1),
                periode(-252.0, -201.0, "Trias", 0xD6F0FB, 1),
                periode(-201.0, -145.0, "Jurassique", 0xBFE5F5, 1),
                periode(-145.0, -66.0, "Crétacé", 0xD6F0FB, 1),
                periode(-66.0, -23.0, "Paléogène", 0xFFF1B8, 1),
                periode(-23.0, 0.0, "Néogène", 0xFFE08A, 1),
            ],
            jalons: vec![
                jalon(
                    -541.0,
                    "Explosion cambrienne",
                    "Les animaux se diversifient",
                    0x2E7D32,
                    None,
                ),
                jalon(
                    -252.0,
                    "Grande extinction du Permien",
                    "",
                    0xE5484D,
                    Some(Symbol::Volcan),
                ),
                jalon(
                    -66.0,
                    "Extinction des dinosaures",
                    "Chute d'une météorite",
                    0xE5484D,
                    Some(Symbol::Bombardement),
                ),
                jalon(
                    -0.3,
                    "Homo sapiens",
                    "300 000 ans",
                    0xC24A0A,
                    Some(Symbol::Population),
                ),
            ],
        },
        _ => return None,
    };
    Some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valide(svg: &str) {
        let opt = resvg::usvg::Options::default();
        if let Err(e) = resvg::usvg::Tree::from_str(svg, &opt, &resvg::usvg::Resolvers::default()) {
            panic!("SVG invalide : {e}\n{svg}");
        }
    }

    #[test]
    fn pas_ronds() {
        assert_eq!(pas_rond(0.7), 1.0);
        assert_eq!(pas_rond(1.3), 2.0);
        assert_eq!(pas_rond(3.0), 5.0);
        assert_eq!(pas_rond(7.0), 10.0);
        assert_eq!(pas_rond(130.0), 200.0);
        assert_eq!(pas_rond(4500.0), 5000.0);
        assert!((pas_rond(0.031) - 0.05).abs() < 1e-12);
        // Toujours de la forme 1, 2 ou 5 × 10ⁿ.
        for brut in [0.013, 0.4, 3.3, 17.0, 260.0, 9_999.0, 123_456.0] {
            let p = pas_rond(brut);
            let m = p / 10f64.powf(p.log10().floor());
            assert!(
                [1.0, 2.0, 5.0].iter().any(|x| (m - x).abs() < 1e-9),
                "{brut} → {p}"
            );
            assert!(p >= brut);
        }
    }

    #[test]
    fn graduations_regulieres() {
        let p = FriseProps {
            debut: 1700.0,
            fin: 2000.0,
            ..Default::default()
        };
        let g = graduations(&p, 700.0);
        let pas = g[1].date - g[0].date;
        assert!(pas == 50.0 || pas == 20.0 || pas == 100.0, "pas {pas}");
        assert_eq!(g[0].date, 1700.0);
        assert_eq!(g.last().unwrap().date, 2000.0);
        assert!(g
            .windows(2)
            .all(|w| ((w[1].date - w[0].date) - pas).abs() < 1e-9));
        // Bornes non rondes : la première graduation est le premier multiple du pas.
        let p = FriseProps {
            debut: -5000.0,
            fin: 2100.0,
            ..Default::default()
        };
        let g = graduations(&p, 900.0);
        assert!(g.iter().all(|x| (x.date / 1000.0).fract() == 0.0), "{g:?}");
        assert_eq!(g[0].libelle, "5000 av. J.-C.");
        // Ères géologiques.
        let p = modele("geologie").unwrap();
        let g = graduations(&p, 800.0);
        assert_eq!(g.last().unwrap().libelle, "0 Ma");
        assert!(g.iter().any(|x| x.libelle == "100 Ma"));
    }

    #[test]
    fn libelles_des_dates() {
        assert_eq!(libelle_annee(-500.0), "500 av. J.-C.");
        assert_eq!(libelle_annee(1789.0), "1789");
        assert_eq!(libelle_annee(-3300.0), "3300 av. J.-C.");
        assert_eq!(libelle_annee(-12000.0), "12\u{A0}000 av. J.-C.");
        assert_eq!(libelle_siecle(1700.0), "XVIIIᵉ s.");
        assert_eq!(libelle_siecle(0.0), "Iᵉʳ s.");
        assert_eq!(libelle_siecle(-500.0), "Vᵉ s. av. J.-C.");
        assert_eq!(libelle_ma(-66.0), "66 Ma");
        assert_eq!(libelle_ma(-2.6), "2,6 Ma");
        assert_eq!(libelle_ma(-541.0), "541 Ma");
        assert_eq!(romain(1999), "MCMXCIX");
        // Siècles : le nom au milieu de chaque siècle.
        let p = FriseProps {
            debut: 1500.0,
            fin: 1900.0,
            unite: Unite::Siecle,
            ..Default::default()
        };
        let g = graduations(&p, 600.0);
        assert!(
            g.iter()
                .any(|x| x.libelle == "XVIᵉ s." && x.date_libelle == 1550.0),
            "{g:?}"
        );
        assert!(g
            .iter()
            .any(|x| x.libelle == "XVIIIᵉ s." && x.date_libelle == 1750.0));
    }

    fn sans_chevauchement(p: &FriseProps, w: f32) {
        let m = mise_en_page(p, w);
        let e = &m.etiquettes;
        assert_eq!(e.len(), p.jalons.len());
        for (i, a) in e.iter().enumerate() {
            assert!(
                a.r.x >= 0.0 && a.r.x + a.r.w <= w + 0.5,
                "{} sort du cadre",
                p.jalons[a.idx].titre
            );
            assert!(
                a.r.y >= 0.0 && a.r.y + a.r.h <= m.h,
                "{} sort du cadre",
                p.jalons[a.idx].titre
            );
            assert!(
                !a.r.inter(&m.zone_axe),
                "{} couvre l'axe",
                p.jalons[a.idx].titre
            );
            if let Some(t) = m.titre {
                assert!(!a.r.inter(&t), "{} couvre le titre", p.jalons[a.idx].titre);
            }
            for b in e.iter().skip(i + 1) {
                assert!(
                    !a.r.inter(&b.r),
                    "{} et {} se chevauchent ({w} px)",
                    p.jalons[a.idx].titre,
                    p.jalons[b.idx].titre
                );
            }
            // Aucune tige ne traverse une autre étiquette.
            for b in e.iter() {
                if b.idx == a.idx {
                    continue;
                }
                let inner = R {
                    x: b.r.x + 0.5,
                    y: b.r.y + 0.5,
                    w: b.r.w - 1.0,
                    h: b.r.h - 1.0,
                };
                for seg in a.tige.windows(2) {
                    for k in 0..=40 {
                        let t = k as f32 / 40.0;
                        let (x, y) = (
                            seg[0][0] + (seg[1][0] - seg[0][0]) * t,
                            seg[0][1] + (seg[1][1] - seg[0][1]) * t,
                        );
                        assert!(
                            !inner.contient(x, y),
                            "la tige de {} traverse {} ({w} px)",
                            p.jalons[a.idx].titre,
                            p.jalons[b.idx].titre
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn etalement() {
        // Trois étiquettes qui se disputent la même place : elles s'écartent autour du centre.
        let v = etaler(&[300.0, 302.0, 304.0], 100.0, 0.0, 1000.0);
        assert!(
            v.windows(2).all(|w| w[1] - w[0] >= 100.0 + GAP_H - 0.01),
            "{v:?}"
        );
        let centre = (v[0] + v[2] + 100.0) / 2.0;
        assert!((centre - 302.0).abs() < 1.0, "{v:?}");
        // Contre un bord : on reste dans le cadre.
        let v = etaler(&[5.0, 6.0], 100.0, 10.0, 500.0);
        assert_eq!(v[0], 10.0);
        let v = etaler(&[495.0, 499.0], 100.0, 10.0, 500.0);
        assert!(v[1] + 100.0 <= 500.01);
        // Loin les unes des autres : chacune au-dessus de sa date.
        let v = etaler(&[100.0, 600.0], 100.0, 0.0, 1000.0);
        assert_eq!(v, vec![50.0, 550.0]);
    }

    #[test]
    fn jalons_sans_chevauchement() {
        for (id, _) in MODELES {
            let mut p = modele(id).unwrap();
            for w in [420.0, 700.0, 1000.0] {
                p.orientation = Orientation::Horizontale;
                sans_chevauchement(&p, w);
                p.orientation = Orientation::Verticale;
                sans_chevauchement(&p, w);
            }
        }
        // Beaucoup de jalons très proches.
        let mut p = FriseProps {
            debut: 1900.0,
            fin: 1910.0,
            ..Default::default()
        };
        for i in 0..10 {
            p.jalons.push(jalon(
                1900.0 + i as f64 * 0.3,
                &format!("Événement numéro {i} assez long"),
                "Un petit texte",
                0xFF6A1A,
                None,
            ));
        }
        sans_chevauchement(&p, 600.0);
        p.orientation = Orientation::Verticale;
        sans_chevauchement(&p, 600.0);
    }

    #[test]
    fn svg_bien_forme() {
        let mut images = BTreeMap::new();
        // Un PNG 1×1.
        images.insert(
            "img1".to_string(),
            Arc::new(ImageData { mime: "image/png".into(), data: "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==".into() }),
        );
        for (id, _) in MODELES {
            let mut p = modele(id).unwrap();
            p.jalons[0].image = Some("img1".into());
            p.titre.push_str(" & <compagnie>");
            for o in [Orientation::Horizontale, Orientation::Verticale] {
                for st in Style::ALL {
                    p.orientation = o;
                    p.style = st;
                    let h = hauteur(&p, 760.0);
                    let s = svg(&p, 760.0, h, 7, &images);
                    valide(&s);
                    // Pas d'attribut en double dans une balise.
                    for tag in s.split('<').skip(1) {
                        let head = tag.split('>').next().unwrap_or("");
                        let mut seen = std::collections::HashSet::new();
                        for attr in head.split_whitespace().skip(1) {
                            if let Some((k, _)) = attr.split_once('=') {
                                assert!(
                                    seen.insert(k.to_string()),
                                    "attribut {k} en double dans <{head}>"
                                );
                            }
                        }
                    }
                }
            }
        }
        // Frise vide et bornes absurdes : aucun NaN.
        let p = FriseProps {
            debut: f64::NAN,
            fin: 3.0,
            ..Default::default()
        };
        let s = svg(&p, 300.0, hauteur(&p, 300.0), 0, &BTreeMap::new());
        assert!(!s.contains("NaN"));
        valide(&s);
    }

    #[test]
    fn graduations_aux_bords_dans_le_cadre() {
        let mut p = modele("histoire").unwrap();
        p.largeur_reference = 1011.; // modèle A4 paysage
        for w in [320., 680., 1011.] {
            let (m, k) = composition(&p, w);
            let premier = &m.traits[0];
            assert_eq!(premier.libelle, "5000 av. J.-C.");
            assert_eq!(premier.pos, m.pos(-5000.));
            let mut fin = 0.;
            for t in m.traits.iter().filter(|t| !t.libelle.is_empty()) {
                let demi = largeur_texte(&t.libelle, 10.5, false) * 0.5;
                assert!((t.pos_libelle - demi) * k >= fin);
                fin = (t.pos_libelle + demi) * k;
                assert!(fin <= w);
            }
        }
    }

    #[test]
    fn date_au_clic() {
        let p = FriseProps {
            debut: 1000.0,
            fin: 2000.0,
            ..Default::default()
        };
        let m = mise_en_page(&p, 600.0);
        let x = m.pos(1500.0);
        assert!((m.date_at(x, m.axe) - 1500.0).abs() < 0.5);
        assert_eq!(m.date_at(-50.0, 0.0), 1000.0);
    }

    #[test]
    fn aller_retour_serde() {
        for (id, _) in MODELES {
            let p = modele(id).unwrap();
            let json = serde_json::to_string(&p).unwrap();
            let back: FriseProps = serde_json::from_str(&json).unwrap();
            assert_eq!(p, back);
        }
    }
}

#[test]
fn guerres_mondiales_restant_lisibles() {
    let mut p = modele("xxe").unwrap();
    for orientation in [Orientation::Horizontale, Orientation::Verticale] {
        p.orientation = orientation;
        for w in [320., 540., 680., 1100.] {
            let m = mise_en_page(&p, w);
            let result = svg(&p, w, m.h, 33, &Default::default());
            for idx in [0, 2] {
                let period = &p.periodes[idx];
                assert!(
                    result.contains(&texte_svg(&period.nom)),
                    "{w} / {}",
                    period.nom
                );
                let b = m.bandes.iter().find(|b| b.idx == idx).unwrap();
                let distance = m.pos(period.fin) - m.pos(period.debut);
                assert!((distance - if m.vertical { b.r.h } else { b.r.w }).abs() < 0.1);
                if let Some(r) = b.legende {
                    assert!(r.x >= 0. && r.x + r.w <= w && r.y + r.h <= m.h);
                    assert!(m.etiquettes.iter().all(|e| !e.r.inter(&r)));
                    assert!(m
                        .bandes
                        .iter()
                        .filter(|c| c.idx != idx)
                        .filter_map(|c| c.legende)
                        .all(|b| !b.inter(&r)));
                }
            }
        }
    }
}
