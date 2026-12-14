# AniVerse — Revisión de cumplimiento de IS3012

> **Registro previo a la actualización 2.0.** Los desajustes aquí descritos corresponden al estado inicial de la revisión. Para consultar el estado posterior, véanse el [informe](informe-tecnico.md), las [evidencias](evidencias/README.md) y el [guion individual](demostracion.md).

**Corte:** 14 de diciembre de 2026 · **Guía:** UPB, II-2026 · **Entrega:** 16/12, 23:59, Turnitin · **Demostración:** 17/12.

**Dictamen:** el caso es admisible y la aplicación local presenta los mecanismos principales. La entrega todavía no está cerrada: el código publicado, el informe, el DFD y las evidencias corresponden a versiones distintas. Esta revisión distingue entre implementación observada, pruebas ejecutadas ahora y resultados históricos. No es una certificación ni una calificación.

## 1. Caso de estudio propuesto

**Título sugerido:** Seguridad de una plataforma de streaming de series y películas con comercio electrónico: el caso AniVerse.

> AniVerse S.R.L. es una organización ficticia que ofrece series y películas bajo demanda. En su primera etapa se especializa en anime y complementa el servicio con una tienda de productos físicos. Una misma cuenta vincula preferencias de visualización, progreso, pedidos y datos de entrega. La empresa necesita proteger esos datos, limitar las funciones del personal y mantener disponible el servicio cuando intervienen proveedores externos. La demostración cubre catálogo, reproducción, cuentas, pedidos y administración; no procesa pagos reales.

La consigna permite una organización **realista**. No hace falta implementar otro catálogo ni atribuir a AniVerse la infraestructura o los incidentes de otra empresa. La aprobación del caso por el docente es una comprobación administrativa independiente.

| Antecedente | Qué está documentado | Aplicación a AniVerse |
|---|---|---|
| Roku (2024) | La empresa notificó dos incidentes de acceso a cuentas con credenciales procedentes de otros servicios. En algunos casos hubo compras no autorizadas. | Una cuenta puede dar acceso a servicios audiovisuales y compras. Vincular R-01 con P-02, P-03 y el plan §7.1. |
| Crunchyroll (Singh, 2026) | La compañía comunicó un incidente asociado a un tercero que afectó datos de tickets de soporte. La cifra difundida de 6,8 millones no fue verificada independientemente por la publicación. | Justifica revisar qué datos recibe cada proveedor y qué responsabilidades se asignan. No equivale a una filtración de películas ni demuestra que un proveedor de AniVerse reciba los pedidos. |

## 2. Aplicación y calidad del código (20 + 5 puntos)

| Requisito | Dictamen y evidencia | Para cerrar |
|---|---|---|
| Argon2 o bcrypt + TOTP | Implementado. `src/security.rs:22–53`, `src/totp.rs`, `src/routes/auth.rs:337–346,439–521,566–652,781–803`. El alta de cliente también conduce al enrolamiento. Pruebas unitarias de TOTP correctas. | Unificar README §1 y política P-03: presentan el segundo factor para clientes como opcional, a diferencia del flujo actual. Demostrar el proceso completo. |
| Tres roles o más y mínimo privilegio en servidor | Implementado. `src/constants.rs:1` define cliente, vendedor, administrador y auditor. `src/security.rs:415` y los manejadores de `src/routes/admin.rs` y `src/routes/anime.rs` verifican roles. | Rectificar informe §6.2: el auditor entra al panel `/admin`; `/admin/usuarios` es exclusivo del administrador. Separar esa ruta de `/admin/auditoria`. |
| Cifrado de al menos un campo | Implementado. AES-256-GCM en `src/crypto.rs`; dirección y teléfono en `src/routes/shop.rs:414–415,461–462`; secreto TOTP en `src/routes/auth.rs:568`. Pruebas de ida y vuelta y asociación al campo correctas. | Mostrar evidencia con datos ficticios. El cifrado de campos no equivale al cifrado integral del archivo SQLite. |
| HTTPS | Comprobado en instancia temporal, no en la sesión habitual por HTTP. `src/main.rs:94,106,299–304` y `scripts/generar-certificado.sh`. | Hacer la demostración por **HTTPS**, con certificado de confianza para el entorno y `COOKIE_SECURE=true`. No presentar una captura de HTTP como prueba de TLS. |
| Consultas parametrizadas, salida codificada y CSRF | Se observaron parámetros SQLx y `.bind()` en las consultas revisadas, autoescape HTML de MiniJinja, `textContent` para resultados dinámicos y `validar_csrf` (`src/security.rs:246`) en acciones de formularios. | Conservar evidencia funcional de la versión entregada. La revisión por muestreo no acredita automáticamente cada ruta. |
| Bitácora | Implementación observada: contraseña rechazada, TOTP fallido e inicio correcto en `src/routes/auth.rs:298–315,463–475,513–524`; administración en `src/routes/admin.rs` y `src/routes/anime.rs`. | Presentar los tres tipos de evento en el panel con datos de demostración. |
| Gestión de secretos | Diseño coherente: configuración externa, generación aleatoria, `.gitignore` para `.env`, certificados, instancia y respaldos. El listado de archivos registrados no incluye esas rutas privadas. | No se certifica la ausencia absoluta de claves en el contenido e historial del repositorio. Confirmarla sobre el paquete definitivo. |
| Semgrep o Bandit | Hay informes en `docs/evidencias/`. Semgrep: 53 reglas, 91 archivos, cero hallazgos reportados. Bandit: sin incidencias reportadas en los scripts analizados. Son anteriores a la versión actual. | Aportar reporte de la revisión final con fecha, alcance, versión del código y justificación de excepciones. Una exclusión justificada no es una corrección. Bandit por sí solo no cubre el backend Rust. |

