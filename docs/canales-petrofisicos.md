# Canales petrofísicos del corpus y el manual de perfiles

**Antes de seguir:** si vienes de cero, lee la [guía para entender los rayos gamma espectrales](guia-espectral.md). Explica qué mide cada curva, qué significa Th/K y qué no se puede concluir.

**Respuesta corta a la pregunta sobre torio, potasio y uranio: el corpus ya incorporó un DLIS espectral de rayos gamma.** El archivo `390-U1557D_TripleCombo_011PUP.DLIS` de IODP Expedition 390, Hole U1557D, contiene `HSGR`, `HCGR`, `HTHO`, `HURA`, `HFK`, ratios y espectros. Los otros 145 archivos de campo no tienen curvas espectrales: no hay `THOR`, `URAN`, `POTA`, `SGR`, `CGR` ni `NGS` en ellos. El manual que compartiste explica la física y la interpretación, pero los valores de Th, K y U solo existen si un equipo de rayos gamma espectral (NGS/SGR) los grabó; no se derivan de un GR convencional.

## Qué hay de verdad en el corpus

Inventario reproducido con [`inventario-canales.py`](inventario-canales.py) sobre 145 archivos de campo; el USIT truncado de Utah no se puede abrir con `dlisio`.

| Familia | Canales | Archivos | Ejemplo y unidades |
| --- | ---: | ---: | --- |
| GR (gamma total) | 83 | 54 | `COMCEN.001 / GR`, `gAPI` |
| RHOB (densidad) | 11 | 2 | `COMCEN.010 / RHOB`, `g/cm3`; Volve `DEN` |
| DRHO (corrección) | 11 | 2 | `COMCEN.010 / DRHO`, `g/cm3`; Volve `DENC` |
| NPHI (neutrón) | 27 | 3 | `COMCEN.010 / NPHI`, `%LS`; Volve `NEU`, `v/v` |
| PEF (fotoeléctrico) | 5 | 1 | Volve `WLC_COMPOSITE_1 / PEF`, `b/e` |
| DT (sónico) | 30 | 5 | `COMCEN.005 / DT`, `us/ft` |
| RES (resistividad) | 46 | 4 | `COMCEN.005 / MSFL`, `ohm.m`; Volve `RDEP`, `RMED` |
| HNGS (gamma espectral y ratios) | 9 | 1 | IODP `60B`: `HSGR`, `HCGR`, ratios |
| THOR (torio) | 3 | 1 | IODP `60B`: `HTHO`, `MTHO`, `PTHR`, `ppm` |
| URAN (uranio) | 3 | 1 | IODP `60B`: `HURA`, `MURA`, `PURA`, `ppm` |
| POTA (potasio) | 6 | 1 | IODP `60B`: `HFK`, `HBHK`, `MFK`, etc., `m3/m3` |
| PORO, VSH, SW | 0 | 0 | no hay curvas derivadas grabadas |
| NGS clásico (`THOR`/`URAN`/`POTA` sueltos) | 0 | 0 | el caso espectral del corpus es HNGS |

En los `MUD_LOG` de Volve, los canales con `ppm` `MTHA`, `ETHA`, `PRPA`, `IBTA`, `NBTA`, `IPNA`, `NPNA` y `EPNA` no son elementos: son metano, etano, propano, butanos y pentanos del cromatógrafo de gas. Es fácil confundirlos al buscar `TH` o `K`; el inventario los separa por unidad y por nombre largo. En IODP, `HTHO` y `HURA` sí son torio y uranio en ppm.

El canal `ECGR_STGC` de Fallon es un gamma calculado (`gAPI`), no un espectral. Un `CGR` aislado tampoco bastaría: para Th/K/U hacen falta las tres curvas, idealmente con sus unidades (`ppm`, `%`) y el servicio declarado.

## Fuente pública incorporada al corpus

El 5 de diciembre de 2026 se descargó y probó un DLIS original de **IODP Expedition 390, Hole U1557D**:

- Archivo: `390-U1557D_TripleCombo_011PUP.DLIS`, 11.532.972 bytes.
- URL directa: [LogDB / LDEO](https://mlp.ldeo.columbia.edu/data/iodp-usio/exp390/U1557D/dlis/original/390-U1557D_TripleCombo_011PUP.DLIS).
- SHA-256: `32fee639a4ec0f7fb4edb0ab56f3aee023f71cf33791f1a2dc23e5aa7e8a3a3e`.
- Depósito y licencia: [Zenodo 10558436](https://zenodo.org/records/10558436), **CC0 1.0**.
- Sarta: `MSS/HLDS/HRLA/HNGS/EDTC-B`; HNGS cada 15,24 cm.

El grupo `60B` tiene 816 filas, 204 canales escalares y 4 vectores. Incluye `HSGR` y `HCGR` en `gAPI`, `HTHO` y `HURA` en `ppm`, `HFK` en `m3/m3`, las relaciones `HTPR`/`HTUR`/`HUPR` y los espectros `S1SP`/`S2SP` (254 elementos). La primera fila da `HTHO` 2,647491 ppm, `HURA` 0,860315 ppm, `HFK` 0,011224 m³/m³, `HSGR` 34,2636 gAPI y `HCGR` 28,7807 gAPI. `HTPR` = 2,3587418 equivale a `HTHO/(HFK×100)`: la herramienta usa K en %, no la fracción declarada. La última fila tiene `HURA` negativa (−0,08828 ppm), un caso de QC que el visor debe conservar.

El lector actual abre el archivo: 5 grupos, 8.369 filas, 555 canales. **Espectro HNGS** abre `HSGR`, `HTHO`, `HURA` y `HFK`. En **Th–K** se puede seleccionar una fila, ver la conversión a K % y cotejar las fichas de las dos entradas. La vista dedicada con escalas compartidas está pendiente.

![Vista de HSGR, HTHO, HURA y HFK en el grupo 60B de IODP, con la evidencia de HSGR a la derecha](captura-espectral.png)

## Lo que sí permite demostrar el manual

El Tema 3 (PDF 91–115; 3-41 a 3-66) y el inicio del Capítulo 4 dan la lógica para tres cosas que el corpus sí soporta:

1. **Pista triple estándar.** El original `COMCEN.010` tiene en un solo grupo `GR`, `CALI`, `RHOB`, `DRHO` y `NPHI` en 585 filas. Es el caso natural para una pista de densidad-neutrón con escala invertida y para el cruce de gas. `COMCEN.008` tiene `GR`, `CALI`, `DT`, `ILD`, `MSFL` y `SP`, pero no densidad/neutrón en el mismo grupo.
2. **Triple Combo completo en Volve.** `WLC_COMPOSITE_1.DLIS` contiene `GR`, `CALI`, `RDEP`, `RMED`, `DEN`, `DENC`, `PEF`, `NEU`, `ROP` y `BS` en 45.874 filas. Es el mejor archivo para una plantilla de tres pistas y para el crossplot `PEF`–`NEU`/`DEN`. Está en varias carpetas de pozo; hay que citar la ruta exacta y no mezclar copias.
3. **Auditoría de unidades.** `NPHI` aparece como `%LS`, `LS`, `ft3/ft3` y sin unidad; `GR` aparece como `gAPI` y sin unidad; `DT` como `us/ft` y sin unidad. Una plataforma que ignore esas diferencias puede sumar o comparar curvas incompatibles. El manual insiste en la calibración de matriz (caliza, arenisca, dolomita) y en las conversiones históricas; eso se convierte en un diccionario de canales, no en una regla escondida.

**Lo que el manual no resuelve:** no trae los valores de Th/K/U de estos pozos, no trae `Rw`, `ρma`, `ρf`, `GRmin`, `GRmax`, `a`, `m` ni `n`, y no garantiza que las curvas históricas estén en las unidades que declaran. Esas variables hay que pedirlas, documentarlas y guardarlas con cada cálculo.

## Dónde está la innovación

No está en parsear DLIS: `dlisio` ya lo hace. Tampoco en dibujar curvas: hay suites comerciales y bibliotecas abiertas. La innovación defendible de este proyecto es **petrofísica con cadena de custodia**:

- cada muestra llega hasta sus bytes, su registro visible y sus intervalos físicos, incluso cuando cruza segmentos;
- una ficha se puede verificar o rechazar cambiando un byte o un offset;
- dos series se comparan por bytes completos conservando su `SOURCE` y su identidad;
- el corpus se audita con un lector independiente y `dlisio`, no solo con una captura de pantalla;
- el rendimiento se mide y se reproduce.

Eso permite algo que una suite cerrada no suele dar: **una curva derivada que declara su fórmula, su versión, sus parámetros, sus curvas de entrada y la huella del archivo**. Si mañana cambia `ρma` o `Rw`, se recalcula y se conserva el historial; si alguien discute un valor, se abre la muestra y se ven los bytes. Es una herramienta de auditoría y enseñanza, no una promesa de reemplazar GeoFrame o Techlog.

## Ruta realista

### Fase 1: diccionario y QC (implementada en el corte actual)

- Etiquetar familias (`GR`, `RHOB`, `NPHI`, `PEF`, `DT`, `RES`) sin confundir `ECGR` con `GR` ni `ppm` de gas con elementos.
- Normalizar unidades declaradas y marcar las que faltan; no convertir a ciegas.
- Escalas logarítmica e invertida en las pistas. **Hecho:** disponibles para resistividad, porosidad y neutrón.
- Reglas QC explícitas: `GR` fuera de rango, `RHOB` fuera de 1,5–3,0 g/cm³, `NPHI` fuera de 0–0,6 v/v, `PEF` fuera de 1–10 b/e, muestra faltante. Cada alerta debe mostrar la fila y el byte.

### Fase 2: curvas derivadas con procedencia

- `φD = (ρma − ρb) / (ρma − ρf)` con `ρma` y `ρf` elegidos por el usuario. **Implementado** con pasaporte verificable en el cruce densidad–neutrón.
- `Vsh` desde `GR` con `GRmin`/`GRmax` explícitos; no un valor “por defecto” oculto. **Implementado** con pasaporte verificable, CSV e historial en sesión.
- `φN` solo si la unidad y la matriz están declaradas; convertir `%LS` a fracción y documentar la conversión.
- Cada curva derivada guarda: fórmula, versión, parámetros, curvas de entrada, rango de filas, SHA-256 del DLIS y offsets de la primera y última muestra.
- La ficha de una muestra derivada muestra el valor, la fórmula y los bytes de las curvas de entrada.

### Fase 3: crossplots y espectral

- `RHOB`–`NPHI` **implementado para `COMCEN.010`**: eje del neutrón invertido, color por profundidad, rango visible explícito, ficha de cada entrada, línea de matriz y zona `NPHI < φD` opcionales, y pasaporte φD verificable. No se sombrea gas.
- `GR`–`RHOB`, `PEF`–`NEU` y `DT`–`RHOB` para litología.
- `Th`–`K` y `Pe`–`Th/K` **solo cuando exista un DLIS con NGS/SGR**. El corpus ya tiene IODP `60B`; el cruce Th–K está implementado.
- Exportación de la interpretación con su procedencia, no solo una imagen.

## Lo que no se debe hacer

- No implementar todas las ecuaciones del manual de golpe. Sin parámetros explícitos y sin QC, una fórmula produce números plausibles pero no auditables.
- No llamar “porosidad” a `NPHI` sin declarar matriz y unidad; `%LS` no es una fracción universal.
- No interpretar `ECGR_STGC` como espectral ni `MTHA` como torio.
- No afirmar equivalencia con una suite comercial. La ventaja es la trazabilidad, no la cantidad de módulos.
- No incluir los DLIS de Volve ni el original en un paquete público mientras no estén claros sus derechos de redistribución.

## Reproducir el inventario

```sh
# Requiere dlisio==1.0.5
python docs/inventario-canales.py
python docs/inventario-canales.py --todos > /tmp/canales.tsv
```

El detalle de la distribución del ejecutable y los objetivos de 64 bits está en [`distribucion.md`](distribucion.md). El lector y sus límites siguen documentados en [`compatibilidad-dlis.md`](compatibilidad-dlis.md).
