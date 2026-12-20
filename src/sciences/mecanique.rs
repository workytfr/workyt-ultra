//! Mécanique : bilan des forces (avec diagramme objet-interaction), chronophotographie,
//! chute libre et tir parabolique (avec énergies), plan incliné.
//!
//! L'outil est « vivant » : on tire la pointe des forces (la somme se recalcule), le vecteur
//! vitesse initiale du tir (la trajectoire suit), le sommet du plan incliné ; un clic sur un
//! point de la chronophotographie y affiche le vecteur vitesse.

use super::*;
use crate::ui::widgets::{chip, section, toggle};

/// Couleurs des forces, dans l'ordre.
const COULEURS: [&str; 7] = [ORANGE, CIEL, VERT, VIOLET, ROUGE, "#C98A00", "#1F9E9A"];
const FOND: &str = "#FBF9F6";
const GRILLE: &str = "#EFEBE5";

// ─────────────────────────────── Paramètres ───────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    #[default]
    Forces,
    Chrono,
    Tir,
    Plan,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Objet {
    #[default]
    Bloc,
    Balle,
    Personnage,
}

/// Point d'application d'une force sur l'objet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PointApp {
    #[default]
    Centre,
    Bas,
    Haut,
    Gauche,
    Droite,
}

impl PointApp {
    const TOUS: [PointApp; 5] = [
        PointApp::Centre,
        PointApp::Bas,
        PointApp::Haut,
        PointApp::Gauche,
        PointApp::Droite,
    ];
    fn libelle(self) -> &'static str {
        match self {
            PointApp::Centre => "centre de gravité G",
            PointApp::Bas => "contact en bas",
            PointApp::Haut => "en haut",
            PointApp::Gauche => "à gauche",
            PointApp::Droite => "à droite",
        }
    }
}

/// Une force : nom (`R_N` donne R indice N), acteur, direction en degrés (0 = vers la droite,
/// 90 = vers le haut) et valeur en newtons.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Force {
    pub nom: String,
    pub acteur: String,
    pub contact: bool,
    pub point: PointApp,
    pub angle: f32,
    pub intensite: f32,
}

impl Default for Force {
    fn default() -> Self {
        Force {
            nom: "F".into(),
            acteur: "Main".into(),
            contact: true,
            point: PointApp::Droite,
            angle: 0.0,
            intensite: 5.0,
        }
    }
}

fn force(
    nom: &str,
    acteur: &str,
    contact: bool,
    point: PointApp,
    angle: f32,
    intensite: f32,
) -> Force {
    Force {
        nom: nom.into(),
        acteur: acteur.into(),
        contact,
        point,
        angle,
        intensite,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mouvement {
    #[default]
    Uniforme,
    Accelere,
    Ralenti,
    Circulaire,
    Parabolique,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub mode: Mode,
    pub titre: String,
    // Bilan des forces
    pub objet: Objet,
    pub systeme: String,
    pub sol: bool,
    pub forces: Vec<Force>,
    /// Échelle : newtons représentés par 1 cm de la figure.
    pub echelle: f32,
    pub resultante: bool,
    pub doi: bool,
    pub legende: bool,
    // Chronophotographie
    pub mouvement: Mouvement,
    pub points: u32,
    /// Durée entre deux positions (s).
    pub tau: f32,
    /// Vitesse (initiale) en m/s.
    pub vitesse: f32,
    pub acceleration: f32,
    pub rayon: f32,
    pub angle_chrono: f32,
    /// Points où le vecteur vitesse est affiché (clic sur la fiche).
    pub vitesses: Vec<u32>,
    pub toutes_vitesses: bool,
    // Chute libre / tir
    pub v0: f32,
    pub alpha: f32,
    pub h0: f32,
    pub g: f32,
    pub positions: u32,
    /// Échelle des vitesses : m/s représentés par 1 cm.
    pub echelle_v: f32,
    pub vecteurs_vitesse: bool,
    pub energie: bool,
    pub masse: f32,
    // Plan incliné
    pub angle_plan: f32,
    pub masse_plan: f32,
    pub frottements: bool,
    pub decomposer: bool,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            mode: Mode::Forces,
            titre: String::new(),
            objet: Objet::Bloc,
            systeme: "le livre".into(),
            sol: true,
            forces: vec![
                force("P", "Terre", false, PointApp::Centre, 270.0, 9.81),
                force("R", "Table", true, PointApp::Bas, 90.0, 9.81),
            ],
            echelle: 5.0,
            resultante: true,
            doi: true,
            legende: true,
            mouvement: Mouvement::Uniforme,
            points: 10,
            tau: 0.04,
            vitesse: 1.5,
            acceleration: 4.0,
            rayon: 0.2,
            angle_chrono: 50.0,
            vitesses: vec![4],
            toutes_vitesses: false,
            v0: 12.0,
            alpha: 45.0,
            h0: 0.0,
            g: 9.81,
            positions: 8,
            echelle_v: 5.0,
            vecteurs_vitesse: true,
            energie: false,
            masse: 0.5,
            angle_plan: 30.0,
            masse_plan: 2.0,
            frottements: true,
            decomposer: true,
        }
    }
}

/// Un nombre fini ramené dans `[a, b]`, sinon `d`.
fn cl(v: f32, a: f32, b: f32, d: f32) -> f32 {
    if v.is_finite() {
        v.clamp(a, b)
    } else {
        d
    }
}

impl Props {
    fn ech(&self) -> f32 {
        cl(self.echelle, 0.01, 1.0e6, 5.0)
    }
    fn gr(&self) -> f32 {
        cl(self.g, 0.1, 100.0, 9.81)
    }
    fn n_points(&self) -> usize {
        self.points.clamp(3, 30) as usize
    }
    fn tau_s(&self) -> f64 {
        cl(self.tau, 0.001, 10.0, 0.04) as f64
    }
    fn v0c(&self) -> f32 {
        cl(self.v0, 0.0, 100.0, 12.0)
    }
    fn alphac(&self) -> f32 {
        cl(self.alpha, -80.0, 90.0, 45.0)
    }
    fn h0c(&self) -> f32 {
        cl(self.h0, 0.0, 5000.0, 0.0)
    }
    fn ech_v(&self) -> f32 {
        cl(self.echelle_v, 0.01, 1.0e4, 5.0)
    }
    fn angle_planc(&self) -> f32 {
        cl(self.angle_plan, 0.0, 60.0, 30.0)
    }
    fn masse_planc(&self) -> f32 {
        cl(self.masse_plan, 0.01, 1.0e5, 2.0)
    }
    fn systeme_nom(&self) -> String {
        let s = self.systeme.trim();
        if s.is_empty() {
            "le système".into()
        } else {
            s.into()
        }
    }
}

fn f_int(f: &Force) -> f32 {
    cl(f.intensite, 0.0, 1.0e7, 1.0)
}

fn norm360(a: f32) -> f32 {
    let r = fini(a) % 360.0;
    if r < 0.0 {
        r + 360.0
    } else {
        r
    }
}

fn couleur(i: usize) -> &'static str {
    COULEURS[i % COULEURS.len()]
}

// ─────────────────────────────── Aides de dessin ───────────────────────────────

fn c(v: f32) -> String {
    format!("{:.2}", fini(v))
}

/// Largeur approchée d'un texte (sans le balisage `_{}` / `^{}`).
fn larg(s: &str, t: f32) -> f32 {
    visible(s).chars().count() as f32 * t * 0.56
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

fn titre_svg(x: f32, y: f32, t: f32, s: &str) -> String {
    format!(
        r#"<text x="{}" y="{}" font-family="{TITRES}" font-size="{}" font-weight="bold" fill="{ENCRE}">{}</text>"#,
        c(x),
        c(y),
        c(t),
        esc(s)
    )
}

/// Découpe un texte en lignes d'au plus `w` pixels.
fn couper(s: &str, w: f32, t: f32) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut cur = String::new();
    for mot in s.split_whitespace() {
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

/// Une flèche de `(x1, y1)` vers `(x2, y2)`.
fn fleche(x1: f32, y1: f32, x2: f32, y2: f32, couleur: &str, ep: f32, tirets: bool) -> String {
    let (dx, dy) = (x2 - x1, y2 - y1);
    let l = (dx * dx + dy * dy).sqrt();
    if !(l > 0.8) {
        return format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="{couleur}"/>"#,
            c(x1),
            c(y1),
            c(ep * 1.3)
        );
    }
    let (ux, uy) = (dx / l, dy / l);
    let hs = (ep * 3.2 + 4.0).min(l * 0.55);
    let hw = hs * 0.45;
    let (bx, by) = (x2 - ux * hs, y2 - uy * hs);
    let (lx, ly) = (x2 - ux * hs * 0.8, y2 - uy * hs * 0.8);
    let dash = if tirets {
        r#" stroke-dasharray="5 3.5""#
    } else {
        ""
    };
    format!(
        r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{couleur}" stroke-width="{}" stroke-linecap="round"{dash}/><path d="M{} {} L{} {} L{} {} Z" fill="{couleur}" stroke="{couleur}" stroke-width="0.8" stroke-linejoin="round"/>"#,
        c(x1),
        c(y1),
        c(lx),
        c(ly),
        c(ep),
        c(x2),
        c(y2),
        c(bx - uy * hw),
        c(by + ux * hw),
        c(bx + uy * hw),
        c(by - ux * hw)
    )
}

/// Nom de vecteur avec la flèche au-dessus (`R_N` : R indice N). Renvoie le SVG et sa largeur.
fn vecteur(x: f32, y: f32, t: f32, couleur: &str, ancre: &str, nom: &str) -> (String, f32) {
    let (base, ind) = match nom.split_once('_') {
        Some((b, i)) => (b, i),
        None => (nom, ""),
    };
    let wb = base.chars().count().max(1) as f32 * t * 0.64;
    let wi = ind.chars().count() as f32 * t * 0.44;
    let wt = wb + wi + t * 0.05;
    let x0 = match ancre {
        "middle" => x - wt / 2.0,
        "end" => x - wt,
        _ => x,
    };
    let ind_svg = if ind.is_empty() {
        String::new()
    } else {
        format!(
            r#"<tspan dy="{}" font-size="{}">{}</tspan>"#,
            c(t * 0.28),
            c(t * 0.68),
            esc(ind)
        )
    };
    let ya = y - t * 0.98;
    let xa1 = x0 + t * 0.06;
    let xa2 = x0 + wt;
    let ph = (t * 0.2).max(2.0);
    let s = format!(
        r#"<text x="{}" y="{}" font-family="{POLICE}" font-size="{}" font-weight="bold" fill="{couleur}">{}{ind_svg}</text><path d="M{} {} L{} {} M{} {} L{} {} L{} {}" fill="none" stroke="{couleur}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"#,
        c(x0),
        c(y),
        c(t),
        esc(base),
        c(xa1),
        c(ya),
        c(xa2),
        c(ya),
        c(xa2 - ph * 1.2),
        c(ya - ph * 0.8),
        c(xa2),
        c(ya),
        c(xa2 - ph * 1.2),
        c(ya + ph * 0.8),
        c((t * 0.08).max(1.0))
    );
    (s, wt)
}

/// 1, 2 ou 5 × 10ⁿ le plus proche.
fn joli(v: f64) -> f64 {
    if !(v.is_finite() && v > 0.0) {
        return 1.0;
    }
    let p = 10f64.powf(v.log10().floor());
    let r = v / p;
    let m = if r < 1.5 {
        1.0
    } else if r < 3.5 {
        2.0
    } else if r < 7.5 {
        5.0
    } else {
        10.0
    };
    m * p
}

/// 1, 2 ou 5 × 10ⁿ immédiatement supérieur ou égal.
fn joli_sup(v: f64) -> f64 {
    if !(v.is_finite() && v > 0.0) {
        return 1.0;
    }
    let p = 10f64.powf(v.log10().floor());
    let r = v / p;
    let m = if r <= 1.0 + 1e-9 {
        1.0
    } else if r <= 2.0 + 1e-9 {
        2.0
    } else if r <= 5.0 + 1e-9 {
        5.0
    } else {
        10.0
    };
    m * p
}

/// Nombre avec `n` chiffres significatifs, à la française.
fn sig(v: f64, n: i32) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    if v.abs() < 1e-12 {
        return "0".into();
    }
    let e = v.abs().log10().floor() as i32;
    let dec = (n - 1 - e).clamp(0, 9) as usize;
    nombre(v, dec)
}

fn longueur(m: f64) -> String {
    if m.abs() < 1.0 {
        format!("{} cm", sig(m * 100.0, 3))
    } else {
        format!("{} m", sig(m, 3))
    }
}

fn duree(s: f64) -> String {
    if s.abs() < 1.0 {
        format!("{} ms", sig(s * 1000.0, 3))
    } else {
        format!("{} s", sig(s, 3))
    }
}

/// Direction et sens d'une force, en mots.
fn direction(a: f32) -> String {
    let a = norm360(a);
    let proche = |x: f32| (a - x).abs() < 0.5;
    if proche(90.0) {
        "verticale, vers le haut".into()
    } else if proche(270.0) {
        "verticale, vers le bas".into()
    } else if proche(0.0) || proche(360.0) {
        "horizontale, vers la droite".into()
    } else if proche(180.0) {
        "horizontale, vers la gauche".into()
    } else {
        let r = a % 180.0;
        let h = if r > 90.0 { 180.0 - r } else { r };
        let v = if a < 180.0 {
            "vers le haut"
        } else {
            "vers le bas"
        };
        let cote = if a < 90.0 || a > 270.0 {
            "à droite"
        } else {
            "à gauche"
        };
        format!(
            "oblique {v} {cote} ({}° avec l'horizontale)",
            nombre(h as f64, 0)
        )
    }
}

// ─────────────────────────────── Mise en page commune ───────────────────────────────

struct Base {
    m: f32,
    fs: f32,
    u: f32,
    top: f32,
}

