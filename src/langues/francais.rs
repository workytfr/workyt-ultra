//! Français (FLE, fautes de conjugaison) : présent, imparfait, futur simple,
//! passé composé. 1er groupe par règles (ç, ge, è, é → è, ll / tt, y → i),
//! 2e groupe, irréguliers courants et leurs composés, verbes pronominaux.

use super::{remplacer_dernier, Conjugaison, Langue, Temps, NOTE_REGULIER};

const PRONOMS: [&str; 6] = ["je", "tu", "il / elle / on", "nous", "vous", "ils / elles"];
const REFLEXIFS: [&str; 6] = ["me", "te", "se", "nous", "vous", "se"];
const AVOIR: [&str; 6] = ["ai", "as", "a", "avons", "avez", "ont"];
const ETRE: [&str; 6] = ["suis", "es", "est", "sommes", "êtes", "sont"];
const T_PRES1: [&str; 6] = ["e", "es", "e", "ons", "ez", "ent"];
const T_PRES2: [&str; 6] = ["is", "is", "it", "issons", "issez", "issent"];
const T_IMP: [&str; 6] = ["ais", "ais", "ait", "ions", "iez", "aient"];
const T_FUT: [&str; 6] = ["ai", "as", "a", "ons", "ez", "ont"];

/// (infinitif, présent, radical du futur, participe passé, auxiliaire être ?)
const IRR: &[(&str, [&str; 6], &str, &str, bool)] = &[
    (
        "être",
        ["suis", "es", "est", "sommes", "êtes", "sont"],
        "ser",
        "été",
        false,
    ),
    (
        "avoir",
        ["ai", "as", "a", "avons", "avez", "ont"],
        "aur",
        "eu",
        false,
    ),
    (
        "aller",
        ["vais", "vas", "va", "allons", "allez", "vont"],
        "ir",
        "allé",
        true,
    ),
    (
        "faire",
        ["fais", "fais", "fait", "faisons", "faites", "font"],
        "fer",
        "fait",
        false,
    ),
    (
        "dire",
        ["dis", "dis", "dit", "disons", "dites", "disent"],
        "dir",
        "dit",
        false,
    ),
    (
        "pouvoir",
        ["peux", "peux", "peut", "pouvons", "pouvez", "peuvent"],
        "pourr",
        "pu",
        false,
    ),
    (
        "vouloir",
        ["veux", "veux", "veut", "voulons", "voulez", "veulent"],
        "voudr",
        "voulu",
        false,
    ),
    (
        "savoir",
        ["sais", "sais", "sait", "savons", "savez", "savent"],
        "saur",
        "su",
        false,
    ),
    (
        "venir",
        ["viens", "viens", "vient", "venons", "venez", "viennent"],
        "viendr",
        "venu",
        true,
    ),
    (
        "tenir",
        ["tiens", "tiens", "tient", "tenons", "tenez", "tiennent"],
        "tiendr",
        "tenu",
        false,
    ),
    (
        "prendre",
        ["prends", "prends", "prend", "prenons", "prenez", "prennent"],
        "prendr",
        "pris",
        false,
    ),
    (
        "voir",
        ["vois", "vois", "voit", "voyons", "voyez", "voient"],
        "verr",
        "vu",
        false,
    ),
    (
        "devoir",
        ["dois", "dois", "doit", "devons", "devez", "doivent"],
        "devr",
        "dû",
        false,
    ),
    (
        "mettre",
        ["mets", "mets", "met", "mettons", "mettez", "mettent"],
        "mettr",
        "mis",
        false,
    ),
    (
        "partir",
        ["pars", "pars", "part", "partons", "partez", "partent"],
        "partir",
        "parti",
        true,
    ),
    (
        "sortir",
        ["sors", "sors", "sort", "sortons", "sortez", "sortent"],
        "sortir",
        "sorti",
        true,
    ),
    (
        "dormir",
        ["dors", "dors", "dort", "dormons", "dormez", "dorment"],
        "dormir",
        "dormi",
        false,
    ),
    (
        "sentir",
        ["sens", "sens", "sent", "sentons", "sentez", "sentent"],
        "sentir",
        "senti",
        false,
    ),
    (
        "lire",
        ["lis", "lis", "lit", "lisons", "lisez", "lisent"],
        "lir",
        "lu",
        false,
    ),
    (
        "écrire",
        ["écris", "écris", "écrit", "écrivons", "écrivez", "écrivent"],
        "écrir",
        "écrit",
        false,
    ),
    (
        "boire",
        ["bois", "bois", "boit", "buvons", "buvez", "boivent"],
        "boir",
        "bu",
        false,
    ),
    (
        "croire",
        ["crois", "crois", "croit", "croyons", "croyez", "croient"],
        "croir",
        "cru",
        false,
    ),
    (
        "vivre",
        ["vis", "vis", "vit", "vivons", "vivez", "vivent"],
        "vivr",
        "vécu",
        false,
    ),
    (
        "connaître",
        [
            "connais",
            "connais",
            "connaît",
            "connaissons",
            "connaissez",
            "connaissent",
        ],
        "connaîtr",
        "connu",
        false,
    ),
    (
        "naître",
        ["nais", "nais", "naît", "naissons", "naissez", "naissent"],
        "naîtr",
        "né",
        true,
    ),
    (
        "mourir",
        ["meurs", "meurs", "meurt", "mourons", "mourez", "meurent"],
        "mourr",
        "mort",
        true,
    ),
    (
        "courir",
        ["cours", "cours", "court", "courons", "courez", "courent"],
        "courr",
        "couru",
        false,
    ),
    (
        "recevoir",
        [
            "reçois",
            "reçois",
            "reçoit",
            "recevons",
            "recevez",
            "reçoivent",
        ],
        "recevr",
        "reçu",
        false,
    ),
    (
        "ouvrir",
        ["ouvre", "ouvres", "ouvre", "ouvrons", "ouvrez", "ouvrent"],
        "ouvrir",
        "ouvert",
        false,
    ),
    (
        "couvrir",
        [
            "couvre", "couvres", "couvre", "couvrons", "couvrez", "couvrent",
        ],
        "couvrir",
        "couvert",
        false,
    ),
    (
        "offrir",
        ["offre", "offres", "offre", "offrons", "offrez", "offrent"],
        "offrir",
        "offert",
        false,
    ),
    (
        "souffrir",
        [
            "souffre",
            "souffres",
            "souffre",
            "souffrons",
            "souffrez",
            "souffrent",
        ],
        "souffrir",
        "souffert",
        false,
    ),
    (
        "envoyer",
        [
            "envoie", "envoies", "envoie", "envoyons", "envoyez", "envoient",
        ],
        "enverr",
        "envoyé",
        false,
    ),
];

