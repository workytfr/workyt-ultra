//! Modèles de fiches, du CP à la Terminale.
//!
//! Chaque modèle est une vraie fiche d'exemple, remplie et prête à adapter : un même
//! en-tête (pastille matière · niveau, grand titre, sous-titre, illustration), des
//! encadrés bien rythmés et un pied de page. Les hauteurs sont calculées à partir du
//! nombre de lignes de chaque texte, et un test vérifie avec le vrai moteur de texte
//! que rien ne déborde.

mod revisions;
use crate::art;
use crate::model::*;

pub struct Template {
    pub id: &'static str,
    pub title: &'static str,
    pub level: &'static str,
    pub blurb: &'static str,
    pub build: fn() -> Document,
}

pub static TEMPLATES: &[Template] = &[
    Template { id: "lecon", title: "Fiche de leçon", level: "Tous niveaux", blurb: "Définition, à retenir, exemple et des questions cachées pour se tester.", build: lecon },
    Template { id: "lewis", title: "Schémas de Lewis", level: "Lycée", blurb: "Liaisons chimiques de Lewis, doublets, molécules et tableau à compléter sur papier quadrillé.", build: crate::composer::lewis },
    Template { id: "mots", title: "Mes mots à apprendre", level: "Primaire", blurb: "Sur cahier Seyès, en écriture d'école ; les mots se cachent en révision.", build: mots },
    Template { id: "tables", title: "Table de multiplication", level: "Primaire", blurb: "Les résultats se cachent en mode révision.", build: tables },
    Template { id: "carte", title: "Carte mentale", level: "Collège", blurb: "Une idée au centre, six branches autour.", build: carte },
    Template { id: "frise", title: "Frise chronologique", level: "Collège", blurb: "Les grandes périodes et leurs dates clés.", build: frise },
    Template { id: "methode", title: "Fiche méthode", level: "Collège · Lycée", blurb: "Les étapes numérotées d'une méthode.", build: methode },
    Template { id: "vocab", title: "Vocabulaire de langue", level: "Collège · Lycée", blurb: "Mot à gauche, traduction cachée à droite.", build: vocab },
    Template { id: "second-degre", title: "Fiche de maths", level: "Lycée", blurb: "Le second degré : discriminant, les trois cas et un exemple corrigé.", build: second_degre },
    Template { id: "formulaire", title: "Formulaire", level: "Lycée", blurb: "Les formules d'un chapitre en cartes, cachées en mode révision.", build: formulaire },
    Template { id: "dissertation", title: "Plan de dissertation", level: "Lycée", blurb: "Problématique, thèse, antithèse, dépassement et conclusion.", build: dissertation },
    Template { id: "lecture", title: "Fiche de lecture", level: "Lycée", blurb: "Auteur, mouvement, thèmes, procédés et citations d'une œuvre.", build: fiche_lecture },
    Template { id: "dates", title: "Dates clés", level: "Lycée", blurb: "Une chronologie à apprendre, avec les dates cachées en révision.", build: dates },
    Template { id: "vierge", title: "Page blanche", level: "Libre", blurb: "Une feuille A4 toute neuve.", build: vierge },
    Template { id: "paysage", title: "Page paysage", level: "Libre", blurb: "A4 à l'italienne, pour les grands schémas.", build: paysage },
    Template { id: "cahier", title: "Feuille de cahier", level: "Primaire", blurb: "Réglure Seyès, comme en classe.", build: cahier },
    Template {
        id: "pythagore", title: "Pythagore", level: "Collège", blurb: "Maths · Le triangle rectangle et ses trois côtés",
        build: || revisions::build("Pythagore", "Collège", "Maths", "fonctions", "Le triangle rectangle et ses trois côtés", revisions::Layout::Formula, [
            ("Théorème", "Dans un triangle rectangle, le carré de la longueur de l’hypoténuse est la somme des carrés des longueurs des deux autres côtés."),
            ("Exemple", "Si les côtés de l’angle droit mesurent 3 et 4 cm, le carré de l’hypoténuse vaut 9 + 16 = 25. Elle mesure 5 cm."),
            ("Point de vigilance", "L’hypoténuse est le côté opposé à l’angle droit. C’est aussi le plus long."),
        ], "Les côtés de l’angle droit mesurent 6 et 8 cm. Quelle est l’hypoténuse ?", "10 cm, car 6² + 8² = 100.", "c^2=a^2+b^2"),
    },
    Template {
        id: "affine", title: "Fonction affine", level: "Collège", blurb: "Maths · Lire une droite et placer deux points",
        build: || revisions::build("Fonction affine", "Collège", "Maths", "fonctions", "Lire une droite et placer deux points", revisions::Layout::Formula, [
            ("Équation", "Le coefficient directeur a donne la variation de y quand x augmente de 1. La droite coupe l’axe vertical à la hauteur b."),
            ("Exemple", "Avec a = 2 et b = −3, on obtient les points (0 ; −3) et (2 ; 1). Relie-les puis prolonge la droite."),
            ("Point de vigilance", "L’ordonnée à l’origine est la valeur prise pour x = 0. Elle ne correspond pas toujours à un zéro de f."),
        ], "Pour f(x) = 2x − 3, quel est l’antécédent de 5 ?", "x = 4, car 2 × 4 − 3 = 5.", "f(x)=2x-3"),
    },
    Template {
        id: "trigo", title: "Trigonométrie", level: "Collège", blurb: "Maths · Choisir entre sinus, cosinus et tangente",
        build: || revisions::build("Trigonométrie", "Collège", "Maths", "fonctions", "Choisir entre sinus, cosinus et tangente", revisions::Layout::Formula, [
            ("Sinus", "Dans un triangle rectangle, le sinus d’un angle aigu est le rapport du côté opposé à l’hypoténuse."),
            ("Exemple", "Pour 30° et une hypoténuse de 8 cm, le côté opposé mesure 8 × 0,5 = 4 cm."),
            ("Point de vigilance", "Vérifie le réglage en degrés de ta calculatrice si l’angle est donné en degrés."),
        ], "Le côté opposé mesure 5 cm et l’hypoténuse 10 cm. Quel est le sinus ?", "5 ÷ 10 = 0,5.", "\\sin(\\alpha)=\\frac{a}{c}"),
    },
    Template {
        id: "probabilites", title: "Probabilités", level: "Lycée", blurb: "Maths · Passer d’un effectif à une probabilité",
        build: || revisions::build("Probabilités", "Lycée", "Maths", "fonctions", "Passer d’un effectif à une probabilité", revisions::Layout::Formula, [
            ("Équiprobabilité", "Si chaque issue a la même chance de se produire, divise le nombre de cas favorables par le nombre total de cas."),
            ("Exemple", "Pour un dé équilibré à six faces, les multiples de trois sont 3 et 6. Leur probabilité vaut 2/6, soit 1/3."),
            ("Point de vigilance", "Le dé doit être équilibré. Compter les issues ne suffit pas si les probabilités diffèrent."),
        ], "Quelle est la probabilité d’obtenir au moins 5 ?", "Deux issues sur six, donc 1/3.", "P(A)=\\frac{2}{6}=\\frac{1}{3}"),
    },
    Template {
        id: "derivees", title: "Les dérivées", level: "Lycée", blurb: "Maths · Calculer une pente et lire la tangente",
        build: || revisions::build("Les dérivées", "Lycée", "Maths", "fonctions", "Calculer une pente et lire la tangente", revisions::Layout::Formula, [
            ("Nombre dérivé", "Le nombre dérivé en un point donne le coefficient directeur de la tangente à la courbe en ce point."),
            ("Exemple", "Pour f(x) = x², la dérivée vaut 2x. En x = 3, la tangente passe par (3 ; 9) avec une pente de 6."),
            ("Point de vigilance", "Ne confonds pas la hauteur f(3) et la pente de la tangente en 3."),
        ], "Quelle pente a la tangente à la courbe de x² en −2 ?", "La pente vaut 2 × (−2) = −4.", "f(x)=x^2"),
    },
    Template {
        id: "suites", title: "Suites géométriques", level: "Lycée", blurb: "Maths · Reconnaître un facteur multiplicatif constant",
        build: || revisions::build("Suites géométriques", "Lycée", "Maths", "fonctions", "Reconnaître un facteur multiplicatif constant", revisions::Layout::Formula, [
            ("Raison", "Dans une suite géométrique, chaque terme est le précédent multiplié par une constante q, appelée raison."),
            ("Exemple", "À partir de 80, une hausse de 5 % à chaque étape donne 84 puis 88,2. La raison vaut 1,05."),
            ("Point de vigilance", "Si la suite commence au rang 1, le nombre de multiplications pour atteindre le rang n est n − 1."),
        ], "Quelle raison correspond à une baisse de 12 % ?", "1 − 0,12 = 0,88.", "u_n=u_0 q^n"),
    },
    Template {
        id: "expo", title: "Exponentielle", level: "Lycée", blurb: "Maths · Étudier les variations de la fonction exp",
        build: || revisions::build("Exponentielle", "Lycée", "Maths", "fonctions", "Étudier les variations de la fonction exp", revisions::Layout::Formula, [
            ("Propriété", "La fonction exponentielle est strictement positive et sa dérivée est elle-même. Elle est strictement croissante sur les réels."),
            ("Exemple", "Pour x = 0, on obtient 1. Pour x = 1, on obtient e, soit environ 2,718."),
            ("Point de vigilance", "Une somme dans l’exposant devient un produit de deux exponentielles."),
        ], "Combien vaut exp(3) × exp(−3) ?", "exp(0) = 1.", "f(x)=e^x"),
    },
    Template {
        id: "logarithme", title: "Logarithme népérien", level: "Lycée", blurb: "Maths · Retrouver un exposant grâce au logarithme",
        build: || revisions::build("Logarithme népérien", "Lycée", "Maths", "fonctions", "Retrouver un exposant grâce au logarithme", revisions::Layout::Formula, [
            ("Domaine", "Le logarithme népérien est la fonction réciproque de l’exponentielle. Son argument doit être strictement positif."),
            ("Exemple", "Comme exp(0) = 1, on obtient ln(1) = 0. De même, ln(e) = 1."),
            ("Point de vigilance", "Le logarithme transforme un produit de deux nombres positifs en somme. Cette règle ne vaut pas pour une addition."),
        ], "Comment simplifier ln(e²) ?", "Le logarithme retrouve l’exposant, donc 2.", "f(x)=\\ln(x)"),
    },
    Template {
        id: "ohm", title: "La loi d’Ohm", level: "Collège", blurb: "Physique · Relier tension, intensité et résistance",
        build: || revisions::build("La loi d’Ohm", "Collège", "Physique", "physique", "Relier tension, intensité et résistance", revisions::Layout::Formula, [
            ("Conducteur ohmique", "La tension U en volts est proportionnelle à l’intensité I en ampères. Le coefficient de proportionnalité est la résistance R en ohms."),
            ("Exemple", "Pour R = 100 Ω et I = 0,03 A, la tension vaut 100 × 0,03 = 3 V."),
            ("Point de vigilance", "Convertis les milliampères en ampères avant le calcul. 30 mA correspondent à 0,03 A."),
        ], "Quelle résistance donne 6 V pour 0,2 A ?", "R = 6 / 0,2 = 30 Ω.", "U=R\\times I"),
    },
    Template {
        id: "energie", title: "Énergie cinétique", level: "Lycée", blurb: "Physique · Comparer les effets de la masse et de la vitesse",
        build: || revisions::build("Énergie cinétique", "Lycée", "Physique", "physique", "Comparer les effets de la masse et de la vitesse", revisions::Layout::Formula, [
            ("Mouvement", "L’énergie cinétique d’un objet dépend de sa masse m en kilogrammes et de sa vitesse v en mètres par seconde."),
            ("Exemple", "Une balle de 0,2 kg lancée à 10 m/s possède une énergie cinétique de 10 J."),
            ("Point de vigilance", "Pour passer de km/h à m/s, divise la vitesse par 3,6. La vitesse intervient au carré."),
        ], "À masse constante, que se passe-t-il si la vitesse double ?", "L’énergie cinétique est multipliée par quatre.", "E_c=\\frac{1}{2}mv^2"),
    },
    Template {
        id: "mole", title: "Quantité de matière", level: "Lycée", blurb: "Chimie · Calculer une quantité de matière en moles",
        build: || revisions::build("Quantité de matière", "Lycée", "Chimie", "physique", "Calculer une quantité de matière en moles", revisions::Layout::Formula, [
            ("Masse molaire", "La masse molaire M est la masse d’une mole d’entités. Avec une masse m en grammes et M en g/mol, le quotient donne n en mol."),
            ("Exemple", "Pour 36 g d’eau et une masse molaire de 18 g/mol, on obtient n = 36 / 18 = 2 mol."),
            ("Point de vigilance", "La masse et la masse molaire doivent utiliser la même unité de masse."),
        ], "Combien de moles dans 9 g d’eau ?", "9 / 18 = 0,5 mol.", "n=\\frac{m}{M}"),
    },
    Template {
        id: "vitesse", title: "Vitesse moyenne", level: "Collège", blurb: "Physique · Calculer la durée ou la distance d’un trajet",
        build: || revisions::build("Vitesse moyenne", "Collège", "Physique", "physique", "Calculer la durée ou la distance d’un trajet", revisions::Layout::Formula, [
            ("Relation", "La vitesse moyenne est la distance parcourue divisée par la durée du trajet."),
            ("Exemple", "Un trajet de 120 km en 1 h 30 dure 1,5 h. La vitesse moyenne est de 80 km/h."),
            ("Point de vigilance", "Une demi-heure vaut 0,5 h et non 0,30 h."),
        ], "Combien de kilomètres en 45 minutes à 60 km/h ?", "60 × 0,75 = 45 km.", "v=\\frac{d}{t}"),
    },
    Template {
        id: "cellule", title: "Les cellules", level: "Collège", blurb: "SVT · Comparer cellules animales et végétales",
        build: || revisions::build("Les cellules", "Collège", "SVT", "physique", "Comparer cellules animales et végétales", revisions::Layout::Compare, [
            ("Cellule animale", "Une membrane entoure le cytoplasme. Dans une cellule animale typique, le noyau contient l’essentiel de l’information génétique."),
            ("Cellule végétale", "Une paroi rigide entoure la membrane. Les cellules vertes contiennent des chloroplastes où se déroule la photosynthèse."),
            ("Ce qu’elles partagent", "Une cellule de feuille et une cellule de la joue ont toutes deux une membrane, du cytoplasme et un noyau."),
        ], "Toutes les cellules végétales ont-elles des chloroplastes ?", "Non. Beaucoup de cellules des racines en sont dépourvues.", ""),
    },
    Template {
        id: "adn", title: "ADN et génétique", level: "Lycée", blurb: "SVT · Distinguer un gène de ses allèles",
        build: || revisions::build("ADN et génétique", "Lycée", "SVT", "physique", "Distinguer un gène de ses allèles", revisions::Layout::Compare, [
            ("Gène", "Un gène est une portion d’ADN qui participe à la production d’une molécule fonctionnelle."),
            ("Allèle", "Un allèle est une version d’un gène. Plusieurs versions peuvent circuler dans une population."),
            ("Un exemple humain", "Le gène ABO possède plusieurs allèles. Les allèles A et B peuvent s’exprimer ensemble chez une personne de groupe AB."),
        ], "Que signifie hétérozygote ?", "Les deux copies du gène portent des allèles différents.", ""),
    },
    Template {
        id: "temps-anglais", title: "Les temps du passé", level: "Collège", blurb: "Anglais · Choisir entre prétérit et present perfect",
        build: || revisions::build("Les temps du passé", "Collège", "Anglais", "langues", "Choisir entre prétérit et present perfect", revisions::Layout::Compare, [
            ("Prétérit", "Une action située dans une période terminée. On peut préciser le moment. I visited London last year."),
            ("Present perfect", "Une expérience passée considérée depuis le présent, sans date terminée précise. I have visited London twice."),
            ("Le bon indice", "Yesterday situe le récit dans une journée terminée. Pour interroger une personne sur son expérience jusqu’à maintenant, on peut utiliser « Have you ever…? »."),
        ], "Complète « She … home yesterday » avec go.", "She went home yesterday.", ""),
    },
    Template {
        id: "figures", title: "Figures de style", level: "Collège", blurb: "Français · Repérer une comparaison ou une métaphore",
        build: || revisions::build("Figures de style", "Collège", "Français", "litterature", "Repérer une comparaison ou une métaphore", revisions::Layout::Compare, [
            ("Comparaison", "Le rapprochement utilise un mot de comparaison. « La mer brille comme un miroir. » Le mot comme relie la mer et le miroir."),
            ("Métaphore", "Le rapprochement se fait directement. « La mer est un miroir. » L’image invite à imaginer une surface lisse et brillante."),
            ("Comment analyser une image", "Repère les deux éléments rapprochés, précise leur point commun, puis relie cette impression au reste du texte."),
        ], "« Sa voix est une caresse. » Quelle figure reconnais-tu ?", "Une métaphore qui évoque la douceur.", ""),
    },
    Template {
        id: "imparfait", title: "Les temps du récit", level: "Primaire", blurb: "Français · Choisir le temps en fonction de l’action",
        build: || revisions::build("Les temps du récit", "Primaire", "Français", "litterature", "Choisir le temps en fonction de l’action", revisions::Layout::Compare, [
            ("Imparfait", "Il sert souvent à décrire le décor ou une habitude. « Tous les soirs, Lina lisait sous la lampe. »"),
            ("Passé composé", "Il peut raconter un événement achevé. « Un soir, la lampe s’est éteinte. »"),
            ("Deux actions dans une phrase", "« Je lisais quand la porte a claqué. » La lecture était déjà en cours au moment où la porte a claqué."),
        ], "Complète « Chaque été, nous … à la mer » avec aller à l’imparfait.", "Nous allions à la mer.", ""),
    },
    Template {
        id: "fraction", title: "Les fractions", level: "Primaire", blurb: "Maths · Partager une unité en parts égales",
        build: || revisions::build("Les fractions", "Primaire", "Maths", "fonctions", "Partager une unité en parts égales", revisions::Layout::Steps, [
            ("Partager", "Dessine un rectangle puis découpe-le en quatre parts de même taille. Chaque part représente un quart."),
            ("Colorier", "Colorie trois parts. Le nombre 3 au-dessus de la barre indique combien de parts tu as coloriées."),
            ("Lire la fraction", "On lit 3/4 « trois quarts ». Le nombre 4 en dessous rappelle le nombre de parts égales dans l’unité."),
        ], "Quelle fraction du rectangle reste blanche ?", "Il reste un quart, soit 1/4.", ""),
    },
    Template {
        id: "memoire", title: "Mémoriser un cours", level: "Tous niveaux", blurb: "Méthode · Préparer une séance de rappel actif",
        build: || revisions::build("Mémoriser un cours", "Tous niveaux", "Méthode", "conseils-methodes", "Préparer une séance de rappel actif", revisions::Layout::Steps, [
            ("Formuler une question", "Transforme un titre du cours en question. Pour « Les saisons », demande par exemple ce qui les explique."),
            ("Répondre de mémoire", "Ferme le cahier. Écris une réponse courte et dessine un schéma si cela t’aide."),
            ("Comparer et recommencer", "Rouvre le cours et relève ce que tu as oublié. Repose-toi la question le lendemain puis quelques jours plus tard."),
        ], "Que faire si une réponse est incomplète ?", "Corriger le point manquant puis refaire un essai sans regarder.", ""),
    },
    Template {
        id: "commentaire", title: "Commentaire de texte", level: "Lycée", blurb: "Français · Construire un paragraphe d’analyse",
        build: || revisions::build("Commentaire de texte", "Lycée", "Français", "litterature", "Construire un paragraphe d’analyse", revisions::Layout::Steps, [
            ("Annoncer une idée", "Propose une lecture précise du passage. Par exemple, le paysage semble refléter l’inquiétude du personnage."),
            ("Citer un indice", "Choisis une expression courte. Repère un procédé comme une répétition, un contraste ou une comparaison."),
            ("Interpréter", "Explique l’effet du procédé et montre en quoi il appuie ton idée de départ."),
        ], "Que manque-t-il après une citation dans une analyse ?", "Une explication de son sens et de son effet dans le passage.", ""),
    },
    Template {
        id: "grand-oral", title: "Grand oral", level: "Lycée", blurb: "Méthode · Organiser un exposé et anticiper les questions",
        build: || revisions::build("Grand oral", "Lycée", "Méthode", "conseils-methodes", "Organiser un exposé et anticiper les questions", revisions::Layout::Steps, [
            ("Poser la question", "Pars d’un fait concret, puis formule en une phrase le problème que tu veux résoudre."),
            ("Développer", "Prépare deux idées et un exemple chiffré ou documenté pour chacune. Entraîne-toi à expliquer le lien entre elles."),
            ("Conclure", "Donne une réponse directe. Repère une limite de ton raisonnement et prépare une question que le jury pourrait poser."),
        ], "Comment vérifier que mon plan est clair ?", "Demander à un auditeur de reformuler les étapes de ma réponse.", ""),
    },
    Template {
        id: "liberte", title: "La liberté", level: "Lycée", blurb: "Philosophie · Comparer liberté d’action et autonomie",
        build: || revisions::build("La liberté", "Lycée", "Philosophie", "philosophie", "Comparer liberté d’action et autonomie", revisions::Layout::Compare, [
            ("Liberté d’action", "Agir sans obstacle extérieur. Une porte déverrouillée me donne la possibilité de sortir si je le souhaite."),
            ("Autonomie", "Se donner à soi-même une règle après réflexion. Je peux décider de rester pour tenir un engagement."),
            ("Problème à discuter", "Respecter une règle choisie peut limiter les actions disponibles tout en manifestant une décision autonome. À quelles conditions cette décision est-elle libre ?"),
        ], "Donne un exemple de contrainte extérieure.", "Une porte verrouillée de l’extérieur qui empêche de sortir.", ""),
    },
    Template {
        id: "expose-eau", title: "Le cycle de l’eau", level: "Primaire", blurb: "Sciences · Diaporama en trois étapes, de la mer à la pluie",
        build: || revisions::build("Le cycle de l’eau", "Primaire", "Sciences", "physique", "Diaporama en trois étapes, de la mer à la pluie", revisions::Layout::Slides, [
            ("Évaporation", "Le Soleil chauffe la surface de l’eau. Une partie de cette eau devient de la vapeur invisible dans l’air."),
            ("Condensation", "En altitude, l’air se refroidit. La vapeur se transforme en fines gouttelettes qui forment les nuages."),
            ("Précipitations", "Les gouttes grossissent et tombent. L’eau rejoint les rivières ou s’infiltre dans le sol."),
        ], "Où va la pluie après être tombée ?", "Elle ruisselle, s’infiltre ou s’évapore.", ""),
    },
    Template {
        id: "expose-1789", title: "La Révolution de 1789", level: "Collège", blurb: "Histoire · Diaporama sur trois dates de la Révolution française",
        build: || revisions::build("La Révolution de 1789", "Collège", "Histoire", "histoire", "Diaporama sur trois dates de la Révolution française", revisions::Layout::Slides, [
            ("20 juin", "À Versailles, des députés jurent de ne pas se séparer avant d’avoir donné une Constitution à la France."),
            ("14 juillet", "À Paris, la foule prend la Bastille, une prison royale devenue un symbole du pouvoir du roi."),
            ("26 août", "L’Assemblée adopte la Déclaration des droits de l’homme et du citoyen. Elle proclame la liberté et l’égalité en droits."),
        ], "Quel changement politique relie ces événements ?", "La remise en question de la monarchie absolue.", ""),
    },
    Template {
        id: "expose-eco", title: "Le marché", level: "Lycée", blurb: "SES · Diaporama sur le prix, l’offre et la demande",
        build: || revisions::build("Le marché", "Lycée", "SES", "fonctions", "Diaporama sur le prix, l’offre et la demande", revisions::Layout::Slides, [
            ("La demande", "Dans un modèle simple, lorsque le prix baisse, les acheteurs souhaitent généralement acheter davantage, toutes choses égales par ailleurs."),
            ("L’offre", "Un prix plus élevé peut inciter les producteurs à proposer davantage de biens sur le marché."),
            ("L’équilibre", "Au prix d’équilibre, la quantité demandée est égale à la quantité offerte. Les deux courbes se croisent."),
        ], "Que se passe-t-il si le prix dépasse le prix d’équilibre ?", "La quantité offerte dépasse la quantité demandée.", ""),
    },
];

