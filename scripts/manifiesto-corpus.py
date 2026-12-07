#!/usr/bin/env python3
"""Emite un manifiesto verificable del corpus local de archivos DLIS."""

import argparse
import hashlib
import json
import os
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path, PurePosixPath

CORPUS = Path("archivos_dlis")
PROCEDENCIA = CORPUS / "_procedencia"
FUENTES_MD = PROCEDENCIA / "FUENTES.md"
CAMPOS_FUENTE = ("fuente", "url", "licencia")
SUMA = re.compile(r"([a-fA-F0-9]{64}) [ *](.+)")
TIPOS_VOLVE = {
    "01.MUD_LOG": "Mud log",
    "02.LWD_EWL": "LWD/EWL",
    "04.COMPOSITE": "Registro compuesto",
    "10.PRODUCTION LOGS": "Registro de producción",
}
TIPOS_FALLON = {
    ("PT Survey", "DLIS"): "Presión y temperatura",
    ("Triple Combo", "DLIS"): "Triple Combo",
}
GRUPOS_CAMPO = {
    "fallon-forge-21-31", "iodp-exp390-u1557d", "utah-forge-16a-78-32",
    "utah-forge-58-32", "volve",
}


def _ruta_dlis(texto: str) -> PurePosixPath:
    ruta = PurePosixPath(texto)
    if (
        ruta.is_absolute()
        or ".." in ruta.parts
        or ruta.as_posix() != texto
        or ruta.suffix.lower() != ".dlis"
    ):
        raise ValueError(f"ruta DLIS inválida: {texto!r}")
    return ruta


def _leer_sumas(archivo: Path) -> dict[str, str]:
    sumas = {}
    with archivo.open(encoding="utf-8") as entrada:
        for numero, linea in enumerate(entrada, 1):
            coincidencia = SUMA.fullmatch(linea.rstrip("\n"))
            if not coincidencia:
                raise ValueError(f"{archivo.name}:{numero}: línea SHA-256 inválida")
            digest, texto = coincidencia.groups()
            ruta = _ruta_dlis(texto)
            if ruta.parts[0] != CORPUS.name or len(ruta.parts) < 2:
                raise ValueError(f"{archivo.name}:{numero}: ruta fuera de {CORPUS}: {texto!r}")
            relativa = ruta.relative_to(CORPUS.as_posix()).as_posix()
            if relativa in sumas:
                raise ValueError(f"{archivo.name}:{numero}: ruta repetida: {texto}")
            sumas[relativa] = digest.lower()
    return sumas


def _leer_inventario(archivo: Path) -> dict[str, dict]:
    inventario = json.loads(archivo.read_text(encoding="utf-8"))
    if not isinstance(inventario, dict) or not isinstance(inventario.get("archivos"), list):
        raise ValueError(f"{archivo.name}: se esperaba una lista en 'archivos'")
    filas = {}
    for fila in inventario["archivos"]:
        if not isinstance(fila, dict) or not isinstance(fila.get("archivo"), str):
            raise ValueError(f"{archivo.name}: fila sin ruta de archivo válida")
        ruta = _ruta_dlis(fila["archivo"]).as_posix()
        if ruta in filas:
            raise ValueError(f"{archivo.name}: ruta repetida: {ruta}")
        filas[ruta] = fila
    total = inventario.get("total_archivos")
    if type(total) is not int or total != len(filas):
        raise ValueError(f"{archivo.name}: total_archivos no coincide con el número de filas")
    return filas


def _leer_fuentes(archivo: Path) -> dict[str, dict[str, str]]:
    fuentes = json.loads(archivo.read_text(encoding="utf-8"))
    if not isinstance(fuentes, dict):
        raise ValueError(f"{archivo.name}: se esperaba un catálogo por grupo")
    for grupo, metadatos in fuentes.items():
        if not isinstance(metadatos, dict):
            raise ValueError(f"{archivo.name}: metadatos inválidos para {grupo}")
        for campo in CAMPOS_FUENTE:
            texto = metadatos.get(campo)
            if not isinstance(texto, str) or not texto.strip():
                raise ValueError(f"{archivo.name}: {grupo}.{campo} ausente o inválido")
    return fuentes


