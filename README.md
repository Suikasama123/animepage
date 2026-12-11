# Nakama Store

Aplicación web segura de **streaming de anime** y **tienda de merchandising**, desarrollada en Rust con Axum, SQLite y plantillas renderizadas en el servidor. Es el proyecto final de la asignatura **Seguridad Informática (IS3013)**.

La sección principal es la **cartelera de anime**: permite explorar títulos, ver episodios en el navegador, guardar progreso y mantener una lista personal. La **tienda** es una sección secundaria con catálogo, carrito, checkout, historial de pedidos y panel administrativo.

---

## 1. Características

### Cartelera y reproducción

- Portada con título destacado, agenda semanal y filtros.
- Catálogo con búsqueda, género, estado y paginación.
- Ficha de anime con sinopsis, metadatos y lista de episodios.
- Reproductor HTML5 con `Range` para pausar, buscar y reanudar.
- Resolución de episodios en una fuente pública y proxy del mismo origen.
- Rotación de espejos y caché con TTL para tolerar caídas.
- Progreso por usuario, Mi lista y API pública JSON.
- Alternativa con **ani-cli** y cliente de terminal incluido.

### Tienda

- Catálogo de productos, búsqueda y detalle.
- Carrito con validación de stock y cantidades.
- Checkout con dirección y teléfono cifrados.
- Historial de pedidos, detalle y cancelación.
- Panel de productos, pedidos, usuarios y auditoría.

### Seguridad

- Contraseñas con **Argon2id**.
- **TOTP** obligatorio para staff y disponible para clientes.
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

- Rust estable y Cargo.
- Python 3 con `requests` para la suite E2E.
- Opcional: `mpv` y `ani-cli` para la alternativa de terminal.
- Opcional: `ssh` para publicar por túnel HTTPS.

---

## 4. Puesta en marcha

```bash
# 1. Compilar
cargo build

# 2. Generar secretos y crear .env
cargo run --bin generar-secretos

# 3. Sembrar la base de demostración
cargo run --bin seed -- --reset

# 4. Iniciar
cargo run
```

La aplicación escucha en `http://127.0.0.1:5000`.

Las credenciales de demostración se generan en `instance/credenciales-demo.txt` con permisos `600`. **No se versionan ni se comparten públicamente.**

### Variables de entorno

Copiar `.env.example` a `.env` y completar:

```env
SECRET_KEY=<secreto de al menos 50 caracteres>
DATA_ENC_KEY=<base64 de 32 bytes>
TOTP_ENC_KEY=<base64 de 32 bytes>
BIND_ADDR=127.0.0.1:5000
DATABASE_PATH=instance/nakama.db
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

## 5. HTTPS

### TLS local

```bash
bash scripts/generar-certificado.sh
USE_TLS=true SSL_CERT=certs/dev-cert.pem SSL_KEY=certs/dev-key.pem cargo run
```

Abrir `https://127.0.0.1:5443` y aceptar el certificado de desarrollo.

### Túnel público para la demostración

Con la aplicación en `127.0.0.1:5000`:

```bash
# Opción 1: Serveo
ssh -o StrictHostKeyChecking=no -R 80:localhost:5000 serveo.net

# Opción 2: Pinggy
ssh -p 443 -R0:localhost:5000 a.pinggy.io
```

El túnel imprime una URL `https://...`. Es temporal: si se reinicia, cambia. Para la demostración se recomienda abrirlo unos minutos antes y mantener el proceso activo.

También puede usar el script incluido, que inicia la aplicación, abre el túnel y guarda la URL en `instance/tunel-url.txt`:

```bash
./scripts/iniciar-demo.sh
./scripts/detener-demo.sh
```

---

## 6. Pruebas

```bash
# Unitarias
cargo test

# Formato y lint
cargo fmt --check
cargo clippy --all-targets

# Extremo a extremo (con la app en ejecución)
python3 scripts/prueba_e2e.py

# Análisis estático
semgrep --config=p/rust --config=p/secrets --metrics=off .
bandit -r scripts
```

Resultados de la última ejecución:

| Prueba | Resultado |
|---|---|
| `cargo test` | 8/8 |
| `cargo clippy` | Sin advertencias |
| Semgrep | 0 hallazgos |
| Bandit | 0 hallazgos |
| E2E | 67/67 |
| Reproducción | 12/12 títulos con HTTP 206 |

Evidencias en `docs/evidencias/`.

---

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
│   ├── nakama-anime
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
| `/cartelera` | Catálogo de anime |
| `/anime/:id` | Ficha y episodios |
| `/anime/:id/episodio/:n` | Reproductor |
| `/anime/:id/episodio/:n/stream` | Proxy de video con Range |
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
| Administrador | Todo, incluidos usuarios, roles, auditoría y configuración |
| Auditor | Consultar auditoría y exportar CSV; no modificar |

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

Genera una copia en `respaldos/`.

### Restauración

```bash
bash scripts/restaurar.sh respaldos/<archivo>.db
```

Detenga la aplicación antes de restaurar.

### Limpieza de la demo

```bash
cargo run --bin seed -- --reset
```

Regenera usuarios, productos, anime y credenciales. No usar en producción.

---

## 12. Cliente de terminal

`scripts/nakama-anime` consulta `/api/cartelera` y lanza `ani-cli` con el título elegido:

```bash
chmod +x scripts/nakama-anime
./scripts/nakama-anime
./scripts/nakama-anime --list
./scripts/nakama-anime --search k-on
./scripts/nakama-anime "K-On!"
```

---

## 13. Limitaciones y uso responsable

- El proyecto es una **demostración académica**.
- Nakama Store no aloja, descarga ni redistribuye video: resuelve una fuente pública y lo transmite en modo proxy.
- La disponibilidad del video depende de terceros; existe la alternativa ani-cli.
- SQLite y las sesiones en memoria son adecuados para la demo, no para producción a gran escala.
- El túnel público es temporal y no sustituye un despliegue con dominio, WAF y monitorización.
- Utilice la fuente externa y ani-cli solo donde la legislación aplicable lo permita y respetando los derechos de autor.

---

## 14. Créditos

Proyecto final de **Seguridad Informática (IS3013)**. Construido con Rust, Axum, SQLx, Minijinja, tower-sessions, rustls y Argon2.

La documentación incluye análisis STRIDE, matriz de riesgos, políticas alineadas con ISO/IEC 27001:2022 y NIST CSF 2.0, y un plan de respuesta a incidentes basado en NIST SP 800-61r3.
