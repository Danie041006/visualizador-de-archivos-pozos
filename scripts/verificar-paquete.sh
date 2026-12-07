#!/bin/sh
# Verifica un paquete Linux de visor-dlis sin abrir la interfaz gráfica.
#
# Uso:
#   scripts/verificar-paquete.sh ruta/visor-dlis-<version>-linux-<arch>.tar.gz
#
# Comprueba:
#   - que el tar.gz se pueda leer y que su SHA-256 externo coincida;
#   - que SHA256SUMS cubra exactamente los archivos del paquete;
#   - que no haya .dlis, archivos_dlis, target/ ni .git/;
#   - que el binario sea un ELF ejecutable y que existan los documentos;
#   - que no haya enlaces simbólicos ni rutas absolutas.
#
# No ejecuta el binario; por tanto no necesita X11 ni Wayland.
set -eu

LC_ALL=C
export LC_ALL

fallar() {
    printf 'ERROR: %s\n' "$*" >&2
    exit 1
}

ok() {
    printf 'OK: %s\n' "$*"
}

if [ "$#" -ne 1 ]; then
    cat >&2 <<'EOF'
Uso: scripts/verificar-paquete.sh ruta/visor-dlis-<version>-linux-<arch>.tar.gz
EOF
    exit 2
fi

paquete=$1
[ -f "$paquete" ] || fallar "no existe el paquete: $paquete"

for comando in tar gzip sha256sum file mktemp find sed sort diff grep cut wc \
    basename dirname dd od tr head; do
    command -v "$comando" >/dev/null 2>&1 || fallar "falta el comando requerido: $comando"
done

paquete_dir=$(CDPATH="" cd -- "$(dirname -- "$paquete")" && pwd)
paquete="$paquete_dir/$(basename -- "$paquete")"
checksum="$paquete.sha256"

[ -f "$checksum" ] || fallar "falta el checksum externo: $checksum"

printf 'Verificando %s\n' "$paquete"

# 1. Checksum externo del archivo tar.gz.
(
    cd "$paquete_dir"
    sha256sum -c "$(basename -- "$checksum")"
) || fallar "el SHA-256 externo no coincide"
ok "SHA-256 externo del tar.gz"

# 2. Integridad gzip y listado del tar.
temporal=$(mktemp -d "${TMPDIR:-/tmp}/visor-dlis-verificar.XXXXXX")
limpiar() {
    rm -rf "$temporal"
}
trap limpiar EXIT HUP INT TERM

gzip -t "$paquete" || fallar "gzip no puede validar el paquete"
lista="$temporal/lista.txt"
tar -tzf "$paquete" > "$lista" || fallar "tar no puede listar el paquete"
ok "gzip y tar legibles"

# 3. Una sola raíz relativa y sin rutas peligrosas.
if grep -E '^/|(^|/)\.\.(/|$)' "$lista"; then
    fallar "el tar contiene rutas absolutas o con .."
fi

raices=$(sed 's|/.*||' "$lista" | sort -u)
raiz=$(printf '%s\n' "$raices" | sed -n '1p')
[ -n "$raiz" ] || fallar "el tar está vacío"
if [ "$(printf '%s\n' "$raices" | wc -l | tr -d ' ')" -ne 1 ]; then
    fallar "el tar debe tener un único directorio raíz; encontrados: $raices"
fi
if grep -vF "$raiz/" "$lista" | grep -q .; then
    fallar "el tar mezcla la raíz $raiz con otras rutas"
fi
ok "raíz única: $raiz"

# 4. Sin corpus, target ni metadatos de Git.
if grep -iE '\.dlis($|:)|(^|/)archivos_dlis(/|$)|(^|/)target(/|$)|(^|/)\.git(/|$)' "$lista"; then
    fallar "el tar contiene .dlis, archivos_dlis, target/ o .git/"
fi
ok "sin .dlis, archivos_dlis, target/ ni .git/"

# 5. Extraer y comprobar los checksums internos.
tar -xzf "$paquete" -C "$temporal" || fallar "no se pudo extraer el paquete"
raiz_dir="$temporal/$raiz"
[ -d "$raiz_dir" ] || fallar "no se encontró el directorio raíz tras extraer"
cd "$raiz_dir"

if find . -type l -print | grep -q .; then
    fallar "el paquete contiene enlaces simbólicos"
