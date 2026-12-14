# AniVerse S.R.L. · Seguridad de una plataforma de streaming de series y películas con comercio electrónico

Universidad Privada Boliviana · Seguridad Informática (IS3012) · II-2026

**Autor:** Carlos Daniel Ochoa Molina · danielochoa1@upb.edu

**Docente:** PhD(c). Ing. René Fernando Sosa Santos · **Versión:** 2.0 · 14 de diciembre de 2026

**Repositorio:** https://github.com/Suikasama123/animepage

## Resumen ejecutivo

Una cuenta de AniVerse vincula preferencias audiovisuales, pedidos y datos de entrega. Este trabajo estudia cómo proteger esa información en una empresa ficticia de video bajo demanda especializada en anime. El sistema combina Rust, Axum y SQLite con reproducción HLS en el navegador. Un diagrama de flujo distingue la cuenta y los pedidos locales de las consultas externas de catálogo, imágenes y medios.

El análisis STRIDE relaciona 22 escenarios con sus riesgos, tratamientos y responsables. Se implementaron autenticación de dos factores, cuatro roles, cifrado de campos, validación y auditoría. La revisión incluye 11 pruebas unitarias, ocho comprobaciones de páginas HTTPS y una recuperación de datos de demostración. Se distingue la evidencia actual de los informes históricos. La dependencia de terceros limita la continuidad de la reproducción.

**Palabras clave:** streaming, STRIDE, seguridad web, TOTP, ISO/IEC 27001, NIST CSF 2.0.

## Abstract

AniVerse is a fictional video-on-demand business that specializes in anime and sells merchandise. A single account connects viewing preferences, orders and shipping details. This study examines how to protect these records while relying on external catalog, artwork and media providers. The application uses Rust, Axum and SQLite and plays HTTP Live Streaming content in a browser.

A data flow diagram and STRIDE analysis link 22 scenarios to risk treatments and accountable roles. The application implements two-factor authentication, four server-enforced roles, field encryption, input validation and audit logging. Verification included 11 unit tests, eight HTTPS page checks and recovery of a sample database. Earlier reports are distinguished from current evidence. Playback availability remains dependent on third parties.

**Keywords:** video streaming, web security, STRIDE, TOTP, risk management.

## 1. Introducción

### 1.1 Contexto

AniVerse S.R.L. es una empresa ficticia de distribución de series y películas bajo demanda. Su primera línea editorial es el anime. Los clientes también pueden comprar artículos físicos. Una misma identidad vincula el progreso de visualización con datos de envío. El problema consiste en dar a cada persona acceso a lo que necesita, preservar la trazabilidad de los pedidos y mantener operativas las funciones locales cuando un proveedor deja de responder.

Roku Staff (2024) comunicó dos incidentes de acceso a cuentas con credenciales procedentes de otros servicios. En menos de 400 casos se registraron compras no autorizadas. El antecedente motiva el segundo factor y la revisión de eventos de cuenta y pedido en AniVerse (R-01 y R-09). Roku aclaró que no era el origen de esas credenciales.

Crunchyroll comunicó que un incidente con un proveedor afectó principalmente información de tickets de atención al cliente (Singh, 2026). La publicación no verificó de manera independiente las cifras atribuidas al responsable. El caso justifica documentar qué terceros intervienen y qué datos reciben (P-09). No se atribuye a AniVerse un sistema de soporte equivalente ni se confunde la exposición de tickets con una filtración de películas.

### 1.2 Objetivos

**Objetivo general.** Diseñar, implementar y evaluar una aplicación web segura para AniVerse S.R.L., acompañada de un análisis de riesgos y de políticas de seguridad alineadas con estándares reconocidos.

**Objetivos específicos.**

1. Identificar los activos de información y los flujos de datos de la plataforma.
2. Modelar las amenazas con STRIDE y representar la arquitectura mediante un diagrama de flujo de datos.
3. Evaluar los riesgos según probabilidad e impacto, y definir su tratamiento.
4. Implementar controles técnicos verificables: autenticación, autorización, criptografía, validación, auditoría y protección de la transmisión.
5. Verificar el comportamiento con pruebas unitarias, análisis estático y pruebas de extremo a extremo.
6. Redactar políticas, un plan de respuesta a incidentes y recomendaciones de mejora.
7. Demostrar la reproducción de anime dentro de la aplicación, con una alternativa de respaldo.

