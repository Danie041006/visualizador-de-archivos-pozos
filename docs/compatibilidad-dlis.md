# Compatibilidad del visor con el corpus DLIS

**El lector abrió 142 de 146 archivos de campo (97,3 %), frente a 28 de los 145 de entonces (19,3 %).** Se considera abierto un archivo con al menos un grupo de curvas graficable y un recorrido físico correcto hasta el final. El resultado describe los archivos disponibles, no la cobertura de todos los DLIS ni el número de pozos independientes.

## Censo de apertura

| Fuente | Archivos | Antes | Ahora |
| --- | ---: | ---: | ---: |
| Original del semillero | 1 | 1 | 1 |
| Volve | 137 | 27 | 134 |
| Fallon FORGE 21-31 | 4 | 0 | 4 |
| Utah FORGE 58-32 | 2 | 0 | 2 |
| Utah FORGE 16A(78)-32 | 1 | 0 | 0 |
| IODP Expedition 390, U1557D | 1 | 0 | 1 |
| **Campo** | **146** | **28** | **142** |
| Datos del repositorio de pruebas de `dlisio` | 158 | 0 | 1 |

El visor de campo pasó de **74 a 295 grupos**, con **3.983.036 filas** indexadas en la versión actual. Once grupos tienen eje `TIME`. La inspección física encontró segmentos encadenados en **118 archivos de campo**, entre ellos los cuatro de Fallon, los tres de Utah y el archivo espectral de IODP. Las 142 huellas del lector coinciden con el [inventario de procedencia](../archivos_dlis/README.md). Por separado, el lote de `dlisio` trae 32 entradas que su inventario también reporta como error y 125 que acepta para el censo de metadatos pero que el visor aún no grafica, por ejemplo por envoltorio TIF, eje implícito o falta de curvas compatibles. La entrada de prueba abierta, `206_05a-_3_DWL_DWL_WIRE_258276498.DLIS`, tiene dos grupos útiles por tiempo.

**Cuatro archivos de campo quedaron fuera.** Tres `WL_RAW_AAC_MWD` de Volve tienen datos de forma vectorial junto a su eje, sin otra curva escalar para graficar en los grupos con datos. En el USIT de Utah 16A, el registro visible de `0x525FD4` declara 8.192 bytes y quedan 8.024; `dlisio` también reporta truncamiento. La [procedencia](../archivos_dlis/_procedencia/FUENTES.md) registra que la copia coincide con el CRC-32 del miembro ZIP. Eso conserva la identidad de la distribución; el origen del truncamiento sigue sin determinarse.

## Evidencia y decisiones del lector

[Bundle REA exportado](rea-corpus-dlis.json). REA fija identidad y ventanas físicas; `inspect_byte_entropy` no decodifica DLIS ni demuestra cifrado. La interpretación de cabeceras, dimensiones y valores se cotejó con lecturas directas y `dlisio` 1.0.5.

