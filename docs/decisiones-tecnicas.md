# Decisiones técnicas del visor

Estas cuatro decisiones explican el alcance del prototipo. El [plano de arquitectura](../ARQUITECTURA.md) describe sus capas y contratos.

## ADR 01 — Rust para el visor de escritorio

**Estado:** vigente. **Decisión:** mantener Rust con `egui`/`eframe` y separar la interfaz del lector mediante `OpenLog`. Los slices permiten leer escalares contiguos desde la instantánea en memoria y mantener un índice compacto. El núcleo se prueba sin escritorio; el visor se ejecuta localmente y no requiere un servicio.

**Alternativas y coste:** Python con `dlisio` facilita la exploración y se conserva como referencia independiente. Tauri o una interfaz web local podrían reutilizar el lector, pero sumarían WebView o servidor al despliegue. Rust implica mantener el lector y probar el arranque por plataforma. En la [línea base del lector](compatibilidad-dlis.md#rendimiento-en-rust), el recorrido de 3,4 millones de valores tomó 34,96 ms y el proceso llegó a 44,5 MiB de RSS con el original (Linux aarch64); esas cifras no miden el dibujo ni comparan lenguajes.

## ADR 02 — DLIS v1 como primer formato

**Estado:** vigente. **Decisión:** abrir RP66 v1, tipo `RECORD`, en solo lectura. Los archivos del caso original y de IODP ya traen los `FRAME`, `CHANNEL`, representaciones y unidades necesarios; conservar los segmentos permite señalar la posición de cada lectura en el original. El [censo](compatibilidad-dlis.md#censo-de-apertura) documenta 142 de 146 archivos de campo abiertos, con al menos un grupo graficable por archivo abierto.

**Alternativas y coste:** convertir todo a LAS o CSV facilitaría graficar, pero rompería el vínculo con los bytes del DLIS si se descartara el original. Importar [LAS 2.0](plan-petrofisica.md#abrir-otros-formatos) por separado permitiría evidencia propia basada en líneas y tokens; LIS y otros formatos también necesitan un adaptador propio. El alcance actual excluye, entre otros, TIF, `UPDATE`, ejes implícitos y la gráfica de canales vectoriales.

## ADR 03 — Mostrar y verificar la evidencia de cada muestra

**Estado:** vigente. **Decisión:** ligar eje y valor a la huella SHA-256, la identidad del archivo lógico, grupo, canal y fila, sus representaciones, bytes e intervalos físicos. La vista conserva la lectura original y explicita sus reglas y conversiones. La ficha de texto se verifica contra el archivo abierto y los pasaportes de `φD` y `Vsh` permiten recalcular con parámetros explícitos.

**Alternativas y coste:** una captura o un CSV de valores sirven para compartir una vista, pero por sí solos no permiten cotejar el origen físico. La ficha añade detalle y requiere el archivo original para cotejarse. Verificar confirma concordancia con esos bytes, no autoría, calibración ni una interpretación geológica. El [caso IODP](guion-demo.md) acepta ambas fichas del punto y rechaza un byte cambiado; la [bitácora](evidencia-dlis.md) documenta además muestras y reglas de vista del original.

## ADR 04 — Mantener 2D; 3D en no-go por ahora

**Estado:** no-go para incorporar trayectoria o cortina 3D al visor en esta etapa. Las pistas y los cruces 2D ya permiten seleccionar una fila y cotejarla; un perfil 2D de inclinación sería otra forma de comparar bandas de profundidad si se valida el dato. El posible valor añadido de 3D es ubicar una anomalía respecto a un cambio de dirección del pozo. Ese beneficio y su coste de interacción siguen sin medir.

### Qué documenta el corpus local

El [inventario por archivo](../archivos_dlis/_procedencia/inventario-dlis.csv) tiene 146 DLIS de campo, 145 legibles con `dlisio` y un USIT de Utah truncado. En el [inventario por grupo](../archivos_dlis/_procedencia/inventario-marcos.csv), **90 grupos** de 90 archivos declaran juntos los mnemónicos `MD`, `INCL` y `AZIM`: 3 de Fallon y 87 de Volve, todos `60B / lógico 1`. La lectura completa de esos tres canales distingue **16 grupos con ambos ángulos variables** (1 Fallon, 15 Volve) y **74 con ambos ángulos siempre en cero** (2 Fallon, 72 Volve). Sin documentación adicional, esos ceros no prueban que el pozo sea vertical ni que sean un valor de relleno.

| Archivo de campo (`60B / lógico 1`) | Evidencia leída con `dlisio` 1.0.5 |
| --- | --- |
| **Fallon FORGE 21-31**, `DM9E-00185_Ormat_Carson_Forge-21-31_TCOM_ConCu_R02_L002Up.dlis` ([fuente GDR, CC BY 4.0](../archivos_dlis/_procedencia/FUENTES.md#5-fallon-forge-pozo-21-31)) | 4.361 filas. `MD` desciende de 978 000 a 716 400 (`0.1 in`); `INCL` 0,556–4,621°; `AZIM` 184,260–285,223°. El grupo también contiene gamma `ECGR_STGC` en `gAPI`. |
| **Volve 15/9-F-11 B**, `WL_RAW_PROD_CAL-CCL-ELEM-FLOW-GR_2015-10-27_11.DLIS` ([fuente y licencia Volve](../archivos_dlis/_procedencia/FUENTES.md#6-equinor-volve)) | 5.410 filas. `MD` desciende de 1 681 800 a 1 357 260 (`0.1 in`); `INCL` 71,532–89,999°; `AZIM` 99,000–128,197°. El grupo también contiene `GR` en `gAPI`. |

En ambos ejemplos, los nombres largos declaran *Measured Depth*, *Hole inclination* y *Measured Azimuth*. `MD` declara `SOURCE = PROCESS SURVEY`; los dos canales angulares no declaran `SOURCE`. El proceso incluye `NORTH_REF = 0`: queda por confirmar qué significa ese código para el azimut grabado y cómo se aplicó la corrección declarada. También hay referencias de profundidad (`LMF=KB`, `PDAT=GL` en Fallon; `LMF=DF`, `PDAT=MSL` en Volve), pero el grupo se indexa por `TDEP`. Para unir el registro y una trayectoria hay que documentar la correspondencia entre sus ejes y validar el tramo, las unidades, el origen y el sistema de referencia. El DLIS espectral **IODP U1557D** no contiene la tríada en sus cinco grupos: `AZ_EDTC` en `20B` es aceleración en `m/s2`.

**Reproducción en solo lectura**, desde la raíz del proyecto (Python con `dlisio==1.0.5`). Este filtro comprueba mnemónicos exactos en los grupos catalogados; no busca sinónimos ni otros productos de los proveedores.

```sh
python -B - <<'PY'
import csv
from collections import Counter
from pathlib import Path

from dlisio import common, dlis

common.set_encodings(["utf-8", "latin1"])
root = Path("archivos_dlis")
names = {"MD", "INCL", "AZIM"}
summary = Counter()
with (root / "_procedencia/inventario-marcos.csv").open(encoding="utf-8") as inventory:
    for row in csv.DictReader(inventory):
        path = Path(row["archivo"])
        channels = set(row["nombres_canales"].split(" | "))
        if path.parts[0] == "dlisio-pruebas" or not names <= channels:
            continue
        with dlis.load(root / path) as logs:
            logical = logs[int(row["logico"]) - 1]
            frame = logical.object("FRAME", row["marco"])
            curves = frame.curves()
            md, incl, azim = (curves[name] for name in ("MD", "INCL", "AZIM"))
            zero = bool((incl == 0).all() and (azim == 0).all())
            varies = bool(incl.min() < incl.max() and azim.min() < azim.max())
            summary[path.parts[0], zero, varies] += 1
            if "DM9E-00185" in path.name or path.name.endswith("2015-10-27_11.DLIS"):
                units = {channel.name: channel.units for channel in frame.channels if channel.name in names}
                north = logical.object("PARAMETER", "NORTH_REF").values
                print(
                    path, len(curves), units, float(md[0]), float(md[-1]),
                    (float(incl.min()), float(incl.max())),
                    (float(azim.min()), float(azim.max())), north,
                )
print("origen, ambos ángulos siempre cero, ambos ángulos variables:", summary)
PY
```

### Condiciones para reconsiderar

1. **Datos:** validar un tramo real de un pozo, con `MD`, `INCL`, `AZIM`, origen y referencia de profundidad, tipo de norte y sistema de coordenadas cuando corresponda; contrastar la geometría con una trayectoria o coordenadas de referencia y alinear una curva con sus filas y bytes.
2. **Utilidad:** comparar 2D y un prototipo 3D mínimo con una tarea concreta: ubicar una anomalía respecto al cambio de dirección y recuperar su ficha. Medir aciertos y tiempo con usuarios antes de comprometer el desarrollo. El piloto Th–K preparado evalúa recuperación de evidencia en 2D y no valida esta utilidad.
3. **Rendimiento:** medir apertura, memoria, tiempo de cuadro y latencia al seleccionar una muestra en el equipo objetivo, contra la misma carga en 2D. Usar como referencia el presupuesto de UI de **menos de 16 ms por cuadro** del [backlog de rendimiento](TASK.md#h-rendimiento-cpu-memoria-y-por-qué-rust). La línea base del lector no mide una escena 3D.

**Demostrado:** hay candidatos reales con la tríada y valores variables. **Pendiente:** validar su referencia y alineación, y medir utilidad y rendimiento; no se ejecutó un piloto 3D.
