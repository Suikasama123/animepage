#!/usr/bin/env python3
"""Copia diaria GPG de SQLite. Ejecutar en el host con la clave pública del custodio."""
import argparse
from datetime import datetime, timezone
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import tempfile


def conservar(destino, tipo, limite):
    copias = sorted(destino.glob(f"aniverse-{tipo}-????????.db.gpg"), reverse=True)
    for copia in copias[limite:]:
        if re.fullmatch(r"aniverse-(diaria|semanal)-\d{8}\.db\.gpg", copia.name):
            copia.unlink()


def respaldo(base, destino, huella):
    if not re.fullmatch(r"[0-9A-Fa-f]{40}|[0-9A-Fa-f]{64}", huella):
        raise ValueError("Se requiere la huella completa de la clave pública de cifrado")
    destino.mkdir(parents=True, exist_ok=True, mode=0o700)
    hoy = datetime.now(timezone.utc).date()
    diaria = destino / f"aniverse-diaria-{hoy:%Y%m%d}.db.gpg"
    semanal = destino / f"aniverse-semanal-{hoy:%Y%m%d}.db.gpg"
    with tempfile.TemporaryDirectory(prefix="copia-") as tmp:
        instantanea = Path(tmp) / "copia.db"
        with sqlite3.connect(base.resolve(strict=True).as_uri() + "?mode=ro", uri=True) as origen:
            with sqlite3.connect(instantanea) as copia:
                origen.backup(copia)
                if copia.execute("PRAGMA integrity_check").fetchone() != ("ok",):
                    raise RuntimeError("Integridad incorrecta: no se publicará la copia")
                copia.execute("SELECT COUNT(*) FROM usuarios").fetchone()
        with tempfile.TemporaryDirectory(dir=destino) as salida:
            archivo = Path(salida) / "copia.gpg"
            subprocess.run(["gpg", "--batch", "--output", str(archivo),
                            "--recipient", huella, "--encrypt", str(instantanea)], check=True)
            archivo.replace(diaria)
            if hoy.weekday() == 6:
                enlace = Path(salida) / "semanal.gpg"
                os.link(diaria, enlace)
                enlace.replace(semanal)
    conservar(destino, "diaria", 7)
    conservar(destino, "semanal", 4)
    print(f"Copia cifrada: {diaria}")


if __name__ == "__main__":
    os.umask(0o077)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("huella")
    parser.add_argument("--base", type=Path, default=Path("instance/aniverse.db"))
    parser.add_argument("--destino", type=Path, default=Path("respaldos/cifrados"))
    args = parser.parse_args()
    respaldo(args.base, args.destino, args.huella)
