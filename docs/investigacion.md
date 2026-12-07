# Investigación del semillero: trazabilidad de registros

## Pregunta de proyecto

**¿Una interfaz que liga una muestra de un DLIS con sus bytes, metadatos y regla de visualización ayuda a verificar anomalías con menos errores y en menos tiempo?**

Presentación corta: *«Veo una discontinuidad en una curva. Hago clic. El visor enseña el valor original, dónde está, qué metadatos permiten leerlo y por qué se marcó. Otra persona puede comprobarlo con el mismo archivo.»*

El prototipo permite seleccionar una muestra, distinguir su interpretación y copiar una ficha con el mapa de toda la fila. La [bitácora](evidencia-dlis.md#de-una-curva-a-toda-la-fila) documenta dos tipos de caso para la evaluación: todas las mediciones de la fila coinciden en `−999,25`, o solo coincide una parte.

## Comparación inicial según la documentación pública

| Herramienta | Qué tomar como referencia | Qué comprobar en una comparación práctica |
| --- | --- | --- |
| [GeophysX](https://www.geophysx.net/docs/well-log-plots) | Visor en navegador con DLIS/LIS/LAS/WITSML, pistas, procesamiento y exportación. El producto declara procesamiento local. Es el candidato más cercano al nombre mencionado; confirma si era este. | Abrir un archivo público, localizar la muestra, registrar qué pasos permiten recuperar tipo, unidades, offset y bytes, y cómo explica la exclusión de un valor. |
| [wellplot](https://github.com/cschrupp/wellplot) | Proyecto abierto en Python (Apache-2.0) para diseños de registros, normalización y salidas estáticas e interactivas, con adaptador DLIS. | Medir el flujo para graficar y explicar calidad de datos sin confundir normalización con procedencia de cada muestra. |
| [dlisio](https://github.com/equinor/dlisio) | Lector abierto de Equinor para DLIS v1/LIS79. Buen contraste independiente de valores y metadatos. | Combinarlo con un lector hexadecimal como referencia reproducible del trabajo manual. |
| [OpendTect](https://github.com/OpendTect/OpendTect) | Plataforma abierta GPL de interpretación sísmica con un alcance mayor. | Usarlo como contexto de trabajo geofísico. La comparación principal debe emplear herramientas que resuelvan la tarea de inspeccionar el mismo DLIS. |

Esta revisión confirma capacidades documentadas. Para afirmar que una alternativa carece de una función hay que probar su flujo, revisar documentación o código publicado y consignar versión y alcance. Que un visor sea gratuito o procese datos localmente tampoco establece por sí solo su licencia.

### Tarea para medir el aporte: series iguales con procedencia distinta

La [guía de GeophysX](https://geophysx.net/docs/depth-matching-well-logs) documenta superponer pasadas y alinearlas por puntos de referencia o desplazar su índice. [`dlisio`](https://dlisio.readthedocs.io/en/stable/dlis/curves.html) expone el eje, los arrays y el `SOURCE`, con los que se puede programar un cotejo. Esta revisión se limita a esas prestaciones públicas.

La [prueba del semillero](evidencia-dlis.md#series-iguales-con-fuentes-declaradas-distintas) plantea una tarea concreta: partiendo de `COMCEN.008 / GR`, hallar todas las coincidencias exactas, indicar cuántas filas coinciden y recuperar los offsets de ambos valores en la fila 326 y sus referencias `SOURCE`. El visor reúne la búsqueda, las dos muestras y la navegación a la ficha en la misma ventana. El [cotejo de referencia](cotejar-series.py) usa `dlisio` 1.0.5 y lectura de bytes para obtener los mismos datos por terminal.

**Prueba técnica en Linux ARM64.** Se repitió la búsqueda para `GR`, `CALI` y `TENS` en el original y en la [copia de control](evidencia-dlis.md#control-un-byte-en-la-última-fila): seis consultas por método. Ambos encontraron una coincidencia por curva en el original. En la copia, ambos descartaron `GR` y conservaron las coincidencias de `CALI` y `TENS`. No se observaron coincidencias omitidas ni incorrectas en esos casos. La comparación práctica con GeophysX sigue pendiente.

**Piloto con personas.** Prepara las dos herramientas con la misma versión del caso, sin mostrar la solución. Alterna qué método usa primero cada persona y reparte las curvas y la copia de control. Cronometra desde que recibe el enunciado hasta que entrega su respuesta. Registra errores de coincidencia, fila, offset y `SOURCE`; pide explicar qué se sabe de la procedencia a partir de las dos referencias. Así se puede medir si reunir los datos en la ventana facilita verificarlos.

## Qué estudiar, en orden

| Bloque | Qué aprender / investigar | Evidencia de aprendizaje |
| --- | --- | --- |
| 1. Fundamentos de pozo | Sonda, profundidad medida y vertical, unidades, forma de una pista, GR total frente a espectral. | Explicar los ejes de la gráfica y qué puede significar una variación de GR. |
| 2. Binario y Rust | Bits, hex, offset, orden de bytes, IEEE 754; slices, `Result`, ownership, `struct`, `enum` y `trait`. | Reproducir la fila 326 desde sus bytes y explicar la diferencia entre el índice de fila y el offset. |
| 3. Formato y procedencia | RP66 v1: capítulo 2 (físico), 3 (sintaxis), 5 (canales y grupos), apéndices B y E (tipos y checksum). Estudiar `ORIGIN`, `TOOL` y `PARAMETER` en un segundo archivo. | Elaborar el esquema de una fila y vincular una captura o lectura a archivo, lógico, grupo, canal y código. |
| 4. Calidad de datos | Valores centinela, NaN, muestras duplicadas, dirección del eje, cortes, unidades y discrepancias de integridad. | Proponer una regla de revisión con ámbito y contraejemplos, conservar la observación original y poder revertir la vista. |
| 5. Evaluación de uso | Tareas pequeñas con personas, tiempos, errores y explicación propia. | Comparar el flujo de visor con una referencia usando los mismos archivos y criterios. |

## Experimento propuesto

**Primer piloto preparado:** [verificar el potasio de IODP](experimentos/piloto-th-k.md). Ya están el enunciado, las dos filas comparables, el cuaderno independiente, la clave y la plantilla de recogida. Los materiales se probaron técnicamente; la medición con participantes está pendiente.

1. **Corpus:** conserva el caso suministrado como prueba local; añade unos pocos DLIS de procedencia conocida y anota su licencia. [Volve (Equinor)](https://www.equinor.com/energy/volve-data-sharing) y [NLOG](https://www.nlog.nl/en/boreholes) son catálogos para buscar casos; confirma registro, formato y términos antes de elegir un archivo.
2. **Tarea:** darle a una persona un grupo, canal y fila; pedir valor, unidad, offset, bytes y motivo de la marca. Pídele además que compruebe qué otras variables repiten el valor en esa fila. Compara el visor con `dlisio` más inspección hexadecimal usando los mismos casos.
3. **Medición:** empezar con un piloto de pocos participantes y alternar el orden de las herramientas. Registra tiempo por tarea, respuestas correctas sobre evidencia, confusiones entre dato y decisión y cuántas tareas quedan sin completar. Reporta resultados como piloto, con versión de software y tamaño de muestra.
4. **Reproducción:** entregar la ficha y el DLIS a una segunda persona. Comparar el cotejo manual con **Verificar ficha** usando una ficha correcta, otra con un byte distinto y otra que apunta a una muestra diferente con los mismos bytes. Registrar tiempo, fichas válidas rechazadas y fichas incorrectas aceptadas.

## Método para cada hallazgo

1. Escribe la pregunta y qué observación la respondería.
2. Examina la copia local con **REA** cuando la afirmación dependa del artefacto; conserva el ID, la huella y el alcance.
3. Comprueba la interpretación con RP66 y una lectura o implementación independiente.
4. Registra por separado **qué viste**, **qué dedujiste** y **qué falta probar**. Si cambia el lector, repite el caso de aceptación.

La ventaja que se quiere demostrar es **agilidad para verificar y enseñar la procedencia de una muestra**. La amplitud de formatos, la calidad de interpretación geológica y el rendimiento a gran escala se evalúan aparte.
