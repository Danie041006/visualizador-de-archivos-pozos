# Glosario de bolsillo

Términos que aparecen en el visor, la bitácora y el laboratorio. No es un diccionario completo: es el vocabulario mínimo para leer el caso de GR sin perder el hilo.

## Pozo y registro

| Término | Qué significa aquí |
| --- | --- |
| **Pozo** | Perforación en el subsuelo. La sonda puede recorrerlo y medir propiedades del entorno. |
| **Registro / log** | Serie de mediciones organizadas por profundidad o tiempo. «Registro de pozo» también designa el archivo que las contiene. |
| **Curva / canal** | Una propiedad medida, por ejemplo `GR` o `SP`, con su unidad y su escala. En DLIS se declara como `CHANNEL`. |
| **Muestra** | Un valor de una curva en una fila y una profundidad. |
| **Pista / track** | Columna del gráfico. La profundidad suele ir en el eje vertical, hacia abajo. |
| **Profundidad medida (MD)** | Distancia recorrida a lo largo del pozo desde una referencia. No es lo mismo que la profundidad vertical si el pozo está desviado. |
| **TVD** | Profundidad vertical verdadera: distancia vertical entre dos puntos. |
| **Mnemónico** | Nombre corto de una curva, como `GR`, `CALI` o `RHOB`. Dos archivos pueden usar el mismo mnemónico para cosas distintas. |
| **GR** | Registro de rayos gamma naturales. Es sensible a fuentes como potasio-40, uranio y torio; ayuda a correlacionar y a reconocer tendencias, pero no identifica una roca por sí solo. |
| **gAPI** | Unidad de la escala gamma de la industria. La calibración se define con un pozo patrón; no es una unidad física de energía. |
| **Espectrometría gamma** | Medición separada por ventanas de energía, usada para estimar potasio, uranio y torio. No es lo mismo que un GR total. |
| **Arcilla / shale** | Material de grano fino y baja permeabilidad. Un GR alto puede acompañarla, pero también aparecer por otros minerales, sales o condiciones del pozo. |
| **Centinela / valor de relleno** | Número que un productor usa para indicar ausencia o un caso especial, por ejemplo `-999.25`. Hay que documentarlo; no se debe asumir universalmente. |
| **NaN** | «Not a Number», resultado especial de IEEE 754. No es lo mismo que un centinela. |

## Densidad y neutrón

| Término | Qué significa aquí |
| --- | --- |
| **`RHOB`** | Densidad volumétrica de la formación, incluidos los fluidos de los poros. Se expresa en `g/cm3` o `g/cm³`. |
| **`NPHI`** | Respuesta del neutrón como porosidad aparente. Depende de la matriz y de los fluidos; no es una porosidad universal. |
| **`%LS` / `LS`** | Unidades de porosidad en matriz caliza (*limestone*). En este corpus, el valor guardado ya está en porcentaje. |
| **`v/v` / `ft3/ft3`** | Fracción de volumen. El visor multiplica por 100 para el eje del cruce y conserva la unidad original en la ficha. |
| **Crossover** | Separación entre las respuestas de densidad y neutrón. Puede orientar a gas, pero también aparece por litología, arcilla o condiciones del pozo. |
| **Matriz** | Parte sólida de la roca, sin poros. La línea de matriz de un cruce depende de la litología y del fluido elegidos. |
| **`ρma` / `ρf`** | Densidades de matriz y fluido usadas para calcular `φD`. Son parámetros del usuario; el DLIS no las declara necesariamente. |
| **`φD`** | Porosidad de densidad: `(ρma − RHOB)/(ρma − ρf)`. Es un cálculo, no una lectura guardada. |
| **Línea de matriz** | Recta `φD = φN` entre el punto de matriz (`ρma`, 0 %) y el de fluido (`ρf`, 100 %). Es una referencia condicionada a los parámetros. |
| **Zona de separación** | Región donde `NPHI < φD`. Puede orientar a gas, pero no lo prueba. |
| **Pasaporte de cálculo** | Registro con fórmula, parámetros, lectura original, bytes, offsets y resultado. Se puede recalcular y cotejar contra el DLIS. |

## Vsh (índice de arcilla lineal)

| Término | Qué significa aquí |
| --- | --- |
| **`Vsh` lineal** | Índice `(GR − GRmin) / (GRmax − GRmin)`. Es un cálculo relativo condicionado a tus referencias; no identifica el mineral de arcilla. |
| **`GRmin` / `GRmax`** | Referencias limpia y arcillosa en `gAPI` elegidas por el usuario. El DLIS no las declara ni hay valores ocultos por defecto. |
| **Recorte explícito (`0–1`)** | Opción desactivada por defecto: conserva resultados `< 0` o `> 1` para no ocultar extremos; si se activa, queda registrada en el pasaporte. |

## Cálculo, exportación y escalas

