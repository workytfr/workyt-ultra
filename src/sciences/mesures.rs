//! Mesures et unités : une « calculatrice de fiche » qui produit un encadré propre.
//!
//! - conversions (longueurs, masses, volumes, durées, vitesses, énergies, pressions,
//!   concentrations, températures) avec le calcul détaillé et le tableau de conversion du collège ;
//! - notation scientifique, chiffres significatifs, ordre de grandeur, arrondis ;
//! - incertitudes de type A (lycée) : moyenne, écart-type, u = s/√n, écart normalisé, histogramme ;
//! - tableau des préfixes du SI.
//!
//! Vivant : on glisse la virgule ou la valeur dans le tableau de conversion, on clique une unité
//! pour convertir vers elle, on clique une mesure pour l'exclure (valeur aberrante).

use super::*;
use crate::ui::widgets::{chip, section, toggle};

const FOND: &str = "#FBF9F6";
const PALE: &str = "#FFF1E8";
const NBSP: char = '\u{a0}';

// ─────────────────────────────── Paramètres ───────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    #[default]
    Conversion,
    Scientifique,
    Incertitudes,
    Prefixes,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Grandeur {
    Longueur,
    Masse,
    Volume,
    Duree,
    #[default]
    Vitesse,
    Energie,
    Pression,
    Concentration,
    Temperature,
}

impl Grandeur {
    pub const TOUTES: [Grandeur; 9] = [
        Grandeur::Longueur,
        Grandeur::Masse,
        Grandeur::Volume,
        Grandeur::Duree,
        Grandeur::Vitesse,
        Grandeur::Energie,
        Grandeur::Pression,
        Grandeur::Concentration,
        Grandeur::Temperature,
    ];
    pub fn libelle(self) -> &'static str {
        match self {
            Grandeur::Longueur => "Longueur",
            Grandeur::Masse => "Masse",
            Grandeur::Volume => "Volume",
            Grandeur::Duree => "Durée",
            Grandeur::Vitesse => "Vitesse",
            Grandeur::Energie => "Énergie",
            Grandeur::Pression => "Pression",
            Grandeur::Concentration => "Concentration",
            Grandeur::Temperature => "Température",
        }
    }
    /// Unités proposées par défaut (de, vers).
    fn defaut(self) -> (&'static str, &'static str) {
        match self {
            Grandeur::Longueur => ("km", "m"),
            Grandeur::Masse => ("kg", "g"),
            Grandeur::Volume => ("L", "cm³"),
            Grandeur::Duree => ("h", "s"),
            Grandeur::Vitesse => ("km/h", "m/s"),
            Grandeur::Energie => ("kWh", "J"),
            Grandeur::Pression => ("bar", "Pa"),
            Grandeur::Concentration => ("mol/L", "g/L"),
            Grandeur::Temperature => ("°C", "K"),
        }
    }
}

/// Une unité : symbole, nom, facteur vers l'unité de référence, famille (volumes : 0 = cubes,
/// 1 = litres ; concentrations : 0 = molaire, 1 = massique).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unite {
    pub sym: &'static str,
    pub nom: &'static str,
    pub f: f64,
    pub famille: u8,
}

const fn u(sym: &'static str, nom: &'static str, f: f64, famille: u8) -> Unite {
    Unite {
        sym,
        nom,
        f,
        famille,
    }
}

const LONGUEURS: &[Unite] = &[
    u("km", "kilomètre", 1e3, 0),
    u("hm", "hectomètre", 1e2, 0),
    u("dam", "décamètre", 1e1, 0),
    u("m", "mètre", 1.0, 0),
    u("dm", "décimètre", 1e-1, 0),
    u("cm", "centimètre", 1e-2, 0),
    u("mm", "millimètre", 1e-3, 0),
    u("µm", "micromètre", 1e-6, 0),
    u("nm", "nanomètre", 1e-9, 0),
];
const MASSES: &[Unite] = &[
    u("t", "tonne", 1e3, 0),
    u("kg", "kilogramme", 1.0, 0),
    u("hg", "hectogramme", 1e-1, 0),
    u("dag", "décagramme", 1e-2, 0),
    u("g", "gramme", 1e-3, 0),
    u("dg", "décigramme", 1e-4, 0),
    u("cg", "centigramme", 1e-5, 0),
    u("mg", "milligramme", 1e-6, 0),
    u("µg", "microgramme", 1e-9, 0),
];
const VOLUMES: &[Unite] = &[
    u("m³", "mètre cube", 1.0, 0),
    u("dm³", "décimètre cube", 1e-3, 0),
    u("cm³", "centimètre cube", 1e-6, 0),
    u("mm³", "millimètre cube", 1e-9, 0),
    u("hL", "hectolitre", 1e-1, 1),
    u("daL", "décalitre", 1e-2, 1),
    u("L", "litre", 1e-3, 1),
    u("dL", "décilitre", 1e-4, 1),
    u("cL", "centilitre", 1e-5, 1),
    u("mL", "millilitre", 1e-6, 1),
    u("µL", "microlitre", 1e-9, 1),
];
const DUREES: &[Unite] = &[
    u("ms", "milliseconde", 1e-3, 0),
    u("s", "seconde", 1.0, 0),
    u("min", "minute", 60.0, 0),
    u("h", "heure", 3600.0, 0),
    u("j", "jour", 86400.0, 0),
];
const VITESSES: &[Unite] = &[
    u("m/s", "mètre par seconde", 1.0, 0),
    u("km/h", "kilomètre par heure", 1.0 / 3.6, 0),
    u("cm/s", "centimètre par seconde", 1e-2, 0),
    u("km/s", "kilomètre par seconde", 1e3, 0),
];
const ENERGIES: &[Unite] = &[
    u("J", "joule", 1.0, 0),
    u("kJ", "kilojoule", 1e3, 0),
    u("MJ", "mégajoule", 1e6, 0),
    u("Wh", "wattheure", 3600.0, 0),
    u("kWh", "kilowattheure", 3.6e6, 0),
    u("cal", "calorie", 4.184, 0),
    u("kcal", "kilocalorie", 4184.0, 0),
];
const PRESSIONS: &[Unite] = &[
    u("Pa", "pascal", 1.0, 0),
    u("hPa", "hectopascal", 1e2, 0),
    u("kPa", "kilopascal", 1e3, 0),
    u("bar", "bar", 1e5, 0),
    u("mbar", "millibar", 1e2, 0),
    u("atm", "atmosphère", 101325.0, 0),
];
const CONCENTRATIONS: &[Unite] = &[
    u("mol/L", "mole par litre", 1.0, 0),
    u("mmol/L", "millimole par litre", 1e-3, 0),
    u("µmol/L", "micromole par litre", 1e-6, 0),
    u("g/L", "gramme par litre", 1.0, 1),
    u("mg/L", "milligramme par litre", 1e-3, 1),
];
const TEMPERATURES: &[Unite] = &[
    u("°C", "degré Celsius", 1.0, 0),
    u("K", "kelvin", 1.0, 0),
    u("°F", "degré Fahrenheit", 1.0, 0),
];

pub fn unites(g: Grandeur) -> &'static [Unite] {
    match g {
        Grandeur::Longueur => LONGUEURS,
        Grandeur::Masse => MASSES,
        Grandeur::Volume => VOLUMES,
        Grandeur::Duree => DUREES,
        Grandeur::Vitesse => VITESSES,
        Grandeur::Energie => ENERGIES,
        Grandeur::Pression => PRESSIONS,
        Grandeur::Concentration => CONCENTRATIONS,
        Grandeur::Temperature => TEMPERATURES,
    }
}

/// L'unité de symbole `sym` (ou, à défaut, l'unité par défaut de la grandeur).
fn unite(g: Grandeur, sym: &str, de: bool) -> Unite {
    let l = unites(g);
    l.iter().copied().find(|x| x.sym == sym).unwrap_or_else(|| {
        let d = if de { g.defaut().0 } else { g.defaut().1 };
        l.iter().copied().find(|x| x.sym == d).unwrap_or(l[0])
    })
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub mode: Mode,
    pub titre: String,
    // Conversions
    pub grandeur: Grandeur,
    pub valeur: f64,
    pub de: String,
    pub vers: String,
    pub tableau: bool,
    /// Masse molaire (g/mol) pour passer de mol/L à g/L.
    pub masse_molaire: f64,
    // Notation scientifique
    pub saisie: String,
    /// Nombre de chiffres significatifs de l'arrondi mis en avant.
    pub cs: u32,
    // Incertitudes
    pub symbole: String,
    pub unite: String,
    pub mesures: Vec<f64>,
    pub exclues: Vec<u32>,
    pub avec_reference: bool,
    pub reference: f64,
    pub histogramme: bool,
    /// Nombre de classes de l'histogramme (0 = automatique).
    pub classes: u32,
    // Préfixes
    /// Puissance de dix mise en évidence (hors tableau = aucune).
    pub prefixe: i32,
    pub unite_prefixe: String,
    pub etendu: bool,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            mode: Mode::Conversion,
            titre: String::new(),
            grandeur: Grandeur::Vitesse,
            valeur: 72.0,
            de: "km/h".into(),
            vers: "m/s".into(),
            tableau: true,
            masse_molaire: 58.5,
            saisie: "0,00450".into(),
            cs: 2,
            symbole: "g".into(),
            unite: "m/s²".into(),
            mesures: vec![9.78, 9.81, 9.83, 9.79, 9.80, 9.86, 9.77, 9.82, 10.40],
            exclues: vec![8],
            avec_reference: true,
            reference: 9.81,
            histogramme: true,
            classes: 0,
            prefixe: 3,
            unite_prefixe: "m".into(),
            etendu: false,
        }
    }
}

fn f64ok(v: f64, min: f64, max: f64, d: f64) -> f64 {
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        d
    }
}

impl Props {
    fn val(&self) -> f64 {
        f64ok(self.valeur, -1e15, 1e15, 0.0)
    }
    fn mm(&self) -> f64 {
        f64ok(self.masse_molaire, 1e-3, 1e6, 58.5)
    }
    fn u_de(&self) -> Unite {
        unite(self.grandeur, &self.de, true)
    }
    fn u_vers(&self) -> Unite {
        unite(self.grandeur, &self.vers, false)
    }
    /// Mesures retenues (sans les valeurs exclues ni les valeurs non finies).
    fn retenues(&self) -> Vec<f64> {
        self.mesures
            .iter()
            .enumerate()
            .filter(|(i, v)| v.is_finite() && !self.exclues.contains(&(*i as u32)))
            .map(|(_, v)| *v)
            .collect()
    }
}

// ─────────────────────────────── Calculs ───────────────────────────────

/// Convertit `v` de l'unité `de` vers l'unité `vers` (masse molaire `mm` en g/mol pour les
/// concentrations).
pub fn convertir(g: Grandeur, de: &str, vers: &str, v: f64, mm: f64) -> f64 {
    if g == Grandeur::Temperature {
        let c = match de {
            "K" => v - 273.15,
            "°F" => (v - 32.0) / 1.8,
            _ => v,
        };
        return match vers {
            "K" => c + 273.15,
            "°F" => c * 1.8 + 32.0,
            _ => c,
        };
    }
    let (a, b) = (unite(g, de, true), unite(g, vers, false));
    let mut base = v * a.f;
    if g == Grandeur::Concentration && a.famille != b.famille {
        let mm = if mm.is_finite() && mm > 0.0 { mm } else { 1.0 };
        base = if a.famille == 0 { base * mm } else { base / mm };
    }
    base / b.f
}

/// Arrondi à `n` chiffres significatifs (pour masquer le bruit des flottants).
fn arrondi_cs(v: f64, n: i32) -> f64 {
    if !v.is_finite() || v == 0.0 {
        return 0.0;
    }
    let e = v.abs().log10().floor() as i32;
    let k = n - 1 - e;
    if k > 300 || k < -300 {
        return v;
    }
    let q = 10f64.powi(k);
    let r = (v * q).round() / q;
    if r.is_finite() {
        r
    } else {
        v
    }
}

fn moins(e: i32) -> String {
    if e < 0 {
        format!("−{}", -e)
    } else {
        e.to_string()
    }
}

/// Groupe les chiffres de la partie entière par trois (à partir de 5 chiffres).
fn grouper(s: &str) -> String {
    let (signe, reste) = if let Some(r) = s.strip_prefix('-') {
        ("−", r)
    } else {
        ("", s)
    };
    let (ent, dec) = match reste.split_once(',') {
        Some((e, d)) => (e, Some(d)),
        None => (reste, None),
    };
    let ent = if ent.len() >= 5 {
        let ch: Vec<char> = ent.chars().collect();
        let mut o = String::new();
        for (i, c) in ch.iter().enumerate() {
            if i > 0 && (ch.len() - i) % 3 == 0 {
                o.push(NBSP);
            }
            o.push(*c);
        }
        o
    } else {
        ent.to_string()
    };
    match dec {
        Some(d) => format!("{signe}{ent},{d}"),
        None => format!("{signe}{ent}"),
    }
}

