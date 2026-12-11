//! Crea un respaldo consistente de la base SQLite y verifica su integridad.
//!
//! Uso: `cargo run --bin backup`
//!
//! El respaldo se genera con `VACUUM INTO`, que produce una copia coherente
//! incluso con la aplicación en ejecución (modo WAL). Se guarda el SHA-256
//! junto al archivo para detectar alteraciones.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use data_encoding::HEXLOWER;
use nakama_store::config::Config;
use sha2::{Digest, Sha256};
use sqlx::Row;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::desde_entorno()?;
    let pool = nakama_store::db::conectar(&config.database_path).await?;
    nakama_store::db::inicializar(&pool).await?;

    let marca = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let carpeta = PathBuf::from("respaldos");
    fs::create_dir_all(&carpeta)?;
    fs::set_permissions(&carpeta, fs::Permissions::from_mode(0o700))?;
    let destino = carpeta.join(format!("nakama-{marca}.db"));
    let destino_texto = destino
        .to_str()
        .ok_or("la ruta del respaldo no es UTF-8")?
        .to_string();

    sqlx::query("VACUUM INTO ?")
        .bind(&destino_texto)
        .execute(&pool)
        .await?;

    // Verificación de integridad sobre la copia, no sobre la base original.
    let copia = nakama_store::db::conectar(&destino_texto).await?;
    let integridad: String = sqlx::query("PRAGMA integrity_check")
        .fetch_one(&copia)
        .await?
        .get(0);
    let usuarios: i64 = sqlx::query("SELECT COUNT(*) AS n FROM usuarios")
        .fetch_one(&copia)
        .await?
        .get("n");
    let pedidos: i64 = sqlx::query("SELECT COUNT(*) AS n FROM pedidos")
        .fetch_one(&copia)
        .await?
        .get("n");

    let bytes = fs::read(&destino)?;
    let hash = HEXLOWER.encode(&Sha256::digest(&bytes));
    fs::set_permissions(&destino, fs::Permissions::from_mode(0o600))?;
    let ruta_hash = carpeta.join(format!("nakama-{marca}.db.sha256"));
    fs::write(
        &ruta_hash,
        format!(
            "{hash}  {}\n",
            destino.file_name().unwrap_or_default().to_string_lossy()
        ),
    )?;
    fs::set_permissions(&ruta_hash, fs::Permissions::from_mode(0o600))?;

    println!("Respaldo: {}", destino.display());
    println!("Tamaño: {} bytes", bytes.len());
    println!("SHA-256: {hash}");
    println!("Integridad: {integridad}");
    println!("Usuarios: {usuarios} · Pedidos: {pedidos}");
    if integridad != "ok" {
        return Err("la verificación de integridad falló".into());
    }
    Ok(())
}
