//! Tableau périodique : les 118 éléments (familles colorées), la fiche d'un élément
//! (configuration électronique, électrons de valence, ion usuel, schéma de Lewis) et le calcul
//! de la masse molaire d'une formule brute.
//!
//! Ce module fournit aussi les outils de chimie communs aux autres outils de chimie
//! ([`composition`], [`masse_molaire`], [`formule_svg`]).

use super::*;

// ─────────────────────────────── Données ───────────────────────────────

/// (symbole, nom, masse molaire en g/mol, électronégativité de Pauling ; 0 si non définie).
/// Masses : masses atomiques standard de l'IUPAC (valeurs conventionnelles) ; pour les
/// éléments sans isotope stable, le nombre de masse de l'isotope le plus stable.
const DONNEES: [(&str, &str, f64, f64); 118] = [
    ("H", "Hydrogène", 1.008, 2.20),
    ("He", "Hélium", 4.0026, 0.0),
    ("Li", "Lithium", 6.94, 0.98),
    ("Be", "Béryllium", 9.0122, 1.57),
    ("B", "Bore", 10.81, 2.04),
    ("C", "Carbone", 12.011, 2.55),
    ("N", "Azote", 14.007, 3.04),
    ("O", "Oxygène", 15.999, 3.44),
    ("F", "Fluor", 18.998, 3.98),
    ("Ne", "Néon", 20.180, 0.0),
    ("Na", "Sodium", 22.990, 0.93),
    ("Mg", "Magnésium", 24.305, 1.31),
    ("Al", "Aluminium", 26.982, 1.61),
    ("Si", "Silicium", 28.085, 1.90),
    ("P", "Phosphore", 30.974, 2.19),
    ("S", "Soufre", 32.06, 2.58),
    ("Cl", "Chlore", 35.45, 3.16),
    ("Ar", "Argon", 39.948, 0.0),
    ("K", "Potassium", 39.098, 0.82),
    ("Ca", "Calcium", 40.078, 1.00),
    ("Sc", "Scandium", 44.956, 1.36),
    ("Ti", "Titane", 47.867, 1.54),
    ("V", "Vanadium", 50.942, 1.63),
    ("Cr", "Chrome", 51.996, 1.66),
    ("Mn", "Manganèse", 54.938, 1.55),
    ("Fe", "Fer", 55.845, 1.83),
    ("Co", "Cobalt", 58.933, 1.88),
    ("Ni", "Nickel", 58.693, 1.91),
    ("Cu", "Cuivre", 63.546, 1.90),
    ("Zn", "Zinc", 65.38, 1.65),
    ("Ga", "Gallium", 69.723, 1.81),
    ("Ge", "Germanium", 72.630, 2.01),
    ("As", "Arsenic", 74.922, 2.18),
    ("Se", "Sélénium", 78.971, 2.55),
    ("Br", "Brome", 79.904, 2.96),
    ("Kr", "Krypton", 83.798, 3.00),
    ("Rb", "Rubidium", 85.468, 0.82),
    ("Sr", "Strontium", 87.62, 0.95),
    ("Y", "Yttrium", 88.906, 1.22),
    ("Zr", "Zirconium", 91.224, 1.33),
    ("Nb", "Niobium", 92.906, 1.6),
    ("Mo", "Molybdène", 95.95, 2.16),
    ("Tc", "Technétium", 98.0, 1.9),
    ("Ru", "Ruthénium", 101.07, 2.2),
    ("Rh", "Rhodium", 102.91, 2.28),
    ("Pd", "Palladium", 106.42, 2.20),
    ("Ag", "Argent", 107.87, 1.93),
    ("Cd", "Cadmium", 112.41, 1.69),
    ("In", "Indium", 114.82, 1.78),
    ("Sn", "Étain", 118.71, 1.96),
    ("Sb", "Antimoine", 121.76, 2.05),
    ("Te", "Tellure", 127.60, 2.1),
    ("I", "Iode", 126.90, 2.66),
    ("Xe", "Xénon", 131.29, 2.60),
    ("Cs", "Césium", 132.91, 0.79),
    ("Ba", "Baryum", 137.33, 0.89),
    ("La", "Lanthane", 138.91, 1.10),
    ("Ce", "Cérium", 140.12, 1.12),
    ("Pr", "Praséodyme", 140.91, 1.13),
    ("Nd", "Néodyme", 144.24, 1.14),
    ("Pm", "Prométhium", 145.0, 1.13),
    ("Sm", "Samarium", 150.36, 1.17),
    ("Eu", "Europium", 151.96, 1.2),
    ("Gd", "Gadolinium", 157.25, 1.20),
    ("Tb", "Terbium", 158.93, 1.2),
    ("Dy", "Dysprosium", 162.50, 1.22),
    ("Ho", "Holmium", 164.93, 1.23),
    ("Er", "Erbium", 167.26, 1.24),
    ("Tm", "Thulium", 168.93, 1.25),
    ("Yb", "Ytterbium", 173.05, 1.1),
    ("Lu", "Lutécium", 174.97, 1.27),
    ("Hf", "Hafnium", 178.49, 1.3),
    ("Ta", "Tantale", 180.95, 1.5),
    ("W", "Tungstène", 183.84, 2.36),
    ("Re", "Rhénium", 186.21, 1.9),
    ("Os", "Osmium", 190.23, 2.2),
    ("Ir", "Iridium", 192.22, 2.20),
    ("Pt", "Platine", 195.08, 2.28),
    ("Au", "Or", 196.97, 2.54),
    ("Hg", "Mercure", 200.59, 2.00),
    ("Tl", "Thallium", 204.38, 1.62),
    ("Pb", "Plomb", 207.2, 2.33),
    ("Bi", "Bismuth", 208.98, 2.02),
    ("Po", "Polonium", 209.0, 2.0),
    ("At", "Astate", 210.0, 2.2),
    ("Rn", "Radon", 222.0, 2.2),
    ("Fr", "Francium", 223.0, 0.7),
    ("Ra", "Radium", 226.0, 0.9),
    ("Ac", "Actinium", 227.0, 1.1),
    ("Th", "Thorium", 232.04, 1.3),
    ("Pa", "Protactinium", 231.04, 1.5),
    ("U", "Uranium", 238.03, 1.38),
    ("Np", "Neptunium", 237.0, 1.36),
    ("Pu", "Plutonium", 244.0, 1.28),
    ("Am", "Américium", 243.0, 1.3),
    ("Cm", "Curium", 247.0, 1.3),
    ("Bk", "Berkélium", 247.0, 1.3),
    ("Cf", "Californium", 251.0, 1.3),
    ("Es", "Einsteinium", 252.0, 1.3),
    ("Fm", "Fermium", 257.0, 1.3),
    ("Md", "Mendélévium", 258.0, 1.3),
    ("No", "Nobélium", 259.0, 1.3),
    ("Lr", "Lawrencium", 266.0, 0.0),
    ("Rf", "Rutherfordium", 267.0, 0.0),
    ("Db", "Dubnium", 268.0, 0.0),
    ("Sg", "Seaborgium", 269.0, 0.0),
    ("Bh", "Bohrium", 270.0, 0.0),
    ("Hs", "Hassium", 269.0, 0.0),
    ("Mt", "Meitnérium", 278.0, 0.0),
    ("Ds", "Darmstadtium", 281.0, 0.0),
    ("Rg", "Roentgenium", 282.0, 0.0),
    ("Cn", "Copernicium", 285.0, 0.0),
    ("Nh", "Nihonium", 286.0, 0.0),
    ("Fl", "Flérovium", 289.0, 0.0),
    ("Mc", "Moscovium", 290.0, 0.0),
    ("Lv", "Livermorium", 293.0, 0.0),
    ("Ts", "Tennesse", 294.0, 0.0),
    ("Og", "Oganesson", 294.0, 0.0),
];

/// Un élément chimique.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Element {
    pub z: u8,
    pub symbole: &'static str,
    pub nom: &'static str,
    /// Masse molaire atomique en g/mol.
    pub masse: f64,
    /// Électronégativité de Pauling, quand elle est définie.
    pub electronegativite: Option<f64>,
}

/// L'élément de numéro atomique `z` (1 à 118).
pub fn element(z: u8) -> Option<Element> {
    let i = (z as usize).checked_sub(1)?;
    let (symbole, nom, masse, en) = *DONNEES.get(i)?;
    Some(Element {
        z,
        symbole,
        nom,
        masse,
        electronegativite: (en > 0.0).then_some(en),
    })
}

fn el(z: u8) -> Element {
    element(z.clamp(1, 118)).unwrap_or(Element {
        z: 1,
        symbole: "H",
        nom: "Hydrogène",
        masse: 1.008,
        electronegativite: Some(2.2),
    })
}

/// Numéro atomique d'un symbole (« Fe » → 26).
pub fn par_symbole(s: &str) -> Option<u8> {
    DONNEES.iter().position(|d| d.0 == s).map(|i| i as u8 + 1)
}

/// La masse est-elle celle de l'isotope le plus stable (élément sans isotope stable) ?
pub fn masse_entre_crochets(z: u8) -> bool {
    z == 43 || z == 61 || (84..=89).contains(&z) || z >= 93
}

/// Masse molaire écrite à la française (« 55,845 », « [98] »).
pub fn masse_texte(z: u8) -> String {
    let e = el(z);
    if masse_entre_crochets(z) {
        format!("[{}]", e.masse as i64)
    } else {
        nombre(e.masse, 3)
    }
}

/// Famille chimique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Famille {
    Alcalins,
    AlcalinoTerreux,
    Transition,
    MetauxPauvres,
    Metalloides,
    NonMetaux,
    Halogenes,
    GazNobles,
    Lanthanides,
    Actinides,
}