/// Un nombre lisible : décimal (10 chiffres significatifs au plus), ou a × 10ⁿ s'il est très
/// grand ou très petit (balisage `^{}` pour l'exposant).
pub fn fmt(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    if v == 0.0 {
        return "0".into();
    }
    let v = arrondi_cs(v, 10);
    let e = v.abs().log10().floor() as i32;
    if (-4..9).contains(&e) {
        let dec = (9 - e).clamp(0, 13) as usize;
        grouper(&nombre(v, dec))
    } else {
        let mut m = v / 10f64.powi(e);
        let mut e = e;
        if arrondi_cs(m.abs(), 7) >= 10.0 {
            m /= 10.0;
            e += 1;
        }
        format!(
            "{} × 10^{{{}}}",
            nombre(arrondi_cs(m, 7), 6).replace('-', "−"),
            moins(e)
        )
    }
}

/// Décimales fixes, sans retirer les zéros (utile pour les chiffres significatifs).
fn fixe(v: f64, dec: usize) -> String {
    let s = format!("{:.*}", dec.min(15), if v.is_finite() { v } else { 0.0 });
    let s = if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_string()
    } else {
        s
    };
    s.replace('.', ",").replace('-', "−")
}

/// Statistiques d'une série de mesures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    pub n: usize,
    pub moyenne: f64,
    /// Écart-type expérimental (division par n − 1).
    pub ecart_type: f64,
    /// Incertitude-type u = s / √n.
    pub u: f64,
}

pub fn stats(v: &[f64]) -> Stats {
    let n = v.len();
    if n == 0 {
        return Stats {
            n,
            moyenne: 0.0,
            ecart_type: 0.0,
            u: 0.0,
        };
    }
    let m = v.iter().sum::<f64>() / n as f64;
    let s = if n >= 2 {
        (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt()
    } else {
        0.0
    };
    Stats {
        n,
        moyenne: m,
        ecart_type: s,
        u: s / (n as f64).sqrt(),
    }
}

/// Résultat « (moyenne ± u) » : u arrondie par excès à 1 chiffre significatif, moyenne arrondie
/// à la même décimale.
pub fn resultat(m: f64, u: f64) -> (String, String) {
    if !(u.is_finite() && u > 0.0) {
        return (fmt(m), "0".into());
    }
    let e = u.log10().floor() as i32;
    let q = 10f64.powi(e);
    let ur = (u / q - 1e-9).ceil() * q;
    let e2 = (ur.log10() + 1e-9).floor() as i32;
    let q2 = 10f64.powi(e2);
    let mr = (m / q2).round() * q2;
    let dec = (-e2).max(0) as usize;
    (fixe(mr, dec), fixe(ur, dec))
}

/// Un nombre décimal écrit, avec ses chiffres significatifs : valeur = c₀,c₁c₂… × 10^exp.
#[derive(Clone, Debug, PartialEq)]
pub struct Dec {
    pub neg: bool,
    pub chiffres: Vec<u8>,
    pub exp: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Signe,
    NonSig,
    Sig,
    Virgule,
}

/// Lit « 0,00450 », « -12,5 », « 6,02e23 » ou « 6,02 × 10^23 ».
fn analyser(s: &str) -> Option<(Dec, Vec<(char, Role)>)> {
    let t: String = s
        .chars()
        .filter(|c| !c.is_whitespace() && *c != NBSP && *c != '\u{202f}')
        .collect::<String>()
        .replace('−', "-");
    if t.is_empty() {
        return None;
    }
    let bas = t.to_lowercase();
    let (mant, expo) = {
        let mut coupe = None;
        for motif in ["×10^", "x10^", "*10^", "·10^", ".10^", "e"] {
            if let Some(i) = bas.find(motif) {
                coupe = Some((i, motif.len()));
                break;
            }
        }
        match coupe {
            Some((i, l)) => (&t[..i], bas[i + l..].parse::<i32>().ok()?),
            None => (t.as_str(), 0),
        }
    };
    if !(-300..=300).contains(&expo) {
        return None;
    }
    let mut roles = Vec::new();
    let mut neg = false;
    let mut chiffres: Vec<u8> = Vec::new();
    let mut avant_virgule = 0i32;
    let mut virgule = false;
    let mut premier: Option<usize> = None;
    for (k, ch) in mant.chars().enumerate() {
        match ch {
            '-' | '+' if k == 0 => {
                neg = ch == '-';
                roles.push((if neg { '−' } else { '+' }, Role::Signe));
            }
            ',' | '.' if !virgule => {
                virgule = true;
                roles.push((',', Role::Virgule));
            }
            '0'..='9' => {
                let d = ch as u8 - b'0';
                if premier.is_none() && d != 0 {
                    premier = Some(chiffres.len());
                }
                roles.push((
                    ch,
                    if premier.is_some() {
                        Role::Sig
                    } else {
                        Role::NonSig
                    },
                ));
                chiffres.push(d);
                if !virgule {
                    avant_virgule += 1;
                }
            }
            _ => return None,
        }
    }
    if chiffres.is_empty() {
        return None;
    }
    match premier {
        None => Some((
            Dec {
                neg: false,
                chiffres: Vec::new(),
                exp: 0,
            },
            roles,
        )),
        Some(i) => Some((
            Dec {
                neg,
                chiffres: chiffres[i..].to_vec(),
                exp: avant_virgule - 1 - i as i32 + expo,
            },
            roles,
        )),
    }
}

impl Dec {
    pub fn cs(&self) -> usize {
        self.chiffres.len()
    }
    fn signe(&self) -> &'static str {
        if self.neg {
            "−"
        } else {
            ""
        }
    }
    /// Mantisse « 4,50 ».
    fn mantisse(&self) -> String {
        if self.chiffres.is_empty() {
            return "0".into();
        }
        let mut s = format!("{}{}", self.signe(), self.chiffres[0]);
        if self.chiffres.len() > 1 {
            s.push(',');
            for d in &self.chiffres[1..] {
                s.push((b'0' + d) as char);
            }
        }
        s
    }
    /// Écriture scientifique « 4,50 × 10^{−3} ».
    pub fn scientifique(&self) -> String {
        if self.chiffres.is_empty() {
            return "0".into();
        }
        format!("{} × 10^{{{}}}", self.mantisse(), moins(self.exp))
    }
    pub fn valeur(&self) -> f64 {
        let mut m = 0.0;
        for (i, d) in self.chiffres.iter().enumerate() {
            m += *d as f64 * 10f64.powi(-(i as i32));
        }
        let v = m * 10f64.powi(self.exp);
        if self.neg {
            -v
        } else {
            v
        }
    }
    /// Ordre de grandeur : 10ⁿ si a < 5, 10ⁿ⁺¹ si a ≥ 5.
    pub fn ordre(&self) -> i32 {
        let a = self.chiffres.first().copied().unwrap_or(0);
        if a >= 5 {
            self.exp + 1
        } else {
            self.exp
        }
    }
    /// Arrondi à `n` chiffres significatifs (au plus proche, 5 vers le haut).
    pub fn arrondi(&self, n: usize) -> Dec {
        let n = n.max(1);
        if self.chiffres.is_empty() {
            return self.clone();
        }
        let mut c: Vec<u8> = self.chiffres.iter().copied().take(n).collect();
        while c.len() < n {
            c.push(0);
        }
        let mut exp = self.exp;
        if self.chiffres.get(n).is_some_and(|&d| d >= 5) {
            let mut i = n;
            loop {
                if i == 0 {
                    c.insert(0, 1);
                    c.truncate(n);
                    exp += 1;
                    break;
                }
                i -= 1;
                if c[i] == 9 {
                    c[i] = 0;
                } else {
                    c[i] += 1;
                    break;
                }
            }
        }
        Dec {
            neg: self.neg,
            chiffres: c,
            exp,
        }
    }
    /// Écriture décimale « 0,0045 » (si l'exposant n'est pas trop grand).
    pub fn decimal(&self) -> Option<String> {
        if self.chiffres.is_empty() {
            return Some("0".into());
        }
        if !(-10..=14).contains(&self.exp) {
            return None;
        }
        let ch: String = self.chiffres.iter().map(|d| (b'0' + d) as char).collect();
        let s = if self.exp >= 0 {
            let e = self.exp as usize + 1;
            if ch.len() <= e {
                format!("{ch}{}", "0".repeat(e - ch.len()))
            } else {
                format!("{},{}", &ch[..e], &ch[e..])
            }
        } else {
            format!("0,{}{ch}", "0".repeat((-self.exp - 1) as usize))
        };
        Some(grouper(&format!("{}{s}", if self.neg { "-" } else { "" })))
    }
}

// ─────────────────────────────── Aides de dessin ───────────────────────────────

fn c(v: f32) -> String {
    format!("{:.2}", fini(v))
}

fn visible(s: &str) -> String {
    let ch: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < ch.len() {
        if (ch[i] == '_' || ch[i] == '^') && ch.get(i + 1) == Some(&'{') {
            i += 2;
            continue;
        }
        if ch[i] == '}' {
            i += 1;
            continue;
        }
        o.push(ch[i]);
        i += 1;
    }
    o
}

fn larg(s: &str, t: f32) -> f32 {
    visible(s).chars().count() as f32 * t * 0.57
}