fi

[ -f SHA256SUMS ] || fallar "falta SHA256SUMS"
if sed 's/^[0-9a-f][0-9a-f]* [ *]//' SHA256SUMS | grep -E '^/|(^|/)\.\.(/|$)'; then
    fallar "SHA256SUMS contiene rutas absolutas o con .."
fi
sha256sum -c SHA256SUMS || fallar "SHA256SUMS no valida todos los archivos"
ok "checksums internos (SHA256SUMS)"

# SHA256SUMS debe cubrir exactamente los archivos, sin omitir ni añadir.
sed 's/^[0-9a-f][0-9a-f]* [ *]//' SHA256SUMS | sort > "$temporal/listado.txt"
find . -type f ! -name SHA256SUMS -print | sed 's|^\./||' | sort > "$temporal/real.txt"
if ! diff -u "$temporal/listado.txt" "$temporal/real.txt"; then
    fallar "SHA256SUMS no cubre exactamente los archivos del paquete"
fi
ok "SHA256SUMS cubre todos los archivos"

# 6. Archivos obligatorios.
for requerido in visor-dlis README.md LEEME.txt SHA256SUMS; do
    [ -f "$requerido" ] || fallar "falta el archivo obligatorio: $requerido"
done
for documento in \
    docs/distribucion.md \
    docs/sbom.md \
    docs/memo-seguridad.md \
    docs/glosario.md
do
    [ -f "$documento" ] || fallar "falta el documento seleccionado: $documento"
done
ok "README, LEEME, binario y documentos seleccionados"

if [ -f LICENSE ] || [ -f LICENSE.md ] || [ -f LICENSE.txt ]; then
    ok "LICENSE presente"
elif [ -f NOTA-LICENCIA.txt ]; then
    ok "sin LICENSE elegida; NOTA-LICENCIA.txt presente"
else
    fallar "no hay LICENSE ni NOTA-LICENCIA.txt"
fi

# 7. Binario ejecutable y ELF.
[ -f visor-dlis ] || fallar "falta el binario visor-dlis"
[ ! -L visor-dlis ] || fallar "visor-dlis es un enlace simbólico"
[ -x visor-dlis ] || fallar "visor-dlis no tiene permiso de ejecución"

magic=$(dd if=visor-dlis bs=4 count=1 2>/dev/null | od -An -tx1 | tr -d ' \n')
[ "$magic" = "7f454c46" ] || fallar "visor-dlis no tiene la firma ELF"

descripcion=$(file -b visor-dlis)
case "$descripcion" in
    *ELF*) ;;
    *) fallar "file no reconoce visor-dlis como ELF: $descripcion" ;;
esac
ok "binario ejecutable y ELF: $descripcion"

if command -v readelf >/dev/null 2>&1; then
    readelf -h visor-dlis > "$temporal/readelf.txt" || fallar "readelf no puede leer el binario"
    clase=$(sed -n 's/^ *Class: *//p' "$temporal/readelf.txt")
    maquina=$(sed -n 's/^ *Machine: *//p' "$temporal/readelf.txt")
    tipo=$(sed -n 's/^ *Type: *//p' "$temporal/readelf.txt")
    [ "$clase" = "ELF64" ] || fallar "se esperaba ELF64; readelf dice: $clase"
    case "$tipo" in
        *EXEC*|*DYN*) ;;
        *) fallar "tipo ELF inesperado: $tipo" ;;
    esac
    ok "ELF64, tipo $tipo, máquina $maquina"
else
    printf 'AVISO: readelf no está disponible; no se comprobó clase ni máquina\n' >&2
fi

if head -c 4 visor-dlis | grep -q '^#!'; then
    fallar "visor-dlis parece un script, no un binario"
fi

archivos=$(find . -type f | wc -l | tr -d ' ')
sha=$(sha256sum visor-dlis | cut -d' ' -f1)
printf '\nRESULTADO: paquete válido\n'
printf '  archivo:    %s\n' "$paquete"
printf '  raíz:       %s\n' "$raiz"
printf '  archivos:   %s\n' "$archivos"
printf '  binario:    %s\n' "$descripcion"
printf '  sha256 bin: %s\n' "$sha"
printf '  checksums:  externo + SHA256SUMS verificados\n'
printf '  X11:        no se ejecutó la interfaz\n'
