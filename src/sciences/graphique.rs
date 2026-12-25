//! Graphiques de données saisies : diagramme en barres (vertical ou horizontal, groupé ou
//! empilé), histogramme (classes éventuellement inégales), diagramme circulaire et
//! semi-circulaire, courbe d'évolution, nuage de points avec droite de régression, diagramme
//! ombrothermique, boîte à moustaches et pyramide des âges.
//!
//! Les données se saisissent dans un tableau (une colonne d'étiquettes et une ou plusieurs
//! séries) ou se collent depuis un tableur. L'outil est « vivant » : on tire le sommet d'une
//! barre ou un point pour changer sa valeur, on clique une part pour la détacher, on clique
//! une série de la légende pour la masquer.

use super::*;
use crate::ui::widgets::{chip, section, toggle};
use std::f32::consts::PI;

/// Nuancier Workyt : orange, bleu, miel, violet, ciel, framboise, vert, brique.
pub const PALETTE: [&str; 8] = [
    "#FF6A1A", "#3E63DD", "#FFB547", "#8E4EC6", "#6EC1E4", "#E5484D", "#2E7D32", "#C24A0A",
];
const GRILLE: &str = "#E6DFD5";
const PALE: &str = "#ABA49D";

/// Ambiance de couleurs du graphique : celle de Workyt, ou celle de la fiche (Composer).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ambiance {
    /// Titres, surtitre, droite de régression, première série.
    pub accent: [u8; 3],
    /// Fond doux de la zone de tracé et de l'encadré « à retenir ».
    pub fond: [u8; 3],
    /// Surlignage (mois secs, part mise en avant).
    pub surligne: [u8; 3],
}

pub const WORKYT: Ambiance = Ambiance {
    accent: [0xFF, 0x6A, 0x1A],
    fond: [0xFF, 0xF0, 0xE4],
    surligne: [0xFF, 0xD7, 0xA8],
};

impl Ambiance {
    pub fn depuis(style: crate::composer::Style) -> Ambiance {
        let c = |r: crate::model::Rgba| [r.0[0], r.0[1], r.0[2]];
        Ambiance {
            accent: c(style.accent),
            fond: c(style.wash),
            surligne: c(style.mark),
        }
    }
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

fn rgb(h: &str) -> [u8; 3] {
    let h = h.trim_start_matches('#');
    let c = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128);
    [c(0), c(2), c(4)]
}

/// Teinte (degrés) et saturation d'une couleur.
fn teinte_sat(c: [u8; 3]) -> (f32, f32) {
    let [r, g, b] = c.map(|v| v as f32 / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    if d < 1e-6 {
        return (0.0, 0.0);
    }
    let h = if mx == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if mx == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, d / mx)
}

fn proches(a: [u8; 3], b: [u8; 3]) -> bool {
    let ((ha, sa), (hb, sb)) = (teinte_sat(a), teinte_sat(b));
    let dh = (ha - hb).abs().min(360.0 - (ha - hb).abs());
    sa > 0.2 && sb > 0.2 && dh < 26.0
}

/// Couleur de texte lisible sur un fond donné.
fn sur(fond: &str) -> &'static str {
    let [r, g, b] = rgb(fond).map(|v| v as f32);
    if 0.299 * r + 0.587 * g + 0.114 * b > 158.0 {
        ENCRE
    } else {
        "#FFFFFF"
    }
}

fn ambiance(p: &Props) -> Ambiance {
    p.ambiance.unwrap_or(WORKYT)
}

/// Les huit couleurs des séries : l'accent de l'ambiance d'abord, puis le nuancier Workyt
/// sans les teintes trop proches de l'accent.
pub fn palette(p: &Props) -> [String; 8] {
    let a = ambiance(p);
    if a.accent == WORKYT.accent {
        return PALETTE.map(String::from);
    }
    let mut v = vec![a.accent];
    for c in PALETTE.map(rgb) {
        if v.len() < 8 && !v.iter().any(|x| proches(*x, c)) {
            v.push(c);
        }
    }
    for c in PALETTE.map(rgb) {
        if v.len() < 8 && !v.contains(&c) {
            v.push(c);
        }
    }
    std::array::from_fn(|i| hex(v[i % v.len()]))
}
const MAX_LIGNES: usize = 400;
const MAX_SERIES: usize = 8;
const MOIS: [&str; 12] = ["J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D"];

// ─────────────────────────────── Données ───────────────────────────────

/// Type de graphique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Genre {
    #[default]
    Barres,
    Histogramme,
    Circulaire,
    Courbe,
    Nuage,
    Ombrothermique,
    Boite,
    Pyramide,
}

impl Genre {
    pub const TOUS: [Genre; 8] = [
        Genre::Barres,
        Genre::Histogramme,
        Genre::Circulaire,
        Genre::Courbe,
        Genre::Nuage,
        Genre::Ombrothermique,
        Genre::Boite,
        Genre::Pyramide,
    ];
    pub fn libelle(self) -> &'static str {
        match self {
            Genre::Barres => "Barres",
            Genre::Histogramme => "Histogramme",
            Genre::Circulaire => "Circulaire",
            Genre::Courbe => "Courbe",
            Genre::Nuage => "Nuage de points",
            Genre::Ombrothermique => "Ombrothermique",
            Genre::Boite => "Boîte à moustaches",
            Genre::Pyramide => "Pyramide des âges",
        }
    }
    /// Libellé de la colonne d'étiquettes du tableau.
    fn colonne(self) -> &'static str {
        match self {
            Genre::Barres | Genre::Circulaire => "Catégorie",
            Genre::Histogramme => "Classe",
            Genre::Courbe => "Abscisse",
            Genre::Nuage => "Point",
            Genre::Ombrothermique => "Mois",
            Genre::Boite => "Valeur",
            Genre::Pyramide => "Âges",
        }
    }
    /// Nombre de séries imposé (None : libre).
    fn series_fixes(self) -> Option<usize> {
        match self {
            Genre::Histogramme | Genre::Circulaire => Some(1),
            Genre::Nuage | Genre::Ombrothermique | Genre::Pyramide => Some(2),
            _ => None,
        }
    }
}

/// Une série de valeurs, nommée et colorée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Serie {
    pub nom: String,
    /// Indice dans la palette.
    pub teinte: usize,
    pub valeurs: Vec<f32>,
    pub visible: bool,
}