/// Texte avec indices `_{…}` et exposants `^{…}` (tspan + dy).
fn riche(x: f32, y: f32, t: f32, couleur: &str, ancre: &str, gras: bool, s: &str) -> String {
    let t = sain(t, 12.0);
    let ch: Vec<char> = s.chars().collect();
    let mut corps = String::new();
    let mut tampon = String::new();
    let mut attente = 0.0f32;
    let mut i = 0;
    let vider = |corps: &mut String, tampon: &mut String, attente: &mut f32| {
        if tampon.is_empty() {
            return;
        }
        if attente.abs() > 0.01 {
            corps.push_str(&format!(
                r#"<tspan dy="{}">{}</tspan>"#,
                c(*attente),
                esc(tampon)
            ));
            *attente = 0.0;
        } else {
            corps.push_str(&esc(tampon));
        }
        tampon.clear();
    };
    while i < ch.len() {
        let k = ch[i];
        if (k == '_' || k == '^') && ch.get(i + 1) == Some(&'{') {
            if let Some(fin) = ch[i + 2..].iter().position(|&x| x == '}') {
                vider(&mut corps, &mut tampon, &mut attente);
                let inner: String = ch[i + 2..i + 2 + fin].iter().collect();
                let d = if k == '_' { t * 0.28 } else { -t * 0.42 };
                corps.push_str(&format!(
                    r#"<tspan dy="{}" font-size="{}">{}</tspan>"#,
                    c(attente + d),
                    c(t * 0.68),
                    esc(&inner)
                ));
                attente = -d;
                i += 3 + fin;
                continue;
            }
        }
        tampon.push(k);
        i += 1;
    }
    vider(&mut corps, &mut tampon, &mut attente);
    format!(
        r#"<text x="{}" y="{}" font-family="{POLICE}" font-size="{}" fill="{couleur}" text-anchor="{ancre}"{}>{corps}</text>"#,
        c(x),
        c(y),
        c(t),
        if gras { r#" font-weight="bold""# } else { "" }
    )
}

fn couper(s: &str, w: f32, t: f32) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut cur = String::new();
    for mot in s.split(' ') {
        if mot.is_empty() {
            continue;
        }
        let essai = if cur.is_empty() {
            mot.to_string()
        } else {
            format!("{cur} {mot}")
        };
        if larg(&essai, t) > w && !cur.is_empty() {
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

fn titre_svg(x: f32, y: f32, t: f32, s: &str) -> String {
    format!(
        r#"<text x="{}" y="{}" font-family="{TITRES}" font-size="{}" font-weight="bold" fill="{ENCRE}">{}</text>"#,
        c(x),
        c(y),
        c(t),
        esc(s)
    )
}

struct Base {
    m: f32,
    fs: f32,
    top: f32,
    iw: f32,
}

fn base(p: &Props, w: f32) -> Base {
    let w = sain(w, 400.0);
    let m = (w * 0.035).clamp(8.0, 18.0);
    let fs = (w / 44.0).clamp(9.0, 13.5);
    let top = if p.titre.trim().is_empty() {
        m
    } else {
        m + fs * 2.3
    };
    Base {
        m,
        fs,
        top,
        iw: w - 2.0 * m,
    }
}

fn lh(fs: f32) -> f32 {
    fs * 1.6
}

/// Lignes de texte (balisage riche), avec couleur et graisse.
struct Ligne {
    s: String,
    couleur: &'static str,
    gras: bool,
    titre: bool,
}

fn pousser(v: &mut Vec<Ligne>, s: &str, w: f32, fs: f32, couleur: &'static str, gras: bool) {
    for l in couper(s, w, fs * 0.95) {
        v.push(Ligne {
            s: l,
            couleur,
            gras,
            titre: false,
        });
    }
}

fn pousser_titre(v: &mut Vec<Ligne>, s: &str) {
    v.push(Ligne {
        s: s.into(),
        couleur: ENCRE,
        gras: true,
        titre: true,
    });
}

fn rendre(lignes: &[Ligne], x: f32, y: f32, fs: f32) -> String {
    let mut s = String::new();
    for (k, l) in lignes.iter().enumerate() {
        let by = y + (k as f32 + 0.75) * lh(fs);
        if l.titre {
            s += &titre_svg(x, by, fs * 1.05, &l.s);
        } else {
            s += &riche(x, by, fs * 0.95, l.couleur, "start", l.gras, &l.s);
        }
    }
    s
}

fn entete(p: &Props, w: f32, h: f32, b: &Base) -> String {
    let mut s = carte(w, h);
    if !p.titre.trim().is_empty() {
        s += &titre_svg(b.m + 2.0, b.m + b.fs * 1.4, b.fs * 1.35, p.titre.trim());
    }
    s
}

fn dans(r: (f32, f32, f32, f32), x: f32, y: f32) -> bool {
    x >= r.0 && x <= r.0 + r.2 && y >= r.1 && y <= r.1 + r.3
}

// ─────────────────────────────── 1. Conversions ───────────────────────────────

/// Le calcul détaillé d'une conversion (lignes au balisage riche).
fn detail_conversion(p: &Props) -> Vec<String> {
    let g = p.grandeur;
    let (a, b) = (p.u_de(), p.u_vers());
    let v = p.val();
    let r = convertir(g, a.sym, b.sym, v, p.mm());
    let (vs, rs) = (fmt(v), fmt(r));
    let mut l = Vec::new();
    if a.sym == b.sym {
        l.push(format!("{vs} {} = {rs} {} (même unité)", a.sym, b.sym));
        return l;
    }
    match g {
        Grandeur::Temperature => {
            let c = convertir(g, a.sym, "°C", v, 1.0);
            let cs = fmt(c);
            match a.sym {
                "K" => l.push(format!("θ = T − 273,15 = {vs} − 273,15 = {cs} °C")),
                "°F" => l.push(format!(
                    "θ = (θ_{{F}} − 32) / 1,8 = ({vs} − 32) / 1,8 = {cs} °C"
                )),
                _ => {}
            }
            match b.sym {
                "K" => l.push(format!("T = θ + 273,15 = {cs} + 273,15 = {rs} K")),
                "°F" => l.push(format!(
                    "θ_{{F}} = 1,8 × θ + 32 = 1,8 × {cs} + 32 = {rs} °F"
                )),
                _ => {}
            }
            l.push("Un écart de 1 °C est égal à un écart de 1 K ; 0 K est le zéro absolu (−273,15 °C).".into());
        }
        Grandeur::Vitesse if a.sym == "km/h" && b.sym == "m/s" => {
            l.push(format!("{vs} km/h = {vs} × 1000 / 3600 = {rs} m/s"));
            l.push("1 km = 1000 m et 1 h = 3600 s : on divise par 3,6.".into());
        }
        Grandeur::Vitesse if a.sym == "m/s" && b.sym == "km/h" => {
            l.push(format!("{vs} m/s = {vs} × 3600 / 1000 = {rs} km/h"));
            l.push("En 1 h = 3600 s, on parcourt 3600 fois plus ; 1000 m = 1 km : on multiplie par 3,6.".into());
        }
        Grandeur::Concentration if a.famille != b.famille => {
            let mm = fmt(p.mm());
            let ref_a = if a.famille == 0 { "mol/L" } else { "g/L" };
            let ref_b = if b.famille == 0 { "mol/L" } else { "g/L" };
            let va = v * a.f;
            if a.sym != ref_a {
                l.push(format!("{vs} {} = {} {ref_a}", a.sym, fmt(va)));
            }
            let vb = convertir(g, a.sym, ref_b, v, p.mm());
            if a.famille == 0 {
                l.push(format!(
                    "C_{{m}} = C × M = {} × {mm} = {} g/L",
                    fmt(va),
                    fmt(vb)
                ));
            } else {
                l.push(format!(
                    "C = C_{{m}} / M = {} / {mm} = {} mol/L",
                    fmt(va),
                    fmt(vb)
                ));
            }
            if b.sym != ref_b {
                l.push(format!("{} {ref_b} = {rs} {}", fmt(vb), b.sym));
            }
            l.push(format!("Masse molaire du soluté : M = {mm} g/mol"));
        }
        _ => {
            let k = a.f / b.f;
            if k >= 1.0 {
                l.push(format!(
                    "{vs} {} = {vs} × {} = {rs} {}",
                    a.sym,
                    fmt(k),
                    b.sym
                ));
                l.push(format!("car 1 {} = {} {}", a.sym, fmt(k), b.sym));
            } else {
                let ki = 1.0 / k;
                l.push(format!(
                    "{vs} {} = {vs} ÷ {} = {rs} {}",
                    a.sym,
                    fmt(ki),
                    b.sym
                ));
                l.push(format!("car 1 {} = {} {}", b.sym, fmt(ki), a.sym));
            }
            if g == Grandeur::Volume && a.famille != b.famille {
                l.push("Rappel : 1 L = 1 dm³ et 1 mL = 1 cm³.".into());
            }
            if g == Grandeur::Energie && (a.sym.contains("Wh") || b.sym.contains("Wh")) {
                l.push("1 Wh = 1 W × 3600 s = 3600 J.".into());
            }
        }
    }
    l
}

/// Le tableau de conversion du collège : cases (puissances de dix), rangées d'en-têtes.
struct Tableau {
    cases: Vec<i32>,
    /// (symbole, exposant de la case des unités, nombre de cases, rangée)
    entetes: Vec<(&'static str, i32, i32, usize)>,
    rangees: usize,
}

fn exposant(f: f64) -> i32 {
    f.log10().round() as i32
}

fn tableau_base(g: Grandeur) -> Option<Tableau> {
    match g {
        Grandeur::Longueur => Some(Tableau {
            cases: (-3..=3).rev().collect(),
            entetes: LONGUEURS[..7]
                .iter()
                .map(|x| (x.sym, exposant(x.f), 1, 0))
                .collect(),
            rangees: 1,
        }),
        Grandeur::Masse => Some(Tableau {
            cases: (-6..=0).rev().collect(),
            entetes: MASSES[1..8]
                .iter()
                .map(|x| (x.sym, exposant(x.f), 1, 0))
                .collect(),
            rangees: 1,
        }),
        Grandeur::Volume => {
            let mut e: Vec<(&'static str, i32, i32, usize)> = VOLUMES
                .iter()
                .filter(|x| x.famille == 0)
                .map(|x| (x.sym, exposant(x.f), 3, 0))
                .collect();
            e.extend(
                VOLUMES
                    .iter()
                    .filter(|x| x.famille == 1)
                    .map(|x| (x.sym, exposant(x.f), 1, 1)),
            );
            Some(Tableau {
                cases: (-9..=2).rev().collect(),
                entetes: e,
                rangees: 2,
            })
        }
        _ => None,
    }
}

/// Le placement de la valeur dans le tableau.
struct Placement {
    t: Tableau,
    /// (exposant, chiffre, écrit par l'élève (vrai) ou zéro ajouté (faux))
    chiffres: Vec<(i32, char, bool)>,
    e_de: i32,
    e_vers: i32,
}

fn placement(p: &Props) -> Option<Placement> {
    let mut t = tableau_base(p.grandeur)?;
    let (a, b) = (p.u_de(), p.u_vers());
    if !t.entetes.iter().any(|e| e.0 == a.sym) || !t.entetes.iter().any(|e| e.0 == b.sym) {
        return None;
    }
    let v = p.val();
    if !(v > 0.0 && v < 1e9) {
        return None;
    }
    let (e_de, e_vers) = (exposant(a.f), exposant(b.f));
    let s = nombre(arrondi_cs(v, 9), 6).replace(',', ".");
    let (ent, dec) = match s.split_once('.') {
        Some((e, d)) => (e.to_string(), d.to_string()),
        None => (s.clone(), String::new()),
    };
    let mut chiffres: Vec<(i32, char, bool)> = Vec::new();
    let ne = ent.chars().count() as i32;
    for (j, ch) in ent.chars().enumerate() {
        chiffres.push((e_de + ne - 1 - j as i32, ch, true));
    }
    for (j, ch) in dec.chars().enumerate() {
        chiffres.push((e_de - 1 - j as i32, ch, true));
    }
    let wmax = chiffres.iter().map(|c| c.0).max().unwrap_or(e_de);
    let wmin = chiffres.iter().map(|c| c.0).min().unwrap_or(e_de);
    let (lo, hi) = (wmin.min(e_vers), wmax.max(e_vers));
    for e in lo..=hi {
        if !chiffres.iter().any(|c| c.0 == e) {
            chiffres.push((e, '0', false));
        }
    }
    let tmax = t.cases.first().copied().unwrap_or(0).max(hi);
    let tmin = t.cases.last().copied().unwrap_or(0).min(lo);
    if tmax - tmin + 1 > 18 {
        return None;
    }
    t.cases = (tmin..=tmax).rev().collect();
    Some(Placement {
        t,
        chiffres,
        e_de,
        e_vers,
    })
}

#[allow(dead_code)]
struct GeoTab {
    pl: Placement,
    x: f32,
    cw: f32,
    y: f32,
    rh: f32,
    ry: f32,
    dh: f32,
    /// Zones cliquables des en-têtes : (symbole, x, y, l, h)
    zones: Vec<(&'static str, f32, f32, f32, f32)>,
}

impl GeoTab {
    fn xcase(&self, e: i32) -> f32 {
        let i = self.pl.t.cases.iter().position(|&k| k == e).unwrap_or(0);
        self.x + i as f32 * self.cw
    }
    /// Abscisse de la virgule placée juste après la case `e`.
    fn xvirgule(&self, e: i32) -> f32 {
        self.xcase(e) + self.cw
    }
}

struct GeoConv {
    b: Base,
    res: (f32, f32, f32, f32),
    res_t: f32,
    lignes: Vec<Ligne>,
    lignes_y: f32,
    tab: Option<GeoTab>,
    legende_y: f32,
    h: f32,
}

fn texte_resultat(p: &Props) -> String {
    let (a, b) = (p.u_de(), p.u_vers());
    let r = convertir(p.grandeur, a.sym, b.sym, p.val(), p.mm());
    format!("{} {} = {} {}", fmt(p.val()), a.sym, fmt(r), b.sym)
}

fn geo_conv(p: &Props, w: f32) -> GeoConv {
    let b = base(p, w);
    let fs = b.fs;
    let res_txt = texte_resultat(p);
    let res_t = (fs * 1.75)
        .min((b.iw - fs * 1.5) / (visible(&res_txt).chars().count().max(1) as f32 * 0.6))
        .max(8.0);
    let res = (b.m, b.top, b.iw, res_t * 1.4 + fs * 1.9);
    let mut lignes = Vec::new();
    pousser_titre(
        &mut lignes,
        &format!("Calcul — {}", p.grandeur.libelle().to_lowercase()),
    );
    for l in detail_conversion(p) {
        pousser(&mut lignes, &l, b.iw, fs, ENCRE2, false);
    }
    let lignes_y = res.1 + res.3 + fs * 0.6;
    let mut y = lignes_y + lignes.len() as f32 * lh(fs);
    let tab = if p.tableau {
        placement(p).map(|pl| {
            let n = pl.t.cases.len().max(1) as f32;
            let cw = b.iw / n;
            let ty = y + fs * 2.4;
            let rh = fs * 2.0;
            let ry = ty + rh * pl.t.rangees as f32;
            let dh = fs * 2.8;
            let mut g = GeoTab {
                pl,
                x: b.m,
                cw,
                y: ty,
                rh,
                ry,
                dh,
                zones: Vec::new(),
            };
            let mut zones = Vec::new();
            for &(sym, e, span, rang) in &g.pl.t.entetes {
                let x1 = g.xcase(e + span - 1);
                zones.push((sym, x1, ty + rang as f32 * rh, span as f32 * cw, rh));
            }
            g.zones = zones;
            y = ry + dh;
            g
        })
    } else {
        None
    };
    let legende_y = y + fs * 1.4;
    let h = if tab.is_some() {
        legende_y + fs * 0.8
    } else {
        y
    } + b.m;
    GeoConv {
        b,
        res,
        res_t,
        lignes,
        lignes_y,
        tab,
        legende_y,
        h,
    }
}

fn svg_conv(p: &Props, w: f32, h: f32) -> String {
    let g = geo_conv(p, w);
    let b = &g.b;
    let fs = b.fs;
    let mut s = entete(p, w, h, b);
    let (rx, ry, rw, rh) = g.res;
    s += &format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="12" fill="{PALE}" stroke="{ORANGE}" stroke-opacity="0.45" stroke-width="1.4"/>"#,
        c(rx),
        c(ry),
        c(rw),
        c(rh)
    );
    s += &texte(
        rx + fs * 0.8,
        ry + fs * 1.35,
        fs * 0.78,
        ORANGE,
        "start",
        true,
        &format!("CONVERSION · {}", p.grandeur.libelle().to_uppercase()),
    );
    s += &riche(
        rx + rw / 2.0,
        ry + rh - fs * 0.75,
        g.res_t,
        ENCRE,
        "middle",
        true,
        &texte_resultat(p),
    );
    s += &rendre(&g.lignes, b.m, g.lignes_y, fs);
    if let Some(t) = &g.tab {
        s += &titre_svg(t.x, t.y - fs * 0.7, fs * 1.0, "Tableau de conversion");
        let n = t.pl.t.cases.len() as f32;
        let tw = n * t.cw;
        let bas = t.ry + t.dh;
        s += &format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="6" fill="{FOND}" stroke="{ENCRE2}" stroke-width="1.2"/>"#,
            c(t.x),
            c(t.y),
            c(tw),
            c(bas - t.y)
        );
        // En-têtes.
        let (a, bv) = (p.u_de(), p.u_vers());
        for &(sym, x, y, l, hh) in &t.zones {
            let choisi = sym == bv.sym;
            let depart = sym == a.sym;
            if choisi {
                s += &format!(
                    r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{ORANGE}" opacity="0.16"/>"#,
                    c(x),
                    c(y),
                    c(l),
                    c(hh)
                );
            }
            s += &format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="{TRAIT}" stroke-width="1"/>"#,
                c(x),
                c(y),
                c(l),
                c(hh)
            );
            let tt = (fs * 0.92).min(l / (sym.chars().count() as f32 * 0.62 + 0.4));
            s += &texte(
                x + l / 2.0,
                y + hh / 2.0 + tt * 0.36,
                tt,
                if choisi {
                    ORANGE
                } else if depart {
                    CIEL
                } else {
                    ENCRE
                },
                "middle",
                true,
                sym,
            );
        }
        // Colonne des unités soulignée.
        for e in [t.pl.e_de, t.pl.e_vers] {
            let x = t.xcase(e);
            let col = if e == t.pl.e_vers { ORANGE } else { CIEL };
            s += &format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{col}" opacity="0.08"/>"#,
                c(x),
                c(t.ry),
                c(t.cw),
                c(t.dh)
            );
        }
        // Cases des chiffres.
        let mut d = String::new();
        for k in 1..t.pl.t.cases.len() {
            let x = t.x + k as f32 * t.cw;
            d += &format!("M{} {} V{} ", c(x), c(t.ry), c(bas));
        }
        d += &format!("M{} {} H{} ", c(t.x), c(t.ry), c(t.x + tw));
        s += &format!(r#"<path d="{d}" stroke="{TRAIT}" stroke-width="1" fill="none"/>"#);
        let td = (fs * 1.3).min(t.cw * 0.9);
        for &(e, ch, ecrit) in &t.pl.chiffres {
            let x = t.xcase(e) + t.cw / 2.0;
            s += &format!(
                r#"<text x="{}" y="{}" font-family="{POLICE}" font-size="{}" font-weight="bold" fill="{}" text-anchor="middle">{ch}</text>"#,
                c(x),
                c(t.ry + t.dh / 2.0 + td * 0.36),
                c(td),
                if ecrit { ENCRE } else { "#B3ACA4" }
            );
        }
        // Virgules : départ (bleu, discrète) et arrivée (orange).
        if t.pl.e_de != t.pl.e_vers {
            let xv = t.xvirgule(t.pl.e_de);
            s += &format!(
                r#"<text x="{}" y="{}" font-family="{POLICE}" font-size="{}" font-weight="bold" fill="{CIEL}" text-anchor="middle" opacity="0.7">,</text>"#,
                c(xv),
                c(t.ry + t.dh * 0.78),
                c(td * 1.1)
            );
        }
        let xv = t.xvirgule(t.pl.e_vers);
        s += &format!(
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{ORANGE}" stroke-width="2" stroke-dasharray="3 2"/>"#,
            c(xv),
            c(t.ry + 2.0),
            c(xv),
            c(bas - 2.0)
        );
        s += &format!(
            r#"<text x="{}" y="{}" font-family="{POLICE}" font-size="{}" font-weight="bold" fill="{ORANGE}" text-anchor="middle">,</text>"#,
            c(xv),
            c(t.ry + t.dh * 0.86),
            c(td * 1.5)
        );
        let leg =
            "En bleu : unité de départ · en orange : nouvelle virgule · en gris : zéros ajoutés";
        for (k, l) in couper(leg, b.iw, fs * 0.8).iter().take(2).enumerate() {
            s += &texte(
                b.m,
                g.legende_y + k as f32 * fs * 1.1,
                fs * 0.8,
                ENCRE2,
                "start",
                false,
                l,
            );
        }
    }
    s
}

// ─────────────────────────────── 2. Notation scientifique ───────────────────────────────

struct GeoSci {
    b: Base,
    lu: Option<(Dec, Vec<(char, Role)>)>,
    cases_x: f32,
    cases_y: f32,
    case_w: f32,
    case_h: f32,
    lignes: Vec<Ligne>,
    lignes_y: f32,
    /// (n, zone cliquable)
    arrondis: Vec<(usize, (f32, f32, f32, f32))>,
    h: f32,
}

fn geo_sci(p: &Props, w: f32) -> GeoSci {
    let b = base(p, w);
    let fs = b.fs;
    let lu = analyser(&p.saisie);
    let n_cases = lu.as_ref().map(|l| l.1.len()).unwrap_or(1).max(1) as f32;
    let case_w = (fs * 1.9).min(b.iw / n_cases);
    let case_h = fs * 2.5;
    let cases_x = b.m + (b.iw - case_w * n_cases) / 2.0;
    let cases_y = b.top + fs * 2.2;
    let mut lignes = Vec::new();
    let mut y = cases_y + case_h + fs * 2.4;
    let mut arrondis = Vec::new();
    match &lu {
        None => {
            pousser(
                &mut lignes,
                "Saisie non reconnue : écrire par exemple 0,00450 ou 6,02e23.",
                b.iw,
                fs,
                ROUGE,
                true,
            );
        }
        Some((d, roles)) => {
            let iw = b.iw;
            pousser_titre(&mut lignes, "Chiffres significatifs");
            let ncs = d.cs();
            let detail: String = d
                .chiffres
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            pousser(
                &mut lignes,
                &format!(
                    "{} chiffre{} significatif{} : {detail}",
                    ncs,
                    if ncs > 1 { "s" } else { "" },
                    if ncs > 1 { "s" } else { "" }
                ),
                iw,
                fs,
                ENCRE,
                true,
            );
            if roles.iter().any(|r| r.1 == Role::NonSig) && ncs > 0 {
                pousser(&mut lignes, "Les zéros placés avant le premier chiffre non nul ne sont pas significatifs (ils ne servent qu'à placer la virgule).", iw, fs, ENCRE2, false);
            }
            if d.chiffres.len() > 1 && d.chiffres.last() == Some(&0) {
                pousser(&mut lignes, "Les zéros placés à la fin sont significatifs : ils indiquent la précision de la mesure.", iw, fs, ENCRE2, false);
            }
            if ncs == 0 {
                pousser(
                    &mut lignes,
                    "Le nombre est nul : pas d'écriture scientifique.",
                    iw,
                    fs,
                    ENCRE2,
                    false,
                );
            } else {
                pousser_titre(&mut lignes, "Écriture scientifique");
                pousser(
                    &mut lignes,
                    &format!("{} = {}", p.saisie.trim(), d.scientifique()),
                    iw,
                    fs,
                    ENCRE,
                    true,
                );
                pousser(
                    &mut lignes,
                    "a × 10^{n} avec 1 ≤ a < 10 et n entier relatif",
                    iw,
                    fs,
                    ENCRE2,
                    false,
                );
                pousser_titre(&mut lignes, "Ordre de grandeur");
                let a = d.mantisse().replace('−', "");
                let o = d.ordre();
                let pourquoi = if d.chiffres[0] >= 5 {
                    format!("a = {a} ≥ 5, on arrondit à la puissance supérieure")
                } else {
                    format!("a = {a} < 5, on garde la même puissance")
                };
                pousser(
                    &mut lignes,
                    &format!("10^{{{}}} ({pourquoi})", moins(o)),
                    iw,
                    fs,
                    ENCRE,
                    true,
                );
                pousser_titre(&mut lignes, "Arrondis");
            }
            y += lignes.len() as f32 * lh(fs);
            if ncs > 0 {
                let rh = fs * 2.0;
                for n in 1..=4usize.max(ncs.min(6)) {
                    arrondis.push((n, (b.m, y, b.iw, rh)));
                    y += rh + fs * 0.3;
                }
            }
        }
    }
    let lignes_y = cases_y + case_h + fs * 2.4;
    let bas = arrondis
        .last()
        .map(|a| a.1 .1 + a.1 .3)
        .unwrap_or(lignes_y + lignes.len() as f32 * lh(fs));
    let h = bas + b.m;
    GeoSci {
        b,
        lu,
        cases_x,
        cases_y,
        case_w,
        case_h,
        lignes,
        lignes_y,
        arrondis,
        h,
    }
}

fn svg_sci(p: &Props, w: f32, h: f32) -> String {
    let g = geo_sci(p, w);
    let b = &g.b;
    let fs = b.fs;
    let mut s = entete(p, w, h, b);
    s += &texte(
        b.m,
        b.top + fs * 1.0,
        fs * 0.8,
        ORANGE,
        "start",
        true,
        "NOMBRE ÉTUDIÉ",
    );
    match &g.lu {
        None => {
            s += &texte(
                b.m + b.iw / 2.0,
                g.cases_y + g.case_h * 0.65,
                fs * 1.4,
                ENCRE2,
                "middle",
                true,
                p.saisie.trim(),
            );
        }
        Some((d, roles)) => {
            let t = (fs * 1.35).min(g.case_w * 0.85);
            for (k, &(ch, role)) in roles.iter().enumerate() {
                let x = g.cases_x + k as f32 * g.case_w;
                let (fond, bord, enc) = match role {
                    Role::Sig => (PALE, ORANGE, ENCRE),
                    Role::NonSig => ("#F1EEEA", TRAIT, "#A59E96"),
                    _ => ("none", "none", ENCRE),
                };
                if fond != "none" {
                    s += &format!(
                        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="5" fill="{fond}" stroke="{bord}" stroke-width="1.2"/>"#,
                        c(x + 1.5),
                        c(g.cases_y),
                        c(g.case_w - 3.0),
                        c(g.case_h)
                    );
                }
                s += &format!(
                    r#"<text x="{}" y="{}" font-family="{POLICE}" font-size="{}" font-weight="bold" fill="{enc}" text-anchor="middle">{}</text>"#,
                    c(x + g.case_w / 2.0),
                    c(g.cases_y + g.case_h / 2.0 + t * 0.36),
                    c(t),
                    esc(&ch.to_string())
                );
            }
            // Accolade sous les chiffres significatifs.
            let sig: Vec<usize> = roles
                .iter()
                .enumerate()
                .filter(|r| r.1 .1 == Role::Sig)
                .map(|r| r.0)
                .collect();
            let yb = g.cases_y + g.case_h + fs * 0.45;
            if let (Some(&i0), Some(&i1)) = (sig.first(), sig.last()) {
                let (x0, x1) = (
                    g.cases_x + i0 as f32 * g.case_w + 3.0,
                    g.cases_x + (i1 + 1) as f32 * g.case_w - 3.0,
                );
                let xm = (x0 + x1) / 2.0;
                s += &format!(
                    r#"<path d="M{} {} q0 {} {} {} H{} q{} 0 {} {} q0 {} {} {} H{} q{} 0 {} {}" fill="none" stroke="{ORANGE}" stroke-width="1.3"/>"#,
                    c(x0),
                    c(yb - 3.0),
                    c(3.0),
                    c(3.0),
                    c(3.0),
                    c(xm - 3.0),
                    c(3.0),
                    c(3.0),
                    c(3.0),
                    c(-3.0),
                    c(3.0),
                    c(-3.0),
                    c(x1 - 3.0),
                    c(3.0),
                    c(3.0),
                    c(-3.0)
                );
                s += &texte(
                    xm,
                    yb + fs * 1.3,
                    fs * 0.82,
                    ORANGE,
                    "middle",
                    true,
                    &format!("{} CS", d.cs()),
                );
            }
            let nonsig: Vec<usize> = roles
                .iter()
                .enumerate()
                .filter(|r| r.1 .1 == Role::NonSig)
                .map(|r| r.0)
                .collect();
            if let (Some(&i0), Some(&i1)) = (nonsig.first(), nonsig.last()) {
                if d.cs() > 0 {
                    let xm = g.cases_x + (i0 + i1 + 1) as f32 * g.case_w / 2.0;
                    s += &texte(
                        xm,
                        yb + fs * 1.3,
                        fs * 0.75,
                        "#A59E96",
                        "middle",
                        false,
                        "non significatifs",
                    );
                }
            }
            s += &rendre(&g.lignes, b.m, g.lignes_y, fs);
            for &(n, (x, y, rw, rh)) in &g.arrondis {
                let choisi = n as u32 == p.cs;
                let a = d.arrondi(n);
                s += &format!(
                    r#"<rect x="{}" y="{}" width="{}" height="{}" rx="8" fill="{}" stroke="{}" stroke-width="1.2"/>"#,
                    c(x),
                    c(y),
                    c(rw),
                    c(rh),
                    if choisi { PALE } else { FOND },
                    if choisi { ORANGE } else { TRAIT }
                );
                s += &texte(
                    x + fs * 0.7,
                    y + rh / 2.0 + fs * 0.33,
                    fs * 0.9,
                    if choisi { ORANGE } else { ENCRE2 },
                    "start",
                    true,
                    &format!("{n} CS"),
                );
                let dec = a.decimal().map(|v| format!("  =  {v}")).unwrap_or_default();
                let txt = format!("{}{dec}", a.scientifique());
                let tt = (fs * 0.95)
                    .min((rw - fs * 5.0) / (visible(&txt).chars().count().max(1) as f32 * 0.58))
                    .max(6.0);
                s += &riche(
                    x + fs * 4.2,
                    y + rh / 2.0 + tt * 0.36,
                    tt,
                    ENCRE,
                    "start",
                    choisi,
                    &txt,
                );
            }
        }
    }
    if g.lu.is_none() {
        s += &rendre(&g.lignes, b.m, g.lignes_y, fs);
    }
    s
}

// ─────────────────────────────── 3. Incertitudes ───────────────────────────────

struct Classes {
    min: f64,
    largeur: f64,
    effectifs: Vec<usize>,
}

fn classes(v: &[f64], n: u32) -> Classes {
    let min = v.iter().copied().fold(f64::INFINITY, f64::min);
    let max = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (min, max) = if !(min.is_finite() && max.is_finite()) {
        (0.0, 1.0)
    } else if max - min < 1e-12 {
        let d = (min.abs() * 0.01).max(0.5);
        (min - d, max + d)
    } else {
        (min, max)
    };
    let nc = if n == 0 {
        ((v.len() as f64).sqrt().ceil() as usize).clamp(3, 8)
    } else {
        (n as usize).clamp(2, 12)
    };
    let largeur = (max - min) / nc as f64;
    let mut effectifs = vec![0; nc];
    for x in v {
        let i = (((x - min) / largeur).floor().max(0.0) as usize).min(nc - 1);
        effectifs[i] += 1;
    }
    Classes {
        min,
        largeur,
        effectifs,
    }
}

struct GeoInc {
    b: Base,
    /// (indice de la mesure, zone)
    pastilles: Vec<(usize, (f32, f32, f32, f32))>,
    histo: Option<(f32, f32, f32, f32)>,
    lignes: Vec<Ligne>,
    lignes_y: f32,
    /// Nombre de lignes placées avant l'encadré du résultat.
    n_avant: usize,
    res: (f32, f32, f32, f32),
    h: f32,
}

fn nom_grandeur(p: &Props) -> String {
    let s = p.symbole.trim();
    if s.is_empty() {
        "x".into()
    } else {
        s.into()
    }
}

fn geo_inc(p: &Props, w: f32) -> GeoInc {
    let b = base(p, w);
    let fs = b.fs;
    let t = fs * 0.95;
    let etiquettes: Vec<String> = p.mesures.iter().map(|v| fmt(*v)).collect();
    let pw = etiquettes
        .iter()
        .map(|e| larg(e, t))
        .fold(fs * 2.0, f32::max)
        + fs * 1.4;
    let ph = fs * 2.0;
    let gap = fs * 0.45;
    let par_rang = (((b.iw + gap) / (pw + gap)).floor() as usize).max(1);
    let y0 = b.top + fs * 1.6;
    let pastilles: Vec<(usize, (f32, f32, f32, f32))> = (0..p.mesures.len())
        .map(|i| {
            (
                i,
                (
                    b.m + (i % par_rang) as f32 * (pw + gap),
                    y0 + (i / par_rang) as f32 * (ph + gap),
                    pw,
                    ph,
                ),
            )
        })
        .collect();
    let mut y = pastilles.last().map(|z| z.1 .1 + z.1 .3).unwrap_or(y0) + fs * 1.0;
    let ret = p.retenues();
    let histo = if p.histogramme && ret.len() >= 2 {
        let hh = (b.iw * 0.34).clamp(110.0, 230.0);
        let r = (b.m, y + fs * 0.4, b.iw, hh);
        y = r.1 + r.3 + fs * 0.6;
        Some(r)
    } else {
        None
    };
    let st = stats(&ret);
    let x = nom_grandeur(p);
    let un = p.unite.trim().to_string();
    let us = if un.is_empty() {
        String::new()
    } else {
        format!(" {un}")
    };
    let mut lignes = Vec::new();
    let exclues = p.mesures.len() - ret.len();
    pousser_titre(&mut lignes, "Traitement statistique");
    pousser(
        &mut lignes,
        &format!(
            "n = {} mesure{} retenue{}{}",
            st.n,
            if st.n > 1 { "s" } else { "" },
            if st.n > 1 { "s" } else { "" },
            if exclues > 0 {
                format!(" ({exclues} exclue{})", if exclues > 1 { "s" } else { "" })
            } else {
                String::new()
            }
        ),
        b.iw,
        fs,
        ENCRE2,
        false,
    );
    if st.n >= 2 {
        pousser(
            &mut lignes,
            &format!(
                "Moyenne : {x}_{{moy}} = Σ{x}_{{i}} / n = {}{us}",
                fmt(arrondi_cs(st.moyenne, 6))
            ),
            b.iw,
            fs,
            ENCRE,
            false,
        );
        pousser(
            &mut lignes,
            &format!(
                "Écart-type expérimental : s = {}{us}",
                fmt(arrondi_cs(st.ecart_type, 3))
            ),
            b.iw,
            fs,
            ENCRE,
            false,
        );
        pousser(
            &mut lignes,
            &format!(
                "Incertitude-type : u({x}) = s / √n = {} / √{} = {}{us}",
                fmt(arrondi_cs(st.ecart_type, 3)),
                st.n,
                fmt(arrondi_cs(st.u, 3))
            ),
            b.iw,
            fs,
            ENCRE,
            false,
        );
    } else {
        pousser(
            &mut lignes,
            "Il faut au moins deux mesures pour estimer l'incertitude.",
            b.iw,
            fs,
            ROUGE,
            false,
        );
    }
    let lignes_y = y;
    y += lignes.len() as f32 * lh(fs) + fs * 0.4;
    let res = (b.m, y, b.iw, fs * 3.0);
    y += res.3 + fs * 0.5;
    let mut apres = Vec::new();
    if p.avec_reference && st.n >= 2 && st.u > 0.0 {
        let r = f64ok(p.reference, -1e15, 1e15, 0.0);
        let z = (st.moyenne - r).abs() / st.u;
        pousser(
            &mut apres,
            &format!(
                "Écart normalisé : z = |{x}_{{moy}} − {x}_{{réf}}| / u({x}) = |{} − {}| / {} = {}",
                fmt(arrondi_cs(st.moyenne, 6)),
                fmt(r),
                fmt(arrondi_cs(st.u, 3)),
                nombre(z, 2)
            ),
            b.iw,
            fs,
            ENCRE,
            false,
        );
        if z <= 2.0 {
            pousser(
                &mut apres,
                "z ≤ 2 : le résultat est compatible avec la valeur de référence.",
                b.iw,
                fs,
                VERT,
                true,
            );
        } else {
            pousser(&mut apres, "z > 2 : le résultat n'est pas compatible avec la valeur de référence (erreur systématique ?).", b.iw, fs, ROUGE, true);
        }
    }
    let h = y + apres.len() as f32 * lh(fs) + b.m;
    let mut tout = lignes;
    let n_avant = tout.len();
    tout.extend(apres);
    GeoInc {
        b,
        pastilles,
        histo,
        lignes: tout,
        lignes_y,
        n_avant,
        res,
        h,
    }
}

fn svg_inc(p: &Props, w: f32, h: f32) -> String {
    let g = geo_inc(p, w);
    let b = &g.b;
    let fs = b.fs;
    let mut s = entete(p, w, h, b);
    let x = nom_grandeur(p);
    let un = p.unite.trim().to_string();
    s += &texte(
        b.m,
        b.top + fs * 1.0,
        fs * 0.8,
        ORANGE,
        "start",
        true,
        &format!(
            "SÉRIE DE {} MESURES DE {}{}",
            p.mesures.len(),
            x.to_uppercase(),
            if un.is_empty() {
                String::new()
            } else {
                format!(" (EN {un})")
            }
        ),
    );
    for &(i, (px, py, pw, ph)) in &g.pastilles {
        let exclue = p.exclues.contains(&(i as u32)) || !p.mesures[i].is_finite();
        let e = fmt(p.mesures[i]);
        s += &format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}" stroke="{}" stroke-width="1.2"/>"##,
            c(px),
            c(py),
            c(pw),
            c(ph),
            c(ph / 2.0),
            if exclue { "#F1EEEA" } else { "#FFFFFF" },
            if exclue { TRAIT } else { CIEL }
        );
        s += &riche(
            px + pw / 2.0,
            py + ph / 2.0 + fs * 0.33,
            fs * 0.95,
            if exclue { "#A59E96" } else { ENCRE },
            "middle",
            !exclue,
            &e,
        );
        if exclue {
            s += &format!(
                r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{ROUGE}" stroke-width="1.4" opacity="0.8"/>"#,
                c(px + fs * 0.5),
                c(py + ph / 2.0),
                c(px + pw - fs * 0.5),
                c(py + ph / 2.0)
            );
        }
    }
    let ret = p.retenues();
    let st = stats(&ret);
    if let Some((hx, hy, hw, hh)) = g.histo {
        let cl = classes(&ret, p.classes);
        let nmax = cl.effectifs.iter().copied().max().unwrap_or(1).max(1);
        let gx = hx + fs * 2.2;
        let gw = hw - fs * 2.6;
        let gy = hy + fs * 0.8;
        let gh = hh - fs * 3.2;
        let nc = cl.effectifs.len();
        let bw = gw / nc as f32;
        let xv = |v: f64| gx + ((v - cl.min) / (cl.largeur * nc as f64)) as f32 * gw;
        // Bande moyenne ± s.
        let (b0, b1) = (
            xv(st.moyenne - st.ecart_type).max(gx),
            xv(st.moyenne + st.ecart_type).min(gx + gw),
        );
        if b1 > b0 {
            s += &format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{ORANGE}" opacity="0.09"/>"#,
                c(b0),
                c(gy),
                c(b1 - b0),
                c(gh)
            );
        }
        for (k, &n) in cl.effectifs.iter().enumerate() {
            let bh = n as f32 / nmax as f32 * gh;
            if n > 0 {
                s += &format!(
                    r##"<rect x="{}" y="{}" width="{}" height="{}" rx="2" fill="{CIEL}" fill-opacity="0.8" stroke="#2C6E99" stroke-width="1"/>"##,
                    c(gx + k as f32 * bw + 1.0),
                    c(gy + gh - bh),
                    c((bw - 2.0).max(1.0)),
                    c(bh)
                );
                s += &texte(
                    gx + (k as f32 + 0.5) * bw,
                    gy + gh - bh - fs * 0.25,
                    fs * 0.75,
                    ENCRE2,
                    "middle",
                    false,
                    &n.to_string(),
                );
            }
        }
        s += &format!(
            r#"<path d="M{} {} V{} H{}" fill="none" stroke="{ENCRE}" stroke-width="1.3"/>"#,
            c(gx),
            c(gy - fs * 0.3),
            c(gy + gh),
            c(gx + gw + fs * 0.3)
        );
        s += &texte(
            gx - fs * 0.3,
            gy + fs * 0.3,
            fs * 0.72,
            ENCRE2,
            "end",
            false,
            &nmax.to_string(),
        );
        s += &texte(gx - fs * 0.3, gy + gh, fs * 0.72, ENCRE2, "end", false, "0");
        // Bornes des classes.
        let lab_w = larg(&fmt(arrondi_cs(cl.min, 4)), fs * 0.72) + fs * 0.4;
        let pas = ((lab_w / bw).ceil() as usize).max(1);
        for k in (0..=nc).step_by(pas) {
            let v = cl.min + k as f64 * cl.largeur;
            s += &riche(
                gx + k as f32 * bw,
                gy + gh + fs * 1.05,
                fs * 0.72,
                ENCRE2,
                "middle",
                false,
                &fmt(arrondi_cs(v, 4)),
            );
        }
        // Moyenne.
        let xm = xv(st.moyenne);
        s += &format!(
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{ORANGE}" stroke-width="1.8" stroke-dasharray="5 3"/>"#,
            c(xm),
            c(gy - fs * 0.2),
            c(xm),
            c(gy + gh)
        );
        s += &riche(
            xm + fs * 0.3,
            gy + fs * 0.6,
            fs * 0.8,
            ORANGE,
            "start",
            true,
            &format!("{x}_{{moy}}"),
        );
        s += &texte(
            hx + hw,
            hy + hh - fs * 0.2,
            fs * 0.72,
            ENCRE2,
            "end",
            false,
            &format!(
                "effectifs par classe · bande orange : moyenne ± s{}",
                if un.is_empty() {
                    String::new()
                } else {
                    format!(" · {un}")
                }
            ),
        );
    }
    s += &rendre(&g.lignes[..g.n_avant], b.m, g.lignes_y, fs);
    let (rx, ry, rw, rh) = g.res;
    s += &format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="12" fill="{PALE}" stroke="{ORANGE}" stroke-opacity="0.5" stroke-width="1.4"/>"#,
        c(rx),
        c(ry),
        c(rw),
        c(rh)
    );
    let txt = if st.n >= 2 {
        let (m, u) = resultat(st.moyenne, st.u);
        format!(
            "{x} = ({m} ± {u}){}",
            if un.is_empty() {
                String::new()
            } else {
                format!(" {un}")
            }
        )
    } else {
        format!(
            "{x} = {}",
            ret.first().map(|v| fmt(*v)).unwrap_or_else(|| "—".into())
        )
    };
    let tt = (fs * 1.45).min((rw - fs) / (visible(&txt).chars().count().max(1) as f32 * 0.6));
    s += &riche(
        rx + rw / 2.0,
        ry + rh / 2.0 + tt * 0.36,
        tt,
        ENCRE,
        "middle",
        true,
        &txt,
    );
    s += &rendre(&g.lignes[g.n_avant..], b.m, ry + rh + fs * 0.5, fs);
    s
}