### 1.3 Alcance

El alcance incluye la aplicación web, su base de datos, los procesos de autenticación y autorización, la tienda, la cartelera, el reproductor, el panel administrativo, la auditoría y los scripts de operación. No incluye la infraestructura física, la red corporativa, un proveedor de pagos real, un sistema de correo transaccional ni un centro de operaciones de seguridad. El video en línea se transmite bajo demanda. Se admite un MP4 local autorizado para episodios registrados, si lo aporta el operador.

### 1.4 Metodología

Se combinaron marcos y prácticas complementarias:

- **STRIDE** (Shostack, 2014) para estructurar las amenazas por categoría.
- **ISO/IEC 27001:2022** e **ISO/IEC 27002:2022** (International Organization for Standardization [ISO], 2022a, 2022b) para el sistema de gestión y los controles.
- **NIST Cybersecurity Framework 2.0** (National Institute of Standards and Technology [NIST], 2024) para organizar las funciones de gobernar, identificar, proteger, detectar, responder y recuperar.
- **OWASP ASVS 4.0.3** y **OWASP Top 10:2021** (OWASP Foundation, 2021a, 2021b) como referencia de verificación de seguridad de aplicaciones.
- **Criptografía y transporte:** Argon2 (Biryukov et al., 2021), TOTP (M’Raihi et al., 2011), AES-GCM (Dworkin, 2007) y TLS (Rescorla, 2018).
- **NIST SP 800-61r3** (Nelson et al., 2025) para la respuesta a incidentes.

El trabajo se organizó en cinco etapas: (1) caso y activos, (2) modelado y riesgos, (3) diseño e implementación, (4) verificación y evidencia, (5) políticas y respuesta a incidentes.

---

## 2. Caso de estudio y activos

### 2.1 Descripción del negocio

AniVerse S.R.L. ofrece dos experiencias integradas:

1. **Streaming.** La cartelera en línea permite buscar títulos y navegar por estado. La selección local añade género, agenda, progreso y lista personal. Las fichas y los episodios tienen páginas propias.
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
| A-13 | Fuente externa de video | Disponibilidad y legalidad del contenido | Bajo | Medio | Alto | Contenido |
| A-14 | Manifiestos y pistas HLS | Listas temporales e índices de segmentos en memoria | Medio | Alto | Alto | Operaciones |
| A-15 | Imágenes y conexión externa | Portadas y banners, solicitudes del navegador a AniList | Medio | Medio | Bajo | Contenido |
| A-16 | Biblioteca local | Archivos autorizados opcionales, separados de SQLite | Bajo | Alto | Medio | Contenido |

### 2.3 Requisitos de seguridad

Los requisitos se derivaron del caso y de la consigna académica:

- **RQS-01.** Las contraseñas deben almacenarse con un algoritmo de hash lento y salado; nunca en claro ni con hash rápido.
- **RQS-02.** Toda cuenta debe configurar TOTP antes de completar el ingreso. La consulta del catálogo es pública.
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
| Multimedia | HTML5, hls.js 1.7.5 y HLS nativo | Pistas de audio y video, selección de calidad |
| Observabilidad | tracing + auditoría en SQLite | Logs y evidencia de acciones |
| Pruebas | cargo test, Clippy, Semgrep, Bandit, suite E2E | Verificación funcional y de seguridad |

La aplicación sigue una arquitectura en capas: rutas, servicios de seguridad, acceso a datos y plantillas. Las rutas no confían en el navegador: vuelven a comprobar sesión, rol, CSRF, propiedad del recurso y estado del pedido.

### 3.2 Diagrama de flujo de datos

![Diagrama de flujo de datos de nivel 1](dfd-nivel-1.svg)

**Lectura del DFD.** Las flechas representan intercambios lógicos. D1 incluye la tabla de auditoría. D2 es volátil; no forma parte del respaldo.

