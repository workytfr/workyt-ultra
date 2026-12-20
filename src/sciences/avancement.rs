//! Tableau d'avancement calculé automatiquement : on saisit l'équation et les quantités
//! initiales (en mol, ou en g converties avec les masses molaires) ; l'outil vérifie
//! l'équilibrage, écrit le tableau (« 3,0 − 2x »), trouve x_max, le réactif limitant et l'état
//! final. Option réaction non totale (τ = x_f / x_max) et graphique n = f(x).
//!
//! Vivant : un curseur sur x ajoute la ligne « État intermédiaire » et un trait sur le graphique.

use super::periodique::{composition, formule_svg, masse_molaire, sans_charge, sans_etat};
use super::*;

// ─────────────────────────────── Équation ───────────────────────────────

/// Une espèce de l'équation.
#[derive(Clone, Debug, PartialEq)]
pub struct Espece {
    /// Nombre stœchiométrique.
    pub coef: f64,
    /// Formule (avec la charge, sans l'état physique).
    pub formule: String,
    pub etat: Option<String>,
    pub reactif: bool,
    /// Composition (Z, nombre d'atomes) si la formule est reconnue.
    pub composition: Option<Vec<(u8, f64)>>,
    pub charge: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Equation {
    pub especes: Vec<Espece>,
}

impl Equation {
    pub fn reactifs(&self) -> impl Iterator<Item = (usize, &Espece)> {
        self.especes.iter().enumerate().filter(|e| e.1.reactif)
    }
    pub fn nb_reactifs(&self) -> usize {
        self.especes.iter().filter(|e| e.reactif).count()
    }
}

const FLECHES: [&str; 6] = ["->", "→", "⟶", "=>", "⇌", "="];

/// Découpe un membre de l'équation en termes, sur les « + » qui ne sont pas des charges.
fn termes(membre: &str) -> Vec<String> {
    let c: Vec<char> = membre.chars().collect();
    let mut v = Vec::new();
    let mut cur = String::new();
    let mut dans_charge = false;
    for i in 0..c.len() {
        let ch = c[i];
        if ch == '^' {
            dans_charge = true;
            cur.push(ch);
            continue;
        }
        if dans_charge {
            if ch.is_ascii_digit() || ch == '{' || ch == '}' || ch == '-' || ch == '−' {
                cur.push(ch);
                continue;
            }
            if ch == '+' {
                cur.push(ch);
                dans_charge = false;
                continue;
            }
            dans_charge = false;
        }
        if ch == '+' {
            let avant = if i > 0 { c[i - 1] } else { ' ' };
            let apres = c.get(i + 1).copied().unwrap_or(' ');
            let charge = !avant.is_whitespace()
                && (apres.is_whitespace() || apres == '(')
                && !cur.trim().is_empty();
            if !charge {
                v.push(std::mem::take(&mut cur));
                continue;
            }
        }
        cur.push(ch);
    }
    v.push(cur);
    v.into_iter().map(|t| t.trim().to_string()).collect()
}

/// Lit une équation : « 2 H2 + O2 -> 2 H2O », « Cu^2+ + 2 HO- -> Cu(OH)2(s) ».
pub fn analyser(eq: &str) -> Result<Equation, String> {
    let eq = eq.trim();
    if eq.is_empty() {
        return Err("Équation vide".into());
    }
    let (pos, fl) = FLECHES
        .iter()
        .filter_map(|f| eq.find(f).map(|p| (p, *f)))
        .min_by_key(|x| x.0)
        .ok_or_else(|| "Il manque la flèche « -> » entre réactifs et produits".to_string())?;
    let (gauche, droite) = (&eq[..pos], &eq[pos + fl.len()..]);
    let mut especes = Vec::new();
    for (membre, reactif) in [(gauche, true), (droite, false)] {
        for t in termes(membre) {
            if t.is_empty() {
                return Err(if reactif {
                    "Il manque un réactif".into()
                } else {
                    "Il manque un produit".into()
                });
            }
            especes.push(espece(&t, reactif)?);
        }
    }
    Ok(Equation { especes })
}

fn espece(t: &str, reactif: bool) -> Result<Espece, String> {
    let c: Vec<char> = t.chars().collect();
    let mut i = 0;
    let mut num = String::new();
    while i < c.len() && (c[i].is_ascii_digit() || c[i] == ',' || c[i] == '.' || c[i] == '/') {
        num.push(c[i]);
        i += 1;
    }
    let reste: String = c[i..].iter().collect();
    let reste = reste.trim();
    if reste.is_empty() {
        return Err(format!("Formule manquante après « {num} »"));
    }
    let coef = if num.is_empty() {
        1.0
    } else if let Some((a, b)) = num.split_once('/') {
        let a: f64 = a
            .replace(',', ".")
            .parse()
            .map_err(|_| format!("Coefficient « {num} » illisible"))?;
        let b: f64 = b
            .replace(',', ".")
            .parse()
            .map_err(|_| format!("Coefficient « {num} » illisible"))?;
        if b == 0.0 {
            return Err("Division par zéro dans un coefficient".into());
        }
        a / b
    } else {
        num.replace(',', ".")
            .parse()
            .map_err(|_| format!("Coefficient « {num} » illisible"))?
    };
    let (f, etat) = sans_etat(reste);
    let (_, charge) = sans_charge(f);
    Ok(Espece {
        coef: if coef.is_finite() { coef.max(0.0) } else { 1.0 },
        formule: f.to_string(),
        etat: etat.map(str::to_string),
        reactif,
        composition: composition(f).ok(),
        charge,
    })
}

/// Défauts d'équilibrage : éléments ou charges non conservés, espèces inconnues.
pub fn defauts_equilibrage(eq: &Equation) -> Vec<String> {
    let mut d = Vec::new();
    let mut bilan: Vec<(u8, f64, f64)> = Vec::new();
    for e in &eq.especes {
        let Some(comp) = &e.composition else {
            d.push(format!("Espèce non reconnue : {}", e.formule));
            continue;
        };
        for &(z, n) in comp {
            let k = n * e.coef;
            match bilan.iter_mut().find(|b| b.0 == z) {
                Some(b) => {
                    if e.reactif {
                        b.1 += k
                    } else {
                        b.2 += k
                    }
                }
                None => bilan.push(if e.reactif { (z, k, 0.0) } else { (z, 0.0, k) }),
            }
        }
    }
    for (z, g, dr) in bilan {
        if (g - dr).abs() > 1e-9 {
            let s = super::periodique::element(z)
                .map(|e| e.symbole)
                .unwrap_or("?");
            d.push(format!(
                "{s} : {} à gauche, {} à droite",
                nombre(g, 2),
                nombre(dr, 2)
            ));
        }
    }
    let qg: f64 = eq
        .especes
        .iter()
        .filter(|e| e.reactif)
        .map(|e| e.coef * e.charge as f64)
        .sum();
    let qd: f64 = eq
        .especes
        .iter()
        .filter(|e| !e.reactif)
        .map(|e| e.coef * e.charge as f64)
        .sum();
    if (qg - qd).abs() > 1e-9 {
        d.push(format!(
            "charges : {} à gauche, {} à droite",
            charge_txt(qg),
            charge_txt(qd)
        ));
    }
    d
}

fn charge_txt(q: f64) -> String {
    if q > 0.0 {
        format!("+{}", nombre(q, 2))
    } else {
        nombre(q, 2).replace('-', "−")
    }
}

// ─────────────────────────────── Réglages ───────────────────────────────

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub equation: String,
    /// Quantités initiales, une par espèce (réactifs puis produits), en mol ou en g.
    pub quantites: Vec<f32>,
    /// Les quantités saisies sont des masses (g), converties avec les masses molaires.
    pub en_masse: bool,
    /// Réaction totale ; sinon l'avancement final est `x_f`.
    pub totale: bool,
    pub x_f: f32,
    pub graphique: bool,
    /// Curseur sur x et ligne « État intermédiaire ».
    pub curseur: bool,
    /// Position du curseur, en fraction de x_max (0 à 1).
    pub x_frac: f32,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            equation: "2 H2 + O2 -> 2 H2O".into(),
            quantites: vec![3.0, 1.0, 0.0],
            en_masse: false,
            totale: true,
            x_f: 0.0,
            graphique: false,
            curseur: true,
            x_frac: 0.5,
        }
    }
}

