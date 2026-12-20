//! Anglais : present simple, present continuous, preterite, past continuous,
//! present perfect, past perfect, future (will). To be, to have et les modaux
//! sont traités à part ; les verbes à particule (« give up ») sont acceptés.

use super::{Conjugaison, Langue, Temps, NOTE_REGULIER};

const PRONOMS: [&str; 6] = ["I", "you", "he / she / it", "we", "you", "they"];
const BE_PRESENT: [&str; 6] = ["am", "are", "is", "are", "are", "are"];
const BE_PASSE: [&str; 6] = ["was", "were", "was", "were", "were", "were"];
const HAVE_PRESENT: [&str; 6] = ["have", "have", "has", "have", "have", "have"];

/// (base, prétérit, participe passé, traduction). Deux formes : « a / b ».
pub(super) const IRREGULIERS: &[(&str, &str, &str, &str)] = &[
    ("arise", "arose", "arisen", "survenir"),
    ("awake", "awoke", "awoken", "(se) réveiller"),
    ("babysit", "babysat", "babysat", "faire du baby-sitting"),
    ("be", "was / were", "been", "être"),
    ("bear", "bore", "borne", "supporter, porter"),
    ("beat", "beat", "beaten", "battre"),
    ("become", "became", "become", "devenir"),
    ("begin", "began", "begun", "commencer"),
    ("bend", "bent", "bent", "plier, (se) courber"),
    ("bet", "bet", "bet", "parier"),
    ("bid", "bid", "bid", "faire une offre (enchères)"),
    ("bind", "bound", "bound", "lier, relier"),
    ("bite", "bit", "bitten", "mordre"),
    ("bleed", "bled", "bled", "saigner"),
    ("blow", "blew", "blown", "souffler"),
    ("break", "broke", "broken", "casser"),
    ("breed", "bred", "bred", "élever (des animaux)"),
    ("bring", "brought", "brought", "apporter"),
    ("broadcast", "broadcast", "broadcast", "diffuser"),
    ("build", "built", "built", "construire"),
    ("burn", "burnt / burned", "burnt / burned", "brûler"),
    ("burst", "burst", "burst", "éclater"),
    ("buy", "bought", "bought", "acheter"),
    (
        "cast",
        "cast",
        "cast",
        "jeter, lancer ; distribuer (des rôles)",
    ),
    ("catch", "caught", "caught", "attraper"),
    ("choose", "chose", "chosen", "choisir"),
    ("cling", "clung", "clung", "s'accrocher"),
    ("come", "came", "come", "venir"),
    ("cost", "cost", "cost", "coûter"),
    ("creep", "crept", "crept", "ramper"),
    ("cut", "cut", "cut", "couper"),
    ("deal", "dealt", "dealt", "distribuer ; traiter (deal with)"),
    ("dig", "dug", "dug", "creuser"),
    ("do", "did", "done", "faire"),
    ("draw", "drew", "drawn", "dessiner ; tirer"),
    ("dream", "dreamt / dreamed", "dreamt / dreamed", "rêver"),
    ("drink", "drank", "drunk", "boire"),
    ("drive", "drove", "driven", "conduire"),
    ("dwell", "dwelt", "dwelt", "demeurer, habiter"),
    ("eat", "ate", "eaten", "manger"),
    ("fall", "fell", "fallen", "tomber"),
    ("feed", "fed", "fed", "nourrir"),
    ("feel", "felt", "felt", "(se) sentir, ressentir"),
    ("fight", "fought", "fought", "se battre"),
    ("find", "found", "found", "trouver"),
    ("flee", "fled", "fled", "fuir"),
    ("fling", "flung", "flung", "lancer violemment"),
    ("fly", "flew", "flown", "voler (dans les airs)"),
    ("forbid", "forbade", "forbidden", "interdire"),
    ("forecast", "forecast", "forecast", "prévoir"),
    ("foresee", "foresaw", "foreseen", "prévoir"),
    ("forget", "forgot", "forgotten", "oublier"),
    ("forgive", "forgave", "forgiven", "pardonner"),
    ("freeze", "froze", "frozen", "geler"),
    ("get", "got", "got / gotten", "obtenir, devenir"),
    ("give", "gave", "given", "donner"),
    ("go", "went", "gone", "aller"),
    ("grind", "ground", "ground", "moudre"),
    ("grow", "grew", "grown", "grandir, pousser, cultiver"),
    ("hang", "hung", "hung", "accrocher, suspendre"),
    ("have", "had", "had", "avoir"),
    ("hear", "heard", "heard", "entendre"),
    ("hide", "hid", "hidden", "(se) cacher"),
    ("hit", "hit", "hit", "frapper"),
    ("hold", "held", "held", "tenir"),
    ("hurt", "hurt", "hurt", "blesser, faire mal"),
    ("keep", "kept", "kept", "garder"),
    ("kneel", "knelt", "knelt", "s'agenouiller"),
    ("know", "knew", "known", "savoir, connaître"),
    ("lay", "laid", "laid", "poser ; mettre (la table)"),
    ("lead", "led", "led", "mener, conduire"),
    (
        "lean",
        "leant / leaned",
        "leant / leaned",
        "(s')appuyer, (se) pencher",
    ),
    ("leap", "leapt / leaped", "leapt / leaped", "sauter, bondir"),
    ("learn", "learnt / learned", "learnt / learned", "apprendre"),
    ("leave", "left", "left", "partir, quitter, laisser"),
    ("lend", "lent", "lent", "prêter"),
    ("let", "let", "let", "laisser, permettre"),
    ("lie", "lay", "lain", "être allongé"),
    ("light", "lit", "lit", "allumer"),
    ("lose", "lost", "lost", "perdre"),
    ("make", "made", "made", "fabriquer, faire"),
    ("mean", "meant", "meant", "signifier, vouloir dire"),
    ("meet", "met", "met", "rencontrer"),
    (
        "misunderstand",
        "misunderstood",
        "misunderstood",
        "mal comprendre",
    ),
    ("mistake", "mistook", "mistaken", "se tromper, confondre"),
    ("mow", "mowed", "mown / mowed", "tondre"),
    ("overcome", "overcame", "overcome", "surmonter"),
    (
        "oversleep",
        "overslept",
        "overslept",
        "ne pas se réveiller à temps",
    ),
    ("overtake", "overtook", "overtaken", "dépasser, doubler"),
    ("pay", "paid", "paid", "payer"),
    ("put", "put", "put", "mettre, poser"),
    ("quit", "quit", "quit", "quitter, arrêter"),
    ("read", "read", "read", "lire"),
    ("rewrite", "rewrote", "rewritten", "réécrire"),
    ("rid", "rid", "rid", "débarrasser"),
    ("ride", "rode", "ridden", "aller (à vélo, à cheval)"),
    ("ring", "rang", "rung", "sonner"),
    ("rise", "rose", "risen", "se lever, monter"),
    ("run", "ran", "run", "courir"),
    ("saw", "sawed", "sawn / sawed", "scier"),
    ("say", "said", "said", "dire"),
    ("see", "saw", "seen", "voir"),
    ("seek", "sought", "sought", "chercher"),
    ("sell", "sold", "sold", "vendre"),
    ("send", "sent", "sent", "envoyer"),
    ("set", "set", "set", "fixer, placer, régler"),
    ("sew", "sewed", "sewn / sewed", "coudre"),
    ("shake", "shook", "shaken", "secouer"),
    (
        "shed",
        "shed",
        "shed",
        "perdre (ses feuilles), verser (des larmes)",
    ),
    ("shine", "shone", "shone", "briller"),
    ("shoot", "shot", "shot", "tirer (avec une arme)"),
    ("show", "showed", "shown", "montrer"),
    ("shrink", "shrank", "shrunk", "rétrécir"),
    ("shut", "shut", "shut", "fermer"),
    ("sing", "sang", "sung", "chanter"),
    ("sink", "sank", "sunk", "couler, sombrer"),
    ("sit", "sat", "sat", "être assis, s'asseoir"),
    ("sleep", "slept", "slept", "dormir"),
    ("slide", "slid", "slid", "glisser"),
    ("sling", "slung", "slung", "lancer"),
    ("slit", "slit", "slit", "fendre"),
    (
        "smell",
        "smelt / smelled",
        "smelt / smelled",
        "sentir (une odeur)",
    ),
    ("sow", "sowed", "sown / sowed", "semer"),
    ("speak", "spoke", "spoken", "parler"),
    ("speed", "sped", "sped", "aller vite"),
    ("spell", "spelt / spelled", "spelt / spelled", "épeler"),
    ("spend", "spent", "spent", "dépenser ; passer (du temps)"),
    ("spill", "spilt / spilled", "spilt / spilled", "renverser"),
    ("spin", "spun", "spun", "tourner, filer"),
    ("spit", "spat", "spat", "cracher"),
    ("split", "split", "split", "fendre, diviser"),
    (
        "spoil",
        "spoilt / spoiled",
        "spoilt / spoiled",
        "gâcher, gâter",
    ),
    ("spread", "spread", "spread", "répandre, étaler"),
    ("spring", "sprang", "sprung", "bondir, jaillir"),
    ("stand", "stood", "stood", "être debout"),
    ("steal", "stole", "stolen", "voler, dérober"),
    ("stick", "stuck", "stuck", "coller"),
    ("sting", "stung", "stung", "piquer"),
    ("stink", "stank", "stunk", "puer"),
    ("stride", "strode", "stridden", "marcher à grands pas"),
    ("strike", "struck", "struck", "frapper"),
    ("string", "strung", "strung", "enfiler"),
    ("strive", "strove", "striven", "s'efforcer"),
    ("swear", "swore", "sworn", "jurer"),
    ("sweep", "swept", "swept", "balayer"),
    ("swell", "swelled", "swollen", "gonfler, enfler"),
    ("swim", "swam", "swum", "nager"),
    ("swing", "swung", "swung", "(se) balancer"),
    ("take", "took", "taken", "prendre"),
    ("teach", "taught", "taught", "enseigner"),
    ("tear", "tore", "torn", "déchirer"),
    ("tell", "told", "told", "dire, raconter"),
    ("think", "thought", "thought", "penser"),
    ("throw", "threw", "thrown", "lancer, jeter"),
    ("thrust", "thrust", "thrust", "pousser brusquement"),
    ("tread", "trod", "trodden", "marcher sur, fouler"),
    ("understand", "understood", "understood", "comprendre"),
    ("undertake", "undertook", "undertaken", "entreprendre"),
    ("upset", "upset", "upset", "contrarier, bouleverser"),
    ("wake", "woke", "woken", "(se) réveiller"),
    ("wear", "wore", "worn", "porter (un vêtement)"),
    ("weave", "wove", "woven", "tisser"),
    ("weep", "wept", "wept", "pleurer"),
    ("wet", "wet", "wet", "mouiller"),
    ("win", "won", "won", "gagner"),
    ("wind", "wound", "wound", "enrouler, remonter"),
    ("withdraw", "withdrew", "withdrawn", "retirer"),
    ("withhold", "withheld", "withheld", "retenir, refuser"),
    ("wring", "wrung", "wrung", "tordre, essorer"),
    ("write", "wrote", "written", "écrire"),
];

