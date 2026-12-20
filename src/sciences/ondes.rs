//! Ondes et signaux : signal périodique sur un écran d'oscilloscope (période, amplitude,
//! fréquence, second signal décalé), spectres de la lumière (visible, domaines
//! électromagnétiques, raies d'émission et d'absorption) et onde progressive le long d'une corde.
//!
//! L'outil est « vivant » : on glisse un sommet du signal pour changer amplitude et période, le
//! second signal pour le décaler, un curseur sur le spectre pour lire la couleur, une crête de la
//! corde pour changer λ et l'amplitude, le temps pour faire avancer l'onde.

use super::*;
use crate::ui::widgets::{chip, section, toggle};
use std::f64::consts::PI;
use std::fmt::Write as _;

// ─────────────────────────────── Modèle ───────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    #[default]
    Signal,
    Spectre,
    Onde,
}

impl Mode {
    pub const TOUS: [Mode; 3] = [Mode::Signal, Mode::Spectre, Mode::Onde];
    pub fn libelle(self) -> &'static str {
        match self {
            Mode::Signal => "Signal périodique",
            Mode::Spectre => "Spectres",
            Mode::Onde => "Onde progressive",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Forme {
    #[default]
    Sinus,
    Carre,
    Triangle,
}

impl Forme {
    pub const TOUTES: [Forme; 3] = [Forme::Sinus, Forme::Carre, Forme::Triangle];
    pub fn libelle(self) -> &'static str {
        match self {
            Forme::Sinus => "Sinusoïdal",
            Forme::Carre => "Carré",
            Forme::Triangle => "Triangle",
        }
    }
    fn titre(self) -> &'static str {
        match self {
            Forme::Sinus => "signal sinusoïdal",
            Forme::Carre => "signal carré",
            Forme::Triangle => "signal triangulaire",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Spectre {
    #[default]
    Visible,
    Domaines,
    Emission,
    Absorption,
}

impl Spectre {
    pub const TOUS: [Spectre; 4] = [
        Spectre::Visible,
        Spectre::Domaines,
        Spectre::Emission,
        Spectre::Absorption,
    ];
    pub fn libelle(self) -> &'static str {
        match self {
            Spectre::Visible => "Lumière blanche",
            Spectre::Domaines => "Domaines EM",
            Spectre::Emission => "Émission",
            Spectre::Absorption => "Absorption",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Element {
    #[default]
    Hydrogene,
    Helium,
    Sodium,
    Mercure,
}

impl Element {
    pub const TOUS: [Element; 4] = [
        Element::Hydrogene,
        Element::Helium,
        Element::Sodium,
        Element::Mercure,
    ];
    pub fn nom(self) -> &'static str {
        match self {
            Element::Hydrogene => "hydrogène",
            Element::Helium => "hélium",
            Element::Sodium => "sodium",
            Element::Mercure => "mercure",
        }
    }
    pub fn symbole(self) -> &'static str {
        match self {
            Element::Hydrogene => "H",
            Element::Helium => "He",
            Element::Sodium => "Na",
            Element::Mercure => "Hg",
        }
    }
    fn article(self) -> &'static str {
        match self {
            Element::Sodium | Element::Mercure => "du ",
            _ => "de l'",
        }
    }
    /// Raies visibles : (longueur d'onde dans l'air en nm, intensité relative).
    pub fn raies(self) -> &'static [(f32, f32)] {
        match self {
            // Série de Balmer : Hα, Hβ, Hγ, Hδ.
            Element::Hydrogene => &[(410.17, 0.35), (434.05, 0.5), (486.13, 0.7), (656.28, 1.0)],
            Element::Helium => &[
                (402.62, 0.3),
                (447.15, 0.6),
                (471.31, 0.35),
                (492.19, 0.35),
                (501.57, 0.5),
                (587.56, 1.0),
                (667.82, 0.55),
                (706.52, 0.4),
            ],
            // Le doublet jaune D (589,0 et 589,6 nm) domine.
            Element::Sodium => &[
                (498.28, 0.25),
                (568.27, 0.3),
                (568.82, 0.35),
                (588.99, 1.0),
                (589.59, 0.95),
                (615.42, 0.3),
                (616.07, 0.3),
            ],
            Element::Mercure => &[
                (404.66, 0.6),
                (407.78, 0.3),
                (435.83, 0.9),
                (546.07, 1.0),
                (576.96, 0.7),
                (579.07, 0.7),
                (623.44, 0.15),
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub mode: Mode,
    // Signal périodique (voie 1)
    pub forme: Forme,
    /// Amplitude Um en volts.
    pub amplitude: f32,
    /// Période en millisecondes.
    pub periode: f32,
    /// Décalage (composante continue) en volts.
    pub decalage: f32,
    /// Nombre de périodes visibles en réglage automatique.
    pub periodes: f32,
    /// Sensibilité verticale en V/div (0 : automatique).
    pub sens_v: f32,
    /// Base de temps en ms/div (0 : automatique).
    pub sens_t: f32,
    // Voie 2
    pub second: bool,
    pub forme2: Forme,
    pub amplitude2: f32,
    /// Retard Δt de la voie 2 sur la voie 1, en ms.
    pub retard: f32,
    /// Flèches et cotes (T, Um, Δt).
    pub annotations: bool,
    // Spectres
    pub spectre: Spectre,
    pub element: Element,
    /// Curseur sur le spectre visible, en nm.
    pub curseur: f32,
    /// Curseur sur l'échelle des domaines : log₁₀ de λ en mètres.
    pub curseur_log: f32,
    pub montrer_curseur: bool,
    // Onde progressive
    /// Amplitude en cm.
    pub onde_amplitude: f32,
    /// Longueur d'onde λ en m.
    pub longueur_onde: f32,
    /// Période en s.
    pub onde_periode: f32,
    /// Instant t en s.
    pub instant: f32,
    /// Longueur de corde représentée, en m.
    pub corde: f32,
    /// Demi-hauteur de l'échelle verticale en cm (0 : automatique).
    pub onde_echelle: f32,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            mode: Mode::Signal,
            forme: Forme::Sinus,
            amplitude: 3.0,
            periode: 4.0,
            decalage: 0.0,
            periodes: 2.5,
            sens_v: 0.0,
            sens_t: 0.0,
            second: false,
            forme2: Forme::Sinus,
            amplitude2: 2.0,
            retard: 1.0,
            annotations: true,
            spectre: Spectre::Visible,
            element: Element::Hydrogene,
            curseur: 550.0,
            curseur_log: -6.3,
            montrer_curseur: true,
            onde_amplitude: 2.0,
            longueur_onde: 0.5,
            onde_periode: 0.5,
            instant: 3.0,
            corde: 2.0,
            onde_echelle: 0.0,
        }
    }
}

fn borne(v: f32, defaut: f32, min: f32, max: f32) -> f32 {
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        defaut
    }
}

/// Paramètres assainis du signal.
#[derive(Clone, Copy)]
struct Sig {
    a: f32,
    t: f32,
    off: f32,
    n: f32,
    a2: f32,
    tau: f32,
}

impl Props {
    fn sig(&self) -> Sig {
        let t = borne(self.periode, 4.0, 0.001, 1.0e6);
        Sig {
            a: borne(self.amplitude, 3.0, 0.001, 1000.0),
            t,
            off: borne(self.decalage, 0.0, -1000.0, 1000.0),
            n: borne(self.periodes, 2.5, 0.5, 40.0),
            a2: borne(self.amplitude2, 2.0, 0.001, 1000.0),
            tau: borne(self.retard, 0.0, 0.0, t),
        }
    }

    /// Sensibilités automatiques (V/div, ms/div) : 8 divisions verticales, 10 horizontales.
    fn auto(&self) -> (f32, f32) {
        let s = self.sig();
        let m = (s.off.abs() + s.a).max(if self.second { s.a2 } else { 0.0 });
        (joli_sup(m * 1.12 / 4.0), joli_sup(s.n * s.t / 10.0))
    }

    /// Sensibilités utilisées (réglées ou automatiques).
    pub fn echelles(&self) -> (f32, f32) {
        let (av, at) = self.auto();
        let v = if self.sens_v.is_finite() && self.sens_v > 0.0 {
            self.sens_v.clamp(1e-4, 1e4)
        } else {
            av
        };
        let t = if self.sens_t.is_finite() && self.sens_t > 0.0 {
            self.sens_t.clamp(1e-4, 1e6)
        } else {
            at
        };
        (v, t)
    }

    /// Le signal tient-il sur l'écran avec ces sensibilités ?
    fn tient(&self, sv: f32, st: f32) -> bool {
        let s = self.sig();
        let m = (s.off.abs() + s.a).max(if self.second { s.a2 } else { 0.0 });
        m <= 4.0 * sv * 0.98 && s.t * 1.25 <= 10.0 * st * 1.0001 && 10.0 * st / s.t <= 50.0
    }

    /// Fréquence de la voie 1 en hertz.
    pub fn frequence(&self) -> f32 {
        1000.0 / self.sig().t
    }

    /// Déphasage de la voie 2 en degrés (0 à 360).
    pub fn dephasage(&self) -> f32 {
        let s = self.sig();
        360.0 * s.tau / s.t
    }

    fn onde(&self) -> (f32, f32, f32, f32, f32) {
        (
            borne(self.onde_amplitude, 2.0, 0.01, 100.0),
            borne(self.longueur_onde, 0.5, 0.01, 100.0),
            borne(self.onde_periode, 0.5, 0.001, 1000.0),
            borne(self.instant, 3.0, 0.0, 1.0e5),
            borne(self.corde, 2.0, 0.1, 1000.0),
        )
    }

    fn echelle_onde(&self) -> f32 {
        let (a, ..) = self.onde();
        if self.onde_echelle.is_finite() && self.onde_echelle >= a {
            self.onde_echelle.min(1000.0)
        } else {
            joli_sup(a * 1.2)
        }
    }

    fn lambda_curseur(&self) -> f32 {
        borne(self.curseur, 550.0, 400.0, 800.0)
    }

