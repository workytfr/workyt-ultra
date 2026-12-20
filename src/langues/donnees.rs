//! Données fixes : claviers de caractères spéciaux et faux amis.

use super::Langue;

const CLAVIER_ANGLAIS: &[(&str, &str)] = &[
    ("ə", "schwa, voyelle neutre : about /əˈbaʊt/"),
    ("æ", "a ouvert : cat /kæt/"),
    ("ʌ", "a bref : cup /kʌp/"),
    ("ɑː", "a long : car /kɑː/"),
    ("ɒ", "o bref : hot /hɒt/"),
    ("ɔː", "o long : door /dɔː/"),
    ("ɜː", "e long : bird /bɜːd/"),
    ("ɪ", "i bref : sit /sɪt/"),
    ("iː", "i long : see /siː/"),
    ("ʊ", "ou bref : book /bʊk/"),
    ("uː", "ou long : food /fuːd/"),
    ("eɪ", "diphtongue : day /deɪ/"),
    ("aɪ", "diphtongue : my /maɪ/"),
    ("ɔɪ", "diphtongue : boy /bɔɪ/"),
    ("əʊ", "diphtongue : go /ɡəʊ/"),
    ("aʊ", "diphtongue : now /naʊ/"),
    ("ɪə", "diphtongue : near /nɪə/"),
    ("eə", "diphtongue : hair /heə/"),
    ("θ", "th sourd : think /θɪŋk/"),
    ("ð", "th sonore : this /ðɪs/"),
    ("ʃ", "ch : she /ʃiː/"),
    ("ʒ", "j : measure /ˈmeʒə/"),
    ("tʃ", "tch : church /tʃɜːtʃ/"),
    ("dʒ", "dj : judge /dʒʌdʒ/"),
    ("ŋ", "ng : sing /sɪŋ/"),
    ("j", "y : yes /jes/"),
    (
        "ˈ",
        "accent principal, avant la syllabe accentuée : water /ˈwɔːtə/",
    ),
    ("ˌ", "accent secondaire : understand /ˌʌndəˈstænd/"),
    ("ː", "voyelle longue : see /siː/"),
];

const CLAVIER_ESPAGNOL: &[(&str, &str)] = &[
    ("á", "a accent aigu : está"),
    ("é", "e accent aigu : café"),
    ("í", "i accent aigu : aquí"),
    ("ó", "o accent aigu : canción"),
    ("ú", "u accent aigu : último"),
    ("ñ", "eñe : año, España"),
    ("ü", "u tréma, le u se prononce : pingüino"),
    ("¿", "point d'interrogation ouvrant : ¿Qué tal?"),
    ("¡", "point d'exclamation ouvrant : ¡Hola!"),
    ("Á", "A accent aigu majuscule"),
    ("É", "E accent aigu majuscule"),
    ("Í", "I accent aigu majuscule"),
    ("Ó", "O accent aigu majuscule"),
    ("Ú", "U accent aigu majuscule"),
    ("Ñ", "Eñe majuscule"),
    ("Ü", "U tréma majuscule"),
];

const CLAVIER_ALLEMAND: &[(&str, &str)] = &[
    ("ä", "a Umlaut : Mädchen"),
    ("ö", "o Umlaut : schön"),
    ("ü", "u Umlaut : über"),
    ("ß", "Eszett (s dur) : Straße"),
    ("Ä", "A Umlaut majuscule : Ärger"),
    ("Ö", "O Umlaut majuscule : Österreich"),
    ("Ü", "U Umlaut majuscule : Übung"),
    ("ẞ", "Eszett majuscule (rare, textes en capitales)"),
    ("„", "guillemet ouvrant allemand : „Hallo“"),
    ("“", "guillemet fermant allemand"),
];

const CLAVIER_ITALIEN: &[(&str, &str)] = &[
    ("à", "a accent grave : città"),
    ("è", "e accent grave : è (il est), caffè"),
    ("é", "e accent aigu : perché"),
    ("ì", "i accent grave : così"),
    ("ò", "o accent grave : però"),
    ("ù", "u accent grave : più"),
    ("È", "E accent grave majuscule : È vero"),
    ("À", "A accent grave majuscule"),
];

