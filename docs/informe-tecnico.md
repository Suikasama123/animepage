# Nakama Store S.R.L.

## Plataforma segura de streaming de anime y comercio electrónico

**Informe técnico de seguridad informática**

- **Asignatura:** Seguridad Informática (IS3013)
- **Proyecto:** Aplicación web segura y análisis de riesgos
- **Versión del documento:** 1.0
- **Fecha:** 11 de diciembre de 2026
- **Demostración:** 17 de diciembre de 2026
- **Entrega:** 16 de diciembre de 2026

---

## Resumen ejecutivo

Nakama Store S.R.L. es una pequeña empresa dedicada a la difusión de anime y a la venta de productos relacionados. Para su operación se construyó una aplicación web en Rust con el framework Axum, una base de datos SQLite y plantillas HTML renderizadas en el servidor. La plataforma tiene dos secciones: una **cartelera de anime** con reproducción de episodios en el navegador y una **tienda** de merchandising con carrito, pedidos y administración. El sistema reconoce cuatro roles —cliente, vendedor, administrador y auditor— y aplica controles de seguridad en el servidor, no solo en la interfaz.

El proyecto aplica un ciclo completo de seguridad: inventario de activos, modelado de amenazas STRIDE sobre un diagrama de flujo de datos, análisis y tratamiento de riesgos, implementación de controles, verificación automatizada y definición de políticas alineadas con ISO/IEC 27001:2022 y NIST Cybersecurity Framework 2.0. Entre los controles implementados destacan: hash de contraseñas con Argon2id, autenticación de dos factores TOTP con protección contra reutilización, autorización basada en roles verificada en cada ruta, cifrado AES-256-GCM de datos sensibles con datos asociados, consultas SQL parametrizadas, escape automático de plantillas y Content Security Policy, tokens CSRF con validación de origen, registro de auditoría, límites de intentos, cookies firmadas y HTTPS.

La verificación incluyó 8 pruebas unitarias, análisis estático con Semgrep y Bandit sin hallazgos pendientes, Clippy sin advertencias, y una suite de extremo a extremo con 67 comprobaciones correctas. También se validó la reproducción real de 12 títulos de anime, incluyendo K-On! y K-On!!, con soporte de `Range` para pausar, buscar y reanudar. El informe concluye con las limitaciones conocidas, las recomendaciones de mejora y la bibliografía en formato APA.

**Palabras clave:** seguridad web, STRIDE, ISO/IEC 27001, NIST CSF 2.0, Argon2id, TOTP, AES-256-GCM, Rust, Axum.

---

## Abstract

Nakama Store S.R.L. is a small company that distributes anime and sells related merchandise. This project delivers a secure web application built with Rust, Axum, SQLite, and server-rendered HTML templates. The platform combines an anime catalog with in-browser episode playback and a merchandise store with a shopping cart, orders, and administration. Four roles are supported —customer, salesperson, administrator, and auditor— and every authorization decision is enforced on the server.

The project follows an end-to-end security process: asset inventory, STRIDE threat modeling over a data-flow diagram, risk analysis and treatment, control implementation, automated verification, and policies aligned with ISO/IEC 27001:2022 and the NIST Cybersecurity Framework 2.0. Implemented controls include Argon2id password hashing, TOTP two-factor authentication with replay protection, role-based access control, AES-256-GCM field encryption with associated data, parameterized SQL, automatic template escaping and Content Security Policy, CSRF tokens with origin validation, audit logging, rate limiting, signed cookies, and HTTPS.

Verification produced 8 passing unit tests, zero outstanding Semgrep and Bandit findings, a clean Clippy run, and 67 successful end-to-end checks. Real playback was validated for 12 anime titles, including K-On! and K-On!!, with HTTP `Range` support for seeking and resuming. The report closes with known limitations, improvement recommendations, and an APA reference list.

**Keywords:** web security, STRIDE, ISO/IEC 27001, NIST CSF 2.0, Argon2id, TOTP, AES-256-GCM, Rust, Axum.

---

## 1. Introducción

### 1.1 Contexto

El entretenimiento digital y el comercio electrónico convergen en plataformas que manejan, en un mismo sistema, datos personales, credenciales, transacciones y contenido multimedia. Esa concentración aumenta el valor para un atacante: una cuenta comprometida puede exponer el historial de pedidos, la dirección de envío, el teléfono y el progreso de visualización del usuario. Además, la reproducción de video introduce dependencias externas y nuevos flujos que deben analizarse con cuidado.

Nakama Store S.R.L. planteó un escenario realista: una empresa pequeña que necesita operar con recursos limitados, pero que no puede descuidar la seguridad porque administra datos de clientes y pagos. El resultado es una aplicación funcional, no un prototipo de laboratorio: permite registrarse, activar segundo factor, explorar la cartelera, ver episodios, guardar progreso, comprar productos y administrar el catálogo y los pedidos.

### 1.2 Objetivos

**Objetivo general.** Diseñar, implementar y evaluar una aplicación web segura para Nakama Store S.R.L., acompañada de un análisis de riesgos y de políticas de seguridad alineadas con estándares reconocidos.

**Objetivos específicos.**

1. Identificar los activos de información y los flujos de datos de la plataforma.
2. Modelar las amenazas con STRIDE y representar la arquitectura mediante un diagrama de flujo de datos.
3. Evaluar los riesgos según probabilidad e impacto, y definir su tratamiento.
4. Implementar controles técnicos verificables: autenticación, autorización, criptografía, validación, auditoría y protección de la transmisión.
5. Verificar el comportamiento con pruebas unitarias, análisis estático y pruebas de extremo a extremo.
6. Redactar políticas, un plan de respuesta a incidentes y recomendaciones de mejora.
7. Demostrar la reproducción de anime dentro de la aplicación, con una alternativa de respaldo.

### 1.3 Alcance

El alcance incluye la aplicación web, su base de datos, los procesos de autenticación y autorización, la tienda, la cartelera, el reproductor, el panel administrativo, la auditoría y los scripts de operación. No incluye la infraestructura física, la red corporativa, un proveedor de pagos real, un sistema de correo transaccional ni un centro de operaciones de seguridad. El contenido de video no se aloja: se resuelve en una fuente pública y se transmite en modo proxy.

### 1.4 Metodología

Se combinaron marcos y prácticas complementarias:

