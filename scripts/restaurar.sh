#!/usr/bin/env bash
# Restaura un respaldo de Nakama Store. Detenga la aplicación antes de usarlo.
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "Uso: $0 respaldos/nakama-AAAAMMDD-HHMMSS.db" >&2
  exit 2
fi

ORIGEN="$1"
DESTINO="${DATABASE_PATH:-instance/nakama.db}"
SUFIJO="${ORIGEN}.sha256"

if [[ ! -f "$ORIGEN" ]]; then
  echo "No existe el respaldo: $ORIGEN" >&2
  exit 1
fi

if [[ -f "$SUFIJO" ]]; then
  echo "Verificando SHA-256…"
  (cd "$(dirname "$ORIGEN")" && sha256sum -c "$(basename "$SUFIJO")")
fi

if pgrep -f 'target/(debug|release)/nakama-store' >/dev/null 2>&1; then
  echo "Detenga la aplicación antes de restaurar (pgrep nakama-store)." >&2
  exit 1
fi

mkdir -p "$(dirname "$DESTINO")"
cp "$ORIGEN" "$DESTINO"
rm -f "${DESTINO}-wal" "${DESTINO}-shm"
chmod 600 "$DESTINO"
echo "Base restaurada en $DESTINO"
echo "Inicie la aplicación y valide el acceso con una cuenta de prueba."
