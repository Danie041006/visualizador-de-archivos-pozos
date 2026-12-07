# Investigación competitiva: qué problema resuelve el visor

**Fecha:** 2026-12-07  
**Alcance:** DLIS, petrofísica de registros de pozo, QC, procedencia y reproducibilidad.  
**Método:** documentación pública, artículos, reseñas y discusiones profesionales; no se ejecutaron Techlog, Geolog, Interactive Petrophysics ni WellCAD. No se hizo ingeniería inversa de software comercial. La extracción de REA sobre el binario propio está en [evidencia-rea.md](evidencia-rea.md).

---

## 1. Respuesta corta

El problema principal **no es que falte potencia de cálculo ni módulos petrofísicos**. Techlog, Geolog, Interactive Petrophysics (IP) y WellCAD tienen más interpretación, más módulos y más integración que este visor.

El problema es otro:

> **La cadena que convierte un byte del registro en una curva interpretada no es portable, visible ni verificable fuera del proyecto y de la licencia donde se construyó.**

En registros heredados, una unidad mal asumida, una corrección no documentada o una elección de matriz puede cambiar la interpretación **más que la geología**. El resultado final suele viajar como una curva o un PDF; las decisiones, los parámetros, la versión del software y los offsets del dato original se quedan atrás.

Las plataformas comerciales tienen QC y, en algunos casos, historial. Lo que no ofrecen —según la documentación pública revisada— es un **pasaporte abierto, pequeño y comprobable con un verificador independiente**, que conecte cada número con su byte, su unidad, su fórmula y sus parámetros, sin exigir el software original.

Ese es el hueco que el visor puede ocupar: **una capa de auditoría y procedencia, local-first y neutral de proveedor**, no un reemplazo de Techlog.

---

## 2. La evidencia del problema

### 2.1. Unidades y supuestos ocultos cambian la interpretación

Un estudio de 2026 procesó 1.210 registros de Teapot Dome (Wyoming) y un piloto de 300 pozos de Kansas. Dentro de un mismo archivo/colección encontró:

- densidad en kg/m³ junto a g/cm³;
- tiempo de tránsito en µs/m junto a µs/ft;
- porosidad neutrón en porcentaje junto a fracción;
- un 23,0 % de muestras con porosidad de densidad **negativa** al asumir una sola matriz mineral;
- dos esquemas de asignación de matriz, ambos defendibles, que marcaron **21,2 % y 39,2 %** de muestras como porosidad secundaria y **señalaron pozos distintos** como fuente de la señal.

Los autores concluyen que el error de una decisión de procesamiento puede ser mayor que la señal que se pretende resolver, y que los flujos automáticos lo propagan sin avisar.

**Fuente:** Gyasi et al., *Four Quality-Control Failure Modes in Public Wireline-Log Archives*, Scientific Journal of Engineering and Technology, 2026. DOI `10.69739/sjet.v3i2.2440`.  
<https://journals.stecab.com/sjet/article/view/2440>

### 2.2. No hay un proceso estándar para asegurar el QC

Un trabajo de la IFEDC/Springer señala que **no existen procesos estándar de la industria** para asegurar la calidad de los registros almacenados. Los datos suelen no estar listos cuando se necesitan, se pierde tiempo crítico y se asume incertidumbre adicional. El artículo propone un marco y, sobre todo, un **sistema para registrar los hallazgos de QC**.

**Fuente:** Storey, M., *Demystifying Well Log Quality Control*, IFEDC 2019, Springer, 2020. DOI `10.1007/978-981-15-2485-1_330`.  
<https://link.springer.com/chapter/10.1007/978-981-15-2485-1_330>

### 2.3. La trazabilidad al entorno de adquisición se pierde

Un paper de SLB sobre QC con machine learning describe datos de campos maduros del Medio Oriente con décadas de antigüedad, herramientas y lodos distintos. Señala que **con frecuencia falta trazabilidad a las condiciones del pozo y del experimento** necesarias para aplicar correcciones consistentes; por eso los petrofísicos hacen un QC y una edición sustanciales antes de interpretar.

**Fuente:** Akkurt et al., *Machine-Learning-Assisted Well-Log Data Quality Control and Preprocessing Lab*, SPE-211719-MS, SLB.  
<https://www.slb.com/resource-library/technical-paper/di/spe-211719-ms>

### 2.4. El archivo no es el dato: hay versiones y silos

