//! Allemand : Präsens, Präteritum, Perfekt, Plusquamperfekt, Futur I
//! (+ Konjunktiv II pour sein, haben, werden et les modaux).
//!
//! - verbes faibles par règles (insertion du -e- : du arbeitest, er öffnet ;
//!   -eln / -ern : ich sammle ; -ieren sans ge-) ;
//! - verbes forts et mixtes en table (changement de voyelle au présent,
//!   Präteritum, Partizip II, auxiliaire) ;
//! - particules séparables (ich stehe auf, aufgestanden) et préfixes
//!   inséparables (verstanden, besucht), y compris combinés (vorbereitet).

use super::{six, Conjugaison, Langue, Temps, NOTE_REGULIER};

const PRONOMS: [&str; 6] = ["ich", "du", "er / sie / es", "wir", "ihr", "sie / Sie"];
const SEIN: [&str; 6] = ["bin", "bist", "ist", "sind", "seid", "sind"];
const HABEN: [&str; 6] = ["habe", "hast", "hat", "haben", "habt", "haben"];
const WAR: [&str; 6] = ["war", "warst", "war", "waren", "wart", "waren"];
const HATTE: [&str; 6] = ["hatte", "hattest", "hatte", "hatten", "hattet", "hatten"];
const WERDEN: [&str; 6] = ["werde", "wirst", "wird", "werden", "werdet", "werden"];

