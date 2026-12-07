# Guía para entender los rayos gamma espectrales

Esta guía es para alguien que **no es geólogo ni ingeniero petrolero**. No pretende convertirte en petrofísico en una tarde; pretende que puedas abrir el DLIS, reconocer las curvas, entender qué significan y distinguir lo que el archivo dice de lo que tú estás interpretando.

La regla del proyecto: **primero el dato, después la interpretación, y siempre separados**.

## 1. La idea en una frase

El registro gamma convencional resume la radiación natural que recibe el detector en **un solo número**. El registro espectral usa también la energía de los fotones para estimar las contribuciones de **torio (Th)**, **uranio (U)** y **potasio (K)**.

Es como escuchar una orquesta:

- **GR convencional:** mide el volumen total. Sabes que hay música, pero no qué instrumento suena.
- **GR espectral:** separa violines, trompetas y tambores. Ahora puedes decir cuánto aporta cada uno.

Esa separación no se puede inventar a partir de un GR normal. Si un archivo solo tiene `GR`, no se pueden derivar `THOR`, `URAN` y `POTA`: haría falta que la sonda hubiera medido el espectro de energías.

## 2. Qué es la radiación gamma natural

Algunos núcleos atómicos son inestables y se desintegran emitiendo energía. En las rocas, las fuentes naturales más importantes son:

- **Potasio-40 (K):** un isótopo del potasio. Está en minerales como las arcillas, los feldespatos y las micas.
- **Torio-232 (Th):** suele estar en arcillas, minerales pesados y algunos accesorios.
- **Uranio-238 (U):** puede estar en arcillas, pero también en materia orgánica, fosfatos o fracturas, donde precipita.

El detector no ve “átomos” directamente: cuenta **fotones gamma** y mide su energía. Cada elemento tiene picos característicos. El HNGS usa esa información para estimar concentraciones.

## 3. Las curvas que vas a ver

En el archivo de IODP `390-U1557D_TripleCombo_011PUP.DLIS`, grupo `60B`, aparecen estas curvas:

| Curva | Nombre largo | Unidad | Qué significa |
| --- | --- | --- | --- |
| `HSGR` | HNGS Standard Gamma Ray | `gAPI` | Gamma total del espectro; el “GR” de referencia. |
| `HCGR` | HNGS Computed Gamma Ray | `gAPI` | Gamma calculado sin la contribución del uranio. |
| `HTHO` | HNGS Formation Thorium | `ppm` | Concentración de torio. |
| `HURA` | HNGS Formation Uranium | `ppm` | Concentración de uranio. |
| `HFK` | HNGS Formation Potassium | `m3/m3` | Estimación de potasio de la formación; se guarda como fracción en este DLIS. |
| `HTPR` | HNGS Thorium/Potassium Ratio | sin unidad | Relación Th/K; la herramienta usa K en %. |
| `HTUR` | HNGS Thorium/Uranium Ratio | sin unidad | Relación Th/U. |
| `HUPR` | HNGS Uranium/Potassium Ratio | sin unidad | Relación U/K. |
| `MSGR`, `MCGR`, `PSGR`, `PCGR` | variantes declaradas | `gAPI` | Curvas que el archivo declara alrededor de `HSGR`/`HCGR`; no son un error calculado por el visor. |
| `S1SP`, `S2SP` | espectros de detectores | 254 canales | El espectro crudo; todavía no se dibuja en el visor. |

**Incertidumbre declarada, no un error absoluto.** En el grupo `60B` el archivo declara `MSGR` y `PSGR` junto a `HSGR`, y `MCGR`/`PCGR` junto a `HCGR`. El visor exige que cada pareja use canales únicos con unidad gamma compatible (`gAPI` o `API`); si falta una variante o la unidad no es compatible, no muestra nada y no deduce la que falta. En la cabecera de la pista central aparecen la lectura central de la fila y, en una línea aparte, los valores `MSGR`/`PSGR` (o `MCGR`/`PCGR`) de esa misma fila. El visor **no** calcula una desviación, no presenta la diferencia como ±error y no infiere la estadística de la herramienta: son curvas declaradas por el archivo. La banda sombreada a lo largo de la pista todavía no está dibujada; queda pendiente.

**Ojo con las unidades.** `HFK` está en `m3/m3`, que es una **fracción** (0,011224 significa 1,1224 %). El manual y la relación `HTPR` usan K en **porcentaje**. Por eso:

```text
K % = HFK × 100
HTPR ≈ HTHO / (HFK × 100)
```

En el cruce, la multiplicación por 100 se aplica si `HFK` declara `m3/m3` (o `m³/m³`, `m^3/m^3`). Cuando ya declara `%`, se dibuja el valor leído. La pista y la ficha conservan el valor y la unidad guardados. El botón **Th–K** requiere `HTHO` en `ppm` y un `HFK` compatible, ambos identificados sin ambigüedad en el mismo grupo.