const A4W: f32 = 794.0;
const A4H: f32 = 1123.0;
/// Marge de page, à gauche et à droite.
const M: f32 = 56.0;
const INK: Rgba = Rgba::hex(0x1A1512);
const INK2: Rgba = Rgba::hex(0x635E5A);
const LINE: Rgba = Rgba::hex(0xEDE4D8);
const ORANGE: Rgba = Rgba::hex(0xFF6A1A);
const ORANGE_DARK: Rgba = Rgba::hex(0xC24A0A);
const HONEY: Rgba = Rgba::hex(0xFFB547);
const SKY: Rgba = Rgba::hex(0x6EC1E4);
const APPLE: Rgba = Rgba::hex(0x7ED957);
const GREEN: Rgba = Rgba::hex(0x2E7D32);
const RED: Rgba = Rgba::hex(0xE5484D);
const PURPLE: Rgba = Rgba::hex(0x8E4EC6);
const BLUE_INK: Rgba = Rgba::hex(0x3E63DD);
const WHITE: Rgba = Rgba::hex(0xFFFFFF);

/// Les encadrés de cours : (pastille, fond, couleur).
const DEF: (&str, u32, Rgba) = ("Définition", 0xFFF3E8, ORANGE);
const RETENIR: (&str, u32, Rgba) = ("À retenir", 0xFFF6D9, HONEY);
const ATTENTION: (&str, u32, Rgba) = ("Attention", 0xFFE0E6, RED);
const ASTUCE: (&str, u32, Rgba) = ("Astuce", 0xF3E8FF, PURPLE);
const QUESTION: (&str, u32, Rgba) = ("Question", 0xFFFFFF, INK);
const REPONSE: (&str, u32, Rgba) = ("Réponse", 0xF5EFE3, ORANGE_DARK);

