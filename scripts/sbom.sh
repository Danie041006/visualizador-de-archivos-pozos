#!/bin/sh
# Genera un SBOM textual desde el árbol fuente, Cargo.toml y Cargo.lock.
#
# Es un inventario de dependencias resueltas, no una prueba de que el ELF
# contenga esas dependencias. El binario no incluye .dep-v0, el SBOM no se
# embebe en él y este script no afirma que la compilación sea reproducible.
#
# Uso:
#   scripts/sbom.sh [directorio-de-salida]
#
# Variables:
#   CARGO  comando de Cargo (por defecto: cargo)
#   RUSTC  comando de rustc (por defecto: rustc)
set -eu

LC_ALL=C
export LC_ALL

proyecto=$(CDPATH="" cd -- "$(dirname -- "$0")/.." && pwd)
salida=${1:-"$proyecto/target/sbom"}
cargo_bin=${CARGO:-cargo}
rustc_bin=${RUSTC:-rustc}

fallar() {
    printf 'ERROR: %s\n' "$*" >&2
    exit 1
}

for comando in "$cargo_bin" "$rustc_bin" sha256sum sed awk head uname date grep mktemp \
    cut wc tr file basename; do
    command -v "$comando" >/dev/null 2>&1 || fallar "falta el comando requerido: $comando"
done

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$proyecto/Cargo.toml" | head -n 1)
[ -n "$version" ] || fallar "no se pudo leer la versión en Cargo.toml"

mkdir -p "$salida"
salida=$(CDPATH="" cd -- "$salida" && pwd)
informe="$salida/visor-dlis-sbom.txt"
hash_informe="$informe.sha256"

temporal=$(mktemp -d "${TMPDIR:-/tmp}/visor-dlis-sbom.XXXXXX")
limpiar() {
    rm -rf "$temporal"
}
trap limpiar EXIT HUP INT TERM

lock="$proyecto/Cargo.lock"
toml="$proyecto/Cargo.toml"
[ -f "$lock" ] || fallar "no existe Cargo.lock"
lock_sha=$(sha256sum "$lock" | cut -d' ' -f1)
toml_sha=$(sha256sum "$toml" | cut -d' ' -f1)
paquetes=$(awk '/^\[\[package\]\]/{n++} END{print n+0}' "$lock")

licencia="no declarada (sin LICENSE)"
for candidato in LICENSE LICENSE.md LICENSE.txt COPYING COPYING.md; do
    if [ -f "$proyecto/$candidato" ]; then
        licencia="archivo $candidato"
        break
    fi
done

rustc_version=$("$rustc_bin" --version)
cargo_version=$("$cargo_bin" --version)
rustc_vv=$("$rustc_bin" -vV | tr '\n' '|')
host=$(uname -srm)
fecha=$(date -u +%Y-%m-%dT%H:%M:%SZ)

printf 'Resolviendo dependencias con %s tree --locked...\n' "$cargo_bin"
arbol="$temporal/arbol.txt"
(
    cd "$proyecto"
    "$cargo_bin" tree --locked
) > "$arbol" || fallar "cargo tree --locked falló"
arbol_sha=$(sha256sum "$arbol" | cut -d' ' -f1)

binario=${BINARIO:-"$proyecto/target/release/visor-dlis"}
binario_sha="ausente"
binario_bytes="ausente"
binario_elf="ausente"
elf_maquina="no verificada"
dep_v0="no verificada"
if [ -f "$binario" ]; then
    binario_sha=$(sha256sum "$binario" | cut -d' ' -f1)
    binario_bytes=$(wc -c < "$binario" | tr -d ' ')
    binario_elf=$(file -b "$binario" 2>/dev/null || printf 'file no disponible')
    if command -v readelf >/dev/null 2>&1; then
        elf_maquina=$(readelf -h "$binario" 2>/dev/null | sed -n 's/^ *Machine: *//p')
        [ -n "$elf_maquina" ] || elf_maquina="no legible"
        if readelf -S --wide "$binario" 2>/dev/null | grep -q '\.dep-v0'; then
            dep_v0=presente
        else
            dep_v0=ausente
        fi
    else
        elf_maquina="no verificada (falta readelf)"
        dep_v0="no verificada (falta readelf)"
    fi
fi

{
    printf '# SBOM de visor-dlis\n'
    printf '# Inventario del árbol fuente; no es un SBOM embebido en el ELF.\n'
    printf 'formato=texto-cargo-tree\n'
    printf 'generado_en_utc=%s\n' "$fecha"
    printf 'generado_por=scripts/sbom.sh\n'
    printf 'paquete=visor-dlis\n'
    printf 'version=%s\n' "$version"
    printf 'perfil=release\n'
    printf 'host=%s\n' "$host"
    printf 'rustc=%s\n' "$rustc_version"
    printf 'rustc_verbose=%s\n' "$rustc_vv"
    printf 'cargo=%s\n' "$cargo_version"
    printf 'cargo_toml_sha256=%s\n' "$toml_sha"
    printf 'cargo_lock_sha256=%s\n' "$lock_sha"
    printf 'paquetes_en_cargo_lock=%s\n' "$paquetes"
    printf 'arbol_sha256=%s\n' "$arbol_sha"
    printf 'licencia=%s\n' "$licencia"
    printf 'binario=%s\n' "${BINARIO:-target/release/visor-dlis}"
    printf 'binario_sha256=%s\n' "$binario_sha"
    printf 'binario_bytes=%s\n' "$binario_bytes"
    printf 'binario_formato=%s\n' "$binario_elf"
    printf 'elf_maquina=%s\n' "$elf_maquina"
    printf 'elf_dep_v0=%s\n' "$dep_v0"
    printf 'sbom_embebido=no\n'
    printf 'cargo_audit=no ejecutado\n'
    printf 'reproducible=no verificado\n'
    printf 'corpus=excluido\n'
    printf '\n'
    printf '## Dependencias resueltas (cargo tree --locked)\n'
    cat "$arbol"
    printf '\n'
    printf '## Limitaciones\n'
    printf '%s\n' "- El ELF no declara sus dependencias: .dep-v0 esta $dep_v0."
    printf '%s\n' '- Este informe describe Cargo.lock y el árbol fuente, no el contenido del binario.'
    printf '%s\n' '- No se ejecutó cargo audit ni se consultó una base de vulnerabilidades.'
    printf '%s\n' '- No se verificó una compilación reproducible byte a byte.'
    printf '%s\n' '- El corpus DLIS no forma parte de este inventario ni del paquete.'
    printf '%s\n' '- La licencia del proyecto sigue pendiente; consulte NOTA-LICENCIA.txt en el paquete.'
} > "$informe"

(
    cd "$salida"
    sha256sum -- "$(basename "$informe")" > "$(basename "$hash_informe")"
)

printf 'SBOM: %s\n' "$informe"
printf 'SHA-256: %s\n' "$(cut -d' ' -f1 "$hash_informe")"
printf 'binario: %s\n' "$binario_sha"
printf '.dep-v0: %s\n' "$dep_v0"