## 3. Informe, modelado y riesgos (10 puntos)

**Presente:** descripción del caso, 13 activos con clasificación de confidencialidad, integridad, disponibilidad y propietario; DFD; las seis categorías STRIDE; 19 amenazas y 19 riesgos con tratamiento y puntuación residual. La comprobación de las 19 coordenadas de la matriz frente al registro no encontró discrepancias de probabilidad o impacto.

**Correcciones necesarias en `informe-tecnico.md` y `dfd-nivel-1.svg`:**

1. Los flujos F9/F10 y §§3.2–3.3, 6.9 y 7.4 conservan el modelo anterior de AnimeHeaven y MP4 con `Range`. Representar navegador ↔ AniVerse, servidor ↔ catálogo Miruro, servidor ↔ CDN de medios, navegador → AniList para imágenes, cachés temporales y SQLite. El navegador recibe manifiestos, pistas de audio/video y segmentos a través de AniVerse. Separar el MP4 local opcional, que sí usa `Range`. Incluir `/api/catalogo`, `/api/online`, `/anime/online`, `/pista` y `/media` en el anexo de rutas.
2. `AM-16` describe carga de SQLite; `R-16` describe pérdida o corrupción. `AM-17` describe autorización administrativa; `R-17` describe caída de una fuente. Mantener identificadores estables y añadir las entradas que faltan o reasignar las referencias por significado. Revisar también las referencias al riesgo en §6. Un emparejamiento por número no basta.
3. Para la versión actual, distinguir indisponibilidad del proveedor, privacidad de las solicitudes de imágenes a terceros y continuidad del reproductor. No considerar al cliente de terminal una fuente independiente si depende del mismo proveedor. Documentar qué títulos tienen alternativa local y cuáles no.
4. Separar hechos y estimaciones: justificar los niveles residuales y adjuntar evidencia si se afirma que una restauración fue probada. Registrar el responsable de cada tratamiento como mejora de trazabilidad.

## 4. Políticas y respuesta a incidentes (10 puntos)

`politicas-seguridad.md` reúne 12 políticas. Están las cinco mínimas: acceso P-02, contraseñas P-03, respaldo P-08, incidentes P-10 y uso aceptable P-11. La matriz §14 incluye ISO/IEC 27001:2022 y NIST CSF 2.0. `plan-respuesta-incidentes.md` incluye responsables, severidad, fases, siete escenarios, comunicación, custodia de evidencias y cierre. El simulacro §12 es un escenario propuesto, no el acta de un ejercicio ejecutado.

| Riesgo del registro | Política | ISO/IEC 27001:2022, Anexo A | NIST CSF 2.0 | Evidencia o estado |
|---|---|---|---|---|
| R-01, R-02 | P-02 y P-03 | 5.15, 5.17, 8.5 | PR.AA | Roles, Argon2id y TOTP |
| R-10 | P-04 y P-07 | 5.34, 8.24 | PR.DS | Cifrado de campos; plan §7.2 |
| R-16 | P-08 | 8.13 | PR.DS, RC.RP | Copia SQLite, permisos y verificación; plan §7.6 |
| R-17 | P-09 y P-10 | 5.19, 5.22, 5.24–5.28 | GV.SC, RS, RC | Actualizar plan §7.5 a catálogo, CDN, audio y video |
| R-01, R-11 | P-11 | **5.10**, 6.3 | PR.AT | Incluir específicamente uso aceptable y concienciación en la matriz |

