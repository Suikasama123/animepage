// Copia al portapapeles el texto indicado en data-copiar.
// Script externo servido desde el mismo origen; no se usa JavaScript en línea.
// Si el video en línea falla, muestra el aviso con la alternativa ani-cli.
document.addEventListener(
  "error",
  (evento) => {
    if (!(evento.target instanceof HTMLVideoElement)) return;
    const aviso = document.getElementById("aviso-video");
    if (aviso) aviso.hidden = false;
  },
  true,
);

document.addEventListener("click", async (evento) => {
  const boton = evento.target.closest("[data-copiar]");
  if (!boton) return;
  const texto = boton.getAttribute("data-copiar");
  const original = boton.textContent;
  try {
    await navigator.clipboard.writeText(texto);
  } catch {
    const area = document.createElement("textarea");
    area.value = texto;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.appendChild(area);
    area.select();
    document.execCommand("copy");
    area.remove();
  }
  boton.textContent = "Copiado";
  setTimeout(() => {
    boton.textContent = original;
  }, 1500);
});
