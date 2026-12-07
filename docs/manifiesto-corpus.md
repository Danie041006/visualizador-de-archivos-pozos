# Manifiesto local del corpus DLIS (B04 y B09)

```sh
python3 scripts/manifiesto-corpus.py              # manifiesto JSON en stdout
python3 scripts/manifiesto-corpus.py --verificar  # solo el resumen JSON
```

Requiere Python 3.10 o posterior y usa solo la biblioteca estándar. Ambas
invocaciones aplican las mismas comprobaciones, sin regenerar el inventario ni
escribir archivos. El JSON usa rutas relativas a la raíz del proyecto, un orden
estable y ninguna fecha de ejecución. Ante errores de verificación, el script
termina con código `1`, diagnostica por stderr y no emite JSON.

- **Cobertura y huellas:** coteja las rutas de los archivos locales con extensión
  `.dlis` (sin distinguir mayúsculas) con las de `SHA256SUMS` e `inventario.json`.
  Recalcula el SHA-256 y el tamaño leyendo cada archivo. Los `.lis` y los
  `.dlis.part` quedan fuera del inventario DLIS existente.
- **Fuente y licencia:** coteja el grupo y las descripciones de fuente, URL y
  licencia entre el inventario y `fuentes.json`. `documentada` indica que la
  declaración figura en la evidencia local. Para el archivo de aceptación se
  marca `pendiente` tanto la procedencia externa como la licencia, y se conserva
  la nota de procedencia y la restricción registrada. Las fuentes del catálogo sin
  archivos DLIS locales se listan aparte; Decatur está documentado como no
  descargado.
- **Tipo y rol:** las categorías explícitas de las rutas de Volve y Fallon y las
  identificaciones documentadas de FMI, USIT y Triple Combo con HNGS se apoyan en
  [`FUENTES.md`](../archivos_dlis/_procedencia/FUENTES.md). Cuando no hay una
  identificación respaldada, `tipo_registro` es `null` y su estado es `pendiente`.
  `dlisio-pruebas` tiene rol `fixture` y tipo de registro de campo `no_aplica`.
  `estado_lectura_inventario` conserva el resultado previo del lector: un archivo
  truncado o un fixture negativo puede tener un SHA-256 válido.
- **Duplicados:** cada ruta conserva sus metadatos. `duplicado_sha256` la marca
  si comparte SHA-256 con otra, y `duplicados_sha256` enumera las rutas de cada
  grupo. `contenidos_unicos_sha256` cuenta huellas distintas; el manifiesto no
  identifica ni cuenta pozos.
