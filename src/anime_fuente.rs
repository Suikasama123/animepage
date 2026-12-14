//! Adaptación web en Rust del flujo de catálogo y pistas de ani-cli 5.2.3
//! (https://github.com/pystardust/ani-cli). El navegador reproduce HLS.
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex},
    time::{Duration, Instant},
};

use regex::Regex;
use reqwest::{Client, Url};
use serde::Serialize;
use tokio::sync::Semaphore;

use crate::error::{AppError, AppResult};

const BASE: &str = "https://miruro.cx";
const CDN: &[&str] = &[
    "sunwaveclear.top",
    "sunridgespring.top",
    "keeply.top",
    "nexabloom.top",
    "imgnex.top",
    "shiora.top",
    "crystaldrift.world",
];
// La entrada debe durar al menos una película, incluidos saltos y pausas.
const VIGENCIA: Duration = Duration::from_secs(3 * 3600);

#[derive(Serialize, Clone)]
pub struct Serie {
    pub id: String,
    pub titulo: String,
    pub mal: Option<i64>,
    pub portada: Option<String>,
    pub estado: &'static str,
    pub formato: String,
    pub episodios: Option<u32>,
    pub anio: Option<u32>,
    pub puntuacion: Option<f32>,
}

#[derive(Serialize)]
pub struct Catalogo {
    pub series: Vec<Serie>,
    pub siguiente: Option<String>,
}

struct Lista {
    creada: Instant,
    texto: String,
    recursos: Vec<Url>,
    pistas: Vec<(Url, tokio::sync::OnceCell<Lista>)>,
    origen: String,
}

pub struct AnimeFuente {
    cliente: Client,
    listas: Mutex<HashMap<String, Arc<Lista>>>,
    fichas: Mutex<HashMap<String, (Instant, Arc<str>)>>,
    consultas: Semaphore,
}

#[derive(Serialize)]
pub struct FichaOnline {
    pub titulo: String,
    pub imagen_url: String,
    pub temporada: String,
    pub duracion: Option<u32>,
    pub numeros: Vec<String>,
}

fn fallo() -> AppError {
    AppError::Upstream("La fuente no entregó un episodio compatible.".into())
}

fn es_cdn(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.domain().is_some_and(|host| {
            CDN.iter()
                .any(|&dominio| host == dominio || host.ends_with(&format!(".{dominio}")))
        })
}

fn valido(id: &str) -> bool {
    (1..=96).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

static SERIE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\{id:"([\w-]+)",external_ids:\{([^}]*)\},title:\{([^}]*)\},format:"#).unwrap()
});
static MAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"mal:\["(\d+)""#).unwrap());
static TITULO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?:english|romaji):"([^"]+)""#).unwrap());
static NUMERO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:[,{;]number:|\.number=)(\d+(?:\.\d+)?)").unwrap());
static PISTA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r#"Origin:"(https://[\w.-]+/?)",Referer:"[^"]*".{0,180}?streams:\[\{url:"([^"]+)",format:"hls""#
).unwrap()
});
static URI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"URI="([^"]+)""#).unwrap());
static GRUPO_AUDIO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?:[:,])AUDIO="([^"]+)""#).unwrap());
static CURSOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"nextCursor:"([A-Za-z0-9_-]+)",hasMore:true"#).unwrap());

fn catalogo(pagina: &str) -> AppResult<Catalogo> {
    let items = pagina.rsplit_once("items:[").ok_or_else(fallo)?.1;
    let (contenido, fin) = items.split_once("],entityItems:").ok_or_else(fallo)?;
    let siguiente = CURSOR.captures(fin).map(|c| c[1].to_owned());
    let series = contenido
        .split("},{id:")
        .enumerate()
        .filter_map(|(i, bloque)| {
            let entrada = if i == 0 {
                bloque.to_owned()
            } else {
                format!("{{id:{bloque}")
            };
            let c = SERIE.captures(&entrada)?;
            let titulo = TITULO.captures_iter(&c[3]).last()?[1].to_owned();
            let mal = MAL.captures(&c[2]).and_then(|m| m[1].parse().ok());
            let dato = |campo: &str| {
                entrada
                    .split_once(campo)?
                    .1
                    .split(',')
                    .next()?
                    .parse::<u32>()
                    .ok()
            };
            let texto = |campo: &str| entrada.split_once(campo)?.1.split('"').next();
            let portada = texto("cover_url:\"")
                .filter(|url| {
                    url.starts_with("https://s4.anilist.co/file/anilistcdn/media/anime/cover/")
                })
                .map(str::to_owned);
            let estado = match texto("status:\"") {
                Some("FINISHED") => "Finalizado",
                Some("RELEASING") => "En emisión",
                Some("NOT_YET_RELEASED") => "Próximamente",
                Some("HIATUS") => "En pausa",
                Some("CANCELLED") => "Cancelado",
                _ => "",
            };
            Some(Serie {
                id: c[1].to_owned(),
                titulo,
                mal,
                portada,
                estado,
                formato: texto("format:\"")
                    .unwrap_or("")
                    .replace("MOVIE", "Película"),
                episodios: dato("episode_count:").or_else(|| dato(",sub:")),
                anio: dato("season_year:"),
                puntuacion: dato("average_score:").map(|p| p as f32 / 10.0),
            })
        })
        .collect();
    Ok(Catalogo { series, siguiente })
}