/// Verbes forts et mixtes : (infinitif, du, er (vides si réguliers), Präteritum
/// (1re pers.), Partizip II, auxiliaire sein ?, traduction).
const FORTS: &[(&str, &str, &str, &str, &str, bool, &str)] = &[
    (
        "backen",
        "bäckst",
        "bäckt",
        "backte",
        "gebacken",
        false,
        "faire cuire (au four)",
    ),
    (
        "befehlen",
        "befiehlst",
        "befiehlt",
        "befahl",
        "befohlen",
        false,
        "ordonner",
    ),
    ("beginnen", "", "", "begann", "begonnen", false, "commencer"),
    ("beißen", "", "", "biss", "gebissen", false, "mordre"),
    (
        "bieten",
        "",
        "",
        "bot",
        "geboten",
        false,
        "offrir, proposer",
    ),
    (
        "binden",
        "",
        "",
        "band",
        "gebunden",
        false,
        "lier, attacher",
    ),
    ("bitten", "", "", "bat", "gebeten", false, "demander, prier"),
    ("bleiben", "", "", "blieb", "geblieben", true, "rester"),
    (
        "braten",
        "brätst",
        "brät",
        "briet",
        "gebraten",
        false,
        "rôtir, faire griller",
    ),
    (
        "brechen",
        "brichst",
        "bricht",
        "brach",
        "gebrochen",
        false,
        "casser, rompre",
    ),
    ("brennen", "", "", "brannte", "gebrannt", false, "brûler"),
    ("bringen", "", "", "brachte", "gebracht", false, "apporter"),
    ("denken", "", "", "dachte", "gedacht", false, "penser"),
    (
        "empfehlen",
        "empfiehlst",
        "empfiehlt",
        "empfahl",
        "empfohlen",
        false,
        "recommander",
    ),
    ("essen", "isst", "isst", "aß", "gegessen", false, "manger"),
    (
        "fahren",
        "fährst",
        "fährt",
        "fuhr",
        "gefahren",
        true,
        "aller (en véhicule), conduire",
    ),
    (
        "fallen", "fällst", "fällt", "fiel", "gefallen", true, "tomber",
    ),
    (
        "fangen", "fängst", "fängt", "fing", "gefangen", false, "attraper",
    ),
    ("finden", "", "", "fand", "gefunden", false, "trouver"),
    (
        "fliegen",
        "",
        "",
        "flog",
        "geflogen",
        true,
        "voler (en avion)",
    ),
    ("fliehen", "", "", "floh", "geflohen", true, "fuir"),
    ("fließen", "", "", "floss", "geflossen", true, "couler"),
    (
        "fressen",
        "frisst",
        "frisst",
        "fraß",
        "gefressen",
        false,
        "manger (animaux)",
    ),
    (
        "frieren",
        "",
        "",
        "fror",
        "gefroren",
        false,
        "avoir froid, geler",
    ),
    ("geben", "gibst", "gibt", "gab", "gegeben", false, "donner"),
    ("gehen", "", "", "ging", "gegangen", true, "aller (à pied)"),
    (
        "gelingen",
        "",
        "",
        "gelang",
        "gelungen",
        true,
        "réussir (es gelingt mir)",
    ),
    (
        "gelten",
        "giltst",
        "gilt",
        "galt",
        "gegolten",
        false,
        "valoir, être valable",
    ),
    (
        "genießen",
        "",
        "",
        "genoss",
        "genossen",
        false,
        "savourer, profiter de",
    ),
    (
        "geschehen",
        "geschiehst",
        "geschieht",
        "geschah",
        "geschehen",
        true,
        "arriver, se produire",
    ),
    ("gewinnen", "", "", "gewann", "gewonnen", false, "gagner"),
    (
        "gießen",
        "",
        "",
        "goss",
        "gegossen",
        false,
        "verser, arroser",
    ),
    (
        "gleichen",
        "",
        "",
        "glich",
        "geglichen",
        false,
        "ressembler",
    ),
    (
        "graben", "gräbst", "gräbt", "grub", "gegraben", false, "creuser",
    ),
    ("greifen", "", "", "griff", "gegriffen", false, "saisir"),
    (
        "halten",
        "hältst",
        "hält",
        "hielt",
        "gehalten",
        false,
        "tenir, (s')arrêter",
    ),
    (
        "hängen",
        "",
        "",
        "hing",
        "gehangen",
        false,
        "être accroché, pendre",
    ),
    ("heben", "", "", "hob", "gehoben", false, "soulever"),
    ("heißen", "", "", "hieß", "geheißen", false, "s'appeler"),
    (
        "helfen", "hilfst", "hilft", "half", "geholfen", false, "aider",
    ),
    ("kennen", "", "", "kannte", "gekannt", false, "connaître"),
    (
        "klingen",
        "",
        "",
        "klang",
        "geklungen",
        false,
        "sonner, résonner",
    ),
    ("kommen", "", "", "kam", "gekommen", true, "venir"),
    ("laden", "lädst", "lädt", "lud", "geladen", false, "charger"),
    (
        "lassen",
        "lässt",
        "lässt",
        "ließ",
        "gelassen",
        false,
        "laisser, faire faire",
    ),
    (
        "laufen",
        "läufst",
        "läuft",
        "lief",
        "gelaufen",
        true,
        "courir, marcher",
    ),
    ("leiden", "", "", "litt", "gelitten", false, "souffrir"),
    ("leihen", "", "", "lieh", "geliehen", false, "prêter"),
    ("lesen", "liest", "liest", "las", "gelesen", false, "lire"),
    (
        "liegen",
        "",
        "",
        "lag",
        "gelegen",
        false,
        "être couché, se trouver",
    ),
    ("lügen", "", "", "log", "gelogen", false, "mentir"),
    (
        "messen", "misst", "misst", "maß", "gemessen", false, "mesurer",
    ),
    (
        "nehmen", "nimmst", "nimmt", "nahm", "genommen", false, "prendre",
    ),
    ("nennen", "", "", "nannte", "genannt", false, "nommer"),
    ("pfeifen", "", "", "pfiff", "gepfiffen", false, "siffler"),
    (
        "raten",
        "rätst",
        "rät",
        "riet",
        "geraten",
        false,
        "deviner, conseiller",
    ),
    (
        "reißen",
        "",
        "",
        "riss",
        "gerissen",
        false,
        "déchirer, arracher",
    ),
    (
        "reiten",
        "",
        "",
        "ritt",
        "geritten",
        true,
        "monter à cheval",
    ),
    ("rennen", "", "", "rannte", "gerannt", true, "courir"),
    (
        "riechen",
        "",
        "",
        "roch",
        "gerochen",
        false,
        "sentir (une odeur)",
    ),
    ("rufen", "", "", "rief", "gerufen", false, "appeler, crier"),
    ("scheiden", "", "", "schied", "geschieden", false, "séparer"),
    (
        "scheinen",
        "",
        "",
        "schien",
        "geschienen",
        false,
        "briller, sembler",
    ),
    ("schieben", "", "", "schob", "geschoben", false, "pousser"),
    ("schießen", "", "", "schoss", "geschossen", false, "tirer"),
    (
        "schlafen",
        "schläfst",
        "schläft",
        "schlief",
        "geschlafen",
        false,
        "dormir",
    ),
    (
        "schlagen",
        "schlägst",
        "schlägt",
        "schlug",
        "geschlagen",
        false,
        "frapper, battre",
    ),
    (
        "schließen",
        "",
        "",
        "schloss",
        "geschlossen",
        false,
        "fermer",
    ),
    (
        "schneiden",
        "",
        "",
        "schnitt",
        "geschnitten",
        false,
        "couper",
    ),
    (
        "schreiben",
        "",
        "",
        "schrieb",
        "geschrieben",
        false,
        "écrire",
    ),
    ("schreien", "", "", "schrie", "geschrien", false, "crier"),
    (
        "schweigen",
        "",
        "",
        "schwieg",
        "geschwiegen",
        false,
        "se taire",
    ),
    ("schwimmen", "", "", "schwamm", "geschwommen", true, "nager"),
    ("sehen", "siehst", "sieht", "sah", "gesehen", false, "voir"),
    ("singen", "", "", "sang", "gesungen", false, "chanter"),
    (
        "sinken",
        "",
        "",
        "sank",
        "gesunken",
        true,
        "couler, baisser",
    ),
    ("sitzen", "", "", "saß", "gesessen", false, "être assis"),
    (
        "sprechen",
        "sprichst",
        "spricht",
        "sprach",
        "gesprochen",
        false,
        "parler",
    ),
    ("springen", "", "", "sprang", "gesprungen", true, "sauter"),
    ("stehen", "", "", "stand", "gestanden", false, "être debout"),
    (
        "stehlen",
        "stiehlst",
        "stiehlt",
        "stahl",
        "gestohlen",
        false,
        "voler, dérober",
    ),
    ("steigen", "", "", "stieg", "gestiegen", true, "monter"),
    (
        "sterben",
        "stirbst",
        "stirbt",
        "starb",
        "gestorben",
        true,
        "mourir",
    ),
    ("stinken", "", "", "stank", "gestunken", false, "puer"),
    (
        "stoßen",
        "stößt",
        "stößt",
        "stieß",
        "gestoßen",
        false,
        "pousser, heurter",
    ),
    (
        "streiten",
        "",
        "",
        "stritt",
        "gestritten",
        false,
        "se disputer",
    ),
    (
        "tragen", "trägst", "trägt", "trug", "getragen", false, "porter",
    ),
    (
        "treffen",
        "triffst",
        "trifft",
        "traf",
        "getroffen",
        false,
        "rencontrer",
    ),
    (
        "treiben",
        "",
        "",
        "trieb",
        "getrieben",
        false,
        "pousser ; pratiquer (Sport treiben)",
    ),
    ("trinken", "", "", "trank", "getrunken", false, "boire"),
    ("tun", "", "", "tat", "getan", false, "faire"),
    (
        "vergessen",
        "vergisst",
        "vergisst",
        "vergaß",
        "vergessen",
        false,
        "oublier",
    ),
    ("verlieren", "", "", "verlor", "verloren", false, "perdre"),
    (
        "verschwinden",
        "",
        "",
        "verschwand",
        "verschwunden",
        true,
        "disparaître",
    ),
    (
        "verzeihen",
        "",
        "",
        "verzieh",
        "verziehen",
        false,
        "pardonner",
    ),
    (
        "wachsen",
        "wächst",
        "wächst",
        "wuchs",
        "gewachsen",
        true,
        "grandir, pousser",
    ),
    (
        "waschen",
        "wäschst",
        "wäscht",
        "wusch",
        "gewaschen",
        false,
        "laver",
    ),
    (
        "weisen",
        "",
        "",
        "wies",
        "gewiesen",
        false,
        "indiquer, montrer",
    ),
    (
        "werben",
        "wirbst",
        "wirbt",
        "warb",
        "geworben",
        false,
        "faire de la publicité",
    ),
    (
        "werfen",
        "wirfst",
        "wirft",
        "warf",
        "geworfen",
        false,
        "lancer, jeter",
    ),
    ("wiegen", "", "", "wog", "gewogen", false, "peser"),
    ("wissen", "", "", "wusste", "gewusst", false, "savoir"),
    ("ziehen", "", "", "zog", "gezogen", false, "tirer"),
    (
        "zwingen",
        "",
        "",
        "zwang",
        "gezwungen",
        false,
        "forcer, obliger",
    ),
];

