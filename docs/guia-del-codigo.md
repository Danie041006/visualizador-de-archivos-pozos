# Guía del código: del byte a la pantalla

Esta guía explica **qué hace cada parte del visor y cómo leer su código**. No supone que sepas Rust. La idea es que puedas abrir cualquier archivo de `src/` y responder tres preguntas:

1. ¿Qué problema resuelve este archivo?
2. ¿Qué recibe y qué devuelve?
3. ¿Dónde puedo comprobarlo con el DLIS real?

La documentación de uso está en el [README](../README.md) y en las guías de [espectro](guia-espectral.md), [densidad–neutrón](guia-densidad-neutron.md) y [Vsh](guia-vsh.md). Esta guía es la del **código**.

---

## 1. La idea en una frase

El visor **nunca confía en un número aislado**: conserva el archivo original, la posición física de cada lectura y la regla con la que se calculó o se dibujó. Todo lo demás —pistas, cruces, pasaportes, CSV— se construye alrededor de esa cadena.

```
DLIS original (solo lectura)
   │
   ├─ bytes + SHA-256
   │
   ├─ registros RP66 → objetos CHANNEL/FRAME → índice de filas
   │
   ├─ lectura de una fila → valor + Evidence (offsets, bytes, segmento)
   │
   ├─ Session → ventana de 33 filas, pista activa, selección
   │
   └─ UI / ficha / pasaporte / CSV
          │
          └─ verificación: vuelve al DLIS y recalcula
```

Hay tres niveles que el código separa a propósito:

| Nivel | Ejemplo | ¿Se puede verificar? |
| --- | --- | --- |
| **Dato observado** | `RHOB = 2,501999855041504` y bytes `40 20 20 C4` | Sí: está en el archivo y en su offset. |
| **Cálculo** | `φD = (ρma − RHOB)/(ρma − ρf)` con `ρma = 2,71` | Sí: se repite con los mismos parámetros. |
| **Interpretación** | "posible hueco", "zona de separación", "tendencia de arcilla" | No es un dato del DLIS; se marca como interpretación. |

---

## 2. Mapa de archivos

| Archivo | Responsabilidad | Entradas clave |
| --- | --- | --- |
| `src/main.rs` | Arranca la ventana y pasa el archivo inicial. | `main`, `desktop` |
| `src/lib.rs` | Declara el núcleo y los módulos públicos. | `open_dlis` |
| `src/rp66.rs` | Capa de bajo nivel: segmentos, cursores, objetos y valores RP66. | `Records`, `Cursor`, `Segment` |
| `src/dlis.rs` | Lector DLIS v1: recorre registros, crea el catálogo y el índice de filas. | `open_dlis`, `DlisFile::parse`, `read_samples` |
| `src/model.rs` | Tipos compartidos: `Catalog`, `FrameInfo`, `ChannelInfo`, `Sample`, `Evidence`. | `OpenLog`, `FrameInfo::density_neutron_pair` |
| `src/session.rs` | Estado de la sesión: grupo, curvas, ventana de filas, fichas, pasaportes, exportaciones. | `Session::new`, `show_tracks`, `sample_card` |
| `src/format.rs` | Formato común: offsets, bytes, unidades, redondeo de fichas. | `offset`, `hex_bytes`, `physical_location`, `plain_number` |
| `src/row.rs` | Mapa de bytes de una fila (qué campo ocupa cada intervalo). | `RowLayout`, `MAP_TITLE` |
| `src/petrophysics.rs` | Fórmulas y validación de parámetros. | `DensityPorosityParameters`, `VshParameters`, `Formula` |
| `src/qc.rs` | QC por curva: conteos, referencias y filas marcadas. | `inspect`, `CurveQc`, `QcKind` |
| `src/verification.rs` | Verifica fichas y pasaportes contra el DLIS. | `verify_record`, `verify_card`, `verify_vsh` |
| `src/export.rs` | Exporta CSV con procedencia y lo coteja byte a byte. | `CurveExport`, `verify_curve_csv`, `CsvComparison` |
| `src/bundle.rs` | Crea y verifica paquetes de evidencia portables. | `write_bundle`, `verify_bundle`, `manifiesto.csv` |
| `src/audit.rs` | Registra las acciones de la sesión y exporta un CSV. | `AuditLog`, `AuditEntry` |
| `src/las.rs` | Convierte un CSV verificado en LAS 2.0 para otras herramientas. | `csv_to_las`, `LasReport` |
| `src/batch.rs` | Coteja varios archivos y produce un informe. | `verify_batch`, `BatchReport` |
| `src/comparison.rs` | Busca series completas iguales y conserva su procedencia. | `ExactMatches` |
| `src/desktop/mod.rs` | Coordina la interfaz: pistas, inspector, cruces, diálogos. | `Desktop`, `workspace`, `inspector` |
| `src/desktop/track.rs` | Dibuja pistas, perfiles y escalas. | `plot`, `Profile`, `ScaleMode` |
| `src/desktop/crossplot.rs` | Cruces Th–K y RHOB–NPHI. | `CrossplotDialog`, `Plot`, `show_htpr` |
| `src/desktop/derived.rs` | Gestor de configuraciones Vsh/φD y su persistencia por texto. | `DerivedCurves`, `configuration_text`, `load_configurations` |
| `src/desktop/verification.rs` | Diálogo «Verificar ficha». | `VerificationDialog` |
| `src/desktop/export.rs` | Diálogo de guardado y escritura en segundo plano. | `ExportDialog` |

