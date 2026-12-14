# Políticas de seguridad de la información

**AniVerse S.R.L.**

**Versión:** 2.0 · **Fecha:** 14 de diciembre de 2026 · **Autor:** Carlos Daniel Ochoa Molina

Propuesta académica para aprobación por Dirección. Las obligaciones y las evidencias previstas describen la operación objetivo; los resultados comprobados están en el apartado 7 del informe.

**Marcos de referencia:** ISO/IEC 27001:2022, ISO/IEC 27002:2022 y NIST Cybersecurity Framework 2.0.

---

## 1. Propósito y alcance

Estas políticas establecen las reglas, responsabilidades y evidencias para proteger la información de AniVerse S.R.L. Aplican a:

- La aplicación web de cartelera y tienda, su código, configuración y base de datos.
- Todo el personal, colaboradores y proveedores que accedan a datos o sistemas.
- Los ambientes de desarrollo, prueba, demostración y producción.
- Los datos de clientes, pedidos, credenciales, secretos, registros de auditoría y respaldos.

**Principios.** Mínimo privilegio, defensa en profundidad, privacidad desde el diseño, trazabilidad, separación de funciones, gestión de riesgos y mejora continua.

**Cumplimiento.** El incumplimiento puede dar lugar a medidas disciplinarias, revocación de accesos y acciones legales, según la normativa aplicable y los contratos vigentes.

---

## 2. Gobierno y roles (P-01)

**Objetivo.** Asignar responsabilidades claras y mantener un sistema de gestión de seguridad proporcional al tamaño de la empresa.

**Declaraciones.**

1. La Dirección aprueba las políticas, los riesgos aceptados y los recursos de seguridad.
2. El Responsable de Seguridad mantiene el inventario de activos, el registro de riesgos y el plan de mejora.
3. El Responsable de Operaciones administra accesos, respaldos, certificados y secretos.
4. El Responsable de Desarrollo aplica el ciclo de desarrollo seguro y revisa cambios.
5. Todo el personal reporta incidentes y sospechas al canal definido.
6. Las responsabilidades se revisan al menos una vez al año y cuando cambie la estructura.

**Evidencia.** Acta de aprobación, matriz RACI, registro de riesgos, plan anual, revisión por la dirección.

**ISO/IEC 27001:2022.** 5.1, 5.2, 5.3, 5.4, 5.36, 9.3.
**NIST CSF 2.0.** GV.RR, GV.OC, GV.PO, ID.IM.

---

## 3. Control de acceso (P-02)

**Objetivo.** Garantizar que solo las personas y procesos autorizados accedan a los recursos, con el mínimo privilegio necesario.

**Declaraciones.**

1. Los roles son `cliente`, `vendedor`, `administrador` y `auditor`.
2. La autorización se valida en el servidor en cada solicitud; nunca se confía en campos ocultos ni en la interfaz.
3. El administrador crea, modifica, desactiva y desbloquea cuentas; el vendedor no gestiona usuarios; el auditor solo consulta.
4. Las cuentas se desactivan el mismo día en que termina la relación laboral o el contrato.
5. Los accesos se revisan trimestralmente y después de un cambio de rol.
6. Las sesiones expiran por inactividad y se invalidan al cambiar la contraseña o desactivar la cuenta.
7. Las cuentas administrativas requieren segundo factor.
8. Los intentos fallidos se limitan y se bloquean temporalmente.

**Evidencia.** Matriz de roles, altas y bajas, revisión de accesos, registros de auditoría, pruebas E2E de denegación.

**ISO/IEC 27001:2022.** 5.15, 5.16, 5.18, 8.2, 8.3, 8.5.
**NIST CSF 2.0.** PR.AA-01 a PR.AA-05, GV.RR.

---

## 4. Contraseñas y autenticación multifactor (P-03)

**Objetivo.** Proteger las credenciales y reducir el riesgo de acceso no autorizado.

**Declaraciones.**

1. Las contraseñas se almacenan con Argon2id, sal aleatoria y parámetros de costo revisados.
2. Se exige una longitud mínima de 12 caracteres, variedad y rechazo de contraseñas comunes o basadas en datos del usuario.
3. Las contraseñas nunca se muestran, registran ni envían por canales inseguros.
4. El segundo factor TOTP es obligatorio para las cuatro clases de cuenta, incluidos los clientes. La exploración pública no exige una cuenta.
5. Los secretos TOTP se cifran con AES-256-GCM y se protegen contra reutilización de códigos.
6. Los códigos de recuperación, si se implementan, se almacenan con hash y se usan una sola vez.
7. El cambio de contraseña invalida las sesiones anteriores.
8. Los mensajes de error de autenticación son genéricos.

