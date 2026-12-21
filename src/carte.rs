//! Cartes d'histoire-géographie : un fond (monde, continent, France…), des pays ou régions
//! coloriés, des lieux placés par leur nom (y compris les noms anciens : Lutèce, Byzance…)
//! et des zones dessinées à la main.
//!
//! La carte est décrite en SVG, dans la direction artistique Workyt (fond crème, traits
//! d'encre fins, orange en accent, titres en Funnel Display). Le même SVG sert à l'écran,
//! à l'export PDF et aux miniatures.
//!
//! Données embarquées (assets/maps, préparées par tools/build_maps.py) :
//! Natural Earth (domaine public) et IGN Admin Express via france-geojson (Licence Ouverte).

use crate::model::Rgba;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::PI;
use std::fmt::Write;
use std::sync::OnceLock;

// ───────────── Modèle ─────────────

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Fond {
    #[default]
    Monde,
    Europe,
    Afrique,
    Asie,
    AmeriqueNord,
    AmeriqueSud,
    Oceanie,
    Mediterranee,
    MoyenOrient,
    FranceRegions,
    FranceDepartements,
    FranceAnciennesRegions,
}

impl Fond {
    pub const ALL: [Fond; 12] = [
        Fond::Monde,
        Fond::Europe,
        Fond::Afrique,
        Fond::Asie,
        Fond::AmeriqueNord,
        Fond::AmeriqueSud,
        Fond::Oceanie,
        Fond::Mediterranee,
        Fond::MoyenOrient,
        Fond::FranceRegions,
        Fond::FranceDepartements,
        Fond::FranceAnciennesRegions,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Fond::Monde => "Monde",
            Fond::Europe => "Europe",
            Fond::Afrique => "Afrique",
            Fond::Asie => "Asie",
            Fond::AmeriqueNord => "Amérique du Nord",
            Fond::AmeriqueSud => "Amérique du Sud",
            Fond::Oceanie => "Océanie",
            Fond::Mediterranee => "Méditerranée",
            Fond::MoyenOrient => "Moyen-Orient",
            Fond::FranceRegions => "France · régions",
            Fond::FranceDepartements => "France · départements",
            Fond::FranceAnciennesRegions => "France · régions avant 2015",
        }
    }
    /// Cadrage par défaut : ouest, sud, est, nord (degrés).
    pub fn view(self) -> [f32; 4] {
        match self {
            Fond::Monde => [-180.0, -58.0, 180.0, 84.0],
            Fond::Europe => [-25.0, 34.0, 45.0, 71.0],
            Fond::Afrique => [-20.0, -36.0, 55.0, 38.0],
            Fond::Asie => [25.0, -10.0, 150.0, 62.0],
            Fond::AmeriqueNord => [-170.0, 5.0, -50.0, 75.0],
            Fond::AmeriqueSud => [-85.0, -56.0, -33.0, 13.0],
            Fond::Oceanie => [110.0, -48.0, 180.0, 0.0],
            Fond::Mediterranee => [-10.0, 28.0, 42.0, 48.0],
            Fond::MoyenOrient => [25.0, 12.0, 63.0, 42.0],
            Fond::FranceRegions | Fond::FranceDepartements | Fond::FranceAnciennesRegions => {
                [-5.3, 41.3, 9.7, 51.2]
            }
        }
    }
    fn france(self) -> Option<&'static Layer> {
        match self {
            Fond::FranceRegions => Some(layer(L::FrReg)),
            Fond::FranceDepartements => Some(layer(L::FrDep)),
            Fond::FranceAnciennesRegions => Some(layer(L::FrAnc)),
            _ => None,
        }
    }
    pub fn is_france(self) -> bool {
        self.france().is_some()
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Pin {
    pub name: String,
    pub lat: f32,
    pub lon: f32,
    pub color: Rgba,
    #[serde(default)]
    pub symbol: Symbol,
}

/// Remplissage d'un territoire : plein, hachuré, pointillé ou simple contour.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Pattern {
    #[default]
    Plein,
    Hachures,
    HachuresInverses,
    Quadrillage,
    Points,
    Contour,
}

impl Pattern {
    pub const ALL: [Pattern; 6] = [
        Pattern::Plein,
        Pattern::Hachures,
        Pattern::HachuresInverses,
        Pattern::Quadrillage,
        Pattern::Points,
        Pattern::Contour,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Pattern::Plein => "Plein",
            Pattern::Hachures => "Hachures",
            Pattern::HachuresInverses => "Hachures inversées",
            Pattern::Quadrillage => "Quadrillage",
            Pattern::Points => "Points",
            Pattern::Contour => "Contour seul",
        }
    }
}

/// Symbole d'un lieu (légende des cartes d'histoire-géo).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Symbol {
    #[default]
    Point,
    Capitale,
    Etoile,
    Bataille,
    Port,
    Chateau,
    Temple,
    Eglise,
    Usine,
    Mine,
    Montagne,
    Drapeau,
    // Guerre
    Siege,
    Victoire,
    Defaite,
    Armee,
    Flotte,
    Avion,
    Bombardement,
    Camp,
    Fortification,
    Front,
    Revolte,
    Traite,
    // Pouvoirs, religions, culture
    Palais,
    Mosquee,
    Synagogue,
    Universite,
    Pyramide,
    // Géographie humaine
    Ville,
    Population,
    Agriculture,
    Peche,
    Petrole,
    Centrale,
    Barrage,
    Commerce,
    Tourisme,
    // Géographie physique
    Volcan,
    Seisme,
    Foret,
}

impl Symbol {
    pub const ALL: [Symbol; 41] = [
        Symbol::Point,
        Symbol::Capitale,
        Symbol::Etoile,
        Symbol::Bataille,
        Symbol::Port,
        Symbol::Chateau,
        Symbol::Temple,
        Symbol::Eglise,
        Symbol::Usine,
        Symbol::Mine,
        Symbol::Montagne,
        Symbol::Drapeau,
        Symbol::Siege,
        Symbol::Victoire,
        Symbol::Defaite,
        Symbol::Armee,
        Symbol::Flotte,
        Symbol::Avion,
        Symbol::Bombardement,
        Symbol::Camp,
        Symbol::Fortification,
        Symbol::Front,
        Symbol::Revolte,
        Symbol::Traite,
        Symbol::Palais,
        Symbol::Mosquee,
        Symbol::Synagogue,
        Symbol::Universite,
        Symbol::Pyramide,
        Symbol::Ville,
        Symbol::Population,
        Symbol::Agriculture,
        Symbol::Peche,
        Symbol::Petrole,
        Symbol::Centrale,
        Symbol::Barrage,
        Symbol::Commerce,
        Symbol::Tourisme,
        Symbol::Volcan,
        Symbol::Seisme,
        Symbol::Foret,
    ];

    /// Les symboles rangés par thème (pour le panneau).
    pub const GROUPS: [(&'static str, &'static [Symbol]); 5] = [
        (
            "Repères",
            &[
                Symbol::Point,
                Symbol::Capitale,
                Symbol::Etoile,
                Symbol::Ville,
                Symbol::Drapeau,
                Symbol::Montagne,
            ],
        ),
        (
            "Guerre",
            &[
                Symbol::Bataille,
                Symbol::Siege,
                Symbol::Victoire,
                Symbol::Defaite,
                Symbol::Armee,
                Symbol::Flotte,
                Symbol::Avion,
                Symbol::Bombardement,
                Symbol::Camp,
                Symbol::Fortification,
                Symbol::Front,
                Symbol::Revolte,
                Symbol::Traite,
                Symbol::Chateau,
            ],
        ),
        (
            "Pouvoirs et religions",
            &[
                Symbol::Palais,
                Symbol::Temple,
                Symbol::Eglise,
                Symbol::Mosquee,
                Symbol::Synagogue,
                Symbol::Universite,
                Symbol::Pyramide,
            ],
        ),
        (
            "Économie et sociétés",
            &[
                Symbol::Population,
                Symbol::Usine,
                Symbol::Mine,
                Symbol::Agriculture,
                Symbol::Peche,
                Symbol::Petrole,
                Symbol::Centrale,
                Symbol::Barrage,
                Symbol::Port,
                Symbol::Commerce,
                Symbol::Tourisme,
            ],
        ),
        ("Milieux", &[Symbol::Volcan, Symbol::Seisme, Symbol::Foret]),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Symbol::Point => "Point",
            Symbol::Capitale => "Capitale",
            Symbol::Etoile => "Lieu important",
            Symbol::Bataille => "Bataille",
            Symbol::Port => "Port",
            Symbol::Chateau => "Château, fort",
            Symbol::Temple => "Temple, monument",
            Symbol::Eglise => "Église, abbaye",
            Symbol::Usine => "Industrie",
            Symbol::Mine => "Mine",
            Symbol::Montagne => "Sommet",
            Symbol::Drapeau => "Conquête, fondation",
            Symbol::Siege => "Siège",
            Symbol::Victoire => "Victoire",
            Symbol::Defaite => "Défaite",
            Symbol::Armee => "Armée",
            Symbol::Flotte => "Flotte, bataille navale",
            Symbol::Avion => "Aviation, aéroport",
            Symbol::Bombardement => "Bombardement",
            Symbol::Camp => "Camp",
            Symbol::Fortification => "Ligne fortifiée",
            Symbol::Front => "Front",
            Symbol::Revolte => "Révolte, incendie",
            Symbol::Traite => "Traité, accord",
            Symbol::Palais => "Pouvoir, palais",
            Symbol::Mosquee => "Mosquée",
            Symbol::Synagogue => "Synagogue",
            Symbol::Universite => "Université, savoir",
            Symbol::Pyramide => "Pyramide",
            Symbol::Ville => "Ville",
            Symbol::Population => "Population",
            Symbol::Agriculture => "Agriculture",
            Symbol::Peche => "Pêche",
            Symbol::Petrole => "Pétrole, gaz",
            Symbol::Centrale => "Énergie",
            Symbol::Barrage => "Barrage",
            Symbol::Commerce => "Commerce",
            Symbol::Tourisme => "Tourisme",
            Symbol::Volcan => "Volcan",
            Symbol::Seisme => "Séisme",
            Symbol::Foret => "Forêt",
        }
    }
}

/// Le symbole en SVG, centré sur (x, y) : le pictogramme Workyt en couleur, détouré de blanc
/// pour rester lisible sur n'importe quel fond (même principe que les noms de lieux).
pub fn symbol_svg(s: &mut String, sym: Symbol, x: f32, y: f32, color: Rgba) {
    let c = hex(color);
    let _ = write!(s, r#"<g transform="translate({x:.1} {y:.1})">"#);
    match sym {
        Symbol::Point => {
            let _ = write!(
                s,
                r##"<circle r="5.4" fill="{c}" stroke="#FFFFFF" stroke-width="2.2"/>"##
            );
        }
        Symbol::Capitale => {
            let _ = write!(
                s,
                r##"<circle r="9" fill="#FFFFFF"/><circle r="7.2" fill="{c}"/><circle r="4.4" fill="#FFFFFF"/><circle r="2.6" fill="{c}"/>"##
            );
        }
        _ => {
            let g = crate::glyphes::glyph(sym);
            let _ = write!(
                s,
                r##"<g transform="scale(0.9) translate(-12 -12)"><g fill="#FFFFFF" stroke="#FFFFFF" stroke-width="3.6" stroke-linejoin="round">{g}</g><g fill="{c}">{g}</g></g>"##
            );
        }
    }
    s.push_str("</g>");
}

/// Petite image d'un symbole seul (pour les menus).
pub fn symbol_icon_svg(sym: Symbol, color: Rgba) -> String {
    let mut s = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="26" height="26" viewBox="-13 -13 26 26">"#,
    );
    symbol_svg(&mut s, sym, 0.0, 0.0, color);
    s.push_str("</svg>");
    s
}

