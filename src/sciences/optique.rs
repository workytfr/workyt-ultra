//! Optique : lentille mince avec le tracé des trois rayons particuliers, réflexion sur un miroir
//! plan, réfraction (lois de Snell-Descartes, réflexion totale) et dispersion par un prisme.
//!
//! Conventions françaises : mesures algébriques orientées dans le sens de propagation de la
//! lumière (de gauche à droite) et vers le haut ; relation de conjugaison
//! 1/OA' − 1/OA = 1/f' ; grandissement γ = A'B'/AB = OA'/OA.
//!
//! L'outil est « vivant » : on glisse l'objet AB, sa hauteur ou le foyer F' directement sur la
//! fiche, ou le point d'incidence et la source en réflexion, réfraction et dispersion.

use super::*;
use crate::ui::widgets::{chip, section, toggle};
use std::fmt::Write as _;

// ─────────────────────────────── Modèle ───────────────────────────────

/// La situation étudiée.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    #[default]
    Lentille,
    Reflexion,
    Refraction,
    Prisme,
}

impl Mode {
    pub const TOUS: [Mode; 4] = [
        Mode::Lentille,
        Mode::Reflexion,
        Mode::Refraction,
        Mode::Prisme,
    ];
    pub fn libelle(self) -> &'static str {
        match self {
            Mode::Lentille => "Lentille mince",
            Mode::Reflexion => "Réflexion",
            Mode::Refraction => "Réfraction",
            Mode::Prisme => "Prisme",
        }
    }
}

/// Milieu transparent pour la réfraction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Milieu {
    #[default]
    Air,
    Eau,
    Verre,
    Diamant,
}

impl Milieu {
    pub const TOUS: [Milieu; 4] = [Milieu::Air, Milieu::Eau, Milieu::Verre, Milieu::Diamant];
    /// Indice de réfraction usuel.
    pub fn indice(self) -> f32 {
        match self {
            Milieu::Air => 1.00,
            Milieu::Eau => 1.33,
            Milieu::Verre => 1.50,
            Milieu::Diamant => 2.42,
        }
    }
    pub fn nom(self) -> &'static str {
        match self {
            Milieu::Air => "Air",
            Milieu::Eau => "Eau",
            Milieu::Verre => "Verre",
            Milieu::Diamant => "Diamant",
        }
    }
    fn fond(self) -> &'static str {
        match self {
            Milieu::Air => "#F4F8FB",
            Milieu::Eau => "#CBE5F6",
            Milieu::Verre => "#D7EEE7",
            Milieu::Diamant => "#E7E0F6",
        }
    }
    fn suivant(self) -> Milieu {
        match self {
            Milieu::Air => Milieu::Eau,
            Milieu::Eau => Milieu::Verre,
            Milieu::Verre => Milieu::Diamant,
            Milieu::Diamant => Milieu::Air,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub mode: Mode,
    // Lentille mince
    /// Vrai : lentille convergente (f' > 0) ; faux : divergente (f' < 0).
    pub convergente: bool,
    /// Distance focale |f'| en cm.
    pub focale: f32,
    /// Position algébrique de l'objet OA en cm (négative : objet réel, à gauche).
    pub oa: f32,
    /// Taille algébrique de l'objet AB en cm.
    pub ab: f32,
    /// Tracer les trois rayons particuliers.
    pub rayons: bool,
    /// Afficher les valeurs calculées sous le schéma.
    pub valeurs: bool,
    /// Demi-largeur du cadre en cm (0 : automatique). Ne grandit que si le contenu en sort.
    pub cadre_x: f32,
    /// Demi-hauteur du cadre en cm (0 : automatique).
    pub cadre_y: f32,
    // Réflexion et réfraction
    /// Angle d'incidence en degrés.
    pub incidence: f32,
    /// Position du point d'incidence sur la surface (0 à 1 de la largeur).
    pub position: f32,
    /// Montrer l'image S' de la source dans le miroir.
    pub image_miroir: bool,
    pub milieu1: Milieu,
    pub milieu2: Milieu,
    // Prisme
    /// Angle d'incidence sur la première face du prisme, en degrés.
    pub prisme_incidence: f32,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            mode: Mode::Lentille,
            convergente: true,
            focale: 10.0,
            oa: -25.0,
            ab: 3.0,
            rayons: true,
            valeurs: true,
            cadre_x: 0.0,
            cadre_y: 0.0,
            incidence: 40.0,
            position: 0.5,
            image_miroir: true,
            milieu1: Milieu::Air,
            milieu2: Milieu::Eau,
            prisme_incidence: 50.0,
        }
    }
}

/// Une valeur finie bornée, sinon la valeur par défaut.
fn borne(v: f32, defaut: f32, min: f32, max: f32) -> f32 {
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        defaut
    }
}

impl Props {
    /// (f', OA, AB) en cm, assainis : f' signé, objet réel, taille jamais nulle.
    pub fn lentille(&self) -> (f32, f32, f32) {
        let fa = borne(self.focale, 10.0, 0.5, 500.0);
        let f = if self.convergente { fa } else { -fa };
        let oa = borne(self.oa, -25.0, -1000.0, -0.2);
        let mut ab = borne(self.ab, 3.0, -200.0, 200.0);
        if ab.abs() < 0.05 {
            ab = if ab < 0.0 { -0.05 } else { 0.05 };
        }
        (f, oa, ab)
    }

    fn i_deg(&self) -> f32 {
        borne(self.incidence, 40.0, 0.0, 89.0)
    }

    fn pos(&self) -> f32 {
        borne(self.position, 0.5, 0.2, 0.8)
    }

    fn i_prisme(&self) -> f32 {
        borne(self.prisme_incidence, 50.0, 0.0, 85.0)
    }

    /// Demi-étendues (cm) du cadre de la lentille : celles enregistrées, agrandies seulement si
    /// le contenu (objet, foyers, image raisonnablement proche) en sortirait.
    pub fn cadre(&self) -> (f32, f32) {
        let (f, oa, ab) = self.lentille();
        let fa = f.abs();
        let mut bx = (oa.abs() * 1.15).max(fa * 1.6).max(2.0);
        let mut by = (ab.abs() * 1.5).max(0.3);
        if let Some((oap, g)) = conjuguer(oa, f) {
            if oap.abs() <= 2.0 * oa.abs().max(fa) {
                bx = bx.max(oap.abs() * 1.12);
            }
            by = by.max((g * ab).abs().min(2.5 * ab.abs()) * 1.15);
        }
        let cx = if self.cadre_x.is_finite() {
            self.cadre_x
        } else {
            0.0
        };
        let cy = if self.cadre_y.is_finite() {
            self.cadre_y
        } else {
            0.0
        };
        (cx.max(bx).min(1.0e4), cy.max(by).min(1.0e4))
    }

    /// Fige l'échelle actuelle pour qu'elle ne saute pas pendant une manipulation.
    fn figer(&mut self) {
        let (x, y) = self.cadre();
        self.cadre_x = x;
        self.cadre_y = y;
    }
}

/// Relation de conjugaison : renvoie (OA', γ), ou `None` si l'image est à l'infini
/// (objet dans le plan focal objet).
pub fn conjuguer(oa: f32, f: f32) -> Option<(f32, f32)> {
    let (oa, f) = (oa as f64, f as f64);
    if !(oa.is_finite() && f.is_finite()) || oa.abs() < 1e-9 || f.abs() < 1e-9 {
        return None;
    }
    let d = f + oa;
    if d.abs() < 1e-6 * f.abs() {
        return None;
    }
    let oap = oa * f / d;
    let g = oap / oa;
    if oap.is_finite() && g.is_finite() && oap.abs() < 1e7 {
        Some((oap as f32, g as f32))
    } else {
        None
    }
}

/// Nature de l'image d'un objet réel.
pub fn nature(oa: f32, f: f32) -> String {
    match conjuguer(oa, f) {
        None => "Objet dans le plan focal : image rejetée à l'infini".into(),
        Some((oap, g)) => {
            let reelle = if oap > 0.0 { "réelle" } else { "virtuelle" };
            let sens = if g > 0.0 { "droite" } else { "renversée" };
            let taille = if (g.abs() - 1.0).abs() < 0.005 {
                "de même taille"
            } else if g.abs() > 1.0 {
                "agrandie"
            } else {
                "réduite"
            };
            format!("Image {reelle}, {sens}, {taille}")
        }
    }
}

/// Loi de Snell-Descartes : angle de réfraction en degrés, `None` en cas de réflexion totale.
pub fn refraction(n1: f32, n2: f32, i1_deg: f32) -> Option<f32> {
    let n1 = sain(n1, 1.0);
    let n2 = sain(n2, 1.0);
    let s = n1 / n2 * fini(i1_deg).to_radians().sin();
    if s > 1.0 + 1e-6 {
        None
    } else {
        Some(s.clamp(-1.0, 1.0).asin().to_degrees())
    }
}

/// Angle limite (degrés) quand la lumière passe vers un milieu moins réfringent.
pub fn angle_limite(n1: f32, n2: f32) -> Option<f32> {
    let n1 = sain(n1, 1.0);
    let n2 = sain(n2, 1.0);
    if n1 > n2 {
        Some((n2 / n1).asin().to_degrees())
    } else {
        None
    }
}

/// Indice du verre flint du prisme (loi de Cauchy, λ en nm).
pub fn indice_flint(lambda_nm: f32) -> f32 {
    let l = sain(lambda_nm, 589.0) / 1000.0;
    1.590 + 0.0110 / (l * l)
}

// ─────────────────────────────── Aides de dessin ───────────────────────────────

const RAYON1: &str = "#D93A3F";
const RAYON2: &str = "#3E8FC4";
const RAYON3: &str = "#4CA82E";
const LASER: &str = "#E0313A";

fn n2(v: f32) -> String {
    format!("{:.2}", fini(v).clamp(-1.0e5, 1.0e5))
}

fn k_de(w: f32) -> f32 {
    (w / 520.0).clamp(0.74, 1.4)
}

/// Remplace le signe moins ASCII par le vrai signe « − ».
fn moins(s: String) -> String {
    if let Some(r) = s.strip_prefix('-') {
        format!("−{r}")
    } else {
        s
    }
}

/// Mesure algébrique avec son signe explicite (« +16,7 », « −25 »).
fn alg(v: f32, d: usize) -> String {
    let s = nombre(v as f64, d);
    if v > 0.0 && s != "0" {
        format!("+{s}")
    } else {
        moins(s)
    }
}

/// Indice de réfraction avec deux décimales (« 1,00 », « 1,33 »).
fn indice_txt(n: f32) -> String {
    format!("{:.2}", fini(n)).replace('.', ",")
}

