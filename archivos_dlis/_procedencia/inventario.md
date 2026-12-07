# Inventario del corpus DLIS

Generado: `2026-12-05T15:59:55.733939+00:00`  
Lector: `dlisio==1.0.5`  
Archivos: **304** · bytes: **2,018,802,645**

## Por fuente

| Grupo | Archivos | Bytes | Lógicos | Marcos | Canales | Filas | Errores | Fuente / licencia |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `dlisio-pruebas` | 158 | 641,657 | 145 | 86 | 453 | 3,305 | 32 | Equinor/dlisio, datos de prueba del lector RP66 v1 · Repositorio LGPL-3.0; conservar atribución |
| `fallon-forge-21-31` | 4 | 51,854,364 | 4 | 12 | 435 | 183,570 | 0 | Fallon FORGE, pozo 21-31, registros de wireline · CC BY 4.0; DOI 10.15121/1452767 |
| `iodp-exp390-u1557d` | 1 | 11,532,972 | 1 | 5 | 555 | 8,369 | 0 | IODP Expedition 390, Hole U1557D, registros de wireline con HNGS · CC0 1.0; DOI 10.5281/zenodo.10558436 |
| `original` | 1 | 34,497,862 | 47 | 47 | 302 | 309,661 | 0 | Archivo de trabajo del semillero, suministrado para el caso de aceptación · No redistribuir sin autorización del proveedor |
| `utah-forge-16a-78-32` | 1 | 5,406,508 | 0 | 0 | 0 | 0 | 1 | Utah FORGE, pozo 16A(78)-32, registros de Schlumberger · CC BY 4.0; DOI 10.15121/1777912 |
| `utah-forge-58-32` | 2 | 158,232,512 | 2 | 2 | 45 | 45,038 | 0 | Utah FORGE, pozo 58-32, registros FMI de Schlumberger · CC BY 4.0; DOI 10.15121/1464529 |
| `volve` | 137 | 1,756,636,770 | 138 | 233 | 13435 | 3,448,950 | 0 | Equinor Volve Data Village, registros de pozo · Equinor Open Data Licence; atribución, sin reventa |

## Perfil técnico

- Archivos con canales multidimensionales: **46** (54 frames).
- Archivos con más de un archivo lógico: **17**.
- Archivos con algún frame de índice `TIME`: **5**.
- Archivos con frames cifrados: **0**.
- Tipos de índice observados: `BOREHOLE-DEPTH` (141), `None` (80), `TIME` (5), `DECREASING` (2).
- Representaciones observadas: `FSINGL` (147), `UNORM` (46), `FDOUBL` (42), `ASCII` (41), `26` (13), `SNORM` (11), `FSHORT` (9), `UVARI` (6), `SSHORT` (5), `IDENT` (5), `OBJREF` (5), `OBNAME` (5), `ISINGL` (4), `CDOUBL` (4), `FSING1` (4), `FSING2` (4), `ORIGIN` (4), `25` (3), `27` (3), `ATTREF` (3), `CSINGL` (3), `DTIME` (3), `FDOUB1` (3), `FDOUB2` (3), `STATUS` (3), `UNITS` (3), `VSINGL` (3).
- Archivo más grande: `volve/Well_logs_pr_WELL/15_9-F-1 A/02.LWD_EWL/WL_RAW_AAC_MWD_2.DLIS` (288,142,178 bytes).
- Grupos de archivos con SHA-256 idéntico: **1** (2 archivos).
  - `bc84a0a4998835ab…`: `volve/Well_logs_pr_WELL/15_9-F-1 C/10.PRODUCTION LOGS/RAW/WL_RAW_PROD_CAL-CCL-ELEM-FLOW-GR_2014-11-28_12.DLIS`, `volve/Well_logs_pr_WELL/15_9-F-1 C/10.PRODUCTION LOGS/RAW/WL_RAW_PROD_CAL-CCL-ELEM-FLOW-GR_2014-11-28_7.DLIS`

## Errores y límites

Los siguientes archivos no se pudieron abrir completos con `dlisio`; pueden ser casos de prueba rotos a propósito o formatos aún no cubiertos.

