# Visor DLIS del semillero

Visor de escritorio en Rust para explorar mediciones de pozo y **pasar de una muestra en la gráfica a sus bytes dentro del archivo**. El archivo se abre en solo lectura y se procesa localmente.

## Abrir el visor

Desde la carpeta del proyecto en WSL o Linux, ejecuta:

```sh
./abrir-visor
```

El lanzador usa el ejecutable ya compilado. El resto de la prueba se hace en la ventana.

## Repositorio y datos

El código está en un repositorio **público**: [visualizador-de-archivos-pozos](https://github.com/Danie041006/visualizador-de-archivos-pozos). El corpus `archivos_dlis/` (1,9 GB) no se versiona; la excepción es el DLIS público de IODP (11,5 MB, CC0) que sirve de fixture de CI. También entran su `README.md` y `_procedencia/` con fuentes, licencias e inventarios. En GitHub Actions se compilan seis objetivos —Linux x86_64/ARM64, Windows x86/x86_64/ARM64 y macOS universal— y cada runner ejecuta 74 pruebas, incluidas las 3 espectrales con el DLIS público de IODP; las 9 que necesitan el archivo original siguen ignoradas. Linux abre la interfaz con Xvfb. La compilación de Windows de 32 bits admite archivos de hasta 128 MiB; el resto, hasta 512 MiB. Ninguna compilación se probó todavía en una máquina limpia. Los paquetes son de uso interno: no hay LICENSE elegida y no se concede permiso de redistribución; revisa [Repositorio seguro](docs/repositorio-seguro.md).

## Probar el ejemplo de Colab

1. Pulsa **Abrir DLIS** y elige `archivos_dlis/1API_0001__PR_1API_0001__PR.dlis`.
2. Pulsa **Ejemplo de Colab**. Abre **COMCEN.001 / lógico 1**, que coincide con la tabla rotulada `R1_F1`. El eje vertical es `INDEX4150` en metros; cada pista muestra su código, nombre largo y unidad tal como se declaran en el DLIS.
3. En la **fila 1**, compara la profundidad **3.594,998045 m** y los valores encima de las cuatro pistas: `GR` **41,699997**, `CALI` **8,67 INCHES**, `CAL2` **9,77 INCHES** y `DEVI` **1,65**. Haz clic en el encabezado de `CALI`: el inspector conserva la fila 1 y muestra **`41 0A B8 52`** en **`0x1706`**. Haz clic en un punto para cambiar también la fila.
4. Pulsa **Perfil completo** para ver el intervalo entero. Cada franja de profundidad muestra sus valores mínimo y máximo. Un clic en la gráfica abre el **Tramo** alrededor de una de esas muestras. Para reproducir la primera caída exacta, en **Tramo** escribe `122932` en **Fila** y pulsa **Ir**: las cuatro curvas muestran **−999,25** a **4.209,656797 m**. Su significado en este grupo sigue sin confirmar.

**Comparar curvas** permite elegir hasta cuatro canales del mismo grupo. Si la ventana es angosta, mueve la barra horizontal debajo de las pistas. La [bitácora](docs/evidencia-dlis.md#comparar-con-colab-index4150) explica cómo reproducir la comparación con `dlisio` y comprobar los offsets.

![Visor con GR, CALI, CAL2 y DEVI alineadas sobre INDEX4150 en la fila 1](docs/captura-visor.png)

## La apuesta del prototipo

No intenta ser un visor universal ni competir en cantidad de funciones con una plataforma completa. Se enfoca en tres cosas que se pueden demostrar y evaluar:

1. **Trazabilidad:** cada muestra se puede seguir hasta el registro físico, el offset y los bytes que la originaron.
2. **Separación entre dato e interpretación:** `−999,25` se conserva como valor observado y se marca como **posible hueco** solo dentro de una huella y una curva concretas. La vista se puede cambiar; la evidencia no.
3. **Ficha reproducible:** **Copiar ficha** reúne la huella, los intervalos físicos del eje y del valor, y la regla de vista. Si la fila es continua y todos sus canales se grafican, incluye también el mapa completo con `FRAMENO`.

## Probar la trazabilidad de GR

1. Abre el visor y elige **Abrir DLIS**. Selecciona `archivos_dlis/1API_0001__PR_1API_0001__PR.dlis`.
2. El visor reconoce la huella del caso y abre **COMCEN.008 / GR**, en el archivo lógico 7. Haz clic en el círculo del hueco o pulsa **Ir al caso de GR**.
3. En la **fila 326**, compara la profundidad **3.369,6128 m**, el valor **−999,25 gAPI** y los bytes **`C4 79 D0 00`**, que empiezan en **`0x10C37A7`**.
4. Activa **Dibujar −999,25 en la escala**. Mira qué cambia en la pista y qué se conserva en el inspector. Abre **Bits e identidad del grupo** para ver cada byte escrito como ocho bits.
5. Pulsa **Copiar ficha** y pega el resultado en un editor de texto. Busca **Mapa de bytes de la fila**. La línea `> +12 | 0x10C37A7 | GR …` indica que `GR` empieza 12 bytes después del comienzo de los valores: 8 de `INDEX423` más 4 de `SP`.

## Verificar una ficha

1. Abre el DLIS de la ficha. Puedes generar una de prueba con **Ejemplo de Colab → Fila `122932` → Ir → Copiar ficha**.
2. Pulsa **Verificar ficha** arriba, pega el texto completo y pulsa **Verificar**. La ficha de Colab debe mostrar **Coincide con el DLIS abierto**, `GR` en **`0xE46E73`** y **52 bytes** del mapa cotejados. Puedes hacerlo aunque estés viendo otra curva o fila.
3. Para probar un rechazo, cambia `C4 79 D0 00` por `C4 79 D0 01` en la línea `Valor:` del texto pegado y vuelve a pulsar **Verificar**. El visor debe señalar la discrepancia en ese offset.

Si la ficha se copió antes de que existiera el mapa, el resultado indica que se cotejaron la profundidad y el valor de la muestra. Consulta los [casos de prueba con REA](docs/evidencia-dlis.md#verificar-una-ficha-contra-el-dlis).

## Cotejar dos curvas completas

1. Con el DLIS original abierto, pulsa **Ir al caso de GR**. Quedarás en la fila 326 de `COMCEN.008 / lógico 7`.
2. A la derecha, debajo de **Bytes originales**, pulsa **Buscar coincidencias**. `GR` de `COMCEN.011 / lógico 10` coincide en las **4.758 filas**. Ambos guardan `C4 79 D0 00` en la fila mostrada: en `0x10C37A7` y `0x11BD671`, respectivamente.
3. Compara la **Fuente declarada (SOURCE)** de cada canal. Pulsa **Ir a la muestra coincidente → Copiar ficha**. Abre **Verificar ficha**, pega el texto y pulsa **Verificar**. El resultado muestra **COMCEN.011 / lógico 10 · GR · fila 326** y **48 bytes** del mapa cotejados.

Si eliges `CALI` o `TENS` en `COMCEN.008`, también encontrarás una coincidencia en el lógico 10.

![Diálogo de GR: 4.758 filas coincidentes, con offsets y fuentes declaradas distintos](docs/captura-coincidencias.png)

La búsqueda coteja los bytes del eje y de la curva en el mismo orden, con igual cantidad de filas, tipo de eje, representaciones y unidades declaradas. Las series conservan su identidad. En la [prueba de control](docs/evidencia-dlis.md#control-un-byte-en-la-última-fila), basta cambiar un byte de la última fila para que `GR` deje de coincidir.

## Explorar archivos de otros pozos

El lector abre **142 de 146 archivos de campo** del [corpus local](archivos_dlis/README.md), frente a 28 antes de la ampliación. El corpus ya incluye un DLIS con rayos gamma espectrales de IODP. Puedes seguir [cinco ejercicios cortos](docs/compatibilidad-dlis.md#cinco-ejercicios-en-el-visor): tiempo en Fallon, un valor partido en Volve, Th/U/K en IODP, densidad–neutrón con φD y Vsh en el original.

En el IODP, abre **60B / lógico 1 → Th–K** y elige una fila. El cruce enseña qué `HTHO` y `HFK` guardó el DLIS, sus bytes, su posición y cómo obtiene el K en porcentaje. Puedes copiar y verificar cada ficha por separado.

En el original, pulsa **Caso densidad–neutrón**. Se abren `RHOB` y `NPHI` de `COMCEN.010` y el cruce con el eje del neutrón invertido. La fila 1 guarda **2,482999802 g/cm³** y **12,069999695 %LS**; la fila 307, **2,501999855 g/cm³** y **3,190000057 %LS**. Las 32 filas con `RHOB = 0` no se dibujan, pero se conservan en las pistas y en sus fichas.

Con caliza (2,71 g/cm³) y fluido (1,00 g/cm³), la fila 307 calcula **φD = 0,121638 v/v · 12,164 %**. Activa **Línea de matriz** y **Zona de separación** para ver la referencia condicionada, y pulsa **Copiar pasaporte φD** para cotejarlo en **Verificar ficha**. El pasaporte guarda fórmula, parámetros, lectura, bytes y offsets; una alteración del resultado o de un parámetro se rechaza. En el mismo cruce, **Guardar en historial** conserva un cálculo de φD y **Restaurar** devuelve sus densidades.

En el mismo grupo `COMCEN.010 / lógico 9` (o en cualquier curva `GR`/`HSGR`/`HCGR` con unidad `gAPI` o `API`), elige `GR`, escribe **20** en `GRmin` y **150** en `GRmax` en el panel **Cálculo Vsh (índice lineal)** del inspector: la fila 307 (25,399998 gAPI, `41 CB 33 32` en `0x11AC7CD`) da **Vsh = 0,041538 v/v · 4,154 %**, y la fila 1 (168,299988 gAPI, `43 28 4C CC` en `0x11A4A16`) conserva **1,140769 v/v** fuera de `0–1` salvo que marques **Recortar resultado a 0–1 v/v**. Puedes copiar y verificar el pasaporte de `Vsh` en **Verificar ficha**. **Guardar en historial** conserva el cálculo y permite **Restaurar** sus parámetros después de cambiarlos; la [guía Vsh](docs/guia-vsh.md) explica cómo usarlo y qué no se puede concluir.

![Cruce densidad–neutrón de COMCEN.010 con la fila 307, la línea de matriz y el cálculo φD](docs/captura-phi-d.png)

![Panel de cálculo Vsh en COMCEN.010, fila 307](docs/captura-vsh.png)

**Exportar Vsh a CSV** guarda todas las filas de la curva gamma activa, con fórmula, parámetros, SHA‑256 y bytes e intervalos de cada lectura. El [ejercicio de exportación](docs/guia-vsh.md#5-exportar-y-verificar-el-grupo) incluye el comando para cotejar el CSV completo contra el DLIS.

**Exportar φD a CSV**, en la ventana **Densidad–neutrón**, incluye las filas fuera del cruce. Cuando `RHOB` es cero, negativo o no finito, deja la porosidad vacía e indica el motivo. Para revisar juntos estos CSV y archivos de texto con fichas o pasaportes, usa el [cotejo por lote](docs/guia-vsh.md#6-cotejar-varios-archivos-por-lote).

**Exportar curva original**, en el inspector, guarda todas las mediciones de la curva activa con el esquema `visor-dlis-lectura-1`: eje, fila, valor, unidades, SHA‑256, bytes e intervalos físicos. Los valores no finitos quedan con la casilla numérica vacía y conservan sus bytes. `verificar_lote` coteja este CSV completo contra el DLIS.

**Copiar auditoría** o **Guardar auditoría**, en el inspector, generan un CSV con las acciones de la sesión: abrir, cambios de vista y verificaciones. Cada fila lleva archivo, SHA-256, hora Unix, acción y detalle. No es una firma ni un replay; sirve para reconstruir qué se revisó. La [guía de auditoría](docs/guia-auditoria.md) explica el formato y los límites.

**Paquete de evidencia**: reúne el CSV, un `manifiesto.csv` con el SHA-256 del DLIS y del CSV, y un `LEEME.txt` con instrucciones. Se crea con `empaquetar_evidencia` o con **Crear paquete de evidencia** junto al aviso de CSV guardado, y se comprueba con `verificar_evidencia`; si el CSV cambia un byte, el hash deja de coincidir. La [guía del paquete](docs/guia-evidencia.md) explica el contrato completo.

```sh
cargo run --release --locked --no-default-features --example empaquetar_evidencia -- \
  archivos_dlis/1API_0001__PR_1API_0001__PR.dlis control.csv paquete-comcen-010
```

**Exportar a LAS 2.0** convierte un CSV verificado en una curva que Techlog, Geolog, IP o WellCAD pueden abrir. La cabecera LAS conserva SHA-256, grupo, curva, fuente, fórmula y parámetros; los valores no finitos se escriben como `NULL. -1.0E30`. El LAS es la curva de trabajo; el CSV y el paquete de evidencia siguen siendo la prueba. La [guía LAS](docs/guia-las.md) explica el contrato y lo que se pierde.

```sh
cargo run --release --locked --no-default-features --example csv_a_las -- \
  control.csv control.las
```

**QC de la curva** cuenta valores no finitos, ceros, negativos y lecturas fuera de una referencia explícita. Muestra fila, valor, unidad y bytes, y **Copiar QC** genera un informe de sesión. **Copiar ficha de unidad** conserva el valor declarado, la conversión y el factor; por ejemplo, `HFK` en `m3/m3` → K % con factor 100. La [guía de QC y unidades](docs/guia-qc.md) explica qué es una señal, qué no prueba y por qué las referencias no son reglas universales.

![Panel QC de RHOB en COMCEN.010: 32 ceros, 97 filas fuera de referencia y evidencia por fila](docs/captura-qc.png)

**Curvas derivadas** permite guardar configuraciones con nombre para Vsh y φD, añadir versiones y comparar lo que cambia en una misma fila. Cada versión ofrece **Resumen**, pasaporte y CSV. Las configuraciones se conservan mientras el DLIS siga abierto; **Copiar configuraciones** genera un texto versionado que puedes guardar y volver a cargar con **Importar configuraciones** en otra sesión del mismo archivo. El flujo completo está en la [guía de curvas derivadas](docs/guia-curvas-derivadas.md).

![Gestor de curvas derivadas con dos versiones de φD comparadas en la fila 307](docs/captura-derivadas.png)

![Plantilla Triple combo con GR, RHOB y NPHI en la fila 307 y el neutrón invertido](docs/captura-triple-combo.png)

En las pistas de resistividad, porosidad y neutrón puedes elegir **Lineal**, **Logarítmica (base 10)** o **Invertida** para la curva activa. La configuración se conserva por curva del grupo mientras ese DLIS sigue abierto. En modo logarítmico, un valor mayor que cero se separa según el factor de cambio; ceros y negativos conservan sus fichas y quedan fuera del eje.

![Pista de neutrón en escala logarítmica con la lectura y sus bytes en el inspector](docs/captura-escalas.png)

![Pista espectral de IODP: HSGR, torio, uranio y potasio en el grupo 60B](docs/captura-espectral.png)

## Compilar desde el código

Usa [Rust](https://www.rust-lang.org/tools/install) 1.95 o superior y ejecuta desde la carpeta del proyecto:

```sh
cargo run --release --locked
```

Cargo deja el ejecutable en `target/release/visor-dlis` (en Windows, `target/release/visor-dlis.exe`). La compilación se hace una vez; luego el flujo de exploración se hace en la ventana. La versión probada usa el sistema gráfico local de Linux/WSLg. El CI compila en Ubuntu 22.04 (x86_64 y ARM64), Windows (x86, x86_64 y ARM64) y macOS (app universal). En Windows de 32 bits el lector limita los archivos a 128 MiB. Si se presenta en otro equipo, compila y prueba el arranque allí.

Si compilas en Linux y el arranque reclama `libxkbcommon-x11` o EGL, instala las bibliotecas de ejecución de tu distribución. En Debian/Ubuntu son `libxkbcommon-x11-0`, `libxcb-xkb1`, `libegl1` y `libegl-mesa0`. Para compilar `eframe` también suelen hacer falta las cabeceras de X11 y `libxkbcommon`.

## Para estudiar o continuar

| Si quieres… | Abre… |
| --- | --- |
| Empezar desde cero: pozo, GR, bytes, hexadecimal y Rust | [Primer laboratorio](docs/laboratorio-01.md) |
| Buscar el significado de un término | [Glosario de bolsillo](docs/glosario.md) |
| Seguir cada byte de la fila 326 y reproducir los hallazgos | [Bitácora de ingeniería inversa](docs/evidencia-dlis.md) |
| Consultar cobertura, cotejos con `dlisio` y mediciones de Rust | [Compatibilidad con el corpus DLIS](docs/compatibilidad-dlis.md) |
| Ver qué canales petrofísicos hay y qué falta para Th/U/K | [Canales petrofísicos](docs/canales-petrofisicos.md) |
| Entender los rayos gamma espectrales desde cero | [Guía espectral](docs/guia-espectral.md) |
| Entender densidad, neutrón, `%LS`, φD y el pasaporte de cálculo | [Guía densidad–neutrón](docs/guia-densidad-neutron.md) |
| Entender Vsh lineal, `GRmin`/`GRmax`, recorte explícito y su pasaporte | [Guía Vsh](docs/guia-vsh.md) |
| Revisar superficie no confiable y límites de seguridad | [Memo de seguridad](docs/memo-seguridad.md) |
| Consultar licencias del corpus y búsqueda preliminar de *prior art* | [Memo de licencias y prior art](docs/memo-licencias-prior-art.md) |
| Planificar la capa espectral, los crossplots y el cálculo verificable | [Plan de petrofísica](docs/plan-petrofisica.md) |
| Ver el backlog completo: producto, rendimiento, UX, pruebas, investigación y patente | [TASK](docs/TASK.md) |
| Ensayar la demostración de cinco minutos | [Guion de demo](docs/guion-demo.md) |
| Revisar las decisiones de arquitectura y el no-go de 3D | [Decisiones técnicas](docs/decisiones-tecnicas.md) |
| Consultar rendimiento de apertura, memoria y CPU en archivos grandes | [Rendimiento con archivos grandes](docs/rendimiento-archivos-grandes.md) |
| Comprobar la cobertura y los duplicados del corpus | [Manifiesto del corpus](docs/manifiesto-corpus.md) |
| Revisar el alcance evaluado para LAS 2.0 | [Evaluación LAS](docs/evaluacion-las.md) |
| Comparar el aporte con antecedentes publicados | [Matriz de antecedentes](docs/matriz-antecedentes.md) |
| Entender el problema real frente a Techlog, Geolog, IP y WellCAD | [Investigación competitiva](docs/investigacion-competitiva.md) |
| Revisar qué extrajo REA del binario y qué falta para auditarlo | [Evidencia REA](docs/evidencia-rea.md) |
| Generar el inventario de dependencias y hashes | [SBOM](docs/sbom.md) |
| Revisar o entregar las acciones de una sesión | [Guía de auditoría](docs/guia-auditoria.md) |
| Entender o mejorar un error del lector | [Contrato de errores](docs/errores.md) |
| Empaquetar Linux y revisar límites de distribución | [Distribución](docs/distribucion.md) |
| Crear el repo sin subir corpus, secretos ni artefactos | [Repositorio seguro y migración a Debian](docs/repositorio-seguro.md) |
| Interpretar el panel de QC, sus referencias y sus límites | [Guía de QC y unidades](docs/guia-qc.md) |
| Crear y verificar un paquete de evidencia portable | [Guía del paquete de evidencia](docs/guia-evidencia.md) |
| Llevar una curva verificada a Techlog, Geolog, IP o WellCAD | [Guía LAS](docs/guia-las.md) |
| Entender el código, archivo por archivo, y cómo explicarlo | [Guía del código](docs/guia-del-codigo.md) |
| Guardar, comparar e importar configuraciones de Vsh y φD | [Guía de curvas derivadas](docs/guia-curvas-derivadas.md) |
| Entender el plano del programa | [Arquitectura](ARQUITECTURA.md) |
| Comparar con otros visores y plantear el aporte del semillero | [Plan de investigación](docs/investigacion.md) |
| Repetir el piloto con el visor y un cuaderno de `dlisio` | [Protocolo del piloto Th–K](docs/experimentos/piloto-th-k.md) |
| Ver la maquetación editable con datos sintéticos | [Boceto de escritorio](https://www.figma.com/design/Yz9SVsKrIHeCAncjsk5nGL?node-id=4-216) |

## Cobertura y límites actuales

- DLIS v1 con etiqueta `RECORD`, hasta 512 MiB y ocho millones de filas indexadas por archivo (128 MiB en la compilación de Windows de 32 bits). Admite registros lógicos segmentados y conserva sus posiciones físicas.
- Ejes `BOREHOLE-DEPTH` y `TIME`; curvas escalares `FSINGL`, `FDOUBL`, `SSHORT`, `SNORM`, `SLONG`, `USHORT`, `UNORM` y `ULONG`. Las unidades se muestran tal como están declaradas.
- Los canales vectoriales de ancho fijo se delimitan para poder graficar los escalares vecinos. Quedan fuera las imágenes y formas de onda, los ejes implícitos, los envoltorios TIF y los cambios de esquema `UPDATE`. Se informa cuando se omiten registros privados cifrados; no se descifran.
- Abre DLIS v1 en solo lectura. LAS y LIS son [candidatos para ampliación](docs/plan-petrofisica.md#abrir-otros-formatos); los CSV de Vsh y φD se pueden exportar y verificar, no abrir como registro.
- El cruce densidad–neutrón usa un rango visible de 1,0–3,5 g/cm³ y −15–100 %; las filas fuera se cuentan y se conservan en las pistas. La línea de matriz y la zona `NPHI < φD` son opcionales y dependen de `ρma` y `ρf` elegidos; no sombrea gas ni clasifica la roca.
- `φD` se calcula con parámetros explícitos y un pasaporte que se recalcula desde el DLIS. No es una porosidad efectiva ni reemplaza una interpretación petrofísica.
- `Vsh` lineal exige `GRmin`/`GRmax` explícitos (sin valores ocultos) y unidad declarada `gAPI` o `API`. Conserva y cuenta los valores no finitos o fuera de `0–1`, solo recorta si el usuario lo marca, y no identifica tipo de arcilla ni litología.
- La lectura de checksums sigue el apéndice E de RP66; las discrepancias se informan, no se corrigen.

## Pruebas

```sh
# Contrato sintético y formato; no necesita el DLIS.
cargo test --release --locked --no-default-features

# Caso real: requiere el archivo del semillero en archivos_dlis/.
cargo test --release --locked --no-default-features --test archivo_real -- --ignored

# Caso espectral: requiere el DLIS de IODP en archivos_dlis/.
cargo test --release --locked --no-default-features --test iodp_espectral -- --ignored
```

Hay **83 pruebas**. En cada objetivo del CI pasan 74 y quedan 9 ignoradas: las que necesitan el DLIS original del semillero. Si el original está en la raíz o en `archivos_dlis/`, las 9 también pasan y el total local es **83/83**. El CI usa el fixture CC0 del IODP versionado en `archivos_dlis/iodp-exp390-u1557d/` y ejecuta las 3 pruebas espectrales. Las del original comprueban las cuatro pistas de Colab, el caso de GR, el mapa de fila, las coincidencias con sus fuentes y offsets, el pasaporte `φD` de la fila 307, el pasaporte `Vsh` (`COMCEN.010` filas 307 y 1, `COMCEN.008` fila 325 y rechazo en `COMCEN.001` sin unidad) con rechazo de alteraciones, los CSV de φD —incluidas sus 32 filas de densidad cero—, Vsh y curva original, la plantilla Triple combo y el cotejo por lote con fichas anteriores sin versión. La prueba espectral recorre Th/U/K, el cociente `HTPR` en todas las filas, HCGR, las fichas, la pista HNGS y `Vsh` sobre `HSGR`. Las sintéticas cubren campos partidos, sucesores incorrectos, límites de `Vsh`, la curva original, CSV vacío, truncado, cabecera alterada, esquema o versión desconocidos, lote mixto, registros privados omitidos y 1.215 aperturas RP66 sin pánico. El gestor de curvas se probó en la ventana con dos versiones de φD cotejadas, copia/importación del texto y resumen de la curva. El QC y la ficha de unidad se probaron en la ventana sobre RHOB y en IODP sobre HFK. El paquete de evidencia se probó por CLI con 585 filas, un CSV alterado y un directorio duplicado. El LAS 2.0 se convirtió desde el CSV de Vsh y `lasio` leyó 585 muestras con `NULL -1.0E30`. El QC cubre gamma, densidad, neutrón, K, DT, resistividad, PEF y caliper; el panel de canales vectoriales muestra la dimensión de `S1SP` (254 elementos), la auditoría registra abrir/vista/verificaciones y el SBOM genera el inventario del árbol fuente. Las 11 pruebas de errores cubren archivos vacíos, truncados, sin cabecera, con representación no soportada y filas fuera de rango. Las 5 de flujo completo encadenan CSV, paquete y LAS; las 2 espectrales comprueban las variantes `MSGR/PSGR` y `MCGR/PCGR`.