fn base(p: &Props, w: f32) -> Base {
    let w = sain(w, 400.0);
    let m = (w * 0.035).clamp(8.0, 18.0);
    let fs = (w / 46.0).clamp(9.0, 13.0);
    let u = (w / 22.0).clamp(14.0, 38.0);
    let top = if p.titre.trim().is_empty() {
        m
    } else {
        m + fs * 2.3
    };
    Base { m, fs, u, top }
}

fn entete(p: &Props, w: f32, h: f32, b: &Base) -> String {
    let mut s = carte(w, h);
    if !p.titre.trim().is_empty() {
        s += &titre_svg(b.m + 2.0, b.m + b.fs * 1.4, b.fs * 1.35, p.titre.trim());
    }
    s
}

/// Une ligne de légende ou de calcul.
enum Ligne {
    Titre(String),
    Vect {
        nom: String,
        couleur: &'static str,
        valeur: String,
        tirets: bool,
    },
    Detail(String),
    Texte {
        s: String,
        couleur: &'static str,
        gras: bool,
    },
    Somme {
        egal: bool,
        valeur: String,
    },
}

fn lh(fs: f32) -> f32 {
    fs * 1.6
}

fn pousser_texte(v: &mut Vec<Ligne>, s: &str, w: f32, fs: f32, couleur: &'static str, gras: bool) {
    for l in couper(s, w, fs * 0.92) {
        v.push(Ligne::Texte {
            s: l,
            couleur,
            gras,
        });
    }
}

fn rendre_lignes(lignes: &[Ligne], x: f32, y: f32, fs: f32) -> String {
    let mut s = String::new();
    for (k, li) in lignes.iter().enumerate() {
        let by = y + (k as f32 + 0.78) * lh(fs);
        match li {
            Ligne::Titre(t) => {
                s += &format!(
                    r#"<text x="{}" y="{}" font-family="{TITRES}" font-size="{}" font-weight="bold" fill="{ENCRE}">{}</text>"#,
                    c(x),
                    c(by),
                    c(fs * 1.05),
                    esc(t)
                )
            }
            Ligne::Vect {
                nom,
                couleur,
                valeur,
                tirets,
            } => {
                s += &fleche(
                    x,
                    by - fs * 0.36,
                    x + fs * 1.8,
                    by - fs * 0.36,
                    couleur,
                    (fs * 0.17).max(1.5),
                    *tirets,
                );
                let (v, lw) = vecteur(x + fs * 2.4, by, fs, couleur, "start", nom);
                s += &v;
                s += &texte(
                    x + fs * 2.4 + lw + fs * 0.2,
                    by,
                    fs,
                    ENCRE,
                    "start",
                    false,
                    &format!(" : {valeur}"),
                );
            }
            Ligne::Detail(t) => s += &texte(x + fs * 2.4, by, fs * 0.84, ENCRE2, "start", false, t),
            Ligne::Texte {
                s: t,
                couleur,
                gras,
            } => s += &riche(x, by, fs * 0.92, couleur, "start", *gras, t),
            Ligne::Somme { egal, valeur } => {
                let (v1, w1) = vecteur(x, by, fs, ENCRE, "start", "ΣF");
                s += &v1;
                s += &texte(
                    x + w1 + fs * 0.6,
                    by,
                    fs,
                    ENCRE,
                    "middle",
                    true,
                    if *egal { "=" } else { "≠" },
                );
                let x2 = x + w1 + fs * 1.2;
                let (v2, w2) = vecteur(x2, by, fs, ENCRE, "start", "0");
                s += &v2;
                if !*egal {
                    s += &texte(
                        x2 + w2 + fs * 0.6,
                        by,
                        fs * 0.9,
                        ENCRE2,
                        "start",
                        false,
                        &format!("(valeur : {valeur})"),
                    );
                }
            }
        }
    }
    s
}

fn barre_echelle(x: f32, y: f32, fs: f32, lpx: f32, avant: &str, apres: &str) -> String {
    let mut s = texte(x, y, fs * 0.85, ENCRE2, "start", false, avant);
    let x1 = x + larg(avant, fs * 0.85) + fs * 0.5;
    let x2 = x1 + lpx.max(2.0);
    s += &format!(
        r#"<path d="M{} {} V{} M{} {} H{} M{} {} V{}" stroke="{ENCRE}" stroke-width="1.6" fill="none" stroke-linecap="round"/>"#,
        c(x1),
        c(y - fs * 0.75),
        c(y - fs * 0.05),
        c(x1),
        c(y - fs * 0.4),
        c(x2),
        c(x2),
        c(y - fs * 0.75),
        c(y - fs * 0.05)
    );
    s += &texte(x2 + fs * 0.5, y, fs * 0.85, ENCRE, "start", true, apres);
    s
}

fn hachures_sol(x1: f32, x2: f32, y: f32) -> String {
    let mut d = String::new();
    let mut x = x1 + 4.0;
    while x < x2 {
        d += &format!("M{} {} L{} {} ", c(x), c(y), c(x - 6.0), c(y + 7.0));
        x += 8.0;
    }
    format!(
        r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{ENCRE2}" stroke-width="1.8"/><path d="{d}" stroke="{ENCRE2}" stroke-width="1" opacity="0.6" fill="none"/>"#,
        c(x1),
        c(y),
        c(x2),
        c(y)
    )
}

// ─────────────────────────────── 1. Bilan des forces ───────────────────────────────

struct GeoF {
    b: Base,
    zx: f32,
    zy: f32,
    zw: f32,
    zh: f32,
    cx: f32,
    cy: f32,
    s: f32,
    u: f32,
    rmax: f32,
    pts: Vec<(f32, f32)>,
    pointes: Vec<(f32, f32)>,
    somme: (f32, f32),
    equilibre: bool,
    barre_y: f32,
    col_x: f32,
    col_y: f32,
    lignes: Vec<Ligne>,
    doi: Option<(f32, f32, f32, f32)>,
    h: f32,
}

fn decalage(objet: Objet, pt: PointApp, s: f32) -> (f32, f32) {
    let (hw, haut, bas, ym) = match objet {
        Objet::Bloc => (1.25 * s, 0.9 * s, 0.9 * s, 0.0),
        Objet::Balle => (s, s, s, 0.0),
        Objet::Personnage => (0.9 * s, 1.7 * s, 1.55 * s, -0.2 * s),
    };
    match pt {
        PointApp::Centre => (0.0, 0.0),
        PointApp::Bas => (0.0, bas),
        PointApp::Haut => (0.0, -haut),
        PointApp::Gauche => (-hw, ym),
        PointApp::Droite => (hw, ym),
    }
}

/// Somme vectorielle des forces (x vers la droite, y vers le haut), en newtons.
fn somme_forces(forces: &[Force]) -> (f32, f32) {
    forces.iter().fold((0.0, 0.0), |(sx, sy), f| {
        let a = norm360(f.angle).to_radians();
        (sx + f_int(f) * a.cos(), sy + f_int(f) * a.sin())
    })
}

fn est_equilibre(forces: &[Force]) -> bool {
    let (sx, sy) = somme_forces(forces);
    let imax = forces.iter().map(f_int).fold(0.0, f32::max);
    (sx * sx + sy * sy).sqrt() <= 0.015 * imax + 1e-6
}

fn geo_forces(p: &Props, w: f32) -> GeoF {
    let b = base(p, w);
    let w = sain(w, 400.0);
    let large = w >= 500.0 && (p.legende || p.doi);
    let (zx, zy) = (b.m, b.top);
    let zw = if large {
        (w - 3.0 * b.m) * 0.54
    } else {
        w - 2.0 * b.m
    };
    let zh = if large {
        zw * 0.92
    } else {
        (zw * 0.8).min(440.0)
    };
    let (cx, cy) = (zx + zw / 2.0, zy + zh / 2.0);
    let s = (zw.min(zh) * 0.09).clamp(11.0, 38.0);
    let rmax = (zw.min(zh) / 2.0 - s * 0.6).max(12.0);
    let ech = p.ech();
    let lmax = p.forces.iter().map(|f| f_int(f) / ech).fold(0.0, f32::max);
    let u = if lmax * b.u > rmax { rmax / lmax } else { b.u };
    let mut pts = Vec::new();
    let mut pointes = Vec::new();
    for f in &p.forces {
        let (dx, dy) = decalage(p.objet, f.point, s);
        let (px, py) = (cx + dx, cy + dy);
        let a = norm360(f.angle).to_radians();
        let l = f_int(f) / ech * u;
        pts.push((px, py));
        pointes.push((px + l * a.cos(), py - l * a.sin()));
    }
    let somme = somme_forces(&p.forces);
    let equilibre = est_equilibre(&p.forces);
    let barre_y = zy + zh + b.fs * 1.5;
    let col_x = if large { zx + zw + b.m } else { b.m };
    let col_w = if large {
        w - col_x - b.m
    } else {
        w - 2.0 * b.m
    };
    let col_y = if large { zy } else { barre_y + b.fs * 1.2 };
    let lignes = if p.legende {
        lignes_forces(p, somme, equilibre, col_w, b.fs)
    } else {
        Vec::new()
    };
    let leg_h = lignes.len() as f32 * lh(b.fs);
    let doi = if p.doi {
        let dy = col_y + leg_h + if leg_h > 0.0 { b.fs * 0.8 } else { 0.0 };
        let dh = (col_w * 0.62).clamp(130.0, 240.0);
        Some((col_x, dy, col_w, dh))
    } else {
        None
    };
    let bas_col = doi.map(|d| d.1 + d.3).unwrap_or(col_y + leg_h);
    let h = (barre_y + b.fs * 0.6).max(bas_col) + b.m;
    GeoF {
        b,
        zx,
        zy,
        zw,
        zh,
        cx,
        cy,
        s,
        u,
        rmax,
        pts,
        pointes,
        somme,
        equilibre,
        barre_y,
        col_x,
        col_y,
        lignes,
        doi,
        h,
    }
}

fn lignes_forces(p: &Props, somme: (f32, f32), eq: bool, w: f32, fs: f32) -> Vec<Ligne> {
    let mut v = vec![Ligne::Titre(format!(
        "Forces exercées sur {}",
        p.systeme_nom()
    ))];
    if p.forces.is_empty() {
        pousser_texte(
            &mut v,
            "Aucune force : le système est isolé.",
            w,
            fs,
            ENCRE2,
            false,
        );
    }
    for (i, f) in p.forces.iter().enumerate() {
        v.push(Ligne::Vect {
            nom: nom_force(f),
            couleur: couleur(i),
            valeur: format!("{} N", sig(f_int(f) as f64, 3)),
            tirets: false,
        });
        let acteur = f.acteur.trim();
        let qui = if acteur.is_empty() {
            String::new()
        } else {
            format!(" · exercée par : {acteur}")
        };
        let detail = format!(
            "{} · {}{} ({})",
            direction(f.angle),
            f.point.libelle(),
            qui,
            if f.contact { "contact" } else { "à distance" }
        );
        for l in couper(&detail, w - fs * 2.4, fs * 0.84) {
            v.push(Ligne::Detail(l));
        }
    }
    if p.resultante {
        let n = (somme.0 * somme.0 + somme.1 * somme.1).sqrt();
        v.push(Ligne::Somme {
            egal: eq,
            valeur: format!("{} N", sig(n as f64, 3)),
        });
        let t = if eq {
            "Les forces se compensent. Principe d'inertie : l'objet est immobile ou en mouvement rectiligne uniforme."
        } else {
            "Les forces ne se compensent pas : d'après le principe d'inertie, la vitesse de l'objet varie (en valeur ou en direction)."
        };
        pousser_texte(&mut v, t, w, fs, ENCRE2, false);
    }
    v
}

fn nom_force(f: &Force) -> String {
    let n = f.nom.trim();
    if n.is_empty() {
        "F".into()
    } else {
        n.into()
    }
}

fn objet_svg(objet: Objet, cx: f32, cy: f32, s: f32) -> String {
    match objet {
        Objet::Bloc => format!(
            r##"<defs><linearGradient id="mecanique-bloc" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#F5CC97"/><stop offset="1" stop-color="#DB9852"/></linearGradient></defs><rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="url(#mecanique-bloc)" stroke="#A8692C" stroke-width="1.6"/><line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#FFFFFF" stroke-opacity="0.5" stroke-width="1.5"/>"##,
            c(cx - 1.25 * s),
            c(cy - 0.9 * s),
            c(2.5 * s),
            c(1.8 * s),
            c(s * 0.14),
            c(cx - 1.05 * s),
            c(cy - 0.72 * s),
            c(cx + 1.05 * s),
            c(cy - 0.72 * s)
        ),
        Objet::Balle => format!(
            r##"<defs><radialGradient id="mecanique-balle" cx="0.35" cy="0.3" r="0.75"><stop offset="0" stop-color="#CFE8F8"/><stop offset="1" stop-color="{CIEL}"/></radialGradient></defs><circle cx="{}" cy="{}" r="{}" fill="url(#mecanique-balle)" stroke="#2C6E99" stroke-width="1.6"/><path d="M{} {} Q{} {} {} {}" fill="none" stroke="#FFFFFF" stroke-opacity="0.6" stroke-width="1.4"/>"##,
            c(cx),
            c(cy),
            c(s),
            c(cx - s),
            c(cy),
            c(cx),
            c(cy + s * 0.55),
            c(cx + s),
            c(cy)
        ),
        Objet::Personnage => {
            let ep = c((s * 0.22).max(2.0));
            format!(
                r##"<path d="M{} {} L{} {} M{} {} L{} {}" stroke="{ENCRE}" stroke-width="{ep}" stroke-linecap="round" fill="none"/><path d="M{} {} L{} {} M{} {} L{} {}" stroke="#E8B48A" stroke-width="{ep}" stroke-linecap="round" fill="none"/><rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#FF8A47" stroke="#C4520F" stroke-width="1.3"/><circle cx="{}" cy="{}" r="{}" fill="#F4C9A0" stroke="#B9824F" stroke-width="1.3"/>"##,
                c(cx - 0.12 * s),
                c(cy + 0.2 * s),
                c(cx - 0.35 * s),
                c(cy + 1.55 * s),
                c(cx + 0.12 * s),
                c(cy + 0.2 * s),
                c(cx + 0.35 * s),
                c(cy + 1.55 * s),
                c(cx - 0.3 * s),
                c(cy - 0.75 * s),
                c(cx - 0.9 * s),
                c(cy - 0.2 * s),
                c(cx + 0.3 * s),
                c(cy - 0.75 * s),
                c(cx + 0.9 * s),
                c(cy - 0.2 * s),
                c(cx - 0.38 * s),
                c(cy - 0.95 * s),
                c(0.76 * s),
                c(1.2 * s),
                c(0.25 * s),
                c(cx),
                c(cy - 1.33 * s),
                c(0.37 * s)
            )
        }
    }
}

