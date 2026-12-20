//! Génétique : échiquier de croisement, arbre généalogique, caryotype humain et passage de
//! l'ADN à la protéine. Chaque vue se manipule directement sur la fiche : révéler une case de
//! l'échiquier, changer l'état d'un individu, muter un nucléotide, ajouter un chromosome.

use super::*;
use crate::ui::widgets::{chip, section, toggle};

/// Nombre maximal de nucléotides pris en compte.
const MAX_NT: usize = 120;
/// Nombre maximal d'individus dans un arbre.
const MAX_INDIVIDUS: usize = 40;

// ─────────────────────────────── Données ───────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Vue {
    #[default]
    Echiquier,
    Arbre,
    Caryotype,
    Adn,
}

impl Vue {
    pub const TOUTES: [Vue; 4] = [Vue::Echiquier, Vue::Arbre, Vue::Caryotype, Vue::Adn];
    pub fn libelle(self) -> &'static str {
        match self {
            Vue::Echiquier => "Échiquier",
            Vue::Arbre => "Arbre",
            Vue::Caryotype => "Caryotype",
            Vue::Adn => "ADN → protéine",
        }
    }
    fn titre(self) -> &'static str {
        match self {
            Vue::Echiquier => "Échiquier de croisement",
            Vue::Arbre => "Arbre généalogique",
            Vue::Caryotype => "Caryotype humain",
            Vue::Adn => "De l'ADN à la protéine",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dominance {
    /// L'allèle en majuscule masque l'allèle en minuscule.
    #[default]
    Complete,
    /// Les deux allèles s'expriment chez l'hétérozygote (phénotype propre).
    Codominance,
}

/// Noms des phénotypes d'un gène (facultatifs).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NomsGene {
    pub dominant: String,
    pub recessif: String,
    /// Phénotype de l'hétérozygote en cas de codominance.
    pub heterozygote: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sexe {
    #[default]
    Homme,
    Femme,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Etat {
    #[default]
    Sain,
    Atteint,
    /// Porteur sain (hétérozygote).
    Porteur,
}

impl Etat {
    fn suivant(self) -> Etat {
        match self {
            Etat::Sain => Etat::Atteint,
            Etat::Atteint => Etat::Porteur,
            Etat::Porteur => Etat::Sain,
        }
    }
    fn libelle(self, sexe: Sexe) -> &'static str {
        match (self, sexe) {
            (Etat::Sain, Sexe::Homme) => "sain",
            (Etat::Sain, Sexe::Femme) => "saine",
            (Etat::Atteint, Sexe::Homme) => "atteint",
            (Etat::Atteint, Sexe::Femme) => "atteinte",
            (Etat::Porteur, Sexe::Homme) => "porteur sain",
            (Etat::Porteur, Sexe::Femme) => "porteuse saine",
        }
    }
}

/// Un individu de l'arbre.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Individu {
    pub sexe: Sexe,
    pub etat: Etat,
    /// Indice de l'union dont il est issu (aucune : fondateur ou conjoint venu d'ailleurs).
    pub parents: Option<usize>,
}

/// Une union entre deux individus (indices dans `individus`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Union {
    pub a: usize,
    pub b: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Brin {
    /// Brin non transcrit (dit codant) : même séquence que l'ARNm, T à la place de U.
    #[default]
    NonTranscrit,
    /// Brin transcrit (matrice) : l'ARNm lui est complémentaire.
    Transcrit,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub vue: Vue,
    /// Titre affiché (vide : titre de la vue).
    pub titre: String,

    // Échiquier de croisement
    pub parent1: String,
    pub parent2: String,
    pub dominance: Dominance,
    pub noms: Vec<NomsGene>,
    pub a_completer: bool,
    pub revelees: Vec<bool>,

    // Arbre généalogique
    pub individus: Vec<Individu>,
    pub unions: Vec<Union>,

    // Caryotype : nombre d'exemplaires des paires 1 à 22, puis des chromosomes X et Y.
    pub autosomes: Vec<u8>,
    pub x: u8,
    pub y: u8,
    pub bandes: bool,

    // De l'ADN à la protéine
    pub adn: String,
    pub brin: Brin,
    /// Séquence mutée (même brin) ; vide : pas de comparaison.
    pub mutant: String,
    /// Un clic sur un nucléotide le supprime au lieu de le remplacer.
    pub clic_deletion: bool,
    pub complementaire: bool,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            vue: Vue::Echiquier,
            titre: String::new(),
            parent1: "Aa".into(),
            parent2: "Aa".into(),
            dominance: Dominance::Complete,
            noms: vec![
                noms("graines lisses", "graines ridées", ""),
                noms("graines jaunes", "graines vertes", ""),
            ],
            a_completer: false,
            revelees: Vec::new(),
            individus: arbre_recessif().0,
            unions: arbre_recessif().1,
            autosomes: vec![2; 22],
            x: 1,
            y: 1,
            bandes: true,
            adn: "ATGGTGCACCTGACTCCTGAGGAGAAG".into(),
            brin: Brin::NonTranscrit,
            mutant: String::new(),
            clic_deletion: false,
            complementaire: true,
        }
    }
}

fn noms(d: &str, r: &str, h: &str) -> NomsGene {
    NomsGene {
        dominant: d.into(),
        recessif: r.into(),
        heterozygote: h.into(),
    }
}

fn ind(sexe: Sexe, etat: Etat, parents: Option<usize>) -> Individu {
    Individu {
        sexe,
        etat,
        parents,
    }
}

fn uni(a: usize, b: usize) -> Union {
    Union { a, b }
}

/// Maladie autosomique récessive : deux parents sains ont un enfant atteint.
fn arbre_recessif() -> (Vec<Individu>, Vec<Union>) {
    use Etat::*;
    use Sexe::*;
    (
        vec![
            ind(Homme, Sain, None),
            ind(Femme, Sain, None),
            ind(Homme, Atteint, Some(0)),
            ind(Femme, Sain, Some(0)),
            ind(Homme, Sain, Some(0)),
            ind(Femme, Sain, None),
            ind(Femme, Sain, Some(1)),
            ind(Homme, Atteint, Some(1)),
            ind(Femme, Sain, Some(1)),
        ],
        vec![uni(0, 1), uni(4, 5)],
    )
}

/// Maladie autosomique dominante : chaque atteint a un parent atteint.
fn arbre_dominant() -> (Vec<Individu>, Vec<Union>) {
    use Etat::*;
    use Sexe::*;
    (
        vec![
            ind(Homme, Atteint, None),
            ind(Femme, Sain, None),
            ind(Femme, Atteint, Some(0)),
            ind(Homme, Sain, Some(0)),
            ind(Homme, Atteint, Some(0)),
            ind(Femme, Sain, None),
            ind(Homme, Sain, None),
            ind(Homme, Atteint, Some(2)),
            ind(Femme, Sain, Some(2)),
            ind(Femme, Atteint, Some(1)),
            ind(Homme, Sain, Some(1)),
        ],
        vec![uni(0, 1), uni(4, 5), uni(6, 2)],
    )
}

/// Maladie récessive liée au chromosome X (hémophilie, daltonisme).
fn arbre_lie_x() -> (Vec<Individu>, Vec<Union>) {
    use Etat::*;
    use Sexe::*;
    (
        vec![
            ind(Homme, Sain, None),
            ind(Femme, Porteur, None),
            ind(Homme, Atteint, Some(0)),
            ind(Femme, Porteur, Some(0)),
            ind(Homme, Sain, Some(0)),
            ind(Homme, Sain, None),
            ind(Homme, Atteint, Some(1)),
            ind(Femme, Sain, Some(1)),
            ind(Homme, Sain, Some(1)),
        ],
        vec![uni(0, 1), uni(5, 3)],
    )
}

// ─────────────────────────────── Aides de dessin ───────────────────────────────

/// Largeur approchée d'un texte en Montserrat.
fn larg(s: &str, t: f32) -> f32 {
    s.chars().count() as f32 * t * 0.58
}

/// Coupe un texte en lignes d'au plus `max` pixels.
fn couper(s: &str, t: f32, max: f32) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut cur = String::new();
    for mot in s.split_whitespace() {
        let essai = if cur.is_empty() {
            mot.to_string()
        } else {
            format!("{cur} {mot}")
        };
        if larg(&essai, t) > max && !cur.is_empty() {
            lignes.push(std::mem::take(&mut cur));
            cur = mot.to_string();
        } else {
            cur = essai;
        }
    }
    if !cur.is_empty() {
        lignes.push(cur);
    }
    if lignes.is_empty() {
        lignes.push(String::new());
    }
    lignes
}

fn rect(x: f32, y: f32, w: f32, h: f32, rx: f32, fill: &str, stroke: &str, sw: f32) -> String {
    format!(
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{fill}" stroke="{stroke}" stroke-width="{:.2}"/>"#,
        fini(x),
        fini(y),
        fini(w).max(0.0),
        fini(h).max(0.0),
        fini(rx).max(0.0),
        fini(sw).max(0.0)
    )
}

fn ligne(x1: f32, y1: f32, x2: f32, y2: f32, stroke: &str, sw: f32) -> String {
    format!(
        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{stroke}" stroke-width="{:.2}" stroke-linecap="round"/>"#,
        fini(x1),
        fini(y1),
        fini(x2),
        fini(y2),
        fini(sw)
    )
}

fn titre_svg(x: f32, y: f32, t: f32, contenu: &str) -> String {
    format!(
        r#"<text x="{:.2}" y="{:.2}" font-family="{TITRES}" font-size="{:.2}" font-weight="bold" fill="{ENCRE}">{}</text>"#,
        fini(x),
        fini(y),
        sain(t, 14.0),
        esc(contenu)
    )
}

fn pgcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a.max(1)
    } else {
        pgcd(b, a % b)
    }
}

/// Fraction réduite : « 3/4 », « 1 », « 0 ».
pub fn fraction(num: u32, den: u32) -> String {
    if den == 0 || num == 0 {
        return "0".into();
    }
    let g = pgcd(num, den);
    let (n, d) = (num / g, den / g);
    if d == 1 {
        n.to_string()
    } else {
        format!("{n}/{d}")
    }
}

/// Mesures communes : marge, taille du titre et du texte, haut du contenu.
struct Cadre {
    pad: f32,
    ft: f32,
    fs: f32,
    haut: f32,
}

fn cadre(w: f32) -> Cadre {
    let pad = (w * 0.035).clamp(10.0, 22.0);
    let ft = (w * 0.032).clamp(12.0, 20.0);
    let fs = (w * 0.02).clamp(9.0, 13.0);
    Cadre {
        pad,
        ft,
        fs,
        haut: pad + ft * 1.6,
    }
}

const COULEURS_PHENO: [&str; 9] = [
    ORANGE, CIEL, VERT, VIOLET, ROUGE, "#C9A227", "#2BA59B", "#8C6A4F", "#E05FA0",
];

// ─────────────────────────────── Échiquier de croisement ───────────────────────────────

/// Un gène : ses deux allèles, majuscule (dominant) d'abord.
type Gene = [char; 2];

/// Lit un génotype comme « Aa » ou « AaBb » (deux gènes indépendants au plus).
pub fn lire_genotype(s: &str) -> Result<Vec<Gene>, String> {
    let lettres: Vec<char> = s.chars().filter(|c| c.is_alphabetic()).collect();
    if lettres.is_empty() || lettres.len() % 2 != 0 || lettres.len() > 4 {
        return Err(format!(
            "« {} » : écris un génotype comme Aa ou AaBb",
            s.trim()
        ));
    }
    let mut genes = Vec::new();
    for p in lettres.chunks(2) {
        let (a, b) = (p[0], p[1]);
        if a.to_lowercase().ne(b.to_lowercase()) {
            return Err(format!(
                "« {a}{b} » : les deux allèles d'un gène s'écrivent avec la même lettre"
            ));
        }
        let g = if a.is_lowercase() && b.is_uppercase() {
            [b, a]
        } else {
            [a, b]
        };
        genes.push(g);
    }
    let cle = |g: &Gene| g[0].to_lowercase().next().unwrap_or(g[0]);
    genes.sort_by_key(cle);
    if genes.len() == 2 && cle(&genes[0]) == cle(&genes[1]) {
        return Err("Les deux gènes doivent avoir des lettres différentes".into());
    }
    Ok(genes)
}

/// Les gamètes d'un individu et leur poids (sur 2^nombre de gènes), sans doublon.
pub fn gametes(g: &[Gene]) -> Vec<(String, u32)> {
    let k = g.len();
    let mut out: Vec<(String, u32)> = Vec::new();
    for m in 0..(1u32 << k) {
        let s: String = (0..k)
            .map(|i| g[i][((m >> (k - 1 - i)) & 1) as usize])
            .collect();
        if let Some(e) = out.iter_mut().find(|e| e.0 == s) {
            e.1 += 1;
        } else {
            out.push((s, 1));
        }
    }
    out
}

/// Génotype d'une case : allèle du parent 1 + allèle du parent 2, majuscule d'abord.
fn union_gametes(g1: &str, g2: &str) -> String {
    let mut s = String::new();
    for (a, b) in g1.chars().zip(g2.chars()) {
        if b.is_uppercase() && a.is_lowercase() {
            s.push(b);
            s.push(a);
        } else {
            s.push(a);
            s.push(b);
        }
    }
    s
}

/// Clé de phénotype : par gène, 0 = dominant, 1 = hétérozygote (codominance) ou récessif, 2 = récessif.
fn cle_phenotype(genotype: &str, dom: Dominance) -> Vec<u8> {
    let c: Vec<char> = genotype.chars().collect();
    c.chunks(2)
        .map(|p| {
            let maj = p.iter().filter(|c| c.is_uppercase()).count();
            match (dom, maj) {
                (Dominance::Complete, 0) => 1,
                (Dominance::Complete, _) => 0,
                (Dominance::Codominance, 2) => 0,
                (Dominance::Codominance, 1) => 1,
                (Dominance::Codominance, _) => 2,
            }
        })
        .collect()
}