/// Petite image d'une allure de flèche (pour les menus).
pub fn arrow_icon_svg(style: ArrowStyle, color: Rgba) -> String {
    let mut s = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="24" viewBox="0 0 40 24">"#,
    );
    arrow_svg(
        &mut s,
        &[[4.0, 15.0], [20.0, 10.0], [36.0, 11.0]],
        color,
        style,
        false,
    );
    s.push_str("</svg>");
    s
}

/// Petite image d'un motif (pour les menus).
pub fn pattern_icon_svg(p: Pattern, color: Rgba) -> String {
    let mut s = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="28" height="20" viewBox="0 0 28 20"><defs>"#,
    );
    pattern_def(&mut s, "i", p, color);
    s.push_str("</defs>");
    fill_area(&mut s, "M1 1H27V19H1Z", color, p, "i", "#FFFDF8", "");
    s.push_str("</svg>");
    s
}

fn pattern_id(uid: &str, p: Pattern, c: Rgba) -> String {
    format!("p{uid}-{p:?}-{:02x}{:02x}{:02x}", c.0[0], c.0[1], c.0[2])
}

fn pattern_def(s: &mut String, uid: &str, p: Pattern, c: Rgba) {
    let id = pattern_id(uid, p, c);
    let col = hex(c);
    let _ = match p {
        Pattern::Hachures | Pattern::HachuresInverses => write!(
            s,
            r#"<pattern id="{id}" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate({})"><line x1="0" y1="0" x2="0" y2="7" stroke="{col}" stroke-width="2.2"/></pattern>"#,
            if p == Pattern::Hachures { 45 } else { -45 }
        ),
        Pattern::Quadrillage => write!(
            s,
            r#"<pattern id="{id}" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><path d="M0 0V8M0 0H8" stroke="{col}" stroke-width="1.6" fill="none"/></pattern>"#
        ),
        Pattern::Points => write!(
            s,
            r#"<pattern id="{id}" width="7" height="7" patternUnits="userSpaceOnUse"><circle cx="3.5" cy="3.5" r="1.5" fill="{col}"/></pattern>"#
        ),
        _ => Ok(()),
    };
}

/// Remplit un contour selon le motif. `base` : couleur de la terre sous un motif.
fn fill_area(s: &mut String, d: &str, c: Rgba, p: Pattern, uid: &str, base: &str, extra: &str) {
    let col = hex(c);
    let _ = match p {
        Pattern::Plein => write!(
            s,
            r#"<path d="{d}" fill="{col}" fill-opacity="0.85" fill-rule="evenodd" {extra}/>"#
        ),
        Pattern::Contour => write!(
            s,
            r#"<path d="{d}" fill="{base}" fill-rule="evenodd" stroke="{col}" stroke-width="2.6" stroke-linejoin="round"/>"#
        ),
        _ => write!(
            s,
            r#"<path d="{d}" fill="{base}" fill-rule="evenodd"/><path d="{d}" fill="{col}" fill-opacity="0.12" fill-rule="evenodd"/><path d="{d}" fill="url(#{})" fill-rule="evenodd" stroke="{col}" stroke-width="1.3" stroke-linejoin="round"/>"#,
            pattern_id(uid, p, c)
        ),
    };
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Zone {
    pub name: String,
    /// Sommets : longitude, latitude.
    pub pts: Vec<[f32; 2]>,
    pub color: Rgba,
    #[serde(default)]
    pub pattern: Pattern,
    #[serde(default)]
    pub dashed: bool,
    /// Flèche (invasion, migration, route commerciale) au lieu d'une zone fermée.
    #[serde(default)]
    pub arrow: bool,
    /// Allure de la flèche.
    #[serde(default)]
    pub style: ArrowStyle,
    /// Un itinéraire garde ses segments droits entre les étapes.
    #[serde(default)]
    pub route: bool,
}

/// Les flèches des cartes d'histoire et de géographie.
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug, Default, Hash)]
pub enum ArrowStyle {
    /// Trait et pointe.
    #[default]
    Simple,
    /// Offensive, conquête : flèche pleine qui s'élargit.
    Offensive,
    /// Invasion : flèche épaisse évidée.
    Invasion,
    /// Retraite, repli : pointillés, pointe ouverte.
    Retraite,
    /// Migration, déplacement de population : trait fin en points.
    Migration,
    /// Échanges, commerce : double pointe.
    Echange,
}

impl ArrowStyle {
    pub const ALL: [ArrowStyle; 6] = [
        ArrowStyle::Simple,
        ArrowStyle::Offensive,
        ArrowStyle::Invasion,
        ArrowStyle::Retraite,
        ArrowStyle::Migration,
        ArrowStyle::Echange,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ArrowStyle::Simple => "Flèche",
            ArrowStyle::Offensive => "Offensive, conquête",
            ArrowStyle::Invasion => "Invasion",
            ArrowStyle::Retraite => "Retraite, repli",
            ArrowStyle::Migration => "Migration",
            ArrowStyle::Echange => "Échanges, commerce",
        }
    }
}

/// Un pas fixe permet de retrouver le tronçon sous le curseur dans l’éditeur.
pub(crate) const ARROW_STEPS: usize = 24;

/// Courbe commune à l’aperçu, au test de proximité et à l’export.
pub(crate) fn smooth(q: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let n = q.len();
    if n < 2 {
        return q.to_vec();
    }
    let mut out = vec![q[0]];
    for i in 0..n - 1 {
        let p0 = q[i.saturating_sub(1)];
        let (p1, p2) = (q[i], q[i + 1]);
        let p3 = q[(i + 2).min(n - 1)];
        let c1 = [p1[0] + (p2[0] - p0[0]) / 6.0, p1[1] + (p2[1] - p0[1]) / 6.0];
        let c2 = [p2[0] - (p3[0] - p1[0]) / 6.0, p2[1] - (p3[1] - p1[1]) / 6.0];
        for k in 1..=ARROW_STEPS {
            let t = k as f32 / ARROW_STEPS as f32;
            let u = 1.0 - t;
            let b = |a: f32, b: f32, c: f32, d: f32| {
                u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
            };
            out.push([b(p1[0], c1[0], c2[0], p2[0]), b(p1[1], c1[1], c2[1], p2[1])]);
        }
    }
    out
}

/// L’échantillonnage conserve le même nombre de points par segment pour
/// le déplacement des étapes, la pointe et le dégradé de largeur des offensives.
pub(crate) fn arrow_path(points: &[[f32; 2]], route: bool) -> Vec<[f32; 2]> {
    if !route || points.len() < 2 {
        return smooth(points);
    }
    let mut line = vec![points[0]];
    for pair in points.windows(2) {
        for k in 1..=ARROW_STEPS {
            let t = k as f32 / ARROW_STEPS as f32;
            line.push(std::array::from_fn(|i| {
                pair[0][i] * (1. - t) + pair[1][i] * t
            }));
        }
    }
    line
}

/// Une flèche en SVG selon son allure. `pts` en pixels.
///
/// Toutes les flèches ont un liseré blanc dessous, qui les
/// détache du fond. Les pointes sont des triangles à dos creusé, coins arrondis. Le corps
/// est fait de traits à bouts ronds (jamais d'un contour calculé, qui se tord dans les
/// virages) : la flèche d'offensive s'élargit par tronçons dont les bouts ronds se fondent.
pub fn arrow_svg(s: &mut String, pts: &[[f32; 2]], color: Rgba, style: ArrowStyle, dashed: bool) {
    draw_arrow(s, pts, color, style, dashed, false);
}