/// Verbes réguliers courants, pour la traduction.
const REGULIERS_FR: &[(&str, &str)] = &[
    ("add", "ajouter"),
    ("admit", "admettre"),
    ("agree", "être d'accord"),
    ("answer", "répondre"),
    ("arrive", "arriver"),
    ("ask", "demander"),
    ("borrow", "emprunter"),
    ("call", "appeler"),
    ("carry", "porter"),
    ("change", "changer"),
    ("chat", "bavarder"),
    ("clean", "nettoyer"),
    ("close", "fermer"),
    ("cook", "cuisiner"),
    ("cry", "pleurer, crier"),
    ("dance", "danser"),
    ("decide", "décider"),
    ("die", "mourir"),
    ("enjoy", "apprécier, aimer"),
    ("explain", "expliquer"),
    ("finish", "finir"),
    ("fix", "réparer"),
    ("happen", "arriver, se produire"),
    ("hate", "détester"),
    ("help", "aider"),
    ("hope", "espérer"),
    ("hurry", "se dépêcher"),
    ("jump", "sauter"),
    ("kiss", "embrasser"),
    ("laugh", "rire"),
    ("like", "aimer"),
    ("listen", "écouter"),
    ("live", "vivre, habiter"),
    ("look", "regarder"),
    ("love", "aimer, adorer"),
    ("miss", "manquer, rater"),
    ("move", "bouger, déménager"),
    ("need", "avoir besoin de"),
    ("open", "ouvrir"),
    ("panic", "paniquer"),
    ("plan", "prévoir, planifier"),
    ("play", "jouer"),
    ("prefer", "préférer"),
    ("pull", "tirer"),
    ("push", "pousser"),
    ("rain", "pleuvoir"),
    ("remember", "se souvenir"),
    ("rob", "cambrioler, voler"),
    ("shop", "faire les courses"),
    ("smile", "sourire"),
    ("snow", "neiger"),
    ("start", "commencer"),
    ("stay", "rester"),
    ("stop", "arrêter"),
    ("study", "étudier"),
    ("talk", "parler"),
    ("travel", "voyager"),
    ("try", "essayer"),
    ("use", "utiliser"),
    ("visit", "visiter, rendre visite"),
    ("wait", "attendre"),
    ("walk", "marcher"),
    ("want", "vouloir"),
    ("wash", "laver"),
    ("watch", "regarder"),
    ("work", "travailler"),
    ("worry", "s'inquiéter"),
];

