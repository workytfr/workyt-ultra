//! Espagnol : presente, pretérito indefinido, imperfecto, pretérito perfecto
//! compuesto, futuro, condicional, presente de subjuntivo, imperativo afirmativo,
//! gerundio et participio.
//!
//! Les verbes réguliers sont produits par règles : diphtongues (e → ie, o → ue,
//! u → ue), changement e → i, modifications orthographiques (-car, -gar, -zar,
//! -ger, -gir, -guir, -cer, -cir, -uir, radical vocalique). Les irréguliers ne
//! surchargent que les temps qui s'écartent des règles.

use super::{remplacer_dernier, six, Conjugaison, Langue, Temps, NOTE_REGULIER};

const PRONOMS: [&str; 6] = [
    "yo",
    "tú",
    "él / ella / usted",
    "nosotros / nosotras",
    "vosotros / vosotras",
    "ellos / ellas / ustedes",
];
const PRONOMS_IMPERATIF: [&str; 5] = ["(tú)", "(usted)", "(nosotros)", "(vosotros)", "(ustedes)"];
const REFLEXIFS: [&str; 6] = ["me", "te", "se", "nos", "os", "se"];
const HABER: [&str; 6] = ["he", "has", "ha", "hemos", "habéis", "han"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Clase {
    Ar,
    Er,
    Ir,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cambio {
    Ninguno,
    /// pensar → pienso
    EIe,
    /// volver → vuelvo
    OUe,
    /// pedir → pido
    EI,
    /// jugar → juego
    UUe,
}

/// Verbe dont certaines formes s'écartent des règles. Seuls les champs remplis
/// remplacent les formes calculées.
struct Irr {
    inf: &'static str,
    fr: &'static str,
    cambio: Cambio,
    presente: Option<[&'static str; 6]>,
    preterito: Option<[&'static str; 6]>,
    imperfecto: Option<[&'static str; 6]>,
    subjuntivo: Option<[&'static str; 6]>,
    /// Radical du futur et du conditionnel (tendr-).
    futuro: Option<&'static str>,
    imp_tu: Option<&'static str>,
    imp_nosotros: Option<&'static str>,
    participio: Option<&'static str>,
    gerundio: Option<&'static str>,
}

const B: Irr = Irr {
    inf: "",
    fr: "",
    cambio: Cambio::Ninguno,
    presente: None,
    preterito: None,
    imperfecto: None,
    subjuntivo: None,
    futuro: None,
    imp_tu: None,
    imp_nosotros: None,
    participio: None,
    gerundio: None,
};

const IRR: &[Irr] = &[
    Irr {
        inf: "ser",
        fr: "être",
        presente: Some(["soy", "eres", "es", "somos", "sois", "son"]),
        preterito: Some(["fui", "fuiste", "fue", "fuimos", "fuisteis", "fueron"]),
        imperfecto: Some(["era", "eras", "era", "éramos", "erais", "eran"]),
        subjuntivo: Some(["sea", "seas", "sea", "seamos", "seáis", "sean"]),
        imp_tu: Some("sé"),
        ..B
    },
    Irr {
        inf: "estar",
        fr: "être (état, lieu)",
        presente: Some(["estoy", "estás", "está", "estamos", "estáis", "están"]),
        preterito: Some([
            "estuve",
            "estuviste",
            "estuvo",
            "estuvimos",
            "estuvisteis",
            "estuvieron",
        ]),
        subjuntivo: Some(["esté", "estés", "esté", "estemos", "estéis", "estén"]),
        ..B
    },
    Irr {
        inf: "ir",
        fr: "aller",
        presente: Some(["voy", "vas", "va", "vamos", "vais", "van"]),
        preterito: Some(["fui", "fuiste", "fue", "fuimos", "fuisteis", "fueron"]),
        imperfecto: Some(["iba", "ibas", "iba", "íbamos", "ibais", "iban"]),
        subjuntivo: Some(["vaya", "vayas", "vaya", "vayamos", "vayáis", "vayan"]),
        imp_tu: Some("ve"),
        imp_nosotros: Some("vamos"),
        participio: Some("ido"),
        gerundio: Some("yendo"),
        ..B
    },
    Irr {
        inf: "haber",
        fr: "avoir (auxiliaire) ; hay : il y a",
        presente: Some(["he", "has", "ha", "hemos", "habéis", "han"]),
        preterito: Some([
            "hube",
            "hubiste",
            "hubo",
            "hubimos",
            "hubisteis",
            "hubieron",
        ]),
        subjuntivo: Some(["haya", "hayas", "haya", "hayamos", "hayáis", "hayan"]),
        futuro: Some("habr"),
        imp_tu: Some("he"),
        ..B
    },
    Irr {
        inf: "tener",
        fr: "avoir, posséder",
        presente: Some(["tengo", "tienes", "tiene", "tenemos", "tenéis", "tienen"]),
        preterito: Some([
            "tuve",
            "tuviste",
            "tuvo",
            "tuvimos",
            "tuvisteis",
            "tuvieron",
        ]),
        futuro: Some("tendr"),
        imp_tu: Some("ten"),
        ..B
    },
    Irr {
        inf: "hacer",
        fr: "faire",
        presente: Some(["hago", "haces", "hace", "hacemos", "hacéis", "hacen"]),
        preterito: Some([
            "hice",
            "hiciste",
            "hizo",
            "hicimos",
            "hicisteis",
            "hicieron",
        ]),
        futuro: Some("har"),
        imp_tu: Some("haz"),
        participio: Some("hecho"),
        ..B
    },
    Irr {
        inf: "poder",
        fr: "pouvoir",
        cambio: Cambio::OUe,
        preterito: Some([
            "pude",
            "pudiste",
            "pudo",
            "pudimos",
            "pudisteis",
            "pudieron",
        ]),
        futuro: Some("podr"),
        gerundio: Some("pudiendo"),
        ..B
    },
    Irr {
        inf: "decir",
        fr: "dire",
        presente: Some(["digo", "dices", "dice", "decimos", "decís", "dicen"]),
        preterito: Some(["dije", "dijiste", "dijo", "dijimos", "dijisteis", "dijeron"]),
        futuro: Some("dir"),
        imp_tu: Some("di"),
        participio: Some("dicho"),
        gerundio: Some("diciendo"),
        ..B
    },
    Irr {
        inf: "querer",
        fr: "vouloir, aimer",
        cambio: Cambio::EIe,
        preterito: Some([
            "quise",
            "quisiste",
            "quiso",
            "quisimos",
            "quisisteis",
            "quisieron",
        ]),
        futuro: Some("querr"),
        ..B
    },
    Irr {
        inf: "saber",
        fr: "savoir",
        presente: Some(["sé", "sabes", "sabe", "sabemos", "sabéis", "saben"]),
        preterito: Some([
            "supe",
            "supiste",
            "supo",
            "supimos",
            "supisteis",
            "supieron",
        ]),
        subjuntivo: Some(["sepa", "sepas", "sepa", "sepamos", "sepáis", "sepan"]),
        futuro: Some("sabr"),
        ..B
    },
    Irr {
        inf: "venir",
        fr: "venir",
        presente: Some(["vengo", "vienes", "viene", "venimos", "venís", "vienen"]),
        preterito: Some([
            "vine",
            "viniste",
            "vino",
            "vinimos",
            "vinisteis",
            "vinieron",
        ]),
        futuro: Some("vendr"),
        imp_tu: Some("ven"),
        gerundio: Some("viniendo"),
        ..B
    },
    Irr {
        inf: "poner",
        fr: "mettre, poser",
        presente: Some(["pongo", "pones", "pone", "ponemos", "ponéis", "ponen"]),
        preterito: Some([
            "puse",
            "pusiste",
            "puso",
            "pusimos",
            "pusisteis",
            "pusieron",
        ]),
        futuro: Some("pondr"),
        imp_tu: Some("pon"),
        participio: Some("puesto"),
        ..B
    },
    Irr {
        inf: "salir",
        fr: "sortir, partir",
        presente: Some(["salgo", "sales", "sale", "salimos", "salís", "salen"]),
        futuro: Some("saldr"),
        imp_tu: Some("sal"),
        ..B
    },
    Irr {
        inf: "dar",
        fr: "donner",
        presente: Some(["doy", "das", "da", "damos", "dais", "dan"]),
        preterito: Some(["di", "diste", "dio", "dimos", "disteis", "dieron"]),
        subjuntivo: Some(["dé", "des", "dé", "demos", "deis", "den"]),
        ..B
    },
    Irr {
        inf: "ver",
        fr: "voir",
        presente: Some(["veo", "ves", "ve", "vemos", "veis", "ven"]),
        preterito: Some(["vi", "viste", "vio", "vimos", "visteis", "vieron"]),
        imperfecto: Some(["veía", "veías", "veía", "veíamos", "veíais", "veían"]),
        participio: Some("visto"),
        ..B
    },
    Irr {
        inf: "oír",
        fr: "entendre",
        presente: Some(["oigo", "oyes", "oye", "oímos", "oís", "oyen"]),
        preterito: Some(["oí", "oíste", "oyó", "oímos", "oísteis", "oyeron"]),
        futuro: Some("oir"),
        ..B
    },
    Irr {
        inf: "traer",
        fr: "apporter",
        presente: Some(["traigo", "traes", "trae", "traemos", "traéis", "traen"]),
        preterito: Some([
            "traje",
            "trajiste",
            "trajo",
            "trajimos",
            "trajisteis",
            "trajeron",
        ]),
        ..B
    },
    Irr {
        inf: "caer",
        fr: "tomber",
        presente: Some(["caigo", "caes", "cae", "caemos", "caéis", "caen"]),
        preterito: Some(["caí", "caíste", "cayó", "caímos", "caísteis", "cayeron"]),
        ..B
    },
    Irr {
        inf: "andar",
        fr: "marcher",
        preterito: Some([
            "anduve",
            "anduviste",
            "anduvo",
            "anduvimos",
            "anduvisteis",
            "anduvieron",
        ]),
        ..B
    },
    Irr {
        inf: "conducir",
        fr: "conduire",
        preterito: Some([
            "conduje",
            "condujiste",
            "condujo",
            "condujimos",
            "condujisteis",
            "condujeron",
        ]),
        ..B
    },
    Irr {
        inf: "traducir",
        fr: "traduire",
        preterito: Some([
            "traduje",
            "tradujiste",
            "tradujo",
            "tradujimos",
            "tradujisteis",
            "tradujeron",
        ]),
        ..B
    },
    Irr {
        inf: "producir",
        fr: "produire",
        preterito: Some([
            "produje",
            "produjiste",
            "produjo",
            "produjimos",
            "produjisteis",
            "produjeron",
        ]),
        ..B
    },
    // Participe seul irrégulier.
    Irr {
        inf: "escribir",
        fr: "écrire",
        participio: Some("escrito"),
        ..B
    },
    Irr {
        inf: "abrir",
        fr: "ouvrir",
        participio: Some("abierto"),
        ..B
    },
    Irr {
        inf: "romper",
        fr: "casser",
        participio: Some("roto"),
        ..B
    },
    Irr {
        inf: "cubrir",
        fr: "couvrir",
        participio: Some("cubierto"),
        ..B
    },
    Irr {
        inf: "descubrir",
        fr: "découvrir",
        participio: Some("descubierto"),
        ..B
    },
    // Diphtongues et changements de voyelle (avec, parfois, un participe irrégulier).
    Irr {
        inf: "pensar",
        fr: "penser",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "empezar",
        fr: "commencer",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "comenzar",
        fr: "commencer",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "cerrar",
        fr: "fermer",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "despertar",
        fr: "réveiller",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "sentar",
        fr: "asseoir",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "nevar",
        fr: "neiger",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "entender",
        fr: "comprendre",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "perder",
        fr: "perdre",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "defender",
        fr: "défendre",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "encender",
        fr: "allumer",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "preferir",
        fr: "préférer",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "sentir",
        fr: "sentir, ressentir",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "mentir",
        fr: "mentir",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "divertir",
        fr: "divertir, amuser",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "convertir",
        fr: "convertir, transformer",
        cambio: Cambio::EIe,
        ..B
    },
    Irr {
        inf: "volver",
        fr: "revenir, retourner",
        cambio: Cambio::OUe,
        participio: Some("vuelto"),
        ..B
    },
    Irr {
        inf: "devolver",
        fr: "rendre",
        cambio: Cambio::OUe,
        participio: Some("devuelto"),
        ..B
    },
    Irr {
        inf: "resolver",
        fr: "résoudre",
        cambio: Cambio::OUe,
        participio: Some("resuelto"),
        ..B
    },
    Irr {
        inf: "encontrar",
        fr: "trouver, rencontrer",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "recordar",
        fr: "se souvenir de, rappeler",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "contar",
        fr: "compter, raconter",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "costar",
        fr: "coûter",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "mostrar",
        fr: "montrer",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "probar",
        fr: "essayer, goûter",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "soñar",
        fr: "rêver",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "volar",
        fr: "voler (dans les airs)",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "almorzar",
        fr: "déjeuner",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "llover",
        fr: "pleuvoir",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "mover",
        fr: "bouger, déplacer",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "dormir",
        fr: "dormir",
        cambio: Cambio::OUe,
        ..B
    },
    Irr {
        inf: "morir",
        fr: "mourir",
        cambio: Cambio::OUe,
        participio: Some("muerto"),
        ..B
    },
    Irr {
        inf: "jugar",
        fr: "jouer",
        cambio: Cambio::UUe,
        ..B
    },
    Irr {
        inf: "pedir",
        fr: "demander, commander",
        cambio: Cambio::EI,
        ..B
    },
    Irr {
        inf: "servir",
        fr: "servir",
        cambio: Cambio::EI,
        ..B
    },
    Irr {
        inf: "repetir",
        fr: "répéter",
        cambio: Cambio::EI,
        ..B
    },
    Irr {
        inf: "vestir",
        fr: "habiller",
        cambio: Cambio::EI,
        ..B
    },
    Irr {
        inf: "medir",
        fr: "mesurer",
        cambio: Cambio::EI,
        ..B
    },
    Irr {
        inf: "seguir",
        fr: "suivre, continuer",
        cambio: Cambio::EI,
        ..B
    },
    Irr {
        inf: "conseguir",
        fr: "obtenir, réussir à",
        cambio: Cambio::EI,
        ..B
    },
    Irr {
        inf: "elegir",
        fr: "choisir, élire",
        cambio: Cambio::EI,
        ..B
    },
    Irr {
        inf: "corregir",
        fr: "corriger",
        cambio: Cambio::EI,
        ..B
    },
];

/// Verbes réguliers courants (les modifications orthographiques sont des règles).
const REGULARES: &[(&str, &str)] = &[
    ("hablar", "parler"),
    ("trabajar", "travailler"),
    ("estudiar", "étudier"),
    ("cantar", "chanter"),
    ("bailar", "danser"),
    ("comprar", "acheter"),
    ("escuchar", "écouter"),
    ("mirar", "regarder"),
    ("llegar", "arriver"),
    ("buscar", "chercher"),
    ("tocar", "toucher, jouer (d'un instrument)"),
    ("pagar", "payer"),
    ("practicar", "pratiquer"),
    ("sacar", "sortir, retirer, obtenir"),
    ("explicar", "expliquer"),
    ("cocinar", "cuisiner"),
    ("viajar", "voyager"),
    ("tomar", "prendre"),
    ("llamar", "appeler"),
    ("llevar", "porter, emporter"),
    ("ayudar", "aider"),
    ("preguntar", "demander (poser une question)"),
    ("necesitar", "avoir besoin de"),
    ("esperar", "attendre, espérer"),
    ("terminar", "terminer"),
    ("cambiar", "changer"),
    ("usar", "utiliser"),
    ("nadar", "nager"),
    ("caminar", "marcher"),
    ("visitar", "visiter"),
    ("gustar", "plaire"),
    ("levantar", "lever"),
    ("cruzar", "traverser"),
    ("organizar", "organiser"),
    ("comer", "manger"),
    ("beber", "boire"),
    ("aprender", "apprendre"),
    ("comprender", "comprendre"),
    ("correr", "courir"),
    ("vender", "vendre"),
    ("deber", "devoir"),
    ("responder", "répondre"),
    ("leer", "lire"),
    ("creer", "croire"),
    ("conocer", "connaître"),
    ("parecer", "sembler"),
    ("ofrecer", "offrir"),
    ("crecer", "grandir"),
    ("nacer", "naître"),
    ("agradecer", "remercier"),
    ("coger", "prendre, attraper"),
    ("proteger", "protéger"),
    ("vivir", "vivre, habiter"),
    ("recibir", "recevoir"),
    ("decidir", "décider"),
    ("subir", "monter"),
    ("partir", "partir"),
    ("compartir", "partager"),
    ("construir", "construire"),
    ("destruir", "détruire"),
    ("incluir", "inclure"),
    ("exigir", "exiger"),
];

/// Verbes irréguliers dont les composés se conjuguent de la même façon
/// (mantener, componer, convenir, deshacer, atraer, devolver…).
const DERIVABLES: &[&str] = &[
    "tener", "poner", "venir", "hacer", "traer", "volver", "mover", "salir",
];

const T_PRES: [[&str; 6]; 3] = [
    ["o", "as", "a", "amos", "áis", "an"],
    ["o", "es", "e", "emos", "éis", "en"],
    ["o", "es", "e", "imos", "ís", "en"],
];
const T_PRET: [[&str; 6]; 3] = [
    ["é", "aste", "ó", "amos", "asteis", "aron"],
    ["í", "iste", "ió", "imos", "isteis", "ieron"],
    ["í", "iste", "ió", "imos", "isteis", "ieron"],
];
const T_IMPERF: [[&str; 6]; 3] = [
    ["aba", "abas", "aba", "ábamos", "abais", "aban"],
    ["ía", "ías", "ía", "íamos", "íais", "ían"],
    ["ía", "ías", "ía", "íamos", "íais", "ían"],
];
const T_SUBJ: [[&str; 6]; 3] = [
    ["e", "es", "e", "emos", "éis", "en"],
    ["a", "as", "a", "amos", "áis", "an"],
    ["a", "as", "a", "amos", "áis", "an"],
];
const T_FUT: [&str; 6] = ["é", "ás", "á", "emos", "éis", "án"];
const T_COND: [&str; 6] = ["ía", "ías", "ía", "íamos", "íais", "ían"];

fn idx(c: Clase) -> usize {
    match c {
        Clase::Ar => 0,
        Clase::Er => 1,
        Clase::Ir => 2,
    }
}

/// Radical et classe : « hablar » → (« habl », Ar) ; « oír » → (« o », Ir).
fn decouper(inf: &str) -> Option<(&str, Clase)> {
    if let Some(r) = inf.strip_suffix("ar") {
        Some((r, Clase::Ar))
    } else if let Some(r) = inf.strip_suffix("er") {
        Some((r, Clase::Er))
    } else if let Some(r) = inf.strip_suffix("ir") {
        Some((r, Clase::Ir))
    } else {
        inf.strip_suffix("ír").map(|r| (r, Clase::Ir))
    }
}

/// Personnes accentuées sur le radical (yo, tú, él, ellos).
fn fuerte(i: usize) -> bool {
    matches!(i, 0 | 1 | 2 | 5)
}

/// Applique le changement de voyelle : fort (pienso) ou faible, pour -ir (pidió).
fn cambiar(raiz: &str, c: Cambio, fort: bool) -> String {
    match (c, fort) {
        (Cambio::Ninguno, _) | (Cambio::UUe, false) => raiz.to_string(),
        (Cambio::EIe, true) => remplacer_dernier(raiz, 'e', "ie"),
        (Cambio::EIe, false) | (Cambio::EI, _) => remplacer_dernier(raiz, 'e', "i"),
        (Cambio::OUe, true) => remplacer_dernier(raiz, 'o', "ue"),
        (Cambio::OUe, false) => remplacer_dernier(raiz, 'o', "u"),
        (Cambio::UUe, true) => remplacer_dernier(raiz, 'u', "ue"),
    }
}

fn est_voyelle(c: char) -> bool {
    "aeiouáéíóú".contains(c)
}

/// Radical + terminaison, avec les modifications orthographiques.
fn unir(raiz: &str, clase: Clase, ter: &str) -> String {
    let p = ter.chars().next().unwrap_or(' ');
    if clase == Clase::Ar {
        if matches!(p, 'e' | 'é') {
            if let Some(r) = raiz.strip_suffix('c') {
                return format!("{r}qu{ter}");
            }
            if let Some(r) = raiz.strip_suffix('g') {
                return format!("{r}gu{ter}");
            }
            if let Some(r) = raiz.strip_suffix('z') {
                return format!("{r}c{ter}");
            }
        }
        return format!("{raiz}{ter}");
    }
    // -guir : seguir → sigo, siga.
    if clase == Clase::Ir && raiz.ends_with("gu") && matches!(p, 'a' | 'á' | 'o') {
        return format!("{}g{ter}", &raiz[..raiz.len() - 2]);
    }
    // -uir : construir → construyo, construyó, construyendo.
    if clase == Clase::Ir && raiz.ends_with('u') && !raiz.ends_with("gu") && !raiz.ends_with("qu") {
        if matches!(p, 'a' | 'á' | 'e' | 'o') {
            return format!("{raiz}y{ter}");
        }
        if ter == "ió" {
            return format!("{raiz}yó");
        }
        if let Some(reste) = ter.strip_prefix("ie") {
            return format!("{raiz}ye{reste}");
        }
        return format!("{raiz}{ter}");
    }
    if matches!(p, 'a' | 'á' | 'o') {
        // -ger / -gir : coger → cojo.
        if let Some(r) = raiz.strip_suffix('g') {
            return format!("{r}j{ter}");
        }
        // -cer / -cir : conocer → conozco ; vencer → venzo.
        if let Some(r) = raiz.strip_suffix('c') {
            return if r.chars().last().is_some_and(est_voyelle) {
                format!("{r}zc{ter}")
            } else {
                format!("{r}z{ter}")
            };
        }
    }
    // Radical terminé par une voyelle : leer → leyó, leíste, leído, leyendo.
    if raiz.ends_with(['a', 'e', 'o']) {
        if ter == "ió" {
            return format!("{raiz}yó");
        }
        if let Some(reste) = ter.strip_prefix("ie") {
            return format!("{raiz}ye{reste}");
        }
        if let Some(reste) = ter.strip_prefix('i') {
            return format!("{raiz}í{reste}");
        }
    }
    format!("{raiz}{ter}")
}

/// Formes simples d'un verbe, avant l'assemblage en temps.
struct Formes {
    pres: [String; 6],
    pret: [String; 6],
    imperf: [String; 6],
    fut: [String; 6],
    cond: [String; 6],
    subj: [String; 6],
    imp_tu: String,
    imp_nos: String,
    imp_vos: String,
    part: String,
    ger: String,
}

fn generer(irr: &Irr, inf: &str) -> Option<Formes> {
    let (raiz, clase) = decouper(inf)?;
    let c = irr.cambio;
    let k = idx(clase);
    let faible_ir = |r: &str| {
        if clase == Clase::Ir && c != Cambio::Ninguno {
            cambiar(r, c, false)
        } else {
            r.to_string()
        }
    };

    let pres = irr.presente.map(six).unwrap_or_else(|| {
        std::array::from_fn(|i| {
            let r = if fuerte(i) {
                cambiar(raiz, c, true)
            } else {
                raiz.to_string()
            };
            unir(&r, clase, T_PRES[k][i])
        })
    });
    let pret = irr.preterito.map(six).unwrap_or_else(|| {
        std::array::from_fn(|i| {
            let r = if i == 2 || i == 5 {
                faible_ir(raiz)
            } else {
                raiz.to_string()
            };
            unir(&r, clase, T_PRET[k][i])
        })
    });
    let imperf = irr
        .imperfecto
        .map(six)
        .unwrap_or_else(|| std::array::from_fn(|i| format!("{raiz}{}", T_IMPERF[k][i])));
    let rad_fut = irr
        .futuro
        .map(String::from)
        .unwrap_or_else(|| inf.replace("ír", "ir"));
    let fut = std::array::from_fn(|i| format!("{rad_fut}{}", T_FUT[i]));
    let cond = std::array::from_fn(|i| format!("{rad_fut}{}", T_COND[i]));
    let subj = match (irr.subjuntivo, irr.presente) {
        (Some(s), _) => six(s),
        (None, Some(p)) if p[0].ends_with('o') => {
            // Subjonctif bâti sur la 1re personne du présent : tengo → tenga.
            let r = &p[0][..p[0].len() - 1];
            std::array::from_fn(|i| format!("{r}{}", T_SUBJ[k][i]))
        }
        _ => std::array::from_fn(|i| {
            let r = if fuerte(i) {
                cambiar(raiz, c, true)
            } else {
                faible_ir(raiz)
            };
            unir(&r, clase, T_SUBJ[k][i])
        }),
    };
    let part = irr
        .participio
        .map(String::from)
        .unwrap_or_else(|| match clase {
            Clase::Ar => format!("{raiz}ado"),
            _ => unir(raiz, clase, "ido"),
        });
    let ger = irr
        .gerundio
        .map(String::from)
        .unwrap_or_else(|| match clase {
            Clase::Ar => format!("{raiz}ando"),
            _ => unir(&faible_ir(raiz), clase, "iendo"),
        });
    let imp_tu = irr
        .imp_tu
        .map(String::from)
        .unwrap_or_else(|| pres[2].clone());
    let imp_nos = irr
        .imp_nosotros
        .map(String::from)
        .unwrap_or_else(|| subj[3].clone());
    let imp_vos = format!("{}d", inf.strip_suffix('r').unwrap_or(inf));
    Some(Formes {
        pres,
        pret,
        imperf,
        fut,
        cond,
        subj,
        imp_tu,
        imp_nos,
        imp_vos,
        part,
        ger,
    })
}

impl Formes {
    fn prefixer(&mut self, p: &str) {
        for t in [
            &mut self.pres,
            &mut self.pret,
            &mut self.imperf,
            &mut self.fut,
            &mut self.cond,
            &mut self.subj,
        ] {
            for f in t.iter_mut() {
                *f = format!("{p}{f}");
            }
        }
        for f in [
            &mut self.imp_tu,
            &mut self.imp_nos,
            &mut self.imp_vos,
            &mut self.part,
            &mut self.ger,
        ] {
            *f = format!("{p}{f}");
        }
    }
}

fn lettres_valides(v: &str) -> bool {
    !v.is_empty()
        && v.chars()
            .all(|c| c.is_alphabetic() && (c.is_ascii_lowercase() || "áéíóúñü".contains(c)))
}

pub(super) fn conjuguer(entree: &str) -> Option<Conjugaison> {
    if !lettres_valides(entree) {
        return None;
    }
    // Verbe pronominal : levantarse → levantar.
    let (inf, reflexivo) = match entree.strip_suffix("se") {
        Some(b) if decouper(b).is_some() && b.len() > 2 => (b, true),
        _ => (entree, false),
    };
    decouper(inf)?;

    let mut notes = Vec::new();
    let mut derive_de = None;
    let (irr, prefixe, traduction): (&Irr, &str, Option<&str>) = if let Some(e) =
        IRR.iter().find(|e| e.inf == inf)
    {
        (e, "", Some(e.fr))
    } else if let Some(r) = REGULARES.iter().find(|r| r.0 == inf) {
        (&B, "", Some(r.1))
    } else if let Some(base) = DERIVABLES
        .iter()
        .find(|b| inf.len() > b.len() && inf.ends_with(**b))
    {
        let e = IRR.iter().find(|e| e.inf == *base)?;
        derive_de = Some(*base);
        (e, &inf[..inf.len() - base.len()], None)
    } else {
        // Composés de decir et de ver : accentuation et futur particuliers.
        if inf.ends_with("decir") || inf == "prever" || inf == "entrever" || inf.ends_with("facer")
        {
            return None;
        }
        notes.push(NOTE_REGULIER.to_string());
        (&B, "", None)
    };

    let base_inf = if prefixe.is_empty() { inf } else { irr.inf };
    let mut f = generer(irr, base_inf)?;
    if !prefixe.is_empty() {
        f.prefixer(prefixe);
        // Impératif monosyllabique accentué dans les composés : mantén, compón, convén.
        if let Some(t) = irr.imp_tu.filter(|t| matches!(*t, "ten" | "pon" | "ven")) {
            f.imp_tu = format!("{prefixe}{}", t.replace('e', "é").replace('o', "ó"));
        }
        notes.push(format!("Se conjugue comme {}.", derive_de.unwrap_or("")));
    }

    // Groupe et notes sur les règles.
    let (raiz, clase) = decouper(base_inf)?;
    let irregulier = irr.presente.is_some()
        || irr.preterito.is_some()
        || irr.imperfecto.is_some()
        || irr.subjuntivo.is_some()
        || irr.futuro.is_some();
    let terminaison = match clase {
        Clase::Ar => "-ar",
        Clase::Er => "-er",
        Clase::Ir => "-ir",
    };
    let groupe = if irregulier {
        "verbe irrégulier".to_string()
    } else {
        match irr.cambio {
            Cambio::EIe => "verbe à diphtongue (e → ie)".into(),
            Cambio::OUe => "verbe à diphtongue (o → ue)".into(),
            Cambio::UUe => "verbe à diphtongue (u → ue)".into(),
            Cambio::EI => "verbe à changement de voyelle (e → i)".into(),
            Cambio::Ninguno => format!("verbe régulier en {terminaison}"),
        }
    };
    if irr.cambio != Cambio::Ninguno && !irregulier {
        notes.push("Le changement de voyelle touche les formes accentuées sur le radical (yo, tú, él, ellos).".into());
        if clase == Clase::Ir && irr.cambio != Cambio::UUe {
            notes.push("Verbe en -ir : e → i ou o → u aussi au passé simple (3es personnes), au gérondif et au subjonctif (nosotros, vosotros).".into());
        }
    }
    if irr.participio.is_some() && !irregulier {
        notes.push(format!("Participe irrégulier : {}.", f.part));
    }
    if !irregulier {
        match clase {
            Clase::Ar if raiz.ends_with('c') => notes.push("-car : c → qu devant e (busqué, busque).".into()),
            Clase::Ar if raiz.ends_with('g') => notes.push("-gar : g → gu devant e (llegué, llegue).".into()),
            Clase::Ar if raiz.ends_with('z') => notes.push("-zar : z → c devant e (empecé, empiece).".into()),
            Clase::Ir if raiz.ends_with("gu") => notes.push("-guir : gu → g devant a et o (sigo, siga).".into()),
            Clase::Ir if raiz.ends_with('u') && !raiz.ends_with("qu") => {
                notes.push("-uir : y intercalé (construyo, construyó, construyendo).".into())
            }
            Clase::Er | Clase::Ir if raiz.ends_with('g') => notes.push("-ger / -gir : g → j devant a et o (cojo, coja).".into()),
            Clase::Er | Clase::Ir if raiz.ends_with('c') => {
                if raiz[..raiz.len() - 1].chars().last().is_some_and(est_voyelle) {
                    notes.push("-cer / -cir après voyelle : c → zc devant a et o (conozco, conozca).".into())
                } else {
                    notes.push("-cer / -cir après consonne : c → z devant a et o (venzo, venza).".into())
                }
            }
            Clase::Er | Clase::Ir if raiz.ends_with(['a', 'e', 'o']) => {
                notes.push("Radical terminé par une voyelle : i → y (leyó, leyeron, leyendo) et í accentué (leíste, leído).".into())
            }
            _ => {}
        }
    }

    // Assemblage.
    let pro = |i: usize, forme: &str| {
        if reflexivo {
            format!("{} {forme}", REFLEXIFS[i])
        } else {
            forme.to_string()
        }
    };
    let tps =
        |nom: &str, t: &[String; 6]| Temps::depuis(nom, &PRONOMS, (0..6).map(|i| pro(i, &t[i])));
    let mut temps = vec![
        tps("Presente de indicativo", &f.pres),
        tps("Pretérito indefinido", &f.pret),
        tps("Pretérito imperfecto", &f.imperf),
        Temps::depuis(
            "Pretérito perfecto compuesto",
            &PRONOMS,
            (0..6).map(|i| pro(i, &format!("{} {}", HABER[i], f.part))),
        ),
        tps("Futuro simple", &f.fut),
        tps("Condicional simple", &f.cond),
        tps("Presente de subjuntivo", &f.subj),
    ];
    if reflexivo {
        notes.push(format!(
            "Verbe pronominal : à l'impératif, le pronom se soude au verbe ({}te, {}os…).",
            f.imp_tu,
            f.imp_vos.strip_suffix('d').unwrap_or(&f.imp_vos)
        ));
        temps.push(Temps::depuis(
            "Formas no personales",
            &["participio"],
            [f.part.clone()],
        ));
    } else {
        temps.push(Temps::depuis(
            "Imperativo afirmativo",
            &PRONOMS_IMPERATIF,
            [
                f.imp_tu.clone(),
                f.subj[2].clone(),
                f.imp_nos.clone(),
                f.imp_vos.clone(),
                f.subj[5].clone(),
            ],
        ));
        temps.push(Temps::depuis(
            "Formas no personales",
            &["gerundio", "participio"],
            [f.ger.clone(), f.part.clone()],
        ));
    }
    if inf == "ir" {
        notes.push("Impératif nosotros : vamos (vayamos est rare).".into());
    }
    if inf == "haber" {
        notes.push("Forme impersonnelle « il y a » : hay (había, hubo, habrá).".into());
    }
    let infinitif = if reflexivo {
        format!("{inf}se")
    } else {
        inf.to_string()
    };
    Some(Conjugaison {
        infinitif,
        langue: Langue::Espagnol,
        groupe,
        traduction_fr: traduction.map(String::from),
        temps,
        notes,
    })
}

#[cfg(test)]
pub(super) fn tous() -> Vec<String> {
    IRR.iter()
        .map(|e| e.inf)
        .chain(REGULARES.iter().map(|e| e.0))
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{conjuguer, Langue, NOTE_REGULIER};

    fn f(v: &str, t: &str, p: &str) -> String {
        conjuguer(Langue::Espagnol, v)
            .unwrap_or_else(|| panic!("{v} inconnu"))
            .forme(t, p)
            .unwrap_or_else(|| panic!("{v} {t} {p}"))
            .to_string()
    }

    fn tout(v: &str, t: &str) -> Vec<String> {
        conjuguer(Langue::Espagnol, v)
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
            tout("hablar", "Presente de indicativo"),
            ["hablo", "hablas", "habla", "hablamos", "habláis", "hablan"]
        );
        assert_eq!(
            tout("comer", "Pretérito indefinido"),
            [
                "comí",
                "comiste",
                "comió",
                "comimos",
                "comisteis",
                "comieron"
            ]
        );
        assert_eq!(
            tout("vivir", "Presente de indicativo"),
            ["vivo", "vives", "vive", "vivimos", "vivís", "viven"]
        );
        assert_eq!(
            tout("hablar", "Pretérito imperfecto"),
            [
                "hablaba",
                "hablabas",
                "hablaba",
                "hablábamos",
                "hablabais",
                "hablaban"
            ]
        );
        assert_eq!(
            tout("vivir", "Futuro simple"),
            [
                "viviré",
                "vivirás",
                "vivirá",
                "viviremos",
                "viviréis",
                "vivirán"
            ]
        );
        assert_eq!(f("comer", "Condicional", "nosotros"), "comeríamos");
        assert_eq!(
            tout("hablar", "Presente de subjuntivo"),
            ["hable", "hables", "hable", "hablemos", "habléis", "hablen"]
        );
        assert_eq!(
            tout("comer", "Imperativo afirmativo"),
            ["come", "coma", "comamos", "comed", "coman"]
        );
        assert_eq!(f("vivir", "Formas no personales", "gerundio"), "viviendo");
        assert_eq!(
            f("hablar", "Pretérito perfecto compuesto", "yo"),
            "he hablado"
        );
        assert_eq!(
            f("comer", "Pretérito perfecto compuesto", "ellos"),
            "han comido"
        );
    }

    #[test]
    fn irreguliers() {
        assert_eq!(f("tener", "Presente", "yo"), "tengo");
        assert_eq!(f("tener", "Presente", "tú"), "tienes");
        assert_eq!(f("ser", "Pretérito indefinido", "ellos"), "fueron");
        assert_eq!(f("ir", "Pretérito indefinido", "ellos"), "fueron");
        assert_eq!(f("hacer", "Presente de subjuntivo", "yo"), "haga");
        assert_eq!(f("hacer", "Pretérito indefinido", "él"), "hizo");
        assert_eq!(f("hacer", "Futuro", "yo"), "haré");
        assert_eq!(f("hacer", "Formas no personales", "participio"), "hecho");
        assert_eq!(f("estar", "Presente", "yo"), "estoy");
        assert_eq!(f("estar", "Pretérito indefinido", "nosotros"), "estuvimos");
        assert_eq!(f("ir", "Presente", "nosotros"), "vamos");
        assert_eq!(f("ir", "Pretérito imperfecto", "nosotros"), "íbamos");
        assert_eq!(f("ir", "Formas no personales", "gerundio"), "yendo");
        assert_eq!(f("ir", "Imperativo", "tú"), "ve");
        assert_eq!(f("ir", "Imperativo", "vosotros"), "id");
        assert_eq!(f("haber", "Presente", "él"), "ha");
        assert_eq!(f("poder", "Presente", "yo"), "puedo");
        assert_eq!(f("poder", "Presente", "nosotros"), "podemos");
        assert_eq!(f("poder", "Pretérito indefinido", "yo"), "pude");
        assert_eq!(f("poder", "Futuro", "yo"), "podré");
        assert_eq!(f("decir", "Presente", "yo"), "digo");
        assert_eq!(f("decir", "Imperativo", "tú"), "di");
        assert_eq!(f("decir", "Pretérito indefinido", "ellos"), "dijeron");
        assert_eq!(f("querer", "Presente", "yo"), "quiero");
        assert_eq!(
            f("querer", "Presente de subjuntivo", "nosotros"),
            "queramos"
        );
        assert_eq!(f("querer", "Futuro", "yo"), "querré");
        assert_eq!(f("saber", "Presente", "yo"), "sé");
        assert_eq!(f("saber", "Presente de subjuntivo", "yo"), "sepa");
        assert_eq!(f("venir", "Presente", "tú"), "vienes");
        assert_eq!(f("venir", "Futuro", "yo"), "vendré");
        assert_eq!(f("poner", "Formas no personales", "participio"), "puesto");
        assert_eq!(f("poner", "Imperativo", "tú"), "pon");
        assert_eq!(f("salir", "Presente", "yo"), "salgo");
        assert_eq!(f("salir", "Condicional", "yo"), "saldría");
        assert_eq!(f("dar", "Presente", "yo"), "doy");
        assert_eq!(f("dar", "Presente de subjuntivo", "él"), "dé");
        assert_eq!(f("ver", "Pretérito imperfecto", "yo"), "veía");
        assert_eq!(f("ver", "Presente de subjuntivo", "yo"), "vea");
        assert_eq!(f("ser", "Imperativo", "tú"), "sé");
        assert_eq!(f("ser", "Imperativo", "vosotros"), "sed");
        assert_eq!(f("ser", "Pretérito imperfecto", "nosotros"), "éramos");
        assert_eq!(f("oír", "Presente", "yo"), "oigo");
        assert_eq!(f("oír", "Presente", "tú"), "oyes");
        assert_eq!(f("oír", "Futuro", "yo"), "oiré");
        assert_eq!(f("oír", "Formas no personales", "gerundio"), "oyendo");
        assert_eq!(f("oír", "Formas no personales", "participio"), "oído");
        assert_eq!(f("oír", "Imperativo", "vosotros"), "oíd");
        assert_eq!(f("traer", "Pretérito indefinido", "yo"), "traje");
        assert_eq!(f("traer", "Presente de subjuntivo", "yo"), "traiga");
        assert_eq!(f("caer", "Pretérito indefinido", "él"), "cayó");
        assert_eq!(f("caer", "Formas no personales", "gerundio"), "cayendo");
        assert_eq!(f("conocer", "Presente", "yo"), "conozco");
        assert_eq!(
            f("conocer", "Presente de subjuntivo", "nosotros"),
            "conozcamos"
        );
        assert_eq!(f("conducir", "Pretérito indefinido", "ellos"), "condujeron");
        assert_eq!(
            f("conducir", "Presente de subjuntivo", "vosotros"),
            "conduzcáis"
        );
        assert_eq!(
            f("conocer", "Presente de subjuntivo", "vosotros"),
            "conozcáis"
        );
        assert_eq!(f("andar", "Pretérito indefinido", "yo"), "anduve");
    }

    #[test]
    fn diphtongues() {
        assert_eq!(
            tout("pensar", "Presente de indicativo"),
            ["pienso", "piensas", "piensa", "pensamos", "pensáis", "piensan"]
        );
        assert_eq!(
            tout("volver", "Presente de indicativo"),
            ["vuelvo", "vuelves", "vuelve", "volvemos", "volvéis", "vuelven"]
        );
        assert_eq!(f("volver", "Formas no personales", "participio"), "vuelto");
        assert_eq!(
            tout("jugar", "Presente de indicativo"),
            ["juego", "juegas", "juega", "jugamos", "jugáis", "juegan"]
        );
        assert_eq!(
            tout("jugar", "Presente de subjuntivo"),
            ["juegue", "juegues", "juegue", "juguemos", "juguéis", "jueguen"]
        );
        assert_eq!(f("jugar", "Pretérito indefinido", "yo"), "jugué");
        assert_eq!(
            tout("pedir", "Presente de indicativo"),
            ["pido", "pides", "pide", "pedimos", "pedís", "piden"]
        );
        assert_eq!(
            tout("pedir", "Pretérito indefinido"),
            [
                "pedí",
                "pediste",
                "pidió",
                "pedimos",
                "pedisteis",
                "pidieron"
            ]
        );
        assert_eq!(
            tout("pedir", "Presente de subjuntivo"),
            ["pida", "pidas", "pida", "pidamos", "pidáis", "pidan"]
        );
        assert_eq!(f("pedir", "Formas no personales", "gerundio"), "pidiendo");
        assert_eq!(
            tout("dormir", "Presente de subjuntivo"),
            ["duerma", "duermas", "duerma", "durmamos", "durmáis", "duerman"]
        );
        assert_eq!(f("dormir", "Pretérito indefinido", "ellos"), "durmieron");
        assert_eq!(f("dormir", "Formas no personales", "gerundio"), "durmiendo");
        assert_eq!(f("preferir", "Pretérito indefinido", "él"), "prefirió");
        assert_eq!(
            f("sentir", "Presente de subjuntivo", "nosotros"),
            "sintamos"
        );
        assert_eq!(
            tout("seguir", "Presente de indicativo"),
            ["sigo", "sigues", "sigue", "seguimos", "seguís", "siguen"]
        );
        assert_eq!(f("seguir", "Presente de subjuntivo", "nosotros"), "sigamos");
        assert_eq!(f("seguir", "Presente de subjuntivo", "vosotros"), "sigáis");
        assert_eq!(f("elegir", "Presente de subjuntivo", "vosotros"), "elijáis");
        assert_eq!(f("coger", "Presente de subjuntivo", "vosotros"), "cojáis");
        assert_eq!(f("seguir", "Pretérito indefinido", "él"), "siguió");
        assert_eq!(f("seguir", "Formas no personales", "gerundio"), "siguiendo");
        assert_eq!(f("elegir", "Presente", "yo"), "elijo");
        assert_eq!(f("morir", "Formas no personales", "participio"), "muerto");
        assert_eq!(f("pensar", "Imperativo", "tú"), "piensa");
        assert_eq!(f("pensar", "Imperativo", "vosotros"), "pensad");
    }

    #[test]
    fn orthographe() {
        assert_eq!(f("empezar", "Pretérito indefinido", "yo"), "empecé");
        assert_eq!(
            tout("empezar", "Presente de subjuntivo"),
            [
                "empiece",
                "empieces",
                "empiece",
                "empecemos",
                "empecéis",
                "empiecen"
            ]
        );
        assert_eq!(f("buscar", "Pretérito indefinido", "yo"), "busqué");
        assert_eq!(f("buscar", "Presente de subjuntivo", "yo"), "busque");
        assert_eq!(f("llegar", "Pretérito indefinido", "yo"), "llegué");
        assert_eq!(f("almorzar", "Presente", "yo"), "almuerzo");
        assert_eq!(f("almorzar", "Pretérito indefinido", "yo"), "almorcé");
        assert_eq!(f("coger", "Presente", "yo"), "cojo");
        assert_eq!(f("leer", "Pretérito indefinido", "él"), "leyó");
        assert_eq!(f("leer", "Pretérito indefinido", "tú"), "leíste");
        assert_eq!(f("leer", "Formas no personales", "participio"), "leído");
        assert_eq!(f("creer", "Pretérito indefinido", "ellos"), "creyeron");
        assert_eq!(
            tout("construir", "Presente de indicativo"),
            [
                "construyo",
                "construyes",
                "construye",
                "construimos",
                "construís",
                "construyen"
            ]
        );
        assert_eq!(f("construir", "Pretérito indefinido", "él"), "construyó");
        assert_eq!(
            f("construir", "Formas no personales", "participio"),
            "construido"
        );
        assert_eq!(
            tout("construir", "Presente de subjuntivo"),
            [
                "construya",
                "construyas",
                "construya",
                "construyamos",
                "construyáis",
                "construyan"
            ]
        );
    }

    #[test]
    fn derives_pronominaux_et_inconnus() {
        assert_eq!(f("mantener", "Presente", "yo"), "mantengo");
        assert_eq!(f("mantener", "Imperativo", "tú"), "mantén");
        assert_eq!(f("mantener", "Pretérito indefinido", "yo"), "mantuve");
        assert_eq!(
            f("componer", "Formas no personales", "participio"),
            "compuesto"
        );
        assert_eq!(f("deshacer", "Imperativo", "tú"), "deshaz");
        assert_eq!(
            f("devolver", "Formas no personales", "participio"),
            "devuelto"
        );
        assert_eq!(f("levantarse", "Presente", "yo"), "me levanto");
        assert_eq!(
            f("levantarse", "Pretérito perfecto compuesto", "nosotros"),
            "nos hemos levantado"
        );
        let c = conjuguer(Langue::Espagnol, "Charlar ").unwrap();
        assert!(c.notes.iter().any(|n| n == NOTE_REGULIER));
        assert_eq!(c.forme("Presente", "yo"), Some("charlo"));
        assert!(conjuguer(Langue::Espagnol, "predecir").is_none());
        assert!(conjuguer(Langue::Espagnol, "casa").is_none());
    }
}