- **STRIDE** para estructurar las amenazas por categoría.
- **ISO/IEC 27001:2022** e **ISO/IEC 27002:2022** para el sistema de gestión y los controles.
- **NIST Cybersecurity Framework 2.0** para organizar las funciones de gobernar, identificar, proteger, detectar, responder y recuperar.
- **OWASP ASVS 4.0.3** y **OWASP Top 10:2021** como referencia de verificación de seguridad de aplicaciones.
- **NIST SP 800-63B** para autenticación, **RFC 9106** para Argon2, **RFC 6238** para TOTP y **NIST SP 800-38D** para AES-GCM.
- **NIST SP 800-61r3** para la respuesta a incidentes.

El trabajo se organizó en cinco etapas: (1) caso y activos, (2) modelado y riesgos, (3) diseño e implementación, (4) verificación y evidencia, (5) políticas y respuesta a incidentes.

---

## 2. Caso de estudio y activos

### 2.1 Descripción del negocio

Nakama Store S.R.L. ofrece dos experiencias integradas:

1. **Cartelera de anime (sección principal).** Catálogo con búsqueda, filtros por género y estado, ficha de cada título, lista de episodios, reproducción en el navegador, progreso por usuario y lista personal.
2. **Tienda (sección secundaria).** Catálogo de productos, detalle, carrito, checkout, historial de pedidos, cancelación y panel de administración con gestión de productos, pedidos, usuarios y auditoría.

Los roles definidos son:

| Rol | Responsabilidad | Acceso principal |
|---|---|---|
| Cliente | Compra y consume contenido | Cartelera, tienda, carrito, pedidos propios, Mi lista |
| Vendedor | Opera el catálogo y los pedidos | Productos, pedidos, cartelera; sin usuarios ni auditoría |
| Administrador | Administra la plataforma | Todas las funciones, incluidos usuarios, roles, auditoría y cartelera |
| Auditor | Revisa evidencia y trazabilidad | Consulta de auditoría y exportación CSV; sin modificaciones |

### 2.2 Inventario de activos

La clasificación usa tres dimensiones: **C** (confidencialidad), **I** (integridad) y **D** (disponibilidad), con valores Alto, Medio o Bajo.

| ID | Activo | Descripción | C | I | D | Propietario |
|---|---|---|---|---|---|---|
| A-01 | Código fuente y binarios | Lógica de negocio, controles y configuración compilada | Medio | Alto | Medio | Desarrollo |
| A-02 | Secretos de aplicación | `SECRET_KEY`, claves AES y clave de TOTP | Alto | Alto | Alto | Operaciones |
| A-03 | Credenciales de usuarios | Correo, hash Argon2id, estado de bloqueo | Alto | Alto | Medio | Operaciones |
| A-04 | Secretos TOTP | Semillas de segundo factor, cifradas en reposo | Alto | Alto | Medio | Operaciones |
| A-05 | Datos personales | Nombre, correo, teléfono y dirección de envío | Alto | Alto | Medio | Operaciones |
| A-06 | Pedidos y transacciones | Productos, cantidades, totales, estado e historial | Alto | Alto | Alto | Negocio |
| A-07 | Catálogo y metadatos de anime | Títulos, sinopsis, episodios, pósteres | Bajo | Alto | Medio | Contenido |
| A-08 | Progreso y Mi lista | Preferencias y avance de cada usuario | Medio | Alto | Bajo | Usuario |
| A-09 | Registros de auditoría | Evidencia de accesos y cambios | Alto | Alto | Alto | Auditoría |
| A-10 | Base de datos y respaldos | SQLite, WAL y copias de seguridad | Alto | Alto | Alto | Operaciones |
| A-11 | Infraestructura y sesiones | Proceso, memoria de sesiones, certificados | Medio | Alto | Alto | Operaciones |
| A-12 | Reputación y continuidad | Confianza del cliente y operación del negocio | Alto | Alto | Alto | Dirección |
| A-13 | Fuente externa de video | Disponibilidad y legalidad del contenido | Bajo | Medio | Alto | Tercero |

### 2.3 Requisitos de seguridad

Los requisitos se derivaron del caso y de la consigna académica:

- **RQS-01.** Las contraseñas deben almacenarse con un algoritmo de hash lento y salado; nunca en claro ni con hash rápido.
- **RQS-02.** Debe existir un segundo factor TOTP obligatorio para las cuentas administrativas y ofrecido a todos los usuarios.
- **RQS-03.** La autorización debe verificar el rol en el servidor para cada operación sensible.
- **RQS-04.** Al menos un campo sensible debe cifrarse en la base de datos con una clave fuera de ella.
- **RQS-05.** Todo el tráfico debe viajar por HTTPS en la demostración pública.
- **RQS-06.** Las consultas SQL deben ser parametrizadas y la salida HTML debe escaparse.
- **RQS-07.** Las operaciones que cambian estado deben protegerse contra CSRF.
- **RQS-08.** Las acciones críticas deben quedar registradas en una auditoría con actor, acción, resultado, IP y fecha.
- **RQS-09.** Los secretos no deben estar en el código ni en el repositorio.
- **RQS-10.** El análisis estático debe ejecutarse y los hallazgos deben corregirse o justificarse.

---

## 3. Arquitectura y diagrama de flujo de datos

### 3.1 Arquitectura tecnológica

| Capa | Tecnología | Función |
|---|---|---|
| Servidor HTTP | Axum 0.7 sobre Tokio | Enrutamiento, extractores, middlewares |
| Plantillas | Minijinja 2 | Renderizado HTML con escape automático |
| Persistencia | SQLx 0.8 + SQLite | Consultas parametrizadas, transacciones, WAL |
| Sesiones | tower-sessions 0.13 | Cookies firmadas, almacén en memoria |
| Criptografía | Argon2id, AES-256-GCM, HMAC-SHA1 | Hash de contraseñas, cifrado de campos, TOTP |
| TLS | rustls + axum-server | HTTPS local y terminación TLS |
| Cliente HTTP | reqwest + rustls | Resolución y proxy de video |
| Observabilidad | tracing + auditoría en SQLite | Logs y evidencia de acciones |
| Pruebas | cargo test, Clippy, Semgrep, Bandit, suite E2E | Verificación funcional y de seguridad |

La aplicación sigue una arquitectura en capas: rutas, servicios de seguridad, acceso a datos y plantillas. Las rutas no confían en el navegador: vuelven a comprobar sesión, rol, CSRF, propiedad del recurso y estado del pedido.