// ─────────────────────────────── Calcul ───────────────────────────────

/// Résultats numériques du tableau.
#[derive(Clone, Debug, PartialEq)]
pub struct Calcul {
    /// Quantités initiales en mol.
    pub n0: Vec<f64>,
    /// Masses molaires (g/mol) quand on part des masses.
    pub masses_molaires: Vec<Option<f64>>,
    pub x_max: f64,
    /// Avancement final (x_max si la réaction est totale).
    pub x_fin: f64,
    /// Indices des réactifs limitants.
    pub limitants: Vec<usize>,
    /// Tous les réactifs s'épuisent ensemble.
    pub stoechiometrique: bool,
    pub taux: Option<f64>,
}

impl Calcul {
    /// Quantité de l'espèce `i` pour l'avancement `x`.
    pub fn n(&self, eq: &Equation, i: usize, x: f64) -> f64 {
        let e = &eq.especes[i];
        let n = self.n0.get(i).copied().unwrap_or(0.0)
            + if e.reactif { -e.coef * x } else { e.coef * x };
        if n.abs() < 1e-12 {
            0.0
        } else {
            n
        }
    }
}

pub fn calculer(p: &Props, eq: &Equation) -> Calcul {
    let mut n0 = Vec::new();
    let mut mm = Vec::new();
    for (i, e) in eq.especes.iter().enumerate() {
        let q = p
            .quantites
            .get(i)
            .copied()
            .map(|v| fini(v).max(0.0) as f64)
            .unwrap_or(0.0);
        if p.en_masse {
            let m = masse_molaire(&e.formule).ok().filter(|m| *m > 0.0);
            mm.push(m);
            n0.push(m.map(|m| q / m).unwrap_or(0.0));
        } else {
            mm.push(None);
            n0.push(q);
        }
    }
    let ratios: Vec<(usize, f64)> = eq
        .reactifs()
        .filter(|(_, e)| e.coef > 0.0)
        .map(|(i, e)| (i, n0[i] / e.coef))
        .collect();
    let x_max = ratios.iter().map(|r| r.1).fold(f64::INFINITY, f64::min);
    let x_max = if x_max.is_finite() {
        x_max.max(0.0)
    } else {
        0.0
    };
    let tol = 1e-9 * x_max.max(1e-6);
    let limitants: Vec<usize> = ratios
        .iter()
        .filter(|r| (r.1 - x_max).abs() <= tol)
        .map(|r| r.0)
        .collect();
    let stoechiometrique = ratios.len() >= 2 && limitants.len() == ratios.len();
    let x_fin = if p.totale {
        x_max
    } else {
        (fini(p.x_f).max(0.0) as f64).min(x_max)
    };
    let taux = (!p.totale && x_max > 0.0).then(|| x_fin / x_max);
    Calcul {
        n0,
        masses_molaires: mm,
        x_max,
        x_fin,
        limitants,
        stoechiometrique,
        taux,
    }
}

/// Quantité de matière à la française : trois chiffres significatifs, au moins une décimale
/// (« 3,0 », « 0,25 », « 12,5 »).
pub fn fmt_q(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    if v.abs() < 1e-12 {
        return "0".into();
    }
    let d = (2 - v.abs().log10().floor() as i32).clamp(1, 5) as usize;
    let mut s = format!("{v:.d$}");
    while s.ends_with('0') && !s.ends_with(".0") {
        s.pop();
    }
    if s == "-0.0" {
        s = "0".into();
    }
    s.replace('.', ",").replace('-', "−")
}

fn coef_x(c: f64) -> String {
    if (c - 1.0).abs() < 1e-12 {
        "x".into()
    } else {
        format!("{}x", nombre(c, 3))
    }
}

/// Expression de la ligne « En cours » : « 3,0 − 2x », « 2x ».
pub fn expression(n0: f64, coef: f64, reactif: bool) -> String {
    if coef == 0.0 {
        return fmt_q(n0);
    }
    match (n0.abs() < 1e-12, reactif) {
        (true, true) => format!("−{}", coef_x(coef)),
        (true, false) => coef_x(coef),
        (false, true) => format!("{} − {}", fmt_q(n0), coef_x(coef)),
        (false, false) => format!("{} + {}", fmt_q(n0), coef_x(coef)),
    }
}

// ─────────────────────────────── Géométrie ───────────────────────────────