fn bas_objet(objet: Objet, s: f32) -> f32 {
    decalage(objet, PointApp::Bas, s).1
}

fn svg_forces(p: &Props, w: f32, h: f32) -> String {
    let g = geo_forces(p, w);
    let b = &g.b;
    let mut s = entete(p, w, h, b);
    s += &format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="10" fill="{FOND}"/>"#,
        c(g.zx),
        c(g.zy),
        c(g.zw),
        c(g.zh)
    );
    // Quadrillage : un carreau = 1 cm de la figure.
    if g.u >= 7.0 {
        let mut d = String::new();
        let kx = (g.zw / 2.0 / g.u).floor() as i32;
        let ky = (g.zh / 2.0 / g.u).floor() as i32;
        for k in -kx..=kx {
            let x = g.cx + k as f32 * g.u;
            d += &format!("M{} {} V{} ", c(x), c(g.zy + 3.0), c(g.zy + g.zh - 3.0));
        }
        for k in -ky..=ky {
            let y = g.cy + k as f32 * g.u;
            d += &format!("M{} {} H{} ", c(g.zx + 3.0), c(y), c(g.zx + g.zw - 3.0));
        }
        s += &format!(r#"<path d="{d}" stroke="{GRILLE}" stroke-width="1" fill="none"/>"#);
    }
    if p.sol && p.objet != Objet::Balle {
        s += &hachures_sol(
            g.zx + 8.0,
            g.zx + g.zw - 8.0,
            g.cy + bas_objet(p.objet, g.s),
        );
    }
    s += &objet_svg(p.objet, g.cx, g.cy, g.s);
    // Centre de gravité.
    let k = (g.s * 0.16).max(2.5);
    s += &format!(
        r#"<path d="M{} {} h{} M{} {} v{}" stroke="{ENCRE}" stroke-width="1.2"/>"#,
        c(g.cx - k),
        c(g.cy),
        c(2.0 * k),
        c(g.cx),
        c(g.cy - k),
        c(2.0 * k)
    );
    s += &texte(
        g.cx - k - 2.0,
        g.cy - k - 1.0,
        b.fs * 0.8,
        ENCRE,
        "end",
        true,
        "G",
    );
    let ep = (b.fs * 0.22).max(2.0);
    for (i, f) in p.forces.iter().enumerate() {
        let (px, py) = g.pts[i];
        let (tx, ty) = g.pointes[i];
        s += &fleche(px, py, tx, ty, couleur(i), ep, false);
        s += &format!(
            r##"<circle cx="{}" cy="{}" r="{}" fill="#FFFFFF" stroke="{}" stroke-width="1.6"/>"##,
            c(px),
            c(py),
            c((ep * 1.1).max(2.4)),
            couleur(i)
        );
        let (dx, dy) = (tx - px, ty - py);
        let l = (dx * dx + dy * dy).sqrt();
        let (ux, uy) = if l > 1.0 {
            (dx / l, dy / l)
        } else {
            (0.0, -1.0)
        };
        let (lx, ly) = (
            tx + ux * b.fs * 1.1 - uy * b.fs * 0.5,
            ty + uy * b.fs * 1.1 + ux * b.fs * 0.5 + b.fs * 0.4,
        );
        s += &vecteur(lx, ly, b.fs * 1.05, couleur(i), "middle", &nom_force(f)).0;
    }
    if p.resultante && !p.forces.is_empty() {
        if g.equilibre {
            let (v, wv) = vecteur(
                g.zx + b.fs * 0.6,
                g.zy + g.zh - b.fs * 0.7,
                b.fs,
                ENCRE,
                "start",
                "ΣF",
            );
            s += &v;
            let x2 = g.zx + b.fs * 0.6 + wv + b.fs * 0.3;
            s += &texte(
                x2,
                g.zy + g.zh - b.fs * 0.7,
                b.fs,
                ENCRE,
                "start",
                true,
                "=",
            );
            s += &vecteur(
                x2 + b.fs * 0.9,
                g.zy + g.zh - b.fs * 0.7,
                b.fs,
                ENCRE,
                "start",
                "0",
            )
            .0;
        } else {
            let l = (g.somme.0 * g.somme.0 + g.somme.1 * g.somme.1).sqrt() / p.ech() * g.u;
            let l2 = l.min(g.rmax);
            let n = (g.somme.0 * g.somme.0 + g.somme.1 * g.somme.1)
                .sqrt()
                .max(1e-9);
            let (ux, uy) = (g.somme.0 / n, -g.somme.1 / n);
            let (tx, ty) = (g.cx + ux * l2, g.cy + uy * l2);
            s += &fleche(g.cx, g.cy, tx, ty, ENCRE, ep * 0.9, true);
            s += &vecteur(
                tx + ux * b.fs * 1.2 + uy * b.fs * 0.6,
                ty + uy * b.fs * 1.2 - ux * b.fs * 0.6 + b.fs * 0.4,
                b.fs,
                ENCRE,
                "middle",
                "ΣF",
            )
            .0;
        }
    }
    s += &barre_echelle(
        g.zx + 2.0,
        g.barre_y,
        b.fs,
        g.u,
        "Échelle :",
        &format!("{} N", sig(p.ech() as f64, 3)),
    );
    s += &rendre_lignes(&g.lignes, g.col_x, g.col_y, b.fs);
    if let Some((x, y, dw, dh)) = g.doi {
        s += &doi_svg(p, x, y, dw, dh, b.fs);
    }
    s
}

/// Les acteurs du diagramme objet-interaction (sans doublon), avec le type d'interaction.
fn acteurs(p: &Props) -> Vec<(String, bool)> {
    let mut v: Vec<(String, bool)> = Vec::new();
    for f in &p.forces {
        let a = f.acteur.trim();
        let a = if a.is_empty() {
            nom_force(f).replace('_', "")
        } else {
            a.to_string()
        };
        if !v.iter().any(|(n, _)| n.to_lowercase() == a.to_lowercase()) {
            v.push((a, f.contact));
        }
    }
    v
}

fn doi_svg(p: &Props, x: f32, y: f32, w: f32, h: f32, fs: f32) -> String {
    let mut s = format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="10" fill="{FOND}" stroke="{TRAIT}"/>"#,
        c(x),
        c(y),
        c(w),
        c(h)
    );
    s += &format!(
        r#"<text x="{}" y="{}" font-family="{TITRES}" font-size="{}" font-weight="bold" fill="{ENCRE}">Diagramme objet-interaction</text>"#,
        c(x + fs * 0.7),
        c(y + fs * 1.45),
        c(fs * 0.95)
    );
    let haut = y + fs * 2.2;
    let bas = y + h - fs * 1.9;
    let (cx, cy) = (x + w / 2.0, (haut + bas) / 2.0);
    let ac = acteurs(p);
    let ta = fs * 0.88;
    let bh = fs * 1.75;
    let mut boites = Vec::new();
    for (k, (nom, contact)) in ac.iter().enumerate() {
        let th = -std::f32::consts::FRAC_PI_2
            + k as f32 * std::f32::consts::TAU / ac.len().max(1) as f32;
        let bw = (larg(nom, ta) + fs * 1.2).min(w * 0.46);
        let ox = (w / 2.0 - bw / 2.0 - fs * 0.4).max(0.0);
        let oy = ((bas - haut) / 2.0 - bh / 2.0).max(0.0);
        let (bx, by) = (cx + ox * th.cos(), cy + oy * th.sin());
        s += &format!(
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{ENCRE2}" stroke-width="1.6"{}/>"#,
            c(cx),
            c(cy),
            c(bx),
            c(by),
            if *contact {
                ""
            } else {
                r#" stroke-dasharray="5 4""#
            }
        );
        boites.push((nom.clone(), bx, by, bw));
    }
    let sys = p.systeme_nom();
    let rx = (larg(&sys, fs * 0.95) / 2.0 + fs * 0.9).min(w * 0.3);
    s += &format!(
        r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="#FFF1E8" stroke="{ORANGE}" stroke-width="1.8"/>"##,
        c(cx),
        c(cy),
        c(rx),
        c(fs * 1.25)
    );
    s += &texte(cx, cy + fs * 0.33, fs * 0.95, ENCRE, "middle", true, &sys);
    for (nom, bx, by, bw) in boites {
        s += &format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#FFFFFF" stroke="{ENCRE2}" stroke-width="1.2"/>"##,
            c(bx - bw / 2.0),
            c(by - bh / 2.0),
            c(bw),
            c(bh),
            c(bh / 2.0)
        );
        s += &texte(bx, by + ta * 0.35, ta, ENCRE, "middle", false, &nom);
    }
    let ly = y + h - fs * 0.65;
    let lx = x + fs * 0.7;
    s += &format!(
        r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{ENCRE2}" stroke-width="1.6"/>"#,
        c(lx),
        c(ly - fs * 0.3),
        c(lx + fs * 1.6),
        c(ly - fs * 0.3)
    );
    s += &texte(
        lx + fs * 2.0,
        ly,
        fs * 0.78,
        ENCRE2,
        "start",
        false,
        "contact",
    );
    let lx2 = lx + fs * 2.0 + larg("contact", fs * 0.78) + fs * 1.0;
    s += &format!(
        r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{ENCRE2}" stroke-width="1.6" stroke-dasharray="4 3"/>"#,
        c(lx2),
        c(ly - fs * 0.3),
        c(lx2 + fs * 1.6),
        c(ly - fs * 0.3)
    );
    s += &texte(
        lx2 + fs * 2.0,
        ly,
        fs * 0.78,
        ENCRE2,
        "start",
        false,
        "à distance",
    );
    s
}

// ─────────────────────────────── 2. Chronophotographie ───────────────────────────────

/// Positions successives (en m, y vers le haut) aux dates t = i·τ.
pub fn positions_chrono(p: &Props) -> Vec<(f64, f64)> {
    let n = p.n_points();
    let tau = p.tau_s();
    let v = cl(p.vitesse, 0.01, 1000.0, 1.5) as f64;
    let a = cl(p.acceleration, 0.0, 1000.0, 4.0) as f64;
    let g = p.gr() as f64;
    let tmax = (n - 1) as f64 * tau;
    (0..n)
        .map(|i| {
            let t = i as f64 * tau;
            match p.mouvement {
                Mouvement::Uniforme => (v * t, 0.0),
                Mouvement::Accelere => (v * t + 0.5 * a * t * t, 0.0),
                Mouvement::Ralenti => {
                    // On ne laisse pas l'objet repartir en arrière.
                    let a = a.min(v / tmax.max(1e-9));
                    (v * t - 0.5 * a * t * t, 0.0)
                }
                Mouvement::Circulaire => {
                    let r = cl(p.rayon, 0.001, 1.0e4, 0.2) as f64;
                    let th = std::f64::consts::FRAC_PI_2 + v / r * t;
                    (r * th.cos(), r * th.sin())
                }
                Mouvement::Parabolique => {
                    let al = (cl(p.angle_chrono, -80.0, 90.0, 50.0) as f64).to_radians();
                    (v * al.cos() * t, v * al.sin() * t - 0.5 * g * t * t)
                }
            }
        })
        .collect()
}

/// Vitesses v_i = M(i−1)M(i+1) / (2τ), en m/s (aucune au premier ni au dernier point).
pub fn vitesses_chrono(pos: &[(f64, f64)], tau: f64) -> Vec<Option<(f64, f64)>> {
    (0..pos.len())
        .map(|i| {
            if i == 0 || i + 1 >= pos.len() {
                None
            } else {
                let (a, b) = (pos[i - 1], pos[i + 1]);
                Some(((b.0 - a.0) / (2.0 * tau), (b.1 - a.1) / (2.0 * tau)))
            }
        })
        .collect()
}

struct GeoC {
    b: Base,
    zx: f32,
    zy: f32,
    zw: f32,
    zh: f32,
    pos: Vec<(f64, f64)>,
    pts: Vec<(f32, f32)>,
    vit: Vec<Option<(f64, f64)>>,
    montrees: Vec<usize>,
    k: f32,
    ox: f32,
    oy: f32,
    ev: f64,
    uv: f32,
    barre: (f64, f32),
    rangs_y: Vec<f32>,
    etroit: bool,
    lignes_y: f32,
    lignes: Vec<Ligne>,
    h: f32,
}