### 3.2 Diagrama de flujo de datos

![Diagrama de flujo de datos de nivel 1](dfd-nivel-1.svg)

**Descripción de los flujos.**

- **F0.** El usuario interactúa con el navegador mediante HTTPS.
- **F1.** Las credenciales y el código TOTP se envían al proceso de autenticación.
- **F2.** El navegador solicita páginas, recursos estáticos y el flujo de video.
- **F3.** El carrito y el checkout envían datos del pedido.
- **F4.** La autenticación entrega la identidad y el rol al resto de procesos.
- **F5.** La cartelera valida la sesión para guardar progreso y Mi lista.
- **F6.** La administración valida el rol antes de modificar catálogo, pedidos o usuarios.
- **F7.** Las consultas llegan a SQLite de forma parametrizada.
- **F8.** Los pedidos y la auditoría se escriben en la base.
- **F9.** El servidor resuelve la URL temporal del episodio en la fuente externa.
- **F10.** El servidor transmite el MP4 al navegador, reenviando `Range`, sin almacenarlo.

### 3.3 Límites de confianza

1. **Internet / navegador.** Todo dato proveniente del cliente es no confiable. Se valida tipo, longitud, rango y formato; el HTML se escapa.
2. **Servidor de aplicación.** Aquí se aplican autenticación, autorización, CSRF, cifrado y auditoría. La base de datos y las claves son activos separados.
3. **Terceros.** AnimeHeaven es una dependencia externa. Solo se aceptan URL HTTPS del dominio permitido; los hosts se rotan entre espejos conocidos y el contenido no se persiste.

---

## 4. Modelado de amenazas con STRIDE

### 4.1 Método

Para cada elemento del DFD se identificaron amenazas y se evaluó su relevancia. La tabla siguiente resume las amenazas significativas, su categoría STRIDE, el riesgo asociado y el control principal. Los riesgos se detallan en la sección 5.

| ID | Categoría | Elemento afectado | Amenaza | Riesgo | Control principal |
|---|---|---|---|---|---|
| AM-01 | Spoofing | P1 Autenticación | Relleno de credenciales o contraseña filtrada | R-01 | Argon2id, política, bloqueo, TOTP, rate limit |
| AM-02 | Spoofing | P1 TOTP | Reutilización de un código válido interceptado | R-02 | Paso TOTP persistido, ventana corta, cifrado |
| AM-03 | Spoofing | Sesión | Robo o fijación de cookie de sesión | R-03 | Cookie firmada, HttpOnly, SameSite, versión de sesión |
| AM-04 | Tampering | D1 SQLite | Inyección SQL en filtros o formularios | R-04 | Consultas parametrizadas, sin concatenación |
| AM-05 | Tampering | Plantillas | XSS reflejado o almacenado | R-05 | Autoescape, CSP, sanitización de texto |
| AM-06 | Tampering | Formularios | CSRF en compra, progreso o administración | R-06 | Token por sesión, comparación constante, Origin |
| AM-07 | Tampering | P3 Tienda | Manipulación de precio, cantidad o rol | R-07 | Recálculo en servidor, validación, RBAC |
| AM-08 | Tampering | D2 Auditoría | Alteración o borrado de evidencia | R-08 | Acceso restringido, auditoría de acciones, CSV seguro |
| AM-09 | Repudiation | P3/P4 | Usuario niega haber realizado una acción | R-09 | Registro con actor, IP, UA, fecha y entidad |
| AM-10 | Information disclosure | D1 SQLite | Lectura de direcciones, teléfonos o TOTP en claro | R-10 | AES-256-GCM con AAD, claves en entorno |
| AM-11 | Information disclosure | A-02 Secretos | Claves versionadas o accesibles | R-11 | `.env`, `.gitignore`, permisos 600, generación |
| AM-12 | Information disclosure | Errores | Mensajes con SQL, rutas o stack traces | R-12 | Páginas genéricas, detalle solo en logs |
| AM-13 | Information disclosure | Proxy de video | SSRF hacia servicios internos | R-13 | Lista de hosts, HTTPS, sin redirecciones arbitrarias |
| AM-14 | Denial of service | P1 Login | Fuerza bruta o bloqueo de cuentas | R-14 | Rate limit, bloqueo temporal, mensajes genéricos |
| AM-15 | Denial of service | P2 Streaming | Abuso de ancho de banda o agotamiento de conexiones | R-15 | Límite por IP, timeout, caché de URL |
| AM-16 | Denial of service | D1 SQLite | Bloqueos o consultas costosas | R-16 | Índices, WAL, límites de página, body limit |
| AM-17 | Elevation of privilege | P4 Admin | Ruta administrativa sin verificación de rol | R-17 | `requerir_rol` en servidor |
| AM-18 | Elevation of privilege | Pedidos | IDOR sobre pedidos de otro usuario | R-18 | Referencia no secuencial y verificación de dueño |
| AM-19 | Elevation of privilege | Formularios | Asignación masiva de rol o estado | R-19 | Campos permitidos y listas blancas |

### 4.2 Análisis por categoría

**Spoofing.** El principal vector es el uso de credenciales filtradas. La defensa combina un hash lento, política de contraseñas, límite de intentos, bloqueo temporal y segundo factor. El TOTP se guarda cifrado y se registra el último paso aceptado para impedir la reutilización de un mismo código dentro de su ventana de 30 segundos.

**Tampering.** La aplicación no concatena entrada del usuario en SQL. Los precios se recalculan en el servidor a partir de la base; el carrito envía cantidades, no importes. Los roles y estados se validan contra listas cerradas y restricciones `CHECK` en SQLite.

**Repudiation.** Cada acción crítica genera un registro con actor, correo, acción, resultado, entidad, IP, agente de usuario y detalle. El auditor puede consultar y exportar, pero no modificar. La exportación CSV neutraliza fórmulas para evitar inyección en hojas de cálculo.

**Information disclosure.** Los campos de dirección y teléfono se cifran con AES-256-GCM y datos asociados que ligan el cifrado al campo y a la versión. Los secretos TOTP usan el mismo esquema. Las claves viven en variables de entorno, no en la base ni en el repositorio.

**Denial of service.** El inicio de sesión, el registro y otras operaciones sensibles tienen límites por IP y por cuenta. El cuerpo de las solicitudes está acotado. El proxy de video usa tiempos de espera y un límite de peticiones por IP para reducir el abuso de ancho de banda.

