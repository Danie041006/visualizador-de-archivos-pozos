# Fuentes, licencias y citas del corpus DLIS

Este documento registra **de dónde salió cada grupo de archivos**, con qué licencia y qué se descargó. No es el informe de investigación; es la trazabilidad del corpus.

Fecha de consulta inicial: **2026-12-05**.

## 1. Archivo original del semillero

- Archivo: `1API_0001__PR_1API_0001__PR.dlis`
- SHA-256: `0719146139a88d770e93836595fbab77c25086008abfc87588782853b0cffbf6`
- Origen: archivo de trabajo suministrado para el caso de aceptación.
- Licencia: **por confirmar con el proveedor**. Se conserva localmente para reproducibilidad; no se redistribuye.

## 2. Datos de prueba de `dlisio`

- Fuente: `equinor/dlisio`, carpeta `python/data`.
- URL: https://github.com/equinor/dlisio/tree/master/python/data
- Versión del lector usada en el inventario: `dlisio==1.0.5`.
- Licencia: repositorio **LGPL-3.0**; conservar atribución.
- Qué aporta: 158 archivos pequeños con casos límite del estándar RP66 v1: TIF, varios archivos lógicos, segmentación, todos los códigos de representación, canales multidimensionales, cifrado y archivos rotos a propósito. **No son pozos reales**; sirven para probar el lector, no para interpretación geológica.
- Errores esperados: 32 archivos no abren completos con `dlisio` porque son casos negativos del propio proyecto.

## 3. Utah FORGE, pozo 58-32

