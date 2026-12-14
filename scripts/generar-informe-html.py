#!/usr/bin/env python3
"""Convierte los documentos Markdown en HTML imprimible (A4)."""

from __future__ import annotations

import argparse
import re
from pathlib import Path

from markdown_it import MarkdownIt

RAIZ = Path(__file__).resolve().parent.parent
DOCS = RAIZ / "docs"

CSS = """
:root { color-scheme: light; }
* { box-sizing: border-box; }
body {
  max-width: 980px;
  margin: 0 auto;
  padding: 32px 40px 72px;
  font-family: "Segoe UI", "Noto Sans", Arial, sans-serif;
  font-size: 15px;
  line-height: 1.58;
  color: #111827;
  background: #ffffff;
}
h1, h2, h3, h4 { color: #0f172a; line-height: 1.2; }
h1 { font-size: 2rem; margin: 0 0 0.6em; border-bottom: 3px solid #0ea5e9; padding-bottom: 0.3em; }
h2 { font-size: 1.45rem; margin-top: 1.8em; border-bottom: 1px solid #cbd5e1; padding-bottom: 0.25em; }
h3 { font-size: 1.15rem; margin-top: 1.4em; }
p, ul, ol, table, pre, blockquote { margin: 0.75em 0; }
a { color: #0369a1; text-decoration: none; }
a:hover { text-decoration: underline; }
code {
  font-family: "JetBrains Mono", "Cascadia Code", Consolas, monospace;
  font-size: 0.88em;
  background: #f1f5f9;
  border: 1px solid #e2e8f0;
  border-radius: 4px;
  padding: 0.08em 0.35em;
}
pre {
  background: #0f172a;
  color: #e2e8f0;
  padding: 14px 18px;
  border-radius: 8px;
  overflow-x: auto;
  font-size: 0.85em;
  line-height: 1.45;
}
pre code { background: transparent; border: 0; padding: 0; color: inherit; }
table {
  width: 100%;
  border-collapse: collapse;
  font-size: 0.84em;
  margin: 1em 0;
}
th, td { border: 1px solid #cbd5e1; padding: 6px 8px; vertical-align: top; text-align: left; }
th { background: #e0f2fe; color: #0c4a6e; font-weight: 700; }
tbody tr:nth-child(even) { background: #f8fafc; }
blockquote {
  border-left: 4px solid #0ea5e9;
  background: #f0f9ff;
  margin-left: 0;
  padding: 10px 16px;
  color: #0c4a6e;
}
img { max-width: 100%; height: auto; }
hr { border: 0; border-top: 1px solid #cbd5e1; margin: 2em 0; }
.portada {
  min-height: 85vh;
  display: flex;
  flex-direction: column;
  justify-content: center;
  text-align: center;
  border: 1px solid #e2e8f0;
  padding: 48px;
  margin-bottom: 32px;
}
.portada .marca { font-size: 0.9rem; letter-spacing: 0.35em; color: #0284c7; font-weight: 700; }
.portada h1 { border: 0; font-size: 2.6rem; margin: 0.5em 0 0.2em; }
.portada .subtitulo { font-size: 1.25rem; color: #334155; }
.portada .datos { margin-top: 2.5em; color: #475569; font-size: 0.95rem; line-height: 2; }
.portada .nota { margin-top: 2.5em; font-size: 0.8rem; color: #64748b; }
@page {
  size: A4;
  margin: 18mm 15mm 20mm;
  @bottom-left { content: "AniVerse   /   UPB   ·   IS3012   ·   II-2026"; font: 9pt sans-serif; color: #475569; }
  @bottom-right { content: counter(page) " / " counter(pages); font: 9pt sans-serif; color: #475569; }
}
@page:first { @bottom-left { content: none; } @bottom-right { content: none; } }
@media print {
  body { max-width: none; padding: 0; font-size: 10.5pt; overflow-wrap: anywhere; }
  h1 { font-size: 20pt; page-break-before: always; }
  h1:first-of-type, .portada h1 { page-break-before: avoid; }
  h2 { font-size: 15pt; }
  h3 { font-size: 12pt; }
  table { font-size: 8.3pt; line-height: 1.35; }
  th, td { padding: 4px; }
  th, td { overflow-wrap: normal; }
  td code { overflow-wrap: anywhere; }
  td.identificador { white-space: nowrap; }
  .anexo { break-before: page; }
  .anexo > h1 { margin-top: 0; page-break-before: avoid; }
  .aprobacion { break-inside: avoid; }
  .capturas { break-before: page; }
  .capturas h2 { margin-top: 0; }
  .capturas p { margin: 5pt 0; font-size: 9.5pt; }
  .capturas img { display: block; width: 94%; margin: 0 auto 10pt; }
  .capturas p:has(strong) { break-after: avoid; }
  pre { white-space: pre-wrap; }
  h1, h2, h3, h4 { break-after: avoid; }
  hr { display: none; }
  .referencias p { padding-left: 1.27cm; text-indent: -1.27cm; line-height: 2; }
  tr, img, pre, blockquote { page-break-inside: avoid; }
  a { color: inherit; text-decoration: none; }
  .portada { min-height: 237mm; page-break-after: always; margin-bottom: 0; }
  .no-print { display: none; }
}
"""

