<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <b>Deutsch</b> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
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
  <b>Live-Hintergrundbilder für Windows 10 und 11, von Grund auf in Rust erstellt.</b><br>
  Videos, Standbilder, GIFs, Webseiten und Wallpaper Engine-Szenen hinter Ihren Desktop-Symbolen.<br>
  Ein Studio für jedes Display, 31 Desktop-Widgets und ein Live-Blick auf die Arbeit der Engine.
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Neueste Veröffentlichung"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 und 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="MIT-Lizenz"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="Das Studio: Bibliothek, gerade laufendes Hintergrundbild in der Statusleiste, Bedienelemente für die Auswahl" width="100%">
</p>

<p align="center">
  <a href="#install"><b>Installation</b></a> ·
  <a href="#what-it-does"><b>Was es bewirkt</b></a> ·
  <a href="#screenshots"><b>Screenshots</b></a> ·
  <a href="#benchmarks"><b>Benchmarks</b></a> ·
  <a href="#build"><b>Bauen</b></a>
</p>

<a id="install"></a>
## Installation

**Windows 10 (Version 2004 oder neuer) oder Windows 11, x64, mit einer Direct3D 11-GPU.** Web-Hintergrundbilder verwenden WebView2. Download von der [Version v0.5.2](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.2):

| [Installer](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-setup-x64.exe) | [ZIP](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-x64.zip) |
|---|---|
| `rustywallpaper-0.5.2-setup-x64.exe` | `rustywallpaper-0.5.2-x64.zip` |
| Installation pro Benutzer auf `%LOCALAPPDATA%\Programs\RustyWallpaper`, Startmenü-Verknüpfung, optionales Desktop-Symbol und ein Deinstallationseintrag. Keine Administratorrechte. | Entpacken Sie es in einen beliebigen Ordner und führen Sie `rustywallpaper.exe` aus. Halten Sie `rustywallpaper.exe` und `rustywallpaper-engine.exe` zusammen; das Studio startet die Engine selbst. |

Ihre Bibliothek und Einstellungen in `%LOCALAPPDATA%\RustyWallpaper` bleiben nach einer Deinstallation erhalten. Die Binärdateien sind nicht signiert, daher fragt SmartScreen möglicherweise einmal nach.

## Höhepunkte

| Hintergrundbilder und Szenen | Displays und Wiedergabelisten | Wiedergabesteuerung |
|---|---|---|
| Videos, Standbilder, GIFs, Webseiten und Wallpaper Engine-Szenen in einer Bibliothek. Funktioniert hinter dem Explorer und im Shell-Modus von rustyfiles. | Hintergrundbilder und Wiedergabelisten pro Display, Clone-and-Span-Layouts, eine Monitorkarte und eine Hintergrundauswahl auf **Win+T** von überall aus. | 31 Desktop-Widgets, 4 Anpassungsmodi, Übergänge, Geschwindigkeit, Audio, Bildbegrenzung, Pausenregeln, Tag/Nacht-Hintergrundbild und Akzentfarbe. |

