# Rendimiento con archivos DLIS grandes

## Corpus y alcance

H09 incluye los archivos previstos de Volve (288 MB) y Utah (85 MB). El lector rechaza el Volve de 288 MB por falta de un grupo con curvas escalares compatibles. También se midió el rechazo del Volve de 104 MB y la apertura del archivo más grande que sí abre en el corpus (Volve, 244 MB). El [inventario del corpus](../archivos_dlis/README.md#qué-hay) registra un solo DLIS de IODP, de **11.532.972 bytes**; se midió ese archivo y queda pendiente el escenario IODP de 60 MB. Los casos se leen en su ubicación original; sus huellas están en el [manifiesto del corpus](../archivos_dlis/_procedencia/SHA256SUMS).

`auditar_corpus censo` mide `open_dlis`: lectura, análisis RP66, creación del índice y SHA-256. El catálogo se imprime después del cronómetro interno. `medir` requiere la huella del original del semillero; su fase de recorrido visita **3.392.616 valores** (seis pasadas por cuatro curvas) y la fase siguiente hace **80 búsquedas exactas** del caso `COMCEN.008 / GR`. El recorrido mide acceso y decodificación de valores; la construcción de bandas, el frame gráfico y el crossplot quedan fuera.

## H09 e I06. Resultados frente a los presupuestos

Medición del 7 de diciembre de 2026, Linux aarch64 (WSL2 6.6.87.2) sobre Qualcomm Oryon, Rust 1.95.0, `--release --locked --no-default-features`. Se usó GNU `time` del paquete Debian `time=1.9-0.2+b1`, extraído en `/tmp/opencode` porque faltaba `/usr/bin/time`. Se repitió la tanda completa al detectar otro `cargo test` al final de la primera. La tabla corresponde a la segunda tanda, con siete intentos por caso y sin otras pruebas del proyecto visibles al inicio y al final. No hubo fallos de página mayores.

Cada celda con tres cifras muestra **mínimo / mediana / máximo**. El tiempo externo y el CPU de cada proceso se muestran a la resolución de GNU `time` (10 ms; `0` indica menos de 10 ms). El RSS pico es el del proceso entero.

| Escenario (bytes) | Apertura interna (ms) | Tiempo externo (ms) | CPU usuario (ms) | CPU sistema (ms) | RSS pico (MiB) | RSS máx. / archivo |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Volve A, 288.142.178 — rechazo | — | 340 / 380 / 520 | 10 / 10 / 20 | 320 / 360 / 490 | 276,5 / 276,5 / 276,5 | 1,006× |
| Volve B, 104.169.108 — rechazo | — | 110 / 130 / 210 | 0 / 0 / 0 | 100 / 120 / 200 | 101,1 / 101,1 / 101,1 | 1,018× |
| Volve producción, 244.194.384 | 1.440,0 / 1.618,2 / 1.756,5 | 1.470 / 1.650 / 1.790 | 1.210 / 1.310 / 1.480 | 250 / 280 / 330 | 242,9 / 243,0 / 243,0 | 1,043× |
| Utah, 84.955.956 | 504,1 / 545,9 / 675,9 | 510 / 570 / 690 | 420 / 440 / 580 | 80 / 100 / 120 | 84,6 / 84,6 / 84,6 | 1,044× |
| IODP, 11.532.972 | 70,0 / 93,6 / 143,7 | 70 / 90 / 150 | 50 / 60 / 90 | 10 / 20 / 20 | 13,9 / 13,9 / 13,9 | 1,262× |
| Original, 34.497.862 — `medir` completo | 307,0 / 362,0 / 461,6 | 380 / 420 / 530 | 300 / 350 / 430 | 40 / 60 / 100 | 44,4 / 44,5 / 44,5 | 1,353× |

El Volve de producción abrió con **2 grupos y 182.191 filas**, Utah con **1 y 28.597**, e IODP con **5 y 8.369**. Sus huellas calculadas coincidieron con las del inventario. Los Volve A y B devolvieron `Sin grupos graficables` (primer grupo diagnosticado: `0_304800B1` y `0_152400B0`, respectivamente). Su tiempo externo mide el rechazo; el lector sale antes del SHA-256 final.

- **Apertura con caché caliente:** IODP quedó por debajo de 150 ms (referencia de 10 MB); Utah, por debajo de 1,5 s (100 MB); Volve de producción, por debajo de 5 s (300 MB). Se aplicaron esos presupuestos al máximo interno de cada caso cercano. Todavía no se ha demostrado una apertura completa de 288 MB ni la de IODP de 60 MB.
- **Memoria:** el mayor pico fue **1,353×** el archivo, por debajo del límite **2×** incluso en `medir`. En estas corridas el RSS total también estuvo por debajo de 1,5×; eso acota la memoria residente de la copia y el índice, pero no mide por separado sus asignaciones.
- **Recorrido y búsqueda (`medir`):** el recorrido dio **38,0 / 40,0 / 45,2 ms**. Es una referencia para el presupuesto de perfil de 100 ms. Las 80 búsquedas dieron **10,3 / 10,8 / 22,2 ms**: 6 de 7 tandas cumplieron los 20 ms; la comprobación con el máximo falla.

I06 queda parcial: faltan medidas de construcción de perfil completo, frame de UI y crossplot de 100.000 puntos. En la primera tanda el máximo de IODP subió a 234,0 ms y el de búsqueda a 27,7 ms; los umbrales de latencia necesitan un entorno de prueba representativo antes de usarse como puerta de CI.

## Protocolo reproducible

Desde la raíz del proyecto, en Bash. Si se usa el Rust local de esta sesión, exportar `CARGO_HOME=/tmp/opencode/semillero-rust-Lo4lN5/cargo`, `RUSTUP_HOME=/tmp/opencode/semillero-rust-Lo4lN5/rustup` y añadir `$CARGO_HOME/bin` a `PATH`. La compilación queda en un directorio temporal propio. GNU `time` debe ser un ejecutable externo; `TIME_BIN` permite usar uno extraído en un directorio temporal.

```bash
set -euo pipefail
export LC_ALL=C
work=${WORK_DIR:-$(mktemp -d /tmp/opencode/semillero-rendimiento.XXXXXX)}
cargo build --release --locked --no-default-features --example auditar_corpus \
  --jobs 1 --target-dir "$work/target"
bin="$work/target/release/examples/auditar_corpus"
time_bin=${TIME_BIN:-/usr/bin/time}
volve_a='archivos_dlis/volve/Well_logs_pr_WELL/15_9-F-1 A/02.LWD_EWL/WL_RAW_AAC_MWD_2.DLIS'
volve_b='archivos_dlis/volve/Well_logs_pr_WELL/15_9-F-1 B/02.LWD_EWL/WL_RAW_AAC_MWD_2.DLIS'
volve_prod='archivos_dlis/volve/Well_logs_pr_WELL/15_9-F-11 B/10.PRODUCTION LOGS/RAW/WL_RAW_PROD_CAL-CCL-ELEM-FLOW-GR_2015-10-27_16.DLIS'
utah='archivos_dlis/utah-forge-58-32/58-32_FMI_DLIS_XML_2/University_of_Utah_MU_ESW1_FMI_HD_7440_7550ft_Run2.dlis'
iodp='archivos_dlis/iodp-exp390-u1557d/390-U1557D_TripleCombo_011PUP.DLIS'
original='archivos_dlis/1API_0001__PR_1API_0001__PR.dlis'

run() {
  local id=$1 mode=$2 file=$3 expected=$4 stem
  stem="$work/$id.$round"
  if (( round == 0 )); then
    "$bin" "$mode" "$file" > "$stem.log"
  else
    "$time_bin" -f '%e\t%U\t%S\t%M\t%F' -o "$stem.time" \
      "$bin" "$mode" "$file" > "$stem.log"
  fi
  # El modo censo también puede salir con código 0 al imprimir ERR.
  grep -q "^${expected}"$'\t' "$stem.log"
}

for round in {0..7}; do
  run volve-a censo "$volve_a" ERR
  run volve-b censo "$volve_b" ERR
  run volve-prod censo "$volve_prod" OK
  run utah censo "$utah" OK
  run iodp censo "$iodp" OK
  run original medir "$original" MEDIR
done
printf 'Resultados: %s\n' "$work"
```

La ronda `0` calienta la caché de páginas y se descarta. Cada intento medido tiene su propio proceso y los intentos son secuenciales. Hacer la tanda cuando hayan terminado las demás pruebas. No se vacía la caché del sistema. El archivo `.time` da tiempo transcurrido, CPU de usuario, CPU de sistema (segundos), RSS pico (KiB) y fallos de página mayores; el `.log` da el tiempo interno de apertura (campo 6 de `OK`, o campo 2 de `MEDIR`) y, para el original, recorrido y búsqueda (campos 3 y 4 de `MEDIR`). Los tiempos internos están en µs.

Comprobación manual reproducible de los umbrales medidos de I06, desde el mismo Bash. Si también se ejecutará `perf`, hacer primero el perfilado de la sección siguiente: esta comprobación da código `1` si algún máximo alcanza o supera su límite.

```bash
python3 - "$work" "$original" <<'PY'
import sys
from pathlib import Path

work, original = map(Path, sys.argv[1:])
opening_limits = {"volve-prod": 5_000_000, "utah": 1_500_000, "iodp": 150_000}
checks = []
for case in ("volve-a", "volve-b", "volve-prod", "utah", "iodp", "original"):
    logs = [(work / f"{case}.{i}.log").read_text().split("\t") for i in range(1, 8)]
    rss = [int((work / f"{case}.{i}.time").read_text().split("\t")[3])
           for i in range(1, 8)]
    file = original if case == "original" else Path(logs[0][1])
    checks.append((f"{case}: RSS pico (B)", max(rss) * 1024, 2 * file.stat().st_size))
    if case in opening_limits:
        checks.append((f"{case}: apertura (µs)", max(int(row[5]) for row in logs),
                       opening_limits[case]))
    if case == "original":
        checks.append(("80 búsquedas (µs)", max(int(row[3]) for row in logs), 20_000))

for name, maximum, limit in checks:
    result = "OK" if maximum < limit else "NO CUMPLE"
    print(f"{result}: {name}: máximo {maximum}, límite estricto {limit}")
sys.exit(any(maximum >= limit for _, maximum, limit in checks))
PY
```

## H02. Perfil de CPU con `perf`

`perf` fue viable en WSL2. Se usó el binario del paquete Debian `linux-perf=6.12.117-1` y sus bibliotecas, descargados con `apt-get download` y extraídos con `dpkg-deb -x` en un temporal, sin instalación en el sistema. Se muestreó `cycles:u` a 250 Hz en una tanda separada, con siete procesos secuenciales por archivo y cero muestras perdidas en los informes. Los porcentajes son ciclos de **usuario** atribuidos al símbolo; el trabajo del kernel al leer no aparece en ellos.

| Caso | Muestras capturadas | Tres primeros símbolos por ciclos de usuario |
| --- | ---: | --- |
| Volve producción, 244 MB | 2.343 | `sha2::sha256::compress256` 97,49 %; `DlisFile::parse` 0,70 %; `Records::next` 0,18 % |
| Utah, 85 MB | 900 | `sha2::sha256::compress256` 99,13 %; `DlisFile::parse` 0,11 %; `Records::next` 0,10 % |
| IODP, 11,5 MB | 211 | `sha2::sha256::compress256` 99,18 %; `Cursor::object_name` 0,19 %; `Cursor::take` 0,14 % |

El **SHA-256 domina el CPU de usuario** cuando el archivo abre; con `sha2` 0.10.9 y las features de esta compilación, aarch64 usa su implementación en software. El análisis RP66 y la iteración de registros aparecen detrás con porcentajes pequeños: su posición relativa varió entre capturas. En el rechazo del Volve de 288 MB (150 muestras) no apareció SHA-256; predominaron direcciones sin nombre en `libc.so.6` y el tiempo externo se concentró en CPU de sistema.

En el mismo Bash del protocolo, usar `PERF_BIN` y `LD_LIBRARY_PATH` si `perf` fue extraído en un temporal:

```bash
perf_bin=${PERF_BIN:-perf}
profile() {
  local stem="$work/$1" file=$2
  "$perf_bin" record --no-buildid-cache -e cycles:u -F 250 -o "$stem.data" -- \
    bash -c 'set -e; for i in {1..7}; do "$1" censo "$2"; done' _ "$bin" "$file" \
    > "$stem.perf.log"
  "$perf_bin" report --stdio --no-children --comms auditar_corpus --sort=symbol,dso \
    -i "$stem.data"
}
profile volve-prod "$volve_prod"
profile utah "$utah"
profile iodp "$iodp"
profile volve-a "$volve_a"
```

## H04. ¿Un `mmap` de solo lectura conserva la instantánea?

**No, si se mapea directamente el archivo de origen.** [`open_dlis`](../src/dlis.rs#L27-L52) guarda el contenido en un `Vec<u8>` propio. El lector indexa ese búfer, calcula su SHA-256 y obtiene después los bytes de evidencia de la misma copia ([`DlisFile`](../src/dlis.rs#L557-L565), [huella y evidencia](../src/dlis.rs#L643-L728)). Después de cargar, el catálogo, los valores y los intervalos físicos corresponden a esos mismos bytes hasta cerrar la sesión. La lectura inicial no es una captura atómica del archivo si otro proceso lo escribe mientras se copia.

En Linux, `PROT_READ` impide que este visor escriba en el mapa; `MAP_PRIVATE` tampoco congela las escrituras ajenas al archivo subyacente. En un control con un archivo temporal de tres bytes mapeado con `prot=PROT_READ, flags=MAP_PRIVATE`, el byte en offset `1` empezó en `B`. Tras escribir `X` en ese mismo inodo con `pwrite`, el mapa devolvió `X` y la copia en memoria siguió devolviendo `B`. Al reemplazar el nombre con otro archivo cuyo byte era `Q`, el mapa siguió devolviendo `X`: continúa ligado al inodo abierto. Truncar ese inodo puede provocar `SIGBUS` al acceder a una página que queda fuera del nuevo final. Volver a comprobar tamaño, fecha o hash deja una ventana entre comprobación y lectura.

Mapear desde el inicio del archivo permitiría conservar los offsets y los intervalos partidos **si los bytes subyacentes fueran inmutables durante toda la sesión**. Un respaldo privado e inmutable podría dar esa garantía; habría que medir el coste de crearlo y cotejar SHA-256, valores, offsets y bytes, incluidos intervalos partidos. `mmap` podría reducir memoria anónima y dejar que el SO reclame páginas limpias, pero el SHA-256 de apertura toca todo el archivo y las páginas mapeadas que estén residentes también cuentan en RSS. **No hay un ahorro de RSS medido con `mmap`**: se mantiene la copia actual y H04 queda sin validar en su criterio de reducción de memoria.