fn geo_chrono(p: &Props, w: f32) -> GeoC {
    let b = base(p, w);
    let w = sain(w, 400.0);
    let pos = positions_chrono(p);
    let tau = p.tau_s();
    let vit = vitesses_chrono(&pos, tau);
    let rect = matches!(
        p.mouvement,
        Mouvement::Uniforme | Mouvement::Accelere | Mouvement::Ralenti
    );
    let (zx, zy, zw) = (b.m, b.top, w - 2.0 * b.m);
    let zh = match p.mouvement {
        Mouvement::Circulaire => zw.min(460.0) * 0.8,
        Mouvement::Parabolique => zw * 0.5,
        _ => (w * 0.17).clamp(70.0, 130.0),
    };
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for &(x, y) in &pos {
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    let vmax = vit
        .iter()
        .flatten()
        .map(|v| v.0.hypot(v.1))
        .fold(0.0, f64::max);
    let ev = if vmax > 1e-9 {
        joli_sup(vmax / 2.0)
    } else {
        1.0
    };
    let uv = b.u / ev as f32;
    let fmax = (vmax / ev) as f32 * b.u;
    let padx = b.fs * 1.4 + if rect { fmax * 0.75 } else { fmax * 0.6 };
    let pady = b.fs * 1.8 + if rect { 0.0 } else { fmax * 0.6 };
    let aw = (zw - 2.0 * padx).max(10.0) as f64;
    let ah = (zh - 2.0 * pady).max(10.0) as f64;
    let dx = (x1 - x0).max(1e-9);
    let dy = (y1 - y0).max(1e-9);
    let k = if rect {
        aw / dx
    } else {
        (aw / dx).min(ah / dy)
    };
    let k = if k.is_finite() { k.min(1.0e9) } else { 1.0 };
    let ox = zx + zw / 2.0 - ((x0 + x1) / 2.0 * k) as f32 - if rect { fmax * 0.3 } else { 0.0 };
    let oy = if rect {
        zy + zh * 0.58
    } else {
        zy + zh / 2.0 + ((y0 + y1) / 2.0 * k) as f32
    };
    let k = k as f32;
    let pts: Vec<(f32, f32)> = pos
        .iter()
        .map(|&(x, y)| (ox + x as f32 * k, oy - y as f32 * k))
        .collect();
    let mut montrees: Vec<usize> = if p.toutes_vitesses {
        (1..pos.len().saturating_sub(1)).collect()
    } else {
        Vec::new()
    };
    for &i in &p.vitesses {
        let i = i as usize;
        if i >= 1 && i + 1 < pos.len() && !montrees.contains(&i) {
            montrees.push(i);
        }
    }
    let lm = joli((zw as f64 * 0.2) / k as f64);
    let barre = (lm, (lm * k as f64) as f32);
    let etroit = w < 380.0;
    let r0 = zy + zh + b.fs * 1.5;
    let rangs_y: Vec<f32> = (0..if etroit { 3 } else { 2 })
        .map(|i| r0 + i as f32 * lh(b.fs))
        .collect();
    let lignes_y = rangs_y.last().copied().unwrap_or(r0) + b.fs * 0.5;
    let mut lignes = Vec::new();
    let nature = match p.mouvement {
        Mouvement::Uniforme => "Mouvement rectiligne uniforme : les points sont alignés et équidistants, la vitesse est constante.",
        Mouvement::Accelere => "Mouvement rectiligne accéléré : les points sont alignés et de plus en plus espacés, la vitesse augmente.",
        Mouvement::Ralenti => "Mouvement rectiligne ralenti : les points sont alignés et de plus en plus rapprochés, la vitesse diminue.",
        Mouvement::Circulaire => "Mouvement circulaire uniforme : les points sont sur un cercle et équidistants ; la valeur de la vitesse est constante mais sa direction change.",
        Mouvement::Parabolique => "Mouvement parabolique : la trajectoire est une courbe ; la vitesse change de valeur et de direction (seule sa composante horizontale reste constante).",
    };
    let tw = zw;
    pousser_texte(
        &mut lignes,
        &format!("Nature du mouvement — {nature}"),
        tw,
        b.fs,
        ENCRE,
        false,
    );
    let mut detail: Vec<usize> = p
        .vitesses
        .iter()
        .map(|&i| i as usize)
        .filter(|&i| i >= 1 && i + 1 < pos.len())
        .collect();
    detail.dedup();
    let debut = detail.len().saturating_sub(3);
    for &i in &detail[debut..] {
        if let Some(v) = vit[i] {
            let d = (pos[i + 1].0 - pos[i - 1].0).hypot(pos[i + 1].1 - pos[i - 1].1);
            let t = format!(
                "v_{{{i}}} = M_{{{}}}M_{{{}}} / (2τ) = {} / {} = {} m/s",
                i - 1,
                i + 1,
                longueur(d),
                duree(2.0 * tau),
                sig(v.0.hypot(v.1), 3)
            );
            pousser_texte(&mut lignes, &t, tw, b.fs, ORANGE, true);
        }
    }
    let h = lignes_y + lignes.len() as f32 * lh(b.fs) + b.m;
    GeoC {
        b,
        zx,
        zy,
        zw,
        zh,
        pos,
        pts,
        vit,
        montrees,
        k,
        ox,
        oy,
        ev,
        uv,
        barre,
        rangs_y,
        etroit,
        lignes_y,
        lignes,
        h,
    }
}

fn svg_chrono(p: &Props, w: f32, h: f32) -> String {
    let g = geo_chrono(p, w);
    let b = &g.b;
    let mut s = entete(p, w, h, b);
    s += &format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="10" fill="{FOND}"/>"#,
        c(g.zx),
        c(g.zy),
        c(g.zw),
        c(g.zh)
    );
    // Trajectoire en pointillés.
    if p.mouvement == Mouvement::Circulaire {
        let r = cl(p.rayon, 0.001, 1.0e4, 0.2) * g.k;
        s += &format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="none" stroke="{TRAIT}" stroke-width="1.4" stroke-dasharray="4 4"/>"#,
            c(g.ox),
            c(g.oy),
            c(r)
        );
        s += &format!(
            r#"<circle cx="{}" cy="{}" r="2" fill="{ENCRE2}"/>"#,
            c(g.ox),
            c(g.oy)
        );
    } else if g.pts.len() >= 2 {
        let mut d = String::new();
        for (i, (x, y)) in g.pts.iter().enumerate() {
            d += &format!("{}{} {} ", if i == 0 { "M" } else { "L" }, c(*x), c(*y));
        }
        s += &format!(
            r#"<path d="{d}" fill="none" stroke="{TRAIT}" stroke-width="1.4" stroke-dasharray="4 4"/>"#
        );
    }
    // Vecteurs vitesse.
    let ep = (b.fs * 0.2).max(1.8);
    for &i in &g.montrees {
        if let Some(v) = g.vit[i] {
            let (x, y) = g.pts[i];
            let (tx, ty) = (x + v.0 as f32 * g.uv, y - v.1 as f32 * g.uv);
            s += &fleche(x, y, tx, ty, ORANGE, ep, false);
            let (dx, dy) = (tx - x, ty - y);
            let l = (dx * dx + dy * dy).sqrt().max(1e-3);
            let (nx, ny) = (dy / l, -dx / l);
            let (nx, ny) = if ny > 0.0 { (-nx, -ny) } else { (nx, ny) };
            s += &vecteur(
                tx + nx * b.fs * 0.9 + dx / l * b.fs * 0.3,
                ty + ny * b.fs * 0.9 + b.fs * 0.35,
                b.fs * 0.95,
                ORANGE,
                "middle",
                &format!("v_{i}"),
            )
            .0;
        }
    }
    // Points et noms.
    let r = (b.fs * 0.32).clamp(2.6, 4.5);
    let (gx, gy) = (
        g.pts.iter().map(|p| p.0).sum::<f32>() / g.pts.len().max(1) as f32,
        g.pts.iter().map(|p| p.1).sum::<f32>() / g.pts.len().max(1) as f32,
    );
    let mut dernier: Option<(f32, f32)> = None;
    for (i, &(x, y)) in g.pts.iter().enumerate() {
        let choisi = g.montrees.contains(&i);
        s += &format!(
            r##"<circle cx="{}" cy="{}" r="{}" fill="{}" stroke="#FFFFFF" stroke-width="1"/>"##,
            c(x),
            c(y),
            c(r),
            if choisi { ORANGE } else { ENCRE }
        );
        let ecart = dernier
            .map(|(a, b2)| ((x - a).powi(2) + (y - b2).powi(2)).sqrt())
            .unwrap_or(f32::MAX);
        if ecart >= b.fs * 1.7 || i + 1 == g.pts.len() && ecart >= b.fs * 1.1 {
            let (lx, ly) = if p.mouvement == Mouvement::Circulaire {
                let (dx, dy) = (x - gx, y - gy);
                let l = (dx * dx + dy * dy).sqrt().max(1e-3);
                (
                    x + dx / l * b.fs * 1.2,
                    y + dy / l * b.fs * 1.2 + b.fs * 0.35,
                )
            } else {
                (x, y - b.fs * 0.75)
            };
            s += &riche(
                lx,
                ly,
                b.fs * 0.85,
                ENCRE2,
                "middle",
                false,
                &format!("M_{{{i}}}"),
            );
            dernier = Some((x, y));
        }
    }
    // Échelles et intervalle de temps.
    let fs = b.fs;
    s += &barre_echelle(
        g.zx + 2.0,
        g.rangs_y[0],
        fs,
        g.barre.1,
        "Échelle des longueurs :",
        &longueur(g.barre.0),
    );
    let tau = format!("τ = {}", duree(p.tau_s()));
    if g.etroit {
        s += &barre_echelle(
            g.zx + 2.0,
            g.rangs_y[1],
            fs,
            b.u,
            "Vitesses :",
            &format!("{} m/s", sig(g.ev, 3)),
        );
        s += &texte(
            g.zx + 2.0,
            g.rangs_y[2],
            fs * 0.9,
            ENCRE,
            "start",
            true,
            &format!("Intervalle de temps : {tau}"),
        );
    } else {
        s += &texte(
            g.zx + g.zw - 2.0,
            g.rangs_y[0],
            fs * 0.9,
            ENCRE,
            "end",
            true,
            &format!("Intervalle de temps : {tau}"),
        );
        s += &barre_echelle(
            g.zx + 2.0,
            g.rangs_y[1],
            fs,
            b.u,
            "Échelle des vitesses :",
            &format!("{} m/s", sig(g.ev, 3)),
        );
    }
    s += &rendre_lignes(&g.lignes, g.zx, g.lignes_y, fs);
    let _ = &g.pos;
    s
}

// ─────────────────────────────── 3. Chute libre / tir ───────────────────────────────

/// Résultats du tir : durée du vol, portée, flèche (hauteur maximale) et date du sommet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vol {
    pub t_sol: f64,
    pub portee: f64,
    pub fleche: f64,
    pub t_sommet: f64,
}

/// Tir depuis la hauteur `h0` (m) avec la vitesse `v0` (m/s) inclinée de `alpha` (degrés).
pub fn vol(v0: f64, alpha_deg: f64, h0: f64, g: f64) -> Vol {
    let g = if g.is_finite() && g > 0.0 { g } else { 9.81 };
    let a = alpha_deg.to_radians();
    let (vx, vy) = (v0 * a.cos(), v0 * a.sin());
    let h0 = h0.max(0.0);
    let t_sol = ((vy + (vy * vy + 2.0 * g * h0).sqrt()) / g).max(0.0);
    let t_sommet = (vy / g).clamp(0.0, t_sol);
    let fleche = h0 + vy * t_sommet - 0.5 * g * t_sommet * t_sommet;
    Vol {
        t_sol,
        portee: (vx * t_sol).max(0.0),
        fleche,
        t_sommet,
    }
}

#[allow(dead_code)]
struct GeoT {
    b: Base,
    zx: f32,
    zy: f32,
    zw: f32,
    zh: f32,
    ox: f32,
    oy: f32,
    k: f32,
    pas: f64,
    lanc: (f32, f32),
    pointe: (f32, f32),
    uv: f32,
    vol: Vol,
    dt: f64,
    marques: Vec<f64>,
    lignes_y: f32,
    lignes: Vec<Ligne>,
    energie: Option<(f32, f32, f32, f32)>,
    h: f32,
}

fn geo_tir(p: &Props, w: f32) -> GeoT {
    let b = base(p, w);
    let w = sain(w, 400.0);
    let (v0, al, h0, gg) = (
        p.v0c() as f64,
        p.alphac() as f64,
        p.h0c() as f64,
        p.gr() as f64,
    );
    let vl = vol(v0, al, h0, gg);
    let zx = b.m + b.fs * 2.8;
    let zy = b.top + b.fs * 0.8;
    let zw = w - zx - b.m - b.fs * 0.8;
    let zh = (zw * 0.46).clamp(90.0, 400.0);
    let xmax = joli_sup(vl.portee.max(0.5) * 1.06);
    let ymax = joli_sup(vl.fleche.max(0.3) * 1.12);
    let k = ((zw as f64 / xmax).min(zh as f64 / ymax)) as f32;
    let (ox, oy) = (zx, zy + zh);
    let pas = joli(zw as f64 / k as f64 / 6.0);
    let lanc = (ox, oy - h0 as f32 * k);
    let uv = b.u / p.ech_v();
    let a = (al as f32).to_radians();
    let pointe = (
        lanc.0 + v0 as f32 * uv * a.cos(),
        lanc.1 - v0 as f32 * uv * a.sin(),
    );
    let n = p.positions.clamp(2, 40) as f64;
    let dt = if vl.t_sol > 1e-9 {
        joli(vl.t_sol / n)
    } else {
        0.0
    };
    let mut marques = vec![0.0];
    if dt > 0.0 {
        let mut i = 1.0;
        while i * dt <= vl.t_sol + 1e-9 && marques.len() < 80 {
            marques.push(i * dt);
            i += 1.0;
        }
    }
    let lignes_y = oy + b.fs * 3.6;
    let tw = w - 2.0 * b.m;
    let mut lignes = Vec::new();
    pousser_texte(
        &mut lignes,
        &format!(
            "Portée : R = {} m · Flèche : H = {} m · Durée du vol : {} s",
            sig(vl.portee, 3),
            sig(vl.fleche, 3),
            sig(vl.t_sol, 3)
        ),
        tw,
        b.fs,
        ENCRE,
        true,
    );
    if h0 < 1e-6 {
        pousser_texte(
            &mut lignes,
            &format!(
                "Lancer depuis le sol : R = v_{{0}}^{{2}} · sin(2α) / g = {}^{{2}} × sin({}°) / {} = {} m",
                nombre(v0, 2),
                nombre(2.0 * al, 1),
                nombre(gg, 2),
                sig(vl.portee, 3)
            ),
            tw,
            b.fs,
            ENCRE2,
            false,
        );
    }
    pousser_texte(&mut lignes, "Équations horaires : x(t) = v_{0} · cos α · t  ;  y(t) = −½ · g · t² + v_{0} · sin α · t + h_{0}", tw, b.fs, ENCRE2, false);
    pousser_texte(
        &mut lignes,
        &format!(
            "v_{{0}} = {} m/s · α = {}° · h_{{0}} = {} m · g = {} N/kg · positions toutes les {}",
            nombre(v0, 2),
            nombre(al, 1),
            nombre(h0, 2),
            nombre(gg, 2),
            duree(dt)
        ),
        tw,
        b.fs,
        ENCRE2,
        false,
    );
    let apres = lignes_y + lignes.len() as f32 * lh(b.fs);
    let energie = if p.energie {
        Some((b.m, apres + b.fs * 0.6, tw, (b.fs * 11.0).max(120.0)))
    } else {
        None
    };
    let h = energie.map(|e| e.1 + e.3).unwrap_or(apres) + b.m;
    GeoT {
        b,
        zx,
        zy,
        zw,
        zh,
        ox,
        oy,
        k,
        pas,
        lanc,
        pointe,
        uv,
        vol: vl,
        dt,
        marques,
        lignes_y,
        lignes,
        energie,
        h,
    }
}

