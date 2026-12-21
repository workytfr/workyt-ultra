//! Lecture sur Workyt : à l'enregistrement, le .wkt emporte un aperçu de chaque page.
//!
//! Le site ne refait pas la mise en page (polices, formules, fonds de carte) : il lit
//! ce SVG déjà composé et rend interactifs les repères posés par `export::page_svg_web`
//! (caches à révéler, trous, régions et lieux des cartes). L'appli, elle, ignore ce
//! champ à l'ouverture : la fiche reste la seule source de vérité.
//!
//! ```json
//! { "format": "workyt-ultra", …, "web": { "version": 1, "pages": ["<svg …>", …] } }
//! ```

use crate::export;
use crate::model::Document;
use egui::Painter;

/// Version des repères lus par le site. À monter si leur sens change.
pub const WEB_VERSION: u32 = 1;

/// Le .wkt à écrire sur le disque : la fiche, plus l'aperçu de ses pages.
pub fn to_json(painter: &Painter, doc: &Document) -> String {
    let pages: Vec<String> = doc
        .pages
        .iter()
        .map(|p| export::page_svg_web(painter, doc, p))
        .collect();
    with_pages(doc, pages)
}

fn with_pages(doc: &Document, pages: Vec<String>) -> String {
    let mut v = serde_json::to_value(doc).expect("sérialisation du document");
    if let Some(o) = v.as_object_mut() {
        o.insert(
            "web".into(),
            serde_json::json!({ "version": WEB_VERSION, "pages": pages }),
        );
    }
    serde_json::to_string(&v).expect("sérialisation du document")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_preview_is_ignored_when_reopening() {
        let doc = Document::new("Les fleuves", 794.0, 1123.0);
        let json = with_pages(&doc, vec!["<svg/>".into()]);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["web"]["version"], WEB_VERSION);
        assert_eq!(v["web"]["pages"][0], "<svg/>");
        let back = Document::from_json(&json).unwrap();
        assert_eq!(back.to_json(), doc.to_json());
        assert!(matches!(crate::wkt::open(&json), Ok(crate::wkt::Project::Fiche(_))));
    }
}
