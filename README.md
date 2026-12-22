> **Nota sobre el repositorio:** el repositorio público **no incluye ningún archivo del juego** (las carpetas locales `originales/`, `mod/` y `pruebas/` están excluidas). La herramienta lee los archivos que necesita de **tu propia instalación** del juego.

# Patrician III · Tweaks

Mod para **Patrician III: Imperio de los Mares, versión 1.13 de FX Interactive (español)**. Cambia el **propio menú de Opciones del juego**: en lugar de 3 resoluciones fijas (800 x 600, 1024 x 768, 1280 x 1024), los botones − y + recorren una lista de hasta **16 resoluciones** que tú eliges, incluidas panorámicas y ultrapanorámicas.

Qué incluye:
- **Menú de Opciones ampliado**, con hasta 16 resoluciones.
- **Interfaz ajustada a cualquier tamaño:** barra superior, columna derecha y panel tallado.
- **Mapa a pantalla completa** (F12) centrado y sin deformar, con marco negro en pantallas panorámicas.
- **Carta de navegación** sin el mapa repetido en pantallas anchas.
- **Tecla M** para abrir y cerrar la carta de navegación interactiva.
- **Atajos de teclado a tu gusto:** Pausa, F5, F6, F7, F12 y M pueden ir en otra tecla.
- **Sin vídeos de inicio:** el juego arranca directamente en el menú, sin el tráiler ni la introducción, se abra como se abra (opcional).
- **Ventana sin bordes:** el juego va en una ventana sin título ni borde, sin cambiar el modo de la pantalla, con el menú y la partida a la resolución elegida (opcional).
- **Más fotogramas por segundo:** el juego viene limitado a 50; se puede subir a 60, 100 o 144, poner otro número o quitar el límite (opcional).
- **Menú principal a la resolución elegida.** Incluye Opciones, Cargar partida, la configuración de la partida y la pantalla de carga: el menú, que es de 800 x 600, se amplía sin deformarse, centrado y con bandas negras, en lugar de cambiar la pantalla a 800 x 600. Si eliges 800 x 600, el menú queda como el original.

El historial de cambios está en [`CHANGELOG.md`](CHANGELOG.md).

---

## ⚠ Aviso importante: resoluciones no compatibles

**Si en el juego eliges una resolución que no es compatible con tu monitor, es probable que se cierre de golpe.** Si esto sucede, basta con abrir el juego de nuevo y elegir una resolución compatible antes de cargar una partida.

Para evitarlo, la herramienta mira qué resoluciones admite tu pantalla: las que no admite salen **apagadas** en la lista y vienen sin marcar. Si no consigue saberlo, lo dice encima de la lista.

---

## Requisitos

- **Patrician III 1.13 de FX en español** instalado, en Windows o en Linux con Wine. Otras versiones (por ejemplo la de GOG o versiones sin parchear) **no son compatibles**: la herramienta lo detecta y no toca nada.
- **Nada más.** La herramienta es un único programa: no hace falta instalar nada más.

## Cómo usarlo

1. **Descarga el programa** desde la página de versiones del repositorio (*Releases*):
   - Windows: `patrician3-resoluciones-windows.exe`.
   - Linux: `patrician3-resoluciones-linux`. Dale permiso de ejecución si hace falta: `chmod +x patrician3-resoluciones-linux`.
2. **Ábrelo** con doble clic.
   - Windows puede avisar de que el programa es de un editor desconocido: pulsa *Más información → Ejecutar de todas formas*.
3. En la ventana de la herramienta:
   1. **Elige la carpeta del juego**, la que contiene `Patrician3.exe`. Es obligatorio. Con **Buscar automáticamente**, la herramienta lo busca en los sitios habituales.
      - En Windows suele ser `C:\Program Files (x86)\Patrician III - Imperio de los Mares`.
      - Con Wine, algo como `~/.wine/drive_c/Program Files (x86)/Patrician III - Imperio de los Mares`.
   2. **Marca las resoluciones** que quieres en el menú del juego. También puedes añadir una a mano (ancho y alto). 800 x 600 siempre se queda la primera.
   3. En **Funciones extra**, deja marcada o desmarca **Saltar los vídeos de inicio** (viene marcada).
   4. En **Pantalla**, elige **Pantalla completa** o **Ventana sin bordes**. Sin bordes, la resolución puede ser tan grande como tu pantalla, pero no más. Ahí mismo puedes cambiar el límite de **fotogramas por segundo**.
   5. En **Atajos de teclado**, cambia si quieres la tecla de cada atajo.
   6. Pulsa **Instalar en el juego**.
4. **Abre el juego**, ve a **Opciones → Resolución de pantalla** y elige con − / +. La resolución se aplica al empezar o cargar una partida, o al momento si la cambias dentro de una partida.

