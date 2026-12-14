#!/usr/bin/env python3
"""Prueba de extremo a extremo contra una instancia local de AniVerse.

Uso:
    python3 scripts/prueba_e2e.py [http://127.0.0.1:5000]

Requiere que la aplicación esté en ejecución y que se haya ejecutado
`cargo run --bin seed`. El script no forma parte del binario y sirve como
evidencia de las verificaciones funcionales y de seguridad.
"""

from __future__ import annotations

import base64
import hashlib
import hmac
import re
import secrets
import sqlite3
import struct
import sys
import time
import uuid
from pathlib import Path

import requests

BASE = sys.argv[1].rstrip("/") if len(sys.argv) > 1 else "http://127.0.0.1:5000"
CSRF_RE = re.compile(r'name="csrf_token" value="([^"]+)"')
SECRETO_RE = re.compile(r'<code class="clave-totp">([A-Z2-7]+)</code>')

resultados: list[tuple[bool, str]] = []


def comprobar(condicion: bool, descripcion: str) -> None:
    resultados.append((condicion, descripcion))
    print(("OK   " if condicion else "FALLA") + " · " + descripcion)


def csrf(html: str) -> str:
    coincidencia = CSRF_RE.search(html)
    if not coincidencia:
        raise RuntimeError("No se encontró el token CSRF en el formulario")
    return coincidencia.group(1)


def clave_prueba() -> str:
    """Contraseña aleatoria que cumple la política sin secretos en el código."""
    return f"Nk-{secrets.token_urlsafe(12)}-Aa9!"


def totp(secreto: str, paso: int | None = None) -> str:
    paso = int(time.time()) // 30 if paso is None else paso
    clave = base64.b32decode(secreto.upper() + "=" * ((8 - len(secreto) % 8) % 8))
    digest = hmac.new(clave, struct.pack(">Q", paso), hashlib.sha1).digest()
    offset = digest[-1] & 0x0F
    numero = struct.unpack(">I", digest[offset : offset + 4])[0] & 0x7FFFFFFF
    return f"{numero % 1_000_000:06d}"


def credenciales_demo() -> dict[str, dict[str, str]]:
    ruta = Path("instance/credenciales-demo.txt")
    if not ruta.exists():
        return {}
    cuentas: dict[str, dict[str, str]] = {}
    actual: dict[str, str] = {}
    for linea in ruta.read_text(encoding="utf-8").splitlines():
        if linea.startswith("Correo: "):
            actual = {"email": linea.removeprefix("Correo: ").strip()}
        elif linea.startswith("Contraseña: "):
            actual["password"] = linea.removeprefix("Contraseña: ").strip()
        elif linea.startswith("Secreto TOTP: "):
            actual["totp"] = linea.removeprefix("Secreto TOTP: ").strip()
        elif linea.startswith("Rol: ") and actual.get("email"):
            actual["rol"] = linea.removeprefix("Rol: ").strip()
            cuentas[actual["email"]] = dict(actual)
            actual = {}
    return cuentas


def login(sesion: requests.Session, email: str, password: str, secreto: str) -> bool:
    # El servidor rechaza códigos TOTP ya utilizados (anti-replay). Si una
    # prueba anterior usó el código de este intervalo, se espera al siguiente.
    for intento in range(2):
        pagina = sesion.get(f"{BASE}/auth/login", timeout=10)
        datos = {
            "email": email,
            "password": password,
            "next": "/",
            "csrf_token": csrf(pagina.text),
        }
        respuesta = sesion.post(f"{BASE}/auth/login", data=datos, timeout=10)
        if "/auth/totp" not in respuesta.url:
            print("  login no llegó a TOTP:", respuesta.status_code, respuesta.url)
            return False
        pagina = sesion.get(f"{BASE}/auth/totp", timeout=10)
        datos = {"codigo": totp(secreto), "csrf_token": csrf(pagina.text)}
        respuesta = sesion.post(f"{BASE}/auth/totp", data=datos, timeout=10)
        if respuesta.status_code == 200 and "/auth/totp" not in respuesta.url:
            return True
        if intento == 0:
            espera = 31 - (time.time() % 30)
            print(f"  código TOTP reutilizado; esperando {espera:.0f} s al siguiente intervalo…")
            time.sleep(espera)
    return False