pub struct Phenotype {
    pub notation: String,
    pub nom: String,
    pub poids: u32,
}

pub struct Croisement {
    pub g1: String,
    pub g2: String,
    /// Gamètes du parent 1 (colonnes) et du parent 2 (lignes).
    pub gam1: Vec<(String, u32)>,
    pub gam2: Vec<(String, u32)>,
    /// Cases ligne par ligne : génotype et indice du phénotype.
    pub cases: Vec<(String, usize)>,
    pub genotypes: Vec<(String, u32)>,
    pub phenotypes: Vec<Phenotype>,
    pub total: u32,
}

impl Croisement {
    /// Proportion d'un phénotype, réduite.
    pub fn proportion(&self, i: usize) -> String {
        self.phenotypes
            .get(i)
            .map(|p| fraction(p.poids, self.total))
            .unwrap_or_default()
    }
}

pub fn croiser(p: &Props) -> Result<Croisement, String> {
    let a = lire_genotype(&p.parent1)?;
    let b = lire_genotype(&p.parent2)?;
    let lettres = |g: &[Gene]| {
        g.iter()
            .map(|x| x[0].to_lowercase().next().unwrap_or(x[0]))
            .collect::<String>()
    };
    if lettres(&a) != lettres(&b) {
        return Err("Les deux parents doivent porter les mêmes gènes".into());
    }
    let g1: String = a.iter().flat_map(|g| g.iter()).collect();
    let g2: String = b.iter().flat_map(|g| g.iter()).collect();
    let gam1 = gametes(&a);
    let gam2 = gametes(&b);
    let mut cles: Vec<Vec<u8>> = Vec::new();
    let mut brut = Vec::new();
    let mut genotypes: Vec<(String, u32)> = Vec::new();
    for (l, wl) in &gam2 {
        for (c, wc) in &gam1 {
            let g = union_gametes(c, l);
            let cle = cle_phenotype(&g, p.dominance);
            if !cles.contains(&cle) {
                cles.push(cle.clone());
            }
            if let Some(e) = genotypes.iter_mut().find(|e| e.0 == g) {
                e.1 += wl * wc;
            } else {
                genotypes.push((g.clone(), wl * wc));
            }
            brut.push((g, cle, wl * wc));
        }
    }
    cles.sort();
    genotypes.sort_by(|x, y| x.0.cmp(&y.0));
    let mut phenotypes: Vec<Phenotype> = cles
        .iter()
        .map(|cle| {
            let mut notation = String::from("[");
            let mut nom = Vec::new();
            for (i, v) in cle.iter().enumerate() {
                let maj = a[i][0].to_uppercase().next().unwrap_or(a[i][0]);
                let min = a[i][0].to_lowercase().next().unwrap_or(a[i][0]);
                if p.dominance == Dominance::Codominance && i > 0 {
                    notation.push(' ');
                }
                let n = p.noms.get(i);
                match (p.dominance, v) {
                    (Dominance::Complete, 0) | (Dominance::Codominance, 0) => {
                        notation.push(maj);
                        nom.push(n.map(|n| n.dominant.trim().to_string()).unwrap_or_default());
                    }
                    (Dominance::Codominance, 1) => {
                        notation.push(maj);
                        notation.push(min);
                        nom.push(
                            n.map(|n| n.heterozygote.trim().to_string())
                                .unwrap_or_default(),
                        );
                    }
                    _ => {
                        notation.push(min);
                        nom.push(n.map(|n| n.recessif.trim().to_string()).unwrap_or_default());
                    }
                }
            }
            notation.push(']');
            let nom = nom
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
            Phenotype {
                notation,
                nom,
                poids: 0,
            }
        })
        .collect();
    let mut cases = Vec::new();
    for (g, cle, poids) in brut {
        let i = cles.iter().position(|c| *c == cle).unwrap_or(0);
        phenotypes[i].poids += poids;
        cases.push((g, i));
    }
    let t1: u32 = gam1.iter().map(|g| g.1).sum();
    let t2: u32 = gam2.iter().map(|g| g.1).sum();
    Ok(Croisement {
        g1,
        g2,
        gam1,
        gam2,
        cases,
        genotypes,
        phenotypes,
        total: t1 * t2,
    })
}

enum LigneLeg {
    Titre(String),
    Texte(String),
    Pheno(usize, String, bool),
}

struct GeoEch {
    c: Cadre,
    sous: Vec<String>,
    gx: f32,
    gy: f32,
    cell: f32,
    nc: usize,
    nl: usize,
    leg_x: f32,
    leg_y: f32,
    leg: Vec<LigneLeg>,
    lh: f32,
    h: f32,
}

fn tout_revele(p: &Props, n: usize) -> bool {
    !p.a_completer || (0..n).all(|i| p.revelees.get(i).copied().unwrap_or(false))
}

fn geo_echiquier(p: &Props, cr: &Result<Croisement, String>, w: f32) -> GeoEch {
    let c = cadre(w);
    let fs = c.fs;
    let lh = fs * 1.55;
    let Ok(cr) = cr else {
        let msg = cr.as_ref().err().cloned().unwrap_or_default();
        let sous = couper(&msg, fs, w - 2.0 * c.pad);
        let h = c.haut + sous.len() as f32 * lh + c.pad;
        return GeoEch {
            gx: c.pad,
            gy: h,
            cell: 0.0,
            nc: 0,
            nl: 0,
            leg_x: c.pad,
            leg_y: h,
            leg: Vec::new(),
            lh,
            h,
            sous,
            c,
        };
    };
    let dom = match p.dominance {
        Dominance::Complete => "dominance complète",
        Dominance::Codominance => "codominance",
    };
    let sous = couper(
        &format!("Parent 1 : {}  ×  Parent 2 : {}  ({dom})", cr.g1, cr.g2),
        fs,
        w - 2.0 * c.pad,
    );
    let gy = c.haut + sous.len() as f32 * lh + fs * 0.4;
    let (nc, nl) = (cr.gam1.len(), cr.gam2.len());
    let cote = w >= 600.0;
    let leg_w_cote = (w * 0.36).clamp(220.0, 340.0);
    let dispo = if cote {
        w - 3.0 * c.pad - leg_w_cote
    } else {
        w - 2.0 * c.pad
    };
    let cell = (dispo / (nc.max(nl) + 1) as f32).clamp(16.0, 72.0);
    let gw = cell * (nc + 1) as f32;
    let gh = cell * (nl + 1) as f32;
    let gx = if cote {
        c.pad
    } else {
        ((w - gw) * 0.5).max(c.pad)
    };
    let (leg_x, leg_y, leg_w) = if cote {
        (c.pad * 2.0 + gw, gy, w - 3.0 * c.pad - gw)
    } else {
        (c.pad, gy + gh + fs * 1.2, w - 2.0 * c.pad)
    };

    let visible = tout_revele(p, cr.cases.len());
    let mut leg = vec![LigneLeg::Titre("Génotypes des descendants".into())];
    let gen = cr
        .genotypes
        .iter()
        .map(|(g, n)| {
            if visible {
                format!("{} {g}", fraction(*n, cr.total))
            } else {
                format!("? {g}")
            }
        })
        .collect::<Vec<_>>()
        .join("  ·  ");
    for l in couper(&gen, fs, leg_w) {
        leg.push(LigneLeg::Texte(l));
    }
    leg.push(LigneLeg::Titre("Phénotypes".into()));
    for (i, ph) in cr.phenotypes.iter().enumerate() {
        let prop = if visible {
            let pc = 100.0 * ph.poids as f64 / cr.total.max(1) as f64;
            format!("{} ({} %)", fraction(ph.poids, cr.total), nombre(pc, 2))
        } else {
            "?".into()
        };
        let t = if ph.nom.is_empty() {
            format!("{} : {prop}", ph.notation)
        } else {
            format!("{} {} : {prop}", ph.notation, ph.nom)
        };
        for (k, l) in couper(&t, fs, leg_w - fs * 1.6).into_iter().enumerate() {
            leg.push(LigneLeg::Pheno(i, l, k == 0));
        }
    }
    let leg_h = leg.len() as f32 * lh + fs * 0.6;
    let h = (gy + gh).max(leg_y + leg_h) + c.pad;
    GeoEch {
        c,
        sous,
        gx,
        gy,
        cell,
        nc,
        nl,
        leg_x,
        leg_y,
        leg,
        lh,
        h,
    }
}

fn case_sous(geo: &GeoEch, x: f32, y: f32) -> Option<usize> {
    if geo.cell <= 0.0 {
        return None;
    }
    let cx = ((x - geo.gx) / geo.cell).floor();
    let cy = ((y - geo.gy) / geo.cell).floor();
    if cx < 1.0 || cy < 1.0 {
        return None;
    }
    let (cx, cy) = (cx as usize - 1, cy as usize - 1);
    if cx < geo.nc && cy < geo.nl {
        Some(cy * geo.nc + cx)
    } else {
        None
    }
}

fn svg_echiquier(p: &Props, w: f32, h: f32) -> String {
    let cr = croiser(p);
    let geo = geo_echiquier(p, &cr, w);
    let c = &geo.c;
    let fs = c.fs;
    let mut s = carte(w, h);
    s += &titre_svg(c.pad, c.pad + c.ft, c.ft, titre_de(p));
    let couleur_sous = if cr.is_err() { ROUGE } else { ENCRE2 };
    for (i, l) in geo.sous.iter().enumerate() {
        s += &texte(
            c.pad,
            c.haut + fs + i as f32 * geo.lh,
            fs,
            couleur_sous,
            "start",
            false,
            l,
        );
    }
    let Ok(cr) = cr else { return s };
    let (gx, gy, k) = (geo.gx, geo.gy, geo.cell);
    // Coin : diagonale séparant les gamètes des deux parents.
    s += &rect(gx, gy, k, k, 0.0, "#F4F1EC", TRAIT, 1.0);
    s += &ligne(gx, gy, gx + k, gy + k, TRAIT, 1.0);
    let fc = (k * 0.22).clamp(7.0, 11.0);
    s += &texte(gx + k - 3.0, gy + fc + 2.0, fc, ENCRE2, "end", true, "P1");
    s += &texte(gx + 3.0, gy + k - 4.0, fc, ENCRE2, "start", true, "P2");
    let tg = (k * 0.3).min(k * 1.5 / 4.0).clamp(7.0, 16.0);
    let entete = |s: &mut String, x: f32, y: f32, g: &str, poids: u32, total: u32| {
        *s += &rect(x, y, k, k, 0.0, "#F4F1EC", TRAIT, 1.0);
        let grand = k >= 34.0;
        let yb = if grand {
            y + k * 0.48
        } else {
            y + k * 0.5 + tg * 0.35
        };
        *s += &texte(x + k * 0.5, yb, tg, ENCRE, "middle", true, g);
        if grand {
            *s += &texte(
                x + k * 0.5,
                y + k * 0.48 + tg * 1.15,
                tg * 0.72,
                ENCRE2,
                "middle",
                false,
                &fraction(poids, total),
            );
        }
    };
    let t1: u32 = cr.gam1.iter().map(|g| g.1).sum();
    let t2: u32 = cr.gam2.iter().map(|g| g.1).sum();
    for (j, (g, n)) in cr.gam1.iter().enumerate() {
        entete(&mut s, gx + k * (j + 1) as f32, gy, g, *n, t1);
    }
    for (i, (g, n)) in cr.gam2.iter().enumerate() {
        entete(&mut s, gx, gy + k * (i + 1) as f32, g, *n, t2);
    }
    for (idx, (g, ph)) in cr.cases.iter().enumerate() {
        let (i, j) = (idx / geo.nc.max(1), idx % geo.nc.max(1));
        let (x, y) = (gx + k * (j + 1) as f32, gy + k * (i + 1) as f32);
        let cache = p.a_completer && !p.revelees.get(idx).copied().unwrap_or(false);
        if cache {
            s += &rect(x, y, k, k, 0.0, "#FFFFFF", TRAIT, 1.0);
            s += &texte(
                x + k * 0.5,
                y + k * 0.5 + tg * 0.35,
                tg,
                TRAIT,
                "middle",
                true,
                "?",
            );
            continue;
        }
        let col = COULEURS_PHENO[ph % COULEURS_PHENO.len()];
        s += &format!(
            r#"<rect x="{x:.2}" y="{y:.2}" width="{k:.2}" height="{k:.2}" fill="{col}" fill-opacity="0.16" stroke="{TRAIT}" stroke-width="1"/>"#
        );
        let tc = (k * 0.3)
            .min(k * 1.6 / g.chars().count().max(2) as f32)
            .clamp(7.0, 16.0);
        let grand = k >= 46.0;
        let yb = if grand {
            y + k * 0.46
        } else {
            y + k * 0.5 + tc * 0.35
        };
        s += &texte(x + k * 0.5, yb, tc, ENCRE, "middle", true, g);
        if grand {
            let not = &cr.phenotypes[*ph].notation;
            let tn = (tc * 0.72)
                .min(k * 1.6 / not.chars().count().max(3) as f32)
                .max(6.5);
            s += &texte(
                x + k * 0.5,
                y + k * 0.46 + tc * 1.1,
                tn,
                col,
                "middle",
                true,
                not,
            );
        }
    }
    // Cadre épais autour des descendants.
    s += &rect(
        gx + k,
        gy + k,
        k * geo.nc as f32,
        k * geo.nl as f32,
        0.0,
        "none",
        ENCRE2,
        1.4,
    );

    // Légende.
    let mut y = geo.leg_y + fs;
    for l in &geo.leg {
        match l {
            LigneLeg::Titre(t) => {
                s += &texte(
                    geo.leg_x,
                    y,
                    fs * 0.82,
                    ENCRE2,
                    "start",
                    true,
                    &t.to_uppercase(),
                )
            }
            LigneLeg::Texte(t) => s += &texte(geo.leg_x, y, fs, ENCRE, "start", false, t),
            LigneLeg::Pheno(i, t, premier) => {
                if *premier {
                    let col = COULEURS_PHENO[i % COULEURS_PHENO.len()];
                    s += &format!(
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="2" fill="{col}" fill-opacity="0.35" stroke="{col}" stroke-width="1.2"/>"#,
                        geo.leg_x,
                        y - fs * 0.85,
                        fs,
                        fs
                    );
                }
                s += &texte(geo.leg_x + fs * 1.5, y, fs, ENCRE, "start", false, t);
            }
        }
        y += geo.lh;
    }
    s
}

