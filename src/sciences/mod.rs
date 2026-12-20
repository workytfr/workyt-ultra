//! Outils de sciences : SVT, physique, chimie et graphiques de données.
//!
//! Un seul type d'élément de fiche, [`Science`], regroupe tous les outils. Chaque outil vit dans
//! son propre sous-module et respecte le même contrat :
//!
//! - `pub struct Props` : ses paramètres (`Clone + Debug + PartialEq + Serialize + Deserialize +
//!   Default`), enregistrés dans le fichier `.wkt` ;
//! - `pub fn svg(p: &Props, w: f32, h: f32) -> String` : un fragment SVG (sans la balise
//!   `<svg>` extérieure) dessiné dans le rectangle `0..w × 0..h` en pixels de page ;
//! - `pub fn hauteur(p: &Props, w: f32) -> f32` : la hauteur naturelle pour une largeur `w` ;
//! - `pub fn panneau(ui: &mut egui::Ui, p: &mut Props) -> bool` : le panneau d'édition (vrai si
//!   quelque chose a changé) ;
//! - `pub fn exemples() -> Vec<Exemple<Props>>` : des réglages tout prêts pour le catalogue.
//!
//! Aucun outil ne panique ni ne produit de NaN dans le SVG.

use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

pub mod avancement;
pub mod ecologie;
pub mod genetique;
pub mod graphique;
pub mod mecanique;
pub mod mesures;
pub mod molecule;
pub mod ondes;
pub mod optique;
pub mod periodique;
pub mod schemas;
pub mod titrage;
pub mod verrerie;

/// Polices disponibles dans le rendu SVG.
pub const POLICE: &str = "Montserrat";
pub const TITRES: &str = "Funnel Display";

/// Couleurs de base, accordées au thème de Workyt.
pub const ENCRE: &str = "#1A1512";
pub const ENCRE2: &str = "#635E5A";
pub const TRAIT: &str = "#DDD8D0";
pub const ORANGE: &str = "#FF6A1A";
pub const CIEL: &str = "#3E8FC4";
pub const VERT: &str = "#4CA82E";
pub const ROUGE: &str = "#D93A3F";
pub const VIOLET: &str = "#7B2FF7";

/// Un réglage tout prêt d'un outil, montré dans le catalogue.
pub struct Exemple<P> {
    pub titre: &'static str,
    pub description: &'static str,
    pub props: P,
}

pub fn exemple<P>(titre: &'static str, description: &'static str, props: P) -> Exemple<P> {
    Exemple {
        titre,
        description,
        props,
    }
}

/// Forme d'une poignée manipulable sur la fiche.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FormePoignee {
    #[default]
    Rond,
    Carre,
    /// Ne se déplace qu'horizontalement (curseur sur un axe).
    Horizontal,
    /// Ne se déplace que verticalement.
    Vertical,
}

/// Un point que l'on peut attraper et faire glisser directement sur la fiche, en coordonnées
/// locales de l'élément (`0..w × 0..h`, les mêmes que celles du SVG).
#[derive(Clone, Debug, PartialEq)]
pub struct Poignee {
    /// Identifiant propre à l'outil, rendu tel quel à `deplacer`.
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub forme: FormePoignee,
    /// Info-bulle (« Déplacer l'objet AB », « Volume versé »…).
    pub aide: String,
}

impl Poignee {
    pub fn new(id: usize, x: f32, y: f32, forme: FormePoignee, aide: impl Into<String>) -> Self {
        Poignee {
            id,
            x: fini(x),
            y: fini(y),
            forme,
            aide: aide.into(),
        }
    }
}

/// L'outil « vivant » : on le manipule directement sur la fiche, comme le circuit (glisser
/// l'objet devant la lentille, cliquer une légende pour la révéler, tirer une force…).
/// Tout est recalculé et redessiné en direct. Les méthodes ont un comportement par défaut
/// (rien de manipulable) : chaque outil implémente ce qui a du sens pour lui.
pub trait Vivant {
    /// Les poignées à montrer quand l'élément est sélectionné.
    fn poignees(&self, _w: f32, _h: f32) -> Vec<Poignee> {
        Vec::new()
    }
    /// La poignée `id` est glissée au point local `(x, y)`. Vrai si l'élément a changé.
    fn deplacer(&mut self, _id: usize, _x: f32, _y: f32, _w: f32, _h: f32) -> bool {
        false
    }
    /// Clic simple (sans glisser) au point local `(x, y)` : révéler une légende, basculer un
    /// état, choisir une case… Vrai si l'élément a changé.
    fn cliquer(&mut self, _x: f32, _y: f32, _w: f32, _h: f32) -> bool {
        false
    }
    /// Zone cliquable sous le pointeur (pour montrer une main et une info-bulle).
    fn survol(&self, _x: f32, _y: f32, _w: f32, _h: f32) -> Option<String> {
        None
    }
}

