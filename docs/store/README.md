# Images de la fiche Microsoft Store

À charger dans le Centre des partenaires : **Workyt Ultra → Listes du Store → Français → Captures d'écran et images**.

## Captures d'écran (Bureau)

Toutes font 1920 × 1200 pixels, au format PNG. Le Store en accepte 10 au plus : voici l'ordre conseillé, avec la légende à saisir sous chacune (200 caractères au plus).

| Ordre | Fichier | Légende |
|---|---|---|
| 1 | [02-fiche-cellule.png](captures/02-fiche-cellule.png) | Des fiches de révision claires, prêtes à imprimer |
| 2 | [03-circuit-electrique.png](captures/03-circuit-electrique.png) | Des circuits électriques qui calculent tensions et intensités |
| 3 | [06-graphique-donnees.png](captures/06-graphique-donnees.png) | Des graphiques à partir de tes données, au style Workyt |
| 4 | [04-optique.png](captures/04-optique.png) | L'optique en direct : déplace l'objet, les rayons suivent |
| 5 | [08-carte-histoire.png](captures/08-carte-histoire.png) | Des cartes d'histoire-géo à colorier et légender |
| 6 | [12-revision-espacee.png](captures/12-revision-espacee.png) | Révise avec les cartes mémoire et les boîtes de Leitner |
| 7 | [11-fiches-workyt.png](captures/11-fiches-workyt.png) | Les cours et les fiches de Workyt, directement dans l'app |
| 8 | [09-frise-chronologique.png](captures/09-frise-chronologique.png) | Des frises chronologiques en quelques clics |
| 9 | [10-langues-arabe.png](captures/10-langues-arabe.png) | Conjugaison en 6 langues, arabe compris |
| 10 | [13-python.png](captures/13-python.png) | Python pour la SNT et la NSI, sans rien installer |

Captures de réserve :
- [01-accueil.png](captures/01-accueil.png) : l'accueil, avec les modèles et les fiches récentes ;
- [05-tableau-periodique.png](captures/05-tableau-periodique.png) : le tableau périodique ;
- [07-genetique.png](captures/07-genetique.png) : la génétique (échiquier de croisement).

Les captures ont été prises avec un profil de démonstration : aucun nom, chemin ni fichier personnel n'y apparaît.

## Images du Store

| Champ du Centre des partenaires | Fichier | Taille |
|---|---|---|
| Art héroïque 16:9 (Super hero art) | [hero-1920x1080.png](visuels/hero-1920x1080.png) | 1920 × 1080 |
| Image d'affiche (Poster art) | [affiche-1440x2160.png](visuels/affiche-1440x2160.png) ou [affiche-720x1080.png](visuels/affiche-720x1080.png) | 1440 × 2160 / 720 × 1080 |
| Image de zone 1:1 (Box art) | [logo-2160x2160.png](visuels/logo-2160x2160.png) ou [logo-1080x1080.png](visuels/logo-1080x1080.png) | 2160 × 2160 / 1080 × 1080 |
| Icône de vignette 1:1 (App tile icon) | [logo-300x300.png](visuels/logo-300x300.png) | 300 × 300 |
| Logo 1:1 | [logo-150x150.png](visuels/logo-150x150.png) | 150 × 150 |
| Logo 1:1 | [logo-71x71.png](visuels/logo-71x71.png) | 71 × 71 |

## Refaire les captures

Les captures viennent de l'application elle-même, en mode démo :

```bash
WORKYT_ULTRA_DONNEES=<dossier vide> WORKYT_ULTRA_SANS_MAJ=1 \
WORKYT_ULTRA_DEMO="science=optique,zoom=1.15,taille=1536x864,shot=04-optique.png,wait=5" \
target/release/workyt-ultra.exe
```

- `WORKYT_ULTRA_DONNEES` : un dossier de données à part, pour ne montrer ni tes fiches récentes ni tes réglages.
- `taille=LxH` : la taille de la fenêtre, en points. Avec un affichage à 125 %, `1536x864` donne une image de 1920 pixels de large.
- `zoom=` : le zoom de la page, centré sur l'élément sélectionné.
