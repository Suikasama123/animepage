# Plan de respuesta a incidentes de seguridad

**AniVerse S.R.L.**

**Versión:** 2.0 · **Fecha:** 14 de diciembre de 2026 · **Autor:** Carlos Daniel Ochoa Molina

Plan propuesto para aprobación por Dirección. Las responsabilidades corresponden a funciones de la organización simulada y no a integrantes del equipo académico.

**Referencia:** NIST SP 800-61r3 · ISO/IEC 27001:2022 (5.24–5.28, 8.16) · NIST CSF 2.0 (RS, RC)

---

## 1. Propósito

Definir cómo AniVerse S.R.L. detecta, analiza, contiene, erradica y recupera incidentes de seguridad, y cómo aprende de ellos. El plan busca reducir el tiempo de exposición, preservar la evidencia, cumplir las obligaciones de notificación y mantener la confianza de los clientes.

## 2. Alcance

Incluye la aplicación web, la base de datos, los secretos, los respaldos, las cuentas, el panel administrativo, el proxy de video, la infraestructura de demostración y los proveedores externos. Aplica a todo el personal y a los colaboradores que tengan acceso.

## 3. Definiciones

- **Evento:** suceso observable sin impacto confirmado.
- **Incidente:** evento que afecta o puede afectar la confidencialidad, integridad o disponibilidad.
- **Incidente de seguridad de la información:** acceso no autorizado, alteración, pérdida, exposición o interrupción.
- **Evidencia:** registros, capturas, archivos, configuraciones y notas con cadena de custodia.

## 4. Roles y responsabilidades

| Rol | Responsabilidad | Suplente |
|---|---|---|
| Coordinador de incidentes | Activa el plan, dirige, decide y comunica | Responsable de Seguridad |
| Analista técnico | Investiga, correlaciona logs, reproduce y contiene | Desarrollador senior |
| Responsable de operaciones | Aplica cambios, restaura, rota claves y verifica | Administrador de sistemas |
| Responsable de negocio | Evalúa impacto, clientes y continuidad | Dirección |
| Asesor legal | Evalúa notificaciones y obligaciones | Asesor externo |
| Comunicaciones | Prepara mensajes internos y externos | Responsable de negocio |

**Canal seguro.** Correo cifrado y llamada telefónica para temas sensibles. No se usan canales públicos ni grupos abiertos para discutir detalles del incidente.

## 5. Clasificación de severidad

| Nivel | Criterios | Primera respuesta | Actualización | Escalamiento |
|---|---|---|---|---|
| S1 Crítico | Exposición masiva de datos, administrador comprometido, ransomware, caída total | ≤ 15 min | Cada 30 min | Dirección y legal de inmediato |
| S2 Alto | Acceso no autorizado confirmado, pedidos o precios alterados, secreto expuesto | ≤ 1 hora | Cada 2 horas | Dirección |
| S3 Medio | Fuerza bruta sostenida, XSS/CSRF contenido, error de configuración | ≤ 4 horas | Diaria | Responsable de Seguridad |
| S4 Bajo | Evento sospechoso, intento fallido aislado, duda de configuración | ≤ 1 día hábil | Según avance | Analista |

La severidad puede subir si hay datos personales, clientes afectados, impacto reputacional o riesgo legal.

## 6. Fases del plan

### 6.1 Preparación

- Mantener inventario de activos, contactos, diagramas y runbooks.
- Verificar respaldos y restauración al menos trimestralmente.
- Revisar roles, accesos y claves.
- Capacitar al equipo y realizar un simulacro anual.
- Disponer de plantillas de registro, comunicación y cadena de custodia.
- Monitorizar auditoría, errores 5xx, fallos de login y uso anómalo del proxy.

### 6.2 Detección y análisis

**Fuentes.** Tabla `auditoria`, logs de `tracing`, métricas del proceso, reportes de usuarios, alertas de proveedores y revisiones de configuración.

**Pasos.**

1. Registrar el evento con fecha, fuente y descripción.
2. Confirmar si es un incidente y asignar severidad.
3. Abrir un identificador `INC-AAAA-MMDD-NN`.
4. Preservar evidencia antes de modificar el sistema.
5. Determinar alcance: cuentas, pedidos, datos, hosts, ventanas de tiempo.
6. Correlacionar IP, agente de usuario, acciones y errores.
7. Documentar hipótesis y decisiones.