P-08 exige copias cifradas, retención diaria/semanal y restauraciones periódicas. `src/bin/backup.rs` realiza una copia consistente, comprueba integridad, calcula SHA-256 y restringe permisos. SHA-256 no cifra el archivo. Si el cifrado integral, la planificación y la retención se gestionan fuera de la aplicación, acreditarlo; de lo contrario, presentarlos como objetivos operativos. Las firmas de la empresa son ilustrativas, no una aprobación efectiva del docente.

## 5. Entrega y demostración (5 puntos)

- **GitHub:** `HEAD` y `refs/heads/main` remoto apuntaban a `870911d` (Nakama Store). En el corte había 66 archivos con diferencias y 8 sin registrar, entre ellos `templates/anime/online.html`, los scripts del catálogo, inicio y reproductor, hls.js y su licencia. El docente no obtendría la aplicación observada al descargar ese commit. Preparar una versión identificable y comprobar su ejecución desde una copia limpia.
- **README:** explica dependencias, arranque, datos de demostración y TLS. Actualizar las cifras de §6 y distinguir catálogo externo de selección local. Docker no es requisito de la guía.
- **Portada:** corregir **IS3013 → IS3012** en README, informe y `scripts/generar-informe-html.py`; incluir UPB, II-2026, docente, nombres de 2 o 3 integrantes y enlace de entrega. Después regenerar ambos HTML. Revisar en el archivo de Turnitin que el SVG y las tablas se vean completos.
- **Estructura:** hay conclusiones, bibliografía y abstract en inglés. Actualizar también el resumen inglés. Añadir citas autor-año y corregir las entradas RFC: 9106 es de Biryukov et al.; 6238, de M'Raihi et al.; 8446, de Rescorla. Las etiquetas «Argon2», «TOTP» y «TLS» no son autores. En la bibliografía desarrollar los autores según APA 7.
- **Hitos:** la aprobación del caso (04/12), las entregas de avance (09–11/12 y 14/12), los integrantes y su preparación individual no pueden inferirse de que existan archivos. Confirmar con el grupo y el docente.

## 6. Evidencia de esta revisión

- `cargo test --locked --lib`: **11 correctas, 0 fallidas**. Cubren cifrado, validaciones, TOTP y manejo de listas multimedia. No sustituyen una prueba integral.
- Instancia aislada del binario local, base de demostración y certificado temporal para `127.0.0.1:19791`. Cliente con validación explícita del certificado, `USE_TLS=true`, `COOKIE_SECURE=true`. Se observaron respuestas **200**, HSTS y cookie `Secure` en `/`, `/cartelera`, `/cartelera?local=1`, `/anime/1`, `/anime/1/episodio/1`, `/tienda`, `/auth/login` y `/auth/registro`. Se cerró la instancia temporal. Es una prueba de páginas y transporte, no de autenticación completa ni de reproducción sobre TLS.
- **Histórico:** `docs/evidencias/` informa 8 unitarias, 67/67 E2E y una respuesta MP4 206. No se repitieron E2E, Semgrep ni Bandit en esta revisión. No atribuir esos resultados al código final sin evidencia actualizada.

**Orden sugerido de cierre:** 14/12, corregir correspondencias y políticas; 15/12, consolidar código, evidencias y documentación; 16/12, confirmar versión publicada, revisar archivo y entregar antes de las 23:59; 17/12, demostrar HTTPS, alta y TOTP, diferencias entre roles, pedido con campos cifrados, auditoría y reproducción. Cada integrante debería poder explicar el recorrido de un dato desde la interfaz hasta SQLite.

### Referencias para contextualizar el caso

Roku Staff. (2024, 12 de abril). *Protecting your Roku account*. Roku. https://www.roku.com/blog/protecting-your-roku-account

Singh, J. (2026, 24 de marzo). *Crunchyroll confirms data breach after hacker claims unauthorized access*. TechCrunch. https://techcrunch.com/2026/03/24/crunchyroll-confirms-data-breach-after-hacker-claims-unauthorized-access/