impl Default for Serie {
    fn default() -> Self {
        Serie {
            nom: "Série".into(),
            teinte: 0,
            valeurs: Vec::new(),
            visible: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub genre: Genre,
    pub titre: String,
    /// Titre de l'axe horizontal (ou des catégories), avec son unité.
    pub titre_x: String,
    /// Titre de l'axe des valeurs, avec son unité.
    pub titre_y: String,
    /// Étiquettes des lignes : catégories, abscisses, mois, tranches d'âge, valeurs…
    pub categories: Vec<String>,
    pub series: Vec<Serie>,
    /// Bornes des classes de l'histogramme (une de plus que de classes).
    pub bornes: Vec<f32>,
    pub horizontal: bool,
    pub empile: bool,
    pub demi: bool,
    /// Tableau de proportionnalité effectif → angle sous le diagramme circulaire.
    pub tableau: bool,
    pub regression: bool,
    /// Modèle linéaire passant par l'origine (proportionnalité).
    pub origine: bool,
    pub etiquettes: bool,
    pub stats: bool,
    /// Part détachée du diagramme circulaire.
    pub detachee: Option<usize>,
    /// Échelle des valeurs figée pendant la manipulation : [min, max, pas].
    pub cadre_v: Option<[f32; 3]>,
    /// Échelle horizontale figée du nuage de points.
    pub cadre_x: Option<[f32; 3]>,
    /// Petit texte en capitales au-dessus du titre (par défaut : le type de graphique).
    pub surtitre: String,
    /// Couleurs : None = ambiance Workyt.
    pub ambiance: Option<Ambiance>,
}

impl Default for Props {
    fn default() -> Self {
        let mut p = base(
            Genre::Barres,
            "Fréquence cardiaque avant et après l'effort",
            "Élèves",
            "Fréquence cardiaque (battements/min)",
        );
        p.categories = cats(&["Léa", "Hugo", "Inès", "Tom", "Sarah"]);
        p.series = vec![
            serie("Au repos", 1, &[68.0, 72.0, 64.0, 75.0, 70.0]),
            serie("Après l'effort", 0, &[124.0, 138.0, 118.0, 142.0, 130.0]),
        ];
        p
    }
}

fn base(genre: Genre, titre: &str, x: &str, y: &str) -> Props {
    Props {
        genre,
        titre: titre.into(),
        titre_x: x.into(),
        titre_y: y.into(),
        categories: Vec::new(),
        series: Vec::new(),
        bornes: Vec::new(),
        horizontal: false,
        empile: false,
        demi: false,
        tableau: false,
        regression: true,
        origine: false,
        etiquettes: false,
        stats: false,
        detachee: None,
        cadre_v: None,
        cadre_x: None,
        surtitre: String::new(),
        ambiance: None,
    }
}

fn serie(nom: &str, teinte: usize, v: &[f32]) -> Serie {
    Serie {
        nom: nom.into(),
        teinte,
        valeurs: v.to_vec(),
        visible: true,
    }
}

fn cats(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn couleur(p: &Props, t: usize) -> String {
    palette(p)[t % PALETTE.len()].clone()
}

fn n_lignes(p: &Props) -> usize {
    let m = p.series.iter().map(|s| s.valeurs.len()).max().unwrap_or(0);
    p.categories.len().max(m).min(MAX_LIGNES)
}

fn val(p: &Props, s: usize, i: usize) -> f64 {
    p.series
        .get(s)
        .and_then(|s| s.valeurs.get(i))
        .map(|v| fini(*v) as f64)
        .unwrap_or(0.0)
}

fn cat(p: &Props, i: usize) -> String {
    p.categories.get(i).cloned().unwrap_or_default()
}

fn nom_serie(p: &Props, s: usize) -> String {
    p.series.get(s).map(|s| s.nom.clone()).unwrap_or_default()
}

fn teinte(p: &Props, s: usize) -> String {
    couleur(p, p.series.get(s).map(|s| s.teinte).unwrap_or(s))
}

fn visible(p: &Props, s: usize) -> bool {
    p.series.get(s).map(|s| s.visible).unwrap_or(false)
}

fn visibles(p: &Props) -> Vec<usize> {
    (0..p.series.len().min(MAX_SERIES))
        .filter(|&k| p.series[k].visible)
        .collect()
}

/// Lit un nombre saisi à la française (virgule décimale, espaces des milliers, « % » toléré).
pub fn lire(s: &str) -> Option<f64> {
    let t: String = s
        .trim()
        .chars()
        .filter(|c| !matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '%'))
        .map(|c| match c {
            ',' => '.',
            '−' => '-',
            c => c,
        })
        .collect();
    if t.is_empty() || t.chars().any(|c| c.is_alphabetic() && c != 'e' && c != 'E') {
        return None;
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Les étiquettes, si elles sont toutes numériques.
fn cats_num(p: &Props) -> Option<Vec<f64>> {
    let n = n_lignes(p);
    if n == 0 {
        return None;
    }
    (0..n)
        .map(|i| p.categories.get(i).and_then(|c| lire(c)))
        .collect()
}

/// Classes valides de l'histogramme : (indice, borne inférieure, borne supérieure, effectif).
fn classes(p: &Props) -> Vec<(usize, f64, f64, f64)> {
    let n = p
        .series
        .first()
        .map(|s| s.valeurs.len())
        .unwrap_or(0)
        .min(MAX_LIGNES);
    (0..n)
        .filter_map(|i| {
            let a = fini(*p.bornes.get(i)?) as f64;
            let b = fini(*p.bornes.get(i + 1)?) as f64;
            (b > a).then(|| (i, a, b, val(p, 0, i).max(0.0)))
        })
        .collect()
}

/// Vrai si toutes les classes ont la même amplitude (la hauteur est alors l'effectif).
fn classes_egales(cl: &[(usize, f64, f64, f64)]) -> bool {
    match cl.first() {
        None => true,
        Some(c0) => {
            let a0 = c0.2 - c0.1;
            cl.iter()
                .all(|c| ((c.2 - c.1) - a0).abs() <= 1e-9 * a0.abs().max(1.0))
        }
    }
}

fn hauteur_classe(c: &(usize, f64, f64, f64), egales: bool) -> f64 {
    if egales {
        c.3
    } else {
        c.3 / (c.2 - c.1)
    }
}

/// Points du nuage (x = série 1, y = série 2).
fn points(p: &Props) -> Vec<(usize, f64, f64)> {
    let n = match (p.series.first(), p.series.get(1)) {
        (Some(a), Some(b)) => a.valeurs.len().min(b.valeurs.len()).min(MAX_LIGNES),
        _ => 0,
    };
    (0..n).map(|i| (i, val(p, 0, i), val(p, 1, i))).collect()
}

// ─────────────────────────────── Calculs ───────────────────────────────

/// Statistiques d'une série (valeurs pondérées par leurs effectifs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    pub effectif: f64,
    pub moyenne: f64,
    pub mediane: f64,
    pub q1: f64,
    pub q3: f64,
    pub min: f64,
    pub max: f64,
    pub ecart_type: f64,
}

impl Stats {
    pub fn etendue(&self) -> f64 {
        self.max - self.min
    }
}

/// Statistiques de couples (valeur, effectif). Quartiles selon la définition française :
/// Q1 est la plus petite valeur telle qu'au moins 25 % des données lui soient inférieures ou
/// égales (75 % pour Q3). Écart-type de la population.
pub fn statistiques(d: &[(f64, f64)]) -> Option<Stats> {
    let mut v: Vec<(f64, f64)> = d
        .iter()
        .copied()
        .filter(|(x, w)| x.is_finite() && w.is_finite() && *w > 0.0)
        .collect();
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n: f64 = v.iter().map(|e| e.1).sum();
    if !(n > 0.0 && n.is_finite()) {
        return None;
    }
    let moyenne = v.iter().map(|(x, w)| x * w).sum::<f64>() / n;
    let variance = (v
        .iter()
        .map(|(x, w)| w * (x - moyenne).powi(2))
        .sum::<f64>()
        / n)
        .max(0.0);
    let eps = 1e-9 * n.max(1.0);
    let dernier = v[v.len() - 1].0;
    let quantile = |q: f64| {
        let seuil = q * n;
        let mut c = 0.0;
        for (x, w) in &v {
            c += w;
            if c >= seuil - eps {
                return *x;
            }
        }
        dernier
    };
    let mediane = {
        let moitie = n / 2.0;
        let mut c = 0.0;
        let mut res = dernier;
        for (k, (x, w)) in v.iter().enumerate() {
            c += w;
            if c >= moitie - eps {
                res = if (c - moitie).abs() <= eps {
                    v.get(k + 1).map(|s| (x + s.0) / 2.0).unwrap_or(*x)
                } else {
                    *x
                };
                break;
            }
        }
        res
    };
    Some(Stats {
        effectif: n,
        moyenne,
        mediane,
        q1: quantile(0.25),
        q3: quantile(0.75),
        min: v[0].0,
        max: dernier,
        ecart_type: variance.sqrt(),
    })
}

/// Droite y = a·x + b, avec le coefficient de corrélation linéaire r s'il existe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Droite {
    pub a: f64,
    pub b: f64,
    pub r: Option<f64>,
}

fn moyennes(pts: &[(f64, f64)]) -> Option<(f64, f64)> {
    if pts.is_empty() {
        return None;
    }
    let n = pts.len() as f64;
    Some((
        pts.iter().map(|p| p.0).sum::<f64>() / n,
        pts.iter().map(|p| p.1).sum::<f64>() / n,
    ))
}

fn correlation(pts: &[(f64, f64)]) -> Option<f64> {
    let (mx, my) = moyennes(pts)?;
    let sxy: f64 = pts.iter().map(|(x, y)| (x - mx) * (y - my)).sum();
    let sxx: f64 = pts.iter().map(|(x, _)| (x - mx).powi(2)).sum();
    let syy: f64 = pts.iter().map(|(_, y)| (y - my).powi(2)).sum();
    let d = (sxx * syy).sqrt();
    let echelle = (mx * mx + my * my + 1.0) * pts.len() as f64;
    (pts.len() >= 2 && d > 1e-12 * echelle)
        .then(|| (sxy / d).clamp(-1.0, 1.0))
        .filter(|r| r.is_finite())
}

/// Droite des moindres carrés (régression de y en x).
pub fn moindres_carres(pts: &[(f64, f64)]) -> Option<Droite> {
    if pts.len() < 2 {
        return None;
    }
    let (mx, my) = moyennes(pts)?;
    let sxx: f64 = pts.iter().map(|(x, _)| (x - mx).powi(2)).sum();
    if sxx <= 1e-12 * (mx * mx + 1.0) * pts.len() as f64 {
        return None;
    }
    let sxy: f64 = pts.iter().map(|(x, y)| (x - mx) * (y - my)).sum();
    let a = sxy / sxx;
    let b = my - a * mx;
    (a.is_finite() && b.is_finite()).then_some(Droite {
        a,
        b,
        r: correlation(pts),
    })
}

/// Modèle linéaire y = a·x passant par l'origine (moindres carrés).
pub fn par_origine(pts: &[(f64, f64)]) -> Option<Droite> {
    let sxx: f64 = pts.iter().map(|(x, _)| x * x).sum();
    if pts.is_empty() || sxx <= 1e-300 {
        return None;
    }
    let a = pts.iter().map(|(x, y)| x * y).sum::<f64>() / sxx;
    a.is_finite().then_some(Droite {
        a,
        b: 0.0,
        r: correlation(pts),
    })
}

fn droite(p: &Props) -> Option<Droite> {
    let pts: Vec<(f64, f64)> = points(p).iter().map(|(_, x, y)| (*x, *y)).collect();
    if p.origine {
        par_origine(&pts)
    } else {
        moindres_carres(&pts)
    }
}

/// Angles (en degrés) des parts d'un diagramme circulaire ; les valeurs négatives comptent
/// pour zéro. `tour` vaut 360 (disque) ou 180 (demi-disque).
pub fn angles(valeurs: &[f64], tour: f64) -> Vec<f64> {
    let v: Vec<f64> = valeurs
        .iter()
        .map(|x| if x.is_finite() { x.max(0.0) } else { 0.0 })
        .collect();
    let total: f64 = v.iter().sum();
    if total <= 0.0 {
        return vec![0.0; v.len()];
    }
    v.iter().map(|x| x / total * tour).collect()
}

/// Données statistiques de la série `k` : couples (valeur, effectif).
fn distribution(p: &Props, k: usize) -> Vec<(f64, f64)> {
    let n = n_lignes(p);
    match p.genre {
        Genre::Histogramme => classes(p)
            .iter()
            .map(|c| ((c.1 + c.2) / 2.0, c.3))
            .collect(),
        Genre::Barres | Genre::Circulaire | Genre::Boite => match cats_num(p) {
            Some(xs) => xs
                .iter()
                .enumerate()
                .map(|(i, x)| (*x, val(p, k, i)))
                .collect(),
            None => (0..p.series.get(k).map(|s| s.valeurs.len()).unwrap_or(0).min(n))
                .map(|i| (val(p, k, i), 1.0))
                .collect(),
        },
        _ => (0..p.series.get(k).map(|s| s.valeurs.len()).unwrap_or(0).min(n))
            .map(|i| (val(p, k, i), 1.0))
            .collect(),
    }
}

// ─────────────────────────────── Échelles ───────────────────────────────

/// Pas « joli » : 1, 2 ou 5 × 10ⁿ.
fn joli(x: f64) -> f64 {
    if !(x.is_finite() && x > 0.0) {
        return 1.0;
    }
    let e = 10f64.powf(x.log10().floor());
    let m = x / e;
    let m = if m < 1.5 {
        1.0
    } else if m < 3.0 {
        2.0
    } else if m < 7.0 {
        5.0
    } else {
        10.0
    };
    m * e
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Echelle {
    lo: f64,
    hi: f64,
    pas: f64,
}

impl Echelle {
    fn auto(mn: f64, mx: f64, cible: f32) -> Echelle {
        let (mut a, mut b) = if mn.is_finite() && mx.is_finite() {
            (mn.min(mx), mn.max(mx))
        } else {
            (0.0, 1.0)
        };
        if b - a <= 1e-12 * a.abs().max(b.abs()).max(1e-300) {
            if a.abs() < 1e-12 {
                a = 0.0;
                b = 1.0;
            } else {
                let d = a.abs() * 0.1;
                a -= d;
                b += d;
            }
        }
        Echelle::avec_pas(a, b, joli((b - a) / cible.max(1.0) as f64))
    }
    fn avec_pas(a: f64, b: f64, pas: f64) -> Echelle {
        let pas = if pas.is_finite() && pas > 0.0 {
            pas
        } else {
            1.0
        };
        let lo = (a / pas + 1e-7).floor() * pas;
        let mut hi = (b / pas - 1e-7).ceil() * pas;
        if hi - lo < pas * 0.5 {
            hi = lo + pas;
        }
        Echelle { lo, hi, pas }
    }
    fn graduations(&self) -> Vec<f64> {
        let n = ((self.hi - self.lo) / self.pas).round().clamp(0.0, 100.0) as i64;
        (0..=n)
            .map(|i| ((self.lo / self.pas).round() + i as f64) * self.pas)
            .collect()
    }
    fn dec(&self) -> usize {
        if self.pas >= 1.0 {
            0
        } else {
            ((-self.pas.log10()).ceil().max(0.0) as usize).min(8)
        }
    }
    fn contient(&self, mn: f64, mx: f64) -> bool {
        let eps = (self.hi - self.lo).abs() * 1e-6;
        mn >= self.lo - eps && mx <= self.hi + eps
    }
    fn tableau(&self) -> [f32; 3] {
        [self.lo as f32, self.hi as f32, self.pas as f32]
    }
    fn depuis(c: [f32; 3]) -> Option<Echelle> {
        let (lo, hi, pas) = (c[0] as f64, c[1] as f64, c[2] as f64);
        (lo.is_finite()
            && hi.is_finite()
            && pas.is_finite()
            && pas > 0.0
            && hi > lo
            && (hi - lo) / pas <= 60.0)
            .then_some(Echelle { lo, hi, pas })
    }
}

/// L'échelle figée si elle contient encore les données, sinon l'échelle automatique.
fn figee(c: Option<[f32; 3]>, mn: f64, mx: f64, auto: Echelle) -> Echelle {
    c.and_then(Echelle::depuis)
        .filter(|e| e.contient(mn, mx))
        .unwrap_or(auto)
}

/// Inclut zéro quand les données en sont proches (courbes, nuages).
fn avec_zero(mn: f64, mx: f64) -> (f64, f64) {
    if mn >= 0.0 && mn <= 0.35 * mx {
        (0.0, mx)
    } else if mx <= 0.0 && mx >= 0.35 * mn {
        (mn, 0.0)
    } else {
        (mn, mx)
    }
}

fn etendue(it: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    it.filter(|v| v.is_finite()).fold(None, |acc, v| match acc {
        None => Some((v, v)),
        Some((a, b)) => Some((a.min(v), b.max(v))),
    })
}

/// Domaine des données sur l'axe des valeurs.
fn domaine_valeurs(p: &Props) -> (f64, f64) {
    let n = n_lignes(p);
    let vis = visibles(p);
    let d = match p.genre {
        Genre::Barres => if p.empile {
            etendue((0..n).flat_map(|i| {
                let pos: f64 = vis.iter().map(|&k| val(p, k, i).max(0.0)).sum();
                let neg: f64 = vis.iter().map(|&k| val(p, k, i).min(0.0)).sum();
                [pos, neg]
            }))
        } else {
            etendue(vis.iter().flat_map(|&k| (0..n).map(move |i| val(p, k, i))))
        }
        .map(|(a, b)| (a.min(0.0), b.max(0.0))),
        Genre::Histogramme => {
            let cl = classes(p);
            let eg = classes_egales(&cl);
            etendue(cl.iter().map(|c| hauteur_classe(c, eg))).map(|(_, b)| (0.0, b.max(0.0)))
        }
        Genre::Courbe => etendue(vis.iter().flat_map(|&k| (0..n).map(move |i| val(p, k, i))))
            .map(|(a, b)| avec_zero(a, b)),
        Genre::Nuage => etendue(points(p).iter().map(|q| q.2)).map(|(a, b)| {
            if p.origine {
                (a.min(0.0), b.max(0.0))
            } else {
                avec_zero(a, b)
            }
        }),
        Genre::Ombrothermique => etendue((0..n).flat_map(|i| [val(p, 0, i), 2.0 * val(p, 1, i)]))
            .map(|(a, b)| (a.min(0.0), b.max(0.0))),
        Genre::Pyramide => etendue((0..n).flat_map(|i| [val(p, 0, i).abs(), val(p, 1, i).abs()]))
            .map(|(_, b)| (0.0, b)),
        Genre::Boite => etendue(vis.iter().flat_map(|&k| {
            distribution(p, k)
                .into_iter()
                .filter(|d| d.1 > 0.0)
                .map(|d| d.0)
        })),
        Genre::Circulaire => None,
    };
    d.unwrap_or((0.0, 1.0))
}

/// Domaine horizontal du nuage de points.
fn domaine_x(p: &Props) -> (f64, f64) {
    etendue(points(p).iter().map(|q| q.1))
        .map(|(a, b)| {
            if p.origine {
                (a.min(0.0), b.max(0.0))
            } else {
                avec_zero(a, b)
            }
        })
        .unwrap_or((0.0, 1.0))
}

/// Un axe : échelle et correspondance avec les pixels (lo → a, hi → b).
#[derive(Clone, Debug)]
struct Axe {
    e: Echelle,
    a: f32,
    b: f32,
    ticks: Vec<f64>,
}

impl Axe {
    fn new(e: Echelle, a: f32, b: f32) -> Axe {
        Axe {
            ticks: e.graduations(),
            e,
            a,
            b,
        }
    }
    fn px(&self, v: f64) -> f32 {
        let d = self.e.hi - self.e.lo;
        let t = if d.abs() > 1e-300 {
            ((v - self.e.lo) / d).clamp(-10.0, 11.0)
        } else {
            0.0
        };
        fini(self.a + t as f32 * (self.b - self.a))
    }
    fn val(&self, p: f32) -> f64 {
        let d = (self.b - self.a) as f64;
        if d.abs() < 1e-6 {
            return self.e.lo;
        }
        let v = self.e.lo + (fini(p) - self.a) as f64 / d * (self.e.hi - self.e.lo);
        if v.is_finite() {
            v
        } else {
            self.e.lo
        }
    }
}

// ─────────────────────────────── Texte ───────────────────────────────

/// Nombre à la française avec espaces (insécables) des milliers à partir de 10 000.
pub fn nb(v: f64, dec: usize) -> String {
    let s = nombre(v, dec);
    let (signe, corps) = match s.strip_prefix('-') {
        Some(r) => ("−", r.to_string()),
        None => ("", s.clone()),
    };
    let (ent, frac) = match corps.find(',') {
        Some(i) => (corps[..i].to_string(), corps[i..].to_string()),
        None => (corps.clone(), String::new()),
    };
    let ent = if ent.len() > 4 && ent.chars().all(|c| c.is_ascii_digit()) {
        let c: Vec<char> = ent.chars().collect();
        let mut o = String::new();
        for (k, ch) in c.iter().enumerate() {
            if k > 0 && (c.len() - k) % 3 == 0 {
                o.push('\u{a0}');
            }
            o.push(*ch);
        }
        o
    } else {
        ent
    };
    format!("{signe}{ent}{frac}")
}

/// Nombre avec `n` chiffres significatifs environ.
fn sig(v: f64, n: i32) -> String {
    if v == 0.0 || !v.is_finite() {
        return nb(v, 0);
    }
    let d = (n - 1 - v.abs().log10().floor() as i32).clamp(0, 8) as usize;
    nb(v, d)
}

fn pct(v: f64, total: f64) -> String {
    if total > 0.0 {
        format!("{}\u{a0}%", nb(v / total * 100.0, 1))
    } else {
        "—".into()
    }
}

fn larg(s: &str, taille: f32) -> f32 {
    s.chars().count() as f32 * taille * 0.56
}

fn tronque(s: &str, max: f32, taille: f32) -> String {
    if larg(s, taille) <= max {
        return s.to_string();
    }
    let n = (max / (taille * 0.56)).floor() as usize;
    if n < 2 {
        return String::new();
    }
    let mut o: String = s.chars().take(n - 1).collect();
    o.push('…');
    o
}

fn ligne(x1: f32, y1: f32, x2: f32, y2: f32, c: &str, ep: f32) -> String {
    format!(
        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{c}" stroke-width="{:.2}"/>"#,
        fini(x1),
        fini(y1),
        fini(x2),
        fini(y2),
        ep
    )
}

fn rect(x: f32, y: f32, w: f32, h: f32, fill: &str, extra: &str) -> String {
    format!(
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="{fill}"{extra}/>"#,
        fini(x),
        fini(y),
        fini(w).max(0.0),
        fini(h).max(0.0)
    )
}

fn texte_tourne(x: f32, y: f32, taille: f32, c: &str, s: &str) -> String {
    let (x, y) = (fini(x), fini(y));
    format!(
        r#"<text x="{x:.2}" y="{y:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{c}" text-anchor="middle" transform="rotate(-90 {x:.2} {y:.2})">{}</text>"#,
        sain(taille, 10.0),
        esc(s)
    )
}

// ─────────────────────────────── Mise en page ───────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cible {
    Serie(usize),
    Part(usize),
}

#[derive(Clone, Debug)]
struct Item {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    cible: Cible,
    libelle: String,
    couleur: String,
    actif: bool,
    trait_: bool,
}

/// Parties de la mise en page qui ne dépendent que de la largeur.
struct Entete {
    f: f32,
    pad: f32,
    y_titre: Option<f32>,
    legende: Vec<Item>,
    y_haut: f32,
    axes_h: f32,
    lignes: Vec<(String, bool)>,
    table_h: f32,
}

impl Entete {
    fn lignes_h(&self) -> f32 {
        if self.lignes.is_empty() {
            0.0
        } else {
            self.lignes.len() as f32 * self.f * 1.45 + self.f * 1.1
        }
    }
    fn bas_h(&self) -> f32 {
        self.axes_h + self.lignes_h() + self.table_h
    }
}

fn items_legende(p: &Props) -> Vec<(Cible, String, String, bool, bool)> {
    match p.genre {
        Genre::Barres | Genre::Courbe | Genre::Boite if p.series.len() >= 2 => p
            .series
            .iter()
            .take(MAX_SERIES)
            .enumerate()
            .map(|(i, s)| {
                (
                    Cible::Serie(i),
                    s.nom.clone(),
                    couleur(p, s.teinte),
                    s.visible,
                    p.genre == Genre::Courbe,
                )
            })
            .collect(),
        Genre::Ombrothermique | Genre::Pyramide => p
            .series
            .iter()
            .take(2)
            .enumerate()
            .map(|(i, s)| {
                (
                    Cible::Serie(i),
                    s.nom.clone(),
                    couleur(p, s.teinte),
                    s.visible,
                    p.genre == Genre::Ombrothermique && i == 1,
                )
            })
            .collect(),
        Genre::Circulaire => (0..n_lignes(p))
            .map(|i| (Cible::Part(i), cat(p, i), couleur(p, i), true, false))
            .collect(),
        _ => Vec::new(),
    }
}

fn titre_bas(p: &Props) -> &str {
    match p.genre {
        Genre::Circulaire => "",
        Genre::Barres if p.horizontal => &p.titre_y,
        _ => &p.titre_x,
    }
}

fn entete(p: &Props, w: f32) -> Entete {
    let f = (w / 48.0).clamp(8.5, 13.0);
    let pad = (w * 0.035).clamp(8.0, 18.0);
    let mut y = pad;
    let mut y_titre = None;
    if !p.titre.trim().is_empty() {
        // Surtitre en capitales, titre, puis un petit trait d'accent.
        y += if surtitre(p).is_some() {
            f * 0.75 + f * 1.5
        } else {
            f * 1.4
        };
        y_titre = Some(y);
        y += f * 0.95;
        if items_legende(p).is_empty() {
            y += f * 0.5;
        }
    }
    // Légende, en rangées, au-dessus du graphique : elle ne chevauche jamais les données.
    let mut legende = Vec::new();
    let its = items_legende(p);
    if !its.is_empty() {
        y += f * 0.3;
        let (hl, sw, tl) = (f * 1.55, f * 0.8, f * 0.85);
        let mut x = pad;
        for (cible, lib, c, actif, trait_) in its {
            let lib = tronque(
                if lib.is_empty() { "—" } else { &lib },
                w - 2.0 * pad - sw - f * 1.5,
                tl,
            );
            let iw = sw + f * 0.45 + larg(&lib, tl) * 1.1 + f * 2.0;
            if x > pad && x + iw > w - pad {
                x = pad;
                y += hl;
            }
            legende.push(Item {
                x,
                y,
                w: iw - f * 0.45,
                h: hl,
                cible,
                libelle: lib,
                couleur: c,
                actif,
                trait_,
            });
            x += iw;
        }
        y += hl;
    }
    let axes_h = match p.genre {
        Genre::Circulaire => 0.0,
        _ => {
            f * 1.5
                + if titre_bas(p).trim().is_empty() {
                    0.0
                } else {
                    f * 1.45
                }
        }
    };
    let lignes = lignes_bas(p, w, f, pad);
    let table_h = if p.genre == Genre::Circulaire && p.tableau {
        (n_lignes(p) + 2) as f32 * f * 1.55 + f * 0.6
    } else {
        0.0
    };
    Entete {
        f,
        pad,
        y_titre,
        legende,
        y_haut: y,
        axes_h,
        lignes,
        table_h,
    }
}

/// Lignes de texte sous le graphique : équation de la droite, statistiques.
fn lignes_bas(p: &Props, w: f32, f: f32, pad: f32) -> Vec<(String, bool)> {
    let mut groupes: Vec<(Vec<String>, bool)> = Vec::new();
    let stat_items = |st: &Stats, prefixe: &str| -> Vec<String> {
        let mut v = vec![
            format!("{prefixe}Effectif total : {}", nb(st.effectif, 2)),
            format!("Moyenne : {}", nb(st.moyenne, 2)),
            format!("Médiane : {}", nb(st.mediane, 2)),
            format!("Q1 : {}", nb(st.q1, 2)),
            format!("Q3 : {}", nb(st.q3, 2)),
            format!("Étendue : {}", nb(st.etendue(), 2)),
            format!("Écart-type : {}", nb(st.ecart_type, 2)),
        ];
        if p.genre == Genre::Histogramme {
            v[2] = format!("Classe médiane : {}", classe_de(p, st.mediane));
            v.truncate(3);
            v.push(format!("Écart-type : {}", nb(st.ecart_type, 2)));
        }
        v
    };
    match p.genre {
        Genre::Nuage => {
            if p.regression {
                if let Some(d) = droite(p) {
                    let mut v = vec![if p.origine {
                        format!("Modèle linéaire : y = {}x", sig(d.a, 3))
                    } else {
                        let b = if d.b < 0.0 {
                            format!(" − {}", sig(-d.b, 3))
                        } else {
                            format!(" + {}", sig(d.b, 3))
                        };
                        format!("Droite de régression : y = {}x{b}", sig(d.a, 3))
                    }];
                    if let Some(r) = d.r {
                        v.push(format!("r = {}", nb(r, 4)));
                        v.push(format!("r² = {}", nb(r * r, 4)));
                    }
                    groupes.push((v, true));
                }
            }
            if p.stats {
                let pts: Vec<(f64, f64)> = points(p).iter().map(|q| (q.1, q.2)).collect();
                if let Some((mx, my)) = moyennes(&pts) {
                    groupes.push((
                        vec![
                            format!("{} points", pts.len()),
                            format!("Point moyen G({} ; {})", sig(mx, 3), sig(my, 3)),
                        ],
                        false,
                    ));
                }
            }
        }
        Genre::Ombrothermique => {
            let n = n_lignes(p);
            let secs = (0..n)
                .filter(|&i| val(p, 0, i) < 2.0 * val(p, 1, i))
                .count();
            groupes.push((vec![format!("Mois secs (P < 2T) : {secs}")], false));
            if p.stats && n > 0 {
                let total: f64 = (0..n).map(|i| val(p, 0, i)).sum();
                let tm = (0..n).map(|i| val(p, 1, i)).sum::<f64>() / n as f64;
                let (a, b) = etendue((0..n).map(|i| val(p, 1, i))).unwrap_or((0.0, 0.0));
                groupes.push((
                    vec![
                        format!("Précipitations totales : {} mm", nb(total, 1)),
                        format!("Température moyenne : {} °C", nb(tm, 1)),
                        format!("Amplitude thermique : {} °C", nb(b - a, 1)),
                    ],
                    false,
                ));
            }
        }
        Genre::Pyramide => {
            if p.stats {
                let n = n_lignes(p);
                let h: f64 = (0..n).map(|i| val(p, 0, i).abs()).sum();
                let fe: f64 = (0..n).map(|i| val(p, 1, i).abs()).sum();
                groupes.push((
                    vec![
                        format!("{} : {} ({})", nom_serie(p, 0), nb(h, 2), pct(h, h + fe)),
                        format!("{} : {} ({})", nom_serie(p, 1), nb(fe, 2), pct(fe, h + fe)),
                        format!("Total : {}", nb(h + fe, 2)),
                    ],
                    false,
                ));
            }
        }
        Genre::Boite => {
            if p.stats {
                for k in visibles(p) {
                    if let Some(st) = statistiques(&distribution(p, k)) {
                        let pre = if p.series.len() > 1 {
                            format!("{} — ", nom_serie(p, k))
                        } else {
                            String::new()
                        };
                        groupes.push((stat_items(&st, &pre), false));
                    }
                }
            }
        }
        _ => {
            if p.stats {
                let k = visibles(p).first().copied().unwrap_or(0);
                if let Some(st) = statistiques(&distribution(p, k)) {
                    let pre = if p.series.len() > 1 && p.genre != Genre::Histogramme {
                        format!("{} — ", nom_serie(p, k))
                    } else {
                        String::new()
                    };
                    groupes.push((stat_items(&st, &pre), false));
                }
            }
        }
    }
    // Rangement des éléments en lignes qui tiennent dans la largeur.
    let max = (w - 2.0 * pad - f * 2.0).max(20.0);
    let tl = f * 0.85;
    let mut lignes = Vec::new();
    for (g, gras) in groupes {
        let mut cour = String::new();
        for it in g {
            let essai = if cour.is_empty() {
                it.clone()
            } else {
                format!("{cour}   ·   {it}")
            };
            if !cour.is_empty() && larg(&essai, tl) > max {
                lignes.push((tronque(&cour, max, tl), gras));
                cour = it;
            } else {
                cour = essai;
            }
        }
        if !cour.is_empty() {
            lignes.push((tronque(&cour, max, tl), gras));
        }
    }
    lignes.truncate(24);
    lignes
}

fn classe_de(p: &Props, v: f64) -> String {
    let cl = classes(p);
    let n = cl.len();
    for (k, c) in cl.iter().enumerate() {
        if v >= c.1 && (v < c.2 || k + 1 == n) {
            return format!("[{} ; {}[", nb(c.1, 3), nb(c.2, 3));
        }
    }
    "—".into()
}

struct Plan {
    f: f32,
    pad: f32,
    w: f32,
    y_titre: Option<f32>,
    legende: Vec<Item>,
    /// Zone de tracé : x0, y0, x1, y1.
    z: [f32; 4],
    ax: Option<Axe>,
    ay: Option<Axe>,
    ay2: Option<Axe>,
    /// Axe gauche de la pyramide (hommes).
    axg: Option<Axe>,
    bandes: usize,
    bandes_x: bool,
    depuis_bas: bool,
    /// Centre, rayon et rayon intérieur du diagramme circulaire.
    disque: (f32, f32, f32, f32),
    lignes: Vec<(String, bool)>,
    y_lignes: f32,
    y_table: f32,
}

impl Plan {
    /// Début et taille de la bande de la catégorie `i`.
    fn bande(&self, i: usize) -> (f32, f32) {
        let n = self.bandes.max(1) as f32;
        let i = i as f32;
        if self.bandes_x {
            let bw = (self.z[2] - self.z[0]) / n;
            (self.z[0] + i * bw, bw)
        } else {
            let bh = (self.z[3] - self.z[1]) / n;
            if self.depuis_bas {
                (self.z[3] - (i + 1.0) * bh, bh)
            } else {
                (self.z[1] + i * bh, bh)
            }
        }
    }
    /// L'axe des valeurs, que l'on fige pendant la manipulation.
    fn axe_valeurs(&self, p: &Props) -> Option<&Axe> {
        match p.genre {
            Genre::Barres if p.horizontal => self.ax.as_ref(),
            Genre::Pyramide => self.ax.as_ref(),
            Genre::Circulaire | Genre::Boite => None,
            _ => self.ay.as_ref(),
        }
    }
}

fn largeur_grad(ax: &Axe, f: f32) -> f32 {
    let d = ax.e.dec();
    ax.ticks
        .iter()
        .map(|t| larg(&nb(*t, d), f * 0.8))
        .fold(0.0, f32::max)
}

fn cible(longueur: f32, f: f32, ecart: f32) -> f32 {
    (longueur / (f * ecart)).clamp(2.0, 8.0)
}

fn nat(p: &Props, w: f32, f: f32, pad: f32) -> f32 {
    let n = n_lignes(p).max(1) as f32;
    let v = match p.genre {
        Genre::Circulaire => {
            let d = (w - 2.0 * pad).min(320.0);
            if p.demi {
                d * 0.56 + f
            } else {
                d * 1.08 + f * 0.6
            }
        }
        Genre::Pyramide => (n * f * 1.5).max(w * 0.42),
        Genre::Boite => (visibles(p).len().max(1) as f32 * f * 3.6).max(w * 0.18),
        Genre::Barres if p.horizontal => {
            let k = if p.empile {
                1.0
            } else {
                visibles(p).len().max(1) as f32
            };
            (n * (k * f * 1.05 + f * 0.9)).max(w * 0.3)
        }
        _ => (w * 0.55).clamp(110.0, 460.0),
    };
    v.min(3200.0)
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let w = sain(w, 400.0);
    let e = entete(p, w);
    fini(e.y_haut + e.f * 0.6 + nat(p, w, e.f, e.pad) + e.bas_h() + e.pad).clamp(60.0, 4000.0)
}

fn plan(p: &Props, w: f32, h: f32) -> Plan {
    let (w, h) = (sain(w, 400.0), sain(h, 300.0));
    let e = entete(p, w);
    let (f, pad) = (e.f, e.pad);
    let y0 = e.y_haut + f * 0.6;
    let y1 = (h - pad - e.bas_h()).max(y0 + 30.0);
    let y_lignes = y1 + e.axes_h + f * 1.75;
    let y_table = y1 + e.axes_h + e.lignes_h() + f * 0.3;
    let mut pl = Plan {
        f,
        pad,
        w,
        y_titre: e.y_titre,
        legende: e.legende,
        z: [pad, y0, w - pad, y1],
        ax: None,
        ay: None,
        ay2: None,
        axg: None,
        bandes: 0,
        bandes_x: true,
        depuis_bas: false,
        disque: (w / 2.0, (y0 + y1) / 2.0, 10.0, 0.0),
        lignes: e.lignes,
        y_lignes,
        y_table,
    };
    let zh = y1 - y0;
    let cy = cible(zh, f, 3.0);
    let n = n_lignes(p);
    let titre_g = !p.titre_y.trim().is_empty();
    let (mn, mx) = domaine_valeurs(p);
    // Axe vertical des valeurs à gauche : réserve la place des graduations et du titre.
    let axe_gauche = |pl: &mut Plan, e: Echelle, titre: bool| {
        let ay = Axe::new(e, y1, y0);
        let x0 = pad + largeur_grad(&ay, f) + f * 0.5 + if titre { f * 1.4 } else { 0.0 };
        pl.z[0] = x0.min(w * 0.45);
        pl.ay = Some(ay);
    };
    match p.genre {
        Genre::Barres if p.horizontal => {
            let lw = (0..n)
                .map(|i| larg(&cat(p, i), f * 0.8))
                .fold(0.0, f32::max)
                .min(w * 0.3);
            let x0 = pad
                + lw
                + f * 0.6
                + if p.titre_x.trim().is_empty() {
                    0.0
                } else {
                    f * 1.4
                };
            let ev = figee(
                p.cadre_v,
                mn,
                mx,
                Echelle::auto(mn, mx, cible(w - x0 - pad, f, 5.0)),
            );
            let ax = Axe::new(ev, x0, w - pad);
            let mr = larg(&nb(ev.hi, ev.dec()), f * 0.8) / 2.0;
            pl.z[0] = x0;
            pl.z[2] = w - pad - mr;
            pl.ax = Some(Axe { b: pl.z[2], ..ax });
            pl.bandes = n.max(1);
            pl.bandes_x = false;
        }
        Genre::Barres | Genre::Histogramme | Genre::Courbe => {
            let ev = figee(p.cadre_v, mn, mx, Echelle::auto(mn, mx, cy));
            axe_gauche(&mut pl, ev, titre_g);
            match (p.genre, cats_num(p)) {
                (Genre::Histogramme, _) => {
                    let cl = classes(p);
                    let a = cl.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
                    let b = cl.iter().map(|c| c.2).fold(f64::NEG_INFINITY, f64::max);
                    let (a, b) = if a.is_finite() && b.is_finite() && b > a {
                        (a, b)
                    } else {
                        (0.0, 1.0)
                    };
                    let mut ticks: Vec<f64> = cl.iter().flat_map(|c| [c.1, c.2]).collect();
                    ticks.sort_by(|u, v| u.total_cmp(v));
                    ticks.dedup_by(|u, v| (*u - *v).abs() <= 1e-12 * (b - a));
                    if ticks.is_empty() {
                        ticks = vec![a, b];
                    }
                    let mr = larg(&nb(b, 3), f * 0.8) / 2.0;
                    pl.z[2] = w - pad - mr;
                    pl.ax = Some(Axe {
                        e: Echelle {
                            lo: a,
                            hi: b,
                            pas: b - a,
                        },
                        a: pl.z[0],
                        b: pl.z[2],
                        ticks,
                    });
                }
                (Genre::Courbe, Some(xs)) => {
                    let (a, b) = etendue(xs.into_iter()).unwrap_or((0.0, 1.0));
                    let ex = Echelle::auto(a, b, cible(w - pl.z[0] - pad, f, 5.0));
                    let mr = larg(&nb(ex.hi, ex.dec()), f * 0.8) / 2.0;
                    pl.z[2] = w - pad - mr;
                    pl.ax = Some(Axe::new(ex, pl.z[0], pl.z[2]));
                }
                _ => {
                    pl.bandes = n.max(1);
                }
            }
        }
        Genre::Nuage => {
            let ev = figee(p.cadre_v, mn, mx, Echelle::auto(mn, mx, cy));
            axe_gauche(&mut pl, ev, titre_g);
            let (a, b) = domaine_x(p);
            let ex = figee(
                p.cadre_x,
                a,
                b,
                Echelle::auto(a, b, cible(w - pl.z[0] - pad, f, 5.0)),
            );
            let mr = larg(&nb(ex.hi, ex.dec()), f * 0.8) / 2.0;
            pl.z[2] = w - pad - mr;
            pl.ax = Some(Axe::new(ex, pl.z[0], pl.z[2]));
        }
        Genre::Ombrothermique => {
            // P = 2T : l'échelle des températures est celle des précipitations divisée par 2.
            let mut auto = Echelle::auto(mn, mx, cy);
            let m = auto.pas / 10f64.powf(auto.pas.log10().floor());
            if (m - 5.0).abs() < 1e-6 {
                auto = Echelle::avec_pas(mn, mx, auto.pas * 2.0);
            }
            let ev = figee(p.cadre_v, mn, mx, auto);
            let t = Echelle {
                lo: ev.lo / 2.0,
                hi: ev.hi / 2.0,
                pas: ev.pas / 2.0,
            };
            axe_gauche(&mut pl, ev, true);
            let ay2 = Axe::new(t, y1, y0);
            pl.z[2] = (w - pad - largeur_grad(&ay2, f) - f * 0.5 - f * 1.4).max(pl.z[0] + 40.0);
            pl.ay2 = Some(ay2);
            pl.bandes = n.max(1);
        }
        Genre::Boite => {
            let vis = visibles(p);
            let lw = if p.series.len() > 1 {
                vis.iter()
                    .map(|&k| larg(&nom_serie(p, k), f * 0.8))
                    .fold(0.0, f32::max)
                    .min(w * 0.28)
                    + f * 0.6
            } else {
                0.0
            };
            let x0 = pad + lw + f * 0.3;
            let ex = Echelle::auto(mn, mx, cible(w - x0 - pad, f, 5.0));
            let ml = larg(&nb(ex.lo, ex.dec()), f * 0.8) / 2.0;
            let mr = larg(&nb(ex.hi, ex.dec()), f * 0.8) / 2.0;
            pl.z[0] = x0.max(pad + ml);
            pl.z[2] = w - pad - mr;
            pl.ax = Some(Axe::new(ex, pl.z[0], pl.z[2]));
            pl.bandes = vis.len().max(1);
            pl.bandes_x = false;
        }
        Genre::Pyramide => {
            let gw = (0..n)
                .map(|i| larg(&cat(p, i), f * 0.8))
                .fold(f * 2.0, f32::max)
                .min(w * 0.22)
                + f * 1.0;
            let c = w / 2.0;
            let demi = (w / 2.0 - pad - gw / 2.0).max(20.0);
            let ev = figee(
                p.cadre_v,
                mn,
                mx,
                Echelle::auto(mn, mx, cible(demi, f, 5.0)),
            );
            let mr = larg(&nb(ev.hi, ev.dec()), f * 0.8) / 2.0;
            let (g0, g1) = (c - gw / 2.0, c + gw / 2.0);
            pl.z[0] = pad + mr;
            pl.z[2] = w - pad - mr;
            pl.axg = Some(Axe::new(ev, g0, pl.z[0]));
            pl.ax = Some(Axe::new(ev, g1, pl.z[2]));
            pl.bandes = n.max(1);
            pl.bandes_x = false;
            pl.depuis_bas = true;
        }
        Genre::Circulaire => {
            let zw = w - 2.0 * pad;
            let (cx, cyc, r) = if p.demi {
                let r = ((zw / 2.0).min(zh - f * 0.4) / 1.1).max(8.0);
                (w / 2.0, y1 - f * 0.2, r)
            } else {
                let r = ((zw / 2.0).min(zh / 2.0) / 1.1).max(8.0);
                (w / 2.0, (y0 + y1) / 2.0, r)
            };
            pl.disque = (cx, cyc, r, if p.demi { r * 0.45 } else { 0.0 });
        }
    }
    pl
}

// ─────────────────────────────── Marques ───────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
enum Coin {
    Tous,
    Aucun,
    Haut,
    Bas,
    Gauche,
    Droite,
}

#[derive(Clone, Debug, PartialEq)]
enum Forme {
    Rect(f32, f32, f32, f32),
    Point(f32, f32, f32),
    Secteur {
        cx: f32,
        cy: f32,
        r0: f32,
        r: f32,
        a0: f32,
        a1: f32,
    },
    /// Zone de survol invisible (boîte à moustaches).
    Zone(f32, f32, f32, f32),
}

/// Un élément de données dessiné : barre, point, part…
#[derive(Clone, Debug)]
struct Marque {
    forme: Forme,
    serie: usize,
    idx: usize,
    couleur: String,
    /// Valeur de départ (barres empilées).
    base: f64,
    /// Coins arrondis : seulement au bout de la barre, côté valeur.
    coin: Coin,
    info: String,
    poignee: Option<(f32, f32, FormePoignee)>,
    /// Étiquette de valeur : x, y, texte, ancre, à l'intérieur (blanc).
    etiquette: Option<(f32, f32, String, &'static str, bool)>,
}

fn marques(p: &Props, pl: &Plan) -> Vec<Marque> {
    let mut m = Vec::new();
    let f = pl.f;
    let n = n_lignes(p);
    let vis = visibles(p);
    match p.genre {
        Genre::Barres => {
            let Some(av) = (if p.horizontal {
                pl.ax.as_ref()
            } else {
                pl.ay.as_ref()
            }) else {
                return m;
            };
            if vis.is_empty() {
                return m;
            }
            let dec = av.e.dec() + 1;
            let totaux_serie: Vec<f64> = (0..p.series.len())
                .map(|k| (0..n).map(|i| val(p, k, i).abs()).sum())
                .collect();
            for i in 0..n {
                let (b0, bs) = pl.bande(i);
                let total_cat: f64 = vis.iter().map(|&k| val(p, k, i).abs()).sum();
                let (mut pos, mut neg) = (0.0, 0.0);
                for (j, &k) in vis.iter().enumerate() {
                    let v = val(p, k, i);
                    let (base, haut) = if p.empile {
                        if v >= 0.0 {
                            pos += v;
                            (pos - v, pos)
                        } else {
                            neg += v;
                            (neg - v, neg)
                        }
                    } else {
                        (0.0, v)
                    };
                    let (c0, c1) = (av.px(base), av.px(haut));
                    let (t0, tw) = if p.empile {
                        (b0 + bs * 0.18, bs * 0.64)
                    } else {
                        let g = bs * 0.76;
                        let bw = g / vis.len() as f32;
                        (b0 + bs * 0.12 + j as f32 * bw + bw * 0.04, bw * 0.92)
                    };
                    let (lo, long) = (c0.min(c1), (c1 - c0).abs());
                    let forme = if p.horizontal {
                        Forme::Rect(lo, t0, long, tw)
                    } else {
                        Forme::Rect(t0, lo, tw, long)
                    };
                    let poignee = if p.horizontal {
                        (c1, t0 + tw / 2.0, FormePoignee::Horizontal)
                    } else {
                        (t0 + tw / 2.0, c1, FormePoignee::Vertical)
                    };
                    let txt = nb(v, dec);
                    let etiquette = if p.empile {
                        (long > f * 1.2 && (!p.horizontal || long > larg(&txt, f * 0.75) + 4.0))
                            .then(|| {
                                if p.horizontal {
                                    (
                                        (c0 + c1) / 2.0,
                                        t0 + tw / 2.0 + f * 0.27,
                                        txt.clone(),
                                        "middle",
                                        true,
                                    )
                                } else {
                                    (
                                        t0 + tw / 2.0,
                                        (c0 + c1) / 2.0 + f * 0.27,
                                        txt.clone(),
                                        "middle",
                                        true,
                                    )
                                }
                            })
                    } else if p.horizontal {
                        Some(if v >= 0.0 {
                            (
                                c1 + f * 0.3,
                                t0 + tw / 2.0 + f * 0.27,
                                txt.clone(),
                                "start",
                                false,
                            )
                        } else {
                            (
                                c1 - f * 0.3,
                                t0 + tw / 2.0 + f * 0.27,
                                txt.clone(),
                                "end",
                                false,
                            )
                        })
                    } else {
                        Some(if v >= 0.0 {
                            (t0 + tw / 2.0, c1 - f * 0.35, txt.clone(), "middle", false)
                        } else {
                            (t0 + tw / 2.0, c1 + f * 0.95, txt.clone(), "middle", false)
                        })
                    };
                    let part = if p.empile {
                        format!("{} de la catégorie", pct(v.abs(), total_cat))
                    } else {
                        format!(
                            "{} de la série",
                            pct(v.abs(), totaux_serie.get(k).copied().unwrap_or(0.0))
                        )
                    };
                    let quoi = if p.series.len() > 1 {
                        format!("{} — {}", cat(p, i), nom_serie(p, k))
                    } else {
                        cat(p, i)
                    };
                    m.push(Marque {
                        forme,
                        serie: k,
                        idx: i,
                        couleur: teinte(p, k),
                        base,
                        coin: if p.empile {
                            Coin::Aucun
                        } else if p.horizontal {
                            if v >= 0.0 {
                                Coin::Droite
                            } else {
                                Coin::Gauche
                            }
                        } else if v >= 0.0 {
                            Coin::Haut
                        } else {
                            Coin::Bas
                        },
                        info: format!("{quoi} : {} ({part})", nb(v, 6)),
                        poignee: Some(poignee),
                        etiquette,
                    });
                }
            }
        }
        Genre::Histogramme => {
            let (Some(ax), Some(ay)) = (pl.ax.as_ref(), pl.ay.as_ref()) else {
                return m;
            };
            let cl = classes(p);
            let eg = classes_egales(&cl);
            let total: f64 = cl.iter().map(|c| c.3).sum();
            for c in &cl {
                let d = hauteur_classe(c, eg);
                let (xa, xb) = (ax.px(c.1), ax.px(c.2));
                let (yb, yh) = (ay.px(0.0), ay.px(d));
                let txt = nb(c.3, 2);
                m.push(Marque {
                    forme: Forme::Rect(xa, yh.min(yb), xb - xa, (yb - yh).abs()),
                    serie: 0,
                    idx: c.0,
                    couleur: teinte(p, 0),
                    base: 0.0,
                    coin: Coin::Haut,
                    info: if eg {
                        format!(
                            "[{} ; {}[ : effectif {} ({})",
                            nb(c.1, 3),
                            nb(c.2, 3),
                            nb(c.3, 3),
                            pct(c.3, total)
                        )
                    } else {
                        format!(
                            "[{} ; {}[ : effectif {} ({}), hauteur {}",
                            nb(c.1, 3),
                            nb(c.2, 3),
                            nb(c.3, 3),
                            pct(c.3, total),
                            nb(d, 3)
                        )
                    },
                    poignee: Some(((xa + xb) / 2.0, yh, FormePoignee::Vertical)),
                    etiquette: Some(((xa + xb) / 2.0, yh - f * 0.35, txt, "middle", false)),
                });
            }
        }
        Genre::Courbe => {
            let Some(ay) = pl.ay.as_ref() else { return m };
            let xs = cats_num(p);
            let dec = ay.e.dec() + 1;
            for &k in &vis {
                let len = p.series[k].valeurs.len().min(n);
                for i in 0..len {
                    let v = val(p, k, i);
                    let x = match (&pl.ax, &xs) {
                        (Some(ax), Some(xs)) => ax.px(xs[i]),
                        _ => {
                            let (b0, bs) = pl.bande(i);
                            b0 + bs / 2.0
                        }
                    };
                    let y = ay.px(v);
                    let quoi = if p.series.len() > 1 {
                        format!("{} — {}", nom_serie(p, k), cat(p, i))
                    } else {
                        cat(p, i)
                    };
                    m.push(Marque {
                        forme: Forme::Point(x, y, f * 0.32),
                        serie: k,
                        idx: i,
                        couleur: teinte(p, k),
                        base: 0.0,
                        coin: Coin::Tous,
                        info: format!("{quoi} : {}", nb(v, 6)),
                        poignee: Some((x, y, FormePoignee::Vertical)),
                        etiquette: Some((x, y - f * 0.6, nb(v, dec), "middle", false)),
                    });
                }
            }
        }
        Genre::Nuage => {
            let (Some(ax), Some(ay)) = (pl.ax.as_ref(), pl.ay.as_ref()) else {
                return m;
            };
            for (i, x, y) in points(p) {
                let (px, py) = (ax.px(x), ay.px(y));
                let lib = cat(p, i);
                let nom = if lib.trim().is_empty() {
                    format!("Point {}", i + 1)
                } else {
                    lib.clone()
                };
                m.push(Marque {
                    forme: Forme::Point(px, py, f * 0.34),
                    serie: 1,
                    idx: i,
                    couleur: teinte(p, 1),
                    base: 0.0,
                    coin: Coin::Tous,
                    info: format!("{nom} : ({} ; {})", nb(x, 6), nb(y, 6)),
                    poignee: Some((px, py, FormePoignee::Rond)),
                    etiquette: (!lib.trim().is_empty())
                        .then(|| (px + f * 0.5, py - f * 0.45, lib, "start", false)),
                });
            }
        }
        Genre::Ombrothermique => {
            let (Some(ay), Some(ay2)) = (pl.ay.as_ref(), pl.ay2.as_ref()) else {
                return m;
            };
            for i in 0..n {
                let (b0, bs) = pl.bande(i);
                let mois = cat(p, i);
                if visible(p, 0) {
                    let v = val(p, 0, i);
                    let (yb, yh) = (ay.px(0.0), ay.px(v));
                    m.push(Marque {
                        forme: Forme::Rect(b0 + bs * 0.12, yh.min(yb), bs * 0.76, (yb - yh).abs()),
                        serie: 0,
                        idx: i,
                        couleur: teinte(p, 0),
                        base: 0.0,
                        coin: Coin::Haut,
                        info: format!("{mois} : {} mm de précipitations", nb(v, 2)),
                        poignee: Some((b0 + bs / 2.0, yh, FormePoignee::Vertical)),
                        etiquette: Some((b0 + bs / 2.0, yh - f * 0.35, nb(v, 1), "middle", false)),
                    });
                }
                if visible(p, 1) {
                    let t = val(p, 1, i);
                    let y = ay2.px(t);
                    m.push(Marque {
                        forme: Forme::Point(b0 + bs / 2.0, y, f * 0.32),
                        serie: 1,
                        idx: i,
                        couleur: teinte(p, 1),
                        base: 0.0,
                        coin: Coin::Tous,
                        info: format!("{mois} : {} °C", nb(t, 2)),
                        poignee: Some((b0 + bs / 2.0, y, FormePoignee::Vertical)),
                        etiquette: Some((b0 + bs / 2.0, y - f * 0.6, nb(t, 1), "middle", false)),
                    });
                }
            }
        }
        Genre::Pyramide => {
            let (Some(axg), Some(axd)) = (pl.axg.as_ref(), pl.ax.as_ref()) else {
                return m;
            };
            let total: f64 = (0..n)
                .map(|i| val(p, 0, i).abs() + val(p, 1, i).abs())
                .sum();
            for i in 0..n {
                let (b0, bs) = pl.bande(i);
                let (t0, th) = (b0 + bs * 0.08, bs * 0.84);
                for k in 0..2 {
                    if !visible(p, k) {
                        continue;
                    }
                    let v = val(p, k, i).abs();
                    let a = if k == 0 { axg } else { axd };
                    let (c0, c1) = (a.px(0.0), a.px(v));
                    m.push(Marque {
                        forme: Forme::Rect(c0.min(c1), t0, (c1 - c0).abs(), th),
                        serie: k,
                        idx: i,
                        couleur: teinte(p, k),
                        base: 0.0,
                        coin: if k == 0 { Coin::Gauche } else { Coin::Droite },
                        info: format!(
                            "{} — {} : {} ({} de la population)",
                            cat(p, i),
                            nom_serie(p, k),
                            nb(v, 6),
                            pct(v, total)
                        ),
                        poignee: Some((c1, t0 + th / 2.0, FormePoignee::Horizontal)),
                        etiquette: (th > f * 0.9).then(|| {
                            let txt = nb(v, 2);
                            if k == 0 {
                                (c1 - f * 0.25, t0 + th / 2.0 + f * 0.27, txt, "end", false)
                            } else {
                                (c1 + f * 0.25, t0 + th / 2.0 + f * 0.27, txt, "start", false)
                            }
                        }),
                    });
                }
            }
        }
        Genre::Boite => {
            let Some(ax) = pl.ax.as_ref() else { return m };
            for (j, &k) in vis.iter().enumerate() {
                let Some(st) = statistiques(&distribution(p, k)) else {
                    continue;
                };
                let (b0, bs) = pl.bande(j);
                let (xa, xb) = (ax.px(st.min), ax.px(st.max));
                m.push(Marque {
                    forme: Forme::Zone(xa - 3.0, b0 + bs * 0.2, xb - xa + 6.0, bs * 0.6),
                    serie: k,
                    idx: j,
                    couleur: teinte(p, k),
                    base: 0.0,
                    coin: Coin::Tous,
                    info: format!(
                        "{}min {} · Q1 {} · médiane {} · Q3 {} · max {}",
                        if p.series.len() > 1 {
                            format!("{} : ", nom_serie(p, k))
                        } else {
                            String::new()
                        },
                        nb(st.min, 3),
                        nb(st.q1, 3),
                        nb(st.mediane, 3),
                        nb(st.q3, 3),
                        nb(st.max, 3)
                    ),
                    poignee: None,
                    etiquette: None,
                });
            }
        }
        Genre::Circulaire => {
            let vals: Vec<f64> = (0..n).map(|i| val(p, 0, i)).collect();
            let tour = if p.demi { 180.0 } else { 360.0 };
            let ang = angles(&vals, tour);
            let total: f64 = vals.iter().map(|v| v.max(0.0)).sum();
            let (cx, cy, r, r0) = pl.disque;
            let mut a = if p.demi { PI } else { -PI / 2.0 };
            for (i, d) in ang.iter().enumerate() {
                let span = (*d as f32).to_radians();
                let (a0, a1) = (a, a + span);
                a = a1;
                if span <= 1e-6 {
                    continue;
                }
                let (mut ox, mut oy) = (0.0, 0.0);
                if p.detachee == Some(i) {
                    let am = (a0 + a1) / 2.0;
                    ox = r * 0.09 * am.cos();
                    oy = r * 0.09 * am.sin();
                }
                let am = (a0 + a1) / 2.0;
                let rl = if r0 > 0.0 { (r0 + r) / 2.0 } else { r * 0.64 };
                let v = vals[i].max(0.0);
                let txt = pct(v, total);
                let assez = span * rl > larg(&txt, f * 0.8) + 4.0 && span > 0.2;
                m.push(Marque {
                    forme: Forme::Secteur {
                        cx: cx + ox,
                        cy: cy + oy,
                        r0,
                        r,
                        a0,
                        a1,
                    },
                    serie: 0,
                    idx: i,
                    couleur: couleur(p, i),
                    base: 0.0,
                    coin: Coin::Tous,
                    info: format!(
                        "{} : {} ({}, {}°)",
                        cat(p, i),
                        nb(v, 6),
                        pct(v, total),
                        nb(*d, 1)
                    ),
                    poignee: None,
                    etiquette: assez.then(|| {
                        (
                            cx + ox + rl * am.cos(),
                            cy + oy + rl * am.sin() + f * 0.3,
                            txt,
                            "middle",
                            true,
                        )
                    }),
                });
            }
        }
    }
    m
}

fn dedans(forme: &Forme, x: f32, y: f32) -> bool {
    match *forme {
        Forme::Rect(rx, ry, rw, rh) | Forme::Zone(rx, ry, rw, rh) => {
            let (ex, ey) = ((4.0 - rw).max(0.0) / 2.0, (4.0 - rh).max(0.0) / 2.0);
            x >= rx - ex && x <= rx + rw + ex && y >= ry - ey && y <= ry + rh + ey
        }
        Forme::Point(px, py, r) => (x - px).powi(2) + (y - py).powi(2) <= (r + 5.0).powi(2),
        Forme::Secteur {
            cx,
            cy,
            r0,
            r,
            a0,
            a1,
        } => {
            let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            if d > r || d < r0 {
                return false;
            }
            let mut a = (y - cy).atan2(x - cx);
            while a < a0 {
                a += 2.0 * PI;
            }
            while a >= a0 + 2.0 * PI {
                a -= 2.0 * PI;
            }
            a <= a1
        }
    }
}

// ─────────────────────────────── Dessin ───────────────────────────────

fn chemin_secteur(cx: f32, cy: f32, r0: f32, r: f32, a0: f32, a1: f32) -> String {
    let am = (a0 + a1) / 2.0;
    let pt = |rr: f32, a: f32| (fini(cx + rr * a.cos()), fini(cy + rr * a.sin()));
    let ((x0, y0), (xm, ym), (x1, y1)) = (pt(r, a0), pt(r, am), pt(r, a1));
    if r0 > 0.5 {
        let ((u1, v1), (um, vm), (u0, v0)) = (pt(r0, a1), pt(r0, am), pt(r0, a0));
        format!(
            "M{x0:.2} {y0:.2} A{r:.2} {r:.2} 0 0 1 {xm:.2} {ym:.2} A{r:.2} {r:.2} 0 0 1 {x1:.2} {y1:.2} L{u1:.2} {v1:.2} A{r0:.2} {r0:.2} 0 0 0 {um:.2} {vm:.2} A{r0:.2} {r0:.2} 0 0 0 {u0:.2} {v0:.2} Z"
        )
    } else {
        format!("M{:.2} {:.2} L{x0:.2} {y0:.2} A{r:.2} {r:.2} 0 0 1 {xm:.2} {ym:.2} A{r:.2} {r:.2} 0 0 1 {x1:.2} {y1:.2} Z", fini(cx), fini(cy))
    }
}

/// Ligne de grille en pointillés doux ; le zéro reste en trait plein.
fn trait_grille(x1: f32, y1: f32, x2: f32, y2: f32, zero: bool) -> String {
    if zero {
        return ligne(x1, y1, x2, y2, ENCRE2, 1.1);
    }
    format!(
        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{GRILLE}" stroke-width="0.9" stroke-dasharray="2.5 3.5" stroke-linecap="round"/>"#,
        fini(x1),
        fini(y1),
        fini(x2),
        fini(y2)
    )
}

/// Rectangle aux coins arrondis d'un seul côté (le bout de la barre).
fn chemin_barre(x: f32, y: f32, w: f32, h: f32, coin: Coin) -> String {
    let (x, y, w, h) = (fini(x), fini(y), fini(w).max(0.0), fini(h).max(0.0));
    let r = (w.min(h) * 0.5)
        .min(w.max(h) * 0.5)
        .min(5.0)
        .min(w * 0.35)
        .max(0.0);
    let r = if matches!(coin, Coin::Haut | Coin::Bas) {
        r.min(h)
    } else {
        r.min(w)
    };
    let (tl, tr, br, bl) = match coin {
        Coin::Tous => (r, r, r, r),
        Coin::Aucun => (0.0, 0.0, 0.0, 0.0),
        Coin::Haut => (r, r, 0.0, 0.0),
        Coin::Bas => (0.0, 0.0, r, r),
        Coin::Gauche => (r, 0.0, 0.0, r),
        Coin::Droite => (0.0, r, r, 0.0),
    };
    format!(
        "M{:.2} {y:.2} H{:.2} A{tr:.2} {tr:.2} 0 0 1 {:.2} {:.2} V{:.2} A{br:.2} {br:.2} 0 0 1 {:.2} {:.2} H{:.2} A{bl:.2} {bl:.2} 0 0 1 {x:.2} {:.2} V{:.2} A{tl:.2} {tl:.2} 0 0 1 {:.2} {y:.2} Z",
        x + tl,
        x + w - tr,
        x + w,
        y + tr,
        y + h - br,
        x + w - br,
        y + h,
        x + bl,
        y + h - bl,
        y + tl,
        x + tl
    )
}

/// Texte du surtitre : celui saisi, sinon le type de graphique (sauf si le titre le dit déjà).
fn surtitre(p: &Props) -> Option<String> {
    let t = p.surtitre.trim();
    if !t.is_empty() {
        return Some(t.to_uppercase());
    }
    let d = surtitre_defaut(p.genre, p.demi);
    (!p.titre.to_lowercase().contains(&d.to_lowercase())).then(|| d.to_uppercase())
}

fn surtitre_defaut(genre: Genre, demi: bool) -> &'static str {
    match genre {
        Genre::Barres => "Diagramme en barres",
        Genre::Histogramme => "Histogramme",
        Genre::Circulaire if demi => "Diagramme semi-circulaire",
        Genre::Circulaire => "Diagramme circulaire",
        Genre::Courbe => "Courbe d'évolution",
        Genre::Nuage => "Nuage de points",
        Genre::Ombrothermique => "Diagramme ombrothermique",
        Genre::Boite => "Boîte à moustaches",
        Genre::Pyramide => "Pyramide des âges",
    }
}

/// Graduations horizontales (grille et étiquettes) d'un axe vertical.
fn grille_y(s: &mut String, pl: &Plan, ay: &Axe, droite: bool, grille: bool) {
    let f = pl.f;
    let d = ay.e.dec();
    for t in &ay.ticks {
        let y = ay.px(*t);
        if grille {
            s.push_str(&trait_grille(pl.z[0], y, pl.z[2], y, t.abs() < 1e-12));
        }
        let (x, an) = if droite {
            (pl.z[2] + f * 0.4, "start")
        } else {
            (pl.z[0] - f * 0.4, "end")
        };
        s.push_str(&texte(
            x,
            y + f * 0.28,
            f * 0.8,
            ENCRE2,
            an,
            false,
            &nb(*t, d),
        ));
    }
}

/// Graduations verticales (grille et étiquettes sous la zone) d'un axe horizontal.
fn grille_x(s: &mut String, pl: &Plan, ax: &Axe, grille: bool, fmt: &dyn Fn(f64) -> String) {
    let f = pl.f;
    let mut libs: Vec<(f32, String)> = Vec::new();
    for t in &ax.ticks {
        let x = ax.px(*t);
        if grille {
            s.push_str(&trait_grille(x, pl.z[1], x, pl.z[3], t.abs() < 1e-12));
        }
        libs.push((x, fmt(*t)));
    }
    if ax.b < ax.a {
        libs.reverse();
    }
    let mut dernier = f32::NEG_INFINITY;
    for (x, lib) in libs {
        let lw = larg(&lib, f * 0.8);
        if x - lw / 2.0 >= dernier + f * 0.4 {
            s.push_str(&texte(
                x,
                pl.z[3] + f * 1.15,
                f * 0.8,
                ENCRE2,
                "middle",
                false,
                &lib,
            ));
            dernier = x + lw / 2.0;
        }
    }
}

/// Étiquettes des catégories sous la zone (bandes horizontales).
fn categories_x(s: &mut String, pl: &Plan, p: &Props) {
    let f = pl.f;
    let n = pl.bandes;
    let (_, bw) = pl.bande(0);
    let maxl = (0..n)
        .map(|i| larg(&cat(p, i), f * 0.8))
        .fold(0.0, f32::max);
    let mut k = 1;
    while k < n && bw * (k as f32) < maxl.min(f * 3.5) + 4.0 {
        k += 1;
    }
    for i in (0..n).step_by(k) {
        let (b0, bs) = pl.bande(i);
        let lib = tronque(&cat(p, i), bs * k as f32 - 4.0, f * 0.8);
        s.push_str(&texte(
            b0 + bs / 2.0,
            pl.z[3] + f * 1.15,
            f * 0.8,
            ENCRE2,
            "middle",
            false,
            &lib,
        ));
    }
}

fn titres_axes(s: &mut String, pl: &Plan, gauche: &str, bas: &str) {
    let f = pl.f;
    if !bas.trim().is_empty() {
        s.push_str(&texte(
            (pl.z[0] + pl.z[2]) / 2.0,
            pl.z[3] + f * 2.6,
            f * 0.85,
            ENCRE2,
            "middle",
            true,
            &tronque(bas, pl.w - 2.0 * pl.pad, f * 0.85),
        ));
    }
    if !gauche.trim().is_empty() {
        s.push_str(&texte_tourne(
            pl.pad + f * 0.7,
            (pl.z[1] + pl.z[3]) / 2.0,
            f * 0.85,
            ENCRE2,
            &tronque(gauche, pl.z[3] - pl.z[1], f * 0.85),
        ));
    }
}

fn message(s: &mut String, pl: &Plan, txt: &str) {
    let f = pl.f;
    s.push_str(&texte(
        (pl.z[0] + pl.z[2]) / 2.0,
        (pl.z[1] + pl.z[3]) / 2.0,
        f,
        PALE,
        "middle",
        false,
        &tronque(txt, pl.w - 2.0 * pl.pad, f),
    ));
}

fn dessine_marques(s: &mut String, p: &Props, pl: &Plan, ms: &[Marque]) {
    dessine_formes(s, ms, |_| true);
    dessine_etiquettes(s, p, pl, ms);
}

fn dessine_formes(s: &mut String, ms: &[Marque], garder: impl Fn(&Marque) -> bool) {
    for mq in ms.iter().filter(|m| garder(m)) {
        match mq.forme {
            Forme::Rect(x, y, w, h) => {
                let bord = if mq.coin == Coin::Aucun {
                    r##" stroke="#FFFFFF" stroke-width="1""##
                } else {
                    ""
                };
                s.push_str(&format!(
                    r#"<path d="{}" fill="{}"{bord}/>"#,
                    chemin_barre(x, y, w, h, mq.coin),
                    mq.couleur
                ));
            }
            Forme::Point(x, y, r) => {
                s.push_str(&format!(r##"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{}" stroke="#FFFFFF" stroke-width="2"/>"##, fini(x), fini(y), r * 1.12, mq.couleur));
            }
            Forme::Secteur {
                cx,
                cy,
                r0,
                r,
                a0,
                a1,
            } => {
                s.push_str(&format!(r##"<path d="{}" fill="{}" stroke="#FFFFFF" stroke-width="2.5" stroke-linejoin="round"/>"##, chemin_secteur(cx, cy, r0, r, a0, a1), mq.couleur));
            }
            Forme::Zone(..) => {}
        }
    }
}

fn dessine_etiquettes(s: &mut String, p: &Props, pl: &Plan, ms: &[Marque]) {
    let toujours = p.genre == Genre::Circulaire;
    if p.etiquettes || toujours {
        let f = pl.f;
        for mq in ms {
            if let Some((x, y, t, an, dedans)) = &mq.etiquette {
                if *dedans {
                    s.push_str(&texte(*x, *y, f * 0.75, sur(&mq.couleur), an, true, t));
                } else {
                    s.push_str(&texte(*x, *y, f * 0.75, ENCRE, an, true, t));
                }
            }
        }
    }
}

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let (w, h) = (sain(w, 400.0), sain(h, 300.0));
    let pl = plan(p, w, h);
    let f = pl.f;
    let amb = ambiance(p);
    let (accent, fond, surligne) = (hex(amb.accent), hex(amb.fond), hex(amb.surligne));
    let mut s = carte(w, h);
    if let Some(y) = pl.y_titre {
        let ks = f * 0.68;
        if let Some(k) = surtitre(p) {
            s.push_str(&format!(
            r#"<text x="{:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" font-weight="bold" letter-spacing="{:.2}" fill="{accent}">{}</text>"#,
            pl.pad,
            y - f * 1.5,
            ks,
            ks * 0.14,
            esc(&tronque(&k, (w - 2.0 * pl.pad) / 1.15, ks))
        ));
        }
        s.push_str(&format!(
            r#"<text x="{:.2}" y="{:.2}" font-family="{TITRES}" font-size="{:.2}" font-weight="bold" fill="{ENCRE}">{}</text>"#,
            pl.pad,
            y,
            f * 1.3,
            esc(&tronque(&p.titre, w - 2.0 * pl.pad, f * 1.3 * 0.95))
        ));
        s.push_str(&rect(
            pl.pad,
            y + f * 0.5,
            f * 2.2,
            f * 0.24,
            &accent,
            &format!(r#" rx="{:.2}""#, f * 0.12),
        ));
    }
    for it in &pl.legende {
        let sw = f * 0.8;
        let c = if it.actif { it.couleur.as_str() } else { TRAIT };
        let (py, ph) = (it.y + it.h * 0.1, it.h * 0.8);
        let yc = py + ph / 2.0;
        if it.actif {
            s.push_str(&rect(
                it.x,
                py,
                it.w,
                ph,
                c,
                &format!(r#" rx="{:.2}" fill-opacity="0.12""#, ph / 2.0),
            ));
        } else {
            s.push_str(&rect(
                it.x,
                py,
                it.w,
                ph,
                "none",
                &format!(
                    r#" rx="{:.2}" stroke="{TRAIT}" stroke-width="1" stroke-dasharray="3 2""#,
                    ph / 2.0
                ),
            ));
        }
        let x0 = it.x + f * 0.55;
        if it.trait_ {
            s.push_str(&format!(r#"<line x1="{:.2}" y1="{yc:.2}" x2="{:.2}" y2="{yc:.2}" stroke="{c}" stroke-width="2.4" stroke-linecap="round"/>"#, x0, x0 + sw));
            s.push_str(&format!(r##"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{c}" stroke="#FFFFFF" stroke-width="1.2"/>"##, x0 + sw / 2.0, yc, sw * 0.3));
        } else {
            s.push_str(&format!(
                r#"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{c}"/>"#,
                x0 + sw * 0.4,
                yc,
                sw * 0.4
            ));
        }
        s.push_str(&texte(
            x0 + sw + f * 0.35,
            yc + f * 0.3,
            f * 0.82,
            if it.actif { ENCRE } else { PALE },
            "start",
            it.actif,
            &it.libelle,
        ));
    }
    // Zone de tracé sur un fond doux, comme les encadrés des fiches.
    if p.genre != Genre::Circulaire {
        let z = pl.z;
        s.push_str(&rect(
            z[0],
            z[1],
            z[2] - z[0],
            z[3] - z[1],
            &fond,
            &format!(r#" rx="{:.2}" fill-opacity="0.55""#, f * 0.5),
        ));
    }
    let ms = marques(p, &pl);
    let n = n_lignes(p);
    let z = pl.z;
    match p.genre {
        Genre::Barres
        | Genre::Histogramme
        | Genre::Courbe
        | Genre::Ombrothermique
        | Genre::Nuage => {
            if p.genre == Genre::Barres && p.horizontal {
                if let Some(ax) = &pl.ax {
                    let d = ax.e.dec();
                    grille_x(&mut s, &pl, ax, true, &|t| nb(t, d));
                }
                for i in 0..n {
                    let (b0, bs) = pl.bande(i);
                    s.push_str(&texte(
                        z[0] - f * 0.4,
                        b0 + bs / 2.0 + f * 0.28,
                        f * 0.8,
                        ENCRE2,
                        "end",
                        false,
                        &tronque(&cat(p, i), pl.w * 0.3, f * 0.8),
                    ));
                }
                titres_axes(&mut s, &pl, &p.titre_x, &p.titre_y);
            } else {
                if p.genre == Genre::Ombrothermique {
                    if let (Some(ay), Some(ay2)) = (&pl.ay, &pl.ay2) {
                        // Mois secs : P < 2T, en fond orangé.
                        for i in 0..n {
                            if val(p, 0, i) < 2.0 * val(p, 1, i) {
                                let (b0, bs) = pl.bande(i);
                                s.push_str(&rect(
                                    b0,
                                    z[1],
                                    bs,
                                    z[3] - z[1],
                                    &surligne,
                                    r#" fill-opacity="0.45""#,
                                ));
                            }
                        }
                        grille_y(&mut s, &pl, ay, false, true);
                        grille_y(&mut s, &pl, ay2, true, false);
                        let c0 = teinte(p, 0);
                        let c1 = teinte(p, 1);
                        s.push_str(&texte_tourne(
                            pl.pad + f * 0.7,
                            (z[1] + z[3]) / 2.0,
                            f * 0.85,
                            &c0,
                            &tronque(&nom_serie(p, 0), z[3] - z[1], f * 0.85),
                        ));
                        s.push_str(&texte_tourne(
                            w - pl.pad - f * 0.5,
                            (z[1] + z[3]) / 2.0,
                            f * 0.85,
                            &c1,
                            &tronque(&nom_serie(p, 1), z[3] - z[1], f * 0.85),
                        ));
                    }
                } else if let Some(ay) = &pl.ay {
                    grille_y(&mut s, &pl, ay, false, true);
                }
                match &pl.ax {
                    Some(ax) => {
                        let d = ax.e.dec();
                        if p.genre == Genre::Histogramme {
                            grille_x(&mut s, &pl, ax, false, &|t| nb(t, 3));
                        } else {
                            grille_x(&mut s, &pl, ax, p.genre == Genre::Nuage, &|t| nb(t, d));
                        }
                    }
                    None => categories_x(&mut s, &pl, p),
                }
                let gauche = if p.genre == Genre::Ombrothermique {
                    ""
                } else {
                    p.titre_y.as_str()
                };
                titres_axes(&mut s, &pl, gauche, &p.titre_x);
            }
            // Axe de base seulement : la grille en pointillés suffit pour lire les valeurs.
            s.push_str(&format!(r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{ENCRE2}" stroke-width="1.4" stroke-linecap="round"/>"#, z[0], z[3], z[2], z[3]));
            if p.genre == Genre::Nuage {
                s.push_str(&ligne(z[0], z[1], z[0], z[3], ENCRE2, 1.0));
            }
            if n == 0 || (p.genre == Genre::Nuage && p.series.len() < 2) {
                message(
                    &mut s,
                    &pl,
                    if p.genre == Genre::Nuage {
                        "Saisis deux colonnes : x et y"
                    } else {
                        "Aucune donnée"
                    },
                );
            }
            // Barres d'abord, puis les courbes qui relient les points, puis les points.
            dessine_formes(&mut s, &ms, |m| !matches!(m.forme, Forme::Point(..)));
            if matches!(p.genre, Genre::Courbe | Genre::Ombrothermique) {
                let series: Vec<usize> = if p.genre == Genre::Courbe {
                    visibles(p)
                } else {
                    vec![1]
                };
                for k in series {
                    let mut pts: Vec<(f32, f32)> = ms
                        .iter()
                        .filter(|m| m.serie == k)
                        .filter_map(|m| {
                            if let Forme::Point(x, y, _) = m.forme {
                                Some((x, y))
                            } else {
                                None
                            }
                        })
                        .collect();
                    if p.genre == Genre::Courbe && pl.ax.is_some() {
                        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
                    }
                    if pts.len() >= 2 {
                        let c = teinte(p, k);
                        let d: Vec<String> =
                            pts.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect();
                        // Une seule courbe : aire dégradée dessous.
                        if p.genre == Genre::Courbe && visibles(p).len() == 1 {
                            let id = format!("aire{}", c.trim_start_matches('#'));
                            let (xa, xb) = (pts[0].0, pts[pts.len() - 1].0);
                            s.push_str(&format!(
                                r#"<defs><linearGradient id="{id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{c}" stop-opacity="0.26"/><stop offset="1" stop-color="{c}" stop-opacity="0.02"/></linearGradient></defs><path d="M{xa:.2},{:.2} L{} L{xb:.2},{:.2} Z" fill="url(#{id})"/>"#,
                                z[3],
                                d.join(" L"),
                                z[3]
                            ));
                        }
                        s.push_str(&format!(r#"<polyline points="{}" fill="none" stroke="{c}" stroke-width="2.8" stroke-linejoin="round" stroke-linecap="round"/>"#, d.join(" ")));
                    }
                }
            }
            if p.genre == Genre::Nuage && p.regression {
                if let (Some(d), Some(ax), Some(ay)) = (droite(p), &pl.ax, &pl.ay) {
                    // Segment de la droite découpé au cadre.
                    let (mut xa, mut xb) = (ax.e.lo, ax.e.hi);
                    if d.a.abs() > 1e-300 {
                        let (u, v) = ((ay.e.lo - d.b) / d.a, (ay.e.hi - d.b) / d.a);
                        xa = xa.max(u.min(v));
                        xb = xb.min(u.max(v));
                    }
                    if xb > xa && xa.is_finite() && xb.is_finite() {
                        s.push_str(&format!(
                            r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{accent}" stroke-width="2.4" stroke-linecap="round"/>"#,
                            fini(ax.px(xa)),
                            fini(ay.px(d.a * xa + d.b)),
                            fini(ax.px(xb)),
                            fini(ay.px(d.a * xb + d.b))
                        ));
                    }
                    if p.stats {
                        let pts: Vec<(f64, f64)> = points(p).iter().map(|q| (q.1, q.2)).collect();
                        if let Some((mx, my)) = moyennes(&pts) {
                            let (gx, gy) = (ax.px(mx), ay.px(my));
                            let r = f * 0.4;
                            s.push_str(&format!(r#"<path d="M{:.2} {:.2} L{:.2} {:.2} L{:.2} {:.2} L{:.2} {:.2} Z" fill="{ENCRE}"/>"#, gx, gy - r, gx + r, gy, gx, gy + r, gx - r, gy));
                            s.push_str(&texte(
                                gx + r + 2.0,
                                gy - r,
                                f * 0.8,
                                ENCRE,
                                "start",
                                true,
                                "G",
                            ));
                        }
                    }
                }
            }
            dessine_formes(&mut s, &ms, |m| matches!(m.forme, Forme::Point(..)));
            dessine_etiquettes(&mut s, p, &pl, &ms);
        }
        Genre::Boite => {
            if let Some(ax) = &pl.ax {
                let d = ax.e.dec();
                grille_x(&mut s, &pl, ax, true, &|t| nb(t, d));
            }
            s.push_str(&ligne(z[0], z[3], z[2], z[3], ENCRE2, 1.4));
            titres_axes(&mut s, &pl, "", &p.titre_x);
            if ms.is_empty() {
                message(&mut s, &pl, "Aucune donnée");
            }
            if let Some(ax) = &pl.ax {
                for mq in &ms {
                    let Some(st) = statistiques(&distribution(p, mq.serie)) else {
                        continue;
                    };
                    let (b0, bs) = pl.bande(mq.idx);
                    let yc = b0 + bs / 2.0;
                    let hb = (bs * 0.5).min(f * 2.6);
                    let c = mq.couleur.as_str();
                    let (xmin, x1, xm, x3, xmax) = (
                        ax.px(st.min),
                        ax.px(st.q1),
                        ax.px(st.mediane),
                        ax.px(st.q3),
                        ax.px(st.max),
                    );
                    s.push_str(&ligne(xmin, yc, x1, yc, ENCRE2, 1.4));
                    s.push_str(&ligne(x3, yc, xmax, yc, ENCRE2, 1.4));
                    s.push_str(&ligne(
                        xmin,
                        yc - hb * 0.3,
                        xmin,
                        yc + hb * 0.3,
                        ENCRE2,
                        1.4,
                    ));
                    s.push_str(&ligne(
                        xmax,
                        yc - hb * 0.3,
                        xmax,
                        yc + hb * 0.3,
                        ENCRE2,
                        1.4,
                    ));
                    s.push_str(&rect(
                        x1,
                        yc - hb / 2.0,
                        x3 - x1,
                        hb,
                        c,
                        &format!(
                            r#" fill-opacity="0.22" stroke="{c}" stroke-width="1.8" rx="{:.2}""#,
                            (hb * 0.18).min(6.0)
                        ),
                    ));
                    s.push_str(&ligne(xm, yc - hb / 2.0, xm, yc + hb / 2.0, c, 2.6));
                    if p.series.len() > 1 {
                        s.push_str(&texte(
                            z[0] - f * 0.6,
                            yc + f * 0.28,
                            f * 0.8,
                            ENCRE,
                            "end",
                            true,
                            &tronque(&nom_serie(p, mq.serie), pl.w * 0.28, f * 0.8),
                        ));
                    }
                    if p.etiquettes {
                        let ty = yc - hb / 2.0 - f * 0.35;
                        let mut dernier = f32::NEG_INFINITY;
                        for (x, v) in [
                            (xmin, st.min),
                            (x1, st.q1),
                            (xm, st.mediane),
                            (x3, st.q3),
                            (xmax, st.max),
                        ] {
                            let t = nb(v, 2);
                            let lw = larg(&t, f * 0.72);
                            if x - lw / 2.0 > dernier + 2.0 {
                                s.push_str(&texte(x, ty, f * 0.72, ENCRE2, "middle", false, &t));
                                dernier = x + lw / 2.0;
                            }
                        }
                    }
                }
            }
        }
        Genre::Pyramide => {
            if let (Some(axg), Some(axd)) = (&pl.axg, &pl.ax) {
                let d = axd.e.dec();
                grille_x(&mut s, &pl, axg, true, &|t| nb(t, d));
                grille_x(&mut s, &pl, axd, true, &|t| nb(t, d));
                let (g0, g1) = (axg.a, axd.a);
                for i in 0..n {
                    let (b0, bs) = pl.bande(i);
                    if bs >= f * 0.85 || i % ((f * 0.9 / bs.max(0.1)).ceil() as usize).max(1) == 0 {
                        s.push_str(&texte(
                            (g0 + g1) / 2.0,
                            b0 + bs / 2.0 + f * 0.27,
                            f * 0.75,
                            ENCRE2,
                            "middle",
                            false,
                            &tronque(&cat(p, i), g1 - g0 - 4.0, f * 0.75),
                        ));
                    }
                }
                s.push_str(&ligne(z[0], z[3], g0, z[3], ENCRE2, 1.0));
                s.push_str(&ligne(g1, z[3], z[2], z[3], ENCRE2, 1.0));
                s.push_str(&ligne(g0, z[1], g0, z[3], ENCRE2, 1.0));
                s.push_str(&ligne(g1, z[1], g1, z[3], ENCRE2, 1.0));
                if !p.titre_y.trim().is_empty() {
                    s.push_str(&texte(
                        (g0 + g1) / 2.0,
                        z[1] - f * 0.3,
                        f * 0.75,
                        ENCRE2,
                        "middle",
                        true,
                        &tronque(&p.titre_y, g1 - g0 + f * 2.0, f * 0.75),
                    ));
                }
            }
            titres_axes(&mut s, &pl, "", &p.titre_x);
            if n == 0 {
                message(&mut s, &pl, "Aucune donnée");
            }
            dessine_marques(&mut s, p, &pl, &ms);
        }
        Genre::Circulaire => {
            let (cx, cy, r, r0) = pl.disque;
            if ms.is_empty() {
                let fond = if p.demi {
                    chemin_secteur(cx, cy, r0, r, PI, 2.0 * PI)
                } else {
                    chemin_secteur(cx, cy, 0.0, r, -PI / 2.0, 1.5 * PI)
                };
                s.push_str(&format!(r#"<path d="{fond}" fill="{GRILLE}"/>"#));
                s.push_str(&texte(
                    cx,
                    cy - if p.demi { r * 0.2 } else { 0.0 },
                    f,
                    PALE,
                    "middle",
                    false,
                    "Aucune donnée",
                ));
            }
            dessine_marques(&mut s, p, &pl, &ms);
            // Au centre de l'anneau : l'effectif total.
            if r0 > 0.0 && !ms.is_empty() {
                let total: f64 = (0..n).map(|i| val(p, 0, i).max(0.0)).sum();
                let ty = if p.demi { cy - f * 0.5 } else { cy + f * 0.3 };
                s.push_str(&format!(
                    r#"<text x="{cx:.2}" y="{ty:.2}" font-family="{TITRES}" font-size="{:.2}" font-weight="bold" fill="{ENCRE}" text-anchor="middle">{}</text>"#,
                    (r0 * 0.42).min(f * 1.9),
                    esc(&nb(total, 2))
                ));
                s.push_str(&texte(
                    cx,
                    ty - (r0 * 0.42).min(f * 1.9) - f * 0.15,
                    f * 0.62,
                    &accent,
                    "middle",
                    true,
                    "TOTAL",
                ));
            }
            if p.tableau {
                tableau_proportionnalite(&mut s, p, &pl);
            }
        }
    }
    // Lignes sous le graphique, dans un encadré « à retenir » aux couleurs de l'ambiance.
    if !pl.lignes.is_empty() {
        let n = pl.lignes.len() as f32;
        let (top, bh) = (pl.y_lignes - f * 1.15, (n - 1.0) * f * 1.45 + f * 1.75);
        s.push_str(&rect(
            pl.pad,
            top,
            w - 2.0 * pl.pad,
            bh,
            &fond,
            &format!(r#" rx="{:.2}""#, f * 0.6),
        ));
        s.push_str(&rect(
            pl.pad + f * 0.35,
            top + f * 0.4,
            f * 0.26,
            bh - f * 0.8,
            &accent,
            &format!(r#" rx="{:.2}""#, f * 0.13),
        ));
    }
    for (k, (t, gras)) in pl.lignes.iter().enumerate() {
        s.push_str(&texte(
            pl.pad + f * 1.0,
            pl.y_lignes + k as f32 * f * 1.45,
            f * 0.85,
            if *gras { ENCRE } else { ENCRE2 },
            "start",
            *gras,
            t,
        ));
    }
    s
}

/// Tableau de proportionnalité effectif → fréquence → angle.
fn tableau_proportionnalite(s: &mut String, p: &Props, pl: &Plan) {
    let f = pl.f;
    let n = n_lignes(p);
    let vals: Vec<f64> = (0..n).map(|i| val(p, 0, i)).collect();
    let tour = if p.demi { 180.0 } else { 360.0 };
    let ang = angles(&vals, tour);
    let total: f64 = vals.iter().map(|v| v.max(0.0)).sum();
    let (x0, x1) = (pl.pad, pl.w - pl.pad);
    let lw = x1 - x0;
    let cols = [x0 + lw * 0.42, x0 + lw * 0.62, x0 + lw * 0.81, x1];
    let rh = f * 1.55;
    let mut y = pl.y_table + f * 0.2;
    let tl = f * 0.78;
    let entetes = ["Effectif", "Fréquence", "Angle"];
    s.push_str(&rect(x0, y, lw, rh, &hex(ambiance(p).fond), r#" rx="4""#));
    s.push_str(&texte(
        x0 + f * 0.4,
        y + rh * 0.68,
        tl,
        ENCRE,
        "start",
        true,
        &tronque(Genre::Circulaire.colonne(), lw * 0.4, tl),
    ));
    for (k, e) in entetes.iter().enumerate() {
        s.push_str(&texte(
            cols[k + 1] - f * 0.4,
            y + rh * 0.68,
            tl,
            ENCRE,
            "end",
            true,
            &tronque(e, lw * 0.19, tl),
        ));
    }
    y += rh;
    for i in 0..=n {
        let (lib, v, a, gras) = if i < n {
            (cat(p, i), vals[i].max(0.0), ang[i], false)
        } else {
            (
                "Total".to_string(),
                total,
                if total > 0.0 { tour } else { 0.0 },
                true,
            )
        };
        if i < n {
            s.push_str(&rect(
                x0 + f * 0.4,
                y + rh / 2.0 - f * 0.3,
                f * 0.6,
                f * 0.6,
                &couleur(p, i),
                r#" rx="1.5""#,
            ));
        }
        let dx = if i < n { f * 1.3 } else { f * 0.4 };
        s.push_str(&texte(
            x0 + dx,
            y + rh * 0.68,
            tl,
            ENCRE,
            "start",
            gras,
            &tronque(&lib, lw * 0.42 - dx - 2.0, tl),
        ));
        s.push_str(&texte(
            cols[1] - f * 0.4,
            y + rh * 0.68,
            tl,
            ENCRE,
            "end",
            gras,
            &nb(v, 2),
        ));
        s.push_str(&texte(
            cols[2] - f * 0.4,
            y + rh * 0.68,
            tl,
            ENCRE,
            "end",
            gras,
            &pct(v, total),
        ));
        s.push_str(&texte(
            cols[3] - f * 0.4,
            y + rh * 0.68,
            tl,
            ENCRE,
            "end",
            gras,
            &format!("{}°", nb(a, 1)),
        ));
        s.push_str(&ligne(x0, y, x1, y, TRAIT, 0.8));
        y += rh;
    }
    s.push_str(&ligne(x0, y, x1, y, TRAIT, 0.8));
}

// ─────────────────────────────── Vivant ───────────────────────────────

const CODE: usize = 10_000;

/// Pas d'arrondi des valeurs glissées : un dixième de graduation, entier si la série l'est.
fn arrondi(v: f64, pas_axe: f64, entiers: bool) -> f64 {
    let mut pas = joli(pas_axe / 10.0);
    if entiers {
        pas = pas.max(1.0);
    }
    let r = (v / pas).round() * pas;
    if r.is_finite() {
        r
    } else {
        0.0
    }
}

fn entiers(p: &Props, s: usize) -> bool {
    p.series
        .get(s)
        .map(|s| s.valeurs.iter().all(|v| v.fract() == 0.0))
        .unwrap_or(true)
}

fn ecrire(p: &mut Props, s: usize, i: usize, v: f64) {
    if let Some(se) = p.series.get_mut(s) {
        if se.valeurs.len() <= i {
            se.valeurs.resize(i + 1, 0.0);
        }
        let v = v.clamp(-1e12, 1e12) as f32;
        se.valeurs[i] = fini(v);
    }
}

impl Vivant for Props {
    fn poignees(&self, w: f32, h: f32) -> Vec<Poignee> {
        let pl = plan(self, w, h);
        marques(self, &pl)
            .into_iter()
            .filter_map(|m| {
                let (x, y, forme) = m.poignee?;
                let aide = if forme == FormePoignee::Rond {
                    "Déplacer le point"
                } else {
                    "Glisser pour changer la valeur"
                };
                Some(Poignee::new(m.serie * CODE + m.idx, x, y, forme, aide))
            })
            .collect()
    }

    fn deplacer(&mut self, id: usize, x: f32, y: f32, w: f32, h: f32) -> bool {
        let pl = plan(self, w, h);
        let (s, i) = (id / CODE, id % CODE);
        let ms = marques(self, &pl);
        let Some(mq) = ms
            .iter()
            .find(|m| m.serie == s && m.idx == i && m.poignee.is_some())
        else {
            return false;
        };
        let base = mq.base;
        let avant = self.clone();
        // L'échelle reste figée tant que la valeur ne sort pas du cadre.
        if let Some(av) = pl.axe_valeurs(self) {
            if self.cadre_v.is_none() {
                self.cadre_v = Some(av.e.tableau());
            }
        }
        let ent = entiers(self, s);
        match self.genre {
            Genre::Barres => {
                let (a, pos) = if self.horizontal {
                    (pl.ax.as_ref(), x)
                } else {
                    (pl.ay.as_ref(), y)
                };
                let Some(a) = a else { return false };
                let v = arrondi(a.val(pos) - base, a.e.pas, ent);
                ecrire(self, s, i, v);
            }
            Genre::Histogramme => {
                let (Some(ay), Some(c)) =
                    (pl.ay.as_ref(), classes(self).into_iter().find(|c| c.0 == i))
                else {
                    return false;
                };
                let d = ay.val(y).max(0.0);
                let eg = classes_egales(&classes(self));
                let eff = if eg { d } else { d * (c.2 - c.1) };
                let pas = if eg { ay.e.pas } else { ay.e.pas * (c.2 - c.1) };
                ecrire(self, s, i, arrondi(eff, pas, ent).max(0.0));
            }
            Genre::Courbe => {
                let Some(ay) = pl.ay.as_ref() else {
                    return false;
                };
                ecrire(self, s, i, arrondi(ay.val(y), ay.e.pas, ent));
            }
            Genre::Nuage => {
                let (Some(ax), Some(ay)) = (pl.ax.as_ref(), pl.ay.as_ref()) else {
                    return false;
                };
                if self.cadre_x.is_none() {
                    self.cadre_x = Some(ax.e.tableau());
                }
                let (ex, ey) = (entiers(self, 0), entiers(self, 1));
                ecrire(self, 0, i, arrondi(ax.val(x), ax.e.pas, ex));
                ecrire(self, 1, i, arrondi(ay.val(y), ay.e.pas, ey));
            }
            Genre::Ombrothermique => {
                if s == 0 {
                    let Some(ay) = pl.ay.as_ref() else {
                        return false;
                    };
                    ecrire(self, 0, i, arrondi(ay.val(y), ay.e.pas, ent).max(0.0));
                } else {
                    let Some(ay2) = pl.ay2.as_ref() else {
                        return false;
                    };
                    ecrire(self, 1, i, arrondi(ay2.val(y), ay2.e.pas, ent));
                }
            }
            Genre::Pyramide => {
                let a = if s == 0 {
                    pl.axg.as_ref()
                } else {
                    pl.ax.as_ref()
                };
                let Some(a) = a else { return false };
                ecrire(self, s, i, arrondi(a.val(x), a.e.pas, ent).max(0.0));
            }
            Genre::Circulaire | Genre::Boite => return false,
        }
        // Hors du cadre : l'échelle se recalcule.
        let (mn, mx) = domaine_valeurs(self);
        if let Some(c) = self.cadre_v {
            if !Echelle::depuis(c)
                .map(|e| e.contient(mn, mx))
                .unwrap_or(false)
            {
                self.cadre_v = None;
            }
        }
        let (a, b) = domaine_x(self);
        if let Some(c) = self.cadre_x {
            if !Echelle::depuis(c)
                .map(|e| e.contient(a, b))
                .unwrap_or(false)
            {
                self.cadre_x = None;
            }
        }
        *self != avant
    }

    fn cliquer(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let pl = plan(self, w, h);
        for it in &pl.legende {
            if x >= it.x && x <= it.x + it.w && y >= it.y && y <= it.y + it.h {
                return match it.cible {
                    Cible::Serie(k) => match self.series.get_mut(k) {
                        Some(s) => {
                            s.visible = !s.visible;
                            true
                        }
                        None => false,
                    },
                    Cible::Part(k) => {
                        self.detachee = if self.detachee == Some(k) {
                            None
                        } else {
                            Some(k)
                        };
                        true
                    }
                };
            }
        }
        if self.genre == Genre::Circulaire {
            if let Some(mq) = marques(self, &pl)
                .iter()
                .rev()
                .find(|m| dedans(&m.forme, x, y))
            {
                self.detachee = if self.detachee == Some(mq.idx) {
                    None
                } else {
                    Some(mq.idx)
                };
                return true;
            }
        }
        false
    }

    fn survol(&self, x: f32, y: f32, w: f32, h: f32) -> Option<String> {
        let pl = plan(self, w, h);
        for it in &pl.legende {
            if x >= it.x && x <= it.x + it.w && y >= it.y && y <= it.y + it.h {
                return Some(match it.cible {
                    Cible::Serie(_) if it.actif => {
                        format!("Cliquer pour masquer « {} »", it.libelle)
                    }
                    Cible::Serie(_) => format!("Cliquer pour afficher « {} »", it.libelle),
                    Cible::Part(_) => format!("Cliquer pour détacher « {} »", it.libelle),
                });
            }
        }
        marques(self, &pl)
            .into_iter()
            .rev()
            .find(|m| dedans(&m.forme, x, y))
            .map(|m| m.info)
    }
}

// ─────────────────────────────── Collage ───────────────────────────────

/// Un tableau collé depuis un tableur.
#[derive(Clone, Debug, PartialEq)]
pub struct Collage {
    /// Noms des colonnes de valeurs, si la première ligne est un en-tête.
    pub noms: Option<Vec<String>>,
    /// Première colonne (étiquettes).
    pub etiquettes: Vec<String>,
    /// Colonnes de valeurs.
    pub colonnes: Vec<Vec<f32>>,
}

/// Lit un tableau collé : colonnes séparées par des tabulations ou des points-virgules
/// (à défaut, des espaces), virgule décimale acceptée.
pub fn lire_collage(texte: &str) -> Option<Collage> {
    let lignes: Vec<&str> = texte
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.trim().is_empty())
        .take(MAX_LIGNES + 1)
        .collect();
    if lignes.is_empty() {
        return None;
    }
    let sep: Option<char> = if texte.contains('\t') {
        Some('\t')
    } else if texte.contains(';') {
        Some(';')
    } else {
        None
    };
    let cellules: Vec<Vec<String>> = lignes
        .iter()
        .map(|l| match sep {
            Some(c) => l.split(c).map(|s| s.trim().to_string()).collect(),
            None => l.split_whitespace().map(|s| s.to_string()).collect(),
        })
        .collect();
    let largeur = cellules
        .iter()
        .map(|r| r.len())
        .max()
        .unwrap_or(0)
        .min(MAX_SERIES + 1);
    if largeur == 0 {
        return None;
    }
    // Une seule colonne : des valeurs sans étiquettes.
    if largeur == 1 {
        let mut noms = None;
        let mut vals = Vec::new();
        for (k, r) in cellules.iter().enumerate() {
            let c = r.first().map(|s| s.as_str()).unwrap_or("");
            match lire(c) {
                Some(v) => vals.push(v as f32),
                None if k == 0 => noms = Some(vec![c.to_string()]),
                None => vals.push(0.0),
            }
        }
        return (!vals.is_empty()).then(|| Collage {
            noms,
            etiquettes: vec![String::new(); vals.len()],
            colonnes: vec![vals],
        });
    }
    let entete = cellules[0]
        .iter()
        .skip(1)
        .any(|c| !c.is_empty() && lire(c).is_none());
    let (noms, corps) = if entete {
        (
            Some(
                cellules[0]
                    .iter()
                    .skip(1)
                    .take(largeur - 1)
                    .cloned()
                    .collect::<Vec<_>>(),
            ),
            &cellules[1..],
        )
    } else {
        (None, &cellules[..])
    };
    let mut etiquettes = Vec::new();
    let mut colonnes = vec![Vec::new(); largeur - 1];
    for r in corps {
        etiquettes.push(r.first().cloned().unwrap_or_default());
        for (k, col) in colonnes.iter_mut().enumerate() {
            col.push(r.get(k + 1).and_then(|c| lire(c)).unwrap_or(0.0) as f32);
        }
    }
    if etiquettes.is_empty() {
        return None;
    }
    Some(Collage {
        noms,
        etiquettes,
        colonnes,
    })
}

/// Nombres contenus dans un texte (« [0 ; 10[ », « 10-20 »…).
fn nombres_dans(s: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let mut cour = String::new();
    let mut prec = ' ';
    for c in s.chars().chain(std::iter::once(' ')) {
        let debut_negatif = c == '-' && cour.is_empty() && !prec.is_ascii_digit();
        if c.is_ascii_digit() || ((c == ',' || c == '.') && !cour.is_empty()) || debut_negatif {
            cour.push(c);
        } else if !cour.is_empty() {
            if let Some(v) = lire(cour.trim_end_matches([',', '.'])) {
                out.push(v);
            }
            cour.clear();
        }
        prec = c;
    }
    out
}

/// Remplace les données par un tableau collé, selon le type de graphique.
pub fn appliquer_collage(p: &mut Props, c: Collage) {
    let num0: Option<Vec<f64>> = c.etiquettes.iter().map(|e| lire(e)).collect();
    let ancien = p.series.clone();
    let nouvelle = |k: usize, nom: Option<String>, v: Vec<f32>| -> Serie {
        let mut s = ancien.get(k).cloned().unwrap_or(Serie {
            nom: format!("Série {}", k + 1),
            teinte: k,
            valeurs: Vec::new(),
            visible: true,
        });
        if let Some(n) = nom.filter(|n| !n.trim().is_empty()) {
            s.nom = n;
        }
        s.valeurs = v;
        s.visible = true;
        s
    };
    let nom = |k: usize| c.noms.as_ref().and_then(|n| n.get(k).cloned());
    match p.genre {
        Genre::Nuage => {
            let (lib, x, y) = match (&num0, c.colonnes.len()) {
                (Some(xs), _) => (
                    vec![String::new(); xs.len()],
                    xs.iter().map(|v| *v as f32).collect(),
                    c.colonnes[0].clone(),
                ),
                (None, k) if k >= 2 => (
                    c.etiquettes.clone(),
                    c.colonnes[0].clone(),
                    c.colonnes[1].clone(),
                ),
                (None, _) => (
                    c.etiquettes.clone(),
                    (1..=c.colonnes[0].len()).map(|i| i as f32).collect(),
                    c.colonnes[0].clone(),
                ),
            };
            p.categories = lib;
            p.series = vec![
                nouvelle(0, None, x),
                nouvelle(1, nom(if num0.is_some() { 0 } else { 1 }), y),
            ];
        }
        Genre::Histogramme => {
            let n = c.etiquettes.len();
            let paires: Vec<Vec<f64>> = c.etiquettes.iter().map(|e| nombres_dans(e)).collect();
            let (bornes, eff): (Vec<f32>, Vec<f32>) = if num0.is_some() && c.colonnes.len() >= 2 {
                // a ; b ; effectif
                let mut b: Vec<f32> = num0.as_ref().unwrap().iter().map(|v| *v as f32).collect();
                b.push(c.colonnes[0].last().copied().unwrap_or(0.0));
                (b, c.colonnes[1].clone())
            } else if paires.iter().all(|v| v.len() >= 2) {
                let mut b: Vec<f32> = paires.iter().map(|v| v[0] as f32).collect();
                b.push(paires.last().map(|v| v[1] as f32).unwrap_or(1.0));
                (b, c.colonnes[0].clone())
            } else {
                let mut b: Vec<f32> = match &num0 {
                    Some(xs) => xs.iter().map(|v| *v as f32).collect(),
                    None => (0..n).map(|i| i as f32 * 10.0).collect(),
                };
                let pas = if b.len() >= 2 {
                    b[b.len() - 1] - b[b.len() - 2]
                } else {
                    10.0
                };
                b.push(b.last().copied().unwrap_or(0.0) + if pas > 0.0 { pas } else { 10.0 });
                (b, c.colonnes[0].clone())
            };
            p.bornes = bornes;
            p.categories = c.etiquettes.clone();
            p.series = vec![nouvelle(
                0,
                nom(c.colonnes.len().saturating_sub(1).min(
                    if num0.is_some() && c.colonnes.len() >= 2 {
                        1
                    } else {
                        0
                    },
                )),
                eff,
            )];
        }
        _ => {
            p.categories = c.etiquettes.clone();
            p.series = c
                .colonnes
                .iter()
                .enumerate()
                .map(|(k, v)| nouvelle(k, nom(k), v.clone()))
                .collect();
        }
    }
    p.detachee = None;
    p.cadre_v = None;
    p.cadre_x = None;
    harmoniser(p);
}

// ─────────────────────────────── Panneau ───────────────────────────────

/// Met le tableau en forme : autant de valeurs que de lignes, séries requises présentes.
fn harmoniser(p: &mut Props) -> bool {
    let avant = p.clone();
    let noms: &[&str] = match p.genre {
        Genre::Nuage => &["x", "y"],
        Genre::Ombrothermique => &["Précipitations (mm)", "Températures (°C)"],
        Genre::Pyramide => &["Hommes", "Femmes"],
        _ => &["Série 1"],
    };
    let teintes: &[usize] = match p.genre {
        Genre::Ombrothermique => &[1, 5],
        Genre::Pyramide => &[1, 0],
        _ => &[0, 1],
    };
    let min = p.genre.series_fixes().unwrap_or(1);
    while p.series.len() < min {
        let k = p.series.len();
        p.series.push(Serie {
            nom: noms.get(k).unwrap_or(&"Série").to_string(),
            teinte: teintes.get(k).copied().unwrap_or(k),
            valeurs: Vec::new(),
            visible: true,
        });
    }
    p.series.truncate(MAX_SERIES);
    if p.genre == Genre::Ombrothermique && n_lignes(p) == 0 {
        p.categories = cats(&MOIS);
    }
    let n = n_lignes(p);
    p.categories.resize(n, String::new());
    for s in &mut p.series {
        s.valeurs.resize(n, 0.0);
        for v in &mut s.valeurs {
            *v = fini(*v);
        }
    }
    if p.genre == Genre::Histogramme {
        for b in &mut p.bornes {
            *b = fini(*b);
        }
        while p.bornes.len() < n + 1 {
            let l = p.bornes.len();
            let pas = if l >= 2 {
                (p.bornes[l - 1] - p.bornes[l - 2]).max(1.0)
            } else {
                10.0
            };
            let suiv = p.bornes.last().map(|b| b + pas).unwrap_or(0.0);
            p.bornes.push(suiv);
        }
        p.bornes.truncate(n + 1);
    }
    if p.detachee.is_some_and(|d| d >= n) {
        p.detachee = None;
    }
    *p != avant
}

fn couleur_egui(hex: &str) -> egui::Color32 {
    let h = hex.trim_start_matches('#');
    let c = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128);
    egui::Color32::from_rgb(c(0), c(2), c(4))
}

/// Choix d'ambiance : deux pastilles (accent et fond) suivies du nom.
fn pastille(ui: &mut egui::Ui, nom: &str, a: Ambiance, actif: bool) -> bool {
    let (rect, rep) = ui.allocate_exact_size(
        egui::vec2(18.0 + larg(nom, 13.0) + 22.0, 26.0),
        egui::Sense::click(),
    );
    let peint = ui.painter();
    let fond = if actif {
        couleur_egui(&hex(a.fond))
    } else if rep.hovered() {
        crate::theme::HOVER
    } else {
        egui::Color32::TRANSPARENT
    };
    peint.rect_filled(rect, 13.0, fond);
    if actif {
        peint.rect_stroke(
            rect,
            13.0,
            egui::Stroke::new(1.5, couleur_egui(&hex(a.accent))),
            egui::StrokeKind::Inside,
        );
    }
    let c = egui::pos2(rect.left() + 14.0, rect.center().y);
    peint.circle_filled(c, 7.0, couleur_egui(&hex(a.accent)));
    peint.circle_filled(
        c + egui::vec2(4.5, 3.5),
        3.5,
        couleur_egui(&hex(a.surligne)),
    );
    peint.text(
        egui::pos2(rect.left() + 27.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        nom,
        crate::theme::body(13.0),
        crate::theme::INK,
    );
    rep.on_hover_text(format!("Couleurs {nom}")).clicked()
}

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = harmoniser(p);

    section(ui, "Type de graphique");
    ui.horizontal_wrapped(|ui| {
        for g in Genre::TOUS {
            if chip(ui, g.libelle(), p.genre == g).clicked() && p.genre != g {
                p.genre = g;
                p.detachee = None;
                harmoniser(p);
                ch = true;
            }
        }
    });

    section(ui, "Couleurs");
    ui.horizontal_wrapped(|ui| {
        if pastille(ui, "Workyt", WORKYT, p.ambiance.is_none()) {
            p.ambiance = None;
            ch = true;
        }
        for (nom, style) in crate::composer::PALETTES {
            let a = Ambiance::depuis(style);
            if pastille(ui, nom, a, p.ambiance == Some(a)) {
                p.ambiance = Some(a);
                ch = true;
            }
        }
    });
    ui.label(
        egui::RichText::new("La palette choisie dans Composer s'applique aussi au graphique.")
            .size(11.0)
            .weak(),
    );

    section(ui, "Titres");
    ui.horizontal(|ui| {
        ui.label("Surtitre");
        let indice = surtitre_defaut(p.genre, p.demi).to_lowercase();
        ch |= ui
            .add(
                egui::TextEdit::singleline(&mut p.surtitre)
                    .desired_width(200.0)
                    .hint_text(indice),
            )
            .changed();
    });
    ui.horizontal(|ui| {
        ui.label("Titre");
        ch |= ui
            .add(egui::TextEdit::singleline(&mut p.titre).desired_width(200.0))
            .changed();
    });
    if p.genre != Genre::Circulaire {
        let (lx, ly) = match p.genre {
            Genre::Barres if p.horizontal => ("Catégories", "Valeurs"),
            Genre::Pyramide => ("Axe", "Âges"),
            Genre::Boite => ("Axe", ""),
            Genre::Ombrothermique => ("Axe x", ""),
            _ => ("Axe x", "Axe y"),
        };
        ui.horizontal(|ui| {
            ui.label(lx);
            ch |= ui
                .add(
                    egui::TextEdit::singleline(&mut p.titre_x)
                        .desired_width(200.0)
                        .hint_text("grandeur (unité)"),
                )
                .changed();
        });
        if !ly.is_empty() {
            ui.horizontal(|ui| {
                ui.label(ly);
                ch |= ui
                    .add(
                        egui::TextEdit::singleline(&mut p.titre_y)
                            .desired_width(200.0)
                            .hint_text("grandeur (unité)"),
                    )
                    .changed();
            });
        }
    }

    section(ui, "Options");
    match p.genre {
        Genre::Barres => {
            ch |= toggle(ui, &mut p.horizontal, "Barres horizontales").changed();
            ch |= toggle(ui, &mut p.empile, "Séries empilées").changed();
        }
        Genre::Circulaire => {
            ch |= toggle(ui, &mut p.demi, "Semi-circulaire").changed();
            ch |= toggle(ui, &mut p.tableau, "Tableau effectif → angle").changed();
        }
        Genre::Nuage => {
            ch |= toggle(ui, &mut p.regression, "Droite de régression").changed();
            if p.regression {
                ch |= toggle(
                    ui,
                    &mut p.origine,
                    "Passant par l'origine (proportionnalité)",
                )
                .changed();
            }
            // Passerelle : les points du nuage deviennent des points de la géométrie.
            let pts: Vec<[f64; 2]> = points(p)
                .into_iter()
                .filter(|q| q.1.is_finite() && q.2.is_finite())
                .map(|(_, x, y)| [x, y])
                .collect();
            if !pts.is_empty()
                && crate::ui::widgets::icon_btn(
                    ui,
                    egui_phosphor::regular::POLYGON,
                    "Ouvrir les points dans la géométrie",
                    false,
                )
                .clicked()
            {
                crate::ui::construction::request_points(ui.ctx(), pts);
            }
        }
        _ => {}
    }
    if p.genre != Genre::Circulaire {
        ch |= toggle(ui, &mut p.etiquettes, "Étiquettes de valeurs").changed();
    }
    ch |= toggle(
        ui,
        &mut p.stats,
        if p.genre == Genre::Nuage {
            "Point moyen"
        } else {
            "Statistiques"
        },
    )
    .changed();

    section(ui, "Données");
    let id_fenetre = egui::Id::new("graphique-donnees-fenetre");
    let mut grand: bool = ui.data(|d| d.get_temp(id_fenetre)).unwrap_or(false);
    if grand {
        ui.label(egui::RichText::new("Le tableau est ouvert dans une fenêtre.").weak());
        if ui
            .button(format!(
                "{}  Ramener le tableau ici",
                egui_phosphor::regular::ARROW_LINE_LEFT
            ))
            .clicked()
        {
            grand = false;
        }
    } else {
        if ui
            .button(format!(
                "{}  Ouvrir le tableau en grand",
                egui_phosphor::regular::ARROWS_OUT
            ))
            .clicked()
        {
            grand = true;
        }
        ch |= tableau_saisie(ui, p, false);
        section(ui, "Coller depuis un tableur");
        ch |= collage(ui, p);
    }
    if grand {
        let titre = if p.titre.trim().is_empty() {
            "Données du graphique".to_string()
        } else {
            format!("Données · {}", p.titre.trim())
        };
        egui::Window::new(egui::RichText::new(titre).font(crate::theme::display_bold(17.0)))
            .id(id_fenetre.with("fenetre"))
            .open(&mut grand)
            .collapsible(false)
            .resizable(true)
            .default_size([640.0, 460.0])
            .min_width(380.0)
            .show(ui.ctx(), |ui| {
                ui.label(egui::RichText::new("Le graphique se met à jour pendant la saisie. Clique la pastille d'une série pour changer sa couleur.").size(12.0).weak());
                ui.add_space(6.0);
                ch |= tableau_saisie(ui, p, true);
                ui.add_space(8.0);
                section(ui, "Coller depuis un tableur");
                ch |= collage(ui, p);
            });
    }
    ui.data_mut(|d| d.insert_temp(id_fenetre, grand));

    if ch {
        p.cadre_v = None;
        p.cadre_x = None;
        harmoniser(p);
    }
    ch
}

/// Zone de collage depuis un tableur (tabulations ou « ; »).
fn collage(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    let id = ui.id().with("graphique-collage");
    let mut tampon: String = ui
        .data_mut(|d| d.get_temp::<String>(id))
        .unwrap_or_default();
    ui.add(
        egui::TextEdit::multiline(&mut tampon)
            .desired_rows(3)
            .desired_width(ui.available_width().min(420.0))
            .hint_text("Catégorie;Série 1\na;1,5\nb;2"),
    );
    ui.horizontal(|ui| {
        if ui.button("Importer").clicked() {
            if let Some(c) = lire_collage(&tampon) {
                appliquer_collage(p, c);
                tampon.clear();
                ch = true;
            }
        }
        ui.label(
            egui::RichText::new("tabulations ou « ; »")
                .size(11.0)
                .weak(),
        );
    });
    ui.data_mut(|d| d.insert_temp(id, tampon));
    ch
}

/// Tableau de saisie ; `grand` : version de la fenêtre, plus large, avec les totaux.
fn tableau_saisie(ui: &mut egui::Ui, p: &mut Props, grand: bool) -> bool {
    let (l_cat, l_nom, l_val): (f32, f32, f32) = if grand {
        (150.0, 120.0, 80.0)
    } else {
        (70.0, 62.0, 0.0)
    };
    let mut ch = false;
    let n = n_lignes(p);
    let ns = p.series.len();
    let mut suppr_ligne = None;
    let mut suppr_serie = None;
    let libres = p.genre.series_fixes().is_none();
    let histo = p.genre == Genre::Histogramme;
    let max_abs = p
        .series
        .iter()
        .flat_map(|s| s.valeurs.iter())
        .fold(0.0f32, |a, v| a.max(v.abs()));
    let vitesse = (max_abs as f64 / 200.0).max(0.01);
    let hauteur_max = if grand {
        (ui.available_height() - 150.0).max(160.0)
    } else {
        300.0
    };
    egui::ScrollArea::both()
        .id_salt(("graphique-donnees", grand))
        .max_height(hauteur_max)
        .auto_shrink([!grand, true])
        .show(ui, |ui| {
            egui::Grid::new(("graphique-grille", grand))
                .spacing(if grand { [8.0, 5.0] } else { [4.0, 3.0] })
                .striped(grand)
                .show(ui, |ui| {
                    if histo {
                        ui.label("de");
                        ui.label("à");
                    } else {
                        ui.label(p.genre.colonne());
                    }
                    for k in 0..ns {
                        ui.horizontal(|ui| {
                            let c = couleur_egui(&couleur(p, p.series[k].teinte));
                            if ui
                                .add(
                                    egui::Button::new("")
                                        .fill(c)
                                        .min_size(egui::vec2(14.0, 14.0)),
                                )
                                .on_hover_text("Changer la couleur")
                                .clicked()
                            {
                                p.series[k].teinte = (p.series[k].teinte + 1) % PALETTE.len();
                                ch = true;
                            }
                            ch |= ui
                                .add(
                                    egui::TextEdit::singleline(&mut p.series[k].nom)
                                        .desired_width(l_nom),
                                )
                                .changed();
                            if libres
                                && ns > 1
                                && ui
                                    .small_button("×")
                                    .on_hover_text("Supprimer la série")
                                    .clicked()
                            {
                                suppr_serie = Some(k);
                            }
                        });
                    }
                    ui.end_row();
                    for i in 0..n {
                        if histo {
                            if let Some(b) = p.bornes.get_mut(i) {
                                ch |= ui
                                    .add(egui::DragValue::new(b).speed(0.5).max_decimals(3))
                                    .changed();
                            }
                            if let Some(b) = p.bornes.get_mut(i + 1) {
                                ch |= ui
                                    .add(egui::DragValue::new(b).speed(0.5).max_decimals(3))
                                    .changed();
                            }
                        } else if let Some(c) = p.categories.get_mut(i) {
                            ch |= ui
                                .add(egui::TextEdit::singleline(c).desired_width(l_cat))
                                .changed();
                        }
                        for k in 0..ns {
                            if let Some(v) = p.series[k].valeurs.get_mut(i) {
                                ch |= ui
                                    .add_sized(
                                        [
                                            l_val.max(ui.spacing().interact_size.x),
                                            ui.spacing().interact_size.y,
                                        ],
                                        egui::DragValue::new(v).speed(vitesse).max_decimals(3),
                                    )
                                    .changed();
                            }
                        }
                        if ui
                            .small_button("×")
                            .on_hover_text("Supprimer la ligne")
                            .clicked()
                        {
                            suppr_ligne = Some(i);
                        }
                        ui.end_row();
                    }
                    // Totaux de chaque série, dans la fenêtre seulement.
                    if grand && n > 0 {
                        ui.label(egui::RichText::new("Total").strong());
                        if histo {
                            ui.label("");
                        }
                        for k in 0..ns {
                            let t: f64 = p.series[k]
                                .valeurs
                                .iter()
                                .take(n)
                                .map(|v| fini(*v) as f64)
                                .sum();
                            ui.label(egui::RichText::new(nb(t, 3)).strong());
                        }
                        ui.end_row();
                    }
                });
        });
    ui.horizontal(|ui| {
        if n < MAX_LIGNES && ui.button("+ Ligne").clicked() {
            let i = n;
            let lib = if p.genre == Genre::Ombrothermique {
                MOIS.get(i).map(|s| s.to_string()).unwrap_or_default()
            } else {
                String::new()
            };
            p.categories.push(lib);
            for s in &mut p.series {
                s.valeurs.push(0.0);
            }
            ch = true;
        }
        if libres && ns < MAX_SERIES && ui.button("+ Série").clicked() {
            let t = (0..PALETTE.len())
                .find(|t| !p.series.iter().any(|s| s.teinte == *t))
                .unwrap_or(ns);
            p.series.push(Serie {
                nom: format!("Série {}", ns + 1),
                teinte: t,
                valeurs: vec![0.0; n],
                visible: true,
            });
            ch = true;
        }
    });
    if let Some(i) = suppr_ligne {
        if i < p.categories.len() {
            p.categories.remove(i);
        }
        for s in &mut p.series {
            if i < s.valeurs.len() {
                s.valeurs.remove(i);
            }
        }
        if histo && i + 1 < p.bornes.len() {
            p.bornes.remove(i + 1);
        }
        ch = true;
    }
    if let Some(k) = suppr_serie {
        p.series.remove(k);
        ch = true;
    }
    ch
}

// ─────────────────────────────── Exemples ───────────────────────────────

pub fn exemples() -> Vec<Exemple<Props>> {
    let mut v = Vec::new();

    v.push(exemple(
        "Fréquence cardiaque",
        "SVT : barres groupées avant et après l'effort",
        Props::default(),
    ));

    let mut p = base(
        Genre::Courbe,
        "Glycémie après un repas",
        "Temps après le repas (min)",
        "Glycémie (g/L)",
    );
    p.categories = cats(&["0", "30", "60", "90", "120", "150", "180"]);
    p.series = vec![
        serie(
            "Personne non diabétique",
            1,
            &[0.9, 1.4, 1.2, 1.0, 0.9, 0.85, 0.9],
        ),
        serie(
            "Personne diabétique",
            5,
            &[1.2, 2.0, 2.3, 2.1, 1.8, 1.6, 1.4],
        ),
    ];
    v.push(exemple(
        "Glycémie",
        "SVT : courbes d'évolution à comparer",
        p,
    ));

    let mut p = base(
        Genre::Ombrothermique,
        "Climat méditerranéen (Marseille)",
        "Mois",
        "",
    );
    p.categories = cats(&MOIS);
    p.series = vec![
        serie(
            "Précipitations (mm)",
            1,
            &[
                50.0, 40.0, 40.0, 55.0, 45.0, 25.0, 10.0, 25.0, 60.0, 85.0, 60.0, 50.0,
            ],
        ),
        serie(
            "Températures (°C)",
            5,
            &[
                7.5, 8.5, 11.0, 13.5, 17.5, 21.5, 24.5, 24.0, 20.5, 16.0, 11.0, 8.0,
            ],
        ),
    ];
    p.stats = true;
    v.push(exemple(
        "Diagramme ombrothermique",
        "Géographie, SVT : P = 2T, mois secs en orangé",
        p,
    ));

    let mut p = base(
        Genre::Nuage,
        "Caractéristique d'un conducteur ohmique",
        "Intensité I (mA)",
        "Tension U (V)",
    );
    p.series = vec![
        serie("I (mA)", 1, &[0.0, 10.0, 20.0, 30.0, 40.0, 50.0]),
        serie("U (V)", 1, &[0.0, 1.02, 1.98, 3.05, 3.97, 5.01]),
    ];
    p.categories = vec![String::new(); 6];
    p.origine = true;
    v.push(exemple(
        "Loi d'Ohm",
        "Physique : modèle linéaire passant par l'origine",
        p,
    ));

    let mut p = base(
        Genre::Nuage,
        "Taille et pointure",
        "Taille (cm)",
        "Pointure",
    );
    p.series = vec![
        serie(
            "Taille (cm)",
            3,
            &[
                150.0, 155.0, 158.0, 162.0, 165.0, 168.0, 172.0, 175.0, 180.0,
            ],
        ),
        serie(
            "Pointure",
            3,
            &[36.0, 37.0, 37.0, 38.0, 39.0, 40.0, 41.0, 42.0, 43.0],
        ),
    ];
    p.categories = vec![String::new(); 9];
    p.stats = true;
    v.push(exemple(
        "Régression linéaire",
        "Maths : droite des moindres carrés, r et r²",
        p,
    ));

    let mut p = base(
        Genre::Histogramme,
        "Temps de trajet domicile-collège",
        "Durée (min)",
        "Effectif par minute",
    );
    p.bornes = vec![0.0, 10.0, 20.0, 30.0, 60.0];
    p.categories = vec![String::new(); 4];
    p.series = vec![serie("Élèves", 0, &[12.0, 18.0, 9.0, 6.0])];
    p.etiquettes = true;
    p.stats = true;
    v.push(exemple(
        "Histogramme à classes inégales",
        "Maths : l'aire de chaque rectangle est proportionnelle à l'effectif",
        p,
    ));

    let mut p = base(Genre::Circulaire, "Emplois par secteur d'activité", "", "");
    p.categories = cats(&["Primaire", "Secondaire", "Tertiaire"]);
    p.series = vec![serie("Part des emplois (%)", 0, &[2.5, 20.0, 77.5])];
    p.tableau = true;
    v.push(exemple(
        "Secteurs d'activité",
        "SES, géographie : diagramme circulaire et tableau des angles",
        p,
    ));

    let mut p = base(Genre::Circulaire, "Élection des délégués", "", "");
    p.categories = cats(&["Camille", "Yanis", "Jade", "Blancs"]);
    p.series = vec![serie("Voix", 0, &[12.0, 9.0, 5.0, 3.0])];
    p.demi = true;
    p.detachee = Some(0);
    v.push(exemple("Hémicycle", "EMC : diagramme semi-circulaire", p));

    let mut p = base(
        Genre::Courbe,
        "Population mondiale",
        "Année",
        "Population (milliards)",
    );
    p.categories = cats(&[
        "1800", "1850", "1900", "1950", "1970", "1990", "2000", "2010", "2020",
    ]);
    p.series = vec![serie(
        "Population",
        0,
        &[1.0, 1.26, 1.65, 2.5, 3.7, 5.3, 6.1, 7.0, 7.8],
    )];
    p.etiquettes = true;
    v.push(exemple(
        "Population mondiale",
        "Histoire-géographie : courbe d'évolution (années irrégulières)",
        p,
    ));

    let mut p = base(
        Genre::Pyramide,
        "Pyramide des âges de la France",
        "Population (millions)",
        "Âge",
    );
    p.categories = cats(&[
        "0-9", "10-19", "20-29", "30-39", "40-49", "50-59", "60-69", "70-79", "80-89", "90+",
    ]);
    p.series = vec![
        serie(
            "Hommes",
            1,
            &[3.9, 4.2, 3.8, 4.0, 4.2, 4.2, 3.8, 2.9, 1.3, 0.3],
        ),
        serie(
            "Femmes",
            0,
            &[3.7, 4.0, 3.8, 4.1, 4.3, 4.4, 4.2, 3.4, 1.9, 0.7],
        ),
    ];
    p.stats = true;
    v.push(exemple(
        "Pyramide des âges",
        "Géographie : hommes à gauche, femmes à droite",
        p,
    ));

    let mut p = base(
        Genre::Boite,
        "Notes au contrôle de deux classes",
        "Note (sur 20)",
        "",
    );
    p.categories = cats(&["6", "8", "10", "12", "14", "16", "18"]);
    p.series = vec![
        serie("3e A", 0, &[2.0, 3.0, 5.0, 6.0, 5.0, 3.0, 1.0]),
        serie("3e B", 1, &[1.0, 1.0, 4.0, 8.0, 8.0, 2.0, 1.0]),
    ];
    p.etiquettes = true;
    p.stats = true;
    v.push(exemple(
        "Boîtes à moustaches",
        "Maths : comparer deux séries (quartiles, médiane)",
        p,
    ));

    let mut p = base(
        Genre::Barres,
        "Moyen de transport des élèves",
        "Niveau",
        "Nombre d'élèves",
    );
    p.categories = cats(&["6e", "5e", "4e", "3e"]);
    p.series = vec![
        serie("À pied", 2, &[40.0, 35.0, 30.0, 32.0]),
        serie("Vélo", 6, &[10.0, 14.0, 18.0, 20.0]),
        serie("Bus", 1, &[60.0, 58.0, 55.0, 50.0]),
        serie("Voiture", 0, &[30.0, 28.0, 25.0, 22.0]),
    ];
    p.horizontal = true;
    p.empile = true;
    p.etiquettes = true;
    v.push(exemple(
        "Barres empilées",
        "Maths, SES : répartition par catégorie",
        p,
    ));

    v
}

// ─────────────────────────────── Tests ───────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn proche(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn regression_points_alignes() {
        let pts: Vec<(f64, f64)> = (0..6).map(|i| (i as f64, 2.5 * i as f64 - 3.0)).collect();
        let d = moindres_carres(&pts).unwrap();
        assert!(proche(d.a, 2.5) && proche(d.b, -3.0), "{d:?}");
        assert!(proche(d.r.unwrap(), 1.0));
        let d = moindres_carres(&[(0.0, 5.0), (1.0, 3.0), (2.0, 1.0)]).unwrap();
        assert!(proche(d.a, -2.0) && proche(d.b, 5.0) && proche(d.r.unwrap(), -1.0));
        let o = par_origine(&[(1.0, 3.0), (2.0, 6.0), (4.0, 12.0)]).unwrap();
        assert!(proche(o.a, 3.0) && o.b == 0.0);
        // Cas dégénérés : aucune droite.
        assert!(moindres_carres(&[(1.0, 1.0)]).is_none());
        assert!(moindres_carres(&[(2.0, 1.0), (2.0, 5.0)]).is_none());
        assert!(par_origine(&[]).is_none());
        // Ordonnées constantes : droite horizontale, r indéfini.
        let d = moindres_carres(&[(0.0, 4.0), (1.0, 4.0), (3.0, 4.0)]).unwrap();
        assert!(proche(d.a, 0.0) && proche(d.b, 4.0) && d.r.is_none());
    }

    #[test]
    fn quartiles_definition_francaise() {
        let d: Vec<(f64, f64)> = (1..=10).map(|v| (v as f64, 1.0)).collect();
        let s = statistiques(&d).unwrap();
        assert_eq!((s.q1, s.mediane, s.q3), (3.0, 5.5, 8.0));
        assert_eq!((s.min, s.max, s.etendue()), (1.0, 10.0, 9.0));
        assert!(proche(s.moyenne, 5.5));
        assert!(proche(s.ecart_type, (8.25f64).sqrt()));
        // Série impaire : 2, 4, 5, 7, 9, 12, 15 → Q1 = 4, Me = 7, Q3 = 12.
        let d: Vec<(f64, f64)> = [12.0, 2.0, 9.0, 4.0, 15.0, 7.0, 5.0]
            .iter()
            .map(|v| (*v, 1.0))
            .collect();
        let s = statistiques(&d).unwrap();
        assert_eq!((s.q1, s.mediane, s.q3), (4.0, 7.0, 12.0));
        // Valeurs et effectifs : 8 notes, 10 (×3), 12 (×4), 15 (×1).
        let s = statistiques(&[(10.0, 3.0), (12.0, 4.0), (15.0, 1.0)]).unwrap();
        assert_eq!(s.effectif, 8.0);
        assert_eq!((s.q1, s.mediane, s.q3), (10.0, 12.0, 12.0));
        // Q1 : au moins 25 % des données lui sont inférieures ou égales.
        let s = statistiques(&[(1.0, 1.0), (2.0, 1.0), (3.0, 1.0), (4.0, 1.0)]).unwrap();
        assert_eq!((s.q1, s.mediane, s.q3), (1.0, 2.5, 3.0));
        assert!(statistiques(&[]).is_none());
        assert!(statistiques(&[(3.0, 0.0)]).is_none());
    }

    #[test]
    fn angles_du_camembert() {
        let a = angles(&[12.0, 9.0, 5.0, 3.0, 7.5], 360.0);
        assert!((a.iter().sum::<f64>() - 360.0).abs() < 1e-9);
        let a = angles(&[1.0, 1.0, 2.0], 180.0);
        assert_eq!(a, vec![45.0, 45.0, 90.0]);
        assert_eq!(angles(&[0.0, 0.0], 360.0), vec![0.0, 0.0]);
        assert_eq!(angles(&[-2.0, 2.0], 360.0), vec![0.0, 360.0]);
        // Les angles des parts dessinées couvrent bien le tour complet.
        let mut p = base(Genre::Circulaire, "", "", "");
        p.categories = cats(&["a", "b", "c"]);
        p.series = vec![serie("s", 0, &[1.0, 2.0, 3.0])];
        let pl = plan(&p, 400.0, hauteur(&p, 400.0));
        let total: f32 = marques(&p, &pl)
            .iter()
            .map(|m| {
                if let Forme::Secteur { a0, a1, .. } = m.forme {
                    a1 - a0
                } else {
                    0.0
                }
            })
            .sum();
        assert!((total - 2.0 * PI).abs() < 1e-4);
    }

    #[test]
    fn collage_tableur() {
        let c = lire_collage("a;1,5\nb;2").unwrap();
        assert_eq!(c.etiquettes, vec!["a", "b"]);
        assert_eq!(c.colonnes, vec![vec![1.5, 2.0]]);
        assert!(c.noms.is_none());
        let mut p = Props::default();
        appliquer_collage(&mut p, c);
        assert_eq!(p.categories, vec!["a", "b"]);
        assert_eq!(p.series.len(), 1);
        assert_eq!(p.series[0].valeurs, vec![1.5, 2.0]);
        // Tabulations, en-tête, milliers.
        let c = lire_collage(
            "Pays\tEn 2000\tEn 2020\nFrance\t60 912\t67 391,5\nItalie\t56,9\t59,4\r\n",
        )
        .unwrap();
        assert_eq!(
            c.noms,
            Some(vec!["En 2000".to_string(), "En 2020".to_string()])
        );
        assert_eq!(c.etiquettes, vec!["France", "Italie"]);
        assert_eq!(c.colonnes[0], vec![60912.0, 56.9]);
        assert_eq!(c.colonnes[1], vec![67391.5, 59.4]);
        // Nuage : deux colonnes numériques.
        let mut p = base(Genre::Nuage, "", "", "");
        appliquer_collage(&mut p, lire_collage("1;2\n2;4,1\n3;5,9").unwrap());
        assert_eq!(p.series[0].valeurs, vec![1.0, 2.0, 3.0]);
        assert_eq!(p.series[1].valeurs, vec![2.0, 4.1, 5.9]);
        // Histogramme : classes en texte.
        let mut p = base(Genre::Histogramme, "", "", "");
        appliquer_collage(&mut p, lire_collage("[0 ; 10[\t4\n[10 ; 30[\t6").unwrap());
        assert_eq!(p.bornes, vec![0.0, 10.0, 30.0]);
        assert_eq!(p.series[0].valeurs, vec![4.0, 6.0]);
        assert!(lire_collage("  \n ").is_none());
        assert_eq!(lire("1 234,5"), Some(1234.5));
        assert_eq!(lire("inf"), None);
        assert_eq!(lire("NaN"), None);
    }

    #[test]
    fn graduations_jolies() {
        let e = Echelle::auto(0.0, 142.0, 5.0);
        assert_eq!((e.lo, e.hi, e.pas), (0.0, 160.0, 20.0));
        let e = Echelle::auto(-3.2, 7.9, 5.0);
        assert!(e.lo <= -3.2 && e.hi >= 7.9);
        for t in e.graduations() {
            assert!(((t / e.pas).round() * e.pas - t).abs() < 1e-9);
        }
        let e = Echelle::auto(5.0, 5.0, 4.0);
        assert!(e.hi > e.lo);
        assert_eq!(nb(12345.5, 1), "12\u{a0}345,5");
        assert_eq!(nb(2020.0, 0), "2020");
        assert_eq!(nb(-1.5, 1), "−1,5");
    }

    fn cas_limites() -> Vec<Props> {
        let mut v = Vec::new();
        for g in Genre::TOUS {
            let mut vide = base(g, "", "", "");
            v.push(vide.clone());
            harmoniser(&mut vide);
            v.push(vide);
            let mut une = base(g, "Une seule valeur", "x", "y");
            une.categories = cats(&["a"]);
            une.series = vec![serie("s", 0, &[4.0]), serie("t", 1, &[4.0])];
            une.bornes = vec![0.0, 1.0];
            v.push(une);
            let mut egales = base(g, "Toutes égales", "x", "y");
            egales.categories = cats(&["1", "2", "3"]);
            egales.series = vec![
                serie("s", 0, &[3.0, 3.0, 3.0]),
                serie("t", 1, &[3.0, 3.0, 3.0]),
            ];
            egales.bornes = vec![5.0, 5.0, 5.0, 5.0];
            egales.stats = true;
            egales.etiquettes = true;
            v.push(egales);
            let mut neg = base(g, "Négatives", "x", "y");
            neg.categories = cats(&["a", "b", "c", "d"]);
            neg.series = vec![
                serie("s", 0, &[-4.0, 2.5, -1e6, 0.0]),
                serie("t", 1, &[-3.0, -2.0, 7.0, 1e-7]),
            ];
            neg.bornes = vec![3.0, 1.0, 2.0, 9.0, 12.0];
            neg.empile = true;
            neg.stats = true;
            neg.etiquettes = true;
            neg.tableau = true;
            neg.detachee = Some(9);
            neg.cadre_v = Some([f32::MAX, -1.0, 0.0]);
            v.push(neg);
            let mut nuls = base(g, "Total nul", "", "");
            nuls.categories = cats(&["a", "b"]);
            nuls.series = vec![serie("s", 0, &[0.0, 0.0])];
            nuls.tableau = true;
            nuls.demi = true;
            v.push(nuls);
        }
        v
    }

    #[test]
    fn svg_valides() {
        let mut tous: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        tous.push(Props::default());
        tous.extend(cas_limites());
        for p in &tous {
            for w in [180.0, 320.0, 520.0, 900.0] {
                let h = hauteur(p, w);
                assert!(h.is_finite() && h > 0.0);
                verifier_svg(&svg(p, w, h), w, h);
                // Également avec une hauteur imposée trop petite.
                verifier_svg(&svg(p, w, 50.0), w, 50.0);
                for q in p.poignees(w, h) {
                    assert!(q.x.is_finite() && q.y.is_finite());
                }
            }
            let mut q = p.clone();
            q.horizontal = !q.horizontal;
            q.demi = !q.demi;
            q.origine = !q.origine;
            verifier_svg(
                &svg(&q, 400.0, hauteur(&q, 400.0)),
                400.0,
                hauteur(&q, 400.0),
            );
        }
        assert!(exemples().len() >= 5);
    }

    #[test]
    fn glisser_une_barre() {
        let mut p = Props::default();
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let pl = plan(&p, w, h);
        let ay = pl.ay.clone().unwrap();
        let q = p.poignees(w, h);
        assert_eq!(q.len(), 10);
        let id = q[0].id;
        assert_eq!(q[0].forme, FormePoignee::Vertical);
        // Monter le sommet de la première barre jusqu'à 100.
        assert!(p.deplacer(id, q[0].x, ay.px(100.0), w, h));
        assert_eq!(p.series[0].valeurs[0], 100.0);
        // L'échelle est figée…
        let ay2 = plan(&p, w, h).ay.unwrap();
        assert_eq!(ay2.e, ay.e);
        // …même si l'on descend la barre la plus haute.
        let haut = p
            .poignees(w, h)
            .into_iter()
            .find(|q| q.id == CODE + 3)
            .unwrap();
        p.deplacer(haut.id, haut.x, ay.px(80.0), w, h);
        assert_eq!(p.series[1].valeurs[3], 80.0);
        assert_eq!(plan(&p, w, h).ay.unwrap().e, ay.e);
        // Au-delà du cadre, l'échelle s'agrandit.
        p.deplacer(haut.id, haut.x, ay.px(ay.e.hi * 1.3), w, h);
        assert!(plan(&p, w, h).ay.unwrap().e.hi > ay.e.hi);
        // Survol : valeur et pourcentage.
        let q = p.poignees(w, h).into_iter().find(|q| q.id == 1).unwrap();
        let info = p.survol(q.x, q.y + 4.0, w, h).unwrap();
        assert!(info.contains("Hugo") && info.contains('%'), "{info}");
    }

    #[test]
    fn glisser_un_point_du_nuage() {
        let mut p = exemples()
            .into_iter()
            .find(|e| e.props.genre == Genre::Nuage && !e.props.origine)
            .unwrap()
            .props;
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let avant = droite(&p).unwrap();
        let pl = plan(&p, w, h);
        let (ax, ay) = (pl.ax.clone().unwrap(), pl.ay.clone().unwrap());
        let q = p.poignees(w, h);
        assert_eq!(q.len(), 9);
        assert!(p.deplacer(q[8].id, ax.px(178.0), ay.px(36.0), w, h));
        assert_eq!(
            (p.series[0].valeurs[8], p.series[1].valeurs[8]),
            (178.0, 36.0)
        );
        let apres = droite(&p).unwrap();
        assert!(apres.a < avant.a);
        assert!(apres.r.unwrap() < avant.r.unwrap());
        // L'équation affichée suit.
        let s = svg(&p, w, h);
        assert!(s.contains(&sig(apres.a, 3)));
    }

    #[test]
    fn legende_et_parts() {
        let mut p = Props::default();
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let pl = plan(&p, w, h);
        let it = pl.legende[1].clone();
        assert!(p
            .survol(it.x + 2.0, it.y + it.h / 2.0, w, h)
            .unwrap()
            .contains("masquer"));
        assert!(p.cliquer(it.x + 2.0, it.y + it.h / 2.0, w, h));
        assert!(!p.series[1].visible);
        assert_eq!(p.poignees(w, h).len(), 5);
        assert!(p.cliquer(it.x + 2.0, it.y + it.h / 2.0, w, h));
        assert!(p.series[1].visible);

        let mut c = exemples()
            .into_iter()
            .find(|e| e.props.genre == Genre::Circulaire && !e.props.demi)
            .unwrap()
            .props;
        let (w, h) = (400.0, hauteur(&c, 400.0));
        let pl = plan(&c, w, h);
        let (cx, cy, r, _) = pl.disque;
        // Le haut-droit du disque est dans la part « Tertiaire »? Non : on commence en haut, sens horaire.
        // Point juste à droite du haut : première part (Primaire, 9°) trop fine, on vise la 3e (gauche).
        let (x, y) = (cx - r * 0.5, cy);
        assert!(c.survol(x, y, w, h).unwrap().contains("Tertiaire"));
        assert!(c.cliquer(x, y, w, h));
        assert_eq!(c.detachee, Some(2));
        assert!(c.cliquer(x, y, w, h));
        assert_eq!(c.detachee, None);
        assert!(!c.cliquer(2.0, h - 2.0, w, h));
    }

    #[test]
    fn histogramme_densite() {
        let p = exemples()
            .into_iter()
            .find(|e| e.props.genre == Genre::Histogramme)
            .unwrap()
            .props;
        let cl = classes(&p);
        assert!(!classes_egales(&cl));
        // Classe [30 ; 60[ : 6 élèves sur 30 min → densité 0,2.
        assert!(proche(hauteur_classe(&cl[3], false), 0.2));
        let pl = plan(&p, 520.0, hauteur(&p, 520.0));
        let ms = marques(&p, &pl);
        // Aires proportionnelles aux effectifs.
        let aires: Vec<f32> = ms
            .iter()
            .map(|m| {
                if let Forme::Rect(_, _, w, h) = m.forme {
                    w * h
                } else {
                    0.0
                }
            })
            .collect();
        let k = aires[0] / 12.0;
        for (a, e) in aires.iter().zip([12.0, 18.0, 9.0, 6.0]) {
            assert!((a / e - k).abs() / k < 1e-3);
        }
    }

    #[test]
    fn ombrothermique_p_egal_2t() {
        let p = exemples()
            .into_iter()
            .find(|e| e.props.genre == Genre::Ombrothermique)
            .unwrap()
            .props;
        let pl = plan(&p, 520.0, hauteur(&p, 520.0));
        let (ay, ay2) = (pl.ay.unwrap(), pl.ay2.unwrap());
        assert!((ay.px(40.0) - ay2.px(20.0)).abs() < 1e-3);
        assert!(lignes_bas(&p, 520.0, 11.0, 14.0)[0]
            .0
            .contains("Mois secs (P < 2T) : 3"));
    }

    #[test]
    fn ambiance_de_la_fiche() {
        let lagon = crate::composer::PALETTES[0].1;
        let a = Ambiance::depuis(lagon);
        let mut p = Props {
            ambiance: Some(a),
            ..Props::default()
        };
        let pal = palette(&p);
        assert_eq!(pal[0], "#086864");
        // Huit couleurs toutes différentes, aucune aussi proche de l'accent.
        for i in 0..8 {
            for j in 0..i {
                assert_ne!(pal[i], pal[j]);
            }
        }
        let doc = svg(&p, 560.0, hauteur(&p, 560.0));
        assert!(doc.contains("#086864") && doc.contains("#DEF5EF"));
        p.ambiance = None;
        assert_eq!(palette(&p)[0], "#FF6A1A");
        // Composer recolore le graphique comme le reste de la fiche.
        let mut e = crate::model::Element::new(
            0.0,
            0.0,
            560.0,
            300.0,
            crate::model::Kind::Science(crate::sciences::Science::Graphique(Props::default())),
        );
        crate::composer::recolor(&mut e, crate::composer::PALETTES[1].1);
        let crate::model::Kind::Science(crate::sciences::Science::Graphique(g)) = &e.kind else {
            panic!()
        };
        assert_eq!(
            g.ambiance,
            Some(Ambiance::depuis(crate::composer::PALETTES[1].1))
        );
    }

    #[test]
    fn surtitre_sans_doublon() {
        let mut p = Props::default();
        assert_eq!(surtitre(&p).as_deref(), Some("DIAGRAMME EN BARRES"));
        p.titre = "Diagramme en barres des notes".into();
        assert_eq!(surtitre(&p), None);
        p.surtitre = "SVT · 5e".into();
        assert_eq!(surtitre(&p).as_deref(), Some("SVT · 5E"));
        assert_eq!(sur("#FFB547"), ENCRE);
        assert_eq!(sur("#3E63DD"), "#FFFFFF");
    }

    #[test]
    #[ignore]
    fn apercu_ambiances() {
        let dir = std::env::var("APERCU_SCIENCES").expect("APERCU_SCIENCES");
        for (k, (nom, style)) in crate::composer::PALETTES.iter().enumerate() {
            let ex = exemples();
            let mut p = ex[k * 2 % ex.len()].props.clone();
            p.ambiance = Some(Ambiance::depuis(*style));
            p.stats = true;
            let sc = crate::sciences::Science::Graphique(p);
            let doc = sc.svg(560.0, sc.hauteur(560.0));
            {
                let img = crate::art::rasterize_with_fonts(&doc, 1120).expect("rendu");
                let px: Vec<u8> = img
                    .pixels()
                    .iter()
                    .flat_map(|c| c.to_srgba_unmultiplied())
                    .collect();
                let _ = image::RgbaImage::from_raw(img.size()[0] as u32, img.size()[1] as u32, px)
                    .map(|i| i.save(format!("{dir}/ambiance-{nom}.png")).unwrap());
            }
        }
    }
}
