# Patrician III 1.13 (FX) · menú de resoluciones ampliado

Herramienta nativa en Rust (`eframe/egui`) que parchea `Patrician3.exe` 1.13 FX español
(SHA-256 `124ea87f…8b40`, `SHA_113_FX` en `src/patcher.rs`) para que el menú de Opciones
ofrezca hasta 16 resoluciones, y genera los `.ini`/`.bmp` sueltos que lo acompañan.
Hace copia de seguridad obligatoria y sabe restaurar. Antes era un proyecto de Godot; ya no
queda nada de él.

## Dónde está cada cosa

- `src/main.rs`: argumentos (`--instalar`, `--restaurar`, `--resoluciones`, `--self-test`, `--screenshot`) y arranque de la ventana.
- `src/ui.rs`: la ventana, la autoprueba y la captura.
- `src/display.rs`: qué resoluciones admite la pantalla (Windows: `EnumDisplaySettingsW`; Linux: `xrandr` o `/sys/class/drm`, o la lista virtual de Wine si el prefijo usa su controlador Wayland).
- `src/patcher.rs`: todo el parcheo. Exe (`HOOKS`, `SITES`, `SMALL_PATCHES`, `MENU_HOOKS`, `M_KEY_PATCHES`, `SKIP_INTRO_PATCHES` y `WINDOWED_PATCHES`, opcionales según `Extras`; los FPS en Opciones con `DEPTH_PATCHES` y `FPS_CHOICES`, y los atajos en `KEY_SITES`), `.ini`/`.bmp`, lectura de `p2arch0_spa.cpr`, copia de seguridad (`respaldo_resoluciones/` + `manifiesto.txt`), instalación y restauración.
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

Para probar en el juego, `dev/juego-prueba.sh` hace una copia desechable de la instalación en
RAM (`/dev/shm/p3-prueba`): `crear`, `mod [opciones]`, `restaurar`, `jugar`, `estado`, `borrar`.
Nunca toca la instalación original. Orden para probar desde un juego limpio:
`crear --rehacer` → `restaurar` (la instalación original ya tiene el mod) → `mod [opciones]` →
`jugar`. Si hay una copia que no has creado tú en esta sesión, es de la persona: no la borres ni
la reutilices sin preguntar.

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
- **Todo cambio va en su propia rama** creada desde `main` y se integra con un pull request.
  `main` está protegida (ruleset «Proteger main»): sin push directo ni `--force`, y para
  integrar tienen que pasar «Compilar (Windows)» y «Compilar (Linux)». Las ramas se borran
  solas al integrarse.

## Nombres de ramas

`<tipo>/<descripcion>`: tipo en inglés; descripción en español, en minúsculas, con guiones
y sin tildes ni ñ.

| Tipo | Para qué | Ejemplo |
|---|---|---|
| `feat/` | funcionalidad nueva | `feat/tecla-m-opcional` |
| `fix/` | corrección de un error | `fix/mapa-ultrapanoramico` |
| `docs/` | solo documentación | `docs/readme-wine` |
| `ci/` | workflows de GitHub Actions | `ci/nombres-comprobaciones` |
| `refactor/` | reorganizar código sin cambiar lo que hace | `refactor/patcher-extras` |
| `chore/` | mantenimiento (dependencias, limpieza) | `chore/actualizar-eframe` |
| `release/` | preparar una versión | `release/v2.3.0` |

## Versiones

`.github/workflows/compilar.yml` compila Windows y Linux en cada push a `main` y en cada pull
request. Una etiqueta `v*` crea la *Release* con los dos programas. Para sacar una versión:

1. Rama `release/vX.Y.Z` desde `main`: subir `version` en `Cargo.toml` (y `Cargo.lock`) y pasar
   `[Unreleased]` a `[X.Y.Z] - <fecha>` en el CHANGELOG, con su enlace de comparación. PR.
2. Integrado el PR, `git tag -a vX.Y.Z` sobre `main` y `git push origin vX.Y.Z` (las etiquetas
   no las bloquea el ruleset).
3. Al terminar la compilación, poner como notas de la *Release* la entrada del CHANGELOG
   (`gh release edit vX.Y.Z --notes-file …`).