// ─────────────────────────────── 4. Préfixes ───────────────────────────────

const PREFIXES: &[(&str, &str, i32)] = &[
    ("téra", "T", 12),
    ("giga", "G", 9),
    ("méga", "M", 6),
    ("kilo", "k", 3),
    ("hecto", "h", 2),
    ("déca", "da", 1),
    ("(unité)", "", 0),
    ("déci", "d", -1),
    ("centi", "c", -2),
    ("milli", "m", -3),
    ("micro", "µ", -6),
    ("nano", "n", -9),
    ("pico", "p", -12),
];

fn prefixes(p: &Props) -> Vec<(&'static str, &'static str, i32)> {
    PREFIXES
        .iter()
        .copied()
        .filter(|x| p.etendu || x.2.abs() <= 9)
        .collect()
}

/// 10ⁿ en écriture décimale, chiffres groupés par trois.
fn decimal_puissance(e: i32) -> String {
    if e >= 0 {
        let s = format!("1{}", "0".repeat(e as usize));
        let ch: Vec<char> = s.chars().collect();
        let mut o = String::new();
        for (i, c) in ch.iter().enumerate() {
            if i > 0 && (ch.len() - i) % 3 == 0 && ch.len() >= 5 {
                o.push(NBSP);
            }
            o.push(*c);
        }
        o
    } else {
        let d = format!("{}1", "0".repeat((-e - 1) as usize));
        let mut o = String::from("0,");
        for (i, c) in d.chars().enumerate() {
            if i > 0 && i % 3 == 0 {
                o.push(NBSP);
            }
            o.push(c);
        }
        o
    }
}