fn draw_arrow(
    s: &mut String,
    pts: &[[f32; 2]],
    color: Rgba,
    style: ArrowStyle,
    dashed: bool,
    route: bool,
) {
    if pts.len() < 2 {
        return;
    }
    const HALO: &str = "#FFFFFF";
    const ROUND: &str = r#"stroke-linecap="round" stroke-linejoin="round""#;
    let c = hex(color);
    let line = arrow_path(pts, route);
    let n = line.len();
    let path_of = |l: &[[f32; 2]]| {
        let mut d = String::new();
        for (k, p) in l.iter().enumerate() {
            let _ = write!(
                d,
                "{}{:.1} {:.1}",
                if k == 0 { "M" } else { "L" },
                p[0],
                p[1]
            );
        }
        d
    };
    let mut acc = vec![0.0f32];
    for k in 1..n {
        let (a, b) = (line[k - 1], line[k]);
        acc.push(acc[k - 1] + ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt());
    }
    let total = acc[n - 1].max(1.0);
    // Les flèches courtes (légende, menus) gardent les mêmes proportions en plus petit.
    let k = (total / 110.0).clamp(0.5, 1.0);
    // Direction d'un bout, mesurée sur quelques pixels pour ne pas trembler.
    let dir = |from: [f32; 2], to: [f32; 2]| {
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let l = (dx * dx + dy * dy).sqrt().max(1e-3);
        [dx / l, dy / l]
    };
    let tip = line[n - 1];
    let j = (0..n).rev().find(|&k| acc[k] <= total - 6.0).unwrap_or(0);
    let u = dir(line[j], tip);
    let start = line[0];
    let j0 = (0..n).find(|&k| acc[k] >= 6.0).unwrap_or(n - 1);
    let v = dir(line[j0], start);
    // Le corps entre `a` pixels du départ et `b` pixels de la fin.
    let cut = |a: f32, b: f32| -> Vec<[f32; 2]> {
        // Interpoler le raccord pour que la pointe ne se détache pas dans un virage.
        let at = |d: f32| {
            let i = acc.partition_point(|v| *v < d).clamp(1, n - 1);
            let u = ((d - acc[i - 1]) / (acc[i] - acc[i - 1]).max(1e-6)).clamp(0., 1.);
            let (p, q) = (line[i - 1], line[i]);
            [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u]
        };
        if a + b >= total {
            return vec![];
        }
        let mut body = vec![at(a)];
        body.extend(
            line.iter()
                .zip(&acc)
                .filter(|(_, d)| **d > a && **d < total - b)
                .map(|(p, _)| *p),
        );
        body.push(at(total - b));
        body
    };
    // Pointe en `t`, orientée selon `d` : longueur, demi-largeur, creux du dos.
    let head_d = |t: [f32; 2], d: [f32; 2], len: f32, half: f32, notch: f32| {
        let p = |back: f32, side: f32| {
            [
                t[0] - d[0] * back - d[1] * side,
                t[1] - d[1] * back + d[0] * side,
            ]
        };
        let (a, b, e) = (p(len, half), p(len - notch, 0.0), p(len, -half));
        format!(
            "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z",
            t[0], t[1], a[0], a[1], b[0], b[1], e[0], e[1]
        )
    };
    let mut under = String::new();
    let mut over = String::new();
    let stroke = |out: &mut String, d: &str, col: &str, w: f32, extra: &str| {
        let _ = write!(
            out,
            r#"<path d="{d}" fill="none" stroke="{col}" stroke-width="{w:.1}" {ROUND}{extra}/>"#
        );
    };
    let solid_head = |under: &mut String,
                      over: &mut String,
                      d: &str,
                      fill: &str,
                      edge: &str,
                      w: f32| {
        let _ = write!(
            under,
            r#"<path d="{d}" fill="{HALO}" stroke="{HALO}" stroke-width="{:.1}" stroke-linejoin="round"/>"#,
            w + 4.0
        );
        let _ = write!(
            over,
            r#"<path d="{d}" fill="{fill}" stroke="{edge}" stroke-width="{w:.1}" stroke-linejoin="round"/>"#
        );
    };
    let dash = if dashed {
        r#" stroke-dasharray="10 6""#
    } else {
        ""
    };
    match style {
        ArrowStyle::Simple | ArrowStyle::Echange | ArrowStyle::Migration => {
            let w: f32 = match style {
                ArrowStyle::Simple => 4.0,
                ArrowStyle::Echange => 3.4,
                _ => 4.2,
            } * k;
            let half = (w * 1.9 + 2.0 * k).min(total * 0.22);
            let len = half * 1.75;
            let back = if style == ArrowStyle::Echange {
                len * 0.6
            } else {
                0.0
            };
            let body = path_of(&cut(back, len * 0.6));
            let extra = if style == ArrowStyle::Migration {
                r#" stroke-dasharray="0.1 8""#
            } else {
                dash
            };
            stroke(&mut under, &body, HALO, w + 4.0, "");
            stroke(&mut over, &body, &c, w, extra);
            solid_head(
                &mut under,
                &mut over,
                &head_d(tip, u, len, half, len * 0.28),
                &c,
                &c,
                1.6,
            );
            if style == ArrowStyle::Echange {
                solid_head(
                    &mut under,
                    &mut over,
                    &head_d(start, v, len, half, len * 0.28),
                    &c,
                    &c,
                    1.6,
                );
            }
        }
        ArrowStyle::Retraite => {
            let w = 3.6 * k;
            let body = path_of(&cut(0.0, 1.5));
            stroke(&mut under, &body, HALO, w + 4.0, "");
            stroke(
                &mut over,
                &body,
                &c,
                w,
                &format!(r#" stroke-dasharray="{:.1} {:.1}""#, 7.0 * k, 7.0 * k),
            );
            let (len, half) = (11.0 * k, 9.0 * k);
            let (a, e) = (
                [
                    tip[0] - u[0] * len - u[1] * half,
                    tip[1] - u[1] * len + u[0] * half,
                ],
                [
                    tip[0] - u[0] * len + u[1] * half,
                    tip[1] - u[1] * len - u[0] * half,
                ],
            );
            let chevron = format!(
                "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}",
                a[0], a[1], tip[0], tip[1], e[0], e[1]
            );
            stroke(&mut under, &chevron, HALO, w + 4.0, "");
            stroke(&mut over, &chevron, &c, w, "");
        }
        ArrowStyle::Offensive => {
            let (w0, w1) = (3.0 * k, 9.0 * k);
            let half = w1 * 1.25 + 4.0 * k;
            let len = half * 1.55;
            let body = cut(0.0, len * 0.55);
            let m = body.len();
            if m >= 2 {
                // Douze tronçons de plus en plus épais.
                let k = 12.min(m - 1);
                let idx: Vec<usize> = (0..=k).map(|i| (i * (m - 1) + k / 2) / k).collect();
                let reach = acc[m - 1].max(1.0);
                let mut parts = Vec::new();
                for p in idx.windows(2) {
                    let t = (acc[p[0]] + acc[p[1]]) / 2.0 / reach;
                    parts.push((path_of(&body[p[0]..=p[1]]), w0 + (w1 - w0) * t));
                }
                for (d, w) in &parts {
                    stroke(&mut under, d, HALO, w + 4.0, "");
                }
                for (d, w) in &parts {
                    stroke(&mut over, d, &c, *w, "");
                }
            }
            solid_head(
                &mut under,
                &mut over,
                &head_d(tip, u, len, half, len * 0.3),
                &c,
                &c,
                1.6,
            );
        }
        ArrowStyle::Invasion => {
            // Large bande évidée : un trait de couleur, un trait clair dedans.
            let w = (total * 0.1).clamp(7.0, 12.0) * k;
            let half = w * 1.15 + 4.0 * k;
            let len = half * 1.5;
            let body = path_of(&cut(0.0, len * 0.5));
            let light = hex(mix(color, Rgba::hex(0xFFFFFF), 0.8));
            stroke(&mut under, &body, HALO, w + 4.0, "");
            stroke(&mut over, &body, &c, w, "");
            stroke(&mut over, &body, &light, w - 5.0 * k, dash);
            solid_head(
                &mut under,
                &mut over,
                &head_d(tip, u, len, half, 0.0),
                &light,
                &c,
                2.5,
            );
        }
    }
    s.push_str(&under);
    s.push_str(&over);
}

/// Mélange de deux couleurs (`t` = part de `b`).
fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Rgba::rgb(m(a.0[0], b.0[0]), m(a.0[1], b.0[1]), m(a.0[2], b.0[2]))
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct AreaFill {
    pub code: String,
    pub color: Rgba,
    /// Légende (vide : n'apparaît pas dans la légende).
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub pattern: Pattern,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct MapProps {
    pub fond: Fond,
    /// Cadrage choisi (ouest, sud, est, nord) ; `None` : celui du fond.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<[f32; 4]>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub fills: Vec<AreaFill>,
    #[serde(default)]
    pub pins: Vec<Pin>,
    #[serde(default)]
    pub zones: Vec<Zone>,
    #[serde(default = "yes")]
    pub rivers: bool,
    #[serde(default)]
    pub labels: bool,
    #[serde(default = "yes")]
    pub legend: bool,
    /// Fond historique (clé de `EPOQUES`) : les frontières de l'époque remplacent celles d'aujourd'hui.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epoque: Option<String>,
    /// Teinte douce pour chaque État de l'époque, comme dans un atlas.
    #[serde(default = "yes")]
    pub tints: bool,
}

impl MapProps {
    pub fn new(fond: Fond) -> Self {
        Self {
            fond,
            view: None,
            title: String::new(),
            fills: Vec::new(),
            pins: Vec::new(),
            zones: Vec::new(),
            rivers: true,
            labels: fond.is_france(),
            legend: true,
            epoque: None,
            tints: true,
        }
    }
    pub fn view(&self) -> [f32; 4] {
        self.view.unwrap_or(self.fond.view())
    }
    pub fn key(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        serde_json::to_string(self).unwrap_or_default().hash(&mut h);
        h.finish()
    }
    /// Proportions naturelles du cadrage (largeur / hauteur).
    pub fn aspect(&self) -> f32 {
        let v = self.view();
        ((v[2] - v[0]) / (miller(v[3]) - miller(v[1]))).clamp(0.5, 2.6)
    }
    /// Recadre sur les lieux et zones placés (avec de la marge).
    pub fn frame_content(&mut self) {
        let mut pts: Vec<[f32; 2]> = self.pins.iter().map(|p| [p.lon, p.lat]).collect();
        pts.extend(self.zones.iter().flat_map(|z| z.pts.iter().copied()));
        for f in &self.fills {
            if let Some(a) = find_area(self.fond, &f.code) {
                pts.push([a.bbox[0], a.bbox[1]]);
                pts.push([a.bbox[2], a.bbox[3]]);
            }
        }
        if pts.is_empty() {
            self.view = None;
            return;
        }
        let (mut w, mut s, mut e, mut n) = (180f32, 90f32, -180f32, -90f32);
        for p in &pts {
            w = w.min(p[0]);
            e = e.max(p[0]);
            s = s.min(p[1]);
            n = n.max(p[1]);
        }
        let mx = ((e - w) * 0.25).max(2.0);
        let my = ((n - s) * 0.25).max(1.5);
        self.view = Some([
            (w - mx).max(-180.0),
            (s - my).max(-80.0),
            (e + mx).min(180.0),
            (n + my).min(84.0),
        ]);
    }
    /// Zoom (k < 1 rapproche) autour du centre, et déplacement en fraction du cadrage.
    pub fn zoom(&mut self, k: f32) {
        let v = self.view();
        let (cx, cy) = ((v[0] + v[2]) * 0.5, (v[1] + v[3]) * 0.5);
        let (hw, hh) = ((v[2] - v[0]) * 0.5 * k, (v[3] - v[1]) * 0.5 * k);
        if hw < 0.3 || hw > 200.0 {
            return;
        }
        self.view = Some([cx - hw, (cy - hh).max(-80.0), cx + hw, (cy + hh).min(84.0)]);
    }
    pub fn pan(&mut self, dx: f32, dy: f32) {
        let v = self.view();
        let (w, h) = (v[2] - v[0], v[3] - v[1]);
        let dy = if dy > 0.0 {
            dy.min((84.0 - v[3]) / h)
        } else {
            dy.max((-80.0 - v[1]) / h)
        };
        self.view = Some([v[0] + dx * w, v[1] + dy * h, v[2] + dx * w, v[3] + dy * h]);
    }
}

/// Couleurs proposées pour les cartes (palette Workyt).
pub const PALETTE: [(u32, &str); 8] = [
    (0xFF6A1A, "Orange"),
    (0xFFB547, "Miel"),
    (0x6EC1E4, "Ciel"),
    (0x7ED957, "Pomme"),
    (0x8B5CF6, "Violet"),
    (0xF72585, "Framboise"),
    (0xE5484D, "Rouge"),
    (0x1A1512, "Encre"),
];

// ───────────── Données ─────────────

pub struct Area {
    pub code: String,
    pub name: String,
    /// Anneaux en (longitude, latitude).
    pub rings: Vec<Vec<[f32; 2]>>,
    /// ouest, sud, est, nord
    pub bbox: [f32; 4],
}

pub struct Layer {
    pub areas: Vec<Area>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum L {
    Monde,
    Lacs,
    Fleuves,
    FrReg,
    FrDep,
    FrAnc,
}

#[derive(Deserialize)]
struct RawLayer {
    scale: f32,
    items: Vec<RawItem>,
}

#[derive(Deserialize)]
struct RawItem {
    c: String,
    n: String,
    p: Vec<Vec<i32>>,
}

fn parse_layer(src: &str, prefix: &str) -> Layer {
    let raw: RawLayer = serde_json::from_str(src).unwrap_or(RawLayer {
        scale: 1.0,
        items: Vec::new(),
    });
    let areas = raw
        .items
        .into_iter()
        .map(|it| {
            let rings: Vec<Vec<[f32; 2]>> =
                it.p.iter()
                    .map(|r| {
                        r.chunks_exact(2)
                            .map(|c| [c[0] as f32 / raw.scale, c[1] as f32 / raw.scale])
                            .collect()
                    })
                    .collect();
            let mut bbox = [180f32, 90f32, -180f32, -90f32];
            for p in rings.iter().flatten() {
                bbox[0] = bbox[0].min(p[0]);
                bbox[1] = bbox[1].min(p[1]);
                bbox[2] = bbox[2].max(p[0]);
                bbox[3] = bbox[3].max(p[1]);
            }
            Area {
                code: format!("{prefix}{}", it.c),
                name: it.n,
                rings,
                bbox,
            }
        })
        .collect();
    Layer { areas }
}

fn layer(l: L) -> &'static Layer {
    static CELLS: [OnceLock<Layer>; 6] = [const { OnceLock::new() }; 6];
    let (i, src, prefix) = match l {
        L::Monde => (0, include_str!("../assets/maps/monde.json"), ""),
        L::Lacs => (1, include_str!("../assets/maps/lacs.json"), "lac:"),
        L::Fleuves => (2, include_str!("../assets/maps/fleuves.json"), "fleuve:"),
        L::FrReg => (
            3,
            include_str!("../assets/maps/france-regions.json"),
            "fr-reg:",
        ),
        L::FrDep => (
            4,
            include_str!("../assets/maps/france-departements.json"),
            "fr-dep:",
        ),
        L::FrAnc => (
            5,
            include_str!("../assets/maps/france-regions-1960.json"),
            "fr-anc:",
        ),
    };
    CELLS[i].get_or_init(|| parse_layer(src, prefix))
}

/// Époques des fonds historiques : clé du fichier, libellé.
pub const EPOQUES: [(&str, &str); 29] = [
    ("-3000", "3000 av. J.-C."),
    ("-1500", "1500 av. J.-C."),
    ("-500", "500 av. J.-C."),
    ("-323", "323 av. J.-C. · mort d'Alexandre"),
    ("-200", "200 av. J.-C."),
    ("-1", "Début de notre ère · Auguste"),
    ("100", "Vers 100 · Empire romain à son apogée"),
    ("200", "200"),
    ("400", "400"),
    ("500", "500 · après la chute de Rome"),
    ("700", "700"),
    ("800", "800 · Charlemagne"),
    ("1000", "1000"),
    ("1200", "1200"),
    ("1279", "1279 · Empire mongol"),
    ("1400", "1400"),
    ("1492", "1492"),
    ("1530", "1530"),
    ("1600", "1600"),
    ("1700", "1700"),
    ("1783", "1783"),
    ("1815", "1815 · Congrès de Vienne"),
    ("1880", "1880"),
    ("1914", "1914"),
    ("1920", "1920"),
    ("1938", "1938"),
    ("1945", "1945"),
    ("1960", "1960"),
    ("1994", "1994"),
];

pub const SANS_FRONTIERES: &str = "sans-frontieres";

pub fn epoque_label(key: &str) -> &'static str {
    if key == SANS_FRONTIERES {
        return "Sans frontières politiques";
    }
    EPOQUES
        .iter()
        .find(|e| e.0 == key)
        .map(|e| e.1)
        .unwrap_or("")
}

macro_rules! epoques_src {
    ($($k:literal),*) => {
        fn epoque_src(key: &str) -> Option<(usize, &'static str)> {
            let all: &[(&str, &str)] = &[$(($k, include_str!(concat!("../assets/maps/epoques/", $k, ".json")))),*];
            all.iter().position(|e| e.0 == key).map(|i| (i, all[i].1))
        }
    };
}
epoques_src!(
    "-3000", "-1500", "-500", "-323", "-200", "-1", "100", "200", "400", "500", "700", "800",
    "1000", "1200", "1279", "1400", "1492", "1530", "1600", "1700", "1783", "1815", "1880", "1914",
    "1920", "1938", "1945", "1960", "1994"
);

/// Fond d'une époque (États et peuples de ce moment), lu à la première demande.
pub fn epoque_layer(key: &str) -> Option<&'static Layer> {
    static NEUTRE: Layer = Layer { areas: Vec::new() };
    if key == SANS_FRONTIERES {
        return Some(&NEUTRE);
    }
    static CELLS: [OnceLock<Layer>; 29] = [const { OnceLock::new() }; 29];
    let (i, src) = epoque_src(key)?;
    Some(CELLS[i].get_or_init(|| parse_layer(src, "")))
}