Un libro blanco de gestión de datos de pozos describe el problema de las versiones: un registro se procesa e interpreta; se conservan el crudo y el “producto terminado”, pero los intermedios y las decisiones quedan dispersos. Añade que la digitalización **no eliminó los silos**, sino que complicó la integración entre disciplinas y equipos.

**Fuente:** Katalyst Data Management, *Wells and Well Logs White Paper*, 2023/2024.  
<https://www.katalystdm.com/wp-content/uploads/2024/12/Wells-and-Well-Logs-White-Paper-9-8-23.pdf>

### 2.5. Un resultado sin procedencia es solo un número

Un artículo de 2026 sobre procedencia en petrofísica lo formula con claridad: la porosidad efectiva puede pasar por una docena de decisiones —selección de curva, conversión de unidades, corrección ambiental, densidad de matriz, densidad de fluido, corrección de arcilla, suavizado, política de intervalos— y **ninguna es visible en la curva final**. La procedencia debe conectar el resultado con sus entradas, parámetros, versiones de software y decisiones humanas; importan la identidad, la inmutabilidad y el análisis de impacto.

**Fuente:** Kyle Jones, *Well Log and Petrophysics Provenance with Rust*, Medium, 14 sep 2026.  
<https://medium.com/@kyle-t-jones/well-log-and-petrophysics-provenance-with-rust-c033f6b16060>

> Este antecedente es directamente relevante para la novedad del proyecto. No se puede afirmar que la idea de “procedencia petrofísica” sea nueva. La oportunidad está en la **forma concreta, abierta, local y verificable** de implementarla y en el flujo de trabajo para no programadores.

### 2.6. El formato sigue siendo una barrera

DLIS es el formato binario dominante, pero la documentación pública lo describe como tecnología antigua, con dialectos por proveedor, herramientas escasas y documentación pobre. Las librerías abiertas como `dlisio` son robustas y correctas, pero son **bibliotecas para programadores**, no un flujo de auditoría para geólogos o ingenieros. El formato JSON Well Log se creó justamente para escapar de esa trampa, pero todavía no reemplaza al DLIS.

**Fuentes:**  
- Viggen, *Extracting data from DLIS files*: <https://erlend-viggen.no/dlis-files>  
- Petroware, *Log I/O*: <https://petroware.no/logio.html>  
- JSON Well Log Format: <https://jsonwelllogformat.org>  
- `dlisio`: <https://github.com/equinor/dlisio>  
- `dlisio` docs: <https://dlisio.readthedocs.io>

### 2.7. El handoff entre disciplinas ya es un cuello de botella

Un artículo de CSEG describe el “Catch-22”: los geofísicos suelen depender de petrofísicos para editar los registros, y muchos petrofísicos no saben exactamente qué necesita el geofísico para una traza sintética. El resultado es que se usan registros sin editar o se pierde tiempo y dinero.

**Fuente:** CSEG RECORDER, *The New Role of Petrophysics in Geophysical Interpretation*.  
<https://csegrecorder.com/articles/view/the-new-role-of-petrophysics-in-geophysical-interpretation>

### 2.8. La auditoría existe, pero es de proyecto

Sería injusto decir que las plataformas comerciales “no tienen auditoría”.

- **WellCAD** documenta un *Log History*: auditoría por contenedor de datos y paso de procesamiento.
- **Techlog Studio** (el repositorio corporativo de Techlog) documenta historial y *audit trail* para gobiernos de datos.
- **IP** tiene un módulo de **Log QC** para marcar outliers, datos faltantes y problemas de hoyo.
- **Geolog** declara explícitamente que reduce el carácter de “caja negra” al permitir ver y modificar los módulos.

El problema no es la ausencia total de estas funciones. Es que la auditoría vive **dentro del proyecto, del módulo o del repositorio del proveedor**. El revisor externo no recibe un paquete pequeño, legible y comprobable con los bytes y parámetros; recibe una curva, un PDF o un proyecto que requiere la misma licencia.

**Fuentes:**  
- WellCAD / Mount Sopris, *WellCAD Basic*: <https://mountsopris.com/store/WellCAD-Basic-Version-5-2-Well-Log-Processing-Software-p68864615>  
- WellCAD FAQ: <https://wellcad.com/frequently-asked-questions>  
- SLB, *Critical Data in Capable Hands — A Studio for Techlog Success Story*, 2019: <https://www.software.slb.com/-/media/software-media-items/software/documents/external/technical-presentations/sis-global-forum-2019/da/critical-data-in-capable-hands--a-studio-for-techlog-success-story.pdf>  
- Geoactive, *Well Log Data Management Software* (módulo Log QC de IP): <https://www.geoactive.com/resources/well-log-data-management-software>  
- Geolog, *Formation Evaluation* (folleto): <https://www.geoforce.com.tw/pdf/Geolog_Nov_2020.pdf>

