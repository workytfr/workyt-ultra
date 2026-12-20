//! Arabe : conjugaison des verbes trilitères sains de la forme I (فَعَلَ), au passé (الماضي),
//! au présent (المضارع), au futur (سَـ + présent) et à l'impératif (الأمر).
//!
//! Les formes sont écrites avec leurs voyelles (harakat), comme dans les manuels. Un verbe se
//! cherche en arabe, avec ou sans voyelles (« كتب », « كَتَبَ », « يكتب »), ou par son sens
//! en français (« écrire »).
//!
//! Seuls les verbes sains (sans و, ي ni hamza, sans lettre redoublée) sont générés par la
//! règle : les verbes « faibles » (قال، مشى، وصل…) changent de forme et ne sont pas devinés.

use super::{Conjugaison, Langue, Temps};
use crate::arabe::sans_voyelles;

const FATHA: char = '\u{064E}';
const DAMMA: char = '\u{064F}';
const KASRA: char = '\u{0650}';
const SUKUN: char = '\u{0652}';
const SHADDA: char = '\u{0651}';

/// (passé vocalisé, voyelle du présent : 'a', 'i' ou 'u', sens en français)
pub(crate) const VERBES: &[(&str, char, &str)] = &[
    ("كَتَبَ", 'u', "écrire"),
    ("دَرَسَ", 'u', "étudier"),
    ("فَتَحَ", 'a', "ouvrir"),
    ("ذَهَبَ", 'a', "aller"),
    ("جَلَسَ", 'i', "s'asseoir"),
    ("شَرِبَ", 'a', "boire"),
    ("لَعِبَ", 'a', "jouer"),
    ("فَهِمَ", 'a', "comprendre"),
    ("عَمِلَ", 'a', "travailler"),
    ("سَمِعَ", 'a', "entendre, écouter"),
    ("رَسَمَ", 'u', "dessiner"),
    ("دَخَلَ", 'u', "entrer"),
    ("خَرَجَ", 'u', "sortir"),
    ("طَبَخَ", 'u', "cuisiner"),
    ("نَظَرَ", 'u', "regarder"),
    ("شَكَرَ", 'u', "remercier"),
    ("حَضَرَ", 'u', "être présent, assister"),
    ("رَكِبَ", 'a', "monter (à cheval, en voiture)"),
    ("حَمَلَ", 'i', "porter"),
    ("رَجَعَ", 'i', "revenir"),
    ("عَرَفَ", 'i', "connaître, savoir"),
    ("غَسَلَ", 'i', "laver"),
    ("نَزَلَ", 'i', "descendre"),
    ("صَنَعَ", 'a', "fabriquer"),
    ("سَبَحَ", 'a', "nager"),
    ("ضَرَبَ", 'i', "frapper"),
    ("نَجَحَ", 'a', "réussir"),
    ("بَحَثَ", 'a', "chercher"),
    ("دَفَعَ", 'a', "payer, pousser"),
    ("قَطَعَ", 'a', "couper"),
    ("زَرَعَ", 'a', "planter, cultiver"),
    ("حَفِظَ", 'a', "apprendre par cœur"),
    ("فَرِحَ", 'a', "se réjouir"),
    ("تَعِبَ", 'a', "se fatiguer"),
    ("كَسَرَ", 'i', "casser"),
    ("صَبَرَ", 'i', "patienter"),
    ("جَمَعَ", 'a', "rassembler"),
    ("تَرَكَ", 'u', "laisser, quitter"),
    ("سَرَقَ", 'i', "voler (dérober)"),
    ("رَقَصَ", 'u', "danser"),
    ("شَرَحَ", 'a', "expliquer"),
    ("طَلَبَ", 'u', "demander"),
    ("سَقَطَ", 'u', "tomber"),
    ("قَعَدَ", 'u', "s'asseoir"),
    ("ضَحِكَ", 'a', "rire"),
    ("كَذَبَ", 'i', "mentir"),
    ("حَكَمَ", 'u', "gouverner, juger"),
    ("خَدَمَ", 'u', "servir"),
    ("شَعَرَ", 'u', "ressentir"),
    ("صَعِدَ", 'a', "monter"),
    ("لَبِسَ", 'a', "s'habiller, porter (un vêtement)"),
    ("رَفَضَ", 'u', "refuser"),
];