struct GeoPre {
    b: Base,
    y: f32,
    rh: f32,
    /// (exposant, zone)
    rangs: Vec<(i32, (f32, f32, f32, f32))>,
    colonnes: Vec<(&'static str, f32)>,
    lignes: Vec<Ligne>,
    lignes_y: f32,
    h: f32,
}

fn unite_pre(p: &Props) -> String {
    let u = p.unite_prefixe.trim();
    if u.is_empty() {
        "m".into()
    } else {
        u.into()
    }
}

fn geo_pre(p: &Props, w: f32) -> GeoPre {
    let b = base(p, w);
    let fs = b.fs;
    let rh = fs * 2.0;
    let y = b.top + fs * 0.3;
    let w = sain(w, 400.0);
    let mut cols: Vec<(&'static str, f32)> =
        vec![("Préfixe", 0.22), ("Symbole", 0.14), ("Puissance", 0.18)];
    if w >= 430.0 {
        cols.push(("Écriture décimale", 0.24));
    }
    if w >= 300.0 {
        cols.push(("Exemple", 0.22));
    }
    let tot: f32 = cols.iter().map(|c| c.1).sum();
    let colonnes: Vec<(&'static str, f32)> =
        cols.into_iter().map(|(n, f)| (n, f / tot * b.iw)).collect();
    let rangs: Vec<(i32, (f32, f32, f32, f32))> = prefixes(p)
        .iter()
        .enumerate()
        .map(|(i, x)| (x.2, (b.m, y + rh * (i + 1) as f32, b.iw, rh)))
        .collect();
    let mut lignes = Vec::new();
    let lignes_y = y + rh * (rangs.len() + 1) as f32 + fs * 0.6;
    if let Some(&(nom, sym, e)) = prefixes(p).iter().find(|x| x.2 == p.prefixe && x.2 != 0) {
        let un = unite_pre(p);
        pousser(
            &mut lignes,
            &format!(
                "{nom} ({sym}) : 1 {sym}{un} = 10^{{{}}} {un} = {} {un}",
                moins(e),
                decimal_puissance(e)
            ),
            b.iw,
            fs,
            ORANGE,
            true,
        );
        pousser(
            &mut lignes,
            &format!("et inversement : 1 {un} = 10^{{{}}} {sym}{un}", moins(-e)),
            b.iw,
            fs,
            ENCRE2,
            false,
        );
    }
    let h = lignes_y + lignes.len() as f32 * lh(fs) + b.m;
    GeoPre {
        b,
        y,
        rh,
        rangs,
        colonnes,
        lignes,
        lignes_y,
        h,
    }
}

fn svg_pre(p: &Props, w: f32, h: f32) -> String {
    let g = geo_pre(p, w);
    let b = &g.b;
    let fs = b.fs;
    let mut s = entete(p, w, h, b);
    let un = unite_pre(p);
    let bas = g
        .rangs
        .last()
        .map(|r| r.1 .1 + r.1 .3)
        .unwrap_or(g.y + g.rh);
    s += &format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="8" fill="#FFFFFF" stroke="{ENCRE2}" stroke-width="1.2"/>"##,
        c(b.m),
        c(g.y),
        c(b.iw),
        c(bas - g.y)
    );
    s += &format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="8" fill="{ENCRE}"/>"#,
        c(b.m),
        c(g.y),
        c(b.iw),
        c(g.rh)
    );
    let mut x = b.m;
    for &(nom, cw) in &g.colonnes {
        let tt = (fs * 0.82).min(cw / (nom.chars().count() as f32 * 0.6 + 0.5));
        s += &texte(
            x + fs * 0.5,
            g.y + g.rh / 2.0 + tt * 0.36,
            tt,
            "white",
            "start",
            true,
            nom,
        );
        x += cw;
    }
    for (k, &(e, (rx, ry, rw, rh))) in g.rangs.iter().enumerate() {
        let (nom, sym, _) = prefixes(p)[k];
        let choisi = e == p.prefixe && e != 0;
        let unite = e == 0;
        let fond = if choisi {
            PALE
        } else if unite {
            "#EEF6FB"
        } else if k % 2 == 0 {
            FOND
        } else {
            "white"
        };
        s += &format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{fond}"/>"#,
            c(rx + 1.0),
            c(ry),
            c(rw - 2.0),
            c(rh)
        );
        if choisi {
            s += &format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="{ORANGE}" stroke-width="1.6" rx="4"/>"#,
                c(rx + 1.5),
                c(ry + 1.0),
                c(rw - 3.0),
                c(rh - 2.0)
            );
        }
        let col = if choisi { ORANGE } else { ENCRE };
        let mut x = b.m;
        for (j, &(_, cw)) in g.colonnes.iter().enumerate() {
            let cellule = match j {
                0 => nom.to_string(),
                1 => {
                    if sym.is_empty() {
                        "—".into()
                    } else {
                        sym.into()
                    }
                }
                2 => format!("10^{{{}}}", moins(e)),
                3 if g.colonnes.len() == 5 => decimal_puissance(e),
                _ => {
                    if unite {
                        format!("1 {un}")
                    } else {
                        format!("1 {sym}{un} = 10^{{{}}} {un}", moins(e))
                    }
                }
            };
            let tt = (fs * 0.9)
                .min((cw - fs * 0.6) / (visible(&cellule).chars().count().max(1) as f32 * 0.58))
                .max(5.0);
            s += &riche(
                x + fs * 0.5,
                ry + rh / 2.0 + tt * 0.36,
                tt,
                col,
                "start",
                j == 0 || j == 1,
                &cellule,
            );
            x += cw;
        }
    }
    s += &rendre(&g.lignes, b.m, g.lignes_y, fs);
    s
}

