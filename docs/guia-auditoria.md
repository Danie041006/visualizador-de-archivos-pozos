# Guía de auditoría de la sesión

El visor registra las acciones importantes de la sesión en un CSV con:

- hora Unix;
- archivo;
- SHA-256;
- acción;
- detalle.

No es una firma digital ni un *replay* determinista. Es un registro para saber qué se abrió, qué se miró y qué se verificó.

## 1. Cómo copiarla

En el inspector, junto a **Exportar curva original**, tienes dos acciones:

- **Copiar auditoría**: copia el texto al portapapeles y muestra **“Auditoría copiada al portapapeles”**.
- **Guardar auditoría**: abre un diálogo para guardar un CSV nuevo; no sobrescribe uno existente.

Formato:

```csv
hora_unix,archivo,sha256,accion,detalle
1765123456,1API_0001__PR_1API_0001__PR.dlis,0719…fbf6,abrir,1API_0001… · 34497862 bytes · SHA-256 0719…
1765123460,1API_0001__PR_1API_0001__PR.dlis,0719…fbf6,vista,COMCEN.010 / lógico 9 · RHOB · fila 307
1765123465,1API_0001__PR_1API_0001__PR.dlis,0719…fbf6,verificar ficha,aceptada · COMCEN.010 / lógico 9 · RHOB · fila 307
```

## 2. Qué acciones se registran

| Acción | Cuándo |
| --- | --- |
| `abrir` | Al construir la sesión, con nombre, tamaño y SHA-256. |
| `vista` | Al cambiar de grupo, curva o fila visible. |
| `verificar ficha` | Al verificar una ficha de muestra. |
| `verificar φD` | Al verificar un pasaporte de densidad. |
| `verificar Vsh` | Al verificar un pasaporte de Vsh. |
| `verificar registro` | Al verificar un lote o un texto genérico. |

Las verificaciones aceptadas y rechazadas se registran. Un rechazo guarda el motivo, truncado a 300 caracteres.

## 3. Límites

- Se conservan las **últimas 500** entradas.
- La hora es Unix en segundos, no una fecha legible.
- El registro no incluye el contenido completo de la ficha ni del pasaporte.
- No prueba autoría, calidad del registro ni integridad criptográfica.
- Todavía no hay *replay* automático: el CSV permite reconstruir la secuencia, no reejecutarla.
- Si se cierra el visor, el registro en memoria se pierde; hay que copiarlo o guardarlo antes.

## 4. Para qué sirve

- saber qué archivo y qué fila se revisaron;
- conservar el hash del DLIS junto a la acción;
- explicar una verificación aceptada o rechazada;
- preparar un handoff o una revisión;
- detectar si alguien abrió un archivo distinto del que cita.

## 5. Código

- `src/audit.rs`: `AuditLog`, `AuditEntry` y CSV.
- `Session::audit_csv` y `Session::audit_entries`.
- `Session::verify_*` registran el resultado.
- `src/desktop/mod.rs`: botones **Copiar auditoría** y **Guardar auditoría**.
- Pruebas: `audit::tests` y `tests/sesion_sintetica.rs`.
