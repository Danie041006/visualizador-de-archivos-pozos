# Memo de seguridad — Corte Vsh y pasaportes verificables

**Fecha:** 2026-12-07  
**Alcance:** evaluación técnica del lector DLIS, la verificación de fichas/pasaportes, la exportación CSV de curva original, Vsh y φD, el cotejo por lote, el gestor de configuraciones en memoria, el QC por curva, la ficha de unidad y las escalas de pista en `/home/daniel-castellanos/semillero`.

## 1. Superficie de entrada no confiable

1. **Archivos DLIS (`src/rp66.rs`, `src/dlis.rs`):**
   - El archivo se abre estrictamente en solo lectura (`File::open`) con un límite superior de **512 MiB** (`MAX_FILE_BYTES`) y un máximo de **8.000.000** de filas indexadas (`MAX_INDEXED_ROWS`).
   - El cursor (`Cursor::take`) valida longitudes antes de leer y devuelve `ReadResult` (`Result<T, String>`). No hay `unsafe`; los `unwrap()` que existen operan sobre invariantes internas ya validadas (por ejemplo, `try_into` de anchos fijos y `parts.last()` tras la inicialización de segmentos), no sobre datos del usuario.
   - Los registros explícitos privados con bandera de cifrado se omiten y se contabilizan sin intentar descifrarlos ni ejecutar contenido.
   - Cadenas de texto del DLIS (mnemónicos, unidades, descripciones) se muestran como datos en pantalla o en fichas; no se interpretan como comandos ni rutas de sistema.

2. **Fichas y pasaportes pegados en «Verificar ficha» (`src/verification.rs`):**
   - El texto del portapapeles se acota a **1 MiB** (`MAX_CARD_BYTES`).
   - Para `Pasaporte de cálculo Vsh`, el parser exige orden y etiquetas exactas, valida la huella SHA-256 (64 caracteres hexadecimales), verifica que el canal pertenezca a una familia GR compatible con unidad `gAPI` o `API`, comprueba fila, `FRAMENO`, representación, offsets y bytes contra el DLIS abierto, exige `GRmax > GRmin` en `0..=1000`, valida el estado explícito de `Recorte 0–1` (`sin recorte` / `recortado a 0–1 v/v`), valida los textos de `Parámetros` y `Observación local`, y recalcula `Vsh` desde la lectura original con tolerancias `1e-12` (`v/v`) y `1e-9` (`%`).

3. **CSV de curva original, Vsh y φD (`src/export.rs`), y cotejo por lote (`src/batch.rs`):**
   - La escritura es por lotes y publica el archivo completo sin reemplazar un destino existente. Los metadatos que podrían iniciar una fórmula de hoja de cálculo se prefijan como texto al exportar.
   - El verificador limita la lectura inicial a 64 KiB y coteja el contenido original por bloques. El lote lee cada ficha con un máximo de 1 MiB y escribe un informe nuevo sin reemplazar uno anterior. Las configuraciones derivadas viven en memoria y solo salen si el usuario copia su texto versionado. La importación exige el mismo SHA-256, limita el texto a 1 MiB y valida grupo, curva, tipo y parámetros antes de aplicar nada; no se escriben archivos solos. Los parámetros del usuario explican el cálculo y no acreditan autoría. La auditoría guarda hasta 500 entradas en memoria y solo sale si el usuario la copia; no se escribe en disco. El panel de QC recorre la curva activa al abrirse y no escribe archivos; **Copiar QC** y **Copiar ficha de unidad** solo usan el portapapeles. En curvas de millones de filas el análisis puede tardar; hoy no hay cancelación ni progreso. Las referencias de QC son ayudas, no certificaciones.
- Las pruebas de registros privados usan fixtures sintéticos: no descifran, no eluden permisos y solo comprueban la omisión con contador.

## 2. Dependencias

- Núcleo (`--no-default-features`): `sha2 = "0.10"`; el CSV usa `csv = "1.4"` para codificar/leer registros y `tempfile = "3"` para publicar sin reemplazar archivos.
- Interfaz de escritorio (`feature = "desktop"`): `eframe = "0.37"` (con `glow`, `x11`, `wayland`, `clipboard`, `default_fonts`) y `egui-file-dialog = "0.16"`.
- **`cargo audit`:** no verificado. `Cargo.lock` registra las dependencias añadidas por la exportación. `scripts/sbom.sh` genera un inventario desde el árbol fuente y hashes, pero el binario no declara `.dep-v0`; el SBOM no es una prueba de composición del artefacto.

## 3. Casos límite cubiertos en pruebas

- **Valores no finitos (`NaN`):** `tests/sesion_sintetica.rs` comprueba que `Vsh` no entra en pánico ante `NaN`, devuelve `Err` al intentar generar pasaporte y contabiliza la fila en `non_finite`.
- **Unidades ausentes o incompatibles:** `COMCEN.001 / GR` (sin unidad) y un canal sintético en `ppm` son rechazados para `Vsh`; `HSGR` en `gAPI` y `GR` en `gAPI`/`API` son aceptados.
- **Parámetros invertidos o fuera de rango:** `GRmax <= GRmin`, negativos, `> 1000`, `NaN` e infinito son rechazados en `VshParameters::new`.
- **Manipulación de pasaporte:** pruebas automatizadas verifican rechazo al alterar resultado, `GRmin`, `GRmax`, `Recorte 0–1` (en valores fuera de `0–1`), fórmula, curva, offset, byte y texto de `Observación local`.
- **Integridad del corpus:** `sha256sum -c --quiet archivos_dlis/_procedencia/SHA256SUMS` confirma tras las pruebas que los 304 archivos (incluido el DLIS original) no fueron modificados.

## 4. Riesgos abiertos y no verificados

- **Superficie gráfica de terceros:** `eframe`/`egui_glow`/X11/Wayland y `egui-file-dialog` quedan fuera del núcleo headless; su auditoría de CVE depende de correr `cargo audit` en una máquina con base de advisories actualizada.
- **Cobertura parcial de RP66:** archivos envueltos en TIF o con registros `UPDATE` siguen sin soporte graficable (se rechazan o diagnostican con error controlado).
- **Red y telemetría:** no se añadió telemetría, red ni envío de datos a terceros en el código del visor.
