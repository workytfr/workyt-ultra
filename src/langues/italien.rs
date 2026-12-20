//! Italien : presente, passato prossimo (avere ou essere, avec accord),
//! imperfetto, futuro semplice. Réguliers en -are, -ere, -ire (avec -isc-),
//! verbes en -urre (tradurre), pronominaux (alzarsi) et irréguliers courants.

use super::{six, Conjugaison, Langue, Temps, NOTE_REGULIER};

const PRONOMS: [&str; 6] = ["io", "tu", "lui / lei", "noi", "voi", "loro"];
const REFLEXIFS: [&str; 6] = ["mi", "ti", "si", "ci", "vi", "si"];
const AVERE: [&str; 6] = ["ho", "hai", "ha", "abbiamo", "avete", "hanno"];
const ESSERE: [&str; 6] = ["sono", "sei", "è", "siamo", "siete", "sono"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Classe {
    Are,
    Ere,
    Ire,
}

struct Irr {
    inf: &'static str,
    fr: &'static str,
    presente: Option<[&'static str; 6]>,
    imperfetto: Option<[&'static str; 6]>,
    /// Radical du futur (sar-, andr-…).
    futuro: Option<&'static str>,
    participio: Option<&'static str>,
    essere: bool,
}

const B: Irr = Irr {
    inf: "",
    fr: "",
    presente: None,
    imperfetto: None,
    futuro: None,
    participio: None,
    essere: false,
};

const IRR: &[Irr] = &[
    Irr {
        inf: "essere",
        fr: "être",
        presente: Some(["sono", "sei", "è", "siamo", "siete", "sono"]),
        imperfetto: Some(["ero", "eri", "era", "eravamo", "eravate", "erano"]),
        futuro: Some("sar"),
        participio: Some("stato"),
        essere: true,
    },
    Irr {
        inf: "avere",
        fr: "avoir",
        presente: Some(["ho", "hai", "ha", "abbiamo", "avete", "hanno"]),
        futuro: Some("avr"),
        ..B
    },
    Irr {
        inf: "fare",
        fr: "faire",
        presente: Some(["faccio", "fai", "fa", "facciamo", "fate", "fanno"]),
        imperfetto: Some([
            "facevo", "facevi", "faceva", "facevamo", "facevate", "facevano",
        ]),
        futuro: Some("far"),
        participio: Some("fatto"),
        ..B
    },
    Irr {
        inf: "andare",
        fr: "aller",
        presente: Some(["vado", "vai", "va", "andiamo", "andate", "vanno"]),
        futuro: Some("andr"),
        essere: true,
        ..B
    },
    Irr {
        inf: "venire",
        fr: "venir",
        presente: Some(["vengo", "vieni", "viene", "veniamo", "venite", "vengono"]),
        futuro: Some("verr"),
        participio: Some("venuto"),
        essere: true,
        ..B
    },
    Irr {
        inf: "dire",
        fr: "dire",
        presente: Some(["dico", "dici", "dice", "diciamo", "dite", "dicono"]),
        imperfetto: Some([
            "dicevo", "dicevi", "diceva", "dicevamo", "dicevate", "dicevano",
        ]),
        participio: Some("detto"),
        ..B
    },
    Irr {
        inf: "potere",
        fr: "pouvoir",
        presente: Some(["posso", "puoi", "può", "possiamo", "potete", "possono"]),
        futuro: Some("potr"),
        ..B
    },
    Irr {
        inf: "volere",
        fr: "vouloir",
        presente: Some(["voglio", "vuoi", "vuole", "vogliamo", "volete", "vogliono"]),
        futuro: Some("vorr"),
        ..B
    },
    Irr {
        inf: "dovere",
        fr: "devoir",
        presente: Some(["devo", "devi", "deve", "dobbiamo", "dovete", "devono"]),
        futuro: Some("dovr"),
        ..B
    },
    Irr {
        inf: "stare",
        fr: "être, rester ; aller (stare bene)",
        presente: Some(["sto", "stai", "sta", "stiamo", "state", "stanno"]),
        futuro: Some("star"),
        essere: true,
        ..B
    },
    Irr {
        inf: "dare",
        fr: "donner",
        presente: Some(["do", "dai", "dà", "diamo", "date", "danno"]),
        futuro: Some("dar"),
        ..B
    },
    Irr {
        inf: "sapere",
        fr: "savoir",
        presente: Some(["so", "sai", "sa", "sappiamo", "sapete", "sanno"]),
        futuro: Some("sapr"),
        ..B
    },
    Irr {
        inf: "uscire",
        fr: "sortir",
        presente: Some(["esco", "esci", "esce", "usciamo", "uscite", "escono"]),
        essere: true,
        ..B
    },
    Irr {
        inf: "bere",
        fr: "boire",
        presente: Some(["bevo", "bevi", "beve", "beviamo", "bevete", "bevono"]),
        imperfetto: Some([
            "bevevo", "bevevi", "beveva", "bevevamo", "bevevate", "bevevano",
        ]),
        futuro: Some("berr"),
        participio: Some("bevuto"),
        ..B
    },
    Irr {
        inf: "rimanere",
        fr: "rester",
        presente: Some([
            "rimango",
            "rimani",
            "rimane",
            "rimaniamo",
            "rimanete",
            "rimangono",
        ]),
        futuro: Some("rimarr"),
        participio: Some("rimasto"),
        essere: true,
        ..B
    },
    Irr {
        inf: "morire",
        fr: "mourir",
        presente: Some(["muoio", "muori", "muore", "moriamo", "morite", "muoiono"]),
        participio: Some("morto"),
        essere: true,
        ..B
    },
    Irr {
        inf: "piacere",
        fr: "plaire",
        presente: Some([
            "piaccio",
            "piaci",
            "piace",
            "piacciamo",
            "piacete",
            "piacciono",
        ]),
        participio: Some("piaciuto"),
        essere: true,
        ..B
    },
    // Futur ou participe seul irrégulier.
    Irr {
        inf: "vedere",
        fr: "voir",
        futuro: Some("vedr"),
        participio: Some("visto"),
        ..B
    },
    Irr {
        inf: "vivere",
        fr: "vivre",
        futuro: Some("vivr"),
        participio: Some("vissuto"),
        ..B
    },
    Irr {
        inf: "cadere",
        fr: "tomber",
        futuro: Some("cadr"),
        essere: true,
        ..B
    },
    Irr {
        inf: "prendere",
        fr: "prendre",
        participio: Some("preso"),
        ..B
    },
    Irr {
        inf: "mettere",
        fr: "mettre",
        participio: Some("messo"),
        ..B
    },
    Irr {
        inf: "leggere",
        fr: "lire",
        participio: Some("letto"),
        ..B
    },
    Irr {
        inf: "scrivere",
        fr: "écrire",
        participio: Some("scritto"),
        ..B
    },
    Irr {
        inf: "chiudere",
        fr: "fermer",
        participio: Some("chiuso"),
        ..B
    },
    Irr {
        inf: "rispondere",
        fr: "répondre",
        participio: Some("risposto"),
        ..B
    },
    Irr {
        inf: "perdere",
        fr: "perdre",
        participio: Some("perso"),
        ..B
    },
    Irr {
        inf: "correre",
        fr: "courir",
        participio: Some("corso"),
        ..B
    },
    Irr {
        inf: "decidere",
        fr: "décider",
        participio: Some("deciso"),
        ..B
    },
    Irr {
        inf: "chiedere",
        fr: "demander",
        participio: Some("chiesto"),
        ..B
    },
    Irr {
        inf: "rompere",
        fr: "casser",
        participio: Some("rotto"),
        ..B
    },
    Irr {
        inf: "vincere",
        fr: "gagner",
        participio: Some("vinto"),
        ..B
    },
    Irr {
        inf: "spendere",
        fr: "dépenser",
        participio: Some("speso"),
        ..B
    },
    Irr {
        inf: "nascere",
        fr: "naître",
        participio: Some("nato"),
        essere: true,
        ..B
    },
    Irr {
        inf: "scendere",
        fr: "descendre",
        participio: Some("sceso"),
        essere: true,
        ..B
    },
    Irr {
        inf: "aprire",
        fr: "ouvrir",
        participio: Some("aperto"),
        ..B
    },
    Irr {
        inf: "offrire",
        fr: "offrir",
        participio: Some("offerto"),
        ..B
    },
    Irr {
        inf: "soffrire",
        fr: "souffrir",
        participio: Some("sofferto"),
        ..B
    },
    Irr {
        inf: "scoprire",
        fr: "découvrir",
        participio: Some("scoperto"),
        ..B
    },
];

/// Réguliers courants : (infinitif, traduction, essere ?).
const REGOLARI: &[(&str, &str, bool)] = &[
    ("parlare", "parler", false),
    ("mangiare", "manger", false),
    ("cercare", "chercher", false),
    ("pagare", "payer", false),
    ("giocare", "jouer", false),
    ("studiare", "étudier", false),
    ("lavorare", "travailler", false),
    ("abitare", "habiter", false),
    ("amare", "aimer", false),
    ("comprare", "acheter", false),
    ("guardare", "regarder", false),
    ("ascoltare", "écouter", false),
    ("cominciare", "commencer", false),
    ("chiamare", "appeler", false),
    ("aspettare", "attendre", false),
    ("cantare", "chanter", false),
    ("ballare", "danser", false),
    ("viaggiare", "voyager", false),
    ("insegnare", "enseigner", false),
    ("imparare", "apprendre", false),
    ("pensare", "penser", false),
    ("trovare", "trouver", false),
    ("usare", "utiliser", false),
    ("lasciare", "laisser", false),
    ("arrivare", "arriver", true),
    ("tornare", "revenir, rentrer", true),
    ("entrare", "entrer", true),
    ("restare", "rester", true),
    ("diventare", "devenir", true),
    ("credere", "croire", false),
    ("vendere", "vendre", false),
    ("ricevere", "recevoir", false),
    ("ripetere", "répéter", false),
    ("conoscere", "connaître", false),
    ("temere", "craindre", false),
    ("dormire", "dormir", false),
    ("partire", "partir", true),
    ("sentire", "entendre, sentir", false),
    ("seguire", "suivre", false),
    ("servire", "servir", false),
    ("vestire", "habiller", false),
    ("capire", "comprendre", false),
    ("finire", "finir", false),
    ("preferire", "préférer", false),
    ("pulire", "nettoyer", false),
    ("spedire", "envoyer (par la poste)", false),
    ("costruire", "construire", false),
    ("sparire", "disparaître", true),
    ("tradurre", "traduire", false),
    ("produrre", "produire", false),
];

/// Verbes en -ire SANS -isc-.
const IRE_SANS_ISC: &[&str] = &[
    "dormire",
    "partire",
    "sentire",
    "aprire",
    "offrire",
    "seguire",
    "servire",
    "soffrire",
    "vestire",
    "coprire",
    "scoprire",
    "fuggire",
    "bollire",
    "morire",
    "venire",
    "uscire",
    "divertire",
    "consentire",
    "avvertire",
];

const T_PRES: [[&str; 6]; 3] = [
    ["o", "i", "a", "iamo", "ate", "ano"],
    ["o", "i", "e", "iamo", "ete", "ono"],
    ["o", "i", "e", "iamo", "ite", "ono"],
];
const T_ISC: [&str; 6] = ["isco", "isci", "isce", "iamo", "ite", "iscono"];
const T_IMPERF: [[&str; 6]; 3] = [
    ["avo", "avi", "ava", "avamo", "avate", "avano"],
    ["evo", "evi", "eva", "evamo", "evate", "evano"],
    ["ivo", "ivi", "iva", "ivamo", "ivate", "ivano"],
];
const T_FUT: [&str; 6] = ["ò", "ai", "à", "emo", "ete", "anno"];

fn k(c: Classe) -> usize {
    match c {
        Classe::Are => 0,
        Classe::Ere => 1,
        Classe::Ire => 2,
    }
}

/// Radical et classe ; « tradurre » → (« traduc », Ere).
fn decouper(inf: &str) -> Option<(String, Classe)> {
    if let Some(r) = inf.strip_suffix("urre") {
        return Some((format!("{r}uc"), Classe::Ere));
    }
    if let Some(r) = inf.strip_suffix("are") {
        Some((r.into(), Classe::Are))
    } else if let Some(r) = inf.strip_suffix("ere") {
        Some((r.into(), Classe::Ere))
    } else {
        inf.strip_suffix("ire").map(|r| (r.into(), Classe::Ire))
    }
}

/// Radical + terminaison : cerchi, studi, mangiamo.
fn unir(raiz: &str, c: Classe, ter: &str) -> String {
    if c == Classe::Are && ter.starts_with(['i', 'e']) && raiz.ends_with(['c', 'g']) {
        return format!("{raiz}h{ter}");
    }
    if raiz.ends_with('i') && ter.starts_with('i') {
        return format!("{raiz}{}", &ter[1..]);
    }
    format!("{raiz}{ter}")
}

/// Radical du futur régulier : parler-, cercher-, manger-, finir-, tradurr-.
fn radical_futur(inf: &str, raiz: &str, c: Classe) -> String {
    if inf.ends_with("urre") {
        return inf[..inf.len() - 1].to_string();
    }
    match c {
        Classe::Are => {
            let r = if raiz.ends_with("ci") || raiz.ends_with("gi") {
                raiz[..raiz.len() - 1].to_string()
            } else if raiz.ends_with(['c', 'g']) {
                format!("{raiz}h")
            } else {
                raiz.to_string()
            };
            format!("{r}er")
        }
        Classe::Ere => format!("{raiz}er"),
        Classe::Ire => format!("{raiz}ir"),
    }
}

pub(super) fn conjuguer(entree: &str) -> Option<Conjugaison> {
    if !entree.chars().all(|c| c.is_alphabetic()) {
        return None;
    }
    // Verbe pronominal : alzarsi → alzare.
    let (inf, riflessivo) = match entree.strip_suffix("rsi") {
        Some(r) if entree.len() > 5 => {
            if r.ends_with('u') {
                (format!("{r}rre"), true) // tradursi → tradurre
            } else {
                (format!("{r}re"), true)
            }
        }
        _ => (entree.to_string(), false),
    };
    let inf = inf.as_str();
    let (raiz, classe) = decouper(inf)?;
    let mut notes = Vec::new();

    let irr = IRR.iter().find(|e| e.inf == inf);
    let reg = REGOLARI.iter().find(|r| r.0 == inf);
    let e = irr.unwrap_or(&B);
    let isc = classe == Classe::Ire && !IRE_SANS_ISC.contains(&inf);
    if irr.is_none() && reg.is_none() {
        notes.push(NOTE_REGULIER.to_string());
        if classe == Classe::Ire {
            notes.push("La plupart des verbes en -ire prennent -isc- (capisco), mais pas tous (dormo, parto) : à vérifier.".into());
        }
        if classe == Classe::Ere {
            notes.push("Beaucoup de verbes en -ere ont un participe irrégulier (preso, messo) : à vérifier.".into());
        }
    }

    let pres: [String; 6] = e.presente.map(six).unwrap_or_else(|| {
        std::array::from_fn(|i| {
            let ter = if isc { T_ISC[i] } else { T_PRES[k(classe)][i] };
            unir(&raiz, classe, ter)
        })
    });
    let imperf: [String; 6] = e
        .imperfetto
        .map(six)
        .unwrap_or_else(|| std::array::from_fn(|i| format!("{raiz}{}", T_IMPERF[k(classe)][i])));
    let rad_fut = e
        .futuro
        .map(String::from)
        .unwrap_or_else(|| radical_futur(inf, &raiz, classe));
    let fut: [String; 6] = std::array::from_fn(|i| format!("{rad_fut}{}", T_FUT[i]));
    let part = e.participio.map(String::from).unwrap_or_else(|| {
        if inf.ends_with("urre") {
            format!("{}otto", &inf[..inf.len() - 4])
        } else {
            match classe {
                Classe::Are => format!("{raiz}ato"),
                // -cere / -scere : conoscere → conosciuto, crescere → cresciuto.
                Classe::Ere if raiz.ends_with('c') => format!("{raiz}iuto"),
                Classe::Ere => format!("{raiz}uto"),
                Classe::Ire => format!("{raiz}ito"),
            }
        }
    });
    let essere = riflessivo || e.essere || reg.is_some_and(|r| r.2);

    let pass: Vec<String> = (0..6)
        .map(|i| {
            if essere {
                let b = part.strip_suffix('o').unwrap_or(&part);
                let accord = if i < 3 {
                    format!("{b}o/a")
                } else {
                    format!("{b}i/e")
                };
                format!("{} {accord}", ESSERE[i])
            } else {
                format!("{} {part}", AVERE[i])
            }
        })
        .collect();

    let pro = |i: usize, f: &str| {
        if riflessivo {
            format!("{} {f}", REFLEXIFS[i])
        } else {
            f.to_string()
        }
    };
    let tps = |nom: &str, t: &[String]| Temps::depuis(nom, &PRONOMS, (0..6).map(|i| pro(i, &t[i])));

    let irregulier = e.presente.is_some() || e.imperfetto.is_some() || e.futuro.is_some();
    let groupe = if irregulier {
        "verbe irrégulier".to_string()
    } else if inf.ends_with("urre") {
        "verbe en -urre (radical en -uc-)".to_string()
    } else if isc {
        "verbe en -ire avec -isc-".to_string()
    } else {
        let t = match classe {
            Classe::Are => "-are",
            Classe::Ere => "-ere",
            Classe::Ire => "-ire",
        };
        format!("verbe régulier en {t}")
    };
    if e.participio.is_some() && !irregulier {
        notes.push(format!("Participe passé irrégulier : {part}."));
    }
    if classe == Classe::Are && raiz.ends_with(['c', 'g']) {
        notes.push(
            "-care / -gare : h devant i et e pour garder le son dur (cerchi, pagherò).".into(),
        );
    }
    if classe == Classe::Are && (raiz.ends_with("ci") || raiz.ends_with("gi")) {
        notes.push("-ciare / -giare : le i tombe devant i et e (mangi, mangerò).".into());
    }
    notes.push(if essere {
        "Passato prossimo avec essere : le participe s'accorde avec le sujet (andato/a, andati/e)."
            .to_string()
    } else {
        "Passato prossimo avec avere.".to_string()
    });
    if matches!(inf, "potere" | "volere" | "dovere") {
        notes.push("Devant un verbe qui se conjugue avec essere, on peut employer essere (sono dovuto partire).".into());
    }
    let infinitif = if riflessivo {
        entree.to_string()
    } else {
        inf.to_string()
    };
    let traduction = irr.map(|i| i.fr).or(reg.map(|r| r.1));
    Some(Conjugaison {
        infinitif,
        langue: Langue::Italien,
        groupe,
        traduction_fr: traduction.map(String::from),
        temps: vec![
            tps("Presente", &pres),
            tps("Passato prossimo", &pass),
            tps("Imperfetto", &imperf),
            tps("Futuro semplice", &fut),
        ],
        notes,
    })
}

#[cfg(test)]
pub(super) fn tous() -> Vec<String> {
    IRR.iter()
        .map(|e| e.inf)
        .chain(REGOLARI.iter().map(|e| e.0))
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{conjuguer, Langue, NOTE_REGULIER};

    fn f(v: &str, t: &str, p: &str) -> String {
        conjuguer(Langue::Italien, v)
            .unwrap_or_else(|| panic!("{v} inconnu"))
            .forme(t, p)
            .unwrap_or_else(|| panic!("{v} {t} {p}"))
            .to_string()
    }

    fn tout(v: &str, t: &str) -> Vec<String> {
        conjuguer(Langue::Italien, v)
            .unwrap()
            .temps(t)
            .unwrap()
            .formes
            .iter()
            .map(|x| x.1.clone())
            .collect()
    }

    #[test]
    fn reguliers() {
        assert_eq!(
            tout("parlare", "Presente"),
            ["parlo", "parli", "parla", "parliamo", "parlate", "parlano"]
        );
        assert_eq!(
            tout("credere", "Presente"),
            ["credo", "credi", "crede", "crediamo", "credete", "credono"]
        );
        assert_eq!(
            tout("dormire", "Presente"),
            ["dormo", "dormi", "dorme", "dormiamo", "dormite", "dormono"]
        );
        assert_eq!(
            tout("finire", "Presente"),
            [
                "finisco",
                "finisci",
                "finisce",
                "finiamo",
                "finite",
                "finiscono"
            ]
        );
        assert_eq!(f("capire", "Presente", "io"), "capisco");
        assert_eq!(
            tout("parlare", "Imperfetto"),
            [
                "parlavo",
                "parlavi",
                "parlava",
                "parlavamo",
                "parlavate",
                "parlavano"
            ]
        );
        assert_eq!(
            tout("parlare", "Futuro"),
            [
                "parlerò",
                "parlerai",
                "parlerà",
                "parleremo",
                "parlerete",
                "parleranno"
            ]
        );
        assert_eq!(f("finire", "Futuro", "noi"), "finiremo");
        assert_eq!(f("parlare", "Passato prossimo", "io"), "ho parlato");
        assert_eq!(f("credere", "Passato prossimo", "lui"), "ha creduto");
        assert_eq!(f("conoscere", "Passato prossimo", "io"), "ho conosciuto");
        assert_eq!(f("conoscere", "Presente", "tu"), "conosci");
        assert_eq!(f("finire", "Passato prossimo", "loro"), "hanno finito");
        assert_eq!(f("arrivare", "Passato prossimo", "noi"), "siamo arrivati/e");
    }

    #[test]
    fn orthographe() {
        assert_eq!(
            tout("cercare", "Presente"),
            [
                "cerco",
                "cerchi",
                "cerca",
                "cerchiamo",
                "cercate",
                "cercano"
            ]
        );
        assert_eq!(f("cercare", "Futuro", "io"), "cercherò");
        assert_eq!(f("pagare", "Futuro", "tu"), "pagherai");
        assert_eq!(f("mangiare", "Presente", "tu"), "mangi");
        assert_eq!(f("mangiare", "Presente", "noi"), "mangiamo");
        assert_eq!(f("mangiare", "Futuro", "io"), "mangerò");
        assert_eq!(f("cominciare", "Futuro", "io"), "comincerò");
        assert_eq!(f("studiare", "Presente", "tu"), "studi");
        assert_eq!(f("studiare", "Futuro", "io"), "studierò");
        assert_eq!(f("giocare", "Presente", "tu"), "giochi");
    }

    #[test]
    fn irreguliers() {
        assert_eq!(f("andare", "Passato prossimo", "io"), "sono andato/a");
        assert_eq!(f("andare", "Presente", "io"), "vado");
        assert_eq!(f("andare", "Futuro", "io"), "andrò");
        assert_eq!(f("essere", "Presente", "lui"), "è");
        assert_eq!(f("essere", "Imperfetto", "noi"), "eravamo");
        assert_eq!(f("essere", "Futuro", "io"), "sarò");
        assert_eq!(f("essere", "Passato prossimo", "io"), "sono stato/a");
        assert_eq!(f("avere", "Presente", "loro"), "hanno");
        assert_eq!(f("avere", "Passato prossimo", "io"), "ho avuto");
        assert_eq!(f("avere", "Imperfetto", "io"), "avevo");
        assert_eq!(f("fare", "Presente", "noi"), "facciamo");
        assert_eq!(f("fare", "Imperfetto", "io"), "facevo");
        assert_eq!(f("fare", "Passato prossimo", "io"), "ho fatto");
        assert_eq!(f("venire", "Passato prossimo", "loro"), "sono venuti/e");
        assert_eq!(f("venire", "Futuro", "io"), "verrò");
        assert_eq!(f("dire", "Presente", "voi"), "dite");
        assert_eq!(f("dire", "Passato prossimo", "io"), "ho detto");
        assert_eq!(f("dire", "Futuro", "io"), "dirò");
        assert_eq!(f("potere", "Presente", "lui"), "può");
        assert_eq!(f("volere", "Presente", "io"), "voglio");
        assert_eq!(f("dovere", "Presente", "noi"), "dobbiamo");
        assert_eq!(f("stare", "Futuro", "io"), "starò");
        assert_eq!(f("stare", "Imperfetto", "io"), "stavo");
        assert_eq!(f("dare", "Presente", "lui"), "dà");
        assert_eq!(f("sapere", "Presente", "io"), "so");
        assert_eq!(f("sapere", "Futuro", "io"), "saprò");
        assert_eq!(f("uscire", "Presente", "io"), "esco");
        assert_eq!(f("uscire", "Presente", "noi"), "usciamo");
        assert_eq!(f("uscire", "Passato prossimo", "lei"), "è uscito/a");
        assert_eq!(f("prendere", "Passato prossimo", "io"), "ho preso");
        assert_eq!(f("vedere", "Futuro", "io"), "vedrò");
        assert_eq!(f("tradurre", "Presente", "io"), "traduco");
        assert_eq!(f("tradurre", "Futuro", "io"), "tradurrò");
        assert_eq!(f("tradurre", "Passato prossimo", "io"), "ho tradotto");
    }

    #[test]
    fn pronominaux_et_inconnus() {
        assert_eq!(f("alzarsi", "Presente", "io"), "mi alzo");
        assert_eq!(f("alzarsi", "Passato prossimo", "io"), "mi sono alzato/a");
        assert_eq!(f("chiamarsi", "Presente", "lui"), "si chiama");
        let c = conjuguer(Langue::Italien, "Saltare").unwrap();
        assert!(c.notes.iter().any(|n| n == NOTE_REGULIER));
        assert_eq!(c.forme("Presente", "io"), Some("salto"));
        assert!(conjuguer(Langue::Italien, "porre").is_none());
    }
}