/// Présents entièrement irréguliers.
const PRESENTS_IRR: &[(&str, [&str; 6])] = &[
    ("tun", ["tue", "tust", "tut", "tun", "tut", "tun"]),
    (
        "wissen",
        ["weiß", "weißt", "weiß", "wissen", "wisst", "wissen"],
    ),
];

/// Verbes de modalité : (infinitif, présent, Präteritum, Partizip II, Konjunktiv II, traduction).
const MODAUX: &[(&str, [&str; 6], &str, &str, &str, &str)] = &[
    (
        "dürfen",
        ["darf", "darfst", "darf", "dürfen", "dürft", "dürfen"],
        "durfte",
        "gedurft",
        "dürfte",
        "avoir le droit de",
    ),
    (
        "können",
        ["kann", "kannst", "kann", "können", "könnt", "können"],
        "konnte",
        "gekonnt",
        "könnte",
        "pouvoir, savoir faire",
    ),
    (
        "mögen",
        ["mag", "magst", "mag", "mögen", "mögt", "mögen"],
        "mochte",
        "gemocht",
        "möchte",
        "aimer (bien)",
    ),
    (
        "müssen",
        ["muss", "musst", "muss", "müssen", "müsst", "müssen"],
        "musste",
        "gemusst",
        "müsste",
        "devoir (nécessité)",
    ),
    (
        "sollen",
        ["soll", "sollst", "soll", "sollen", "sollt", "sollen"],
        "sollte",
        "gesollt",
        "sollte",
        "devoir (consigne, conseil)",
    ),
    (
        "wollen",
        ["will", "willst", "will", "wollen", "wollt", "wollen"],
        "wollte",
        "gewollt",
        "wollte",
        "vouloir",
    ),
];

/// Verbes faibles courants : (infinitif, traduction).
const FAIBLES: &[(&str, &str)] = &[
    ("machen", "faire"),
    ("spielen", "jouer"),
    ("lernen", "apprendre"),
    ("kaufen", "acheter"),
    ("wohnen", "habiter"),
    ("arbeiten", "travailler"),
    ("sagen", "dire"),
    ("fragen", "demander"),
    ("hören", "entendre"),
    ("kochen", "cuisiner"),
    ("lachen", "rire"),
    ("leben", "vivre"),
    ("lieben", "aimer"),
    ("brauchen", "avoir besoin de"),
    ("suchen", "chercher"),
    ("zeigen", "montrer"),
    ("warten", "attendre"),
    ("antworten", "répondre"),
    ("öffnen", "ouvrir"),
    ("regnen", "pleuvoir"),
    ("tanzen", "danser"),
    ("reisen", "voyager"),
    ("studieren", "faire des études"),
    ("telefonieren", "téléphoner"),
    ("glauben", "croire"),
    ("holen", "aller chercher"),
    ("legen", "poser (à plat)"),
    ("stellen", "poser (debout)"),
    ("setzen", "poser, asseoir"),
    ("putzen", "nettoyer"),
    ("wandern", "faire de la randonnée"),
    ("sammeln", "collectionner"),
    ("lächeln", "sourire"),
    ("ändern", "changer, modifier"),
    ("feiern", "fêter"),
    ("klettern", "grimper"),
    ("zeichnen", "dessiner"),
    ("rechnen", "calculer"),
    ("atmen", "respirer"),
    ("schicken", "envoyer"),
    ("hoffen", "espérer"),
    ("danken", "remercier"),
    ("folgen", "suivre"),
    ("passieren", "se passer, arriver"),
    ("fehlen", "manquer"),
    ("kosten", "coûter"),
    ("malen", "peindre"),
    ("träumen", "rêver"),
    ("üben", "s'exercer"),
    ("weinen", "pleurer"),
    ("wünschen", "souhaiter"),
    ("zählen", "compter"),
    ("zahlen", "payer"),
    ("landen", "atterrir"),
    ("baden", "se baigner"),
    ("bereiten", "préparer"),
];

/// Verbes faibles conjugués avec sein.
const FAIBLES_SEIN: &[&str] = &[
    "reisen",
    "wandern",
    "landen",
    "passieren",
    "folgen",
    "klettern",
    "joggen",
    "begegnen",
    "verreisen",
    "explodieren",
    "stolpern",
    "rasen",
    "eilen",
    "spazieren",
    "verunglücken",
];