/// Nom surmonté d'une barre (mesure algébrique).
fn barre(s: &str) -> String {
    format!(r#"<tspan text-decoration="overline">{}</tspan>"#, esc(s))
}

/// Nom avec un indice (n₁, i₂…).
fn ind(base: &str, i: &str, taille: f32) -> String {
    format!(
        r#"{}<tspan font-size="{}" baseline-shift="sub">{}</tspan>"#,
        esc(base),
        n2(taille * 0.72),
        esc(i)
    )
}

/// Texte dont le contenu est déjà du SVG (tspans).
fn texte_brut(
    x: f32,
    y: f32,
    taille: f32,
    couleur: &str,
    ancre: &str,
    gras: bool,
    contenu: &str,
) -> String {
    format!(
        r#"<text x="{}" y="{}" font-family="{POLICE}" font-size="{}" fill="{couleur}" text-anchor="{ancre}"{}>{contenu}</text>"#,
        n2(x),
        n2(y),
        n2(sain(taille, 12.0)),
        if gras { r#" font-weight="bold""# } else { "" },
    )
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

/// Pointe de flèche pleine dont le sommet est en (x, y), orientée selon (dx, dy).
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

fn point(s: &mut String, x: f32, y: f32, r: f32, couleur: &str) {
    let _ = write!(
        s,
        r##"<circle cx="{}" cy="{}" r="{}" fill="{couleur}" stroke="#FFFFFF" stroke-width="{}"/>"##,
        n2(x),
        n2(y),
        n2(r),
        n2(r * 0.4)
    );
}

/// Arc d'angle de centre (cx, cy) entre deux directions (angles d'écran en radians).
fn arc(s: &mut String, cx: f32, cy: f32, r: f32, a: f32, b: f32, couleur: &str, ep: f32) {
    let mut d = b - a;
    while d > std::f32::consts::PI {
        d -= 2.0 * std::f32::consts::PI;
    }
    while d < -std::f32::consts::PI {
        d += 2.0 * std::f32::consts::PI;
    }
    if d.abs() < 0.01 {
        return;
    }
    let (x1, y1) = (cx + r * a.cos(), cy + r * a.sin());
    let (x2, y2) = (cx + r * (a + d).cos(), cy + r * (a + d).sin());
    let _ = write!(
        s,
        r#"<path d="M {} {} A {} {} 0 0 {} {} {}" fill="none" stroke="{couleur}" stroke-width="{}"/>"#,
        n2(x1),
        n2(y1),
        n2(r),
        n2(r),
        if d > 0.0 { 1 } else { 0 },
        n2(x2),
        n2(y2),
        n2(ep)
    );
}

/// Pas de graduation « joli » (1, 2, 5 × 10ⁿ) au moins égal à `v`.
fn pas_joli(v: f32) -> f32 {
    let v = sain(v, 1.0);
    let e = 10f32.powf(v.log10().floor());
    for m in [1.0, 2.0, 5.0, 10.0] {
        if m * e >= v * 0.999 {
            return m * e;
        }
    }
    10.0 * e
}

/// Découpe le segment [a, b] par le rectangle (Liang-Barsky).
fn couper(
    a: (f32, f32),
    b: (f32, f32),
    xmin: f32,
    xmax: f32,
    ymin: f32,
    ymax: f32,
) -> Option<((f32, f32), (f32, f32))> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0f32, 1f32);
    for (p, q) in [
        (-dx, a.0 - xmin),
        (dx, xmax - a.0),
        (-dy, a.1 - ymin),
        (dy, ymax - a.1),
    ] {
        if !p.is_finite() || !q.is_finite() {
            return None;
        }
        if p.abs() < 1e-12 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                if r > t1 {
                    return None;
                }
                t0 = t0.max(r);
            } else {
                if r < t0 {
                    return None;
                }
                t1 = t1.min(r);
            }
        }
    }
    Some((
        (a.0 + t0 * dx, a.1 + t0 * dy),
        (a.0 + t1 * dx, a.1 + t1 * dy),
    ))
}

/// Distance depuis (x, y) dans la direction (dx, dy) jusqu'au bord du rectangle.
fn jusquau_bord(x: f32, y: f32, dx: f32, dy: f32, x0: f32, x1: f32, y0: f32, y1: f32) -> f32 {
    let mut d = f32::MAX;
    if dx > 1e-6 {
        d = d.min((x1 - x) / dx);
    } else if dx < -1e-6 {
        d = d.min((x0 - x) / dx);
    }
    if dy > 1e-6 {
        d = d.min((y1 - y) / dy);
    } else if dy < -1e-6 {
        d = d.min((y0 - y) / dy);
    }
    if d == f32::MAX {
        0.0
    } else {
        d.max(0.0)
    }
}

/// Mise en page commune : en-tête, zone de dessin, lignes de valeurs.
struct Page {
    k: f32,
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    lignes: usize,
}

fn lignes_valeurs(p: &Props, w: f32) -> usize {
    if !p.valeurs {
        0
    } else if w >= 430.0 {
        2
    } else {
        3
    }
}

fn haut_valeurs(lignes: usize, k: f32) -> f32 {
    if lignes == 0 {
        10.0 * k
    } else {
        10.0 * k + lignes as f32 * 15.0 * k
    }
}

fn page(p: &Props, w: f32, h: f32) -> Page {
    let k = k_de(w);
    let lignes = lignes_valeurs(p, w);
    let m = 10.0 * k;
    let y0 = 28.0 * k;
    let y1 = (h - haut_valeurs(lignes, k)).max(y0 + 40.0);
    Page {
        k,
        x0: m,
        x1: (w - m).max(m + 40.0),
        y0,
        y1,
        lignes,
    }
}