impl AnimeFuente {
    pub fn nuevo() -> Result<Self, reqwest::Error> {
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let cliente = Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36")
            .redirect(reqwest::redirect::Policy::custom(|paso| {
                if paso.previous().len() < 4 && paso.previous().first().is_some_and(|u| u.origin() == paso.url().origin()) {
                    paso.follow()
                } else {
                    paso.stop()
                }
            }))
            .https_only(true)
            .timeout(Duration::from_secs(18))
            .connect_timeout(Duration::from_secs(6))
            .build()?;
        Ok(Self {
            cliente,
            listas: Mutex::default(),
            fichas: Mutex::default(),
            consultas: Semaphore::new(6),
        })
    }

    async fn texto(&self, peticion: reqwest::RequestBuilder) -> AppResult<String> {
        let _turno = self
            .consultas
            .try_acquire()
            .map_err(|_| AppError::TooManyRequests)?;
        let mut r = peticion.send().await.map_err(|e| {
            tracing::warn!(error = ?e.without_url(), "Error al consultar la fuente");
            fallo()
        })?;
        if !r.status().is_success() {
            tracing::warn!(status = %r.status(), "No se pudo consultar el catálogo o la lista HLS");
            return Err(fallo());
        }
        let mut datos = Vec::new();
        while let Some(parte) = r.chunk().await.map_err(|_| fallo())? {
            if datos.len() + parte.len() > 5_000_000 {
                return Err(fallo());
            }
            datos.extend_from_slice(&parte);
        }
        String::from_utf8(datos).map_err(|_| fallo())
    }

    pub async fn buscar(&self, titulo: &str) -> AppResult<Vec<Serie>> {
        Ok(self.explorar(titulo, "", "").await?.series)
    }

    pub async fn explorar(&self, titulo: &str, estado: &str, cursor: &str) -> AppResult<Catalogo> {
        let q = titulo.trim();
        if q.len() > 480
            || cursor.len() > 2048
            || !cursor
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        {
            return Err(AppError::BadRequest("Indique un título.".into()));
        }
        let estado = match estado {
            "En emisión" => "RELEASING",
            "Finalizado" => "FINISHED",
            "Próximamente" => "NOT_YET_RELEASED",
            _ => "",
        };
        let mut req = self.cliente.get(format!("{BASE}/search"));
        for (campo, valor) in [("q", q), ("status", estado), ("cursor", cursor)] {
            if !valor.is_empty() {
                req = req.query(&[(campo, valor)]);
            }
        }
        catalogo(&self.texto(req).await?)
    }