**Elevation of privilege.** El rol se lee de la base en cada solicitud y se compara con la lista permitida. Ninguna decisión depende de un campo oculto del formulario. Los pedidos se identifican con una referencia aleatoria y se verifica la propiedad antes de mostrarlos o cancelarlos.

---

## 5. Análisis y tratamiento de riesgos

### 5.1 Metodología

Cada riesgo se evalúa con dos escalas de 1 a 5:

- **Probabilidad (P):** 1 = muy improbable, 5 = casi seguro.
- **Impacto (I):** 1 = insignificante, 5 = catastrófico.
- **Nivel inherente = P × I:** 1–4 Bajo, 5–9 Medio, 10–16 Alto, 17–25 Crítico.

El tratamiento puede ser **mitigar**, **aceptar**, **transferir** o **evitar**. El riesgo residual se estima después de aplicar los controles. La aprobación del riesgo aceptado corresponde a la dirección.

### 5.2 Matriz de riesgos inherentes

| P \ I | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| **5** |  |  | R-14 | R-01 |  |
| **4** |  |  | R-12 | R-05, R-06, R-07, R-17 |  |
| **3** |  |  | R-09 | R-02, R-03, R-08, R-15, R-18 | R-04, R-10, R-11, R-13 |
| **2** |  |  |  | R-19 | R-16 |
| **1** |  |  |  |  |  |

### 5.3 Registro de riesgos

| ID | Riesgo | P | I | Nivel | Tratamiento | Controles aplicados | Residual |
|---|---|---|---|---|---|---|---|
| R-01 | Credenciales débiles o filtradas permiten acceso | 5 | 4 | Crítico | Mitigar | Argon2id, política, bloqueo, TOTP, rate limit | 4 |
| R-02 | Reutilización o phishing de código TOTP | 3 | 4 | Alto | Mitigar | Cifrado del secreto, último paso, ventana corta | 6 |
| R-03 | Secuestro o fijación de sesión | 3 | 4 | Alto | Mitigar | Cookie firmada, HttpOnly, SameSite, versión de sesión | 4 |
| R-04 | Inyección SQL | 3 | 5 | Alto | Mitigar | Consultas parametrizadas, sin SQL dinámico | 2 |
| R-05 | XSS reflejado o almacenado | 4 | 4 | Alto | Mitigar | Autoescape, CSP, sanitización, sin JS inline | 4 |
| R-06 | CSRF en operaciones de estado | 4 | 4 | Alto | Mitigar | Token por sesión, Origin, SameSite | 3 |
| R-07 | Manipulación de precio, cantidad o rol | 4 | 4 | Alto | Mitigar | Recálculo en servidor, listas blancas, RBAC | 3 |
| R-08 | Alteración o insuficiencia de auditoría | 3 | 4 | Alto | Mitigar | Registro de acciones, acceso restringido, CSV seguro | 6 |
| R-09 | Repudio de acciones | 3 | 3 | Medio | Mitigar | Actor, IP, UA, fecha, entidad y detalle | 3 |
| R-10 | Fuga de datos sensibles en reposo | 3 | 5 | Alto | Mitigar | AES-256-GCM, AAD, claves externas | 5 |
| R-11 | Secretos en código o repositorio | 3 | 5 | Alto | Mitigar | Variables de entorno, `.gitignore`, permisos 600 | 3 |
| R-12 | Divulgación por mensajes de error | 4 | 3 | Alto | Mitigar | Página genérica, detalle solo en logs | 2 |
| R-13 | SSRF a través del proxy de video | 3 | 5 | Alto | Mitigar | Lista de hosts, HTTPS, rutas construidas | 5 |
| R-14 | Fuerza bruta o agotamiento de login | 5 | 3 | Alto | Mitigar | Rate limit, bloqueo temporal, mensajes genéricos | 6 |
| R-15 | Abuso de ancho de banda del streaming | 3 | 4 | Alto | Mitigar / aceptar | Límite por IP, timeout, sin almacenamiento | 8 |
| R-16 | Pérdida o corrupción de la base | 2 | 5 | Alto | Mitigar | Backup, restauración probada, WAL | 4 |
| R-17 | Caída o cambio de la fuente externa | 4 | 4 | Alto | Aceptar / mitigar | Caché TTL, espejos, alternativa ani-cli | 8 |
| R-18 | IDOR sobre pedidos o datos ajenos | 3 | 4 | Alto | Mitigar | Referencia aleatoria, verificación de dueño | 3 |
| R-19 | Asignación masiva de campos privilegiados | 2 | 4 | Medio | Mitigar | Structs de formulario y listas blancas | 2 |

### 5.4 Tratamiento de los riesgos altos

- **R-01 y R-14.** Además del hash y la política, se aplica un límite de intentos por IP y por correo, bloqueo temporal de la cuenta y respuestas que no revelan si el correo existe. El TOTP reduce el impacto de una contraseña comprometida.
- **R-04 y R-05.** Todas las consultas usan marcadores `?`; las plantillas escapan por defecto; la CSP bloquea scripts inline y orígenes externos. Los textos se limitan y normalizan antes de persistirse.
- **R-10.** La dirección y el teléfono se cifran antes de insertar el pedido. El descifrado solo ocurre en el detalle del pedido y en el panel autorizado. La autenticación del cifrado incluye el nombre del campo, de modo que un token no puede trasladarse a otro campo.
- **R-13.** El proxy no acepta una URL arbitraria del cliente: la construye el servidor a partir de un identificador de episodio y solo permite hosts `*.animeheaven.me` por HTTPS. Los espejos se rotan, pero siempre dentro del dominio permitido.
- **R-17 y R-15.** Se acepta el riesgo residual de la dependencia externa y del ancho de banda porque el proyecto es una demostración académica. Se documenta la alternativa ani-cli y se limita el consumo por IP.

### 5.5 Riesgos aceptados

| Riesgo | Justificación | Condición de revisión |
|---|---|---|
| R-15 | El video no se aloja y el tráfico es académico | Si el uso crece o se comercializa, contratar CDN y autenticación de streaming |
| R-17 | La fuente es un tercero sin contrato de nivel de servicio | Revisar mensualmente disponibilidad y legalidad; mantener ani-cli |
| R-16 (residual) | SQLite en un solo nodo | Migrar a PostgreSQL y réplica si aumenta la criticidad |

---

## 6. Controles de seguridad implementados

### 6.1 Autenticación y sesiones

