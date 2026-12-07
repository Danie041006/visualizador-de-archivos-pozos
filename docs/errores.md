# Errores del lector DLIS

Este documento fija el contrato de los mensajes que produce el lector
(`src/rp66.rs` y `src/dlis.rs`). Cada error debe responder tres preguntas:

1. **Qué pasó**: archivo vacío, etiqueta ausente, registro truncado, grupo sin
   eje, representación desconocida, fila fuera de rango, etc.
2. **Dónde**: offset físico `(posición 0x…)` cuando existe, o el nombre/label
   del grupo y del canal cuando el fallo es de esquema.
3. **Qué puede hacer el usuario**: volver a copiar el archivo, abrir una copia
   sin cifrado, declarar `INDEX-TYPE`, elegir un rango válido, etc.

Los offsets son distancias de bytes desde el inicio del archivo y se conservan
en el mismo formato hexadecimal que usa la evidencia de las fichas. No se
convierten errores en mensajes genéricos ni se descartan fallos: si un grupo no
se puede indexar, se conserva el motivo en `skipped_frames` y, si no queda
ningún grupo graficable, se devuelve el primer motivo completo.

## Catálogo de errores

| Caso | Mensaje (resumen) | Dónde | Siguiente paso |
| --- | --- | --- | --- |
| Archivo vacío | `El archivo está vacío (0 bytes): no hay etiqueta RECORD que leer.` | `posición 0x0` | Seleccionar un DLIS v1.00 completo. |
| Archivo demasiado pequeño | `El archivo mide N bytes y un DLIS v1.00 necesita al menos 80 para la etiqueta RECORD.` | `posición 0xN` (fin de la copia) | Conseguir el original completo o comprobar que no sea otro formato. |
| Cabecera no DLIS | `No encuentro la etiqueta V1.00RECORD en los bytes 4–14: el archivo no parece un DLIS v1.00.` | `posición 0x4` | Abrir una copia DLIS sin envoltorio de cinta. |
| Sin archivos lógicos | `El archivo no contiene ningún archivo lógico: tras la etiqueta RECORD de 80 bytes no hay FILE-HEADER.` | `posición 0x50` | Volver a copiar el archivo; puede estar truncado. |
| Falta la cabecera lógica | `Falta la cabecera del archivo lógico antes de este registro: cada archivo lógico debe empezar con FILE-HEADER.` | Offset del registro | Comprobar que no falte el primer registro. |
| Truncamiento visible | `El registro visible declara N bytes y solo quedan M hasta el final del archivo. La copia está truncada.` | Offset del registro visible | Volver a copiar el DLIS completo. |
| Truncamiento de cabecera | `El archivo termina dentro de la cabecera del registro visible: quedan X de 4 bytes.` | Offset de la cabecera | Volver a copiar el DLIS completo. |
| Truncamiento de segmento | `El segmento declara N bytes y solo quedan M dentro del registro visible.` | Offset del segmento | Volver a copiar el DLIS completo. |
| Campo que excede el registro | `El campo de N bytes excede los M disponibles en el registro.` | Offset del campo | Revisar la longitud del registro o conseguir una copia íntegra. |
| FDATA sin FRAME | `FDATA sin definición FRAME previa para el grupo G en el archivo lógico N: los datos llegan antes de su FRAME o a otro archivo lógico.` | Offset del FDATA | Mover el FRAME antes de los FDATA o revisar el exportador. |
| FDATA vacío | `FDATA sin número ni valores de fila para el grupo G: después del nombre no hay datos.` | Offset del FDATA | Volver a copiar el DLIS; el registro está truncado. |
| FRAME sin eje | `El FRAME G no declara INDEX-TYPE. Añade INDEX-TYPE BOREHOLE-DEPTH o TIME…` | Offset del FRAME | Declarar el eje o elegir otro grupo. |
| FRAME sin canal de eje | `FRAME G sin canal de eje: la lista CHANNELS está vacía.` | Offset del FRAME | Declarar el canal del índice como primer nombre de CHANNELS. |
| Eje no numérico | `El canal del eje X no es un número escalar compatible: usa DIMENSION [1] y una representación numérica…` | Offset del CHANNEL del eje | Corregir el CHANNEL de índice. |
| Representación no soportada | `El lector no puede delimitar G: la representación C no está soportada. Usa FSINGL (2), FDOUBL (7), …` | Offset del código de representación | Convertir la curva a una representación numérica soportada. |
| Grupo sin curvas escalares | `Sin grupos graficables. G: El grupo no contiene curvas numéricas escalares compatibles.` | Nombre del grupo | Revisar DIMENSION/REPRESENTATION-CODE o elegir otro grupo. |
| UPDATE no soportado | `El archivo usa UPDATE; esta versión no aplica cambios de esquema.` | Offset del registro UPDATE | Abrir una copia consolidada o exportarla desde el software de origen. |
| Fila fuera de rango | `La fila solicitada (índice N) está fuera del grupo G: tiene M filas indexadas (índices 0..=M-1).` | Grupo e índice pedido | Usar un índice dentro del intervalo. |
| Tramo fuera de rango | `El tramo solicitado A..B está fuera del grupo G: tiene M filas… Ajusta el rango a 0..M.` | Grupo y rango pedido | Ajustar el rango a las filas indexadas. |
| Grupo o curva inexistente | `El grupo N no existe…` / `La curva N no existe en el grupo G…` | Catálogo | Elegir un índice dentro del rango indicado. |
| Unidad ausente que bloquea un cálculo | `El pasaporte Vsh requiere una curva GR compatible con unidad gAPI o API.` | Canal seleccionado | Declarar la unidad en el CHANNEL o elegir una curva con unidad compatible. |

## Límites deliberados

- **Grupo sin curvas escalares**: el texto
  `El grupo no contiene curvas numéricas escalares compatibles.` es un contrato
  verificado por `tests/privados_rp66.rs`; se conserva exacto. El grupo se
  identifica en el prefijo `Sin grupos graficables. G:`. Cambiarlo exige
  actualizar ese test y la documentación de C03.
- **Unidad ausente**: la comprobación que impide calcular Vsh o φD vive en
  `src/session.rs`, que pertenece a otro flujo de trabajo. El lector conserva
  `unit: None` y `unit_offset: None` sin inventar una unidad; `tests/errores.rs`
  verifica que la operación se bloquea con un mensaje que nombra la unidad
  requerida. No se modifica aquí para no invadir ese archivo.
- **Filas fuera de rango en la sesión**: `Session::read_sample` valida antes de
  delegar y conserva su mensaje corto en `src/session.rs`. El lector
  (`read_samples` y `row_bytes`) sí devuelve el grupo, el índice pedido y el
  rango válido cuando se le llama directamente; `tests/errores.rs` lo cubre.
- **Registros privados cifrados**: se omiten y se cuentan en
  `skipped_private_records`; no se interpretan. Un cuerpo cifrado público o de
  datos se rechaza con offset y una instrucción para pedir una copia sin cifrar.
- **UPDATE**: no se aplica; el mensaje explica que hace falta una copia
  consolidada. Convertirlo en un mensaje genérico ocultaría que el esquema
  cambió.
- **Errores internos de memoria**: se informan como tales; no se intenta
  continuar con un índice parcial.

## Verificación

Los casos sintéticos de `tests/errores.rs` cubren los mensajes anteriores sin
depender del corpus. Las pruebas del corpus (`tests/archivo_real.rs`) siguen
comprobando que los offsets de evidencia no cambiaron.