    async fn ficha(&self, id: &str, ep: &str) -> AppResult<Arc<str>> {
        if !valido(id)
            || ep.len() > 10
            || ep.is_empty()
            || !ep
                .split('.')
                .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            || ep.matches('.').count() > 1
        {
            return Err(AppError::NotFound);
        }
        let clave = format!("{id}.{ep}");
        if let Some((_, pagina)) = self
            .fichas
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&clave)
            .filter(|(t, _)| t.elapsed() < Duration::from_secs(300))
        {
            return Ok(pagina.clone());
        }
        let pagina: Arc<str> = self
            .texto(self.cliente.get(format!("{BASE}/watch/{id}/x?ep={ep}")))
            .await?
            .into();
        if pagina.len() < 1_000_000 && pagina.contains("data:{media:") {
            let mut cache = self.fichas.lock().unwrap_or_else(|e| e.into_inner());
            if cache.len() >= 24 {
                if let Some(vieja) = cache
                    .iter()
                    .min_by_key(|(_, v)| v.0)
                    .map(|(k, _)| k.clone())
                {
                    cache.remove(&vieja);
                }
            }
            cache.insert(clave, (Instant::now(), pagina.clone()));
        }
        Ok(pagina)
    }

    pub async fn episodios(&self, id: &str) -> AppResult<Vec<String>> {
        Ok(self.detalle(id).await?.numeros)
    }

    pub async fn detalle(&self, id: &str) -> AppResult<FichaOnline> {
        let pagina = self.ficha(id, "1").await?;
        let media = pagina
            .split_once(&format!("data:{{media:{{id:\"{id}\""))
            .ok_or_else(fallo)?
            .1;
        let titulos = media
            .split_once("title:{")
            .and_then(|(_, s)| s.split_once('}'))
            .ok_or_else(fallo)?
            .0;
        let titulo = TITULO.captures_iter(titulos).last().ok_or_else(fallo)?[1].to_owned();
        let imagen_url = media
            .split_once("coverImage:{")
            .and_then(|(_, s)| s.split_once('}'))
            .and_then(|(urls, _)| {
                urls.split('"').find(|url| {
                    url.starts_with("https://s4.anilist.co/file/anilistcdn/media/anime/cover/")
                })
            })
            .unwrap_or("/static/img/placeholder.svg")
            .to_owned();
        let numero = |campo: &str| {
            media
                .split_once(campo)?
                .1
                .split(',')
                .next()?
                .parse::<u32>()
                .ok()
        };
        let temporada = numero("seasonYear:")
            .map(|a| a.to_string())
            .unwrap_or_default();
        let mut eps: Vec<String> = NUMERO
            .captures_iter(&pagina)
            .map(|c| c[1].to_owned())
            .collect();
        eps.sort_by(|a, b| {
            a.parse::<f64>()
                .unwrap_or_default()
                .total_cmp(&b.parse().unwrap_or_default())
        });
        eps.dedup();
        Ok(FichaOnline {
            titulo,
            imagen_url,
            temporada,
            duracion: numero("duration:"),
            numeros: eps,
        })
    }

    pub async fn por_titulo(
        &self,
        titulo: &str,
        mal: Option<i64>,
        ep: i64,
        ligera: bool,
    ) -> AppResult<String> {
        let resultados = self.buscar(titulo).await?;
        let serie = resultados
            .iter()
            .find(|s| mal.is_some() && s.mal == mal)
            .or_else(|| {
                resultados
                    .iter()
                    .find(|s| s.titulo.eq_ignore_ascii_case(titulo))
            })
            .ok_or_else(fallo)?;
        self.resolver(&serie.id, &ep.to_string(), ligera).await
    }

    fn pedir(&self, url: Url, origen: &str) -> AppResult<reqwest::RequestBuilder> {
        if !es_cdn(&url) {
            return Err(fallo());
        }
        Ok(self
            .cliente
            .get(url)
            .header("Origin", origen)
            .header("Referer", format!("{origen}/")))
    }

    async fn lista(&self, url: Url, origen: &str, clave: &str, ligera: bool) -> AppResult<Lista> {
        let mut base = url;
        let mut texto = self.texto(self.pedir(base.clone(), origen)?).await?;
        if texto.contains("#EXT-X-STREAM-INF:") {
            // Algunos proveedores usan duraciones distintas por calidad. Elegir
            // por resolución, sin mezclar índices de fragmentos entre variantes.
            let mut variantes = Vec::new();
            let mut lineas = texto.lines().map(str::trim).filter(|l| !l.is_empty());
            while let Some(linea) = lineas.next() {
                if !linea.starts_with("#EXT-X-STREAM-INF:") {
                    continue;
                }
                let altura = linea
                    .split_once("RESOLUTION=")
                    .and_then(|(_, s)| s.split_once('x'))
                    .and_then(|(_, s)| s.split(',').next()?.parse::<u32>().ok())
                    .unwrap_or(0);
                if let Some(ruta) = lineas.next().filter(|s| !s.starts_with('#')) {
                    variantes.push((altura, ruta, linea));
                }
            }
            variantes.sort_by_key(|v| v.0);
            let (_, variante, atributos) = if ligera {
                variantes.first()
            } else {
                variantes.last()
            }
            .ok_or_else(fallo)?;
            if let Some(grupo) = GRUPO_AUDIO.captures(atributos) {
                return maestra(&texto, &base, origen, clave, &grupo[1], atributos, variante);
            }
            base = base.join(variante).map_err(|_| fallo())?;
            texto = self.texto(self.pedir(base.clone(), origen)?).await?;
        }
        convertir(&texto, &base, origen, clave)
    }

    pub async fn resolver(&self, id: &str, ep: &str, ligera: bool) -> AppResult<String> {
        let clave = format!("{id}.{ep}.{}", if ligera { "sd" } else { "hd" });
        if let Some(lista) = self.obtener(&clave) {
            return Ok(lista.texto.clone());
        }
        let pagina = self.ficha(id, ep).await?;
        if !NUMERO.captures_iter(&pagina).any(|c| &c[1] == ep) {
            return Err(AppError::NotFound);
        }
        // Orden de pistas de ani-cli.
        for tipo in ["ssub", "sub"] {
            let Some((_, pistas)) = pagina.split_once(&format!("{{track:\"{tipo}\"")) else {
                continue;
            };
            let pistas = pistas.split("{track:").next().unwrap_or_default();
            for pista in PISTA.captures_iter(pistas).take(3) {
                let Ok(url) = Url::parse(&pista[2]) else {
                    continue;
                };
                let origen = pista[1].trim_end_matches('/');
                if let Ok(lista) = self.lista(url, origen, &clave, ligera).await {
                    let lista = Arc::new(lista);
                    let mut cache = self.listas.lock().unwrap_or_else(|e| e.into_inner());
                    cache.retain(|_, l| l.creada.elapsed() < VIGENCIA);
                    if cache.len() >= 64 {
                        if let Some(antigua) = cache
                            .iter()
                            .min_by_key(|(_, l)| l.creada)
                            .map(|(k, _)| k.clone())
                        {
                            cache.remove(&antigua);
                        }
                    }
                    cache.insert(clave, lista.clone());
                    return Ok(lista.texto.clone());
                }
            }
        }
        Err(fallo())
    }

    fn obtener(&self, clave: &str) -> Option<Arc<Lista>> {
        self.listas
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(clave)
            .filter(|l| l.creada.elapsed() < VIGENCIA)
            .cloned()
    }

    pub async fn pista(&self, clave: &str, pista: usize) -> AppResult<String> {
        let lista = self.obtener(clave).ok_or(AppError::NotFound)?;
        let (url, cache) = lista.pistas.get(pista).ok_or(AppError::NotFound)?;
        let contenido = cache
            .get_or_try_init(|| async {
                let texto = self.texto(self.pedir(url.clone(), &lista.origen)?).await?;
                convertir(&texto, url, &lista.origen, &format!("{clave}.p{pista}"))
            })
            .await?;
        Ok(contenido.texto.clone())
    }

    pub async fn recurso(&self, clave: &str, indice: usize) -> AppResult<reqwest::Response> {
        let (raiz, pista) = match clave.rsplit_once(".p") {
            Some((raiz, n)) => (
                raiz,
                Some(n.parse::<usize>().map_err(|_| AppError::NotFound)?),
            ),
            None => (clave, None),
        };
        let lista = self.obtener(raiz).ok_or(AppError::NotFound)?;
        let contenido = match pista {
            Some(n) => lista
                .pistas
                .get(n)
                .and_then(|(_, cache)| cache.get())
                .ok_or(AppError::NotFound)?,
            None => &lista,
        };
        let url = contenido.recursos.get(indice).ok_or(AppError::NotFound)?;
        let r = self
            .pedir(url.clone(), &lista.origen)?
            .send()
            .await
            .map_err(|_| fallo())?;
        if !r.status().is_success() {
            return Err(fallo());
        }
        Ok(r)
    }
}

