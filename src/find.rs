//! Rechercher et remplacer dans la fiche (Ctrl+F).
//!
//! On cherche dans le texte tel qu'il s'affiche : les balises (`**gras**`, `==surligné==`…)
//! sont ignorées, si bien que « le mot » trouve aussi « le **mot** ». Par défaut, majuscules
//! et accents ne comptent pas : « eleve » trouve « Élève ». Les espaces insécables de la
//! typographie française valent une espace ordinaire.

use crate::model::{Document, Kind};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub id: u64,
    pub page: usize,
    /// Octets du texte brut (balises comprises), pour surligner.
    pub range: Range<usize>,
    /// Caractères du texte affiché, pour remplacer sans casser les balises.
    pub shown: Range<usize>,
}

/// Forme comparée d'un caractère. `strict` : majuscules et accents comptent.
pub fn fold(c: char, strict: bool) -> char {
    if c.is_whitespace() {
        return ' ';
    }
    if strict {
        return c;
    }
    let c = c.to_lowercase().next().unwrap_or(c);
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        '’' | '‘' => '\'',
        _ => c,
    }
}

/// Occurrences de `needle` dans un texte brut : (octets du brut, caractères affichés).
pub fn in_text(raw: &str, needle: &str, strict: bool) -> Vec<(Range<usize>, Range<usize>)> {
    let pat: Vec<char> = needle.chars().map(|c| fold(c, strict)).collect();
    if pat.is_empty() || pat.iter().all(|c| *c == ' ') {
        return Vec::new();
    }
    let (shown, map) = crate::text::display_text(raw);
    let hay: Vec<char> = shown.chars().map(|c| fold(c, strict)).collect();
    let n = pat.len();
    let mut out = Vec::new();
    let mut i = 0;
    while i + n <= hay.len() {
        if hay[i..i + n] == pat[..] {
            let last = map[i + n - 1];
            let end = last + raw[last..].chars().next().map_or(1, char::len_utf8);
            out.push((map[i]..end, i..i + n));
            i += n;
        } else {
            i += 1;
        }
    }
    out
}

/// Toutes les occurrences de la fiche, dans l'ordre de lecture (page, puis haut → bas).
pub fn search(doc: &Document, needle: &str, strict: bool) -> Vec<Hit> {
    let mut out = Vec::new();
    for (pi, page) in doc.pages.iter().enumerate() {
        let mut els: Vec<_> = page
            .elements
            .iter()
            .filter(|e| matches!(e.kind, Kind::Text(_)))
            .collect();
        els.sort_by(|a, b| {
            (a.y, a.x)
                .partial_cmp(&(b.y, b.x))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for e in els {
            let Kind::Text(t) = &e.kind else { continue };
            for (range, shown) in in_text(&t.text, needle, strict) {
                out.push(Hit {
                    id: e.id,
                    page: pi,
                    range,
                    shown,
                });
            }
        }
    }
    out
}

/// Remplace les caractères affichés `shown` de `raw` par `with`. Les balises prises dans la
/// plage restent en place : « le **mot** » → « un **truc** » si l'on cherche « mot ».
pub fn replace_in(raw: &mut String, shown: Range<usize>, with: &str) {
    let (_, map) = crate::text::display_text(raw);
    if shown.is_empty() || shown.end > map.len() {
        return;
    }
    let char_at = |raw: &str, k: usize| {
        let b = map[k];
        b..b + raw[b..].chars().next().map_or(1, char::len_utf8)
    };
    // De la fin vers le début : les octets à gauche ne bougent pas.
    for k in (shown.start + 1..shown.end).rev() {
        let r = char_at(raw, k);
        raw.replace_range(r, "");
    }
    let r = char_at(raw, shown.start);
    raw.replace_range(r, with);
}

/// Remplace toutes les occurrences (blocs verrouillés exceptés). Renvoie leur nombre.
pub fn replace_all(doc: &mut Document, hits: &[Hit], with: &str) -> usize {
    let mut n = 0;
    // De la dernière à la première : dans un même bloc, les positions déjà lues restent justes.
    for h in hits.iter().rev() {
        let Some(e) = doc.get_mut(h.id) else { continue };
        if e.locked {
            continue;
        }
        if let Kind::Text(t) = &mut e.kind {
            replace_in(&mut t.text, h.shown.clone(), with);
            n += 1;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_case_and_accents() {
        let hits = in_text("Un Élève et une élève.", "eleve", false);
        assert_eq!(hits.len(), 2);
        assert!(in_text("Un Élève", "eleve", true).is_empty());
        assert_eq!(in_text("Un Élève", "Élève", true).len(), 1);
    }

    #[test]
    fn crosses_markup() {
        let raw = "le **mot** juste";
        let hits = in_text(raw, "le mot", false);
        assert_eq!(hits.len(), 1);
        let (r, _) = &hits[0];
        assert_eq!(&raw[r.clone()], "le **mot");
    }

    #[test]
    fn nbsp_matches_space() {
        assert_eq!(
            in_text("Attention\u{202F}: piège", "attention :", false).len(),
            1
        );
    }

    #[test]
    fn replace_keeps_markup() {
        let mut s = "le **mot** juste".to_string();
        let (_, shown) = in_text(&s, "mot", false).remove(0);
        replace_in(&mut s, shown, "terme");
        assert_eq!(s, "le **terme** juste");
    }

    #[test]
    fn replace_multibyte() {
        let mut s = "été, été".to_string();
        for (_, shown) in in_text(&s.clone(), "ete", false).into_iter().rev() {
            replace_in(&mut s, shown, "hiver");
        }
        assert_eq!(s, "hiver, hiver");
    }

    #[test]
    fn empty_needle_finds_nothing() {
        assert!(in_text("abc", "", false).is_empty());
        assert!(in_text("a b", " ", false).is_empty());
    }
}
