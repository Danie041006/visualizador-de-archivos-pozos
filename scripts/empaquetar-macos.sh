#!/bin/sh
# Empaqueta visor-dlis como .app universal (arm64 + x86_64) y .zip para macOS.
#
# Uso:
#   scripts/empaquetar-macos.sh <binario-arm64> <binario-x86_64> [directorio-de-salida]
#
# El .app no está firmado con un certificado de Apple ni notarizado; solo se
# aplica una firma ad-hoc para uso interno. No sobrescribe paquetes existentes.
set -eu

LC_ALL=C
export LC_ALL

project_dir=$(CDPATH="" cd "$(dirname "$0")/.." && pwd)
if [ "$#" -lt 2 ] || [ "$#" -gt 3 ]; then
    cat >&2 <<'EOF'
Uso: scripts/empaquetar-macos.sh <binario-arm64> <binario-x86_64> [directorio-de-salida]
EOF
    exit 2
fi
arm=$1
intel=$2
out_dir=${3:-"$project_dir/dist"}

fallar() {
    printf 'ERROR: %s\n' "$*" >&2
    exit 1
}

avisar() {
    printf 'AVISO: %s\n' "$*" >&2
}

for comando in lipo ditto unzip shasum plutil mktemp install sed head basename cut wc date; do
    command -v "$comando" >/dev/null 2>&1 || fallar "falta el comando requerido: $comando"
done

for binario in "$arm" "$intel"; do
    [ -f "$binario" ] || fallar "no existe el binario: $binario"
    file -b "$binario" | grep -q "Mach-O" || fallar "no es Mach-O: $binario"
done

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$project_dir/Cargo.toml" | head -n 1)
[ -n "$version" ] || fallar "no se pudo leer la versión en Cargo.toml"

mkdir -p "$out_dir"
out_dir=$(CDPATH="" cd -- "$out_dir" && pwd)
nombre="visor-dlis-$version-macos-universal"
zip="$out_dir/$nombre.zip"
checksum="$zip.sha256"
if [ -e "$zip" ] || [ -e "$checksum" ]; then
    fallar "el paquete ya existe y no se sobrescribe: $zip"
fi

temporal=$(mktemp -d "${TMPDIR:-/tmp}/visor-dlis-macos.XXXXXX")
limpiar() {
    rm -rf "$temporal"
}
trap limpiar EXIT HUP INT TERM

app="$temporal/Visor DLIS.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/docs"

lipo -create -output "$app/Contents/MacOS/visor-dlis" "$arm" "$intel" \
    || fallar "lipo no pudo crear el binario universal"
chmod 755 "$app/Contents/MacOS/visor-dlis"
info=$(lipo -info "$app/Contents/MacOS/visor-dlis")
printf '%s\n' "$info" | grep -q "arm64" || fallar "el universal no contiene arm64"
printf '%s\n' "$info" | grep -q "x86_64" || fallar "el universal no contiene x86_64"

cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>es</string>
    <key>CFBundleDisplayName</key>
    <string>Visor DLIS</string>
    <key>CFBundleExecutable</key>
    <string>visor-dlis</string>
    <key>CFBundleIdentifier</key>
    <string>com.semillero.visor-dlis</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Visor DLIS</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$version</string>
    <key>CFBundleVersion</key>
    <string>$version</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.education</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
EOF

install -m 644 "$project_dir/README.md" "$app/Contents/Resources/README.md"
for documento in distribucion.md sbom.md memo-seguridad.md glosario.md; do
    install -m 644 "$project_dir/docs/$documento" "$app/Contents/Resources/docs/$documento"
done

licencia_encontrada=""
for candidato in LICENSE LICENSE.md LICENSE.txt COPYING COPYING.md; do
    if [ -f "$project_dir/$candidato" ]; then
        install -m 644 "$project_dir/$candidato" "$app/Contents/Resources/$candidato"
        licencia_encontrada=$candidato
        break
    fi
done

if [ -z "$licencia_encontrada" ]; then
    cat > "$app/Contents/Resources/NOTA-LICENCIA.txt" <<'EOF'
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