| Caso | Observación física y comprobación | Evidencia REA |
| --- | --- | --- |
| Fallon `DM9E-00185…TCOM…` | El `CHANNEL` empieza en `0x17CA0` con `03 B0 A0 03` y sigue en `0x18054` con `1F FC E0 03`. En `10B`, dos canales vectoriales ocupan sus bytes. El escalar `TENS` de la fila 1 está a `+1208` del eje: `45 17 F0 00` en `0x23C97`, **2.431 lbf**. `CALI` en esa fila vale `−999,25 in`; no se le atribuye el significado del caso original. | `ev_d8421bf20aa1436bc3ac7a30b1e57d58b91ea512ff5c10ec99cb9898f9de6750` |
| Utah `…FMI_HD_7440_7550ft_Run2.dlis` | El `FDATA` de `1B` empieza en `0xF544`, cruza la cabecera visible de `0x10050` y sigue desde `0x10054`. `TENS` de la fila 1 queda en el sucesor: `45 2D E3 1A` en `0x100DA`, **2.782,19384765625 lbf**. La posición del canal dentro de la fila no equivale a una suma de offsets físicos si hay un salto. | `ev_5224bdfeb96e700df4e20cc1f0614bb78fb0720df4a324d0d2f1e595123122f3` |
| Volve `15_9-F-1 A / WLC_PETROPHYSICAL_COMPOSITE_1.DLIS` | `DEPTH` es `SLONG`, en `mm`. En el primer `FDATA` (`0x148E`), `00 26 31 58` en `0x1497` son **2.503.000 mm**. El visor conserva el entero y su unidad. | `ev_8a7b5788e07205e9fae91112cba0a0a0b59c4ad4543e2cb8294d424f2d8d00c4` |
| Fallon `…Sta001_station_8120.dlis` | El grupo `200T` declara `TIME` en `ms`. Primera fila: `42 8E 00 00` en `0x8E88` son **71 ms**; `ETIM` se guarda en `0x8E8C` como `3D 91 68 89`, **0,07100016623735428 s**. | `ev_8e3b30db4941c02bcc922f2948d4c96c4a94072d8fa7929053fdf9f3f601bd09` |
| Volve `…CCL-GR-PERF_2013-09-30_1.DLIS` | `04 CC 99 84` en `0x8CE4` identifica un registro explícito privado con bandera de cifrado. Se omite su cuerpo. El `GR` de `60B`, fila 1, está en un `FDATA` público: `41 FB 8B 5A` en `0x91BF`, **31,443042755126953 gAPI**. Siete archivos Volve contienen esta combinación de datos legibles y registros privados omitidos. | `ev_238069f932c473d465e7e51749b11c21b0d15d574964368ee977db4eee3f0198` |
| Volve `…CAL-CCL-ELEM-FLOW-GR_2015-10-27_11.DLIS` | El valor `CCLC` de `10B`, fila 1, cruza dos registros visibles: **`BD`** en `[0x2604F, 0x26050)` y **`57 D1 EC`** en `[0x26058, 0x2605B)`. Es **−0,05269043147563934 V**. Los ocho bytes intermedios son cabeceras. `SOURCE` declara `TOOL PSPT [58,0]` mediante un `OBJREF` en `0x1D45B`, con bytes `04 54 4F 4F 4C 3A 00 04 50 53 50 54`. | `ev_eac2b42a78c2c77fcc37867dc1e5fc5ba07a621121a97b30f6b78bfc7df5b60b` |
| Utah `…R3A_USIT_Main_.dlis` | `20 00 FF 01` en `0x525FD4`; faltan **168 bytes** para completar el registro visible declarado. | `ev_76b844c8b865a8cc5042c0c3d97c1e992567c30f0d9f984d86467ad69ce1fb6f` |

