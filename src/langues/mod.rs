//! # Moteur des outils de langues vivantes
//!
//! Aucune interface ici : des données en tableaux `const` et des fonctions pures,
//! appelées par l'interface egui.
//!
//! ## API publique
//!
//! - [`Langue`] : `Anglais`, `Espagnol`, `Allemand`, `Italien`, `Francais`, avec
//!   [`Langue::nom`] (« Anglais ») et [`Langue::code`] (« en »). [`Langue::TOUTES`]
//!   les liste dans l'ordre.
//! - [`clavier`]`(l) -> &'static [(caractère, info-bulle)]` : caractères spéciaux
//!   à insérer dans le texte (alphabet phonétique avec un mot exemple en anglais).
//! - [`conjuguer`]`(l, verbe) -> Option<Conjugaison>` : tableau de conjugaison.
//!   La recherche tolère les majuscules, les espaces en trop, le « to » anglais
//!   (« to go »), les verbes pronominaux (« levantarse », « alzarsi », « se lever »)
//!   et les verbes à particule (« give up », « aufstehen »).
//!   - [`Conjugaison`] : `infinitif`, `langue`, `groupe` (« verbe irrégulier »…),
//!     `traduction_fr`, `temps: Vec<Temps>`, `notes`.
//!   - [`Temps`] : `nom` (nom usuel en cours : « Present simple », « Präsens »…) et
//!     `formes: Vec<(pronom, forme)>`.
//!   - Raccourcis : [`Conjugaison::temps`]`(nom)`, [`Conjugaison::forme`]`(temps, pronom)`,
//!     [`Temps::forme`]`(pronom)` (« he » trouve la ligne « he / she / it »).
//!   - Un verbe inconnu mais régulier d'après sa terminaison est conjugué, avec la
//!     note [`NOTE_REGULIER`].
//! - [`verbes_irreguliers_anglais`]`() -> &'static [(base, prétérit, participe, traduction)]`.
//! - Vocabulaire : [`Vocab`] (sérialisable), [`lire_vocab`]`(texte)` (lignes
//!   « dog = chien », « dog ; chien », « dog → chien », « dog - chien », tabulation),
//!   [`correspond`]`(réponse, attendu) -> `[`Correction`] (`Exact`, `PresqueAccents`,
//!   `FauteDeFrappe`, `Faux`).
//! - [`faux_amis`]`(l) -> &'static [(mot, sens réel, piège)]`.

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

mod allemand;
mod anglais;
mod arabe;
mod donnees;
mod espagnol;
mod francais;
mod italien;
mod vocab;

#[allow(unused_imports)]
pub use donnees::{clavier, faux_amis};
#[allow(unused_imports)]
pub(crate) use vocab::levenshtein;
pub use vocab::{correspond, lire_vocab, Correction, Vocab};

/// Note ajoutée à un verbe absent des tables, conjugué d'après sa terminaison.
pub const NOTE_REGULIER: &str = "Verbe absent du dictionnaire : conjugué comme un verbe régulier.";

/// Langue vivante travaillée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Langue {
    Anglais,
    Espagnol,
    Allemand,
    Italien,
    Francais,
    Arabe,
}

impl Langue {
    pub const TOUTES: [Langue; 6] = [
        Langue::Anglais,
        Langue::Espagnol,
        Langue::Allemand,
        Langue::Italien,
        Langue::Arabe,
        Langue::Francais,
    ];

    /// Nom français de la langue.
    pub fn nom(self) -> &'static str {
        match self {
            Langue::Anglais => "Anglais",
            Langue::Espagnol => "Espagnol",
            Langue::Allemand => "Allemand",
            Langue::Italien => "Italien",
            Langue::Francais => "Français",
            Langue::Arabe => "Arabe",
        }
    }

    /// Code ISO 639-1.
    pub fn code(self) -> &'static str {
        match self {
            Langue::Anglais => "en",
            Langue::Espagnol => "es",
            Langue::Allemand => "de",
            Langue::Italien => "it",
            Langue::Francais => "fr",
            Langue::Arabe => "ar",
        }
    }
}