/// Pronoms, dans l'ordre des manuels : je, nous, tu (m.), tu (f.), vous deux, vous (m.),
/// vous (f.), il, elle, eux deux, elles deux, ils, elles.
const PRONOMS: [&str; 13] = [
    "أنا · je",
    "نحن · nous",
    "أنتَ · tu (m.)",
    "أنتِ · tu (f.)",
    "أنتما · vous deux",
    "أنتم · vous (m.)",
    "أنتنّ · vous (f.)",
    "هو · il",
    "هي · elle",
    "هما · eux deux",
    "هما · elles deux",
    "هم · ils",
    "هنّ · elles",
];

const IMPERATIF: [&str; 5] = [
    "أنتَ · tu (m.)",
    "أنتِ · tu (f.)",
    "أنتما · vous deux",
    "أنتم · vous (m.)",
    "أنتنّ · vous (f.)",
];

fn voyelle(v: char) -> char {
    match v {
        'u' => DAMMA,
        'i' => KASRA,
        _ => FATHA,
    }
}

/// Les trois lettres et la voyelle de la 2e lettre au passé.
fn racine(passe: &str) -> Option<([char; 3], char)> {
    let chars: Vec<char> = passe.chars().collect();
    let lettres: Vec<(usize, char)> = chars
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, c)| !crate::arabe::est_signe(*c))
        .collect();
    if lettres.len() != 3 {
        return None;
    }
    let v2 = chars
        .get(lettres[1].0 + 1)
        .copied()
        .filter(|c| crate::arabe::est_signe(*c))
        .unwrap_or(FATHA);
    Some(([lettres[0].1, lettres[1].1, lettres[2].1], v2))
}

fn s(parts: &[&dyn std::fmt::Display]) -> String {
    parts.iter().map(|p| p.to_string()).collect()
}

/// Conjugue un verbe sain de forme I.
fn tableau(passe: &str, present: char, sens: &str) -> Option<Conjugaison> {
    let ([r1, r2, r3], v2) = racine(passe)?;
    let vp = voyelle(present);
    let tronc = s(&[&r1, &FATHA, &r2, &v2, &r3]);
    let passe_formes = [
        s(&[&tronc, &SUKUN, &'ت', &DAMMA]),
        s(&[&tronc, &SUKUN, &'ن', &FATHA, &'ا']),
        s(&[&tronc, &SUKUN, &'ت', &FATHA]),
        s(&[&tronc, &SUKUN, &'ت', &KASRA]),
        s(&[&tronc, &SUKUN, &'ت', &DAMMA, &'م', &FATHA, &'ا']),
        s(&[&tronc, &SUKUN, &'ت', &DAMMA, &'م', &SUKUN]),
        s(&[&tronc, &SUKUN, &'ت', &DAMMA, &'ن', &SHADDA, &FATHA]),
        s(&[&tronc, &FATHA]),
        s(&[&tronc, &FATHA, &'ت', &SUKUN]),
        s(&[&tronc, &FATHA, &'ا']),
        s(&[&tronc, &FATHA, &'ت', &FATHA, &'ا']),
        s(&[&tronc, &DAMMA, &'و', &'ا']),
        s(&[&tronc, &SUKUN, &'ن', &FATHA]),
    ];
    let mid = s(&[&r1, &SUKUN, &r2, &vp, &r3]);
    let pre = |p: char, fin: &str| s(&[&p, &FATHA, &mid, &fin]);
    let fins: [(char, String); 13] = [
        ('أ', DAMMA.to_string()),
        ('ن', DAMMA.to_string()),
        ('ت', DAMMA.to_string()),
        ('ت', s(&[&KASRA, &'ي', &'ن', &FATHA])),
        ('ت', s(&[&FATHA, &'ا', &'ن', &KASRA])),
        ('ت', s(&[&DAMMA, &'و', &'ن', &FATHA])),
        ('ت', s(&[&SUKUN, &'ن', &FATHA])),
        ('ي', DAMMA.to_string()),
        ('ت', DAMMA.to_string()),
        ('ي', s(&[&FATHA, &'ا', &'ن', &KASRA])),
        ('ت', s(&[&FATHA, &'ا', &'ن', &KASRA])),
        ('ي', s(&[&DAMMA, &'و', &'ن', &FATHA])),
        ('ي', s(&[&SUKUN, &'ن', &FATHA])),
    ];
    let present_formes: Vec<String> = fins.iter().map(|(p, f)| pre(*p, f)).collect();
    let futur: Vec<String> = present_formes
        .iter()
        .map(|f| format!("س{FATHA}{f}"))
        .collect();
    // Impératif : alif d'appui, voyelle u si le présent est en u, sinon i.
    let alif = s(&[&'ا', &if present == 'u' { DAMMA } else { KASRA }]);
    let imp = |fin: &str| s(&[&alif, &mid, &fin]);
    let imperatif = [
        imp(&SUKUN.to_string()),
        imp(&s(&[&KASRA, &'ي'])),
        imp(&s(&[&FATHA, &'ا'])),
        imp(&s(&[&DAMMA, &'و', &'ا'])),
        imp(&s(&[&SUKUN, &'ن', &FATHA])),
    ];
    let schema = match present {
        'u' => "يَفْعُلُ",
        'i' => "يَفْعِلُ",
        _ => "يَفْعَلُ",
    };
    Some(Conjugaison {
        infinitif: passe.to_string(),
        langue: Langue::Arabe,
        groupe: format!("verbe sain, forme I · présent en {schema}"),
        traduction_fr: Some(sens.to_string()),
        temps: vec![
            Temps::depuis("Passé · الماضي", &PRONOMS, passe_formes),
            Temps::depuis("Présent · المضارع", &PRONOMS, present_formes),
            Temps::depuis("Futur · المستقبل", &PRONOMS, futur),
            Temps::depuis("Impératif · الأمر", &IMPERATIF, imperatif),
        ],
        notes: vec![
            "On cite un verbe arabe au passé, à la 3e personne (« il a écrit ») : c'est son entrée de dictionnaire.".into(),
            "Les voyelles brèves (harakat) sont notées pour apprendre ; un texte courant ne les écrit pas.".into(),
        ],
    })
}