impl Famille {
    pub const TOUTES: [Famille; 10] = [
        Famille::Alcalins,
        Famille::AlcalinoTerreux,
        Famille::Transition,
        Famille::MetauxPauvres,
        Famille::Metalloides,
        Famille::NonMetaux,
        Famille::Halogenes,
        Famille::GazNobles,
        Famille::Lanthanides,
        Famille::Actinides,
    ];
    pub fn nom(self) -> &'static str {
        match self {
            Famille::Alcalins => "Métaux alcalins",
            Famille::AlcalinoTerreux => "Alcalino-terreux",
            Famille::Transition => "Métaux de transition",
            Famille::MetauxPauvres => "Métaux pauvres",
            Famille::Metalloides => "Métalloïdes",
            Famille::NonMetaux => "Non-métaux",
            Famille::Halogenes => "Halogènes",
            Famille::GazNobles => "Gaz nobles",
            Famille::Lanthanides => "Lanthanides",
            Famille::Actinides => "Actinides",
        }
    }
    /// (fond de la case, encre).
    pub fn couleurs(self) -> (&'static str, &'static str) {
        match self {
            Famille::Alcalins => ("#FDD3CB", "#B3261E"),
            Famille::AlcalinoTerreux => ("#FDE3C0", "#A65A00"),
            Famille::Transition => ("#F6EDB8", "#7A6200"),
            Famille::MetauxPauvres => ("#DCE9D2", "#3C6E2A"),
            Famille::Metalloides => ("#CDEBE2", "#1F7A64"),
            Famille::NonMetaux => ("#D4E6F7", "#1E5E95"),
            Famille::Halogenes => ("#DDDEFB", "#3B3FB0"),
            Famille::GazNobles => ("#ECDAF7", "#7B2FB7"),
            Famille::Lanthanides => ("#F9D7E9", "#A0306E"),
            Famille::Actinides => ("#F2D6D2", "#8E3B3B"),
        }
    }
}

/// Bloc du tableau (dernière sous-couche remplie).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bloc {
    S,
    P,
    D,
    F,
}

impl Bloc {
    pub const TOUS: [Bloc; 4] = [Bloc::S, Bloc::P, Bloc::D, Bloc::F];
    pub fn lettre(self) -> &'static str {
        match self {
            Bloc::S => "s",
            Bloc::P => "p",
            Bloc::D => "d",
            Bloc::F => "f",
        }
    }
}

const DEBUTS: [u8; 7] = [1, 3, 11, 19, 37, 55, 87];

/// Période (ligne) de l'élément.
pub fn periode(z: u8) -> u8 {
    match z {
        0..=2 => 1,
        3..=10 => 2,
        11..=18 => 3,
        19..=36 => 4,
        37..=54 => 5,
        55..=86 => 6,
        _ => 7,
    }
}

/// Groupe (colonne 1 à 18) ; `None` pour les lanthanides et les actinides (bloc f).
pub fn groupe(z: u8) -> Option<u8> {
    let z = z.clamp(1, 118);
    let per = periode(z);
    let k = z - DEBUTS[per as usize - 1] + 1;
    Some(match per {
        1 => {
            if z == 1 {
                1
            } else {
                18
            }
        }
        2 | 3 => {
            if k <= 2 {
                k
            } else {
                k + 10
            }
        }
        4 | 5 => k,
        _ => {
            if k <= 2 {
                k
            } else if k <= 17 {
                return None;
            } else {
                k - 14
            }
        }
    })
}

pub fn bloc(z: u8) -> Bloc {
    if periode(z) == 1 {
        return Bloc::S;
    }
    match groupe(z) {
        None => Bloc::F,
        Some(1 | 2) => Bloc::S,
        Some(3..=12) => Bloc::D,
        _ => Bloc::P,
    }
}

pub fn famille(z: u8) -> Famille {
    match z {
        57..=71 => Famille::Lanthanides,
        89..=103 => Famille::Actinides,
        2 | 10 | 18 | 36 | 54 | 86 | 118 => Famille::GazNobles,
        9 | 17 | 35 | 53 | 85 | 117 => Famille::Halogenes,
        5 | 14 | 32 | 33 | 51 | 52 => Famille::Metalloides,
        1 | 6 | 7 | 8 | 15 | 16 | 34 => Famille::NonMetaux,
        _ => match groupe(z) {
            Some(1) => Famille::Alcalins,
            Some(2) => Famille::AlcalinoTerreux,
            Some(3..=12) => Famille::Transition,
            _ => Famille::MetauxPauvres,
        },
    }
}

/// Sous-couches dans l'ordre de remplissage (règle de Klechkowski) : (n, l).
const ORDRE: [(u8, u8); 19] = [
    (1, 0),
    (2, 0),
    (2, 1),
    (3, 0),
    (3, 1),
    (4, 0),
    (3, 2),
    (4, 1),
    (5, 0),
    (4, 2),
    (5, 1),
    (6, 0),
    (4, 3),
    (5, 2),
    (6, 1),
    (7, 0),
    (5, 3),
    (6, 2),
    (7, 1),
];

/// Configuration électronique à l'état fondamental : (n, l, nombre d'électrons), dans l'ordre
/// de remplissage, avec les exceptions connues (Cr, Cu, Mo, Ag, Au, Pd…).
pub fn configuration(z: u8) -> Vec<(u8, u8, u8)> {
    let z = z.clamp(1, 118);
    let mut e = [0u8; 19];
    let mut reste = z;
    for (i, &(_, l)) in ORDRE.iter().enumerate() {
        let cap = 2 * (2 * l + 1);
        let k = reste.min(cap);
        e[i] = k;
        reste -= k;
        if reste == 0 {
            break;
        }
    }
    let idx = |n: u8, l: u8| ORDRE.iter().position(|&s| s == (n, l)).unwrap_or(0);
    let mut deplacer = |de: (u8, u8), vers: (u8, u8), k: u8| {
        let (a, b) = (idx(de.0, de.1), idx(vers.0, vers.1));
        let k = k.min(e[a]);
        e[a] -= k;
        e[b] += k;
    };
    match z {
        24 | 29 => deplacer((4, 0), (3, 2), 1),
        41 | 42 | 44 | 45 | 47 => deplacer((5, 0), (4, 2), 1),
        46 => deplacer((5, 0), (4, 2), 2),
        57 | 58 | 64 => deplacer((4, 3), (5, 2), 1),
        78 | 79 => deplacer((6, 0), (5, 2), 1),
        89 | 91 | 92 | 93 | 96 => deplacer((5, 3), (6, 2), 1),
        90 => deplacer((5, 3), (6, 2), 2),
        103 => deplacer((6, 2), (7, 1), 1),
        _ => {}
    }
    ORDRE
        .iter()
        .zip(e)
        .filter(|(_, k)| *k > 0)
        .map(|(&(n, l), k)| (n, l, k))
        .collect()
}

const LETTRES: [&str; 4] = ["s", "p", "d", "f"];

/// Configuration en SVG (exposants en `<tspan>`), complète pour Z ≤ 36, avec le cœur de gaz
/// noble au-delà (« [Kr] 5s² 4d¹⁰ »). Renvoie aussi le texte brut (pour estimer la largeur).
pub fn configuration_svg(z: u8, taille: f32) -> (String, String) {
    let conf = configuration(z);
    let (coeur, saut) = match z {
        0..=36 => ("", 0),
        37..=54 => ("[Kr]", 8),
        55..=86 => ("[Xe]", 11),
        _ => ("[Rn]", 15),
    };
    let mut svg = String::new();
    let mut brut = String::new();
    if !coeur.is_empty() {
        svg.push_str(coeur);
        brut.push_str(coeur);
    }
    for &(n, l, k) in conf.iter() {
        let i = ORDRE.iter().position(|&s| s == (n, l)).unwrap_or(0);
        if i < saut {
            continue;
        }
        if !brut.is_empty() {
            svg.push(' ');
            brut.push(' ');
        }
        svg.push_str(&format!(
            "{n}{}{}",
            LETTRES[l as usize],
            exposant(&k.to_string(), taille)
        ));
        brut.push_str(&format!("{n}{}{k}", LETTRES[l as usize]));
    }
    (svg, brut)
}

/// Électrons de valence et numéro de la couche externe.
pub fn valence(z: u8) -> (u8, u8) {
    let conf = configuration(z);
    let nmax = conf.iter().map(|c| c.0).max().unwrap_or(1);
    let mut n_val: u8 = conf.iter().filter(|c| c.0 == nmax).map(|c| c.2).sum();
    if bloc(z) == Bloc::D {
        n_val += conf
            .iter()
            .filter(|c| c.0 + 1 == nmax && c.1 == 2)
            .map(|c| c.2)
            .sum::<u8>();
    }
    (n_val, nmax)
}

/// Ions monoatomiques usuels (charges).
pub fn ions_usuels(z: u8) -> Vec<i8> {
    match z {
        26 => vec![2, 3],
        29 => vec![2, 1],
        30 | 28 | 27 | 25 | 82 | 50 | 80 | 48 => vec![2],
        47 => vec![1],
        24 => vec![3],
        79 => vec![3],
        13 => vec![3],
        7 | 15 => vec![-3],
        8 | 16 | 34 => vec![-2],
        _ => match (famille(z), groupe(z)) {
            (Famille::Halogenes, _) if z < 85 => vec![-1],
            (_, Some(1)) if z < 87 => vec![1],
            (_, Some(2)) if z < 88 => vec![2],
            _ => vec![],
        },
    }
}

fn charge_texte(q: i8) -> String {
    let s = if q > 0 { "+" } else { "−" };
    if q.abs() == 1 {
        s.into()
    } else {
        format!("{}{s}", q.abs())
    }
}

fn exposant(t: &str, taille: f32) -> String {
    format!(
        r#"<tspan baseline-shift="super" font-size="{:.2}">{}</tspan>"#,
        taille * 0.66,
        esc(t)
    )
}

fn indice(t: &str, taille: f32) -> String {
    format!(
        r#"<tspan baseline-shift="sub" font-size="{:.2}">{}</tspan>"#,
        taille * 0.68,
        esc(t)
    )
}

