use std::net::SocketAddr;
use std::sync::Arc;

use axum::{
    extract::{DefaultBodyLimit, Request},
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;
use tower_sessions::{cookie::Key, cookie::SameSite, Expiry, MemoryStore, SessionManagerLayer};

use aniverse::config::Config;
use aniverse::state::{AppState, RateLimiter};
use aniverse::{db, routes, templates};

async fn cabeceras_seguridad(
    axum::extract::State(state): axum::extract::State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    // Redirección a HTTPS cuando la aplicación corre detrás de un proxy TLS.
    if state.config.force_https {
        let es_seguro = request
            .headers()
            .get("x-forwarded-proto")
            .and_then(|valor| valor.to_str().ok())
            .map(|valor| valor.eq_ignore_ascii_case("https"))
            .unwrap_or(false);
        if !es_seguro {
            let host = request
                .headers()
                .get(header::HOST)
                .and_then(|valor| valor.to_str().ok())
                .unwrap_or("localhost");
            let destino = format!(
                "https://{host}{}",
                request
                    .uri()
                    .path_and_query()
                    .map(|pq| pq.as_str())
                    .unwrap_or("/")
            );
            if let Ok(destino) = HeaderValue::from_str(&destino) {
                return (
                    StatusCode::PERMANENT_REDIRECT,
                    [(header::LOCATION, destino)],
                )
                    .into_response();
            }
        }
    }

    let mut response = next.run(request).await;
    let es_html = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|valor| valor.to_str().ok())
        .map(|valor| valor.starts_with("text/html"))
        .unwrap_or(false);
    let cabeceras = response.headers_mut();
    if es_html {
        cabeceras.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }

    cabeceras.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    cabeceras.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    cabeceras.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    cabeceras.insert(
        header::HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=(), payment=()"),
    );
    cabeceras.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; img-src 'self' data: https://s4.anilist.co; media-src 'self' blob:; style-src 'self'; \
             script-src 'self'; worker-src 'self' blob:; object-src 'none'; base-uri 'none'; form-action 'self'; \
             frame-ancestors 'none'",
        ),
    );
    cabeceras.insert(
        header::HeaderName::from_static("cross-origin-opener-policy"),
        HeaderValue::from_static("same-origin"),
    );
    if state.config.use_tls || state.config.force_https {
        cabeceras.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }
    response
}

