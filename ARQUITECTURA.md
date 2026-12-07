# Plano del visor DLIS

**Estado: arquitectura del primer prototipo de escritorio.** El alcance y las decisiones de investigación se amplían a partir de evidencia repetible.

El primer objetivo es que una persona pueda abrir un registro de pozo, elegir una curva, señalar una profundidad y comprobar en qué bytes se apoya el valor que ve en pantalla.

## 1. Tipo de aplicación

**Decisión: aplicación de escritorio local en Rust**, con `egui`/`eframe` para la ventana. El diálogo de apertura vive dentro de la aplicación (`egui-file-dialog`); así también funciona en escritorios que no ofrecen un selector del sistema, como puede ocurrir en WSL. El ejecutable se debe probar en el sistema operativo del docente antes de la presentación.

| Opción | Cuándo tiene sentido |
| --- | --- |
| Escritorio con `egui` | Este primer visor: un flujo de archivos locales, una gráfica y un inspector. Interfaz y lector en el mismo proyecto Rust. |
| Escritorio con Tauri | Si luego interesa construir la interfaz con HTML y CSS dentro de una ventana. El lector seguiría en Rust y habría que empaquetar y probar el WebView del sistema. |
| Aplicación web cliente-servidor | Si aparece una necesidad de acceso desde otras máquinas, usuarios compartidos o un catálogo central de archivos. Un navegador local también puede servir de interfaz; añade un servidor local al arranque. |

## 2. Capas y dependencias

La propuesta es un **monolito modular por capas**, con una frontera hexagonal alrededor de la lectura. Un solo programa se encarga del trabajo; las capas permiten estudiarlo por partes.

```text
Ventana de escritorio ──► Casos de uso ──► Contrato de lectura
                                                  ▲
                                                  │ implementa
Disco ── bytes en solo lectura ──► Lector DLIS/RP66 ┘
```

| Parte | Responsabilidad |
| --- | --- |
| **Presentación** | Abre el selector de archivos, dibuja las pistas, resume el perfil completo y muestra el valor y su evidencia. |
| **Aplicación** | Coordina abrir un archivo, consultar el mismo tramo en varias curvas y elegir la fila y la curva que muestra el inspector. |
| **Modelo** | Define archivo, grupo (`FRAME`), curva (`CHANNEL`), muestra y evidencia. Los identificadores usan el archivo lógico y la identidad RP66 del objeto para distinguir curvas con el mismo nombre. |
| **Lector DLIS/RP66** | Lee bytes, recorre registros, interpreta los metadatos e indexa las filas con su posición física. Cumple el contrato que usa la aplicación. |

**Por capas** indica quién hace cada trabajo. **Hexagonal** indica de quién depende: la ventana llama a los casos de uso y estos conocen el contrato de lectura. El lector real cumple ese contrato; en una prueba, lo puede cumplir un lector con datos conocidos. Al comenzar basta una frontera de lectura y un proyecto Cargo. **MVC** se puede aplicar al interior de la presentación si crece: estado de la pantalla, dibujo y manejo de eventos. **Cliente-servidor** decide cómo se comunican procesos; para esta primera versión las consultas son llamadas internas de Rust.

El contrato de lectura devuelve catálogo, muestras con evidencia y un recorrido de valores para graficar. A demanda, el adaptador DLIS presta el bloque desde `FRAMENO` hasta el último valor cuando es físicamente continuo. [`src/row.rs`](src/row.rs) compone el mapa si dispone del esquema completo y lo coteja con la muestra activa. Esta queda ligada a la huella, al grupo, a la curva y a la fila.

La prueba `tests/sesion_sintetica.rs` usa un lector falso para verificar la frontera: un archivo con otra huella y el mismo valor `−999,25` **no** hereda la marca de posible hueco del caso revisado. La prueba `tests/archivo_real.rs` usa el adaptador real y compara offsets y bytes contra el archivo original.

| Archivo | Cómo leerlo |
| --- | --- |
| [`src/main.rs`](src/main.rs) y [`src/desktop/`](src/desktop/) | Entrada de la aplicación, selector de archivo, dibujo e inspector. |
| [`src/session.rs`](src/session.rs) | Apertura de sesión, selección, tramo de 33 filas y localización del caso de estudio. Aquí vive la hipótesis de hueco. |
| [`src/model.rs`](src/model.rs) | `OpenLog` es el puerto. Define catálogo, muestra y evidencia que intercambian el lector y la aplicación. |
| [`src/rp66.rs`](src/rp66.rs) y [`src/dlis.rs`](src/dlis.rs) | Adaptador: registros físicos, metadatos, decodificación y offsets. |
| [`src/verification.rs`](src/verification.rs) | Lee el texto de una ficha o de un pasaporte (`φD` o `Vsh`) y consulta el mismo puerto para cotejar huella, muestra, bytes y, en los pasaportes, el resultado recalculado. |
| [`src/petrophysics.rs`](src/petrophysics.rs) | Parámetros explícitos de `φD` y `Vsh`, validación física y fórmulas únicas que usan la interfaz y el cotejo. |
| [`src/comparison.rs`](src/comparison.rs) | Busca series completas con los mismos bytes de eje y valor. Conserva la posición de cada muestra para compararlas en el inspector. |
| [`src/export.rs`](src/export.rs) | Escribe Vsh por lotes sobre una referencia compartida al lector inmutable. El verificador reutiliza la misma escritura para cotejar un CSV contra el DLIS sin cargar toda la exportación en memoria. |