---

## 3. Comparación honesta

La comparación es **documental**, no una prueba de escritorio. No se tuvieron licencias ni se ejecutaron los productos comerciales. “No encontrado” significa que no apareció en la documentación pública revisada, no que no exista.

| Plataforma | Fortaleza real | Qué resuelve bien | Qué no resuelve para este nicho | Evidencia |
| --- | --- | --- | --- | --- |
| **SLB Techlog** | Plataforma integrada de pozo: petrofísica, geomecánica, producción, Multimin, Python API, multiwell. | Interpretación avanzada, modelado mineralógico, flujos de pozo completo. | Ecosistema propietario y pesado; coste y formación altos; la evidencia byte a byte no se presenta como un paquete abierto e independiente. | Wikipedia; reseñas; documentación SLB |
| **AspenTech Geolog** | Petrofísica geológica, multiwell, workflows contextuales, integración con OSDU, módulos de saturación y núcleos. | Estudios de campo, integración geología-petrofísica, automatización. | Proyecto propietario; la cadena de decisión no se exporta como evidencia verificable por un tercero sin Geolog. | SPWLA; folleto Geolog; notas de OSDU |
| **Interactive Petrophysics (IP)** | Interfaz muy usable, métodos clásicos, módulo Log QC, OSDU, módulos de petrofísica y producción. | Quick-look, QC visual, interpretación clásica rápida. | La auditoría y el QC son del proyecto; no hay pasaporte byte a byte portable. Coste por módulos. | Geoactive; folleto IP; reseñas |
| **WellCAD** | Edición, presentación, imágenes de pozo, layout, historial por contenedor. | Presentación de registros, edición, integración de imágenes y core. | Orientado a Windows y a documento/proyecto; no es una capa abierta de auditoría byte a byte entre herramientas. | WellCAD FAQ; ficha Mount Sopris |
| **dlisio** | Lector DLIS/LIS correcto, robusto, open source, con tests. | Parseo y acceso programático a datos y metadatos. | Requiere Python; no tiene GUI, QC, fichas, pasaportes ni flujo para no programadores. No escribe DLIS. | GitHub dlisio |
| **OpendTect** | Interpretación sísmica open source. | Sísmica, atributos, visualización. | No es petrofísica de registros ni auditoría de DLIS. | OpendTect |
| **Visor DLIS (este proyecto)** | DLIS local, evidencia byte a byte, fichas/pasaportes verificables, QC/units explícitos, CSV reproducible, gestor de derivadas. | Auditar una muestra, una curva o un cálculo; enseñar de dónde sale cada número; entregar un CSV que otro puede comprobar. | No compite en interpretación avanzada, multiwell, sísmica, geomecánica, producción ni 3D. | Código y pruebas locales |

### Lo que ya tenemos

| Capacidad | Estado |
| --- | --- |
| Abrir DLIS v1 en solo lectura, conservar SHA-256 y offsets | Sí |
| Ficha de muestra con bytes, intervalo, `FRAMENO`, `SOURCE` y sumas de control | Sí |
| Pasaporte verificable de φD, Vsh y HTPR | Sí |
| CSV de curva original, Vsh y φD con evidencia por fila | Sí |
| Verificador CLI por lote | Sí |
| Comparación de versiones y persistencia explícita por texto | Sí |
| Pistas HNGS, HCGR, Th–K, densidad–neutrón y triple combo | Sí |
| QC por familia con evidencia | **En ejecución en este corte** |
| Ficha de unidad con conversión y factor | **En ejecución en este corte** |
| Multiwell, interpretación mineralógica, sísmica, geomecánica, 3D | No; fuera de alcance |

---

## 4. El problema, en una frase defendible

> **El visor no intenta ser mejor que Techlog interpretando. Intenta ser mejor que cualquier plataforma comercial haciendo que la interpretación sea **auditable y reproducible fuera de la plataforma**.**

Esto se traduce en cuatro preguntas que el producto debe responder siempre:

1. ¿De qué byte salió este número?
2. ¿Qué unidad se declaró y qué conversión se aplicó?
3. ¿Qué fórmula, parámetros y versión produjeron este resultado?
4. ¿Puede otra persona comprobarlo sin comprar mi software?

---

## 5. La propuesta de innovación

### 5.1. Producto: capa de evidencia, no plataforma de interpretación