/// Une formule chimique écrite en SVG (contenu d'un `<text>`) : indices et charges en
/// `<tspan>`. « H2O », « Ca(OH)2 », « CuSO4·5H2O », « Cu^2+ », « HO- », « SO4^{2-} ».
pub fn formule_svg(f: &str, taille: f32) -> String {
    let c: Vec<char> = f.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    let mut apres_espece = false;
    while i < c.len() {
        let ch = c[i];
        if ch.is_ascii_digit() {
            let mut d = String::new();
            while i < c.len() && c[i].is_ascii_digit() {
                d.push(c[i]);
                i += 1;
            }
            if apres_espece {
                o.push_str(&indice(&d, taille));
            } else {
                o.push_str(&d);
            }
            continue;
        }
        match ch {
            '^' => {
                i += 1;
                let mut t = String::new();
                if c.get(i) == Some(&'{') {
                    i += 1;
                    while i < c.len() && c[i] != '}' {
                        t.push(c[i]);
                        i += 1;
                    }
                    i += 1;
                } else {
                    while i < c.len() && (c[i].is_ascii_digit() || c[i] == '+' || c[i] == '-') {
                        t.push(c[i]);
                        i += 1;
                    }
                }
                o.push_str(&exposant(&t.replace('-', "−"), taille));
                apres_espece = false;
                continue;
            }
            '+' | '-'
                if apres_espece && c.get(i + 1).is_none_or(|n| n.is_whitespace() || *n == '(') =>
            {
                o.push_str(&exposant(if ch == '+' { "+" } else { "−" }, taille));
                apres_espece = false;
            }
            '·' | '*' | '.' => {
                o.push('·');
                apres_espece = false;
            }
            ')' | ']' => {
                o.push(ch);
                apres_espece = true;
            }
            c2 if c2.is_ascii_uppercase() => {
                o.push(c2);
                apres_espece = true;
            }
            c2 if c2.is_ascii_lowercase() => {
                o.push(c2);
                // Seconde lettre d'un symbole (« Ca ») ; sinon état physique (« aq ») : pas d'indice.
                apres_espece = i > 0 && c[i - 1].is_ascii_uppercase();
            }
            c2 => {
                o.push_str(&esc(&c2.to_string()));
                apres_espece = false;
            }
        }
        i += 1;
    }
    o
}

/// Retire un état physique final : « H2O(l) » → (« H2O », Some(« l »)).
pub fn sans_etat(f: &str) -> (&str, Option<&str>) {
    let t = f.trim();
    for e in ["(aq)", "(s)", "(l)", "(g)"] {
        if let Some(r) = t.strip_suffix(e) {
            return (r.trim_end(), Some(&e[1..e.len() - 1]));
        }
    }
    (t, None)
}

/// Retire la charge finale : « Cu^2+ » → (« Cu », 2), « HO- » → (« HO », −1).
pub fn sans_charge(f: &str) -> (&str, i32) {
    let t = f.trim();
    if let Some(p) = t.find('^') {
        let s: String = t[p + 1..]
            .chars()
            .filter(|c| !matches!(c, '{' | '}'))
            .collect();
        let signe = if s.contains('-') || s.contains('−') {
            -1
        } else {
            1
        };
        let n: i32 = s
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or(1);
        return (&t[..p], signe * n.max(1));
    }
    if let Some(r) = t.strip_suffix('+') {
        return (r, 1);
    }
    if let Some(r) = t.strip_suffix('-').or_else(|| t.strip_suffix('−')) {
        return (r, -1);
    }
    (t, 0)
}

/// Composition d'une formule brute : (Z, nombre d'atomes), dans l'ordre d'apparition.
/// Gère les parenthèses, les crochets, les hydrates (« CuSO4·5H2O »), l'état et la charge.
pub fn composition(formule: &str) -> Result<Vec<(u8, f64)>, String> {
    let (f, _) = sans_etat(formule);
    let (f, _) = sans_charge(f);
    let c: Vec<char> = f.chars().filter(|c| !c.is_whitespace()).collect();
    if c.is_empty() {
        return Err("Formule vide".into());
    }
    let mut total: Vec<(u8, f64)> = Vec::new();
    // Les parties séparées par « · » (hydrates), chacune avec son coefficient.
    for partie in c.split(|ch| matches!(ch, '·' | '*' | '.' | '•')) {
        if partie.is_empty() {
            return Err("Point d'hydrate mal placé".into());
        }
        let mut i = 0;
        let coef = lire_nombre(partie, &mut i).unwrap_or(1.0);
        let mut j = i;
        let g = groupe_formule(partie, &mut j, None)?;
        if j < partie.len() {
            return Err(format!("Caractère inattendu « {} »", partie[j]));
        }
        if g.is_empty() {
            return Err("Aucun élément dans la formule".into());
        }
        for (z, n) in g {
            ajouter(&mut total, z, n * coef);
        }
    }
    Ok(total)
}

fn ajouter(v: &mut Vec<(u8, f64)>, z: u8, n: f64) {
    if let Some(e) = v.iter_mut().find(|e| e.0 == z) {
        e.1 += n;
    } else {
        v.push((z, n));
    }
}

fn lire_nombre(c: &[char], i: &mut usize) -> Option<f64> {
    let d: String = c[*i..].iter().take_while(|c| c.is_ascii_digit()).collect();
    if d.is_empty() {
        return None;
    }
    *i += d.len();
    d.parse().ok()
}

fn groupe_formule(c: &[char], i: &mut usize, fin: Option<char>) -> Result<Vec<(u8, f64)>, String> {
    let mut v: Vec<(u8, f64)> = Vec::new();
    while *i < c.len() {
        let ch = c[*i];
        if Some(ch) == fin {
            *i += 1;
            return Ok(v);
        }
        if ch.is_ascii_uppercase() {
            let mut s = ch.to_string();
            *i += 1;
            if *i < c.len() && c[*i].is_ascii_lowercase() {
                s.push(c[*i]);
                *i += 1;
            }
            let z = par_symbole(&s).ok_or_else(|| format!("Élément « {s} » inconnu"))?;
            let n = lire_nombre(c, i).unwrap_or(1.0);
            ajouter(&mut v, z, n);
        } else if ch == '(' || ch == '[' {
            *i += 1;
            let g = groupe_formule(c, i, Some(if ch == '(' { ')' } else { ']' }))?;
            let n = lire_nombre(c, i).unwrap_or(1.0);
            for (z, k) in g {
                ajouter(&mut v, z, k * n);
            }
        } else if ch == ')' || ch == ']' {
            return Err("Parenthèse fermante en trop".into());
        } else if ch.is_ascii_lowercase() {
            return Err(format!("Un symbole commence par une majuscule (« {ch} »)"));
        } else {
            return Err(format!("Caractère inattendu « {ch} »"));
        }
    }
    if fin.is_some() {
        return Err("Parenthèse non refermée".into());
    }
    Ok(v)
}

/// Masse molaire d'une formule brute, en g/mol.
pub fn masse_molaire(formule: &str) -> Result<f64, String> {
    Ok(composition(formule)?
        .iter()
        .map(|&(z, n)| el(z).masse * n)
        .sum())
}

// ─────────────────────────────── Réglages ───────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Vue {
    #[default]
    Tableau,
    Fiche,
    MasseMolaire,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub vue: Vue,
    /// Élément choisi (fiche, case entourée).
    pub z: u8,
    /// Famille mise en évidence.
    pub famille: Option<Famille>,
    /// Bloc mis en évidence.
    pub bloc: Option<Bloc>,
    /// Seulement les 18 premiers éléments (classe de seconde).
    pub seconde: bool,
    pub noms: bool,
    pub masses: bool,
    pub legende: bool,
    /// Choisir un élément en cliquant sur le petit tableau de la fiche.
    pub navigation: bool,
    pub formule: String,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            vue: Vue::Tableau,
            z: 8,
            famille: None,
            bloc: None,
            seconde: false,
            noms: true,
            masses: true,
            legende: true,
            navigation: true,
            formule: "C6H12O6".into(),
        }
    }
}

// ─────────────────────────────── Géométrie ───────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl R {
    fn new(x: f32, y: f32, w: f32, h: f32) -> R {
        R {
            x: fini(x),
            y: fini(y),
            w: fini(w).max(0.0),
            h: fini(h).max(0.0),
        }
    }
    fn contient(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }
}

/// Ce qui se trouve sous le pointeur.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cible {
    Element(u8),
    Famille(Famille),
    Precedent,
    Suivant,
    Ligne(usize),
}