| Término | Qué significa aquí |
| --- | --- |
| **Ficha o pasaporte versionado** | Texto que declara `Versión: 1`. Las versiones anteriores sin esa línea se aceptan; una versión desconocida se rechaza. |
| **CSV de cálculo** | Archivo de texto con una fila por muestra, parámetros, fórmula, bytes, offsets y resultados. Vsh y φD tienen esquemas propios. |
| **Cotejo por lote** | Revisión de varias fichas, pasaportes o CSV contra el mismo DLIS, con un informe de aceptadas y rechazadas. |
| **Escala logarítmica** | Eje horizontal donde la misma distancia representa el mismo factor, no la misma suma. Los valores no positivos no se dibujan. |
| **Escala invertida** | Eje horizontal con el mínimo a la derecha y el máximo a la izquierda. Cambia la posición, no el valor ni sus bytes. |

## Archivo y metadatos

| Término | Qué significa aquí |
| --- | --- |
| **DLIS** | Digital Log Interchange Standard. Formato binario de la industria para registros de pozo. |
| **RP66 v1** | Especificación que define DLIS. Los capítulos 2 y 3 describen el envoltorio físico y la sintaxis lógica. |
| **SUL** | Storage Unit Label: los primeros 80 bytes del archivo, con versión y estructura. |
| **Registro visible (VR)** | Bloque físico con longitud y versión, que contiene uno o más segmentos lógicos. |
| **Segmento lógico (LRS)** | Unidad con cabecera, cuerpo y tráiler opcional. Puede haber checksum, longitud final o relleno. |
| **EFLR** | Registro lógico con formato explícito: contiene metadatos organizados como objetos y atributos. |
| **IFLR** | Registro lógico con formato indirecto: su interpretación depende de los metadatos que lo preceden. `FDATA` es un tipo de IFLR. |
| **Archivo lógico** | Conjunto coherente de metadatos y datos dentro del archivo físico. Un DLIS puede contener varios. |
| **FRAME** | Grupo que declara qué canales se registran juntos y en qué orden. |
| **CHANNEL** | Definición de un canal: nombre, unidad, tipo de representación y dimensión. |
| **ORIGIN** | Referencia que distingue objetos y adquisiciones dentro de un archivo lógico. Ayuda a no confundir dos curvas con el mismo nombre. |
| **FDATA** | Registro que contiene las filas de un `FRAME`. |
| **Checksum** | Suma de control de 16 bits descrita en el apéndice E de RP66. Detecta ciertas diferencias; no reemplaza una firma ni prueba el origen. |
| **SHA-256** | Huella criptográfica de una secuencia de bytes. Identifica el archivo observado, pero no certifica quién lo produjo. |
| **Procedencia** | Información sobre quién, cuándo y con qué herramienta se generó un dato. No se deduce solo del formato. |

## Bits y Rust

| Término | Qué significa aquí |
| --- | --- |
| **Bit** | Valor `0` o `1`. |
| **Byte** | Ocho bits. El archivo se recorre como una secuencia de bytes. |
| **Hexadecimal** | Base 16. Cada dígito hexadecimal representa cuatro bits; dos dígitos representan un byte. `0x` indica hexadecimal. |
| **Offset** | Posición contada en bytes desde el inicio del archivo. El primer byte está en `0`. |
| **Big-endian** | Orden en el que el byte más significativo se guarda primero. `FSINGL` en este DLIS usa big-endian. |
| **IEEE 754** | Estándar para representar números reales en binario. `FSINGL` es precisión simple (32 bits); `FDOUBL`, doble (64 bits). |
| **FSINGL / FDOUBL / SNORM** | Códigos de representación de RP66 para flotante simple, flotante doble y entero con signo de 16 bits. |
| **Slice** | Referencia a un tramo de una colección, por ejemplo `&[u8]`. En Rust no copia el archivo entero. |
| **Ownership** | Reglas de Rust que deciden quién posee un valor y cuándo se libera. El lector posee los bytes; la interfaz recibe datos ya interpretados. |
| **`Result`** | Tipo de Rust para una operación que puede fallar. El error se propaga con `?` en vez de ignorarlo. |
| **`Option`** | Tipo que representa «hay un valor» o «no hay valor». Se usa para unidades o descripciones ausentes. |
| **`struct` / `enum`** | Agrupación de datos con nombre y tipo. `Sample` es una estructura; `Value` es una enumeración de posibles valores. |
| **`trait`** | Contrato de comportamiento. `OpenLog` permite que la aplicación consulte un lector sin depender de sus detalles internos. |

## Cómo seguir

1. Lee el [Laboratorio 01](laboratorio-01.md) con el visor abierto.
2. Repite la [bitácora](evidencia-dlis.md) con la fila 326 y una vecina.
3. Consulta el [plan de investigación](investigacion.md) para convertir una observación en una pregunta verificable.
4. Usa el [libro de Rust](https://doc.rust-lang.org/book/) y la [especificación RP66 v1](https://energistics.org/sites/default/files/RP66/V1/Toc/main.html) como referencias, no como lectura lineal.
