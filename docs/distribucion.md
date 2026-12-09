# Distribución multiplataforma

**Estado real (9 dic 2026):** la matriz de CI compila y prueba seis objetivos —Linux x86_64/ARM64, Windows x86/x86_64/ARM64 y macOS universal—, con paquetes Linux (`tar.gz` y `.deb`), Windows (`.zip`) y macOS (`.app` universal en `.zip`). **El run 48230045412 terminó con los 8 trabajos en verde**: cada runner ejecutó 74 pruebas y 9 ignoradas, Linux abrió la interfaz con Xvfb y se generaron todos los paquetes. El DLIS público de IODP (CC0) está versionado como fixture. Ninguna compilación se probó en una máquina limpia.

## Decisión: 64 bits y Windows 32 bits limitado

| Objetivo | Para quién | Estado |
| --- | --- | --- |
| Linux x86_64 | Escritorio y servidores usuales; WSLg | Compilación y paquete preparados en Ubuntu 22.04; pendiente CI |
| Linux ARM64 | Equipos ARM, portátiles y servidores | **Compilado, empaquetado y arrancado aquí**; pendiente CI |
| Windows x86_64 | Equipo de presentación probable | Compilación y `.zip` preparados; pendiente CI |
| Windows x86 (32 bits) | Equipos antiguos o de campo | Compilación y `.zip` preparados; **límite de 128 MiB**; pendiente CI |
| Windows ARM64 | Portátiles Windows on ARM | Compilación nativa preparada; pendiente CI |
| macOS universal | Apple Silicon e Intel | `.app` universal con `lipo`; pendiente CI |

**Windows de 32 bits:** el lector mantiene el archivo completo en memoria y lo indexa. En un proceso de 32 bits el espacio de direcciones no permite sostener con seguridad los 512 MiB del límite de 64 bits, así que la compilación x86 admite **128 MiB**. Los archivos mayores se rechazan con un error explícito y deben abrirse con la versión de 64 bits. Soportar 512 MiB en 32 bits exigiría leer por fragmentos o con `mmap`, un refactor que no forma parte de esta entrega.

## Matriz de CI

El flujo [`.github/workflows/construir.yml`](../.github/workflows/construir.yml) se activa al subir una etiqueta `v*` o a mano desde **Actions**.

| Runner | Target | Artefacto |
| --- | --- | --- |
| `ubuntu-22.04` | `x86_64-unknown-linux-gnu` | `tar.gz` + `.deb` + SBOM + captura Xvfb |
| `ubuntu-22.04-arm` | `aarch64-unknown-linux-gnu` | `tar.gz` + `.deb` + SBOM + captura Xvfb |
| `windows-2022` | `x86_64-pc-windows-msvc` | `.zip` |
| `windows-2022` | `i686-pc-windows-msvc` | `.zip` (límite 128 MiB) |
| `windows-11-arm` | `aarch64-pc-windows-msvc` | `.zip` |
| `macos-15` | `aarch64-apple-darwin` | binario para el `.app` universal |
| `macos-15-intel` | `x86_64-apple-darwin` | binario para el `.app` universal |

Un trabajo adicional (`macos-universal`) descarga los dos binarios macOS, los combina con `lipo` y genera el `.app` universal. Los paquetes se suben como artefactos de Actions con retención de 14 días. **No se publican GitHub Releases**: la licencia sigue pendiente y los paquetes son de uso interno.

