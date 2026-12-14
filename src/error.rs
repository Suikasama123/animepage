use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("no autenticado")]
    NoAuth(String),
    #[error("acceso denegado")]
    Forbidden,
    #[error("no encontrado")]
    NotFound,
    #[error("solicitud inválida: {0}")]
    BadRequest(String),
    #[error("conflicto: {0}")]
    Conflict(String),
    #[error("demasiados intentos")]
    TooManyRequests,
    #[error("fuente de video no disponible: {0}")]
    Upstream(String),
    #[error("error interno: {0}")]
    Internal(String),
}

impl AppError {
    pub fn interno<E: std::fmt::Display>(error: E) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self::interno(error)
    }
}

impl From<minijinja::Error> for AppError {
    fn from(error: minijinja::Error) -> Self {
        Self::interno(error)
    }
}

impl From<aes_gcm::Error> for AppError {
    fn from(_: aes_gcm::Error) -> Self {
        Self::Internal("no fue posible procesar datos cifrados".into())
    }
}

impl From<qrcode::types::QrError> for AppError {
    fn from(error: qrcode::types::QrError) -> Self {
        Self::interno(error)
    }
}

pub fn escapar_html(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    for c in texto.chars() {
        match c {
            '&' => salida.push_str("&amp;"),
            '<' => salida.push_str("&lt;"),
            '>' => salida.push_str("&gt;"),
            '"' => salida.push_str("&quot;"),
            '\'' => salida.push_str("&#x27;"),
            _ => salida.push(c),
        }
    }
    salida
}

fn pagina_error(codigo: StatusCode, titulo: &str, mensaje: &str) -> Response {
    let html = format!(
        r#"<!doctype html>
<html lang="es"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{codigo} · AniVerse</title><link rel="stylesheet" href="/static/css/estilos.css"></head>
<body><header class="barra-superior"><div class="contenedor barra-contenido">
<a class="marca" href="/"><span class="marca-icono">A</span><span class="marca-texto">Ani<strong>Verse</strong></span></a>
</div></header><main class="contenedor principal"><section class="tarjeta error-pagina">
<p class="codigo-error">{codigo}</p><h1>{titulo}</h1><p class="texto-suave">{mensaje}</p>
<div class="acciones"><a class="boton" href="/">Volver al catálogo</a></div></section></main></body></html>"#,
        codigo = codigo.as_u16(),
        titulo = escapar_html(titulo),
        mensaje = escapar_html(mensaje),
    );
    (codigo, Html(html)).into_response()
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::NoAuth(destino) => {
                let destino = if destino.starts_with('/') && !destino.starts_with("//") {
                    destino
                } else {
                    "/".to_string()
                };
                Redirect::to(&format!(
                    "/auth/login?next={}",
                    urlencoding::encode(&destino)
                ))
                .into_response()
            }
            AppError::Forbidden => pagina_error(
                StatusCode::FORBIDDEN,
                "Acceso denegado",
                "No tiene permisos para realizar esta acción.",
            ),
            AppError::NotFound => pagina_error(
                StatusCode::NOT_FOUND,
                "Página no encontrada",
                "El recurso solicitado no existe o ya no está disponible.",
            ),
            AppError::BadRequest(mensaje) => {
                pagina_error(StatusCode::BAD_REQUEST, "Solicitud inválida", &mensaje)
            }
            AppError::Conflict(mensaje) => {
                pagina_error(StatusCode::CONFLICT, "Conflicto", &mensaje)
            }
            AppError::TooManyRequests => pagina_error(
                StatusCode::TOO_MANY_REQUESTS,
                "Demasiados intentos",
                "Se superó el límite de intentos. Espere unos minutos antes de volver a probar.",
            ),
            AppError::Upstream(detalle) => {
                tracing::warn!("Fuente de video: {detalle}");
                pagina_error(
                    StatusCode::BAD_GATEWAY,
                    "Video no disponible",
                    "La fuente del episodio no respondió. Vuelva a intentarlo o busque la temporada en el catálogo en línea.",
                )
            }
            AppError::Internal(detalle) => {
                tracing::error!("Error interno: {detalle}");
                pagina_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Error interno",
                    "Ocurrió un error inesperado. El evento fue registrado para su revisión.",
                )
            }
        }
    }
}