/// Matière d'un outil, pour ranger le catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Matiere {
    Svt,
    Physique,
    Chimie,
    Donnees,
}

impl Matiere {
    pub fn libelle(self) -> &'static str {
        match self {
            Matiere::Svt => "SVT",
            Matiere::Physique => "Physique",
            Matiere::Chimie => "Chimie",
            Matiere::Donnees => "Graphiques",
        }
    }
    pub const TOUTES: [Matiere; 4] = [
        Matiere::Svt,
        Matiere::Physique,
        Matiere::Chimie,
        Matiere::Donnees,
    ];
}

macro_rules! outils {
    ($( $var:ident => $m:ident, $lib:expr, $mat:ident, $desc:expr; )*) => {
        /// Un élément de sciences posé dans la fiche.
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(tag = "outil", rename_all = "kebab-case")]
        pub enum Science {
            $( $var($m::Props), )*
        }

        /// Les types d'outils, pour le catalogue.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Outil {
            $( $var, )*
        }

        impl Outil {
            pub const TOUS: &'static [Outil] = &[$( Outil::$var, )*];
            pub fn libelle(self) -> &'static str {
                match self { $( Outil::$var => $lib, )* }
            }
            pub fn description(self) -> &'static str {
                match self { $( Outil::$var => $desc, )* }
            }
            pub fn matiere(self) -> Matiere {
                match self { $( Outil::$var => Matiere::$mat, )* }
            }
            /// Les exemples du catalogue : (titre, description, élément).
            pub fn exemples(self) -> Vec<(&'static str, &'static str, Science)> {
                match self {
                    $( Outil::$var => $m::exemples().into_iter().map(|e| (e.titre, e.description, Science::$var(e.props))).collect(), )*
                }
            }
            pub fn defaut(self) -> Science {
                match self { $( Outil::$var => Science::$var($m::Props::default()), )* }
            }
        }

        impl Science {
            pub fn outil(&self) -> Outil {
                match self { $( Science::$var(_) => Outil::$var, )* }
            }
            /// Fragment SVG dans `0..w × 0..h`.
            pub fn svg_body(&self, w: f32, h: f32) -> String {
                let (w, h) = (sain(w, 400.0), sain(h, 300.0));
                match self { $( Science::$var(p) => $m::svg(p, w, h), )* }
            }
            pub fn hauteur(&self, w: f32) -> f32 {
                let w = sain(w, 400.0);
                let h = match self { $( Science::$var(p) => $m::hauteur(p, w), )* };
                sain(h, w * 0.6).clamp(40.0, 4000.0)
            }
            /// Panneau d'édition ; vrai si l'élément a changé.
            pub fn panneau(&mut self, ui: &mut egui::Ui) -> bool {
                match self { $( Science::$var(p) => $m::panneau(ui, p), )* }
            }
            /// Poignées à glisser sur la fiche (coordonnées locales de l'élément).
            pub fn poignees(&self, w: f32, h: f32) -> Vec<Poignee> {
                let (w, h) = (sain(w, 400.0), sain(h, 300.0));
                let mut v = match self { $( Science::$var(p) => Vivant::poignees(p, w, h), )* };
                v.retain(|p| p.x.is_finite() && p.y.is_finite());
                v
            }
            /// Glisse la poignée `id` en `(x, y)`. Vrai si l'élément a changé.
            pub fn deplacer(&mut self, id: usize, x: f32, y: f32, w: f32, h: f32) -> bool {
                if !x.is_finite() || !y.is_finite() {
                    return false;
                }
                let (w, h) = (sain(w, 400.0), sain(h, 300.0));
                match self { $( Science::$var(p) => Vivant::deplacer(p, id, x, y, w, h), )* }
            }
            /// Clic simple en `(x, y)`. Vrai si l'élément a changé.
            pub fn cliquer(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
                if !x.is_finite() || !y.is_finite() {
                    return false;
                }
                let (w, h) = (sain(w, 400.0), sain(h, 300.0));
                match self { $( Science::$var(p) => Vivant::cliquer(p, x, y, w, h), )* }
            }
            /// Info-bulle sous le pointeur.
            pub fn survol(&self, x: f32, y: f32, w: f32, h: f32) -> Option<String> {
                if !x.is_finite() || !y.is_finite() {
                    return None;
                }
                let (w, h) = (sain(w, 400.0), sain(h, 300.0));
                match self { $( Science::$var(p) => Vivant::survol(p, x, y, w, h), )* }
            }
        }
    };
}

