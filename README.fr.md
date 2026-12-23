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

# RustyWallpaper

Des fonds d'écran animés derrière les icônes du bureau sous Windows 11 x64 : vidéo, images fixes, GIF, pages web et scènes Wallpaper Engine, avec un studio pour les choisir et les régler. Fonctionne sous Explorer et dans le mode shell de rustyfiles.

![Le studio : la bibliothèque, le fond d'écran en cours dans la barre d'état, les commandes de la sélection](docs/screenshots/studio-installed.png) <!-- copy:ok -->

## Installation

Dans la [version v0.5.1](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1), prendre l'un des deux :

- **Programme d'installation** : lancer `rustywallpaper-0.5.1-setup-x64.exe`. Il ne demande pas de droits administrateur, installe dans `%LOCALAPPDATA%\Programs\RustyWallpaper`, ajoute un raccourci dans le menu Démarrer (icône de bureau en option) et une entrée de désinstallation, puis propose de lancer le studio. La bibliothèque et les réglages dans `%LOCALAPPDATA%\RustyWallpaper` restent après une désinstallation.
- **Zip** : décompresser `rustywallpaper-0.5.1-x64.zip` dans n'importe quel dossier et lancer `rustywallpaper.exe`. Garder `rustywallpaper.exe` et `rustywallpaper-engine.exe` ensemble : le studio démarre le moteur lui-même.

Demande Windows 11 x64 et un GPU Direct3D 11 ; les fonds d'écran web utilisent WebView2, que Windows 11 fournit déjà. Les binaires ne sont pas signés, SmartScreen peut demander une fois.

## Nouveautés de 0.5.1

- La pastille de la barre de titre dit pourquoi le fond d'écran est en pause (« En pause · plein écran sur cet écran », « En pause · pause par règle d'application ») et liste chaque écran au survol.
- Les vignettes de la bibliothèque portent un badge de type (Vidéo, Scène, Web, GIF, Image) avec la taille du fichier au survol.
- Ctrl+K ouvre la palette de commandes à côté de Ctrl+Maj+P ; taper le nom d'un fond d'écran l'affiche, Entrée l'applique. Ajoute « Aller aux écrans » et « Couper / rétablir le son ».
- Supprimer ou vider une playlist, retirer un élément d'une playlist et « Rétablir les réglages par défaut » laissent un message avec « Annuler » pendant six secondes.
- Sur la page Écrans, la carte « Fonds d'écran » au-dessus du plan se fait glisser : déposer un fond d'écran sur un moniteur le donne à cet écran.
- La page Performances s'ouvre sur une carte de coût en direct : la charge CPU du moteur lui-même (pourcentage d'un cœur, mesurée toutes les 2 s) en tracé de barres sur la dernière minute, et le préréglage de qualité que le palier de ce PC prend en charge, en un clic.
- Une bibliothèque vide invite à déposer des fichiers au lieu de rester blanche.

## Utilisation

- **Ajouter des fonds d'écran** avec **+ Ajouter** ou en déposant fichiers et dossiers sur la fenêtre. Ils restent dans `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Appliquer** met le fond d'écran choisi à l'écran. Chaque écran peut avoir son propre fond d'écran ou sa playlist (modes Cloner et Étendre aussi).
- **Win+T** ouvre le sélecteur de fond d'écran en plein écran depuis n'importe où. L'icône de la zone de notification ramène le studio.
- **Préférences** : transition en fondu ou par cercle, vitesse, cadrage, cinq réglages d'image, son, plafond d'images par seconde et règles de pause, fond d'écran jour/nuit, couleur d'accent, démarrage, vérification des mises à jour.
- **Extras** : 31 widgets de bureau, les propriétés utilisateur d'une scène modifiées dans l'Inspecteur, une copie « légère » ffmpeg pour les vidéos trop lourdes, les préréglages de qualité et les compteurs en direct sur la page Performances.
- La vérification des mises à jour signale seulement une version plus récente ; rien ne se télécharge ni ne s'installe tout seul.

## Benchmarks

Mesuré le 2026-12-23 sur cette machine : i7-7700K, GTX 1080, 16 Go de RAM, trois écrans totalisant 5040x1920. Chaque exécution a été laissée au repos avant un échantillon de 10 s. Le CPU est la part d'un cœur ; la mémoire, les octets privés.

| Fond d'écran | CPU (% d'un cœur) | Privé Mo |
|---|---|---|
| RustyWallpaper, vidéo 4K, 3 sorties | 12.0 / 12.4 | 272 / 273 |
| RustyWallpaper, scène `.pkg` animée à 2 calques, 3 sorties | 4.2 / 5.1 | 163 |
| RustyWallpaper, scène `.pkg` fixe à 2 calques, 3 sorties | 1.2 / 1.2 | 156 |
| frame-rust 2.3.3 `frame-tools run-video`, même vidéo 4K, 3 sorties | 16.9 | 1877 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` animée, 3 sorties | 1.4 / 1.6 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` fixe, 3 sorties | 0.0 / 0.3 | 145 |

- Deux exécutions chacune. La ligne vidéo de frame-rust utilise sa `libmpv-2.dll` fournie (libmpv 2.7), moteur `gpu-next-zero-copy`, décodage matériel sur les trois sorties : 16.9 % et 1877 Mo privés, contre 12.0-12.4 % et 272-273 Mo ici.
- Les deux parquent une scène fixe après sa première image : un rendu, GPU au repos, espace de travail réduit, puis rien tant que quelque chose ne change pas. frame-tools attend des événements ; ce moteur se réveille deux fois par seconde pour regarder.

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

## Limites

- Pas de navigateur Workshop ou communautaire ; pour partager une configuration, il faut envoyer les fichiers média avec un fichier de configuration exporté.
- Les projets Wallpaper Engine de type application ne tournent pas ; ceux de type web et scène tournent.
- Compilé et testé sous Windows 11 x64 seulement.

## Compilation

```
cargo build --release
```

Produit `rustywallpaper.exe` (le studio, paquet racine) et `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.1` construit l'exe d'installation à partir de ces deux binaires (demande Inno Setup 6) ; `python tools/package_addon.py` construit le zip. `--selector`, `--resident`, `--export-setup` et `--import-setup` sont les options du studio ; `rustywallpaper-engine.exe --status` affiche la version et l'état, `--help` liste les commandes du moteur.

## Communauté

Des questions, des idées, ou un fond d'écran à montrer : [rejoins le Discord](https://discord.gg/wj9ycNgHV6).

## Licence

MIT ; voir `LICENSE`. Les crates portés et leurs licences sont listés dans `THIRD_PARTY_NOTICES.md`.
