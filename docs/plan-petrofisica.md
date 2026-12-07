# Plan de petrofísica verificable

**Estado:** fases 1–3 implementadas en su primer corte. El visor tiene pistas espectrales, cotejo de `HTPR`, cruces, cálculos `φD`/`Vsh`, CSV y comparación de versiones en sesión. Quedan la persistencia, el QC por otras familias y la apertura de otros formatos.

## 1. La pregunta honesta: ¿esto es innovador?

**No por tener rayos gamma espectrales.** Techlog, Geolog, Interactive Petrophysics, Petrel, WellCAD y GeoFrame ya calculan Th/U/K, porosidad, saturación y crossplots. `dlisio`, `lasio` y `welly` ya leen los formatos. Si el objetivo fuera “otro visor con más curvas”, llegaríamos tarde.

**Sí por la cadena de custodia.** La combinación que este proyecto puede defender es:

1. cada muestra llega a sus **bytes, offsets e intervalos físicos**, incluso si cruza segmentos;
2. cada **ficha de evidencia se puede verificar o rechazar** cambiando un byte o un offset;
3. cada **curva derivada** declara fórmula, versión, parámetros, curvas de entrada y huella del archivo;
4. cada **crossplot** permite volver de un punto a la muestra original;
5. el **corpus completo** se audita con un lector independiente y `dlisio`.

Eso es “petrofísica verificable”: no solo el resultado, también su procedencia. Es útil para docencia, auditoría, control de calidad y publicación reproducible. No es una promesa de reemplazar una suite comercial.

| Capacidad | Suites comerciales | Lectores abiertos | Este proyecto |
| --- | --- | --- | --- |
| Leer DLIS | Sí | Sí | Sí |
| Th/U/K y crossplots | Sí, maduro | No suelen traerlos | En construcción |
| Trazabilidad hasta bytes | Poco habitual | No | **Sí** |
| Ficha verificable por un tercero | No es el foco | No | **Sí** |
| Auditoría del corpus | No es el foco | No | **Sí** |
| Código y datos reproducibles | No | Parcial | **Sí** |

La frase que resume el aporte: **“cada número petrofísico tiene un pasaporte de cálculo y una muestra que se puede abrir”**.

## 2. Lo que ya tenemos

- **142 de 146 DLIS de campo** abiertos; 295 grupos y 3.983.036 filas indexadas.
- Lector con segmentos múltiples, ejes de profundidad y tiempo, escalares de 8 representaciones y vectores delimitados.
- Fichas con SHA-256, offsets, bytes, intervalos partidos y verificación.
- Búsqueda exacta de series con procedencia.
- Rendimiento: 35 ms para recorrer las cuatro curvas de Colab; 9,5 ms para 80 búsquedas.
- **Caso espectral público verificado:** `390-U1557D_TripleCombo_011PUP.DLIS` (IODP Expedition 390, Hole U1557D), 11,5 MB, CC0, con `HSGR`, `HCGR`, `HTHO`, `HURA`, `HFK`, ratios y espectros. El lector actual lo abre: 5 grupos, 8.369 filas, 555 canales; el grupo `60B` tiene 816 filas y 204 canales escalares.
- **Caso densidad-neutrón y Vsh:** `COMCEN.010` del original, 585 filas con `GR`, `RHOB`, `DRHO`, `NPHI`.
- **Caso Triple Combo:** `WLC_COMPOSITE_1.DLIS` de Volve, 45.874 filas con `GR`, `CALI`, `RDEP`, `RMED`, `DEN`, `PEF`, `NEU`.

El archivo espectral **ya está en el corpus**. **Espectro HNGS** abre HSGR, Th, U y K; **Th–K** muestra las dos entradas, su evidencia y la conversión de K. Los pasos están en la [guía espectral](guia-espectral.md). En el original, **Caso densidad–neutrón** abre `COMCEN.010` y el cruce `RHOB`–`NPHI` con eje invertido; la [guía densidad–neutrón](guia-densidad-neutron.md) explica `%LS`, `φD`, el pasaporte y los límites de la interpretación, y la [guía Vsh](guia-vsh.md) documenta `Vsh = (GR − GRmin)/(GRmax − GRmin)` con parámetros explícitos y pasaporte verificable.