const CLAVIER_FRANCAIS: &[(&str, &str)] = &[
    ("é", "e accent aigu : été"),
    ("è", "e accent grave : père"),
    ("ê", "e accent circonflexe : fête"),
    ("ë", "e tréma : Noël"),
    ("à", "a accent grave : à, déjà"),
    ("â", "a accent circonflexe : château"),
    ("ç", "c cédille : garçon"),
    ("î", "i accent circonflexe : île"),
    ("ï", "i tréma : maïs"),
    ("ô", "o accent circonflexe : hôpital"),
    ("û", "u accent circonflexe : sûr"),
    ("ù", "u accent grave : où"),
    ("œ", "e dans l'o : cœur, sœur"),
    ("æ", "e dans l'a : ex æquo"),
    ("«", "guillemet ouvrant (suivi d'une espace insécable)"),
    ("»", "guillemet fermant (précédé d'une espace insécable)"),
    ("É", "E accent aigu majuscule : États-Unis"),
    ("È", "E accent grave majuscule"),
    ("Ç", "C cédille majuscule : Ça"),
    ("À", "A accent grave majuscule : À bientôt"),
    ("Œ", "OE majuscule : Œuvre"),
];

/// Arabe : l'alphabet dans l'ordre, les lettres à hamza, les voyelles (harakat, posées sur un
/// cercle pointillé pour se voir) et la ponctuation arabe.
const CLAVIER_ARABE: &[(&str, &str)] = &[
    ("ا", "alif · a long"),
    ("ب", "bā' · b"),
    ("ت", "tā' · t"),
    ("ث", "thā' · th anglais de « think »"),
    ("ج", "jīm · dj"),
    ("ح", "ḥā' · h soufflé"),
    ("خ", "khā' · j espagnol, r raclé"),
    ("د", "dāl · d"),
    ("ذ", "dhāl · th anglais de « this »"),
    ("ر", "rā' · r roulé"),
    ("ز", "zāy · z"),
    ("س", "sīn · s"),
    ("ش", "shīn · ch"),
    ("ص", "ṣād · s emphatique"),
    ("ض", "ḍād · d emphatique"),
    ("ط", "ṭā' · t emphatique"),
    ("ظ", "ẓā' · dh emphatique"),
    ("ع", "ʿayn · son de gorge"),
    ("غ", "ghayn · r grasseyé"),
    ("ف", "fā' · f"),
    ("ق", "qāf · k du fond de la gorge"),
    ("ك", "kāf · k"),
    ("ل", "lām · l"),
    ("م", "mīm · m"),
    ("ن", "nūn · n"),
    ("ه", "hā' · h expiré"),
    ("و", "wāw · w, ou long"),
    ("ي", "yā' · y, i long"),
    ("ء", "hamza · coup de glotte"),
    ("أ", "alif hamza dessus"),
    ("إ", "alif hamza dessous"),
    ("آ", "alif madda · ā"),
    ("ؤ", "hamza sur wāw"),
    ("ئ", "hamza sur yā'"),
    ("ة", "tā' marbūṭa · fin de mot féminin"),
    ("ى", "alif maqṣūra · a final"),
    ("\u{064E}", "fatḥa · voyelle a"),
    ("\u{064F}", "ḍamma · voyelle ou"),
    ("\u{0650}", "kasra · voyelle i"),
    ("\u{0652}", "sukūn · pas de voyelle"),
    ("\u{0651}", "shadda · lettre doublée"),
    ("\u{064B}", "tanwīn fatḥ · -an"),
    ("\u{064C}", "tanwīn ḍamm · -un"),
    ("\u{064D}", "tanwīn kasr · -in"),
    ("،", "virgule arabe"),
    ("؟", "point d'interrogation arabe"),
    ("؛", "point-virgule arabe"),
];

/// Caractères spéciaux d'une langue : (caractère à insérer, info-bulle).
pub fn clavier(l: Langue) -> &'static [(&'static str, &'static str)] {
    match l {
        Langue::Anglais => CLAVIER_ANGLAIS,
        Langue::Espagnol => CLAVIER_ESPAGNOL,
        Langue::Allemand => CLAVIER_ALLEMAND,
        Langue::Italien => CLAVIER_ITALIEN,
        Langue::Francais => CLAVIER_FRANCAIS,
        Langue::Arabe => CLAVIER_ARABE,
    }
}

