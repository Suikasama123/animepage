use std::{path::Path, time::Duration};

use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    SqlitePool,
};

const ESQUEMA: &str = include_str!("../schema.sql");

pub async fn conectar(ruta: &str) -> Result<SqlitePool, sqlx::Error> {
    if let Some(padre) = Path::new(ruta).parent() {
        if !padre.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(padre);
        }
    }

    let opciones = SqliteConnectOptions::new()
        .filename(ruta)
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(opciones)
        .await
}

pub async fn inicializar(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    for sentencia in ESQUEMA.split(';') {
        let sentencia = sentencia.trim();
        if sentencia.is_empty() {
            continue;
        }
        sqlx::query(sentencia).execute(pool).await?;
    }

    // Migración mínima para bases creadas antes de la integración del
    // reproductor en línea.
    let columna: Option<String> =
        sqlx::query_scalar("SELECT name FROM pragma_table_info('anime') WHERE name = 'fuente_id'")
            .fetch_optional(pool)
            .await?;
    if columna.is_none() {
        sqlx::query("ALTER TABLE anime ADD COLUMN fuente_id TEXT NOT NULL DEFAULT ''")
            .execute(pool)
            .await?;
    }
    Ok(())
}
