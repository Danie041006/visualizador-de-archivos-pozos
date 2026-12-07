"""Coteja la salida `cotejo` del lector Rust contra dlisio 1.0.5 y RP66."""

import argparse
import csv
from bisect import bisect_right
from hashlib import sha256
from math import isnan, prod
from mmap import ACCESS_READ, mmap
from pathlib import Path
from struct import pack, unpack, unpack_from

from dlisio import common, dlis

SIZES = (1, 1, 2, 4)
SCALARS = {2: ">f", 7: ">d", 12: ">b", 13: ">h", 14: ">i", 15: ">B", 16: ">H", 17: ">I"}
WIDTHS = {
    1: 2, 2: 4, 3: 8, 4: 12, 5: 4, 6: 4, 7: 8, 8: 16, 9: 24,
    10: 8, 11: 16, 12: 1, 13: 2, 14: 4, 15: 1, 16: 2, 17: 4, 21: 8, 26: 1,
}
AXES = {"BOREHOLE-DEPTH": "Profundidad", "TIME": "Tiempo"}
Spans = list[tuple[int, int]]


def _require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def _uvari(data: bytes, pos: int) -> tuple[int, int]:
    width = SIZES[data[pos] >> 6]
    number = int.from_bytes(data[pos : pos + width], "big")
    return number & ((1 << (7 if width == 1 else width * 8 - 2)) - 1), pos + width


def _visible_records(raw: mmap) -> list[int]:
    positions = [80]
    while positions[-1] < len(raw):
        size, marker, version = unpack_from(">HBB", raw, positions[-1])
        _require(
            (marker, version) == (255, 1) and 20 <= size <= 16384,
            f"Cabecera visible inesperada en 0x{positions[-1]:X}",
        )
        positions.append(positions[-1] + size)
    _require(positions[-1] == len(raw), "El último registro visible excede el archivo")
    return positions


def _record(
    raw: mmap, visible: list[int], segment: int,
) -> tuple[bytes, Spans, int]:
    # El primer segmento se localiza por el índice independiente de dlisio.
    record_id = bisect_right(visible, segment) - 1
    first_visible = visible[record_id]
    parts = []
    predecessor = False
    while True:
        length, flags, kind = unpack_from(">HBB", raw, segment)
        end = segment + length
        _require(
            kind == 0 and flags & 0x98 == 0 and bool(flags & 0x40) == predecessor
            and visible[record_id] + 4 <= segment < end <= visible[record_id + 1],
            f"No se encontró la cadena FDATA en 0x{segment:X}",
        )
        body_end = end - 2 * bool(flags & 2) - 2 * bool(flags & 4)
        if flags & 1:
            body_end -= raw[body_end - 1]
        parts.append((segment + 4, body_end))
        if not flags & 0x20:
            break
        predecessor = True
        if end == visible[record_id + 1]:
            record_id += 1
            segment = end + 4
        else:
            segment = end
    return b"".join(raw[a:b] for a, b in parts), parts, first_visible


def _spans(parts: Spans, start: int, width: int) -> Spans:
    result = []
    limit = start + width
    logical = 0
    for left, right in parts:
        end = logical + right - left
        lo, hi = max(logical, start), min(end, limit)
        if lo < hi:
            result.append((left + lo - logical, left + hi - logical))
        logical = end
    _require(sum(b - a for a, b in result) == width, "Campo incompleto")
    return result


def _span_claim(text: str) -> Spans:
    return [(int(left), int(right)) for left, right in (part.split(":") for part in text.split(","))]


def _equal_number(left: float, right: float) -> bool:
    return (isnan(left) and isnan(right)) or pack(">d", left) == pack(">d", right)


