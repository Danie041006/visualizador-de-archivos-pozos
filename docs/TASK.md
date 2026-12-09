# TASK — Plan de trabajo para llevar el visor a producto e investigación

**Propósito:** reunir todo lo que falta para que el proyecto no sea solo “un visor que abre DLIS”, sino una herramienta de **petrofísica verificable**, con rendimiento medible, explicaciones comprensibles, UX cuidada, validación con usuarios y una evaluación seria de investigación y patentabilidad.

**Regla de oro:** primero correcto y funcional; después rápido; después explicable; al final, bonito. La estética no debe tapar una unidad mal convertida ni un offset mal calculado.

## Cómo usar este documento

- `P0` bloquea la corrección o la demo espectral.
- `P1` es la siguiente capa funcional.
- `P2` mejora la experiencia y la adopción.
- `P3` es exploratorio o de largo plazo.
- `Esf.`: `S` una sesión corta, `M` una o dos sesiones, `L` varias sesiones.
- `☑` hecho, `◐` parcial, `☐` pendiente.

No se debe abrir una tarea de UI “bonita” si antes no está cerrada la tarea funcional que muestra el dato correcto.

## 1. Estado de partida

| Área | Estado |
| --- | --- |
| Lector DLIS v1, segmentos múltiples, ejes de profundidad y tiempo | ☑ |
| Escalares `FSINGL`, `FDOUBL`, `SSHORT`, `SNORM`, `SLONG`, `USHORT`, `UNORM`, `ULONG` | ☑ |
| Vectores delimitados para no desalinear curvas | ☑ |
| Evidencia por muestra: registro visible, segmento, offsets, bytes, intervalos partidos | ☑ |
| Ficha verificable y rechazo de fichas alteradas | ☑ |
| Búsqueda exacta de series con procedencia | ☑ |
| Corpus de 304 archivos, 304 SHA-256, procedencia y licencias | ◐ (licencias registradas; faltan confirmaciones de derechos del original y revisión de Volve) |
| Cobertura de campo: 142/146 archivos, 295 grupos | ☑ |
| Rendimiento base: 35 ms de recorrido y 9,5 ms de búsqueda en el original | ☑ |
| DLIS espectral público incorporado y probado con el lector | ☑ |
| Diccionario de familias, unidades y QC | ◐ (familias base, HNGS y densidad–neutrón; QC en gamma, densidad, neutrón, K, DT, resistividad, PEF y caliper; faltan unidades finas) |
| Pista espectral, crossplots y cálculo con pasaporte | ◐ (cruces Th–K y densidad–neutrón, escalas por pista, pasaportes y CSV verificables de `φD` y `Vsh`, cotejo por lote, gestor de versiones, resumen de curva y persistencia explícita por texto; QC por familia en gamma, densidad, neutrón, K, DT, resistividad, PEF y caliper; metadatos de canales vectoriales y auditoría de sesión; faltan el visor de espectros S1SP/S2SP y las preferencias persistentes (G15)) |
| UX explicativa, onboarding y ayuda contextual | ☐ |
| Distribución Linux/Windows/macOS | ◐ (matriz de 6 objetivos en verde, run 48230045412; paquetes generados; pendiente máquina limpia y arranque de ventana en Windows/macOS) |
| Estudio con usuarios, publicación y evaluación de patente | ◐ (protocolo y cuaderno del piloto preparados; falta medir con participantes) |

**Primer corte (2026-12-05):** B01–B03 completadas (archivo IODP, procedencia, inventario de 304 archivos); E01 base y G01 parcial (botón **Espectro HNGS** con HSGR/Th/U/K); G03 completada (crossplot Th–K con K % y clic a la fila); G08 parcial (filtro de canales por nombre, unidad o familia); I02 con `tests/iodp_espectral.rs`; guía didáctica en `docs/guia-espectral.md`; captura en `docs/captura-espectral.png`. La vista dedicada, el QC de unidades y el glosario dentro de la app siguen pendientes.

**Actualización (2026-12-07):** G01 quedó completa con HSGR/HCGR; el glosario está en la guía y el gestor de curvas derivadas permite versionar y comparar φD/Vsh. La persistencia entre aperturas, el visor de espectros y el QC fino siguen pendientes.

**Seguimiento:** G03 completada para HNGS. El cruce valida las unidades, permite elegir una fila sin cerrar la gráfica y copiar una ficha por cada entrada (`HTHO` y `HFK`). I02 comprueba las lecturas espectrales y el rechazo de una ficha alterada. K02–K05 cuentan con un [piloto preparado](experimentos/piloto-th-k.md) para la tarea de recuperación y explicación de `HFK`.

**Corte densidad–neutrón:** G02 y G04. **Caso densidad–neutrón** abre `COMCEN.010` con `RHOB` y `NPHI`; el cruce usa el eje del neutrón invertido, color por profundidad y un rango visible documentado. Las fichas de ambas entradas se verifican y una alteración se rechaza. Las 32 filas con `RHOB = 0` se conservan en las pistas. La línea de matriz y la zona `NPHI < φD` son opcionales y dependen de `ρma` y `ρf` del usuario; no se afirma gas. La [guía densidad–neutrón](guia-densidad-neutron.md) explica `%LS`, `φD`, el pasaporte y los límites de la interpretación.

**Corte φD:** F03 y parte de F02/F09/G12. El visor calcula `φD = (ρma − RHOB)/(ρma − ρf)` con presets de caliza, arenisca y dolomía. **Copiar pasaporte φD** incluye fórmula, parámetros, lectura original, bytes, offset, registro y sumas de control; **Verificar ficha** lo recalcula desde el archivo y rechaza un resultado, un parámetro o un byte alterados. La fila 307 de `COMCEN.010` da `0,121638 v/v · 12,164 %` con 2,71 y 1,00. La ventana densidad–neutrón se ancló arriba para que no se desplace al cambiar de alto.

