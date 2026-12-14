#!/usr/bin/env python3
"""Genera el informe de calidad e inventario sin incluir líneas de código."""
import hashlib
import json
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
import subprocess

RAIZ = Path(__file__).resolve().parents[1]


def analizar(perfil, rutas):
    reglas = f"scripts/semgrep-{perfil}.yml"
    salida = subprocess.check_output(
        ["semgrep", "scan", "--config", reglas, "--metrics=off", "--disable-version-check",
         "--exclude=hls.min.js", "--no-git-ignore", "--json", *rutas], cwd=RAIZ,
    )
    datos = json.loads(salida)
    if datos.get("errors") or datos.get("skipped_rules") or not datos["paths"]["scanned"]:
        raise RuntimeError(f"Análisis incompleto para {perfil}")
    archivos = sorted(datos["paths"]["scanned"])
    huella = hashlib.sha256()
    for nombre in [reglas, *archivos]:
        huella.update(nombre.encode() + b"\0" + hashlib.sha256((RAIZ / nombre).read_bytes()).digest())
    return {
        "semgrep": datos["version"],
        "reglas": reglas,
        "sha256_entradas": huella.hexdigest(),
        "archivos": archivos,
        "total": len(datos["results"]),
        "por_regla": dict(sorted(Counter(r["check_id"] for r in datos["results"]).items())),
        "ubicaciones": [
            {"regla": r["check_id"], "archivo": r["path"], "linea": r["start"]["line"]}
            for r in datos["results"]
        ],
    }


if __name__ == "__main__":
    informe = {
        "fecha_utc": datetime.now(timezone.utc).date().isoformat(),
        "alcance": "Calidad de código e inventario positivo. No certifica ausencia de vulnerabilidades o secretos.",
        "calidad": analizar("calidad", ["src", "scripts", "static/js"]),
        "inventario": analizar("inventario", ["src"]),
    }
    archivo = RAIZ / "docs/evidencias/semgrep-actual.json"
    archivo.write_text(json.dumps(informe, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print("Informe:", archivo.relative_to(RAIZ))
    if informe["calidad"]["total"]:
        raise SystemExit("Revisar los avisos de calidad en el informe")
