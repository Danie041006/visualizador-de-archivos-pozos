#!/bin/sh
# Empaqueta visor-dlis para Linux en un tar.gz verificable.
#
# Uso:
#   scripts/empaquetar-linux.sh [directorio-de-salida]
#
# Por defecto escribe en dist/. Nunca sobrescribe un paquete existente.
# Compila con Cargo (--release --locked --bin visor-dlis) y comprueba que el
# binario sea un ELF ejecutable. No abre la ventana salvo que se pida con
# PROBAR_ARRANQUE=1 y haya un servidor gráfico disponible.
#
# El paquete incluye solo el binario, README, LEEME.txt, una nota de licencia
# y documentos seleccionados. No incluye el corpus DLIS, target/ ni .git/.
set -eu

LC_ALL=C
export LC_ALL

project_dir=$(CDPATH="" cd -- "$(dirname -- "$0")/.." && pwd)
out_dir=${1:-"$project_dir/dist"}
cargo_bin=${CARGO:-cargo}
binario_previo=${BINARIO:-}
arch_override=${ARCH:-}

uso() {
    cat <<'EOF'
Uso: scripts/empaquetar-linux.sh [directorio-de-salida]

Variables:
  CARGO           comando de Cargo (por defecto: cargo)
  BINARIO         binario ya compilado; si se indica, no se compila
  ARCH            arquitectura del paquete (x86_64 o aarch64)
  PROBAR_ARRANQUE 1 para intentar abrir la ventana durante 8 s al final
  TMPDIR          directorio temporal para preparar el paquete

El paquete no se sobrescribe. Si ya existe, el script termina con error.
EOF
}

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ]; then
    uso
    exit 0
fi
if [ "$#" -gt 1 ]; then
    uso >&2
    exit 2
fi

fallar() {
    printf 'ERROR: %s\n' "$*" >&2
    exit 1
}

avisar() {
    printf 'AVISO: %s\n' "$*" >&2
}

para_comando() {
    command -v "$1" >/dev/null 2>&1 || fallar "falta el comando requerido: $1"
}

for comando in "$cargo_bin" tar gzip sha256sum file mktemp find sed sort diff install \
    od date uname cut wc tr head grep; do
    para_comando "$comando"
done

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$project_dir/Cargo.toml" | head -n 1)
[ -n "$version" ] || fallar "no se pudo leer la versión en Cargo.toml"

host_arch=$(uname -m)
case "$host_arch" in
    aarch64|arm64) arch=aarch64 ;;
    x86_64|amd64) arch=x86_64 ;;
    *) arch=$host_arch ;;
esac
if [ -n "$arch_override" ]; then
    arch=$arch_override
fi

nombre="visor-dlis-$version-linux-$arch"
paquete="$out_dir/$nombre.tar.gz"
checksum="$paquete.sha256"

mkdir -p "$out_dir"
out_dir=$(CDPATH="" cd -- "$out_dir" && pwd)
paquete="$out_dir/$nombre.tar.gz"
checksum="$paquete.sha256"

if [ -e "$paquete" ] || [ -e "$checksum" ]; then
    fallar "el paquete ya existe y no se sobrescribe: $paquete"
fi