| Archivo | Error |
| --- | --- |
| `dlisio-pruebas/data/chap2/3lr-in-vr-one-encrypted.dlis` | RuntimeError: Problem: error parsing object set descriptor: expected SET, RSET or RDSET, was attribute (00100010) Where: core.parse_objects: Construct object sets Severity: critical Action taken: Set is skipped |
| `dlisio-pruebas/data/chap2/attrs-inconsistency-type-pred.dlis` | RuntimeError: Problem: error parsing object set descriptor: expected SET, RSET or RDSET, was invariant attribute (01001001) Where: core.parse_objects: Construct object sets Severity: critical Action taken: Set is skipped |
| `dlisio-pruebas/data/chap2/incomplete-vr.dlis` | RuntimeError: found [0xFF 0x01] but len field not intact, file may be corrupted |
| `dlisio-pruebas/data/chap2/lf-lrs-inconsistency.dlis` | RuntimeError: Problem: End of logical file, but last logical record segment expects successor Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 296 (dec), Logical Record tell: 124 (dec), Logical Record Segment tell: 204 (dec) |
| `dlisio-pruebas/data/chap2/lf-truncated-after-lrsh.dlis` | RuntimeError: Problem: File truncated in Logical Record Segment Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 415 (dec), Logical Record tell: 0 (dec), Logical Record Segment tell: 124 (dec) |
| `dlisio-pruebas/data/chap2/old-vr.dlis` | RuntimeError: searched 184 bytes from offset 80 (dec), but could not find visible record envelope pattern [0xFF 0x01] |
| `dlisio-pruebas/data/chap2/padbytes-bad.dlis` | RuntimeError: Problem: bad segment trim: trim size (which is 114) >= segment.size() (which is 100) Where: dlis::extract: Reading raw bytes from record Severity: critical Action taken: Record is skipped Debug info: Physical tell (end of the record): 188 (dec) |
| `dlisio-pruebas/data/chap2/truncated-after-lrsh.dlis` | RuntimeError: Problem: File truncated in Logical Record Segment Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 227 (dec), Logical Record tell: 100 (dec), Logical Record Segment tell: 144 (dec) |
| `dlisio-pruebas/data/chap2/truncated-in-iflr.dlis` | RuntimeError: Problem: File truncated in Logical Record Segment Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 415 (dec), Logical Record tell: 0 (dec), Logical Record Segment tell: 332 (dec) |
| `dlisio-pruebas/data/chap2/truncated-in-lrsh-vr-over.dlis` | RuntimeError: Problem: File truncated in Logical Record Header Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 186 (dec), Logical Record tell: 100 (dec), Logical Record Segment tell: 100 (dec) |
| `dlisio-pruebas/data/chap2/truncated-in-lrsh.dlis` | RuntimeError: Problem: rp66: unexpected EOF when reading record - got 3 bytes, expected there to be 41 more Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 187 (dec), Logical Record tell: 100 (dec), Logical Record Segment tell: 100 (dec) |
| `dlisio-pruebas/data/chap2/truncated-in-second-lr.dlis` | RuntimeError: Problem: File truncated in Logical Record Segment Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 227 (dec), Logical Record tell: 100 (dec), Logical Record Segment tell: 144 (dec) |
| `dlisio-pruebas/data/chap2/truncated-lr-no-lrs-in-vr.dlis` | RuntimeError: Problem: rp66: unexpected EOF when reading record - got 0 bytes, expected there to be 38 more Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 226 (dec), Logical Record tell: 0 (dec), Logical Record Segment tell: 142 (dec) |
| `dlisio-pruebas/data/chap2/truncated-lr-no-lrs-vr-over.dlis` | RuntimeError: Problem: Reached EOF, but last logical record segment expects successor Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 226 (dec), Logical Record tell: 0 (dec), Logical Record Segment tell: 142 (dec) |
| `dlisio-pruebas/data/chap2/truncated-on-full-lr.dlis` | RuntimeError: Problem: rp66: unexpected EOF when reading record - got 0 bytes, expected there to be 44 more Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 184 (dec), Logical Record tell: 100 (dec), Logical Record Segment tell: 100 (dec) |
| `dlisio-pruebas/data/chap2/wrong-lrhs.dlis` | RuntimeError: Problem: rp66: Incorrect format version in Visible Record 2 Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 116 (dec), Logical Record tell: 0 (dec), Logical Record Segment tell: 32 (dec) |
| `dlisio-pruebas/data/chap2/zeroed-in-1st-lr.dlis` | RuntimeError: Problem: Too short logical record. Length can't be less than 4, but was 0 Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 188 (dec), Logical Record tell: 100 (dec), Logical Record Segment tell: 100 (dec) |
| `dlisio-pruebas/data/chap2/zeroed-in-2nd-lr.dlis` | RuntimeError: Problem: rp66: Incorrect format version in Visible Record 2 Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 232 (dec), Logical Record tell: 144 (dec), Logical Record Segment tell: 144 (dec) |
| `dlisio-pruebas/data/chap3/explicit/broken-in-set.dlis` | RuntimeError: Problem: error parsing object set descriptor: expected SET, RSET or RDSET, was absent attribute (00000000) Where: core.parse_objects: Construct object sets Severity: critical Action taken: Set is skipped |
| `dlisio-pruebas/data/chap3/implicit/fdata-broken-obname.dlis` | RuntimeError: Problem: fdata record corrupted, error on reading obname Where: dlis::findfdata: Indexing implicit records Severity: critical Action taken: Record is skipped Debug info: Physical tell (end of the record): 112 (dec) |
| `dlisio-pruebas/data/chap4-7/eflr/frames-and-channels/2-channels-same-sign-diff-content.dlis` | AttributeError: 'NoneType' object has no attribute 'name' |
| `dlisio-pruebas/data/chap4-7/eflr/frames-and-channels/channel-missing.dlis` | AttributeError: 'NoneType' object has no attribute 'name' |
| `dlisio-pruebas/data/chap4-7/iflr/broken-utf8-ascii.dlis` | RuntimeError: Problem: rp66: unexpected EOF when reading record - got 0 bytes, expected there to be 16 more Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 342 (dec), Logical Record tell: 258 (dec), Logical Record Segment tell: 258 (dec) |
| `dlisio-pruebas/data/chap4-7/many-logical-files-error-in-last.dlis` | RuntimeError: Problem: File truncated in Logical Record Segment Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 2103 (dec), Logical Record tell: 638 (dec), Logical Record Segment tell: 766 (dec) |
| `dlisio-pruebas/data/chap4-7/many-logical-files-unnamed-fileheader.dlis` | AttributeError: 'NoneType' object has no attribute 'name' |
| `dlisio-pruebas/data/chap4-7/many-logical-files.dlis` | AttributeError: 'NoneType' object has no attribute 'name' |
| `dlisio-pruebas/data/tif/irregular/misalignment.dlis` | RuntimeError: Problem: rp66: Incorrect format version in Visible Record 4 Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 394 (dec), Logical Record tell: 238 (dec), Logical Record Segment tell: 238 (dec) |
| `dlisio-pruebas/data/tif/irregular/padding.dlis` | RuntimeError: Problem: file corrupt: head.type == head.next == head.prev == 0. File might be padded. Where: dlis::load: Testing logical eof Severity: critical Action taken: Load is suspended Debug info: Physical tell: 696 (dec) |
| `dlisio-pruebas/data/tif/irregular/suls.dlis` | RuntimeError: Problem: rp66: Incorrect format version in Visible Record 4 Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 392 (dec), Logical Record tell: 236 (dec), Logical Record Segment tell: 236 (dec) |
| `dlisio-pruebas/data/tif/layout/truncated-after-header.dlis` | RuntimeError: Problem: tapeimage: unexpected EOF when reading record - got 0 bytes, expected there to be 60 more Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 328 (dec), Logical Record tell: 180 (dec), Logical Record Segment tell: 180 (dec) |
| `dlisio-pruebas/data/tif/layout/truncated-in-data.dlis` | RuntimeError: Problem: File truncated in Logical Record Segment Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 315 (dec), Logical Record tell: 124 (dec), Logical Record Segment tell: 180 (dec) |
| `dlisio-pruebas/data/tif/layout/truncated-in-header.dlis` | RuntimeError: Problem: tapeimage: unexpected EOF when reading header - got 8 bytes Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 324 (dec), Logical Record tell: 180 (dec), Logical Record Segment tell: 180 (dec) |
| `utah-forge-16a-78-32/16A(78)-32 Schlumberger/Wireline Field Data/Dec 2 Logging TD at 7085 feet/UnivUtah_Forge-16A-78-32_R3A_USIT_Main_.dlis` | RuntimeError: Problem: File truncated in Logical Record Segment Where: dlis::findoffsets (indexing logical file) Severity: critical Action taken: Indexing is suspended at last valid Logical Record Debug info: Physical tell: 5406675 (dec), Logical Record tell: 5392232 (dec), Logical Record Segment tell: 5403956 (dec) |

## Cómo se generó

```sh
PYTHONPATH=/tmp/opencode/semillero-baseline python3 -B archivos_dlis/_procedencia/inventariar.py
```

El inventario lee metadatos e índices; no extrae ni modifica las curvas. Los conteos de filas usan `fdata_index`, no una decodificación completa de los valores.
