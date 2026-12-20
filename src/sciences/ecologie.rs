//! Écologie : réseaux et chaînes alimentaires, grands cycles de la matière (carbone, eau,
//! azote) et pyramides écologiques. On glisse les êtres vivants pour réorganiser le réseau,
//! on en retire un d'un clic pour voir qui en dépend, on clique un flux pour révéler son nom.

use super::*;
use crate::ui::widgets::{chip, section, toggle};

const MAX_ESPECES: usize = 40;

// ─────────────────────────────── Données ───────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Vue {
    #[default]
    Reseau,
    Cycle,
    Pyramide,
}

impl Vue {
    pub const TOUTES: [Vue; 3] = [Vue::Reseau, Vue::Cycle, Vue::Pyramide];
    pub fn libelle(self) -> &'static str {
        match self {
            Vue::Reseau => "Réseau alimentaire",
            Vue::Cycle => "Cycle de la matière",
            Vue::Pyramide => "Pyramide",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Niveau {
    #[default]
    Producteur,
    ConsommateurI,
    ConsommateurII,
    ConsommateurIII,
    Decomposeur,
}

impl Niveau {
    pub const TOUS: [Niveau; 5] = [
        Niveau::Producteur,
        Niveau::ConsommateurI,
        Niveau::ConsommateurII,
        Niveau::ConsommateurIII,
        Niveau::Decomposeur,
    ];
    pub fn libelle(self) -> &'static str {
        match self {
            Niveau::Producteur => "Producteurs",
            Niveau::ConsommateurI => "Consommateurs I",
            Niveau::ConsommateurII => "Consommateurs II",
            Niveau::ConsommateurIII => "Consommateurs III",
            Niveau::Decomposeur => "Décomposeurs",
        }
    }
    fn court(self) -> &'static str {
        match self {
            Niveau::Producteur => "producteur",
            Niveau::ConsommateurI => "consommateur I",
            Niveau::ConsommateurII => "consommateur II",
            Niveau::ConsommateurIII => "consommateur III",
            Niveau::Decomposeur => "décomposeur",
        }
    }
    pub fn couleur(self) -> &'static str {
        match self {
            Niveau::Producteur => VERT,
            Niveau::ConsommateurI => CIEL,
            Niveau::ConsommateurII => VIOLET,
            Niveau::ConsommateurIII => "#B0397A",
            Niveau::Decomposeur => "#8C6A4F",
        }
    }
    /// Rang d'affichage, de haut en bas.
    fn rang(self) -> usize {
        match self {
            Niveau::ConsommateurIII => 0,
            Niveau::ConsommateurII => 1,
            Niveau::ConsommateurI => 2,
            Niveau::Producteur => 3,
            Niveau::Decomposeur => 4,
        }
    }
}

/// Un être vivant du réseau.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Espece {
    pub nom: String,
    pub niveau: Niveau,
    /// Position choisie à la main (fractions de la largeur et de la hauteur) ; sinon automatique.
    pub pos: Option<[f32; 2]>,
    /// Retirée du milieu (barrée sur la fiche).
    pub retire: bool,
}

/// « `proie` est mangé par `mangeur` » : la flèche va du mangé vers le mangeur.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Relation {
    pub proie: usize,
    pub mangeur: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cycle {
    #[default]
    Carbone,
    Eau,
    Azote,
}

impl Cycle {
    pub const TOUS: [Cycle; 3] = [Cycle::Carbone, Cycle::Eau, Cycle::Azote];
    fn libelle(self) -> &'static str {
        match self {
            Cycle::Carbone => "Carbone",
            Cycle::Eau => "Eau",
            Cycle::Azote => "Azote",
        }
    }
    fn titre(self) -> &'static str {
        match self {
            Cycle::Carbone => "Le cycle du carbone",
            Cycle::Eau => "Le cycle de l'eau",
            Cycle::Azote => "Le cycle de l'azote",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypePyramide {
    #[default]
    Biomasse,
    Nombres,
    Energie,
}

impl TypePyramide {
    fn libelle(self) -> &'static str {
        match self {
            TypePyramide::Biomasse => "Biomasses",
            TypePyramide::Nombres => "Nombres",
            TypePyramide::Energie => "Énergie",
        }
    }
    fn titre(self) -> &'static str {
        match self {
            TypePyramide::Biomasse => "Pyramide des biomasses",
            TypePyramide::Nombres => "Pyramide des nombres",
            TypePyramide::Energie => "Pyramide des énergies",
        }
    }
}

/// Un étage de la pyramide (le premier est la base : les producteurs).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Etage {
    pub nom: String,
    pub valeur: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub vue: Vue,
    /// Titre affiché (vide : titre automatique).
    pub titre: String,
    // Réseau
    pub especes: Vec<Espece>,
    pub relations: Vec<Relation>,
    pub bandes: bool,
    // Cycle
    pub cycle: Cycle,
    /// Noms des flux cachés (un clic sur un flux le révèle).
    pub masquer: bool,
    pub reveles: Vec<bool>,
    // Pyramide
    pub pyramide: TypePyramide,
    pub etages: Vec<Etage>,
    pub unite: String,
    /// Largeurs en échelle logarithmique (valeurs très différentes).
    pub log: bool,
}

impl Default for Props {
    fn default() -> Self {
        let (especes, relations) = prairie();
        Props {
            vue: Vue::Reseau,
            titre: String::new(),
            especes,
            relations,
            bandes: true,
            cycle: Cycle::Carbone,
            masquer: false,
            reveles: Vec::new(),
            pyramide: TypePyramide::Biomasse,
            etages: etages(&[("Herbe", 10000.0), ("Lapins", 1000.0), ("Renards", 100.0)]),
            unite: "kg".into(),
            log: false,
        }
    }
}

fn etages(l: &[(&str, f32)]) -> Vec<Etage> {
    l.iter()
        .map(|(n, v)| Etage {
            nom: (*n).into(),
            valeur: *v,
        })
        .collect()
}

/// Construit un réseau à partir de noms : `(nom, niveau)` et `(mangé, mangeur)`.
fn reseau(e: &[(&str, Niveau)], r: &[(&str, &str)]) -> (Vec<Espece>, Vec<Relation>) {
    let especes: Vec<Espece> = e
        .iter()
        .map(|(n, niv)| Espece {
            nom: (*n).into(),
            niveau: *niv,
            pos: None,
            retire: false,
        })
        .collect();
    let idx = |n: &str| e.iter().position(|x| x.0 == n);
    let relations = r
        .iter()
        .filter_map(|(a, b)| {
            Some(Relation {
                proie: idx(a)?,
                mangeur: idx(b)?,
            })
        })
        .collect();
    (especes, relations)
}

use Niveau::{
    ConsommateurI as C1, ConsommateurII as C2, ConsommateurIII as C3, Decomposeur as Dec,
    Producteur as Prod,
};

fn prairie() -> (Vec<Espece>, Vec<Relation>) {
    reseau(
        &[
            ("Herbe", Prod),
            ("Trèfle", Prod),
            ("Criquet", C1),
            ("Lapin", C1),
            ("Escargot", C1),
            ("Lézard", C2),
            ("Hérisson", C2),
            ("Renard", C2),
            ("Buse", C3),
            ("Lombric", Dec),
        ],
        &[
            ("Herbe", "Criquet"),
            ("Herbe", "Lapin"),
            ("Trèfle", "Lapin"),
            ("Trèfle", "Escargot"),
            ("Criquet", "Lézard"),
            ("Escargot", "Hérisson"),
            ("Lapin", "Renard"),
            ("Lapin", "Buse"),
            ("Lézard", "Buse"),
            ("Herbe", "Lombric"),
        ],
    )
}

fn foret() -> (Vec<Espece>, Vec<Relation>) {
    reseau(
        &[
            ("Chêne", Prod),
            ("Ronce", Prod),
            ("Chenille", C1),
            ("Mulot", C1),
            ("Chevreuil", C1),
            ("Mésange", C2),
            ("Chouette", C2),
            ("Renard", C2),
            ("Épervier", C3),
            ("Champignons", Dec),
            ("Lombric", Dec),
        ],
        &[
            ("Chêne", "Chenille"),
            ("Chêne", "Mulot"),
            ("Ronce", "Mulot"),
            ("Ronce", "Chevreuil"),
            ("Chêne", "Chevreuil"),
            ("Chenille", "Mésange"),
            ("Mulot", "Chouette"),
            ("Mulot", "Renard"),
            ("Mésange", "Épervier"),
            ("Chêne", "Champignons"),
            ("Chêne", "Lombric"),
        ],
    )
}

fn mare() -> (Vec<Espece>, Vec<Relation>) {
    reseau(
        &[
            ("Algues", Prod),
            ("Lentilles d'eau", Prod),
            ("Daphnie", C1),
            ("Têtard", C1),
            ("Limnée", C1),
            ("Larve de libellule", C2),
            ("Épinoche", C2),
            ("Brochet", C3),
            ("Héron", C3),
        ],
        &[
            ("Algues", "Daphnie"),
            ("Algues", "Têtard"),
            ("Lentilles d'eau", "Limnée"),
            ("Daphnie", "Larve de libellule"),
            ("Daphnie", "Épinoche"),
            ("Têtard", "Larve de libellule"),
            ("Limnée", "Épinoche"),
            ("Larve de libellule", "Brochet"),
            ("Épinoche", "Brochet"),
            ("Épinoche", "Héron"),
        ],
    )
}