/// Verbes de plusieurs syllabes qui doublent leur consonne finale (accent sur
/// la dernière syllabe, ou -l en anglais britannique).
const DOUBLEMENT: &[&str] = &[
    "admit", "commit", "permit", "omit", "submit", "emit", "transmit", "prefer", "refer", "confer",
    "defer", "infer", "occur", "recur", "incur", "regret", "control", "patrol", "equip", "begin",
    "forget", "upset", "forbid", "babysit", "compel", "expel", "propel", "rebel", "excel",
    "travel", "cancel", "label", "level", "model", "quarrel", "signal", "marvel", "total", "dial",
    "fuel",
];
/// -l doublé en anglais britannique seulement (travelled / US traveled).
const DOUBLEMENT_L_BRITANNIQUE: &[&str] = &[
    "travel", "cancel", "label", "level", "model", "quarrel", "signal", "marvel", "total", "dial",
    "fuel",
];
/// -c → -ck devant -ed et -ing.
const EN_CK: &[&str] = &["panic", "picnic", "mimic", "traffic"];

/// (modal, négation, traduction, substituts (contexte, forme))
const MODAUX: &[(&str, &str, &str, &[(&str, &str)])] = &[
    (
        "can",
        "cannot / can't",
        "pouvoir (capacité, permission)",
        &[
            ("passé", "could / was able to"),
            ("futur", "will be able to"),
            ("present perfect", "have been able to"),
        ],
    ),
    ("could", "could not / couldn't", "pouvait, pourrait", &[]),
    (
        "may",
        "may not",
        "pouvoir (permission, éventualité)",
        &[
            ("passé (permission)", "was allowed to"),
            ("futur (permission)", "will be allowed to"),
        ],
    ),
    (
        "might",
        "might not / mightn't",
        "pourrait (éventualité)",
        &[],
    ),
    (
        "must",
        "must not / mustn't",
        "devoir (obligation, déduction)",
        &[
            ("présent", "have to / has to"),
            ("passé", "had to"),
            ("futur", "will have to"),
        ],
    ),
    (
        "shall",
        "shall not / shan't",
        "futur (1re personne), proposition (Shall we…?)",
        &[],
    ),
    ("should", "should not / shouldn't", "devrait (conseil)", &[]),
    ("will", "will not / won't", "futur", &[]),
    (
        "would",
        "would not / wouldn't",
        "conditionnel (would like : aimerait)",
        &[],
    ),
    (
        "ought to",
        "ought not to",
        "devrait (obligation morale)",
        &[],
    ),
];