**Evidencia.** Configuración de Argon2id, pruebas de política, enrolamiento TOTP, registros de bloqueo, revisión de parámetros.

**ISO/IEC 27001:2022.** 5.17, 8.5.
**NIST CSF 2.0.** PR.AA-01, PR.AA-03, PR.AA-05.

---

## 5. Criptografía y gestión de claves (P-04)

**Objetivo.** Proteger la confidencialidad, integridad y autenticidad de los datos en tránsito y en reposo.

**Declaraciones.**

1. Todo el tráfico público usa HTTPS con TLS 1.2 o superior; se prefiere TLS 1.3.
2. Los campos sensibles se cifran con AES-256-GCM y datos asociados que ligan el cifrado a su campo y versión.
3. Las claves se generan con un generador criptográficamente seguro y se almacenan fuera de la base de datos y del repositorio.
4. Las claves se rotan al menos cada 12 meses, ante una sospecha de compromiso o ante un cambio de personal con acceso.
5. No se inventan algoritmos ni se usa criptografía casera.
6. Los hashes de contraseñas usan Argon2id; no se usan MD5, SHA-1 ni SHA-256 simples para contraseñas.
7. Los certificados y claves privadas se protegen con permisos restringidos.

**Evidencia.** Configuración TLS, inventario de claves, registro de rotación, pruebas de cifrado y descifrado, revisión de dependencias.

**ISO/IEC 27001:2022.** 8.24, 8.5, 5.17.
**NIST CSF 2.0.** PR.DS-01, PR.DS-02, PR.DS-10.

---

## 6. Desarrollo seguro y gestión de cambios (P-05 y P-12)

**Objetivo.** Incorporar seguridad en el ciclo de vida y evitar regresiones o cambios no autorizados.

**Declaraciones.**

1. Todo cambio pasa por revisión de código y pruebas automatizadas.
2. Se aplican consultas parametrizadas, escape de salida y validación de entrada.
3. No se incluyen secretos en el código; se usan variables de entorno y `.gitignore`.
4. Las dependencias se fijan con versiones y se revisan ante vulnerabilidades conocidas.
5. Antes de desplegar se ejecutan `cargo fmt`, `cargo clippy`, `cargo test`, Semgrep y Bandit.
6. Los hallazgos críticos o altos bloquean el despliegue hasta su corrección o aceptación formal.
7. Los cambios de emergencia se documentan y se revisan después del incidente.
8. El entorno de producción no usa datos reales en pruebas.

**Evidencia.** Historial de cambios, revisión de pares, resultados de CI, registro de excepciones, inventario de dependencias.

**ISO/IEC 27001:2022.** 8.25, 8.26, 8.28, 8.31, 8.32, 8.33.
**NIST CSF 2.0.** ID.RA, PR.PS-01, PR.PS-02, PR.PS-04.

---

## 7. Registro, monitoreo y auditoría (P-06)

**Objetivo.** Detectar actividades anómalas, conservar evidencia y permitir la investigación.

**Declaraciones.**

1. Se registran autenticaciones, cambios de contraseña, acciones administrativas, transiciones de pedido, accesos denegados y rechazos CSRF.
2. Cada registro incluye fecha UTC, actor, correo, acción, resultado, entidad, identificador, IP, agente de usuario y detalle.
3. Los registros no contienen contraseñas, secretos TOTP, tokens de sesión ni datos completos de tarjetas.
4. La auditoría se conserva al menos 12 meses o según la normativa aplicable.
5. El acceso a la auditoría está restringido a administradores y auditores; el auditor no modifica.
6. La exportación CSV neutraliza fórmulas y se transfiere por un canal seguro.
7. Los relojes se sincronizan y las marcas de tiempo son consistentes.
8. Las alertas se revisan al menos semanalmente.

**Evidencia.** Tabla `auditoria`, consultas de revisión, exportaciones, configuración de reloj, registros de revisión.

**ISO/IEC 27001:2022.** 8.15, 8.16, 8.17.
**NIST CSF 2.0.** DE.AE, DE.CM, PR.PS.

