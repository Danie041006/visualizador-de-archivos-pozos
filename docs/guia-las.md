# Exportar a LAS 2.0 para handoff

El visor puede convertir un CSV ya verificado en un **LAS 2.0** para que la curva se abra en Techlog, Geolog, Interactive Petrophysics, WellCAD o cualquier lector LAS.

El LAS es la **curva de trabajo**. El CSV y el paquete de evidencia siguen siendo la **prueba**.

## 1. Comando

```sh
cargo run --release --locked --no-default-features --example csv_a_las -- \
  /ruta/vsh.csv /ruta/vsh.las
```

Salida:

```text
LAS creado: 585 filas, 0 nulas · /ruta/vsh.las
```

Si el destino existe, el comando se niega a sobrescribirlo.

## 2. Qué contiene la cabecera

El LAS conserva, en `~PARAMETER`:

- `SHA256`: huella del DLIS original;
- `SCHEMA`: esquema del CSV (`visor-dlis-vsh-1`, `visor-dlis-phi-d-1` o `visor-dlis-lectura-1`);
- `GROUP`: grupo del DLIS;
- `CHANNEL`: curva y su identidad;
- `SOURCE`: fuente declarada;
- `FORMULA`: fórmula del cálculo;
- `PARAMETERS`: parámetros del usuario;
- `CSVSCHEMA`: esquema de origen.

En `~WELL`:

```text
STRT.m 3954.066800
STOP.m 4043.068400
STEP.m 0.152400
NULL. -1.0E30
DIRECTION. ASCENDING
IRREGULAR. NO
```

En `~CURVE`:

```text
DEPT.m : EJE
VSH.v/v : VSH
```

## 3. El valor NULL

Los valores vacíos o no finitos del CSV se escriben como **`-1.0E30`**, no como `-999.25`.

Esto es deliberado: `-999.25` es un valor que el DLIS original puede contener y el visor usa como “posible hueco” en un caso concreto. Si se usara como NULL, se perdería esa distinción. El valor elegido queda declarado en `NULL.` y en el `LEEME` del paquete de evidencia.

## 4. Regularidad y dirección

- `STEP` es la diferencia entre las dos primeras filas.
- `IRREGULAR. YES` avisa si los pasos no son constantes.
- `DIRECTION. ASCENDING` o `DESCENDING` conserva el orden del archivo; el visor no reordena.

Un LAS con paso irregular puede necesitar revisión en la herramienta de destino. La curva no se remuestrea.

## 5. Qué se conserva y qué se pierde

**Se conserva:**

- profundidad y valor de cada fila;
- unidades declaradas;
- identidad del DLIS, grupo, curva, fuente, fórmula y parámetros;
- SHA-256 del archivo original;
- nulabilidad explícita.

**Se pierde:**

- los offsets y bytes por fila;
- la evidencia por muestra del CSV;
- los estados de QC fila a fila;
- la posibilidad de verificar el LAS contra el DLIS sin el CSV.

Por eso el flujo recomendado es:

1. exportar el CSV;
2. crear el paquete de evidencia;
3. convertir el CSV a LAS;
4. entregar el LAS para trabajar y el paquete para auditar.

## 6. Verificación independiente

El LAS de Vsh de `COMCEN.010` se abrió con `lasio`:

```text
curves ['DEPT', 'VSH']
samples 585
STRT 3954.0668
STOP 4043.0684
STEP 0.1524
NULL -1e+30
```

`lasio` leyó 585 muestras y los valores conservaron la precisión del CSV.

## 7. Límites

- Es exportación, no importación. Abrir LAS sigue siendo una evaluación aparte (C07).
- Exporta una sola curva y un eje; no vectores, imágenes ni espectros.
- El LAS 2.0 se escribe en ASCII; los textos no ASCII se transliteran para máxima compatibilidad.
- No sustituye el CSV de evidencia ni el pasaporte.
- No se ha probado todavía en Techlog/Geolog/IP con licencia; sí con `lasio`.

## 8. Código

- `src/las.rs`: lee el CSV, elige la columna de resultado, escribe la cabecera y las filas.
- `examples/csv_a_las.rs`: interfaz de línea de comandos.
- `tests/sesion_sintetica.rs`: prueba de 3 filas, NULL y no-clobber.
- `docs/guia-evidencia.md`: paquete que conserva la evidencia por fila.