PORTADA = """
<section class="portada">
  <p class="marca">UNIVERSIDAD PRIVADA BOLIVIANA</p>
  <h1>AniVerse</h1>
  <p class="subtitulo">Seguridad de una plataforma de streaming de series y películas con comercio electrónico</p>
  <p>Aplicación web, análisis de riesgos y políticas de seguridad</p>
  <div class="datos">
    <div><strong>Autor:</strong> Carlos Daniel Ochoa Molina</div>
    <div>danielochoa1@upb.edu</div>
    <div><strong>Asignatura:</strong> Seguridad Informática · IS3012 · II-2026</div>
    <div><strong>Docente:</strong> PhD(c). Ing. René Fernando Sosa Santos</div>
    <div>14 de diciembre de 2026 · Versión 2.0</div>
  </div>
  <p class="nota"><a href="https://github.com/Suikasama123/animepage">github.com/Suikasama123/animepage</a></p>
</section>
"""


def convertir(markdown: str) -> str:
    md = MarkdownIt("commonmark", {"html": True, "linkify": True, "typographer": False})
    md.enable("table")
    md.enable("strikethrough")
    return re.sub(r"<td>((?:AM|A|R|P)-\d+)</td>", r'<td class="identificador">\1</td>', md.render(markdown))


def anexo(texto: str) -> str:
    seccion, firma = texto.rsplit("\n## ", 1)
    return ('<section class="anexo">' + convertir(seccion)
            + '<div class="aprobacion">' + convertir("## " + firma) + '</div></section>')


def pagina(titulo: str, cuerpo: str) -> str:
    return f"""<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="author" content="Carlos Daniel Ochoa Molina">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{titulo}</title>
<style>{CSS}</style>
</head>
<body>
{cuerpo}
</body>
</html>
"""


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--pdf", action="store_true", help="Generar también el PDF con WeasyPrint")
    opciones = parser.parse_args()
    informe = (DOCS / "informe-tecnico.md").read_text(encoding="utf-8")
    politicas = (DOCS / "politicas-seguridad.md").read_text(encoding="utf-8")
    incidentes = (DOCS / "plan-respuesta-incidentes.md").read_text(encoding="utf-8")

    informe = informe[informe.index("## Resumen ejecutivo"):]
    inicio, resto = informe.split("## 12. Bibliografía", 1)
    referencias, anexos = resto.split("## Anexo A.", 1)
    anexos, capturas = anexos.split("## Anexo E.", 1)
    cuerpo = (convertir(inicio) + '<section class="referencias">'
              + convertir("## 12. Bibliografía" + referencias) + "</section>"
              + convertir("## Anexo A." + anexos)
              + '<section class="capturas">' + convertir("## Anexo E." + capturas) + "</section>")
    html_informe = pagina(
        "Informe técnico · AniVerse",
        PORTADA + cuerpo,
    )
    (DOCS / "informe-tecnico.html").write_text(html_informe, encoding="utf-8")

    combinado = (
        PORTADA
        + cuerpo
        + anexo(politicas)
        + anexo(incidentes)
    )
    (DOCS / "documento-final.html").write_text(
        pagina("Documento final · AniVerse", combinado),
        encoding="utf-8",
    )
    print("HTML generado: docs/informe-tecnico.html y docs/documento-final.html")
    if opciones.pdf:
        from weasyprint import HTML
        HTML(filename=str(DOCS / "documento-final.html")).write_pdf(DOCS / "documento-final.pdf")
        HTML(filename=str(DOCS / "presentacion.html")).write_pdf(DOCS / "presentacion.pdf")
        print("PDF generados: docs/documento-final.pdf y docs/presentacion.pdf")


if __name__ == "__main__":
    main()
