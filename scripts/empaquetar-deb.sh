#!/bin/sh
# Empaqueta visor-dlis como .deb para Debian/Ubuntu (amd64 o arm64).
#
# Uso:
#   scripts/empaquetar-deb.sh [directorio-de-salida]
#
# Variables:
#   BINARIO    binario ya compilado; si se indica, no se compila
#   DEB_ARCH   arquitectura Debian (por defecto: dpkg --print-architecture)
#   CARGO      comando de Cargo (por defecto: cargo)
#
# El paquete es para uso interno: no hay LICENSE elegida y no se concede
# permiso de redistribución. No sobrescribe paquetes existentes.
set -eu

LC_ALL=C
export LC_ALL

project_dir=$(CDPATH="" cd -- "$(dirname -- "$0")/.." && pwd)
out_dir=${1:-"$project_dir/dist"}
cargo_bin=${CARGO:-cargo}
binario_previo=${BINARIO:-}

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

for comando in dpkg-deb dpkg install find sed sort sha256sum file od tr wc cut mktemp \
    uname du head; do
    para_comando "$comando"
done

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$project_dir/Cargo.toml" | head -n 1)
[ -n "$version" ] || fallar "no se pudo leer la versión en Cargo.toml"

arch=${DEB_ARCH:-$(dpkg --print-architecture)}
case "$arch" in
    amd64|arm64) ;;
    *) fallar "arquitectura Debian no soportada: $arch (se espera amd64 o arm64)" ;;
esac

if [ -n "$binario_previo" ]; then
    case "$binario_previo" in
        /*) binario=$binario_previo ;;
        *) binario="$project_dir/$binario_previo" ;;
    esac
else
    (
        cd "$project_dir"
        "$cargo_bin" build --release --locked --bin visor-dlis --target-dir "$project_dir/target"
    ) || fallar "la compilación falló"
    binario="$project_dir/target/release/visor-dlis"
fi
[ -f "$binario" ] || fallar "no existe el binario: $binario"
[ -x "$binario" ] || fallar "el binario no es ejecutable: $binario"

magic=$(dd if="$binario" bs=4 count=1 2>/dev/null | od -An -tx1 | tr -d ' \n')
[ "$magic" = "7f454c46" ] || fallar "el binario no tiene la firma ELF"
descripcion=$(file -b "$binario")
case "$descripcion" in
    *ELF*) ;;
    *) fallar "file no reconoce el binario como ELF: $descripcion" ;;
esac

if command -v readelf >/dev/null 2>&1; then
    maquina=$(readelf -h "$binario" | sed -n 's/^ *Machine: *//p')
    case "$arch:$maquina" in
        amd64:*X86-64*|arm64:AArch64) ;;
        *) fallar "el ELF es '$maquina' y no coincide con la arquitectura $arch" ;;
    esac
fi

nombre="visor-dlis_${version}_${arch}"
paquete="$out_dir/$nombre.deb"
checksum="$paquete.sha256"
mkdir -p "$out_dir"
out_dir=$(CDPATH="" cd -- "$out_dir" && pwd)
paquete="$out_dir/$nombre.deb"
checksum="$paquete.sha256"
if [ -e "$paquete" ] || [ -e "$checksum" ]; then
    fallar "el paquete ya existe y no se sobrescribe: $paquete"
fi

temporal=$(mktemp -d "${TMPDIR:-/tmp}/visor-dlis-deb.XXXXXX")
limpiar() {
    rm -rf "$temporal"
}
trap limpiar EXIT HUP INT TERM

stage="$temporal/$nombre"
mkdir -p "$stage/DEBIAN" \
    "$stage/usr/bin" \
    "$stage/usr/share/applications" \
    "$stage/usr/share/icons/hicolor/scalable/apps" \
    "$stage/usr/share/mime/packages" \
    "$stage/usr/share/doc/visor-dlis/docs"

install -m 755 "$binario" "$stage/usr/bin/visor-dlis"
install -m 644 "$project_dir/assets/visor-dlis.svg" \
    "$stage/usr/share/icons/hicolor/scalable/apps/visor-dlis.svg"
install -m 644 "$project_dir/README.md" "$stage/usr/share/doc/visor-dlis/README.md"
for documento in distribucion.md sbom.md memo-seguridad.md glosario.md; do
    install -m 644 "$project_dir/docs/$documento" \
        "$stage/usr/share/doc/visor-dlis/docs/$documento"
done

licencia_encontrada=""
for candidato in LICENSE LICENSE.md LICENSE.txt COPYING COPYING.md; do
    if [ -f "$project_dir/$candidato" ]; then
        install -m 644 "$project_dir/$candidato" "$stage/usr/share/doc/visor-dlis/$candidato"
        licencia_encontrada=$candidato
        break
    fi
done

if [ -z "$licencia_encontrada" ]; then
    cat > "$stage/usr/share/doc/visor-dlis/NOTA-LICENCIA.txt" <<'EOF'
NOTA SOBRE LA LICENCIA

Este paquete NO incluye una licencia de software.

El proyecto visor-dlis todavía no ha elegido una licencia de distribución.
La ausencia de LICENSE no concede ningún permiso: no se autoriza la
redistribución, la modificación ni el uso comercial del binario o de sus
documentos.

El corpus DLIS usado durante el desarrollo tampoco se incluye en este paquete.
Cada usuario debe aportar sus propios archivos con permiso para usarlos.

Esta nota es informativa y no sustituye a una licencia.
EOF
    licencia_linea="Licencia: pendiente. No se concede permiso de redistribución; ver NOTA-LICENCIA.txt."
