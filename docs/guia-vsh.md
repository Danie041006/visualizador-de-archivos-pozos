# Guía para entender Vsh (índice lineal de arcilla)

Esta guía explica el cálculo **Vsh** del visor para alguien que no es geólogo ni ingeniero petrolero. La regla del proyecto sigue siendo la misma: **dato, cálculo e interpretación separados**.

## 1. La idea en una frase

El registro de **rayos gamma (`GR`)** mide la radiación gamma natural total de la formación en `gAPI`. Con dos referencias elegidas por ti (`GRmin` y `GRmax`), el índice lineal `Vsh` ubica dónde cae una muestra entre ese mínimo y ese máximo.

**`Vsh` es una cuenta condicionada a tus parámetros, no un dato guardado en el DLIS.**

## 2. Qué significa cada término

```text
Vsh = (GR − GRmin) / (GRmax − GRmin)
```

| Término | De dónde sale | Qué representa |
| --- | --- | --- |
| `GR` | Leído del DLIS (bytes verificables) | Respuesta gamma medida en `gAPI` o `API`. |
| `GRmin` | **Elegido por el usuario** | Referencia limpia (baja radiación) para ese intervalo. |
| `GRmax` | **Elegido por el usuario** | Referencia arcillosa (alta radiación) para ese intervalo. |
| `Vsh` | Calculado en pantalla y en el pasaporte | Posición relativa entre `GRmin` (0) y `GRmax` (1). |

**Sin parámetros ocultos:** el visor abre las casillas de `GRmin` y `GRmax` vacías. No calcula nada hasta que tú escribes ambos valores y se cumple `GRmax > GRmin`.

**Unidades compatibles:** solo se habilita en curvas `GR` (o `HSGR`/`HCGR`) que declaran unidad `gAPI` o `API`. Por ejemplo, en `COMCEN.001 / GR` (el ejemplo de Colab), el DLIS no declara unidad; allí el visor deshabilita `Vsh` y lo explica en lugar de asumir una unidad.

## 3. Valores fuera de 0–1 y recorte explícito

En un intervalo real, una muestra puede caer por debajo de `GRmin` (`Vsh < 0`) o por encima de `GRmax` (`Vsh > 1`):

- **Por defecto, el visor no recorta en silencio:** conserva el resultado exacto (por ejemplo `1,140769 v/v` o `−0,153846 v/v`) y lo marca en ámbar.
- **Casilla explícita:** si marcas **Recortar resultado a 0–1 v/v**, limita el valor mostrado a `0–1`, pero sigue mostrando el valor sin recorte y registra la decisión dentro del **Pasaporte de cálculo Vsh**.
- **Conteo completo del grupo:** debajo del resultado, el visor cuenta cuántas filas del grupo son no finitas, cuántas quedan `< 0` y cuántas `> 1`, conservándolas todas en la pista.

## 4. Cómo probarlo en el visor (tramo con GR finito)

No uses la fila `326` de `COMCEN.008` como ejemplo de `Vsh`: esa fila guarda el valor centinela `−999,25 gAPI`. Para probar `Vsh` sobre mediciones finitas en `gAPI`, usa `COMCEN.010 / lógico 9` (585 filas):

1. Abre `archivos_dlis/1API_0001__PR_1API_0001__PR.dlis`.
2. Pulsa **Caso densidad–neutrón** (abre `COMCEN.010 / lógico 9`) y cierra la ventana del cruce o elige **`GR`** en **Ver una curva**.
3. Escribe `307` en **Fila** y pulsa **Ir**. El inspector muestra **25,399998 gAPI** (25,399997711 exactos, bytes `41 CB 33 32` en `0x11AC7CD`, profundidad `4.000,7012 m`).
4. En el bloque **Cálculo Vsh (índice lineal)** del inspector, escribe **`20`** en `GRmin` y **`150`** en `GRmax` (sin marcar el recorte).
5. Verás:
   - `Vsh = 0,041538 v/v · 4,154 %` (el pasaporte guarda `0.04153844393216646` y `4.153844393216646`);
   - el conteo del grupo: `585 filas · 0 no finitas · 65 < 0 · 9 > 1` (las 65 filas finales con `GR = 0 gAPI` y 9 muestras por encima de `GRmax`).
