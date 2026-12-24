# Changelog

Todos los cambios importantes de este proyecto se anotan en este archivo.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.0.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [Unreleased]

## [2.9.1] - 2026-12-24

### Changed
- **Ventana más limpia**: las explicaciones de «Resoluciones del menú», «Ventana sin bordes» e «Instalar o deshacer» pasan a un icono ⓘ que se lee al pasar el ratón. Se quitan los textos de pantalla completa y de fotogramas por segundo.

### Fixed
- **Direcciones de la parte de datos que no está en el archivo**: la herramienta ya no traduce esas direcciones a un sitio equivocado del programa (dentro de los recursos del juego); ahora las rechaza. Ningún cambio del mod caía ahí, así que no cambia nada de lo que se instala.

## [2.9.0] - 2026-12-22

### Added
- **Fotogramas por segundo en las Opciones del juego**: el juego viene limitado a 50. En Opciones, la fila «Profundidad de color» pasa a ser «Fotogramas por segundo», con 30, 50, 60, 75, 90, 100, 120, 144, 165, 240 o sin límite (por defecto 50, como el juego), para que el movimiento del mapa vaya más suave. Se aplica al pulsar OK y se guarda como el resto de opciones. El juego usa siempre 32 bits de color.

## [2.8.0] - 2026-12-22

### Added
- **Ventana sin bordes**: nuevo apartado «Pantalla» para elegir entre pantalla completa (como hasta ahora) o ventana sin bordes. En la ventana sin bordes el juego no cambia el modo de la pantalla: va en una ventana sin título ni borde, centrada, y el menú, la pantalla de carga y la partida usan la resolución elegida, como en pantalla completa. Puede ser tan grande como la pantalla, pero no más: con una ventana mayor el juego se queda parado en la pantalla de carga, así que esas resoluciones salen apagadas y la ventana explica por qué. Desde la línea de órdenes: `--sin-bordes`.

## [2.7.1] - 2026-12-16

### Fixed
- **Wine con el controlador Wayland**: si el prefijo del juego usa `winewayland.drv`, las resoluciones admitidas son las que ofrece Wine en ese caso, no las de `xrandr`.
- **Reinstalar con menos resoluciones borra sus mapas**: los `images/Vollansichtskarte_ANCHOxALTO.bmp` de las resoluciones quitadas ya no se quedan en la carpeta del juego.
- **La línea de órdenes avisa de lo que no entiende**: una resolución mal escrita en `--resoluciones` (por ejemplo `1920*1080`), una opción desconocida o una opción sin valor ya no se ignoran en silencio.
- `--resoluciones` acepta también la X mayúscula (`1920X1080`).

## [2.7.0] - 2026-12-16

### Changed
- **Nuevo nombre, «Patrician III · Tweaks»**, en el título y el encabezado de la ventana.
- **«Buscar automáticamente»** también mira en el prefijo de Wine `~/Games/patricianiii/prefix`.
- Mensaje más claro cuando la carpeta elegida no tiene Patrician3.exe.

## [2.6.2] - 2026-12-15

### Fixed
- **La ventana ya no corta el final**: con su tamaño inicial se ven todos los pasos, y si la haces más pequeña se puede desplazar.
- **Elegir una carpeta sin el mod** después de otra que lo tenía vuelve a los atajos y vídeos de inicio de serie, salvo los que hayas cambiado.
- **`--atajos` con una tecla ocupada** intercambia las teclas de los dos atajos, como la ventana, en lugar de fallar.
- Los avisos del registro salen en naranja.

## [2.6.1] - 2026-12-15

### Fixed
- **Atajos con una tecla ya ocupada**: elegir la tecla de otro atajo ya no bloquea «Instalar»; los dos atajos se intercambian las teclas.
- **Elegir la carpeta del juego ya no deshace tus cambios**: si el juego ya tiene el mod, se cargan sus atajos y su opción de vídeos de inicio solo si no los habías cambiado.

## [2.6.0] - 2026-12-15

### Added
- **Atajos de teclado personalizables**: nuevo apartado «Atajos de teclado» para cambiar la tecla de Pausa, F5 (ciudad o barcos en la barra superior), F6 (información de la flota), F7 (correo), F12 (avance rápido) y M (abrir y cerrar el mapa). Se puede usar Pausa, F1–F7, F9, F11, F12 o una letra salvo la S, y la herramienta no deja instalar dos atajos con la misma tecla. Desde la línea de órdenes: `--atajos pausa=P,f12=N`.

### Changed
- **La tecla M ya no es opcional**: se instala siempre, y la casilla «Tecla M» de Funciones extra desaparece. Si no quieres usar la M, cámbiala por otra tecla en «Atajos de teclado».

### Removed
- La opción `--sin-tecla-m` de la línea de órdenes. Para mover la tecla M: `--atajos m=K`.

### Fixed
- **Escribir en un campo de texto ya no activa atajos**: los espacios, las letras y los números que escribes no cierran ventanas con la barra espaciadora, no abren la carta de navegación con la M, no cambian de grupo con los números ni activan los atajos que hayas puesto en una letra.

