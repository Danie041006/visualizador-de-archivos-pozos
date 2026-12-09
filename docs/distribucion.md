# Distribución multiplataforma

**Estado real (9 dic 2026): los cuatro objetivos compilan y pasan pruebas en GitHub Actions.** Linux x86_64, Windows x86_64, macOS ARM64 y macOS Intel ejecutaron 70 pruebas y 12 ignoradas cada uno, sin fallos (run 48204499862). Solo Linux ARM64 se arrancó en este equipo; **ninguna interfaz se abrió desde el CI** y **ninguna compilación se probó en una máquina limpia**. Windows y macOS tienen binario crudo verificado, pero no paquete `.zip` ni prueba de ventana. Este documento evita prometer binarios que no se han ejecutado.

## Decisión: 64 bits, cuatro objetivos

| Objetivo | Para quién | Estado |
| --- | --- | --- |
| Linux x86_64 | Equipos de escritorio y servidores usuales; WSLg | **Compilado, probado y empaquetado en CI**; falta arranque en máquina limpia |
| Linux ARM64 | Este equipo de desarrollo y portátiles ARM | **Compilado, empaquetado y arrancado aquí**; falta máquina limpia |
| Windows x86_64 | Equipo de presentación probable | **Compilado y probado en CI**; binario crudo, sin ventana ni máquina limpia |
| macOS ARM64 | Mac con Apple Silicon | **Compilado y probado en CI**; binario crudo, sin ventana ni máquina limpia |
| macOS x86_64 | Mac Intel | **Compilado y probado en CI**; binario crudo, sin ventana ni máquina limpia |

**No se intenta 32 bits.** El lector acepta archivos de hasta 512 MiB y los mantiene en memoria; en un proceso de 32 bits el espacio de direcciones y las dependencias gráficas convierten eso en una fuente de fallos. Si algún día se necesita, la decisión sería leer por fragmentos con `mmap`, no compilar a 32 bits sin más.

Tampoco se cross-compila la interfaz desde ARM. `eframe`/`glow` enlaza X11, Wayland, EGL o las API nativas de Windows/macOS; el camino fiable es compilar en cada sistema o dejar que GitHub Actions lo haga en su propio runner.

## Construir en cada sistema

### Linux (Debian/Ubuntu)

```sh
sudo apt-get install -y \
  libxkbcommon-dev libxkbcommon-x11-dev libx11-dev libxi-dev \
  libxcursor-dev libxrandr-dev libxinerama-dev libxcb1-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libgl1-mesa-dev libegl1-mesa-dev libwayland-dev
cargo build --release --locked
./target/release/visor-dlis
```

Para ejecutar el binario ya compilado en otra máquina hacen falta las bibliotecas de ejecución: `libxkbcommon-x11-0`, `libxcb-xkb1`, `libegl1` y `libegl-mesa0` (nombres de Debian/Ubuntu). En Arch Linux, los paquetes equivalentes son `libxkbcommon`, `libxcb`, `mesa` y `wayland`; el binario no depende de `apt` ni de `pacman`, solo de esas bibliotecas.

### Windows

Instala Rust con el toolchain MSVC y Visual Studio Build Tools (C++). Desde PowerShell:

```powershell
cargo build --release --locked
.\target\release\visor-dlis.exe
```

El `.exe` usa la CRT de Visual Studio. En un Windows 10/11 actualizado suele estar disponible; si se distribuye a un equipo antiguo, hay que probarlo allí. Todavía no hay instalador, paquete ni firma de código.

### macOS

Instala las Command Line Tools de Xcode y Rust:

```sh
xcode-select --install
cargo build --release --locked
./target/release/visor-dlis
```

El binario no está firmado ni notarizado. Gatekeeper puede bloquear la primera apertura; para una prueba interna se puede abrir con clic derecho → **Abrir**, o retirar la cuarentena con `xattr -d com.apple.quarantine`. Para distribuirlo públicamente harían falta firma y notarización. Tampoco hay todavía un `.zip` de macOS: solo el binario crudo del CI.

## Paquete Linux

El paquete se crea con:

```sh
scripts/empaquetar-linux.sh
```

Por defecto escribe en `dist/`; también se puede indicar otro directorio:

```sh
scripts/empaquetar-linux.sh /tmp/entrega
```

El script:

1. compila con `cargo build --release --locked --bin visor-dlis`;
2. comprueba que `target/release/visor-dlis` tenga la firma ELF y sea ejecutable;
3. prepara un `tar.gz` sin el corpus, `target/` ni `.git/`;
4. genera `SHA256SUMS` dentro del paquete y el `.sha256` externo del `tar.gz`;
5. verifica que el archivo contiene exactamente los documentos preparados y vuelve a comprobar que el binario extraído es ELF y ejecutable.

**No sobrescribe.** Si el `tar.gz` o su `.sha256` ya existen, termina con error. Para repetir el empaquetado hay que usar otro directorio o retirar el paquete anterior a mano.

Con `PROBAR_ARRANQUE=1` intenta abrir la ventana durante 8 segundos. En CI y en cualquier equipo sin `DISPLAY`/`WAYLAND_DISPLAY` esa prueba se omite: el paquete solo se valida como ELF. La verificación normal nunca abre X11.

### Contenido

Para la versión `0.1.0` y ARM64, el paquete se llama `visor-dlis-0.1.0-linux-aarch64.tar.gz` y contiene:

```text
visor-dlis-0.1.0-linux-aarch64/
  visor-dlis
  README.md
  LEEME.txt
  NOTA-LICENCIA.txt
  SHA256SUMS
  docs/distribucion.md
  docs/sbom.md
  docs/memo-seguridad.md
  docs/glosario.md
```

`NOTA-LICENCIA.txt` no es una licencia: recuerda que el proyecto no ha elegido una y que no se concede permiso de redistribución. El corpus DLIS no se incluye; tampoco las capturas enlazadas desde el README. Los documentos seleccionados cubren distribución, SBOM, seguridad y glosario; las bitácoras con detalles de archivos concretos del corpus se quedan fuera del paquete.

El CI generó además `visor-dlis-0.1.0-linux-x86_64.tar.gz` (5.858.238 bytes, SHA-256 `0a324d00f4e57a99e9bd4a797b14c06e394947f37deead6d8d9e08b21151747a`) con los mismos 9 archivos y el binario `dc63758d30931d466d023a3819bd1c3a5d7e7bce06669ff702461c812f10375c` (15.889.248 bytes). `scripts/verificar-paquete.sh` lo aceptó como ELF64 x86-64; no se arrancó.

### Verificación

```sh
scripts/verificar-paquete.sh dist/visor-dlis-0.1.0-linux-aarch64.tar.gz
```

El verificador comprueba:

- que `gzip` y `tar` puedan leer el archivo;
- que el SHA-256 externo `.sha256` coincida;
- que `SHA256SUMS` cubra exactamente los archivos del paquete;
- que no haya `.dlis`, `archivos_dlis`, `target/`, `.git/`, rutas absolutas ni enlaces simbólicos;
- que el binario tenga permiso de ejecución y sea un ELF64 ejecutable o PIE;
- que estén el README, el LEEME, la nota de licencia y los documentos seleccionados.

Tampoco ejecuta el binario: no necesita X11 ni Wayland.

### Checksums

Dentro del paquete:

```sh
sha256sum -c SHA256SUMS
```

Fuera del paquete:

```sh
sha256sum -c visor-dlis-0.1.0-linux-aarch64.tar.gz.sha256
```

El hash exacto cambia con cada compilación y con cada edición de los documentos incluidos. **No se afirma que el binario sea reproducible byte a byte.**

## Integración continua

El flujo [`.github/workflows/construir.yml`](../.github/workflows/construir.yml) compila y ejecuta las pruebas sin interfaz en Linux x86_64, Windows x86_64, macOS ARM64 y macOS x86_64. Se activa al subir una etiqueta `v*` o a mano desde **Actions**.

En Linux, además:

- ejecuta `scripts/empaquetar-linux.sh` y `scripts/verificar-paquete.sh`;
- genera el SBOM del árbol fuente con `scripts/sbom.sh`;
- sube el `tar.gz`, su `.sha256` y el SBOM como artefactos.

En Windows y macOS se sube el binario crudo con su checksum; sus paquetes `.zip` siguen pendientes. Ningún paso del flujo abre la interfaz gráfica, así que no requiere X11.

### Última ejecución: 9 de diciembre de 2026

