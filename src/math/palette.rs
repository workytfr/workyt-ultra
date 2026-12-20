//! Catalogue des briques de formule : on les cherche par leur nom (« fraction »,
//! « racine », « intégrale », « vecteur », « réaction »…) et on les glisse dans la formule.
//! `{}` = case vide à remplir.

pub struct Item {
    pub label: &'static str,
    /// Mots-clés supplémentaires pour la recherche (synonymes, niveau, matière).
    pub keys: &'static str,
    pub latex: &'static str,
}

pub struct Category {
    pub id: &'static str,
    pub label: &'static str,
    pub items: &'static [Item],
}

const fn it(label: &'static str, keys: &'static str, latex: &'static str) -> Item {
    Item { label, keys, latex }
}

pub static CATEGORIES: &[Category] = &[
    Category {
        id: "base",
        label: "Essentiels",
        items: &[
            it(
                "Fraction",
                "diviser quotient numerateur denominateur sur",
                "\\frac{}{}",
            ),
            it("Puissance", "exposant carre cube au carre elever", "{}^{}"),
            it("Au carré", "carre puissance 2", "{}^{2}"),
            it("Indice", "en bas indice suite u_n", "{}_{}"),
            it("Racine carrée", "racine sqrt", "\\sqrt{}"),
            it("Racine n-ième", "racine cubique nieme", "\\sqrt[3]{}"),
            it("Parenthèses", "parenthese bracket", "\\left( {} \\right)"),
            it("Crochets", "crochet intervalle", "\\left[ {} \\right]"),
            it("Accolades", "accolade ensemble", "\\left\\{ {} \\right\\}"),
            it("Valeur absolue", "absolue module", "\\left| {} \\right|"),
            it("Fois", "multiplier produit croix multiplication", "\\times"),
            it("Divisé", "division diviser", "\\div"),
            it("Point (produit)", "multiplier point scalaire", "\\cdot"),
            it("Plus ou moins", "plus moins pm", "\\pm"),
            it("Différent", "different pas egal", "\\neq"),
            it(
                "Environ égal",
                "approximativement environ approx",
                "\\approx",
            ),
            it("Inférieur ou égal", "inferieur plus petit", "\\leq"),
            it("Supérieur ou égal", "superieur plus grand", "\\geq"),
            it("Infini", "infini infty", "\\infty"),
            it("Pi", "pi cercle 3,14", "\\pi"),
            it("Pourcentage", "pourcent", "\\%"),
            it("Degré", "degre angle temperature", "^{\\circ}"),
            it("Texte", "mot phrase ecrire", "\\text{texte}"),
        ],
    },
    Category {
        id: "algebre",
        label: "Algèbre",
        items: &[
            it(
                "Équation du 2nd degré",
                "second degre trinome polynome",
                "ax^{2}+bx+c=0",
            ),
            it("Discriminant", "delta discriminant", "\\Delta=b^{2}-4ac"),
            it(
                "Racines du trinôme",
                "solutions formule quadratique",
                "x=\\frac{-b\\pm\\sqrt{\\Delta}}{2a}",
            ),
            it(
                "Identité (a+b)²",
                "identite remarquable carre somme",
                "(a+b)^{2}=a^{2}+2ab+b^{2}",
            ),
            it(
                "Identité (a−b)²",
                "identite remarquable carre difference",
                "(a-b)^{2}=a^{2}-2ab+b^{2}",
            ),
            it(
                "Identité (a+b)(a−b)",
                "identite remarquable difference carres",
                "(a+b)(a-b)=a^{2}-b^{2}",
            ),
            it(
                "Système de 2 équations",
                "systeme equations accolade",
                "\\begin{cases}{} \\\\ {}\\end{cases}",
            ),
            it(
                "Système de 3 équations",
                "systeme equations",
                "\\begin{cases}{} \\\\ {} \\\\ {}\\end{cases}",
            ),
            it(
                "Fonction par morceaux",
                "definie par morceaux cas",
                "f(x)=\\begin{cases}{} & \\text{si } {} \\\\ {} & \\text{sinon}\\end{cases}",
            ),
            it(
                "Calcul aligné",
                "egalites alignees etapes",
                "\\begin{aligned}{} & ={} \\\\ & ={}\\end{aligned}",
            ),
            it(
                "Logarithme",
                "log ln logarithme neperien",
                "\\ln\\left( {} \\right)",
            ),
            it("Exponentielle", "exp e puissance", "e^{}"),
            it(
                "Coefficient binomial",
                "combinaison parmi binome",
                "\\binom{}{}",
            ),
            it("Factorielle", "factorielle", "{}!"),
            it(
                "Partie entière",
                "partie entiere floor",
                "\\left\\lfloor {} \\right\\rfloor",
            ),
            it("Proportionnel", "proportionnalite", "\\propto"),
            it(
                "Modulo / congruence",
                "congru modulo arithmetique",
                "a\\equiv b\\ (\\text{mod } n)",
            ),
        ],
    },
    Category {
        id: "analyse",
        label: "Analyse",
        items: &[
            it("Limite", "lim limite tend vers", "\\lim_{x\\to {}} {}"),
            it(
                "Limite en l'infini",
                "lim infini",
                "\\lim_{x\\to+\\infty} {}",
            ),
            it("Dérivée f′", "derivee prime", "f'(x)"),
            it(
                "Dérivée df/dx",
                "derivee leibniz differentielle",
                "\\frac{d{}}{d{}}",
            ),
            it(
                "Dérivée seconde",
                "derivee seconde",
                "\\frac{d^{2}{}}{d{}^{2}}",
            ),
            it(
                "Dérivée partielle",
                "partielle physique",
                "\\frac{\\partial {}}{\\partial {}}",
            ),
            it(
                "Intégrale",
                "integrale primitive aire",
                "\\int_{}^{} {}\\,dx",
            ),
            it(
                "Intégrale simple",
                "integrale indefinie primitive",
                "\\int {}\\,dx",
            ),
            it("Intégrale double", "integrale double", "\\iint {}"),
            it(
                "Intégrale sur un contour",
                "circulation contour",
                "\\oint {}",
            ),
            it("Somme ∑", "somme sigma serie", "\\sum_{k=0}^{n} {}"),
            it("Produit ∏", "produit pi", "\\prod_{k=1}^{n} {}"),
            it("Suite uₙ", "suite recurrence", "u_{n+1}={}"),
            it(
                "Intervalle",
                "intervalle crochets",
                "\\left[ {};{} \\right]",
            ),
            it("Fonction f : x ↦", "fonction associe", "f:x\\mapsto {}"),
            it("Composée", "rond composition", "g\\circ f"),
            it("Tend vers", "tend fleche", "\\to"),
            it("Nabla", "gradient", "\\nabla"),
        ],
    },
    Category {
        id: "geo",
        label: "Géométrie",
        items: &[
            it("Vecteur", "vecteur fleche", "\\vec{}"),
            it("Vecteur AB", "vecteur deux points", "\\overrightarrow{AB}"),
            it(
                "Coordonnées",
                "coordonnees vecteur colonne",
                "\\begin{pmatrix}{} \\\\ {}\\end{pmatrix}",
            ),
            it("Norme", "norme longueur", "\\left\\| {} \\right\\|"),
            it("Produit scalaire", "scalaire", "\\vec{u}\\cdot\\vec{v}"),
            it("Angle", "angle chapeau", "\\widehat{ABC}"),
            it("Segment / barre", "segment barre moyenne", "\\overline{AB}"),
            it("Perpendiculaire", "perpendiculaire orthogonal", "\\perp"),
            it("Parallèle", "parallele", "\\parallel"),
            it("Triangle", "triangle", "\\triangle"),
            it(
                "Pythagore",
                "theoreme pythagore triangle rectangle hypotenuse",
                "BC^{2}=AB^{2}+AC^{2}",
            ),
            it(
                "Thalès",
                "theoreme thales proportion",
                "\\frac{AM}{AB}=\\frac{AN}{AC}=\\frac{MN}{BC}",
            ),
            it(
                "Cosinus",
                "cos trigonometrie adjacent",
                "\\cos\\left( {} \\right)",
            ),
            it(
                "Sinus",
                "sin trigonometrie oppose",
                "\\sin\\left( {} \\right)",
            ),
            it("Tangente", "tan trigonometrie", "\\tan\\left( {} \\right)"),
            it(
                "SOH CAH TOA",
                "trigonometrie triangle rectangle",
                "\\cos\\hat{A}=\\frac{\\text{adjacent}}{\\text{hypoténuse}}",
            ),
            it(
                "Aire du disque",
                "aire cercle disque",
                "\\mathcal{A}=\\pi r^{2}",
            ),
            it(
                "Périmètre du cercle",
                "perimetre circonference",
                "P=2\\pi r",
            ),
            it(
                "Volume de la sphère",
                "volume boule",
                "V=\\frac{4}{3}\\pi r^{3}",
            ),
        ],
    },
    Category {
        id: "ensembles",
        label: "Ensembles et logique",
        items: &[
            it("Appartient", "appartient element", "\\in"),
            it("N'appartient pas", "appartient pas", "\\notin"),
            it("Réels ℝ", "reels ensemble", "\\mathbb{R}"),
            it("Entiers naturels ℕ", "naturels entiers", "\\mathbb{N}"),
            it("Entiers relatifs ℤ", "relatifs entiers", "\\mathbb{Z}"),
            it("Rationnels ℚ", "rationnels", "\\mathbb{Q}"),
            it("Complexes ℂ", "complexes", "\\mathbb{C}"),
            it("Inclus", "inclusion sous ensemble", "\\subset"),
            it("Union", "union reunion", "\\cup"),
            it("Intersection", "intersection inter", "\\cap"),
            it("Ensemble vide", "vide", "\\emptyset"),
            it("Pour tout", "quel que soit quantificateur", "\\forall"),
            it("Il existe", "existe quantificateur", "\\exists"),
            it("Implique", "implication donc", "\\Rightarrow"),
            it(
                "Équivaut",
                "equivalence si et seulement si",
                "\\Leftrightarrow",
            ),
            it("Probabilité", "proba evenement", "P\\left( {} \\right)"),
            it(
                "Probabilité conditionnelle",
                "proba sachant",
                "P_{}\\left( {} \\right)",
            ),
            it("Contraire", "evenement contraire barre", "\\overline{A}"),
            it(
                "Espérance",
                "esperance moyenne",
                "E(X)=\\sum_{i} x_{i}\\,p_{i}",
            ),
            it(
                "Moyenne x̄",
                "moyenne statistiques",
                "\\bar{x}=\\frac{1}{n}\\sum_{i=1}^{n} x_{i}",
            ),
            it(
                "Écart type",
                "ecart type sigma variance",
                "\\sigma=\\sqrt{V(X)}",
            ),
        ],
    },
    Category {
        id: "matrices",
        label: "Matrices et tableaux",
        items: &[
            it(
                "Matrice 2×2",
                "matrice tableau",
                "\\begin{pmatrix}{} & {} \\\\ {} & {}\\end{pmatrix}",
            ),
            it(
                "Matrice 3×3",
                "matrice",
                "\\begin{pmatrix}{} & {} & {} \\\\ {} & {} & {} \\\\ {} & {} & {}\\end{pmatrix}",
            ),
            it(
                "Matrice crochets",
                "matrice crochets",
                "\\begin{bmatrix}{} & {} \\\\ {} & {}\\end{bmatrix}",
            ),
            it(
                "Déterminant",
                "determinant",
                "\\begin{vmatrix}{} & {} \\\\ {} & {}\\end{vmatrix}",
            ),
            it(
                "Vecteur colonne 3D",
                "colonne coordonnees espace",
                "\\begin{pmatrix}{} \\\\ {} \\\\ {}\\end{pmatrix}",
            ),
        ],
    },
    Category {
        id: "grec",
        label: "Lettres grecques",
        items: &[
            it("alpha α", "alpha", "\\alpha"),
            it("bêta β", "beta", "\\beta"),
            it("gamma γ", "gamma", "\\gamma"),
            it("delta δ", "delta", "\\delta"),
            it("Delta Δ", "delta variation", "\\Delta"),
            it("epsilon ε", "epsilon", "\\varepsilon"),
            it("thêta θ", "theta angle", "\\theta"),
            it("lambda λ", "lambda longueur d'onde", "\\lambda"),
            it("mu μ", "mu micro", "\\mu"),
            it("nu ν", "nu frequence", "\\nu"),
            it("pi π", "pi", "\\pi"),
            it("rho ρ", "rho masse volumique", "\\rho"),
            it("sigma σ", "sigma", "\\sigma"),
            it("tau τ", "tau constante de temps", "\\tau"),
            it("phi φ", "phi", "\\varphi"),
            it("oméga ω", "omega pulsation", "\\omega"),
            it("Oméga Ω", "omega ohm resistance", "\\Omega"),
        ],
    },
    Category {
        id: "physique",
        label: "Physique",
        items: &[
            it(
                "Vitesse moyenne",
                "vitesse distance temps",
                "v=\\frac{d}{t}",
            ),
            it(
                "Vitesse instantanée",
                "vitesse derivee position",
                "\\vec{v}=\\frac{d\\vec{OM}}{dt}",
            ),
            it(
                "2e loi de Newton",
                "newton force masse acceleration",
                "\\sum\\vec{F}=m\\vec{a}",
            ),
            it("Poids", "poids gravite pesanteur", "P=m\\times g"),
            it(
                "Énergie cinétique",
                "energie cinetique",
                "E_{c}=\\frac{1}{2}mv^{2}",
            ),
            it(
                "Énergie potentielle",
                "energie potentielle pesanteur",
                "E_{pp}=mgz",
            ),
            it("E = mc²", "einstein relativite masse energie", "E=mc^{2}"),
            it(
                "Loi d'Ohm",
                "ohm tension intensite resistance",
                "U=R\\times I",
            ),
            it(
                "Puissance électrique",
                "puissance tension intensite",
                "P=U\\times I",
            ),
            it(
                "Énergie électrique",
                "energie puissance temps",
                "E=P\\times \\Delta t",
            ),
            it(
                "Masse volumique",
                "masse volumique densite",
                "\\rho=\\frac{m}{V}",
            ),
            it("Pression", "pression force surface", "P=\\frac{F}{S}"),
            it(
                "Gravitation universelle",
                "attraction gravitationnelle",
                "F=G\\frac{m_{A}m_{B}}{d^{2}}",
            ),
            it(
                "Période et fréquence",
                "frequence periode",
                "f=\\frac{1}{T}",
            ),
            it("Longueur d'onde", "onde celerite", "\\lambda=\\frac{c}{f}"),
            it("Énergie d'un photon", "photon planck", "E=h\\nu"),
            it("Variation Δ", "variation delta", "\\Delta {}"),
            it(
                "Valeur moyenne ⟨⟩",
                "moyenne crochets",
                "\\left\\langle {} \\right\\rangle",
            ),
            it("h barre", "planck reduite quantique", "\\hbar"),
            it(
                "Notation scientifique",
                "puissance de dix scientifique",
                "{}\\times10^{}",
            ),
            it(
                "Unité",
                "unite metre seconde",
                "\\text{m}\\cdot\\text{s}^{-1}",
            ),
            it(
                "Degré Celsius",
                "temperature celsius",
                "{}^{\\circ}\\text{C}",
            ),
            it("Ohm Ω", "ohm resistance unite", "\\Omega"),
        ],
    },
    Category {
        id: "chimie",
        label: "Chimie",
        items: &[
            it(
                "Réaction chimique",
                "equation reaction bilan",
                "\\ce{2H2 + O2 -> 2H2O}",
            ),
            it("Flèche de réaction", "fleche donne produit", "\\rightarrow"),
            it(
                "Équilibre",
                "equilibre double fleche reversible",
                "\\rightleftharpoons",
            ),
            it(
                "Flèche avec condition",
                "fleche chaleur catalyseur",
                "\\xrightarrow{}",
            ),
            it("Eau H₂O", "eau molecule", "\\ce{H2O}"),
            it("Dioxyde de carbone", "co2 carbone", "\\ce{CO2}"),
            it("Ion", "ion charge cation anion", "\\ce{Na+}"),
            it("Ion sulfate", "sulfate ion", "\\ce{SO4^2-}"),
            it("Ion oxonium", "acide oxonium h3o", "\\ce{H3O+}"),
            it(
                "Combustion du méthane",
                "combustion methane",
                "\\ce{CH4 + 2O2 -> CO2 + 2H2O}",
            ),
            it(
                "Demi-équation",
                "oxydoreduction redox electron",
                "\\ce{Cu^2+ + 2e- <=> Cu}",
            ),
            it(
                "Concentration",
                "concentration molaire quantite",
                "C=\\frac{n}{V}",
            ),
            it(
                "Quantité de matière",
                "mole masse molaire",
                "n=\\frac{m}{M}",
            ),
            it(
                "pH",
                "ph acide basique",
                "\\text{pH}=-\\log\\left[ \\text{H}_{3}\\text{O}^{+} \\right]",
            ),
            it(
                "Concentration [X]",
                "crochets concentration",
                "\\left[ {} \\right]",
            ),
            it(
                "État (aq)",
                "aqueux solide liquide gaz etat",
                "\\text{(aq)}",
            ),
            it(
                "Isotope",
                "noyau atome nombre de masse numero atomique",
                "{}^{A}_{Z}\\text{X}",
            ),
            it(
                "Config. électronique",
                "configuration electronique couches",
                "1s^{2}\\,2s^{2}\\,2p^{6}",
            ),
        ],
    },
    Category {
        id: "fleches",
        label: "Flèches et symboles",
        items: &[
            it("Flèche droite", "fleche", "\\rightarrow"),
            it("Flèche gauche", "fleche", "\\leftarrow"),
            it("Double flèche", "fleche double", "\\leftrightarrow"),
            it("Associe", "mapsto associe", "\\mapsto"),
            it("Donc", "donc par consequent", "\\therefore"),
            it("Points de suspension", "points etc", "\\dots"),
            it("Prime", "prime", "'"),
            it("Encadré", "cadre resultat important", "\\boxed{}"),
            it("Barré", "barre simplifier annuler", "\\cancel{}"),
            it("Souligné", "souligner", "\\underline{}"),
            it("Espace", "espace blanc", "\\quad"),
        ],
    },
];

/// Recherche sans accents, sur le nom et les mots-clés.
pub fn search(q: &str) -> Vec<&'static Item> {
    let q = fold(q.trim());
    if q.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    let mut scored: Vec<(i32, &'static Item)> = Vec::new();
    for c in CATEGORIES {
        for item in c.items {
            let label = fold(item.label);
            let hay = format!("{label} {} {}", fold(item.keys), fold(c.label));
            if words.iter().all(|w| hay.contains(w)) {
                let score = if label.starts_with(&q) {
                    0
                } else if label.contains(&q) {
                    1
                } else {
                    2
                };
                scored.push((score, item));
            }
        }
    }
    scored.sort_by_key(|s| s.0);
    scored.into_iter().map(|s| s.1).collect()
}

pub fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' | 'ä' => 'a',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_fraction() {
        let r = search("fraction");
        assert_eq!(r.first().map(|i| i.label), Some("Fraction"));
        assert!(!search("integrale").is_empty());
        assert!(!search("réaction").is_empty());
    }

    #[test]
    fn every_item_parses() {
        for c in CATEGORIES {
            for i in c.items {
                let row = super::super::parse(i.latex);
                assert!(!row.is_empty() || i.latex.trim().is_empty(), "{}", i.label);
            }
        }
    }
}