/// Composés : (infinitif, verbe de base, auxiliaire être ?).
const DERIVES: &[(&str, &str, bool)] = &[
    ("apprendre", "prendre", false),
    ("comprendre", "prendre", false),
    ("reprendre", "prendre", false),
    ("surprendre", "prendre", false),
    ("devenir", "venir", true),
    ("revenir", "venir", true),
    ("parvenir", "venir", true),
    ("intervenir", "venir", true),
    ("prévenir", "venir", false),
    ("obtenir", "tenir", false),
    ("retenir", "tenir", false),
    ("contenir", "tenir", false),
    ("appartenir", "tenir", false),
    ("maintenir", "tenir", false),
    ("soutenir", "tenir", false),
    ("permettre", "mettre", false),
    ("promettre", "mettre", false),
    ("admettre", "mettre", false),
    ("remettre", "mettre", false),
    ("soumettre", "mettre", false),
    ("refaire", "faire", false),
    ("défaire", "faire", false),
    ("revoir", "voir", false),
    ("décrire", "écrire", false),
    ("relire", "lire", false),
    ("découvrir", "couvrir", false),
    ("repartir", "partir", true),
    ("ressortir", "sortir", true),
    ("endormir", "dormir", false),
    ("ressentir", "sentir", false),
    ("reconnaître", "connaître", false),
    ("renvoyer", "envoyer", false),
];

/// Verbes du 2e groupe courants.
const GROUPE2: &[&str] = &[
    "finir",
    "choisir",
    "réussir",
    "grandir",
    "grossir",
    "maigrir",
    "rougir",
    "pâlir",
    "punir",
    "remplir",
    "obéir",
    "désobéir",
    "réfléchir",
    "réagir",
    "agir",
    "bâtir",
    "applaudir",
    "vieillir",
    "rajeunir",
    "nourrir",
    "guérir",
    "ralentir",
    "saisir",
    "unir",
    "réunir",
    "investir",
    "avertir",
    "définir",
    "établir",
    "fournir",
    "garantir",
    "envahir",
    "trahir",
    "atterrir",
    "salir",
    "enrichir",
    "élargir",
    "accomplir",
    "aboutir",
    "rétablir",
    "frémir",
    "gémir",
    "jaillir",
    "mûrir",
    "noircir",
    "blanchir",
    "rafraîchir",
    "vernir",
];