La ejecución [48230045412](https://github.com/Danie041006/visualizador-de-archivos-pozos/actions/runs/48230045412), sobre el commit `cc84684` y el tag `v0.1.0-ci3`, terminó con **8/8 trabajos en verde**.

Cada trabajo:

1. instala Rust 1.95 y el target correspondiente;
2. usa el fixture CC0 del IODP versionado en `archivos_dlis/iodp-exp390-u1557d/`;
3. compila y ejecuta las pruebas sin interfaz;
4. ejecuta las pruebas unitarias del binario de escritorio;
5. ejecuta las 3 pruebas espectrales `--ignored` contra el DLIS de IODP;
6. en Linux, comprueba GLIBC ≤ 2.35, empaqueta, genera el SBOM y abre la ventana con Xvfb;
7. en Windows, genera y verifica el `.zip`;
8. en macOS, sube el binario para el `.app` universal.

En cada objetivo del CI pasan **74 pruebas** y quedan **9 ignoradas** (las que necesitan el DLIS original del semillero): **83 pruebas en total**. Si el original está en la raíz o en `archivos_dlis/`, las 9 se ejecutan con `--ignored` y el total local es **83/83**.

## Construir en cada sistema

### Linux (Debian 12 / Ubuntu 22.04 o superior)

```sh
sudo apt-get install -y \
  libxkbcommon-dev libxkbcommon-x11-dev libx11-dev libxi-dev \
  libxcursor-dev libxrandr-dev libxinerama-dev libxcb1-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libgl1-mesa-dev libegl1-mesa-dev libwayland-dev
cargo build --release --locked
./target/release/visor-dlis
```

Para ejecutar el binario ya compilado hacen falta las bibliotecas de ejecución: `libxkbcommon-x11-0`, `libxcb-xkb1`, `libegl1` y `libegl-mesa0` (nombres de Debian/Ubuntu). En Arch Linux, los equivalentes son `libxkbcommon`, `libxcb`, `mesa` y `wayland`.

El CI compila en Ubuntu 22.04 para no exigir una GLIBC más nueva que **2.35**; `scripts/verificar-glibc.sh` lo comprueba. Debian 12 usa GLIBC 2.36 y Ubuntu 22.04 usa 2.35, así que ambos quedan cubiertos.

### Windows

Instala Rust con el toolchain MSVC y Visual Studio Build Tools (C++). Desde PowerShell:

```powershell
cargo build --release --locked
.\target\release\visor-dlis.exe
```

Para las otras arquitecturas:

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --locked --target i686-pc-windows-msvc
cargo build --release --locked --target aarch64-pc-windows-msvc
```

- **x86 (32 bits):** límite de 128 MiB.
- **x86_64:** límite de 512 MiB.
- **ARM64:** nativo en Windows 11 ARM64.

El `.exe` usa la CRT de Visual Studio; si se distribuye a un equipo sin el redistribuible, instálalo. Todavía no hay instalador ni firma de código.

### macOS

Instala las Command Line Tools de Xcode y Rust:

```sh
xcode-select --install
cargo build --release --locked
./target/release/visor-dlis
```

El paquete universal se construye con los binarios `aarch64-apple-darwin` y `x86_64-apple-darwin` y `lipo`. La app no está firmada con un certificado de Apple ni notarizada; solo lleva una firma ad-hoc para uso interno. Gatekeeper puede bloquear la primera apertura: clic derecho → **Abrir**, o `xattr -d com.apple.quarantine`.

## Paquetes

### Linux: `tar.gz`

```sh
BINARIO=target/release/visor-dlis ARCH=aarch64 \
  scripts/empaquetar-linux.sh /tmp/entrega
scripts/verificar-paquete.sh /tmp/entrega/visor-dlis-0.1.0-linux-aarch64.tar.gz
```

El paquete contiene el binario, README, LEEME, NOTA-LICENCIA, SHA256SUMS y documentos seleccionados. No incluye el corpus, `target/` ni `.git/`. El script detecta la arquitectura con `uname -m` o acepta `ARCH`; `BINARIO` permite reutilizar una compilación del CI.

### Linux: `.deb`

```sh
BINARIO=target/release/visor-dlis scripts/empaquetar-deb.sh /tmp/entrega
sudo dpkg -i /tmp/entrega/visor-dlis_0.1.0_arm64.deb
```

Instala `visor-dlis` en `/usr/bin`, una entrada de escritorio, un icono SVG, la asociación `application/x-dlis` y la documentación. Declara las dependencias gráficas y recomienda `libgl1-mesa-dri`. El script verifica el paquete con `dpkg-deb -I/-c` y comprueba el ELF extraído.

### Windows: `.zip`

```powershell
./scripts/empaquetar-windows.ps1 `
  -Binario target/x86_64-pc-windows-msvc/release/visor-dlis.exe `
  -Arch x86_64 `
  -Salida C:\entrega
```

El ZIP contiene `visor-dlis.exe`, README, LEEME, NOTA-LICENCIA, documentos seleccionados y `SHA256SUMS`. El script lo expande y vuelve a comprobar cada hash.

### macOS: `.app` universal

```sh
scripts/empaquetar-macos.sh \
  target/aarch64-apple-darwin/release/visor-dlis \
  target/x86_64-apple-darwin/release/visor-dlis \
  /tmp/entrega
```

Genera `visor-dlis-0.1.0-macos-universal.zip` con `Visor DLIS.app` (arm64 + x86_64), `Info.plist`, documentos y LEEME. El script comprueba `lipo -info`, `plutil -lint`, `unzip -t` y el SHA-256 externo.

## Prueba de arranque en CI

En Linux, el flujo abre la app con el DLIS de IODP bajo `xvfb-run`:

```sh
LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe \
  xvfb-run -a -s "-screen 0 1280x800x24 +extension GLX +render" \
  sh -c 'target/.../visor-dlis archivos_dlis/iodp-exp390-u1557d/390-U1557D_TripleCombo_011PUP.DLIS & ...'
```

Si el proceso sigue vivo tras 8 segundos, la prueba pasa; se guarda una captura `visor.png` y el log como artefactos. Esto cubre el arranque de la interfaz, pero no sustituye una prueba manual en una máquina limpia.

## Verificación

- **Linux:** `scripts/verificar-paquete.sh` valida el `tar.gz`; `scripts/verificar-glibc.sh` comprueba GLIBC y bibliotecas; el `.deb` se verifica dentro de su script.
- **Windows:** `empaquetar-windows.ps1` expande el ZIP y comprueba `SHA256SUMS`.
- **macOS:** `empaquetar-macos.sh` valida `lipo`, `Info.plist`, el ZIP y el checksum.
- **Checksums:** cada paquete lleva su `.sha256` externo; el `tar.gz` y el `.deb` incluyen además checksums internos cuando corresponde.

## Limitaciones de esta entrega

- **Paquetes sin probar en máquina limpia.** El CI genera y verifica los paquetes, pero no los instala ni arranca en sistemas limpios.
- **No probado en una máquina limpia.** El arranque local se comprobó con el runtime gráfico del proyecto, no en un sistema sin dependencias.
- **Windows y macOS sin ventana probada.** La matriz compila y ejecuta pruebas, pero no abre la interfaz en esos runners. Linux sí abre Xvfb.
- **Windows 32 bits limitado a 128 MiB.** Los archivos Volve grandes requieren 64 bits.
- **macOS sin firma ni notarización.** Gatekeeper puede advertir; no hay `.dmg` ni instalador.
- **Sin instalador ni firma en Windows.** No hay `.msi` ni asociación de `.dlis` instalada.
- **Licencia pendiente.** No hay `LICENSE`; los paquetes son de uso interno y no se publican Releases.
- **Artefactos en repo público.** Aunque no se creen Releases, los artefactos de Actions de un repositorio público pueden descargarse; para uso estrictamente interno, valora volver el repositorio a privado.
- **SBOM no embebido.** El ELF no tiene `.dep-v0`; el SBOM se publica aparte.
- **Sin build reproducible byte a byte.**
- **Dependencias gráficas externas.** Los paquetes Linux no incluyen X11, Wayland ni EGL.
- **Corpus excluido.** Los DLIS de Volve tienen condiciones de Equinor y el original del semillero no tiene derechos de redistribución confirmados.

## Prueba mínima antes de presentar

1. Compilar o descomprimir el paquete en el sistema de la presentación, no solo en este.
2. Abrir el DLIS original y llegar a la fila 326.
3. Abrir un archivo con eje `TIME` y comprobar que el eje dice **Tiempo**.
4. Probar una ventana de 810 × 610 y una resolución de proyector.
5. Verificar una ficha y comprobar que una ficha alterada se rechaza.
6. En Windows x86, comprobar el rechazo de un archivo >128 MiB y la apertura del IODP.
7. Anotar la versión de Rust, el sistema y la arquitectura en la hoja de entrega.
