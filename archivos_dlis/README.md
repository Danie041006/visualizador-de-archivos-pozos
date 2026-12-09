# Corpus DLIS del semillero

Este directorio reúne **304 archivos DLIS** (≈ **2,0 GB**) de siete orígenes, con su procedencia, licencia, SHA-256 e inventario técnico. No es el documento final de investigación: es la **base documentada** para hacerlo.

**Excepción versionada:** `iodp-exp390-u1557d/390-U1557D_TripleCombo_011PUP.DLIS` (11,5 MB, CC0) sí se versiona como fixture de CI. El resto del corpus no se versiona.

- Inventario legible: [`_procedencia/inventario.md`](_procedencia/inventario.md)
- Inventario por archivo: [`_procedencia/inventario-dlis.csv`](_procedencia/inventario-dlis.csv)
- Inventario por frame: [`_procedencia/inventario-marcos.csv`](_procedencia/inventario-marcos.csv)
- Fuentes y licencias: [`_procedencia/FUENTES.md`](_procedencia/FUENTES.md)
- Preguntas de investigación: [`_procedencia/PREGUNTAS.md`](_procedencia/PREGUNTAS.md)
- Citas BibTeX: [`_procedencia/citas.bib`](_procedencia/citas.bib)
- Huellas: [`_procedencia/SHA256SUMS`](_procedencia/SHA256SUMS)
- Verificación: [`_procedencia/VERIFICACION.md`](_procedencia/VERIFICACION.md)

## Qué hay

| Grupo | Archivos | Bytes | Lógicos | Marcos | Canales | Filas | Errores |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `original` | 1 | 34.497.862 | 47 | 47 | 302 | 309.661 | 0 |
| `dlisio-pruebas` | 158 | 641.657 | 145 | 86 | 453 | 3.305 | 32 |
| `utah-forge-58-32` | 2 | 158.232.512 | 2 | 2 | 45 | 45.038 | 0 |
| `utah-forge-16a-78-32` | 1 | 5.406.508 | 0 | 0 | 0 | 0 | 1 |
| `fallon-forge-21-31` | 4 | 51.854.364 | 4 | 12 | 435 | 183.570 | 0 |
| `iodp-exp390-u1557d` | 1 | 11.532.972 | 1 | 5 | 555 | 8.369 | 0 |
| `volve` | 137 | 1.756.636.770 | 138 | 233 | 13.435 | 3.448.950 | 0 |
| **Total** | **304** | **2.018.802.645** | **337** | **385** | **15.225** | **3.998.893** | **33** |

Los **385 marcos** son los de archivos que abren completos; el inventario detectó **391** contando frames parciales de archivos con error. Los 33 errores son **32 casos negativos intencionales de `dlisio`** y **1 archivo USIT de Utah FORGE que está truncado en el origen**.

## Qué aporta cada grupo

- **Original:** el caso de aceptación del semillero; 47 archivos lógicos, 302 canales y 309.661 filas. Es la referencia para reproducir la trazabilidad de `GR` y las series iguales de `COMCEN.008` / `COMCEN.011`. Huella: `0719146139a88d770e93836595fbab77c25086008abfc87588782853b0cffbf6`.
- **`dlisio-pruebas`:** 158 archivos pequeños para probar el lector: TIF, varios archivos lógicos, segmentación, 27 representaciones, canales multidimensionales, cifrado y archivos rotos. No son pozos reales. Los `.dlis.part` que aparecen dentro son piezas de prueba del repositorio, **no descargas interrumpidas**.
- **Utah FORGE 58-32:** dos registros FMI de imagen, con profundidad en pies y dirección decreciente; un contraste fuerte frente a un registro convencional.
- **Utah FORGE 16A:** un USIT que `dlisio` reporta truncado. Se conserva como **caso negativo real**, con CRC-32 verificado del ZIP.
- **Fallon FORGE 21-31:** cuatro DLIS de presión/temperatura y triple combo, con frames `TIME` y `BOREHOLE-DEPTH`.
- **IODP Expedition 390, Hole U1557D:** un DLIS original con sarta `MSS/HLDS/HRLA/HNGS/EDTC-B`. El grupo `60B` contiene **Th, U, K, HSGR, HCGR, ratios y espectros**: es el primer caso espectral real del corpus y la base para la pista HNGS.
- **Volve:** 137 archivos de pozos y registros variados (producción, integridad, petrofísica, LWD/MWD), muchos con miles de filas y canales. Es el grupo que más se acerca a la escala de un campo real.

## Perfil técnico observado

- **46 archivos** tienen canales multidimensionales (54 frames).
- **17 archivos** tienen más de un archivo lógico.
- **5 archivos** tienen algún frame con índice `TIME`.
- **0 frames cifrados** se pudieron inventariar; el archivo cifrado de prueba no abre completo.
- Tipos de índice: `BOREHOLE-DEPTH` (141), `None` (80, en pruebas), `TIME` (5), `DECREASING` (2).
- Representaciones más frecuentes: `FSINGL` (147), `UNORM` (46), `FDOUBL` (42), `ASCII` (41), `SNORM` (11). Hay muchas más, incluidas las de los archivos de prueba.
- Archivo más grande: `volve/.../WL_RAW_AAC_MWD_2.DLIS`, **288.142.178 bytes**.
- Un grupo de **dos archivos Volve con SHA-256 idéntico**: `WL_RAW_PROD_CAL-CCL-ELEM-FLOW-GR_2014-11-28_12.DLIS` y `..._7.DLIS`. Es una observación; no implica que toda su procedencia sea la misma.