/// Un temps conjugué : son nom usuel et les couples (pronom, forme).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Temps {
    pub nom: String,
    pub formes: Vec<(String, String)>,
}

impl Temps {
    pub(crate) fn depuis<I, S>(nom: &str, pronoms: &[&str], formes: I) -> Temps
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Temps {
            nom: nom.to_string(),
            formes: pronoms
                .iter()
                .map(|p| p.to_string())
                .zip(formes.into_iter().map(Into::into))
                .collect(),
        }
    }

    /// Forme pour un pronom : « he » trouve « he / she / it », « tú » trouve « (tú) »,
    /// « je » trouve « j' ». Renvoie la première ligne qui correspond.
    pub fn forme(&self, pronom: &str) -> Option<&str> {
        let q = normaliser(pronom);
        self.formes
            .iter()
            .find(|(p, _)| pronom_correspond(p, &q))
            .map(|(_, f)| f.as_str())
    }
}

fn pronom_correspond(etiquette: &str, q: &str) -> bool {
    let e = etiquette.to_lowercase();
    if e == q {
        return true;
    }
    e.split('/')
        .map(|s| s.trim().trim_matches(|c| c == '(' || c == ')').trim())
        .any(|s| s == q || (s == "j'" && q == "je"))
}

/// Tableau de conjugaison d'un verbe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Conjugaison {
    pub infinitif: String,
    pub langue: Langue,
    /// « verbe régulier », « verbe irrégulier », « verbe fort », « 2e groupe »…
    pub groupe: String,
    pub traduction_fr: Option<String>,
    pub temps: Vec<Temps>,
    pub notes: Vec<String>,
}

impl Conjugaison {
    /// Temps par son nom (sans tenir compte de la casse ; à défaut, par préfixe).
    pub fn temps(&self, nom: &str) -> Option<&Temps> {
        let n = nom.to_lowercase();
        self.temps
            .iter()
            .find(|t| t.nom.to_lowercase() == n)
            .or_else(|| {
                self.temps
                    .iter()
                    .find(|t| t.nom.to_lowercase().starts_with(&n))
            })
    }

    /// Forme d'un temps pour un pronom.
    pub fn forme(&self, temps: &str, pronom: &str) -> Option<&str> {
        self.temps(temps)?.forme(pronom)
    }
}

/// Conjugue un verbe. `None` si le verbe est inconnu et que sa terminaison ne
/// permet pas de le conjuguer sans risque d'erreur.
pub fn conjuguer(l: Langue, verbe: &str) -> Option<Conjugaison> {
    let v = normaliser(verbe);
    if v.is_empty() {
        return None;
    }
    match l {
        Langue::Anglais => anglais::conjuguer(&v),
        Langue::Espagnol => espagnol::conjuguer(&v),
        Langue::Allemand => allemand::conjuguer(&v),
        Langue::Italien => italien::conjuguer(&v),
        Langue::Francais => francais::conjuguer(&v),
        Langue::Arabe => arabe::conjuguer(&v),
    }
}

/// Verbes irréguliers anglais : (base, prétérit, participe passé, traduction).
/// Quand deux formes existent, elles sont séparées par « / » (« burnt / burned »).
pub fn verbes_irreguliers_anglais(
) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    anglais::IRREGULIERS
}

/// Minuscules, espaces simples, apostrophe droite.
pub(crate) fn normaliser(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace(['’', '`'], "'")
}

/// Remplace la dernière occurrence de `de` dans `s` par `par`.
pub(crate) fn remplacer_dernier(s: &str, de: char, par: &str) -> String {
    match s.rfind(de) {
        Some(i) => format!("{}{}{}", &s[..i], par, &s[i + de.len_utf8()..]),
        None => s.to_string(),
    }
}

