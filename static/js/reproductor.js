(() => {
  const video = document.querySelector(".reproductor-video video");
  const estado = document.getElementById("estado-video");
  const reintentar = document.getElementById("reintentar");
  const selectorCalidad = document.getElementById("calidad");
  const audio = document.getElementById("idioma-audio");
  const etiquetaAudio = document.getElementById("etiqueta-audio");
  let idioma;
  try { idioma = localStorage.getItem("aniverse.audio"); } catch {}

  function nombreAudio(pista) {
    if (pista.lang === "es-419") return "Español latino";
    if (pista.lang === "es-ES") return "Español de España";
    try {
      const nombre = new Intl.DisplayNames(["es"], { type: "language" }).of(pista.lang);
      if (nombre) return nombre[0].toUpperCase() + nombre.slice(1);
    } catch {}
    return pista.name;
  }

  audio.addEventListener("change", () => {
    const indice = Number(audio.value);
    const pista = hls?.audioTracks[indice];
    if (!pista) return;
    hls.audioTrack = indice;
    idioma = pista.lang;
    if (idioma) {
      try { localStorage.setItem("aniverse.audio", idioma); } catch {}
    }
  });
  const flujoBase = video.dataset.hls;
  let hls;
  let actual;
  let posicion = 0;
  let recuperando = false;
  let esperas = 0;
  let ultimaEspera = 0;
  let calidad = "sd";
  let ajusteNativo;

  function flujo() {
    const destino = new URL(flujoBase, location.origin);
    destino.searchParams.set("calidad", calidad);
    return destino.pathname + destino.search;
  }

  function detener() {
    etiquetaAudio.hidden = audio.hidden = true;
    audio.replaceChildren();
    if (ajusteNativo) video.removeEventListener("loadedmetadata", ajusteNativo);
    hls?.destroy();
    hls = null;
    video.removeAttribute("src");
    video.load();
  }

  function fallo() {
    estado.textContent = "No se pudo cargar el episodio. Reintenta o busca la temporada en el catálogo en línea.";
    reintentar.hidden = false;
  }

  function cargar(url, iniciar, desde = 0, recuperar = false) {
    detener();
    actual = url;
    posicion = desde;
    recuperando = recuperar;
    esperas = 0;
    ultimaEspera = 0;
    video.parentElement.hidden = false;
    reintentar.hidden = true;
    estado.textContent = "Preparando el episodio…";
    if (window.Hls?.isSupported()) {
      hls = new Hls({
        enableWorker: true, capLevelOnFPSDrop: true,
        audioPreference: idioma ? { lang: idioma } : undefined,
        maxBufferLength: 60, backBufferLength: 30,
        manifestLoadTimeOut: 45000, startPosition: desde,
      });
      hls.on(Hls.Events.AUDIO_TRACKS_UPDATED, (_, { audioTracks }) => {
        const nombres = audioTracks.map(nombreAudio);
        audio.replaceChildren(...audioTracks.map((pista, i) => {
          const nombre = nombres[i];
          return new Option(nombres.indexOf(nombre) === i ? nombre : pista.name, i);
        }));
        etiquetaAudio.hidden = audio.hidden = audioTracks.length < 2;
        if (hls.audioTrack >= 0) audio.value = hls.audioTrack;
      });
      hls.on(Hls.Events.AUDIO_TRACK_SWITCHED, (_, { id }) => { audio.value = id; });
      hls.on(Hls.Events.ERROR, (_, error) => {
        if (error.fatal) fallo();
      });
      hls.on(Hls.Events.FPS_DROP, (_, datos) => {
        if (datos.currentDecoded >= 60 && datos.currentDropped > datos.currentDecoded * 0.1) {
          queueMicrotask(aligerar);
        }
      });
      hls.loadSource(url);
      hls.attachMedia(video);
    } else if (video.canPlayType("application/vnd.apple.mpegurl")) {
      ajusteNativo = () => { if (desde > 0) video.currentTime = desde; };
      video.addEventListener("loadedmetadata", ajusteNativo, { once: true });
      video.src = url;
    } else {
      estado.textContent = "Este navegador no admite reproducción HLS.";
      return;
    }
    if (iniciar) video.play().catch(() => {});
  }

  function aligerar() {
    if (selectorCalidad.value !== "auto" || calidad === "sd" || video.paused || video.seeking) return;
    calidad = "sd";
    cargar(flujo(), true, video.currentTime);
  }

  video.addEventListener("waiting", () => {
    if (video.paused || video.seeking || video.currentTime < 1) return;
    const ahora = performance.now();
    esperas = ahora - ultimaEspera < 30000 ? esperas + 1 : 1;
    ultimaEspera = ahora;
    if (esperas >= 2) aligerar();
  });
  video.addEventListener("seeking", () => {
    posicion = video.currentTime;
  });
  video.addEventListener("timeupdate", () => {
    if (!video.error && video.currentTime > 0) posicion = video.currentTime;
  });
  video.addEventListener("error", () => {
    // Firefox puede cerrar el decodificador al saltar fuera de la zona cargada.
    // Volver a crear MediaSource una vez, conservando el momento solicitado.
    if (hls && !recuperando && video.error?.code === MediaError.MEDIA_ERR_DECODE) {
      cargar(actual, true, posicion, true);
    } else {
      fallo();
    }
  });
  video.addEventListener("playing", () => { recuperando = false; });
  function mostrarCalidad() {
    estado.textContent = video.videoHeight ? `${video.videoHeight}p` : "";
    reintentar.hidden = true;
  }
  video.addEventListener("canplay", mostrarCalidad);
  video.addEventListener("resize", () => {
    if (video.readyState >= 3 && !video.error) mostrarCalidad();
  });
  reintentar.addEventListener("click", () => cargar(actual, true, posicion));
  function elegirCalidad() {
    const opcion = selectorCalidad.value;
    const ligera = navigator.connection?.saveData || video.clientWidth <= 854;
    const nueva = opcion === "auto" ? (ligera ? "sd" : "hd") : opcion;
    if (actual && nueva === calidad) return;
    calidad = nueva;
    cargar(flujo(), !video.paused, posicion);
  }
  try {
    const guardada = localStorage.getItem("aniverse.calidad");
    if (["auto", "sd", "hd"].includes(guardada)) selectorCalidad.value = guardada;
  } catch {}
  selectorCalidad?.addEventListener("change", () => {
    try { localStorage.setItem("aniverse.calidad", selectorCalidad.value); } catch {}
    elegirCalidad();
  });
  elegirCalidad();
})();
