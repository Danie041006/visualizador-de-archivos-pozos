# C07 — Evaluación de LAS 2.0 con `WRAP.NO`

En el fixture sintético, las cuatro variantes coincidieron con `lasio 0.32` en los valores, los nulos, las unidades y el orden de profundidad. El cotejo de bytes recuperó los 9 tokens de cada variante, incluidos los del eje y los nulos.

**Aún no hay importador LAS en el visor.** [`src/lib.rs`](../src/lib.rs) expone `open_dlis` y la [apertura de escritorio](../src/desktop/mod.rs) llama a ese lector. Esta prueba es independiente del código de producción.

## Prueba reproducible

Desde la raíz del proyecto, con Python 3.13:

```sh
venv_dir="$(mktemp -d)"
python3 -m venv "$venv_dir"
"$venv_dir/bin/python" -m pip install --only-binary=:all: 'lasio==0.32' 'numpy==2.5.5'
"$venv_dir/bin/python" scripts/probar-las.py
```

Ejecutada con Python 3.13.5 en un entorno virtual fuera del proyecto. El [script](../scripts/probar-las.py) genera los bytes en memoria; el fixture es de elaboración propia y no contiene datos de campo. Usa las mismas tres filas en orden ascendente y descendente, cada uno con CRLF y con LF. CRLF es el fin de línea de la especificación CWLS; LF se probó como variante de tolerancia. La última línea no tiene terminador en ninguna variante.

La cabecera declara `VERS. 2.0`, `WRAP. NO`, `NULL. -1234.5` y tres columnas en orden: `DEPT.M`, `GR.GAPI` y `RHOB.G/CM3`. El eje leído es `1000.000 → 1000.500 → 1001.000 m` o su inverso, con `STEP` de `+0.5` o `-0.5 m`. `lasio` se ejecutó con `read_policy=()` y `null_policy="strict"`: devolvió `NaN` para `-1234.500` y `-1234.5`, y conservó `-999.25` como número. El script coteja la matriz completa y el eje con `lasio`; por separado, verifica cada lexema y su línea sobre los bytes originales, comprueba un intervalo absoluto esperado por variante e imprime la huella SHA-256.

| Variante | Fila de datos | Línea física | Intervalo del token `GR = -1234.500` |
| --- | ---: | ---: | --- |
| Ascendente, CRLF | 2 | 24 | `[523, 532)` |
| Descendente, CRLF | 2 | 24 | `[525, 534)` |
| Ascendente, LF | 2 | 24 | `[500, 509)` |
| Descendente, LF | 2 | 24 | `[502, 511)` |

## Procedencia para un futuro lector

1. **Fuente y línea.** Calcular el SHA-256 del archivo exacto y analizarlo en binario, sin convertir CRLF a LF antes de localizar los tokens. Contar las líneas físicas desde uno, incluida la cabecera. Contar por separado las filas de datos desde uno. Para `WRAP.NO`, exigir una línea de datos por fila y un token numérico por cada entrada de `~C`, en su orden. Una fila incompleta se puede diagnosticar por línea y offset sin tomar valores de la siguiente.
2. **Offset y longitud.** Para cada celda, guardar la columna, mnemónico y unidad declarados, la fila, la línea, el offset absoluto desde el byte cero y la longitud exacta en bytes. El intervalo es `[offset, offset + longitud)` y excluye los separadores y el fin de línea. Al verificar, comprobar el hash y extraer ese tramo del original: así se conserva el texto exacto, incluido el signo y los ceros de `+025.00`. El token del eje necesita su propio intervalo: en la segunda fila ascendente CRLF, `[512, 520)` recupera `1000.500` y `[523, 532)` recupera `-1234.500`.
3. **Nulos.** Conservar la declaración `NULL` de `~W` (texto, línea e intervalo) y el lexema de cada celda. Comparar numéricamente en decimal antes de convertir a coma flotante: `-1234.500` y `-1234.5` son el mismo centinela aunque ocupen distinto número de bytes. Representar la ausencia por separado del valor y de su evidencia original; mantener la fila para que las demás curvas sigan alineadas. Para este primer alcance, un eje nulo o inválido se debería rechazar con su ubicación.
4. **Eje.** Tomar los valores de la primera columna de `~A` y el mnemónico y unidad de la primera curva de `~C` (`DEPT` o `DEPTH` para este alcance). Conservar el orden físico incluso cuando la profundidad disminuye. Usar `STRT`, `STOP` y `STEP` para cotejar extremos, unidades y paso declarado; `STEP=0` indica que el paso no es constante según CWLS. La cabecera no se debe usar para generar, redondear ni reordenar profundidades.

Un futuro adaptador podría reutilizar `OpenLog` para exponer las curvas. La evidencia de LAS necesitaría campos propios: el modelo actual de [`Sample` y `Evidence`](../src/model.rs) incluye `FRAMENO`, registro visible y segmento, que no existen en LAS.

## Límites

Se probó un solo fixture, con tres filas, un paso constante y dos curvas además del eje. No se evaluaron archivos de campo, conformidad general con CWLS, filas malformadas, `STEP=0`, ejes de tiempo o índice, `WRAP.YES` ni LAS 3.0. Queda pendiente el cotejo previsto en el [plan](plan-petrofisica.md#abrir-otros-formatos) con un LAS de campo de licencia documentada.

Referencias: [CWLS, especificación LAS 2.0, actualización de febrero de 2017](https://kcpetrophysics.mynucleus.ca/LAS_2_Documentation_Feb2017.pdf), §§ 3, 5.3–5.5 y 5.8; [documentación de `lasio 0.32` sobre políticas de lectura y nulos](https://lasio.readthedocs.io/en/v0.32/data-section.html#handling-errors-with-read-policy-and-null-policy).
