//! Resolución de episodios en línea.
//!
//! La aplicación no aloja video: consulta una fuente pública (AnimeHeaven),
//! obtiene la URL temporal del MP4 y la transmite al navegador mediante un
//! proxy del mismo origen. Así el reproductor funciona sin descargar archivos
//! manualmente y sin exponer la URL externa al cliente.
//!
//! Solo se aceptan URL del dominio de la fuente para evitar SSRF.

use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use regex::Regex;
use reqwest::{header, Client, Response};

const BASE: &str = "https://animeheaven.me";
const AGENTE: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
                      (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36";
/// Primer `<source>` que devuelve la página de la fuente: es un GIF de relleno.
const RELLENO: &str = "2c523c8cd9cc129bd13fc7407fa81220";
const VIGENCIA_FLUJO: Duration = Duration::from_secs(3 * 60 * 60);
const VIGENCIA_MAPA: Duration = Duration::from_secs(60 * 60);

struct CacheFlujo {
    urls: Vec<String>,
    expira: Instant,
}

struct CacheMapa {
    episodios: HashMap<i64, String>,
    expira: Instant,
}

/// Resuelve y transmite episodios desde la fuente pública.
pub struct AnimeFuente {
    cliente: Client,
    flujos: Mutex<HashMap<String, CacheFlujo>>,
    mapas: Mutex<HashMap<String, CacheMapa>>,
}

impl AnimeFuente {
    pub fn nuevo() -> Result<Self, reqwest::Error> {
        // reqwest se compila sin proveedor criptográfico propio: se usa el
        // mismo proveedor ring que instala la aplicación para rustls.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let cliente = Client::builder()
            .user_agent(AGENTE)
            .connect_timeout(Duration::from_secs(15))
            .build()?;
        Ok(Self {
            cliente,
            flujos: Mutex::new(HashMap::new()),
            mapas: Mutex::new(HashMap::new()),
        })
    }

    /// Devuelve las URL candidatas del MP4 para un episodio.
    ///
    /// Se devuelven varios espejos porque la fuente reparte el mismo archivo
    /// firmado entre subdominios y alguno puede estar caído en un momento dado.
    ///
    /// `fuente_id` es el identificador del título en la fuente. Si está vacío
    /// se intenta buscar por nombre.
    pub async fn resolver(
        &self,
        fuente_id: &str,
        titulo: &str,
        numero: i64,
    ) -> Result<Vec<String>, String> {
        let id = if fuente_id.trim().is_empty() {
            self.buscar_id(titulo).await?
        } else {
            fuente_id.trim().to_string()
        };
        let clave = format!("{id}:{numero}");

        if let Some(urls) = self.leer_cache(&clave) {
            return Ok(urls);
        }

        let episodios = self.mapa_episodios(&id).await?;
        let episodio_id = episodios
            .get(&numero)
            .ok_or_else(|| format!("El episodio {numero} no está disponible en la fuente."))?;
        let urls = self.resolver_gate(&id, episodio_id).await?;

        if let Ok(mut cache) = self.flujos.lock() {
            cache.insert(
                clave,
                CacheFlujo {
                    urls: urls.clone(),
                    expira: Instant::now() + VIGENCIA_FLUJO,
                },
            );
            cache.retain(|_, valor| valor.expira > Instant::now());
        }
        Ok(urls)
    }

    /// Descarta la URL memorizada para forzar una resolución nueva.
    pub fn invalidar(&self, fuente_id: &str, numero: i64) {
        let clave = format!("{}:{numero}", fuente_id.trim());
        if let Ok(mut cache) = self.flujos.lock() {
            cache.remove(&clave);
        }
    }

    /// Reenvía el flujo con el encabezado `Range` recibido del navegador.
    ///
    /// Prueba los espejos en orden hasta que uno responda con éxito.
    pub async fn abrir_flujo(
        &self,
        urls: &[String],
        rango: Option<String>,
    ) -> Result<Response, String> {
        let mut ultimo_error = String::from("la fuente no entregó un video utilizable");
        for url in urls {
            let mut peticion = self
                .cliente
                .get(url)
                .header(header::REFERER, format!("{BASE}/"))
                .header(header::ACCEPT, "*/*");
            if let Some(rango) = rango.clone() {
                peticion = peticion.header(header::RANGE, rango);
            }
            match peticion.send().await {
                Ok(respuesta) if respuesta.status().is_success() => return Ok(respuesta),
                Ok(respuesta) => {
                    ultimo_error = format!("el espejo respondió {}", respuesta.status().as_u16());
                }
                Err(error) => ultimo_error = error.to_string(),
            }
        }
        Err(ultimo_error)
    }

    fn leer_cache(&self, clave: &str) -> Option<Vec<String>> {
        let cache = self.flujos.lock().ok()?;
        let entrada = cache.get(clave)?;
        (entrada.expira > Instant::now()).then(|| entrada.urls.clone())
    }

    async fn buscar_id(&self, titulo: &str) -> Result<String, String> {
        let respuesta = self
            .cliente
            .get(format!("{BASE}/search.php"))
            .query(&[("s", titulo)])
            .timeout(Duration::from_secs(25))
            .send()
            .await
            .map_err(|error| error.to_string())?;
        if !respuesta.status().is_success() {
            return Err(format!("La búsqueda devolvió {}.", respuesta.status()));
        }
        let cuerpo = respuesta.text().await.map_err(|error| error.to_string())?;
        let patron =
            regex(r"<a href='anime\.php\?([a-z0-9]+)'><img class='coverimg'[^>]*alt='([^']*)'");
        let objetivo = normalizar(titulo);
        let mut mejor: Option<(u8, String)> = None;
        for captura in patron.captures_iter(&cuerpo) {
            let id = captura[1].to_string();
            let nombre = desescapar(&captura[2]);
            let candidato = normalizar(&nombre);
            let puntuacion = if candidato == objetivo {
                0
            } else if candidato.starts_with(&objetivo) || objetivo.starts_with(&candidato) {
                1
            } else {
                2
            };
            if mejor.as_ref().map(|(p, _)| puntuacion < *p).unwrap_or(true) {
                mejor = Some((puntuacion, id));
            }
        }
        mejor
            .map(|(_, id)| id)
            .ok_or_else(|| format!("No se encontró «{titulo}» en la fuente."))
    }

    async fn mapa_episodios(&self, fuente_id: &str) -> Result<HashMap<i64, String>, String> {
        if let Ok(cache) = self.mapas.lock() {
            if let Some(entrada) = cache.get(fuente_id) {
                if entrada.expira > Instant::now() {
                    return Ok(entrada.episodios.clone());
                }
            }
        }

        let respuesta = self
            .cliente
            .get(format!("{BASE}/anime.php?{fuente_id}"))
            .timeout(Duration::from_secs(25))
            .send()
            .await
            .map_err(|error| error.to_string())?;
        if !respuesta.status().is_success() {
            return Err(format!("La ficha devolvió {}.", respuesta.status()));
        }
        tracing::debug!(
            "fuente: ficha {} content-length={:?} encoding={:?}",
            respuesta.status(),
            respuesta.headers().get(header::CONTENT_LENGTH),
            respuesta.headers().get(header::CONTENT_ENCODING)
        );
        let cuerpo = respuesta.text().await.map_err(|error| error.to_string())?;
        tracing::debug!("fuente: ficha {} bytes", cuerpo.len());
        let mut episodios = HashMap::new();
        for capitulo in
            regex(r#"<a class='c' id ="([0-9a-f]+)"[^>]*>(.*?)</a>"#).captures_iter(&cuerpo)
        {
            if let Some(numero) = regex(r"watch2 bc[^>]*>\s*(\d+)\s*<").captures(&capitulo[2]) {
                if let Ok(numero) = numero[1].parse::<i64>() {
                    episodios.insert(numero, capitulo[1].to_string());
                }
            }
        }
        if episodios.is_empty() {
            return Err("La fuente no devolvió episodios para este título.".into());
        }
        if let Ok(mut cache) = self.mapas.lock() {
            cache.insert(
                fuente_id.to_string(),
                CacheMapa {
                    episodios: episodios.clone(),
                    expira: Instant::now() + VIGENCIA_MAPA,
                },
            );
        }
        Ok(episodios)
    }

    async fn resolver_gate(
        &self,
        fuente_id: &str,
        episodio_id: &str,
    ) -> Result<Vec<String>, String> {
        let respuesta = self
            .cliente
            .get(format!("{BASE}/gate.php"))
            .header(header::COOKIE, format!("key={episodio_id}"))
            .header(header::REFERER, format!("{BASE}/anime.php?{fuente_id}"))
            .timeout(Duration::from_secs(25))
            .send()
            .await
            .map_err(|error| error.to_string())?;
        if !respuesta.status().is_success() {
            return Err(format!("El reproductor devolvió {}.", respuesta.status()));
        }
        tracing::debug!(
            "fuente: gate {} content-length={:?} encoding={:?}",
            respuesta.status(),
            respuesta.headers().get(header::CONTENT_LENGTH),
            respuesta.headers().get(header::CONTENT_ENCODING)
        );
        let cuerpo = respuesta.text().await.map_err(|error| error.to_string())?;
        tracing::debug!("fuente: gate {} bytes", cuerpo.len());
        let fuentes = regex(r"<source src='([^']+)'")
            .captures_iter(&cuerpo)
            .map(|captura| desescapar(&captura[1]))
            .filter(|url| url_valida(url))
            .filter(|url| !url.contains(RELLENO) && !url.ends_with("&error"))
            .collect::<Vec<_>>();
        let principal = fuentes
            .iter()
            .find(|url| url.contains(episodio_id))
            .cloned()
            .or_else(|| fuentes.into_iter().next())
            .ok_or_else(|| "La fuente no entregó un video utilizable.".to_string())?;

        // La firma del token es válida en todos los espejos; solo cambia el
        // subdominio que atiende la descarga. Se rotan para tolerar caídas.
        let mut candidatas = vec![principal.clone()];
        if let Ok(base) = reqwest::Url::parse(&principal) {
            for host in ["cz", "rt", "ct", "ck", "ax"] {
                let mut alterna = base.clone();
                let nombre = format!("{host}.animeheaven.me");
                if alterna.set_host(Some(&nombre)).is_ok() {
                    let candidata = alterna.to_string();
                    if candidata != principal
                        && url_valida(&candidata)
                        && !candidatas.contains(&candidata)
                    {
                        candidatas.push(candidata);
                    }
                }
            }
        }
        Ok(candidatas)
    }
}

fn regex(patron: &str) -> &'static Regex {
    static CACHE: OnceLock<Mutex<HashMap<String, &'static Regex>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut cache = cache.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(expresion) = cache.get(patron) {
        return expresion;
    }
    let expresion = Box::leak(Box::new(Regex::new(patron).expect("regex válida")));
    cache.insert(patron.to_string(), expresion);
    expresion
}

fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .filter(|caracter| caracter.is_alphanumeric())
        .collect()
}

fn desescapar(texto: &str) -> String {
    texto
        .replace("&amp;", "&")
        .replace("&#039;", "'")
        .replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

fn url_valida(url: &str) -> bool {
    match reqwest::Url::parse(url) {
        Ok(parsed) => {
            parsed.scheme() == "https"
                && parsed
                    .host_str()
                    .map(|host| host == "animeheaven.me" || host.ends_with(".animeheaven.me"))
                    .unwrap_or(false)
        }
        Err(_) => false,
    }
}