| Flujo | Origen y destino | Datos y finalidad |
|---|---|---|
| F1 | Navegador ↔ P1 | Ingreso, enrolamiento TOTP y cookie de sesión por HTTPS |
| F2 | Navegador ↔ P2 | Búsqueda, ficha, progreso local, manifiestos y segmentos |
| F3 | Navegador ↔ P3 | Carrito, datos de envío y confirmación del pedido |
| F4 | Personal ↔ P4 | Administración y consulta de bitácora según rol |
| F5 | P1–P4 ↔ D1 | Cuentas, selección, productos, pedidos y acciones auditadas mediante SQLx |
| F6 | P1 y P2 ↔ D2 | Sesiones y cachés temporales de fichas y listas |
| F7 | P2 ↔ Miruro | Consulta por título, estado, cursor e identificador de episodio |
| F8 | P2 ↔ CDN | Listas de video y audio, fragmentos bajo demanda |
| F9 | Navegador ↔ AniList | Solicitud directa de imagen. El tercero recibe metadatos de conexión |
| F10 | D3 → P2 | MP4 opcional con lectura por intervalos para la selección local |
| F11 | D1 → D4 | Copia SQLite consistente y resumen SHA-256 |

### 3.3 Límites de confianza

El navegador presenta la interfaz. El servidor comprueba identidad, permisos, propiedad y reglas del pedido. SQLite y las copias quedan bajo custodia de Operaciones; las claves se conservan por separado. Miruro y las CDN no participan en la autenticación ni en la compra. Las portadas se descargan desde el navegador y constituyen un flujo distinto del video. La integración multimedia se basa en el mecanismo de consulta de ani-cli y en hls.js (pystardust, s. f.; video-dev, s. f.).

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
| AM-08 | Tampering | D1 Auditoría | Alteración o borrado de evidencia | R-08 | Acceso restringido, auditoría de acciones, CSV seguro |
| AM-09 | Repudiation | P3/P4 | Usuario niega haber realizado una acción | R-09 | Registro con actor, IP, UA, fecha y entidad |
| AM-10 | Information disclosure | D1 SQLite | Lectura de direcciones, teléfonos o TOTP en claro | R-10 | AES-256-GCM con AAD, claves en entorno |
| AM-11 | Information disclosure | A-02 Secretos | Claves versionadas o accesibles | R-11 | `.env`, `.gitignore`, permisos 600, generación |
| AM-12 | Information disclosure | Errores | Mensajes con SQL, rutas o stack traces | R-12 | Páginas genéricas, detalle solo en logs |
| AM-13 | Information disclosure | Proxy de video | SSRF hacia servicios internos | R-13 | Lista de hosts, HTTPS, sin redirecciones arbitrarias |
| AM-14 | Denial of service | P1 Login | Fuerza bruta o bloqueo de cuentas | R-14 | Rate limit, bloqueo temporal, mensajes genéricos |
| AM-15 | Denial of service | P2 Streaming | Abuso de ancho de banda o agotamiento de conexiones | R-15 | Límite por IP, timeout, caché de URL |
| AM-16 | Denial of service | D1 y D4 | Pérdida o corrupción de la base | R-16 | Copia consistente, verificación y recuperación |
| AM-17 | Denial of service | P2, F7 y F8 | Interrupción del catálogo o de una pista | R-17 | Selección local y aviso de disponibilidad |
| AM-18 | Elevation of privilege | Pedidos | IDOR sobre pedidos de otro usuario | R-18 | Referencia no secuencial y verificación de dueño |
| AM-19 | Elevation of privilege | Formularios | Asignación masiva de rol o estado | R-19 | Campos permitidos y listas blancas |
| AM-20 | Denial of service | D1, F5 | Saturación de consultas | R-20 | Paginación, índices y WAL |
| AM-21 | Elevation of privilege | P4, F4 | Acción administrativa fuera del rol | R-21 | Autorización en servidor y registro |
| AM-22 | Information disclosure | A-15, F9 | Tercero recibe metadatos de navegación | R-22 | Control de referencia y transparencia |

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
| **4** |  | R-22 | R-12 | R-05, R-06, R-07, R-17 |  |
| **3** |  |  | R-09, R-20 | R-02, R-03, R-08, R-15, R-18 | R-04, R-10, R-11, R-13 |
| **2** |  |  |  | R-19 | R-16, R-21 |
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
| R-16 | Pérdida o corrupción de la base | 2 | 5 | Alto | Mitigar | Copia, recuperación aislada y WAL | 4 |
| R-17 | Caída o cambio de la fuente externa | 4 | 4 | Alto | Aceptar / mitigar | Caché temporal, selección y MP4 local opcional | 8 |
| R-18 | IDOR sobre pedidos o datos ajenos | 3 | 4 | Alto | Mitigar | Referencia aleatoria, verificación de dueño | 3 |
| R-19 | Asignación masiva de campos privilegiados | 2 | 4 | Medio | Mitigar | Structs de formulario y listas blancas | 2 |
| R-20 | Saturación de SQLite | 3 | 3 | Medio | Mitigar | Paginación, índices y WAL | 6 |
| R-21 | Operación fuera del rol | 2 | 5 | Alto | Mitigar | Roles permitidos en el servidor y bitácora | 5 |
| R-22 | Metadatos de conexión hacia AniList | 4 | 2 | Medio | Mitigar | Referencia limitada, informar al usuario | 4 |