fn etat_tir(p: &Props, t: f64) -> (f64, f64, f64, f64) {
    let (v0, al, h0, g) = (
        p.v0c() as f64,
        (p.alphac() as f64).to_radians(),
        p.h0c() as f64,
        p.gr() as f64,
    );
    let (vx, vy) = (v0 * al.cos(), v0 * al.sin());
    (vx * t, h0 + vy * t - 0.5 * g * t * t, vx, vy - g * t)
}

fn svg_tir(p: &Props, w: f32, h: f32) -> String {
    let g = geo_tir(p, w);
    let b = &g.b;
    let fs = b.fs;
    let mut s = entete(p, w, h, b);
    // Graduations et axes.
    let xa = g.zw / g.k;
    let ya = g.zh / g.k;
    let mut d = String::new();
    let mut i = 1.0f64;
    while i * g.pas <= xa as f64 + 1e-9 && i < 60.0 {
        let x = g.ox + (i * g.pas) as f32 * g.k;
        d += &format!("M{} {} V{} ", c(x), c(g.oy), c(g.zy));
        s += &texte(
            x,
            g.oy + fs * 1.15,
            fs * 0.78,
            ENCRE2,
            "middle",
            false,
            &nombre(i * g.pas, 3),
        );
        i += 1.0;
    }
    let mut j = 1.0f64;
    while j * g.pas <= ya as f64 + 1e-9 && j < 60.0 {
        let y = g.oy - (j * g.pas) as f32 * g.k;
        d += &format!("M{} {} H{} ", c(g.ox), c(y), c(g.ox + g.zw));
        s += &texte(
            g.ox - fs * 0.35,
            y + fs * 0.3,
            fs * 0.78,
            ENCRE2,
            "end",
            false,
            &nombre(j * g.pas, 3),
        );
        j += 1.0;
    }
    s += &format!(r#"<path d="{d}" stroke="{GRILLE}" stroke-width="1" fill="none"/>"#);
    s += &format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#DCEFD3" opacity="0.7"/>"##,
        c(g.ox),
        c(g.oy),
        c(g.zw + fs * 0.6),
        c(fs * 0.3)
    );
    s += &fleche(g.ox, g.oy, g.ox + g.zw + fs * 0.6, g.oy, ENCRE, 1.4, false);
    s += &fleche(g.ox, g.oy, g.ox, g.zy - fs * 0.6, ENCRE, 1.4, false);
    s += &texte(
        g.ox + g.zw + fs * 0.6,
        g.oy - fs * 0.5,
        fs * 0.8,
        ENCRE,
        "end",
        true,
        "x (m)",
    );
    s += &texte(
        g.ox + fs * 0.4,
        g.zy - fs * 0.2,
        fs * 0.8,
        ENCRE,
        "start",
        true,
        "y (m)",
    );
    s += &texte(
        g.ox - fs * 0.35,
        g.oy + fs * 1.15,
        fs * 0.78,
        ENCRE2,
        "end",
        false,
        "O",
    );
    // Trajectoire.
    let vl = g.vol;
    let mut d = String::new();
    let n = 90;
    for k in 0..=n {
        let t = vl.t_sol * k as f64 / n as f64;
        let (x, y, _, _) = etat_tir(p, t);
        d += &format!(
            "{}{} {} ",
            if k == 0 { "M" } else { "L" },
            c(g.ox + x as f32 * g.k),
            c(g.oy - y as f32 * g.k)
        );
    }
    s += &format!(
        r#"<path d="{d}" fill="none" stroke="{ORANGE}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#
    );
    // Flèche (hauteur maximale).
    let (xs, ys, _, _) = etat_tir(p, vl.t_sommet);
    let (sx, sy) = (g.ox + xs as f32 * g.k, g.oy - ys as f32 * g.k);
    if vl.t_sommet > 1e-6 {
        s += &format!(
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{VIOLET}" stroke-width="1.4" stroke-dasharray="4 3"/>"#,
            c(sx),
            c(sy),
            c(sx),
            c(g.oy)
        );
        s += &format!(
            r#"<circle cx="{}" cy="{}" r="3.2" fill="{VIOLET}"/>"#,
            c(sx),
            c(sy)
        );
        s += &texte(
            sx,
            sy - fs * 0.6,
            fs * 0.85,
            VIOLET,
            "middle",
            true,
            &format!("H = {} m", sig(vl.fleche, 3)),
        );
    }
    // Portée.
    let xr = g.ox + vl.portee as f32 * g.k;
    let yr = g.oy + fs * 2.1;
    if vl.portee as f32 * g.k > 4.0 {
        s += &fleche(g.ox + (xr - g.ox) / 2.0, yr, xr, yr, ENCRE2, 1.2, false);
        s += &fleche(g.ox + (xr - g.ox) / 2.0, yr, g.ox, yr, ENCRE2, 1.2, false);
        let lab = format!("R = {} m", sig(vl.portee, 3));
        let lw = larg(&lab, fs * 0.85) + fs * 0.6;
        let mx = (g.ox + xr) / 2.0;
        s += &format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#FFFFFF"/>"##,
            c(mx - lw / 2.0),
            c(yr - fs * 0.6),
            c(lw),
            c(fs * 1.2)
        );
        s += &texte(mx, yr + fs * 0.3, fs * 0.85, ENCRE, "middle", true, &lab);
    }
    s += &format!(
        r#"<circle cx="{}" cy="{}" r="3.4" fill="{ENCRE}"/>"#,
        c(xr),
        c(g.oy)
    );
    // Positions régulières et vecteurs vitesse.
    let ep = (fs * 0.17).max(1.6);
    for &t in &g.marques {
        let (x, y, vx, vy) = etat_tir(p, t);
        let (px, py) = (g.ox + x as f32 * g.k, g.oy - y as f32 * g.k);
        if p.vecteurs_vitesse && t > 0.0 {
            s += &fleche(
                px,
                py,
                px + vx as f32 * g.uv,
                py - vy as f32 * g.uv,
                CIEL,
                ep,
                false,
            );
        }
        s += &format!(
            r##"<circle cx="{}" cy="{}" r="3" fill="{ENCRE}" stroke="#FFFFFF" stroke-width="1"/>"##,
            c(px),
            c(py)
        );
    }
    // Hauteur initiale.
    if p.h0c() > 0.0 {
        s += &format!(
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{CIEL}" stroke-width="1.2" stroke-dasharray="3 3"/>"#,
            c(g.ox - fs * 0.4),
            c(g.lanc.1),
            c(g.ox + fs * 1.4),
            c(g.lanc.1)
        );
        s += &riche(
            g.ox + fs * 0.4,
            g.lanc.1 + fs * 1.1,
            fs * 0.85,
            CIEL,
            "start",
            true,
            "h_{0}",
        );
    }
    // Vecteur vitesse initiale et angle α.
    s += &fleche(
        g.lanc.0,
        g.lanc.1,
        g.pointe.0,
        g.pointe.1,
        VERT,
        (fs * 0.24).max(2.2),
        false,
    );
    let a = p.alphac().to_radians();
    let ra = (fs * 2.4)
        .min(((g.pointe.0 - g.lanc.0).powi(2) + (g.pointe.1 - g.lanc.1).powi(2)).sqrt() * 0.7)
        .max(fs);
    if a.abs() > 0.02 {
        let (ex, ey) = (g.lanc.0 + ra * a.cos(), g.lanc.1 - ra * a.sin());
        s += &format!(
            r#"<path d="M{} {} A{} {} 0 0 {} {} {}" fill="none" stroke="{VERT}" stroke-width="1.2"/>"#,
            c(g.lanc.0 + ra),
            c(g.lanc.1),
            c(ra),
            c(ra),
            if a > 0.0 { 0 } else { 1 },
            c(ex),
            c(ey)
        );
        s += &format!(
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{VERT}" stroke-width="1" stroke-dasharray="3 3"/>"#,
            c(g.lanc.0),
            c(g.lanc.1),
            c(g.lanc.0 + ra * 1.3),
            c(g.lanc.1)
        );
        let am = a / 2.0;
        s += &texte(
            g.lanc.0 + (ra + fs * 0.9) * am.cos(),
            g.lanc.1 - (ra + fs * 0.4) * am.sin() + fs * 0.35,
            fs * 0.85,
            VERT,
            "start",
            true,
            &format!("α = {}°", nombre(p.alphac() as f64, 1)),
        );
    }
    let (dx, dy) = (g.pointe.0 - g.lanc.0, g.pointe.1 - g.lanc.1);
    let l = (dx * dx + dy * dy).sqrt().max(1e-3);
    s += &vecteur(
        g.pointe.0 + dx / l * fs * 1.0 - dy / l * fs * 0.6,
        g.pointe.1 + dy / l * fs * 1.0 + dx / l * fs * 0.6 + fs * 0.3,
        fs,
        VERT,
        "middle",
        "v_0",
    )
    .0;
    s += &format!(
        r##"<circle cx="{}" cy="{}" r="3.6" fill="#FFFFFF" stroke="{VERT}" stroke-width="2"/>"##,
        c(g.lanc.0),
        c(g.lanc.1)
    );
    // Échelle des vitesses.
    {
        let t = format!("{} m/s", sig(p.ech_v() as f64, 3));
        let tot = larg("Vitesses :", fs * 0.85) + b.u + larg(&t, fs * 0.85) + fs * 1.4;
        s += &barre_echelle(
            g.ox + g.zw - tot,
            g.zy + fs * 0.4,
            fs,
            b.u,
            "Vitesses :",
            &t,
        );
    }
    s += &rendre_lignes(&g.lignes, b.m, g.lignes_y, fs);
    if let Some((x, y, ew, eh)) = g.energie {
        s += &energie_svg(p, &g, x, y, ew, eh);
    }
    s
}

/// Énergies (Ec, Epp, Em) au départ, au sommet et à l'arrivée au sol.
pub fn energies(p: &Props) -> Vec<(&'static str, f64, f64, f64)> {
    let vl = vol(
        p.v0c() as f64,
        p.alphac() as f64,
        p.h0c() as f64,
        p.gr() as f64,
    );
    let m = cl(p.masse, 0.001, 1.0e5, 0.5) as f64;
    let g = p.gr() as f64;
    let mut inst = vec![("départ", 0.0)];
    if vl.t_sommet > 1e-6 && vl.t_sommet < vl.t_sol - 1e-6 {
        inst.push(("sommet", vl.t_sommet));
    }
    inst.push(("sol", vl.t_sol));
    inst.into_iter()
        .map(|(nom, t)| {
            let (_, y, vx, vy) = etat_tir(p, t);
            let ec = 0.5 * m * (vx * vx + vy * vy);
            let epp = m * g * y.max(0.0);
            (nom, ec, epp, ec + epp)
        })
        .collect()
}

fn energie_svg(p: &Props, g: &GeoT, x: f32, y: f32, w: f32, h: f32) -> String {
    let fs = g.b.fs;
    let mut s = format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="10" fill="{FOND}" stroke="{TRAIT}"/>"#,
        c(x),
        c(y),
        c(w),
        c(h)
    );
    s += &format!(
        r#"<text x="{}" y="{}" font-family="{TITRES}" font-size="{}" font-weight="bold" fill="{ENCRE}">Énergies (m = {} kg, référence au sol)</text>"#,
        c(x + fs * 0.7),
        c(y + fs * 1.4),
        c(fs * 0.95),
        nombre(cl(p.masse, 0.001, 1.0e5, 0.5) as f64, 3)
    );
    let e = energies(p);
    let emax = e.iter().map(|v| v.3).fold(0.0, f64::max).max(1e-9);
    let haut = y + fs * 3.6;
    let bas = y + h - fs * 1.9;
    let hb = (bas - haut).max(10.0);
    let gw = (w - fs * 1.4) / e.len().max(1) as f32;
    let bw = (gw / 4.6).min(fs * 3.0);
    let cols = [(ORANGE, "Ec"), (CIEL, "Epp"), (VERT, "Em")];
    for (k, (nom, ec, epp, em)) in e.iter().enumerate() {
        let gx = x + fs * 0.7 + gw * k as f32 + (gw - 3.4 * bw) / 2.0;
        for (j, v) in [ec, epp, em].iter().enumerate() {
            let bh = (**v / emax) as f32 * hb;
            let bx = gx + j as f32 * bw * 1.2;
            s += &format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" rx="2" fill="{}"/>"#,
                c(bx),
                c(bas - bh),
                c(bw),
                c(bh.max(0.5)),
                cols[j].0
            );
            s += &texte(
                bx + bw / 2.0,
                bas - bh - fs * 0.3,
                fs * 0.7,
                ENCRE2,
                "middle",
                false,
                &sig(**v, 3),
            );
        }
        s += &texte(
            gx + 1.7 * bw,
            bas + fs * 1.2,
            fs * 0.85,
            ENCRE,
            "middle",
            true,
            nom,
        );
    }
    s += &format!(
        r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{ENCRE2}" stroke-width="1.2"/>"#,
        c(x + fs * 0.5),
        c(bas),
        c(x + w - fs * 0.5),
        c(bas)
    );
    let mut lx = x + fs * 0.7;
    let ly = y + fs * 2.7;
    for (col, nom) in cols {
        s += &format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="2" fill="{col}"/>"#,
            c(lx),
            c(ly - fs * 0.7),
            c(fs * 0.8),
            c(fs * 0.8)
        );
        s += &riche(
            lx + fs * 1.1,
            ly,
            fs * 0.8,
            ENCRE,
            "start",
            false,
            &format!("{nom} (J)"),
        );
        lx += fs * 1.1 + larg(nom, fs * 0.8) + fs * 3.0;
    }
    s += &texte(
        x + w - fs * 0.7,
        ly,
        fs * 0.75,
        ENCRE2,
        "end",
        false,
        "Em = Ec + Epp se conserve",
    );
    s
}