/// Cherche un verbe : en arabe (passé, présent, avec ou sans voyelles) ou par son sens.
pub fn conjuguer(v: &str) -> Option<Conjugaison> {
    let q = sans_voyelles(v.trim());
    let fr = v.trim().to_lowercase();
    let fr = fr.trim_start_matches("to ").to_string();
    for (passe, present, sens) in VERBES {
        let nu = sans_voyelles(passe);
        // Présent à la 3e personne : ي + racine.
        let present_nu = format!("ي{nu}");
        let sens_ok = !fr.is_empty()
            && !crate::arabe::contient_arabe(&fr)
            && sens.split(", ").any(|s| {
                s.trim_start_matches("s'").trim() == fr.trim_start_matches("s'").trim() || *s == fr
            });
        if q == nu || q == present_nu || sens_ok {
            return tableau(passe, *present, sens);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arabe::sans_voyelles as nu;

    #[test]
    fn kataba() {
        let c = conjuguer("كتب").unwrap();
        let t = &c.temps[0];
        assert_eq!(t.formes[0].1, "كَتَبْتُ");
        assert_eq!(t.formes[7].1, "كَتَبَ");
        assert_eq!(t.formes[11].1, "كَتَبُوا");
        let p = &c.temps[1];
        assert_eq!(p.formes[0].1, "أَكْتُبُ");
        assert_eq!(p.formes[3].1, "تَكْتُبِينَ");
        assert_eq!(p.formes[11].1, "يَكْتُبُونَ");
        assert_eq!(c.temps[2].formes[7].1, "سَيَكْتُبُ");
        assert_eq!(c.temps[3].formes[0].1, "اُكْتُبْ");
    }

    #[test]
    fn par_le_sens_et_le_present() {
        assert_eq!(nu(&conjuguer("écrire").unwrap().infinitif), "كتب");
        assert_eq!(nu(&conjuguer("يكتب").unwrap().infinitif), "كتب");
        assert_eq!(nu(&conjuguer("s'asseoir").unwrap().infinitif), "جلس");
        // Passé en i, présent en a.
        let c = conjuguer("شرب").unwrap();
        assert_eq!(c.temps[0].formes[7].1, "شَرِبَ");
        assert_eq!(c.temps[1].formes[7].1, "يَشْرَبُ");
        assert_eq!(c.temps[3].formes[0].1, "اِشْرَبْ");
        assert!(conjuguer("قال").is_none());
    }

    #[test]
    fn tous_les_verbes() {
        for (p, _, _) in VERBES {
            let c = tableau(p, 'a', "x").unwrap_or_else(|| panic!("{p}"));
            assert!(c
                .temps
                .iter()
                .all(|t| t.formes.iter().all(|(_, f)| !f.is_empty())));
        }
    }
}