/// Corps des encadrés.
const BODY: f32 = 16.0;
const BODY_LH: f32 = 1.45;
const PAD: f32 = 16.0;

fn props(s: &str, font: &str, size: f32, color: Rgba, lh: f32) -> TextProps {
    let mut t = TextProps::new(s, font, size, color);
    t.line_height = lh;
    t
}

/// Texte nu de `lines` lignes.
fn text(
    x: f32,
    y: f32,
    w: f32,
    lines: usize,
    s: &str,
    font: &str,
    size: f32,
    color: Rgba,
) -> Element {
    let lh = 1.35;
    Element::new(
        x,
        y,
        w,
        lines as f32 * size * lh + 2.0,
        Kind::Text(props(s, font, size, color, lh)),
    )
}

fn title(x: f32, y: f32, w: f32, s: &str, size: f32, color: Rgba) -> Element {
    let mut e = text(x, y, w, 1, s, "Funnel Display", size, color);
    if let Kind::Text(t) = &mut e.kind {
        t.line_height = 1.2;
    }
    e.h = size * 1.2 + 2.0;
    e
}

fn centered(mut e: Element) -> Element {
    if let Kind::Text(t) = &mut e.kind {
        t.align = Align::Center;
    }
    e
}

/// Encadré avec une taille de texte choisie.
fn boxed_s(
    x: f32,
    y: f32,
    w: f32,
    lines: usize,
    kind: (&str, u32, Rgba),
    s: &str,
    size: f32,
) -> Element {
    let mut e = boxed(x, y, w, lines, kind, s);
    if let Kind::Text(t) = &mut e.kind {
        t.size = size;
    }
    e.h = boxed_h(lines, true, size, PAD);
    e
}

