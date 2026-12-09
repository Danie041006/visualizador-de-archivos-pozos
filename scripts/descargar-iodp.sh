#!/bin/sh
# Descarga el DLIS público de IODP que usan las pruebas espectrales.
#
# El archivo es CC0 y se verifica contra el SHA-256 documentado en
# archivos_dlis/_procedencia/FUENTES.md. No se versiona en el repositorio.
set -eu

LC_ALL=C
export LC_ALL

project_dir=$(CDPATH="" cd "$(dirname "$0")/.." && pwd)
url="https://mlp.ldeo.columbia.edu/data/iodp-usio/exp390/U1557D/dlis/original/390-U1557D_TripleCombo_011PUP.DLIS"
sha="32fee639a4ec0f7fb4edb0ab56f3aee023f71cf33791f1a2dc23e5aa7e8a3a3e"
dir="$project_dir/archivos_dlis/iodp-exp390-u1557d"
file="$dir/390-U1557D_TripleCombo_011PUP.DLIS"

command -v curl >/dev/null 2>&1 || {
    printf 'ERROR: falta curl para descargar el DLIS de IODP.\n' >&2
    exit 1
}
if command -v sha256sum >/dev/null 2>&1; then
    hash_archivo() { sha256sum "$1" | awk '{print $1}'; }
elif command -v shasum >/dev/null 2>&1; then
    hash_archivo() { shasum -a 256 "$1" | awk '{print $1}'; }
else
    printf 'ERROR: falta sha256sum o shasum para verificar el DLIS de IODP.\n' >&2
    exit 1
fi

mkdir -p "$dir"

if [ -f "$file" ] && [ "$(hash_archivo "$file")" = "$sha" ]; then
    printf 'IODP ya descargado y verificado: %s\n' "$file"
    exit 0
fi

temporal="$file.tmp.$$"
trap 'rm -f "$temporal"' EXIT HUP INT TERM

printf 'Descargando %s\n' "$url"
curl -L --fail --show-error --retry 3 --retry-delay 2 -o "$temporal" "$url"
[ "$(hash_archivo "$temporal")" = "$sha" ] || {
    rm -f "$temporal"
    printf 'ERROR: el SHA-256 del DLIS de IODP no coincide.\n' >&2
    exit 1
}
mv "$temporal" "$file"
trap - EXIT HUP INT TERM
printf 'IODP descargado y verificado: %s\n' "$file"
