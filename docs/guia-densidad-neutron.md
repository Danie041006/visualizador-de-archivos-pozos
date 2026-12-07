# Guía para entender el cruce densidad–neutrón

Esta guía explica el cruce **RHOB–NPHI** del visor para alguien que no es geólogo ni ingeniero petrolero. La idea no es convertirte en petrofísico: es que puedas leer los ejes, reconocer las unidades y distinguir lo que el archivo guarda de lo que tú interpretas.

La regla del proyecto sigue siendo: **primero el dato, después la interpretación, y siempre separados**.

## 1. La idea en una frase

La **densidad** y el **neutrón** son dos mediciones distintas de la misma roca. Al cruzarlas, la forma de la nube y la separación entre ambas pueden orientar sobre porosidad, litología o gas. Ninguna de las dos, por separado, cuenta toda la historia.

## 2. Qué mide cada curva

| Curva | Qué representa | Unidad típica |
| --- | --- | --- |
| `RHOB` | Densidad volumétrica de la formación, incluidos los fluidos de los poros. | `g/cm3` o `g/cm³` |
| `NPHI` | Respuesta del neutrón, expresada como porosidad aparente. Es sensible al hidrógeno de los fluidos. | `%LS`, `LS`, `v/v`, `ft3/ft3` |

`%LS` significa **unidades de porosidad en matriz caliza** (*limestone*). No es una fracción universal: depende de la matriz con la que se calibró. En este archivo, `NPHI` viene en `%LS` y los valores ya están en porcentaje: **12,07 significa 12,07 %**, no 0,1207.

Si un archivo declara `NPHI` en `v/v` o `ft3/ft3`, el valor guardado es una fracción. El visor lo multiplica por 100 para el eje del cruce y lo dice en el panel. La pista y la ficha conservan la unidad original.

## 3. Por qué se cruzan

La presentación clásica pone **RHOB en el eje horizontal** y **NPHI en el vertical, con la porosidad aumentando hacia abajo**. El visor respeta esa convención y lo indica con «eje invertido».

Cuando el gas ocupa parte de los poros:

- la densidad del conjunto baja, porque el gas es menos denso que el agua;
- la respuesta del neutrón también baja, porque el gas tiene menos hidrógeno por volumen que el agua.

Eso puede producir una **separación** o *crossover* entre las dos curvas. Pero el mismo efecto puede aparecer por:

- cambios de litología o de matriz;
- arcilla y minerales con hidrógeno;
- diámetro del pozo, revoque o derrumbe;
- correcciones de herramienta o calibración;
- valores negativos o fuera de rango.

Por eso el visor **no sombrea automáticamente una zona de gas** ni clasifica la roca. Puedes activar una **zona de separación** —la región donde `NPHI < φD`— y una **línea de matriz**, pero son referencias condicionadas a los parámetros que elijas, no una identificación de gas. La interpretación necesita el contexto del pozo.

## 4. Cómo usarlo en el visor

1. Abre `archivos_dlis/1API_0001__PR_1API_0001__PR.dlis`.
2. Pulsa **Caso densidad–neutrón**. El visor abre `COMCEN.010 / lógico 9` con `RHOB` y `NPHI` en la fila 1 y el cruce.
3. En la fila 1, el panel muestra:
   - `RHOB` **2,482999802 g/cm³** (`40 1E E9 78` en `0x11A4A26`);
   - `NPHI` **12,069999695 %LS** (`41 41 1E B8` en `0x11A4A2E`).
4. Escribe `307` y pulsa **Ir a fila**. Verás `RHOB` **2,501999855 g/cm³** y `NPHI` **3,190000057 %LS**.
5. Copia **Ficha de RHOB** o **Ficha de NPHI** y pégala en **Verificar ficha**. Cada ficha se coteja por separado.
6. Pulsa **Abrir fila en las pistas** para ver ambas curvas en el tramo. El botón **Densidad–neutrón** vuelve a abrir el cruce.

![Cruce densidad–neutrón de COMCEN.010 con la fila 307, la línea de matriz y la zona de separación](captura-phi-d.png)

## 5. Calcular φD con parámetros explícitos

La **porosidad de densidad** `φD` es una cuenta, no una lectura del DLIS:

`φD = (ρma − RHOB) / (ρma − ρf)`

- `ρma` es la densidad de la **matriz** (la parte sólida de la roca).
- `ρf` es la densidad del **fluido** de los poros.
- `RHOB` es la densidad medida que ya viste en el eje horizontal.