if [ -n "$binario_previo" ]; then
    case "$binario_previo" in
        /*) binario=$binario_previo ;;
        *) binario="$project_dir/$binario_previo" ;;
    esac
    printf 'Usando el binario ya compilado: %s\n' "$binario"
else
    printf 'Compilando visor-dlis %s para Linux %s...\n' "$version" "$arch"
    (
        cd "$project_dir"
        "$cargo_bin" build --release --locked --bin visor-dlis --target-dir "$project_dir/target"
    ) || fallar "la compilación falló"
    binario="$project_dir/target/release/visor-dlis"
fi
[ -f "$binario" ] || fallar "no existe el binario compilado: $binario"
[ -x "$binario" ] || fallar "el binario no es ejecutable: $binario"

comprobar_magic_elf() {
    archivo=$1
    [ -f "$archivo" ] || return 1
    magic=$(dd if="$archivo" bs=4 count=1 2>/dev/null | od -An -tx1 | tr -d ' \n')
    [ "$magic" = "7f454c46" ]
}

comprobar_magic_elf "$binario" || fallar "el binario no tiene la firma ELF esperada"

descripcion_elf=$(file -b "$binario")
case "$descripcion_elf" in
    *ELF*) ;;
    *) fallar "file no reconoce el binario como ELF: $descripcion_elf" ;;
esac

elf_machine="no verificada"
if command -v readelf >/dev/null 2>&1; then
    elf_machine=$(readelf -h "$binario" | sed -n 's/^ *Machine: *//p')
    case "$elf_machine" in
        AArch64) elf_arch=aarch64 ;;
        *X86-64*) elf_arch=x86_64 ;;
        *) elf_arch=desconocida ;;
    esac
    if [ "$elf_arch" != "desconocida" ] && [ "$elf_arch" != "$arch" ]; then
        fallar "el ELF es $elf_arch pero el paquete se rotularía $arch"
    fi
fi

if command -v readelf >/dev/null 2>&1; then
    if readelf -S --wide "$binario" 2>/dev/null | grep -q '\.dep-v0'; then
        dep_v0=presente
    else
        dep_v0=ausente
    fi
else
    dep_v0="no verificada (falta readelf)"
fi

padre_temporal=$(mktemp -d "${TMPDIR:-/tmp}/visor-dlis-paquete.XXXXXX")
temporal_tar="$out_dir/.$nombre.tar.gz.$$"
checksum_temporal="$out_dir/.$nombre.tar.gz.sha256.$$"
limpiar() {
    rm -rf "$padre_temporal"
    rm -f "$temporal_tar" "$checksum_temporal"
}
trap limpiar EXIT HUP INT TERM

stage="$padre_temporal/$nombre"
mkdir -p "$stage/docs"

install -m 755 "$binario" "$stage/visor-dlis"
install -m 644 "$project_dir/README.md" "$stage/README.md"

copiar_doc() {
    doc=$1
    [ -f "$project_dir/$doc" ] || fallar "falta el documento seleccionado: $doc"
    install -m 644 "$project_dir/$doc" "$stage/$doc"
}

copiar_doc docs/distribucion.md
copiar_doc docs/sbom.md
copiar_doc docs/memo-seguridad.md
copiar_doc docs/glosario.md

licencia_encontrada=""
for candidato in LICENSE LICENSE.md LICENSE.txt COPYING COPYING.md; do
    if [ -f "$project_dir/$candidato" ]; then
        install -m 644 "$project_dir/$candidato" "$stage/$candidato"
        licencia_encontrada=$candidato
    fi
done

if [ -z "$licencia_encontrada" ]; then
    cat > "$stage/NOTA-LICENCIA.txt" <<'EOF'
NOTA SOBRE LA LICENCIA

Este paquete NO incluye una licencia de software.

El proyecto visor-dlis todavía no ha elegido una licencia de distribución.
La ausencia de LICENSE no concede ningún permiso: no se autoriza la
redistribución, la modificación ni el uso comercial del binario o de sus
documentos.

El corpus DLIS usado durante el desarrollo tampoco se incluye en este paquete.
Los archivos de Volve tienen condiciones de Equinor y el DLIS original del
semillero no tiene derechos de redistribución confirmados. Cada usuario debe
aportar sus propios archivos con permiso para usarlos.

Esta nota es informativa y no sustituye a una licencia.
EOF
    nota_licencia="NOTA-LICENCIA.txt (no hay LICENSE elegida)"
    licencia_linea="Licencia: pendiente. No se concede permiso de redistribución; ver NOTA-LICENCIA.txt."
else
    nota_licencia="$licencia_encontrada"
    licencia_linea="Licencia: ver $licencia_encontrada."
fi

fecha=$(date -u +%Y-%m-%dT%H:%M:%SZ)
cat > "$stage/LEEME.txt" <<EOF
VISOR DLIS $version - Linux $arch
Generado: $fecha

