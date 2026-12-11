#!/usr/bin/env bash
# Genera un certificado autofirmado solo para desarrollo/demostración local.
# En producción use un certificado emitido por una CA pública (Let's Encrypt).
set -euo pipefail

DESTINO="${1:-certs}"
mkdir -p "$DESTINO"

openssl req -x509 -newkey rsa:2048 -sha256 -days 365 -nodes \
  -keyout "$DESTINO/dev-key.pem" \
  -out "$DESTINO/dev-cert.pem" \
  -subj "/O=Nakama Store/OU=Desarrollo/CN=localhost" \
  -addext "subjectAltName=DNS:localhost,IP:127.0.0.1" \
  -addext "keyUsage=digitalSignature,keyEncipherment" \
  -addext "extendedKeyUsage=serverAuth"

chmod 600 "$DESTINO/dev-key.pem"
echo "Certificado generado en $DESTINO/dev-cert.pem"
echo "Clave privada en $DESTINO/dev-key.pem (permisos 600)"
echo "Advertencia: es un certificado autofirmado; el navegador mostrará una advertencia."