struct Grille {
    cases: Vec<(u8, R)>,
    /// Cases de renvoi « 57–71 » et « 89–103 ».
    renvois: Vec<(R, Famille, &'static str)>,
    c: f32,
    bas: f32,
}

fn grille(seconde: bool, x0: f32, y0: f32, largeur: f32, cmax: f32) -> Grille {
    let cols = if seconde { 8.0 } else { 18.0 };
    let c = (largeur / cols).min(cmax).max(1.0);
    let ch = if seconde { c * 1.05 } else { c * 1.1 };
    let x0 = x0 + (largeur - c * cols).max(0.0) / 2.0;
    let gap = (c * 0.06).clamp(0.5, 3.0);
    let mut cases = Vec::new();
    let mut renvois = Vec::new();
    let case = |col: f32, lig: f32| {
        R::new(
            x0 + col * c + gap / 2.0,
            y0 + lig * ch + gap / 2.0,
            c - gap,
            ch - gap,
        )
    };
    if seconde {
        for z in 1..=18u8 {
            let g = groupe(z).unwrap_or(1);
            let col = if g <= 2 { g - 1 } else { g - 11 };
            cases.push((z, case(col as f32, (periode(z) - 1) as f32)));
        }
        return Grille {
            cases,
            renvois,
            c,
            bas: y0 + 3.0 * ch,
        };
    }
    let f0 = 7.0 + 0.35;
    for z in 1..=118u8 {
        let r = match z {
            57..=71 => case((z - 57 + 2) as f32, f0),
            89..=103 => case((z - 89 + 2) as f32, f0 + 1.0),
            _ => case((groupe(z).unwrap_or(1) - 1) as f32, (periode(z) - 1) as f32),
        };
        cases.push((z, r));
    }
    renvois.push((case(2.0, 5.0), Famille::Lanthanides, "57–71"));
    renvois.push((case(2.0, 6.0), Famille::Actinides, "89–103"));
    Grille {
        cases,
        renvois,
        c,
        bas: y0 + (f0 + 2.0) * ch,
    }
}

fn marge(w: f32) -> f32 {
    (w * 0.025).clamp(6.0, 18.0)
}

fn taille_titre(w: f32) -> f32 {
    (w / 34.0).clamp(10.0, 19.0)
}

fn largeur_texte(s: &str, taille: f32, gras: bool) -> f32 {
    s.chars().count() as f32 * taille * if gras { 0.62 } else { 0.57 }
}

struct GeoTableau {
    titre_y: f32,
    grille: Grille,
    cle: Option<R>,
    legende: Vec<(Famille, R)>,
    fs_leg: f32,
    h: f32,
}

fn familles_presentes(seconde: bool) -> Vec<Famille> {
    let n = if seconde { 18 } else { 118 };
    Famille::TOUTES
        .iter()
        .copied()
        .filter(|f| (1..=n).any(|z| famille(z) == *f))
        .collect()
}

fn geo_tableau(p: &Props, w: f32) -> GeoTableau {
    let m = marge(w);
    let ft = taille_titre(w);
    let titre_y = m + ft;
    let y0 = titre_y + ft * 0.95;
    let g = grille(p.seconde, m, y0, w - 2.0 * m, f32::MAX);
    let c = g.c;
    let x0 = g.cases.first().map(|c| c.1.x).unwrap_or(m);
    let cle =
        (!p.seconde && c >= 26.0).then(|| R::new(x0 + 2.35 * c, y0 + 0.12 * c, 2.2 * c, 2.75 * c));
    let mut legende = Vec::new();
    let fs_leg = (w / 64.0).clamp(7.5, 12.0);
    let mut y = g.bas + m * 0.8;
    if p.legende {
        let mut x = m;
        let hc = fs_leg * 2.0;
        for f in familles_presentes(p.seconde) {
            let lw = largeur_texte(f.nom(), fs_leg, false) + fs_leg * 2.6;
            if x + lw > w - m && x > m {
                x = m;
                y += hc + fs_leg * 0.5;
            }
            legende.push((f, R::new(x, y, lw, hc)));
            x += lw + fs_leg * 0.5;
        }
        y += hc;
    }
    GeoTableau {
        titre_y,
        grille: g,
        cle,
        legende,
        fs_leg,
        h: y + m,
    }
}

struct GeoFiche {
    case: R,
    prec: R,
    suiv: R,
    infos: (f32, f32, f32),
    fs: f32,
    lewis: R,
    grille: Option<Grille>,
    aide_y: f32,
    h: f32,
}

/// Lignes d'information de la fiche : (libellé, valeur SVG, valeur brute).
fn lignes_fiche(z: u8, fs: f32) -> Vec<(&'static str, String, String)> {
    let e = el(z);
    let f = famille(z);
    let mut v = Vec::new();
    v.push(("Famille", esc(f.nom()), f.nom().to_string()));
    let grp = groupe(z)
        .map(|g| g.to_string())
        .unwrap_or_else(|| "— (bloc f)".into());
    let pg = format!(
        "{} · groupe {} · bloc {}",
        periode(z),
        grp,
        bloc(z).lettre()
    );
    v.push(("Période", esc(&pg), pg.clone()));
    let (cs, cb) = configuration_svg(z, fs);
    v.push(("Configuration", cs, cb));
    let (nv, n) = valence(z);
    let val = format!("{nv} (couche externe n = {n})");
    v.push(("Électrons de valence", esc(&val), val.clone()));
    let ions = ions_usuels(z);
    if ions.is_empty() {
        let t = if f == Famille::GazNobles {
            "aucun (déjà stable)"
        } else {
            "—"
        };
        v.push(("Ion usuel", esc(t), t.into()));
    } else {
        let mut s = String::new();
        let mut b = String::new();
        for (i, q) in ions.iter().enumerate() {
            if i > 0 {
                s.push_str(", ");
                b.push_str(", ");
            }
            s.push_str(&esc(e.symbole));
            s.push_str(&exposant(&charge_texte(*q), fs));
            b.push_str(&format!("{}{}", e.symbole, charge_texte(*q)));
        }
        v.push((
            if ions.len() > 1 {
                "Ions usuels"
            } else {
                "Ion usuel"
            },
            s,
            b,
        ));
    }
    let en = e
        .electronegativite
        .map(|x| nombre(x, 2))
        .unwrap_or_else(|| "non définie".into());
    v.push(("Électronégativité", esc(&en), en.clone()));
    let mt = format!("{} g/mol", masse_texte(z));
    v.push(("Masse molaire", esc(&mt), mt.clone()));
    v
}

fn geo_fiche(p: &Props, w: f32) -> GeoFiche {
    let m = marge(w);
    let fs = (w / 52.0).clamp(8.5, 13.5);
    let lh = fs * 1.85;
    let lignes = lignes_fiche(p.z, fs);
    let large = w >= 470.0;
    let s = if large {
        (w * 0.27).clamp(110.0, 200.0)
    } else {
        (w * 0.5).clamp(80.0, 160.0)
    };
    let case = if large {
        R::new(m, m, s, s * 1.08)
    } else {
        R::new((w - s) / 2.0, m, s, s * 1.08)
    };
    let bh = fs * 2.0;
    let by = case.y + case.h + fs * 0.6;
    let prec = R::new(case.x, by, case.w * 0.48, bh);
    let suiv = R::new(case.x + case.w * 0.52, by, case.w * 0.48, bh);
    let sous_case = by + bh;
    let avec_lewis = matches!(bloc(p.z), Bloc::S | Bloc::P);
    let lw = if avec_lewis {
        (s * 0.85).max(90.0)
    } else {
        (s * 0.85).max(120.0)
    };
    let (ix, iy, iw, lewis, bas_infos);
    // Hauteur des infos (une ligne de plus quand la valeur ne tient pas à côté du libellé).
    let hauteur_infos = |largeur: f32| -> f32 {
        lignes
            .iter()
            .map(|(l, _, b)| {
                if largeur_texte(&format!("{l} : {b}"), fs, false) > largeur {
                    2.0
                } else {
                    1.0
                }
            })
            .sum::<f32>()
            * lh
    };
    if large {
        ix = case.x + case.w + m * 1.4;
        let lewis_a_droite = w >= 720.0;
        iw = if lewis_a_droite {
            w - m - lw - m - ix
        } else {
            w - m - ix
        };
        iy = m + fs;
        let hi = hauteur_infos(iw);
        if lewis_a_droite {
            lewis = R::new(w - m - lw, m, lw, lw * 1.05);
            bas_infos = (iy + hi).max(lewis.y + lewis.h).max(sous_case);
        } else {
            let ly = sous_case.max(iy + hi) + fs * 0.6;
            lewis = R::new(ix, ly, lw.min(w - m - ix), lw * 0.9);
            bas_infos = lewis.y + lewis.h;
        }
    } else {
        ix = m;
        iw = w - 2.0 * m;
        iy = sous_case + fs * 1.8;
        let hi = hauteur_infos(iw);
        lewis = R::new(
            (w - lw.min(w - 2.0 * m)) / 2.0,
            iy + hi,
            lw.min(w - 2.0 * m),
            lw * 0.9,
        );
        bas_infos = lewis.y + lewis.h;
    }
    let mut y = bas_infos + m;
    let mut aide_y = y;
    let grille = if p.navigation {
        let g = grille(false, m, y, w - 2.0 * m, 26.0);
        y = g.bas + fs * 0.4;
        aide_y = y + fs;
        y = aide_y + fs * 0.4;
        Some(g)
    } else {
        None
    };
    GeoFiche {
        case,
        prec,
        suiv,
        infos: (ix, iy, iw),
        fs,
        lewis,
        grille,
        aide_y,
        h: y + m * 0.6,
    }
}

struct GeoMasse {
    fs: f32,
    titre_y: f32,
    lignes: Vec<R>,
    cols: [f32; 5],
    calcul_y: f32,
    calcul: Vec<String>,
    resultat_y: f32,
    barre: Vec<(usize, R)>,
    h: f32,
}

fn geo_masse(p: &Props, w: f32, comp: &Result<Vec<(u8, f64)>, String>) -> GeoMasse {
    let m = marge(w);
    let fs = (w / 50.0).clamp(8.0, 13.0);
    let fb = (w / 22.0).clamp(13.0, 28.0);
    let titre_y = m + fb;
    let mut y = titre_y + fb * 0.7;
    let lw = w - 2.0 * m;
    let fr = [0.0, 0.27, 0.45, 0.66, 0.88];
    let cols = fr.map(|f| m + f * lw);
    let rh = fs * 2.0;
    let mut lignes = Vec::new();
    let mut calcul = Vec::new();
    let mut barre = Vec::new();
    match comp {
        Ok(v) => {
            y += rh; // en-tête
            for _ in v {
                lignes.push(R::new(m, y, lw, rh));
                y += rh;
            }
            y += fs * 1.6;
            // Le calcul, coupé en lignes selon la largeur.
            let termes: Vec<String> = v
                .iter()
                .map(|&(z, n)| {
                    if n == 1.0 {
                        masse_texte(z)
                    } else {
                        format!("{} × {}", nombre(n, 3), masse_texte(z))
                    }
                })
                .collect();
            let symboles: Vec<String> = v
                .iter()
                .map(|&(z, n)| {
                    if n == 1.0 {
                        format!("M({})", el(z).symbole)
                    } else {
                        format!("{} × M({})", nombre(n, 3), el(z).symbole)
                    }
                })
                .collect();
            let mut ligne = String::from("M = ");
            for (i, t) in symboles.iter().chain(termes.iter()).enumerate() {
                if i == symboles.len() {
                    calcul.push(ligne);
                    ligne = String::from("M = ");
                }
                let i = if i >= symboles.len() {
                    i - symboles.len()
                } else {
                    i
                };
                let morceau = if i == 0 { t.clone() } else { format!(" + {t}") };
                if largeur_texte(&(ligne.clone() + &morceau), fs, false) > lw && ligne.len() > 4 {
                    calcul.push(ligne);
                    ligne = String::from("     ") + morceau.trim_start();
                } else {
                    ligne.push_str(&morceau);
                }
            }
            calcul.push(ligne);
            let calcul_y = y;
            y += calcul.len() as f32 * fs * 1.6;
            let resultat_y = y + fs * 0.4;
            y = resultat_y + fs * 1.4;
            let total: f64 = v.iter().map(|&(z, n)| el(z).masse * n).sum();
            let bh = fs * 1.9;
            let mut x = m;
            for (i, &(z, n)) in v.iter().enumerate() {
                let part = if total > 0.0 {
                    (el(z).masse * n / total) as f32
                } else {
                    0.0
                };
                let bw = part * lw;
                barre.push((i, R::new(x, y, bw, bh)));
                x += bw;
            }
            y += bh + fs * 1.6;
            GeoMasse {
                fs,
                titre_y,
                lignes,
                cols,
                calcul_y,
                calcul,
                resultat_y,
                barre,
                h: y + m * 0.5,
            }
        }
        Err(_) => {
            let _ = p;
            GeoMasse {
                fs,
                titre_y,
                lignes,
                cols,
                calcul_y: y + fs,
                calcul,
                resultat_y: y + fs * 3.0,
                barre,
                h: y + fs * 5.0 + m,
            }
        }
    }
}

// ─────────────────────────────── Dessin ───────────────────────────────

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let mut o = carte(w, h);
    match p.vue {
        Vue::Tableau => svg_tableau(&mut o, p, w),
        Vue::Fiche => svg_fiche(&mut o, p, w),
        Vue::MasseMolaire => svg_masse(&mut o, p, w),
    }
    o
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let w = sain(w, 400.0);
    match p.vue {
        Vue::Tableau => geo_tableau(p, w).h,
        Vue::Fiche => geo_fiche(p, w).h,
        Vue::MasseMolaire => {
            let comp = composition(&p.formule);
            geo_masse(p, w, &comp).h
        }
    }
}