// ─────────────────────────────── Arbre généalogique ───────────────────────────────

/// Génération de chaque individu (0 = I), déduite des unions.
fn generations(p: &Props) -> Vec<usize> {
    let n = p.individus.len().min(MAX_INDIVIDUS);
    let parents_de = |i: usize| -> Option<(usize, usize)> {
        let u = p.unions.get(p.individus[i].parents?)?;
        (u.a < n && u.b < n && u.a != i && u.b != i).then_some((u.a, u.b))
    };
    let mut g = vec![0usize; n];
    for _ in 0..(n + 2) {
        let mut change = false;
        for i in 0..n {
            let ng = if let Some((a, b)) = parents_de(i) {
                (g[a].max(g[b]) + 1).min(9)
            } else {
                // Conjoint venu d'ailleurs : même génération que son conjoint.
                p.unions
                    .iter()
                    .filter_map(|u| {
                        if u.a == i && u.b < n {
                            Some(u.b)
                        } else if u.b == i && u.a < n {
                            Some(u.a)
                        } else {
                            None
                        }
                    })
                    .filter(|&o| o != i && parents_de(o).is_some())
                    .map(|o| g[o])
                    .max()
                    .unwrap_or(0)
            };
            if ng != g[i] {
                g[i] = ng;
                change = true;
            }
        }
        if !change {
            break;
        }
    }
    g
}

struct GeoArbre {
    c: Cadre,
    /// Centre de chaque individu (None : au-delà du maximum).
    pos: Vec<(f32, f32)>,
    gen: Vec<usize>,
    num: Vec<usize>,
    ys: Vec<f32>,
    r: f32,
    ft: f32,
    leg: Vec<(f32, f32, usize)>,
    leg_t: f32,
    h: f32,
}

fn geo_arbre(p: &Props, w: f32) -> GeoArbre {
    let c = cadre(w);
    let n = p.individus.len().min(MAX_INDIVIDUS);
    let gen = generations(p);
    let ngen = gen.iter().copied().max().map(|m| m + 1).unwrap_or(0);
    let conjoints = |i: usize| -> Vec<usize> {
        p.unions
            .iter()
            .filter_map(|u| {
                if u.a == i {
                    Some(u.b)
                } else if u.b == i {
                    Some(u.a)
                } else {
                    None
                }
            })
            .filter(|&o| o < n && o != i)
            .collect()
    };
    let a_parents = |i: usize| {
        p.individus[i]
            .parents
            .and_then(|u| p.unions.get(u))
            .is_some_and(|u| u.a < n && u.b < n)
    };
    // Abscisses en unités (1 = écart entre deux individus voisins).
    let mut ux = vec![f32::NAN; n];
    let mut place = vec![false; n];
    for g in 0..ngen {
        let mut groupes: Vec<(f32, Vec<usize>)> = Vec::new();
        // Fratries, rangées selon la position de leurs parents.
        let mut unions_g: Vec<(usize, f32)> = p
            .unions
            .iter()
            .enumerate()
            .filter(|(_, u)| u.a < n && u.b < n && place[u.a] && place[u.b])
            .map(|(k, u)| (k, (ux[u.a] + ux[u.b]) * 0.5))
            .collect();
        unions_g.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (k, centre) in unions_g {
            let mut membres = Vec::new();
            for i in 0..n {
                if gen[i] == g && !place[i] && p.individus[i].parents == Some(k) && a_parents(i) {
                    membres.push(i);
                    place[i] = true;
                    for s in conjoints(i) {
                        if gen[s] == g && !place[s] && !a_parents(s) {
                            membres.push(s);
                            place[s] = true;
                        }
                    }
                }
            }
            if !membres.is_empty() {
                groupes.push((centre, membres));
            }
        }
        // Les autres (fondateurs et leurs conjoints).
        let mut reste = Vec::new();
        for i in 0..n {
            if gen[i] == g && !place[i] {
                reste.push(i);
                place[i] = true;
                for s in conjoints(i) {
                    if gen[s] == g && !place[s] {
                        reste.push(s);
                        place[s] = true;
                    }
                }
            }
        }
        if !reste.is_empty() {
            groupes.push((f32::INFINITY, reste));
        }
        let mut curseur: Option<f32> = None;
        for (centre, membres) in groupes {
            let largeur = (membres.len() - 1) as f32;
            let voulu = if centre.is_finite() {
                centre - largeur * 0.5
            } else {
                f32::NEG_INFINITY
            };
            let debut = match curseur {
                Some(cu) => voulu.max(cu + 1.4),
                None => {
                    if voulu.is_finite() {
                        voulu
                    } else {
                        0.0
                    }
                }
            };
            for (j, &i) in membres.iter().enumerate() {
                ux[i] = debut + j as f32;
            }
            curseur = Some(debut + largeur);
        }
    }
    let min = ux
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(f32::INFINITY, f32::min);
    let max = ux
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(f32::NEG_INFINITY, f32::max);
    let etendue = if min.is_finite() {
        (max - min).max(0.0)
    } else {
        0.0
    };
    let gauche = c.pad + c.fs * 3.2;
    let dispo = (w - gauche - c.pad * 1.5).max(20.0);
    let r = if etendue > 0.0 {
        (dispo / etendue * 0.32).clamp(5.0, 15.0)
    } else {
        14.0
    };
    let pas = if etendue > 0.0 {
        ((dispo - 2.0 * r) / etendue).clamp(0.0, 90.0)
    } else {
        0.0
    };
    let x0 = if etendue > 0.0 {
        gauche + r + ((dispo - 2.0 * r) - pas * etendue).max(0.0) * 0.5
    } else {
        gauche + dispo * 0.5
    };
    let ft = (r * 0.85).clamp(8.0, 12.0);
    let vgap = (r * 2.0 + ft + 34.0).max(62.0);
    let y0 = c.haut + r + 6.0;
    let ys: Vec<f32> = (0..ngen).map(|g| y0 + g as f32 * vgap).collect();
    let pos: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let u = if ux[i].is_finite() { ux[i] - min } else { 0.0 };
            (x0 + u * pas, ys.get(gen[i]).copied().unwrap_or(y0))
        })
        .collect();
    // Numéros de gauche à droite dans chaque génération.
    let mut num = vec![0usize; n];
    for g in 0..ngen {
        let mut l: Vec<usize> = (0..n).filter(|&i| gen[i] == g).collect();
        l.sort_by(|a, b| pos[*a].0.total_cmp(&pos[*b].0));
        for (k, i) in l.into_iter().enumerate() {
            num[i] = k + 1;
        }
    }
    // Légende en ligne, coupée selon la largeur.
    let leg_t = (c.fs * 0.95).max(9.0);
    let porteurs = p.individus.iter().any(|i| i.etat == Etat::Porteur);
    let entrees = if porteurs { 4 } else { 3 };
    let mut leg = Vec::new();
    let bas = ys.last().copied().unwrap_or(y0) + r + ft + 22.0;
    let (mut lx, mut ly) = (c.pad, bas);
    for e in 0..entrees {
        let lw = leg_t * 1.6 + larg(LEGENDE_ARBRE[e], leg_t) + leg_t * 1.6;
        if lx + lw > w - c.pad && lx > c.pad {
            lx = c.pad;
            ly += leg_t * 1.9;
        }
        leg.push((lx, ly, e));
        lx += lw;
    }
    let h = ly + leg_t * 0.8 + c.pad;
    GeoArbre {
        c,
        pos,
        gen,
        num,
        ys,
        r,
        ft,
        leg,
        leg_t,
        h,
    }
}

const LEGENDE_ARBRE: [&str; 4] = [
    "Homme sain",
    "Femme saine",
    "Atteint(e)",
    "Porteur(se) sain(e)",
];

fn symbole(x: f32, y: f32, r: f32, sexe: Sexe, etat: Etat) -> String {
    let fill = if etat == Etat::Atteint {
        ENCRE
    } else {
        "#FFFFFF"
    };
    let mut s = match sexe {
        Sexe::Homme => rect(x - r, y - r, 2.0 * r, 2.0 * r, 1.5, fill, ENCRE, 1.6),
        Sexe::Femme => format!(
            r#"<circle cx="{x:.2}" cy="{y:.2}" r="{r:.2}" fill="{fill}" stroke="{ENCRE}" stroke-width="1.6"/>"#
        ),
    };
    if etat == Etat::Porteur {
        s += &format!(
            r#"<circle cx="{x:.2}" cy="{y:.2}" r="{:.2}" fill="{ENCRE}"/>"#,
            (r * 0.32).max(1.8)
        );
    }
    s
}

fn individu_sous(geo: &GeoArbre, x: f32, y: f32) -> Option<usize> {
    let m = geo.r + 4.0;
    geo.pos
        .iter()
        .position(|&(px, py)| (x - px).abs() <= m && (y - py).abs() <= m)
}

fn svg_arbre(p: &Props, w: f32, h: f32) -> String {
    let geo = geo_arbre(p, w);
    let c = &geo.c;
    let n = geo.pos.len();
    let r = geo.r;
    let mut s = carte(w, h);
    s += &titre_svg(c.pad, c.pad + c.ft, c.ft, titre_de(p));
    if n == 0 {
        s += &texte(
            c.pad,
            c.haut + c.fs * 2.0,
            c.fs,
            ENCRE2,
            "start",
            false,
            "Ajoute des individus dans le panneau.",
        );
        return s;
    }
    for (g, y) in geo.ys.iter().enumerate() {
        s += &texte(
            c.pad,
            y + c.fs * 0.35,
            c.fs * 1.05,
            ENCRE2,
            "start",
            true,
            ROMAINS.get(g).copied().unwrap_or("?"),
        );
    }
    // Unions et descendance.
    for (k, u) in p.unions.iter().enumerate() {
        if u.a >= n || u.b >= n || u.a == u.b {
            continue;
        }
        let (a, b) = (geo.pos[u.a], geo.pos[u.b]);
        let (xg, xd) = if a.0 <= b.0 { (a, b) } else { (b, a) };
        if (xg.1 - xd.1).abs() < 0.5 {
            s += &ligne(xg.0 + r, xg.1, xd.0 - r, xd.1, ENCRE, 1.6);
        } else {
            s += &format!(
                r#"<path d="M{:.2} {:.2} L{:.2} {:.2}" fill="none" stroke="{ENCRE}" stroke-width="1.6" stroke-dasharray="4 3"/>"#,
                xg.0, xg.1, xd.0, xd.1
            );
        }
        let enfants: Vec<usize> = (0..n)
            .filter(|&i| p.individus[i].parents == Some(k) && i != u.a && i != u.b)
            .collect();
        if enfants.is_empty() {
            continue;
        }
        let mx = (a.0 + b.0) * 0.5;
        let my = a.1.max(b.1);
        let ye = enfants
            .iter()
            .map(|&i| geo.pos[i].1)
            .fold(f32::INFINITY, f32::min);
        let ysib = ye - r - (ye - r - my).max(0.0) * 0.34;
        s += &ligne(mx, my, mx, ysib, ENCRE, 1.6);
        let xmin = enfants.iter().map(|&i| geo.pos[i].0).fold(mx, f32::min);
        let xmax = enfants.iter().map(|&i| geo.pos[i].0).fold(mx, f32::max);
        s += &ligne(xmin, ysib, xmax, ysib, ENCRE, 1.6);
        for &i in &enfants {
            let (x, y) = geo.pos[i];
            s += &ligne(x, ysib, x, y - r, ENCRE, 1.6);
        }
    }
    for i in 0..n {
        let (x, y) = geo.pos[i];
        let ind = &p.individus[i];
        s += &symbole(x, y, r, ind.sexe, ind.etat);
        s += &texte(
            x,
            y + r + geo.ft + 2.0,
            geo.ft,
            ENCRE2,
            "middle",
            false,
            &geo.num[i].to_string(),
        );
    }
    // Légende.
    let t = geo.leg_t;
    for &(lx, ly, e) in &geo.leg {
        let rr = t * 0.55;
        let (sexe, etat) = match e {
            0 => (Sexe::Homme, Etat::Sain),
            1 => (Sexe::Femme, Etat::Sain),
            2 => (Sexe::Homme, Etat::Atteint),
            _ => (Sexe::Femme, Etat::Porteur),
        };
        s += &symbole(lx + rr, ly - t * 0.35, rr, sexe, etat);
        s += &texte(
            lx + t * 1.6,
            ly,
            t,
            ENCRE2,
            "start",
            false,
            LEGENDE_ARBRE[e],
        );
    }
    s
}

const ROMAINS: [&str; 10] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];