    fn log_curseur(&self) -> f32 {
        borne(self.curseur_log, -6.3, LOG_MIN, LOG_MAX)
    }
}

/// Valeur d'un signal d'amplitude `a` à la phase réduite `x` = t / T.
pub fn valeur(forme: Forme, a: f64, x: f64) -> f64 {
    let ph = x.rem_euclid(1.0);
    match forme {
        Forme::Sinus => a * (2.0 * PI * ph).sin(),
        Forme::Carre => {
            if ph < 0.5 {
                a
            } else {
                -a
            }
        }
        Forme::Triangle => {
            if ph < 0.25 {
                4.0 * a * ph
            } else if ph < 0.75 {
                a * (2.0 - 4.0 * ph)
            } else {
                a * (4.0 * ph - 4.0)
            }
        }
    }
}

/// Plus petite valeur 1, 2, 5 × 10ⁿ au moins égale à `v`.
pub fn joli_sup(v: f32) -> f32 {
    let v = sain(v, 1.0);
    let e = 10f32.powf(v.log10().floor());
    for m in [1.0, 2.0, 5.0, 10.0] {
        if m * e >= v * 0.9999 {
            return m * e;
        }
    }
    10.0 * e
}

// ─────────────────────────────── Couleur de la lumière ───────────────────────────────

/// Couleur perçue d'une radiation monochromatique (λ en nm), en sRGB. Noir hors du visible.
/// Approximation classique (D. Bruton) avec atténuation aux bords du visible.
pub fn couleur(lambda: f32) -> (u8, u8, u8) {
    if !lambda.is_finite() || !(380.0..=800.0).contains(&lambda) {
        return (0, 0, 0);
    }
    let l = lambda;
    let (r, g, b) = if l < 440.0 {
        (-(l - 440.0) / 60.0, 0.0, 1.0)
    } else if l < 490.0 {
        (0.0, (l - 440.0) / 50.0, 1.0)
    } else if l < 510.0 {
        (0.0, 1.0, -(l - 510.0) / 20.0)
    } else if l < 580.0 {
        ((l - 510.0) / 70.0, 1.0, 0.0)
    } else if l < 645.0 {
        (1.0, -(l - 645.0) / 65.0, 0.0)
    } else {
        (1.0, 0.0, 0.0)
    };
    let fac = if l < 420.0 {
        0.3 + 0.7 * (l - 380.0) / 40.0
    } else if l <= 700.0 {
        1.0
    } else if l <= 780.0 {
        0.3 + 0.7 * (780.0 - l) / 80.0
    } else {
        0.3 * (800.0 - l) / 20.0
    };
    let c = |v: f32| -> u8 {
        let x = (v * fac).clamp(0.0, 1.0);
        (255.0 * x.powf(0.8)).round().clamp(0.0, 255.0) as u8
    };
    (c(r), c(g), c(b))
}

fn hex(c: (u8, u8, u8)) -> String {
    format!("#{:02X}{:02X}{:02X}", c.0, c.1, c.2)
}

/// Nom de la couleur perçue (λ en nm).
pub fn nom_couleur(lambda: f32) -> &'static str {
    match lambda {
        l if !l.is_finite() => "—",
        l if l < 400.0 => "ultraviolet (invisible)",
        l if l < 450.0 => "violet",
        l if l < 490.0 => "bleu",
        l if l < 570.0 => "vert",
        l if l < 590.0 => "jaune",
        l if l < 620.0 => "orange",
        l if l <= 800.0 => "rouge",
        _ => "infrarouge (invisible)",
    }
}

/// Bornes (log₁₀ λ en m) de l'échelle des domaines électromagnétiques.
const LOG_MIN: f32 = -12.0;
const LOG_MAX: f32 = 3.0;

/// Domaines électromagnétiques : (nom, nom court, λ min, λ max en m, couleur). Les frontières
/// sont conventionnelles.
const DOMAINES: [(&str, &str, f32, f32, &str); 7] = [
    ("rayons γ", "γ", 1e-12, 1e-11, "#8C7BB8"),
    ("rayons X", "X", 1e-11, 1e-8, "#A897CF"),
    ("ultraviolet", "UV", 1e-8, 4e-7, "#C6B8E6"),
    ("visible", "vis.", 4e-7, 8e-7, "#FFFFFF"),
    ("infrarouge", "IR", 8e-7, 1e-3, "#F2A7A0"),
    ("micro-ondes", "MO", 1e-3, 1.0, "#F5C58E"),
    ("ondes radio", "radio", 1.0, 1e3, "#F1DE9A"),
];

pub fn domaine(lambda_m: f32) -> &'static str {
    for d in DOMAINES {
        if lambda_m < d.3 {
            return d.0;
        }
    }
    "ondes radio"
}

// ─────────────────────────────── Formats ───────────────────────────────

fn n2(v: f32) -> String {
    format!("{:.2}", fini(v).clamp(-1.0e5, 1.0e5))
}

fn k_de(w: f32) -> f32 {
    (w / 520.0).clamp(0.74, 1.4)
}

fn moins(s: String) -> String {
    if let Some(r) = s.strip_prefix('-') {
        format!("−{r}")
    } else {
        s
    }
}

/// Nombre avec `n` chiffres significatifs, à la française.
fn sig(v: f64, n: i32) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    if v == 0.0 {
        return "0".into();
    }
    let d = (n - 1 - v.abs().log10().floor() as i32).clamp(0, 6) as usize;
    moins(nombre(v, d))
}

/// Durée donnée en ms, avec l'unité adaptée.
fn duree(ms: f32) -> String {
    let v = ms as f64;
    if v >= 1000.0 {
        format!("{} s", sig(v / 1000.0, 3))
    } else if v < 1.0 {
        format!("{} µs", sig(v * 1000.0, 3))
    } else {
        format!("{} ms", sig(v, 3))
    }
}

fn frequence(hz: f64) -> String {
    let pref = [
        (1e18, "EHz"),
        (1e15, "PHz"),
        (1e12, "THz"),
        (1e9, "GHz"),
        (1e6, "MHz"),
        (1e3, "kHz"),
    ];
    for (f, u) in pref {
        if hz >= f {
            return format!("{} {u}", sig(hz / f, 3));
        }
    }
    format!("{} Hz", sig(hz, 3))
}

fn longueur(m: f64) -> String {
    let pref = [
        (1.0e3, "km"),
        (1.0, "m"),
        (1e-3, "mm"),
        (1e-6, "µm"),
        (1e-9, "nm"),
    ];
    for (f, u) in pref {
        if m >= f * 0.9999 {
            return format!("{} {u}", sig(m / f, 3));
        }
    }
    format!("{} pm", sig(m / 1e-12, 3))
}

fn tension(v: f32) -> String {
    format!("{} V", sig(v as f64, 3))
}