outils! {
    Schema => schemas, "Schéma à légender", Svt, "Cellules, organes, appareils du corps, fleur, Terre : légendes à cacher pour réviser";
    Genetique => genetique, "Génétique", Svt, "Échiquier de croisement, arbre généalogique, caryotype, de l'ADN à la protéine";
    Ecologie => ecologie, "Écologie", Svt, "Réseaux alimentaires et grands cycles (carbone, eau, azote)";
    Optique => optique, "Optique", Physique, "Lentilles minces avec tracé des rayons, réflexion et réfraction";
    Mecanique => mecanique, "Mécanique", Physique, "Forces sur un objet, chronophotographie, chute libre, plan incliné";
    Ondes => ondes, "Ondes et signaux", Physique, "Signal périodique (période, amplitude), spectre de la lumière";
    Mesures => mesures, "Mesures et unités", Physique, "Conversions d'unités, incertitudes, chiffres significatifs";
    Periodique => periodique, "Tableau périodique", Chimie, "Les 118 éléments, familles colorées, fiche d'un élément";
    Molecule => molecule, "Molécules", Chimie, "Formules brute, développée, semi-développée et topologique";
    Avancement => avancement, "Tableau d'avancement", Chimie, "Calculé tout seul : réactif limitant, avancement maximal, état final";
    Titrage => titrage, "Dosage par titrage", Chimie, "Courbe de pH, volume à l'équivalence, indicateur coloré";
    Verrerie => verrerie, "Verrerie et montages", Chimie, "Bécher, erlenmeyer, burette, éprouvette : montages de TP";
    Graphique => graphique, "Graphique de données", Donnees, "Histogramme, barres, camembert, nuage de points avec régression";
}

impl Default for Science {
    fn default() -> Self {
        Science::Schema(schemas::Props::default())
    }
}

impl Science {
    pub fn libelle(&self) -> &'static str {
        self.outil().libelle()
    }
    /// Clé de cache du dessin pour une largeur donnée.
    pub fn key(&self, w: f32, h: f32) -> u64 {
        let mut s = std::collections::hash_map::DefaultHasher::new();
        serde_json::to_string(self).unwrap_or_default().hash(&mut s);
        w.to_bits().hash(&mut s);
        h.to_bits().hash(&mut s);
        s.finish()
    }
    /// Document SVG complet (pour le rendu écran).
    pub fn svg(&self, w: f32, h: f32) -> String {
        let (w, h) = (sain(w, 400.0), sain(h, 300.0));
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w:.2}" height="{h:.2}" viewBox="0 0 {w:.2} {h:.2}">{}</svg>"#,
            self.svg_body(w, h)
        )
    }
}

// ─────────────────────────────── Aides communes ───────────────────────────────

/// Un nombre fini et strictement positif, sinon `defaut`.
pub fn sain(v: f32, defaut: f32) -> f32 {
    if v.is_finite() && v > 0.0 {
        v
    } else {
        defaut
    }
}

/// Un nombre fini, sinon 0.
pub fn fini(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// Échappe un texte pour le SVG.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            _ => o.push(c),
        }
    }
    o
}

/// Nombre à la française : virgule décimale, sans zéros inutiles (`3,5`, `12`, `0,25`).
pub fn nombre(v: f64, decimales: usize) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let mut s = format!("{v:.decimales$}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" {
        s = "0".into();
    }
    s.replace('.', ",")
}

/// Un texte SVG simple. `ancre` : "start", "middle" ou "end".
pub fn texte(
    x: f32,
    y: f32,
    taille: f32,
    couleur: &str,
    ancre: &str,
    gras: bool,
    contenu: &str,
) -> String {
    format!(
        r#"<text x="{:.2}" y="{:.2}" font-family="{POLICE}" font-size="{:.2}" fill="{couleur}" text-anchor="{ancre}"{}>{}</text>"#,
        fini(x),
        fini(y),
        sain(taille, 12.0),
        if gras { r#" font-weight="bold""# } else { "" },
        esc(contenu)
    )
}

/// Carte blanche arrondie de fond, comme les autres blocs de la fiche.
pub fn carte(w: f32, h: f32) -> String {
    format!(
        r##"<rect x="0.75" y="0.75" width="{:.2}" height="{:.2}" rx="14" fill="#FFFFFF" stroke="{TRAIT}" stroke-width="1.5"/>"##,
        (w - 1.5).max(1.0),
        (h - 1.5).max(1.0)
    )
}

/// Champ numérique du panneau, avec son libellé et son unité.
pub fn champ(
    ui: &mut egui::Ui,
    libelle: &str,
    v: &mut f32,
    min: f32,
    max: f32,
    unite: &str,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(libelle);
        let r = ui.add(
            egui::DragValue::new(v)
                .range(min..=max)
                .speed(((max - min) / 200.0).max(0.01))
                .suffix(unite),
        );
        r.changed()
    })
    .inner
}

