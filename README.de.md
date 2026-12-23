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

# RustyWallpaper

Live-Hintergründe hinter den Desktopsymbolen auf Windows 11 x64: Video, Standbilder, GIFs, Webseiten und Wallpaper-Engine-Szenen, mit einem Studio zum Auswählen und Einstellen. Läuft unter Explorer und im Shell-Modus von rustyfiles.

![Das Studio: Bibliothek, gerade laufendes Hintergrundbild in der Statusleiste, Bedienelemente für die Auswahl](docs/screenshots/studio-installed.png) <!-- copy:ok -->

## Installation

Aus dem [Release v0.5.1](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1) eines wählen:

- **Installer**: `rustywallpaper-0.5.1-setup-x64.exe` ausführen. Er braucht keine Administratorrechte, installiert nach `%LOCALAPPDATA%\Programs\RustyWallpaper`, legt eine Startmenü-Verknüpfung (Desktop-Symbol optional) und einen Eintrag zum Deinstallieren an und fragt, ob das Studio starten soll. Bibliothek und Einstellungen in `%LOCALAPPDATA%\RustyWallpaper` bleiben nach dem Deinstallieren erhalten.
- **ZIP**: `rustywallpaper-0.5.1-x64.zip` in einen beliebigen Ordner entpacken und `rustywallpaper.exe` starten. `rustywallpaper.exe` und `rustywallpaper-engine.exe` beisammen lassen: Das Studio startet die Engine selbst.

Braucht Windows 11 x64 und eine Direct3D-11-Grafikkarte; Web-Hintergründe nutzen WebView2, das Windows 11 schon mitbringt. Die Binärdateien sind nicht signiert, SmartScreen kann einmal nachfragen.

## Neu in 0.5.1

- Die Pille in der Titelleiste nennt den Grund für eine Pause ("Pausiert · Vollbild auf diesem Bildschirm", "Pausiert · durch App-Regel pausiert") und listet beim Überfahren jeden Bildschirm auf.
- Kacheln in der Bibliothek tragen ein Art-Abzeichen (Video, Szene, Web, GIF, Bild) mit der Dateigröße beim Überfahren.
- Strg+K öffnet neben Strg+Umschalt+P die Befehlspalette; ein eingetippter Name listet das Hintergrundbild auf, Enter wendet es an. Dazu "Zu Displays" und "Ton aus / an".
- Löschen oder Leeren einer Playlist, Entfernen eines Playlist-Eintrags und "Standards wiederherstellen" hinterlassen sechs Sekunden lang einen Hinweis mit "Rückgängig".
- Auf der Seite Displays lässt sich die Karte "Hintergründe" über der Karte ziehen: Auf einen Monitor fallen gelassen, bekommt dieser Bildschirm dieses Hintergrundbild.
- Die Seite Leistung beginnt mit einer Live-Kostenkarte: die CPU-Last der Engine selbst (Prozent eines Kerns, alle 2 s gemessen) als Balkenspur über die letzte Minute, dazu das Qualitätsprofil, das die Stufe dieses PCs trägt, mit einem Klick anzuwenden.
- Eine leere Bibliothek lädt zum Ablegen ein, statt leer zu bleiben.

## Benutzung

- **Hintergründe hinzufügen** über **+ Hinzufügen** oder indem Dateien oder Ordner aufs Fenster fallen. Sie bleiben in `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Anwenden** bringt das gewählte Hintergrundbild auf den Schirm. Jeder Bildschirm kann sein eigenes Hintergrundbild oder seine eigene Playlist haben (dazu Klon- und Span-Modus).
- **Win+T** öffnet die Vollbild-Auswahl von überall. Das Symbol im Infobereich holt das Studio zurück.
- **Einstellungen**: Überblendung oder Kreisübergang, Tempo, Einpassung, fünf Bildanpassungen, Ton, fps-Grenze und Pausenregeln, Tag- und Nacht-Hintergrund, Akzentfarbe, Autostart, Update-Prüfung.
- **Extras**: 31 Desktop-Widgets, Szenen-Eigenschaften im Inspector, eine "leichte" ffmpeg-Kopie für zu große Videos, Qualitätsprofile und Live-Zähler auf der Seite Leistung.
- Die Update-Prüfung meldet nur eine neuere Version; nichts lädt oder installiert sich von selbst.

## Benchmarks

Gemessen am 2026-12-23 auf diesem Rechner: i7-7700K, GTX 1080, 16 GB RAM, drei Bildschirme mit zusammen 5040x1920. Jeder Lauf wurde erst beruhigt, dann 10 s gemessen. CPU ist der Anteil eines Kerns; Speicher sind private Bytes.

| Hintergrundbild | CPU (% eines Kerns) | Privat MB |
|---|---|---|
| RustyWallpaper, 4K-Video, 3 Ausgänge | 12.0 / 12.4 | 272 / 273 |
| RustyWallpaper, animierte 2-Schicht-`.pkg`-Szene, 3 Ausgänge | 4.2 / 5.1 | 163 |
| RustyWallpaper, statische 2-Schicht-`.pkg`-Szene, 3 Ausgänge | 1.2 / 1.2 | 156 |
| frame-rust 2.3.3 `frame-tools run-video`, dasselbe 4K-Video, 3 Ausgänge | 16.9 | 1877 |
| frame-rust 2.3.3 `frame-tools run-scene`, animierte `.pkg`, 3 Ausgänge | 1.4 / 1.6 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, statische `.pkg`, 3 Ausgänge | 0.0 / 0.3 | 145 |

- Je zwei Läufe. Die Video-Zeile von frame-rust läuft mit ihrer mitgelieferten `libmpv-2.dll` (libmpv 2.7), Backend `gpu-next-zero-copy`, Hardware-Dekodierung auf allen drei Ausgängen: 16.9 % und 1877 MB privat, hier 12.0-12.4 % und 272-273 MB.
- Beide legen eine statische Szene nach ihrem ersten Bild still: einmal zeichnen, GPU im Leerlauf, Arbeitssatz getrimmt, dann nichts bis sich etwas ändert. frame-tools wartet auf Ereignisse; diese Engine wacht zweimal pro Sekunde auf und schaut nach.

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

## Grenzen

- Kein Workshop- oder Community-Browser; ein Setup teilen heißt, die Mediendateien mit einer exportierten Setup-Datei zu versenden.
- Wallpaper-Engine-Projekte vom Typ App laufen nicht; Web- und Szenenprojekte laufen.
- Nur auf Windows 11 x64 gebaut und getestet.

## Bauen

```
cargo build --release
```

Erzeugt `rustywallpaper.exe` (Studio, das Wurzelpaket) und `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.1` baut aus den beiden das Setup-exe (braucht Inno Setup 6); `python tools/package_addon.py` baut die ZIP. `--selector`, `--resident`, `--export-setup` und `--import-setup` sind die Schalter des Studios; `rustywallpaper-engine.exe --status` druckt Build und Zustand, `--help` listet die Befehle der Engine.

## Community

Fragen, Ideen oder ein Hintergrundbild, das man zeigen sollte: [komm in den Discord](https://discord.gg/wj9ycNgHV6).

## Lizenz

MIT; siehe `LICENSE`. Portierte Crates und ihre Lizenzen stehen in `THIRD_PARTY_NOTICES.md`.