Los valores residuales son estimaciones del caso, no frecuencias observadas. La reducción depende de que se mantengan los controles. Por ejemplo, en R-21 se estima una probabilidad residual de 1 y un impacto de 5 por la autorización previa; en R-17 se conserva P=4 y se reduce I a 2 al poder seguir usando pedidos y selección local. El siguiente reparto identifica responsables de tratamiento y políticas aplicables.

| Responsable | Riesgos | Políticas | Evidencia o revisión |
|---|---|---|---|
| Seguridad | R-01, R-02, R-03, R-14, R-21 | P-01, P-02, P-03, P-11 | Flujos de cuenta, permisos y revisión de accesos |
| Desarrollo | R-04, R-05, R-06, R-07, R-12, R-18, R-19 | P-02, P-05, P-12 | Cambios en formularios, consultas y reglas de negocio |
| Auditoría | R-08, R-09 | P-06, P-10 | Registro de acciones y conservación de eventos |
| Operaciones | R-10, R-11, R-16, R-20 | P-04, P-07, P-08 | Custodia de claves, respaldo y recuperación |
| Contenido y Operaciones | R-13, R-15, R-17, R-22 | P-07, P-09, P-10 | Inventario de terceros y continuidad del servicio |

### 5.4 Tratamiento de los riesgos altos

- **R-01 y R-14.** Además del hash y la política, se aplica un límite de intentos por IP y por correo, bloqueo temporal de la cuenta y respuestas que no revelan si el correo existe. El TOTP reduce el impacto de una contraseña comprometida.
- **R-04 y R-05.** Todas las consultas usan marcadores `?`; las plantillas escapan por defecto; la CSP bloquea scripts inline y orígenes externos. Los textos se limitan y normalizan antes de persistirse.
- **R-10.** La dirección y el teléfono se cifran antes de insertar el pedido. El descifrado solo ocurre en el detalle del pedido y en el panel autorizado. La autenticación del cifrado incluye el nombre del campo, de modo que un token no puede trasladarse a otro campo.
- **R-13.** El servidor resuelve los recursos de las listas y valida el destino HTTPS contra los dominios admitidos. El navegador usa claves e índices locales.
- **R-17 y R-15.** Operaciones limita solicitudes y mantiene cachés temporales. Si el proveedor falla, la selección local sigue visible; la reproducción independiente requiere un MP4 autorizado.

### 5.5 Riesgos aceptados