fn voyelle(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

fn groupes_voyelles(m: &[char]) -> usize {
    let mut n = 0;
    let mut dans = false;
    for (i, &c) in m.iter().enumerate() {
        let v = voyelle(c) && !(c == 'u' && i > 0 && m[i - 1] == 'q');
        if v && !dans {
            n += 1;
        }
        dans = v;
    }
    n
}

/// Faut-il doubler la consonne finale (swim → swimming, stop → stopped) ?
pub(crate) fn redouble(b: &str) -> bool {
    if DOUBLEMENT.contains(&b) {
        return true;
    }
    let m: Vec<char> = b.chars().collect();
    let n = m.len();
    if n < 3 {
        return false;
    }
    let (c0, v, c) = (m[n - 3], m[n - 2], m[n - 1]);
    let c0_consonne = !voyelle(c0) || (c0 == 'u' && n >= 4 && m[n - 4] == 'q');
    !voyelle(c)
        && !matches!(c, 'w' | 'x' | 'y')
        && voyelle(v)
        && c0_consonne
        && groupes_voyelles(&m) == 1
}

fn derniere(b: &str) -> char {
    b.chars().last().unwrap_or(' ')
}

fn avant_derniere(b: &str) -> char {
    b.chars().rev().nth(1).unwrap_or(' ')
}

/// Forme en -ing : making, swimming, lying, seeing.
pub(crate) fn forme_ing(b: &str) -> String {
    if b == "be" {
        return "being".into();
    }
    if let Some(r) = b.strip_suffix("ie") {
        return format!("{r}ying");
    }
    if EN_CK.contains(&b) {
        return format!("{b}king");
    }
    if b.len() > 2
        && b.ends_with('e')
        && !b.ends_with("ee")
        && !b.ends_with("oe")
        && !b.ends_with("ye")
    {
        return format!("{}ing", &b[..b.len() - 1]);
    }
    if redouble(b) {
        return format!("{b}{}ing", derniere(b));
    }
    format!("{b}ing")
}

/// 3e personne du singulier du présent : plays, watches, goes, studies.
pub(crate) fn troisieme_personne(b: &str) -> String {
    if b == "have" {
        return "has".into();
    }
    if b.ends_with(['s', 'x', 'z']) || b.ends_with("ch") || b.ends_with("sh") {
        return format!("{b}es");
    }
    if b.ends_with('o') && !voyelle(avant_derniere(b)) {
        return format!("{b}es");
    }
    if b.ends_with('y') && !voyelle(avant_derniere(b)) {
        return format!("{}ies", &b[..b.len() - 1]);
    }
    format!("{b}s")
}

/// Prétérit et participe des verbes réguliers : liked, studied, stopped, played.
pub(crate) fn preterit_regulier(b: &str) -> String {
    if b.ends_with('e') {
        return format!("{b}d");
    }
    if b.ends_with('y') && !voyelle(avant_derniere(b)) {
        return format!("{}ied", &b[..b.len() - 1]);
    }
    if EN_CK.contains(&b) {
        return format!("{b}ked");
    }
    if redouble(b) {
        return format!("{b}{}ed", derniere(b));
    }
    format!("{b}ed")
}

fn premiere_variante(s: &str) -> &str {
    s.split(" / ").next().unwrap_or(s).trim()
}

pub(super) fn conjuguer(entree: &str) -> Option<Conjugaison> {
    let v = entree.strip_prefix("to ").unwrap_or(entree).trim();
    if v.is_empty()
        || !v
            .chars()
            .all(|c| c.is_ascii_alphabetic() || c == ' ' || c == '-')
    {
        return None;
    }
    if let Some(m) = MODAUX.iter().find(|m| m.0 == v) {
        return Some(modal(m));
    }
    let (base, particule) = v.split_once(' ').unwrap_or((v, ""));
    if base.len() < 2 {
        return None;
    }
    let avec = |f: String| {
        if particule.is_empty() {
            f
        } else {
            format!("{f} {particule}")
        }
    };
    let irr = IRREGULIERS.iter().find(|e| e.0 == base);
    let mut notes = Vec::new();

    let (preterit, participe, groupe, traduction) = match irr {
        Some(&(_, p, pp, fr)) => {
            notes.push(format!("Verbe irrégulier : {base} – {p} – {pp}."));
            if p.contains(" / ") || pp.contains(" / ") {
                if base == "get" {
                    notes.push("Participe passé : got en anglais britannique, gotten en anglais américain.".into());
                } else {
                    notes.push(
                        "Deux formes admises ; la forme régulière en -ed est la plus courante en anglais américain."
                            .into(),
                    );
                }
            }
            (
                premiere_variante(p).to_string(),
                premiere_variante(pp).to_string(),
                "verbe irrégulier",
                Some(fr),
            )
        }
        None => {
            let p = preterit_regulier(base);
            let fr = REGULIERS_FR.iter().find(|e| e.0 == base).map(|e| e.1);
            if fr.is_none() {
                notes.push(NOTE_REGULIER.into());
            }
            (p.clone(), p, "verbe régulier", fr)
        }
    };
    let groupe = match base {
        "be" | "have" => "auxiliaire (irrégulier)",
        _ => groupe,
    };
    match base {
        "lie" => notes
            .push("Attention : lie au sens de « mentir » est régulier : lie – lied – lied.".into()),
        "hang" => {
            notes.push("Au sens de « pendre (exécuter) », hang est régulier : hanged.".into())
        }
        "have" => notes.push(
            "En anglais britannique, have got exprime souvent la possession : I've got a dog."
                .into(),
        ),
        "be" => notes.push("Formes contractées : I'm, you're, he's, we're, they're.".into()),
        _ => {}
    }

    // Règles d'orthographe expliquées.
    let s3 = troisieme_personne(base);
    let ing = forme_ing(base);
    if base != "have" && base != "be" {
        if s3.ends_with("ies") {
            notes.push("3e personne : consonne + y → -ies (she studies).".into());
        } else if s3.ends_with("es") && !base.ends_with('e') {
            notes.push(
                "3e personne : -es après s, x, z, ch, sh et o (he goes, she watches).".into(),
            );
        }
    }
    if base.ends_with("ie") {
        notes.push("-ie devient -ying (lie → lying).".into());
    } else if ing.len() == base.len() + 3 - 1 && base.ends_with('e') && base != "be" {
        notes.push("Le e muet tombe devant -ing (make → making).".into());
    } else if redouble(base) && !EN_CK.contains(&base) {
        notes.push(format!("Consonne finale doublée : {ing}."));
        if DOUBLEMENT_L_BRITANNIQUE.contains(&base) {
            notes.push(format!(
                "Doublement du l britannique ; en anglais américain : {base}ing, {base}ed."
            ));
        }
    }

    let present: Vec<String> = match base {
        "be" => BE_PRESENT.iter().map(|s| s.to_string()).collect(),
        _ => (0..6)
            .map(|i| if i == 2 { s3.clone() } else { base.to_string() })
            .collect(),
    };
    let preterit_formes: Vec<String> = match base {
        "be" => BE_PASSE.iter().map(|s| s.to_string()).collect(),
        _ => vec![preterit.clone(); 6],
    };

    let temps = vec![
        Temps::depuis("Present simple", &PRONOMS, present.into_iter().map(&avec)),
        Temps::depuis(
            "Present continuous",
            &PRONOMS,
            BE_PRESENT.iter().map(|a| avec(format!("{a} {ing}"))),
        ),
        Temps::depuis(
            "Preterite (simple past)",
            &PRONOMS,
            preterit_formes.into_iter().map(&avec),
        ),
        Temps::depuis(
            "Past continuous",
            &PRONOMS,
            BE_PASSE.iter().map(|a| avec(format!("{a} {ing}"))),
        ),
        Temps::depuis(
            "Present perfect",
            &PRONOMS,
            HAVE_PRESENT
                .iter()
                .map(|a| avec(format!("{a} {participe}"))),
        ),
        Temps::depuis(
            "Past perfect",
            &PRONOMS,
            (0..6).map(|_| avec(format!("had {participe}"))),
        ),
        Temps::depuis(
            "Future (will)",
            &PRONOMS,
            (0..6).map(|_| avec(format!("will {base}"))),
        ),
    ];
    let infinitif = if particule.is_empty() {
        base.to_string()
    } else {
        format!("{base} {particule}")
    };
    if !particule.is_empty() {
        notes.push(format!(
            "Verbe à particule : seul « {base} » se conjugue, « {particule} » reste invariable."
        ));
    }
    Some(Conjugaison {
        infinitif,
        langue: Langue::Anglais,
        groupe: groupe.to_string(),
        traduction_fr: traduction.map(|t| t.to_string()),
        temps,
        notes,
    })
}

fn modal(m: &(&str, &str, &str, &[(&str, &str)])) -> Conjugaison {
    let (mot, neg, fr, subst) = *m;
    let mut temps = vec![
        Temps::depuis("Present (forme unique)", &PRONOMS, vec![mot; 6]),
        Temps::depuis("Negative", &PRONOMS, vec![neg; 6]),
    ];
    if !subst.is_empty() {
        let etiquettes: Vec<&str> = subst.iter().map(|s| s.0).collect();
        temps.push(Temps::depuis(
            "Substituts",
            &etiquettes,
            subst.iter().map(|s| s.1),
        ));
    }
    let mut notes = vec![
        "Verbe modal : même forme à toutes les personnes (he can), suivi de la base verbale sans to (I can swim)."
            .to_string(),
        "Pas de do / does à la négation ni à l'interrogation : I can't swim, Can you swim?".to_string(),
    ];
    if mot == "must" {
        notes.push("mustn't = interdiction ; don't have to = absence d'obligation.".into());
    }
    if mot == "ought to" {
        notes.push("Exception : ought est suivi de to (You ought to rest).".into());
    }
    Conjugaison {
        infinitif: mot.to_string(),
        langue: Langue::Anglais,
        groupe: "verbe modal".into(),
        traduction_fr: Some(fr.to_string()),
        temps,
        notes,
    }
}

#[cfg(test)]
pub(super) fn tous() -> Vec<String> {
    IRREGULIERS
        .iter()
        .map(|e| e.0)
        .chain(REGULIERS_FR.iter().map(|e| e.0))
        .chain(MODAUX.iter().map(|m| m.0))
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{conjuguer, verbes_irreguliers_anglais, Langue};
    use super::*;

    fn f(v: &str, t: &str, p: &str) -> String {
        conjuguer(Langue::Anglais, v)
            .unwrap()
            .forme(t, p)
            .unwrap()
            .to_string()
    }

    #[test]
    fn troisieme_personne_regles() {
        assert_eq!(troisieme_personne("play"), "plays");
        assert_eq!(troisieme_personne("study"), "studies");
        assert_eq!(troisieme_personne("watch"), "watches");
        assert_eq!(troisieme_personne("wash"), "washes");
        assert_eq!(troisieme_personne("fix"), "fixes");
        assert_eq!(troisieme_personne("go"), "goes");
        assert_eq!(troisieme_personne("do"), "does");
        assert_eq!(troisieme_personne("say"), "says");
        assert_eq!(f("study", "Present simple", "she"), "studies");
        assert_eq!(f("have", "Present simple", "he"), "has");
        assert_eq!(f("be", "Present simple", "I"), "am");
        assert_eq!(f("be", "Present simple", "it"), "is");
    }

    #[test]
    fn ing_regles() {
        assert_eq!(forme_ing("swim"), "swimming");
        assert_eq!(forme_ing("run"), "running");
        assert_eq!(forme_ing("stop"), "stopping");
        assert_eq!(forme_ing("make"), "making");
        assert_eq!(forme_ing("write"), "writing");
        assert_eq!(forme_ing("lie"), "lying");
        assert_eq!(forme_ing("die"), "dying");
        assert_eq!(forme_ing("see"), "seeing");
        assert_eq!(forme_ing("agree"), "agreeing");
        assert_eq!(forme_ing("play"), "playing");
        assert_eq!(forme_ing("visit"), "visiting");
        assert_eq!(forme_ing("open"), "opening");
        assert_eq!(forme_ing("begin"), "beginning");
        assert_eq!(forme_ing("quit"), "quitting");
        assert_eq!(forme_ing("fix"), "fixing");
        assert_eq!(forme_ing("eat"), "eating");
        assert_eq!(forme_ing("panic"), "panicking");
        assert_eq!(forme_ing("be"), "being");
        assert_eq!(forme_ing("babysit"), "babysitting");
        assert_eq!(f("swim", "Present continuous", "we"), "are swimming");
        assert_eq!(f("swim", "Present continuous", "I"), "am swimming");
    }

    #[test]
    fn preterit_regulier_regles() {
        assert_eq!(preterit_regulier("play"), "played");
        assert_eq!(preterit_regulier("study"), "studied");
        assert_eq!(preterit_regulier("like"), "liked");
        assert_eq!(preterit_regulier("stop"), "stopped");
        assert_eq!(preterit_regulier("plan"), "planned");
        assert_eq!(preterit_regulier("prefer"), "preferred");
        assert_eq!(preterit_regulier("visit"), "visited");
        assert_eq!(preterit_regulier("rain"), "rained");
        assert_eq!(preterit_regulier("travel"), "travelled");
        assert_eq!(preterit_regulier("agree"), "agreed");
        assert_eq!(preterit_regulier("die"), "died");
    }

    #[test]
    fn irreguliers() {
        assert_eq!(f("go", "Preterite", "I"), "went");
        assert_eq!(f("go", "Present perfect", "he"), "has gone");
        assert_eq!(f("go", "Past perfect", "they"), "had gone");
        assert_eq!(f("go", "Future", "she"), "will go");
        assert_eq!(f("be", "Preterite", "we"), "were");
        assert_eq!(f("be", "Preterite", "he"), "was");
        assert_eq!(f("be", "Present perfect", "she"), "has been");
        assert_eq!(f("write", "Present perfect", "I"), "have written");
        assert_eq!(f("burn", "Preterite", "I"), "burnt");
        assert_eq!(f("get", "Present perfect", "we"), "have got");
        assert_eq!(f("swim", "Preterite", "I"), "swam");
        assert_eq!(f("give up", "Preterite", "they"), "gave up");
        assert_eq!(f("give up", "Present perfect", "he"), "has given up");
        assert_eq!(f("study", "Preterite", "you"), "studied");
        assert_eq!(f("be", "Past continuous", "they"), "were being");
    }

    #[test]
    fn tableau_irreguliers() {
        let t = verbes_irreguliers_anglais();
        assert!(t.len() >= 150, "{} verbes", t.len());
        let mut vus = std::collections::HashSet::new();
        for e in t {
            assert!(vus.insert(e.0), "doublon {}", e.0);
            assert!(!e.3.is_empty());
        }
        assert!(t.iter().any(|e| *e == ("go", "went", "gone", "aller")));
        assert!(t.iter().any(|e| e.0 == "teach" && e.1 == "taught"));
    }

    #[test]
    fn modaux() {
        let c = conjuguer(Langue::Anglais, "can").unwrap();
        assert_eq!(c.groupe, "verbe modal");
        assert_eq!(c.forme("Present", "he"), Some("can"));
        assert_eq!(c.forme("Negative", "I"), Some("cannot / can't"));
        assert_eq!(c.forme("Substituts", "futur"), Some("will be able to"));
        assert_eq!(f("must", "Substituts", "passé"), "had to");
        assert!(conjuguer(Langue::Anglais, "ought to").is_some());
    }

    #[test]
    fn inconnu_regulier() {
        let c = conjuguer(Langue::Anglais, "zoom").unwrap();
        assert!(c.notes.iter().any(|n| n == NOTE_REGULIER));
        assert_eq!(c.forme("Preterite", "I"), Some("zoomed"));
        assert!(conjuguer(Langue::Anglais, "é").is_none());
    }
}