fn ocean() -> (Vec<Espece>, Vec<Relation>) {
    reseau(
        &[
            ("Phytoplancton", Prod),
            ("Zooplancton", C1),
            ("Krill", C1),
            ("Sardine", C2),
            ("Hareng", C2),
            ("Baleine bleue", C2),
            ("Thon", C3),
            ("Phoque", C3),
            ("Fou de Bassan", C3),
        ],
        &[
            ("Phytoplancton", "Zooplancton"),
            ("Phytoplancton", "Krill"),
            ("Zooplancton", "Sardine"),
            ("Zooplancton", "Hareng"),
            ("Krill", "Baleine bleue"),
            ("Krill", "Hareng"),
            ("Sardine", "Thon"),
            ("Hareng", "Thon"),
            ("Hareng", "Phoque"),
            ("Sardine", "Fou de Bassan"),
        ],
    )
}

fn chaine() -> (Vec<Espece>, Vec<Relation>) {
    reseau(
        &[
            ("Salade", Prod),
            ("Limace", C1),
            ("Grive", C2),
            ("Épervier", C3),
        ],
        &[
            ("Salade", "Limace"),
            ("Limace", "Grive"),
            ("Grive", "Épervier"),
        ],
    )
}

// ─────────────────────────────── Aides de dessin ───────────────────────────────

fn larg(s: &str, t: f32) -> f32 {
    s.chars().count() as f32 * t * 0.58
}

/// Largeur approchée d'un texte en gras.
fn larg_gras(s: &str, t: f32) -> f32 {
    s.chars().count() as f32 * t * 0.66
}

const JAUNE: &str = "#D4A20F";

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

fn titre_svg(x: f32, y: f32, t: f32, contenu: &str) -> String {
    format!(
        r#"<text x="{:.2}" y="{:.2}" font-family="{TITRES}" font-size="{:.2}" font-weight="bold" fill="{ENCRE}">{}</text>"#,
        fini(x),
        fini(y),
        sain(t, 14.0),
        esc(contenu)
    )
}