| Riesgo | Justificación | Condición de revisión |
|---|---|---|
| R-15 | El video no se aloja y el tráfico es académico | Si el uso crece o se comercializa, contratar CDN y autenticación de streaming |
| R-17 | La fuente es un tercero sin contrato de nivel de servicio | Revisar mensualmente disponibilidad y legalidad; comprobar el material local autorizado |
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
| `/admin` | Vendedor, administrador y auditor |
| `/admin/productos`, `/admin/pedidos` | Vendedor y administrador |
| `/admin/usuarios` | Administrador |
| `/admin/auditoria` | Administrador y auditor |
| `/admin/anime` | Vendedor, administrador |
| `/auth/cuenta`, `/mi-lista`, `/carrito`, `/checkout` | Usuario autenticado |
| `/`, `/cartelera`, `/anime/:id`, `/tienda` | Público |

### 6.3 Cifrado de campos

Se usa AES-256-GCM con nonce aleatorio de 12 bytes y datos asociados `nakama:<campo>:v1` (se conserva el identificador original para compatibilidad con registros anteriores). El formato almacenado es `v1.<base64(nonce||ciphertext||tag)>`. Los campos cifrados son:

- `pedidos.direccion_envio_enc`
- `pedidos.telefono_enc`
- `usuarios.totp_secret_enc`

La clave `DATA_ENC_KEY` y la clave `TOTP_ENC_KEY` se cargan desde el entorno, deben ser base64 de 32 bytes y no se almacenan en la base. La aplicación falla al iniciar si faltan o tienen longitud incorrecta.

### 6.4 Prevención de inyección y XSS

- Todas las consultas usan `sqlx::query` con enlaces `?`; no se interpola texto en SQL.
- Las plantillas Minijinja escapan HTML por defecto. No se usa `|safe` con datos de usuario.
- La política de contenido permite scripts locales, imágenes de AniList y recursos `blob:` para el reproductor y su trabajador. Véase `src/main.rs` para la política completa. Los títulos del catálogo se insertan con `textContent`.
- Los formularios incluyen token CSRF; el servidor compara en tiempo constante y, si hay `Origin`, exige que coincida con el `Host`.
- Los textos se limitan en longitud y se eliminan caracteres de control.

### 6.5 Auditoría

La tabla `auditoria` registra, entre otros: login exitoso y fallido, TOTP, registro, cambios de contraseña, creación y edición de productos, transiciones de pedido, cambios de rol, acceso denegado y rechazo de CSRF. Cada fila contiene fecha UTC, actor, correo, acción, resultado (`ok`, `fallo`, `denegado`), entidad, identificador, IP, agente de usuario y detalle. El auditor accede a la consulta y a la exportación CSV; el vendedor no.

La exportación neutraliza celdas que comienzan con `=`, `+`, `-` o `@` para evitar inyección de fórmulas. El acceso a la auditoría está limitado por rol y las páginas HTML usan `Cache-Control: no-store`.

### 6.6 Protección de la transmisión

- La demostración se ejecuta sobre HTTPS local con `COOKIE_SECURE=true`. Un despliegue público requiere un certificado de confianza apropiado.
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

### 6.9 Reproducción en el navegador

La portada rota hasta cinco recomendaciones. La cartelera externa solicita páginas de hasta 24 títulos por cursor. El usuario abre una ficha y, desde ella, una página de episodio. Rust selecciona la variante de calidad y conserva el grupo de audio de la lista maestra. El navegador recibe rutas locales de pistas y segmentos y carga la pista solicitada. Si el audio ya viene integrado no se ofrece una selección ficticia.

La selección de SQLite permite guardar progreso. Para sus episodios se prefiere el MP4 local si existe; solo esta opción usa `Range` sobre el archivo. El reproductor en línea depende de HLS. No es necesario ejecutar un programa de escritorio externo.

## 7. Verificación y evidencias

### 7.1 Resultados de la revisión del 14 de diciembre

