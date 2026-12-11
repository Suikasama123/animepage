use std::{collections::BTreeSet, time::Duration};

use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    Form, Json,
};
use serde::Deserialize;
use sqlx::{Row, SqlitePool};
use tower_sessions::Session;

use crate::{
    error::{AppError, AppResult},
    models::{Anime, EntradaLista, Episodio},
    security::{
        auditar, flash, ip_cliente, limpiar_texto, requerir_rol, requerir_usuario, usuario_actual,
        validar_csrf,
    },
    state::AppState,
    templates::{base, combinar, render},
};

const POR_PAGINA: i64 = 12;
const ESTADOS_LISTA: &[&str] = &["viendo", "pendiente", "completado", "abandonado"];
const DIAS: &[&str] = &[
    "Lunes",
    "Martes",
    "Miércoles",
    "Jueves",
    "Viernes",
    "Sábado",
    "Domingo",
];

#[derive(Debug, Deserialize)]
pub struct CarteleraQuery {
    pub q: Option<String>,
    pub genero: Option<String>,
    pub estado: Option<String>,
    pub dia: Option<String>,
    pub pagina: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct ListaForm {
    pub estado: String,
    pub csrf_token: String,
    pub volver: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ProgresoForm {
    pub numero: i64,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct CsrfForm {
    pub csrf_token: String,
}

fn escapar_like(texto: &str) -> String {
    texto
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

async fn generos(pool: &SqlitePool) -> AppResult<Vec<String>> {
    let filas = sqlx::query("SELECT generos FROM anime WHERE activo = 1")
        .fetch_all(pool)
        .await?;
    let mut conjunto = BTreeSet::new();
    for fila in filas {
        let texto: String = fila.get("generos");
        for genero in texto.split(',') {
            let genero = genero.trim();
            if !genero.is_empty() {
                conjunto.insert(genero.to_string());
            }
        }
    }
    Ok(conjunto.into_iter().collect())
}

async fn anime_por_id(pool: &SqlitePool, id: i64) -> AppResult<Anime> {
    let fila = sqlx::query("SELECT * FROM anime WHERE id = ? AND activo = 1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Anime::desde_fila(&fila))
}

async fn episodios(pool: &SqlitePool, anime_id: i64) -> AppResult<Vec<Episodio>> {
    let filas = sqlx::query("SELECT * FROM episodios WHERE anime_id = ? ORDER BY numero")
        .bind(anime_id)
        .fetch_all(pool)
        .await?;
    Ok(filas.iter().map(Episodio::desde_fila).collect())
}

async fn entrada_lista(
    pool: &SqlitePool,
    usuario_id: i64,
    anime_id: i64,
) -> AppResult<Option<EntradaLista>> {
    let fila = sqlx::query(
        "SELECT a.*, l.estado AS lista_estado, l.progreso,
                l.actualizado_en AS lista_actualizado
         FROM mi_lista l JOIN anime a ON a.id = l.anime_id
         WHERE l.usuario_id = ? AND l.anime_id = ?",
    )
    .bind(usuario_id)
    .bind(anime_id)
    .fetch_optional(pool)
    .await?;
    Ok(fila.map(|fila| EntradaLista {
        anime: Anime::desde_fila(&fila),
        estado: fila.get("lista_estado"),
        progreso: fila.get("progreso"),
        actualizado_en: fila.get("lista_actualizado"),
    }))
}

pub fn comando_ani_cli(titulo: &str) -> String {
    format!("ani-cli '{}'", titulo.replace('\'', "'\\''"))
}

async fn recomendados(pool: &SqlitePool, anime: &Anime) -> AppResult<Vec<Anime>> {
    let primero = anime.generos_lista().first().copied().unwrap_or("");
    if primero.is_empty() {
        return Ok(Vec::new());
    }
    let filas = sqlx::query(
        "SELECT * FROM anime
         WHERE activo = 1 AND id <> ? AND generos LIKE ?
         ORDER BY puntuacion DESC LIMIT 4",
    )
    .bind(anime.id)
    .bind(format!("%{}%", escapar_like(primero)))
    .fetch_all(pool)
    .await?;
    Ok(filas.iter().map(Anime::desde_fila).collect())
}

// ---------------------------------------------------------------------------
// Inicio y cartelera
// ---------------------------------------------------------------------------

pub async fn inicio(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let usuario = usuario_actual(&state, &session).await?;
    let destacado = sqlx::query(
        "SELECT * FROM anime WHERE activo = 1 ORDER BY destacado DESC, puntuacion DESC LIMIT 1",
    )
    .fetch_optional(&state.pool)
    .await?
    .map(|fila| Anime::desde_fila(&fila));

    let en_emision = sqlx::query(
        "SELECT * FROM anime WHERE activo = 1 AND estado = 'En emisión'
         ORDER BY puntuacion DESC LIMIT 8",
    )
    .fetch_all(&state.pool)
    .await?
    .iter()
    .map(Anime::desde_fila)
    .collect::<Vec<_>>();

    let top = sqlx::query(
        "SELECT * FROM anime WHERE activo = 1 AND puntuacion > 0
         ORDER BY puntuacion DESC LIMIT 8",
    )
    .fetch_all(&state.pool)
    .await?
    .iter()
    .map(Anime::desde_fila)
    .collect::<Vec<_>>();

    let continuar = if let Some(usuario) = &usuario {
        sqlx::query(
            "SELECT a.*, l.estado AS lista_estado, l.progreso,
                    l.actualizado_en AS lista_actualizado
             FROM mi_lista l JOIN anime a ON a.id = l.anime_id
             WHERE l.usuario_id = ? AND l.estado IN ('viendo', 'pendiente')
             ORDER BY l.actualizado_en DESC LIMIT 4",
        )
        .bind(usuario.id)
        .fetch_all(&state.pool)
        .await?
        .iter()
        .map(|fila| EntradaLista {
            anime: Anime::desde_fila(fila),
            estado: fila.get("lista_estado"),
            progreso: fila.get("progreso"),
            actualizado_en: fila.get("lista_actualizado"),
        })
        .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    let agenda = sqlx::query(
        "SELECT * FROM anime
         WHERE activo = 1 AND estado = 'En emisión' AND dia_emision <> ''
         ORDER BY CASE dia_emision
             WHEN 'Lunes' THEN 1 WHEN 'Martes' THEN 2 WHEN 'Miércoles' THEN 3
             WHEN 'Jueves' THEN 4 WHEN 'Viernes' THEN 5 WHEN 'Sábado' THEN 6
             ELSE 7 END, titulo",
    )
    .fetch_all(&state.pool)
    .await?
    .iter()
    .map(Anime::desde_fila)
    .collect::<Vec<_>>();

    let total_anime: i64 = sqlx::query("SELECT COUNT(*) AS n FROM anime WHERE activo = 1")
        .fetch_one(&state.pool)
        .await?
        .get("n");
    let total_episodios: i64 = sqlx::query(
        "SELECT COUNT(*) AS n FROM episodios e JOIN anime a ON a.id = e.anime_id
         WHERE a.activo = 1",
    )
    .fetch_one(&state.pool)
    .await?
    .get("n");

    let base = base(&state, &session, usuario.as_ref()).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "destacado": destacado,
            "en_emision": en_emision,
            "top": top,
            "continuar": continuar,
            "agenda": agenda,
            "dias": DIAS,
            "total_anime": total_anime,
            "total_episodios": total_episodios,
            "comando_destacado": destacado.as_ref().map(|a| comando_ani_cli(&a.titulo)),
        }),
    );
    Ok(render(&state, "anime/inicio.html", contexto)?.into_response())
}

pub async fn cartelera(
    State(state): State<AppState>,
    session: Session,
    Query(query): Query<CarteleraQuery>,
) -> AppResult<Response> {
    let usuario = usuario_actual(&state, &session).await?;
    let busqueda = limpiar_texto(query.q.as_deref().unwrap_or(""), 80, false);
    let genero = limpiar_texto(query.genero.as_deref().unwrap_or(""), 40, false);
    let estado = match query.estado.as_deref().unwrap_or("") {
        "En emisión" => "En emisión".to_string(),
        "Finalizado" => "Finalizado".to_string(),
        "Próximamente" => "Próximamente".to_string(),
        _ => String::new(),
    };
    let dia = limpiar_texto(query.dia.as_deref().unwrap_or(""), 20, false);
    let pagina = query.pagina.unwrap_or(1).clamp(1, 10_000);
    let patron = if busqueda.is_empty() {
        "%".to_string()
    } else {
        format!("%{}%", escapar_like(&busqueda))
    };

    let total: i64 = sqlx::query(
        "SELECT COUNT(*) AS n FROM anime
         WHERE activo = 1
           AND (titulo LIKE ? ESCAPE '\\' OR titulo_ingles LIKE ? ESCAPE '\\'
                OR sinopsis LIKE ? ESCAPE '\\' OR estudio LIKE ? ESCAPE '\\')
           AND (? = '' OR generos LIKE ?)
           AND (? = '' OR estado = ?)
           AND (? = '' OR dia_emision = ?)",
    )
    .bind(&patron)
    .bind(&patron)
    .bind(&patron)
    .bind(&patron)
    .bind(&genero)
    .bind(format!("%{}%", escapar_like(&genero)))
    .bind(&estado)
    .bind(&estado)
    .bind(&dia)
    .bind(&dia)
    .fetch_one(&state.pool)
    .await?
    .get("n");

    let filas = sqlx::query(
        "SELECT * FROM anime
         WHERE activo = 1
           AND (titulo LIKE ? ESCAPE '\\' OR titulo_ingles LIKE ? ESCAPE '\\'
                OR sinopsis LIKE ? ESCAPE '\\' OR estudio LIKE ? ESCAPE '\\')
           AND (? = '' OR generos LIKE ?)
           AND (? = '' OR estado = ?)
           AND (? = '' OR dia_emision = ?)
         ORDER BY destacado DESC, estado = 'En emisión' DESC, puntuacion DESC
         LIMIT ? OFFSET ?",
    )
    .bind(&patron)
    .bind(&patron)
    .bind(&patron)
    .bind(&patron)
    .bind(&genero)
    .bind(format!("%{}%", escapar_like(&genero)))
    .bind(&estado)
    .bind(&estado)
    .bind(&dia)
    .bind(&dia)
    .bind(POR_PAGINA)
    .bind((pagina - 1) * POR_PAGINA)
    .fetch_all(&state.pool)
    .await?;
    let animes: Vec<Anime> = filas.iter().map(Anime::desde_fila).collect();
    let paginas = ((total + POR_PAGINA - 1) / POR_PAGINA).max(1);

    let base = base(&state, &session, usuario.as_ref()).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "animes": animes,
            "generos": generos(&state.pool).await?,
            "dias": DIAS,
            "busqueda": busqueda,
            "genero": genero,
            "estado": estado,
            "dia": dia,
            "pagina": pagina,
            "paginas": paginas,
            "total": total,
        }),
    );
    Ok(render(&state, "anime/cartelera.html", contexto)?.into_response())
}