fn ligne(
    s: &mut String,
    a: (f32, f32),
    b: (f32, f32),
    couleur: &str,
    ep: f32,
    tirets: Option<f32>,
    opacite: f32,
) {
    let dash = match tirets {
        Some(t) => format!(r#" stroke-dasharray="{} {}""#, n2(t * 1.3), n2(t)),
        None => String::new(),
    };
    let _ = write!(
        s,
        r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{couleur}" stroke-width="{}" stroke-linecap="round" stroke-opacity="{}"{dash}/>"#,
        n2(a.0),
        n2(a.1),
        n2(b.0),
        n2(b.1),
        n2(ep),
        n2(opacite.clamp(0.0, 1.0))
    );
}

fn tete(s: &mut String, x: f32, y: f32, dx: f32, dy: f32, taille: f32, couleur: &str) {
    let n = (dx * dx + dy * dy).sqrt();
    if !n.is_finite() || n < 1e-6 {
        return;
    }
    let (ux, uy) = (dx / n, dy / n);
    let (bx, by) = (x - ux * taille, y - uy * taille);
    let (px, py) = (-uy * taille * 0.42, ux * taille * 0.42);
    let _ = write!(
        s,
        r#"<polygon points="{},{} {},{} {},{}" fill="{couleur}"/>"#,
        n2(x),
        n2(y),
        n2(bx + px),
        n2(by + py),
        n2(bx - px),
        n2(by - py)
    );
}

/// Flèche double de a à b (cote).
fn cote(s: &mut String, a: (f32, f32), b: (f32, f32), couleur: &str, k: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = (dx * dx + dy * dy).sqrt();
    if l < 4.0 * k {
        return;
    }
    let t = (6.5 * k).min(l * 0.4);
    let (ux, uy) = (dx / l, dy / l);
    ligne(
        s,
        (a.0 + ux * t * 0.8, a.1 + uy * t * 0.8),
        (b.0 - ux * t * 0.8, b.1 - uy * t * 0.8),
        couleur,
        1.2 * k,
        None,
        1.0,
    );
    tete(s, b.0, b.1, dx, dy, t, couleur);
    tete(s, a.0, a.1, -dx, -dy, t, couleur);
}

/// Étiquette sur un petit fond (lisible sur l'écran sombre ou sur la courbe).
fn etiquette(
    s: &mut String,
    x: f32,
    y: f32,
    taille: f32,
    fond: &str,
    couleur: &str,
    contenu: &str,
) {
    let l = larg_etiquette(contenu, taille);
    let _ = write!(
        s,
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{fond}" fill-opacity="0.85"/>"#,
        n2(x - l / 2.0),
        n2(y - taille * 1.05),
        n2(l),
        n2(taille * 1.45),
        n2(taille * 0.4)
    );
    s.push_str(&texte(x, y, taille, couleur, "middle", true, contenu));
}

fn larg_etiquette(contenu: &str, taille: f32) -> f32 {
    contenu.chars().count() as f32 * taille * 0.58 + taille * 0.9
}

fn entete(s: &mut String, k: f32, w: f32, long: &str, court: &str) {
    let titre = if long.chars().count() as f32 * 13.5 * k * 0.52 <= w - 26.0 * k {
        long
    } else {
        court
    };
    let _ = write!(
        s,
        r#"<text x="{}" y="{}" font-family="{TITRES}" font-size="{}" font-weight="bold" fill="{ENCRE}">{}</text>"#,
        n2(13.0 * k),
        n2(19.0 * k),
        n2(13.5 * k),
        esc(titre)
    );
}

fn polyligne(s: &mut String, pts: &[(f32, f32)], couleur: &str, ep: f32, opacite: f32) {
    if pts.len() < 2 {
        return;
    }
    let mut d = String::with_capacity(pts.len() * 14);
    for (x, y) in pts {
        let _ = write!(d, "{},{} ", n2(*x), n2(*y));
    }
    let _ = write!(
        s,
        r#"<polyline points="{}" fill="none" stroke="{couleur}" stroke-width="{}" stroke-opacity="{}" stroke-linejoin="round" stroke-linecap="round"/>"#,
        d.trim_end(),
        n2(ep),
        n2(opacite)
    );
}

const HAUT_ENTETE: f32 = 28.0;
const VOIE1: &str = "#FFC93C";
const VOIE2: &str = "#4FD1FF";

fn y_infos(y: f32, i: usize, k: f32) -> f32 {
    y + 15.0 * k + i as f32 * 15.0 * k
}

fn haut_infos(n: usize, k: f32) -> f32 {
    8.0 * k + n as f32 * 15.0 * k
}

// ─────────────────────────────── Signal périodique ───────────────────────────────

struct GeoS {
    k: f32,
    ex0: f32,
    ey0: f32,
    div: f32,
    sv: f32,
    st: f32,
}

fn division(w: f32) -> f32 {
    let k = k_de(w);
    ((w - 28.0 * k) / 10.0).clamp(10.0, 54.0)
}

impl GeoS {
    fn new(p: &Props, w: f32) -> Self {
        let k = k_de(w);
        let div = division(w);
        let (sv, st) = p.echelles();
        GeoS {
            k,
            ex0: (w - 10.0 * div) / 2.0,
            ey0: HAUT_ENTETE * k + 6.0 * k,
            div,
            sv,
            st,
        }
    }
    fn larg(&self) -> f32 {
        10.0 * self.div
    }
    fn haut(&self) -> f32 {
        8.0 * self.div
    }
    fn tx(&self, t: f32) -> f32 {
        self.ex0 + t / self.st * self.div
    }
    fn vy(&self, v: f32) -> f32 {
        self.ey0 + 4.0 * self.div - v / self.sv * self.div
    }
    fn t_de(&self, x: f32) -> f32 {
        (x - self.ex0) / self.div * self.st
    }
    fn v_de(&self, y: f32) -> f32 {
        (self.ey0 + 4.0 * self.div - y) / self.div * self.sv
    }
}

/// Lignes d'informations sous l'écran : (texte, couleur).
fn infos_signal(p: &Props, w: f32) -> Vec<(String, &'static str)> {
    let s = p.sig();
    let (sv, st) = p.echelles();
    let large = w >= 460.0;
    let mut v = Vec::new();
    let per = format!(
        "T = {} · f = 1/T = {}",
        duree(s.t),
        frequence(1000.0 / s.t as f64)
    );
    let mut amp = format!("Um = {}", tension(s.a));
    if s.off != 0.0 {
        let _ = write!(amp, " · décalage {}", tension(s.off));
    }
    if large {
        v.push((
            format!(
                "Voie 1 : {}/div · base de temps : {}/div",
                tension(sv),
                duree(st)
            ),
            ENCRE2,
        ));
        v.push((format!("{per} · {amp}"), ENCRE));
    } else {
        v.push((format!("{}/div · {}/div", tension(sv), duree(st)), ENCRE2));
        v.push((per, ENCRE));
        v.push((amp, ENCRE));
    }
    if p.second {
        let phi = p.dephasage();
        let tau = format!("Δt = {}", duree(s.tau));
        let ph = format!(
            "φ = 2π·Δt/T = {}° ({} π rad)",
            nombre(phi as f64, 1),
            nombre((phi / 180.0) as f64, 2)
        );
        if large {
            v.push((
                format!("Voie 2 : Um = {} · retard {tau} · {ph}", tension(s.a2)),
                CIEL,
            ));
        } else {
            v.push((format!("Voie 2 : {tau}"), CIEL));
            v.push((ph, CIEL));
        }
    }
    v
}

fn svg_signal(p: &Props, w: f32, h: f32) -> String {
    let g = GeoS::new(p, w);
    let k = g.k;
    let s_ = p.sig();
    let mut s = carte(w, h);
    entete(
        &mut s,
        k,
        w,
        &format!("Oscillogramme : {}", p.forme.titre()),
        p.forme.libelle(),
    );
    if w >= 360.0 {
        s += &texte(
            w - 13.0 * k,
            19.0 * k,
            11.0 * k,
            ORANGE,
            "end",
            true,
            &format!("f = {}", frequence(1000.0 / s_.t as f64)),
        );
    }
    let (x0, y0, lw, lh) = (g.ex0, g.ey0, g.larg(), g.haut());
    // Boîtier et écran.
    let _ = write!(
        s,
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#2B2F35"/><rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#0F1317"/>"##,
        n2(x0 - 5.0 * k),
        n2(y0 - 5.0 * k),
        n2(lw + 10.0 * k),
        n2(lh + 10.0 * k),
        n2(9.0 * k),
        n2(x0),
        n2(y0),
        n2(lw),
        n2(lh),
        n2(4.0 * k)
    );
    let _ = write!(
        s,
        r#"<defs><clipPath id="ondes-ecran"><rect x="{}" y="{}" width="{}" height="{}" rx="{}"/></clipPath></defs>"#,
        n2(x0),
        n2(y0),
        n2(lw),
        n2(lh),
        n2(4.0 * k)
    );
    // Quadrillage.
    for i in 1..10 {
        let x = x0 + i as f32 * g.div;
        ligne(
            &mut s,
            (x, y0),
            (x, y0 + lh),
            if i == 5 { "#3D4955" } else { "#252E37" },
            if i == 5 { 1.0 } else { 0.8 },
            None,
            1.0,
        );
    }
    for j in 1..8 {
        let y = y0 + j as f32 * g.div;
        ligne(
            &mut s,
            (x0, y),
            (x0 + lw, y),
            if j == 4 { "#3D4955" } else { "#252E37" },
            if j == 4 { 1.0 } else { 0.8 },
            None,
            1.0,
        );
    }
    if g.div >= 16.0 {
        let (cx, cy) = (x0 + 5.0 * g.div, y0 + 4.0 * g.div);
        for i in 0..50 {
            let x = x0 + i as f32 * g.div / 5.0;
            ligne(
                &mut s,
                (x, cy - 2.5 * k),
                (x, cy + 2.5 * k),
                "#3D4955",
                0.8,
                None,
                1.0,
            );
        }
        for j in 0..40 {
            let y = y0 + j as f32 * g.div / 5.0;
            ligne(
                &mut s,
                (cx - 2.5 * k, y),
                (cx + 2.5 * k, y),
                "#3D4955",
                0.8,
                None,
                1.0,
            );
        }
    }

    s += r#"<g clip-path="url(#ondes-ecran)">"#;
    let n = (lw * 2.0).clamp(200.0, 2000.0) as usize;
    let tmax = 10.0 * g.st;
    let trace = |f: &dyn Fn(f64) -> f64| -> Vec<(f32, f32)> {
        (0..=n)
            .map(|i| {
                let t = tmax as f64 * i as f64 / n as f64;
                let v = f(t) as f32;
                (g.tx(t as f32), g.vy(v).clamp(y0 - 50.0, y0 + lh + 50.0))
            })
            .collect()
    };
    let f1 = |t: f64| s_.off as f64 + valeur(p.forme, s_.a as f64, t / s_.t as f64);
    let f2 = |t: f64| valeur(p.forme2, s_.a2 as f64, (t - s_.tau as f64) / s_.t as f64);
    let mut couches = vec![(trace(&f1), VOIE1)];
    if p.second {
        couches.insert(0, (trace(&f2), VOIE2));
    }
    for (pts, c) in &couches {
        polyligne(&mut s, pts, c, 5.0 * k, 0.16);
        polyligne(&mut s, pts, c, 1.8 * k, 1.0);
    }

    if p.annotations {
        let blanc = "#F2F4F6";
        let fond = "#0F1317";
        // Niveau moyen (décalage).
        ligne(
            &mut s,
            (x0, g.vy(s_.off)),
            (x0 + lw, g.vy(s_.off)),
            VOIE1,
            0.9 * k,
            Some(3.0 * k),
            0.45,
        );
        // Période T entre deux sommets successifs.
        let (ta, tb) = (s_.t / 4.0, 1.25 * s_.t);
        let ycr = g.vy(s_.off + s_.a);
        if tb <= tmax {
            let ya = (ycr - 11.0 * k).max(y0 + 15.0 * k);
            for t in [ta, tb] {
                ligne(
                    &mut s,
                    (g.tx(t), ycr),
                    (g.tx(t), ya - 3.0 * k),
                    blanc,
                    0.9 * k,
                    Some(2.5 * k),
                    0.7,
                );
            }
            cote(&mut s, (g.tx(ta), ya), (g.tx(tb), ya), blanc, k);
            etiquette(
                &mut s,
                (g.tx(ta) + g.tx(tb)) / 2.0,
                ya - 4.0 * k,
                9.5 * k,
                fond,
                blanc,
                &format!("T = {}", duree(s_.t)),
            );
        }
        // Amplitude Um : du niveau moyen au sommet.
        let xa = g.tx(ta);
        if g.vy(s_.off) - ycr > 8.0 * k {
            cote(&mut s, (xa, g.vy(s_.off)), (xa, ycr), VOIE1, k);
            let txt = format!("Um = {}", tension(s_.a));
            etiquette(
                &mut s,
                xa + 5.0 * k + larg_etiquette(&txt, 9.5 * k) / 2.0,
                (g.vy(s_.off) + ycr) / 2.0 + 3.0 * k,
                9.5 * k,
                fond,
                VOIE1,
                &txt,
            );
        }
        // Retard Δt entre deux fronts montants (passages par le niveau moyen).
        if p.second && s_.tau > 0.0 {
            let base = if s_.t + s_.tau <= tmax { s_.t } else { 0.0 };
            let (xa, xb) = (g.tx(base), g.tx(base + s_.tau));
            let yz = g.vy(0.0) + 10.0 * k;
            ligne(
                &mut s,
                (xa, g.vy(s_.off)),
                (xa, yz + 2.0 * k),
                VOIE1,
                0.9 * k,
                Some(2.5 * k),
                0.8,
            );
            ligne(
                &mut s,
                (xb, g.vy(0.0)),
                (xb, yz + 2.0 * k),
                VOIE2,
                0.9 * k,
                Some(2.5 * k),
                0.8,
            );
            cote(&mut s, (xa, yz), (xb, yz), blanc, k);
            etiquette(
                &mut s,
                (xa + xb) / 2.0,
                yz + 13.0 * k,
                9.5 * k,
                fond,
                blanc,
                &format!("Δt = {}", duree(s_.tau)),
            );
        }
    }
    s += "</g>";

    // Repères de voie à gauche de l'écran.
    let repere = |s: &mut String, v: f32, c: &str, n: &str, dx: f32| {
        let y = g.vy(v).clamp(y0 + 5.0 * k, y0 + lh - 5.0 * k);
        let _ = write!(
            s,
            r#"<polygon points="{},{} {},{} {},{}" fill="{c}"/>"#,
            n2(x0),
            n2(y - 5.0 * k),
            n2(x0 + 8.0 * k),
            n2(y),
            n2(x0),
            n2(y + 5.0 * k)
        );
        s.push_str(&texte(
            x0 + 10.0 * k + dx,
            y + 3.5 * k,
            8.0 * k,
            c,
            "start",
            true,
            n,
        ));
    };
    repere(&mut s, s_.off, VOIE1, "1", 0.0);
    if p.second {
        let dx = if (g.vy(s_.off) - g.vy(0.0)).abs() < 10.0 * k {
            8.0 * k
        } else {
            0.0
        };
        repere(&mut s, 0.0, VOIE2, "2", dx);
    }

    for (i, (t, c)) in infos_signal(p, w).iter().enumerate() {
        s += &texte(
            13.0 * k,
            y_infos(y0 + lh + 5.0 * k, i, k),
            10.0 * k,
            c,
            "start",
            i == 1,
            t,
        );
    }
    s
}

fn hauteur_signal(p: &Props, w: f32) -> f32 {
    let k = k_de(w);
    HAUT_ENTETE * k
        + 6.0 * k
        + 8.0 * division(w)
        + 5.0 * k
        + haut_infos(infos_signal(p, w).len(), k)
}

// ─────────────────────────────── Spectres ───────────────────────────────

struct GeoSp {
    k: f32,
    x0: f32,
    x1: f32,
    /// Haut et hauteur de la bande principale.
    yb: f32,
    hb: f32,
    /// Haut de la bande zoomée du visible (domaines).
    yz: f32,
    hz: f32,
}

fn haut_bande(w: f32) -> f32 {
    (w * 0.085).clamp(26.0, 68.0)
}

impl GeoSp {
    fn new(p: &Props, w: f32) -> Self {
        let k = k_de(w);
        let x0 = if w >= 360.0 { 34.0 * k } else { 12.0 * k };
        let x1 = w - x0;
        let yb = HAUT_ENTETE * k
            + if p.spectre == Spectre::Domaines {
                8.0 * k
            } else {
                30.0 * k
            };
        let hb = haut_bande(w);
        let yz = yb + hb + 34.0 * k;
        let hz = hb * 0.6;
        GeoSp {
            k,
            x0,
            x1,
            yb,
            hb,
            yz,
            hz,
        }
    }
    fn x_nm(&self, l: f32) -> f32 {
        self.x0 + (l - 400.0) / 400.0 * (self.x1 - self.x0)
    }
    fn nm_de(&self, x: f32) -> f32 {
        400.0 + (x - self.x0) / (self.x1 - self.x0).max(1.0) * 400.0
    }
    fn x_log(&self, lg: f32) -> f32 {
        self.x0 + (lg - LOG_MIN) / (LOG_MAX - LOG_MIN) * (self.x1 - self.x0)
    }
    fn log_de(&self, x: f32) -> f32 {
        LOG_MIN + (x - self.x0) / (self.x1 - self.x0).max(1.0) * (LOG_MAX - LOG_MIN)
    }
    /// Bas du dessin (avant les lignes d'information).
    fn bas(&self, p: &Props) -> f32 {
        match p.spectre {
            Spectre::Domaines => self.yz + self.hz + 18.0 * self.k,
            Spectre::Visible => self.yb + self.hb + 36.0 * self.k,
            _ => self.yb + self.hb + 22.0 * self.k,
        }
    }
}

fn degrade_visible(s: &mut String) {
    s.push_str(r#"<defs><linearGradient id="ondes-visible" x1="0" y1="0" x2="1" y2="0">"#);
    let mut l = 400.0;
    while l <= 800.01 {
        let _ = write!(
            s,
            r#"<stop offset="{}" stop-color="{}"/>"#,
            n2((l - 400.0) / 400.0),
            hex(couleur(l))
        );
        l += 5.0;
    }
    s.push_str("</linearGradient></defs>");
}

fn axe_nm(s: &mut String, g: &GeoSp, y: f32, w: f32) {
    let k = g.k;
    let pas = if w >= 360.0 { 50 } else { 100 };
    for l in (400..=800).step_by(25) {
        let x = g.x_nm(l as f32);
        let grand = l % pas == 0;
        ligne(
            s,
            (x, y),
            (x, y + if grand { 5.0 } else { 3.0 } * k),
            ENCRE2,
            0.9,
            None,
            0.8,
        );
        if grand {
            s.push_str(&texte(
                x,
                y + 14.0 * k,
                8.5 * k,
                ENCRE2,
                "middle",
                false,
                &l.to_string(),
            ));
        }
    }
    if w >= 360.0 {
        s.push_str(&texte(
            g.x1 + 4.0 * k,
            y + 6.0 * k,
            8.5 * k,
            ENCRE2,
            "start",
            true,
            "nm",
        ));
        s.push_str(&texte(
            g.x0 - 4.0 * k,
            y - 4.0 * k,
            8.0 * k,
            VIOLET,
            "end",
            true,
            "UV",
        ));
        s.push_str(&texte(
            g.x1 + 4.0 * k,
            y - 4.0 * k,
            8.0 * k,
            ROUGE,
            "start",
            true,
            "IR",
        ));
    }
}

fn infos_spectre(p: &Props, w: f32) -> Vec<(String, &'static str)> {
    let large = w >= 460.0;
    let mut v = Vec::new();
    match p.spectre {
        Spectre::Domaines => {
            if p.montrer_curseur {
                let l = 10f64.powf(p.log_curseur() as f64);
                let a = format!("λ = {} · {}", longueur(l), domaine(l as f32));
                let b = format!("f = c/λ = {}", frequence(3.0e8 / l));
                if large {
                    v.push((format!("{a} · {b}"), ENCRE));
                } else {
                    v.push((a, ENCRE));
                    v.push((b, ENCRE));
                }
            }
            let t = if large {
                "Toutes ces ondes se propagent dans le vide à la même vitesse : c = 300 000 km/s."
            } else {
                "Dans le vide : c = 300 000 km/s"
            };
            v.push((t.into(), ENCRE2));
        }
        _ => {
            if p.montrer_curseur {
                let l = p.lambda_curseur();
                v.push((
                    format!(
                        "λ = {} nm · {} · f = {}",
                        nombre(l as f64, 0),
                        nom_couleur(l),
                        frequence(3.0e8 / (l as f64 * 1e-9))
                    ),
                    ENCRE,
                ));
            }
            if p.spectre != Spectre::Visible {
                let raies: Vec<f32> = p
                    .element
                    .raies()
                    .iter()
                    .filter(|r| r.1 >= 0.3)
                    .map(|r| r.0)
                    .collect();
                let liste: Vec<String> = raies.iter().map(|l| nombre(*l as f64, 1)).collect();
                if large {
                    let t = format!(
                        "Raies de {} (nm) : {}",
                        p.element.symbole(),
                        liste.join(" · ")
                    );
                    v.push((t, ENCRE2));
                } else {
                    let liste: Vec<String> = raies.iter().map(|l| nombre(*l as f64, 0)).collect();
                    v.push((format!("Raies de {} (nm) :", p.element.symbole()), ENCRE2));
                    for morceau in liste.chunks(4) {
                        v.push((morceau.join(" · "), ENCRE2));
                    }
                }
            } else {
                let t = if large {
                    "Spectre continu de la lumière blanche : du violet (400 nm) au rouge (800 nm)."
                } else {
                    "Du violet (400 nm) au rouge (800 nm)"
                };
                v.push((t.into(), ENCRE2));
            }
        }
    }
    v
}

fn svg_spectre(p: &Props, w: f32, h: f32) -> String {
    let g = GeoSp::new(p, w);
    let k = g.k;
    let mut s = carte(w, h);
    let titre = match p.spectre {
        Spectre::Visible => "Spectre de la lumière blanche".to_string(),
        Spectre::Domaines => "Les domaines des ondes électromagnétiques".to_string(),
        Spectre::Emission => format!(
            "Spectre d'émission {}{}",
            p.element.article(),
            p.element.nom()
        ),
        Spectre::Absorption => format!(
            "Spectre d'absorption {}{}",
            p.element.article(),
            p.element.nom()
        ),
    };
    let court = match p.spectre {
        Spectre::Visible => "Lumière blanche".to_string(),
        Spectre::Domaines => "Domaines EM".to_string(),
        Spectre::Emission => format!("Émission ({})", p.element.symbole()),
        Spectre::Absorption => format!("Absorption ({})", p.element.symbole()),
    };
    entete(&mut s, k, w, &titre, &court);
    degrade_visible(&mut s);
    let (x0, x1, yb, hb) = (g.x0, g.x1, g.yb, g.hb);
    let rx = 4.0 * k;
    match p.spectre {
        Spectre::Visible | Spectre::Absorption => {
            let _ = write!(
                s,
                r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="url(#ondes-visible)"/>"#,
                n2(x0),
                n2(yb),
                n2(x1 - x0),
                n2(hb),
                n2(rx)
            );
        }
        Spectre::Emission => {
            let _ = write!(
                s,
                r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#0B0B0E"/>"##,
                n2(x0),
                n2(yb),
                n2(x1 - x0),
                n2(hb),
                n2(rx)
            );
        }
        Spectre::Domaines => {}
    }

    if matches!(p.spectre, Spectre::Emission | Spectre::Absorption) {
        // Raies.
        for (l, i) in p.element.raies() {
            let x = g.x_nm(*l);
            if p.spectre == Spectre::Emission {
                let c = hex(couleur(*l));
                ligne(
                    &mut s,
                    (x, yb + 1.0),
                    (x, yb + hb - 1.0),
                    &c,
                    6.0 * k,
                    None,
                    0.3 * i,
                );
                ligne(
                    &mut s,
                    (x, yb + 1.0),
                    (x, yb + hb - 1.0),
                    &c,
                    2.0 * k,
                    None,
                    i.sqrt(),
                );
            } else {
                ligne(
                    &mut s,
                    (x, yb),
                    (x, yb + hb),
                    "#000000",
                    2.2 * k,
                    None,
                    0.55 + 0.45 * i.sqrt(),
                );
            }
        }
        // Étiquettes de longueur d'onde, sur deux rangs pour éviter les chevauchements.
        let mut derniers = [f32::MIN; 2];
        let taille = 8.0 * k;
        let larg = taille * 1.9;
        let mut l_prec = f32::MIN;
        for (l, i) in p.element.raies() {
            if *i < 0.3 {
                continue;
            }
            // Un doublet (sodium, mercure) ne porte qu'une étiquette.
            if l - l_prec < 3.0 {
                continue;
            }
            l_prec = *l;
            let x = g.x_nm(*l);
            for (r, dernier) in derniers.iter_mut().enumerate() {
                if x - *dernier > larg {
                    let y = yb - 5.0 * k - r as f32 * 11.0 * k;
                    s += &texte(x, y, taille, ENCRE, "middle", r == 0, &nombre(*l as f64, 0));
                    *dernier = x;
                    break;
                }
            }
        }
    }

    if p.spectre == Spectre::Domaines {
        // Bandes sur une échelle logarithmique.
        let _ = write!(
            s,
            r#"<defs><clipPath id="ondes-domaines"><rect x="{}" y="{}" width="{}" height="{}" rx="{}"/></clipPath></defs><g clip-path="url(#ondes-domaines)">"#,
            n2(x0),
            n2(yb),
            n2(x1 - x0),
            n2(hb),
            n2(rx)
        );
        for (nom, court, a, b, c) in DOMAINES {
            let (xa, xb) = (g.x_log(a.log10()), g.x_log(b.log10()));
            let fill = if nom == "visible" {
                "url(#ondes-visible)".to_string()
            } else {
                c.to_string()
            };
            let _ = write!(
                s,
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{fill}"/>"#,
                n2(xa),
                n2(yb),
                n2((xb - xa).max(0.5)),
                n2(hb)
            );
            if nom != "visible" {
                let t = 8.5 * k;
                let libre = xb - xa - 4.0 * k;
                let txt = if nom.chars().count() as f32 * t * 0.58 <= libre {
                    Some(nom)
                } else if court.chars().count() as f32 * t * 0.6 <= libre {
                    Some(court)
                } else {
                    None
                };
                if let Some(txt) = txt {
                    s += &texte(
                        (xa + xb) / 2.0,
                        yb + hb / 2.0 + 3.0 * k,
                        t,
                        ENCRE,
                        "middle",
                        true,
                        txt,
                    );
                }
            }
        }
        s += "</g>";
        // Graduations : une par décade, libellées en unités usuelles.
        let ya = yb + hb;
        // Loupe sur le visible.
        let (va, vb) = (g.x_log(4e-7f32.log10()), g.x_log(8e-7f32.log10()));
        let _ = write!(
            s,
            r##"<polygon points="{},{} {},{} {},{} {},{}" fill="#EDE9E2" fill-opacity="0.7"/>"##,
            n2(va),
            n2(ya),
            n2(vb),
            n2(ya),
            n2(x1),
            n2(g.yz),
            n2(x0),
            n2(g.yz)
        );
        for e in (LOG_MIN as i32)..=(LOG_MAX as i32) {
            let x = g.x_log(e as f32);
            let grand = e % 3 == 0;
            ligne(
                &mut s,
                (x, ya),
                (x, ya + if grand { 5.0 } else { 3.0 } * k),
                ENCRE2,
                0.9,
                None,
                0.8,
            );
            if grand {
                let lib = match e {
                    -12 => "1 pm",
                    -9 => "1 nm",
                    -6 => "1 µm",
                    -3 => "1 mm",
                    0 => "1 m",
                    _ => "1 km",
                };
                s += &texte(x, ya + 14.0 * k, 8.5 * k, ENCRE2, "middle", false, lib);
            }
        }
        let _ = write!(
            s,
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="url(#ondes-visible)"/>"#,
            n2(x0),
            n2(g.yz),
            n2(x1 - x0),
            n2(g.hz),
            n2(rx)
        );
        s += &texte(
            x0,
            g.yz + g.hz + 12.0 * k,
            8.5 * k,
            ENCRE2,
            "start",
            false,
            "400 nm",
        );
        s += &texte(
            x1,
            g.yz + g.hz + 12.0 * k,
            8.5 * k,
            ENCRE2,
            "end",
            false,
            "800 nm",
        );
        s += &texte(
            (x0 + x1) / 2.0,
            g.yz + g.hz + 12.0 * k,
            8.5 * k,
            ENCRE,
            "middle",
            true,
            "visible",
        );
        s += &texte(
            x0,
            yb - 4.0 * k,
            8.0 * k,
            ENCRE2,
            "start",
            false,
            "λ (échelle logarithmique)",
        );
        if p.montrer_curseur {
            let x = g.x_log(p.log_curseur());
            ligne(
                &mut s,
                (x, yb - 3.0 * k),
                (x, yb + hb + 3.0 * k),
                ENCRE,
                2.0 * k,
                None,
                1.0,
            );
            tete(&mut s, x, yb - 1.0 * k, 0.0, 1.0, 7.0 * k, ENCRE);
        }
    } else {
        axe_nm(&mut s, &g, yb + hb, w);
        if p.spectre == Spectre::Visible {
            let noms = [
                (400.0, 450.0, "violet"),
                (450.0, 490.0, "bleu"),
                (490.0, 570.0, "vert"),
                (570.0, 590.0, "jaune"),
                (590.0, 620.0, "orange"),
                (620.0, 800.0, "rouge"),
            ];
            let y = yb + hb + 30.0 * k;
            for (a, b, n) in noms {
                let (xa, xb) = (g.x_nm(a), g.x_nm(b));
                let t = 8.0 * k;
                if n.chars().count() as f32 * t * 0.56 <= xb - xa + 4.0 * k {
                    s += &texte((xa + xb) / 2.0, y, t, ENCRE2, "middle", false, n);
                }
                ligne(
                    &mut s,
                    (xa + 1.0, y - 11.0 * k),
                    (xb - 1.0, y - 11.0 * k),
                    &hex(couleur((a + b) / 2.0)),
                    2.0 * k,
                    None,
                    1.0,
                );
            }
        }
        if p.montrer_curseur {
            let l = p.lambda_curseur();
            let x = g.x_nm(l);
            let c = hex(couleur(l));
            ligne(
                &mut s,
                (x, yb - 3.0 * k),
                (x, yb + hb + 3.0 * k),
                "#FFFFFF",
                4.0 * k,
                None,
                0.9,
            );
            ligne(
                &mut s,
                (x, yb - 3.0 * k),
                (x, yb + hb + 3.0 * k),
                ENCRE,
                1.6 * k,
                None,
                1.0,
            );
            if p.spectre == Spectre::Visible {
                // Pastille de la couleur lue au-dessus du curseur.
                let r = 8.0 * k;
                let _ = write!(
                    s,
                    r#"<circle cx="{}" cy="{}" r="{}" fill="{c}" stroke="{ENCRE}" stroke-width="{}"/>"#,
                    n2(x.clamp(x0 + r, x1 - r)),
                    n2(yb - 13.0 * k),
                    n2(r),
                    n2(1.2 * k)
                );
            } else {
                tete(&mut s, x, yb + hb + 9.0 * k, 0.0, -1.0, 7.0 * k, ENCRE);
            }
        }
    }

    let bas = g.bas(p);
    for (i, (t, c)) in infos_spectre(p, w).iter().enumerate() {
        s += &texte(
            13.0 * k,
            y_infos(bas, i, k),
            10.0 * k,
            c,
            "start",
            i == 0 && p.montrer_curseur,
            t,
        );
    }
    s
}

fn hauteur_spectre(p: &Props, w: f32) -> f32 {
    let g = GeoSp::new(p, w);
    g.bas(p) + haut_infos(infos_spectre(p, w).len(), g.k)
}

// ─────────────────────────────── Onde progressive ───────────────────────────────

struct GeoO {
    k: f32,
    xs: f32,
    xe: f32,
    y0: f32,
    ya: f32,
    /// Ordonnée de la frise du temps.
    yt: f32,
    sxm: f32,
    sy: f32,
    a: f32,
    lambda: f32,
    t_p: f32,
    t: f32,
    l: f32,
    tmax: f32,
}

fn haut_corde(w: f32) -> f32 {
    (w * 0.3).clamp(90.0, 240.0)
}

impl GeoO {
    fn new(p: &Props, w: f32) -> Self {
        let k = k_de(w);
        let (a, lambda, t_p, t, l) = p.onde();
        let xs = 30.0 * k;
        let xe = w - 14.0 * k;
        let y0 = HAUT_ENTETE * k + 4.0 * k;
        let hc = haut_corde(w);
        let ya = y0 + hc / 2.0;
        let demi = hc / 2.0 - 22.0 * k;
        let v = lambda / t_p;
        let tmax = joli_sup((1.5 * l / v).max(2.0 * t_p)).max(t);
        GeoO {
            k,
            xs,
            xe,
            y0,
            ya,
            yt: y0 + hc + 30.0 * k,
            sxm: (xe - xs) / l,
            sy: demi.max(5.0) / p.echelle_onde(),
            a,
            lambda,
            t_p,
            t,
            l,
            tmax,
        }
    }
    fn px(&self, x: f32) -> f32 {
        self.xs + x * self.sxm
    }
    fn py(&self, y: f32) -> f32 {
        self.ya - y * self.sy
    }
    fn front(&self) -> f32 {
        self.lambda / self.t_p * self.t
    }
    fn y(&self, x: f32) -> f32 {
        if x > self.front() {
            0.0
        } else {
            self.a
                * (2.0 * PI * (self.t as f64 / self.t_p as f64 - x as f64 / self.lambda as f64))
                    .sin() as f32
        }
    }
    /// Abscisses (m) des deux premières crêtes déjà émises, si elles existent sur la corde.
    fn cretes(&self) -> (Option<f32>, Option<f32>) {
        let u = self.t as f64 / self.t_p as f64 - 0.25;
        if u < 0.0 {
            return (None, None);
        }
        let fr = u.rem_euclid(1.0) as f32;
        let c1 = self.lambda * fr;
        let c2 = self.lambda * (fr + 1.0);
        let ok1 = c1 <= self.l;
        let ok2 = u.floor() >= 1.0 && c2 <= self.l;
        (ok1.then_some(c1), ok2.then_some(c2))
    }
    fn fraction(&self) -> f32 {
        ((self.t as f64 / self.t_p as f64 - 0.25).rem_euclid(1.0)) as f32
    }
    fn x_temps(&self, t: f32) -> f32 {
        self.xs + t / self.tmax * (self.xe - self.xs)
    }
}

fn infos_onde(p: &Props, w: f32) -> Vec<(String, &'static str)> {
    let (_, lambda, t_p, t, l) = p.onde();
    let v = lambda / t_p;
    let a = format!(
        "λ = {} m · T = {} s · f = 1/T = {}",
        sig(lambda as f64, 3),
        sig(t_p as f64, 3),
        frequence(1.0 / t_p as f64)
    );
    let b = format!("v = λ/T = λ·f = {} m/s", sig(v as f64, 3));
    let front = v * t;
    let c = if w < 460.0 {
        if front < l {
            format!("Front d'onde : x = v·t = {} m", sig(front as f64, 3))
        } else {
            "L'onde a parcouru toute la corde".into()
        }
    } else if front < l {
        format!(
            "à t = {} s, le front d'onde est en x = v·t = {} m",
            sig(t as f64, 3),
            sig(front as f64, 3)
        )
    } else {
        format!(
            "t = {} s : l'onde a parcouru toute la corde",
            sig(t as f64, 3)
        )
    };
    if w >= 460.0 {
        vec![(a, ENCRE), (format!("{b} · {c}"), ENCRE2)]
    } else {
        vec![(a, ENCRE), (b, ENCRE), (c, ENCRE2)]
    }
}

fn svg_onde(p: &Props, w: f32, h: f32) -> String {
    let g = GeoO::new(p, w);
    let k = g.k;
    let mut s = carte(w, h);
    entete(
        &mut s,
        k,
        w,
        "Onde progressive le long d'une corde",
        "Onde progressive",
    );
    let hc = haut_corde(w);
    let _ = write!(
        s,
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#FAF9F6" stroke="#EFEBE4"/>"##,
        n2(10.0 * k),
        n2(g.y0),
        n2(w - 20.0 * k),
        n2(hc),
        n2(8.0 * k)
    );
    // Vibreur à l'origine.
    let ys = g.py(g.y(0.0));
    let _ = write!(
        s,
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{ENCRE2}"/>"##,
        n2(14.0 * k),
        n2(g.ya - 14.0 * k),
        n2(10.0 * k),
        n2(28.0 * k),
        n2(2.0 * k)
    );
    ligne(
        &mut s,
        (24.0 * k, ys),
        (g.xs, ys),
        ENCRE2,
        2.0 * k,
        None,
        1.0,
    );
    // Corde au repos.
    ligne(
        &mut s,
        (g.xs, g.ya),
        (g.xe, g.ya),
        ENCRE2,
        0.9 * k,
        Some(3.0 * k),
        0.5,
    );
    // Corde à l'instant t.
    let n = ((g.xe - g.xs) / 1.5).clamp(80.0, 1200.0) as usize;
    let pts: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let x = g.l * i as f32 / n as f32;
            (g.px(x), g.py(g.y(x)))
        })
        .collect();
    polyligne(&mut s, &pts, CIEL, 2.6 * k, 1.0);
    // Front d'onde.
    let front = g.front();
    if front < g.l {
        let xf = g.px(front);
        ligne(
            &mut s,
            (xf, g.y0 + 8.0 * k),
            (xf, g.y0 + hc - 8.0 * k),
            ORANGE,
            1.0 * k,
            Some(3.0 * k),
            0.9,
        );
        s += &texte(
            xf + 4.0 * k,
            g.y0 + hc - 10.0 * k,
            8.5 * k,
            ORANGE,
            "start",
            true,
            "front d'onde",
        );
    }
    // Annotations : λ entre deux crêtes, amplitude, sens de propagation.
    let (c1, c2) = g.cretes();
    let ycr = g.py(g.a);
    if let (Some(a), Some(b)) = (c1, c2) {
        let y = (ycr - 10.0 * k).max(g.y0 + 14.0 * k);
        for x in [a, b] {
            ligne(
                &mut s,
                (g.px(x), ycr),
                (g.px(x), y - 3.0 * k),
                ENCRE2,
                0.9 * k,
                Some(2.5 * k),
                0.8,
            );
        }
        cote(&mut s, (g.px(a), y), (g.px(b), y), VIOLET, k);
        etiquette(
            &mut s,
            (g.px(a) + g.px(b)) / 2.0,
            y - 4.0 * k,
            9.5 * k,
            "#FFFFFF",
            VIOLET,
            &format!("λ = {} m", sig(g.lambda as f64, 3)),
        );
    }
    if let Some(a) = c1 {
        let x = g.px(a);
        cote(&mut s, (x, g.ya), (x, ycr), ORANGE, k);
        let txt = format!("A = {} cm", sig(g.a as f64, 3));
        etiquette(
            &mut s,
            x + 5.0 * k + larg_etiquette(&txt, 9.0 * k) / 2.0,
            (g.ya + ycr) / 2.0 + 3.0 * k,
            9.0 * k,
            "#FFFFFF",
            ORANGE,
            &txt,
        );
    }
    let yv = g.y0 + hc - 10.0 * k;
    let xv = g.xe - 8.0 * k;
    ligne(
        &mut s,
        (xv - 46.0 * k, yv),
        (xv - 4.0 * k, yv),
        CIEL,
        1.6 * k,
        None,
        1.0,
    );
    tete(&mut s, xv, yv, 1.0, 0.0, 8.0 * k, CIEL);
    s += &texte(xv - 52.0 * k, yv + 3.5 * k, 9.5 * k, CIEL, "end", true, "v");

    // Axe des abscisses en mètres.
    let ax = g.y0 + hc + 2.0 * k;
    let pas = pas_axe(g.l, (g.xe - g.xs) / (40.0 * k));
    let mut i = 0;
    while (i as f32) * pas <= g.l * 1.0001 && i < 200 {
        let x = g.px(i as f32 * pas);
        ligne(&mut s, (x, ax), (x, ax + 4.0 * k), ENCRE2, 0.9, None, 0.8);
        let dernier = ((i + 1) as f32) * pas > g.l * 1.0001;
        let lib = sig_pas(i as f32 * pas, pas);
        if dernier && g.xe - x < 12.0 * k {
            s += &texte(
                x + 3.0 * k,
                ax + 13.0 * k,
                8.0 * k,
                ENCRE2,
                "end",
                false,
                &format!("{lib} m"),
            );
        } else {
            s += &texte(x, ax + 13.0 * k, 8.0 * k, ENCRE2, "middle", false, &lib);
            if dernier {
                s += &texte(
                    g.xe + 3.0 * k,
                    ax + 13.0 * k,
                    8.0 * k,
                    ENCRE2,
                    "end",
                    true,
                    "m",
                );
            }
        }
        i += 1;
    }

    // Frise du temps.
    let yt = g.yt;
    ligne(&mut s, (g.xs, yt), (g.xe, yt), TRAIT, 4.0 * k, None, 1.0);
    let xt = g.x_temps(g.t);
    ligne(&mut s, (g.xs, yt), (xt, yt), ORANGE, 4.0 * k, None, 1.0);
    let _ = write!(
        s,
        r##"<circle cx="{}" cy="{}" r="{}" fill="#FFFFFF" stroke="{ORANGE}" stroke-width="{}"/>"##,
        n2(xt),
        n2(yt),
        n2(6.0 * k),
        n2(2.0 * k)
    );
    s += &texte(
        g.xs - 4.0 * k,
        yt + 3.5 * k,
        8.5 * k,
        ENCRE2,
        "end",
        true,
        "t",
    );
    let txt = format!("t = {} s", sig(g.t as f64, 3));
    if xt < g.xe - 70.0 * k {
        s += &texte(
            xt + 11.0 * k,
            yt + 3.5 * k,
            9.0 * k,
            ENCRE,
            "start",
            true,
            &txt,
        );
    } else {
        s += &texte(
            xt - 11.0 * k,
            yt + 3.5 * k,
            9.0 * k,
            ENCRE,
            "end",
            true,
            &txt,
        );
    }

    let bas = yt + 6.0 * k;
    for (i, (t, c)) in infos_onde(p, w).iter().enumerate() {
        s += &texte(
            13.0 * k,
            y_infos(bas, i, k),
            10.0 * k,
            c,
            "start",
            i == 0,
            t,
        );
    }
    s
}