/// Peuples sans État (chasseurs-cueilleurs, cultures…) : terres non teintées, sans nom.
fn is_culture(name: &str) -> bool {
    let n = name.to_lowercase();
    n.is_empty()
        || [
            "hunter",
            "gatherer",
            "culture",
            "peoples",
            "farmers",
            "nomads",
            "fishers",
            "fichers",
            "pastoral",
            "complex",
            "foraging",
            "shellfish",
            "tribes",
        ]
        .iter()
        .any(|k| n.contains(k))
}

/// Les régions qu'on peut colorier sur ce fond (les plus fines d'abord).
fn layers_of(fond: Fond, epoque: Option<&str>) -> Vec<&'static Layer> {
    match (fond.france(), epoque.and_then(epoque_layer)) {
        (Some(fr), _) => vec![fr, layer(L::Monde)],
        (None, Some(e)) => vec![e],
        (None, None) => vec![layer(L::Monde)],
    }
}

pub fn find_area(fond: Fond, code: &str) -> Option<&'static Area> {
    if let Some(rest) = code.strip_prefix('h') {
        let (key, _) = rest.split_once(':')?;
        return epoque_layer(key)?.areas.iter().find(|a| a.code == code);
    }
    layers_of(fond, None)
        .into_iter()
        .flat_map(|l| l.areas.iter())
        .find(|a| a.code == code)
}

pub fn area_name(fond: Fond, code: &str) -> String {
    find_area(fond, code)
        .map(|a| a.name.clone())
        .unwrap_or_else(|| code.to_string())
}

/// Minuscules, sans accents ni ponctuation : « Île-de-France » → « ile de france ».
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => out.push('a'),
            'é' | 'è' | 'ê' | 'ë' => out.push('e'),
            'î' | 'ï' | 'í' | 'ì' | 'ı' => out.push('i'),
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' | 'ø' => out.push('o'),
            'ù' | 'û' | 'ü' | 'ú' => out.push('u'),
            'ç' => out.push('c'),
            'ñ' => out.push('n'),
            'ş' | 'š' | 'ś' => out.push('s'),
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            '-' | '\'' | '’' | '.' | '(' | ')' | ',' => out.push(' '),
            c => out.push(c),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Pays ou régions dont le nom correspond.
pub fn search_areas(m: &MapProps, q: &str) -> Vec<(&'static Area, u8)> {
    let q = fold(q);
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(&Area, u8)> = layers_of(m.fond, m.epoque.as_deref())
        .into_iter()
        .flat_map(|l| l.areas.iter())
        .filter_map(|a| {
            if is_culture(&a.name) {
                return None;
            }
            let n = fold(&a.name);
            let s = if n == q {
                0
            } else if n.starts_with(&q) {
                1
            } else if n.contains(&q) {
                2
            } else {
                return None;
            };
            Some((a, s))
        })
        .collect();
    hits.sort_by_key(|h| h.1);
    hits.truncate(6);
    hits
}

#[derive(Clone, Debug)]
pub struct Place {
    pub name: String,
    /// Pays, ou époque pour un lieu historique.
    pub detail: String,
    pub lat: f32,
    pub lon: f32,
    pub historic: bool,
    rank: u8,
    keys: Vec<String>,
}

fn places() -> &'static [Place] {
    static P: OnceLock<Vec<Place>> = OnceLock::new();
    P.get_or_init(|| {
        let countries: HashMap<&str, &str> = layer(L::Monde)
            .areas
            .iter()
            .map(|a| (a.code.as_str(), a.name.as_str()))
            .collect();
        let mut v = Vec::new();
        for line in include_str!("../assets/maps/historique.tsv").lines() {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() < 5 {
                continue;
            }
            let mut keys = vec![fold(c[0])];
            keys.extend(c[1].split(';').map(fold));
            v.push(Place {
                name: c[0].into(),
                detail: c[2].into(),
                lat: c[3].parse().unwrap_or(0.0),
                lon: c[4].parse().unwrap_or(0.0),
                historic: true,
                rank: 0,
                keys,
            });
        }
        for line in include_str!("../assets/maps/villes.tsv").lines() {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() < 6 {
                continue;
            }
            let mut keys = vec![fold(c[0])];
            if c[1] != c[0] {
                keys.push(fold(c[1]));
            }
            let country = countries.get(c[2]).copied().unwrap_or("");
            v.push(Place {
                name: c[0].into(),
                detail: country.into(),
                lat: c[4].parse().unwrap_or(0.0),
                lon: c[5].parse().unwrap_or(0.0),
                historic: false,
                rank: c[3].parse().unwrap_or(10),
                keys,
            });
        }
        v
    })
}

/// Noms complets uniquement, y compris les variantes locales et historiques.
pub fn exact_place(name: &str) -> Option<Place> {
    let key = fold(name);
    if key.is_empty() {
        return None;
    }
    search_places(name)
        .into_iter()
        .find(|p| p.keys.contains(&key))
}

/// Lieux dont le nom (actuel, ancien ou local) correspond, les plus probables d'abord.
pub fn search_places(q: &str) -> Vec<Place> {
    let q = fold(q);
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(u8, u8, &Place)> = places()
        .iter()
        .filter_map(|p| {
            let mut best = u8::MAX;
            for (i, k) in p.keys.iter().enumerate() {
                // Le nom principal compte plus qu'un nom alternatif.
                let alt = (i > 0) as u8;
                let s = if *k == q {
                    alt
                } else if k.starts_with(&q) {
                    2 + alt
                } else if q.len() >= 3 && k.contains(&q) {
                    4 + alt
                } else {
                    continue;
                };
                best = best.min(s);
            }
            (best != u8::MAX).then_some((best, p.rank, p))
        })
        .collect();
    hits.sort_by_key(|h| (h.0, h.1));
    hits.into_iter().take(8).map(|h| h.2.clone()).collect()
}

// ───────────── Projection (Miller) ─────────────

fn miller(lat: f32) -> f32 {
    let phi = lat.clamp(-85.0, 85.0).to_radians();
    (1.25 * (PI / 4.0 + 0.4 * phi).tan().ln()).to_degrees()
}

fn miller_inv(y: f32) -> f32 {
    (2.5 * (0.8 * y.to_radians()).exp().atan() - 0.625 * PI).to_degrees()
}

/// Passage longitude/latitude ↔ coordonnées dans le cadre de la carte (0..w, 0..h).
#[derive(Clone, Copy, Debug)]
pub struct Proj {
    cx: f32,
    cy: f32,
    k: f32,
    w: f32,
    h: f32,
}

impl Proj {
    pub fn new(view: [f32; 4], w: f32, h: f32) -> Self {
        let (y0, y1) = (miller(view[1]), miller(view[3]));
        let k = (w / (view[2] - view[0]).max(0.01)).min(h / (y1 - y0).max(0.01));
        Self {
            cx: (view[0] + view[2]) * 0.5,
            cy: (y0 + y1) * 0.5,
            k,
            w,
            h,
        }
    }
    pub fn fwd(&self, lon: f32, lat: f32) -> [f32; 2] {
        [
            self.w * 0.5 + (lon - self.cx) * self.k,
            self.h * 0.5 - (miller(lat) - self.cy) * self.k,
        ]
    }
    pub fn inv(&self, x: f32, y: f32) -> [f32; 2] {
        [
            self.cx + (x - self.w * 0.5) / self.k,
            miller_inv(self.cy - (y - self.h * 0.5) / self.k),
        ]
    }
    /// Pixels par degré de longitude.
    pub fn scale(&self) -> f32 {
        self.k
    }
}

