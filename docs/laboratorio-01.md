# Laboratorio 01: de un pozo a cuatro bytes

**Meta:** poder explicar por qué la fila 326 queda marcada, comprobar el número por tu cuenta y ubicar en qué parte del código ocurre cada paso.

## 1. ¿Qué es un registro de pozo?

Un pozo es una perforación en el subsuelo. Una sonda puede recorrerla registrando señales que cambian con la profundidad. Al dibujar una de esas señales como una línea obtenemos una **curva** o *log*. Cada **muestra** de la curva es un valor asociado a una posición. Algunas mediciones se toman con una sonda bajada por cable y otras mientras se perfora; el caso de la fila 326 por sí solo no identifica cómo se adquirió.

- **Profundidad medida (MD):** distancia recorrida a lo largo del pozo desde un punto de referencia. Si el pozo se desvía, esa distancia puede diferir de la **profundidad vertical verdadera (TVD)**. Pregunta siempre desde qué referencia se midió.
- **Pista:** columna del gráfico. Arriba están las menores profundidades, abajo las mayores. Izquierda y derecha representan valores menores y mayores de la curva.
- **Canal:** qué se registró y en qué unidad. Por ejemplo, `GR` en `gAPI`, `SP` en `mV`, `CALI` en pulgadas. Los nombres cortos se llaman **mnemónicos**; los metadatos ayudan a distinguir nombres iguales.