/// Nom d'un individu : « II-3 ».
fn nom_individu(geo: &GeoArbre, i: usize) -> String {
    format!(
        "{}-{}",
        ROMAINS
            .get(geo.gen.get(i).copied().unwrap_or(0))
            .copied()
            .unwrap_or("?"),
        geo.num.get(i).copied().unwrap_or(0)
    )
}

/// Retire un individu en renumérotant unions et filiations.
fn retirer_individu(p: &mut Props, i: usize) {
    if i >= p.individus.len() {
        return;
    }
    p.individus.remove(i);
    let mut garde = Vec::new();
    let mut nouvel = vec![None; p.unions.len()];
    for (k, u) in p.unions.iter().enumerate() {
        if u.a != i && u.b != i {
            nouvel[k] = Some(garde.len());
            let f = |x: usize| if x > i { x - 1 } else { x };
            garde.push(Union {
                a: f(u.a),
                b: f(u.b),
            });
        }
    }
    p.unions = garde;
    for ind in &mut p.individus {
        ind.parents = ind.parents.and_then(|k| nouvel.get(k).copied().flatten());
    }
}

fn retirer_union(p: &mut Props, k: usize) {
    if k >= p.unions.len() {
        return;
    }
    p.unions.remove(k);
    for ind in &mut p.individus {
        ind.parents = match ind.parents {
            Some(x) if x == k => None,
            Some(x) if x > k => Some(x - 1),
            o => o,
        };
    }
}

// ─────────────────────────────── Caryotype ───────────────────────────────

/// Taille des chromosomes 1 à 22, X et Y (en millions de paires de bases, GRCh38 arrondi).
const TAILLES: [f32; 24] = [
    248.0, 242.0, 198.0, 190.0, 181.0, 171.0, 159.0, 145.0, 138.0, 134.0, 135.0, 133.0, 114.0,
    107.0, 102.0, 90.0, 83.0, 80.0, 59.0, 64.0, 47.0, 51.0, 156.0, 57.0,
];
/// Position du centromère (part du bras court p).
const CENTRO: [f32; 24] = [
    0.50, 0.39, 0.46, 0.26, 0.27, 0.36, 0.38, 0.31, 0.33, 0.30, 0.39, 0.27, 0.14, 0.15, 0.16, 0.41,
    0.30, 0.22, 0.45, 0.44, 0.22, 0.24, 0.39, 0.19,
];
/// Disposition classique : groupes A-B, C, D-E, F-G et chromosomes sexuels (indice 22).
const RANGEES: [&[usize]; 4] = [
    &[0, 1, 2, 3, 4],
    &[5, 6, 7, 8, 9, 10, 11],
    &[12, 13, 14, 15, 16, 17],
    &[18, 19, 20, 21, 22],
];
/// Formules sexuelles parcourues au clic sur la 23ᵉ paire : (X, Y).
const SEXUELS: [(u8, u8); 6] = [(1, 1), (2, 0), (1, 0), (2, 1), (3, 0), (1, 2)];

fn copies(p: &Props, i: usize) -> u8 {
    p.autosomes.get(i).copied().unwrap_or(2).min(4)
}

/// Formule chromosomique : « 46,XY », « 47,XX,+21 », « 45,X ».
pub fn formule(p: &Props) -> String {
    let (x, y) = (p.x.min(4), p.y.min(3));
    let total: u32 = (0..22).map(|i| copies(p, i) as u32).sum::<u32>() + x as u32 + y as u32;
    let mut s = format!("{total},");
    for _ in 0..x {
        s.push('X');
    }
    for _ in 0..y {
        s.push('Y');
    }
    if x + y == 0 {
        s.push('—');
    }
    for i in 0..22 {
        let n = copies(p, i) as i32;
        for _ in 2..n {
            s += &format!(",+{}", i + 1);
        }
        for _ in n..2 {
            s += &format!(",-{}", i + 1);
        }
    }
    s
}

/// Diagnostic en clair.
pub fn diagnostic(p: &Props) -> String {
    let (x, y) = (p.x.min(4), p.y.min(3));
    let mut parts = Vec::new();
    for i in 0..22 {
        let n = copies(p, i);
        let num = i + 1;
        let nom = match (n, num) {
            (3, 21) => "trisomie 21 (syndrome de Down)".to_string(),
            (3, 18) => "trisomie 18 (syndrome d'Edwards)".to_string(),
            (3, 13) => "trisomie 13 (syndrome de Patau)".to_string(),
            (3, _) => format!("trisomie {num}"),
            (4, _) => format!("tétrasomie {num}"),
            (1, _) => format!("monosomie {num}"),
            (0, _) => format!("nullisomie {num}"),
            _ => continue,
        };
        parts.push(nom);
    }
    let sexe_txt = match (x, y) {
        (1, 1) | (2, 0) => None,
        (1, 0) => Some("syndrome de Turner (monosomie X)".to_string()),
        (2, 1) => Some("syndrome de Klinefelter (XXY)".to_string()),
        (3, 0) => Some("triple X (trisomie X)".to_string()),
        (1, 2) => Some("syndrome XYY".to_string()),
        (0, _) => Some("aucun chromosome X : non viable".to_string()),
        _ => Some("anomalie du nombre de chromosomes sexuels".to_string()),
    };
    parts.extend(sexe_txt);
    let sexe = if y > 0 { "masculin" } else { "féminin" };
    if parts.is_empty() {
        format!("Caryotype normal, sexe {sexe} : 22 paires d'autosomes et une paire de chromosomes sexuels.")
    } else {
        let mut t = parts.join(" et ");
        if let Some(c) = t.chars().next() {
            t = c.to_uppercase().collect::<String>() + &t[c.len_utf8()..];
        }
        format!("{t}, sexe {sexe}.")
    }
}

struct Emplacement {
    /// 0..21 : autosome ; 22 : chromosomes sexuels.
    paire: usize,
    x: f32,
    w: f32,
    haut: f32,
    base: f32,
}

struct GeoCaryo {
    c: Cadre,
    emp: Vec<Emplacement>,
    k: f32,
    cw: f32,
    ftn: f32,
    form_y: f32,
    diag: Vec<String>,
    h: f32,
}

fn geo_caryo(p: &Props, w: f32) -> GeoCaryo {
    let c = cadre(w);
    let slot = (w - 2.0 * c.pad) / 7.0;
    let h1 = (w * 0.16).clamp(34.0, 140.0);
    let k = h1 / TAILLES[0];
    let cw = (slot * 0.15).clamp(3.0, 11.0);
    let ftn = (slot * 0.2).clamp(8.0, 12.0);
    let mut emp = Vec::new();
    let mut y = c.haut + 6.0;
    for r in RANGEES {
        let max = r
            .iter()
            .map(|&i| if i == 22 { TAILLES[22] } else { TAILLES[i] })
            .fold(0.0, f32::max);
        let hr = max * k;
        let x0 = (w - slot * r.len() as f32) * 0.5;
        for (j, &i) in r.iter().enumerate() {
            emp.push(Emplacement {
                paire: i,
                x: x0 + slot * j as f32,
                w: slot,
                haut: y,
                base: y + hr,
            });
        }
        y += hr + ftn * 1.6 + 10.0;
    }
    let diag = couper(&diagnostic(p), c.fs, w - 2.0 * c.pad);
    let form_y = y + c.fs * 0.6;
    let h = form_y + c.fs * 1.3 + diag.len() as f32 * c.fs * 1.5 + c.pad;
    GeoCaryo {
        c,
        emp,
        k,
        cw,
        ftn,
        form_y,
        diag,
        h,
    }
}

/// Un chromosome métaphasique : deux chromatides réunies au centromère, avec ses bandes.
fn chromosome(
    s: &mut String,
    cx: f32,
    bas: f32,
    num: usize,
    k: f32,
    cw: f32,
    bandes: bool,
    couleur: &str,
) {
    let lg = TAILLES[num] * k;
    let top = bas - lg;
    let cen = top + lg * CENTRO[num];
    let rx = cw * 0.5;
    let pince = (cw * 0.18).max(0.8);
    // Bras p et q.
    for (y0, y1) in [(top, cen - pince), (cen + pince, bas)] {
        if y1 - y0 < 0.5 {
            continue;
        }
        *s += &format!(
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{couleur}" stroke="{ENCRE2}" stroke-width="0.6"/>"#,
            cx - cw * 0.5,
            y0,
            cw,
            y1 - y0,
            rx.min((y1 - y0) * 0.5)
        );
        if bandes {
            // Bandes sombres pseudo-aléatoires mais fixes pour chaque chromosome.
            let mut graine =
                (num as u32 + 1).wrapping_mul(2654435761) ^ ((y0 - top > 0.1) as u32 * 0x9E37);
            let n = ((y1 - y0) / (cw * 0.85)).floor().clamp(0.0, 22.0) as usize;
            for b in 0..n {
                graine = graine.wrapping_mul(1103515245).wrapping_add(12345);
                if (graine >> 16) % 5 < 2 {
                    continue;
                }
                let f = (b as f32 + 0.5) / n as f32;
                let ep = (cw * (0.3 + ((graine >> 8) % 5) as f32 * 0.12))
                    .min((y1 - y0) / n as f32 * 0.8);
                let yb = y0 + rx * 0.6 + f * (y1 - y0 - rx * 1.2) - ep * 0.5;
                *s += &format!(
                    r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="#4A3F38" fill-opacity="0.7"/>"##,
                    cx - cw * 0.5 + 0.5,
                    yb,
                    (cw - 1.0).max(0.5),
                    ep.max(0.4)
                );
            }
        }
    }
    // Centromère.
    *s += &format!(
        r#"<ellipse cx="{cx:.2}" cy="{cen:.2}" rx="{:.2}" ry="{:.2}" fill="{ENCRE2}"/>"#,
        cw * 0.32,
        pince * 1.2
    );
}

fn emplacement_sous(geo: &GeoCaryo, x: f32, y: f32) -> Option<usize> {
    geo.emp.iter().position(|e| {
        x >= e.x && x <= e.x + e.w && y >= e.haut - 4.0 && y <= e.base + geo.ftn * 1.6
    })
}

fn svg_caryotype(p: &Props, w: f32, h: f32) -> String {
    let geo = geo_caryo(p, w);
    let c = &geo.c;
    let mut s = carte(w, h);
    s += &titre_svg(c.pad, c.pad + c.ft, c.ft, titre_de(p));
    let (x, y) = (p.x.min(4), p.y.min(3));
    let sexe_normal = matches!((x, y), (1, 1) | (2, 0));
    for e in &geo.emp {
        let (liste, anormal): (Vec<usize>, bool) = if e.paire == 22 {
            let mut l = vec![22; x as usize];
            l.extend(std::iter::repeat_n(23, y as usize));
            (l, !sexe_normal)
        } else {
            let n = copies(p, e.paire);
            (vec![e.paire; n as usize], n != 2)
        };
        if anormal {
            s += &format!(
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="6" fill="{ORANGE}" fill-opacity="0.12" stroke="{ORANGE}" stroke-width="1"/>"#,
                e.x + 2.0,
                e.haut - 4.0,
                e.w - 4.0,
                e.base - e.haut + geo.ftn * 1.6 + 2.0
            );
        }
        let ecart = geo.cw * 1.45;
        let total = liste.len().saturating_sub(1) as f32 * ecart;
        let cx0 = e.x + e.w * 0.5 - total * 0.5;
        for (j, &num) in liste.iter().enumerate() {
            let couleur = if num == 23 {
                "#E4ECF5"
            } else if num == 22 {
                "#F7E6EA"
            } else {
                "#F1EADF"
            };
            chromosome(
                &mut s,
                cx0 + j as f32 * ecart,
                e.base,
                num,
                geo.k,
                geo.cw,
                p.bandes,
                couleur,
            );
        }
        let etiquette = if e.paire == 22 {
            let mut t = String::new();
            for _ in 0..x {
                t.push('X');
            }
            for _ in 0..y {
                t.push('Y');
            }
            if t.is_empty() {
                "—".into()
            } else {
                t
            }
        } else {
            (e.paire + 1).to_string()
        };
        let col = if anormal { ORANGE } else { ENCRE2 };
        s += &texte(
            e.x + e.w * 0.5,
            e.base + geo.ftn * 1.25,
            geo.ftn,
            col,
            "middle",
            anormal,
            &etiquette,
        );
    }
    s += &format!(
        r#"<text x="{:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{ENCRE2}">Formule chromosomique : <tspan font-weight="bold" fill="{ENCRE}">{}</tspan></text>"#,
        c.pad,
        geo.form_y + c.fs,
        c.fs * 1.05,
        esc(&formule(p))
    );
    for (i, l) in geo.diag.iter().enumerate() {
        s += &texte(
            c.pad,
            geo.form_y + c.fs * 2.4 + i as f32 * c.fs * 1.5,
            c.fs,
            ENCRE2,
            "start",
            false,
            l,
        );
    }
    s
}

// ─────────────────────────────── De l'ADN à la protéine ───────────────────────────────

/// Les nucléotides d'un texte (A, C, G, T ; U lu comme T), en majuscules.
pub fn nettoyer(s: &str) -> Vec<u8> {
    s.chars()
        .filter_map(|c| match c.to_ascii_uppercase() {
            'A' => Some(b'A'),
            'C' => Some(b'C'),
            'G' => Some(b'G'),
            'T' | 'U' => Some(b'T'),
            _ => None,
        })
        .take(MAX_NT)
        .collect()
}

pub fn complement(b: u8) -> u8 {
    match b {
        b'A' => b'T',
        b'T' => b'A',
        b'C' => b'G',
        b'G' => b'C',
        b'U' => b'A',
        x => x,
    }
}