else
    licencia_linea="Licencia: ver $licencia_encontrada."
fi

cat > "$stage/usr/share/applications/visor-dlis.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Visor DLIS
GenericName=Visor de registros de pozo
Comment=Explora registros DLIS y sus bytes originales
Exec=visor-dlis %f
TryExec=visor-dlis
Icon=visor-dlis
Terminal=false
Categories=Science;Geology;
MimeType=application/x-dlis;
Keywords=DLIS;pozo;well log;petrofísica;
EOF

cat > "$stage/usr/share/mime/packages/visor-dlis.xml" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-dlis">
    <comment>DLIS well log</comment>
    <glob pattern="*.dlis"/>
    <glob pattern="*.DLIS"/>
  </mime-type>
</mime-info>
EOF

fecha=$(date -u +%Y-%m-%dT%H:%M:%SZ)
cat > "$stage/usr/share/doc/visor-dlis/LEEME.txt" <<EOF
VISOR DLIS $version - Linux $arch (.deb)
Generado: $fecha

INSTALACIÓN
  sudo dpkg -i $(basename "$paquete")
  Si faltan dependencias:
  sudo apt-get install -f

EJECUCIÓN
  visor-dlis
  visor-dlis /ruta/al/archivo.dlis

REQUISITOS
  Servidor gráfico X11 o Wayland y las bibliotecas de ejecución de
  egui/eframe. Dependencias declaradas:
    libxkbcommon-x11-0 libxcb-xkb1 libegl1 libegl-mesa0
  Se recomienda libgl1-mesa-dri para renderizado por software.

LÍMITES
  - Compilación de 64 bits: archivos DLIS de hasta 512 MiB.
  - No se ha probado en una máquina limpia.
  - El corpus DLIS no se incluye.
  - $licencia_linea
  - El binario no incorpora un SBOM; el informe se publica aparte.
EOF

installed_size=$(du -sk "$stage" | cut -f1)
cat > "$stage/DEBIAN/control" <<EOF
Package: visor-dlis
Version: $version
Section: science
Priority: optional
Architecture: $arch
Depends: libxkbcommon-x11-0, libxcb-xkb1, libegl1, libegl-mesa0
Recommends: libgl1-mesa-dri
Installed-Size: $installed_size
Maintainer: Daniel Castellanos <djcm0406@gmail.com>
Homepage: https://github.com/Danie041006/visualizador-de-archivos-pozos
Description: Visor de registros DLIS con trazabilidad de bytes
 Abre archivos DLIS v1/RP66 en solo lectura y permite pasar de una muestra
 de la gráfica a sus bytes y offsets. Incluye inspector, fichas verificables,
 QC, Vsh, densidad-neutrón y exportación CSV/LAS.
 .
 Esta compilación es para uso interno; la licencia de distribución sigue
 pendiente (ver NOTA-LICENCIA.txt).
EOF

if ( cd "$stage" && find . -type f -print ) | grep -iE '\.dlis($|:)|/archivos_dlis/|/target/|/\.git/'; then
    fallar "el paquete contiene archivos prohibidos"
fi

printf 'Creando %s...\n' "$paquete"
dpkg-deb --build --root-owner-group "$stage" "$paquete" >/dev/null || fallar "dpkg-deb falló"
(
    cd "$out_dir"
    sha256sum -- "$(basename "$paquete")" > "$(basename "$checksum")"
) || fallar "no se pudo generar el checksum externo"

printf '\nVerificando el .deb...\n'
dpkg-deb -I "$paquete" >/dev/null || fallar "dpkg-deb -I falló"
dpkg-deb -c "$paquete" >/dev/null || fallar "dpkg-deb -c falló"
lista=$(dpkg-deb -c "$paquete")
for requerido in ./usr/bin/visor-dlis \
    ./usr/share/applications/visor-dlis.desktop \
    ./usr/share/icons/hicolor/scalable/apps/visor-dlis.svg \
    ./usr/share/mime/packages/visor-dlis.xml; do
    printf '%s\n' "$lista" | grep -Fq "$requerido" || fallar "falta en el .deb: $requerido"
done
if printf '%s\n' "$lista" | grep -iE '\.dlis$|archivos_dlis|/target/|/\.git/'; then
    fallar "el .deb contiene archivos prohibidos"
fi

extraer="$temporal/extraer"
mkdir -p "$extraer"
dpkg-deb -x "$paquete" "$extraer"
binario_deb="$extraer/usr/bin/visor-dlis"
[ -x "$binario_deb" ] || fallar "el binario dentro del .deb no es ejecutable"
magic=$(dd if="$binario_deb" bs=4 count=1 2>/dev/null | od -An -tx1 | tr -d ' \n')
[ "$magic" = "7f454c46" ] || fallar "el binario dentro del .deb no es ELF"
file -b "$binario_deb" | grep -q ELF || fallar "file no reconoce el binario del .deb como ELF"

sha_externa=$(cut -d' ' -f1 "$checksum")
tamano=$(wc -c < "$paquete" | tr -d ' ')
printf '\nPaquete .deb creado y verificado:\n'
printf '  archivo:  %s\n' "$paquete"
printf '  tamaño:   %s bytes\n' "$tamano"
printf '  sha256:   %s\n' "$sha_externa"
printf '  arch:     %s\n' "$arch"
printf '  binario:  %s\n' "$descripcion"
printf '  licencia: %s\n' "$licencia_linea"