Para empezar: [Perfilaje de pozos (CONICET)](https://ihlla.conicet.gov.ar/perfilaje-de-pozos/) y [Bore Lab (Andy McDonald)](https://www.andymcdonald.scot/labs/bore-lab/). En el simulador, sigue una sola curva mientras baja la profundidad y explica qué representa cada eje.

## 2. ¿Qué significa GR?

`GR` suele identificar el registro de **rayos gamma naturales**. La sonda detecta radiación asociada, entre otras fuentes, al potasio-40 y a las cadenas de desintegración del uranio y del torio. `gAPI` indica la escala calibrada de la industria; un valor de GR total por sí solo no da las concentraciones de esos elementos.

En algunos contextos, una subida de GR ayuda a reconocer intervalos con más arcilla o a correlacionar capas. Hay otras fuentes de GR alto y la respuesta depende del pozo y de la herramienta. Una curva sola no identifica con certeza la roca, y mucho menos la presencia de petróleo. La [introducción de la EPA a gamma natural y espectral](https://www.epa.gov/environmental-geophysics/natural-gamma-and-spectral-gamma-borehole-logging) explica la medición y sus límites.

**En nuestro caso:** `29,0`, `−999,25`, `28,9 gAPI` son tres valores consecutivos. El central es llamativo y el mismo número aparece en otras posiciones. Eso motiva la hipótesis **posible hueco**. Habría que contrastarla con documentación del proveedor, otras curvas y el contexto de la adquisición para atribuirle un significado físico. El visor conserva el dato observado.

## 3. ¿Qué significa que un archivo sea binario?

Un **bit** puede ser `0` o `1`. Ocho bits forman un **byte**. Cada dígito hexadecimal representa cuatro bits; por eso `C4` es un solo byte (`1100 0100`). `0x` anuncia que el número siguiente está en hexadecimal. Un **offset** indica cuántos bytes se cuentan desde el inicio del archivo: el primero tiene offset `0`.

Los mismos bits se pueden interpretar de distintas maneras. El código de representación de RP66 indica cómo hacerlo. En este DLIS, `GR` declara `FSINGL`: cuatro bytes en orden **big-endian**, con el byte más significativo primero.

```text
Archivo:        C4       79       D0       00
Bits:           11000100 01111001 11010000 00000000
Campos FSINGL:  1 | 10001000 | 11110011101000000000000
                signo   exp.       fracción
```

Para este valor normalizado de IEEE 754:

1. Signo `1` → negativo.
2. Exponente almacenado `136`, menos el sesgo `127` → `9`.
3. Fracción almacenada `7.983.104`; `1 + 7.983.104 / 2²³ = 1,95166015625`.
4. `−1,95166015625 × 2⁹ = −999,25`.

La [tabla y el diagrama FSINGL de RP66](https://energistics.org/sites/default/files/RP66/V1/rp66v1_appb.html#FSINGL) también cubren cero, subnormales, infinito y NaN. No se aplica la fórmula de un número normalizado a esos casos.

## 4. ¿Cómo encuentra Rust esos cuatro bytes?

Un **DLIS físico** es el archivo que eliges. Adentro puede haber varios **archivos lógicos**. Un `FRAME` declara qué canales se registran juntos y en qué orden; un `CHANNEL` declara unidad, tipo y dimensión de un canal. Cada registro `FDATA` del perfil observado contiene la referencia al grupo, el número de fila grabado y sus valores. La unidad y el número de bytes se leen desde los metadatos.

En `COMCEN.008`, al comienzo de cada fila van `INDEX423` (profundidad, 8 bytes), `SP` (4 bytes) y luego `GR` (4 bytes). El inicio de fila es `0x10C379B`; `GR` comienza **12 bytes después**, en `0x10C37A7`. Buscar `C4 79 D0 00` por todo el archivo no identifica a `GR`: el mismo patrón aparece en distintos canales y filas. La [bitácora](evidencia-dlis.md) permite seguir la ruta completa.

Lee el código en este orden:

| Qué aprender | Dónde verlo |
| --- | --- |
| `u8`, `u16`, `f32`, `f64`, `&[u8]` | [`Numeric::read` en dlis.rs](../src/dlis.rs). Un *slice* presta un tramo de bytes sin copiar todo el archivo. |
| `Result`, `?` y `Option` | [`Cursor::take` y `Records::next` en rp66.rs](../src/rp66.rs). Un registro truncado es un error; llegar al final del archivo es un resultado esperado. |
| `struct`, `enum`, `impl` y ownership | [`model.rs`](../src/model.rs) y [`dlis.rs`](../src/dlis.rs). El lector posee la copia de bytes y presta el catálogo a la aplicación. |
| `trait` y separación de responsabilidades | [`OpenLog`](../src/model.rs) y [`Session`](../src/session.rs). La sesión consulta muestras; el lector sabe interpretar RP66. |
| `cargo`, dependencias y pruebas | [`Cargo.toml`](../Cargo.toml) y [`tests/archivo_real.rs`](../tests/archivo_real.rs). La prueba compara direcciones y bytes conocidos con la salida del lector. |

Fuente: [The Rust Programming Language](https://doc.rust-lang.org/book/). Lee primero «Common Programming Concepts», «Understanding Ownership» y «Error Handling». Deja los tipos más avanzados para cuando aparezcan en el código. El lector de este prototipo usa Rust seguro y verifica los límites de los campos antes de avanzar.

## 5. Tu primera práctica

1. Abre el archivo en el visor y anota profundidad, valor, offset y bytes de las filas **325, 326 y 327**. Activa y desactiva **Dibujar −999,25 en la escala**. ¿Qué cambió y qué datos permanecieron iguales?
2. En **Cómo se leyó**, suma en hexadecimal el inicio de fila más los 12 bytes que ocupan profundidad y `SP`. Explica por qué el resultado apunta justo a `GR`.
3. En el [Rust Playground](https://play.rust-lang.org/), escribe estos cuatro bytes como literales. Solo necesitas este ejemplo; el archivo original se queda local.

   ```rust
   fn main() {
       let bytes = [0xC4, 0x79, 0xD0, 0x00];
       println!("{}", f32::from_be_bytes(bytes));
   }
   ```

   Debe imprimir `-999.25`. Sustituye los bytes por `41 D0 CC CC` escritos como literales `0x41`, etc. ¿Por qué sale un valor cercano a `26,1`? Investiga qué significa que un flotante sea una aproximación.
4. Busca `COMCEN.011` y selecciona `GR` cerca de la misma profundidad. Explica cómo podrían coincidir profundidad y valor en dos grupos con columnas y offsets diferentes.

**Comprobación oral:** «¿Cómo sabes que esos cuatro bytes son GR y no otra columna que guarda el mismo número?». Si puedes responder usando `FRAME`, `CHANNEL`, tipo, orden y offset, ya tienes la base del proyecto.
