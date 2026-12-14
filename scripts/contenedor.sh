#!/usr/bin/env bash
set -euo pipefail
umask 077
export BIND_ADDR=0.0.0.0:5443 USE_TLS=true COOKIE_SECURE=true FORCE_HTTPS=false
export SSL_CERT=instance/certs/dev-cert.pem SSL_KEY=instance/certs/dev-key.pem
export DATABASE_PATH=instance/aniverse.db
if [[ ! -s instance/.env ]]; then
  if [[ -e "$DATABASE_PATH" ]]; then
    echo "Falta la configuración original del volumen. Recupere las claves antes de iniciar." >&2
    exit 1
  fi
  generar-secretos > instance/.env.tmp
  mv instance/.env.tmp instance/.env
fi
if [[ ! -s "$SSL_KEY" || ! -s "$SSL_CERT" ]]; then
  bash scripts/generar-certificado.sh instance/certs >/dev/null
fi
if [[ ! -e "$DATABASE_PATH" ]]; then
  seed >/dev/null
fi
exec aniverse
