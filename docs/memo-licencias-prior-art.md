# Memo de licencias y búsqueda preliminar de *prior art*

**Fecha de revisión:** 2026-12-06  
**Advertencia:** este documento es un registro técnico de fuentes, licencias y búsqueda preliminar de antecedentes. **No constituye asesoría ni opinión legal** ni toma decisiones de licenciamiento o patentabilidad.

## 1. Situación de licencias observada (hechos)

| Activo | Fuente y licencia registrada | Condición / estado |
| --- | --- | --- |
| Código propio de `visor-dlis` | Sin archivo `LICENSE` en la raíz del proyecto | **Pendiente de decisión** del responsable. No se eligió ni agregó licencia. |
| `archivos_dlis/1API_0001__PR_1API_0001__PR.dlis` | Archivo de trabajo del semillero (`07191461...`) | Derechos **por confirmar** con el proveedor. Solo lectura local; **no redistribuir ni incluir en releases**. |
| `archivos_dlis/iodp-exp390-u1557d/` | IODP U1557D, DOI `10.5281/zenodo.10558436`, **CC0 1.0** | Conservar URL, DOI, autoría (Coggon et al., 2024) y cita. |
| `archivos_dlis/utah-forge-*` y `fallon-forge-21-31` | GDR / Univ. of Utah / Sandia, **CC BY 4.0** | Conservar DOIs y atribución. |
| `archivos_dlis/volve/` | **Equinor Open Data Licence** | Atribución a Equinor y socios de Volve; **prohibida la reventa**; revisar términos antes de cualquier redistribución. |
| `archivos_dlis/dlisio-pruebas/` y `dlisio==1.0.5` | `equinor/dlisio`, **LGPL-3.0** | Usado únicamente como herramienta externa de contraste; no está enlazado en el binario Rust. |
| Especificación API RP66 v1 / DLIS | Estándar de industria (API / Energistics) | Implementación propia en Rust para lectura; respetar marcas registradas y derechos de copia de los documentos oficiales. |

## 2. Búsqueda preliminar de *prior art*

- **Fecha de consulta:** 2026-12-06.
- **Términos consultados:**
  - `"well log" DLIS provenance audit "byte" OR "offset" OR "reproducibility" petrophysics patent`
  - `"petrophysical" calculation provenance audit lineage DLIS LAS software`
  - Documentación pública revisada previamente: `GeophysX`, `wellplot`, `dlisio` y `OpendTect` en `docs/investigacion.md`; `Techlog`, `Interactive Petrophysics (IP)`, `Geolog` y `WellCAD` en `docs/plan-petrofisica.md`.
- **Qué se encontró en fuentes públicas:**
  1. Existen herramientas maduras de lectura y cálculo petrofísico con historial/linaje (*audit trail files*, macros serializadas, metadatos en `~P`/`~R` de LAS o integración en **OSDU**) en suites como **Techlog**, **PowerLog**, **Petrel**, **Geolog** e **Interactive Petrophysics**.
  2. Existen lectores abiertos (`dlisio`, `lasio`, `welly`) y visores en navegador (`GeophysX`) que parsean DLIS/LIS/LAS y realizan cálculos petrofísicos.
  3. **Brecha observada en fuentes públicas:** la trazabilidad habitual en plataformas comerciales vincula curvas derivadas a nombres de curvas padre, parámetros y scripts dentro de una base de datos de proyecto, pero no suele exponer ni **re-verificar de forma portátil en texto plano contra el archivo DLIS original** el vínculo completo `SHA-256 + registro visible/segmento + intervalos de bytes + lectura IEEE-754 + parámetros elegidos + recorte explícito + recálculo exacto`.
- **Qué NO se pudo concluir:**
  - Esta búsqueda web general **no sustituye** una búsqueda exhaustiva de patentes por clasificaciones IPC/CPC (por ejemplo, `E21B 49/00`, `G01V 11/00`, `G06F 16/00`) en USPTO, Espacenet o WIPO PATENTSCOPE.
  - No se puede concluir si el mecanismo de «pasaporte de cálculo verificable a nivel de byte/offset» cumple requisitos legales de novedad, actividad inventiva o elegibilidad de software en una jurisdicción específica.

## 3. Riesgos y preguntas abiertas para escalar

1. **Riesgo de divulgación prematura:** publicar el código, capturas o artículos en un repositorio abierto puede constituir divulgación previa de una invención potencial.
2. **Riesgo de redistribución de datos:** cualquier paquete o artefacto público debe excluir el DLIS original y respetar las licencias de Volve, FORGE e IODP.
3. **Preguntas para el responsable / asesoría legal:**
   - ¿Se buscará protección por patente (o publicación defensiva) antes de abrir el repositorio?
   - ¿Qué licencia de software se asignará al código propio cuando se publique?
   - ¿Se cuenta con autorización escrita del proveedor para conservar o retirar `1API_0001__PR_1API_0001__PR.dlis` según el tipo de entrega?
