//! Dosage par titrage : acide fort ou faible par une base forte, base faible ou forte par un
//! acide fort ; suivi pH-métrique, colorimétrique ou conductimétrique.
//!
//! La courbe pH = f(V) est exacte : à chaque volume, l'électroneutralité de la solution est
//! résolue numériquement (dichotomie sur le pH). L'équivalence est repérée par la méthode des
//! tangentes parallèles et par le maximum de la dérivée dpH/dV.
//!
//! Vivant : un curseur sur l'axe des volumes montre le point de la courbe, le pH lu, la couleur
//! de l'indicateur dans le bécher et le niveau de la burette ; un clic sur l'équivalence montre
//! ou masque la méthode des tangentes.

use super::periodique::formule_svg;
use super::*;

// ─────────────────────────────── Réglages ───────────────────────────────

/// L'espèce titrée (le titrant est une base forte pour un acide, un acide fort pour une base).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TypeDosage {
    #[default]
    AcideFort,
    AcideFaible,
    BaseFaible,
    BaseForte,
}

impl TypeDosage {
    pub const TOUS: [TypeDosage; 4] = [
        TypeDosage::AcideFort,
        TypeDosage::AcideFaible,
        TypeDosage::BaseFaible,
        TypeDosage::BaseForte,
    ];
    pub fn libelle(self) -> &'static str {
        match self {
            TypeDosage::AcideFort => "Acide fort / base forte",
            TypeDosage::AcideFaible => "Acide faible / base forte",
            TypeDosage::BaseFaible => "Base faible / acide fort",
            TypeDosage::BaseForte => "Base forte / acide fort",
        }
    }
    pub fn acide(self) -> bool {
        matches!(self, TypeDosage::AcideFort | TypeDosage::AcideFaible)
    }
    pub fn faible(self) -> bool {
        matches!(self, TypeDosage::AcideFaible | TypeDosage::BaseFaible)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Suivi {
    #[default]
    Ph,
    Colorimetrique,
    Conductimetrique,
}

impl Suivi {
    pub fn libelle(self) -> &'static str {
        match self {
            Suivi::Ph => "pH-métrique",
            Suivi::Colorimetrique => "colorimétrique",
            Suivi::Conductimetrique => "conductimétrique",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Indicateur {
    Aucun,
    Helianthine,
    RougeMethyle,
    #[default]
    Bbt,
    Phenolphtaleine,
}

impl Indicateur {
    pub const TOUS: [Indicateur; 5] = [
        Indicateur::Aucun,
        Indicateur::Helianthine,
        Indicateur::RougeMethyle,
        Indicateur::Bbt,
        Indicateur::Phenolphtaleine,
    ];
    pub fn nom(self) -> &'static str {
        match self {
            Indicateur::Aucun => "Aucun",
            Indicateur::Helianthine => "Hélianthine",
            Indicateur::RougeMethyle => "Rouge de méthyle",
            Indicateur::Bbt => "BBT",
            Indicateur::Phenolphtaleine => "Phénolphtaléine",
        }
    }
    /// Zone de virage (pH bas, pH haut).
    pub fn zone(self) -> Option<(f64, f64)> {
        match self {
            Indicateur::Aucun => None,
            Indicateur::Helianthine => Some((3.1, 4.4)),
            Indicateur::RougeMethyle => Some((4.2, 6.2)),
            Indicateur::Bbt => Some((6.0, 7.6)),
            Indicateur::Phenolphtaleine => Some((8.2, 10.0)),
        }
    }
    /// Couleurs (forme acide, teinte sensible, forme basique).
    fn teintes(self) -> [(u8, u8, u8); 3] {
        match self {
            Indicateur::Aucun => [(0xE3, 0xEE, 0xF8); 3],
            Indicateur::Helianthine => [(0xD7, 0x26, 0x3D), (0xF0, 0x6A, 0x2A), (0xF4, 0xB4, 0x00)],
            Indicateur::RougeMethyle => {
                [(0xD6, 0x3A, 0x4A), (0xEB, 0x7D, 0x3C), (0xF2, 0xC2, 0x30)]
            }
            Indicateur::Bbt => [(0xE6, 0xCF, 0x2E), (0x3F, 0xA3, 0x4D), (0x2F, 0x5F, 0xC4)],
            Indicateur::Phenolphtaleine => {
                [(0xF4, 0xF6, 0xF9), (0xEE, 0x9C, 0xC6), (0xD6, 0x1F, 0x84)]
            }
        }
    }
    pub fn noms_teintes(self) -> (&'static str, &'static str) {
        match self {
            Indicateur::Aucun => ("", ""),
            Indicateur::Helianthine | Indicateur::RougeMethyle => ("rouge", "jaune"),
            Indicateur::Bbt => ("jaune", "bleu"),
            Indicateur::Phenolphtaleine => ("incolore", "rose"),
        }
    }
    /// Couleur de la solution au pH donné.
    pub fn couleur(self, ph: f64) -> String {
        let [a, m, b] = self.teintes();
        let Some((lo, hi)) = self.zone() else {
            return hex(a);
        };
        let t = if hi > lo {
            ((ph - lo) / (hi - lo)).clamp(0.0, 1.0)
        } else {
            0.5
        };
        let (c1, c2, u) = if t < 0.5 {
            (a, m, t * 2.0)
        } else {
            (m, b, (t - 0.5) * 2.0)
        };
        let l = |x: u8, y: u8| {
            (x as f64 + (y as f64 - x as f64) * u)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        hex((l(c1.0, c2.0), l(c1.1, c2.1), l(c1.2, c2.2)))
    }
}

fn hex(c: (u8, u8, u8)) -> String {
    format!("#{:02X}{:02X}{:02X}", c.0, c.1, c.2)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub type_dosage: TypeDosage,
    pub suivi: Suivi,
    pub indicateur: Indicateur,
    /// Concentration de l'espèce titrée (mol/L).
    pub c_titre: f32,
    /// Volume titré (mL).
    pub v_titre: f32,
    /// Concentration du titrant (mol/L).
    pub c_titrant: f32,
    pub pka: f32,
    /// Eau distillée ajoutée dans le bécher (mL).
    pub eau: f32,
    /// Volume versé (mL), réglé par le curseur.
    pub v: f32,
    /// Volume maximal du graphique (mL) ; 0 : automatique (2 V_E).
    pub v_max: f32,
    /// Méthode des tangentes (ou des deux droites en conductimétrie).
    pub tangentes: bool,
    pub derivee: bool,
    pub demi: bool,
    pub montage: bool,
    pub espece_titree: String,
    pub espece_titrante: String,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            type_dosage: TypeDosage::AcideFort,
            suivi: Suivi::Ph,
            indicateur: Indicateur::Bbt,
            c_titre: 0.1,
            v_titre: 10.0,
            c_titrant: 0.1,
            pka: 4.76,
            eau: 0.0,
            v: 6.0,
            v_max: 0.0,
            tangentes: true,
            derivee: false,
            demi: true,
            montage: true,
            espece_titree: "HCl".into(),
            espece_titrante: "NaOH".into(),
        }
    }
}

// ─────────────────────────────── Chimie ───────────────────────────────

const KW: f64 = 1e-14;
/// Conductivités molaires ioniques (mS·m²/mol).
const L_H: f64 = 34.98;
const L_HO: f64 = 19.86;
const L_NA: f64 = 5.01;
const L_CL: f64 = 7.63;
const L_A: f64 = 4.09; // ion éthanoate
const L_BH: f64 = 7.34; // ion ammonium

/// Le système titré, en unités SI pratiques.
#[derive(Clone, Copy, Debug)]
pub struct Modele {
    pub type_dosage: TypeDosage,
    pub ka: f64,
    /// Quantité titrée (mol).
    pub n: f64,
    /// Concentration du titrant (mol/L).
    pub c: f64,
    /// Volume initial dans le bécher (L).
    pub v0: f64,
}

/// État de la solution pour un volume versé.
#[derive(Clone, Copy, Debug)]
pub struct Etat {
    pub ph: f64,
    pub h: f64,
    pub ho: f64,
    /// Ion spectateur apporté par le titrant (Na⁺ ou Cl⁻).
    pub spectateur_titrant: f64,
    /// Ion de l'espèce titrée : Cl⁻ / A⁻ (acide), Na⁺ / BH⁺ (base).
    pub ion_titre: f64,
}

fn pos(v: f32) -> f64 {
    if v.is_finite() {
        v.max(0.0) as f64
    } else {
        0.0
    }
}

pub fn modele(p: &Props) -> Modele {
    let pka = if p.pka.is_finite() {
        p.pka.clamp(0.0, 14.0) as f64
    } else {
        4.76
    };
    Modele {
        type_dosage: p.type_dosage,
        ka: 10f64.powf(-pka),
        n: pos(p.c_titre) * pos(p.v_titre) / 1000.0,
        c: pos(p.c_titrant),
        v0: (pos(p.v_titre) + pos(p.eau)) / 1000.0,
    }
}

impl Modele {
    pub fn etat(&self, v_ml: f64) -> Etat {
        let v = if v_ml.is_finite() {
            v_ml.max(0.0) / 1000.0
        } else {
            0.0
        };
        let vt = self.v0 + v;
        let (ct, cb) = if vt > 1e-12 {
            (self.n / vt, self.c * v / vt)
        } else {
            (0.0, 0.0)
        };
        let acide = self.type_dosage.acide();
        let fort = !self.type_dosage.faible();
        let ka = self.ka;
        // Électroneutralité : cations − anions, fonction croissante de h.
        let f = |h: f64| -> f64 {
            if acide {
                let a = if fort { ct } else { ct * ka / (ka + h) };
                h + cb - KW / h - a
            } else {
                let b = if fort { ct } else { ct * h / (h + ka) };
                h + b - KW / h - cb
            }
        };
        let (mut lo, mut hi) = (-16.0f64, 2.0f64);
        for _ in 0..90 {
            let mid = (lo + hi) / 2.0;
            if f(10f64.powf(mid)) > 0.0 {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let l = (lo + hi) / 2.0;
        let h = 10f64.powf(l);
        let ion_titre = match (acide, fort) {
            (true, true) | (false, true) => ct,
            (true, false) => ct * ka / (ka + h),
            (false, false) => ct * h / (h + ka),
        };
        Etat {
            ph: -l,
            h,
            ho: KW / h,
            spectateur_titrant: cb,
            ion_titre,
        }
    }

    pub fn ph(&self, v_ml: f64) -> f64 {
        self.etat(v_ml).ph
    }

    /// Conductivité (mS/cm).
    pub fn sigma(&self, v_ml: f64) -> f64 {
        let e = self.etat(v_ml);
        let (l_spect, l_titre) = match self.type_dosage {
            TypeDosage::AcideFort => (L_NA, L_CL),
            TypeDosage::AcideFaible => (L_NA, L_A),
            TypeDosage::BaseFaible => (L_CL, L_BH),
            TypeDosage::BaseForte => (L_CL, L_NA),
        };
        // σ (S/m) = Σ λ (mS·m²/mol) × c (mol/L) ; ×10 pour des mS/cm.
        10.0 * (L_H * e.h + L_HO * e.ho + l_spect * e.spectateur_titrant + l_titre * e.ion_titre)
    }

    /// Volume à l'équivalence (mL) : C·V = C_titrant·V_E.
    pub fn v_e(&self) -> f64 {
        if self.c > 0.0 {
            self.n * 1000.0 / self.c
        } else {
            0.0
        }
    }

    /// dpH/dV (mL⁻¹).
    pub fn derivee(&self, v: f64, d: f64) -> f64 {
        let d = d.max(1e-9);
        let a = (v - d).max(0.0);
        let b = v + d;
        (self.ph(b) - self.ph(a)) / (b - a)
    }
}

fn arrondi_haut(x: f64) -> f64 {
    if !(x.is_finite() && x > 0.0) {
        return 1.0;
    }
    let p = 10f64.powf(x.log10().floor());
    for k in [1.0, 2.0, 2.5, 5.0, 10.0] {
        if p * k >= x * 0.9999 {
            return p * k;
        }
    }
    p * 10.0
}

fn pas_grad(max: f64, n: f64) -> f64 {
    let brut = max / n;
    if !(brut.is_finite() && brut > 0.0) {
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

/// Volume maximal du graphique (mL).
pub fn v_max(p: &Props) -> f64 {
    if p.v_max.is_finite() && p.v_max > 0.0 {
        return (p.v_max as f64).min(1.0e4);
    }
    let ve = modele(p).v_e();
    if ve > 0.0 {
        arrondi_haut(2.0 * ve).clamp(1.0, 1.0e4)
    } else {
        20.0
    }
}

fn v_courant(p: &Props) -> f64 {
    pos(p.v).min(v_max(p))
}

/// Dichotomie sur un changement de signe de `g` dans [a, b].
fn racine(g: impl Fn(f64) -> f64, mut a: f64, mut b: f64) -> Option<f64> {
    let (mut ga, gb) = (g(a), g(b));
    if !(ga.is_finite() && gb.is_finite()) || ga * gb > 0.0 {
        return None;
    }
    for _ in 0..80 {
        let m = (a + b) / 2.0;
        let gm = g(m);
        if gm * ga <= 0.0 {
            b = m;
        } else {
            a = m;
            ga = gm;
        }
    }
    Some((a + b) / 2.0)
}

/// Méthode des tangentes parallèles.
#[derive(Clone, Copy, Debug)]
pub struct Tangentes {
    pub v1: f64,
    pub v2: f64,
    /// Pente commune (unités pH/mL).
    pub pente: f64,
    pub b1: f64,
    pub b2: f64,
    /// Point d'équivalence trouvé par la droite médiane.
    pub ve: f64,
    pub phe: f64,
}

pub fn tangentes(p: &Props) -> Option<Tangentes> {
    let md = modele(p);
    let ve = md.v_e();
    let vm = v_max(p);
    if !(ve > 0.0 && ve < vm * 0.95) {
        return None;
    }
    let d = vm * 1e-4;
    for f1 in [0.7, 0.8, 0.6, 0.88] {
        let v1 = ve * f1;
        let s = md.derivee(v1, d);
        let Some(v2) = racine(|v| md.derivee(v, d) - s, ve + vm * 2e-3, vm) else {
            continue;
        };
        let b1 = md.ph(v1) - s * v1;
        let b2 = md.ph(v2) - s * v2;
        let bm = (b1 + b2) / 2.0;
        let Some(vt) = racine(|v| md.ph(v) - s * v - bm, v1, v2) else {
            continue;
        };
        return Some(Tangentes {
            v1,
            v2,
            pente: s,
            b1,
            b2,
            ve: vt,
            phe: md.ph(vt),
        });
    }
    None
}

/// Les deux droites du suivi conductimétrique : (pente, ordonnée) avant et après l'équivalence.
fn droites_conductimetrie(p: &Props) -> Option<((f64, f64), (f64, f64))> {
    let md = modele(p);
    let ve = md.v_e();
    let vm = v_max(p);
    if !(ve > 0.0 && ve < vm * 0.9) {
        return None;
    }
    let droite = |a: f64, b: f64| {
        let (sa, sb) = (md.sigma(a), md.sigma(b));
        let k = (sb - sa) / (b - a);
        (k, sa - k * a)
    };
    Some((droite(ve * 0.1, ve * 0.8), droite(ve + (vm - ve) * 0.3, vm)))
}

// ─────────────────────────────── Géométrie ───────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// Repère du graphique.
#[derive(Clone, Copy, Debug)]
struct Repere {
    x0: f32,
    x1: f32,
    /// Bas (valeur 0).
    y0: f32,
    /// Haut (valeur max).
    y1: f32,
    vmax: f64,
    ymax: f64,
}

impl Repere {
    fn px(&self, v: f64) -> f32 {
        let t = if self.vmax > 0.0 {
            (v / self.vmax).clamp(-2.0, 3.0)
        } else {
            0.0
        };
        fini(self.x0 + (self.x1 - self.x0) * t as f32)
    }
    fn py(&self, y: f64) -> f32 {
        let t = if self.ymax > 0.0 {
            (y / self.ymax).clamp(-2.0, 3.0)
        } else {
            0.0
        };
        fini(self.y0 - (self.y0 - self.y1) * t as f32)
    }
    fn v(&self, x: f32) -> f64 {
        if self.x1 > self.x0 {
            (((x - self.x0) / (self.x1 - self.x0)).clamp(0.0, 1.0) as f64) * self.vmax
        } else {
            0.0
        }
    }
}

struct Geo {
    m: f32,
    fs: f32,
    titre_y: f32,
    graphe: R,
    rep: Repere,
    montage: Option<R>,
    infos_y: f32,
    infos: Vec<(String, &'static str, bool)>,
    h: f32,
}

fn marge(w: f32) -> f32 {
    (w * 0.03).clamp(6.0, 18.0)
}

fn taille(w: f32) -> f32 {
    (w / 52.0).clamp(7.5, 13.0)
}

fn sub(t: &str, taille: f32) -> String {
    format!(
        r#"<tspan baseline-shift="sub" font-size="{:.2}">{}</tspan>"#,
        taille * 0.7,
        esc(t)
    )
}

fn ymax(p: &Props) -> f64 {
    if p.suivi == Suivi::Conductimetrique {
        let md = modele(p);
        let vm = v_max(p);
        let m = (0..=40)
            .map(|i| md.sigma(vm * i as f64 / 40.0))
            .fold(0.0, f64::max);
        arrondi_haut(m * 1.08)
    } else {
        14.0
    }
}

/// Lignes de résultats sous le graphique.
fn infos(p: &Props, fs: f32) -> Vec<(String, &'static str, bool)> {
    let md = modele(p);
    let ve = md.v_e();
    let mut v: Vec<(String, &'static str, bool)> = Vec::new();
    let s = |t: &str| sub(t, fs);
    let (t, a) = if p.type_dosage.acide() {
        ("A", "B")
    } else {
        ("B", "A")
    };
    let ve_txt = format!("V{} = {} mL", s("E"), esc(&nombre(ve, 2)));
    if p.suivi == Suivi::Conductimetrique {
        v.push((
            format!("Équivalence (changement de pente) : {ve_txt}"),
            ORANGE,
            true,
        ));
    } else {
        v.push((
            format!(
                "Équivalence : {ve_txt} · pH{} = {}",
                s("E"),
                esc(&nombre(md.ph(ve), 2))
            ),
            ORANGE,
            true,
        ));
    }
    v.push((
        format!(
            "À l'équivalence : C{} × V{} = C{} × V{}",
            s(t),
            s(t),
            s(a),
            s("E")
        ),
        ENCRE,
        false,
    ));
    v.push((
        format!(
            "C{} = C{} × V{} / V{} = {} × {} / {} = {} mol/L",
            s(t),
            s(a),
            s("E"),
            s(t),
            esc(&nombre(pos(p.c_titrant), 4)),
            esc(&nombre(ve, 2)),
            esc(&nombre(pos(p.v_titre), 2)),
            esc(&nombre(pos(p.c_titre), 4))
        ),
        ENCRE2,
        false,
    ));
    if p.type_dosage.faible() && p.demi && p.suivi != Suivi::Conductimetrique {
        v.push((
            format!(
                "Demi-équivalence : V = V{} / 2 = {} mL ⇒ pH = pK{} = {}",
                s("E"),
                esc(&nombre(ve / 2.0, 2)),
                s("A"),
                esc(&nombre(md.ph(ve / 2.0), 2))
            ),
            VIOLET,
            false,
        ));
    }
    if let (Some((lo, hi)), true) = (p.indicateur.zone(), p.suivi != Suivi::Conductimetrique) {
        let d = ve * 0.02;
        let (a1, a2) = (md.ph((ve - d).max(0.0)), md.ph(ve + d));
        let (bas, haut) = (a1.min(a2), a1.max(a2));
        let adapte = ve > 0.0 && lo >= bas && hi <= haut;
        v.push((
            format!(
                "{} : zone de virage {} – {}, {}",
                esc(p.indicateur.nom()),
                esc(&nombre(lo, 1)),
                esc(&nombre(hi, 1)),
                if adapte {
                    "adapté (dans le saut de pH)"
                } else {
                    "peu adapté à ce dosage"
                }
            ),
            if adapte { VERT } else { ROUGE },
            false,
        ));
    }
    v
}

fn geo(p: &Props, w: f32) -> Geo {
    let m = marge(w);
    let fs = taille(w);
    let lw = w - 2.0 * m;
    let titre_y = m + fs * 1.3;
    let y = titre_y + fs * 1.4;
    let cote = p.montage && w >= 440.0;
    let gw = if cote { lw * 0.7 } else { lw };
    let gh = (gw * 0.68).clamp(140.0, 420.0);
    let graphe = R {
        x: m,
        y,
        w: gw,
        h: gh,
    };
    let mut bas = y + gh;
    let montage = if !p.montage {
        None
    } else if cote {
        Some(R {
            x: m + gw + m,
            y,
            w: lw - gw - m,
            h: gh,
        })
    } else {
        let mw = lw.min(260.0);
        let r = R {
            x: m + (lw - mw) / 2.0,
            y: bas + fs,
            w: mw,
            h: (mw * 0.8).clamp(120.0, 210.0),
        };
        bas = r.y + r.h;
        Some(r)
    };
    let droite_libre = if p.derivee && p.suivi == Suivi::Ph {
        fs * 3.2
    } else {
        fs * 1.2
    };
    let rep = Repere {
        x0: graphe.x + fs * 3.2,
        x1: graphe.x + graphe.w - droite_libre,
        y0: graphe.y + graphe.h - fs * 2.8,
        y1: graphe.y + fs * 1.4,
        vmax: v_max(p),
        ymax: ymax(p),
    };
    let infos_y = bas + fs * 2.0;
    let inf = infos(p, fs);
    let h = infos_y + (inf.len() as f32 - 1.0) * fs * 1.7 + fs + m;
    Geo {
        m,
        fs,
        titre_y,
        graphe,
        rep,
        montage,
        infos_y,
        infos: inf,
        h,
    }
}

// ─────────────────────────────── Dessin ───────────────────────────────

pub fn hauteur(p: &Props, w: f32) -> f32 {
    geo(p, sain(w, 400.0)).h
}

fn chemin(points: &[(f32, f32)]) -> String {
    let mut d = String::new();
    for (i, (x, y)) in points.iter().enumerate() {
        d.push_str(&format!(
            "{}{:.2},{:.2} ",
            if i == 0 { "M" } else { "L" },
            fini(*x),
            fini(*y)
        ));
    }
    d
}

/// Volumes d'échantillonnage de la courbe, resserrés autour de l'équivalence.
fn volumes(vm: f64, ve: f64) -> Vec<f64> {
    let mut v: Vec<f64> = (0..=320).map(|i| vm * i as f64 / 320.0).collect();
    if ve > 0.0 && ve < vm {
        let l = vm * 0.06;
        v.extend(
            (0..=200)
                .map(|i| ve - l + 2.0 * l * i as f64 / 200.0)
                .filter(|x| *x > 0.0 && *x < vm),
        );
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    v
}

fn ligne(x1: f32, y1: f32, x2: f32, y2: f32, couleur: &str, ep: f32, extra: &str) -> String {
    format!(
        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{couleur}" stroke-width="{ep:.2}"{extra}/>"#,
        fini(x1),
        fini(y1),
        fini(x2),
        fini(y2)
    )
}

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let mut o = carte(w, h);
    let g = geo(p, w);
    let fs = g.fs;
    let m = g.m;
    let md = modele(p);
    let ve = md.v_e();
    let r = g.rep;
    let conducti = p.suivi == Suivi::Conductimetrique;
    let valeur = |v: f64| if conducti { md.sigma(v) } else { md.ph(v) };
    // Titre.
    o.push_str(&format!(
        r#"<text x="{m:.2}" y="{:.2}" font-family="{TITRES}" font-size="{:.2}" fill="{ENCRE}" font-weight="bold">Dosage de {} par {}</text>"#,
        g.titre_y,
        fs * 1.25,
        formule_svg(&p.espece_titree, fs * 1.25),
        formule_svg(&p.espece_titrante, fs * 1.25)
    ));
    let sous = format!("{} · suivi {}", p.type_dosage.libelle(), p.suivi.libelle());
    o.push_str(&texte(
        m,
        g.titre_y + fs * 1.3,
        fs * 0.8,
        ENCRE2,
        "start",
        false,
        &sous,
    ));
    // Cadre et zone de tracé.
    let gr = g.graphe;
    o.push_str(&format!(
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="10" fill="#FCFBF9" stroke="{TRAIT}"/>"##,
        gr.x,
        gr.y + fs * 0.6,
        gr.w,
        gr.h - fs * 0.6
    ));
    o.push_str(&format!(
        r#"<defs><clipPath id="titrage-zone"><rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}"/></clipPath>"#,
        r.x0,
        r.y1,
        (r.x1 - r.x0).max(1.0),
        (r.y0 - r.y1).max(1.0)
    ));
    if let Some(_) = p.indicateur.zone() {
        let [a, mi, b] = p.indicateur.teintes();
        o.push_str(&format!(
            r#"<linearGradient id="titrage-virage" x1="0" y1="1" x2="0" y2="0"><stop offset="0" stop-color="{}"/><stop offset="0.5" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient>"#,
            hex(a),
            hex(mi),
            hex(b)
        ));
    }
    o.push_str("</defs>");
    // Zone de virage de l'indicateur.
    if let (Some((lo, hi)), false) = (p.indicateur.zone(), conducti) {
        let (ya, yb) = (r.py(hi), r.py(lo));
        o.push_str(&format!(
            r#"<rect x="{:.2}" y="{ya:.2}" width="{:.2}" height="{:.2}" fill="url(#titrage-virage)" opacity="0.28"/>"#,
            r.x0,
            r.x1 - r.x0,
            (yb - ya).max(0.5)
        ));
        if r.x1 - r.x0 > 160.0 {
            o.push_str(&texte(
                r.x1 - fs * 0.4,
                ya - fs * 0.3,
                fs * 0.7,
                ENCRE2,
                "end",
                false,
                &format!("virage {}", p.indicateur.nom()),
            ));
        }
    }
    // Graduations.
    let pas_v = pas_grad(r.vmax, if r.x1 - r.x0 > 300.0 { 10.0 } else { 5.0 });
    let mut v = 0.0;
    while v <= r.vmax * 1.0001 {
        let x = r.px(v);
        o.push_str(&ligne(x, r.y1, x, r.y0, TRAIT, 0.7, ""));
        o.push_str(&texte(
            x,
            r.y0 + fs * 1.2,
            fs * 0.72,
            ENCRE2,
            "middle",
            false,
            &nombre(v, 2),
        ));
        v += pas_v;
    }
    let pas_y = if conducti {
        pas_grad(r.ymax, 5.0)
    } else if r.y0 - r.y1 > 160.0 {
        1.0
    } else {
        2.0
    };
    let mut y = 0.0;
    while y <= r.ymax * 1.0001 {
        let yy = r.py(y);
        o.push_str(&ligne(r.x0, yy, r.x1, yy, TRAIT, 0.7, ""));
        o.push_str(&texte(
            r.x0 - fs * 0.35,
            yy + fs * 0.28,
            fs * 0.72,
            ENCRE2,
            "end",
            false,
            &nombre(y, 3),
        ));
        y += pas_y;
    }
    o.push_str(&format!(
        r#"<path d="M{:.2},{:.2} L{:.2},{:.2} L{:.2},{:.2}" fill="none" stroke="{ENCRE}" stroke-width="1.3"/>"#,
        r.x0, r.y1, r.x0, r.y0, r.x1, r.y0
    ));
    o.push_str(&texte(
        r.x0,
        r.y1 - fs * 0.45,
        fs * 0.8,
        ENCRE2,
        "middle",
        true,
        if conducti { "σ (mS/cm)" } else { "pH" },
    ));
    o.push_str(&texte(
        r.x1,
        r.y0 + fs * 2.35,
        fs * 0.8,
        ENCRE2,
        "end",
        true,
        "V versé (mL)",
    ));
    // Dérivée.
    let vols = volumes(r.vmax, ve);
    let d = r.vmax * 1e-4;
    if p.derivee && !conducti {
        let der: Vec<f64> = vols.iter().map(|&v| md.derivee(v, d).abs()).collect();
        let dmax = arrondi_haut(der.iter().cloned().fold(0.0, f64::max).max(1e-9));
        let pts: Vec<(f32, f32)> = vols
            .iter()
            .zip(&der)
            .map(|(&v, &dv)| (r.px(v), r.y0 - (r.y0 - r.y1) * (dv / dmax).min(1.05) as f32))
            .collect();
        o.push_str(&format!(
            r##"<path d="{}" fill="none" stroke="#F2A365" stroke-width="1.4" clip-path="url(#titrage-zone)"/>"##,
            chemin(&pts)
        ));
        o.push_str(&texte(
            r.x1 + fs * 0.3,
            r.y1 + fs * 0.3,
            fs * 0.65,
            "#D9772F",
            "start",
            false,
            &nombre(dmax, 2),
        ));
        o.push_str(&texte(
            r.x1 + fs * 0.3,
            r.y0,
            fs * 0.65,
            "#D9772F",
            "start",
            false,
            "0",
        ));
        o.push_str(&texte(
            r.x1,
            r.y1 - fs * 0.45,
            fs * 0.72,
            "#D9772F",
            "end",
            true,
            if p.type_dosage.acide() {
                "dpH/dV"
            } else {
                "|dpH/dV|"
            },
        ));
    }
    // Méthode des tangentes / deux droites.
    let mut ve_aff = ve;
    if p.tangentes {
        if conducti {
            if let Some(((k1, b1), (k2, b2))) = droites_conductimetrie(p) {
                for (k, b) in [(k1, b1), (k2, b2)] {
                    o.push_str(&ligne(
                        r.px(0.0),
                        r.py(b),
                        r.px(r.vmax),
                        r.py(b + k * r.vmax),
                        VIOLET,
                        1.2,
                        r#" stroke-dasharray="6 4" clip-path="url(#titrage-zone)""#,
                    ));
                }
            }
        } else if let Some(t) = tangentes(p) {
            ve_aff = t.ve;
            let ext = r.vmax * 0.22;
            let seg = |v: f64, b: f64| {
                ligne(
                    r.px(v - ext),
                    r.py(b + t.pente * (v - ext)),
                    r.px(v + ext),
                    r.py(b + t.pente * (v + ext)),
                    VIOLET,
                    1.3,
                    r#" clip-path="url(#titrage-zone)""#,
                )
            };
            o.push_str(&seg(t.v1, t.b1));
            o.push_str(&seg(t.v2, t.b2));
            let bm = (t.b1 + t.b2) / 2.0;
            o.push_str(&seg(t.ve, bm).replace("/>", r#" stroke-dasharray="5 3"/>"#));
            for (v, b) in [(t.v1, t.b1), (t.v2, t.b2)] {
                o.push_str(&format!(
                    r#"<circle cx="{:.2}" cy="{:.2}" r="2.6" fill="{VIOLET}"/>"#,
                    r.px(v),
                    r.py(b + t.pente * v)
                ));
            }
        }
    }
    // Bande des couleurs de la solution (suivi colorimétrique).
    if p.suivi == Suivi::Colorimetrique && p.indicateur != Indicateur::Aucun {
        let n = 120;
        let hb = fs * 0.7;
        for i in 0..n {
            let (va, vb) = (
                r.vmax * i as f64 / n as f64,
                r.vmax * (i + 1) as f64 / n as f64,
            );
            let (xa, xb) = (r.px(va), r.px(vb));
            o.push_str(&format!(
                r#"<rect x="{xa:.2}" y="{:.2}" width="{:.2}" height="{hb:.2}" fill="{}"/>"#,
                r.y0 - hb,
                (xb - xa + 0.4).max(0.1),
                p.indicateur.couleur(md.ph((va + vb) / 2.0))
            ));
        }
        o.push_str(&ligne(r.x0, r.y0 - hb, r.x1, r.y0 - hb, TRAIT, 0.6, ""));
    }
    // Courbe.
    let pts: Vec<(f32, f32)> = vols.iter().map(|&v| (r.px(v), r.py(valeur(v)))).collect();
    o.push_str(&format!(
        r#"<path d="{}" fill="none" stroke="{CIEL}" stroke-width="2.4" stroke-linejoin="round" clip-path="url(#titrage-zone)"/>"#,
        chemin(&pts)
    ));
    // Équivalence.
    if ve > 0.0 && ve <= r.vmax {
        let (xe, ye) = (r.px(ve_aff), r.py(valeur(ve_aff)));
        o.push_str(&ligne(
            xe,
            ye,
            xe,
            r.y0,
            ORANGE,
            1.2,
            r#" stroke-dasharray="4 3""#,
        ));
        if !conducti {
            o.push_str(&ligne(
                r.x0,
                ye,
                xe,
                ye,
                ORANGE,
                1.2,
                r#" stroke-dasharray="4 3""#,
            ));
        }
        o.push_str(&format!(r##"<circle cx="{xe:.2}" cy="{ye:.2}" r="{:.2}" fill="#FFFFFF" stroke="{ORANGE}" stroke-width="2.2"/>"##, fs * 0.45));
        o.push_str(&format!(
            r#"<text x="{:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{ORANGE}" font-weight="bold">E</text>"#,
            xe + fs * 0.6,
            ye + if p.type_dosage.acide() { fs * 1.1 } else { -fs * 0.5 },
            fs * 0.9
        ));
        o.push_str(&format!(
            r#"<text x="{xe:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{ORANGE}" text-anchor="middle" font-weight="bold">V{}</text>"#,
            r.y0 - fs * 0.4,
            fs * 0.75,
            sub("E", fs * 0.75)
        ));
    }
    // Demi-équivalence.
    if p.type_dosage.faible() && p.demi && !conducti && ve > 0.0 && ve <= r.vmax {
        let v2 = ve / 2.0;
        let (x, y) = (r.px(v2), r.py(md.ph(v2)));
        o.push_str(&ligne(
            x,
            y,
            x,
            r.y0,
            VIOLET,
            1.0,
            r#" stroke-dasharray="3 3""#,
        ));
        o.push_str(&ligne(
            r.x0,
            y,
            x,
            y,
            VIOLET,
            1.0,
            r#" stroke-dasharray="3 3""#,
        ));
        o.push_str(&format!(
            r#"<circle cx="{x:.2}" cy="{y:.2}" r="{:.2}" fill="{VIOLET}"/>"#,
            fs * 0.3
        ));
        o.push_str(&format!(
            r#"<text x="{:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{VIOLET}" font-weight="bold">pK{} = {}</text>"#,
            r.x0 + fs * 0.4,
            y - fs * 0.4,
            fs * 0.75,
            sub("A", fs * 0.75),
            esc(&nombre(md.ph(v2), 2))
        ));
    }
    // Point courant.
    let vc = v_courant(p);
    let (xc, yc) = (r.px(vc), r.py(valeur(vc)));
    o.push_str(&ligne(
        xc,
        r.y1,
        xc,
        r.y0,
        ENCRE2,
        1.0,
        r#" stroke-opacity="0.45""#,
    ));
    let couleur_point = if p.indicateur != Indicateur::Aucun && !conducti {
        p.indicateur.couleur(md.ph(vc))
    } else {
        CIEL.to_string()
    };
    o.push_str(&format!(
        r#"<circle cx="{xc:.2}" cy="{yc:.2}" r="{:.2}" fill="{couleur_point}" stroke="{ENCRE}" stroke-width="1.5"/>"#,
        fs * 0.5
    ));
    let lecture = if conducti {
        format!("σ = {} mS/cm", nombre(md.sigma(vc), 3))
    } else {
        format!("pH = {}", nombre(md.ph(vc), 2))
    };
    let lec = format!("V = {} mL · {lecture}", nombre(vc, 2));
    let lw = lec.chars().count() as f32 * fs * 0.8 * 0.58 + fs;
    let bx = if xc + lw + fs < r.x1 {
        xc + fs * 0.6
    } else {
        (xc - lw - fs * 0.6).max(r.x0)
    };
    let by = if yc - fs * 2.2 > r.y1 {
        yc - fs * 2.2
    } else {
        yc + fs * 0.8
    };
    o.push_str(&format!(
        r##"<rect x="{bx:.2}" y="{by:.2}" width="{lw:.2}" height="{:.2}" rx="{:.2}" fill="#FFFFFF" stroke="{TRAIT}"/>"##,
        fs * 1.5,
        fs * 0.5
    ));
    o.push_str(&texte(
        bx + fs * 0.5,
        by + fs * 1.05,
        fs * 0.8,
        ENCRE,
        "start",
        true,
        &lec,
    ));
    // Poignée (curseur sur l'axe).
    o.push_str(&format!(
        r##"<path d="M{xc:.2},{:.2} l{:.2},{:.2} h{:.2} z" fill="{ENCRE}"/>"##,
        r.y0 + 1.0,
        -fs * 0.45,
        fs * 0.7,
        fs * 0.9
    ));
    if let Some(mr) = g.montage {
        dessiner_montage(&mut o, p, &mr, fs, vc);
    }
    for (i, (s, col, gras)) in g.infos.iter().enumerate() {
        o.push_str(&format!(
            r#"<text x="{m:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{col}"{}>{s}</text>"#,
            g.infos_y + i as f32 * fs * 1.7,
            if *gras { fs * 1.02 } else { fs * 0.92 },
            if *gras { r#" font-weight="bold""# } else { "" }
        ));
    }
    o
}

fn dessiner_montage(o: &mut String, p: &Props, r: &R, fs: f32, vc: f64) {
    let md = modele(p);
    let vm = v_max(p);
    let cap = if vm <= 25.0 {
        25.0
    } else if vm <= 50.0 {
        50.0
    } else {
        arrondi_haut(vm)
    };
    let (x, y, w, h) = (r.x, r.y, r.w, r.h);
    let tige = x + w * 0.08;
    // Statif.
    o.push_str(&format!(
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="2" fill="#CFC9C1"/>"##,
        tige - 1.5,
        y + h * 0.02,
        3.0,
        h * 0.94
    ));
    o.push_str(&format!(
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="2" fill="#B9B2A9"/>"##,
        x,
        y + h * 0.96,
        w * 0.3,
        h * 0.04
    ));
    // Burette.
    let bx = x + w * 0.4;
    let bw = (w * 0.09).clamp(6.0, 15.0);
    let top = y + h * 0.03;
    let lb = h * 0.46;
    let g0 = top + lb * 0.05;
    let g1 = top + lb * 0.95;
    let niveau = g0 + (g1 - g0) * (vc / cap).clamp(0.0, 1.0) as f32;
    o.push_str(&format!(
        r##"<line x1="{tige:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#8E877E" stroke-width="2.5"/>"##,
        top + lb * 0.3,
        bx - bw / 2.0,
        top + lb * 0.3
    ));
    o.push_str(&format!(
        r##"<rect x="{:.2}" y="{niveau:.2}" width="{bw:.2}" height="{:.2}" fill="#CFE3F7"/>"##,
        bx - bw / 2.0,
        (top + lb - niveau).max(0.0)
    ));
    o.push_str(&format!(
        r##"<rect x="{:.2}" y="{top:.2}" width="{bw:.2}" height="{lb:.2}" rx="2" fill="none" stroke="{ENCRE2}" stroke-width="1.2"/>"##,
        bx - bw / 2.0
    ));
    o.push_str(&ligne(
        bx - bw / 2.0,
        niveau,
        bx + bw / 2.0,
        niveau,
        CIEL,
        1.6,
        "",
    ));
    let n = 5;
    for i in 0..=n {
        let yy = g0 + (g1 - g0) * i as f32 / n as f32;
        o.push_str(&ligne(
            bx - bw / 2.0,
            yy,
            bx - bw / 2.0 + bw * 0.45,
            yy,
            ENCRE2,
            0.8,
            "",
        ));
        if w > 90.0 {
            o.push_str(&texte(
                bx - bw / 2.0 - 2.0,
                yy + fs * 0.22,
                fs * 0.58,
                ENCRE2,
                "end",
                false,
                &nombre(cap * i as f64 / n as f64, 1),
            ));
        }
    }
    // Robinet et pointe.
    let yb = top + lb;
    o.push_str(&format!(
        r##"<path d="M{:.2},{yb:.2} L{:.2},{yb:.2} L{:.2},{:.2} L{:.2},{:.2} Z" fill="#E7F0F9" stroke="{ENCRE2}" stroke-width="1"/>"##,
        bx - bw / 2.0,
        bx + bw / 2.0,
        bx + 1.5,
        yb + h * 0.09,
        bx - 1.5,
        yb + h * 0.09
    ));
    o.push_str(&format!(
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="1.5" fill="{ENCRE2}"/>"#,
        bx - bw * 0.9,
        yb + h * 0.025,
        bw * 1.8,
        h * 0.025
    ));
    if vc > 0.0 && vc < vm {
        o.push_str(&format!(
            r##"<circle cx="{bx:.2}" cy="{:.2}" r="{:.2}" fill="#9CC5EA"/>"##,
            yb + h * 0.115,
            (bw * 0.18).max(1.5)
        ));
    }
    o.push_str(&format!(
        r#"<text x="{:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{ENCRE2}">{}</text>"#,
        bx + bw / 2.0 + 3.0,
        top + fs * 0.8,
        fs * 0.7,
        formule_svg(&p.espece_titrante, fs * 0.7)
    ));
    // Bécher.
    let wb = w * 0.6;
    let bxl = bx - wb / 2.0;
    let yt = y + h * 0.62;
    let ybot = y + h * 0.9;
    let v_tot = pos(p.v_titre) + pos(p.eau);
    let frac = if v_tot + vm > 0.0 {
        ((v_tot + vc) / (v_tot + vm)) as f32
    } else {
        0.0
    };
    let yl = ybot - (ybot - yt) * (0.35 + 0.5 * frac.clamp(0.0, 1.0));
    let couleur = if p.indicateur != Indicateur::Aucun {
        p.indicateur.couleur(md.ph(vc))
    } else {
        "#E3EEF8".to_string()
    };
    o.push_str(&format!(
        r#"<path d="M{:.2},{yl:.2} L{:.2},{yl:.2} L{:.2},{:.2} Q{:.2},{ybot:.2} {:.2},{ybot:.2} L{:.2},{ybot:.2} Q{:.2},{ybot:.2} {:.2},{:.2} Z" fill="{couleur}" opacity="0.9"/>"#,
        bxl + 1.0,
        bxl + wb - 1.0,
        bxl + wb - 1.0,
        ybot - 4.0,
        bxl + wb - 1.0,
        bxl + wb - 5.0,
        bxl + 5.0,
        bxl + 1.0,
        bxl + 1.0,
        ybot - 4.0
    ));
    o.push_str(&format!(
        r#"<path d="M{:.2},{:.2} L{:.2},{:.2} L{:.2},{:.2} Q{:.2},{ybot:.2} {:.2},{ybot:.2} L{:.2},{ybot:.2} Q{:.2},{ybot:.2} {:.2},{:.2} L{:.2},{:.2} L{:.2},{:.2}" fill="none" stroke="{ENCRE2}" stroke-width="1.4" stroke-linejoin="round"/>"#,
        bxl - 3.0,
        yt - 2.0,
        bxl,
        yt,
        bxl,
        ybot - 4.0,
        bxl,
        bxl + 5.0,
        bxl + wb - 5.0,
        bxl + wb,
        bxl + wb,
        ybot - 4.0,
        bxl + wb,
        yt,
        bxl + wb + 3.0,
        yt - 2.0
    ));
    // Barreau aimanté et agitateur.
    o.push_str(&format!(
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="2" fill="#FFFFFF" stroke="{ENCRE2}" stroke-width="0.8"/>"##,
        bx - wb * 0.12,
        ybot - 5.5,
        wb * 0.24,
        3.5
    ));
    o.push_str(&format!(
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="4" fill="#E9E4DD" stroke="#CFC9C1"/>"##,
        bxl - wb * 0.1,
        ybot + 1.0,
        wb * 1.2,
        (y + h - ybot - 1.0).max(4.0)
    ));
    // Sonde et afficheur.
    if p.suivi != Suivi::Colorimetrique {
        let sx = bxl + wb * 0.78;
        o.push_str(&ligne(
            sx,
            y + h * 0.5,
            sx,
            ybot - (ybot - yt) * 0.25,
            ENCRE,
            2.4,
            r#" stroke-linecap="round""#,
        ));
        o.push_str(&format!(
            r#"<circle cx="{sx:.2}" cy="{:.2}" r="{:.2}" fill="{ENCRE2}"/>"#,
            ybot - (ybot - yt) * 0.25,
            2.6
        ));
        let aw = (w * 0.44).max(fs * 4.0);
        let ax = (x + w - aw).max(bx + bw);
        let ay = y + h * 0.3;
        let ah = fs * 2.8;
        o.push_str(&format!(
            r#"<path d="M{sx:.2},{:.2} C{sx:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="none" stroke="{ENCRE2}" stroke-width="1"/>"#,
            y + h * 0.5,
            ay + ah + 6.0,
            ax + aw / 2.0,
            ay + ah + 10.0,
            ax + aw / 2.0,
            ay + ah
        ));
        o.push_str(&format!(r#"<rect x="{ax:.2}" y="{ay:.2}" width="{aw:.2}" height="{ah:.2}" rx="5" fill="{ENCRE}"/>"#));
        let (lib, val) = if p.suivi == Suivi::Ph {
            ("pH-mètre", nombre(md.ph(vc), 2))
        } else {
            ("mS/cm", nombre(md.sigma(vc), 3))
        };
        o.push_str(&texte(
            ax + aw / 2.0,
            ay + fs * 0.85,
            fs * 0.55,
            "#BDB6AD",
            "middle",
            false,
            lib,
        ));
        o.push_str(&texte(
            ax + aw / 2.0,
            ay + ah - fs * 0.5,
            fs * 1.05,
            "#7CF29A",
            "middle",
            true,
            &val,
        ));
    } else if p.indicateur != Indicateur::Aucun {
        let (a, b) = p.indicateur.noms_teintes();
        let ph = md.ph(vc);
        let (lo, hi) = p.indicateur.zone().unwrap_or((0.0, 14.0));
        let t = if ph < lo {
            a.to_string()
        } else if ph > hi {
            b.to_string()
        } else {
            "teinte sensible".into()
        };
        o.push_str(&texte(
            bx + bw / 2.0 + 6.0,
            y + h * 0.5,
            fs * 0.72,
            ENCRE2,
            "start",
            false,
            "Couleur :",
        ));
        o.push_str(&texte(
            bx + bw / 2.0 + 6.0,
            y + h * 0.5 + fs * 1.1,
            fs * 0.8,
            ENCRE,
            "start",
            true,
            &t,
        ));
    }
}

// ─────────────────────────────── Manipulation directe ───────────────────────────────

fn point_e(p: &Props, g: &Geo) -> Option<(f32, f32)> {
    let md = modele(p);
    let ve = md.v_e();
    if !(ve > 0.0 && ve <= g.rep.vmax) {
        return None;
    }
    if p.tangentes && p.suivi != Suivi::Conductimetrique {
        if let Some(t) = tangentes(p) {
            return Some((g.rep.px(t.ve), g.rep.py(t.phe)));
        }
    }
    let y = if p.suivi == Suivi::Conductimetrique {
        md.sigma(ve)
    } else {
        md.ph(ve)
    };
    Some((g.rep.px(ve), g.rep.py(y)))
}

fn pres(a: (f32, f32), x: f32, y: f32, r: f32) -> bool {
    (a.0 - x).hypot(a.1 - y) <= r
}

impl super::Vivant for Props {
    fn poignees(&self, w: f32, _h: f32) -> Vec<Poignee> {
        let g = geo(self, sain(w, 400.0));
        vec![Poignee::new(
            0,
            g.rep.px(v_courant(self)),
            g.rep.y0,
            FormePoignee::Horizontal,
            "Volume versé V",
        )]
    }

    fn deplacer(&mut self, id: usize, x: f32, _y: f32, w: f32, _h: f32) -> bool {
        if id != 0 {
            return false;
        }
        let g = geo(self, sain(w, 400.0));
        let v = g.rep.v(fini(x)) as f32;
        // Accroche à l'équivalence, pour lire facilement pH_E.
        let ve = modele(self).v_e() as f32;
        let v = if (v - ve).abs() < g.rep.vmax as f32 * 0.01 {
            ve
        } else {
            v
        };
        if (v - self.v).abs() < 1e-6 {
            return false;
        }
        self.v = v;
        true
    }

    fn cliquer(&mut self, x: f32, y: f32, w: f32, _h: f32) -> bool {
        let g = geo(self, sain(w, 400.0));
        if let Some(e) = point_e(self, &g) {
            if pres(e, x, y, (g.fs * 1.8).max(14.0)) {
                self.tangentes = !self.tangentes;
                return true;
            }
        }
        false
    }

    fn survol(&self, x: f32, y: f32, w: f32, _h: f32) -> Option<String> {
        let g = geo(self, sain(w, 400.0));
        let md = modele(self);
        let ve = md.v_e();
        if let Some(e) = point_e(self, &g) {
            if pres(e, x, y, (g.fs * 1.8).max(14.0)) {
                let methode = if self.suivi == Suivi::Conductimetrique {
                    "des deux droites"
                } else {
                    "des tangentes"
                };
                let action = if self.tangentes { "masquer" } else { "montrer" };
                return Some(if self.suivi == Suivi::Conductimetrique {
                    format!(
                        "Équivalence : V_E = {} mL. Cliquer pour {action} la méthode {methode}",
                        nombre(ve, 2)
                    )
                } else {
                    format!("Équivalence : V_E = {} mL, pH_E = {}. Cliquer pour {action} la méthode {methode}", nombre(ve, 2), nombre(md.ph(ve), 2))
                });
            }
        }
        let r = g.rep;
        if self.type_dosage.faible()
            && self.demi
            && self.suivi != Suivi::Conductimetrique
            && ve > 0.0
        {
            let d = (r.px(ve / 2.0), r.py(md.ph(ve / 2.0)));
            if pres(d, x, y, g.fs * 1.4) {
                return Some(format!(
                    "Demi-équivalence : pH = pKa = {}",
                    nombre(md.ph(ve / 2.0), 2)
                ));
            }
        }
        if x >= r.x0 && x <= r.x1 && y >= r.y1 && y <= r.y0 {
            let v = r.v(x);
            return Some(if self.suivi == Suivi::Conductimetrique {
                format!(
                    "V = {} mL : σ = {} mS/cm",
                    nombre(v, 2),
                    nombre(md.sigma(v), 3)
                )
            } else {
                format!("V = {} mL : pH = {}", nombre(v, 2), nombre(md.ph(v), 2))
            });
        }
        None
    }
}

// ─────────────────────────────── Panneau ───────────────────────────────

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    use crate::ui::widgets::{chip, section, toggle};
    let mut ch = false;
    section(ui, "Dosage");
    ui.horizontal_wrapped(|ui| {
        for t in TypeDosage::TOUS {
            if chip(ui, t.libelle(), p.type_dosage == t).clicked() && p.type_dosage != t {
                p.type_dosage = t;
                let (a, b, pka) = match t {
                    TypeDosage::AcideFort => ("HCl", "NaOH", p.pka),
                    TypeDosage::AcideFaible => ("CH3COOH", "NaOH", 4.76),
                    TypeDosage::BaseFaible => ("NH3", "HCl", 9.25),
                    TypeDosage::BaseForte => ("NaOH", "HCl", p.pka),
                };
                p.espece_titree = a.into();
                p.espece_titrante = b.into();
                p.pka = pka;
                ch = true;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label("Titré");
        ch |= ui
            .add(egui::TextEdit::singleline(&mut p.espece_titree).desired_width(80.0))
            .changed();
        ui.label("Titrant");
        ch |= ui
            .add(egui::TextEdit::singleline(&mut p.espece_titrante).desired_width(80.0))
            .changed();
    });
    section(ui, "Suivi");
    ui.horizontal_wrapped(|ui| {
        for s in [Suivi::Ph, Suivi::Colorimetrique, Suivi::Conductimetrique] {
            if chip(ui, s.libelle(), p.suivi == s).clicked() && p.suivi != s {
                p.suivi = s;
                ch = true;
            }
        }
    });
    section(ui, "Solutions");
    ch |= champ(ui, "C titré", &mut p.c_titre, 0.0, 10.0, " mol/L");
    ch |= champ(ui, "V titré", &mut p.v_titre, 0.0, 500.0, " mL");
    ch |= champ(ui, "C titrant", &mut p.c_titrant, 0.0, 10.0, " mol/L");
    if p.type_dosage.faible() {
        ch |= champ(ui, "pKa", &mut p.pka, 0.0, 14.0, "");
    }
    ch |= champ(ui, "Eau ajoutée", &mut p.eau, 0.0, 1000.0, " mL");
    let ve = modele(p).v_e();
    ui.label(egui::RichText::new(format!("V_E = {} mL", nombre(ve, 2))).strong());
    section(ui, "Volume versé");
    let vm = v_max(p) as f32;
    ch |= ui
        .add(egui::Slider::new(&mut p.v, 0.0..=vm).suffix(" mL"))
        .changed();
    ch |= champ(ui, "V max (0 : auto)", &mut p.v_max, 0.0, 1000.0, " mL");
    section(ui, "Indicateur coloré");
    ui.horizontal_wrapped(|ui| {
        for i in Indicateur::TOUS {
            if chip(ui, i.nom(), p.indicateur == i).clicked() && p.indicateur != i {
                p.indicateur = i;
                ch = true;
            }
        }
    });
    section(ui, "Affichage");
    let lib = if p.suivi == Suivi::Conductimetrique {
        "Méthode des deux droites"
    } else {
        "Méthode des tangentes"
    };
    ch |= toggle(ui, &mut p.tangentes, lib).changed();
    if p.suivi != Suivi::Conductimetrique {
        ch |= toggle(ui, &mut p.derivee, "Dérivée dpH/dV").changed();
    }
    if p.type_dosage.faible() {
        ch |= toggle(ui, &mut p.demi, "Demi-équivalence (pH = pKa)").changed();
    }
    ch |= toggle(ui, &mut p.montage, "Montage (burette et bécher)").changed();
    ch
}

pub fn exemples() -> Vec<Exemple<Props>> {
    vec![
        exemple(
            "Acide fort par base forte",
            "HCl par NaOH, suivi pH-métrique, BBT",
            Props::default(),
        ),
        exemple(
            "Acide éthanoïque par la soude",
            "Acide faible : demi-équivalence, pH = pKa, dérivée",
            Props {
                type_dosage: TypeDosage::AcideFaible,
                indicateur: Indicateur::Phenolphtaleine,
                espece_titree: "CH3COOH".into(),
                derivee: true,
                v: 5.0,
                ..Props::default()
            },
        ),
        exemple(
            "Ammoniac par l'acide chlorhydrique",
            "Base faible (pKa 9,25), rouge de méthyle",
            Props {
                type_dosage: TypeDosage::BaseFaible,
                indicateur: Indicateur::RougeMethyle,
                espece_titree: "NH3".into(),
                espece_titrante: "HCl".into(),
                pka: 9.25,
                c_titre: 0.05,
                v_titre: 20.0,
                v: 4.0,
                ..Props::default()
            },
        ),
        exemple(
            "Suivi conductimétrique",
            "σ = f(V) : deux droites qui se coupent à l'équivalence",
            Props {
                suivi: Suivi::Conductimetrique,
                indicateur: Indicateur::Aucun,
                eau: 200.0,
                c_titrant: 0.1,
                c_titre: 0.05,
                v_titre: 20.0,
                v: 4.0,
                ..Props::default()
            },
        ),
        exemple(
            "Dosage colorimétrique",
            "Le virage de la phénolphtaléine repère l'équivalence",
            Props {
                type_dosage: TypeDosage::AcideFaible,
                suivi: Suivi::Colorimetrique,
                indicateur: Indicateur::Phenolphtaleine,
                espece_titree: "CH3COOH".into(),
                tangentes: false,
                v: 10.0,
                ..Props::default()
            },
        ),
        exemple(
            "Soude par l'acide chlorhydrique",
            "Base forte, hélianthine",
            Props {
                type_dosage: TypeDosage::BaseForte,
                indicateur: Indicateur::Helianthine,
                espece_titree: "NaOH".into(),
                espece_titrante: "HCl".into(),
                c_titrant: 0.05,
                v: 12.0,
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
    fn acide_fort_base_forte() {
        let p = Props::default();
        let md = modele(&p);
        assert!((md.v_e() - 10.0).abs() < 1e-9);
        assert!((md.ph(10.0) - 7.0).abs() < 0.01, "pH_E = {}", md.ph(10.0));
        assert!((md.ph(0.0) - 1.0).abs() < 0.01);
        // Excès de soude : 10 mL à 0,1 mol/L dans 30 mL → pH = 14 + log(1/30).
        assert!((md.ph(20.0) - (14.0 + (1.0f64 / 30.0).log10())).abs() < 0.01);
        // Courbe croissante.
        let mut a = 0.0;
        for i in 0..=200 {
            let ph = md.ph(i as f64 * 0.1);
            assert!(ph >= a - 1e-9);
            a = ph;
        }
        let t = tangentes(&p).expect("tangentes");
        assert!((t.ve - 10.0).abs() < 0.2, "V_E tangentes = {}", t.ve);
    }

    #[test]
    fn acide_faible() {
        let p = Props {
            type_dosage: TypeDosage::AcideFaible,
            ..Props::default()
        };
        let md = modele(&p);
        assert!((md.ph(5.0) - 4.76).abs() < 0.03, "{}", md.ph(5.0));
        assert!(md.ph(10.0) > 8.0, "pH_E basique : {}", md.ph(10.0));
        // pH initial ≈ ½(pKa − log C) = 2,88.
        assert!((md.ph(0.0) - 2.88).abs() < 0.03);
        let t = tangentes(&p).expect("tangentes");
        assert!((t.ve - 10.0).abs() < 0.3);
    }

    #[test]
    fn base_faible_et_forte() {
        let p = Props {
            type_dosage: TypeDosage::BaseFaible,
            pka: 9.25,
            ..Props::default()
        };
        let md = modele(&p);
        assert!((md.ph(5.0) - 9.25).abs() < 0.03);
        assert!(md.ph(10.0) < 6.0);
        assert!(md.ph(0.0) > md.ph(15.0));
        let t = tangentes(&p).expect("tangentes (courbe décroissante)");
        assert!((t.ve - 10.0).abs() < 0.3);
        let p = Props {
            type_dosage: TypeDosage::BaseForte,
            ..Props::default()
        };
        assert!((modele(&p).ph(0.0) - 13.0).abs() < 0.01);
        assert!((modele(&p).ph(10.0) - 7.0).abs() < 0.01);
    }

    #[test]
    fn ph_initial_acide_fort_dilue() {
        let p = Props {
            c_titre: 0.01,
            ..Props::default()
        };
        assert!((modele(&p).ph(0.0) - 2.0).abs() < 0.01);
    }

    #[test]
    fn conductimetrie() {
        let p = Props {
            suivi: Suivi::Conductimetrique,
            eau: 200.0,
            ..Props::default()
        };
        let md = modele(&p);
        // σ diminue avant l'équivalence (H₃O⁺ remplacé par Na⁺) puis augmente.
        assert!(md.sigma(0.0) > md.sigma(5.0));
        assert!(md.sigma(5.0) > md.sigma(10.0));
        assert!(md.sigma(15.0) > md.sigma(10.0));
        let ((k1, b1), (k2, b2)) = droites_conductimetrie(&p).unwrap();
        assert!(k1 < 0.0 && k2 > 0.0);
        let vi = (b2 - b1) / (k1 - k2);
        assert!((vi - 10.0).abs() < 0.3, "intersection {vi}");
    }

    #[test]
    fn indicateurs() {
        assert_eq!(Indicateur::Bbt.couleur(2.0), "#E6CF2E");
        assert_eq!(Indicateur::Bbt.couleur(12.0), "#2F5FC4");
        assert_eq!(Indicateur::Phenolphtaleine.couleur(3.0), "#F4F6F9");
        assert!(Indicateur::Aucun.zone().is_none());
        // BBT adapté au dosage acide fort / base forte, pas à l'acide faible.
        let i = infos(&Props::default(), 10.0);
        assert!(i.iter().any(|l| l.0.contains("adapté (dans")));
        let i = infos(
            &Props {
                type_dosage: TypeDosage::AcideFaible,
                ..Props::default()
            },
            10.0,
        );
        assert!(i.iter().any(|l| l.0.contains("peu adapté")));
    }

    #[test]
    fn cas_limites() {
        for p in [
            Props {
                c_titrant: 0.0,
                ..Props::default()
            },
            Props {
                c_titre: 0.0,
                ..Props::default()
            },
            Props {
                v_titre: 0.0,
                eau: 0.0,
                v: 0.0,
                ..Props::default()
            },
            Props {
                c_titre: f32::NAN,
                c_titrant: f32::INFINITY,
                pka: f32::NAN,
                v: f32::NAN,
                v_max: f32::NAN,
                ..Props::default()
            },
            Props {
                type_dosage: TypeDosage::AcideFaible,
                pka: 0.0,
                derivee: true,
                ..Props::default()
            },
            Props {
                type_dosage: TypeDosage::BaseFaible,
                pka: 14.0,
                suivi: Suivi::Conductimetrique,
                ..Props::default()
            },
            Props {
                v_max: 3.0,
                v: 50.0,
                ..Props::default()
            },
        ] {
            let md = modele(&p);
            for v in [0.0, 1.0, 10.0, 100.0] {
                assert!(md.ph(v).is_finite() && md.sigma(v).is_finite());
            }
            for w in [180.0, 520.0] {
                let h = hauteur(&p, w);
                verifier_svg(&svg(&p, w, h), w, h);
            }
        }
    }

    #[test]
    fn dessins_valides() {
        let mut tous: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        tous.push(Props::default());
        for p in tous {
            for w in [180.0, 320.0, 520.0, 900.0] {
                let h = hauteur(&p, w);
                assert!(h.is_finite() && h > 0.0);
                verifier_svg(&svg(&p, w, h), w, h);
            }
        }
    }

    #[test]
    fn curseur_et_clic() {
        let w = 700.0;
        let mut p = Props::default();
        let h = hauteur(&p, w);
        let g = geo(&p, w);
        let ps = p.poignees(w, h);
        assert_eq!(ps.len(), 1);
        assert_eq!(ps[0].forme, FormePoignee::Horizontal);
        // Glisser à 15 mL.
        assert!(p.deplacer(0, g.rep.px(15.0), 0.0, w, h));
        assert!((p.v - 15.0).abs() < 0.05);
        // Accroche à l'équivalence.
        assert!(p.deplacer(0, g.rep.px(10.05), 0.0, w, h));
        assert_eq!(p.v, 10.0);
        assert!(!p.deplacer(3, 0.0, 0.0, w, h));
        // Bornes.
        assert!(p.deplacer(0, -500.0, 0.0, w, h));
        assert_eq!(p.v, 0.0);
        // Clic sur l'équivalence : bascule des tangentes.
        let e = point_e(&p, &g).unwrap();
        assert!(p.survol(e.0, e.1, w, h).unwrap().contains("Équivalence"));
        assert!(p.cliquer(e.0, e.1, w, h));
        assert!(!p.tangentes);
        let g = geo(&p, w);
        let e = point_e(&p, &g).unwrap();
        assert!(p.cliquer(e.0, e.1, w, h));
        assert!(p.tangentes);
        // Ailleurs : rien.
        assert!(!p.cliquer(1.0, 1.0, w, h));
        // Survol de la courbe.
        let s = p
            .survol(g.rep.px(5.0), (g.rep.y0 + g.rep.y1) / 2.0, w, h)
            .unwrap();
        assert!(s.starts_with("V = 5 mL"), "{s}");
        // Le bécher prend la couleur de l'indicateur.
        p.v = 18.0;
        assert!(svg(&p, w, h).contains(&Indicateur::Bbt.couleur(modele(&p).ph(18.0))));
    }
}