def _huella(archivo: Path) -> tuple[str, int]:
    digest = hashlib.sha256()
    total = 0
    with archivo.open("rb") as entrada:
        for bloque in iter(lambda: entrada.read(1024 * 1024), b""):
            digest.update(bloque)
            total += len(bloque)
    return digest.hexdigest(), total


def _tipo_registro(ruta: PurePosixPath, grupo: str) -> str | None:
    directorios = ruta.parts[1:-1]
    if grupo == "volve" and len(directorios) >= 3 and directorios[0] == "Well_logs_pr_WELL":
        return TIPOS_VOLVE.get(directorios[2])
    if grupo == "fallon-forge-21-31":
        return TIPOS_FALLON.get(directorios[-2:])
    if grupo == "utah-forge-58-32" and re.search(r"[_-]FMI[_-]", ruta.name):
        return "Imagen FMI"
    if grupo == "utah-forge-16a-78-32" and "_USIT_" in ruta.name:
        return "Imagen ultrasónica USIT"
    if grupo == "iodp-exp390-u1557d" and ruta.name == "390-U1557D_TripleCombo_011PUP.DLIS":
        return "Triple Combo con HNGS"
    return None


def _rol_archivo(grupo: str) -> str:
    if grupo == "dlisio-pruebas":
        return "fixture"
    if grupo == "original":
        return "aceptacion"
    if grupo in GRUPOS_CAMPO:
        return "campo"
    return "sin_clasificar"


def _error_recorrido(error: OSError) -> None:
    raise error


def _archivos_locales(directorio: Path) -> dict[str, Path]:
    fisicos = {}
    for carpeta, _, archivos in os.walk(directorio, onerror=_error_recorrido):
        for nombre in archivos:
            archivo = Path(carpeta) / nombre
            if archivo.suffix.lower() != ".dlis":
                continue
            if archivo.is_symlink():
                raise ValueError(f"enlace simbólico en el corpus: {archivo.relative_to(directorio)}")
            if archivo.is_file():
                fisicos[archivo.relative_to(directorio).as_posix()] = archivo
    return fisicos


def _comprobar_cobertura(fisicos: dict[str, Path], sumas: dict[str, str], inventario: dict[str, dict]) -> None:
    errores = []
    for nombre, indice in (("SHA256SUMS", sumas), ("inventario.json", inventario)):
        errores.extend(f"{nombre}: falta {ruta}" for ruta in sorted(fisicos.keys() - indice.keys()))
        errores.extend(f"{nombre}: sin archivo local: {ruta}" for ruta in sorted(indice.keys() - fisicos.keys()))
    if errores:
        raise ValueError("\n".join(errores))
    if not fisicos:
        raise ValueError(f"no se encontraron archivos DLIS en {CORPUS}")


def _comprobar_contenido(archivo: Path, sha_registrado: str, fila: dict) -> tuple[str, int]:
    digest, total = _huella(archivo)
    relativa = fila["archivo"]
    errores = []
    if digest != sha_registrado:
        errores.append(f"{relativa}: SHA-256 local no coincide con SHA256SUMS")
    if digest != fila.get("sha256"):
        errores.append(f"{relativa}: SHA-256 local no coincide con inventario.json")
    if type(fila.get("bytes")) is not int or total != fila["bytes"]:
        errores.append(f"{relativa}: tamaño local no coincide con inventario.json")
    if errores:
        raise ValueError("\n".join(errores))
    return digest, total


def _cotejar_metadatos(fila: dict, fuentes: dict[str, dict[str, str]]) -> dict[str, str]:
    ruta = PurePosixPath(fila["archivo"])
    grupo = ruta.parts[0] if len(ruta.parts) > 1 else "original"
    if grupo != fila.get("grupo"):
        raise ValueError(f"{ruta}: grupo no coincide con inventario.json")
    if grupo not in fuentes:
        raise ValueError(f"{ruta}: grupo {grupo} ausente en fuentes.json")
    for campo in CAMPOS_FUENTE:
        if fuentes[grupo][campo] != fila.get(campo):
            raise ValueError(f"{ruta}: {campo} no coincide entre fuentes.json e inventario.json")
    if fila.get("estado") not in ("ok", "error"):
        raise ValueError(f"{ruta}: estado de lectura inválido en inventario.json")
    return fuentes[grupo]