/// Texte avec exposants « ⁺ » et « ⁻ » (absents de la police) dessinés en `tspan`.
fn texte_chimie(
    x: f32,
    y: f32,
    t: f32,
    couleur: &str,
    ancre: &str,
    gras: bool,
    contenu: &str,
) -> String {
    if !contenu.contains(['⁺', '⁻']) {
        return texte(x, y, t, couleur, ancre, gras, contenu);
    }
    let t = sain(t, 12.0);
    let d = t * 0.38;
    let mut corps = String::new();
    let mut haut = false;
    for c in contenu.chars() {
        match c {
            '⁺' | '⁻' => {
                let s = if c == '⁺' { "+" } else { "-" };
                corps += &format!(
                    r#"<tspan dy="{:.2}" font-size="{:.2}">{s}</tspan>"#,
                    if haut { 0.0 } else { -d },
                    t * 0.68
                );
                haut = true;
            }
            _ => {
                if haut {
                    corps += &format!(
                        r#"<tspan dy="{d:.2}" font-size="{t:.2}">{}</tspan>"#,
                        esc(&c.to_string())
                    );
                    haut = false;
                } else {
                    corps += &esc(&c.to_string());
                }
            }
        }
    }
    format!(
        r#"<text x="{:.2}" y="{:.2}" font-family="{POLICE}" font-size="{t:.2}" fill="{couleur}" text-anchor="{ancre}"{}>{corps}</text>"#,
        fini(x),
        fini(y),
        if gras { r#" font-weight="bold""# } else { "" }
    )
}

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

/// Pointes de flèche (une par couleur), à taille fixe en pixels.
fn defs(taille: f32) -> String {
    let t = taille.clamp(5.0, 12.0);
    let mut s = String::from("<defs>");
    for (id, c) in [
        ("ecologie-fl", ENCRE2),
        ("ecologie-fl-o", ORANGE),
        ("ecologie-fl-x", TRAIT),
        ("ecologie-fl-b", CIEL),
    ] {
        s += &format!(
            r#"<marker id="{id}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="{t:.2}" markerHeight="{t:.2}" markerUnits="userSpaceOnUse" orient="auto"><path d="M0 0 L10 5 L0 10 z" fill="{c}"/></marker>"#
        );
    }
    s + "</defs>"
}

/// Point du bord d'un rectangle centré en (cx, cy), dans la direction (dx, dy).
fn bord(cx: f32, cy: f32, dw: f32, dh: f32, dx: f32, dy: f32) -> (f32, f32) {
    let tx = if dx.abs() > 1e-4 {
        dw / dx.abs()
    } else {
        f32::INFINITY
    };
    let ty = if dy.abs() > 1e-4 {
        dh / dy.abs()
    } else {
        f32::INFINITY
    };
    let t = tx.min(ty);
    if t.is_finite() {
        (cx + dx * t, cy + dy * t)
    } else {
        (cx, cy)
    }
}

fn dist_segment(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let l2 = vx * vx + vy * vy;
    let t = if l2 > 1e-6 {
        (((px - a.0) * vx + (py - a.1) * vy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (qx, qy) = (a.0 + vx * t, a.1 + vy * t);
    ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
}

// ─────────────────────────────── Réseau alimentaire ───────────────────────────────

/// Effet du retrait d'espèces sur les autres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Impact {
    Aucun,
    Retiree,
    /// Mange (directement ou non) une espèce retirée.
    Depend,
    /// N'a plus rien à manger.
    Privee,
    /// Proie d'une espèce retirée : pourrait proliférer.
    Liberee,
}

fn relations_valides(p: &Props) -> impl Iterator<Item = &Relation> {
    let n = p.especes.len().min(MAX_ESPECES);
    p.relations
        .iter()
        .filter(move |r| r.proie < n && r.mangeur < n && r.proie != r.mangeur)
}

pub fn impacts(p: &Props) -> Vec<Impact> {
    let n = p.especes.len().min(MAX_ESPECES);
    let mut out: Vec<Impact> = (0..n)
        .map(|i| {
            if p.especes[i].retire {
                Impact::Retiree
            } else {
                Impact::Aucun
            }
        })
        .collect();
    if !out.contains(&Impact::Retiree) {
        return out;
    }
    // Les mangeurs, de proche en proche.
    let mut change = true;
    while change {
        change = false;
        for r in relations_valides(p) {
            if matches!(out[r.proie], Impact::Retiree | Impact::Depend)
                && out[r.mangeur] == Impact::Aucun
            {
                out[r.mangeur] = Impact::Depend;
                change = true;
            }
        }
    }
    // Privées de nourriture : toutes leurs proies ont disparu.
    let mut perdu: Vec<bool> = out.iter().map(|&i| i == Impact::Retiree).collect();
    let mut change = true;
    while change {
        change = false;
        for i in 0..n {
            if perdu[i] || p.especes[i].niveau == Niveau::Producteur {
                continue;
            }
            let mut proies = relations_valides(p)
                .filter(|r| r.mangeur == i)
                .map(|r| r.proie)
                .peekable();
            if proies.peek().is_none() {
                continue;
            }
            if proies.all(|q| perdu[q]) {
                perdu[i] = true;
                out[i] = Impact::Privee;
                change = true;
            }
        }
    }
    for r in relations_valides(p) {
        if out[r.mangeur] == Impact::Retiree && out[r.proie] == Impact::Aucun {
            out[r.proie] = Impact::Liberee;
        }
    }
    out
}

struct Boite {
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    lignes: Vec<String>,
    tf: f32,
}

struct GeoReseau {
    c: Cadre,
    /// (niveau, haut, hauteur) de chaque étage montré.
    rangs: Vec<(Niveau, f32, f32)>,
    boites: Vec<Boite>,
    leg: Vec<(f32, f32, Option<Niveau>)>,
    note: Vec<String>,
    note_y: f32,
    h: f32,
}

/// Géométrie du réseau. `h_reel` : hauteur effective de l'élément (pour les positions libres).
fn geo_reseau(p: &Props, w: f32, h_reel: Option<f32>) -> GeoReseau {
    let c = cadre(w);
    let n = p.especes.len().min(MAX_ESPECES);
    let mut niveaux: Vec<Niveau> = p.especes.iter().take(n).map(|e| e.niveau).collect();
    niveaux.sort_by_key(|v| v.rang());
    niveaux.dedup();
    let rh = (w * 0.11).clamp(54.0, 84.0);
    let mut rangs = Vec::new();
    let mut y = c.haut;
    for &nv in &niveaux {
        rangs.push((nv, y, rh));
        y += rh;
    }
    // Légende : niveaux puis convention de la flèche.
    let lt = c.fs * 0.95;
    let mut leg = Vec::new();
    let (mut lx, mut ly) = (c.pad, y + lt * 1.8);
    let mut entrees: Vec<Option<Niveau>> = niveaux.iter().map(|&v| Some(v)).collect();
    entrees.push(None);
    for e in entrees {
        let txt = e.map(|v| v.libelle()).unwrap_or("est mangé par");
        let lw = lt * 2.4 + larg(txt, lt) + lt * 1.4;
        if lx + lw > w - c.pad && lx > c.pad {
            lx = c.pad;
            ly += lt * 1.8;
        }
        leg.push((lx, ly, e));
        lx += lw;
    }
    let imp = impacts(p);
    let note_txt = if imp.contains(&Impact::Retiree) {
        let mut t = String::from("Espèce retirée : en orange, celles qui en dépendent ;");
        if imp.contains(&Impact::Privee) {
            t += " en rouge, celles qui n'ont plus rien à manger ;";
        }
        if imp.contains(&Impact::Liberee) {
            t += " en jaune, ses proies, qui risquent de proliférer.";
        }
        t.trim_end_matches(';').trim().to_string()
    } else {
        String::new()
    };
    let note = if note_txt.is_empty() {
        Vec::new()
    } else {
        couper(&note_txt, c.fs, w - 2.0 * c.pad)
    };
    let note_y = ly + lt * 1.2;
    let h = note_y + note.len() as f32 * c.fs * 1.45 + c.pad;
    let h_pos = h_reel.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(h);

    // Boîtes.
    let bh = (c.fs * 2.3).clamp(20.0, 34.0);
    let dispo = w - 2.0 * c.pad;
    let mut boites = Vec::with_capacity(n);
    for i in 0..n {
        let e = &p.especes[i];
        let (rang, haut) = rangs
            .iter()
            .find(|r| r.0 == e.niveau)
            .map(|r| (r.0, r.1))
            .unwrap_or((e.niveau, c.haut));
        let membres: Vec<usize> = (0..n).filter(|&k| p.especes[k].niveau == rang).collect();
        let j = membres.iter().position(|&k| k == i).unwrap_or(0);
        let cellule = dispo / membres.len().max(1) as f32;
        let maxw = (cellule - 8.0).clamp(30.0, 170.0);
        let nom = if e.nom.trim().is_empty() {
            "?"
        } else {
            e.nom.trim()
        };
        let mut tf = c.fs;
        let mut lignes = vec![nom.to_string()];
        let marge = 20.0;
        if larg_gras(nom, tf) + marge > maxw {
            let l2 = couper(nom, tf * 1.14, maxw - marge);
            if l2.len() <= 2 && l2.iter().all(|l| larg_gras(l, tf) + marge <= maxw) {
                lignes = l2;
            } else {
                let plus = lignes
                    .iter()
                    .map(|l| l.chars().count())
                    .max()
                    .unwrap_or(1)
                    .max(1) as f32;
                tf = ((maxw - marge) / (plus * 0.66)).clamp(7.0, c.fs);
            }
        }
        let bw = (lignes.iter().map(|l| larg_gras(l, tf)).fold(0.0, f32::max) + marge)
            .clamp(30.0, maxw.max(30.0));
        let hb = if lignes.len() > 1 { bh + tf * 1.1 } else { bh };
        let (mut cx, mut cy) = (
            c.pad + cellule * (j as f32 + 0.5),
            haut + c.fs * 1.3 + (rh - c.fs * 1.3) * 0.5,
        );
        if let Some([fx, fy]) = e.pos {
            if fx.is_finite() && fy.is_finite() {
                cx = fx * w;
                cy = fy * h_pos;
            }
        }
        let cx = cx.clamp(bw * 0.5 + 2.0, (w - bw * 0.5 - 2.0).max(bw * 0.5 + 2.0));
        let cy = cy.clamp(hb * 0.5 + 2.0, (h_pos - hb * 0.5 - 2.0).max(hb * 0.5 + 2.0));
        boites.push(Boite {
            cx,
            cy,
            w: bw,
            h: hb,
            lignes,
            tf,
        });
    }
    GeoReseau {
        c,
        rangs,
        boites,
        leg,
        note,
        note_y,
        h,
    }
}

fn espece_sous(geo: &GeoReseau, x: f32, y: f32) -> Option<usize> {
    // La dernière dessinée est au-dessus.
    geo.boites
        .iter()
        .rposition(|b| (x - b.cx).abs() <= b.w * 0.5 + 2.0 && (y - b.cy).abs() <= b.h * 0.5 + 2.0)
}

fn svg_reseau(p: &Props, w: f32, h: f32) -> String {
    let geo = geo_reseau(p, w, Some(h));
    let c = &geo.c;
    let mut s = carte(w, h);
    s += &defs((w * 0.014).clamp(6.0, 10.0));
    s += &titre_svg(c.pad, c.pad + c.ft, c.ft, titre_de(p));
    if geo.boites.is_empty() {
        s += &texte(
            c.pad,
            c.haut + c.fs * 1.5,
            c.fs,
            ENCRE2,
            "start",
            false,
            "Ajoute des êtres vivants dans le panneau.",
        );
        return s;
    }
    if p.bandes {
        for &(nv, y, rh) in &geo.rangs {
            s += &format!(
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="8" fill="{}" fill-opacity="0.07"/>"#,
                c.pad * 0.5,
                y + 2.0,
                w - c.pad,
                rh - 4.0,
                nv.couleur()
            );
            s += &texte(
                c.pad,
                y + c.fs * 1.15,
                c.fs * 0.78,
                nv.couleur(),
                "start",
                true,
                &nv.libelle().to_uppercase(),
            );
        }
    }
    let imp = impacts(p);
    // Flèches « est mangé par ».
    for r in relations_valides(p) {
        let (a, b) = (&geo.boites[r.proie], &geo.boites[r.mangeur]);
        let (dx, dy) = (b.cx - a.cx, b.cy - a.cy);
        if dx.abs() + dy.abs() < 1.0 {
            continue;
        }
        let p0 = bord(a.cx, a.cy, a.w * 0.5 + 1.0, a.h * 0.5 + 1.0, dx, dy);
        let p1 = bord(b.cx, b.cy, b.w * 0.5 + 3.0, b.h * 0.5 + 3.0, -dx, -dy);
        let (couleur, marque, tiret, ep) = match (imp[r.proie], imp[r.mangeur]) {
            (Impact::Retiree, _) | (_, Impact::Retiree) => {
                (TRAIT, "ecologie-fl-x", r#" stroke-dasharray="4 3""#, 1.3)
            }
            (_, Impact::Depend) | (_, Impact::Privee) => (ORANGE, "ecologie-fl-o", "", 1.8),
            _ => (ENCRE2, "ecologie-fl", "", 1.3),
        };
        s += &format!(
            r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{couleur}" stroke-width="{ep}"{tiret} marker-end="url(#{marque})"/>"#,
            p0.0, p0.1, p1.0, p1.1
        );
    }
    for (i, b) in geo.boites.iter().enumerate() {
        let e = &p.especes[i];
        let col = e.niveau.couleur();
        let (fond, bord_c, encre, halo) = match imp[i] {
            Impact::Retiree => ("#F4F1EC", TRAIT, ENCRE2, None),
            Impact::Depend => ("#FFF1E8", col, ENCRE, Some(ORANGE)),
            Impact::Privee => ("#FDECEC", col, ROUGE, Some(ROUGE)),
            Impact::Liberee => ("#FFF8E1", col, ENCRE, Some(JAUNE)),
            Impact::Aucun => ("#FFFFFF", col, ENCRE, None),
        };
        let ep = 1.6;
        let (x, y) = (b.cx - b.w * 0.5, b.cy - b.h * 0.5);
        if let Some(hc) = halo {
            s += &format!(
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="none" stroke="{hc}" stroke-width="3" stroke-opacity="0.9"/>"#,
                x - 3.5,
                y - 3.5,
                b.w + 7.0,
                b.h + 7.0,
                (b.h * 0.3).min(9.0) + 3.0
            );
        }
        s += &format!(
            r#"<rect x="{x:.2}" y="{y:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{fond}" stroke="{bord_c}" stroke-width="{ep}"/>"#,
            b.w,
            b.h,
            (b.h * 0.3).min(9.0)
        );
        if imp[i] != Impact::Retiree {
            s += &format!(
                r#"<rect x="{:.2}" y="{:.2}" width="4" height="{:.2}" rx="2" fill="{col}"/>"#,
                x + 3.0,
                y + 4.0,
                (b.h - 8.0).max(1.0)
            );
        }
        let n = b.lignes.len() as f32;
        for (k, l) in b.lignes.iter().enumerate() {
            let yl = b.cy - (n - 1.0) * b.tf * 0.55 + k as f32 * b.tf * 1.1 + b.tf * 0.36;
            s += &texte(
                b.cx + 1.5,
                yl,
                b.tf,
                encre,
                "middle",
                imp[i] != Impact::Retiree,
                l,
            );
        }
        if imp[i] == Impact::Retiree {
            s += &format!(
                r#"<path d="M{:.2} {:.2} L{:.2} {:.2} M{:.2} {:.2} L{:.2} {:.2}" stroke="{ROUGE}" stroke-width="2" stroke-linecap="round"/>"#,
                x + 3.0,
                y + 3.0,
                x + b.w - 3.0,
                y + b.h - 3.0,
                x + b.w - 3.0,
                y + 3.0,
                x + 3.0,
                y + b.h - 3.0
            );
        }
    }
    // Légende.
    let lt = c.fs * 0.95;
    for &(lx, ly, e) in &geo.leg {
        match e {
            Some(nv) => {
                s += &format!(
                    r##"<rect x="{lx:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="3" fill="#FFFFFF" stroke="{}" stroke-width="1.6"/>"##,
                    ly - lt * 0.9,
                    lt * 1.9,
                    lt * 1.1,
                    nv.couleur()
                );
                s += &texte(lx + lt * 2.4, ly, lt, ENCRE2, "start", false, nv.libelle());
            }
            None => {
                s += &format!(
                    r#"<line x1="{lx:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{ENCRE2}" stroke-width="1.3" marker-end="url(#ecologie-fl)"/>"#,
                    ly - lt * 0.35,
                    lx + lt * 1.9,
                    ly - lt * 0.35
                );
                s += &texte(
                    lx + lt * 2.4,
                    ly,
                    lt,
                    ENCRE2,
                    "start",
                    false,
                    "est mangé par",
                );
            }
        }
    }
    for (k, l) in geo.note.iter().enumerate() {
        s += &texte(
            c.pad,
            geo.note_y + c.fs + k as f32 * c.fs * 1.45,
            c.fs,
            ENCRE2,
            "start",
            false,
            l,
        );
    }
    s
}

// ─────────────────────────────── Cycles de la matière ───────────────────────────────

/// Un réservoir, dans un plan de 1000 × 600 unités.
struct Reservoir {
    nom: &'static str,
    court: &'static str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    couleur: &'static str,
}

/// Un flux : du point `a` au point `b`, nom centré en `l`.
struct Flux {
    nom: &'static str,
    a: (f32, f32),
    b: (f32, f32),
    l: (f32, f32),
}

const fn res(
    nom: &'static str,
    court: &'static str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    couleur: &'static str,
) -> Reservoir {
    Reservoir {
        nom,
        court,
        x,
        y,
        w,
        h,
        couleur,
    }
}

const fn flux(nom: &'static str, a: (f32, f32), b: (f32, f32), l: (f32, f32)) -> Flux {
    Flux { nom, a, b, l }
}

const BLEU_PALE: &str = "#3E8FC4";
const BRUN: &str = "#8C6A4F";
const GRIS: &str = "#635E5A";

const CARBONE_R: [Reservoir; 6] = [
    res(
        "Atmosphère (CO₂)",
        "Atmosphère",
        500.0,
        60.0,
        880.0,
        64.0,
        BLEU_PALE,
    ),
    res(
        "Végétaux\n(producteurs)",
        "Végétaux",
        125.0,
        300.0,
        210.0,
        64.0,
        VERT,
    ),
    res(
        "Animaux\n(consommateurs)",
        "Animaux",
        420.0,
        300.0,
        200.0,
        64.0,
        ORANGE,
    ),
    res(
        "Océans\n(CO₂ dissous)",
        "Océans",
        880.0,
        300.0,
        190.0,
        64.0,
        BLEU_PALE,
    ),
    res(
        "Sol : matière organique\nmorte et décomposeurs",
        "Sol",
        300.0,
        540.0,
        320.0,
        64.0,
        BRUN,
    ),
    res(
        "Combustibles fossiles\n(charbon, pétrole, gaz)",
        "Fossiles",
        790.0,
        540.0,
        260.0,
        64.0,
        GRIS,
    ),
];

const CARBONE_F: [Flux; 11] = [
    flux("Photosynthèse", (90.0, 92.0), (90.0, 268.0), (90.0, 215.0)),
    flux("Respiration", (180.0, 268.0), (180.0, 92.0), (180.0, 150.0)),
    flux("Respiration", (420.0, 268.0), (420.0, 92.0), (420.0, 180.0)),
    flux(
        "Consommation",
        (230.0, 300.0),
        (320.0, 300.0),
        (275.0, 246.0),
    ),
    flux(
        "Feuilles mortes",
        (140.0, 332.0),
        (220.0, 508.0),
        (180.0, 420.0),
    ),
    flux(
        "Excréments, cadavres",
        (400.0, 332.0),
        (360.0, 508.0),
        (389.0, 380.0),
    ),
    flux(
        "Respiration des\ndécomposeurs",
        (470.0, 508.0),
        (640.0, 92.0),
        (498.0, 440.0),
    ),
    flux("Dissolution", (820.0, 92.0), (820.0, 268.0), (820.0, 150.0)),
    flux("Dégazage", (940.0, 268.0), (940.0, 92.0), (940.0, 215.0)),
    flux("Combustion", (720.0, 508.0), (720.0, 92.0), (720.0, 400.0)),
    flux(
        "Fossilisation",
        (460.0, 540.0),
        (660.0, 540.0),
        (560.0, 540.0),
    ),
];

const EAU_R: [Reservoir; 6] = [
    res(
        "Atmosphère (vapeur d'eau, nuages)",
        "Atmosphère",
        500.0,
        60.0,
        680.0,
        64.0,
        BLEU_PALE,
    ),
    res(
        "Glaciers et neige",
        "Glaciers",
        120.0,
        250.0,
        200.0,
        64.0,
        "#7FB7DA",
    ),
    res(
        "Végétaux et sols",
        "Végétaux",
        600.0,
        250.0,
        220.0,
        64.0,
        VERT,
    ),
    res(
        "Lacs et rivières",
        "Rivières",
        400.0,
        400.0,
        220.0,
        64.0,
        BLEU_PALE,
    ),
    res(
        "Nappes souterraines",
        "Nappes",
        400.0,
        550.0,
        260.0,
        64.0,
        BRUN,
    ),
    res("Océans", "Océans", 850.0, 470.0, 240.0, 64.0, "#1F5F8B"),
];

const EAU_F: [Flux; 10] = [
    flux("Évaporation", (900.0, 438.0), (815.0, 92.0), (900.0, 260.0)),
    flux(
        "Précipitations",
        (730.0, 92.0),
        (775.0, 438.0),
        (720.0, 330.0),
    ),
    flux("Neige", (200.0, 92.0), (120.0, 218.0), (140.0, 150.0)),
    flux("Fonte", (180.0, 282.0), (300.0, 368.0), (220.0, 335.0)),
    flux(
        "Précipitations",
        (380.0, 92.0),
        (380.0, 368.0),
        (380.0, 160.0),
    ),
    flux(
        "Évapotranspiration",
        (600.0, 218.0),
        (600.0, 92.0),
        (600.0, 155.0),
    ),
    flux(
        "Absorption racinaire",
        (520.0, 518.0),
        (620.0, 282.0),
        (625.0, 400.0),
    ),
    flux(
        "Ruissellement",
        (510.0, 420.0),
        (730.0, 478.0),
        (620.0, 458.0),
    ),
    flux(
        "Infiltration",
        (400.0, 432.0),
        (400.0, 518.0),
        (400.0, 475.0),
    ),
    flux(
        "Écoulement souterrain",
        (530.0, 560.0),
        (760.0, 502.0),
        (650.0, 529.0),
    ),
];

const AZOTE_R: [Reservoir; 6] = [
    res(
        "Atmosphère (diazote N₂)",
        "Atmosphère",
        500.0,
        60.0,
        520.0,
        64.0,
        BLEU_PALE,
    ),
    res(
        "Végétaux (matière organique)",
        "Végétaux",
        170.0,
        280.0,
        240.0,
        64.0,
        VERT,
    ),
    res(
        "Animaux (matière organique)",
        "Animaux",
        170.0,
        500.0,
        240.0,
        64.0,
        ORANGE,
    ),
    res(
        "Matière organique morte (sol)",
        "Matière morte",
        500.0,
        500.0,
        260.0,
        64.0,
        BRUN,
    ),
    res(
        "Ammonium NH₄⁺ (sol)",
        "NH₄⁺",
        830.0,
        500.0,
        240.0,
        64.0,
        VIOLET,
    ),
    res(
        "Nitrates NO₃⁻ (sol)",
        "NO₃⁻",
        830.0,
        280.0,
        240.0,
        64.0,
        CIEL,
    ),
];

const AZOTE_F: [Flux; 9] = [
    flux(
        "Fixation (bactéries)",
        (280.0, 92.0),
        (200.0, 248.0),
        (215.0, 160.0),
    ),
    flux(
        "Absorption racinaire",
        (710.0, 280.0),
        (290.0, 280.0),
        (500.0, 280.0),
    ),
    flux(
        "Consommation",
        (170.0, 312.0),
        (170.0, 468.0),
        (170.0, 390.0),
    ),
    flux(
        "Feuilles mortes",
        (260.0, 312.0),
        (420.0, 468.0),
        (345.0, 370.0),
    ),
    flux(
        "Excréments, cadavres",
        (290.0, 500.0),
        (370.0, 500.0),
        (330.0, 562.0),
    ),
    flux(
        "Ammonification",
        (630.0, 500.0),
        (710.0, 500.0),
        (670.0, 562.0),
    ),
    flux(
        "Nitrification",
        (830.0, 468.0),
        (830.0, 312.0),
        (830.0, 390.0),
    ),
    flux(
        "Dénitrification",
        (900.0, 248.0),
        (762.0, 64.0),
        (895.0, 160.0),
    ),
    flux(
        "Engrais industriels",
        (700.0, 92.0),
        (780.0, 248.0),
        (660.0, 180.0),
    ),
];

fn donnees_cycle(c: Cycle) -> (&'static [Reservoir], &'static [Flux]) {
    match c {
        Cycle::Carbone => (&CARBONE_R, &CARBONE_F),
        Cycle::Eau => (&EAU_R, &EAU_F),
        Cycle::Azote => (&AZOTE_R, &AZOTE_F),
    }
}

const PLAN_W: f32 = 1000.0;
const PLAN_H: f32 = 600.0;
/// Taille du texte des étiquettes de flux, en unités du plan.
const PLAN_T: f32 = 18.0;

struct GeoCycle {
    c: Cadre,
    ox: f32,
    oy: f32,
    sx: f32,
    sy: f32,
    /// Étiquettes remplacées par des numéros (petite largeur).
    numeros: bool,
    tp: f32,
    tr: f32,
    leg: Vec<(f32, f32, usize, String)>,
    h: f32,
}

impl GeoCycle {
    fn pt(&self, p: (f32, f32)) -> (f32, f32) {
        (self.ox + p.0 * self.sx, self.oy + p.1 * self.sy)
    }
    /// Rectangle (x, y, l, h) de l'étiquette d'un flux.
    fn pastille(&self, f: &Flux, nom: &str) -> (f32, f32, f32, f32) {
        let (cx, cy) = self.pt(f.l);
        if self.numeros {
            let r = self.tp * 0.95;
            (cx - r, cy - r, 2.0 * r, 2.0 * r)
        } else {
            let lignes: Vec<&str> = nom.split('\n').collect();
            let lw = lignes.iter().map(|l| larg(l, self.tp)).fold(0.0, f32::max) + self.tp * 0.9;
            let lh = self.tp * 1.6 + (lignes.len() as f32 - 1.0) * self.tp * 1.15;
            (cx - lw * 0.5, cy - lh * 0.5, lw, lh)
        }
    }
}

fn est_revele(p: &Props, i: usize) -> bool {
    !p.masquer || p.reveles.get(i).copied().unwrap_or(false)
}

fn geo_cycle(p: &Props, w: f32) -> GeoCycle {
    let c = cadre(w);
    let numeros = w < 560.0;
    let sx = (w - 2.0 * c.pad) / PLAN_W;
    let sy = if numeros { sx * 1.35 } else { sx };
    let ox = c.pad;
    let oy = c.haut + 2.0;
    let tp = if numeros {
        (c.fs * 0.85).max(8.0)
    } else {
        (PLAN_T * sx).clamp(9.0, 16.0)
    };
    let tr = if numeros {
        7.5f32.max(c.fs * 0.8)
    } else {
        (PLAN_T * sx).clamp(9.0, 16.0)
    };
    let bas = oy + PLAN_H * sy;
    let mut leg = Vec::new();
    let mut h = bas + c.pad;
    if numeros {
        let (_, fl) = donnees_cycle(p.cycle);
        let cols = if w >= 380.0 { 2 } else { 1 };
        let cw = (w - 2.0 * c.pad) / cols as f32;
        let lh = c.fs * 1.45;
        let par_col = fl.len().div_ceil(cols);
        let y0 = bas + c.fs * 1.6;
        let mut ymax = y0;
        for (i, f) in fl.iter().enumerate() {
            let col = i / par_col;
            let nom = if est_revele(p, i) {
                f.nom.replace('\n', " ")
            } else {
                "?".into()
            };
            let t = format!("{}. {nom}", i + 1);
            let y = y0 + (i % par_col) as f32 * lh;
            leg.push((c.pad + col as f32 * cw, y, i, t));
            ymax = ymax.max(y);
        }
        h = ymax + c.pad;
    }
    GeoCycle {
        c,
        ox,
        oy,
        sx,
        sy,
        numeros,
        tp,
        tr,
        leg,
        h,
    }
}

fn flux_sous(p: &Props, geo: &GeoCycle, x: f32, y: f32) -> Option<usize> {
    let (_, fl) = donnees_cycle(p.cycle);
    for (i, f) in fl.iter().enumerate() {
        let (px, py, pw, ph) = geo.pastille(f, f.nom);
        if x >= px - 2.0 && x <= px + pw + 2.0 && y >= py - 2.0 && y <= py + ph + 2.0 {
            return Some(i);
        }
    }
    for &(lx, ly, i, ref t) in &geo.leg {
        if x >= lx && x <= lx + larg(t, geo.c.fs) && y >= ly - geo.c.fs && y <= ly + geo.c.fs * 0.3
        {
            return Some(i);
        }
    }
    fl.iter()
        .position(|f| dist_segment(x, y, geo.pt(f.a), geo.pt(f.b)) <= 5.0)
}

fn svg_cycle(p: &Props, w: f32, h: f32) -> String {
    let geo = geo_cycle(p, w);
    let c = &geo.c;
    let (rs, fl) = donnees_cycle(p.cycle);
    let mut s = carte(w, h);
    s += &defs((w * 0.014).clamp(6.0, 11.0));
    s += &titre_svg(c.pad, c.pad + c.ft, c.ft, titre_de(p));
    for r in rs {
        let (x, y) = geo.pt((r.x - r.w * 0.5, r.y - r.h * 0.5));
        let (bw, bh) = (r.w * geo.sx, r.h * geo.sy);
        s += &format!(
            r#"<rect x="{x:.2}" y="{y:.2}" width="{bw:.2}" height="{bh:.2}" rx="{:.2}" fill="{}" fill-opacity="0.12" stroke="{}" stroke-width="1.6"/>"#,
            (bh * 0.25).min(12.0),
            r.couleur,
            r.couleur
        );
        // Nom complet sur une ou deux lignes, sinon nom court, sinon texte réduit.
        let mut t = geo.tr;
        let mut lignes: Vec<String> = r
            .nom
            .split('\n')
            .flat_map(|l| couper(l, t * 1.12, bw - 8.0))
            .collect();
        let tient = |l: &Vec<String>, t: f32| {
            l.len() as f32 * t * 1.15 <= bh - 2.0 && l.iter().all(|x| larg_gras(x, t) <= bw - 6.0)
        };
        let complet: Vec<String> = r.nom.split('\n').map(String::from).collect();
        if !tient(&lignes, t) && tient(&complet, t * 0.86) {
            lignes = complet;
            t *= 0.86;
        } else if !tient(&lignes, t) {
            lignes = vec![r.court.to_string()];
            if !tient(&lignes, t) {
                t = ((bw - 6.0) / (r.court.chars().count().max(1) as f32 * 0.66))
                    .min((bh - 2.0) / 1.15)
                    .max(5.5);
            }
        }
        let n = lignes.len() as f32;
        for (k, l) in lignes.iter().enumerate() {
            let yl = y + bh * 0.5 - (n - 1.0) * t * 0.575 + k as f32 * t * 1.15 + t * 0.36;
            s += &texte_chimie(x + bw * 0.5, yl, t, ENCRE, "middle", true, l);
        }
    }
    for (i, f) in fl.iter().enumerate() {
        let (a, b) = (geo.pt(f.a), geo.pt(f.b));
        let vu = est_revele(p, i);
        s += &format!(
            r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{ENCRE2}" stroke-width="{:.2}" marker-end="url(#ecologie-fl)"/>"#,
            a.0,
            a.1,
            b.0,
            b.1,
            (w * 0.0025).clamp(1.2, 2.2)
        );
        let nom = if vu { f.nom } else { "?" };
        let (px, py, pw, ph) = geo.pastille(f, f.nom);
        let (fond, bordc, encre) = if vu {
            ("#FFFFFF", TRAIT, ENCRE)
        } else {
            ("#FFF1E8", ORANGE, ORANGE)
        };
        s += &format!(
            r#"<rect x="{px:.2}" y="{py:.2}" width="{pw:.2}" height="{ph:.2}" rx="{:.2}" fill="{fond}" stroke="{bordc}" stroke-width="1"/>"#,
            ph * 0.5
        );
        let etiquette = if geo.numeros {
            (i + 1).to_string()
        } else {
            nom.to_string()
        };
        let lignes: Vec<&str> = etiquette.split('\n').collect();
        let n = lignes.len() as f32;
        for (k, l) in lignes.iter().enumerate() {
            let yl = py + ph * 0.5 - (n - 1.0) * geo.tp * 0.575
                + k as f32 * geo.tp * 1.15
                + geo.tp * 0.36;
            s += &texte(
                px + pw * 0.5,
                yl,
                geo.tp,
                encre,
                "middle",
                !vu || geo.numeros,
                l,
            );
        }
    }
    for (lx, ly, i, t) in &geo.leg {
        let col = if est_revele(p, *i) { ENCRE } else { ORANGE };
        s += &texte(*lx, *ly, c.fs, col, "start", false, t);
    }
    s
}

// ─────────────────────────────── Pyramide ───────────────────────────────

struct LignePyr {
    noms: Vec<String>,
    tn: f32,
    valeur: String,
    tv: f32,
    rendement: Option<String>,
}

struct GeoPyramide {
    c: Cadre,
    /// (x, y, largeur) de chaque barre, base d'abord.
    barres: Vec<(f32, f32, f32)>,
    lignes: Vec<LignePyr>,
    bh: f32,
    x_noms: f32,
    note: Vec<String>,
    note_y: f32,
    h: f32,
}

fn valeur(e: &Etage) -> f32 {
    if e.valeur.is_finite() {
        e.valeur.clamp(0.0, 1.0e15)
    } else {
        0.0
    }
}

fn geo_pyramide(p: &Props, w: f32) -> GeoPyramide {
    let c = cadre(w);
    let n = p.etages.len().min(12);
    let fs = c.fs;
    let bh = (w * 0.06).clamp(26.0, 44.0);
    let unite = p.unite.trim();
    // Textes : noms à gauche, valeurs à droite des barres.
    let col_noms = (w * 0.27).clamp(56.0, 190.0);
    let mut lignes = Vec::with_capacity(n);
    for i in 0..n {
        let e = &p.etages[i];
        let v = valeur(e);
        let nom = if e.nom.trim().is_empty() {
            format!("Niveau {}", i + 1)
        } else {
            e.nom.trim().to_string()
        };
        let mut tn = fs;
        let mut noms = couper(&nom, tn * 1.14, col_noms);
        if noms.len() > 2 || noms.iter().any(|l| larg_gras(l, tn) > col_noms) {
            noms = vec![nom.clone()];
            tn = (col_noms / (nom.chars().count().max(1) as f32 * 0.66)).clamp(6.5, fs);
        }
        let val_txt = format!(
            "{}{}{}",
            separer(v),
            if unite.is_empty() { "" } else { " " },
            unite
        );
        let rendement = (i > 0 && p.pyramide == TypePyramide::Energie)
            .then(|| valeur(&p.etages[i - 1]))
            .filter(|&b| b > 0.0)
            .map(|b| {
                format!(
                    "{} % du niveau inférieur",
                    nombre(100.0 * v as f64 / b as f64, 1)
                )
            });
        lignes.push(LignePyr {
            noms,
            tn,
            valeur: val_txt,
            tv: fs,
            rendement,
        });
    }
    // Même taille pour tous les noms.
    let tmin = lignes.iter().map(|l| l.tn).fold(fs, f32::min);
    for l in &mut lignes {
        l.tn = tmin;
    }
    let col_val = lignes
        .iter()
        .map(|l| larg(&l.valeur, fs))
        .fold(40.0, f32::max)
        .min(w * 0.3)
        + 8.0;
    for l in &mut lignes {
        if larg(&l.valeur, l.tv) > col_val - 8.0 {
            l.tv =
                ((col_val - 8.0) / (l.valeur.chars().count().max(1) as f32 * 0.58)).clamp(6.5, fs);
        }
    }
    let x_noms = c.pad + col_noms;
    let zone = (w - 2.0 * c.pad - col_noms - col_val - 12.0).max(20.0);
    let xc = x_noms + 8.0 + zone * 0.5;
    let max = p.etages.iter().take(n).map(valeur).fold(0.0, f32::max);
    let y_base = c.haut + 4.0 + n as f32 * bh;
    let barres = (0..n)
        .map(|i| {
            let v = valeur(&p.etages[i]);
            let f = if max <= 0.0 {
                0.0
            } else if p.log {
                ((v + 1.0).log10() / (max + 1.0).log10()).clamp(0.0, 1.0)
            } else {
                v / max
            };
            let lw = (f * zone).max(3.0);
            (xc - lw * 0.5, y_base - (i + 1) as f32 * bh, lw)
        })
        .collect();
    let mut note_txt = match p.pyramide {
        TypePyramide::Biomasse => {
            "Chaque barre est proportionnelle à la biomasse du niveau trophique."
        }
        TypePyramide::Nombres => {
            "Chaque barre est proportionnelle au nombre d'individus du niveau."
        }
        TypePyramide::Energie => "Environ 10 % de l'énergie d'un niveau passe au niveau suivant.",
    }
    .to_string();
    if p.log {
        note_txt += " Échelle logarithmique.";
    }
    let note = couper(&note_txt, fs * 0.9, w - 2.0 * c.pad);
    let note_y = y_base + fs * 1.6;
    let h = note_y + note.len() as f32 * fs * 1.35 + c.pad;
    GeoPyramide {
        c,
        barres,
        lignes,
        bh,
        x_noms,
        note,
        note_y,
        h,
    }
}

fn svg_pyramide(p: &Props, w: f32, h: f32) -> String {
    let geo = geo_pyramide(p, w);
    let c = &geo.c;
    let mut s = carte(w, h);
    s += &titre_svg(c.pad, c.pad + c.ft, c.ft, titre_de(p));
    if geo.barres.is_empty() {
        s += &texte(
            c.pad,
            c.haut + c.fs * 1.5,
            c.fs,
            ENCRE2,
            "start",
            false,
            "Ajoute des étages dans le panneau.",
        );
        return s;
    }
    let couleurs = [VERT, CIEL, VIOLET, "#B0397A", ORANGE];
    for (i, (&(x, y, lw), l)) in geo.barres.iter().zip(&geo.lignes).enumerate() {
        let col = couleurs[i.min(couleurs.len() - 1)];
        s += &format!(
            r#"<rect x="{x:.2}" y="{:.2}" width="{lw:.2}" height="{:.2}" rx="3" fill="{col}" fill-opacity="0.22" stroke="{col}" stroke-width="1.4"/>"#,
            y + 1.0,
            geo.bh - 2.0
        );
        let ym = y + geo.bh * 0.5;
        let n = l.noms.len() as f32;
        for (k, nm) in l.noms.iter().enumerate() {
            let yl = ym - (n - 1.0) * l.tn * 0.55 + k as f32 * l.tn * 1.1 + l.tn * 0.36;
            s += &texte(geo.x_noms, yl, l.tn, ENCRE, "end", true, nm);
        }
        let xv = x + lw + 8.0;
        match &l.rendement {
            Some(r) if geo.bh >= l.tv * 2.6 => {
                s += &texte(xv, ym - l.tv * 0.15, l.tv, ENCRE, "start", false, &l.valeur);
                let tr = (l.tv * 0.8).max(6.5);
                let tr =
                    tr.min(((w - c.pad - xv) / (r.chars().count().max(1) as f32 * 0.58)).max(6.0));
                s += &texte(xv, ym + l.tv * 0.95, tr, ENCRE2, "start", false, r);
            }
            _ => s += &texte(xv, ym + l.tv * 0.36, l.tv, ENCRE, "start", false, &l.valeur),
        }
    }
    for (k, l) in geo.note.iter().enumerate() {
        s += &texte(
            c.pad,
            geo.note_y + k as f32 * c.fs * 1.35,
            c.fs * 0.9,
            ENCRE2,
            "start",
            false,
            l,
        );
    }
    s
}

/// Nombre avec espaces des milliers : « 10 000 », « 2,5 ».
fn separer(v: f32) -> String {
    let t = nombre(v as f64, 2);
    let (ent, dec) = match t.split_once(',') {
        Some((a, b)) => (a.to_string(), format!(",{b}")),
        None => (t.clone(), String::new()),
    };
    let neg = ent.starts_with('-');
    let chiffres: Vec<char> = ent.trim_start_matches('-').chars().collect();
    let mut o = String::new();
    for (i, ch) in chiffres.iter().enumerate() {
        if i > 0 && (chiffres.len() - i) % 3 == 0 {
            o.push(' ');
        }
        o.push(*ch);
    }
    format!("{}{o}{dec}", if neg { "-" } else { "" })
}

// ─────────────────────────────── Contrat ───────────────────────────────

fn titre_de(p: &Props) -> &str {
    if !p.titre.trim().is_empty() {
        return p.titre.trim();
    }
    match p.vue {
        Vue::Reseau => "Réseau alimentaire",
        Vue::Cycle => p.cycle.titre(),
        Vue::Pyramide => p.pyramide.titre(),
    }
}

pub fn svg(p: &Props, w: f32, h: f32) -> String {
    let (w, h) = (sain(w, 400.0), sain(h, 300.0));
    match p.vue {
        Vue::Reseau => svg_reseau(p, w, h),
        Vue::Cycle => svg_cycle(p, w, h),
        Vue::Pyramide => svg_pyramide(p, w, h),
    }
}

pub fn hauteur(p: &Props, w: f32) -> f32 {
    let w = sain(w, 400.0);
    let h = match p.vue {
        Vue::Reseau => geo_reseau(p, w, None).h,
        Vue::Cycle => geo_cycle(p, w).h,
        Vue::Pyramide => geo_pyramide(p, w).h,
    };
    sain(h, w * 0.6)
}

impl Vivant for Props {
    fn poignees(&self, w: f32, h: f32) -> Vec<Poignee> {
        if self.vue != Vue::Reseau {
            return Vec::new();
        }
        let geo = geo_reseau(self, sain(w, 400.0), Some(h));
        geo.boites
            .iter()
            .enumerate()
            .map(|(i, b)| {
                Poignee::new(
                    i,
                    b.cx,
                    b.cy,
                    FormePoignee::Carre,
                    format!("Déplacer : {}", self.especes[i].nom.trim()),
                )
            })
            .collect()
    }

    fn deplacer(&mut self, id: usize, x: f32, y: f32, w: f32, h: f32) -> bool {
        if self.vue != Vue::Reseau || id >= self.especes.len().min(MAX_ESPECES) {
            return false;
        }
        let (w, h) = (sain(w, 400.0), sain(h, 300.0));
        let pos = [(fini(x) / w).clamp(0.0, 1.0), (fini(y) / h).clamp(0.0, 1.0)];
        if self.especes[id].pos == Some(pos) {
            return false;
        }
        self.especes[id].pos = Some(pos);
        true
    }

    fn cliquer(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let w = sain(w, 400.0);
        match self.vue {
            Vue::Reseau => {
                let geo = geo_reseau(self, w, Some(h));
                let Some(i) = espece_sous(&geo, x, y) else {
                    return false;
                };
                self.especes[i].retire = !self.especes[i].retire;
                true
            }
            Vue::Cycle => {
                if !self.masquer {
                    return false;
                }
                let geo = geo_cycle(self, w);
                let Some(i) = flux_sous(self, &geo, x, y) else {
                    return false;
                };
                let n = donnees_cycle(self.cycle).1.len();
                if self.reveles.len() < n {
                    self.reveles.resize(n, false);
                }
                self.reveles[i] = !self.reveles[i];
                true
            }
            Vue::Pyramide => false,
        }
    }

    fn survol(&self, x: f32, y: f32, w: f32, h: f32) -> Option<String> {
        let w = sain(w, 400.0);
        match self.vue {
            Vue::Reseau => {
                let geo = geo_reseau(self, w, Some(h));
                let i = espece_sous(&geo, x, y)?;
                let e = &self.especes[i];
                let noms = |v: Vec<usize>| {
                    v.into_iter()
                        .map(|k| self.especes[k].nom.trim().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let mange = noms(
                    relations_valides(self)
                        .filter(|r| r.mangeur == i)
                        .map(|r| r.proie)
                        .collect(),
                );
                let par = noms(
                    relations_valides(self)
                        .filter(|r| r.proie == i)
                        .map(|r| r.mangeur)
                        .collect(),
                );
                let mut t = format!("{} ({})", e.nom.trim(), e.niveau.court());
                if !mange.is_empty() {
                    t += &format!(" ; mange : {mange}");
                }
                if !par.is_empty() {
                    t += &format!(" ; mangé par : {par}");
                }
                t += if e.retire {
                    ". Cliquer pour le remettre."
                } else {
                    ". Cliquer pour le retirer du milieu."
                };
                Some(t)
            }
            Vue::Cycle => {
                let geo = geo_cycle(self, w);
                let i = flux_sous(self, &geo, x, y)?;
                let f = &donnees_cycle(self.cycle).1[i];
                if est_revele(self, i) {
                    Some(if self.masquer {
                        format!("{} (cliquer pour cacher)", f.nom)
                    } else {
                        f.nom.to_string()
                    })
                } else {
                    Some("Cliquer pour révéler le nom de ce flux".into())
                }
            }
            Vue::Pyramide => None,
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
        let indice = titre_de(&Props {
            titre: String::new(),
            ..p.clone()
        })
        .to_string();
        ch |= ui
            .add(
                egui::TextEdit::singleline(&mut p.titre)
                    .hint_text(indice)
                    .desired_width(190.0),
            )
            .changed();
    });
    match p.vue {
        Vue::Reseau => ch |= panneau_reseau(ui, p),
        Vue::Cycle => ch |= panneau_cycle(ui, p),
        Vue::Pyramide => ch |= panneau_pyramide(ui, p),
    }
    ch
}

fn panneau_reseau(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Êtres vivants");
    ui.label(
        egui::RichText::new(
            "Sur la fiche : glisser pour déplacer, cliquer pour retirer une espèce.",
        )
        .size(11.0)
        .weak(),
    );
    let mut retirer = None;
    for (i, e) in p.especes.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ch |= ui
                .add(egui::TextEdit::singleline(&mut e.nom).desired_width(100.0))
                .changed();
            egui::ComboBox::from_id_salt(("eco-niv", i))
                .width(110.0)
                .selected_text(e.niveau.libelle())
                .show_ui(ui, |ui| {
                    for nv in Niveau::TOUS {
                        if ui.selectable_label(e.niveau == nv, nv.libelle()).clicked()
                            && e.niveau != nv
                        {
                            e.niveau = nv;
                            ch = true;
                        }
                    }
                });
            if ui.small_button("✕").on_hover_text("Supprimer").clicked() {
                retirer = Some(i);
            }
        });
    }
    if let Some(i) = retirer {
        p.especes.remove(i);
        p.relations.retain(|r| r.proie != i && r.mangeur != i);
        for r in &mut p.relations {
            if r.proie > i {
                r.proie -= 1;
            }
            if r.mangeur > i {
                r.mangeur -= 1;
            }
        }
        ch = true;
    }
    ui.horizontal(|ui| {
        if p.especes.len() < MAX_ESPECES && ui.button("+ Être vivant").clicked() {
            p.especes.push(Espece {
                nom: "Nouvel être vivant".into(),
                niveau: Niveau::ConsommateurI,
                pos: None,
                retire: false,
            });
            ch = true;
        }
        if p.especes.iter().any(|e| e.pos.is_some()) && ui.button("Rangement automatique").clicked()
        {
            for e in &mut p.especes {
                e.pos = None;
            }
            ch = true;
        }
        if p.especes.iter().any(|e| e.retire) && ui.button("Tout remettre").clicked() {
            for e in &mut p.especes {
                e.retire = false;
            }
            ch = true;
        }
    });
    section(ui, "« Est mangé par »");
    let noms: Vec<String> = p.especes.iter().map(|e| e.nom.clone()).collect();
    let mut retirer = None;
    for (k, r) in p.relations.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            for (cote, v) in [(0, &mut r.proie), (1, &mut r.mangeur)] {
                egui::ComboBox::from_id_salt(("eco-rel", k, cote))
                    .width(95.0)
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
                    ui.label("→");
                }
            }
            if ui.small_button("✕").clicked() {
                retirer = Some(k);
            }
        });
    }
    if let Some(k) = retirer {
        p.relations.remove(k);
        ch = true;
    }
    if p.especes.len() >= 2 && ui.button("+ Relation").clicked() {
        p.relations.push(Relation {
            proie: 0,
            mangeur: 1,
        });
        ch = true;
    }
    section(ui, "Modèles");
    ui.horizontal_wrapped(|ui| {
        let modeles: [(&str, fn() -> (Vec<Espece>, Vec<Relation>)); 5] = [
            ("Prairie", prairie),
            ("Forêt", foret),
            ("Mare", mare),
            ("Océan", ocean),
            ("Chaîne", chaine),
        ];
        for (l, f) in modeles {
            if ui.button(l).clicked() {
                (p.especes, p.relations) = f();
                ch = true;
            }
        }
    });
    ch |= toggle(ui, &mut p.bandes, "Bandes par niveau trophique").changed();
    ch
}

fn panneau_cycle(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Cycle");
    ui.horizontal(|ui| {
        for c in Cycle::TOUS {
            if chip(ui, c.libelle(), p.cycle == c).clicked() && p.cycle != c {
                p.cycle = c;
                p.reveles.clear();
                ch = true;
            }
        }
    });
    section(ui, "Révision");
    if toggle(ui, &mut p.masquer, "Cacher le nom des flux").changed() {
        p.reveles.clear();
        ch = true;
    }
    if p.masquer {
        ui.label(
            egui::RichText::new("Clic sur un flux de la fiche pour révéler son nom.")
                .size(11.0)
                .weak(),
        );
        let n = donnees_cycle(p.cycle).1.len();
        ui.horizontal(|ui| {
            if ui.button("Tout révéler").clicked() {
                p.reveles = vec![true; n];
                ch = true;
            }
            if ui.button("Tout cacher").clicked() {
                p.reveles = vec![false; n];
                ch = true;
            }
        });
    }
    ch
}

fn panneau_pyramide(ui: &mut egui::Ui, p: &mut Props) -> bool {
    let mut ch = false;
    section(ui, "Type");
    ui.horizontal(|ui| {
        for t in [
            TypePyramide::Biomasse,
            TypePyramide::Nombres,
            TypePyramide::Energie,
        ] {
            if chip(ui, t.libelle(), p.pyramide == t).clicked() && p.pyramide != t {
                p.pyramide = t;
                ch = true;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label("Unité");
        ch |= ui
            .add(egui::TextEdit::singleline(&mut p.unite).desired_width(120.0))
            .changed();
    });
    section(ui, "Étages (de la base au sommet)");
    let mut retirer = None;
    for (i, e) in p.etages.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ch |= ui
                .add(egui::TextEdit::singleline(&mut e.nom).desired_width(110.0))
                .changed();
            let vitesse = (e.valeur.abs() * 0.01).max(0.1);
            ch |= ui
                .add(
                    egui::DragValue::new(&mut e.valeur)
                        .range(0.0..=1.0e9)
                        .speed(vitesse),
                )
                .changed();
            if ui.small_button("✕").clicked() {
                retirer = Some(i);
            }
        });
    }
    if let Some(i) = retirer {
        p.etages.remove(i);
        ch = true;
    }
    ch |= toggle(ui, &mut p.log, "Échelle logarithmique").changed();
    if p.etages.len() < 12 && ui.button("+ Étage").clicked() {
        let v = p.etages.last().map(|e| valeur(e) * 0.1).unwrap_or(100.0);
        p.etages.push(Etage {
            nom: "Niveau".into(),
            valeur: v,
        });
        ch = true;
    }
    ch
}

