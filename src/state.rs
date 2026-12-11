use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use minijinja::Environment;
use sqlx::SqlitePool;

use crate::anime_fuente::AnimeFuente;
use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub env: Arc<Environment<'static>>,
    pub config: Arc<Config>,
    pub limite: Arc<RateLimiter>,
    pub fuente: Arc<AnimeFuente>,
}

pub struct RateLimiter {
    habilitado: bool,
    eventos: Mutex<HashMap<String, Vec<Instant>>>,
}

impl RateLimiter {
    pub fn new(habilitado: bool) -> Self {
        Self {
            habilitado,
            eventos: Mutex::new(HashMap::new()),
        }
    }

    pub fn permitir(&self, clave: &str, maximo: usize, ventana: Duration) -> bool {
        if !self.habilitado {
            return true;
        }
        let ahora = Instant::now();
        let mut mapa = match self.eventos.lock() {
            Ok(mapa) => mapa,
            Err(envenenado) => envenenado.into_inner(),
        };
        let cola = mapa.entry(clave.to_string()).or_default();
        cola.retain(|instante| ahora.duration_since(*instante) <= ventana);
        if cola.len() >= maximo {
            return false;
        }
        cola.push(ahora);
        if mapa.len() > 5_000 {
            mapa.retain(|_, cola| !cola.is_empty());
        }
        true
    }
}