// ─────────────────────────────── Contrat ───────────────────────────────

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let (w, h) = (sain(w, 400.0), sain(h, 300.0));
    match p.mode {
        Mode::Conversion => svg_conv(p, w, h),
        Mode::Scientifique => svg_sci(p, w, h),
        Mode::Incertitudes => svg_inc(p, w, h),
        Mode::Prefixes => svg_pre(p, w, h),
    }
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let w = sain(w, 400.0);
    let h = match p.mode {
        Mode::Conversion => geo_conv(p, w).h,
        Mode::Scientifique => geo_sci(p, w).h,
        Mode::Incertitudes => geo_inc(p, w).h,
        Mode::Prefixes => geo_pre(p, w).h,
    };
    sain(h, w * 0.5)
}

/// Unités du tableau dont la case des unités est `e` (la famille `fam` d'abord).
fn unite_case(p: &Props, t: &Tableau, e: i32, fam: u8) -> Option<&'static str> {
    let l = unites(p.grandeur);
    let mut cand: Vec<Unite> = t
        .entetes
        .iter()
        .filter(|x| x.1 == e)
        .filter_map(|x| l.iter().copied().find(|u| u.sym == x.0))
        .collect();
    cand.sort_by_key(|u| if u.famille == fam { 0 } else { 1 });
    cand.first().map(|u| u.sym)
}

impl super::Vivant for Props {
    fn poignees(&self, w: f32, _h: f32) -> Vec<Poignee> {
        if self.mode != Mode::Conversion {
            return Vec::new();
        }
        let g = geo_conv(self, sain(w, 400.0));
        match &g.tab {
            Some(t) => vec![
                Poignee::new(
                    0,
                    t.xvirgule(t.pl.e_vers),
                    t.ry + t.dh,
                    FormePoignee::Horizontal,
                    "Glisser la virgule : changer l'unité d'arrivée",
                ),
                Poignee::new(
                    1,
                    t.xcase(t.pl.e_de) + t.cw / 2.0,
                    t.ry,
                    FormePoignee::Horizontal,
                    "Glisser la valeur : changer l'unité de départ",
                ),
            ],
            None => Vec::new(),
        }
    }

    fn deplacer(&mut self, id: usize, x: f32, _y: f32, w: f32, _h: f32) -> bool {
        if self.mode != Mode::Conversion {
            return false;
        }
        let g = geo_conv(self, sain(w, 400.0));
        let Some(t) = &g.tab else { return false };
        let x = fini(x);
        let exps: Vec<i32> = {
            let mut v: Vec<i32> = t.pl.t.entetes.iter().map(|e| e.1).collect();
            v.sort();
            v.dedup();
            v
        };
        let sym = match id {
            0 => {
                let e = exps.iter().copied().min_by(|a, b| {
                    (t.xvirgule(*a) - x)
                        .abs()
                        .total_cmp(&(t.xvirgule(*b) - x).abs())
                });
                e.and_then(|e| unite_case(self, &t.pl.t, e, self.u_vers().famille))
            }
            1 => {
                let e = exps.iter().copied().min_by(|a, b| {
                    (t.xcase(*a) + t.cw / 2.0 - x)
                        .abs()
                        .total_cmp(&(t.xcase(*b) + t.cw / 2.0 - x).abs())
                });
                e.and_then(|e| unite_case(self, &t.pl.t, e, self.u_de().famille))
            }
            _ => None,
        };
        let Some(sym) = sym else { return false };
        let cible = if id == 0 {
            &mut self.vers
        } else {
            &mut self.de
        };
        if cible.as_str() != sym {
            *cible = sym.to_string();
            true
        } else {
            false
        }
    }

