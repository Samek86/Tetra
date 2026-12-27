<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="96" alt="Tetra"></p>

<h1 align="center">Tetra</h1>

<p align="center">Un explorateur de fichiers rapide et multi-volets pour Windows.</p>

<p align="center"><a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/badge/T%C3%A9l%C3%A9charger%20pour%20Windows-0F766E?style=for-the-badge&logo=windows&logoColor=white" alt="Télécharger pour Windows"></a> <a href="https://samek86.github.io/Tetra/help/fr/"><img src="https://img.shields.io/badge/Aide%20et%20guide%20d%27utilisation-D97706?style=for-the-badge&logo=gitbook&logoColor=white" alt="Aide et guide d'utilisation"></a></p>

> **Tetra est un fork d'[Arke](https://github.com/Koimsurai/Arke)** de [Koimsurai](https://github.com/Koimsurai) — dépôt d'origine : **https://github.com/Koimsurai/Arke**

Merci à l'auteur d'Arke et à ses contributeurs d'avoir créé un explorateur de fichiers aussi rapide et soigné, et de l'avoir publié sous AGPL-3.0. Tetra existe parce qu'Arke a existé. Les mentions de copyright d'Arke, la `LICENSE` et les notices tierces sont conservées telles quelles.

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-14343A" alt="Platform: Windows 10 | 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="License: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/language-Rust-14343A" alt="Language: Rust">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="Latest release"></a>
</p>

<p align="center"><a href="README.md">English</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <a href="README.zh-TW.md">繁體中文</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.de.md">Deutsch</a> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.ru.md">Русский</a> | <strong>Français</strong> | <a href="README.th.md">ไทย</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/help/fr/dark.jpg">
    <img src="docs/help/fr/hero.jpg" alt="Fenêtre principale de Tetra, quatre volets" width="860">
  </picture>
</p>

Tetra conserve la vitesse et le soin d'Arke, et en fait un outil multi-volets puissant : jusqu'à quatre dossiers dans un onglet, des favoris organisés comme les favoris du navigateur, et les fonctions qui manquaient à l'auteur depuis ses anciens explorateurs (Panegrid et Maguro), de retour.

Un seul exécutable portable, sans installateur. Les réglages vivent dans `%APPDATA%\Tetra`, donc un Arke installé n'est pas touché. Les mises à jour viennent des releases de ce dépôt, sont vérifiées au plus une fois par jour et ne s'installent qu'avec une signature minisign valide de la clé intégrée de Tetra.

> **Astuce : double-cliquez sur un espace vide du dossier pour remonter au dossier parent.** Pas besoin d'aller chercher le bouton Monter : un double-clic sur n'importe quelle zone vide de la liste des fichiers (affichage Détails ou Icônes) remonte d'un niveau. Activé par défaut ; désactivable dans les paramètres.

## Fonctionnalités

### 1. Jusqu'à quatre volets dans un onglet

Divisez l'onglet en 1, 2 côte à côte, 2 empilés, 2×2 ou 3 volets. Les boutons **→** et **↓** à droite de la recherche dupliquent le volet actif vers la droite ou vers le bas, dans votre couleur d'accent pour les retrouver facilement. Chaque volet garde son dossier, son affichage et sa sélection.

<p align="center"><img src="docs/help/fr/hero.jpg" alt="Fenêtre principale de Tetra, quatre volets" width="760"></p>

<p align="center"><img src="docs/help/fr/panes.jpg" alt="Disposition à trois volets" width="760"></p>

### 2. Les favoris comme ceux du navigateur : une liste, trois emplacements

Regroupez vos dossiers comme vous travaillez vraiment : Travail, Médias, Design, ce qui convient. Organisez, renommez et imbriquez les groupes librement. Il n'y a qu'une seule liste de favoris : ajoutez depuis un onglet, un volet, la fenêtre Ctrl+D ou par glisser-déposer, et cela atterrit au même endroit partout.

Placez la barre de favoris où elle vous convient : en haut sous forme de fiches, ou en arborescence à gauche ou à droite. Changez-la dans les Réglages ou depuis le menu engrenage. L'arborescence latérale montre l'Accès rapide, Ce PC, Réseau et vos groupes ; tirez son bord pour la redimensionner (double-clic réinitialise) et repliez les groupes dont vous n'avez pas besoin. Survoler un favori affiche son chemin complet.

