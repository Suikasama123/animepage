#!/usr/bin/env bash
# Inicia la aplicación y publica una URL HTTPS temporal con Serveo.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! curl -fsS -m 2 http://127.0.0.1:5000/ >/dev/null 2>&1; then
  echo "Iniciando Nakama Store…"
  nohup setsid ./target/debug/nakama-store > /tmp/nakama-store.log 2>&1 < /dev/null &
  sleep 2
fi

if ! curl -fsS -m 2 http://127.0.0.1:5000/ >/dev/null 2>&1; then
  echo "No se pudo iniciar la aplicación. Revise /tmp/nakama-store.log" >&2
  exit 1
fi

LOG=/tmp/nakama-serveo.log
: > "$LOG"
nohup setsid ssh -o StrictHostKeyChecking=no \
  -o UserKnownHostsFile=/tmp/opencode/known_hosts_serveo \
  -o ServerAliveInterval=20 -o ServerAliveCountMax=3 \
  -o ExitOnForwardFailure=yes -R 80:localhost:5000 serveo.net \
  > "$LOG" 2>&1 < /dev/null &
disown || true

URL=""
for _ in $(seq 1 25); do
  URL=$(grep -oE 'https://[a-z0-9-]+\.serveousercontent\.com' "$LOG" | head -1 || true)
  [ -n "$URL" ] && break
  sleep 1
done

if [ -z "$URL" ]; then
  echo "No se obtuvo la URL del túnel. Revise $LOG" >&2
  exit 1
fi

printf '%s\n' "$URL" > instance/tunel-url.txt
echo
echo "Nakama Store en ejecución:"
echo "  Local:  http://127.0.0.1:5000"
echo "  Público: $URL"
echo
echo "La URL es temporal. Para detener: scripts/detener-demo.sh"
