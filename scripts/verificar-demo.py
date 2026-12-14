#!/usr/bin/env python3
"""Ensayo con binarios locales, certificado, datos y puerto temporales."""

import argparse
import os
from pathlib import Path
import shutil
import socket
import sqlite3
import ssl
import subprocess
import tempfile
import time
from urllib.error import URLError
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/debug"
PAGINAS = ("/", "/cartelera", "/cartelera?local=1", "/anime/1",
           "/anime/1/episodio/1", "/tienda", "/auth/login", "/auth/registro")


def resumen(ruta):
    with sqlite3.connect(f"file:{ruta}?mode=ro", uri=True) as db:
        if db.execute("PRAGMA integrity_check").fetchone() != ("ok",):
            raise RuntimeError("El control de integridad no fue satisfactorio")
        return db.execute(
            "SELECT (SELECT count(*) FROM usuarios), (SELECT count(*) FROM anime),"
            " (SELECT count(*) FROM productos), (SELECT count(*) FROM episodios)"
        ).fetchone()


def verificar(d, integral=False):
    for nombre in ("static", "templates", "schema.sql"):
        (d / nombre).symlink_to(ROOT / nombre)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        host = f"127.0.0.1:{sock.getsockname()[1]}"
    # No heredar datos, claves o rutas de una instalación en uso.
    env = {"PATH": os.environ["PATH"], "BIND_ADDR": host, "USE_TLS": "true",
           "COOKIE_SECURE": "true", "DATABASE_PATH": str(d / "instance/demo.db")}

    def ejecutar(*args, salida=subprocess.DEVNULL):
        subprocess.run(args, cwd=d, env=env, stdout=salida, check=True, timeout=60)

    with (d / ".env").open("xb") as archivo:
        ejecutar(BIN / "generar-secretos", salida=archivo)
    ejecutar(BIN / "seed")
    ejecutar("bash", ROOT / "scripts/generar-certificado.sh")
    ctx = ssl.create_default_context(cafile=str(d / "certs/dev-cert.pem"))
    servidor = subprocess.Popen([BIN / "aniverse"], cwd=d, env=env, stdout=subprocess.DEVNULL)
    try:
        for ruta in PAGINAS:
            for intento in range(30):
                try:
                    with urlopen(f"https://{host}{ruta}", context=ctx, timeout=5) as r:
                        if r.status != 200 or not r.headers.get("Strict-Transport-Security"):
                            raise RuntimeError(f"Estado o HSTS incorrecto en {ruta}")
                        if "secure" not in r.headers.get("Set-Cookie", "").lower().split("; "):
                            raise RuntimeError(f"Falta el atributo Secure en {ruta}")
                        print(f"HTTPS {r.status} · HSTS · Secure · {ruta}")
                    break
                except URLError as error:
                    if not isinstance(error.reason, ConnectionRefusedError) or intento == 29:
                        raise
                    time.sleep(0.1)
        if integral:
            from recorrido import probar
            referencia = probar(d, host)
    finally:
        servidor.terminate()
        servidor.wait(timeout=10)
    ejecutar(BIN / "backup")
    copia, = (d / "respaldos").glob("*.db")
    subprocess.run(["sha256sum", "-c", copia.name + ".sha256"], cwd=copia.parent,
                   check=True, stdout=subprocess.DEVNULL)
    destino = d / "recuperada.db"
    shutil.copyfile(copia, destino)
    conteos = resumen(destino)
    if not all(conteos) or conteos != resumen(Path(env["DATABASE_PATH"])):
        raise RuntimeError("Los totales recuperados no coinciden con la base de prueba")
    print("Copia recuperada · SHA-256 e integridad correctos · coincidencia de totales")
    print("Usuarios, anime, productos y episodios:", conteos)
    if integral:
        with sqlite3.connect(destino) as db:
            datos = db.execute(
                "SELECT p.estado, l.progreso FROM pedidos p JOIN mi_lista l "
                "ON l.usuario_id = p.usuario_id WHERE p.referencia = ? AND l.anime_id = 2",
                (referencia,),
            ).fetchone()
            if datos != ("pagado", 1):
                raise RuntimeError("No se recuperaron el pedido y el progreso de la prueba")
            print("Recuperación funcional · pedido pagado y progreso de episodio 1 verificados")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--integral", action="store_true", help="Añadir flujos de cuenta, selección y tienda (requests)")
    with tempfile.TemporaryDirectory(prefix="aniverse-") as carpeta:
        verificar(Path(carpeta), parser.parse_args().integral)
