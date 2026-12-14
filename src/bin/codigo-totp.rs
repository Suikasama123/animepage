//! Imprime el código TOTP vigente de una cuenta de demostración.
//!
//! Uso: `cargo run --bin codigo-totp -- admin@aniverse.example`
//!
//! Herramienta exclusiva para la demostración local. No se expone por red.

use aniverse::config::Config;
use aniverse::crypto::descifrar;
use aniverse::totp;
use sqlx::Row;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // nosemgrep: rust.lang.security.args.args -- utilidad local de administración
    let email = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "admin@aniverse.example".to_string());
    let config = Config::desde_entorno()?;
    let estado = aniverse::inicializar_estado(config).await?;
    let fila = sqlx::query("SELECT totp_secret_enc FROM usuarios WHERE email = ?")
        .bind(email.trim().to_lowercase())
        .fetch_optional(&estado.pool)
        .await?;
    let Some(fila) = fila else {
        eprintln!("No existe la cuenta indicada.");
        std::process::exit(1);
    };
    let Some(cifrado) = fila.get::<Option<String>, _>("totp_secret_enc") else {
        eprintln!("La cuenta no tiene TOTP configurado.");
        std::process::exit(1);
    };
    let secreto = descifrar(&cifrado, "totp_secret", &estado.config.totp_key)?;
    let paso = totp::paso_actual();
    let codigo = totp::codigo_en_paso(&secreto, paso).unwrap_or_default();
    let restante = totp::PASO_SEGUNDOS - (chrono::Utc::now().timestamp() % totp::PASO_SEGUNDOS);
    println!("{codigo}  (válido {restante} s)");
    Ok(())
}
