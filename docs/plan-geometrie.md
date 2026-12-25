# Plan — géométrie dynamique de Workyt Ultra

**Version visée : 0.1.3.** Tout le plan ci-dessous (étapes 0 à 8) sort dans cette version.

## État (branche `feat/geometrie-0.1.3`)

Étapes 0 à 8 réalisées et testées (`cargo test` : 480 tests).

| Étape | Où |
| --- | --- |
| 0. Repère commun | `src/repere.rs` (nombres, graduations, couleurs), utilisé par `plot.rs` et `geometry.rs` |
| 1. Graphe de construction | `src/geometry.rs` : `Item`, `Def`, `Val`, `solve()`, conversion des fiches 0.1.1 à l'ouverture |
| 2–5. Outils | 22 outils en 6 groupes, icônes dessinées (`glyph` dans `src/ui/construction.rs`, `widgets::glyph_btn`) |
| 6. Finitions | aperçu fantôme, aimant aux objets et aux croisements, halos de survol et de suppression, raccourcis, zoom molette, zoom et déplacement hors de l'historique |
| 7. Passerelles | « Ouvrir dans la géométrie » (menu d'une formule, nuage de points), équation d'un objet insérée comme formule, curseurs partagés |
| 8. IA | `constructions` dans l'action `repere` de l'atelier, vérifiées par `Plane::from_parts` |

Ajouts après la première passe :

- Le champ des courbes lit aussi les équations en x et y : `x = 3`, `2x+3y=6`, `y = ax+1` deviennent des droites, `(x-1)^2+(y+2)^2=9` un cercle (`Def::Equation`, avec curseurs). `f(x) = …` reste une fonction.
- Intersection courbe ∩ cercle, et point sur le bord d'un polygone (il suit le polygone déformé).
- Menu du clic droit d'une formule : « Agrandir » et « Ouvrir dans la géométrie » en icônes.

Reste :

- Rien : `Cargo.toml` est en 0.1.3.

Objectif : un outil de géométrie qui couvre ce dont un élève a besoin du collège au lycée,
avec **peu d'outils, chacun parfait**. On s'inspire des *fonctions* des logiciels de
géométrie dynamique (GeoGebra, JSXGraph), pas de leur apparence ni de leur code : tout est
écrit dans le style de Workyt.

## 1. Point de départ

| Fichier | Ce qu'il fait aujourd'hui | Limite |
| --- | --- | --- |
| `src/geometry.rs` | `Plane` : points libres + `objects: Vec<(Relation, a, b)>` (segment, droite, cercle, milieu, médiatrice), grille, mesures, courbe `f(x)` | Un objet ne dépend que de **deux points**. Un milieu n'est pas un point réutilisable, pas d'intersection, pas d'objet construit sur un objet. |
| `src/ui/construction.rs` | Modale « Géométrie dynamique » : puces d'outils, clic pour poser, glisser pour bouger, clic droit pour le repère, annuler/rétablir | Les outils ne prennent que des points. Pas de survol, pas d'aperçu avant validation. |
| `src/plot.rs` | Lecture et tracé de `f(x)`, curseurs pour les paramètres | Bon tel quel, on le garde. |
| `src/ai/atelier.rs` | L'IA peut produire un repère (points + segments) | À étendre quand le modèle change. |

On garde l'idée de base, *l'objet dépend de ses parents*, et on la généralise.

## 2. Ce que demandent les programmes

D'après Eduscol et les programmes du cycle 4, le logiciel de géométrie sert à **explorer en
respectant les contraintes** (distances fixées, parallélisme) et à **transformer une figure
par translation, symétrie, rotation, homothétie**. Au lycée s'ajoutent les vecteurs, le
repère, les équations de droites et de cercles, et les lieux.

Les outils de référence se rangent en cinq familles : points, droites, cercles, mesures,
transformations. C'est exactement le découpage retenu ci-dessous.

## 3. Le socle : un graphe de construction

### Modèle

```rust
pub struct Plane {
    pub items: Vec<Item>,          // ordre de construction = ordre topologique
    // + center, scale, grid, labels, measures, expression, params (inchangés)
}

pub struct Item {
    pub def: Def,                  // comment l'objet est construit
    pub name: String,              // A, B, (d1), 𝒞1… attribué automatiquement
    pub hidden: bool,              // objet d'aide masqué (ex. droite support)
    pub color: Option<u32>,
}

pub enum Def {
    // Points
    Free([f32; 2]),
    OnObject(Id, f32),             // paramètre t sur une droite, un segment ou un cercle
    Intersection(Id, Id, u8),      // u8 = quelle solution (0 ou 1 pour droite∩cercle)
    Midpoint(Id, Id),
    // Lignes
    Segment(Id, Id),
    Line(Id, Id),
    Ray(Id, Id),
    Perpendicular(Id /*point*/, Id /*ligne*/),
    Parallel(Id, Id),
    Bisector(Id, Id),              // médiatrice
    AngleBisector(Id, Id, Id),
    // Cercles et polygones
    Circle(Id /*centre*/, Id /*point*/),
    CircleRadius(Id, f32),
    Polygon(Vec<Id>),
    // Mesures
    Angle(Id, Id, Id),
    // Transformations : l'image d'un objet quelconque
    Image(Id, Transform),
}

pub enum Transform { Reflect(Id), PointReflect(Id), Translate(Id, Id), Rotate(Id, f32), Dilate(Id, f32) }
```

Un `Id` est un index dans `items`. Un objet ne référence **que des objets plus anciens** :
la liste est déjà dans l'ordre topologique, donc le recalcul est un simple parcours, sans
détection de cycle.

### Évaluation

`fn solve(&self) -> Vec<Val>` calcule tout en un passage :

```rust
pub enum Val { Point(P), Line { a: P, dir: V, kind: Lk }, Circle { c: P, r: f32 }, Polygon(Vec<P>), Angle(f32), None }
```

`Val::None` couvre les cas impossibles : deux parallèles qui ne se coupent pas, un cercle de
rayon nul. L'objet reste dans la figure mais **n'est pas dessiné**, et ses enfants non plus.
Il réapparaît quand on bouge les points. C'est le comportement attendu, et c'est ce qui rend
la figure robuste.

JSXGraph fait la même chose : à chaque mouvement de souris, tous les éléments se recalculent.
Avec 256 objets au plus, c'est instantané. Pas besoin de cache.

### Compatibilité

Les fiches existantes contiennent `points` et `objects`. On garde ces champs en lecture
(`#[serde(default)]`) et on les convertit en `items` au chargement (`Plane::upgrade`). Un
test charge une ancienne fiche et vérifie que le SVG produit est identique.

### Garde-fous (`valid()`)

256 objets au plus, coordonnées finies et ≤ 1000, chaque `Id` < son propre index, polygone
de 3 à 12 sommets. Mêmes règles pour ce que produit l'IA.

## 4. Les outils, regroupés

Une seule barre, cinq groupes. Chaque groupe est une puce qui affiche **le dernier outil
utilisé du groupe** ; un clic ouvre la liste. On a ainsi 5 puces au lieu de 20 boutons.

| Groupe | Outils | Ce qu'on clique |
| --- | --- | --- |
| **Déplacer** | Déplacer | Glisser un point libre ou un point sur objet |
| **Points** | Point · Intersection · Milieu | Grille ou objet · deux objets · deux points (ou un segment) |
| **Lignes** | Segment · Droite · Demi-droite · Perpendiculaire · Parallèle · Médiatrice · Bissectrice · Polygone | Deux points · un point puis une ligne (ou l'inverse) · trois points · sommets puis le premier pour fermer |
| **Cercles** | Cercle (centre + point) · Cercle (centre + rayon) | Centre puis point · centre puis saisie du rayon |
| **Mesures** | Longueur · Angle · Aire | Segment ou deux points · trois points · polygone |
| **Transformer** | Symétrie axiale · Symétrie centrale · Translation · Rotation · Homothétie | L'objet, puis l'axe, le centre ou le vecteur. Rotation et homothétie demandent l'angle ou le rapport dans un petit champ. |

Chaque outil décrit **ce qu'il attend** (`&[Want::Point, Want::Line]`) et accepte les entrées
dans n'importe quel ordre quand c'est sans ambiguïté. Un seul code gère la sélection pour
tous les outils, au lieu d'un `match` par outil dans `canvas()`.

Le texte d'aide sous la barre dit **ce qu'il reste à cliquer** : « Perpendiculaire : choisis
la droite. » Il se met à jour à chaque clic.

## 5. Interactions : ce qui rend l'outil agréable

Les principes viennent de la philosophie d'Emil Kowalski : *les détails invisibles
s'additionnent*, *pas d'animation sur ce qu'on fait cent fois par jour*, *de bons réglages
par défaut plutôt que des options*.

| Avant | Après | Pourquoi |
| --- | --- | --- |
| Un clic dans le vide crée toujours un point, même avec l'outil Droite | Le premier clic **aimante** d'abord vers un point, une intersection ou un objet existant ; sinon il crée un point libre | Évite les points en double, la première cause de figures « cassées » |
| Rien ne se passe au survol | L'objet survolé s'épaissit (trait ×1,4) et le curseur devient une main | L'utilisateur sait ce qu'il va cliquer avant de cliquer |
| La droite n'apparaît qu'au second clic | **Aperçu fantôme** : après le premier clic, la droite, le cercle ou la perpendiculaire suit la souris en pointillé | Le résultat est visible avant qu'on s'engage |
| Les points se créent à leur place exacte | Aimant à la grille (demi-unité) **et** aux objets, avec un petit anneau qui indique sur quoi on s'aimante | Des figures propres sans effort |
| Supprimer un point efface ses constructions sans prévenir | Au survol de la corbeille, les objets qui vont disparaître sont surlignés en rouge | On voit les dépendances avant de les perdre |
| Aucun raccourci | `Échap` annule le clic en cours, puis revient à Déplacer. Lettres : `P` point, `S` segment, `D` droite, `C` cercle, `M` milieu, `I` intersection. `Suppr` efface la sélection. | Pour les habitués, sans rien imposer aux autres |
| Zoom par boutons seulement | Molette = zoom **centré sur la souris**, clic droit ou espace + glisser = déplacer le repère | Le geste attendu sur un plan |
| — | Double-clic sur un objet : panneau compact (nom, couleur, masquer, coordonnées ou équation) | Une seule porte d'entrée pour les réglages |

**Animations** : presque aucune, et c'est voulu.

- Déplacer un point, changer d'outil, utiliser un raccourci : **instantané**. Le tracé suit la
  souris image par image, sans lissage, sinon la figure semble en retard.
- Ouverture du menu d'un groupe d'outils : 150 ms en ease-out (`cubic-bezier(0.23, 1, 0.32, 1)`),
  à partir de 0,97 d'échelle, depuis la puce. On ne part jamais d'une échelle nulle.
- Un objet qui devient indéfini (parallèles) disparaît sans fondu ; il revient de la même façon.
  Un fondu ferait croire à un état intermédiaire qui n'existe pas.
- Survol : changement d'épaisseur immédiat, pas de transition.

**Lisibilité** : 4 couleurs au plus par défaut (points rouges, lignes bleues, cercles verts,
constructions violettes, déjà dans `geometry.rs`). Les étiquettes gardent leur contour blanc.
Les objets masqués s'affichent en pointillé gris uniquement quand « Afficher les objets
masqués » est coché.

## 6. Intégration avec les autres outils de maths

La géométrie ne doit pas être une île. Workyt Ultra a déjà quatre outils de maths, et ils
doivent parler **la même langue** : mêmes formules, même repère, mêmes curseurs, mêmes
nombres.

| Outil | Fichier | Lien avec la géométrie |
| --- | --- | --- |
| Éditeur de formules | `src/math/` (arbre `Row`/`Atom`, enregistré en LaTeX) | Source et destination des équations |
| Graphique d'une formule | `src/plot.rs`, `src/ui/graph.rs` (clic droit sur une formule) | Même lecteur de formules, même repère |
| Calcul en direct | `src/plot/calculation.rs`, `src/editor/calculation.rs` | Mêmes règles de calcul et d'arrondi |
| Graphiques de données | `src/sciences/graphique.rs` (nuage de points, régression…) | Des points de données peuvent devenir des points de la figure |

### Règle n° 1 : un seul moteur par besoin

| Besoin | Aujourd'hui | Demain |
| --- | --- | --- |
| Lire une formule | `plot::read` (déjà partagé) | Inchangé : la géométrie ne lit **jamais** une formule elle-même |
| Écrire un nombre | `geometry::number` (2 décimales, virgule) **et** `plot::fmt` | Un seul formateur, utilisé partout, y compris dans les mesures |
| Graduer les axes | pas de 1, 2 ou 5 dans `geometry.rs`, `nice_step`/`ticks` dans `plot.rs` | Un module `repere` commun : `map`/`unmap`, grille, graduations, axes, étiquettes |
| Couleurs des courbes | constantes dans `geometry.rs` et dans `plot.rs` | Une seule palette, la même dans la formule, le graphique et la figure |
| Curseurs | `plot::default_param` + `Slider` dans la modale | Le même composant de curseur ; un curseur peut piloter **une courbe et une figure** |

Le module `repere` est la première brique à poser (étape 0 ci-dessous). Ensuite, un graphique
de fonction et une figure de géométrie ont exactement les mêmes axes, au pixel près.

### Règle n° 2 : on passe d'un outil à l'autre en un clic

- **Formule → figure.** Dans le menu du clic droit sur une formule (`ui/graph.rs`), on ajoute
  « Ouvrir dans la géométrie ». La figure s'ouvre avec la courbe et ses curseurs déjà
  réglés. Une équation de droite (`y = 2x + 1`) ou de cercle (`(x−1)² + (y+2)² = 9`) devient
  directement un objet de la figure, pas une simple courbe.
- **Figure → formule.** Le panneau d'un objet affiche son équation, rendue par le moteur de
  formules (`math::layout`) : droite `y = mx + p` ou `x = k`, cercle, coordonnées d'un point,
  longueur ou angle. « Insérer comme formule » dépose un vrai élément `Kind::Math` dans la
  fiche, modifiable ensuite.
- **Données → figure.** Depuis un nuage de points de `sciences/graphique.rs`, « Ouvrir dans la
  géométrie » importe les points. La droite de régression peut suivre plus tard.

### Règle n° 3 : la courbe est un objet comme les autres

Aujourd'hui, `f(x)` est un champ à part dans `Plane`. On en fait un objet du graphe :

```rust
Def::Curve(String)        // LaTeX lu par plot::read, jusqu'à 4 courbes
```

Elle profite alors des mêmes outils : **Point sur la courbe**, **Intersection** courbe ∩
droite ou courbe ∩ courbe (recherche numérique par dichotomie sur l'écran visible),
**tangente** plus tard. Les paramètres `a`, `b`, `k` restent des curseurs partagés. Un même
`k` peut servir d'angle de rotation et de coefficient de la courbe : on fait varier les deux
ensemble.

### Règle n° 4 : un seul chemin de rendu

`Plane::marks()` produit déjà la même liste pour l'écran (egui) et l'export (SVG → PNG). On
garde ce principe et on l'étend au graphique de formule. Ce que l'élève voit dans la modale
est ce qu'il obtient dans la fiche, le PDF et les cartes de révision (`leitner.rs`).

## 7. Étapes

Chaque étape est livrable seule, testée, et ne casse aucune fiche existante.

0. **Repère commun** : module `repere` (projection, grille, graduations, axes, palette,
   formatage des nombres) utilisé par `geometry.rs` **et** `plot.rs`. *Test* : les SVG de
   référence des deux outils restent identiques.
1. **Socle** : `Item`, `Def`, `Val`, `solve()`, migration depuis `points`/`objects`, rendu
   inchangé à l'écran. *Tests* : ancienne fiche → même SVG ; déplacer A met à jour le milieu
   de [AB] ; parallèles → intersection `None` puis retour.
2. **Sélection générique et intersections** : hit-test des lignes et des cercles,
   `Want`, aimant aux objets, Intersection, Point sur objet, Milieu comme vrai point
   réutilisable.
3. **Lignes et cercles** : Demi-droite, Perpendiculaire, Parallèle, Bissectrice, Polygone,
   Cercle de rayon donné. Aperçu fantôme.
4. **Mesures** : longueur, angle avec son arc (et l'angle droit marqué d'un carré), aire du
   polygone. Valeurs au format français (`number()` existe déjà).
5. **Transformations** : les cinq images, appliquées à n'importe quel objet, y compris un
   polygone.
6. **Finitions** : barre d'outils groupée, raccourcis, zoom molette, panneau d'objet,
   surlignage avant suppression, aide contextuelle. Puis une passe `/break-ui` : 256 objets,
   points confondus, zoom extrême, figure à l'écart de l'origine.
7. **Passerelles** : courbe comme objet (`Def::Curve`), « Ouvrir dans la géométrie » depuis
   une formule et depuis un nuage de points, équation d'un objet affichée et « Insérer comme
   formule », curseurs partagés.
8. **IA** : `atelier.rs` peut produire des `Def` (« trace le triangle ABC et ses
   médiatrices »), avec les mêmes garde-fous.

Plus tard, si le besoin se confirme : lieu de points, tangentes à un cercle, curseurs
réutilisables dans la géométrie, saisie algébrique (`A = (1, 2)`, `d : y = 2x + 1`).

## 8. Hors périmètre

Pas de 3D, pas de calcul formel, pas de tableur, pas de démonstration automatique. Le tracé
de fonctions reste celui de `plot.rs`. Chaque ajout futur doit passer le même test : est-ce
qu'un élève en a besoin pour une fiche de révision ?

## Sources

- [Outils de droites spéciales de GeoGebra (manuel)](https://geogebra.github.io/docs/manual/en/tools/Special_Line_Tools)
- [Commandes de géométrie de GeoGebra (manuel)](https://geogebra.github.io/docs/manual/en/commands/Geometry_Commands)
- [FAQ JSXGraph : modèle de mise à jour](https://jsxgraph.uni-bayreuth.de/wiki/index.php/FAQ_-_Frequently_asked_questions)
- [Programme de mathématiques du cycle 4 (education.gouv.fr)](https://www.education.gouv.fr/sites/default/files/document/Annexe%202%20%E2%80%93%20Programme%20de%20math%C3%A9matiques%20pour%20le%20cycle%204-480716.pdf)
- [Eduscol : géométrie dynamique au cycle 4](https://eduscol.education.fr/document/17305/download)
