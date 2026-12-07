# Preguntas de investigación que habilita el corpus

Este corpus no es una colección de datos “para entrenar” sin más. Es una base para estudiar **cómo se representa, se lee y se verifica** un registro DLIS. Estas son las preguntas que se pueden responder con los archivos descargados, separando siempre **observación**, **inferencia** y **pendiente**.

## 1. Cobertura real del formato

- ¿Qué estructuras aparecen en la práctica? ¿TIF, varios archivos lógicos, segmentos múltiples, registros cifrados, frames `TIME`, canales multidimensionales?
- ¿Qué códigos de representación aparecen además de `FSINGL`, `FDOUBL` y `SNORM`?
- ¿Qué tipos de índice y direcciones de profundidad hay? ¿Los ejes siempre son `BOREHOLE-DEPTH`?
- ¿Qué unidades y nombres de canales se repiten entre productores?

**Cómo se responde:** con `_procedencia/inventario.md`, `inventario-marcos.csv` y una inspección dirigida de los archivos que el inventario marque como especiales.

## 2. Convenciones de datos frente a reglas locales

- ¿`−999,25` es una convención del productor, del pozo o del canal? ¿Aparece en Volve, Fallon o Utah FORGE?
- ¿Qué proportion de filas mezcla `−999,25` con otros valores?
- ¿Los checksums del archivo original son un problema del lector, del productor o del estándar?
- ¿Qué metadatos (`SOURCE`, `TOOL`, `RUN-NUMBER`, `DESCENT-NUMBER`) permiten distinguir dos series idénticas?

**Cuidado:** una coincidencia en varios archivos no demuestra una convención universal. Hay que registrar el ámbito y los contraejemplos.

## 3. Trazabilidad de una muestra

- ¿Se puede pasar de una muestra graficada a su offset y a sus bytes en todos los grupos?
- ¿Qué cambia cuando el frame tiene más de un archivo lógico o cuando la profundidad es `TIME`?
- ¿Cómo se comporta la ficha reproducible en archivos de distintos productores?
- ¿Qué parte de la ficha es observación y qué parte es interpretación?

**Cómo se responde:** con el visor y con `dlisio` + lectura hexadecimal, usando los mismos casos.

## 4. Comparación de series y procedencia

- ¿Hay series completas que coinciden byte a byte entre grupos distintos, como `GR`, `CALI` y `TENS` en el archivo original?
- ¿La coincidencia se conserva al cambiar de pozo o de productor?
- ¿Los `SOURCE` apuntan a objetos distintos o al mismo objeto copiado?
- ¿Qué pasa cuando se altera un solo byte de la última fila?
- ¿Por qué dos archivos Volve (`..._2014-11-28_12.DLIS` y `..._7.DLIS`) tienen el mismo SHA-256? ¿Son la misma exportación, una copia o dos adquisiciones idénticas?

**Cómo se responde:** con la función **Buscar coincidencias** del visor y el script `docs/cotejar-series.py`; usar los archivos de Volve/Fallon como casos nuevos, no como verdad de campo.

## 5. Límites del lector

- ¿Qué archivos abre el visor Rust y cuáles solo abre `dlisio`?
- ¿Qué falla primero: tamaño, segmentos, cifrado, representación, multidimensionalidad o checksums?
- ¿Los errores de `dlisio` en los datos de prueba son fallos del lector o casos negativos intencionales?

**Cómo se responde:** comparando el inventario de `dlisio` con una prueba del visor y clasificando cada error. No confundir “no lo abre” con “el archivo está malo”.

## 6. Casos negativos y controlados

- `dlisio-pruebas/` contiene archivos rotos a propósito: sirven para probar rechazos, no para interpretar geología.
- El USIT de Utah FORGE 16A se conserva con el CRC del ZIP, pero `dlisio` lo ve truncado: es un caso real de archivo incompleto.
- El archivo original tiene 309.990 checksums que no coinciden: hay que decidir si es un límite del lector o una característica del productor antes de “corregir” nada.

## 7. Lo que este corpus todavía no permite

- No hay una verdad de campo (“este canal es GR”, “este valor es un hueco”) para todos los pozos.
- No hay suficientes pozos etiquetados para entrenar un modelo supervisado que generalice.
- No se puede afirmar que una serie es copia de otra solo porque los bytes coincidan.
- No se puede comparar todavía con GeophysX en igualdad de condiciones: falta ejecutar la misma tarea en esa herramienta.

## 8. Regla de trabajo

Para cada hallazgo, escribir:

1. **Pregunta.**
2. **Observación** (archivo, offset, bytes, fila, hash).
3. **Inferencia** (qué se deduce y con qué alcance).
4. **Pendiente** (qué falta para convertirlo en conclusión).
5. **Evidencia** (ID de REA, salida de `dlisio`, prueba Rust o lectura directa).

Esa separación es la que hace que el corpus sirva para una investigación y no solo para acumular archivos.