## [2.5.0] - 2026-12-15

### Changed
- La ventana usa la tipografía libre **Alegreya**, de aire clásico y más acorde con el juego.
- **La ventana sigue el aspecto del sistema**: modo claro u oscuro y color de acento de Windows, GNOME, KDE y otros escritorios. Las resoluciones que tu pantalla no admite salen apagadas en vez de en naranja.

## [2.4.0] - 2026-12-14

### Added
- **Saltar los vídeos de inicio** (nueva función extra, viene marcada): el juego arranca directamente en el menú, sin el tráiler ni los vídeos de introducción, igual que con `/nointro`, pero sin tener que cambiar cómo se abre el juego (lanzador, acceso directo, Steam o Lutris). Desde la línea de órdenes, `--con-videos` los deja como estaban.
- **La herramienta sabe qué resoluciones admite tu pantalla** (en Windows se lo pregunta al sistema; en Linux, a `xrandr`, que es de donde las saca Wine). Las que no admite salen en naranja en la lista, vienen sin marcar y, si las marcas igualmente, el registro lo avisa al instalar. Así es más difícil elegir una resolución que cierre el juego (issue #1).

### Changed
- Textos de la ventana más cortos: sin las aclaraciones entre paréntesis.

### Fixed
- **La pantalla de carga** que sale al cargar o empezar una partida **también usa la resolución elegida**: se amplía sin deformarse, centrada y con bandas negras, como el menú. Antes salía pequeña, a 800 x 600, en la esquina de arriba a la izquierda.

## [2.3.0] - 2026-12-14

### Added
- Recuadro de estado en «Carpeta del juego»: al elegir la carpeta, la herramienta comprueba el juego y lo dice en verde («Patrician III 1.13 (FX) listo», la ruta y si ya tiene el mod) o en rojo con el motivo (no está `Patrician3.exe`, no es la versión compatible…). Con una carpeta que no sirve, «Instalar» no se activa.

### Changed
- Ventana más compacta:
  - Los títulos ya no van numerados.
  - Ya no aparece la frase «El menú tendrá X resoluciones…» (sigue en el registro al instalar).
  - La lista de resoluciones usa botones del mismo ancho que se reparten en filas, sea cual sea el ancho de la ventana.
  - El registro está oculto por defecto, con un botón «Mostrar registro» / «Ocultar registro». Debajo de los botones de instalar sale una línea con el resultado (✔ en verde o ❌ en rojo), y si algo falla el registro se abre solo.
  - La ventana se abre más baja y crece al mostrar el registro.
- Para añadir una resolución propia hay dos campos de texto normales, **ancho × alto**, en lugar de los controles que se arrastraban.
  - Solo admiten cifras. Un número fuera de rango se pone en rojo, y «Añadir a la lista» solo se activa cuando las dos medidas valen.
  - Intro también añade la resolución, y los campos se vacían al añadirla.
- El aviso sobre las resoluciones no compatibles es más corto y claro.
- El botón «Usar la que he encontrado» pasa a ser **«Buscar automáticamente»**: siempre está visible, busca el juego en los sitios habituales al pulsarlo y, si no lo encuentra, lo dice.

## [2.2.0] - 2026-12-14

### Added
- Sección **Funciones extra** en la ventana, con una casilla para elegir si se añade la **tecla M** (abrir y cerrar la carta de navegación). Viene marcada, como hasta ahora.
  - Si el mod ya está instalado, la casilla muestra lo que tiene el juego. Para quitar o poner la tecla M, cambia la casilla y vuelve a instalar.
  - En la línea de órdenes, `--sin-tecla-m`.

## [2.1.0] - 2026-12-14

### Changed
- La ventana de la herramienta es más estrecha: los pasos ocupan todo el ancho.

### Removed
- La vista previa del menú de Opciones y de la partida que ocupaba la parte izquierda de la ventana.
- Los últimos restos de la versión de Godot: los archivos `.gdignore` y la caché `.godot/`.

### Fixed
- La compilación de Linux en GitHub instala `libgtk-3-dev`, que necesita el diálogo para elegir la carpeta del juego.

## [2.0.0] - 2026-12-11

### Changed
- **La herramienta ya no necesita Godot.** Ahora es un único programa nativo (escrito en Rust) para Windows y Linux: se descarga y se abre con doble clic, sin instalar nada.
  - Hace exactamente lo mismo que antes: la ventana, la carpeta del juego obligatoria, la lista de resoluciones, la copia de seguridad, la restauración, el aviso y la línea de órdenes.
  - Genera los mismos archivos del juego, byte a byte, que la versión de Godot.
- Las órdenes de la línea de órdenes se usan sobre el propio programa: `patrician3-resoluciones --instalar <carpeta>` y `--restaurar <carpeta>`.

### Added
- Compilación automática para Windows y Linux en GitHub; cada versión publicada lleva los dos programas.
- Apartado 28 de `DOCUMENTACION_TECNICA.md`.

### Removed
- El proyecto de Godot (`project.godot`, `main.tscn` y los scripts `.gd`).

## [1.0.0] - 2026-12-10

### Added
- **El menú principal y sus pantallas** (Un jugador, Cargar partida, Opciones, la configuración de la partida y las Opciones dentro de la partida) **usan la resolución elegida.** Antes se cambiaba siempre a 800 x 600.
  - El menú, que el juego dibuja a 800 x 600, se amplía sin deformarse, centrado y con bandas negras.
  - El ratón se traduce al menú ampliado.
  - Código nuevo en `asm/menu.S` (apartado 27 de `DOCUMENTACION_TECNICA.md`).
  - La sección `.rsrc` del programa crece 4 KB para alojarlo.
- **Aviso** en la herramienta y en el README: una resolución que el monitor o la tarjeta gráfica no admiten hace que el juego se cierre al empezar o cargar la partida.
- `CHANGELOG.md`.

## [0.6.0] - 2026-12-10

### Added
- La herramienta pide **elegir la carpeta del juego** (obligatorio) y lee los archivos originales de esa instalación, incluidos los que van dentro de `p2arch0_spa.cpr`.
- **Copia de seguridad obligatoria** en `respaldo_resoluciones/` con un `manifiesto.txt`. Si no se puede hacer la copia, no se instala nada.
- Botón **Restaurar originales**, y las órdenes `--instalar` y `--restaurar` para la línea de órdenes.
- Si el mod ya estaba copiado a mano, la herramienta **reconstruye el `Patrician3.exe` original** y comprueba su huella.
- README con instrucciones de uso para cualquier persona.

### Changed
- Los mapas a pantalla completa se hacen a partir de `Vollansichtskarte.bmp` (2400 x 1800) leído del juego.

### Removed
- Los archivos del juego ya no forman parte del repositorio (`originales/`, `mod/` y `pruebas/` son solo locales).

## [0.5.1] - 2026-12-09

### Fixed
- La tecla M abre la **carta de navegación interactiva**, la misma que al hacer clic en el minimapa en modo mar, en lugar de la imagen del mapa completo. Otra M vuelve a la ciudad.

## [0.5.0] - 2026-12-09

### Added
- Tecla **M** para abrir y cerrar el mapa, igual que F12.

## [0.4.0] - 2026-12-09

### Fixed
- **Ultrapanorámico:** el mapa a pantalla completa ya no se estira. Sale centrado, con el tamaño de la imagen original y un marco negro, y ciudades, barcos y marcas se colocan en consecuencia.
- La carta de navegación ya no repite el mapa en pantallas anchas: el resto se ve en negro y el desplazamiento se detiene en el borde del mapa.

## [0.3.0] - 2026-12-08

### Fixed
- **Mapa a pantalla completa** en cualquier resolución: cada resolución tiene su propia sección en `accelMap.ini` y su propia textura, así que el mapa ocupa toda la pantalla y las ciudades responden en toda ella.

## [0.2.0] - 2026-12-08

### Added
- **Menú de Opciones ampliado** de 3 a un máximo de **16 resoluciones**, con los botones − / + recorriendo la lista.
- La barra superior, la columna derecha y el panel tallado se ajustan solos a cualquier tamaño.
- Documentación técnica completa (`DOCUMENTACION_TECNICA.md`).
- Repositorio git.

## [0.1.0] - 2026-12-08

### Added
- Primera versión, a partir del método del repositorio Patrician3FX-Resoluciones: **dos resoluciones nuevas** (2560 x 1440 y 1920 x 1080) en lugar de 1024 x 768 y 1280 x 1024, con su texto en el propio menú de Opciones del juego.
- Herramienta en Godot para elegir las resoluciones y generar los archivos del juego.

[Unreleased]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.9.1...HEAD
[2.9.1]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.9.0...v2.9.1
[2.9.0]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.8.0...v2.9.0
[2.8.0]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.7.1...v2.8.0
[2.7.1]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.7.0...v2.7.1
[2.7.0]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.6.2...v2.7.0
[2.6.2]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.6.1...v2.6.2
[2.6.1]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.6.0...v2.6.1
[2.6.0]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.5.0...v2.6.0
[2.5.0]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.4.0...v2.5.0
[2.4.0]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.3.0...v2.4.0
[2.3.0]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.2.0...v2.3.0
[2.2.0]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.1.0...v2.2.0
[2.1.0]: https://github.com/Rehzet/Patrician-3-FX-Tweaks/compare/v2.0.0...v2.1.0
[2.0.0]: https://github.com/Rehzet/Patrician3FX-Resoluciones/compare/v1.0.0...v2.0.0
[1.0.0]: https://github.com/Rehzet/Patrician3FX-Resoluciones/compare/v0.6.0...v1.0.0
[0.6.0]: https://github.com/Rehzet/Patrician3FX-Resoluciones/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/Rehzet/Patrician3FX-Resoluciones/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/Rehzet/Patrician3FX-Resoluciones/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Rehzet/Patrician3FX-Resoluciones/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Rehzet/Patrician3FX-Resoluciones/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Rehzet/Patrician3FX-Resoluciones/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Rehzet/Patrician3FX-Resoluciones/releases/tag/v0.1.0
