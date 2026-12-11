pub mod anime_fuente;
pub mod cart;
pub mod config;
pub mod constants;
pub mod crypto;
pub mod db;
pub mod error;
pub mod models;
pub mod routes;
pub mod security;
pub mod state;
pub mod templates;
pub mod totp;
pub mod usuarios;

use std::sync::Arc;

use sqlx::SqlitePool;

use crate::anime_fuente::AnimeFuente;
use crate::config::Config;
use crate::state::{AppState, RateLimiter};

pub async fn inicializar_estado(config: Config) -> Result<AppState, Box<dyn std::error::Error>> {
    let pool: SqlitePool = db::conectar(&config.database_path).await?;
    db::inicializar(&pool).await?;
    Ok(AppState {
        pool,
        env: Arc::new(templates::crear_entorno()),
        config: Arc::new(config),
        limite: Arc::new(RateLimiter::new(false)),
        fuente: Arc::new(AnimeFuente::nuevo()?),
    })
}