/// Pas d'axe « joli » pour une longueur `l` découpée en au plus `n` intervalles.
fn pas_axe(l: f32, n: f32) -> f32 {
    joli_sup(sain(l, 1.0) / n.max(1.0))
}

fn sig_pas(v: f32, pas: f32) -> String {
    let d = if pas >= 1.0 {
        0
    } else {
        (-pas.log10().floor()) as usize
    };
    nombre(v as f64, d.min(4))
}

fn hauteur_onde(p: &Props, w: f32) -> f32 {
    let k = k_de(w);
    HAUT_ENTETE * k + 4.0 * k + haut_corde(w) + 36.0 * k + haut_infos(infos_onde(p, w).len(), k)
}

// ─────────────────────────────── Contrat ───────────────────────────────

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let (w, h) = (sain(w, 520.0), sain(h, 320.0));
    let s = match p.mode {
        Mode::Signal => svg_signal(p, w, h),
        Mode::Spectre => svg_spectre(p, w, h),
        Mode::Onde => svg_onde(p, w, h),
    };
    // « infini », « infrarouge » : la séquence « inf » est réservée aux valeurs invalides, on
    // l'écrit avec une référence de caractère (rendu identique).
    super::optique::grec(&s.replace("inf", "&#105;nf"))
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let w = sain(w, 520.0);
    match p.mode {
        Mode::Signal => hauteur_signal(p, w),
        Mode::Spectre => hauteur_spectre(p, w),
        Mode::Onde => hauteur_onde(p, w),
    }
}