// ─────────────────────────────── 4. Plan incliné ───────────────────────────────

struct GeoP {
    b: Base,
    zx: f32,
    zw: f32,
    a: (f32, f32),
    sommet: (f32, f32),
    yb: f32,
    coins: [(f32, f32); 4],
    k: (f32, f32),
    gc: (f32, f32),
    u: f32,
    /// (nom, couleur, origine, extrémité, pointillés, valeur en N)
    vecs: Vec<(
        &'static str,
        &'static str,
        (f32, f32),
        (f32, f32),
        bool,
        f32,
    )>,
    pointe_p: (f32, f32),
    barre_y: f32,
    col_x: f32,
    col_y: f32,
    lignes: Vec<Ligne>,
    h: f32,
}

fn geo_plan(p: &Props, w: f32) -> GeoP {
    let b = base(p, w);
    let w = sain(w, 400.0);
    let large = w >= 520.0;
    let zx = b.m;
    let zy = b.top;
    let zw = if large {
        (w - 3.0 * b.m) * 0.56
    } else {
        w - 2.0 * b.m
    };
    let dl = zw * 0.86;
    let zh = dl * 0.88 + b.fs;
    let al = p.angle_planc().to_radians();
    let yb = zy + zh;
    let a = (zx + zw * 0.05, yb);
    let sommet = (a.0 + dl * al.cos(), yb - dl * al.sin());
    let t = (al.cos(), -al.sin());
    let n = (-al.sin(), -al.cos());
    let d = dl * 0.5;
    let (bw, bh) = (dl * 0.2, dl * 0.13);
    let k = (a.0 + d * t.0, a.1 + d * t.1);
    let pt =
        |o: (f32, f32), ut: f32, un: f32| (o.0 + ut * t.0 + un * n.0, o.1 + ut * t.1 + un * n.1);
    let coins = [
        pt(k, -bw / 2.0, 0.0),
        pt(k, bw / 2.0, 0.0),
        pt(k, bw / 2.0, bh),
        pt(k, -bw / 2.0, bh),
    ];
    let gc = pt(k, 0.0, bh / 2.0);
    let gg = p.gr();
    let poids = p.masse_planc() * gg;
    let ech = p.ech();
    let lmax = dl * 0.42;
    let u = if poids / ech * b.u > lmax {
        lmax * ech / poids
    } else {
        b.u
    };
    let l = |f: f32| f / ech * u;
    let (pt_, pn) = (poids * al.sin(), poids * al.cos());
    let pointe_p = (gc.0, gc.1 + l(poids));
    let mut vecs = vec![("P", ORANGE, gc, pointe_p, false, poids)];
    if p.decomposer {
        vecs.push((
            "P_T",
            ORANGE,
            gc,
            (gc.0 - l(pt_) * t.0, gc.1 - l(pt_) * t.1),
            true,
            pt_,
        ));
        vecs.push((
            "P_N",
            ORANGE,
            gc,
            (gc.0 - l(pn) * n.0, gc.1 - l(pn) * n.1),
            true,
            pn,
        ));
    }
    let kr = pt(k, bw * 0.2, 0.0);
    vecs.push((
        "R_N",
        CIEL,
        kr,
        (kr.0 + l(pn) * n.0, kr.1 + l(pn) * n.1),
        false,
        pn,
    ));
    if p.frottements {
        let kf = pt(k, -bw * 0.1, 0.0);
        vecs.push((
            "f",
            VERT,
            kf,
            (kf.0 + l(pt_) * t.0, kf.1 + l(pt_) * t.1),
            false,
            pt_,
        ));
    }
    let barre_y = yb + b.fs * 1.9;
    let col_x = if large { zx + zw + b.m } else { b.m };
    let col_w = if large {
        w - col_x - b.m
    } else {
        w - 2.0 * b.m
    };
    let col_y = if large { zy } else { barre_y + b.fs * 1.0 };
    let mut lignes = vec![Ligne::Titre("Bloc sur un plan incliné".into())];
    for &(nom, col, _, _, tir, v) in &vecs {
        lignes.push(Ligne::Vect {
            nom: nom.into(),
            couleur: col,
            valeur: format!("{} N", sig(v as f64, 3)),
            tirets: tir,
        });
    }
    let deg = nombre(p.angle_planc() as f64, 1);
    let m = nombre(p.masse_planc() as f64, 3);
    let gs = nombre(gg as f64, 2);
    pousser_texte(
        &mut lignes,
        &format!("P = m · g = {m} × {gs} = {} N", sig(poids as f64, 3)),
        col_w,
        b.fs,
        ENCRE,
        false,
    );
    if p.decomposer {
        pousser_texte(
            &mut lignes,
            &format!(
                "P_{{T}} = P · sin α = {} × sin {deg}° = {} N",
                sig(poids as f64, 3),
                sig(pt_ as f64, 3)
            ),
            col_w,
            b.fs,
            ENCRE,
            false,
        );
        pousser_texte(
            &mut lignes,
            &format!(
                "P_{{N}} = P · cos α = {} × cos {deg}° = {} N",
                sig(poids as f64, 3),
                sig(pn as f64, 3)
            ),
            col_w,
            b.fs,
            ENCRE,
            false,
        );
    }
    pousser_texte(
        &mut lignes,
        &format!(
            "R_{{N}} = P · cos α = {} N (le bloc ne s'enfonce pas dans le plan)",
            sig(pn as f64, 3)
        ),
        col_w,
        b.fs,
        ENCRE2,
        false,
    );
    if p.frottements {
        pousser_texte(&mut lignes, &format!("f = P · sin α = {} N : les forces se compensent, le bloc reste immobile (principe d'inertie).", sig(pt_ as f64, 3)), col_w, b.fs, VERT, true);
    } else {
        pousser_texte(
            &mut lignes,
            &format!("Sans frottement, les forces ne se compensent pas : le bloc glisse en accélérant, a = g · sin α = {} m/s².", sig((gg * al.sin()) as f64, 3)),
            col_w,
            b.fs,
            ROUGE,
            true,
        );
    }
    let bas_col = col_y + lignes.len() as f32 * lh(b.fs);
    let h = (barre_y + b.fs * 0.6).max(bas_col) + b.m;
    GeoP {
        b,
        zx,
        zw,
        a,
        sommet,
        yb,
        coins,
        k,
        gc,
        u,
        vecs,
        pointe_p,
        barre_y,
        col_x,
        col_y,
        lignes,
        h,
    }
}

fn svg_plan(p: &Props, w: f32, h: f32) -> String {
    let g = geo_plan(p, w);
    let b = &g.b;
    let fs = b.fs;
    let mut s = entete(p, w, h, b);
    s += r##"<defs><linearGradient id="mecanique-plan" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#EDE6DC"/><stop offset="1" stop-color="#DCD3C6"/></linearGradient></defs>"##;
    s += &hachures_sol(g.zx + 4.0, g.zx + g.zw - 4.0, g.yb);
    s += &format!(
        r#"<path d="M{} {} L{} {} L{} {} Z" fill="url(#mecanique-plan)" stroke="{ENCRE2}" stroke-width="1.5" stroke-linejoin="round"/>"#,
        c(g.a.0),
        c(g.a.1),
        c(g.sommet.0),
        c(g.sommet.1),
        c(g.sommet.0),
        c(g.yb)
    );
    let al = p.angle_planc().to_radians();
    // Angle droit et angle α à la base.
    if g.yb - g.sommet.1 > 14.0 {
        let q = fs * 0.7;
        s += &format!(
            r#"<path d="M{} {} V{} H{}" fill="none" stroke="{ENCRE2}" stroke-width="1"/>"#,
            c(g.sommet.0 - q),
            c(g.yb),
            c(g.yb - q),
            c(g.sommet.0)
        );
    }
    if al > 0.01 {
        let ra = g.zw * 0.13;
        s += &format!(
            r#"<path d="M{} {} A{} {} 0 0 0 {} {}" fill="none" stroke="{ENCRE}" stroke-width="1.2"/>"#,
            c(g.a.0 + ra),
            c(g.a.1),
            c(ra),
            c(ra),
            c(g.a.0 + ra * al.cos()),
            c(g.a.1 - ra * al.sin())
        );
        s += &texte(
            g.a.0 + (ra + fs * 0.9) * (al / 2.0).cos(),
            g.a.1 - (ra + fs * 0.4) * (al / 2.0).sin() + fs * 0.35,
            fs,
            ENCRE,
            "start",
            true,
            &format!("α = {}°", nombre(p.angle_planc() as f64, 1)),
        );
    }
    // Bloc.
    let cs = g.coins;
    s += &format!(
        r##"<defs><linearGradient id="mecanique-bloc-plan" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#F5CC97"/><stop offset="1" stop-color="#DB9852"/></linearGradient></defs><path d="M{} {} L{} {} L{} {} L{} {} Z" fill="url(#mecanique-bloc-plan)" stroke="#A8692C" stroke-width="1.5" stroke-linejoin="round"/>"##,
        c(cs[0].0),
        c(cs[0].1),
        c(cs[1].0),
        c(cs[1].1),
        c(cs[2].0),
        c(cs[2].1),
        c(cs[3].0),
        c(cs[3].1)
    );
    // Parallélogramme de décomposition.
    if p.decomposer && g.vecs.len() >= 3 {
        let (pt_, pn) = (g.vecs[1].3, g.vecs[2].3);
        s += &format!(
            r#"<path d="M{} {} L{} {} L{} {}" fill="none" stroke="{ENCRE2}" stroke-width="1" stroke-dasharray="3 3"/>"#,
            c(pt_.0),
            c(pt_.1),
            c(g.pointe_p.0),
            c(g.pointe_p.1),
            c(pn.0),
            c(pn.1)
        );
        // Angle α entre P et P_N.
        if al > 0.05 {
            let lp = ((g.pointe_p.1 - g.gc.1) * 0.4).max(fs);
            let (ex, ey) = (g.gc.0 + lp * al.sin(), g.gc.1 + lp * al.cos());
            s += &format!(
                r#"<path d="M{} {} A{} {} 0 0 0 {} {}" fill="none" stroke="{ENCRE}" stroke-width="1"/>"#,
                c(g.gc.0),
                c(g.gc.1 + lp),
                c(lp),
                c(lp),
                c(ex),
                c(ey)
            );
            s += &texte(
                g.gc.0 + (lp + fs * 0.6) * (al / 2.0).sin(),
                g.gc.1 + (lp + fs * 0.6) * (al / 2.0).cos() + fs * 0.35,
                fs * 0.9,
                ENCRE,
                "start",
                true,
                "α",
            );
        }
    }
    let ep = (fs * 0.22).max(2.0);
    for &(nom, col, o, e, tir, _) in &g.vecs {
        let (dx, dy) = (e.0 - o.0, e.1 - o.1);
        let l = (dx * dx + dy * dy).sqrt();
        if l < 1.0 {
            continue;
        }
        s += &fleche(
            o.0,
            o.1,
            e.0,
            e.1,
            col,
            if tir { ep * 0.75 } else { ep },
            tir,
        );
        let (ux, uy) = (dx / l, dy / l);
        s += &vecteur(
            e.0 + ux * fs * 1.1 - uy * fs * 0.5,
            e.1 + uy * fs * 1.1 + ux * fs * 0.5 + fs * 0.4,
            fs * 0.95,
            col,
            "middle",
            nom,
        )
        .0;
    }
    s += &format!(
        r##"<circle cx="{}" cy="{}" r="2.6" fill="#FFFFFF" stroke="{ENCRE}" stroke-width="1.4"/>"##,
        c(g.gc.0),
        c(g.gc.1)
    );
    s += &format!(
        r#"<circle cx="{}" cy="{}" r="2.2" fill="{ENCRE}"/>"#,
        c(g.k.0),
        c(g.k.1)
    );
    s += &barre_echelle(
        g.zx + 2.0,
        g.barre_y,
        fs,
        g.u,
        "Échelle :",
        &format!("{} N", sig(p.ech() as f64, 3)),
    );
    s += &rendre_lignes(&g.lignes, g.col_x, g.col_y, fs);
    s
}

// ─────────────────────────────── Contrat ───────────────────────────────

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let (w, h) = (sain(w, 400.0), sain(h, 300.0));
    match p.mode {
        Mode::Forces => svg_forces(p, w, h),
        Mode::Chrono => svg_chrono(p, w, h),
        Mode::Tir => svg_tir(p, w, h),
        Mode::Plan => svg_plan(p, w, h),
    }
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let w = sain(w, 400.0);
    let h = match p.mode {
        Mode::Forces => geo_forces(p, w).h,
        Mode::Chrono => geo_chrono(p, w).h,
        Mode::Tir => geo_tir(p, w).h,
        Mode::Plan => geo_plan(p, w).h,
    };
    sain(h, w * 0.6)
}

/// Point le plus proche du pointeur parmi `pts`, à moins de `r` pixels.
fn plus_proche(pts: &[(f32, f32)], x: f32, y: f32, r: f32) -> Option<usize> {
    pts.iter()
        .enumerate()
        .map(|(i, &(px, py))| (i, (px - x).powi(2) + (py - y).powi(2)))
        .filter(|&(_, d)| d <= r * r)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

fn dist_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 1e-6 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}