| Comprobación | Resultado | Alcance |
|---|---|---|
| Unitarias de Rust | 11 de 11 | Cifrado, validación, TOTP y conservación de pistas |
| Formato y Clippy | Correctos | Formato y calidad de compilación; no equivalen a Semgrep |
| HTTPS local | 8 de 8 respuestas 200 | Certificado verificado por el cliente, HSTS y atributo Secure |
| Recorrido funcional HTTPS | 17 de 17 | Alta, TOTP, progreso, compra, cuatro roles, campos cifrados y auditoría |
| Semgrep 1.189.0 | 6 reglas de calidad y 6 de inventario | 36 archivos propios en calidad y 25 Rust en inventario |
| Recuperación | Copia de prueba abierta y validada | Base sintética independiente, integridad y comparación de datos |
| Reproducción en Firefox | Señal de audio y video | Primer episodio de K-On!, Attack on Titan, One Piece y Frieren |

En One Piece se cambió de japonés a español latino durante la reproducción. La preferencia se aplicó al abrir Frieren. Esta observación de una muestra no garantiza la disponibilidad futura de todos los títulos. La prueba de páginas HTTPS no equivale a reproducir un episodio ni a completar una compra.

### 7.2 Alcance del análisis estático y del recorrido funcional

Se ejecutó Semgrep con dos perfiles locales reproducibles. El primero revisó 25 archivos Rust, 7 Python y 4 JavaScript propios y no informó avisos de calidad en sus seis reglas. El segundo registró 80 referencias a controles: auditoría (35), roles (22), CSRF (16), Argon2 (3), AES-GCM (2) y TOTP (2). Son coincidencias de código, no defectos ni prueba de cobertura universal. El archivo `docs/evidencias/semgrep-actual.json` contiene versión, reglas, entradas y ubicaciones. Se comprobó que Git no incluye los directorios privados de la instalación.

Estos perfiles no sustituyen una revisión de seguridad del código ni acreditan ausencia de secretos. Los resultados de 53 reglas de Semgrep sobre 91 archivos, Bandit y 67 pruebas E2E corresponden a una revisión anterior. No se atribuyen a esta entrega. Falta renovar el reporte específico de seguridad.

El recorrido actual usa cuentas efímeras. El cliente se registra, configura TOTP, guarda una serie, marca el primer episodio y realiza un pedido. El administrador abre usuarios, el vendedor confirma el pago simulado y el auditor consulta el evento. Se comprueban el formato de los campos cifrados y la lectura de la dirección por el cliente. Las 17 comprobaciones positivas no incluyen todas las denegaciones de la revisión anterior.

### 7.3 Recuperación y operación

`backup` usa `VACUUM INTO`, comprueba integridad y calcula SHA-256. El ensayo de recuperación R-16 confirmó que el pedido seguía pagado y que el progreso del mismo cliente seguía en el episodio 1. La comprobación se corrigió para distinguir el pedido recién creado de los pedidos de ejemplo. Se mantuvo intacta la base habitual.

El resumen SHA-256 no cifra la copia. Un mecanismo separado cifra instantáneas con GnuPG. Se ensayó el descifrado de una base sintética y la retención de siete copias diarias y cuatro semanales. El ejercicio no acredita continuidad histórica ni réplica externa. La guía de operación describe cómo programar las copias. La configuración de Docker Compose se validó y el arranque se probó en el host; no se ejecutó la imagen Docker en este equipo.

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
| P-11 Uso aceptable y concienciación | Reducir el error humano | 5.10, 6.3, 8.1 | PR.AT |
| P-12 Gestión de cambios | Evitar regresiones y cambios no autorizados | 8.32, 8.31 | PR.PS, ID.IM |

La sección 5 vincula las políticas con los responsables de tratamiento. Se propone que Dirección revise los riesgos residuales al menos anualmente y ante cambios relevantes. La alineación con los marcos no representa una certificación.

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

La cuenta compartida entre streaming y tienda justifica tratar conjuntamente identidad, privacidad y trazabilidad. Exigir TOTP y separar los permisos de venta, administración y auditoría limita las operaciones que dependen de una sola persona. La dirección y el teléfono se protegen por campo y no se confía la determinación del precio al navegador.

El catálogo puede mostrar un episodio aun cuando su pista de audio no se encuentre disponible. Conservar el grupo de audio al seleccionar una calidad permitió reproducir obras con pistas separadas y cambiar de idioma. El resultado también muestra por qué la continuidad no puede evaluarse solo comprobando que una página responda.

