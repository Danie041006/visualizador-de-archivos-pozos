# Guía del paquete de evidencia

Un **paquete de evidencia** es una carpeta pequeña que reúne:

- el CSV completo de una curva;
- un manifiesto con hashes, identidad y parámetros;
- un `LEEME.txt` con instrucciones.

La idea es que otra persona pueda comprobar el CSV **sin abrir el visor** y sin depender de un proyecto propietario. Solo necesita el DLIS original y el verificador.

## 1. Crear el paquete

Primero exporta una curva a CSV desde el visor, o usa un CSV ya verificado. Después:

```sh
cargo run --release --locked --no-default-features --example empaquetar_evidencia -- \
  archivos_dlis/1API_0001__PR_1API_0001__PR.dlis \
  /ruta/control.csv \
  /ruta/paquete-comcen-010
```

El directorio de destino debe ser **nuevo o estar vacío**. Si ya contiene archivos, el comando se niega para no sobrescribir nada.

Salida de ejemplo:

```text
Paquete creado: 585 filas, 6e7cd428ad76f2ac0454601b7bd6e536682f2c940056773c8ba040942dc2ab8e · /ruta/paquete-comcen-010
```

## 2. Verificar el paquete

```sh
cargo run --release --locked --no-default-features --example verificar_evidencia -- \
  archivos_dlis/1API_0001__PR_1API_0001__PR.dlis \
  /ruta/paquete-comcen-010
```

Salida:

```text
Paquete verificado: 585 filas · SHA-256 del CSV 6e7cd428ad76f2ac0454601b7bd6e536682f2c940056773c8ba040942dc2ab8e
```

Si alguien agrega un salto de línea, cambia una coma o re-guarda el CSV con una hoja de cálculo, el hash deja de coincidir y el comando falla. Eso no significa que el dato sea falso: significa que el archivo **ya no es byte a byte el que se verificó**.

## 3. Qué contiene

```text
paquete-comcen-010/
├── control.csv
├── manifiesto.csv
└── LEEME.txt
```

### `manifiesto.csv`

Una fila con:

| Campo | Qué guarda |
| --- | --- |
| `esquema` | `visor-dlis-evidencia-1`. |
| `sha256_dlis` | Huella del DLIS original. |
| `sha256_csv` | Huella del CSV exacto del paquete. |
| `archivo_csv` | Nombre del CSV. |
| `filas` | Número de filas. |
| `esquema_csv` | `visor-dlis-vsh-1`, `visor-dlis-phi-d-1` o `visor-dlis-lectura-1`. |
| `grupo`, `archivo_logico`, `curva` | Identidad del grupo y la curva. |
| `formula` | Fórmula del cálculo, si existe. |
| `parametros` | `grmin=20;grmax=150;recorte_0_1=false`, por ejemplo. |
| `version_visor` | Versión del binario que creó el paquete. |

No se guarda una fecha de creación. Así, el mismo CSV y el mismo DLIS producen un manifiesto determinista y fácil de comparar.

### `LEEME.txt`

Explica qué contiene el paquete, cómo verificarlo y qué **no** prueba. Está pensado para alguien que recibe la carpeta por correo o en un repositorio.

## 4. Qué prueba y qué no

**Prueba:**

- que el CSV se reproduce desde el DLIS original;
- que el hash del DLIS coincide;
- que el hash del CSV coincide;
- que el número de filas es el declarado;
- que la identidad del grupo, la curva, la fórmula y los parámetros coinciden con el CSV.

**No prueba:**

- autoría;
- que el DLIS sea auténtico o de buena calidad;
- que la interpretación geológica sea correcta;
- que el CSV siga siendo válido si se re-guarda con otra herramienta;
- que el manifiesto no haya sido editado: si se edita, el hash del CSV deja de coincidir.

No es una firma digital. Es una **cadena de consistencia reproducible**.

## 5. Por qué no basta el CSV

El CSV ya contiene el SHA-256, los offsets y los parámetros. El paquete agrega:

- un archivo pequeño que dice **cuál es el CSV exacto** que se verificó;
- el hash del CSV, que detecta re-guardados;
- una instrucción de verificación para otra persona;
- una separación clara entre “datos” y “manifiesto”.

Es la diferencia entre enviar una curva y enviar una curva **con su acta de verificación**.

## 6. Handoff a otras herramientas

El CSV se puede abrir en Python, R, una hoja de cálculo o un pipeline que alimente Techlog, Geolog o IP. El paquete conserva el contexto para que el revisor sepa qué curva, qué fórmula y qué parámetros produjeron esos números.

El visor no reemplaza esas plataformas: les entrega un insumo **auditable**.

## 7. Límites actuales

- El verificador es un ejemplo de Rust; todavía no hay un binario independiente sin el proyecto.
- No hay firma criptográfica ni sello de tiempo.
- El paquete se puede crear por CLI o desde **Crear paquete de evidencia**, junto al aviso de CSV guardado en el escritorio.
- El manifiesto usa CSV, no JSON; es legible y no necesita dependencias nuevas.
- El DLIS original sigue siendo necesario para la verificación completa.

## 8. Para entender el código

- `src/bundle.rs`: crea y verifica el paquete.
- `write_bundle`: copia el CSV, calcula hashes y escribe manifiesto y LEEME.
- `verify_bundle`: lee el manifiesto, comprueba hashes y reproduce el CSV.
- `examples/empaquetar_evidencia.rs` y `examples/verificar_evidencia.rs`: interfaz de línea de comandos.
- `tests/sesion_sintetica.rs`: prueba de ida y vuelta, alteración y no sobrescritura.

La explicación general del código está en la [guía del código](guia-del-codigo.md).