## 3. Fases

### Fase 1 — “Se ve el espectro” (primer corte)

**Estado:** archivo incorporado, familia HNGS base, botón **Espectro HNGS**, HCGR y pruebas con las filas 1 y 816. Los accesos HNGS reconocen canales por mnemónico y unidad; `HURA` negativa se conserva y se señala. El panel **QC de la curva** y la **ficha de unidad** ya exponen conteos, referencias, bytes y conversiones. Faltan la vista dedicada de espectros y ampliar QC a DT/resistividad.

**Objetivo:** abrir el DLIS de IODP y ver Th, U, K y gamma espectral con evidencia, sin afirmar todavía una interpretación de arcillas.

Tareas:

1. Incorporar `archivos_dlis/iodp-exp390-u1557d/390-U1557D_TripleCombo_011PUP.DLIS` con:
   - URL directa del LogDB, DOI `10.5281/zenodo.10558436`, licencia CC0;
   - SHA-256 `32fee639a4ec0f7fb4edb0ab56f3aee023f71cf33791f1a2dc23e5aa7e8a3a3e`;
   - entrada en `FUENTES.md`, `SHA256SUMS` e inventario.
2. Añadir la familia `HNGS` al diccionario de canales:
   - `HSGR`, `HCGR`, `MSGR`, `MCGR`, `PSGR`, `PCGR` en `gAPI`;
   - `HTHO`, `HURA` en `ppm`;
   - `HFK`, `HBHK` en `m3/m3` o `%`;
   - ratios `HTPR`, `HTUR`, `HUPR`.
3. Validar por **mnemónico + unidad + grupo**, no solo por nombre. `MTHA`, `ETHA`, etc. son gas y no deben entrar como torio.
4. Mostrar una pista espectral condicional solo si el grupo tiene los canales. Cuatro pistas posibles:
   - `HSGR` y `HCGR`;
   - `HTHO` y `HURA`;
   - `HFK` (fracción y, si se declara, K %);
   - `HTPR` (Th/K).
5. Añadir QC visible:
   - `HURA` negativa (la última fila del archivo tiene −0,08828 ppm) se muestra y se marca, no se recorta;
   - `HFK` fuera de 0–1 en fracción o 0–100 en %;
   - **Hecho:** panel QC con referencias para gamma, densidad, neutrón y K, y ficha de unidad con factor; faltan DT y resistividad;
   - `HSGR`/`HCGR` no finitos;
   - `HTPR` frente a `HTHO/(HFK×100)`.
6. Probar:
   - el archivo abre con 5 grupos y 8.369 filas;
   - `60B` tiene 816 filas, 204 escalares y 4 vectores;
   - primera fila: `HTHO` 2,647491 ppm, `HURA` 0,860315 ppm, `HFK` 0,011224 m³/m³, `HSGR` 34,2636 gAPI, `HCGR` 28,7807 gAPI;
   - `HTPR` 2,3587418 coincide con `HTHO/(HFK×100)`;
   - la ficha de una muestra espectral se verifica y una alteración de bytes se rechaza;
   - un archivo sin HNGS no muestra la pista espectral.

**Criterio de aceptación:** una persona abre el archivo, elige `60B`, ve las cuatro pistas, hace clic en una muestra y explica de dónde salen Th, U y K.

### Fase 2 — “Se cruza”

**Estado:** cruces Th–K y densidad–neutrón con unidades compatibles, selección por punto o fila, fichas verificables de las entradas, cotejo visible de `HTPR`, línea de matriz y zona de separación opcionales, `Vsh` con pasaporte y escalas lineales, logarítmicas e invertidas por pista. La zona `NPHI < φD` muestra separación bajo los parámetros elegidos.

**Objetivo:** que el análisis visual sea interactivo y siga conectado a la evidencia.

