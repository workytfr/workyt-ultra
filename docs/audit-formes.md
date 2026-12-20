# Audit des formes de Workyt Ultra

18 décembre 2026 · Application Windows · Éditeur de fiches

L’audit porte sur les 18 formes, leur panneau de réglages, la sélection sur la page, les redimensionnements, le format .wkt et l’export. La [fiche de contrôle modifiable](exemples/formes-workyt.wkt) et son [PDF](exemples/formes-workyt.pdf) montrent chaque silhouette une fois. Le [guide de prise en main](composer.md#personnaliser-une-forme) explique les commandes.

## Problèmes détectés et corrigés

| Priorité | Problème observé ou risque identifié | Correction et vérification |
| --- | --- | --- |
| Haute | Le déplacement répété d’une poignée de groupe pouvait multiplier l’épaisseur du contour et le décalage de l’ombre à chaque événement. | Chaque événement repart du style initial. Un test applique deux déplacements successifs au même groupe et contrôle les valeurs finales. |
| Haute | La pointe d’une bulle sans arrondi coupait le fond de la bulle. | Le parcours commence au même sommet pour les coins carrés et arrondis. Le test compare la surface du contour et celle des triangles de remplissage. |
| Haute | Un réglage hors de la plage d’un curseur pouvait changer lors de l’ouverture du panneau. | Les limites s’appliquent pendant la saisie. Le test parcourt les trois onglets avec une rotation négative, un trait et une ombre au-delà des plages usuelles, puis compare la fiche avant et après. |
| Haute | Un fichier avec des dimensions extrêmes pouvait demander un très grand nombre de tirets. | Le chargement rejette les dimensions aberrantes. Pour les très grands contours, les longueurs des tirets et des espaces augmentent ensemble au-delà de 8 192 motifs. L’écran et l’export partagent ce calcul. |
| Moyenne | Le creux d’un cœur affichait un trait parasite. Des triangles très fins pouvaient avoir des pointes démesurées. | Le contour est refermé au milieu d’un côté pour limiter la longueur des jointures. Un test inspecte les sommets produits par le moteur graphique à 25 %, 100 % et 300 %. |
| Moyenne | Les coins extérieurs d’une ellipse et le centre d’un contour vide bloquaient les clics sur les éléments situés dessous. | Le clic est ramené dans le repère de la forme avant de tester le contour et la surface. Cas vérifié sur une ellipse tournée à 64°. |
| Moyenne | Les poignées se superposaient sur les petits objets. Une sélection contenant un objet verrouillé pouvait encore afficher des poignées de groupe. | Les poignées se raréfient selon les dimensions affichées. La sélection avec verrouillage ne propose plus de redimensionnement. |
| Moyenne | L’ajustement à la page pouvait faire sortir l’ombre ou le trait d’une forme tournée. | Le calcul tient compte de l’angle, des effets et de leur éventuelle mise à l’échelle. Test à 43° avec les deux modes de mise à l’échelle. |
| Moyenne | La longueur des tirets variait avec le zoom. Un glissement pouvait produire plusieurs entrées d’historique. | Les longueurs sont stockées dans les unités de la fiche. Un glissement sur le curseur des branches est annulé en une seule opération. |

## Vérifications

- **239 tests réussis, 0 échec, 8 ignorés** avec `cargo test --offline`. Les tests ignorés portent sur les services en ligne, les outils d’IA, un diagnostic linguistique et les captures de cartes.
- **864 combinaisons géométriques** couvrent 18 silhouettes, quatre formats de 8 × 8 à 900 × 8 et 8 × 600, trois jeux de paramètres et quatre orientations. Les contrôles portent sur les limites, la surface et le remplissage des formes concaves.
- **Interactions simulées** dans deux zones de dessin de 560 × 460 et 1 420 × 900. Avec une rotation de 28°, la poignée conserve le coin opposé et les proportions. L’annulation restaure le document initial. Les trois onglets des 18 formes ont été ouverts sur une largeur de 264 points. Les 54 affichages restent dans cette largeur sans modifier le document.
- **Enregistrement** vérifié par la sérialisation puis la relecture des réglages et d’une fiche sans le nouveau champ d’options. Deux anciennes fiches, [chronologie](exemples/chronologie-revolution.wkt) et [Lewis](exemples/schemas-de-lewis.wkt), ont été ouvertes et réexportées. La comparaison visuelle de Lewis conserve les textes, les schémas et le tableau. Les rendus rasterisés des deux PDF diffèrent légèrement.
- **Analyse statique** avec `cargo clippy --offline --tests`. Aucune erreur. Le projet émet encore 173 avertissements, notamment des appels egui dépréciés, du code inutilisé et des suggestions de simplification. Aucun avertissement dans les modules du panneau de formes et de géométrie.

## Contrôle de la version Windows

La compilation optimisée avec `cargo build --release --offline` a réussi. L’exécutable a ouvert la galerie .wkt et produit le [PDF](exemples/formes-workyt.pdf), le [PNG](exemples/formes-workyt.png) et une [capture de l’éditeur](captures/formes-workyt.png). La capture montre le panneau Style et l’étoile sélectionnée.

Un défilement automatique de 40 pages, soit 720 formes et leurs légendes, a été lancé dans cette version. Sur un lot de 240 images, le temps de préparation de l’interface mesuré par l’application a atteint une médiane de 0,90 ms, un 95e centile de 1,59 ms et un maximum de 30,07 ms. Cette mesure locale ne couvre ni le temps du GPU ni la latence de l’écran.

## Limites et points à surveiller

- Les gestes sont simulés par des événements de pointeur. Le stylet physique et les écrans tactiles restent à vérifier sur appareil.
- La forme s’adapte aux dimensions de son cadre. Le mode libre conserve les positions absolues sur la page. Le réglage des proportions et celui du style sont indépendants et désactivés par défaut pour une nouvelle forme.
- Les fiches existantes restent lisibles dans la nouvelle version. Les contours recalculés pour mieux remplir leur cadre peuvent modifier légèrement certaines anciennes silhouettes. Les anciennes versions de l’application ne connaissent pas les neuf nouveaux types.
- La comparaison visuelle des exports ne garantit pas une identité pixel par pixel, notamment pour l’anticrénelage et les contours translucides. Le contrôle porte sur les formes et les commandes associées.