La regla de dependencias es sencilla: **la interfaz consume la sesión; la sesión consume el lector; el lector no sabe que existe una ventana**. Si una función de `dlis.rs` necesitara `egui`, sería una señal de que la lógica está en el lugar equivocado.

---

## 3. El viaje de una lectura

Usaremos la fila 307 de `COMCEN.010`, la misma de las guías. En el archivo real:

- `RHOB` vale `2,501999855041504` y ocupa `40 20 20 C4` en `0x11AC7DD`.
- `NPHI` vale `3,190000057 %LS` y ocupa `40 4C 28 F6` en `0x11AC7E5`.
- `GR` vale `25,39999771118164` y ocupa `41 CB 33 32` en `0x11AC7CD`.

### 3.1 Abrir el archivo

`open_dlis` en `src/dlis.rs`:

```rust
pub fn open_dlis(path: &Path) -> Result<Box<dyn OpenLog>> {
    // 1. comprueba que sea un archivo regular y que no supere 512 MiB
    // 2. lee los bytes completos a memoria
    // 3. llama a DlisFile::parse
}
```

Se lee completo a memoria porque el visor necesita **offsets absolutos estables** y una instantánea inmutable: si otro programa modifica el archivo mientras está abierto, los bytes que se muestran y los offsets siguen correspondiendo a la copia leída. El límite es 512 MiB y el índice admite hasta ocho millones de filas.

### 3.2 Convertir registros en un catálogo

`DlisFile::parse` recorre los registros con `Records::next()` y llena dos cosas:

- `Catalog`: grupos (`FrameInfo`), canales (`ChannelInfo`), número de archivos lógicos, sumas de control y diagnósticos.
- `storage: Vec<FrameRows>`: el índice interno de cada fila, con offsets y, si el campo está partido, la lista de intervalos físicos.

El bucle principal, simplificado, es:

```rust
while let Some(record) = scanner.next()? {
    if record.explicit && record.kind == 0 { /* nuevo archivo lógico */ }
    if record.encrypted { skipped_private_records += 1; continue; }
    match (record.explicit, record.kind) {
        (true, 3) => { /* objetos CHANNEL */ }
        (true, 4) => { /* objetos FRAME */ }
        (false, 0) => { /* FDATA: añade una fila al índice */ }
        _ => {}
    }
}
```

Cosas importantes de este paso:

- Un **CHANNEL** describe nombre, unidad, representación y `SOURCE`.
- Un **FRAME** agrupa canales y declara el eje (`MeasuredDepth` o `Time`).
- Un **FDATA** aporta los valores de una fila; el lector guarda dónde empieza y qué bytes ocupa cada campo.
- Un registro **privado cifrado** no se descifra: se cuenta y se omite.
- Si el archivo usa `UPDATE`, esta versión lo rechaza con un mensaje explícito.

