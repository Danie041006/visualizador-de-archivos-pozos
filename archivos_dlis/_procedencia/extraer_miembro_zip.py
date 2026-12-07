#!/usr/bin/env python3
"""Extrae un miembro .dlis de un ZIP remoto bajando solo su tramo comprimido.

Uso:
    python3 extraer_miembro_zip.py URL RUTA_DENTRO_DEL_ZIP DESTINO

El ZIP no se descarga completo. Se lee el índice central, se localiza el
encabezado local del miembro, se bajan sus bytes comprimidos en bloques
paralelos y se verifica tamaño y CRC-32 antes de escribir el destino.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import struct
import time
import zlib
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

from remotezip import RemoteZip

CHUNK = 8 * 1024 * 1024
LOCAL_HEADER = struct.Struct("<IHHHHHIIIHH")


def fetch_range(url: str, start: int, end: int, attempts: int = 8) -> bytes:
    expected = end - start + 1
    for attempt in range(1, attempts + 1):
        try:
            request = Request(url, headers={"Range": f"bytes={start}-{end}"})
            with urlopen(request, timeout=180) as response:
                data = response.read()
            if len(data) != expected:
                raise RuntimeError(f"{start}-{end}: {len(data)} de {expected} bytes")
            return data
        except (HTTPError, URLError, TimeoutError, RuntimeError) as error:
            if attempt == attempts:
                raise
            wait = min(30, 2**attempt)
            print(f"reintento {attempt}/{attempts} en {wait}s: {error}", flush=True)
            time.sleep(wait)
    raise AssertionError("inalcanzable")


def download_compressed(url: str, start: int, length: int, path: Path, connections: int) -> None:
    ranges = [(start + offset, start + min(offset + CHUNK, length) - 1) for offset in range(0, length, CHUNK)]
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    try:
        os.ftruncate(fd, length)
        completed = 0
        began = time.monotonic()
        with ThreadPoolExecutor(max_workers=connections) as pool:
            futures = {
                pool.submit(fetch_range, url, chunk_start, chunk_end): (chunk_start - start, chunk_end)
                for chunk_start, chunk_end in ranges
            }
            for future in as_completed(futures):
                offset, chunk_end = futures[future]
                data = future.result()
                os.pwrite(fd, data, offset)
                completed += len(data)
                elapsed = max(time.monotonic() - began, 0.001)
                print(
                    f"{completed * 100 / length:5.1f}%  {completed / 1e6:8.1f}/{length / 1e6:.1f} MB  "
                    f"{completed / elapsed / 1e6:.2f} MB/s",
                    flush=True,
                )
    finally:
        os.close(fd)


def crc_and_size(path: Path) -> tuple[int, int]:
    checksum = 0
    size = 0
    with path.open("rb") as file:
        for block in iter(lambda: file.read(1024 * 1024), b""):
            checksum = zlib.crc32(block, checksum)
            size += len(block)
    return checksum & 0xFFFFFFFF, size


def decompress_member(
    compressed: Path, destination: Path, method: int, expected_crc: int, expected_size: int
) -> str:
    checksum = 0
    written = 0
    destination.parent.mkdir(parents=True, exist_ok=True)
    with compressed.open("rb") as source, destination.open("wb") as target:
        if method == 8:
            decompressor = zlib.decompressobj(-15)
            for block in iter(lambda: source.read(1024 * 1024), b""):
                data = decompressor.decompress(block)
                target.write(data)
                checksum = zlib.crc32(data, checksum)
                written += len(data)
            tail = decompressor.flush()
            target.write(tail)
            checksum = zlib.crc32(tail, checksum)
            written += len(tail)
        elif method == 0:
            for block in iter(lambda: source.read(1024 * 1024), b""):
                target.write(block)
                checksum = zlib.crc32(block, checksum)
                written += len(block)
        else:
            raise RuntimeError(f"método de compresión ZIP no soportado: {method}")
    checksum &= 0xFFFFFFFF
    if written != expected_size:
        raise RuntimeError(f"tamaño descomprimido {written} != {expected_size}")
    if checksum != expected_crc:
        raise RuntimeError(f"CRC-32 {checksum:08x} != {expected_crc:08x}")
    digest = hashlib.sha256(destination.read_bytes()).hexdigest()
    return digest


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("url")
    parser.add_argument("miembro")
    parser.add_argument("destino", type=Path)
    parser.add_argument("--conexiones", type=int, default=8)
    args = parser.parse_args()

    args.destino.parent.mkdir(parents=True, exist_ok=True)
    with RemoteZip(args.url) as archive:
        info = archive.getinfo(args.miembro)
    print(
        f"{args.miembro}: {info.file_size} bytes, {info.compress_size} comprimidos, método {info.compress_type}",
        flush=True,
    )

    header = fetch_range(args.url, info.header_offset, info.header_offset + LOCAL_HEADER.size - 1)
    (
        signature, _version, _flags, local_method, _mtime, _mdate, _crc,
        _compressed, _uncompressed, name_length, extra_length,
    ) = LOCAL_HEADER.unpack(header)
    if signature != 0x04034B50:
        raise RuntimeError("firma de encabezado local ZIP inesperada")
    if local_method != info.compress_type:
        raise RuntimeError(f"método local {local_method} != central {info.compress_type}")
    data_start = info.header_offset + LOCAL_HEADER.size + name_length + extra_length
    print(f"datos comprimidos desde 0x{data_start:X}", flush=True)

    compressed = args.destino.with_suffix(args.destino.suffix + ".zipentry")
    download_compressed(args.url, data_start, info.compress_size, compressed, args.conexiones)
    try:
        digest = decompress_member(
            compressed, args.destino, info.compress_type, info.CRC, info.file_size
        )
    finally:
        compressed.unlink(missing_ok=True)

    manifest = {
        "url": args.url,
        "miembro": args.miembro,
        "archivo": str(args.destino),
        "bytes": info.file_size,
        "comprimido": info.compress_size,
        "metodo": info.compress_type,
        "crc32": f"{info.CRC:08x}",
        "sha256": digest,
        "fecha_utc": datetime.now(timezone.utc).isoformat(),
        "verificado_crc32": True,
    }
    manifest_path = args.destino.with_suffix(args.destino.suffix + ".json")
    manifest_path.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
    print(f"completo: {digest} -> {args.destino}", flush=True)


if __name__ == "__main__":
    main()