fn choix_sensibilite(
    ui: &mut egui::Ui,
    id: &str,
    libelle: &str,
    v: &mut f32,
    valeurs: &[f32],
    fmt: &dyn Fn(f32) -> String,
    auto: f32,
) -> bool {
    let mut c = false;
    ui.horizontal(|ui| {
        ui.label(libelle);
        let txt = if *v > 0.0 {
            fmt(*v)
        } else {
            format!("Auto ({})", fmt(auto))
        };
        egui::ComboBox::from_id_salt(id)
            .width(110.0)
            .selected_text(txt)
            .show_ui(ui, |ui| {
                if ui.selectable_label(*v <= 0.0, "Auto").clicked() && *v > 0.0 {
                    *v = 0.0;
                    c = true;
                }
                for x in valeurs {
                    if ui.selectable_label(*v == *x, fmt(*x)).clicked() && *v != *x {
                        *v = *x;
                        c = true;
                    }
                }
            });
    });
    c
}

fn suite_125(min_exp: i32, max_exp: i32) -> Vec<f32> {
    let mut v = Vec::new();
    for e in min_exp..=max_exp {
        for m in [1.0, 2.0, 5.0] {
            v.push(m * 10f32.powi(e));
        }
    }
    v
}

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut c = false;
    section(ui, "Représentation");
    ui.horizontal_wrapped(|ui| {
        for m in Mode::TOUS {
            if chip(ui, m.libelle(), p.mode == m).clicked() && p.mode != m {
                p.mode = m;
                c = true;
            }
        }
    });
    match p.mode {
        Mode::Signal => {
            section(ui, "Voie 1");
            ui.horizontal_wrapped(|ui| {
                for f in Forme::TOUTES {
                    if chip(ui, f.libelle(), p.forme == f).clicked() && p.forme != f {
                        p.forme = f;
                        c = true;
                    }
                }
            });
            c |= champ(ui, "Amplitude Um", &mut p.amplitude, 0.01, 100.0, " V");
            c |= champ(ui, "Période T", &mut p.periode, 0.01, 1000.0, " ms");
            ui.label(
                egui::RichText::new(format!("f = 1/T = {}", frequence(p.frequence() as f64)))
                    .weak(),
            );
            c |= champ(ui, "Décalage", &mut p.decalage, -50.0, 50.0, " V");
            c |= champ(
                ui,
                "Périodes visibles (auto)",
                &mut p.periodes,
                0.5,
                20.0,
                "",
            );
            section(ui, "Réglages de l'oscilloscope");
            let (av, at) = p.auto();
            c |= choix_sensibilite(
                ui,
                "ondes-sv",
                "Sensibilité",
                &mut p.sens_v,
                &suite_125(-3, 2),
                &|v| format!("{}/div", tension(v)),
                av,
            );
            c |= choix_sensibilite(
                ui,
                "ondes-st",
                "Balayage",
                &mut p.sens_t,
                &suite_125(-3, 3),
                &|v| format!("{}/div", duree(v)),
                at,
            );
            section(ui, "Voie 2");
            c |= toggle(ui, &mut p.second, "Second signal").changed();
            if p.second {
                ui.horizontal_wrapped(|ui| {
                    for f in Forme::TOUTES {
                        if chip(ui, f.libelle(), p.forme2 == f).clicked() && p.forme2 != f {
                            p.forme2 = f;
                            c = true;
                        }
                    }
                });
                c |= champ(ui, "Amplitude", &mut p.amplitude2, 0.01, 100.0, " V");
                let t = p.sig().t;
                c |= champ(ui, "Retard Δt", &mut p.retard, 0.0, t, " ms");
                ui.label(
                    egui::RichText::new(format!(
                        "Déphasage φ = {}°",
                        nombre(p.dephasage() as f64, 1)
                    ))
                    .weak(),
                );
            }
            section(ui, "Affichage");
            c |= toggle(ui, &mut p.annotations, "Cotes T, Um et Δt").changed();
        }
        Mode::Spectre => {
            section(ui, "Spectre");
            ui.horizontal_wrapped(|ui| {
                for x in Spectre::TOUS {
                    if chip(ui, x.libelle(), p.spectre == x).clicked() && p.spectre != x {
                        p.spectre = x;
                        c = true;
                    }
                }
            });
            if matches!(p.spectre, Spectre::Emission | Spectre::Absorption) {
                section(ui, "Élément");
                ui.horizontal_wrapped(|ui| {
                    for e in Element::TOUS {
                        if chip(
                            ui,
                            &format!("{} ({})", e.nom(), e.symbole()),
                            p.element == e,
                        )
                        .clicked()
                            && p.element != e
                        {
                            p.element = e;
                            c = true;
                        }
                    }
                });
            }
            section(ui, "Curseur");
            c |= toggle(ui, &mut p.montrer_curseur, "Lire une longueur d'onde").changed();
            if p.montrer_curseur {
                if p.spectre == Spectre::Domaines {
                    let mut l = 10f32.powf(p.log_curseur()) * 1e9;
                    if champ(ui, "λ", &mut l, 0.001, 1.0e12, " nm") {
                        p.curseur_log = (l.max(1e-3) * 1e-9).log10().clamp(LOG_MIN, LOG_MAX);
                        c = true;
                    }
                    ui.label(egui::RichText::new(domaine(10f32.powf(p.log_curseur()))).weak());
                } else {
                    c |= champ(ui, "λ", &mut p.curseur, 400.0, 800.0, " nm");
                    ui.label(egui::RichText::new(nom_couleur(p.lambda_curseur())).weak());
                }
            }
        }
        Mode::Onde => {
            section(ui, "Onde");
            c |= champ(ui, "Amplitude", &mut p.onde_amplitude, 0.1, 50.0, " cm");
            c |= champ(
                ui,
                "Longueur d'onde λ",
                &mut p.longueur_onde,
                0.01,
                20.0,
                " m",
            );
            c |= champ(ui, "Période T", &mut p.onde_periode, 0.01, 20.0, " s");
            let (_, l, t, ..) = p.onde();
            ui.label(
                egui::RichText::new(format!("v = λ/T = {} m/s", sig((l / t) as f64, 3))).weak(),
            );
            section(ui, "Corde");
            c |= champ(ui, "Longueur représentée", &mut p.corde, 0.2, 100.0, " m");
            c |= champ(ui, "Instant t", &mut p.instant, 0.0, 1000.0, " s");
            if c {
                p.onde_echelle = 0.0;
            }
        }
    }
    c
}