Ninguno de esos dos parámetros viene garantizado en el DLIS. Son una **decisión tuya** y el visor la muestra. Los presets son solo puntos de partida:

| Preset | `ρma` | `ρf` |
| --- | --- | --- |
| Caliza | 2,71 g/cm³ | 1,00 g/cm³ |
| Arenisca | 2,65 g/cm³ | 1,00 g/cm³ |
| Dolomía | 2,87 g/cm³ | 1,00 g/cm³ |

Puedes cambiarlos con los campos `ρma` y `ρf`. Si eliges una matriz igual o menor que el fluido, el cálculo se detiene y explica el error. El resultado **no se recorta**: si queda fuera de 0–1 v/v, se conserva y se marca.

### La línea de matriz y la zona de separación

- **Línea de matriz** (`φD = φN`): une el punto de matriz (`ρma`, 0 %) con el punto de fluido (`ρf`, 100 %). Solo tiene sentido con los parámetros elegidos.
- **Zona de separación**: sombrea donde `NPHI < φD`. Es la zona clásica del *crossover*, pero también puede aparecer por litología, arcilla o calidad. **No prueba gas.**

### El pasaporte de cálculo

En la fila 307, con caliza y fluido de 1,00 g/cm³, el visor muestra:

`φD = 0,121638 v/v · 12,164 %`

El número completo que guarda el pasaporte es `0.12163751167163513`; la pantalla lo redondea. Pulsa **Copiar pasaporte φD** y pégalo en **Verificar ficha**. El visor:

1. comprueba el SHA-256 del DLIS;
2. localiza el grupo, la curva y la fila;
3. coteja los bytes y el offset de `RHOB`;
4. recalcula `φD` con los parámetros del pasaporte;
5. acepta el pasaporte solo si el resultado coincide.

Si cambias un parámetro, el resultado o un byte, el cotejo falla con un motivo concreto. El pasaporte no certifica la litología ni la calidad del archivo: certifica que **esa lectura y esa cuenta** coinciden con el archivo abierto.

## 6. Qué muestra el archivo y qué se omitió de la gráfica

`COMCEN.010` tiene **585 filas** entre **3.954,067 y 4.043,068 m**. El cruce dibuja **553 filas**. Las **32 filas restantes** tienen `RHOB = 0`, un valor que no es una densidad física; se conservan en las pistas y en sus fichas, pero no se usan para la escala del cruce. En la fila 585, por ejemplo, el archivo guarda `RHOB = 0` y `NPHI = −1,43 %LS`.

Para que la nube se lea, la gráfica usa un rango visible de **1,0–3,5 g/cm³** y **−15–100 %**. Es una regla de vista, no una corrección: las filas fuera de ese rango se cuentan y se pueden consultar en las pistas.

### Exportar φD

En el cruce, elige las densidades de matriz y fluido y pulsa **Exportar φD a CSV**. El archivo guarda las **585 filas** de `COMCEN.010`, incluidas las 32 con `RHOB = 0`. Esas 32 filas muestran el cero, sus bytes y el estado `rhob_no_positiva`; la casilla `phi_d_v_v` queda vacía. Para valores positivos de `RHOB`, los resultados que caen fuera de 0–1 se guardan sin recortar y con su estado.