### Copia de seguridad (obligatoria)

Antes de cambiar nada, la herramienta guarda una copia de los archivos originales en la carpeta **`respaldo_resoluciones`**, dentro de la carpeta del juego. Si no puede hacer la copia (por ejemplo, por falta de permisos), **no instala nada**.

- En esa carpeta, `manifiesto.txt` lista cada archivo que cambió el mod:
  - `copiado`: el original está guardado en la copia.
  - `nuevo`: el archivo no existía antes y se borra al restaurar.
- Si vuelves a instalar con otra lista, la copia conserva siempre los originales de la primera vez.

### Deshacer

Elige la carpeta del juego en la herramienta y pulsa **Restaurar originales**. Se devuelven los archivos guardados, se borran los añadidos y el juego queda como antes del mod.

### Si ya habías copiado una versión anterior del mod a mano

La herramienta lo detecta y reconstruye el `Patrician3.exe` original, comprobando su huella. Guarda ese original en la copia de seguridad, de modo que **Restaurar originales** también deja el juego limpio.

### Windows: permisos

Si el juego está en `C:\Program Files (x86)`, puede que tengas que abrir la herramienta como administrador (clic derecho → *Ejecutar como administrador*) para que pueda escribir en esa carpeta.

### Línea de órdenes (opcional)

```
patrician3-resoluciones --instalar "<carpeta del juego>" --resoluciones 1280x720,1920x1080,2560x1440
patrician3-resoluciones --instalar "<carpeta del juego>" --atajos m=K
patrician3-resoluciones --restaurar "<carpeta del juego>"
```

`--con-videos` deja los vídeos de inicio como en el original. `--sin-bordes` instala la ventana sin bordes. `--fps 60`, `--fps 144`, cualquier número de 10 a 1000 o `--fps sin-limite` cambian el límite de fotogramas por segundo. `--atajos pausa=P,f12=N` cambia atajos: el atajo (Pausa, F5, F6, F7, F12 o M) y su nueva tecla (Pausa, F1–F7, F9, F11, F12 o una letra salvo la S).

### Compilarlo tú (opcional)

Solo si quieres compilar el programa a partir del código. Necesitas [Rust](https://rustup.rs) y, en esta carpeta, ejecuta:

```
cargo build --release
```

El programa queda en `target/release/`. Cada versión etiquetada (`v*`) se compila sola en GitHub para Windows y Linux (`.github/workflows/compilar.yml`).

## Qué cambia en el juego

- **`Patrician3.exe`**: código nuevo para el menú ampliado, el ajuste de la interfaz, el mapa, la tecla M, los atajos y el salto de los vídeos de inicio (si lo eliges), guardado en un hueco vacío del propio programa.
- **Archivos sueltos `scripts/` e `images/`** junto al programa: el juego los lee antes que los de su archivo empaquetado `p2arch0_spa.cpr`. La herramienta los genera a partir de los originales de ese archivo.
- **`activar_resoluciones.reg`**: por si alguna profundidad de color aparece desactivada en el menú. Doble clic en Windows; con Wine, `wine regedit activar_resoluciones.reg`.

Todos los detalles técnicos (funciones del juego, direcciones, bytes cambiados y cómo se probó) están en **[`DOCUMENTACION_TECNICA.md`](DOCUMENTACION_TECNICA.md)**. El resumen de valores está en `MECHANICS.md` y el código ensamblador en `asm/`.

## Límites conocidos

- Los vídeos (introducción y similares) se reproducen como en el juego original; no se han revisado a otras resoluciones.
- El menú ampliado necesita el modo DirectDraw normal del juego. En otros modos (por ejemplo ventana sin búfer trasero), el menú se ve como antes: pequeño, arriba a la izquierda.

- La carta de navegación se queda a la izquierda en pantallas más anchas que el mapa (el resto sale en negro).
- El mapa original es 4:3: en pantallas panorámicas sale centrado con marco negro.
- Las resoluciones por encima de 2560 x 1440 se han probado menos.
- Con listas muy largas y resoluciones muy grandes, el juego carga muchos mapas grandes al empezar.

## Créditos

- Juego: Patrician III © Ascaron / FX Interactive. Este proyecto no incluye ni distribuye archivos del juego.
- Punto de partida: [Patrician3FX-Resoluciones](https://github.com/Rehzet/Patrician3FX-Resoluciones).
- Más información sobre el juego (versión de GOG): [p3modding.github.io](https://p3modding.github.io).
- Tipografía: [Alegreya](https://github.com/huertatipografica/Alegreya), de Juan Pablo del Peral (Huerta Tipográfica), con licencia SIL Open Font License 1.1 ([`assets/fuentes/OFL.txt`](assets/fuentes/OFL.txt)).