/// Traductions des verbes composés courants.
const COMPOSES_FR: &[(&str, &str)] = &[
    ("aufstehen", "se lever"),
    ("anfangen", "commencer"),
    ("ankommen", "arriver"),
    ("anrufen", "téléphoner"),
    ("einkaufen", "faire les courses"),
    ("aufräumen", "ranger"),
    ("fernsehen", "regarder la télévision"),
    ("mitkommen", "venir avec"),
    ("einladen", "inviter"),
    ("aussteigen", "descendre (d'un véhicule)"),
    ("einsteigen", "monter (dans un véhicule)"),
    ("umsteigen", "changer (de train, de bus)"),
    ("aufhören", "arrêter"),
    ("zuhören", "écouter"),
    ("abholen", "aller chercher"),
    ("vorstellen", "présenter"),
    ("stattfinden", "avoir lieu"),
    ("teilnehmen", "participer"),
    ("zurückkommen", "revenir"),
    ("einschlafen", "s'endormir"),
    ("aufwachen", "se réveiller"),
    ("aussehen", "avoir l'air"),
    ("anziehen", "mettre (un vêtement), habiller"),
    ("ausgehen", "sortir"),
    ("vorbereiten", "préparer"),
    ("mitnehmen", "emporter"),
    ("beibringen", "apprendre (à quelqu'un)"),
    ("nachdenken", "réfléchir"),
    ("aufmachen", "ouvrir"),
    ("zumachen", "fermer"),
    ("ausmachen", "éteindre"),
    ("anmachen", "allumer"),
    ("umziehen", "déménager"),
    ("kennenlernen", "faire la connaissance de"),
    ("verstehen", "comprendre"),
    ("bekommen", "recevoir"),
    ("besuchen", "rendre visite à"),
    ("bezahlen", "payer"),
    ("erklären", "expliquer"),
    ("erzählen", "raconter"),
    ("verkaufen", "vendre"),
    ("gehören", "appartenir"),
    ("gefallen", "plaire"),
    ("entdecken", "découvrir"),
    ("übersetzen", "traduire"),
    ("wiederholen", "répéter, réviser"),
    ("unterrichten", "enseigner"),
    ("verbieten", "interdire"),
    ("erhalten", "recevoir"),
    ("enthalten", "contenir"),
    ("verbringen", "passer (du temps)"),
    ("versprechen", "promettre"),
    ("erfinden", "inventer"),
    ("beschreiben", "décrire"),
    ("unterschreiben", "signer"),
    ("bestehen", "réussir (un examen) ; consister"),
    ("entscheiden", "décider"),
    ("vergleichen", "comparer"),
    ("beweisen", "prouver"),
    ("erinnern", "rappeler"),
    ("beantworten", "répondre à"),
    ("verlassen", "quitter"),
    ("verbinden", "relier"),
    ("empfangen", "recevoir, accueillir"),
];

/// Particules séparables, les plus longues d'abord.
const SEPARABLES: &[&str] = &[
    "zusammen", "herunter", "zurück", "heraus", "herein", "hinaus", "hinein", "hinauf", "kennen",
    "vorbei", "weiter", "dabei", "statt", "fern", "fest", "heim", "teil", "nach", "auf", "aus",
    "bei", "ein", "her", "hin", "los", "mit", "vor", "weg", "an", "ab", "um", "zu",
];
/// Préfixes inséparables.
const INSEPARABLES: &[&str] = &[
    "hinter", "unter", "wider", "miss", "über", "emp", "ent", "ver", "zer", "be", "er", "ge",
];
/// Cas particuliers : (verbe, préfixe inséparable, radical forcé faible ?).
const INSEP_SPECIAUX: &[(&str, &str, bool)] = &[
    ("wiederholen", "wieder", false),
    ("umarmen", "um", false),
    ("umgeben", "um", false),
    ("bereiten", "be", true),
];
/// Cas particuliers séparables avec un préfixe d'ordinaire inséparable.
const SEP_SPECIAUX: &[(&str, &str)] = &[("untergehen", "unter"), ("wiedersehen", "wieder")];
/// Verbes simples qui ressemblent à des composés.
const PAS_COMPOSES: &[&str] = &[
    "antworten",
    "beten",
    "bellen",
    "erben",
    "ernten",
    "beben",
    "bergen",
    "betteln",
    "geigen",
    "enden",
    "angeln",
    "ankern",
    "erden",
];
/// Composés conjugués avec sein alors que le verbe de base prend haben.
const COMPOSES_SEIN: &[&str] = &[
    "aufstehen",
    "einschlafen",
    "aufwachen",
    "umziehen",
    "einziehen",
    "zurückkehren",
];
/// Verbes à préfixe inséparable conjugués avec sein.
const INSEP_SEIN: &[&str] = &[
    "entstehen",
    "vergehen",
    "erscheinen",
    "ertrinken",
    "zerfallen",
    "verfallen",
    "entkommen",
    "misslingen",
    "entfliehen",
    "erwachen",
    "verunglücken",
    "verreisen",
    "ersticken",
    "gelangen",
    "begegnen",
    "erkranken",
    "verhungern",
    "entgleisen",
];

fn fort(
    v: &str,
) -> Option<&'static (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    bool,
    &'static str,
)> {
    FORTS.iter().find(|f| f.0 == v)
}

fn special(v: &str) -> bool {
    matches!(v, "sein" | "haben" | "werden") || MODAUX.iter().any(|m| m.0 == v)
}

fn connu_simple(v: &str) -> bool {
    special(v) || fort(v).is_some() || FAIBLES.iter().any(|f| f.0 == v) || PAS_COMPOSES.contains(&v)
}

fn est_voyelle(c: char) -> bool {
    "aeiouäöü".contains(c)
}

/// Un radical inconnu ressemble-t-il à un vrai verbe ?
fn plausible(b: &str, separable: bool) -> bool {
    let n = b.chars().count();
    if n < 4 || !(b.ends_with("en") || b.ends_with("rn") || b.ends_with("ln")) {
        return false;
    }
    if b.chars().filter(|c| est_voyelle(*c)).count() < 2 {
        return false;
    }
    !(separable && b.starts_with(est_voyelle))
}

#[derive(Debug, Default, PartialEq)]
struct Decomp {
    sep: String,
    insep: String,
    base: String,
    force_faible: bool,
}

/// Retire un préfixe inséparable si le reste est un verbe.
fn insep(v: &str) -> Option<Decomp> {
    if let Some(&(_, p, ff)) = INSEP_SPECIAUX.iter().find(|s| s.0 == v) {
        return Some(Decomp {
            insep: p.into(),
            base: v[p.len()..].into(),
            force_faible: ff,
            ..Default::default()
        });
    }
    if connu_simple(v) {
        return None;
    }
    INSEPARABLES.iter().find_map(|p| {
        let r = v.strip_prefix(p)?;
        (connu_simple(r) || plausible(r, false)).then(|| Decomp {
            insep: (*p).into(),
            base: r.into(),
            ..Default::default()
        })
    })
}