## 4. Por qué importa la relación Th/K

Las arcillas son minerales de grano fino. Su contenido de K varía y la cantidad de Th medida también depende de los demás minerales de la roca. Algunas tendencias que se estudian con estas curvas son:

| Mineral | Tendencia general (no es una regla universal) |
| --- | --- |
| Illita | K relativamente alto; Th/K moderado. |
| Caolinita | K bajo; Th/K alto. |
| Clorita | K bajo; Th y U bajos; suele requerir otros indicadores. |
| Esmectita | Th y K variables; alta capacidad de intercambio catiónico. |

El crossplot **Th–K** ayuda a ver esas tendencias. Pero un punto no es una identificación: la mezcla de minerales, los minerales pesados, la materia orgánica y la alteración pueden moverlo. La interpretación de arcillas se hace con el contexto del pozo, no con un umbral aislado.

**El uranio es el más traicionero.** El U es soluble en ciertas condiciones y puede precipitar en fracturas, materia orgánica o zonas de alteración. Un pico de uranio **no** significa automáticamente “más arcilla”. Por eso existe `HCGR` (gamma sin U) y por eso el crossplot colorea los valores negativos de U.

## 5. Qué es un valor negativo de uranio

En la fila 816 del grupo `60B` de IODP, el DLIS guarda **−0,088282 ppm** en `HURA` (`BD B4 CD 4E` en `0xAFF04C`). La concentración física no puede ser negativa. El ruido estadístico del ajuste es una explicación posible; averiguar la causa de esta fila requiere los datos de adquisición y procesamiento.

El visor conserva el número y marca el punto en ámbar como observación de calidad. En un informe basta con decir: «El DLIS guarda un valor negativo de `HURA`; se conserva y queda pendiente explicar la causa».

## 6. Cómo usarlo en el visor

1. Abre `archivos_dlis/iodp-exp390-u1557d/390-U1557D_TripleCombo_011PUP.DLIS`.
2. Elige el grupo **`60B / lógico 1`**.
3. Pulsa **Espectro HNGS**. Se abren `HSGR`, `HTHO`, `HURA` y `HFK`. **HNGS con HCGR** sustituye la primera pista por la gamma corregida cuando el grupo declara una `HCGR` compatible.
4. En la fila 1 verás:
   - `HSGR` **34,2636 gAPI**
   - `HTHO` **2,647491 ppm**
   - `HURA` **0,860315 ppm**
   - `HFK` **0,011224 m³/m³** → **1,1224 %**
   - En la cabecera de `HSGR`, la línea inferior muestra `MSGR 30,96 · PSGR 37,56`; en la de `HCGR`, `MCGR 18,47 · PCGR 39,09`. Son las variantes declaradas de esa fila, no un error absoluto.
5. Pulsa **Th–K**. Cada punto toma dos lecturas de la misma fila: K % en el eje horizontal y Th ppm en el vertical.
6. Haz clic en un punto o escribe `1` y pulsa **Ir a fila**. Debajo del gráfico aparecen **las dos lecturas guardadas**, con su tipo, bytes y posición en el archivo: `HTHO` es `40 29 70 7F` en `0x548E3`; `HFK` es `3C 37 E5 92` en `0x548EB`. Para esa fila, la fracción guardada **0,011224167 m³/m³** da **1,122417 %** en el gráfico.
7. Usa **Copiar ficha de HTHO** o **Copiar ficha de HFK** y pégala en **Verificar ficha**. Con **Abrir fila en las pistas** puedes ver ambas curvas juntas y consultar más metadatos.
8. Despliega **Cotejo HTPR: torio / potasio** debajo de las fichas del cruce. En la fila 1, la lectura `HTPR` es **2,358741760**, y `HTHO / K (%)` da **2,358741738 ppm/%**. El visor prueba esta convención aunque el canal no declare unidad. Compara la diferencia absoluta con **0,0001 ppm/%**, una tolerancia del visor para este cotejo. **Copiar ficha de HTPR** copia la evidencia de la lectura guardada.
9. Escribe `816` y observa la marca ámbar por `HURA` negativa. El color es una observación de calidad; la posición del punto sigue usando Th y K. Una lectura de `HFK` fuera de 0–100 % se marca en su inspector; un K no positivo, fuera de intervalo o no finito impide el cotejo.

![Cruce Th–K del grupo 60B con la fila 1, la conversión de K y los bytes de ambas entradas](captura-th-k.png)

## 7. Lo que el archivo permite y lo que no

**Permite:**

