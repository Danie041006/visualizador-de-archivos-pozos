# Evidencia REA del binario del visor

**Fecha:** 2026-12-07  
**Herramienta:** REA (reverse-engineering agent) sobre el artefacto local.  
**Objetivo:** comprobar qué puede demostrarse del binario que se distribuiría, no del código fuente.

## 1. Artefacto analizado

| Campo | Valor |
| --- | --- |
| Ruta | `/home/daniel-castellanos/semillero/target/release/visor-dlis` |
| SHA-256 | `84301aa379bcbd5e141811f1dc26d8ccb95098f9fef0b769bfa5aaef578377c5` |
| Tamaño | 14.823.064 bytes |
| Formato | ELF |
| Arquitectura | arm64 (AArch64), 64 bits, little-endian |
| Tipo | ejecutable |
| Analysis provider | Ninguno de análisis profundo disponible (Ghidra/Hopper/IDA/Kuna no configurados) |

`open_binary` validó el archivo y devolvió su identidad. No se ejecutó el binario ni se instrumentó con Frida; la evidencia es del artefacto en reposo.

## 2. Extracción de metadatos Rust

Llamada: `inspect_rust_binary` sobre el mismo ELF.

- **Evidencia:** `ev_e7a5a35a2d65344dfc4e00ce9fc2db5846cffda8564e93e2c0e2960eda3cb192`
- **Confianza:** `observed`
- **Autoridad:** `shipped-artifact`
- **Sección `.dep-v0`:** ausente (`auditable_metadata: null`)
- **Commit de `rustc`:** inferido de una ruta `/rustc/<40-hex>/` en datos de solo lectura: `59807616e1fa2540724bfbac14d7976d7e4a3860`, en el offset `7034778`.
- **Dependencias embebidas:** no recuperables; la ausencia de `.dep-v0` no significa que no haya dependencias, solo que el binario no las declara.

### Limitaciones declaradas por REA

- Los metadatos embebidos son contenido del archivo; no autentican nombres, versiones, fuentes ni el compilador.
- Solo se inspecciona `.dep-v0` y rutas de compilador; no se recuperan funciones, tipos ni comportamiento.
- La ausencia de `.dep-v0` no prueba ausencia de dependencias.
- El commit de `rustc` es inferido; no prueba qué compilador produjo el binario.

## 3. Qué no se pudo hacer

REA no tenía proveedor profundo configurado:

- Ghidra: `GHIDRA_INSTALL_DIR` no configurado.
- Hopper: `/opt/hopper/bin/Hopper` no existe.
- IDA: `REA_IDA_MCP_CONFIG` no configurado.
- Kuna: `REA_KUNA_COMMAND` no configurado.

Por eso **no** se extrajeron strings, funciones, símbolos ni grafo de llamadas. Tampoco se analizaron binarios de Techlog, Geolog, IP o WellCAD: no hay licencias ni artefactos locales, y no se intentó eludir ninguna protección.

## 4. Hallazgo

El binario es identificable y reproducible por hash, pero **no declara su inventario de dependencias**. Para un producto cuya propuesta es la auditabilidad, eso es una deuda:

- un revisor no puede saber desde el artefacto qué crates y versiones se usaron;
- `cargo audit` se ejecuta sobre el árbol de fuentes, no sobre el binario distribuido;
- el commit de `rustc` es una inferencia, no una prueba.

Esto no invalida el visor, pero sí limita la afirmación “todo es auditable”. La auditoría debe cubrir también el software, no solo los datos.

## 5. Acción ejecutada y pendiente

Se añadió `scripts/sbom.sh`, que genera un inventario desde `Cargo.lock`, `cargo tree`, el hash del lock y el hash del binario. Eso mejora la trazabilidad del **árbol fuente**, pero no añade `.dep-v0` al ELF ni demuestra un build reproducible. El detalle está en [sbom.md](sbom.md).

## 6. Acción propuesta

1. Compilar con `cargo-auditable` para incluir `.dep-v0`, o generar un SBOM (`cargo metadata`/`cargo tree` + `Cargo.lock`) y publicarlo junto al binario.
2. Añadir un script que:
   - compile en modo Release con `--locked`;
   - registre la versión de Rust y el hash del binario;
   - emita un SBOM y un archivo de checksums;
   - falle si el SBOM no cubre todas las dependencias.
3. Verificar el binario con REA después de añadir `.dep-v0` y comparar el inventario con `Cargo.lock`.
4. Documentar que la reproducibilidad del build aún no está demostrada; un binario idéntico byte a byte requiere más que `--locked`.

## 7. Cómo citar esta evidencia

> «Sobre el binario `visor-dlis` (SHA-256 `8430…77c5`, ELF arm64, 14.823.064 bytes), REA observó que no contiene la sección `.dep-v0`; por tanto, el artefacto no declara sus dependencias. El commit de Rust es inferido, no autenticado. La limitación es del artefacto, no una conclusión sobre el código fuente.»

No convertir esta observación en una acusación de inseguridad. Es una **limitación de auditabilidad del artefacto**.