fn hauteur_zone(p: &Props, w: f32) -> f32 {
    match p.mode {
        Mode::Lentille => (w * 0.5).clamp(120.0, 430.0),
        Mode::Reflexion | Mode::Refraction => (w * 0.52).clamp(130.0, 430.0),
        Mode::Prisme => (w * 0.46).clamp(120.0, 390.0),
    }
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

/// Ligne de valeurs numéro `i` sous la zone de dessin.
fn y_valeur(pg: &Page, i: usize) -> f32 {
    pg.y1 + 17.0 * pg.k + i as f32 * 15.0 * pg.k
}

fn fond_zone(s: &mut String, pg: &Page) {
    let _ = write!(
        s,
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#FAF9F6" stroke="#EFEBE4" stroke-width="1"/>"##,
        n2(pg.x0),
        n2(pg.y0),
        n2(pg.x1 - pg.x0),
        n2(pg.y1 - pg.y0),
        n2(8.0 * pg.k)
    );
}

// ─────────────────────────────── Lentille mince ───────────────────────────────

struct GeoL {
    pg: Page,
    ox: f32,
    ya: f32,
    sx: f32,
    sy: f32,
    /// Demi-hauteur de la lentille en pixels.
    demi: f32,
    ex: f32,
    f: f32,
    oa: f32,
    ab: f32,
    img: Option<(f32, f32)>,
}

impl GeoL {
    fn new(p: &Props, w: f32, h: f32) -> Self {
        let pg = page(p, w, h);
        let k = pg.k;
        let (f, oa, ab) = p.lentille();
        let (ex, ey) = p.cadre();
        let ox = (pg.x0 + pg.x1) / 2.0;
        let ya = (pg.y0 + pg.y1) / 2.0;
        let demi = ((pg.y1 - pg.y0) / 2.0 - 17.0 * k).max(10.0);
        let sx = ((pg.x1 - pg.x0) / 2.0 - 6.0 * k).max(10.0) / ex;
        let sy = demi * 0.94 / ey;
        GeoL {
            pg,
            ox,
            ya,
            sx,
            sy,
            demi,
            ex,
            f,
            oa,
            ab,
            img: conjuguer(oa, f),
        }
    }
    fn px(&self, x: f32) -> f32 {
        self.ox + x * self.sx
    }
    fn py(&self, y: f32) -> f32 {
        self.ya - y * self.sy
    }
    fn vers_cm(&self, x: f32) -> f32 {
        (x - self.ox) / self.sx
    }
    /// Boîte de découpe en cm (la zone de dessin).
    fn boite(&self) -> (f32, f32, f32, f32) {
        let bx = (self.pg.x1 - self.pg.x0) / 2.0 / self.sx;
        let by = (self.pg.y1 - self.pg.y0) / 2.0 / self.sy;
        (-bx, bx, -by, by)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Plein,
    Tirets,
}

/// Segment de rayon en cm, avec éventuellement une flèche à la fraction donnée.
struct Seg {
    a: (f32, f32),
    b: (f32, f32),
    style: Style,
    fleche: Option<f32>,
}

fn seg(a: (f32, f32), b: (f32, f32), style: Style, fleche: Option<f32>) -> Seg {
    Seg {
        a,
        b,
        style,
        fleche,
    }
}

/// Les trois rayons particuliers issus de B, en cm. Une lentille mince fait passer un rayon de
/// pente u à la hauteur y à la pente u − y/f'.
fn rayons_particuliers(
    f: f32,
    oa: f32,
    ab: f32,
    img: Option<(f32, f32)>,
    ex: f32,
) -> Vec<(&'static str, Vec<Seg>)> {
    let b = (oa, ab);
    let xe = ex * 1.6;
    let fr = 0.5 * ex / xe;
    let virtuelle = img.filter(|(oap, _)| *oap < 0.0).map(|(oap, _)| oap);
    let mut out = Vec::new();

    // Émergent depuis (0, yl) avec la pente u, et son prolongement vers une image virtuelle.
    // `jusqua` : abscisse minimale du prolongement (F' pour le rayon 1 d'une divergente).
    let emergent = |segs: &mut Vec<Seg>, yl: f32, u: f32, jusqua: f32| {
        segs.push(seg((0.0, yl), (xe, yl + u * xe), Style::Plein, Some(fr)));
        if let Some(oap) = virtuelle {
            let x = oap.min(jusqua);
            segs.push(seg((0.0, yl), (x, yl + u * x), Style::Tirets, None));
        }
    };

    // 1. Parallèle à l'axe → émerge en passant (ou semblant passer) par F'.
    let mut r1 = vec![seg(b, (0.0, ab), Style::Plein, Some(0.5))];
    emergent(&mut r1, ab, -ab / f, if f < 0.0 { f } else { 0.0 });
    out.push((RAYON1, r1));

    // 2. Passant par le centre optique O → non dévié.
    let mut r2 = vec![seg(b, (0.0, 0.0), Style::Plein, Some(0.5))];
    emergent(&mut r2, 0.0, ab / oa, 0.0);
    out.push((RAYON2, r2));

    // 3. Passant (ou semblant passer) par F → émerge parallèle à l'axe.
    if (f + oa).abs() > 1e-3 * f.abs() {
        let yl = ab * f / (f + oa);
        let mut r3 = vec![seg(b, (0.0, yl), Style::Plein, Some(0.5))];
        let xf = -f;
        if xf < oa {
            r3.push(seg((xf, 0.0), b, Style::Tirets, None));
        } else if xf > 0.0 {
            r3.push(seg((0.0, yl), (xf, 0.0), Style::Tirets, None));
        }
        emergent(&mut r3, yl, 0.0, 0.0);
        out.push((RAYON3, r3));
    }
    out
}

fn svg_lentille(p: &Props, w: f32, h: f32) -> String {
    let g = GeoL::new(p, w, h);
    let pg = &g.pg;
    let k = pg.k;
    let mut s = carte(w, h);
    entete(
        &mut s,
        k,
        w,
        if g.f > 0.0 {
            "Lentille mince convergente"
        } else {
            "Lentille mince divergente"
        },
        if g.f > 0.0 {
            "Lentille convergente"
        } else {
            "Lentille divergente"
        },
    );
    if w >= 420.0 {
        s += &texte_brut(
            w - 13.0 * k,
            19.0 * k,
            10.5 * k,
            ENCRE2,
            "end",
            false,
            &format!("1/{} − 1/{} = 1/f'", barre("OA'"), barre("OA")),
        );
    }
    fond_zone(&mut s, pg);

    // Graduations (règle en bas de la zone) et axe optique.
    let pas = pas_joli(24.0 / g.sx);
    let lab = ((38.0 * k) / (pas * g.sx)).ceil().max(1.0) as i64;
    let (bx0, bx1, by0, by1) = g.boite();
    let i0 = (bx0 / pas).ceil() as i64;
    let i1 = (bx1 / pas).floor() as i64;
    if i1 - i0 < 400 {
        for i in i0..=i1 {
            let x = g.px(i as f32 * pas);
            let t = if i % lab == 0 { 4.0 * k } else { 2.5 * k };
            ligne(&mut s, (x, g.ya - t), (x, g.ya + t), ENCRE2, 0.9, None, 0.7);
            if w >= 300.0 && i % lab == 0 && x > pg.x0 + 12.0 * k && x < pg.x1 - 24.0 * k {
                s += &texte(
                    x,
                    pg.y1 - 5.0 * k,
                    8.0 * k,
                    ENCRE2,
                    "middle",
                    false,
                    &moins(nombre((i as f32 * pas) as f64, 2)),
                );
            }
        }
    }
    if w >= 300.0 {
        s += &texte(
            pg.x1 - 6.0 * k,
            pg.y1 - 5.0 * k,
            8.0 * k,
            ENCRE2,
            "end",
            true,
            "cm",
        );
    }
    ligne(
        &mut s,
        (pg.x0 + 4.0 * k, g.ya),
        (pg.x1 - 4.0 * k, g.ya),
        ENCRE2,
        1.2 * k,
        None,
        1.0,
    );
    tete(&mut s, pg.x1 - 4.0 * k, g.ya, 1.0, 0.0, 7.0 * k, ENCRE2);

    // Lentille : forme translucide et symbole normalisé.
    let (yt, yb) = (g.ya - g.demi, g.ya + g.demi);
    let bw = 7.0 * k;
    let forme = if g.f > 0.0 {
        format!(
            "M {ox} {yt} Q {} {ya} {ox} {yb} Q {} {ya} {ox} {yt} Z",
            n2(g.ox + 2.0 * bw),
            n2(g.ox - 2.0 * bw),
            ox = n2(g.ox),
            yt = n2(yt),
            yb = n2(yb),
            ya = n2(g.ya)
        )
    } else {
        format!(
            "M {} {yt} L {} {yt} Q {ox} {ya} {} {yb} L {} {yb} Q {ox} {ya} {} {yt} Z",
            n2(g.ox - bw),
            n2(g.ox + bw),
            n2(g.ox + bw),
            n2(g.ox - bw),
            n2(g.ox - bw),
            ox = n2(g.ox),
            yt = n2(yt),
            yb = n2(yb),
            ya = n2(g.ya)
        )
    };
    let _ = write!(
        s,
        r#"<path d="{forme}" fill="{CIEL}" fill-opacity="0.13"/>"#
    );
    ligne(&mut s, (g.ox, yt), (g.ox, yb), CIEL, 2.2 * k, None, 1.0);
    let a = 6.0 * k;
    for (y, sens) in [(yt, -1.0f32), (yb, 1.0)] {
        // Convergente : pointes vers l'extérieur ; divergente : vers l'intérieur.
        let d = if g.f > 0.0 { -sens } else { sens };
        let _ = write!(
            s,
            r#"<polyline points="{},{} {},{} {},{}" fill="none" stroke="{CIEL}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"#,
            n2(g.ox - a),
            n2(y + d * a),
            n2(g.ox),
            n2(y),
            n2(g.ox + a),
            n2(y + d * a),
            n2(2.2 * k)
        );
    }

    // Rayons particuliers.
    let dans = |q: (f32, f32)| q.0 >= bx0 && q.0 <= bx1 && q.1 >= by0 && q.1 <= by1;
    if p.rayons {
        for (couleur, segs) in rayons_particuliers(g.f, g.oa, g.ab, g.img, g.ex) {
            for sg in segs {
                if let Some((a, b)) = couper(sg.a, sg.b, bx0, bx1, by0, by1) {
                    let tir = if sg.style == Style::Tirets {
                        Some(4.0 * k)
                    } else {
                        None
                    };
                    ligne(
                        &mut s,
                        (g.px(a.0), g.py(a.1)),
                        (g.px(b.0), g.py(b.1)),
                        couleur,
                        1.6 * k,
                        tir,
                        if tir.is_some() { 0.8 } else { 1.0 },
                    );
                }
                if let Some(fr) = sg.fleche {
                    let m = (
                        sg.a.0 + fr * (sg.b.0 - sg.a.0),
                        sg.a.1 + fr * (sg.b.1 - sg.a.1),
                    );
                    if dans(m) {
                        let (dx, dy) = ((sg.b.0 - sg.a.0) * g.sx, -(sg.b.1 - sg.a.1) * g.sy);
                        let nn = (dx * dx + dy * dy).sqrt().max(1e-6);
                        let l = 3.5 * k;
                        tete(
                            &mut s,
                            g.px(m.0) + dx / nn * l,
                            g.py(m.1) + dy / nn * l,
                            dx,
                            dy,
                            7.5 * k,
                            couleur,
                        );
                    }
                }
            }
        }
    }

    // Points remarquables.
    let yl = g.ya + 13.0 * k;
    let mut etiquettes: Vec<(f32, &str)> = vec![(g.px(0.0) + 7.0 * k, "O")];
    point(&mut s, g.px(0.0), g.ya, 2.4 * k, ENCRE);
    for (x, nom) in [(-g.f, "F"), (g.f, "F'")] {
        if dans((x, 0.0)) {
            point(&mut s, g.px(x), g.ya, 2.8 * k, ENCRE);
            etiquettes.push((g.px(x), nom));
        }
    }
    let xa_lab = g.px(g.oa) - 7.0 * k;
    for (x, nom) in etiquettes {
        // Décale l'étiquette si elle tombe sur celle de A (objet au foyer, en 2F…).
        let x = if (x - xa_lab).abs() < 13.0 * k && g.ab > 0.0 {
            xa_lab + 15.0 * k
        } else {
            x
        };
        s += &texte(x, yl, 10.0 * k, ENCRE, "middle", true, nom);
    }

    // Objet AB.
    let (xa, yb_) = (g.px(g.oa), g.py(g.ab));
    let sens = if g.ab > 0.0 { 1.0 } else { -1.0 };
    ligne(
        &mut s,
        (xa, g.ya),
        (xa, yb_ + sens * 6.0 * k),
        ENCRE,
        2.6 * k,
        None,
        1.0,
    );
    tete(&mut s, xa, yb_, 0.0, -sens, 9.0 * k, ENCRE);
    s += &texte(
        xa - 7.0 * k,
        g.ya + if sens > 0.0 { 13.0 * k } else { -6.0 * k },
        10.0 * k,
        ENCRE,
        "middle",
        true,
        "A",
    );
    s += &texte(
        xa - 8.0 * k,
        yb_ + if sens > 0.0 { 2.0 * k } else { 10.0 * k },
        10.0 * k,
        ENCRE,
        "end",
        true,
        "B",
    );

    // Image A'B'.
    let mut hors_cadre = false;
    if let Some((oap, gam)) = g.img {
        let hb = gam * g.ab;
        let virt = oap < 0.0;
        match couper((oap, 0.0), (oap, hb), bx0, bx1, by0, by1) {
            Some((a, b)) => {
                let sens = if hb > 0.0 { 1.0 } else { -1.0 };
                let tip_in = dans((oap, hb));
                let fin = if tip_in {
                    g.py(b.1) + sens * 6.0 * k
                } else {
                    g.py(b.1)
                };
                ligne(
                    &mut s,
                    (g.px(a.0), g.py(a.1)),
                    (g.px(b.0), fin),
                    VIOLET,
                    2.6 * k,
                    if virt { Some(4.0 * k) } else { None },
                    1.0,
                );
                let xi = g.px(oap);
                if tip_in {
                    tete(&mut s, xi, g.py(hb), 0.0, -sens, 9.0 * k, VIOLET);
                    s += &texte(
                        xi + 7.0 * k,
                        g.py(hb) + if sens > 0.0 { -2.0 * k } else { 16.0 * k },
                        10.0 * k,
                        VIOLET,
                        "start",
                        true,
                        "B'",
                    );
                } else {
                    hors_cadre = true;
                }
                s += &texte(
                    xi + 8.0 * k,
                    g.ya + if sens > 0.0 { 13.0 * k } else { -6.0 * k },
                    10.0 * k,
                    VIOLET,
                    "middle",
                    true,
                    "A'",
                );
            }
            None => hors_cadre = true,
        }
    }

    // Valeurs.
    if pg.lignes > 0 {
        let t = 10.0 * k;
        let fp = format!("f' = {} cm", alg(g.f, 1));
        let oa = format!("{} = {} cm", barre("OA"), alg(g.oa, 1));
        let (oap, gam) = match g.img {
            Some((oap, gm)) => (
                format!("{} = {} cm", barre("OA'"), alg(oap, 1)),
                format!("γ = {}", alg(gm, 2)),
            ),
            None => (format!("{} et γ infinis", barre("OA'")), String::new()),
        };
        let mut nat = if g.img.is_none() && pg.lignes > 2 {
            "Image rejetée à l'infini".to_string()
        } else {
            nature(g.oa, g.f)
        };
        if hors_cadre && g.img.is_some() {
            nat.push_str(" (hors du cadre)");
        }
        let couleur_nat = if g.img.map(|(o, _)| o > 0.0).unwrap_or(false) {
            ENCRE
        } else {
            VIOLET
        };
        let x = pg.x0 + 3.0 * k;
        if pg.lignes == 2 {
            let fin = if gam.is_empty() {
                oap.clone()
            } else {
                format!("{oap} · {gam}")
            };
            s += &texte_brut(
                x,
                y_valeur(pg, 0),
                t,
                ENCRE,
                "start",
                false,
                &format!("{} · {oa} · {fin}", esc(&fp)),
            );
            s += &texte(x, y_valeur(pg, 1), t, couleur_nat, "start", true, &nat);
        } else {
            s += &texte_brut(
                x,
                y_valeur(pg, 0),
                t,
                ENCRE,
                "start",
                false,
                &format!("{} · {oa}", esc(&fp)),
            );
            let fin = if gam.is_empty() {
                oap.clone()
            } else {
                format!("{oap} · {gam}")
            };
            s += &texte_brut(x, y_valeur(pg, 1), t, ENCRE, "start", false, &fin);
            s += &texte(
                x,
                y_valeur(pg, 2),
                t * 0.95,
                couleur_nat,
                "start",
                true,
                &nat,
            );
        }
    }
    s
}

// ─────────────────────────────── Réflexion et réfraction ───────────────────────────────

struct GeoR {
    pg: Page,
    /// Ordonnée de la surface (miroir ou dioptre).
    ym: f32,
    /// Abscisse du point d'incidence I.
    ix: f32,
    marge: f32,
}

impl GeoR {
    fn new(p: &Props, w: f32, h: f32) -> Self {
        let pg = page(p, w, h);
        let ym = (pg.y0 + pg.y1) / 2.0;
        let ix = pg.x0 + p.pos() * (pg.x1 - pg.x0);
        let marge = 9.0 * pg.k;
        GeoR { pg, ym, ix, marge }
    }
    /// Distance du point I au bord de la moitié haute (ou basse) dans une direction.
    fn bord(&self, dx: f32, dy: f32, haut: bool) -> f32 {
        let m = self.marge;
        let (ya, yb) = if haut {
            (self.pg.y0 + m, self.ym)
        } else {
            (self.ym, self.pg.y1 - m)
        };
        jusquau_bord(
            self.ix,
            self.ym,
            dx,
            dy,
            self.pg.x0 + m,
            self.pg.x1 - m,
            ya,
            yb,
        )
    }
    /// Position de la source S pour l'incidence i (degrés). Pour le miroir, rayons incident et
    /// réfléchi ont la même longueur (`symetrique`).
    fn source(&self, i: f32, symetrique: bool) -> (f32, f32) {
        let r = i.to_radians();
        let (dx, dy) = (-r.sin(), -r.cos());
        let mut d = self.bord(dx, dy, true);
        if symetrique {
            d = d.min(self.bord(-dx, dy, true));
        }
        (self.ix + dx * d, self.ym + dy * d)
    }
    /// Incidence (degrés) correspondant à une source placée en (x, y).
    fn incidence_depuis(&self, x: f32, y: f32) -> f32 {
        let dx = (self.ix - x).max(0.0);
        let dy = (self.ym - y).max(0.5);
        dx.atan2(dy).to_degrees().clamp(0.0, 89.0)
    }
    fn pos_depuis(&self, x: f32) -> f32 {
        ((x - self.pg.x0) / (self.pg.x1 - self.pg.x0).max(1.0)).clamp(0.2, 0.8)
    }
}

/// Rayon avec une flèche en son milieu.
fn rayon(
    s: &mut String,
    a: (f32, f32),
    b: (f32, f32),
    couleur: &str,
    ep: f32,
    opacite: f32,
    k: f32,
) {
    ligne(s, a, b, couleur, ep, None, opacite);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = (dx * dx + dy * dy).sqrt();
    if n > 20.0 * k {
        let (mx, my) = (
            (a.0 + b.0) / 2.0 + dx / n * 4.0 * k,
            (a.1 + b.1) / 2.0 + dy / n * 4.0 * k,
        );
        let mut t = String::new();
        tete(&mut t, mx, my, dx, dy, 8.0 * k, couleur);
        if opacite < 0.99 {
            let _ = write!(s, r#"<g opacity="{}">{t}</g>"#, n2(opacite));
        } else {
            s.push_str(&t);
        }
    }
}

/// Source lumineuse (petite lampe).
fn lampe(s: &mut String, x: f32, y: f32, k: f32) {
    let _ = write!(
        s,
        r#"<circle cx="{}" cy="{}" r="{}" fill="{ORANGE}" fill-opacity="0.22"/>"#,
        n2(x),
        n2(y),
        n2(8.0 * k)
    );
    point(s, x, y, 4.0 * k, ORANGE);
}

/// Normale en pointillés passant par I.
fn normale(s: &mut String, g: &GeoR, k: f32, libelle: bool) {
    let pg = &g.pg;
    ligne(
        s,
        (g.ix, pg.y0 + 6.0 * k),
        (g.ix, pg.y1 - 6.0 * k),
        ENCRE2,
        1.0 * k,
        Some(4.0 * k),
        0.8,
    );
    if libelle {
        s.push_str(&texte(
            g.ix + 5.0 * k,
            pg.y0 + 14.0 * k,
            8.5 * k,
            ENCRE2,
            "start",
            false,
            "normale",
        ));
    }
}

/// Arc et étiquette d'un angle entre la normale (direction `n`, angle d'écran) et un rayon.
fn angle(
    s: &mut String,
    g: &GeoR,
    k: f32,
    a_normale: f32,
    a_rayon: f32,
    couleur: &str,
    etiquette: &str,
) {
    let r = 26.0 * k;
    arc(s, g.ix, g.ym, r, a_normale, a_rayon, couleur, 1.3 * k);
    let mut d = a_rayon - a_normale;
    while d > std::f32::consts::PI {
        d -= 2.0 * std::f32::consts::PI;
    }
    while d < -std::f32::consts::PI {
        d += 2.0 * std::f32::consts::PI;
    }
    let m = a_normale + d / 2.0;
    let (lx, ly) = (
        g.ix + (r + 11.0 * k) * m.cos(),
        g.ym + (r + 11.0 * k) * m.sin() + 3.5 * k,
    );
    s.push_str(&texte_brut(
        lx,
        ly,
        9.5 * k,
        couleur,
        "middle",
        true,
        etiquette,
    ));
}

const HAUT: f32 = -std::f32::consts::FRAC_PI_2;
const BAS: f32 = std::f32::consts::FRAC_PI_2;

fn svg_reflexion(p: &Props, w: f32, h: f32) -> String {
    let g = GeoR::new(p, w, h);
    let pg = &g.pg;
    let k = pg.k;
    let i = p.i_deg();
    let r = i.to_radians();
    let mut s = carte(w, h);
    entete(&mut s, k, w, "Réflexion sur un miroir plan", "Miroir plan");
    if w >= 420.0 {
        s += &texte(
            w - 13.0 * k,
            19.0 * k,
            10.5 * k,
            ENCRE2,
            "end",
            false,
            "Loi de la réflexion : r = i",
        );
    }
    fond_zone(&mut s, pg);

    // Miroir : face réfléchissante et hachures à l'arrière.
    let _ = write!(
        s,
        r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#CFE3F0" stroke="#7FA7C2" stroke-width="{}"/>"##,
        n2(pg.x0 + 4.0 * k),
        n2(g.ym - 1.5 * k),
        n2(pg.x1 - pg.x0 - 8.0 * k),
        n2(3.0 * k),
        n2(0.8 * k)
    );
    let mut x = pg.x0 + 10.0 * k;
    while x < pg.x1 - 2.0 * k {
        ligne(
            &mut s,
            (x, g.ym + 2.0 * k),
            (x - 6.0 * k, g.ym + 8.0 * k),
            ENCRE2,
            0.9 * k,
            None,
            0.55,
        );
        x += 9.0 * k;
    }
    normale(&mut s, &g, k, true);

    // Rayons incident et réfléchi de même longueur.
    let (dx, dy) = (-r.sin(), -r.cos());
    let src = g.source(i, true);
    let fin = (2.0 * g.ix - src.0, src.1);
    let d = (g.ym - src.1).hypot(g.ix - src.0);
    let ii = (g.ix, g.ym);

    // Image S' symétrique de S par rapport au miroir.
    if p.image_miroir && d > 1.0 {
        let im = (src.0, 2.0 * g.ym - src.1);
        ligne(&mut s, ii, im, LASER, 1.3 * k, Some(4.0 * k), 0.6);
        ligne(&mut s, src, im, ENCRE2, 0.9 * k, Some(2.5 * k), 0.6);
        let c = 5.0 * k;
        let sg = if src.0 < g.ix { 1.0 } else { -1.0 };
        let _ = write!(
            s,
            r#"<polyline points="{},{} {},{} {},{}" fill="none" stroke="{ENCRE2}" stroke-width="{}" stroke-opacity="0.7"/>"#,
            n2(src.0 + sg * c),
            n2(g.ym - 1.5 * k),
            n2(src.0 + sg * c),
            n2(g.ym - 1.5 * k - c),
            n2(src.0),
            n2(g.ym - 1.5 * k - c),
            n2(0.9 * k)
        );
        // Codage des longueurs égales SH = HS'.
        for yy in [(src.1 + g.ym) / 2.0, (im.1 + g.ym) / 2.0] {
            ligne(
                &mut s,
                (src.0 - 3.5 * k, yy - 2.0 * k),
                (src.0 + 3.5 * k, yy + 2.0 * k),
                ENCRE2,
                1.0 * k,
                None,
                0.8,
            );
        }
        point(&mut s, im.0, im.1, 3.6 * k, VIOLET);
        s += &texte(
            im.0 - 8.0 * k,
            im.1 + 4.0 * k,
            10.0 * k,
            VIOLET,
            "end",
            true,
            "S'",
        );
    }

    rayon(&mut s, src, ii, LASER, 1.9 * k, 1.0, k);
    rayon(&mut s, ii, fin, LASER, 1.9 * k, 1.0, k);
    if i >= 1.0 {
        angle(&mut s, &g, k, HAUT, dy.atan2(dx), ENCRE, "i");
        angle(&mut s, &g, k, HAUT, dy.atan2(-dx), ENCRE, "r");
    }
    lampe(&mut s, src.0, src.1, k);
    s += &texte(
        src.0 + 9.0 * k,
        src.1 + 4.0 * k,
        10.0 * k,
        ENCRE,
        "start",
        true,
        "S",
    );
    s += &texte(
        g.ix + 5.0 * k,
        g.ym + 19.0 * k,
        10.0 * k,
        ENCRE,
        "start",
        true,
        "I",
    );

    if pg.lignes > 0 {
        let t = 10.0 * k;
        let x = pg.x0 + 3.0 * k;
        let a = format!("Angle d'incidence i = {}°", nombre(i as f64, 1));
        let b = format!("Angle de réflexion r = {}°", nombre(i as f64, 1));
        let c = if p.image_miroir {
            "L'image S' est le symétrique de S par rapport au miroir."
        } else {
            "Le rayon réfléchi est dans le plan d'incidence et r = i."
        };
        if pg.lignes == 2 {
            s += &texte(
                x,
                y_valeur(pg, 0),
                t,
                ENCRE,
                "start",
                true,
                &format!("{a} · {b}"),
            );
            s += &texte(x, y_valeur(pg, 1), t, ENCRE2, "start", false, c);
        } else {
            s += &texte(x, y_valeur(pg, 0), t, ENCRE, "start", true, &a);
            s += &texte(x, y_valeur(pg, 1), t, ENCRE, "start", true, &b);
            s += &texte(
                x,
                y_valeur(pg, 2),
                t * 0.9,
                ENCRE2,
                "start",
                false,
                if p.image_miroir {
                    "S' symétrique de S"
                } else {
                    "r = i"
                },
            );
        }
    }
    s
}

/// Zones cliquables des étiquettes de milieux (x, y, largeur, hauteur) : haut puis bas.
fn zones_milieux(g: &GeoR) -> [(f32, f32, f32, f32); 2] {
    let k = g.pg.k;
    let l = (110.0 * k).min((g.ix - g.pg.x0 - 14.0 * k).max(30.0));
    [
        (g.pg.x0 + 2.0 * k, g.ym - 20.0 * k, l, 18.0 * k),
        (g.pg.x0 + 2.0 * k, g.ym + 2.0 * k, l, 18.0 * k),
    ]
}

fn svg_refraction(p: &Props, w: f32, h: f32) -> String {
    let g = GeoR::new(p, w, h);
    let pg = &g.pg;
    let k = pg.k;
    let (n1, n2_) = (p.milieu1.indice(), p.milieu2.indice());
    let i1 = p.i_deg();
    let r1 = i1.to_radians();
    let i2 = refraction(n1, n2_, i1);
    let mut s = carte(w, h);
    entete(&mut s, k, w, "Réfraction de la lumière", "Réfraction");
    if w >= 420.0 {
        s += &texte_brut(
            w - 13.0 * k,
            19.0 * k,
            10.5 * k,
            ENCRE2,
            "end",
            false,
            &format!(
                "{} sin {} = {} sin {}",
                ind("n", "1", 10.5 * k),
                ind("i", "1", 10.5 * k),
                ind("n", "2", 10.5 * k),
                ind("i", "2", 10.5 * k)
            ),
        );
    }

    // Les deux milieux.
    let _ = write!(
        s,
        r#"<defs><clipPath id="optique-milieux"><rect x="{}" y="{}" width="{}" height="{}" rx="{}"/></clipPath></defs><g clip-path="url(#optique-milieux)"><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/></g>"#,
        n2(pg.x0),
        n2(pg.y0),
        n2(pg.x1 - pg.x0),
        n2(pg.y1 - pg.y0),
        n2(8.0 * k),
        n2(pg.x0),
        n2(pg.y0),
        n2(pg.x1 - pg.x0),
        n2(g.ym - pg.y0),
        p.milieu1.fond(),
        n2(pg.x0),
        n2(g.ym),
        n2(pg.x1 - pg.x0),
        n2(pg.y1 - g.ym),
        p.milieu2.fond()
    );
    ligne(
        &mut s,
        (pg.x0, g.ym),
        (pg.x1, g.ym),
        "#7FA7C2",
        1.4 * k,
        None,
        1.0,
    );
    normale(&mut s, &g, k, true);

    let ii = (g.ix, g.ym);
    let (dx, dy) = (-r1.sin(), -r1.cos());
    let src = g.source(i1, false);
    let dr = g.bord(-dx, dy, true);
    let refl = (g.ix - dx * dr, g.ym + dy * dr);

    let totale = i2.is_none();
    rayon(&mut s, src, ii, LASER, 1.9 * k, 1.0, k);
    rayon(
        &mut s,
        ii,
        refl,
        LASER,
        if totale { 1.9 * k } else { 1.4 * k },
        if totale { 1.0 } else { 0.35 },
        k,
    );
    if let Some(i2) = i2 {
        let r2 = i2.to_radians();
        let (tx, ty) = (r2.sin(), r2.cos());
        let dt = g.bord(tx, ty, false);
        let fin = (g.ix + tx * dt, g.ym + ty * dt);
        rayon(&mut s, ii, fin, LASER, 1.9 * k, 1.0, k);
        if i2 >= 1.0 {
            angle(
                &mut s,
                &g,
                k,
                BAS,
                ty.atan2(tx),
                ENCRE,
                &ind("i", "2", 9.5 * k),
            );
        }
    }
    if i1 >= 1.0 {
        angle(
            &mut s,
            &g,
            k,
            HAUT,
            dy.atan2(dx),
            ENCRE,
            &ind("i", "1", 9.5 * k),
        );
        if totale {
            angle(&mut s, &g, k, HAUT, dy.atan2(-dx), ENCRE, "r");
        }
    }
    lampe(&mut s, src.0, src.1, k);
    s += &texte(
        g.ix - 5.0 * k,
        g.ym + 13.0 * k,
        10.0 * k,
        ENCRE,
        "end",
        true,
        "I",
    );
    if totale {
        let _ = write!(
            s,
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{ROUGE}"/>"##,
            n2(g.ix + 8.0 * k),
            n2(g.ym + 8.0 * k),
            n2(104.0 * k),
            n2(17.0 * k),
            n2(8.5 * k)
        );
        s += &texte(
            g.ix + 60.0 * k,
            g.ym + 20.0 * k,
            9.5 * k,
            "#FFFFFF",
            "middle",
            true,
            "Réflexion totale",
        );
    }

    // Étiquettes des milieux (cliquables pour changer de milieu).
    let zm = zones_milieux(&g);
    for (z, (m, nn)) in zm.iter().zip([(p.milieu1, "1"), (p.milieu2, "2")]) {
        let txt = format!(
            "{} · {} = {}",
            esc(m.nom()),
            ind("n", nn, 9.5 * k),
            indice_txt(m.indice())
        );
        s += &texte_brut(
            z.0 + 6.0 * k,
            z.1 + 13.0 * k,
            9.5 * k,
            ENCRE,
            "start",
            true,
            &txt,
        );
    }

    if pg.lignes > 0 {
        let t = 10.0 * k;
        let x = pg.x0 + 3.0 * k;
        let lim = angle_limite(n1, n2_);
        let mut l1 = format!("{} = {}°", ind("i", "1", t), nombre(i1 as f64, 1));
        match i2 {
            Some(a) => {
                let _ = write!(l1, " · {} = {}°", ind("i", "2", t), nombre(a as f64, 1));
            }
            None => l1.push_str(" · pas de rayon réfracté"),
        }
        if let Some(l) = lim {
            let _ = write!(l1, " · angle limite {}°", nombre(l as f64, 1));
        }
        let l2 = match i2 {
            Some(a) => format!(
                "{} × sin {}° = {} × sin {}° = {}",
                indice_txt(n1),
                nombre(i1 as f64, 1),
                indice_txt(n2_),
                nombre(a as f64, 1),
                nombre((n1 * r1.sin()) as f64, 3)
            ),
            None => format!(
                "Réflexion totale : {} sin {} = {} > {} = {}",
                ind("n", "1", t),
                ind("i", "1", t),
                nombre((n1 * r1.sin()) as f64, 2),
                ind("n", "2", t),
                indice_txt(n2_)
            ),
        };
        if pg.lignes == 2 {
            s += &texte_brut(x, y_valeur(pg, 0), t, ENCRE, "start", true, &l1);
            s += &texte_brut(x, y_valeur(pg, 1), t, ENCRE2, "start", false, &l2);
        } else {
            let mut a = format!("{} = {}°", ind("i", "1", t), nombre(i1 as f64, 1));
            match i2 {
                Some(v) => {
                    let _ = write!(a, " · {} = {}°", ind("i", "2", t), nombre(v as f64, 1));
                }
                None => a.push_str(" · réflexion totale"),
            }
            s += &texte_brut(x, y_valeur(pg, 0), t, ENCRE, "start", true, &a);
            let b = match lim {
                Some(l) => format!("Angle limite : {}°", nombre(l as f64, 1)),
                None => "Pas de réflexion totale possible".into(),
            };
            s += &texte(x, y_valeur(pg, 1), t * 0.92, ENCRE2, "start", false, &b);
            s += &texte_brut(
                x,
                y_valeur(pg, 2),
                t * 0.92,
                ENCRE2,
                "start",
                false,
                &format!(
                    "{} sin {} = {} sin {}",
                    ind("n", "1", t),
                    ind("i", "1", t),
                    ind("n", "2", t),
                    ind("i", "2", t)
                ),
            );
        }
    }
    s
}

// ─────────────────────────────── Prisme ───────────────────────────────

type V2 = (f32, f32);

fn norme(v: V2) -> V2 {
    let n = (v.0 * v.0 + v.1 * v.1).sqrt();
    if n > 1e-9 {
        (v.0 / n, v.1 / n)
    } else {
        (1.0, 0.0)
    }
}

/// Réfraction vectorielle : `n` est la normale unitaire tournée vers le milieu d'incidence,
/// `eta` = n_incident / n_émergent. `None` : réflexion totale.
fn refracter(d: V2, n: V2, eta: f32) -> Option<V2> {
    let c = -(n.0 * d.0 + n.1 * d.1);
    let k = 1.0 - eta * eta * (1.0 - c * c);
    if k < 0.0 {
        return None;
    }
    let t = eta * c - k.sqrt();
    Some(norme((eta * d.0 + t * n.0, eta * d.1 + t * n.1)))
}

/// Intersection de la demi-droite (o, d) avec le segment [a, b] : (t, point).
fn intersection(o: V2, d: V2, a: V2, b: V2) -> Option<(f32, V2)> {
    let e = (b.0 - a.0, b.1 - a.1);
    let den = d.0 * e.1 - d.1 * e.0;
    if den.abs() < 1e-9 {
        return None;
    }
    let w = (a.0 - o.0, a.1 - o.1);
    let t = (w.0 * e.1 - w.1 * e.0) / den;
    let u = (w.0 * d.1 - w.1 * d.0) / den;
    if t > 1e-4 && (-1e-4..=1.0001).contains(&u) {
        Some((t, (o.0 + t * d.0, o.1 + t * d.1)))
    } else {
        None
    }
}

struct GeoP {
    pg: Page,
    sommets: [V2; 3],
    /// Point d'entrée (milieu de la face gauche).
    m1: V2,
    /// Abscisse de l'écran.
    xe: f32,
}

impl GeoP {
    fn new(p: &Props, w: f32, h: f32) -> Self {
        let pg = page(p, w, h);
        let k = pg.k;
        let zw = pg.x1 - pg.x0;
        let zh = pg.y1 - pg.y0;
        let s = (zw * 0.3).min(zh * 0.8).max(20.0);
        let r3 = 3f32.sqrt();
        // Sommet près du haut : le faisceau dévié vers la base garde de la place jusqu'à l'écran.
        let c = (pg.x0 + zw * 0.4, pg.y0 + 10.0 * k + s / r3);
        let sommet = (c.0, c.1 - s / r3);
        let bg = (c.0 - s / 2.0, c.1 + s / (2.0 * r3));
        let bd = (c.0 + s / 2.0, c.1 + s / (2.0 * r3));
        let m1 = ((sommet.0 + bg.0) / 2.0, (sommet.1 + bg.1) / 2.0);
        let xe = pg.x1 - 14.0 * k;
        GeoP {
            pg,
            sommets: [sommet, bg, bd],
            m1,
            xe,
        }
    }
    /// Direction du rayon incident (unitaire) pour l'incidence i en degrés : la normale
    /// rentrante de la face gauche fait +30° avec l'horizontale (écran, y vers le bas).
    fn direction(i: f32) -> V2 {
        let t = (30.0 - i).to_radians();
        (t.cos(), t.sin())
    }
    fn source(&self, i: f32) -> V2 {
        let d = Self::direction(i);
        let pg = &self.pg;
        let m = 8.0 * pg.k;
        let l = jusquau_bord(
            self.m1.0,
            self.m1.1,
            -d.0,
            -d.1,
            pg.x0 + m,
            pg.x1 - m,
            pg.y0 + m,
            pg.y1 - m,
        )
        .min((pg.x1 - pg.x0) * 0.4);
        (self.m1.0 - d.0 * l, self.m1.1 - d.1 * l)
    }
    fn incidence_depuis(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = (self.m1.0 - x, self.m1.1 - y);
        if dx <= 0.5 {
            return if dy > 0.0 { 0.0 } else { 85.0 };
        }
        (30.0 - dy.atan2(dx).to_degrees()).clamp(0.0, 85.0)
    }
    /// Normale extérieure de l'arête (a, b).
    fn normale_ext(&self, a: V2, b: V2) -> V2 {
        let c = (
            (self.sommets[0].0 + self.sommets[1].0 + self.sommets[2].0) / 3.0,
            (self.sommets[0].1 + self.sommets[1].1 + self.sommets[2].1) / 3.0,
        );
        let n = norme((b.1 - a.1, -(b.0 - a.0)));
        let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        if n.0 * (c.0 - m.0) + n.1 * (c.1 - m.1) > 0.0 {
            (-n.0, -n.1)
        } else {
            n
        }
    }
    /// Trajet d'une radiation : (point de sortie, direction émergente ou `None` si réflexion
    /// totale sur la seconde face).
    fn tracer(&self, i: f32, lambda: f32) -> Option<(V2, Option<V2>)> {
        let nv = indice_flint(lambda);
        let [a, bg, bd] = self.sommets;
        let d0 = Self::direction(i);
        let n_g = self.normale_ext(bg, a);
        let d1 = refracter(d0, n_g, 1.0 / nv)?;
        let mut best: Option<(f32, V2, V2, V2)> = None;
        for (p, q) in [(a, bd), (bg, bd)] {
            if let Some((t, pt)) = intersection(self.m1, d1, p, q) {
                if best.map(|b| t < b.0).unwrap_or(true) {
                    best = Some((t, pt, p, q));
                }
            }
        }
        let (_, pt, p, q) = best?;
        let ne = self.normale_ext(p, q);
        let d2 = refracter(d1, (-ne.0, -ne.1), nv);
        Some((pt, d2))
    }
}

/// Déviation (degrés) d'une radiation par le prisme, `None` si elle ne ressort pas.
pub fn deviation_prisme(i: f32, lambda: f32) -> Option<f32> {
    let g = GeoP::new(
        &Props {
            mode: Mode::Prisme,
            ..Props::default()
        },
        520.0,
        400.0,
    );
    let d0 = GeoP::direction(i);
    let (_, d2) = g.tracer(i, lambda)?;
    let d2 = d2?;
    Some(
        (d0.0 * d2.0 + d0.1 * d2.1)
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees(),
    )
}

fn svg_prisme(p: &Props, w: f32, h: f32) -> String {
    let g = GeoP::new(p, w, h);
    let pg = &g.pg;
    let k = pg.k;
    let i = p.i_prisme();
    let mut s = carte(w, h);
    entete(
        &mut s,
        k,
        w,
        "Dispersion de la lumière par un prisme",
        "Dispersion",
    );
    let _ = write!(
        s,
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#26231F"/>"##,
        n2(pg.x0),
        n2(pg.y0),
        n2(pg.x1 - pg.x0),
        n2(pg.y1 - pg.y0),
        n2(8.0 * k)
    );
    let _ = write!(
        s,
        r#"<defs><clipPath id="optique-prisme-zone"><rect x="{}" y="{}" width="{}" height="{}" rx="{}"/></clipPath></defs><g clip-path="url(#optique-prisme-zone)">"#,
        n2(pg.x0),
        n2(pg.y0),
        n2(pg.x1 - pg.x0),
        n2(pg.y1 - pg.y0),
        n2(8.0 * k)
    );

    // Écran.
    let _ = write!(
        s,
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#F2EFE9"/>"##,
        n2(g.xe),
        n2(pg.y0 + 8.0 * k),
        n2(5.0 * k),
        n2(pg.y1 - pg.y0 - 16.0 * k),
        n2(2.0 * k)
    );

    // Faisceau incident de lumière blanche.
    let src = g.source(i);
    ligne(&mut s, src, g.m1, "#FFFFFF", 2.4 * k, None, 0.95);

    // Radiations de 400 à 700 nm.
    let mut totale = false;
    let mut l = 400.0;
    while l <= 700.5 {
        let (r, gg, b) = super::ondes::couleur(l);
        let c = format!("#{r:02X}{gg:02X}{b:02X}");
        if let Some((pt, d2)) = g.tracer(i, l) {
            ligne(&mut s, g.m1, pt, &c, 1.0 * k, None, 0.55);
            match d2 {
                Some(d) if d.0 > 1e-3 => {
                    let t = (g.xe - pt.0) / d.0;
                    let fin = (pt.0 + d.0 * t, pt.1 + d.1 * t);
                    ligne(&mut s, pt, fin, &c, 1.4 * k, None, 0.85);
                    let _ = write!(
                        s,
                        r#"<circle cx="{}" cy="{}" r="{}" fill="{c}"/>"#,
                        n2(fin.0),
                        n2(fin.1),
                        n2(2.2 * k)
                    );
                }
                Some(_) => {}
                None => totale = true,
            }
        }
        l += 12.5;
    }
    s += "</g>";

    // Prisme en verre.
    let [a, bg, bd] = g.sommets;
    let _ = write!(
        s,
        r##"<polygon points="{},{} {},{} {},{}" fill="#BFE3F2" fill-opacity="0.22" stroke="#DDEFF7" stroke-width="{}" stroke-linejoin="round"/>"##,
        n2(a.0),
        n2(a.1),
        n2(bg.0),
        n2(bg.1),
        n2(bd.0),
        n2(bd.1),
        n2(1.4 * k)
    );
    let _ = write!(
        s,
        r##"<circle cx="{}" cy="{}" r="{}" fill="#FFFFFF" fill-opacity="0.2"/>"##,
        n2(src.0),
        n2(src.1),
        n2(8.0 * k)
    );
    point(&mut s, src.0, src.1, 4.0 * k, "#FFFFFF");
    s += &texte(
        src.0 + 2.0 * k,
        src.1 + 16.0 * k,
        8.5 * k,
        "#E8E4DD",
        "start",
        false,
        "lumière blanche",
    );
    s += &texte(
        g.xe - 4.0 * k,
        pg.y0 + 18.0 * k,
        8.5 * k,
        "#E8E4DD",
        "end",
        false,
        "écran",
    );
    if totale {
        s += &texte(
            (a.0 + bd.0) / 2.0 + 8.0 * k,
            pg.y1 - 10.0 * k,
            9.0 * k,
            "#FFB4B6",
            "middle",
            true,
            "Réflexion totale sur la 2ᵉ face",
        );
    }

    if pg.lignes > 0 {
        let t = 10.0 * k;
        let x = pg.x0 + 3.0 * k;
        let dr = deviation_prisme(i, 700.0);
        let dv = deviation_prisme(i, 400.0);
        let dev = |d: Option<f32>| {
            d.map(|v| format!("{}°", nombre(v as f64, 1)))
                .unwrap_or_else(|| "—".into())
        };
        let l1 = format!(
            "i = {}° · déviation : {} (rouge, 700 nm), {} (violet, 400 nm)",
            nombre(i as f64, 1),
            dev(dr),
            dev(dv)
        );
        let l2 = format!(
            "L'indice du verre dépend de λ : n = {} (rouge) à {} (violet).",
            nombre(indice_flint(700.0) as f64, 3),
            nombre(indice_flint(400.0) as f64, 3)
        );
        if pg.lignes == 2 {
            s += &texte(x, y_valeur(pg, 0), t, ENCRE, "start", true, &l1);
            s += &texte(x, y_valeur(pg, 1), t, ENCRE2, "start", false, &l2);
        } else {
            s += &texte(
                x,
                y_valeur(pg, 0),
                t,
                ENCRE,
                "start",
                true,
                &format!("i = {}°", nombre(i as f64, 1)),
            );
            s += &texte(
                x,
                y_valeur(pg, 1),
                t * 0.92,
                ENCRE,
                "start",
                false,
                &format!("D rouge {} · D violet {}", dev(dr), dev(dv)),
            );
            s += &texte(
                x,
                y_valeur(pg, 2),
                t * 0.92,
                ENCRE2,
                "start",
                false,
                "Le violet est le plus dévié.",
            );
        }
    }
    s
}

// ─────────────────────────────── Contrat ───────────────────────────────

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let (w, h) = (sain(w, 520.0), sain(h, 320.0));
    let s = match p.mode {
        Mode::Lentille => svg_lentille(p, w, h),
        Mode::Reflexion => svg_reflexion(p, w, h),
        Mode::Refraction => svg_refraction(p, w, h),
        Mode::Prisme => svg_prisme(p, w, h),
    };
    // « infini », « infrarouge » : la séquence « inf » est réservée aux valeurs invalides, on
    // l'écrit avec une référence de caractère (rendu identique).
    grec(&s.replace("inf", "&#105;nf"))
}

/// Montserrat n'a ni γ ni φ : on les prend dans la police des formules, toujours intégrée.
pub(crate) fn grec(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 64);
    for c in s.chars() {
        if matches!(c, 'γ' | 'φ') {
            o.push_str(r#"<tspan font-family="STIX Two Math">"#);
            o.push(c);
            o.push_str("</tspan>");
        } else {
            o.push(c);
        }
    }
    o
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let w = sain(w, 520.0);
    let k = k_de(w);
    28.0 * k + hauteur_zone(p, w) + haut_valeurs(lignes_valeurs(p, w), k)
}

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut c = false;
    section(ui, "Situation");
    ui.horizontal_wrapped(|ui| {
        for m in Mode::TOUS {
            if chip(ui, m.libelle(), p.mode == m).clicked() && p.mode != m {
                p.mode = m;
                c = true;
            }
        }
    });
    match p.mode {
        Mode::Lentille => {
            section(ui, "Lentille");
            ui.horizontal(|ui| {
                if chip(ui, "Convergente", p.convergente).clicked() && !p.convergente {
                    p.convergente = true;
                    c = true;
                }
                if chip(ui, "Divergente", !p.convergente).clicked() && p.convergente {
                    p.convergente = false;
                    c = true;
                }
            });
            c |= champ(ui, "Distance focale |f'|", &mut p.focale, 0.5, 200.0, " cm");
            section(ui, "Objet AB");
            c |= champ(ui, "Position OA", &mut p.oa, -400.0, -0.2, " cm");
            c |= champ(ui, "Taille AB", &mut p.ab, -50.0, 50.0, " cm");
            let (f, oa, _) = p.lentille();
            ui.horizontal_wrapped(|ui| {
                for (lib, v) in [
                    ("Objet en 2F", -2.0 * f.abs()),
                    ("Objet en F", -f.abs()),
                    ("Objet lointain", -5.0 * f.abs()),
                ] {
                    if chip(ui, lib, (oa - v).abs() < 1e-3).clicked() {
                        p.oa = v;
                        c = true;
                    }
                }
            });
            ui.add_space(4.0);
            let (f, oa, _) = p.lentille();
            match conjuguer(oa, f) {
                Some((oap, g)) => ui.label(format!("OA' = {} cm · γ = {}", alg(oap, 1), alg(g, 2))),
                None => ui.label("Image à l'infini"),
            };
            ui.label(egui::RichText::new(nature(oa, f)).weak());
            section(ui, "Affichage");
            c |= toggle(ui, &mut p.rayons, "Rayons particuliers").changed();
            c |= toggle(ui, &mut p.valeurs, "Valeurs calculées").changed();
            if ui
                .button("Recadrer le schéma")
                .on_hover_text("Ajuste l'échelle au contenu actuel")
                .clicked()
            {
                p.cadre_x = 0.0;
                p.cadre_y = 0.0;
                c = true;
            }
            if c {
                p.figer();
            }
        }
        Mode::Reflexion => {
            section(ui, "Rayon incident");
            c |= champ(ui, "Angle d'incidence i", &mut p.incidence, 0.0, 89.0, "°");
            let mut pos = p.position * 100.0;
            if champ(ui, "Point d'incidence", &mut pos, 20.0, 80.0, " %") {
                p.position = pos / 100.0;
                c = true;
            }
            section(ui, "Affichage");
            c |= toggle(ui, &mut p.image_miroir, "Image S' de la source").changed();
            c |= toggle(ui, &mut p.valeurs, "Valeurs").changed();
        }
        Mode::Refraction => {
            section(ui, "Milieux");
            for (lib, m) in [
                ("Milieu 1 (incidence)", &mut p.milieu1),
                ("Milieu 2", &mut p.milieu2),
            ] {
                ui.label(lib);
                ui.horizontal_wrapped(|ui| {
                    for x in Milieu::TOUS {
                        if chip(
                            ui,
                            &format!("{} ({})", x.nom(), nombre(x.indice() as f64, 2)),
                            *m == x,
                        )
                        .clicked()
                            && *m != x
                        {
                            *m = x;
                            c = true;
                        }
                    }
                });
            }
            section(ui, "Rayon incident");
            c |= champ(ui, "Angle d'incidence i₁", &mut p.incidence, 0.0, 89.0, "°");
            let (n1, n2_) = (p.milieu1.indice(), p.milieu2.indice());
            match refraction(n1, n2_, p.i_deg()) {
                Some(a) => ui.label(format!("i₂ = {}°", nombre(a as f64, 1))),
                None => ui.label("Réflexion totale"),
            };
            if let Some(l) = angle_limite(n1, n2_) {
                ui.label(
                    egui::RichText::new(format!("Angle limite : {}°", nombre(l as f64, 1))).weak(),
                );
            }
            section(ui, "Affichage");
            c |= toggle(ui, &mut p.valeurs, "Valeurs").changed();
        }
        Mode::Prisme => {
            section(ui, "Rayon incident");
            c |= champ(
                ui,
                "Angle d'incidence",
                &mut p.prisme_incidence,
                0.0,
                85.0,
                "°",
            );
            ui.label(egui::RichText::new("Prisme en verre flint, angle au sommet 60°.").weak());
            section(ui, "Affichage");
            c |= toggle(ui, &mut p.valeurs, "Valeurs").changed();
        }
    }
    c
}

pub fn exemples() -> Vec<Exemple<Props>> {
    let d = Props::default();
    vec![
        exemple(
            "Objet à 2f",
            "L'image est réelle, renversée, de même taille : γ = −1",
            Props {
                oa: -20.0,
                ab: 3.0,
                ..d.clone()
            },
        ),
        exemple(
            "La loupe",
            "Objet entre F et O : image virtuelle, droite et agrandie",
            Props {
                oa: -6.0,
                ab: 2.0,
                ..d.clone()
            },
        ),
        exemple(
            "Objet au foyer",
            "Les rayons émergents sont parallèles : image à l'infini",
            Props {
                oa: -10.0,
                ab: 3.0,
                ..d.clone()
            },
        ),
        exemple(
            "Lentille divergente",
            "Image toujours virtuelle, droite et réduite",
            Props {
                convergente: false,
                oa: -20.0,
                ab: 4.0,
                ..d.clone()
            },
        ),
        exemple(
            "Objet lointain",
            "L'image se forme presque dans le plan focal image",
            Props {
                oa: -60.0,
                ab: 4.0,
                ..d.clone()
            },
        ),
        exemple(
            "Miroir plan",
            "Angles d'incidence et de réflexion égaux, image symétrique",
            Props {
                mode: Mode::Reflexion,
                incidence: 35.0,
                ..d.clone()
            },
        ),
        exemple(
            "Réfraction air → eau",
            "Le rayon se rapproche de la normale",
            Props {
                mode: Mode::Refraction,
                incidence: 45.0,
                ..d.clone()
            },
        ),
        exemple(
            "Réflexion totale",
            "Du verre vers l'air au-delà de l'angle limite (41,8°)",
            Props {
                mode: Mode::Refraction,
                milieu1: Milieu::Verre,
                milieu2: Milieu::Air,
                incidence: 50.0,
                ..d.clone()
            },
        ),
        exemple(
            "Dispersion par un prisme",
            "La lumière blanche se décompose : le violet est le plus dévié",
            Props {
                mode: Mode::Prisme,
                ..d
            },
        ),
    ]
}

// ─────────────────────────────── Manipulation directe ───────────────────────────────

const P_OBJET: usize = 0;
const P_HAUTEUR: usize = 1;
const P_FOYER: usize = 2;
const P_INCIDENCE: usize = 10;
const P_SOURCE: usize = 11;
const P_PRISME: usize = 30;

fn arrondi(v: f32, pas: f32) -> f32 {
    (v / pas).round() * pas
}

impl super::Vivant for Props {
    fn poignees(&self, w: f32, h: f32) -> Vec<Poignee> {
        let (w, h) = (sain(w, 520.0), sain(h, 320.0));
        match self.mode {
            Mode::Lentille => {
                let g = GeoL::new(self, w, h);
                vec![
                    Poignee::new(
                        P_OBJET,
                        g.px(g.oa),
                        g.ya,
                        FormePoignee::Horizontal,
                        "Déplacer l'objet AB le long de l'axe",
                    ),
                    Poignee::new(
                        P_HAUTEUR,
                        g.px(g.oa),
                        g.py(g.ab),
                        FormePoignee::Vertical,
                        "Changer la taille de l'objet AB",
                    ),
                    Poignee::new(
                        P_FOYER,
                        g.px(g.f),
                        g.ya,
                        FormePoignee::Horizontal,
                        "Glisser F' pour changer la distance focale",
                    ),
                ]
            }
            Mode::Reflexion | Mode::Refraction => {
                let g = GeoR::new(self, w, h);
                let s = g.source(self.i_deg(), self.mode == Mode::Reflexion);
                vec![
                    Poignee::new(
                        P_INCIDENCE,
                        g.ix,
                        g.ym,
                        FormePoignee::Horizontal,
                        "Déplacer le point d'incidence I",
                    ),
                    Poignee::new(
                        P_SOURCE,
                        s.0,
                        s.1,
                        FormePoignee::Rond,
                        "Tourner le rayon incident (angle d'incidence)",
                    ),
                ]
            }
            Mode::Prisme => {
                let g = GeoP::new(self, w, h);
                let s = g.source(self.i_prisme());
                vec![Poignee::new(
                    P_PRISME,
                    s.0,
                    s.1,
                    FormePoignee::Rond,
                    "Tourner le faisceau de lumière blanche",
                )]
            }
        }
    }

    fn deplacer(&mut self, id: usize, x: f32, y: f32, w: f32, h: f32) -> bool {
        let (w, h) = (sain(w, 520.0), sain(h, 320.0));
        let (x, y) = (fini(x), fini(y));
        let avant = self.clone();
        match (self.mode, id) {
            (Mode::Lentille, P_OBJET | P_HAUTEUR | P_FOYER) => {
                self.figer();
                let g = GeoL::new(self, w, h);
                match id {
                    P_OBJET => {
                        let fa = g.f.abs();
                        let mut oa = arrondi(g.vers_cm(x), 0.1).clamp(-1000.0, -0.2);
                        // Aimantation sur F et 2F (à 5 px près) : positions remarquables.
                        for cible in [-fa, -2.0 * fa] {
                            if ((oa - cible) * g.sx).abs() < 5.0 {
                                oa = cible;
                            }
                        }
                        self.oa = oa;
                    }
                    P_HAUTEUR => {
                        let mut ab = arrondi((g.ya - y) / g.sy, 0.1).clamp(-200.0, 200.0);
                        if ab.abs() < 0.1 {
                            ab = if ab < 0.0 || g.ab < 0.0 && ab == 0.0 {
                                -0.1
                            } else {
                                0.1
                            };
                        }
                        self.ab = ab;
                    }
                    _ => {
                        let v = g.vers_cm(x);
                        let fa = if self.convergente { v } else { -v };
                        self.focale = arrondi(fa, 0.1).clamp(0.5, 500.0);
                    }
                }
                self.figer();
            }
            (Mode::Reflexion | Mode::Refraction, P_INCIDENCE) => {
                let g = GeoR::new(self, w, h);
                self.position = arrondi(g.pos_depuis(x), 0.005);
            }
            (Mode::Reflexion | Mode::Refraction, P_SOURCE) => {
                let g = GeoR::new(self, w, h);
                self.incidence = arrondi(g.incidence_depuis(x, y), 0.5);
            }
            (Mode::Prisme, P_PRISME) => {
                let g = GeoP::new(self, w, h);
                self.prisme_incidence = arrondi(g.incidence_depuis(x, y), 0.5);
            }
            _ => return false,
        }
        *self != avant
    }

    fn cliquer(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let (w, h) = (sain(w, 520.0), sain(h, 320.0));
        match self.mode {
            Mode::Lentille => {
                let g = GeoL::new(self, w, h);
                if (x - g.ox).abs() < 9.0 * g.pg.k && (y - g.ya).abs() < g.demi {
                    self.figer();
                    self.convergente = !self.convergente;
                    self.figer();
                    return true;
                }
                false
            }
            Mode::Refraction => {
                let g = GeoR::new(self, w, h);
                let z = zones_milieux(&g);
                let dans = |r: &(f32, f32, f32, f32)| {
                    x >= r.0 && x <= r.0 + r.2 && y >= r.1 && y <= r.1 + r.3
                };
                if dans(&z[0]) {
                    self.milieu1 = self.milieu1.suivant();
                    true
                } else if dans(&z[1]) {
                    self.milieu2 = self.milieu2.suivant();
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    fn survol(&self, x: f32, y: f32, w: f32, h: f32) -> Option<String> {
        let (w, h) = (sain(w, 520.0), sain(h, 320.0));
        match self.mode {
            Mode::Lentille => {
                let g = GeoL::new(self, w, h);
                let k = g.pg.k;
                if (x - g.ox).abs() < 9.0 * k
                    && (y - g.ya).abs() < g.demi
                    && (y - g.ya).abs() > 8.0 * k
                {
                    return Some(if self.convergente {
                        "Cliquer : passer en lentille divergente".into()
                    } else {
                        "Cliquer : passer en lentille convergente".into()
                    });
                }
                let pres = |px: f32, py: f32| (x - px).hypot(y - py) < 10.0 * k;
                if pres(g.px(-g.f), g.ya) {
                    return Some(format!("Foyer objet F (OF = {} cm)", alg(-g.f, 1)));
                }
                if pres(g.px(g.f), g.ya) {
                    return Some(format!("Foyer image F' (f' = {} cm)", alg(g.f, 1)));
                }
                if let Some((oap, gm)) = g.img {
                    let xi = g.px(oap);
                    let (ya, yb) = (g.ya.min(g.py(gm * g.ab)), g.ya.max(g.py(gm * g.ab)));
                    if (x - xi).abs() < 8.0 * k && y >= ya - 6.0 * k && y <= yb + 6.0 * k {
                        return Some(format!(
                            "{} : OA' = {} cm, γ = {}",
                            nature(g.oa, g.f),
                            alg(oap, 1),
                            alg(gm, 2)
                        ));
                    }
                }
                None
            }
            Mode::Refraction => {
                let g = GeoR::new(self, w, h);
                let z = zones_milieux(&g);
                for (r, m) in z.iter().zip([self.milieu1, self.milieu2]) {
                    if x >= r.0 && x <= r.0 + r.2 && y >= r.1 && y <= r.1 + r.3 {
                        return Some(format!(
                            "{} (n = {}) : cliquer pour changer de milieu",
                            m.nom(),
                            nombre(m.indice() as f64, 2)
                        ));
                    }
                }
                None
            }
            Mode::Reflexion => {
                let g = GeoR::new(self, w, h);
                if (y - g.ym).abs() < 5.0 * g.pg.k {
                    Some("Miroir plan".into())
                } else {
                    None
                }
            }
            Mode::Prisme => None,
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
    fn objet_a_2f_image_a_2f() {
        let (oap, g) = conjuguer(-20.0, 10.0).unwrap();
        assert!(proche(oap, 20.0, 1e-4));
        assert!(proche(g, -1.0, 1e-5));
        assert_eq!(
            nature(-20.0, 10.0),
            "Image réelle, renversée, de même taille"
        );
        // Vérifie 1/OA' − 1/OA = 1/f'.
        for (oa, f) in [(-30.0, 10.0), (-6.0, 10.0), (-15.0, -8.0), (-100.0, 25.0)] {
            let (oap, _) = conjuguer(oa, f).unwrap();
            assert!(proche(1.0 / oap - 1.0 / oa, 1.0 / f, 1e-5), "{oa} {f}");
        }
    }

    #[test]
    fn loupe_divergente_et_foyer() {
        let (oap, g) = conjuguer(-6.0, 10.0).unwrap();
        assert!(oap < 0.0 && g > 1.0);
        assert!(proche(oap, -15.0, 1e-4));
        // Divergente : toujours virtuelle, droite, réduite pour un objet réel.
        for oa in [-1.0, -5.0, -20.0, -200.0] {
            let (oap, g) = conjuguer(oa, -10.0).unwrap();
            assert!(oap < 0.0 && g > 0.0 && g < 1.0);
        }
        assert!(conjuguer(-10.0, 10.0).is_none());
        assert!(nature(-10.0, 10.0).contains("infini"));
    }

    #[test]
    fn snell_descartes() {
        let i2 = refraction(1.0, 1.33, 45.0).unwrap();
        assert!(proche(i2, 32.12, 0.05), "{i2}");
        assert!(proche(
            1.0 * 45f32.to_radians().sin(),
            1.33 * i2.to_radians().sin(),
            1e-5
        ));
        assert!(proche(angle_limite(1.5, 1.0).unwrap(), 41.81, 0.02));
        assert!(angle_limite(1.0, 1.33).is_none());
        assert!(refraction(1.5, 1.0, 50.0).is_none());
        assert!(refraction(1.5, 1.0, 40.0).is_some());
        assert!(proche(refraction(1.0, 1.5, 0.0).unwrap(), 0.0, 1e-6));
    }

    #[test]
    fn prisme_disperse() {
        assert!(indice_flint(400.0) > indice_flint(700.0));
        let dr = deviation_prisme(50.0, 700.0).unwrap();
        let dv = deviation_prisme(50.0, 400.0).unwrap();
        assert!(dv > dr && dr > 30.0 && dv < 70.0, "{dr} {dv}");
        // Déviation théorique : D = i + i' − A avec A = 60°.
        let n = indice_flint(589.0);
        let r1 = (50f32.to_radians().sin() / n).asin();
        let r2 = 60f32.to_radians() - r1;
        let ip = (n * r2.sin()).asin();
        let d = 50.0 + ip.to_degrees() - 60.0;
        assert!(proche(deviation_prisme(50.0, 589.0).unwrap(), d, 0.05));
        // Incidence trop faible : réflexion totale sur la seconde face.
        assert!(deviation_prisme(10.0, 589.0).is_none());
    }

    fn cas() -> Vec<Props> {
        let d = Props::default();
        let mut v: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        v.push(d.clone());
        v.push(Props {
            oa: -10.0,
            ..d.clone()
        });
        v.push(Props {
            oa: -10.0001,
            ..d.clone()
        });
        v.push(Props {
            oa: -0.2,
            ab: -50.0,
            ..d.clone()
        });
        v.push(Props {
            oa: f32::NAN,
            ab: f32::INFINITY,
            focale: 0.0,
            cadre_x: f32::NAN,
            ..d.clone()
        });
        v.push(Props {
            oa: -1000.0,
            focale: 0.5,
            ab: 0.0,
            ..d.clone()
        });
        v.push(Props {
            convergente: false,
            oa: -10.0,
            focale: 10.0,
            ..d.clone()
        });
        v.push(Props {
            cadre_x: 1e9,
            cadre_y: 1e9,
            ..d.clone()
        });
        for m in [Mode::Reflexion, Mode::Refraction] {
            for i in [0.0, 89.0, f32::NAN, -10.0, 200.0] {
                for pos in [0.0, 1.0, f32::NAN] {
                    v.push(Props {
                        mode: m,
                        incidence: i,
                        position: pos,
                        milieu1: Milieu::Diamant,
                        milieu2: Milieu::Air,
                        ..d.clone()
                    });
                }
            }
            v.push(Props {
                mode: m,
                valeurs: false,
                ..d.clone()
            });
        }
        for i in [0.0, 30.0, 85.0, f32::NAN] {
            v.push(Props {
                mode: Mode::Prisme,
                prisme_incidence: i,
                ..d.clone()
            });
        }
        v
    }

    #[test]
    fn svg_valides() {
        for p in cas() {
            for w in [180.0, 320.0, 520.0, 900.0] {
                let h = hauteur(&p, w);
                assert!(h.is_finite() && h > 0.0);
                let b = svg(&p, w, h);
                for m in ["NaN", "inf"] {
                    if let Some(i) = b.find(m) {
                        panic!("{m} : {}", &b[i.saturating_sub(120)..(i + 40).min(b.len())]);
                    }
                }
                verifier_svg(&b, w, h);
            }
            verifier_svg(&svg(&p, 400.0, 100.0), 400.0, 100.0);
            let json = serde_json::to_string(&exemples()[0].props).unwrap();
            assert_eq!(
                serde_json::from_str::<Props>(&json).unwrap(),
                exemples()[0].props
            );
        }
        assert!(exemples().len() >= 4);
        // Les trois rayons sont tracés sauf pour un objet au foyer.
        assert_eq!(
            rayons_particuliers(10.0, -20.0, 3.0, conjuguer(-20.0, 10.0), 30.0).len(),
            3
        );
        assert_eq!(rayons_particuliers(10.0, -10.0, 3.0, None, 30.0).len(), 2);
    }

    #[test]
    fn rayons_concourent_en_b_prime() {
        let (f, oa, ab) = (10.0, -25.0, 3.0);
        let img = conjuguer(oa, f);
        let (oap, g) = img.unwrap();
        for (_, segs) in rayons_particuliers(f, oa, ab, img, 40.0) {
            // Le rayon émergent (deuxième segment plein partant de la lentille) passe par B'.
            let e = segs
                .iter()
                .find(|s| s.a.0 == 0.0 && s.style == Style::Plein)
                .unwrap();
            let u = (e.b.1 - e.a.1) / (e.b.0 - e.a.0);
            assert!(proche(e.a.1 + u * oap, g * ab, 1e-3));
        }
    }

    #[test]
    fn glisser_l_objet_et_le_foyer() {
        let (w, h) = (520.0, hauteur(&Props::default(), 520.0));
        let mut p = Props::default();
        let ps = p.poignees(w, h);
        assert_eq!(ps.len(), 3);
        let a = &ps[0];
        let cadre_avant = p.cadre();
        // Petit déplacement vers la lentille : l'échelle ne bouge pas.
        assert!(p.deplacer(P_OBJET, a.x + 15.0, a.y, w, h));
        assert!(p.oa > -25.0);
        assert_eq!(p.cadre(), cadre_avant);
        // Aimantation en 2F.
        let g = GeoL::new(&p, w, h);
        p.deplacer(P_OBJET, g.px(-20.0) + 2.0, g.ya, w, h);
        assert_eq!(p.oa, -20.0);
        let (oap, gm) = conjuguer(p.oa, p.lentille().0).unwrap();
        assert!(proche(oap, 20.0, 1e-3) && proche(gm, -1.0, 1e-4));
        // Glisser très loin à gauche : le cadre s'agrandit.
        p.deplacer(P_OBJET, -2000.0, g.ya, w, h);
        assert!(p.cadre().0 > cadre_avant.0);
        // Hauteur de l'objet.
        let mut q = Props::default();
        let b = q.poignees(w, h)[1].clone();
        assert!(q.deplacer(P_HAUTEUR, b.x, b.y - 20.0, w, h));
        assert!(q.ab > 3.0);
        q.deplacer(P_HAUTEUR, b.x, GeoL::new(&q, w, h).ya, w, h);
        assert!(q.ab.abs() >= 0.1);
        // Foyer : glisser F' vers O raccourcit la focale.
        let fp = q.poignees(w, h)[2].clone();
        assert!(q.deplacer(P_FOYER, fp.x - 20.0, fp.y, w, h));
        assert!(q.focale < 10.0 && q.focale >= 0.5);
        q.deplacer(P_FOYER, -5000.0, fp.y, w, h);
        assert_eq!(q.focale, 0.5);
        // Clic sur la lentille : elle devient divergente.
        let g = GeoL::new(&q, w, h);
        assert!(q.cliquer(g.ox, g.ya - 20.0, w, h));
        assert!(!q.convergente);
        assert!(q.survol(g.ox, g.ya - 20.0, w, h).is_some());
    }

    #[test]
    fn glisser_la_source_reflexion_totale() {
        let mut p = Props {
            mode: Mode::Refraction,
            milieu1: Milieu::Verre,
            milieu2: Milieu::Air,
            incidence: 30.0,
            ..Props::default()
        };
        let (w, h) = (520.0, hauteur(&p, 520.0));
        let ps = p.poignees(w, h);
        assert_eq!(ps.len(), 2);
        assert!(refraction(1.5, 1.0, p.i_deg()).is_some());
        let g = GeoR::new(&p, w, h);
        // Source très inclinée : passage automatique en réflexion totale.
        assert!(p.deplacer(P_SOURCE, g.pg.x0, g.ym - 30.0, w, h));
        assert!(p.incidence > 60.0);
        assert!(refraction(1.5, 1.0, p.i_deg()).is_none());
        verifier_svg(&svg(&p, w, h), w, h);
        // Point d'incidence.
        assert!(p.deplacer(P_INCIDENCE, g.pg.x0 + 0.3 * (g.pg.x1 - g.pg.x0), g.ym, w, h));
        assert!(proche(p.position, 0.3, 0.01));
        // Clic sur l'étiquette du milieu 2 : air → eau.
        let z = zones_milieux(&GeoR::new(&p, w, h));
        assert!(p.cliquer(z[1].0 + 5.0, z[1].1 + 5.0, w, h));
        assert_eq!(p.milieu2, Milieu::Eau);
        // Prisme.
        let mut q = Props {
            mode: Mode::Prisme,
            ..Props::default()
        };
        let s = q.poignees(w, h)[0].clone();
        assert!(q.deplacer(P_PRISME, s.x, s.y + 30.0, w, h));
        assert!(q.prisme_incidence != 50.0);
        // Réflexion : la source suit l'angle.
        let mut r = Props {
            mode: Mode::Reflexion,
            ..Props::default()
        };
        let g = GeoR::new(&r, w, h);
        r.deplacer(P_SOURCE, g.ix - 50.0, g.ym - 50.0, w, h);
        assert!(proche(r.incidence, 45.0, 0.5));
    }
}