// ─────────────────────────────── Exemples ───────────────────────────────

pub fn exemples() -> Vec<Exemple<Props>> {
    let base = Props::default();
    let avec = |titre: &str, (especes, relations): (Vec<Espece>, Vec<Relation>)| Props {
        titre: titre.into(),
        especes,
        relations,
        ..base.clone()
    };
    vec![
        exemple(
            "Réseau d'une prairie",
            "Producteurs, consommateurs et décomposeurs d'une prairie",
            avec("Réseau alimentaire d'une prairie", prairie()),
        ),
        exemple(
            "Réseau d'une forêt",
            "Chêne, mulot, chouette, épervier… et les décomposeurs du sol",
            avec("Réseau alimentaire d'une forêt", foret()),
        ),
        exemple(
            "Réseau d'une mare",
            "Algues, daphnies, épinoches, brochet et héron",
            avec("Réseau alimentaire d'une mare", mare()),
        ),
        exemple(
            "Réseau de l'océan",
            "Du phytoplancton au thon et au phoque",
            avec("Réseau alimentaire marin", ocean()),
        ),
        exemple(
            "Chaîne alimentaire",
            "Salade → limace → grive → épervier",
            avec("Une chaîne alimentaire", chaine()),
        ),
        exemple(
            "Cycle du carbone",
            "Photosynthèse, respiration, combustion, dissolution",
            Props {
                vue: Vue::Cycle,
                cycle: Cycle::Carbone,
                ..base.clone()
            },
        ),
        exemple(
            "Cycle de l'eau",
            "Évaporation, précipitations, ruissellement, infiltration",
            Props {
                vue: Vue::Cycle,
                cycle: Cycle::Eau,
                ..base.clone()
            },
        ),
        exemple(
            "Cycle de l'azote à réviser",
            "Les noms des flux sont cachés : clic pour les révéler",
            Props {
                vue: Vue::Cycle,
                cycle: Cycle::Azote,
                masquer: true,
                ..base.clone()
            },
        ),
        exemple(
            "Pyramide des biomasses",
            "Herbe, lapins, renards",
            Props {
                vue: Vue::Pyramide,
                ..base.clone()
            },
        ),
        exemple(
            "Pyramide des énergies",
            "Environ 10 % de l'énergie passe d'un niveau à l'autre",
            Props {
                vue: Vue::Pyramide,
                pyramide: TypePyramide::Energie,
                etages: etages(&[
                    ("Producteurs", 20000.0),
                    ("Consommateurs I", 2000.0),
                    ("Consommateurs II", 200.0),
                    ("Consommateurs III", 20.0),
                ]),
                unite: "kJ/m²/an".into(),
                log: true,
                ..base.clone()
            },
        ),
        exemple(
            "Pyramide des nombres",
            "Un chêne nourrit des milliers de chenilles",
            Props {
                vue: Vue::Pyramide,
                pyramide: TypePyramide::Nombres,
                etages: etages(&[
                    ("Chêne", 1.0),
                    ("Chenilles", 5000.0),
                    ("Mésanges", 20.0),
                    ("Épervier", 1.0),
                ]),
                unite: "individus".into(),
                ..base
            },
        ),
    ]
}

