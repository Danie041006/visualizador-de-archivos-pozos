#!/bin/sh
# Revisa el árbol antes de crear o subir un repositorio.
# No inicializa git, no borra archivos y no hace commit.
set -eu
project_dir=$(CDPATH="" cd -- "$(dirname -- "$0")/.." && pwd)
cd "$project_dir"
problems=0
warn() { printf 'AVISO: %s\n' "$*" >&2; }
fail() { printf 'ERROR: %s\n' "$*" >&2; problems=$((problems + 1)); }
ok() { printf 'OK: %s\n' "$*"; }

[ -f .gitignore ] && ok "existe .gitignore" || fail "falta .gitignore"

# Archivos grandes que no deberían ir a Git.
big=$(find . -path ./.git -prune -o -path ./target -prune -o \
    -path ./archivos_dlis -prune -o -type f -size +5M -print | sort)
if [ -n "$big" ]; then
    fail "archivos mayores de 5 MB fuera de target/ y archivos_dlis/:"
    printf '%s\n' "$big" >&2
else
    ok "sin archivos >5 MB fuera del corpus/target"
fi

# El corpus no debe estar trackeado.
if [ -d archivos_dlis ]; then
    size=$(du -sh archivos_dlis 2>/dev/null | awk '{print $1}')
    ok "corpus local: $size (ignorado por .gitignore)"
else
    warn "no hay archivos_dlis/ en este árbol"
fi

# Secretos obvios; evita binarios y corpus.
if command -v rg >/dev/null 2>&1; then
    hits=$(rg -n --hidden --glob '!target/**' --glob '!archivos_dlis/**' \
        --glob '!.git/**' --glob '!Cargo.lock' \
        '(api[_-]?key|secret[_-]?key|access[_-]?token|BEGIN [A-Z ]*PRIVATE KEY|ghp_[A-Za-z0-9]{20,})' \
        . 2>/dev/null || true)
    if [ -n "$hits" ]; then
        fail "posibles secretos (revisa y elimina):"
        printf '%s\n' "$hits" >&2
    else
        ok "sin patrones obvios de secretos"
    fi
else
    warn "rg no está disponible; no se escanearon secretos"
fi

# Licencia del código.
if [ -f LICENSE ] || [ -f LICENSE.md ] || [ -f COPYING ]; then
    ok "hay un archivo de licencia"
else
    warn "no hay LICENSE: un repo público sin licencia no concede derechos de reutilización"
fi

# Estado de git, si existe.
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    echo "--- git status"
    git status --short
    tracked=$(git ls-files)
    bad=$(printf '%s\n' "$tracked" | grep -Ei '(^|/)(target|dist|paquetes|exports|auditorias)/|\.(dlis|lis|las|pem|key|p12|pfx|zip|tar|tgz|7z)$|(^|/)\.env' || true)
    if [ -n "$bad" ]; then
        fail "archivos prohibidos ya trackeados:"
        printf '%s\n' "$bad" >&2
    else
        ok "git no tiene datos/binarios prohibidos por extensión"
    fi
    if printf '%s\n' "$tracked" | grep -q '^archivos_dlis/' \
        && ! printf '%s\n' "$tracked" | grep -Eq '^archivos_dlis/(README\.md|_procedencia/)'; then
        fail "hay datos del corpus trackeados fuera de _procedencia/"
    fi
else
    warn "este directorio todavía no es un repositorio git"
fi

# Resumen de archivos que sí se subirían (si ya hay repo).
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    echo "--- archivos versionados: $(git ls-files | wc -l)"
    echo "--- archivos en el índice por extensión (top):"
    git ls-files | sed 's/.*\.//' | sort | uniq -c | sort -nr | head -10
fi

if [ "$problems" -ne 0 ]; then
    printf '\n%d problema(s). Corrige antes de commit/push.\n' "$problems" >&2
    exit 1
fi
printf '\nRevisión completada sin errores.\n'
