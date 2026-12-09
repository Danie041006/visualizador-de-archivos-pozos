#!/bin/sh
# Comprueba que un binario Linux no exija una GLIBC más nueva que la indicada
# y que no queden bibliotecas compartidas sin resolver.
#
# Uso:
#   scripts/verificar-glibc.sh <binario> [version-maxima]
#
# Por defecto exige GLIBC <= 2.35 (Ubuntu 22.04 / Debian 12).
set -eu

LC_ALL=C
export LC_ALL

if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    printf 'Uso: scripts/verificar-glibc.sh <binario> [version-maxima]\n' >&2
    exit 2
fi

binario=$1
maxima=${2:-2.35}

[ -f "$binario" ] || {
    printf 'ERROR: no existe el binario: %s\n' "$binario" >&2
    exit 1
}
command -v readelf >/dev/null 2>&1 || {
    printf 'ERROR: falta readelf (binutils).\n' >&2
    exit 1
}

version=$(readelf --version-info "$binario" 2>/dev/null |
    sed -n 's/.*Name: GLIBC_\([0-9][0-9.]*\).*/\1/p' |
    sort -V | tail -n 1)
[ -n "$version" ] || {
    printf 'ERROR: no se encontraron símbolos GLIBC en %s\n' "$binario" >&2
    exit 1
}

mayor=$(printf '%s\n%s\n' "$maxima" "$version" | sort -V | tail -n 1)
if [ "$mayor" != "$maxima" ]; then
    printf 'ERROR: el binario exige GLIBC %s y el máximo permitido es %s.\n' "$version" "$maxima" >&2
    exit 1
fi

if command -v ldd >/dev/null 2>&1; then
    if ldd "$binario" 2>&1 | grep -q 'not found'; then
        ldd "$binario" >&2 || true
        printf 'ERROR: faltan bibliotecas compartidas para %s\n' "$binario" >&2
        exit 1
    fi
fi

printf 'OK: GLIBC máxima requerida %s (límite %s) y bibliotecas resueltas.\n' "$version" "$maxima"
