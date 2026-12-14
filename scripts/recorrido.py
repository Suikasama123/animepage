"""Flujo funcional con datos de la siembra efímera de verificar-demo.py."""

import sqlite3
from urllib.parse import urlsplit

import requests

from prueba_e2e import SECRETO_RE, clave_prueba, csrf, totp


def probar(d, host):
    base = "https://" + host
    resultados = []

    def comprobar(ok, nombre):
        if not ok:
            raise RuntimeError(nombre)
        resultados.append(nombre)
        print(f"OK · {nombre}")

    def sesion():
        s = requests.Session()
        s.trust_env = False
        s.verify = str(d / "certs/dev-cert.pem")
        return s

    def pagina(s, ruta):
        r = s.get(base + ruta, timeout=10)
        r.raise_for_status()
        if urlsplit(r.url).path != ruta:
            raise RuntimeError(f"Redirección inesperada en {ruta}")
        return r

    def enviar(s, origen, ruta, **campos):
        r = s.post(base + ruta, data=dict(campos, csrf_token=csrf(origen.text)),
                   headers={"Origin": base}, timeout=15)
        r.raise_for_status()
        return r

    with sesion() as cliente:
        clave = clave_prueba()
        correo = "cliente.recorrido@example.org"
        alta = enviar(cliente, pagina(cliente, "/auth/registro"), "/auth/registro",
                      nombre="Cliente de Prueba", email=correo, password=clave, password2=clave)
        inicio = SECRETO_RE.search(alta.text)
        comprobar(inicio and alta.url.endswith("/auth/totp/configurar"), "Alta y enrolamiento de cliente")
        enviar(cliente, alta, "/auth/totp/configurar", codigo=totp(inicio.group(1)))
        comprobar(correo in pagina(cliente, "/auth/cuenta").text, "Activación TOTP y cuenta del cliente")
        enviar(cliente, pagina(cliente, "/anime/2"), "/anime/2/lista", estado="viendo", volver="/anime/2")
        comprobar("K-On!!" in pagina(cliente, "/mi-lista").text, "Serie guardada en Mi lista")
        enviar(cliente, pagina(cliente, "/anime/2/episodio/1"), "/anime/2/progreso", numero=1)
        comprobar("Episodio 1 de 26" in pagina(cliente, "/mi-lista").text, "Progreso persistido")
        enviar(cliente, pagina(cliente, "/producto/1"), "/carrito/agregar", producto_id=1, cantidad=1, volver="/")
        comprobar("Figura Kitsune" in pagina(cliente, "/carrito").text, "Carrito con producto de prueba")
        direccion = "Calle de Prueba 123, Zona Central, Ciudad"
        confirmacion = enviar(cliente, pagina(cliente, "/checkout"), "/checkout",
                             direccion=direccion, telefono="+1 555 0199", notas="Demostración")
        ruta = urlsplit(confirmacion.url).path
        referencia = ruta.rsplit("/", 1)[-1]
        comprobar(ruta.startswith("/pedido/") and referencia in pagina(cliente, "/mis-pedidos").text,
                  "Pedido confirmado e historial personal")
        comprobar(direccion in confirmacion.text, "Dirección recuperada en el detalle propio")
        enviar(cliente, pagina(cliente, "/auth/cuenta"), "/auth/logout")

    # Solo la siembra de esta ejecución en el directorio temporal.
    registros = (d / "instance/credenciales-demo.txt").read_text().split("\n\n")
    cuentas = {}
    for bloque in registros:
        if bloque.startswith("Rol: "):
            datos = dict(linea.split(": ", 1) for linea in bloque.splitlines())
            cuentas[datos["Rol"]] = datos
    for rol, modulo in [("administrador", "/admin/usuarios"), ("vendedor", "/admin/pedidos"),
                        ("auditor", "/admin/auditoria")]:
        with sesion() as personal:
            datos = cuentas[rol]
            segundo = enviar(personal, pagina(personal, "/auth/login"), "/auth/login",
                             email=datos["Correo"], password=datos["Contraseña"], next="/")
            comprobar(segundo.url.endswith("/auth/totp"), f"{rol}: segundo factor solicitado")
            enviar(personal, segundo, "/auth/totp", codigo=totp(datos["Secreto TOTP"]))
            vista = pagina(personal, modulo)
            comprobar(vista.status_code == 200, f"{rol}: ingreso al módulo {modulo}")
            if rol == "vendedor":
                cambio = enviar(personal, pagina(personal, ruta),
                                f"/admin/pedidos/{referencia}/estado", estado="pagado",
                                motivo="Pago simulado")
                comprobar("Pagado" in cambio.text, "Actualización de pedido por vendedor")
            if rol == "auditor":
                comprobar("pedido_estado" in vista.text, "Evento visible para el auditor")

    with sqlite3.connect(f"file:{d}/instance/demo.db?mode=ro", uri=True) as db:
        campos = db.execute("SELECT direccion_envio_enc, telefono_enc FROM pedidos WHERE referencia = ?",
                            (referencia,)).fetchone()
        comprobar(campos and all(x.startswith("v1.") for x in campos) and direccion not in campos[0],
                  "Campos de envío almacenados en formato cifrado v1")
        eventos = {r[0] for r in db.execute("SELECT accion FROM auditoria WHERE resultado='ok'")}
        comprobar({"registro", "login", "pedido_creado", "pedido_estado"}.issubset(eventos),
                  "Bitácora de registro, ingreso, compra y cambio de estado")
    print(f"Recorrido funcional · {len(resultados)} comprobaciones correctas")
    return referencia
