<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <b>Español</b> ·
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
  <b>Fondos de pantalla animados para Windows 10 y 11, creados desde cero en Rust.</b><br>
  Vídeo, imágenes fijas, GIF, páginas web y escenas Wallpaper Engine detrás de los iconos de tu escritorio.<br>
  Un estudio para cada pantalla, 31 widgets de escritorio y una mirada en vivo a lo que está haciendo el motor.
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Última versión"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 y 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="Licencia MIT"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="El estudio: la biblioteca, el fondo que se está reproduciendo en la barra de estado, los controles de la selección" width="100%">
</p>

<p align="center">
  <a href="#install"><b>Instalación</b></a> ·
  <a href="#what-it-does"><b>Qué hace</b></a> ·
  <a href="#screenshots"><b>Capturas de pantalla</b></a> ·
  <a href="#benchmarks"><b>Pruebas de rendimiento</b></a> ·
  <a href="#build"><b>Compilación</b></a>
</p>

<a id="install"></a>
## Instalación

**Windows 10 (versión 2004 o posterior) o Windows 11, x64, con una GPU Direct3D 11.** Los fondos de pantalla web utilizan WebView2. Descargue desde la [versión v0.5.1](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1):

| [Instalador](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.1/rustywallpaper-0.5.1-setup-x64.exe) | [Zip](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.1/rustywallpaper-0.5.1-x64.zip) |
|---|---|
| `rustywallpaper-0.5.1-setup-x64.exe` | `rustywallpaper-0.5.1-x64.zip` |
| Instalación por usuario en `%LOCALAPPDATA%\Programs\RustyWallpaper`, acceso directo al menú Inicio, icono de escritorio opcional y una entrada de desinstalación. Sin derechos de administrador. | Descomprima en cualquier lugar y ejecute `rustywallpaper.exe`. Mantenga juntos `rustywallpaper.exe` y `rustywallpaper-engine.exe`; el estudio inicia el motor por sí mismo. |

Su biblioteca y configuración en `%LOCALAPPDATA%\RustyWallpaper` sobreviven a una desinstalación. Los binarios no están firmados, por lo que SmartScreen puede preguntar una vez.

## Lo más destacado

| Fondos de pantalla y escenas | Pantallas y listas de reproducción | Controles de reproducción |
|---|---|---|
| Vídeo, imágenes fijas, GIF, páginas web y escenas de Wallpaper Engine, en una sola biblioteca. Funciona detrás de Explorer y en modo shell de rustyfiles. | Fondos de pantalla y listas de reproducción por pantalla, diseños Clonar y Span, un mapa de monitores y un selector de fondos de pantalla en **Win+T** desde cualquier lugar. | 31 widgets de escritorio, 4 modos de ajuste, transiciones, velocidad, audio, límite de fotograma, reglas de pausa, fondo de pantalla día/noche y color de acento. |