- Crossplot **Th–K** con K en `%`, conversiones de fracción explícitas y color según `HURA`. Seleccionar un punto permite cotejar por separado los bytes de `HTHO` y `HFK`.
- Crossplot **RHOB–NPHI** en `COMCEN.010`, con eje del neutrón invertido, color por profundidad, rango visible documentado, línea de matriz `φD = φN` y zona `NPHI < φD` condicionadas a `ρma` y `ρf`. No se sombrea “gas”: la separación no lo prueba.
- Escalas logarítmica e invertida para resistividad, porosidad y neutrón. **Hecho:** se eligen por curva del grupo y se conservan durante la sesión.
- Comparación de `HTPR` declarado contra la fórmula; si no coincide, alerta.
- Pruebas con `COMCEN.010`: 585 filas; fila 1 con `RHOB` 2,482999802 g/cm³ y `NPHI` 12,069999695 `%LS`; 553 filas dibujadas y 32 con `RHOB = 0` conservadas en las pistas.

**Criterio de aceptación:** el crossplot no es una imagen suelta; cada punto se puede rastrear hasta su fila y sus bytes.

### Fase 3 — “Se calcula con pasaporte”

**Estado:** `φD` y `Vsh` lineal tienen pasaporte verificable, CSV completo, comparación de configuraciones y versiones, resumen de curva y persistencia explícita por texto versionado en **Curvas derivadas**. `verificar_lote` coteja fichas, pasaportes y CSV de curvas originales o calculadas.

**Objetivo:** curvas derivadas reproducibles, no solo dibujadas.

- Cada curva derivada guarda: fórmula, versión, parámetros, curvas de entrada, rango de filas, SHA-256 del DLIS y offsets de la primera y última muestra.
- `φD = (ρma − ρb)/(ρma − ρf)` con `ρma` y `ρf` elegidos y visibles. **Hecho:** presets de caliza, arenisca y dolomía; el pasaporte se coteja y rechaza alteraciones.
- `Vsh = (GR − GRmin)/(GRmax − GRmin)` con `GRmin`/`GRmax` explícitos (campos vacíos, sin valores por defecto escondidos), validación de unidad `gAPI`/`API`, conservación/conteo de filas fuera de `0–1` y recorte opcional explícito en el pasaporte. **Hecho:** probado en `COMCEN.010` (filas 307 y 1), `COMCEN.008` (fila 325) e IODP `HSGR`; `COMCEN.001 / GR` sin unidad se rechaza.
- Exportación con procedencia. **Hecho para Vsh y φD:** CSV con esquema versionado, fórmula, parámetros, valores antes y después del recorte y evidencia por fila. En φD, las filas con `RHOB <= 0` conservan lectura y bytes con el cálculo vacío y su motivo.
- Para explorar sensibilidad, guarda dos versiones con `ρma` o `GRmin`/`GRmax` distintos; el gestor muestra ambas sobre una sola lectura de la fila elegida.
- **Resumen de curva:** fórmula, parámetros, conteos, rango y evidencias de la primera y última fila. No sustituye el CSV por fila ni el pasaporte por muestra.
- **Persistencia explícita:** el texto `visor-dlis-derivadas-1` conserva configuraciones y versiones; al cargarlo se exige el mismo SHA-256 y se validan grupo, curva y parámetros. No se escribe solo a disco.

**Criterio de aceptación:** dos personas con los mismos parámetros obtienen el mismo número y pueden verificar de dónde salió.