---

## 8. Protección de datos personales (P-07)

**Objetivo.** Cumplir los principios de minimización, finalidad, retención y seguridad.

**Declaraciones.**

1. Solo se recogen los datos necesarios: nombre, correo, teléfono, dirección y datos del pedido.
2. La dirección y el teléfono se cifran en reposo.
3. Los datos no se usan para fines distintos sin consentimiento o base legal.
4. Los pedidos se conservan el tiempo necesario para obligaciones contables y legales; luego se eliminan o anonimizan.
5. Los derechos de acceso, rectificación y eliminación se atienden por el canal definido.
6. Los respaldos se protegen con los mismos estándares que la base principal.
7. No se comparten datos con terceros salvo obligación legal o proveedor autorizado.

**Evidencia.** Inventario de datos, aviso de privacidad, solicitudes atendidas, política de retención, pruebas de cifrado.

**ISO/IEC 27001:2022.** 5.12, 5.13, 5.14, 5.34, 8.10, 8.11, 8.12.
**NIST CSF 2.0.** PR.DS, GV.OC.

---

## 9. Respaldo y recuperación (P-08)

**Objetivo.** Asegurar la disponibilidad y la recuperación oportuna de la información.

**Declaraciones.**

1. La base se respalda a diario y antes de cambios mayores.
2. Se conservan al menos 7 copias diarias y 4 semanales, en ubicaciones separadas.
3. Los respaldos se cifran y se protegen con permisos restringidos.
4. Se prueba una restauración al menos trimestralmente y se registra el resultado.
5. El objetivo de punto de recuperación (RPO) es ≤ 24 horas y el de tiempo de recuperación (RTO) ≤ 8 horas para la demostración.
6. Los respaldos fallidos se investigan y se reintentan.
7. Se documenta el procedimiento de restauración y se mantiene actualizado.

**Aplicación en la demo.** `backup` genera una copia consistente con `VACUUM INTO`, verificación de integridad y resumen SHA-256. Como opción independiente, `scripts/respaldo-cifrado.py` cifra una instantánea mediante GnuPG y conserva hasta siete puntos diarios y cuatro semanales. Se comprobó la recuperación con datos sintéticos. Operaciones debe configurar el horario, custodiar las claves por separado, monitorizar los resultados y replicar a otra ubicación. La periodicidad real no se acredita con una ejecución aislada. Las copias de SQLite no incluyen archivos multimedia.

**Evidencia.** Registro de respaldos, pruebas de restauración, `scripts/restaurar.sh`, métricas RPO/RTO.

**ISO/IEC 27001:2022.** 8.13, 8.14.
**NIST CSF 2.0.** PR.DS-11, RC.RP.

---

## 10. Terceros y proveedores (P-09)

**Objetivo.** Gestionar el riesgo de dependencias externas, especialmente la fuente de video.

**Declaraciones.**

1. Todo proveedor se evalúa antes de contratar por seguridad, privacidad, disponibilidad y cumplimiento.
2. Los contratos incluyen confidencialidad, notificación de incidentes y niveles de servicio.
3. Contenido revisa autorización y disponibilidad del catálogo Miruro y de las CDN multimedia antes de publicar una obra. El servidor consulta metadatos, conserva temporalmente fichas y listas y transmite fragmentos sin archivarlos. No se remiten pedidos ni credenciales de AniVerse.
4. Las imágenes externas de AniList se solicitan desde el navegador. Informar de esa conexión y limitar los datos de referencia. Ante una interrupción, mantener la selección local y solo ofrecer reproducción independiente donde exista un MP4 autorizado. El cliente ani-cli puede compartir proveedor y no constituye redundancia.
5. Los accesos de proveedores son temporales, mínimos y auditados.
6. Operaciones revisa disponibilidad mensual y cambios de dominios, condiciones o formatos al detectarlos. Seguridad revisa anualmente a los proveedores críticos. En esta demostración no se presuponen contratos ni acuerdos de disponibilidad.

**Evidencia.** Inventario de proveedores, contratos, evaluación, registro de revisiones, plan de contingencia.

**ISO/IEC 27001:2022.** 5.19, 5.20, 5.21, 5.22, 5.23, 8.30.
**NIST CSF 2.0.** GV.SC-01 a GV.SC-10.

---

## 11. Respuesta a incidentes (P-10)