/// Verbes du 1er groupe conjugués avec être.
const ETRE_GROUPE1: &[&str] = &[
    "arriver",
    "entrer",
    "rentrer",
    "rester",
    "tomber",
    "retourner",
    "monter",
    "décéder",
];
/// -eler / -eter qui prennent è au lieu de doubler la consonne.
const E_GRAVE_EXCEPTIONS: &[&str] = &[
    "acheter",
    "racheter",
    "geler",
    "dégeler",
    "congeler",
    "surgeler",
    "peler",
    "modeler",
    "harceler",
    "ciseler",
    "démanteler",
    "marteler",
    "crocheter",
    "fureter",
    "haleter",
];
/// h aspiré : pas d'élision (je hurle).
const H_ASPIRE: &[&str] = &[
    "hacher",
    "haïr",
    "hanter",
    "harceler",
    "hasarder",
    "hâter",
    "hausser",
    "heurter",
    "hisser",
    "hocher",
    "honnir",
    "hurler",
    "huer",
    "hacher",
    "hennir",
    "hérisser",
];

fn voyelle(c: char) -> bool {
    "aeiouyéèêëàâîïôûùœæ".contains(c)
}

/// Le mot commence-t-il par un son voyelle (élision : j'aime, j'habite) ?
fn elision(mot: &str, inf: &str) -> bool {
    match mot.chars().next() {
        Some('h') => !H_ASPIRE.contains(&inf),
        Some(c) => voyelle(c),
        None => false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Alter {
    Aucune,
    /// lever → je lève
    EGrave,
    /// préférer → je préfère
    EAiguGrave,
    /// appeler → j'appelle
    Double,
    /// nettoyer → je nettoie
    YI,
}

fn alteration(radical: &str, inf: &str) -> Alter {
    if radical.ends_with("oy") || radical.ends_with("uy") || radical.ends_with("ay") {
        return Alter::YI;
    }
    let c: Vec<char> = radical.chars().collect();
    let Some(pos) = c.iter().rposition(|x| voyelle(*x)) else {
        return Alter::Aucune;
    };
    let apres = c.len() - pos - 1;
    if apres == 0 {
        return Alter::Aucune;
    }
    match c[pos] {
        'é' => Alter::EAiguGrave,
        'e' if apres == 1 && pos > 0 && !voyelle(c[pos - 1]) => {
            if matches!(c[c.len() - 1], 'l' | 't') && !E_GRAVE_EXCEPTIONS.contains(&inf) {
                Alter::Double
            } else {
                Alter::EGrave
            }
        }
        _ => Alter::Aucune,
    }
}

fn alterer(radical: &str, a: Alter) -> String {
    match a {
        Alter::Aucune => radical.to_string(),
        Alter::EGrave => remplacer_dernier(radical, 'e', "è"),
        Alter::EAiguGrave => remplacer_dernier(radical, 'é', "è"),
        Alter::Double => format!("{radical}{}", radical.chars().last().unwrap_or(' ')),
        Alter::YI => remplacer_dernier(radical, 'y', "i"),
    }
}

/// Radical + terminaison avec ç / ge devant a et o (nous commençons, il mangeait).
fn unir(radical: &str, ter: &str) -> String {
    if ter.starts_with(['a', 'o']) {
        if let Some(r) = radical.strip_suffix('c') {
            return format!("{r}ç{ter}");
        }
        if radical.ends_with('g') {
            return format!("{radical}e{ter}");
        }
    }
    format!("{radical}{ter}")
}

struct Formes {
    pres: [String; 6],
    imp: [String; 6],
    fut: [String; 6],
    pp: String,
    etre: bool,
    groupe: &'static str,
    notes: Vec<String>,
    connu: bool,
}

fn irregulier(inf: &str) -> Option<Formes> {
    let (base, prefixe, etre_derive) = match DERIVES.iter().find(|d| d.0 == inf) {
        Some(&(_, b, e)) => (b, &inf[..inf.len() - b.len()], Some(e)),
        None => (inf, "", None),
    };
    let &(_, pres, fut, pp, etre) = IRR.iter().find(|e| e.0 == base)?;
    let pres: [String; 6] = pres.map(|f| format!("{prefixe}{f}"));
    let rad_imp = if base == "être" {
        "ét".to_string()
    } else {
        pres[3].strip_suffix("ons").unwrap_or(&pres[3]).to_string()
    };
    let mut notes = Vec::new();
    if !prefixe.is_empty() {
        notes.push(format!("Se conjugue comme {base}."));
    }
    Some(Formes {
        imp: T_IMP.map(|t| format!("{rad_imp}{t}")),
        fut: T_FUT.map(|t| format!("{prefixe}{fut}{t}")),
        pp: format!("{prefixe}{pp}"),
        etre: etre_derive.unwrap_or(etre),
        groupe: if matches!(base, "être" | "avoir") {
            "auxiliaire"
        } else {
            "3e groupe (irrégulier)"
        },
        pres,
        notes,
        connu: true,
    })
}

fn premier_groupe(inf: &str) -> Option<Formes> {
    let radical = inf.strip_suffix("er")?;
    if radical.is_empty() {
        return None;
    }
    let a = alteration(radical, inf);
    let alt = alterer(radical, a);
    let pres = std::array::from_fn(|i| {
        let r = if matches!(i, 0 | 1 | 2 | 5) {
            alt.as_str()
        } else {
            radical
        };
        unir(r, T_PRES1[i])
    });
    let imp = T_IMP.map(|t| unir(radical, t));
    let rad_fut = match a {
        Alter::EGrave | Alter::Double | Alter::YI => format!("{alt}er"),
        _ => inf.to_string(),
    };
    let mut notes = Vec::new();
    match a {
        Alter::EGrave => notes.push("e → è devant une syllabe muette (j'achète, nous achetons, j'achèterai).".into()),
        Alter::Double => notes.push("l ou t doublé devant un e muet (j'appelle, je jette, nous appelons).".into()),
        Alter::EAiguGrave => notes.push(
            "é → è devant une terminaison muette (je préfère) ; le futur garde é (je préférerai, ou préfèrerai en orthographe rectifiée).".into(),
        ),
        Alter::YI => {
            notes.push("y → i devant un e muet (je nettoie, je nettoierai).".into());
            if radical.ends_with("ay") {
                notes.push("Pour les verbes en -ayer, les deux formes sont admises : je paie / je paye.".into());
            }
        }
        Alter::Aucune => {}
    }
    if radical.ends_with('c') {
        notes.push("c → ç devant a et o (nous commençons, il commençait).".into());
    }
    if radical.ends_with('g') {
        notes.push("g → ge devant a et o (nous mangeons, il mangeait).".into());
    }
    Some(Formes {
        pres,
        imp,
        fut: T_FUT.map(|t| format!("{rad_fut}{t}")),
        pp: format!("{radical}é"),
        etre: ETRE_GROUPE1.contains(&inf),
        groupe: "1er groupe",
        notes,
        connu: false,
    })
}

fn deuxieme_groupe(inf: &str) -> Option<Formes> {
    let radical = inf.strip_suffix("ir")?;
    if radical.is_empty() {
        return None;
    }
    let connu = GROUPE2.contains(&inf);
    let mut notes = Vec::new();
    if !connu {
        notes.push("Conjugué comme un verbe du 2e groupe (finir) : attention, beaucoup de verbes en -ir sont du 3e groupe (partir, venir, ouvrir…).".into());
    }
    Some(Formes {
        pres: T_PRES2.map(|t| format!("{radical}{t}")),
        imp: T_IMP.map(|t| format!("{radical}iss{t}")),
        fut: T_FUT.map(|t| format!("{inf}{t}")),
        pp: format!("{radical}i"),
        etre: false,
        groupe: "2e groupe",
        notes,
        connu,
    })
}

pub(super) fn conjuguer(entree: &str) -> Option<Conjugaison> {
    let (inf, pronominal) = if let Some(r) = entree.strip_prefix("se ") {
        (r, true)
    } else if let Some(r) = entree.strip_prefix("s'") {
        (r, true)
    } else {
        (entree, false)
    };
    if inf.chars().count() < 3 || !inf.chars().all(char::is_alphabetic) {
        return None;
    }
    let mut f = if let Some(f) = irregulier(inf) {
        f
    } else if inf.ends_with("er") && inf != "aller" {
        let mut f = premier_groupe(inf)?;
        f.connu = false;
        f
    } else if inf.ends_with("ir") {
        deuxieme_groupe(inf)?
    } else {
        return None; // -re, -oir inconnus : trop irréguliers pour être devinés.
    };
    if f.groupe == "1er groupe" {
        f.notes
            .insert(0, "Verbe du 1er groupe : conjugaison régulière.".into());
    }
    if !f.connu && f.groupe == "2e groupe" {
        f.notes.push(NOTE_REGULIER.into());
    }
    let etre = pronominal || f.etre;
    if matches!(
        inf,
        "monter" | "descendre" | "passer" | "sortir" | "rentrer" | "retourner"
    ) {
        f.notes.push("Avec un complément d'objet direct, l'auxiliaire devient avoir (j'ai sorti la poubelle).".into());
    }
    f.notes.push(if etre {
        "Passé composé avec être : le participe s'accorde avec le sujet.".into()
    } else {
        "Passé composé avec avoir.".into()
    });

    // Assemblage avec élision (j'aime, je m'appelle, tu t'es levé).
    let ligne = |i: usize, verbe: &str| -> (String, String) {
        let forme = if pronominal {
            let r = REFLEXIFS[i];
            if i != 3 && i != 4 && elision(verbe, inf) {
                format!("{}'{verbe}", &r[..1])
            } else {
                format!("{r} {verbe}")
            }
        } else {
            verbe.to_string()
        };
        let pronom = if i == 0 && elision(&forme, inf) {
            "j'".to_string()
        } else {
            PRONOMS[i].to_string()
        };
        (pronom, forme)
    };
    let temps_simple = |nom: &str, t: &[String; 6]| Temps {
        nom: nom.into(),
        formes: (0..6).map(|i| ligne(i, &t[i])).collect(),
    };
    let pp = &f.pp;
    let compose: [String; 6] = std::array::from_fn(|i| {
        if etre {
            let accord = match i {
                0..=2 => format!("{pp}(e)"),
                4 => format!("{pp}(e)(s)"),
                _ if pp.ends_with('s') => format!("{pp}(es)"),
                _ => format!("{pp}(e)s"),
            };
            format!("{} {accord}", ETRE[i])
        } else {
            format!("{} {pp}", AVOIR[i])
        }
    });
    let infinitif = if pronominal {
        if elision(inf, inf) {
            format!("s'{inf}")
        } else {
            format!("se {inf}")
        }
    } else {
        inf.to_string()
    };
    Some(Conjugaison {
        infinitif,
        langue: Langue::Francais,
        groupe: f.groupe.to_string(),
        traduction_fr: None,
        temps: vec![
            temps_simple("Présent", &f.pres),
            temps_simple("Imparfait", &f.imp),
            temps_simple("Futur simple", &f.fut),
            temps_simple("Passé composé", &compose),
        ],
        notes: f.notes,
    })
}

#[cfg(test)]
pub(super) fn tous() -> Vec<String> {
    IRR.iter()
        .map(|e| e.0)
        .chain(DERIVES.iter().map(|e| e.0))
        .chain(GROUPE2.iter().copied())
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{conjuguer, Langue};

    fn f(v: &str, t: &str, p: &str) -> String {
        conjuguer(Langue::Francais, v)
            .unwrap_or_else(|| panic!("{v} inconnu"))
            .forme(t, p)
            .unwrap_or_else(|| panic!("{v} {t} {p}"))
            .to_string()
    }

    fn tout(v: &str, t: &str) -> Vec<String> {
        conjuguer(Langue::Francais, v)
            .unwrap()
            .temps(t)
            .unwrap()
            .formes
            .iter()
            .map(|x| x.1.clone())
            .collect()
    }

    #[test]
    fn premier_groupe() {
        assert_eq!(
            tout("chanter", "Présent"),
            ["chante", "chantes", "chante", "chantons", "chantez", "chantent"]
        );
        assert_eq!(
            tout("chanter", "Imparfait"),
            [
                "chantais",
                "chantais",
                "chantait",
                "chantions",
                "chantiez",
                "chantaient"
            ]
        );
        assert_eq!(
            tout("chanter", "Futur"),
            [
                "chanterai",
                "chanteras",
                "chantera",
                "chanterons",
                "chanterez",
                "chanteront"
            ]
        );
        assert_eq!(f("chanter", "Passé composé", "je"), "ai chanté");
        assert_eq!(f("aimer", "Présent", "je"), "aime");
        let c = conjuguer(Langue::Francais, "aimer").unwrap();
        assert_eq!(c.temps("Présent").unwrap().formes[0].0, "j'");
        assert_eq!(f("manger", "Présent", "nous"), "mangeons");
        assert_eq!(f("manger", "Imparfait", "je"), "mangeais");
        assert_eq!(f("manger", "Imparfait", "nous"), "mangions");
        assert_eq!(f("commencer", "Présent", "nous"), "commençons");
        assert_eq!(f("commencer", "Imparfait", "vous"), "commenciez");
        assert_eq!(f("acheter", "Présent", "je"), "achète");
        assert_eq!(f("acheter", "Présent", "nous"), "achetons");
        assert_eq!(f("acheter", "Futur", "je"), "achèterai");
        assert_eq!(f("lever", "Présent", "ils"), "lèvent");
        assert_eq!(f("appeler", "Présent", "je"), "appelle");
        assert_eq!(f("appeler", "Présent", "vous"), "appelez");
        assert_eq!(f("appeler", "Futur", "je"), "appellerai");
        assert_eq!(f("jeter", "Présent", "tu"), "jettes");
        assert_eq!(f("préférer", "Présent", "je"), "préfère");
        assert_eq!(f("préférer", "Présent", "nous"), "préférons");
        assert_eq!(f("préférer", "Futur", "je"), "préférerai");
        assert_eq!(f("nettoyer", "Présent", "je"), "nettoie");
        assert_eq!(f("nettoyer", "Futur", "il"), "nettoiera");
        assert_eq!(f("créer", "Futur", "je"), "créerai");
        assert_eq!(f("arriver", "Passé composé", "nous"), "sommes arrivé(e)s");
    }

    #[test]
    fn deuxieme_groupe() {
        assert_eq!(
            tout("finir", "Présent"),
            [
                "finis",
                "finis",
                "finit",
                "finissons",
                "finissez",
                "finissent"
            ]
        );
        assert_eq!(f("finir", "Imparfait", "nous"), "finissions");
        assert_eq!(f("finir", "Futur", "je"), "finirai");
        assert_eq!(f("choisir", "Passé composé", "il"), "a choisi");
    }

    #[test]
    fn irreguliers() {
        assert_eq!(f("aller", "Présent", "nous"), "allons");
        assert_eq!(f("aller", "Présent", "ils"), "vont");
        assert_eq!(f("aller", "Futur", "je"), "irai");
        assert_eq!(f("aller", "Passé composé", "je"), "suis allé(e)");
        assert_eq!(f("aller", "Imparfait", "je"), "allais");
        assert_eq!(f("être", "Imparfait", "nous"), "étions");
        assert_eq!(f("être", "Passé composé", "j'"), "ai été");
        assert_eq!(f("avoir", "Présent", "ils"), "ont");
        assert_eq!(f("faire", "Présent", "vous"), "faites");
        assert_eq!(f("faire", "Imparfait", "je"), "faisais");
        assert_eq!(f("faire", "Futur", "je"), "ferai");
        assert_eq!(f("dire", "Présent", "vous"), "dites");
        assert_eq!(f("pouvoir", "Futur", "je"), "pourrai");
        assert_eq!(f("vouloir", "Présent", "ils"), "veulent");
        assert_eq!(f("savoir", "Futur", "tu"), "sauras");
        assert_eq!(f("venir", "Passé composé", "elle"), "est venu(e)");
        assert_eq!(f("prendre", "Présent", "ils"), "prennent");
        assert_eq!(f("voir", "Imparfait", "nous"), "voyions");
        assert_eq!(f("voir", "Futur", "je"), "verrai");
        assert_eq!(f("devoir", "Passé composé", "j'"), "ai dû");
        assert_eq!(f("mettre", "Passé composé", "il"), "a mis");
        assert_eq!(f("comprendre", "Présent", "nous"), "comprenons");
        assert_eq!(f("devenir", "Passé composé", "il"), "est devenu(e)");
        assert_eq!(f("obtenir", "Futur", "je"), "obtiendrai");
        assert_eq!(f("envoyer", "Futur", "je"), "enverrai");
    }

    #[test]
    fn pronominaux_et_inconnus() {
        assert_eq!(f("se lever", "Présent", "je"), "me lève");
        assert_eq!(f("s'appeler", "Présent", "je"), "m'appelle");
        assert_eq!(f("se lever", "Passé composé", "tu"), "t'es levé(e)");
        assert_eq!(
            f("se lever", "Passé composé", "nous"),
            "nous sommes levé(e)s"
        );
        let c = conjuguer(Langue::Francais, "googler").unwrap();
        assert_eq!(c.groupe, "1er groupe");
        assert!(conjuguer(Langue::Francais, "craindre").is_none());
        assert_eq!(f("habiter", "Présent", "j'"), "habite");
        let c = conjuguer(Langue::Francais, "hurler").unwrap();
        assert_eq!(c.temps("Présent").unwrap().formes[0].0, "je");
    }
}
