#!/usr/bin/env python3
"""Descarga un archivo grande con peticiones HTTP por rangos en paralelo.

Uso:
    python3 descarga_paralela.py URL DESTINO [--conexiones 12]

Guarda el archivo en DESTINO.part, verifica el tamaño y lo renombra. Calcula
SHA-256 y escribe un JSON de procedencia junto al archivo.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

CHUNK = 8 * 1024 * 1024


def head_size(url: str) -> int:
    request = Request(url, method="HEAD")
    with urlopen(request, timeout=60) as response:
        return int(response.headers["Content-Length"])


def fetch_range(url: str, start: int, end: int, attempts: int = 6) -> bytes:
    expected = end - start + 1
    for attempt in range(1, attempts + 1):
        try:
            request = Request(url, headers={"Range": f"bytes={start}-{end}"})
            with urlopen(request, timeout=120) as response:
                data = response.read()
            if len(data) != expected:
                raise RuntimeError(f"rango {start}-{end}: {len(data)} de {expected} bytes")
            return data
        except (HTTPError, URLError, TimeoutError, RuntimeError) as error:
            if attempt == attempts:
                raise
            wait = min(30, 2**attempt)
            print(f"reintento {attempt}/{attempts} en {wait}s: {error}", flush=True)
            time.sleep(wait)
    raise AssertionError("inalcanzable")


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as file:
        for block in iter(lambda: file.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("url")
    parser.add_argument("destino", type=Path)
    parser.add_argument("--conexiones", type=int, default=12)
    args = parser.parse_args()

    total = head_size(args.url)
    partial = args.destino.with_suffix(args.destino.suffix + ".part")
    args.destino.parent.mkdir(parents=True, exist_ok=True)
    print(f"{total} bytes; {args.conexiones} conexiones; destino {args.destino}", flush=True)

    with partial.open("wb") as file:
        file.truncate(total)

    ranges = [(start, min(start + CHUNK - 1, total - 1)) for start in range(0, total, CHUNK)]
    started = time.monotonic()
    completed = 0
    with ThreadPoolExecutor(max_workers=args.conexiones) as pool:
        futures = {
            pool.submit(fetch_range, args.url, start, end): (start, end)
            for start, end in ranges
        }
        for future in as_completed(futures):
            data = future.result()
            start, _ = futures[future]
            with partial.open("r+b") as file:
                file.seek(start)
                file.write(data)
            completed += len(data)
            elapsed = max(time.monotonic() - started, 0.001)
            print(
                f"{completed * 100 / total:5.1f}%  {completed / 1e6:8.1f}/{total / 1e6:.1f} MB  "
                f"{completed / elapsed / 1e6:.2f} MB/s",
                flush=True,
            )

    if partial.stat().st_size != total:
        raise RuntimeError("el archivo descargado no coincide con Content-Length")
    digest = sha256_file(partial)
    partial.replace(args.destino)
    manifest = {
        "url": args.url,
        "archivo": str(args.destino),
        "bytes": total,
        "sha256": digest,
        "fecha_utc": datetime.now(timezone.utc).isoformat(),
        "conexiones": args.conexiones,
    }
    args.destino.with_suffix(args.destino.suffix + ".json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n"
    )
    print(f"completo: {digest}", flush=True)


if __name__ == "__main__":
    main()
