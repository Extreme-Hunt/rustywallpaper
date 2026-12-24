<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <b>Français</b> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets-logo/rustywallpaper-lockup-for-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets-logo/rustywallpaper-lockup-for-light.svg">
    <img src="assets-logo/rustywallpaper-lockup-for-light.svg" alt="RustyWallpaper" width="560">
  </picture>
</p>

<p align="center">
  <b>Fonds d'écran animés pour Windows 10 et 11, créés à partir de zéro dans Rust.</b><br>
  Vidéos, images fixes, GIF, pages Web et scènes Wallpaper Engine derrière les icônes de votre bureau.<br>
  Un studio pour chaque écran, 31 widgets de bureau et un aperçu en direct de ce que fait le moteur.
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Dernière version"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 et 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="Licence MIT"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="Le studio : la bibliothèque, le fond d'écran en cours dans la barre d'état, les commandes de la sélection" width="100%">
</p>

<p align="center">
  <a href="#install"><b>Installation</b></a> ·
  <a href="#what-it-does"><b>Ce qu'il fait</b></a> ·
  <a href="#screenshots"><b>Captures d'écran</b></a> ·
  <a href="#benchmarks"><b>Benchmarks</b></a> ·
  <a href="#build"><b>Compilation</b></a>
</p>

<a id="install"></a>
## Installation

**Windows 10 (version 2004 ou ultérieure) ou Windows 11, x64, avec un GPU Direct3D 11.** Les fonds d'écran Web utilisent WebView2. Téléchargez depuis la [version v0.5.2](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.2) :

