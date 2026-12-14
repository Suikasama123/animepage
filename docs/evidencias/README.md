# Evidencias · AniVerse 2.0

**14 de diciembre de 2026.** Consultar el alcance antes de interpretar los resultados.

| Registro | Ejecución actual | Qué comprueba |
|---|---|---|
| [Pruebas unitarias](pruebas-unitarias.txt) | `cargo test --locked --lib` | 11 casos de la biblioteca, entre ellos cifrado, TOTP y manejo de pistas |
| [Ensayo HTTPS y recuperación](demo-https.txt) | `python3 scripts/verificar-demo.py` tras `cargo build --locked` | Ocho rutas HTTPS, certificado de prueba, HSTS y atributo Secure. Verificación SHA-256, apertura e integridad de una copia y comparación de cuatro totales. |
| [Calidad de código](calidad.txt) | Rustfmt y Clippy | Estilo y diagnósticos de compilación, no sustituyen un reporte Semgrep o Bandit |
| [Reproducción](reproductor.md) | Observación en Firefox | Muestra de episodios, pistas y cambio de idioma |
| [Recorrido integrado](recorrido-https.txt) | `python3 scripts/verificar-demo.py --integral` | 17 comprobaciones positivas en HTTPS con datos ficticios de los cuatro roles y recuperación del pedido y progreso. No incluye las pruebas históricas de denegación. |
| [Ejercicio R-16](simulacro.md) | Recuperación de copia y ensayo GPG | Resultado, corrección de la prueba y alcance de la simulación |
| [Semgrep actual](semgrep-actual.json) | `python3 scripts/informe-estatico.py` | Perfiles locales, versión, huellas de entradas, archivos y ubicaciones de coincidencias |

## Alcance del análisis estático

Semgrep 1.189.0 ejecutó [seis reglas de calidad](../../scripts/semgrep-calidad.yml) sobre 36 archivos de Rust, Python y JavaScript propio. Se comprobaron trazas de desarrollo, implementaciones pendientes y expresiones redundantes. No se registraron avisos en ese perfil. Se excluyó la biblioteca minificada de terceros. Las seis reglas de [inventario](../../scripts/semgrep-inventario.yml) encontraron 80 referencias en el conjunto de 25 archivos Rust: 35 a auditoría, 22 a autorización por rol, 16 a validación de formulario, 3 a Argon2, 2 a AES-GCM y 2 a TOTP. Estas coincidencias son informativas, no defectos ni una medición de cobertura total.

Git excluye las rutas de configuración privada, certificados, instancia y respaldos (`git check-ignore`); `git ls-files -- .env instance certs respaldos .venv` no devolvió archivos. Se comprobó la selección de archivos, no el contenido de todo el historial. Ninguno de estos resultados certifica la ausencia de secretos o vulnerabilidades. El reporte de seguridad previo no se ha renovado.

Capturas de Firefox, sin sesión de usuario: [catálogo](catalogo.jpg), [ficha](ficha.jpg), [ingreso](login.jpg) y [tienda](tienda.jpg). Imágenes de catálogo servidas por AniList.

## Registros históricos de la versión inicial

Los archivos `semgrep.txt`, `bandit.txt`, `e2e.txt`, `formato.txt`, `clippy.txt` y `transmision.txt` se conservan como referencias anteriores al cambio del reproductor. No acreditan el estado de la versión 2.0. La respuesta MP4 206 del registro histórico no describe HLS. Se retiró la cabecera de cookie del registro HTTP antiguo para evitar conservar datos efímeros del navegador en los entregables actuales.

Semgrep indicó cero hallazgos en 91 archivos con 53 reglas. La revisión previa documentó excepciones para argumentos locales de utilidades de consola y cambios en los datos de prueba de Python. Las excepciones no son correcciones. Bandit cubrió scripts Python, no Rust. Las 67 comprobaciones E2E pertenecen a esa revisión y no se suman a los resultados actuales.
