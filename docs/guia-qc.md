# Guía de QC y unidades: señales con evidencia

Esta guía explica el panel **QC de la curva** y la **ficha de unidad**. La idea es sencilla: el visor **no corrige ni recorta**; muestra lo que el archivo guarda, señala lo que podría necesitar revisión y conserva el byte de cada señal.

## 1. Qué es QC aquí

QC significa *quality control*, control de calidad. En este visor:

- **No** reemplaza datos faltantes.
- **No** corrige por hoyo, lodo, temperatura ni calibración.
- **No** decide si una roca es buena o mala.
- **Sí** cuenta ceros, negativos, valores no finitos y valores fuera de una referencia.
- **Sí** muestra la fila, el valor, la unidad y los bytes de las primeras señales.
- **Sí** permite copiar un informe de sesión para revisarlo con otra persona.

La regla de oro: **una señal de QC es una pregunta, no una conclusión**.

## 2. Cómo abrirlo

1. Abre `archivos_dlis/1API_0001__PR_1API_0001__PR.dlis`.
2. Pulsa **Caso densidad–neutrón**.
3. Elige la fila **307**.
4. En el inspector, despliega **QC de la curva**.

En `COMCEN.010 / RHOB` verás:

```
585 filas · 585 finitas · 0 no finitas · 32 ceros · 0 negativos
Referencia: densidad 1,80–3,05 g/cm³ (referencia de QC, no regla universal)
Rango observado: 0 g/cm³ .. 2,727 g/cm³
97 filas marcadas; se muestran las primeras 8.
```

¿Por qué 97? Porque las 32 filas con `RHOB = 0` y 65 filas por debajo de `1,80 g/cm³` quedan fuera de la referencia. El panel no las borra: las cuenta y muestra sus bytes.

![Panel QC de RHOB en COMCEN.010, fila 307](captura-qc.png)

## 3. Qué significa cada conteo

| Conteo | Qué pregunta responde |
| --- | --- |
| **Filas** | Cuántas muestras tiene el grupo. |
| **Finitas** | Valores numéricos utilizables. |
| **No finitas** | `NaN`, infinito o valores que no se pueden representar. |
| **Ceros** | Valores exactamente cero; pueden ser un hueco codificado o un dato real. |
| **Negativos** | Valores menores que cero; en gamma, densidad o concentraciones suelen pedir revisión. |
| **Fuera de referencia** | Valores fuera de un rango de QC documentado. No son “malos” automáticamente. |

El **rango observado** es el mínimo y el máximo reales de la curva. No es el rango de la gráfica.

## 4. Referencias usadas y sus límites

| Curva | Referencia del visor | Por qué |
| --- | --- | --- |
| Gamma (`GR`, `HSGR`, `HCGR`…) | 0–300 API | Rango de plausibilidad usado en un estudio de archivos públicos. |
| Densidad (`RHOB`, `RHOZ`, `DEN`) | 1,80–3,05 g/cm³ | Rango de QC del mismo estudio; no cubre minerales pesados ni rocas extremas. |
| Neutrón (`NPHI`, `TNPH`) | −5–60 % | Se convierte la fracción a % antes de comparar. |
| Potasio (`HFK`) | 0–100 % | Se convierte `m3/m3` a % con factor 100. |
| Sónico (`DT`, `DTC`, `DTCO`, `AC`) | 40–140 µs/ft o 131–459 µs/m | Rango de referencia del mismo estudio. |
| Resistividad (`RDEP`, `RMED`, `RT`, `LLD`…) | > 0 | Señal física; no hay rango universal. |

Las referencias de gamma, densidad y neutrón provienen de:

> Gyasi et al., *Four Quality-Control Failure Modes in Public Wireline-Log Archives*, 2026. DOI `10.69739/sjet.v3i2.2440`.

**No son reglas universales.** Un densidad de 3,2 g/cm³ puede ser real en una roca con minerales pesados; un neutrón negativo puede aparecer por calibración; un gamma negativo puede ser un problema de procesamiento o un valor codificado. El visor muestra la referencia y la evidencia para que **tú** decidas.

## 5. Copiar el QC

El botón **Copiar QC** genera un texto con:

- archivo, SHA-256, grupo y curva;
- referencia usada y unidad declarada;
- conteos y rango;
- primeras 20 filas marcadas, con valor, motivo, bytes y offset;
- una nota que aclara que es un **informe de sesión** y no sustituye el CSV ni el pasaporte.

Ese texto se puede pegar en un correo, una nota o un informe. No es una firma digital.

## 6. Ficha de unidad

El botón **Copiar ficha de unidad**, junto al valor, genera una ficha con:

- valor guardado y unidad declarada;
- representación;
- conversión aplicada y factor;
- resultado mostrado;
- bytes y offset;
- SHA-256 y fila.

Ejemplo con `HFK` en IODP `60B`, fila 1:

```
Valor guardado: 0,011224167 m3/m3
Unidad declarada: m3/m3
Conversión: K (%) = HFK × 100; el DLIS guarda la fracción.
Factor: ×100
Resultado mostrado: 1,122416742 %
Bytes: 3C 37 E5 92 en 0x548EB
```

La ficha **no cambia el valor**. El DLIS sigue guardando `0,011224167`; el 1,1224 % es la lectura convertida para K.

## 7. Qué no se puede concluir

- Que un valor fuera de referencia sea inválido.
- Que un cero sea siempre un hueco.
- Que un negativo sea siempre un error.
- Que el QC reemplace una revisión de adquisición, calibración o informe de pozo.
- Que el informe copiado certifique autoría o calidad.
- Que una referencia de 2026 sirva para todos los yacimientos y todas las herramientas.

## 8. Para entender el código

- `src/qc.rs`: conteos, referencias y marcas. La función `inspect` recorre la curva sin copiar toda la evidencia.
- `Session::curve_qc`: ejecuta el QC sobre la curva activa.
- `Session::unit_card`: construye la ficha de unidad para una muestra.
- `src/desktop/mod.rs::qc_section`: dibuja el panel y el botón **Copiar QC**.
- Pruebas: `qc::tests` y `tests/sesion_sintetica.rs`.

La explicación completa está en la [guía del código](guia-del-codigo.md).