| [Programme d'installation](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-setup-x64.exe) | [Zip](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-x64.zip) |
|---|---|
| `rustywallpaper-0.5.2-setup-x64.exe` | `rustywallpaper-0.5.2-x64.zip` |
| Installation par utilisateur sur `%LOCALAPPDATA%\Programs\RustyWallpaper`, raccourci du menu Démarrer, icône de bureau facultative et entrée de désinstallation. Aucun droit d'administrateur. | Décompressez n'importe où et exécutez `rustywallpaper.exe`. Gardez `rustywallpaper.exe` et `rustywallpaper-engine.exe` ensemble ; le studio démarre le moteur lui-même. |

Votre bibliothèque et vos paramètres dans `%LOCALAPPDATA%\RustyWallpaper` sont conservés après une désinstallation. Les binaires ne sont pas signés, donc SmartScreen peut le demander une seule fois.

## Points forts

| Fonds d'écran et scènes | Écrans et listes de lecture | Commandes de lecture |
|---|---|---|
| Vidéo, images fixes, GIF, pages Web et scènes Wallpaper Engine, dans une seule bibliothèque. Fonctionne derrière Explorer et en mode shell rustyfiles. | Fonds d'écran et listes de lecture par écran, dispositions Clone et Span, une carte de moniteur et un sélecteur de fond d'écran sur **Win+T** depuis n'importe où. | 31 widgets de bureau, 4 modes de cadrage, transitions, vitesse, audio, plafond d’images par seconde, règles de pause, fond d'écran jour/nuit et couleur d'accentuation. |

- **Un studio qui montre l'état.** La barre de titre indique quel fond d'écran est en direct et pourquoi il est en pause. Passez-le pour voir chaque affichage.
- **Clavier.** **Ctrl+K** ouvre la palette de commandes ; **Ctrl+Shift+P** ouvre les Préférences ; **Win+T** ouvre le sélecteur de fond d'écran plein écran.
- **Une page de performances avec des chiffres réels.** Processeur du moteur en direct (% d'un cœur), mémoire, taux actuel, nombre de décodeurs et temps de disponibilité, avec une trace d'une minute et le préréglage que ce PC peut gérer.
- **Copies plus légères pour les vidéos lourdes.** Créez une copie ffmpeg plus petite, lisez-la à la place de l'original et conservez l'original intact.
- **Scènes réellement modifiables.** Les scènes Wallpaper Engine `.pkg` s'exécutent avec leurs calques, effets, particules et scripts ; les propriétés de l'utilisateur de la scène sont modifiées dans l'inspecteur.
- **Mémoire sur vidéo 4K.** Une vidéo 4K sur trois écrans utilise ici 272 à 273 Mo de mémoire privée contre 1 877 Mo pour le pipeline libmpv de frame-rust ; voir [Benchmarks](#benchmarks).
- **Plus de contrôles.** Règles de pause automatique, règles de batterie et de session à distance, horaires jour/nuit, lecture aléatoire et boucle de playlist, exportation et importation d'un fichier de configuration.

<a id="screenshots"></a>
## Captures d'écran

| Widgets | Écrans |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets: widgets de bureau actifs et aperçus en direct" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Écrans: surveiller la carte et les cartes de papier peint par écran" width="100%"> |
| **31 widgets :** horloges, heure mondiale, cartes d'égaliseur, éditeur de mise en page et aperçus en direct. | **Chaque écran séparément :** cartographiez la disposition, attribuez un fond d'écran par écran, puis faites glisser les fonds d'écran sur la carte. |
| **Préférences** | **Performances** |
| <img src="docs/screenshots/studio-preferences.png" alt="Préférences: apparence, lecture et copies plus légères" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performances: tendance du moteur en direct et préréglages de lecture" width="100%"> |
| Couleur d'accentuation, police, taille du texte, animations, transitions, lecture et copies plus légères. | Trace du processeur et de la mémoire en direct, préréglages de qualité, fréquence d'images, taille de rendu et régulateur de qualité. |

<a id="what-it-does"></a>
## Ce qu'il fait

- **Choisissez des fonds d'écran.** Vidéo, images fixes, GIF, pages Web et scènes Wallpaper Engine `.pkg`. Ajoutez-les avec **+ Ajouter** ou déposez des fichiers ou des dossiers sur la fenêtre ; ils restent dans `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Appliquer et organiser.** Mettez le fond d'écran sélectionné à l'écran avec **Appliquer**. Chaque écran peut avoir son propre fond d'écran ou playlist, avec également les modes **Clone** et **Span**.
- **Régler la lecture.** Ajuster, remplir, étirer et centrer ; vitesse de lecture ; transitions en fondu ou par révélation circulaire ; cinq ajustements visuels ; audio ; plafond de fréquence d'images ; règles de pause ; fond d'écran jour/nuit ; couleur d'accent.
- **Utilisez des widgets.** 31 widgets de bureau, dont des horloges, l'heure mondiale et un égaliseur. Choisissez la mise en page partagée ou celle d'un fond d'écran, puis modifiez l'aperçu et la position d'un widget.
- **Contrôle depuis le clavier.** **Ctrl+K** ouvre la palette de commandes : saisissez le nom d'un fond d'écran et appuyez sur Entrée pour l'appliquer ; il ajoute également **Aller aux écrans** et **Désactiver/Réactiver les sons**. **Ctrl+Shift+P** ouvre les Préférences ; **Win+T** ouvre le sélecteur de fond d'écran n'importe où.
- **Performances.** La page s'ouvre avec une carte de coût en direct : CPU du moteur (% d'un cœur) sur la dernière minute, taux actuel, mémoire, décodeurs et disponibilité, avec le préréglage de qualité pris en charge par ce PC.
- **Copies plus légères.** Créez une copie ffmpeg plus légère pour les vidéos surdimensionnées et lisez-la à la place.
- **Annuler les erreurs.** La suppression ou l'effacement d'une liste de lecture, la suppression d'un élément de liste de lecture et la réinitialisation des valeurs par défaut laissent un toast d'annulation de six secondes.
- **Gardez une configuration portable.** Attribuez des fonds d'écran, enregistrez une liste de lecture, exportez un fichier de configuration et importez-le sur un autre PC. La vérification des mises à jour signale uniquement une version plus récente ; rien ne se télécharge ou ne s'installe tout seul.

### Nouveautés de 0.5.1

- La pastille de la barre de titre dit pourquoi le fond d'écran est en pause (« En pause · plein écran sur cet écran », « En pause · pause par règle d'application ») et liste chaque écran au survol.
- Les vignettes de la bibliothèque portent un badge de type (Vidéo, Scène, Web, GIF, Image) avec la taille du fichier au survol.
- Ctrl+K ouvre la palette de commandes à côté de Ctrl+Maj+P ; taper le nom d'un fond d'écran l'affiche, Entrée l'applique. Ajoute « Aller aux écrans » et « Couper / rétablir le son ».
- Supprimer ou vider une playlist, retirer un élément d'une playlist et « Rétablir les réglages par défaut » laissent un message avec « Annuler » pendant six secondes.
- Sur la page Écrans, la carte « Fonds d'écran » au-dessus du plan se fait glisser : déposer un fond d'écran sur un moniteur le donne à cet écran.
- La page Performances s'ouvre sur une carte de coût en direct : la charge CPU du moteur lui-même (pourcentage d'un cœur, mesurée toutes les 2 s) en tracé de barres sur la dernière minute, et le préréglage de qualité que le palier de ce PC prend en charge, en un clic.
- Une bibliothèque vide invite à déposer des fichiers au lieu de rester blanche.