pub fn exemples() -> Vec<Exemple<Props>> {
    let d = Props::default();
    vec![
        exemple(
            "Signal sinusoïdal",
            "T = 4 ms, f = 250 Hz, amplitude 3 V",
            d.clone(),
        ),
        exemple(
            "Signal carré",
            "Créneaux de 5 V à 1 kHz",
            Props {
                forme: Forme::Carre,
                amplitude: 5.0,
                periode: 1.0,
                periodes: 3.0,
                ..d.clone()
            },
        ),
        exemple(
            "Signal triangulaire décalé",
            "Composante continue de 2 V",
            Props {
                forme: Forme::Triangle,
                amplitude: 2.0,
                decalage: 2.0,
                periode: 10.0,
                ..d.clone()
            },
        ),
        exemple(
            "Deux signaux déphasés",
            "Retard d'un quart de période : φ = 90°",
            Props {
                second: true,
                retard: 1.0,
                ..d.clone()
            },
        ),
        exemple(
            "Lumière blanche",
            "Spectre continu, lecture de la couleur au curseur",
            Props {
                mode: Mode::Spectre,
                ..d.clone()
            },
        ),
        exemple(
            "Ondes électromagnétiques",
            "Des rayons γ aux ondes radio, sur une échelle logarithmique",
            Props {
                mode: Mode::Spectre,
                spectre: Spectre::Domaines,
                ..d.clone()
            },
        ),
        exemple(
            "Raies de l'hydrogène",
            "Série de Balmer : 410, 434, 486 et 656 nm",
            Props {
                mode: Mode::Spectre,
                spectre: Spectre::Emission,
                montrer_curseur: false,
                ..d.clone()
            },
        ),
        exemple(
            "Absorption du sodium",
            "Le doublet D à 589 nm",
            Props {
                mode: Mode::Spectre,
                spectre: Spectre::Absorption,
                element: Element::Sodium,
                montrer_curseur: false,
                ..d.clone()
            },
        ),
        exemple(
            "Raies du mercure",
            "Lampe spectrale : violet, bleu, vert et jaune",
            Props {
                mode: Mode::Spectre,
                spectre: Spectre::Emission,
                element: Element::Mercure,
                montrer_curseur: false,
                ..d.clone()
            },
        ),
        exemple(
            "Onde le long d'une corde",
            "λ = 0,5 m, T = 0,5 s : v = 1 m/s",
            Props {
                mode: Mode::Onde,
                ..d.clone()
            },
        ),
        exemple(
            "Début de propagation",
            "Le front d'onde n'a pas encore atteint le bout de la corde",
            Props {
                mode: Mode::Onde,
                instant: 1.2,
                ..d
            },
        ),
    ]
}

