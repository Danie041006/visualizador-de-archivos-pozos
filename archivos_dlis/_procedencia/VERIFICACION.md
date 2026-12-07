# Verificación del corpus

Fecha: **2026-12-05**.

## Resultado

- Archivos `.dlis`: **304**.
- Bytes: **2.018.802.645** (≈ 1,88 GiB).
- Huellas SHA-256 comprobadas: **304 / 304 OK**.
- Miembros extraídos de ZIP con CRC-32 comprobado: **7 / 7 OK**.
- Inventario con `dlisio==1.0.5`: **304 archivos**, **391 frames detectados** (385 en archivos completos), **15.225 canales**, **3.998.893 filas**.
- Errores de lectura: **33** (32 casos negativos intencionales de `dlisio` y 1 USIT truncado en el origen).

## Comandos

Desde la raíz del proyecto:

```sh
find archivos_dlis -type f -iname '*.dlis' | wc -l
sha256sum -c archivos_dlis/_procedencia/SHA256SUMS
PYTHONPATH=/tmp/opencode/semillero-baseline \
  python3 -B archivos_dlis/_procedencia/inventariar.py
```

Resultado observado de `sha256sum -c`:

```text
304 archivos: OK
0 fallos
```

## Huella del original

```text
0719146139a88d770e93836595fbab77c25086008abfc87588782853b0cffbf6  1API_0001__PR_1API_0001__PR.dlis
```

## CRC-32 de los ZIP

Los manifiestos `_extraidos.json` de Utah FORGE 58-32, Utah FORGE 16A y Fallon guardan el CRC-32 que declara el ZIP. Los 7 archivos extraídos coinciden con ese valor. La comprobación se hizo sobre el archivo final, no sobre el ZIP completo.

## Notas

- El DLIS espectral de IODP U1557D se descargó directo del LogDB; su SHA-256 `32fee639a4ec0f7fb4edb0ab56f3aee023f71cf33791f1a2dc23e5aa7e8a3a3e` quedó en `SHA256SUMS`. No viene de un ZIP, por eso no tiene CRC-32 de miembro.
- El archivo USIT de Utah FORGE 16A tiene el CRC-32 correcto del ZIP, pero `dlisio` lo considera truncado. Se conserva como caso negativo real.
- Los 32 errores de `dlisio-pruebas` son archivos rotos a propósito por el proyecto `dlisio`; no son fallos de la descarga.
- El inventario lee metadatos e índices; no decodifica todas las curvas ni modifica los archivos.
- Los archivos que se omitieron por tamaño o por cortes del servidor están documentados en `FUENTES.md` y en los manifiestos `_extraidos.json`.