fn decomposer(v: &str) -> Decomp {
    let simple = || Decomp {
        base: v.into(),
        ..Default::default()
    };
    if let Some(d) = INSEP_SPECIAUX
        .iter()
        .find(|s| s.0 == v)
        .and_then(|_| insep(v))
    {
        return d;
    }
    if connu_simple(v) {
        return simple();
    }
    if let Some(&(_, p)) = SEP_SPECIAUX.iter().find(|s| s.0 == v) {
        return Decomp {
            sep: p.into(),
            base: v[p.len()..].into(),
            ..Default::default()
        };
    }
    for p in SEPARABLES {
        if let Some(r) = v.strip_prefix(p) {
            if connu_simple(r) || INSEP_SPECIAUX.iter().any(|s| s.0 == r) {
                let mut d = insep(r).unwrap_or(Decomp {
                    base: r.into(),
                    ..Default::default()
                });
                d.sep = (*p).into();
                return d;
            }
            if let Some(mut d) = insep(r) {
                d.sep = (*p).into();
                return d;
            }
            if plausible(r, true) {
                return Decomp {
                    sep: (*p).into(),
                    base: r.into(),
                    ..Default::default()
                };
            }
        }
    }
    insep(v).unwrap_or_else(simple)
}

/// Faut-il un -e- de liaison (du arbeitest, er öffnet) ?
fn e_liaison(radical: &str) -> bool {
    let c: Vec<char> = radical.chars().collect();
    let n = c.len();
    if n == 0 {
        return false;
    }
    if matches!(c[n - 1], 'd' | 't') {
        return true;
    }
    // consonne + m / n (atmen, öffnen, rechnen), sauf après l, r, h, m, n.
    if n >= 2 && matches!(c[n - 1], 'm' | 'n') && !est_voyelle(c[n - 2]) {
        let p = c[n - 2];
        if p == 'h' {
            return n >= 3 && c[n - 3] == 'c'; // rechnen, zeichnen ; mais wohnen
        }
        return !matches!(p, 'l' | 'r' | 'm' | 'n');
    }
    false
}

fn sifflante(r: &str) -> bool {
    r.ends_with(['s', 'ß', 'x', 'z'])
}

/// Formes du verbe de base (sans particule).
struct Base {
    praesens: [String; 6],
    praet: [String; 6],
    /// Partizip II avec ge- quand il en a un.
    part: String,
    sein: bool,
    fort: bool,
    mixte: bool,
}

/// Präteritum à partir de la 1re personne : fuhr → fuhrst, fuhren ; brachte → brachtest.
fn praet_depuis(p: &str) -> [String; 6] {
    if p.ends_with("te") {
        return [
            p.into(),
            format!("{p}st"),
            p.into(),
            format!("{p}n"),
            format!("{p}t"),
            format!("{p}n"),
        ];
    }
    let du = if p.ends_with(['d', 't', 's', 'ß', 'z', 'x']) || p.ends_with("sch") {
        format!("{p}est")
    } else {
        format!("{p}st")
    };
    let ihr = if p.ends_with(['d', 't']) {
        format!("{p}et")
    } else {
        format!("{p}t")
    };
    let wir = if p.ends_with('e') {
        format!("{p}n")
    } else {
        format!("{p}en")
    };
    [p.into(), du, p.into(), wir.clone(), ihr, wir]
}

fn conj_base(inf: &str, force_faible: bool) -> Base {
    let (radical, type_eln_ern) = if inf.ends_with("eln") || inf.ends_with("ern") {
        (&inf[..inf.len() - 1], true)
    } else {
        (
            inf.strip_suffix("en")
                .unwrap_or_else(|| inf.strip_suffix('n').unwrap_or(inf)),
            false,
        )
    };
    let e = e_liaison(radical);
    let fort_e = if force_faible { None } else { fort(inf) };
    let praesens: [String; 6] = if let Some((_, p)) = PRESENTS_IRR.iter().find(|p| p.0 == inf) {
        six(*p)
    } else {
        let ich = if inf.ends_with("eln") {
            format!("{}le", &radical[..radical.len() - 2]) // sammeln → sammle
        } else {
            format!("{radical}e")
        };
        let du = if e {
            format!("{radical}est")
        } else if sifflante(radical) {
            format!("{radical}t")
        } else {
            format!("{radical}st")
        };
        let er = if e {
            format!("{radical}et")
        } else {
            format!("{radical}t")
        };
        let wir = if type_eln_ern {
            format!("{radical}n")
        } else {
            format!("{radical}en")
        };
        let ihr = er.clone();
        let (du, er) = match fort_e {
            Some(f) if !f.1.is_empty() => (f.1.to_string(), f.2.to_string()),
            _ => (du, er),
        };
        [ich, du, er, wir.clone(), ihr, wir]
    };
    match fort_e {
        Some(f) => Base {
            praesens,
            praet: praet_depuis(f.3),
            part: f.4.to_string(),
            sein: f.5,
            fort: true,
            mixte: f.3.ends_with("te"),
        },
        None => {
            let p = if e {
                format!("{radical}ete")
            } else {
                format!("{radical}te")
            };
            let suffixe = if e { "et" } else { "t" };
            let part = if inf.ends_with("ieren") {
                format!("{radical}{suffixe}")
            } else {
                format!("ge{radical}{suffixe}")
            };
            Base {
                praesens,
                praet: praet_depuis(&p),
                part,
                sein: FAIBLES_SEIN.contains(&inf),
                fort: false,
                mixte: false,
            }
        }
    }
}

fn temps_compose(nom: &str, aux: &[&str; 6], suite: &str) -> Temps {
    Temps::depuis(nom, &PRONOMS, aux.iter().map(|a| format!("{a} {suite}")))
}

