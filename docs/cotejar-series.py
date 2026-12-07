"""Cotejo físico con dlisio 1.0.5 para el DLIS del semillero y su copia de control."""

import argparse
from hashlib import sha256
from pathlib import Path
from struct import unpack

from dlisio import dlis

REFERENCE_LOGICAL = 7
ROW = 326
WIDTH = {2: 4, 7: 8, 13: 2}  # FSINGL, FDOUBL y SNORM


def _encoding(channel: dlis.Channel) -> tuple[int, str]:
    return channel.reprc, channel.units or ""


def _series(
    data: bytes, logical: dlis.LogicalFile, frame: dlis.Frame, column: int
) -> tuple[list[int], list[bytes]]:
    channels = frame.channels
    widths = [WIDTH[ch.reprc] for ch in channels]
    depth_width = widths[0]
    value_position = sum(widths[:column])
    value_width = widths[column]
    row_width = sum(widths)
    frame_name = frame.name.encode("ascii")

    header = bytearray(4)
    offsets: list[int] = []
    pairs: list[bytes] = []
    for logical_offset in logical.fdata_index[frame.fingerprint]:
        # El índice de dlisio es lógico; ptell después de leer la cabecera
        # señala el comienzo físico del cuerpo en estos registros.
        if logical.file.get(header, logical_offset, len(header)) != len(header):
            raise ValueError("Cabecera de segmento incompleta")
        body = logical.file.ptell
        segment = body - 4
        segment_length, flags, record_type = unpack(">HBB", header)
        visible_header = (segment_length + 4).to_bytes(2, "big") + b"\xff\x01"
        if (
            record_type != 0
            or flags not in (0x04, 0x05)
            or data[segment:body] != header
            or data[segment - 4 : segment] != visible_header
        ):
            raise ValueError(f"FDATA sin el formato esperado en 0x{segment:X}")

        # OBNAME: origen UVARI, copia, longitud y nombre. Sigue FRAMENO (UVARI).
        sizes = (1, 1, 2, 4)
        name_length_at = body + sizes[data[body] >> 6] + 1
        name_at = name_length_at + 1
        frame_number_at = name_at + data[name_length_at]
        depth_at = frame_number_at + sizes[data[frame_number_at] >> 6]
        end = segment + segment_length - 2  # Antes del checksum almacenado.
        if flags & 1:
            end -= data[end - 1]
        if data[name_at:frame_number_at] != frame_name or depth_at + row_width != end:
            raise ValueError(f"FRAME o longitud de valores inesperados en 0x{body:X}")

        value_at = depth_at + value_position
        offsets.append(value_at)
        depth_bytes = data[depth_at : depth_at + depth_width]
        pairs.append(depth_bytes + data[value_at : value_at + value_width])
    return offsets, pairs


def _show_sample(
    data: bytes, number: int, channel: dlis.Channel, offset: int, pairs: list[bytes]
) -> None:
    source = channel.source
    declared = (
        f"{source.type} {source.name} [{source.origin},{source.copynumber}]"
        if source is not None
        else "sin referencia disponible"
    )
    value = data[offset : offset + WIDTH[channel.reprc]].hex(" ").upper()
    stream = b"".join(pairs)
    print(f"Lógico {number} / {channel.name}: {len(pairs)} filas; fila {ROW}: {value} en 0x{offset:X}")
    print(f"  SOURCE: {declared}; SHA-256 de los pares: {sha256(stream).hexdigest()}")


def main() -> None:
    """Busca coincidencias para un canal de COMCEN.008 en el archivo indicado."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archivo", type=Path)
    parser.add_argument("canal", choices=("GR", "CALI", "TENS"))
    args = parser.parse_args()

    data = args.archivo.read_bytes()
    print(f"SHA-256 del DLIS: {sha256(data).hexdigest()}")
    with dlis.load(str(args.archivo)) as files:
        logical = files[REFERENCE_LOGICAL - 1]
        reference, = logical.frames
        column, channel = next(
            (i, ch) for i, ch in enumerate(reference.channels) if ch.name == args.canal
        )
        offsets, pairs = _series(data, logical, reference, column)
        _show_sample(data, REFERENCE_LOGICAL, channel, offsets[ROW - 1], pairs)
        depth_encoding = _encoding(reference.channels[0])
        value_encoding = _encoding(channel)
        count = 0
        for number, other in enumerate(files, 1):
            for frame in other.frames:
                records = other.fdata_index.get(frame.fingerprint, ())
                if len(records) != len(pairs) or frame.index_type != reference.index_type:
                    continue
                channels = frame.channels
                if _encoding(channels[0]) != depth_encoding:
                    continue
                for i, candidate in enumerate(channels[1:], 1):
                    is_reference = number == REFERENCE_LOGICAL and i == column
                    if is_reference or _encoding(candidate) != value_encoding:
                        continue
                    other_offsets, other_pairs = _series(data, other, frame, i)
                    _show_sample(data, number, candidate, other_offsets[ROW - 1], other_pairs)
                    paired_rows = zip(pairs, other_pairs, strict=True)
                    different = [j for j, (a, b) in enumerate(paired_rows, 1) if a != b]
                    if different:
                        print(f"  {len(pairs) - len(different)} pares iguales; primera fila distinta: {different[0]}")
                    else:
                        count += 1
                        print("  Coincidencia en todas las filas.")
        print(f"Coincidencias exactas: {count}")


if __name__ == "__main__":
    main()