**Indicadores útiles.**

- Aumento anómalo de `login_fallido` o `acceso_denegado`.
- Inicios de sesión desde IP o agente desconocidos.
- Cambios de rol, contraseña o TOTP fuera de horario.
- Pedidos con totales inconsistentes o stock negativo.
- Errores 502/504 repetidos en el proxy.
- Solicitudes con `Range` masivas desde una sola IP.
- Alteraciones inesperadas en la tabla de auditoría.

### 6.3 Contención, erradicación y recuperación

**Contención inmediata.**

- Revocar sesiones y desactivar la cuenta comprometida.
- Rotar `SECRET_KEY`, `DATA_ENC_KEY` y `TOTP_ENC_KEY` si hay sospecha de exposición.
- Bloquear la IP o el rango en el proxy o firewall.
- Pausar el proxy de video si se usa como vector.
- Aislar la base o el host si hay compromiso del sistema.
- Conservar copia forense antes de limpiar.

**Erradicación.**

- Identificar y corregir la causa raíz (vulnerabilidad, configuración, credencial, dependencia).
- Eliminar cuentas, tokens o archivos maliciosos.
- Actualizar dependencias y aplicar el parche.
- Verificar que no queden mecanismos de persistencia.

**Recuperación.**

- Restaurar desde un respaldo verificado o reconstruir el servicio.
- Validar integridad de la base y de los datos cifrados.
- Probar login, RBAC, CSRF, carrito, pedidos y reproducción.
- Reabrir el servicio de forma controlada y monitorizar.
- Confirmar con negocio que la operación es aceptable.

### 6.4 Actividad posterior

- Reunión sin culpa en un plazo de 5 días hábiles.
- Cronología, causa raíz, impacto, decisiones y costo.
- Acciones correctivas con responsable y fecha.
- Actualización de políticas, controles, pruebas y formación.
- Métricas: tiempo de detección, tiempo de contención, tiempo de recuperación, clientes afectados, acciones cerradas.
- Comunicación final a la dirección.

## 7. Playbooks

### 7.1 Credenciales comprometidas o relleno de credenciales

1. Detectar picos de fallos o accesos desde IP inusual.
2. Bloquear la IP y activar bloqueo temporal.
3. Revocar sesiones de las cuentas afectadas.
4. Forzar cambio de contraseña y revisar TOTP.
5. Notificar al usuario sin revelar detalles de otros.
6. Revisar si hubo cambios o pedidos fraudulentos.
7. Añadir reglas de detección y concienciación.

### 7.2 Fuga de datos personales o de pedidos

1. Confirmar el alcance y los campos expuestos.
2. Contener el acceso y preservar evidencia.
3. Evaluar obligaciones de notificación con legal.
4. Notificar a afectados y autoridades cuando corresponda.
5. Rotar claves si el cifrado pudo verse comprometido.
6. Revisar controles de acceso y cifrado.
7. Documentar el incidente y las medidas.

### 7.3 Alteración de precios, pedidos o catálogo

1. Identificar las filas y ventanas de tiempo afectadas.
2. Comparar con auditoría y respaldos.
3. Revertir los cambios con aprobación de negocio.
4. Revisar permisos y validaciones del panel.
5. Verificar que no exista acceso persistente.
6. Reforzar RBAC y pruebas de integridad.

### 7.4 XSS o CSRF confirmado

1. Retirar temporalmente el contenido o la ruta afectada.
2. Identificar el punto de entrada y el alcance.
3. Corregir el escape, la validación o la CSP.
4. Invalidar sesiones si hubo robo de cookies.
5. Revisar otros formularios y plantillas.
6. Añadir pruebas de regresión.

### 7.5 Interrupción de catálogo, imágenes o reproducción (R-15, R-17, R-22)

