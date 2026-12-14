# AniVerse · Streaming y comercio electrónico

**Carlos Daniel Ochoa Molina** · Universidad Privada Boliviana · Seguridad Informática (IS3012) · II-2026

AniVerse S.R.L. es una empresa ficticia de video bajo demanda especializada en anime. Esta aplicación integra catálogo, reproducción de series y películas, listas personales y pedidos de productos físicos. La tienda simula el proceso de compra sin cobrar dinero real.

[Informe y anexos en PDF](docs/documento-final.pdf) · [Diapositivas](docs/presentacion.pdf) · [Diagrama de datos](docs/dfd-nivel-1.svg) · [Guion de demostración](docs/demostracion.md) · [Evidencias](docs/evidencias/README.md)

Docente: PhD(c). Ing. René Fernando Sosa Santos · Autor: [Suikasama123](https://github.com/Suikasama123) · danielochoa1@upb.edu

![Cartelera de AniVerse](docs/evidencias/catalogo.jpg)

## 1. Características

### Cartelera y reproducción

- Carrusel de recomendaciones, agenda y selección local con filtros de género y día.
- Cartelera en línea con búsqueda, estado y paginación por cursor. Cada serie y episodio tiene su propia URL.
- Reproductor HTML5 con HLS, selección de calidad y audio cuando hay varias pistas. El navegador recuerda las preferencias.
- Progreso y Mi lista para la selección de SQLite. MP4 local opcional con solicitudes por intervalo.
- No se requieren Docker, mpv ni ani-cli para usar el reproductor web.

### Tienda

- Catálogo de productos, búsqueda y detalle.
- Carrito con validación de stock y cantidades.
- Checkout con dirección y teléfono cifrados.
- Historial de pedidos, detalle y cancelación.
- Panel de productos, pedidos, usuarios y auditoría.

### Seguridad

- Contraseñas con **Argon2id**.
- **TOTP** obligatorio para todas las cuentas, incluidos los clientes.
- Cuatro roles: cliente, vendedor, administrador y auditor.
- Autorización en servidor en cada ruta sensible.
- **AES-256-GCM** para dirección, teléfono y secretos TOTP.
- Consultas SQL parametrizadas y escape automático de plantillas.
- **CSRF** con token por sesión y validación de `Origin`.
- CSP, `X-Frame-Options`, `nosniff`, `Referrer-Policy` y HSTS con TLS.
- Auditoría con actor, acción, resultado, IP y agente de usuario.
- Límites de intentos, bloqueo temporal y rate limit del streaming.
- Secretos en `.env`, fuera del repositorio.

---

## 2. Tecnologías

| Componente | Tecnología |
|---|---|
| Lenguaje | Rust 2021 |
| Servidor web | Axum 0.7 + Tokio |
| Base de datos | SQLite + SQLx 0.8 |
| Plantillas | Minijinja 2 |
| Sesiones | tower-sessions 0.13 |
| Hash | Argon2id |
| Cifrado | AES-256-GCM |
| 2FA | TOTP (RFC 6238) |
| TLS | rustls + axum-server |
| Cliente HTTP | reqwest + rustls |
| Pruebas | cargo test, Clippy, Semgrep, Bandit, E2E |

---

## 3. Requisitos

Linux, Git, Rust estable con Cargo, compilador C, herramientas de compilación y OpenSSL para el certificado. Probado con Rust 1.100.1. Se necesita Internet para obtener dependencias y usar el catálogo externo. Para iniciar sesión se requiere una aplicación TOTP y reloj sincronizado. La preparación del PDF es opcional.

## 4. Primera instalación

**Con Docker Compose v2:** desde la raíz, `docker compose up --build -d` y abrir `https://127.0.0.1:5443/`. Usa su propia base, configuración y certificado de desarrollo. Consulta la [guía de operación y alcance de verificación](docs/operacion.md). Para instalar directamente en Linux, sigue estos pasos:

```bash
git clone https://github.com/Suikasama123/animepage.git
cd animepage
cargo build --locked
(umask 077; set -C; ./target/debug/generar-secretos > .env)
./target/debug/seed
```

Ejecuta desde la raíz del proyecto. En una instalación existente conserva `.env` y la base; no repitas la inicialización. Las cuentas de demostración se generan localmente en `instance/credenciales-demo.txt` (permisos 600). No publiques ese archivo, los códigos QR ni las claves.

Para la presentación sigue el apartado 5. Solo para desarrollo local por HTTP ejecuta `./target/debug/aniverse` y abre `http://127.0.0.1:5000`. Detén el proceso con Ctrl+C antes de cambiar de modo.

### Variables de entorno

Para configurar manualmente, consultar `.env.example`. Si se actualiza una instalación anterior, conservar el `.env`, sus claves y la ruta `DATABASE_PATH` de la base existente.

```env
SECRET_KEY=<secreto de al menos 50 caracteres>
DATA_ENC_KEY=<base64 de 32 bytes>
TOTP_ENC_KEY=<base64 de 32 bytes>
BIND_ADDR=127.0.0.1:5000
DATABASE_PATH=instance/aniverse.db
SESSION_MINUTOS=30
COOKIE_SECURE=false
FORCE_HTTPS=false
TRUST_PROXY=false
RATELIMIT_ENABLED=true
USE_TLS=false
SSL_CERT=certs/dev-cert.pem
SSL_KEY=certs/dev-key.pem
```

`cargo run --bin generar-secretos` crea valores válidos.

---

## 5. Demostración HTTPS local

Genera el certificado una sola vez. Es autofirmado para desarrollo; el cliente debe confiar en ese certificado local. No se necesita un túnel público.

```bash
bash scripts/generar-certificado.sh
BIND_ADDR=127.0.0.1:5443 USE_TLS=true COOKIE_SECURE=true FORCE_HTTPS=false \
  SSL_CERT=certs/dev-cert.pem SSL_KEY=certs/dev-key.pem ./target/debug/aniverse
```

Abre **https://127.0.0.1:5443/**. En otra terminal desde el proyecto, `curl --cacert certs/dev-cert.pem https://127.0.0.1:5443/ -o /dev/null -w '%{http_code}\n'` debe responder `200`. El certificado local no acredita un dominio público.

## 6. Verificación y documentación

```bash
cargo test --locked --lib
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
python3 scripts/verificar-demo.py --integral
```

El último comando requiere `cargo build --locked`, Python 3 con `requests`, Bash, OpenSSL y `sha256sum`. Trabaja en una carpeta temporal con base independiente. Comprueba ocho páginas por HTTPS, realiza 17 comprobaciones de cuenta, catálogo, compra y auditoría y recupera el pedido y el progreso desde una copia. Sin `--integral` ejecuta solo el ensayo básico y no requiere `requests`.

Para el [reporte de calidad e inventario de controles](docs/evidencias/semgrep-actual.json), con Semgrep 1.189.0 en el PATH: `python3 scripts/informe-estatico.py`. El perfil de calidad no es una búsqueda de vulnerabilidades. Consulta el [alcance de las evidencias](docs/evidencias/README.md).

Para regenerar los HTML y el PDF (Python 3 con `venv`, Pango y fuentes DejaVu):

```bash
python3 -m venv .venv
.venv/bin/python -m pip install -r scripts/requirements-informe.txt
.venv/bin/python scripts/generar-informe-html.py --pdf
```

## 7. Estructura

```text
.
├── Cargo.toml
├── schema.sql
├── src/
│   ├── main.rs              # Router, middlewares y TLS
│   ├── lib.rs               # Estado compartido
│   ├── config.rs            # Variables de entorno
│   ├── db.rs                # Conexión y migraciones
│   ├── models.rs            # Modelos de datos
│   ├── crypto.rs            # AES-256-GCM y aleatoriedad
│   ├── totp.rs              # TOTP y QR
│   ├── security.rs          # RBAC, CSRF, auditoría, validación
│   ├── state.rs             # AppState y rate limiter
│   ├── anime_fuente.rs      # Resolución y proxy de video
│   ├── templates.rs         # Filtros de Minijinja
│   ├── routes/
│   │   ├── auth.rs
│   │   ├── shop.rs
│   │   ├── anime.rs
│   │   └── admin.rs
│   └── bin/
│       ├── seed.rs
│       ├── generar-secretos.rs
│       ├── codigo-totp.rs
│       ├── backup.rs
│       └── probar_fuente.rs
├── templates/
├── static/
├── scripts/
│   ├── prueba_e2e.py
│   ├── aniverse-anime
│   ├── generar-certificado.sh
│   └── restaurar.sh
├── docs/
│   ├── informe-tecnico.md
│   ├── informe-tecnico.html
│   ├── politicas-seguridad.md
│   ├── plan-respuesta-incidentes.md
│   ├── dfd-nivel-1.svg
│   └── evidencias/
└── instance/                # Base, credenciales y respaldos (no versionar)
```

---

## 8. Rutas principales

| Ruta | Descripción |
|---|---|
| `/` | Portada de la cartelera |
| `/cartelera` | Catálogo en línea y selección AniVerse |
| `/anime` | Alias de la cartelera |
| `/anime/:id` | Ficha y episodios de la selección AniVerse |
| `/anime/online/:id` | Ficha y episodios desde el catálogo en línea |
| `/anime/online/:id/episodio/:n` | Reproductor del catálogo en línea |
| `/anime/:id/episodio/:n` | Reproductor |
| `/anime/:id/episodio/:n/stream` | Lista HLS o MP4 local con Range (`calidad=sd`) |
| `/api/online?q=...` | Búsqueda en el catálogo en línea |
| `/api/catalogo` | Cartelera en línea con portadas y paginación (`q`, `estado`, `cursor`) |
| `/api/online/:id` | Episodios de una temporada |
| `/api/online/:id/:ep` | Lista HLS del episodio en línea |
| `/media/:clave/:indice` | Recurso de una lista activa |
| `/pista/:clave/:indice` | Lista HLS de video o audio de un episodio con pistas separadas |
| `/mi-lista` | Lista personal |
| `/api/cartelera` | API pública JSON |
| `/tienda` | Catálogo de productos |
| `/carrito` | Carrito |
| `/checkout` | Confirmar pedido |
| `/mis-pedidos` | Historial |
| `/auth/login` | Inicio de sesión |
| `/auth/registro` | Registro |
| `/auth/cuenta` | Cuenta |
| `/admin` | Panel administrativo |
| `/admin/auditoria` | Auditoría |

---

## 9. Roles y permisos

| Rol | Puede |
|---|---|
| Cliente | Ver cartelera, reproducir, guardar progreso, comprar, ver sus pedidos |
| Vendedor | Gestionar productos, pedidos y cartelera; no usuarios ni auditoría |
| Administrador | Gestionar usuarios, roles, productos, pedidos y selección local; consultar auditoría |
| Auditor | Ver panel, consultar auditoría y exportar CSV; no modificar |

---

## 10. Documentación

- [Informe técnico](docs/informe-tecnico.md) · [versión imprimible](docs/informe-tecnico.html)
- [Políticas de seguridad](docs/politicas-seguridad.md)
- [Plan de respuesta a incidentes](docs/plan-respuesta-incidentes.md)
- [Diagrama de flujo de datos](docs/dfd-nivel-1.svg)
- [Evidencias de pruebas](docs/evidencias/)

---

## 11. Operación

### Respaldo

```bash
cargo run --bin backup
```

Genera `respaldos/aniverse-AAAAMMDD-HHMMSS.db` y su `.sha256` mediante `VACUUM INTO`. Verifica la integridad y aplica permisos restringidos. El resumen SHA-256 no cifra los archivos. Almacena las copias en soporte cifrado y custodia las claves originales por separado.

Para programar copias cifradas con GnuPG, retención y recuperación separada, consulta [Operación](docs/operacion.md).

### Restauración

Detén AniVerse, conserva una copia del destino y verifica la ruta antes de restaurar. El script reemplaza la base indicada y elimina sus archivos auxiliares WAL/SHM. `DATABASE_PATH` debe exportarse explícitamente si se usa una ruta personalizada.

```bash
DATABASE_PATH=instance/aniverse.db bash scripts/restaurar.sh respaldos/aniverse-AAAAMMDD-HHMMSS.db
```

Sustituye la fecha y hora por las reales. Verifica el acceso y los pedidos después de reiniciar con las mismas claves. La copia no incluye `.env`, certificados ni videos. Frecuencia, retención y custodia: [política P-08](docs/politicas-seguridad.md).

## 12. Reproductor web

El servidor implementa en Rust el flujo de búsqueda y selección de pistas de [ani-cli 5.2.3](https://github.com/pystardust/ani-cli). Se coteja la temporada por identificador MAL o título. El reproductor usa [hls.js 1.7.5](https://github.com/video-dev/hls.js) incluido en `static/js` o HLS nativo. En `/cartelera`, «Cargar más» consulta la siguiente página del proveedor. Las portadas se cargan desde AniList. El progreso personal solo se guarda en «Selección AniVerse» (`/cartelera?local=1`).

### Cliente de terminal opcional e independiente

El cliente requiere Python 3, `mpv`, `curl`, `fzf` y [ani-cli](https://github.com/pystardust/ani-cli) (probado con 5.2.3). En Linux con `xdg-utils`, registre el cliente **en la computadora del navegador** para abrir enlaces `aniverse://` en una terminal. Repita el registro si mueve el proyecto.

```bash
chmod +x scripts/aniverse-anime
./scripts/aniverse-anime --registrar
./scripts/aniverse-anime
./scripts/aniverse-anime --list
./scripts/aniverse-anime --search k-on
./scripts/aniverse-anime -e 1 "K-On!"
```

Sin argumentos, `--list` y `--search` usan `/api/cartelera`. Este cliente es independiente de la reproducción web.

---

## 13. Biblioteca local

Guarde un MP4 autorizado (preferiblemente H.264 y AAC) en `instance/videos/<id del anime>/<número de episodio>.mp4`, sin ceros iniciales. Por ejemplo, `/anime/1/episodio/1` corresponde a `instance/videos/1/1.mp4`. Recargue la ficha. Solo se sirven capítulos registrados de series activas y son accesibles para quienes acceden a la cartelera pública. Los videos no se incluyen en Git ni en el respaldo de SQLite.

## 14. Limitaciones y uso responsable

- El proyecto es una **demostración académica**.
- Sin MP4 local, el servidor solicita el manifiesto HLS y retransmite los segmentos bajo demanda.
- El catálogo y la reproducción en línea dependen de Miruro y las CDN. ani-cli puede compartir proveedor.
- SQLite y las sesiones en memoria son adecuados para la demo, no para producción a gran escala.
- El túnel público es temporal y no sustituye un despliegue con dominio, WAF y monitorización.
- Utilice la fuente externa y ani-cli solo donde la legislación aplicable lo permita y respetando los derechos de autor.

---

## 15. Créditos

Proyecto final de **Seguridad Informática (IS3012)**. Construido con Rust, Axum, SQLx, Minijinja, tower-sessions, rustls y Argon2.

La documentación incluye análisis STRIDE, matriz de riesgos, políticas alineadas con ISO/IEC 27001:2022 y NIST CSF 2.0, y un plan de respuesta a incidentes basado en NIST SP 800-61r3.