pub(super) fn conjuguer(entree: &str) -> Option<Conjugaison> {
    if entree.chars().count() < 3
        || !entree.chars().all(|c| c.is_alphabetic())
        || !entree.ends_with('n')
    {
        return None;
    }
    if let Some(c) = conjuguer_special(entree) {
        return Some(c);
    }
    let d = decomposer(entree);
    let b = conj_base(&d.base, d.force_faible);
    let mut notes = Vec::new();

    let praesens: Vec<String> = b
        .praesens
        .iter()
        .map(|f| {
            if d.sep.is_empty() {
                format!("{}{f}", d.insep)
            } else {
                format!("{}{f} {}", d.insep, d.sep)
            }
        })
        .collect();
    let praet: Vec<String> = b
        .praet
        .iter()
        .map(|f| {
            if d.sep.is_empty() {
                format!("{}{f}", d.insep)
            } else {
                format!("{}{f} {}", d.insep, d.sep)
            }
        })
        .collect();
    let part = if d.insep.is_empty() {
        format!("{}{}", d.sep, b.part)
    } else {
        let sans_ge = b
            .part
            .strip_prefix("ge")
            .filter(|_| b.part != d.base)
            .unwrap_or(&b.part);
        format!("{}{}{}", d.sep, d.insep, sans_ge)
    };
    let sein = if COMPOSES_SEIN.contains(&entree) || INSEP_SEIN.contains(&entree) {
        true
    } else if !d.insep.is_empty() {
        false
    } else {
        b.sein
    };

    let fort_entree = fort(entree);
    let traduction = fort_entree
        .map(|f| f.6)
        .or_else(|| FAIBLES.iter().find(|f| f.0 == entree).map(|f| f.1))
        .or_else(|| COMPOSES_FR.iter().find(|f| f.0 == entree).map(|f| f.1));
    let connu = traduction.is_some() || (fort(&d.base).is_some() && !d.force_faible);

    let mut groupe = if b.mixte {
        "verbe mixte (irrégulier)".to_string()
    } else if b.fort {
        "verbe fort (irrégulier)".to_string()
    } else {
        "verbe faible (régulier)".to_string()
    };
    if !d.sep.is_empty() {
        groupe.push_str(&format!(", particule séparable {}-", d.sep));
        notes.push(format!(
            "Particule séparable « {}- » : rejetée à la fin de la proposition principale ({} … {}), accentuée, et ge- se place entre la particule et le verbe ({part}).",
            d.sep, praesens[0].split(' ').next().unwrap_or(""), d.sep
        ));
    }
    if !d.insep.is_empty() {
        groupe.push_str(&format!(", préfixe inséparable {}-", d.insep));
        notes.push(format!("Préfixe inséparable « {}- » : il reste soudé au verbe et le participe n'a pas de ge- ({part}).", d.insep));
    }
    if entree.ends_with("ieren") {
        notes.push("Verbe en -ieren : participe sans ge- (studiert).".into());
    }
    if !b.fort && e_liaison(d.base.strip_suffix("en").unwrap_or(&d.base)) {
        notes.push("Radical en -d, -t ou consonne + m/n : -e- de liaison (du arbeitest, er öffnet, gearbeitet).".into());
    }
    if let Some(f) = fort(&d.base).filter(|_| !d.force_faible && !b.mixte) {
        if !f.1.is_empty() {
            notes.push(format!(
                "Changement de voyelle aux 2e et 3e personnes du singulier : du {}, er {}.",
                f.1, f.2
            ));
        }
    }
    match d.base.as_str() {
        "fahren" | "fliegen" | "reiten" | "schwimmen" if d.insep.is_empty() => notes.push(
            "Avec un complément d'objet, l'auxiliaire devient haben (ich habe das Auto gefahren)."
                .into(),
        ),
        "stehen" | "liegen" | "sitzen" if d.sep.is_empty() && d.insep.is_empty() => notes.push(
            "En Allemagne du Sud, en Autriche et en Suisse : auxiliaire sein (ich bin gestanden)."
                .into(),
        ),
        "hängen" => notes.push(
            "Au sens transitif (accrocher quelque chose), hängen est faible : hängte, gehängt."
                .into(),
        ),
        "ziehen" if d.sep.is_empty() => {
            notes.push("Au sens de « déménager, se déplacer », ziehen prend sein.".into())
        }
        _ => {}
    }
    if !connu {
        notes.push(format!("{NOTE_REGULIER} (verbe faible)"));
    }
    let aux: (&[&str; 6], &[&str; 6], &str) = if sein {
        (&SEIN, &WAR, "sein")
    } else {
        (&HABEN, &HATTE, "haben")
    };
    notes.push(format!("Auxiliaire du Perfekt : {}.", aux.2));

    let temps = vec![
        Temps::depuis("Präsens", &PRONOMS, praesens),
        Temps::depuis("Präteritum", &PRONOMS, praet),
        temps_compose("Perfekt", aux.0, &part),
        temps_compose("Plusquamperfekt", aux.1, &part),
        temps_compose("Futur I", &WERDEN, entree),
    ];
    Some(Conjugaison {
        infinitif: entree.to_string(),
        langue: Langue::Allemand,
        groupe,
        traduction_fr: traduction.map(String::from),
        temps,
        notes,
    })
}