/// L'ARNm (avec U) à partir du brin saisi.
pub fn arnm(adn: &[u8], brin: Brin) -> Vec<u8> {
    adn.iter()
        .map(|&b| {
            let b = if brin == Brin::Transcrit {
                complement(b)
            } else {
                b
            };
            if b == b'T' {
                b'U'
            } else {
                b
            }
        })
        .collect()
}

/// Code génétique standard, ordre U C A G pour chaque position (« * » = codon stop).
const CODE: &[u8; 64] = b"FFLLSSSSYY**CC*WLLLLPPPPHHQQRRRRIIIMTTTTNNKKSSRRVVVVAAAADDEEGGGG";

/// Acide aminé (code à une lettre, « * » pour stop) d'un codon d'ARN.
pub fn traduire_codon(c: &[u8]) -> Option<char> {
    if c.len() != 3 {
        return None;
    }
    let idx = |b: u8| match b {
        b'U' | b'T' => Some(0),
        b'C' => Some(1),
        b'A' => Some(2),
        b'G' => Some(3),
        _ => None,
    };
    let i = idx(c[0])? * 16 + idx(c[1])? * 4 + idx(c[2])?;
    Some(CODE[i] as char)
}

/// Abréviation à trois lettres.
pub fn trois_lettres(a: char) -> &'static str {
    match a {
        'A' => "Ala",
        'R' => "Arg",
        'N' => "Asn",
        'D' => "Asp",
        'C' => "Cys",
        'Q' => "Gln",
        'E' => "Glu",
        'G' => "Gly",
        'H' => "His",
        'I' => "Ile",
        'L' => "Leu",
        'K' => "Lys",
        'M' => "Met",
        'F' => "Phe",
        'P' => "Pro",
        'S' => "Ser",
        'T' => "Thr",
        'W' => "Trp",
        'Y' => "Tyr",
        'V' => "Val",
        '*' => "Stop",
        _ => "?",
    }
}

