(() => {
  const portada = document.querySelector(".carrusel");
  const series = [...portada.querySelectorAll("[data-anime]")];
  for (const imagen of portada.querySelectorAll(".hero-fondo")) {
    const respaldo = () => { imagen.src = imagen.dataset.respaldo; };
    if (imagen.complete && !imagen.naturalWidth) respaldo();
    else imagen.addEventListener("error", respaldo, { once: true });
  }
  if (series.length < 2) return;

  const controles = portada.querySelector(".rotacion");
  const puntos = [...controles.querySelectorAll(".indicador")];
  const pausa = controles.querySelector("#pausa");
  const clave = "aniverse.ultimoDestacado";
  let indice = 0;
  let pausado = matchMedia("(prefers-reduced-motion: reduce)").matches;
  let reloj;

  function mostrar(n) {
    indice = (n + series.length) % series.length;
    series.forEach((serie, i) => {
      serie.inert = i !== indice;
      serie.setAttribute("aria-hidden", String(i !== indice));
      puntos[i].setAttribute("aria-current", String(i === indice));
    });
    try { sessionStorage.setItem(clave, series[indice].dataset.anime); } catch {}
  }

  function programar() {
    clearTimeout(reloj);
    pausa.textContent = pausado ? "▶" : "Ⅱ";
    pausa.setAttribute("aria-label", pausado ? "Reanudar rotación" : "Pausar rotación");
    if (pausado || document.hidden || series[indice].contains(document.activeElement)) return;
    reloj = setTimeout(() => {
      mostrar(indice + 1);
      programar();
    }, 8000);
  }

  try {
    if (sessionStorage.getItem(clave) === series[0].dataset.anime) indice = 1;
  } catch {}
  mostrar(indice);
  controles.hidden = false;
  controles.addEventListener("click", (evento) => {
    const boton = evento.target.closest("button");
    if (!boton) return;
    if (boton === pausa) pausado = !pausado;
    else mostrar(boton.dataset.paso ? indice + Number(boton.dataset.paso) : puntos.indexOf(boton));
    programar();
  });
  portada.addEventListener("focusin", programar);
  portada.addEventListener("focusout", () => setTimeout(programar, 0));
  document.addEventListener("visibilitychange", programar);
  programar();
})();