**Corte Vsh:** F04 y parte de F02/F09/G12. El inspector habilita `Vsh = (GR − GRmin) / (GRmax − GRmin)` en curvas GR con unidad `gAPI` o `API`, con entradas vacías por defecto (sin parámetros ocultos), conteo explícito de filas no finitas y fuera de `0–1`, recorte opcional explícito, **Copiar pasaporte Vsh** y recálculo en **Verificar ficha**. Probado en `COMCEN.010` (filas 307 y 1), `COMCEN.008` (fila 325) e IODP `HSGR`, con [guía didáctica](guia-vsh.md), [memo de seguridad](memo-seguridad.md) y [memo de licencias y prior art](memo-licencias-prior-art.md). **Exportar Vsh a CSV** guarda todo el grupo para la curva activa; `verificar_vsh` coteja el archivo completo. **Guardar en historial** conserva cálculos y permite restaurar parámetros en la sesión; para conservarlos entre aperturas, usa **Guardar configuración Vsh** y **Copiar configuraciones**.

**Corte LAS:** C11. `csv_a_las` convierte un CSV verificado en LAS 2.0 con `WRAP.NO`, `NULL -1.0E30`, dirección, paso y parámetros de procedencia. `lasio` leyó 585 filas de Vsh; el LAS no conserva offsets por fila, así que el CSV y el paquete siguen siendo la evidencia.

**Corte de evidencia portable:** D09. `empaquetar_evidencia` reúne un CSV ya verificado, un manifiesto con el SHA-256 del DLIS y del CSV, y un LEEME. `verificar_evidencia` comprueba ambos hashes, el número de filas y reproduce el CSV. El paquete se niega a sobrescribir un directorio no vacío. **Crear paquete de evidencia** lo integra en el escritorio (D10).

**Corte de distribución y agentes:** J02/J05 parciales. El CI antiguo (runs 47910427306 y 48204499862) cubrió cuatro objetivos con 70 pruebas y 12 ignoradas. La matriz nueva se amplió a seis objetivos —Linux x86_64/ARM64, Windows x86/x86_64/ARM64 y macOS universal—, usa el fixture CC0 del IODP para las 3 pruebas espectrales y abre la interfaz en Linux con Xvfb. El run 48230045412 (commit `cc84684`, tag `v0.1.0-ci3`) terminó **8/8 en verde**; los paquetes `.deb`, `.zip` y `.app` universal se generaron y verificaron en CI. Queda la prueba en máquinas limpias y el arranque de la ventana en Windows/macOS. Windows x86 queda limitado a 128 MiB. C09 quedó completo con 11 pruebas de errores; F11 muestra las variantes espectrales en cabecera, sin banda. Se añadieron 5 pruebas de flujo completo.

**Actualización (2026-12-09):** compatibilidad multiplataforma. Se añadieron la matriz de 6 objetivos, el fixture CC0 del IODP versionado para CI, el humo gráfico Linux con Xvfb, los paquetes `.deb`/`.zip`/`.app` universal, el límite de 128 MiB en Windows x86 y la suite local completa: **83/83 pruebas** con el original y el IODP. El run 48230045412 terminó **8/8 en verde**. El repositorio es público; los paquetes siguen siendo de uso interno y no se publican Releases.

**Corte de auditoría:** D05 parcial. La sesión registra abrir, vista y verificaciones con archivo, SHA-256 y hora Unix; **Copiar auditoría** y **Guardar auditoría** exportan el CSV; falta un replay determinista.

**Corte de QC y canales vectoriales:** E05 completado con gamma, densidad, neutrón, K, DT, resistividad, PEF y caliper; E09 completado con dimensión escalar, lista de canales vectoriales y sus metadatos. La [guía de QC](guia-qc.md) documenta las referencias y sus límites.

**Corte de auditoría y QC:** D08, E05, K11 y el hallazgo de I12. La ficha de unidad conserva el valor declarado, la conversión y el factor. El panel QC cuenta no finitas, ceros, negativos y valores fuera de referencia; muestra fila, valor, unidad y bytes, y copia un informe de sesión. La [investigación competitiva](investigacion-competitiva.md) y la [evidencia REA](evidencia-rea.md) documentan el problema y la deuda de SBOM.

**Corte de exportación, cálculo y cotejo:** D02–D04, F08, F10 y G05. Los textos nuevos declaran versión y se mantienen legibles los anteriores. El CSV de φD conserva las filas con densidad no positiva, sin cálculo de porosidad para esas filas. `verificar_lote` coteja fichas, pasaportes y CSV de curvas del mismo DLIS y emite un informe. Las escalas lineal, logarítmica e invertida se eligen por pista. **Curvas derivadas** permite varias configuraciones y versiones, comparar una fila, copiar un resumen y persistir el conjunto con un texto versionado; no es persistencia automática.

## 2. Definición de “bien hecho”

El proyecto se puede presentar como terminado cuando cumpla estas seis condiciones:

1. **Correcto:** cada valor mostrado se puede rastrear a sus bytes; las unidades declaradas no se mezclan; los errores se explican.
2. **Funcional:** lee el corpus de campo, muestra pistas 2D, crossplots y curvas derivadas con procedencia; exporta lo que muestra.
3. **Rendimiento:** apertura, perfil y búsqueda dentro de presupuestos medidos; memoria acotada; la ventana no se congela.
4. **Explicable:** una persona sin experiencia entiende qué es una pista, una unidad, una muestra, un hueco y una interpretación.
5. **Reproducible:** los datos, hashes, scripts y versiones permiten repetir las cifras y las figuras.
6. **Legal y distribuible:** licencias claras; binarios para los sistemas objetivo; decisión documentada sobre patente o publicación defensiva.

## 3. Mapa de trabajo