fn arrondi(v: f32, pas: f32) -> f32 {
    if pas > 0.0 {
        (v / pas).round() * pas
    } else {
        v
    }
}

impl super::Vivant for Props {
    fn poignees(&self, w: f32, _h: f32) -> Vec<Poignee> {
        let w = sain(w, 400.0);
        match self.mode {
            Mode::Forces => {
                let g = geo_forces(self, w);
                self.forces
                    .iter()
                    .enumerate()
                    .map(|(i, f)| {
                        Poignee::new(
                            i,
                            g.pointes[i].0,
                            g.pointes[i].1,
                            FormePoignee::Rond,
                            format!(
                                "Tirer la force {} : direction et valeur",
                                nom_force(f).replace('_', "")
                            ),
                        )
                    })
                    .collect()
            }
            Mode::Tir => {
                let g = geo_tir(self, w);
                vec![
                    Poignee::new(
                        0,
                        g.pointe.0,
                        g.pointe.1,
                        FormePoignee::Rond,
                        "Vitesse initiale v0 : valeur et angle de tir",
                    ),
                    Poignee::new(
                        1,
                        g.lanc.0,
                        g.lanc.1,
                        FormePoignee::Vertical,
                        "Hauteur de lancement h0",
                    ),
                ]
            }
            Mode::Plan => {
                let g = geo_plan(self, w);
                vec![
                    Poignee::new(
                        0,
                        g.sommet.0,
                        g.sommet.1,
                        FormePoignee::Rond,
                        "Incliner le plan (angle α)",
                    ),
                    Poignee::new(
                        1,
                        g.pointe_p.0,
                        g.pointe_p.1,
                        FormePoignee::Vertical,
                        "Masse du bloc (P = m · g)",
                    ),
                ]
            }
            Mode::Chrono => Vec::new(),
        }
    }

    fn deplacer(&mut self, id: usize, x: f32, y: f32, w: f32, _h: f32) -> bool {
        let (x, y, w) = (fini(x), fini(y), sain(w, 400.0));
        let avant = self.clone();
        match self.mode {
            Mode::Forces => {
                if id >= self.forces.len() {
                    return false;
                }
                let g = geo_forces(self, w);
                let (px, py) = g.pts[id];
                let (dx, dy) = (x - px, py - y);
                let l = (dx * dx + dy * dy).sqrt().min(g.rmax);
                let ech = self.ech();
                let f = &mut self.forces[id];
                if l > 2.0 {
                    f.angle = norm360(arrondi(dy.atan2(dx).to_degrees(), 5.0));
                    if f.angle >= 359.99 {
                        f.angle = 0.0;
                    }
                }
                f.intensite =
                    arrondi(l / g.u * ech, (joli(ech as f64 / 20.0) as f32).max(0.01)).max(0.0);
            }
            Mode::Tir => {
                let g = geo_tir(self, w);
                match id {
                    0 => {
                        let (dx, dy) = (x - g.lanc.0, g.lanc.1 - y);
                        let l = (dx * dx + dy * dy).sqrt();
                        self.v0 = arrondi((l / g.uv).clamp(0.0, 100.0), 0.1);
                        if l > 3.0 {
                            self.alpha = dy.atan2(dx).to_degrees().clamp(-80.0, 90.0).round();
                        }
                    }
                    1 => self.h0 = arrondi(((g.oy - y) / g.k.max(1e-6)).clamp(0.0, 5000.0), 0.1),
                    _ => return false,
                }
            }
            Mode::Plan => {
                let g = geo_plan(self, w);
                match id {
                    0 => {
                        self.angle_plan = (g.yb - y)
                            .atan2((x - g.a.0).max(0.0))
                            .to_degrees()
                            .clamp(0.0, 60.0)
                            .round()
                    }
                    1 => {
                        let l = (y - g.gc.1).max(0.0);
                        let poids = l / g.u * self.ech();
                        self.masse_plan =
                            arrondi((poids / self.gr()).clamp(0.01, 1.0e5), 0.1).max(0.1);
                    }
                    _ => return false,
                }
            }
            Mode::Chrono => return false,
        }
        *self != avant
    }

    fn cliquer(&mut self, x: f32, y: f32, w: f32, _h: f32) -> bool {
        if self.mode != Mode::Chrono {
            return false;
        }
        let g = geo_chrono(self, sain(w, 400.0));
        let r = (g.b.fs * 1.1).max(9.0);
        match plus_proche(&g.pts, fini(x), fini(y), r) {
            Some(i) if i >= 1 && i + 1 < g.pts.len() => {
                let i = i as u32;
                if let Some(k) = self.vitesses.iter().position(|&v| v == i) {
                    self.vitesses.remove(k);
                } else {
                    self.vitesses.push(i);
                }
                true
            }
            _ => false,
        }
    }

    fn survol(&self, x: f32, y: f32, w: f32, _h: f32) -> Option<String> {
        let (x, y, w) = (fini(x), fini(y), sain(w, 400.0));
        match self.mode {
            Mode::Chrono => {
                let g = geo_chrono(self, w);
                let i = plus_proche(&g.pts, x, y, (g.b.fs * 1.1).max(9.0))?;
                Some(if i == 0 || i + 1 == g.pts.len() {
                    format!(
                        "M{i} : vitesse non calculable (il faut le point avant et le point après)"
                    )
                } else if self.vitesses.contains(&(i as u32)) {
                    format!("Masquer le calcul de la vitesse en M{i}")
                } else {
                    format!("Afficher le vecteur vitesse en M{i}")
                })
            }
            Mode::Forces => {
                let g = geo_forces(self, w);
                for (i, f) in self.forces.iter().enumerate() {
                    if dist_segment((x, y), g.pts[i], g.pointes[i]) < 6.0 {
                        return Some(format!(
                            "{} : {} N, {}",
                            nom_force(f).replace('_', ""),
                            sig(f_int(f) as f64, 3),
                            direction(f.angle)
                        ));
                    }
                }
                None
            }
            _ => None,
        }
    }
}

// ─────────────────────────────── Panneau ───────────────────────────────

fn hex(s: &str) -> egui::Color32 {
    let s = s.trim_start_matches('#');
    let v = |i: usize| u8::from_str_radix(s.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    egui::Color32::from_rgb(v(0), v(2), v(4))
}

fn champ_v(
    ui: &mut egui::Ui,
    libelle: &str,
    v: &mut f32,
    min: f32,
    max: f32,
    pas: f64,
    unite: &str,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(libelle);
        ui.add(
            egui::DragValue::new(v)
                .range(min..=max)
                .speed(pas)
                .suffix(unite),
        )
        .changed()
    })
    .inner
}

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Situation");
    ui.horizontal_wrapped(|ui| {
        for (m, lib) in [
            (Mode::Forces, "Forces"),
            (Mode::Chrono, "Chronophotographie"),
            (Mode::Tir, "Chute / tir"),
            (Mode::Plan, "Plan incliné"),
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
        Mode::Forces => {
            section(ui, "Objet");
            ui.horizontal_wrapped(|ui| {
                for (o, lib) in [
                    (Objet::Bloc, "Bloc"),
                    (Objet::Balle, "Balle"),
                    (Objet::Personnage, "Personnage"),
                ] {
                    if chip(ui, lib, p.objet == o).clicked() && p.objet != o {
                        p.objet = o;
                        ch = true;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Système");
                ch |= ui
                    .add(egui::TextEdit::singleline(&mut p.systeme).desired_width(150.0))
                    .changed();
            });
            ch |= toggle(ui, &mut p.sol, "Support (sol, table)").changed();
            section(ui, "Forces");
            let mut suppr = None;
            for (i, f) in p.forces.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (r, _) = ui
                                .allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                            ui.painter().circle_filled(r.center(), 5.0, hex(couleur(i)));
                            ui.label("Nom");
                            ch |= ui
                                .add(egui::TextEdit::singleline(&mut f.nom).desired_width(50.0))
                                .on_hover_text("R_N s'écrit R indice N")
                                .changed();
                            if ui.small_button("Supprimer").clicked() {
                                suppr = Some(i);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Exercée par");
                            ch |= ui
                                .add(egui::TextEdit::singleline(&mut f.acteur).desired_width(110.0))
                                .changed();
                        });
                        ch |= toggle(ui, &mut f.contact, "Action de contact").changed();
                        let avant = f.point;
                        egui::ComboBox::from_id_salt(("mecanique-point", i))
                            .selected_text(f.point.libelle())
                            .show_ui(ui, |ui| {
                                for pt in PointApp::TOUS {
                                    ui.selectable_value(&mut f.point, pt, pt.libelle());
                                }
                            });
                        ch |= f.point != avant;
                        ch |= champ_v(ui, "Direction", &mut f.angle, 0.0, 360.0, 1.0, " °");
                        ch |= champ_v(ui, "Valeur", &mut f.intensite, 0.0, 1.0e6, 0.1, " N");
                    });
                });
            }
            if let Some(i) = suppr {
                p.forces.remove(i);
                ch = true;
            }
            if p.forces.len() < 7 && ui.button("+ Ajouter une force").clicked() {
                p.forces.push(Force::default());
                ch = true;
            }
            section(ui, "Affichage");
            ch |= champ_v(ui, "1 cm ↔", &mut p.echelle, 0.01, 1.0e6, 0.5, " N");
            ch |= toggle(ui, &mut p.resultante, "Somme des forces").changed();
            ch |= toggle(ui, &mut p.legende, "Caractéristiques des forces").changed();
            ch |= toggle(ui, &mut p.doi, "Diagramme objet-interaction").changed();
        }
        Mode::Chrono => {
            section(ui, "Mouvement");
            ui.horizontal_wrapped(|ui| {
                for (m, lib) in [
                    (Mouvement::Uniforme, "Uniforme"),
                    (Mouvement::Accelere, "Accéléré"),
                    (Mouvement::Ralenti, "Ralenti"),
                    (Mouvement::Circulaire, "Circulaire"),
                    (Mouvement::Parabolique, "Parabolique"),
                ] {
                    if chip(ui, lib, p.mouvement == m).clicked() && p.mouvement != m {
                        p.mouvement = m;
                        ch = true;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Positions");
                ch |= ui
                    .add(egui::DragValue::new(&mut p.points).range(3..=30))
                    .changed();
            });
            ch |= champ_v(ui, "τ", &mut p.tau, 0.001, 10.0, 0.005, " s");
            ch |= champ_v(
                ui,
                if p.mouvement == Mouvement::Accelere || p.mouvement == Mouvement::Ralenti {
                    "Vitesse initiale"
                } else {
                    "Vitesse"
                },
                &mut p.vitesse,
                0.01,
                1000.0,
                0.05,
                " m/s",
            );
            if matches!(p.mouvement, Mouvement::Accelere | Mouvement::Ralenti) {
                ch |= champ_v(
                    ui,
                    "Accélération",
                    &mut p.acceleration,
                    0.0,
                    1000.0,
                    0.1,
                    " m/s²",
                );
            }
            if p.mouvement == Mouvement::Circulaire {
                ch |= champ_v(ui, "Rayon", &mut p.rayon, 0.001, 1.0e4, 0.01, " m");
            }
            if p.mouvement == Mouvement::Parabolique {
                ch |= champ_v(
                    ui,
                    "Angle de lancer",
                    &mut p.angle_chrono,
                    -80.0,
                    90.0,
                    1.0,
                    " °",
                );
            }
            section(ui, "Vitesses");
            ch |= toggle(ui, &mut p.toutes_vitesses, "Tous les vecteurs vitesse").changed();
            ui.label(
                egui::RichText::new("Cliquer un point sur la fiche pour y calculer la vitesse.")
                    .size(11.5)
                    .weak(),
            );
            if !p.vitesses.is_empty() && ui.button("Effacer les calculs de vitesse").clicked() {
                p.vitesses.clear();
                ch = true;
            }
        }
        Mode::Tir => {
            section(ui, "Lancement");
            ch |= champ_v(ui, "v0", &mut p.v0, 0.0, 100.0, 0.1, " m/s");
            ch |= champ_v(ui, "α", &mut p.alpha, -80.0, 90.0, 1.0, " °");
            ch |= champ_v(ui, "h0", &mut p.h0, 0.0, 5000.0, 0.1, " m");
            ch |= champ_v(ui, "g", &mut p.g, 0.1, 100.0, 0.01, " N/kg");
            ui.horizontal_wrapped(|ui| {
                for (v, lib) in [(9.81, "Terre"), (1.62, "Lune"), (3.71, "Mars")] {
                    if chip(ui, lib, (p.g - v).abs() < 0.005).clicked() {
                        p.g = v;
                        ch = true;
                    }
                }
            });
            section(ui, "Affichage");
            ui.horizontal(|ui| {
                ui.label("Positions");
                ch |= ui
                    .add(egui::DragValue::new(&mut p.positions).range(2..=40))
                    .changed();
            });
            ch |= toggle(ui, &mut p.vecteurs_vitesse, "Vecteurs vitesse").changed();
            ch |= champ_v(ui, "1 cm ↔", &mut p.echelle_v, 0.01, 1.0e4, 0.5, " m/s");
            ch |= toggle(ui, &mut p.energie, "Barres d'énergie").changed();
            if p.energie {
                ch |= champ_v(ui, "Masse", &mut p.masse, 0.001, 1.0e5, 0.05, " kg");
            }
        }
        Mode::Plan => {
            section(ui, "Plan incliné");
            ch |= champ_v(ui, "Angle α", &mut p.angle_plan, 0.0, 60.0, 1.0, " °");
            ch |= champ_v(ui, "Masse", &mut p.masse_plan, 0.01, 1.0e5, 0.1, " kg");
            ch |= champ_v(ui, "g", &mut p.g, 0.1, 100.0, 0.01, " N/kg");
            ch |= toggle(ui, &mut p.frottements, "Frottements (bloc immobile)").changed();
            ch |= toggle(ui, &mut p.decomposer, "Décomposer le poids").changed();
            ch |= champ_v(ui, "1 cm ↔", &mut p.echelle, 0.01, 1.0e6, 0.5, " N");
        }
    }
    ch
}