const PALETTE: [&str; 8] = [
    CIEL, ORANGE, VERT, VIOLET, ROUGE, "#B8860B", "#2A9D8F", "#8D6E63",
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ligne {
    Initial,
    EnCours,
    Intermediaire,
    Final,
    SiTotale,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

struct Geo {
    fs: f32,
    /// Bords gauches des colonnes (état, avancement, espèces…) puis bord droit.
    cols: Vec<f32>,
    y_eq: f32,
    h_eq: f32,
    y_entete: f32,
    h_entete: f32,
    lignes: Vec<(Ligne, f32, f32)>,
    /// Piste du curseur : (x0, x1, y).
    piste: Option<(f32, f32, f32)>,
    y_res: f32,
    res: Vec<(String, &'static str, bool)>,
    graphe: Option<R>,
    h: f32,
}

fn marge(w: f32) -> f32 {
    (w * 0.03).clamp(6.0, 18.0)
}

fn taille(w: f32) -> f32 {
    (w / 50.0).clamp(7.5, 13.0)
}

fn largeur_texte(s: &str, t: f32) -> f32 {
    s.chars().count() as f32 * t * 0.57
}

fn esp_svg(e: &Espece, t: f32) -> String {
    formule_svg(&e.formule, t)
}

fn sub(t: &str, taille: f32) -> String {
    format!(
        r#"<tspan baseline-shift="sub" font-size="{:.2}">{}</tspan>"#,
        taille * 0.7,
        esc(t)
    )
}

/// Lignes sous le tableau : (contenu SVG, couleur, gras).
fn resultats(p: &Props, eq: &Equation, c: &Calcul, fs: f32) -> Vec<(String, &'static str, bool)> {
    let mut v: Vec<(String, &'static str, bool)> = Vec::new();
    let xm = format!("x{}", sub("max", fs));
    if p.en_masse {
        for (i, e) in eq.especes.iter().enumerate() {
            let m = p.quantites.get(i).copied().unwrap_or(0.0) as f64;
            if m <= 0.0 {
                continue;
            }
            match c.masses_molaires[i] {
                Some(mm) => v.push((
                    format!(
                        "n({}) = m / M = {} / {} = {} mol",
                        esp_svg(e, fs),
                        esc(&fmt_q(m)),
                        esc(&nombre(mm, 2)),
                        esc(&fmt_q(c.n0[i]))
                    ),
                    ENCRE2,
                    false,
                )),
                None => v.push((
                    format!("M({}) inconnue : quantité prise nulle", esp_svg(e, fs)),
                    ROUGE,
                    false,
                )),
            }
        }
    }
    for (i, e) in eq.reactifs() {
        if e.coef <= 0.0 {
            continue;
        }
        let ratio = c.n0[i] / e.coef;
        let calc = if (e.coef - 1.0).abs() < 1e-12 {
            format!(
                "{} = 0 ⇒ x = {} mol",
                esc(&expression(c.n0[i], e.coef, true)),
                esc(&fmt_q(ratio))
            )
        } else {
            format!(
                "{} = 0 ⇒ x = {} / {} = {} mol",
                esc(&expression(c.n0[i], e.coef, true)),
                esc(&fmt_q(c.n0[i])),
                esc(&nombre(e.coef, 3)),
                esc(&fmt_q(ratio))
            )
        };
        v.push((
            format!("Si {} est limitant : {calc}", esp_svg(e, fs)),
            ENCRE2,
            false,
        ));
    }
    v.push((format!("{xm} = {} mol", esc(&fmt_q(c.x_max))), ORANGE, true));
    if c.stoechiometrique {
        v.push((
            "Mélange stœchiométrique : tous les réactifs sont épuisés".into(),
            ENCRE,
            true,
        ));
    } else if !c.limitants.is_empty() {
        let noms: Vec<String> = c
            .limitants
            .iter()
            .map(|&i| esp_svg(&eq.especes[i], fs))
            .collect();
        let pl = if noms.len() > 1 {
            "s limitants"
        } else {
            " limitant"
        };
        v.push((format!("Réactif{pl} : {}", noms.join(", ")), ENCRE, true));
    }
    if let Some(t) = c.taux {
        v.push((
            format!(
                "τ = x{} / {xm} = {} / {} = {} ({} %)",
                sub("f", fs),
                esc(&fmt_q(c.x_fin)),
                esc(&fmt_q(c.x_max)),
                esc(&nombre(t, 2)),
                esc(&nombre(t * 100.0, 0))
            ),
            VIOLET,
            true,
        ));
    }
    let d = defauts_equilibrage(eq);
    if !d.is_empty() {
        let inconnue = d.iter().all(|x| x.starts_with("Espèce"));
        v.push((
            if inconnue {
                "Équilibrage non vérifié".into()
            } else {
                "⚠ Équation non équilibrée".into()
            },
            ROUGE,
            true,
        ));
        for x in d.iter().take(5) {
            v.push((esc(x), ROUGE, false));
        }
    }
    v
}

fn geo(p: &Props, w: f32, eq: &Equation, c: &Calcul) -> Geo {
    let m = marge(w);
    let fs = taille(w);
    let lw = w - 2.0 * m;
    let k = eq.especes.len().max(1) as f32;
    let w0 = (lw * 0.2).max(fs * 4.6);
    let w1 = (lw * 0.15).max(fs * 4.0);
    let ws = ((lw - w0 - w1) / k).max(1.0);
    let mut cols = vec![m, m + w0];
    for i in 0..=eq.especes.len() {
        cols.push(m + w0 + w1 + i as f32 * ws);
    }
    let y_eq = m + fs * 1.9;
    let h_eq = fs * 2.8;
    let y_entete = y_eq + h_eq;
    let h_entete = fs * 2.2;
    let mut y = y_entete + h_entete;
    let rh = fs * 2.3;
    let mut lignes = Vec::new();
    let mut types = vec![Ligne::Initial, Ligne::EnCours];
    if p.curseur {
        types.push(Ligne::Intermediaire);
    }
    types.push(Ligne::Final);
    if !p.totale {
        types.push(Ligne::SiTotale);
    }
    for t in types {
        lignes.push((t, y, rh));
        y += rh;
    }
    let piste = p.curseur.then(|| {
        if largeur_texte("Avancement x", fs * 0.9) + fs <= w0 {
            let py = y + fs * 2.2;
            y = py + fs * 1.6;
            (m + w0, w - m - fs, py)
        } else {
            // Étiquette au-dessus de la piste quand la colonne est étroite.
            let py = y + fs * 3.4;
            y = py + fs * 1.6;
            (m + fs, w - m - fs, py)
        }
    });
    let y_res = y + fs * 1.8;
    let res = resultats(p, eq, c, fs);
    y = y_res + (res.len() as f32 - 1.0) * fs * 1.7 + fs;
    let graphe = p.graphique.then(|| {
        let gh = (lw * 0.5).clamp(120.0, 300.0);
        let r = R {
            x: m,
            y: y + fs,
            w: lw,
            h: gh,
        };
        y = r.y + r.h;
        r
    });
    Geo {
        fs,
        cols,
        y_eq,
        h_eq,
        y_entete,
        h_entete,
        lignes,
        piste,
        y_res,
        res,
        graphe,
        h: y + m,
    }
}

/// Repère du graphique : (x0, x1, y0 (bas), y1 (haut), n_max).
fn repere(g: &R, fs: f32, eq: &Equation, c: &Calcul) -> (f32, f32, f32, f32, f64) {
    let gauche = g.x + fs * 3.4;
    let droite = g.x + g.w - fs * 4.5;
    let haut = g.y + fs * 1.2;
    let bas = g.y + g.h - fs * 2.6;
    let mut nmax: f64 = 0.0;
    for i in 0..eq.especes.len() {
        nmax = nmax.max(c.n(eq, i, 0.0)).max(c.n(eq, i, c.x_max));
    }
    (
        gauche,
        droite,
        bas,
        haut,
        if nmax > 0.0 { nmax } else { 1.0 },
    )
}

fn x_courant(p: &Props, c: &Calcul) -> f64 {
    c.x_max * fini(p.x_frac).clamp(0.0, 1.0) as f64
}

// ─────────────────────────────── Dessin ───────────────────────────────

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let w = sain(w, 400.0);
    match analyser(&p.equation) {
        Ok(eq) => {
            let c = calculer(p, &eq);
            geo(p, w, &eq, &c).h
        }
        Err(_) => marge(w) * 2.0 + taille(w) * 6.0,
    }
}

fn cellule(x: f32, y: f32, t: f32, couleur: &str, gras: bool, contenu_svg: &str) -> String {
    format!(
        r#"<text x="{:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{couleur}" text-anchor="middle"{}>{contenu_svg}</text>"#,
        fini(x),
        fini(y),
        sain(t, 10.0),
        if gras { r#" font-weight="bold""# } else { "" }
    )
}

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let mut o = carte(w, h);
    let m = marge(w);
    let fs = taille(w);
    let eq = match analyser(&p.equation) {
        Ok(eq) => eq,
        Err(e) => {
            o.push_str(&texte(
                m,
                m + fs * 1.6,
                fs * 1.1,
                ENCRE,
                "start",
                true,
                "Tableau d'avancement",
            ));
            o.push_str(&texte(m, m + fs * 3.6, fs, ROUGE, "start", true, &e));
            o.push_str(&texte(
                m,
                m + fs * 5.2,
                fs * 0.9,
                ENCRE2,
                "start",
                false,
                "Exemple : 2 H2 + O2 -> 2 H2O",
            ));
            return o;
        }
    };
    let c = calculer(p, &eq);
    let g = geo(p, w, &eq, &c);
    let k = eq.especes.len();
    let gauche = g.cols[0];
    let droite = g.cols[k + 2];
    let haut = g.y_eq;
    let bas = g
        .lignes
        .last()
        .map(|l| l.1 + l.2)
        .unwrap_or(g.y_entete + g.h_entete);
    o.push_str(&format!(
        r#"<text x="{m:.2}" y="{:.2}" font-family="{TITRES}" font-size="{:.2}" fill="{ENCRE}" font-weight="bold">Tableau d'avancement</text>"#,
        m + fs * 1.1,
        fs * 1.15
    ));
    // Fonds : ligne de l'équation et en-tête.
    o.push_str(&format!(
        r##"<rect x="{gauche:.2}" y="{haut:.2}" width="{:.2}" height="{:.2}" rx="8" fill="#FFF6EF"/>"##,
        droite - gauche,
        g.h_eq
    ));
    o.push_str(&format!(
        r##"<rect x="{gauche:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="#F4F1EC"/>"##,
        g.y_entete,
        droite - gauche,
        g.h_entete
    ));
    for &(t, y, rh) in &g.lignes {
        let fond = match t {
            Ligne::Intermediaire => "#EEF5FB",
            Ligne::Final => "#FFF9F4",
            _ => "",
        };
        if !fond.is_empty() {
            o.push_str(&format!(r#"<rect x="{gauche:.2}" y="{y:.2}" width="{:.2}" height="{rh:.2}" fill="{fond}"/>"#, droite - gauche));
        }
    }
    // Équation, espèce par espèce, avec + et → sur les séparations.
    let fe = fs * 1.15;
    let ye = g.y_eq + g.h_eq * 0.62;
    let lib0 = if g.cols[2] - g.cols[0] > largeur_texte("Équation de la réaction", fs * 0.85) + fs
    {
        "Équation de la réaction"
    } else {
        "Équation"
    };
    o.push_str(&texte(
        (g.cols[0] + g.cols[2]) / 2.0,
        ye - fs * 0.1,
        fs * 0.85,
        ENCRE2,
        "middle",
        true,
        lib0,
    ));
    for (i, e) in eq.especes.iter().enumerate() {
        let cx = (g.cols[i + 2] + g.cols[i + 3]) / 2.0;
        let coef = if (e.coef - 1.0).abs() < 1e-12 {
            String::new()
        } else {
            format!("{} ", nombre(e.coef, 3))
        };
        let etat = e
            .etat
            .as_ref()
            .map(|s| {
                format!(
                    r#"<tspan font-size="{:.2}" fill="{ENCRE2}">({})</tspan>"#,
                    fe * 0.7,
                    esc(s)
                )
            })
            .unwrap_or_default();
        let col = if p.graphique {
            PALETTE[i % PALETTE.len()]
        } else {
            ENCRE
        };
        o.push_str(&cellule(
            cx,
            ye,
            fe,
            col,
            true,
            &format!(
                r#"<tspan fill="{ORANGE}">{}</tspan>{}{etat}"#,
                esc(&coef),
                esp_svg(e, fe)
            ),
        ));
        if i + 1 < k {
            let xs = g.cols[i + 3];
            if e.reactif && !eq.especes[i + 1].reactif {
                // Flèche de la réaction.
                let l = (fs * 1.1).min((g.cols[i + 3] - g.cols[i + 2]) * 0.18);
                let ya = ye - fe * 0.33;
                o.push_str(&format!(
                    r#"<path d="M{:.2},{ya:.2} L{:.2},{ya:.2} M{:.2},{:.2} L{:.2},{ya:.2} L{:.2},{:.2}" fill="none" stroke="{ENCRE}" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>"#,
                    xs - l,
                    xs + l,
                    xs + l - fs * 0.4,
                    ya - fs * 0.3,
                    xs + l,
                    xs + l - fs * 0.4,
                    ya + fs * 0.3
                ));
            } else {
                o.push_str(&cellule(xs, ye, fe, ENCRE2, true, "+"));
            }
        }
    }
    // En-tête.
    let yh = g.y_entete + g.h_entete * 0.65;
    o.push_str(&texte(
        (g.cols[0] + g.cols[1]) / 2.0,
        yh,
        fs * 0.85,
        ENCRE2,
        "middle",
        true,
        "État",
    ));
    let la = if g.cols[2] - g.cols[1] > largeur_texte("Avancement", fs * 0.85) + 4.0 {
        "Avancement"
    } else {
        "x (mol)"
    };
    o.push_str(&texte(
        (g.cols[1] + g.cols[2]) / 2.0,
        yh,
        fs * 0.85,
        ENCRE2,
        "middle",
        true,
        la,
    ));
    let lq = if droite - g.cols[2] > largeur_texte("Quantités de matière (mol)", fs * 0.85) + 4.0
    {
        "Quantités de matière (mol)"
    } else {
        "n (mol)"
    };
    o.push_str(&texte(
        (g.cols[2] + droite) / 2.0,
        yh,
        fs * 0.85,
        ENCRE2,
        "middle",
        true,
        lq,
    ));
    // Lignes.
    let xc = x_courant(p, &c);
    for &(t, y, rh) in &g.lignes {
        let ty = y + rh * 0.64;
        let (long, court) = match t {
            Ligne::Initial => ("État initial", "Initial"),
            Ligne::EnCours => ("En cours", "En cours"),
            Ligne::Intermediaire => ("État intermédiaire", "Intermédiaire"),
            Ligne::Final => ("État final", "Final"),
            Ligne::SiTotale => ("Si totale", "Si totale"),
        };
        let lw0 = g.cols[1] - g.cols[0] - fs * 0.6;
        let lib = if largeur_texte(long, fs) <= lw0 {
            long
        } else {
            court
        };
        let tl = if largeur_texte(lib, fs) <= lw0 {
            fs
        } else {
            (lw0 / (lib.chars().count() as f32 * 0.57)).max(5.0)
        };
        let col_lib = match t {
            Ligne::Intermediaire => CIEL,
            Ligne::SiTotale => ENCRE2,
            _ => ENCRE,
        };
        o.push_str(&texte(
            g.cols[0] + fs * 0.5,
            ty,
            tl,
            col_lib,
            "start",
            t != Ligne::SiTotale,
            lib,
        ));
        let xm = format!("x{}", sub("max", fs));
        let xf = format!("x{}", sub("f", fs));
        let av = match t {
            Ligne::Initial => "x = 0".to_string(),
            Ligne::EnCours => "x".to_string(),
            Ligne::Intermediaire => format!("x = {}", esc(&fmt_q(xc))),
            Ligne::Final if p.totale => format!("{xm} = {}", esc(&fmt_q(c.x_max))),
            Ligne::Final => format!("{xf} = {}", esc(&fmt_q(c.x_fin))),
            Ligne::SiTotale => format!("{xm} = {}", esc(&fmt_q(c.x_max))),
        };
        let fav = if largeur_texte("x = 0,000", fs) > g.cols[2] - g.cols[1] {
            fs * 0.8
        } else {
            fs
        };
        o.push_str(&cellule(
            (g.cols[1] + g.cols[2]) / 2.0,
            ty,
            fav,
            col_lib,
            false,
            &av,
        ));
        for (i, e) in eq.especes.iter().enumerate() {
            let cx = (g.cols[i + 2] + g.cols[i + 3]) / 2.0;
            let cw = g.cols[i + 3] - g.cols[i + 2];
            let (s, col, gras) = match t {
                Ligne::Initial => (fmt_q(c.n0[i]), ENCRE, false),
                Ligne::EnCours => (expression(c.n0[i], e.coef, e.reactif), ENCRE, false),
                Ligne::Intermediaire => (fmt_q(c.n(&eq, i, xc)), CIEL, true),
                Ligne::Final => {
                    let n = c.n(&eq, i, c.x_fin);
                    let lim = p.totale && c.limitants.contains(&i);
                    (fmt_q(n), if lim { ORANGE } else { ENCRE }, true)
                }
                Ligne::SiTotale => (fmt_q(c.n(&eq, i, c.x_max)), ENCRE2, false),
            };
            let ft = if largeur_texte(&s, fs) > cw - 4.0 {
                ((cw - 4.0) / (s.chars().count() as f32 * 0.57)).max(4.5)
            } else {
                fs
            };
            o.push_str(&cellule(cx, ty, ft, col, gras, &esc(&s)));
        }
    }
    // Quadrillage.
    let mut grille = String::new();
    for (i, &x) in g.cols.iter().enumerate() {
        let y0 = if i >= 3 && i < k + 2 {
            g.y_entete + g.h_entete
        } else if i == 1 || i == 2 {
            g.y_entete
        } else {
            haut
        };
        if i == 2 {
            grille.push_str(&format!(
                r#"<line x1="{x:.2}" y1="{haut:.2}" x2="{x:.2}" y2="{bas:.2}"/>"#
            ));
        } else {
            grille.push_str(&format!(
                r#"<line x1="{x:.2}" y1="{y0:.2}" x2="{x:.2}" y2="{bas:.2}"/>"#
            ));
        }
    }
    grille.push_str(&format!(
        r#"<line x1="{gauche:.2}" y1="{0:.2}" x2="{droite:.2}" y2="{0:.2}"/>"#,
        g.y_entete
    ));
    grille.push_str(&format!(
        r#"<line x1="{gauche:.2}" y1="{0:.2}" x2="{droite:.2}" y2="{0:.2}"/>"#,
        g.y_entete + g.h_entete
    ));
    for &(_, y, _) in g.lignes.iter().skip(1) {
        grille.push_str(&format!(
            r#"<line x1="{gauche:.2}" y1="{y:.2}" x2="{droite:.2}" y2="{y:.2}"/>"#
        ));
    }
    o.push_str(&format!(
        r#"<g stroke="{TRAIT}" stroke-width="1">{grille}</g>"#
    ));
    o.push_str(&format!(
        r#"<rect x="{gauche:.2}" y="{haut:.2}" width="{:.2}" height="{:.2}" rx="8" fill="none" stroke="{ENCRE2}" stroke-opacity="0.5" stroke-width="1.3"/>"#,
        droite - gauche,
        bas - haut
    ));
    // Curseur.
    if let Some((x0, x1, py)) = g.piste {
        let px = x0 + (x1 - x0) * fini(p.x_frac).clamp(0.0, 1.0);
        if x0 > g.cols[0] + fs * 2.0 {
            o.push_str(&texte(
                g.cols[0] + fs * 0.5,
                py + fs * 0.35,
                fs * 0.9,
                CIEL,
                "start",
                true,
                "Avancement x",
            ));
        } else {
            o.push_str(&texte(
                g.cols[0] + fs * 0.5,
                py - fs * 1.1,
                fs * 0.9,
                CIEL,
                "start",
                true,
                "Avancement x",
            ));
        }
        o.push_str(&format!(r#"<line x1="{x0:.2}" y1="{py:.2}" x2="{x1:.2}" y2="{py:.2}" stroke="{TRAIT}" stroke-width="4" stroke-linecap="round"/>"#));
        o.push_str(&format!(r#"<line x1="{x0:.2}" y1="{py:.2}" x2="{px:.2}" y2="{py:.2}" stroke="{CIEL}" stroke-width="4" stroke-linecap="round"/>"#));
        o.push_str(&texte(
            x0,
            py + fs * 1.5,
            fs * 0.75,
            ENCRE2,
            "middle",
            false,
            "0",
        ));
        o.push_str(&cellule(
            x1,
            py + fs * 1.5,
            fs * 0.75,
            ENCRE2,
            false,
            &format!("x{} = {}", sub("max", fs * 0.75), esc(&fmt_q(c.x_max))),
        ));
        o.push_str(&format!(r##"<circle cx="{px:.2}" cy="{py:.2}" r="{:.2}" fill="#FFFFFF" stroke="{CIEL}" stroke-width="2.2"/>"##, fs * 0.6));
    }
    // Résultats.
    for (i, (s, col, gras)) in g.res.iter().enumerate() {
        o.push_str(&format!(
            r#"<text x="{m:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{col}"{}>{s}</text>"#,
            g.y_res + i as f32 * fs * 1.7,
            if *gras { fs * 1.05 } else { fs * 0.95 },
            if *gras { r#" font-weight="bold""# } else { "" }
        ));
    }
    if let Some(r) = g.graphe {
        dessiner_graphe(&mut o, p, &r, fs, &eq, &c);
    }
    o
}

fn graduation(max: f64) -> f64 {
    let brut = max / 5.0;
    if brut <= 0.0 || !brut.is_finite() {
        return 1.0;
    }
    let p = 10f64.powf(brut.log10().floor());
    let r = brut / p;
    p * if r < 1.5 {
        1.0
    } else if r < 3.5 {
        2.0
    } else if r < 7.5 {
        5.0
    } else {
        10.0
    }
}

fn dessiner_graphe(o: &mut String, p: &Props, r: &R, fs: f32, eq: &Equation, c: &Calcul) {
    let (x0, x1, y0, y1, nmax) = repere(r, fs, eq, c);
    let xmax = if c.x_max > 0.0 { c.x_max } else { 1.0 };
    let px = |x: f64| x0 + (x1 - x0) * (x / xmax) as f32;
    let py = |n: f64| y0 - (y0 - y1) * (n / nmax) as f32;
    o.push_str(&format!(
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="8" fill="#FCFBF9" stroke="{TRAIT}"/>"##,
        r.x, r.y, r.w, r.h
    ));
    // Graduations.
    let pas_n = graduation(nmax);
    let mut v = 0.0;
    while v <= nmax * 1.0001 {
        let y = py(v);
        o.push_str(&format!(r#"<line x1="{x0:.2}" y1="{y:.2}" x2="{x1:.2}" y2="{y:.2}" stroke="{TRAIT}" stroke-width="0.8"/>"#));
        o.push_str(&texte(
            x0 - fs * 0.4,
            y + fs * 0.3,
            fs * 0.75,
            ENCRE2,
            "end",
            false,
            &nombre(v, 3),
        ));
        v += pas_n;
    }
    let pas_x = graduation(xmax);
    let mut v = 0.0;
    while v <= xmax * 1.0001 {
        let x = px(v);
        o.push_str(&format!(r#"<line x1="{x:.2}" y1="{y0:.2}" x2="{x:.2}" y2="{:.2}" stroke="{ENCRE2}" stroke-width="1"/>"#, y0 + 3.0));
        o.push_str(&texte(
            x,
            y0 + fs * 1.2,
            fs * 0.75,
            ENCRE2,
            "middle",
            false,
            &nombre(v, 3),
        ));
        v += pas_x;
    }
    o.push_str(&format!(
        r#"<path d="M{x0:.2},{y1:.2} L{x0:.2},{y0:.2} L{x1:.2},{y0:.2}" fill="none" stroke="{ENCRE}" stroke-width="1.3"/>"#
    ));
    o.push_str(&texte(
        x0,
        y1 - fs * 0.35,
        fs * 0.8,
        ENCRE2,
        "middle",
        true,
        "n (mol)",
    ));
    o.push_str(&texte(
        x1,
        y0 + fs * 2.2,
        fs * 0.8,
        ENCRE2,
        "end",
        true,
        "x (mol)",
    ));
    // Droites n = f(x).
    let mut etiquettes: Vec<(f32, usize)> = Vec::new();
    for (i, _) in eq.especes.iter().enumerate() {
        let col = PALETTE[i % PALETTE.len()];
        let (ya, yb) = (py(c.n(eq, i, 0.0)), py(c.n(eq, i, c.x_max)));
        o.push_str(&format!(r#"<line x1="{x0:.2}" y1="{ya:.2}" x2="{x1:.2}" y2="{yb:.2}" stroke="{col}" stroke-width="2.2" stroke-linecap="round"/>"#));
        etiquettes.push((yb, i));
    }
    etiquettes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut der = f32::NEG_INFINITY;
    for (y, i) in etiquettes {
        let y = y.max(der + fs * 1.1);
        der = y;
        let col = PALETTE[i % PALETTE.len()];
        o.push_str(&format!(
            r#"<text x="{:.2}" y="{:.2}" font-family="{POLICE}" font-size="{fs:.2}" fill="{col}" font-weight="bold">{}</text>"#,
            x1 + fs * 0.4,
            y + fs * 0.35,
            esp_svg(&eq.especes[i], fs)
        ));
    }
    // Trait de l'avancement courant.
    if p.curseur {
        let xc = x_courant(p, c);
        let x = px(xc);
        o.push_str(&format!(r#"<line x1="{x:.2}" y1="{y1:.2}" x2="{x:.2}" y2="{y0:.2}" stroke="{CIEL}" stroke-width="1.4" stroke-dasharray="4 3"/>"#));
        for i in 0..eq.especes.len() {
            let col = PALETTE[i % PALETTE.len()];
            o.push_str(&format!(r##"<circle cx="{x:.2}" cy="{:.2}" r="{:.2}" fill="#FFFFFF" stroke="{col}" stroke-width="1.8"/>"##, py(c.n(eq, i, xc)), fs * 0.32));
        }
        o.push_str(&format!(r##"<circle cx="{x:.2}" cy="{y0:.2}" r="{:.2}" fill="#FFFFFF" stroke="{CIEL}" stroke-width="2.2"/>"##, fs * 0.55));
    }
}

// ─────────────────────────────── Manipulation directe ───────────────────────────────

fn prepare(p: &Props, w: f32) -> Option<(Equation, Calcul, Geo)> {
    let eq = analyser(&p.equation).ok()?;
    let c = calculer(p, &eq);
    let g = geo(p, sain(w, 400.0), &eq, &c);
    Some((eq, c, g))
}

/// Les deux pistes manipulables (curseur sous le tableau et axe du graphique) : (x0, x1, y).
fn pistes(p: &Props, w: f32) -> Vec<(usize, f32, f32, f32)> {
    let Some((eq, c, g)) = prepare(p, w) else {
        return Vec::new();
    };
    let mut v = Vec::new();
    if !p.curseur {
        return v;
    }
    if let Some((x0, x1, y)) = g.piste {
        v.push((0, x0, x1, y));
    }
    if let Some(r) = g.graphe {
        let (x0, x1, y0, _, _) = repere(&r, g.fs, &eq, &c);
        v.push((1, x0, x1, y0));
    }
    v
}

impl super::Vivant for Props {
    fn poignees(&self, w: f32, _h: f32) -> Vec<Poignee> {
        let t = fini(self.x_frac).clamp(0.0, 1.0);
        pistes(self, w)
            .into_iter()
            .map(|(id, x0, x1, y)| {
                Poignee::new(
                    id,
                    x0 + (x1 - x0) * t,
                    y,
                    FormePoignee::Horizontal,
                    "Faire varier l'avancement x",
                )
            })
            .collect()
    }

    fn deplacer(&mut self, id: usize, x: f32, _y: f32, w: f32, _h: f32) -> bool {
        let Some(&(_, x0, x1, _)) = pistes(self, w).iter().find(|p| p.0 == id) else {
            return false;
        };
        let t = if x1 > x0 {
            ((fini(x) - x0) / (x1 - x0)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if (t - self.x_frac).abs() < 1e-6 {
            return false;
        }
        self.x_frac = t;
        true
    }

    fn cliquer(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        // Un clic sur une piste y place le curseur.
        let fs = taille(sain(w, 400.0));
        let p = pistes(self, w)
            .into_iter()
            .find(|&(_, x0, x1, py)| x >= x0 - fs && x <= x1 + fs && (y - py).abs() <= fs);
        match p {
            Some((id, ..)) => self.deplacer(id, x, y, w, h),
            None => false,
        }
    }

    fn survol(&self, x: f32, y: f32, w: f32, _h: f32) -> Option<String> {
        let (eq, c, g) = prepare(self, w)?;
        if self.curseur {
            for (_, x0, x1, py) in pistes(self, w) {
                if x >= x0 - g.fs && x <= x1 + g.fs && (y - py).abs() <= g.fs {
                    return Some(format!(
                        "Avancement x = {} mol : cliquer ou glisser",
                        fmt_q(x_courant(self, &c))
                    ));
                }
            }
        }
        let k = eq.especes.len();
        let i = (0..k).find(|&i| x >= g.cols[i + 2] && x < g.cols[i + 3])?;
        let e = &eq.especes[i];
        let &(t, _, _) = g.lignes.iter().find(|l| y >= l.1 && y < l.1 + l.2)?;
        let n = |x: f64| fmt_q(c.n(&eq, i, x));
        Some(match t {
            Ligne::Initial => format!("n({}) initiale = {} mol", e.formule, n(0.0)),
            Ligne::EnCours => format!(
                "n({}) = {} (mol)",
                e.formule,
                expression(c.n0[i], e.coef, e.reactif)
            ),
            Ligne::Intermediaire => format!(
                "n({}) = {} mol pour x = {} mol",
                e.formule,
                n(x_courant(self, &c)),
                fmt_q(x_courant(self, &c))
            ),
            Ligne::Final | Ligne::SiTotale => {
                let xf = if t == Ligne::Final { c.x_fin } else { c.x_max };
                if self.totale && c.limitants.contains(&i) && t == Ligne::Final {
                    format!("{} : réactif limitant, entièrement consommé", e.formule)
                } else {
                    format!("n({}) finale = {} mol", e.formule, n(xf))
                }
            }
        })
    }
}

// ─────────────────────────────── Panneau ───────────────────────────────

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    use crate::ui::widgets::{chip, section, toggle};
    let mut ch = false;
    section(ui, "Équation");
    ch |= ui
        .add(
            egui::TextEdit::singleline(&mut p.equation)
                .desired_width(260.0)
                .hint_text("2 H2 + O2 -> 2 H2O"),
        )
        .changed();
    ui.horizontal_wrapped(|ui| {
        for (t, e, q) in PRESETS {
            if chip(ui, t, p.equation == *e).clicked() {
                p.equation = e.to_string();
                p.quantites = q.to_vec();
                p.en_masse = false;
                ch = true;
            }
        }
    });
    let eq = match analyser(&p.equation) {
        Ok(eq) => eq,
        Err(e) => {
            ui.colored_label(egui::Color32::from_rgb(0xD9, 0x3A, 0x3F), e);
            return ch;
        }
    };
    if p.quantites.len() != eq.especes.len() {
        p.quantites.resize(eq.especes.len(), 0.0);
        ch = true;
    }
    let d = defauts_equilibrage(&eq);
    if !d.is_empty() {
        ui.colored_label(
            egui::Color32::from_rgb(0xD9, 0x3A, 0x3F),
            format!("Non équilibrée : {}", d.join(" ; ")),
        );
    }
    section(ui, "État initial");
    ch |= toggle(ui, &mut p.en_masse, "Saisir des masses (g)").changed();
    let unite = if p.en_masse { " g" } else { " mol" };
    for (i, e) in eq.especes.iter().enumerate() {
        let lib = format!("{} {}", if p.en_masse { "m" } else { "n" }, e.formule);
        ch |= champ(ui, &lib, &mut p.quantites[i], 0.0, 1.0e4, unite);
        if p.en_masse {
            if let Ok(m) = masse_molaire(&e.formule) {
                ui.label(egui::RichText::new(format!("   M = {} g/mol", nombre(m, 2))).size(11.0));
            }
        }
    }
    section(ui, "Réaction");
    let mut non_totale = !p.totale;
    if toggle(ui, &mut non_totale, "Réaction non totale").changed() {
        p.totale = !non_totale;
        if non_totale && p.x_f <= 0.0 {
            p.x_f = (calculer(p, &eq).x_max * 0.6) as f32;
        }
        ch = true;
    }
    if !p.totale {
        let xm = calculer(p, &eq).x_max as f32;
        ch |= champ(ui, "x_f", &mut p.x_f, 0.0, xm.max(0.0), " mol");
    }
    section(ui, "Affichage");
    ch |= toggle(ui, &mut p.curseur, "Curseur et état intermédiaire").changed();
    if p.curseur {
        ch |= ui
            .add(egui::Slider::new(&mut p.x_frac, 0.0..=1.0).text("x / x_max"))
            .changed();
    }
    ch |= toggle(ui, &mut p.graphique, "Graphique n = f(x)").changed();
    ch
}

const PRESETS: &[(&str, &str, &[f32])] = &[
    ("Synthèse de l'eau", "2 H2 + O2 -> 2 H2O", &[3.0, 1.0, 0.0]),
    (
        "Combustion du méthane",
        "CH4 + 2 O2 -> CO2 + 2 H2O",
        &[1.0, 3.0, 0.0, 0.0],
    ),
    (
        "Fer et dioxygène",
        "4 Fe + 3 O2 -> 2 Fe2O3",
        &[0.4, 0.2, 0.0],
    ),
    (
        "Précipitation",
        "Cu^2+ + 2 HO- -> Cu(OH)2(s)",
        &[0.02, 0.05, 0.0],
    ),
];

pub fn exemples() -> Vec<Exemple<Props>> {
    vec![
        exemple(
            "Synthèse de l'eau",
            "2 H2 + O2 : le dioxygène est limitant",
            Props::default(),
        ),
        exemple(
            "Combustion du méthane",
            "Avec le graphique n = f(x)",
            Props {
                equation: "CH4 + 2 O2 -> CO2 + 2 H2O".into(),
                quantites: vec![1.0, 3.0, 0.0, 0.0],
                graphique: true,
                x_frac: 0.4,
                ..Props::default()
            },
        ),
        exemple(
            "Mélange stœchiométrique",
            "Tous les réactifs sont épuisés ensemble",
            Props {
                equation: "N2 + 3 H2 -> 2 NH3".into(),
                quantites: vec![2.0, 6.0, 0.0],
                curseur: false,
                ..Props::default()
            },
        ),
        exemple(
            "À partir des masses",
            "Masses en g converties en mol",
            Props {
                equation: "4 Al + 3 O2 -> 2 Al2O3".into(),
                quantites: vec![5.4, 6.4, 0.0],
                en_masse: true,
                curseur: false,
                ..Props::default()
            },
        ),
        exemple(
            "Réaction non totale",
            "Estérification : taux d'avancement final τ",
            Props {
                equation: "C2H4O2 + C2H6O -> C4H8O2 + H2O".into(),
                quantites: vec![1.0, 1.0, 0.0, 0.0],
                totale: false,
                x_f: 0.67,
                graphique: true,
                curseur: false,
                ..Props::default()
            },
        ),
        exemple(
            "Précipitation d'ions",
            "Ions cuivre(II) et hydroxyde",
            Props {
                equation: "Cu^2+ + 2 HO- -> Cu(OH)2(s)".into(),
                quantites: vec![0.02, 0.05, 0.0],
                ..Props::default()
            },
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::Vivant;
    use super::*;

    fn tab(e: &str, q: &[f32]) -> (Props, Equation, Calcul) {
        let p = Props {
            equation: e.into(),
            quantites: q.to_vec(),
            ..Props::default()
        };
        let eq = analyser(&p.equation).unwrap();
        let c = calculer(&p, &eq);
        (p, eq, c)
    }

    #[test]
    fn synthese_de_l_eau() {
        let (_, eq, c) = tab("2 H2 + O2 -> 2 H2O", &[3.0, 1.0, 0.0]);
        assert_eq!(eq.especes.len(), 3);
        assert!((c.x_max - 1.0).abs() < 1e-12);
        assert_eq!(c.limitants, vec![1]);
        assert!(!c.stoechiometrique);
        assert!((c.n(&eq, 0, c.x_max) - 1.0).abs() < 1e-12);
        assert_eq!(c.n(&eq, 1, c.x_max), 0.0);
        assert!((c.n(&eq, 2, c.x_max) - 2.0).abs() < 1e-12);
        assert!(defauts_equilibrage(&eq).is_empty());
        assert_eq!(expression(3.0, 2.0, true), "3,0 − 2x");
        assert_eq!(expression(0.0, 2.0, false), "2x");
        assert_eq!(expression(1.0, 1.0, true), "1,0 − x");
    }

    #[test]
    fn non_equilibree() {
        let eq = analyser("H2 + O2 -> H2O").unwrap();
        let d = defauts_equilibrage(&eq);
        assert!(d.iter().any(|x| x.starts_with("O")), "{d:?}");
        assert!(defauts_equilibrage(&analyser("CH4 + 2 O2 -> CO2 + 2 H2O").unwrap()).is_empty());
        // Charges.
        let eq = analyser("Cu^2+ + 2 HO- -> Cu(OH)2(s)").unwrap();
        assert_eq!(eq.especes[0].charge, 2);
        assert_eq!(eq.especes[1].charge, -1);
        assert_eq!(eq.especes[2].etat.as_deref(), Some("s"));
        assert!(defauts_equilibrage(&eq).is_empty());
        let eq = analyser("Cu^2+ + HO- -> Cu(OH)2").unwrap();
        assert!(!defauts_equilibrage(&eq).is_empty());
        let eq = analyser("Fe^3+ + 3 HO- -> Fe(OH)3").unwrap();
        assert_eq!(eq.especes.len(), 3);
        assert!(defauts_equilibrage(&eq).is_empty());
    }

    #[test]
    fn lecture() {
        let eq = analyser("2H2+O2->2H2O").unwrap();
        assert_eq!(eq.especes.len(), 3);
        assert_eq!(eq.especes[0].coef, 2.0);
        assert_eq!(eq.nb_reactifs(), 2);
        let eq = analyser("Na+ + Cl- → NaCl").unwrap();
        assert_eq!(eq.especes.len(), 3);
        assert_eq!(eq.especes[0].formule, "Na+");
        let eq = analyser("1/2 O2 + H2 -> H2O").unwrap();
        assert!((eq.especes[0].coef - 0.5).abs() < 1e-12);
        assert!(analyser("H2 + O2").is_err());
        assert!(analyser("").is_err());
        assert!(analyser("H2 + -> H2O").is_err());
        assert!(analyser("2 -> H2O").is_err());
    }

    #[test]
    fn stoechiometrie_masses_et_taux() {
        let (_, _, c) = tab("N2 + 3 H2 -> 2 NH3", &[2.0, 6.0, 0.0]);
        assert!(c.stoechiometrique);
        assert!((c.x_max - 2.0).abs() < 1e-12);
        let p = Props {
            equation: "4 Al + 3 O2 -> 2 Al2O3".into(),
            quantites: vec![5.4, 6.4, 0.0],
            en_masse: true,
            ..Props::default()
        };
        let eq = analyser(&p.equation).unwrap();
        let c = calculer(&p, &eq);
        assert!((c.n0[0] - 0.2001).abs() < 1e-3);
        assert!((c.n0[1] - 0.2).abs() < 1e-3);
        assert!((c.x_max - 0.05).abs() < 1e-3);
        assert_eq!(c.limitants, vec![0]);
        let p = Props {
            totale: false,
            x_f: 0.5,
            ..Props::default()
        };
        let eq = analyser(&p.equation).unwrap();
        let c = calculer(&p, &eq);
        assert!((c.taux.unwrap() - 0.5).abs() < 1e-9);
        // x_f trop grand : borné à x_max.
        let p = Props {
            totale: false,
            x_f: 9.0,
            ..Props::default()
        };
        let c = calculer(&p, &eq);
        assert!((c.x_fin - 1.0).abs() < 1e-9);
        // Quantités nulles et coefficient nul : pas de NaN.
        let (_, _, c) = tab("0 H2 + O2 -> H2O", &[0.0, 0.0, 0.0]);
        assert_eq!(c.x_max, 0.0);
        let (_, _, c) = tab("0 H2 -> 0 H2O", &[1.0, 0.0]);
        assert_eq!(c.x_max, 0.0);
    }

    #[test]
    fn format_des_quantites() {
        assert_eq!(fmt_q(3.0), "3,0");
        assert_eq!(fmt_q(0.25), "0,25");
        assert_eq!(fmt_q(12.5), "12,5");
        assert_eq!(fmt_q(0.0), "0");
        assert_eq!(fmt_q(1.0 / 3.0), "0,333");
        assert_eq!(fmt_q(-1.0), "−1,0");
    }

    #[test]
    fn dessins_valides() {
        let mut tous: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        tous.push(Props::default());
        tous.push(Props {
            equation: "n'importe quoi".into(),
            ..Props::default()
        });
        tous.push(Props {
            equation: String::new(),
            ..Props::default()
        });
        tous.push(Props {
            equation: "Xx + Yy -> XxYy".into(),
            quantites: vec![],
            graphique: true,
            ..Props::default()
        });
        tous.push(Props {
            quantites: vec![0.0, 0.0, 0.0],
            graphique: true,
            ..Props::default()
        });
        tous.push(Props {
            quantites: vec![f32::NAN, f32::INFINITY],
            x_frac: f32::NAN,
            graphique: true,
            ..Props::default()
        });
        tous.push(Props {
            equation: "0 H2 -> 0 H2O".into(),
            graphique: true,
            en_masse: true,
            ..Props::default()
        });
        tous.push(Props {
            equation: "2 KMnO4 + 5 H2C2O4 + 3 H2SO4 -> K2SO4 + 2 MnSO4 + 10 CO2 + 8 H2O".into(),
            quantites: vec![0.1, 0.2, 1.0],
            graphique: true,
            totale: false,
            x_f: 0.01,
            ..Props::default()
        });
        for p in tous {
            for w in [180.0, 320.0, 520.0, 900.0] {
                let h = hauteur(&p, w);
                assert!(h.is_finite() && h > 0.0);
                verifier_svg(&svg(&p, w, h), w, h);
            }
        }
    }

    #[test]
    fn curseur_vivant() {
        let w = 600.0;
        let mut p = Props {
            graphique: true,
            ..Props::default()
        };
        let h = hauteur(&p, w);
        let ps = p.poignees(w, h);
        assert_eq!(ps.len(), 2);
        assert!(ps.iter().all(|q| q.forme == FormePoignee::Horizontal));
        let (_, x0, x1, y) = pistes(&p, w)[0];
        assert!(p.deplacer(0, x0 + (x1 - x0) * 0.25, y, w, h));
        assert!((p.x_frac - 0.25).abs() < 1e-4);
        let eq = analyser(&p.equation).unwrap();
        let c = calculer(&p, &eq);
        // x = 0,25 mol : H2 = 2,5 ; O2 = 0,75 ; H2O = 0,5.
        let x = x_courant(&p, &c);
        assert!((c.n(&eq, 0, x) - 2.5).abs() < 1e-3);
        assert!((c.n(&eq, 1, x) - 0.75).abs() < 1e-3);
        assert!(svg(&p, w, h).contains("ntermédiaire"));
        // Au-delà de la piste : borné à x_max.
        assert!(p.deplacer(1, 1.0e6, 0.0, w, h));
        assert_eq!(p.x_frac, 1.0);
        assert!(!p.deplacer(1, 1.0e6, 0.0, w, h));
        assert!(!p.deplacer(7, 0.0, 0.0, w, h));
        // Clic sur la piste.
        assert!(p.cliquer(x0, y, w, h));
        assert_eq!(p.x_frac, 0.0);
        assert!(p.survol(x0, y, w, h).unwrap().contains("Avancement"));
        // Survol d'une cellule de la ligne finale du réactif limitant.
        let g = geo(&p, w, &eq, &calculer(&p, &eq));
        let fin = g.lignes.iter().find(|l| l.0 == Ligne::Final).unwrap();
        let s = p
            .survol((g.cols[3] + g.cols[4]) / 2.0, fin.1 + 2.0, w, h)
            .unwrap();
        assert!(s.contains("limitant"), "{s}");
        // Sans curseur : aucune poignée.
        let p = Props {
            curseur: false,
            ..Props::default()
        };
        assert!(p.poignees(w, h).is_empty());
    }
}