1. Operaciones registra hora, alcance, título y síntoma. Distinguir búsquedas de Miruro, portadas de AniList y listas, pistas o segmentos de la CDN. No adjuntar URLs temporales ni datos de cuenta.
2. Si el fallo afecta solo a un tercero, conservar tienda, biblioteca y cuentas disponibles. Si hay indicios de exposición de datos, involucrar a Seguridad y aplicar el apartado 7.2.
3. Informar qué función está afectada. Ofrecer la selección local; el video independiente requiere un MP4 autorizado. El cliente de terminal no garantiza otro proveedor.
4. Contactar al proveedor correspondiente y registrar la respuesta. Contenido valida la autorización antes de reanudar la distribución.
5. Verificar búsqueda, imagen, inicio y avance del episodio con audio integrado y separado. Registrar tiempo de recuperación y comunicar el cierre.

### 7.6 Pérdida o corrupción de la base

1. Detener escrituras y preservar el archivo dañado.
2. Identificar el último respaldo íntegro.
3. Restaurar en un entorno de prueba y validar.
4. Restaurar en producción con aprobación.
5. Verificar integridad, cifrado y accesos.
6. Documentar la pérdida de datos y comunicar.

### 7.7 Secreto expuesto o dependencia comprometida

1. Revocar y rotar el secreto de inmediato.
2. Revisar el historial de accesos y cambios.
3. Actualizar la dependencia o aplicar mitigación.
4. Recompilar y desplegar.
5. Verificar que no queden versiones vulnerables.
6. Añadir la regla a Semgrep o al análisis de dependencias.

## 8. Comunicación

| Audiencia | Cuándo | Contenido | Responsable |
|---|---|---|---|
| Dirección | S1/S2 de inmediato | Impacto, decisiones, riesgos | Coordinador |
| Equipo técnico | Al detectar | Hechos, hipótesis, tareas | Analista |
| Clientes afectados | Según legal | Qué ocurrió, qué hacer, contacto | Negocio/Legal |
| Autoridades | Según normativa | Informe y evidencias | Legal |
| Proveedores | Si está implicado | Detalle mínimo necesario | Operaciones |

**Principios.** Veracidad, brevedad, ausencia de datos innecesarios, un solo portavoz y registro de cada comunicación.

## 9. Evidencia y cadena de custodia

- Registrar identificador, fecha, hora UTC, responsable y ubicación.
- Calcular hash SHA-256 de archivos y respaldos relevantes.
- No modificar la evidencia original; trabajar sobre copias.
- Documentar cada traspaso y acceso.
- Conservar durante el tiempo que exija la investigación o la ley.

## 10. Criterios de cierre

Un incidente se cierra cuando:

1. La causa raíz está identificada y corregida.
2. El servicio funciona y las pruebas críticas pasan.
3. Las cuentas y claves comprometidas fueron revocadas o rotadas.
4. La evidencia está archivada.
5. Las acciones correctivas tienen responsable y plazo.
6. La dirección aprobó el informe final.

## 11. Métricas

| Métrica | Objetivo |
|---|---|
| Tiempo medio de detección | ≤ 1 hora en S1/S2 |
| Tiempo medio de contención | ≤ 4 horas en S1/S2 |
| Tiempo medio de recuperación | ≤ 8 horas |
| Incidentes con causa raíz documentada | 100 % |
| Acciones correctivas cerradas en plazo | ≥ 90 % |
| Simulacros anuales | ≥ 1 |
| Restauraciones verificadas | ≥ 4 al año |

## 12. Simulacro de mesa

**Escenario.** Un atacante obtiene credenciales de un administrador mediante phishing, inicia sesión, crea un usuario con rol de administrador y exporta la auditoría.

**Preguntas.** ¿Cómo se detecta? ¿Qué logs se revisan? ¿Quién revoca sesiones? ¿Se rotan claves? ¿Se notifica? ¿Cómo se restaura la confianza?

**Resultado esperado.** Identificar brechas en detección, roles, comunicación y respaldo, y convertirlas en acciones concretas.

## 13. Aprobación

| Nombre | Cargo | Firma | Fecha |
|---|---|---|---|
|  | Dirección |  |  |
|  | Responsable de Seguridad |  |  |
|  | Responsable de Operaciones |  |  |

*Documento de demostración académica. Las firmas se completan al formalizar el plan en la organización.*