Se lanzó a mano (`workflow_dispatch`) sobre el commit `357f196` (interfaz renovada), en el repositorio privado [visualizador-de-archivos-pozos](https://github.com/Danie041006/visualizador-de-archivos-pozos):

```text
https://github.com/Danie041006/visualizador-de-archivos-pozos/actions/runs/48204499862
```

Los cuatro trabajos terminaron en verde en 9 min 41 s:

| Trabajo | Resultado | Pruebas |
| --- | --- | --- |
| Linux x86_64 | success | 70 pasan, 12 ignoradas |
| Windows x86_64 | success | 70 pasan, 12 ignoradas |
| macOS ARM64 | success | 70 pasan, 12 ignoradas |
| macOS Intel | success | 70 pasan, 12 ignoradas |

Las 12 ignoradas son las que necesitan el corpus DLIS, que no está en el repositorio. Los artefactos se descargaron y sus checksums se verificaron:

| Artefacto | Tamaño | SHA-256 / formato |
| --- | --- | --- |
| `visor-dlis-0.1.0-linux-x86_64.tar.gz` | 5.858.238 B | `0a324d00…747a` |
| binario Linux x86_64 | 15.889.248 B | `dc63758d…375c`, ELF64 x86-64 |
| `visor-dlis-windows-x86_64.exe` | 9.229.824 B | `beb1dd0d…a9a9`, PE32+ x86-64 GUI |
| `visor-dlis-macos-arm64` | 9.695.472 B | `43a2e9b3…f7bc`, Mach-O arm64 |
| `visor-dlis-macos-x86_64` | 10.540.724 B | `0c8500bc…0e45`, Mach-O x86_64 |
| `visor-dlis-sbom.txt` | 41.099 B | `5894d90b…c8a`, 327 paquetes |

`scripts/verificar-paquete.sh` aceptó el tar.gz de Linux x86_64 y confirmó que no contiene DLIS, corpus, `target/` ni `.git/`. El SBOM declara `binario_sha256=dc63758d30931d466d023a3819bd1c3a5d7e7bce06669ff702461c812f10375c` y `.dep-v0` ausente.

GitHub emitió un aviso de deprecación de Node.js 20 para `actions/checkout@v4` y `actions/upload-artifact@v4`: los ejecutó forzados en Node.js 24 y los trabajos pasaron. Conviene actualizar esas acciones antes de que se retire el soporte.

La ejecución anterior (run 47910427306, commit `129e38d`) validó la base antes del cambio de interfaz. Una ejecución verde no sustituye abrir la ventana en cada sistema ni probar en una máquina limpia.

## Prueba mínima antes de presentar

1. Compilar o descomprimir el paquete en el sistema de la presentación, no solo en este.
2. Abrir el DLIS original y llegar a la fila 326.
3. Abrir un archivo con eje `TIME` y comprobar que el eje dice **Tiempo**.
4. Probar una ventana de 810 × 610 y una resolución de proyector.
5. Verificar una ficha y comprobar que una ficha alterada se rechaza.
6. Anotar la versión de Rust, el sistema y la arquitectura en la hoja de entrega.

## Limitaciones de esta entrega

- **No probado en una máquina limpia.** El arranque local se comprobó con el runtime gráfico del proyecto, no en un sistema sin dependencias.
- **Windows y macOS sin ventana probada.** Los cuatro objetivos compilan y pasan pruebas en CI, pero no hay paquete `.zip`/`.dmg` ni prueba de la interfaz en una máquina limpia.
- **Licencia pendiente.** No hay archivo `LICENSE`; el paquete incluye `NOTA-LICENCIA.txt` y no concede derechos de redistribución.
- **SBOM no embebido.** El ELF no tiene `.dep-v0`; el SBOM es del árbol fuente y se publica aparte del binario.
- **Sin build reproducible byte a byte.** Los hashes identifican esta compilación, no garantizan reconstruirla.
- **Sin instalador ni firma de código.** No hay `.deb`, `.msi`, `.dmg`, `.app` firmada ni asociación de `.dlis`.
- **Dependencias gráficas externas.** El paquete no incluye las bibliotecas de X11, Wayland o EGL.
- **Corpus excluido.** Los DLIS de Volve tienen condiciones de Equinor y el original del semillero no tiene derechos de redistribución confirmados; el paquete no debe incluirlos.