fn inside(ring: &[[f32; 2]], p: [f32; 2]) -> bool {
    let mut c = false;
    let n = ring.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (ring[i], ring[j]);
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            c = !c;
        }
        j = i;
    }
    c
}

/// Pays ou région sous un point (longitude, latitude), le plus fin d'abord.
pub fn area_at(m: &MapProps, lonlat: [f32; 2]) -> Option<&'static Area> {
    layers_of(m.fond, m.epoque.as_deref())
        .into_iter()
        .flat_map(|l| l.areas.iter())
        .find(|a| {
            lonlat[0] >= a.bbox[0]
                && lonlat[0] <= a.bbox[2]
                && lonlat[1] >= a.bbox[1]
                && lonlat[1] <= a.bbox[3]
                && a.rings.iter().filter(|r| inside(r, lonlat)).count() % 2 == 1
        })
}

// ───────────── Dessin (SVG) ─────────────

const OCEAN: &str = "#E6F2F8";
const LAND: &str = "#FFFDF8";
const CONTEXT: &str = "#F3EEE4";
const BORDER: &str = "#1A1512";
const RIVER: &str = "#8CC9E6";

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn hex(c: Rgba) -> String {
    format!("#{:02X}{:02X}{:02X}", c.0[0], c.0[1], c.0[2])
}

/// Teinte plus foncée pour écrire un nom par-dessus sa propre couleur.
fn darker(c: Rgba) -> Rgba {
    let k = |v: u8| (v as f32 * 0.62) as u8;
    Rgba::rgb(k(c.0[0]), k(c.0[1]), k(c.0[2]))
}

fn path(rings: &[Vec<[f32; 2]>], pr: &Proj, clip: [f32; 4], closed: bool) -> String {
    let mut d = String::new();
    for r in rings {
        let mut last = [f32::NAN, f32::NAN];
        let mut started = false;
        for p in r {
            let q = pr.fwd(p[0], p[1]);
            // Points trop proches à l'écran : on les saute (même rendu, SVG plus léger).
            if started && (q[0] - last[0]).abs() < 0.6 && (q[1] - last[1]).abs() < 0.6 {
                continue;
            }
            let _ = write!(
                d,
                "{}{:.1} {:.1}",
                if started { "L" } else { "M" },
                q[0],
                q[1]
            );
            last = q;
            started = true;
        }
        if closed && started {
            d.push('Z');
        }
    }
    let _ = clip;
    d
}

fn visible(bbox: [f32; 4], view: [f32; 4]) -> bool {
    bbox[2] >= view[0] && bbox[0] <= view[2] && bbox[3] >= view[1] && bbox[1] <= view[3]
}

/// Point d'étiquette d'une région : centre de son plus grand morceau, à l'écran.
fn label_point(a: &Area, pr: &Proj) -> Option<([f32; 2], f32)> {
    let mut best: Option<([f32; 2], f32, f32)> = None;
    for r in &a.rings {
        let pts: Vec<[f32; 2]> = r.iter().map(|p| pr.fwd(p[0], p[1])).collect();
        let (mut area, mut cx, mut cy) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..pts.len() {
            let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
            let cr = p[0] * q[1] - q[0] * p[1];
            area += cr;
            cx += (p[0] + q[0]) * cr;
            cy += (p[1] + q[1]) * cr;
        }
        if area.abs() < 1e-3 {
            continue;
        }
        let c = [cx / (3.0 * area), cy / (3.0 * area)];
        let (x0, x1) = pts
            .iter()
            .fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p[0]), m.1.max(p[0])));
        if best.is_none_or(|b| area.abs() > b.1) {
            best = Some((c, area.abs(), x1 - x0));
        }
    }
    best.map(|b| (b.0, b.2))
}

/// Quand des batailles ont eu lieu près d'une ville, décaler seulement leurs
/// pictogrammes et relier chacun au lieu réel. Les coordonnées restent intactes.
fn marker_positions(m: &MapProps, pr: &Proj, w: f32, h: f32) -> Vec<[f32; 2]> {
    let mut centers: Vec<_> = m.pins.iter().map(|p| pr.fwd(p.lon, p.lat)).collect();
    for (i, p) in m.pins.iter().enumerate() {
        let [x, y] = centers[i];
        if p.symbol != Symbol::Bataille || x < 0. || x > w || y < 0. || y > h {
            continue;
        }
        let candidates = [
            [0., 0.],
            [24., -26.],
            [-24., -26.],
            [-24., 26.],
            [24., 26.],
            [0., -52.],
            [0., 52.],
        ];
        for [dx, dy] in candidates {
            let (cx, cy) = (x + dx, y + dy);
            if cx < 12. || cx > w - 12. || cy < 12. || cy > h - 12. {
                continue;
            }
            if centers
                .iter()
                .enumerate()
                .all(|(j, q)| i == j || (cx - q[0]).abs() >= 24. || (cy - q[1]).abs() >= 24.)
            {
                centers[i] = [cx, cy];
                break;
            }
        }
    }
    centers
}

/// La carte en SVG autonome de taille w × h (`uid` rend les identifiants uniques dans une page).
pub fn svg(m: &MapProps, w: f32, h: f32, uid: u64) -> String {
    let mut s = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.1}" height="{h:.1}" viewBox="0 0 {w:.1} {h:.1}">"#
    );
    body(&mut s, m, w, h, uid);
    s.push_str("</svg>");
    s
}