Al final se calcula el SHA-256 del archivo completo. Ese hash es la identidad que viaja en fichas, pasaportes y CSV.

### 3.3 Leer una muestra

`read_samples` de `DlisFile` busca la serie y decodifica cada fila:

```rust
let value = storage.field(&self.bytes, row, slot.clone());
Sample {
    row: start + index + 1,
    frame_number: row.number,
    depth: row.depth,
    value: numeric.read(&value.bytes),
    evidence: Evidence {
        value_offset: value.offset,
        value_bytes: value.bytes.into_owned(),
        value_parts: value.parts,
        // ... offsets del eje y del registro visible
    },
}
```

- `row` empieza en **1**, como en la interfaz.
- `depth` es el valor del eje (`INDEX425` en este grupo).
- `value` es el número ya decodificado (por ejemplo, un `f32` big-endian).
- `Evidence` guarda los **bytes originales** y los **rangos físicos**. Si el valor cruza segmentos, `value_parts` contiene más de un intervalo y los bytes se reconstruyen en orden lógico.

`format::physical_location` convierte eso en algo legible:

```
[0x11AC7DD, 0x11AC7E1)
```

El corchete izquierdo entra; el paréntesis derecho no. Es la convención de intervalos semiabiertos que usa el código.

### 3.4 De la muestra a la pantalla

`Session::show_tracks` llama a `read_window`, que:

1. Limita la ventana a **33 filas** (o las que tenga el grupo).
2. Centra la ventana en la fila pedida sin salirse del grupo.
3. Lee las muestras de **cada pista** con `read_range`.
4. Deja `selected_index` apuntando a la fila activa dentro de la ventana.

La UI no vuelve a decodificar el DLIS: pide `Session::samples()` y dibuja. El inspector usa `Session::selected()` y `Session::channel()` para mostrar valor, bytes, offsets y metadatos.

---

## 4. Los tipos que hay que entender

### `ReadResult<T>`

```rust
pub type ReadResult<T> = Result<T, String>;
```

Es el contrato de errores del proyecto: **no hay excepciones ocultas**. Si algo falla, se devuelve un `Err` con un mensaje en español que la interfaz puede mostrar. Muchos mensajes incluyen un offset (`at(...)`) para saber dónde mirar.

### `Option<T>`

Significa "puede no existir". Por ejemplo, `channel.unit` es `Option<String>` porque un DLIS puede no declarar unidad. La UI debe mostrar "sin declarar", no inventar una.

### `Catalog`, `FrameInfo`, `ChannelInfo`

- `Catalog` es la descripción completa del archivo abierto.
- `FrameInfo` es un grupo: eje, rango, filas, canales escalares y `vector_channels` para los que ocupan bytes pero no se grafican.
- `ChannelInfo` es una curva: nombre, unidad, representación, `SOURCE` y posición dentro de la fila.

Los índices (`frame`, `channel`) son posiciones en esas listas. Son estables mientras dure la sesión, pero **no** son identificadores del archivo: para eso están `origin`, `copy`, nombre y archivo lógico.

### `Sample` y `Evidence`

`Sample` es una lectura concreta de una fila. `Evidence` es su partida de nacimiento física:

| Campo | Qué significa |
| --- | --- |
| `visible_record_offset` | Dónde empieza el registro visible que contiene la fila. |
| `segment_offset` | Dónde empieza el segmento de datos. |
| `frame_number_offset` | Dónde está el `FRAMENO` grabado. |
| `depth_offset` / `depth_bytes` / `depth_parts` | Eje: posición, bytes e intervalos. |
| `value_offset` / `value_bytes` / `value_parts` | Valor: posición, bytes e intervalos. |

### `OpenLog`

Es el **contrato** entre el lector y el resto del programa:

```rust
pub trait OpenLog: Send + Sync {
    fn catalog(&self) -> &Catalog;
    fn read_samples(...) -> ReadResult<Vec<Sample>>;
    fn visit_values(...) -> ReadResult<()>;
    // ...
}
```

Gracias a este trait, la sesión y la UI no dependen de `DlisFile`. Los tests pueden usar un lector sintético (`TestLog` o `FakeLog`) sin abrir un archivo real.