- **Un estudio que muestra el estado.** La pastilla de la barra de título dice qué fondo de pantalla está activo y por qué está en pausa. Pase el cursor sobre él para ver cada pantalla.
- **Teclado.** **Ctrl+K** abre la paleta de comandos; **Ctrl+Shift+P** abre Preferencias; **Win+T** abre el selector de fondos de pantalla de pantalla completa.
- **Una página de rendimiento con números reales.** CPU del motor en vivo (% de un núcleo), memoria, velocidad actual, recuento de decodificadores y tiempo de actividad, con un seguimiento de un minuto y el ajuste preestablecido que esta PC puede manejar.
- **Copias más ligeras para videos pesados.** Haga una copia ffmpeg más pequeña, reprodúzcala en lugar del original y mantenga el original intacto.
- **Escenas que son realmente editables.** Las escenas Wallpaper Engine `.pkg` se ejecutan con sus capas, efectos, partículas y scripts; Las propiedades del usuario de la escena se editan en el Inspector.
- **Memoria en vídeo 4K.** Un vídeo 4K en tres pantallas utiliza entre 272 y 273 MB de memoria privada aquí, frente a los 1877 MB del canal libmpv de frame-rust; consulte [Puntos de referencia](#benchmarks).
- **Más controles.** Reglas de pausa automática, reglas de batería y sesión remota, horarios de día/noche, reproducción aleatoria y en bucle de listas de reproducción, exportación e importación de un archivo de configuración.

<a id="screenshots"></a>
## Capturas de pantalla

| Widgets | Pantallas |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets: widgets de escritorio activos y vistas previas en vivo" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Pantallas: monitorear mapas y tarjetas de fondo de pantalla por pantalla" width="100%"> |
| **31 widgets:** relojes, hora mundial, tarjetas de ecualizador, editor de diseño y vistas previas en vivo. | **Cada monitor por sí solo:** mapee el diseño, asigne un fondo de pantalla por pantalla y luego arrastre los fondos de pantalla al mapa. |
| **Preferencias** | **Rendimiento** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferencias: apariencia, reproducción y copias más claras" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Rendimiento: ajustes preestablecidos de reproducción y tendencia del motor en vivo" width="100%"> |
| Color de acento, fuente, tamaño de texto, animaciones, transiciones, reproducción y copias más ligeras. | Seguimiento de memoria y CPU en vivo, ajustes preestablecidos de calidad, velocidad de fotogramas, tamaño de renderizado y regulador de calidad. |

<a id="what-it-does"></a>
## Qué hace

- **Elija fondos de pantalla.** Vídeos, imágenes fijas, GIF, páginas web y escenas Wallpaper Engine `.pkg`. Agréguelos con **+ Agregar** o suelte archivos o carpetas en la ventana; se quedan en `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Aplicar y organizar.** Coloque el fondo de pantalla seleccionado en la pantalla con **Aplicar**. Cada pantalla puede tener su propio fondo de pantalla o lista de reproducción, con modos **Clonar** y **Span** también.
- **Ajustar la reproducción.** Ajustar, rellenar, estirar y centrar; velocidad de reproducción; transiciones de fundido o revelación circular; cinco ajustes visuales; audio; límite de velocidad de fotogramas; reglas de pausa; fondo de pantalla día/noche; color de acento.
- **Usa widgets.** 31 widgets de escritorio, incluidos relojes, hora mundial y un ecualizador. Elija el diseño compartido o el propio fondo de pantalla, luego edite la vista previa y la posición de un widget.
- **Control desde el teclado.** **Ctrl+K** abre la paleta de comandos: escribe el nombre de un fondo de pantalla y presiona Enter para aplicarlo; también agrega **Ir a Pantallas** y **Silenciar/activar sonidos**. **Ctrl+Shift+P** abre Preferencias; **Win+T** abre el selector de fondos de pantalla en cualquier lugar.
- **Rendimiento.** La página se abre con una tarjeta de coste en vivo: CPU del motor (% de un núcleo) durante el último minuto, velocidad actual, memoria, decodificadores y tiempo de actividad, con la calidad preestablecida que admite esta PC.
- **Copias más ligeras.** Haga una copia ffmpeg más ligera para videos de gran tamaño y reprodúzcala en su lugar.
- **Deshacer errores.** Eliminar o borrar una lista de reproducción, eliminar un elemento de la lista de reproducción y restablecer los valores predeterminados dejan un aviso con Deshacer durante seis segundos.
- **Mantenga una configuración portátil.** Asigne fondos de pantalla, guarde una lista de reproducción, exporte un archivo de configuración e impórtelo en otra PC. La comprobación de actualizaciones solo informa una versión más reciente; nada se descarga ni se instala solo.

### Novedades de 0.5.1

- La cápsula de la barra de título dice por qué está en pausa el fondo ("En pausa · pantalla completa en esta pantalla", "En pausa · pausado por regla de aplicación") y enumera cada pantalla al pasar el ratón.
- Las tarjetas de la biblioteca llevan una insignia de tipo (Vídeo, Escena, Web, GIF, Imagen) con el tamaño del archivo al pasar el ratón.
- Ctrl+K abre la paleta de comandos junto a Ctrl+Mayús+P; al escribir el nombre de un fondo aparece en la lista y Enter lo aplica. Añade Ir a Pantallas y Silenciar / activar el sonido.
- Borrar o vaciar una lista de reproducción, quitar uno de sus elementos y Restablecer los valores predeterminados dejan un aviso con Deshacer durante seis segundos.
- En la página Pantallas, la tarjeta de Fondos sobre el mapa se arrastra: suelta un fondo sobre un monitor y esa pantalla lo recibe.
- Rendimiento se abre con una tarjeta de coste en vivo: el propio consumo de CPU del motor (% de un núcleo, muestreado cada 2 s) como traza de barras del último minuto, y el ajuste de calidad que admite el nivel de este PC, con un clic.
- Una biblioteca vacía invita a soltar archivos en vez de quedarse en blanco.

<a id="benchmarks"></a>
## Pruebas de rendimiento

Medido el 2026-12-23 en esta máquina: i7-7700K, GTX 1080, 16 GB de RAM, tres pantallas que suman 5040x1920. Cada ejecución se dejó asentar antes de una muestra de 10 s. La CPU es la parte de un núcleo; la memoria, bytes privados.

| Carga de trabajo, tres resultados | CPU RustyWallpaper | MB privado RustyWallpaper | CPU frame-rust 2.3.3 | MB privado frame-rust |
|---|--:|--:|--:|--:|
| Vídeo 4K | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Escena animada `.pkg` de 2 capas. | 4.2 / 5.1% | 163 | 1.4 / 1.6% | 149 |
| Escena estática `.pkg` de 2 capas. | 1.2 / 1.2% | 156 | 0.0 / 0.3% | 145 |

- Dos ejecuciones de cada uno. La fila de vídeo de frame-rust usa su `libmpv-2.dll` incluida (libmpv 2.7), backend `gpu-next-zero-copy`, decodificación por hardware en las tres salidas: 16.9 % y 1877 MB privados, frente a 12.0-12.4 % y 272-273 MB aquí.
- Los dos aparcan una escena fija tras su primer fotograma: un pintado, GPU en reposo, conjunto de trabajo recortado y después nada hasta que algo cambie. frame-tools espera eventos; este motor se despierta dos veces por segundo para mirar.

<details>
<summary><b>Cada medida y cómo se tomó.</b></summary>

Mismas escenas, conjunto de trabajo frente a memoria privada (30 fps, 3 salidas):

| Programa | Conjunto de trabajo MB | Privada MB |
|---|---|---|
| Motor RustyWallpaper, `.pkg` animada | 112 | 163 |
| Motor RustyWallpaper, `.pkg` fija | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` animada | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` fija | 2 / 4 | 145 |

Escena real de Wallpaper Engine: "Stray Feline" (Workshop 3085606089: 13 capas, 2 efectos, 2 sistemas de partículas, 1 títere, 8 scripts), 30 fps, 70 s asentada y luego 5 muestras de 8 s, mediana (rango):

| Programa | Pantallas (resolución) | CPU (% de un núcleo) | Conjunto de trabajo MB | Privada MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| Motor RustyWallpaper | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| Motor RustyWallpaper | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- Los dos cubren todas las pantallas por defecto. Las filas de una pantalla usan el ajuste propio de cada motor: frame-rust `--monitor`, este motor `behavior.only_output` = `"primary"` (la opción de salida única del estudio, que también acepta la identidad estable de una pantalla). Un nombre que no coincide cae a todas las salidas. frame-tools iba con `--fps 30 --no-pause --mute`, este motor con sus 30 fps por defecto.
- La espera importa para el conjunto de trabajo: este motor lo recorta tras arrancar y luego cada 60 s, así que una muestra tomada 12 s tras el lanzamiento lee su valor previo al recorte (191-195 MB en tres pantallas) en vez de sus 37-40 MB estables.
- Los rangos de CPU son amplios y se solapan; las diferencias entre los dos motores caen dentro de la dispersión de esta escena de una ejecución a otra. La memoria privada está cerca: tras el primer fotograma de una escena nueva, este motor recoge su basura de scripts y recorta el conjunto de trabajo (como hace frame-tools al cargar). Eso bajó la cifra de tres pantallas de 299-301 MB a 290-294 MB frente a los 289-294 MB de frame-tools; la cifra de una pantalla no se movió (259 MB antes y después), así que la ganancia en tres pantallas es pequeña. Una pantalla: 260 MB frente a los 254 MB de frame-tools.
- Wallpaper Engine en sí (`wallpaper64.exe`) no está instalado aquí, así que su fila no se puede medir. El README de frame-rust pone la misma escena en un Ryzen 9 8945H / Radeon 780M a 1080p30 (otra máquina) en 44.9 MB de conjunto de trabajo / 226.0 MB privados para frame-rust y 202.3 / 308.6 MB para Wallpaper Engine.

</details>

## Uso

- **Añadir fondos** con **+ Añadir** o soltando archivos o carpetas en la ventana. Se quedan en `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Aplicar** pone en pantalla el fondo seleccionado. Cada pantalla puede tener su propio fondo o su lista de reproducción (también los modos Clonar y Abarcar).
- **Win+T** abre el selector de fondos a pantalla completa desde cualquier sitio. El icono de la bandeja devuelve el estudio.
- **Preferencias**: transición de fundido o revelado circular, velocidad, ajuste, cinco ajustes visuales, audio, límite de fps y reglas de pausa, fondo de día y de noche, color de acento, inicio, comprobación de actualizaciones.
- **Extras**: 31 widgets de escritorio, propiedades de usuario de la escena editadas en el Inspector, una copia "ligera" de ffmpeg para vídeos demasiado grandes, ajustes de calidad y contadores en vivo en la página Rendimiento.
- La comprobación de actualizaciones solo avisa de una versión más nueva; nada se descarga ni se instala solo.

## Límites

- Sin navegador de Workshop ni de la comunidad; compartir una configuración supone enviar los archivos multimedia con un archivo de configuración exportado.
- Los proyectos de Wallpaper Engine de tipo aplicación no se ejecutan; los de tipo web y escena sí.
- Construido y probado en Windows 11 x64. En Windows 10, el estudio vuelve al aspecto Solid y aún no se ha ejecutado en hardware Windows 10 real.

<a id="build"></a>
## Compilación

```
cargo build --release
```

Produce `rustywallpaper.exe` (el estudio, el paquete raíz) y `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.1` construye el exe de instalación con esos dos binarios (necesita Inno Setup 6); `python tools/package_addon.py` construye el zip. `--selector`, `--resident`, `--export-setup` e `--import-setup` son las opciones del estudio; `rustywallpaper-engine.exe --status` imprime la compilación y el estado y `--help` enumera los comandos del motor.

## Comunidad

¿Preguntas, ideas o un fondo que merezca enseñarse? [Entra al Discord](https://discord.gg/wj9ycNgHV6).

## Licencia

MIT; mira `LICENSE`. Los crates portados y sus licencias están en `THIRD_PARTY_NOTICES.md`.