| Control | Implementación | Riesgo mitigado |
|---|---|---|
| Hash de contraseñas | Argon2id con sal aleatoria y parámetros de costo | R-01 |
| Política de contraseñas | Longitud mínima, variedad, rechazo de claves comunes y datos del usuario | R-01 |
| Segundo factor | TOTP RFC 6238, QR de enrolamiento, secreto cifrado | R-01, R-02 |
| Anti-replay TOTP | Persistencia del último paso aceptado | R-02 |
| Bloqueo temporal | Contador de fallos y ventana de bloqueo | R-01, R-14 |
| Sesión | Cookie firmada, HttpOnly, SameSite=Lax, expiración | R-03 |
| Invalidación | `session_version` al cambiar contraseña o desactivar cuenta | R-03 |
| Logout | Eliminación de sesión y auditoría | R-03, R-09 |

La contraseña se verifica con una función que compara el hash y, cuando el usuario no existe, ejecuta un hash de relleno para reducir la diferencia de tiempo. Los mensajes de error de login son genéricos.

### 6.2 Autorización basada en roles

Cada ruta sensible llama a `requerir_rol` con la lista de roles permitidos. La función obtiene el usuario desde la base, compara el rol y, si no coincide, registra `acceso_denegado` y devuelve 403. Las rutas de cliente verifican además la propiedad del pedido o de la entrada de Mi lista. Los formularios administrativos no aceptan roles o estados fuera de las listas cerradas.

| Ruta | Roles permitidos |
|---|---|
| `/admin`, `/admin/productos`, `/admin/pedidos` | Vendedor, administrador |
| `/admin/usuarios`, `/admin/auditoria` | Administrador, auditor (auditoría solo lectura) |
| `/admin/anime` | Vendedor, administrador |
| `/auth/cuenta`, `/mi-lista`, `/carrito`, `/checkout` | Usuario autenticado |
| `/`, `/cartelera`, `/anime/:id`, `/tienda` | Público |

### 6.3 Cifrado de campos

Se usa AES-256-GCM con nonce aleatorio de 12 bytes y datos asociados `nakama:<campo>:v1`. El formato almacenado es `v1.<base64(nonce||ciphertext||tag)>`. Los campos cifrados son:

- `pedidos.direccion_envio_enc`
- `pedidos.telefono_enc`
- `usuarios.totp_secret_enc`

La clave `DATA_ENC_KEY` y la clave `TOTP_ENC_KEY` se cargan desde el entorno, deben ser base64 de 32 bytes y no se almacenan en la base. La aplicación falla al iniciar si faltan o tienen longitud incorrecta.

### 6.4 Prevención de inyección y XSS

- Todas las consultas usan `sqlx::query` con enlaces `?`; no se interpola texto en SQL.
- Las plantillas Minijinja escapan HTML por defecto. No se usa `|safe` con datos de usuario.
- La CSP es `default-src 'self'; img-src 'self' data:; media-src 'self'; style-src 'self'; script-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'`.
- Los formularios incluyen token CSRF; el servidor compara en tiempo constante y, si hay `Origin`, exige que coincida con el `Host`.
- Los textos se limitan en longitud y se eliminan caracteres de control.

### 6.5 Auditoría

La tabla `auditoria` registra, entre otros: login exitoso y fallido, TOTP, registro, cambios de contraseña, creación y edición de productos, transiciones de pedido, cambios de rol, acceso denegado y rechazo de CSRF. Cada fila contiene fecha UTC, actor, correo, acción, resultado (`ok`, `fallo`, `denegado`), entidad, identificador, IP, agente de usuario y detalle. El auditor accede a la consulta y a la exportación CSV; el vendedor no.

La exportación neutraliza celdas que comienzan con `=`, `+`, `-` o `@` para evitar inyección de fórmulas. El acceso a la auditoría está limitado por rol y las páginas HTML usan `Cache-Control: no-store`.

### 6.6 Protección de la transmisión

- En producción/demostración, el tráfico público se publica mediante un túnel HTTPS.
- La aplicación puede ejecutarse con TLS local mediante `USE_TLS=true` y certificados en `certs/`.
- `FORCE_HTTPS=true` redirige las solicitudes HTTP cuando hay un proxy que envía `X-Forwarded-Proto`.
- Se envía HSTS cuando TLS está activo.
- Las cookies pueden marcarse `Secure` con `COOKIE_SECURE=true` cuando el despliegue es solo HTTPS.

### 6.7 Validación de entrada y reglas de negocio

- Correo normalizado y validado; nombre y teléfono con longitud y formato.
- Cantidades de carrito entre 1 y el stock disponible.
- Precio unitario tomado de la base, nunca del formulario.
- Estados de pedido con transiciones permitidas: pendiente → pagado → enviado → entregado; cancelación permitida según estado.
- Referencias de pedido aleatorias y no secuenciales.
- Redirecciones solo a rutas internas (`/...`), nunca a un host externo.
- Límite de tamaño del cuerpo para evitar solicitudes gigantes.

### 6.8 Secretos y operación

- `.env` contiene los secretos y está excluido por `.gitignore`.
- `.env.example` documenta las variables sin valores reales.
- `scripts/generar-certificado.sh` crea un certificado de desarrollo.
- `scripts/restaurar.sh` restaura un respaldo.
- `instance/credenciales-demo.txt` se genera con permisos 600 y está excluido del repositorio.
- El binario `seed` permite una siembra limpia con `--reset` y no se ejecuta en producción.

### 6.9 Reproducción de anime

El reproductor no descarga ni almacena el video. El flujo es:

1. El navegador solicita `/anime/:id/episodio/:n/stream`.
2. El servidor verifica que el episodio exista en la base.
3. El resolver consulta la ficha del título, mapea el número de episodio y obtiene un MP4 firmado.
4. Se filtran el GIF de relleno y las URL con error; se generan espejos del mismo token.
5. Se reenvía el encabezado `Range` y se devuelve 206 con `Content-Range`, `Content-Type: video/mp4` y `Accept-Ranges`.
6. La URL se memoriza con TTL; si falla, se invalida y se resuelve de nuevo.

El endpoint valida el host de destino y aplica un límite de peticiones por IP. La página del episodio responde de inmediato y el video carga en segundo plano, por lo que una fuente lenta no bloquea la ficha. Si el video falla, se muestra la alternativa con ani-cli.

---

## 7. Verificación y evidencias

### 7.1 Pruebas unitarias