La característica `desktop` de Cargo añade la interfaz. El lector y la prueba del archivo se pueden compilar con `--no-default-features`, sin `egui`.

## 3. Recorrido de una muestra

1. **Abrir.** Rust toma una copia en memoria en solo lectura, identifica los bytes con SHA-256 y prepara el catálogo y el índice de filas. La carga se hace en segundo plano y la sesión activa se cambia cuando la lectura termina correctamente.
2. **Explorar.** El usuario elige un `FRAME` (grupo de curvas que comparten eje) y hasta cuatro `CHANNEL`. Cada pista muestra el nombre largo y la unidad del DLIS cuando están declarados. El lector decodifica el mismo rango de filas para cada canal, y la gráfica usa un eje vertical compartido y una escala horizontal por canal.
3. **Comprobar.** Al hacer clic, el inspector muestra el valor del eje y de la curva, su representación y los bytes exactos. Los offsets cuentan desde el inicio del archivo físico. Si un campo cruza segmentos, muestra sus intervalos físicos en orden, con el final excluido.

En **Perfil completo**, la presentación recorre los valores y conserva el mínimo y el máximo por franja del eje. El lector presta los bytes originales para decodificar los escalares contiguos y conserva sus offsets en un índice compacto. Cada extremo conserva su fila. Al hacer clic se carga un tramo de hasta 33 filas con la evidencia detallada.

En **Verificar ficha**, la aplicación coteja la huella del archivo cargado y resuelve el grupo, el canal y la fila a través del catálogo. Pide al lector esa muestra por sus identificadores y compara después los offsets y los bytes que declara la ficha. Así, apuntar a otro lugar con los mismos bytes produce un desacuerdo. La comprobación es independiente de las pistas visibles.

En **Buscar coincidencias**, la aplicación preselecciona canales por número de filas, tipo de eje, unidades y representaciones. Pide al lector comparar los bytes en orden de fila; el adaptador DLIS coteja las vistas sobre el archivo directamente. También decodifica el `OBJREF` de `SOURCE` y guarda el offset de esa declaración.

Una muestra puede llevar una interpretación aparte. En la curva `GR` del caso revisado, `−999,25 gAPI` queda marcado como **posible hueco**. La vista puede excluirlo de la escala o dibujarlo tal cual. Se conservan el valor y sus bytes. La regla se limita a esa curva y a la huella del archivo revisado.

**REA** sirve como comprobación independiente de la identidad del archivo. [**RP66**](https://energistics.org/sites/default/files/RP66/V1/rp66v1_sec2.html) nos dice cómo interpretarlo y **dlisio** permite contrastar la lectura. REA y dlisio se usan durante la verificación; el docente abre un solo visor. La evidencia de REA para la huella del archivo es `ev_6715dd110c05244cd31da71a538c21fc7df5acf2236beb5a1466c2c33d972b84`.

## 4. Alcance y prueba de aceptación

El lector actual admite DLIS v1 tipo `RECORD`, segmentos múltiples, ejes de profundidad de pozo o tiempo, y curvas escalares de representación fija compatible. Delimita vectores de ancho fijo para evitar desalinear las curvas siguientes. Los registros explícitos privados marcados como cifrados se omiten y se contabilizan. La [bitácora del corpus](docs/compatibilidad-dlis.md) reúne los casos de aceptación, límites y mediciones.

La prueba principal se hace en la ventana, con `1API_0001__PR_1API_0001__PR.dlis`:

| Paso | Resultado esperado |
| --- | --- |
| Abrir el archivo desde la ventana | Aparece un catálogo con 47 archivos lógicos y 47 grupos con datos. |
| Elegir `COMCEN.008` en el archivo lógico 7, y luego `GR` | Se muestra una pista en `gAPI` con profundidad medida en metros. |
| Seleccionar la fila 326 | Profundidad de **3.369,6128 m**, valor **−999,25 gAPI**, offset **`0x10C37A7`**, bytes **`C4 79 D0 00`**. |
| Alternar la vista del valor marcado | Cambia la escala de la gráfica; la evidencia de la fila es la misma. |
| Abrir una entrada inválida después de una válida | El visor explica el error y conserva la sesión anterior. |

La lectura se contrasta con `dlisio` y con los bytes del archivo. La huella del archivo debe ser la misma antes y después de la prueba.

## 5. Orden de trabajo para aprender juntos

1. **Lector y evidencia.** Seguir una fila desde su registro físico hasta el valor. Comprobar la fila 326 y dos vecinas.
2. **Ventana mínima.** Conectar el diálogo de apertura, el catálogo y los selectores. Probar el arranque en el sistema de la presentación.
3. **Pista e inspector.** Probar el recorrido de clic a bytes y explicar con el caso de GR cómo una posible ausencia cambia la gráfica.
4. **Entrega.** Preparar el ejecutable y probar con otra persona si puede abrir el archivo, encontrar la fila y explicar qué está viendo.

**Decisión pendiente:** confirmar en qué sistema operativo se mostrará el visor. La distribución para otra plataforma necesita su propia compilación y prueba de arranque.