/// Protéine lue depuis le premier nucléotide jusqu'au premier codon stop (exclu).
pub fn proteine(arn: &[u8]) -> (Vec<char>, bool) {
    let mut p = Vec::new();
    for c in arn.chunks(3) {
        match traduire_codon(c) {
            Some('*') => return (p, true),
            Some(a) => p.push(a),
            None => break,
        }
    }
    (p, false)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effet {
    Aucune,
    Silencieuse,
    FauxSens,
    NonSens,
    Decalage,
    /// Délétion ou insertion d'un multiple de 3 nucléotides : cadre conservé.
    CadreConserve,
}

pub struct Comparaison {
    pub effet: Effet,
    pub texte: String,
    /// Positions (dans la séquence mutée) à surligner.
    pub surligne: Vec<usize>,
    /// Positions de la séquence d'origine supprimées.
    pub supprimes: Vec<usize>,
}

fn liste_aa(p: &[char]) -> String {
    p.iter()
        .map(|&a| trois_lettres(a))
        .collect::<Vec<_>>()
        .join("-")
}

pub fn comparer(orig: &[u8], mutant: &[u8], brin: Brin) -> Comparaison {
    let (po, so) = proteine(&arnm(orig, brin));
    let (pm, sm) = proteine(&arnm(mutant, brin));
    let pluriel = |n: usize| if n > 1 { "s" } else { "" };
    if orig == mutant {
        return Comparaison {
            effet: Effet::Aucune,
            texte: "Séquence mutée identique : aucune mutation.".into(),
            surligne: Vec::new(),
            supprimes: Vec::new(),
        };
    }
    let premier = orig
        .iter()
        .zip(mutant)
        .position(|(a, b)| a != b)
        .unwrap_or(orig.len().min(mutant.len()));
    if orig.len() == mutant.len() {
        let pos: Vec<usize> = (0..orig.len()).filter(|&i| orig[i] != mutant[i]).collect();
        let quoi = if pos.len() == 1 {
            let i = pos[0];
            format!(
                "Substitution du nucléotide n° {} ({} remplacé par {})",
                i + 1,
                orig[i] as char,
                mutant[i] as char
            )
        } else {
            format!("{} substitutions", pos.len())
        };
        let (effet, detail) = if po == pm && so == sm {
            let aa = po.get(pos[0] / 3).map(|&a| trois_lettres(a)).unwrap_or("—");
            (Effet::Silencieuse, format!("mutation silencieuse : le nouveau codon code toujours {aa}, la protéine est inchangée."))
        } else if pm.len() < po.len() && sm && po[..pm.len()] == pm[..] {
            (Effet::NonSens, format!("mutation non-sens : un codon stop apparaît, la protéine est raccourcie ({} acide{} aminé{} au lieu de {}).", pm.len(), pluriel(pm.len()), pluriel(pm.len()), po.len()))
        } else {
            let k = po
                .iter()
                .zip(&pm)
                .position(|(a, b)| a != b)
                .unwrap_or(po.len().min(pm.len()));
            let vers = pm.get(k).map(|&a| trois_lettres(a)).unwrap_or("Stop");
            match po.get(k) {
                Some(&a) => (
                    Effet::FauxSens,
                    format!(
                        "mutation faux-sens : l'acide aminé n° {} {} est remplacé par {vers}.",
                        k + 1,
                        trois_lettres(a)
                    ),
                ),
                None => (
                    Effet::FauxSens,
                    format!(
                        "le codon stop est remplacé par un codon {vers} : la protéine s'allonge."
                    ),
                ),
            }
        };
        return Comparaison {
            effet,
            texte: format!("{quoi} : {detail}"),
            surligne: pos,
            supprimes: Vec::new(),
        };
    }
    let d = orig.len() as isize - mutant.len() as isize;
    let n = d.unsigned_abs();
    let quoi = if d > 0 {
        if n == 1 {
            format!("Délétion du nucléotide n° {}", premier + 1)
        } else {
            format!("Délétion de {n} nucléotides")
        }
    } else if n == 1 {
        format!("Insertion d'un nucléotide en position {}", premier + 1)
    } else {
        format!("Insertion de {n} nucléotides")
    };
    let supprimes = if d > 0 {
        (premier..premier + n).filter(|&i| i < orig.len()).collect()
    } else {
        Vec::new()
    };
    let surligne = if d > 0 {
        Vec::new()
    } else {
        (premier..premier + n)
            .filter(|&i| i < mutant.len())
            .collect()
    };
    let (effet, detail) = if n % 3 != 0 {
        let stop = if sm && pm.len() < po.len() {
            " Un codon stop prématuré raccourcit la protéine."
        } else {
            ""
        };
        (
            Effet::Decalage,
            format!("décalage du cadre de lecture : tous les codons suivants changent.{stop}"),
        )
    } else if pm.len() < po.len().saturating_sub(n / 3) && sm {
        (
            Effet::NonSens,
            format!(
                "un codon stop apparaît : protéine raccourcie ({} acide{} aminé{}).",
                pm.len(),
                pluriel(pm.len()),
                pluriel(pm.len())
            ),
        )
    } else {
        let k = n / 3;
        let sens = if d > 0 { "en moins" } else { "en plus" };
        (
            Effet::CadreConserve,
            format!(
                "le cadre de lecture est conservé, {k} acide{} aminé{} {sens}.",
                pluriel(k),
                pluriel(k)
            ),
        )
    };
    Comparaison {
        effet,
        texte: format!("{quoi} : {detail}"),
        surligne,
        supprimes,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LigneAdn {
    Donne,
    Compl,
    Arn,
    Prot,
    Mut,
    MutArn,
    MutProt,
}

struct GeoAdn {
    c: Cadre,
    lignes: Vec<LigneAdn>,
    long: bool,
    x0: f32,
    cw: f32,
    cg: f32,
    cpr: usize,
    lh: f32,
    tn: f32,
    y0: f32,
    bloc_h: f32,
    nblocs: usize,
    texte_y: f32,
    texte: Vec<String>,
    h: f32,
}

fn geo_adn(p: &Props, w: f32) -> GeoAdn {
    let c = cadre(w);
    let orig = nettoyer(&p.adn);
    let mutant = nettoyer(&p.mutant);
    let a_mutant = !p.mutant.trim().is_empty();
    let mut lignes = vec![LigneAdn::Donne];
    if p.complementaire {
        lignes.push(LigneAdn::Compl);
    }
    lignes.extend([LigneAdn::Arn, LigneAdn::Prot]);
    if a_mutant {
        lignes.extend([LigneAdn::Mut, LigneAdn::MutArn, LigneAdn::MutProt]);
    }
    let long = w >= 620.0;
    let tn = (w * 0.022).clamp(9.0, 15.0);
    let lw = if long {
        larg("ADN, brin non transcrit", c.fs * 0.85) * 1.12 + c.fs
    } else {
        larg("Prot. mut.", c.fs * 0.8) * 1.14 + c.fs * 0.6
    };
    let marque = tn * 1.3;
    let x0 = c.pad + lw + marque;
    let cw = tn * 0.98;
    let cg = cw * 0.65;
    let dispo = w - x0 - c.pad - marque;
    let cpr_max = ((dispo + cg) / (3.0 * cw + cg)).floor().max(1.0) as usize;
    let n = orig.len().max(mutant.len()).max(1);
    let ncod = n.div_ceil(3);
    let nblocs = ncod.div_ceil(cpr_max).max(1);
    // Codons répartis équitablement entre les blocs.
    let cpr = ncod.div_ceil(nblocs).max(1);
    let lh = tn * 1.75;
    let bloc_h = lignes.len() as f32 * lh + if a_mutant { lh * 0.4 } else { 0.0 } + tn * 1.1;
    let y0 = c.haut + 4.0;
    let texte_y = y0 + nblocs as f32 * bloc_h;
    let msg = if orig.is_empty() {
        "Saisis une séquence d'ADN dans le panneau (A, T, C, G).".to_string()
    } else if a_mutant {
        comparer(&orig, &mutant, p.brin).texte
    } else {
        "Clique sur un nucléotide du brin d'ADN pour le muter : l'effet sur la protéine s'affiche en direct.".to_string()
    };
    let texte = couper(&msg, c.fs, w - 2.0 * c.pad);
    let h = texte_y + texte.len() as f32 * c.fs * 1.5 + c.pad;
    GeoAdn {
        c,
        lignes,
        long,
        x0,
        cw,
        cg,
        cpr,
        lh,
        tn,
        y0,
        bloc_h,
        nblocs,
        texte_y,
        texte,
        h,
    }
}

impl GeoAdn {
    /// Centre horizontal et bloc du nucléotide `i`.
    fn nt(&self, i: usize) -> (f32, usize) {
        let codon = i / 3;
        let col = codon % self.cpr;
        let bloc = codon / self.cpr;
        (
            self.x0
                + col as f32 * (3.0 * self.cw + self.cg)
                + (i % 3) as f32 * self.cw
                + self.cw * 0.5,
            bloc,
        )
    }
    /// Ligne de base d'une ligne dans un bloc.
    fn y(&self, bloc: usize, l: LigneAdn) -> f32 {
        let k = self.lignes.iter().position(|&x| x == l).unwrap_or(0);
        let sep = if matches!(l, LigneAdn::Mut | LigneAdn::MutArn | LigneAdn::MutProt) {
            self.lh * 0.4
        } else {
            0.0
        };
        self.y0 + bloc as f32 * self.bloc_h + k as f32 * self.lh + sep + self.tn
    }
    /// Nucléotide sous le pointeur, sur le brin saisi ou le brin muté.
    fn sous(&self, x: f32, y: f32, n_orig: usize, n_mut: usize) -> Option<(LigneAdn, usize)> {
        for (l, n) in [(LigneAdn::Donne, n_orig), (LigneAdn::Mut, n_mut)] {
            if !self.lignes.contains(&l) {
                continue;
            }
            for i in 0..n {
                let (cx, b) = self.nt(i);
                let yb = self.y(b, l);
                if (x - cx).abs() <= self.cw * 0.5
                    && y <= yb + self.tn * 0.3
                    && y >= yb - self.tn * 1.1
                {
                    return Some((l, i));
                }
            }
        }
        None
    }
}

fn couleur_nt(b: u8) -> &'static str {
    match b {
        b'A' => VERT,
        b'T' | b'U' => ROUGE,
        b'G' => "#C98A10",
        b'C' => CIEL,
        _ => ENCRE2,
    }
}

/// Libellé (long ou court) et orientation à gauche d'une ligne.
fn libelle_ligne(l: LigneAdn, brin: Brin, long: bool) -> (&'static str, &'static str) {
    let t = brin == Brin::Transcrit;
    const NT: (&str, &str, &str) = ("ADN, brin non transcrit", "ADN n.t.", "5'");
    const TR: (&str, &str, &str) = ("ADN, brin transcrit", "ADN t.", "3'");
    let (lg, ct, o) = match l {
        LigneAdn::Donne => {
            if t {
                TR
            } else {
                NT
            }
        }
        LigneAdn::Compl => {
            if t {
                NT
            } else {
                TR
            }
        }
        LigneAdn::Arn => ("ARN messager", "ARNm", "5'"),
        LigneAdn::Prot => ("Protéine", "Prot.", ""),
        LigneAdn::Mut => ("ADN muté", "ADN mut.", if t { "3'" } else { "5'" }),
        LigneAdn::MutArn => ("ARNm muté", "ARNm mut.", "5'"),
        LigneAdn::MutProt => ("Protéine mutée", "Prot. mut.", ""),
    };
    (if long { lg } else { ct }, o)
}

fn svg_adn(p: &Props, w: f32, h: f32) -> String {
    let geo = geo_adn(p, w);
    let c = &geo.c;
    let mut s = carte(w, h);
    s += &titre_svg(c.pad, c.pad + c.ft, c.ft, titre_de(p));
    let orig = nettoyer(&p.adn);
    let mutant = nettoyer(&p.mutant);
    let a_mutant = !p.mutant.trim().is_empty();
    let arn = arnm(&orig, p.brin);
    let arn_m = arnm(&mutant, p.brin);
    let cmp = a_mutant.then(|| comparer(&orig, &mutant, p.brin));
    let tn = geo.tn;
    let ta = tn * 0.78;
    // Une ligne de nucléotides.
    let ligne_nt = |s: &mut String,
                    seq: &[u8],
                    l: LigneAdn,
                    grise_apres: Option<usize>,
                    marques: &[usize],
                    barres: &[usize]| {
        for (i, &b) in seq.iter().enumerate() {
            let (x, bloc) = geo.nt(i);
            let y = geo.y(bloc, l);
            if marques.contains(&i) {
                *s += &format!(
                    r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="2.5" fill="{ROUGE}" fill-opacity="0.16" stroke="{ROUGE}" stroke-width="1"/>"#,
                    x - geo.cw * 0.5,
                    y - tn * 0.95,
                    geo.cw,
                    tn * 1.25
                );
            }
            let col = if grise_apres.is_some_and(|g| i >= g) {
                TRAIT
            } else {
                couleur_nt(b)
            };
            *s += &texte(x, y, tn, col, "middle", true, &(b as char).to_string());
            if barres.contains(&i) {
                *s += &ligne(
                    x - geo.cw * 0.45,
                    y - tn * 0.35,
                    x + geo.cw * 0.45,
                    y - tn * 0.35,
                    ROUGE,
                    1.6,
                );
            }
        }
    };
    // Une ligne de protéine : acides aminés centrés sous leurs codons.
    let ligne_aa = |s: &mut String, arn: &[u8], l: LigneAdn, autre: Option<&[u8]>| {
        let mut fini_ = false;
        for (k, cod) in arn.chunks(3).enumerate() {
            if fini_ || cod.len() < 3 {
                break;
            }
            let Some(a) = traduire_codon(cod) else { break };
            let (x1, bloc) = geo.nt(k * 3 + 1);
            let y = geo.y(bloc, l);
            let diff =
                autre.is_some_and(|o| o.chunks(3).nth(k).and_then(traduire_codon) != Some(a));
            let (fond, bord, enc) = match a {
                '*' => ("#FDECEC", ROUGE, ROUGE),
                'M' => ("#EAF5E5", VERT, ENCRE),
                _ if diff => ("#FDECEC", ROUGE, ROUGE),
                _ => ("#F4F1EC", TRAIT, ENCRE),
            };
            let lw = 3.0 * geo.cw - 2.0;
            *s += &rect(
                x1 - lw * 0.5,
                y - ta * 1.05,
                lw,
                ta * 1.5,
                ta * 0.75,
                fond,
                bord,
                1.0,
            );
            *s += &texte(x1, y - ta * 0.05, ta, enc, "middle", true, trois_lettres(a));
            if a == '*' {
                fini_ = true;
            }
        }
    };
    let stop_idx = |arn: &[u8]| {
        arn.chunks(3)
            .position(|c| traduire_codon(c) == Some('*'))
            .map(|k| k * 3 + 3)
    };

    for l in geo.lignes.clone() {
        // Libellés et orientations, une fois par bloc.
        let (lib, ori) = libelle_ligne(l, p.brin, geo.long);
        for b in 0..geo.nblocs {
            let y = geo.y(b, l);
            let fl = c.fs * if geo.long { 0.85 } else { 0.8 };
            let col = if matches!(l, LigneAdn::Mut | LigneAdn::MutArn | LigneAdn::MutProt) {
                ROUGE
            } else {
                ENCRE2
            };
            s += &texte(c.pad, y - tn * 0.1, fl, col, "start", true, lib);
            if !ori.is_empty() {
                let fin = if ori == "5'" { "3'" } else { "5'" };
                if b == 0 {
                    s += &texte(
                        geo.x0 - geo.cw * 0.6,
                        y - tn * 0.1,
                        tn * 0.7,
                        ENCRE2,
                        "end",
                        false,
                        ori,
                    );
                }
                let seq_len = match l {
                    LigneAdn::Mut | LigneAdn::MutArn => mutant.len(),
                    _ => orig.len(),
                };
                if seq_len > 0 && geo.nt(seq_len - 1).1 == b {
                    let (xl, _) = geo.nt(seq_len - 1);
                    s += &texte(
                        xl + geo.cw * 0.9,
                        y - tn * 0.1,
                        tn * 0.7,
                        ENCRE2,
                        "start",
                        false,
                        fin,
                    );
                }
            }
        }
        let rien: &[usize] = &[];
        match l {
            LigneAdn::Donne => ligne_nt(
                &mut s,
                &orig,
                l,
                None,
                rien,
                cmp.as_ref().map(|c| c.supprimes.as_slice()).unwrap_or(rien),
            ),
            LigneAdn::Compl => {
                let cpl: Vec<u8> = orig.iter().map(|&b| complement(b)).collect();
                ligne_nt(&mut s, &cpl, l, None, rien, rien)
            }
            LigneAdn::Arn => ligne_nt(&mut s, &arn, l, stop_idx(&arn), rien, rien),
            LigneAdn::Prot => ligne_aa(&mut s, &arn, l, None),
            LigneAdn::Mut => ligne_nt(
                &mut s,
                &mutant,
                l,
                None,
                cmp.as_ref().map(|c| c.surligne.as_slice()).unwrap_or(rien),
                rien,
            ),
            LigneAdn::MutArn => ligne_nt(&mut s, &arn_m, l, stop_idx(&arn_m), rien, rien),
            LigneAdn::MutProt => ligne_aa(&mut s, &arn_m, l, Some(&arn)),
        }
    }
    // Séparation entre séquence d'origine et séquence mutée.
    if a_mutant {
        for b in 0..geo.nblocs {
            let y = geo.y(b, LigneAdn::Mut) - geo.tn * 1.25 - geo.lh * 0.2;
            s += &format!(
                r#"<line x1="{:.2}" y1="{y:.2}" x2="{:.2}" y2="{y:.2}" stroke="{TRAIT}" stroke-width="1" stroke-dasharray="3 3"/>"#,
                c.pad,
                w - c.pad
            );
        }
    }
    let col = match cmp.as_ref().map(|c| c.effet) {
        Some(Effet::Silencieuse) => VERT,
        Some(Effet::FauxSens) | Some(Effet::CadreConserve) => ORANGE,
        Some(Effet::NonSens) | Some(Effet::Decalage) => ROUGE,
        _ => ENCRE2,
    };
    for (i, l) in geo.texte.iter().enumerate() {
        s += &texte(
            c.pad,
            geo.texte_y + c.fs + i as f32 * c.fs * 1.5,
            c.fs,
            col,
            "start",
            cmp.is_some(),
            l,
        );
    }
    s
}

/// Mute le nucléotide `i` de la séquence mutée (créée depuis l'origine si besoin).
fn muter(p: &mut Props, i: usize) -> bool {
    if p.mutant.trim().is_empty() {
        p.mutant = String::from_utf8(nettoyer(&p.adn)).unwrap_or_default();
    }
    let mut m = nettoyer(&p.mutant);
    if i >= m.len() {
        return false;
    }
    if p.clic_deletion {
        m.remove(i);
    } else {
        m[i] = match m[i] {
            b'A' => b'T',
            b'T' => b'G',
            b'G' => b'C',
            _ => b'A',
        };
    }
    p.mutant = String::from_utf8(m).unwrap_or_default();
    if p.mutant.is_empty() {
        p.mutant = "-".into();
    }
    true
}

// ─────────────────────────────── Contrat ───────────────────────────────

fn titre_de(p: &Props) -> &str {
    if p.titre.trim().is_empty() {
        p.vue.titre()
    } else {
        p.titre.trim()
    }
}

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let (w, h) = (sain(w, 400.0), sain(h, 300.0));
    match p.vue {
        Vue::Echiquier => svg_echiquier(p, w, h),
        Vue::Arbre => svg_arbre(p, w, h),
        Vue::Caryotype => svg_caryotype(p, w, h),
        Vue::Adn => svg_adn(p, w, h),
    }
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let w = sain(w, 400.0);
    let h = match p.vue {
        Vue::Echiquier => geo_echiquier(p, &croiser(p), w).h,
        Vue::Arbre => geo_arbre(p, w).h,
        Vue::Caryotype => geo_caryo(p, w).h,
        Vue::Adn => geo_adn(p, w).h,
    };
    sain(h, w * 0.6)
}

impl Vivant for Props {
    fn cliquer(&mut self, x: f32, y: f32, w: f32, _h: f32) -> bool {
        let w = sain(w, 400.0);
        match self.vue {
            Vue::Echiquier => {
                if !self.a_completer {
                    return false;
                }
                let cr = croiser(self);
                let n = cr.as_ref().map(|c| c.cases.len()).unwrap_or(0);
                let geo = geo_echiquier(self, &cr, w);
                let Some(i) = case_sous(&geo, x, y) else {
                    return false;
                };
                if self.revelees.len() < n {
                    self.revelees.resize(n, false);
                }
                self.revelees[i] = !self.revelees[i];
                true
            }
            Vue::Arbre => {
                let geo = geo_arbre(self, w);
                let Some(i) = individu_sous(&geo, x, y) else {
                    return false;
                };
                let ind = &mut self.individus[i];
                ind.etat = ind.etat.suivant();
                true
            }
            Vue::Caryotype => {
                let geo = geo_caryo(self, w);
                let Some(k) = emplacement_sous(&geo, x, y) else {
                    return false;
                };
                let paire = geo.emp[k].paire;
                if paire == 22 {
                    let i = SEXUELS
                        .iter()
                        .position(|&s| s == (self.x, self.y))
                        .map(|i| (i + 1) % SEXUELS.len())
                        .unwrap_or(0);
                    (self.x, self.y) = SEXUELS[i];
                } else {
                    if self.autosomes.len() < 22 {
                        self.autosomes.resize(22, 2);
                    }
                    self.autosomes[paire] = match self.autosomes[paire] {
                        2 => 3,
                        3 => 1,
                        _ => 2,
                    };
                }
                true
            }
            Vue::Adn => {
                let geo = geo_adn(self, w);
                let n_o = nettoyer(&self.adn).len();
                let n_m = nettoyer(&self.mutant).len();
                match geo.sous(x, y, n_o, n_m) {
                    Some((_, i)) => muter(self, i),
                    None => false,
                }
            }
        }
    }

    fn survol(&self, x: f32, y: f32, w: f32, _h: f32) -> Option<String> {
        let w = sain(w, 400.0);
        match self.vue {
            Vue::Echiquier => {
                let cr = croiser(self);
                let geo = geo_echiquier(self, &cr, w);
                let i = case_sous(&geo, x, y)?;
                let cr = cr.ok()?;
                let (g, ph) = cr.cases.get(i)?;
                if self.a_completer && !self.revelees.get(i).copied().unwrap_or(false) {
                    Some("Cliquer pour révéler la case".into())
                } else if self.a_completer {
                    Some(format!(
                        "{g} : phénotype {} (cliquer pour cacher)",
                        cr.phenotypes[*ph].notation
                    ))
                } else {
                    Some(format!("{g} : phénotype {}", cr.phenotypes[*ph].notation))
                }
            }
            Vue::Arbre => {
                let geo = geo_arbre(self, w);
                let i = individu_sous(&geo, x, y)?;
                let ind = &self.individus[i];
                Some(format!(
                    "{} : {} (cliquer pour changer)",
                    nom_individu(&geo, i),
                    ind.etat.libelle(ind.sexe)
                ))
            }
            Vue::Caryotype => {
                let geo = geo_caryo(self, w);
                let k = emplacement_sous(&geo, x, y)?;
                let paire = geo.emp[k].paire;
                if paire == 22 {
                    Some(
                        "Chromosomes sexuels : cliquer pour changer (XY, XX, X, XXY, XXX, XYY)"
                            .into(),
                    )
                } else {
                    Some(format!(
                        "Paire n° {} : {} chromosome(s), cliquer pour en ajouter ou en retirer",
                        paire + 1,
                        copies(self, paire)
                    ))
                }
            }
            Vue::Adn => {
                let geo = geo_adn(self, w);
                let (_, i) = geo.sous(
                    x,
                    y,
                    nettoyer(&self.adn).len(),
                    nettoyer(&self.mutant).len(),
                )?;
                let quoi = if self.clic_deletion {
                    "supprimer"
                } else {
                    "muter (A → T → G → C)"
                };
                Some(format!("Nucléotide n° {} : cliquer pour le {quoi}", i + 1))
            }
        }
    }
}

// ─────────────────────────────── Panneau ───────────────────────────────

pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Vue");
    ui.horizontal_wrapped(|ui| {
        for v in Vue::TOUTES {
            if chip(ui, v.libelle(), p.vue == v).clicked() && p.vue != v {
                p.vue = v;
                ch = true;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label("Titre");
        ch |= ui
            .add(
                egui::TextEdit::singleline(&mut p.titre)
                    .hint_text(p.vue.titre())
                    .desired_width(190.0),
            )
            .changed();
    });
    match p.vue {
        Vue::Echiquier => ch |= panneau_echiquier(ui, p),
        Vue::Arbre => ch |= panneau_arbre(ui, p),
        Vue::Caryotype => ch |= panneau_caryotype(ui, p),
        Vue::Adn => ch |= panneau_adn(ui, p),
    }
    ch
}

fn panneau_echiquier(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Parents");
    ui.horizontal(|ui| {
        ui.label("Parent 1");
        ch |= ui
            .add(egui::TextEdit::singleline(&mut p.parent1).desired_width(70.0))
            .changed();
        ui.label("Parent 2");
        ch |= ui
            .add(egui::TextEdit::singleline(&mut p.parent2).desired_width(70.0))
            .changed();
    });
    ui.label(
        egui::RichText::new("Ex. : Aa, AaBb (gènes indépendants). Majuscule = allèle dominant.")
            .size(11.0)
            .weak(),
    );
    if let Err(e) = croiser(p) {
        ui.colored_label(egui::Color32::from_rgb(0xD9, 0x3A, 0x3F), e);
    }
    section(ui, "Dominance");
    ui.horizontal(|ui| {
        for (d, l) in [
            (Dominance::Complete, "Complète"),
            (Dominance::Codominance, "Codominance"),
        ] {
            if chip(ui, l, p.dominance == d).clicked() && p.dominance != d {
                p.dominance = d;
                ch = true;
            }
        }
    });
    section(ui, "Phénotypes");
    let ngenes = lire_genotype(&p.parent1).map(|g| g.len()).unwrap_or(1);
    if p.noms.len() < ngenes {
        p.noms.resize(ngenes, NomsGene::default());
    }
    let lettres: Vec<char> = lire_genotype(&p.parent1)
        .map(|g| g.iter().map(|x| x[0]).collect())
        .unwrap_or_default();
    let dom = p.dominance;
    for (i, n) in p.noms.iter_mut().enumerate().take(ngenes) {
        let l = lettres.get(i).copied().unwrap_or('A');
        let lm = l.to_lowercase().next().unwrap_or(l);
        ui.horizontal(|ui| {
            ui.label(format!("[{l}]"));
            ch |= ui
                .add(
                    egui::TextEdit::singleline(&mut n.dominant)
                        .hint_text("dominant")
                        .desired_width(200.0),
                )
                .changed();
        });
        if dom == Dominance::Codominance {
            ui.horizontal(|ui| {
                ui.label(format!("[{l}{lm}]"));
                ch |= ui
                    .add(
                        egui::TextEdit::singleline(&mut n.heterozygote)
                            .hint_text("hétérozygote")
                            .desired_width(200.0),
                    )
                    .changed();
            });
        }
        ui.horizontal(|ui| {
            ui.label(format!("[{lm}]"));
            ch |= ui
                .add(
                    egui::TextEdit::singleline(&mut n.recessif)
                        .hint_text("récessif")
                        .desired_width(200.0),
                )
                .changed();
        });
    }
    section(ui, "Révision");
    if toggle(
        ui,
        &mut p.a_completer,
        "Échiquier à compléter (clic sur une case)",
    )
    .changed()
    {
        ch = true;
    }
    if p.a_completer {
        let n = croiser(p).map(|c| c.cases.len()).unwrap_or(0);
        ui.horizontal(|ui| {
            if ui.button("Tout révéler").clicked() {
                p.revelees = vec![true; n];
                ch = true;
            }
            if ui.button("Tout cacher").clicked() {
                p.revelees = vec![false; n];
                ch = true;
            }
        });
    }
    ch
}

fn panneau_arbre(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    let geo = geo_arbre(p, 600.0);
    let noms: Vec<String> = (0..p.individus.len())
        .map(|i| {
            if i < geo.pos.len() {
                nom_individu(&geo, i)
            } else {
                format!("n° {}", i + 1)
            }
        })
        .collect();
    let nom_union = |u: &Union| {
        format!(
            "{} × {}",
            noms.get(u.a).cloned().unwrap_or("?".into()),
            noms.get(u.b).cloned().unwrap_or("?".into())
        )
    };
    let unions_txt: Vec<String> = p.unions.iter().map(nom_union).collect();
    section(ui, "Individus");
    ui.label(
        egui::RichText::new("Clic sur un individu de la fiche : sain → atteint → porteur.")
            .size(11.0)
            .weak(),
    );
    let mut retirer = None;
    for (i, ind) in p.individus.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(&noms[i]).strong())
                .on_hover_text("Génération et numéro");
            for (s, l) in [(Sexe::Homme, "H"), (Sexe::Femme, "F")] {
                if chip(ui, l, ind.sexe == s).clicked() && ind.sexe != s {
                    ind.sexe = s;
                    ch = true;
                }
            }
            egui::ComboBox::from_id_salt(("gen-etat", i))
                .width(70.0)
                .selected_text(ind.etat.libelle(ind.sexe))
                .show_ui(ui, |ui| {
                    for e in [Etat::Sain, Etat::Atteint, Etat::Porteur] {
                        if ui
                            .selectable_label(ind.etat == e, e.libelle(ind.sexe))
                            .clicked()
                            && ind.etat != e
                        {
                            ind.etat = e;
                            ch = true;
                        }
                    }
                });
            let txt = ind
                .parents
                .and_then(|k| unions_txt.get(k).cloned())
                .unwrap_or("sans parents".into());
            egui::ComboBox::from_id_salt(("gen-par", i))
                .width(80.0)
                .selected_text(txt)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(ind.parents.is_none(), "sans parents")
                        .clicked()
                        && ind.parents.is_some()
                    {
                        ind.parents = None;
                        ch = true;
                    }
                    for (k, t) in unions_txt.iter().enumerate() {
                        if ui
                            .selectable_label(ind.parents == Some(k), format!("enfant de {t}"))
                            .clicked()
                            && ind.parents != Some(k)
                        {
                            ind.parents = Some(k);
                            ch = true;
                        }
                    }
                });
            if ui.small_button("✕").on_hover_text("Retirer").clicked() {
                retirer = Some(i);
            }
        });
    }
    if let Some(i) = retirer {
        retirer_individu(p, i);
        ch = true;
    }
    ui.horizontal(|ui| {
        if p.individus.len() < MAX_INDIVIDUS {
            if ui.button("+ Homme").clicked() {
                p.individus.push(ind(Sexe::Homme, Etat::Sain, None));
                ch = true;
            }
            if ui.button("+ Femme").clicked() {
                p.individus.push(ind(Sexe::Femme, Etat::Sain, None));
                ch = true;
            }
        }
    });
    section(ui, "Unions");
    let mut retirer_u = None;
    let n = p.individus.len();
    for (k, u) in p.unions.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            for (cote, v) in [(0, &mut u.a), (1, &mut u.b)] {
                egui::ComboBox::from_id_salt(("gen-union", k, cote))
                    .width(60.0)
                    .selected_text(noms.get(*v).cloned().unwrap_or("?".into()))
                    .show_ui(ui, |ui| {
                        for (i, nm) in noms.iter().enumerate() {
                            if ui.selectable_label(*v == i, nm).clicked() && *v != i {
                                *v = i;
                                ch = true;
                            }
                        }
                    });
                if cote == 0 {
                    ui.label("×");
                }
            }
            if ui
                .small_button("✕")
                .on_hover_text("Retirer l'union")
                .clicked()
            {
                retirer_u = Some(k);
            }
        });
    }
    if let Some(k) = retirer_u {
        retirer_union(p, k);
        ch = true;
    }
    if n >= 2 && ui.button("+ Union").clicked() {
        p.unions.push(Union { a: n - 2, b: n - 1 });
        ch = true;
    }
    section(ui, "Modèles");
    ui.horizontal_wrapped(|ui| {
        for (l, f) in [
            (
                "Récessive",
                arbre_recessif as fn() -> (Vec<Individu>, Vec<Union>),
            ),
            ("Dominante", arbre_dominant),
            ("Liée à l'X", arbre_lie_x),
        ] {
            if ui.button(l).clicked() {
                (p.individus, p.unions) = f();
                ch = true;
            }
        }
    });
    ch
}

