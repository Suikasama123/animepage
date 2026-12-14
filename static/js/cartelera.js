(() => {
  const resultados = document.getElementById("series-online");
  if (!resultados) return;
  const mensaje = document.getElementById("estado-busqueda");
  const mas = document.getElementById("mas-online");
  const vistos = new Set();
  let cursor = "";

  function elemento(tipo, clase, texto = "") {
    const nodo = document.createElement(tipo);
    nodo.className = clase;
    nodo.textContent = texto;
    return nodo;
  }

  function tarjeta(item) {
    const enlace = elemento("a", "tarjeta-anime serie-online");
    const poster = elemento("span", "anime-poster");
    const imagen = new Image(400, 600);
    imagen.alt = "";
    imagen.loading = "lazy";
    imagen.referrerPolicy = "no-referrer";
    const respaldo = "/static/img/placeholder.svg";
    imagen.addEventListener("error", () => { imagen.src = respaldo; }, { once: true });
    imagen.src = item.portada || respaldo;
    poster.append(imagen);
    if (item.puntuacion) poster.append(elemento("span", "anime-nota", `★ ${item.puntuacion}`));
    if (item.estado) poster.append(elemento("span", "anime-insignia", item.estado));
    const cuerpo = elemento("span", "anime-cuerpo");
    const meta = [item.formato, item.anio, item.episodios ? `${item.episodios} eps` : ""];
    cuerpo.append(elemento("strong", "titulo-serie", item.titulo),
                  elemento("span", "anime-meta", meta.filter(Boolean).join(" · ")));
    enlace.append(poster, cuerpo);
    enlace.href = `/anime/online/${encodeURIComponent(item.id)}`;
    return enlace;
  }

  async function ampliar() {
    mas.disabled = true;
    mas.textContent = "Cargando…";
    const { titulo, estado } = resultados.dataset;
    const params = new URLSearchParams({ q: titulo, estado, cursor });
    try {
      const respuesta = await fetch(`/api/catalogo?${params}`);
      if (!respuesta.ok) throw new Error();
      const datos = await respuesta.json();
      for (const item of datos.series) {
        if (vistos.has(item.id)) continue;
        vistos.add(item.id);
        resultados.append(tarjeta(item));
      }
      mensaje.textContent = vistos.size ? `${vistos.size} títulos cargados` : "No encontramos títulos con esos filtros.";
      mas.hidden = !datos.siguiente || datos.siguiente === cursor;
      cursor = datos.siguiente;
      mas.textContent = "Cargar más";
    } catch {
      mensaje.textContent = "No se pudo actualizar el catálogo. Reintenta o abre la selección AniVerse.";
      mas.hidden = false;
      mas.textContent = "Reintentar";
    } finally {
      mas.disabled = false;
    }
  }
  mas.addEventListener("click", ampliar);
  ampliar();
})();