// ─────────────────────────────── Manipulation directe ───────────────────────────────

const P_SOMMET: usize = 0;
const P_SECOND: usize = 1;
const P_DECALAGE: usize = 2;
const P_CURSEUR: usize = 10;
const P_LAMBDA: usize = 20;
const P_AMPLITUDE: usize = 21;
const P_TEMPS: usize = 22;

fn arrondi(v: f32, pas: f32) -> f32 {
    if pas > 0.0 && pas.is_finite() {
        (v / pas).round() * pas
    } else {
        v
    }
}

impl super::Vivant for Props {
    fn poignees(&self, w: f32, _h: f32) -> Vec<Poignee> {
        let w = sain(w, 520.0);
        match self.mode {
            Mode::Signal => {
                let g = GeoS::new(self, w);
                let s = self.sig();
                let mut v = vec![
                    Poignee::new(
                        P_SOMMET,
                        g.tx(s.t / 4.0),
                        g.vy(s.off + s.a).clamp(g.ey0, g.ey0 + g.haut()),
                        FormePoignee::Rond,
                        "Glisser le sommet : amplitude et période",
                    ),
                    Poignee::new(
                        P_DECALAGE,
                        g.ex0 + 4.0 * g.k,
                        g.vy(s.off).clamp(g.ey0, g.ey0 + g.haut()),
                        FormePoignee::Vertical,
                        "Décalage (composante continue)",
                    ),
                ];
                if self.second {
                    v.push(Poignee::new(
                        P_SECOND,
                        g.tx(s.t / 4.0 + s.tau),
                        g.vy(s.a2).clamp(g.ey0, g.ey0 + g.haut()),
                        FormePoignee::Rond,
                        "Glisser le second signal pour le décaler",
                    ));
                }
                v
            }
            Mode::Spectre => {
                if !self.montrer_curseur {
                    return Vec::new();
                }
                let g = GeoSp::new(self, w);
                let x = if self.spectre == Spectre::Domaines {
                    g.x_log(self.log_curseur())
                } else {
                    g.x_nm(self.lambda_curseur())
                };
                vec![Poignee::new(
                    P_CURSEUR,
                    x,
                    g.yb + g.hb / 2.0,
                    FormePoignee::Horizontal,
                    "Glisser pour lire la longueur d'onde",
                )]
            }
            Mode::Onde => {
                let g = GeoO::new(self, w);
                let (c1, c2) = g.cretes();
                let mut v = Vec::new();
                if let Some(a) = c1 {
                    v.push(Poignee::new(
                        P_AMPLITUDE,
                        g.px(a),
                        g.py(g.a),
                        FormePoignee::Vertical,
                        "Changer l'amplitude",
                    ));
                }
                if let Some(b) = c2 {
                    v.push(Poignee::new(
                        P_LAMBDA,
                        g.px(b),
                        g.py(g.a),
                        FormePoignee::Horizontal,
                        "Changer la longueur d'onde λ",
                    ));
                }
                v.push(Poignee::new(
                    P_TEMPS,
                    g.x_temps(g.t),
                    g.yt,
                    FormePoignee::Horizontal,
                    "Faire avancer le temps",
                ));
                v
            }
        }
    }

    fn deplacer(&mut self, id: usize, x: f32, y: f32, w: f32, _h: f32) -> bool {
        let w = sain(w, 520.0);
        let (x, y) = (fini(x), fini(y));
        let avant = self.clone();
        match (self.mode, id) {
            (Mode::Signal, P_SOMMET | P_SECOND | P_DECALAGE) => {
                // On fige les sensibilités pour que l'écran ne saute pas pendant le geste.
                let (sv, st) = self.echelles();
                self.sens_v = sv;
                self.sens_t = st;
                let g = GeoS::new(self, w);
                let s = self.sig();
                match id {
                    P_SOMMET => {
                        let t = g.t_de(x).max(st * 0.05);
                        self.periode = arrondi(4.0 * t, st / 10.0).clamp(st / 10.0, 1.0e6);
                        self.amplitude =
                            arrondi(g.v_de(y) - s.off, sv / 10.0).clamp(sv / 10.0, 1000.0);
                        self.retard = self.retard.min(self.periode);
                    }
                    P_SECOND => {
                        self.retard = arrondi(g.t_de(x) - s.t / 4.0, s.t / 72.0).clamp(0.0, s.t);
                        self.amplitude2 = arrondi(g.v_de(y), sv / 10.0).clamp(sv / 10.0, 1000.0);
                    }
                    _ => {
                        self.decalage = arrondi(g.v_de(y), sv / 10.0).clamp(-1000.0, 1000.0);
                    }
                }
                if !self.tient(sv, st) {
                    self.sens_v = 0.0;
                    self.sens_t = 0.0;
                    let (av, at) = self.auto();
                    self.sens_v = av;
                    self.sens_t = at;
                }
            }
            (Mode::Spectre, P_CURSEUR) => {
                let g = GeoSp::new(self, w);
                if self.spectre == Spectre::Domaines {
                    self.curseur_log = arrondi(g.log_de(x), 0.01).clamp(LOG_MIN, LOG_MAX);
                } else {
                    self.curseur = g.nm_de(x).round().clamp(400.0, 800.0);
                }
            }
            (Mode::Onde, P_LAMBDA | P_AMPLITUDE | P_TEMPS) => {
                self.onde_echelle = self.echelle_onde();
                let g = GeoO::new(self, w);
                match id {
                    P_LAMBDA => {
                        let xm = (x - g.xs) / g.sxm;
                        self.longueur_onde =
                            arrondi(xm / (g.fraction() + 1.0), 0.01).clamp(0.01, 100.0);
                    }
                    P_AMPLITUDE => {
                        self.onde_amplitude = arrondi((g.ya - y) / g.sy, 0.1).clamp(0.1, 100.0);
                        if self.onde_amplitude > self.onde_echelle {
                            self.onde_echelle = joli_sup(self.onde_amplitude * 1.2);
                        }
                    }
                    _ => {
                        let t = (x - g.xs) / (g.xe - g.xs).max(1.0) * g.tmax;
                        self.instant = arrondi(t, 0.01).clamp(0.0, g.tmax);
                    }
                }
            }
            _ => return false,
        }
        *self != avant
    }

    fn cliquer(&mut self, x: f32, y: f32, w: f32, _h: f32) -> bool {
        let w = sain(w, 520.0);
        if self.mode == Mode::Spectre {
            let g = GeoSp::new(self, w);
            if x >= g.x0 && x <= g.x1 && y >= g.yb && y <= g.yb + g.hb {
                let avant = self.clone();
                self.montrer_curseur = true;
                self.deplacer(P_CURSEUR, x, y, w, 0.0);
                return *self != avant;
            }
        }
        false
    }

