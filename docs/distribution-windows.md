# Distribuer Workyt Ultra sur Windows

## Installation directe

Le fichier dont le nom se termine par `-Setup.exe` installe Workyt Ultra pour l’utilisateur courant, dans le dossier local des programmes. L’installation est prévue pour Windows 10 et 11 x64. Elle fonctionne hors ligne et ne demande aucun compte Microsoft. Fermer l’application avant une mise à jour. Réexécuter le nouvel installateur suffit.

La fenêtre reprend les illustrations de Foxy et distingue une première installation d’une mise à jour. Les transitions entre les étapes, la barre d’activité et la coche finale suivent le réglage des animations Windows. Le mode contraste élevé désactive aussi ces animations. La barre signale une opération en cours sans afficher de pourcentage. Pour installer sans fenêtre, utiliser l’option `/S`. Ajouter `/DESKTOP` pour créer le raccourci sur le Bureau.

Le menu Démarrer contient l’application, le guide avec des exemples et les notices. Le raccourci sur le Bureau est facultatif. La désinstallation depuis les paramètres Windows laisse les fiches et les réglages personnels sur le PC.

La version `-Portable.zip` s’utilise après extraction de **tous** les fichiers dans un même dossier. Elle peut enregistrer l’association des fiches .wkt et conserve les préférences dans le profil Windows.

Les empreintes de contrôle se trouvent dans `SHA256SUMS.txt`. Vérifier une empreinte permet de comparer deux copies du fichier. Seule la signature de code permet ici de vérifier l’identité de l’éditeur. Sans certificat, Windows peut afficher « Éditeur inconnu » ou empêcher le lancement.

## Préparer une version

Sur Windows x64, utiliser PowerShell avec Rust MSVC, les outils C++ de Visual Studio, le SDK Windows, Python 3.10 ou supérieur, .NET Framework 4.x avec WPF et NSIS Unicode 3.13. Si NSIS est absent, le script télécharge son archive officielle, vérifie son empreinte et utilise 7-Zip pour extraire les outils sous `target`. Le paramètre `-MakeNsis` permet aussi de fournir le chemin du compilateur installé.

Depuis la racine du projet, lancer les commandes suivantes.

```powershell
cargo test --locked
.\packaging\windows\package.ps1 -Qa
.\packaging\windows\package.ps1 -UseExistingBuild
```

Le test QA emploie des noms, une extension et des clés de registre temporaires. Il active le bouton d’installation de la fenêtre animée en arrière-plan et vérifie le raccourci du Bureau, la réinstallation silencieuse, l’intégrité des fichiers, l’ouverture d’une fiche avec l’application installée et la désinstallation. Une copie de la fiche sert à vérifier la conservation des données. La deuxième commande de packaging réutilise la compilation testée.

Les livrables se trouvent dans `target\distribution`. La version vient de Cargo.toml. Pour une mise à jour, l’augmenter et actualiser Cargo.lock avant de compiler. Le script prépare les archives des exemples et des notices, puis vérifie l’exécutable après extraction du paquet MSIX.

## Publier une mise à jour sur GitHub