pub async fn como_ver(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let usuario = usuario_actual(&state, &session).await?;
    let base = base(&state, &session, usuario.as_ref()).await?;
    Ok(render(&state, "anime/como_ver.html", base)?.into_response())
}

pub async fn detalle(
    State(state): State<AppState>,
    session: Session,
    Path(anime_id): Path<i64>,
) -> AppResult<Response> {
    let usuario = usuario_actual(&state, &session).await?;
    let anime = anime_por_id(&state.pool, anime_id).await?;
    let capitulos = episodios(&state.pool, anime.id).await?;
    let entrada = match &usuario {
        Some(usuario) => entrada_lista(&state.pool, usuario.id, anime.id).await?,
        None => None,
    };
    let relacionados = recomendados(&state.pool, &anime).await?;
    let base = base(&state, &session, usuario.as_ref()).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "anime": anime,
            "episodios": capitulos,
            "entrada": entrada,
            "relacionados": relacionados,
            "comando": comando_ani_cli(&anime.titulo),
            "estados_lista": ESTADOS_LISTA,
        }),
    );
    Ok(render(&state, "anime/detalle.html", contexto)?.into_response())
}

pub async fn reproductor(
    State(state): State<AppState>,
    session: Session,
    Path((anime_id, numero)): Path<(i64, i64)>,
) -> AppResult<Response> {
    let usuario = usuario_actual(&state, &session).await?;
    let anime = anime_por_id(&state.pool, anime_id).await?;
    let fila = sqlx::query("SELECT * FROM episodios WHERE anime_id = ? AND numero = ?")
        .bind(anime.id)
        .bind(numero)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)?;
    let episodio = Episodio::desde_fila(&fila);
    let anterior = (numero > 1).then_some(numero - 1);
    let siguiente = (numero < anime.episodios).then_some(numero + 1);
    let entrada = match &usuario {
        Some(usuario) => entrada_lista(&state.pool, usuario.id, anime.id).await?,
        None => None,
    };
    // La resolución real ocurre cuando el navegador pide /stream. Así la ficha
    // del episodio responde de inmediato y el video muestra su propio progreso.
    let stream_disponible = !anime.fuente_id.trim().is_empty() && episodio.numero > 0;
    let base = base(&state, &session, usuario.as_ref()).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "anime": anime,
            "episodio": episodio,
            "anterior": anterior,
            "siguiente": siguiente,
            "entrada": entrada,
            "comando": comando_ani_cli(&anime.titulo),
            "stream_disponible": stream_disponible,
        }),
    );
    Ok(render(&state, "anime/reproductor.html", contexto)?.into_response())
}