## Licencias y atribución

| Grupo | Licencia | Condición |
| --- | --- | --- |
| `original` | Por confirmar con el proveedor | No redistribuir sin autorización |
| `dlisio-pruebas` | Repositorio LGPL-3.0 | Conservar atribución |
| `utah-forge-58-32` | CC BY 4.0 | Citar DOI `10.15121/1464529` |
| `utah-forge-16a-78-32` | CC BY 4.0 | Citar DOI `10.15121/1777912` |
| `fallon-forge-21-31` | CC BY 4.0 | Citar DOI `10.15121/1452767` |
| `iodp-exp390-u1557d` | CC0 1.0 | Citar DOI `10.5281/zenodo.10558436` |
| `volve` | Equinor Open Data Licence | Atribución; **no revender** |

Los textos completos están en `_procedencia/licencias/`. Las citas están en `_procedencia/citas.bib` y el detalle en `_procedencia/FUENTES.md`.

## Cómo se armó

1. Se descargaron los datos de prueba de `dlisio` con un *sparse checkout* de `python/data`.
2. Se usó `remotezip` para extraer **solo los `.dlis`** de los ZIP de Utah FORGE y Fallon, sin bajar los PDF/XML. Cada miembro se verificó con CRC-32.
3. Se usó el espejo de Volve en Hugging Face y se seleccionaron archivos `.DLIS` de pozos concretos. Se detuvo la descarga masiva para no bajar los 607 archivos del espejo completo (6,14 GB).
4. Se generó el inventario con `dlisio==1.0.5`, leyendo metadatos e índices, sin extraer curvas.
5. Se calcularon SHA-256 de todos los `.dlis` y se verificaron con `sha256sum -c`.

Los scripts reproducibles están en `_procedencia/`:

```sh
# Dependencias
python3 -m pip install -r archivos_dlis/_procedencia/requirements.txt

# Inventario
PYTHONPATH=/tmp/opencode/semillero-baseline \
  python3 -B archivos_dlis/_procedencia/inventariar.py

# Extraer solo los DLIS de un ZIP remoto (ejemplo Utah 58-32)
PYTHONPATH=/tmp/opencode/corpus-python \
  python3 -B archivos_dlis/_procedencia/extraer_zip_remoto.py \
  https://gdr.openei.org/files/1076/58-32FMI_DLIS_XML2.zip \
  archivos_dlis/utah-forge-58-32 --max-mb 30

# Verificar huellas
sha256sum -c archivos_dlis/_procedencia/SHA256SUMS
```

## Archivos grandes que se omitieron

Para que el corpus quepa y se pueda reproducir en una sesión, se omitieron deliberadamente:

- Utah FORGE 58-32, FMI **Run1**: 1.907.751.464 bytes (1,15 GB comprimidos).
- Utah FORGE 16A: UBI_HF (220,7 MB), TBEI (1.188,8 MB), anisotropía procesada (1.269,4 MB).
- Fallon 21-31: USIT (369,8 MB) y Sonic Scanner (1,16 GB y 3,54 GB).
- Coso 83-11: CBIL (1,42 GB) y STAR (858 MB).
- Illinois Basin – Decatur: ZIP de 4,59 GB. El servidor no acepta rangos y la velocidad observada fue muy baja; se documenta la URL y la licencia para una segunda fase.

Las URLs y licencias de esos archivos están en `_procedencia/FUENTES.md`.

## Cómo usarlo con el visor

El visor Rust actual abre DLIS de hasta **512 MiB**, admite registros lógicos segmentados y ejes `BOREHOLE-DEPTH` o `TIME`. Grafica escalares `FSINGL`, `FDOUBL`, `SSHORT`, `SNORM`, `SLONG`, `USHORT`, `UNORM` y `ULONG`; los vectores se delimitan para no desalinear las curvas siguientes. Los registros privados cifrados se omiten con aviso.

- Los archivos de `dlisio-pruebas`, Utah 58-32, Fallon e IODP son buenos para probar la interfaz.
- Los archivos de Volve de más de 512 MiB, si aparecen, quedan fuera del límite; los demás se pueden abrir.
- Los canales vectoriales y los espectros `S1SP`/`S2SP` se conservan en el archivo, pero todavía no se dibujan.

```sh
./abrir-visor archivos_dlis/utah-forge-58-32/58-32_FMI_DLIS_XML_2/University_of_Utah_MU_ESW1_FMI_HD_7440_7550ft_Run2.dlis
```

## Estado

Corpus actualizado el **2026-12-05** con el DLIS espectral de IODP U1557D. Los archivos se conservan en solo lectura lógica: el inventario y los scripts no modifican los originales. La siguiente fase es la pista HNGS y el documento de investigación explicativo, separando observación, inferencia y pendiente.