`Arc<dyn OpenLog>` aparece en las exportaciones: el trabajo de guardar un CSV ocurre en un hilo aparte y necesita compartir el lector de forma segura. El `Arc` cuenta referencias; el `dyn` significa "cualquier tipo que cumpla `OpenLog`". El archivo subyacente es inmutable, así que compartirlo no cambia los datos.

---

## 5. Cómo funciona la verificación

La idea: **pegar texto no es creer el texto**. `verify_record` decide qué tipo de texto es y llama al verificador correspondiente.

### Ficha de muestra

`verify_card`:

1. Parsea el texto con `Card::parse`.
2. Comprueba que el SHA-256 coincide con el archivo abierto.
3. Busca el grupo y el canal por nombre, archivo lógico, `origin` y `copy`.
4. Vuelve a leer la fila.
5. Compara:
   - número de fila y `FRAMENO`;
   - valor y eje;
   - bytes y offsets;
   - sumas de control y mapa de fila, si la ficha los incluye.
6. Devuelve `VerifiedCard` solo si todo coincide.

La ficha incluye una frase que importa: **"esta ficha no certifica el origen ni la calidad del archivo"**. Verificar significa que el texto es coherente con **este** DLIS, no que el registro sea geológicamente correcto ni que alguien sea su autor.

### Pasaporte de cálculo

`verify_density_porosity` y `verify_vsh` hacen lo mismo, pero además **recalculan**:

- leen la entrada original (RHOB o GR);
- comprueban fórmula, parámetros y versión;
- recalculan el resultado;
- comparan con la tolerancia definida en `petrophysics.rs`.

Una alteración del resultado, de un parámetro o de un byte se rechaza. Los textos nuevos declaran `Versión: 1`; los antiguos sin versión se siguen aceptando; una versión desconocida se rechaza.

---

### 5.1. Auditoría de la sesión

`Session` guarda un `AuditLog` con las últimas 500 acciones. `Session::new` registra `abrir` con nombre, tamaño y hash; `show_tracks` registra `vista`; `verify_*` registra el resultado. `Session::audit_csv` devuelve un CSV con `hora_unix,archivo,sha256,accion,detalle`; `Session::save_audit` lo guarda con no-clobber. El inspector ofrece **Copiar auditoría** y **Guardar auditoría**.

Es un registro de acciones, no una firma ni un replay: la hora Unix no es una fecha legible y el CSV no incluye el contenido completo de la ficha.

## 6. Cómo funciona la exportación

`CurveExport` es una **instantánea**: guarda el `Arc<dyn OpenLog>`, la ubicación de la curva y los parámetros. No guarda una copia de los valores; los vuelve a leer al escribir.

El CSV tiene tres partes:

1. **Identidad y procedencia**: esquema, SHA-256, grupo, archivo lógico, curva, representación, unidad, eje, `SOURCE`, offsets y sumas de control.
2. **Parámetros y fórmula**: según el esquema (`vsh`, `phi_d` o `lectura`).
3. **Una fila por muestra**: fila, `FRAMENO`, eje, valor(es), estado y evidencia física.

El verificador no "mira" el CSV: **regenera el CSV esperado** y lo escribe en un `CsvComparison`. Ese escritor lee el archivo del usuario y compara cada byte:

```rust
impl Write for CsvComparison {
    fn write(&mut self, expected: &[u8]) -> io::Result<usize> {
        // lee exactamente los mismos bytes del CSV y avanza compared_bytes
    }
}
```

Si el usuario re-guarda el CSV con una hoja de cálculo, puede cambiar comillas, finales de línea o formato numérico y dejar de coincidir. Eso no significa que los datos sean falsos: significa que **el archivo ya no es byte a byte el que produjo el visor**.

`save_new_csv` crea un temporal en el mismo directorio, lo sincroniza y lo publica con `persist_noclobber`: nunca sobrescribe un archivo existente.

---

### 6.1. Paquete de evidencia

`write_bundle` recibe un CSV ya verificado y un directorio nuevo. Copia el CSV, calcula su SHA-256 y escribe dos archivos:

- `manifiesto.csv`: hash del DLIS, hash del CSV, filas, esquema, identidad de grupo/curva, fórmula, parámetros y versión del visor.
- `LEEME.txt`: qué contiene, cómo verificar y qué no prueba.