| Área | Qué resuelve |
| --- | --- |
| **A. Producto** | Alcance, personas, casos de uso y no-objetivos. |
| **B. Datos y corpus** | Agregar el DLIS espectral, procedencia, licencias, inventario. |
| **C. Lector y formatos** | Cobertura DLIS, vectores, espectros, exportación. |
| **D. Evidencia** | Fichas, verificación, auditoría, cálculos verificables. |
| **E. Diccionario y QC** | Familias, unidades, reglas, búsqueda de canales. |
| **F. Petrofísica** | Fórmulas, parámetros, curvas derivadas, ratios. |
| **G. Visualización y UX** | Pistas, crossplots, explicaciones, onboarding, 3D. |
| **H. Rendimiento** | CPU, memoria, latencia, archivos grandes. |
| **I. Pruebas** | Unitarias, corpus, fuzz, UI, rendimiento, accesibilidad. |
| **J. Distribución** | CI, paquetes, documentación, piloto. |
| **K. Investigación** | Preguntas, métricas, estudio, publicación. |
| **L. Patente** | Prior art, novedad, efecto técnico, decisión legal. |

---

## A. Producto y alcance

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| A01 | P0 | Escribir la visión en una frase y tres casos de uso: aprendizaje, auditoría y análisis petrofísico. | Una persona nueva entiende para qué sirve y para qué no. | S |
| A02 | P1 | Definir dos personas: estudiante que aprende y auditor que verifica. | Cada pantalla se justifica para una de las dos. | S |
| A03 | P1 | Definir no-objetivos: no reemplazar Techlog/Geolog, no interpretar sin parámetros, no inventar curvas ausentes. | Están escritos y visibles en README. | S |
| A04 | P1 | Métricas de éxito del producto: tiempo para encontrar una muestra, tiempo para verificar una ficha, errores de unidad, memoria, cobertura. | Tabla con valores objetivo y método de medición. | M |
| A05 | P2 | ◐ [Guion de demo de 5 minutos](guion-demo.md): abrir, espectro, cruce, evidencia, ficha. | Flujo ensayado en X11; falta medirlo en el equipo de presentación. | S |

## B. Datos y corpus

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| B01 | P0 | ☑ Incorporar `390-U1557D_TripleCombo_011PUP.DLIS` al corpus, en `archivos_dlis/iodp-exp390-u1557d/`. | Archivo presente; el lector lo abre; hash correcto. | S |
| B02 | P0 | ☑ Documentar fuente, URL, DOI, licencia CC0, autoría y fecha del archivo espectral. | Entrada completa en `FUENTES.md` y `SHA256SUMS`. | S |
| B03 | P0 | ☑ Regenerar inventario y actualizar conteos (archivos, grupos, filas) en README y bitácoras. | 146 archivos de campo, 142 abiertos, sin contradicciones. | M |
| B04 | P1 | ☑ [Manifiesto del corpus](manifiesto-corpus.md) con hash, fuente, licencia y tipo donde consta. | Cobertura, metadatos, tamaño y hash cotejados para 304 rutas; los campos sin confirmar se identifican. | M |
| B05 | P1 | Auditar licencias: qué se puede redistribuir y qué no. | Tabla por fuente; Volve sin reventa; original por confirmar. | S |
| B06 | P1 | Versionar el corpus (`v1`, `v2`) y separar datos de código. | Un tag/commit identifica el corpus usado en cada figura. | S |
| B07 | P2 | Catálogo de canales por archivo: familia, unidad, dimensión, grupo. | Se puede buscar “HTHO” y saber en qué archivos/grupos está. | M |
| B08 | P2 | Casos negativos controlados: byte alterado, offset cambiado, archivo truncado. | Cada uno tiene hash y resultado esperado. | S |
| B09 | P2 | ☑ Identificar duplicados por SHA-256. | El manifiesto conserva 304 rutas y registra 303 contenidos distintos, sin inferir el número de pozos. | S |
| B10 | P0 | Excluir de paquetes públicos los datos sin derecho de redistribución. | El paquete de código no contiene DLIS restringidos. | S |

**B01–B03 completadas:** el archivo IODP está en `archivos_dlis/iodp-exp390-u1557d/`, con URL, DOI, licencia CC0 y SHA-256; el inventario se regeneró con 304 archivos y el README quedó actualizado.

## C. Lector y formatos

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| C01 | P1 | Soportar `UPDATE` si aparece en archivos de campo; hoy se rechaza. | Un archivo con cambio de esquema se abre o se explica con precisión. | L |
| C02 | P2 | Evaluar soporte TIF; no es prioritario para el corpus de campo. | Decisión documentada; no se promete sin archivos. | M |
| C03 | P0 | ☑ Probar el comportamiento con registros privados cifrados. | `tests/privados_rp66.rs` confirma que se omiten con contador, no se interpretan y la curva pública sigue; sin curvas compatibles, el error nombra el grupo y la causa. | S |
| C04 | P2 | Visor de espectros `S1SP`/`S2SP` (254 canales) y selección de elementos vectoriales. | Se puede ver el espectro de una fila y volver a la muestra. | L |
| C05 | P2 | Navegación de varios archivos lógicos y grupos con nombres largos. | Árbol/buscador usable con 47 lógicos y 200 canales. | M |
| C06 | P2 | Eje de tiempo: unidades, formato absoluto y orden. | `TIME` se muestra como tiempo, no como profundidad. | M |
| C07 | P3 | ☑ Evaluar LAS 2.0 sin líneas envueltas. | [Evaluación sintética con `lasio`](evaluacion-las.md): cada valor vuelve a su token. El visor aún abre solo DLIS; falta contrastar un LAS de campo antes del adaptador. | M |
| C08 | P1 | ☑ Exportar curvas y muestras con procedencia. | CSV de la curva original activa, Vsh y φD conservan hash, unidades e intervalos, y verifican por lote. | M |
| C09 | P1 | ☑ Mensajes de error accionables con offset, archivo y causa probable. | El lector y la sesión explican qué pasó, dónde y qué probar; `tests/errores.rs` cubre 11 casos sintéticos. [Contrato](errores.md). | M |
| C10 | P1 | ☑ Prueba determinista de propiedades del lector. | 1.215 aperturas sintéticas pequeñas, con cambios o truncamientos, devuelven `Result` sin pánico. No es fuzzing continuo. | M |
| C11 | P1 | ☑ Exportar LAS 2.0 desde CSV con procedencia en cabecera. | Conserva profundidad, valor, unidades, SHA-256, grupo, curva, fórmula y parámetros; NULL explícito y no-clobber. | M |