def _sample(
    raw: mmap, visible: list[int], logical: dlis.LogicalFile, frame: dlis.Frame,
    curves, offsets: list[int], widths: list[int], fields: list[str],
) -> int:
    (
        name, origin, copy, code, slot, row, recorded, visible_at, segment_at, number_at,
        axis_code, unit, axis_value, value, axis_hex, axis_span, value_hex, value_span,
    ) = fields
    channels = frame.channels
    column = next(
        index for index, channel in enumerate(channels)
        if (channel.name, channel.origin, channel.copynumber) == (name, int(origin), int(copy))
    )
    channel = channels[column]
    axis = channels[0]
    prefix = f"{frame.name}/{name}, fila {row}"
    _require(int(code) == channel.reprc and int(axis_code) == axis.reprc, f"{prefix}: representación")
    _require(unit == (channel.units or ""), f"{prefix}: unidad")
    value_start = sum(widths[:column])
    _require(int(slot) == value_start, f"{prefix}: orden y ancho de los canales")
    header = bytearray(4)
    idx = int(row) - 1
    _require(logical.file.get(header, offsets[idx], 4) == 4, f"{prefix}: falta LRS")
    segment = logical.file.ptell - 4
    _require(raw[segment : segment + 4] == header, f"{prefix}: cabecera física frente a dlisio")
    body, parts, first_visible = _record(raw, visible, segment)
    ref_origin, copy_at = _uvari(body, 0)
    ident_start = copy_at + 2
    ident_end = ident_start + body[copy_at + 1]
    ident = body[ident_start:ident_end].decode("utf-8", errors="surrogateescape")
    _require(
        (ref_origin, body[copy_at], ident) == (frame.origin, frame.copynumber, frame.name),
        f"{prefix}: referencia del FDATA",
    )
    number, values_at = _uvari(body, ident_end)
    number_start = _spans(parts, ident_end, values_at - ident_end)[0][0]
    number_segment = next(start - 4 for start, end in parts if start <= number_start < end)
    number_visible = visible[bisect_right(visible, number_segment) - 1]
    _require(
        (number_visible, number_segment, number_start) == tuple(map(int, (visible_at, segment_at, number_at))),
        f"{prefix}: posición de FRAMENO (primer registro visible: 0x{first_visible:X})",
    )
    _require(number == int(recorded) == int(curves[idx][0]), f"{prefix}: FRAMENO")
    values = body[values_at:]
    _require(len(values) == sum(widths), f"{prefix}: ancho de la fila")
    axis_spans = _spans(parts, values_at, widths[0])
    value_spans = _spans(parts, values_at + value_start, widths[column])
    _require(axis_spans == _span_claim(axis_span), f"{prefix}: intervalos del eje")
    _require(value_spans == _span_claim(value_span), f"{prefix}: intervalos de la curva")
    for col, hex_text, reading, spans in [
        (0, axis_hex, axis_value, axis_spans),
        (column, value_hex, value, value_spans),
    ]:
        physical = b"".join(raw[a:b] for a, b in spans)
        _require(physical == bytes.fromhex(hex_text), f"{prefix}: bytes del DLIS")
        decoded, = unpack(SCALARS[channels[col].reprc], physical)
        _require(
            _equal_number(decoded, float(reading)) and _equal_number(decoded, float(curves[idx][col + 1])),
            f"{prefix}: números de Rust, bytes y dlisio",
        )
    return int(len(axis_spans) > 1 or len(value_spans) > 1)


def _audit(report: Path) -> None:
    files = frames = samples = splits = errors = group_count = 0
    with report.open(encoding="utf-8", newline="") as stream:
        records = iter(csv.reader(stream, delimiter="\t", quoting=csv.QUOTE_NONE))
        record = next(records, None)
        while record is not None:
            tag, path_text, *file_fields = record
            path = Path(path_text)
            record = next(records, None)
            if tag == "ERR":
                errors += 1
                continue
            _require(tag == "OK", f"Se esperaba el inicio de un archivo: {tag}")
            with path.open("rb") as handle, mmap(handle.fileno(), 0, access=ACCESS_READ) as raw, dlis.load(path) as logs:
                group_count = 0
                visible = _visible_records(raw)
                _require(sha256(raw).hexdigest() == file_fields[4], f"{path}: SHA-256")
                _require(len(logs) == int(file_fields[5]), f"{path}: archivos lógicos")
                while record is not None and record[0] == "GRUPO":
                    _, number, origin, copy, name, axis, count, plotted, unplotted = record
                    logical = logs[int(number) - 1]
                    frame = logical.object("FRAME", name, int(origin), int(copy))
                    offsets = logical.fdata_index[frame.fingerprint]
                    _require(AXES[frame.index_type] == axis, f"{path}/{name}: eje")
                    _require(len(offsets) == int(count), f"{path}/{name}: filas indexadas")
                    curves = frame.curves()
                    _require(len(curves) == int(count), f"{path}/{name}: filas decodificadas")
                    channels = frame.channels
                    scalar_count = sum(ch.dimension == [1] and ch.reprc in SCALARS for ch in channels[1:])
                    _require(
                        (scalar_count, len(channels) - 1 - scalar_count) == (int(plotted), int(unplotted)),
                        f"{path}/{name}: canales graficables y excluidos",
                    )
                    widths = [WIDTHS[ch.reprc] * prod(ch.dimension) for ch in channels]
                    record = next(records, None)
                    while record is not None and record[0] == "MUESTRA":
                        splits += _sample(raw, visible, logical, frame, curves, offsets, widths, record[1:])
                        samples += 1
                        record = next(records, None)
                    group_count += 1
                _require(group_count == int(file_fields[0]), f"{path}: usa el modo «cotejo»")
            files += 1
            frames += group_count
    print(
        f"{files} archivos, {frames} grupos, {samples} muestras cotejadas "
        f"({splits} con eje o valor partido); {errors} archivos rechazados por Rust."
    )


def main() -> None:
    """Lee el TSV de auditar_corpus cotejo. Abre las rutas desde el mismo directorio."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("informe", type=Path)
    args = parser.parse_args()
    common.set_encodings(["utf-8", "latin1"])
    _audit(args.informe)


if __name__ == "__main__":
    main()