CONTENIDO
  visor-dlis              Binario de la aplicación
  README.md               Guía de uso y alcance
  LEEME.txt               Este archivo
  SHA256SUMS              SHA-256 de cada archivo del paquete
  docs/                   Documentos seleccionados
  $nota_licencia

REQUISITOS
  Linux $arch con servidor gráfico (X11 o Wayland) y las bibliotecas de
  ejecución de egui/eframe. En Debian/Ubuntu:
    libxkbcommon-x11-0 libxcb-xkb1 libegl1 libegl-mesa0
  En Arch Linux: libxkbcommon, libxcb, mesa y wayland.
  El binario se enlaza dinámicamente; no incluye un instalador ni un runtime.

CÓMO EJECUTAR
  Descomprime el paquete y ejecuta:
    ./visor-dlis
  Para abrir un DLIS directamente:
    ./visor-dlis /ruta/al/archivo.dlis
  El visor abre los archivos en solo lectura y los procesa localmente.

VERIFICAR LA INTEGRIDAD
  Dentro del directorio descomprimido:
    sha256sum -c SHA256SUMS
  Fuera del paquete, sobre el archivo .tar.gz:
    sha256sum -c $nombre.tar.gz.sha256

ALCANCE Y LÍMITES
  - Compilado en Linux $arch. No se ha probado en una máquina limpia; hace
    falta probar el arranque y las bibliotecas gráficas en el equipo destino.
  - Los paquetes de Windows (.zip) y macOS (.app) se generan por separado;
    esta entrega solo contiene el paquete Linux.
  - El corpus DLIS no se incluye. No hay archivos .dlis ni la carpeta
    archivos_dlis en el paquete.
  - $licencia_linea
  - El ELF no contiene la sección .dep-v0. El SBOM del proyecto se genera
    desde el árbol fuente y se publica aparte; no está embebido en el
    binario. Tampoco hay una compilación reproducible byte a byte.
  - Las capturas enlazadas desde README.md no se incluyen para no aumentar
    el tamaño del paquete.

DOCUMENTOS INCLUIDOS
  docs/distribucion.md
  docs/sbom.md
  docs/memo-seguridad.md
  docs/glosario.md
EOF

enlaces="$padre_temporal/enlaces"
( cd "$stage" && find . -type l -print ) > "$enlaces"
[ ! -s "$enlaces" ] || fallar "el paquete contiene enlaces simbólicos"

if ( cd "$stage" && find . -type f -print ) | grep -iE '\.dlis($|:)|/archivos_dlis/|/target/|/\.git/'; then
    fallar "el paquete contiene archivos prohibidos"
fi

(
    cd "$stage"
    find . -type f ! -name SHA256SUMS -print | sed 's|^\./||' | sort |
        while IFS= read -r archivo; do
            sha256sum -- "$archivo"
        done > SHA256SUMS
)

antes="$padre_temporal/antes"
despues="$padre_temporal/despues"
( cd "$stage" && find . -type f -print | sed 's|^\./||' | sort ) > "$antes"

printf 'Creando %s...\n' "$paquete"
tar -czf "$temporal_tar" -C "$padre_temporal" "$nombre" || fallar "tar falló"
[ ! -e "$paquete" ] || fallar "el paquete apareció durante la creación y no se sobrescribe"
mv "$temporal_tar" "$paquete" || fallar "no se pudo mover el paquete temporal"
temporal_tar="$out_dir/.$nombre.tar.gz.$$"

(
    cd "$out_dir"
    sha256sum -- "$nombre.tar.gz" > "$checksum_temporal"
    mv "$checksum_temporal" "$nombre.tar.gz.sha256"
) || fallar "no se pudo generar el checksum externo"

(
    cd "$out_dir"
    sha256sum -c "$(basename -- "$checksum")"
) || fallar "el checksum externo no se pudo verificar"

