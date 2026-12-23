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

# RustyWallpaper

Fondos de escritorio animados detrás de los iconos del escritorio en Windows 11 x64: vídeo, imágenes fijas, GIF, páginas web y escenas de Wallpaper Engine, con un estudio para elegirlos y ajustarlos. Funciona bajo Explorer y en el modo shell de rustyfiles.

![El estudio: la biblioteca, el fondo que se está reproduciendo en la barra de estado, los controles de la selección](docs/screenshots/studio-installed.png) <!-- copy:ok -->

## Instalación

De la [versión v0.5.1](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1) elige una de las dos:

- **Instalador**: ejecuta `rustywallpaper-0.5.1-setup-x64.exe`. No pide permisos de administrador, instala en `%LOCALAPPDATA%\Programs\RustyWallpaper`, añade un acceso directo en el menú Inicio (icono de escritorio opcional) y una entrada para desinstalar, y ofrece abrir el estudio. La biblioteca y los ajustes en `%LOCALAPPDATA%\RustyWallpaper` se conservan al desinstalar.
- **Zip**: descomprime `rustywallpaper-0.5.1-x64.zip` en cualquier carpeta y ejecuta `rustywallpaper.exe`. Mantén `rustywallpaper.exe` y `rustywallpaper-engine.exe` juntos: el estudio arranca el motor por su cuenta.

Necesita Windows 11 x64 y una GPU con Direct3D 11; los fondos web usan WebView2, que Windows 11 ya trae. Los binarios no están firmados, así que SmartScreen puede preguntar una vez.

## Novedades de 0.5.1

- La cápsula de la barra de título dice por qué está en pausa el fondo ("En pausa · pantalla completa en esta pantalla", "En pausa · pausado por regla de aplicación") y enumera cada pantalla al pasar el ratón.
- Las tarjetas de la biblioteca llevan una insignia de tipo (Vídeo, Escena, Web, GIF, Imagen) con el tamaño del archivo al pasar el ratón.
- Ctrl+K abre la paleta de comandos junto a Ctrl+Mayús+P; al escribir el nombre de un fondo aparece en la lista y Enter lo aplica. Añade Ir a Pantallas y Silenciar / activar el sonido.
- Borrar o vaciar una lista de reproducción, quitar uno de sus elementos y Restablecer los valores predeterminados dejan un aviso con Deshacer durante seis segundos.
- En la página Pantallas, la tarjeta de Fondos sobre el mapa se arrastra: suelta un fondo sobre un monitor y esa pantalla lo recibe.
- Rendimiento se abre con una tarjeta de coste en vivo: el propio consumo de CPU del motor (% de un núcleo, muestreado cada 2 s) como traza de barras del último minuto, y el ajuste de calidad que admite el nivel de este PC, con un clic.
- Una biblioteca vacía invita a soltar archivos en vez de quedarse en blanco.

## Uso

- **Añadir fondos** con **+ Añadir** o soltando archivos o carpetas en la ventana. Se quedan en `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Aplicar** pone en pantalla el fondo seleccionado. Cada pantalla puede tener su propio fondo o su lista de reproducción (también los modos Clonar y Abarcar).
- **Win+T** abre el selector de fondos a pantalla completa desde cualquier sitio. El icono de la bandeja devuelve el estudio.
- **Preferencias**: transición de fundido o revelado circular, velocidad, ajuste, cinco ajustes visuales, audio, límite de fps y reglas de pausa, fondo de día y de noche, color de acento, inicio, comprobación de actualizaciones.
- **Extras**: 31 widgets de escritorio, propiedades de usuario de la escena editadas en el Inspector, una copia "ligera" de ffmpeg para vídeos demasiado grandes, ajustes de calidad y contadores en vivo en la página Rendimiento.
- La comprobación de actualizaciones solo avisa de una versión más nueva; nada se descarga ni se instala solo.

## Pruebas de rendimiento

Medido el 2026-12-23 en esta máquina: i7-7700K, GTX 1080, 16 GB de RAM, tres pantallas que suman 5040x1920. Cada ejecución se dejó asentar antes de una muestra de 10 s. La CPU es la parte de un núcleo; la memoria, bytes privados.

| Fondo | CPU (% de un núcleo) | Privada MB |
|---|---|---|
| RustyWallpaper, vídeo 4K, 3 salidas | 12.0 / 12.4 | 272 / 273 |
| RustyWallpaper, escena `.pkg` animada de 2 capas, 3 salidas | 4.2 / 5.1 | 163 |
| RustyWallpaper, escena `.pkg` fija de 2 capas, 3 salidas | 1.2 / 1.2 | 156 |
| frame-rust 2.3.3 `frame-tools run-video`, mismo vídeo 4K, 3 salidas | 16.9 | 1877 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` animada, 3 salidas | 1.4 / 1.6 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` fija, 3 salidas | 0.0 / 0.3 | 145 |

- Dos ejecuciones de cada uno. La fila de vídeo de frame-rust usa su `libmpv-2.dll` incluida (libmpv 2.7), backend `gpu-next-zero-copy`, decodificación por hardware en las tres salidas: 16.9 % y 1877 MB privados, frente a 12.0-12.4 % y 272-273 MB aquí.
- Los dos aparcan una escena fija tras su primer fotograma: un pintado, GPU en reposo, conjunto de trabajo recortado y después nada hasta que algo cambie. frame-tools espera eventos; este motor se despierta dos veces por segundo para mirar.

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

## Límites

- Sin navegador de Workshop ni de la comunidad; compartir una configuración supone enviar los archivos multimedia con un archivo de configuración exportado.
- Los proyectos de Wallpaper Engine de tipo aplicación no se ejecutan; los de tipo web y escena sí.
- Compilado y probado solo en Windows 11 x64.

## Compilación

```
cargo build --release
```

Produce `rustywallpaper.exe` (el estudio, el paquete raíz) y `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.1` construye el exe de instalación con esos dos binarios (necesita Inno Setup 6); `python tools/package_addon.py` construye el zip. `--selector`, `--resident`, `--export-setup` e `--import-setup` son las opciones del estudio; `rustywallpaper-engine.exe --status` imprime la compilación y el estado y `--help` enumera los comandos del motor.

## Comunidad

¿Preguntas, ideas o un fondo que merezca enseñarse? [Entra al Discord](https://discord.gg/wj9ycNgHV6).

## Licencia

MIT; mira `LICENSE`. Los crates portados y sus licencias están en `THIRD_PARTY_NOTICES.md`.
