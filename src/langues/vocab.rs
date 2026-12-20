//! Listes de vocabulaire et correction des réponses d'interrogation.

use serde::{Deserialize, Serialize};

use super::Langue;

/// Liste de vocabulaire : couples (mot dans la langue, traduction).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vocab {
    pub langue: Langue,
    pub titre: String,
    pub paires: Vec<(String, String)>,
}

impl Vocab {
    pub fn depuis_texte(langue: Langue, titre: impl Into<String>, texte: &str) -> Vocab {
        Vocab {
            langue,
            titre: titre.into(),
            paires: lire_vocab(texte),
        }
    }
}

/// Séparateurs reconnus, dans l'ordre d'essai.
const SEPARATEURS: &[&str] = &[
    "\t", "→", "=>", "->", "=", ";", " – ", " — ", " - ", "|", " : ",
];

/// Lit une liste de vocabulaire, une paire par ligne : « dog = chien »,
/// « dog ; chien », « dog → chien », « dog - chien », « dog<TAB>chien ».
/// Les lignes vides, les commentaires (# ou //) et les lignes sans séparateur
/// sont ignorés ; une puce en tête (« - », « • », « * ») est retirée.
pub fn lire_vocab(texte: &str) -> Vec<(String, String)> {
    let mut paires = Vec::new();
    for ligne in texte.lines() {
        let mut l = ligne.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with("//") {
            continue;
        }
        for puce in ["- ", "• ", "* "] {
            if let Some(r) = l.strip_prefix(puce) {
                l = r.trim_start();
            }
        }
        for sep in SEPARATEURS {
            if let Some((a, b)) = l.split_once(sep) {
                let (a, b) = (a.trim(), b.trim());
                if !a.is_empty() && !b.is_empty() {
                    paires.push((a.to_string(), b.to_string()));
                }
                break;
            }
        }
    }
    paires
}

/// Résultat de la correction d'une réponse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Correction {
    /// Réponse juste (casse, espaces, article et ponctuation finale ignorés).
    Exact,
    /// Bon mot, mais accents oubliés ou faux (« espanol » pour « español »).
    PresqueAccents,
    /// Une lettre de trop, de moins ou changée, sur un mot de plus de 4 lettres.
    FauteDeFrappe,
    Faux,
}

impl Correction {
    /// La réponse peut-elle être comptée juste (avec indulgence) ?
    pub fn acceptee(self) -> bool {
        self != Correction::Faux
    }

    fn rang(self) -> u8 {
        match self {
            Correction::Exact => 3,
            Correction::PresqueAccents => 2,
            Correction::FauteDeFrappe => 1,
            Correction::Faux => 0,
        }
    }
}

/// Articles facultatifs en tête de réponse.
const ARTICLES: &[&str] = &[
    "the", "a", "an", "to", "el", "la", "los", "las", "lo", "un", "una", "unos", "unas", "der",
    "die", "das", "den", "dem", "des", "ein", "eine", "einen", "il", "i", "gli", "le", "uno",
    "les", "une", "du",
];

/// Minuscules, sans parenthèses ni ponctuation de bord, sans article en tête.
fn nettoyer(s: &str) -> String {
    // Retire les précisions entre parenthèses : « chien (m.) ».
    let mut sans_par = String::new();
    let mut prof = 0;
    for c in s.chars() {
        match c {
            '(' | '[' => prof += 1,
            ')' | ']' if prof > 0 => prof -= 1,
            _ if prof == 0 => sans_par.push(c),
            _ => {}
        }
    }
    let mut t = super::normaliser(&sans_par);
    t = t
        .trim_matches(|c: char| ".!?¡¿,;:\"«»“”„ ".contains(c))
        .to_string();
    for elide in ["l'", "un'", "dell'"] {
        if let Some(r) = t.strip_prefix(elide) {
            if !r.trim().is_empty() {
                return r.trim().to_string();
            }
        }
    }
    if let Some((premier, reste)) = t.split_once(' ') {
        if ARTICLES.contains(&premier) && !reste.trim().is_empty() {
            return reste.trim().to_string();
        }
    }
    t
}

/// Retire les accents et diacritiques (ñ → n, ß → ss, œ → oe).
fn sans_accents(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => r.push('a'),
            'ç' => r.push('c'),
            'è' | 'é' | 'ê' | 'ë' => r.push('e'),
            'ì' | 'í' | 'î' | 'ï' => r.push('i'),
            'ñ' => r.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => r.push('o'),
            'ù' | 'ú' | 'û' | 'ü' => r.push('u'),
            'ý' | 'ÿ' => r.push('y'),
            'ß' => r.push_str("ss"),
            'œ' => r.push_str("oe"),
            'æ' => r.push_str("ae"),
            _ => r.push(c),
        }
    }
    r
}

/// Distance de Levenshtein (insertions, suppressions, substitutions), sur les caractères.
pub(crate) fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prec: Vec<usize> = (0..=b.len()).collect();
    let mut cour = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        cour[0] = i;
        for j in 1..=b.len() {
            let cout = usize::from(a[i - 1] != b[j - 1]);
            cour[j] = (prec[j] + 1).min(cour[j - 1] + 1).min(prec[j - 1] + cout);
        }
        std::mem::swap(&mut prec, &mut cour);
    }
    prec[b.len()]
}

