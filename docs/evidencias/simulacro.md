# Ejercicio técnico de recuperación · R-16

**Fecha:** 14/12/2026 · **Entorno:** instancia HTTPS temporal de AniVerse y datos ficticios. **Referencia:** P-08, P-10, plan §7.6. **Responsable propuesto:** Operaciones. No se produjo un incidente real ni se declara la participación de terceros.

## Escenario

Tras confirmar un pedido y guardar el avance de una serie se pierde acceso al servicio. El objetivo es determinar si, al recuperar una copia, los datos corresponden a las operaciones recién realizadas. No basta con que el archivo se pueda abrir.

| Fase | Acción del ejercicio | Evidencia |
|---|---|---|
| Preparación | Inicializar una instancia con certificado y datos efímeros. Crear una cuenta, guardar un episodio y confirmar una compra simulada. | `recorrido-https.txt` |
| Detección | Comprobar el cambio a pagado y su registro antes de interrumpir la instancia. | Flujo de vendedor y auditor |
| Contención simulada | Detener la instancia temporal y mantener intacta la base de trabajo del usuario. | `scripts/verificar-demo.py` |
| Recuperación | Generar una instantánea consistente de la base detenida, verificar SHA-256 y copiarla a otra ubicación. | Integridad SQLite y conteos |
| Validación | Comparar usuarios, títulos, productos y episodios. Buscar la referencia recién creada y verificar su estado y el progreso del mismo cliente. | Pedido pagado, episodio 1 |

**Resultado.** La primera comprobación asumía que solo existía un pedido, pero la siembra incluía otro. Se corrigió la comparación para identificar el pedido de la prueba. La repetición fue satisfactoria. Conservar esta comprobación en futuras entregas.

**Ejercicio complementario de cifrado.** Con una clave efímera de GnuPG y una base sintética se ejecutó `scripts/respaldo-cifrado.py`, se descifró la copia en un directorio temporal y se confirmó `integrity_check = ok` y la coincidencia del registro de prueba. Una serie de nombres de copia simulados permitió comprobar los límites de 7 diarias y 4 semanales. No se emplearon claves del entorno habitual.

**Límites y decisiones.** La copia se tomó con la base disponible, no desde un disco destruido. No se midieron tiempos de restauración de producción, recuperación desde otra sede ni cumplimiento histórico de RPO/RTO. Antes de una operación real, Dirección debe designar al custodio, Operaciones debe programar y supervisar las copias y Seguridad debe verificar una restauración desde el soporte secundario.