El CSV utiliza el esquema `visor-dlis-phi-d-1` y conserva los parámetros, el SHA‑256, los bytes e intervalos de la densidad y del eje y el `SOURCE` declarado, cuando existe. El [cotejo por lote](guia-vsh.md#6-cotejar-varios-archivos-por-lote) verifica una exportación de φD sola o junto con otras fichas y curvas del mismo DLIS.

En el cruce también puedes pulsar **Guardar en historial** antes de cambiar `ρma` o `ρf`. El historial conserva el cálculo anterior y **Restaurar** devuelve esas densidades; se mantiene mientras la ventana del cruce siga abierta.

Para comparar versiones, selecciona la fila 307 y pulsa **Guardar configuración φD**. Guarda caliza (`2,71` y `1,00`) con un nombre y añade una versión con arenisca (`2,65` y `1,00`). **Curvas derivadas** mostrará **0,121638** y **0,089697 v/v** junto a la misma lectura de `RHOB`. El gestor conserva estas configuraciones mientras el archivo siga abierto. La [guía de curvas derivadas](guia-curvas-derivadas.md) explica cómo copiar ese texto, volver a cargarlo en otra sesión del mismo DLIS y qué se valida al importar.

## 7. Lo que el archivo permite y lo que no

**Permite:**

- Ver `RHOB` y `NPHI` en la misma fila, con su unidad y sus bytes.
- Observar la separación entre las dos respuestas a distintas profundidades.
- Volver de un punto a la fila, al offset y a la ficha verificable.
- Ver los valores negativos o fuera de rango sin recortarlos.
- Calcular `φD` con parámetros explícitos y verificar el pasaporte contra el archivo.

**No permite, sin más datos:**

- Decir “hay gas” solo porque las curvas se crucen.
- Calcular una porosidad **efectiva** sin matriz, fluido y correcciones: `φD` es una porosidad de densidad, no la porosidad efectiva.
- Reemplazar un informe de adquisición o una interpretación petrofísica.
- Comparar entre pozos sin calibrar las herramientas y las unidades.
- Convertir `%LS` a una fracción universal: `%LS` depende de la matriz caliza.

## 8. Glosario mínimo

- **Densidad volumétrica (`RHOB`):** masa por unidad de volumen de la roca y sus fluidos.
- **Neutrón (`NPHI`):** respuesta a la cantidad de hidrógeno; se expresa como porosidad aparente.
- **`%LS`:** porcentaje en unidades de caliza (*limestone*).
- **`v/v` / `ft3/ft3`:** fracción de volumen; 0,12 = 12 %.
- **Crossover:** separación entre las respuestas de densidad y neutrón.
- **Matriz:** parte sólida de la roca, sin poros.
- **`ρma` / `ρf`:** densidades de matriz y fluido elegidas para el cálculo; no son lecturas del DLIS.
- **`φD`:** porosidad calculada a partir de la densidad, la matriz y el fluido.
- **Gas:** fluido de baja densidad y bajo contenido de hidrógeno por volumen; puede producir crossover, pero no es la única causa.
- **Pasaporte de cálculo:** texto con fórmula, parámetros, lectura original y resultado que se puede cotejar contra el archivo.
- **QC:** control de calidad; aquí, una marca con fila, valor, unidad y bytes.

## 9. Plan de estudio en tres sesiones

### Sesión 1 — Reconocer

- Lee las secciones 1–3.
- Abre el caso y localiza `RHOB` y `NPHI`.
- Anota la unidad de cada una y el valor de la fila 1.
- Pregunta: ¿por qué `NPHI` no se multiplica por 100 en este archivo?

### Sesión 2 — Comparar

- Recorre las filas 300–320 y observa dónde se separan las curvas.
- Haz clic en un punto del cruce y revisa sus dos fichas.
- Busca una fila con `RHOB = 0` y explica por qué no se dibuja.
- Activa **Línea de matriz** y **Zona de separación**. Cambia `ρma` de 2,71 a 2,65 y mira cómo se mueve la línea. Pregunta: ¿la zona cambia porque cambió la roca o porque cambiaste tu supuesto?
- Pregunta: ¿qué otra medición pedirías para distinguir gas de arcilla?

### Sesión 3 — Interpretar con cuidado

- Lee el capítulo 4 del manual que compartiste, en la parte de densidad y neutrón.
- Escribe tres columnas: **observado**, **inferido**, **desconocido**.
- Calcula `φD` para la fila 307 con 2,71 y 1,00. Copia el pasaporte y verifícalo. Luego cambia `ρma` a 2,72 y explica por qué el pasaporte anterior ya no coincide.
- Formula una hipótesis y anota qué dato adicional la confirmaría o la refutaría.
- Pregunta: ¿qué diferencia hay entre “las curvas se cruzan” y “la roca contiene gas”?

## 10. Fuentes para seguir investigando

- Capítulo 4 del manual de perfiles que compartiste (densidad, neutrón y porosidad).
- [Glosario del proyecto](glosario.md) para los términos de archivo y metadatos.
- [Canales petrofísicos del corpus](canales-petrofisicos.md) para ver qué curvas existen realmente.
- [Plan de petrofísica](plan-petrofisica.md) para el estado actual y las fases pendientes: gestor de curvas y persistencia del historial.

## 11. La idea que deberías llevarte

El cruce **no sabe** si hay gas. Te muestra dos respuestas medidas, su separación y su profundidad. La interpretación empieza cuando añades litología, arcilla, diámetro del pozo, fluidos y correcciones. El visor te ayuda a no perder de vista el dato: cada punto tiene una fila, unos bytes y una unidad declarada. Y si calculas `φD`, el pasaporte te obliga a decir con qué matriz, con qué fluido y desde qué lectura lo hiciste.
