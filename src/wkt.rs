//! Le format .wkt est un conteneur commun à tous les projets Workyt Ultra.
//!
//! Chaque fichier commence par le même en-tête JSON :
//! `{ "format": "workyt-ultra", "version": 1, "kind": "fiche", "title": "…", … }`
//! Le champ `kind` dit quel lecteur ou éditeur ouvre le fichier. Aujourd'hui : `fiche`.
//! Prévus : `cours` (lecture de cours), `quiz`, `flashcards`, `exercice`, `classeur`
//! (plusieurs projets réunis). Un type inconnu est reconnu sans être cassé : l'appli
//! dit simplement qu'il faut une version plus récente.

use crate::model::{Document, FORMAT, FORMAT_VERSION, KIND_FICHE};
use serde::Deserialize;

/// Ce que l'on lit avant de décider qui ouvre le fichier.
#[derive(Deserialize)]
pub struct Header {
    pub format: String,
    #[serde(default)]
    pub version: u32,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default)]
    pub title: String,
}

fn default_kind() -> String {
    KIND_FICHE.into()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Fiche,
    Cours,
    Quiz,
    Flashcards,
    Exercice,
    Classeur,
}

impl Kind {
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "fiche" => Kind::Fiche,
            "cours" => Kind::Cours,
            "quiz" => Kind::Quiz,
            "flashcards" => Kind::Flashcards,
            "exercice" => Kind::Exercice,
            "classeur" => Kind::Classeur,
            _ => return None,
        })
    }
    pub fn label(self) -> &'static str {
        match self {
            Kind::Fiche => "fiche de révision",
            Kind::Cours => "cours",
            Kind::Quiz => "quiz",
            Kind::Flashcards => "jeu de cartes mémoire",
            Kind::Exercice => "exercice",
            Kind::Classeur => "classeur",
        }
    }
    /// Cette version de l'appli sait-elle ouvrir ce type ?
    pub fn supported(self) -> bool {
        matches!(self, Kind::Fiche)
    }
}

/// Un projet ouvert depuis un .wkt.
pub enum Project {
    Fiche(Document),
}

/// Lit l'en-tête seul, sans charger le contenu (utile pour les récents et les aperçus).
pub fn peek(text: &str) -> Result<Header, String> {
    let h: Header = serde_json::from_str(text)
        .map_err(|_| "Ce fichier .wkt est abîmé ou n'en est pas un.".to_string())?;
    if h.format != FORMAT {
        return Err("Ce fichier n'a pas été créé avec Workyt Ultra.".into());
    }
    Ok(h)
}

pub fn open(text: &str) -> Result<Project, String> {
    let h = peek(text)?;
    match Kind::from_id(&h.kind) {
        Some(Kind::Fiche) => {
            if h.version > FORMAT_VERSION {
                return Err("Cette fiche vient d'une version plus récente de Workyt Ultra : mets l'application à jour.".into());
            }
            Document::from_json(text).map(Project::Fiche)
        }
        Some(k) => Err(format!(
            "« {} » est un {} Workyt. Leur lecture arrive dans une prochaine version de Workyt Ultra.",
            if h.title.is_empty() { "Ce fichier" } else { &h.title },
            k.label()
        )),
        None => Err("Ce fichier .wkt contient un type de projet plus récent : mets Workyt Ultra à jour pour l'ouvrir.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_by_kind() {
        let doc = Document::new("Les fractions", 794.0, 1123.0);
        assert!(matches!(open(&doc.to_json()), Ok(Project::Fiche(_))));
        // Un ancien fichier sans `kind` reste une fiche.
        let legacy = doc.to_json().replace("\"kind\":\"fiche\",", "");
        assert!(!legacy.contains("\"kind\""));
        assert!(matches!(open(&legacy), Ok(Project::Fiche(_))));
        // Un cours est reconnu, avec un message clair.
        let cours = r#"{"format":"workyt-ultra","version":1,"kind":"cours","title":"Les volcans"}"#;
        let err = open(cours).err().unwrap();
        assert!(err.contains("Les volcans") && err.contains("cours"));
        // Type inconnu : demande une mise à jour.
        let futur = r#"{"format":"workyt-ultra","version":3,"kind":"hologramme"}"#;
        assert!(open(futur).err().unwrap().contains("plus récent"));
        assert!(open(r#"{"format":"autre"}"#).is_err());
    }
}
