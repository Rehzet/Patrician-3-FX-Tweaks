# Patrician III 1.13 (FX) · menú de resoluciones ampliado

Herramienta nativa en Rust (`eframe/egui`) que parchea `Patrician3.exe` 1.13 FX español
(SHA-256 `124ea87f…8b40`, `SHA_113_FX` en `src/patcher.rs`) para que el menú de Opciones
ofrezca hasta 16 resoluciones, y genera los `.ini`/`.bmp` sueltos que lo acompañan.
Hace copia de seguridad obligatoria y sabe restaurar. Antes era un proyecto de Godot; ya no
queda nada de él.

## Dónde está cada cosa

- `src/main.rs`: argumentos (`--instalar`, `--restaurar`, `--resoluciones`, `--self-test`, `--screenshot`) y arranque de la ventana.
- `src/ui.rs`: la ventana, la autoprueba y la captura.
- `src/patcher.rs`: todo el parcheo. Exe (`HOOKS`, `SITES`, `SMALL_PATCHES`, `MENU_HOOKS`, y `M_KEY_PATCHES`, opcional según `Extras`), `.ini`/`.bmp`, lectura de `p2arch0_spa.cpr`, copia de seguridad (`respaldo_resoluciones/` + `manifiesto.txt`), instalación y restauración.
- `asm/cave.S`, `asm/menu.S`: código x86 nuevo. `asm/*.hex` son sus bytes ya ensamblados; se incluyen con `include_str!`. Los `.py` son prototipos antiguos y no se usan.
- `DOCUMENTACION_TECNICA.md`: cómo funciona el juego y qué bytes cambian (direcciones, funciones de Ghidra). Leer solo el apartado que haga falta: es largo.
- `MECHANICS.md`: resumen de reglas y valores. `CHANGELOG.md`: historial.

## Compilar y probar

```
cargo build --release --locked
./target/release/patrician3-resoluciones --self-test <ruta>.json
```

La autoprueba instala y restaura sobre una copia de prueba en `salida/autoprueba_juego`,
hecha a partir de `originales/`. Los tres pasos del JSON deben salir `"passed": true`.
Para comprobar algo, preferir la autoprueba y los registros de texto antes que capturas
de pantalla; si hace falta una imagen, que sea pequeña o recortada.

Si cambias `asm/*.S`: ensambla con `as --32` + `ld -m elf_i386 -Ttext=<VA> --oformat binary`
(VA `0x71c880` para `cave.S`, `0x71d000` para `menu.S`), actualiza el `.hex` y, si se mueven
las etiquetas, los desplazamientos `to` de `HOOKS`. Ver DOCUMENTACION_TECNICA.md §19 y §27.

## Reglas

- **Nunca publicar archivos del juego.** `originales/`, `mod/`, `pruebas/` y `salida/` son
  solo locales y están en `.gitignore`. No añadir al repositorio ningún `.exe`, `.bmp`, `.ini`
  ni `.cpr` del juego.
- La instalación real del juego (Wine, `~/Games/patrician3/prefix`) es de la persona: no se
  toca salvo que lo pida. Para pruebas, una copia.
- Textos para la persona (ventana, registro, README, CHANGELOG, docs) en español.
  Comentarios del código en inglés, como el resto del código.
- Anotar en `CHANGELOG.md` (`[Unreleased]`) los cambios que note la persona usuaria.
- **Las funcionalidades nuevas se hacen en una rama propia** (por ejemplo `funcion/<nombre>`)
  creada desde `main`, nunca con commits directos en `main`. Se integran con un pull request.

## Versiones

`.github/workflows/compilar.yml` compila Windows y Linux en cada push a `main`. Una etiqueta
`v*` crea la *Release* con los dos programas. Las versiones se sacan siempre desde `main`, después
de integrar las ramas: subir `version` en `Cargo.toml`, pasar
`[Unreleased]` a la versión en el CHANGELOG, commit, `git tag vX.Y.Z` y push con `--tags`.