/// Transmite el MP4 del episodio a través del mismo origen.
///
/// Se conserva el encabezado `Range` para que el navegador pueda buscar
/// dentro del video sin descargarlo completo.
pub async fn stream_episodio(
    State(state): State<AppState>,
    Path((anime_id, numero)): Path<(i64, i64)>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let anime = anime_por_id(&state.pool, anime_id).await?;
    let existe = sqlx::query("SELECT 1 FROM episodios WHERE anime_id = ? AND numero = ?")
        .bind(anime.id)
        .bind(numero)
        .fetch_optional(&state.pool)
        .await?
        .is_some();
    if !existe {
        return Err(AppError::NotFound);
    }

    // El streaming es público, pero se limita por IP para reducir el abuso de
    // ancho de banda sin afectar la reproducción normal (incluidos los saltos).
    let ip = ip_cliente(&headers, state.config.trust_proxy);
    if !state
        .limite
        .permitir(&format!("stream:{ip}"), 240, Duration::from_secs(60))
    {
        return Err(AppError::TooManyRequests);
    }

    let rango = headers
        .get(header::RANGE)
        .and_then(|valor| valor.to_str().ok())
        .map(str::to_string);

    // La URL del MP4 es temporal: si la fuente la rechaza se descarta la caché
    // y se resuelve otra vez una sola vez antes de rendirse.
    let mut ultimo_error = String::from("no se pudo abrir el video");
    let mut upstream = None;
    for intento in 0..2 {
        let urls = match state
            .fuente
            .resolver(&anime.fuente_id, &anime.titulo, numero)
            .await
        {
            Ok(urls) => urls,
            Err(error) => {
                ultimo_error = error;
                continue;
            }
        };
        match state.fuente.abrir_flujo(&urls, rango.clone()).await {
            Ok(respuesta) if respuesta.status().is_success() => {
                upstream = Some(respuesta);
                break;
            }
            Ok(respuesta) => {
                ultimo_error = format!("la fuente respondió {}", respuesta.status().as_u16());
            }
            Err(error) => ultimo_error = error,
        }
        if intento == 0 {
            state.fuente.invalidar(&anime.fuente_id, numero);
        }
    }
    let upstream = upstream.ok_or(AppError::Upstream(ultimo_error))?;
    let estado = upstream.status();

    let mut cabeceras = Vec::new();
    for nombre in [
        header::CONTENT_TYPE,
        header::CONTENT_LENGTH,
        header::CONTENT_RANGE,
        header::ACCEPT_RANGES,
        header::CACHE_CONTROL,
        header::LAST_MODIFIED,
        header::ETAG,
    ] {
        if let Some(valor) = upstream.headers().get(&nombre) {
            cabeceras.push((nombre, valor.clone()));
        }
    }

    let mut respuesta = Response::new(Body::from_stream(upstream.bytes_stream()));
    *respuesta.status_mut() = estado;
    let destino = respuesta.headers_mut();
    for (nombre, valor) in cabeceras {
        destino.insert(nombre, valor);
    }
    if !destino.contains_key(header::CONTENT_TYPE) {
        destino.insert(header::CONTENT_TYPE, HeaderValue::from_static("video/mp4"));
    }
    if !destino.contains_key(header::ACCEPT_RANGES) {
        destino.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    }
    if estado == StatusCode::PARTIAL_CONTENT && !destino.contains_key(header::CONTENT_RANGE) {
        destino.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    Ok(respuesta)
}

pub async fn marcar_progreso(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(anime_id): Path<i64>,
    Form(form): Form<ProgresoForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let usuario = requerir_usuario(&state, &session, &format!("/anime/{anime_id}")).await?;
    let anime = anime_por_id(&state.pool, anime_id).await?;
    let existe = sqlx::query("SELECT 1 FROM episodios WHERE anime_id = ? AND numero = ?")
        .bind(anime.id)
        .bind(form.numero)
        .fetch_optional(&state.pool)
        .await?
        .is_some();
    if !existe {
        return Err(AppError::NotFound);
    }

    let completado = form.numero >= anime.episodios;
    let estado = if completado { "completado" } else { "viendo" };
    sqlx::query(
        "INSERT INTO mi_lista (usuario_id, anime_id, estado, progreso, actualizado_en)
         VALUES (?, ?, ?, ?, ?)
         ON CONFLICT(usuario_id, anime_id) DO UPDATE SET
            progreso = MAX(mi_lista.progreso, excluded.progreso),
            estado = CASE WHEN excluded.estado = 'completado' THEN 'completado'
                          ELSE mi_lista.estado END,
            actualizado_en = excluded.actualizado_en",
    )
    .bind(usuario.id)
    .bind(anime.id)
    .bind(estado)
    .bind(form.numero)
    .bind(crate::security::ahora_iso())
    .execute(&state.pool)
    .await?;

    auditar(
        &state,
        Some(&usuario),
        None,
        "anime_progreso",
        "ok",
        Some("anime"),
        Some(&anime.id.to_string()),
        &format!("Episodio {} marcado como visto", form.numero),
        &headers,
    )
    .await;
    flash(&session, "success", "Progreso guardado.").await?;
    if let Some(siguiente) = (form.numero < anime.episodios).then_some(form.numero + 1) {
        Ok(Redirect::to(&format!("/anime/{}/episodio/{siguiente}", anime.id)).into_response())
    } else {
        Ok(Redirect::to(&format!("/anime/{}", anime.id)).into_response())
    }
}

// ---------------------------------------------------------------------------
// Mi lista
// ---------------------------------------------------------------------------

pub async fn mi_lista(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let usuario = requerir_usuario(&state, &session, "/mi-lista").await?;
    let filas = sqlx::query(
        "SELECT a.*, l.estado AS lista_estado, l.progreso,
                l.actualizado_en AS lista_actualizado
         FROM mi_lista l JOIN anime a ON a.id = l.anime_id
         WHERE l.usuario_id = ? ORDER BY l.actualizado_en DESC",
    )
    .bind(usuario.id)
    .fetch_all(&state.pool)
    .await?;
    let entradas: Vec<EntradaLista> = filas
        .iter()
        .map(|fila| EntradaLista {
            anime: Anime::desde_fila(fila),
            estado: fila.get("lista_estado"),
            progreso: fila.get("progreso"),
            actualizado_en: fila.get("lista_actualizado"),
        })
        .collect();
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({ "entradas": entradas, "estados_lista": ESTADOS_LISTA }),
    );
    Ok(render(&state, "anime/mi_lista.html", contexto)?.into_response())
}

