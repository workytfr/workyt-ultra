pub mod ai;
pub mod atelier;
mod attachment;
pub mod carte;
pub mod circuit;
pub mod code;
pub mod colors;
pub mod composer;
pub mod compte;
pub mod construction;
pub mod diagrams;
pub mod find;
pub mod frise;
pub mod graph;
mod groups;
pub mod home;
pub mod hub;
pub mod ink;
pub mod langues;
pub mod leitner;
pub mod maj;
pub mod math;
mod members;
pub mod notes;
pub mod photo;
pub mod presets;
pub mod proof;
pub mod props;
pub mod reader;
pub mod ribbon;
pub mod sciences;
pub mod shapes;
pub mod side;
pub mod site;
pub mod sources;
pub mod widgets;

use std::path::PathBuf;

/// Ce que les panneaux demandent à l'application (fichiers, fenêtres…).
#[derive(Clone, Debug)]
pub enum Action {
    /// Ouvre la révision espacée de la fiche courante.
    RevisionEspacee,
    OpenTemplate(usize),
    ImportImage,
    NewBlank,
    CreateWithAi,
    /// Nouveau document en mode Document (texte qui s'écoule, ruban en haut).
    NewDocument,
    Open,
    OpenPath(PathBuf),
    RestoreAutosave,
    DiscardAutosave,
    AiSettings,
    Settings,
    Credits,
    /// Ouvre l'éditeur de formules (avec un modèle éventuel, en LaTeX).
    Formula(String),
    /// Change de rubrique (Accueil, Cours, Fiches, Forum).
    Browse(hub::Section),
    /// Nouvelle fiche à partir d'un contenu Workyt ; `clip` reste dans le panneau Sources.
    FicheFrom {
        title: String,
        pieces: Vec<crate::flow::Piece>,
        clip: Option<crate::sources::Clip>,
    },
}