## D. Evidencia y verificación

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| D01 | P0 | ☑ Fichas espectrales por lectura: Th, U, K, HSGR, HCGR y HTPR. | Cada ficha contiene la unidad declarada y la evidencia física; se coteja contra el DLIS. | M |
| D02 | P1 | ☑ Ficha-resumen de curva derivada. | **Resumen** copia fórmula, parámetros, conteos, rango y las evidencias de la primera y última fila; el CSV y el pasaporte conservan la evidencia por fila y muestra. | L |
| D03 | P0 | ☑ Versionar textos de fichas y pasaportes, y conservar los ya emitidos. | Se aceptan textos con `Versión: 1` y anteriores sin versión; se rechazan versiones desconocidas. Los CSV declaran un esquema por cálculo. | M |
| D04 | P1 | ☑ Verificación por lote de fichas, pasaportes y CSV de curvas del mismo DLIS. | `verificar_lote` produce un informe CSV de aceptadas/rechazadas, con motivo por archivo. | M |
| D05 | P2 | ◐ Registro de auditoría de la sesión: archivo, hash, acciones, hora. | Se registran abrir, vista y verificaciones; se copia o guarda un CSV con archivo/hash/hora y no-clobber. Falta replay determinista. | M |
| D06 | P2 | ☑ Panel de procedencia de la muestra activa: `SOURCE`, `ORIGIN`, `COPY`, grupo, curva, unidad y descripción. | El inspector muestra la referencia o declara que falta. | S |
| D07 | P2 | Marcar anotaciones del usuario como interpretación, no como dato. | Se distinguen visualmente y en la exportación. | S |
| D08 | P1 | ☑ Ficha de unidad copiable. | Incluye valor, unidad declarada, conversión, factor, resultado, bytes y offset; distingue `HFK` y `NPHI` en fracción o porcentaje. | S |
| D09 | P1 | ☑ Paquete de evidencia portable. | `empaquetar_evidencia` crea CSV + manifiesto + LEEME; `verificar_evidencia` comprueba hashes, filas y reproduce el CSV. No sobrescribe un paquete existente. | M |
| D10 | P2 | ☑ Integrar el paquete de evidencia en el escritorio. | Tras guardar un CSV, **Crear paquete de evidencia** permite elegir una carpeta nueva o vacía y genera el mismo paquete que la CLI. | M |

## E. Diccionario, unidades y QC

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| E01 | P0 | ◐ Familia `HNGS`: `HSGR`, `HCGR`, `MSGR`, `MCGR`, `PSGR`, `PCGR`, `HTHO`, `HURA`, `HFK`, `HBHK`, ratios y espectros. | Se reconocen por mnemónico + unidad + grupo. | M |
| E02 | P0 | Validar que `ppm` de gas (`MTHA`, `ETHA`, etc.) no se confunda con Th/U. | Test negativo: gas no entra en la familia espectral. | S |
| E03 | P0 | Normalizar unidades declaradas: `gAPI`, `API`, `ppm`, `%`, `m3/m3`, `v/v`, `%LS`, `ft3/ft3`. | La UI muestra la unidad original y la normalizada si aplica. | M |
| E04 | P1 | Buscador/filtro de canales por familia, nombre y unidad. | En 204 canales, `HTHO` se encuentra en menos de 5 s. | M |
| E05 | P1 | ☑ Reglas QC por familia. | Gamma, densidad, neutrón, K, DT, resistividad, PEF y caliper tienen referencia o señal física explícita; cada alerta muestra fila, valor, unidad y bytes. Las referencias no son universales. | M |
| E06 | P0 | ☑ QC de `HURA` negativa y de `HFK` fuera de rango. | Se señalan el signo de U y K fuera de 0–100 % sin recortar las lecturas. | S |
| E07 | P1 | ☑ Consistencia `HTPR ≈ HTHO / K (%)`. | Se muestran la lectura, el cálculo, la diferencia y la tolerancia de 0,0001 ppm/%. | S |
| E08 | P1 | Diccionario versionado con fuente de cada alias/unidad. | Cambiar un alias no rompe fichas viejas. | M |
| E09 | P1 | ☑ Panel de metadatos del canal: descripción, unidad, código, offset, dimensión, `SOURCE`. | La muestra activa muestra dimensión y `SOURCE`; el grupo lista canales vectoriales con dimensión, código, unidad, posición y fuente. | S |
| E10 | P2 | Tabla de conversiones explícitas (fracción ↔ %, m ↔ ft, etc.). | Ninguna conversión ocurre sin mostrarse. | M |