/// Vérifie qu'un fragment SVG se lit correctement (pour les tests des outils).
#[cfg(test)]
pub fn verifier_svg(body: &str, w: f32, h: f32) {
    use resvg::usvg;
    // « NaN » ou « inf » isolés (pas « inférieur ») trahissent un calcul raté.
    let b = body.as_bytes();
    let isole = |mot: &str| {
        body.match_indices(mot).any(|(i, _)| {
            let avant = i.checked_sub(1).map(|j| b[j]).unwrap_or(b' ');
            let apres = b.get(i + mot.len()).copied().unwrap_or(b' ');
            !avant.is_ascii_alphanumeric() && !(apres.is_ascii_alphanumeric() || apres >= 0x80)
        })
    };
    assert!(!isole("NaN") && !isole("inf"), "le SVG contient NaN ou inf");
    let doc = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{body}</svg>"#
    );
    if let Err(e) =
        usvg::Tree::from_str(&doc, &usvg::Options::default(), &usvg::Resolvers::default())
    {
        panic!("SVG invalide : {e}\n{}", &doc[..doc.len().min(2000)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Glisse toutes les poignées et clique partout : rien ne panique, le dessin reste valide.
    #[test]
    fn tous_les_outils_se_manipulent() {
        for o in Outil::TOUS {
            let mut tous = vec![o.defaut()];
            tous.extend(o.exemples().into_iter().map(|e| e.2));
            for s in tous {
                let w = 520.0;
                let h = s.hauteur(w);
                for p in s.poignees(w, h) {
                    for (dx, dy) in [(25.0, -18.0), (-400.0, 900.0), (f32::NAN, 0.0)] {
                        let mut t = s.clone();
                        t.deplacer(p.id, p.x + dx, p.y + dy, w, h);
                        let h2 = t.hauteur(w);
                        verifier_svg(&t.svg_body(w, h2), w, h2);
                    }
                }
                let mut t = s.clone();
                for i in 0..8 {
                    for j in 0..6 {
                        let (x, y) = (w * (i as f32 + 0.5) / 8.0, h * (j as f32 + 0.5) / 6.0);
                        let _ = t.survol(x, y, w, h);
                        t.cliquer(x, y, w, h);
                    }
                }
                t.cliquer(-50.0, 1.0e6, w, h);
                let h2 = t.hauteur(w);
                verifier_svg(&t.svg_body(w, h2), w, h2);
            }
        }
    }

    #[test]
    fn tous_les_outils_dessinent() {
        for o in Outil::TOUS {
            let mut tous = vec![o.defaut()];
            tous.extend(o.exemples().into_iter().map(|e| e.2));
            for s in tous {
                for w in [180.0, 520.0] {
                    let h = s.hauteur(w);
                    assert!(h.is_finite() && h > 0.0, "{:?}", o);
                    verifier_svg(&s.svg_body(w, h), w, h);
                }
                let json = serde_json::to_string(&s).unwrap();
                let relu: Science = serde_json::from_str(&json).unwrap();
                assert_eq!(relu, s);
            }
        }
    }
}

/// Écrit un exemple de chaque outil en SVG (aperçu visuel) : `APERCU_SCIENCES=dossier cargo test apercu_sciences -- --ignored`.
#[cfg(test)]
#[test]
#[ignore]
fn apercu_sciences() {
    let Ok(dir) = std::env::var("APERCU_SCIENCES") else {
        return;
    };
    let filtre = std::env::var("APERCU_OUTIL").ok();
    for o in Outil::TOUS {
        let n = match &filtre {
            Some(f) if !format!("{o:?}").eq_ignore_ascii_case(f) => continue,
            Some(_) => usize::MAX,
            None => 2,
        };
        for (i, (_, _, s)) in o.exemples().into_iter().take(n).enumerate() {
            let w = 560.0;
            let h = s.hauteur(w);
            let doc = s.svg(w, h);
            let _ = std::fs::write(format!("{dir}/{:?}-{i}.svg", o), &doc);
            if let Some(img) = crate::art::rasterize_with_fonts(&doc, 1120) {
                let px: Vec<u8> = img
                    .pixels()
                    .iter()
                    .flat_map(|c| c.to_srgba_unmultiplied())
                    .collect();
                if let Some(png) =
                    image::RgbaImage::from_raw(img.size()[0] as u32, img.size()[1] as u32, px)
                {
                    let _ = png.save(format!("{dir}/{:?}-{i}.png", o));
                }
            }
        }
    }
}