/// sein, haben, werden et les verbes de modalité.
fn conjuguer_special(v: &str) -> Option<Conjugaison> {
    let (praesens, praet, part, k2, sein, groupe, fr, mut notes): ([&str; 6], [String; 6], &str, [String; 6], bool, &str, &str, Vec<String>) =
        match v {
            "sein" => (
                SEIN,
                six(WAR),
                "gewesen",
                six(["wäre", "wärst", "wäre", "wären", "wärt", "wären"]),
                true,
                "auxiliaire (irrégulier)",
                "être",
                vec![],
            ),
            "haben" => (
                HABEN,
                six(HATTE),
                "gehabt",
                six(["hätte", "hättest", "hätte", "hätten", "hättet", "hätten"]),
                false,
                "auxiliaire (irrégulier)",
                "avoir",
                vec![],
            ),
            "werden" => (
                WERDEN,
                six(["wurde", "wurdest", "wurde", "wurden", "wurdet", "wurden"]),
                "geworden",
                six(["würde", "würdest", "würde", "würden", "würdet", "würden"]),
                true,
                "auxiliaire (irrégulier)",
                "devenir",
                vec![
                    "Auxiliaire du futur (ich werde gehen) et du passif (es wird gebaut ; participe worden)."
                        .to_string(),
                    "Konjunktiv II : würde + infinitif sert de conditionnel (ich würde gehen).".to_string(),
                ],
            ),
            _ => {
                let m = MODAUX.iter().find(|m| m.0 == v)?;
                let mut n = vec![
                    "Verbe de modalité : pas de -e ni de -t aux 1re et 3e personnes du singulier (ich kann, er kann)."
                        .to_string(),
                    format!(
                        "Avec un infinitif, le Perfekt prend un double infinitif : ich habe schwimmen {} (et non {}).",
                        m.0, m.3
                    ),
                ];
                if m.0 == "mögen" {
                    n.push("ich möchte (Konjunktiv II) = je voudrais : forme de politesse très courante.".into());
                }
                (m.1, praet_depuis(m.2), m.3, praet_depuis(m.4), false, "verbe de modalité", m.5, n)
            }
        };
    let aux: (&[&str; 6], &[&str; 6]) = if sein {
        (&SEIN, &WAR)
    } else {
        (&HABEN, &HATTE)
    };
    notes.push(format!(
        "Auxiliaire du Perfekt : {}.",
        if sein { "sein" } else { "haben" }
    ));
    Some(Conjugaison {
        infinitif: v.to_string(),
        langue: Langue::Allemand,
        groupe: groupe.to_string(),
        traduction_fr: Some(fr.to_string()),
        temps: vec![
            Temps::depuis("Präsens", &PRONOMS, praesens),
            Temps::depuis("Präteritum", &PRONOMS, praet),
            temps_compose("Perfekt", aux.0, part),
            temps_compose("Plusquamperfekt", aux.1, part),
            temps_compose("Futur I", &WERDEN, v),
            Temps::depuis("Konjunktiv II", &PRONOMS, k2),
        ],
        notes,
    })
}