/// Formule (LaTeX), mise à l'échelle et centrée dans son cadre.
fn math(x: f32, y: f32, w: f32, h: f32, latex: &str, color: Rgba) -> Element {
    let src = crate::math::to_wk(&crate::math::parse(latex));
    Element::new(
        x,
        y,
        w,
        h,
        Kind::Math(MathProps {
            src,
            size: 22.0,
            color,
        }),
    )
}

fn boxed_h(lines: usize, labelled: bool, size: f32, pad: f32) -> f32 {
    (if labelled { 22.0 } else { 0.0 }) + pad * 2.0 + lines as f32 * size * BODY_LH + 2.0
}

/// Encadré de cours de `lines` lignes ; renvoie l'élément (sa hauteur est `e.h`).
fn boxed(x: f32, y: f32, w: f32, lines: usize, kind: (&str, u32, Rgba), s: &str) -> Element {
    let (label, fill, accent) = kind;
    let mut t = props(s, "Montserrat", BODY, INK, BODY_LH);
    t.fill = Some(Rgba::hex(fill));
    t.accent = Some(accent);
    t.label = Some(label.into());
    t.radius = 14.0;
    t.padding = PAD;
    if fill == 0xFFFFFF {
        t.stroke = Some(LINE);
    }
    let mut e = Element::new(x, y, w, boxed_h(lines, true, BODY, PAD), Kind::Text(t));
    e.quiz = label == "Réponse";
    e
}

fn relabel(mut e: Element, label: &str) -> Element {
    if let Kind::Text(t) = &mut e.kind {
        t.label = Some(label.into());
    }
    e
}

fn shape(
    shape: ShapeKind,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    fill: Option<Rgba>,
    stroke: Option<Rgba>,
    radius: f32,
) -> Element {
    Element::new(
        x,
        y,
        w,
        h,
        Kind::Shape(ShapeProps {
            options: Default::default(),
            shape,
            fill,
            stroke,
            stroke_width: 2.0,
            radius,
            dashed: false,
        }),
    )
}

fn line(x: f32, y: f32, w: f32, h: f32, color: Rgba, width: f32) -> Element {
    Element::new(
        x,
        y,
        w,
        h,
        Kind::Line(LineProps {
            color,
            width,
            arrow_start: false,
            arrow_end: false,
            dashed: false,
        }),
    )
}

pub fn art_el(source: ArtSource, id: &str, x: f32, y: f32, w: f32, tint: Option<Rgba>) -> Element {
    let a = art::aspect(source, id).max(0.05);
    Element::new(
        x,
        y,
        w,
        w / a,
        Kind::Art(ArtProps {
            source,
            id: id.into(),
            tint,
            flip: false,
        }),
    )
}

fn doc(title: &str, w: f32, h: f32, paper: Paper, elements: Vec<Element>) -> Document {
    let mut d = Document::new(title, w, h);
    d.pages[0].paper = paper;
    d.pages[0].elements = elements;
    d
}

/// En-tête commun : pastille « MATIÈRE · NIVEAU », grand titre, sous-titre,
/// illustration à droite et un filet. Renvoie le haut du contenu.
fn header(
    els: &mut Vec<Element>,
    page_w: f32,
    kicker: &str,
    name: &str,
    sub: &str,
    pic: Element,
    accent: Rgba,
    soft: u32,
) -> f32 {
    let kw = kicker.chars().count() as f32 * 8.6 + 32.0;
    els.push(shape(
        ShapeKind::Rect,
        M,
        50.0,
        kw,
        28.0,
        Some(Rgba::hex(soft)),
        None,
        14.0,
    ));
    let mut k = centered(text(
        M,
        56.0,
        kw,
        1,
        &kicker.to_uppercase(),
        "Montserrat",
        11.5,
        accent,
    ));
    if let Kind::Text(t) = &mut k.kind {
        t.bold = true;
        t.letter_spacing = 1.2;
    }
    els.push(k);
    let text_w = page_w - 2.0 * M - 150.0;
    els.push(title(M, 92.0, text_w, name, 40.0, INK));
    els.push(text(M, 146.0, text_w, 1, sub, "Montserrat", 16.0, INK2));
    els.push(pic);
    els.push(line(M, 194.0, page_w - 2.0 * M, 0.0, LINE, 2.0));
    216.0
}

/// Illustration posée à droite de l'en-tête, centrée sur la hauteur du titre.
fn header_pic(page_w: f32, source: ArtSource, id: &str, w: f32, tint: Option<Rgba>) -> Element {
    let mut e = art_el(source, id, page_w - M - w, 0.0, w, tint);
    e.y = (122.0 - e.h * 0.5).max(36.0);
    e
}

fn footer(els: &mut Vec<Element>, page_w: f32, page_h: f32) {
    els.push(art_el(
        ArtSource::Workyt,
        "fiche",
        M,
        page_h - 48.0,
        20.0,
        Some(ORANGE),
    ));
    els.push(text(
        M + 28.0,
        page_h - 46.0,
        300.0,
        1,
        "Fait avec Workyt Ultra",
        "Montserrat",
        11.5,
        INK2,
    ));
    let _ = page_w;
}

/// Une carte question / réponse sur toute la largeur ; renvoie le bas.
fn card(els: &mut Vec<Element>, y: f32, w: f32, lines: usize, q: &str, a: &str) -> f32 {
    let half = (w - 16.0) * 0.5;
    let qe = boxed(M, y, half, lines, QUESTION, q);
    let ae = boxed(M + half + 16.0, y, half, lines, REPONSE, a);
    let bottom = y + qe.h;
    els.push(qe);
    els.push(ae);
    bottom
}