fn construir_router(state: AppState, clave_firma: Key) -> Router {
    let sesiones = SessionManagerLayer::new(MemoryStore::default())
        .with_name("aniverse_sesion")
        .with_secure(state.config.cookie_secure)
        .with_http_only(true)
        .with_same_site(SameSite::Lax)
        .with_expiry(Expiry::OnInactivity(time::Duration::minutes(
            state.config.session_minutes,
        )))
        .with_signed(clave_firma);

    Router::new()
        // Cartelera de anime (sección principal)
        .route("/", get(routes::anime::inicio))
        .route("/api/online", get(routes::anime::buscar_online))
        .route("/api/catalogo", get(routes::anime::catalogo))
        .route("/api/online/:id", get(routes::anime::episodios_online))
        .route("/api/online/:id/:ep", get(routes::anime::online))
        .route("/media/:clave/:indice", get(routes::anime::recurso))
        .route("/pista/:clave/:indice", get(routes::anime::pista))
        .route("/cartelera", get(routes::anime::cartelera))
        .route("/anime", get(routes::anime::cartelera))
        .route("/anime/online/:id", get(routes::anime::detalle_online))
        .route(
            "/anime/online/:id/episodio/:ep",
            get(routes::anime::reproductor_online),
        )
        .route("/anime/:anime_id", get(routes::anime::detalle))
        .route(
            "/anime/:anime_id/episodio/:numero",
            get(routes::anime::reproductor),
        )
        .route(
            "/anime/:anime_id/episodio/:numero/stream",
            get(routes::anime::stream_episodio),
        )
        .route(
            "/anime/:anime_id/progreso",
            post(routes::anime::marcar_progreso),
        )
        .route("/anime/:anime_id/lista", post(routes::anime::guardar_lista))
        .route(
            "/anime/:anime_id/lista/quitar",
            post(routes::anime::quitar_lista),
        )
        .route("/mi-lista", get(routes::anime::mi_lista))
        .route("/como-ver", get(routes::anime::como_ver))
        .route("/api/cartelera", get(routes::anime::api_cartelera))
        // Tienda (productos)
        .route("/tienda", get(routes::shop::catalogo))
        .route(
            "/producto/:producto_id",
            get(routes::shop::producto_detalle),
        )
        .route(
            "/carrito",
            get(routes::shop::carrito_get).post(routes::shop::carrito_actualizar),
        )
        .route("/carrito/agregar", post(routes::shop::carrito_agregar))
        .route(
            "/carrito/quitar/:producto_id",
            post(routes::shop::carrito_quitar),
        )
        .route(
            "/checkout",
            get(routes::shop::checkout_get).post(routes::shop::checkout_post),
        )
        .route("/mis-pedidos", get(routes::shop::mis_pedidos))
        .route("/pedido/:referencia", get(routes::shop::pedido_detalle))
        .route(
            "/pedido/:referencia/cancelar",
            post(routes::shop::pedido_cancelar),
        )
        .route(
            "/auth/login",
            get(routes::auth::login_get).post(routes::auth::login_post),
        )
        .route(
            "/auth/registro",
            get(routes::auth::registro_get).post(routes::auth::registro_post),
        )
        .route(
            "/auth/totp",
            get(routes::auth::totp_get).post(routes::auth::totp_post),
        )
        .route("/auth/totp/qr", get(routes::auth::totp_qr))
        .route(
            "/auth/totp/configurar",
            get(routes::auth::configurar_totp_get).post(routes::auth::configurar_totp_post),
        )
        .route(
            "/auth/cuenta",
            get(routes::auth::cuenta_get).post(routes::auth::cuenta_post),
        )
        .route("/auth/logout", post(routes::auth::logout))
        .route("/admin", get(routes::admin::panel))
        .route("/admin/anime", get(routes::anime::admin_anime))
        .route(
            "/admin/anime/:anime_id/destacar",
            post(routes::anime::admin_anime_destacar),
        )
        .route(
            "/admin/anime/:anime_id/estado",
            post(routes::anime::admin_anime_estado),
        )
        .route("/admin/productos", get(routes::admin::productos))
        .route(
            "/admin/productos/nuevo",
            get(routes::admin::producto_nuevo_get).post(routes::admin::producto_nuevo_post),
        )
        .route(
            "/admin/productos/:producto_id/editar",
            get(routes::admin::producto_editar_get).post(routes::admin::producto_editar_post),
        )
        .route(
            "/admin/productos/:producto_id/estado",
            post(routes::admin::producto_estado),
        )
        .route("/admin/pedidos", get(routes::admin::pedidos))
        .route(
            "/admin/pedidos/:referencia/estado",
            post(routes::admin::pedido_estado),
        )
        .route("/admin/usuarios", get(routes::admin::usuarios))
        .route(
            "/admin/usuarios/nuevo",
            get(routes::admin::usuario_nuevo_get).post(routes::admin::usuario_nuevo_post),
        )
        .route(
            "/admin/usuarios/:user_id/rol",
            post(routes::admin::usuario_rol),
        )
        .route(
            "/admin/usuarios/:user_id/estado",
            post(routes::admin::usuario_estado),
        )
        .route(
            "/admin/usuarios/:user_id/password",
            post(routes::admin::usuario_password),
        )
        .route(
            "/admin/usuarios/:user_id/totp",
            post(routes::admin::usuario_totp_reset),
        )
        .route(
            "/admin/usuarios/:user_id/desbloquear",
            post(routes::admin::usuario_desbloquear),
        )
        .route("/admin/auditoria", get(routes::admin::auditoria))
        .route(
            "/admin/auditoria/export.csv",
            get(routes::admin::auditoria_csv),
        )
        .nest_service("/static", ServeDir::new("static"))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            cabeceras_seguridad,
        ))
        .layer(sesiones)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn preparar() -> Result<(AppState, Key), Box<dyn std::error::Error>> {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "aniverse=info,tower_http=info".into()),
        )
        .init();

    let config = Config::desde_entorno()?;
    let pool = db::conectar(&config.database_path).await?;
    db::inicializar(&pool).await?;

    let clave_firma = Key::from(&config.secret_key);
    let estado = AppState {
        pool: pool.clone(),
        env: Arc::new(templates::crear_entorno()),
        config: Arc::new(config),
        limite: Arc::new(RateLimiter::new(true)),
        fuente: Arc::new(aniverse::anime_fuente::AnimeFuente::nuevo()?),
    };
    Ok((estado, clave_firma))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (estado, clave_firma) = preparar().await?;
    let config = estado.config.clone();
    let app = construir_router(estado, clave_firma);

    let addr: SocketAddr = config.bind_addr.parse()?;
    if config.use_tls {
        let tls =
            axum_server::tls_rustls::RustlsConfig::from_pem_file(&config.ssl_cert, &config.ssl_key)
                .await?;
        tracing::info!("AniVerse escuchando en https://{addr}");
        axum_server::bind_rustls(addr, tls)
            .serve(app.into_make_service())
            .await?;
    } else {
        tracing::info!("AniVerse escuchando en http://{addr}");
        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, app).await?;
    }
    Ok(())
}
