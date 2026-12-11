use sqlx::SqlitePool;

use crate::error::AppResult;

pub async fn crear(
    pool: &SqlitePool,
    email: &str,
    nombre: &str,
    password_hash: &str,
    rol: &str,
) -> AppResult<i64> {
    let resultado =
        sqlx::query("INSERT INTO usuarios (email, nombre, password_hash, rol) VALUES (?, ?, ?, ?)")
            .bind(email)
            .bind(nombre)
            .bind(password_hash)
            .bind(rol)
            .execute(pool)
            .await
            .map_err(crate::error::AppError::from)?;
    Ok(resultado.last_insert_rowid())
}