[RP66 v1 §2.2.2](https://energistics.org/sites/default/files/RP66/V1/rp66v1_sec2.html) define la cadena de segmentos y qué bytes pertenecen al cuerpo. El lector valida predecesor, sucesor y tipo, controla los límites físicos y conserva los intervalos que aportan bytes. [§4.1.5 y §4.4.3](https://energistics.org/sites/default/files/RP66/V1/rp66v1_sec4.html) delimitan una fila por `FDATA` y el tamaño de un canal por sus dimensiones. [§5.5–5.7](https://energistics.org/sites/default/files/RP66/V1/rp66v1_sec5.html) definen el orden de los canales, el primer canal como índice cuando se declara y la referencia `SOURCE`. El formato del tráiler y el [apéndice E](https://energistics.org/sites/default/files/RP66/V1/rp66v1_appe.html) permiten comprobar las sumas anunciadas sobre los bytes físicos, incluidos los cifrados cuando corresponda.

**Qué se verificó.** El cotejo independiente decodificó los **295 grupos** de campo graficados. Contrastó el número de filas y las representaciones; en la primera, la central y la última fila de la primera y última curva graficable de cada grupo cotejó **1.704 muestras**. Usó el índice de `dlisio` para localizar el `FDATA`, reconstruyó los intervalos físicos y comparó `FRAMENO`, offsets, bytes y valores de ambos lectores. Dos muestras del muestreo cruzaron segmentos. Las pruebas sintéticas cubren también un `FRAMENO` y un eje partidos, y rechazan un intervalo omitido en una ficha.

**Qué sigue abierto.** Los vectores, las imágenes, los ejes implícitos y las actualizaciones de esquema quedan fuera de la gráfica; los campos de longitud variable sin esquema compatible tienen su diagnóstico. La pista HNGS dedicada sigue en el backlog. El cotejo de valores fue por muestreo. Las pistas conservan las unidades declaradas; el cruce Th–K lleva `HFK` a `%` solo con una unidad compatible. El cruce densidad–neutrón de `COMCEN.010` usa un rango visible documentado; la línea de matriz y la zona `NPHI < φD` son opcionales y dependen de parámetros del usuario. No sombrea gas ni lo identifica. Las filas fuera del rango se cuentan y se conservan en las pistas. La lectura no infiere calibración, significado de valores de relleno, fecha absoluta de las lecturas `TIME` ni historia de adquisición. El `SOURCE` es la referencia inmediata que declaró el productor.

## Rendimiento en Rust

El índice de apertura deja de guardar una primera lista completa de filas y usa offsets de 32 bits dentro del límite de 512 MiB. Los escalares contiguos se prestan desde los bytes en memoria. El perfil recorre los números y construye las mismas bandas de mínimos y máximos; pide los bytes de evidencia al entrar a una muestra. La búsqueda de coincidencias contrasta vistas de bytes sin crear fichas intermedias.

Medianas en **Linux aarch64 / Qualcomm Oryon**, Rust 1.95.0, `--release --locked --no-default-features`. Antes y después se ejecutaron en procesos separados, alternando el orden y calentando la caché de archivos. En el original se hicieron siete pares, en los 28 archivos comunes se hicieron cinco y en los 303 se hicieron tres. RSS es el máximo observado del proceso en cada ejecución.

| Trabajo medido | Antes | Ahora |
| --- | ---: | ---: |
| Abrir el original, con SHA-256 | 302,80 ms | 280,67 ms |
| Recorrer seis veces las cuatro curvas de Colab (3.392.616 valores) | 397,29 ms | 34,96 ms |
| 80 búsquedas exactas de `COMCEN.008 / GR` | 90,54 ms | 9,51 ms |
| RSS máximo del proceso con el original | 54,1 MiB | 44,5 MiB |
| Abrir los mismos 28 archivos, tiempo transcurrido | 989,89 ms | 984,99 ms |
| Intentar los 303 archivos de la medición, tiempo transcurrido | 1,66 s | 10,01 s |

El recorrido de valores fue **11,4 veces más rápido** y la búsqueda **9,5 veces más rápida** en esa carga; son tiempos del lector, no del dibujo de la ventana. El lote de 28 archivos comunes tardó prácticamente lo mismo. El recorrido total ahora abre 114 entradas más y llega a archivos más grandes; su RSS máximo pasó de 118,6 a 283,1 MiB. El lector mantiene en RAM la instantánea del archivo cargado para que los offsets y bytes correspondan a su huella. La medición se hizo con 303 archivos; el corpus actual tiene 304 y el caso espectral de IODP abre en menos de 100 ms.

## Cinco ejercicios en el visor

1. **Tiempo en Fallon.** Abre `Forge_21-31_Temp_Pressure_Survey_ConCu_R04_Sta001_station_8120.dlis` del grupo `fallon-forge-21-31`. En `200T / lógico 1`, curva `ETIM`, fila 1, lee **Tiempo (TIME): 71 ms** y **ETIM: 0,071 s**. Cambia a **Perfil completo**, haz clic en un punto y comprueba que el inspector salta a su fila en **Tramo**. Observa que `TDEP` es otra curva; el eje de este grupo es `TIME`.
2. **Una muestra partida en Volve.** Abre `archivos_dlis/volve/Well_logs_pr_WELL/15_9-F-11 B/10.PRODUCTION LOGS/RAW/WL_RAW_PROD_CAL-CCL-ELEM-FLOW-GR_2015-10-27_11.DLIS`. Elige `10B / lógico 1`, `CCLC`, fila 1. **Bytes originales** muestra `BD 57 D1 EC` y los dos intervalos de la tabla. Pulsa **Copiar ficha → Verificar ficha**, pega y verifica. Si reemplazas el segundo intervalo por otro, aunque conserves los cuatro bytes escritos, el visor rechaza la ficha.
3. **Espectro en IODP.** Abre `archivos_dlis/iodp-exp390-u1557d/390-U1557D_TripleCombo_011PUP.DLIS`. Elige `60B / lógico 1` y pulsa **Espectro HNGS**: se abren `HSGR`, `HTHO`, `HURA` y `HFK`. En **Th–K**, elige la fila 1 con **Ir a fila**: `HTHO` muestra `40 29 70 7F` en `0x548E3` y `HFK` `3C 37 E5 92` en `0x548EB`; el eje usa **1,122417 %** de K. Usa los dos botones de copia para cotejar las fichas por separado. En la fila 816 se conserva y se señala `HURA` negativa. La [guía paso a paso](guia-espectral.md#6-cómo-usarlo-en-el-visor) explica qué significa cada valor.
4. **Densidad–neutrón en el original.** Abre `archivos_dlis/1API_0001__PR_1API_0001__PR.dlis` y pulsa **Caso densidad–neutrón**. Se abre `COMCEN.010 / lógico 9` con `RHOB` y `NPHI` y el cruce. La fila 1 guarda **2,482999802 g/cm³** en `0x11A4A26` (`40 1E E9 78`) y **12,069999695 %LS** en `0x11A4A2E` (`41 41 1E B8`). Escribe `307` y pulsa **Ir a fila**: **2,501999855 g/cm³** (`40 20 20 C4` en `0x11AC7DD`) y **3,190000057 %LS** (`40 4C 28 F6` en `0x11AC7E5`). Copia las dos fichas por separado y verifícalas. Las 32 filas con `RHOB = 0` no se dibujan en el cruce, pero siguen en las pistas.

Con caliza (2,71 g/cm³) y fluido (1,00 g/cm³), la misma fila 307 muestra **φD = 0,121638 v/v · 12,164 %**. Activa **Línea de matriz** y **Zona de separación** para ver la referencia condicionada. Pulsa **Copiar pasaporte φD** y pégalo en **Verificar ficha**: debe decir que coincide y recalcular el resultado. Cambia un decimal del resultado en el portapapeles y vuelve a verificar: debe rechazarlo. La [guía densidad–neutrón](guia-densidad-neutron.md) explica `%LS`, el eje invertido, `φD`, el pasaporte y qué no se puede concluir.

5. **Vsh lineal en `COMCEN.010` (sin usar la fila 326 de `COMCEN.008`).** En el mismo grupo `COMCEN.010 / lógico 9`, elige `GR` (`gAPI`), escribe `20` en `GRmin` y `150` en `GRmax` en el panel **Cálculo Vsh (índice lineal)**. En la fila 307 (25,399998 gAPI, `41 CB 33 32` en `0x11AC7CD`) calcula **Vsh = 0,041538 v/v · 4,154 %** y cuenta las 65 filas con `GR = 0` (`< 0 v/v`). En la fila 1 (168,299988 gAPI, `43 28 4C CC` en `0x11A4A16`) conserva **1,140769 v/v** salvo recorte explícito. Copia el pasaporte con **Copiar pasaporte Vsh**, verifícalo y comprueba que rechaza alteraciones; en `COMCEN.001 / GR` (sin unidad) el visor deshabilita `Vsh`. Consulta la [guía Vsh](guia-vsh.md).

**CSV de Vsh:** se exportó `COMCEN.010 / GR` desde el escritorio en Linux/X11, a **1.200 × 805** y **810 × 610**. `verificar_vsh` aceptó las 585 filas y rechazó una copia con los bytes de GR de la fila 307 alterados. `dlisio==1.0.5` cotejó los 585 valores de GR, eje y `FRAMENO`; el cálculo independiente con 20 y 150 coincidió en las 585 filas. [Pasos y comando](guia-vsh.md#5-exportar-y-verificar-el-grupo).

**CSV de φD y lote:** se exportó `COMCEN.010 / RHOB` desde la ventana del cruce; las 585 filas conservaron la lectura y los bytes, las 32 con `RHOB = 0` quedaron con `rhob_no_positiva` y la porosidad vacía. El cotejo por lote aceptó ese CSV y el de Vsh, y rechazó una copia con un byte alterado con el byte exacto de la diferencia. Los textos nuevos (`Versión: 1`) y los anteriores sin versión verificaron; una versión desconocida se rechazó.

**Historial en Linux/X11:** en `COMCEN.010 / GR`, fila 307, se guardó `GRmin 20` / `GRmax 150`; al cambiar `GRmin` a 30 el historial conservó el cálculo anterior y **Restaurar** devolvió `0,041538 v/v`. En φD, se guardó `ρma 2,71` / `ρf 1,00`, se cambió el preset a arenisca (`0,089697 v/v`) y **Restaurar** devolvió `0,121638 v/v`. El historial de Vsh se conserva mientras la curva siga activa; el de φD, mientras el cruce esté abierto.

**Robustez:** `tests/robustez.rs` cubre título o campo faltante, versión desconocida, texto extra, archivo inexistente, CSV vacío o truncado, cabecera alterada y lote mixto. `tests/rp66_propiedades.rs` hace 1.215 aperturas con datos sintéticos, entre ellos cabeceras y atributos truncados. Las aperturas devuelven `Result` sin pánico en esta prueba. Estas pruebas no necesitan X11 ni el corpus.

**Cotejo HTPR en IODP:** `dlisio==1.0.5` confirmó en las 816 filas de `60B` valores de HTPR dentro de 0,0001 ppm/% respecto al cociente `HTHO / (HFK × 100)`. La diferencia absoluta máxima fue de 0,000000209 ppm/%. La prueba Rust recorre las mismas filas desde el lector del visor. [Pasos del ejercicio](guia-espectral.md#6-cómo-usarlo-en-el-visor).

**Escritorio, IODP `60B`:** se alternó HSGR/HCGR, se cotejó `HTPR` desde el cruce y **Verificar ficha** confirmó `40 16 F5 A0` en `0x54943` (fila 1). La pista y el cruce conservaron `HURA = −0,088282 ppm` en la última fila. **Exportar curva original** guardó 816 lecturas de `HTHO`; el lote cotejó todo el CSV y se confirmaron los bytes `40 29 70 7F` en `[0x548E3, 0x548E7)`.

**Pistas densidad–neutrón:** al abrir el caso `COMCEN.010` se comprobó en X11 que la escala de `NPHI` es invertida desde el primer uso. La fila 1 conserva los bytes `41 41 1E B8` en `0x11A4A2E`.

**Triple combo en Linux/X11:** en `COMCEN.010` la plantilla abrió `GR`, `RHOB` y `NPHI` en tres pistas con el mismo eje. La fila 307 mostró `GR = 25,399998 gAPI` con bytes `41 CB 33 32` en `0x11AC7CD`, `RHOB = 2,502` y `NPHI = 3,19 %LS` con la pista invertida. [Captura](captura-triple-combo.png).

**Curvas derivadas en Linux/X11:** se guardó una configuración φD con caliza y una segunda versión con arenisca. En la fila 307 el gestor mostró **0,121638** y **0,089697 v/v** junto a la misma lectura `RHOB = 40 20 20 C4`, sin perder la evidencia. Cada versión exportó y verificó sus 585 filas; `verificar_lote` aceptó ambos CSV. También se probaron renombrar, quitar una versión y quitar la configuración. [Captura del gestor](captura-derivadas.png).

**Paquete de evidencia en CLI:** se empaquetó el CSV de Vsh de `COMCEN.010` (585 filas). El manifiesto declaró `sha256_dlis = 0719…fbf6`, `sha256_csv = 6e7cd428ad76f2ac0454601b7bd6e536682f2c940056773c8ba040942dc2ab8e`, 585 filas, esquema `visor-dlis-vsh-1` y parámetros `grmin=20;grmax=150;recorte_0_1=false`. `verificar_evidencia` aceptó el paquete. Un salto de línea añadido al CSV produjo **«El SHA-256 del CSV no coincide con el manifiesto»**. Un segundo empaquetado en el mismo directorio fue rechazado. [Guía del paquete](guia-evidencia.md).

**Guardar auditoría en Linux/X11:** **Guardar auditoría** abrió el diálogo, guardó `auditoria.csv` y mostró **«Auditoría guardada»**. El archivo contenía la cabecera `hora_unix,archivo,sha256,accion,detalle` y las filas `abrir` y `vista` con el hash del original. La prueba también confirmó que el destino no se sobrescribe. [Guía de auditoría](guia-auditoria.md).

**Errores accionables:** `tests/errores.rs` cubre 11 casos sintéticos: archivo vacío, demasiado pequeño, sin etiqueta DLIS, truncado, sin cabecera lógica, FDATA sin FRAME, FRAME sin eje/canales, representación no soportada, grupo sin curvas, UPDATE y fila fuera de rango. Los mensajes conservan offsets y añaden una acción. Las pruebas de archivo real y de registros privados siguen pasando.

**Variantes espectrales:** en IODP `60B`, fila 1, el lector localiza `HSGR 34,2636147` con `MSGR 30,964346` y `PSGR 37,562881`, y `HCGR 28,780748` con `MCGR 18,473431` y `PCGR 39,088066`. La cabecera de la pista central muestra las variantes de la fila seleccionada; no las convierte en error absoluto. [Guía espectral](guia-espectral.md).

**Paquete Linux final:** `scripts/empaquetar-linux.sh` generó `visor-dlis-0.1.0-linux-aarch64.tar.gz` (5.662.631 bytes, SHA-256 `9492541afe2012898d702519bcd36b8bdf6b9e6022b2a8d32d63f2bc336b2278`) con 9 archivos y sin DLIS/corpus. `scripts/verificar-paquete.sh` validó el tar, el SHA-256 externo e interno, el ELF AArch64 y la `NOTA-LICENCIA.txt`. El arranque local se mantuvo activo 8 s con el runtime gráfico del proyecto (`timeout` 124); no es una prueba en una máquina limpia. [Distribución](distribucion.md).

**CI multiplataforma:** el 9 dic 2026 se ejecutó el workflow sobre `357f196` ([run 48204499862](https://github.com/Danie041006/visualizador-de-archivos-pozos/actions/runs/48204499862)). Los cuatro trabajos terminaron en verde: Linux x86_64, Windows x86_64, macOS ARM64 y macOS Intel, cada uno con **70 pruebas y 12 ignoradas**, 0 fallos. Los artefactos se descargaron y verificaron: paquete Linux x86_64 de 5.858.238 bytes (SHA-256 `0a324d00f4e57a99e9bd4a797b14c06e394947f37deead6d8d9e08b21151747a`, binario `dc63758d…375c`), `.exe` PE32+ x86-64, Mach-O arm64 y Mach-O x86_64. La interfaz **no** se abrió en CI y sigue pendiente la prueba en una máquina limpia. La ejecución anterior (run 47910427306, commit `129e38d`) validó la base. [Distribución](distribucion.md).

**Auditoría de sesión en Linux/X11:** **Copiar auditoría** generó un CSV con `hora_unix = 1796668362` y dos filas: `abrir` con el nombre y SHA-256 del original, y `vista` con **COMCEN.008 / lógico 7 · GR · fila 325**. El mismo botón mostró **«Auditoría copiada al portapapeles»**. No se registró una verificación en esa prueba; la prueba sintética cubre el caso aceptado. [Guía de auditoría](guia-auditoria.md).

**SBOM del árbol fuente:** `scripts/sbom.sh` generó `visor-dlis-sbom.txt` (22.837 bytes) con `cargo tree --locked`, `cargo_lock_sha256 = 54eb2a25a643484d32807eb87ab3f24bf1228ca7b608bfe78544636988508ae9` y `binario_sha256 = e50478de5357efd1817cd6fc4a6bafa27fd9fc97a5233b20d50dc8a0273cc425` para el binario de ese momento. El informe y su `.sha256` (`9bcb905842b4386c71ccf5e20d89942d6bae44ed07f30d401a073c06f42ca4ec`) quedaron en `target/sbom/`. No sustituye `.dep-v0`; el binario sigue sin declarar dependencias. [SBOM](sbom.md).

**Canales vectoriales en Linux/X11:** en IODP `60B` el inspector mostró **Dimensión: escalar** para `HSGR` y un panel **Canales vectoriales (4)**. `S1SP` apareció con dimensión `[254]`, 254 elementos, `SNORM`, código, offset, unidad, origen/copia y `SOURCE`. Los vectores no se grafican como curvas escalares, pero sus metadatos quedan visibles. [Guía de QC](guia-qc.md).

**LAS 2.0 para handoff:** el CSV de Vsh de `COMCEN.010` se convirtió con `csv_a_las`. El LAS resultante conservó 585 filas, `DEPT.m`/`VSH.v/v`, `STRT 3954.0668`, `STOP 4043.0684`, `STEP 0.1524`, `NULL -1.0E30` y la cabecera de procedencia. `lasio` leyó las 585 muestras y los mismos valores. La cabecera se transliteró a ASCII (`GR | origen 0 | copia 1`, `Vsh = (GR - GRmin) / ...`). El LAS no conserva offsets por fila; el CSV y el paquete siguen siendo la evidencia. [Guía LAS](guia-las.md).

**Paquete de evidencia en el escritorio:** en Linux/X11 se exportó la curva original `GR` de `COMCEN.008` (4.758 filas), se pulsó **Crear paquete de evidencia**, se eligió una carpeta vacía y el aviso mostró **«Paquete guardado»**. El manifiesto declaró `sha256_csv = 6528b09b40d375e9305506ab58d61d4d3c46af7434e2926baafc44851216fec0` y `verificar_evidencia` aceptó las 4.758 filas. [Guía del paquete](guia-evidencia.md).

**QC y unidades en Linux/X11:** en `COMCEN.010 / RHOB`, fila 307, el panel mostró **585 filas**, **32 ceros**, **0 negativos**, **97 filas fuera de la referencia** de 1,80–3,05 g/cm³ y un rango observado de **0–2,727 g/cm³**. Las primeras señales fueron las filas 417–419 (`1,769`, `1,767`, `1,774`) con bytes `3F E2 6E 98`, `3F E2 2D 0E` y `3F E3 12 6E`. **Copiar QC** incluyó 20 filas con offset. **Copiar ficha de unidad** conservó `RHOB = 2,501999855 g/cm3`, bytes `40 20 20 C4` en `0x11AC7DD` y «sin conversión aplicada». La conversión de `HFK` se verificó en IODP con `K (%) = HFK × 100`, factor `×100`, `1,122416742 %` y bytes `3C 37 E5 92` en `0x548EB`. [Guía de QC](guia-qc.md) · [Captura](captura-qc.png).

**Persistencia y resumen en Linux/X11:** una configuración φD se copió como texto `visor-dlis-derivadas-1` con el SHA-256 y la identidad de `COMCEN.010`/`RHOB`. Después de quitarla, se pegó el texto en **Importar configuraciones** y el gestor respondió **«1 configuraciones cargadas»**. El botón **Resumen** copió: 585 filas, 553 resultados finitos, 32 sin cálculo, 5 fuera de 0–1 y rango `−0,00994138 .. 0,740935766 v/v`, con la primera y la última fila y sus bytes.

**Escalas por pista en Linux/X11:** en `COMCEN.010 / NPHI` se alternó **Lineal**, **Invertida** y **Logarítmica (base 10)** en tramo y perfil completo. La pista cambió de orientación y de espaciado, mientras la lectura `12,069999695 %LS` y sus bytes `41 41 1E B8` en `0x11A4A2E` siguieron en el inspector. La [captura](captura-escalas.png) muestra la escala logarítmica.

**Aceptación gráfica en Linux/X11 (1.200 × 805):** el clic en el perfil de Fallon volvió a **Tramo** con la fila 5.693. La ficha de Volve pasó el cotejo y el visor rechazó la versión con el segundo intervalo desplazado un byte. En el original se vieron las cuatro pistas de Colab en **Perfil completo**; **Ir a la muestra coincidente** llevó a `COMCEN.011 / GR`, fila 326, con offset `0x11BD671` y mapa de 48 bytes. En la [copia de control](evidencia-dlis.md#control-un-byte-en-la-última-fila), el lector optimizado y `dlisio` eliminaron solo la coincidencia de `GR`; `CALI` y `TENS` conservaron las suyas. El botón **Espectro HNGS** abrió `HSGR`, `HTHO`, `HURA` y `HFK` en IODP `60B`; la captura está en [`captura-espectral.png`](captura-espectral.png).

**Cruce Th–K en Linux/X11:** se probó el clic sobre un punto y el salto a las filas 208, 609 y 816. Las fichas de `HTHO` y `HFK` de la fila 208 verificaron; cambiar un byte de texto hizo fallar el cotejo. En copias de control con la unidad de `HFK` editada, `%` se dibujó sin factor y `ppm` dejó el cruce oculto. La [captura de la fila 1](captura-th-k.png) muestra las dos lecturas.

**Cruce densidad–neutrón en Linux/X11:** se probó el caso `COMCEN.010` con las filas 1, 307 y 585. Las fichas de `RHOB` y `NPHI` de la fila 307 verificaron; cambiar un byte de la ficha de `NPHI` hizo fallar el cotejo. El cruce dibujó 553 de 585 filas y conservó las 32 con `RHOB = 0` en las pistas. El pasaporte φD de la fila 307 verificó y recalculó `0,121638 v/v`; cambiar el resultado o `ρma` en el texto hizo fallar el cotejo. La ventana se probó en **1.200 × 805** y **810 × 610**. La [captura de la fila 307](captura-phi-d.png) muestra la línea de matriz, la zona de separación y el cálculo.

## Reproducir desde la raíz del proyecto

```sh
sha256sum -c --quiet archivos_dlis/_procedencia/SHA256SUMS
cargo build --release --locked --no-default-features --example auditar_corpus

find archivos_dlis -type f -iname '*.dlis' -print0 | sort -z |
  xargs -0 target/release/examples/auditar_corpus censo > /tmp/censo-dlis.tsv

find archivos_dlis -path 'archivos_dlis/dlisio-pruebas' -prune -o \
  -type f -iname '*.dlis' -print0 | sort -z |
  xargs -0 target/release/examples/auditar_corpus cotejo > /tmp/cotejo-dlis.tsv

python docs/cotejar-corpus.py /tmp/cotejo-dlis.tsv  # Python con dlisio==1.0.5
target/release/examples/auditar_corpus medir archivos_dlis/1API_0001__PR_1API_0001__PR.dlis
cargo test --release --locked --no-default-features -- --include-ignored
```

`medir` imprime tres tiempos en microsegundos: apertura, recorrido de valores y coincidencias. Para contrastar con la revisión anterior, usa el mismo `open_dlis` de esa revisión, su `Session::read_samples` en bloques de 4.096 filas para el recorrido y la misma búsqueda repetida 80 veces. Las huellas de los archivos fuente de la línea base son `042aa0664ee75e1a89c37b62c951b3e0f08b8166ade8e6d690cd94401522fa32` (`src/dlis.rs`) y `285eac4794a17212678ee36be3060f248c713f2f4ba5528d05bfcbc0a233c44c` (`src/rp66.rs`). Para la comparación de memoria, mide cada ejecución aparte (`ru_maxrss` en KiB en Linux). El corpus se abre en solo lectura.