Se ejecutó `cargo test` con 8 pruebas: cifrado y descifrado, rechazo de token alterado, formato de precio, validación de correo y teléfono, política de contraseñas, redirección segura y utilidades de seguridad. Resultado: **8/8 correctas**.

Evidencia: `docs/evidencias/pruebas-unitarias.txt`.

### 7.2 Análisis estático

| Herramienta | Alcance | Resultado |
|---|---|---|
| Semgrep 1.189.0 | Rust, secretos, scripts | 53 reglas, 91 archivos, **0 hallazgos** |
| Bandit 1.9.4 | Scripts Python | 351 líneas, **0 hallazgos** |
| Clippy 1.100 | Todos los targets | **Sin advertencias** |
| `cargo fmt` | Formato | **Sin cambios pendientes** |

Los tres hallazgos iniciales de Semgrep correspondían al uso de `std::env::args` en herramientas locales (`seed`, `codigo-totp`, `probar_fuente`), no a entradas de red ni a decisiones de autorización. Se justificaron con comentarios `nosemgrep` y la exploración posterior quedó en cero. Bandit detectó inicialmente un `assert` y contraseñas de prueba embebidas en la suite E2E; se reemplazaron por una excepción explícita y por contraseñas aleatorias generadas en tiempo de ejecución.

Evidencias: `docs/evidencias/semgrep.txt` y `docs/evidencias/bandit.txt`.

### 7.3 Pruebas de extremo a extremo

La suite `scripts/prueba_e2e.py` recorre la aplicación con sesiones reales y TOTP calculado. Cubre:

- Portada, cartelera, ficha, reproductor y API pública.
- Registro, enrolamiento TOTP, login, cuenta y logout.
- Mi lista, progreso y persistencia.
- Carrito, checkout, pedido, cancelación y cifrado en la base.
- Login de administrador, panel, productos, pedidos, usuarios y auditoría.
- Control de acceso por rol: vendedor sin usuarios ni auditoría; auditor sin modificaciones.
- Rechazo de CSRF, IDOR y accesos no autenticados.

Resultado: **67/67 comprobaciones correctas**.

Evidencia: `docs/evidencias/e2e.txt`.

### 7.4 Verificación de reproducción

Se probaron 12 títulos disponibles, solicitando los primeros 1024 bytes con `Range`. Todos respondieron **206 Partial Content** con `Content-Type: video/mp4`.

| Título | Episodio probado | Resultado |
|---|---|---|
| K-On! | 1, 2, 3, 13 | 206, tamaños 136.463.990 / 140.323.540 / 138.785.642 / 116.498.954 bytes |
| K-On!! | 1 | 206 |
| Frieren | 1 | 206 |
| Jujutsu Kaisen | 1 | 206 |
| Demon Slayer | 1 | 206 |
| Attack on Titan | 1 | 206 |
| Chainsaw Man | 1 | 206 |
| SPY x FAMILY | 1 | 206 |
| One Piece | 1 | 206 |
| Solo Leveling | 1 | 206 |
| Dandadan | 1 | 206 |
| My Hero Academia | 1 | 206 |

También se verificó una búsqueda dentro del episodio 1 de K-On! (`Range: bytes=68000000-68001023`), que devolvió el fragmento correcto con `Content-Range: bytes 68000000-68001023/136463990`. Esto confirma que la barra de progreso y el avance funcionan.

### 7.5 Pruebas manuales de seguridad

| Caso | Resultado esperado | Resultado |
|---|---|---|
| Acceso a `/admin` sin sesión | Redirección a login | Correcto |
| Acceso de vendedor a `/admin/usuarios` | 403 y auditoría | Correcto |
| Acceso de auditor a edición | 403 | Correcto |
| POST sin token CSRF | 400/403 | Correcto |
| POST con token de otra sesión | Rechazo | Correcto |
| Pedido de otro usuario | 404/403 | Correcto |
| Inyección SQL en búsqueda | Sin cambio de consulta | Correcto |
| Script en nombre de producto | Escape HTML | Correcto |
| URL de video externa | Rechazo por lista de hosts | Correcto |
| Reinicio con secreto faltante | Falla al iniciar | Correcto |

### 7.6 Limitaciones de la verificación

No se ejecutó una prueba de penetración formal ni un escaneo dinámico con ZAP o Burp. No se dispone de un SIEM ni de un WAF. La suite E2E se ejecuta contra el entorno local; la publicación por túnel HTTPS se verificó por separado con pruebas de página, API y streaming. No se midió latencia bajo carga sostenida. Estas limitaciones se retoman en las recomendaciones.

---

## 8. Políticas de seguridad

Las políticas completas se encuentran en `docs/politicas-seguridad.md`. Se alinean con los controles del Anexo A de ISO/IEC 27001:2022 y con las funciones de NIST CSF 2.0.

| Política | Propósito | ISO/IEC 27001:2022 | NIST CSF 2.0 |
|---|---|---|---|
| P-01 Gobierno y roles | Asignar responsabilidades de seguridad | 5.1, 5.2, 5.3 | GV.RR, GV.OC |
| P-02 Control de acceso | Aplicar mínimo privilegio y RBAC | 5.15, 5.18, 8.2, 8.3 | PR.AA |
| P-03 Contraseñas y MFA | Proteger credenciales y segundo factor | 5.17, 8.5 | PR.AA |
| P-04 Criptografía | Proteger datos en tránsito y reposo | 8.24, 8.5 | PR.DS |
| P-05 Desarrollo seguro | Integrar seguridad en el ciclo de vida | 8.25, 8.26, 8.28, 8.31, 8.32 | ID.RA, PR.PS |
| P-06 Registro y monitoreo | Detectar y conservar evidencia | 8.15, 8.16 | DE.AE, DE.CM |
| P-07 Protección de datos | Minimizar, retener y eliminar datos | 5.12, 5.13, 8.10, 8.11, 8.12 | PR.DS |
| P-08 Respaldo y recuperación | Restaurar la operación | 8.13 | PR.DS, RC.RP |
| P-09 Terceros y proveedores | Gestionar dependencias externas | 5.19, 5.20, 5.21, 5.22, 8.30 | GV.SC |
| P-10 Respuesta a incidentes | Coordinar detección, respuesta y mejora | 5.24–5.28, 8.16 | RS.MA, RS.CO, RS.AN |
| P-11 Uso aceptable y concienciación | Reducir el error humano | 7.1, 7.2, 7.3, 8.1 | PR.AT |
| P-12 Gestión de cambios | Evitar regresiones y cambios no autorizados | 8.32, 8.31 | PR.PS, ID.IM |