fn panneau_caryotype(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Caryotype");
    ui.label(
        egui::RichText::new(
            "Clic sur une paire de la fiche pour ajouter ou retirer un chromosome.",
        )
        .size(11.0)
        .weak(),
    );
    ui.horizontal_wrapped(|ui| {
        let cas: [(&str, Option<usize>, (u8, u8)); 7] = [
            ("Homme", None, (1, 1)),
            ("Femme", None, (2, 0)),
            ("Trisomie 21", Some(20), (p.x, p.y)),
            ("Trisomie 13", Some(12), (p.x, p.y)),
            ("Trisomie 18", Some(17), (p.x, p.y)),
            ("Turner 45,X", None, (1, 0)),
            ("Klinefelter 47,XXY", None, (2, 1)),
        ];
        for (l, tri, sx) in cas {
            if ui.button(l).clicked() {
                p.autosomes = vec![2; 22];
                if let Some(t) = tri {
                    p.autosomes[t] = 3;
                }
                (p.x, p.y) = match tri {
                    Some(_) if matches!((p.x, p.y), (1, 1) | (2, 0)) => (p.x, p.y),
                    Some(_) => (1, 1),
                    None => sx,
                };
                ch = true;
            }
        }
    });
    ui.label(format!("Formule : {}", formule(p)));
    section(ui, "Affichage");
    ch |= toggle(ui, &mut p.bandes, "Bandes des chromosomes").changed();
    ch
}

fn panneau_adn(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Séquence d'ADN");
    ch |= ui
        .add(
            egui::TextEdit::multiline(&mut p.adn)
                .desired_rows(2)
                .desired_width(260.0)
                .hint_text("ATGGTGCAC…"),
        )
        .changed();
    ui.horizontal(|ui| {
        for (b, l) in [
            (Brin::NonTranscrit, "Brin non transcrit"),
            (Brin::Transcrit, "Brin transcrit"),
        ] {
            if chip(ui, l, p.brin == b).clicked() && p.brin != b {
                p.brin = b;
                ch = true;
            }
        }
    });
    ui.label(
        egui::RichText::new(format!(
            "{} nucléotides, lecture à partir du premier.",
            nettoyer(&p.adn).len()
        ))
        .size(11.0)
        .weak(),
    );
    ch |= toggle(ui, &mut p.complementaire, "Montrer le brin complémentaire").changed();
    section(ui, "Mutation");
    ch |= ui
        .add(
            egui::TextEdit::multiline(&mut p.mutant)
                .desired_rows(2)
                .desired_width(260.0)
                .hint_text("Séquence mutée (vide : aucune)"),
        )
        .changed();
    ch |= toggle(
        ui,
        &mut p.clic_deletion,
        "Le clic supprime le nucléotide (délétion)",
    )
    .changed();
    ui.horizontal(|ui| {
        if ui.button("Partir de l'origine").clicked() {
            p.mutant = String::from_utf8(nettoyer(&p.adn)).unwrap_or_default();
            ch = true;
        }
        if ui.button("Sans mutation").clicked() {
            p.mutant.clear();
            ch = true;
        }
    });
    ch
}

// ─────────────────────────────── Exemples ───────────────────────────────