- **Ein Studio, das den Status anzeigt.** In der Titelleiste wird angezeigt, welches Hintergrundbild aktiv ist und warum es pausiert ist. Bewegen Sie den Mauszeiger darüber, um die einzelnen Anzeigen anzuzeigen.
- **Tastatur.** **Ctrl+K** öffnet die Befehlspalette; **Ctrl+Shift+P** öffnet die Einstellungen; **Win+T** öffnet die Vollbild-Hintergrundauswahl.
- **Eine Leistungsseite mit echten Zahlen.** Live-Engine-CPU (% eines Kerns), Speicher, aktuelle Rate, Decoder-Anzahl und Betriebszeit, mit einer Spur über die letzte Minute und der Voreinstellung, die dieser PC unterstützt.
- **Leichtere Kopien für große Videos.** Erstellen Sie eine kleinere ffmpeg-Kopie, spielen Sie sie anstelle des Originals ab und lassen Sie das Original unberührt.
- **Szenen, die wirklich bearbeitet werden können.** Wallpaper Engine `.pkg`-Szenen werden mit ihren Ebenen, Effekten, Partikeln und Skripten ausgeführt; Benutzereigenschaften der Szene werden im Inspektor bearbeitet.
- **Speicher auf 4K-Video.** Ein 4K-Video auf drei Displays verbraucht hier 272–273 MB privaten Speicher gegenüber 1.877 MB für die libmpv-Pipeline von frame-rust; siehe [Benchmarks](#benchmarks).
- **Mehr Steuerelemente.** Regeln für automatische Pause, Regeln für Akku und Remote-Sitzung, Tag-/Nachtpläne, Zufallswiedergabe und Schleife der Wiedergabeliste, Exportieren und Importieren einer Setup-Datei.

<a id="screenshots"></a>
## Screenshots

| Widgets | Displays |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets: aktive Desktop-Widgets und Live-Vorschauen" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Displays: Monitorkarte und Bildschirmhintergrundkarten" width="100%"> |
| **31 Widgets:** Uhren, Weltzeit, Equalizer-Karten, Layout-Editor und Live-Vorschauen. | **Jeder Monitor für sich:** Ordnen Sie das Layout zu, weisen Sie jedem Display ein Hintergrundbild zu und ziehen Sie dann Hintergrundbilder auf die Karte. |
| **Einstellungen** | **Leistung** |
| <img src="docs/screenshots/studio-preferences.png" alt="Einstellungen: Aussehen, Wiedergabe und hellere Kopien" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Leistung: Live-Engine-Trend und Wiedergabevoreinstellungen" width="100%"> |
| Akzentfarbe, Schriftart, Textgröße, Animationen, Übergänge, Wiedergabe und hellere Kopien. | Live-CPU- und Speicherspur, Qualitätsvoreinstellungen, Bildrate, Rendergröße und Qualitätsregler. |

<a id="what-it-does"></a>
## Was es bewirkt

- **Hintergrundbilder auswählen.** Videos, Standbilder, GIFs, Webseiten und Wallpaper Engine `.pkg` Szenen. Fügen Sie sie mit **+ Hinzufügen** hinzu oder legen Sie Dateien oder Ordner im Fenster ab; sie bleiben in `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Anwenden und anordnen.** Bringen Sie das ausgewählte Hintergrundbild mit **Anwenden** auf den Bildschirm. Jedes Display kann über ein eigenes Hintergrundbild oder eine eigene Wiedergabeliste verfügen, auch mit den Modi **Klonen** und **Span**.
- **Wiedergabe abstimmen.** Anpassen, Füllen, Strecken und Zentrieren; Wiedergabegeschwindigkeit; Crossfade- oder Kreisübergänge; fünf visuelle Anpassungen; Audio; Bildratenbegrenzung; Pausenregeln; Tag/Nacht-Hintergrundbild; Akzentfarbe.
- **Widgets verwenden.** 31 Desktop-Widgets, darunter Uhren, Weltzeit und ein Equalizer. Wählen Sie das gemeinsame Layout oder das eigene Hintergrundbild und bearbeiten Sie dann die Vorschau und Position eines Widgets.
- **Steuerung über die Tastatur.** **Ctrl+K** öffnet die Befehlspalette: Geben Sie den Namen eines Hintergrundbilds ein und drücken Sie die Eingabetaste, um es anzuwenden. Außerdem werden **Zu Displays wechseln** und **Töne stummschalten/Stummschaltung aufheben** hinzugefügt. **Ctrl+Shift+P** öffnet die Einstellungen; **Win+T** öffnet die Hintergrundbildauswahl an einer beliebigen Stelle.
- **Leistung.** Die Seite wird mit einer Live-Kostenkarte geöffnet: Engine-CPU (% eines Kerns) in der letzten Minute, aktuelle Rate, Speicher, Decoder und Betriebszeit, mit der von diesem PC unterstützten Qualitätsvoreinstellung.
- **Leichtere Kopien.** Erstellen Sie eine leichtere ffmpeg-Kopie für übergroße Videos und spielen Sie diese stattdessen ab.
- **Fehler rückgängig machen.** Das Löschen oder Leeren einer Wiedergabeliste, das Entfernen eines Wiedergabelistenelements und das Zurücksetzen auf Standardeinstellungen hinterlassen einen sechs Sekunden langen Rückgängig-Toast.
- **Halten Sie ein Setup portabel.** Weisen Sie Hintergrundbilder zu, speichern Sie eine Wiedergabeliste, exportieren Sie eine Setup-Datei und importieren Sie sie auf einem anderen PC. Die Update-Prüfung meldet nur eine neuere Version; nichts lädt herunter oder installiert sich.

### Neu in 0.5.1

- Die Pille in der Titelleiste nennt den Grund für eine Pause ("Pausiert · Vollbild auf diesem Bildschirm", "Pausiert · durch App-Regel pausiert") und listet beim Überfahren jeden Bildschirm auf.
- Kacheln in der Bibliothek tragen ein Art-Abzeichen (Video, Szene, Web, GIF, Bild) mit der Dateigröße beim Überfahren.
- Strg+K öffnet neben Strg+Umschalt+P die Befehlspalette; ein eingetippter Name listet das Hintergrundbild auf, Enter wendet es an. Dazu "Zu Displays" und "Ton aus / an".
- Löschen oder Leeren einer Playlist, Entfernen eines Playlist-Eintrags und "Standards wiederherstellen" hinterlassen sechs Sekunden lang einen Hinweis mit "Rückgängig".
- Auf der Seite Displays lässt sich die Karte "Hintergründe" über der Karte ziehen: Auf einen Monitor fallen gelassen, bekommt dieser Bildschirm dieses Hintergrundbild.
- Die Seite Leistung beginnt mit einer Live-Kostenkarte: die CPU-Last der Engine selbst (Prozent eines Kerns, alle 2 s gemessen) als Balkenspur über die letzte Minute, dazu das Qualitätsprofil, das die Stufe dieses PCs trägt, mit einem Klick anzuwenden.
- Eine leere Bibliothek lädt zum Ablegen ein, statt leer zu bleiben.

<a id="benchmarks"></a>
## Benchmarks

Gemessen am 2026-12-23 auf diesem Rechner: i7-7700K, GTX 1080, 16 GB RAM, drei Bildschirme mit zusammen 5040x1920. Jeder Lauf wurde erst beruhigt, dann 10 s gemessen. CPU ist der Anteil eines Kerns; Speicher sind private Bytes.

| Last, drei Ausgänge | RustyWallpaper-CPU | RustyWallpaper privater MB | frame-rust 2.3.3 CPU | frame-rust privater MB |
|---|--:|--:|--:|--:|
| 4K-Video | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Animierte 2-Ebenen-`.pkg`-Szene | 4.2 / 5.1% | 163 | 1.4 / 1.6% | 149 |
| Statische 2-Ebenen-`.pkg`-Szene | 1.2 / 1.2% | 156 | 0.0 / 0.3% | 145 |

- Je zwei Läufe. Die Video-Zeile von frame-rust läuft mit ihrer mitgelieferten `libmpv-2.dll` (libmpv 2.7), Backend `gpu-next-zero-copy`, Hardware-Dekodierung auf allen drei Ausgängen: 16.9 % und 1877 MB privat, hier 12.0-12.4 % und 272-273 MB.
- Beide legen eine statische Szene nach ihrem ersten Bild still: einmal zeichnen, GPU im Leerlauf, Arbeitssatz getrimmt, dann nichts bis sich etwas ändert. frame-tools wartet auf Ereignisse; diese Engine wacht zweimal pro Sekunde auf und schaut nach.

<details>
<summary><b>Jede Messung und wie sie durchgeführt wurde</b></summary>

Dieselben Szenen, Arbeitssatz gegen privaten Speicher (30 fps, 3 Ausgänge):

| Programm | Arbeitssatz MB | Privat MB |
|---|---|---|
| RustyWallpaper-Engine, animierte `.pkg` | 112 | 163 |
| RustyWallpaper-Engine, statische `.pkg` | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`, animierte `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, statische `.pkg` | 2 / 4 | 145 |

Echte Wallpaper-Engine-Szene "Stray Feline" (Workshop 3085606089: 13 Ebenen, 2 Effekte, 2 Partikelsysteme, 1 Puppet, 8 Skripte), 30 fps, 70 s beruhigt, dann 5 Proben von 8 s, Median (Bereich):

| Programm | Bildschirme (Auflösung) | CPU (% eines Kerns) | Arbeitssatz MB | Privat MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper-Engine | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper-Engine | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- Beide decken standardmäßig jeden Bildschirm ab. Die Zeilen mit einem Bildschirm nutzen die jeweilige eigene Einstellung: frame-rust `--monitor`, diese Engine `behavior.only_output` = `"primary"` (die Einzelausgabe-Option des Studios, die auch eine stabile Kennung eines Bildschirms annimmt). Passen Namen nicht, fallen beide auf alle Ausgänge zurück. frame-tools lief mit `--fps 30 --no-pause --mute`, diese Engine mit den voreingestellten 30 fps.
- Das Warten lohnt sich für den Arbeitssatz: Diese Engine trimmt ihn nach dem Start und dann alle 60 s, eine Probe 12 s nach dem Start liest also den Wert vor dem Trimmen (191-195 MB auf drei Bildschirmen) statt der stabilen 37-40 MB.
- Die CPU-Bereiche sind weit und überlappen; der Abstand zwischen den Engines liegt in der Streuung dieses Szenarios von Lauf zu Lauf. Der private Speicher ist nah dran: Nach dem ersten Bild einer neuen Szene sammelt diese Engine ihren Skript-Müll ein und trimmt den Arbeitssatz (wie frame-tools beim Laden). Das brachte den Wert für drei Bildschirme von 299-301 MB auf 290-294 MB gegenüber 289-294 MB bei frame-tools; der Wert für einen Bildschirm blieb gleich (259 MB davor und danach), der Gewinn bei drei Bildschirmen ist also klein. Ein Bildschirm: 260 MB gegen 254 MB bei frame-tools.
- Wallpaper Engine selbst (`wallpaper64.exe`) ist hier nicht installiert, seine Zeile lässt sich also nicht messen. Das README von frame-rust nennt dieselbe Szene auf einem Ryzen 9 8945H / Radeon 780M mit 1080p30 (ein anderer Rechner): 44.9 MB Arbeitssatz / 226.0 MB privat für frame-rust und 202.3 / 308.6 MB für Wallpaper Engine.

</details>

## Benutzung

- **Hintergründe hinzufügen** über **+ Hinzufügen** oder indem Dateien oder Ordner aufs Fenster fallen. Sie bleiben in `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Anwenden** bringt das gewählte Hintergrundbild auf den Schirm. Jeder Bildschirm kann sein eigenes Hintergrundbild oder seine eigene Playlist haben (dazu Klon- und Span-Modus).
- **Win+T** öffnet die Vollbild-Auswahl von überall. Das Symbol im Infobereich holt das Studio zurück.
- **Einstellungen**: Überblendung oder Kreisübergang, Tempo, Einpassung, fünf Bildanpassungen, Ton, fps-Grenze und Pausenregeln, Tag- und Nacht-Hintergrund, Akzentfarbe, Autostart, Update-Prüfung.
- **Extras**: 31 Desktop-Widgets, Szenen-Eigenschaften im Inspector, eine "leichte" ffmpeg-Kopie für zu große Videos, Qualitätsprofile und Live-Zähler auf der Seite Leistung.
- Die Update-Prüfung meldet nur eine neuere Version; nichts lädt oder installiert sich von selbst.

## Grenzen

- Kein Workshop- oder Community-Browser; ein Setup teilen heißt, die Mediendateien mit einer exportierten Setup-Datei zu versenden.
- Wallpaper-Engine-Projekte vom Typ App laufen nicht; Web- und Szenenprojekte laufen.
- Gebaut und getestet auf Windows 11 x64. Auf Windows 10 greift das Studio auf den Solid-Look zurück und wurde noch nicht auf echter Windows 10-Hardware ausgeführt.

<a id="build"></a>
## Bauen

```
cargo build --release
```

Erzeugt `rustywallpaper.exe` (Studio, das Wurzelpaket) und `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.2` baut aus den beiden das Setup-exe (braucht Inno Setup 6); `python tools/package_addon.py` baut die ZIP. `--selector`, `--resident`, `--export-setup` und `--import-setup` sind die Schalter des Studios; `rustywallpaper-engine.exe --status` druckt Build und Zustand, `--help` listet die Befehle der Engine.

## Community

Fragen, Ideen oder ein Hintergrundbild, das man zeigen sollte: [komm in den Discord](https://discord.gg/wj9ycNgHV6).

## Lizenz

MIT; siehe `LICENSE`. Portierte Crates und ihre Lizenzen stehen in `THIRD_PARTY_NOTICES.md`.