Les copies installées avec `Setup.exe` se mettent à jour toutes seules depuis les versions du dépôt [workytfr/workyt-ultra](https://github.com/workytfr/workyt-ultra/releases).

1. Augmenter `version` dans `Cargo.toml` (par exemple `0.1.2`).
2. Lancer :

```powershell
.\scripts\publier-version.ps1 -Notes "Ce qui change dans cette version"
```

Le script construit les paquets, puis crée la version GitHub `v0.1.2` avec l’installeur, la version portable et `SHA256SUMS.txt`.

Au démarrage, l’application lit la dernière version publiée. Si elle est plus récente, l’installeur est téléchargé en arrière-plan. Son empreinte SHA-256 est comparée à `SHA256SUMS.txt` : s’il ne correspond pas, il n’est jamais lancé. Il s’installe en silence à la fermeture de l’application, ou tout de suite avec **Installer et redémarrer**.

- **Version portable :** l’application propose seulement d’ouvrir la page de téléchargement.
- **Version du Microsoft Store :** aucune vérification. Les mises à jour passent par le Store, comme le veulent ses règles.
- **Désactiver la vérification :** définir la variable d’environnement `WORKYT_ULTRA_SANS_MAJ`. Le mode démo ne vérifie jamais.

Une version marquée « préversion » ou « brouillon » sur GitHub n’est jamais proposée.

## Mettre à jour les avatars

Le programme contient le rendu des avatars de Workyt dans `assets/avatar.js`. QuickJS exécute ce module local en arrière-plan. Les données publiques du site lui sont transmises comme paramètres. Les utilisateurs n’ont rien à installer.

Après une modification du générateur de l’app mobile, placer le projet `workytapp` avec ses dépendances installées à côté de `workyt-ultra`. Depuis la racine de Workyt Ultra, utiliser Bun pour régénérer le fichier et comparer les dessins des deux applications.

```powershell
bun build tools/avatar.ts --format=iife --minify --outfile=assets/avatar.js
bun tools/check-avatars.ts
cargo test --locked workyt::members
```

Le test de compatibilité couvre les accessoires et les anciennes images Foxy. Le catalogue actuel utilise Blobatar 2.7.0. Les mentions de Blobatar et de QuickJS se trouvent dans `assets/licenses`.

## Microsoft Store avec Nads Dev

Le fichier [store-identity.psd1](../packaging/windows/store-identity.psd1) contient l’identité publique de **Workyt Ultra** chez **Nads Dev**. Le nom du paquet est `NadsDev.WorkytUltra` et la famille attendue est `NadsDev.WorkytUltra_rgn2q8sdcgvtp`.

Pour reconstruire le MSIX depuis la version portable déjà testée, lancer la commande suivante à la racine du projet. Le script vérifie les empreintes de la version portable et de l’installateur, puis contrôle le manifeste et l’exécutable après extraction. Il demande à Windows de calculer la famille du paquet à partir du nom et de l’éditeur. Il laisse l’EXE et le ZIP intacts.

```powershell
.\packaging\windows\prepare-store.ps1
```

Dans le [Centre des partenaires](https://partner.microsoft.com/dashboard), ouvrir **Nads Dev → Workyt Ultra → Packages**. Retirer tout ancien paquet rejeté, puis charger le fichier `-Store.msix` du dossier `target/distribution`. Si la soumission utilise plusieurs groupes de marchés, vérifier que chacun contient un paquet compatible. Attendre la validation du Centre des partenaires avant de soumettre. La capacité `runFullTrust` permet d’exécuter l’éditeur Win32 et ses fonctions locales.

Microsoft signe le MSIX après certification pour la distribution par le Store. Cette signature ne couvre pas le téléchargement direct de l’EXE. [Documentation Microsoft](https://learn.microsoft.com/fr-fr/windows/apps/package-and-deploy/code-signing-options).

## Signature facultative du téléchargement direct

La préparation du Store ne demande ni abonnement Azure ni certificat local. Les options suivantes restent désactivées par défaut. Elles supposent que l’éditeur dispose déjà d’un moyen de signature autorisé au nom de Workyt.

- `-Certificate` utilise l’empreinte d’un certificat de signature de code et sa clé privée dans le magasin Windows personnel.
- `-ArtifactAccount` et `-ArtifactProfile` utilisent un compte Microsoft Artifact Signing et un profil Public Trust actifs. Cette option demande Azure CLI, le runtime .NET 10 x64 et le droit de signature sur le profil. Elle ne crée aucune ressource Azure. L’usage d’un service existant peut être facturé.
- `-ExpectedPublisher` permet de préciser le nom légal exact validé, par défaut Workyt. La signature de l’application, de la fenêtre WPF, du désinstalleur et de l’installateur est contrôlée avec SignTool et Windows. Les sorties signées sont séparées sous `target/distribution/signed-…`. Les tests hors ligne se lancent avec `packaging/windows/test-signing.ps1`.