La principal limitación de la demostración es la dependencia de proveedores sin disponibilidad garantizada. Para operación real, se necesita acreditar la retención y el cifrado integral de respaldos, validar derechos de distribución y actualizar las evidencias cada vez que se publique una versión.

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

Biryukov, A., Dinu, D., Khovratovich, D., & Josefsson, S. (2021). *Argon2 memory-hard function for password hashing and proof-of-work applications* (RFC 9106). RFC Editor. https://doi.org/10.17487/RFC9106

Dworkin, M. (2007). *Recommendation for block cipher modes of operation: Galois/Counter Mode (GCM) and GMAC* (NIST SP 800-38D). National Institute of Standards and Technology. https://doi.org/10.6028/NIST.SP.800-38D

International Organization for Standardization. (2022a). *Information security, cybersecurity and privacy protection — Information security management systems — Requirements* (ISO/IEC 27001:2022). https://www.iso.org/standard/27001

International Organization for Standardization. (2022b). *Information security, cybersecurity and privacy protection — Information security controls* (ISO/IEC 27002:2022). https://www.iso.org/standard/75652.html

M’Raihi, D., Machani, S., Pei, M., & Rydell, J. (2011). *TOTP: Time-based one-time password algorithm* (RFC 6238). RFC Editor. https://doi.org/10.17487/RFC6238

National Institute of Standards and Technology. (2024). *The NIST Cybersecurity Framework (CSF) 2.0* (NIST CSWP 29). https://doi.org/10.6028/NIST.CSWP.29

Nelson, A., Rekhi, S., Souppaya, M., & Scarfone, K. (2025). *Incident response recommendations and considerations for cybersecurity risk management: A CSF 2.0 community profile* (NIST SP 800-61 Rev. 3). National Institute of Standards and Technology. https://doi.org/10.6028/NIST.SP.800-61r3

OWASP Foundation. (2021a). *OWASP application security verification standard* (Versión 4.0.3). https://github.com/OWASP/ASVS/releases/tag/v4.0.3

OWASP Foundation. (2021b). *OWASP Top 10:2021*. https://owasp.org/Top10/2021/

pystardust. (s. f.). *ani-cli* (Versión 5.2.3) [Software]. GitHub. https://github.com/pystardust/ani-cli

Rescorla, E. (2018). *The Transport Layer Security (TLS) protocol version 1.3* (RFC 8446). RFC Editor. https://doi.org/10.17487/RFC8446

Roku Staff. (2024, 12 de abril). *Protecting your Roku account*. Roku. https://www.roku.com/blog/protecting-your-roku-account

Shostack, A. (2014). *Threat modeling: Designing for security*. Wiley.

Singh, J. (2026, 24 de marzo). Crunchyroll confirms data breach after hacker claims unauthorized access. *TechCrunch*. https://techcrunch.com/2026/03/24/crunchyroll-confirms-data-breach-after-hacker-claims-unauthorized-access/

video-dev. (s. f.). *hls.js* (Versión 1.7.5) [Software]. GitHub. https://github.com/video-dev/hls.js

## Anexo A. Rutas principales