def main() -> int:
    print(f"Probando {BASE}\n")
    publica = requests.Session()

    portada = publica.get(f"{BASE}/", timeout=10)
    comprobar(portada.status_code == 200, "Portada de la cartelera responde 200")
    comprobar("K-On!" in portada.text, "La portada muestra el anime destacado")
    comprobar("Agenda semanal" in portada.text, "La portada muestra la agenda semanal")

    cartelera = publica.get(f"{BASE}/cartelera?local=1", timeout=10)
    comprobar(cartelera.status_code == 200 and "Frieren" in cartelera.text, "La cartelera lista los títulos sembrados")

    # Inyección SQL: la carga debe tratarse como texto, no devolver todo el catálogo.
    inyectada = publica.get(
        f"{BASE}/cartelera", params={"q": "' OR 1=1--"}, timeout=10
    )
    tarjetas = re.findall(r'href="/anime/[0-9]+"', inyectada.text)
    comprobar(
        inyectada.status_code == 200
        and not tarjetas
        and "sqlite" not in inyectada.text.lower(),
        "La búsqueda resiste una inyección SQL clásica",
    )

    ruta_maliciosa = publica.get(f"{BASE}/anime/1%27%20OR%201=1--", timeout=10)
    comprobar(ruta_maliciosa.status_code == 400, "Un identificador no numérico se rechaza antes de SQL")

    ficha = publica.get(f"{BASE}/anime/1", timeout=10)
    comprobar(ficha.status_code == 200 and "Episodios" in ficha.text, "La ficha de anime muestra sus episodios")
    comprobar('href="/anime/1/episodio/1"' in ficha.text and "aniverse://" not in ficha.text, "La ficha abre el episodio en la web")

    reproductor = publica.get(f"{BASE}/anime/1/episodio/1", timeout=10)
    comprobar(reproductor.status_code == 200 and "<video" in reproductor.text, "El reproductor HTML5 responde 200")

    proximo = publica.get(f"{BASE}/anime/13", timeout=10)
    comprobar(proximo.status_code == 200 and "aún no disponibles" in proximo.text, "Un título próximo no muestra episodios")

    api = publica.get(f"{BASE}/api/cartelera", timeout=10)
    datos_api = api.json() if api.status_code == 200 else {}
    comprobar(
        api.status_code == 200 and len(datos_api.get("animes", [])) >= 10
        and all("ani-cli" in a.get("comando", "") for a in datos_api.get("animes", [])),
        "La API pública expone la cartelera con comandos de ani-cli",
    )

    tienda = publica.get(f"{BASE}/tienda", timeout=10)
    comprobar(tienda.status_code == 200 and "Figura Kitsune" in tienda.text, "La tienda mantiene el catálogo de productos")

    cabeceras = portada.headers
    comprobar(cabeceras.get("X-Content-Type-Options") == "nosniff", "Cabecera X-Content-Type-Options")
    comprobar(cabeceras.get("X-Frame-Options") == "DENY", "Cabecera X-Frame-Options")
    comprobar("default-src 'self'" in cabeceras.get("Content-Security-Policy", ""), "Content-Security-Policy activa")

    busqueda = publica.get(f"{BASE}/?q=%27%20OR%201%3D1--", timeout=10)
    comprobar(busqueda.status_code == 200, "Búsqueda con intento de inyección SQL no rompe la aplicación")

    detalle = publica.get(f"{BASE}/producto/1", timeout=10)
    comprobar(detalle.status_code == 200, "Detalle de producto responde 200")

    sin_csrf = publica.post(
        f"{BASE}/carrito/agregar", data={"producto_id": 1, "cantidad": 1}, timeout=10
    )
    comprobar(
        sin_csrf.status_code in (400, 403, 422),
        "POST sin token CSRF se rechaza (400/403/422)",
    )

    correo = f"prueba-{uuid.uuid4().hex[:8]}@ejemplo.example"
    clave = clave_prueba()
    registro = publica.get(f"{BASE}/auth/registro", timeout=10)
    datos = {
        "nombre": "Cliente de Prueba",
        "email": correo,
        "password": clave,
        "password2": clave,
        "csrf_token": csrf(registro.text),
    }
    alta = publica.post(f"{BASE}/auth/registro", data=datos, timeout=10)
    comprobar(alta.status_code == 200 and "configure su aplicación" in alta.text.lower()
              or "/auth/totp/configurar" in alta.url, "Registro de cliente y paso obligatorio de TOTP")

    configurar = publica.get(f"{BASE}/auth/totp/configurar", timeout=10)
    coincidencia = SECRETO_RE.search(configurar.text)
    comprobar(coincidencia is not None, "La pantalla de TOTP expone la clave de enrolamiento")
    if not coincidencia:
        return resumen()
    secreto = coincidencia.group(1)
    datos = {"codigo": totp(secreto), "csrf_token": csrf(configurar.text)}
    activado = publica.post(f"{BASE}/auth/totp/configurar", data=datos, timeout=10)
    comprobar("/auth/cuenta" not in activado.url and activado.status_code == 200, "TOTP activado e inicio de sesión completado")

    cuenta = publica.get(f"{BASE}/auth/cuenta", timeout=10)
    comprobar(cuenta.status_code == 200 and correo in cuenta.text, "La cuenta autenticada muestra sus datos")

    # Mi lista y progreso de anime.
    ficha_cliente = publica.get(f"{BASE}/anime/2", timeout=10)
    datos = {"estado": "viendo", "volver": "/anime/2", "csrf_token": csrf(ficha_cliente.text)}
    guardado = publica.post(f"{BASE}/anime/2/lista", data=datos, timeout=10)
    comprobar(guardado.status_code == 200, "El cliente guarda un título en Mi lista")
    lista = publica.get(f"{BASE}/mi-lista", timeout=10)
    comprobar(lista.status_code == 200 and "K-On!!" in lista.text, "Mi lista muestra el título guardado")

    episodio = publica.get(f"{BASE}/anime/2/episodio/1", timeout=10)
    datos = {"numero": 1, "csrf_token": csrf(episodio.text)}
    visto = publica.post(f"{BASE}/anime/2/progreso", data=datos, timeout=10)
    comprobar(visto.status_code == 200, "El cliente marca un episodio como visto")
    lista = publica.get(f"{BASE}/mi-lista", timeout=10)
    comprobar("Episodio 1 de 26" in lista.text, "Mi lista refleja el progreso guardado")

    sin_sesion = requests.Session()
    sin_sesion_guardar = sin_sesion.post(
        f"{BASE}/anime/2/lista",
        data={"estado": "viendo", "csrf_token": secrets.token_urlsafe(16)},
        timeout=10,
        allow_redirects=False,
    )
    comprobar(sin_sesion_guardar.status_code in (400, 403), "Guardar en Mi lista sin sesión/CSRF se rechaza")

    panel_cliente = publica.get(f"{BASE}/admin", timeout=10, allow_redirects=False)
    comprobar(panel_cliente.status_code == 403, "Cliente sin privilegios recibe 403 en /admin")

    producto = publica.get(f"{BASE}/producto/1", timeout=10)
    datos = {
        "producto_id": 1,
        "cantidad": 1,
        "volver": "/",
        "csrf_token": csrf(producto.text),
    }
    agregado = publica.post(f"{BASE}/carrito/agregar", data=datos, timeout=10)
    comprobar(agregado.status_code == 200, "Producto agregado al carrito")

    carrito = publica.get(f"{BASE}/carrito", timeout=10)
    comprobar("Figura Kitsune" in carrito.text, "El carrito muestra el producto")

    checkout = publica.get(f"{BASE}/checkout", timeout=10)
    datos = {
        "direccion": "Calle de Prueba 123, Zona Central, Ciudad",
        "telefono": "+1 555 0199",
        "notas": "Prueba automatizada",
        "csrf_token": csrf(checkout.text),
    }
    confirmado = publica.post(f"{BASE}/checkout", data=datos, timeout=10)
    comprobar(confirmado.status_code == 200 and "/pedido/" in confirmado.url, "Checkout crea el pedido")
    comprobar("direccion_envio_enc" not in confirmado.text, "La respuesta no expone el campo cifrado")
    referencia = confirmado.url.rstrip("/").split("/")[-1]

    pedidos = publica.get(f"{BASE}/mis-pedidos", timeout=10)
    comprobar(pedidos.status_code == 200 and "NK-" in pedidos.text, "El pedido aparece en Mis pedidos")

    # Verificación directa del cifrado en reposo.
    base_datos = Path("instance/aniverse.db")
    if base_datos.exists():
        with sqlite3.connect(base_datos) as conexion:
            fila = conexion.execute(
                "SELECT direccion_envio_enc, telefono_enc FROM pedidos WHERE referencia = ?",
                (referencia,),
            ).fetchone()
        comprobar(
            fila is not None
            and fila[0].startswith("v1.")
            and fila[1].startswith("v1.")
            and "Calle de Prueba" not in fila[0]
            and "5550199" not in fila[1],
            "Dirección y teléfono del pedido están cifrados en la base",
        )

    cuentas = credenciales_demo()
    admin = cuentas.get("admin@aniverse.example")
    comprobar(admin is not None, "Existen credenciales de administrador sembradas")
    if admin:
        sesion_admin = requests.Session()
        ok = login(sesion_admin, admin["email"], admin["password"], admin["totp"])
        comprobar(ok, "Login de administrador con contraseña + TOTP")
        if ok:
            for ruta in [
                "/admin",
                "/admin/anime",
                "/admin/productos",
                "/admin/productos/nuevo",
                "/admin/pedidos",
                "/admin/usuarios",
                "/admin/usuarios/nuevo",
                "/admin/auditoria",
                "/admin/auditoria/export.csv",
            ]:
                respuesta = sesion_admin.get(f"{BASE}{ruta}", timeout=10)
                comprobar(respuesta.status_code == 200, f"Admin {ruta} responde 200")
            auditoria = sesion_admin.get(f"{BASE}/admin/auditoria", timeout=10)
            comprobar("login" in auditoria.text and correo in auditoria.text, "La auditoría registra el login y el registro de prueba")

            # Gestión de la cartelera: destacar y ocultar/publicar.
            panel_anime = sesion_admin.get(f"{BASE}/admin/anime", timeout=10)
            comprobar(panel_anime.status_code == 200, "Admin /admin/anime responde 200")
            datos = {"csrf_token": csrf(panel_anime.text)}
            cambio = sesion_admin.post(f"{BASE}/admin/anime/2/destacar", data=datos, timeout=10)
            comprobar(cambio.status_code == 200, "Administrador cambia la portada destacada")
            portada_nueva = publica.get(f"{BASE}/", timeout=10)
            comprobar("K-On!!" in portada_nueva.text, "La portada pública refleja el cambio")
            datos = {"csrf_token": csrf(cambio.text)}
            sesion_admin.post(f"{BASE}/admin/anime/2/destacar", data=datos, timeout=10)

            datos = {"csrf_token": csrf(cambio.text)}
            oculto = sesion_admin.post(f"{BASE}/admin/anime/2/estado", data=datos, timeout=10)
            comprobar(oculto.status_code == 200, "Administrador oculta un título")
            comprobar(
                publica.get(f"{BASE}/anime/2", timeout=10).status_code == 404,
                "Un título oculto deja de estar disponible en la cartelera",
            )
            datos = {"csrf_token": csrf(oculto.text)}
            sesion_admin.post(f"{BASE}/admin/anime/2/estado", data=datos, timeout=10)
            comprobar(
                publica.get(f"{BASE}/anime/2", timeout=10).status_code == 200,
                "El título vuelve a publicarse",
            )

            # Dejar la portada de demostración en el título principal.
            sesion_admin.post(
                f"{BASE}/admin/anime/1/destacar",
                data={"csrf_token": csrf(oculto.text)},
                timeout=10,
            )
            comprobar(
                "K-On!" in publica.get(f"{BASE}/", timeout=10).text,
                "La portada vuelve al título destacado original",
            )

            # CRUD de producto con CSRF.
            formulario = sesion_admin.get(f"{BASE}/admin/productos/nuevo", timeout=10)
            nombre_producto = f"Producto E2E {uuid.uuid4().hex[:6]}"
            datos = {
                "nombre": nombre_producto,
                "descripcion": "Producto creado por la prueba automatizada.",
                "categoria": "Pruebas",
                "precio": "19.90",
                "stock": "3",
                "imagen_url": "/static/img/placeholder.svg",
                "activo": "on",
                "csrf_token": csrf(formulario.text),
            }
            creado = sesion_admin.post(f"{BASE}/admin/productos/nuevo", data=datos, timeout=10)
            comprobar(creado.status_code == 200 and "/admin/productos" in creado.url, "Administrador crea un producto")
            publico = publica.get(f"{BASE}/tienda?q={nombre_producto.replace(' ', '+')}", timeout=10)
            comprobar(nombre_producto in publico.text, "El producto nuevo aparece en el catálogo público")

            # Transición de estado del pedido de prueba.
            pagina_pedido = sesion_admin.get(f"{BASE}/pedido/{referencia}", timeout=10)
            datos = {"estado": "pagado", "motivo": "Pago verificado (E2E)", "csrf_token": csrf(pagina_pedido.text)}
            cambio = sesion_admin.post(f"{BASE}/admin/pedidos/{referencia}/estado", data=datos, timeout=10)
            comprobar(cambio.status_code == 200 and "Pagado" in cambio.text, "Vendedor/administrador cambia pedido a pagado")
            datos = {"estado": "enviado", "motivo": "Despacho (E2E)", "csrf_token": csrf(cambio.text)}
            cambio = sesion_admin.post(f"{BASE}/admin/pedidos/{referencia}/estado", data=datos, timeout=10)
            comprobar("Enviado" in cambio.text, "Transición pagado → enviado permitida")
            datos = {"estado": "entregado", "motivo": "Entrega (E2E)", "csrf_token": csrf(cambio.text)}
            cambio = sesion_admin.post(f"{BASE}/admin/pedidos/{referencia}/estado", data=datos, timeout=10)
            comprobar("Entregado" in cambio.text, "Transición enviado → entregado permitida")

            # Usuario nuevo y control de rol.
            formulario = sesion_admin.get(f"{BASE}/admin/usuarios/nuevo", timeout=10)
            correo_vendedor = f"vendedor-{uuid.uuid4().hex[:6]}@ejemplo.example"
            datos = {
                "nombre": "Vendedor Temporal",
                "email": correo_vendedor,
                "rol": "vendedor",
                "password": clave_prueba(),
                "csrf_token": csrf(formulario.text),
            }
            nuevo = sesion_admin.post(f"{BASE}/admin/usuarios/nuevo", data=datos, timeout=10)
            comprobar(nuevo.status_code == 200 and "/admin/usuarios" in nuevo.url, "Administrador crea un usuario")
            usuarios = sesion_admin.get(f"{BASE}/admin/usuarios", timeout=10)
            comprobar(correo_vendedor in usuarios.text, "El usuario nuevo aparece en la gestión de usuarios")

            # RBAC: el vendedor no administra usuarios ni auditoría.
            vendedor = cuentas.get("vendedor@aniverse.example")
            auditor = cuentas.get("auditor@aniverse.example")
            if vendedor:
                sesion_vendedor = requests.Session()
                if login(sesion_vendedor, vendedor["email"], vendedor["password"], vendedor["totp"]):
                    comprobar(
                        sesion_vendedor.get(f"{BASE}/admin/productos", timeout=10).status_code == 200,
                        "Vendedor accede a gestión de productos",
                    )
                    comprobar(
                        sesion_vendedor.get(f"{BASE}/admin/anime", timeout=10).status_code == 200,
                        "Vendedor accede a la gestión de la cartelera",
                    )
                    comprobar(
                        sesion_vendedor.get(f"{BASE}/admin/usuarios", timeout=10).status_code == 403,
                        "Vendedor no accede a gestión de usuarios",
                    )
                    comprobar(
                        sesion_vendedor.get(f"{BASE}/admin/auditoria", timeout=10).status_code == 403,
                        "Vendedor no accede a auditoría",
                    )
            if auditor:
                sesion_auditor = requests.Session()
                if login(sesion_auditor, auditor["email"], auditor["password"], auditor["totp"]):
                    comprobar(
                        sesion_auditor.get(f"{BASE}/admin/auditoria", timeout=10).status_code == 200,
                        "Auditor accede a auditoría",
                    )
                    comprobar(
                        sesion_auditor.get(f"{BASE}/admin/productos", timeout=10).status_code == 403,
                        "Auditor no modifica productos",
                    )
                    comprobar(
                        sesion_auditor.get(f"{BASE}/admin/anime", timeout=10).status_code == 403,
                        "Auditor no modifica la cartelera",
                    )

    # Cierre de sesión con CSRF.
    portada_cliente = publica.get(f"{BASE}/", timeout=10)
    salida = publica.post(
        f"{BASE}/auth/logout", data={"csrf_token": csrf(portada_cliente.text)}, timeout=10
    )
    comprobar(salida.status_code == 200, "Cierre de sesión correcto")
    despues = publica.get(f"{BASE}/auth/cuenta", timeout=10, allow_redirects=False)
    comprobar(despues.status_code == 303, "Tras salir, la cuenta redirige al login")

    return resumen()


def resumen() -> int:
    fallos = sum(1 for ok, _ in resultados if not ok)
    total = len(resultados)
    print(f"\n{total - fallos}/{total} comprobaciones correctas")
    if fallos:
        print("Comprobaciones fallidas:")
        for ok, descripcion in resultados:
            if not ok:
                print(" -", descripcion)
    return 1 if fallos else 0


if __name__ == "__main__":
    raise SystemExit(main())