fn lecon() -> Document {
    let cw = A4W - 2.0 * M;
    let mut els = vec![];
    let pic = header_pic(A4W, ArtSource::Foxy, "lecture", 112.0, None);
    let mut y = header(
        &mut els,
        A4W,
        "SVT · 5e",
        "La photosynthèse",
        "Comment les plantes fabriquent leur nourriture",
        pic,
        ORANGE_DARK,
        0xFFE9D9,
    );

    let e = boxed(M, y, cw, 2, DEF, "La **photosynthèse** est la fabrication de **sucres** par les plantes vertes, grâce à l'énergie de la lumière du soleil.");
    y += e.h + 18.0;
    els.push(e);

    let half = (cw - 18.0) * 0.5;
    let need = relabel(
        boxed(
            M,
            y,
            half,
            3,
            ("", 0xE6F5FB, SKY),
            "- de la lumière\n- de l'eau (racines)\n- du CO₂ (dans l'air)",
        ),
        "Ce qu'il lui faut",
    );
    let make = relabel(
        boxed(
            M + half + 18.0,
            y,
            half,
            3,
            ("", 0xEAF8E2, GREEN),
            "- des sucres (nourriture)\n- du dioxygène (O₂)\n- des feuilles, du bois",
        ),
        "Ce qu'elle produit",
    );
    y += need.h + 18.0;
    els.push(need);
    els.push(make);

    let mut eq = boxed(
        M,
        y,
        cw,
        2,
        RETENIR,
        "eau + dioxyde de carbone → sucres + dioxygène\n!!grâce à la lumière du soleil!!",
    );
    if let Kind::Text(t) = &mut eq.kind {
        t.align = Align::Center;
        t.mark = ORANGE_DARK;
    }
    y += eq.h + 18.0;
    els.push(eq);

    let e = boxed(M, y, cw, 2, ATTENTION, "Sans lumière, pas de photosynthèse : la nuit, la plante ne fait que **respirer**, comme nous.");
    y += e.h + 30.0;
    els.push(e);

    els.push(art_el(
        ArtSource::Workyt,
        "quiz",
        M,
        y + 2.0,
        28.0,
        Some(ORANGE),
    ));
    els.push(title(M + 38.0, y, 400.0, "Je vérifie", 24.0, INK));
    y += 44.0;
    y = card(
        &mut els,
        y,
        cw,
        2,
        "Que fabrique la plante grâce à la lumière ?",
        "Des sucres, et elle rejette du dioxygène.",
    ) + 14.0;
    card(
        &mut els,
        y,
        cw,
        2,
        "Par où l'eau entre-t-elle dans la plante ?",
        "Par les racines, puis elle monte jusqu'aux feuilles.",
    );

    footer(&mut els, A4W, A4H);
    doc("La photosynthèse", A4W, A4H, Paper::Blank, els)
}

/// Lignes fortes de la réglure Seyès (tous les 8 mm, à partir de 20 mm).
fn seyes(i: usize) -> f32 {
    let mm = A4W / 210.0;
    (20.0 + 8.0 * i as f32) * mm
}

fn mots() -> Document {
    let x0 = seyes(3) + 10.0; // juste après la marge rouge (32 mm)
    let mut els = vec![
        text(
            x0,
            seyes(1) - 40.0,
            420.0,
            1,
            "Mes mots de l'école",
            "Playwrite FR Moderne",
            28.0,
            BLUE_INK,
        ),
        text(
            x0,
            seyes(2) - 24.0,
            420.0,
            1,
            "Je lis, je recopie trois fois, je cache.",
            "Andika",
            17.0,
            INK2,
        ),
        art_el(
            ArtSource::Foxy,
            "bonjour",
            A4W - M - 100.0,
            36.0,
            100.0,
            None,
        ),
    ];
    let words = [
        ("une école", "school"),
        ("un cahier", "notebook"),
        ("un crayon", "pencil"),
        ("une maîtresse", "teacher"),
        ("un cartable", "backpack"),
        ("la récréation", "soccer-ball"),
        ("des ciseaux", "scissors"),
        ("un livre", "open-book"),
        ("une règle", "straight-ruler"),
        ("la peinture", "artist-palette"),
    ];
    for (i, (w, st)) in words.iter().enumerate() {
        // Un mot toutes les trois grandes lignes, posé sur la ligne.
        let base = seyes(4 + i * 3);
        els.push(art_el(ArtSource::Sticker, st, x0, base - 52.0, 52.0, None));
        let mut t = text(
            x0 + 72.0,
            base - 44.0,
            420.0,
            1,
            w,
            "Playwrite FR Moderne",
            28.0,
            INK,
        );
        t.quiz = true;
        els.push(t);
    }
    doc("Mes mots à apprendre", A4W, A4H, Paper::Seyes, els)
}

fn tables() -> Document {
    let mut els = vec![];
    let pic = header_pic(A4W, ArtSource::Sticker, "abacus", 96.0, None);
    let mut y = header(
        &mut els,
        A4W,
        "Maths · CE2",
        "La table de 7",
        "Récite-la à voix haute, puis cache les résultats !",
        pic,
        ORANGE_DARK,
        0xFFE9D9,
    );
    let (x, w) = (M + 70.0, A4W - 2.0 * M - 140.0);
    for n in 1..=10 {
        let fill = if n % 2 == 0 {
            Rgba::hex(0xFFF3E8)
        } else {
            WHITE
        };
        els.push(shape(
            ShapeKind::Rect,
            x,
            y,
            w,
            60.0,
            Some(fill),
            Some(LINE),
            16.0,
        ));
        els.push(text(
            x + 32.0,
            y + 11.0,
            200.0,
            1,
            &format!("7 × {n}"),
            "Andika",
            27.0,
            INK,
        ));
        els.push(text(
            x + 250.0,
            y + 11.0,
            40.0,
            1,
            "=",
            "Andika",
            27.0,
            INK2,
        ));
        let mut r = text(
            x + 320.0,
            y + 11.0,
            120.0,
            1,
            &format!("**{}**", 7 * n),
            "Andika",
            27.0,
            ORANGE_DARK,
        );
        r.quiz = true;
        els.push(r);
        y += 70.0;
    }
    y += 6.0;
    els.push(boxed(
        M,
        y,
        A4W - 2.0 * M,
        2,
        ASTUCE,
        "7 × 8 = 56 : pense à « **5, 6, 7, 8** » !\nEt 7 × 7 = 49, c'est le carré de 7.",
    ));
    footer(&mut els, A4W, A4H);
    doc("Table de 7", A4W, A4H, Paper::Blank, els)
}