- Ver la concentración de Th, U y K en cada fila.
- Comparar `HSGR` con `HCGR` para separar la contribución del uranio.
- Calcular la relación Th/K y explorar tendencias de arcillas.
- Distinguir el valor central de `HSGR`/`HCGR` y sus variantes declaradas `MSGR`/`PSGR` y `MCGR`/`PCGR` en la cabecera. La banda sombreada a lo largo de la pista sigue pendiente.
- Volver de un punto a la fila, los bytes y las posiciones físicas del torio y el potasio.

**No permite, sin más datos:**

- Decir el nombre exacto de la arcilla solo con Th/K.
- Calcular una saturación de agua o una porosidad sin parámetros.
- Corregir por diámetro de pozo, lodo, baritina o temperatura sin el informe de adquisición.
- Comparar concentraciones entre pozos sin calibrar.
- Convertir `HFK` a K % sin declarar la conversión.
- Tratar `HURA` negativa como una concentración física.
- Tratar `MSGR`/`MCGR`/`PSGR`/`PCGR` como un error absoluto o una desviación calculada por el visor; son curvas declaradas por el archivo.

## 8. Glosario mínimo

- **DLIS:** formato de archivo de registros de pozo (API RP66).
- **FRAME/CHANNEL:** grupo de curvas y curva individual dentro del DLIS.
- **gAPI:** unidad relativa de rayos gamma, calibrada con un patrón API.
- **ppm:** partes por millón; 1 ppm = 0,0001 %.
- **m3/m3:** fracción de volumen; 0,01 m³/m³ = 1 %.
- **HNGS:** sonda de espectrometría gamma de ambiente hostil (Schlumberger).
- **NGS:** sonda clásica de espectrometría gamma natural.
- **SGR/CGR:** gamma espectral total / gamma libre de uranio (nomenclatura clásica).
- **HSGR/HCGR:** equivalentes en la nomenclatura HNGS.
- **MSGR/MCGR/PSGR/PCGR:** variantes declaradas alrededor de `HSGR`/`HCGR`; el visor las muestra como dato, no como error calculado.
- **Th/K:** relación torio/potasio; se usa como indicador de arcillas.
- **PEF/Pe:** factor fotoeléctrico; otro indicador de litología.
- **QC:** control de calidad; en este proyecto, una alerta con fila, valor y bytes.

## 9. Plan de estudio en tres sesiones

### Sesión 1 — Reconocer

- Lee las secciones 1–3 de esta guía.
- Abre el archivo IODP y localiza `HSGR`, `HTHO`, `HURA`, `HFK`.
- Anota los valores de la fila 1 y la unidad de cada curva.
- Pregunta: ¿por qué `HFK` no está en %?

### Sesión 2 — Comparar

- Abre el crossplot Th–K.
- Identifica la nube principal y los puntos de bajo K.
- Busca un punto con U negativa y explica por qué se marca.
- Compara `HSGR` y `HCGR` en una fila con U alto.
- Pregunta: ¿qué cambia si multiplicas `HFK` por 100?

### Sesión 3 — Interpretar con cuidado

- Lee el Tema 3 del manual que compartiste (PDF 91–115; 3-41 a 3-66), en especial las páginas de Th/K y arcillas.
- Escribe tres columnas: **observado**, **inferido**, **desconocido**.
- Intenta una hipótesis de arcilla y escribe qué dato adicional necesitarías para confirmarla.
- Pregunta: ¿qué haría falta para pasar de “tendencia” a “mineral identificado”?

## 10. Fuentes para seguir investigando

- [IODP Hole U1557D — datos de logging](https://mlp.ldeo.columbia.edu/data/iodp-usio/exp390/U1557D/)
- [IODP HNGS — descripción de la herramienta](https://iodp.tamu.edu/tools/logging/MULT/hngs.html)
- [Zenodo 10558436 — dataset CC0](https://doi.org/10.5281/zenodo.10558436)
- [RP66 v1, capítulo 5 — canales y frames](https://energistics.org/sites/default/files/RP66/V1/rp66v1_sec5.html)
- [USGS — Spectral Gamma Borehole Logging](https://www.usgs.gov/mission-areas/water-resources/science/spectral-gamma-borehole-logging)
- [EPA — Natural Gamma and Spectral Gamma Borehole Logging](https://www.epa.gov/environmental-geophysics/natural-gamma-and-spectral-gamma-borehole-logging)
- Manual de perfiles que compartiste: Tema 3, “Perfiles Radioactivos” (PDF 91–115; 3-41 a 3-66).

## 11. La idea que deberías llevarte

El crossplot no “sabe” qué arcilla hay. **Tú construyes una hipótesis** con Th, U, K, la respuesta de otros registros y el contexto del pozo. El visor te ayuda a no perder de vista el dato: cada punto tiene una fila, unos bytes y una unidad declarada. Esa es la diferencia entre mirar una curva y poder defenderla.
