# Demostración individual · AniVerse

**Carlos Daniel Ochoa Molina · UPB · IS3012 · 17/12/2026**

Duración propuesta: 8 minutos. Objetivo: explicar cómo se protege una misma cuenta al ver series y realizar pedidos.

## Preparación

1. Seguir los apartados 4 y 5 del README en una copia de demostración con datos ficticios. Confirmar el reloj del teléfono y preparar el autenticador antes de proyectar.
2. Comprobar `https://127.0.0.1:5443/` con el certificado de desarrollo. Preparar perfiles de navegador separados para cliente, vendedor, auditor y administrador. Mantener fuera de la proyección las claves, el alta del autenticador y los datos privados.
3. Abrir el PDF, el DFD, el panel de auditoría y los resultados de `scripts/verificar-demo.py`. Preparar un MP4 autorizado en `instance/videos/1/1.mp4` si se necesita una alternativa sin red. Comprobar la reproducción previamente.

## Recorrido

| Tiempo | Mostrar | Explicar |
|---|---|---|
| 0:00–0:45 | Portada y caso | Roku ilustra el vínculo entre cuentas y compras. Crunchyroll ilustra el riesgo de terceros. AniVerse es ficticia. |
| 0:45–1:45 | DFD, F2 y F7–F10 | Diferencia entre catálogo, imagen, pistas HLS y archivo local. El proveedor de medios no gestiona los pedidos. |
| 1:45–2:45 | Ingreso de cliente con TOTP | La contraseña se verifica con Argon2id. El secreto del segundo factor se cifra porque el servidor debe recuperarlo para verificar el código. |
| 2:45–3:45 | Cartelera, ficha y episodio | Mostrar audio y calidad si existen. Pasar a Selección AniVerse para demostrar Mi lista y progreso. |
| 3:45–4:45 | Carrito y pedido de prueba | El servidor consulta precio y stock. `src/routes/shop.rs` cifra dirección y teléfono antes de guardar el pedido. No se procesa un pago bancario. |
| 4:45–6:00 | Panel en perfiles separados | El vendedor gestiona productos; el administrador gestiona usuarios; el auditor consulta eventos. Señalar `requerir_rol` en `src/security.rs`. |
| 6:00–7:00 | Bitácora y plan §7.2 | Identificar actor, acción, resultado y hora. Ante una exposición de datos: delimitar alcance, contener, preservar evidencia y comunicar. |
| 7:00–8:00 | Evidencia de respaldo y conclusiones | Relacionar R-16 con P-08. El resumen verifica integridad, no confidencialidad. Distinguir lo probado de la retención programada. |

## Preguntas para ensayar

- ¿Qué sigue operativo si falla Miruro? Cuentas, tienda y datos de la selección local. La reproducción independiente exige material disponible localmente.
- ¿Cómo se corresponden amenaza, riesgo y política? AM-21 → R-21 → P-02 → verificación del rol en servidor → revisión de eventos.
- ¿Qué se necesita para recuperar un pedido? Copia íntegra, configuración y claves de cifrado originales. La prueba aislada comprueba integridad y totales; no demuestra recuperación completa del negocio.
- ¿Qué pieza modificarías para agregar una opción de calidad? La selección de variante en `src/anime_fuente.rs`, el reproductor JS y la plantilla. Hay que conservar las pistas de audio del grupo elegido.

Al terminar, cerrar sesiones y detener el proceso de demostración con Ctrl+C. No proyectar archivos de credenciales.
