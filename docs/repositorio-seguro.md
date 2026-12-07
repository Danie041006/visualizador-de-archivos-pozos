# Crear el repositorio sin subir lo que no debes

Esta guía es para pasar el proyecto de WSL a Debian y crear el repositorio sin publicar el corpus DLIS, credenciales ni artefactos locales.

## 1. Decisión primero: qué es público y qué no

Hay tres cosas distintas:

| Contenido | ¿Va a Git? | Motivo |
| --- | --- | --- |
| Código, tests sintéticos, documentación, scripts | Sí | Es el proyecto |
| `Cargo.lock`, `Cargo.toml`, `.github/` | Sí | Build reproducible |
| `archivos_dlis/` y cualquier `.dlis`, `.lis` o `.las` | **No por defecto** | Licencias distintas; el original del semillero no tiene derechos de redistribución confirmados |
| `target/`, `dist/`, paquetes, CSV/LAS exportados | No | Artefactos locales y reproducibles |
| `LICENSE` | Cuando se decida | Sin licencia, un repo público no concede reutilización |
| Capturas de `docs/` | Revisar una por una | Algunas muestran el DLIS original del semillero |
| `.env`, claves, tokens, `id_rsa` | Nunca | Secretos |

La recomendación práctica es **separar código y datos**:

- repositorio `visor-dlis` para el código;
- corpus en un disco cifrado o backup local, fuera de Git;
- si algún día se publica un fixture, que sea pequeño, con licencia explícita (por ejemplo IODP CC0) y con su hash.

No uses Git LFS para datos restringidos: LFS sigue subiendo el contenido a un servidor.

## 2. El `.gitignore` ya está preparado

El archivo `.gitignore` de la raíz:

- ignora `target/`, `dist/`, paquetes, exportaciones y logs;
- ignora todo el corpus y los `.dlis/.lis/.las`;
- deja visibles `archivos_dlis/README.md` y `archivos_dlis/_procedencia/` (metadatos, fuentes, licencias, hashes; no los registros);
- ignora `.env`, claves, credenciales, `.ssh/`, `.aws/`;
- ignora cachés de Python, IDE y sistema operativo.

Comprueba lo que Git ve de verdad:

```bash
git init
git add .
git status --short
git check-ignore -v archivos_dlis/1API_0001__PR_1API_0001__PR.dlis
git check-ignore -v target/release/visor-dlis
git check-ignore -v .env
```

`git check-ignore` debe responder con la regla que los excluye. Si un archivo aparece en `git status` y no debería, **no hagas commit todavía**.

## 3. Revisión automática antes del primer commit

```bash
scripts/revisar-repo.sh
```

El script revisa:

- archivos mayores de 5 MB fuera de `target/` y del corpus;
- tamaño del corpus;
- patrones obvios de secretos;
- presencia de `LICENSE`;
- archivos prohibidos ya trackeados;
- datos del corpus trackeados fuera de `_procedencia/`;
- estado de Git.

No borra, no inicializa y no hace commit. Si reporta un problema, se corrige antes de seguir.

## 4. Primer commit seguro

Desde Debian, con el código copiado o clonado:

```bash
cd ~/visor-dlis
git init
git add .
scripts/revisar-repo.sh
git status --short
git diff --cached --stat
```

Mira el listado. No deberías ver:

- ningún `.dlis`, `.lis`, `.las`;
- nada de `target/`, `dist/` o paquetes;
- ningún `.env`, `.pem`, `.key` o `id_rsa`;
- capturas que muestren datos sin derechos.

Si todo está bien:

```bash
git commit -m "Visor DLIS: lector, evidencia, QC y exportaciones"
git branch -M main
```

Crea el repositorio en GitHub **privado primero**. Luego:

```bash
git remote add origin git@github.com:TU_USUARIO/visor-dlis.git
git push -u origin main
```

## 5. Configuración de GitHub

En el repositorio:

- **Private** al principio. Pasar a público solo con licencia y derechos de datos decididos.
- Activa **2FA** en la cuenta.
- Activa **Secret scanning** y **Push protection**.
- Activa **Dependabot alerts** para las dependencias de Cargo.
- Protege `main`: sin push directo, revisión obligatoria, checks de CI.
- No pongas secretos en Actions; usa secretos del repositorio si algún día hacen falta.
- No subas el corpus ni en Releases ni en artifacts.

## 6. Si algo se sube por error

**Antes de hacer push:** quita el archivo del índice, confirma que `.gitignore` lo cubre y vuelve a commitear:

```bash
git rm --cached archivo.dlis
git status --short
git commit --amend
```

**Después de hacer push:** asume que ya está expuesto.

- Si es un secreto: revócalo/rota inmediatamente.
- Si son datos restringidos: elimina el repositorio o reescribe la historia con `git filter-repo` y fuerza el push; contacta a GitHub Support para que purgue cachés.
- No basta con `git rm` en un commit nuevo: la historia anterior sigue teniendo el archivo.
- Si el repositorio era público, cualquiera pudo clonarlo. No prometas confidencialidad después.

## 7. Migrar de WSL a Debian

No copies `target/` ni `archivos_dlis/` dentro del repo.

```bash
# En Debian, desde el repo de código
cargo --version
rustc --version
cargo test --release --locked --no-default-features
cargo build --release --locked --bin visor-dlis
```

Dependencias de escritorio en Debian/Ubuntu:

```bash
sudo apt-get install -y \
  libxkbcommon-dev libxkbcommon-x11-dev libx11-dev libxi-dev \
  libxcursor-dev libxrandr-dev libxinerama-dev libxcb1-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libgl1-mesa-dev libegl1-mesa-dev libwayland-dev
```

Copia el corpus por separado, por ejemplo desde un disco cifrado:

```bash
rsync -a --info=progress2 /media/disco/archivos_dlis/ ~/visor-dlis/archivos_dlis/
sha256sum -c archivos_dlis/_procedencia/SHA256SUMS
```

No copies `target/desktop-runtime` de WSL: es específico del entorno. En Debian usa las bibliotecas del sistema o vuelve a preparar el runtime.

## 8. Qué pasa con los tests del corpus

Las pruebas que necesitan el DLIS original están marcadas con `#[ignore]`. El CI puede correr:

```bash
cargo test --release --locked --no-default-features
```

Las pruebas reales se ejecutan en local cuando el corpus está disponible:

```bash
cargo test --release --locked --no-default-features --test archivo_real -- --ignored
```

Así el repo público no necesita distribuir datos restringidos.

## 9. Antes de hacerlo público

- Elige una licencia para el código o mantén el repo privado.
- Confirma derechos del original del semillero y de Volve.
- Revisa las capturas de `docs/` una por una.
- Revisa que `_procedencia/` no incluya documentos que no se puedan redistribuir.
- Decide si el corpus se queda local, en un disco cifrado o en un repositorio privado con acceso controlado.
- Añade una nota de seguridad/contacto si el repo será público.

## 10. Checklist final

```text
[ ] git status no muestra .dlis/.lis/.las
[ ] git status no muestra target/ ni dist/
[ ] scripts/revisar-repo.sh termina sin errores
[ ] no hay .env, claves ni tokens
[ ] capturas revisadas
[ ] LICENSE decidida o repo privado
[ ] corpus fuera de Git y con backup
[ ] CI usa tests sintéticos
[ ] 2FA, secret scanning y push protection activos
```

Si quieres, en el siguiente paso puedo revisar el árbol ya copiado en Debian y dejarte el primer commit preparado sin ejecutarlo.
