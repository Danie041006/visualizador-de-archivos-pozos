# Bitácora de ingeniería inversa: caso de GR

Las conclusiones de esta página se refieren a `archivos_dlis/1API_0001__PR_1API_0001__PR.dlis` (**34.497.862 bytes**) con SHA-256:

```text
0719146139a88d770e93836595fbab77c25086008abfc87588782853b0cffbf6
```

La huella identifica la secuencia de bytes. Una firma del productor o un historial de custodia serían evidencias diferentes.

## Métodos que se cruzaron

| Fuente | Qué permite afirmar |
| --- | --- |
| **REA** `inspect_byte_entropy`, `ev_6715dd110c05244cd31da71a538c21fc7df5acf2236beb5a1466c2c33d972b84` | Identidad completa del archivo por tamaño y SHA-256. |
| **REA**, `ev_4e566f072c359ec7d5a78013978cd4af9396d7483bce8c81c20b0a661f5c1b3f` | La ventana física de 118 bytes que empieza en `0x10C3764` se inspeccionó bajo la misma huella. El resultado entrega entropía y alcance, sin interpretar la estructura DLIS. |
| **Lectura binaria directa + [RP66 v1](https://energistics.org/sites/default/files/RP66/V1/Toc/main.html)** | Ubicaciones exactas, tamaños, tipos, orden de canales, bytes originales y sumas de control. |
| **[dlisio](https://github.com/equinor/dlisio) 1.0.5** | Comparación independiente de grupos, canales, profundidades y valores decodificados. |
| **[Prueba Rust del archivo](../tests/archivo_real.rs)** | El adaptador del visor llega a los offsets comprobados y conserva el valor y su representación. |

### Inventario observado

- Etiqueta inicial de 80 bytes, con `V1.00RECORD`.
- 47 archivos lógicos, 47 grupos con datos, 302 definiciones escalares de `CHANNEL` —incluidos los canales de profundidad— y 309.661 filas de `FDATA`.
- Ejes de profundidad en metros y pies. Representaciones de muestra observadas: `FSINGL` (2), `FDOUBL` (7) y `SNORM` (13). La dimensión observada es `[1]`.
- Los 309.990 campos anunciados como checksum contienen `00 00`. Al aplicar el [apéndice E de RP66](https://energistics.org/sites/default/files/RP66/V1/rp66v1_appe.html), ninguno coincide. El primer campo está en `0xD0` y el cálculo da `0x7F77`. El recorrido estructural llega al final del archivo. El motivo de las discrepancias sigue sin determinarse.

### Artefacto del visor

La compilación de la primera demostración es un ELF ARM64 de 14.922.232 bytes con SHA-256 `7d36b0382067b80fc39b96e60f4d68fcb2b68cc7829ffdf5ea9dd41476781e53`. REA la identificó como `ev_bb206358b243b6d3c83feb5cdbf1ba751fcd8b26bb71ce8a8b28d01e21e63a01`. Esa compilación no contiene la sección `.dep-v0`, así que REA no pudo auditar las dependencias embebidas; la ausencia de esa sección no demuestra que no existan. La huella depende del binario y no autentica el origen del ejecutable.

## Seguir la fila 326

Archivo lógico **7**. `FRAME` `[0,1,COMCEN.008/BOREHOLE-DEPTH/1/.15240/M]`, origen 0 y copia 1. Canal `GR`, descripción `Gamma Ray`.

| Offset físico | Bytes / dato | Interpretación |
| --- | --- | --- |
| `0x10C3764` | `00 76 FF 01` | Cabecera del registro visible. `0x0076` son 118 bytes. |
| `0x10C3768` | `00 72 05 00` | Segmento de 114 bytes. `05` activa checksum y relleno; tipo `00` con formato indirecto corresponde a `FDATA`. |
| `0x10C3799` | `81 46` | Número de fila grabado, `UVARI`: `((0x81 & 0x3F) << 8) + 0x46 = 326`. |
| `0x10C379B` | `40 AA 53 39 C0 EB ED FB` | Inicio de valores de la fila. `INDEX423`, `FDOUBL`, **3.369,6128 m**. |
| `0x10C37A3` | 4 bytes | Espacio de `SP`, entre la profundidad y `GR`. |
| `0x10C37A7` | `C4 79 D0 00` | `GR`, `FSINGL`: **−999,25 gAPI**. `0x10C379B + 8 + 4`. |
| `0x10B9D94` | `02` | Metadato que declara `FSINGL` para `GR`. |
| `0x10B9D99` | `67 41 50 49` | Texto `gAPI` del canal. El byte de longitud está antes del texto. |

Los vecinos decodifican aproximadamente a **29,0** y **28,9 gAPI**. La primera fila es **26,1 gAPI**, a **3.320,0828 m**, de `41 D0 CC CC` en `0x10BA2D6`.

### Observaciones que abren preguntas

| Observación | Qué falta por establecer |
| --- | --- |
| `−999,25` aparece en `GR` de `COMCEN.008` en las filas 326, 1.852 y 4.758. | La causa y si el productor lo definió como código de ausencia. En el visor se muestra como **posible hueco** solo en esta curva y huella. |
| `COMCEN.008` y `COMCEN.011` tienen 4.758 profundidades iguales y comparten las series de `GR`, `CALI` y `TENS`. | Cómo se generó la coincidencia. [Cada grupo conserva su identidad y ruta de evidencia](#series-iguales-con-fuentes-declaradas-distintas). |
| Veintiún grupos tienen cuatro filas de un canal `DUMM` con valor cero. | Si son rellenos operativos, marcadores del exportador u otro convenio. |

## Reproducir la lectura

Desde la carpeta del proyecto, esta comprobación mínima abre el archivo solo para lectura. También se puede hacer el primer ejercicio sin terminal desde el visor.

```python
from hashlib import sha256
from pathlib import Path
from struct import unpack

path = Path("archivos_dlis/1API_0001__PR_1API_0001__PR.dlis")
with path.open("rb") as file:
    print(sha256(file.read()).hexdigest())
    file.seek(0x10C37A7)
    raw = file.read(4)
    print(raw.hex(" ").upper(), unpack(">f", raw)[0])
```

Para repetir la comparación semántica en un entorno de estudio con `dlisio==1.0.5`:

```python
from dlisio import dlis

with dlis.load("archivos_dlis/1API_0001__PR_1API_0001__PR.dlis") as files:
    frame = next(group for group in files[6].frames if "COMCEN.008/" in group.name)
    rows = frame.curves()
    for row in rows[324:327]:
        print(row["FRAMENO"], row["INDEX423"], row["GR"])
```

La prueba del lector se ejecuta con el comando de [Inicio](../README.md). Para cada archivo nuevo, registra la huella, la operación de REA, el rango revisado, el resultado independiente y las preguntas abiertas antes de extender una regla del visor.

## Comparar con Colab: INDEX4150

**Identidad observada.** El único grupo con índice `INDEX4150` es `[0,1,COMCEN.001/BOREHOLE-DEPTH/1/.005000030517578/M]`, del archivo lógico 1. Las 13 columnas y las primeras 20 filas coinciden con la tabla compartida a la precisión impresa. `R1_F1` no aparece como texto en este DLIS; no sabemos cómo se asignó ese rótulo en Colab. El grupo tiene **141.359 filas**, de **3.594,998045 a 4.301,792359 m**.

| Canal | `LONG-NAME` | `UNITS` | Fila 1: valor y bytes | Fila 122.932: offset |
| --- | --- | --- | --- | --- |
| `GR` | `Gamma Ray` | No declarada | 41,699997 · `42 26 CC CC` en `0x171E` | `0xE46E73` |
| `CALI` | `Caliper` | `INCHES` | 8,67 · `41 0A B8 52` en `0x1706` | `0xE46E5B` |
| `CAL2` | `Caliper` | `INCHES` | 9,77 · `41 1C 51 EC` en `0x172A` | `0xE46E7F` |
| `DEVI` | `Deviation` | No declarada | 1,65 · `3F D3 33 32` en `0x170A` | `0xE46E5F` |

**Caídas sincronizadas.** Las cuatro curvas tienen `−999,25` en las mismas **2.059 filas**. La primera es la **122.932**, a **4.209,656797 m**. Allí cada canal tiene su propia posición física y los mismos cuatro bytes `C4 79 D0 00` (`FSINGL`). Esto explica las excursiones hacia −1000 en la gráfica. Su patrón es compatible con un código de ausencia, pero no se ha confirmado la explicación del productor. El visor conserva las muestras en la escala de este grupo.

**Evidencia física.** REA verificó la huella y acotó el registro visible de la fila 1 (`0x16BA`, 118 bytes; `ev_38d08adbcd3b58a08b7898605129be294d2cfca4b23efc46839ae00df25aca2a`) y el de la fila 122.932 (`0xE46E0C`, 122 bytes; `ev_20e7f740d8666942739bbecdb006c324e85e9b79cc9ac9fec94454ad77f29b7b`). La lectura RP66 y la prueba Rust comprueban los canales, los offsets y su decodificación, que REA no interpreta como DLIS.

Para repetir la comparación en Colab, instala `dlisio==1.0.5`, sube el DLIS y ajusta su ruta:

```python
from dlisio import dlis
import numpy as np

ruta = "/content/1API_0001__PR_1API_0001__PR.dlis"
with dlis.load(ruta) as files:
    frame, = [f for logical in files for f in logical.frames if f.index == "INDEX4150"]
    rows = frame.curves()
    print(frame.name, frame.index, len(rows))
    print(rows.dtype.names)
    print(rows[:20])

    bajas = rows["GR"] == -999.25
    for name in ("CALI", "CAL2", "DEVI"):
        np.testing.assert_array_equal(rows[name] == -999.25, bajas)
    print(bajas.sum(), rows["FRAMENO"][bajas][0], rows["INDEX4150"][bajas][0])
```

La última línea debe mostrar `2059`, `122932` y una profundidad cercana a `4209.656797`. `FRAMENO` coincide con la posición de fila en este grupo; el visor distingue ambos campos porque otros grupos podrían numerarse de otra manera.

## De una curva a toda la fila

**Cómo se organiza.** La profundidad es el primer valor de la fila; `FRAMENO` es un entero `UVARI` almacenado justo antes. El `FRAME` establece el orden de los canales. En **Copiar ficha**, `>` señala la curva seleccionada, `+N` se cuenta desde el primer valor y `0x…` desde el inicio del archivo. El mapa abarca el número grabado y los valores, sin incluir la referencia al grupo, el relleno ni la suma de control.

| Fila observada | Número grabado | Bloque de valores (fin excluido) | Qué muestran los bytes y `dlisio` |
| --- | --- | --- | --- |
| `COMCEN.001`, lógico 1, fila 122.931 | `C0 01 E0 33` en `0xE46DD1` | `[0xE46DD5, 0xE46E09)` | Profundidad **4.209,651797 m** y valores distintos; `GR` = **56**. |
| Mismo grupo, fila 122.932 | `C0 01 E0 34` en `0xE46E4B` | `[0xE46E4F, 0xE46E83)` | Profundidad **4.209,656797 m**; los **11** canales de medición contienen `C4 79 D0 00` (`−999,25`). |
| Mismo grupo, fila 122.933 | `C0 01 E0 35` en `0xE46EC5` | `[0xE46EC9, 0xE46EFD)` | Profundidad **4.209,661797 m**; `GR` vuelve a **≈56,1**. |
| `COMCEN.008`, lógico 7, fila 326 | `81 46` en `0x10C3799` | `[0x10C379B, 0x10C37D7)` | Profundidad **3.369,6128 m**; los **13** canales de medición contienen `C4 79 D0 00`. |
| `COMCEN.002`, lógico 2, fila 1 | `01` en `0x106CC94` | `[0x106CC95, 0x106CCB1)` | `DIPA`, `GRAD` y `DIP` contienen `−999,25`; `DRIF` (≈1,59) y `DRAZ` (≈84,5) contienen otros valores. |
| `COMCEN.001`, lógico 15, fila 1 | `01` en `0x15410C5` | `[0x15410C6, 0x15410F4)` | Nueve canales `FSINGL` contienen `−999,25`; `TENS` es `SNORM`, **2 bytes**, y guarda `00 00` (0) en `0x15410F2`. |

**Alcance.** En los 47 grupos de esta huella, `dlisio` encontró **53.188 filas** con al menos una medición igual a `−999,25`. De ellas, **2.833** lo tienen en todos los canales de medición y **50.355** tienen una mezcla. Se excluyó el canal de profundidad. Son posiciones de fila por grupo; varias pueden cubrir las mismas profundidades. En el lógico 1 son siempre los 11 canales juntos, en las 2.059 filas ya observadas.

**Qué permite concluir.** Las caídas de `COMCEN.001` se observan en valores completos de 4 bytes, repetidos en el lugar que declara el esquema, con profundidad y número de fila legibles. El patrón es compatible con datos ausentes, pero su causa y significado para cada canal requieren documentación del productor. Hay filas mixtas; descartar una fila entera por una sola cifra eliminaría los otros valores almacenados en ella.

### Evidencia REA de esta comparación

`inspect_byte_entropy` liga cada ventana a la misma huella. En 44 bytes mide **3,957 bits/byte** para las mediciones de la fila anterior y **2,000** para las de la fila 122.932. La entropía describe la distribución de bytes. La lectura física confirma la secuencia exacta; RP66 y `dlisio` sirven para comprobar su decodificación.

| Ventana física | Evidencia |
| --- | --- |
| Tres registros visibles seguidos: `0xE46D92`, 366 bytes | `ev_a6439285a3611a3842be91a689b5460a16941965f061ed6e3d71b7fc7bc6eba9` |
| Mediciones de la fila 122.931: `0xE46DDD`, 44 bytes | `ev_bf45bf4f55b4f32bd10135f79243c179f580a63fd3ddb14a91c0a0d5cf0955a6` |
| Mediciones de la fila 122.932: `0xE46E57`, 44 bytes | `ev_f77b1d1c83104a9f35458e529d39ebe7bf268c1484a39cc51fc5ba857c8650d0` |
| Mediciones de la fila 326: `0x10C37A3`, 52 bytes | `ev_f5a1f01d1fe708ba18191ab4d750c2c770dd29eb5d77e4260676726f1fe5be14` |
| Registro visible del contraejemplo del lógico 2: `0x106CC62`, 82 bytes | `ev_a56a325b621960b94c7f5b11e715cf7cf67f6a91b6593fe7e50acfd4dc0a2059` |
| Registro visible con `SNORM` del lógico 15: `0x1541090`, 102 bytes | `ev_2a760d157acccff7d0b432365cf61905afb235d85591aa6f7c5024621d5aeffd` |

### Comprobar una ficha

En el visor, pulsa **Ejemplo de Colab**, escribe `122932` en **Fila**, pulsa **Ir** y luego **Copiar ficha**. Pega el texto y localiza el rango de 52 bytes y la línea `> +36 | 0xE46E73 | GR …`. `+36` incluye los ocho bytes de profundidad y los siete canales de cuatro bytes que preceden a `GR`.

Después de cotejar la huella del archivo, reproduce ese tramo en solo lectura y compara `valores.hex(" ")` con el bloque copiado:

```python
from struct import unpack

with open("archivos_dlis/1API_0001__PR_1API_0001__PR.dlis", "rb") as archivo:
    archivo.seek(0xE46E4B)
    numero = archivo.read(4)
    valores = archivo.read(52)
    print(numero.hex(" "), int.from_bytes(numero, "big") & 0x3fff_ffff)
    print(valores.hex(" "))
    profundidad, *mediciones = unpack(">d11f", valores)
    print(profundidad, mediciones)
```

Para reproducir el recuento de todo el archivo con `dlisio==1.0.5`, compara las columnas de medición por fila. En el archivo observado, las dos primeras columnas son `FRAMENO` y el índice de profundidad:

```python
from dlisio import dlis
import numpy as np

alguna, todas = 0, 0
with dlis.load("archivos_dlis/1API_0001__PR_1API_0001__PR.dlis") as files:
    for logical in files:
        for frame in logical.frames:
            rows = frame.curves()
            coincidencias = np.column_stack([
                rows[name] == -999.25 for name in rows.dtype.names[2:]
            ])
            alguna += np.count_nonzero(coincidencias.any(axis=1))
            todas += np.count_nonzero(coincidencias.all(axis=1))
print(alguna, todas, alguna - todas)
```

## Verificar una ficha contra el DLIS

Con el DLIS abierto, usa **Verificar ficha**, pega el texto de **Copiar ficha** y pulsa **Verificar**. El visor vuelve a localizar el grupo, canal y fila en la copia leída al abrir el archivo. Coteja SHA-256, el tipo, los valores impresos con sus unidades, los offsets, los bytes y el mapa si está presente. Las notas sobre la regla de vista y la inspección REA quedan como contexto de quien emitió la ficha.

| Prueba de la ficha de `COMCEN.001 / GR`, fila 122.932 | Resultado observado |
| --- | --- |
| Ficha copiada desde el visor y pegada con el original abierto | Coinciden `0xE46E73`, `C4 79 D0 00` y los 52 bytes del mapa. |
| Cambiar `00` por `01` en los bytes de la línea `Valor:` | Rechazo por diferencia de bytes; el visor indica el valor hexadecimal del archivo. |
| Sustituir el offset del valor `0xE46E73` por `0xE47A5D` | Rechazo por offset. Ese segundo offset pertenece a `GR` de la fila 122.957 y también contiene `C4 79 D0 00`. |
| Pegar la ficha original con una copia de prueba del DLIS abierta | Rechazo por huella. La copia conserva la ventana de la muestra; solo se cambió un espacio de la etiqueta inicial (offset 79) por `Q`. |

**Cómo se cotejó el caso con REA.** `inspect_byte_entropy` fijó la huella y el alcance de la ventana de 56 bytes (`FRAMENO` más los valores) en `0xE46E4B` para la fila 122.932 (`ev_00a8924ffaabf262d74716b082d29f140bd49b864c1750b23b697b7a2cf8aded`) y en `0xE47A35` para la 122.957 (`ev_d8aace478075d521932fb1466c37c753ad4899a2fa29fd863783791e182ec77d`). La lectura directa confirmó los mismos cuatro bytes de `GR` en offsets distintos. La copia controlada tiene SHA-256 `78573a183fe8d62436564208e65d4e1255dc94627f1cb6b2f000ff0f10eee0c2` y fue inspeccionada en la primera ventana (`ev_177f2b33faac5bebf3dd533937e81d52dbc12141ab26b384bd7a9e411f77aae5`). La comparación byte a byte confirmó que esa ventana no había cambiado.

## Series iguales con fuentes declaradas distintas

**Observado en este DLIS.** `COMCEN.008` (lógico 7) y `COMCEN.011` (lógico 10) tienen los mismos 4.758 pares de profundidad y valor, en el mismo orden, para `GR`, `CALI` y `TENS`. Los ejes son `FDOUBL` en metros; las tres mediciones son `FSINGL`, con unidades `gAPI`, `in` y `lbm`, respectivamente. Con `dlisio`, al excluir de este recuento las tres filas con `−999,25`, quedan **1.050** valores distintos para `GR`, **520** para `CALI` y **912** para `TENS`. `dlisio` también identificó 21 curvas constantes `DUMM` de cuatro filas que coinciden entre sí.

**Qué dice la fuente.** En cada grupo, los tres canales tienen un `SOURCE` que referencia un `TOOL`, según [RP66 v1, §5.5.1](https://energistics.org/sites/default/files/RP66/V1/rp66v1_sec5.html#5.5.1). El lógico 7 declara `COMCEN.008 [0,1]` y el lógico 10 declara `COMCEN.011 [0,1]`. Son dos objetos distintos del DLIS. En ambos, `TRADEMARK-NAME` repite el identificador del objeto y `GENERIC-NAME` contiene `.`. En los metadatos revisados de los dos lógicos, `RUN-NUMBER` y `DESCENT-NUMBER` están vacíos; no aparecen objetos `PROCESS` ni `SPLICE`. Sigue abierta la pregunta de si las series se copiaron, se generaron juntas o llegaron a coincidir por otro proceso.

| Archivo lógico | Eje | Intervalo de registros visibles con `FDATA` (fin excluido) | Offset de la profundidad, fila 326 |
| --- | --- | --- | --- |
| 7, `COMCEN.008` | `INDEX423` | `[0x10BA294, 0x11432BA)` | `0x10C379B` |
| 10, `COMCEN.011` | `INDEX425` | `[0x11B509E, 0x12301BC)` | `0x11BD669` |

| Curva | Offset del valor, fila 326, lógico 7 / 10 | Offset de `SOURCE`, lógico 7 / 10 |
| --- | --- | --- |
| `GR` | `0x10C37A7` / `0x11BD671` | `0x10B9DA0` / `0x11B4C8A` |
| `CALI` | `0x10C37AB` / `0x11BD675` | `0x10B9DDA` / `0x11B4CC4` |
| `TENS` | `0x10C37D3` / `0x11BD695` | `0x10BA0D7` / `0x11B4EE9` |

Los seis valores de esta fila contienen `C4 79 D0 00`. Los `OBJREF` de `GR` ocupan 18 bytes e incluyen el tipo `TOOL`, origen `0`, copia `1` y el nombre del objeto. REA registró las ventanas `0x10B9DA0` (`ev_f2825c9ecbf501b1e1d6ee346edc337a11f508ab5a790cfa383f44c64c789a1c`) y `0x11B4C8A` (`ev_4bd8a3f59cadded3c5cde234b2f23bbc7c19105f92df99970f7fed527711007c`) bajo la huella original. En la fila 326, el registro visible del lógico 7 ocupa 118 bytes desde `0x10C3764` (`ev_4e566f072c359ec7d5a78013978cd4af9396d7483bce8c81c20b0a661f5c1b3f`) y el del lógico 10 ocupa 106 desde `0x11BD632` (`ev_bab505d67b20f489a75c31e87b4057fffd7dccec1fff5be837fa4a5bc6ae2e9a`). Las ventanas de REA identifican el archivo y el alcance; la lectura RP66 identifica los campos.

**Prueba de la secuencia completa.** En una extracción local se concatenaron, fila por fila, los 8 bytes de profundidad y los 4 bytes de cada canal. Cada flujo derivado pesa **57.096 bytes**. El cotejo directo de los flujos dio igualdad byte a byte y REA calculó estos SHA-256:

| Canal | SHA-256 de ambos flujos derivados | Evidencia REA, lógico 7 / 10 |
| --- | --- | --- |
| `GR` | `8620b9093e563fc1cc82edab516533cd9aa56458ef4196e663e604800ab7f11d` | `ev_22ed43d1340542d06b6eaf2895ae2c0db4ea4e9b9a2aaed971c47460c936402d` / `ev_2184caeaaea76ee89c9a83de61d50ff5bf47f2506b5d653c72d2d974b2461711` |
| `CALI` | `3f0891b6dcf1e80f2be9c9e19d1e1e03d595b920c27809a31c91a819fa196105` | `ev_0c3380c9b0ed8a0c1df2e8f0c9070f6981e57ad20b80eb6ee8079951624a6b73` / `ev_74618dc6dbdcc6470d431d488cb9b00ef860df120c16d4fd80dbd0357585bb5a` |
| `TENS` | `72b3dbca2ca92dcf1b60460cd5114d2441b9a831731852841a0085dea5562c20` | `ev_57176a3f25453d0cfd94194734974aea8d781edb97039db4b503ff98513cd91c` / `ev_6905e1e845f35a5efa80bd873dd2ccc6bba36c2d203bf838520c408b0f6d487d` |

**Reproducción independiente.** Con `dlisio==1.0.5`, ejecuta el [cotejo](cotejar-series.py) desde la carpeta del proyecto. El programa usa el índice interno de `FDATA` de esa versión para ubicar cada registro y lee sus bytes del archivo. Para cada candidato muestra cuántos pares coinciden, el offset de la fila 326 y el `SOURCE` que resuelve `dlisio`.

```sh
original=archivos_dlis/1API_0001__PR_1API_0001__PR.dlis
python3 docs/cotejar-series.py "$original" GR
# Repite con CALI y TENS. Lee también ambos OBJREF de GR:
od -An -tx1 -j "$((0x10B9DA0))" -N 18 "$original"
od -An -tx1 -j "$((0x11B4C8A))" -N 18 "$original"
```

Las huellas de la tabla corresponden a los pares concatenados. El criterio del visor admite que ambos canales tengan la unidad sin declarar y exige igualdad de la etiqueta cuando está presente. Las profundidades y valores se comparan en el orden grabado.

### Control: un byte en la última fila

Se generó una copia de los mismos **34.497.862 bytes**. La lectura directa de todo el archivo encontró un único cambio: `00 → 01` en `0x1230194`. El `GR` de `COMCEN.011` en la fila **4.758** pasa de `C4 79 D0 00` a `C4 79 D0 01` en `0x1230191`. El original conserva su SHA-256 `0719146139a88d770e93836595fbab77c25086008abfc87588782853b0cffbf6`. La copia tiene SHA-256 `27e8d649dc3b0aeeeb0c63bf8e556a01cc438970db15d5c30e743bc256da956c`.

REA inspeccionó la misma ventana de cuatro bytes en el [original y la copia](rea-control-ultima-fila.json), con IDs `ev_1e11413324d10713ecd293ad71a7d3df53c5e4a1b87b21e048a0cd0d6b712570` y `ev_159bf1cd5746ff90b7c2f10df68308f83737a6d9b709fcf8e0e9433638e53f43`. La operación fija el alcance y la huella; la diferencia de un byte se comprobó leyendo los dos archivos.

Para crear tu copia desde la carpeta del proyecto:

```sh
python3 - <<'PY'
from hashlib import sha256
from pathlib import Path

original = Path("archivos_dlis/1API_0001__PR_1API_0001__PR.dlis")
data = bytearray(original.read_bytes())
if sha256(data).hexdigest() != "0719146139a88d770e93836595fbab77c25086008abfc87588782853b0cffbf6":
    raise SystemExit("La huella del original no corresponde a este ejercicio.")
data[0x1230194] = 0x01
with Path("ultima-fila-alterada.dlis").open("xb") as copy:
    copy.write(data)
print(sha256(data).hexdigest())
PY
python3 docs/cotejar-series.py ultima-fila-alterada.dlis GR
```

Abre la copia en el visor y elige **Grupo de curvas → COMCEN.008 / lógico 7**, **Ver una curva → GR**, y **Fila → `326` → Ir**. Los bytes de esa fila se mantienen. Pulsa **Buscar coincidencias**: el visor indica que no hay otra curva con la secuencia completa. El cotejo independiente encuentra **4.757** pares iguales y sitúa la diferencia en la fila **4.758**. `CALI` y `TENS` siguen coincidiendo en las 4.758 filas.

**Aceptación gráfica.** En el original, **Ir a la muestra coincidente** mantuvo la fila 326 al pasar de `GR` del lógico 7 al 10. La operación funcionó también con una ventana de **810 × 610**. La ficha del destino verificó `C4 79 D0 00` en `0x11BD671` y los **48 bytes** de valores de su fila.