#[cfg(test)]
pub(super) fn tous() -> Vec<String> {
    let mut v: Vec<&str> = vec!["sein", "haben", "werden"];
    v.extend(MODAUX.iter().map(|m| m.0));
    v.extend(FORTS.iter().map(|f| f.0));
    v.extend(FAIBLES.iter().map(|f| f.0));
    v.extend(COMPOSES_FR.iter().map(|f| f.0));
    v.into_iter().map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::super::{conjuguer, Langue, NOTE_REGULIER};
    use super::*;

    fn f(v: &str, t: &str, p: &str) -> String {
        conjuguer(Langue::Allemand, v)
            .unwrap_or_else(|| panic!("{v} inconnu"))
            .forme(t, p)
            .unwrap_or_else(|| panic!("{v} {t} {p}"))
            .to_string()
    }

    fn tout(v: &str, t: &str) -> Vec<String> {
        conjuguer(Langue::Allemand, v)
            .unwrap()
            .temps(t)
            .unwrap()
            .formes
            .iter()
            .map(|x| x.1.clone())
            .collect()
    }

    #[test]
    fn faibles() {
        assert_eq!(
            tout("machen", "Präsens"),
            ["mache", "machst", "macht", "machen", "macht", "machen"]
        );
        assert_eq!(
            tout("machen", "Präteritum"),
            ["machte", "machtest", "machte", "machten", "machtet", "machten"]
        );
        assert_eq!(f("machen", "Perfekt", "ich"), "habe gemacht");
        assert_eq!(
            tout("arbeiten", "Präsens"),
            [
                "arbeite",
                "arbeitest",
                "arbeitet",
                "arbeiten",
                "arbeitet",
                "arbeiten"
            ]
        );
        assert_eq!(f("arbeiten", "Präteritum", "ich"), "arbeitete");
        assert_eq!(f("arbeiten", "Perfekt", "er"), "hat gearbeitet");
        assert_eq!(f("öffnen", "Präsens", "er"), "öffnet");
        assert_eq!(f("rechnen", "Präsens", "du"), "rechnest");
        assert_eq!(f("zeichnen", "Präsens", "du"), "zeichnest");
        assert_eq!(f("wohnen", "Präsens", "du"), "wohnst");
        assert_eq!(f("lernen", "Präsens", "du"), "lernst");
        assert_eq!(f("tanzen", "Präsens", "du"), "tanzt");
        assert_eq!(f("reisen", "Präsens", "du"), "reist");
        assert_eq!(f("reisen", "Perfekt", "wir"), "sind gereist");
        assert_eq!(
            tout("sammeln", "Präsens"),
            ["sammle", "sammelst", "sammelt", "sammeln", "sammelt", "sammeln"]
        );
        assert_eq!(f("wandern", "Präsens", "ich"), "wandere");
        assert_eq!(f("wandern", "Präsens", "wir"), "wandern");
        assert_eq!(f("wandern", "Perfekt", "ich"), "bin gewandert");
        assert_eq!(f("studieren", "Perfekt", "sie"), "hat studiert");
        assert_eq!(f("spielen", "Futur I", "wir"), "werden spielen");
    }

    #[test]
    fn forts() {
        assert_eq!(f("fahren", "Präsens", "du"), "fährst");
        assert_eq!(f("fahren", "Präsens", "er"), "fährt");
        assert_eq!(f("fahren", "Perfekt", "er"), "ist gefahren");
        assert_eq!(f("fahren", "Präteritum", "wir"), "fuhren");
        assert_eq!(f("sehen", "Präsens", "du"), "siehst");
        assert_eq!(f("sehen", "Präsens", "ihr"), "seht");
        assert_eq!(f("nehmen", "Präsens", "er"), "nimmt");
        assert_eq!(f("geben", "Präsens", "du"), "gibst");
        assert_eq!(f("lesen", "Präsens", "du"), "liest");
        assert_eq!(f("lesen", "Präteritum", "du"), "lasest");
        assert_eq!(f("essen", "Perfekt", "ich"), "habe gegessen");
        assert_eq!(f("halten", "Präsens", "er"), "hält");
        assert_eq!(f("halten", "Präsens", "ihr"), "haltet");
        assert_eq!(f("finden", "Präsens", "du"), "findest");
        assert_eq!(f("finden", "Präteritum", "du"), "fandest");
        assert_eq!(f("finden", "Präteritum", "ihr"), "fandet");
        assert_eq!(f("gehen", "Präteritum", "ich"), "ging");
        assert_eq!(f("gehen", "Perfekt", "wir"), "sind gegangen");
        assert_eq!(f("kommen", "Perfekt", "du"), "bist gekommen");
        assert_eq!(f("schreiben", "Perfekt", "ich"), "habe geschrieben");
        assert_eq!(f("schreien", "Präteritum", "wir"), "schrien");
        assert_eq!(f("bringen", "Präteritum", "du"), "brachtest");
        assert_eq!(f("denken", "Perfekt", "ich"), "habe gedacht");
        assert_eq!(f("sitzen", "Präsens", "du"), "sitzt");
        assert_eq!(f("heißen", "Präsens", "du"), "heißt");
        assert_eq!(f("tun", "Präsens", "ich"), "tue");
        assert_eq!(f("tun", "Präsens", "wir"), "tun");
        assert_eq!(
            tout("wissen", "Präsens"),
            ["weiß", "weißt", "weiß", "wissen", "wisst", "wissen"]
        );
        assert_eq!(f("wissen", "Präteritum", "ich"), "wusste");
        assert_eq!(f("stehen", "Präteritum", "ich"), "stand");
        assert_eq!(f("waschen", "Präteritum", "du"), "wuschest");
        assert!(FORTS.len() >= 80);
    }

    #[test]
    fn separables() {
        assert_eq!(f("aufstehen", "Präsens", "ich"), "stehe auf");
        assert_eq!(f("aufstehen", "Präteritum", "ich"), "stand auf");
        assert_eq!(f("aufstehen", "Perfekt", "ich"), "bin aufgestanden");
        assert_eq!(f("aufstehen", "Futur I", "ich"), "werde aufstehen");
        assert_eq!(f("anfangen", "Präsens", "du"), "fängst an");
        assert_eq!(f("anfangen", "Perfekt", "er"), "hat angefangen");
        assert_eq!(f("einkaufen", "Perfekt", "wir"), "haben eingekauft");
        assert_eq!(f("ankommen", "Perfekt", "sie"), "ist angekommen");
        assert_eq!(f("fernsehen", "Präsens", "er"), "sieht fern");
        assert_eq!(f("einladen", "Präsens", "du"), "lädst ein");
        assert_eq!(f("einschlafen", "Perfekt", "ich"), "bin eingeschlafen");
        assert_eq!(f("kennenlernen", "Perfekt", "ich"), "habe kennengelernt");
        assert_eq!(f("zurückkommen", "Präteritum", "er"), "kam zurück");
        assert_eq!(f("vorbereiten", "Präsens", "du"), "bereitest vor");
        assert_eq!(f("vorbereiten", "Perfekt", "ich"), "habe vorbereitet");
        assert_eq!(f("aufräumen", "Präsens", "ich"), "räume auf");
    }

    #[test]
    fn inseparables() {
        assert_eq!(f("verstehen", "Perfekt", "ich"), "habe verstanden");
        assert_eq!(f("verstehen", "Präteritum", "er"), "verstand");
        assert_eq!(f("bekommen", "Perfekt", "ich"), "habe bekommen");
        assert_eq!(f("besuchen", "Perfekt", "wir"), "haben besucht");
        assert_eq!(f("erklären", "Perfekt", "er"), "hat erklärt");
        assert_eq!(f("verkaufen", "Präsens", "er"), "verkauft");
        assert_eq!(f("erfahren", "Präsens", "du"), "erfährst");
        assert_eq!(f("gefallen", "Präsens", "er"), "gefällt");
        assert_eq!(f("gefallen", "Perfekt", "er"), "hat gefallen");
        assert_eq!(f("gehören", "Perfekt", "er"), "hat gehört");
        assert_eq!(f("entscheiden", "Perfekt", "ich"), "habe entschieden");
        assert_eq!(f("übersetzen", "Perfekt", "ich"), "habe übersetzt");
        assert_eq!(f("wiederholen", "Perfekt", "ich"), "habe wiederholt");
        assert_eq!(f("vergessen", "Perfekt", "ich"), "habe vergessen");
        assert_eq!(f("entstehen", "Perfekt", "es"), "ist entstanden");
        assert_eq!(f("erinnern", "Perfekt", "ich"), "habe erinnert");
        assert_eq!(f("beantworten", "Perfekt", "ich"), "habe beantwortet");
        assert_eq!(f("antworten", "Perfekt", "ich"), "habe geantwortet");
        assert_eq!(f("bereiten", "Perfekt", "ich"), "habe bereitet");
        assert_eq!(f("umarmen", "Perfekt", "ich"), "habe umarmt");
    }

    #[test]
    fn speciaux() {
        assert_eq!(
            tout("sein", "Präsens"),
            ["bin", "bist", "ist", "sind", "seid", "sind"]
        );
        assert_eq!(f("sein", "Perfekt", "ich"), "bin gewesen");
        assert_eq!(f("haben", "Präteritum", "du"), "hattest");
        assert_eq!(f("werden", "Präsens", "du"), "wirst");
        assert_eq!(f("werden", "Perfekt", "er"), "ist geworden");
        assert_eq!(f("können", "Präsens", "er"), "kann");
        assert_eq!(f("können", "Präteritum", "wir"), "konnten");
        assert_eq!(f("müssen", "Präsens", "du"), "musst");
        assert_eq!(f("mögen", "Konjunktiv II", "ich"), "möchte");
        assert_eq!(f("dürfen", "Konjunktiv II", "du"), "dürftest");
    }

    #[test]
    fn decomposition_et_inconnus() {
        assert_eq!(decomposer("aufstehen").sep, "auf");
        assert_eq!(decomposer("abonnieren").sep, "");
        assert_eq!(decomposer("angeln").sep, "");
        let c = conjuguer(Langue::Allemand, "Kaufen").unwrap();
        assert_eq!(c.traduction_fr.as_deref(), Some("acheter"));
        let c = conjuguer(Langue::Allemand, "chatten").unwrap();
        assert!(c.notes.iter().any(|n| n.starts_with(NOTE_REGULIER)));
        assert_eq!(c.forme("Präsens", "du"), Some("chattest"));
        assert!(conjuguer(Langue::Allemand, "Haus").is_none());
    }
}