| Fórmula vigente | Entrada y salida | Referencia del cálculo |
| --- | --- | --- |
| `phi_d` v1 | `RHOB`, `ρma` y `ρf` en g/cm³ → v/v | [Densidad–neutrón: balance de densidades](guia-densidad-neutron.md#5-calcular-φd-con-parámetros-explícitos). |
| `vsh_gr` v1 | `GR`, `GRmin` y `GRmax` compatibles con gAPI → v/v; recorte explícito | [Guía de Vsh lineal](guia-vsh.md). |
| `th_k` v1 | `HTHO` en ppm y K en % → ppm/% | [Guía espectral](guia-espectral.md) y cotejo `HTPR` del DLIS de IODP. |

La versión de una fórmula identifica sus reglas de cálculo. La versión de una configuración identifica un conjunto de parámetros elegido por el usuario; el esquema de CSV identifica el archivo exportado. Archie sigue fuera del cálculo ejecutable: requiere resistividad de formación, porosidad compatible y valores respaldados de `Rw`, `a`, `m` y `n`.

### Fase 4 — “Se comparte”

- CI para Linux x86_64, Windows x86_64, macOS ARM64 e Intel (ya hay borrador de workflow).
- Paquete comprimido por plataforma; `.deb`/AUR/`.msi` solo si hay usuarios reales.
- Piloto con una persona que no haya visto el visor; observar dónde duda.
- Documento formal con corpus, métricas, límites y citas.
- Presentación en el equipo definitivo, no solo en este.

**Criterio de aceptación:** otra persona completa el ejercicio espectral sin ayuda y puede verificar una ficha.

**Plantillas:** el botón **Triple combo** aparece cuando el grupo tiene una gamma compatible y el par RHOB–NPHI; abre las tres curvas en el mismo eje. **Espectro HNGS** y **Caso densidad–neutrón** cubren las otras dos plantillas.

## 4. Lo que no entra ahora

- Visor completo de los espectros `S1SP`/`S2SP` (254 canales): primero las curvas derivadas y los crossplots.
- Importación de formatos adicionales: el lector actual acepta DLIS v1. La ampliación se evalúa por separado.
- `UPDATE`, TIF, 32 bits y selección de elementos vectoriales: no son necesarios para el primer corte espectral.
- Clasificación automática de arcillas: el manual da tendencias, no una regla universal. Primero se muestra el dato y la relación; la interpretación se etiqueta aparte.
- Afirmar equivalencia con Techlog o Geolog: no es el objetivo ni se puede demostrar con este alcance.

### Abrir otros formatos

La interfaz ya consume lecturas a través de `OpenLog`. Para reutilizar las pistas sin presentar evidencia de otro formato como si fuera DLIS, el modelo deberá distinguir los campos comunes (valor, unidad, fila, huella e intervalo físico) de los propios de RP66 (`FRAMENO`, registro visible, segmento y `SOURCE`).

| Formato | Primer alcance y condición |
| --- | --- |
| **LAS 2.0 de registros de pozo** | Primer candidato. [Prueba sintética con `lasio`](evaluacion-las.md): `WRAP.NO`, columnas numéricas, orden, `NULL` declarado y evidencia por línea y bytes. Falta cotejar un archivo de campo con licencia documentada. LAS 3.0 y líneas envueltas requieren pruebas aparte. |
| **LIS 79** | Formato binario distinto de DLIS. Requiere lector propio y fichas con sus propios campos de evidencia. El corpus contiene fixtures de `dlisio` que servirían de control, con sus términos de licencia. |
| **CSV genérico / WITSML** | CSV externo necesita que el usuario indique qué columna es el eje y qué unidades se conocen. WITSML necesita un alcance explícito de versión y metadatos. Son evaluaciones separadas; los CSV exportados de Vsh y φD se cotejan contra su DLIS. |

## 5. Decisiones y riesgos

| Decisión | Motivo |
| --- | --- |
| `HFK` se muestra como fracción y K % solo con conversión explícita | El archivo lo declara en `m3/m3`; el manual y `HTPR` usan K %. |
| `HURA` negativa se conserva | Es un valor observado; recortarlo ocultaría un problema de QC. |
| La pista espectral es condicional | Evita confundir gas en ppm con Th/U y no promete curvas que el archivo no tiene. |
| Los parámetros petrofísicos son del usuario | `ρma`, `ρf`, `Rw`, `a`, `m`, `n` no están garantizados en el DLIS. |
| La interpretación se separa del cálculo | El proyecto conserva la distinción entre dato, inferencia y desconocido. |

Riesgos: licencias del corpus (IODP CC0; Volve sin reventa; original por confirmar), unidades históricas, valores negativos, crossplots con pocos puntos y la tentación de añadir módulos antes de validar la cadena de evidencia.

## 6. Siguiente acción

**Fases 1–3, corte actual:** pistas HNGS y densidad–neutrón, cruces, cotejo HTPR, escalas por pista, pasaportes de `φD` y `Vsh`, comparación de versiones, resumen de curva, persistencia explícita, QC de gamma/densidad/neutrón/K, ficha de unidad, exportaciones y cotejo por lote. Queda el QC fino de otras familias y la verificación en más plataformas.

La Fase 4 lleva el visor a otras máquinas y a una persona que no lo haya visto.

El backlog detallado, con tareas de producto, rendimiento, UX, pruebas, investigación y patente, está en [`TASK.md`](TASK.md).