fn carte() -> Document {
    let (w, h) = (A4H, A4W);
    let mut els = vec![];
    let pic = header_pic(w, ArtSource::Sticker, "droplet", 70.0, None);
    header(
        &mut els,
        w,
        "Sciences · 6e",
        "L'eau",
        "Une ressource précieuse, partout autour de nous",
        pic,
        Rgba::hex(0x1F6F95),
        0xE6F5FB,
    );
    let c = egui::pos2(w / 2.0, 470.0);
    let start = els.len();
    let branches = [
        ("États", "solide, liquide\net gazeux", ORANGE, 0xFFF3E8),
        (
            "Le cycle",
            "évaporation, nuages,\npluie, rivières",
            HONEY,
            0xFFF6D9,
        ),
        (
            "Sur Terre",
            "97 % est salée,\n3 % seulement douce",
            SKY,
            0xE6F5FB,
        ),
        (
            "Dans le corps",
            "environ 60 %\nde notre masse",
            APPLE,
            0xEAF8E2,
        ),
        (
            "Usages",
            "boire, cultiver,\nse laver, produire",
            PURPLE,
            0xF3E8FF,
        ),
        (
            "La protéger",
            "l'économiser,\nne pas la polluer",
            RED,
            0xFFE0E6,
        ),
    ];
    let mut boxes = vec![];
    for (i, (label, s, color, soft)) in branches.iter().enumerate() {
        let a = (i as f32 / 6.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2 + 0.5;
        let p = c + egui::vec2(a.cos() * 360.0, a.sin() * 200.0);
        // Le trait part du centre : l'ellipse et l'encadré le recouvrent.
        els.push(line(c.x, c.y, p.x - c.x, p.y - c.y, *color, 4.0));
        let mut b = boxed(0.0, 0.0, 236.0, 2, (label, *soft, *color), s);
        if let Kind::Text(t) = &mut b.kind {
            t.stroke = Some(*color);
            t.size = 15.0;
        }
        b.h = boxed_h(2, true, 15.0, PAD);
        b.x = p.x - b.w * 0.5;
        b.y = p.y - b.h * 0.5;
        boxes.push(b);
    }
    els.extend(boxes);
    els.push(shape(
        ShapeKind::Ellipse,
        c.x - 120.0,
        c.y - 62.0,
        240.0,
        124.0,
        Some(ORANGE),
        None,
        0.0,
    ));
    els.push(centered(title(
        c.x - 110.0,
        c.y - 22.0,
        220.0,
        "L'eau",
        36.0,
        WHITE,
    )));
    let group = Some(new_id());
    for e in &mut els[start..] {
        e.group = group;
    }
    footer(&mut els, w, h);
    let mut d = doc("Carte mentale", w, h, Paper::Dots, els);
    d.pages[0].background = Rgba::hex(0xFDFAF4);
    d
}

fn frise() -> Document {
    let (w, h) = (A4H, A4W);
    let cw = w - 2.0 * M;
    let mut els = vec![];
    let pic = header_pic(w, ArtSource::Workyt, "histoire", 72.0, Some(ORANGE));
    let mut y = header(
        &mut els,
        w,
        "Histoire · 6e",
        "Les grandes périodes",
        "De l'invention de l'écriture à aujourd'hui",
        pic,
        ORANGE_DARK,
        0xFFE9D9,
    );
    // Une vraie frise : modifiable dans le panneau « Frises » (dates, périodes, images).
    let mut f =
        crate::ui::frise::new_element(crate::frise::modele("histoire").expect("modèle de frise"));
    f.w = cw;
    if let Kind::Frise(p) = &mut f.kind {
        p.largeur_reference = cw;
        f.h = crate::frise::hauteur(p, f.w);
    }
    f.x = M;
    f.y = y;
    y += f.h + 20.0;
    els.push(f);
    let half = (cw - 18.0) * 0.5;
    els.push(boxed(M, y, half, 3, RETENIR, "- L'**Antiquité** commence avec l'écriture.\n- Le **Moyen Âge** va de 476 à 1492.\n- 1789 ouvre l'**époque contemporaine**."));
    let q = boxed(
        M + half + 18.0,
        y,
        half,
        1,
        QUESTION,
        "Qu'est-ce qui met fin à la Préhistoire ?",
    );
    let a = boxed(
        M + half + 18.0,
        y + q.h + 12.0,
        half,
        1,
        REPONSE,
        "L'invention de l'écriture (3300 av. J.-C.)",
    );
    els.push(q);
    els.push(a);
    footer(&mut els, w, h);
    doc("Frise chronologique", w, h, Paper::Blank, els)
}

fn methode() -> Document {
    let cw = A4W - 2.0 * M;
    let mut els = vec![];
    let pic = header_pic(
        A4W,
        ArtSource::Workyt,
        "conseils-methodes",
        84.0,
        Some(ORANGE),
    );
    let mut y = header(
        &mut els,
        A4W,
        "Méthode · Collège",
        "Bien apprendre une leçon",
        "Cinq étapes pour retenir vraiment, sans y passer la nuit",
        pic,
        ORANGE_DARK,
        0xFFE9D9,
    );
    let steps = [
        (
            "Je lis la leçon en entier",
            "Je repère le titre et les grandes parties.",
        ),
        (
            "Je surligne l'essentiel",
            "Définitions, dates, mots clés : pas plus !",
        ),
        (
            "Je fais ma fiche",
            "Avec mes mots, en encadrés : définition, exemple.",
        ),
        (
            "Je me teste",
            "Je cache la fiche et je réponds (bouton Réviser).",
        ),
        (
            "Je revois plus tard",
            "Le lendemain, puis trois jours après, puis une semaine.",
        ),
    ];
    let pad = 20.0;
    let gap = 24.0;
    let card_h = boxed_h(2, false, BODY, pad);
    for (i, (head, s)) in steps.iter().enumerate() {
        let cy = y + card_h * 0.5;
        if i + 1 < steps.len() {
            els.push(line(
                M + 24.0,
                cy,
                0.0,
                card_h + gap,
                Rgba::hex(0xFFD7A8),
                4.0,
            ));
        }
        els.push(shape(
            ShapeKind::Ellipse,
            M,
            cy - 24.0,
            48.0,
            48.0,
            Some(ORANGE),
            None,
            0.0,
        ));
        els.push(centered(title(
            M,
            cy - 15.0,
            48.0,
            &format!("{}", i + 1),
            24.0,
            WHITE,
        )));
        let mut t = props(
            &format!("**{head}**\n{s}"),
            "Montserrat",
            BODY,
            INK,
            BODY_LH,
        );
        t.fill = Some(WHITE);
        t.stroke = Some(LINE);
        t.radius = 14.0;
        t.padding = pad;
        els.push(Element::new(M + 68.0, y, cw - 68.0, card_h, Kind::Text(t)));
        y += card_h + gap;
    }
    y += 10.0;
    let e = boxed(M, y, cw, 2, ASTUCE, "Un peu chaque jour vaut mieux que tout la veille : ton cerveau retient mieux en plusieurs fois.");
    y += e.h + 30.0;
    els.push(e);
    els.push(title(M, y, 500.0, "Avant le contrôle", 24.0, INK));
    y += 46.0;
    let checks = [
        "J'ai fait ma fiche",
        "Je me suis testé",
        "J'ai revu mes erreurs",
    ];
    let col = cw / 3.0;
    for (i, c) in checks.iter().enumerate() {
        let x = M + i as f32 * col;
        els.push(shape(
            ShapeKind::Rect,
            x,
            y,
            24.0,
            24.0,
            Some(WHITE),
            Some(ORANGE),
            7.0,
        ));
        els.push(text(
            x + 36.0,
            y + 1.0,
            col - 40.0,
            1,
            c,
            "Montserrat",
            16.0,
            INK,
        ));
    }
    footer(&mut els, A4W, A4H);
    doc("Bien apprendre une leçon", A4W, A4H, Paper::Blank, els)
}

fn vocab() -> Document {
    let mut els = vec![];
    let pic = header_pic(A4W, ArtSource::Workyt, "langues", 80.0, Some(SKY));
    let mut y = header(
        &mut els,
        A4W,
        "Anglais · 6e",
        "At school · À l'école",
        "Dis le mot anglais, puis la traduction avant de la révéler",
        pic,
        Rgba::hex(0x1F6F95),
        0xE6F5FB,
    );
    let half = (A4W - 2.0 * M) * 0.5;
    for (x, s) in [(M + 24.0, "ENGLISH"), (M + half + 24.0, "FRANÇAIS")] {
        let mut t = text(x, y, 200.0, 1, s, "Montserrat", 11.5, INK2);
        if let Kind::Text(p) = &mut t.kind {
            p.bold = true;
            p.letter_spacing = 1.5;
        }
        els.push(t);
    }
    y += 28.0;
    let pairs = [
        ("a school", "une école"),
        ("a classroom", "une salle de classe"),
        ("a teacher", "un professeur"),
        ("a pupil", "un élève"),
        ("a schoolbag", "un cartable"),
        ("a pencil case", "une trousse"),
        ("a rubber", "une gomme"),
        ("homework", "les devoirs"),
        ("to learn", "apprendre"),
        ("break time", "la récréation"),
    ];
    for (i, (en, fr)) in pairs.iter().enumerate() {
        let fill = if i % 2 == 0 {
            WHITE
        } else {
            Rgba::hex(0xFBF6EE)
        };
        els.push(shape(
            ShapeKind::Rect,
            M,
            y,
            A4W - 2.0 * M,
            54.0,
            Some(fill),
            Some(LINE),
            12.0,
        ));
        els.push(text(
            M + 24.0,
            y + 14.0,
            half - 48.0,
            1,
            en,
            "Montserrat",
            18.0,
            INK,
        ));
        els.push(text(
            M + half - 18.0,
            y + 14.0,
            24.0,
            1,
            "→",
            "Montserrat",
            18.0,
            Rgba::hex(0xB9B2A8),
        ));
        let mut f = text(
            M + half + 24.0,
            y + 14.0,
            half - 48.0,
            1,
            fr,
            "Montserrat",
            18.0,
            ORANGE_DARK,
        );
        f.quiz = true;
        els.push(f);
        y += 62.0;
    }
    y += 8.0;
    els.push(boxed(M, y, A4W - 2.0 * M, 2, ASTUCE, "Lis chaque mot **à voix haute** : on retient mieux ce qu'on entend.\nRévise trois mots par jour plutôt que tout d'un coup."));
    footer(&mut els, A4W, A4H);
    doc("Vocabulaire", A4W, A4H, Paper::Blank, els)
}

fn second_degre() -> Document {
    let cw = A4W - 2.0 * M;
    let mut els = vec![];
    let pic = header_pic(A4W, ArtSource::Workyt, "fonctions", 84.0, Some(ORANGE));
    let mut y = header(
        &mut els,
        A4W,
        "Maths · 1re",
        "Le second degré",
        "Résoudre ax² + bx + c = 0, avec a ≠ 0",
        pic,
        ORANGE_DARK,
        0xFFE9D9,
    );

    let e = boxed(M, y, cw, 2, DEF, "Une **équation du second degré** s'écrit ax² + bx + c = 0 avec a ≠ 0. Ses solutions sont les **racines** du trinôme.");
    y += e.h + 18.0;
    els.push(e);

    // La formule est posée dans la place laissée libre par les lignes vides.
    let e = boxed(
        M,
        y,
        cw,
        3,
        ("Le discriminant", 0xEAF8E2, GREEN),
        "On calcule toujours d'abord :\n\n",
    );
    els.push(e.clone());
    els.push(math(
        M + 60.0,
        y + 22.0 + PAD + 26.0,
        cw - 120.0,
        42.0,
        r"\Delta = b^2 - 4ac",
        INK,
    ));
    y += e.h + 18.0;

    let col = (cw - 28.0) / 3.0;
    let cases = [
        (
            "Δ > 0",
            0xFFF3E8,
            ORANGE,
            "Deux racines :\n\n\n",
            Some(r"x = \frac{-b \pm \sqrt{\Delta}}{2a}"),
        ),
        (
            "Δ = 0",
            0xFFF6D9,
            HONEY,
            "Une racine double :\n\n\n",
            Some(r"x_0 = \frac{-b}{2a}"),
        ),
        (
            "Δ < 0",
            0xE6F5FB,
            SKY,
            "Aucune racine\nréelle : le trinôme\ngarde le signe\nde a.",
            None,
        ),
    ];
    let mut h = 0.0;
    for (i, (label, fill, accent, txt, f)) in cases.iter().enumerate() {
        let x = M + i as f32 * (col + 14.0);
        let b = boxed_s(x, y, col, 4, (label, *fill, *accent), txt, 15.0);
        h = b.h;
        els.push(b);
        if let Some(f) = f {
            els.push(math(
                x + 14.0,
                y + 22.0 + PAD + 24.0,
                col - 28.0,
                62.0,
                f,
                INK,
            ));
        }
    }
    y += h + 18.0;

    let e = boxed(M, y, cw, 3, ("Exemple", 0xE6F5FB, SKY), "Résoudre x² - 5x + 6 = 0.\nΔ = (-5)² - 4 × 1 × 6 = 25 - 24 = 1, donc Δ > 0 : deux racines.\nx = (5 - 1) / 2 = **2** et x = (5 + 1) / 2 = **3**.");
    y += e.h + 18.0;
    els.push(e);
    let e = boxed(
        M,
        y,
        cw,
        1,
        ATTENTION,
        "Vérifie que a ≠ 0 : sinon, ce n'est pas une équation du second degré !",
    );
    y += e.h + 18.0;
    els.push(e);
    card(
        &mut els,
        y,
        cw,
        2,
        "Combien de racines a x² + x + 1 = 0 ?",
        "Aucune : Δ = 1 - 4 = -3, donc Δ < 0.",
    );
    footer(&mut els, A4W, A4H);
    doc("Le second degré", A4W, A4H, Paper::Blank, els)
}

fn formulaire() -> Document {
    let cw = A4W - 2.0 * M;
    let mut els = vec![];
    let pic = header_pic(A4W, ArtSource::Workyt, "physique", 84.0, Some(ORANGE));
    let mut y = header(
        &mut els,
        A4W,
        "Physique-chimie · Tle",
        "Mécanique : les formules",
        "Le nom, la formule et les unités ; la formule se cache en révision",
        pic,
        ORANGE_DARK,
        0xFFE9D9,
    );
    let cards = [
        (
            "Vitesse moyenne",
            r"v = \frac{d}{t}",
            "v en m/s · d en m · t en s",
        ),
        (
            "Poids",
            r"P = m \times g",
            "P en N · m en kg · g = 9,8 N/kg",
        ),
        (
            "Énergie cinétique",
            r"E_c = \frac{1}{2} m v^2",
            "Ec en J · m en kg · v en m/s",
        ),
        ("Énergie potentielle", r"E_p = m g h", "Ep en J · h en m"),
        (
            "Quantité de mouvement",
            r"\vec{p} = m \vec{v}",
            "p en kg·m/s",
        ),
        (
            "2e loi de Newton",
            r"\sum \vec{F} = m \vec{a}",
            "F en N · a en m/s²",
        ),
        (
            "Travail d'une force",
            r"W = F \times d \times \cos\alpha",
            "W en J · F en N · d en m",
        ),
        ("Puissance", r"P = \frac{E}{t}", "P en W · E en J · t en s"),
    ];
    let half = (cw - 16.0) * 0.5;
    let ch = 142.0;
    for (i, (name, f, units)) in cards.iter().enumerate() {
        let x = M + (i % 2) as f32 * (half + 16.0);
        let cy = y + (i / 2) as f32 * (ch + 14.0);
        els.push(shape(
            ShapeKind::Rect,
            x,
            cy,
            half,
            ch,
            Some(WHITE),
            Some(LINE),
            14.0,
        ));
        els.push(shape(
            ShapeKind::Rect,
            x,
            cy + 16.0,
            4.0,
            22.0,
            Some(ORANGE),
            None,
            2.0,
        ));
        let mut n = text(
            x + 18.0,
            cy + 16.0,
            half - 36.0,
            1,
            name,
            "Montserrat",
            15.0,
            INK,
        );
        if let Kind::Text(t) = &mut n.kind {
            t.bold = true;
        }
        els.push(n);
        // Même taille de caractères pour toutes : une fraction a besoin de plus de hauteur.
        let fh = if f.contains(r"\frac") {
            60.0
        } else if f.contains(r"\sum") {
            44.0
        } else {
            34.0
        };
        let mut m = math(
            x + 18.0,
            cy + 46.0 + (60.0 - fh) * 0.5,
            half - 36.0,
            fh,
            f,
            ORANGE_DARK,
        );
        m.quiz = true;
        els.push(m);
        els.push(centered(text(
            x + 18.0,
            cy + ch - 32.0,
            half - 36.0,
            1,
            units,
            "Montserrat",
            12.5,
            INK2,
        )));
    }
    y += 4.0 * (ch + 14.0) + 4.0;
    els.push(boxed(M, y, cw, 2, ASTUCE, "Vérifie toujours les **unités** : une formule juste avec de mauvaises unités donne un résultat faux. Pense à convertir les km/h en m/s (÷ 3,6)."));
    footer(&mut els, A4W, A4H);
    doc("Formulaire de mécanique", A4W, A4H, Paper::Blank, els)
}

fn dissertation() -> Document {
    let cw = A4W - 2.0 * M;
    let mut els = vec![];
    let pic = header_pic(A4W, ArtSource::Workyt, "philosophie", 84.0, Some(ORANGE));
    let mut y = header(
        &mut els,
        A4W,
        "Philosophie · Tle",
        "Plan de dissertation",
        "Sujet : « Peut-on être libre sans les autres ? »",
        pic,
        ORANGE_DARK,
        0xFFE9D9,
    );
    let e = boxed(M, y, cw, 2, ("Problématique", 0xFFF3E8, ORANGE), "Les autres **limitent-ils** ma liberté, ou bien sont-ils la **condition** pour que je devienne vraiment libre ?");
    y += e.h + 20.0;
    els.push(e);
    let parts = [
        ("I", "Thèse", "**Les autres semblent limiter ma liberté**\n- Les lois et les règles m'imposent des contraintes.\n- Sartre : « L'enfer, c'est les autres » (Huis clos)."),
        ("II", "Antithèse", "**Mais sans les autres, je ne peux pas être libre**\n- C'est par l'éducation que j'apprends à choisir.\n- Rousseau : obéir à la loi qu'on s'est donnée, c'est être libre."),
        ("III", "Dépassement", "**La liberté se construit avec les autres**\n- Être libre, c'est agir parmi les autres, pas seul.\n- Arendt : la liberté naît de l'action commune."),
    ];
    for (n, label, txt) in parts {
        let b = boxed(M + 64.0, y, cw - 64.0, 3, (label, 0xFFFFFF, ORANGE), txt);
        let h = b.h;
        els.push(shape(
            ShapeKind::Ellipse,
            M,
            y + h * 0.5 - 24.0,
            48.0,
            48.0,
            Some(ORANGE),
            None,
            0.0,
        ));
        els.push(centered(title(M, y + h * 0.5 - 15.0, 48.0, n, 22.0, WHITE)));
        els.push(b);
        y += h + 16.0;
    }
    y += 4.0;
    let e = boxed(M, y, cw, 2, ("Conclusion", 0xFFF6D9, HONEY), "Je réponds clairement à la problématique, puis j'ouvre sur une autre question (par exemple : la liberté d'expression).");
    y += e.h + 18.0;
    els.push(e);
    els.push(boxed(M, y, cw, 2, ASTUCE, "Dans chaque partie : une idée, un argument, un exemple ou un auteur. Des phrases de transition relient les parties."));
    footer(&mut els, A4W, A4H);
    doc("Plan de dissertation", A4W, A4H, Paper::Blank, els)
}

fn fiche_lecture() -> Document {
    let cw = A4W - 2.0 * M;
    let mut els = vec![];
    let pic = header_pic(A4W, ArtSource::Workyt, "litterature", 84.0, Some(ORANGE));
    let mut y = header(
        &mut els,
        A4W,
        "Français · 1re",
        "Les Fleurs du mal",
        "Charles Baudelaire · 1857 · poésie",
        pic,
        ORANGE_DARK,
        0xFFE9D9,
    );
    let col = (cw - 28.0) / 3.0;
    let infos = [
        ("Auteur", "Charles Baudelaire\n(1821 - 1867)"),
        ("Mouvement", "Entre romantisme\net symbolisme"),
        ("Parcours du bac", "Alchimie poétique :\nla boue et l'or"),
    ];
    let mut h = 0.0;
    for (i, (label, txt)) in infos.iter().enumerate() {
        let b = boxed_s(
            M + i as f32 * (col + 14.0),
            y,
            col,
            2,
            (label, 0xFFFFFF, ORANGE),
            txt,
            15.0,
        );
        h = b.h;
        els.push(b);
    }
    y += h + 18.0;
    let e = boxed(M, y, cw, 3, ("De quoi ça parle ?", 0xFFF3E8, ORANGE), "Un recueil de poèmes en six parties. Le poète est déchiré entre le **spleen** (l'ennui, l'angoisse) et l'**idéal** (la beauté, l'élévation). Il transforme la laideur du monde en beauté.");
    y += e.h + 18.0;
    els.push(e);
    let half = (cw - 18.0) * 0.5;
    let a = boxed(M, y, half, 4, ("Thèmes", 0xFFF6D9, HONEY), "- le spleen et l'ennui\n- l'idéal et la beauté\n- Paris, la ville moderne\n- la mort et le temps");
    let b = boxed(
        M + half + 18.0,
        y,
        half,
        4,
        ("Procédés", 0xE6F5FB, SKY),
        "- le sonnet, l'alexandrin\n- les correspondances\n- les antithèses\n- les allégories",
    );
    y += a.h + 28.0;
    els.push(a);
    els.push(b);
    els.push(art_el(
        ArtSource::Workyt,
        "remarque",
        M,
        y + 2.0,
        28.0,
        Some(ORANGE),
    ));
    els.push(title(
        M + 38.0,
        y,
        500.0,
        "Citations à connaître",
        24.0,
        INK,
    ));
    y += 44.0;
    for (txt, from) in [
        (
            "« Tu m'as donné ta boue et j'en ai fait de l'or. »",
            "Projet d'épilogue",
        ),
        (
            "« Je suis comme le roi d'un pays pluvieux »",
            "Spleen (LXXVII)",
        ),
        (
            "« Homme libre, toujours tu chériras la mer ! »",
            "L'Homme et la mer",
        ),
    ] {
        let e = boxed(
            M,
            y,
            cw,
            2,
            ("Citation", 0xFFFFFF, ORANGE),
            &format!("**{txt}**\n{from}"),
        );
        y += e.h + 14.0;
        els.push(e);
    }
    footer(&mut els, A4W, A4H);
    doc("Fiche de lecture", A4W, A4H, Paper::Blank, els)
}

fn dates() -> Document {
    let cw = A4W - 2.0 * M;
    let mut els = vec![];
    let pic = header_pic(A4W, ArtSource::Workyt, "histoire", 72.0, Some(ORANGE));
    let mut y = header(
        &mut els,
        A4W,
        "Histoire · Tle",
        "La guerre froide",
        "1947 - 1991 : deux blocs face à face",
        pic,
        ORANGE_DARK,
        0xFFE9D9,
    );
    let events = [
        ("1947", "Doctrine Truman : contenir le communisme"),
        ("1948", "Blocus de Berlin par l'URSS (jusqu'en 1949)"),
        ("1949", "Création de l'OTAN ; la Chine devient communiste"),
        ("1955", "Pacte de Varsovie autour de l'URSS"),
        ("1961", "Construction du mur de Berlin"),
        ("1962", "Crise des missiles de Cuba"),
        ("1989", "Chute du mur de Berlin"),
        ("1991", "Disparition de l'URSS : fin de la guerre froide"),
    ];
    y += 6.0;
    let pitch = 62.0;
    els.push(line(
        M + 140.0,
        y + 17.0,
        0.0,
        pitch * (events.len() - 1) as f32,
        Rgba::hex(0xFFD7A8),
        4.0,
    ));
    for (d, ev) in events {
        els.push(shape(
            ShapeKind::Rect,
            M,
            y,
            108.0,
            34.0,
            Some(Rgba::hex(0xFFE9D9)),
            None,
            17.0,
        ));
        let mut t = centered(text(
            M,
            y + 6.0,
            108.0,
            1,
            &format!("**{d}**"),
            "Montserrat",
            16.0,
            ORANGE_DARK,
        ));
        t.quiz = true;
        els.push(t);
        els.push(shape(
            ShapeKind::Ellipse,
            M + 132.0,
            y + 9.0,
            16.0,
            16.0,
            Some(ORANGE),
            Some(WHITE),
            0.0,
        ));
        els.push(text(
            M + 166.0,
            y + 6.0,
            cw - 166.0,
            1,
            ev,
            "Montserrat",
            16.0,
            INK,
        ));
        y += pitch;
    }
    y += 8.0;
    let half = (cw - 18.0) * 0.5;
    let a = boxed(M, y, half, 3, DEF, "**Guerre froide** : affrontement\nindirect entre les États-Unis\net l'URSS, sans guerre directe.");
    let b = boxed(M + half + 18.0, y, half, 3, ("Notion", 0xE6F5FB, SKY), "**Monde bipolaire** : le monde\nest partagé en deux blocs,\nchacun autour d'une puissance.");
    y += a.h + 18.0;
    els.push(a);
    els.push(b);
    els.push(boxed(M, y, cw, 2, ASTUCE, "Pour chaque date, retiens **qui**, **où** et **pourquoi c'est important**. Cache les dates avec le bouton Réviser et retrouve-les."));
    footer(&mut els, A4W, A4H);
    doc("La guerre froide", A4W, A4H, Paper::Blank, els)
}

fn vierge() -> Document {
    doc("Nouvelle fiche", A4W, A4H, Paper::Blank, vec![])
}

fn paysage() -> Document {
    doc("Nouvelle fiche", A4H, A4W, Paper::Blank, vec![])
}

fn cahier() -> Document {
    let x0 = seyes(3) + 10.0;
    doc(
        "Ma page de cahier",
        A4W,
        A4H,
        Paper::Seyes,
        vec![text(
            x0,
            seyes(1) - 40.0,
            500.0,
            1,
            "Le titre de ma leçon",
            "Playwrite FR Moderne",
            28.0,
            BLUE_INK,
        )],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_build_and_roundtrip() {
        for t in TEMPLATES {
            let d = (t.build)();
            assert!(!d.pages.is_empty(), "{}", t.id);
            let back = Document::from_json(&d.to_json()).unwrap();
            assert_eq!(back.pages[0].elements.len(), d.pages[0].elements.len());
        }
    }

    /// Avec le vrai moteur de texte : aucun texte ne déborde de la place prévue
    /// (sinon il chevaucherait l'encadré suivant), et tout tient dans la page.
    #[test]
    fn textes_des_modeles_a_leur_place() {
        let ctx = egui::Context::default();
        let mut frame = || {
            ctx.run_ui(Default::default(), |_| {})
                .textures_delta
                .clear()
        };
        frame();
        crate::fonts::FontBook::install(&ctx);
        frame();
        let painter = egui::Painter::new(
            ctx.clone(),
            egui::LayerId::background(),
            egui::Rect::EVERYTHING,
        );
        for t in TEMPLATES {
            let d = (t.build)();
            let page = &d.pages[0];
            for e in &page.elements {
                if let Kind::Text(p) = &e.kind {
                    let h = crate::flow::measure(&painter, e);
                    assert!(
                        h <= e.h + 1.0,
                        "{} : « {} » mesure {h:.1} pour {:.1} prévus",
                        t.id,
                        p.text,
                        e.h
                    );
                }
                assert!(
                    e.y + e.h <= d.height - 20.0 && e.x + e.w <= d.width - 20.0 && e.y >= 0.0,
                    "{} : élément hors page ({}, {}, {}, {})",
                    t.id,
                    e.x,
                    e.y,
                    e.w,
                    e.h
                );
            }
        }
    }
}
