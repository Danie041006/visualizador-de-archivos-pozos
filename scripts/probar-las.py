"""Prueba de C07 sobre un LAS sintético en memoria; no es un importador."""

import re
from dataclasses import dataclass
from decimal import Decimal
from hashlib import sha256
from io import BytesIO, TextIOWrapper
from math import nan

import lasio
from numpy.testing import assert_array_equal

HEADER = b"""~V
VERS. 2.0 : Version
WRAP. NO : One line per sample
~W
# Synthetic data for C07
STRT.M %s : First depth
STOP.M %s : Last depth
STEP.M %s : Depth step
NULL. -1234.5 : Missing value
COMP. Synthetic : Company
WELL. C07 : Well
FLD. Synthetic : Field
LOC. : Location
PROV. : Province
SRVC. : Service company
DATE. 2026-01-01 : Synthetic acquisition date
UWI. : Unique well identifier
~C
DEPT.M : Depth
GR.GAPI : Gamma ray
RHOB.G/CM3 : Bulk density
~A
"""
DATA_LINES = (
    b" 1000.000  +025.00  2.5000",
    b"1000.500   -1234.500  2.625",
    b" 1001.000  -999.25   -1234.5",
)
EXPECTED_VALUES = (
    (1000.0, 25.0, 2.5),
    (1000.5, nan, 2.625),
    (1001.0, -999.25, nan),
)
CURVES = [("DEPT", "M"), ("GR", "GAPI"), ("RHOB", "G/CM3")]


@dataclass(frozen=True)
class Token:
    """Ubicación de un lexema en los bytes originales del fixture."""

    line: int
    offset: int
    length: int
    raw: bytes


def read_fixture(data: bytes) -> tuple[Decimal, list[list[Token]]]:
    """Localiza la declaración NULL y las celdas de este fixture conocido."""
    declaration = re.search(rb"(?m)^NULL\. +([^ ]+) +:", data)
    assert declaration is not None, "Falta NULL en la cabecera sintética"
    null = Decimal(declaration[1].decode("ascii"))

    rows = []
    with BytesIO(data) as stream:
        lines = enumerate(stream, start=1)
        for _, line in lines:
            if line.rstrip(b"\r\n") == b"~A":
                break
        for line_number, line in lines:
            line_offset = stream.tell() - len(line)
            tokens = [
                Token(line_number, line_offset + match.start(), len(match[0]), match[0])
                for match in re.finditer(rb"[^ \r\n]+", line)
            ]
            rows.append(tokens)
    return null, rows


def check_fixture(descending: bool, ending: bytes, expected_offset: int) -> None:
    """Contrasta orden, unidades y valores con lasio; comprueba los rastros aparte."""
    step = b"-0.5" if descending else b"+0.5"
    rows = DATA_LINES[::-1] if descending else DATA_LINES
    expected = EXPECTED_VALUES[::-1] if descending else EXPECTED_VALUES
    header = HEADER % (rows[0].split()[0], rows[-1].split()[0], step)
    data = (header + b"\n".join(rows)).replace(b"\n", ending)

    null, tokens_by_row = read_fixture(data)
    assert null == Decimal("-1234.5")
    assert len(tokens_by_row) == len(expected)
    assert tokens_by_row[1][1] == Token(24, expected_offset, 9, b"-1234.500")

    values = []
    for tokens, expected_line in zip(tokens_by_row, rows, strict=True):
        assert [token.raw for token in tokens] == expected_line.split()
        row_values = []
        for token in tokens:
            original = data[token.offset : token.offset + token.length]
            assert original == token.raw
            assert data.count(b"\n", 0, token.offset) + 1 == token.line
            number = Decimal(original.decode("ascii"))
            row_values.append(nan if number == null else float(number))
        values.append(row_values)

    with TextIOWrapper(BytesIO(data), encoding="ascii") as source:
        log = lasio.read(source, read_policy=(), null_policy="strict")

    assert log.version.VERS.value == 2.0
    assert log.version.WRAP.value == "NO"
    assert [(curve.mnemonic, curve.unit) for curve in log.curves] == CURVES
    assert log.well.NULL.value == float(null)
    assert (log.well.STRT.value, log.well.STOP.value, log.well.STEP.value) == (
        expected[0][0],
        expected[-1][0],
        float(step),
    )
    assert_array_equal(log.index, [row[0] for row in expected])
    assert_array_equal(values, expected)
    assert_array_equal(log.data, values)

    direction = "descendente" if descending else "ascendente"
    newline = "CRLF" if ending == b"\r\n" else "LF"
    anchor = tokens_by_row[1][1]
    print(f"{direction} / {newline}: 9 tokens, 2 NULL; SHA-256 {sha256(data).hexdigest()}")
    print(f"  GR fila 2, línea {anchor.line}: [{anchor.offset}, {anchor.offset + anchor.length}) = {anchor.raw!r}")


if __name__ == "__main__":
    print(f"Contraste con lasio {lasio.__version__}")
    # Anclas absolutas del GR en la segunda fila de cada variante.
    check_fixture(False, b"\r\n", 523)
    check_fixture(True, b"\r\n", 525)
    check_fixture(False, b"\n", 500)
    check_fixture(True, b"\n", 502)