pub async fn guardar_lista(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(anime_id): Path<i64>,
    Form(form): Form<ListaForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let usuario = requerir_usuario(&state, &session, &format!("/anime/{anime_id}")).await?;
    if !ESTADOS_LISTA.contains(&form.estado.as_str()) {
        return Err(AppError::BadRequest("Estado de lista inválido.".into()));
    }
    let anime = anime_por_id(&state.pool, anime_id).await?;
    sqlx::query(
        "INSERT INTO mi_lista (usuario_id, anime_id, estado, progreso, actualizado_en)
         VALUES (?, ?, ?, 0, ?)
         ON CONFLICT(usuario_id, anime_id) DO UPDATE SET
            estado = excluded.estado,
            actualizado_en = excluded.actualizado_en",
    )
    .bind(usuario.id)
    .bind(anime.id)
    .bind(&form.estado)
    .bind(crate::security::ahora_iso())
    .execute(&state.pool)
    .await?;
    auditar(
        &state,
        Some(&usuario),
        None,
        "mi_lista",
        "ok",
        Some("anime"),
        Some(&anime.id.to_string()),
        &format!("Estado en mi lista: {}", form.estado),
        &headers,
    )
    .await;
    flash(&session, "success", "Mi lista actualizada.").await?;
    let destino = match form.volver.as_deref() {
        Some("/mi-lista") => "/mi-lista".to_string(),
        _ => format!("/anime/{}", anime.id),
    };
    Ok(Redirect::to(&destino).into_response())
}