// Mantener juntos el vídeo elegido y su grupo de audio. El navegador pide
// únicamente las listas que va a reproducir, incluso si hay muchos idiomas.
fn maestra(
    texto: &str,
    base: &Url,
    origen: &str,
    clave: &str,
    grupo: &str,
    atributos: &str,
    variante: &str,
) -> AppResult<Lista> {
    let mut pistas = Vec::new();
    let mut registrar = |ruta: &str| -> AppResult<String> {
        let url = base.join(ruta).map_err(|_| fallo())?;
        if !es_cdn(&url) || pistas.len() >= 65 {
            return Err(fallo());
        }
        let indice = pistas.len();
        pistas.push((url, tokio::sync::OnceCell::new()));
        Ok(format!("/pista/{clave}/{indice}"))
    };
    let video = registrar(variante)?;
    let mut salida = String::from("#EXTM3U\n#EXT-X-VERSION:6\n");
    let id = format!("GROUP-ID=\"{grupo}\"");
    for linea in texto
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("#EXT-X-MEDIA:") && l.contains("TYPE=AUDIO") && l.contains(&id))
    {
        if let Some(uri) = URI.captures(linea).and_then(|c| c.get(1)) {
            let local = registrar(uri.as_str())?;
            salida.push_str(&linea.replacen(uri.as_str(), &local, 1));
        } else {
            salida.push_str(linea);
        }
        salida.push('\n');
    }
    if !salida.contains("#EXT-X-MEDIA:") {
        return Err(fallo());
    }
    salida.push_str(&format!("{atributos}\n{video}\n"));
    Ok(Lista {
        creada: Instant::now(),
        texto: salida,
        recursos: Vec::new(),
        pistas,
        origen: origen.to_owned(),
    })
}