/// (mot, sens réel, piège : ce qu'on croit qu'il veut dire → le bon mot)
const FAUX_AMIS_ANGLAIS: &[(&str, &str, &str)] = &[
    (
        "actually",
        "en fait, en réalité",
        "actuellement = currently, nowadays",
    ),
    (
        "eventually",
        "finalement, à la longue",
        "éventuellement = possibly",
    ),
    ("library", "bibliothèque", "librairie = bookshop"),
    ("sensible", "raisonnable, sensé", "sensible = sensitive"),
    (
        "college",
        "établissement d'enseignement supérieur",
        "collège = secondary school",
    ),
    ("to attend", "assister à", "attendre = to wait"),
    ("to pretend", "faire semblant", "prétendre = to claim"),
    ("deception", "tromperie", "déception = disappointment"),
    (
        "lecture",
        "cours magistral, conférence",
        "lecture = reading",
    ),
    ("coin", "pièce de monnaie", "coin = corner"),
    ("journey", "voyage, trajet", "journée = day"),
    ("pain", "douleur", "pain = bread"),
    ("to rest", "se reposer", "rester = to stay"),
    ("to assist", "aider", "assister à = to attend"),
    ("large", "grand", "large = wide"),
    ("cave", "grotte", "cave = cellar"),
    (
        "crayon",
        "crayon de couleur (cire)",
        "crayon (à papier) = pencil",
    ),
    ("fabric", "tissu", "fabrique = factory"),
    ("grape", "raisin", "grappe = bunch"),
    ("raisin", "raisin sec", "raisin = grape"),
    ("gentle", "doux", "gentil = kind, nice"),
    ("injury", "blessure", "injure = insult"),
    ("issue", "question, problème", "issue = exit, outcome"),
    ("luxury", "luxe", "luxure = lust"),
    ("novel", "roman", "nouvelle = short story"),
    ("location", "emplacement, lieu", "location = rental"),
    ("to resume", "reprendre", "résumer = to sum up"),
    ("to supply", "fournir", "supplier = to beg"),
    (
        "sympathetic",
        "compatissant",
        "sympathique = nice, friendly",
    ),
    ("to demand", "exiger", "demander = to ask"),
    ("to achieve", "accomplir, réussir", "achever = to finish"),
    ("agenda", "ordre du jour", "agenda = diary, planner"),
    ("to bless", "bénir", "blesser = to hurt"),
    (
        "comprehensive",
        "complet, exhaustif",
        "compréhensif = understanding",
    ),
    ("delay", "retard", "délai = deadline, time limit"),
    ("editor", "rédacteur, rédactrice", "éditeur = publisher"),
    ("habit", "habitude", "habit = clothes"),
    (
        "miserable",
        "malheureux, triste",
        "misérable = wretched, very poor",
    ),
    ("petrol", "essence", "pétrole = crude oil"),
    ("phrase", "expression, locution", "phrase = sentence"),
    ("prune", "pruneau", "prune = plum"),
    ("rude", "impoli, grossier", "rude = rough, harsh"),
    ("surname", "nom de famille", "surnom = nickname"),
    ("chips", "frites (anglais britannique)", "chips = crisps"),
    (
        "to realize",
        "se rendre compte",
        "réaliser (un projet) = to carry out",
    ),
];

const FAUX_AMIS_ESPAGNOL: &[(&str, &str, &str)] = &[
    (
        "embarazada",
        "enceinte",
        "embarrassée = avergonzada, incómoda",
    ),
    ("constipado", "enrhumé", "constipé = estreñido"),
    (
        "la carta",
        "la lettre ; le menu",
        "carte (géographique) = el mapa",
    ),
    ("largo", "long", "large = ancho"),
    ("el éxito", "le succès", "sortie = la salida"),
    (
        "el suceso",
        "l'événement, le fait divers",
        "succès = el éxito",
    ),
    ("la firma", "la signature", "firme = la empresa"),
    ("el vaso", "le verre", "vase = el florero, el jarrón"),
    ("la ropa", "les vêtements", "robe = el vestido"),
    ("contestar", "répondre", "contester = protestar, impugnar"),
    ("quitar", "enlever, retirer", "quitter = dejar, salir de"),
    ("subir", "monter", "subir = sufrir, padecer"),
    (
        "la librería",
        "la librairie",
        "bibliothèque = la biblioteca",
    ),
    ("el rato", "le moment", "rat = la rata"),
    ("el burro", "l'âne", "beurre = la mantequilla"),
    ("molestar", "déranger, gêner", "molester = maltratar"),
    (
        "pretender",
        "chercher à, avoir l'intention de",
        "prétendre = afirmar",
    ),
    (
        "la habitación",
        "la chambre, la pièce",
        "habitation = la vivienda",
    ),
    ("el oficio", "le métier", "office = la oficina"),
    ("salir", "sortir", "salir = ensuciar"),
    ("el bufete", "le cabinet d'avocat", "buffet = el bufé"),
    ("la cena", "le dîner", "scène = la escena"),
];