6. Prueba una muestra fuera de `0–1`: escribe `1` en **Fila** y pulsa **Ir**. Con `GR = 168,299988 gAPI` (`43 28 4C CC` en `0x11A4A16`), verás **`1,140769 v/v · 114,077 %`** marcado como **Fuera de 0–1 v/v; se conserva**. Si marcas **Recortar resultado a 0–1 v/v**, pasa a `1 v/v · 100 %` y muestra `sin recorte: 1,140769 v/v`.
7. Vuelve a la fila `307`, pulsa **Copiar pasaporte Vsh**, abre **Verificar ficha**, pega el texto y pulsa **Verificar**. Debe responder **Coincide con el DLIS abierto**.
8. Para comprobar el rechazo, cambia un dígito en `Resultado Vsh (v/v):`, en `GRmin (gAPI):` o en `41 CB 33 32` y vuelve a verificar: debe rechazarlo con el motivo exacto.
9. Pulsa **Guardar en historial**, cambia `GRmin` a `30` y abre **Historial de Vsh**. El cálculo anterior sigue ahí; **Restaurar** devuelve `GRmin` y `GRmax` y recalcula el valor original. El historial se conserva mientras la misma curva del grupo siga activa.
10. Para comparar sin cambiar de fila, pulsa **Guardar configuración Vsh**, dale un nombre y guarda. En **Curvas derivadas → Nueva versión**, cambia `GRmin` de 20 a 30 con `GRmax` en 150. En la fila 307 verás **0,041538** y **−0,038333 v/v** con el recorte desactivado, a partir del mismo GR. Puedes copiar el pasaporte o exportar el CSV de cada versión mientras su curva de entrada esté activa. Para conservar las configuraciones fuera de la sesión, usa **Copiar configuraciones** e **Importar configuraciones**; el formato y los límites están en la [guía de curvas derivadas](guia-curvas-derivadas.md).

![Panel de cálculo Vsh en el inspector de COMCEN.010, fila 307](captura-vsh.png)

## 5. Exportar y verificar el grupo

Con `GRmin` y `GRmax` válidos, pulsa **Exportar Vsh a CSV** en el inspector. Elige un nombre nuevo. Se exporta la curva gamma activa para **todas las filas del grupo**, aunque solo estés viendo un tramo de 33. En `COMCEN.010 / GR` se guardan 585 filas de datos.

El CSV usa UTF‑8, coma como separador y punto decimal. La cabecera identifica las columnas y cada fila lleva su procedencia:

- **Dato guardado:** valor y unidad de GR y del eje, bytes e intervalos físicos `[inicio, fin)` en hexadecimal. Si un campo cruza segmentos, sus intervalos aparecen por separado.
- **Cálculo:** fórmula, `GRmin`, `GRmax`, `recorte_0_1`, Vsh lineal y Vsh resultante, ambos en fracción (`0,12 v/v` equivale a `12 %`). Con recorte activado se conservan las dos cifras. Cuando GR no es finito, sus casillas numéricas y las de Vsh se dejan vacías, con estado `gr_no_finito` y los bytes originales.
- **Procedencia y calidad:** SHA‑256, grupo, curva, `FRAMENO`, registro visible, segmento, `SOURCE` declarado si existe, recuento de sumas RP66 y la marca `posible_hueco` donde ya aplica en el visor.

Para cotejar **todo** el CSV contra el DLIS, usa desde la carpeta del proyecto:

```sh
cargo run --release --locked --no-default-features --example verificar_vsh -- \
  archivos_dlis/1API_0001__PR_1API_0001__PR.dlis /ruta/a/vsh.csv
```

Verifica el CSV original sin volver a guardarlo desde una hoja de cálculo: el comando compara con una exportación reproducida byte por byte y rechaza filas cambiadas, faltantes o adicionales. Puedes usar una copia para hacer gráficos o cambiar el separador. El cotejo demuestra coherencia con el DLIS y con los parámetros declarados; el CSV no es una firma. Como incluye lecturas y bytes originales, compartirlo requiere revisar los permisos de esos datos.

## 6. Cotejar varios archivos por lote

Guarda cada ficha o pasaporte copiado como un archivo `.txt` en UTF‑8. Puedes combinar fichas de muestra, pasaportes de Vsh o φD y CSV de curvas originales o derivadas, siempre que correspondan al mismo DLIS. Usa un nombre nuevo para el informe:

```sh
cargo run --release --locked --no-default-features --example verificar_lote -- \
  archivos_dlis/1API_0001__PR_1API_0001__PR.dlis \
  informe.csv ficha-rhob.txt pasaporte-vsh.txt vsh.csv phi-d.csv
```

El informe registra un veredicto y un motivo por entrada. El comando termina con un código distinto de cero si rechaza alguna entrada, aunque haya guardado el informe. Un rechazo no detiene el cotejo de los demás archivos. Los textos nuevos declaran `Versión: 1`; los anteriores sin esa línea todavía se pueden verificar y una versión desconocida se rechaza. El CSV de Vsh conserva su esquema `visor-dlis-vsh-1`.

## 7. Qué no se puede concluir con este corte

- **No identifica tipo de arcilla:** `Vsh` lineal no distingue illita, caolinita, esmectita ni clorita. Para explorar esa relación hace falta espectrometría (`Th`, `U`, `K`).
- **No prueba volumen real de arcilla:** un `GR` alto puede deberse a uranio o feldespatos potásicos en arenas limpias; tampoco aplica correcciones no lineales (Larionov, Clavier, Steiber) ni correcciones por diámetro de pozo o lodo.
- **No es universal entre pozos ni grupos:** `GRmin` y `GRmax` elegidos para `COMCEN.010` no se trasladan automáticamente a otro grupo, pozo o herramienta sin calibración.
- **El pasaporte no valida la geología:** que **Verificar ficha** acepte un pasaporte solo certifica que los bytes de `GR`, la fórmula, los parámetros y el recorte declarados reproducen ese número en ese DLIS.