| Método | Ruta | Descripción | Acceso |
|---|---|---|---|
| GET | `/` | Portada de la cartelera | Público |
| GET | `/cartelera`, `/anime` | Catálogo con filtros y paginación | Público |
| GET | `/anime/online/:id` | Ficha externa | Público |
| GET | `/anime/online/:id/episodio/:n` | Reproductor externo | Público |
| GET | `/api/catalogo`, `/api/online` | Catálogo y búsqueda | Público |
| GET | `/api/online/:id` | Episodios externos | Público |
| GET | `/api/online/:id/:ep` | HLS del episodio | Público |
| GET | `/pista/:clave/:indice` | Lista de video o audio | Público |
| GET | `/media/:clave/:indice` | Segmento multimedia | Público |
| GET | `/anime/:id` | Ficha y episodios | Público |
| GET | `/anime/:id/episodio/:n` | Reproductor | Público |
| GET | `/anime/:id/episodio/:n/stream` | HLS o MP4 local con Range | Público con límite |
| POST | `/anime/:id/progreso` | Marcar episodio visto | Cliente autenticado |
| POST | `/anime/:id/lista` | Guardar en Mi lista | Cliente autenticado |
| GET | `/mi-lista` | Lista personal | Cliente autenticado |
| GET | `/api/cartelera` | API pública JSON | Público |
| GET | `/tienda` | Catálogo de productos | Público |
| GET | `/producto/:id` | Detalle de producto | Público |
| GET/POST | `/carrito` | Carrito | Cliente autenticado |
| GET/POST | `/checkout` | Confirmar pedido | Cliente autenticado |
| GET | `/mis-pedidos` | Historial propio | Cliente autenticado |
| GET/POST | `/auth/login` | Inicio de sesión | Público |
| GET/POST | `/auth/totp` | Segundo factor | Público con sesión parcial |
| GET/POST | `/auth/registro` | Registro | Público |
| GET/POST | `/auth/cuenta` | Datos y cambio de contraseña | Autenticado |
| GET | `/admin` | Panel | Vendedor, administrador, auditor |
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
# Primera instalación, desde la raíz del repositorio en Linux
cargo build --locked
(umask 077; set -C; ./target/debug/generar-secretos > .env)
./target/debug/seed
cargo test --locked --lib
python3 scripts/verificar-demo.py
bash scripts/generar-certificado.sh
BIND_ADDR=127.0.0.1:5443 USE_TLS=true COOKIE_SECURE=true ./target/debug/aniverse
```

Abrir `https://127.0.0.1:5443/` con el certificado de desarrollo local. Para una instalación existente, preservar las claves y omitir la inicialización.

Las credenciales de demostración se generan en `instance/credenciales-demo.txt` con permisos 600. No deben incluirse en el informe, el repositorio ni capturas públicas.

## Anexo D. Correspondencia con la consigna

| Requisito | Evidencia |
|---|---|
| Hash Argon2/bcrypt | `src/security.rs`, pruebas unitarias |
| TOTP 2FA | `src/totp.rs`, rutas `/auth/totp`, E2E |
| RBAC ≥ 3 roles | Cuatro roles, `requerir_rol`, recorrido funcional y denegaciones históricas |
| Cifrado de campo sensible | AES-256-GCM en dirección, teléfono y TOTP; prueba E2E en base |
| HTTPS | TLS local; prueba aislada en §7 |
| SQL parametrizado | Parámetros de SQLx en consultas con entradas externas |
| XSS | Autoescape, CSP, sanitización |
| CSRF | Token por sesión, Origin, SameSite |
| Auditoría | Tabla `auditoria`, panel y CSV |
| Sin secretos en código | `.env`, `.gitignore`, permisos 600 |
| Semgrep/Bandit | Semgrep de calidad e inventario, §7.2. Reporte de seguridad histórico |
| STRIDE y DFD | Sección 4 y `docs/dfd-nivel-1.svg` |
| Riesgos y tratamiento | Sección 5 |
| Políticas ISO/NIST | `docs/politicas-seguridad.md` |
| Respuesta a incidentes | `docs/plan-respuesta-incidentes.md` |
| Conclusiones y APA | Secciones 10 y 12 |
| Abstract en inglés | Sección “Abstract” |

## Anexo E. Recorrido visual de la aplicación

**Figura 1.** Catálogo en línea y filtro por título. Captura de la interfaz en Firefox, con portadas de AniList.

![Búsqueda de Frieren](evidencias/catalogo.jpg)

**Figura 2.** Ficha independiente con acceso a los episodios del título seleccionado.

![Ficha de Frieren](evidencias/ficha.jpg)

**Figura 3.** Formulario de ingreso previo a la verificación del segundo factor, sin datos de cuenta.

![Acceso a AniVerse](evidencias/login.jpg)

**Figura 4.** Tienda de productos físicos. La navegación por el catálogo es pública y la compra se asocia a una cuenta.

![Página de tienda](evidencias/tienda.jpg)