<p align="center"><img src="docs/help/fr/favorites-top.jpg" alt="Barre de favoris en haut" width="760"></p>

<p align="center"><img src="docs/help/fr/favorites-left.jpg" alt="Arborescence des favoris à gauche" width="760"></p>

<p align="center"><img src="docs/help/fr/favorites-right.jpg" alt="Arborescence des favoris à droite" width="760"></p>

Ce PC inclut par défaut Bureau, Téléchargements, Documents, Images, Musique et Vidéos. Vous n'en utilisez pas certains ? Clic droit pour les masquer ; les emplacements masqués restent grisés dans la gestion des favoris, où un clic droit les ramène.

L'accueil du nouvel onglet affiche les mêmes favoris en sections par groupe : d'abord les éléments sans groupe, puis chaque groupe sous son nom, et les groupes repliés en simple titre. Les fichiers fonctionnent aussi comme favoris, pas seulement les dossiers.

<p align="center"><img src="docs/help/fr/favorites-home.jpg" alt="Accueil du nouvel onglet avec groupes de favoris" width="760"></p>

### 3. Ajoutez aux favoris avec Ctrl+D

Appuyez sur **Ctrl+D** et une petite fenêtre demande un nom et un groupe, exactement comme mettre une page en favori dans Chrome. Entrée confirme, Échap annule. Déjà en favori ? La même fenêtre le déplace vers un autre groupe ou le retire.

<p align="center"><img src="docs/help/fr/favorite-popup.jpg" alt="Fenêtre d'ajout aux favoris" width="760"></p>

### 4. Onglets verticaux, ou horizontaux

Les onglets courent le long du bord gauche par défaut, où les noms de dossiers restent lisibles quel que soit leur nombre. Un onglet en couleur d'accent marque où vous êtes ; les autres restent discrets.

<p align="center"><img src="docs/help/fr/photos.jpg" alt="Onglets verticaux et mur de photos" width="760"></p>

Vous préférez la disposition classique ? Passez dans les Réglages aux onglets horizontaux en haut : couleurs, verrouillage et divisions fonctionnent exactement pareil.

<p align="center"><img src="docs/help/fr/tabs-horizontal.jpg" alt="Onglets horizontaux en haut" width="760"></p>

### 5. Couleurs et verrouillage des onglets

Faites un clic droit sur un onglet pour lui donner l'une de huit couleurs, et les onglets dans lesquels vous vivez ressortiront d'un coup d'œil. Le même menu verrouille un onglet : un onglet verrouillé est épargné par Ctrl+W, Fermer les autres onglets et Fermer tous les onglets. Couleurs et verrouillages sont enregistrés avec la session.

<p align="center"><img src="docs/help/fr/tab-colors.jpg" alt="Onglets colorés et verrouillés" width="760"></p>

### 6. Une arborescence de dossiers qui vous suit

Appuyez sur **Ctrl+Shift+E** (ou utilisez le menu engrenage) pour afficher une arborescence de dossiers à côté des onglets. Il n'y a qu'une seule arborescence, et elle suit le volet actif : changez de volet et elle se redéploie sur ce dossier. Cliquez sur un dossier dans l'arborescence et le volet actif s'y rend. Désactivée par défaut.

<p align="center"><img src="docs/help/fr/tree.jpg" alt="Panneau d'arborescence des dossiers" width="760"></p>

### 7. Panier de fichiers

Collectez des fichiers de partout dans un petit panier toujours au premier plan, puis copiez-les ou déplacez-les ensemble vers n'importe quel volet. Glissez des fichiers sur la fenêtre du panier, ou ajoutez la sélection actuelle depuis le menu. Le panier reste au-dessus des autres fenêtres pendant que vous travaillez.

<p align="center"><img src="docs/help/fr/basket.jpg" alt="Panier de fichiers" width="760"></p>

### 8. Comparaison de dossiers

