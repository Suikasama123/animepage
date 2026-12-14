# Operación de AniVerse

## Docker Compose

En un equipo con Docker Engine y Compose v2, desde la raíz:

```sh
docker compose config -q
docker compose up --build -d
docker compose ps
docker compose cp aniverse:/app/instance/certs/dev-cert.pem ./certs-docker.pem
curl --cacert certs-docker.pem https://127.0.0.1:5443/ -o /dev/null -w '%{http_code}\n'
```

El certificado es de desarrollo. El puerto 5443 debe estar libre. La primera ejecución genera configuración, certificado y datos ficticios; para probar la cuenta de cliente basta con registrarse. Las cuentas de demostración se guardan en `/app/instance/credenciales-demo.txt` dentro del volumen. No se imprimen en los logs de arranque. `docker compose down` conserva los volúmenes. No usar `down -v` si se necesitan los datos.

El contenedor no importa la `.env` ni la base del host. Usa un usuario sin privilegios y los volúmenes `datos` y `copias`. La aplicación escucha en el puerto 5443 del contenedor y Compose solo publica en el loopback del host. Para respaldar SQLite dentro del contenedor: `docker compose exec aniverse backup`. El volumen de datos contiene también claves: no es una copia independiente para recuperación y se debe proteger como material sensible.

**Validación local:** se comprobó `docker compose config -q` con Compose 2.26.1. Se ejecutó el script de entrada dos veces, con los binarios locales y una carpeta temporal, verificando HTTPS y persistencia de configuración, certificado y credenciales. Sin un motor Docker instalado no se ha probado la construcción de la imagen ni la persistencia de los volúmenes en un contenedor real.

## Copias cifradas programadas en Linux

Para la instalación nativa se requiere Python 3 y GnuPG. El custodio debe proporcionar una clave pública de cifrado verificada y conservar la privada por separado. Se usa la huella pública completa, no una contraseña. Ejecutar con el usuario que posee la base y confía en el destinatario. Preparar primero una copia manual y comprobar su recuperación en un entorno independiente.

```sh
python3 scripts/respaldo-cifrado.py HUELLA_PUBLICA_COMPLETA \
  --base instance/aniverse.db --destino /ruta/protegida/aniverse
```

La instantánea temporal se crea en una carpeta privada. Elegir un `TMPDIR` en memoria o almacenamiento cifrado con espacio suficiente. El archivo final se publica tras completar el cifrado. Una ejecución por día UTC reemplaza la del mismo día; los domingos también se conserva un punto semanal mediante enlace físico. El destino debe admitir enlaces físicos. Se retienen hasta 7 diarias y 4 semanales; las dos series en un mismo volumen no constituyen redundancia física. Replicar a una segunda ubicación bajo custodia independiente.

Ejemplo para `crontab -e`, después de sustituir rutas y huella:

```cron
15 2 * * * cd /ruta/animepage && /usr/bin/python3 scripts/respaldo-cifrado.py HUELLA_PUBLICA_COMPLETA --base instance/aniverse.db --destino /ruta/protegida/aniverse
```

Controlar diariamente el código de salida y la fecha de la última copia. No se instaló este horario en el equipo del autor. Ante un error revisar el registro, corregirlo y repetir la copia. La rotación no se ejecuta si falla el cifrado.

Para recuperar con el custodio en una ubicación aislada y sin sobrescribir la base activa:

```sh
umask 077
gpg --output recuperada.db --decrypt /ruta/protegida/aniverse/aniverse-diaria-AAAAMMDD.db.gpg
python3 -c "import sqlite3; print(sqlite3.connect('file:recuperada.db?mode=ro',uri=True).execute('PRAGMA integrity_check').fetchone())"
```

Se espera `('ok',)`. Verificar además cuentas, pedidos y progreso con las claves originales en un entorno aislado. Las claves de aplicación, los certificados y los videos no están dentro del SQLite. El mecanismo anterior es independiente de `backup` y `restaurar.sh`, que operan con archivos `.db` sin envoltura GPG.