<a id="benchmarks"></a>
## Benchmarks

Mesuré le 2026-12-23 sur cette machine : i7-7700K, GTX 1080, 16 Go de RAM, trois écrans totalisant 5040x1920. Chaque exécution a été laissée au repos avant un échantillon de 10 s. Le CPU est la part d'un cœur ; la mémoire, les octets privés.

| Charge de travail, trois sorties | Processeur RustyWallpaper | RustyWallpaper Mo privé | Processeur frame-rust 2.3.3 | frame-rust Mo privé |
|---|--:|--:|--:|--:|
| Vidéo 4K | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Scène animée `.pkg` à 2 couches | 4.2 / 5.1% | 163 | 1.4 / 1.6% | 149 |
| Scène `.pkg` statique à 2 couches | 1.2 / 1.2% | 156 | 0.0 / 0.3% | 145 |

- Deux exécutions chacune. La ligne vidéo de frame-rust utilise sa `libmpv-2.dll` fournie (libmpv 2.7), moteur `gpu-next-zero-copy`, décodage matériel sur les trois sorties : 16.9 % et 1877 Mo privés, contre 12.0-12.4 % et 272-273 Mo ici.
- Les deux parquent une scène fixe après sa première image : un rendu, GPU au repos, espace de travail réduit, puis rien tant que quelque chose ne change pas. frame-tools attend des événements ; ce moteur se réveille deux fois par seconde pour regarder.

<details>
<summary><b>Chaque mesure et comment elle a été prise</b></summary>

Mêmes scènes, espace de travail contre mémoire privée (30 fps, 3 sorties) :

| Programme | Espace de travail Mo | Privé Mo |
|---|---|---|
| Moteur RustyWallpaper, `.pkg` animée | 112 | 163 |
| Moteur RustyWallpaper, `.pkg` fixe | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` animée | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` fixe | 2 / 4 | 145 |

Vraie scène Wallpaper Engine : « Stray Feline » (Workshop 3085606089 : 13 calques, 2 effets, 2 systèmes de particules, 1 marionnette, 8 scripts), 30 fps, 70 s au repos, puis 5 échantillons de 8 s, médiane (plage) :

