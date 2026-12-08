# SBOM y auditabilidad del binario

REA encontró que el ELF de `visor-dlis` **no contiene la sección `.dep-v0`**: el binario no declara sus dependencias. Para cerrar parte de esa brecha se añadió un SBOM generado desde el árbol fuente. **El SBOM no está embebido en el binario** y no convierte el build en reproducible.

## 1. Generar el SBOM

```sh
scripts/sbom.sh
```

Por defecto escribe en `target/sbom/`:

```text
target/sbom/visor-dlis-sbom.txt
target/sbom/visor-dlis-sbom.txt.sha256
```

También se puede elegir el directorio:

```sh
scripts/sbom.sh /ruta/salida
```

El script necesita `cargo`, `rustc`, `sha256sum` y las herramientas habituales de Linux. Respeta las variables `CARGO` y `RUSTC` si se quiere usar otra instalación.

## 2. Qué contiene

- nombre, versión y perfil (`release`);
- fecha UTC de generación y host;
- versión de `rustc`, su salida `-vV` y versión de `cargo`;
- SHA-256 de `Cargo.toml` y de `Cargo.lock`;
- número de paquetes en `Cargo.lock`;
- SHA-256 del árbol de dependencias generado;
- licencia detectada (o la ausencia de `LICENSE`);
- ruta, SHA-256, tamaño y formato del binario `target/release/visor-dlis`, si existe;
- máquina ELF y presencia o ausencia de `.dep-v0`;
- árbol completo de dependencias con `cargo tree --locked`;
- limitaciones explícitas (`cargo audit` no ejecutado, reproducible no verificado, corpus excluido);
- SHA-256 del propio informe en `.sha256`.

Ejemplo real de una ejecución (los hashes cambian con cada compilación):

```text
# SBOM de visor-dlis
# Inventario del árbol fuente; no es un SBOM embebido en el ELF.
formato=texto-cargo-tree
paquete=visor-dlis
version=0.1.0
rustc=rustc 1.95.0 (59807616e 2026-04-14)
cargo=cargo 1.95.0 (f2d3ce0bd 2026-03-21)
cargo_toml_sha256=61994b7c492f43eec471db80749aaf5d369623ff3fd36eb64bce726cb966f7d7
cargo_lock_sha256=54eb2a25a643484d32807eb87ab3f24bf1228ca7b608bfe78544636988508ae9
paquetes_en_cargo_lock=327
binario_sha256=e50478de5357efd1817cd6fc4a6bafa27fd9fc97a5233b20d50dc8a0273cc425
binario_bytes=14984056
elf_maquina=AArch64
elf_dep_v0=ausente
sbom_embebido=no
cargo_audit=no ejecutado
reproducible=no verificado
corpus=excluido
```

### SBOM de CI (Linux x86_64)

La ejecución 47910427306 generó `visor-dlis-sbom.txt` (41.099 bytes, SHA-256 `248b9542f4c7edd4b6d83bbc41d1e11bb663f719bbe0600e480a87741fa7f228`) con 327 paquetes y `binario_sha256=c44140031b2072eb17056776a02de50857636fe18699079d0ed6ef40ba33dfc3`, correspondiente al binario Linux x86_64 empaquetado. `.dep-v0` sigue ausente, `cargo_audit` no se ejecutó y el build no se verificó como reproducible. El informe y el paquete quedaron como artefactos separados de Actions; el SBOM no va dentro del `tar.gz`.

## 3. Qué prueba y qué no

**Prueba:**

- qué dependencias resuelve `Cargo.lock` en el árbol fuente;
- que el informe no cambió después de generarlo;
- la identidad del binario que se generó en esa compilación;
- que el ELF observado no contiene `.dep-v0` (si `readelf` está disponible).

**No prueba:**

- que el binario contenga esas dependencias: **no** hay `.dep-v0`;
- que el binario se haya compilado exactamente desde ese `Cargo.lock`;
- que no haya vulnerabilidades: falta `cargo audit`;
- que el build sea reproducible byte a byte;
- autoría o integridad de la cadena de suministro;
- que el SBOM acompañe al binario: no está embebido y el paquete Linux no lo incluye dentro del `tar.gz`.

## 4. Relación con el paquete y REA

El paquete Linux contiene el binario, el README, el LEEME, la nota de licencia, los documentos seleccionados y `SHA256SUMS`. El SBOM se genera **aparte** y el flujo de CI lo sube como artefacto independiente. Así el usuario puede comprobar el inventario sin que el ELF tenga que declararlo.

La evidencia REA está en [`evidencia-rea.md`](evidencia-rea.md):

- ELF arm64, 14.823.064 bytes;
- SHA-256 `84301aa379bcbd5e141811f1dc26d8ccb95098f9fef0b769bfa5aaef578377c5`;
- `.dep-v0` ausente;
- commit de Rust inferido, no autenticado.

Ese hash corresponde al binario examinado entonces, no a cualquier compilación posterior. El SBOM cubre el **árbol fuente**, no el contenido del ELF. Por eso I12 sigue parcial.

## 5. Siguiente paso

1. Compilar con `cargo-auditable` para incluir `.dep-v0`.
2. Verificar el inventario embebido con REA y compararlo con `Cargo.lock`.
3. Ejecutar `cargo audit` (o un servicio equivalente) y registrar fecha y base de datos.
4. Documentar un build reproducible con hash del binario y del entorno.
5. Publicar SBOM y checksums junto al paquete, sin datos restringidos.

## 6. Código

- `scripts/sbom.sh`: genera el informe y su hash.
- `scripts/empaquetar-linux.sh`: construye el paquete Linux sin el corpus.
- `scripts/verificar-paquete.sh`: comprueba tar, checksums, ausencia de `.dlis` y ELF.
- `docs/evidencia-rea.md`: observación del binario.
- `docs/memo-seguridad.md`: alcance y límites.