La propuesta es un **“evidence layer”** local-first:

- Abre el DLIS original y no lo modifica.
- Muestra el dato, su unidad, su byte y su contexto.
- Calcula curvas derivadas con fórmula, parámetros y versión.
- Genera un **paquete de evidencia** pequeño: manifiesto + CSV + verificador.
- Permite que un revisor externo confirme el paquete sin la app.
- Exporta a LAS/CSV para que Techlog, Geolog o IP sigan interpretando; el visor no les quita el trabajo, les entrega el contexto.

### 5.2. Cuña inicial

La cuña no es “petrofísica completa”. Es:

1. **Auditoría de unidades y QC** en registros heredados.
2. **Pasaporte de cálculo** por muestra y por curva.
3. **Handoff verificable** entre disciplinas y empresas.
4. **Enseñanza**: explicar por qué un número es un dato, un cálculo o una interpretación.

### 5.3. Lo que no se va a afirmar

- Que reemplaza a Techlog, Geolog, IP o WellCAD.
- Que es un estándar de la industria.
- Que una ficha certifica la calidad o el origen del registro.
- Que la comparación comercial es una prueba de escritorio; es documental.
- Que la idea es patentable por sí sola: hay antecedentes de procedencia y QC. La posible novedad está en la **combinación abierta, local y verificable**, y eso requiere revisión legal.

---

## 6. Plan de ejecución

### Corte 1 — ahora (ejecutado en este turno)

- **D08**: ficha de unidad copiable, con valor declarado, unidad, conversión y factor.
- **E05**: panel de QC por curva con conteos, referencia explícita y primeras filas marcadas con bytes.
- Pruebas y documentación.
- Evidencia de REA sobre el propio binario y su deuda de SBOM.

### Corte 2 — ejecutado parcialmente

- **Paquete de evidencia v1 (hecho):** CSV + manifiesto CSV + LEEME; el verificador comprueba hashes, filas y reproduce el CSV. Ver [guía](guia-evidencia.md).
- Exportación LAS 2.0 con procedencia en cabecera (hecha); la evidencia por fila sigue en el paquete CSV. Falta probarla con Techlog/Geolog/IP licenciados.
- Prueba con un revisor externo: ¿puede explicar el resultado sin el visor? Pendiente.
- Botón de escritorio para crear el paquete. Pendiente (D10).

### Corte 3 — investigación

- Entrevistas a 5–12 geólogos, geofísicos e ingenieros.
- Tareas: encontrar un error de unidad, explicar una muestra, verificar un cálculo, entregar un resultado a otra disciplina.
- Métricas: tiempo, errores, confianza, % de valores con evidencia, tasa de verificación independiente.
- Comparación con línea base: `dlisio` + script + hoja de cálculo.

### Criterios de éxito

- Un revisor externo verifica el paquete con un comando y sin la app.
- Una persona no programadora encuentra una unidad sospechosa en menos de 2 minutos.
- El 100 % de las filas exportadas conserva offset y bytes.
- El handoff a otra herramienta no pierde fórmula, parámetros ni hash.
- Al menos 3 de 5 participantes completan la tarea sin ayuda.

---

## 7. Fuentes y límites

- No se ejecutaron productos comerciales ni se extrajeron binarios de ellos.
- Las citas de precios, aprendizaje o requisitos provienen de reseñas públicas, no de una evaluación controlada.
- Las ausencias (“no encontrado”) son ausencias en la documentación revisada, no pruebas de inexistencia.
- La investigación de patentes es preliminar; no es una opinión legal.
- Los datos del corpus tienen licencias distintas; no se publican.

**Fuentes principales:** las enlazadas en cada sección, más:

- Techlog, Wikipedia: <https://en.wikipedia.org/wiki/Techlog>
- Revisión independiente de Techlog: <https://phoenix3dart.com/schlumberger-techlog-review>
- Comparativa Techlog/IP (reseña): <https://geoloil.com/Techlog-versus-GeolOil.php>
- Geolog en SPWLA: <https://www.spwla.org/SPWLA/SPWLA/Technical/Software/PARADIGM_GEOPHYSICAL_CORP.aspx>
- IP, folleto 2024: <https://www.geoactive.com/hubfs/IP_brochure_24.pdf>
- FAIR data principles: <https://datascience.codata.org/articles/10.5334/dsj-2020-013>
- OnePetro, *End-to-End Data Provenance*: <https://onepetro.org/SPEATCE/proceedings/15ATCE/2-15ATCE/D021S011R006/180260>