pub async fn quitar_lista(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(anime_id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let usuario = requerir_usuario(&state, &session, "/mi-lista").await?;
    sqlx::query("DELETE FROM mi_lista WHERE usuario_id = ? AND anime_id = ?")
        .bind(usuario.id)
        .bind(anime_id)
        .execute(&state.pool)
        .await?;
    flash(&session, "success", "Título retirado de Mi lista.").await?;
    Ok(Redirect::to("/mi-lista").into_response())
}

// ---------------------------------------------------------------------------
// API pública para el cliente de terminal (scripts/nakama-anime)
// ---------------------------------------------------------------------------

pub async fn api_cartelera(State(state): State<AppState>) -> AppResult<Json<serde_json::Value>> {
    let filas = sqlx::query(
        "SELECT id, titulo, titulo_ingles, estado, episodios, dia_emision, temporada,
                anio, puntuacion, estudio, generos, imagen_url
         FROM anime WHERE activo = 1 ORDER BY destacado DESC, puntuacion DESC",
    )
    .fetch_all(&state.pool)
    .await?;
    let animes = filas
        .iter()
        .map(|fila| {
            serde_json::json!({
                "id": fila.get::<i64, _>("id"),
                "titulo": fila.get::<String, _>("titulo"),
                "titulo_ingles": fila.get::<String, _>("titulo_ingles"),
                "estado": fila.get::<String, _>("estado"),
                "episodios": fila.get::<i64, _>("episodios"),
                "dia_emision": fila.get::<String, _>("dia_emision"),
                "temporada": fila.get::<String, _>("temporada"),
                "anio": fila.get::<i64, _>("anio"),
                "puntuacion": fila.get::<f64, _>("puntuacion"),
                "estudio": fila.get::<String, _>("estudio"),
                "generos": fila.get::<String, _>("generos"),
                "imagen_url": fila.get::<String, _>("imagen_url"),
                "comando": comando_ani_cli(&fila.get::<String, _>("titulo")),
            })
        })
        .collect::<Vec<_>>();
    Ok(Json(serde_json::json!({ "animes": animes })))
}

// ---------------------------------------------------------------------------
// Administración de la cartelera
// ---------------------------------------------------------------------------

pub async fn admin_anime(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &headers,
        &["vendedor", "administrador"],
        "/admin/anime",
    )
    .await?;
    let filas = sqlx::query("SELECT * FROM anime ORDER BY destacado DESC, titulo")
        .fetch_all(&state.pool)
        .await?;
    let animes = filas.iter().map(Anime::desde_fila).collect::<Vec<_>>();
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(base, serde_json::json!({ "animes": animes }));
    Ok(render(&state, "admin/anime.html", contexto)?.into_response())
}