## F. Petrofísica y cálculo

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| F01 | P1 | ☑ Registro de las fórmulas implementadas. | `phi_d`, `vsh_gr` y `th_k` tienen ID, versión, expresión, unidad y referencia en el plan de petrofísica. | M |
| F02 | P1 | ◐ Registro de parámetros por cálculo: `ρma`, `ρf`, `GRmin`, `GRmax`, `Rw`, `a`, `m`, `n`. | `ρma`, `ρf`, `GRmin`, `GRmax` y recorte explícito ya viajan en pasaportes y CSV; faltan `Rw`, `a`, `m`, `n`. | M |
| F03 | P1 | ☑ `φD` con densidad, parámetros explícitos y validación de unidades. | Cálculo a mano coincide; se ve la fórmula y el pasaporte se verifica. | M |
| F04 | P1 | ☑ `Vsh` desde GR con parámetros explícitos y pasaporte verificable. | Exige `gAPI`/`API` y `GRmax > GRmin`; conserva/cuenta fuera de `0–1`; se verifica y rechaza alteraciones. | M |
| F05 | P2 | `Sw` tipo Archie solo si existen `Rw`, `a`, `m`, `n`; si no, explicar qué falta. | No se inventa `Rw`. | L |
| F06 | P0 | ☑ Th/K con conversión explícita y cotejo de `HTPR`. | El cruce muestra K en %, su valor guardado y un cotejo con ficha separada para HTPR. | S |
| F07 | P1 | ☑ Gestor de curvas derivadas Vsh y φD durante la sesión. | Se crean, renombran, versionan y eliminan configuraciones del DLIS abierto; cada versión exporta su CSV. | M |
| F08 | P1 | ☑ Exportar curva derivada con pasaporte de cálculo para Vsh y φD. | El CSV incluye parámetros, fórmula, hash e intervalos; el lote lo coteja contra el DLIS. | M |
| F09 | P1 | ◐ Pruebas de cálculo a mano con valores conocidos. | `φD` y `Vsh` probados en Rust y archivo real (`COMCEN.010` filas 307/1, `COMCEN.008` fila 325, IODP `HSGR`); falta `Sw`. | M |
| F10 | P2 | ☑ Historial de recálculo, sensibilidad y persistencia explícita. | El gestor compara versiones sobre una fila, copia un texto versionado y lo vuelve a cargar para el mismo DLIS. La persistencia no es automática. | M |
| F11 | P2 | ◐ Mostrar variantes estadísticas `MSGR`/`MCGR`/`PSGR`/`PCGR`. | La cabecera de la pista central muestra las variantes declaradas de la fila y aclara que no son un error absoluto; falta la banda sombreada. | M |
| F12 | P0 | Separar cálculo de interpretación; no clasificar arcillas automáticamente. | La UI etiqueta “interpretación” y no la mezcla con el dato. | S |

## G. Visualización, explicación y UX

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| G01 | P0 | ☑ Pista espectral condicional con HSGR/HCGR, Th/U y K. | Las pistas comparten eje; se puede sustituir HSGR por HCGR cuando ambos están disponibles. | M |
| G02 | P1 | ☑ Pistas RHOB y NPHI en `COMCEN.010` con escala invertida para NPHI. | El caso configura la inversión inicial y respeta la escala elegida por el usuario. Las pistas comparten eje y conservan el acceso a la evidencia. | M |
| G03 | P1 | ☑ Crossplot Th–K con K % y clic a la muestra. | Un punto vuelve a fila, bytes y ficha. | M |
| G04 | P1 | ☑ Crossplot RHOB–NPHI con color por profundidad, línea de matriz y zona `NPHI < φD`. | Puntos, ejes, unidades, clic verificable y pasaporte φD; no se sombrea gas. | M |
| G05 | P1 | ☑ Escalas logarítmica e invertida para resistividad, porosidad y neutrón. | Se conservan por grupo y curva durante la sesión; la persistencia entre aperturas queda en G15. El modo log deja fuera los valores no positivos sin borrar sus lecturas. | M |
| G06 | P1 | ☑ Plantillas de pista: HNGS, Triple combo y densidad–neutrón. | Solo aparecen si el grupo declara las curvas compatibles; Triple combo abre GR, RHOB y NPHI en el mismo eje. | M |
| G07 | P0 | ☑ Todo punto y curva tienen camino al byte y ficha. | Las pistas y los cruces abren la muestra; el cruce muestra bytes y permite copiar cada ficha. | S |
| G08 | P0 | ◐ Buscador de canales con familias y unidades. | `HTHO`, `HFK`, `HSGR` se encuentran rápido. | M |
| G09 | P1 | ◐ Glosario contextual: DLIS, RP66, FRAME, CHANNEL, `SOURCE`, HNGS, Th/K, `%LS`. | La guía incluye un glosario rápido y las pantallas explican sus límites; falta ayuda por cada control. | M |
| G10 | P1 | ☑ Ejercicios guiados: GR original, espectro IODP, densidad–neutrón y Vsh. | Cada guía tiene valores esperados, límites y pasos reproducibles. | L |
| G11 | P1 | ◐ Onboarding de primera vez: qué abrir, qué mirar, qué probar. | Bienvenida, guía y ejercicios cubren el flujo; falta medirlo con una persona nueva. | M |
| G12 | P1 | ☑ Explicación con fórmula, parámetros, entradas y unidades para φD y Vsh. | Los paneles muestran el cálculo y su pasaporte; el gestor compara versiones y resume la curva completa. | M |
| G13 | P1 | ◐ Mensajes de error con causa y siguiente paso. | Los errores del lector incluyen grupo o offset cuando existe, y la UI evita mensajes vacíos; falta revisar todos los flujos. | M |
| G14 | P2 | Accesibilidad: contraste, teclado, tamaños, daltonismo. | Flujo completo sin ratón y con contraste alto. | M |
| G15 | P2 | Preferencias y sesión: unidades, tema, pistas, últimos archivos. | Se conserva entre aperturas. | M |
| G16 | P2 | Exportar informe de una página con figura y procedencia. | PNG/PDF con hash, unidades y nota de límites. | M |
| G17 | P2 | Dos modos: “aprender” y “auditar”, con distinto nivel de detalle. | El modo no cambia los datos, solo la explicación. | M |
| G18 | P3 | Evaluar 3D: trayectoria del pozo + cortina de registro. | Prototipo y prueba con usuarios antes de comprometer. | L |
| G19 | P3 | ☑ [Decisión 3D: no-go por ahora](decisiones-tecnicas.md). | Se localizaron candidatos de trayectoria; faltan alineación confirmada, aporte al piloto y rendimiento. | S |
| G20 | P2 | Pulido visual final: tipografía, color, espaciado, iconos. | Solo después de que lo funcional esté validado. | M |

### 3D: valor, riesgo y cuándo

Un 3D del pozo puede ser útil para **contexto espacial** (trayectoria, cortina de registro, comparación entre pozos), pero no reemplaza la pista 2D ni la evidencia. Requiere canales de trayectoria (`MD`, `INCL`, `AZIM`) que no todos los DLIS traen; si faltan, el 3D sería decorativo.

