# Demo en 5 minutos: del cruce Th–K a los bytes de IODP

**Objetivo:** abrir un registro real, ver las curvas gamma espectrales y comprobar de dónde salen los dos valores de un punto. La demo usa **IODP Expedition 390, Hole U1557D**, Coggon et al. (2024), [DOI 10.5281/zenodo.10558436](https://doi.org/10.5281/zenodo.10558436), CC0 1.0.

## Antes del cronómetro

Desde la raíz del proyecto, abre `./abrir-visor` en el equipo de la presentación y deja la ventana sin archivo cargado. Si falta el ejecutable, compila antes con Rust 1.95 o superior: `cargo build --release --locked`. Ten a mano el archivo local:

```text
archivos_dlis/iodp-exp390-u1557d/390-U1557D_TripleCombo_011PUP.DLIS
```

## En pantalla

| Tiempo | Acción | Qué decir y qué debe verse |
| --- | --- | --- |
| **0:00–0:50** | Pulsa **Abrir DLIS**. Abre con doble clic la carpeta `iodp-exp390-u1557d` y luego `390-U1557D_TripleCombo_011PUP.DLIS`. En **Grupo de curvas**, elige **60B / lógico 1** si no está seleccionado. | «Es un registro público de IODP. El visor lo abre localmente en solo lectura». El catálogo muestra cinco grupos graficables; `60B` tiene 816 filas. |
| **0:50–1:35** | Pulsa **Espectro HNGS**. Señala las cuatro pistas y sus unidades en la fila 1. | «Aquí vemos el gamma total `HSGR` (34,263615 gAPI) y las estimaciones de torio `HTHO` (ppm), uranio `HURA` (0,860315 ppm) y potasio `HFK` (fracción `m3/m3`)». Son curvas del registro espectral. |
| **1:35–2:25** | Pulsa **Th–K**. En **Fila**, escribe `1` y pulsa **Ir a fila**. Señala el punto seleccionado y las dos lecturas bajo el gráfico. | «Cada punto toma Th y K de la misma fila. El eje horizontal muestra K en %, y el vertical, Th en ppm. El DLIS guarda `0,011224167 m3/m3`; multiplicar por 100 da `1,122417 %` en el gráfico». Muestra los bytes y offsets de la tabla de abajo. |
| **2:25–3:40** | Pulsa **Copiar ficha de HFK**. Cierra el cruce con **×**. En la barra superior, pulsa **Verificar ficha**, pega el texto y pulsa **Verificar**. Luego edita solo `3C 37 E5 92` → `3C 37 E5 93` en la línea `Valor:` y vuelve a verificar. | Primero aparece **Coincide con el DLIS abierto** con `HFK`, fila `1` y `0x548EB`. Después aparece **No se pudo verificar** y el mismo offset, donde el archivo conserva `3C 37 E5 92`. «Cambiamos el texto pegado; el archivo sigue intacto». |
| **3:40–4:35** | Cierra **Verificar ficha**, vuelve a **Th–K**, elige la fila `1` y pulsa **Copiar ficha de HTHO**. Cierra el cruce, abre **Verificar ficha**, selecciona todo el texto anterior, pega la nueva ficha y pulsa **Verificar**. | **Coincide con el DLIS abierto** para `HTHO`, fila `1` y `0x548E3`. «La ficha identifica el archivo por su SHA-256 y coteja los bytes del eje y del valor». En `60B` se verifica la muestra; la ficha no incluye un mapa completo de la fila porque el grupo contiene canales que no se grafican. |
| **4:35–5:00** | Deja el resultado de verificación visible. | «Podemos volver de un punto a la lectura, la unidad y los bytes de cada entrada. El porcentaje es una conversión explícita; el cruce ayuda a explorar tendencias y por sí solo no identifica un mineral». |

**Clave de la fila 1 de `60B / lógico 1`:** eje `TDEP = 2.248.200` en `0.1 in`; los offsets cuentan desde el inicio del archivo.

| Lectura guardada | Representación | Bytes | Offset | Coordenada del cruce |
| --- | --- | --- | --- | --- |
| `HTHO = 2,647491217 ppm` | `FSINGL` | `40 29 70 7F` | `0x548E3` | Th en ppm |
| `HFK = 0,011224167 m3/m3` | `FSINGL` | `3C 37 E5 92` | `0x548EB` | `1,122417 %` de K |

El panel del cruce muestra más decimales que la ficha. Para el cotejo, conserva el texto completo que copia el visor.

## Cotejo y estado

Desde la raíz del proyecto, comprueba el archivo y lee directamente los cuatro bytes de cada valor:

```sh
dlis=archivos_dlis/iodp-exp390-u1557d/390-U1557D_TripleCombo_011PUP.DLIS
sha256sum "$dlis"
od -An -tx1 -j "$((0x548E3))" -N 4 "$dlis"
od -An -tx1 -j "$((0x548EB))" -N 4 "$dlis"
cargo test --release --locked --no-default-features --test iodp_espectral -- --ignored
```

**SHA-256 esperado:** `32fee639a4ec0f7fb4edb0ab56f3aee023f71cf33791f1a2dc23e5aa7e8a3a3e`. Si falla la proyección en vivo, las [pistas HNGS](captura-espectral.png), el [cruce con la fila 1](captura-th-k.png) y el cotejo directo permiten explicar el recorrido; la verificación en la ventana queda sin demostrar en esa sesión.

**Demostrado técnicamente en Linux/X11:** apertura desde el selector, pistas HNGS, selección de la fila 1 en el cruce, conversión de K, aceptación de ambas fichas y rechazo de `HFK` con un byte alterado en el texto. Se cotejaron el SHA-256 y los bytes del archivo, y pasó la [prueba de integración de IODP](../tests/iodp_espectral.rs).

**Pendiente:** ensayo cronometrado en el equipo de presentación y ejecución autónoma por una persona nueva. El [piloto comparativo Th–K](experimentos/piloto-th-k.md) tiene un protocolo separado y no aporta aún resultados con participantes.
