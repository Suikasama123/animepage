# Evidencias · AniVerse 2.0

**14 de diciembre de 2026.** Consultar el alcance antes de interpretar los resultados.

| Registro | Ejecución actual | Qué comprueba |
|---|---|---|
| [Pruebas unitarias](pruebas-unitarias.txt) | `cargo test --locked --lib` | 11 casos de la biblioteca, entre ellos cifrado, TOTP y manejo de pistas |
| [Ensayo HTTPS y recuperación](demo-https.txt) | `python3 scripts/verificar-demo.py` tras `cargo build --locked` | Ocho rutas HTTPS, certificado de prueba, HSTS y atributo Secure. Verificación SHA-256, apertura e integridad de una copia y comparación de cuatro totales. |
| [Calidad de código](calidad.txt) | Rustfmt y Clippy | Estilo y diagnósticos de compilación, no sustituyen un reporte Semgrep o Bandit |
| [Reproducción](reproductor.md) | Observación en Firefox | Muestra de episodios, pistas y cambio de idioma |

## Registros históricos de la versión inicial

Los archivos `semgrep.txt`, `bandit.txt`, `e2e.txt`, `formato.txt`, `clippy.txt` y `transmision.txt` se conservan como referencias anteriores al cambio del reproductor. No acreditan el estado de la versión 2.0. La respuesta MP4 206 del registro histórico no describe HLS. Se retiró la cabecera de cookie del registro HTTP antiguo para evitar conservar datos efímeros del navegador en los entregables actuales.

Semgrep indicó cero hallazgos en 91 archivos con 53 reglas. La revisión previa documentó excepciones para argumentos locales de utilidades de consola y cambios en los datos de prueba de Python. Las excepciones no son correcciones. Bandit cubrió scripts Python, no Rust. Las 67 comprobaciones E2E pertenecen a esa revisión. Queda pendiente adjuntar al cierre los informes renovados con versión, fecha y alcance.
