# Guía de curvas derivadas: guardar, comparar y conservar

Esta guía explica el gestor **Curvas derivadas** y su persistencia por texto. Está pensada para que puedas repetir el flujo sin recordar coordenadas ni fórmulas.

## 1. Qué es una configuración y qué es una versión

- Una **configuración** es un nombre que agrupa cálculos de la misma fórmula y la misma curva de entrada. Por ejemplo, «Caliza COMCEN.010».
- Una **versión** es un conjunto concreto de parámetros dentro de esa configuración. Por ejemplo, versión 1 con `ρma = 2,71` y versión 2 con `ρma = 2,65`.
- El **DLIS no se modifica**. Las configuraciones viven en memoria mientras el archivo está abierto y solo salen de ahí si tú copias su texto o exportas un CSV.

La diferencia importa: cambiar un parámetro no borra la versión anterior; crea otra. Así puedes comparar qué cambió y por qué.

## 2. Flujo φD con el archivo original

1. Abre `archivos_dlis/1API_0001__PR_1API_0001__PR.dlis`.
2. Pulsa **Caso densidad–neutrón**. Se abre `COMCEN.010`, fila 1, con `RHOB` y `NPHI`.
3. En el cruce, elige la fila **307**. Verás `RHOB = 2,501999855041504 g/cm³` con bytes `40 20 20 C4` en `0x11AC7DD`.
4. Pulsa **Guardar configuración φD**. Escribe un nombre, por ejemplo `Caliza QA`, deja `ρma = 2,71` y `ρf = 1,00`, y guarda.
5. Abre **Curvas derivadas** en la cabecera. La configuración aparece con su versión 1 y el resultado de la fila 307: **0,121638 v/v**.
6. Pulsa **Nueva versión**, cambia `ρma` a `2,65` y guarda. La tabla compara las dos versiones sobre la misma lectura:
   - caliza: **0,121638 v/v**;
   - arenisca: **0,089697 v/v**.
7. Cada fila de la tabla ofrece **Resumen**, **Pasaporte** y **CSV**. El **Resumen** copia fórmula, parámetros, conteos, rango y las evidencias de la primera y la última fila de toda la curva. El pasaporte se pega en **Verificar ficha**; el CSV se coteja con `verificar_lote`. El resumen es una ayuda de sesión y lo dice: no sustituye el CSV por fila.

![Gestor de curvas derivadas con dos versiones de φD comparadas en la fila 307](captura-derivadas.png)

## 3. Flujo Vsh

1. Abre el grupo y la curva gamma que quieras, por ejemplo `COMCEN.010 / GR`.
2. En el inspector, escribe `GRmin = 20`, `GRmax = 150` y deja el recorte desactivado.
3. Pulsa **Guardar configuración Vsh** y ponle un nombre.
4. En **Curvas derivadas**, crea una **Nueva versión** con `GRmin = 30`.
5. En la fila 307 verás:
   - `GRmin = 20`: **0,041538 v/v**;
   - `GRmin = 30`: **−0,038333 v/v**, fuera de 0–1 pero conservado.

El gestor no recorta por su cuenta. Si activas el recorte, cada versión lo declara en su pasaporte y en su CSV.

## 4. Guardar las configuraciones fuera de la sesión

El gestor tiene **Copiar configuraciones** e **Importar configuraciones**.

### Copiar

1. Pulsa **Copiar configuraciones**.
2. Pega el texto en un archivo UTF-8, por ejemplo `configuraciones-calisas.txt`, o en una nota.
3. Ese texto contiene el SHA-256 del DLIS y la identidad de cada grupo y curva.

### Importar

1. Abre el mismo DLIS. El hash debe coincidir.
2. Abre **Curvas derivadas → Importar configuraciones**.
3. Pega el texto completo y pulsa **Cargar configuraciones**.
4. Si el nombre ya existe, el visor rechaza la carga para no sobrescribir nada. Renombra o elimina la configuración existente y vuelve a intentarlo.

![Configuraciones importadas en el gestor después de pegar el texto versionado](captura-derivadas-persistencia.png)

### Qué contiene el texto

Es un CSV con una fila por versión y esquema `visor-dlis-derivadas-1`:

| Columna | Significado |
| --- | --- |
| `esquema` | `visor-dlis-derivadas-1`; permite rechazar formatos viejos o ajenos. |
| `sha256_dlis` | Huella del archivo al que pertenecen las configuraciones. |
| `grupo`, `archivo_logico`, `origen_grupo`, `copia_grupo` | Identidad del grupo, no su posición en una lista. |
| `curva`, `origen_curva`, `copia_curva` | Identidad de la curva de entrada. |
| `tipo` | `vsh` o `phi_d`. |
| `nombre`, `version` | Nombre de la configuración y número de versión. |
| `parametro_1`, `parametro_2` | `GRmin`/`GRmax` o `ρma`/`ρf`. |
| `recorte` | Solo para Vsh; vacío en φD. |

Al cargar se valida que la curva siga siendo compatible: Vsh exige una gamma con unidad `gAPI`/`API`; φD exige el `RHOB` del par densidad–neutrón.

## 5. Qué garantiza y qué no

**Garantiza:**

- que las configuraciones importadas pertenecen al mismo DLIS (mismo SHA-256);
- que el grupo y la curva existen y son compatibles;
- que los parámetros se validan con las mismas reglas que la UI;
- que no se reemplaza una configuración existente sin avisar;
- que cada versión conserva su número y puede exportar su CSV.

**El resumen de curva** incluye fórmula, parámetros, filas, resultados finitos, filas sin cálculo, entradas no finitas, valores fuera de 0–1, rango y las evidencias de la primera y la última fila. Se copia con **Resumen** y no se presenta como verificable: la evidencia por fila está en el CSV y el pasaporte.

**No garantiza:**

- que los parámetros sean geológicamente correctos;
- que φD sea porosidad efectiva;
- que el texto sea una firma digital o una prueba de autoría;
- que la configuración se guarde sola: si no copias el texto, se pierde al cerrar.

## 6. Límites prácticos

- El texto de importación admite hasta **1 MiB**.
- Los nombres deben tener entre **1 y 64 caracteres** y no repetirse.
- Las versiones de una misma configuración deben tener números distintos.
- No se pueden mezclar grupos o curvas dentro de una misma configuración.
- La persistencia es explícita; no se escriben archivos ocultos ni ajustes globales.

## 7. Para entender el código

- `src/desktop/derived.rs`: estado del gestor, serialización y carga.
- `src/petrophysics.rs`: fórmulas y validación de parámetros.
- `src/export.rs`: CSV por versión y cotejo byte a byte.
- `docs/guia-del-codigo.md#7-el-gestor-de-curvas-derivadas`: explicación paso a paso del código.