**Objetivo.** Detectar, contener, erradicar, recuperar y aprender de los incidentes.

**Declaraciones.**

1. Todo incidente se reporta al Responsable de Seguridad por el canal definido.
2. Se aplica el plan `docs/plan-respuesta-incidentes.md`, basado en NIST SP 800-61r3.
3. Se clasifica la severidad y se activa el equipo según el nivel.
4. Se preserva la evidencia antes de reiniciar o borrar sistemas.
5. Se notifica a la dirección y, cuando corresponda, a autoridades y afectados.
6. Se revisa el incidente sin culpa y se actualizan controles y políticas.
7. Se realizan simulacros al menos una vez al año.

**Evidencia.** Registro de incidentes, cronología, decisiones, notificaciones, informe posterior, acciones correctivas.

**ISO/IEC 27001:2022.** 5.24, 5.25, 5.26, 5.27, 5.28, 8.16.
**NIST CSF 2.0.** RS.MA, RS.CO, RS.AN, RS.MI, RC.RP, RC.CO.

---

## 12. Uso aceptable y concienciación (P-11)

**Objetivo.** Reducir el riesgo humano y asegurar el uso adecuado de los recursos.

**Declaraciones.**

1. Los recursos se usan solo para fines laborales o académicos autorizados.
2. No se instala software no autorizado ni se desactivan controles de seguridad.
3. No se comparten credenciales ni se reutilizan contraseñas.
4. Se reportan correos sospechosos, incidentes y pérdidas de dispositivos.
5. Se prohíbe el acceso a contenido ilegal o que vulnere derechos de autor.
6. Todo el personal recibe formación al ingresar y al menos una vez al año.
7. Se realizan campañas de simulación de phishing con fines educativos.

**Evidencia.** Registro de formación, políticas firmadas, resultados de simulaciones, reportes de incidentes.

**ISO/IEC 27001:2022.** A.5.10, A.6.3, A.8.1.
**NIST CSF 2.0.** PR.AT, GV.RR.

---

## 13. Gestión de excepciones y revisión

1. Toda excepción se solicita por escrito, con justificación, riesgo, duración y control compensatorio.
2. La aprueba la Dirección con opinión del Responsable de Seguridad.
3. Las excepciones se revisan al menos cada 6 meses y se cierran al eliminar la causa.
4. Las políticas se revisan anualmente o cuando cambie el contexto, la tecnología o el riesgo.
5. Las métricas incluyen: incidentes por severidad, tiempo de respuesta, accesos denegados, hallazgos corregidos, pruebas de restauración y cumplimiento de formación.

---

## 14. Matriz de correspondencia resumida

| Política | ISO/IEC 27001:2022 | NIST CSF 2.0 | Evidencia principal |
|---|---|---|---|
| P-01 Gobierno | 5.1–5.4, 9.3 | GV | Actas y matriz RACI |
| P-02 Acceso | 5.15, 5.18, 8.2, 8.3 | PR.AA | RBAC y revisiones |
| P-03 Credenciales | 5.17, 8.5 | PR.AA | Argon2id y TOTP |
| P-04 Criptografía | 8.24, 8.5 | PR.DS | TLS, AES-GCM, rotación |
| P-05 Desarrollo | 8.25–8.28, 8.31–8.33 | ID.RA, PR.PS | CI y análisis estático |
| P-06 Monitoreo | 8.15–8.17 | DE | Auditoría y alertas |
| P-07 Datos | 5.12–5.14, 8.10–8.12 | PR.DS | Cifrado y retención |
| P-08 Respaldo | 8.13, 8.14 | PR.DS, RC.RP | Backups y restauración |
| P-09 Terceros | 5.19–5.23, 8.30 | GV.SC | Inventario y contratos |
| P-10 Incidentes | 5.24–5.28, 8.16 | RS, RC | Plan y registro |
| P-11 Uso aceptable | 5.10, 6.3, 8.1 | PR.AT | Formación |
| P-12 Cambios | 8.31–8.32 | PR.PS | Revisión y pruebas |

---

## 15. Aprobación

| Nombre | Cargo | Firma | Fecha |
|---|---|---|---|
|  | Dirección |  |  |
|  | Responsable de Seguridad |  |  |
|  | Responsable de Operaciones |  |  |

*Documento de demostración académica. Las firmas se completan al formalizar la política en la organización.*