/// Tableau de 6 chaînes à partir de tranches statiques.
pub(crate) fn six(t: [&str; 6]) -> [String; 6] {
    t.map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn langues_nom_et_code() {
        assert_eq!(Langue::Allemand.nom(), "Allemand");
        assert_eq!(Langue::Francais.code(), "fr");
        assert_eq!(Langue::TOUTES.len(), 6);
    }

    #[test]
    fn recherche_tolerante() {
        let c = conjuguer(Langue::Anglais, "  To   GO ").unwrap();
        assert_eq!(c.infinitif, "go");
        assert_eq!(c.forme("Preterite", "I"), Some("went"));
        assert!(conjuguer(Langue::Espagnol, "").is_none());
    }

    #[test]
    fn pronoms_composes() {
        let c = conjuguer(Langue::Francais, "aimer").unwrap();
        assert_eq!(c.forme("Présent", "je"), Some("aime"));
        assert_eq!(c.forme("Présent", "elle"), Some("aime"));
    }

    #[test]
    fn serialisation() {
        let c = conjuguer(Langue::Allemand, "fahren").unwrap();
        let j = serde_json::to_string(&c).unwrap();
        let d: Conjugaison = serde_json::from_str(&j).unwrap();
        assert_eq!(c, d);
    }

    /// Contrôle commun : formes non vides, sans espace double.
    pub(crate) fn verifier(c: &Conjugaison) {
        assert!(!c.temps.is_empty(), "{}", c.infinitif);
        for t in &c.temps {
            assert!(!t.formes.is_empty(), "{} {}", c.infinitif, t.nom);
            for (p, f) in &t.formes {
                assert!(
                    !p.is_empty() && !f.trim().is_empty(),
                    "{} {} {p}",
                    c.infinitif,
                    t.nom
                );
                assert!(
                    !f.contains("  ") && f.trim() == f,
                    "{} {} {p} : « {f} »",
                    c.infinitif,
                    t.nom
                );
            }
        }
    }

    /// Écrit tous les tableaux dans un fichier pour relecture humaine :
    /// `LANGUES_DUMP=chemin cargo test langues::tests::dump -- --ignored`.
    #[test]
    #[ignore]
    fn dump() {
        let Ok(chemin) = std::env::var("LANGUES_DUMP") else {
            return;
        };
        let mut s = String::new();
        for (l, verbes) in [
            (Langue::Anglais, anglais::tous()),
            (Langue::Espagnol, espagnol::tous()),
            (Langue::Allemand, allemand::tous()),
            (Langue::Italien, italien::tous()),
            (Langue::Francais, francais::tous()),
        ] {
            for v in verbes {
                let c = conjuguer(l, &v).unwrap();
                s += &format!(
                    "## {} ({}) {}\n",
                    c.infinitif,
                    c.groupe,
                    c.traduction_fr.clone().unwrap_or_default()
                );
                for t in &c.temps {
                    let f: Vec<String> = t.formes.iter().map(|(p, f)| format!("{p} {f}")).collect();
                    s += &format!("  {} : {}\n", t.nom, f.join(", "));
                }
            }
        }
        std::fs::write(chemin, s).unwrap();
    }

    #[test]
    fn tous_les_verbes_des_tables() {
        for (l, verbes) in [
            (Langue::Anglais, anglais::tous()),
            (Langue::Espagnol, espagnol::tous()),
            (Langue::Allemand, allemand::tous()),
            (Langue::Italien, italien::tous()),
            (Langue::Francais, francais::tous()),
        ] {
            for v in verbes {
                let c = conjuguer(l, &v).unwrap_or_else(|| panic!("{l:?} {v}"));
                verifier(&c);
            }
        }
    }

    #[test]
    fn toutes_les_langues_ont_un_clavier() {
        for l in Langue::TOUTES {
            assert!(!clavier(l).is_empty(), "{l:?}");
        }
    }
}