const FAUX_AMIS_ALLEMAND: &[(&str, &str, &str)] = &[
    ("das Gift", "le poison", "cadeau = das Geschenk"),
    ("der Rat", "le conseil", "rat = die Ratte"),
    ("also", "donc", "aussi = auch"),
    (
        "die Mappe",
        "la chemise, le porte-documents",
        "carte = die Karte",
    ),
    ("blamieren", "ridiculiser", "blâmer = tadeln"),
    (
        "die Tablette",
        "le comprimé",
        "tablette (de chocolat) = die Tafel",
    ),
    (
        "der Artist",
        "l'artiste de cirque, l'acrobate",
        "artiste = der Künstler",
    ),
    ("spenden", "faire un don", "dépenser = ausgeben"),
    (
        "das Lokal",
        "le café, le restaurant",
        "local (pièce) = der Raum",
    ),
    ("der Rock", "la jupe", "rock (musique) = die Rockmusik"),
    ("der Brief", "la lettre", "bref = kurz"),
    (
        "das Gymnasium",
        "le lycée (filière générale)",
        "gymnase = die Turnhalle",
    ),
    (
        "die Promotion",
        "le doctorat",
        "promotion (commerciale) = das Sonderangebot",
    ),
    (
        "die Marmelade",
        "la confiture",
        "marmelade (compote) = das Mus",
    ),
];

const FAUX_AMIS_ITALIEN: &[(&str, &str, &str)] = &[
    ("la camera", "la chambre", "caméra = la telecamera"),
    ("salire", "monter", "salir = sporcare"),
    ("fermare", "arrêter", "fermer = chiudere"),
    ("guardare", "regarder", "garder = tenere, custodire"),
    ("la cantina", "la cave", "cantine = la mensa"),
    ("il negozio", "le magasin", "négoce = il commercio"),
    ("bravo", "doué, compétent", "brave = coraggioso"),
    ("la tasca", "la poche", "tasse = la tazza"),
    ("morbido", "doux, moelleux", "morbide = morboso"),
    ("la firma", "la signature", "firme = la ditta"),
    ("il burro", "le beurre", "bureau = l'ufficio"),
    ("il gatto", "le chat", "gâteau = la torta"),
    ("la fattoria", "la ferme", "facture = la fattura"),
];

/// Faux amis d'une langue étrangère pour un francophone : (mot, sens réel, piège).
/// Vide pour le français.
pub fn faux_amis(l: Langue) -> &'static [(&'static str, &'static str, &'static str)] {
    match l {
        Langue::Anglais => FAUX_AMIS_ANGLAIS,
        Langue::Espagnol => FAUX_AMIS_ESPAGNOL,
        Langue::Allemand => FAUX_AMIS_ALLEMAND,
        Langue::Italien => FAUX_AMIS_ITALIEN,
        Langue::Francais | Langue::Arabe => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faux_amis_complets() {
        assert!(faux_amis(Langue::Anglais).len() >= 25);
        assert!(faux_amis(Langue::Anglais).iter().any(|f| f.0 == "actually"));
        assert!(faux_amis(Langue::Espagnol)
            .iter()
            .any(|f| f.0 == "embarazada"));
        assert!(faux_amis(Langue::Allemand)
            .iter()
            .any(|f| f.0 == "das Gift"));
        for l in Langue::TOUTES {
            for f in faux_amis(l) {
                assert!(!f.0.is_empty() && !f.1.is_empty() && !f.2.is_empty());
            }
        }
    }

    #[test]
    fn claviers() {
        let es: Vec<&str> = clavier(Langue::Espagnol).iter().map(|c| c.0).collect();
        for c in ["á", "é", "í", "ó", "ú", "ñ", "ü", "¿", "¡"] {
            assert!(es.contains(&c));
        }
        let de: Vec<&str> = clavier(Langue::Allemand).iter().map(|c| c.0).collect();
        for c in ["ä", "ö", "ü", "ß", "Ä", "Ö", "Ü"] {
            assert!(de.contains(&c));
        }
        let en: Vec<&str> = clavier(Langue::Anglais).iter().map(|c| c.0).collect();
        for c in [
            "ə", "æ", "ʃ", "ʒ", "θ", "ð", "ŋ", "ɪ", "ʊ", "ɔː", "ɑː", "iː", "uː", "ˈ", "ˌ",
        ] {
            assert!(en.contains(&c), "{c}");
        }
    }
}