- Fuente: Geothermal Data Repository (GDR), Energy and Geoscience Institute at the University of Utah.
- URL: https://gdr.openei.org/submissions/1076
- Licencia: **CC BY 4.0**.
- DOI: [10.15121/1464529](https://doi.org/10.15121/1464529).
- Cita: Nash, G., & Moore, J. (2017). *Utah FORGE: Well 58-32 Schlumberger FMI Logs DLIS and XML Files*. GDR.
- Descargado:
  - `58-32_FMI_DLIS_XML_2/University_of_Utah_MU_ESW1_FMI_HD_7440_7550ft_Run2.dlis` (84.955.956 bytes).
  - `SchlumbergerData/LOGS/DLIS_XML_ProcessedImages/University_of_Utah_MU-ESW1_FMI-HD_7390-7527ft_Run3.dlis` (73.276.556 bytes).
- No descargado: `..._FMI_HD_2226_7550ft_Run1.dlis` (1.907.751.464 bytes; 1.155.154.509 comprimidos). Está en el mismo ZIP; se omitió por tamaño.
- Qué aporta: registro de imagen FMI, canales multidimensionales, profundidad en pies y dirección decreciente; muy distinto al archivo original.

## 4. Utah FORGE, pozo 16A(78)-32

- Fuente: GDR, Energy and Geoscience Institute at the University of Utah.
- URL: https://gdr.openei.org/submissions/1292
- Licencia: **CC BY 4.0**.
- DOI: [10.15121/1777912](https://doi.org/10.15121/1777912).
- Cita: Gilmour, B. et al. (2021). *Utah FORGE: Well 16A(78)-32 Logs*. GDR.
- Descargado:
  - `.../Dec 2 Logging TD at 7085 feet/UnivUtah_Forge-16A-78-32_R3A_USIT_Main_.dlis` (5.406.508 bytes).
- Observación: el archivo USIT se conserva con el CRC-32 del ZIP, pero `dlisio` informa que el registro lógico está truncado. Es un **caso negativo real** del archivo de origen, no un error de extracción.
- No descargado: UBI_LF (206,2 MB comprimidos), UBI_HF (220,7 MB), TBEI (1.188,8 MB), anisotropía procesada (1.269,4 MB). El servidor cortó las descargas grandes; se documentan para una segunda fase.

## 5. Fallon FORGE, pozo 21-31

- Fuente: GDR, Sandia National Laboratories.
- URL: https://gdr.openei.org/submissions/1068
- Licencia: **CC BY 4.0**.
- DOI: [10.15121/1452767](https://doi.org/10.15121/1452767).
- Cita: Blankenship, D. (2018). *Fallon FORGE: Well 21-31 Wireline Logs*. GDR.
- Descargado:
  - Tres registros de presión y temperatura (`PT Survey`).
  - Un registro `Triple Combo` de 46.949.312 bytes.
- No descargado: `USIT` (369.825.812 bytes; 180 MB comprimidos), `Sonic Scanner` de 8,5 pulgadas (1.159.119.444 bytes) y `Sonic Scanner` de 12,25 pulgadas (3.537.934.996 bytes). El servidor cortó la extracción del USIT; se documenta para una segunda fase.

## 6. Equinor Volve

- Fuente oficial: https://www.equinor.com/energy/volve-data-sharing
- Espejo usado: https://huggingface.co/datasets/oskrgab/petrodb-raw-volve
- Licencia: **Equinor Open Data Licence**. Permite uso y adaptación con atribución; **no permite revender**. Atribución: Equinor y los socios de la licencia Volve (ExxonMobil Exploration & Production Norway AS y Bayerngas Norge AS).
- Cita: Equinor y socios de la licencia Volve. *Volve Data Village*. Equinor Open Data Licence.
- Descargado: **137 archivos `.DLIS`** del espejo, organizados por pozo y tipo de registro. El espejo completo tiene **607 archivos DLIS (6.139.462.948 bytes)**; este corpus conserva una parte, no el conjunto completo. Los registros de integridad `AC-AIMG-CCL-GR` de F-11 B se intentaron aparte, pero el servidor entregó el archivo con una velocidad de ~9 KB/s; no se incluyeron.
- Qué aporta: escala, varios pozos, codificación Latin-1 en algunos archivos, frames de producción, integridad y petrofísica, y muchos canales por archivo. Es el grupo más cercano a un DLIS de campo convencional y el más útil para probar el rendimiento del lector.

## 7. IODP Expedition 390, Hole U1557D

- Fuente: IODP LogDB, Lamont-Doherty Earth Observatory (LDEO).
- Página del pozo: https://mlp.ldeo.columbia.edu/data/iodp-usio/exp390/U1557D/
- Archivo: `390-U1557D_TripleCombo_011PUP.DLIS` (11.532.972 bytes).
- URL directa: https://mlp.ldeo.columbia.edu/data/iodp-usio/exp390/U1557D/dlis/original/390-U1557D_TripleCombo_011PUP.DLIS
- SHA-256: `32fee639a4ec0f7fb4edb0ab56f3aee023f71cf33791f1a2dc23e5aa7e8a3a3e`.
- Licencia: **CC0 1.0**; DOI [10.5281/zenodo.10558436](https://doi.org/10.5281/zenodo.10558436).
- Cita: Coggon, R. M. et al. (2024). *IODP Expedition 390, Hole U1557D - Well Logging Data*. Zenodo.
- Qué aporta: registro original de wireline con sarta `MSS/HLDS/HRLA/HNGS/EDTC-B`; el grupo `60B` contiene `HSGR`, `HCGR`, `HTHO`, `HURA`, `HFK`, ratios y espectros. Es el primer caso espectral real del corpus.
- Verificación: `dlisio==1.0.5` y el lector Rust abren el archivo; 5 grupos, 8.369 filas y 555 canales. El cotejo de la primera fila está en `docs/canales-petrofisicos.md`.

## 8. Illinois Basin – Decatur Project (evaluado, no descargado)

- Fuente: EDX / National Energy Technology Laboratory.
- URL: https://edx.netl.doe.gov/dataset/illinois-state-geological-survey-isgs-illinois-basin-decatur-project-ibdp-well-information
- Licencia: **CC BY-SA** (según EDX); DOI [10.18141/1854144](https://doi.org/10.18141/1854144).
- Contenido: ZIP de 4.593.990.724 bytes con información de tres pozos (CCS1, VW1, GM1), incluidos DLIS, LAS, XLS y PDF.
- Estado: **no descargado**. El servidor no acepta peticiones por rangos y la velocidad observada fue de ~0,17 MB/s con 12 conexiones; descargar 4,6 GB habría requerido varias horas. Se deja registrado para una segunda fase.
- Copia curada: https://co2datashare.org/dataset/illinois-basin-decatur-project-dataset (307,4 MiB; puede contener LAS en lugar de DLIS).

## 9. Otras fuentes evaluadas

| Fuente | Qué ofrece | Acceso / licencia | Estado |
| --- | --- | --- | --- |
| [NOPIMS, Australia](https://www.ga.gov.au/nopims) | Pozos offshore, registros digitales e informes | Público; CC BY 4.0 para la colección | No descargado; requiere navegación/selector |
| [PEPS South Australia](https://energymining.sa.gov.au/industry/energy-resources/data-centre/well-data/digital-logs) | Unos 3.600 pozos; desde 1999 predominan DLIS | Descarga gratuita pozo por pozo; verificar términos | No descargado; requiere navegación |
| [BOEM/BSEE, EE. UU.](https://www.data.boem.gov/Other/FileRequestSystem/FRSGroups.aspx) | Archivos crudos LAS, DLIS y LIS | Público; sistema de solicitud | No descargado |
| [UK NDR](https://ndr.nstauthority.co.uk/) | Miles de pozos del Mar del Norte | Registro y aprobación; OGA Licence | No descargado |
| [NLOG, Países Bajos](https://www.nlog.nl/en/boreholes) | Registros digitales | Público; la página declara **LIS/LAS**, no DLIS | Descartado para este corpus DLIS |
| [Open Well Data](https://openwelldata.org/datasets/) | Catálogo de 507 fuentes públicas | Cada fuente conserva su licencia | Usado como índice, no como repositorio |

## 10. Regla de atribución

Si se publica una figura, tabla o derivado:

1. Citar el DOI o la URL de la fuente.
2. Indicar la licencia y si se modificó el archivo.
3. Para Volve, atribuir a Equinor y a los socios de la licencia; no revender.
4. Para Utah FORGE y Fallon, citar el DOI y la licencia CC BY 4.0.
5. Para IODP U1557D, citar el DOI `10.5281/zenodo.10558436` y la licencia CC0 1.0.
6. Para `dlisio`, citar el proyecto y su licencia LGPL-3.0.
7. No publicar el archivo original del semillero sin autorización del proveedor.
