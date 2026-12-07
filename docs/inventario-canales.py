"""Inventario de familias petrofísicas en los DLIS de campo del corpus.

Recorre los canales declarados con dlisio 1.0.5. No interpreta los valores:
solo reconoce mnemónicos, unidades y dimensiones para saber qué herramientas
tiene realmente el corpus antes de prometer cálculos.

Uso:
    python docs/inventario-canales.py
    python docs/inventario-canales.py --todos > /tmp/canales.tsv
"""

import argparse
import csv
import re
from collections import Counter, defaultdict
from math import prod
from pathlib import Path

from dlisio import common, dlis

ROOT = Path(__file__).resolve().parent.parent
INVENTORY = ROOT / "archivos_dlis" / "_procedencia" / "inventario-dlis.csv"

# Un token exacto evita confundir GR con GRID o K con BULK.
ALIASES = {
    "HNGS": {"HSGR", "HCGR", "MSGR", "MCGR", "PSGR", "PCGR", "HTPR", "HTUR", "HUPR"},
    "GR": {"GR", "SGR", "CGR", "HGR", "TGR", "GRD", "GRS"},
    "THOR": {"THOR", "THORIUM", "HTHO", "MTHO", "PTHR", "STHO"},
    "URAN": {"URAN", "URANIUM", "HURA", "MURA", "PURA", "SURA"},
    "POTA": {"POTA", "POTASSIUM", "K40", "HFK", "HBHK", "MFK", "PFK", "MBHK", "PBHK", "SFK", "SBHK"},
    "RHOB": {"RHOB", "RHOZ", "RHO", "ZDEN", "DEN", "DENS", "BDC"},
    "DRHO": {"DRHO", "HDRA", "ZCOR", "DCOR", "DENC"},
    "NPHI": {"NPHI", "CNL", "NPOR", "TNPH", "PHIN", "HNPH", "NEU"},
    "PEF": {"PEF", "PEFZ", "U_PE"},
    "DT": {"DT", "DTC", "DTS", "DTCO", "DTSM", "AC", "ACS"},
    "RES": {"ILD", "LLD", "ILM", "LLS", "MSFL", "M2R1", "M2R2", "RT", "RILD", "RLLD", "RXO", "RDEP", "RMED"},
    "PORO": {"PHIT", "PHIE", "PHID", "PHIA", "POR", "PORO", "VSH", "SW", "SWT", "SWE"},
}
# K, U y Th sueltos solo cuentan si la unidad es de concentración.
ELEMENTAL = {
    "THOR": {"TH", "THOR"},
    "URAN": {"U", "URAN", "UR"},
    "POTA": {"K", "POTA"},
}
CONCENTRATION_UNITS = ("%", "ppm", "p.p.m", "pct")


def name_tokens(name: str) -> set[str]:
    return {token for token in re.split(r"[^A-Z0-9]+", name.upper()) if token}


def channel_family(channel) -> str | None:
    words = name_tokens(channel.name or "")
    unit = (channel.units or "").strip().lower()
    elemental = any(part in unit for part in CONCENTRATION_UNITS)
    for label, aliases in ALIASES.items():
        if words & aliases:
            return label
    for label, aliases in ELEMENTAL.items():
        if words & aliases and elemental:
            return label
    return None


def field_inventory():
    with INVENTORY.open(encoding="utf-8", newline="") as stream:
        for row in csv.DictReader(stream):
            if row["grupo"] != "dlisio-pruebas":
                yield row


def scan(show_all: bool) -> None:
    signatures: dict[str, Counter] = defaultdict(Counter)
    files_by_family: dict[str, set[str]] = defaultdict(set)
    examples: dict[str, tuple[str, str]] = {}
    catalog = []
    loaded = 0
    rejected = []
    for row in field_inventory():
        path = ROOT / "archivos_dlis" / row["archivo"]
        try:
            with dlis.load(path) as logical_files:
                loaded += 1
                for number, logical in enumerate(logical_files, 1):
                    for frame in logical.frames:
                        for channel in frame.channels:
                            if channel is None:
                                continue
                            label = channel_family(channel)
                            if label:
                                key = (channel.name, channel.units or "", channel.reprc, prod(channel.dimension or (1,)))
                                signatures[label][key] += 1
                                files_by_family[label].add(path.name)
                                examples.setdefault(label, (path.name, frame.name))
                            if label or show_all:
                                catalog.append(
                                    (
                                        path.name, number, frame.name, channel.name,
                                        channel.origin, channel.copynumber, channel.reprc,
                                        "×".join(map(str, channel.dimension or ())),
                                        channel.units or "", label or "",
                                    )
                                )
        except Exception as error:  # El inventario de errores ya está documentado.
            rejected.append((path.name, str(error)[:120]))

    print(f"Archivos cargados: {loaded}; rechazados por dlisio: {len(rejected)}")
    print("\nFamilias encontradas:")
    for label in sorted(signatures):
        channels = sum(signatures[label].values())
        path, frame = examples[label]
        print(f"  {label:5} {channels:5} canales en {len(files_by_family[label]):3} archivos; ejemplo: {path} / {frame}")
        for (name, unit, code, size), count in signatures[label].most_common(5):
            print(f"        {name} | {unit or 'sin unidad'} | reprc {code} | ×{size} | {count}")
    missing = sorted((set(ALIASES) | set(ELEMENTAL)) - set(signatures))
    if missing:
        print("\nSin canales reconocidos: " + ", ".join(missing))
    if show_all:
        print("\nArchivo\tLógico\tGrupo\tCanal\tOrigen\tCopia\tRepr\tDimensión\tUnidad\tFamilia")
        for fields in catalog:
            print("\t".join(map(str, fields)))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--todos", action="store_true", help="Imprime también canales sin familia conocida.")
    args = parser.parse_args()
    common.set_encodings(["utf-8", "latin1"])
    scan(args.todos)


if __name__ == "__main__":
    main()