// ─────────────────────────────── Exemples ───────────────────────────────

pub fn exemples() -> Vec<Exemple<Props>> {
    let d = Props::default();
    vec![
        exemple(
            "Livre posé sur une table",
            "Deux forces qui se compensent : principe d'inertie",
            d.clone(),
        ),
        exemple(
            "Boule suspendue à un fil",
            "Poids et tension du fil, avec le diagramme objet-interaction",
            Props {
                objet: Objet::Balle,
                systeme: "la boule".into(),
                sol: false,
                forces: vec![
                    force("P", "Terre", false, PointApp::Centre, 270.0, 2.0),
                    force("T", "Fil", true, PointApp::Haut, 90.0, 2.0),
                ],
                echelle: 1.0,
                ..d.clone()
            },
        ),
        exemple(
            "Luge tirée par une corde",
            "Forces qui ne se compensent pas : la vitesse varie",
            Props {
                systeme: "la luge".into(),
                forces: vec![
                    force("P", "Terre", false, PointApp::Centre, 270.0, 100.0),
                    force("R_N", "Neige", true, PointApp::Bas, 90.0, 75.0),
                    force("F", "Corde", true, PointApp::Droite, 30.0, 50.0),
                    force(
                        "f",
                        "Neige (frottements)",
                        true,
                        PointApp::Gauche,
                        180.0,
                        20.0,
                    ),
                ],
                echelle: 25.0,
                ..d.clone()
            },
        ),
        exemple(
            "Parachutiste à vitesse constante",
            "Poids et résistance de l'air se compensent",
            Props {
                objet: Objet::Personnage,
                systeme: "le parachutiste".into(),
                sol: false,
                forces: vec![
                    force("P", "Terre", false, PointApp::Centre, 270.0, 800.0),
                    force("F_air", "Air", true, PointApp::Haut, 90.0, 800.0),
                ],
                echelle: 200.0,
                ..d.clone()
            },
        ),
        exemple(
            "Chronophotographie : mouvement uniforme",
            "Points équidistants, vitesse constante",
            Props {
                mode: Mode::Chrono,
                mouvement: Mouvement::Uniforme,
                vitesses: vec![3, 6],
                ..d.clone()
            },
        ),
        exemple(
            "Chronophotographie : mouvement accéléré",
            "Calcul de vitesses v = M(i−1)M(i+1) / 2τ",
            Props {
                mode: Mode::Chrono,
                mouvement: Mouvement::Accelere,
                vitesse: 0.3,
                acceleration: 6.0,
                points: 10,
                tau: 0.05,
                toutes_vitesses: true,
                vitesses: vec![2, 7],
                ..d.clone()
            },
        ),
        exemple(
            "Mouvement circulaire uniforme",
            "La vitesse garde sa valeur mais change de direction",
            Props {
                mode: Mode::Chrono,
                mouvement: Mouvement::Circulaire,
                vitesse: 0.8,
                rayon: 0.25,
                points: 12,
                tau: 0.15,
                toutes_vitesses: true,
                vitesses: vec![3],
                ..d.clone()
            },
        ),
        exemple(
            "Chronophotographie d'un ballon lancé",
            "Trajectoire parabolique",
            Props {
                mode: Mode::Chrono,
                mouvement: Mouvement::Parabolique,
                vitesse: 5.0,
                angle_chrono: 55.0,
                points: 14,
                tau: 0.06,
                toutes_vitesses: true,
                vitesses: vec![],
                ..d.clone()
            },
        ),
        exemple(
            "Tir parabolique à 45°",
            "Portée R = v0² sin(2α) / g et flèche",
            Props {
                mode: Mode::Tir,
                ..d.clone()
            },
        ),
        exemple(
            "Lancer depuis une falaise",
            "Hauteur initiale et énergies Ec, Epp, Em",
            Props {
                mode: Mode::Tir,
                v0: 8.0,
                alpha: 20.0,
                h0: 15.0,
                energie: true,
                masse: 0.2,
                positions: 8,
                ..d.clone()
            },
        ),
        exemple(
            "Chute libre sans vitesse initiale",
            "Ec augmente, Epp diminue, Em se conserve",
            Props {
                mode: Mode::Tir,
                v0: 0.0,
                alpha: 0.0,
                h0: 20.0,
                energie: true,
                masse: 1.0,
                positions: 8,
                ..d.clone()
            },
        ),
        exemple(
            "Bloc retenu sur un plan incliné",
            "Poids décomposé, réaction normale et frottements",
            Props {
                mode: Mode::Plan,
                ..d.clone()
            },
        ),
        exemple(
            "Glissade sans frottement",
            "Le bloc accélère : a = g · sin α",
            Props {
                mode: Mode::Plan,
                frottements: false,
                angle_plan: 25.0,
                masse_plan: 3.0,
                echelle: 10.0,
                ..d
            },
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sciences::Vivant;

    fn proche(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn portee_sans_hauteur() {
        for (v0, a) in [(10.0, 45.0), (20.0, 30.0), (15.0, 60.0), (7.0, 10.0)] {
            let r = vol(v0, a, 0.0, 9.81).portee;
            let attendu = v0 * v0 * (2.0 * a as f64).to_radians().sin() / 9.81;
            assert!(proche(r, attendu, 1e-9), "{r} ≠ {attendu}");
        }
        let v = vol(10.0, 45.0, 0.0, 9.81);
        assert!(proche(v.portee, 10.1937, 1e-3));
        assert!(proche(v.fleche, 100.0 * 0.5 / (2.0 * 9.81), 1e-9));
        // Chute libre depuis 20 m : t = √(2h/g).
        let c = vol(0.0, 0.0, 20.0, 9.81);
        assert!(proche(c.t_sol, (40.0f64 / 9.81).sqrt(), 1e-9));
        assert!(proche(c.portee, 0.0, 1e-12));
    }

    #[test]
    fn vitesse_chronophotographie() {
        let p = Props {
            mode: Mode::Chrono,
            mouvement: Mouvement::Uniforme,
            vitesse: 1.5,
            tau: 0.04,
            ..Props::default()
        };
        let pos = positions_chrono(&p);
        let v = vitesses_chrono(&pos, p.tau_s());
        assert!(v[0].is_none() && v.last().unwrap().is_none());
        for x in v.iter().flatten() {
            assert!(proche(x.0, 1.5, 1e-9) && proche(x.1, 0.0, 1e-12));
        }
        // Accéléré : la différence centrée est exacte pour x = v0 t + a t² / 2.
        let p = Props {
            mouvement: Mouvement::Accelere,
            vitesse: 0.3,
            acceleration: 6.0,
            tau: 0.05,
            ..p
        };
        let pos = positions_chrono(&p);
        let v = vitesses_chrono(&pos, p.tau_s());
        for (i, x) in v.iter().enumerate() {
            if let Some(x) = x {
                assert!(proche(x.0, 0.3 + 6.0 * i as f64 * 0.05, 1e-6));
            }
        }
        // Circulaire uniforme : même valeur partout.
        let p = Props {
            mouvement: Mouvement::Circulaire,
            vitesse: 0.8,
            rayon: 0.25,
            tau: 0.05,
            ..p
        };
        let pos = positions_chrono(&p);
        let vs: Vec<f64> = vitesses_chrono(&pos, p.tau_s())
            .into_iter()
            .flatten()
            .map(|v| v.0.hypot(v.1))
            .collect();
        assert!(vs.windows(2).all(|w| proche(w[0], w[1], 1e-9)));
    }

    #[test]
    fn resultante_nulle() {
        let d = Props::default();
        assert!(est_equilibre(&d.forces));
        let (sx, sy) = somme_forces(&d.forces);
        assert!(sx.abs() < 1e-4 && sy.abs() < 1e-4);
        let luge = &exemples()[2].props;
        assert!(!est_equilibre(&luge.forces));
        // Trois forces à 120° de même valeur : somme nulle.
        let f = vec![
            force("A", "", true, PointApp::Centre, 90.0, 10.0),
            force("B", "", true, PointApp::Centre, 210.0, 10.0),
            force("C", "", true, PointApp::Centre, 330.0, 10.0),
        ];
        assert!(est_equilibre(&f));
    }

    #[test]
    fn energie_conservee() {
        let p = Props {
            mode: Mode::Tir,
            v0: 8.0,
            alpha: 20.0,
            h0: 15.0,
            masse: 0.2,
            ..Props::default()
        };
        let e = energies(&p);
        assert_eq!(e.len(), 3);
        for x in &e {
            assert!(proche(x.3, e[0].3, 1e-6));
        }
        assert!(proche(e[0].2, 0.2 * 9.81 * 15.0, 1e-4));
    }

    #[test]
    fn tous_les_dessins_sont_valides() {
        let mut cas: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        cas.push(Props::default());
        cas.push(Props {
            forces: vec![],
            ..Props::default()
        });
        cas.push(Props {
            forces: vec![force(
                "",
                "",
                true,
                PointApp::Droite,
                f32::NAN,
                f32::INFINITY,
            )],
            echelle: f32::NAN,
            ..Props::default()
        });
        cas.push(Props {
            forces: vec![force(
                "Énorme",
                "Machine",
                true,
                PointApp::Gauche,
                33.0,
                1.0e7,
            )],
            ..Props::default()
        });
        for m in [Mode::Chrono, Mode::Tir, Mode::Plan] {
            cas.push(Props {
                mode: m,
                tau: f32::NAN,
                vitesse: 0.0,
                v0: f32::NAN,
                g: 0.0,
                h0: -5.0,
                angle_plan: f32::INFINITY,
                masse_plan: 0.0,
                points: 0,
                positions: 0,
                titre: "Titre <&>".into(),
                ..Props::default()
            });
            cas.push(Props {
                mode: m,
                v0: 100.0,
                alpha: 90.0,
                h0: 5000.0,
                angle_plan: 60.0,
                masse_plan: 1.0e5,
                points: 30,
                energie: true,
                ..Props::default()
            });
            cas.push(Props {
                mode: m,
                v0: 30.0,
                alpha: -80.0,
                h0: 0.0,
                angle_plan: 0.0,
                mouvement: Mouvement::Ralenti,
                ..Props::default()
            });
        }
        cas.push(Props {
            mode: Mode::Chrono,
            mouvement: Mouvement::Circulaire,
            vitesse: 1000.0,
            rayon: 0.001,
            points: 30,
            toutes_vitesses: true,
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
            let json = serde_json::to_string(p).unwrap();
            let relu: Props = serde_json::from_str(&json).unwrap_or_default();
            let _ = relu;
        }
    }

    #[test]
    fn glisser_une_force() {
        let mut p = Props::default();
        let w = 520.0;
        let h = hauteur(&p, w);
        let g = geo_forces(&p, w);
        let (px, py) = g.pts[1];
        // On tire la réaction vers la droite, 3 cm de la figure : 15 N à l'échelle 5 N/cm.
        assert!(p.deplacer(1, px + 3.0 * g.u, py, w, h));
        assert!(proche(p.forces[1].angle as f64, 0.0, 1e-3));
        assert!(proche(p.forces[1].intensite as f64, 15.0, 0.3));
        assert!(!est_equilibre(&p.forces));
        // Retour vers le haut avec la valeur du poids : équilibre retrouvé.
        let l = 9.81 / p.ech() * geo_forces(&p, w).u;
        assert!(p.deplacer(1, px, py - l, w, h));
        assert!(proche(p.forces[1].angle as f64, 90.0, 1e-3));
        assert!(est_equilibre(&p.forces), "{:?}", p.forces[1]);
        // La poignée est bien à la pointe.
        let q = p.poignees(w, h);
        assert_eq!(q.len(), 2);
        assert!(!p.deplacer(9, 0.0, 0.0, w, h));
    }

    #[test]
    fn glisser_v0_et_plan() {
        let mut p = Props {
            mode: Mode::Tir,
            ..Props::default()
        };
        let w = 600.0;
        let h = hauteur(&p, w);
        let g = geo_tir(&p, w);
        let l = 20.0 * g.uv;
        let a = 30f32.to_radians();
        assert!(p.deplacer(0, g.lanc.0 + l * a.cos(), g.lanc.1 - l * a.sin(), w, h));
        assert!(proche(p.v0 as f64, 20.0, 0.11));
        assert!(proche(p.alpha as f64, 30.0, 0.5));
        let r = geo_tir(&p, w).vol.portee;
        assert!(proche(r, 400.0 * 60f64.to_radians().sin() / 9.81, 0.3));

        let mut p = Props {
            mode: Mode::Plan,
            ..Props::default()
        };
        let g = geo_plan(&p, w);
        let d = 200.0;
        let b = 40f32.to_radians();
        assert!(p.deplacer(0, g.a.0 + d * b.cos(), g.yb - d * b.sin(), w, h));
        assert!(proche(p.angle_plan as f64, 40.0, 0.01));
        // Le pointeur sous la base : angle nul, pas de NaN.
        p.deplacer(0, g.a.0 - 50.0, g.yb + 50.0, w, h);
        assert!(p.angle_plan.is_finite() && p.angle_plan >= 0.0);
    }

    #[test]
    fn clic_chronophotographie() {
        let mut p = Props {
            mode: Mode::Chrono,
            vitesses: vec![],
            ..Props::default()
        };
        let w = 520.0;
        let h = hauteur(&p, w);
        let g = geo_chrono(&p, w);
        let (x, y) = g.pts[3];
        assert!(p.survol(x, y, w, h).unwrap().contains("M3"));
        assert!(p.cliquer(x + 1.0, y, w, h));
        assert_eq!(p.vitesses, vec![3]);
        assert!(svg(&p, w, hauteur(&p, w)).contains("m/s"));
        assert!(p.cliquer(x, y, w, h));
        assert!(p.vitesses.is_empty());
        // Premier point : pas de vitesse calculable.
        let (x0, y0) = g.pts[0];
        assert!(!p.cliquer(x0, y0, w, h));
        assert!(!p.cliquer(-100.0, -100.0, w, h));
    }
}