pub fn exemples() -> Vec<Exemple<Props>> {
    let base = Props::default();
    let mut v = Vec::new();
    v.push(exemple(
        "Monohybridisme de Mendel",
        "Aa × Aa : 3/4 de graines lisses, 1/4 de ridées",
        Props {
            noms: vec![noms("graines lisses", "graines ridées", "")],
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Croisement test",
        "Aa × aa : 1/2 – 1/2, l'échiquier à compléter",
        Props {
            parent2: "aa".into(),
            a_completer: true,
            noms: vec![noms("graines lisses", "graines ridées", "")],
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Dihybridisme",
        "AaBb × AaBb : 9/16 – 3/16 – 3/16 – 1/16",
        Props {
            parent1: "AaBb".into(),
            parent2: "AaBb".into(),
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Codominance",
        "Robe des bovins : rouge × blanche donne des veaux rouans",
        Props {
            titre: "Codominance : robe des bovins".into(),
            parent1: "Rr".into(),
            parent2: "Rr".into(),
            dominance: Dominance::Codominance,
            noms: vec![noms("rouge", "blanche", "rouanne")],
            ..base.clone()
        },
    ));
    let (i, u) = arbre_recessif();
    v.push(exemple(
        "Arbre : maladie récessive",
        "Mucoviscidose : des parents sains ont un enfant atteint",
        Props {
            vue: Vue::Arbre,
            titre: "Transmission de la mucoviscidose".into(),
            individus: i,
            unions: u,
            ..base.clone()
        },
    ));
    let (i, u) = arbre_dominant();
    v.push(exemple(
        "Arbre : maladie dominante",
        "Chaque personne atteinte a un parent atteint",
        Props {
            vue: Vue::Arbre,
            individus: i,
            unions: u,
            ..base.clone()
        },
    ));
    let (i, u) = arbre_lie_x();
    v.push(exemple(
        "Arbre : hémophilie",
        "Maladie liée au chromosome X, mères porteuses",
        Props {
            vue: Vue::Arbre,
            titre: "Transmission de l'hémophilie".into(),
            individus: i,
            unions: u,
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Caryotype d'un homme",
        "46,XY : 22 paires d'autosomes + XY",
        Props {
            vue: Vue::Caryotype,
            ..base.clone()
        },
    ));
    let mut t21 = vec![2; 22];
    t21[20] = 3;
    v.push(exemple(
        "Trisomie 21",
        "47,XX,+21 : trois chromosomes 21",
        Props {
            vue: Vue::Caryotype,
            autosomes: t21,
            x: 2,
            y: 0,
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Syndrome de Turner",
        "45,X : un seul chromosome X",
        Props {
            vue: Vue::Caryotype,
            x: 1,
            y: 0,
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Syndrome de Klinefelter",
        "47,XXY",
        Props {
            vue: Vue::Caryotype,
            x: 2,
            y: 1,
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Drépanocytose",
        "Gène de la bêta-globine : GAG devient GTG, Glu remplacé par Val (faux-sens)",
        Props {
            vue: Vue::Adn,
            mutant: "ATGGTGCACCTGACTCCTGTGGAGAAG".into(),
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Mutation silencieuse",
        "Le code génétique est redondant : même acide aminé",
        Props {
            vue: Vue::Adn,
            adn: "ATGGGGAAACTTTGA".into(),
            mutant: "ATGGGAAAACTTTGA".into(),
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Mutation non-sens",
        "AAG devient TAG : codon stop prématuré",
        Props {
            vue: Vue::Adn,
            adn: "ATGGCTAAGCTTGGATGA".into(),
            mutant: "ATGGCTTAGCTTGGATGA".into(),
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Délétion : décalage du cadre",
        "Un nucléotide en moins décale toute la lecture",
        Props {
            vue: Vue::Adn,
            adn: "ATGGCTAAGCTTGGACCATGA".into(),
            mutant: "ATGGCAAGCTTGGACCATGA".into(),
            ..base.clone()
        },
    ));
    v.push(exemple(
        "Brin transcrit",
        "L'ARNm est complémentaire du brin transcrit",
        Props {
            vue: Vue::Adn,
            adn: "TACCACGTGGACTGAGGA".into(),
            brin: Brin::Transcrit,
            ..base
        },
    ));
    v
}

// ─────────────────────────────── Tests ───────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_genetique() {
        assert_eq!(traduire_codon(b"AUG"), Some('M'));
        assert_eq!(trois_lettres(traduire_codon(b"AUG").unwrap()), "Met");
        for stop in [b"UAA", b"UAG", b"UGA"] {
            assert_eq!(traduire_codon(stop), Some('*'));
        }
        assert_eq!(trois_lettres(traduire_codon(b"UUU").unwrap()), "Phe");
        assert_eq!(trois_lettres(traduire_codon(b"GGG").unwrap()), "Gly");
        assert_eq!(trois_lettres(traduire_codon(b"UGG").unwrap()), "Trp");
        assert_eq!(trois_lettres(traduire_codon(b"GAG").unwrap()), "Glu");
        assert_eq!(trois_lettres(traduire_codon(b"GUG").unwrap()), "Val");
        assert_eq!(trois_lettres(traduire_codon(b"CAC").unwrap()), "His");
        assert_eq!(trois_lettres(traduire_codon(b"AAG").unwrap()), "Lys");
        // 61 codons sens, 3 stops, 20 acides aminés.
        assert_eq!(CODE.iter().filter(|&&c| c == b'*').count(), 3);
        let mut aa: Vec<u8> = CODE.iter().copied().filter(|&c| c != b'*').collect();
        aa.sort();
        aa.dedup();
        assert_eq!(aa.len(), 20);
        assert_eq!(CODE.iter().filter(|&&c| c == b'L').count(), 6);
        assert_eq!(CODE.iter().filter(|&&c| c == b'M').count(), 1);
    }

    #[test]
    fn complementarite_et_transcription() {
        let adn = nettoyer("atg gtg cac");
        assert_eq!(adn, b"ATGGTGCAC");
        let c: Vec<u8> = adn.iter().map(|&b| complement(b)).collect();
        assert_eq!(c, b"TACCACGTG");
        assert_eq!(arnm(&adn, Brin::NonTranscrit), b"AUGGUGCAC");
        assert_eq!(arnm(&c, Brin::Transcrit), b"AUGGUGCAC");
        let (p, stop) = proteine(&arnm(
            &nettoyer("ATGGTGCACCTGACTCCTGAGGAGAAGTAA"),
            Brin::NonTranscrit,
        ));
        assert_eq!(liste_aa(&p), "Met-Val-His-Leu-Thr-Pro-Glu-Glu-Lys");
        assert!(stop);
    }

    #[test]
    fn effets_des_mutations() {
        let o = nettoyer("ATGGTGCACCTGACTCCTGAGGAGAAG");
        let m = nettoyer("ATGGTGCACCTGACTCCTGTGGAGAAG");
        let c = comparer(&o, &m, Brin::NonTranscrit);
        assert_eq!(c.effet, Effet::FauxSens);
        assert!(
            c.texte.contains("Glu") && c.texte.contains("Val"),
            "{}",
            c.texte
        );
        assert_eq!(c.surligne, vec![19]);
        assert_eq!(
            comparer(
                &nettoyer("ATGGGGAAA"),
                &nettoyer("ATGGGAAAA"),
                Brin::NonTranscrit
            )
            .effet,
            Effet::Silencieuse
        );
        assert_eq!(
            comparer(
                &nettoyer("ATGGCTAAGCTT"),
                &nettoyer("ATGGCTTAGCTT"),
                Brin::NonTranscrit
            )
            .effet,
            Effet::NonSens
        );
        assert_eq!(
            comparer(
                &nettoyer("ATGGCTAAGCTTGGA"),
                &nettoyer("ATGGCAAGCTTGGA"),
                Brin::NonTranscrit
            )
            .effet,
            Effet::Decalage
        );
        assert_eq!(
            comparer(
                &nettoyer("ATGGCTAAGCTTGGA"),
                &nettoyer("ATGAAGCTTGGA"),
                Brin::NonTranscrit
            )
            .effet,
            Effet::CadreConserve
        );
        assert_eq!(comparer(&o, &o, Brin::NonTranscrit).effet, Effet::Aucune);
    }

    #[test]
    fn proportions_mendeliennes() {
        let p = Props::default();
        let c = croiser(&p).unwrap();
        assert_eq!(c.gam1, vec![("A".to_string(), 1), ("a".to_string(), 1)]);
        assert_eq!(c.phenotypes.len(), 2);
        assert_eq!(c.proportion(0), "3/4");
        assert_eq!(c.proportion(1), "1/4");
        assert_eq!(c.phenotypes[0].notation, "[A]");
        let g: Vec<String> = c
            .genotypes
            .iter()
            .map(|(g, n)| format!("{} {g}", fraction(*n, c.total)))
            .collect();
        assert_eq!(g, vec!["1/4 AA", "1/2 Aa", "1/4 aa"]);

        let p = Props {
            parent1: "AaBb".into(),
            parent2: "aAbB".into(),
            ..Props::default()
        };
        let c = croiser(&p).unwrap();
        assert_eq!(c.gam1.len(), 4);
        assert_eq!(c.cases.len(), 16);
        let props: Vec<String> = (0..4).map(|i| c.proportion(i)).collect();
        assert_eq!(props, vec!["9/16", "3/16", "3/16", "1/16"]);
        assert_eq!(c.phenotypes[0].notation, "[AB]");
        assert_eq!(c.phenotypes[3].notation, "[ab]");
        assert_eq!(c.genotypes.len(), 9);

        let p = Props {
            parent2: "aa".into(),
            ..Props::default()
        };
        let c = croiser(&p).unwrap();
        assert_eq!(c.gam2.len(), 1);
        assert_eq!(
            (c.proportion(0), c.proportion(1)),
            ("1/2".into(), "1/2".into())
        );

        let p = Props {
            dominance: Dominance::Codominance,
            ..Props::default()
        };
        let c = croiser(&p).unwrap();
        let props: Vec<String> = (0..3).map(|i| c.proportion(i)).collect();
        assert_eq!(props, vec!["1/4", "1/2", "1/4"]);

        assert!(croiser(&Props {
            parent1: "Ab".into(),
            ..Props::default()
        })
        .is_err());
        assert!(croiser(&Props {
            parent1: "AaBb".into(),
            ..Props::default()
        })
        .is_err());
        assert!(croiser(&Props {
            parent1: "".into(),
            ..Props::default()
        })
        .is_err());
    }

    #[test]
    fn caryotypes() {
        let mut p = Props {
            vue: Vue::Caryotype,
            ..Props::default()
        };
        assert_eq!(formule(&p), "46,XY");
        p.autosomes[20] = 3;
        (p.x, p.y) = (2, 0);
        assert_eq!(formule(&p), "47,XX,+21");
        assert!(diagnostic(&p).contains("Down"));
        p.autosomes = vec![2; 22];
        (p.x, p.y) = (1, 0);
        assert_eq!(formule(&p), "45,X");
        assert!(diagnostic(&p).contains("Turner"));
        (p.x, p.y) = (2, 1);
        assert_eq!(formule(&p), "47,XXY");
        assert!(diagnostic(&p).contains("Klinefelter"));
        p.autosomes = Vec::new();
        assert_eq!(formule(&p), "47,XXY");
    }

    #[test]
    fn interactions() {
        let w = 520.0;
        // Échiquier à compléter : un clic révèle la case.
        let mut p = Props {
            a_completer: true,
            ..Props::default()
        };
        let cr = croiser(&p);
        let geo = geo_echiquier(&p, &cr, w);
        let (x, y) = (geo.gx + geo.cell * 2.5, geo.gy + geo.cell * 1.5);
        assert!(p.survol(x, y, w, 300.0).is_some());
        assert!(p.cliquer(x, y, w, 300.0));
        assert_eq!(p.revelees.get(1), Some(&true));
        assert!(!p.cliquer(1.0, 1.0, w, 300.0));

        // Arbre : sain → atteint → porteur → sain.
        let mut p = Props {
            vue: Vue::Arbre,
            ..Props::default()
        };
        let geo = geo_arbre(&p, w);
        let (x, y) = geo.pos[0];
        assert_eq!(p.individus[0].etat, Etat::Sain);
        assert!(p.cliquer(x, y, w, 300.0));
        assert_eq!(p.individus[0].etat, Etat::Atteint);
        p.cliquer(x, y, w, 300.0);
        assert_eq!(p.individus[0].etat, Etat::Porteur);
        assert!(p.survol(x, y, w, 300.0).unwrap().starts_with("I-1"));

        // Caryotype : la 21ᵉ paire passe à 3.
        let mut p = Props {
            vue: Vue::Caryotype,
            ..Props::default()
        };
        let geo = geo_caryo(&p, w);
        let e = geo.emp.iter().find(|e| e.paire == 20).unwrap();
        assert!(p.cliquer(e.x + e.w * 0.5, e.base - 2.0, w, 300.0));
        assert_eq!(formule(&p), "47,XY,+21");
        let e = geo.emp.iter().find(|e| e.paire == 22).unwrap();
        p.cliquer(e.x + e.w * 0.5, e.base - 2.0, w, 300.0);
        assert_eq!((p.x, p.y), (2, 0));

        // ADN : un clic sur le 20ᵉ nucléotide (A de GAG) le mute en T : Glu devient Val.
        let mut p = Props {
            vue: Vue::Adn,
            ..Props::default()
        };
        let geo = geo_adn(&p, w);
        let (x, b) = geo.nt(19);
        let y = geo.y(b, LigneAdn::Donne) - geo.tn * 0.4;
        assert!(p.cliquer(x, y, w, 300.0));
        assert_eq!(p.mutant, "ATGGTGCACCTGACTCCTGTGGAGAAG");
        assert_eq!(
            comparer(&nettoyer(&p.adn), &nettoyer(&p.mutant), p.brin).effet,
            Effet::FauxSens
        );
        // Mode délétion sur la ligne mutée.
        p.clic_deletion = true;
        let geo = geo_adn(&p, w);
        let (x, b) = geo.nt(4);
        assert!(p.cliquer(x, geo.y(b, LigneAdn::Mut) - geo.tn * 0.4, w, 300.0));
        assert_eq!(nettoyer(&p.mutant).len(), 26);
        assert_eq!(
            comparer(&nettoyer(&p.adn), &nettoyer(&p.mutant), p.brin).effet,
            Effet::Decalage
        );
    }

    #[test]
    fn dessins_valides() {
        let mut tous: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        for v in Vue::TOUTES {
            tous.push(Props {
                vue: v,
                ..Props::default()
            });
            tous.push(Props {
                vue: v,
                parent1: "".into(),
                individus: Vec::new(),
                unions: vec![uni(5, 9)],
                autosomes: vec![0, 9],
                x: 200,
                y: 200,
                adn: "".into(),
                mutant: "zz".into(),
                ..Props::default()
            });
            tous.push(Props {
                vue: v,
                parent1: "AaBb".into(),
                parent2: "AaBb".into(),
                dominance: Dominance::Codominance,
                a_completer: true,
                revelees: vec![true; 3],
                individus: (0..60)
                    .map(|i| {
                        ind(
                            if i % 2 == 0 { Sexe::Homme } else { Sexe::Femme },
                            Etat::Porteur,
                            Some(i % 7),
                        )
                    })
                    .collect(),
                unions: (0..8).map(|i| uni(i, i + 1)).collect(),
                adn: "ATG".repeat(80),
                mutant: "ATGC".repeat(70),
                titre: "Un titre <spécial> & \"long\"".into(),
                ..Props::default()
            });
        }
        for p in &tous {
            for w in [180.0, 320.0, 520.0, 900.0] {
                let h = hauteur(p, w);
                assert!(
                    h.is_finite() && h > 0.0 && h < 4000.0,
                    "hauteur {h} pour {:?}",
                    p.vue
                );
                verifier_svg(&svg(p, w, h), w, h);
                let _ = p.survol(w * 0.5, h * 0.5, w, h);
            }
            let mut q = p.clone();
            for k in 0..30 {
                q.cliquer(
                    k as f32 * 31.0 % 520.0,
                    k as f32 * 17.0 % 400.0,
                    520.0,
                    400.0,
                );
            }
            verifier_svg(
                &svg(&q, 520.0, hauteur(&q, 520.0)),
                520.0,
                hauteur(&q, 520.0),
            );
        }
        verifier_svg(&svg(&Props::default(), f32::NAN, -3.0), 400.0, 300.0);
    }

    #[test]
    fn retirer_renumerote() {
        let mut p = Props::default();
        let n = p.individus.len();
        retirer_individu(&mut p, 4);
        assert_eq!(p.individus.len(), n - 1);
        assert_eq!(p.unions.len(), 1);
        assert!(p
            .individus
            .iter()
            .all(|i| i.parents.is_none() || i.parents == Some(0)));
    }
}