fn comparer(reponse: &str, attendu: &str) -> Correction {
    let (r, a) = (nettoyer(reponse), nettoyer(attendu));
    if r.is_empty() || a.is_empty() {
        return Correction::Faux;
    }
    if r == a {
        return Correction::Exact;
    }
    // Arabe : les voyelles brèves ne s'écrivent pas d'ordinaire, et l'article « ال » est
    // facultatif ; une hamza ou une tā' marbūṭa oubliée est signalée comme un accent.
    if crate::arabe::contient_arabe(&a) {
        let sans = |s: &str| -> String {
            s.chars()
                .filter(|c| !crate::arabe::est_signe(*c) && *c != 'ـ')
                .collect::<String>()
        };
        let art = |s: String| s.strip_prefix("ال").map(str::to_string).unwrap_or(s);
        if art(sans(&r)) == art(sans(&a)) {
            return Correction::Exact;
        }
        let (rn, an) = (
            art(crate::arabe::sans_voyelles(&r)),
            art(crate::arabe::sans_voyelles(&a)),
        );
        if rn == an {
            return Correction::PresqueAccents;
        }
        if an.chars().count() > 4 && levenshtein(&rn, &an) <= 1 {
            return Correction::FauteDeFrappe;
        }
        return Correction::Faux;
    }
    let (rs, as_) = (sans_accents(&r), sans_accents(&a));
    if rs == as_ {
        return Correction::PresqueAccents;
    }
    if as_.chars().filter(|c| c.is_alphabetic()).count() > 4 && levenshtein(&rs, &as_) <= 1 {
        return Correction::FauteDeFrappe;
    }
    Correction::Faux
}

/// Compare la réponse d'un élève à la réponse attendue. Les variantes séparées
/// par « / », « , » ou « ; » dans `attendu` sont toutes acceptées ; l'article
/// (the, el, la, der, die, das, il, le, l'…) est facultatif des deux côtés.
pub fn correspond(reponse: &str, attendu: &str) -> Correction {
    let mut meilleur = comparer(reponse, attendu);
    for variante in attendu.split(['/', ',', ';']) {
        let c = comparer(reponse, variante);
        if c.rang() > meilleur.rang() {
            meilleur = c;
        }
    }
    meilleur
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lecture() {
        let t = "# Animaux\n\ndog = chien\ncat ; chat\nbird → oiseau\nhorse - cheval\nmouse\tsouris\n- cow : vache\nsans séparateur\nice-cream - glace\nto go -> aller\n";
        let p = lire_vocab(t);
        assert_eq!(
            p,
            vec![
                ("dog".into(), "chien".into()),
                ("cat".into(), "chat".into()),
                ("bird".into(), "oiseau".into()),
                ("horse".into(), "cheval".into()),
                ("mouse".into(), "souris".into()),
                ("cow".into(), "vache".into()),
                ("ice-cream".into(), "glace".into()),
                ("to go".into(), "aller".into()),
            ]
        );
        let v = Vocab::depuis_texte(Langue::Anglais, "Animaux", t);
        assert_eq!(v.paires.len(), 8);
        let j = serde_json::to_string(&v).unwrap();
        assert_eq!(serde_json::from_str::<Vocab>(&j).unwrap(), v);
    }

    #[test]
    fn correction() {
        assert_eq!(correspond("chien", "chien"), Correction::Exact);
        assert_eq!(correspond("  Chien. ", "chien"), Correction::Exact);
        assert_eq!(correspond("le chien", "chien"), Correction::Exact);
        assert_eq!(correspond("chien", "le chien"), Correction::Exact);
        assert_eq!(correspond("l'arbre", "arbre"), Correction::Exact);
        assert_eq!(correspond("Hund", "der Hund"), Correction::Exact);
        assert_eq!(correspond("the dog", "dog"), Correction::Exact);
        assert_eq!(correspond("go", "to go"), Correction::Exact);
        assert_eq!(correspond("la casa", "casa"), Correction::Exact);
        assert_eq!(correspond("bateau", "navire / bateau"), Correction::Exact);
        assert_eq!(correspond("bateau", "navire, bateau"), Correction::Exact);
        assert_eq!(correspond("chien", "chien (m.)"), Correction::Exact);
        assert_eq!(correspond("espanol", "español"), Correction::PresqueAccents);
        assert_eq!(
            correspond("Madchen", "das Mädchen"),
            Correction::PresqueAccents
        );
        assert_eq!(correspond("strasse", "Straße"), Correction::PresqueAccents);
        assert_eq!(
            correspond("elephant", "éléphant"),
            Correction::PresqueAccents
        );
        assert_eq!(correspond("maison", "maisson"), Correction::FauteDeFrappe);
        assert_eq!(
            correspond("bibliotheqe", "bibliothèque"),
            Correction::FauteDeFrappe
        );
        assert_eq!(
            correspond("chat", "chas"),
            Correction::Faux,
            "mot de 4 lettres : pas de tolérance"
        );
        assert_eq!(correspond("chien", "chat"), Correction::Faux);
        assert_eq!(correspond("", "chat"), Correction::Faux);
        assert!(Correction::FauteDeFrappe.acceptee());
        assert!(!Correction::Faux.acceptee());
    }

    #[test]
    fn distance() {
        assert_eq!(levenshtein("chat", "chat"), 0);
        assert_eq!(levenshtein("chat", "chats"), 1);
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert_eq!(levenshtein("", "abc"), 3);
    }
}