Appuyez sur **Ctrl+Shift+D** pour comparer deux dossiers côte à côte. Les fichiers sont marqués Plus récent, Plus ancien ou Ici seulement, et le pied compte ce qui diffère pour que vous puissiez sélectionner et synchroniser en une fois.

<p align="center"><img src="docs/help/fr/compare.jpg" alt="Comparaison de dossiers" width="760"></p>

### 9. Conçu pour la vitesse, sur Arke

Tetra est écrit en Rust sur Arke, un explorateur GPUI rapide avec son propre service d'index pour une recherche instantanée et des aperçus Quick Look. La vitesse vient d'Arke ; les quatre volets, les groupes de favoris, l'arborescence et le panier sont ce que Tetra ajoute.

### 10. Thème sombre et votre couleur d'accent

Thèmes clair et sombre avec l'accent sarcelle de Tetra (`#0F766E` clair / `#2DD4BF` sombre), ou choisissez votre propre couleur d'accent et les boutons de division, la sélection et les surlignages la suivront.

<p align="center"><img src="docs/help/fr/dark.jpg" alt="Thème sombre" width="760"></p>

### 11. Configuré en quelques secondes, en 11 langues

Le premier lancement pose quelques questions : de quel explorateur vous venez, apparence, ouverture des dossiers, import de l'accès rapide, et montre ce que Tetra ajoute. Choisissez votre langue sur place ; toute l'interface bascule instantanément.

<p align="center"><img src="docs/help/fr/onboarding.jpg" alt="Écran de bienvenue" width="760"></p>

<sub>Captures prises depuis Tetra lui-même avec une bibliothèque de démonstration.</sub>

## Télécharger

Prenez la dernière version sur [GitHub Releases](https://github.com/Samek86/Tetra/releases). Tetra est un seul exécutable, `Tetra.exe` : aucun installateur requis. L'exe n'est pas encore signé Authenticode, donc Windows SmartScreen peut avertir au premier lancement.

## Raccourcis clavier

| Touche | Action |
| --- | --- |
| Double-clic sur un espace vide | Remonter au dossier parent |
| `Ctrl+D` | Ajouter aux favoris (fenêtre nom + groupe) |
| `Ctrl+Shift+E` | Afficher / masquer l'arborescence des dossiers |
| `Ctrl+Shift+D` | Comparer les dossiers |
| `Ctrl+T` | Nouvel onglet |
| `Ctrl+W` | Fermer l'onglet |
| `Ctrl+Shift+T` | Rouvrir l'onglet fermé |
| `Ctrl+Shift+A` | Rechercher les onglets ouverts et récemment fermés |
| `Ctrl+Shift+P` | Palette de commandes |
| `Ctrl+L` | Modifier le chemin |
| `Ctrl+F` | Filtrer / rechercher dans ce dossier |
| `Ctrl+Shift+F` | Rechercher dans ce dossier et ses sous-dossiers |
| `Ctrl+K` | Rechercher sur ce PC |
| `Space` | Aperçu Quick Look |
| `F2` | Renommer |
| `Ctrl+Shift+N` | Nouveau dossier |
| `Ctrl+Shift+C` | Copier le chemin |
| `Ctrl+Shift+B` | Afficher / masquer la barre de favoris |
| `Ctrl+Shift+O` | Gérer les favoris |
| `Alt+C / Alt+M` | Copier / déplacer vers l'autre volet |
| `Ctrl+,` | Réglages |

La liste complète est dans [docs/keyboard.md](docs/keyboard.md). Chaque raccourci peut être modifié dans les Réglages.

## Compiler depuis les sources

Tetra ne compile que pour Windows. Il vous faut Windows 10 ou 11, les outils de build MSVC et rustup.

```bash
cargo tetra                    # run (alias for cargo run --bin tetra)
cargo nextest run --workspace  # tests
```

Sur un autre système d'exploitation, le crate de l'app refuse de compiler sauf si `ARKE_UNPORTED=1` est défini. Cet interrupteur vérifie seulement que le code partagé compile ; ce n'est pas une version fonctionnelle pour Linux ou macOS.

## Licence

[AGPL-3.0](LICENSE), comme Arke. Tetra est un fork personnel maintenu sur [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra). Amont : [https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke).