| Programme | Écrans (résolution) | CPU (% d'un cœur) | Espace de travail Mo | Privé Mo |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| Moteur RustyWallpaper | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| Moteur RustyWallpaper | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- Les deux couvrent tous les écrans par défaut. Les lignes à un écran utilisent le réglage propre à chaque moteur : frame-rust `--monitor`, ce moteur `behavior.only_output` = `"primary"` (l'option de sortie unique du studio, qui accepte aussi l'identifiant stable d'un écran). Un nom sans correspondance retombe sur toutes les sorties. frame-tools tournait avec `--fps 30 --no-pause --mute`, ce moteur à ses 30 fps par défaut.
- L'attente compte pour l'espace de travail : ce moteur le réduit après le démarrage puis toutes les 60 s, donc un échantillon pris 12 s après le lancement lit la valeur d'avant réduction (191-195 Mo sur trois écrans) et non les 37-40 Mo stables.
- Les plages de CPU sont larges et se recouvrent ; l'écart entre les deux moteurs tient dans la dispersion de cette scène d'une exécution à l'autre. La mémoire privée est proche : après la première image d'une nouvelle scène, ce moteur ramasse ses déchets de script et réduit l'espace de travail (comme frame-tools au chargement). Cela a fait passer le chiffre à trois écrans de 299-301 Mo à 290-294 Mo, contre 289-294 Mo pour frame-tools ; le chiffre à un écran n'a pas bougé (259 Mo avant et après), le gain à trois écrans est donc mince. Un écran : 260 Mo contre 254 Mo pour frame-tools.
- Wallpaper Engine lui-même (`wallpaper64.exe`) n'est pas installé ici, sa ligne ne peut donc pas être mesurée. Le README de frame-rust place la même scène sur un Ryzen 9 8945H / Radeon 780M en 1080p30 (une autre machine) à 44.9 Mo d'espace de travail / 226.0 Mo privés pour frame-rust et 202.3 / 308.6 Mo pour Wallpaper Engine.

</details>

## Utilisation

- **Ajouter des fonds d'écran** avec **+ Ajouter** ou en déposant fichiers et dossiers sur la fenêtre. Ils restent dans `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Appliquer** met le fond d'écran choisi à l'écran. Chaque écran peut avoir son propre fond d'écran ou sa playlist (modes Cloner et Étendre aussi).
- **Win+T** ouvre le sélecteur de fond d'écran en plein écran depuis n'importe où. L'icône de la zone de notification ramène le studio.
- **Préférences** : transition en fondu ou par cercle, vitesse, cadrage, cinq réglages d'image, son, plafond d'images par seconde et règles de pause, fond d'écran jour/nuit, couleur d'accent, démarrage, vérification des mises à jour.
- **Extras** : 31 widgets de bureau, les propriétés utilisateur d'une scène modifiées dans l'Inspecteur, une copie « légère » ffmpeg pour les vidéos trop lourdes, les préréglages de qualité et les compteurs en direct sur la page Performances.
- La vérification des mises à jour signale seulement une version plus récente ; rien ne se télécharge ni ne s'installe tout seul.

## Limites

- Pas de navigateur Workshop ou communautaire ; pour partager une configuration, il faut envoyer les fichiers média avec un fichier de configuration exporté.
- Les projets Wallpaper Engine de type application ne tournent pas ; ceux de type web et scène tournent.
- Construit et testé sur Windows 11 x64. Sur Windows 10, le studio revient au look Solid et n'a pas encore fonctionné sur du vrai matériel Windows 10.

<a id="build"></a>
## Compilation

```
cargo build --release
```

Produit `rustywallpaper.exe` (le studio, paquet racine) et `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.2` construit l'exe d'installation à partir de ces deux binaires (demande Inno Setup 6) ; `python tools/package_addon.py` construit le zip. `--selector`, `--resident`, `--export-setup` et `--import-setup` sont les options du studio ; `rustywallpaper-engine.exe --status` affiche la version et l'état, `--help` liste les commandes du moteur.

## Communauté

Des questions, des idées, ou un fond d'écran à montrer : [rejoins le Discord](https://discord.gg/wj9ycNgHV6).

## Licence

MIT ; voir `LICENSE`. Les crates portés et leurs licences sont listés dans `THIRD_PARTY_NOTICES.md`.
