# Piloto: del potasio en la gráfica a sus bytes

**Pregunta:** ¿las personas recuperan la evidencia de una muestra de `HFK` con mayor exactitud o en menos tiempo usando el visor que usando un cuaderno preparado con `dlisio` y lectura hexadecimal? Este piloto compara dos flujos para una tarea de verificación. No exige interpretar rocas ni escribir un programa.

## Preparación para quien facilita

1. Usa `archivos_dlis/iodp-exp390-u1557d/390-U1557D_TripleCombo_011PUP.DLIS`, [IODP U1557D, CC0 1.0](https://doi.org/10.5281/zenodo.10558436). Huella: `32fee639a4ec0f7fb4edb0ab56f3aee023f71cf33791f1a2dc23e5aa7e8a3a3e`.
2. Abre el visor con `./abrir-visor`, carga ese archivo y elige **60B / lógico 1 → Th–K**. Prepara también el [cuaderno `leer-hfk.ipynb`](leer-hfk.ipynb) en Jupyter desde la carpeta del proyecto. En el entorno de Python del cuaderno, instala con `python -m pip install notebook dlisio==1.0.5` y abre con `jupyter notebook docs/experimentos/leer-hfk.ipynb`. Ejecuta **Preparación** antes de cronometrar.
3. Anota las versiones, el equipo y la experiencia previa de cada participante (por ejemplo, si ha usado Jupyter o registros de pozo). Usa códigos de participante, no nombres. Pide su acuerdo antes de iniciar y conserva solo las respuestas y tiempos.
4. Haz una práctica con la **fila 30** usando cada método. En el visor, escribe `30`, usa **Ir a fila** y lee los datos del panel debajo del cruce. En el cuaderno escribe `30` y ejecuta **Valor y unidad** y **Bytes y posición**. Deja ambas vistas en la fila de práctica para empezar.

## Enunciado para el participante

> En el grupo `60B / lógico 1`, localiza `HFK` en la **fila que te indique**. Anota: valor guardado (hasta nueve decimales), unidad declarada, cuatro bytes en orden y posición del primer byte. Escribe el valor de K en porcentaje (hasta seis decimales) y una frase sobre cómo se obtuvo. La posición empieza en cero al comienzo del archivo; aquí se expresa en hexadecimal (`0x…`).

Da el mismo enunciado en ambos métodos. Usa la **fila 208 (A)** y la **fila 609 (B)** una vez por persona, rotando por estas secuencias:

| Orden | Primera tarea | Segunda tarea |
| --- | --- | --- |
| 1 | Visor — A | Cuaderno — B |
| 2 | Cuaderno — A | Visor — B |
| 3 | Visor — B | Cuaderno — A |
| 4 | Cuaderno — B | Visor — A |

Cuenta desde que la persona recibe el número de fila hasta que entrega la respuesta. Usa **cinco minutos por intento**; si se detiene sin terminar, registra el tiempo y marca **incompleta**. No muestres la clave entre tareas. Después de ambas, pregunta qué campo le costó más encontrar.

## Registro y corrección

| Código | Orden | Método | Fila | Segundos | Completa | Campos correctos (0–5) | Dificultad observada |
| --- | --- | --- | --- | --- | --- | --- | --- |
| | | | | | | | |

Puntúa cada campo: **valor guardado**, **unidad**, **bytes**, **posición** y **porcentaje con explicación**. Acepta variantes de `m3/m3`, mayúsculas o minúsculas en hex y coma o punto decimal. Compara el valor guardado a nueve decimales y el porcentaje a seis. El quinto campo exige mencionar que el DLIS guarda una fracción y que se multiplica por 100.

**Clave para quien facilita** (cotejada con `dlisio` y el archivo en solo lectura):

| Fila | `HFK` guardado | Bytes | Posición | K en el gráfico |
| --- | --- | --- | --- | --- |
| 208 | `0,015075875 m3/m3` | `3C 77 00 CE` | `0x30AE50` | `1,507588 %` |
| 609 | `0,011338688 m3/m3` | `3C 39 C5 E8` | `0x84BE90` | `1,133869 %` |

Informa cuántas tareas resultaron correctas, parciales o incompletas por método y qué campos dieron problemas. Para quienes acertaron en ambos intentos, calcula la diferencia **segundos en cuaderno − segundos en visor** por persona y reporta su mediana. Describe los resultados para los participantes y el archivo elegidos.

**Control técnico antes de la sesión:** abre la fila 208 en el cruce y copia por separado las fichas de `HTHO` y `HFK`. **Verificar ficha** debe aceptar ambas. Cambia solo en el texto pegado `3C 77 00 CE` por `3C 77 00 CF`; la ficha de `HFK` debe ser rechazada.
