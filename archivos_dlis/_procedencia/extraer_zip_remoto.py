#!/usr/bin/env python3
"""Extrae solo los .dlis de un ZIP remoto usando peticiones HTTP por rangos.

Uso:
    python3 extraer_zip_remoto.py URL DESTINO [--max-mb N] [--solo PATRON]

El ZIP no se descarga completo: remotezip lee el índice central y pide los
bytes comprimidos de cada miembro elegido. Guarda un JSON con la procedencia.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import zlib
from datetime import datetime, timezone
from pathlib import Path

from remotezip import RemoteZip


def sha256_stream(stream) -> str:
    digest = hashlib.sha256()
    for block in iter(lambda: stream.read(1024 * 1024), b""):
        digest.update(block)
    return digest.hexdigest()


def crc32_file(path: Path) -> str:
    checksum = 0
    with path.open("rb") as file:
        for block in iter(lambda: file.read(1024 * 1024), b""):
            checksum = zlib.crc32(block, checksum)
    return f"{checksum & 0xffffffff:08x}"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("url")
    parser.add_argument("destino", type=Path)
    parser.add_argument("--max-mb", type=float, default=100.0)
    parser.add_argument("--solo", default="")
    args = parser.parse_args()

    args.destino.mkdir(parents=True, exist_ok=True)
    manifest = args.destino / "_extraidos.json"
    previous = json.loads(manifest.read_text()) if manifest.exists() else {}
    registro = {
        "url": args.url,
        "destino": str(args.destino),
        "fecha_utc": datetime.now(timezone.utc).isoformat(),
        "max_mb_comprimido": args.max_mb,
        "miembros": {m["miembro"]: m for m in previous.get("miembros", [])},
        "omitidos": {m["miembro"]: m for m in previous.get("omitidos", [])},
    }

    with RemoteZip(args.url) as archive:
        elegidos = []
        for name in archive.namelist():
            if not name.lower().endswith(".dlis"):
                continue
            if args.solo and args.solo not in name:
                continue
            info = archive.getinfo(name)
            if info.compress_size > args.max_mb * 1024 * 1024:
                print(f"omitido por tamaño: {info.compress_size / 1e6:.1f} MB {name}")
                registro["omitidos"][name] = {
                    "miembro": name,
                    "bytes": info.file_size,
                    "comprimido": info.compress_size,
                    "motivo": f"supera --max-mb {args.max_mb:g}",
                }
                continue
            elegidos.append((name, info))

        for name, info in sorted(elegidos):
            relative = Path(name)
            # Evita rutas absolutas o componentes "..".
            relative = Path(*[part for part in relative.parts if part not in ("", ".", "..")])
            destination = args.destino / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            with archive.open(name) as source, destination.open("wb") as target:
                shutil.copyfileobj(source, target, length=1024 * 1024)
            with destination.open("rb") as saved:
                digest = sha256_stream(saved)
            checksum = crc32_file(destination)
            expected = f"{info.CRC:08x}"
            if checksum != expected:
                raise RuntimeError(f"CRC-32 no coincide: {checksum} != {expected} en {name}")
            member = {
                "miembro": name,
                "archivo": str(destination),
                "bytes": destination.stat().st_size,
                "comprimido": info.compress_size,
                "crc32": expected,
                "sha256": digest,
                "verificado_crc32": True,
            }
            registro["miembros"][name] = member
            print(f"{destination} ({member['bytes']} bytes, SHA-256 {digest})")

    registro["miembros"] = sorted(registro["miembros"].values(), key=lambda m: m["miembro"])
    registro["omitidos"] = sorted(registro["omitidos"].values(), key=lambda m: m["miembro"])
    manifest.write_text(json.dumps(registro, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(registro['miembros'])} archivos; procedencia en {manifest}")


if __name__ == "__main__":
    main()
