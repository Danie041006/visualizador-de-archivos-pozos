#!/usr/bin/env python3
"""Inventario reproducible de los DLIS guardados en archivos_dlis/.

Genera:
  - inventario-dlis.csv: una fila por archivo.
  - inventario-marcos.csv: una fila por frame lógico.
  - inventario.md: resumen legible y errores.
  - inventario.json: detalle completo.

No extrae curvas ni modifica los archivos.
"""

from __future__ import annotations

import csv
import hashlib
import json
from collections import Counter, defaultdict
from datetime import datetime, timezone
from pathlib import Path

import dlisio
from dlisio import dlis

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "_procedencia"
DLISIO_VERSION = getattr(dlisio, "__version__", "desconocida")
REPRESENTATIONS = {
    1: "FSHORT", 2: "FSINGL", 3: "FSING1", 4: "FSING2", 5: "ISINGL",
    6: "VSINGL", 7: "FDOUBL", 8: "FDOUB1", 9: "FDOUB2", 10: "CSINGL",
    11: "CDOUBL", 12: "SSHORT", 13: "SNORM", 14: "UNORM", 15: "UVARI",
    16: "IDENT", 17: "ASCII", 18: "DTIME", 19: "ORIGIN", 20: "OBNAME",
    21: "OBJREF", 22: "ATTREF", 23: "STATUS", 24: "UNITS",
}


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as file:
        for block in iter(lambda: file.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def group_of(path: Path) -> str:
    relative = path.relative_to(ROOT)
    return relative.parts[0] if len(relative.parts) > 1 else "original"


def source_metadata() -> dict[str, dict]:
    path = OUT / "fuentes.json"
    if not path.exists():
        return {}
    return json.loads(path.read_text())


def inspect(path: Path) -> tuple[dict, list[dict]]:
    row = {
        "grupo": group_of(path),
        "archivo": str(path.relative_to(ROOT)),
        "bytes": path.stat().st_size,
        "sha256": sha256_file(path),
        "logicos": "",
        "marcos": "",
        "canales": "",
        "filas": "",
        "tipos_indice": "",
        "representaciones": "",
        "unidades": "",
        "canales_multidimensionales": "",
        "marcos_cifrados": "",
        "estado": "ok",
        "error": "",
    }
    frames: list[dict] = []
    try:
        with dlis.load(str(path)) as files:
            row["logicos"] = len(files)
            total_frames = total_channels = total_rows = 0
            multidimensional = encrypted_frames = 0
            index_types: set[str] = set()
            reprs: set[str] = set()
            units: set[str] = set()
            for logical_number, logical in enumerate(files, 1):
                total_frames += len(logical.frames)
                total_channels += len(logical.channels)
                for frame in logical.frames:
                    offsets = logical.fdata_index.get(frame.fingerprint, ())
                    rows = len(offsets)
                    total_rows += rows
                    index_types.add(str(frame.index_type))
                    channel_names = [ch.name for ch in frame.channels]
                    frame_units = sorted({str(ch.units) for ch in frame.channels if ch.units})
                    frame_reprs = sorted({REPRESENTATIONS.get(ch.reprc, str(ch.reprc)) for ch in frame.channels})
                    dimensions = sorted({tuple(ch.dimension) for ch in frame.channels})
                    has_dimensions = any(
                        len(ch.dimension) > 1 or (ch.dimension and ch.dimension[0] > 1)
                        for ch in frame.channels
                    )
                    multidimensional += int(has_dimensions)
                    encrypted_frames += int(bool(frame.encrypted))
                    reprs.update(frame_reprs)
                    units.update(frame_units)
                    frames.append(
                        {
                            "archivo": str(path.relative_to(ROOT)),
                            "logico": logical_number,
                            "marco": frame.name,
                            "indice": frame.index,
                            "tipo_indice": frame.index_type,
                            "direccion": frame.direction,
                            "espaciado": frame.spacing,
                            "filas": rows,
                            "canales": len(frame.channels),
                            "nombres_canales": " | ".join(channel_names),
                            "representaciones": " | ".join(frame_reprs),
                            "unidades": " | ".join(frame_units),
                            "dimensiones": " | ".join(str(d) for d in dimensions),
                            "multidimensional": has_dimensions,
                        }
                    )
            row["marcos"] = total_frames
            row["canales"] = total_channels
            row["filas"] = total_rows
            row["tipos_indice"] = " | ".join(sorted(index_types))
            row["representaciones"] = " | ".join(sorted(reprs))
            row["unidades"] = " | ".join(sorted(units))
            row["canales_multidimensionales"] = multidimensional
            row["marcos_cifrados"] = encrypted_frames
    except Exception as error:  # Los archivos de prueba incluyen casos rotos a propósito.
        row["estado"] = "error"
        row["error"] = f"{type(error).__name__}: {error}"[:500]
    return row, frames


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    dlisio.common.set_encodings(["utf-8", "latin1"])
    sources = source_metadata()
    paths = sorted(
        (path for path in ROOT.rglob("*") if path.is_file() and path.suffix.lower() == ".dlis"),
        key=lambda path: str(path).lower(),
    )
    rows, all_frames = [], []
    for number, path in enumerate(paths, 1):
        print(f"[{number}/{len(paths)}] {path.relative_to(ROOT)}", flush=True)
        row, frames = inspect(path)
        source = sources.get(row["grupo"], {})
        row["fuente"] = source.get("fuente", "")
        row["url"] = source.get("url", "")
        row["licencia"] = source.get("licencia", "")
        rows.append(row)
        all_frames.extend(frames)

    with (OUT / "inventario-dlis.csv").open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=list(rows[0]) if rows else [])
        writer.writeheader()
        writer.writerows(rows)

    frame_fields = [
        "archivo", "logico", "marco", "indice", "tipo_indice", "direccion",
        "espaciado", "filas", "canales", "nombres_canales", "representaciones", "unidades",
        "dimensiones", "multidimensional",
    ]
    with (OUT / "inventario-marcos.csv").open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=frame_fields)
        writer.writeheader()
        writer.writerows(all_frames)

    (OUT / "inventario.json").write_text(
        json.dumps(
            {
                "generado_utc": datetime.now(timezone.utc).isoformat(),
                "dlisio": DLISIO_VERSION,
                "total_archivos": len(rows),
                "archivos": rows,
                "marcos": all_frames,
            },
            ensure_ascii=False,
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )

    by_group = defaultdict(lambda: {"archivos": 0, "bytes": 0, "logicos": 0, "marcos": 0, "canales": 0, "filas": 0, "errores": 0})
    for row in rows:
        group = by_group[row["grupo"]]
        group["archivos"] += 1
        group["bytes"] += int(row["bytes"])
        group["errores"] += row["estado"] != "ok"
        for key in ("logicos", "marcos", "canales", "filas"):
            if row[key] != "":
                group[key] += int(row[key])

    errors = [row for row in rows if row["estado"] != "ok"]
    lines = [
        "# Inventario del corpus DLIS",
        "",
        f"Generado: `{datetime.now(timezone.utc).isoformat()}`  ",
        f"Lector: `dlisio=={DLISIO_VERSION}`  ",
        f"Archivos: **{len(rows)}** · bytes: **{sum(int(r['bytes']) for r in rows):,}**",
        "",
        "## Por fuente",
        "",
        "| Grupo | Archivos | Bytes | Lógicos | Marcos | Canales | Filas | Errores | Fuente / licencia |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |",
    ]
    for name in sorted(by_group):
        group = by_group[name]
        source = sources.get(name, {})
        lines.append(
            f"| `{name}` | {group['archivos']} | {group['bytes']:,} | {group['logicos']} | "
            f"{group['marcos']} | {group['canales']} | {group['filas']:,} | {group['errores']} | "
            f"{source.get('fuente', '')} · {source.get('licencia', '')} |"
        )
    multidim = sum(int(r["canales_multidimensionales"] or 0) > 0 for r in rows)
    multidim_frames = sum(int(r["canales_multidimensionales"] or 0) for r in rows)
    encrypted = sum(int(r["marcos_cifrados"] or 0) > 0 for r in rows)
    multi_logical = sum(int(r["logicos"] or 0) > 1 for r in rows)
    time_files = sum("TIME" in (r["tipos_indice"] or "").split(" | ") for r in rows)
    biggest = max(rows, key=lambda r: int(r["bytes"])) if rows else None
    index_counts: Counter[str] = Counter()
    repr_counts: Counter[str] = Counter()
    for row in rows:
        index_counts.update(v for v in (row["tipos_indice"] or "").split(" | ") if v)
        repr_counts.update(v for v in (row["representaciones"] or "").split(" | ") if v)
    lines += [
        "",
        "## Perfil técnico",
        "",
        f"- Archivos con canales multidimensionales: **{multidim}** ({multidim_frames} frames).",
        f"- Archivos con más de un archivo lógico: **{multi_logical}**.",
        f"- Archivos con algún frame de índice `TIME`: **{time_files}**.",
        f"- Archivos con frames cifrados: **{encrypted}**.",
        f"- Tipos de índice observados: {', '.join(f'`{k}` ({v})' for k, v in index_counts.most_common())}.",
        f"- Representaciones observadas: {', '.join(f'`{k}` ({v})' for k, v in repr_counts.most_common())}.",
    ]
    if biggest:
        lines.append(
            f"- Archivo más grande: `{biggest['archivo']}` ({int(biggest['bytes']):,} bytes)."
        )
    hashes: dict[str, list[str]] = defaultdict(list)
    for row in rows:
        hashes[row["sha256"]].append(row["archivo"])
    duplicates = {digest: paths for digest, paths in hashes.items() if len(paths) > 1}
    if duplicates:
        lines.append(
            f"- Grupos de archivos con SHA-256 idéntico: **{len(duplicates)}** "
            f"({sum(len(paths) for paths in duplicates.values())} archivos)."
        )
        for digest, paths in duplicates.items():
            lines.append(f"  - `{digest[:16]}…`: " + ", ".join(f"`{path}`" for path in paths))
    lines += [
        "",
        "## Errores y límites",
        "",
    ]
    if errors:
        lines += [
            "Los siguientes archivos no se pudieron abrir completos con `dlisio`; "
            "pueden ser casos de prueba rotos a propósito o formatos aún no cubiertos.",
            "",
            "| Archivo | Error |",
            "| --- | --- |",
        ]
        for row in errors:
            message = " ".join(row["error"].split()).replace("|", "/")
            lines.append(f"| `{row['archivo']}` | {message} |")
    else:
        lines.append("Todos los archivos se abrieron con `dlisio`.")
    lines += [
        "",
        "## Cómo se generó",
        "",
        "```sh",
        "PYTHONPATH=/tmp/opencode/semillero-baseline python3 -B archivos_dlis/_procedencia/inventariar.py",
        "```",
        "",
        "El inventario lee metadatos e índices; no extrae ni modifica las curvas. "
        "Los conteos de filas usan `fdata_index`, no una decodificación completa de los valores.",
        "",
    ]
    (OUT / "inventario.md").write_text("\n".join(lines), encoding="utf-8")
    print(f"listo: {len(rows)} archivos, {len(all_frames)} marcos")


if __name__ == "__main__":
    main()