lista="$padre_temporal/lista-tar.txt"
tar -tzf "$paquete" > "$lista" || fallar "el tar creado no se puede listar"
gzip -t "$paquete" || fallar "gzip no valida el paquete"

if grep -E '^/|(^|/)\.\.(/|$)' "$lista"; then
    fallar "el tar contiene rutas absolutas o con .."
fi
if grep -iE '\.dlis($|:)|(^|/)archivos_dlis(/|$)|(^|/)target(/|$)|(^|/)\.git(/|$)' "$lista"; then
    fallar "el tar contiene archivos prohibidos"
fi

( sed "s|^$nombre/||" "$lista" | grep -v '/$' | grep -v '^$' | sort ) > "$despues"
if ! diff -u "$antes" "$despues"; then
    fallar "el contenido del tar no coincide con los archivos preparados"
fi

for requerido in visor-dlis README.md LEEME.txt SHA256SUMS; do
    grep -Fxq "$nombre/$requerido" "$lista" || fallar "falta en el tar: $requerido"
done

extraer="$padre_temporal/extraer"
mkdir -p "$extraer"
tar -xzf "$paquete" -C "$extraer" "$nombre/visor-dlis" || fallar "no se pudo extraer el binario del tar"
binario_tar="$extraer/$nombre/visor-dlis"
[ -x "$binario_tar" ] || fallar "el binario dentro del tar no es ejecutable"
comprobar_magic_elf "$binario_tar" || fallar "el binario dentro del tar no es ELF"

if [ "${PROBAR_ARRANQUE:-0}" = "1" ]; then
    if [ -z "${DISPLAY:-}" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
        avisar "sin DISPLAY ni WAYLAND_DISPLAY: no se intenta abrir la ventana; el ELF ya está verificado"
    elif ! command -v timeout >/dev/null 2>&1; then
        avisar "no hay timeout: no se intenta abrir la ventana; el ELF ya está verificado"
    else
        # En este equipo el runtime gráfico vive en target/desktop-runtime.
        # No forma parte del paquete; solo se usa para la prueba local.
        runtime_grafico=${RUNTIME_GRAFICO:-"$project_dir/target/desktop-runtime"}
        runtime_lib="$runtime_grafico/lib/$arch-linux-gnu"
        if [ -d "$runtime_lib" ]; then
            export LD_LIBRARY_PATH="$runtime_lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
            export __EGL_VENDOR_LIBRARY_FILENAMES="$runtime_grafico/share/glvnd/egl_vendor.d/50_mesa.json"
            unset WAYLAND_DISPLAY
        fi
        log_arranque="$padre_temporal/arranque.log"
        set +e
        timeout 8 "$binario_tar" >"$log_arranque" 2>&1
        estado=$?
        set -e
        case "$estado" in
            0)
                printf 'OK: el binario arrancó y terminó con estado 0\n'
                ;;
            124|143)
                printf 'OK: el binario arrancó y siguió activo hasta el límite de 8 s (estado %s)\n' "$estado"
                ;;
            *)
                sed -n '1,30p' "$log_arranque" >&2
                fallar "el binario no arrancó correctamente (estado $estado)"
                ;;
        esac
    fi
else
    printf 'Arranque no ejecutado (PROBAR_ARRANQUE=1 lo activa); se verificó que el binario es ELF y ejecutable.\n'
fi

sha_externa=$(cut -d' ' -f1 "$checksum")
tamano=$(wc -c < "$paquete" | tr -d ' ')
printf '\nPaquete creado y verificado:\n'
printf '  archivo: %s\n' "$paquete"
printf '  tamaño:  %s bytes\n' "$tamano"
printf '  sha256:  %s\n' "$sha_externa"
printf '  elf:     %s\n' "$descripcion_elf"
printf '  machine: %s\n' "$elf_machine"
printf '  .dep-v0: %s (SBOM del árbol fuente, no embebido)\n' "$dep_v0"
printf '  licencia: %s\n' "$nota_licencia"
printf '  contenido:\n'
sed 's/^/    /' "$lista"