| Pregunta | Respuesta |
| --- | --- |
| ¿Es prioritario? | No. Primero 2D, crossplots y cálculo verificable. |
| ¿Qué aportaría? | Ver la trayectoria y la posición relativa de una anomalía. |
| ¿Qué riesgo tiene? | Datos de desviación ausentes o malos, distorsión, costo de GPU, confusión visual. |
| ¿Cómo se prueba? | Prototipo con proyección 3D simple, un pozo, una cortina, clic a evidencia, prueba con 5 personas. |
| ¿Qué se necesita? | `MD`, `INCL`, `AZIM`, unidad, sistema de referencia y una nota de que es visualización, no interpretación. |

## H. Rendimiento: CPU, memoria y por qué Rust

Rust no es una promesa: hay que medirlo. La elección se justifica si los presupuestos se cumplen y se documentan.

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| H01 | P0 | Línea base reproducible por escenario: apertura, perfil, búsqueda, crossplot, memoria. | Tabla con mediana, mínimo, máximo y RSS. | ☑ |
| H02 | P1 | ☑ [Perfil de CPU con `perf`](rendimiento-archivos-grandes.md#h02-perfil-de-cpu-con-perf). | En tres aperturas exitosas, SHA-256 domina el CPU de usuario (97–99 %); se distinguen los costos de lectura del kernel. | M |
| H03 | P1 | Reducir el índice de filas: `u32`, bitfields, empaquetado por grupo. | Menos de 20 bytes por fila en el caso típico. | L |
| H04 | P1 | ◐ Evaluar `mmap` de solo lectura para archivos grandes. | El mapeo directo no protege la instantánea frente a cambios externos; queda evaluar una alternativa que preserve la huella. | L |
| H05 | P1 | Evitar asignaciones por muestra en `read_samples`. | La muestra seleccionada no asigna `Vec` innecesarios. | M |
| H06 | P2 | Paralelizar perfil/crossplot solo si la medición lo justifica. | Mejora medible; sin carreras ni bloqueo de UI. | M |
| H07 | P1 | Carga y perfil en segundo plano con progreso/cancelación. | La ventana responde durante un archivo grande. | M |
| H08 | P1 | Caché de perfil y crossplot; invalidar al cambiar grupo/curva/unidad. | No se recalcula en cada repintado. | M |
| H09 | P1 | ◐ [Benchmark de archivos grandes](rendimiento-archivos-grandes.md). | Abren Volve 244 MB, Utah 85 MB e IODP 11,5 MB. El Volve de 288 MB no abre y no hay IODP de 60 MB en el corpus. | M |
| H10 | P1 | Guardia de memoria y mensaje antes de abrir. | No hay OOM silencioso; se explica el límite. | M |
| H11 | P2 | Evaluar SIMD/auto-vectorización en decodificación y perfil. | Mejora medida; si no, no se añade. | M |
| H12 | P2 | Arranque perezoso y carga de metadatos bajo demanda. | <1 s para 10 MB; <3 s para 100 MB. | M |
| H13 | P2 | CPU en reposo y repintados. | ~0 % en reposo; sin bucles de `request_repaint`. | S |
| H14 | P2 | Paridad de rendimiento entre sistemas. | CI con umbrales por plataforma. | M |
| H15 | P1 | Umbrales de regresión en CI. | Una caída >10 % falla el build. | M |

**Presupuestos propuestos** (ajustar tras medir en el equipo de presentación):

- Abrir 10 MB: < 150 ms; 100 MB: < 1,5 s; 300 MB: < 5 s.
- Perfil de 3,4 M de valores: < 100 ms; frame de UI: < 16 ms.
- 80 búsquedas exactas: < 20 ms.
- Memoria: archivo + índice < 1,5× el tamaño típico; pico < 2×.
- Crossplot de 100 k puntos: < 50 ms con decimación.

**Por qué Rust, en una frase:** permite slices sin copia, control de memoria y latencia predecible sin GC; el índice y la evidencia pueden ser compactos y el binario es único. Eso solo cuenta si los números lo demuestran.

## I. Pruebas y calidad

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| I01 | P0 | Unitarias de familias, unidades y QC. | `HFK`/`HTHO`/gas se clasifican bien. | M |
| I02 | P0 | ☑ Golden test del DLIS IODP: 5 grupos, 8.369 filas, 555 canales; `60B` 816/204/4; primera y última fila. | Valores, unidades y offsets exactos. | M |
| I03 | P1 | ☑ Regresión del corpus con hashes y conteos. | 304 huellas, 142/146 archivos de campo, 295 grupos y 3.983.036 filas repiten la base. | M |
| I04 | P1 | ◐ Pruebas de propiedades de cabeceras, segmentos y atributos. | Los casos sintéticos no producen pánico; falta verificar offsets de diagnóstico de forma sistemática. | M |
| I05 | P1 | ◐ Smoke test de UI con Xvfb/OCR para flujos clave. | Xvfb abrió el IODP y la ventana siguió viva 8 s; el paso quedó en verde en el run 48230045412. Faltan OCR y cubrir elegir curva, copiar ficha y verificar. | L |
| I06 | P1 | ◐ Pruebas de rendimiento con umbrales. | RSS inferior a 1,36×; 1 de 7 tandas de búsquedas superó 20 ms. Faltan medir perfil, frame UI y crossplot. | M |
| I07 | P2 | ☑ CI en Linux/Windows/macOS (4 objetivos). | Run 48204499862: cuatro trabajos en verde, 70 pruebas y 12 ignoradas. La matriz nueva de 6 objetivos queda en J13. | M |
| I08 | P1 | ◐ Fixtures negativos: byte alterado, offset, truncado, unidad ausente. | Hay casos de byte, offset, truncado, unidad ausente y registro privado; falta cubrir cada tipo en una tabla única. | S |
| I09 | P2 | Accesibilidad y contraste. | Checklist manual y capturas. | S |
| I10 | P1 | Verificación de licencias y hashes antes de publicar. | Script falla si falta un hash o una licencia. | S |
| I11 | P1 | Checklist de release. | Firmado por una persona; reproducible. | S |
| I12 | P1 | ◐ SBOM y build auditable. | `scripts/sbom.sh` genera árbol de dependencias, hash de `Cargo.lock` y hash del binario. Siguen faltando `.dep-v0`, `cargo audit` y build reproducible. | M |

## J. Distribución, documentación y piloto

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| J01 | P1 | ☑ Ejecutar el workflow de CI en GitHub y corregir dependencias. | Ejecutado sobre `357f196` (y antes `129e38d`): Linux x86_64, Windows x86_64, macOS ARM64 e Intel compilaron y pasaron 70 pruebas cada uno. La matriz nueva de 6 objetivos queda en J13. | M |
| J02 | P1 | ◐ Paquete Linux (`tar.gz` y `.deb`). | El run 48230045412 generó y verificó ambos formatos para x86_64 y ARM64; falta instalarlos en una máquina limpia (Debian 12/Ubuntu 22.04). | M |
| J03 | P1 | ◐ Paquete Windows `.zip`. | El run 48230045412 generó y verificó los `.zip` de x86/x86_64/ARM64; falta arrancar en Windows 10/11 limpio. | M |
| J04 | P1 | ◐ Paquete macOS `.app` universal; nota de Gatekeeper. | El run 48230045412 generó y verificó el `.app` universal (arm64+x86_64); falta probar en macOS limpio (clic derecho/Abrir). | M |
| J05 | P1 | ◐ Versionado, checksums y notas de release. | Paquetes y checksums generados; tag `v0.1.0-ci3` subido. Faltan notas de release y decisión de licencia; no se publican Releases mientras el uso sea interno. | S |
| J06 | P1 | Guía de usuario: abrir, elegir, evidencia, ficha, crossplot. | Una persona nueva completa el flujo. | M |
| J07 | P2 | ☑ [ADRs](decisiones-tecnicas.md): Rust, DLIS, evidencia y alcance 2D. | Decisiones, alternativas y condiciones de revisión documentadas. | M |
| J08 | P1 | Documentar corpus, fuentes, licencias y reproducción. | `FUENTES.md` y `README` sin huecos. | S |
| J09 | P1 | Probar en el equipo de presentación. | Arranque, resolución, teclado, proyector. | S |
| J10 | P1 | Piloto con una persona que no haya visto el visor. | Completa el ejercicio; se anotan dudas. | M |
| J11 | P2 | Canal de feedback y issues. | Plantilla de bug con archivo/hash/versión. | S |
| J12 | P2 | ☑ Guía del código para principiantes. | `docs/guia-del-codigo.md` explica el viaje del byte a la pantalla, el mapa de módulos, la verificación, la exportación y cómo explicarlo. | M |
| J13 | P1 | ☑ Matriz CI de 6 objetivos: Linux x86_64/ARM64, Windows x86/x86_64/ARM64 y macOS universal, con IODP y Xvfb. | Run 48230045412: 8/8 trabajos en verde; 74 pruebas y 9 ignoradas por job; paquetes de los 6 objetivos. | M |
| J14 | P1 | ◐ Windows x86 (32 bits) con límite de 128 MiB. | Compilado y con pruebas en CI (run 48230045412); falta arrancar la ventana en Windows x86. | M |

## K. Investigación

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| K01 | P1 | Preguntas de investigación: ¿la procedencia reduce tiempo/errores?, ¿el QC de unidades mejora la interpretación?, ¿Rust mejora latencia/memoria?, ¿la UX explicativa mejora el aprendizaje? | 2–4 RQ con hipótesis y métricas. | S |
| K02 | P1 | Baselines: `dlisio` + script, visor convencional, hoja de cálculo/manual. | Cada baseline es ejecutable y comparable. | M |
| K03 | P1 | Métricas: tiempo de tarea, errores, confianza, NASA-TLX, SUS, memoria/tiempo, cobertura. | Instrumentos y escalas definidos. | M |
| K04 | P1 | Protocolo y ética: consentimiento, datos, anonimato, derecho a retirarse. | Aprobación o revisión del semillero. | S |
| K05 | P1 | Estudio piloto con 5–12 personas, contrabalanceado. | Datos recogidos; sin sesgo de orden. | L |
| K06 | P1 | Paquete de reproducibilidad: corpus, hashes, scripts, entorno, semillas. | Otra persona repite las figuras. | M |
| K07 | P1 | Análisis cuantitativo/cualitativo y codificación. | Resultados con intervalos/limitaciones. | M |
| K08 | P2 | Artículo/informe con método, resultados, límites y amenazas a la validez. | Listo para revisión interna. | L |
| K09 | P1 | Limitaciones: un corpus, un equipo, tareas de laboratorio, generalización. | Sección explícita, no oculta. | S |
| K10 | P2 | Artefactos abiertos: código, protocolo, datos permitidos, figuras. | Repositorio con licencia y DOI. | M |
| K11 | P1 | ☑ Investigación competitiva y problema principal. | [Informe](investigacion-competitiva.md): el hueco es la evidencia portable byte→decisión, no la potencia de interpretación. | M |

## L. Patente y novedad

**Advertencia:** una lista de tareas no convierte esto en patentable. Las patentes de software dependen de la jurisdicción, exigen novedad, actividad inventiva y, en muchos casos, un efecto técnico medible. Publicar una demo o un artículo antes de presentar la solicitud puede destruir la novedad. Antes de divulgar, hay que hablar con un asesor legal.

| ID | Pri | Tarea | Criterio de aceptación | Esf. |
| --- | --- | --- | --- | --- |
| L01 | P1 | ◐ Búsqueda de antecedentes de procedencia, crossplots y verificación. | [Fuentes primarias y límites de búsqueda](matriz-antecedentes.md), con antecedentes concretos; queda revisión especializada. | L |
| L02 | P1 | ☑ [Matriz de características](matriz-antecedentes.md). | Distingue funciones comprobadas, antecedentes y aspectos sin evidencia suficiente. | M |
| L03 | P1 | Efecto técnico medible: tiempo de verificación, reducción de errores, memoria/latencia. | Datos del estudio y del benchmark. | M |
| L04 | P2 | Borrador de divulgación de invención: problema, solución, realizaciones, figuras, reivindicaciones candidatas. | Documento revisable por un abogado. | L |
| L05 | P2 | Revisión legal y libertad de operación; licencias de código y datos. | Opinión escrita; riesgos identificados. | L |
| L06 | P2 | Decisión: patente, publicación defensiva o solo código abierto. | Decisión documentada con criterios. | S |
| L07 | P1 | Calendario de divulgación: demo, paper, repositorio y solicitud. | Nada público antes de la revisión legal si se opta por patentar. | S |
| L08 | P2 | Registro de contribuciones, fechas y versiones. | Cadena de autoría clara. | S |
| L09 | P2 | Puerta de decisión: ¿hay novedad/efecto técnico suficiente? | Go/no-go con evidencias, no con entusiasmo. | S |

## 4. Hitos

| Hito | Contenido | Criterio de cierre |
| --- | --- | --- |
| **M1. Espectro visible** | B01–B03, E01–E03, E06–E07, G01, G07–G08, D01, D08, I01–I02 | Abrir IODP `60B`, ver Th/U/K, clic a evidencia, ficha verificable, gas no confundido. |
| **M2. Crossplots** | G02–G05, F01–F04, F06, I06 | Cruces, cotejo HTPR, escalas, pistas densidad–neutrón y registro de fórmulas; quedan los umbrales de rendimiento. |
| **M3. Cálculo con pasaporte** | F03–F10, D02–D04 | φD/Vsh reproducibles, exportables, verificables por lote, versionados, resumidos y con persistencia explícita por texto. `Sw` (F05) queda fuera de este hito. |
| **M4. Rendimiento** | H02–H15 | Presupuestos cumplidos en 10/100/300 MB; sin congelar UI. |
| **M5. UX explicativa** | G09–G17, G20, A01–A05 | Una persona nueva completa el ejercicio sin ayuda. |
| **M6. Distribución** | J01–J14 | Seis objetivos en verde (run 48230045412), paquetes Linux/Windows/macOS, Windows x86 limitado, piloto y documentación; falta máquina limpia. |
| **M7. Investigación y patente** | K01–K10, L01–L09 | Estudio, reproducibilidad, decisión legal y paper/informe. |

## 5. Orden de ejecución recomendado

**Siguiente paso inmediato:** validar J02–J04 en máquinas limpias y el arranque de ventana en Windows/macOS.

1. **J02–J04**: instalar y arrancar los paquetes en máquinas limpias; la matriz J13 ya está en verde (run 48230045412).
2. **D05 y F11**: cerrar replay de auditoría y banda espectral sombreada.
3. **I04**: profundizar pruebas de offsets, truncamientos y diagnósticos del lector.
4. **I12 y H03–H11**: `.dep-v0`, `cargo audit`, índice, memoria, caché y SHA-256 acelerado con medición.
5. **G14–G17**: accesibilidad, preferencias persistentes, informe de una página y modos aprender/auditar.
6. **B05/B10, L01–L03 y L07**, en paralelo: licencias, antecedentes, evaluación del aporte y calendario de divulgación.
7. **C07 (P3)**: cotejar un LAS 2.0 de campo de procedencia documentada antes de añadir un importador.

## 6. Riesgos y decisiones abiertas

| Riesgo | Mitigación |
| --- | --- |
| Confundir gas en ppm con Th/U | Validar mnemónico + unidad + grupo; test negativo. |
| `HFK` en fracción vs K % | Mostrar unidad original; convertir solo con factor explícito; probar `HTPR`. |
| U negativa | Conservar y marcar; no recortar. |
| Fórmulas con parámetros ausentes | Pedirlos al usuario; no inventar `Rw`, `ρma`, `m`, `n`. |
| Crossplot con pocos puntos | Mostrar N, rango y limitaciones; no extrapolar. |
| 3D costoso y poco útil | Prototipo, prueba con usuarios y decisión go/no-go. |
| Patente antes de publicar | Revisión legal y calendario de divulgación. |
| Corpus con licencias distintas | Manifiesto y paquete público sin datos restringidos. |
| UI bonita pero lenta | Presupuestos de frame y perfil; medir antes de pulir. |
| Windows x86 con archivos de 512 MiB | Límite explícito de 128 MiB; usar la compilación de 64 bits para archivos mayores. |
| CI ARM64/Windows ARM64 sin validar | Validado en el run 48230045412; queda la prueba en una máquina limpia. |
| Artefactos en repositorio público | No crear Releases; valorar repositorio privado o almacenamiento interno. |

## 7. Lo que no se hará ahora

- Reemplazar una suite comercial.
- Clasificar arcillas o litologías automáticamente sin parámetros y sin marcar la interpretación.
- Añadir 3D antes de que la pista 2D y el crossplot estén validados.
- Soportar todos los formatos (LAS, LIS, TIF) antes de cerrar el flujo DLIS.
- Optimizar con SIMD o paralelismo sin una medición que lo justifique.
- Publicar el corpus restringido o una demo que comprometa una patente.

## 8. Definición final de “esto se puede presentar”

- **Producto:** 142/146 archivos de campo abiertos; espectro, crossplots y curvas derivadas funcionando; fichas verificables; exportación con procedencia.
- **Rendimiento:** presupuestos cumplidos y documentados en el equipo de presentación.
- **UX:** una persona nueva completa el ejercicio espectral y el de densidad-neutrón sin ayuda.
- **Investigación:** preguntas, baselines, métricas, estudio piloto, límites y reproducibilidad.
- **Patente:** prior art, matriz de novedad, efecto técnico y decisión legal; o publicación defensiva bien argumentada.
- **Distribución:** binarios probados en Linux, Windows y macOS (Windows x86 limitado a 128 MiB); licencias claras; paquete sin datos restringidos.

Ese es el listón. Todo lo anterior es el camino.