/// Couche invisible posée sur la carte pour la lecture sur Workyt : chaque région,
/// zone, flèche et lieu nommé devient une forme cliquable qui porte son nom.
/// Même cadrage et même projection que `body`, pour tomber pile sur le dessin.
pub fn hits(s: &mut String, m: &MapProps, w: f32, h: f32) {
    let k = (w / 600.0).max(h / 900.0).max(0.001);
    let (w, h) = (w / k, h / k);
    let pr = Proj::new(m.view(), w, h);
    let a = pr.inv(0.0, h);
    let b = pr.inv(w, 0.0);
    let shown = [a[0] - 1.0, a[1] - 1.0, b[0] + 1.0, b[1] + 1.0];
    let fills: HashMap<&str, &AreaFill> = m.fills.iter().map(|f| (f.code.as_str(), f)).collect();
    let france = m.fond.france();
    let epoque = if france.is_none() {
        m.epoque.as_deref().and_then(epoque_layer)
    } else {
        None
    };
    let areas: Vec<&Area> = match (france, epoque) {
        (Some(fr), _) => fr.areas.iter().collect(),
        (None, Some(ep)) => ep
            .areas
            .iter()
            .filter(|a| visible(a.bbox, shown) && !is_culture(&a.name))
            .collect(),
        (None, None) => layer(L::Monde)
            .areas
            .iter()
            .filter(|a| visible(a.bbox, shown))
            .collect(),
    };
    let _ = write!(s, r#"<g class="wk-carte" transform="scale({k})">"#);
    for a in areas {
        let d = path(&a.rings, &pr, shown, true);
        if d.is_empty() || a.name.trim().is_empty() {
            continue;
        }
        let fill = fills.get(a.code.as_str());
        let name = fill
            .map(|f| f.label.trim())
            .filter(|l| !l.is_empty())
            .unwrap_or(&a.name);
        let marked = if fill.is_some() { r#" data-wk-marque="1""# } else { "" };
        let _ = write!(
            s,
            r#"<path class="wk-lieu" data-wk-type="region" data-wk-nom="{}"{marked} d="{d}" fill="transparent" fill-rule="evenodd"/>"#,
            esc(name)
        );
    }
    for z in m.zones.iter().filter(|z| !z.name.trim().is_empty() && z.pts.len() >= 2) {
        if z.arrow {
            let pts: Vec<[f32; 2]> = z.pts.iter().map(|p| pr.fwd(p[0], p[1])).collect();
            let line = arrow_path(&pts, z.route);
            let mut d = String::new();
            for (i, [x, y]) in line.iter().enumerate() {
                let _ = write!(d, "{}{x:.1} {y:.1}", if i == 0 { "M" } else { "L" });
            }
            let _ = write!(
                s,
                r#"<path class="wk-lieu" data-wk-type="fleche" data-wk-nom="{}" data-wk-marque="1" d="{d}" fill="none" stroke="transparent" stroke-width="14" stroke-linecap="round"/>"#,
                esc(&z.name)
            );
        } else {
            let d = path(&[z.pts.clone()], &pr, shown, z.pts.len() > 2);
            let _ = write!(
                s,
                r#"<path class="wk-lieu" data-wk-type="zone" data-wk-nom="{}" data-wk-marque="1" d="{d}" fill="transparent" stroke="transparent" stroke-width="8"/>"#,
                esc(&z.name)
            );
        }
    }
    for (p, c) in m.pins.iter().zip(marker_positions(m, &pr, w, h)) {
        if p.name.trim().is_empty() {
            continue;
        }
        let r = if p.symbol == Symbol::Point { 9.0 } else { 13.0 };
        let _ = write!(
            s,
            r#"<circle class="wk-lieu" data-wk-type="lieu" data-wk-nom="{}" data-wk-marque="1" cx="{:.1}" cy="{:.1}" r="{r}" fill="transparent"/>"#,
            esc(&p.name),
            c[0],
            c[1]
        );
    }
    s.push_str("</g>");
}

pub fn body(s: &mut String, m: &MapProps, w: f32, h: f32, uid: u64) {
    // Conserver le rapport du cadre pour que la projection des clics reste identique.
    // Les légendes, les symboles et les flèches suivent la même échelle que le fond.
    let k = (w / 600.0).max(h / 900.0).max(0.001);
    let (w, h) = (w / k, h / k);
    let _ = write!(s, r#"<g transform="scale({k})">"#);
    let view = m.view();
    let pr = Proj::new(view, w, h);
    // Ce qui est vraiment à l'écran (le cadre peut montrer plus que le cadrage demandé).
    let a = pr.inv(0.0, h);
    let b = pr.inv(w, 0.0);
    let shown = [a[0] - 1.0, a[1] - 1.0, b[0] + 1.0, b[1] + 1.0];
    let r = 14.0f32.min(w * 0.1).min(h * 0.1);
    let clip = format!("carte-{uid}");
    let puid = uid.to_string();
    let _ = write!(
        s,
        r#"<defs><clipPath id="{clip}"><rect width="{w:.1}" height="{h:.1}" rx="{r:.1}"/></clipPath>"#
    );
    let mut seen = std::collections::HashSet::new();
    for (p, c) in m.fills.iter().map(|f| (f.pattern, f.color)).chain(
        m.zones
            .iter()
            .filter(|z| !z.arrow)
            .map(|z| (z.pattern, z.color)),
    ) {
        if seen.insert((p, c.0)) {
            pattern_def(s, &puid, p, c);
        }
    }
    let _ = write!(s, r#"</defs><g clip-path="url(#{clip})">"#);
    let _ = write!(
        s,
        r#"<rect width="{w:.1}" height="{h:.1}" fill="{OCEAN}"/>"#
    );
    // Quadrillage discret.
    let span = shown[2] - shown[0];
    let step = if span > 150.0 {
        30.0
    } else if span > 60.0 {
        10.0
    } else if span > 20.0 {
        5.0
    } else if span > 6.0 {
        2.0
    } else {
        1.0
    };
    let mut grid = String::new();
    let mut lon = (shown[0] / step).ceil() * step;
    while lon <= shown[2] {
        let x = pr.fwd(lon, 0.0)[0];
        let _ = write!(grid, "M{x:.1} 0V{h:.1}");
        lon += step;
    }
    let mut lat = (shown[1].max(-80.0) / step).ceil() * step;
    while lat <= shown[3].min(84.0) {
        let y = pr.fwd(0.0, lat)[1];
        let _ = write!(grid, "M0 {y:.1}H{w:.1}");
        lat += step;
    }
    let _ = write!(
        s,
        r##"<path d="{grid}" stroke="#FFFFFF" stroke-width="1" fill="none" opacity="0.9"/>"##
    );

    let fills: HashMap<&str, &AreaFill> = m.fills.iter().map(|f| (f.code.as_str(), f)).collect();
    let france = m.fond.france();
    let epoque = if france.is_none() {
        m.epoque.as_deref().and_then(epoque_layer)
    } else {
        None
    };
    let neutral = france.is_none() && m.epoque.as_deref() == Some(SANS_FRONTIERES);
    let world_fill = if france.is_some() { CONTEXT } else { LAND };
    let lw = (pr.scale() * 0.02).clamp(0.5, 1.0);
    // Pays.
    let mut d_plain = String::new();
    if let Some(ep) = epoque {
        // Terres d'aujourd'hui, sans frontières : le fond sous les États de l'époque.
        let mut land = String::new();
        for a in layer(L::Monde)
            .areas
            .iter()
            .filter(|a| visible(a.bbox, shown))
        {
            land.push_str(&path(&a.rings, &pr, shown, true));
        }
        let stroke = if neutral { "none" } else { BORDER };
        let _ = write!(
            s,
            r#"<path d="{land}" fill="{LAND}" fill-rule="nonzero" stroke="{stroke}" stroke-opacity="0.18" stroke-width="0.5"/>"#
        );
        const TINTS: [&str; 8] = [
            "#FBE3CF", "#DCEFF7", "#E3F3D8", "#F3E1F5", "#FFF1C7", "#E5E4F7", "#F8DDE1", "#D9F1EC",
        ];
        let mut borders = String::new();
        for a in ep.areas.iter().filter(|a| visible(a.bbox, shown)) {
            let d = path(&a.rings, &pr, shown, true);
            if let Some(f) = fills.get(a.code.as_str()) {
                fill_area(s, &d, f.color, f.pattern, &puid, LAND, "");
            } else if m.tints && !is_culture(&a.name) {
                let h = a
                    .name
                    .bytes()
                    .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
                let _ = write!(
                    s,
                    r#"<path d="{d}" fill="{}" fill-rule="evenodd"/>"#,
                    TINTS[(h % 8) as usize]
                );
            }
            if !is_culture(&a.name) {
                borders.push_str(&d);
            }
        }
        let _ = write!(
            s,
            r#"<path d="{borders}" fill="none" stroke="{BORDER}" stroke-opacity="0.5" stroke-width="{:.2}" stroke-linejoin="round"/>"#,
            lw * 1.2
        );
    }
    for a in layer(L::Monde)
        .areas
        .iter()
        .filter(|a| epoque.is_none() && visible(a.bbox, shown))
    {
        if let Some(f) = fills.get(a.code.as_str()) {
            let extra = format!(
                r#"stroke="{BORDER}" stroke-opacity="0.35" stroke-width="{lw:.2}" stroke-linejoin="round""#
            );
            fill_area(
                s,
                &path(&a.rings, &pr, shown, true),
                f.color,
                f.pattern,
                &puid,
                LAND,
                &extra,
            );
        } else {
            d_plain.push_str(&path(&a.rings, &pr, shown, true));
        }
    }
    if epoque.is_none() {
        let _ = write!(
            s,
            r#"<path d="{d_plain}" fill="{world_fill}" fill-rule="evenodd" stroke="{BORDER}" stroke-opacity="0.3" stroke-width="{lw:.2}" stroke-linejoin="round"/>"#
        );
    }
    // Régions françaises par-dessus.
    if let Some(fr) = france {
        let mut d = String::new();
        for a in &fr.areas {
            if let Some(f) = fills.get(a.code.as_str()) {
                fill_area(
                    s,
                    &path(&a.rings, &pr, shown, true),
                    f.color,
                    f.pattern,
                    &puid,
                    LAND,
                    "",
                );
            } else {
                let _ = write!(
                    s,
                    r#"<path d="{}" fill="{LAND}"/>"#,
                    path(&a.rings, &pr, shown, true)
                );
            }
            d.push_str(&path(&a.rings, &pr, shown, true));
        }
        let fw = if m.fond == Fond::FranceDepartements {
            0.6
        } else {
            0.9
        };
        let _ = write!(
            s,
            r#"<path d="{d}" fill="none" stroke="{BORDER}" stroke-opacity="0.45" stroke-width="{fw}" stroke-linejoin="round"/>"#
        );
    }
    // Lacs et fleuves.
    if m.rivers {
        let mut d = String::new();
        for a in layer(L::Lacs)
            .areas
            .iter()
            .filter(|a| visible(a.bbox, shown))
        {
            d.push_str(&path(&a.rings, &pr, shown, true));
        }
        let _ = write!(
            s,
            r#"<path d="{d}" fill="{OCEAN}" stroke="{RIVER}" stroke-width="0.6"/>"#
        );
        let mut d = String::new();
        for a in layer(L::Fleuves)
            .areas
            .iter()
            .filter(|a| visible(a.bbox, shown))
        {
            d.push_str(&path(&a.rings, &pr, shown, false));
        }
        let rw = (pr.scale() * 0.025).clamp(0.6, 1.4);
        let _ = write!(
            s,
            r#"<path d="{d}" fill="none" stroke="{RIVER}" stroke-width="{rw:.2}" stroke-linecap="round" stroke-linejoin="round"/>"#
        );
    }
    // Zones dessinées.
    for z in m.zones.iter().filter(|z| !z.arrow) {
        if z.pts.len() < 2 {
            continue;
        }
        let d = path(&[z.pts.clone()], &pr, shown, z.pts.len() > 2);
        let c = hex(z.color);
        let dash = if z.dashed {
            r#" stroke-dasharray="8 5""#
        } else {
            ""
        };
        match z.pattern {
            Pattern::Plein => {
                let _ = write!(
                    s,
                    r#"<path d="{d}" fill="{c}" fill-opacity="0.28" stroke="{c}" stroke-width="2.2" stroke-linejoin="round"{dash}/>"#
                );
            }
            Pattern::Contour => {
                let _ = write!(
                    s,
                    r#"<path d="{d}" fill="none" stroke="{c}" stroke-width="2.8" stroke-linejoin="round"{dash}/>"#
                );
            }
            p => {
                let _ = write!(
                    s,
                    r#"<path d="{d}" fill="url(#{})" stroke="{c}" stroke-width="2.2" stroke-linejoin="round"{dash}/>"#,
                    pattern_id(&puid, p, z.color)
                );
            }
        }
    }
    // Flèches.
    for z in m.zones.iter().filter(|z| z.arrow && z.pts.len() >= 2) {
        let pts: Vec<[f32; 2]> = z.pts.iter().map(|p| pr.fwd(p[0], p[1])).collect();
        draw_arrow(s, &pts, z.color, z.style, z.dashed, z.route);
    }
    // Noms des régions.
    let halo =
        r##"paint-order="stroke" stroke="#FFFDF8" stroke-width="3" stroke-linejoin="round""##;
    if m.labels {
        let fs = if m.fond == Fond::FranceDepartements {
            8.0
        } else {
            9.5
        };
        let source: Vec<&Area> = match (france, epoque) {
            (Some(fr), _) => fr.areas.iter().collect(),
            (None, Some(ep)) => ep
                .areas
                .iter()
                .filter(|a| visible(a.bbox, shown) && !is_culture(&a.name))
                .collect(),
            (None, None) => layer(L::Monde)
                .areas
                .iter()
                .filter(|a| visible(a.bbox, shown))
                .collect(),
        };
        for a in source {
            if let Some((c, width)) = label_point(a, &pr) {
                let need = a.name.chars().count() as f32 * fs * 0.55;
                if width < need * 0.8 || c[0] < 0.0 || c[0] > w || c[1] < 0.0 || c[1] > h {
                    continue;
                }
                // Un lieu placé (et son nom) passe avant le nom de la région.
                let crowded = m.pins.iter().any(|p| {
                    let q = pr.fwd(p.lon, p.lat);
                    let len = 12.0 + p.name.chars().count() as f32 * 7.5;
                    let (x0, x1) = if q[0] < w - 90.0 {
                        (q[0] - 8.0, q[0] + len)
                    } else {
                        (q[0] - len, q[0] + 8.0)
                    };
                    (q[1] - c[1]).abs() < 16.0 && x1 > c[0] - need * 0.5 && x0 < c[0] + need * 0.5
                });
                if crowded {
                    continue;
                }
                let _ = write!(
                    s,
                    r##"<text class="wk-nom" x="{:.1}" y="{:.1}" font-family="Montserrat" font-size="{fs}" fill="#635E5A" text-anchor="middle" {halo}>{}</text>"##,
                    c[0],
                    c[1] + fs * 0.35,
                    esc(&a.name)
                );
            }
        }
    }
    // Noms des zones, au centre de leur contour.
    // Le nom d'une flèche est dans la légende : sur la carte il se chevaucherait avec les autres.
    for z in m.zones.iter().filter(|z| {
        !z.name.is_empty()
            && (z.pts.len() > 2 && !z.arrow || (z.arrow && !m.legend && z.pts.len() >= 2))
    }) {
        let n = z.pts.len() as f32;
        let c = if z.arrow {
            let controls: Vec<_> = z.pts.iter().map(|p| pr.fwd(p[0], p[1])).collect();
            let path = arrow_path(&controls, z.route);
            let [x, y] = path[path.len() / 2];
            [x, y - 10.0]
        } else {
            let (lo, la) = z
                .pts
                .iter()
                .fold((0.0, 0.0), |acc, p| (acc.0 + p[0] / n, acc.1 + p[1] / n));
            pr.fwd(lo, la)
        };
        let _ = write!(
            s,
            r##"<text class="wk-nom" x="{:.1}" y="{:.1}" font-family="Funnel Display" font-size="15" fill="{}" text-anchor="middle" {halo}>{}</text>"##,
            c[0],
            c[1],
            hex(darker(z.color)),
            esc(&z.name)
        );
    }
    // Lieux : les points d'abord, puis les noms, placés à droite, à gauche ou décalés pour ne pas se chevaucher.
    let mut taken: Vec<[f32; 4]> = Vec::new();
    let markers = marker_positions(m, &pr, w, h);
    for (p, c) in m.pins.iter().zip(&markers) {
        let [x, y] = pr.fwd(p.lon, p.lat);
        if [x, y] != *c {
            let color = hex(p.color);
            let _ = write!(
                s,
                r#"<path d="M{x:.1} {y:.1}L{:.1} {:.1}" fill="none" stroke="{color}" stroke-width="1.4"/><circle cx="{x:.1}" cy="{y:.1}" r="2" fill="{color}"/>"#,
                c[0], c[1]
            );
        }
    }
    for (p, c) in m.pins.iter().zip(&markers) {
        symbol_svg(s, p.symbol, c[0], c[1], p.color);
        let r = if p.symbol == Symbol::Point { 6.0 } else { 11.0 };
        taken.push([c[0] - r, c[1] - r, c[0] + r, c[1] + r]);
    }
    let overlaps = |r: &[f32; 4], taken: &[[f32; 4]]| {
        taken
            .iter()
            .any(|t| r[0] < t[2] && r[2] > t[0] && r[1] < t[3] && r[3] > t[1])
    };
    for (i, p) in m.pins.iter().enumerate() {
        if p.name.is_empty() {
            continue;
        }
        let c = markers[i];
        let len = p.name.chars().count() as f32 * 7.6;
        let others: Vec<[f32; 4]> = taken
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != i)
            .map(|(_, r)| *r)
            .collect();
        let g = if p.symbol == Symbol::Point { 9.0 } else { 14.0 };
        let options = [
            (g, 0.0, true),
            (-g, 0.0, false),
            (g, 15.0, true),
            (g, -15.0, true),
            (-g, 15.0, false),
            (-g, -15.0, false),
        ];
        let prefer_left = c[0] > w - len - 20.0;
        let mut chosen = None;
        for (dx, dy, right) in options
            .iter()
            .copied()
            .filter(|o| !prefer_left || !o.2)
            .chain(options.iter().copied().filter(|o| prefer_left && o.2))
        {
            let x0 = if right { c[0] + dx } else { c[0] + dx - len };
            let r = [x0, c[1] + dy - 8.0, x0 + len, c[1] + dy + 6.0];
            if !overlaps(&r, &others) {
                chosen = Some((dx, dy, right, r));
                break;
            }
        }
        let (dx, dy, right, r) = chosen.unwrap_or_else(|| {
            let right = !prefer_left;
            let x0 = if right { c[0] + 9.0 } else { c[0] - 9.0 - len };
            (
                if right { 9.0 } else { -9.0 },
                0.0,
                right,
                [x0, c[1] - 8.0, x0 + len, c[1] + 6.0],
            )
        });
        taken.push(r);
        let anchor = if right { "start" } else { "end" };
        let _ = write!(
            s,
            r##"<text class="wk-nom" x="{:.1}" y="{:.1}" font-family="Montserrat" font-weight="700" font-size="12" fill="#1A1512" text-anchor="{anchor}" {halo}>{}</text>"##,
            c[0] + dx,
            c[1] + dy + 4.0,
            esc(&p.name)
        );
    }
    // Titre : une étiquette blanche en haut à gauche, comme les cartes du site.
    if !m.title.trim().is_empty() {
        let tw = m.title.chars().count() as f32 * 9.2 + 28.0;
        let _ = write!(
            s,
            r##"<rect x="12" y="12" width="{tw:.1}" height="36" rx="12" fill="#FFFFFF" stroke="#1A1512" stroke-opacity="0.08"/><text x="26" y="36" font-family="Funnel Display" font-size="18" fill="#1A1512">{}</text>"##,
            esc(&m.title)
        );
    }
    // Légende.
    #[derive(Clone, Copy)]
    enum Key {
        Zone(Pattern, bool),
        Fill(Pattern),
        Arrow(ArrowStyle, bool),
        Sym(Symbol),
    }
    let mut entries: Vec<(String, Rgba, Key)> = m
        .zones
        .iter()
        .filter(|z| !z.name.is_empty())
        .map(|z| {
            (
                z.name.clone(),
                z.color,
                if z.arrow {
                    Key::Arrow(z.style, z.dashed)
                } else {
                    Key::Zone(z.pattern, z.dashed)
                },
            )
        })
        .collect();
    entries.extend(
        m.fills
            .iter()
            .filter(|f| !f.label.is_empty())
            .map(|f| (f.label.clone(), f.color, Key::Fill(f.pattern))),
    );
    // Un symbole autre que le point entre une fois dans la légende.
    let mut syms = Vec::new();
    for p in m
        .pins
        .iter()
        .filter(|p| p.symbol != Symbol::Point && p.symbol != Symbol::Capitale)
    {
        if !syms.contains(&p.symbol) {
            syms.push(p.symbol);
            entries.push((p.symbol.label().to_string(), p.color, Key::Sym(p.symbol)));
        }
    }
    if m.pins.iter().any(|p| p.symbol == Symbol::Capitale) {
        let c = m
            .pins
            .iter()
            .find(|p| p.symbol == Symbol::Capitale)
            .map(|p| p.color)
            .unwrap_or(Rgba::hex(0x1A1512));
        entries.push(("Capitale".into(), c, Key::Sym(Symbol::Capitale)));
    }
    let mut names = std::collections::HashSet::new();
    entries.retain(|e| names.insert(e.0.clone()));
    if m.legend && !entries.is_empty() {
        let lw = entries
            .iter()
            .map(|e| e.0.chars().count())
            .max()
            .unwrap_or(4) as f32
            * 6.6
            + 44.0;
        let lh = entries.len() as f32 * 20.0 + 16.0;
        let (x, y) = (12.0, h - lh - 12.0);
        let _ = write!(
            s,
            r##"<rect x="{x}" y="{y:.1}" width="{lw:.1}" height="{lh:.1}" rx="12" fill="#FFFFFF" stroke="#1A1512" stroke-opacity="0.08"/>"##
        );
        for (i, (name, col, zone)) in entries.iter().enumerate() {
            let _: &Key = zone;
            let yy = y + 12.0 + i as f32 * 20.0;
            let c = hex(*col);
            let sw = format!("M{:.1} {yy:.1}h16v12h-16Z", x + 12.0);
            match zone {
                Key::Zone(Pattern::Plein, dashed) => {
                    let dash = if *dashed {
                        r#" stroke-dasharray="3 2""#
                    } else {
                        ""
                    };
                    let _ = write!(
                        s,
                        r#"<path d="{sw}" fill="{c}" fill-opacity="0.28" stroke="{c}" stroke-width="1.6"{dash}/>"#
                    );
                }
                Key::Zone(p, _) | Key::Fill(p) => fill_area(s, &sw, *col, *p, &puid, LAND, ""),
                Key::Arrow(style, dashed) => {
                    arrow_svg(
                        s,
                        &[[x + 8.0, yy + 6.0], [x + 31.0, yy + 6.0]],
                        *col,
                        *style,
                        *dashed,
                    );
                }
                Key::Sym(sym) => {
                    let _ = write!(
                        s,
                        r#"<g transform="translate({:.1} {:.1}) scale(0.62)">"#,
                        x + 20.0,
                        yy + 6.0
                    );
                    symbol_svg(s, *sym, 0.0, 0.0, *col);
                    s.push_str("</g>");
                }
            }
            let _ = write!(
                s,
                r##"<text x="{:.1}" y="{:.1}" font-family="Montserrat" font-size="11" fill="#1A1512">{}</text>"##,
                x + 36.0,
                yy + 10.0,
                esc(name)
            );
        }
    }
    // Sources (obligatoire pour les contours de l'IGN, courtois pour Natural Earth).
    let credit = if france.is_some() {
        "IGN Admin Express · Natural Earth"
    } else if neutral {
        "Sans frontières politiques · Natural Earth"
    } else if epoque.is_some() {
        "Frontières : historical-basemaps (GPL-3.0), approximatives · Natural Earth"
    } else {
        "Natural Earth"
    };
    let _ = write!(
        s,
        r##"<text x="{:.1}" y="{:.1}" font-family="Montserrat" font-size="7.5" fill="#1A1512" fill-opacity="0.45" text-anchor="end">{credit}</text>"##,
        w - 10.0,
        h - 8.0
    );
    s.push_str("</g>");
    let _ = write!(
        s,
        r##"<rect x="0.5" y="0.5" width="{:.1}" height="{:.1}" rx="{r:.1}" fill="none" stroke="#1A1512" stroke-opacity="0.12"/>"##,
        w - 1.0,
        h - 1.0
    );
    s.push_str("</g>");
}

/// Image de la carte (fond transparent hors des coins arrondis), `px` pour le plus grand côté.
pub fn rasterize(m: &MapProps, w: f32, h: f32, px: u32) -> Option<egui::ColorImage> {
    use resvg::{tiny_skia, usvg};
    let src = svg(m, w, h, 0);
    let db = crate::fonts::export_db();
    let resolver = usvg::FontdbResolver::new(move || db.clone());
    let resolvers = usvg::Resolvers {
        font: &resolver,
        ..Default::default()
    };
    let tree = usvg::Tree::from_str(&src, &usvg::Options::default(), &resolvers).ok()?;
    let scale = px as f32 / w.max(h);
    let (pw, ph) = (
        (w * scale).ceil().max(1.0) as u32,
        (h * scale).ceil().max(1.0) as u32,
    );
    let mut pix = tiny_skia::Pixmap::new(pw, ph)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pix.as_mut(),
    );
    Some(egui::ColorImage::from_rgba_premultiplied(
        [pw as usize, ph as usize],
        pix.data(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_by_modern_and_old_names() {
        let p = &search_places("Paris")[0];
        assert_eq!(p.name, "Paris");
        assert!(
            (p.lat - 48.86).abs() < 0.1 && (p.lon - 2.35).abs() < 0.1,
            "{p:?}"
        );
        let c = &search_places("constantinople")[0];
        assert!(c.historic && (c.lat - 41.0).abs() < 0.1 && (c.lon - 28.98).abs() < 0.1);
        assert_eq!(search_places("Byzance")[0].name, "Byzance");
        assert_eq!(search_places("lutece")[0].name, "Lutèce");
        // Nom français des villes étrangères.
        assert!(
            search_places("Londres")
                .iter()
                .any(|p| p.detail.contains("Royaume")),
            "{:?}",
            search_places("Londres")
        );
    }

    #[test]
    fn projection_round_trips() {
        let pr = Proj::new(Fond::Europe.view(), 800.0, 600.0);
        let q = pr.fwd(2.35, 48.86);
        let back = pr.inv(q[0], q[1]);
        assert!((back[0] - 2.35).abs() < 1e-3 && (back[1] - 48.86).abs() < 1e-3);
    }

    #[test]
    fn click_finds_the_country_or_region() {
        let m = |f| MapProps::new(f);
        assert_eq!(
            area_at(&m(Fond::Monde), [2.35, 46.5]).map(|a| a.name.as_str()),
            Some("France")
        );
        assert_eq!(
            area_at(&m(Fond::Europe), [12.5, 42.0]).map(|a| a.name.as_str()),
            Some("Italie")
        );
        assert_eq!(
            area_at(&m(Fond::FranceRegions), [2.35, 48.86]).map(|a| a.code.as_str()),
            Some("fr-reg:11")
        );
        assert!(
            area_at(&m(Fond::Monde), [-30.0, 30.0]).is_none(),
            "en plein océan"
        );
        assert_eq!(
            search_areas(&m(Fond::FranceRegions), "bretagne")[0].0.code,
            "fr-reg:53"
        );
        // À l'époque romaine, Rome est dans l'Empire romain.
        let mut r = m(Fond::Mediterranee);
        r.epoque = Some("100".into());
        assert_eq!(
            area_at(&r, [12.5, 41.9]).map(|a| a.name.as_str()),
            Some("Empire romain")
        );
    }

    #[test]
    fn svg_is_valid() {
        let mut m = MapProps::new(Fond::Mediterranee);
        m.title = "L'Empire romain".into();
        m.pins.push(Pin {
            name: "Rome".into(),
            lat: 41.9,
            lon: 12.5,
            color: Rgba::hex(0xFF6A1A),
            symbol: Symbol::Bataille,
        });
        m.zones.push(Zone {
            name: "Empire".into(),
            pts: vec![[-5.0, 36.0], [30.0, 31.0], [36.0, 40.0], [0.0, 47.0]],
            color: Rgba::hex(0xE5484D),
            pattern: Pattern::Hachures,
            dashed: true,
            arrow: false,
            route: false,
            style: ArrowStyle::Simple,
        });
        let img = rasterize(&m, 640.0, 400.0, 640).expect("rendu");
        assert_eq!(img.width(), 640);
    }
}

/// Nom du lieu connu le plus proche d'un clic (à `tol` degrés près), pour nommer un point posé à la main.
pub fn nearest_place(lonlat: [f32; 2], tol: f32, max_rank: u8) -> Option<Place> {
    let k = lonlat[1].to_radians().cos().max(0.2);
    places()
        .iter()
        .filter(|p| p.historic || p.rank <= max_rank)
        .map(|p| {
            let dx = (p.lon - lonlat[0]) * k;
            let dy = p.lat - lonlat[1];
            ((dx * dx + dy * dy).sqrt(), p)
        })
        .filter(|(d, _)| *d <= tol)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p)| p.clone())
}

/// La carte qui va avec un nom : pays, région, département, État d'une époque ou lieu.
/// « France » → les régions ; « Bretagne » → la région coloriée ; « Empire romain » → le
/// fond de l'époque où il est le plus étendu ; « Paris » → les départements autour, un point.
pub fn map_for(q: &str) -> Option<MapProps> {
    let f = fold(q);
    if f.chars().count() < 3 {
        return None;
    }
    let orange = Rgba::hex(0xFF6A1A);
    let pad = |b: [f32; 4], k: f32, min: f32| {
        let mx = ((b[2] - b[0]) * k).max(min);
        let my = ((b[3] - b[1]) * k).max(min * 0.7);
        [
            (b[0] - mx).max(-180.0),
            (b[1] - my).max(-80.0),
            (b[2] + mx).min(180.0),
            (b[3] + my).min(84.0),
        ]
    };
    let fill = |m: &mut MapProps, a: &Area| {
        m.fills.push(AreaFill {
            code: a.code.clone(),
            color: orange,
            label: String::new(),
            pattern: Pattern::Plein,
        })
    };
    if f == "france" || f == "la france" {
        let mut m = MapProps::new(Fond::FranceRegions);
        m.title = "La France".into();
        return Some(m);
    }
    for (l, fond) in [
        (L::FrReg, Fond::FranceRegions),
        (L::FrDep, Fond::FranceDepartements),
    ] {
        if let Some(a) = layer(l).areas.iter().find(|a| fold(&a.name) == f) {
            let mut m = MapProps::new(fond);
            fill(&mut m, a);
            m.view = Some(pad(a.bbox, 0.35, 0.6));
            m.title = a.name.clone();
            // Paris est aussi un département : la ville garde son point.
            if let Some(p) = search_places(q)
                .into_iter()
                .find(|p| !p.historic && fold(&p.name) == f)
            {
                m.view = Some(pad(a.bbox, 1.2, 0.5));
                m.fills[0].color = Rgba::hex(0xFFD2B3);
                m.pins.push(Pin {
                    name: p.name.clone(),
                    lat: p.lat,
                    lon: p.lon,
                    color: orange,
                    symbol: Symbol::Capitale,
                });
            }
            return Some(m);
        }
    }
    if let Some(a) = layer(L::Monde).areas.iter().find(|a| fold(&a.name) == f) {
        let mut m = MapProps::new(Fond::Monde);
        fill(&mut m, a);
        if a.bbox[2] - a.bbox[0] < 300.0 {
            m.view = Some(pad(a.bbox, 0.4, 3.0));
        }
        m.labels = true;
        m.title = a.name.clone();
        return Some(m);
    }
    // Un État d'autrefois : l'époque où il est le plus étendu.
    let mut best: Option<(&str, &Area, f32)> = None;
    for (key, _) in EPOQUES {
        if let Some(l) = epoque_layer(key) {
            for a in l
                .areas
                .iter()
                .filter(|a| !is_culture(&a.name) && fold(&a.name) == f)
            {
                let size = (a.bbox[2] - a.bbox[0]) * (a.bbox[3] - a.bbox[1]);
                if best.is_none_or(|b| size > b.2) {
                    best = Some((key, a, size));
                }
            }
        }
    }
    if let Some((key, a, _)) = best {
        let mut m = MapProps::new(Fond::Monde);
        m.epoque = Some(key.to_string());
        m.labels = true;
        m.rivers = false;
        fill(&mut m, a);
        m.fills[0].label = a.name.clone();
        m.view = Some(pad(a.bbox, 0.2, 3.0));
        let when = epoque_label(key).split(" · ").next().unwrap_or(key);
        m.title = format!("{} · {}", a.name, when);
        return Some(m);
    }
    // Un lieu.
    let p = search_places(q).into_iter().find(|p| fold(&p.name) == f)?;
    let in_france = !p.historic && (-5.5..10.0).contains(&p.lon) && (41.0..51.5).contains(&p.lat);
    let mut m = if in_france {
        let mut m = MapProps::new(Fond::FranceDepartements);
        m.view = Some([p.lon - 1.6, p.lat - 1.0, p.lon + 1.6, p.lat + 1.0]);
        m
    } else {
        let mut m = MapProps::new(Fond::Monde);
        m.view = Some([p.lon - 7.0, p.lat - 4.5, p.lon + 7.0, p.lat + 4.5]);
        m.labels = true;
        m
    };
    m.pins.push(Pin {
        name: p.name.clone(),
        lat: p.lat,
        lon: p.lon,
        color: orange,
        symbol: Symbol::Capitale,
    });
    m.title = p.name.clone();
    Some(m)
}

/// Le nom de lieu sous le curseur dans un texte (jusqu'à 4 mots : « Pays de la Loire »).
/// `byte` : position dans le texte brut. Rend le nom tel qu'écrit.
pub fn place_in(text: &str, byte: usize) -> Option<String> {
    let is_word = |c: char| c.is_alphanumeric() || c == '-' || c == '\'' || c == '’';
    let mut words: Vec<(usize, usize)> = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        match (is_word(c), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                words.push((s, i));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        words.push((s, text.len()));
    }
    let k = words.iter().position(|w| w.0 <= byte && byte <= w.1)?;
    let clean = |s: &str| -> String {
        let s = s.trim_matches(|c: char| !c.is_alphanumeric());
        for pre in ["l'", "d'", "L'", "D'", "l’", "d’", "L’", "D’"] {
            if let Some(r) = s.strip_prefix(pre) {
                return r.to_string();
            }
        }
        s.to_string()
    };
    for len in (1..=4).rev() {
        for first in k.saturating_sub(len - 1)..=k {
            let last = first + len - 1;
            if last >= words.len() {
                continue;
            }
            let span = clean(&text[words[first].0..words[last].1]);
            // Les mots en tête de phrase (« Les », « Mais »…) ne sont pas des lieux.
            const COURANTS: [&str; 24] = [
                "les", "des", "une", "mais", "puis", "donc", "car", "elle", "elles", "ils", "nous",
                "vous", "avec", "dans", "pour", "par", "sur", "sous", "son", "ses", "leur",
                "cette", "ces", "aux",
            ];
            if len == 1 && COURANTS.contains(&fold(&span).as_str()) {
                continue;
            }
            if span.chars().count() >= 3
                && span.chars().next().is_some_and(|c| c.is_uppercase())
                && map_for(&span).is_some()
            {
                return Some(span);
            }
        }
    }
    None
}

#[cfg(test)]
mod symbol_tests {
    use super::*;

    /// Chaque symbole et chaque flèche donne un SVG que le moteur de rendu accepte.
    #[test]
    fn every_symbol_and_arrow_parses() {
        let opt = resvg::usvg::Options::default();
        let res = resvg::usvg::Resolvers::default();
        for sym in Symbol::ALL {
            let svg = symbol_icon_svg(sym, Rgba::hex(0xE5484D));
            assert!(
                resvg::usvg::Tree::from_str(&svg, &opt, &res).is_ok(),
                "{sym:?}"
            );
        }
        for st in ArrowStyle::ALL {
            let svg = arrow_icon_svg(st, Rgba::hex(0x1A1512));
            assert!(
                resvg::usvg::Tree::from_str(&svg, &opt, &res).is_ok(),
                "{st:?}"
            );
            assert!(!svg.contains("NaN"), "{st:?}");
        }
        assert_eq!(
            Symbol::GROUPS.iter().map(|g| g.1.len()).sum::<usize>(),
            Symbol::ALL.len()
        );
    }
}

#[cfg(test)]
mod lookup_tests {
    use super::*;

    #[test]
    fn names_open_the_right_map() {
        let paris = map_for("Paris").unwrap();
        assert_eq!(paris.fond, Fond::FranceDepartements);
        assert_eq!(paris.pins[0].name, "Paris");
        assert_eq!(map_for("France").unwrap().fond, Fond::FranceRegions);
        assert_eq!(map_for("Bretagne").unwrap().fills[0].code, "fr-reg:53");
        let rome = map_for("Empire romain").unwrap();
        assert!(rome.epoque.is_some(), "fond d'époque");
        assert!(map_for("Constantinople").unwrap().pins[0].lat > 40.0);
        assert!(map_for("bonjour").is_none());
    }

    #[test]
    fn finds_the_place_under_the_cursor() {
        let t = "Les rois de France vivaient à Paris, puis l'Empire romain…";
        assert_eq!(
            place_in(t, t.find("Paris").unwrap() + 2).as_deref(),
            Some("Paris")
        );
        assert_eq!(
            place_in(t, t.find("France").unwrap()).as_deref(),
            Some("France")
        );
        assert_eq!(
            place_in(t, t.find("romain").unwrap() + 1).as_deref(),
            Some("Empire romain")
        );
        assert_eq!(place_in(t, 1), None);
        let u = "Mais Rome tombe.";
        assert_eq!(place_in(u, 1), None);
        assert_eq!(place_in(u, 6).as_deref(), Some("Rome"));
    }
}