fecha=$(date -u +%Y-%m-%dT%H:%M:%SZ)
cat > "$app/Contents/Resources/LEEME.txt" <<EOF
VISOR DLIS $version - macOS universal (arm64 + x86_64)
Generado: $fecha

CONTENIDO
  Visor DLIS.app          Aplicación (arm64 + x86_64)
  README.md               Guía de uso y alcance
  LEEME.txt               Este archivo
  docs/                   Documentos seleccionados
  $licencia_linea

REQUISITOS
  macOS 11 o superior, Intel o Apple Silicon.

CÓMO EJECUTAR
  Descomprime el ZIP y abre "Visor DLIS.app".
  La primera vez, Gatekeeper puede advertir porque la app no está notarizada:
  usa clic derecho > Abrir, o retira la cuarentena con:
    xattr -d com.apple.quarantine "/Applications/Visor DLIS.app"
  Para abrir un DLIS directamente:
    open -a "Visor DLIS" --args /ruta/al/archivo.dlis

LÍMITES
  - Compilación de 64 bits: archivos DLIS de hasta 512 MiB.
  - No se ha probado en una máquina limpia.
  - Firma ad-hoc, sin certificado de Apple ni notarización.
  - El corpus DLIS no se incluye.
  - $licencia_linea
  - El binario no incorpora un SBOM; el informe se publica aparte.
EOF

if command -v codesign >/dev/null 2>&1; then
    if codesign --force --deep --sign - "$app" >/dev/null 2>&1; then
        if ! codesign --verify --deep --strict "$app" >/dev/null 2>&1; then
            avisar "la firma ad-hoc no pasó la verificación estricta"
        fi
    else
        avisar "no se pudo aplicar la firma ad-hoc; la app sigue sin firmar"
    fi
else
    avisar "codesign no está disponible; la app queda sin firmar"
fi

if ( cd "$app" && find . -type f -print ) | grep -iE '\.dlis($|:)|/archivos_dlis/|/target/|/\.git/'; then
    fallar "el .app contiene archivos prohibidos"
fi

printf 'Creando %s...\n' "$zip"
ditto -c -k --keepParent "$app" "$zip" || fallar "ditto no pudo crear el ZIP"
(
    cd "$out_dir"
    shasum -a 256 "$nombre.zip" > "$nombre.zip.sha256"
) || fallar "no se pudo generar el checksum externo"

printf '\nVerificando el .app universal...\n'
unzip -t "$zip" >/dev/null || fallar "unzip -t no valida el ZIP"
verificar="$temporal/verificar"
mkdir -p "$verificar"
unzip -q "$zip" -d "$verificar" || fallar "no se pudo extraer el ZIP"
app_extraida="$verificar/Visor DLIS.app"
[ -x "$app_extraida/Contents/MacOS/visor-dlis" ] || fallar "el binario del .app no es ejecutable"
lipo -info "$app_extraida/Contents/MacOS/visor-dlis" | grep -q "arm64" \
    || fallar "el .app extraído no contiene arm64"
lipo -info "$app_extraida/Contents/MacOS/visor-dlis" | grep -q "x86_64" \
    || fallar "el .app extraído no contiene x86_64"
plutil -lint "$app_extraida/Contents/Info.plist" >/dev/null || fallar "Info.plist inválido"
if unzip -Z1 "$zip" | grep -iE '\.dlis$|archivos_dlis|/target/|/\.git/'; then
    fallar "el ZIP contiene archivos prohibidos"
fi
(
    cd "$out_dir"
    shasum -a 256 -c "$nombre.zip.sha256"
) >/dev/null || fallar "el SHA-256 externo no coincide"

sha_externa=$(cut -d' ' -f1 "$checksum")
tamano=$(wc -c < "$zip" | tr -d ' ')
printf '\nPaquete macOS creado y verificado:\n'
printf '  archivo:  %s\n' "$zip"
printf '  tamaño:   %s bytes\n' "$tamano"
printf '  sha256:   %s\n' "$sha_externa"
printf '  binario:  %s\n' "$info"
printf '  licencia: %s\n' "$licencia_linea"
