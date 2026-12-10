# Créditos y archivos del juego

Patrician III © Ascaron / FX Interactive.

**El repositorio no incluye archivos del juego.** La herramienta lee lo que necesita de la instalación de cada persona, en el momento de instalar:

| Archivo del juego | De dónde lo lee la herramienta |
|---|---|
| `Patrician3.exe` (1.13 FX, SHA-256 124ea87f…8b40) | carpeta del juego elegida |
| `scripts/accelMap.ini`, `screenGame.ini`, `textures.ini`, `scrollmaps.ini` | dentro de `p2arch0_spa.cpr` de esa carpeta (o sueltos si el juego los tiene así) |
| `images/HauptscreenA1280.bmp`, `HauptscreenE1280.bmp`, `Vollansichtskarte1280.bmp`, `Vollansichtskarte.bmp` | igual que los anteriores |

Copias locales que **no se suben** al repositorio (`.gitignore`), usadas solo en este ordenador:

| Carpeta | Contenido |
|---|---|
| `originales/` | Patrician3.exe y archivos del juego (del repositorio Patrician3FX-Resoluciones y de la instalación del juego), para la autoprueba de la herramienta |
| `mod/` | archivos del juego ya modificados, generados por versiones anteriores |
| `pruebas/` | capturas del juego ejecutando el mod |

Método de referencia: repositorio [Patrician3FX-Resoluciones](https://github.com/Rehzet/Patrician3FX-Resoluciones) (script `p3_hex_replace.py`) y la guía de Steam que cita.