// ─────────────────────────────── Tests ───────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn idx(p: &Props, nom: &str) -> usize {
        p.especes.iter().position(|e| e.nom == nom).unwrap()
    }

    #[test]
    fn reseaux_coherents() {
        for (es, rel) in [prairie(), foret(), mare(), ocean(), chaine()] {
            for r in &rel {
                // La flèche va du mangé vers le mangeur : le mangeur n'est jamais un producteur.
                assert_ne!(
                    es[r.mangeur].niveau,
                    Niveau::Producteur,
                    "{} mangé par {}",
                    es[r.proie].nom,
                    es[r.mangeur].nom
                );
                if es[r.mangeur].niveau != Niveau::Decomposeur {
                    assert!(
                        es[r.mangeur].niveau > es[r.proie].niveau,
                        "{} → {}",
                        es[r.proie].nom,
                        es[r.mangeur].nom
                    );
                }
            }
        }
        assert_eq!(prairie().1.len(), 10);
    }

    #[test]
    fn retrait_et_dependances() {
        let mut p = Props::default();
        let lapin = idx(&p, "Lapin");
        p.especes[lapin].retire = true;
        let imp = impacts(&p);
        assert_eq!(imp[lapin], Impact::Retiree);
        // Le renard ne mange que des lapins : privé de nourriture.
        assert_eq!(imp[idx(&p, "Renard")], Impact::Privee);
        // La buse mange aussi des lézards : elle dépend du lapin sans être privée.
        assert_eq!(imp[idx(&p, "Buse")], Impact::Depend);
        // L'herbe et le trèfle, proies du lapin, peuvent proliférer.
        assert_eq!(imp[idx(&p, "Herbe")], Impact::Liberee);
        assert_eq!(imp[idx(&p, "Hérisson")], Impact::Aucun);

        let mut p = Props::default();
        let herbe = idx(&p, "Herbe");
        let trefle = idx(&p, "Trèfle");
        p.especes[herbe].retire = true;
        p.especes[trefle].retire = true;
        let imp = impacts(&p);
        for n in [
            "Criquet",
            "Lapin",
            "Escargot",
            "Lézard",
            "Hérisson",
            "Renard",
            "Buse",
            "Lombric",
        ] {
            assert_eq!(imp[idx(&p, n)], Impact::Privee, "{n}");
        }
    }

    #[test]
    fn interactions_reseau() {
        let mut p = Props::default();
        let w = 520.0;
        let h = hauteur(&p, w);
        let pg = p.poignees(w, h);
        assert_eq!(pg.len(), p.especes.len());
        assert!(pg.iter().all(|q| q.forme == FormePoignee::Carre));
        // Clic au centre du lapin : retiré, puis remis.
        let l = idx(&p, "Lapin");
        let (x, y) = (pg[l].x, pg[l].y);
        assert!(p
            .survol(x, y, w, h)
            .unwrap()
            .starts_with("Lapin (consommateur I)"));
        assert!(p.cliquer(x, y, w, h));
        assert!(p.especes[l].retire);
        assert!(svg(&p, w, h).contains(ROUGE));
        assert!(p.cliquer(x, y, w, h));
        assert!(!p.especes[l].retire);
        // Glisser : la position est enregistrée et suivie par la poignée.
        assert!(p.deplacer(l, 100.0, 120.0, w, h));
        let q = &p.poignees(w, h)[l];
        assert!((q.x - 100.0).abs() < 0.5 && (q.y - 120.0).abs() < 0.5);
        assert!(!p.deplacer(99, 1.0, 1.0, w, h));
        assert!(!p.cliquer(2.0, 2.0, w, h));
    }

    #[test]
    fn interactions_cycle() {
        let mut p = Props {
            vue: Vue::Cycle,
            masquer: true,
            ..Props::default()
        };
        let w = 700.0;
        let h = hauteur(&p, w);
        let geo = geo_cycle(&p, w);
        let f = &CARBONE_F[0];
        let (x, y) = geo.pt(f.l);
        assert_eq!(
            p.survol(x, y, w, h).as_deref(),
            Some("Cliquer pour révéler le nom de ce flux")
        );
        assert!(!svg(&p, w, h).contains("Photosynthèse"));
        assert!(p.cliquer(x, y, w, h));
        assert!(svg(&p, w, h).contains("Photosynthèse"));
        // Petite largeur : la légende numérotée se clique aussi.
        let w = 300.0;
        let geo = geo_cycle(&p, w);
        let (lx, ly, i, _) = geo.leg[1].clone();
        assert!(p.cliquer(lx + 4.0, ly - 3.0, w, hauteur(&p, w)));
        assert!(p.reveles[i]);
        // Sans masque, rien à cliquer.
        let mut q = Props {
            vue: Vue::Cycle,
            ..Props::default()
        };
        assert!(!q.cliquer(x, y, 700.0, 500.0));
    }

    /// Les étiquettes de flux ne se chevauchent pas et ne recouvrent pas les réservoirs.
    #[test]
    fn etiquettes_sans_chevauchement() {
        let mut erreurs = Vec::new();
        for c in Cycle::TOUS {
            let p = Props {
                vue: Vue::Cycle,
                cycle: c,
                ..Props::default()
            };
            for w in [600.0, 900.0] {
                let geo = geo_cycle(&p, w);
                let (rs, fl) = donnees_cycle(c);
                let rects: Vec<(f32, f32, f32, f32)> =
                    fl.iter().map(|f| geo.pastille(f, f.nom)).collect();
                let inter = |a: &(f32, f32, f32, f32), b: &(f32, f32, f32, f32)| {
                    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
                };
                for i in 0..rects.len() {
                    if !(rects[i].0 >= 0.0 && rects[i].0 + rects[i].2 <= w) {
                        erreurs.push(format!("{:?} {} déborde", c, fl[i].nom));
                    }
                    for j in i + 1..rects.len() {
                        if inter(&rects[i], &rects[j]) {
                            erreurs.push(format!("{:?} w={w} : {} / {}", c, fl[i].nom, fl[j].nom));
                        }
                    }
                    for r in rs {
                        let (x, y) = geo.pt((r.x - r.w * 0.5, r.y - r.h * 0.5));
                        let rr = (x, y, r.w * geo.sx, r.h * geo.sy);
                        if inter(&rects[i], &rr) {
                            erreurs.push(format!("{:?} w={w} : {} sur {}", c, fl[i].nom, r.nom));
                        }
                    }
                }
            }
        }
        assert!(erreurs.is_empty(), "{}", erreurs.join("\n"));
    }

    #[test]
    fn exposants_et_milliers() {
        let t = texte_chimie(0.0, 0.0, 12.0, ENCRE, "start", false, "NH₄⁺ (sol)");
        assert!(t.contains("<tspan") && t.contains("NH₄"));
        assert_eq!(separer(10000.0), "10 000");
        assert_eq!(separer(2.5), "2,5");
        assert_eq!(separer(100.0), "100");
    }

    #[test]
    fn dessins_valides() {
        let mut tous: Vec<Props> = exemples().into_iter().map(|e| e.props).collect();
        for v in Vue::TOUTES {
            tous.push(Props {
                vue: v,
                especes: Vec::new(),
                relations: vec![Relation {
                    proie: 3,
                    mangeur: 9,
                }],
                etages: Vec::new(),
                ..Props::default()
            });
            let mut grand = Props {
                vue: v,
                titre: "Titre <spécial> & \"long\"".into(),
                especes: (0..60)
                    .map(|i| Espece {
                        nom: format!("Être vivant au nom très très long n° {i}"),
                        niveau: Niveau::TOUS[i % 5],
                        pos: if i % 3 == 0 {
                            Some([f32::NAN, 9.0])
                        } else {
                            None
                        },
                        retire: i % 4 == 0,
                    })
                    .collect(),
                relations: (0..80)
                    .map(|i| Relation {
                        proie: i % 13,
                        mangeur: (i * 7) % 61,
                    })
                    .collect(),
                masquer: true,
                reveles: vec![true; 2],
                etages: vec![
                    Etage {
                        nom: "".into(),
                        valeur: f32::NAN,
                    },
                    Etage {
                        nom: "x".into(),
                        valeur: -5.0,
                    },
                    Etage {
                        nom: "Énorme".into(),
                        valeur: 1.0e30,
                    },
                ],
                unite: "".into(),
                ..Props::default()
            };
            for c in Cycle::TOUS {
                grand.cycle = c;
                tous.push(grand.clone());
                tous.push(Props {
                    vue: v,
                    cycle: c,
                    ..Props::default()
                });
            }
        }
        for p in &tous {
            for w in [180.0, 320.0, 520.0, 900.0] {
                let h = hauteur(p, w);
                assert!(h.is_finite() && h > 0.0 && h < 4000.0, "{:?} h={h}", p.vue);
                verifier_svg(&svg(p, w, h), w, h);
                for q in p.poignees(w, h) {
                    assert!(q.x.is_finite() && q.y.is_finite());
                }
            }
            let mut q = p.clone();
            for k in 0..20 {
                let (x, y) = (k as f32 * 37.0 % 520.0, k as f32 * 23.0 % 400.0);
                q.cliquer(x, y, 520.0, 400.0);
                q.deplacer(k, x, y, 520.0, 400.0);
                let _ = q.survol(x, y, 520.0, 400.0);
            }
            let h = hauteur(&q, 520.0);
            verifier_svg(&svg(&q, 520.0, h), 520.0, h);
        }
        verifier_svg(&svg(&Props::default(), f32::NAN, -1.0), 400.0, 300.0);
    }
}
