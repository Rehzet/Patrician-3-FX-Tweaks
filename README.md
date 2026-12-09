This build contains the original game's own files, for the private use of the person who owns the game, on their own computer. It must not be shared or published.

# Patrician III · Menú de resoluciones ampliado (mod)

Mod para **Patrician III 1.13, versión de FX en español**. Amplía el **propio menú de Opciones del juego**: en vez de 3 resoluciones fijas, los botones − y + recorren una lista de hasta 16.

Lista por defecto: 800 x 600, 1024 x 768, 1280 x 720, 1366 x 768, 1600 x 900, 1920 x 1080, 1920 x 1200, 2560 x 1080, 2560 x 1440.

## Instalar (sin programas extra para jugar)

1. Haz una copia de seguridad de `Patrician3.exe` de tu juego.
2. Copia **el contenido** de `mod/Patrician3_menu_9_resoluciones/` dentro de la carpeta del juego (en tu caso `~/Games/patrician3/prefix/drive_c/Program Files (x86)/Patrician III - Imperio de los Mares`) y acepta sustituir. Se añaden las carpetas `scripts/` e `images/`: el juego las lee antes que su archivo empaquetado `p2arch0_spa.cpr`.
3. En el juego, abre **Opciones** y elige la resolución con − / +. Se aplica al empezar o cargar una partida, o al momento si la cambias dentro de una partida.

Si la tarjeta gráfica o la pantalla no admite la resolución, el propio juego vuelve a 800 x 600.

## Probado en tu juego

Probado el 8-12-2026 en una copia de tu instalación con Wine (misma versión 1.13), en una pantalla virtual:
- El menú de Opciones muestra las 9 resoluciones, y los botones − y + se apagan en los extremos.
- Partidas a 1600 x 900, 2560 x 1440 y 1280 x 720, también cambiando dentro de la partida: la barra superior, la columna derecha y el panel tallado se colocan solos en su sitio.
- El ejecutable que genera la herramienta es idéntico byte a byte al probado.

Las capturas están en `pruebas/`.

**Mapa a pantalla completa:** cada resolución tiene su propio mapa, sin deformar, centrado y con marco negro; las ciudades se desplazan con él. Probado a 2560 x 1080 (`pruebas/mapa_centrado_2560x1080.png`).

**Tecla M:** abre la carta de navegación interactiva (la misma que al hacer clic en el minimapa en modo mar); otra M vuelve a la ciudad. F12 sigue abriendo el mapa a pantalla completa, y M también lo cierra.

**Carta de navegación** (la vista con nombres de ciudades): en pantallas más anchas o altas que el mapa (2400 x 1800 de vista), lo que sobra sale negro en vez de repetir el mapa, y el desplazamiento se detiene en el borde del mapa (`pruebas/carta_navegacion_limite_2560x1080.png`). La carta queda a la izquierda, no centrada.

**Sin probar todavía:** las resoluciones de más de 2560 x 1440 (3440 x 1440, 3840 x 2160), porque la pantalla virtual de pruebas no puede con texturas tan grandes. Con listas muy largas el juego carga muchos mapas grandes a la vez; si notas problemas de memoria, usa una lista más corta.

Para regenerar una lista concreta desde la línea de órdenes: `godot --headless --path app --make-mod <carpeta> --resoluciones 1280x720,1920x1080,3440x1440`.

## Otra lista de resoluciones

La ventana de este proyecto (abrir con Godot) deja marcar otras resoluciones (o añadir las tuyas, hasta 3840 x 2160) y vuelve a escribir los archivos. También puede instalarlos directamente en la carpeta del juego, guardando los originales en `respaldo_resoluciones/`. La herramienta encuentra tu juego sola. Desde la línea de órdenes, `godot --headless --path app --make-mod <carpeta>` escribe la lista por defecto.

## Cómo funciona

Documentación técnica completa, paso a paso y byte a byte: **`DOCUMENTACION_TECNICA.md`**. Incluye cómo funciona el menú original, qué funciones se sustituyen, el código nuevo explicado, todos los bytes cambiados, cómo se probó, cómo reproducirlo a mano y cómo deshacerlo. Resumen de valores en `MECHANICS.md`. El código fuente nuevo está en `asm/`.