def _fila_verificada(archivo: Path, sha_registrado: str, fila: dict, fuentes: dict[str, dict[str, str]]) -> dict:
    metadatos = _cotejar_metadatos(fila, fuentes)
    digest, total = _comprobar_contenido(archivo, sha_registrado, fila)
    ruta = PurePosixPath(fila["archivo"])
    grupo = fila["grupo"]
    rol = _rol_archivo(grupo)
    tipo = _tipo_registro(ruta, grupo)
    estado_tipo = "no_aplica" if rol == "fixture" else "pendiente"
    estado_procedencia = "pendiente" if rol == "aceptacion" else "documentada"
    return {
        "archivo": (CORPUS / ruta).as_posix(),
        "grupo": grupo,
        "rol": rol,
        "sha256": digest,
        "bytes": total,
        **{campo: metadatos[campo] for campo in CAMPOS_FUENTE},
        "estado_fuente": estado_procedencia,
        "estado_licencia": estado_procedencia,
        "tipo_registro": tipo,
        "estado_tipo_registro": "documentado" if tipo is not None else estado_tipo,
        "estado_lectura_inventario": fila["estado"],
    }


def _manifiesto(raiz: Path) -> dict:
    procedencia = raiz / PROCEDENCIA
    sumas = _leer_sumas(procedencia / "SHA256SUMS")
    inventario = _leer_inventario(procedencia / "inventario.json")
    fuentes = _leer_fuentes(procedencia / "fuentes.json")
    if not (raiz / FUENTES_MD).is_file():
        raise ValueError(f"falta la referencia local {FUENTES_MD}")
    fisicos = _archivos_locales(raiz / CORPUS)
    _comprobar_cobertura(fisicos, sumas, inventario)
    filas = [
        _fila_verificada(archivo, sumas[ruta], inventario[ruta], fuentes)
        for ruta, archivo in sorted(fisicos.items())
    ]
    return _armar_manifiesto(filas, fuentes)


def _armar_manifiesto(filas: list[dict], fuentes: dict[str, dict[str, str]]) -> dict:
    rutas_por_sha = defaultdict(list)
    for fila in filas:
        rutas_por_sha[fila["sha256"]].append(fila["archivo"])
    duplicados = {digest: rutas for digest, rutas in sorted(rutas_por_sha.items()) if len(rutas) > 1}
    grupos_locales = {fila["grupo"] for fila in filas}
    return {
        "version": 1,
        "evidencia_local": [
            (PROCEDENCIA / nombre).as_posix() for nombre in ("SHA256SUMS", "inventario.json", "fuentes.json")
        ] + [FUENTES_MD.as_posix()],
        "resumen": {
            "archivos_verificados": len(filas),
            "contenidos_unicos_sha256": len(rutas_por_sha),
            "grupos_duplicados_sha256": len(duplicados),
            "archivos_por_rol": dict(sorted(Counter(fila["rol"] for fila in filas).items())),
            "errores_lectura_inventario": sum(fila["estado_lectura_inventario"] == "error" for fila in filas),
            "procedencias_pendientes": sum(fila["estado_fuente"] == "pendiente" for fila in filas),
            "licencias_pendientes": sum(fila["estado_licencia"] == "pendiente" for fila in filas),
            "tipos_pendientes": sum(fila["estado_tipo_registro"] == "pendiente" for fila in filas),
        },
        "fuentes_sin_dlis_local": {grupo: fuentes[grupo] for grupo in sorted(fuentes.keys() - grupos_locales)},
        "archivos": [dict(fila, duplicado_sha256=fila["sha256"] in duplicados) for fila in filas],
        "duplicados_sha256": duplicados,
    }


def main() -> int:
    """Verifica el corpus y escribe el manifiesto o su resumen."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verificar", action="store_true", help="muestra solo el resumen de la verificación")
    args = parser.parse_args()
    try:
        manifiesto = _manifiesto(Path(__file__).resolve().parents[1])
    except (OSError, ValueError) as error:
        print(f"Error de verificación: {error}", file=sys.stderr)
        return 1

    salida = manifiesto["resumen"] if args.verificar else manifiesto
    print(json.dumps(salida, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