    fn cliquer(&mut self, x: f32, y: f32, w: f32, _h: f32) -> bool {
        let (x, y, w) = (fini(x), fini(y), sain(w, 400.0));
        match self.mode {
            Mode::Conversion => {
                let g = geo_conv(self, w);
                if let Some(t) = &g.tab {
                    for &(sym, zx, zy, zw, zh) in &t.zones {
                        if dans((zx, zy, zw, zh), x, y) {
                            if self.vers != sym {
                                self.vers = sym.to_string();
                                return true;
                            }
                            return false;
                        }
                    }
                }
                if dans(g.res, x, y) {
                    // Inverser la conversion.
                    let r = convertir(
                        self.grandeur,
                        self.u_de().sym,
                        self.u_vers().sym,
                        self.val(),
                        self.mm(),
                    );
                    let (a, b) = (self.u_de().sym, self.u_vers().sym);
                    self.valeur = arrondi_cs(r, 10);
                    self.de = b.to_string();
                    self.vers = a.to_string();
                    return true;
                }
                false
            }
            Mode::Incertitudes => {
                let g = geo_inc(self, w);
                for &(i, z) in &g.pastilles {
                    if dans(z, x, y) {
                        let i = i as u32;
                        if let Some(k) = self.exclues.iter().position(|&e| e == i) {
                            self.exclues.remove(k);
                        } else {
                            self.exclues.push(i);
                            self.exclues.sort_unstable();
                        }
                        return true;
                    }
                }
                false
            }
            Mode::Scientifique => {
                let g = geo_sci(self, w);
                for &(n, z) in &g.arrondis {
                    if dans(z, x, y) && self.cs != n as u32 {
                        self.cs = n as u32;
                        return true;
                    }
                }
                false
            }
            Mode::Prefixes => {
                let g = geo_pre(self, w);
                for &(e, z) in &g.rangs {
                    if dans(z, x, y) && e != 0 {
                        self.prefixe = if self.prefixe == e { 99 } else { e };
                        return true;
                    }
                }
                false
            }
        }
    }

    fn survol(&self, x: f32, y: f32, w: f32, _h: f32) -> Option<String> {
        let (x, y, w) = (fini(x), fini(y), sain(w, 400.0));
        match self.mode {
            Mode::Conversion => {
                let g = geo_conv(self, w);
                if let Some(t) = &g.tab {
                    for &(sym, zx, zy, zw, zh) in &t.zones {
                        if dans((zx, zy, zw, zh), x, y) {
                            let nom = unites(self.grandeur)
                                .iter()
                                .find(|u| u.sym == sym)
                                .map(|u| u.nom)
                                .unwrap_or(sym);
                            return Some(format!("Convertir en {sym} ({nom})"));
                        }
                    }
                }
                dans(g.res, x, y).then(|| "Inverser la conversion".to_string())
            }
            Mode::Incertitudes => {
                let g = geo_inc(self, w);
                g.pastilles
                    .iter()
                    .find(|(_, z)| dans(*z, x, y))
                    .map(|&(i, _)| {
                        let v = nombre(self.mesures[i], 6);
                        if self.exclues.contains(&(i as u32)) {
                            format!("Réintégrer la mesure {v}")
                        } else {
                            format!("Exclure la mesure {v} (valeur aberrante)")
                        }
                    })
            }
            Mode::Scientifique => {
                let g = geo_sci(self, w);
                g.arrondis
                    .iter()
                    .find(|(_, z)| dans(*z, x, y))
                    .map(|(n, _)| {
                        format!(
                            "Mettre en avant l'arrondi à {n} chiffre{}",
                            if *n > 1 {
                                "s significatifs"
                            } else {
                                " significatif"
                            }
                        )
                    })
            }
            Mode::Prefixes => {
                let g = geo_pre(self, w);
                g.rangs
                    .iter()
                    .find(|(e, z)| *e != 0 && dans(*z, x, y))
                    .map(|(e, _)| {
                        let nom = PREFIXES
                            .iter()
                            .find(|p| p.2 == *e)
                            .map(|p| p.0)
                            .unwrap_or("");
                        format!("Mettre en évidence le préfixe {nom}")
                    })
            }
        }
    }
}

// ─────────────────────────────── Panneau ───────────────────────────────