`verify_bundle` lee el manifiesto, comprueba ambos hashes y el número de filas, y **reproduce el CSV desde el DLIS** con `verify_curve_csv`. Si el CSV cambia un byte, el hash falla; si el manifiesto cambia, el hash del CSV deja de coincidir. El directorio se crea con `create_dir` y no se sobrescribe. En el escritorio, `ExportDialog` guarda el CSV, conserva su `CurveExport` y ofrece **Crear paquete de evidencia**; el selector de carpeta admite un directorio nuevo o vacío.

### 6.2. LAS 2.0

`las::csv_to_las` lee el CSV, elige la columna de resultado según el esquema (`vsh_resultado_v_v`, `phi_d_v_v` o `lectura`) y escribe un LAS 2.0 `WRAP.NO`. La cabecera `~PARAMETER` lleva SHA-256, grupo, curva, fuente, fórmula y parámetros. Los valores vacíos o no finitos se escriben con el NULL declarado `-1.0E30`; no se usa `-999.25` para no confundirlo con un valor real.

El LAS **no conserva offsets por fila**. Por eso el flujo recomendado es CSV + paquete de evidencia para auditar, y LAS para que otra herramienta interprete.

### 6.3. QC y unidades

`qc::inspect` recorre la curva una vez con `visit_values` y devuelve:

- filas, finitas, no finitas, ceros y negativos;
- mínimo y máximo observados;
- una referencia opcional (gamma, densidad, neutrón o K) y su escala;
- hasta 100 filas marcadas, con fila, valor y motivo.

La referencia no es una regla universal: es una ayuda de QC documentada. El panel de la interfaz lee la muestra marcada para mostrar sus bytes y permite copiar el informe. `Session::unit_card` construye la ficha de unidad por canal y muestra; no cambia el valor guardado. El código de la interfaz está en `qc_section` y `qc_report` dentro de `src/desktop/mod.rs`.

## 7. El gestor de curvas derivadas

`DerivedCurves` vive en `src/desktop/derived.rs`. Un `Configuration` tiene:

- un nombre;
- un `Source` (tipo Vsh/φD, grupo y curva de entrada);
- una lista de `Version`, cada una con un número y un `Calculation`.

La comparación usa **una sola fila** y muestra el resultado de todas las versiones compatibles. Antes de calcular o exportar se comprueba que el grupo y la curva activos sean los de la configuración; si no, se explica qué activar. El botón **Resumen** recorre la curva una vez y copia fórmula, parámetros, conteos, rango y las evidencias de la primera y última fila; el CSV sigue siendo la prueba por fila.

### Persistencia explícita

Las configuraciones se pueden **copiar como texto** y volver a cargar. El texto es un CSV con esquema `visor-dlis-derivadas-1` y estas columnas:

```
esquema, sha256_dlis, grupo, archivo_logico, origen_grupo, copia_grupo,
curva, origen_curva, copia_curva, tipo, nombre, version,
parametro_1, parametro_2, recorte
```

Al cargar:

- se exige el mismo SHA-256;
- se busca el grupo y la curva por identidad, no por posición;
- se valida que la curva sirva para ese cálculo;
- se reconstruyen los parámetros con las mismas reglas que la UI;
- se rechazan nombres repetidos y versiones repetidas;
- si algo falla, **no se aplica nada**.

No es persistencia automática: el usuario decide cuándo copiar y dónde guardar el texto. Así no se escriben archivos ocultos ni se mezclan configuraciones de distintos DLIS.

---

## 8. La interfaz, sin misterio

`Desktop` en `src/desktop/mod.rs` es el estado de la ventana:

```rust
pub struct Desktop {
    picker: FileDialog,
    session: Option<Session>,
    loading: Option<Receiver<ReadResult<Session>>>,
    track: TrackControls,
    verification: VerificationDialog,
    crossplot: CrossplotDialog,
    derived: DerivedCurves,
    export: ExportDialog,
    // ...
}
```

El flujo de un fotograma es:

1. `header` decide si se abrió un archivo, se pidió verificar o se abrió la guía.
2. `CentralPanel` dibuja pistas e inspector.
3. Los diálogos se dibujan al final, encima.
4. Si una acción pide cambiar de fila o de grupo, se llama a `Session` y se vuelve a pedir repintado.

La apertura ocurre en un hilo (`std::thread`) y envía el `Session` por un canal. Mientras tanto, la ventana muestra "Leyendo registros…". Así un archivo grande no congela el dibujo.

`TrackControls` guarda lo que es de la vista, no del DLIS: si se muestra el valor bruto, el filtro de canales, la escala por curva, el perfil completo y el historial de Vsh. `Session` guarda lo que es del archivo: grupo, pistas y selección.

---

## 9. Dónde tocar para tareas típicas

### Añadir una fórmula

1. Define la expresión y sus parámetros en `src/petrophysics.rs`.
2. Valida los rangos y los casos no finitos.
3. Añade el cálculo al pasaporte y al verificador en `src/verification.rs`.
4. Añade el esquema CSV en `src/export.rs` si se exporta.
5. Añade una prueba con un valor conocido y otra con una alteración.
6. Documenta la fórmula en `docs/plan-petrofisica.md` y en la guía de uso.

### Añadir una familia o un cruce

1. Reconoce el canal por **mnemónico + unidad + grupo** en `model.rs`.
2. Si hay ambigüedad, exige un canal único; no elijas el primero.
3. Crea la pareja o la lista de pistas en `FrameInfo`.
4. Añade el cruce en `desktop/crossplot.rs` y asegúrate de que cada punto vuelve a la fila.
5. Añade una prueba negativa: gas en ppm no debe confundirse con Th/U.

### Añadir un QC

1. Decide si es **dato observado**, **cálculo** o **interpretación**.
2. Si es una referencia, escribe de dónde sale y por qué no es universal en `qc.rs`.
3. Muestra fila, valor, unidad y bytes; el panel ya lo hace con `QcFlag`.
4. No recortes el valor original sin una opción explícita.
5. Añade una prueba con un valor límite y otra con unidad ausente.

---

## 10. Cómo se prueba

```sh
# Pruebas sin interfaz (incluye el corpus si está presente).
cargo test --release --locked --no-default-features

# Pruebas que requieren el DLIS original del semillero.
cargo test --release --locked --no-default-features --test archivo_real -- --ignored

# Prueba espectral de IODP.
cargo test --release --locked --no-default-features --test iodp_espectral -- --ignored

# Pruebas de la ventana (no abren X11; son unitarias del binario).
cargo test --release --locked --bin visor-dlis

# Formato y lints.
cargo fmt --all -- --check
cargo clippy --release --locked --all-targets -- -D warnings
```

| Archivo de prueba | Qué cubre |
| --- | --- |
| `tests/archivo_real.rs` | Valores, offsets, fichas, CSV y lote sobre el DLIS original. |
| `tests/iodp_espectral.rs` | Th/U/K, HCGR, HTPR, HURA negativa y Vsh sobre IODP. |
| `tests/sesion_sintetica.rs` | Lector falso, campos partidos, CSV y casos límite. |
| `tests/robustez.rs` | Textos y CSV mal formados, versiones y lote. |
| `tests/rp66_propiedades.rs` | Aperturas sintéticas truncadas o alteradas sin pánico. |
| `tests/privados_rp66.rs` | Registro privado cifrado omitido y curva pública conservada. |

Las pruebas de interfaz con Xvfb/OCR son un **arnés externo** de QA; no forman parte de `cargo test`. Están en `/tmp/opencode/semillero-x11-mbcpr5/` en esta sesión y no se distribuyen con el proyecto.

---

## 11. Rust mínimo para leer el código

No hace falta dominar Rust para seguir esta guía. Estas seis ideas bastan:

1. **`struct`** agrupa datos con nombre. `Sample` tiene `row`, `value` y `evidence`.
2. **`enum`** es una lista cerrada de variantes. `AxisKind` es `MeasuredDepth` o `Time`.
3. **`Result<T, E>`** es "sale bien con `T` o mal con `E`". Se encadena con `?`: si falla, sale de la función con el error.
4. **`Option<T>`** es "hay algo o no hay nada". Se maneja con `match`, `if let` o `?` cuando el `None` se convierte en error.
5. **`trait`** es un contrato. `OpenLog` dice qué debe saber hacer un lector; `DlisFile` lo implementa.
6. **Préstamos (`&`, `&mut`)** los comprueba el compilador. Si una función recibe `&self`, solo lee; si recibe `&mut self`, puede cambiar el estado. Por eso el compilador detecta muchos errores antes de ejecutar.

Los cierres (`|x| ...`) son funciones cortas que se pasan como argumento; se usan para recorrer valores sin copiar toda la evidencia. Los iteradores (`iter`, `map`, `filter`, `collect`) transforman listas; si vienes de Python, son similares a las comprensiones de listas.

---

## 12. Preguntas que te pueden hacer

**¿Por qué Rust?**  
Porque el lector necesita slices sin copia, memoria acotada y latencia predecible. No es una promesa: el proyecto mide apertura, RSS y CPU. En los archivos grandes, SHA-256 domina el tiempo de apertura; el índice y la UI quedan detrás. Si las medidas no justificaran Rust, habría que decirlo.

**¿Por qué no se modifica el DLIS?**  
Porque es la evidencia primaria. El visor abre en solo lectura, conserva el SHA-256 y escribe cualquier resultado en archivos nuevos.

**¿Qué prueba una ficha?**  
Que el texto pegado coincide con **este** DLIS: mismo hash, grupo, curva, fila, bytes y offsets. No prueba autoría, calidad del registro ni interpretación geológica.

**¿Por qué `φD` no es porosidad efectiva?**  
Porque es una porosidad de densidad con una matriz y un fluido elegidos por el usuario. No corrige arcilla, gas, compactación ni litología variable. El nombre `φD` recuerda esa limitación.

**¿Por qué el neutrón está invertido?**  
Es una convención de la industria: la porosidad aumenta hacia abajo/derecha. El eje se invierte para leer la separación con densidad; el valor y sus bytes no cambian.

**¿Por qué Vsh puede salir fuera de 0–1?**  
Porque la fórmula lineal se aplica al valor observado y el visor no lo recorta por defecto. Recortar sin decirlo ocultaría extremos; el recorte es una opción explícita.

**¿Por qué no 3D?**  
Porque primero hay que demostrar que aporta. Hay grupos con `MD`, `INCL` y `AZIM`, pero falta validar referencia, alineación, utilidad y rendimiento. La decisión está en [decisiones técnicas](decisiones-tecnicas.md).

**¿Qué no se debe afirmar?**  
Que el visor certifica el origen del archivo, que identifica arcillas o gas automáticamente, que reemplaza un software comercial o que el CSV verificado es una firma digital. La verificación es **consistencia reproducible**, no autoría.

---

## 13. Ruta de lectura recomendada

Si quieres entender el código en orden:

1. `src/model.rs` — los tipos y el contrato `OpenLog`.
2. `src/dlis.rs` — cómo se abren los bytes y se indexan las filas.
3. `src/session.rs` — cómo se elige una muestra y se construye su ficha.
4. `src/verification.rs` — cómo se comprueba que el texto no miente.
5. `src/export.rs` — cómo se guarda y se coteja un CSV.
6. `src/desktop/mod.rs` — cómo se conecta todo con la ventana.
7. `src/petrophysics.rs` y las guías — las fórmulas y sus límites.

Si solo quieres explicar el proyecto en una reunión, quédate con el diagrama de la sección 1, el ejemplo de la fila 307 y la frase: **"cada número que mostramos puede volver a su byte; cada cálculo puede volver a sus parámetros"**.

---

## 14. Limitaciones del código actual

- Solo DLIS v1; LAS, LIS y WITSML son evaluaciones separadas.
- No se descifran registros privados.
- El lector rechaza `UPDATE`, TIF y selección de elementos vectoriales.
- El CSV verificado no es una firma digital ni una prueba de autoría.
- La persistencia de configuraciones es explícita (copiar/pegar texto), no automática.
- La verificación en Windows y macOS sigue pendiente; Linux ARM64 es la plataforma medida.
- Las pruebas de interfaz con OCR no sustituyen una prueba con personas.