    fn survol(&self, x: f32, y: f32, w: f32, _h: f32) -> Option<String> {
        let w = sain(w, 520.0);
        match self.mode {
            Mode::Spectre => {
                let g = GeoSp::new(self, w);
                if !(x >= g.x0 && x <= g.x1 && y >= g.yb && y <= g.yb + g.hb) {
                    return None;
                }
                if self.spectre == Spectre::Domaines {
                    let l = 10f64.powf(g.log_de(x) as f64);
                    return Some(format!("{} : λ ≈ {}", domaine(l as f32), longueur(l)));
                }
                let l = g.nm_de(x);
                if matches!(self.spectre, Spectre::Emission | Spectre::Absorption) {
                    for (r, _) in self.element.raies() {
                        if (g.x_nm(*r) - x).abs() < 4.0 * g.k {
                            return Some(format!(
                                "Raie à {} nm ({})",
                                nombre(*r as f64, 2),
                                nom_couleur(*r)
                            ));
                        }
                    }
                }
                Some(format!(
                    "λ ≈ {} nm : {} (cliquer pour y placer le curseur)",
                    nombre(l as f64, 0),
                    nom_couleur(l)
                ))
            }
            Mode::Signal => {
                let g = GeoS::new(self, w);
                if x >= g.ex0 && x <= g.ex0 + g.larg() && y >= g.ey0 && y <= g.ey0 + g.haut() {
                    let t = g.t_de(x);
                    let s = self.sig();
                    let v = s.off as f64 + valeur(self.forme, s.a as f64, (t / s.t) as f64);
                    Some(format!(
                        "t = {} · u = {}",
                        duree(t.max(0.0)),
                        tension(v as f32)
                    ))
                } else {
                    None
                }
            }
            Mode::Onde => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sciences::Vivant;

    fn proche(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn frequence_inverse_de_la_periode() {
        let p = Props {
            periode: 4.0,
            ..Props::default()
        };
        assert!(proche(p.frequence(), 250.0, 1e-3));
        let p = Props {
            periode: 20.0,
            ..Props::default()
        };
        assert!(proche(p.frequence(), 50.0, 1e-3));
        // Période nulle : bornée, jamais d'infini.
        let p = Props {
            periode: 0.0,
            ..Props::default()
        };
        assert!(p.frequence().is_finite());
        assert_eq!(frequence(250.0), "250 Hz");
        assert_eq!(frequence(1500.0), "1,5 kHz");
        assert_eq!(duree(0.5), "500 µs");
    }

    #[test]
    fn formes_de_signal() {
        for f in Forme::TOUTES {
            assert!(proche(valeur(f, 3.0, 0.25) as f32, 3.0, 1e-6), "{f:?}");
            assert!(proche(valeur(f, 3.0, 0.75) as f32, -3.0, 1e-6));
            assert!(proche(valeur(f, 3.0, 1.25) as f32, 3.0, 1e-6));
        }
        assert!(proche(
            valeur(Forme::Triangle, 2.0, 0.125) as f32,
            1.0,
            1e-6
        ));
        let p = Props {
            second: true,
            retard: 1.0,
            periode: 4.0,
            ..Props::default()
        };
        assert!(proche(p.dephasage(), 90.0, 1e-3));
    }

    #[test]
    fn sensibilites_auto() {
        let p = Props::default();
        assert_eq!(p.echelles(), (1.0, 1.0));
        assert_eq!(joli_sup(0.3), 0.5);
        assert_eq!(joli_sup(3.0), 5.0);
        assert_eq!(joli_sup(5.0), 5.0);
        assert_eq!(joli_sup(7.0), 10.0);
    }

    #[test]
    fn couleurs_du_visible() {
        for l in (380..=800).step_by(5) {
            let c = couleur(l as f32);
            assert!(c.0 > 0 || c.1 > 0 || c.2 > 0 || l >= 799, "{l}");
        }
        assert_eq!(couleur(300.0), (0, 0, 0));
        assert_eq!(couleur(900.0), (0, 0, 0));
        assert_eq!(couleur(f32::NAN), (0, 0, 0));
        let r = couleur(656.0);
        assert!(r.0 > 200 && r.1 < 30 && r.2 < 30);
        let g = couleur(530.0);
        assert!(g.1 > g.0 && g.1 > g.2);
        let b = couleur(465.0);
        assert!(b.2 > b.0 && b.2 > b.1);
        assert_eq!(nom_couleur(656.0), "rouge");
        assert_eq!(nom_couleur(589.0), "jaune");
        assert_eq!(nom_couleur(530.0), "vert");
        assert_eq!(nom_couleur(420.0), "violet");
        assert_eq!(domaine(5e-7), "visible");
        assert_eq!(domaine(1e-10), "rayons X");
        assert_eq!(domaine(0.12), "micro-ondes");
    }

    #[test]
    fn raies_de_l_hydrogene() {
        let r: Vec<i32> = Element::Hydrogene
            .raies()
            .iter()
            .map(|r| r.0.round() as i32)
            .collect();
        assert_eq!(r, vec![410, 434, 486, 656]);
        // Doublet du sodium et raie verte du mercure.
        assert!(Element::Sodium
            .raies()
            .iter()
            .any(|r| (r.0 - 589.0).abs() < 0.1));
        assert!(Element::Mercure
            .raies()
            .iter()
            .any(|r| (r.0 - 546.1).abs() < 0.1));
        assert!(Element::Helium
            .raies()
            .iter()
            .any(|r| (r.0 - 587.6).abs() < 0.1));
        for e in Element::TOUS {
            for r in e.raies() {
                assert!((400.0..=800.0).contains(&r.0));
            }
        }
    }

    #[test]
    fn onde_progressive() {
        let p = Props {
            mode: Mode::Onde,
            ..Props::default()
        };
        let g = GeoO::new(&p, 520.0);
        assert!(proche(g.lambda / g.t_p, 1.0, 1e-6));
        // Une crête en x_c : y = A.
        let (c1, c2) = g.cretes();
        let (c1, c2) = (c1.unwrap(), c2.unwrap());
        assert!(proche(g.y(c1), g.a, 1e-3) && proche(g.y(c2), g.a, 1e-3));
        assert!(proche(c2 - c1, g.lambda, 1e-5));
        // Au-delà du front, la corde est au repos.
        let q = Props {
            mode: Mode::Onde,
            instant: 1.0,
            ..Props::default()
        };
        let g = GeoO::new(&q, 520.0);
        assert_eq!(g.y(1.5), 0.0);
    }

    fn cas() -> Vec<Props> {
        let d = Props::default();
        let mut v: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        v.push(d.clone());
        v.push(Props {
            periode: 0.0,
            amplitude: 0.0,
            periodes: 0.0,
            ..d.clone()
        });
        v.push(Props {
            periode: f32::NAN,
            amplitude: f32::INFINITY,
            decalage: f32::NAN,
            sens_v: f32::NAN,
            sens_t: -1.0,
            ..d.clone()
        });
        v.push(Props {
            sens_v: 0.001,
            sens_t: 1000.0,
            amplitude: 100.0,
            second: true,
            retard: 1e9,
            ..d.clone()
        });
        v.push(Props {
            periode: 1e6,
            periodes: 40.0,
            ..d.clone()
        });
        for sp in Spectre::TOUS {
            for c in [399.0, 800.0, f32::NAN] {
                v.push(Props {
                    mode: Mode::Spectre,
                    spectre: sp,
                    curseur: c,
                    curseur_log: c,
                    element: Element::Helium,
                    ..d.clone()
                });
            }
        }
        v.push(Props {
            mode: Mode::Onde,
            instant: 0.0,
            ..d.clone()
        });
        v.push(Props {
            mode: Mode::Onde,
            longueur_onde: 0.0,
            onde_periode: 0.0,
            corde: 0.0,
            onde_amplitude: f32::NAN,
            ..d.clone()
        });
        v.push(Props {
            mode: Mode::Onde,
            longueur_onde: 100.0,
            corde: 1000.0,
            instant: 1e9,
            ..d.clone()
        });
        v
    }

    #[test]
    fn svg_valides() {
        assert!(exemples().len() >= 4);
        for p in cas() {
            for w in [180.0, 320.0, 520.0, 900.0] {
                let h = hauteur(&p, w);
                assert!(h.is_finite() && h > 0.0, "{p:?}");
                let b = svg(&p, w, h);
                for m in ["NaN", "inf"] {
                    if let Some(i) = b.find(m) {
                        panic!("{m} : {}", &b[i.saturating_sub(120)..(i + 40).min(b.len())]);
                    }
                }
                verifier_svg(&b, w, h);
            }
            for poi in p.poignees(520.0, hauteur(&p, 520.0)) {
                assert!(poi.x.is_finite() && poi.y.is_finite());
            }
        }
        for e in exemples() {
            let json = serde_json::to_string(&e.props).unwrap();
            assert_eq!(serde_json::from_str::<Props>(&json).unwrap(), e.props);
        }
    }

    #[test]
    fn glisser_le_sommet_et_le_second_signal() {
        let mut p = Props {
            second: true,
            retard: 0.0,
            ..Props::default()
        };
        let w = 520.0;
        let h = hauteur(&p, w);
        let ps = p.poignees(w, h);
        assert_eq!(ps.len(), 3);
        let g = GeoS::new(&p, w);
        // Sommet amené à t = 2 ms et u = 2 V : T = 8 ms, Um = 2 V.
        assert!(p.deplacer(P_SOMMET, g.tx(2.0), g.vy(2.0), w, h));
        assert!(proche(p.periode, 8.0, 1e-3), "{}", p.periode);
        assert!(proche(p.amplitude, 2.0, 1e-3));
        assert!(proche(p.frequence(), 125.0, 1e-2));
        // L'écran tient toujours le signal.
        let (sv, st) = p.echelles();
        assert!(p.tient(sv, st));
        // Décaler la voie 2 d'un quart de période : φ = 90°.
        let g = GeoS::new(&p, w);
        assert!(p.deplacer(P_SECOND, g.tx(2.0 + 2.0), g.vy(2.0), w, h));
        assert!(proche(p.retard, 2.0, 1e-3));
        assert!(proche(p.dephasage(), 90.0, 0.01));
        // Décalage.
        let g = GeoS::new(&p, w);
        assert!(p.deplacer(P_DECALAGE, g.ex0, g.vy(1.0), w, h));
        assert!(proche(p.decalage, 1.0, 1e-3));
        // Sommet tiré très haut : la sensibilité s'adapte.
        let g = GeoS::new(&p, w);
        p.deplacer(P_SOMMET, g.tx(2.0), -2000.0, w, h);
        let (sv, st) = p.echelles();
        assert!(p.tient(sv, st));
        assert!(p.survol(g.ex0 + 10.0, g.ey0 + 10.0, w, h).is_some());
    }

    #[test]
    fn curseur_et_corde() {
        let mut p = Props {
            mode: Mode::Spectre,
            ..Props::default()
        };
        let w = 520.0;
        let g = GeoSp::new(&p, w);
        assert!(p.deplacer(P_CURSEUR, g.x_nm(656.0), g.yb, w, 0.0));
        assert!(proche(p.curseur, 656.0, 0.6));
        assert_eq!(nom_couleur(p.lambda_curseur()), "rouge");
        assert!(p.cliquer(g.x_nm(500.0), g.yb + 2.0, w, 0.0));
        assert!(proche(p.curseur, 500.0, 0.6));
        let mut q = Props {
            mode: Mode::Spectre,
            spectre: Spectre::Domaines,
            ..Props::default()
        };
        let g = GeoSp::new(&q, w);
        assert!(q.deplacer(P_CURSEUR, g.x_log(-10.0), g.yb, w, 0.0));
        assert_eq!(domaine(10f32.powf(q.log_curseur())), "rayons X");
        let mut e = Props {
            mode: Mode::Spectre,
            spectre: Spectre::Emission,
            ..Props::default()
        };
        let g = GeoSp::new(&e, w);
        assert!(e
            .survol(g.x_nm(656.28), g.yb + 3.0, w, 0.0)
            .unwrap()
            .contains("656"));
        e.montrer_curseur = false;
        assert!(e.poignees(w, 0.0).is_empty());

        // Corde : λ, amplitude et temps.
        let mut o = Props {
            mode: Mode::Onde,
            ..Props::default()
        };
        let ps = o.poignees(w, 0.0);
        assert_eq!(ps.len(), 3);
        let l = ps.iter().find(|p| p.id == P_LAMBDA).unwrap().clone();
        assert!(o.deplacer(P_LAMBDA, l.x + 30.0, l.y, w, 0.0));
        assert!(o.longueur_onde > 0.5);
        let a = o
            .poignees(w, 0.0)
            .into_iter()
            .find(|p| p.id == P_AMPLITUDE)
            .unwrap();
        assert!(o.deplacer(P_AMPLITUDE, a.x, a.y - 10.0, w, 0.0));
        assert!(o.onde_amplitude > 2.0);
        let t = o
            .poignees(w, 0.0)
            .into_iter()
            .find(|p| p.id == P_TEMPS)
            .unwrap();
        assert!(o.deplacer(P_TEMPS, t.x - 100.0, t.y, w, 0.0));
        assert!(o.instant < 3.0);
    }
}