// Solo se exponen índices de la lista validada, nunca una URL elegida por el navegador.
fn convertir(texto: &str, base: &Url, origen: &str, clave: &str) -> AppResult<Lista> {
    if !texto.starts_with("#EXTM3U") || !texto.contains("#EXTINF:") || texto.len() > 512_000 {
        return Err(fallo());
    }
    let mut recursos = Vec::new();
    let mut registrar = |ruta: &str| -> AppResult<String> {
        let url = base.join(ruta).map_err(|_| fallo())?;
        if !es_cdn(&url) || recursos.len() >= 5000 {
            return Err(fallo());
        }
        let indice = recursos.len();
        recursos.push(url);
        Ok(format!("/media/{clave}/{indice}"))
    };
    let mut salida = String::new();
    for linea in texto.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if !linea.starts_with('#') {
            salida.push_str(&registrar(linea)?);
        } else if linea.contains("URI=") {
            let ruta = URI
                .captures(linea)
                .and_then(|c| c.get(1))
                .ok_or_else(fallo)?;
            salida.push_str(&linea.replacen(ruta.as_str(), &registrar(ruta.as_str())?, 1));
        } else {
            salida.push_str(linea);
        }
        salida.push('\n');
    }
    Ok(Lista {
        creada: Instant::now(),
        texto: salida,
        recursos,
        pistas: Vec::new(),
        origen: origen.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conserva_solo_el_audio_del_video_elegido() {
        let base = Url::parse("https://video.keeply.top/serie/index.m3u8").unwrap();
        let texto = "#EXTM3U\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"a\",NAME=\"JP\",URI=\"ja.m3u8\"\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"a\",NAME=\"ES\",URI=\"es.m3u8\"\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"b\",NAME=\"EN\",URI=\"en.m3u8\"";
        let lista = maestra(
            texto,
            &base,
            "",
            "s.1.sd",
            "a",
            "#EXT-X-STREAM-INF:BANDWIDTH=123,AUDIO=\"a\"",
            "sd.m3u8",
        )
        .unwrap();
        assert_eq!(lista.pistas.len(), 3);
        assert_eq!(lista.pistas[0].0.path(), "/serie/sd.m3u8");
        assert_eq!(lista.pistas[2].0.path(), "/serie/es.m3u8");
        assert!(lista.texto.contains("NAME=\"ES\",URI=\"/pista/s.1.sd/2\""));
        assert!(!lista.texto.contains(".m3u8"));
        assert!(lista.texto.ends_with("/pista/s.1.sd/0\n"));
    }

    #[test]
    fn conserva_tiempos_y_resuelve_fragmentos_relativos() {
        let base = Url::parse("https://video.keeply.top/serie/index.m3u8").unwrap();
        let texto =
            "#EXTM3U\n#EXT-X-MAP:URI=\"init.mp4\"\n#EXTINF:9.5,\nseccion/1.m4s\n#EXT-X-ENDLIST";
        let lista = convertir(texto, &base, "", "serie.2").unwrap();
        assert_eq!(lista.recursos[1].path(), "/serie/seccion/1.m4s");
        assert!(lista.texto.contains("URI=\"/media/serie.2/0\""));
        assert!(lista.texto.contains("#EXTINF:9.5,\n/media/serie.2/1"));
    }

    #[test]
    fn un_aviso_html_no_es_un_episodio() {
        let base = Url::parse("https://video.keeply.top/serie/index.m3u8").unwrap();
        assert!(convertir("<html>Sin episodio</html>", &base, "", "serie.2").is_err());
    }
}