fn lire_serie(s: &str) -> Vec<f64> {
    s.split(|c: char| c == ';' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .filter_map(|t| t.replace(',', ".").replace('−', "-").parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .collect()
}

fn ecrire_serie(v: &[f64]) -> String {
    v.iter()
        .map(|x| nombre(*x, 6))
        .collect::<Vec<_>>()
        .join(" ; ")
}

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Outil");
    ui.horizontal_wrapped(|ui| {
        for (m, lib) in [
            (Mode::Conversion, "Conversions"),
            (Mode::Scientifique, "Notation scientifique"),
            (Mode::Incertitudes, "Incertitudes"),
            (Mode::Prefixes, "Préfixes"),
        ] {
            if chip(ui, lib, p.mode == m).clicked() && p.mode != m {
                p.mode = m;
                ch = true;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label("Titre");
        ch |= ui
            .add(egui::TextEdit::singleline(&mut p.titre).desired_width(190.0))
            .changed();
    });
    match p.mode {
        Mode::Conversion => {
            section(ui, "Grandeur");
            ui.horizontal_wrapped(|ui| {
                for g in Grandeur::TOUTES {
                    if chip(ui, g.libelle(), p.grandeur == g).clicked() && p.grandeur != g {
                        p.grandeur = g;
                        let (a, b) = g.defaut();
                        p.de = a.into();
                        p.vers = b.into();
                        ch = true;
                    }
                }
            });
            section(ui, "Conversion");
            ui.horizontal(|ui| {
                ui.label("Valeur");
                ch |= ui
                    .add(
                        egui::DragValue::new(&mut p.valeur)
                            .speed(0.1)
                            .max_decimals(8),
                    )
                    .changed();
            });
            let g = p.grandeur;
            for (lib, cible, de) in [("De", &mut p.de, true), ("Vers", &mut p.vers, false)] {
                ui.horizontal(|ui| {
                    ui.label(lib);
                    let actuelle = unite(g, cible, de).sym;
                    egui::ComboBox::from_id_salt(("mesures-unite", lib))
                        .selected_text(actuelle)
                        .show_ui(ui, |ui| {
                            for x in unites(g) {
                                if ui
                                    .selectable_label(
                                        actuelle == x.sym,
                                        format!("{} ({})", x.sym, x.nom),
                                    )
                                    .clicked()
                                    && actuelle != x.sym
                                {
                                    *cible = x.sym.to_string();
                                    ch = true;
                                }
                            }
                        });
                });
            }
            if ui.button("⇄ Inverser").clicked() {
                let r = convertir(p.grandeur, p.u_de().sym, p.u_vers().sym, p.val(), p.mm());
                let (a, b) = (p.u_de().sym, p.u_vers().sym);
                p.valeur = arrondi_cs(r, 10);
                p.de = b.into();
                p.vers = a.into();
                ch = true;
            }
            if g == Grandeur::Concentration {
                ui.horizontal(|ui| {
                    ui.label("Masse molaire M");
                    ch |= ui
                        .add(
                            egui::DragValue::new(&mut p.masse_molaire)
                                .range(0.001..=1.0e6)
                                .speed(0.1)
                                .suffix(" g/mol"),
                        )
                        .changed();
                });
            }
            if matches!(g, Grandeur::Longueur | Grandeur::Masse | Grandeur::Volume) {
                ch |= toggle(ui, &mut p.tableau, "Tableau de conversion").changed();
            }
            ui.label(egui::RichText::new("Sur la fiche : glisser la virgule orange, cliquer une unité du tableau, cliquer le résultat pour inverser.").size(11.5).weak());
        }
        Mode::Scientifique => {
            section(ui, "Nombre");
            ch |= ui
                .add(
                    egui::TextEdit::singleline(&mut p.saisie)
                        .desired_width(200.0)
                        .hint_text("0,00450 ou 6,02e23"),
                )
                .changed();
            ui.horizontal(|ui| {
                ui.label("Arrondi mis en avant");
                ch |= ui
                    .add(egui::DragValue::new(&mut p.cs).range(1..=6).suffix(" CS"))
                    .changed();
            });
        }
        Mode::Incertitudes => {
            section(ui, "Grandeur mesurée");
            ui.horizontal(|ui| {
                ui.label("Symbole");
                ch |= ui
                    .add(egui::TextEdit::singleline(&mut p.symbole).desired_width(50.0))
                    .changed();
                ui.label("Unité");
                ch |= ui
                    .add(egui::TextEdit::singleline(&mut p.unite).desired_width(70.0))
                    .changed();
            });
            section(ui, "Série de mesures");
            let id = ui.scope_id().with("mesures-serie");
            let mut txt: String = ui
                .data_mut(|d| d.get_temp::<String>(id))
                .filter(|t| lire_serie(t) == p.mesures)
                .unwrap_or_else(|| ecrire_serie(&p.mesures));
            let r = ui.add(
                egui::TextEdit::multiline(&mut txt)
                    .desired_rows(3)
                    .desired_width(250.0)
                    .hint_text("9,78 ; 9,81 ; 9,83 …"),
            );
            if r.changed() {
                let v = lire_serie(&txt);
                if v != p.mesures {
                    p.mesures = v;
                    let n = p.mesures.len() as u32;
                    p.exclues.retain(|&i| i < n);
                    ch = true;
                }
            }
            ui.data_mut(|d| d.insert_temp(id, txt));
            ui.label(
                egui::RichText::new("Cliquer une mesure sur la fiche pour l'exclure.")
                    .size(11.5)
                    .weak(),
            );
            if !p.exclues.is_empty() && ui.button("Réintégrer toutes les mesures").clicked() {
                p.exclues.clear();
                ch = true;
            }
            section(ui, "Affichage");
            ch |= toggle(ui, &mut p.histogramme, "Histogramme").changed();
            if p.histogramme {
                ui.horizontal(|ui| {
                    ui.label("Classes");
                    ch |= ui
                        .add(
                            egui::DragValue::new(&mut p.classes)
                                .range(0..=12)
                                .custom_formatter(|v, _| {
                                    if v < 0.5 {
                                        "auto".into()
                                    } else {
                                        format!("{v:.0}")
                                    }
                                }),
                        )
                        .changed();
                });
            }
            ch |= toggle(
                ui,
                &mut p.avec_reference,
                "Comparer à une valeur de référence",
            )
            .changed();
            if p.avec_reference {
                ui.horizontal(|ui| {
                    ui.label("Référence");
                    ch |= ui
                        .add(
                            egui::DragValue::new(&mut p.reference)
                                .speed(0.01)
                                .max_decimals(6),
                        )
                        .changed();
                });
            }
        }
        Mode::Prefixes => {
            section(ui, "Tableau");
            ui.horizontal(|ui| {
                ui.label("Unité des exemples");
                ch |= ui
                    .add(egui::TextEdit::singleline(&mut p.unite_prefixe).desired_width(60.0))
                    .changed();
            });
            ch |= toggle(ui, &mut p.etendu, "Ajouter téra et pico").changed();
            ui.label(
                egui::RichText::new("Cliquer une ligne sur la fiche pour la mettre en évidence.")
                    .size(11.5)
                    .weak(),
            );
        }
    }
    ch
}

// ─────────────────────────────── Exemples ───────────────────────────────

pub fn exemples() -> Vec<Exemple<Props>> {
    let d = Props::default();
    vec![
        exemple(
            "De km/h en m/s",
            "72 km/h = 72 × 1000 / 3600 = 20 m/s",
            d.clone(),
        ),
        exemple(
            "Tableau des longueurs",
            "Placer la valeur, déplacer la virgule",
            Props {
                grandeur: Grandeur::Longueur,
                valeur: 3.5,
                de: "km".into(),
                vers: "cm".into(),
                ..d.clone()
            },
        ),
        exemple(
            "Volumes et capacités",
            "1 L = 1 dm³, 1 mL = 1 cm³",
            Props {
                grandeur: Grandeur::Volume,
                valeur: 1.5,
                de: "L".into(),
                vers: "cm³".into(),
                ..d.clone()
            },
        ),
        exemple(
            "Masses",
            "Du kilogramme au milligramme",
            Props {
                grandeur: Grandeur::Masse,
                valeur: 0.25,
                de: "kg".into(),
                vers: "g".into(),
                ..d.clone()
            },
        ),
        exemple(
            "Kelvins et degrés Celsius",
            "T = θ + 273,15",
            Props {
                grandeur: Grandeur::Temperature,
                valeur: 25.0,
                de: "°C".into(),
                vers: "K".into(),
                ..d.clone()
            },
        ),
        exemple(
            "Énergie électrique",
            "kWh et joules",
            Props {
                grandeur: Grandeur::Energie,
                valeur: 2.5,
                de: "kWh".into(),
                vers: "J".into(),
                ..d.clone()
            },
        ),
        exemple(
            "Concentration en masse",
            "C_m = C × M (eau salée)",
            Props {
                grandeur: Grandeur::Concentration,
                valeur: 0.1,
                de: "mol/L".into(),
                vers: "g/L".into(),
                masse_molaire: 58.5,
                ..d.clone()
            },
        ),
        exemple(
            "Chiffres significatifs",
            "0,00450 : 3 CS, écriture scientifique, arrondis",
            Props {
                mode: Mode::Scientifique,
                ..d.clone()
            },
        ),
        exemple(
            "Constante d'Avogadro",
            "6,02 × 10²³ : ordre de grandeur",
            Props {
                mode: Mode::Scientifique,
                saisie: "6,022e23".into(),
                cs: 3,
                ..d.clone()
            },
        ),
        exemple(
            "Mesure de g au pendule",
            "Moyenne, écart-type, u = s/√n, écart normalisé",
            Props {
                mode: Mode::Incertitudes,
                ..d.clone()
            },
        ),
        exemple(
            "Volume d'une pipette",
            "Série de mesures en mL et histogramme",
            Props {
                mode: Mode::Incertitudes,
                symbole: "V".into(),
                unite: "mL".into(),
                mesures: vec![
                    10.02, 9.98, 10.01, 9.97, 10.00, 10.03, 9.99, 10.01, 10.00, 9.98, 10.02, 10.00,
                ],
                exclues: vec![],
                reference: 10.0,
                ..d.clone()
            },
        ),
        exemple(
            "Préfixes du SI",
            "De giga à nano",
            Props {
                mode: Mode::Prefixes,
                ..d
            },
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sciences::Vivant;

    fn proche(a: f64, b: f64, t: f64) -> bool {
        (a - b).abs() <= t
    }

    #[test]
    fn conversions() {
        assert!(proche(
            convertir(Grandeur::Vitesse, "km/h", "m/s", 72.0, 1.0),
            20.0,
            1e-12
        ));
        assert!(proche(
            convertir(Grandeur::Vitesse, "m/s", "km/h", 20.0, 1.0),
            72.0,
            1e-12
        ));
        assert!(proche(
            convertir(Grandeur::Volume, "L", "dm³", 1.0, 1.0),
            1.0,
            1e-12
        ));
        assert!(proche(
            convertir(Grandeur::Volume, "mL", "cm³", 1.0, 1.0),
            1.0,
            1e-12
        ));
        assert!(proche(
            convertir(Grandeur::Temperature, "°C", "K", 0.0, 1.0),
            273.15,
            1e-12
        ));
        assert!(proche(
            convertir(Grandeur::Temperature, "°C", "°F", 100.0, 1.0),
            212.0,
            1e-12
        ));
        assert!(proche(
            convertir(Grandeur::Temperature, "K", "°F", 0.0, 1.0),
            -459.67,
            1e-9
        ));
        assert!(proche(
            convertir(Grandeur::Energie, "kWh", "J", 1.0, 1.0),
            3.6e6,
            1e-6
        ));
        assert!(proche(
            convertir(Grandeur::Pression, "bar", "hPa", 1.0, 1.0),
            1000.0,
            1e-9
        ));
        assert!(proche(
            convertir(Grandeur::Concentration, "mol/L", "g/L", 0.1, 58.5),
            5.85,
            1e-12
        ));
        assert!(proche(
            convertir(Grandeur::Concentration, "mg/L", "mmol/L", 585.0, 58.5),
            10.0,
            1e-9
        ));
        assert!(proche(
            convertir(Grandeur::Longueur, "km", "cm", 3.5, 1.0),
            350000.0,
            1e-6
        ));
        let p = Props::default();
        assert_eq!(texte_resultat(&p), "72 km/h = 20 m/s");
        assert!(detail_conversion(&p)[0].contains("72 × 1000 / 3600 = 20"));
        assert_eq!(fmt(3.6e6), "3\u{a0}600\u{a0}000");
        assert_eq!(fmt(1.5e-7), "1,5 × 10^{−7}");
    }

    #[test]
    fn chiffres_significatifs() {
        let (d, _) = analyser("0,00450").unwrap();
        assert_eq!(d.cs(), 3);
        assert_eq!(d.exp, -3);
        assert_eq!(d.scientifique(), "4,50 × 10^{−3}");
        assert_eq!(d.ordre(), -3);
        assert_eq!(d.arrondi(2).scientifique(), "4,5 × 10^{−3}");
        assert_eq!(d.arrondi(2).decimal().unwrap(), "0,0045");
        assert_eq!(d.arrondi(1).scientifique(), "5 × 10^{−3}");
        let (a, _) = analyser("6,022e23").unwrap();
        assert_eq!((a.cs(), a.exp, a.ordre()), (4, 23, 24));
        let (b, _) = analyser("9,96").unwrap();
        assert_eq!(b.arrondi(2).scientifique(), "1,0 × 10^{1}");
        let (c, _) = analyser("1200").unwrap();
        assert_eq!((c.cs(), c.exp), (4, 3));
        let (e, _) = analyser("-12,5 × 10^-2").unwrap();
        assert!(proche(e.valeur(), -0.125, 1e-12));
        assert!(analyser("abc").is_none());
        assert!(analyser("").is_none());
    }

    #[test]
    fn statistiques() {
        let s = stats(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]);
        assert!(proche(s.moyenne, 5.0, 1e-12));
        assert!(proche(s.ecart_type, (32.0f64 / 7.0).sqrt(), 1e-12));
        assert!(proche(s.u, (32.0f64 / 7.0).sqrt() / 8f64.sqrt(), 1e-12));
        // u = 0,756 → 0,8 (par excès) ; moyenne à la même décimale.
        assert_eq!(resultat(5.0, 0.756), ("5,0".to_string(), "0,8".to_string()));
        assert_eq!(
            resultat(9.7925, 0.0081),
            ("9,793".to_string(), "0,009".to_string())
        );
        assert_eq!(
            resultat(9.8, 0.02),
            ("9,80".to_string(), "0,02".to_string())
        );
        let p = Props::default();
        assert_eq!(p.retenues().len(), 8);
    }

    #[test]
    fn tous_les_dessins_sont_valides() {
        let mut cas: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        for g in Grandeur::TOUTES {
            for x in unites(g) {
                cas.push(Props {
                    grandeur: g,
                    de: x.sym.into(),
                    vers: unites(g)[0].sym.into(),
                    valeur: 123.456,
                    ..Props::default()
                });
            }
        }
        cas.push(Props {
            valeur: f64::NAN,
            de: "???".into(),
            vers: "".into(),
            ..Props::default()
        });
        cas.push(Props {
            grandeur: Grandeur::Longueur,
            valeur: 1e14,
            de: "km".into(),
            vers: "mm".into(),
            ..Props::default()
        });
        cas.push(Props {
            grandeur: Grandeur::Volume,
            valeur: 0.000001,
            de: "m³".into(),
            vers: "mL".into(),
            ..Props::default()
        });
        cas.push(Props {
            grandeur: Grandeur::Longueur,
            valeur: -3.0,
            ..Props::default()
        });
        for s in [
            "",
            "abc",
            "0",
            "0,000",
            "-0,0012",
            "99999",
            "1e300",
            "1,23456789e-12",
            "<&>",
        ] {
            cas.push(Props {
                mode: Mode::Scientifique,
                saisie: s.into(),
                cs: 9,
                titre: "Titre <&>".into(),
                ..Props::default()
            });
        }
        for m in [
            vec![],
            vec![3.0],
            vec![2.0, 2.0, 2.0],
            vec![f64::NAN, 1.0, f64::INFINITY, 2.0],
            (0..60).map(|i| i as f64 * 0.37).collect(),
        ] {
            cas.push(Props {
                mode: Mode::Incertitudes,
                mesures: m.clone(),
                exclues: vec![0, 500],
                reference: f64::NAN,
                ..Props::default()
            });
            cas.push(Props {
                mode: Mode::Incertitudes,
                mesures: m,
                classes: 50,
                symbole: "".into(),
                unite: "".into(),
                ..Props::default()
            });
        }
        cas.push(Props {
            mode: Mode::Prefixes,
            etendu: true,
            prefixe: -12,
            unite_prefixe: "".into(),
            ..Props::default()
        });
        for p in &cas {
            for w in [180.0, 320.0, 520.0, 900.0] {
                let h = hauteur(p, w);
                assert!(h.is_finite() && h > 0.0);
                verifier_svg(&svg(p, w, h), w, h);
                for q in p.poignees(w, h) {
                    assert!(q.x.is_finite() && q.y.is_finite());
                }
            }
        }
    }

    #[test]
    fn tableau_de_conversion() {
        let p = Props {
            grandeur: Grandeur::Longueur,
            valeur: 72.0,
            de: "km".into(),
            vers: "m".into(),
            ..Props::default()
        };
        let pl = placement(&p).unwrap();
        let mut ch: Vec<(i32, char)> = pl.chiffres.iter().map(|c| (c.0, c.1)).collect();
        ch.sort_by_key(|c| -c.0);
        let lu: String = ch
            .iter()
            .filter(|c| c.0 >= pl.e_vers)
            .map(|c| c.1)
            .collect();
        assert_eq!(lu, "72000");
        // Virgule glissée sur la case des cm.
        let mut p2 = p.clone();
        let w = 520.0;
        let h = hauteur(&p2, w);
        let g = geo_conv(&p2, w);
        let t = g.tab.as_ref().unwrap();
        let x = t.xvirgule(-2);
        assert!(p2.deplacer(0, x + 2.0, 0.0, w, h));
        assert_eq!(p2.vers, "cm");
        // Valeur glissée : 72 hm.
        let x = t.xcase(2) + t.cw / 2.0;
        assert!(p2.deplacer(1, x, 0.0, w, h));
        assert_eq!(p2.de, "hm");
        // Clic sur l'en-tête « mm ».
        let mut p3 = p.clone();
        let g = geo_conv(&p3, w);
        let z = g
            .tab
            .as_ref()
            .unwrap()
            .zones
            .iter()
            .find(|z| z.0 == "mm")
            .copied()
            .unwrap();
        assert!(p3
            .survol(z.1 + 2.0, z.2 + 2.0, w, h)
            .unwrap()
            .contains("mm"));
        assert!(p3.cliquer(z.1 + 2.0, z.2 + 2.0, w, h));
        assert_eq!(p3.vers, "mm");
        // Clic sur le résultat : conversion inversée.
        let r = g.res;
        assert!(p3.cliquer(r.0 + 5.0, r.1 + 5.0, w, h));
        assert_eq!((p3.de.as_str(), p3.vers.as_str()), ("mm", "km"));
        assert!(proche(p3.valeur, 72_000_000.0, 1e-3));
        // Volumes : L et dm³ partagent la même case.
        let v = Props {
            grandeur: Grandeur::Volume,
            valeur: 1.0,
            de: "L".into(),
            vers: "dm³".into(),
            ..Props::default()
        };
        let pl = placement(&v).unwrap();
        assert_eq!(pl.e_de, pl.e_vers);
    }

    #[test]
    fn exclure_une_mesure() {
        let mut p = Props {
            mode: Mode::Incertitudes,
            exclues: vec![],
            ..Props::default()
        };
        let w = 520.0;
        let h = hauteur(&p, w);
        let avant = stats(&p.retenues());
        let g = geo_inc(&p, w);
        let (_, z) = g.pastilles[8];
        assert!(p
            .survol(z.0 + 3.0, z.1 + 3.0, w, h)
            .unwrap()
            .starts_with("Exclure"));
        assert!(p.cliquer(z.0 + 3.0, z.1 + 3.0, w, h));
        assert_eq!(p.exclues, vec![8]);
        let apres = stats(&p.retenues());
        assert_eq!(apres.n, avant.n - 1);
        assert!(apres.ecart_type < avant.ecart_type);
        assert!(p.cliquer(z.0 + 3.0, z.1 + 3.0, w, h));
        assert!(p.exclues.is_empty());
        assert!(!p.cliquer(-10.0, -10.0, w, h));
        // Arrondis cliquables en notation scientifique.
        let mut s = Props {
            mode: Mode::Scientifique,
            cs: 2,
            ..Props::default()
        };
        let g = geo_sci(&s, w);
        let (n, z) = g.arrondis[2];
        assert!(s.cliquer(z.0 + 4.0, z.1 + 4.0, w, h));
        assert_eq!(s.cs, n as u32);
        // Préfixes.
        let mut q = Props {
            mode: Mode::Prefixes,
            prefixe: 99,
            ..Props::default()
        };
        let g = geo_pre(&q, w);
        let (e, z) = g.rangs[0];
        assert!(q.cliquer(z.0 + 4.0, z.1 + 4.0, w, h));
        assert_eq!(q.prefixe, e);
    }
}