Cada política define alcance, declaraciones, roles, evidencia, métricas y revisión. La dirección aprueba las políticas y revisa los riesgos aceptados al menos una vez al año o cuando cambie el contexto.

---

## 9. Plan de respuesta a incidentes

El plan completo está en `docs/plan-respuesta-incidentes.md`. Sigue el ciclo de NIST SP 800-61r3 y se adapta a una empresa pequeña.

### 9.1 Fases

1. **Preparación.** Roles, contactos, inventario, backups, runbooks, canal seguro y pruebas de mesa.
2. **Detección y análisis.** Alertas de auditoría, fallos de login, errores 5xx, cambios inusuales, reporte de usuarios. Se clasifica severidad y se abre un incidente con identificador.
3. **Contención, erradicación y recuperación.** Aislar la cuenta o el host, rotar claves, revocar sesiones, restaurar desde respaldo verificado, validar integridad y volver a operar.
4. **Actividad posterior.** Revisión sin culpa, lecciones aprendidas, actualización de políticas y controles, métricas y comunicación.

### 9.2 Severidad

| Nivel | Descripción | Tiempo de primera respuesta |
|---|---|---|
| S1 Crítico | Exposición masiva de datos, administrador comprometido, ransomware | Inmediato, ≤ 15 min |
| S2 Alto | Acceso no autorizado confirmado, pedidos alterados, TOTP comprometido | ≤ 1 hora |
| S3 Medio | Intentos de fuerza bruta sostenidos, XSS o CSRF contenido | ≤ 4 horas |
| S4 Bajo | Evento sospechoso sin impacto, error de configuración | ≤ 1 día hábil |

### 9.3 Roles

| Rol | Responsabilidad |
|---|---|
| Coordinador de incidentes | Dirige, decide y comunica |
| Analista técnico | Investiga logs, reproduce y contiene |
| Responsable de operaciones | Aplica cambios, restaura y verifica |
| Responsable de negocio | Evalúa impacto y comunicación externa |
| Asesor legal | Evalúa obligaciones de notificación |

### 9.4 Playbooks incluidos

- Credenciales comprometidas o relleno de credenciales.
- Fuga de datos personales o de pedidos.
- Alteración de precios, pedidos o catálogo.
- XSS/CSRF confirmado.
- Abuso o caída del proxy de video.
- Pérdida o corrupción de la base.
- Compromiso de dependencia o secreto expuesto.

Cada playbook incluye detección, evidencia, contención, erradicación, recuperación, comunicación y criterios de cierre.

---

## 10. Conclusiones

1. **La seguridad se integró en el diseño, no se agregó al final.** El modelado STRIDE y el análisis de riesgos guiaron decisiones concretas: cifrar campos, separar roles, validar en servidor, limitar intentos y auditar acciones.
2. **Los controles son verificables.** No basta con afirmar que hay RBAC o CSRF: las pruebas E2E demuestran que un vendedor no accede a usuarios, que un auditor no modifica, que un pedido ajeno no se muestra y que un POST sin token se rechaza.
3. **La defensa en profundidad reduce el impacto.** Argon2id protege las contraseñas, el TOTP añade un factor, el cifrado protege los datos en reposo y la auditoría permite investigar. Ningún control aislado es suficiente.
4. **La dependencia externa es el eslabón más frágil.** La fuente de video puede caer o cambiar. La caché, la rotación de espejos y la alternativa ani-cli permiten sostener la experiencia, pero no eliminan el riesgo.
5. **El proyecto es funcional y demostrable.** La cartelera reproduce anime real, la tienda completa el flujo de compra y el panel administrativo opera con roles diferenciados.
6. **Quedan mejoras claras.** Migrar a PostgreSQL, añadir un proveedor de identidad, integrar análisis de dependencias en CI, desplegar un WAF y automatizar la rotación de claves son los siguientes pasos naturales.

---

## 11. Recomendaciones

| Prioridad | Recomendación | Beneficio |
|---|---|---|
| Alta | Migrar de SQLite a PostgreSQL con réplica | Disponibilidad y concurrencia |
| Alta | Añadir verificación de correo y recuperación segura | Reduce cuentas falsas y soporte |
| Alta | Integrar `cargo audit`/Dependabot y Semgrep en CI | Detección temprana de dependencias vulnerables |
| Alta | Rotar claves y secretos con un gestor dedicado | Reduce el impacto de una filtración |
| Media | Implementar un WAF y limitación distribuida | Mitiga fuerza bruta y abuso |
| Media | Añadir registro estructurado a un SIEM | Detección y correlación |
| Media | Firmar y verificar la integridad de los respaldos | Recuperación confiable |
| Media | Autenticación de streaming y control de sesiones concurrentes | Reduce el uso compartido de cuentas |
| Baja | Internacionalización y accesibilidad WCAG 2.2 AA | Mayor alcance y usabilidad |
| Baja | Pruebas de carga y caos | Conocer límites reales |

---

## 12. Bibliografía

Argon2. (2021). *RFC 9106: Argon2 memory-hard function for password hashing and proof-of-work applications*. Internet Engineering Task Force. https://www.rfc-editor.org/rfc/rfc9106

Axum. (2024). *Axum documentation*. https://docs.rs/axum

Instituto Nacional de Ciberseguridad. (2023). *Guía de seguridad en aplicaciones web*. INCIBE.

International Organization for Standardization. (2022). *ISO/IEC 27001:2022. Information security, cybersecurity and privacy protection — Information security management systems — Requirements*. ISO.

International Organization for Standardization. (2022). *ISO/IEC 27002:2022. Information security, cybersecurity and privacy protection — Information security controls*. ISO.

Menezes, A. J., van Oorschot, P. C., & Vanstone, S. A. (1996). *Handbook of applied cryptography*. CRC Press.

Microsoft. (2024). *STRIDE threat model*. Microsoft Learn. https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats

National Institute of Standards and Technology. (2007). *NIST SP 800-38D: Recommendation for block cipher modes of operation: Galois/Counter Mode (GCM) and GMAC*. U.S. Department of Commerce. https://doi.org/10.6028/NIST.SP.800-38D

