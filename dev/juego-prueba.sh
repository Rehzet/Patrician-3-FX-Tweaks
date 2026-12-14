#!/usr/bin/env bash
# Copia de usar y tirar del juego en RAM (/dev/shm) para probar el mod sin tocar la
# instalación real. La copia desaparece al reiniciar o con «borrar».
#
#   dev/juego-prueba.sh crear [--rehacer]   copia el juego en RAM
#   dev/juego-prueba.sh mod [opciones]      compila la herramienta si hay cambios e instala el mod
#                                           en la copia (p. ej. --resoluciones 1920x1080 --sin-tecla-m --con-videos)
#   dev/juego-prueba.sh restaurar           deja la copia sin el mod
#   dev/juego-prueba.sh jugar               arranca la copia con Wine
#   dev/juego-prueba.sh estado              dónde está, cuánto ocupa y si tiene el mod
#   dev/juego-prueba.sh borrar              borra la copia
#
# Uso típico, de un juego limpio a jugar:
#   1. dev/juego-prueba.sh crear --rehacer   copia nueva (borra la anterior si la hay)
#   2. dev/juego-prueba.sh restaurar         la instalación original ya tiene el mod: así
#                                            la copia queda como el juego sin tocar
#   3. dev/juego-prueba.sh mod --resoluciones 1920x1080,2560x1440   (y --sin-tecla-m si quieres)
#   4. dev/juego-prueba.sh jugar
#   Al terminar: dev/juego-prueba.sh borrar (o reiniciar).
#
# Variables (opcionales):
#   P3_JUEGO       instalación original (por defecto, la del prefijo de Wine de abajo)
#   P3_PRUEBA      dónde va la copia (por defecto /dev/shm/p3-prueba)
#   WINEPREFIX     prefijo de Wine (por defecto ~/Games/patrician3/prefix)
#   P3_ESCRITORIO  si se da (p. ej. 2560x1440), juega en un escritorio virtual de Wine de ese tamaño
set -euo pipefail

WINEPREFIX="${WINEPREFIX:-$HOME/Games/patrician3/prefix}"
P3_JUEGO="${P3_JUEGO:-$WINEPREFIX/drive_c/Program Files (x86)/Patrician III - Imperio de los Mares}"
P3_PRUEBA="${P3_PRUEBA:-/dev/shm/p3-prueba}"
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROGRAMA="$REPO/target/release/patrician3-resoluciones"

error() { echo "✗ $*" >&2; exit 1; }

hay_copia() { [[ -f "$P3_PRUEBA/Patrician3.exe" ]]; }

necesita_copia() {
    hay_copia || error "No hay copia en $P3_PRUEBA. Créala con: $0 crear"
}

# always build: with no changes cargo finishes in under a second, and a stale program
# would test old code without saying so
necesita_programa() {
    (cd "$REPO" && cargo build --release --locked --quiet) || error "No se pudo compilar la herramienta."
}

crear() {
    [[ -f "$P3_JUEGO/Patrician3.exe" ]] || error "No encuentro Patrician3.exe en «$P3_JUEGO». Indica la instalación con P3_JUEGO=…"
    if hay_copia; then
        [[ "${1:-}" == "--rehacer" ]] || error "Ya hay una copia en $P3_PRUEBA. Usa «$0 crear --rehacer» para empezar de cero."
        borrar
    fi
    local necesita libre
    necesita=$(du -sk "$P3_JUEGO" | cut -f1)
    libre=$(df -k --output=avail "$(dirname "$P3_PRUEBA")" | tail -1)
    (( libre > necesita + 262144 )) || error "No cabe: la copia necesita $((necesita / 1024)) MB y quedan $((libre / 1024)) MB en $(dirname "$P3_PRUEBA")."
    echo "Copiando el juego ($((necesita / 1024)) MB) a $P3_PRUEBA…"
    mkdir -p "$P3_PRUEBA"
    cp -a "$P3_JUEGO/." "$P3_PRUEBA/"
    echo "✓ Copia lista en $P3_PRUEBA"
    if [[ -d "$P3_PRUEBA/respaldo_resoluciones" ]]; then
        echo "  Ojo: la instalación original ya tiene el mod, así que la copia también. «$0 restaurar» la deja limpia."
    fi
}

mod() {
    necesita_copia
    necesita_programa
    "$PROGRAMA" --instalar "$P3_PRUEBA" "$@"
}

restaurar() {
    necesita_copia
    necesita_programa
    "$PROGRAMA" --restaurar "$P3_PRUEBA"
}

jugar() {
    necesita_copia
    cd "$P3_PRUEBA"
    if [[ -n "${P3_ESCRITORIO:-}" ]]; then
        WINEPREFIX="$WINEPREFIX" wine explorer "/desktop=p3prueba,$P3_ESCRITORIO" Patrician3.exe
    else
        WINEPREFIX="$WINEPREFIX" wine Patrician3.exe
    fi
}

estado() {
    if ! hay_copia; then
        echo "No hay copia (se crearía en $P3_PRUEBA)."
        return
    fi
    echo "Copia: $P3_PRUEBA ($(du -sh "$P3_PRUEBA" | cut -f1) en RAM)"
    if [[ -d "$P3_PRUEBA/respaldo_resoluciones" ]]; then
        echo "Mod: instalado"
    else
        echo "Mod: no instalado"
    fi
}

borrar() {
    # only ever remove a folder that is really a copy of the game, never the original
    [[ -n "$P3_PRUEBA" && "$P3_PRUEBA" != "/" ]] || error "P3_PRUEBA no es válido."
    [[ "$(realpath -m "$P3_PRUEBA")" != "$(realpath -m "$P3_JUEGO")" ]] || error "P3_PRUEBA apunta a la instalación original; no la borro."
    if [[ ! -e "$P3_PRUEBA" ]]; then
        echo "No hay copia que borrar."
        return
    fi
    hay_copia || error "$P3_PRUEBA no parece una copia del juego (no tiene Patrician3.exe); no la borro."
    rm -rf -- "$P3_PRUEBA"
    echo "✓ Copia borrada"
}

orden="${1:-}"
shift || true
case "$orden" in
    crear) crear "$@" ;;
    mod) mod "$@" ;;
    restaurar) restaurar ;;
    jugar) jugar ;;
    estado) estado ;;
    borrar) borrar ;;
    *) awk 'NR > 1 && !/^#/ { exit } NR > 1' "$0" | sed 's/^# \{0,1\}//'; exit 1 ;;
esac