pub async fn admin_anime_destacar(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(anime_id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &headers,
        &["vendedor", "administrador"],
        "/admin/anime",
    )
    .await?;
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let fila = sqlx::query("SELECT titulo, destacado FROM anime WHERE id = ?")
        .bind(anime_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)?;
    let titulo: String = fila.get("titulo");
    let nuevo = if fila.get::<i64, _>("destacado") == 1 {
        0
    } else {
        1
    };
    if nuevo == 1 {
        sqlx::query("UPDATE anime SET destacado = 0 WHERE activo = 1")
            .execute(&state.pool)
            .await?;
    }
    sqlx::query("UPDATE anime SET destacado = ?, actualizado_en = ? WHERE id = ?")
        .bind(nuevo)
        .bind(crate::security::ahora_iso())
        .bind(anime_id)
        .execute(&state.pool)
        .await?;
    auditar(
        &state,
        Some(&usuario),
        None,
        "anime_destacado",
        "ok",
        Some("anime"),
        Some(&anime_id.to_string()),
        &format!("{titulo}: destacado={nuevo}"),
        &headers,
    )
    .await;
    flash(&session, "success", "Portada actualizada.").await?;
    Ok(Redirect::to("/admin/anime").into_response())
}

pub async fn admin_anime_estado(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(anime_id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &headers,
        &["vendedor", "administrador"],
        "/admin/anime",
    )
    .await?;
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let fila = sqlx::query("SELECT titulo, activo FROM anime WHERE id = ?")
        .bind(anime_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)?;
    let titulo: String = fila.get("titulo");
    let nuevo = if fila.get::<i64, _>("activo") == 1 {
        0
    } else {
        1
    };
    sqlx::query("UPDATE anime SET activo = ?, actualizado_en = ? WHERE id = ?")
        .bind(nuevo)
        .bind(crate::security::ahora_iso())
        .bind(anime_id)
        .execute(&state.pool)
        .await?;
    auditar(
        &state,
        Some(&usuario),
        None,
        "anime_estado",
        "ok",
        Some("anime"),
        Some(&anime_id.to_string()),
        &format!("{titulo}: activo={nuevo}"),
        &headers,
    )
    .await;
    flash(&session, "success", "Estado del título actualizado.").await?;
    Ok(Redirect::to("/admin/anime").into_response())
}