fn mis_en_evidence(p: &Props, z: u8) -> bool {
    p.famille.is_none_or(|f| famille(z) == f) && p.bloc.is_none_or(|b| bloc(z) == b)
}

fn dessiner_case(o: &mut String, z: u8, r: R, p: &Props, details: bool) {
    let e = el(z);
    let (fond, encre) = famille(z).couleurs();
    let attenue = !mis_en_evidence(p, z);
    let op = if attenue { 0.22 } else { 1.0 };
    let rx = (r.w * 0.12).min(8.0);
    o.push_str(&format!(
        r#"<g opacity="{op}"><rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{rx:.2}" fill="{fond}" stroke="{encre}" stroke-opacity="0.35" stroke-width="{:.2}"/>"#,
        r.x,
        r.y,
        r.w,
        r.h,
        (r.w * 0.025).clamp(0.4, 1.2)
    ));
    let cx = r.x + r.w / 2.0;
    if r.w < 13.0 {
        o.push_str(&texte_police(
            cx,
            r.y + r.h * 0.66,
            r.w * 0.46,
            encre,
            "middle",
            true,
            e.symbole,
            TITRES,
        ));
        o.push_str("</g>");
        return;
    }
    let fz = (r.w * 0.2).min(14.0);
    o.push_str(&texte(
        r.x + r.w * 0.1,
        r.y + fz * 1.1,
        fz,
        encre,
        "start",
        false,
        &z.to_string(),
    ));
    let bas = details && r.w >= 34.0 && (p.noms || p.masses);
    if bas {
        let fsym = r.w * 0.34;
        o.push_str(&texte_police(
            cx,
            r.y + r.h * 0.57,
            fsym,
            ENCRE,
            "middle",
            true,
            e.symbole,
            TITRES,
        ));
        if p.noms {
            let fn_ = (r.w * 0.14)
                .min(r.w * 0.9 / (e.nom.chars().count() as f32 * 0.58))
                .min(13.0);
            o.push_str(&texte(
                cx,
                r.y + r.h * (if p.masses { 0.75 } else { 0.84 }),
                fn_,
                ENCRE2,
                "middle",
                false,
                e.nom,
            ));
        }
        if p.masses {
            let mt = if masse_entre_crochets(z) {
                masse_texte(z)
            } else {
                nombre(e.masse, 2)
            };
            o.push_str(&texte(
                cx,
                r.y + r.h * (if p.noms { 0.9 } else { 0.84 }),
                (r.w * 0.13).min(12.0),
                ENCRE2,
                "middle",
                false,
                &mt,
            ));
        }
    } else {
        o.push_str(&texte_police(
            cx,
            r.y + r.h * 0.7,
            r.w * 0.4,
            ENCRE,
            "middle",
            true,
            e.symbole,
            TITRES,
        ));
    }
    o.push_str("</g>");
}

