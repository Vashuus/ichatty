#!/usr/bin/env bash
set -euo pipefail

# Escaneo de privacidad: falla si hay datos sensibles/personales en archivos trackeados.
# Enfocado en lo que este proyecto prohíbe commitear.

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fail=0

echo "== Escaneo de privacidad =="
echo "Repositorio: $ROOT"

# 1) Archivos que no deben existir trackeados
forbidden_files=(
  "storage.json"
  ".env"
  ".env.local"
)
for f in "${forbidden_files[@]}"; do
  if git ls-files --error-unmatch "$f" >/dev/null 2>&1; then
    echo "[FAIL] Archivo prohibido trackeado: $f"
    fail=1
  fi
done

# 2) Patrones sensibles en archivos trackeados (excluye docs/ejemplos conocidos)
# Se revisa el contenido trackeado, no el working tree no trackeado.
mapfile -t tracked < <(git ls-files)
if [ ${#tracked[@]} -gt 0 ]; then
  # claves/tokens privados
  if grep -nEI -- '(-----BEGIN (RSA|OPENSSH|EC|PGP) PRIVATE KEY-----|AKIA[0-9A-Z]{16}|ghp_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{20,}|xox[baprs]-[A-Za-z0-9-]{10,})' "${tracked[@]}" 2>/dev/null; then
    echo "[FAIL] Posible secreto/clave privada detectado."
    fail=1
  fi

  # rutas personales absolutas (home) en código/config trackeado
  # permitimos menciones en docs (.md) porque documentan rutas de ejemplo
  mapfile -t code_files < <(git ls-files | grep -Ev '\.(md|txt)$|^LICENSE$|^vashuus\.md$' || true)
  if [ ${#code_files[@]} -gt 0 ]; then
    if grep -nE -- '(/home/[a-zA-Z0-9._-]+/|C:\\\\Users\\\\)' "${code_files[@]}" 2>/dev/null; then
      echo "[FAIL] Ruta personal absoluta detectada en código/config trackeado."
      fail=1
    fi
  fi

  # archivo storage.json embebido por nombre en código (referencia literal sospechosa fuera de docs)
  # (las menciones en docs son esperadas; el archivo real ya se bloqueó arriba)
fi

if [ "$fail" -ne 0 ]; then
  echo "Resultado: FALLÓ el escaneo de privacidad."
  exit 1
fi

echo "Resultado: OK (sin hallazgos de privacidad)."
