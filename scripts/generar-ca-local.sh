#!/usr/bin/env bash
# Genera una CA local y un certificado de servidor firmado por ella.
#
# Uso:
#   bash scripts/generar-ca-local.sh [directorio]
#
# Luego importe certs/aniverse-ca.pem como autoridad de confianza en el
# navegador o en el almacén del sistema. Sin ese paso el navegador seguirá
# mostrando una advertencia, porque la CA es privada.
set -euo pipefail

DESTINO="${1:-certs}"
mkdir -p "$DESTINO"

CA_KEY="$DESTINO/aniverse-ca.key"
CA_CERT="$DESTINO/aniverse-ca.pem"
SRV_KEY="$DESTINO/dev-key.pem"
SRV_CERT="$DESTINO/dev-cert.pem"
CSR="$DESTINO/dev.csr"
EXT="$DESTINO/dev.ext"
SERIAL="$DESTINO/aniverse-ca.srl"

if [ -f "$CA_KEY" ] || [ -f "$CA_CERT" ]; then
  echo "Ya existe una CA en $DESTINO."
  echo "Elimine $CA_KEY y $CA_CERT si desea regenerarla."
  exit 1
fi

echo "1/4 · Generando la clave de la CA local…"
openssl genrsa -out "$CA_KEY" 4096
chmod 600 "$CA_KEY"

echo "2/4 · Creando el certificado de la CA…"
openssl req -x509 -new -key "$CA_KEY" -sha256 -days 3650 \
  -out "$CA_CERT" \
  -subj "/O=AniVerse/OU=Laboratorio/CN=AniVerse Local CA" \
  -addext "basicConstraints=critical,CA:TRUE,pathlen:0" \
  -addext "keyUsage=critical,keyCertSign,cRLSign"

echo "3/4 · Generando la clave y la solicitud del servidor…"
openssl genrsa -out "$SRV_KEY" 2048
chmod 600 "$SRV_KEY"
openssl req -new -key "$SRV_KEY" -out "$CSR" \
  -subj "/O=AniVerse/OU=Demostracion/CN=localhost"

cat > "$EXT" <<'EOF'
basicConstraints=CA:FALSE
keyUsage=critical,digitalSignature,keyEncipherment
extendedKeyUsage=serverAuth
subjectAltName=DNS:localhost,IP:127.0.0.1,DNS:aniverse.local
EOF

echo "4/4 · Firmando el certificado del servidor con la CA local…"
openssl x509 -req -in "$CSR" -CA "$CA_CERT" -CAkey "$CA_KEY" \
  -CAcreateserial -out "$SRV_CERT" -days 397 -sha256 -extfile "$EXT"

rm -f "$CSR" "$EXT"
chmod 600 "$SRV_KEY"

cat > "$DESTINO/instalar-ca.md" <<'EOF'
# Instalar la CA local de AniVerse

El archivo `aniverse-ca.pem` es la autoridad de certificación privada. Solo debe
instalarse en equipos controlados por el equipo del proyecto.

## Linux (Debian/Ubuntu, almacén del sistema)

```bash
sudo cp certs/aniverse-ca.pem /usr/local/share/ca-certificates/aniverse-ca.crt
sudo update-ca-certificates
```

## Firefox

Configuración → Privacidad y seguridad → Certificados → Ver certificados →
Autoridades → Importar → seleccionar `aniverse-ca.pem` → confiar en este CA para
identificar sitios web.

## Chrome / Edge en Linux

Suelen usar el almacén del sistema. Si no lo detectan, abrir
`chrome://certificate-manager` (o `edge://certificate-manager`) e importar
`aniverse-ca.pem` como autoridad de confianza.

## Windows

`certmgr.msc` → Entidades de certificación raíz de confianza → Todas las tareas
→ Importar → `aniverse-ca.pem`.

## macOS

Acceso a Llaveros → Sistema → importar `aniverse-ca.pem` → doble clic →
Confiar → “Confiar siempre”.

## Importante

- Después de instalar la CA, reinicie el navegador.
- El certificado solo es válido para `localhost`, `127.0.0.1` y `aniverse.local`.
- Para `aniverse.local`, agregue `127.0.0.1 aniverse.local` a `/etc/hosts`.
- Esta CA no es pública: los visitantes externos seguirán viendo una advertencia
  salvo que instalen el mismo archivo. Para un público abierto se necesita un
  dominio y una CA pública como Let's Encrypt.
EOF

echo
echo "CA local:          $CA_CERT"
echo "Certificado servidor: $SRV_CERT"
echo "Clave servidor:    $SRV_KEY (permisos 600)"
echo "Instrucciones:     $DESTINO/instalar-ca.md"
echo
echo "Inicie la aplicación con:"
echo "  BIND_ADDR=127.0.0.1:5443 USE_TLS=true \\"
echo "  SSL_CERT=$SRV_CERT SSL_KEY=$SRV_KEY cargo run"
echo
echo "Luego abra https://localhost:5443"