National Institute of Standards and Technology. (2017). *NIST SP 800-63B: Digital identity guidelines — Authentication and lifecycle management*. U.S. Department of Commerce. https://doi.org/10.6028/NIST.SP.800-63b

National Institute of Standards and Technology. (2024). *NIST Cybersecurity Framework (CSF) 2.0*. U.S. Department of Commerce. https://doi.org/10.6028/NIST.CSWP.29

National Institute of Standards and Technology. (2025). *NIST SP 800-61r3: Incident response recommendations and considerations for cybersecurity risk management*. U.S. Department of Commerce. https://doi.org/10.6028/NIST.SP.800-61r3

OWASP Foundation. (2021). *OWASP Top 10:2021*. https://owasp.org/Top10/

OWASP Foundation. (2021). *OWASP Application Security Verification Standard 4.0.3*. https://owasp.org/www-project-application-security-verification-standard/

Rust Project. (2024). *The Rust programming language*. https://doc.rust-lang.org/book/

Shostack, A. (2014). *Threat modeling: Designing for security*. Wiley.

SQLx. (2024). *SQLx documentation*. https://docs.rs/sqlx

TOTP. (2011). *RFC 6238: TOTP: Time-based one-time password algorithm*. Internet Engineering Task Force. https://www.rfc-editor.org/rfc/rfc6238

TLS. (2018). *RFC 8446: The Transport Layer Security (TLS) protocol version 1.3*. Internet Engineering Task Force. https://www.rfc-editor.org/rfc/rfc8446

---

## Anexo A. Rutas principales

| Método | Ruta | Descripción | Acceso |
|---|---|---|---|
| GET | `/` | Portada de la cartelera | Público |
| GET | `/cartelera` | Catálogo con filtros y paginación | Público |
| GET | `/anime/:id` | Ficha y episodios | Público |
| GET | `/anime/:id/episodio/:n` | Reproductor | Público |
| GET | `/anime/:id/episodio/:n/stream` | Proxy de video con Range | Público con límite |
| POST | `/anime/:id/progreso` | Marcar episodio visto | Cliente autenticado |
| GET/POST | `/anime/:id/lista` | Guardar en Mi lista | Cliente autenticado |
| GET | `/mi-lista` | Lista personal | Cliente autenticado |
| GET | `/api/cartelera` | API pública JSON | Público |
| GET | `/tienda` | Catálogo de productos | Público |
| GET | `/producto/:id` | Detalle de producto | Público |
| GET/POST | `/carrito` | Carrito | Cliente autenticado |
| GET/POST | `/checkout` | Confirmar pedido | Cliente autenticado |
| GET | `/mis-pedidos` | Historial propio | Cliente autenticado |
| GET | `/auth/login` | Inicio de sesión | Público |
| GET/POST | `/auth/totp` | Segundo factor | Público con sesión parcial |
| GET/POST | `/auth/registro` | Registro | Público |
| GET/POST | `/auth/cuenta` | Datos y cambio de contraseña | Autenticado |
| GET | `/admin` | Panel | Vendedor, administrador |
| GET | `/admin/usuarios` | Gestión de usuarios | Administrador |
| GET | `/admin/auditoria` | Auditoría | Administrador, auditor |
| GET | `/admin/auditoria/export.csv` | Exportación | Administrador, auditor |

## Anexo B. Variables de entorno

| Variable | Obligatoria | Descripción |
|---|---|---|
| `SECRET_KEY` | Sí | Secreto de firma de sesiones, ≥ 50 caracteres |
| `DATA_ENC_KEY` | Sí | Clave AES-256 en base64 (32 bytes) |
| `TOTP_ENC_KEY` | Sí | Clave AES-256 para secretos TOTP (32 bytes) |
| `BIND_ADDR` | No | Dirección de escucha, por defecto `127.0.0.1:5000` |
| `DATABASE_PATH` | No | Ruta de SQLite |
| `SESSION_MINUTOS` | No | Duración de sesión |
| `COOKIE_SECURE` | No | Marca la cookie como Secure |
| `FORCE_HTTPS` | No | Redirige a HTTPS si el proxy lo indica |
| `TRUST_PROXY` | No | Confía en `X-Forwarded-For` |
| `RATELIMIT_ENABLED` | No | Activa límites |
| `USE_TLS` | No | Activa TLS local |
| `SSL_CERT`, `SSL_KEY` | No | Rutas del certificado y la clave |

## Anexo C. Reproducción del entorno

```bash
# Dependencias y compilación
export PATH="$HOME/.cargo/bin:$PATH"
cargo build

# Secretos y base de datos
cargo run --bin generar-secretos
cargo run --bin seed -- --reset

# Servidor local
cargo run

# Pruebas
cargo test
cargo clippy --all-targets
python3 scripts/prueba_e2e.py

# TLS local
bash scripts/generar-certificado.sh
USE_TLS=true SSL_CERT=certs/dev-cert.pem SSL_KEY=certs/dev-key.pem cargo run
```

Las credenciales de demostración se generan en `instance/credenciales-demo.txt` con permisos 600. No deben incluirse en el informe, el repositorio ni capturas públicas.

## Anexo D. Correspondencia con la consigna

| Requisito | Evidencia |
|---|---|
| Hash Argon2/bcrypt | `src/security.rs`, pruebas unitarias |
| TOTP 2FA | `src/totp.rs`, rutas `/auth/totp`, E2E |
| RBAC ≥ 3 roles | Cuatro roles, `requerir_rol`, E2E de denegaciones |
| Cifrado de campo sensible | AES-256-GCM en dirección, teléfono y TOTP; prueba E2E en base |
| HTTPS | TLS local y túnel HTTPS de demostración |
| SQL parametrizado | `sqlx::query` con `?` en todas las rutas |
| XSS | Autoescape, CSP, sanitización |
| CSRF | Token por sesión, Origin, SameSite |
| Auditoría | Tabla `auditoria`, panel y CSV |
| Sin secretos en código | `.env`, `.gitignore`, permisos 600 |
| Semgrep/Bandit | `docs/evidencias/semgrep.txt`, `bandit.txt` |
| STRIDE y DFD | Sección 4 y `docs/dfd-nivel-1.svg` |
| Riesgos y tratamiento | Sección 5 |
| Políticas ISO/NIST | `docs/politicas-seguridad.md` |
| Respuesta a incidentes | `docs/plan-respuesta-incidentes.md` |
| Conclusiones y APA | Secciones 10 y 12 |
| Abstract en inglés | Sección “Abstract” |