fn texte_police(
    x: f32,
    y: f32,
    taille: f32,
    couleur: &str,
    ancre: &str,
    gras: bool,
    contenu: &str,
    police: &str,
) -> String {
    texte(x, y, taille, couleur, ancre, gras, contenu).replacen(
        &format!(r#"font-family="{POLICE}""#),
        &format!(r#"font-family="{police}""#),
        1,
    )
}

fn contour_choisi(o: &mut String, r: R) {
    let e = (r.w * 0.05).clamp(1.4, 3.0);
    o.push_str(&format!(
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="none" stroke="{ORANGE}" stroke-width="{e:.2}"/>"#,
        r.x - e / 2.0,
        r.y - e / 2.0,
        r.w + e,
        r.h + e,
        (r.w * 0.14).min(9.0)
    ));
}

fn dessiner_grille(o: &mut String, g: &Grille, p: &Props, details: bool) {
    for &(r, f, t) in &g.renvois {
        let (fond, encre) = f.couleurs();
        let op = if p.famille.is_none_or(|x| x == f) && p.bloc.is_none_or(|b| b == Bloc::F) {
            1.0
        } else {
            0.22
        };
        o.push_str(&format!(
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{fond}" opacity="{op}" stroke="{encre}" stroke-opacity="0.35" stroke-dasharray="2 2" stroke-width="0.8"/>"#,
            r.x,
            r.y,
            r.w,
            r.h,
            (r.w * 0.12).min(8.0)
        ));
        if r.w >= 16.0 {
            o.push_str(&texte(
                r.x + r.w / 2.0,
                r.y + r.h * 0.58,
                (r.w * 0.19).min(12.0),
                encre,
                "middle",
                true,
                t,
            ));
        }
    }
    for &(z, r) in &g.cases {
        dessiner_case(o, z, r, p, details);
    }
    if let Some(&(_, r)) = g.cases.iter().find(|c| c.0 == p.z) {
        contour_choisi(o, r);
    }
}

fn svg_tableau(o: &mut String, p: &Props, w: f32) {
    let g = geo_tableau(p, w);
    let m = marge(w);
    let ft = taille_titre(w);
    let titre = if p.seconde {
        "Les 18 premiers éléments"
    } else {
        "Tableau périodique des éléments"
    };
    o.push_str(&texte_police(
        m, g.titre_y, ft, ENCRE, "start", true, titre, TITRES,
    ));
    let sous = match (p.famille, p.bloc) {
        (Some(f), _) => format!("En évidence : {}", f.nom().to_lowercase()),
        (None, Some(b)) => format!("En évidence : bloc {}", b.lettre()),
        _ => String::new(),
    };
    if !sous.is_empty() && w >= 300.0 {
        o.push_str(&texte(
            w - m,
            g.titre_y,
            ft * 0.62,
            ORANGE,
            "end",
            true,
            &sous,
        ));
    }
    // Numéros de groupe et de période, quand la place le permet.
    let c = g.grille.c;
    if c >= 22.0 {
        let fz = (c * 0.2).min(11.0);
        for &(z, r) in &g.grille.cases {
            if let Some(gr) = groupe(z) {
                let haut = !g.grille.cases.iter().any(|&(z2, r2)| {
                    groupe(z2) == Some(gr)
                        && r2.y < r.y
                        && !(57..=71).contains(&z2)
                        && !(89..=103).contains(&z2)
                });
                if haut && !(57..=71).contains(&z) && !(89..=103).contains(&z) {
                    o.push_str(&texte(
                        r.x + r.w / 2.0,
                        r.y - fz * 0.45,
                        fz,
                        "#A8A29C",
                        "middle",
                        false,
                        &gr.to_string(),
                    ));
                }
            }
            if groupe(z) == Some(1) && r.x > m * 0.5 + fz {
                o.push_str(&texte(
                    r.x - fz * 0.5,
                    r.y + r.h * 0.6,
                    fz,
                    "#A8A29C",
                    "end",
                    false,
                    &periode(z).to_string(),
                ));
            }
        }
    }
    dessiner_grille(o, &g.grille, p, true);
    // Clé de lecture : la case choisie en grand.
    if let Some(k) = g.cle {
        let e = el(p.z);
        let (fond, encre) = famille(p.z).couleurs();
        o.push_str(&format!(
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="8" fill="{fond}" stroke="{encre}" stroke-width="1.4"/>"#,
            k.x, k.y, k.w, k.h
        ));
        let fz = k.w * 0.15;
        let cx = k.x + k.w / 2.0;
        let yz = k.y + fz * 1.3;
        let ys = k.y + k.h * 0.55;
        let yn = k.y + k.h * 0.74;
        let ym = k.y + k.h * 0.9;
        o.push_str(&texte(
            k.x + k.w * 0.1,
            yz,
            fz,
            encre,
            "start",
            true,
            &p.z.to_string(),
        ));
        o.push_str(&texte_police(
            cx,
            ys,
            k.w * 0.36,
            ENCRE,
            "middle",
            true,
            e.symbole,
            TITRES,
        ));
        let fnom = (k.w * 0.12).min(k.w * 0.9 / (e.nom.chars().count() as f32 * 0.58));
        o.push_str(&texte(cx, yn, fnom, ENCRE2, "middle", false, e.nom));
        o.push_str(&texte(
            cx,
            ym,
            k.w * 0.11,
            ENCRE2,
            "middle",
            false,
            &masse_texte(p.z),
        ));
        let lx = k.x + k.w + c * 0.5;
        let fl = (c * 0.26).clamp(8.0, 12.5);
        let etiquettes = [
            (yz - fz * 0.35, "numéro atomique Z"),
            (ys - k.w * 0.12, "symbole"),
            (yn - fnom * 0.35, "nom"),
            (ym - k.w * 0.04, "masse molaire (g/mol)"),
        ];
        for (y, t) in etiquettes {
            o.push_str(&format!(r#"<line x1="{:.2}" y1="{y:.2}" x2="{:.2}" y2="{y:.2}" stroke="{TRAIT}" stroke-width="1"/>"#, k.x + k.w + 3.0, lx - 3.0));
            o.push_str(&texte(lx, y + fl * 0.35, fl, ENCRE2, "start", false, t));
        }
    }
    // Légende.
    let f = g.fs_leg;
    for &(fam, r) in &g.legende {
        let (fond, encre) = fam.couleurs();
        let actif = p.famille == Some(fam);
        let (bord, ep) = if actif { (ORANGE, 1.6) } else { (TRAIT, 1.0) };
        let op = if p.famille.is_some() && !actif {
            0.55
        } else {
            1.0
        };
        o.push_str(&format!(
            r#"<g opacity="{op}"><rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{}" stroke="{bord}" stroke-width="{ep}"/><rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="2" fill="{fond}" stroke="{encre}" stroke-opacity="0.5"/>"#,
            r.x,
            r.y,
            r.w,
            r.h,
            r.h / 2.0,
            if actif { "#FFF4EC" } else { "#FFFFFF" },
            r.x + f * 0.7,
            r.y + r.h / 2.0 - f * 0.45,
            f * 0.9,
            f * 0.9
        ));
        o.push_str(&texte(
            r.x + f * 2.0,
            r.y + r.h / 2.0 + f * 0.36,
            f,
            ENCRE,
            "start",
            actif,
            fam.nom(),
        ));
        o.push_str("</g>");
    }
}

fn dessiner_lewis(o: &mut String, z: u8, r: R, fs: f32) {
    o.push_str(&format!(
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="10" fill="#FAF8F5" stroke="{TRAIT}"/>"##,
        r.x, r.y, r.w, r.h
    ));
    o.push_str(&texte(
        r.x + r.w / 2.0,
        r.y + fs * 1.5,
        fs * 0.9,
        ENCRE2,
        "middle",
        true,
        "Schéma de Lewis",
    ));
    let cx = r.x + r.w / 2.0;
    let cy = r.y + r.h * 0.58;
    if !matches!(bloc(z), Bloc::S | Bloc::P) {
        o.push_str(&texte(
            cx,
            cy - fs * 0.4,
            fs * 0.82,
            ENCRE2,
            "middle",
            false,
            "réservé aux",
        ));
        o.push_str(&texte(
            cx,
            cy + fs * 0.7,
            fs * 0.82,
            ENCRE2,
            "middle",
            false,
            "blocs s et p",
        ));
        return;
    }
    let e = el(z);
    let (nv, _) = valence(z);
    let f = (r.h * 0.3).min(r.w * 0.3 / (e.symbole.len() as f32 * 0.5).max(0.6));
    let (_, encre) = famille(z).couleurs();
    o.push_str(&texte_police(
        cx,
        cy + f * 0.36,
        f,
        encre,
        "middle",
        true,
        e.symbole,
        TITRES,
    ));
    let dx = e.symbole.len() as f32 * 0.31 * f + 0.3 * f;
    let dy = 0.36 * f + 0.3 * f;
    // Côtés : haut, droite, bas, gauche.
    let cotes = [
        (cx, cy - dy, true),
        (cx + dx, cy, false),
        (cx, cy + dy, true),
        (cx - dx, cy, false),
    ];
    let mut paires = [false; 4];
    let mut occupe = [false; 4];
    if z == 2 {
        occupe[0] = true;
        paires[0] = true;
    } else {
        for i in 0..4 {
            occupe[i] = nv as usize > i;
            paires[i] = nv as usize > 4 + i;
        }
    }
    for i in 0..4 {
        if !occupe[i] {
            continue;
        }
        let (x, y, horizontal) = cotes[i];
        if paires[i] {
            let l = f * 0.26;
            let (x1, y1, x2, y2) = if horizontal {
                (x - l, y, x + l, y)
            } else {
                (x, y - l, x, y + l)
            };
            o.push_str(&format!(
                r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="{ENCRE}" stroke-width="{:.2}" stroke-linecap="round"/>"#,
                (f * 0.07).max(1.2)
            ));
        } else {
            o.push_str(&format!(
                r#"<circle cx="{x:.2}" cy="{y:.2}" r="{:.2}" fill="{ENCRE}"/>"#,
                (f * 0.06).max(1.4)
            ));
        }
    }
    let celib = (0..4).filter(|&i| occupe[i] && !paires[i]).count();
    let dbl = (0..4).filter(|&i| paires[i]).count();
    let resume = format!(
        "{dbl} doublet{} · {celib} célibataire{}",
        if dbl > 1 { "s" } else { "" },
        if celib > 1 { "s" } else { "" }
    );
    o.push_str(&texte(
        cx,
        r.y + r.h - fs * 0.6,
        fs * 0.75,
        ENCRE2,
        "middle",
        false,
        &resume,
    ));
}

fn bouton(o: &mut String, r: R, t: &str, fs: f32, actif: bool) {
    let op = if actif { 1.0 } else { 0.35 };
    o.push_str(&format!(
        r##"<g opacity="{op}"><rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="#FFFFFF" stroke="{TRAIT}" stroke-width="1.2"/>"##,
        r.x,
        r.y,
        r.w,
        r.h,
        r.h / 2.0
    ));
    o.push_str(&texte(
        r.x + r.w / 2.0,
        r.y + r.h / 2.0 + fs * 0.33,
        fs * 0.85,
        ENCRE,
        "middle",
        true,
        t,
    ));
    o.push_str("</g>");
}

fn svg_fiche(o: &mut String, p: &Props, w: f32) {
    let g = geo_fiche(p, w);
    let z = p.z.clamp(1, 118);
    let e = el(z);
    let (fond, encre) = famille(z).couleurs();
    let k = g.case;
    o.push_str(&format!(
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="12" fill="{fond}" stroke="{encre}" stroke-width="1.8"/>"#,
        k.x, k.y, k.w, k.h
    ));
    let fz = k.w * 0.13;
    o.push_str(&texte(
        k.x + k.w * 0.09,
        k.y + fz * 1.35,
        fz,
        encre,
        "start",
        true,
        &z.to_string(),
    ));
    o.push_str(&texte(
        k.x + k.w * 0.91,
        k.y + fz * 1.35,
        fz * 0.8,
        encre,
        "end",
        false,
        &masse_texte(z),
    ));
    o.push_str(&texte_police(
        k.x + k.w / 2.0,
        k.y + k.h * 0.6,
        k.w * 0.4,
        ENCRE,
        "middle",
        true,
        e.symbole,
        TITRES,
    ));
    let fnom = (k.w * 0.13).min(k.w * 0.88 / (e.nom.chars().count() as f32 * 0.6));
    o.push_str(&texte(
        k.x + k.w / 2.0,
        k.y + k.h * 0.8,
        fnom,
        ENCRE,
        "middle",
        false,
        e.nom,
    ));
    o.push_str(&texte(
        k.x + k.w / 2.0,
        k.y + k.h * 0.92,
        k.w * 0.075,
        encre,
        "middle",
        false,
        famille(z).nom(),
    ));
    bouton(o, g.prec, "‹ précédent", g.fs, z > 1);
    bouton(o, g.suiv, "suivant ›", g.fs, z < 118);
    // Infos.
    let (ix, iy, iw) = g.infos;
    let fs = g.fs;
    let lh = fs * 1.85;
    let mut y = iy;
    for (l, v, b) in lignes_fiche(z, fs) {
        let deux = largeur_texte(&format!("{l} : {b}"), fs, false) > iw;
        if deux {
            o.push_str(&texte(ix, y, fs * 0.9, ENCRE2, "start", false, l));
            y += lh * 0.85;
            o.push_str(&format!(r#"<text x="{:.2}" y="{y:.2}" font-family="{POLICE}" font-size="{fs:.2}" fill="{ENCRE}" font-weight="600">{v}</text>"#, ix + fs * 0.4));
            y += lh * 1.15;
        } else {
            o.push_str(&format!(
                r#"<text x="{ix:.2}" y="{y:.2}" font-family="{POLICE}" font-size="{fs:.2}" fill="{ENCRE2}">{} : <tspan fill="{ENCRE}" font-weight="600">{v}</tspan></text>"#,
                esc(l)
            ));
            y += lh;
        }
    }
    dessiner_lewis(o, z, g.lewis, fs);
    if let Some(gr) = &g.grille {
        dessiner_grille(o, gr, p, false);
        o.push_str(&texte(
            w / 2.0,
            g.aide_y,
            fs * 0.8,
            ENCRE2,
            "middle",
            false,
            "Cliquer sur une case pour changer d'élément",
        ));
    }
}

fn svg_masse(o: &mut String, p: &Props, w: f32) {
    let comp = composition(&p.formule);
    let g = geo_masse(p, w, &comp);
    let m = marge(w);
    let fs = g.fs;
    let fb = (w / 22.0).clamp(13.0, 28.0);
    let f = sans_etat(&p.formule).0.trim().to_string();
    o.push_str(&format!(
        r#"<text x="{m:.2}" y="{:.2}" font-family="{TITRES}" font-size="{fb:.2}" fill="{ENCRE}" font-weight="bold">M(<tspan fill="{ORANGE}">{}</tspan>)</text>"#,
        g.titre_y,
        formule_svg(&f, fb)
    ));
    let v = match comp {
        Ok(v) => v,
        Err(e) => {
            o.push_str(&texte(
                m,
                g.calcul_y,
                fs,
                ROUGE,
                "start",
                true,
                &format!("Formule non reconnue : {e}"),
            ));
            o.push_str(&texte(
                m,
                g.calcul_y + fs * 1.6,
                fs * 0.85,
                ENCRE2,
                "start",
                false,
                "Exemples : H2O, C6H12O6, Ca(OH)2, CuSO4·5H2O",
            ));
            return;
        }
    };
    let total: f64 = v.iter().map(|&(z, n)| el(z).masse * n).sum();
    // En-tête du tableau.
    let rh = fs * 2.0;
    let y0 = g.lignes.first().map(|r| r.y).unwrap_or(0.0) - rh;
    let lw = w - 2.0 * m;
    o.push_str(&format!(
        r##"<rect x="{m:.2}" y="{y0:.2}" width="{lw:.2}" height="{rh:.2}" rx="6" fill="#F4F1EC"/>"##
    ));
    let entetes = ["Élément", "Atomes", "M (g/mol)", "Contribution", "%"];
    for (i, t) in entetes.iter().enumerate() {
        o.push_str(&texte(
            g.cols[i] + fs * 0.6,
            y0 + rh * 0.66,
            fs * 0.85,
            ENCRE2,
            "start",
            true,
            t,
        ));
    }
    for (i, (&(z, n), r)) in v.iter().zip(&g.lignes).enumerate() {
        let e = el(z);
        let (fond, encre) = famille(z).couleurs();
        let ty = r.y + rh * 0.66;
        if i % 2 == 1 {
            o.push_str(&format!(
                r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="#FBFAF8"/>"##,
                r.x, r.y, r.w, r.h
            ));
        }
        o.push_str(&format!(
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="3" fill="{fond}" stroke="{encre}" stroke-opacity="0.5"/>"#,
            g.cols[0] + fs * 0.5,
            r.y + rh * 0.18,
            fs * 2.1,
            rh * 0.64
        ));
        o.push_str(&texte_police(
            g.cols[0] + fs * 1.55,
            ty,
            fs,
            ENCRE,
            "middle",
            true,
            e.symbole,
            TITRES,
        ));
        if w >= 330.0 {
            o.push_str(&texte(
                g.cols[0] + fs * 3.0,
                ty,
                fs * 0.85,
                ENCRE2,
                "start",
                false,
                e.nom,
            ));
        }
        o.push_str(&texte(
            g.cols[1] + fs * 0.6,
            ty,
            fs,
            ENCRE,
            "start",
            false,
            &nombre(n, 3),
        ));
        o.push_str(&texte(
            g.cols[2] + fs * 0.6,
            ty,
            fs,
            ENCRE,
            "start",
            false,
            &masse_texte(z),
        ));
        o.push_str(&texte(
            g.cols[3] + fs * 0.6,
            ty,
            fs,
            ENCRE,
            "start",
            true,
            &nombre(e.masse * n, 3),
        ));
        let pc = if total > 0.0 {
            e.masse * n / total * 100.0
        } else {
            0.0
        };
        o.push_str(&texte(
            g.cols[4] + fs * 0.6,
            ty,
            fs * 0.9,
            ENCRE2,
            "start",
            false,
            &nombre(pc, 1),
        ));
    }
    for (i, l) in g.calcul.iter().enumerate() {
        o.push_str(&texte(
            m,
            g.calcul_y + i as f32 * fs * 1.6,
            fs,
            ENCRE,
            "start",
            false,
            l,
        ));
    }
    o.push_str(&format!(
        r#"<text x="{m:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{ORANGE}" font-weight="bold">M({}) ≈ {} g/mol</text>"#,
        g.resultat_y,
        fs * 1.25,
        formule_svg(&f, fs * 1.25),
        nombre(total, 2)
    ));
    for &(i, r) in &g.barre {
        let (z, n) = v[i];
        let (fond, encre) = famille(z).couleurs();
        o.push_str(&format!(
            r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="{fond}" stroke="#FFFFFF" stroke-width="1.5"/>"##,
            r.x, r.y, r.w, r.h
        ));
        let pc = if total > 0.0 {
            el(z).masse * n / total * 100.0
        } else {
            0.0
        };
        let t = format!("{} {} %", el(z).symbole, nombre(pc, 1));
        if largeur_texte(&t, fs * 0.8, true) < r.w - 4.0 {
            o.push_str(&texte(
                r.x + r.w / 2.0,
                r.y + r.h * 0.66,
                fs * 0.8,
                encre,
                "middle",
                true,
                &t,
            ));
        }
    }
    if let Some(&(_, r)) = g.barre.first() {
        o.push_str(&texte(
            m,
            r.y + r.h + fs * 1.2,
            fs * 0.8,
            ENCRE2,
            "start",
            false,
            "Part de chaque élément dans la masse molaire",
        ));
    }
}

// ─────────────────────────────── Manipulation directe ───────────────────────────────

fn cible(p: &Props, x: f32, y: f32, w: f32) -> Option<Cible> {
    match p.vue {
        Vue::Tableau => {
            let g = geo_tableau(p, w);
            if let Some(&(z, _)) = g.grille.cases.iter().find(|c| c.1.contient(x, y)) {
                return Some(Cible::Element(z));
            }
            g.legende
                .iter()
                .find(|l| l.1.contient(x, y))
                .map(|l| Cible::Famille(l.0))
        }
        Vue::Fiche => {
            let g = geo_fiche(p, w);
            if g.prec.contient(x, y) && p.z > 1 {
                return Some(Cible::Precedent);
            }
            if g.suiv.contient(x, y) && p.z < 118 {
                return Some(Cible::Suivant);
            }
            g.grille.as_ref().and_then(|gr| {
                gr.cases
                    .iter()
                    .find(|c| c.1.contient(x, y))
                    .map(|c| Cible::Element(c.0))
            })
        }
        Vue::MasseMolaire => {
            let comp = composition(&p.formule);
            let g = geo_masse(p, w, &comp);
            if let Some(i) = g.lignes.iter().position(|r| r.contient(x, y)) {
                return Some(Cible::Ligne(i));
            }
            g.barre
                .iter()
                .find(|b| b.1.contient(x, y))
                .map(|b| Cible::Ligne(b.0))
        }
    }
}

impl super::Vivant for Props {
    fn cliquer(&mut self, x: f32, y: f32, w: f32, _h: f32) -> bool {
        match cible(self, x, y, sain(w, 400.0)) {
            Some(Cible::Element(z)) => {
                if self.z == z {
                    return false;
                }
                self.z = z;
                true
            }
            Some(Cible::Famille(f)) => {
                self.famille = if self.famille == Some(f) {
                    None
                } else {
                    Some(f)
                };
                self.bloc = None;
                true
            }
            Some(Cible::Precedent) => {
                self.z = self.z.saturating_sub(1).max(1);
                true
            }
            Some(Cible::Suivant) => {
                self.z = (self.z + 1).min(118);
                true
            }
            _ => false,
        }
    }

    fn survol(&self, x: f32, y: f32, w: f32, _h: f32) -> Option<String> {
        match cible(self, x, y, sain(w, 400.0))? {
            Cible::Element(z) => {
                let e = el(z);
                Some(format!(
                    "{} — {} · Z = {z} · M = {} g/mol",
                    e.symbole,
                    e.nom,
                    masse_texte(z)
                ))
            }
            Cible::Famille(f) => Some(if self.famille == Some(f) {
                format!("{} : cliquer pour tout montrer", f.nom())
            } else {
                format!("Mettre en évidence : {}", f.nom().to_lowercase())
            }),
            Cible::Precedent => Some(format!(
                "Élément précédent : {}",
                el(self.z.saturating_sub(1).max(1)).nom
            )),
            Cible::Suivant => Some(format!(
                "Élément suivant : {}",
                el((self.z + 1).min(118)).nom
            )),
            Cible::Ligne(i) => {
                let v = composition(&self.formule).ok()?;
                let total: f64 = v.iter().map(|&(z, n)| el(z).masse * n).sum();
                let &(z, n) = v.get(i)?;
                let c = el(z).masse * n;
                Some(format!(
                    "{} : {} × {} = {} g/mol ({} %)",
                    el(z).nom,
                    nombre(n, 3),
                    masse_texte(z),
                    nombre(c, 3),
                    nombre(if total > 0.0 { c / total * 100.0 } else { 0.0 }, 1)
                ))
            }
        }
    }
}

// ─────────────────────────────── Panneau ───────────────────────────────

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    use crate::ui::widgets::{chip, section, toggle};
    let mut ch = false;
    section(ui, "Vue");
    ui.horizontal_wrapped(|ui| {
        for (v, t) in [
            (Vue::Tableau, "Tableau"),
            (Vue::Fiche, "Fiche d'un élément"),
            (Vue::MasseMolaire, "Masse molaire"),
        ] {
            if chip(ui, t, p.vue == v).clicked() && p.vue != v {
                p.vue = v;
                ch = true;
            }
        }
    });
    if p.vue != Vue::MasseMolaire {
        section(ui, "Élément");
        ui.horizontal(|ui| {
            ui.label("Z");
            ch |= ui
                .add(egui::DragValue::new(&mut p.z).range(1..=118))
                .changed();
            let e = el(p.z);
            ui.label(format!("{} — {}", e.symbole, e.nom));
        });
        let mut sym = el(p.z).symbole.to_string();
        ui.horizontal(|ui| {
            ui.label("Symbole");
            if ui
                .add(egui::TextEdit::singleline(&mut sym).desired_width(60.0))
                .changed()
            {
                if let Some(z) = par_symbole(sym.trim()) {
                    p.z = z;
                    ch = true;
                }
            }
        });
    }
    match p.vue {
        Vue::Tableau => {
            section(ui, "Affichage");
            ch |= toggle(ui, &mut p.seconde, "18 premiers éléments (seconde)").changed();
            ch |= toggle(ui, &mut p.noms, "Noms").changed();
            ch |= toggle(ui, &mut p.masses, "Masses molaires").changed();
            ch |= toggle(ui, &mut p.legende, "Légende des familles").changed();
            section(ui, "Mettre en évidence");
            ui.horizontal_wrapped(|ui| {
                if chip(ui, "Rien", p.famille.is_none() && p.bloc.is_none()).clicked() {
                    p.famille = None;
                    p.bloc = None;
                    ch = true;
                }
                for f in familles_presentes(p.seconde) {
                    if chip(ui, f.nom(), p.famille == Some(f)).clicked() {
                        p.famille = if p.famille == Some(f) { None } else { Some(f) };
                        p.bloc = None;
                        ch = true;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                for b in Bloc::TOUS {
                    if chip(ui, &format!("Bloc {}", b.lettre()), p.bloc == Some(b)).clicked() {
                        p.bloc = if p.bloc == Some(b) { None } else { Some(b) };
                        p.famille = None;
                        ch = true;
                    }
                }
            });
        }
        Vue::Fiche => {
            section(ui, "Affichage");
            ch |= toggle(ui, &mut p.navigation, "Petit tableau pour choisir").changed();
        }
        Vue::MasseMolaire => {
            section(ui, "Formule brute");
            ch |= ui
                .add(
                    egui::TextEdit::singleline(&mut p.formule)
                        .desired_width(240.0)
                        .hint_text("C6H12O6"),
                )
                .changed();
            ui.horizontal_wrapped(|ui| {
                for f in ["H2O", "CO2", "C6H12O6", "Ca(OH)2", "CuSO4·5H2O", "NaCl"] {
                    if chip(ui, f, p.formule == f).clicked() {
                        p.formule = f.into();
                        ch = true;
                    }
                }
            });
            match masse_molaire(&p.formule) {
                Ok(m) => ui.label(format!("M = {} g/mol", nombre(m, 2))),
                Err(e) => ui.colored_label(egui::Color32::from_rgb(0xD9, 0x3A, 0x3F), e),
            };
        }
    }
    ch
}

pub fn exemples() -> Vec<Exemple<Props>> {
    vec![
        exemple(
            "Tableau complet",
            "Les 118 éléments colorés par famille",
            Props::default(),
        ),
        exemple(
            "Les 18 premiers éléments",
            "Le tableau de seconde, avec noms et masses",
            Props {
                seconde: true,
                z: 11,
                ..Props::default()
            },
        ),
        exemple(
            "Les halogènes",
            "Une famille mise en évidence",
            Props {
                famille: Some(Famille::Halogenes),
                z: 17,
                ..Props::default()
            },
        ),
        exemple(
            "Fiche du chlore",
            "Configuration, ion Cl⁻ et schéma de Lewis",
            Props {
                vue: Vue::Fiche,
                z: 17,
                ..Props::default()
            },
        ),
        exemple(
            "Fiche du fer",
            "Un métal de transition",
            Props {
                vue: Vue::Fiche,
                z: 26,
                ..Props::default()
            },
        ),
        exemple(
            "Masse molaire du glucose",
            "M(C6H12O6) avec le détail du calcul",
            Props {
                vue: Vue::MasseMolaire,
                ..Props::default()
            },
        ),
        exemple(
            "Sulfate de cuivre hydraté",
            "M(CuSO4·5H2O), un hydrate",
            Props {
                vue: Vue::MasseMolaire,
                formule: "CuSO4·5H2O".into(),
                ..Props::default()
            },
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::Vivant;
    use super::*;

    #[test]
    fn cent_dix_huit_elements() {
        assert_eq!(DONNEES.len(), 118);
        for z in 1..=118u8 {
            let e = element(z).unwrap();
            assert_eq!(e.z, z);
            assert_eq!(par_symbole(e.symbole), Some(z));
            assert!(e.masse > 0.0);
            if z > 1 {
                assert!(
                    e.masse > el(z - 1).masse - 2.0,
                    "masses croissantes à peu près ({z})"
                );
            }
            // Le nombre d'électrons de la configuration vaut Z.
            assert_eq!(
                configuration(z).iter().map(|c| c.2 as u32).sum::<u32>(),
                z as u32
            );
        }
        assert!(element(0).is_none() && element(119).is_none());
        assert_eq!(el(7).nom, "Azote");
        assert_eq!(el(16).nom, "Soufre");
    }

    #[test]
    fn positions_et_familles() {
        assert_eq!((periode(26), groupe(26)), (4, Some(8)));
        assert_eq!((periode(86), groupe(86)), (6, Some(18)));
        assert_eq!(groupe(72), Some(4));
        assert_eq!(groupe(60), None);
        assert_eq!(groupe(13), Some(13));
        assert_eq!(famille(11), Famille::Alcalins);
        assert_eq!(famille(17), Famille::Halogenes);
        assert_eq!(famille(10), Famille::GazNobles);
        assert_eq!(famille(26), Famille::Transition);
        assert_eq!(famille(92), Famille::Actinides);
        assert_eq!(bloc(2), Bloc::S);
        assert_eq!(bloc(35), Bloc::P);
        // Les cases restent dans la largeur donnée.
        for seconde in [false, true] {
            let g = grille(seconde, 10.0, 0.0, 300.0, f32::MAX);
            assert!(
                g.cases
                    .iter()
                    .all(|c| c.1.x >= 10.0 && c.1.x + c.1.w <= 310.01),
                "seconde = {seconde}"
            );
        }
        // Toutes les positions du tableau complet sont distinctes.
        let g = grille(false, 0.0, 0.0, 900.0, f32::MAX);
        for (i, a) in g.cases.iter().enumerate() {
            for b in &g.cases[i + 1..] {
                assert!(a.1 != b.1, "{} et {} au même endroit", a.0, b.0);
            }
        }
    }

    #[test]
    fn configurations() {
        assert_eq!(configuration_svg(11, 10.0).1, "1s2 2s2 2p6 3s1");
        assert_eq!(configuration_svg(26, 10.0).1, "1s2 2s2 2p6 3s2 3p6 4s2 3d6");
        assert_eq!(configuration_svg(24, 10.0).1, "1s2 2s2 2p6 3s2 3p6 4s1 3d5");
        assert_eq!(
            configuration_svg(29, 10.0).1,
            "1s2 2s2 2p6 3s2 3p6 4s1 3d10"
        );
        assert_eq!(configuration_svg(53, 10.0).1, "[Kr] 5s2 4d10 5p5");
        assert_eq!(valence(8), (6, 2));
        assert_eq!(valence(17), (7, 3));
        assert_eq!(valence(2), (2, 1));
        assert_eq!(ions_usuels(11), vec![1]);
        assert_eq!(ions_usuels(17), vec![-1]);
        assert_eq!(ions_usuels(8), vec![-2]);
        assert_eq!(ions_usuels(12), vec![2]);
        assert!(ions_usuels(18).is_empty());
    }

    #[test]
    fn masses_molaires() {
        let m = |f: &str| masse_molaire(f).unwrap();
        assert!((m("H2O") - 18.015).abs() < 0.01);
        assert!((m("C6H12O6") - 180.16).abs() < 0.05);
        assert!((m("Ca(OH)2") - 74.09).abs() < 0.05);
        assert!((m("CuSO4·5H2O") - 249.68).abs() < 0.1);
        assert!((m("CuSO4.5H2O") - 249.68).abs() < 0.1);
        assert!((m("Cu^2+") - 63.546).abs() < 1e-9);
        assert!((m("H2O(l)") - 18.015).abs() < 0.01);
        assert!((m("Al2(SO4)3") - 342.15).abs() < 0.1);
        assert!(masse_molaire("Xy2").is_err());
        assert!(masse_molaire("h2o").is_err());
        assert!(masse_molaire("Ca(OH").is_err());
        assert!(masse_molaire("").is_err());
        let c = composition("CH3COOH").unwrap();
        assert_eq!(c, vec![(6, 2.0), (1, 4.0), (8, 2.0)]);
    }

    #[test]
    fn formules_en_svg() {
        let s = formule_svg("Ca(OH)2", 10.0);
        assert!(s.contains("baseline-shift=\"sub\""));
        let s = formule_svg("Cu^2+", 10.0);
        assert!(s.contains("super") && s.contains("2+"));
        let s = formule_svg("2H2O", 10.0);
        assert!(s.starts_with('2'));
        assert!(formule_svg("Na+", 10.0).contains("super"));
        assert_eq!(sans_charge("SO4^{2-}"), ("SO4", -2));
    }

    #[test]
    fn dessins_valides() {
        let mut tous: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        tous.push(Props::default());
        tous.push(Props {
            vue: Vue::MasseMolaire,
            formule: "Zz((".into(),
            ..Props::default()
        });
        tous.push(Props {
            vue: Vue::MasseMolaire,
            formule: String::new(),
            ..Props::default()
        });
        tous.push(Props {
            bloc: Some(Bloc::D),
            ..Props::default()
        });
        tous.push(Props {
            z: 0,
            ..Props::default()
        });
        tous.push(Props {
            z: 255,
            vue: Vue::Fiche,
            ..Props::default()
        });
        for z in [1, 2, 6, 7, 10, 57, 103, 118] {
            tous.push(Props {
                vue: Vue::Fiche,
                z,
                navigation: false,
                ..Props::default()
            });
        }
        for p in tous {
            for w in [180.0, 320.0, 520.0, 900.0] {
                let h = hauteur(&p, w);
                assert!(h.is_finite() && h > 0.0);
                verifier_svg(&svg(&p, w, h), w, h);
            }
        }
    }

    #[test]
    fn clic_et_survol() {
        let w = 900.0;
        let mut p = Props::default();
        let h = hauteur(&p, w);
        let g = geo_tableau(&p, w);
        let (_, r) = *g.grille.cases.iter().find(|c| c.0 == 26).unwrap();
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        assert!(p.survol(x, y, w, h).unwrap().contains("Fer"));
        assert!(p.cliquer(x, y, w, h));
        assert_eq!(p.z, 26);
        // Clic sur une famille de la légende.
        let (f, r) = g.legende[6];
        assert!(p.cliquer(r.x + 4.0, r.y + 4.0, w, h));
        assert_eq!(p.famille, Some(f));
        assert!(p.cliquer(r.x + 4.0, r.y + 4.0, w, h));
        assert_eq!(p.famille, None);
        // Fiche : suivant.
        let mut p = Props {
            vue: Vue::Fiche,
            z: 8,
            ..Props::default()
        };
        let g = geo_fiche(&p, w);
        assert!(p.cliquer(g.suiv.x + 3.0, g.suiv.y + 3.0, w, g.h));
        assert_eq!(p.z, 9);
        let gr = g.grille.unwrap();
        let (_, r) = *gr.cases.iter().find(|c| c.0 == 11).unwrap();
        assert!(p.cliquer(r.x + 2.0, r.y + 2.0, w, g.h));
        assert_eq!(p.z, 11);
        // Masse molaire : survol d'une ligne.
        let p = Props {
            vue: Vue::MasseMolaire,
            formule: "H2O".into(),
            ..Props::default()
        };
        let comp = composition(&p.formule);
        let g = geo_masse(&p, w, &comp);
        let r = g.lignes[0];
        assert!(p
            .survol(r.x + 5.0, r.y + 5.0, w, g.h)
            .unwrap()
            .contains("Hydrogène"));
        assert!(p.poignees(w, g.h).is_empty());
    }

    #[test]
    fn serde_tolerant() {
        let p: Props = serde_json::from_str(r#"{"vue":"fiche","z":17}"#).unwrap();
        assert_eq!(p.vue, Vue::Fiche);
        assert!(p.noms);
        let s = serde_json::to_string(&Props {
            famille: Some(Famille::GazNobles),
            ..Props::default()
        })
        .unwrap();
        assert_eq!(
            serde_json::from_str::<Props>(&s).unwrap().famille,
            Some(Famille::GazNobles)
        );
    }
}
